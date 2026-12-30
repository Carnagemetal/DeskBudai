//! No Internet: what the bots and the Companions do while the internet is away. It goes down in one of five little films, the
//! same one everywhere, goes round for a while, and leaves the usual face with "No Internet" under it; when it's back, that's
//! put right. This chooses which, keeps the panel's settings, and tells them. How they look is the bot's (nonet.rs there).
//!
//! internet.rs notices it: by asking Windows, without sending anything anywhere.

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use serde_json::{Value, json};

use crate::app::hub;

/// Desert Island, The Lighthouse, Deep Dive, The Jungle, The Arcade: their numbers are from 1, and 0 is only the words.
const FILMS: u8 = 5;
/// One that's tried out is put right after so long (at its usual speed).
const TRIED: f32 = 9.0;
/// "Back online" isn't said as well, for so long after that has been shown.
const SAID: Duration = Duration::from_secs(60);

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    on: bool,
    bots: bool,
    desk: bool,
    /// in the Companion's open chat box
    chat: bool,
    sounds: bool,
    speed: u8,
    /// how many seconds it goes round for
    stay: u8,
    /// 0 surprise me, 1 take turns, 2 favourites more often
    pick: u8,
    no_repeat: bool,
    /// a Companion stays still in full-screen apps, and when Windows has animations turned off
    full: bool,
    windows: bool,
    /// a bit for each film
    off: u8,
    like: u8,
    dislike: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self { on: true, bots: true, desk: true, chat: true, sounds: true, speed: 100, stay: 20, pick: 0, no_repeat: true, full: true, windows: true, off: 0, like: 0, dislike: 0 }
    }
}
impl Settings {
    /// Anything that isn't there, or isn't right, keeps its usual value.
    fn read(v: &Value) -> Settings {
        let mut s = Settings::default();
        s.change(v);
        s
    }
    fn change(&mut self, v: &Value) {
        for (k, to) in [("on", &mut self.on), ("bots", &mut self.bots), ("desk", &mut self.desk), ("chat", &mut self.chat), ("sounds", &mut self.sounds), ("repeat", &mut self.no_repeat), ("full", &mut self.full), ("windows", &mut self.windows)] {
            *to = v[k].as_bool().unwrap_or(*to);
        }
        let all = (1 << FILMS) - 1;
        for (k, lo, hi, to) in [("speed", 50, 200, &mut self.speed), ("stay", 5, 120, &mut self.stay), ("pick", 0, 2, &mut self.pick), ("off", 0, all, &mut self.off), ("like", 0, all, &mut self.like), ("dislike", 0, all, &mut self.dislike)] {
            *to = v[k].as_i64().map_or(*to, |n| n.clamp(lo, hi) as u8);
        }
    }
    fn show(&self) -> Value {
        json!({"on": self.on, "bots": self.bots, "desk": self.desk, "chat": self.chat, "sounds": self.sounds, "speed": self.speed, "stay": self.stay, "pick": self.pick,
            "repeat": self.no_repeat, "full": self.full, "windows": self.windows, "off": self.off, "like": self.like, "dislike": self.dislike})
    }
    /// One of those that may play, or 0. `last`: the one before; `dice`: any number.
    fn choose(&self, last: u8, dice: u32) -> u8 {
        if !self.on {
            return 0;
        }
        let bit = |n: u8, of: u8| of >> (n - 1) & 1 == 1;
        let mut l: Vec<u8> = (1..=FILMS).filter(|n| !bit(*n, self.off | self.dislike)).collect();
        if self.no_repeat && l.len() > 1 {
            l.retain(|n| *n != last);
        }
        if self.pick == 1 {
            return l.iter().find(|n| **n > last).or(l.first()).copied().unwrap_or(0);
        }
        let l: Vec<u8> = l.iter().flat_map(|n| std::iter::repeat_n(*n, if self.pick == 2 && bit(*n, self.like) { 3 } else { 1 })).collect();
        l.get(dice as usize % l.len().max(1)).copied().unwrap_or(0)
    }
    fn message(&self, up: bool, film: u8) -> Value {
        json!({"t": "net", "up": up, "film": film, "speed": self.speed, "stay": self.stay, "snd": self.sounds, "win": self.windows, "full": self.full, "chat": self.chat})
    }
}

