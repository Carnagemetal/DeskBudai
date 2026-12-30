//! Everyday requests answered on this PC, without any AI: notes, stickies, lists, alarms, what's on, the time, sums,
//! conversions and the like. `voicecmd.rs` has the older commands (timers, media, apps, reminders); this is asked first.
//! What's said for a note, a list or a reminder is kept word for word, and never goes to an AI or the log.
//! Anything that isn't one of these set phrases returns `None`, and carries on as before.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::Result;
use chrono::{DateTime, Datelike, Local, NaiveDate, Timelike};
use serde_json::{Value, json};
use tracing::info;

use crate::voicecmd::{self, name_match, number};
use crate::{agenda, bots, day, notes};

#[derive(Debug, PartialEq)]
pub enum Ask {
    /// a new note (false) or sticky (true), and what it says
    Note(bool, String),
    /// add to a note by name
    NoteAdd(String, String),
    /// read a note: the newest, or one by name
    ReadNote(Option<String>),
    Notes,
    NewList(String, Vec<String>),
    /// add to a list: its name ("" for "the list"), the things, and whether the word "list" was said
    Add(String, Vec<String>, bool),
    ReadList(String),
    Lists,
    Tick(String),
    Untick(String),
    Remove(String, String),
    /// delete a whole note or list by name (true: a list)
    Delete(bool, String),
    Undo,
    Alarm(i64, &'static str),
    /// (true: it was "turn off the alarm", which may be one of the house's)
    CancelAlarm(bool),
    CancelReminder(String),
    Reminders,
    /// what's on: how many days from today, and for how many
    WhatsOn(i64, i64),
    /// an answer that needs nothing from the PC: the time, a sum, a coin
    Say(String),
}

impl Ask {
    /// For the log: never what was said.
    pub fn kind(&self) -> &'static str {
        match self {
            Ask::Note(..) | Ask::NoteAdd(..) | Ask::ReadNote(_) | Ask::Notes => "note",
            Ask::NewList(..) | Ask::Add(..) | Ask::ReadList(_) | Ask::Lists | Ask::Tick(_) | Ask::Untick(_) | Ask::Remove(..) => "list",
            Ask::Delete(..) | Ask::Undo => "delete or undo",
            Ask::Alarm(..) | Ask::CancelAlarm(_) => "alarm",
            Ask::CancelReminder(_) | Ask::Reminders => "reminder",
            Ask::WhatsOn(..) => "calendar",
            Ask::Say(_) => "simple answer",
        }
    }
    pub fn private(&self) -> bool {
        !matches!(self, Ask::Say(_) | Ask::Alarm(..))
    }
}

// ------------------------------------------------------------------ words ---

/// What was said, as plain words that remember where they were, so that the rest of a sentence can be kept exactly.
struct Said<'a> {
    text: &'a str,
    words: Vec<(String, usize, usize)>,
}

impl<'a> Said<'a> {
    fn new(text: &'a str) -> Said<'a> {
        let mut words = vec![];
        let mut at = None;
        for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
            if c.is_whitespace() {
                if let Some(s) = at.take() {
                    let w: String = text[s..i].to_lowercase().replace(['\'', '’'], "");
                    let w = w.trim_matches(|c: char| !c.is_alphanumeric() && !"%+*/×÷-".contains(c)).to_string();
                    if !w.is_empty() {
                        words.push((w, s, i));
                    }
                }
            } else if at.is_none() {
                at = Some(i);
            }
        }
        const FILLER: [&str; 16] = ["please", "can", "could", "would", "you", "will", "hey", "ok", "okay", "um", "uh", "desk", "deskbot", "bot", "budai", "deskbudai"];
        let skip = words.iter().take_while(|w| FILLER.contains(&w.0.as_str())).count();
        words.drain(..skip);
        loop {
            let n = words.len();
            if n > 0 && ["please", "thanks"].contains(&words[n - 1].0.as_str()) {
                words.pop();
            } else if n > 2 && matches!((words[n - 2].0.as_str(), words[n - 1].0.as_str()), ("thank", "you") | ("for", "me")) {
                words.truncate(n - 2);
            } else {
                break;
            }
        }
        Said { text, words }
    }
    fn plain(&self) -> String {
        self.words.iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join(" ")
    }
    /// How many words the first of these openings takes up.
    fn opens(&self, with: &[&str]) -> Option<usize> {
        with.iter().find_map(|p| {
            let p: Vec<&str> = p.split(' ').collect();
            (self.words.len() >= p.len() && p.iter().zip(&self.words).all(|(a, b)| *a == b.0)).then_some(p.len())
        })
    }
    /// The words from the `from`th up to the `to`th, exactly as they were said.
    fn kept(&self, from: usize, to: usize) -> String {
        if from >= to || to > self.words.len() {
            return String::new();
        }
        self.text[self.words[from].1..self.words[to - 1].2].trim_end_matches([',', ';', ':']).to_string()
    }
}

fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// "milk, eggs and bread" as three things; `and`: split at "and" too (for shopping, not for jobs to do).
fn things(t: &str, and: bool) -> Vec<String> {
    let t = if and { t.replace(" and ", ",").replace(" And ", ",") } else { t.to_string() };
    t.split(',').map(|x| x.trim().trim_end_matches('.').trim()).map(|x| x.strip_prefix("and ").unwrap_or(x)).filter(|x| !x.is_empty()).map(capital).collect()
}

