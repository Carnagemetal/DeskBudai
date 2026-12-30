//! Quiet hours: one timetable for Intercom, alerts and sounds, on each bot and Companion that isn't left out. Unlike
//! Meeting Mode (meeting.rs), alerts still show: they only make no sound. What still gets through is turned down.
//!
//! What a device plays by itself (a timer, the beep as it starts listening) it holds back itself, by `message`; what's
//! sent to it is held back here (`lets`), on its way out in app/hub_impl.rs.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

use anyhow::{Result, bail};
use chrono::{DateTime, Datelike, Days, Local, NaiveDateTime, NaiveTime, TimeZone, Timelike};
use serde::Deserialize;
use serde_json::{Value, json};
use tracing::info;

use crate::app::hub;

/// What goes quiet, and what still gets through, as they're saved.
const SWITCHES: [&str; 12] = ["on", "weekend", "intercom", "alerts", "sounds", "party", "briefing", "updates", "alarms", "answers", "urgent", "dim"];
const TIMES: [&str; 4] = ["from", "until", "wfrom", "wuntil"];

#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct QuietCfg {
    on: bool,
    from: String,
    until: String,
    /// other times on Friday and Saturday nights
    weekend: bool,
    wfrom: String,
    wuntil: String,
    /// the nights it's for, by the day they begin on, from Monday
    days: [bool; 7],
    intercom: bool,
    alerts: bool,
    sounds: bool,
    party: bool,
    briefing: bool,
    updates: bool,
    alarms: bool,
    answers: bool,
    urgent: bool,
    /// how loud what gets through may be, percent
    volume: u8,
    /// the bots and Companions left out
    off: Vec<String>,
    dim: bool,
    /// quiet by hand until then, or not quiet until then whatever the timetable says (unix time)
    hand: i64,
    awake: i64,
}
impl Default for QuietCfg {
    fn default() -> Self {
        let t = String::from;
        Self {
            on: false, from: t("22:00"), until: t("07:00"), weekend: false, wfrom: t("23:30"), wuntil: t("09:00"), days: [true; 7],
            intercom: true, alerts: true, sounds: true, party: true, briefing: true, updates: true, alarms: true, answers: true, urgent: true,
            volume: 20, off: vec![], dim: true, hand: 0, awake: 0,
        }
    }
}

fn time(t: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(t, "%H:%M").ok()
}
impl QuietCfg {
    /// The night that begins on this day: from when to when.
    fn night(&self, d: chrono::NaiveDate) -> Option<(NaiveDateTime, NaiveDateTime)> {
        let day = d.weekday().num_days_from_monday() as usize;
        if !self.days[day] {
            return None;
        }
        let (a, b) = if self.weekend && (day == 4 || day == 5) { (&self.wfrom, &self.wuntil) } else { (&self.from, &self.until) };
        let (a, b) = (time(a)?, time(b)?);
        Some((d.and_time(a), if b > a { d } else { d + Days::new(1) }.and_time(b)))
    }
    /// By the timetable: when the quiet that's on now ends.
    fn planned(&self, now: NaiveDateTime) -> Option<NaiveDateTime> {
        if !self.on {
            return None;
        }
        // (one night may run into the next)
        [now.date() - Days::new(1), now.date()].into_iter().filter_map(|d| self.night(d)).filter(|(a, b)| (*a..*b).contains(&now)).map(|x| x.1).max()
    }
    /// When morning is: the end of the night it is, or of the coming one.
    fn morning(&self, now: NaiveDateTime) -> NaiveDateTime {
        let usual = time(&self.until).unwrap_or_else(|| NaiveTime::from_hms_opt(7, 0, 0).expect("a time"));
        self.planned(now).unwrap_or_else(|| {
            let late = self.night(now.date()).filter(|n| self.weekend && n.1.date() > now.date() && now.hour() >= 12).map(|n| n.1);
            late.unwrap_or_else(|| if now.time() < usual { now.date().and_time(usual) } else { (now.date() + Days::new(1)).and_time(usual) })
        })
    }
    /// When it will be over, if it's quiet now.
    fn ends(&self, now: DateTime<Local>) -> Option<i64> {
        let t = now.timestamp();
        if self.hand > t {
            return Some(self.hand);
        }
        if self.awake > t {
            return None;
        }
        self.planned(now.naive_local()).map(unix).filter(|e| *e > t)
    }
    fn goes(&self, what: &str) -> bool {
        match what {
            "intercom" => self.intercom,
            "sounds" => self.sounds,
            "party" => self.party,
            "briefing" => self.briefing,
            "updates" => self.updates,
            _ => self.alerts,
        }
    }
    /// May this make a sound while it's quiet? `via`: an "alarm" (or a timer), an answer ("ask"), an "urgent" message, or "".
    fn sounds_for(&self, via: &str) -> bool {
        match via {
            "alarm" => self.alarms,
            "ask" => self.answers,
            "urgent" => self.urgent,
            _ => !self.alerts,
        }
    }
}
fn unix(t: NaiveDateTime) -> i64 {
    // (a time the clocks skip in spring: an hour on)
    Local.from_local_datetime(&t).earliest().or_else(|| Local.from_local_datetime(&(t + chrono::Duration::hours(1))).earliest()).map_or(0, |t| t.timestamp())
}