#[derive(Default)]
struct Net {
    down: bool,
    /// the one that's on, or was last (0: none could play)
    film: u8,
    last: u8,
    back: Option<Instant>,
    /// the bots and Companions that can show it
    can: HashSet<String>,
    /// one is being tried out, from the panel
    trying: bool,
}
static NET: Mutex<Option<Net>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut Net) -> T) -> T {
    f(NET.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}
fn settings() -> Settings {
    Settings::read(&hub().cfg().no_net)
}
fn is_desk(id: &str) -> bool {
    crate::companions::is(id)
}
fn send(id: &str, v: Value) -> bool {
    if is_desk(id) { hub().send_desk_to(id, v) } else { hub().send_to(id, v) }
}
/// The film for this one: only the words in quiet hours, in a meeting or a focus session, and where it's switched off.
fn film_on(id: &str, s: &Settings, film: u8) -> u8 {
    let may = s.on && (if is_desk(id) { s.desk } else { s.bots }) && !crate::meeting::hushed() && !crate::quiet::on(id);
    if may { film } else { 0 }
}
fn tell(up: bool, film: u8) {
    let s = settings();
    for id in with(|n| n.can.clone()) {
        send(&id, s.message(up, film_on(&id, &s, film)));
    }
}

/// The internet has gone.
pub fn gone() {
    let (s, mut dice) = (settings(), [0; 4]);
    let _ = getrandom::fill(&mut dice);
    let film = with(|n| {
        n.film = s.choose(n.last, u32::from_le_bytes(dice));
        (n.down, n.trying) = (true, false);
        n.last = if n.film > 0 { n.film } else { n.last };
        n.film
    });
    tell(false, film);
}
/// And it's back.
pub fn back() {
    let film = with(|n| {
        n.back = Some(Instant::now());
        std::mem::take(&mut n.down).then_some(n.film)
    });
    if let Some(film) = film {
        tell(true, film);
    }
}
/// The PC has slept: whatever it was, it's looked at afresh, without a word.
pub fn afresh() {
    if with(|n| std::mem::take(&mut n.down)) {
        tell(true, 0);
    }
}
/// The open chat box shows it going and coming back, so it isn't said there in words as well.
pub fn shown() -> bool {
    let s = settings();
    s.on && s.desk && s.chat && with(|n| n.film > 0 && (n.down || n.back.is_some_and(|b| b.elapsed() < SAID)) && n.can.iter().any(|c| is_desk(c)))
}
/// A bot or a Companion has connected. While the internet is away it's told so, in words only: it has missed the start.
pub fn arrived(id: &str, can: bool) {
    let down = with(|n| {
        if can { n.can.insert(id.into()) } else { n.can.remove(id) };
        n.down
    });
    if can && down {
        send(id, settings().message(false, 0));
    }
}

pub fn state() -> Value {
    let mut v = settings().show();
    v["down"] = json!(with(|n| n.down));
    v
}
pub fn change(v: &Value) -> Result<()> {
    if !v.is_object() {
        bail!("nothing to change");
    }
    let saving = hub().saving();
    let mut raw = hub().raw();
    let mut s = Settings::read(&raw["no_net"]);
    s.change(v);
    raw["no_net"] = s.show();
    hub().write_raw(raw)?;
    drop(saving);
    Ok(())
}
/// Play one, from the panel: on the Main Companion, or on a bot if that's not on.
pub fn try_out(film: u64) -> Result<()> {
    if !(1..=FILMS as u64).contains(&film) {
        bail!("unknown animation");
    }
    if with(|n| n.down) {
        bail!("The internet is away just now, so it\u{2019}s on already");
    }
    let (s, can) = (settings(), with(|n| n.can.clone()));
    let mut there: Vec<String> = hub().box_desk().into_iter().collect();
    there.extend(crate::bots::ids().into_iter().filter(|id| hub().here(id)));
    let Some(id) = there.iter().find(|id| can.contains(*id)).cloned() else {
        bail!("{}", if there.is_empty() { "There\u{2019}s nothing on to play it: open the Companion, or switch a bot on" } else { "What\u{2019}s on can\u{2019}t play these yet: update it first" });
    };
    if with(|n| std::mem::replace(&mut n.trying, true)) {
        bail!("One is playing already: give it a moment");
    }
    send(&id, s.message(false, film as u8));
    let after = Duration::from_secs_f32(TRIED * 100.0 / s.speed as f32);
    tokio::spawn(async move {
        tokio::time::sleep(after).await;
        // (unless the internet has really gone meanwhile)
        if with(|n| std::mem::take(&mut n.trying) && !n.down) {
            send(&id, settings().message(true, film as u8));
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_that_are_wrong_stay_as_usual() {
        let usual = Settings::default();
        for bad in [Value::Null, json!([]), json!({"speed": "fast", "on": 3, "off": null}), json!("x")] {
            assert_eq!(Settings::read(&bad), usual, "{bad}");
        }
        let s = Settings::read(&json!({"speed": 900, "stay": 0, "off": 999, "like": 2, "chat": false}));
        assert_eq!((s.speed, s.stay, s.off, s.like, s.chat), (200, 5, 31, 2, false));
        assert_eq!(Settings::read(&s.show()), s, "as it's kept");
    }
    #[test]
    fn chosen_as_asked() {
        let mut s = Settings::default();
        let all = |s: &Settings, last| -> Vec<u8> { (0..60).map(|d| s.choose(last, d)).collect::<std::collections::BTreeSet<_>>().into_iter().collect() };
        assert_eq!(all(&s, 0), [1, 2, 3, 4, 5]);
        assert_eq!(all(&s, 2), [1, 3, 4, 5], "not the same one twice");
        (s.off, s.dislike) = (0b00011, 0b00100);
        assert_eq!(all(&s, 5), [4]);
        s.off = 0b11011;
        assert_eq!(all(&s, 5), [0], "only the words");
        (s.off, s.dislike, s.pick) = (0, 0, 1);
        assert_eq!([0, 1, 5].map(|l| s.choose(l, 7)), [1, 2, 1], "in turn");
        (s.pick, s.like) = (2, 0b1000);
        assert_eq!((0..7).filter(|d| s.choose(0, *d) == 4).count(), 3);
        s.on = false;
        assert_eq!(all(&s, 0), [0]);
    }
    #[test]
    fn what_they_are_told() {
        let v = Settings::default().message(false, 3);
        assert_eq!((v["t"].as_str(), v["up"].as_bool(), v["film"].as_u64(), v["stay"].as_u64()), (Some("net"), Some(false), Some(3), Some(20)));
    }
}
