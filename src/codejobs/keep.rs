//! What Undo needs, and the log. Before a change is let through, the file is copied as it stands (or it's noted that there was
//! none) into deskbot_jobs/<group>/<job>/, where no job can reach. After it, the file's fingerprint is kept, so that Undo can
//! tell whether somebody has changed it since.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tracing::warn;

use super::{Job, St, change, diff, dir, guard, job, on_job, project, read, root_of, say};

/// Copies are kept this long, this many turns and this much, for each group; the log for 90 days.
const DAYS: i64 = 30;
const ROUNDS: usize = 50;
const BYTES: u64 = 300 * 1024 * 1024;
const LOG_DAYS: i64 = 90;

/// One turn's changes.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Round {
    pub at: i64,
    pub files: Vec<Touched>,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Touched {
    /// from the project's folder
    pub file: String,
    /// its copy's name. None: there was no such file
    was: Option<String>,
    /// its fingerprint when the job had changed it. None: it was cut off in the middle
    after: Option<String>,
    /// somebody else changed it too, in between
    mixed: bool,
    /// the folders made for it, the innermost first
    dirs: Vec<String>,
    pub undone: bool,
}

fn print(p: &Path) -> Result<Option<String>> {
    match std::fs::read(p) {
        Ok(b) => Ok(Some(Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
fn copies(j: &Job) -> PathBuf {
    dir().join(&j.group).join(&j.id)
}

/// A turn that may change files begins.
pub fn round(id: &str) -> Result<()> {
    on_job(id, |j| {
        // (one that changed nothing makes way)
        j.rounds.retain(|r| !r.files.is_empty());
        j.rounds.push(Round { at: crate::usage::now(), files: vec![] });
        Ok(())
    })
}
/// The file is about to be changed: only with this written down may it be.
pub fn before(id: &str, root: &Path, step: &guard::Step) -> Result<()> {
    let j = job(id)?;
    let r = j.rounds.last().context("no turn to keep it with")?;
    if let Some(n) = r.files.iter().position(|f| f.file == step.rel) {
        // the copy from before this turn is there. Has anybody else been at it since our last change?
        let now = print(&step.path)?;
        return on_job(id, |j| {
            let f = &mut j.rounds.last_mut().context("no turn")?.files[n];
            f.mixed |= now != f.after;
            f.after = None;
            Ok(())
        });
    }
    let to = copies(&j);
    std::fs::create_dir_all(&to)?;
    let mut t = Touched { file: step.rel.clone(), ..Default::default() };
    if step.new {
        let mut d = step.path.parent();
        while let Some(p) = d.filter(|p| *p != root && !p.exists()) {
            t.dirs.push(p.strip_prefix(root)?.to_string_lossy().replace('\\', "/"));
            d = p.parent();
        }
    } else {
        let name = format!("{}-{}", j.rounds.len(), r.files.len());
        let b = std::fs::read(&step.path).context("reading it")?;
        crate::files::write_bytes(&to.join(&name), &b).context("keeping a copy")?;
        t.was = Some(name);
    }
    on_job(id, |j| {
        j.rounds.last_mut().context("no turn")?.files.push(t);
        Ok(())
    })
}
/// It has been changed.
pub fn after(id: &str, root: &Path, rel: &str) {
    let r = print(&root.join(rel)).and_then(|now| {
        on_job(id, |j| {
            if let Some(f) = j.rounds.last_mut().and_then(|r| r.files.iter_mut().find(|f| f.file == rel)) {
                f.after = now;
            }
            Ok(())
        })
    });
    if let Err(e) = r {
        warn!("jobs: a file's fingerprint: {e:#}");
    }
}

/// What a job has changed that hasn't been undone, against how it was before the job.
pub fn changes(j: &Job) -> Result<Value> {
    // (looked at only where the job itself may look)
    let root = guard::root(&j.folder, &super::ours());
    let hide = project(&j.group)?.hide;
    let mut had: Vec<&str> = vec![];
    let mut out = vec![];
    for f in j.rounds.iter().flat_map(|r| &r.files).filter(|f| !f.undone) {
        if had.contains(&f.file.as_str()) {
            continue; // (the first copy is how it was before the job)
        }
        had.push(&f.file);
        let old = f.was.as_ref().map(|n| std::fs::read(copies(j).join(n)).context("its copy has gone")).transpose();
        let new = root.as_ref().map_err(|e| anyhow::anyhow!("{e:#}")).and_then(|r| guard::check(r, &hide, false, "Read", &json!({"file_path": f.file}))).and_then(|s| match std::fs::read(&s.path) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        });
        let words = |b: Option<Vec<u8>>| String::from_utf8(b.unwrap_or_default()).ok();
        out.push(match (old, new) {
            (Ok(old), Ok(new)) => {
                let (made, gone) = (old.is_none(), new.is_none());
                match (words(old), words(new)) {
                    (Some(a), Some(b)) => {
                        let (l, add, less) = diff::of(&a, &b);
                        json!({"file": f.file, "new": made, "missing": gone, "add": add, "gone": less, "lines": diff::shown(&l)})
                    }
                    _ => json!({"file": f.file, "new": made, "missing": gone, "why": "It isn\u{2019}t a text file."}),
                }
            }
            (Err(e), _) | (_, Err(e)) => json!({"file": f.file, "why": format!("{e:#}")}),
        });
    }
    Ok(json!({"job": j.id, "files": out}))
}

/// Put files back as they were before the job's last turn that hasn't been undone (or only `file`, the last time it was changed).
/// Those that somebody has changed since are only named, and nothing is done, unless `force`.
pub fn undo(id: &str, file: Option<&str>, force: bool) -> Result<Value> {
    let j = job(id)?;
    let root = root_of(&j.group)?;
    if root.to_string_lossy() != j.folder {
        bail!("the group has another folder now, so this can\u{2019}t be undone");
    }
    let hide = project(&j.group)?.hide;
    let wanted = |f: &Touched| !f.undone && file.is_none_or(|x| x == f.file);
    let n = j.rounds.iter().rposition(|r| r.files.iter().any(wanted)).context("there\u{2019}s nothing to undo")?;
    // everything is looked at before anything is put back
    let mut todo = vec![];
    let mut since = vec![];
    for f in j.rounds[n].files.iter().filter(|f| wanted(f)) {
        // (as for a change by the job itself: the folder may have been swapped for a link meanwhile)
        let s = guard::check(&root, &hide, true, "Write", &json!({"file_path": f.file, "content": ""})).with_context(|| f.file.clone())?;
        if s.rel != f.file {
            bail!("{} leads somewhere else now", f.file);
        }
        let old = f.was.as_ref().map(|n| std::fs::read(copies(&j).join(n)).with_context(|| format!("the copy of {} has gone", f.file))).transpose()?;
        let now = print(&s.path)?;
        let back = old.as_ref().map(|b| Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect::<String>());
        if now != back && (f.mixed || f.after.is_none() || now != f.after) {
            since.push(f.file.clone());
        }
        todo.push((f, s.path, old));
    }
    if !since.is_empty() && !force {
        return Ok(json!({"since": since}));
    }
    let mut back = vec![];
    for (f, path, old) in todo {
        match old {
            Some(b) => {
                if let Some(d) = path.parent() {
                    std::fs::create_dir_all(d)?;
                }
                std::fs::write(&path, b).with_context(|| format!("putting {} back", f.file))?;
            }
            None => {
                if let Err(e) = std::fs::remove_file(&path)
                    && e.kind() != std::io::ErrorKind::NotFound
                {
                    return Err(e).with_context(|| format!("taking {} away", f.file));
                }
                // (only empty ones go)
                for d in &f.dirs {
                    let _ = std::fs::remove_dir(root.join(d));
                }
            }
        }
        // written down one at a time: it's true whatever happens to the next
        on_job(id, |j| {
            j.rounds[n].files.iter_mut().filter(|x| x.file == f.file).for_each(|x| x.undone = true);
            Ok(())
        })?;
        note(&j.group, json!({"job": id, "what": "undone", "file": f.file, "force": force}));
        back.push(f.file.clone());
    }
    on_job(id, |j| {
        say(j, "step", &format!("Undone: {}", back.join(", ")));
        Ok(())
    })?;
    Ok(json!({"undone": back}))
}

// ------------------------------------------------------------ how long it's kept ---

fn size(d: &Path) -> u64 {
    std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum()
}
/// The oldest jobs go when there are too many, and copies that are old or take up too much.
pub fn tidy() {
    let now = crate::usage::now();
    let Ok(jobs) = read(|s| s.jobs.iter().filter(|j| j.st == St::Done).cloned().collect::<Vec<_>>()) else { return };
    let mut groups: Vec<&str> = jobs.iter().map(|j| j.group.as_str()).collect();
    groups.sort_unstable();
    groups.dedup();
    let (mut gone, mut bare) = (vec![], vec![]);
    for g in groups {
        let mut l: Vec<&Job> = jobs.iter().filter(|j| j.group == g).collect();
        l.sort_by_key(|j| -j.ended);
        let (mut rounds, mut bytes) = (0, 0);
        for (n, j) in l.into_iter().enumerate() {
            rounds += j.rounds.len();
            bytes += size(&copies(j));
            if n >= super::KEPT_DONE {
                gone.push(j.clone());
            } else if !j.rounds.is_empty() && (now - j.ended > DAYS * 86400 || n > 0 && (rounds > ROUNDS || bytes > BYTES)) {
                bare.push(j.clone());
            }
        }
        trim_log(g, now);
    }
    if gone.is_empty() && bare.is_empty() {
        return;
    }
    let r = change(|s| {
        // (one may have been taken up again meanwhile)
        s.jobs.retain(|j| j.st != St::Done || !gone.iter().any(|g| g.id == j.id));
        s.jobs.iter_mut().filter(|j| j.st == St::Done && bare.iter().any(|b| b.id == j.id)).for_each(|j| j.rounds.clear());
        Ok(())
    });
    if r.is_ok() {
        for j in gone.iter().chain(&bare) {
            if !job(&j.id).is_ok_and(|j| !j.rounds.is_empty()) {
                let _ = std::fs::remove_dir_all(copies(j));
            }
        }
    }
}

// ------------------------------------------------------------ the log ---

pub fn log_file(group: &str) -> PathBuf {
    dir().join(format!("{group}.jsonl"))
}
/// A line in the group's log: what was done and to which file, never what's in it or what was said.
pub fn note(group: &str, mut v: Value) {
    v["at"] = json!(crate::usage::now());
    let r = std::fs::create_dir_all(dir()).and_then(|()| std::fs::OpenOptions::new().create(true).append(true).open(log_file(group))).and_then(|mut f| f.write_all(format!("{v}\n").as_bytes()));
    if let Err(e) = r {
        crate::link::warn_seldom("jobs log", format_args!("the jobs' log can't be written: {e}"));
    }
}
fn trim_log(group: &str, now: i64) {
    let f = log_file(group);
    let Ok(t) = std::fs::read_to_string(&f) else { return };
    let old = |l: &str| serde_json::from_str::<Value>(l).ok().and_then(|v| v["at"].as_i64()).is_none_or(|at| now - at > LOG_DAYS * 86400);
    if t.lines().next().is_some_and(old) {
        let kept: String = t.lines().filter(|l| !old(l)).map(|l| format!("{l}\n")).collect();
        let _ = crate::files::write(&f, &kept);
    }
}
