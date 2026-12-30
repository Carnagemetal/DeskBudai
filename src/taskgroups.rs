//! Task Groups: Companions and bots put together for a job, under a name. Starting one joins its Companions, gives each its
//! AI and its part of the job, and carries on the group's own chat; ending it puts them back as they were. (Not Intercom's
//! groups, which are only who a message goes to.) Kept beside each profile's settings (`deskbot_tasks.json`), with where
//! everyone was before, so that they can be put back after a restart too.
//!
//! Nobody's own settings are changed while a group is on: its AIs and its job are laid over them (`onto`).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Datelike, Local, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::{info, warn};

use crate::app::hub;
use crate::marks::{self, COLOURS, Faces};
use crate::{Config, ai, bots, companions, focus, gather, routines};
use deskbudai_desktop::group::{self, Cell};

/// One of a group: a Companion's or a bot's id, what it does there, and its AI for it ("": its own).
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Member {
    id: String,
    part: String,
    ai: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Group {
    id: String,
    name: String,
    job: String,
    /// the one that leads first
    who: Vec<Member>,
    /// how its Companions stand: "row", "two" (two high) or "apart"
    place: String,
    /// how the one that leads calls the others in: one of gather::FOR_TASKS, "surprise", or nothing
    call: String,
    /// open the chat box
    chat: bool,
    /// a routine's id
    routine: String,
    focus: bool,
    /// "Start" and "End" with its name, said to any of them
    voice: bool,
    /// it starts by itself at this time ("HH:MM"), on these days (0 is Monday)
    at: String,
    days: Vec<u8>,
    /// put everything back at the end
    back: bool,
    /// it ends after this many minutes without a question (0: never)
    idle: u32,
    /// Only Project Animations: none that are just for show while it's on
    calm: bool,
    /// which of marks::COLOURS is its own. None: one saved before there were any
    colour: Option<u8>,
    /// when it was last on, and the day it last started by itself
    last: i64,
    rang: String,
}
impl Default for Group {
    fn default() -> Self {
        Group { id: String::new(), name: String::new(), job: String::new(), who: vec![], place: "row".into(), call: String::new(), chat: true, routine: String::new(), focus: false, voice: true, at: String::new(), days: vec![], back: true, idle: 0, calm: false, colour: None, last: 0, rang: String::new() }
    }
}
/// Where a Companion was before: its window's corner, and those it was joined to.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Was {
    id: String,
    at: Option<(i32, i32)>,
    with: Vec<Cell>,
}
/// A group that's on.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Active {
    id: String,
    since: i64,
    /// those that came, the one that leads first
    who: Vec<String>,
    /// the AI each has for it, where that's not its own
    ais: BTreeMap<String, String>,
    was: Vec<Was>,
    /// the focus session is this group's
    focus: bool,
    /// when it was last asked something
    #[serde(skip)]
    used: i64,
    /// it's ending: they're going back
    #[serde(skip)]
    over: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Store {
    list: Vec<Group>,
    now: Vec<Active>,
    /// Companions that were away when their group ended: where each goes when it's back
    home: Vec<Was>,
    /// what their faces show about it
    faces: Faces,
}

const MOST: usize = 30;
const MOST_IN: usize = 24;
const NAME: usize = 24;
const JOB: usize = 600;
const PART: usize = 80;
const PLACES: [&str; 3] = ["row", "two", "apart"];
/// How long nobody has to have asked anything, in minutes.
const IDLE: [u32; 5] = [0, 30, 60, 120, 240];

fn file() -> PathBuf {
    hub().config_path().with_file_name("deskbot_tasks.json")
}
static KEPT: Mutex<Option<(PathBuf, Store)>> = Mutex::new(None);
/// The settings are read, so that there's somewhere to look; and there's at least one group.
static READY: AtomicBool = AtomicBool::new(false);
static ANY: AtomicBool = AtomicBool::new(false);
/// Read them, and look after those that start and end by themselves.
pub fn start() {
    READY.store(true, Relaxed);
    any_now();
    tokio::spawn(watch());
}
fn any_now() {
    ANY.store(read(|s| !s.list.is_empty()).unwrap_or(false), Relaxed);
}
/// Are there any? (A bot has a page for them once there are.)
pub fn any() -> bool {
    ANY.load(Relaxed)
}
/// (Nothing in here may ask the hub or the Companions for anything: they ask this.)
fn with<R>(f: impl FnOnce(&mut Store) -> Result<R>) -> Result<R> {
    if !READY.load(Relaxed) {
        return f(&mut Store::default());
    }
    let path = file();
    let mut k = KEPT.lock().unwrap();
    if k.as_ref().is_none_or(|k| k.0 != path) {
        let mut s: Store = crate::files::load(&path)?;
        s.list.retain(|g| is_id(&g.id));
        let now = crate::usage::now();
        s.now.iter_mut().for_each(|a| a.used = now);
        // (one that's on is one there is)
        let Store { list, now: on, .. } = &mut s;
        on.retain(|a| list.iter().any(|g| g.id == a.id));
        *k = Some((path, s));
    }
    f(&mut k.as_mut().context("not read")?.1)
}
fn read<R>(f: impl FnOnce(&Store) -> R) -> Option<R> {
    with(|s| Ok(f(s))).inspect_err(|e| crate::link::warn_seldom("task groups", format_args!("{e:#}"))).ok()
}
/// Change them and write it down: all of it or nothing.
fn change<R>(f: impl FnOnce(&mut Store) -> Result<R>) -> Result<R> {
    let path = file();
    with(|s| {
        let mut new = s.clone();
        let r = f(&mut new)?;
        crate::files::write(&path, &serde_json::to_string_pretty(&new)?).context("saving the task groups")?;
        *s = new;
        Ok(r)
    })
}
fn get(id: &str) -> Result<Group> {
    read(|s| s.list.iter().find(|g| g.id == id).cloned()).flatten().context("that task group has gone")
}
fn active(id: &str) -> Option<Active> {
    read(|s| s.now.iter().find(|a| a.id == id).cloned()).flatten()
}
/// The one that's on that this Companion or bot is in.
fn on_for(id: &str) -> Option<(Active, Group)> {
    read(|s| find(s, id)).flatten()
}
fn find(s: &Store, id: &str) -> Option<(Active, Group)> {
    let a = s.now.iter().find(|a| a.who.iter().any(|w| w == id))?;
    Some((a.clone(), s.list.iter().find(|g| g.id == a.id)?.clone()))
}
fn is_here(id: &str) -> bool {
    if companions::is(id) { hub().desk_ids().iter().any(|d| d == id) } else { hub().here(id) }
}
/// The one that leads: the first of them, or if that has gone away the next one there.
fn lead(a: &Active) -> String {
    a.who.iter().find(|i| is_here(i)).or(a.who.first()).cloned().unwrap_or_default()
}
/// The Companion that has the group's chat box: the first of those that are there.
fn front(a: &Active) -> Option<String> {
    a.who.iter().filter(|i| companions::is(i)).find(|i| is_here(i)).cloned()
}

// ------------------------------------------------------------ what it changes while it's on ---

