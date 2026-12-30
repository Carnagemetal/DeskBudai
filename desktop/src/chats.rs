//! The chats with the bot, kept on this PC beside the Companion's settings so they can be looked back at and carried on.
//! A question and its answer are added once the answer is in. Nothing here is logged or sent anywhere, except that
//! carrying a chat on hands its last few questions and answers back to the AI that gave them.

use crate::pics::Pic;
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct Turn {
    pub you: Option<String>,
    pub text: String,
    /// which Companion answered, in a group's chat
    pub who: Option<String>,
    /// seconds since 1970
    pub at: u64,
    /// the pictures it was asked with, if they're kept: files in the folder beside these
    pub pics: Vec<String>,
    /// there were pictures with it, or earlier in its chat, whether they're kept or not
    pub seen: bool,
}

impl Turn {
    pub fn had_pics(&self) -> bool {
        self.seen || !self.pics.is_empty()
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Talked {
    pub id: u64,
    pub title: String,
    pub turns: Vec<Turn>,
}

impl Talked {
    pub fn last(&self) -> u64 {
        self.turns.last().map_or(0, |t| t.at)
    }
    /// `q` in small letters
    pub fn fits(&self, q: &str) -> bool {
        q.is_empty() || self.has(q)
    }
    /// There have been pictures in it.
    pub fn had_pics(&self) -> bool {
        self.turns.iter().any(Turn::had_pics)
    }
    fn has(&self, q: &str) -> bool {
        self.turns.iter().any(|t| t.text.to_lowercase().contains(q) || t.you.as_ref().is_some_and(|y| y.to_lowercase().contains(q)))
    }
}

const MOST_CHATS: usize = 200;
const MOST_TURNS: usize = 100;
/// The folder with the pictures that are kept (Keep Pictures in Chat History).
pub const PICS: &str = "deskbot_chat_pics";
/// Only a name as they're given here: never a way to some other file.
pub fn is_pic(n: &str) -> bool {
    n.strip_suffix(".jpg").is_some_and(|n| n.len() < 80 && n.starts_with(|c: char| c.is_ascii_digit()) && n.chars().all(|c| c.is_ascii_digit() || c == '-'))
}

#[derive(Default)]
pub struct Store {
    /// the one used last comes first
    pub all: Vec<Talked>,
    /// the one that's being had now
    pub current: Option<u64>,
    file: Option<PathBuf>,
    dirty: bool,
    seen: std::cell::RefCell<std::collections::HashMap<String, Option<Pic>>>,
    /// goes up with every change
    pub ver: u64,
}

fn turn(t: &Value) -> Option<Turn> {
    Some(Turn { you: t["you"].as_str().map(String::from), who: t["who"].as_str().map(String::from), text: t["text"].as_str()?.into(), at: t["at"].as_u64()?, seen: t["seen"] == true, pics: t["pics"].as_array().into_iter().flatten().filter_map(|p| p.as_str()).filter(|p| is_pic(p)).map(String::from).collect() })
}

fn talks(v: &Value) -> Vec<Talked> {
    v.as_array().into_iter().flatten().filter_map(|c| {
        let turns: Vec<Turn> = c["turns"].as_array()?.iter().filter_map(turn).collect();
        (!turns.is_empty()).then(|| Some(Talked { id: c["id"].as_u64()?, title: c["title"].as_str()?.into(), turns })).flatten()
    }).collect()
}

impl Store {
    pub fn load(file: PathBuf) -> Store {
        let v: Value = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        // a file that can't be read is left alone, under another name
        if v.is_null() && file.exists() {
            let _ = std::fs::rename(&file, file.with_extension("json.damaged"));
        }
        Store { all: talks(&v), file: Some(file), ..Default::default() }
    }

    /// The chats in another Companion's file, only to be looked at: the file is that one's, and stays as it is.
    pub fn peek(file: &std::path::Path) -> Vec<Talked> {
        let v: Value = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        talks(&v)
    }

    pub fn save(&mut self) {
        let Some(f) = self.file.as_ref().filter(|_| self.dirty) else { return };
        self.dirty = false;
        let v: Vec<Value> = self.all.iter().map(|c| json!({"id": c.id, "title": c.title, "turns": c.turns.iter().map(|t| {
            let mut v = json!({"you": t.you, "text": t.text, "at": t.at});
            if let Some(w) = &t.who {
                v["who"] = json!(w);
            }
            if !t.pics.is_empty() {
                v["pics"] = json!(t.pics);
            }
            if t.seen {
                v["seen"] = json!(true);
            }
            v
        }).collect::<Vec<_>>()})).collect();
        let tmp = f.with_extension("json.tmp");
        if std::fs::write(&tmp, Value::Array(v).to_string()).is_ok() {
            let _ = std::fs::rename(&tmp, f);
        }
    }

    pub fn get(&self, id: u64) -> Option<&Talked> {
        self.all.iter().find(|c| c.id == id)
    }

    /// Keep a question and its answer. `was`: where it went before, if it's only the answer that has grown.
    /// Says where it is now: (which chat, which question of it).
    pub fn put(&mut self, was: Option<(u64, u64)>, you: Option<&str>, who: Option<&str>, text: &str, now: u64) -> (u64, u64) {
        self.dirty = true;
        self.ver += 1;
        if let Some((id, at)) = was {
            if let Some(t) = self.all.iter_mut().find(|c| c.id == id).and_then(|c| c.turns.iter_mut().find(|t| t.at == at)) {
                t.text = text.into();
                return (id, at);
            }
        }
        let i = self.current.and_then(|id| self.all.iter().position(|c| c.id == id));
        let mut c = match i {
            Some(i) => self.all.remove(i),
            None => {
                let id = self.all.iter().map(|c| c.id + 1).max().unwrap_or(0).max(now);
                Talked { id, title: title(you.unwrap_or(text)), turns: vec![] }
            }
        };
        // no two questions of a chat with the same time: that's how each is known
        let at = now.max(c.last() + 1);
        c.turns.push(Turn { you: you.map(String::from), who: who.map(String::from), text: text.into(), at, pics: vec![], seen: false });
        if c.turns.len() > MOST_TURNS {
            let t = c.turns.remove(0);
            c.turns[0].seen |= t.had_pics();
            self.forget(&t.pics);
        }
        let id = c.id;
        self.current = Some(id);
        self.all.insert(0, c);
        for c in self.all.split_off(self.all.len().min(MOST_CHATS)) {
            c.turns.iter().for_each(|t| self.forget(&t.pics));
        }
        (id, at)
    }

    /// That question came with pictures.
    pub fn with_pics(&mut self, (id, at): (u64, u64)) {
        if let Some(t) = self.all.iter_mut().find(|c| c.id == id).and_then(|c| c.turns.iter_mut().find(|t| t.at == at)) {
            t.seen = true;
            (self.dirty, self.ver) = (true, self.ver + 1);
        }
    }
    /// Keep these pictures with that question.
    pub fn keep_pics(&mut self, (id, at): (u64, u64), l: &[Vec<u8>]) {
        let Some(dir) = self.dir() else { return };
        let Some(t) = self.all.iter_mut().find(|c| c.id == id).and_then(|c| c.turns.iter_mut().find(|t| t.at == at)) else { return };
        let _ = std::fs::create_dir_all(&dir);
        for (i, b) in l.iter().enumerate() {
            // (several Companions keep theirs in the same folder)
            let name = (0..100).map(|n| format!("{at}-{id}-{i}-{n}.jpg")).find(|n| !dir.join(n).exists());
            if let Some(n) = name.filter(|n| std::fs::write(dir.join(n), b).is_ok()) {
                t.pics.push(n);
                (self.dirty, self.ver) = (true, self.ver + 1);
            }
        }
    }
    /// The pictures of these questions are deleted.
    pub fn drop_pics(&mut self, l: &[(u64, u64)]) {
        let mut gone = vec![];
        for (id, at) in l {
            if let Some(t) = self.all.iter_mut().find(|c| c.id == *id).and_then(|c| c.turns.iter_mut().find(|t| t.at == *at)) {
                gone.append(&mut t.pics);
            }
        }
        if !gone.is_empty() {
            self.forget(&gone);
            (self.dirty, self.ver) = (true, self.ver + 1);
            self.save();
        }
    }
    fn dir(&self) -> Option<PathBuf> {
        self.file.as_ref().map(|f| f.with_file_name(PICS))
    }
    fn forget(&self, l: &[String]) {
        if let Some(d) = self.dir() {
            l.iter().filter(|n| is_pic(n)).for_each(|n| _ = std::fs::remove_file(d.join(n)));
        }
    }
    /// A picture that was kept. (Read once: an old chat that's on show is looked at over and over.)
    pub fn pic(&self, name: &str) -> Option<Pic> {
        let mut seen = self.seen.borrow_mut();
        if let Some(p) = seen.get(name) {
            return p.clone();
        }
        if seen.len() > 60 {
            seen.clear();
        }
        let p = Some(self.dir()?.join(name)).filter(|_| is_pic(name)).and_then(|f| Pic::new(&std::fs::read(f).ok()?).ok());
        seen.insert(name.into(), p.clone());
        p
    }

    /// A chat from elsewhere comes in here, to be carried on. Says what it's called here.
    pub fn take_in(&mut self, turns: Vec<Turn>, title: String, now: u64) -> u64 {
        let id = self.all.iter().map(|c| c.id + 1).max().unwrap_or(0).max(now);
        self.all.insert(0, Talked { id, title, turns });
        for c in self.all.split_off(self.all.len().min(MOST_CHATS)) {
            c.turns.iter().for_each(|t| self.forget(&t.pics));
        }
        (self.dirty, self.ver) = (true, self.ver + 1);
        id
    }

    pub fn delete(&mut self, id: u64) {
        self.get(id).into_iter().flat_map(|c| &c.turns).for_each(|t| self.forget(&t.pics));
        self.all.retain(|c| c.id != id);
        if self.current == Some(id) {
            self.current = None;
        }
        (self.dirty, self.ver) = (true, self.ver + 1);
        self.save();
    }

    /// The ones with these words in, the one used last first. All of them for no words.
    pub fn find(&self, q: &str) -> impl Iterator<Item = &Talked> {
        let q = q.trim().to_lowercase();
        self.all.iter().filter(move |c| c.fits(&q))
    }
}

/// A chat is called after its first question, cut short.
fn title(q: &str) -> String {
    let q = q.split_whitespace().collect::<Vec<_>>().join(" ");
    if q.chars().count() <= 48 {
        return q;
    }
    let cut: String = q.chars().take(48).collect();
    format!("{}\u{2026}", cut.rsplit_once(' ').map_or(cut.as_str(), |c| c.0))
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// How far this PC's clock is from UTC, in seconds (to the nearest quarter of an hour).
pub fn offset() -> i64 {
    #[cfg(windows)]
    {
        // SAFETY: only reads the clock
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let day = (now() as i64).rem_euclid(86_400);
        let local = t.wHour as i64 * 3600 + t.wMinute as i64 * 60 + t.wSecond as i64;
        let mut d = local - day;
        if d > 43_200 {
            d -= 86_400;
        }
        if d < -43_200 {
            d += 86_400;
        }
        (d as f64 / 900.0).round() as i64 * 900
    }
    #[cfg(not(windows))]
    0
}

const DAYS: [&str; 7] = ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// (day of the month, month from 0) of a day counted from 1 January 1970.
fn date(days: i64) -> (i64, usize) {
    let z = days + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    (doy - (153 * mp + 2) / 5 + 1, ((mp + 2) % 12) as usize)
}

/// The time of day, as "14:05".
pub fn clock(at: u64, off: i64) -> String {
    let s = (at as i64 + off).rem_euclid(86_400);
    format!("{}:{:02}", s / 3600, s / 60 % 60)
}

/// "Today", "Yesterday" or "Monday 21 December".
pub fn day(at: u64, now: u64, off: i64) -> String {
    let d = (at as i64 + off).div_euclid(86_400);
    match (now as i64 + off).div_euclid(86_400) - d {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        _ => {
            let (n, m) = date(d);
            format!("{} {n} {}", DAYS[d.rem_euclid(7) as usize], MONTHS[m])
        }
    }
}

/// The short one for a list: the time today, the day this week, else the date.
pub fn short(at: u64, now: u64, off: i64) -> String {
    let d = (at as i64 + off).div_euclid(86_400);
    match (now as i64 + off).div_euclid(86_400) - d {
        0 => clock(at, off),
        1..7 => DAYS[d.rem_euclid(7) as usize][..3].into(),
        _ => {
            let (n, m) = date(d);
            format!("{n} {}", &MONTHS[m][..3])
        }
    }
}
