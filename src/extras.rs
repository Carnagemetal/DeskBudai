//! What the newer features share: list pages on the bot ("My day", "Server"), and telling you something.

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde_json::{Value, json};

use crate::app::hub;

/// The list pages as they were last sent, for a bot that connects later. For which one ("" all of them), and which page.
static BOARDS: Mutex<BTreeMap<(String, &'static str), Value>> = Mutex::new(BTreeMap::new());

/// One line of a list page. `tone`: 0 ordinary, 1 good, 2 take note, 3 bad.
pub fn row(name: &str, value: &str, side: &str, pct: Option<u8>, tone: u8) -> Value {
    let cut = |s: &str, n: usize| s.chars().take(n).collect::<String>();
    json!({"n": cut(name, 28), "v": cut(value, 60), "s": cut(side, 28), "p": pct, "c": tone})
}

/// Fill the bot's list page `id` ("day", "nas" or "notes"); sent when it has changed.
pub fn board(id: &'static str, title: &str, rows: Vec<Value>) {
    keep(id, page(id, title, rows));
}
fn page(id: &str, title: &str, rows: Vec<Value>) -> Value {
    json!({"t": "board", "id": id, "title": title, "rows": rows.into_iter().take(5).collect::<Vec<_>>()})
}
/// Send the bot `m` if it's not what it was sent last, and again when a bot connects.
pub fn keep(id: &'static str, m: Value) {
    let (mut b, k) = (BOARDS.lock().unwrap(), (String::new(), id));
    if b.get(&k) != Some(&m) {
        hub().send_device_json(m.clone());
        b.insert(k, m);
    }
}
/// The page `id` where each bot has its own, for this one (or the Companion).
pub fn board_on(bot: &str, id: &'static str, title: &str, rows: Vec<Value>) {
    let (mut b, k, m) = (BOARDS.lock().unwrap(), (bot.to_string(), id), page(id, title, rows));
    if b.get(&k) != Some(&m) {
        if bot == crate::bots::DESK {
            // (but not to one that has a page of its own up in its place)
            for d in hub().desk_ids().into_iter().filter(|d| !b.contains_key(&(own(d), id))) {
                hub().send_desk_to(&d, m.clone());
            }
        } else {
            hub().send_to(bot, m.clone());
        }
        b.insert(k, m);
    }
}
fn own(desk: &str) -> String {
    format!("own:{desk}")
}
/// A page for one Companion alone, in place of the one they share.
pub fn own_board(desk: &str, id: &'static str, title: &str, rows: Vec<Value>) {
    let (mut b, k, m) = (BOARDS.lock().unwrap(), (own(desk), id), page(id, title, rows));
    if b.get(&k) != Some(&m) {
        hub().send_desk_to(desk, m.clone());
        b.insert(k, m);
    }
}
/// Every Companion but these has the shared page again.
pub fn shared_again(id: &'static str, but: &[String]) {
    let mut b = BOARDS.lock().unwrap();
    let back: Vec<(String, &'static str)> = b.keys().filter(|(k, i)| *i == id && k.strip_prefix("own:").is_some_and(|d| !but.iter().any(|x| x == d))).cloned().collect();
    for k in back {
        b.remove(&k);
        if let Some(m) = b.get(&(crate::bots::DESK.to_string(), id)) {
            hub().send_desk_to(&k.0["own:".len()..], m.clone());
        }
    }
}
/// What this one should be showing.
pub fn boards(bot: &str) -> Vec<Value> {
    // (every Companion has the same)
    let pc = crate::companions::is(bot);
    let (mine, bot) = (own(bot), if pc { crate::bots::DESK } else { bot });
    let all = BOARDS.lock().unwrap();
    all.iter().filter(|((b, i), _)| *b == mine || (b.is_empty() || b == bot) && !(pc && all.contains_key(&(mine.clone(), *i)))).map(|(_, m)| m.clone()).collect()
}
/// Every page with private things on it, with nothing on it.
pub fn blanks() -> Vec<Value> {
    let pages = [("day", "Daily Planner"), ("nas", "Server"), ("notes", "Notes")];
    pages.iter().map(|(id, t)| page(id, t, vec![])).chain([json!({"t": "cc", "sessions": []})]).collect()
}

/// Something to tell you now: a message on the bot, with a sound and a face to go with it.
pub fn tell(text: &str, mood: &str, bad: bool) {
    tell_on(&[], text, mood, bad);
}
/// The same on these bots only (none named: all of them and the Companion). It can be about anything, so only bots that may
/// show private things get it. When none of those is there, it comes up on the Companion.
pub fn tell_on(on: &[String], text: &str, mood: &str, bad: bool) {
    tell_via(on, text, mood, bad, "");
}
/// A timer of yours has ended: heard in quiet hours too, if alarms are.
pub fn tell_timer_on(on: &[String], text: &str, mood: &str) {
    tell_via(on, text, mood, false, "alarm");
}
fn tell_via(on: &[String], text: &str, mood: &str, bad: bool, via: &str) {
    if crate::meeting::hold(on, text) {
        return;
    }
    tell_quietly_on(on, text, mood);
    to(on, json!({"t": "beep", "kind": if bad { "error" } else { "done" }, "via": via}));
}
/// An alarm, or an event about to start (`via` ""): a focus session's quiet can let it through.
pub fn tell_urgent_on(on: &[String], text: &str, mood: &str, via: &str) {
    if !crate::meeting::hushed() || crate::meeting::hushed_for_alarms() {
        if crate::meeting::hold(on, text) {
            return;
        }
        tell_quietly_on(on, text, mood);
        return to(on, alarm(via));
    }
    send(on, json!({"t": if text.contains('\n') || text.chars().count() > 60 { "reply" } else { "toast" }, "text": text}));
    if let Some(m) = crate::aicontrol::mood(mood) {
        send(on, json!({"t": "mood", "mood": m, "ms": 4000}));
    }
    send(on, alarm(via));
}
/// The sound for timers and alarms. (A bot without its new firmware only looks at "kind"; `via` is for quiet hours.)
fn alarm(via: &str) -> Value {
    json!({"t": "beep", "kind": "done", "of": "alarm", "via": via})
}
/// An alarm ringing again.
pub fn ring_again(on: &[String]) {
    let beep = alarm("alarm");
    if crate::meeting::hushed() && !crate::meeting::hushed_for_alarms() { send(on, beep) } else { to(on, beep) }
}
/// Something private, for these bots.
pub fn to(on: &[String], v: Value) {
    let mut v = v;
    if crate::meeting::hushed() {
        match v["t"].as_str().unwrap_or("") {
            "beep" | "mood" => return,
            "knock" => {
                v = as_note(&v);
                if crate::meeting::hold(on, v["text"].as_str().unwrap_or("")) {
                    return;
                }
            }
            "note" if crate::meeting::hold(on, v["text"].as_str().unwrap_or("")) => return,
            _ => {}
        }
    } else if v["t"] == "knock" && crate::focus::running() {
        // (on a break the ring is where a knock's words would come up)
        send(on, as_note(&v));
        v = json!({"t": "beep", "kind": "done"});
    }
    send(on, v);
}
/// A knock's words, as a card.
fn as_note(v: &Value) -> Value {
    let (title, line) = (v["title"].as_str().unwrap_or(""), v["line"].as_str().unwrap_or(""));
    json!({"t": "note", "text": if line.is_empty() { title.to_string() } else { format!("{title}: {line}") }})
}
fn send(on: &[String], v: Value) {
    let sent = hub().send_private(on, v.clone());
    if on.is_empty() || !sent || on.iter().any(|b| b == crate::bots::DESK) {
        hub().send_desk(v);
    }
}
/// A task you were waiting for is finished (`quiet`: its sound has been made).
pub fn tell_task(text: &str, mood: &str, quiet: bool) {
    let on = crate::bots::dest("task", &[]);
    if !quiet {
        tell_on(&on, text, mood, false);
    } else if !crate::meeting::hold(&on, text) {
        tell_quietly_on(&on, text, mood);
    }
}
/// The same without the sound: there's been one.
pub fn tell_quietly(text: &str, mood: &str, bad: bool) {
    // (something you just did has gone wrong: that can't wait)
    if !bad && crate::meeting::hold(&[], text) {
        return;
    }
    tell_quietly_on(&[], text, mood);
}
/// With its sound, even in a focus session's quiet (its own news).
pub fn tell_now(text: &str, mood: &str) {
    send(&[], json!({"t": if text.contains('\n') || text.chars().count() > 60 { "reply" } else { "toast" }, "text": text}));
    if let Some(m) = crate::aicontrol::mood(mood) {
        send(&[], json!({"t": "mood", "mood": m, "ms": 4000}));
    }
    send(&[], json!({"t": "beep", "kind": "done"}));
}
/// The same thing to these bots and to the Companion, each in its own words. (Whether it may be said now is seen to first.)
pub fn tell_each(on: &[String], text: &str, desk: Option<&str>, mood: &str) {
    let all = |t: &str| {
        let mut l = vec![json!({"t": if t.contains('\n') || t.chars().count() > 60 { "reply" } else { "toast" }, "text": t})];
        l.extend(crate::aicontrol::mood(mood).map(|m| json!({"t": "mood", "mood": m, "ms": 4000})));
        l.push(json!({"t": "beep", "kind": "done"}));
        l
    };
    if !on.is_empty() {
        for m in all(text) {
            hub().send_private(on, m);
        }
    }
    if let Some(t) = desk {
        for m in all(t) {
            hub().send_desk(m);
        }
    }
}
pub fn tell_quietly_on(on: &[String], text: &str, mood: &str) {
    to(on, json!({"t": if text.contains('\n') || text.chars().count() > 60 { "reply" } else { "toast" }, "text": text}));
    if let Some(m) = crate::aicontrol::mood(mood) {
        to(on, json!({"t": "mood", "mood": m, "ms": 4000}));
    }
}