/// It's in a group that's on.
/// It's in one that has Only Project Animations.
pub fn is_calm(id: &str) -> bool {
    on_for(id).is_some_and(|(_, g)| g.calm)
}
pub fn is_on(id: &str) -> bool {
    read(|s| s.now.iter().any(|a| a.who.iter().any(|w| w == id))).unwrap_or(false)
}
/// The colour it has: its own, or by its place in the list.
fn colour(s: &Store, g: &Group) -> u8 {
    let n = g.colour.map(usize::from).or_else(|| s.list.iter().position(|x| x.id == g.id)).unwrap_or(0);
    (n % COLOURS.len()) as u8
}
/// The first colour that no group has, for a new one.
fn free_colour(s: &Store) -> u8 {
    let used: Vec<u8> = s.list.iter().map(|g| colour(s, g)).collect();
    (0..COLOURS.len() as u8).min_by_key(|c| used.iter().filter(|u| *u == c).count()).unwrap_or(0)
}
/// The group that's on that this one is in: its id, name and colour, and what is to be shown.
pub fn mark_of(id: &str) -> Option<(String, String, u32, Faces)> {
    read(|s| find(s, id).filter(|(a, _)| !a.over).map(|(_, g)| (g.id.clone(), g.name.clone(), COLOURS[usize::from(colour(s, &g))].1, s.faces.clone()))).flatten()
}
pub fn faces() -> Faces {
    read(|s| s.faces.clone()).unwrap_or_default()
}
/// The AI this one has in the group it's in. None: its own.
pub fn ai_of(id: &str) -> Option<String> {
    read(|s| s.now.iter().find(|a| a.who.iter().any(|w| w == id)).and_then(|a| a.ais.get(id).cloned())).flatten()
}
/// "Use Gemini", said to one that's in a group: it's for as long as the group is on. False: it isn't in one.
pub fn use_ai(id: &str, p: &str) -> bool {
    change(|s| {
        let a = s.now.iter_mut().find(|a| a.who.iter().any(|w| w == id)).context("not in one")?;
        a.ais.insert(id.into(), p.into());
        Ok(())
    }).is_ok()
}
/// Its settings while it's in a group that's on: the AI it has there, and the job. Only the AI of the one that leads can have
/// anything done on this PC, and no more than it could anyway.
pub fn onto(id: &str, c: &mut Config) {
    let Some((a, g)) = on_for(id) else { return };
    if let Some(p) = a.ais.get(id) {
        c.ai.platform = p.clone();
    }
    if g.calm {
        c.idle.off = crate::config::IDLES.iter().chain(&crate::config::PLAYS).map(|i| i.to_string()).collect();
    }
    let leader = lead(&a);
    if leader != id {
        c.voice.ai_control = false;
    }
    let cfg = hub().cfg();
    let named: Vec<(String, String)> = a.who.iter().map(|i| (i.clone(), bots::name_of(i, &cfg))).collect();
    c.claude.system.push_str(&told(&g, id, &leader, &named));
}
/// What the AI of `me` is told. All on one line, as it's also given on a command line.
fn told(g: &Group, me: &str, leader: &str, named: &[(String, String)]) -> String {
    let part = |id: &str| g.who.iter().find(|m| m.id == id).map(|m| m.part.trim()).filter(|p| !p.is_empty());
    let mut t = format!(" You're in a group called {}, put together for a job.", g.name);
    if !g.job.trim().is_empty() {
        t += &format!(" The job: {}", stop(&g.job));
    }
    if let Some(p) = part(me) {
        t += &format!(" Your part in it: {}", stop(p));
    }
    let rest: Vec<String> = named.iter().filter(|n| n.0 != me).map(|n| part(&n.0).map_or(n.1.clone(), |p| format!("{} ({p})", n.1))).collect();
    if !rest.is_empty() {
        t += &format!(" With you: {}.", rest.join(", "));
    }
    match named.iter().find(|n| n.0 == leader) {
        Some(_) if leader == me => t += " You lead.",
        Some(n) => t += &format!(" {} leads.", n.1),
        None => {}
    }
    one_line(&t)
}
fn stop(t: &str) -> String {
    let t = t.trim();
    if t.ends_with(['.', '!', '?', ':']) { t.into() } else { format!("{t}.") }
}
fn one_line(t: &str) -> String {
    let t: String = t.chars().map(|c| if c.is_control() { ' ' } else if c == '"' { '\u{201d}' } else { c }).collect();
    let line = t.split_whitespace().collect::<Vec<_>>().join(" ");
    format!(" {line}")
}
/// This one's part: those with the same AI but another part aren't asked as one.
pub fn part_of(id: &str) -> String {
    on_for(id).and_then(|(_, g)| g.who.into_iter().find(|m| m.id == id)).map(|m| m.part).unwrap_or_default()
}

/// Who has the shared chat box when these are joined: whichever comes first in a group that's on.
pub fn host_in(cells: &[Cell]) -> Option<String> {
    let here = |i: &String| cells.iter().any(|c| c.0 == *i);
    read(|s| s.now.iter().filter(|a| !a.over).find_map(|a| a.who.iter().find(|i| here(i)).cloned())).flatten()
}
/// The order they answer in there.
pub fn order_in(host: &str) -> Option<Vec<String>> {
    read(|s| s.now.iter().find(|a| !a.over && a.who.iter().any(|w| w == host)).map(|a| a.who.clone())).flatten()
}
/// Which chat this one's questions belong to while it's in a group: the group's own, which is with whoever is in front; one
/// that isn't joined to that has its own part of it.
pub fn chat_of(id: &str) -> Option<String> {
    let at = if companions::is(id) { companions::host_of(id).unwrap_or_else(|| id.into()) } else { id.into() };
    let (a, _) = on_for(&at).filter(|a| !a.0.over)?;
    Some(if front(&a).as_deref() == Some(&at) { a.id } else { format!("{}_{at}", a.id) })
}
/// A question was asked on this one: its group is still being used.
pub fn used(id: &str) {
    let now = crate::usage::now();
    let _ = with(|s| {
        s.now.iter_mut().filter(|a| a.who.iter().any(|w| w == id)).for_each(|a| a.used = now);
        Ok(())
    });
}

// ------------------------------------------------------------ starting and ending ---

/// One starts or ends at a time.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
/// The one that's on its way in, for the bots' pages.
static COMING: Mutex<String> = Mutex::new(String::new());

/// The places of `n` of them, in the order they're in: the one in front first.
fn cells(place: &str, n: usize) -> Vec<(i32, i32)> {
    match place {
        "two" if n > 2 => {
            // (nothing may hang over an empty place, so an odd one goes in the bottom row)
            let top = n / 2;
            (0..n).map(|i| if i < top { (i as i32, 0) } else { ((i - top) as i32, 1) }).collect()
        }
        "two" => (0..n as i32).map(|i| (0, i)).collect(),
        _ => (0..n as i32).map(|i| (i, 0)).collect(),
    }
}
type Rect = (i32, i32, i32, i32);
fn hits(a: Rect, b: Rect) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}
/// Where the one in front goes, so that all of them are on its screen, and what they cover there.
fn fits(at: (i32, i32), side: i32, area: Rect, cells: &[(i32, i32)]) -> ((i32, i32), Rect) {
    let me = cells.first().copied().unwrap_or_default();
    let reach = |f: fn(&(i32, i32)) -> i32| {
        let l = || cells.iter().map(f);
        (l().min().unwrap_or(0), l().max().unwrap_or(0) + 1)
    };
    let ((l, r), (t, b)) = (reach(|c| c.0), reach(|c| c.1));
    let x = at.0.min(area.2 - (r - me.0) * side).max(area.0 + (me.0 - l) * side);
    let y = at.1.min(area.3 - (b - me.1) * side).max(area.1 + (me.1 - t) * side);
    ((x, y), (x + (l - me.0) * side, y + (t - me.1) * side, x + (r - me.0) * side, y + (b - me.1) * side))
}
/// The nearest place to `from` for something this big that's on the screen and clear of these.
fn clear(from: (i32, i32), (w, h): (i32, i32), area: Rect, taken: &[Rect]) -> Option<(i32, i32)> {
    let step = (w.min(h) / 6).max(8);
    let (mut best, mut far) = (None, i64::MAX);
    let mut y = area.1;
    while y + h <= area.3 {
        let mut x = area.0;
        while x + w <= area.2 {
            let d = i64::from(x - from.0).pow(2) + i64::from(y - from.1).pow(2);
            if d < far && !taken.iter().any(|t| hits((x, y, x + w, y + h), *t)) {
                (best, far) = (Some((x, y)), d);
            }
            x += step;
        }
        y += step;
    }
    best
}

/// Its window's corner, as it last said.
fn at_now(id: &str) -> Option<(i32, i32)> {
    let s = hub().desk_settings_of(id);
    Some((s["x"].as_i64()? as i32, s["y"].as_i64()? as i32))
}

