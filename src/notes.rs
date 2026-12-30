//! The Notes tab: to-do lists, notes and stickies, kept on this PC (deskbot_notes.json), with deadlines, reminders and
//! timers. What's in them never goes to the AI or the log.

use std::sync::Mutex;

use anyhow::{Result, anyhow, bail};
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::{info, warn};

use crate::app::hub;
use crate::extras::{board_on, row, tell_quietly_on};

const KINDS: [&str; 3] = ["list", "note", "sticky"];
const COLOURS: [&str; 6] = ["p", "y", "g", "r", "b", "o"];
const MOST_ITEMS: usize = 300;
const MOST_TASKS: usize = 300;
/// letters in a note, in a task and in a task's own note
const MOST_TEXT: usize = 20_000;
const TASK_TEXT: usize = 200;
const TASK_NOTE: usize = 2000;

/// When something is due, and how to be reminded of it. Tasks have one, and so do whole lists and notes.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct When {
    pub due: Option<NaiveDate>,
    pub at: Option<NaiveTime>,
    /// remind from this many minutes before; None: don't
    pub from: Option<u32>,
    /// and again every so many minutes, until it's done
    pub every: Option<u32>,
    /// "" a message with a sound, "say" said out loud too, "quiet" only the message
    pub how: String,
    /// reminders up to here have been given, or were already past when it was set
    pub told: Option<NaiveDateTime>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Task {
    pub id: u64,
    pub text: String,
    pub done: bool,
    pub note: String,
    /// its timer: how long it's set for, when it ends (unix time) while it runs, and the seconds left while it's paused
    pub mins: Option<u32>,
    pub ends: Option<i64>,
    pub left: Option<i64>,
    #[serde(flatten)]
    pub when: When,
}

/// A list, a note or a sticky.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Item {
    pub id: u64,
    pub kind: String,
    pub name: String,
    pub colour: String,
    /// what a note or a sticky says
    pub body: String,
    pub tasks: Vec<Task>,
    /// it's the one on the bot's Notes page
    pub bot: bool,
    /// it lies on the desktop too (the Windows Companion shows it), and there it's down to its title
    pub desk: bool,
    pub small: bool,
    /// the bots it's for (its page, reminders and timers); none: all of them
    pub bots: Vec<String>,
    /// when what it says was last changed (seconds since 1970; 0 for one from before this was kept)
    pub edited: i64,
    #[serde(flatten)]
    pub when: When,
}

impl When {
    /// The moment it's due: a day without a time counts from nine in the morning, as in the calendar.
    fn moment(&self) -> Option<NaiveDateTime> {
        Some(self.due?.and_time(self.at.unwrap_or(NaiveTime::from_hms_opt(9, 0, 0)?)))
    }
    /// Overdue: from a minute after its time, or the day after a day without one.
    fn late(&self, now: NaiveDateTime) -> bool {
        self.due.is_some_and(|d| self.at.map_or(d < now.date(), |t| d.and_time(t) + Duration::minutes(1) <= now))
    }
    /// The latest reminder there should have been by now, and whether it's one of the repeats. `ends`: they stop once it's due.
    fn slot(&self, now: NaiveDateTime, ends: bool) -> Option<(NaiveDateTime, bool)> {
        let (due, from) = (self.moment()?, self.from?);
        let start = due - Duration::minutes(from as i64);
        if now < start {
            return None;
        }
        let first = if now >= due { due } else { start };
        let Some(every) = self.every.filter(|e| *e > 0) else { return Some((first, false)) };
        let upto = if ends { now.min(due) } else { now };
        let again = start + Duration::minutes((upto - start).num_minutes() / every as i64 * every as i64);
        Some(if again > first { (again, true) } else { (first, false) })
    }
    /// The reminder to give now, if there is one.
    fn call(&self, now: NaiveDateTime, ends: bool, away: bool) -> Option<NaiveDateTime> {
        let (t, again) = self.slot(now, ends)?;
        // the repeats wait until somebody is back at the PC
        (self.told.is_none_or(|x| x < t) && !(again && away)).then_some(t)
    }
    /// Its day and time in words: "due today at 17:00".
    fn words(&self, now: NaiveDateTime) -> String {
        let Some(d) = self.due else { return String::new() };
        let day = match (d - now.date()).num_days() {
            0 => "today".to_string(),
            1 => "tomorrow".into(),
            -1 => "yesterday".into(),
            2..=6 => d.format("%A").to_string(),
            _ => d.format("%-d %B").to_string(),
        };
        let time = self.at.map(|t| format!(" at {}", t.format("%-H:%M"))).unwrap_or_default();
        format!("{} {day}{time}", if self.late(now) { "was due" } else { "due" })
    }
    /// The same for the bot's page, where the time left on a timer has to fit beside it: "Due Fri 17:00".
    fn short(&self, now: NaiveDateTime) -> String {
        let Some(d) = self.due else { return String::new() };
        let day = match (d - now.date()).num_days() {
            0 => "today".to_string(),
            1 => "tomorrow".into(),
            -6..=6 => d.format("%a").to_string(),
            _ => d.format("%-d %b").to_string(),
        };
        let time = self.at.map(|t| format!(" {}", t.format("%-H:%M"))).unwrap_or_default();
        format!("{} {day}{time}", if self.late(now) { "Was due" } else { "Due" })
    }
    /// The same for its label, as the app has it: "Due today 17:00", "Overdue: yesterday". Nothing without a deadline.
    fn label(&self, now: NaiveDateTime) -> String {
        let Some(d) = self.due else { return String::new() };
        let late = self.late(now);
        let day = match (d - now.date()).num_days() {
            0 => "today".to_string(),
            1 => "tomorrow".into(),
            -1 => "yesterday".into(),
            _ => d.format("%a %-d %b").to_string(),
        };
        let time = self.at.map(|t| format!(" {}", t.format("%H:%M"))).unwrap_or_default();
        format!("{} {day}{time}", if late { "Overdue:" } else { "Due" })
    }
    /// The same for under the eyes: "Due in 30 minutes", "Due now", and otherwise its day and time.
    fn soon(&self, now: NaiveDateTime) -> String {
        if let (Some(d), Some(t)) = (self.due, self.at) {
            let mins = ((d.and_time(t) - now).num_seconds() + 59).div_euclid(60);
            let left = |n: i64, what: &str| format!("Due in {n} {what}{}", if n == 1 { "" } else { "s" });
            match mins {
                0 if !self.late(now) => return "Due now".into(),
                1..=59 => return left(mins, "minute"),
                60..=720 if mins % 60 == 0 => return left(mins / 60, "hour"),
                _ => {}
            }
        }
        let w = self.words(now);
        w.get(..1).map(|c| c.to_uppercase() + &w[1..]).unwrap_or_default()
    }
}

fn path() -> std::path::PathBuf {
    hub().config_path().with_file_name("deskbot_notes.json")
}
fn load(path: &std::path::Path) -> Result<Vec<Item>> {
    crate::files::load(path).map_err(|e| anyhow!("your notes: {e}"))
}
fn save(path: &std::path::Path, l: &[Item]) -> Result<()> {
    Ok(crate::files::write(path, &serde_json::to_string_pretty(l)?)?)
}
/// Look at the notes or change them, and save what's changed. `sure`: a change that can't be saved isn't made.
fn with<T>(sure: bool, f: impl FnOnce(&mut Vec<Item>) -> Result<T>) -> Result<T> {
    static ALL: Mutex<Option<Vec<Item>>> = Mutex::new(None);
    let mut g = ALL.lock().unwrap();
    let l = match &mut *g {
        Some(l) => l,
        none => none.insert(load(&path())?),
    };
    let was = l.clone();
    let out = f(l);
    if *l != was && let Err(e) = save(&path(), l) {
        warn!("notes: can't save: {e}");
        if sure {
            *l = was;
            bail!("that couldn't be saved on the PC ({e})");
        }
    }
    out
}

