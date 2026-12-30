//! The Calendar tab: your own events and alarms, kept on this PC (deskbot_calendar.json), and the month they share with
//! the linked calendars, reminders, special days and the deadlines in your notes. My Day (day.rs) takes your own events from here too.

use std::sync::Mutex;

use anyhow::{Result, anyhow, bail};
use chrono::{DateTime, Datelike, Days, Duration, Local, Months, NaiveDate, NaiveDateTime, TimeZone, Weekday};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::info;

use crate::app::hub;
use crate::day::Event;

const REPEATS: [&str; 8] = ["none", "daily", "weekdays", "weekly", "fortnightly", "monthly", "yearly", "weekends"];

/// Something of your own.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Own {
    #[serde(default)]
    pub id: u64,
    /// "event" or "alarm"
    pub kind: String,
    pub title: String,
    /// when it (first) starts, by this PC's clock
    pub start: NaiveDateTime,
    /// how long it is; for one that lasts all day, how many days
    #[serde(default)]
    pub mins: u32,
    #[serde(default)]
    pub all_day: bool,
    #[serde(default = "never")]
    pub repeat: String,
    /// say so this many minutes before; an alarm is always at its time
    #[serde(default)]
    pub before: Option<u32>,
    /// an alarm that's switched off
    #[serde(default)]
    pub off: bool,
    /// days it doesn't happen, though it repeats
    #[serde(default)]
    pub skip: Vec<NaiveDate>,
    /// the bots it's for; none: all of them
    #[serde(default)]
    pub bots: Vec<String>,
}
fn never() -> String {
    "none".into()
}

impl Own {
    /// When it starts, on every day from `from` up to but not including `to`.
    fn starts(&self, from: NaiveDate, to: NaiveDate) -> Vec<NaiveDateTime> {
        let first = self.start.date();
        let step = |n: u64| match self.repeat.as_str() {
            "monthly" => first.checked_add_months(Months::new(n as u32)),
            "yearly" => first.checked_add_months(Months::new(n as u32 * 12)),
            _ => None,
        };
        let mut days = vec![];
        match self.repeat.as_str() {
            "none" => days.push(first),
            "monthly" | "yearly" => {
                let long = if self.repeat == "monthly" { 28 } else { 365 };
                let mut n = ((from - first).num_days().max(0) / (long + 3)) as u64;
                while let Some(d) = step(n).filter(|d| *d < to) {
                    // the 31st, in a month without one, is left out; the 29th of February becomes the 28th
                    if d.day() == first.day() || self.repeat == "yearly" {
                        days.push(d);
                    }
                    n += 1;
                }
            }
            _ => {
                let mut d = first.max(from);
                while d < to {
                    let gone = (d - first).num_days();
                    let weekend = matches!(d.weekday(), Weekday::Sat | Weekday::Sun);
                    if match self.repeat.as_str() { "weekly" => gone % 7 == 0, "fortnightly" => gone % 14 == 0, "weekdays" => !weekend, "weekends" => weekend, _ => true } {
                        days.push(d);
                    }
                    d = d + Days::new(1);
                }
            }
        }
        days.into_iter().filter(|d| (from..to).contains(d) && !self.skip.contains(d)).map(|d| d.and_time(self.start.time())).collect()
    }
    fn events(&self, from: NaiveDate, to: NaiveDate) -> Vec<Event> {
        let long = if self.all_day { Duration::days(self.mins.max(1) as i64) } else { Duration::minutes(self.mins as i64) };
        // one that began before may still be going on
        self.starts(from - Duration::days(long.num_days() + 1), to).into_iter().filter_map(|s| {
            let s = if self.all_day { s.date().and_hms_opt(0, 0, 0)? } else { s };
            let (a, b) = (here(s)?, here(s + long)?);
            (a.date_naive() >= from || b > here(from.and_hms_opt(0, 0, 0)?)?).then(|| Event { start: a, end: b, title: self.title.clone(), place: String::new(), all_day: self.all_day, party: false, own: self.id })
        }).collect()
    }
}
/// A time by the clock on the wall; one that's skipped when the clocks go forward is an hour later.
fn here(t: NaiveDateTime) -> Option<DateTime<Local>> {
    Local.from_local_datetime(&t).earliest().or_else(|| Local.from_local_datetime(&(t + Duration::hours(1))).earliest())
}

