//! Usage for each AI platform, kept separately so switching platforms loses nothing.
//!
//! - Plan limits (5-hour and weekly, percent used and reset time): from Claude Code and Codex when
//!   signed in with a Claude or ChatGPT plan. They cover everything on that plan, not just the bot.
//! - A limit that one model has to itself (Fable's, on Claude's bigger plans). Claude Code gives it by a code, not a name:
//!   whose it is comes from an answer that model gave, or from Claude Code's own list.
//! - API rate limits (tokens and requests left, and when they reset): from the API's reply headers
//!   when an API key is used.
//! - Tokens the bot itself used, counted per question.
//! - Questions answered (`add_ask`), for the AIs that say nothing about limits: when, and nothing else.
//!
//! Kept in `deskbot_usage.json` next to the config, so a restart doesn't lose the week.

use std::{collections::BTreeMap, sync::Mutex};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const PLATFORMS: [&str; 4] = ["claude", "chatgpt", "gemini", "grok"];
/// Only shown, and only counted, while Local AI is switched on.
pub const LOCAL: &str = "ollama";
static LOCAL_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Local AI was switched on or off: its line on the Usage page comes or goes.
pub fn show_local(on: bool) {
    if LOCAL_ON.swap(on, std::sync::atomic::Ordering::Relaxed) != on {
        changed();
    }
}
/// One this file keeps figures for.
pub fn known(platform: &str) -> bool {
    PLATFORMS.contains(&platform) || platform == LOCAL
}
const KEEP_S: i64 = 8 * 24 * 3600;

#[derive(Default, Serialize, Deserialize, Clone)]
struct Plat {
    /// "five_hour" / "seven_day" / "month" -> (percent used, resets at, when it was reported), unix seconds
    #[serde(default)]
    windows: BTreeMap<String, (f64, i64, i64)>,
    /// (when, input tokens, output tokens) for each question the bot asked
    #[serde(default)]
    tokens: Vec<(i64, u64, u64)>,
    /// when it answered something DeskBudai asked
    #[serde(default)]
    asks: Vec<i64>,
    /// the last connection test that worked: when, and which way in it was ("cli" or "api")
    #[serde(default)]
    tested: Option<(i64, String)>,
    /// the latest API rate limits
    #[serde(default)]
    limits: Option<Limits>,
    /// the plan the sign-in is on ("Pro", "Max 20x", "Plus"...), and when it was found
    #[serde(default)]
    plan: Option<(String, i64)>,
    /// limits some models have to themselves, by Claude's code for each
    #[serde(default)]
    scopes: BTreeMap<String, Scope>,
    /// whose they are, once known: code -> "Fable"
    #[serde(default)]
    scope_names: BTreeMap<String, String>,
    /// the tool says Pro, but Fable's own limit has been used, which Pro hasn't got: the plan has changed since signing in
    #[serde(default)]
    outgrown: bool,
}

#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Scope {
    pub pct: f64,
    pub resets_at: i64,
    pub at: i64,
    /// nothing more fits, whatever the percentage
    pub full: bool,
}
impl Plat {
    /// Whose limit it is. With just one, it's Fable's: the only model with its own on today's plans.
    fn whose(&self, id: &str) -> Option<&str> {
        self.scope_names.get(id).map(String::as_str).or((self.scopes.len() == 1).then_some("Fable"))
    }
    /// The claim that the plan is Pro doesn't fit with Fable's own limit being used. (Only once it's known to be Fable's.)
    fn doubt(&mut self) {
        self.outgrown |= self.plan.as_ref().is_some_and(|p| p.0 == "Pro") && self.scopes.iter().any(|(id, s)| s.pct > 0.0 && self.scope_names.get(id).is_some_and(|n| n.starts_with("Fable")));
    }
    fn said(&mut self, label: &str, t: i64) {
        match &mut self.plan {
            // ("Max" doesn't say which: what's known already may)
            Some((old, at)) if *old == label || old.strip_prefix(label).is_some_and(|r| r.starts_with(' ')) => *at = t,
            p => {
                // (what's left of the plan there was before says nothing about this one)
                if p.replace((label.to_string(), t)).is_some() {
                    self.scopes.clear();
                }
                self.outgrown = false;
            }
        }
    }
}

