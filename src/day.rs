//! My Day: the next things in your calendar, the weather, reminders, and a summary of it all when you first sit down.
//!
//! Calendars are read from their iCal links (Google, Outlook, iCloud, Proton, Fastmail and others have one), so there's nothing to
//! sign in to; a link is a secret and is kept with the keys. The weather comes from Open-Meteo, which only gets the
//! place you chose. Neither goes to the AI, and neither is written to the log.

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::info;

use crate::app::hub;
use crate::extras::{row, tell};

// ------------------------------------------------------------ calendar ---

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub start: DateTime<Local>,
    pub end: DateTime<Local>,
    pub title: String,
    pub place: String,
    pub all_day: bool,
    /// from a calendar whose every event is celebrated
    pub party: bool,
    /// one of your own (agenda.rs): its id. 0 from a linked calendar
    pub own: u64,
}

/// Outlook names time zones its own way.
fn zone(name: &str) -> Option<chrono_tz::Tz> {
    let n = name.trim_matches('"');
    if let Ok(z) = n.parse() {
        return Some(z);
    }
    use chrono_tz::*;
    Some(match n {
        "GMT Standard Time" => Europe::London,
        "Greenwich Standard Time" => Atlantic::Reykjavik,
        "W. Europe Standard Time" => Europe::Berlin,
        "Romance Standard Time" => Europe::Paris,
        "Central Europe Standard Time" => Europe::Budapest,
        "Central European Standard Time" => Europe::Warsaw,
        "E. Europe Standard Time" | "GTB Standard Time" => Europe::Bucharest,
        "FLE Standard Time" => Europe::Kiev,
        "Turkey Standard Time" => Europe::Istanbul,
        "Russian Standard Time" => Europe::Moscow,
        "Israel Standard Time" => Asia::Jerusalem,
        "Arab Standard Time" => Asia::Riyadh,
        "Arabian Standard Time" => Asia::Dubai,
        "South Africa Standard Time" => Africa::Johannesburg,
        "India Standard Time" => Asia::Kolkata,
        "China Standard Time" => Asia::Shanghai,
        "Singapore Standard Time" => Asia::Singapore,
        "Tokyo Standard Time" => Asia::Tokyo,
        "Korea Standard Time" => Asia::Seoul,
        "AUS Eastern Standard Time" => Australia::Sydney,
        "W. Australia Standard Time" => Australia::Perth,
        "New Zealand Standard Time" => Pacific::Auckland,
        "Eastern Standard Time" => America::New_York,
        "Central Standard Time" => America::Chicago,
        "Mountain Standard Time" => America::Denver,
        "Pacific Standard Time" => America::Los_Angeles,
        "Atlantic Standard Time" => America::Halifax,
        "E. South America Standard Time" => America::Sao_Paulo,
        "UTC" => UTC,
        _ => return None,
    })
}

struct Prop<'a> {
    name: &'a str,
    params: &'a str,
    value: &'a str,
}
fn prop(line: &str) -> Option<Prop<'_>> {
    // the colon that ends the name: one inside "quotes" doesn't count
    let mut quoted = false;
    let at = line.char_indices().find(|(_, c)| {
        if *c == '"' {
            quoted = !quoted;
        }
        *c == ':' && !quoted
    })?;
    let (head, value) = (&line[..at.0], &line[at.0 + 1..]);
    let (name, params) = head.split_once(';').unwrap_or((head, ""));
    Some(Prop { name, params, value })
}
fn param<'a>(params: &'a str, key: &str) -> Option<&'a str> {
    params.split(';').find_map(|p| p.split_once('=').filter(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v))
}

