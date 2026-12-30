//! Celebrations: confetti when something worth it has happened. What counts, and the sound for each, is chosen in the app.
//! The bot and the companion each do the confetti themselves; this decides when.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tracing::info;

use crate::{PartyCfg, app::hub, cheer::SOUNDS};

/// What can be celebrated, and how until it's changed: one of `SOUNDS`, or "off".
pub const KINDS: [(&str, &str); 10] = [
    ("renders", "applause"),
    ("ai", "applause"),
    ("special", "cheer"),
    ("done", "chime"),
    ("focus", "applause"),
    ("timers", "off"),
    ("builds", "off"),
    ("pushed", "chime"),
    ("merged", "applause"),
    ("released", "cheer"),
];

/// Two things finishing together are one celebration.
static LAST: Mutex<Option<Instant>> = Mutex::new(None);
/// Which of `SOUNDS` goes with the latest one.
static SOUND: AtomicUsize = AtomicUsize::new(0);
/// How long it goes on before anything else is said.
const POP: Duration = Duration::from_millis(4500);

/// The sound for this kind, or None if it isn't celebrated.
pub fn choice(p: &PartyCfg, kind: &str) -> Option<String> {
    let usual = || match kind {
        // 0.8.1 had a switch for each of these, and one sound
        "renders" | "ai" => Some(if if kind == "ai" { p.ai } else { p.renders } { p.sound.as_str() } else { "off" }),
        _ => KINDS.iter().find(|k| k.0 == kind).map(|k| k.1),
    };
    let v = p.choices.get(kind).map(String::as_str).or_else(usual)?;
    (p.on && SOUNDS.contains(&v)).then(|| v.to_string())
}

pub fn state() -> Value {
    let p = hub().cfg().party.clone();
    let on = PartyCfg { on: true, ..p.clone() };
    let choices: serde_json::Map<String, Value> = KINDS.iter().map(|k| (k.0.to_string(), json!(choice(&on, k.0).unwrap_or("off".into())))).collect();
    json!({"on": p.on, "secs": p.secs, "choices": choices, "words": p.words, "events": p.events, "days": p.days})
}

/// Confetti now, with this sound.
pub fn go(sound: &str) -> bool {
    let n = SOUNDS.iter().position(|s| *s == sound).unwrap_or(0);
    SOUND.store(n, Relaxed);
    *LAST.lock().unwrap() = Some(Instant::now());
    hub().send_device_json(json!({"t": "party", "s": n}))
}

/// The same for one bot alone (which plays its own sound).
pub fn message(sound: &str) -> serde_json::Value {
    json!({"t": "party", "s": SOUNDS.iter().position(|s| *s == sound).unwrap_or(0)})
}

fn rested() -> bool {
    LAST.lock().unwrap().is_none_or(|t| t.elapsed() > Duration::from_secs(8))
}

/// The confetti has just popped on the bot or in the companion: its sound, if that's heard on the PC. The bot plays its own.
pub fn popped(cfg: &crate::Config, me: &str, on_desk: bool) {
    static HEARD: Mutex<Option<Instant>> = Mutex::new(None);
    let on_bot = cfg.voice.route("alerts") == "bot";
    if on_bot && (!on_desk || hub().bot_connected()) {
        return;
    }
    // the bot and the companion both say so
    let mut h = HEARD.lock().unwrap();
    if h.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
        *h = Some(Instant::now());
        crate::pcaudio::play_over(&crate::sounds::for_party(me, SOUNDS[SOUND.load(Relaxed)]), &cfg.voice.pc_device, crate::quiet::volume(me, cfg.voice.pc_volume));
    }
}

/// Celebrate this kind of thing `wait` from now, if it's wanted.
/// False if it won't: it's switched off, or there's only just been one.
pub fn after(kind: &'static str, wait: Duration) -> bool {
    let Some(sound) = choice(&hub().cfg().party, kind).filter(|_| !crate::meeting::hushed() && !crate::quiet::keep_party(kind) && rested()) else { return false };
    info!("party: {kind}");
    *LAST.lock().unwrap() = Some(Instant::now());
    tokio::spawn(async move {
        tokio::time::sleep(wait).await;
        go(&sound);
    });
    true
}

/// Asked for out loud: as soon as it has stopped thinking.
pub fn after_now() {
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(900)).await;
        go("cheer");
    });
}

/// Celebrate, and wait for it to be over, so that a message doesn't cover it. True if it was heard.
pub async fn first(kind: &'static str) -> bool {
    let Some(sound) = choice(&hub().cfg().party, kind).filter(|_| !crate::meeting::hushed() && !crate::quiet::keep_party(kind) && rested()) else { return false };
    if !go(&sound) {
        return false;
    }
    info!("party: {kind}");
    tokio::time::sleep(POP).await;
    sound != "none"
}

/// The AI has finished something that took it this long.
pub fn ai(took: Duration) {
    if took.as_secs() >= hub().cfg().party.secs as u64 {
        // once it has stopped looking as if it's thinking
        after("ai", Duration::from_millis(500));
    }
}

/// Is this calendar event one to celebrate: chosen by name, or by one of the words?
pub fn special(p: &PartyCfg, title: &str) -> bool {
    let t = title.to_lowercase();
    p.events.iter().any(|e| e.to_lowercase() == t) || p.words.split(',').map(|w| w.trim().to_lowercase()).any(|w| !w.is_empty() && t.contains(&w))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choices() {
        let mut p = PartyCfg::default();
        assert_eq!(choice(&p, "renders").as_deref(), Some("applause"));
        assert_eq!(choice(&p, "special").as_deref(), Some("cheer"));
        assert_eq!(choice(&p, "timers"), None);
        assert_eq!(choice(&p, "nonsense"), None);
        // as they were set in 0.8.1
        (p.ai, p.sound) = (false, "chime".into());
        assert_eq!((choice(&p, "ai"), choice(&p, "renders").as_deref()), (None, Some("chime")));
        p.choices.insert("ai".into(), "none".into());
        p.choices.insert("done".into(), "off".into());
        assert_eq!((choice(&p, "ai").as_deref(), choice(&p, "done")), (Some("none"), None));
        p.on = false;
        assert!(KINDS.iter().all(|k| choice(&p, k.0).is_none()));
    }
    #[test]
    fn special_days() {
        let mut p = PartyCfg::default();
        assert!(special(&p, "Mum's Birthday") && special(&p, "Wedding anniversary") && !special(&p, "Stand-up"));
        p.events.push("Launch day".into());
        p.words = " ,".into();
        assert!(special(&p, "launch day") && !special(&p, "Mum's birthday") && !special(&p, "Launch day review"));
    }
}
