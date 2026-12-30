//! What the app has done lately: settings saved, jobs finished, versions installed. It's the History list in the app's top
//! bar, kept in `deskbot_history.json` beside the settings so it's still there after an update. It only says which part of
//! the settings was changed, never what to.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{app::hub, usage::now};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Item {
    at: i64,
    text: String,
    ok: bool,
}
const MOST: usize = 100;
/// The same thing again within this long (s) is one line, not another.
const AGAIN: i64 = 600;
static ITEMS: Mutex<Option<crate::files::Kept<Vec<Item>>>> = Mutex::new(None);

fn path() -> std::path::PathBuf {
    hub().config_path().with_file_name("deskbot_history.json")
}

/// Newest first.
fn add(items: &mut Vec<Item>, new: Item) {
    if items.first().is_some_and(|l| l.text == new.text && l.ok == new.ok && new.at - l.at < AGAIN) {
        items.remove(0);
    }
    items.insert(0, new);
    items.truncate(MOST);
}

fn with<R>(f: impl FnOnce(&mut Vec<Item>) -> R) -> R {
    let mut g = ITEMS.lock().unwrap();
    // one that's there but can't be read is never written over
    let join = |l: &mut Vec<Item>, new: Vec<Item>| {
        for i in new.into_iter().rev() {
            add(l, i);
        }
    };
    crate::files::kept(&mut g, &path(), join, f)
}

pub(crate) fn note(text: impl Into<String>, ok: bool) {
    let new = Item { at: now(), text: text.into(), ok };
    with(|i| add(i, new));
    hub().event(json!({"k": "history"}));
}
pub(crate) fn list() -> Value {
    with(|i| json!(i))
}
pub(crate) fn clear() {
    with(Vec::clear);
    hub().event(json!({"k": "history"}));
}

/// These settings were saved.
pub(crate) fn saved(change: &Value) {
    let mut parts: Vec<&str> = vec![];
    for k in change.as_object().into_iter().flatten().map(|(k, _)| k.as_str()) {
        let p = part(k);
        if !parts.contains(&p) {
            parts.push(p);
        }
    }
    if !parts.is_empty() {
        note(format!("Settings saved: {}", parts.join(", ")), true);
    }
}
fn part(key: &str) -> &'static str {
    match key {
        "ai" => "AI",
        "app" => "App",
        "ask" => "Ask All AIs",
        "backup" => "Backup and Restore",
        "breaks" => "Break Reminders",
        "calls" => "Calls",
        "day" => "Daily Planner",
        "desktop" => "Windows Companion",
        "discord" => "Discord",
        "focus" => "Focus Timer",
        "github" => "GitHub",
        "home_assistant" => "Home Assistant",
        "idle" => "Idle Animations",
        "keyboard" => "Keyboard Mode",
        "layout" | "pages" | "bot_pages" => "Pages and Buttons",
        "media" => "Now Playing",
        "name" => "Name",
        "obs" => "OBS",
        "party" => "Celebrations and Updates",
        "permit" => "Allow or Deny",
        "presence" => "Screen and Sleep",
        "quiet" => "Quiet Hours",
        "render" => "Renders",
        "spotify" => "Spotify",
        "studio" => "Studio Mode",
        "taps" => "Motion and Touch",
        "truenas" => "TrueNAS",
        "usage" => "Usage",
        "voice" => "Sound",
        _ => "Other",
    }
}

/// What a finished job is called, for the top bar and the list.
pub(crate) fn job(what: &str, ok: bool) -> String {
    let tool = |w: &str| if w == "speech" { "Speech" } else { crate::install::tool_steps(w).map_or("The tool", |t| t.0) }.to_string();
    match (what, ok) {
        ("bridge" | "update", true) => "New version of the app ready".into(),
        ("bridge" | "update", false) => "Updating the app didn't work".into(),
        ("flash" | "fw" | "ota", true) => "Bot updated".into(),
        ("flash" | "fw" | "ota", false) => "Updating the bot didn't work".into(),
        ("speech_firewall", true) => "Speech kept to this PC".into(),
        ("speech_firewall", false) => "Speech wasn't blocked from the network".into(),
        (w, ok) => {
            let t = tool(w.trim_start_matches("install_"));
            if ok { format!("Installed: {t}") } else { format!("Couldn't install: {t}") }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_line_for_the_same_again() {
        let item = |at, text: &str| Item { at, text: text.into(), ok: true };
        let mut l = vec![];
        for (at, t) in [(0, "a"), (60, "a"), (120, "b"), (130, "a"), (130 + AGAIN, "a")] {
            add(&mut l, item(at, t));
        }
        assert_eq!(l.iter().map(|i| (i.at, i.text.as_str())).collect::<Vec<_>>(), [(130 + AGAIN, "a"), (130, "a"), (120, "b"), (60, "a")]);
        for i in 0..300 {
            add(&mut l, item(5000 + i, &i.to_string()));
        }
        assert_eq!((l.len(), l[0].text.as_str()), (MOST, "299"));
        assert_eq!((job("ota", true).as_str(), job("install_node", false).as_str()), ("Bot updated", "Couldn't install: Node.js"));
    }
}