/// A time as the calendar writes it: (when, whether it's a whole day, its time zone).
fn when(p: &Prop) -> Option<(DateTime<Utc>, bool, chrono_tz::Tz)> {
    let v = p.value.trim();
    let here: chrono_tz::Tz = iana_here();
    if v.len() == 8 {
        let d = NaiveDate::parse_from_str(v, "%Y%m%d").ok()?.and_hms_opt(0, 0, 0)?;
        return Some((here.from_local_datetime(&d).earliest()?.to_utc(), true, here));
    }
    if let Some(u) = v.strip_suffix('Z') {
        return Some((NaiveDateTime::parse_from_str(u, "%Y%m%dT%H%M%S").ok()?.and_utc(), false, chrono_tz::UTC));
    }
    let z = param(p.params, "TZID").and_then(zone).unwrap_or(here);
    Some((z.from_local_datetime(&NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S").ok()?).earliest()?.to_utc(), false, z))
}

/// This PC's time zone by name, for repeating events that don't say theirs.
fn iana_here() -> chrono_tz::Tz {
    static Z: std::sync::OnceLock<chrono_tz::Tz> = std::sync::OnceLock::new();
    *Z.get_or_init(|| iana_time_zone::get_timezone().ok().and_then(|n| n.parse().ok()).unwrap_or(chrono_tz::Europe::London))
}

fn plain(v: &str) -> String {
    v.replace("\\n", " ").replace("\\N", " ").replace("\\,", ",").replace("\\;", ";").replace("\\\\", "\\").trim().to_string()
}

/// The events of a calendar that touch the time from `from` to `to`, repeats included, in order.
pub fn events(ics: &str, from: DateTime<Utc>, to: DateTime<Utc>) -> Vec<Event> {
    // long lines are folded: a line that starts with a space carries on the one before
    let text = ics.replace("\r\n", "\n").replace("\n ", "").replace("\n\t", "");
    struct Raw {
        uid: String,
        title: String,
        place: String,
        start: Option<(DateTime<Utc>, bool, chrono_tz::Tz)>,
        end: Option<DateTime<Utc>>,
        rule: String,
        skip: Vec<DateTime<Utc>>,
        extra: Vec<DateTime<Utc>>,
        /// this one takes the place of the repeat at this time
        instead: Option<DateTime<Utc>>,
        off: bool,
    }
    let mut all: Vec<Raw> = vec![];
    let (mut cur, mut inner) = (None::<Raw>, 0);
    let mut long: Option<chrono::Duration> = None;
    for line in text.lines() {
        let Some(p) = prop(line) else { continue };
        match (p.name, p.value.trim()) {
            ("BEGIN", "VEVENT") => {
                long = None;
                cur = Some(Raw { uid: String::new(), title: String::new(), place: String::new(), start: None, end: None, rule: String::new(), skip: vec![], extra: vec![], instead: None, off: false });
            }
            ("END", "VEVENT") => {
                if let Some(mut r) = cur.take() {
                    if let (None, Some(l), Some(s)) = (r.end, long, r.start) {
                        r.end = Some(s.0 + l);
                    }
                    all.push(r);
                }
            }
            ("BEGIN", _) if cur.is_some() => inner += 1, // an alarm inside it, with properties of its own
            ("END", _) if inner > 0 => inner -= 1,
            _ if inner > 0 => {}
            (n, v) => {
                let Some(r) = cur.as_mut() else { continue };
                match n {
                    "UID" => r.uid = v.into(),
                    "SUMMARY" => r.title = plain(v),
                    "LOCATION" => r.place = plain(v),
                    "DTSTART" => r.start = when(&p),
                    "DTEND" => r.end = when(&p).map(|x| x.0),
                    "DURATION" => long = duration(v),
                    "RRULE" => r.rule = v.into(),
                    "EXDATE" | "RDATE" => {
                        for one in v.split(',') {
                            if let Some(t) = when(&Prop { value: one, ..Prop { name: p.name, params: p.params, value: "" } }) {
                                if n == "EXDATE" { r.skip.push(t.0) } else { r.extra.push(t.0) }
                            }
                        }
                    }
                    "RECURRENCE-ID" => r.instead = when(&p).map(|x| x.0),
                    "STATUS" => r.off |= v.eq_ignore_ascii_case("CANCELLED"),
                    _ => {}
                }
            }
        }
    }
    let moved: HashSet<(String, DateTime<Utc>)> = all.iter().filter_map(|r| r.instead.map(|t| (r.uid.clone(), t))).collect();
    let mut out = vec![];
    for r in all.iter().filter(|r| !r.off) {
        let Some((start, all_day, tz)) = r.start else { continue };
        let len = r.end.map(|e| e - start).filter(|d| *d > chrono::Duration::zero()).unwrap_or(if all_day { chrono::Duration::days(1) } else { chrono::Duration::zero() });
        let mut starts = vec![start];
        if !r.rule.is_empty() && r.instead.is_none() {
            starts = repeats(&r.rule, start, tz, from - len, to);
        }
        starts.extend(&r.extra);
        for s in starts {
            if s >= to || s + len <= from && !(len.is_zero() && s >= from) || r.skip.contains(&s) || (r.instead.is_none() && moved.contains(&(r.uid.clone(), s))) {
                continue;
            }
            out.push(Event { start: s.with_timezone(&Local), end: (s + len).with_timezone(&Local), title: if r.title.is_empty() { "Busy".into() } else { r.title.clone() }, place: r.place.clone(), all_day, party: false, own: 0 });
        }
    }
    out.sort_by(|a, b| (a.start, &a.title).cmp(&(b.start, &b.title)));
    out.dedup(); // the same event in two calendars
    out
}

fn duration(v: &str) -> Option<chrono::Duration> {
    let (mut secs, mut n) = (0i64, 0i64);
    for c in v.trim_start_matches(['+', 'P']).chars() {
        match c {
            '0'..='9' => n = n * 10 + c.to_digit(10)? as i64,
            'T' => {}
            c => {
                secs += n * match c { 'W' => 604_800, 'D' => 86_400, 'H' => 3600, 'M' => 60, 'S' => 1, _ => return None };
                n = 0;
            }
        }
    }
    Some(chrono::Duration::seconds(secs))
}

fn repeats(rule: &str, start: DateTime<Utc>, tz: chrono_tz::Tz, from: DateTime<Utc>, to: DateTime<Utc>) -> Vec<DateTime<Utc>> {
    let z = rrule::Tz::from(tz);
    // an end given as a day only, or in local time, has to be in UTC here
    let rule = rule
        .split(';')
        .map(|p| match p.strip_prefix("UNTIL=") {
            Some(u) if u.len() == 8 => format!("UNTIL={u}T235959Z"),
            Some(u) if !u.ends_with('Z') => format!("UNTIL={u}Z"),
            _ => p.to_string(),
        })
        .collect::<Vec<_>>()
        .join(";");
    let first = start.with_timezone(&z);
    let Ok(r) = rule.parse::<rrule::RRule<rrule::Unvalidated>>() else { return vec![start] };
    let Ok(set) = r.build(first) else { return vec![start] };
    set.after(from.with_timezone(&z)).before(to.with_timezone(&z)).all(400).dates.into_iter().map(|d| d.to_utc()).collect()
}

/// May a calendar be read from here? Only from a public web address, over https: not this PC, a bare number, or a name on
/// your own network.
fn may_read(link: &str) -> Result<()> {
    if std::env::var_os("DESKBOT_TEST_DAY").is_some() {
        return Ok(());
    }
    if !link.starts_with("https://") {
        bail!("a calendar link starts with https:// or webcal://");
    }
    if crate::aicontrol::web_address(link).is_none() {
        bail!("that calendar link points at a local or network address, not a public one: use the https link your calendar service gives you");
    }
    Ok(())
}
/// Follows a link that leads somewhere else, a few times over, asking `may` about each address before going there.
fn reader(may: fn(&str) -> Result<()>) -> reqwest::Client {
    let on = reqwest::redirect::Policy::custom(move |a| {
        if a.previous().len() > 5 {
            return a.error("it leads on too many times");
        }
        match may(a.url().as_str()) {
            Ok(()) => a.follow(),
            Err(_) => a.error("it leads to an address that isn't allowed"),
        }
    });
    // (one that can't be made without its rules isn't made at all)
    reqwest::Client::builder().redirect(on).pool_idle_timeout(Duration::from_secs(20)).build().expect("a plain client")
}

async fn fetch(link: &str) -> Result<String> {
    static READER: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    let link = tidy_link(link);
    may_read(&link)?;
    let r = READER.get_or_init(|| reader(may_read)).get(&link).timeout(Duration::from_secs(30)).send().await.map_err(|e| {
        if e.is_redirect() {
            anyhow!("that calendar link leads on to an address that isn't a public https one: use the link your calendar service gives you")
        } else {
            anyhow!("can't reach the calendar ({})", if e.is_timeout() { "it took too long" } else { "check the link" })
        }
    })?;
    if !r.status().is_success() {
        bail!("the calendar's address answered {}: copy the link again", r.status().as_u16());
    }
    // (stopped as soon as it's too big, not after it has all been read)
    let b = crate::httpcap::bytes(r, 40 << 20, "the calendar").await.map_err(|e| if e.to_string().contains("too big") { anyhow!("that calendar is too big") } else { anyhow!("the calendar stopped half way") })?;
    let t = String::from_utf8_lossy(&b).into_owned();
    if !t.contains("BEGIN:VCALENDAR") {
        bail!("{}", match kind_of(&link) {
            "google" => "that's Google's web page, not the calendar: copy the one called \"Secret address in iCal format\"",
            "outlook" => "that isn't the calendar itself: copy the ICS link, not the HTML one",
            _ => "that link isn't a calendar: look for one called iCal, ICS or subscribe",
        });
    }
    Ok(t)
}

// ------------------------------------------------------------- weather ---

#[derive(Clone, Debug, PartialEq)]
struct Weather {
    now: i64,
    code: u64,
    high: i64,
    low: i64,
    rain: i64,
    night: bool,
    /// the days after today
    days: Vec<Ahead>,
    /// the coming day in quarter hours: when each starts, and what falls in it (0 nothing, 3 rain, 4 snow)
    quarters: Vec<(i64, u8)>,
}
#[derive(Clone, Debug, PartialEq)]
struct Ahead {
    name: String,
    code: u64,
    high: i64,
    low: i64,
    rain: i64,
}

/// The picture for it: 0 sun, 1 sun and cloud, 2 cloud, 3 rain, 4 snow, 5 thunder, 6 fog, 7 a clear night.
fn picture(code: u64, night: bool) -> u8 {
    match code {
        0 | 1 if night => 7,
        0 | 1 => 0,
        2 if !night => 1,
        45 | 48 => 6,
        51..=67 | 80..=82 => 3,
        71..=77 | 85 | 86 => 4,
        95..=99 => 5,
        _ => 2,
    }
}

impl Weather {
    /// When rain or snow starts, if it's dry now; or when it has been dry for half an hour, if it isn't.
    fn turns(&self, now: i64) -> Option<(i64, u8)> {
        let mut q = self.quarters.iter().skip_while(|q| q.0 + 900 <= now).peekable();
        if q.peek()?.1 == 0 {
            return q.find(|q| q.1 != 0).copied();
        }
        let q: Vec<_> = q.collect();
        q.windows(2).find(|w| w[0].1 == 0 && w[1].1 == 0).map(|w| *w[0])
    }
    fn wet(&self) -> bool {
        matches!(picture(self.code, false), 3..=5)
    }
    /// What it's like and what's coming: "Light rain, dry by 14:00".
    fn text(&self, now: DateTime<Local>) -> String {
        let s = sky(self.code);
        let s = s[..1].to_uppercase() + &s[1..];
        let falling = self.quarters.iter().find(|q| q.0 + 900 > now.timestamp()).is_some_and(|q| q.1 != 0);
        let Some((t, kind)) = self.turns(now.timestamp()) else { return s };
        let Some(at) = Local.timestamp_opt(t, 0).earliest() else { return s };
        match (self.wet(), falling) {
            (true, true) if t - now.timestamp() < 12 * 3600 => format!("{s}, dry by {}", clock(at)),
            (false, false) if t - now.timestamp() < 12 * 3600 => format!("{s}, {} from {}", if kind == 4 { "snow" } else { "rain" }, clock(at)),
            _ => s,
        }
    }
    fn line(&self) -> String {
        format!("{}° / {}° today, {}% chance of rain", self.high, self.low, self.rain)
    }
    /// The weather page on the bot.
    fn message(&self, place: &str, now: DateTime<Local>) -> Value {
        let days: Vec<Value> = self.days.iter().take(5).map(|d| json!({"n": d.name, "k": picture(d.code, false), "t": d.high})).collect();
        json!({"t": "weather", "place": place.split(',').next().unwrap_or(place).trim(), "now": self.now, "k": picture(self.code, self.night), "text": self.text(now), "line": self.line(), "days": days})
    }
}

fn sky(code: u64) -> &'static str {
    match code {
        0 => "clear",
        1 => "mostly clear",
        2 => "partly cloudy",
        3 => "cloudy",
        45 | 48 => "foggy",
        51..=57 => "drizzle",
        61 | 66 | 80 => "light rain",
        63 | 81 => "rain",
        65 | 67 | 82 => "heavy rain",
        71..=77 | 85 | 86 => "snow",
        95..=99 => "thunderstorms",
        _ => "mixed",
    }
}

/// "and cloudy", "with light rain"
fn link(code: u64) -> &'static str {
    if (51..=99).contains(&code) { "with" } else { "and" }
}

fn weather_api(which: &str) -> String {
    std::env::var("DESKBOT_TEST_DAY").map(|b| format!("{b}/{which}")).unwrap_or_else(|_| if which == "search" { "https://geocoding-api.open-meteo.com/v1/search".into() } else { "https://api.open-meteo.com/v1/forecast".into() })
}

async fn weather(lat: f64, lon: f64) -> Result<Weather> {
    let q = [
        ("latitude", format!("{lat:.2}")),
        ("longitude", format!("{lon:.2}")),
        ("current", "temperature_2m,weather_code,is_day".into()),
        ("daily", "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max".into()),
        ("minutely_15", "precipitation,weather_code".into()),
        ("forecast_minutely_15", "96".into()),
        ("timezone", "auto".into()),
        ("timeformat", "unixtime".into()),
        ("forecast_days", "6".into()),
    ];
    let v: Value = crate::httpcap::client().get(weather_api("forecast")).query(&q).timeout(Duration::from_secs(15)).send().await.context("can't reach the weather service")?.json().await?;
    read_weather(&v)
}

fn read_weather(v: &Value) -> Result<Weather> {
    let n = |x: &Value| x.as_f64().map(|f| f.round() as i64);
    let d = |k: &str, i: usize| n(&v["daily"][k][i]).unwrap_or(0);
    let code = |x: &Value| x.as_u64().unwrap_or(100);
    // a day is given as its midnight there
    let shift = v["utc_offset_seconds"].as_i64().unwrap_or(0);
    let days = v["daily"]["time"].as_array().into_iter().flatten().enumerate().skip(1).filter_map(|(i, t)| {
        let name = DateTime::from_timestamp(t.as_i64()? + shift, 0)?.format("%a").to_string();
        Some(Ahead { name, code: code(&v["daily"]["weather_code"][i]), high: d("temperature_2m_max", i), low: d("temperature_2m_min", i), rain: d("precipitation_probability_max", i) })
    });
    // what fell in the quarter of an hour before each time
    let m = &v["minutely_15"];
    let quarters = m["time"].as_array().into_iter().flatten().enumerate().filter_map(|(i, t)| {
        let falls = m["precipitation"][i].as_f64().unwrap_or(0.0) >= 0.1;
        Some((t.as_i64()? - 900, if !falls { 0 } else if picture(code(&m["weather_code"][i]), false) == 4 { 4 } else { 3 }))
    });
    Ok(Weather {
        now: n(&v["current"]["temperature_2m"]).ok_or_else(|| anyhow!("no weather for that place"))?,
        code: code(&v["current"]["weather_code"]),
        night: v["current"]["is_day"] == 0,
        high: d("temperature_2m_max", 0),
        low: d("temperature_2m_min", 0),
        rain: d("precipitation_probability_max", 0),
        days: days.collect(),
        quarters: quarters.collect(),
    })
}

/// Have the face join in with the weather for a moment. `try_it`: it was just switched on, so show something whatever
/// it's like.
static PLAYED: Mutex<Option<Instant>> = Mutex::new(None);
pub fn play_sky(try_it: bool) {
    *PLAYED.lock().unwrap() = Some(Instant::now());
    let k = TODAY.lock().unwrap().weather.as_ref().and_then(|w| match picture(w.code, w.night) {
        k @ 3..=5 => Some(k),
        0 if w.now >= 26 => Some(0),
        _ => None,
    });
    if let Some(k) = k.or(try_it.then_some(3)) {
        hub().send_device_json(json!({"t": "sky", "k": k, "ms": 8000}));
    }
}

/// Places by name, for the app to choose from.
pub async fn places(name: &str) -> Result<Value> {
    let v: Value = crate::httpcap::client().get(weather_api("search")).query(&[("name", name), ("count", "6"), ("language", "en")]).timeout(Duration::from_secs(10)).send().await.context("can't reach the weather service")?.json().await?;
    Ok(v["results"].as_array().into_iter().flatten().map(|p| {
        let label = [&p["name"], &p["admin1"], &p["country"]].iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ");
        json!({"name": p["name"], "label": label, "lat": p["latitude"], "lon": p["longitude"]})
    }).collect())
}

// ----------------------------------------------------------- reminders ---

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Reminder {
    pub id: u64,
    pub text: String,
    /// when to say it (unix time); without one it's part of the day's summary until it's ticked off
    pub at: Option<i64>,
    /// the bots it's for; none: all of them
    #[serde(default)]
    pub bots: Vec<String>,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Store {
    reminders: Vec<Reminder>,
    /// the day the summary was last given, as 2026-12-22
    greeted: String,
    /// special days already celebrated: the day and what it was
    #[serde(default)]
    partied: Vec<(String, String)>,
}

fn store_path() -> std::path::PathBuf {
    hub().config_path().with_file_name("deskbot_day.json")
}
/// Change what's stored, and write it down.
fn stored<T>(f: impl FnOnce(&mut Store) -> T) -> T {
    static S: Mutex<Option<crate::files::Kept<Store>>> = Mutex::new(None);
    crate::files::kept(&mut S.lock().unwrap(), &store_path(), join, f)
}
/// What was made while the file couldn't be read, added to what was in it.
fn join(s: &mut Store, new: Store) {
    for r in new.reminders {
        let id = s.reminders.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        s.reminders.push(Reminder { id, ..r });
    }
    s.reminders.sort_by_key(|r| r.at.unwrap_or(i64::MAX));
    if !new.greeted.is_empty() {
        s.greeted = new.greeted;
    }
    s.partied.extend(new.partied);
}

pub fn remind(text: &str, at: Option<i64>, bots: Vec<String>) -> String {
    let text: String = text.trim().chars().take(120).collect();
    stored(|s| {
        let id = s.reminders.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        s.reminders.push(Reminder { id, text: text.clone(), at, bots });
        s.reminders.sort_by_key(|r| r.at.unwrap_or(i64::MAX));
        s.reminders.truncate(50);
    });
    POKE.notify_one();
    match at.and_then(|t| Local.timestamp_opt(t, 0).earliest()) {
        Some(t) => format!("I'll remind you {}: {text}", day_and_time(t, Local::now())),
        None => format!("I'll keep it in mind: {text}"),
    }
}
/// Tick off the first reminder that fits, and celebrate. Returns what it was.
pub fn finish(fits: impl Fn(&Reminder) -> bool) -> Option<String> {
    let done = stored(|s| s.reminders.iter().position(&fits).map(|i| s.reminders.remove(i)))?;
    POKE.notify_one();
    crate::party::after("done", Duration::from_millis(700));
    Some(done.text)
}
/// Which bots it's for.
pub fn put_on(id: u64, bots: Vec<String>) {
    stored(|s| s.reminders.iter_mut().filter(|r| r.id == id).for_each(|r| r.bots = bots.clone()));
    POKE.notify_one();
}
pub fn forget(id: u64) {
    stored(|s| s.reminders.retain(|r| r.id != id));
    POKE.notify_one();
}

fn clock(t: DateTime<Local>) -> String {
    format!("{}:{:02}", t.hour(), t.minute())
}
fn day_and_time(t: DateTime<Local>, now: DateTime<Local>) -> String {
    match (t.date_naive() - now.date_naive()).num_days() {
        0 => format!("at {}", clock(t)),
        1 => format!("tomorrow at {}", clock(t)),
        2..=6 => format!("on {} at {}", t.format("%A"), clock(t)),
        _ => format!("on {} {} at {}", t.day(), t.format("%B"), clock(t)),
    }
}

/// A clock time said without a day: the next time it's that time. Without am or pm, the one in waking hours.
pub fn next_time(days: Option<i64>, h: u32, m: u32, half: Option<bool>, now: DateTime<Local>) -> Option<i64> {
    let hours: Vec<u32> = match half {
        Some(pm) => vec![h % 12 + if pm { 12 } else { 0 }],
        None if (1..=12).contains(&h) => vec![h % 12, h % 12 + 12],
        None => vec![h],
    };
    let at = |d: i64, h: u32| (now.date_naive() + chrono::Duration::days(d)).and_hms_opt(h, m, 0).and_then(|t| Local.from_local_datetime(&t).earliest());
    let days: Vec<i64> = days.map_or(vec![0, 1], |d| vec![d]);
    let fits = |t: &DateTime<Local>| *t > now && (half.is_some() || hours.len() == 1 || (7..22).contains(&t.hour()));
    days.iter().flat_map(|d| hours.iter().filter_map(|h| at(*d, *h)).collect::<Vec<_>>()).find(fits).map(|t| t.timestamp())
}

// ------------------------------------------------------- the day itself ---

#[derive(Default)]
struct Today {
    /// from the linked calendars, and together with your own
    linked: Vec<Event>,
    events: Vec<Event>,
    cal_error: String,
    weather: Option<Weather>,
    weather_error: String,
    /// for each calendar: how many events it has this week, or what's wrong
    cal_state: std::collections::BTreeMap<u64, Result<usize, String>>,
}
static TODAY: Mutex<Today> = Mutex::new(Today { linked: vec![], cal_state: std::collections::BTreeMap::new(), events: vec![], cal_error: String::new(), weather: None, weather_error: String::new() });
static POKE: tokio::sync::Notify = tokio::sync::Notify::const_new();
static AGAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// What each linked calendar said when it was last read, for the Calendar tab. It stays in memory.
static TEXTS: Mutex<std::collections::BTreeMap<u64, std::sync::Arc<String>>> = Mutex::new(std::collections::BTreeMap::new());

/// Every linked calendar's events for these days, by the calendar's id.
pub async fn linked(from: NaiveDate, to: NaiveDate) -> Vec<(u64, Vec<Event>)> {
    let at = |d: NaiveDate| Local.from_local_datetime(&d.and_hms_opt(0, 0, 0).unwrap_or_default()).earliest().map(|t| t.to_utc());
    let (Some(a), Some(b)) = (at(from), at(to)) else { return vec![] };
    let texts: Vec<_> = TEXTS.lock().unwrap().iter().map(|(k, v)| (*k, v.clone())).collect();
    let whole: HashSet<u64> = calendars().iter().filter(|c| c.party).map(|c| c.id).collect();
    tokio::task::spawn_blocking(move || {
        texts.into_iter().map(|(k, t)| {
            let mut e = events(&t, a, b);
            e.iter_mut().for_each(|e| e.party = whole.contains(&k));
            (k, e)
        }).collect()
    }).await.unwrap_or_default()
}
pub fn reminders() -> Vec<(u64, String, Option<i64>, Vec<String>)> {
    stored(|s| s.reminders.iter().map(|r| (r.id, r.text.clone(), r.at, r.bots.clone())).collect())
}
/// Something of your own changed: look again, without fetching anything.
pub fn again() {
    POKE.notify_one();
}

/// The settings changed: fetch everything again.
pub fn poke() {
    AGAIN.store(true, std::sync::atomic::Ordering::Relaxed);
    POKE.notify_one();
}

/// One of your calendars. The link is a secret: it's kept with the keys and never leaves this file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Cal {
    id: u64,
    /// google, outlook, icloud, proton, fastmail or other
    kind: String,
    name: String,
    url: String,
    /// celebrate everything in it
    #[serde(default)]
    party: bool,
}
const CAL_KINDS: [&str; 6] = ["google", "outlook", "icloud", "proton", "fastmail", "other"];

/// Which service a link is from.
fn kind_of(url: &str) -> &'static str {
    let u = url.to_lowercase();
    let has = |x: &str| u.contains(x);
    if has("calendar.google.com") { "google" } else if has("outlook.") || has("office365") { "outlook" } else if has("icloud.com") { "icloud" } else if has("proton.me") { "proton" } else if has("fastmail.com") { "fastmail" } else { "other" }
}