/// A list's name as it's compared: "to do" and "todo" are "to-do".
fn list_name(n: &str) -> String {
    let n = n.trim().trim_start_matches("my ").trim_start_matches("the ").trim_start_matches("our ");
    match n {
        "todo" | "to do" | "to-do" | "to-dos" | "todos" | "to dos" => "to-do".into(),
        "shop" | "shopping" | "grocery" | "groceries" => "shopping".into(),
        n => n.into(),
    }
}

/// Other ways of asking for a reminder, put as "remind me ..." so that the usual reading of it applies.
pub fn reword(text: &str) -> Option<String> {
    let s = Said::new(text);
    let n = s.opens(&["set a reminder", "set me a reminder", "add a reminder", "create a reminder", "make a reminder", "dont let me forget", "give me a reminder", "give me a nudge"])?;
    let mut rest = s.kept(n, s.words.len());
    let first = s.words.get(n)?.0.clone();
    if first == "for" {
        rest = format!("at {}", s.kept(n + 1, s.words.len()));
    } else if !["to", "at", "in", "on", "about", "that", "tomorrow", "tonight"].contains(&first.as_str()) {
        rest = format!("to {rest}");
    }
    Some(format!("remind me {rest}"))
}

// ---------------------------------------------------------------- reading ---

/// What was asked, if it's one of these.
pub fn parse(text: &str, now: DateTime<Local>) -> Option<Ask> {
    let said = Said::new(text);
    let s = said.plain();
    let len = said.words.len();
    if len == 0 {
        return None;
    }
    let rest = |n: usize| said.kept(n, len);
    let tail = |n: usize| said.words[n..].iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join(" ");

    // stickies and notes: whatever follows is theirs, word for word
    let sticky = said.opens(&["new sticky note", "new sticky", "make a sticky note", "make a sticky", "add a sticky note", "add a sticky", "create a sticky", "stick a note on the screen", "put a sticky on the screen"]);
    let note = said.opens(&["take a note", "make a note", "new note", "add a note", "create a note", "note to self", "write down", "jot down", "note this down", "note that down", "note that", "remember that"]);
    if let Some((mut n, is_sticky)) = sticky.map(|n| (n, true)).or(note.map(|n| (n, false))) {
        while said.words.get(n).is_some_and(|w| ["that", "saying", "says"].contains(&w.0.as_str())) {
            n += 1;
        }
        return Some(Ask::Note(is_sticky, capital(&rest(n))));
    }
    if ["undo", "undo that", "scratch that", "undo the last one", "take that back"].contains(&s.as_str()) {
        return Some(Ask::Undo);
    }

    // lists
    if let Some(n) = said.opens(&["make a new list called", "make a list called", "start a list called", "new list called", "create a list called"]) {
        let with = said.words.iter().position(|w| w.0 == "with").filter(|w| *w > n);
        let name = said.kept(n, with.unwrap_or(len));
        let items = with.map_or(vec![], |w| things(&rest(w + 1), true));
        return (!name.is_empty()).then(|| Ask::NewList(capital(&name), items));
    }
    if let Some(n) = said.opens(&["make a new", "start a new", "create a new", "make a", "start a", "create a", "new"]) {
        let list = said.words.iter().position(|w| w.0 == "list").filter(|l| *l > n && *l <= n + 3);
        if let Some(l) = list {
            let name = list_name(&tail(n).split(" list").next().unwrap_or_default().to_string());
            let items = if said.words.get(l + 1).is_some_and(|w| w.0 == "with") { things(&rest(l + 2), true) } else { vec![] };
            if l + 1 == len || !items.is_empty() {
                return Some(Ask::NewList(capital(&name), items));
            }
        }
    }
    if let Some(n) = said.opens(&["we are out of", "were out of", "were running low on", "i need to buy", "we need to buy"]) {
        let items = things(&rest(n), true);
        return (!items.is_empty() && items.len() <= 10 && len <= n + 12).then(|| Ask::Add("shopping".into(), items, true));
    }
    if said.opens(&["add", "put"]).is_some() {
        // the last "to" or "on" says where
        if let Some(to) = (2..len).rev().find(|i| ["to", "on", "onto"].contains(&said.words[*i].0.as_str()) && said.words.get(i + 1).is_some_and(|w| w.0 != "do")) {
            let mut place = tail(to + 1);
            let is_note = place.ends_with(" note");
            let is_list = place == "list" || place.ends_with(" list") || place == "the list";
            for end in [" note", " list"] {
                place = place.strip_suffix(end).unwrap_or(&place).to_string();
            }
            let name = if ["list", "the", "my"].contains(&place.as_str()) { String::new() } else { list_name(&place) };
            let what = said.kept(1, to);
            let shopping = name == "shopping";
            if is_note {
                return Some(Ask::NoteAdd(name, capital(&what)));
            }
            // without the word "list", only a short name can be one ("add milk to shopping")
            if is_list || name.split(' ').count() <= 2 {
                return Some(Ask::Add(name, things(&what, shopping), is_list || shopping));
            }
        }
    }
    if let Some(n) = said.opens(&["remove", "take"]) {
        let joint = said.words.iter().rposition(|w| w.0 == "from" || w.0 == "off");
        if let Some(j) = joint.filter(|j| *j > n && s.ends_with(" list")) {
            let name = list_name(tail(j + 1).trim_end_matches(" list").trim_end_matches("list"));
            return Some(Ask::Remove(name, said.kept(n, j)));
        }
    }
    if ["show my lists", "what lists do i have", "what are my lists", "read my lists"].contains(&s.as_str()) {
        return Some(Ask::Lists);
    }
    if ["show my notes", "what notes do i have", "what are my notes", "list my notes"].contains(&s.as_str()) {
        return Some(Ask::Notes);
    }
    if let Some(n) = said.opens(&["whats on my", "whats on the", "whats on our", "what is on my", "what is on the", "read my", "read the", "read me my", "read me the", "read out my", "read out the"]) {
        let t = tail(n);
        if let Some(name) = t.strip_suffix("list") {
            return Some(Ask::ReadList(list_name(name)));
        }
        if t == "last note" || t == "latest note" || t == "newest note" {
            return Some(Ask::ReadNote(None));
        }
        if let Some(name) = t.strip_suffix(" note") {
            return Some(Ask::ReadNote(Some(name.into())));
        }
    }
    if ["whats left to do", "what is left to do", "what have i got to do"].contains(&s.as_str()) {
        return Some(Ask::ReadList("to-do".into()));
    }
    if let Some(n) = said.opens(&["tick off", "cross off", "check off", "i got the", "ive got the", "mark", "untick"]) {
        let untick = said.words[0].0 == "untick";
        let mark = said.words[0].0 == "mark";
        let mut t = tail(n);
        let mut ended = false;
        for end in [" as done", " as finished", " as complete", " as completed", " done", " off"] {
            if let Some(x) = t.strip_suffix(end) {
                (t, ended) = (x.to_string(), true);
                break;
            }
        }
        let t = t.trim_start_matches("the ").trim_start_matches("my ").to_string();
        if t.len() > 1 && (!mark || ended) {
            return Some(if untick { Ask::Untick(t) } else { Ask::Tick(t) });
        }
    }
    if let Some(n) = said.opens(&["delete the", "delete my", "remove the", "cancel the", "cancel my"]) {
        let t = tail(n);
        if t == "alarm" {
            return Some(Ask::CancelAlarm(false));
        }
        if let Some(name) = t.strip_suffix(" reminder") {
            return Some(Ask::CancelReminder(name.into()));
        }
        if said.words[0].0 != "cancel" {
            if let Some(name) = t.strip_suffix(" note") {
                return Some(Ask::Delete(false, name.into()));
            }
            if let Some(name) = t.strip_suffix(" list") {
                return Some(Ask::Delete(true, list_name(name)));
            }
        }
    }
    if ["cancel alarm", "turn off my alarm", "turn off the alarm"].contains(&s.as_str()) {
        return Some(Ask::CancelAlarm(s.starts_with("turn off")));
    }
    if ["what reminders do i have", "what reminders have i got", "show my reminders", "show me my reminders", "do i have any reminders", "any reminders"].contains(&s.as_str()) {
        return Some(Ask::Reminders);
    }
    if let Some(a) = alarm(&said, now) {
        return Some(a);
    }
    match s.as_str() {
        "whats on tomorrow" | "what is on tomorrow" | "whats happening tomorrow" | "whats on my calendar tomorrow" | "whats in my calendar tomorrow" => return Some(Ask::WhatsOn(1, 1)),
        "whats on this week" | "what is on this week" | "whats happening this week" | "whats on my calendar this week" | "whats in my calendar this week" => return Some(Ask::WhatsOn(0, 7)),
        _ => {}
    }
    answer(&s, now).map(Ask::Say)
}

