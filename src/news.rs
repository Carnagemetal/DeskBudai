//! Chat Box Animations, the bridge's part. What has happened, told to the Companion whose chat box is open: it's shown there,
//! as a film or as a plain card (with the box shut, the bubbles and chimes there have always been do it, and it leaves this
//! alone). Also checks the choices on the Chat Box Animations page, and plays the films' sounds.
//!
//! The words can be from your calendar, reminders or weather: they're never logged. Allow or Deny and Intercom have ways of
//! their own to the Companion, so none of that comes past here.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use deskbudai_desktop::film;
use serde_json::{Value, json};

use crate::app::hub;

static ID: AtomicU64 = AtomicU64::new(1);
/// What the button on each of the last few does (nothing is told twice): the ones with buttons only.
static ASKED: Mutex<VecDeque<(u64, Value)>> = Mutex::new(VecDeque::new());

/// One thing that has happened.
pub struct News<'a> {
    pub kind: &'a str,
    pub head: &'a str,
    pub text: String,
    pub alert: bool,
    /// a button that says Done, and the change to your notes it stands for
    pub done: Option<Value>,
}
impl<'a> News<'a> {
    pub fn new(kind: &'a str, head: &'a str, text: impl Into<String>) -> News<'a> {
        News { kind, head, text: text.into(), alert: false, done: None }
    }
    pub fn alert(self) -> Self {
        News { alert: true, ..self }
    }
    fn message(&self) -> (u64, Value) {
        let id = ID.fetch_add(1, Relaxed);
        let cut = |s: &str, n: usize| s.chars().take(n).collect::<String>();
        let btn: &[&str] = if self.done.is_some() { &["Done"] } else { &[] };
        (id, json!({"t": "news", "id": id, "kind": self.kind, "head": cut(self.head, 60), "text": cut(self.text.trim(), 600), "btn": btn, "alert": self.alert}))
    }
}

/// Tell the Companion, if what's for these bots (none named: everyone) comes to it. Not what a meeting or a focus session is
/// keeping for later.
pub fn tell(on: &[String], n: News) {
    if !crate::meeting::holding() {
        now(on, n);
    }
}
/// The same for an alarm or an event about to start, which can be let through a focus session's quiet.
pub fn urgent(on: &[String], n: News) {
    if crate::meeting::hushed() && !crate::meeting::hushed_for_alarms() { now(on, n) } else { tell(on, n) }
}
/// For what nothing else on the screen says: it isn't worth breaking a quiet moment for.
pub fn extra(n: News) {
    if !crate::meeting::hushed() && !hub().box_desk().is_some_and(|id| crate::quiet::on(&id)) {
        now(&[], n);
    }
}
/// (The same way as `extras::send`: named bots only, unless none of them is there.)
pub fn now(on: &[String], n: News) {
    let there = || crate::bots::all().iter().any(|b| b.private && on.contains(&b.id) && hub().here(&b.id));
    if on.is_empty() || on.iter().any(|b| b == crate::bots::DESK) || !there() {
        let (id, m) = n.message();
        if let Some(what) = n.done {
            let mut l = ASKED.lock().unwrap();
            l.push_back((id, what));
            while l.len() > 20 {
                l.pop_front();
            }
        }
        hub().send_desk(m);
    }
}
/// To this Companion, or the one with its group's box.
pub fn to(desk: &str, n: News) {
    let id = crate::companions::host_of(desk).unwrap_or_else(|| desk.to_string());
    hub().send_desk_to(&id, n.message().1);
}

/// A second line starts with a capital.
pub fn two_lines(text: &str) -> String {
    let Some((a, b)) = text.split_once('\n') else { return text.into() };
    let mut b = b.chars();
    format!("{a}\n{}{}", b.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(), b.as_str())
}

/// A button on one was pressed.
pub fn tapped(m: &Value) {
    let (Some(id), Some(0)) = (m["id"].as_u64(), m["b"].as_u64()) else { return };
    let what = {
        let mut l = ASKED.lock().unwrap();
        l.iter().position(|a| a.0 == id).and_then(|i| l.remove(i))
    };
    if let Some((_, what)) = what {
        // (it may have been ticked or taken away meanwhile)
        let _ = crate::notes::act(&what);
    }
}