pub fn calendars() -> Vec<Cal> {
    if let Some(t) = hub().key("calendars") {
        return serde_json::from_str(&t).unwrap_or_default();
    }
    // before 0.8.2 there were two links without names
    ["calendar_url", "calendar_url2"].iter().filter_map(|k| hub().key(k)).enumerate().map(|(i, url)| Cal { id: i as u64 + 1, kind: kind_of(&url).into(), name: if i == 0 { "My calendar" } else { "Other calendar" }.into(), url, party: false }).collect()
}
fn keep_calendars(l: &[Cal]) -> Result<()> {
    hub().set_key("calendars", &serde_json::to_string(l)?)?;
    for k in ["calendar_url", "calendar_url2"] {
        hub().set_key(k, "")?;
    }
    poke();
    Ok(())
}
/// Read a calendar's link, and keep it if there's a calendar there. Returns what to say.
pub async fn add_calendar(kind: &str, name: &str, url: &str) -> Result<String> {
    let mut l = calendars();
    if l.len() >= 10 {
        bail!("ten calendars is the most: take one off first");
    }
    let url = tidy_link(url);
    if l.iter().any(|c| c.url == url) {
        bail!("that calendar is here already");
    }
    let text = fetch(&url).await?;
    let now = Utc::now();
    let n = tokio::task::spawn_blocking(move || events(&text, now, now + chrono::Duration::days(8)).len()).await?;
    let kind = if CAL_KINDS.contains(&kind) && kind != "other" { kind } else { kind_of(&url) };
    let name: String = name.trim().chars().take(40).collect();
    let name = if name.is_empty() { match kind { "google" => "Google Calendar", "outlook" => "Outlook", "icloud" => "iCloud", "proton" => "Proton Calendar", "fastmail" => "Fastmail", _ => "Calendar" }.to_string() } else { name };
    let id = l.iter().map(|c| c.id).max().unwrap_or(0) + 1;
    let said = format!("{name} is in: {}", match n { 0 => "nothing in the next week".to_string(), 1 => "1 event in the next week".into(), n => format!("{n} events in the next week") });
    l.push(Cal { id, kind: kind.into(), name, url, party: false });
    keep_calendars(&l)?;
    Ok(said)
}
pub fn change_calendar(id: u64, party: Option<bool>) -> Result<()> {
    let mut l = calendars();
    match party {
        Some(b) => l.iter_mut().filter(|c| c.id == id).for_each(|c| c.party = b),
        None => l.retain(|c| c.id != id),
    }
    keep_calendars(&l)
}
/// The link as it should have been copied: the calendar itself, not the web page about it.
fn tidy_link(url: &str) -> String {
    let u = url.trim().replacen("webcal://", "https://", 1);
    match u.strip_suffix(".html").filter(|_| kind_of(&u) == "outlook") {
        Some(b) => format!("{b}.ics"),
        None => u,
    }
}

