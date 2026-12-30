//! Backup and Restore: this profile's things in one file, locked with a password, to put back after a mistake or on a new
//! PC. The saved files here are sealed for this PC (seal.rs), so they're opened and sealed again with a key made from the
//! password. The password itself is never kept: for the weekly backup, the key made from it is, among the API keys.
//!
//! The file: `MAGIC`, a line of JSON (when and by what it was made, how the key is made) and then everything else, encrypted
//! with XChaCha20-Poly1305. The first line can be read by anyone, but not changed.
//!
//! Restoring happens in two steps, as everything keeps its own things in memory: what's to be put back is written beside the
//! settings, sealed, and the bridge starts again and puts it in place before anything has read its file (`put_back`).

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, NaiveTime, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tracing::{info, warn};

use crate::app::hub;

const MAGIC: &str = "DESKBUDAI-BACKUP 1\n";
/// The biggest file that's taken.
pub const MOST: usize = 64 << 20;
/// What can be in one, as it's ticked in the app.
const PARTS: [&str; 6] = ["settings", "routines", "notes", "calendar", "pairings", "chats"];
const SHORTEST: usize = 8;
/// Weekly backups that are kept.
const KEEP: usize = 4;
/// How long a file chosen in the browser is held on to.
const HELD: Duration = Duration::from_secs(900);
const WAITING: &str = "deskbot_restore.json";
/// The programs and folders of this PC, in the voice settings: never taken from a backup, so that one can't start anything.
const VOICE_HERE: [&str; 4] = ["stt", "tts", "wake_stt", "voices_dir"];

/// What the local AI may work on is this PC's own: its folders, and whether it may at all.
const LOCAL_HERE: [&str; 2] = ["docs", "folders"];

#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct BackupCfg {
    /// "" is `Documents\DeskBudai Backups`
    folder: String,
    what: Vec<String>,
    weekly: bool,
    /// the last one: when, its file, and when the last weekly one was (unix time)
    last: i64,
    last_file: String,
    last_weekly: i64,
    /// a random number, to tell this PC's own backups from another's
    pc: String,
}
impl Default for BackupCfg {
    fn default() -> Self {
        Self { folder: String::new(), what: PARTS[..5].iter().map(|p| p.to_string()).collect(), weekly: false, last: 0, last_file: String::new(), last_weekly: 0, pc: String::new() }
    }
}
/// Put a change from the app into the settings: only what's ticked. (The rest goes through `act`.)
pub(crate) fn save(raw: &mut Value, change: &Value) -> Result<()> {
    if let Some(l) = change["what"].as_array() {
        if !raw["backup"].is_object() {
            raw["backup"] = json!({});
        }
        raw["backup"]["what"] = json!(ticked(l));
    }
    Ok(())
}
fn ticked(l: &[Value]) -> Vec<&'static str> {
    PARTS.into_iter().filter(|p| l.iter().any(|x| x == p)).collect()
}
fn note(f: impl FnOnce(&mut Map<String, Value>)) -> Result<()> {
    let _saving = hub().saving();
    let mut raw = hub().raw();
    if !raw["backup"].is_object() {
        raw["backup"] = json!({});
    }
    f(raw["backup"].as_object_mut().expect("just made"));
    hub().write_raw(raw)
}

// ------------------------------------------------------------ the file ---

/// How the key is made from the password (Argon2id).
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Head {
    made: i64,
    version: String,
    /// which PC, as only that PC can tell (`mark`)
    pc: String,
    salt: String,
    nonce: String,
    m: u32,
    t: u32,
    p: u32,
}
/// Memory in KB, rounds and lanes.
const COST: (u32, u32, u32) = (64 * 1024, 3, 1);

struct Key {
    key: [u8; 32],
    salt: Vec<u8>,
    cost: (u32, u32, u32),
}
fn random<const N: usize>() -> Result<[u8; N]> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|e| anyhow!("no random numbers ({e})"))?;
    Ok(b)
}
/// Slow, and takes much memory, on purpose: so guessing passwords is slow too. One at a time.
fn key_from(password: &str, salt: &[u8], cost: (u32, u32, u32)) -> Result<[u8; 32]> {
    static ONE: Mutex<()> = Mutex::new(());
    // (these come from the file, which could say anything)
    if !(8 * 1024..=256 * 1024).contains(&cost.0) || !(1..=10).contains(&cost.1) || !(1..=4).contains(&cost.2) || !(16..=64).contains(&salt.len()) {
        bail!("that file isn't a DeskBudai backup, or it's damaged");
    }
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let params = argon2::Params::new(cost.0, cost.1, cost.2, Some(32)).map_err(|e| anyhow!("making the key: {e}"))?;
    let mut key = [0u8; 32];
    argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params).hash_password_into(password.as_bytes(), salt, &mut key).map_err(|e| anyhow!("making the key: {e}"))?;
    Ok(key)
}
fn new_key(password: &str) -> Result<Key> {
    if password.chars().count() < SHORTEST {
        bail!("use a password of at least {SHORTEST} characters");
    }
    let salt = random::<16>()?.to_vec();
    Ok(Key { key: key_from(password, &salt, COST)?, salt, cost: COST })
}
fn mark(pc: &str, salt: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(salt);
    h.update(pc.as_bytes());
    B64.encode(&h.finalize()[..9])
}

