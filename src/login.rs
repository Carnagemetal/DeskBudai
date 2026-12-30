//! Who may use the app page. It listens on this PC only, but other Windows accounts and boxed-in programs on the PC can
//! reach that too, so the page has to show that it's yours, once in each browser, in one of two ways:
//! - Opening DeskBudai from its icon or shortcut adds a ticket to the address, good for a minute or two. Making one takes
//!   the key in deskbot_app.json, which Windows encrypts for this user (seal.rs).
//! - In any other browser, the bot and the Companion show a six-figure code to type in.
//!
//! The browser then gets a pass of its own: a random value, kept in the page's own storage and sent with each request. (Not a
//! cookie: those go to every program serving pages on 127.0.0.1, whatever its port. Page storage is kept apart by port.) Only
//! a hash of it is saved here. A pass is for one profile (profiles.rs), and signing out leaves it good for the sign-in
//! screen alone.
//!
//! A program running as you can still read what you can read: this isn't a wall against those.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::Request;
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::profiles;

const LOGIN_PAGE: &str = include_str!("web/login.html");
const LOGIN_JS: &str = include_str!("web/login.js");
const IN_JS: &str = include_str!("web/in.js");
const HEADER: &str = "x-deskbot-pass";

/// The app's own files, set once at the start by the bridge and by its short-lived helpers.
static FILE: OnceLock<PathBuf> = OnceLock::new();
pub fn at(config: &Path) {
    let _ = FILE.set(config.with_file_name("deskbot_app.json"));
}

/// A browser that has shown it's yours.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
struct Pass {
    /// a hash of its value
    h: String,
    at: u64,
    /// the profile it's signed in to; none: only the sign-in screen
    #[serde(default)]
    who: Option<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    key: String,
    passes: Vec<Pass>,
}
static SAVED: Mutex<Option<Saved>> = Mutex::new(None);
const MOST: usize = 30;
const LIFE: u64 = 365 * 24 * 3600;

pub(crate) fn random_hex() -> String {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).expect("no random numbers");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The bridge's key and the passes it has given out, saved if `f` says they've changed.
fn with<T>(f: impl FnOnce(&mut Saved) -> (bool, T)) -> T {
    let mut g = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(|| FILE.get().and_then(|f| crate::seal::load(f).ok()).unwrap_or_default());
    let new = s.key.len() != 64;
    if new {
        *s = Saved { key: random_hex(), passes: vec![] };
    }
    let (changed, r) = f(s);
    if (new || changed)
        && let Some(Err(e)) = FILE.get().map(|f| crate::seal::write(f, s))
    {
        tracing::warn!("couldn't save who is signed in to the app: {e:#}");
    }
    r
}
fn key() -> String {
    with(|s| (false, s.key.clone()))
}

/// The bridge itself: have the key ready before any window is opened.
pub fn ready() {
    key();
}

pub(crate) fn hash(parts: &[&str]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u32).to_le_bytes());
        h.update(p.as_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn same(a: &str, b: &str) -> bool {
    a.as_bytes().ct_eq(b.as_bytes()).into()
}

fn minute() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 60).unwrap_or(0)
}

fn ticket(key: &str, minute: u64) -> String {
    hash(&["deskbot ticket", key, &minute.to_string()])
}

/// The app's address with a ticket in it, for opening its window.
pub fn address(plain: &str) -> String {
    // (read afresh in the helper that only opens a window: it never makes a key of its own)
    let known = SAVED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|s| s.key.clone());
    match known.or_else(|| crate::seal::load::<Saved>(FILE.get()?).ok().map(|s| s.key)).filter(|k| k.len() == 64) {
        Some(k) => format!("{plain}?in={}", ticket(&k, minute())),
        None => plain.into(), // it asks for a code instead
    }
}

fn pass_hash(value: &str) -> String {
    hash(&["deskbot pass", value])
}
fn now() -> u64 {
    minute() * 60
}

/// A new pass, for the profile in use or (signed out) for the sign-in screen. `old`: the one that browser had.
fn give(old: Option<&str>) -> (String, bool) {
    let who = profiles::signed_in();
    let (value, inside) = (random_hex(), who.is_some());
    with(|s| {
        s.passes.retain(|p| now().saturating_sub(p.at) < LIFE && old.is_none_or(|o| p.h != pass_hash(o)));
        let over = (s.passes.len() + 1).saturating_sub(MOST);
        s.passes.drain(..over);
        s.passes.push(Pass { h: pass_hash(&value), at: now(), who });
        (true, ())
    });
    (value, inside)
}