fn path() -> std::path::PathBuf {
    hub().config_path().with_file_name("deskbot_calendar.json")
}
fn with<T>(f: impl FnOnce(&mut Vec<Own>) -> T) -> T {
    static ALL: Mutex<Option<crate::files::Kept<Vec<Own>>>> = Mutex::new(None);
    // what was made while the file couldn't be read is added to what was in it
    let join = |l: &mut Vec<Own>, new: Vec<Own>| {
        for o in new {
            let id = l.iter().map(|x| x.id).max().unwrap_or(0) + 1;
            l.push(Own { id, ..o });
        }
    };
    crate::files::kept(&mut ALL.lock().unwrap(), &path(), join, f)
}

/// Your own events (not the alarms) for these days.
pub fn events(from: NaiveDate, to: NaiveDate) -> Vec<Event> {
    with(|l| l.iter().filter(|o| o.kind == "event").flat_map(|o| o.events(from, to)).collect())
}

/// The alarms that are set: their ids and when each (first) rings.
pub fn alarms() -> Vec<(u64, NaiveDateTime)> {
    let now = Local::now().naive_local();
    with(|l| l.iter().filter(|o| o.kind == "alarm" && !o.off && (o.repeat != "none" || o.start > now)).map(|o| (o.id, o.start)).collect())
}

/// When the next one rings, in the coming week.
pub fn next_alarm(now: DateTime<Local>) -> Option<DateTime<Local>> {
    let d = now.date_naive();
    with(|l| l.iter().filter(|o| o.kind == "alarm" && !o.off).flat_map(|o| o.starts(d, d + Days::new(8))).filter_map(here).filter(|t| *t > now).min())
}

/// Add one, or change the one with its id.
pub fn save(v: &Value) -> Result<String> {
    let mut o: Own = serde_json::from_value(v.clone()).map_err(|_| anyhow!("it needs a date and a time"))?;
    // which bots: as chosen, else as it was, else where new ones go
    o.bots = match v["bots"].is_array() {
        true => crate::bots::tidy(&v["bots"]),
        false if o.id != 0 => with(|l| l.iter().find(|x| x.id == o.id).map(|x| x.bots.clone())).unwrap_or_default(),
        false => crate::bots::usual(if o.kind == "alarm" { "alarm" } else { "remind" }),
    };
    o.title = o.title.trim().chars().take(120).collect();
    if o.title.is_empty() {
        if o.kind != "alarm" {
            bail!("give it a name");
        }
        o.title = "Alarm".into();
    }
    if !["event", "alarm"].contains(&o.kind.as_str()) || !REPEATS.contains(&o.repeat.as_str()) || !(2000..2200).contains(&o.start.year()) {
        bail!("that doesn't look right");
    }
    o.mins = o.mins.min(if o.all_day { 60 } else { 7 * 24 * 60 });
    o.before = o.before.map(|b| b.min(28 * 24 * 60));
    if o.kind == "alarm" {
        (o.mins, o.all_day, o.before) = (0, false, Some(0));
        if o.repeat == "none" && !o.off && here(o.start).is_none_or(|t| t <= Local::now()) {
            bail!("that time has gone");
        }
    }
    let name = o.title.clone();
    with(|l| {
        if let Some(old) = l.iter_mut().find(|x| x.id == o.id && o.id != 0) {
            // another time or rhythm: the days left out no longer mean anything
            if (old.start, &old.repeat) == (o.start, &o.repeat) {
                o.skip = old.skip.clone();
            }
            *old = o;
        } else {
            if l.len() >= 1000 {
                bail!("that's a thousand already: take some off first");
            }
            o.id = l.iter().map(|x| x.id).max().unwrap_or(0) + 1;
            o.skip.clear();
            l.push(o);
        }
        Ok(())
    })?;
    changed();
    Ok(format!("Saved: {name}"))
}
/// Switch off an alarm that repeats, and keep it. False: it doesn't, or it isn't there.
pub fn switch_off(id: u64) -> bool {
    let done = with(|l| l.iter_mut().find(|o| o.id == id && o.kind == "alarm" && o.repeat != "none").map(|o| o.off = true).is_some());
    if done {
        changed();
    }
    done
}
/// Take one off: all of it, or only the one on this day.
pub fn remove(id: u64, day: Option<NaiveDate>) {
    with(|l| match day {
        Some(d) => l.iter_mut().filter(|o| o.id == id).for_each(|o| if !o.skip.contains(&d) { o.skip.push(d) }),
        None => l.retain(|o| o.id != id),
    });
    changed();
}
fn changed() {
    crate::day::again();
    hub().event(json!({"k": "calendar"}));
}