/// Quiet hours have just begun, until then.
pub fn bedtime(ends: i64) {
    let until = crate::quiet::clock(ends);
    // (one for each chat box)
    for id in hub().desk_ids().into_iter().filter(|id| crate::quiet::on(id) && crate::companions::host_of(id).is_none_or(|h| h == *id)) {
        if !crate::meeting::hushed() {
            to(&id, News::new("bedtime", "QUIET HOURS", format!("Quiet until {until}")));
        }
    }
}

// ---------------------------------------------------------------- the page's choices ---

/// The app page's own list, for what an id or a part can be.
const PAGE: &str = include_str!("web/chatfilms.js");
/// [part, name, hint, [[id, name, what it does]]]
fn list() -> &'static [Value] {
    static L: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        let from = PAGE.split_once("const FILMS = ").map_or("", |p| p.1);
        serde_json::from_str(from.split_once(";\n").map_or("", |p| p.0)).unwrap_or_default()
    })
}
fn films() -> impl Iterator<Item = &'static Value> {
    list().iter().flat_map(|p| p[3].as_array().into_iter().flatten())
}

/// What of `v` is about the lists and Play on the Chat Box Animations page, checked, into `m` for the Companion.
pub fn settings(v: &Value, m: &mut Value) {
    let film = |id: &str| films().any(|f| f[0] == id);
    for (k, known) in [("anim_likes", &film as &dyn Fn(&str) -> bool), ("anim_dislikes", &film), ("anim_off", &|p: &str| list().iter().any(|x| x[0] == p))] {
        if let Some(l) = v[k].as_array() {
            let mut out: Vec<&str> = vec![];
            for x in l.iter().take(200).filter_map(Value::as_str).filter(|x| known(x)) {
                if !out.contains(&x) {
                    out.push(x);
                }
            }
            m[k] = json!(out);
        }
    }
    match &v["anim_play"] {
        Value::String(id) if film(id) => m["anim_play"] = json!(id),
        n => if let Some(n) = n.as_u64().filter(|n| *n < 6) { m["anim_play"] = json!(format!("K{n}")) },
    }
}

// ---------------------------------------------------------------- the films' sounds ---

