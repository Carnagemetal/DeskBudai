//! Break reminders: a nudge after a long stretch at the keyboard. Time away from it counts as the break.

use std::time::{Duration, SystemTime};

use serde_json::json;
use tracing::info;

use crate::app::hub;

const TICK: u64 = 10;
/// How long until it says so again, if you carry on.
const AGAIN: u64 = 10 * 60;

/// Seconds at the PC since the last break, and how many of them there were at the last nudge.
#[derive(Default, Debug, PartialEq)]
struct Sat {
    secs: u64,
    told: Option<u64>,
}

impl Sat {
    /// `passed` seconds have gone by, with no keyboard or mouse for `idle` seconds. True when a break is due.
    fn step(&mut self, passed: u64, idle: u64, every: u64, away: u64) -> bool {
        // (the PC asleep counts as a break too)
        if idle >= away || passed >= away {
            *self = Self::default();
            return false;
        }
        self.secs += passed;
        self.secs >= self.told.map_or(every, |t| t + AGAIN)
    }
}

pub async fn watch() {
    let mut sat = Sat::default();
    let mut last = SystemTime::now();
    loop {
        tokio::time::sleep(Duration::from_secs(TICK)).await;
        let passed = last.elapsed().map_or(TICK, |d| d.as_secs());
        last = SystemTime::now();
        let c = hub().cfg().breaks.clone();
        let idle = crate::watch::pc_idle_secs();
        // a focus session has breaks of its own
        let (true, false, Some(idle)) = (c.on, crate::focus::running(), idle) else {
            sat = Sat::default();
            continue;
        };
        if !sat.step(passed, idle, c.every as u64 * 60, c.away as u64 * 60) {
            continue;
        }
        // not while recording or on a call: it waits until that's over
        if crate::studio::on() || crate::meeting::hushed() || !tokio::task::spawn_blocking(crate::calls::in_use).await.unwrap_or_default().is_empty() {
            continue;
        }
        sat.told = Some(sat.secs);
        info!("breaks: time for one");
        hub().send_device_json(json!({"t": "note", "text": format!("Time for a break. You've been at it for {} minutes.", sat.secs / 60)}));
        crate::news::now(&[], crate::news::News::new("break", "TIME FOR A BREAK", format!("You've been at it for {} minutes", sat.secs / 60)));
        hub().send_device_json(json!({"t": "beep", "kind": "done"}));
        if let Some(m) = crate::aicontrol::mood("yawn") {
            hub().send_device_json(json!({"t": "mood", "mood": m, "ms": 4000}));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn when_it_says_so() {
        let mut s = Sat::default();
        let mut due = vec![];
        for t in 1..=420u64 {
            if s.step(10, 0, 3000, 300) {
                due.push(t * 10);
                s.told = Some(s.secs);
            }
        }
        assert_eq!(due, [3000, 3600, 4200]);
        // four minutes of reading isn't a break, five is, and so is the PC asleep
        assert!(!s.step(10, 240, 3000, 300) && s.secs > 0);
        assert!(!s.step(10, 300, 3000, 300) && s == Sat::default());
        s.secs = 2995;
        assert!(!s.step(7200, 0, 3000, 300) && s.secs == 0);
    }
}
