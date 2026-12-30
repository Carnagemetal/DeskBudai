//! NFC tags on a reader on this PC: what each does, and reading and writing them. A tag is known by its own number, so
//! nothing has to be written to it. Putting one down does its thing once; taking it away and putting it back does it
//! again. While the app's Read and Write page is open nothing runs, so that setting one up can't set it off.
//!
//! The reader is the PC's, so the tags are everyone's (`deskbot_nfc.json`, beside the main settings). A tag never gets
//! past a PIN: it only changes to a profile that opens without one.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::{info, warn};

use crate::app::hub;
use crate::config::Action;
use crate::nfc_tag::{self, Pn532, Reader, Tag};

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct Saved {
    uid: String,
    name: String,
    group: String,
    location: String,
    /// {"type": "none" | "profile" | "ai" | "setup" | "button" | "routine" | "taskgroup", ...}
    does: Value,
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Store {
    on: bool,
    /// empty: find it
    port: String,
    tags: Vec<Saved>,
}

/// The tags in a saved file that press a button or start a routine, for the Restore card: each one's name, and what it does.
pub fn told(file: &Value) -> Vec<(String, String)> {
    let one = |t: &Value| {
        let does = &t["does"];
        let what = match does["type"].as_str()? {
            "button" => "Presses a button",
            "routine" => "Starts a routine",
            "taskgroup" => "Starts or ends a task group",
            _ => return None,
        };
        Some((t["name"].as_str().unwrap_or("").to_string(), format!("{what} ({})", does["id"].as_str().unwrap_or(""))))
    };
    file["tags"].as_array().into_iter().flatten().filter_map(one).collect()
}

#[derive(Default)]
struct Now {
    /// the reader's port, once it answers
    port: Option<String>,
    error: String,
    tag: Option<Tag>,
    /// the Read and Write page asked a moment ago
    held: Option<Instant>,
    /// (name, unix time)
    last: Option<(String, i64)>,
}
static NOW: Mutex<Option<Now>> = Mutex::new(None);
static FILE: Mutex<()> = Mutex::new(());
type Write = (String, Vec<u8>, Sender<Result<()>>);
static WRITES: OnceLock<Sender<Write>> = OnceLock::new();
const HELD_FOR: Duration = Duration::from_secs(6);

fn now<R>(f: impl FnOnce(&mut Now) -> R) -> R {
    f(NOW.lock().unwrap().get_or_insert_default())
}
fn file() -> std::path::PathBuf {
    crate::profiles::root().join("deskbot_nfc.json")
}
fn store() -> Result<Store> {
    crate::files::load(&file())
}
fn keep(change: impl FnOnce(&mut Store) -> Result<()>) -> Result<()> {
    let _one = FILE.lock().unwrap();
    let mut s = store()?;
    change(&mut s)?;
    Ok(crate::files::write(&file(), &serde_json::to_string_pretty(&s)?)?)
}

/// The tests' reader: the tag on it is a file ({"uid": hex, "sak": 0, "memory": hex}); no file, no tag.
struct FileReader(std::path::PathBuf);
impl FileReader {
    fn get(&self) -> Option<(Vec<u8>, u8, Vec<u8>)> {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&self.0).ok()?).ok()?;
        let un = |s: &str| (0..s.len() / 2).filter_map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()).collect::<Vec<u8>>();
        Some((un(v["uid"].as_str()?), v["sak"].as_u64().unwrap_or(0) as u8, un(v["memory"].as_str().unwrap_or(""))))
    }
}
impl Reader for FileReader {
    fn target(&mut self) -> Result<Option<(Vec<u8>, u8)>> {
        Ok(self.get().map(|(u, s, _)| (u, s)))
    }
    fn read(&mut self, page: u8) -> Result<[u8; 16]> {
        let m = self.get().ok_or_else(|| anyhow!("the tag has gone"))?.2;
        Ok(std::array::from_fn(|i| m.get(page as usize * 4 + i).copied().unwrap_or(0)))
    }
    fn write(&mut self, page: u8, d: [u8; 4]) -> Result<()> {
        let (uid, sak, mut m) = self.get().ok_or_else(|| anyhow!("the tag has gone"))?;
        m.resize(m.len().max(page as usize * 4 + 4), 0);
        m[page as usize * 4..][..4].copy_from_slice(&d);
        Ok(std::fs::write(&self.0, json!({"uid": nfc_tag::hex(&uid), "sak": sak, "memory": nfc_tag::hex(&m)}).to_string())?)
    }
}