/// Start it. Returns what there is to say about it.
pub async fn begin(id: &str) -> Result<String> {
    bots::check_pc()?;
    // (calling them takes a moment: it's seen through to its end, even if whoever asked has gone by then)
    let (id, me) = (id.to_string(), bots::asker());
    let go = async move { start_it(&id).await };
    match me {
        Some(me) => tokio::spawn(async move { bots::asked_on(&me, go).await }),
        None => tokio::spawn(go),
    }
    .await?
}
async fn start_it(id: &str) -> Result<String> {
    let _turn = TURN.lock().await;
    let g = get(id)?;
    if active(id).is_some() {
        return Ok(format!("{} is on already.", g.name));
    }
    let cfg = hub().cfg();
    let known = |i: &str| if companions::is(i) { companions::known(i) } else { bots::live(i).is_some() };
    let (who, away): (Vec<&Member>, Vec<&Member>) = g.who.iter().filter(|m| known(&m.id)).partition(|m| is_here(&m.id));
    if who.is_empty() {
        bail!("nobody in {} is here just now, so it can't start", g.name);
    }
    let name = |i: &str| bots::name_of(i, &cfg);
    let mut notes = vec![];
    let away: Vec<String> = away.iter().map(|m| name(&m.id)).collect();
    if !away.is_empty() {
        notes.push(format!("{} {} here, so it started without {}.", and(&away), if away.len() == 1 { "isn\u{2019}t" } else { "aren\u{2019}t" }, if away.len() == 1 { "that one" } else { "them" }));
    }
    let mut ais = BTreeMap::new();
    for m in who.iter().filter(|m| !m.ai.is_empty()) {
        if can(&cfg, &m.ai) {
            ais.insert(m.id.clone(), m.ai.clone());
        } else {
            notes.push(format!("{} isn\u{2019}t set up, so {} has its own AI.", ai::display_name(&m.ai), name(&m.id)));
        }
    }
    let ids: Vec<String> = who.iter().map(|m| m.id.clone()).collect();
    let desks: Vec<String> = ids.iter().filter(|i| companions::is(i)).cloned().collect();
    // where everyone is comes first: it's what has to be put back
    let homes: Vec<Was> = desks.iter().map(|i| Was { id: i.clone(), at: at_now(i), with: group::of(&cfg.desktop.groups, i).cloned().unwrap_or_default() }).collect();
    let now = crate::usage::now();
    let before = read(|s| (s.now.clone(), s.home.clone()));
    let left = change(|s| {
        let mut new = Active { id: g.id.clone(), since: now, who: ids.clone(), ais, used: now, ..Default::default() };
        for h in homes {
            // one that comes from another group goes back to where it was before that
            let had = s.now.iter_mut().find_map(|a| a.was.iter().position(|w| w.id == h.id).map(|n| a.was.remove(n)));
            let away = s.home.iter().position(|w| w.id == h.id).map(|n| s.home.remove(n));
            new.was.push(had.or(away).unwrap_or(h));
        }
        for a in &mut s.now {
            a.who.retain(|i| !ids.contains(i));
            a.ais.retain(|i, _| !ids.contains(i));
        }
        let left = over_with(s, now);
        // those that made room for one that's over now go back when this one ends
        for w in left.iter().flat_map(|a| &a.was) {
            if !new.was.iter().any(|x| x.id == w.id) {
                new.was.push(w.clone());
            }
        }
        s.now.push(new);
        Ok(left)
    })?;
    *COMING.lock().unwrap() = g.name.clone();
    tell_bots();
    info!("task group: started one, with {} of {}", ids.len(), g.who.len());
    let r = arrange(&g, &desks).await;
    let rest = *r.as_ref().unwrap_or(&Duration::ZERO);
    COMING.lock().unwrap().clear();
    if let Err(e) = r {
        // nobody has gone anywhere, and those that were joined still are
        let _ = companions::regroup(|l| *l = cfg.desktop.groups.clone());
        let _ = change(|s| {
            if let Some((now, home)) = before {
                (s.now, s.home) = (now, home);
            }
            Ok(())
        });
        all_told();
        return Err(e);
    }
    // the focus session goes with it
    if left.iter().any(|a| a.focus) && !g.focus && focus::running() {
        focus::set(Some(false));
    }
    if g.focus {
        let ours = !focus::running() || left.iter().any(|a| a.focus);
        if !focus::running() {
            focus::set(Some(true));
        }
        // (everyone's here by now: this only means that the session doesn't end with it)
        if let Err(e) = change(|s| {
            s.now.iter_mut().filter(|a| a.id == g.id).for_each(|a| a.focus = ours);
            Ok(())
        }) {
            warn!("task group: {e:#}");
        }
    }
    if let Some(f) = desks.first() {
        companions::chosen(f);
        if g.chat {
            let (f, id) = (f.clone(), g.id.clone());
            tokio::spawn(async move {
                // (once they've slid together)
                tokio::time::sleep(Duration::from_millis(900) + rest).await;
                if active(&id).is_none_or(|a| a.since != now) {
                    return; // (it was ended again)
                }
                let at = companions::host_of(&f).unwrap_or(f);
                hub().send_desk_to(&at, json!({"t": "desk_set", "chat": true}));
            });
        }
    }
    all_told();
    if !g.routine.is_empty() {
        if let Err(e) = routines::run_group(&g.routine) {
            notes.push(format!("Its routine didn\u{2019}t run: {e}."));
        }
    }
    let mut said = format!("{} is ready.", g.name);
    if ids.len() > 1 {
        said += &format!(" {} leads.", name(&ids[0]));
    }
    notes.insert(0, said);
    Ok(notes.join(" "))
}
/// Those with nobody left in them are over.
fn over_with(s: &mut Store, now: i64) -> Vec<Active> {
    let (left, on): (Vec<Active>, Vec<Active>) = std::mem::take(&mut s.now).into_iter().partition(|a| a.who.is_empty());
    s.now = on;
    s.list.iter_mut().filter(|g| left.iter().any(|a| a.id == g.id)).for_each(|g| g.last = now);
    left
}

/// Join its Companions as they're to stand (or take them apart), on one screen, and have the others make room. How long it is till
/// the one that leads has nothing more to do with calling them.
async fn arrange(g: &Group, desks: &[String]) -> Result<Duration> {
    let Some(lead) = desks.first() else { return Ok(Duration::ZERO) };
    let here = gather::ask(None).await;
    let me = here.iter().find(|h| h.id == *lead);
    let cfg = hub().cfg();
    let before = companions::groups_now(&cfg);
    let apart = g.place == "apart";
    let mut spots = cells(&g.place, desks.len());
    if let Some(h) = me.filter(|h| g.place == "row" && desks.len() as i32 * h.side > h.area.2 - h.area.0 && desks.len() > 1) {
        // (a row that long doesn't fit)
        if desks.len().div_ceil(2) as i32 * h.side <= h.area.2 - h.area.0 {
            spots = cells("two", desks.len());
        }
    }
    // it calls them first, and they set off as they hear it
    let mut rest = Duration::ZERO;
    let mut me = me.cloned();
    if let Some(h) = me.as_mut().filter(|_| desks.len() > 1 && !apart && !g.call.is_empty() && group::of(&before, lead).is_none()) {
        // (where there's room for all of them, before it starts)
        let (at, _) = fits(h.at, h.side, h.area, &spots);
        if at != h.at {
            hub().send_desk_to(lead, json!({"t": "group_go", "x": at.0, "y": at.1}));
            h.at = at;
            tokio::time::sleep(Duration::from_millis(700)).await;
        }
    }
    let me = me.as_ref();
    if let Some(h) = me.filter(|_| desks.len() > 1 && !g.call.is_empty()) {
        let left = here.iter().filter(|o| o.id != h.id && desks.contains(&o.id)).map(|o| (o.at.0 - h.at.0).signum()).sum::<i32>() < 0;
        rest = gather::call_them(h, &g.call, left && apart).await.unwrap_or_default();
    }
    companions::regroup(|groups| {
        for i in desks {
            group::leave(groups, i);
        }
        if !apart && desks.len() > 1 {
            groups.push(desks.iter().zip(&spots).map(|(i, c)| (i.clone(), c.0, c.1)).collect());
        }
    })?;
    let Some(me) = me else { return Ok(rest) };
    let mut moves: Vec<(String, (i32, i32))> = vec![];
    let mut taken: Vec<Rect> = vec![];
    if apart {
        // those that were joined stand clear of each other
        for h in desks.iter().filter_map(|i| here.iter().find(|h| h.id == *i)) {
            let gap = 24 * h.dpi as i32 / 96;
            let joined = group::of(&before, &h.id).is_some();
            let at = if joined { clear(h.at, (h.side, h.side), h.area, &taken).unwrap_or(h.at) } else { h.at };
            if at != h.at {
                moves.push((h.id.clone(), at));
            }
            taken.push((at.0 - gap, at.1 - gap, at.0 + h.side + gap, at.1 + h.side + gap));
        }
    } else {
        let (at, all) = fits(me.at, me.side, me.area, &spots);
        if at != me.at {
            moves.push((lead.clone(), at));
        }
        taken.push(all);
    }
    // the others make room, each with those it's joined to
    let after = companions::groups_now(&hub().cfg());
    let mut stood = vec![];
    for h in here.iter().filter(|h| !desks.contains(&h.id)) {
        let its = group::of(&after, &h.id);
        if its.is_some_and(|c| companions::host_of(&h.id).as_ref() != Some(&h.id) || c.iter().any(|c| desks.contains(&c.0))) {
            continue;
        }
        let l: Vec<(i32, i32)> = its.map_or(vec![(0, 0)], |g| {
            let mine = g.iter().find(|c| c.0 == h.id).map_or((0, 0), |c| (c.1, c.2));
            g.iter().map(|c| (c.1 - mine.0, c.2 - mine.1)).collect()
        });
        let (x0, y0) = (l.iter().map(|c| c.0).min().unwrap_or(0) * h.side, l.iter().map(|c| c.1).min().unwrap_or(0) * h.side);
        let (x1, y1) = ((l.iter().map(|c| c.0).max().unwrap_or(0) + 1) * h.side, (l.iter().map(|c| c.1).max().unwrap_or(0) + 1) * h.side);
        let its = (h.at.0 + x0, h.at.1 + y0, h.at.0 + x1, h.at.1 + y1);
        if taken.iter().any(|t| hits(*t, its)) {
            if let Some((x, y)) = clear((its.0, its.1), (x1 - x0, y1 - y0), h.area, &taken) {
                stood.push(Was { id: h.id.clone(), at: Some(h.at), with: vec![] });
                moves.push((h.id.clone(), (x - x0, y - y0)));
                taken.push((x, y, x + x1 - x0, y + y1 - y0));
                continue;
            }
        }
        taken.push(its);
    }
    if !stood.is_empty() {
        change(|s| {
            // (one that made room for another group already goes back to where it was before that)
            stood.retain(|w| !s.now.iter().any(|a| a.was.iter().any(|x| x.id == w.id)));
            s.now.iter_mut().filter(|a| a.id == g.id).for_each(|a| a.was.append(&mut stood));
            Ok(())
        })?;
    }
    if rest > Duration::ZERO && moves.iter().any(|m| m.0 == *lead) {
        // (it can't go anywhere until it's done calling)
        tokio::time::sleep(std::mem::take(&mut rest)).await;
    }
    for (i, (x, y)) in moves {
        hub().send_desk_to(&i, json!({"t": "group_go", "x": x, "y": y}));
    }
    Ok(rest)
}

