//! Focus sessions: work, a short break, work again, and a longer break after a few rounds. The bot and the Companion
//! show a ring that runs down; this starts the next part when one ends.

use std::sync::Mutex;
use std::time::Duration;

use serde_json::{Value, json};
use tracing::info;

use crate::app::hub;

#[derive(Clone, Copy)]
struct Now {
    part: &'static str,
    round: u32,
    /// when it ends, unix time (not while paused)
    ends: i64,
    total: i64,
    /// seconds left, while paused
    paused: Option<i64>,
    /// minutes of work asked for by name ("focus for 45 minutes"), for this session
    work: Option<u32>,
}

/// (which run this is, the part in progress)
static NOW: Mutex<(u64, Option<Now>)> = Mutex::new((0, None));

fn left(n: &Now) -> i64 {
    n.paused.unwrap_or(n.ends - crate::usage::now()).max(0)
}

pub fn state() -> Value {
    let c = hub().cfg().focus.clone();
    let n = NOW.lock().unwrap().1;
    json!({"on": n.is_some(), "part": n.map(|x| x.part), "round": n.map(|x| x.round), "ends": n.map(|x| x.ends), "left": n.map(|x| left(&x)), "paused": n.is_some_and(|x| x.paused.is_some()), "quiet": c.quiet, "alarms": c.alarms, "work": c.work, "rest": c.rest, "long": c.long, "rounds": c.rounds})
}

/// What the bot and the Companion are told.
pub fn message() -> Value {
    let rounds = hub().cfg().focus.rounds;
    match NOW.lock().unwrap().1 {
        Some(n) => json!({"t": "focus", "on": true, "left": left(&n), "total": n.total, "paused": n.paused.is_some(), "part": n.part, "round": n.round, "rounds": rounds}),
        None => json!({"t": "focus", "on": false}),
    }
}

pub fn running() -> bool {
    NOW.lock().unwrap().1.is_some()
}

/// Working, not paused, and it's to be quiet.
pub fn quiet() -> bool {
    hub().cfg().focus.quiet && NOW.lock().unwrap().1.is_some_and(|n| n.part == "Focus" && n.paused.is_none())
}

fn changed() {
    hub().send_device_json(message());
    // (what was held comes out once it isn't quiet)
    crate::meeting::settle();
}

/// What comes after a part: its name, round and minutes, or None when all is done.

fn after(part: &str, round: u32, c: &crate::FocusCfg) -> Option<(&'static str, u32, u32)> {
    match part {
        "Focus" if round >= c.rounds => Some(("Long break", round, c.long)),
        "Focus" => Some(("Break", round, c.rest)),
        "Break" => Some(("Focus", round + 1, c.work)),
        _ => None,
    }
}

fn begin(run: u64, part: &'static str, round: u32, mins: u32, work: Option<u32>) {
    let secs = mins.max(1) as i64 * 60;
    NOW.lock().unwrap().1 = Some(Now { part, round, ends: crate::usage::now() + secs, total: secs, paused: None, work });
    changed();
    wait(run, secs);
}

fn wait(run: u64, secs: i64) {
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(secs.max(0) as u64)).await;
        if NOW.lock().unwrap().0 == run {
            next(run).await; // (not stopped, paused or skipped in the meantime)
        }
    });
}