#[derive(Default, Serialize, Deserialize, Clone)]
struct Limits {
    tokens_limit: Option<u64>,
    tokens_left: Option<u64>,
    tokens_reset: Option<i64>,
    requests_limit: Option<u64>,
    requests_left: Option<u64>,
    requests_reset: Option<i64>,
    at: i64,
}

static STORE: Mutex<Option<BTreeMap<String, Plat>>> = Mutex::new(None);

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn path() -> std::path::PathBuf {
    crate::app::hub().config_path().with_file_name("deskbot_usage.json")
}

/// Run `f` on the store (read from disk the first time), then save it and tell the app and bot.
fn with<R>(save: bool, f: impl FnOnce(&mut BTreeMap<String, Plat>) -> R) -> R {
    let mut g = STORE.lock().unwrap();
    let store = g.get_or_insert_with(|| crate::files::load(&path()).unwrap_or_default());
    let r = f(store);
    if save {
        let cut = now() - KEEP_S;
        for p in store.values_mut() {
            p.tokens.retain(|(t, _, _)| *t >= cut);
            p.asks.retain(|t| *t >= cut);
        }
        if let Ok(text) = serde_json::to_string(store) {
            let tmp = path().with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, path());
            }
        }
    }
    r
}

fn changed() {
    crate::usage_changed();
    crate::app::hub().event(json!({"k": "usage"}));
}

/// A plan window from Claude Code or Codex.
pub fn set_window(platform: &str, window: &str, pct: f64, resets_at: i64) {
    if !pct.is_finite() || !PLATFORMS.contains(&platform) {
        return;
    }
    let was = with(true, |s| s.entry(platform.into()).or_default().windows.insert(window.into(), (pct.clamp(0.0, 100.0), resets_at, now())));
    nearly(platform, window, was, pct, resets_at);
    changed();
}

/// Nearly used up: said once, as it gets there. (Nothing is said by what was so already when the app started.)
const NEARLY: f64 = 90.0;
fn crossed(was: Option<(f64, i64, i64)>, pct: f64, resets_at: i64) -> bool {
    // (a window that has started again counts from nought)
    let before = was.filter(|w| (w.1 - resets_at).abs() < 600).map_or(0.0, |w| w.0);
    pct >= NEARLY && before < NEARLY
}
fn nearly(platform: &str, window: &str, was: Option<(f64, i64, i64)>, pct: f64, resets_at: i64) {
    if !crossed(was, pct, resets_at) {
        return;
    }
    let name = match platform { "claude" => "CLAUDE", "chatgpt" => "CHATGPT", "gemini" => "GEMINI", _ => "GROK" };
    let which = match window { "five_hour" => "5-hour limit", "seven_day" => "weekly limit", _ => "limit" };
    let back = chrono::TimeZone::timestamp_opt(&chrono::Local, resets_at, 0).earliest().filter(|_| resets_at > now());
    let back = back.map_or(String::new(), |t| t.format(if t.date_naive() == chrono::Local::now().date_naive() { "\nResets at %-H:%M" } else { "\nResets on %A at %-H:%M" }).to_string());
    crate::news::extra(crate::news::News::new("limit", &format!("{name} LIMIT"), format!("{}% of your {which} is used{back}", pct.min(100.0).round())));
}

/// All of a plan's windows at once: any it no longer has (a free ChatGPT account has only a monthly one) go.
pub fn set_windows(platform: &str, l: &[(&str, f64, i64)]) {
    if l.is_empty() || !PLATFORMS.contains(&platform) || l.iter().any(|w| !w.1.is_finite()) {
        return;
    }
    let t = now();
    let new: BTreeMap<_, _> = l.iter().map(|(w, pct, reset)| (w.to_string(), (pct.clamp(0.0, 100.0), *reset, t))).collect();
    let was = with(true, |s| std::mem::replace(&mut s.entry(platform.into()).or_default().windows, new));
    for (w, pct, reset) in l {
        nearly(platform, w, was.get(*w).copied(), *pct, *reset);
    }
    changed();
}