/// What's due since the last look: (what to say, for an event with when on a second line, whether it's an alarm, the bots it's for).
fn due(l: &[Own], since: DateTime<Local>, now: DateTime<Local>) -> Vec<(String, bool, Vec<String>)> {
    let mut out = vec![];
    for o in l.iter().filter(|o| !o.off) {
        let Some(before) = o.before else { continue };
        let ahead = Duration::minutes(before as i64);
        // (all-day ones start at midnight: say so at nine in the morning)
        let at = |s: NaiveDateTime| here(if o.all_day { s.date().and_hms_opt(9, 0, 0)? } else { s }).map(|t| (t, t - ahead));
        for (t, say) in o.starts((since + ahead).date_naive() - Duration::days(1), (now + ahead).date_naive() + Duration::days(2)).into_iter().filter_map(at) {
            if say > since && say <= now {
                out.push(if o.kind == "alarm" { (o.title.clone(), true, o.bots.clone()) } else { (format!("{}\n{}", o.title, soon(o.all_day, t, now)), false, o.bots.clone()) });
            }
        }
    }
    out
}
fn soon(all_day: bool, t: DateTime<Local>, now: DateTime<Local>) -> String {
    let days = (t.date_naive() - now.date_naive()).num_days();
    let when = match days { 0 => String::new(), 1 => "tomorrow".into(), n => format!("in {n} days") };
    if all_day {
        return if days == 0 { "today".into() } else { when };
    }
    match (t - now).num_minutes() {
        ..=0 => "now".into(),
        m @ 1..=90 => format!("in {} min", m + ((t - now).num_seconds() % 60 > 0) as i64),
        _ => format!("{when} at {}", t.format("%-H:%M")).trim().to_string(),
    }
}