/// When quiet hours end, if they're on now.
pub fn ends() -> Option<i64> {
    hub().cfg().quiet.ends(Local::now())
}
/// It's quiet now on this bot or Companion.
pub fn on(id: &str) -> bool {
    let c = hub().cfg();
    !c.quiet.off.iter().any(|o| o == id) && c.quiet.ends(Local::now()).is_some()
}
/// ...and this kind of thing is one that goes quiet.
pub fn holds(id: &str, what: &str) -> bool {
    on(id) && hub().cfg().quiet.goes(what)
}
/// May something be heard on it now? (`via`: see `sounds_for`)
pub fn heard(id: &str, via: &str) -> bool {
    !on(id) || hub().cfg().quiet.sounds_for(via)
}
/// How loud the PC may be for it.
pub fn volume(id: &str, usual: f32) -> f32 {
    if on(id) { usual.min(f32::from(hub().cfg().quiet.volume) / 100.0) } else { usual }
}
/// Every bot and Companion that's connected holds this back (with none there, whether they all would).
pub fn everywhere(what: &str) -> bool {
    if ends().is_none() || !hub().cfg().quiet.goes(what) {
        return false;
    }
    let l: Vec<String> = crate::bots::ids().into_iter().filter(|id| hub().here(id)).chain(hub().desk_ids()).collect();
    l.is_empty() || l.iter().all(|id| on(id))
}
/// Is a message on its way to this device to go? Alerts that only show always do.
pub fn lets(id: &str, v: &Value) -> bool {
    match v["t"].as_str() {
        Some("beep") => heard(id, v["via"].as_str().unwrap_or("")),
        Some("party") => !holds(id, "party"),
        _ => true,
    }
}
/// A device asks for one of its own sounds on the PC. `through`: it was let through on its way there.
pub fn lets_cue(id: &str, c: u64, through: bool) -> bool {
    through || match c {
        7 => heard(id, "alarm"),
        11 | 12 | 200 => heard(id, ""),
        202 => heard(id, "urgent"),
        9 => !holds(id, "party"),
        _ => !holds(id, "sounds"),
    }
}
/// None: the bots' own hours are to be used. Otherwise whether updates wait now.
pub fn updates_wait() -> Option<bool> {
    let c = hub().cfg();
    (c.quiet.on && c.quiet.updates).then(|| ends().is_some())
}

/// What a device is told, to hold back its own sounds, turn down and dim. It counts down by itself, so that it stays
/// quiet with the PC asleep.
pub fn message(id: &str) -> Value {
    let c = hub().cfg();
    let q = &c.quiet;
    match q.ends(Local::now()).filter(|_| on(id)) {
        Some(t) => json!({"t": "quiet", "on": true, "secs": (t - crate::usage::now()).max(1), "vol": q.volume, "cues": q.sounds, "knock": q.alerts, "alarms": !q.alarms, "dim": q.dim}),
        None => json!({"t": "quiet", "on": false}),
    }
}

/// For the app.
pub fn state() -> Value {
    let c = hub().cfg();
    let q = &c.quiet;
    let mut v = json!({"from": q.from, "until": q.until, "wfrom": q.wfrom, "wuntil": q.wuntil, "days": q.days, "volume": q.volume, "off": q.off,
        "ends": ends(), "by_hand": q.hand > crate::usage::now()});
    let on = [q.on, q.weekend, q.intercom, q.alerts, q.sounds, q.party, q.briefing, q.updates, q.alarms, q.answers, q.urgent, q.dim];
    for (k, b) in SWITCHES.iter().zip(on) {
        v[k] = json!(b);
    }
    v
}