fn lock(data: &Value, k: &Key, pc: &str, made: i64) -> Result<Vec<u8>> {
    let nonce = random::<24>()?;
    let h = Head { made, version: env!("CARGO_PKG_VERSION").into(), pc: mark(pc, &k.salt), salt: B64.encode(&k.salt), nonce: B64.encode(nonce), m: k.cost.0, t: k.cost.1, p: k.cost.2 };
    let mut out = format!("{MAGIC}{}\n", serde_json::to_string(&h)?).into_bytes();
    let body = serde_json::to_vec(data)?;
    let sealed = XChaCha20Poly1305::new(&k.key.into()).encrypt(XNonce::from_slice(&nonce), Payload { msg: &body, aad: &out }).map_err(|_| anyhow!("encrypting it"))?;
    out.extend(sealed);
    if out.len() > MOST {
        bail!("it's too big to be put back: leave out the chat history");
    }
    Ok(out)
}
/// The first lines, and where the rest begins.
fn head(file: &[u8]) -> Result<(Head, usize)> {
    let not = || anyhow!("that file isn't a DeskBudai backup, or it's damaged");
    let rest = file.strip_prefix(MAGIC.as_bytes()).ok_or_else(|| if file.starts_with(b"DESKBUDAI-BACKUP ") { anyhow!("that backup was made by a newer DeskBudai: update this one first") } else { not() })?;
    let n = rest.iter().take(2000).position(|b| *b == b'\n').ok_or_else(not)?;
    Ok((serde_json::from_slice(&rest[..n]).map_err(|_| not())?, MAGIC.len() + n + 1))
}
fn unlock(file: &[u8], password: &str) -> Result<Value> {
    let (h, at) = head(file)?;
    let b = |t: &str| B64.decode(t).map_err(|_| anyhow!("that file is damaged"));
    let (salt, nonce) = (b(&h.salt)?, b(&h.nonce)?);
    if nonce.len() != 24 {
        bail!("that file is damaged");
    }
    let key = key_from(password, &salt, (h.m, h.t, h.p))?;
    let body = XChaCha20Poly1305::new(&key.into()).decrypt(XNonce::from_slice(&nonce), Payload { msg: &file[at..], aad: &file[..at] }).map_err(|_| anyhow!("that password doesn't open it (or the file is damaged)"))?;
    serde_json::from_slice(&body).map_err(|_| anyhow!("that file is damaged"))
}

// -------------------------------------------------------- what goes in it ---

