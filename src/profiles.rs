//! Profiles: different people on one PC, each with their own settings, keys, notes, chats and bot. One is in use at a time.
//!
//! The first profile's files are where they always were, beside deskbot_config.json. Every other profile has a folder of its
//! own, `profiles/<id>/`, with the same files in it, so choosing a profile is starting the bridge on another folder. Each has
//! its own link token too, so a bot only ever connects to the profile it was paired with. Who there is, and which one is in
//! use, is in deskbot_profiles.json, which Windows encrypts for this user (seal.rs).
//!
//! A PIN keeps people who share the PC out of each other's profile in the app. It isn't a wall against someone who can read
//! this Windows account's files. Plan sign-ins (Claude Code, Codex) belong to the Windows account, so profiles share those.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result, anyhow, bail};
use axum::Json;
use axum::http::{HeaderMap, Uri};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::app::hub;

pub const MAIN: &str = "main";
const MOST: usize = 12;
const COLOURS: [&str; 6] = ["p", "g", "o", "r", "b", "y"];
/// Wrong PINs before it has to wait, and for how long (seconds; longer each time).
const TRIES: u32 = 5;
const WAIT: u64 = 60;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Pin {
    salt: String,
    hash: String,
    /// wrong ones since the last right one, and no more tries before then
    wrong: u32,
    until: u64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Profile {
    id: String,
    name: String,
    colour: String,
    pin: Option<Pin>,
    /// everyone has a PIN, but it needn't be asked for when signing in
    free: bool,
    /// sign out when the PC is locked
    lock: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Store {
    active: String,
    /// signed out: nobody has the app open, and the Companion is away
    out: bool,
    /// the file was damaged, so any PINs are gone: said on the sign-in screen until somebody signs in
    lost: bool,
    list: Vec<Profile>,
}

/// The folder everything is in: the first profile's own, and the one with the programs and voices all of them share.
static ROOT: OnceLock<PathBuf> = OnceLock::new();
static ALL: Mutex<Option<Store>> = Mutex::new(None);
/// The profile this bridge was started on. For the moment between choosing another one and starting again on it, its
/// settings and files are still the ones in hand, so nobody is let in to them (`here`).
static RUNNING: OnceLock<String> = OnceLock::new();
/// Something is listening for Windows being locked (the icon by the clock does).
pub static HEARS_LOCK: AtomicBool = AtomicBool::new(false);

pub fn root() -> PathBuf {
    ROOT.get().cloned().unwrap_or_default()
}
fn file() -> PathBuf {
    root().join("deskbot_profiles.json")
}
fn folder(id: &str) -> PathBuf {
    root().join("profiles").join(id)
}
/// Ids are made here (`new_id`), but they end up in a path: nothing else is ever used as one.
fn good_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn load() -> Result<Store> {
    let had = file().exists();
    let mut s: Store = crate::seal::load(&file()).map_err(|e| anyhow!("the profiles: {e}"))?;
    let kept = file().exists();
    s.list.retain(|p| good_id(&p.id));
    if !s.list.iter().any(|p| p.id == MAIN) {
        s.list.insert(0, Profile { id: MAIN.into(), name: me(), colour: "p".into(), ..Profile::default() });
    }
    // a folder that isn't in the list (its file was damaged) is still somebody's
    for d in std::fs::read_dir(root().join("profiles")).into_iter().flatten().flatten() {
        let id = d.file_name().to_string_lossy().into_owned();
        if good_id(&id) && d.path().join("deskbot_config.json").exists() && !s.list.iter().any(|p| p.id == id) {
            let name = id.rsplit_once('-').map_or(id.as_str(), |x| x.0);
            let name = name.get(..1).map(|c| c.to_uppercase() + &name[1..]).unwrap_or_default();
            s.list.push(Profile { id, name, colour: "b".into(), ..Profile::default() });
        }
    }
    if !s.list.iter().any(|p| p.id == s.active) || s.active != MAIN && !folder(&s.active).join("deskbot_config.json").exists() {
        s.active = MAIN.into();
    }
    // the file was put aside as damaged, or is missing though there are profiles: nobody is signed in by that
    if !kept && (had || s.list.len() > 1 || file().with_extension("unread.json").exists()) {
        (s.out, s.lost) = (true, true);
        crate::seal::write(&file(), &s).context("the profiles")?;
    }
    Ok(s)
}

/// The first name Windows has for this account.
fn me() -> String {
    let n = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    let n: String = n.split(|c: char| c.is_whitespace() || c == '.').next().unwrap_or("").chars().take(30).collect();
    if n.is_empty() { "Me".into() } else { n }
}

/// Look at the profiles or change them, and save what's changed. A change that can't be saved isn't made.
fn with<T>(f: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
    let mut g = ALL.lock().unwrap_or_else(|e| e.into_inner());
    let s = match &mut *g {
        Some(s) => s,
        none => none.insert(load()?),
    };
    let was = s.clone();
    let r = f(s);
    if *s != was
        && let Err(e) = crate::seal::write(&file(), s)
    {
        *s = was;
        return Err(e.context("that couldn't be saved on the PC"));
    }
    r
}

/// Where the settings of the profile in use are. `config`: the first profile's, as the bridge was started with.
pub fn at(config: &Path) -> Result<PathBuf> {
    let _ = ROOT.set(config.with_file_name(""));
    let id = with(|s| Ok(s.active.clone()))?;
    let _ = RUNNING.set(id.clone());
    Ok(if id == MAIN { config.to_path_buf() } else { folder(&id).join("deskbot_config.json") })
}

pub fn active() -> String {
    with(|s| Ok(s.active.clone())).unwrap_or_else(|_| MAIN.into())
}
pub fn out() -> bool {
    with(|s| Ok(s.out)).unwrap_or(false)
}

pub fn running() -> &'static str {
    RUNNING.get().map_or(MAIN, String::as_str)
}
/// Who is signed in, if this is the bridge that has their things.
pub fn signed_in() -> Option<String> {
    with(|s| Ok((!s.out && s.active == running()).then(|| s.active.clone()))).ok().flatten()
}
/// False while it's about to start again on another profile.
pub fn here() -> bool {
    active() == running()
}

/// What belongs to the PC and not to a person: the ports, and where the programs are. Every profile goes by the first one's.
pub const OF_THE_PC: [(&str, &str); 7] = [("", "host"), ("", "port"), ("app", "port"), ("app", "tray"), ("app", "autostart"), ("app", "fw_dir"), ("app", "bridge_dir")];

/// Put those into another profile's settings.
pub fn share(config: &Path, raw: &mut Value) {
    if active() == MAIN {
        return;
    }
    let Some(main) = std::fs::read_to_string(config).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return };
    share_from(&main, raw);
}
fn share_from(main: &Value, raw: &mut Value) {
    for (part, k) in OF_THE_PC {
        let v = if part.is_empty() { main.get(k) } else { main[part].get(k) }.cloned();
        let to = if part.is_empty() { &mut *raw } else { &mut raw[part] };
        match (v, to.as_object_mut()) {
            (Some(v), Some(m)) => {
                m.insert(k.into(), v);
            }
            (Some(v), None) => *to = json!({ k: v }),
            (None, Some(m)) => {
                m.remove(k);
            }
            _ => {}
        }
    }
}
/// How DeskBudai starts with Windows was changed: that's the PC's, so the first profile's settings say it too.
pub fn say_autostart(mode: &str) {
    if running() == MAIN {
        return;
    }
    let f = root().join("deskbot_config.json");
    let Some(mut main) = std::fs::read_to_string(&f).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return };
    if !main["app"].is_object() {
        main["app"] = json!({});
    }
    main["app"]["autostart"] = json!(mode);
    if let Err(e) = serde_json::to_string_pretty(&main).map_err(anyhow::Error::from).and_then(|t| Ok(crate::files::write(&f, &t)?)) {
        tracing::warn!("couldn't note how DeskBudai starts: {e:#}");
    }
}