pub fn state() -> Value {
    let (c, t, now) = (hub().cfg(), TODAY.lock().unwrap(), Local::now());
    json!({
        "place": c.day.place, "nudge": c.day.nudge, "morning": c.day.morning, "say": c.day.say, "rain": c.day.rain, "face": c.day.face,
        "wx": t.weather.as_ref().map(|w| {
            let mut m = w.message(&c.day.place, now);
            for (d, a) in m["days"].as_array_mut().into_iter().flatten().zip(&w.days) {
                d["low"] = json!(a.low);
                d["rain"] = json!(a.rain);
            }
            m
        }),
        "calendars": calendars().iter().map(|k| json!({"id": k.id, "kind": k.kind, "name": k.name, "party": k.party, "events": t.cal_state.get(&k.id).and_then(|s| s.as_ref().ok()), "error": t.cal_state.get(&k.id).and_then(|s| s.as_ref().err())})).collect::<Vec<_>>(),
        "cal_error": t.cal_error, "days": c.party.days,
        "weather": t.weather.as_ref().map(|w| format!("{}°, {}", w.now, sky(w.code))), "weather_error": t.weather_error,
        "events": t.events.iter().filter(|e| e.end > now).take(6).map(|e| json!({"title": e.title, "party": e.party || crate::party::special(&c.party, &e.title), "when": if e.all_day { "all day".into() } else { day_and_time(e.start, now) }})).collect::<Vec<_>>(),
        "reminders": stored(|s| s.reminders.iter().map(|r| json!({"id": r.id, "text": r.text, "when": r.at.and_then(|t| Local.timestamp_opt(t, 0).earliest()).map(|t| day_and_time(t, now))})).collect::<Vec<_>>()),
    })
}

fn soon(t: DateTime<Local>, now: DateTime<Local>) -> String {
    let m = ((t - now).num_seconds() as f64 / 60.0).ceil() as i64;
    match m {
        ..=0 => "now".into(),
        1..=90 => format!("in {m} min"),
        _ => clock(t),
    }
}

/// The page on the bot.
fn page(t: &Today, reminders: &[Reminder], set_up: bool, now: DateTime<Local>) -> Vec<Value> {
    let mut r = vec![];
    if let Some(w) = &t.weather {
        r.push(row(&now.format("%a %-d %B").to_string(), &format!("{}°, {}", w.now, sky(w.code)), &format!("{}° / {}°, rain {}%", w.high, w.low, w.rain), None, 0));
    }
    let today = now.date_naive();
    let next: Vec<&Event> = t.events.iter().filter(|e| !e.all_day && e.end > now && (e.start.date_naive() - today).num_days() <= 1).collect();
    for (i, e) in next.iter().take(2).enumerate() {
        let side = if e.start <= now { format!("until {}", clock(e.end)) } else if e.start.date_naive() > today { format!("tomorrow {}", clock(e.start)) } else { soon(e.start, now) };
        r.push(row(if e.start <= now { "Now" } else if i == 0 { "Next" } else { "Then" }, &e.title, &side, None, if e.start > now && e.start - now < chrono::Duration::minutes(15) { 2 } else { 0 }));
    }
    if next.is_empty() && set_up {
        r.push(row("Calendar", "Nothing more today", "", None, 0));
    }
    if let Some(e) = t.events.iter().find(|e| e.all_day && e.start <= now && e.end > now) {
        r.push(row("All day", &e.title, "", None, 0));
    }
    if let Some(m) = reminders.first() {
        let side = m.at.and_then(|t| Local.timestamp_opt(t, 0).earliest()).map(|t| if t.date_naive() == today { soon(t, now) } else { t.format("%a %-H:%M").to_string() });
        r.push(row(if reminders.len() > 1 { "Reminders" } else { "Reminder" }, &m.text, &side.unwrap_or_else(|| if reminders.len() > 1 { format!("+{} more", reminders.len() - 1) } else { String::new() }), None, 0));
    }
    if r.is_empty() {
        r.push(row("My day", "Set it up in the app", "", None, 0));
    }
    r
}

// ------------------------------------------------------ the briefing ---

/// What can be in the Morning Briefing, in the order it's read until it's changed.
pub const PARTS: [&str; 10] = ["greeting", "weather", "rain", "calendar", "special", "reminders", "deadlines", "alarms", "intercom", "line"];
/// How many things are named before the rest are only counted.
const NAMED: usize = 8;

