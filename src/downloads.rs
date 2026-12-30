//! What DeskBudai is downloading, unpacking or installing: the Downloads page, and the bar beside each button that starts
//! one. Installs go one at a time (the next waits here); voices, a local AI model and an app update can go alongside.
//!
//! Whatever does the work says how far it is with `part`, `got` and `line`; they find the download by the task they're
//! called in (`within`), and do nothing outside one. The ones that have ended are kept in deskbot_downloads.json: names
//! and times only. It's about this PC, so a backup leaves it out.

use std::{
    future::Future,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::task::AbortHandle;

use crate::app::hub;

/// How many that have ended are kept.
const MOST: usize = 20;
/// The page is told this often at most.
const EVERY: Duration = Duration::from_millis(400);

/// One that's going.
struct Going {
    id: u64,
    /// what starts it again: "install_speech", "voice:en_GB-alba-medium", "model:llama3.2" or "update"
    key: String,
    name: String,
    /// which part of how many, and what it's called
    part: (u8, u8, String),
    line: &'static str,
    got: u64,
    total: u64,
    /// since when it's been at this part, or at this line of it
    since: Instant,
    stop: Option<AbortHandle>,
}
/// One that has ended.
#[derive(Clone, Serialize, Deserialize)]
struct Ended {
    id: u64,
    key: String,
    name: String,
    at: i64,
    ok: bool,
    #[serde(default)]
    note: String,
    #[serde(default)]
    got: u64,
    #[serde(default)]
    total: u64,
}
#[derive(Default)]
struct All {
    going: Vec<Going>,
    /// installs waiting for their turn: what each is
    waiting: Vec<(u64, String)>,
    ended: Option<Vec<Ended>>,
    last: u64,
    told: Option<Instant>,
}
static ALL: Mutex<All> = Mutex::new(All { going: vec![], waiting: vec![], ended: None, last: 0, told: None });

tokio::task_local! {
    static THIS: u64;
}

fn file() -> PathBuf {
    crate::profiles::root().join("deskbot_downloads.json")
}

impl All {
    fn ended(&mut self) -> &mut Vec<Ended> {
        self.ended.get_or_insert_with(|| crate::files::load(&file()).unwrap_or_default())
    }
    fn id(&mut self) -> u64 {
        let most = self.ended().iter().map(|e| e.id).max().unwrap_or(0);
        self.last = self.last.max(most) + 1;
        self.last
    }
    fn json(&mut self) -> Value {
        let going: Vec<Value> = self.going.iter().map(Going::json).collect();
        let waiting: Vec<Value> = self.waiting.iter().map(|(id, key)| json!({"id": id, "key": key, "name": name(key), "from": from(key)})).collect();
        let ended: Vec<Value> = self.ended().iter().rev().map(|e| json!(e)).collect();
        json!({"now": going, "waiting": waiting, "ended": ended})
    }
    fn tell(&mut self) {
        self.told = Some(Instant::now());
        let v = self.json();
        hub().event(json!({"k": "downloads", "list": v}));
    }
}
impl Going {
    fn json(&self) -> Value {
        let (n, of, what) = &self.part;
        json!({
            "id": self.id, "key": self.key, "name": if what.is_empty() { self.name.clone() } else { format!("{}: {what}", self.name) }, "from": from(&self.key),
            "part": (*of > 1).then_some([n, of]), "line": self.line, "got": self.got, "total": self.total,
            "left": left(self.got, self.total, self.since.elapsed().as_secs_f32()), "secs": self.since.elapsed().as_secs(),
            "stop": self.stop.is_some() && self.line == DOWNLOADING,
        })
    }
}

const DOWNLOADING: &str = "Downloading";

/// About how many seconds are left, once there's enough to go by.
fn left(got: u64, total: u64, secs: f32) -> Option<u64> {
    (total > got && got > 0 && secs > 2.0).then(|| ((total - got) as f32 * secs / got as f32).ceil() as u64)
}

fn name(key: &str) -> String {
    match key.split_once(':') {
        Some(("voice", v)) => format!("Voice: {}", crate::voices::label(v)),
        Some(("model", m)) => format!("Local AI model: {m}"),
        _ => match key.trim_start_matches("install_") {
            "speech" => "Speech".into(),
            "parakeet" => "Parakeet".into(),
            "ollama" => "Ollama".into(),
            "update" => "DeskBudai".into(),
            w => crate::install::tool_steps(w).map_or("A tool", |t| t.0).replacen("the ", "The ", 1),
        },
    }
}
/// The page it's started from.
fn from(key: &str) -> &'static str {
    match key.split_once(':').map_or(key, |k| k.0) {
        "voice" => "Sound, Names and Voices",
        "model" | "install_ollama" => "AI and Usage, Local AI",
        "install_parakeet" => "Sound, Voice Commands",
        "update" => "Settings and Updates",
        _ => "the setup wizard",
    }
}