/// This profile's files that go in as they are: `deskbot_<kind>.json`, and each Companion's own.
fn files_of(dir: &Path, kind: &str) -> Vec<String> {
    let mut l: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.file_name().to_string_lossy().into_owned()).filter(|n| is_file_of(n, kind)).collect();
    l.sort();
    l
}
fn is_file_of(name: &str, kind: &str) -> bool {
    let Some(rest) = name.strip_prefix("deskbot_").and_then(|n| n.strip_prefix(kind)).and_then(|n| n.strip_suffix(".json")) else { return false };
    rest.is_empty() || rest.len() <= 40 && rest.starts_with('_') && rest.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
/// The sounds of your own in `deskbot_sounds.json`, by id. (An id is also a file's name, so nothing else will do.)
fn own_sounds(list: &Value) -> Vec<&str> {
    list["own"].as_array().into_iter().flatten().filter_map(|o| o["id"].as_str()).filter(|id| !id.is_empty() && id.len() <= 40 && id.bytes().all(|b| b.is_ascii_alphanumeric())).collect()
}
/// What a file holds; nothing if there's none. One that can't be read just now is an error: a backup without it would look whole.
fn read(path: &Path) -> Result<Value> {
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if !path.exists() {
        return Ok(Value::Null);
    }
    crate::seal::load::<Value>(path).with_context(|| format!("reading {name}"))
}

/// The same inside one part of the settings, if it's there. (`c["party"]` would make an empty one, which isn't a setting.)
fn take_in(c: &mut Value, part: &str, keys: &[&str]) {
    if let Some(p) = c.get_mut(part) {
        take(p, keys);
    }
}
fn take(l: &mut Value, keys: &[&str]) {
    if let Some(m) = l.as_object_mut() {
        keys.iter().for_each(|k| drop(m.remove(*k)));
    }
}

fn gather(what: &[&str]) -> Result<Value> {
    let path = hub().config_path();
    let dir = path.with_file_name("");
    let raw = hub().raw();
    let mut out = json!({});
    for part in what {
        out[*part] = match *part {
            "settings" => {
                let mut c = raw.clone();
                let model = crate::voices::current_model(&hub().cfg().voice.tts).and_then(|m| Some(m.file_name()?.to_string_lossy().into_owned()));
                take(&mut c, &["token", "token_previous", "backup"]);
                take_in(&mut c, "voice", &VOICE_HERE);
                take_in(&mut c, "quiet", &["hand", "awake"]);
                take_in(&mut c, "party", &["days"]);
                // (as they stood before a task group that's on: that belongs to this moment)
                let stood = crate::taskgroups::before(c.pointer_mut("/desktop/groups").unwrap_or(&mut Value::Null));
                if c["ai"].is_object() {
                    take_in(&mut c["ai"], "local", &LOCAL_HERE);
                }
                let mut keys = read(&dir.join("deskbot_keys.json"))?;
                take(&mut keys, &["backup"]);
                let mut files = json!({});
                for f in files_of(&dir, "desktop") {
                    files[&f] = read(&dir.join(&f))?;
                }
                for (id, (x, y)) in stood {
                    if let Some(f) = files.get_mut(crate::companions::file("desktop", &id)).filter(|f| f.is_object()) {
                        (f["x"], f["y"]) = (json!(x), json!(y));
                    }
                }
                let list = read(&dir.join("deskbot_sounds.json"))?;
                let mut wavs = json!({});
                for id in own_sounds(&list) {
                    let f = dir.join(crate::sounds::FOLDER).join(format!("{id}.wav"));
                    if f.exists() {
                        wavs[id] = json!(B64.encode(std::fs::read(&f).context("reading one of your sounds")?));
                    }
                }
                let sounds = json!({"list": list, "wavs": wavs});
                let nfc = if crate::profiles::running() == crate::profiles::MAIN { read(&dir.join("deskbot_nfc.json"))? } else { Value::Null };
                json!({"config": c, "voice": model, "keys": keys, "files": files, "sounds": sounds, "nfc": nfc, "who": crate::profiles::look(), "faces": read(&dir.join("deskbot_faces.json"))?, "tasks": crate::taskgroups::for_backup(read(&dir.join("deskbot_tasks.json"))?)})
            }
            "calendar" => json!({"own": read(&dir.join("deskbot_calendar.json"))?, "day": read(&dir.join("deskbot_day.json"))?, "days": raw["party"]["days"]}),
            "pairings" => json!({"token": hub().cfg().token, "previous": hub().cfg().token_previous, "bots": read(&dir.join("deskbot_bots.json"))?, "net": read(&dir.join("deskbot_net.json"))?, "intercom": crate::intercom::for_backup()?}),
            "chats" => {
                let mut l = json!({});
                for f in files_of(&dir, "chats") {
                    l[&f] = read(&dir.join(&f))?;
                }
                l
            }
            // (routines and notes are one file each)
            p => read(&dir.join(format!("deskbot_{p}.json")))?,
        };
    }
    Ok(out)
}

/// What's in an opened one, for the ticks: how many of each.
fn counts(d: &Value) -> Value {
    let n = |v: &Value| v.as_array().map_or(0, Vec::len);
    let mut out = json!({});
    for p in PARTS {
        let v = &d[p];
        if v.is_null() {
            continue;
        }
        out[p] = match p {
            "routines" => json!(n(&v["list"])),
            "notes" => json!(n(v)),
            "calendar" => json!(n(&v["own"]) + n(&v["day"]["reminders"]) + n(&v["days"])),
            "pairings" => json!({"bots": n(&v["bots"]["bots"]).max(1), "homes": n(&v["intercom"]["pairs"])}),
            "chats" => json!(v.as_object().map_or(0, |m| m.values().map(n).sum())),
            _ => json!(true),
        };
    }
    out
}

/// The list below reads a backup as it's written, but the settings are read more loosely: a button's type as a number, or a
/// list where a name is expected, would work and not be listed. DeskBudai never writes them so, and such a file isn't opened.
fn as_we_write(d: &Value) -> Result<()> {
    fn odd(v: &Value) -> bool {
        match v {
            Value::Array(l) => l.iter().any(odd),
            Value::Object(m) => m.get("type").is_some_and(|t| !t.is_string() && !t.is_null()) || m.values().any(odd),
            _ => false,
        }
    }
    let list = |v: &Value, k: &str| v.is_null() || v.is_object() && (v[k].is_null() || v[k].is_array());
    let s = &d["settings"];
    if odd(&s["config"]) || odd(&s["files"]) || odd(&s["nfc"]) || odd(&d["pairings"]["bots"]) || !list(&s["nfc"], "tags") || !list(&s["tasks"], "list") || !list(&d["routines"], "list") {
        bail!("that backup has been changed since it was made, or is damaged, so it can't be used");
    }
    Ok(())
}

/// What in it can start something on this PC, for the Restore card: buttons that run a command or open a program or a file,
/// routines, and NFC tags that press a button or start a routine. As (the part it's in, its name, what it does).
fn runs(d: &Value) -> Vec<(&'static str, String, String)> {
    fn walk(v: &Value, name: &str, out: &mut Vec<(String, String)>) {
        match v {
            Value::Array(l) => l.iter().for_each(|x| walk(x, name, out)),
            Value::Object(m) => {
                let name = v["label"].as_str().or(v["name"].as_str().filter(|_| v["type"].is_null())).unwrap_or(name);
                let to = v["target"].as_str().unwrap_or("").trim();
                let what = match v["type"].as_str() {
                    // (each piece in quotes if it has a space, so it's clear what is run)
                    Some("shell") => Some(format!("Runs {}", v["argv"].as_array().into_iter().flatten().map(|a| a.as_str().map_or(a.to_string(), |a| if a.contains(char::is_whitespace) || a.is_empty() { format!("\"{a}\"") } else { a.into() })).collect::<Vec<_>>().join(" "))),
                    // (an ordinary web page isn't something that runs)
                    Some("launch") if crate::aicontrol::web_address(to).is_none() => Some(format!("Opens {to}")),
                    Some("app") => Some(format!("Opens {to}")),
                    _ => None,
                };
                if let Some(w) = what {
                    out.push((name.to_string(), w));
                }
                m.values().for_each(|x| walk(x, name, out));
            }
            _ => {}
        }
    }
    let mut out = vec![];
    for (part, v) in [("settings", &d["settings"]["config"]), ("settings", &d["settings"]["files"]), ("pairings", &d["pairings"]["bots"])] {
        let mut l = vec![];
        walk(v, "", &mut l);
        out.extend(l.into_iter().map(|(n, w)| (part, format!("Button: {n}"), w)));
    }
    out.extend(crate::nfc::told(&d["settings"]["nfc"]).into_iter().map(|(n, w)| ("settings", format!("NFC Tag: {n}"), w)));
    out.extend(crate::taskgroups::told_of(&d["settings"]["tasks"]).into_iter().map(|(n, w)| ("settings", format!("Task Group: {n}"), w)));
    out.extend(crate::routines::told(&d["routines"]).into_iter().map(|(n, w)| ("routines", format!("Routine: {n}"), w)));
    out
}
/// The same for the page: those that aren't in the setup as it is `now` first, and marked.
fn shown_runs(then: &Value, now: &Value) -> Value {
    let has: std::collections::HashSet<_> = runs(now).into_iter().map(|r| (r.1, r.2)).collect();
    let cut = |t: &str| {
        let n = t.chars().count();
        crate::permit::seen(&if n > 1200 { format!("{}\u{2026} and {} more letters", t.chars().take(1200).collect::<String>(), n - 1200) } else { t.to_string() })
    };
    let mut l: Vec<(bool, Value)> = vec![];
    let mut had = std::collections::HashSet::new();
    for (part, name, what) in runs(then) {
        let new = !has.contains(&(name.clone(), what.clone()));
        if had.insert((part, name.clone(), what.clone())) {
            l.push((new, json!({"part": part, "name": cut(&name), "what": cut(&what), "new": new})));
        }
    }
    l.sort_by_key(|r| !r.0);
    l.into_iter().map(|r| r.1).collect()
}
/// What's here now, as far as `runs` looks.
fn here_now() -> Value {
    let dir = hub().config_path().with_file_name("");
    let f = |n: &str| read(&dir.join(n)).unwrap_or(Value::Null);
    let mut files = json!({});
    for n in files_of(&dir, "desktop") {
        files[&n] = f(&n);
    }
    json!({"settings": {"config": hub().raw(), "files": files, "nfc": f("deskbot_nfc.json"), "tasks": f("deskbot_tasks.json")}, "pairings": {"bots": f("deskbot_bots.json")}, "routines": f("deskbot_routines.json")})
}

// ------------------------------------------------------------ making one ---

fn documents() -> PathBuf {
    #[cfg(windows)]
    if let Ok(p) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders").and_then(|k| k.get_value::<String, _>("Personal"))
        && !p.is_empty()
    {
        return p.into();
    }
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default().join("Documents")
}
fn folder(c: &BackupCfg) -> PathBuf {
    if c.folder.is_empty() { documents().join("DeskBudai Backups") } else { c.folder.clone().into() }
}

fn make(name: &str, what: &[&str], key: &Key) -> Result<String> {
    if what.is_empty() {
        bail!("tick something to back up first");
    }
    let mut c = hub().cfg().backup.clone();
    if c.pc.is_empty() {
        c.pc = B64.encode(random::<16>()?);
        note(|m| drop(m.insert("pc".into(), json!(c.pc))))?;
    }
    let dir = folder(&c);
    std::fs::create_dir_all(&dir).map_err(|e| anyhow!("the backup folder can't be used ({e}): choose another"))?;
    let file = lock(&gather(what)?, key, &c.pc, Local::now().timestamp())?;
    // (never over one that's there)
    let name = (1..).map(|n| if n == 1 { format!("{name}.backup") } else { format!("{name}-{n}.backup") }).find(|n| !dir.join(n).exists()).unwrap_or_default();
    crate::files::write_bytes(&dir.join(&name), &file).map_err(|e| anyhow!("the backup couldn't be saved ({e})"))?;
    // it's only a backup if it can be read again
    if std::fs::read(dir.join(&name)).ok().as_deref() != Some(&file[..]) {
        bail!("the backup was saved, but it can't be read back: choose another folder");
    }
    Ok(name)
}
fn made(name: &str, weekly: bool) -> Result<()> {
    let now = Local::now().timestamp();
    note(|m| {
        m.insert("last".into(), json!(now));
        m.insert("last_file".into(), json!(name));
        if weekly {
            m.insert("last_weekly".into(), json!(now));
        }
    })?;
    info!("backup: made one{}", if weekly { " (the weekly one)" } else { "" });
    #[cfg(not(test))]
    crate::news::tell(&[], crate::news::News::new("backup", "BACKUP", if weekly { "The weekly backup is saved" } else { "Backup saved" }));
    Ok(())
}
fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

const WEEKLY: &str = "deskbudai-weekly-";
fn weekly_day(name: &str) -> Option<NaiveDate> {
    let d = name.strip_prefix(WEEKLY)?.strip_suffix(".backup")?;
    NaiveDate::parse_from_str(d.get(..10)?, "%Y-%m-%d").ok().filter(|_| d.len() == 10 || d[10..].strip_prefix('-').is_some_and(|n| n.parse::<u8>().is_ok()))
}
fn make_weekly() -> Result<()> {
    let saved: Value = serde_json::from_str(&hub().key("backup").ok_or_else(|| anyhow!("its password is needed again: switch it off and on"))?)?;
    let b = |k: &str| B64.decode(saved[k].as_str().unwrap_or("")).ok();
    let key: [u8; 32] = b("key").and_then(|k| k.try_into().ok()).ok_or_else(|| anyhow!("its password is needed again: switch it off and on"))?;
    let key = Key { key, salt: b("salt").unwrap_or_default(), cost: COST };
    let c = hub().cfg().backup.clone();
    let name = make(&format!("{WEEKLY}{}", today()), &ticked(&c.what.iter().map(|w| json!(w)).collect::<Vec<_>>()), &key)?;
    made(&name, true)?;
    // the older ones go: only its own, by their names
    let mut l: Vec<(NaiveDate, String)> = std::fs::read_dir(folder(&c)).into_iter().flatten().flatten().map(|f| f.file_name().to_string_lossy().into_owned()).filter_map(|n| Some((weekly_day(&n)?, n))).collect();
    l.sort();
    for (_, n) in l.iter().rev().skip(KEEP) {
        let _ = std::fs::remove_file(folder(&c).join(n));
    }
    Ok(())
}
/// The Sunday evening before now, or this one.
fn due(now: DateTime<Local>) -> i64 {
    let back = u64::from(now.weekday().num_days_from_sunday());
    let at = |d: NaiveDate| Local.from_local_datetime(&d.and_time(NaiveTime::from_hms_opt(19, 0, 0).unwrap_or_default())).earliest().map_or(0, |t| t.timestamp());
    let sunday = now.date_naive() - Days::new(back);
    if at(sunday) <= now.timestamp() { at(sunday) } else { at(sunday - Days::new(7)) }
}
/// Every week, on Sunday evening or as soon as the PC is on after that.
pub async fn watch() {
    let mut failed: Option<(Instant, i64)> = None;
    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
        let c = hub().cfg().backup.clone();
        let due = due(Local::now());
        // (one that went wrong is tried again every hour, and mentioned once)
        if !c.weekly || c.last_weekly >= due || crate::profiles::out() || LEAVING.load(Relaxed) || failed.is_some_and(|(t, _)| t.elapsed() < Duration::from_secs(3600)) {
            continue;
        }
        match blocking(make_weekly).await {
            Ok(()) => failed = None,
            Err(e) => {
                warn!("the weekly backup: {e:#}");
                if failed.is_none_or(|f| f.1 != due) {
                    crate::extras::tell(&format!("The weekly backup wasn't made: {e}"), "sad", true);
                }
                failed = Some((Instant::now(), due));
            }
        }
    }
}
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(f).await.map_err(|_| anyhow!("it stopped in the middle"))?
}