/// End it, and put everything back. Returns what there is to say about it.
pub async fn finish(id: &str) -> Result<String> {
    bots::check_pc()?;
    let _turn = TURN.lock().await;
    stop_it(id)
}
/// (With `TURN` held.)
fn stop_it(id: &str) -> Result<String> {
    let g = get(id)?;
    let Some(a) = active(id) else { return Ok(format!("{} isn\u{2019}t on.", g.name)) };
    // from here on the box is the usual one's again
    with(|s| {
        s.now.iter_mut().filter(|a| a.id == id).for_each(|a| a.over = true);
        Ok(())
    })?;
    let mut homes = vec![];
    if g.back {
        // those another group has now stay with it (and what they go back to is there too)
        let busy: Vec<String> = read(|s| s.now.iter().filter(|x| x.id != a.id).flat_map(|x| x.who.clone()).collect()).unwrap_or_default();
        let r = companions::regroup(|groups| put_back(groups, &a.was, &a.who, &busy));
        if let Err(e) = r {
            still_on();
            return Err(e);
        }
        homes = a.was.iter().filter(|w| !busy.contains(&w.id)).cloned().collect();
    }
    let now = crate::usage::now();
    change(|s| {
        s.now.retain(|x| x.id != id);
        s.list.iter_mut().filter(|x| x.id == id).for_each(|x| x.last = now);
        s.home.retain(|w| !homes.iter().any(|h| h.id == w.id));
        s.home.extend(homes.iter().filter(|w| w.at.is_some() && !is_here(&w.id)).cloned());
        s.home.truncate(100);
        Ok(())
    }).inspect_err(|_| still_on())?;
    if a.focus && focus::running() {
        focus::set(Some(false));
    }
    if g.back {
        for w in &homes {
            go_home(w);
        }
    } else {
        // each keeps the AI it had there (the first bot's is everyone's usual one, so that stays)
        let several = companions::several();
        for (i, p) in a.ais.iter().filter(|(i, _)| if companions::is(i) { several } else { *i != bots::MAIN }) {
            if let Err(e) = bots::use_ai(i, p) {
                warn!("task group: {e:#}");
            }
        }
    }
    info!("task group: ended one");
    all_told();
    Ok(if g.back { format!("{} has ended. Everything is back as it was.", g.name) } else { format!("{} has ended.", g.name) })
}
/// It couldn't be ended.
fn still_on() {
    let _ = with(|s| {
        s.now.iter_mut().for_each(|a| a.over = false);
        Ok(())
    });
}
/// The groups they (`who`) were joined in before, as far as those in them are free (`busy`: with another group now) and haven't
/// been joined to anyone else since.
fn put_back(groups: &mut Vec<Vec<Cell>>, was: &[Was], who: &[String], busy: &[String]) {
    let ours = |i: &str| was.iter().any(|w| w.id == i);
    let moved = |i: &str, groups: &[Vec<Cell>], with: &[Cell]| group::of(groups, i).is_some_and(|g| g.iter().any(|c| !ours(&c.0) && !with.iter().any(|w| w.0 == c.0)));
    let mut done: Vec<Vec<Cell>> = vec![];
    for w in was.iter().filter(|w| !w.with.is_empty()) {
        if done.iter().any(|d| d.iter().any(|c| c.0 == w.id)) {
            continue;
        }
        let g: Vec<Cell> = w.with.iter().filter(|c| !busy.contains(&c.0) && (ours(&c.0) || !moved(&c.0, groups, &w.with)) && !done.iter().any(|d| d.iter().any(|x| x.0 == c.0))).cloned().collect();
        done.push(g);
    }
    // (those that only made room are left as they are)
    for i in who.iter().filter(|i| !busy.contains(i)).chain(done.iter().flatten().map(|c| &c.0)) {
        group::leave(groups, i);
    }
    for mut g in done {
        group::tidy(&mut g);
        if g.len() > 1 {
            groups.push(g);
        }
    }
}
/// It goes back to where it was. (One that's joined to another keeps to its place beside that one.)
fn go_home(w: &Was) {
    if let Some((x, y)) = w.at.filter(|_| companions::host_of(&w.id).is_none_or(|h| h == w.id)) {
        hub().send_desk_to(&w.id, json!({"t": "group_go", "x": x, "y": y}));
    }
}
/// Companion or bot `me` has just connected.
pub fn arrived(me: &str) {
    if !companions::is(me) {
        hub().send_to(me, for_bot(me));
        return;
    }
    if read(|s| s.home.iter().any(|w| w.id == me)) != Some(true) {
        return;
    }
    let w = change(|s| Ok(s.home.iter().position(|w| w.id == me).map(|n| s.home.remove(n))));
    if let Ok(Some(w)) = w {
        if on_for(me).is_none() {
            go_home(&w);
        }
    }
}

/// Its name was pressed: started, or ended if it's on.
pub async fn toggle(id: &str) -> Result<String> {
    if active(id).is_some() { finish(id).await } else { begin(id).await }
}

/// "Start Coding" or "End Coding", and nothing else: whether it's to start, and which.
pub fn heard(text: &str) -> Option<(bool, String)> {
    let said = routines::plain(text);
    read(|s| said_in(&s.list, &said)).flatten()
}
fn said_in(l: &[Group], said: &str) -> Option<(bool, String)> {
    let (start, name) = said.strip_prefix("start ").map(|n| (true, n)).or(said.strip_prefix("end ").map(|n| (false, n)))?;
    l.iter().find(|g| g.voice && routines::plain(&g.name) == name).map(|g| (start, g.id.clone()))
}
/// One was started or ended somewhere (`by`: where): those in it that weren't asked hear of it too.
pub fn word(id: &str, by: Option<&str>, text: &str) {
    let mut to: Vec<String> = active(id).map(|a| a.who).or_else(|| get(id).ok().map(|g| g.who.into_iter().map(|m| m.id).collect())).unwrap_or_default();
    let box_of = |i: &String| if companions::is(i) { companions::host_of(i).unwrap_or_else(|| i.clone()) } else { i.clone() };
    to = to.iter().map(box_of).collect();
    if to.iter().all(|i| !is_here(i)) {
        to.extend(hub().lead_desk());
    }
    let mut had: Vec<String> = by.map(|b| box_of(&b.to_string())).into_iter().collect();
    for i in to {
        if had.contains(&i) {
            continue;
        }
        let m = json!({"t": "toast", "text": text, "private": true});
        if companions::is(&i) { hub().send_desk_to(&i, m) } else { hub().send_to(&i, m) };
        had.push(i);
    }
}