/// The limits some models have to themselves, from one answer: all there are, so any other goes. `whose`: the code of the one
/// that answer counted toward, and the model that gave it.
pub fn set_scopes(platform: &str, l: BTreeMap<String, Scope>, whose: Option<(String, String)>) {
    if !PLATFORMS.contains(&platform) {
        return;
    }
    with(true, |s| {
        let p = s.entry(platform.into()).or_default();
        p.scopes = l;
        p.scope_names.extend(whose);
        p.doubt();
    });
    changed();
}
/// Is there one whose model isn't known for sure?
pub fn unnamed(platform: &str) -> bool {
    with(false, |s| s.get(platform).is_some_and(|p| p.scopes.keys().any(|id| !p.scope_names.contains_key(id))))
}
/// The tool's own list of the models with a limit of their own. It has no codes, so it only helps when there's one of each.
pub fn name_scope(platform: &str, names: &[String]) {
    let [name] = names else { return };
    with(true, |s| {
        if let Some(p) = s.get_mut(platform).filter(|p| p.scopes.len() == 1) {
            let id = p.scopes.keys().next().cloned().unwrap_or_default();
            p.scope_names.insert(id, name.chars().take(24).collect());
            p.doubt();
        }
    });
    changed();
}

/// This AI has answered a question ("claude", "chatgpt", "gemini", "grok" or "ollama"). Only the time is kept.
pub fn add_ask(platform: &str) {
    if !known(platform) {
        return;
    }
    with(true, |s| s.entry(platform.into()).or_default().asks.push(now()));
    changed();
}

/// How a connection test went. Only one that worked is remembered.
pub fn set_tested(platform: &str, via: Option<&str>) {
    if known(platform) {
        with(true, |s| s.entry(platform.into()).or_default().tested = via.map(|v| (now(), v.to_string())));
    }
}
/// When this connection was last tested and worked.
pub fn tested(platform: &str, via: &str) -> Option<i64> {
    with(false, |s| s.get(platform).and_then(|p| p.tested.as_ref()).filter(|t| t.1 == via).map(|t| t.0))
}

/// Google's day for its daily limits: the midnight in California before `t`, and the next one.
fn google_day(t: i64) -> (i64, i64) {
    use chrono::{Days, NaiveTime, TimeZone};
    let tz = chrono_tz::America::Los_Angeles;
    let Some(day) = tz.timestamp_opt(t, 0).single().map(|d| d.date_naive()) else { return (t, t) };
    let at = |d: chrono::NaiveDate| tz.from_local_datetime(&d.and_time(NaiveTime::MIN)).earliest().map_or(t, |x| x.timestamp());
    (at(day), day.checked_add_days(Days::new(1)).map_or(t, at))
}

/// How many times it answered since `from`. (Before asks were counted, each question's tokens were.)
fn asks_since(p: &Plat, from: i64) -> usize {
    p.asks.iter().filter(|w| **w >= from).count().max(p.tokens.iter().filter(|w| w.0 >= from).count())
}

/// When the newest plan figure for a platform arrived.
pub fn newest(platform: &str) -> Option<i64> {
    with(false, |s| s.get(platform).and_then(|p| p.windows.values().map(|w| w.2).max()))
}

/// A plan name, tidied from whatever the tool calls it ("max", "default_claude_max_20x", "plus").
pub fn plan_label(raw: &str) -> Option<String> {
    // whole words only, so "pro" doesn't match "project"
    let r = raw.to_lowercase();
    if r == "go" {
        return Some("Go".into());
    }
    let words: Vec<&str> = r.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let has = |w: &str| words.contains(&w);
    Some(
        if has("max") && has("20x") {
            "Max 20x"
        } else if has("max") && has("5x") {
            "Max 5x"
        } else if has("max") {
            "Max"
        } else if has("ultra") {
            "Ultra"
        } else if has("enterprise") {
            "Enterprise"
        } else if has("team") {
            "Team"
        } else if has("business") {
            "Business"
        } else if has("plus") {
            "Plus"
        } else if has("pro") {
            "Pro"
        } else if has("free") {
            "Free"
        } else {
            return None;
        }
        .to_string(),
    )
}

/// The plan a sign-in is on, as found by the platform's tool.
pub fn set_plan(platform: &str, label: &str) {
    if !PLATFORMS.contains(&platform) {
        return;
    }
    let before = with(false, |s| s.get(platform).and_then(|p| p.plan.clone())).map(|p| p.0);
    with(true, |s| s.entry(platform.into()).or_default().said(label, now()));
    if before != with(false, |s| s.get(platform).and_then(|p| p.plan.clone())).map(|p| p.0) {
        changed();
    }
}
/// Signed out, or the sign-in isn't a plan's: an old plan isn't shown.
pub fn forget_plan(platform: &str) {
    if with(false, |s| s.get(platform).is_some_and(|p| p.plan.is_some())) {
        with(true, |s| {
            if let Some(p) = s.get_mut(platform) {
                (p.plan, p.outgrown) = (None, false);
                p.scopes.clear();
            }
        });
        changed();
    }
}

