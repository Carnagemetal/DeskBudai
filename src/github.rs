//! GitHub: pull requests waiting for you, your own, unread notifications and build (Actions) status,
//! on the bot; a message on the bot when a build finishes; and a
//! celebration when work is pushed, a pull request is merged or a version is released.
//!
//! It uses the GitHub CLI's sign-in when `gh` is installed and signed in, or a token pasted on the
//! Integrations page (kept in deskbot_keys.json).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

use crate::app::hub;

fn api() -> String {
    std::env::var("DESKBOT_GITHUB_API").unwrap_or_else(|_| "https://api.github.com".into())
}

/// The gh CLI's token, looked up once a minute at most.
static GH: Mutex<Option<(std::time::Instant, Option<String>)>> = Mutex::new(None);

fn gh_token() -> Option<String> {
    if let Some((at, t)) = GH.lock().unwrap().as_ref()
        && at.elapsed() < Duration::from_secs(60)
    {
        return t.clone();
    }
    let mut cmd = std::process::Command::new("gh");
    cmd.args(["auth", "token"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let t = cmd.output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|t| !t.is_empty());
    *GH.lock().unwrap() = Some((std::time::Instant::now(), t.clone()));
    t
}

/// The token to use, and where it came from.
fn token() -> Option<(String, &'static str)> {
    if let Some(t) = hub().key("github_token") {
        return Some((t, "token"));
    }
    gh_token().map(|t| (t, "gh"))
}

async fn get(path: &str) -> Result<Value> {
    let (t, _) = token().ok_or_else(|| anyhow!("sign in to GitHub: install the GitHub CLI and run gh auth login, or paste a token on the Integrations page"))?;
    let r = crate::httpcap::client()
        .get(format!("{}{path}", api()))
        .bearer_auth(t)
        .header("User-Agent", "DeskBudai")
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .context("couldn't reach GitHub")?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    match status.as_u16() {
        200 => Ok(v),
        401 => bail!("GitHub didn't accept the sign-in"),
        403 | 404 => bail!("GitHub: {}", v["message"].as_str().unwrap_or("not allowed (check the repository and the token's access)")),
        c => bail!("GitHub: {c} {}", v["message"].as_str().unwrap_or("")),
    }
}

fn repo() -> Result<String> {
    let r = hub().cfg().github.repo.trim().to_string();
    if r.is_empty() || !r.contains('/') {
        bail!("set the repository (owner/name) on the Integrations page");
    }
    Ok(r)
}

fn count_text(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// "success" / "failure" / "in progress" for a workflow run.
fn run_state(r: &Value) -> String {
    match (r["status"].as_str().unwrap_or(""), r["conclusion"].as_str().unwrap_or("")) {
        ("completed", c) => match c {
            "success" => "passed".into(),
            "failure" => "failed".into(),
            "cancelled" => "cancelled".into(),
            other => other.replace('_', " "),
        },
        ("queued" | "waiting" | "pending" | "requested", _) => "waiting".into(),
        _ => "running".into(),
    }
}

/// Run a GitHub button. Returns the message for the bot.
pub async fn run(cmd: &str) -> Result<String> {
    Ok(match cmd {
        "reviews" => {
            let v = get("/search/issues?q=is:open+is:pr+review-requested:@me+archived:false&per_page=5").await?;
            let n = v["total_count"].as_u64().unwrap_or(0);
            let mut t = format!("{} waiting for your review", count_text(n, "pull request", "pull requests"));
            for i in v["items"].as_array().into_iter().flatten().take(3) {
                t.push_str(&format!("\n- {}", i["title"].as_str().unwrap_or("")));
            }
            t
        }
        "mine" => {
            let v = get("/search/issues?q=is:open+is:pr+author:@me+archived:false&per_page=5").await?;
            let n = v["total_count"].as_u64().unwrap_or(0);
            let mut t = format!("You have {} open", count_text(n, "pull request", "pull requests"));
            for i in v["items"].as_array().into_iter().flatten().take(3) {
                t.push_str(&format!("\n- {}", i["title"].as_str().unwrap_or("")));
            }
            t
        }
        "notifications" => {
            let v = get("/notifications?per_page=50").await?;
            let n = v.as_array().map_or(0, |a| a.len()) as u64;
            if n == 0 { "No unread GitHub notifications".into() } else { format!("{} on GitHub", count_text(n, "unread notification", "unread notifications")) }
        }
        "ci" => {
            let r = repo()?;
            let v = get(&format!("/repos/{r}/actions/runs?per_page=1")).await?;
            let run = v["workflow_runs"].get(0).ok_or_else(|| anyhow!("{r} has no builds yet"))?;
            format!("{}: {} {}", r.split('/').nth(1).unwrap_or(&r), run["name"].as_str().unwrap_or("build"), run_state(run))
        }
        "open_reviews" => {
            open::that("https://github.com/pulls/review-requested")?;
            String::new()
        }
        "open_repo" => {
            open::that(format!("https://github.com/{}", repo()?))?;
            String::new()
        }
        other => bail!("unknown GitHub command {other}"),
    })
}

/// With "tell me when builds finish" on: a message on the bot when a build of the repository ends.
pub async fn watch() {
    let (mut of, mut seen) = (String::new(), None::<BTreeMap<u64, String>>);
    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
        let cfg = hub().cfg();
        if !cfg.github.watch_builds || cfg.github.repo.trim().is_empty() || hub().bots() == 0 || token().is_none() {
            // what finishes meanwhile isn't news later
            seen = None;
            continue;
        }
        let Ok(r) = repo() else { continue };
        if r != of {
            (of, seen) = (r.clone(), None);
        }
        let Ok(v) = get(&format!("/repos/{r}/actions/runs?per_page=10")).await else { continue };
        let Some(runs) = v["workflow_runs"].as_array() else { continue };
        let id = |run: &Value| run["id"].as_u64().unwrap_or(0);
        // the first look only remembers where things are. After it: one that has finished since, a failure before a pass
        let done = seen.as_ref().and_then(|seen| {
            let last = seen.keys().max().copied().unwrap_or(0);
            let new = |run: &&Value| run["status"] == "completed" && seen.get(&id(run)).map_or(id(run) > last, |was| *was != run_state(run));
            let new: Vec<&Value> = runs.iter().filter(new).collect();
            new.iter().find(|run| run_state(run) == "failed").or(new.first()).copied()
        });
        if let Some(run) = done {
            let (name, state) = (run["name"].as_str().unwrap_or("build"), run_state(run));
            let on = crate::bots::dest("task", &[]);
            crate::extras::to(&on, json!({"t": "toast", "private": true, "text": format!("{}: {name} {state}", r.split('/').nth(1).unwrap_or(&r))}));
            if state == "passed" {
                crate::party::after("builds", Duration::from_millis(100));
            }
            if state == "failed" {
                crate::extras::to(&on, json!({"t": "beep", "kind": "error"}));
            }
        }
        let mut all = seen.unwrap_or_default();
        all.extend(runs.iter().map(|run| (id(run), run_state(run))));
        while all.len() > 50 {
            all.pop_first();
        }
        seen = Some(all);
    }
}

/// Where the repository has got to. None: that part hasn't been seen yet.
#[derive(Default, Clone)]
struct Seen {
    /// each branch, and the commit it's at
    branches: Option<BTreeMap<String, String>>,
    /// the latest merged pull requests, and published releases: number or id, and name
    merged: Option<BTreeMap<u64, String>>,
    released: Option<BTreeMap<u64, String>>,
}

/// The one thing worth celebrating between two looks, the biggest first: what kind it is, and what to say.
fn news(old: &Seen, new: &Seen, wanted: impl Fn(&str) -> bool) -> Option<(&'static str, String)> {
    let fresh = |o: &Option<BTreeMap<u64, String>>, n: &Option<BTreeMap<u64, String>>| -> Option<String> {
        let (o, n) = (o.as_ref()?, n.as_ref()?);
        // only newer ones: an old one can come back into the list when somebody comments on it
        let last = o.keys().max().copied().unwrap_or(0);
        n.iter().rev().find(|(id, _)| **id > last || o.is_empty()).map(|(_, t)| t.chars().take(60).collect())
    };
    // one that's switched off doesn't hide the next
    if let Some(t) = fresh(&old.released, &new.released).filter(|_| wanted("released")) {
        return Some(("released", format!("{t} is released")));
    }
    if let Some(t) = fresh(&old.merged, &new.merged).filter(|_| wanted("merged")) {
        return Some(("merged", format!("Merged: {t}")));
    }
    let (o, n) = (old.branches.as_ref()?, new.branches.as_ref()?);
    // a new branch with nothing new on it doesn't count
    let (b, _) = n.iter().find(|(b, sha)| o.get(*b) != Some(sha) && !o.values().any(|s| s == *sha))?;
    Some(("pushed", format!("New work on {}", b.chars().take(40).collect::<String>())))
}

/// A time GitHub gives, in seconds.
fn when(v: &Value) -> u64 {
    v.as_str().and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok()).map_or(0, |t| t.timestamp().max(0) as u64)
}