/// "wake me at 7", "set an alarm for 6.30 on weekdays"
fn alarm(said: &Said, now: DateTime<Local>) -> Option<Ask> {
    let n = said.opens(&["wake me up at", "wake me at", "wake me up tomorrow at", "wake me tomorrow at", "set an alarm for", "set an alarm at", "set alarm for", "alarm for", "set a alarm for"])?;
    let mut w: Vec<String> = said.words[n..].iter().map(|x| x.0.clone()).collect();
    let mut repeat = "none";
    let t = w.join(" ");
    for (end, r) in [("every weekday", "weekdays"), ("on weekdays", "weekdays"), ("every day", "daily"), ("daily", "daily"), ("at weekends", "weekends"), ("on weekends", "weekends"), ("every weekend", "weekends")] {
        if let Some(x) = t.strip_suffix(end) {
            (w, repeat) = (x.split_whitespace().map(String::from).collect(), r);
            break;
        }
    }
    if said.words[..n].iter().any(|x| x.0 == "tomorrow") {
        w.insert(0, "tomorrow".into());
    }
    if w.is_empty() {
        return None;
    }
    // (an alarm said as a bare hour means the next time it's that time, the early one too)
    voicecmd::when(&w, now).map(|t| Ask::Alarm(t, repeat))
}