// ------------------------------------------------------------ from whatever does the work ---

/// One has started.
pub fn begin(key: &str) -> u64 {
    begun(&mut ALL.lock().unwrap(), key)
}
/// The same, unless it's going already (looked at and started in one go, so two presses can't both start it).
pub fn begin_once(key: &str) -> Option<u64> {
    let mut a = ALL.lock().unwrap();
    (!a.going.iter().any(|g| g.key == key)).then(|| begun(&mut a, key))
}
fn begun(a: &mut All, key: &str) -> u64 {
    let id = a.id();
    // (trying again takes the one that stopped off the list)
    a.ended().retain(|e| e.key != key || e.ok);
    a.going.push(Going { id, key: key.into(), name: name(key), part: (0, 0, String::new()), line: "Starting", got: 0, total: 0, since: Instant::now(), stop: None });
    a.tell();
    id
}
/// What to stop if Cancel is pressed. Without this there's no Cancel.
pub fn stops(id: u64, h: AbortHandle) {
    if let Some(g) = ALL.lock().unwrap().going.iter_mut().find(|g| g.id == id) {
        g.stop = Some(h);
    }
}
/// What `f` does counts towards this one.
pub fn within<F: Future>(id: u64, f: F) -> impl Future<Output = F::Output> {
    THIS.scope(id, f)
}
/// It has ended: well, or with why not ("stopped" is somebody pressing Cancel).
pub fn end(id: u64, r: std::result::Result<(), String>) {
    let mut a = ALL.lock().unwrap();
    let Some(i) = a.going.iter().position(|g| g.id == id) else { return };
    let g = a.going.remove(i);
    let note = match &r {
        Ok(()) => String::new(),
        Err(e) if e == "stopped" => "You stopped it".into(),
        Err(e) => e.chars().take(300).collect(),
    };
    let e = Ended { id, key: g.key, name: g.name, at: crate::usage::now(), ok: r.is_ok(), note, got: g.got, total: g.total };
    let l = a.ended();
    l.push(e);
    let n = l.len().saturating_sub(MOST);
    l.drain(..n);
    keep(l);
    a.tell();
}
fn keep(l: &[Ended]) {
    if let Err(e) = crate::files::write(&file(), &serde_json::to_string_pretty(l).unwrap_or_default()) {
        tracing::warn!("saving the list of downloads: {e}");
    }
}

fn this(always: bool, f: impl FnOnce(&mut Going)) {
    let Ok(id) = THIS.try_with(|i| *i) else { return };
    let mut a = ALL.lock().unwrap();
    let Some(g) = a.going.iter_mut().find(|g| g.id == id) else { return };
    f(g);
    if always || a.told.is_none_or(|t| t.elapsed() > EVERY) {
        a.tell();
    }
}
/// It's in this many parts.
pub fn parts(n: usize) {
    this(false, |g| g.part = (0, n as u8, String::new()));
}
/// The next part starts.
pub fn part(what: &str) {
    this(true, |g| {
        g.part = ((g.part.0 + 1).min(g.part.1.max(1)), g.part.1, what.into());
        (g.line, g.got, g.total, g.since) = ("Starting", 0, 0, Instant::now());
    });
}
/// A better name for it, once that's known.
pub fn called(name: String) {
    this(true, |g| g.name = name);
}
/// This much has arrived, of this much (0 if that isn't known).
pub fn got(got: u64, total: u64) {
    this(false, |g| {
        if g.line != DOWNLOADING {
            (g.line, g.since) = (DOWNLOADING, Instant::now());
        }
        (g.got, g.total) = (got, total);
    });
}
/// It's doing something that can't be counted: "Unpacking", "Installing" or "Checking".
pub fn line(what: &'static str) {
    this(true, |g| {
        if g.line != what {
            (g.line, g.since) = (what, Instant::now());
        }
    });
}