async fn look(r: &str) -> Seen {
    let list = |v: Result<Value>| v.ok().and_then(|v| v.as_array().cloned());
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    // branches first: a merge that comes in between is then a merge, not a push
    let branches = list(get(&format!("/repos/{r}/branches?per_page=100")).await);
    let pulls = list(get(&format!("/repos/{r}/pulls?state=closed&sort=updated&direction=desc&per_page=20")).await);
    let releases = list(get(&format!("/repos/{r}/releases?per_page=10")).await);
    Seen {
        branches: branches.map(|l| l.iter().map(|b| (text(&b["name"]), text(&b["commit"]["sha"]))).collect()),
        merged: pulls.map(|l| l.iter().filter(|p| p["merged_at"].is_string()).filter_map(|p| Some((when(&p["merged_at"]) * 100_000 + p["number"].as_u64()? % 100_000, text(&p["title"])))).collect()),
        released: releases.map(|l| {
            let named = |x: &Value| if text(&x["name"]).is_empty() { text(&x["tag_name"]) } else { text(&x["name"]) };
            l.iter().filter(|x| x["draft"] == false).filter_map(|x| Some((x["id"].as_u64()?, named(x)))).collect()
        }),
    }
}

/// Celebrate the project: work pushed, a pull request merged, a version released. Each has its own sound, or Off.
pub async fn milestones() {
    let every = Duration::from_secs(if std::env::var_os("DESKBOT_GITHUB_API").is_some() { 2 } else { 60 });
    let mut of = String::new();
    let mut seen = Seen::default();
    // after one, pushes keep quiet for a while: a merge is a push too, and work often comes in several
    let mut quiet_until = std::time::Instant::now();
    loop {
        tokio::time::sleep(every).await;
        let cfg = hub().cfg();
        let wanted = ["pushed", "merged", "released"].iter().any(|k| crate::party::choice(&cfg.party, k).is_some());
        if !cfg.github.celebrate || !wanted || hub().bots() == 0 || token().is_none() {
            // what happens meanwhile isn't news later
            seen = Seen::default();
            continue;
        }
        let Ok(r) = repo() else { continue };
        if r != of {
            (of, seen) = (r.clone(), Seen::default());
        }
        let new = look(&r).await;
        let found = news(&seen, &new, |k| crate::party::choice(&cfg.party, k).is_some());
        // a part that couldn't be reached this time keeps what was known
        seen = Seen { branches: new.branches.or(seen.branches), merged: new.merged.or(seen.merged), released: new.released.or(seen.released) };
        let Some((kind, text)) = found else { continue };
        let now = std::time::Instant::now();
        if kind == "pushed" && now < quiet_until || crate::party::choice(&cfg.party, kind).is_none() {
            continue;
        }
        quiet_until = now + Duration::from_secs(if kind == "pushed" { 600 } else { 180 });
        crate::party::first(kind).await;
        hub().send_device_json(json!({"t": "toast", "private": true, "text": text}));
    }
}