/// Alarms, and events that are about to start. Looked at every couple of seconds.
pub async fn watch() {
    let mut last = Local::now();
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let now = Local::now();
        // after a sleep (the PC's), only what was due in the last ten minutes is still worth saying
        let since = last.max(now - Duration::minutes(10));
        last = now;
        for (text, alarm, on) in with(|l| due(l, since, now)) {
            let on = if alarm { crate::bots::ringing(&crate::bots::dest("alarm", &on)) } else { crate::bots::dest("remind", &on) };
            let c = hub().cfg();
            crate::news::urgent(&on, if alarm {
                crate::news::News::new("timer", "ALARM", format!("{text}\n{}", now.format("%-H:%M"))).alert()
            } else {
                crate::news::News::new("event", "COMING UP", crate::news::two_lines(&text))
            });
            let text = text.replace('\n', " ");
            info!("calendar: {}", if alarm { "an alarm" } else { "an event is coming up" });
            crate::extras::tell_urgent_on(&on, &if alarm { format!("{}\n{}", now.format("%-H:%M"), text) } else { text.clone() }, "wow", if alarm { "alarm" } else { "" });
            // an alarm rings three times
            if alarm {
                let aloud = c.day.say && !crate::studio::on() && !crate::meeting::hushed_for_alarms();
                tokio::spawn(async move {
                    if aloud && text != "Alarm" {
                        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                        hub().say_via(&on, &text, "alarm");
                    }
                    for _ in 0..2 {
                        tokio::time::sleep(std::time::Duration::from_secs(7)).await;
                        crate::extras::ring_again(&on);
                    }
                });
            } else if c.day.say && !crate::studio::on() && !crate::meeting::hushed_for_alarms() {
                hub().say_on(&on, &text);
            }
            // one-off alarms are done with
            if alarm {
                with(|l| l.retain(|o| !(o.kind == "alarm" && o.repeat == "none" && here(o.start).is_some_and(|t| t <= now))));
                hub().event(json!({"k": "calendar"}));
            }
        }
    }
}