// ---- PINs ----

fn hash(salt: &str, pin: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::digest(format!("deskbudai pin {salt} {pin}"));
    for _ in 0..100_000 {
        h = Sha256::digest(h);
    }
    h.iter().map(|b| format!("{b:02x}")).collect()
}
fn new_pin(v: &Value) -> Result<Pin> {
    let p = v.as_str().unwrap_or("");
    if p.len() != 4 || !p.bytes().all(|b| b.is_ascii_digit()) {
        bail!("a PIN is four figures");
    }
    let salt = crate::app::new_token();
    Ok(Pin { hash: hash(&salt, p), salt, ..Pin::default() })
}
impl Profile {
    /// Signing in takes the PIN.
    fn asks(&self) -> bool {
        self.pin.is_some() && !self.free
    }
    /// Is this the PIN? A profile without one takes anything.
    fn opens(&mut self, given: &str, now: u64) -> Result<()> {
        let Some(p) = &mut self.pin else { return Ok(()) };
        if now < p.until {
            let s = p.until - now;
            bail!("too many wrong PINs: try again in {}", if s > 90 { format!("{} minutes", s.div_ceil(60)) } else { format!("{s} seconds") });
        }
        if subtle::ConstantTimeEq::ct_eq(hash(&p.salt, given).as_bytes(), p.hash.as_bytes()).into() {
            (p.wrong, p.until) = (0, 0);
            return Ok(());
        }
        if given.is_empty() {
            bail!("it needs the PIN");
        }
        p.wrong += 1;
        let left = TRIES - p.wrong % TRIES;
        if p.wrong % TRIES == 0 {
            p.until = now + WAIT * (1 << (p.wrong / TRIES - 1).min(6));
            bail!("that isn't the PIN. Wait a moment before trying again");
        }
        bail!("that isn't the PIN: {left} more {}", if left == 1 { "try" } else { "tries" })
    }
}
/// (The count of wrong ones is saved whatever comes of it.)
fn check_pin(id: &str, given: &str) -> Result<()> {
    with(|s| {
        let p = s.list.iter_mut().find(|p| p.id == id).ok_or_else(|| anyhow!("that profile has gone"))?;
        Ok(p.opens(given, crate::usage::now().max(0) as u64))
    })?
}