/// What comes from a Companion's menu or chat box, or a bot's Task Groups page.
pub async fn from_device(me: &str, m: &Value) {
    let id = m["id"].as_str().unwrap_or("");
    let r = match m["do"].as_str().unwrap_or("") {
        "start" => begin(id).await,
        "end" => finish(id).await,
        "save" if companions::is(me) => return sketch(me),
        "edit" if companions::is(me) => return open_at(json!({"open": id})),
        _ => return,
    };
    let (text, bad) = match r {
        Ok(t) => (t, false),
        Err(e) => (sentence(&format!("{e:#}")), true),
    };
    let m = json!({"t": if bad { "error" } else { "toast" }, "text": text});
    if companions::is(me) {
        hub().send_desk_to(&companions::host_of(me).unwrap_or_else(|| me.into()), m);
    } else {
        hub().send_to(me, m);
    }
    if !bad {
        word(id, Some(me), &text);
    }
}

// ------------------------------------------------------------ by itself ---

/// Is it time for this one to start? Up to five minutes late, and once a day.
fn due(g: &Group, now: DateTime<Local>) -> bool {
    let Some((h, m)) = g.at.split_once(':').and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?))) else { return false };
    let late = (now.hour() * 60 + now.minute()) as i64 - (h * 60 + m) as i64;
    (0..5).contains(&late) && g.days.contains(&(now.weekday().num_days_from_monday() as u8)) && g.rang != now.format("%Y-%m-%d").to_string()
}
/// Start those whose time has come, and end those that nobody has used for a while.
async fn watch() {
    loop {
        tokio::time::sleep(Duration::from_secs(if cfg!(feature = "test-switches") { 1 } else { 15 })).await;
        if crate::profiles::out() {
            continue;
        }
        let now = Local::now();
        let l: Vec<Group> = read(|s| s.list.iter().filter(|g| due(g, now)).cloned().collect()).unwrap_or_default();
        for g in l {
            let day = now.format("%Y-%m-%d").to_string();
            if change(|s| {
                s.list.iter_mut().filter(|x| x.id == g.id).for_each(|x| x.rang = day.clone());
                Ok(())
            }).is_err() || active(&g.id).is_some() {
                continue;
            }
            match begin(&g.id).await {
                Ok(t) => word(&g.id, None, &t),
                Err(e) => crate::extras::tell(&format!("{} didn\u{2019}t start: {e:#}.", g.name), "sad", true),
            }
        }
        let t = now.timestamp();
        let idle: Vec<Group> = read(|s| s.now.iter().filter_map(|a| s.list.iter().find(|g| g.id == a.id && g.idle > 0 && t - a.used >= i64::from(g.idle) * 60)).cloned().collect()).unwrap_or_default();
        for g in idle {
            if let Ok(t) = finish(&g.id).await {
                word(&g.id, None, &format!("{t} Nobody had used it for a while."));
            }
        }
    }
}

// ------------------------------------------------------------ telling them ---

fn all_told() {
    companions::names_and_ais();
    // (and the jobs under each group go by its name too)
    crate::codejobs::told();
    let cfg = hub().cfg();
    for id in bots::ids() {
        hub().send_to(&id, json!({"t": "ai", "name": ai::display_name(&bots::cfg_for(&id, cfg.clone()).ai.platform)}));
    }
    tell_bots();
    marks::refresh();
    hub().tell_idle();
    hub().tell_bot_shows();
    hub().event(json!({"k": "state"}));
}
pub fn tell_bots() {
    for id in bots::ids() {
        if hub().here(&id) {
            hub().send_to(&id, for_bot(&id));
        }
    }
}
fn and(l: &[String]) -> String {
    match l {
        [] => String::new(),
        [a] => a.clone(),
        [a @ .., b] => format!("{} and {b}", a.join(", ")),
    }
}
fn sentence(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect::<String>() + ".").unwrap_or_default()
}
fn clock(t: i64) -> String {
    DateTime::from_timestamp(t, 0).map(|t| t.with_timezone(&Local).format("%H:%M").to_string()).unwrap_or_default()
}
/// The eyes of a Companion or a bot, as it has them: the colour (-1: its style's own) and the style.
fn eyes(id: &str, cfg: &Config) -> (i64, i64, bool) {
    let s = if companions::is(id) { hub().desk_settings_of(id) } else { hub().board(id).map(|b| b["settings"].clone()).unwrap_or_default() };
    let eye = companions::list(cfg).into_iter().find(|c| c.id == id).and_then(|c| c.eye).map(i64::from).or(s["eye"].as_i64()).unwrap_or(-1);
    (eye, s["theme"].as_i64().unwrap_or(2), s["upright"] == true)
}
/// What a bot's Task Groups page shows.
fn for_bot(me: &str) -> Value {
    let cfg = hub().cfg();
    // (one that may not show private things has none of it)
    let Some((list, now)) = read(|s| (s.list.clone(), s.now.clone())).filter(|_| bots::get(me).is_some_and(|b| b.private)) else { return json!({"t": "tgroups", "l": [], "no": true}) };
    let l: Vec<Value> = list.iter().take(MOST).map(|g| {
        let others = g.who.iter().filter(|m| m.id != me).count();
        let of = match (g.who.len() != others, others) {
            (true, 0) => "this bot".to_string(),
            (true, n) => format!("{n} and this bot"),
            (_, n) => n.to_string(),
        };
        json!({"id": g.id, "name": g.name, "of": of, "on": now.iter().any(|a| a.id == g.id)})
    }).collect();
    // the one it's in itself, or the last one that was started
    let on = now.iter().filter(|a| !a.over).max_by_key(|a| (a.who.iter().any(|w| w == me), a.since)).and_then(|a| {
        let g = list.iter().find(|g| g.id == a.id)?;
        let who: Vec<Value> = a.who.iter().take(6).map(|i| {
            let e = eyes(i, &cfg);
            json!({"name": bots::name_of(i, &cfg), "eye": e.0, "theme": e.1})
        }).collect();
        let mut lead = if a.who.len() > 1 { format!("{} leads \u{b7} on since {}", bots::name_of(&lead(a), &cfg), clock(a.since)) } else { format!("On since {}", clock(a.since)) };
        if a.who.len() > who.len() {
            lead += &format!(" \u{b7} and {} more", a.who.len() - who.len());
        }
        Some(json!({"id": g.id, "name": g.name, "who": who, "line": lead, "in": a.who.iter().any(|w| w == me)}))
    });
    json!({"t": "tgroups", "l": l, "on": on, "coming": *COMING.lock().unwrap(), "private": true})
}
/// What the Companions' menus and chat box show: every group, and for each Companion the one it's in.
pub fn for_desks(cfg: &Config) -> Value {
    let Some((list, now)) = read(|s| (s.list.clone(), s.now.clone())) else { return json!([]) };
    list.iter().map(|g| {
        let on = now.iter().find(|a| a.id == g.id && !a.over);
        let who: Vec<String> = on.map_or_else(|| g.who.iter().map(|m| m.id.clone()).collect(), |a| a.who.clone()).iter().map(|i| bots::name_of(i, cfg)).collect();
        json!({"id": g.id, "name": g.name, "who": and(&who), "on": on.is_some(), "since": on.map_or(0, |a| a.since)})
    }).collect()
}
/// The group this Companion is in, and the name its chat is kept under.
pub fn for_desk(me: &str, cfg: &Config) -> Value {
    let at = companions::host_of(me).unwrap_or_else(|| me.into());
    let (Some((a, g)), Some(chat)) = (on_for(&at).filter(|a| !a.0.over), chat_of(me)) else { return Value::Null };
    json!({"id": g.id, "name": g.name, "chat": chat, "since": a.since, "lead": bots::name_of(&lead(&a), cfg), "many": a.who.len(), "calm": g.calm})
}

// ------------------------------------------------------------ the app ---

/// A new one, from those that are joined to `me`: it's filled in on the app's page, and only saved from there.
static DRAFT: Mutex<Option<Value>> = Mutex::new(None);
fn sketch(me: &str) {
    let cfg = hub().cfg();
    let groups = companions::groups_now(&cfg);
    let Some(host) = companions::host_of(me) else { return };
    let two = group::of(&groups, me).is_some_and(|g| g.iter().any(|c| c.2 != g[0].2));
    let g = Group { who: companions::members(&host).into_iter().map(|id| Member { id, ..Default::default() }).collect(), place: if two { "two" } else { "row" }.into(), ..Default::default() };
    open_at(json!({"new": g}));
}
fn open_at(what: Value) {
    *DRAFT.lock().unwrap() = Some(what);
    hub().event(json!({"k": "state"}));
    crate::app::open_window(hub().cfg().app.port);
}
/// The page is to come up by itself: a group was made or is to be changed from a Companion.
pub fn waiting() -> bool {
    DRAFT.lock().unwrap().is_some()
}