/// In place of a commit: GitHub hadn't said yet whether it was ready.
const UNSURE: &str = "?";

/// The pull requests that are open, and what has been said about them.
#[derive(Default, Clone)]
struct Open {
    /// number: title, and the commit it's at when it's ready to merge
    pulls: Option<BTreeMap<u64, (String, Option<String>)>>,
    /// the newest comments (in the conversation, and on lines of the code): id, who, and which pull request
    talk: Option<BTreeMap<u64, Said>>,
    lines: Option<BTreeMap<u64, Said>>,
}
#[derive(Clone)]
struct Said {
    who: String,
    pull: u64,
    /// your own words, so nothing to tell you
    mine: bool,
}

/// Claude Code writes as you, and signs what it writes.
fn mine(who: &str, me: &str, body: &str) -> bool {
    who.eq_ignore_ascii_case(me) && !body.contains("Generated by [Claude Code]")
}

fn ends_in_number(url: &Value) -> Option<u64> {
    url.as_str()?.rsplit('/').next()?.parse().ok()
}

/// What to tell between two looks. The first look only remembers.
fn needs(old: &Open, new: &Open) -> Vec<String> {
    let mut out = vec![];
    let title = |n: u64| {
        let t = [new, old].iter().find_map(|o| o.pulls.as_ref()?.get(&n).map(|p| p.0.clone()));
        t.map_or(format!("pull request {n}"), |t| t.chars().take(60).collect())
    };
    if let (Some(o), Some(n)) = (&old.pulls, &new.pulls) {
        // once for each commit it's ready at
        let ready: Vec<u64> = n.iter().filter(|(k, p)| p.1.as_deref().is_some_and(|s| s != UNSURE) && o.get(*k).is_none_or(|q| q.1 != p.1 && q.1.as_deref() != Some(UNSURE))).map(|(k, _)| *k).collect();
        match ready[..] {
            [] => {}
            [one] => out.push(format!("Ready to merge: {}", title(one))),
            _ => out.push(format!("{} pull requests are ready to merge", ready.len())),
        }
    }
    let fresh = |o: &Option<BTreeMap<u64, Said>>, n: &Option<BTreeMap<u64, Said>>| -> Vec<Said> {
        let (Some(o), Some(n)) = (o, n) else { return vec![] };
        // only newer ones: older ones move up when one is deleted
        let last = o.keys().max().copied().unwrap_or(0);
        n.iter().filter(|(id, s)| **id > last && !s.mine).map(|(_, s)| s.clone()).collect()
    };
    let mut said = fresh(&old.talk, &new.talk);
    said.extend(fresh(&old.lines, &new.lines));
    if let Some(s) = said.first() {
        out.push(match said.len() {
            1 => format!("{} commented on {}", s.who, title(s.pull)),
            n if said.iter().all(|x| x.pull == s.pull) => format!("{n} new comments on {}", title(s.pull)),
            n => format!("{n} new comments on your pull requests"),
        });
    }
    out
}