// ---- signing in and out ----

/// For the sign-in screen.
pub fn faces() -> Result<Value> {
    with(|s| Ok(json!({"out": s.out, "lost": s.lost, "active": s.active, "list": s.list.iter().map(|p| json!({"id": p.id, "name": p.name, "colour": p.colour, "pin": p.asks()})).collect::<Vec<_>>()})))
}

/// Sign in to a profile, with its PIN or (`known`) a code its own bot showed. True: the bridge has to start again for it.
pub fn enter(id: &str, pin: &str, known: bool) -> Result<bool> {
    if !known && with(|s| Ok(s.list.iter().any(|p| p.id == id && p.asks())))? {
        check_pin(id, pin)?;
    }
    if running() != id {
        not_busy()?;
    }
    with(|s| {
        let p = s.list.iter_mut().find(|p| p.id == id).ok_or_else(|| anyhow!("that profile has gone"))?;
        // (a right PIN has cleared these already; with a PIN that isn't asked for, wrong tries at it elsewhere still count)
        if known && let Some(p) = &mut p.pin {
            (p.wrong, p.until) = (0, 0);
        }
        (s.active, s.out, s.lost) = (id.into(), false, false);
        Ok(())
    })?;
    crate::login::forget_code();
    crate::desk::poke();
    Ok(running() != id)
}
/// This profile's name, if it's one that opens without its PIN and can be changed to now.
pub fn open_one(id: &str) -> Result<String> {
    if !here() {
        bail!("it's already changing profile");
    }
    with(|s| match s.list.iter().find(|p| p.id == id) {
        Some(p) if !p.asks() => Ok(p.name.clone()),
        Some(_) => bail!("that profile asks for its PIN, so sign in to it in the app"),
        None => bail!("that profile has gone"),
    })
}
/// The next profile round that doesn't ask for its PIN, for changing to it by tapping the bot: its id and name.
pub fn next_open() -> Result<(String, String)> {
    if !here() {
        bail!("it's already changing profile");
    }
    with(|s| {
        if s.out {
            bail!("nobody is signed in: sign in in the app first");
        }
        next_of(s).map(|p| (p.id.clone(), p.name.clone())).ok_or_else(|| anyhow!("there's no other profile that opens without its PIN"))
    })
}
fn next_of(s: &Store) -> Option<&Profile> {
    let at = s.list.iter().position(|p| p.id == s.active)?;
    s.list[at + 1..].iter().chain(&s.list[..at]).find(|p| !p.asks())
}
/// Someone's PIN is forgotten: their bot can only show a code while their profile is the one in use. Nobody is signed in
/// by it, or signed out: if theirs is in use already there's nothing to do.
pub fn wake(id: &str) -> Result<bool> {
    if !out() {
        if id == active() && here() {
            return Ok(false);
        }
        bail!("someone else is signed in: they have to sign out first");
    }
    if running() != id {
        not_busy()?;
    }
    with(|s| {
        if !s.list.iter().any(|p| p.id == id) {
            bail!("that profile has gone");
        }
        if !s.out {
            bail!("someone has just signed in"); // (since it was looked at above)
        }
        s.active = id.into();
        Ok(())
    })?;
    crate::login::forget_code();
    Ok(running() != id)
}
fn not_busy() -> Result<()> {
    if hub().busy() {
        bail!("an install or update is running: wait until it's done");
    }
    Ok(())
}
pub fn leave() -> Result<()> {
    with(|s| {
        s.out = true;
        Ok(())
    })?;
    crate::login::everyone_out();
    crate::desk::poke();
    hub().event(json!({"k": "state"}));
    tracing::info!("signed out of the app");
    Ok(())
}
/// Windows was locked.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn locked() {
    let wants = with(|s| Ok(!s.out && s.list.iter().any(|p| p.id == s.active && p.lock))).unwrap_or(false);
    if wants && let Err(e) = leave() {
        tracing::warn!("couldn't sign out: {e:#}");
    }
}
/// What the security check needs to know: how many profiles there are, who has no PIN, whose isn't asked for, and who wants signing out on lock.
pub struct Guarded {
    pub count: usize,
    pub none: Vec<String>,
    pub free: Vec<String>,
    pub lock: Vec<String>,
}
pub fn guarded() -> Result<Guarded> {
    let names = |s: &Store, f: fn(&Profile) -> bool| s.list.iter().filter(|p| f(p)).map(|p| p.name.clone()).collect();
    with(|s| Ok(Guarded { count: s.list.len(), none: names(s, |p| p.pin.is_none()), free: names(s, |p| p.pin.is_some() && p.free), lock: names(s, |p| p.lock) }))
}
/// Everyone's settings folder, with their name.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn folders() -> Vec<(String, PathBuf)> {
    with(|s| Ok(s.list.iter().map(|p| (p.name.clone(), if p.id == MAIN { root() } else { folder(&p.id) })).collect())).unwrap_or_default()
}
/// Everyone here: id and name.
pub fn people() -> Vec<(String, String)> {
    with(|s| Ok(s.list.iter().map(|p| (p.id.clone(), p.name.clone())).collect())).unwrap_or_default()
}
/// Where this one's files are, if there is such a profile.
pub fn folder_of(id: &str) -> Option<PathBuf> {
    with(|s| Ok(s.list.iter().any(|p| p.id == id))).unwrap_or(false).then(|| if id == MAIN { root() } else { folder(id) })
}
/// The name and colour of the one in use, for a backup; and to put them back.
pub fn look() -> Value {
    with(|s| Ok(s.list.iter().find(|p| p.id == running()).map(|p| json!({"name": p.name, "colour": p.colour})))).ok().flatten().unwrap_or_default()
}
pub fn set_look(v: &Value) {
    let _ = with(|s| {
        if let Some(p) = s.list.iter_mut().find(|p| p.id == running()) {
            p.name = clean_name(&v["name"]).unwrap_or(std::mem::take(&mut p.name));
            if let Some(c) = v["colour"].as_str().filter(|c| COLOURS.contains(c)) {
                p.colour = c.into();
            }
        }
        Ok(())
    });
}
/// Start again on the profile that's now in use. The keeper brings the bridge straight back.
pub fn start_again() {
    tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        tracing::info!("starting again on another profile");
        crate::app::leave(crate::keeper::RESTART);
    });
}