/// The serial ports a reader could be on: the usual USB serial chips. Never the bot's own (Espressif's).
pub fn ports() -> Vec<String> {
    let all = serialport::available_ports().unwrap_or_default();
    all.into_iter().filter(|p| matches!(&p.port_type, serialport::SerialPortType::UsbPort(u) if [0x1A86, 0x10C4, 0x0403, 0x067B].contains(&u.vid))).map(|p| p.port_name).collect()
}
fn connect(port: &str) -> Result<(String, Box<dyn Reader>)> {
    if std::env::var_os("DESKBOT_DRYRUN").is_some() {
        let f = std::env::var_os("DESKBOT_TEST_NFC").ok_or_else(|| anyhow!("no reader found"))?;
        return Ok(("COM5".into(), Box::new(FileReader(f.into()))));
    }
    let try_one = |name: &str| -> Result<Box<dyn Reader>> {
        let p = serialport::new(name, 115_200).timeout(Duration::from_millis(100)).open()?;
        Ok(Box::new(Pn532::new(p)?))
    };
    if !port.is_empty() {
        return Ok((port.into(), try_one(port).map_err(|e| anyhow!("no reader on {port}: {e}"))?));
    }
    ports().into_iter().find_map(|p| try_one(&p).ok().map(|r| (p, r))).ok_or_else(|| anyhow!("no reader found: plug in a PN532 reader"))
}

/// The reader's own thread: it looks for a tag a few times a second, and does the writing.
fn watch(writes: Receiver<Write>, found: tokio::sync::mpsc::UnboundedSender<Saved>) {
    let mut reader: Option<Box<dyn Reader>> = None;
    // a tag that was already there when we started doesn't run: it has to be put down
    let mut armed = false;
    let mut next_try = Instant::now();
    let mut wait = Duration::from_millis(300);
    loop {
        let write = match writes.recv_timeout(wait) {
            Ok(w) => Some(w),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let s = store().unwrap_or_default();
        wait = Duration::from_millis(if s.on { 300 } else { 1000 });
        let gone = |now: &mut Now, why: String| (now.port, now.tag, now.error) = (None, None, why);
        if !s.on || reader.is_some() && now(|n| n.port.as_ref().is_some_and(|p| !s.port.is_empty() && *p != s.port)) {
            reader = None;
            next_try = Instant::now();
            now(|n| gone(n, String::new()));
        }
        if s.on && reader.is_none() && Instant::now() >= next_try {
            match connect(&s.port) {
                Ok((port, r)) => {
                    info!("NFC reader on {port}");
                    reader = Some(r);
                    armed = false;
                    now(|n| (n.port, n.error) = (Some(port), String::new()));
                }
                Err(e) => now(|n| gone(n, e.to_string())),
            }
            next_try = Instant::now() + Duration::from_secs(4);
        }
        let Some(r) = reader.as_deref_mut() else {
            if let Some((.., done)) = write {
                let _ = done.send(Err(anyhow!("there's no reader")));
            }
            continue;
        };
        if let Some((uid, msg, done)) = write {
            let result = match now(|n| n.tag.clone()) {
                Some(t) if t.uid == uid => nfc_tag::write(r, &t, &msg).map(|()| {
                    let holds = nfc_tag::look(r, &unhex(&t.uid), 0).ok().and_then(|t| t.holds);
                    now(|n| n.tag.as_mut().into_iter().for_each(|x| x.holds = holds.clone()));
                }),
                _ => Err(anyhow!("put that tag on the reader first")),
            };
            let _ = done.send(result);
            continue;
        }
        let seen = r.target().and_then(|t| match t {
            None => Ok(None),
            Some((uid, _)) if now(|n| n.tag.as_ref().is_some_and(|x| x.uid == nfc_tag::hex(&uid))) => Ok(Some(None)),
            Some((uid, sak)) => nfc_tag::look(r, &uid, sak).map(|t| Some(Some(t))),
        });
        match seen {
            Ok(None) => {
                armed = true;
                now(|n| n.tag = None);
            }
            Ok(Some(None)) => {}
            Ok(Some(Some(t))) => {
                let saved = s.tags.iter().find(|x| x.uid == t.uid).cloned();
                let held = now(|n| {
                    n.tag = Some(t);
                    if let Some(x) = &saved {
                        n.last = Some((x.name.clone(), crate::usage::now()));
                    }
                    n.held.is_some_and(|h| h.elapsed() < HELD_FOR)
                });
                if armed && !held && let Some(x) = saved {
                    let _ = found.send(x);
                }
                armed = false;
            }
            Err(e) => {
                // (a tag taken away half way through reading is nothing; a reader that's gone shows next time round)
                if r.target().is_err() {
                    warn!("NFC reader: {e}");
                    reader = None;
                    now(|n| gone(n, "the reader stopped answering".into()));
                }
            }
        }
    }
}
fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).filter_map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()).collect()
}