/// The pass sent with a request: in a header, or in the address for the one thing a page can't add one to.
fn sent(h: &HeaderMap, uri: &Uri) -> Option<String> {
    let from_address = || {
        let q = uri.query().filter(|_| uri.path() == "/api/events")?;
        q.split('&').find_map(|p| p.strip_prefix("pass=")).map(String::from)
    };
    h.get(HEADER).and_then(|v| v.to_str().ok()).map(String::from).or_else(from_address).filter(|v| v.len() == 64)
}
/// Who a pass is for: None if it's no good, Some(None) if it only opens the sign-in screen.
fn whose(value: &str) -> Option<Option<String>> {
    let h = pass_hash(value);
    with(|s| (false, s.passes.iter().find(|p| same(&p.h, &h) && now().saturating_sub(p.at) < LIFE).map(|p| p.who.clone())))
}
fn inside(who: &Option<String>) -> bool {
    who.is_some() && *who == profiles::signed_in()
}
/// Signed out: every browser is back at the sign-in screen, and what they're still being sent stops.
pub fn everyone_out() {
    with(|s| {
        s.passes.iter_mut().for_each(|p| p.who = None);
        (true, ())
    });
    forget_code();
    remembered();
    ROUND.fetch_add(1, Relaxed);
}
/// Goes up when everyone is signed out, or someone else signs in.
pub static ROUND: AtomicU32 = AtomicU32::new(0);

/// The browser that has just signed in with a code from its own bot, in place of a PIN: whose, and when. For a few minutes
/// it can choose a new PIN without the old one, once.
static FORGOT: Mutex<Option<(String, String, Instant)>> = Mutex::new(None);
const FORGOT_LIFE: Duration = Duration::from_secs(10 * 60);

/// May this browser change `id`'s PIN without the old one?
pub fn forgot(h: &HeaderMap, uri: &Uri, id: &str) -> bool {
    let Some((pass, who)) = known(h, uri) else { return false };
    let g = FORGOT.lock().unwrap();
    inside(&who) && who.as_deref() == Some(id) && g.as_ref().is_some_and(|(p, w, at)| same(p, &pass_hash(&pass)) && w == id && at.elapsed() < FORGOT_LIFE)
}
pub fn remembered() {
    *FORGOT.lock().unwrap() = None;
}

/// The tests drive the page without signing in; `DESKBOT_LOGIN` turns it back on for the sign-in's own test.
pub fn off() -> bool {
    static OFF: OnceLock<bool> = OnceLock::new();
    *OFF.get_or_init(|| cfg!(feature = "test-switches") && std::env::var_os("DESKBOT_DRYRUN").is_some() && std::env::var_os("DESKBOT_LOGIN").is_none())
}

/// Before anything else is answered: None to go on, or the answer for someone who isn't signed in.
pub fn check(req: &Request) -> Option<Response> {
    let path = req.uri().path();
    // the page's own files hold nothing private; what they show comes from the API
    if off() || !path.starts_with("/api/") {
        return None;
    }
    // Spotify sends the browser back to the first; it has its own one-time check, and Claude's calls are signed (mcp.rs). The others are the sign-in screen's own
    if matches!(path, "/api/spotify/callback" | "/api/mcp" | "/api/login/ask" | "/api/login/open" | "/api/login" | "/api/login/who" | "/api/login/as" | "/api/login/bot" | "/api/login/add") {
        return None;
    }
    let pass = sent(req.headers(), req.uri());
    if pass.as_deref().and_then(whose).is_some_and(|w| inside(&w)) {
        return None;
    }
    match path {
        // a window that was open before passes were needed: these two make it load itself again
        "/api/state" if pass.is_none() => Some(Json(json!({"page_id": "sign-in", "boot": "sign-in"})).into_response()),
        "/api/events" => Some(([(header::CONTENT_TYPE, "text/event-stream"), (header::CACHE_CONTROL, "no-store")], "data: {}\n\n").into_response()),
        _ => Some(refused()),
    }
}
fn refused() -> Response {
    (StatusCode::UNAUTHORIZED, Json(json!({"error": "sign in first: open DeskBudai from its icon by the clock"}))).into_response()
}

/// The sign-in screen.
pub async fn page() -> Response {
    let csp = "default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'";
    let mut r = ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store"), (header::CONTENT_SECURITY_POLICY, csp)], LOGIN_PAGE).into_response();
    // the cookie from before 0.9.27 opens nothing any more: have the browser forget it
    if let Ok(v) = format!("deskbudai_{}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0", crate::app::hub().app_port).parse() {
        r.headers_mut().insert(header::SET_COOKIE, v);
    }
    r
}
pub async fn script() -> Response {
    ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], LOGIN_JS).into_response()
}
/// Runs before anything else in the app's page: sends the pass with each request, or goes to the sign-in screen.
pub async fn first_script() -> Response {
    let js = if off() { "\"use strict\";\nwindow.passed = (u) => u;\nwindow.signInAgain = () => location.reload();\n" } else { IN_JS };
    ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], js).into_response()
}