// ------------------------------------------------------------ waiting its turn ---

/// An install that has to wait for the one that's going.
pub fn wait(key: &str) {
    let mut a = ALL.lock().unwrap();
    if !a.waiting.iter().any(|w| w.1 == key) {
        let id = a.id();
        a.ended().retain(|e| e.key != key || e.ok);
        a.waiting.push((id, key.into()));
        a.tell();
    }
}
/// Nothing is in the way now: the next one starts.
pub fn next() {
    let Some((id, key)) = ({
        let mut a = ALL.lock().unwrap();
        (!a.waiting.is_empty()).then(|| a.waiting.remove(0))
    }) else {
        return;
    };
    // (something else got in first: it's still next)
    if crate::app::start_job(&key).is_err() {
        ALL.lock().unwrap().waiting.insert(0, (id, key));
    }
}

// ------------------------------------------------------------ the page ---

pub fn state() -> Value {
    ALL.lock().unwrap().json()
}

/// A button on the page.
pub fn act(v: &Value) -> Result<Value> {
    let id = v["id"].as_u64().unwrap_or(0);
    match v["op"].as_str().unwrap_or("") {
        "cancel" => {
            // (looked at and stopped in one go: whatever does the work can't move on to unpacking or installing in between,
            // because it says so through the same lock, and then lets a stop that's been asked for take effect)
            let model = {
                let a = ALL.lock().unwrap();
                match a.going.iter().find(|g| g.id == id) {
                    None => bail!("that one has ended"),
                    Some(g) if g.line != DOWNLOADING => bail!("it's past downloading, so it can't be stopped now"),
                    Some(g) if g.key.starts_with("model:") => true,
                    Some(g) => match &g.stop {
                        Some(h) => {
                            h.abort();
                            false
                        }
                        None => bail!("that one can't be stopped"),
                    },
                }
            };
            // (Ollama keeps what has come, so there's nothing half done to be caught out by)
            if model {
                crate::ollama::stop_download();
            }
        }
        "remove" => {
            let mut a = ALL.lock().unwrap();
            a.waiting.retain(|w| w.0 != id);
            a.tell();
        }
        "again" => {
            let key = ALL.lock().unwrap().ended().iter().find(|e| e.id == id && !e.ok).map(|e| e.key.clone());
            let Some(key) = key else { bail!("that one isn't on the list any more") };
            match key.split_once(':') {
                Some(("voice", k)) => crate::app::start_voice(k)?,
                Some(("model", m)) => crate::ollama::download(m.into())?,
                _ => drop(crate::app::start_job(&key)?),
            }
        }
        "clear" => {
            let mut a = ALL.lock().unwrap();
            a.ended().clear();
            keep(&[]);
            a.tell();
        }
        _ => bail!("unknown choice"),
    }
    Ok(state())
}
/// The download is over and the next thing starts ("Checking"). A stop asked for just before takes effect here, and not
/// part way through what follows.
pub async fn past(what: &'static str) {
    line(what);
    tokio::task::yield_now().await;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn how_long_is_left() {
        assert_eq!(left(50, 100, 10.0), Some(10));
        assert_eq!(left(25, 100, 10.0), Some(30));
        // not known: too soon, nothing yet, no size, all here
        for (g, t, s) in [(50, 100, 1.0), (0, 100, 10.0), (50, 0, 10.0), (100, 100, 10.0)] {
            assert_eq!(left(g, t, s), None);
        }
    }
    #[test]
    fn each_says_what_it_is_and_where_from() {
        for (k, n, f) in [
            ("install_speech", "Speech", "the setup wizard"),
            ("install_ollama", "Ollama", "AI and Usage, Local AI"),
            ("install_claude", "Claude Code", "the setup wizard"),
            ("install_esp", "The ESP32 toolchain", "the setup wizard"),
            ("model:llama3.2:3b", "Local AI model: llama3.2:3b", "AI and Usage, Local AI"),
            ("voice:en_GB-alba-medium", "Voice: Alba (en_GB, medium)", "Sound, Names and Voices"),
        ] {
            assert_eq!((name(k).as_str(), from(k)), (n, f));
        }
    }
    #[tokio::test]
    async fn outside_a_download_nothing_is_said() {
        part("x");
        got(1, 2);
        line("Unpacking");
        assert!(ALL.lock().unwrap().going.is_empty());
    }
}
