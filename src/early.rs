//! Being quick with what's said: the words are worked out in the pause before a question counts as finished, not after it.
//! If the speaker carries on, that's thrown away. A plain command ("open Spotify", "volume down") is then done there and
//! then; anything that could have more to come waits for the end as usual.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tracing::info;

use crate::voicecmd::Cmd;
use crate::{Config, VoiceCfg, wakesrv};

/// Quiet for this long and it's worth starting. (The end of a question is 0.9 s of quiet, on the bot and the Companion.)
const QUIET_MS: usize = 400;
const WINDOW_MS: usize = 20;
/// The least that counts as speech.
const SPOKE_MS: usize = 200;

/// When the wake word last started a question: that one ends by itself, unlike one asked with a finger on the face.
static WOKEN: Mutex<Option<Instant>> = Mutex::new(None);
pub fn woken() {
    *WOKEN.lock().unwrap() = Some(Instant::now());
}

enum Try {
    None,
    Running(tokio::task::JoinHandle<Option<String>>),
    Heard(String),
}
pub struct Early {
    rate: u32,
    /// it ends by itself, so it can be ended here
    hands_free: bool,
    /// how loud each 20 ms was
    rms: Vec<f32>,
    done: usize,
    tried: Try,
}
impl Early {
    pub fn new(rate: u32, followup: bool) -> Early {
        let hands_free = followup || WOKEN.lock().unwrap().take().is_some_and(|t| t.elapsed() < Duration::from_secs(5));
        Early { rate, hands_free, rms: vec![], done: 0, tried: Try::None }
    }
    /// How long it's been quiet, once there has been speech.
    fn quiet_ms(&self) -> Option<usize> {
        let mut sorted = self.rms.clone();
        sorted.sort_by(f32::total_cmp);
        let floor = sorted.get(sorted.len() / 5)?.max(30.0);
        let hot = |i: usize| self.rms.get(i).is_some_and(|r| *r > floor * 4.0);
        // (one loud window alone is a click)
        let speech = |i: usize| hot(i) && (hot(i + 1) || i > 0 && hot(i - 1));
        let last = (0..self.rms.len()).rev().find(|i| speech(*i))?;
        ((0..=last).filter(|i| speech(*i)).count() * WINDOW_MS >= SPOKE_MS).then_some((self.rms.len() - 1 - last) * WINDOW_MS)
    }
    /// More of the recording has come in (`pcm` is all of it). A command that's certain already is returned, to be done now.
    pub async fn more(&mut self, cfg: &Arc<Config>, pcm: &[u8]) -> Option<String> {
        let win = self.rate as usize * WINDOW_MS / 1000 * 2;
        let had = self.rms.len();
        while pcm.len() >= self.done + win {
            let w = &pcm[self.done..self.done + win];
            self.rms.push(crate::speech::rms(w));
            self.done += win;
        }
        if self.rms.len() == had || !fast(&cfg.voice) {
            return None;
        }
        let quiet = self.quiet_ms().unwrap_or(0);
        if quiet < QUIET_MS {
            // still talking, or talking again
            if quiet < QUIET_MS / 2 {
                self.drop_it();
            }
            return None;
        }
        match &mut self.tried {
            Try::None => {
                self.tried = Try::Running(tokio::spawn(words(cfg.clone(), pcm.to_vec(), self.rate, self.hands_free)));
                None
            }
            Try::Running(t) if t.is_finished() => {
                let Ok(Some(heard)) = t.await else {
                    self.tried = Try::None;
                    return None;
                };
                let now = self.hands_free && cfg.voice.commands && crate::aim::certain(&heard);
                self.tried = Try::Heard(heard.clone());
                now.then_some(heard)
            }
            _ => None,
        }
    }
    fn drop_it(&mut self) {
        if let Try::Running(t) = std::mem::replace(&mut self.tried, Try::None) {
            t.abort();
        }
    }
    /// The recording has ended: its words, if they were being worked out and nothing was said since.
    pub async fn finish(mut self) -> Option<String> {
        match std::mem::replace(&mut self.tried, Try::None) {
            Try::Heard(t) => Some(t),
            Try::Running(t) => t.await.ok().flatten(),
            Try::None => None,
        }
    }
}
impl Drop for Early {
    fn drop(&mut self) {
        self.drop_it();
    }
}