/// The groups that run a routine, in a saved file, for the Restore card: each one's name, and which.
pub fn told_of(file: &Value) -> Vec<(String, String)> {
    let one = |g: &Value| {
        let r = g["routine"].as_str().filter(|r| !r.is_empty())?;
        let at = g["at"].as_str().filter(|a| !a.is_empty()).map(|a| format!(" by itself at {a}")).unwrap_or_default();
        Some((g["name"].as_str().unwrap_or("").to_string(), format!("Starts a routine{at} ({r})")))
    };
    file["list"].as_array().into_iter().flatten().filter_map(one).collect()
}
/// A saved file without what's on: that belongs to the moment it was saved in.
pub fn for_backup(mut file: Value) -> Value {
    if let Some(m) = file.as_object_mut() {
        m.remove("now");
        m.remove("home");
        // (somebody else may have made the backup)
        if let Some(l) = m.get_mut("list").and_then(Value::as_array_mut) {
            l.retain(|g| g["id"].as_str().is_some_and(is_id));
        }
    }
    file
}

/// For a backup: `groups` (those that are joined, as they're saved) as they were before the groups that are on, and where each
/// window stood.
pub fn before(groups: &mut Value) -> Vec<(String, (i32, i32))> {
    let on: Vec<Active> = read(|s| s.now.iter().filter(|a| s.list.iter().any(|g| g.id == a.id && g.back)).cloned().collect()).unwrap_or_default();
    if let Ok(mut l) = serde_json::from_value::<Vec<Vec<Cell>>>(groups.clone()) {
        for (n, a) in on.iter().enumerate() {
            let busy: Vec<String> = on[n + 1..].iter().flat_map(|x| x.who.clone()).collect();
            put_back(&mut l, &a.was, &a.who, &busy);
        }
        if !on.is_empty() {
            *groups = json!(l);
        }
    }
    on.iter().flat_map(|a| &a.was).filter_map(|w| Some((w.id.clone(), w.at?))).collect()
}

/// (id, name) of every group, for the NFC page and the buttons.
pub fn names() -> Vec<(String, String)> {
    read(|s| s.list.iter().map(|g| (g.id.clone(), g.name.clone())).collect()).unwrap_or_default()
}
/// A group's name, and which of it leads (the first that's here).
pub fn leader(id: &str) -> Option<(String, String)> {
    let g = get(id).ok()?;
    let who = active(id).map(|a| lead(&a)).or_else(|| g.who.iter().find(|m| is_here(&m.id)).or(g.who.first()).map(|m| m.id.clone()))?;
    Some((g.name, who))
}
/// Is one called that? Nothing else that can be called out may be too.
pub fn not_one(name: &str) -> Result<()> {
    let n = routines::plain(name);
    if read(|s| s.list.iter().any(|g| routines::plain(&g.name) == n)).unwrap_or(false) {
        bail!("you have a task group called {name}: choose another name");
    }
    Ok(())
}
/// Neither may a routine run on "Start" or "End" and a group's name.
pub fn not_said(phrase: &str) -> Result<()> {
    if heard(phrase).is_some() {
        bail!("\u{201c}{phrase}\u{201d} starts or ends a task group: choose something else to say");
    }
    Ok(())
}
/// A name for a group that can be said, and that nothing else goes by.
fn good_name(v: &str, id: &str, voice: bool) -> Result<String> {
    let n = bots::clean(&json!(v), NAME);
    let p = routines::plain(&n);
    if p.is_empty() {
        bail!("give the group a name");
    }
    let same = |x: &str| routines::plain(x) == p;
    if crate::askall::taken(&n) || ["everyone", "everybody"].contains(&p.as_str()) {
        bail!("\u{201c}{n}\u{201d} is for asking all of them, or an AI: choose another name");
    }
    if read(|s| s.list.iter().any(|g| g.id != id && same(&g.name))).unwrap_or(false) {
        bail!("there's a task group called {n} already");
    }
    let cfg = hub().cfg();
    if companions::list(&cfg).iter().any(|c| same(&companions::name(&c.id, &cfg))) || bots::all().iter().any(|b| same(&b.room) || same(&bots::name_of(&b.id, &cfg))) {
        bail!("a bot, a Companion or a room is called {n}: choose another name");
    }
    crate::intercom::not_a_group(&n)?;
    if let Some(r) = routines::says(&[format!("start {p}"), format!("end {p}"), p.clone()]) {
        bail!("the routine {r} runs on that: choose another name");
    }
    if voice {
        if let Some(t) = does_already(&p) {
            bail!("\u{201c}{t}\u{201d} does something else already: choose another name, or switch By Voice off");
        }
        if crate::apps::known().is_some_and(|k| k.1.iter().any(|a| same(&a.name))) {
            bail!("\u{201c}Start {n}\u{201d} opens the app called {n}: choose another name, or switch By Voice off");
        }
    }
    Ok(n)
}
/// "Start timer" and the like are commands of their own.
fn does_already(p: &str) -> Option<String> {
    use crate::voicecmd::{Cmd, parse};
    let now = Local::now();
    [format!("start {p}"), format!("end {p}")].into_iter().find(|t| {
        !matches!(parse(t), None | Some(Cmd::Open(_) | Cmd::Close(_) | Cmd::PlayGame(_))) || crate::local::parse(t, now).is_some() || crate::intercom::heard(t).is_some() || crate::links::heard(t).is_some()
    })
}