/// Everything from `from` up to but not including `to`, for the Calendar tab.
pub async fn month(from: NaiveDate, to: NaiveDate) -> Result<Value> {
    if to <= from || to - from > Duration::days(100) {
        bail!("that's too long a time");
    }
    let mut l: Vec<Value> = vec![];
    let show = |e: &Event| (e.start.format("%Y-%m-%dT%H:%M").to_string(), e.end.format("%Y-%m-%dT%H:%M").to_string());
    let p = hub().cfg().party.clone();
    for (cal, ev) in crate::day::linked(from, to).await {
        l.extend(ev.iter().map(|e| {
            let (a, b) = show(e);
            json!({"kind": "linked", "cal": cal, "title": e.title, "place": e.place, "start": a, "end": b, "all_day": e.all_day, "party": e.party || crate::party::special(&p, &e.title)})
        }));
    }
    let own = with(|l| l.clone());
    for o in &own {
        if o.kind == "alarm" {
            l.extend(o.starts(from, to).into_iter().map(|s| json!({"kind": "alarm", "id": o.id, "title": o.title, "start": s.format("%Y-%m-%dT%H:%M").to_string(), "off": o.off, "bots": o.bots, "repeat": o.repeat})));
        } else {
            l.extend(o.events(from, to).iter().map(|e| {
                let (a, b) = show(e);
                json!({"kind": "event", "id": o.id, "title": o.title, "start": a, "end": b, "all_day": o.all_day, "bots": o.bots, "repeat": o.repeat, "party": crate::party::special(&p, &o.title)})
            }));
        }
    }
    for (id, text, at, bots) in crate::day::reminders() {
        if let Some(t) = at.and_then(|t| Local.timestamp_opt(t, 0).earliest()).filter(|t| (from..to).contains(&t.date_naive())) {
            l.push(json!({"kind": "reminder", "id": id, "title": text, "bots": bots, "start": t.format("%Y-%m-%dT%H:%M").to_string()}));
        }
    }
    l.extend(crate::notes::deadlines(from, to));
    let mut d = from;
    while d < to {
        for x in p.days.iter().filter(|x| crate::day::falls_on(x, d)) {
            l.push(json!({"kind": "special", "title": x.name, "start": d.format("%Y-%m-%dT00:00").to_string(), "all_day": true, "party": true}));
        }
        d = d + Days::new(1);
    }
    l.sort_by_key(|e| (e["start"].as_str().unwrap_or("").to_string(), e["all_day"] != true));
    Ok(json!({"items": l, "own": own}))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }
    fn own(start: &str, repeat: &str) -> Own {
        Own { id: 1, kind: "event".into(), title: "x".into(), start: start.parse().unwrap(), mins: 60, all_day: false, repeat: repeat.into(), before: Some(10), off: false, skip: vec![], bots: vec![] }
    }
    fn days(o: &Own, a: NaiveDate, b: NaiveDate) -> Vec<String> {
        o.starts(a, b).iter().map(|t| t.format("%-d/%-m").to_string()).collect()
    }
    #[test]
    fn repeating() {
        let (a, b) = (d(2026, 12, 21), d(2027, 1, 4)); // Monday, two weeks
        assert_eq!(days(&own("2026-12-23T09:00:00", "none"), a, b), ["23/12"]);
        assert_eq!(days(&own("2026-12-09T09:00:00", "weekly"), a, b), ["23/12", "30/12"]);
        assert_eq!(days(&own("2026-12-09T09:00:00", "fortnightly"), a, b), ["23/12"]);
        assert_eq!(days(&own("2020-01-01T09:00:00", "weekends"), a, b), ["26/12", "27/12", "2/1", "3/1"]);
        assert_eq!(days(&own("2020-01-01T09:00:00", "weekdays"), a, b).len(), 10);
        assert_eq!(days(&own("2026-12-31T09:00:00", "daily"), a, b), ["31/12", "1/1", "2/1", "3/1"]);
        // the 31st only in months that have one
        assert_eq!(days(&own("2026-01-31T09:00:00", "monthly"), d(2026, 3, 1), d(2026, 9, 1)), ["31/3", "31/5", "31/7", "31/8"]);
        assert_eq!(days(&own("1990-07-14T09:00:00", "yearly"), d(2026, 1, 1), d(2028, 1, 1)), ["14/7", "14/7"]);
        assert_eq!(days(&own("2024-02-29T09:00:00", "yearly"), d(2026, 1, 1), d(2029, 1, 1)), ["28/2", "28/2", "29/2"]);
        // before it began there's nothing; and one day can be left out
        let mut o = own("2026-12-23T09:00:00", "daily");
        o.skip.push(d(2026, 12, 24));
        assert_eq!(days(&o, a, d(2026, 12, 27)), ["23/12", "25/12", "26/12"]);
    }
    #[test]
    fn over_midnight_and_all_day() {
        let mut o = own("2026-12-22T23:30:00", "none");
        assert_eq!(o.events(d(2026, 12, 23), d(2026, 12, 24)).len(), 1, "still going on");
        assert!(o.events(d(2026, 12, 24), d(2026, 12, 25)).is_empty());
        (o.all_day, o.mins) = (true, 3);
        assert_eq!(o.events(d(2026, 12, 24), d(2026, 12, 25)).len(), 1);
        assert!(o.events(d(2026, 12, 25), d(2026, 12, 26)).is_empty());
    }
    #[test]
    fn told_once() {
        let t = |h, m, s| Local.with_ymd_and_hms(2026, 12, 23, h, m, s).unwrap();
        let mut o = own("2026-12-23T09:00:00", "daily");
        let one = [o.clone()];
        assert_eq!(due(&one, t(8, 49, 58), t(8, 50, 0)), [("x\nin 10 min".to_string(), false, vec![])]);
        assert!(due(&one, t(8, 50, 0), t(8, 50, 2)).is_empty());
        o.before = None;
        assert!(due(&[o.clone()], t(8, 0, 0), t(10, 0, 0)).is_empty());
        // a day before
        o.before = Some(24 * 60);
        assert_eq!(due(&[o.clone()], t(8, 59, 59), t(9, 0, 1)), [("x\ntomorrow at 9:00".to_string(), false, vec![])]);
        // an alarm just after midnight
        (o.kind, o.before, o.start) = ("alarm".into(), Some(0), "2026-12-01T00:00:30".parse().unwrap());
        assert_eq!(due(&[o.clone()], t(0, 0, 29), t(0, 0, 31)), [("x".to_string(), true, vec![])]);
        o.off = true;
        assert!(due(&[o], t(0, 0, 29), t(0, 0, 31)).is_empty());
    }
}