/// The Morning Briefing: what's in it for the bots and for the Companion, and when it's given. (When you first sit down is
/// `DayCfg::morning`.)
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct BriefCfg {
    order: Vec<String>,
    bot: Vec<String>,
    desk: Vec<String>,
    /// of the calendar: "every" event, the "first" or only the "count"
    cal: String,
    line: String,
    /// at a set time, on weekdays
    timed: bool,
    at: String,
    /// out loud too (until it's chosen, as `DayCfg::say`)
    say: Option<bool>,
}
impl Default for BriefCfg {
    fn default() -> Self {
        let but = |no: &[&str]| PARTS.iter().filter(|p| !no.contains(p)).map(|p| p.to_string()).collect();
        Self { order: but(&[]), bot: but(&["alarms", "line"]), desk: but(&["alarms", "intercom", "line"]), cal: "every".into(), line: String::new(), timed: false, at: "07:30".into(), say: None }
    }
}
impl BriefCfg {
    /// The order it's in; one that a newer version has added goes at the end.
    fn order(&self) -> Vec<&str> {
        let mut l: Vec<&str> = vec![];
        for p in self.order.iter().map(String::as_str).filter(|p| PARTS.contains(p)).chain(PARTS) {
            if !l.contains(&p) {
                l.push(p);
            }
        }
        l
    }
    fn state(&self, say: bool) -> Value {
        json!({"order": self.order(), "bot": self.bot, "desk": self.desk, "cal": self.cal, "line": self.line, "timed": self.timed, "at": self.at, "say": self.say.unwrap_or(say)})
    }
}
/// Put a change from the app into the settings.
pub(crate) fn save_brief(day: &mut Value, change: &Value) -> Result<()> {
    if !day["brief"].is_object() {
        day["brief"] = json!({});
    }
    let to = &mut day["brief"];
    for k in ["order", "bot", "desk"] {
        if let Some(l) = change[k].as_array() {
            to[k] = json!(l.iter().filter_map(Value::as_str).filter(|p| PARTS.contains(p)).take(PARTS.len()).collect::<Vec<_>>());
        }
    }
    if let Some(c) = change["cal"].as_str() {
        if !["every", "first", "count"].contains(&c) {
            bail!("that isn't a way to read the calendar");
        }
        to["cal"] = json!(c);
    }
    if let Some(t) = change["line"].as_str() {
        to["line"] = json!(t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect::<String>());
    }
    if let Some(t) = change["at"].as_str() {
        let t = chrono::NaiveTime::parse_from_str(t, "%H:%M").map_err(|_| anyhow!("give the time as hours and minutes"))?;
        to["at"] = json!(t.format("%H:%M").to_string());
    }
    for k in ["timed", "say"] {
        if let Some(b) = change[k].as_bool() {
            to[k] = json!(b);
        }
    }
    Ok(())
}

/// What it's made from, beside the weather and the calendar.
#[derive(Default)]
struct Facts {
    name: String,
    /// there's a calendar to speak of
    calendar: bool,
    reminders: Vec<Reminder>,
    /// your own yearly days that are today
    days: Vec<String>,
    /// from your notes: due today, and before that
    due: Vec<String>,
    late: Vec<String>,
    alarm: Option<DateTime<Local>>,
    waiting: usize,
}
fn facts(now: DateTime<Local>) -> Facts {
    let today = now.date_naive();
    let (mut due, mut late) = (vec![], vec![]);
    for d in crate::notes::deadlines(today - chrono::Days::new(366), today + chrono::Days::new(1)).iter().filter(|d| d["off"] != true) {
        let to = if d["start"].as_str().unwrap_or("") < today.format("%Y-%m-%d").to_string().as_str() { &mut late } else { &mut due };
        to.push(d["title"].as_str().unwrap_or("").to_string());
    }
    Facts {
        name: crate::profiles::people().into_iter().find(|p| p.0 == crate::profiles::running()).map(|p| p.1).filter(|n| n != "Me").unwrap_or_default(),
        calendar: !calendars().is_empty() || !TODAY.lock().unwrap().events.is_empty(),
        reminders: stored(|s| s.reminders.clone()),
        days: hub().cfg().party.days.iter().filter(|x| falls_on(x, today)).map(|x| x.name.clone()).collect(),
        due,
        late,
        alarm: crate::agenda::next_alarm(now),
        waiting: crate::intercom::waiting(),
    }
}

fn and(l: &[String]) -> String {
    let (l, more) = if l.len() > NAMED { (&l[..NAMED], l.len() - NAMED) } else { (l, 0) };
    match l {
        [] => String::new(),
        [a] => a.clone(),
        _ if more > 0 => format!("{}, and {more} more", l.join(", ")),
        [a @ .., z] => format!("{} and {z}", a.join(", ")),
    }
}
fn count(n: usize) -> String {
    ["Nothing", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"].get(n).map_or_else(|| n.to_string(), |t| t.to_string())
}

/// The day in a few sentences, to read or hear: `parts` of it, in the chosen order. All of it is put together here.
fn summary(t: &Today, f: &Facts, c: &BriefCfg, parts: &[String], now: DateTime<Local>) -> String {
    let order: Vec<&str> = c.order().into_iter().filter(|p| parts.iter().any(|x| x == p)).collect();
    let mut s: Vec<String> = vec![];
    for (i, part) in order.iter().enumerate() {
        match *part {
            "greeting" => {
                let g = match now.hour() { 4..=11 => "Good morning", 12..=17 => "Good afternoon", _ => "Good evening" };
                s.push(if f.name.is_empty() { format!("{g}.") } else { format!("{g}, {}.", f.name) });
            }
            "weather" => {
                if let Some(w) = &t.weather {
                    // (said in one breath when they're next to each other)
                    let wet = if w.rain >= 40 && order.get(i + 1) == Some(&"rain") { format!(", with a {} percent chance of {}", w.rain, falls(w)) } else { String::new() };
                    s.push(format!("It's {} degrees {} {}, going up to {}{wet}.", w.now, link(w.code), sky(w.code), w.high));
                }
            }
            "rain" => {
                if let Some(w) = t.weather.as_ref().filter(|w| w.rain >= 40 && (i == 0 || order[i - 1] != "weather")) {
                    s.push(format!("There's a {} percent chance of {} today.", w.rain, falls(w)));
                }
            }
            "calendar" if f.calendar => {
                let today: Vec<&Event> = t.events.iter().filter(|e| !e.all_day && e.end > now && e.start.date_naive() == now.date_naive()).collect();
                let things = format!("{} thing{}", count(today.len()), if today.len() == 1 { "" } else { "s" });
                let at = |e: &Event| format!("{} at {}", e.title, clock(e.start));
                s.push(match (today.as_slice(), c.cal.as_str()) {
                    ([], _) => "Your calendar is clear for the rest of today.".into(),
                    (_, "count") => format!("{things} in your calendar today."),
                    ([e, _, ..], "first") => format!("{things} in your calendar. First is {}.", at(e)),
                    (l, _) => format!("{things} today: {}.", and(&l.iter().map(|e| at(e)).collect::<Vec<_>>())),
                });
            }
            "special" => {
                let mut l: Vec<String> = t.events.iter().filter(|e| e.all_day && e.start <= now && e.end > now).map(|e| e.title.clone()).collect();
                for d in &f.days {
                    if !l.contains(d) {
                        l.push(d.clone());
                    }
                }
                if !l.is_empty() {
                    s.push(format!("Today is {}.", and(&l)));
                }
            }
            "reminders" => {
                let due: Vec<String> = f.reminders.iter().filter(|r| r.at.is_none_or(|a| Local.timestamp_opt(a, 0).earliest().is_some_and(|t| t.date_naive() == now.date_naive()))).map(|r| r.text.clone()).collect();
                if !due.is_empty() {
                    s.push(format!("Don't forget: {}.", and(&due)));
                }
            }
            "deadlines" => {
                for (what, l) in [("Due today", &f.due), ("Overdue", &f.late)] {
                    if !l.is_empty() {
                        s.push(format!("{what}: {}.", and(l)));
                    }
                }
            }
            "alarms" => s.extend(f.alarm.map(|a| format!("Your next alarm is {}.", day_and_time(a, now)))),
            "intercom" if f.waiting > 0 => s.push(format!("{} Intercom message{} waiting.", count(f.waiting), if f.waiting == 1 { " is" } else { "s are" })),
            "line" if !c.line.is_empty() => s.push(if c.line.ends_with(['.', '!', '?', '…']) { c.line.clone() } else { format!("{}.", c.line) }),
            _ => {}
        }
    }
    s.join(" ")
}
fn falls(w: &Weather) -> &'static str {
    if picture(w.code, false) == 4 { "snow" } else { "rain" }
}