/// A group from the page, checked.
fn clean(v: &Value, before: Option<&Group>) -> Result<Group> {
    let mut g: Group = serde_json::from_value(v.clone()).context("that isn't filled in as it should be")?;
    let text = |t: &str, most: usize| t.replace(['\r', '\n', '\t'], " ").chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(most).collect::<String>();
    g.id = before.map_or_else(new_id, |b| b.id.clone());
    (g.last, g.rang) = before.map_or((0, String::new()), |b| (b.last, b.rang.clone()));
    g.name = good_name(&g.name, &g.id, g.voice)?;
    g.job = text(&g.job, JOB);
    let cfg = hub().cfg();
    let mut had: Vec<String> = vec![];
    g.who.retain(|m| {
        let known = if companions::is(&m.id) { companions::known(&m.id) } else { bots::get(&m.id).is_some() };
        let new = known && !had.contains(&m.id);
        had.push(m.id.clone());
        new
    });
    if g.who.is_empty() {
        bail!("add a Companion or a bot to the group");
    }
    if g.who.len() > MOST_IN {
        bail!("a group can have up to {MOST_IN}");
    }
    for m in &mut g.who {
        m.part = text(&m.part, PART);
        let kept = before.is_some_and(|b| b.who.iter().any(|o| o.id == m.id && o.ai == m.ai));
        if !m.ai.is_empty() && !kept && !can(&cfg, &m.ai) {
            bail!("set {} up under AI and Usage first", ai::display_name(&m.ai));
        }
    }
    if !PLACES.contains(&g.place.as_str()) {
        g.place = "row".into();
    }
    if g.call != "surprise" && !gather::FOR_TASKS.iter().any(|c| c.0 == g.call) {
        g.call.clear();
    }
    if !IDLE.contains(&g.idle) {
        g.idle = 0;
    }
    if !g.routine.is_empty() && !routines::names().iter().any(|r| r.0 == g.routine) {
        bail!("that routine has gone: choose another");
    }
    g.colour = g.colour.filter(|c| usize::from(*c) < COLOURS.len()).or(before.and_then(|b| b.colour));
    g.days.retain(|d| *d < 7);
    g.days.sort_unstable();
    g.days.dedup();
    if !g.at.is_empty() {
        let at = chrono::NaiveTime::parse_from_str(&g.at, "%H:%M").ok().context("that isn't a time")?;
        g.at = at.format("%H:%M").to_string();
        if g.days.is_empty() {
            bail!("choose at least one day for it to start on");
        }
    }
    Ok(g)
}
fn new_id() -> String {
    let mut b = [0u8; 5];
    let _ = getrandom::fill(&mut b);
    // (it's part of a file's name: small letters and digits only)
    format!("t{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>())
}
/// One made here: as it goes into a file's name, no other is taken from a saved file or a backup.
fn is_id(id: &str) -> bool {
    id.strip_prefix('t').is_some_and(|h| h.len() == 10 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// For the app's page.
pub fn state() -> Result<Value> {
    let (list, now, faces, blank, cols) = with(|s| Ok((s.list.clone(), s.now.clone(), s.faces.clone(), Group { colour: Some(free_colour(s)), ..Default::default() }, s.list.iter().map(|g| colour(s, g)).collect::<Vec<_>>())))?;
    crate::apps::warm();
    let cfg = hub().cfg();
    let run = routines::names();
    let l: Vec<Value> = list.iter().zip(cols).map(|(g, col)| {
        let on = now.iter().find(|a| a.id == g.id);
        let mut v = json!(g);
        v["colour"] = json!(col);
        v["on"] = json!(on.is_some());
        v["since"] = json!(on.map(|a| a.since));
        v["came"] = json!(on.map(|a| a.who.clone()));
        v["lead"] = json!(on.map(lead));
        v["tag"] = json!(crate::nfc::tag_of("taskgroup", &g.id));
        v["routine_name"] = json!(run.iter().find(|r| r.0 == g.routine).map(|r| r.1.clone()));
        // (another group that's on has some of them)
        let taken: Vec<Value> = now.iter().filter(|a| a.id != g.id && on.is_none()).filter_map(|a| {
            let who: Vec<String> = a.who.iter().filter(|i| g.who.iter().any(|m| m.id == **i)).map(|i| bots::name_of(i, &cfg)).collect();
            (!who.is_empty()).then(|| json!({"who": and(&who), "many": who.len(), "in": list.iter().find(|x| x.id == a.id).map(|x| x.name.clone())}))
        }).collect();
        v["taken"] = json!(taken);
        v
    }).collect();
    let desks = companions::list(&cfg).into_iter().map(|c| (c.id, true));
    let people: Vec<Value> = desks.chain(bots::all().into_iter().filter(|b| !b.blocked).map(|b| (b.id, false))).map(|(id, desk)| {
        let e = eyes(&id, &cfg);
        let own = if desk { companions::own_ais(&id, &cfg) } else { bots::own_ais(&id, &cfg) };
        json!({"id": id, "name": bots::name_of(&id, &cfg), "bot": !desk, "here": is_here(&id), "eye": e.0, "theme": e.1, "upright": e.2, "ai": own.iter().map(|a| ai::display_name(a)).collect::<Vec<_>>().join(", ")})
    }).collect();
    let ais: Vec<Value> = ai::PLATFORMS.iter().map(|p| p.0).chain([crate::ollama::ID]).filter(|p| can(&cfg, p)).map(|p| json!({"id": p, "name": ai::display_name(p)})).collect();
    let routines = if routines::switched_on() { run.iter().map(|r| json!({"id": r.0, "name": r.1})).collect() } else { vec![] };
    Ok(json!({"list": l, "people": people, "ais": ais, "routines": routines, "tags": crate::nfc::tag_names(), "draft": *DRAFT.lock().unwrap(), "blank": blank, "faces": faces, "motors": marks::motors(&faces), "colours": COLOURS.iter().map(|c| json!({"name": c.0, "rgb": c.1})).collect::<Vec<_>>()}))
}

/// A change from the app.
pub async fn post(v: &Value) -> Result<Value> {
    let id = v["id"].as_str().unwrap_or("").to_string();
    let mut said = Value::Null;
    let mut saved = Value::Null;
    match v["op"].as_str().unwrap_or("") {
        "save" => {
            let old = v["group"]["id"].as_str().filter(|i| !i.is_empty()).map(get).transpose()?;
            let g = clean(&v["group"], old.as_ref())?;
            saved = json!(g.id);
            let ready = set_up(&g);
            change(|s| {
                // (one that's on: the job and the AIs change at once, who's in it and where they stand from the next start)
                for a in s.now.iter_mut().filter(|a| a.id == g.id) {
                    let who = a.who.clone();
                    a.ais = g.who.iter().filter(|m| who.contains(&m.id) && ready.contains(&m.ai)).map(|m| (m.id.clone(), m.ai.clone())).collect();
                }
                match s.list.iter().position(|x| x.id == g.id) {
                    Some(n) => s.list[n] = g.clone(),
                    None if s.list.len() < MOST => s.list.push(g.clone()),
                    None => bail!("that's as many task groups as can be kept"),
                }
                Ok(())
            })?;
            any_now();
            hub().send_all_pages();
            all_told();
        }
        // (straight from its card, without the rest of it)
        "calm" => {
            get(&id)?;
            let on = v["on"] == true;
            change(|s| {
                s.list.iter_mut().filter(|g| g.id == id).for_each(|g| g.calm = on);
                Ok(())
            })?;
            all_told();
        }
        // (as is its colour)
        "colour" => {
            get(&id)?;
            let c = v["colour"].as_u64().filter(|c| *c < COLOURS.len() as u64).context("unknown colour")? as u8;
            change(|s| {
                s.list.iter_mut().filter(|g| g.id == id).for_each(|g| g.colour = Some(c));
                Ok(())
            })?;
            marks::refresh();
        }
        // what their faces show: one choice at a time
        "faces" => {
            change(|s| s.faces.set(v["on"].as_str().unwrap_or(""), v["key"].as_str().unwrap_or(""), &v["value"]))?;
            marks::refresh();
            marks::motors_told();
        }
        // somebody has added a vibration motor to this bot, or taken it off
        "motor" => {
            let bot = v["bot"].as_str().unwrap_or("").to_string();
            let on = v["on"] == true;
            if on && !marks::has_place(&bot) {
                bail!("that bot has no place for a vibration motor, or isn\u{2019}t here now");
            }
            change(|s| {
                s.faces.motor.on.retain(|b| *b != bot && bots::live(b).is_some());
                if on {
                    s.faces.motor.on.push(bot);
                }
                Ok(())
            })?;
            marks::motors_told();
        }
        "buzz" => marks::buzz(v["bot"].as_str().unwrap_or(""))?,
        "delete" => {
            // (nothing starts it meanwhile)
            let _turn = TURN.lock().await;
            get(&id)?;
            crate::codejobs::not_busy(&id)?;
            if active(&id).is_some() {
                stop_it(&id)?;
            }
            change(|s| {
                s.list.retain(|g| g.id != id);
                Ok(())
            })?;
            // (it has gone, whatever becomes of its tag)
            let tag = crate::nfc::give("taskgroup", "", &id);
            forget_chats(&id);
            crate::codejobs::forget(&id);
            any_now();
            hub().send_all_pages();
            all_told();
            tag?;
        }
        "start" => {
            said = json!(begin(&id).await?);
            word(&id, None, said.as_str().unwrap_or(""));
        }
        "end" => {
            said = json!(finish(&id).await?);
            word(&id, None, said.as_str().unwrap_or(""));
        }
        "tag" => {
            get(&id)?;
            crate::nfc::give("taskgroup", v["uid"].as_str().unwrap_or(""), &id)?;
        }
        "seen" => *DRAFT.lock().unwrap() = None,
        _ => bail!("unknown change"),
    }
    let mut out = state()?;
    (out["said"], out["saved"]) = (said, saved);
    Ok(out)
}
/// The AIs in it that are set up.
fn set_up(g: &Group) -> Vec<String> {
    let cfg = hub().cfg();
    g.who.iter().map(|m| m.ai.clone()).filter(|a| !a.is_empty() && can(&cfg, a)).collect()
}
/// This AI can be used: it's set up, or it's the one on this PC and that's running.
fn can(cfg: &Config, p: &str) -> bool {
    if p == crate::ollama::ID { crate::ollama::ready(cfg) } else { ai::PLATFORMS.iter().any(|x| x.0 == p) && ai::set_up(cfg, p) }
}
/// Its chats go with it.
fn forget_chats(id: &str) {
    let dir = hub().config_path().with_file_name("");
    let start = format!("deskbot_chats_task_{id}");
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.strip_prefix(&start).is_some_and(|r| r.starts_with('_') || r.starts_with(".json")) {
            // (and the pictures that were kept with them)
            let l: Value = std::fs::read_to_string(f.path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let pics = l.as_array().into_iter().flatten().flat_map(|c| c["turns"].as_array().into_iter().flatten()).flat_map(|t| t["pics"].as_array().into_iter().flatten());
            for n in pics.filter_map(Value::as_str).filter(|n| deskbudai_desktop::chats::is_pic(n)) {
                let _ = std::fs::remove_file(f.path().with_file_name(deskbudai_desktop::chats::PICS).join(n));
            }
            let _ = std::fs::remove_file(f.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_new_group_has_a_colour_of_its_own() {
        let mut s = Store { list: vec![Group { id: "a".into(), ..Default::default() }, Group { id: "b".into(), ..Default::default() }], ..Default::default() };
        assert_eq!((colour(&s, &s.list[0]), colour(&s, &s.list[1])), (0, 1), "older ones go by their place");
        assert_eq!(free_colour(&s), 2);
        s.list[0].colour = Some(3);
        assert_eq!(free_colour(&s), 0);
        let one = |n: u8| Group { id: n.to_string(), colour: Some(n), ..Default::default() };
        s.list = (0..6).map(one).collect();
        assert_eq!(free_colour(&s), 0, "all taken: round again");
    }

    fn cell(l: &[(&str, i32, i32)]) -> Vec<Cell> {
        l.iter().map(|c| (c.0.to_string(), c.1, c.2)).collect()
    }
    fn ids(l: &[&str]) -> Vec<String> {
        l.iter().map(|s| s.to_string()).collect()
    }
    fn group(name: &str) -> Group {
        Group { id: format!("t{}", name.len()), name: name.into(), ..Default::default() }
    }

    #[test]
    fn places_for_any_number() {
        for n in 1..=24 {
            for place in ["row", "two"] {
                let l = cells(place, n);
                let mut g: Vec<Cell> = l.iter().enumerate().map(|(i, c)| (i.to_string(), c.0, c.1)).collect();
                let was = g.clone();
                group::tidy(&mut g);
                g.sort_by_key(|c| c.0.parse::<usize>().unwrap());
                assert_eq!((g.len(), &g), (n, &was), "{place} {n}: nothing moves when it's tidied");
                assert!(place == "row" || l.iter().all(|c| c.1 < 2));
            }
        }
        assert_eq!(cells("two", 3), [(0, 0), (0, 1), (1, 1)]);
    }

    #[test]
    fn all_of_them_on_the_screen() {
        let area = (0, 0, 1920, 1040);
        assert_eq!(fits((100, 100), 280, area, &cells("row", 3)), ((100, 100), (100, 100, 940, 380)));
        assert_eq!(fits((1700, 900), 280, area, &cells("row", 3)), ((1080, 760), (1080, 760, 1920, 1040)));
        assert_eq!(fits((-50, -50), 280, area, &cells("two", 5)).0, (0, 0));
        // more than fit: it starts at the left
        assert_eq!(fits((500, 0), 280, area, &cells("row", 8)).0, (0, 0));
        // out of the way of the row, and still on the screen
        let row = (100, 100, 940, 380);
        let (x, y) = clear((400, 150), (280, 280), area, &[row]).unwrap();
        assert!(!hits((x, y, x + 280, y + 280), row) && x >= 0 && y >= 0 && x + 280 <= 1920 && y + 280 <= 1040);
        assert_eq!(clear((0, 0), (280, 280), (0, 0, 300, 300), &[(0, 0, 300, 300)]), None);
    }

    #[test]
    fn back_as_they_were() {
        let was = |id: &str, with: &[(&str, i32, i32)]| Was { id: id.into(), at: Some((1, 2)), with: cell(with) };
        let abc = [("a", 0, 0), ("b", 1, 0), ("c", 2, 0)];
        // a and b came from a row of three; c stayed, and d was on its own
        let mut g = vec![cell(&[("a", 0, 0), ("b", 1, 0), ("d", 2, 0)])];
        let l = [was("a", &abc), was("b", &abc), was("d", &[])];
        put_back(&mut g, &l, &ids(&["a", "b", "d"]), &[]);
        assert_eq!(g, vec![cell(&abc)]);
        // b is with another group now: a goes back beside c, and b's group is left alone
        let mut g = vec![cell(&[("a", 0, 0), ("d", 1, 0)]), cell(&[("b", 0, 0), ("e", 1, 0)])];
        put_back(&mut g, &[was("a", &abc), was("d", &[])], &ids(&["a", "d"]), &ids(&["b", "e"]));
        assert_eq!(g, vec![cell(&[("b", 0, 0), ("e", 1, 0)]), cell(&[("a", 0, 0), ("c", 1, 0)])]);
        // c has been joined to someone else since: it stays there
        let mut g = vec![cell(&[("a", 0, 0), ("b", 1, 0)]), cell(&[("c", 0, 0), ("f", 1, 0)])];
        put_back(&mut g, &[was("a", &abc), was("b", &abc)], &ids(&["a", "b"]), &[]);
        assert_eq!(g, vec![cell(&[("c", 0, 0), ("f", 1, 0)]), cell(&[("a", 0, 0), ("b", 1, 0)])]);
        // one that only made room keeps those it's with; doing it twice comes to the same
        let mut g = vec![cell(&[("a", 0, 0), ("b", 1, 0)]), cell(&[("x", 0, 0), ("y", 1, 0)])];
        for _ in 0..2 {
            put_back(&mut g, &[was("a", &[]), was("b", &[]), was("x", &[])], &ids(&["a", "b"]), &[]);
            assert_eq!(g, vec![cell(&[("x", 0, 0), ("y", 1, 0)])]);
        }
    }

    #[test]
    fn what_is_said() {
        let mut l = vec![group("Coding"), group("Film Night"), group("Quiet")];
        l[2].voice = false;
        let h = |t: &str| said_in(&l, &routines::plain(t)).map(|x| (x.0, x.1));
        assert_eq!(h("Start coding."), Some((true, "t6".into())));
        assert_eq!(h("please end Film night"), Some((false, "t10".into())));
        for no in ["start", "start code", "start coding please now", "coding", "stop coding", "start quiet", "start the coding"] {
            assert_eq!(h(no), None, "{no}");
        }
        assert_eq!(does_already("focus").as_deref(), Some("start focus"));
    }

    #[test]
    fn when_it_starts_by_itself() {
        let at = |t: &str| chrono::NaiveDateTime::parse_from_str(t, "%Y-%m-%d %H:%M").unwrap().and_local_timezone(Local).unwrap();
        let mut g = Group { at: "09:00".into(), days: vec![0, 2], ..group("Coding") };
        // (28 December 2026 is a Monday)
        assert!(due(&g, at("2026-12-28 09:00")) && due(&g, at("2026-12-28 09:04")));
        assert!(!due(&g, at("2026-12-28 08:59")) && !due(&g, at("2026-12-28 09:05")) && !due(&g, at("2026-12-29 09:00")));
        g.rang = "2026-12-28".into();
        assert!(!due(&g, at("2026-12-28 09:01")) && due(&g, at("2026-12-30 09:01")));
        g.at.clear();
        assert!(!due(&g, at("2026-12-30 09:01")));
    }

    #[test]
    fn what_the_ai_is_told() {
        let m = |id: &str, part: &str| Member { id: id.into(), part: part.into(), ..Default::default() };
        let g = Group { job: "Help me with \"DeskBudai\"\nand say what changed".into(), who: vec![m("desk", "writes the code"), m("desk2", "")], ..group("Coding") };
        let named = [("desk".to_string(), "Buddy".to_string()), ("desk2".to_string(), "Sprout".to_string())];
        let t = told(&g, "desk", "desk", &named);
        assert_eq!(t, " You're in a group called Coding, put together for a job. The job: Help me with \u{201d}DeskBudai\u{201d} and say what changed. Your part in it: writes the code. With you: Sprout. You lead.");
        assert!(told(&g, "desk2", "desk", &named).ends_with("With you: Buddy (writes the code). Buddy leads."));
        assert!(!t.contains(['\n', '"']));
    }

    #[test]
    fn one_with_nobody_left_is_over() {
        let a = |id: &str, who: &[&str]| Active { id: id.into(), who: ids(who), ..Default::default() };
        let mut s = Store { list: vec![group("Coding"), group("Film Night")], now: vec![a("t6", &[]), a("t10", &["desk"])], ..Default::default() };
        assert_eq!(over_with(&mut s, 77).len(), 1);
        assert_eq!((s.now.len(), s.list[0].last, s.list[1].last), (1, 77, 0));
        // a backup, which may have been made by somebody else: nothing but ids as they're made here
        s.list[0].id = new_id();
        let mut f = json!(s);
        for bad in ["..\\..\\notes", "t../../0123", "t0123456789a", "T0123456789", ""] {
            f["list"].as_array_mut().unwrap().push(json!({"id": bad, "name": "Odd"}));
        }
        let f = for_backup(f);
        assert!(f["now"].is_null() && f["home"].is_null() && f["list"].as_array().unwrap().len() == 1 && f["list"][0]["id"] == s.list[0].id.as_str());
    }
}
