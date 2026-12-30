//! Search Past Jobs: the words are looked for in each job's name, what was asked of it and what it reported, here on this PC.
//! Its steps and its changes aren't looked in: they can name files that the job rules leave alone. Nothing is written down.

use chrono::{DateTime, Datelike, Local, TimeZone};
use serde_json::{Value, json};

use super::{Job, St};

/// As many letters as are looked for, and as many jobs as are given.
const WORDS: usize = 100;
const MOST: usize = 30;
/// Letters kept before what was found, and after it.
const BEFORE: usize = 12;
const AFTER: usize = 60;

/// One line of it, with single spaces.
fn line(t: &str) -> String {
    crate::permit::seen(&t.split_whitespace().collect::<Vec<_>>().join(" "))
}
/// Small letters, one for one, so a place in this is the same place in what it came from.
fn small(t: &str) -> Vec<char> {
    t.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect()
}
fn at(t: &str, q: &[char]) -> Option<usize> {
    small(t).windows(q.len()).position(|w| w == q)
}
/// The words round what was found at `n`.
fn around(t: &str, n: usize, len: usize) -> String {
    let c: Vec<char> = t.chars().collect();
    let (a, b) = (n.saturating_sub(BEFORE), (n + len + AFTER).min(c.len()));
    let part: String = c[a..b].iter().collect();
    format!("{}{}{}", if a > 0 { "\u{2026}" } else { "" }, part.trim(), if b < c.len() { "\u{2026}" } else { "" })
}
/// "Today 14:05", "Mon 21 Dec", and further back "12 Dec" (with the year, if it's another).
fn when<Z: TimeZone>(t: DateTime<Z>, now: DateTime<Z>) -> String
where
    Z::Offset: std::fmt::Display,
{
    let days = (now.date_naive() - t.date_naive()).num_days();
    let form = match days {
        0 => "Today %H:%M",
        1..=13 => "%a %-d %b",
        _ if t.year() == now.year() => "%-d %b",
        _ => "%-d %b %Y",
    };
    t.format(form).to_string()
}

/// `groups`: those there are now, each with its name.
pub(super) fn find(jobs: &[Job], groups: &[(String, String)], q: &str) -> Value {
    let asked: String = q.chars().take(WORDS).collect();
    let q = small(&line(&asked));
    let mut hits: Vec<(i64, Value)> = vec![];
    for j in jobs.iter().filter(|_| !q.is_empty()) {
        let Some((_, group)) = groups.iter().find(|g| g.0 == j.group) else { continue };
        let name = line(&j.text);
        // what was said by the person and by Claude, but not what the buttons say for them
        let said = j.log.iter().filter(|l| l.who == "bot" || l.who == "you" && !matches!(l.text.as_str(), "Go." | "Cancel.")).map(|l| l.text.as_str());
        let sum = j.sum.iter().flat_map(|s| [s.what.as_str(), s.how.as_str()]).chain(j.reported.iter().rev().map(String::as_str));
        // (the newest first: a report says more than the first ask)
        let mut told = sum.chain([j.why.as_str()]).chain(j.plan.iter().map(String::as_str)).chain(said.rev());
        let named = at(&name, &q).is_some();
        let found = if named { None } else { told.find_map(|t| Some(line(t)).and_then(|t| at(&t, &q).map(|n| around(&t, n, q.len())))) };
        if !named && found.is_none() {
            continue;
        }
        let t = if j.st == St::Done && j.ended > 0 { j.ended } else { j.at };
        let shown = DateTime::from_timestamp(t, 0).map(|t| when(t.with_timezone(&Local), Local::now())).unwrap_or_default();
        hits.push((t, json!({"job": j.id, "name": name, "group": group, "st": j.st, "how": j.how, "when": shown, "bit": found.unwrap_or_default()})));
    }
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    let all = hits.len();
    json!({"q": asked, "all": all, "hits": hits.into_iter().take(MOST).map(|h| h.1).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use super::super::{Line, Sum};
    use super::*;

    fn job(id: &str, group: &str, text: &str, at: i64) -> Job {
        Job { id: id.into(), group: group.into(), text: text.into(), at, ..Default::default() }
    }
    fn said(who: &str, text: &str) -> Line {
        Line { who: who.into(), text: text.into(), at: 0 }
    }

    #[test]
    fn past_jobs_are_found() {
        let groups = [("a".to_string(), "Coding".to_string()), ("b".to_string(), "Website".to_string())];
        let mut report = job("j2", "b", "Tidy the header", 10);
        report.sum = Some(Sum { what: "I looked at the header for a long while and then\nmoved the SEARCH button to the right of it, as was asked.".into(), how: "Open it.".into() });
        let mut step = job("j3", "a", "Something else", 20);
        step.log = vec![said("step", "Read search.env"), said("you", "Go."), said("bot", "Nothing to say.")];
        let mut more = job("j4", "a", "Another", 5);
        more.log = vec![said("you", "and a searching thing")];
        let jobs = [job("j1", "a", "Add a search box", 30), report, step, more, job("j5", "gone", "search", 99)];
        let f = find(&jobs, &groups, "  Search ");
        let ids: Vec<_> = f["hits"].as_array().unwrap().iter().map(|h| h["job"].as_str().unwrap()).collect();
        assert_eq!(ids, ["j1", "j2", "j4"], "newest first; not by its steps, nor in a group that's gone: {f}");
        assert_eq!((f["all"].as_u64(), f["q"].as_str()), (Some(3), Some("  Search ")));
        assert_eq!((f["hits"][0]["group"].as_str(), f["hits"][0]["bit"].as_str()), (Some("Coding"), Some("")), "found by its name, so no words from it");
        let bit = f["hits"][1]["bit"].as_str().unwrap();
        assert!(bit.starts_with('\u{2026}') && bit.contains("moved the SEARCH button to the right"), "{bit}");
        assert_eq!(find(&jobs, &groups, "go.")["all"], 0, "what a button says isn't what was asked");
        let mut again = job("j6", "a", "Taken up again", 1);
        again.sum = Some(Sum { what: "a lighthouse".into(), how: "look".into() });
        super::super::keep_report(&mut again);
        assert!(again.sum.is_none());
        assert_eq!(find(&[again], &groups, "lighthouse")["all"], 1, "what it reported before is still found");
        assert_eq!(find(&jobs, &groups, "invoice")["all"], 0);
        assert_eq!(find(&jobs, &groups, "   ")["all"], 0);
        let many: Vec<Job> = (0..50).map(|n| job("j", "a", "same", n)).collect();
        let f = find(&many, &groups, "same");
        assert_eq!((f["all"].as_u64(), f["hits"].as_array().unwrap().len()), (Some(50), MOST));
    }

    #[test]
    fn when_it_was() {
        let d = |y, m, day| chrono::Utc.with_ymd_and_hms(y, m, day, 14, 5, 0).unwrap();
        let now = d(2026, 12, 29);
        for (t, say) in [(d(2026, 12, 29), "Today 14:05"), (d(2026, 12, 21), "Mon 21 Dec"), (d(2026, 12, 12), "12 Dec"), (d(2025, 12, 12), "12 Dec 2025")] {
            assert_eq!(when(t, now), say);
        }
    }
}