/// It as the bots and the Companion would give it now.
fn both(now: DateTime<Local>) -> (String, String) {
    let (f, c) = (facts(now), hub().cfg().day.brief.clone());
    let t = TODAY.lock().unwrap();
    (summary(&t, &f, &c, &c.bot, now), summary(&t, &f, &c, &c.desk, now))
}
/// The Morning Briefing as it's set, for the app.
pub(crate) fn settings(d: &crate::DayCfg) -> Value {
    json!({"morning": d.morning, "brief": d.brief.state(d.say)})
}
/// For the app's preview.
pub fn briefs() -> Value {
    let (bot, desk) = both(Local::now());
    let hello = summary(&Today::default(), &facts(Local::now()), &BriefCfg::default(), &["greeting".into()], Local::now());
    json!({"bot": bot, "desk": desk, "hello": hello})
}
/// Try it out loud on this bot or the Companion.
pub fn hear_brief(on: &str) -> Result<()> {
    let desk = crate::companions::is(on);
    let (bot, pc) = both(Local::now());
    let text = if desk { pc } else { bot };
    if text.is_empty() {
        bail!("nothing is ticked, so there's nothing to say");
    }
    if !desk && !hub().here(on) || desk && !hub().desk_here() {
        bail!("that one isn't connected");
    }
    if !desk && !crate::bots::live(on).is_some_and(|b| b.private) {
        bail!("that bot isn't allowed to show private things (Bots tab)");
    }
    if !hub().say_via(&[on.to_string()], &text, "ask") {
        bail!("it can't say that just now: a voice is needed first (Sound tab)");
    }
    Ok(())
}
/// Give it: on each bot and the Companion in their own words, and out loud on the first of them. Not on those kept quiet.
fn give_brief(now: DateTime<Local>) {
    let c = hub().cfg();
    let (bot, desk) = both(now);
    // (a good morning alone isn't worth saying)
    let only_hello = |parts: &[String]| {
        let hello: Vec<String> = parts.iter().filter(|p| *p == "greeting").cloned().collect();
        summary(&Today::default(), &Facts { name: facts(now).name, ..Facts::default() }, &c.day.brief, &hello, now)
    };
    let holds = |id: &str| crate::quiet::holds(id, "briefing");
    let bots: Vec<String> = if bot.is_empty() || bot == only_hello(&c.day.brief.bot) { vec![] } else { crate::bots::all().into_iter().filter(|b| b.private && hub().here(&b.id) && !holds(&b.id)).map(|b| b.id).collect() };
    let pc = hub().box_desk().filter(|id| !desk.is_empty() && desk != only_hello(&c.day.brief.desk) && !holds(id));
    if bots.is_empty() && pc.is_none() {
        return;
    }
    info!("my day: the briefing");
    // (while a meeting is on, it's kept for afterwards)
    if crate::meeting::hold(&[], if bots.is_empty() { &desk } else { &bot }) {
        return;
    }
    if pc.is_some() {
        crate::news::now(&[], crate::news::News::new("briefing", &now.format("%A").to_string(), desk.clone()));
    }
    crate::extras::tell_each(&bots, &bot, pc.is_some().then_some(desk.as_str()), "happy");
    if c.day.brief.say.unwrap_or(c.day.say) && !crate::studio::on() && !crate::meeting::hushed() {
        match hub().lead_id().filter(|id| bots.contains(id)).or(bots.first().cloned()) {
            Some(id) => hub().say_on(&[id], &bot),
            None => hub().say_on(&[crate::bots::DESK.to_string()], &desk),
        };
    }
}

/// Run a My Day button, or a question about the day asked out loud.
pub fn run(cmd: &str) -> Result<String> {
    if cmd == "summary" {
        // (each has its own: a question typed or asked on the PC gets the Companion's)
        let (bot, desk) = both(Local::now());
        let text = if crate::bots::asker().is_some_and(|a| crate::companions::is(&a)) { desk } else { bot };
        return Ok(if text.is_empty() { "The Morning Briefing has nothing in it: choose what under Organiser in the app".into() } else { text });
    }
    let (t, now) = (TODAY.lock().unwrap(), Local::now());
    let reminders = stored(|s| s.reminders.clone());
    let calendar = !calendars().is_empty() || !t.events.is_empty();
    Ok(match cmd {
        "next" => {
            if !calendar {
                bail!("add an event or link a calendar under Organiser, Calendar");
            }
            match t.events.iter().find(|e| !e.all_day && e.start > now) {
                Some(e) => format!("{} {}{}", e.title, day_and_time(e.start, now), if e.place.is_empty() || e.place.starts_with("http") { String::new() } else { format!(", {}", e.place) }),
                None => "Nothing coming up this week".into(),
            }
        }
        "weather" => {
            let w = t.weather.as_ref().ok_or_else(|| anyhow!("choose a place under Weather on the Integrations page"))?;
            format!("{} degrees {} {} now. {} to {} today, {} percent chance of rain", w.now, link(w.code), sky(w.code), w.low, w.high, w.rain)
        }
        "done" => {
            drop(t);
            match finish(|_| true) {
                Some(t) => format!("Done: {t}"),
                None => "Nothing to tick off".into(),
            }
        }
        "reminders" if reminders.is_empty() => "No reminders".into(),
        "reminders" => reminders.iter().map(|r| match r.at.and_then(|t| Local.timestamp_opt(t, 0).earliest()) { Some(t) => format!("- {} ({})", r.text, day_and_time(t, now)), None => format!("- {}", r.text) }).collect::<Vec<_>>().join("\n"),
        o => bail!("unknown My Day command {o}"),
    })
}

/// Is it this special day? The 29th of February is kept on the 28th when there isn't one.
pub fn falls_on(x: &crate::DayOf, d: NaiveDate) -> bool {
    x.month == d.month() && (x.day == d.day() || (x.month, x.day, d.day()) == (2, 29, 28) && NaiveDate::from_ymd_opt(d.year(), 2, 29).is_none())
}

/// Today's special events that haven't been celebrated: all-day ones, and others once they've begun.
fn specials(events: &[Event], p: &crate::PartyCfg, now: DateTime<Local>, date: &str, done: &[(String, String)]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    // your own list, every year
    for x in p.days.iter().filter(|x| falls_on(x, now.date_naive())) {
        if !out.contains(&x.name) && !done.iter().any(|k| k.0 == date && k.1 == x.name) {
            out.push(x.name.clone());
        }
    }
    for e in events.iter().filter(|e| e.end > now && (e.party || crate::party::special(p, &e.title))) {
        let begun = if e.all_day { e.start <= now } else { e.start <= now && now - e.start < chrono::Duration::minutes(30) };
        if begun && !out.contains(&e.title) && !done.iter().any(|d| d.0 == date && d.1 == e.title) {
            out.push(e.title.clone());
        }
    }
    out.truncate(3);
    out
}

fn extras_weather(w: Option<&Weather>, place: &str, now: DateTime<Local>) {
    crate::extras::keep("weather", w.map_or_else(|| json!({"t": "weather", "place": ""}), |w| w.message(place, now)));
}