// ---- the Profiles section ----

fn bot_of(id: &str) -> Value {
    // the name the bot goes by is in that profile's own settings
    let f = if id == MAIN { root().join("deskbot_config.json") } else { folder(id).join("deskbot_config.json") };
    let v: Value = std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    v["name"].as_str().filter(|n| !n.is_empty()).map_or(Value::Null, |n| json!(n))
}
pub fn state() -> Result<Value> {
    with(|s| {
        Ok(json!({"active": s.active, "hears_lock": HEARS_LOCK.load(Relaxed), "list": s.list.iter().map(|p| json!({"id": p.id, "name": p.name, "colour": p.colour, "pin": p.pin.is_some(), "asks": p.asks(), "lock": p.lock, "main": p.id == MAIN, "bot": bot_of(&p.id)})).collect::<Vec<_>>()}))
    })
}

fn new_id(name: &str) -> String {
    let s: String = name.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).take(16).collect();
    format!("{}-{}", if s.is_empty() { "profile" } else { &s }, &crate::app::new_token()[..6])
}
fn clean_name(v: &Value) -> Result<String> {
    let n: String = v.as_str().unwrap_or("").trim().chars().filter(|c| !c.is_control()).take(30).collect();
    if n.is_empty() {
        bail!("give it a name");
    }
    Ok(n)
}