/// Look at the open pull requests. `old` saves asking again about one that's already known to be ready.
async fn look_open(r: &str, me: &str, old: &Open) -> Open {
    let list = |v: Result<Value>| v.ok().and_then(|v| v.as_array().cloned());
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let mut pulls = None;
    if let Some(l) = list(get(&format!("/repos/{r}/pulls?state=open&sort=updated&direction=desc&per_page=10")).await) {
        let mut m = BTreeMap::new();
        for p in &l {
            let Some(n) = p["number"].as_u64() else { continue };
            let sha = text(&p["head"]["sha"]);
            let was = old.pulls.as_ref().and_then(|o| o.get(&n)).and_then(|o| o.1.clone());
            // "clean": no conflicts, every check has passed, and any review it needs is in
            let known = old.pulls.as_ref().and_then(|o| o.get(&n));
            let ready = if p["draft"] == true {
                None
            } else if was.as_ref() == Some(&sha) {
                was
            } else {
                match get(&format!("/repos/{r}/pulls/{n}")).await {
                    // (GitHub works it out when first asked. At the first look, one it hasn't yet isn't news later)
                    Ok(v) if v["mergeable_state"] != "unknown" => (v["mergeable_state"] == "clean").then_some(sha),
                    _ if old.pulls.is_none() => Some(UNSURE.into()),
                    _ => known.and_then(|k| k.1.clone()),
                }
            };
            m.insert(n, (text(&p["title"]), ready));
        }
        pulls = Some(m);
    }
    let said = |l: Vec<Value>, link: &str, pulls_only: bool| -> BTreeMap<u64, Said> {
        l.iter()
            // an issue's comments come in the same list
            .filter(|c| !pulls_only || c["html_url"].as_str().is_some_and(|u| u.contains("/pull/")))
            .filter_map(|c| {
                let who = text(&c["user"]["login"]);
                Some((c["id"].as_u64()?, Said { mine: mine(&who, me, c["body"].as_str().unwrap_or("")), pull: ends_in_number(&c[link])?, who }))
            })
            .collect()
    };
    let talk = list(get(&format!("/repos/{r}/issues/comments?sort=created&direction=desc&per_page=30")).await);
    let lines = list(get(&format!("/repos/{r}/pulls/comments?sort=created&direction=desc&per_page=30")).await);
    Open { pulls, talk: talk.map(|l| said(l, "issue_url", true)), lines: lines.map(|l| said(l, "pull_request_url", false)) }
}