struct Code {
    code: String,
    /// the profile it opens in place of a PIN; none: it only lets a browser in to the page
    who: Option<String>,
    at: Instant,
    tries: u8,
}
static CODE: Mutex<Option<Code>> = Mutex::new(None);
const CODE_LIFE: Duration = Duration::from_secs(120);
const CODE_EVERY: Duration = Duration::from_secs(20);

fn bad(t: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({"error": t}))).into_response()
}

/// Show a new code. `pin_of`: for that profile's forgotten PIN. The bot shows it, and so does the Companion while someone is
/// signed in; signed out it's the bot alone, as the Companion can still be on its way off a screen anyone may be at.
pub async fn ask(Json(v): Json<Value>) -> Response {
    let hub = crate::app::hub();
    let who = v["pin_of"].as_str().map(String::from);
    if !profiles::here() || who.as_ref().is_some_and(|w| *w != profiles::active()) {
        return bad("that profile isn't the one in use: go back and choose it again");
    }
    let mut now = CODE.lock().unwrap();
    let out = profiles::out();
    // (one for a PIN can take the place of a browser's at once, but not the other way: that would be a way round the wait)
    if now.as_ref().is_some_and(|c| c.at.elapsed() < CODE_EVERY && (who.is_none() || c.who.is_some())) {
        return bad("a code was shown a moment ago: type that one, or wait 20 seconds");
    }
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("no random numbers");
    let code = format!("{:06}", u64::from_le_bytes(b) % 1_000_000);
    let show = json!({"t": "toast", "code": true, "text": format!("App code: {code}")});
    if !(hub.send_code(show, !out)) {
        return bad(if out { "the bot isn't connected, so there's nowhere to show a code" } else { "the bot and the Companion aren't connected, so there's nowhere to show a code. Open DeskBudai from its icon by the clock instead" });
    }
    *now = Some(Code { code, who, at: Instant::now(), tries: 0 });
    Json(json!({"ok": true})).into_response()
}

/// A code is only good for how things were when it was asked for: anyone signing in or out ends it.
pub fn forget_code() {
    if CODE.lock().unwrap().take().is_some() {
        crate::app::hub().send_code(json!({"t": "code_done"}), true);
    }
}
fn try_code(slot: &mut Option<Code>, given: &str, who: Option<&str>) -> bool {
    let Some(c) = slot.as_mut().filter(|c| c.at.elapsed() < CODE_LIFE && c.tries < 5 && c.who.as_deref() == who) else { return false };
    c.tries += 1;
    if same(&c.code, given) {
        *slot = None; // once only
        return true;
    }
    false
}

/// A ticket from the icon, or the code typed in on the sign-in screen: this browser gets a pass.
pub async fn enter(Json(v): Json<Value>) -> Response {
    let text = |k: &str| v[k].as_str().unwrap_or("").trim().to_string();
    let (key, given) = (key(), text("ticket"));
    let ticket_ok = !given.is_empty() && [minute(), minute().saturating_sub(1)].iter().any(|m| same(&given, &ticket(&key, *m)));
    if !ticket_ok {
        if v.get("ticket").is_some() {
            return bad("that link has run out: open DeskBudai from its icon again");
        }
        if !try_code(&mut CODE.lock().unwrap(), &text("code"), None) {
            return bad("that isn't the code, or it has run out: ask for a new one");
        }
        crate::app::hub().send_code(json!({"t": "code_done"}), true);
    }
    let old = text("old");
    let (pass, inside) = give((old.len() == 64).then_some(old.as_str()));
    Json(json!({"pass": pass, "in": inside})).into_response()
}

/// A browser that has a pass, good for the sign-in screen at least.
fn known(h: &HeaderMap, uri: &Uri) -> Option<(String, Option<String>)> {
    let p = sent(h, uri)?;
    whose(&p).map(|w| (p, w))
}
fn answer(r: anyhow::Result<Value>) -> Response {
    r.map_or_else(|e| bad(&format!("{e:#}")), |v| Json(v).into_response())
}

/// Who there is to sign in as.
pub async fn who(uri: Uri, h: HeaderMap) -> Response {
    let Some((_, who)) = known(&h, &uri) else { return refused() };
    answer(profiles::faces().map(|mut v| {
        v["in"] = json!(inside(&who));
        v["boot"] = json!(crate::app::boot_id());
        v["bot"] = json!(crate::app::hub().here(crate::bots::MAIN));
        v
    }))
}
/// Change to the next profile that doesn't ask for its PIN (taps on the bot); returns its name. The bridge starts again
/// for it, and every window has to sign in again, as when it's changed in the app.
pub fn next_profile() -> anyhow::Result<String> {
    let (id, name) = profiles::next_open()?;
    if profiles::enter(&id, "", false)? {
        with(|s| {
            for p in &mut s.passes {
                p.who = None;
            }
            (true, ())
        });
        ROUND.fetch_add(1, Relaxed);
        profiles::start_again();
    }
    Ok(name)
}