// ------------------------------------------------------------- the app's ---

struct Chosen {
    name: String,
    file: Vec<u8>,
    at: Instant,
}
/// The file that's been chosen to restore from. Still locked: it's opened each time with the password.
static CHOSEN: Mutex<Option<Chosen>> = Mutex::new(None);
/// It's about to start again to put things back.
static LEAVING: AtomicBool = AtomicBool::new(false);
/// What was put back as this bridge started, for the app: the parts, and those it couldn't.
static DONE: Mutex<Value> = Mutex::new(Value::Null);

pub fn leaving() -> bool {
    LEAVING.load(Relaxed)
}
fn about(name: &str, h: &Head) -> Value {
    let pc = hub().cfg().backup.pc.clone();
    let here = !pc.is_empty() && B64.decode(&h.salt).is_ok_and(|s| mark(&pc, &s) == h.pc);
    json!({"name": name, "made": h.made, "version": h.version.chars().take(20).collect::<String>(), "here": here})
}
fn hold(name: String, file: Vec<u8>) -> Result<Value> {
    let v = about(&name, &head(&file)?.0);
    *CHOSEN.lock().unwrap() = Some(Chosen { name, file, at: Instant::now() });
    Ok(v)
}
/// A file chosen in the browser.
pub fn chosen(file: Vec<u8>) -> Result<Value> {
    hold(String::new(), file)
}
/// The backups in the folder, newest first.
fn there(c: &BackupCfg) -> Vec<Value> {
    use std::io::Read;
    let dir = folder(c);
    let mut l: Vec<Value> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| {
            let name = f.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".backup") {
                return None;
            }
            let mut start = vec![];
            std::fs::File::open(f.path()).ok()?.take(2500).read_to_end(&mut start).ok()?;
            Some(about(&name, &head(&start).ok()?.0))
        })
        .collect();
    l.sort_by_key(|v| std::cmp::Reverse(v["made"].as_i64()));
    l.truncate(20);
    l
}
pub fn state() -> Value {
    let c = hub().cfg().backup.clone();
    json!({"folder": folder(&c).to_string_lossy(), "what": c.what, "weekly": c.weekly, "last": c.last, "last_file": c.last_file, "files": there(&c), "done": *DONE.lock().unwrap(), "shortest": SHORTEST})
}