/// What Undo brings back: the last thing deleted, turned into the other kind or removed from a list.
#[derive(Clone, Debug)]
enum Before {
    /// its place, and all of it
    Deleted(usize, Item),
    /// as it was, and as it became
    Turned(Item, Item),
    /// the list it was in, and its place there
    Removed(u64, usize, Task),
}
#[derive(Clone, Debug, Default)]
struct Past {
    before: Option<Before>,
    /// the highest number there has been: one that's gone is never given to something else
    high: u64,
}
static PAST: Mutex<Past> = Mutex::new(Past { before: None, high: 0 });

impl Past {
    fn seen(&mut self, l: &[Item]) {
        self.high = l.iter().flat_map(|i| i.tasks.iter().map(|t| t.id).chain([i.id])).fold(self.high, u64::max);
    }
    fn new_id(&mut self) -> u64 {
        self.high += 1;
        self.high
    }
}
impl Item {
    /// A list that's been finished. An empty one hasn't: there's been nothing to do.
    fn finished(&self) -> bool {
        self.kind == "list" && !self.tasks.is_empty() && self.tasks.iter().all(|t| t.done)
    }
}
fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// A line as a task: what doesn't fit goes in the task's note.
fn split(line: &str) -> (String, String) {
    if line.chars().count() <= TASK_TEXT {
        return (line.into(), String::new());
    }
    let first = cut(line, TASK_TEXT);
    // between two words, unless there's hardly a word before that
    let at = first.rfind(char::is_whitespace).filter(|n| *n > first.len() / 2).unwrap_or(first.len());
    (line[..at].trim_end().into(), line[at..].trim_start().into())
}

/// Put the new values into `when`. Reminders that would already have been given don't all come at once.
fn set_when(w: &mut When, v: &Value, now: NaiveDateTime) -> Result<()> {
    let was = w.clone();
    let text = |k: &str| v[k].as_str().filter(|t| !t.is_empty());
    if v.get("due").is_some() {
        let day = |t: &str| t.parse::<NaiveDate>().ok().filter(|d| (2000..2200).contains(&d.year()));
        w.due = text("due").map(|t| day(t).ok_or_else(|| anyhow!("that date doesn't look right"))).transpose()?;
    }
    if v.get("at").is_some() {
        w.at = text("at").map(|t| NaiveTime::parse_from_str(&cut(t, 5), "%H:%M").map_err(|_| anyhow!("that time doesn't look right"))).transpose()?;
    }
    let mins = |k: &str, most: u64| v[k].as_u64().map(|n| n.min(most) as u32);
    if v.get("from").is_some() {
        w.from = mins("from", 28 * 24 * 60);
    }
    if v.get("every").is_some() {
        w.every = mins("every", 7 * 24 * 60).filter(|n| *n >= 5);
    }
    if let Some(h) = v["how"].as_str() {
        w.how = if ["say", "quiet"].contains(&h) { h.into() } else { String::new() };
    }
    if (was.due, was.at, was.from, was.every) != (w.due, w.at, w.from, w.every) {
        w.told = Some(now);
    }
    Ok(())
}

/// What a change to a task leads to on the bot.
#[derive(Debug, PartialEq)]
enum Joy {
    No,
    Task,
    List,
}