/// The settings a new profile starts with: a copy of this one's, or the usual ones with this PC's speech programs. Its link
/// token is new either way, and keys and sign-ins are never copied.
fn first_settings(now: &Value, copy: bool) -> Result<Value> {
    let mut raw = if copy { now.clone() } else { crate::app::starter_config() };
    raw["token"] = json!(crate::seal::word(&crate::app::new_token())?);
    if let Some(m) = raw.as_object_mut() {
        m.remove("token_previous");
    }
    if !copy {
        for k in ["stt", "tts", "voices_dir", "wake_stt", "questions_with"] {
            if let Some(v) = now["voice"].get(k) {
                if !raw["voice"].is_object() {
                    raw["voice"] = json!({});
                }
                raw["voice"][k] = v.clone();
            }
        }
        // there's no bot yet, so the Companion is on if it is here
        if let Some(on) = now["desktop"].get("on") {
            raw["desktop"] = json!({"on": on});
        }
    }
    if !raw["app"].is_object() {
        raw["app"] = json!({});
    }
    share_from(now, &mut raw);
    if let Some(m) = raw["app"].as_object_mut() {
        m.remove("setup_done");
        m.remove("setup_for");
    }
    Ok(raw)
}

/// A new profile; returns its id. `copy`: with the settings of the one in use, not the usual ones.
pub fn add(name: &Value, pin: &Value, copy: bool) -> Result<String> {
    let name = clean_name(name)?;
    let pin = Some(new_pin(pin)?);
    let raw = first_settings(&hub().raw(), copy)?;
    with(|s| {
        if s.list.len() >= MOST {
            bail!("that's {MOST} already: remove one first");
        }
        let id = new_id(&name);
        let d = folder(&id);
        std::fs::create_dir_all(&d).context("making its folder")?;
        crate::files::write(&d.join("deskbot_config.json"), &serde_json::to_string_pretty(&raw)?).context("saving its settings")?;
        if copy {
            let each = crate::companions::list(&hub().cfg()).into_iter().map(|c| crate::companions::file("desktop", &c.id));
            crate::sounds::copy_to(&d).context("copying the sounds")?;
            for f in each {
                let from = hub().config_path().with_file_name(&f);
                if from.exists() {
                    std::fs::copy(from, d.join(&f)).context("copying the settings")?;
                }
            }
        }
        let colour = COLOURS.iter().find(|c| !s.list.iter().any(|p| p.colour == **c)).unwrap_or(&"b").to_string();
        s.list.push(Profile { id: id.clone(), name, colour, pin, ..Profile::default() });
        Ok(id)
    })
}

