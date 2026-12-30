//! What a bot's or Companion's face shows about the task group it's in: a thin border in the group's colour, and a small pill
//! at the top with the group's name and what its coding job is doing. Needs You turns both amber until somebody has seen to
//! it. Also the vibration motor somebody may have added to a bot.
//!
//! Only for bots that may show private things: a name and a file's name are that. The choices are kept with the task groups.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::app::hub;
use crate::codejobs::Doing;

/// The colours a group can have, in the order the page shows them.
pub const COLOURS: [(&str, u32); 6] = [("Purple", 0x8B74FF), ("Green", 0x57D694), ("Amber", 0xFABD52), ("Blue", 0x56AAFF), ("Pink", 0xFF7896), ("Teal", 0x50D2D7)];
/// How long "Job Done" stays up.
pub const DONE_S: i64 = 10;
const WORDS: [&str; 3] = ["always", "now", "off"];
/// How hard the motor runs, in percent.
const POWERS: [u8; 3] = [45, 70, 100];

/// What one kind of screen shows: the bots and the Companions have their own, as they can't all do the same.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub border: bool,
    /// when the name is up: "always", "now" (now and then) or "off". What a job is doing stays up with either of the first two
    pub words: String,
    /// for Needs You: the border and dot breathe, there's a sound, and the eyes glance up at it
    pub pulse: bool,
    pub chime: bool,
    pub glance: bool,
    /// the Companion's window gives a little shake
    pub shake: bool,
}
impl Default for Look {
    fn default() -> Self {
        Look { border: true, words: "now".into(), pulse: true, chime: true, glance: true, shake: true }
    }
}
/// A vibration motor on a bot. There's no way to tell whether one is there, so it's off till somebody says so.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Motor {
    /// the bots that have one
    pub on: Vec<String>,
    pub alerts: bool,
    pub taps: bool,
    pub power: u8,
}
impl Default for Motor {
    fn default() -> Self {
        Motor { on: vec![], alerts: true, taps: true, power: POWERS[1] }
    }
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Faces {
    pub bot: Look,
    pub desk: Look,
    pub motor: Motor,
}
impl Faces {
    fn of(&self, id: &str) -> &Look {
        if crate::companions::is(id) { &self.desk } else { &self.bot }
    }
    /// One choice from the page.
    pub fn set(&mut self, on: &str, key: &str, v: &Value) -> Result<()> {
        if on == "motor" {
            match (key, v) {
                ("alerts", Value::Bool(b)) => self.motor.alerts = *b,
                ("taps", Value::Bool(b)) => self.motor.taps = *b,
                ("power", v) if POWERS.iter().any(|p| v.as_u64() == Some(u64::from(*p))) => self.motor.power = v.as_u64().unwrap_or(0) as u8,
                _ => bail!("unknown setting"),
            }
            return Ok(());
        }
        let l = match on {
            "bot" => &mut self.bot,
            "desk" => &mut self.desk,
            _ => bail!("unknown setting"),
        };
        match (key, v) {
            ("words", Value::String(w)) if WORDS.contains(&w.as_str()) => l.words = w.clone(),
            ("border", Value::Bool(b)) => l.border = *b,
            ("pulse", Value::Bool(b)) => l.pulse = *b,
            ("chime", Value::Bool(b)) => l.chime = *b,
            ("glance", Value::Bool(b)) => l.glance = *b,
            ("shake", Value::Bool(b)) => l.shake = *b,
            _ => bail!("unknown setting"),
        }
        Ok(())
    }
}

#[derive(Default)]
struct Marks {
    /// those that can show it, and the bots with somewhere for a motor
    can: HashSet<String>,
    motors: HashSet<String>,
    /// what each was last told
    last: HashMap<String, Value>,
    /// each group's latest news, and its number: a new one makes the bot take notice once
    news: BTreeMap<String, (String, u32)>,
    n: u32,
}
impl Marks {
    /// The number of this piece of news.
    fn number(&mut self, group: &str, key: &str) -> u32 {
        if key.is_empty() {
            return 0;
        }
        if let Some((k, n)) = self.news.get(group)
            && k == key
        {
            return *n;
        }
        // (not one that a bot has had before the bridge was started again)
        self.n = if self.n == 0 { (chrono::Utc::now().timestamp() % 1_000_000_000) as u32 } else { self.n } + 1;
        self.news.insert(group.into(), (key.into(), self.n));
        self.n
    }
    /// True: it's not what this one was last told.
    fn fresh(&mut self, id: &str, v: &Value) -> bool {
        if self.last.get(id).map_or(*v == json!({"t": "mark"}), |l| l == v) {
            return false;
        }
        self.last.insert(id.into(), v.clone());
        true
    }
}
static MARKS: Mutex<Option<Marks>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut Marks) -> T) -> T {
    f(MARKS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}

fn message(name: &str, rgb: u32, look: &Look, d: &Doing, n: u32, quiet: bool) -> Value {
    let (st, now) = match d {
        Doing::Nothing => ("", ""),
        Doing::Working(t) => ("work", t.as_str()),
        Doing::Needs(_) => ("needs", "Needs You"),
        Doing::Done(_) => ("done", "Job Done"),
    };
    json!({"t": "mark", "name": name, "rgb": rgb, "border": look.border, "words": look.words, "st": st, "now": now, "n": n, "pulse": look.pulse, "glance": look.glance, "shake": look.shake, "quiet": quiet})
}
/// No sounds, shaking or buzzing on this one now: a meeting, a focus session or Quiet Hours.
fn quiet(id: &str) -> bool {
    crate::meeting::hushed() || crate::meeting::holding() || !crate::quiet::heard(id, "")
}
fn for_one(id: &str) -> Value {
    let desk = crate::companions::is(id);
    let nothing = json!({"t": "mark"});
    if !desk && !crate::bots::live(id).is_some_and(|b| b.private) {
        return nothing;
    }
    let Some((group, name, rgb, faces)) = crate::taskgroups::mark_of(id) else { return nothing };
    let d = crate::codejobs::doing(&group);
    let key = match &d {
        Doing::Needs(k) => format!("needs {k}"),
        Doing::Done(k) => format!("done {k}"),
        _ => String::new(),
    };
    let n = with(|m| m.number(&group, &key));
    message(&name, rgb, faces.of(id), &d, n, quiet(id))
}
fn tell(id: &str, always: bool) {
    let v = for_one(id);
    if with(|m| m.can.contains(id) && (m.fresh(id, &v) || always)) {
        send(id, v);
    }
}
fn send(id: &str, v: Value) {
    if crate::companions::is(id) {
        hub().send_desk_to(id, v);
    } else {
        hub().send_to(id, v);
    }
}

static SOON: AtomicBool = AtomicBool::new(false);
/// Something about a group or its jobs has changed: those it's news to are told. (Several in a row go as one, and never from
/// under a lock.)
pub fn refresh() {
    if SOON.swap(true, Relaxed) {
        return;
    }
    let Ok(rt) = tokio::runtime::Handle::try_current() else { return SOON.store(false, Relaxed) };
    drop(rt.spawn(async {
        tokio::time::sleep(Duration::from_millis(250)).await;
        SOON.store(false, Relaxed);
        for id in with(|m| m.can.iter().cloned().collect::<Vec<_>>()) {
            tell(&id, false);
        }
    }));
}
/// "Job Done" has been up long enough.
pub fn later() {
    if let Ok(rt) = tokio::runtime::Handle::try_current() {
        drop(rt.spawn(async {
            tokio::time::sleep(Duration::from_secs(DONE_S as u64 + 1)).await;
            refresh();
        }));
    }
}
/// A bot or Companion has connected.
pub fn arrived(id: &str, can: bool, motor: bool) {
    with(|m| {
        if can { m.can.insert(id.into()) } else { m.can.remove(id) };
        if motor { m.motors.insert(id.into()) } else { m.motors.remove(id) };
        m.last.remove(id);
    });
    if can {
        tell(id, true);
    }
    motor_told(id);
}
/// Its pill has the news of this group's jobs, so it doesn't need a banner for them as well.
pub fn has_words(id: &str, group: &str) -> bool {
    with(|m| m.can.contains(id)) && crate::taskgroups::mark_of(id).is_some_and(|(g, _, _, f)| g == group && f.of(id).words != "off")
}
/// Is its sound for a job of its group's on?
pub fn chimes(id: &str, group: &str) -> bool {
    crate::taskgroups::mark_of(id).is_none_or(|(g, _, _, f)| g != group || f.of(id).chime)
}

// ------------------------------------------------------------ the vibration motor ---

fn motor_told(id: &str) {
    if with(|m| m.motors.contains(id)) {
        let m = crate::taskgroups::faces().motor;
        hub().send_to(id, json!({"t": "motor", "on": m.on.iter().any(|b| b == id), "alerts": m.alerts, "taps": m.taps, "power": m.power}));
    }
}
pub fn motors_told() {
    with(|m| m.motors.iter().cloned().collect::<Vec<_>>()).iter().for_each(|id| motor_told(id));
}
/// The bots that could have one, for the page.
pub fn motors(f: &Faces) -> Value {
    let cfg = hub().cfg();
    crate::bots::all().into_iter().filter(|b| !b.blocked).filter_map(|b| {
        let (can, on) = (with(|m| m.motors.contains(&b.id)) && hub().here(&b.id), f.motor.on.contains(&b.id));
        (can || on).then(|| json!({"id": b.id, "name": crate::bots::name_of(&b.id, &cfg), "here": can, "on": on}))
    }).collect()
}
/// Is this a bot that could have one?
pub fn has_place(id: &str) -> bool {
    with(|m| m.motors.contains(id))
}
/// Test It: a buzz, whatever is quiet.
pub fn buzz(id: &str) -> Result<()> {
    if !has_place(id) || !hub().here(id) {
        bail!("that bot isn\u{2019}t here now");
    }
    hub().send_to(id, json!({"t": "motor", "try": true}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_same_news_has_one_number() {
        let mut m = Marks::default();
        assert_eq!(m.number("ta", ""), 0);
        let a = m.number("ta", "needs j1 plan");
        assert!(a > 0 && a < i32::MAX as u32);
        assert_eq!(m.number("ta", "needs j1 plan"), a);
        let b = m.number("ta", "done j1 5");
        assert!(b > a && m.number("tb", "needs j1 plan") > b, "each group has its own");
    }
    #[test]
    fn only_told_what_is_new() {
        let mut m = Marks::default();
        let v = message("Coding", 1, &Look::default(), &Doing::Working("Editing ui.rs".into()), 0, false);
        assert!(!m.fresh("bot", &json!({"t": "mark"})), "nothing, and it had nothing");
        assert!(m.fresh("bot", &v) && !m.fresh("bot", &v));
        assert!(m.fresh("bot", &json!({"t": "mark"})), "it has left the group");
    }
    #[test]
    fn what_it_says() {
        let v = message("Coding", 0x8B74FF, &Look::default(), &Doing::Needs("j1".into()), 7, true);
        assert_eq!((v["st"].as_str(), v["now"].as_str(), v["n"].as_u64(), v["quiet"].as_bool()), (Some("needs"), Some("Needs You"), Some(7), Some(true)));
        assert_eq!(message("Coding", 1, &Look::default(), &Doing::Nothing, 0, false)["st"], "");
    }
    #[test]
    fn choices_are_checked_and_kept_apart() {
        let mut f = Faces::default();
        f.set("bot", "pulse", &json!(false)).unwrap();
        assert!(!f.bot.pulse && f.desk.pulse);
        f.set("desk", "words", &json!("always")).unwrap();
        assert!(f.set("desk", "words", &json!("loud")).is_err() && f.set("desk", "border", &json!("no")).is_err() && f.set("pc", "border", &json!(true)).is_err());
        assert!(f.set("motor", "power", &json!(300)).is_err() && f.set("motor", "power", &json!(100)).is_ok());
        assert!(f.motor.on.is_empty(), "no motor till somebody says there is one");
        // (one saved by an older version has none of it)
        assert_eq!(serde_json::from_str::<Faces>("{}").unwrap(), Faces::default());
    }
}