/// Change to this profile, for an NFC tag: only one that opens without its PIN. Its name, or None if it's in use.
pub fn to_profile(id: &str) -> anyhow::Result<Option<String>> {
    let name = profiles::open_one(id)?;
    if profiles::active() == id {
        return Ok(None);
    }
    if profiles::enter(id, "", false)? {
        with(|s| {
            for p in &mut s.passes {
                p.who = None;
            }
            (true, ())
        });
        ROUND.fetch_add(1, Relaxed);
        profiles::start_again();
    }
    Ok(Some(name))
}

/// Sign in as somebody: with their PIN, or with a code from their own bot if they've forgotten it.
pub async fn enter_as(uri: Uri, h: HeaderMap, Json(v): Json<Value>) -> Response {
    // (the tests' page has no pass)
    let pass = match known(&h, &uri) {
        Some((p, _)) => p,
        None if off() => String::new(),
        None => return refused(),
    };
    let id = v["id"].as_str().unwrap_or("").to_string();
    let coded = v["code"].as_str().is_some();
    if coded && !(profiles::here() && id == profiles::active() && try_code(&mut CODE.lock().unwrap(), v["code"].as_str().unwrap_or("").trim(), Some(&id))) {
        return bad("that isn't the code, or it has run out: ask for a new one");
    }
    let pin = v["pin"].as_str().unwrap_or("").to_string();
    // (a PIN takes a moment to check, on purpose)
    let r = tokio::task::spawn_blocking(move || profiles::enter(&id, &pin, coded).map(|again| (id, again))).await.map_err(anyhow::Error::from).and_then(|r| r);
    answer(r.map(|(id, again)| {
        if coded {
            crate::app::hub().send_code(json!({"t": "code_done"}), true);
        }
        let h = pass_hash(&pass);
        *FORGOT.lock().unwrap() = coded.then(|| (h.clone(), id.clone(), Instant::now()));
        with(|s| {
            for p in &mut s.passes {
                if p.h == h {
                    p.who = Some(id.clone());
                } else if again {
                    p.who = None; // the other person's windows
                }
            }
            (true, ())
        });
        if again {
            ROUND.fetch_add(1, Relaxed);
            profiles::start_again();
        }
        json!({"ok": true, "again": again, "boot": crate::app::boot_id()})
    }))
}

/// Somebody new, from the sign-in screen: always with the usual settings, never a copy of anyone's.
pub async fn add(uri: Uri, h: HeaderMap, Json(v): Json<Value>) -> Response {
    if known(&h, &uri).is_none() {
        return refused();
    }
    answer(profiles::add(&v["name"], &v["pin"], false).map(|id| json!({"id": id})))
}

/// A forgotten PIN: put that profile in use, still signed out, so its own bot can show a code.
pub async fn use_bot(uri: Uri, h: HeaderMap, Json(v): Json<Value>) -> Response {
    if known(&h, &uri).is_none() {
        return refused();
    }
    answer(profiles::wake(v["id"].as_str().unwrap_or("")).map(|again| {
        if again {
            profiles::start_again();
        }
        json!({"ok": true, "again": again, "boot": crate::app::boot_id()})
    }))
}

/// Open DeskBudai's own window, signed in.
pub async fn open() -> Response {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap();
    if last.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) {
        *last = Some(Instant::now());
        crate::app::open_window(crate::app::hub().app_port);
    }
    Json(json!({"ok": true})).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tickets_and_codes() {
        assert_eq!(ticket("a", 5), ticket("a", 5));
        assert!(ticket("a", 5) != ticket("a", 6) && ticket("a", 5) != ticket("b", 5));
        assert!(hash(&["ab", "c"]) != hash(&["a", "bc"]));
        let fresh = || Some(Code { code: "012345".into(), who: None, at: Instant::now(), tries: 0 });
        let mut c = fresh();
        assert!(!try_code(&mut c, "", None) && !try_code(&mut c, "012345", Some("main")) && !try_code(&mut c, "111111", None) && try_code(&mut c, "012345", None));
        assert!(!try_code(&mut c, "012345", None), "once only");
        let mut c = fresh();
        assert!((0..5).all(|_| !try_code(&mut c, "999999", None)) && !try_code(&mut c, "012345", None), "five tries");
    }
}