/// Change something, and say what's now chosen: (item, task). `unix` is the same moment as `now`.
fn change(l: &mut Vec<Item>, past: &mut Past, v: &Value, now: NaiveDateTime, unix: i64) -> Result<(u64, u64, Joy)> {
    past.seen(l);
    let finished: Vec<u64> = l.iter().filter(|i| i.finished()).map(|i| i.id).collect();
    let says = |i: &Item| (i.name.clone(), i.body.clone(), i.tasks.iter().map(|t| (t.text.clone(), t.note.clone(), t.done)).collect::<Vec<_>>());
    let before: std::collections::HashMap<u64, _> = l.iter().map(|i| (i.id, says(i))).collect();
    let r = change_one(l, past, v, now, unix)?;
    if v["op"] != "undo" {
        for i in l.iter_mut().filter(|i| before.get(&i.id) != Some(&says(i))) {
            i.edited = unix;
        }
    }
    // a finished list with something to do again: the reminders that passed meanwhile aren't news
    for i in l.iter_mut().filter(|i| finished.contains(&i.id) && !i.finished()) {
        i.when.told = Some(now);
    }
    Ok(r)
}
/// Each bot has one Notes page: the one at `at` takes the place of any other on the same bot.
fn one_page(l: &mut [Item], at: usize) {
    let mine = l[at].bots.clone();
    l.iter_mut().enumerate().filter(|(n, i)| *n != at && crate::bots::overlap(&i.bots, &mine)).for_each(|(_, i)| i.bot = false);
}
fn change_one(l: &mut Vec<Item>, past: &mut Past, v: &Value, now: NaiveDateTime, unix: i64) -> Result<(u64, u64, Joy)> {
    let op = v["op"].as_str().unwrap_or("");
    let gone = || anyhow!("that one has gone already");
    if op == "add" {
        let kind = v["kind"].as_str().filter(|k| KINDS.contains(k)).ok_or_else(|| anyhow!("a list, a note or a sticky?"))?;
        if l.len() >= MOST_ITEMS {
            bail!("that's {MOST_ITEMS} already: delete some first");
        }
        let id = past.new_id();
        let colour = match kind { "list" => "p", "note" => "g", _ => "y" };
        l.insert(0, Item { id, kind: kind.into(), colour: colour.into(), desk: kind == "sticky", bots: v["bots"].as_array().map(|b| b.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(), ..Item::default() });
        return Ok((id, 0, Joy::No));
    }
    if op == "undo" {
        let id = match past.before.take().ok_or_else(|| anyhow!("there's nothing to undo"))? {
            Before::Deleted(at, old) => {
                let id = old.id;
                let at = at.min(l.len());
                l.insert(at, old);
                if l[at].bot {
                    one_page(l, at);
                }
                id
            }
            Before::Turned(old, new) => {
                let at = l.iter().position(|i| i.id == old.id).ok_or_else(gone)?;
                let i = &mut l[at];
                if (&i.kind, &i.body, &i.tasks) == (&new.kind, &new.body, &new.tasks) {
                    // its name, colour and so on may have changed since: those stay
                    (i.kind, i.body, i.tasks) = (old.kind, old.body, old.tasks);
                    i.id
                } else {
                    // it's been worked on since: both are kept
                    let id = past.new_id();
                    let name = cut(&format!("{}, as it was", if old.name.is_empty() { "Untitled" } else { &old.name }), 60);
                    l.insert(at, Item { id, name, bot: false, desk: false, when: When::default(), ..old });
                    id
                }
            }
            Before::Removed(list, at, task) => {
                let i = l.iter_mut().find(|i| i.id == list).ok_or_else(gone)?;
                if i.tasks.len() >= MOST_TASKS {
                    bail!("that list is full");
                }
                i.tasks.insert(at.min(i.tasks.len()), task);
                list
            }
        };
        return Ok((id, 0, Joy::No));
    }
    let id = v["id"].as_u64().ok_or_else(gone)?;
    let at = l.iter().position(|i| i.id == id).ok_or_else(gone)?;
    match op {
        "set" => {
            if let Some(on) = v["bot"].as_bool() {
                l[at].bot = on;
            }
            if v["bots"].is_array() {
                l[at].bots = v["bots"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
            }
            if l[at].bot {
                one_page(l, at);
            }
            // `base`: the texts this page knew. If there's another by now, it was written in another window: it's kept too
            let i = &l[at];
            let other = v["base"].as_array().zip(v["body"].as_str()).is_some_and(|(b, new)| !i.body.trim().is_empty() && i.body != cut(new, MOST_TEXT) && !b.iter().any(|b| b.as_str() == Some(&i.body)));
            if other {
                let name = cut(&format!("{}, other version", if i.name.is_empty() { "Untitled" } else { &i.name }), 60);
                let copy = Item { id: past.new_id(), name, bot: false, desk: false, when: When::default(), ..i.clone() };
                l.insert(at + 1, copy);
            }
            let i = &mut l[at];
            if let Some(t) = v["name"].as_str() {
                i.name = cut(t.trim(), 60);
            }
            if let Some(t) = v["body"].as_str() {
                i.body = cut(t, MOST_TEXT);
            }
            if let Some(c) = v["colour"].as_str().filter(|c| COLOURS.contains(c)) {
                i.colour = c.into();
            }
            if let Some(on) = v["desk"].as_bool() {
                // it opens in full
                (i.desk, i.small) = (on, i.small && i.desk && on);
            }
            if let Some(s) = v["small"].as_bool() {
                i.small = s;
            }
            set_when(&mut i.when, v, now)?;
            Ok((id, 0, Joy::No))
        }
        "delete" => {
            past.before = Some(Before::Deleted(at, l.remove(at)));
            Ok((l.get(at.min(l.len().max(1) - 1)).map_or(0, |i| i.id), 0, Joy::No))
        }
        "copy" => {
            if l.len() >= MOST_ITEMS {
                bail!("that's {MOST_ITEMS} already: delete some first");
            }
            let mut c = l[at].clone();
            (c.id, c.bot, c.desk, c.name) = (past.new_id(), false, false, cut(&format!("{} copy", c.name), 60));
            for t in &mut c.tasks {
                (t.id, t.ends, t.left) = (past.new_id(), None, None);
            }
            let id = c.id;
            l.insert(at + 1, c);
            Ok((id, 0, Joy::No))
        }
        "turn" => {
            let old = l[at].clone();
            let i = &mut l[at];
            if i.kind == "list" {
                i.body = i.tasks.iter().map(|t| format!("{}{}", if t.done { "✓ " } else { "" }, t.text)).collect::<Vec<_>>().join("\n");
                if i.body.chars().count() > MOST_TEXT {
                    bail!("that's too long for a note");
                }
                i.tasks.clear();
                i.kind = "note".into();
            } else {
                let lines: Vec<&str> = i.body.lines().map(str::trim).filter(|t| !t.is_empty()).collect();
                if lines.len() > MOST_TASKS {
                    bail!("a list can have {MOST_TASKS} tasks: this has {} lines", lines.len());
                }
                i.tasks = lines.iter().map(|t| {
                    let (text, note) = split(t.trim_start_matches("✓ "));
                    if note.chars().count() > TASK_NOTE {
                        bail!("one of its paragraphs is too long for a task");
                    }
                    Ok(Task { id: past.new_id(), text, note, done: t.starts_with("✓ "), ..Task::default() })
                }).collect::<Result<_>>()?;
                i.body.clear();
                i.kind = "list".into();
            }
            past.before = Some(Before::Turned(old, l[at].clone()));
            Ok((id, 0, Joy::No))
        }
        "task" => {
            if l[at].kind != "list" {
                bail!("only a list has tasks");
            }
            let text = cut(v["text"].as_str().unwrap_or("").trim(), TASK_TEXT);
            if text.is_empty() {
                bail!("say what there is to do");
            }
            if l[at].tasks.len() >= MOST_TASKS {
                bail!("that's {MOST_TASKS} already: start another list");
            }
            let n = past.new_id();
            l[at].tasks.push(Task { id: n, text, ..Task::default() });
            Ok((id, n, Joy::No))
        }
        _ => {
            let tid = v["task"].as_u64().ok_or_else(gone)?;
            let n = l[at].tasks.iter().position(|t| t.id == tid).ok_or_else(gone)?;
            let t = &mut l[at].tasks[n];
            match op {
                "edit" => {
                    if let Some(x) = v["text"].as_str().map(str::trim).filter(|x| !x.is_empty()) {
                        t.text = cut(x, TASK_TEXT);
                    }
                    if let Some(x) = v["note"].as_str() {
                        t.note = cut(x.trim(), TASK_NOTE);
                    }
                    set_when(&mut t.when, v, now)?;
                }
                "tick" => {
                    let on = v["done"].as_bool().unwrap_or(!t.done);
                    let news = on && !t.done;
                    t.done = on;
                    if on {
                        (t.ends, t.left) = (None, None);
                    } else {
                        t.when.told = Some(now);
                    }
                    let joy = if !news { Joy::No } else if l[at].tasks.iter().all(|t| t.done) { Joy::List } else { Joy::Task };
                    return Ok((id, tid, joy));
                }
                "timer" => match v["do"].as_str().unwrap_or("") {
                    "start" => {
                        let m = v["mins"].as_u64().unwrap_or(25).clamp(1, 600) as u32;
                        (t.mins, t.ends, t.left) = (Some(m), Some(unix + m as i64 * 60), None);
                    }
                    "pause" => {
                        if let Some(e) = t.ends.take() {
                            t.left = Some((e - unix).max(1));
                        }
                    }
                    "resume" => {
                        if let Some(s) = t.left.take() {
                            t.ends = Some(unix + s);
                        }
                    }
                    _ => (t.ends, t.left) = (None, None),
                },
                "move" => {
                    let to = if v["up"] == true { n.checked_sub(1) } else { Some(n + 1).filter(|m| *m < l[at].tasks.len()) };
                    if let Some(m) = to {
                        l[at].tasks.swap(n, m);
                    }
                }
                "send" => {
                    let to = l.iter().position(|i| Some(i.id) == v["to"].as_u64() && i.kind == "list").ok_or_else(gone)?;
                    if to != at {
                        if l[to].tasks.len() >= MOST_TASKS {
                            bail!("that list is full");
                        }
                        let t = l[at].tasks.remove(n);
                        l[to].tasks.push(t);
                        return Ok((id, 0, Joy::No));
                    }
                }
                "remove" => {
                    past.before = Some(Before::Removed(id, n, l[at].tasks.remove(n)));
                    return Ok((id, 0, Joy::No));
                }
                _ => bail!("that doesn't look right"),
            }
            Ok((id, tid, Joy::No))
        }
    }
}

/// Everything, for the app.
pub fn state() -> Result<Value> {
    Ok(json!({"items": with(false, |l| Ok(l.clone()))?, "now": crate::usage::now()}))
}

/// A change from the app. Returns everything as it is now, and what to show.
pub fn act(v: &Value) -> Result<Value> {
    let now = Local::now();
    // only bots there are; a new one goes where new ones of its kind go
    let mut v = v.clone();
    if v["bots"].is_array() {
        v["bots"] = json!(crate::bots::tidy(&v["bots"]));
    } else if v["op"] == "add" {
        v["bots"] = json!(crate::bots::usual(if v["kind"] == "list" { "list" } else { "note" }));
    }
    let v = &v;
    let (id, task, joy) = {
        // all of it or nothing
        let mut past = PAST.lock().unwrap();
        let mut kept = past.clone();
        let r = with(true, |l| {
            let mut new = l.clone();
            let r = change(&mut new, &mut kept, v, now.naive_local(), now.timestamp())?;
            *l = new;
            Ok(r)
        })?;
        *past = kept;
        r
    };
    // hearts for a finished list too, if it can't celebrate (it's switched off, or has only just done it)
    if joy != Joy::No && !(joy == Joy::List && crate::party::after("done", std::time::Duration::from_millis(300))) {
        hub().send_device_json(json!({"t": "mood", "mood": crate::aicontrol::mood("love"), "ms": 2500}));
    }
    changed();
    let mut s = state()?;
    (s["id"], s["task"]) = (json!(id), json!(task));
    Ok(s)
}
fn changed() {
    show();
    to_desk(false);
    hub().event(json!({"k": "notes"}));
}

/// A word, in pieces if it's longer than a line.
fn pieces(w: &str, n: usize) -> Vec<String> {
    let c: Vec<char> = w.chars().collect();
    c.chunks(n).map(|c| c.iter().collect()).collect()
}
/// Words in lines of at most `n` letters.
fn lines(text: &str, n: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let mut now = String::new();
        for w in l.split_whitespace().flat_map(|w| pieces(w, n)) {
            if !now.is_empty() && now.chars().count() + 1 + w.chars().count() > n {
                out.push(std::mem::take(&mut now));
            }
            if !now.is_empty() {
                now.push(' ');
            }
            now.push_str(&w);
        }
        out.push(now);
    }
    out
}

/// The bot's Notes page: what's still to do first. It has room for five lines.
fn page(i: &Item, now: NaiveDateTime, unix: i64) -> (String, Vec<Value>) {
    let title = if i.name.is_empty() { "Notes".to_string() } else { cut(&i.name, 24) };
    if i.kind != "list" {
        let l = lines(&i.body, 20);
        let more = l.len() > 5;
        let rows = l.iter().take(5).enumerate().map(|(n, t)| row("", &if more && n == 4 { format!("{t}…") } else { t.clone() }, "", None, 0)).collect();
        return (title, rows);
    }
    let todo: Vec<&Task> = i.tasks.iter().filter(|t| !t.done).collect();
    if todo.is_empty() {
        let rows = if i.tasks.is_empty() { vec![] } else { vec![row("Finished", "All done", &format!("{} of {0}", i.tasks.len()), None, 1)] };
        return (title, rows);
    }
    let room = if todo.len() > 5 { 4 } else { 5 };
    let mut rows: Vec<Value> = todo.iter().take(room).map(|t| {
        let soon = t.when.due.is_some_and(|d| d <= now.date());
        let left = t.ends.map(|e| (e - unix).max(0)).or(t.left).map(|s| format!("{}m {}", (s + 59) / 60, if t.ends.is_some() { "left" } else { "paused" }));
        let name = if t.when.due.is_some() { t.when.short(now) } else { "To do".into() };
        row(&name, &t.text, &left.unwrap_or_default(), None, if t.when.late(now) { 3 } else if soon { 2 } else { 0 })
    }).collect();
    if todo.len() > room {
        rows.push(row("", &format!("and {} more", todo.len() - room), "", None, 0));
    }
    (title, rows)
}
fn show() {
    let now = Local::now();
    let known = crate::bots::ids();
    // (the Companion has the first one that's on a page, whichever bot it's on)
    for bot in known.iter().map(String::as_str).chain([crate::bots::DESK]) {
        // (one that has come from another screen, while it's up)
        // (the Companions share a page; one that has a visiting note is given that after)
        let came = crate::links::note_on(bot).filter(|_| bot != crate::bots::DESK);
        let mine = |i: &&Item| if came.is_some() { came == Some(i.id) } else { i.bot && (bot == crate::bots::DESK || crate::bots::is_for(&i.bots, bot, &known)) };
        let (title, rows) = match with(false, |l| Ok(l.iter().find(mine).map(|i| page(i, now.naive_local(), now.timestamp())))) {
            Ok(p) => p.unwrap_or(("Notes".into(), vec![])),
            Err(_) => return, // tried again in a moment
        };
        board_on(bot, "notes", &title, rows);
    }
    let came = crate::links::notes_on_desks();
    for (desk, item) in &came {
        // (one that has been deleted meanwhile leaves an empty page, not its words)
        if let Ok(p) = with(false, |l| Ok(l.iter().find(|i| i.id == *item).map(|i| page(i, now.naive_local(), now.timestamp())))) {
            let (title, rows) = p.unwrap_or(("Notes".into(), vec![]));
            crate::extras::own_board(desk, "notes", &title, rows);
        }
    }
    crate::extras::shared_again("notes", &came.into_iter().map(|c| c.0).collect::<Vec<_>>());
}
/// Which note or list this screen has on its page.
pub fn shown_on(bot: &str) -> Option<u64> {
    crate::links::note_on(bot).or_else(|| {
        let bot = if crate::companions::is(bot) { crate::bots::DESK } else { bot };
        let known = crate::bots::ids();
        with(false, |l| Ok(l.iter().find(|i| i.bot && (bot == crate::bots::DESK || crate::bots::is_for(&i.bots, bot, &known))).map(|i| i.id))).ok()?
    })
}
/// The bots have changed: what each one shows is worked out again.
pub fn again() {
    show();
}

/// What the Windows Companion shows on the desktop: whatever is switched on for it. `dark`: how they all look.
fn stickies(l: &[Item], dark: bool, now: NaiveDateTime) -> Value {
    // (what its label says, and whether it's red)
    let due = |w: &When, done: bool| (if done { String::new() } else { w.label(now) }, w.due.is_some_and(|d| d <= now.date()));
    let items: Vec<Value> = l.iter().filter(|i| i.desk).map(|i| {
        let list = i.kind == "list";
        let tasks: Vec<Value> = i.tasks.iter().map(|t| {
            let (due, soon) = due(&t.when, t.done);
            json!({"id": t.id, "text": t.text, "done": t.done, "due": due, "soon": soon, "ends": t.ends, "left": t.left})
        }).collect();
        let (due, soon) = due(&i.when, i.finished());
        // more of a long note than there's room for isn't sent
        json!({"id": i.id, "list": list, "name": i.name, "colour": i.colour, "small": i.small, "body": cut(&i.body, 1500), "due": due, "soon": soon, "tasks": tasks})
    }).collect();
    json!({"t": "stickies", "dark": dark, "items": items})
}
/// Give them to the companion, and only to it. `again`: also when nothing has changed since the last time (it has just started).
pub fn to_desk(again: bool) {
    static SENT: Mutex<Value> = Mutex::new(Value::Null);
    // held until it has gone, so that an older one can't come after a newer one
    let mut sent = SENT.lock().unwrap();
    let dark = hub().cfg().desktop.dark_stickies;
    let Ok(m) = with(false, |l| Ok(stickies(l, dark, Local::now().naive_local()))) else { return };
    if again || *sent != m {
        hub().send_desk(m.clone());
        *sent = m;
    }
}
/// What clicking on one on the desktop changes, as a change like the app's. Nothing else can be asked for from there.
fn clicked(v: &Value) -> Option<Value> {
    let id = v["id"].as_u64()?;
    match v["do"].as_str()? {
        "tick" => Some(json!({"op": "tick", "id": id, "task": v["task"].as_u64()?, "done": v["done"].as_bool()?})),
        "close" => Some(json!({"op": "set", "id": id, "desk": false})),
        "small" => Some(json!({"op": "set", "id": id, "small": v["on"].as_bool()?})),
        _ => None,
    }
}
/// One of them was clicked.
pub fn from_desk(v: &Value) {
    if clicked(v).is_none_or(|c| act(&c).is_err()) {
        to_desk(true); // it has gone, or changed meanwhile: show what there is
    }
}

/// What a timer says before what it was for.
const UP: &str = "Time's up: ";
/// Something to say now.
#[derive(Debug, PartialEq)]
struct Call {
    /// the task (or what a timer says when it ends), and when it's due
    title: String,
    line: String,
    how: String,
    timer: bool,
    /// it's due, not just coming up
    hard: bool,
    /// the bots it's for
    on: Vec<String>,
    /// ticking it off, for a task on a list
    tick: Option<Value>,
}
impl Call {
    /// The eyes knock on the glass for it.
    fn knocks(&self, studio: bool) -> bool {
        !self.timer && self.how != "quiet" && !studio
    }
    fn text(&self) -> String {
        if self.line.is_empty() { return self.title.clone() }
        // a first letter that is more than one byte (an accent, an emoji) must not be split
        let mut c = self.line.chars();
        let first = c.next().map(|f| f.to_lowercase().collect::<String>()).unwrap_or_default();
        format!("{}: {}{}", self.title, first, c.as_str())
    }
}
/// The reminders and timers that have come up. They're noted as given, so with no bot or companion there (`heard`) they wait.
fn due(l: &mut [Item], now: NaiveDateTime, unix: i64, away: bool, heard: impl Fn(&[String]) -> bool) -> Vec<Call> {
    let mut out = vec![];
    let mut look = |w: &mut When, name: &str, ends: bool, on: &[String], tick: Option<Value>| {
        if heard(on) && let Some(t) = w.call(now, ends, away) {
            w.told = Some(t);
            out.push(Call { title: name.into(), line: w.soon(now), how: w.how.clone(), timer: false, hard: w.moment().is_some_and(|m| m <= now), on: on.to_vec(), tick });
        }
    };
    for i in l.iter_mut() {
        let list = i.kind == "list";
        for t in i.tasks.iter_mut().filter(|t| !t.done) {
            look(&mut t.when, &t.text, false, &i.bots, Some(json!({"op": "tick", "id": i.id, "task": t.id, "done": true})));
        }
        // a list is finished when its tasks are; a note or an empty list never is, so its reminders end at its deadline
        if !i.finished() {
            let name = if i.name.is_empty() { if list { "A list" } else { "A note" }.to_string() } else { i.name.clone() };
            look(&mut i.when, &name, !list || i.tasks.is_empty(), &i.bots, None);
        }
    }
    for (t, on) in l.iter_mut().flat_map(|i| { let on = i.bots.clone(); i.tasks.iter_mut().map(move |t| (t, on.clone())) }) {
        // one that ended while the PC was off or asleep isn't news after ten minutes
        if let Some(news) = t.ends.filter(|e| *e <= unix).map(|e| unix - e < 600).filter(|news| heard(&on) || !news) {
            t.ends = None;
            if news {
                out.push(Call { title: format!("{UP}{}", t.text), line: String::new(), how: t.when.how.clone(), timer: true, hard: true, on, tick: None });
            }
        }
    }
    out
}

/// The deadlines that have been said to be due today (and which day that was).
static TODAY: std::sync::Mutex<(Option<NaiveDate>, Vec<(u64, u64)>)> = std::sync::Mutex::new((None, Vec::new()));

/// What's due today and hasn't been said, told to the Companion: once a day each, from eight in the morning.
fn due_today(now: NaiveDateTime) {
    if now.time().hour() < 8 || !hub().desk_here() {
        return;
    }
    let today = now.date();
    let l = deadlines(today, today + chrono::Days::new(1));
    let mut told = TODAY.lock().unwrap();
    if told.0 != Some(today) {
        *told = (Some(today), vec![]);
    }
    let new: Vec<&Value> = l.iter().filter(|d| d["off"] != true && !told.1.contains(&(d["id"].as_u64().unwrap_or(0), d["task"].as_u64().unwrap_or(0)))).collect();
    let Some(first) = new.first() else { return };
    let by = match (new.len(), first["all_day"] == true, first["start"].as_str().and_then(|s| s.split_once('T'))) {
        (1, false, Some((_, at))) => format!("By {at}"),
        (1, _, _) => "Today".into(),
        (n, _, _) => format!("And {} more today", n - 1),
    };
    crate::news::tell(&[], crate::news::News::new("deadline", "DUE TODAY", format!("{}\n{by}", first["title"].as_str().unwrap_or(""))).alert());
    told.1.extend(new.iter().map(|d| (d["id"].as_u64().unwrap_or(0), d["task"].as_u64().unwrap_or(0))));
}

/// Reminders and timers. Looked at every couple of seconds.
pub async fn watch() {
    show();
    let mut looks = 0u32;
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let now = Local::now();
        // (not in the first moments: the Companion may still be on its way)
        looks += 1;
        if looks % 30 == 15 {
            due_today(now.naive_local());
        }
        let away = crate::watch::pc_idle_secs().is_some_and(|s| s >= 300);
        let heard = |on: &[String]| hub().anyone(on);
        let Ok((calls, ended)) = with(false, |l| {
            let was = l.iter().flat_map(|i| &i.tasks).filter(|t| t.ends.is_some()).count();
            let c = due(l, now.naive_local().with_nanosecond(0).unwrap_or_default(), now.timestamp(), away, heard);
            Ok((c, was != l.iter().flat_map(|i| &i.tasks).filter(|t| t.ends.is_some()).count()))
        }) else { continue };
        if ended || !calls.is_empty() {
            changed();
        } else {
            show(); // the time left, and "today" turning into "yesterday"
            to_desk(false);
        }
        for (n, c) in calls.into_iter().enumerate() {
            if n > 0 {
                // one at a time, so each can be read
                tokio::time::sleep(std::time::Duration::from_secs(12)).await;
            }
            info!("notes: {}", if c.timer { "a timer has ended" } else { "a reminder" });
            let studio = crate::studio::on() || crate::meeting::hushed();
            let on = if c.timer { crate::bots::ringing(&crate::bots::dest("alarm", &c.on)) } else { crate::bots::dest("deadline", &c.on) };
            crate::news::tell(&on, match c.title.strip_prefix(UP).filter(|_| c.timer) {
                Some(what) => crate::news::News::new("timer", "TIME'S UP", what),
                None => crate::news::News { done: c.tick.clone(), ..crate::news::News::new("reminder", "REMINDER", format!("{}\n{}", c.title, c.line)) },
            });
            if c.knocks(studio) {
                crate::extras::to(&on, json!({"t": "knock", "hard": c.hard, "title": c.title, "line": c.line}));
                if c.how == "say" {
                    // once the words are there
                    tokio::time::sleep(std::time::Duration::from_millis(crate::knock::words(c.hard).1 as u64)).await;
                }
            } else if c.timer {
                if c.how == "quiet" { tell_quietly_on(&on, &c.text(), "wow") } else { crate::extras::tell_timer_on(&on, &c.text(), "wow") }
            } else {
                crate::extras::to(&on, json!({"t": "note", "text": c.text()}));
            }
            if c.how == "say" && !studio {
                hub().say_via(&on, &c.text(), if c.timer { "alarm" } else { "" });
            }
        }
    }
}