/// The plan found for a platform; none if what the tool says can't be right.
pub fn plan(platform: &str) -> Option<String> {
    with(false, |s| s.get(platform).filter(|p| !p.outgrown).and_then(|p| p.plan.as_ref()).map(|p| p.0.clone()))
}

/// Percent used and reset time of one window, for the bot's top bar.
pub fn window(platform: &str, window: &str) -> Option<(f64, i64)> {
    with(false, |s| s.get(platform).and_then(|p| p.windows.get(window)).map(|w| (w.0, w.1)))
}

/// Tokens one question used.
pub fn add_tokens(platform: &str, input: u64, output: u64) {
    if input + output == 0 || !PLATFORMS.contains(&platform) {
        return;
    }
    with(true, |s| s.entry(platform.into()).or_default().tokens.push((now(), input, output)));
    changed();
}

/// Rate limits from an API reply's headers (Anthropic, OpenAI and xAI name them differently).
pub fn from_headers(platform: &str, h: &reqwest::header::HeaderMap) {
    let get = |name: &str| h.get(name).and_then(|v| v.to_str().ok()).map(str::trim).map(String::from);
    let num = |name: &str| get(name).and_then(|v| v.parse::<u64>().ok());
    let t = now();
    let l = if platform == "claude" {
        let at = |name: &str| get(name).and_then(|v| rfc3339(&v));
        Limits {
            tokens_limit: num("anthropic-ratelimit-tokens-limit").or(num("anthropic-ratelimit-input-tokens-limit")),
            tokens_left: num("anthropic-ratelimit-tokens-remaining").or(num("anthropic-ratelimit-input-tokens-remaining")),
            tokens_reset: at("anthropic-ratelimit-tokens-reset").or(at("anthropic-ratelimit-input-tokens-reset")),
            requests_limit: num("anthropic-ratelimit-requests-limit"),
            requests_left: num("anthropic-ratelimit-requests-remaining"),
            requests_reset: at("anthropic-ratelimit-requests-reset"),
            at: t,
        }
    } else {
        let after = |name: &str| get(name).and_then(|v| duration_s(&v)).map(|s| t + s.ceil() as i64);
        Limits {
            tokens_limit: num("x-ratelimit-limit-tokens"),
            tokens_left: num("x-ratelimit-remaining-tokens"),
            tokens_reset: after("x-ratelimit-reset-tokens"),
            requests_limit: num("x-ratelimit-limit-requests"),
            requests_left: num("x-ratelimit-remaining-requests"),
            requests_reset: after("x-ratelimit-reset-requests"),
            at: t,
        }
    };
    if l.tokens_left.is_none() && l.requests_left.is_none() {
        return;
    }
    with(true, |s| s.entry(platform.into()).or_default().limits = Some(l));
    changed();
}