/// Put a change from the app into the settings.
pub(crate) fn save(raw: &mut Value, change: &Value) -> Result<()> {
    if !raw["quiet"].is_object() {
        raw["quiet"] = json!({});
    }
    let to = &mut raw["quiet"];
    for k in SWITCHES {
        if let Some(b) = change[k].as_bool() {
            to[k] = json!(b);
        }
    }
    for k in TIMES {
        if let Some(t) = change[k].as_str() {
            let Some(t) = time(t) else { bail!("give the time as hours and minutes") };
            to[k] = json!(t.format("%H:%M").to_string());
        }
    }
    if let Some(l) = change["days"].as_array() {
        let l: Vec<bool> = l.iter().filter_map(Value::as_bool).collect();
        if l.len() != 7 {
            bail!("a week has seven days");
        }
        to["days"] = json!(l);
    }
    if let Some(n) = change["volume"].as_u64() {
        to["volume"] = json!(n.min(100));
    }
    if let Some(l) = change["off"].as_array() {
        to["off"] = json!(l.iter().filter_map(Value::as_str).filter(|x| x.len() <= 40).take(40).collect::<Vec<_>>());
    }
    for k in ["hand", "awake"] {
        if let Some(n) = change[k].as_i64() {
            to[k] = json!(n);
        }
    }
    // (the timetable was changed by hand: what was put off by hand no longer stands)
    if change.get("on").is_some() {
        to["awake"] = json!(0);
        if change["on"] == false {
            to["hand"] = json!(0);
        }
    }
    Ok(())
}

pub(crate) fn clock(t: i64) -> String {
    Local.timestamp_opt(t, 0).earliest().map(|t| t.format("%-H:%M").to_string()).unwrap_or_default()
}
fn by_hand(hand: i64, awake: i64) -> Result<()> {
    hub().save(&json!({"quiet": {"hand": hand, "awake": awake}}))?;
    poke();
    Ok(())
}
/// Quiet for this many minutes from now, or (None) until morning. Returns what to say.
pub fn now_for(mins: Option<u32>) -> Result<String> {
    let t = match mins {
        Some(m) => crate::usage::now() + m.clamp(1, 24 * 60) as i64 * 60,
        None => unix(hub().cfg().quiet.morning(Local::now().naive_local())),
    };
    by_hand(t, 0)?;
    Ok(format!("Quiet until {}", clock(t)))
}
/// No more quiet: until the timetable next says so.
pub fn stop() -> Result<String> {
    let c = hub().cfg();
    if c.quiet.ends(Local::now()).is_none() {
        return Ok("It isn't quiet hours".into());
    }
    by_hand(0, c.quiet.planned(Local::now().naive_local()).map_or(0, unix))?;
    Ok("Quiet hours are off for now".into())
}

/// Something to celebrate, kept for when it's over: (what, when).
static LATER: Mutex<Option<&'static str>> = Mutex::new(None);
/// Keep a celebration for the morning, if that's what is wanted just now.
pub fn keep_party(kind: &'static str) -> bool {
    let hold = everywhere("party");
    if hold {
        *LATER.lock().unwrap() = Some(kind);
    }
    hold
}

static POKE: tokio::sync::Notify = tokio::sync::Notify::const_new();
/// The settings have changed, so look at once.
pub fn poke() {
    POKE.notify_one();
}

