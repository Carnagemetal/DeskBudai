//! Coding jobs in Task Groups. A group has one project, which is one folder; its jobs are done one after another by the
//! person's own Claude Code, started here for each turn (`run.rs`), with tools to read and change files in that folder and
//! nothing else. A job makes a plan first, with nothing it could change a file with, and waits for Go. After that each change is
//! asked about (Ask Me), or only those to files that something runs later (Work on Its Own, Allow All for This Job).
//!
//! `guard.rs` says what may be touched, `keep.rs` keeps the copies that Undo needs and the log, `diff.rs` shows a change.
//!
//! Only the app's page gets in here (`state`, `one`, `changes`, `post`), a Companion's chat box by what's pressed and typed
//! there (`from_desk`), and Allow or Deny by a tap on the card. No AI, routine, message or MCP call may start, answer or
//! change a job. Your voice may only ask how one is going and stop it (`voice.rs`): keep it that way.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;
use tracing::warn;

use crate::app::hub;
use crate::pics::{Pic, Pics};
use crate::taskgroups;

mod diff;
mod find;
mod guard;
mod keep;
mod run;
mod voice;

pub use voice::{asks, heard};

/// How the check that Claude Code runs says whose it is.
pub const TOKEN: &str = "DESKBUDAI_JOB";

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Project {
    folder: String,
    /// read before each job
    notes: String,
    /// Work on Its Own, for new jobs
    own: bool,
    /// "": Claude Code's own choice
    model: String,
    effort: String,
    /// more names of files and folders to leave alone
    hide: Vec<String>,
    /// why nothing more is started by itself: the plan's limit, or something that would go wrong again
    held: String,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum St {
    #[default]
    Queued,
    /// making its plan
    Planning,
    /// the plan waits for Go
    Plan,
    Working,
    Done,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Line {
    /// "you", "bot" or "step"
    who: String,
    text: String,
    at: i64,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Sum {
    what: String,
    how: String,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Job {
    id: String,
    group: String,
    text: String,
    own: bool,
    st: St,
    /// how it ended: done, stopped, denied, unanswered, cancelled, steps, limit or failed
    how: String,
    /// and what there is to say about that
    why: String,
    at: i64,
    ended: i64,
    /// where it has worked
    folder: String,
    /// Claude Code's name for the conversation, once there is one
    session: String,
    plan: Vec<String>,
    /// the step it's on, from 1
    step: usize,
    log: Vec<Line>,
    /// said to it, and not yet passed on
    next: Vec<String>,
    /// the model that did it, as Claude Code said
    model: String,
    /// the model and effort chosen for this job; "": the same as the project's
    use_model: String,
    use_effort: String,
    tokens: [u64; 2],
    sum: Option<Sum>,
    /// what it reported before it was last taken up again, for Search Past Jobs
    reported: Vec<String>,
    /// what each turn has changed
    rounds: Vec<keep::Round>,
    /// pictures added to it that Claude Code hasn't had yet (they're only held in memory, see `PICS`)
    shots: usize,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Store {
    projects: BTreeMap<String, Project>,
    jobs: Vec<Job>,
}

/// A change that waits for Allow or Deny.
#[derive(Clone)]
struct Question {
    n: u64,
    file: String,
    new: bool,
    runs: bool,
    add: usize,
    gone: usize,
    every: bool,
    lines: Vec<(char, String)>,
    until: Instant,
}
/// One that's running.
struct Live {
    token: String,
    tx: UnboundedSender<Cmd>,
    root: PathBuf,
    hide: Vec<String>,
    work: bool,
    /// the steps our check has let through, by Claude Code's number for them: which tool
    checked: HashMap<String, String>,
    question: Option<Question>,
    /// the step it's on, in a few words for a small screen
    doing: String,
}
/// What a group's coding jobs come to, for a face. (The words in Needs and Done only tell one piece of news from the next.)
#[derive(Clone, Debug, PartialEq)]
pub enum Doing {
    Nothing,
    Working(String),
    Needs(String),
    Done(String),
}
#[derive(Debug, PartialEq)]
enum Cmd {
    Stop,
    /// there's something more in `next`
    Said,
    Answer(u64, Answer),
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Allow,
    Deny,
    /// Allow, and don't ask about the rest of this job
    All,
}

const JOB: usize = 4000;
const NOTES: usize = 4000;
/// Jobs kept for each group, the ones that wait and the ones that are done.
const WAITING: usize = 40;
const KEPT_DONE: usize = 60;
const LINES: usize = 400;
const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

static KEPT: Mutex<Option<(PathBuf, Store)>> = Mutex::new(None);
static RUNS: Mutex<BTreeMap<String, Live>> = Mutex::new(BTreeMap::new());
static READY: AtomicBool = AtomicBool::new(false);
/// Screenshots that wait for their job's next turn. Never written to the disk.
static PICS: Mutex<BTreeMap<String, Pics>> = Mutex::new(BTreeMap::new());
/// As many as may wait at once, over all the jobs.
const HELD: usize = 16;

fn pictures(job: &str) -> Pics {
    PICS.lock().unwrap().get(job).cloned().unwrap_or_default()
}
/// Claude Code has had these.
fn sent(job: &str, l: &[std::sync::Arc<Pic>]) {
    if l.is_empty() {
        return;
    }
    let left = {
        let mut p = PICS.lock().unwrap();
        let Some(mine) = p.get_mut(job) else { return };
        mine.retain(|a| !l.iter().any(|b| std::sync::Arc::ptr_eq(a, b)));
        let left = mine.len();
        if left == 0 {
            p.remove(job);
        }
        left
    };
    let _ = on_job(job, |j| {
        j.shots = left;
        Ok(())
    });
}
fn drop_pictures(job: &str) {
    PICS.lock().unwrap().remove(job);
}
fn hold(job: &str, l: Pics) -> Result<()> {
    if l.is_empty() {
        return Ok(());
    }
    let mut p = PICS.lock().unwrap();
    if p.values().map(Vec::len).sum::<usize>() + l.len() > HELD {
        bail!("that\u{2019}s a lot of pictures waiting: let some jobs run first");
    }
    p.entry(job.into()).or_default().extend(l);
    Ok(())
}
fn attached(j: &mut Job, n: usize) {
    if n > 0 {
        j.shots += n;
        say(j, "step", &if n == 1 { "1 picture added.".to_string() } else { format!("{n} pictures added.") });
    }
}

fn file() -> PathBuf {
    hub().config_path().with_file_name("deskbot_jobs.json")
}
/// Where the copies and the logs are.
fn dir() -> PathBuf {
    let f = file().with_file_name("deskbot_jobs");
    std::path::absolute(&f).unwrap_or(f)
}

/// Any that were at work when DeskBudai closed have stopped.
pub fn start() {
    READY.store(true, Relaxed);
    let r = change(|s| {
        for j in &mut s.jobs {
            match j.st {
                St::Working => end(j, "stopped", "DeskBudai was closed while it was working."),
                // (nothing had been changed yet, so it can simply be done again)
                St::Planning => j.st = St::Queued,
                _ => {}
            }
        }
        Ok(())
    });
    if let Err(e) = r {
        warn!("jobs: {e:#}");
        return;
    }
    let _ = std::fs::remove_dir_all(dir().join("run"));
    keep::tidy();
    // (they don't start by themselves after a restart: somebody is there when they press Next)
}

fn with<R>(f: impl FnOnce(&mut Store) -> Result<R>) -> Result<R> {
    if !READY.load(Relaxed) {
        bail!("DeskBudai is still starting");
    }
    let path = file();
    let mut k = KEPT.lock().unwrap();
    if k.as_ref().is_none_or(|k| k.0 != path) {
        let mut s: Store = crate::files::load(&path)?;
        // (these become names of folders)
        s.jobs.retain(|j| is_id(&j.id, 'j') && is_id(&j.group, 't'));
        *k = Some((path, s));
    }
    f(&mut k.as_mut().context("not read")?.1)
}
fn read<R>(f: impl FnOnce(&Store) -> R) -> Result<R> {
    with(|s| Ok(f(s)))
}
/// Change them and write it down: all of it or nothing.
fn change<R>(f: impl FnOnce(&mut Store) -> Result<R>) -> Result<R> {
    let path = file();
    with(|s| {
        let mut new = s.clone();
        let r = f(&mut new)?;
        crate::files::write(&path, &serde_json::to_string(&new)?).context("saving the jobs")?;
        *s = new;
        Ok(r)
    })
}
fn on_job<R>(id: &str, f: impl FnOnce(&mut Job) -> Result<R>) -> Result<R> {
    let r = change(|s| f(s.jobs.iter_mut().find(|j| j.id == id).context("that job has gone")?));
    told();
    r
}
fn job(id: &str) -> Result<Job> {
    read(|s| s.jobs.iter().find(|j| j.id == id).cloned())?.context("that job has gone")
}
fn project(group: &str) -> Result<Project> {
    read(|s| s.projects.get(group).cloned().unwrap_or_default())
}
/// The page looks again, and so do the Companions.
pub(crate) fn told() {
    hub().event(json!({"k": "jobs"}));
    // (several changes in a row go as one, and never from under a lock)
    if !TELLING.swap(true, Relaxed) {
        match tokio::runtime::Handle::try_current() {
            Ok(rt) => drop(rt.spawn(async {
                tokio::time::sleep(std::time::Duration::from_millis(120)).await;
                TELLING.store(false, Relaxed);
                for id in hub().desk_ids() {
                    tell(&id);
                }
                crate::peek::look(waits);
                crate::marks::refresh();
            })),
            Err(_) => TELLING.store(false, Relaxed),
        }
    }
}

// ------------------------------------------------------------ the Companion's chat box ---

static TELLING: AtomicBool = AtomicBool::new(false);
/// The job each Companion has open.
static OPEN: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// All of them in short, and the one that's open there.
fn tell(me: &str) {
    let Ok(state) = state() else { return };
    let mut m = json!({"t": "jobs", "state": state});
    let id = OPEN.lock().unwrap().get(me).cloned();
    if let Some(mut o) = id.and_then(|id| one(&id).ok()) {
        // (the end of what was said is what a small box has room for)
        if let Some(l) = o["log"].as_array_mut() {
            l.drain(..l.len().saturating_sub(60));
            for line in l {
                let t: String = line["text"].as_str().unwrap_or("").chars().take(2000).collect();
                line["text"] = json!(t);
            }
        }
        m["one"] = o;
    }
    hub().send_desk_to(me, m);
}
pub fn arrived(me: &str) {
    tell(me);
}
/// Something pressed or typed in a Companion's chat box. Choosing what the project's notes say stays with the app.
pub async fn from_desk(me: &str, m: &Value, pics: Result<Pics>) {
    let op = m["op"].as_str().unwrap_or("");
    let job = m["job"].as_str().unwrap_or("");
    let mut back = json!({"t": "jobs"});
    let r = match op {
        "see" => {
            OPEN.lock().unwrap().insert(me.into(), job.into());
            tell(me);
            return;
        }
        "changes" => changes(job).map(|c| back["changes"] = c),
        "folder" | "add" | "say" | "go" | "cancel" | "stop" | "answer" | "own" | "choose" | "first" | "next" | "remove" | "undo" => with_pictures(m, pics).await.map(|v| {
            if let Some(id) = v["made"].as_str() {
                back["made"] = json!(id);
            } else if let Some(since) = v["made"].get("since") {
                back["since"] = json!({"job": job, "files": since});
            }
        }),
        // (the Claude models there are to choose from: names only, and nothing is asked of any of them. Claude Code is
        // started for its list, and may go online for it: not with Local Only on)
        "models" => {
            let l = if not_local_only().is_ok() { crate::models::claude(false).await } else { crate::models::names() };
            hub().send_desk_to(me, json!({"t": "jobs", "models": l.models}));
            return;
        }
        // Search Past Jobs: looked for here, on this PC. What's typed isn't kept, logged or passed on
        "search" => {
            let found = match search(m["q"].as_str().unwrap_or("")) {
                Ok(f) => json!({"t": "jobs", "found": f}),
                Err(e) => json!({"t": "jobs", "err": format!("{e:#}")}),
            };
            hub().send_desk_to(me, found);
            return;
        }
        _ => return,
    };
    if let Err(e) = r {
        back["err"] = json!(format!("{e:#}"));
    }
    tell(me);
    hub().send_desk_to(me, back);
}
/// A screenshot goes to Claude like anything else sent to a cloud AI, so what's set for those holds here too.
async fn with_pictures(m: &Value, pics: Result<Pics>) -> Result<Value> {
    let pics = pics?;
    if !pics.is_empty() {
        if !matches!(m["op"].as_str(), Some("add" | "say")) {
            bail!("a picture goes with what you say to a job");
        }
        crate::pics::may_go(&[("claude".into(), pics.clone())]).await?;
    }
    post_with(m, pics).await
}
fn say(j: &mut Job, who: &str, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    if j.log.len() >= LINES {
        j.log.remove(0);
    }
    j.log.push(Line { who: who.into(), text: crate::permit::seen(text).chars().take(12_000).collect(), at: crate::usage::now() });
}
/// The summary is for the last turn only, so it's put by before the job is taken up again.
fn keep_report(j: &mut Job) {
    if let Some(s) = j.sum.take() {
        if j.reported.len() >= 10 {
            j.reported.remove(0);
        }
        j.reported.push(format!("{}\n{}", s.what, s.how).chars().take(4000).collect());
    }
}
fn end(j: &mut Job, how: &str, why: &str) {
    (j.st, j.how, j.why, j.ended) = (St::Done, how.into(), why.into(), crate::usage::now());
}

fn random(n: usize) -> String {
    let mut b = vec![0u8; n];
    // (without real randomness a token could be guessed: nothing may run then)
    getrandom::fill(&mut b).expect("no randomness from the system");
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn is_id(id: &str, first: char) -> bool {
    id.strip_prefix(first).is_some_and(|h| h.len() == 10 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

// ------------------------------------------------------------ the second lock ---

/// Claude Code's check asks about a step, before it's taken. For a search: what it's to leave out (`guard::narrowed`), which
/// the check hands back to Claude Code.
pub fn may(token: &str, v: &Value) -> Result<Option<String>> {
    let mut l = RUNS.lock().unwrap();
    let live = l.values_mut().find(|l| subtle::ConstantTimeEq::ct_eq(l.token.as_bytes(), token.as_bytes()).into()).context("no such job is running")?;
    if !v["agent"].is_null() {
        bail!("a job does its own work, without helpers");
    }
    let (tool, id) = (v["tool"].as_str().unwrap_or(""), v["id"].as_str().filter(|i| !i.is_empty()).context("it didn\u{2019}t say which step")?);
    guard::check(&live.root, &live.hide, live.work, tool, &v["input"])?;
    live.checked.insert(id.into(), tool.into());
    live.doing = step_words(tool, &v["input"]);
    crate::marks::refresh();
    Ok((tool == "Grep").then(|| guard::narrowed(tool, &v["input"], &live.hide)["glob"].as_str().unwrap_or("").to_string()))
}
/// Did it ask, and get a yes? Each yes counts once.
fn was_checked(id: &str, step: &str, tool: &str) -> bool {
    RUNS.lock().unwrap().get_mut(id).and_then(|l| l.checked.remove(step)).is_some_and(|t| t == tool)
}
fn send(id: &str, c: Cmd) -> bool {
    RUNS.lock().unwrap().get(id).is_some_and(|l| l.tx.send(c).is_ok())
}

// ------------------------------------------------------------ one after another ---

fn busy(s: &Store, group: &str) -> bool {
    s.jobs.iter().any(|j| j.group == group && !matches!(j.st, St::Queued | St::Done))
}
pub fn not_busy(group: &str) -> Result<()> {
    if read(|s| s.jobs.iter().any(|j| j.group == group && matches!(j.st, St::Planning | St::Working)))? {
        bail!("a job is running in that group: stop it first");
    }
    Ok(())
}
/// The next one makes its plan, if nothing else is going on in the group. (One that waits for its Go keeps the rest waiting, so
/// a list of jobs can't use the plan up with nobody there.)
fn pump(group: &str) {
    let r = change(|s| {
        if busy(s, group) || !s.projects.get(group).is_some_and(|p| p.held.is_empty() && !p.folder.is_empty()) {
            return Ok(None);
        }
        Ok(s.jobs.iter_mut().find(|j| j.group == group && j.st == St::Queued).map(|j| {
            j.st = St::Planning;
            j.id.clone()
        }))
    });
    match r {
        Ok(Some(id)) => run::go(id, false),
        Ok(None) => {}
        Err(e) => warn!("jobs: {e:#}"),
    }
    told();
}
/// Its turn is over.
fn over(id: &str, how: &str, why: &str) {
    let r = change(|s| {
        let j = s.jobs.iter_mut().find(|j| j.id == id).context("that job has gone")?;
        if how == "plan" {
            j.st = St::Plan;
        } else {
            end(j, how, why);
        }
        if j.st == St::Done && j.next.is_empty() {
            drop_pictures(&j.id);
            j.shots = 0;
        }
        // (something said just as the turn ended: it isn't lost)
        let mut again = false;
        if !j.next.is_empty() {
            match how {
                "plan" => (j.st, again) = (St::Planning, true),
                "done" => j.st = St::Queued,
                _ => {}
            }
        }
        let group = j.group.clone();
        if j.st == St::Queued {
            let at = s.jobs.iter().position(|j| j.id == id).context("that job has gone")?;
            front(&mut s.jobs, at);
        }
        if matches!(how, "limit" | "failed") {
            s.projects.entry(group.clone()).or_default().held = why.into();
        }
        Ok((group, again))
    });
    match r {
        Ok((g, again)) => {
            keep::note(&g, json!({"job": id, "what": "turn over", "how": how}));
            keep::tidy();
            if !again {
                nudge(id, &g, how);
            }
            if again {
                run::go(id.into(), false);
            }
            pump(&g);
        }
        Err(e) => warn!("jobs: {e:#}"),
    }
}

/// What the Companion and the bots say when a job's turn ends and something is left for the person. (What they stopped
/// themselves needs no telling. Allow or Deny has a card of its own.)
fn said_of(how: &str) -> Option<(&'static str, &'static str, bool)> {
    Some(match how {
        "plan" => ("the plan is ready. Press Go.", "curious", false),
        "done" => ("the job is done.", "happy", false),
        "steps" | "unanswered" => ("the job stopped and is waiting for you.", "curious", false),
        "limit" => ("the job stopped at your plan\u{2019}s limit.", "sad", true),
        "failed" => ("the job stopped with a problem.", "sad", true),
        _ => return None,
    })
}
/// Does this job still wait for the person? (If the list can't be read just now, it's left as it was.)
fn waits(id: &str) -> bool {
    let j = read(|s| s.jobs.iter().find(|j| j.id == id).map(|j| (j.clone(), s.projects.get(&j.group).is_some_and(|p| !p.held.is_empty()), s.jobs.iter().any(|o| o.group == j.group && o.at > j.ended))));
    j.map_or(true, |j| j.is_some_and(|(j, held, went_on)| needs(&j).is_some() || j.st == St::Done && match j.how.as_str() {
        // (till something more is asked for in that project)
        "steps" | "unanswered" => !went_on,
        // (till its project is let go on)
        "limit" | "failed" => held,
        _ => false,
    }))
}
/// What it's doing with this tool, such as "Editing ui.rs".
fn step_words(tool: &str, input: &Value) -> String {
    let file = input["file_path"].as_str().or(input["path"].as_str()).unwrap_or("").rsplit(['/', '\\']).next().unwrap_or("");
    let what = match tool {
        "Read" => "Reading",
        "Write" => "Writing",
        "Edit" | "MultiEdit" => "Editing",
        "Grep" | "Glob" => return "Searching".into(),
        _ => return String::new(),
    };
    if file.is_empty() { what.into() } else { format!("{what} {}", file.chars().take(40).collect::<String>()) }
}
/// What a group's jobs come to: one that waits for somebody comes first, then one that has just been done, then one at work.
pub fn doing(group: &str) -> Doing {
    let l = read(|s| s.jobs.iter().filter(|j| j.group == group).cloned().collect::<Vec<_>>()).unwrap_or_default();
    if let Some(j) = l.iter().rev().find(|j| matches!(j.st, St::Plan | St::Working | St::Done) && waits(&j.id)) {
        return Doing::Needs(format!("{} {:?} {} {}", j.id, j.st, j.ended, question(&j.id).map_or(0, |q| q.n)));
    }
    let now = crate::usage::now();
    if let Some(j) = l.iter().find(|j| j.st == St::Done && j.how == "done" && (0..crate::marks::DONE_S).contains(&(now - j.ended))) {
        return Doing::Done(format!("{} {}", j.id, j.ended));
    }
    let Some(j) = l.iter().find(|j| matches!(j.st, St::Working | St::Planning)) else { return Doing::Nothing };
    let step = RUNS.lock().unwrap().get(&j.id).map(|r| r.doing.clone()).unwrap_or_default();
    Doing::Working(if !step.is_empty() { step } else if j.st == St::Planning { "Making a Plan".into() } else { "Working".into() })
}
fn nudge(id: &str, group: &str, how: &str) {
    if how == "done" {
        crate::marks::later();
    }
    let Some((what, mood, bad)) = said_of(how) else { return };
    let name = taskgroups::leader(group).map_or_else(|| "Coding jobs".into(), |l| l.0);
    crate::peek::job(id, group, &job(id).map_or_else(|_| name.clone(), |j| j.text), how == "done", (&format!("{name}: {what}"), mood, bad));
}

/// Its group has gone, and its jobs with it: the copies and the log too. The project's folder is left as it is.
pub fn forget(group: &str) {
    let _ = read(|s| s.jobs.iter().filter(|j| j.group == group).for_each(|j| drop_pictures(&j.id)));
    let r = change(|s| {
        s.projects.remove(group);
        s.jobs.retain(|j| j.group != group);
        Ok(())
    });
    if let Err(e) = r {
        warn!("jobs: {e:#}");
    }
    if is_id(group, 't') {
        let _ = std::fs::remove_dir_all(dir().join(group));
        let _ = std::fs::remove_file(keep::log_file(group));
    }
    told();
}

// ------------------------------------------------------------ the page ---

fn question(id: &str) -> Option<Question> {
    RUNS.lock().unwrap().get(id).and_then(|l| l.question.clone())
}
/// What the person has to do about a job, if anything.
fn needs(j: &Job) -> Option<String> {
    if j.st == St::Plan {
        return Some("Press Go on the plan".into());
    }
    question(&j.id).map(|q| format!("Allow or Deny: {} {}", if q.new { "make" } else { "change" }, q.file))
}
fn brief(j: &Job) -> Value {
    json!({"id": j.id, "group": j.group, "text": j.text, "st": j.st, "own": j.own, "how": j.how, "why": j.why, "at": j.at, "ended": j.ended, "steps": j.plan.len(), "step": j.step, "now": j.step.checked_sub(1).and_then(|n| j.plan.get(n)), "needs": needs(j)})
}
/// All the groups that there are, with their projects and jobs.
pub fn state() -> Result<Value> {
    let s = read(Store::clone)?;
    let cfg = hub().cfg();
    let groups: Vec<Value> = taskgroups::names().into_iter().map(|(id, name)| {
        let p = s.projects.get(&id).cloned().unwrap_or_default();
        let lead = taskgroups::leader(&id).map(|l| crate::bots::name_of(&l.1, &cfg));
        let mut v = json!(p);
        (v["id"], v["name"], v["leader"]) = (json!(id), json!(name), json!(lead));
        v["project"] = json!(PathBuf::from(&p.folder).file_name().map(|n| n.to_string_lossy().into_owned()));
        v["jobs"] = s.jobs.iter().filter(|j| j.group == id).map(brief).collect();
        v
    }).collect();
    let needs: Vec<Value> = groups.iter().flat_map(|g| g["jobs"].as_array().into_iter().flatten().filter(|j| !j["needs"].is_null()).map(|j| json!({"job": j["id"], "text": j["text"], "group": g["id"], "name": g["name"], "what": j["needs"]}))).collect();
    Ok(json!({"groups": groups, "needs": needs, "efforts": EFFORTS}))
}
/// One job, with all that was said.
pub fn one(id: &str) -> Result<Value> {
    let j = job(id)?;
    let mut v = brief(&j);
    v["log"] = json!(j.log);
    v["plan"] = json!(j.plan);
    v["sum"] = json!(j.sum);
    v["model"] = json!(j.model);
    (v["use_model"], v["use_effort"]) = (json!(j.use_model), json!(j.use_effort));
    v["tokens"] = json!(j.tokens);
    v["undo"] = json!(j.rounds.iter().any(|r| r.files.iter().any(|f| !f.undone)));
    v["question"] = json!(question(id).map(|q| json!({"n": q.n, "file": q.file, "new": q.new, "runs": q.runs, "add": q.add, "gone": q.gone, "every": q.every, "lines": diff::shown(&q.lines), "secs": q.until.saturating_duration_since(Instant::now()).as_secs()})));
    Ok(v)
}
/// The jobs, of all the groups there are, with these words in their name, in what was asked or in what was reported.
fn search(q: &str) -> Result<Value> {
    let names = taskgroups::names();
    read(|s| find::find(&s.jobs, &names, q))
}
/// What a job has changed, file by file, against how each was before it.
pub fn changes(id: &str) -> Result<Value> {
    keep::changes(&job(id)?)
}

fn text(v: &Value, most: usize) -> Result<String> {
    let t: String = v.as_str().unwrap_or("").replace("\r\n", "\n").chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect();
    let t = t.trim().to_string();
    if t.chars().count() > most {
        bail!("that\u{2019}s too long: up to {most} characters");
    }
    Ok(t)
}
/// A model's name, as it may be handed to Claude Code; "" its own choice.
fn model_ok(m: &str) -> Result<()> {
    if m.len() > 60 || m.starts_with('-') || !m.chars().all(|c| c.is_ascii_alphanumeric() || "-._[]".contains(c)) {
        bail!("that isn\u{2019}t a model");
    }
    Ok(())
}
fn effort_ok(e: &str) -> Result<()> {
    if !e.is_empty() && !EFFORTS.contains(&e) {
        bail!("that isn\u{2019}t an effort");
    }
    Ok(())
}
/// What a job's next turn is run with: its own choice where it has one, else the project's.
fn chosen(p: &mut Project, j: &Job) {
    for (of, its, ok) in [(&mut p.model, &j.use_model, model_ok as fn(&str) -> Result<()>), (&mut p.effort, &j.use_effort, effort_ok)] {
        // (looked at again: the saved file is only a file)
        if !its.is_empty() && ok(its).is_ok() {
            of.clone_from(its);
        }
    }
}
/// DeskBudai's own folders, which can't be a project.
fn ours() -> Vec<PathBuf> {
    let mut l = vec![dir().with_file_name(""), crate::profiles::root()];
    l.extend(std::env::current_dir());
    l.extend(std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)));
    l.retain(|p| !p.as_os_str().is_empty());
    l
}
/// The folder to work in, looked at afresh each time.
fn root_of(group: &str) -> Result<PathBuf> {
    let f = project(group)?.folder;
    if f.is_empty() {
        bail!("choose the project\u{2019}s folder first");
    }
    guard::root(&f, &ours())
}

/// A job's words and the project's files go to Claude, so with Local Only on there are no jobs.
fn not_local_only() -> Result<()> {
    if hub().cfg().ai.local.only() {
        bail!("Local Only is on, and a coding job sends the project\u{2019}s files to Claude. Change it under AI and Usage, Local AI");
    }
    Ok(())
}

/// Something pressed on the app's page.
pub async fn post(v: &Value) -> Result<Value> {
    post_with(v, vec![]).await
}
/// The same with pictures, for `add` and `say`: only a Companion's chat box has those.
async fn post_with(v: &Value, pics: Pics) -> Result<Value> {
    let s = |k: &str| v[k].as_str().unwrap_or("");
    let (group, id) = (s("group").to_string(), s("job").to_string());
    let known = |g: &str| taskgroups::names().iter().any(|n| n.0 == g).then_some(()).context("that task group has gone");
    let mut made = Value::Null;
    match s("op") {
        // (the folder is only ever chosen in Windows' own window, never taken from what's sent here)
        "folder" => {
            known(&group)?;
            if let Some(f) = tokio::task::spawn_blocking(|| crate::render::pick_folder("Choose the project's folder")).await?? {
                let r = guard::root(&f, &ours())?;
                change(|s| {
                    if busy(s, &group) {
                        bail!("a job is under way: finish or stop it first");
                    }
                    for (g, p) in s.projects.iter().filter(|(g, p)| **g != group && !p.folder.is_empty()) {
                        // (a group that has gone keeps nobody out)
                        let Some((name, _)) = taskgroups::leader(g) else { continue };
                        let other = PathBuf::from(&p.folder);
                        let other = other.canonicalize().unwrap_or(other);
                        if other.starts_with(&r) || r.starts_with(&other) {
                            bail!("{name} works there already: each group has a folder of its own");
                        }
                    }
                    let p = s.projects.entry(group.clone()).or_default();
                    (p.folder, p.held) = (guard::plain(&r).to_string_lossy().into_owned(), String::new());
                    Ok(())
                })?;
                keep::note(&group, json!({"what": "folder chosen", "folder": guard::plain(&r)}));
                pump(&group);
            }
        }
        "set" => {
            known(&group)?;
            let notes = v.get("notes").map(|n| text(n, NOTES)).transpose()?;
            let hide = v.get("hide").map(|h| guard::clean_hide(&serde_json::from_value::<Vec<String>>(h.clone())?)).transpose()?;
            let model = v["model"].as_str();
            model.map(model_ok).transpose()?;
            let effort = v["effort"].as_str();
            effort.map(effort_ok).transpose()?;
            change(|s| {
                let p = s.projects.entry(group.clone()).or_default();
                notes.map(|n| p.notes = n);
                hide.map(|h| p.hide = h);
                model.map(|m| p.model = m.into());
                effort.map(|e| p.effort = e.into());
                v["own"].as_bool().map(|o| p.own = o);
                Ok(())
            })?;
            keep::note(&group, json!({"what": "settings", "own": v["own"], "model": v["model"], "effort": v["effort"], "hide": v["hide"]}));
        }
        "add" => {
            known(&group)?;
            root_of(&group)?;
            not_local_only()?;
            let t = text(&v["text"], JOB)?;
            if t.is_empty() {
                bail!("say what the job is");
            }
            let new = format!("j{}", random(5));
            let n = pics.len();
            hold(&new, pics)?;
            let added = change(|s| {
                if s.jobs.iter().filter(|j| j.group == group && j.st == St::Queued).count() >= WAITING {
                    bail!("that\u{2019}s as many jobs as can wait");
                }
                let own = v["own"].as_bool().unwrap_or_else(|| s.projects.get(&group).is_some_and(|p| p.own));
                let mut j = Job { id: new.clone(), group: group.clone(), text: t.clone(), own, at: crate::usage::now(), ..Default::default() };
                say(&mut j, "you", &t);
                attached(&mut j, n);
                s.jobs.push(j);
                Ok(())
            });
            if added.is_err() {
                drop_pictures(&new);
            }
            added?;
            keep::note(&group, json!({"job": new, "what": "added", "from": "app"}));
            made = json!(new);
            pump(&group);
        }
        // something more, said to a job: one that's done is taken up again, with a new plan
        "say" => {
            not_local_only()?;
            let t = text(&v["text"], JOB)?;
            if t.is_empty() {
                bail!("say what you\u{2019}d like");
            }
            let j = job(&id)?;
            if j.st == St::Done && !j.folder.is_empty() && root_of(&j.group)?.to_string_lossy() != j.folder {
                bail!("the group has another folder now: make a new job for it");
            }
            let n = pics.len();
            hold(&id, pics.clone())?;
            let st = change(|s| {
                let at = s.jobs.iter().position(|j| j.id == id).context("that job has gone")?;
                let j = &mut s.jobs[at];
                if j.next.len() >= 20 {
                    bail!("that\u{2019}s a lot to add: make a new job for it");
                }
                say(j, "you", &t);
                attached(j, n);
                j.next.push(t.clone());
                let was = j.st;
                match was {
                    St::Plan => j.st = St::Planning,
                    St::Done => {
                        keep_report(j);
                        (j.st, j.how, j.why) = (St::Queued, String::new(), String::new());
                        front(&mut s.jobs, at);
                    }
                    _ => {}
                }
                Ok(was)
            });
            if st.is_err() {
                sent(&id, &pics);
            }
            match st? {
                St::Plan => run::go(id.clone(), false),
                St::Planning | St::Working => {
                    send(&id, Cmd::Said);
                }
                St::Done => pump(&j.group),
                St::Queued => {}
            }
        }
        "go" => {
            let j = job(&id)?;
            root_of(&j.group)?;
            not_local_only()?;
            on_job(&id, |j| {
                if j.st != St::Plan {
                    bail!("that plan isn\u{2019}t waiting any more");
                }
                say(j, "you", "Go.");
                (j.st, j.step) = (St::Working, 0);
                Ok(())
            })?;
            keep::note(&j.group, json!({"job": id, "what": "go", "own": j.own, "from": "app"}));
            run::go(id.clone(), true);
        }
        "cancel" => {
            let g = on_job(&id, |j| {
                if !matches!(j.st, St::Plan | St::Queued) {
                    bail!("it isn\u{2019}t waiting any more");
                }
                say(j, "you", "Cancel.");
                j.next.clear();
                end(j, "cancelled", "");
                j.shots = 0;
                Ok(j.group.clone())
            })?;
            drop_pictures(&id);
            keep::note(&g, json!({"job": id, "what": "cancelled"}));
            pump(&g);
        }
        "stop" => {
            if !send(&id, Cmd::Stop) {
                bail!("it isn\u{2019}t running");
            }
        }
        "answer" => {
            let a = match s("answer") {
                "allow" => Answer::Allow,
                "deny" => Answer::Deny,
                "all" => Answer::All,
                _ => bail!("Allow or Deny"),
            };
            let n = v["n"].as_u64().unwrap_or(0);
            if question(&id).is_none_or(|q| q.n != n) || !send(&id, Cmd::Answer(n, a)) {
                bail!("that isn\u{2019}t waiting any more");
            }
        }
        "own" => {
            let on = v["on"].as_bool().context("on or off")?;
            let g = on_job(&id, |j| {
                j.own = on;
                Ok(j.group.clone())
            })?;
            keep::note(&g, json!({"job": id, "what": "work on its own", "on": on}));
        }
        // the model and the effort for this job alone, from its next turn
        "choose" => {
            let (model, effort) = (v["model"].as_str(), v["effort"].as_str());
            model.map(model_ok).transpose()?;
            effort.map(effort_ok).transpose()?;
            let g = on_job(&id, |j| {
                model.map(|m| j.use_model = m.into());
                effort.map(|e| j.use_effort = e.into());
                Ok(j.group.clone())
            })?;
            keep::note(&g, json!({"job": id, "what": "model and effort", "model": v["model"], "effort": v["effort"]}));
        }
        "first" => {
            change(|s| {
                let at = s.jobs.iter().position(|j| j.id == id && j.st == St::Queued).context("it isn\u{2019}t waiting any more")?;
                front(&mut s.jobs, at);
                Ok(())
            })?;
        }
        // after something went wrong: the next one may start
        "next" => {
            known(&group)?;
            root_of(&group)?;
            not_local_only()?;
            change(|s| {
                s.projects.entry(group.clone()).or_default().held.clear();
                Ok(())
            })?;
            pump(&group);
        }
        "remove" => {
            let j = job(&id)?;
            change(|s| {
                let at = s.jobs.iter().position(|j| j.id == id).context("that job has gone")?;
                if !matches!(s.jobs[at].st, St::Queued | St::Done) {
                    bail!("it\u{2019}s under way: stop it first");
                }
                s.jobs.remove(at);
                Ok(())
            })?;
            let _ = std::fs::remove_dir_all(dir().join(&j.group).join(&j.id));
            drop_pictures(&id);
        }
        "undo" => {
            not_busy(&job(&id)?.group)?;
            made = keep::undo(&id, v["file"].as_str(), v["force"] == true)?;
        }
        _ => bail!("unknown change"),
    }
    told();
    let mut out = state()?;
    out["made"] = made;
    Ok(out)
}
/// This one is the next to start.
fn front(l: &mut Vec<Job>, at: usize) {
    let j = l.remove(at);
    let to = l.iter().position(|x| x.group == j.group && x.st == St::Queued).unwrap_or(l.len());
    l.insert(to, j);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn who_is_next() {
        let j = |id: &str, group: &str, st: St| Job { id: id.into(), group: group.into(), st, ..Default::default() };
        let mut l = vec![j("a", "x", St::Done), j("b", "x", St::Queued), j("c", "y", St::Queued), j("d", "x", St::Queued)];
        front(&mut l, 3);
        assert_eq!(l.iter().map(|j| j.id.as_str()).collect::<String>(), "adbc");
        front(&mut l, 0);
        assert_eq!(l.iter().map(|j| j.id.as_str()).collect::<String>(), "adbc", "before those that wait");
        let mut s = Store { jobs: l, ..Default::default() };
        assert!(!busy(&s, "x"));
        s.jobs[1].st = St::Plan;
        assert!(busy(&s, "x") && !busy(&s, "y"), "one that waits for Go keeps the rest waiting");
    }
    #[test]
    fn what_is_nudged() {
        for how in ["plan", "done", "steps", "unanswered", "limit", "failed"] {
            assert!(said_of(how).is_some(), "{how}");
        }
        // (the person did these, so there's nothing to tell them)
        for how in ["stopped", "denied", "cancelled"] {
            assert!(said_of(how).is_none(), "{how}");
        }
    }
    #[test]
    fn a_jobs_own_model_and_effort() {
        let project = Project { model: "opus".into(), effort: "high".into(), ..Default::default() };
        let with = |m: &str, e: &str| {
            let mut p = project.clone();
            chosen(&mut p, &Job { use_model: m.into(), use_effort: e.into(), ..Default::default() });
            (p.model, p.effort)
        };
        assert_eq!(with("", ""), ("opus".into(), "high".into()), "the same as the project");
        assert_eq!(with("haiku", "max"), ("haiku".into(), "max".into()));
        assert_eq!(with("--dangerously-skip-permissions", "huge"), ("opus".into(), "high".into()), "a damaged file starts nothing odd");
        assert!(model_ok("claude-opus-5-6[1m]").is_ok() && model_ok("-x").is_err() && model_ok("a b").is_err() && model_ok(&"a".repeat(61)).is_err());
        assert!(effort_ok("xhigh").is_ok() && effort_ok("").is_ok() && effort_ok("High").is_err());
        // (a job saved before there was a choice)
        let j: Job = serde_json::from_str(r#"{"id":"j","model":"claude-x"}"#).unwrap();
        assert!(j.use_model.is_empty() && j.use_effort.is_empty());
    }
    #[test]
    fn ids_are_names_of_folders() {
        let id = format!("j{}", random(5));
        assert!(is_id(&id, 'j') && !is_id(&id, 't') && !is_id("j../../0123", 'j') && !is_id("", 'j'));
        assert_eq!(random(16).len(), 32);
    }
}