/// The deadlines on these days, for the Calendar tab.
pub fn deadlines(from: NaiveDate, to: NaiveDate) -> Vec<Value> {
    let mut out = vec![];
    let mut add = |w: &When, title: &str, list: &str, id: u64, task: u64, done: bool| {
        if let Some(d) = w.due.filter(|d| (from..to).contains(d)) {
            out.push(json!({"kind": "deadline", "id": id, "task": task, "title": title, "place": list, "off": done, "all_day": w.at.is_none(),
                "start": d.and_time(w.at.unwrap_or_default()).format("%Y-%m-%dT%H:%M").to_string()}));
        }
    };
    let _ = with(false, |l| {
        for i in l.iter() {
            let name = if i.name.is_empty() { "Untitled" } else { &i.name };
            add(&i.when, name, "", i.id, 0, i.finished());
            for t in &i.tasks {
                add(&t.when, &t.text, name, i.id, t.id, t.done);
            }
        }
        Ok(())
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(s: &str) -> NaiveDateTime {
        format!("2026-12-{s}:00").parse().unwrap()
    }
    /// Do these one after another, starting with nothing, at ten in the morning on the 23rd.
    fn all(ops: &[Value]) -> (Vec<Item>, Past) {
        let (mut l, mut b) = (vec![], Past::default());
        for o in ops {
            change(&mut l, &mut b, o, t("23T10:00"), 1000).unwrap();
        }
        (l, b)
    }
    fn shopping() -> Vec<Value> {
        vec![json!({"op": "add", "kind": "list"}), json!({"op": "set", "id": 1, "name": " Shopping "}), json!({"op": "task", "id": 1, "text": "Coffee"}), json!({"op": "task", "id": 1, "text": "Batteries"})]
    }
    #[test]
    fn lists_and_undo() {
        let (mut l, mut b) = all(&shopping());
        let mut go = |l: &mut Vec<Item>, v: Value| change(l, &mut b, &v, t("23T10:00"), 1000);
        assert_eq!((l[0].name.as_str(), l[0].tasks[1].id), ("Shopping", 3));
        assert_eq!(go(&mut l, json!({"op": "tick", "id": 1, "task": 2})).unwrap().2, Joy::Task);
        assert_eq!(go(&mut l, json!({"op": "tick", "id": 1, "task": 3})).unwrap().2, Joy::List);
        assert_eq!(go(&mut l, json!({"op": "tick", "id": 1, "task": 3, "done": true})).unwrap().2, Joy::No, "ticked already");
        go(&mut l, json!({"op": "tick", "id": 1, "task": 3, "done": false})).unwrap();
        // into a note and back
        go(&mut l, json!({"op": "turn", "id": 1})).unwrap();
        assert_eq!((l[0].kind.as_str(), l[0].body.as_str()), ("note", "✓ Coffee\nBatteries"));
        go(&mut l, json!({"op": "turn", "id": 1})).unwrap();
        assert_eq!(l[0].tasks.iter().map(|t| (t.text.as_str(), t.done)).collect::<Vec<_>>(), [("Coffee", true), ("Batteries", false)]);
        // a copy has ids of its own
        go(&mut l, json!({"op": "copy", "id": 1})).unwrap();
        let mut ids: Vec<u64> = l.iter().flat_map(|i| i.tasks.iter().map(|t| t.id).chain([i.id])).collect();
        ids.sort();
        ids.dedup();
        assert_eq!((l.len(), ids.len()), (2, 6));
        // deleted, and back in its place
        let was = l.clone();
        go(&mut l, json!({"op": "delete", "id": 1})).unwrap();
        assert_eq!(l.len(), 1);
        go(&mut l, json!({"op": "undo"})).unwrap();
        assert_eq!(l, was);
        assert!(go(&mut l, json!({"op": "undo"})).is_err());
        for bad in [json!({"op": "task", "id": 1, "text": " "}), json!({"op": "tick", "id": 1, "task": 99}), json!({"op": "set", "id": 77}), json!({"op": "add", "kind": "x"}), json!({"op": "set", "id": 1, "due": "soon"})] {
            assert!(go(&mut l, bad).is_err());
        }
    }
    #[test]
    fn moving() {
        let mut ops = shopping();
        ops.extend([json!({"op": "move", "id": 1, "task": 2, "up": false}), json!({"op": "move", "id": 1, "task": 2, "up": false}), json!({"op": "add", "kind": "list"}), json!({"op": "send", "id": 1, "task": 3, "to": 4})]);
        let (l, _) = all(&ops);
        assert_eq!((l[0].id, l[0].tasks[0].text.as_str(), l[1].tasks[0].text.as_str()), (4, "Batteries", "Coffee"));
        // one page on the bot
        let mut ops = ops.clone();
        ops.extend([json!({"op": "set", "id": 1, "bot": true}), json!({"op": "set", "id": 4, "bot": true})]);
        assert_eq!(all(&ops).0.iter().filter(|i| i.bot).map(|i| i.id).collect::<Vec<_>>(), [4]);
    }
    #[test]
    fn reminded() {
        let mut ops = shopping();
        ops.push(json!({"op": "edit", "id": 1, "task": 2, "due": "2026-12-23", "at": "17:00", "from": 120, "every": 30}));
        let (mut l, _) = all(&ops);
        let mut at = |s: &str, away: bool| due(&mut l, t(s), 0, away, |_: &[String]| true).into_iter().map(|c| c.text()).collect::<Vec<_>>();
        assert!(at("23T14:59", false).is_empty());
        assert_eq!(at("23T15:00", true), ["Coffee: due in 2 hours"], "the first one doesn't wait");
        assert!(at("23T15:29", false).is_empty());
        assert!(at("23T15:30", true).is_empty(), "nobody there");
        assert_eq!(at("23T15:40", false).len(), 1);
        assert_eq!(at("23T17:00", true), ["Coffee: due now"], "due: said to an empty room too");
        assert!(at("23T17:00", false).is_empty());
        assert_eq!(at("23T17:30", false), ["Coffee: was due today at 17:00"]);
        // the PC was off all night: once, not twenty times
        assert_eq!(at("24T09:10", false).len(), 1);
        assert!(at("24T09:11", false).is_empty());
        l[0].tasks[0].done = true;
        assert!(due(&mut l, t("24T12:00"), 0, false, |_: &[String]| true).is_empty());
    }
    #[test]
    fn deadlines_without_a_time() {
        let mut ops = shopping();
        ops.push(json!({"op": "set", "id": 1, "due": "2026-12-24", "from": 1440}));
        let (mut l, _) = all(&ops);
        // it should have been said at nine: not the moment it's set, but on the day
        assert!(due(&mut l, t("23T10:00"), 0, false, |_: &[String]| true).is_empty());
        assert_eq!(due(&mut l, t("24T09:00"), 0, false, |_: &[String]| true)[0].text(), "Shopping: due today");
        assert!(due(&mut l, t("25T09:00"), 0, false, |_: &[String]| true).is_empty(), "once is enough");
        assert!(!l[0].when.late(t("24T23:00")) && l[0].when.late(t("25T00:00")));
        // a note's reminders stop at its deadline
        let w = When { due: NaiveDate::from_ymd_opt(2026, 12, 24), from: Some(60), every: Some(30), ..When::default() };
        assert_eq!(w.slot(t("24T15:00"), true), Some((t("24T09:00"), false)));
        assert_eq!(w.slot(t("24T15:10"), false), Some((t("24T15:00"), true)));
    }
    #[test]
    fn knocking() {
        let w = |at: Option<(u32, u32)>, how: &str| When { due: NaiveDate::from_ymd_opt(2026, 12, 24), at: at.and_then(|a| NaiveTime::from_hms_opt(a.0, a.1, 0)), from: Some(120), every: Some(30), how: how.into(), ..When::default() };
        // gentle while it's coming up, insistent from the moment it's due
        let mut l = all(&shopping()).0;
        l[0].tasks[0].when = w(Some((17, 0)), "");
        let got: Vec<_> = ["15:00", "15:30", "16:30", "17:00", "17:30"].iter().flat_map(|h| due(&mut l, t(&format!("24T{h}")), 0, false, |_: &[String]| true)).map(|c| (c.line, c.hard)).collect();
        assert_eq!(got, [("Due in 2 hours".to_string(), false), ("Due today at 17:00".into(), false), ("Due in 30 minutes".into(), false), ("Due now".into(), true), ("Was due today at 17:00".into(), true)]);
        assert_eq!((w(Some((17, 0)), "").soon(t("24T16:59")), w(None, "").soon(t("24T09:00")), w(None, "").soon(t("23T09:00"))), ("Due in 1 minute".into(), "Due today".into(), "Due tomorrow".into()));
        // not in Studio mode, not for "Message only", and a timer has its own way
        let c = |how: &str, timer| Call { title: "Send the invoice".into(), line: "Due now".into(), how: how.into(), timer, hard: true, on: vec![], tick: None };
        assert!(c("", false).knocks(false) && c("say", false).knocks(false) && !c("", false).knocks(true) && !c("quiet", false).knocks(false) && !c("", true).knocks(false));
        assert_eq!(c("", false).text(), "Send the invoice: due now");
    }
    #[test]
    fn timers() {
        let mut ops = shopping();
        ops.push(json!({"op": "timer", "id": 1, "task": 2, "do": "start", "mins": 25}));
        let (mut l, mut b) = all(&ops);
        let go = |l: &mut Vec<Item>, b: &mut _, what: &str, unix| change(l, b, &json!({"op": "timer", "id": 1, "task": 2, "do": what}), t("23T10:00"), unix).unwrap();
        go(&mut l, &mut b, "pause", 1060);
        assert_eq!((l[0].tasks[0].ends, l[0].tasks[0].left), (None, Some(1440)));
        assert!(due(&mut l, t("23T12:00"), 9000, false, |_: &[String]| true).is_empty());
        go(&mut l, &mut b, "resume", 9000);
        assert!(due(&mut l, t("23T12:00"), 10439, false, |_: &[String]| true).is_empty());
        assert_eq!(due(&mut l, t("23T12:00"), 10440, false, |_: &[String]| true), [Call { title: "Time's up: Coffee".into(), line: String::new(), how: String::new(), timer: true, hard: true, on: vec![], tick: None }]);
        assert!(due(&mut l, t("23T12:00"), 10441, false, |_: &[String]| true).is_empty());
    }
    #[test]
    fn on_the_bot() {
        let mut ops = shopping();
        ops.push(json!({"op": "edit", "id": 1, "task": 3, "due": "2026-12-22"}));
        ops.extend((0..4).map(|n| json!({"op": "task", "id": 1, "text": format!("Thing {n}")})));
        let (mut l, _) = all(&ops);
        let (title, r) = page(&l[0], t("23T10:00"), 1000);
        assert_eq!((title.as_str(), r.len()), ("Shopping", 5));
        assert_eq!((r[1]["n"].as_str(), r[1]["c"].as_u64(), r[4]["v"].as_str()), (Some("Was due Tue"), Some(3), Some("and 2 more")));
        l[0].tasks.iter_mut().for_each(|t| t.done = true);
        assert_eq!(page(&l[0], t("23T10:00"), 1000).1[0]["s"], "6 of 6");
        let n = Item { kind: "note".into(), body: "Ask Sam about the string samples for the second verse\n\nÉclairs".into(), ..Item::default() };
        assert_eq!(page(&n, t("23T10:00"), 0).1.iter().map(|r| r["v"].as_str().unwrap().to_string()).collect::<Vec<_>>(), ["Ask Sam about the", "string samples for", "the second verse", "Éclairs"]);
    }
    #[test]
    fn on_the_desktop() {
        let mut ops = shopping();
        ops.extend([json!({"op": "add", "kind": "sticky"}), json!({"op": "set", "id": 4, "body": "x".repeat(3000)}), json!({"op": "add", "kind": "note"}), json!({"op": "set", "id": 1, "desk": true}),
            json!({"op": "edit", "id": 1, "task": 2, "due": "2026-12-23", "at": "17:00"}), json!({"op": "timer", "id": 1, "task": 3, "do": "start", "mins": 25})]);
        let (mut l, mut b) = all(&ops);
        let mut go = |l: &mut Vec<Item>, v: Value| change(l, &mut b, &v, t("23T10:00"), 1000).unwrap();
        // a new sticky is there by itself, the others when they're switched on
        let s = stickies(&l, true, t("23T10:00"));
        assert_eq!((s["dark"].clone(), s["items"].as_array().unwrap().iter().map(|i| i["id"].as_u64().unwrap()).collect::<Vec<_>>()), (json!(true), vec![4, 1]));
        assert_eq!((s["items"][0]["body"].as_str().unwrap().len(), &s["items"][1]["tasks"][0]["due"], &s["items"][1]["tasks"][0]["soon"], &s["items"][1]["tasks"][1]["ends"]), (1500, &json!("Due today 17:00"), &json!(true), &json!(2500)));
        assert_eq!(stickies(&l, true, t("23T18:00"))["items"][1]["tasks"][0]["due"], "Overdue: today 17:00");
        // what a click does, and nothing else
        for (c, joy) in [(json!({"t": "desk_note", "do": "tick", "id": 1, "task": 2, "done": true}), Joy::Task), (json!({"do": "tick", "id": 1, "task": 2, "done": true}), Joy::No), (json!({"do": "small", "id": 1, "on": true}), Joy::No)] {
            assert_eq!(go(&mut l, clicked(&c).unwrap()).2, joy);
        }
        assert!(l[2].tasks[0].done && l[2].small && stickies(&l, false, t("23T10:00"))["items"][1]["tasks"][0]["due"] == "");
        for bad in [json!({"do": "delete", "id": 1}), json!({"do": "tick", "id": 1}), json!({"do": "close"}), json!({"op": "delete", "id": 1})] {
            assert_eq!(clicked(&bad), None);
        }
        // closed: it's kept, and undoing something else doesn't bring it back
        go(&mut l, json!({"op": "remove", "id": 1, "task": 3}));
        go(&mut l, clicked(&json!({"do": "close", "id": 1})).unwrap());
        go(&mut l, json!({"op": "undo"}));
        assert_eq!((l[2].tasks.len(), l[2].desk, l[2].small), (2, false, false));
        // deleted while it was there: undo puts it back there. A copy isn't there
        go(&mut l, json!({"op": "copy", "id": 4}));
        assert_eq!(l.iter().filter(|i| i.desk).count(), 1);
        go(&mut l, json!({"op": "delete", "id": 4}));
        go(&mut l, json!({"op": "undo"}));
        assert!(l.iter().any(|i| i.id == 4 && i.desk));
    }
    #[test]
    fn kept_as_they_were() {
        let (l, _) = all(&shopping());
        assert_eq!(serde_json::from_str::<Vec<Item>>(&serde_json::to_string(&l).unwrap()).unwrap(), l);
        // one with things missing, or that a later version added
        assert_eq!(serde_json::from_str::<Vec<Item>>(r#"[{"id":4,"kind":"note","new":1}]"#).unwrap()[0], Item { id: 4, kind: "note".into(), ..Item::default() });
    }
    #[test]
    fn nothing_lost_by_undo() {
        let (mut l, mut b) = all(&shopping());
        let mut go = |l: &mut Vec<Item>, v: Value| change(l, &mut b, &v, t("23T10:00"), 1000);
        // a task comes back to a list that has changed since
        go(&mut l, json!({"op": "remove", "id": 1, "task": 2})).unwrap();
        go(&mut l, json!({"op": "set", "id": 1, "name": "Food"})).unwrap();
        go(&mut l, json!({"op": "tick", "id": 1, "task": 3})).unwrap();
        go(&mut l, json!({"op": "undo"})).unwrap();
        assert_eq!((l[0].name.as_str(), l[0].tasks[0].text.as_str(), l[0].tasks[1].done), ("Food", "Coffee", true));
        // turned, and only renamed since: just turned back
        go(&mut l, json!({"op": "turn", "id": 1})).unwrap();
        go(&mut l, json!({"op": "set", "id": 1, "name": "Shop"})).unwrap();
        go(&mut l, json!({"op": "undo"})).unwrap();
        assert_eq!((l.len(), l[0].name.as_str(), l[0].tasks.len()), (1, "Shop", 2));
        // turned, and written in since: both stay
        go(&mut l, json!({"op": "turn", "id": 1})).unwrap();
        go(&mut l, json!({"op": "set", "id": 1, "body": "All new"})).unwrap();
        let id = go(&mut l, json!({"op": "undo"})).unwrap().0;
        assert_eq!((l[0].id, l[0].name.as_str(), l[0].tasks.len(), l[1].body.as_str()), (id, "Shop, as it was", 2, "All new"));
        // the number of one that's deleted isn't used again, so Undo can't replace what came after it
        go(&mut l, json!({"op": "delete", "id": id})).unwrap();
        let new = go(&mut l, json!({"op": "add", "kind": "note"})).unwrap().0;
        go(&mut l, json!({"op": "undo"})).unwrap();
        assert!(new != id && l.len() == 3 && l.iter().any(|i| i.id == new));
    }
    #[test]
    fn long_lines_and_two_windows() {
        let long = "word ".repeat(180);
        let (mut l, mut b) = all(&[json!({"op": "add", "kind": "note"}), json!({"op": "set", "id": 1, "body": format!("{long}\nshort")})]);
        let mut go = |l: &mut Vec<Item>, v: Value| change(l, &mut b, &v, t("23T10:00"), 1000);
        go(&mut l, json!({"op": "turn", "id": 1})).unwrap();
        let k = &l[0].tasks[0];
        assert!(k.text.chars().count() <= 200 && format!("{} {}", k.text, k.note) == long.trim(), "all of it is there");
        assert_eq!((split(&"é".repeat(201)).1.as_str(), l[0].tasks[1].note.as_str()), ("é", ""));
        go(&mut l, json!({"op": "undo"})).unwrap();
        // a page that knew the text as it is just changes it; one that didn't leaves the other as well
        go(&mut l, json!({"op": "set", "id": 1, "body": "one"})).unwrap();
        go(&mut l, json!({"op": "set", "id": 1, "body": "one two", "base": ["one"]})).unwrap();
        assert_eq!(l.len(), 1);
        go(&mut l, json!({"op": "set", "id": 1, "body": "one!", "base": ["one"]})).unwrap();
        assert_eq!((l[0].body.as_str(), l[1].body.as_str(), l[1].name.as_str()), ("one!", "one two", "Untitled, other version"));
        for bad in ["-262143-01-01", "1999-12-31", "2200-01-01"] {
            assert!(go(&mut l, json!({"op": "set", "id": 1, "due": bad})).is_err());
        }
    }
    #[test]
    fn waits_to_be_heard() {
        let mut ops = shopping();
        ops.push(json!({"op": "edit", "id": 1, "task": 2, "due": "2026-12-23", "at": "17:00", "from": 0}));
        ops.push(json!({"op": "timer", "id": 1, "task": 2, "do": "start", "mins": 1}));
        let (mut l, _) = all(&ops);
        assert!(due(&mut l, t("23T17:00"), 1100, false, |_: &[String]| false).is_empty(), "no bot yet");
        assert_eq!(due(&mut l, t("23T17:05"), 1200, false, |_: &[String]| true).len(), 2, "both, once it's there");
        assert!(due(&mut l, t("23T17:06"), 1260, false, |_: &[String]| true).is_empty());
        l[0].tasks[0].ends = Some(1000);
        assert!(due(&mut l, t("23T17:20"), 2000, false, |_: &[String]| false).is_empty() && l[0].tasks[0].ends.is_none(), "too old to matter");
    }
    #[test]
    fn lists_without_tasks_to_do() {
        // an empty one can't be finished, so it stops at its deadline
        let (mut l, mut b) = all(&[json!({"op": "add", "kind": "list"}), json!({"op": "set", "id": 1, "due": "2026-12-23", "at": "11:00", "from": 15, "every": 10})]);
        let n = (0..600).map(|m| due(&mut l, t("23T10:40") + Duration::minutes(m), 0, false, |_: &[String]| true).len()).sum::<usize>();
        assert_eq!(n, 3, "at 10:45, 10:55 and 11:00");
        // finished before its deadline, and something added long after: nothing old comes up
        let mut go = |l: &mut Vec<Item>, v: Value, now: &str| change(l, &mut b, &v, t(now), 1000).unwrap();
        go(&mut l, json!({"op": "set", "id": 1, "due": "2026-12-25"}), "23T21:00");
        let k = go(&mut l, json!({"op": "task", "id": 1, "text": "Tea"}), "23T21:00").1;
        go(&mut l, json!({"op": "tick", "id": 1, "task": k}), "23T21:01");
        go(&mut l, json!({"op": "task", "id": 1, "text": "Milk"}), "28T09:03");
        assert!(due(&mut l, t("28T09:03"), 0, false, |_: &[String]| true).is_empty());
    }
    #[test]
    fn files() {
        let d = std::env::temp_dir().join(format!("deskbot-notes-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("deskbot_notes.json");
        assert!(load(&p).unwrap().is_empty(), "none yet");
        let l = all(&shopping()).0;
        save(&p, &l).unwrap();
        assert_eq!(load(&p).unwrap(), l);
        // damaged, twice: both are kept
        for bad in [&b"[{"[..], &b"\xff\xfe"[..]] {
            std::fs::write(&p, bad).unwrap();
            assert!(load(&p).unwrap().is_empty() && !p.exists());
        }
        assert_eq!(std::fs::read(d.join("deskbot_notes.unread2.json")).unwrap(), b"\xff\xfe");
        // there, but it can't be read: that isn't the same as none
        std::fs::create_dir(&p).unwrap();
        assert!(load(&p).is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
