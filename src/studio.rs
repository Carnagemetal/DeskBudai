//! Studio mode: DeskBudai keeps out of the way of music and video work. The wake word is paused (and its speech
//! program closed), the companion stops playing about, and nothing is asked of the AI on its own account. Holding
//! the face to talk, the buttons and everything else still work.
//!
//! It comes on by itself while one of the chosen programs is open. Switching it by hand counts until one of those
//! is opened or closed.

use std::sync::Mutex;
use std::time::Duration;

use serde_json::json;
use tracing::{info, warn};

use crate::{app::hub, apps, wakesrv};

struct State {
    /// switched by hand
    hand: Option<bool>,
    /// the program that's open, by the name in the list
    open: Option<String>,
}
static STATE: Mutex<State> = Mutex::new(State { hand: None, open: None });

pub fn on() -> bool {
    let s = STATE.lock().unwrap();
    s.hand.unwrap_or(s.open.is_some())
}

pub fn state() -> serde_json::Value {
    let c = hub().cfg();
    json!({"on": on(), "open": STATE.lock().unwrap().open, "auto": c.studio.auto, "apps": c.studio.apps, "bar": c.studio.bar})
}

/// Switch it on or off (None: the other way). Returns what to say about it.
pub fn set(want: Option<bool>) -> &'static str {
    let was = on();
    let now = want.unwrap_or(!was);
    STATE.lock().unwrap().hand = Some(now);
    if now != was {
        changed(now);
    }
    if now { "Studio mode on" } else { "Studio mode off" }
}

fn wake_cmd() -> Option<Vec<String>> {
    let v = &hub().cfg().voice;
    let cmd = if v.wake_stt.is_empty() { &v.stt } else { &v.wake_stt };
    (v.wake_word && !cmd.is_empty() && wakesrv::server_for(cmd).is_some()).then(|| cmd.clone())
}

fn changed(on: bool) {
    info!("studio mode {}", if on { "on: the wake word is paused" } else { "off" });
    hub().send_device_json(json!({"t": "studio", "on": on}));
    hub().event(json!({"k": "state"}));
    tokio::spawn(async move {
        let Some(cmd) = wake_cmd() else { return };
        if on {
            // when questions use the same program, it stays for them
            if hub().cfg().voice.wake_stt.is_empty() || hub().cfg().voice.wake_stt == hub().cfg().voice.stt {
                return;
            }
            let _ = tokio::task::spawn_blocking(|| wakesrv::close(Some(wakesrv::WAKE_PORT))).await;
        } else if let Err(e) = wakesrv::ensure(wakesrv::WAKE, &cmd).await {
            warn!("wake word: {e:#}");
        }
    });
}

/// The entry in `apps` that one of the open windows ("program|title") belongs to. The start of the program's name is
/// enough, so "cubase" covers Cubase 13, 14 and so on.
fn matching(windows: &[String], apps: &[String]) -> Option<String> {
    let plain = |s: &str| s.trim().to_lowercase().trim_end_matches(".exe").to_string();
    let open: Vec<String> = windows.iter().filter_map(|w| w.split('|').next()).map(plain).collect();
    apps.iter().find(|a| !plain(a).is_empty() && open.iter().any(|o| o.starts_with(&plain(a)))).cloned()
}

pub async fn watch() {
    loop {
        let c = hub().cfg();
        let found = if c.studio.auto {
            let list = c.studio.apps.clone();
            tokio::task::spawn_blocking(move || matching(&apps::windows_open(), &list)).await.unwrap_or_default()
        } else {
            None
        };
        let was = on();
        {
            let mut s = STATE.lock().unwrap();
            if s.open.is_some() != found.is_some() {
                s.hand = None;
            }
            s.open = found;
        }
        if on() != was {
            changed(on());
        }
        // the questions' speech model isn't kept in memory between chats
        wakesrv::rest(&c.voice, Duration::from_secs(if on() { 60 } else { 300 })).await;
        crate::parakeet::rest(Duration::from_secs(if on() { 60 } else { 300 })).await;
        tokio::time::sleep(Duration::from_secs(4)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn programs_are_matched() {
        let apps: Vec<String> = crate::StudioCfg::default().apps;
        let w = |s: &str| matching(&[s.to_string(), "explorer|Music".into()], &apps);
        assert_eq!(w("Cubase14|Cubase Pro Project - Song").as_deref(), Some("cubase"));
        assert_eq!(w("Adobe Premiere Pro|Film").as_deref(), Some("adobe premiere"));
        assert_eq!(w("Resolve|DaVinci Resolve").as_deref(), Some("resolve"));
        assert_eq!(w("chrome|How to use Cubase"), None);
        assert_eq!(matching(&["Reaper|x".into()], &["reaper.exe".into()]).as_deref(), Some("reaper.exe"));
        assert_eq!(matching(&["x|y".into()], &[" ".into()]), None);
    }
}