/// The time, the date, a sum, a conversion, a coin: nothing needed but the clock.
fn answer(s: &str, now: DateTime<Local>) -> Option<String> {
    let q = ["whats ", "what is ", "work out ", "calculate ", "convert "].iter().find_map(|p| s.strip_prefix(p));
    match s {
        "whats the time" | "what time is it" | "what is the time" | "whats the time now" | "what time is it now" => return Some(format!("It's {}:{:02}", now.hour(), now.minute())),
        "whats the date" | "what is the date" | "whats todays date" | "what is todays date" | "whats the date today" | "what day is it" | "what day is it today" | "whats today" => {
            return Some(now.format("It's %A, %-d %B %Y").to_string());
        }
        "flip a coin" | "toss a coin" => return Some(if chance(2) == 0 { "Heads".into() } else { "Tails".into() }),
        "roll a dice" | "roll a die" | "roll the dice" => return Some(format!("You rolled a {}", chance(6) + 1)),
        "what version are you" | "what version is this" | "what version of deskbudai is this" => return Some(format!("DeskBudai {}", env!("CARGO_PKG_VERSION"))),
        _ => {}
    }
    if let Some(r) = s.strip_prefix("pick a number between ").and_then(|r| r.split_once(" and ")) {
        let (a, b) = (number(r.0)? as i64, number(r.1)? as i64);
        return (a < b && b - a < 1_000_000).then(|| (a + chance((b - a + 1) as u64) as i64).to_string());
    }
    if let Some(r) = s.strip_prefix("how many days until ").or_else(|| s.strip_prefix("how many days till ")).or_else(|| s.strip_prefix("days until ")) {
        return days_until(r, now.date_naive());
    }
    // "how many miles is 10 km" is "10 km in miles"
    if let Some(r) = s.strip_prefix("how many ") {
        let (to, from) = r.split_once(" is ").or_else(|| r.split_once(" are ")).or_else(|| r.split_once(" in "))?;
        let from = from.strip_prefix("there in ").unwrap_or(from);
        return convert(&format!("{from} in {to}"));
    }
    let q = q?;
    convert(q).or_else(|| sum(q))
}

fn chance(of: u64) -> u64 {
    let mut b = [0u8; 8];
    let _ = getrandom::fill(&mut b);
    u64::from_le_bytes(b) % of.max(1)
}

fn days_until(what: &str, today: NaiveDate) -> Option<String> {
    const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    let what = what.trim_start_matches("the ");
    let next = |m: u32, d: u32| NaiveDate::from_ymd_opt(today.year(), m, d).filter(|x| *x >= today).or_else(|| NaiveDate::from_ymd_opt(today.year() + 1, m, d));
    let date = match what {
        "christmas" | "christmas day" => next(12, 25)?,
        "christmas eve" => next(12, 24)?,
        "new year" | "new years" | "new years day" => next(1, 1)?,
        "new years eve" => next(12, 31)?,
        "halloween" => next(10, 31)?,
        _ => {
            let w: Vec<&str> = what.split(' ').filter(|x| !["of", "the"].contains(x)).collect();
            let m = MONTHS.iter().position(|m| w.contains(m))? as u32 + 1;
            let d = w.iter().find_map(|x| x.trim_end_matches(["st", "nd", "rd", "th"].concat().chars().collect::<Vec<_>>().as_slice()).parse().ok())?;
            next(m, d)?
        }
    };
    let n = (date - today).num_days();
    Some(match n {
        0 => "That's today".into(),
        1 => "1 day: it's tomorrow".into(),
        n => format!("{n} days, on {}", date.format("%A %-d %B")),
    })
}

/// A number as said or written: "1,200", "twenty-five", "2.5".
fn value(t: &str) -> Option<f64> {
    number(&t.replace(',', "")).filter(|n| n.is_finite())
}