/// `forgot`: the PIN was forgotten, and this browser has just shown a code from that profile's own bot instead.
fn change(v: &Value, forgot: bool) -> Result<()> {
    let id = v["id"].as_str().unwrap_or("");
    let gone = || anyhow!("that profile has gone");
    match v["op"].as_str().unwrap_or("") {
        "add" => {
            add(&v["name"], &v["pin"], v["copy"] == true).map(|_| ())
        }
        "set" => with(|s| {
            let mine = s.active == id;
            let p = s.list.iter_mut().find(|p| p.id == id).ok_or_else(gone)?;
            if !mine && p.pin.is_some() {
                bail!("sign in to that profile to change it");
            }
            if v.get("name").is_some() {
                p.name = clean_name(&v["name"])?;
            }
            if let Some(c) = v["colour"].as_str().filter(|c| COLOURS.contains(c)) {
                p.colour = c.into();
            }
            if let Some(on) = v["lock"].as_bool() {
                p.lock = on;
            }
            Ok(())
        }),
        "pin" => {
            if !forgot {
                check_pin(id, v["old"].as_str().unwrap_or(""))?;
            }
            let new = new_pin(&v["pin"])?;
            with(|s| {
                if s.active != id {
                    bail!("sign in to that profile to change its PIN");
                }
                let p = s.list.iter_mut().find(|p| p.id == id).ok_or_else(gone)?;
                p.pin = Some(new);
                if let Some(on) = v["asks"].as_bool() {
                    p.free = !on;
                }
                Ok(())
            })
        }
        // whether signing in asks for it. Either way takes the PIN itself: a visitor in an open profile mustn't shut its owner out
        "asks" => {
            let on = v["on"].as_bool().ok_or_else(|| anyhow!("on or off?"))?;
            check_pin(id, v["old"].as_str().unwrap_or(""))?;
            with(|s| {
                if s.active != id {
                    bail!("sign in to that profile to change that");
                }
                let p = s.list.iter_mut().find(|p| p.id == id).ok_or_else(gone)?;
                if p.pin.is_none() {
                    bail!("choose a PIN first");
                }
                p.free = !on;
                Ok(())
            })
        }
        "remove" => {
            if id == MAIN {
                bail!("the first profile can't be removed: DeskBudai's own files are with it");
            }
            check_pin(id, v["old"].as_str().unwrap_or(""))?;
            with(|s| {
                if s.active == id {
                    bail!("that one is in use: switch to another profile first");
                }
                let at = s.list.iter().position(|p| p.id == id).ok_or_else(gone)?;
                let d = folder(id);
                if d.exists() {
                    std::fs::remove_dir_all(&d).context("removing its files")?;
                }
                s.list.remove(at);
                Ok(())
            })?;
            crate::intercom::forget(id);
            Ok(())
        }
        _ => bail!("unknown change"),
    }
}

