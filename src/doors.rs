//! Who has knocked: devices that tried to connect to the bot link and weren't let in, and Disconnect Everything, which keeps
//! every bot and other PC out until you let them back. Nothing here lets anything in: only a key does that (link.rs).

use std::net::IpAddr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Instant;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::{info, warn};

use crate::app::hub;
use crate::{bots, companions};

/// One that was turned away.
#[derive(Clone, Debug, PartialEq)]
struct Stranger {
    ip: String,
    last: i64,
    tries: u32,
    why: &'static str,
    /// the bot that had this address earlier: probably that one, with an old key
    was: Option<String>,
    /// it has been seen in the app or on a bot
    seen: bool,
}
/// The most that are remembered. Beyond that the oldest goes.
const MOST: usize = 20;
/// The warning's place on a bot's screen: until it's answered, or this long.
const UP_SECS: u64 = 600;

static LIST: Mutex<Vec<Stranger>> = Mutex::new(Vec::new());
/// The last warning, while it's up on the bots: the address, and since when.
static UP: Mutex<Option<(String, Instant)>> = Mutex::new(None);

/// What is kept, for this PC (whoever is signed in).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Kept {
    /// everything is disconnected
    shut: bool,
    /// addresses you've looked at and want no more warnings about
    quiet: Vec<String>,
    /// what was listening when Stop was pressed
    listening: Vec<String>,
    /// Stop was pressed
    stopped: bool,
}
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
static SHUT: AtomicBool = AtomicBool::new(false);

fn path() -> std::path::PathBuf {
    crate::profiles::root().join("deskbot_doors.json")
}
fn with<T>(f: impl FnOnce(&mut Kept) -> T) -> Result<T> {
    let mut k = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let was = k.clone().unwrap_or_default();
    let mut new = was.clone();
    let r = f(&mut new);
    if new != was {
        crate::files::write(&path(), &serde_json::to_string_pretty(&new)?)?;
    }
    *k = Some(new);
    Ok(r)
}
fn kept() -> Kept {
    KEPT.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}
/// Read what was kept, before anything can connect. If it can't be read, everything stays out until you say otherwise.
pub fn start() {
    let p = path();
    let k = if !p.exists() { Kept::default() } else {
        std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| {
            warn!("deskbot_doors.json couldn't be read: nothing may connect until you press Let Them Back In, under Connectivity");
            Kept { shut: true, ..Kept::default() }
        })
    };
    SHUT.store(k.shut, Relaxed);
    if k.shut {
        info!("everything is disconnected: bots and other PCs stay out until you let them back in");
    }
    *KEPT.lock().unwrap_or_else(|e| e.into_inner()) = Some(k);
}

/// Disconnect Everything was pressed: only this PC itself may connect.
pub fn shut() -> bool {
    SHUT.load(Relaxed)
}
pub fn keeps_out(ip: IpAddr) -> bool {
    shut() && !ip.is_loopback()
}

/// Put this one on the list. True: it's one to warn about.
fn note(l: &mut Vec<Stranger>, ip: &str, why: &'static str, was: Option<String>, now: i64, quiet: bool) -> bool {
    if let Some(i) = l.iter().position(|s| s.ip == ip) {
        let mut s = l.remove(i);
        (s.last, s.why) = (now, why);
        s.tries = s.tries.saturating_add(1);
        l.insert(0, s);
        return false;
    }
    let warn = !quiet && was.is_none();
    l.insert(0, Stranger { ip: ip.into(), last: now, tries: 1, why, was, seen: !warn });
    l.truncate(MOST);
    warn
}
/// A device tried to connect and was turned away.
pub fn turned_away(ip: IpAddr, why: &'static str) {
    if ip.is_loopback() || shut() {
        return;
    }
    let ip = ip.to_canonical().to_string();
    let was = crate::link::bot_was_at(&ip).map(|id| bots::get(&id).map_or(id, |b| b.room));
    let quiet = kept().quiet.contains(&ip);
    let warn = note(&mut LIST.lock().unwrap(), &ip, why, was, crate::usage::now(), quiet);
    if !warn {
        return;
    }
    warn!("an unknown device ({ip}) tried to connect and was blocked: {why}");
    crate::history::note("Blocked an unknown device", false);
    // (a device that comes from many addresses doesn't get a warning for each)
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap();
    if last.is_none_or(|t| t.elapsed().as_secs() >= 60) {
        *last = Some(Instant::now());
        *UP.lock().unwrap() = Some((ip, Instant::now()));
        crate::intercom::tell();
        tokio::spawn(async {
            tokio::time::sleep(std::time::Duration::from_secs(UP_SECS)).await;
            crate::intercom::tell();
        });
    }
    drop(last);
    hub().event(json!({"k": "state"}));
}

