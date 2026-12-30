//! "How's the job going?" and "Stop the job": all that your voice may do with a coding job. Allow, Deny and Go stay a tap.

use super::{Cmd, RUNS, St, Store, needs, read, send};
use crate::taskgroups;

#[derive(Debug, PartialEq)]
enum Say {
    /// how they're going; "": all of them
    How(String),
    /// stop it: "": the one that's running, "all": each of them
    Stop(String),
}

/// What's asked, if it's one of these and nothing more.
fn parse(text: &str) -> Option<Say> {
    let t: String = text.to_lowercase().replace(['\'', '\u{2019}'], "").chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    let mut w: Vec<&str> = t.split_whitespace().filter(|w| !matches!(*w, "please" | "hey" | "ok" | "okay")).collect();
    if w.len() > 10 {
        return None;
    }
    let s = w.join(" ");
    if matches!(s.as_str(), "stop all jobs" | "stop all the jobs" | "stop the jobs" | "stop every job") {
        return Some(Say::Stop("all".into()));
    }
    let stop = w.first() == Some(&"stop");
    if stop {
        w.remove(0);
    } else {
        // "how is / hows / how are (the) ... (going)"
        let n = match (w.first().copied(), w.get(1).copied()) {
            (Some("hows"), _) => 1,
            (Some("how"), Some("is" | "are")) => 2,
            _ if matches!(s.as_str(), "job status" | "job progress") => return Some(Say::How(String::new())),
            _ => return None,
        };
        w.drain(..n);
        if matches!(w.last(), Some(&"going" | &"doing")) {
            w.pop();
        } else if !matches!(w.first(), Some(&"the" | &"my")) {
            return None;
        }
    }
    if matches!(w.first(), Some(&"the" | &"my" | &"that")) {
        w.remove(0);
    }
    if !matches!(w.pop(), Some("job" | "jobs")) {
        return None;
    }
    // (what's left is the group's name)
    let name = w.join(" ");
    Some(if stop { Say::Stop(name) } else { Say::How(name) })
}

fn simple(t: &str) -> String {
    t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Words about a job, which aren't kept with the chats.
pub fn asks(text: &str) -> bool {
    parse(text).is_some()
}

/// The answer to it. None: it isn't about a job, or there have never been any, so it's the AI's to answer.
pub fn heard(text: &str) -> Option<String> {
    let q = parse(text)?;
    let s = read(Store::clone).ok()?;
    if s.jobs.is_empty() {
        return None;
    }
    let groups: Vec<(String, String)> = taskgroups::names();
    let name = match &q {
        Say::How(n) | Say::Stop(n) => n,
    };
    let one = groups.iter().find(|g| simple(&g.1) == *name);
    let all = name.is_empty() || *name == "all";
    // ("how is the new job" isn't ours)
    if !all && one.is_none() {
        return None;
    }
    let wanted = |g: &str| one.is_none_or(|o| o.0 == g);
    Some(match q {
        Say::Stop(n) => {
            let running: Vec<&str> = {
                let r = RUNS.lock().unwrap();
                s.jobs.iter().filter(|j| r.contains_key(&j.id) && wanted(&j.group)).map(|j| j.id.as_str()).collect()
            };
            match running.len() {
                0 if s.jobs.iter().any(|j| j.st == St::Plan && wanted(&j.group)) => "Nothing is running. A plan is waiting: press Cancel to drop it.".into(),
                0 => "No job is running.".into(),
                1 => {
                    send(running[0], Cmd::Stop);
                    "Stopping the job. What it has changed stays, with Undo.".into()
                }
                _ if n != "all" => "More than one job is running. Say the group\u{2019}s name, like \u{201c}stop the website job\u{201d}, or say stop all jobs.".into(),
                many => {
                    for id in &running {
                        send(id, Cmd::Stop);
                    }
                    format!("Stopping all {many} jobs. What they have changed stays, with Undo.")
                }
            }
        }
        Say::How(_) => how(&s, &groups, &wanted),
    })
}

fn how(s: &Store, groups: &[(String, String)], wanted: &dyn Fn(&str) -> bool) -> String {
    let short = |t: &str| -> String {
        let l = t.lines().next().unwrap_or("").trim_end_matches('.');
        if l.chars().count() > 60 { format!("{}\u{2026}", l.chars().take(60).collect::<String>()) } else { l.to_string() }
    };
    let mut out = vec![];
    for (g, name) in groups.iter().filter(|g| wanted(&g.0)) {
        let mine = || s.jobs.iter().filter(|j| j.group == *g);
        let waiting = mine().filter(|j| j.st == St::Queued).count();
        let Some(j) = mine().find(|j| !matches!(j.st, St::Queued | St::Done)) else {
            if waiting > 0 {
                out.push(format!("{name}: nothing is running, and {waiting} {} waiting. Press Next to carry on.", if waiting == 1 { "job is" } else { "jobs are" }));
            }
            continue;
        };
        let mut t = match j.st {
            St::Plan => format!("{name}: the plan is ready and waits for you to press Go."),
            St::Planning => format!("{name}: it\u{2019}s making its plan for \u{201c}{}\u{201d}.", short(&j.text)),
            _ if needs(j).is_some() => format!("{name}: it\u{2019}s waiting for you to Allow or Deny a change."),
            _ => match j.step.checked_sub(1).and_then(|n| j.plan.get(n)) {
                Some(step) => format!("{name}: step {} of {}. {}.", j.step, j.plan.len(), short(step)),
                None => format!("{name}: it\u{2019}s working on \u{201c}{}\u{201d}.", short(&j.text)),
            },
        };
        if waiting > 0 {
            t += &format!(" {waiting} more waiting.");
        }
        out.push(t);
    }
    if !out.is_empty() {
        return out.join(" ");
    }
    match s.jobs.iter().filter(|j| j.st == St::Done && wanted(&j.group)).max_by_key(|j| j.ended) {
        Some(j) => format!("Nothing is running. The last job, \u{201c}{}\u{201d}, {}.", short(&j.text), match j.how.as_str() {
            "done" => "is done",
            "stopped" => "was stopped",
            "denied" => "stopped when you said no",
            "cancelled" => "was cancelled",
            _ => "stopped before it finished",
        }),
        None => "No job is running.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_asked() {
        let how = |n: &str| Some(Say::How(n.into()));
        let stop = |n: &str| Some(Say::Stop(n.into()));
        for t in ["How\u{2019}s the job going?", "how is the job going", "How are the jobs going?", "how's my job doing please", "job status", "How is the job?"] {
            assert_eq!(parse(t), how(""), "{t}");
        }
        assert_eq!(parse("How's the website job going?"), how("website"));
        for t in ["Stop the job.", "stop job", "please stop the job"] {
            assert_eq!(parse(t), stop(""), "{t}");
        }
        assert_eq!(parse("Stop the website job"), stop("website"));
        assert_eq!(parse("stop all jobs"), stop("all"));
        for t in ["stop", "stop the music", "how are you doing", "how's it going", "allow", "go", "start the job", "how do I get a job", "how is a job interview going to work", "stop the job search results from showing up in my feed today please thanks"] {
            assert!(parse(t).is_none_or(|q| matches!(q, Say::How(ref n) | Say::Stop(ref n) if !n.is_empty())), "{t}");
        }
        assert!(parse("stop the music").is_none() && parse("how's it going").is_none() && parse("allow").is_none());
    }
}