/// Everything for the app's Usage page.
pub fn report() -> Value {
    let t = now();
    with(false, |s| {
        let mut out = json!({"now": t});
        let local = LOCAL_ON.load(std::sync::atomic::Ordering::Relaxed);
        for name in PLATFORMS.into_iter().chain(local.then_some(LOCAL)) {
            let p = s.get(name).cloned().unwrap_or_default();
            let sum = |secs: i64| {
                let (i, o) = p.tokens.iter().filter(|(w, _, _)| *w >= t - secs).fold((0u64, 0u64), |a, (_, i, o)| (a.0 + i, a.1 + o));
                json!({"in": i, "out": o, "questions": p.tokens.iter().filter(|(w, _, _)| *w >= t - secs).count()})
            };
            let mut windows = json!({});
            for (w, (pct, reset, at)) in &p.windows {
                // a window whose reset time has passed starts again empty
                let over = *reset > 0 && *reset <= t;
                windows[w] = json!({"pct": if over { 0.0 } else { *pct }, "resets_at": if over { Value::Null } else { json!(reset) }, "at": at});
            }
            let mut scopes: Vec<Value> = p.scopes.iter().map(|(id, x)| {
                let over = x.resets_at > 0 && x.resets_at <= t;
                let label = p.whose(id).map_or("Another Model\u{2019}s Limit".to_string(), |n| format!("{n} Limit"));
                json!({"label": label, "pct": if over { 0.0 } else { x.pct }, "resets_at": if over || x.resets_at <= 0 { Value::Null } else { json!(x.resets_at) }, "at": x.at, "full": x.full && !over})
            }).collect();
            scopes.sort_by_key(|x| (x["label"] != "Fable Limit", x["label"].to_string()));
            out[name] = json!({
                "windows": windows,
                "scopes": scopes,
                "plan_said": p.plan.as_ref().map(|p| &p.0),
                "plan_doubt": p.outgrown,
                "tokens": {"hour": sum(3600), "five_hour": sum(5 * 3600), "week": sum(7 * 24 * 3600)},
                "asks": {"hour": asks_since(&p, t - 3600), "week": asks_since(&p, t - 7 * 24 * 3600)},
                "limits": p.limits.as_ref().map(|l| json!({
                    "tokens_limit": l.tokens_limit, "tokens_left": l.tokens_left, "tokens_reset": l.tokens_reset,
                    "requests_limit": l.requests_limit, "requests_left": l.requests_left, "requests_reset": l.requests_reset, "at": l.at,
                })),
            });
            if name == "gemini" {
                let (from, to) = google_day(t);
                out[name]["day"] = json!({"asks": asks_since(&p, from), "resets_at": to});
            }
        }
        out
    })
}

/// Clear one platform's figures (the Reset button on the Usage page).
pub fn clear(platform: &str) {
    with(true, |s| {
        // (whether its connection works isn't a figure)
        if let Some(p) = s.get_mut(platform) {
            // (nor is whose limit is whose)
            *p = Plat { tested: p.tested.take(), scope_names: std::mem::take(&mut p.scope_names), ..Default::default() };
        }
    });
    changed();
}

/// "2026-12-21T16:47:08Z" or with an offset / fraction -> unix seconds.
pub fn rfc3339(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.len() < 19 {
        return None;
    }
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    let mut rest = &s[19..];
    if let Some(r) = rest.strip_prefix('.') {
        rest = r.trim_start_matches(|c: char| c.is_ascii_digit());
    }
    let off = match rest {
        "" | "Z" | "z" => 0,
        r if r.len() == 6 && (r.starts_with('+') || r.starts_with('-')) => {
            let v = r[1..3].parse::<i64>().ok()? * 3600 + r[4..6].parse::<i64>().ok()? * 60;
            if r.starts_with('-') { -v } else { v }
        }
        _ => return None,
    };
    // days since 1970 (Howard Hinnant's civil-from-days, run backwards)
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3600 + mi * 60 + se - off)
}