/// Tell you when a pull request is ready to merge, or somebody comments on one.
pub async fn needs_you() {
    let every = Duration::from_secs(if std::env::var_os("DESKBOT_GITHUB_API").is_some() { 2 } else { 60 });
    let (mut of, mut me) = (String::new(), String::new());
    let mut seen = Open::default();
    loop {
        tokio::time::sleep(every).await;
        let cfg = hub().cfg();
        if !cfg.github.needs_you {
            seen = Open::default();
            continue;
        }
        // with no bot or companion on, it waits, and tells you when one is back
        if hub().bots() == 0 || token().is_none() {
            continue;
        }
        let Ok(r) = repo() else { continue };
        if r != of {
            (of, seen, me) = (r.clone(), Open::default(), String::new());
        }
        if me.is_empty() {
            let Ok(u) = get("/user").await else { continue };
            me = u["login"].as_str().unwrap_or("").to_string();
        }
        let new = look_open(&r, &me, &seen).await;
        let tell = needs(&seen, &new);
        // a part that couldn't be reached this time keeps what was known
        let pulls = match new.pulls {
            // (only the latest ten are listed: the others are kept as they were, so they aren't told twice)
            Some(n) => Some(seen.pulls.into_iter().flatten().chain(n).collect()),
            None => seen.pulls,
        };
        seen = Open { pulls, talk: new.talk.or(seen.talk), lines: new.lines.or(seen.lines) };
        for ready in tell.iter().filter(|t| t.starts_with("Ready to merge") || t.ends_with("ready to merge")) {
            crate::news::tell(&[], crate::news::News::new("checks", "PULL REQUEST", ready.replacen(": ", "\n", 1)));
        }
        if !tell.is_empty() {
            let text = tell.join("\n");
            // in Studio mode, only the message
            let quiet = crate::studio::on();
            crate::extras::tell_task(&text, if quiet { "" } else { "happy" }, quiet)
        }
    }
}

