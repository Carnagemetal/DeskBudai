//! Tap gestures: two or three taps on the bot's body do something of your choosing, and so does holding its screen on any
//! page but the face (where a hold always means talk). The bot tells taps from other knocks
//! (taps.rs in its firmware) and says how many there were; what that means is only ever decided here.
//!
//! A new thing for a tap to do is a line in `KINDS`, an arm in `meaning` and a line in `TAP_DOES` (web/programs.js).
//! Switching on an NFC reader, once the bot has one, is `Does::Tell` with a message the bot knows. It's in the app's lists
//! already, greyed out ("nfc"), and can't be saved until it's in `KINDS`.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::config::{Action, Config, TapsCfg};

/// What a tap can do, besides pressing one of your buttons ("button:" and its id).
const KINDS: [&str; 5] = ["none", "next_page", "prev_page", "face", "profile"];
/// Only for holding: the bot listens by itself.
const TALK: &str = "talk";
const BUTTON: &str = "button:";

/// What to do about some taps.
pub enum Does {
    Nothing,
    /// tell the bot this
    Tell(Value),
    Press(Action),
    /// change to the next profile
    Profile,
    /// it can't be done, and why
    Not(&'static str),
}

/// Can this be chosen for a tap, or for holding the screen?
pub fn known(what: &str, hold: bool) -> bool {
    hold && what == TALK || KINDS.contains(&what) || what.strip_prefix(BUTTON).is_some_and(|id| !id.is_empty() && id.len() <= 80)
}

/// The app's live test: every bot says how hard each knock was and what it made of it, and taps do nothing. It ends by
/// itself, so that nobody leaves it on.
static TEST: Mutex<Option<Instant>> = Mutex::new(None);
const TEST_FOR: Duration = Duration::from_secs(120);

pub fn testing() -> bool {
    TEST.lock().unwrap().is_some_and(|t| t.elapsed() < TEST_FOR)
}
/// Start or stop it.
pub fn test(on: bool) {
    let began = on.then(Instant::now);
    *TEST.lock().unwrap() = began;
    tell();
    if on {
        tokio::spawn(async move {
            tokio::time::sleep(TEST_FOR).await;
            // (unless it was stopped, or started again since)
            let mut t = TEST.lock().unwrap();
            if *t == began {
                *t = None;
                drop(t);
                tell();
            }
        });
    }
}
fn tell() {
    let hub = crate::app::hub();
    hub.send_boards(&message(&hub.cfg().taps));
    hub.event(json!({"k": "taptest", "on": testing()}));
}
/// At the start of the test a bot says how it's listening. For the log, in case taps are missed.
pub fn listening(msg: &Value) -> Option<&'static str> {
    match msg["how"].as_str()? {
        "kept" => Some("listening for taps with every reading the motion sensor takes"),
        "looks" => Some("listening for taps between frames, as the motion sensor won't keep its readings"),
        _ => None,
    }
}
/// How a knock went, from a bot, for the app's page. Nothing unless the test is on.
pub fn jolt(from: &str, msg: &Value) -> Option<Value> {
    const ENDS: [&str; 7] = ["double", "triple", "touch", "soft", "one", "rough", "many"];
    let end = msg["end"].as_str().and_then(|e| ENDS.into_iter().find(|k| *k == e));
    testing().then(|| json!({"k": "jolt", "bot": from, "mg": msg["mg"].as_u64().unwrap_or(0).min(8000), "end": end}))
}

/// What the bot needs to know: how many taps mean something (0: none do) and how firm, and whether a hold is for it to
/// listen, to tell us about, or nothing.
pub fn message(t: &TapsCfg) -> Value {
    let mut m = usual(t);
    if testing() {
        // (three can be tried before they're given something to do)
        (m["max"], m["test"]) = (json!(3), json!(true));
    }
    m
}
fn usual(t: &TapsCfg) -> Value {
    let max = match (t.on, t.double.as_str(), t.triple.as_str()) {
        (false, ..) | (_, "none", "none") => 0,
        (_, _, "none") => 2,
        _ => 3,
    };
    let hold = match t.hold.as_str() {
        TALK => "talk",
        "none" => "none",
        _ => "tell",
    };
    json!({"t": "taps", "max": max, "firm": t.firm, "hold": hold})
}

