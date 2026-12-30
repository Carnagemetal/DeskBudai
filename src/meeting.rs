//! Meeting mode: while an app on the PC is using the microphone (or when you say so), the bot shows that you're in a
//! meeting and keeps quiet. Messages wait and are shown together afterwards. A focus session's work part can keep
//! quiet in the same way (FocusCfg::quiet).

use std::sync::Mutex;

use serde_json::{Value, json};
use tracing::info;

use crate::app::hub;

/// How many messages wait at most (Claude's go first, then the oldest).
const MOST: usize = 20;

struct State {
    /// switched by hand; it counts until the call it was switched during is over
    hand: Option<bool>,
    in_call: bool,
    /// when it came on, unix time
    since: Option<i64>,
    held: Vec<Held>,
}
/// A message that's waiting.
struct Held {
    bots: Vec<String>,
    text: String,
    /// sent by Claude (mcp.rs): these make way first, so they can't push out a reminder
    claude: bool,
}
static STATE: Mutex<State> = Mutex::new(State { hand: None, in_call: false, since: None, held: Vec::new() });

pub fn on() -> bool {
    let auto = hub().cfg().meeting.auto;
    let s = STATE.lock().unwrap();
    s.hand.unwrap_or(auto && s.in_call)
}

/// No sounds, voice, celebrations or knocks.
pub fn hushed() -> bool {
    on() || crate::focus::quiet()
}

/// `hushed`, as it applies to alarms and events about to start.
pub fn hushed_for_alarms() -> bool {
    on() && !crate::intercom::alarms_too() || crate::focus::quiet() && !hub().cfg().focus.alarms
}

pub(crate) fn holding() -> bool {
    (on() && hub().cfg().meeting.hold) || crate::focus::quiet()
}

/// Keep this message for later, if that's what is wanted just now. True when it has been taken.
pub fn hold(bots: &[String], text: &str) -> bool {
    if !holding() {
        return false;
    }
    keep(bots, text);
    true
}

/// The same for something Claude sent.
pub fn hold_claude(bots: &[String], text: &str) -> bool {
    if !holding() {
        return false;
    }
    add(&mut STATE.lock().unwrap().held, Held { bots: bots.to_vec(), text: text.into(), claude: true });
    tell_boards();
    true
}

/// Keep it whatever (only for the meeting itself: see `focus.rs`).
pub fn keep(bots: &[String], text: &str) {
    add(&mut STATE.lock().unwrap().held, Held { bots: bots.to_vec(), text: text.into(), claude: false });
    tell_boards();
}

fn add(held: &mut Vec<Held>, new: Held) {
    held.push(new);
    while held.len() > MOST {
        let at = held.iter().position(|h| h.claude).unwrap_or(0);
        held.remove(at);
    }
}

/// What the bot and the Companion are told.
pub fn message() -> Value {
    let on = on();
    let s = STATE.lock().unwrap();
    let secs = s.since.map_or(0, |t| (crate::usage::now() - t).max(0));
    json!({"t": "meeting", "on": on, "secs": secs, "held": s.held.len(), "deaf": on && hub().cfg().meeting.pause_wake})
}

fn tell_boards() {
    hub().send_device_json(message());
}

pub fn state() -> Value {
    let c = hub().cfg().meeting.clone();
    let on = on();
    let held = STATE.lock().unwrap().held.len();
    json!({"on": on, "held": held, "auto": c.auto, "hold": c.hold, "pause_wake": c.pause_wake})
}

/// After anything that may have changed it: note when it came on, tell everyone, and hand over what was waiting.
pub fn settle() {
    let on = on();
    let was = {
        let mut s = STATE.lock().unwrap();
        let was = s.since.is_some();
        if on && !was {
            s.since = Some(crate::usage::now());
        } else if !on {
            s.since = None;
        }
        was
    };
    if on != was {
        info!("meeting mode {}", if on { "on" } else { "off" });
    }
    tell_boards();
    hub().event(json!({"k": "state"}));
    if holding() {
        return;
    }
    let held = std::mem::take(&mut STATE.lock().unwrap().held);
    if held.is_empty() {
        return;
    }
    // one message for each set of bots
    let mut groups: Vec<(Vec<String>, String)> = vec![];
    for Held { bots, text, .. } in held {
        match groups.iter_mut().find(|g| g.0 == bots) {
            Some(g) => {
                g.1.push('\n');
                g.1.push_str(&text);
            }
            None => groups.push((bots, format!("While you were busy:\n{text}"))),
        }
    }
    for (bots, text) in groups {
        crate::extras::tell_on(&bots, &text, "happy", false);
    }
    tell_boards();
}

/// Switch it on or off by hand. Returns what to say.
pub fn set(want: Option<bool>) -> &'static str {
    let now = want.unwrap_or_else(|| !on());
    {
        let mut s = STATE.lock().unwrap();
        // (switched off with no call on, there's nothing to stay off for: the next call switches it on again)
        s.hand = (now || s.in_call).then_some(now);
    }
    settle();
    if now { "Meeting mode on" } else { "Meeting mode off" }
}

/// Whether an app is using the microphone, every few seconds.
pub fn call(in_call: bool) {
    // music and video work uses the microphone too
    let in_call = in_call && !crate::studio::on();
    {
        let mut s = STATE.lock().unwrap();
        if s.in_call == in_call {
            return;
        }
        // a hand switch made during a call, or before one, has had its turn when the call ends
        if !in_call {
            s.hand = None;
        }
        s.in_call = in_call;
    }
    settle();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claude_makes_way() {
        let mut held = vec![];
        add(&mut held, Held { bots: vec![], text: "Reminder: the oven".into(), claude: false });
        for n in 0..MOST * 2 {
            add(&mut held, Held { bots: vec![], text: n.to_string(), claude: true });
        }
        assert_eq!((held.len(), held[0].text.as_str()), (MOST, "Reminder: the oven"));
    }
}