/// Tell each device as it starts and ends, and what's been changed.
pub async fn watch() {
    static WAS: AtomicBool = AtomicBool::new(false);
    let mut told: HashMap<String, Value> = HashMap::new();
    // (the first look only says how things are: nothing has just begun)
    let mut first = true;
    loop {
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(3)) => {}
            _ = POKE.notified() => {}
        }
        let end = ends();
        if WAS.swap(end.is_some(), Relaxed) != end.is_some() {
            info!("quiet hours {}", if end.is_some() { "on" } else { "over" });
            crate::intercom::tell();
            if let Some(end) = end.filter(|_| !first) {
                crate::news::bedtime(end);
            }
        }
        first = false;
        let (here, desks): (Vec<String>, Vec<String>) = (crate::bots::ids().into_iter().filter(|id| hub().here(id)).collect(), hub().desk_ids());
        // (one that's gone is told again by link.rs as it comes back)
        told.retain(|id, _| here.contains(id) || desks.contains(id));
        let mut changed = false;
        for id in here.iter().chain(&desks) {
            let m = message(id);
            // (what's left of it is always different: the end isn't)
            let mut same = m.clone();
            same["secs"] = json!(end);
            if told.get(id) != Some(&same) {
                changed |= told.insert(id.clone(), same).is_some();
                if desks.contains(id) { hub().send_desk_to(id, m) } else { hub().send_to(id, m) };
            }
        }
        if changed {
            hub().event(json!({"k": "state"}));
        }
        // once it's over, and there's someone to see it
        if LATER.lock().unwrap().is_some() && !everywhere("party") && crate::pc_idle_secs().is_none_or(|s| s < 60) && !crate::meeting::hushed() {
            let kind = LATER.lock().unwrap().take();
            if let Some(k) = kind {
                crate::party::after(k, Duration::from_secs(2));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(t: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(&format!("2026-12-{t}"), "%Y-%m-%d %H:%M").unwrap()
    }
    // the 21st of December 2026 is a Monday
    #[test]
    fn the_timetable() {
        let mut c = QuietCfg { on: true, ..QuietCfg::default() };
        assert_eq!(c.planned(at("21 21:59")), None);
        assert_eq!(c.planned(at("21 22:00")), Some(at("22 07:00")));
        assert_eq!(c.planned(at("22 06:59")), Some(at("22 07:00")));
        assert_eq!(c.planned(at("22 07:00")), None);
        // Friday and Saturday nights
        c.weekend = true;
        assert_eq!(c.planned(at("25 23:00")), None);
        assert_eq!(c.planned(at("26 08:30")), Some(at("26 09:00")));
        assert_eq!(c.planned(at("27 08:30")), Some(at("27 09:00")));
        assert_eq!(c.planned(at("28 08:30")), None, "Sunday night is an ordinary one");
        // a night that's off, by the day it begins on
        c.days[0] = false;
        assert_eq!((c.planned(at("21 23:00")), c.planned(at("22 03:00"))), (None, None));
        assert!(c.planned(at("22 23:00")).is_some());
        // in the daytime
        (c.from, c.until) = ("13:00".into(), "14:00".into());
        assert_eq!((c.planned(at("22 13:30")), c.planned(at("23 03:00"))), (Some(at("22 14:00")), None));
        c.on = false;
        assert_eq!(c.planned(at("22 13:30")), None);
    }
    #[test]
    fn morning_comes() {
        let mut c = QuietCfg::default();
        assert_eq!((c.morning(at("21 23:10")), c.morning(at("22 02:00"))), (at("22 07:00"), at("22 07:00")));
        c.weekend = true;
        assert_eq!(c.morning(at("25 20:00")), at("26 09:00"));
    }
    #[test]
    fn by_hand_comes_first() {
        let now = Local.from_local_datetime(&at("21 23:00")).unwrap();
        let mut c = QuietCfg { on: true, awake: now.timestamp() + 60, ..QuietCfg::default() };
        assert_eq!(c.ends(now), None);
        c.hand = now.timestamp() + 30;
        assert_eq!(c.ends(now), Some(c.hand));
        (c.hand, c.awake) = (now.timestamp() - 1, now.timestamp());
        assert_eq!(c.ends(now), Some(unix(at("22 07:00"))));
    }
    #[test]
    fn what_gets_through() {
        let c = QuietCfg { answers: false, ..QuietCfg::default() };
        assert_eq!(["alarm", "ask", "urgent", ""].map(|v| c.sounds_for(v)), [true, false, true, false]);
    }
    #[test]
    fn changes_are_checked() {
        let mut raw = json!({});
        save(&mut raw, &json!({"on": true, "from": "21:30", "volume": 900, "off": ["b2"], "days": [true, true, true, true, true, false, false]})).unwrap();
        assert_eq!((&raw["quiet"]["from"], &raw["quiet"]["volume"], &raw["quiet"]["days"][5]), (&json!("21:30"), &json!(100), &json!(false)));
        assert!(save(&mut raw, &json!({"until": "25:00"})).is_err() && save(&mut raw, &json!({"days": [true]})).is_err());
        assert_eq!(serde_json::from_value::<QuietCfg>(raw["quiet"].clone()).unwrap().off, ["b2"]);
    }
}