/// `woke`: they switched its screen on, so they don't turn a page that nobody could see as well.
pub fn meaning(cfg: &Config, n: u64, woke: bool) -> Does {
    let t = &cfg.taps;
    let what = match n {
        _ if !t.on => return Does::Nothing,
        2 => t.double.as_str(),
        3 => t.triple.as_str(),
        _ => return Does::Nothing,
    };
    if woke && matches!(what, "next_page" | "prev_page" | "face") { Does::Nothing } else { does(cfg, what) }
}
/// The screen was held on a page other than the face.
pub fn held(cfg: &Config) -> Does {
    does(cfg, &cfg.taps.hold)
}
fn does(cfg: &Config, what: &str) -> Does {
    match what {
        "next_page" => Does::Tell(json!({"t": "turn", "by": 1})),
        "prev_page" => Does::Tell(json!({"t": "turn", "by": -1})),
        "face" => Does::Tell(json!({"t": "show", "page": "face"})),
        "profile" => Does::Profile,
        _ => match what.strip_prefix(BUTTON) {
            None => Does::Nothing,
            Some(id) => match crate::link::find_button(cfg.every_page(), id) {
                None => Does::Not("That button has gone. Choose another in the app, under Motion and Touch."),
                Some(b) if matches!(b.action.kind, Action::Folder { .. }) => Does::Not("That can't open a folder. Choose another button in the app, under Motion and Touch."),
                // (a knock mustn't be able to say yes)
                Some(b) if b.action.needs_confirm() => Does::Not("That button asks first, so it has to be pressed on its own page."),
                Some(b) => Does::Press(b.action.kind.clone()),
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cfg(taps: Value) -> Config {
        let mut raw = crate::app::starter_config();
        raw["token"] = json!("a-token-for-the-test");
        raw["taps"] = taps;
        raw["pages"] = json!([{"title": "One", "buttons": [
            {"id": "lock", "label": "Lock", "action": {"type": "lock"}},
            {"id": "off", "label": "Off", "action": {"type": "shutdown"}},
            {"id": "careful", "label": "Careful", "action": {"type": "lock", "confirm": true}},
            {"id": "more", "label": "More", "action": {"type": "folder", "buttons": [{"id": "in", "label": "In", "action": {"type": "mic_mute"}}]}}]}]);
        serde_json::from_value(raw).unwrap()
    }
    #[test]
    fn what_the_bot_listens_for() {
        let max = |t: Value| usual(&cfg(t).taps)["max"].clone();
        assert_eq!(max(json!({})), 2, "two taps turn the page, unless changed");
        assert_eq!(max(json!({"triple": "face"})), 3);
        assert_eq!(max(json!({"double": "none"})), 0);
        assert_eq!(max(json!({"double": "none", "triple": "face"})), 3);
        assert_eq!(max(json!({"on": false, "triple": "face"})), 0);
    }
    #[test]
    fn what_they_do() {
        let turn = |d: Does| matches!(d, Does::Tell(m) if m["t"] == "turn" && m["by"] == 1);
        assert!(turn(meaning(&cfg(json!({})), 2, false)));
        for d in [meaning(&cfg(json!({})), 2, true), meaning(&cfg(json!({})), 3, false), meaning(&cfg(json!({})), 4, false), meaning(&cfg(json!({"on": false})), 2, false)] {
            assert!(matches!(d, Does::Nothing));
        }
        let press = |id: &str| meaning(&cfg(json!({"triple": format!("button:{id}")})), 3, true);
        assert!(matches!(press("lock"), Does::Press(Action::Lock)) && matches!(press("in"), Does::Press(Action::MicMute)));
        for id in ["off", "careful", "more", "gone"] {
            assert!(matches!(press(id), Does::Not(_)), "{id}");
        }
    }
    #[test]
    fn how_it_listens() {
        assert!(["kept", "looks"].iter().all(|h| listening(&json!({"t": "jolt", "how": h})).is_some()));
        assert!(listening(&json!({"t": "jolt", "mg": 900})).is_none() && listening(&json!({"how": "<b>"})).is_none());
    }
    #[test]
    fn holding_the_screen() {
        let hold = |t: Value| usual(&cfg(t).taps)["hold"].clone();
        assert_eq!((hold(json!({})), hold(json!({"hold": "none"})), hold(json!({"hold": "face", "on": false}))), (json!("talk"), json!("none"), json!("tell")));
        assert!(matches!(held(&cfg(json!({}))), Does::Nothing), "the bot listens by itself");
        assert!(matches!(held(&cfg(json!({"on": false, "hold": "button:lock"}))), Does::Press(Action::Lock)), "whether or not taps are on");
        assert!(matches!(held(&cfg(json!({"hold": "button:off"}))), Does::Not(_)));
    }
    #[test]
    fn only_known_things_are_saved() {
        assert!(KINDS.iter().all(|k| known(k, false)) && known("button:lock", false) && known("talk", true) && !known("talk", false));
        for bad in ["", "button:", "shutdown", "nfc"] {
            assert!(!known(bad, true), "{bad}");
        }
        assert!(!known(&format!("button:{}", "x".repeat(81)), true));
    }
}