/// For the Integrations page: who is signed in, and how.
pub async fn status() -> Value {
    let cfg = hub().cfg();
    let how = token().map(|t| t.1);
    let base = json!({"repo": cfg.github.repo, "watch_builds": cfg.github.watch_builds, "celebrate": cfg.github.celebrate, "needs_you": cfg.github.needs_you, "has_token": hub().key("github_token").is_some(), "via": how});
    if how.is_none() {
        return base;
    }
    match get("/user").await {
        Ok(u) => {
            let mut b = base;
            b["login"] = u["login"].clone();
            b
        }
        Err(e) => {
            let mut b = base;
            b["error"] = json!(e.to_string());
            b
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn states() {
        use serde_json::json;
        assert_eq!(super::run_state(&json!({"status": "completed", "conclusion": "success"})), "passed");
        assert_eq!(super::run_state(&json!({"status": "in_progress"})), "running");
        assert_eq!(super::run_state(&json!({"status": "completed", "conclusion": "timed_out"})), "timed out");
    }
}

#[cfg(test)]
mod milestone_tests {
    use super::*;
    fn any_news(a: &Seen, b: &Seen) -> Option<(&'static str, String)> {
        news(a, b, |_| true)
    }
    fn seen(b: &[(&str, &str)], m: &[(u64, &str)], r: &[(u64, &str)]) -> Seen {
        let l = |x: &[(u64, &str)]| Some(x.iter().map(|(n, t)| (*n, t.to_string())).collect());
        Seen { branches: Some(b.iter().map(|(n, s)| (n.to_string(), s.to_string())).collect()), merged: l(m), released: l(r) }
    }
    #[test]
    fn the_biggest_news() {
        let a = seen(&[("main", "1")], &[(4, "Old")], &[]);
        assert!(any_news(&Seen::default(), &a).is_none(), "the first look only remembers");
        assert!(any_news(&a, &a).is_none());
        assert!(any_news(&a, &seen(&[("main", "1"), ("copy", "1")], &[(4, "Old")], &[])).is_none(), "a branch with nothing new");
        assert_eq!(any_news(&a, &seen(&[("main", "2")], &[(4, "Old")], &[])).unwrap(), ("pushed", "New work on main".into()));
        assert_eq!(any_news(&a, &seen(&[("main", "2")], &[(4, "Old"), (5, "Notes")], &[])).unwrap(), ("merged", "Merged: Notes".into()));
        assert_eq!(any_news(&a, &seen(&[("main", "2")], &[(4, "Old"), (5, "Notes")], &[(9, "0.9.0")])).unwrap(), ("released", "0.9.0 is released".into()));
        assert!(any_news(&a, &seen(&[("main", "1")], &[(2, "Older"), (4, "Old")], &[])).is_none(), "an old one that came back");
        assert!(any_news(&a, &Seen::default()).is_none(), "GitHub can't be reached");
    }
}

#[cfg(test)]
mod needs_tests {
    use super::*;
    fn open(p: &[(u64, &str, Option<&str>)], t: &[(u64, &str, u64, bool)]) -> Open {
        let said = t.iter().map(|(id, w, pull, mine)| (*id, Said { who: w.to_string(), pull: *pull, mine: *mine })).collect();
        Open { pulls: Some(p.iter().map(|(n, t, r)| (*n, (t.to_string(), r.map(String::from)))).collect()), talk: Some(said), lines: Some(BTreeMap::new()) }
    }
    #[test]
    fn what_needs_you() {
        let a = open(&[(4, "Notes", None)], &[(10, "sam", 4, false)]);
        assert!(needs(&Open::default(), &a).is_empty() && needs(&a, &a).is_empty() && needs(&a, &Open::default()).is_empty());
        let b = open(&[(4, "Notes", Some("s1"))], &[(10, "sam", 4, false)]);
        assert_eq!(needs(&a, &b), ["Ready to merge: Notes"]);
        assert!(needs(&b, &b).is_empty());
        assert_eq!(needs(&b, &open(&[(4, "Notes", Some("s2"))], &[])), ["Ready to merge: Notes"], "new work, ready again");
        assert!(needs(&a, &open(&[(4, "Notes", None)], &[(9, "old", 4, false), (11, "me", 4, true)])).is_empty());
        assert_eq!(needs(&a, &open(&[(4, "Notes", None)], &[(11, "ann", 4, false)])), ["ann commented on Notes"]);
        assert_eq!(needs(&a, &open(&[(4, "Notes", None)], &[(11, "ann", 4, false), (12, "bob", 4, false)])), ["2 new comments on Notes"]);
        assert_eq!(needs(&a, &open(&[(4, "Notes", None)], &[(11, "ann", 7, false), (12, "bob", 4, false)])), ["2 new comments on your pull requests"]);
    }
    #[test]
    fn whose_words() {
        assert!(mine("Dana", "dana", "looks fine"));
        assert!(!mine("dana", "dana", "Fixed.\n---\n_Generated by [Claude Code](https://claude.ai/code)_"));
        assert!(!mine("review-bot", "dana", "x"));
    }
}