pub fn start(claude: Arc<crate::ai::Ai>) {
    let (tx, rx) = mpsc::channel();
    if WRITES.set(tx).is_err() {
        return;
    }
    let (found, mut tags) = tokio::sync::mpsc::unbounded_channel::<Saved>();
    std::thread::spawn(move || watch(rx, found));
    tokio::spawn(async move {
        while let Some(t) = tags.recv().await {
            if let Err(e) = run(&t, &claude).await {
                warn!("NFC tag: {e:#}");
                crate::extras::tell(&e.to_string().chars().take(160).collect::<String>(), "sad", true);
            }
        }
    });
}

/// A saved tag has been put down.
async fn run(t: &Saved, claude: &crate::ai::Ai) -> Result<()> {
    if crate::profiles::out() {
        bail!("sign in in the app to use your tags");
    }
    let d = &t.does;
    let say = |kind: &str, text: String| {
        hub().send_device_json(json!({"t": kind, "text": text}));
    };
    match d["type"].as_str().unwrap_or("") {
        "profile" => {
            if let Some(name) = crate::login::to_profile(d["id"].as_str().unwrap_or(""))? {
                say("toast", format!("Changing to {name}"));
            }
        }
        "ai" => {
            let p = d["platform"].as_str().unwrap_or("").to_string();
            let mut ai = json!({"platform": p});
            if let Some(m) = d["model"].as_str().filter(|m| !m.is_empty()) {
                ai[&p] = json!({"model": m});
            }
            let change = json!({"ai": ai});
            hub().save(&change)?;
            crate::history::saved(&change);
            say("toast", format!("{}: {}", t.name, describe(d)));
        }
        "setup" => {
            if !crate::app::set_device(d) {
                bail!("the bot isn't connected");
            }
            say("toast", t.name.clone());
        }
        "button" => {
            let action = button(d["id"].as_str().unwrap_or(""))?;
            let (kind, text) = crate::actions::run_action(&action, claude).await?;
            if !text.is_empty() {
                say(kind, text);
            }
        }
        "routine" => crate::routines::run_tag(d["id"].as_str().unwrap_or(""))?,
        "taskgroup" => {
            let id = d["id"].as_str().unwrap_or("");
            let t = crate::taskgroups::toggle(id).await?;
            crate::taskgroups::word(id, None, &t);
        }
        _ => {}
    }
    Ok(())
}

/// The same rule as for a tap: a button that asks first, or opens a folder, can't be pressed by a tag.
pub(crate) fn button(id: &str) -> Result<Action> {
    let cfg = hub().cfg();
    let b = crate::link::find_button(cfg.every_page(), id).ok_or_else(|| anyhow!("that tag's button has gone: choose another in the app, under NFC Tags"))?;
    if matches!(b.action.kind, Action::Folder { .. }) || b.action.needs_confirm() {
        bail!("that button has to be pressed on its own page");
    }
    Ok(b.action.kind.clone())
}

/// What a tag does, in words.
fn describe(d: &Value) -> String {
    match d["type"].as_str().unwrap_or("") {
        "profile" => {
            let id = d["id"].as_str().unwrap_or("");
            let name = profile_list().iter().find(|p| p["id"] == id).and_then(|p| p["name"].as_str().map(str::to_string));
            name.map_or("Its profile has gone".into(), |n| format!("Changes profile: {n}"))
        }
        "ai" => {
            let m = d["model"].as_str().filter(|m| !m.is_empty()).map(|m| format!(", {m}")).unwrap_or_default();
            format!("Changes AI model: {}{m}", crate::ai::display_name(d["platform"].as_str().unwrap_or("")))
        }
        "setup" => "Sets up the bot's look and volume".into(),
        "button" => match button(d["id"].as_str().unwrap_or("")) {
            Ok(_) => format!("Runs your button: {}", buttons().into_iter().find(|b| b.0 == d["id"].as_str().unwrap_or("")).map(|b| b.1).unwrap_or_default()),
            Err(_) => "Its button can't be used".into(),
        },
        "routine" => {
            let id = d["id"].as_str().unwrap_or("");
            crate::routines::names().into_iter().find(|r| r.0 == id).map_or("Its routine has gone".into(), |r| format!("Runs your routine: {}", r.1))
        }
        "taskgroup" => {
            let id = d["id"].as_str().unwrap_or("");
            crate::taskgroups::names().into_iter().find(|g| g.0 == id).map_or("Its task group has gone".into(), |g| format!("Starts or ends your task group: {}", g.1))
        }
        _ => "Does nothing yet".into(),
    }
}
fn profile_list() -> Vec<Value> {
    crate::profiles::faces().ok().and_then(|f| f["list"].as_array().cloned()).unwrap_or_default()
}
/// (id, label) of the buttons a tag may press.
pub(crate) fn buttons() -> Vec<(String, String)> {
    fn walk(list: &[crate::config::Button], out: &mut Vec<(String, String)>) {
        for b in list {
            match &b.action.kind {
                Action::Folder { buttons } => walk(buttons, out),
                _ if !b.action.needs_confirm() => out.push((b.id.clone(), b.label.clone())),
                _ => {}
            }
        }
    }
    let mut out = vec![];
    hub().cfg().pages.iter().for_each(|p| walk(&p.buttons, &mut out));
    out
}