/// The part is over (or skipped): on to the next, and say so.
async fn next(run: u64) {
    let n = {
        let g = NOW.lock().unwrap();
        // (stopped or started again since this was asked for: that one isn't this one's to move on)
        let Some(n) = g.1.filter(|_| g.0 == run) else { return };
        n
    };
    let mut c = hub().cfg().focus.clone();
    c.work = n.work.unwrap_or(c.work);
    match after(n.part, n.round, &c) {
        Some((part, r, m)) => {
            begin(run, part, r, m, n.work);
            if part != "Focus" && !crate::meeting::on() {
                let what = if part == "Break" { "Nice work".to_string() } else { format!("{r} round{} done", if r == 1 { "" } else { "s" }) };
                crate::news::now(&[], crate::news::News::new("focusdone", "FOCUS TIME OVER", format!("{what}\nTake {m} minutes")));
            }
            match part {
                "Focus" => tell(&format!("Back to it: round {r}"), "wink"),
                "Break" => tell(&format!("Nice work. {m} minute break"), "happy"),
                _ => {
                    let quietly = crate::party::first("focus").await;
                    let text = format!("{r} round{} done! Take {m} minutes", if r == 1 { "" } else { "s" });
                    if quietly { crate::extras::tell_quietly(&text, "love", false) } else { tell(&text, "love") }
                }
            }
        }
        None => {
            NOW.lock().unwrap().1 = None;
            changed();
            tell("Break over. Ready when you are", "happy");
        }
    }
}

/// The session's own news: it isn't held back by its own quiet, only by a meeting.
fn tell(text: &str, mood: &str) {
    if crate::meeting::on() {
        crate::meeting::keep(&[], text);
    } else {
        crate::extras::tell_now(text, mood);
    }
}

fn take() -> (u64, Option<Now>) {
    let mut n = NOW.lock().unwrap();
    n.0 += 1;
    (n.0, n.1.take())
}

/// Start or stop (None: the other way). Returns what to say.
pub fn set(want: Option<bool>) -> String {
    let (run, was) = take();
    if want.unwrap_or(was.is_none()) {
        start_on(run, None)
    } else {
        changed();
        "Focus session stopped".into()
    }
}

/// Start a session with this many minutes of work.
pub fn set_for(mins: u32) -> String {
    let (run, _) = take();
    start_on(run, Some(mins.clamp(1, 180)))
}

fn start_on(run: u64, work: Option<u32>) -> String {
    let c = hub().cfg().focus.clone();
    let mins = work.unwrap_or(c.work);
    info!("focus: started, {mins} + {} minutes", c.rest);
    begin(run, "Focus", 1, mins, work);
    if !crate::meeting::on() {
        crate::news::now(&[], crate::news::News::new("focus", "FOCUS TIME", format!("{mins} minutes, starting now")));
    }
    format!("Focus for {mins} minutes")
}

pub fn pause(want: Option<bool>) -> String {
    let (run, resumed, said) = {
        let mut g = NOW.lock().unwrap();
        g.0 += 1;
        let run = g.0;
        let Some(n) = g.1.as_mut() else { return "There's no focus session".into() };
        if want.unwrap_or(n.paused.is_none()) {
            n.paused = Some(left(n));
            (run, None, "Focus paused")
        } else {
            let secs = left(n);
            n.paused = None;
            n.ends = crate::usage::now() + secs;
            (run, Some(secs), "Focus resumed")
        }
    };
    changed();
    if let Some(secs) = resumed {
        wait(run, secs);
    }
    said.into()
}

/// Go straight to the next part.
pub fn skip() -> String {
    let run = {
        let mut g = NOW.lock().unwrap();
        if g.1.is_none() {
            return "There's no focus session".into();
        }
        g.0 += 1;
        g.0
    };
    tokio::spawn(next(run));
    "Skipped".into()
}

/// How long is left, in words.
pub fn how_long() -> String {
    let Some(n) = NOW.lock().unwrap().1 else { return "There's no focus session".into() };
    let mins = (left(&n) + 59) / 60;
    format!("{mins} minute{} of {} left", if mins == 1 { "" } else { "s" }, n.part.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_of_a_session() {
        let c = crate::FocusCfg { work: 25, rest: 5, long: 15, rounds: 2, quiet: true, alarms: true };
        assert_eq!(after("Focus", 1, &c), Some(("Break", 1, 5)));
        assert_eq!(after("Break", 1, &c), Some(("Focus", 2, 25)));
        assert_eq!(after("Focus", 2, &c), Some(("Long break", 2, 15)));
        assert_eq!(after("Long break", 2, &c), None);
    }
}