/// The warning as a card on a bot, or on the Companion.
pub fn card() -> Option<Value> {
    let up = UP.lock().unwrap();
    up.as_ref().filter(|u| u.1.elapsed().as_secs() < UP_SECS)?;
    Some(json!({"k": "alert", "head": "RISK", "text": "An unknown device tried to connect. It was blocked.", "sub": "Check the app on your PC.",
        "btn": [["disconnect", "Disconnect Everything"], ["riskok", "OK, I'll Check"]]}))
}
/// One of its buttons.
pub fn tapped(b: &str) -> Result<()> {
    UP.lock().unwrap().take();
    if b == "disconnect" { set_shut(true) } else { Ok(()) }
}

fn set_shut(on: bool) -> Result<()> {
    // (shut first and written down after: if it can't be saved, they're still out for now)
    SHUT.store(on, Relaxed);
    if on {
        for id in bots::ids() {
            hub().close_board(&id);
        }
        crate::intercom::drop_guests();
        warn!("everything was disconnected: bots and other PCs stay out until you let them back in");
    } else {
        info!("bots and other PCs may connect again");
    }
    crate::history::note(if on { "Disconnected everything" } else { "Let everything back in" }, true);
    with(|k| k.shut = on)
}

/// Stop listening everywhere, or carry on where it was listening before.
fn listen(on: bool) -> Result<()> {
    let bots_on = |id: &str| hub().board(id).is_some_and(|l| l["settings"]["wake_word"] == true);
    let k = kept();
    if on {
        let was = |id: &String| k.listening.is_empty() || k.listening.contains(id);
        let to: Vec<String> = bots::ids().into_iter().chain(hub().desk_ids()).filter(was).collect();
        // (every one of them, not only up to the first that answers)
        if to.iter().filter(|id| set_listening(id, true)).count() == 0 {
            bail!("nothing that listens is connected");
        }
        with(|k| (k.stopped, k.listening) = (false, vec![]))
    } else {
        let l: Vec<String> = bots::ids().into_iter().filter(|id| bots_on(id)).chain(hub().desk_ids().into_iter().filter(|id| hub().desk_settings_of(id)["wake"] == true)).collect();
        for id in &l {
            set_listening(id, false);
        }
        with(|k| (k.stopped, k.listening) = (true, l))
    }
}
fn set_listening(id: &str, on: bool) -> bool {
    if companions::is(id) { hub().send_desk_to(id, json!({"t": "desk_set", "wake": on})) } else { hub().send_to(id, json!({"t": "set", "wake_word": on})) }
}

/// For the app's page.
pub fn state() -> Value {
    let k = kept();
    let l: Vec<Value> = LIST.lock().unwrap().iter().map(|s| json!({"ip": s.ip, "at": s.last, "tries": s.tries, "why": s.why, "was": s.was, "new": !s.seen, "quiet": k.quiet.contains(&s.ip)})).collect();
    json!({"shut": k.shut, "blocked": l, "outside": crate::link::TURNED_AWAY.load(Relaxed), "stopped": k.stopped})
}
/// A change from the app.
pub fn act(v: &Value) -> Result<Value> {
    let ip = v["ip"].as_str().unwrap_or("");
    let known = || LIST.lock().unwrap().iter().any(|s| s.ip == ip);
    match v["op"].as_str().unwrap_or("") {
        // the pop-up was read
        "seen" => {
            LIST.lock().unwrap().iter_mut().for_each(|s| s.seen = true);
            UP.lock().unwrap().take();
        }
        // it stays out (as it always would) and there are no more warnings about it
        "keep" => {
            if !known() {
                bail!("that one isn't on the list any more");
            }
            with(|k| {
                if !k.quiet.iter().any(|i| i == ip) {
                    k.quiet.push(ip.into());
                    let n = k.quiet.len().saturating_sub(200);
                    k.quiet.drain(..n);
                }
            })?;
        }
        "forget" => {
            LIST.lock().unwrap().retain(|s| s.ip != ip);
            with(|k| k.quiet.retain(|i| i != ip))?;
        }
        "shut" => set_shut(v["on"].as_bool().unwrap_or(true))?,
        "listen" => listen(v["on"] == true)?,
        _ => bail!("unknown change"),
    }
    crate::intercom::tell();
    hub().event(json!({"k": "state"}));
    Ok(state())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_warning_each() {
        let mut l = vec![];
        assert!(note(&mut l, "192.168.1.9", "a", None, 1, false));
        assert!(!note(&mut l, "192.168.1.9", "b", None, 2, false), "the same one again");
        assert_eq!((l.len(), l[0].tries, l[0].last, l[0].why), (1, 2, 2, "b"));
        assert!(!note(&mut l, "192.168.1.10", "a", Some("Kitchen".into()), 3, false), "a bot of yours with an old key");
        assert!(!note(&mut l, "192.168.1.11", "a", None, 4, true), "one you've said to keep blocked");
        assert!(l[0].seen && !l[2].seen);
        for i in 0..40 {
            note(&mut l, &format!("10.0.0.{i}"), "a", None, 5, false);
        }
        assert_eq!((l.len(), l[0].ip.as_str()), (MOST, "10.0.0.39"));
    }
}