pub fn state() -> Result<Value> {
    let s = store()?;
    let tags: Vec<Value> = s.tags.iter().map(|t| json!({"uid": t.uid, "name": t.name, "group": t.group, "location": t.location, "does": t.does, "what": describe(&t.does)})).collect();
    let (port, error, tag, last) = now(|n| (n.port.clone(), n.error.clone(), n.tag.as_ref().map(Tag::json), n.last.clone()));
    Ok(json!({"on": s.on, "chosen": s.port, "port": port, "ports": ports(), "error": error, "tag": tag, "tags": tags,
        "last": last.map(|(name, at)| json!({"name": name, "ago": crate::usage::now() - at})),
        "profiles": profile_list().into_iter().filter(|p| p["pin"] == false).collect::<Vec<_>>(),
        "ai": crate::ai::PLATFORMS.iter().map(|(id, _)| json!({"id": id, "name": crate::ai::display_name(id)})).collect::<Vec<_>>(),
        "buttons": buttons().into_iter().map(|(id, label)| json!({"id": id, "label": label})).collect::<Vec<_>>(),
        "taskgroups": crate::taskgroups::names().into_iter().map(|(id, name)| json!({"id": id, "name": name})).collect::<Vec<_>>(),
        "routines": crate::routines::names().into_iter().map(|(id, name)| json!({"id": id, "name": name})).collect::<Vec<_>>()}))
}

/// What a tag is to do, as sent by the page, checked and made whole.
fn chosen(does: &Value, before: Option<&Value>) -> Result<Value> {
    let id = || does["id"].as_str().filter(|x| !x.is_empty() && x.len() <= 80).ok_or_else(|| anyhow!("choose what it does"));
    Ok(match does["type"].as_str().unwrap_or("") {
        "none" => json!({"type": "none"}),
        "profile" => {
            let id = id()?;
            if !profile_list().iter().any(|p| p["id"] == id && p["pin"] == false) {
                bail!("a tag can only change to a profile that opens without its PIN");
            }
            json!({"type": "profile", "id": id})
        }
        "ai" => {
            let p = does["platform"].as_str().unwrap_or("");
            let m = does["model"].as_str().unwrap_or("").trim();
            if !crate::ai::PLATFORMS.iter().any(|(k, _)| *k == p) || m.len() > 80 || !m.chars().all(|c| c.is_ascii_alphanumeric() || "._:/-[]".contains(c)) {
                bail!("that doesn't look like an AI model");
            }
            json!({"type": "ai", "platform": p, "model": m})
        }
        "setup" => match before.filter(|b| b["type"] == "setup" && does["again"] != true) {
            Some(b) => b.clone(),
            None => {
                let d = hub().settings();
                if !d["theme"].is_number() {
                    bail!("connect the bot first, so that its look can be saved");
                }
                json!({"type": "setup", "theme": d["theme"], "eye": d["eye"], "brightness": d["brightness"], "volume": d["volume"]})
            }
        },
        "button" => {
            let id = id()?;
            button(id)?;
            json!({"type": "button", "id": id})
        }
        "routine" => {
            let id = id()?;
            if !crate::routines::names().iter().any(|r| r.0 == id) {
                bail!("that routine has gone");
            }
            json!({"type": "routine", "id": id})
        }
        "taskgroup" => {
            let id = id()?;
            if !crate::taskgroups::names().iter().any(|g| g.0 == id) {
                bail!("that task group has gone");
            }
            json!({"type": "taskgroup", "id": id})
        }
        _ => bail!("choose what it does"),
    })
}