pub async fn watch() {
    let (mut cal_at, mut sky_at): (Option<Instant>, Option<Instant>) = (None, None);
    let mut nudged: HashSet<(String, i64)> = HashSet::new();
    let (mut rain_told, mut was): (Option<Instant>, u8) = (None, 0);
    let mut here_since: Option<Instant> = None;
    let mut greeted: Option<Instant> = None;
    // the day it was put off by quiet hours, so that it comes after them even if that's past noon
    let mut put_off = String::new();
    loop {
        let c = hub().cfg();
        if AGAIN.swap(false, std::sync::atomic::Ordering::Relaxed) {
            (cal_at, sky_at) = (None, None);
        }
        let now = Local::now();
        // fetch what's due
        let l = calendars();
        if l.is_empty() {
            let mut t = TODAY.lock().unwrap();
            (t.linked, t.cal_error) = (vec![], String::new());
            TEXTS.lock().unwrap().clear();
            t.cal_state.clear();
        } else if cal_at.is_none_or(|t| t.elapsed() > Duration::from_secs(600)) {
            cal_at = Some(Instant::now());
            let (mut all, mut err, mut each) = (vec![], String::new(), std::collections::BTreeMap::new());
            for cal in &l {
                match fetch(&cal.url).await {
                    Ok(text) => {
                        let (from, to) = (now.to_utc() - chrono::Duration::hours(12), now.to_utc() + chrono::Duration::days(8));
                        let text = std::sync::Arc::new(text);
                        TEXTS.lock().unwrap().insert(cal.id, text.clone());
                        let mut got = tokio::task::spawn_blocking(move || events(&text, from, to)).await.unwrap_or_default();
                        got.iter_mut().for_each(|e| e.party = cal.party);
                        each.insert(cal.id, Ok(got.len()));
                        all.extend(got);
                    }
                    Err(e) => {
                        err = e.to_string();
                        each.insert(cal.id, Err(format!("{e}")));
                    }
                }
            }
            all.sort_by(|a, b| (a.start, &a.title).cmp(&(b.start, &b.title)));
            all.dedup();
            TEXTS.lock().unwrap().retain(|k, _| l.iter().any(|c| c.id == *k));
            let mut t = TODAY.lock().unwrap();
            t.cal_state = each;
            // a bad moment on the network doesn't empty the day
            if err.is_empty() || !all.is_empty() {
                t.linked = all;
            }
            if t.cal_error != err {
                info!("my day: calendar {}", if err.is_empty() { "read".to_string() } else { err.clone() });
                t.cal_error = err;
            }
        }
        {
            let d = now.date_naive();
            let mut t = TODAY.lock().unwrap();
            t.events = t.linked.iter().cloned().chain(crate::agenda::events(d, d + chrono::Days::new(8))).collect();
            t.events.sort_by(|a, b| (a.start, &a.title).cmp(&(b.start, &b.title)));
        }
        if c.day.place.is_empty() {
            TODAY.lock().unwrap().weather = None;
        } else if sky_at.is_none_or(|t| t.elapsed() > Duration::from_secs(if c.day.rain { 900 } else { 1800 })) {
            sky_at = Some(Instant::now());
            let w = weather(c.day.lat, c.day.lon).await;
            let mut t = TODAY.lock().unwrap();
            match w {
                Ok(w) => (t.weather, t.weather_error) = (Some(w), String::new()),
                Err(e) => t.weather_error = e.to_string(),
            }
        }
        let w = TODAY.lock().unwrap().weather.clone();
        extras_weather(w.as_ref(), &c.day.place, now);
        let about = hub().bots() != 0 && crate::pc_idle_secs().is_none_or(|s| s < 600);
        if let Some(w) = w.filter(|_| about) {
            // rain on its way, once each time
            if let Some((t, kind)) = w.turns(now.timestamp()).filter(|_| c.day.rain && !w.wet()) {
                let mins = (t - now.timestamp() + 59) / 60;
                let dry = w.quarters.iter().find(|q| q.0 + 900 > now.timestamp()).is_some_and(|q| q.1 == 0);
                if dry && mins <= 35 && rain_told.is_none_or(|t| t.elapsed() > Duration::from_secs(5400)) {
                    rain_told = Some(Instant::now());
                    let text = format!("{} in about {} minutes", if kind == 4 { "Snow" } else { "Rain" }, ((mins + 2) / 5 * 5).max(5));
                    crate::news::tell(&[], crate::news::News::new("weather", if kind == 4 { "SNOW ON THE WAY" } else { "RAIN ON THE WAY" }, text.clone()));
                    tell(&text, "sad", false);
                    if c.day.say && !crate::studio::on() && !crate::meeting::hushed() {
                        hub().say(&text);
                    }
                }
            }
            // the face joins in when it changes, and every so often
            let k = picture(w.code, w.night);
            let since = PLAYED.lock().unwrap().map_or(u64::MAX, |t| t.elapsed().as_secs());
            if c.day.face && (k != was && since > 60 || since > 900) {
                was = k;
                play_sky(false);
            }
        }
        // reminders that are due
        let due: Vec<Reminder> = stored(|s| {
            let (d, keep) = std::mem::take(&mut s.reminders).into_iter().partition(|r: &Reminder| r.at.is_some_and(|t| t <= now.timestamp()));
            s.reminders = keep;
            d
        });
        for r in due {
            let text = format!("Reminder: {}", r.text);
            let on = crate::bots::dest("remind", &r.bots);
            crate::news::tell(&on, crate::news::News::new("reminder", "REMINDER", r.text.clone()));
            crate::extras::tell_on(&on, &text, "wow", false);
            if c.day.say && !crate::studio::on() && !crate::meeting::hushed() {
                hub().say_on(&on, &text);
            }
        }
        // what's about to start
        if c.day.nudge > 0 {
            let near: Vec<Event> = TODAY.lock().unwrap().events.iter().filter(|e| e.own == 0 && !e.all_day && e.start > now && e.start - now <= chrono::Duration::minutes(c.day.nudge as i64)).cloned().collect();
            for e in near {
                if nudged.insert((e.title.clone(), e.start.timestamp())) {
                    let on = crate::bots::dest("remind", &[]);
                    crate::news::urgent(&on, crate::news::News::new("event", "COMING UP", crate::news::two_lines(&format!("{}\n{}", e.title, soon(e.start, now)))));
                    crate::extras::tell_urgent_on(&on, &format!("{} {}", e.title, soon(e.start, now)), "wow", "");
                }
            }
            nudged.retain(|(_, t)| *t > now.timestamp() - 3600);
        }
        // the page
        let reminders = stored(|s| s.reminders.clone());
        let known = crate::bots::ids();
        for bot in known.iter().map(String::as_str).chain([crate::bots::DESK]) {
            let mine: Vec<Reminder> = reminders.iter().filter(|r| bot == crate::bots::DESK || crate::bots::is_for(&r.bots, bot, &known)).cloned().collect();
            let rows = { let t = TODAY.lock().unwrap(); page(&t, &mine, !l.is_empty() || !t.events.is_empty(), now) };
            crate::extras::board_on(bot, "day", "Daily Planner", rows);
        }
        // the first time you're here each morning
        let here = crate::pc_idle_secs().is_some_and(|s| s < 60) && hub().bots() != 0;
        here_since = if here { here_since.or(Some(Instant::now())) } else { None };
        let date = now.format("%Y-%m-%d").to_string();
        let set = c.day.brief.timed.then(|| chrono::NaiveTime::parse_from_str(&c.day.brief.at, "%H:%M").ok()).flatten().is_some_and(|at| {
            let late = now.time().signed_duration_since(at).num_minutes();
            now.weekday().num_days_from_monday() < 5 && (0..30).contains(&late) && now.time() >= at
        });
        let settled = here_since.is_some_and(|t| t.elapsed() > Duration::from_secs(8));
        let first = c.day.morning && settled && (5..12).contains(&now.hour());
        if (set && hub().bots() != 0 || first || settled && put_off == date) && stored(|s| s.greeted != date) {
            if crate::quiet::everywhere("briefing") {
                put_off = date.clone();
            } else {
                stored(|s| s.greeted = date);
                greeted = Some(Instant::now());
                give_brief(now);
            }
        }
        // a birthday or another special day: once each, when you're here (and not on top of the summary)
        if crate::party::choice(&c.party, "special").is_some() && now.hour() >= 6 && here_since.is_some_and(|t| t.elapsed() > Duration::from_secs(8)) && greeted.is_none_or(|t| t.elapsed() > Duration::from_secs(40)) {
            let date = now.format("%Y-%m-%d").to_string();
            let done = stored(|s| s.partied.clone());
            let today = specials(&TODAY.lock().unwrap().events, &c.party, now, &date, &done);
            if !today.is_empty() {
                stored(|s| {
                    s.partied.retain(|p| p.0 == date);
                    s.partied.extend(today.iter().map(|t| (date.clone(), t.clone())));
                });
                let text = format!("Today: {}!", today.join(" and "));
                crate::news::tell(&[], crate::news::News::new("party", "TODAY", format!("{}!", today.join(" and "))));
                let heard = crate::party::first("special").await;
                let tell = if heard { crate::extras::tell_quietly } else { tell };
                tell(&text, "love", false);
                if c.day.say && !crate::studio::on() && !crate::meeting::hushed() {
                    hub().say(&text);
                }
            }
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(10)) => {}
            _ = POKE.notified() => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn where_a_link_leads_is_checked_too() {
        for no in ["http://cal.example.com/a.ics", "https://192.168.1.5/a.ics", "https://localhost/a.ics", "https://nas.local/a.ics"] {
            assert!(may_read(no).is_err(), "{no}");
        }
        assert!(may_read("https://cal.example.com/a.ics").is_ok());
        // a stand-in that sends on: /on to /good, /bad to /secret, /round to itself
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let asked = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let seen = asked.clone();
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            for s in l.incoming() {
                let (Ok(mut s), mut b) = (s, [0u8; 2000]) else { return };
                let n = s.read(&mut b).unwrap_or(0);
                let path = String::from_utf8_lossy(&b[..n]).split(' ').nth(1).unwrap_or("").to_string();
                let to = match path.as_str() {
                    "/on" => "/good",
                    "/bad" => "/secret",
                    "/round" => "/round",
                    _ => "",
                };
                seen.lock().unwrap().push(path);
                let r = if to.is_empty() { "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi".to_string() } else { format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n") };
                let _ = s.write_all(r.as_bytes());
            }
        });
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let c = reader(|u| if u.contains("secret") { Err(anyhow!("no")) } else { Ok(()) });
        let get = |p: &str| rt.block_on(c.get(format!("{at}{p}")).send());
        assert!(get("/on").unwrap().status().is_success());
        assert!(get("/bad").unwrap_err().is_redirect());
        assert!(get("/round").unwrap_err().is_redirect());
        assert!(!asked.lock().unwrap().iter().any(|p| p == "/secret"));
    }
    const ICS: &str = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART;TZID=GMT Standard Time:20261207T093000\r\nDTEND;TZID=GMT Standard Time:20261207T094500\r\nRRULE:FREQ=WEEKLY;BYDAY=MO,TU,WE;UNTIL=20270101\r\nEXDATE;TZID=GMT Standard Time:20261223T093000\r\nSUMMARY:Stand-up\\, team\r\nBEGIN:VALARM\r\nTRIGGER:-PT10M\r\nSUMMARY:not this\r\nEND:VALARM\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID;TZID=GMT Standard Time:20261222T093000\r\nDTSTART;TZID=GMT Standard Time:20261222T110000\r\nDTEND;TZID=GMT Standard Time:20261222T111500\r\nSUMMARY:Stand-up (moved)\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:b\r\nDTSTART;VALUE=DATE:20261222\r\nDTEND;VALUE=DATE:20261223\r\nSUMMARY:Mum's\r\n  birthday\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:c\r\nDTSTART:20261222T140000Z\r\nDURATION:PT1H30M\r\nSUMMARY:Review\r\nLOCATION:Room 2\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:d\r\nDTSTART:20261222T150000Z\r\nSTATUS:CANCELLED\r\nSUMMARY:Off\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    fn utc(d: u32, h: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, d, h, 0, 0).unwrap()
    }
    #[test]
    fn calendar_is_read() {
        let e = events(ICS, utc(21, 0), utc(24, 0));
        let l: Vec<String> = e.iter().map(|e| format!("{} {}", e.start.to_utc().format("%d %H:%M"), e.title)).collect();
        assert_eq!(l, ["21 09:30 Stand-up, team", "22 00:00 Mum's birthday", "22 11:00 Stand-up (moved)", "22 14:00 Review"], "Wednesday's is skipped, Tuesday's has moved");
        assert_eq!((e[3].end - e[3].start).num_minutes(), 90);
        assert!(events(ICS, utc(21, 0) + chrono::Duration::days(20), utc(24, 0) + chrono::Duration::days(30)).is_empty(), "it stops at the end of the year");
    }
    #[test]
    fn links_as_they_should_be() {
        assert_eq!(tidy_link(" webcal://p01-caldav.icloud.com/published/2/abc "), "https://p01-caldav.icloud.com/published/2/abc");
        assert_eq!(tidy_link("https://outlook.live.com/owa/calendar/a/b/calendar.html"), "https://outlook.live.com/owa/calendar/a/b/calendar.ics");
        for (u, k) in [("https://calendar.google.com/calendar/ical/x/private-1/basic.ics", "google"), ("https://outlook.office365.com/owa/calendar/a/calendar.ics", "outlook"), ("https://p01-caldav.icloud.com/published/2/abc", "icloud"), ("https://calendar.proton.me/api/calendar/v1/url/a", "proton"), ("https://user.fm/calendar/v1-abc/x.ics", "other")] {
            assert_eq!(kind_of(u), k);
        }
    }
    #[test]
    fn special_days() {
        let now = Local.with_ymd_and_hms(2026, 12, 22, 14, 10, 0).unwrap();
        let ev = events(ICS, utc(22, 0), utc(23, 0));
        let mut p = crate::PartyCfg::default();
        assert_eq!(specials(&ev, &p, now, "2026-12-22", &[]), ["Mum's birthday"]);
        assert!(specials(&ev, &p, now, "2026-12-22", &[("2026-12-22".into(), "Mum's birthday".into())]).is_empty(), "once");
        // your own, every year
        let mut own = p.clone();
        own.days = vec![crate::DayOf { name: "Sam's birthday".into(), month: 12, day: 22 }, crate::DayOf { name: "Leap".into(), month: 2, day: 29 }];
        assert_eq!(specials(&ev, &own, now, "2026-12-22", &[]), ["Sam's birthday", "Mum's birthday"]);
        let feb = |y, d| Local.with_ymd_and_hms(y, 2, d, 9, 0, 0).unwrap();
        assert_eq!((specials(&[], &own, feb(2027, 28), "x", &[]).len(), specials(&[], &own, feb(2028, 28), "x", &[]).len(), specials(&[], &own, feb(2028, 29), "x", &[]).len()), (1, 0, 1));
        // one chosen by name, when it begins
        p.events.push("Review".into());
        assert_eq!(specials(&ev, &p, now, "2026-12-22", &[]).len(), 2);
        assert_eq!(specials(&ev, &p, now - chrono::Duration::minutes(20), "2026-12-22", &[]), ["Mum's birthday"]);
    }
    #[test]
    fn page_and_summary() {
        let now = Local.with_ymd_and_hms(2026, 12, 22, 9, 0, 0).unwrap();
        let t = Today { events: events(ICS, utc(21, 0), utc(24, 0)), weather: Some(Weather { now: 6, code: 3, high: 9, low: 2, rain: 60, night: false, days: vec![], quarters: vec![] }), ..Default::default() };
        let r = [Reminder { id: 1, text: "post the parcel".into(), at: None, bots: vec![] }];
        let f = Facts { name: "Sam".into(), calendar: true, reminders: r.to_vec(), due: vec!["Tax return".into()], late: vec!["Library books".into()], waiting: 1, ..Facts::default() };
        let p = page(&t, &r, true, now);
        assert_eq!(p.iter().map(|x| x["v"].as_str().unwrap()).collect::<Vec<_>>(), ["6°, cloudy", "Stand-up (moved)", "Review", "Mum's birthday", "post the parcel"]);
let mut c = BriefCfg::default();
        assert_eq!(summary(&t, &f, &c, &c.bot, now), "Good morning, Sam. It's 6 degrees and cloudy, going up to 9, with a 60 percent chance of rain. Two things today: Stand-up (moved) at 11:00 and Review at 14:00. Today is Mum's birthday. Don't forget: post the parcel. Due today: Tax return. Overdue: Library books. One Intercom message is waiting.");
        assert!(!summary(&t, &f, &c, &c.desk, now).contains("Intercom"));
        // in another order, and less of it
        c.order = ["line", "rain", "calendar", "weather"].map(String::from).to_vec();
        (c.line, c.cal) = ("Take your tablets".into(), "first".into());
        let parts = ["weather", "rain", "calendar", "line"].map(String::from);
        assert_eq!(summary(&t, &f, &c, &parts, now), "Take your tablets. There's a 60 percent chance of rain today. Two things in your calendar. First is Stand-up (moved) at 11:00. It's 6 degrees and cloudy, going up to 9.");
        c.cal = "count".into();
        assert_eq!(summary(&t, &f, &c, &["calendar".into()], now), "Two things in your calendar today.");
        assert_eq!(c.order().len(), PARTS.len(), "what isn't in a saved order comes after it");
        // nothing to say about the rest
        assert_eq!(summary(&Today::default(), &Facts::default(), &c, &PARTS.map(String::from), now), "Take your tablets. Good morning.");
    }
    #[test]
    fn the_weather_page() {
        let now = Local.with_ymd_and_hms(2026, 12, 22, 12, 5, 0).unwrap();
        let t0 = now.timestamp() - 300; // 12:00
        let at = |wet: &[usize]| {
            let time: Vec<i64> = (0..96).map(|i| t0 + i * 900).collect();
            let mm: Vec<f64> = (0..96).map(|i| if wet.contains(&i) { 0.3 } else { 0.0 }).collect();
            json!({"utc_offset_seconds": 0, "current": {"temperature_2m": 6.4, "weather_code": if wet.contains(&1) { 61 } else { 3 }, "is_day": 1},
                "daily": {"time": [1797897600, 1797984000, 1798070400], "weather_code": [61, 73, 0], "temperature_2m_max": [9.2, 1.6, 4.0], "temperature_2m_min": [2.1, -3.2, 0.0], "precipitation_probability_max": [60, 80, 0]},
                "minutely_15": {"time": time, "precipitation": mm, "weather_code": vec![61; 96]}})
        };
        // each figure is for the quarter of an hour before its time: number 1 is 12:00 to 12:15
        let w = read_weather(&at(&[1, 2, 4, 5])).unwrap();
        assert_eq!(w.text(now), "Light rain, dry by 13:15");
        let m = w.message("Leeds, England", now);
        assert_eq!((m["place"].as_str(), m["k"].as_u64(), m["days"][0]["n"].as_str(), m["days"][0]["k"].as_u64(), m["days"][1]["k"].as_u64()), (Some("Leeds"), Some(3), Some("Wed"), Some(4), Some(0)));
        let w = read_weather(&at(&[3, 4])).unwrap();
        assert_eq!((w.text(now).as_str(), w.turns(now.timestamp())), ("Cloudy, rain from 12:30", Some((t0 + 1800, 3))));
        assert_eq!(read_weather(&at(&[])).unwrap().text(now), "Cloudy");
        assert_eq!(read_weather(&at(&(0..96).collect::<Vec<_>>())).unwrap().text(now), "Light rain");
    }
    #[test]
    fn times_without_a_day() {
        let now = Local.with_ymd_and_hms(2026, 12, 22, 14, 0, 0).unwrap();
        let at = |d, h, m, half| next_time(d, h, m, half, now).map(|t| Local.timestamp_opt(t, 0).unwrap().format("%d %H:%M").to_string());
        assert_eq!(at(None, 5, 0, None).as_deref(), Some("22 17:00"));
        assert_eq!(at(None, 9, 30, None).as_deref(), Some("22 21:30"));
        assert_eq!(at(None, 9, 0, Some(false)).as_deref(), Some("23 09:00"));
        assert_eq!(at(Some(1), 9, 0, None).as_deref(), Some("23 09:00"));
        assert_eq!(at(None, 13, 0, None).as_deref(), Some("23 13:00"));
    }
}