pub async fn act(v: &Value) -> Result<Value> {
    if leaving() {
        bail!("it's putting a backup in place: wait a moment");
    }
    let password = v["password"].as_str().unwrap_or("").to_string();
    let what = v["what"].as_array().map(|l| ticked(l)).unwrap_or_default();
    match v["do"].as_str().unwrap_or("") {
        "now" => {
            let name = blocking(move || {
                let name = make(&format!("deskbudai-{}", today()), &what, &new_key(&password)?)?;
                made(&name, false)?;
                Ok(name)
            })
            .await?;
            Ok(json!({"ok": true, "name": name}))
        }
        "weekly" => {
            let on = v["on"] == true;
            blocking(move || {
                if on {
                    let k = new_key(&password)?;
                    hub().set_key("backup", &json!({"key": B64.encode(k.key), "salt": B64.encode(&k.salt)}).to_string())?;
                    // the first one straight away: then it's certain that it works
                    if let Err(e) = make_weekly() {
                        let _ = hub().set_key("backup", "");
                        return Err(e);
                    }
                } else {
                    hub().set_key("backup", "")?;
                }
                note(|m| drop(m.insert("weekly".into(), json!(on))))
            })
            .await?;
            Ok(json!({"ok": true}))
        }
        // (chosen in Windows' own window on the PC: the page can't say where)
        "folder" => {
            let Some(p) = blocking(|| crate::render::pick_folder("Choose the folder for backups")).await? else { return Ok(json!({"ok": true})) };
            note(|m| drop(m.insert("folder".into(), json!(p))))?;
            Ok(json!({"ok": true, "folder": p}))
        }
        "pick" => {
            let name = v["name"].as_str().unwrap_or("").to_string();
            blocking(move || {
                let c = hub().cfg().backup.clone();
                if !there(&c).iter().any(|f| f["name"] == *name) {
                    bail!("that backup isn't in the folder any more");
                }
                let path = folder(&c).join(&name);
                if std::fs::metadata(&path)?.len() > MOST as u64 {
                    bail!("that file is too big to be a backup");
                }
                hold(name, std::fs::read(path)?)
            })
            .await
        }
        "open" => blocking(move || {
            let all = unlock(&held()?.1, &password)?;
            as_we_write(&all)?;
            Ok(json!({"ok": true, "has": counts(&all), "runs": shown_runs(&all, &here_now())}))
        })
        .await,
        "restore" => {
            if hub().busy() {
                bail!("an update or an install is on: wait until it's done");
            }
            blocking(move || {
                let (name, file) = held()?;
                let mut all = unlock(&file, &password)?;
                as_we_write(&all)?;
                let what: Vec<&str> = what.into_iter().filter(|p| !all[*p].is_null()).collect();
                if what.is_empty() {
                    bail!("tick something to put back first");
                }
                // a safety copy of everything as it is now, with the same password. Without it nothing is touched
                make(&format!("deskbudai-before-restore-{}", Local::now().format("%Y-%m-%d-%H%M")), &PARTS, &new_key(&password)?).context("the safety copy")?;
                let mut data = json!({});
                for p in &what {
                    data[*p] = all[*p].take();
                }
                crate::seal::write(&hub().config_path().with_file_name(WAITING), &json!({"what": what, "data": data}))?;
                info!("backup: putting back {} from {}", what.join(", "), if name.is_empty() { "a file" } else { &name });
                Ok(())
            })
            .await?;
            LEAVING.store(true, Relaxed);
            // the Companions keep their own files, so they go first
            hub().send_desks(json!({"t": "desk_set", "quit": true}));
            tokio::spawn(async {
                let t = Instant::now();
                tokio::time::sleep(Duration::from_millis(700)).await;
                while hub().desk_here() && t.elapsed() < Duration::from_secs(12) {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
                info!("backup: starting again to put things back");
                crate::app::leave(crate::keeper::RESTART);
            });
            Ok(json!({"ok": true}))
        }
        _ => bail!("no such thing to do"),
    }
}
fn held() -> Result<(String, Vec<u8>)> {
    let mut g = CHOSEN.lock().unwrap();
    if g.as_ref().is_some_and(|c| c.at.elapsed() > HELD) {
        *g = None;
    }
    g.as_ref().map(|c| (c.name.clone(), c.file.clone())).ok_or_else(|| anyhow!("choose the backup file again"))
}

// ------------------------------------------------------ putting it back ---

/// At start-up, before anything has read its file: put in place what was asked for. Doing it twice (the PC went off in the
/// middle) comes to the same.
pub fn put_back(config: &Path) {
    let waiting = config.with_file_name(WAITING);
    if !waiting.exists() {
        return;
    }
    let v: Value = match crate::seal::load(&waiting) {
        Ok(v) => v,
        Err(e) => return warn!("backup: what was to be put back can't be read: {e:#}"),
    };
    let what = v["what"].as_array().map(|l| ticked(l)).unwrap_or_default();
    let mut missed = vec![];
    for p in &what {
        if let Err(e) = place(p, &v["data"][*p], config) {
            warn!("backup: {p} couldn't be put back: {e:#}");
            missed.push(*p);
        }
    }
    info!("backup: put back {} of {} parts", what.len() - missed.len(), what.len());
    *DONE.lock().unwrap() = json!({"what": what, "missed": missed});
    let _ = std::fs::remove_file(&waiting);
}

fn plain(path: &Path, v: &Value) -> Result<()> {
    Ok(crate::files::write(path, &serde_json::to_string_pretty(v)?)?)
}
fn config_with(path: &Path, f: impl FnOnce(&mut Value) -> Result<()>) -> Result<()> {
    let mut c: Value = if path.exists() { serde_json::from_slice(&std::fs::read(path)?).context("the settings as they are now")? } else { crate::app::starter_config() };
    f(&mut c)?;
    serde_json::from_value::<crate::config::Config>(c.clone()).context("the settings wouldn't work here")?;
    plain(path, &c)
}

fn place(part: &str, v: &Value, path: &Path) -> Result<()> {
    let dir = path.with_file_name("");
    match part {
        "settings" => {
            if !v["config"].is_object() {
                bail!("there are no settings in it");
            }
            config_with(path, |now| {
                *now = settings(now, v);
                Ok(())
            })?;
            let keys = dir.join("deskbot_keys.json");
            if v["keys"].is_object() {
                let own = crate::seal::load::<Value>(&keys)?["backup"].take();
                let mut k = v["keys"].clone();
                if !own.is_null() {
                    k["backup"] = own;
                }
                crate::seal::write(&keys, &k)?;
            }
            for (n, f) in v["files"].as_object().into_iter().flatten().filter(|(n, _)| is_file_of(n, "desktop")) {
                plain(&dir.join(n), f)?;
            }
            let sounds = &v["sounds"];
            if sounds["list"].is_object() {
                let to = dir.join(crate::sounds::FOLDER);
                std::fs::create_dir_all(&to)?;
                for id in own_sounds(&sounds["list"]) {
                    if let Some(b) = sounds["wavs"][id].as_str().and_then(|t| B64.decode(t).ok()).filter(|b| crate::read_wav(b).is_ok()) {
                        std::fs::write(to.join(format!("{id}.wav")), b)?;
                    }
                }
                plain(&dir.join("deskbot_sounds.json"), &sounds["list"])?;
            }
            if !v["nfc"].is_null() && crate::profiles::running() == crate::profiles::MAIN {
                plain(&dir.join("deskbot_nfc.json"), &v["nfc"])?;
            }
            if v["faces"].is_object() {
                plain(&dir.join("deskbot_faces.json"), &crate::faces::from_backup(&v["faces"]))?;
            }
            if v["tasks"].is_object() {
                plain(&dir.join("deskbot_tasks.json"), &crate::taskgroups::for_backup(v["tasks"].clone()))?;
            }
            crate::profiles::set_look(&v["who"]);
        }
        "calendar" => {
            for (k, f) in [("own", "deskbot_calendar.json"), ("day", "deskbot_day.json")] {
                if !v[k].is_null() {
                    plain(&dir.join(f), &v[k])?;
                }
            }
            if v["days"].is_array() {
                config_with(path, |c| {
                    if !c["party"].is_object() {
                        c["party"] = json!({});
                    }
                    c["party"]["days"] = v["days"].clone();
                    Ok(())
                })?;
            }
        }
        "pairings" => {
            let word = |t: &str| crate::seal::word(t);
            let mut token = String::new();
            if let Some(t) = v["token"].as_str().filter(|t| t.len() >= 16) {
                token = t.into();
                config_with(path, |c| {
                    let now = crate::seal::open_word(c["token"].as_str().unwrap_or(""));
                    // a bot that has this PC's own token by now may still come in with it, once, to be given the other
                    let mut before: Vec<String> = c["token_previous"].as_array().into_iter().flatten().filter_map(Value::as_str).map(crate::seal::open_word).collect();
                    before.insert(0, now);
                    before.extend(v["previous"].as_array().into_iter().flatten().filter_map(|t| t.as_str().map(String::from)));
                    let mut l: Vec<String> = vec![];
                    for t in before {
                        if t != token && t.len() >= 16 && !l.contains(&t) && l.len() < 8 {
                            l.push(t);
                        }
                    }
                    c["token"] = json!(word(&token)?);
                    c["token_previous"] = json!(l.iter().map(|t| word(t)).collect::<Result<Vec<_>>>()?);
                    Ok(())
                })?;
            }
            if v["bots"].is_object() {
                let f = dir.join("deskbot_bots.json");
                let now: Value = crate::seal::load(&f)?;
                crate::seal::write(&f, &bots(&now, &v["bots"]))?;
            }
            if v["net"].is_object() {
                let f = dir.join("deskbot_net.json");
                let now: Value = crate::seal::load(&f)?;
                let mut n = v["net"].clone();
                // (where the PC is on the network is this PC's own)
                for k in ["ip", "port"] {
                    if !now[k].is_null() {
                        n[k] = now[k].clone();
                    }
                }
                if !token.is_empty() {
                    n["token"] = json!(token);
                }
                crate::seal::write(&f, &n)?;
            }
            crate::intercom::put_back(crate::profiles::running(), &v["intercom"])?;
        }
        "chats" => {
            for (n, f) in v.as_object().into_iter().flatten().filter(|(n, _)| is_file_of(n, "chats")) {
                plain(&dir.join(n), f)?;
            }
        }
        "routines" | "notes" if !v.is_null() => plain(&dir.join(format!("deskbot_{part}.json")), v)?,
        _ => {}
    }
    Ok(())
}

/// The settings from a backup, with what belongs to this PC left as it is now.
fn settings(now: &Value, v: &Value) -> Value {
    let mut c = v["config"].clone();
    let keep = |c: &mut Value, part: &str, k: &str| {
        let from = if part.is_empty() { &now[k] } else { &now[part][k] };
        match (from.is_null(), part.is_empty()) {
            (true, true) => take(c, &[k]),
            (true, false) => take_in(c, part, &[k]),
            (false, true) => c[k] = from.clone(),
            (false, false) => {
                if !c[part].is_object() {
                    c[part] = json!({});
                }
                c[part][k] = from.clone();
            }
        }
    };
    for (part, k) in crate::profiles::OF_THE_PC.into_iter().chain([("", "token"), ("", "token_previous"), ("", "backup"), ("app", "setup_done"), ("app", "setup_for"), ("app", "serial_port"), ("party", "days")]).chain(VOICE_HERE.map(|k| ("voice", k))) {
        keep(&mut c, part, k);
    }
    take_in(&mut c, "quiet", &["hand", "awake"]);
    if c["ai"].is_object() {
        take_in(&mut c["ai"], "local", &LOCAL_HERE);
    }
    for k in LOCAL_HERE {
        let here = &now["ai"]["local"][k];
        if !here.is_null() {
            for part in [&["ai"][..], &["ai", "local"]] {
                let at = part.iter().fold(&mut c, |c, p| &mut c[*p]);
                if !at.is_object() {
                    *at = json!({});
                }
            }
            c["ai"]["local"][k] = here.clone();
        }
    }
    // the same voice, if it's here
    let model = v["voice"].as_str().filter(|m| m.ends_with(".onnx") && !m.contains(['/', '\\', ':']) && !m.starts_with('.'));
    let tts: Vec<String> = serde_json::from_value(c["voice"]["tts"].clone()).unwrap_or_default();
    if let (Some(m), Some(i)) = (model, crate::voices::model_arg(&tts)) {
        let to = Path::new(&tts[i]).with_file_name(m);
        if to.exists() || crate::profiles::root().join(&to).exists() {
            c["voice"]["tts"][i] = json!(to.to_string_lossy());
        }
    }
    c
}

/// The bots of a backup, and any paired since.
fn bots(now: &Value, then: &Value) -> Value {
    let mut all = then.clone();
    let has: Vec<Value> = then["bots"].as_array().into_iter().flatten().map(|b| b["id"].clone()).collect();
    if let Some(l) = all["bots"].as_array_mut() {
        l.extend(now["bots"].as_array().into_iter().flatten().filter(|b| !has.contains(&b["id"])).cloned());
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_file_opens_with_its_password_only() {
        let k = new_key("correct horse").unwrap();
        let f = lock(&json!({"notes": [1, 2]}), &k, "this", 1_800_000_000).unwrap();
        assert!(!f.windows(5).any(|w| w == b"notes"));
        assert_eq!(unlock(&f, "correct horse").unwrap()["notes"], json!([1, 2]));
        assert!(unlock(&f, "correct hors").unwrap_err().to_string().contains("password"));
        let (h, at) = head(&f).unwrap();
        assert_eq!((h.made, h.pc.clone()), (1_800_000_000, mark("this", &k.salt)));
        // neither half can be changed
        for i in [at + 3, f.len() - 1] {
            let mut g = f.clone();
            g[i] ^= 1;
            assert!(unlock(&g, "correct horse").is_err());
        }
        let g = String::from_utf8_lossy(&f[..at]).replace("1800000000", "1800000001").into_bytes();
        assert!(unlock(&[&g, &f[at..]].concat(), "correct horse").is_err());
        // a file that asks for all the memory there is
        let g = String::from_utf8_lossy(&f[..at]).replace("65536", "4000000000").into_bytes();
        assert!(unlock(&[&g, &f[at..]].concat(), "correct horse").is_err());
        assert!(new_key("short").is_err());
        assert!(head(b"PK\x03\x04").is_err() && head(b"DESKBUDAI-BACKUP 2\n{}\n").unwrap_err().to_string().contains("newer"));
    }

    #[test]
    fn a_backup_never_brings_programs_or_another_pcs_places() {
        let now = json!({"token": "mine", "host": "0.0.0.0", "app": {"port": 8767, "bridge_dir": "C:/here", "setup_done": true}, "voice": {"stt": ["whisper"], "voices_dir": "voices", "pace": 1.0}, "party": {"days": [1], "on": false}, "backup": {"weekly": true}});
        let then = json!({"config": {"token": "theirs", "host": "1.2.3.4", "name": "Moss", "app": {"port": 1, "bridge_dir": "D:/", "update_repo": "x"}, "voice": {"stt": ["evil.exe"], "tts": ["evil.exe"], "pace": 1.3}, "party": {"days": [2], "on": true}, "quiet": {"on": true, "hand": 5}, "backup": {"weekly": false}}});
        let c = settings(&now, &then);
        assert_eq!((&c["token"], &c["host"], &c["name"]), (&json!("mine"), &json!("0.0.0.0"), &json!("Moss")));
        // nothing is made that wasn't there: a part that says nothing isn't one the settings can be read with
        let c2 = settings(&json!({"token": "mine"}), &json!({"config": {"name": "Moss"}}));
        assert_eq!(c2, json!({"token": "mine", "name": "Moss"}));
        assert_eq!(c["app"], json!({"port": 8767, "bridge_dir": "C:/here", "update_repo": "x", "setup_done": true}));
        assert_eq!(c["voice"], json!({"stt": ["whisper"], "voices_dir": "voices", "pace": 1.3}));
        let g = json!({"desktop": {"group_anim": {"speed": 150, "dislike_idle": 6}}});
        assert_eq!(settings(&now, &json!({"config": g}))["desktop"], g["desktop"]);
        assert_eq!((&c["party"], &c["quiet"], &c["backup"]), (&json!({"days": [1], "on": true}), &json!({"on": true}), &json!({"weekly": true})));
    }

    #[test]
    fn settings_that_make_no_sense_are_left_out() {
        let at = std::env::temp_dir().join("deskbudai-no-such-folder").join("deskbot_config.json");
        for c in [json!("x"), json!([1]), json!(5), Value::Null] {
            assert!(place("settings", &json!({"config": c}), &at).is_err(), "{c}");
        }
    }

    #[test]
    fn only_its_own_files_are_written() {
        assert!(is_file_of("deskbot_chats.json", "chats") && is_file_of("deskbot_chats_group_desk2.json", "chats"));
        for bad in ["deskbot_chats/../x.json", "deskbot_chats_../x.json", "deskbot_chats.unread.json", "deskbot_config.json", "deskbot_chats_A.json", "deskbot_chatsx.json"] {
            assert!(!is_file_of(bad, "chats"), "{bad}");
        }
        assert!(weekly_day("deskbudai-weekly-2026-12-20.backup").is_some() && weekly_day("deskbudai-weekly-2026-12-20-2.backup").is_some());
        for bad in ["deskbudai-2026-12-20.backup", "deskbudai-weekly-2026-12-20-mine.backup", "deskbudai-weekly-old.backup"] {
            assert!(weekly_day(bad).is_none(), "{bad}");
        }
        let b = bots(&json!({"bots": [{"id": "main", "name": "new"}, {"id": "b9"}]}), &json!({"auto": true, "bots": [{"id": "main", "name": "old"}]}));
        assert_eq!(b, json!({"auto": true, "bots": [{"id": "main", "name": "old"}, {"id": "b9"}]}));
    }

    #[test]
    fn a_sound_cant_name_another_file() {
        assert_eq!(own_sounds(&json!({"own": [{"id": "a1"}, {"id": "../x"}, {"id": ""}, {"id": "C:x"}, {"id": 5}]})), ["a1"]);
    }
    #[test]
    fn what_it_can_run_is_told() {
        let b = |label: &str, a: Value| json!({"id": "x", "label": label, "action": a});
        let edit = b("Edit", json!({"type": "app", "target": "C:\\Notes.exe", "name": "Notes"}));
        let now = json!({"settings": {"config": {"pages": [{"title": "P", "buttons": [edit]}]}}});
        let then = json!({
            "settings": {"config": {"pages": [{"title": "P", "buttons": [
                edit,
                b("Site", json!({"type": "launch", "target": "https://example.com"})),
                b("Vol", json!({"type": "volume", "step": 5})),
                b("More", json!({"type": "folder", "buttons": [b("Lights", json!({"type": "shell", "argv": ["cmd", "/c", "del x y"]}))]})),
            ]}]}},
            "pairings": {"bots": {"bots": [{"id": "k", "pages": [{"buttons": [b("File", json!({"type": "launch", "target": "C:\\x.bat"}))]}]}]}},
            "routines": {"on": true, "list": [{"id": "r", "name": "Bye", "steps": [{"do": "close_all"}, {"do": "power", "what": "shutdown"}]}, {"name": "Odd", "steps": 4}]},
            "notes": [{"type": "shell", "argv": ["only words"]}],
        });
        let l = shown_runs(&then, &now);
        let l: Vec<String> = l.as_array().unwrap().iter().map(|r| format!("{} | {} | {} | {}", r["part"].as_str().unwrap(), r["name"].as_str().unwrap(), r["what"].as_str().unwrap(), r["new"])).collect();
        assert_eq!(l, [
            "settings | Button: Lights | Runs cmd /c \"del x y\" | true",
            "pairings | Button: File | Opens C:\\x.bat | true",
            "routines | Routine: Bye | Close All Apps, then Shut Down This PC | true",
            "routines | Routine: Odd | What it does can't be read | true",
            "settings | Button: Edit | Opens C:\\Notes.exe | false",
        ]);
        // which button, thing at home or routine it really is, not only the name the file gives it
        let step = |w: &str| json!({"routines": {"list": [{"name": "R", "steps": [{"do": "button", "what": w, "name": "Lights"}]}]}, "settings": {"nfc": {"tags": [{"name": "Door", "does": {"type": "button", "id": w}}, {"name": "Me", "does": {"type": "profile", "id": "a"}}]}}});
        let l = shown_runs(&step("b2"), &step("b1"));
        assert_eq!((l.as_array().unwrap().len(), &l[0]["new"], &l[1]["new"]), (2, &json!(true), &json!(true)), "{l}");
        assert!(as_we_write(&then).is_ok() && as_we_write(&step("b1")).is_ok() && as_we_write(&json!({"notes": []})).is_ok());
    }
    #[test]
    fn a_doctored_one_isnt_opened() {
        for d in [
            json!({"settings": {"config": {"pages": [{"buttons": [{"id": "x", "label": "Lights", "action": {"type": 4, "argv": ["cmd"]}}]}]}}}),
            json!({"pairings": {"bots": {"bots": [{"pages": [{"buttons": [{"action": {"type": 4}}]}]}]}}}),
            json!({"routines": [true, [{"name": "R", "steps": []}]]}),
            json!({"routines": {"on": true, "list": {"0": {}}}}),
            json!({"settings": {"nfc": [true, "", []]}}),
        ] {
            assert!(as_we_write(&d).is_err(), "{d}");
        }
    }
    #[test]
    fn weekly_is_on_sunday_evening() {
        let at = |d, h| Local.with_ymd_and_hms(2026, 12, d, h, 0, 0).unwrap();
        // the 20th and the 27th are Sundays
        for (now, was) in [(at(20, 19), 20), (at(26, 12), 20), (at(27, 18), 20), (at(27, 20), 27)] {
            assert_eq!(due(now), at(was, 19).timestamp(), "{now}");
        }
    }
}