/// A result without needless places.
fn tidy(x: f64) -> String {
    let t = format!("{x:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn sum(q: &str) -> Option<String> {
    let q = q.replace("multiplied by", "*").replace("divided by", "/").replace(" times ", " * ").replace(" plus ", " + ").replace(" minus ", " - ").replace(" over ", " / ").replace(" x ", " * ").replace('×', "*").replace('÷', "/").replace('%', " percent");
    let w: Vec<&str> = q.split_whitespace().collect();
    let x = match w.as_slice() {
        [a, "percent", "of", b] => value(a)? / 100.0 * value(b)?,
        [a, "+", b] => value(a)? + value(b)?,
        [a, "-", b] => value(a)? - value(b)?,
        [a, "*", b] => value(a)? * value(b)?,
        [a, "/", b] => {
            let b = value(b)?;
            if b == 0.0 {
                return Some("You can't divide by zero".into());
            }
            value(a)? / b
        }
        _ => return None,
    };
    Some(tidy(x))
}

/// "10 km in miles", "70 fahrenheit to celsius"
fn convert(q: &str) -> Option<String> {
    let q = q.replace("degrees ", "");
    let w: Vec<&str> = q.split_whitespace().collect();
    let [n, from, join, to] = w.as_slice() else { return None };
    if !["in", "to", "into", "as"].contains(join) {
        return None;
    }
    let n = value(n)?;
    let unit = |u: &str| -> Option<(&'static str, char, f64)> {
        Some(match u {
            "km" | "kilometre" | "kilometres" | "kilometer" | "kilometers" => ("km", 'l', 1000.0),
            "mile" | "miles" => ("miles", 'l', 1609.344),
            "metre" | "metres" | "meter" | "meters" | "m" => ("metres", 'l', 1.0),
            "cm" | "centimetre" | "centimetres" | "centimeters" => ("cm", 'l', 0.01),
            "mm" | "millimetre" | "millimetres" => ("mm", 'l', 0.001),
            "inch" | "inches" => ("inches", 'l', 0.0254),
            "foot" | "feet" | "ft" => ("feet", 'l', 0.3048),
            "yard" | "yards" => ("yards", 'l', 0.9144),
            "kg" | "kilo" | "kilos" | "kilogram" | "kilograms" => ("kg", 'w', 1000.0),
            "gram" | "grams" | "g" => ("grams", 'w', 1.0),
            "pound" | "pounds" | "lb" | "lbs" => ("pounds", 'w', 453.59237),
            "ounce" | "ounces" | "oz" => ("ounces", 'w', 28.349523),
            "stone" | "stones" => ("stone", 'w', 6350.29318),
            "litre" | "litres" | "liter" | "liters" => ("litres", 'v', 1.0),
            "ml" | "millilitre" | "millilitres" => ("ml", 'v', 0.001),
            "pint" | "pints" => ("pints", 'v', 0.56826125),
            _ => return None,
        })
    };
    let heat = |u: &str| match u {
        "c" | "celsius" | "centigrade" => Some("Celsius"),
        "f" | "fahrenheit" => Some("Fahrenheit"),
        _ => None,
    };
    if let (Some(a), Some(b)) = (heat(from), heat(to)) {
        let x = match (a, b) {
            ("Celsius", "Fahrenheit") => n * 1.8 + 32.0,
            ("Fahrenheit", "Celsius") => (n - 32.0) / 1.8,
            _ => n,
        };
        return Some(format!("{} {b}", tidy(x)));
    }
    let (a, b) = (unit(from)?, unit(to)?);
    (a.1 == b.1).then(|| format!("{} {}", tidy(n * a.2 / b.2), b.0))
}

// ------------------------------------------------------------------ doing ---

/// What the last change was, so that "undo that" can take it back.
static LAST: Mutex<Option<(Vec<Value>, Instant)>> = Mutex::new(None);
const UNDO_FOR: Duration = Duration::from_secs(600);

fn can_undo(ops: Vec<Value>) {
    *LAST.lock().unwrap() = Some((ops, Instant::now()));
}

/// Something else has been done since, so "undo that" isn't about the last change here.
pub fn moved_on() {
    *LAST.lock().unwrap() = None;
}

fn items() -> Result<Vec<notes::Item>> {
    Ok(serde_json::from_value(notes::state()?["items"].clone())?)
}

/// The one of this kind that goes by this name. An empty name: the only one there is.
fn find<'a>(all: &'a [notes::Item], kinds: &[&str], name: &str) -> Option<&'a notes::Item> {
    let mut of = all.iter().filter(|i| kinds.contains(&i.kind.as_str()));
    if name.is_empty() {
        let one = of.next();
        return one.filter(|_| of.next().is_none());
    }
    of.map(|i| (name_match(name, &list_name(&i.name.to_lowercase())).max(name_match(name, &i.name)), i)).filter(|x| x.0 >= 80).rev().max_by_key(|x| x.0).map(|x| x.1)
}

fn new_item(kind: &str, name: &str, body: &str) -> Result<u64> {
    let id = notes::act(&json!({"op": "add", "kind": kind}))?["id"].as_u64().unwrap_or(0);
    let mut set = json!({"op": "set", "id": id, "name": name});
    if !body.is_empty() {
        set["body"] = json!(body);
    }
    notes::act(&set)?;
    Ok(id)
}

fn add_tasks(list: u64, things: &[String]) -> Result<Vec<Value>> {
    let mut back = vec![];
    for t in things {
        let task = notes::act(&json!({"op": "task", "id": list, "text": t}))?["task"].as_u64().unwrap_or(0);
        back.push(json!({"op": "remove", "id": list, "task": task}));
    }
    Ok(back)
}

fn and(l: &[String]) -> String {
    match l {
        [] => String::new(),
        [one] => one.clone(),
        l => format!("{} and {}", l[..l.len() - 1].join(", "), l[l.len() - 1]),
    }
}

/// The open (or done) task that fits what was said, in any list.
fn task<'a>(all: &'a [notes::Item], said: &str, done: bool) -> Option<(&'a notes::Item, &'a notes::Task)> {
    all.iter()
        .flat_map(|i| i.tasks.iter().filter(|t| t.done == done).map(move |t| (name_match(said, &t.text), i, t)))
        .filter(|x| x.0 >= 60)
        .rev()
        .max_by_key(|x| x.0)
        .map(|x| (x.1, x.2))
}

fn called(i: &notes::Item) -> String {
    if i.name.is_empty() { "Untitled".into() } else { i.name.clone() }
}