/// The tag `uid` (one already saved) now runs this routine, and no other tag does. An empty `uid`: none does.
pub(crate) fn give_routine(uid: &str, id: &str) -> Result<()> {
    give("routine", uid, id)
}
/// The same for anything a tag can start by its id.
pub(crate) fn give(kind: &str, uid: &str, id: &str) -> Result<()> {
    let has = |t: &Saved| t.does["type"] == kind && t.does["id"] == id;
    if uid.is_empty() && !store()?.tags.iter().any(has) {
        return Ok(());
    }
    keep(|s| {
        if !uid.is_empty() && !s.tags.iter().any(|t| t.uid == uid) {
            bail!("that tag isn't set up yet");
        }
        for t in &mut s.tags {
            if t.uid == uid {
                t.does = json!({"type": kind, "id": id});
            } else if has(t) {
                t.does = json!({"type": "none"});
            }
        }
        Ok(())
    })
}
/// The saved tag that starts this: its number and name.
pub(crate) fn tag_of(kind: &str, id: &str) -> Option<(String, String)> {
    store().ok()?.tags.into_iter().find(|t| t.does["type"] == kind && t.does["id"] == id).map(|t| (t.uid, t.name))
}
/// Every saved tag, for choosing one: its number, its name and what it does now.
pub(crate) fn tag_names() -> Vec<Value> {
    store().unwrap_or_default().tags.iter().map(|t| json!({"uid": t.uid, "name": t.name, "what": describe(&t.does)})).collect()
}

fn short(v: &Value) -> String {
    v.as_str().unwrap_or("").trim().chars().filter(|c| !c.is_control()).take(40).collect()
}

/// Write to the tag on the reader. False: there's something on it already, so ask first.
fn write_to(uid: &str, write: &Value, replace: bool) -> Result<bool> {
    let tag = now(|n| n.tag.clone()).filter(|t| t.uid == uid).ok_or_else(|| anyhow!("put that tag on the reader first"))?;
    let msg = nfc_tag::message(write["kind"].as_str().unwrap_or(""), write["value"].as_str().unwrap_or("").trim())?;
    if tag.holds.is_some() && !replace {
        return Ok(false);
    }
    let (done, result) = mpsc::channel();
    WRITES.get().ok_or_else(|| anyhow!("there's no reader"))?.send((uid.into(), msg, done))?;
    result.recv_timeout(Duration::from_secs(20)).map_err(|_| anyhow!("the reader didn't answer"))??;
    Ok(true)
}

/// Everything the app's page can ask for. It blocks while it writes.
pub fn post(v: &Value) -> Result<Value> {
    let uid = v["uid"].as_str().unwrap_or("").to_string();
    match v["op"].as_str().unwrap_or("") {
        "open" => now(|n| n.held = Some(Instant::now())),
        "close" => now(|n| n.held = None),
        "reader" => {
            keep(|s| {
                if let Some(on) = v["on"].as_bool() {
                    s.on = on;
                }
                if let Some(p) = v["port"].as_str() {
                    if !p.is_empty() && !ports().iter().any(|x| x == p) {
                        bail!("that port isn't there");
                    }
                    s.port = p.into();
                }
                Ok(())
            })?;
        }
        "save" => {
            if uid.len() < 8 || uid.len() > 20 || !uid.chars().all(|c| c.is_ascii_hexdigit()) {
                bail!("there's no tag to save");
            }
            let name = short(&v["name"]);
            if name.is_empty() {
                bail!("give the tag a name");
            }
            let before = store()?.tags.into_iter().find(|t| t.uid == uid);
            if before.is_none() && !now(|n| n.tag.as_ref().is_some_and(|t| t.uid == uid)) {
                bail!("put that tag on the reader first");
            }
            let does = chosen(&v["does"], before.as_ref().map(|t| &t.does))?;
            if !v["write"].is_null() && !write_to(&uid, &v["write"], v["replace"] == true)? {
                return Ok(json!({"ask": true}));
            }
            let t = Saved { uid, name, group: short(&v["group"]), location: short(&v["location"]), does };
            keep(|s| {
                match s.tags.iter().position(|x| x.uid == t.uid) {
                    Some(at) => s.tags[at] = t,
                    None if s.tags.len() < 200 => s.tags.push(t),
                    None => bail!("that's as many tags as can be kept"),
                }
                Ok(())
            })?;
        }
        "forget" => keep(|s| {
            s.tags.retain(|t| t.uid != uid);
            Ok(())
        })?,
        // a group or location under a new name, or (empty) none at all
        "rename" => {
            let (from, to) = (short(&v["from"]), short(&v["to"]));
            keep(|s| {
                for t in &mut s.tags {
                    let x = if v["what"] == "group" { &mut t.group } else { &mut t.location };
                    if *x == from {
                        x.clone_from(&to);
                    }
                }
                Ok(())
            })?;
        }
        _ => bail!("unknown request"),
    }
    state()
}