fn answer(r: Result<Value>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": format!("{e:#}")}))).into_response(),
    }
}
/// For the page that asked: it's told if it can choose a new PIN without the old one.
fn state_for(uri: &Uri, h: &HeaderMap) -> Result<Value> {
    let mut v = state()?;
    // (an older version could leave a profile without a PIN, and a damaged file loses them)
    v["choose"] = json!(!crate::login::off() && v["list"].as_array().is_some_and(|l| l.iter().any(|p| p["id"] == v["active"] && p["pin"] == false)));
    v["forgot"] = json!(crate::login::forgot(h, uri, &active()));
    Ok(v)
}
pub async fn get(uri: Uri, h: HeaderMap) -> Response {
    answer(state_for(&uri, &h))
}
pub async fn post(uri: Uri, h: HeaderMap, Json(v): Json<Value>) -> Response {
    // (only a new PIN: one that nobody remembers mustn't be left in place, not asked for)
    let pin = v["op"] == "pin";
    let forgot = pin && crate::login::forgot(&h, &uri, v["id"].as_str().unwrap_or(""));
    let r = change(&v, forgot).and_then(|()| {
        if pin {
            crate::login::remembered(); // once only
        }
        state_for(&uri, &h)
    });
    if r.is_ok() {
        hub().event(json!({"k": "profiles"}));
    }
    answer(r)
}
pub async fn post_out() -> Response {
    answer(leave().map(|()| json!({"ok": true})))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pins() {
        for bad in [json!(""), json!("123"), json!("12a4"), json!("12345"), json!("１２３４"), json!(1234)] {
            assert!(new_pin(&bad).is_err());
        }
        let mut p = Profile { pin: Some(new_pin(&json!("0420")).unwrap()), ..Profile::default() };
        assert!(p.opens("", 0).is_err() && p.opens("1111", 0).is_err() && p.opens("0420", 0).is_ok());
        assert_eq!(p.pin.as_ref().unwrap().wrong, 0);
        assert!((0..5).all(|_| p.opens("9999", 100).is_err()));
        assert!(p.opens("0420", 100 + WAIT - 1).is_err(), "it has to wait, even with the right one");
        assert!(p.clone().opens("0420", 100 + WAIT).is_ok());
        assert!((0..5).all(|_| p.opens("9999", 1000).is_err()) && p.pin.as_ref().unwrap().until == 1000 + 2 * WAIT, "longer the next time");
        assert!(Profile::default().opens("", 0).is_ok());
        assert!(!Profile::default().asks() && p.asks() && !Profile { free: true, ..p }.asks());
    }
    #[test]
    fn taps_never_pass_a_pin() {
        let p = |id: &str, free| Profile { id: id.into(), pin: Some(new_pin(&json!("0420")).unwrap()), free, ..Profile::default() };
        let s = |active: &str| Store { active: active.into(), list: vec![p("a", true), p("b", false), p("c", true)], ..Store::default() };
        let next = |active: &str| next_of(&s(active)).map(|p| p.id.clone());
        assert_eq!((next("a").as_deref(), next("b").as_deref(), next("c").as_deref()), (Some("c"), Some("c"), Some("a")));
        assert!(next_of(&Store { active: "a".into(), list: vec![p("a", true), p("b", false)], ..Store::default() }).is_none());
    }
    #[test]
    fn ids_are_safe_in_a_path() {
        for bad in ["", "..", "a/b", "a\\b", "C:", "Sam", "a.b", "é"] {
            assert!(!good_id(bad), "{bad}");
        }
        assert!(good_id(&new_id("Sam O'Neil/../")) && good_id(&new_id("日本")) && good_id(MAIN));
    }
    #[test]
    fn a_new_profile_starts_clean() {
        let now = json!({"token": "secret", "token_previous": ["old"], "port": 9000, "name": "Budai", "app": {"port": 9001, "setup_done": true}, "voice": {"stt": ["whisper"], "speak": "all"}, "desktop": {"on": true, "x": 1}});
        for copy in [true, false] {
            let r = first_settings(&now, copy).unwrap();
            assert!(!r["token"].as_str().unwrap().is_empty() && r["token"] != "secret" && r.get("token_previous").is_none());
            assert_eq!((&r["port"], &r["app"]["port"], &r["voice"]["stt"], &r["desktop"]["on"]), (&json!(9000), &json!(9001), &json!(["whisper"]), &json!(true)));
            assert!(r["app"].get("setup_done").is_none());
            assert_eq!(r["name"] == "Budai", copy);
        }
    }
}