/// The words of the recording so far. The wake word's small model has a go at the same time as the main one: it's
/// several times quicker, and is believed only when it hears a certain command (which must name a real app). Anything
/// else is for the main model, which hears better.
async fn words(cfg: Arc<Config>, pcm: Vec<u8>, rate: u32, hands_free: bool) -> Option<String> {
    // while a routine is being set up, "open Spotify" is a step, not something to do
    if crate::routines::setting_up() {
        return None;
    }
    let t0 = Instant::now();
    let v = &cfg.voice;
    // (its server listens to 15 s at most)
    let quick = hands_free && v.commands && !v.wake_stt.is_empty() && v.wake_stt != v.stt && wakesrv::server_for(&v.wake_stt).is_some() && pcm.len() < rate as usize * 2 * 10;
    let main = {
        let (cfg, pcm) = (cfg.clone(), pcm.clone());
        async move { crate::speech::transcribe(&cfg.voice, pcm, rate).await.ok() }
    };
    let mut main = Ending(tokio::spawn(main));
    if quick {
        let wav = crate::speech::wav(&crate::speech::clean_for_stt(&pcm, rate), rate);
        if let Ok(heard) = wakesrv::transcribe(wakesrv::WAKE, &v.wake_stt, wav, "").await {
            if crate::aim::certain(&heard) {
                info!("voice: a command, heard by the quick model in {} ms", t0.elapsed().as_millis());
                return Some(heard);
            }
        }
    }
    let heard = (&mut main.0).await.ok().flatten();
    info!("voice: words worked out in {} ms", t0.elapsed().as_millis());
    heard
}
/// A task that's stopped when it's no longer wanted.
struct Ending<T>(tokio::task::JoinHandle<T>);
impl<T> Drop for Ending<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Only with whisper's model kept loaded: starting it from nothing on a guess would slow the PC down.
fn fast(v: &VoiceCfg) -> bool {
    !v.stt.is_empty() && wakesrv::server_for(&v.stt).is_some()
}

/// A whole command, with nothing likely to follow it, that does little harm if it was misheard.
pub fn certain(c: &Cmd) -> bool {
    match c {
        Cmd::VolumeStep(_) | Cmd::VolumeSet(_) | Cmd::Mute | Cmd::MicMute | Cmd::Pause | Cmd::Next | Cmd::Prev | Cmd::Studio(Some(_)) | Cmd::SpotifyLike | Cmd::NowPlaying => true,
        // only by its whole name ("open Adobe" may be going to be "Adobe Premiere")
        Cmd::Open(name) => crate::actions::sure_app(name, false),
        // (closing only asks the app to close, as its X button does)
        Cmd::Close(name) => crate::actions::sure_app(name, true),
        Cmd::PlayGame(name) => crate::actions::sure_game(name),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sound(ms: usize, loud: i16) -> Vec<u8> {
        (0..ms * 16).flat_map(|i| (if i % 2 == 0 { loud } else { -loud }).to_le_bytes()).collect()
    }
    fn feed(e: &mut Early, pcm: &[u8]) {
        for w in pcm.chunks(640) {
            e.rms.push(crate::speech::rms(w));
        }
    }
    #[test]
    fn pauses() {
        let mut e = Early::new(16_000, true);
        feed(&mut e, &sound(600, 40));
        assert_eq!(e.quiet_ms(), None, "nobody has said anything");
        feed(&mut e, &sound(20, 9000));
        feed(&mut e, &sound(500, 40));
        assert_eq!(e.quiet_ms(), None, "a click isn't speech");
        feed(&mut e, &sound(800, 6000));
        assert_eq!(e.quiet_ms(), Some(0));
        feed(&mut e, &sound(420, 40));
        assert_eq!(e.quiet_ms(), Some(420));
        feed(&mut e, &sound(100, 6000));
        assert_eq!(e.quiet_ms(), Some(0), "talking again");
    }
    #[test]
    fn only_what_is_certain() {
        let c = |t: &str| crate::voicecmd::parse(t).is_some_and(|c| certain(&c));
        assert!(c("volume down") && c("next song"));
        for t in ["set a timer for ten minutes", "lock the pc", "new chat", "press Focus", "what's the weather", "open"] {
            assert!(!c(t), "{t}");
        }
    }
}