/// From where to where (s) a part of a film is: up to where it has waited for you, and from there on.
fn stretch(s: &film::Scene, part: u64, others: Option<usize>, pressed: Option<usize>) -> Option<(f64, f64)> {
    let seat = film::Spot { x: 362.0, y: 0.0, s: 0.4 };
    let cx = film::Cx { c: 0.0, home: seat, seats: vec![seat; others.unwrap_or(0).min(film::MOST)], team: others.is_some(), said: (s.sample)(), pressed };
    let end = (s.len)(&cx);
    match (part, s.wait) {
        (0, w) => Some((0.0, w.map_or(end, |w| w.1))),
        (1, Some(w)) => Some((w.1, end)),
        _ => None,
    }
}
/// The Companion `me` is showing one, and this is what should be heard with it.
pub fn film_sound(me: &str, m: &Value) {
    let Some(s) = film::find(m["id"].as_str().unwrap_or("")) else { return };
    let few = |k: &str| m[k].as_u64().map(|n| n.min(8) as usize);
    let (others, pressed) = (few("others"), few("pressed"));
    let Some(part) = stretch(s, m["part"].as_u64().unwrap_or(0), others, pressed) else { return };
    if crate::meeting::hushed() || crate::studio::on() || !crate::quiet::lets_cue(me, 10, false) {
        return;
    }
    let speed = m["speed"].as_f64().unwrap_or(100.0).clamp(50.0, 200.0) / 100.0;
    let cfg = crate::gather::cfg_of(me);
    let turn = crate::pcaudio::show_turn();
    let (device, volume) = (cfg.voice.pc_device.clone(), crate::quiet::volume(me, cfg.voice.pc_volume));
    tokio::task::spawn_blocking(move || {
        let pcm = film::sound(s.id, others, part, speed, pressed);
        if !pcm.is_empty() {
            crate::pcaudio::play_show(turn, pcm, &device, volume);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_page_has_every_film() {
        let part = |w: film::When| format!("{w:?}").to_lowercase();
        let films: HashSet<(String, String, String)> = film::ALL.iter().filter(|s| s.when != film::When::Nonet).map(|s| (part(s.when), s.id.into(), s.name.into())).collect();
        let text = |v: &Value| v.as_str().unwrap().to_string();
        let page: Vec<(String, String, String)> = list().iter().flat_map(|p| p[3].as_array().unwrap().iter().map(|f| (text(&p[0]), text(&f[0]), text(&f[1])))).collect();
        // (the No Internet ones have a list of their own: nonet.js)
        // the older six and the nine ways the box moves aren't films: they have numbers of their own
        let (old, new): (Vec<_>, Vec<_>) = page.iter().cloned().partition(|f| f.1.starts_with(['K', 'M']));
        assert_eq!(new.iter().cloned().collect::<HashSet<_>>(), films);
        assert_eq!((old.len(), new.len()), (15, films.len()), "none twice");
        assert_eq!((list().len(), page.iter().map(|f| &f.1).collect::<HashSet<_>>().len()), (32, page.len()));
        // and the parts go by the words the Companion knows
        for p in list().iter().map(|p| p[0].as_str().unwrap()).filter(|p| !["clear", "reply", "think", "new", "old", "moves"].contains(p)) {
            assert_eq!(film::When::news(p).map(part).as_deref(), Some(p));
        }
        assert!(films_say_something());
    }
    fn films_say_something() -> bool {
        films().all(|f| f[2].as_str().is_some_and(|d| !d.is_empty() && d.chars().count() < 60))
    }

    #[test]
    fn choices_are_checked() {
        let ask = |v: Value| { let mut m = json!({}); settings(&v, &mut m); m };
        assert_eq!(ask(json!({"anim_likes": ["T1", "K0", "T1", "x", 5, "M3"], "anim_dislikes": [], "anim_off": ["door", "T1"]})), json!({"anim_likes": ["T1", "K0", "M3"], "anim_dislikes": [], "anim_off": ["door"]}));
        assert_eq!(ask(json!({"anim_play": "A8C"})), json!({"anim_play": "A8C"}));
        assert_eq!(ask(json!({"anim_play": 3})), json!({"anim_play": "K3"}));
        assert_eq!(ask(json!({"anim_play": 9, "anim_likes": "T1"})), json!({}));
        assert_eq!(ask(json!({"anim_play": "../x"})), json!({}));
    }

    #[test]
    fn what_is_told() {
        let (a, m) = News::new("reminder", "REMINDER", " Put the bins out\nDue now ").message();
        assert_eq!(m, json!({"t": "news", "id": a, "kind": "reminder", "head": "REMINDER", "text": "Put the bins out\nDue now", "btn": [], "alert": false}));
        assert_eq!((two_lines("Dentist\nin 10 min"), two_lines("Dentist")), ("Dentist\nIn 10 min".to_string(), "Dentist".into()));
        let (b, m) = News { done: Some(json!({})), ..News::new("timer", "ALARM", "x".repeat(900)).alert() }.message();
        assert!(b > a && m["btn"] == json!(["Done"]) && m["alert"] == true && m["text"].as_str().unwrap().len() == 600);
    }

    #[test]
    fn sounds_in_two_parts() {
        for s in film::ALL {
            let (a, z) = stretch(s, 0, None, None).unwrap();
            assert!(a == 0.0 && z > 0.0, "{}", s.id);
            match (s.wait, stretch(s, 1, Some(2), Some(0))) {
                (None, None) => {}
                (Some(w), Some((from, to))) => assert!(from == w.1 && from == z && to > from, "{}", s.id),
                _ => panic!("{}", s.id),
            }
        }
    }
}