fn clock(t: DateTime<Local>) -> String {
    format!("{}:{:02}", t.hour(), t.minute())
}

/// Do it. `None`: it wasn't one after all (no list or task goes by that name), so it carries on as before.
pub async fn run(a: Ask) -> Result<Option<String>> {
    if a.private() {
        if let Err(e) = bots::check_private() {
            // one that may not be ours at all carries on; the rest are refused
            return if matches!(a, Ask::NoteAdd(..) | Ask::Add(_, _, false) | Ask::Tick(_) | Ask::Untick(_) | Ask::Remove(..)) { Ok(None) } else { Err(e) };
        }
    }
    info!("voice: done on the PC ({})", a.kind());
    let said = |t: String| Ok(Some(t));
    match a {
        Ask::Say(t) => said(t),
        Ask::Note(sticky, text) => {
            if text.is_empty() {
                return said(format!("Say it all in one go: {}, then what it says", if sticky { "new sticky" } else { "take a note" }));
            }
            let name: String = text.split_whitespace().take(5).collect::<Vec<_>>().join(" ");
            let id = new_item(if sticky { "sticky" } else { "note" }, name.trim_end_matches(['.', ',']), &text)?;
            can_undo(vec![json!({"op": "delete", "id": id})]);
            said(if sticky { "Sticky made".into() } else { "Noted".into() })
        }
        Ask::NoteAdd(name, text) => {
            let all = items()?;
            let Some(n) = find(&all, &["note", "sticky"], &name) else { return Ok(None) };
            let body = if n.body.trim().is_empty() { text } else { format!("{}\n{text}", n.body) };
            notes::act(&json!({"op": "set", "id": n.id, "body": body}))?;
            can_undo(vec![json!({"op": "set", "id": n.id, "body": n.body})]);
            said(format!("Added to {}", called(n)))
        }
        Ask::ReadNote(name) => {
            let all = items()?;
            let n = match &name {
                // the newest is the one changed last
                None => all.iter().filter(|i| i.kind != "list").max_by_key(|i| i.edited),
                Some(n) => find(&all, &["note", "sticky"], n),
            };
            said(match n {
                Some(n) if !n.body.is_empty() => n.body.clone(),
                Some(n) => format!("{} is empty", called(n)),
                None => "I can't find that note".into(),
            })
        }
        Ask::Notes => {
            let names: Vec<String> = items()?.iter().filter(|i| i.kind != "list").map(called).collect();
            said(if names.is_empty() { "No notes yet".into() } else { format!("Your notes: {}", and(&names)) })
        }
        Ask::Lists => {
            let names: Vec<String> = items()?.iter().filter(|i| i.kind == "list").map(called).collect();
            said(if names.is_empty() { "No lists yet".into() } else { format!("Your lists: {}", and(&names)) })
        }
        Ask::NewList(name, things) => {
            let all = items()?;
            let (id, mut back) = match find(&all, &["list"], &name.to_lowercase()) {
                Some(l) => (l.id, vec![]),
                None => {
                    let id = new_item("list", &name, "")?;
                    (id, vec![json!({"op": "delete", "id": id})])
                }
            };
            let added = add_tasks(id, &things)?;
            if back.is_empty() {
                back = added;
            }
            can_undo(back);
            said(if things.is_empty() { format!("{name} list is ready") } else { format!("{name} list: {}", and(&things)) })
        }
        Ask::Add(name, things, sure) => {
            let all = items()?;
            let mut back = vec![];
            let (id, shown) = match find(&all, &["list"], &name) {
                Some(l) => (l.id, called(l)),
                // shopping and to-do are made when first used
                None if name == "shopping" || name == "to-do" => {
                    let shown = capital(&name);
                    let id = new_item("list", &shown, "")?;
                    back.push(json!({"op": "delete", "id": id}));
                    (id, shown)
                }
                None if sure && name.is_empty() => return said("Which list? Say its name".into()),
                None if sure => return said(format!("There's no {name} list: say \"new {name} list\" first")),
                None => return Ok(None),
            };
            let added = add_tasks(id, &things)?;
            if back.is_empty() {
                back = added;
            }
            can_undo(back);
            said(format!("Added {} to {shown}", and(&things)))
        }
        Ask::ReadList(name) => {
            let all = items()?;
            let Some(l) = find(&all, &["list"], &name) else {
                return said(if name.is_empty() { "Which list? Say its name".into() } else { format!("There's no {name} list") });
            };
            let todo: Vec<String> = l.tasks.iter().filter(|t| !t.done).map(|t| t.text.clone()).collect();
            said(if todo.is_empty() { format!("Nothing left on {}", called(l)) } else { format!("{}: {}", called(l), and(&todo)) })
        }
        Ask::Tick(what) => {
            let all = items()?;
            let Some((l, t)) = task(&all, &what, false) else { return Ok(None) };
            notes::act(&json!({"op": "tick", "id": l.id, "task": t.id, "done": true}))?;
            can_undo(vec![json!({"op": "tick", "id": l.id, "task": t.id, "done": false})]);
            said(format!("Ticked off {}", t.text))
        }
        Ask::Untick(what) => {
            let all = items()?;
            let Some((l, t)) = task(&all, &what, true) else { return Ok(None) };
            notes::act(&json!({"op": "tick", "id": l.id, "task": t.id, "done": false}))?;
            can_undo(vec![json!({"op": "tick", "id": l.id, "task": t.id, "done": true})]);
            said(format!("{} is back on the list", t.text))
        }
        Ask::Remove(name, what) => {
            let all = items()?;
            let Some(l) = find(&all, &["list"], &name) else { return Ok(None) };
            let Some(t) = l.tasks.iter().find(|t| name_match(&what, &t.text) >= 80) else { return said(format!("That isn't on {}", called(l))) };
            notes::act(&json!({"op": "remove", "id": l.id, "task": t.id}))?;
            can_undo(vec![json!({"op": "undo"})]);
            said(format!("Removed {} from {}", t.text, called(l)))
        }
        Ask::Delete(list, name) => {
            let all = items()?;
            let kinds: &[&str] = if list { &["list"] } else { &["note", "sticky"] };
            // never a guess: the whole name
            let fits: Vec<&notes::Item> = all.iter().filter(|i| kinds.contains(&i.kind.as_str()) && (name_match(&name, &i.name) == 100 || list_name(&i.name.to_lowercase()) == name)).collect();
            let [one] = fits.as_slice() else { return said(format!("I didn't delete anything: say the whole name of one {}", if list { "list" } else { "note" })) };
            notes::act(&json!({"op": "delete", "id": one.id}))?;
            can_undo(vec![json!({"op": "undo"})]);
            said(format!("Deleted {}. Say \"undo that\" to bring it back", called(one)))
        }
        Ask::Undo => {
            let Some((ops, _)) = LAST.lock().unwrap().take().filter(|x| x.1.elapsed() < UNDO_FOR) else { return said("There's nothing to undo".into()) };
            for op in ops.iter().rev() {
                notes::act(op)?;
            }
            said("Undone".into())
        }
        Ask::Alarm(at, repeat) => {
            let Some(t) = DateTime::from_timestamp(at, 0).map(|t| t.with_timezone(&Local)) else { return Ok(None) };
            agenda::save(&json!({"kind": "alarm", "title": "Alarm", "start": t.format("%Y-%m-%dT%H:%M:00").to_string(), "repeat": repeat}))?;
            let when = match repeat {
                "daily" => "every day".to_string(),
                "weekdays" => "on weekdays".into(),
                "weekends" => "at weekends".into(),
                _ if t.date_naive() == Local::now().date_naive() => "today".into(),
                _ => "tomorrow".into(),
            };
            said(format!("Alarm set for {} {when}", clock(t)))
        }
        Ask::CancelAlarm(off) => {
            let l = agenda::alarms();
            if off && l.is_empty() && !crate::app::hub().cfg().home_assistant.url.trim().is_empty() {
                return Ok(None);
            }
            said(match l.as_slice() {
                [] => "There's no alarm set".into(),
                [(id, at)] => {
                    // (one that repeats is only switched off, so it can be switched on again)
                    if off && agenda::switch_off(*id) {
                        format!("Alarm for {} switched off. You can switch it on again under Organiser, Calendar", at.format("%-H:%M"))
                    } else {
                        agenda::remove(*id, None);
                        format!("Alarm for {} cancelled", at.format("%-H:%M"))
                    }
                }
                l => format!("There are {} alarms ({}): remove the one you mean under Organiser, Calendar", l.len(), and(&l.iter().map(|a| a.1.format("%-H:%M").to_string()).collect::<Vec<_>>())),
            })
        }
        Ask::CancelReminder(what) => {
            let l = day::reminders();
            let fits: Vec<_> = l.iter().filter(|r| r.1.to_lowercase().contains(&what)).collect();
            said(match fits.as_slice() {
                [] => "I can't find that reminder".into(),
                [one] => {
                    day::forget(one.0);
                    format!("Cancelled: {}", one.1)
                }
                _ => format!("{} reminders fit that: say more of it", fits.len()),
            })
        }
        Ask::Reminders => said(day::run("reminders")?),
        Ask::WhatsOn(from, days) => {
            let start = Local::now().date_naive() + chrono::Duration::days(from);
            let m = agenda::month(start, start + chrono::Duration::days(days)).await?;
            let found: Vec<String> = m["items"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|e| e["off"] != true && e["kind"] != "alarm")
                .filter_map(|e| {
                    let at = chrono::NaiveDateTime::parse_from_str(e["start"].as_str()?, "%Y-%m-%dT%H:%M").ok()?;
                    let title = e["title"].as_str()?;
                    let time = if e["all_day"] == true { String::new() } else { format!(" at {}", at.format("%-H:%M")) };
                    Some(if days == 1 { format!("{title}{time}") } else { format!("{title} on {}{time}", at.format("%A")) })
                })
                .take(12)
                .collect();
            let when = if days == 1 { "tomorrow" } else { "this week" };
            said(if found.is_empty() { format!("Nothing on {when}") } else { format!("{}: {}", capital(when), and(&found)) })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn now() -> DateTime<Local> {
        // a Tuesday afternoon
        Local.with_ymd_and_hms(2026, 12, 22, 14, 5, 0).unwrap()
    }
    fn p(t: &str) -> Option<Ask> {
        parse(t, now())
    }
    fn v(l: &[&str]) -> Vec<String> {
        l.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn notes_keep_the_words() {
        assert_eq!(p("Take a note: Sam's code is 4B, turn the volume down."), Some(Ask::Note(false, "Sam's code is 4B, turn the volume down.".into())));
        assert_eq!(p("Hey DeskBudai, can you make a note that the MOT is due"), Some(Ask::Note(false, "The MOT is due".into())));
        assert_eq!(p("New sticky ring Mum"), Some(Ask::Note(true, "Ring Mum".into())));
        assert_eq!(p("Add ask about the roof to my house note"), Some(Ask::NoteAdd("house".into(), "Ask about the roof".into())));
        assert_eq!(p("read my last note"), Some(Ask::ReadNote(None)));
        assert_eq!(p("Read the house note"), Some(Ask::ReadNote(Some("house".into()))));
        assert_eq!(p("scratch that"), Some(Ask::Undo));
    }
    #[test]
    fn lists() {
        assert_eq!(p("Add milk, eggs and bread to my shopping list."), Some(Ask::Add("shopping".into(), v(&["Milk", "Eggs", "Bread"]), true)));
        assert_eq!(p("add milk to shopping"), Some(Ask::Add("shopping".into(), v(&["Milk"]), true)));
        assert_eq!(p("put call Tom and Sam on the to do list"), Some(Ask::Add("to-do".into(), v(&["Call Tom and Sam"]), true)));
        assert_eq!(p("put bread on the list"), Some(Ask::Add(String::new(), v(&["Bread"]), true)));
        assert_eq!(p("we're out of coffee"), Some(Ask::Add("shopping".into(), v(&["Coffee"]), true)));
        assert_eq!(p("make a packing list with socks and a charger"), Some(Ask::NewList("Packing".into(), v(&["Socks", "A charger"]))));
        assert_eq!(p("new shopping list"), Some(Ask::NewList("Shopping".into(), vec![])));
        assert_eq!(p("what's on my shopping list?"), Some(Ask::ReadList("shopping".into())));
        assert_eq!(p("tick off the milk"), Some(Ask::Tick("milk".into())));
        assert_eq!(p("mark call mum as done"), Some(Ask::Tick("call mum".into())));
        assert_eq!(p("remove milk from the shopping list"), Some(Ask::Remove("shopping".into(), "milk".into())));
        assert_eq!(p("delete the packing list"), Some(Ask::Delete(true, "packing".into())));
    }
    #[test]
    fn alarms_and_reminders() {
        let at = |a: Option<Ask>| match a {
            Some(Ask::Alarm(t, r)) => format!("{} {r}", DateTime::from_timestamp(t, 0).unwrap().with_timezone(&Local).format("%a %H:%M")),
            x => format!("{x:?}"),
        };
        assert_eq!(at(p("wake me at 7 am")), "Wed 07:00 none");
        assert_eq!(at(p("set an alarm for 6.30 am on weekdays")), "Wed 06:30 weekdays");
        assert_eq!(p("cancel my alarm"), Some(Ask::CancelAlarm(false)));
        assert_eq!(p("turn off the alarm"), Some(Ask::CancelAlarm(true)));
        assert_eq!(p("cancel the dentist reminder"), Some(Ask::CancelReminder("dentist".into())));
        assert_eq!(p("what's on tomorrow"), Some(Ask::WhatsOn(1, 1)));
        assert_eq!(reword("Set a reminder to call Sam at 5").as_deref(), Some("remind me to call Sam at 5"));
        assert_eq!(reword("don't let me forget the bins").as_deref(), Some("remind me to the bins"));
        assert_eq!(reword("set a reminder for 5 to call Sam").as_deref(), Some("remind me at 5 to call Sam"));
    }
    #[test]
    fn simple_answers() {
        let say = |t: &str| match p(t) {
            Some(Ask::Say(a)) => a,
            x => format!("{x:?}"),
        };
        assert_eq!(say("What's the time?"), "It's 14:05");
        assert_eq!(say("what day is it"), "It's Tuesday, 22 December 2026");
        assert_eq!(say("what's 18% of 240"), "43.2");
        assert_eq!(say("what is 1,200 divided by 8"), "150");
        assert_eq!(say("what's seven times six"), "42");
        assert_eq!(say("what's 10 km in miles"), "6.21 miles");
        assert_eq!(say("how many pounds is 2 kg"), "4.41 pounds");
        assert_eq!(say("convert 70 degrees fahrenheit to celsius"), "21.11 Celsius");
        assert_eq!(say("how many days until Christmas"), "3 days, on Friday 25 December");
    }
    #[test]
    fn the_rest_is_left_alone() {
        for t in ["what's the weather", "what is the meaning of life", "open Spotify", "set a 10 minute timer", "tell me a joke", "what's 5 minus the dog", "add a bit more detail to your answer about the Romans", "volume down", "new chat", "remind me to call mum at 5", "start a timer"] {
            assert_eq!(p(t), None, "{t}");
        }
    }
}