/// OpenAI-style durations: "6m0s", "1.5s", "20ms", "1h2m3s".
pub fn duration_s(s: &str) -> Option<f64> {
    let (mut total, mut num, mut any) = (0.0, String::new(), false);
    let mut chars = s.trim().chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() || c == '.' {
            num.push(c);
            continue;
        }
        let v: f64 = num.parse().ok()?;
        num.clear();
        let unit = match c {
            'h' => 3600.0,
            'm' if chars.peek() == Some(&'s') => {
                chars.next();
                0.001
            }
            'm' => 60.0,
            's' => 1.0,
            _ => return None,
        };
        total += v * unit;
        any = true;
    }
    if !num.is_empty() {
        // a bare number is seconds
        total += num.parse::<f64>().ok()?;
        any = true;
    }
    any.then_some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearly_used_up_once() {
        assert!(crossed(Some((80.0, 5000, 1)), 90.0, 5000) && crossed(None, 95.0, 5000));
        assert!(!crossed(Some((91.0, 5000, 1)), 95.0, 5010) && !crossed(Some((10.0, 5000, 1)), 89.9, 5000));
        assert!(crossed(Some((91.0, 5000, 1)), 95.0, 23_000), "a new window");
    }
    #[test]
    fn googles_day() {
        let at = |s| rfc3339(s).unwrap();
        // winter (8 hours behind) and summer (7), and the short day when the clocks change
        assert_eq!(google_day(at("2026-12-27T07:59:59Z")), (at("2026-12-26T08:00:00Z"), at("2026-12-27T08:00:00Z")));
        assert_eq!(google_day(at("2026-12-27T08:00:00Z")).0, at("2026-12-27T08:00:00Z"));
        assert_eq!(google_day(at("2026-07-01T12:00:00Z")), (at("2026-07-01T07:00:00Z"), at("2026-07-02T07:00:00Z")));
        assert_eq!(google_day(at("2026-03-08T20:00:00Z")), (at("2026-03-08T08:00:00Z"), at("2026-03-09T07:00:00Z")));
    }
    #[test]
    fn asks_are_counted_once() {
        // (from before asks were counted, there are only tokens)
        let p = Plat { asks: vec![100, 200], tokens: vec![(50, 1, 1), (100, 1, 1), (200, 1, 1)], ..Default::default() };
        assert_eq!((asks_since(&p, 0), asks_since(&p, 100), asks_since(&p, 201)), (3, 2, 0));
        // a usage file from an older version still loads
        let old: Plat = serde_json::from_str(r#"{"windows":{"five_hour":[12.0,0,1]},"tokens":[[1,2,3]]}"#).unwrap();
        assert!(old.asks.is_empty() && old.tested.is_none());
    }
    #[test]
    fn plans_that_changed() {
        let scope = |pct| Scope { pct, resets_at: 9, at: 1, full: false };
        let mut p = Plat::default();
        p.said("Pro", 1);
        p.scopes.insert("a".into(), scope(0.0));
        p.doubt();
        assert!(!p.outgrown, "an unused limit proves nothing");
        p.scopes.insert("a".into(), scope(2.0));
        p.doubt();
        assert!(!p.outgrown && p.whose("a") == Some("Fable"), "it's only a guess that it's Fable's");
        p.scope_names.insert("a".into(), "Fable".into());
        p.doubt();
        assert!(p.outgrown && p.whose("a") == Some("Fable"));
        // still said, still wrong; a new week starting empty doesn't make it right
        p.scopes.insert("a".into(), scope(0.0));
        p.said("Pro", 2);
        p.doubt();
        assert!(p.outgrown);
        // signed in again
        p.said("Max", 3);
        assert_eq!((p.plan.clone(), p.outgrown, p.scopes.len()), (Some(("Max".into(), 3)), false, 0));
        p.said("Max 5x", 4);
        p.said("Max", 5);
        assert_eq!(p.plan, Some(("Max 5x".into(), 5)));
        // several, and only one known: no guessing
        p.scope_names.clear();
        p.scopes = [("a".to_string(), scope(1.0)), ("b".to_string(), scope(1.0))].into();
        p.scope_names.insert("b".into(), "Fable".into());
        assert_eq!((p.whose("a"), p.whose("b")), (None, Some("Fable")));
    }
    #[test]
    fn times() {
        assert_eq!(rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(rfc3339("2026-12-21T16:47:08Z"), Some(1_797_871_628));
        assert_eq!(rfc3339("2026-12-21T17:47:08.123+01:00"), Some(1_797_871_628));
        assert_eq!(rfc3339("2024-02-29T00:00:00Z"), Some(1_709_164_800));
        assert_eq!(rfc3339("soon"), None);
        assert_eq!(duration_s("6m0s"), Some(360.0));
        assert_eq!(duration_s("1.5s"), Some(1.5));
        assert_eq!(duration_s("20ms"), Some(0.02));
        assert_eq!(duration_s("1h2m3s"), Some(3723.0));
        assert_eq!(duration_s("abc"), None);
        assert_eq!(plan_label("max").as_deref(), Some("Max"));
        assert_eq!(plan_label("ultra").as_deref(), Some("Ultra"));
        assert_eq!(plan_label("default_claude_max_20x").as_deref(), Some("Max 20x"));
        assert_eq!(plan_label("claude_max_5x").as_deref(), Some("Max 5x"));
        assert_eq!(plan_label("pro").as_deref(), Some("Pro"));
        assert_eq!(plan_label("plus").as_deref(), Some("Plus"));
        assert_eq!(plan_label("go").as_deref(), Some("Go"));
        assert_eq!(plan_label("go to the plan").as_deref(), None);
        assert_eq!(plan_label("my project").as_deref(), None);
        assert_eq!(plan_label("Logged in using ChatGPT").as_deref(), None);
    }
}
