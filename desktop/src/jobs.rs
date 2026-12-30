//! Coding jobs in the chat box: the side bar's Jobs (a task group's jobs, one level at a time, with what needs you on top), and
//! one job with its plan, its Allow or Deny, its steps and what it changed. The bridge does the work (`codejobs.rs`); this
//! shows what it says and sends back only what was pressed or typed here.

use std::sync::{Arc, Mutex};

use tiny_skia::{FillRule, Pixmap, Stroke, Transform};

use crate::bubble::{paint, wrap};
use crate::chat::{Zone, fit};
use crate::gfx::{measure, rounded, words};
use crate::json::Json;
use crate::skin::R;

#[derive(Clone, PartialEq, Default, Debug)]
pub struct Row {
    pub id: String,
    pub text: String,
    /// queued, planning, plan, working or done
    pub st: String,
    pub how: String,
    pub why: String,
    pub own: bool,
    /// the step it's on, what that is, and how many there are
    pub step: usize,
    pub steps: usize,
    pub now: String,
    /// what you have to do about it, if anything
    pub needs: String,
}
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub leader: String,
    /// the folder's own name; "" none chosen yet
    pub project: String,
    pub notes: String,
    pub own: bool,
    pub held: String,
    /// the project's model and effort; "": Claude Code's own choice
    pub model: String,
    pub effort: String,
    pub jobs: Vec<Row>,
}
#[derive(Clone, PartialEq, Default, Debug)]
pub struct State {
    pub groups: Vec<Group>,
}
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Question {
    pub n: u64,
    pub file: String,
    pub new: bool,
    pub runs: bool,
    pub every: bool,
    pub lines: Vec<(char, String)>,
}
/// One job, with all that was said.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct One {
    pub row: Row,
    /// "you", "bot" or "step"
    pub log: Vec<(String, String)>,
    pub plan: Vec<String>,
    pub question: Option<Question>,
    /// what changed, and how to try it
    pub sum: Option<(String, String)>,
    pub undo: bool,
    /// the model and effort chosen for this job; "": the same as the project's
    pub model: String,
    pub effort: String,
}
/// A Claude model there is to choose.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub about: String,
    /// charged for on top of the plan
    pub extra: bool,
}
/// A job that Search Past Jobs has found.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Hit {
    pub job: String,
    pub name: String,
    pub group: String,
    pub st: String,
    pub how: String,
    pub when: String,
    /// the words round what was found, if it isn't in the name
    pub bit: String,
}
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Found {
    /// what was looked for
    pub q: String,
    /// how many there are, which may be more than are given
    pub all: usize,
    pub hits: Vec<Hit>,
}
/// A file a job has changed.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct File {
    pub name: String,
    pub why: String,
    pub lines: Vec<(char, String)>,
}

/// What the bridge has last said, for the engine to take.
#[derive(Default)]
pub struct Heard {
    pub state: Option<State>,
    pub one: Option<One>,
    pub changes: Option<(String, Vec<File>)>,
    /// files changed since a job changed them, which Undo would put back over: the job, their names
    pub since: Option<(String, Vec<String>)>,
    pub made: Option<String>,
    pub err: Option<String>,
    pub models: Option<Vec<Model>>,
    pub found: Option<Found>,
}
pub static HEARD: Mutex<Heard> = Mutex::new(Heard { state: None, one: None, changes: None, since: None, made: None, err: None, models: None, found: None });

fn s(v: &Json, k: &str) -> String {
    v.str(k).unwrap_or("").to_string()
}
fn row(v: &Json) -> Row {
    let n = |k: &str| v.int(k).unwrap_or(0).max(0) as usize;
    Row { id: s(v, "id"), text: s(v, "text"), st: s(v, "st"), how: s(v, "how"), why: s(v, "why"), own: v.bool("own") == Some(true), step: n("step"), steps: n("steps"), now: s(v, "now"), needs: s(v, "needs") }
}
fn lines(v: &[Json]) -> Vec<(char, String)> {
    v.iter()
        .filter_map(|l| if let Json::Arr(l) = l { Some((l.first()?.as_str()?.chars().next()?, l.get(1)?.as_str()?.to_string())) } else { None })
        .collect()
}

/// A `{"t":"jobs"}` message.
pub fn hear(v: &Json) {
    let mut h = HEARD.lock().unwrap();
    if let Some(st) = v.get("state") {
        let groups = st
            .arr("groups")
            .iter()
            .map(|g| Group { id: s(g, "id"), name: s(g, "name"), leader: s(g, "leader"), project: s(g, "project"), notes: s(g, "notes"), own: g.bool("own") == Some(true), held: s(g, "held"), model: s(g, "model"), effort: s(g, "effort"), jobs: g.arr("jobs").iter().map(row).collect() })
            .collect();
        h.state = Some(State { groups });
    }
    if let Some(o) = v.get("one").filter(|o| o.str("id").is_some()) {
        let question = o.get("question").filter(|q| q.num("n").is_some()).map(|q| Question { n: q.num("n").unwrap_or(0.0) as u64, file: s(q, "file"), new: q.bool("new") == Some(true), runs: q.bool("runs") == Some(true), every: q.bool("every") == Some(true), lines: lines(q.arr("lines")) });
        let log = o.arr("log").iter().map(|l| (s(l, "who"), s(l, "text"))).collect();
        let plan = o.arr("plan").iter().filter_map(|p| p.as_str().map(String::from)).collect();
        let sum = o.get("sum").filter(|x| x.str("what").is_some()).map(|x| (s(x, "what"), s(x, "how")));
        h.one = Some(One { row: row(o), log, plan, question, sum, undo: o.bool("undo") == Some(true), model: s(o, "use_model"), effort: s(o, "use_effort") });
    }
    if v.get("models").is_some() {
        h.models = Some(v.arr("models").iter().map(|m| Model { id: s(m, "id"), name: s(m, "name"), about: s(m, "about"), extra: m.bool("extra") == Some(true) }).filter(|m| !m.name.is_empty()).collect());
    }
    if let Some(f) = v.get("found") {
        let hits = f.arr("hits").iter().map(|x| Hit { job: s(x, "job"), name: s(x, "name"), group: s(x, "group"), st: s(x, "st"), how: s(x, "how"), when: s(x, "when"), bit: s(x, "bit") }).collect();
        h.found = Some(Found { q: s(f, "q"), all: f.int("all").unwrap_or(0).max(0) as usize, hits });
    }
    if let Some(c) = v.get("changes") {
        let files = c.arr("files").iter().map(|f| File { name: s(f, "file"), why: s(f, "why"), lines: lines(f.arr("lines")) }).collect();
        h.changes = Some((s(c, "job"), files));
    }
    if let Some(u) = v.get("since") {
        h.since = Some((s(u, "job"), u.arr("files").iter().filter_map(|f| f.as_str().map(String::from)).collect()));
    }
    if let Some(m) = v.str("made") {
        h.made = Some(m.to_string());
    }
    if let Some(e) = v.str("err") {
        h.err = Some(e.to_string());
    }
}

/// What's open here. It stays while the box is shut.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Ui {
    /// the side bar shows Jobs, not the chats
    pub tab: bool,
    /// the group that's open in it; "" the list of groups
    pub group: String,
    pub queued: bool,
    pub done: bool,
    /// the job in the box
    pub job: String,
    /// Changes, for the next job: None the group's own setting
    pub own: Option<bool>,
    /// in the group's chat box: what's typed is a job
    pub doing: bool,
    /// the job whose Remove has been pressed once
    pub sure: String,
    /// which of This Job's lists is down
    pub menu: Option<Pick>,
    /// the field is searching past jobs, and what's in it
    pub finding: bool,
    pub query: String,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick {
    Model,
    Effort,
}
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Jobs {
    pub state: Arc<State>,
    pub one: Option<Arc<One>>,
    pub changes: Option<Arc<(String, Vec<File>)>>,
    pub since: Option<Arc<(String, Vec<String>)>>,
    pub models: Arc<Vec<Model>>,
    pub found: Option<Arc<Found>>,
    pub ui: Ui,
}

/// Something pressed. Rows are by their place in what's on show, so they're looked up in the same `Jobs` that drew them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tap {
    Chats,
    Tab,
    Groups,
    Group(usize),
    /// a job, by its place in its group
    Job(usize),
    Queued,
    Done,
    Notes,
    GroupChat,
    NewJob,
    NewGroup,
    /// one of those that need you, by its place among them
    Open(usize),
    Folder,
    App,
    Next,
    Go,
    Cancel,
    Stop,
    /// Allow, Deny or Allow All (0, 1, 2) to the question with this number: the one that was drawn
    Answer(u64, u8),
    Undo,
    UndoAnyway,
    Changes,
    Remove,
    First,
    /// Changes: Ask Me or Work on Its Own
    Own(bool),
    /// in the group's chat: Ask or Do a Job
    Doing(bool),
    /// send what's typed
    Send,
    /// Model or Effort under This Job: let its list down, or up again
    Menu(Pick),
    MenuShut,
    /// from the list that's down: 0 Same as the Project, then by their order
    Choose(usize),
    /// the Search Past Jobs box
    Search,
    /// one of the jobs it found
    Found(usize),
}

impl Jobs {
    pub fn group(&self) -> Option<&Group> {
        self.state.groups.iter().find(|g| g.id == self.ui.group)
    }
    /// The job in the box, once the bridge has sent it.
    pub fn open(&self) -> Option<&One> {
        self.one.as_deref().filter(|o| o.row.id == self.ui.job)
    }
    pub fn group_of(&self, job: &str) -> Option<&Group> {
        self.state.groups.iter().find(|g| g.jobs.iter().any(|j| j.id == job))
    }
    /// What waits on the person, everywhere: the group, the job.
    pub fn needs(&self) -> Vec<(&Group, &Row)> {
        self.state.groups.iter().flat_map(|g| g.jobs.iter().filter(|j| !j.needs.is_empty()).map(move |j| (g, j))).collect()
    }
    /// Changes: what's set for the job in the box, or for the next one.
    pub fn own(&self, new: bool) -> bool {
        match self.open().filter(|_| !new) {
            Some(o) => o.row.own,
            None => self.ui.own.unwrap_or_else(|| self.group().is_some_and(|g| g.own)),
        }
    }
}

const EFFORTS: [(&str, &str, &str); 5] = [("low", "Low", "Quickest, uses least of your plan"), ("medium", "Medium", ""), ("high", "High", ""), ("xhigh", "Extra High", ""), ("max", "Max", "Slowest, uses most")];

impl Jobs {
    /// The models that can be picked: Claude Code's own choice isn't one of them.
    fn choices(&self) -> impl Iterator<Item = &Model> {
        self.models.iter().filter(|m| !m.id.is_empty())
    }
    fn model_name(&self, id: &str) -> String {
        self.choices().find(|m| m.id == id).map_or_else(|| id.to_string(), |m| m.name.clone())
    }
    fn effort_name(id: &str) -> String {
        EFFORTS.iter().find(|e| e.0 == id).map_or_else(|| "Default".into(), |e| e.1.to_string())
    }
    /// What the project has: what "Same as the Project" comes to.
    fn projects(&self, p: Pick) -> String {
        let g = self.group_of(&self.ui.job);
        let id = g.map_or("", |g| if p == Pick::Model { &g.model } else { &g.effort });
        match p {
            _ if id.is_empty() && p == Pick::Model => self.models.iter().find(|m| m.id.is_empty()).map_or_else(|| "Claude Code\u{2019}s Own Choice".into(), |m| m.name.clone()),
            _ if id.is_empty() => "Claude Code\u{2019}s Own Choice".into(),
            Pick::Model => self.model_name(id),
            Pick::Effort => Self::effort_name(id),
        }
    }
    /// What the two buttons say: what the job's next turn will be run with.
    fn button_says(&self, p: Pick) -> String {
        let (Some(o), g) = (self.open(), self.group_of(&self.ui.job)) else { return String::new() };
        let (mine, theirs, name) = match p {
            Pick::Model => (&o.model, g.map_or("", |g| &g.model), "Model"),
            Pick::Effort => (&o.effort, g.map_or("", |g| &g.effort), "Effort"),
        };
        let id = if mine.is_empty() { theirs } else { mine };
        let v = match p {
            _ if id.is_empty() => "Default".into(),
            Pick::Model => self.model_name(id),
            Pick::Effort => Self::effort_name(id),
        };
        format!("{name}: {v} \u{25be}")
    }
    /// The list that's down: each one's name, what's said under it, and whether it's the job's choice now.
    pub fn menu(&self) -> Vec<(String, String, bool)> {
        let (Some(p), Some(o)) = (self.ui.menu, self.open()) else { return vec![] };
        let mine = if p == Pick::Model { &o.model } else { &o.effort };
        let mut l = vec![("Same as the Project".to_string(), self.projects(p), mine.is_empty())];
        match p {
            Pick::Model => l.extend(self.choices().map(|m| (m.name.clone(), if m.extra { "Costs extra, on top of your plan".to_string() } else { m.about.clone() }, *mine == m.id))),
            Pick::Effort => l.extend(EFFORTS.iter().map(|e| (e.1.to_string(), e.2.to_string(), mine == e.0))),
        }
        l
    }
    /// What the bridge is told for the `n`th of that list.
    pub fn chosen(&self, n: usize) -> Option<(&'static str, String)> {
        let p = self.ui.menu?;
        let key = if p == Pick::Model { "model" } else { "effort" };
        let id = match (n.checked_sub(1), p) {
            (None, _) => String::new(),
            (Some(n), Pick::Model) => self.choices().nth(n)?.id.clone(),
            (Some(n), Pick::Effort) => EFFORTS.get(n)?.0.to_string(),
        };
        Some((key, id))
    }
}

/// The list that's down, over the page: as high as it needs, from the foot of `area` up.
pub fn menu(pm: &mut Pixmap, jobs: &Jobs, area: R, k: f32, at: &mut Vec<(R, Zone)>) {
    let l = jobs.menu();
    if l.is_empty() {
        return;
    }
    // (a press anywhere else puts it away)
    let mut zones = vec![];
    let room = area.h - 16.0 * k;
    // a small box leaves out what's said under each, but for the first, and then draws the rest closer
    let tall = |all: bool| l.iter().enumerate().map(|(n, e)| if !e.1.is_empty() && (all || n == 0) { 42.0 } else { 30.0 }).sum::<f32>() * k;
    let all = tall(true) <= room;
    let rest = tall(all) - 42.0 * k;
    let tight = ((room - 42.0 * k) / rest).min(1.0);
    let h = 42.0 * k + rest * tight + 12.0 * k;
    let r = R { x: area.x + 14.0 * k, y: area.y + area.h - h - 2.0 * k, w: area.w - 28.0 * k, h };
    fill(pm, r, 14.0 * k, (30, 31, 39));
    edge(pm, r, 14.0 * k, (70, 72, 90), k);
    let mut y = r.y + 6.0 * k;
    for (n, (name, under, on)) in l.iter().enumerate() {
        let two = !under.is_empty() && (all || n == 0);
        let row = R { x: r.x + 6.0 * k, y, w: r.w - 12.0 * k, h: if two { 42.0 } else { 30.0 } * k * if n == 0 { 1.0 } else { tight } };
        if *on {
            fill(pm, row, 9.0 * k, BUTTON);
        }
        let x = row.x + 11.0 * k;
        let top = if two { 17.0 * k } else { row.h / 2.0 + 5.0 * k };
        say(pm, &fit(name, 14.0 * k, row.w - 22.0 * k), false, 14.0 * k, x, row.y + top, INK);
        if two {
            say(pm, &fit(under, 12.0 * k, row.w - 22.0 * k), false, 12.0 * k, x, row.y + 33.0 * k, if *on { INK } else { DIM });
        }
        zones.push((row, Zone::Jobs(Tap::Choose(n))));
        y += row.h;
    }
    zones.push((r, Zone::Jobs(Tap::Menu(jobs.ui.menu.unwrap_or(Pick::Model)))));
    zones.push((area, Zone::Jobs(Tap::MenuShut)));
    at.splice(0..0, zones);
}

/// Small letters, one for one.
fn small(t: &str) -> Vec<char> {
    t.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect()
}
/// What's typed, as it's looked for.
pub fn words_of(q: &str) -> String {
    q.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect()
}
/// A line with what was looked for marked in it. It starts further on if that's where the first one is.
fn marked(pm: &mut Pixmap, t: &str, q: &str, x: f32, y: f32, size: f32, wide: f32, c: (u8, u8, u8), k: f32) {
    let want = small(q);
    let mut shown = fit(t, size, wide);
    if !want.is_empty() && !small(&shown).windows(want.len()).any(|w| w == want) {
        if let Some(n) = small(t).windows(want.len()).position(|w| w == want) {
            let from: String = t.chars().skip(n.saturating_sub(6)).collect();
            shown = fit(&format!("\u{2026}{from}"), size, wide);
        }
    }
    let (all, low) = (shown.chars().collect::<Vec<_>>(), small(&shown));
    let upto = |n: usize| measure(&all[..n].iter().collect::<String>(), false, size);
    let mut n = 0;
    while !want.is_empty() && n + want.len() <= low.len() {
        if low[n..n + want.len()] == want[..] {
            let (a, b) = (upto(n), upto(n + want.len()));
            fill(pm, R { x: x + a - k, y: y - size, w: b - a + 2.0 * k, h: size + 4.0 * k }, 3.0 * k, MARK);
            n += want.len();
        } else {
            n += 1;
        }
    }
    say(pm, &shown, false, size, x, y, c);
}

/// The Search Past Jobs box. Returns where it ends.
fn search_box(pm: &mut Pixmap, jobs: &Jobs, off: f32, pw: f32, y: f32, k: f32, at: &mut Vec<(R, Zone)>) -> f32 {
    let r = R { x: off + 10.0 * k, y: y + 4.0 * k, w: pw - 20.0 * k, h: 34.0 * k };
    fill(pm, r, r.h / 2.0, (38, 40, 50));
    let size = 13.5 * k;
    if jobs.ui.finding {
        edge(pm, r, r.h / 2.0, (110, 92, 220), 1.2 * k);
        // (the end of it, where the next letter goes)
        let room = r.w - 30.0 * k;
        let mut t = jobs.ui.query.clone();
        while measure(&t, false, size) > room && !t.is_empty() {
            t.remove(0);
        }
        say(pm, &t, false, size, r.x + 14.0 * k, r.y + 22.0 * k, INK);
        fill(pm, R { x: r.x + 15.0 * k + measure(&t, false, size), y: r.y + 9.0 * k, w: 1.5 * k, h: 16.0 * k }, 0.0, INK);
    } else {
        let (cx, cy) = (r.x + 18.0 * k, r.y + 16.0 * k);
        if let Some(c) = tiny_skia::PathBuilder::from_circle(cx, cy, 4.5 * k) {
            pm.stroke_path(&c, &p(DIM), &Stroke { width: 1.5 * k, ..Default::default() }, Transform::identity(), None);
        }
        let mut handle = tiny_skia::PathBuilder::new();
        handle.move_to(cx + 3.5 * k, cy + 3.5 * k);
        handle.line_to(cx + 7.5 * k, cy + 7.5 * k);
        if let Some(h) = handle.finish() {
            pm.stroke_path(&h, &p(DIM), &Stroke { width: 1.8 * k, ..Default::default() }, Transform::identity(), None);
        }
        say(pm, "Search Past Jobs", false, size, r.x + 32.0 * k, r.y + 22.0 * k, DIM);
    }
    at.push((r, Zone::Jobs(Tap::Search)));
    r.y + r.h + 2.0 * k
}

/// What the search has found, from `y` down.
fn found(pm: &mut Pixmap, jobs: &Jobs, q: &str, off: f32, pw: f32, ph: f32, mut y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let Some(f) = jobs.found.as_deref().filter(|f| words_of(&f.q) == q) else {
        head(pm, "LOOKING\u{2026}", off, &mut y, k);
        return;
    };
    let wide = pw - 32.0 * k;
    if f.hits.is_empty() {
        head(pm, "NO PAST JOBS", off, &mut y, k);
        for t in wrap(&format!("Nothing has \u{201c}{q}\u{201d} in its name, what you asked, or what it reported."), 12.5, pw / k - 32.0).into_iter().take(6) {
            say(pm, &t, false, 12.5 * k, off + 16.0 * k, y + 14.0 * k, DIM);
            y += 17.0 * k;
        }
        return;
    }
    head(pm, &format!("{} PAST {}", f.all, if f.all == 1 { "JOB" } else { "JOBS" }), off, &mut y, k);
    let mut shown = 0;
    for (n, h) in f.hits.iter().enumerate() {
        let tall = if h.bit.is_empty() { 46.0 } else { 63.0 } * k;
        if y + tall > ph - 26.0 * k {
            break;
        }
        let r = R { x: off + 6.0 * k, y, w: pw - 12.0 * k, h: tall - 2.0 * k };
        let x = off + 16.0 * k;
        marked(pm, &h.name, q, x, y + 20.0 * k, 13.5 * k, wide, INK, k);
        let how = status(&Row { st: h.st.clone(), how: h.how.clone(), ..Default::default() }).0;
        say(pm, &fit(&format!("{} \u{b7} {how} \u{b7} {}", h.group, h.when), 12.0 * k, wide), false, 12.0 * k, x, y + 37.0 * k, DIM);
        if !h.bit.is_empty() {
            marked(pm, &h.bit, q, x, y + 54.0 * k, 12.0 * k, wide, DIM, k);
        }
        fill(pm, R { x, y: y + tall - k, w: wide, h: k }, 0.0, (44, 46, 58));
        at.push((r, Zone::Jobs(Tap::Found(n))));
        y += tall;
        shown += 1;
    }
    if shown < f.all {
        say(pm, &fit(&format!("{} more: type more to narrow it", f.all - shown), 12.0 * k, wide), false, 12.0 * k, off + 16.0 * k, y + 16.0 * k, DIM);
    }
}

/// How a job stands, in words, and its colour: 1 waits for you, 2 at work, 3 went well, 0 neither.
pub fn status(j: &Row) -> (String, u8) {
    if !j.needs.is_empty() {
        return ("Waiting on You".into(), 1);
    }
    match (j.st.as_str(), j.how.as_str()) {
        ("queued", _) => ("Queued".into(), 0),
        ("planning", _) => ("Making a Plan".into(), 2),
        ("plan", _) => ("Waiting on You".into(), 1),
        ("working", _) => ("Working".into(), 2),
        (_, "done") => ("Done".into(), 3),
        (_, "stopped") => ("Stopped".into(), 0),
        (_, "denied") => ("Stopped: Denied".into(), 0),
        (_, "unanswered") => ("Stopped: Not Answered".into(), 0),
        (_, "cancelled") => ("Cancelled".into(), 0),
        (_, "limit") => ("Stopped: Plan Limit".into(), 0),
        _ => ("Didn\u{2019}t Finish".into(), 0),
    }
}
fn colour(n: u8) -> (u8, u8, u8) {
    [(150, 154, 168), (240, 192, 106), (185, 163, 255), (127, 220, 160)][n.min(3) as usize]
}

// ------------------------------------------------------------- drawing ---

const INK: (u8, u8, u8) = (240, 241, 246);
const DIM: (u8, u8, u8) = (150, 154, 168);
const SOFT: (u8, u8, u8) = (185, 163, 255);
const BUTTON: (u8, u8, u8) = (84, 58, 217);
const PLAIN: (u8, u8, u8) = (52, 54, 66);
const AMBER: (u8, u8, u8) = (227, 164, 68);
const LIT: (u8, u8, u8) = (38, 36, 64);
const MARK: (u8, u8, u8) = (76, 60, 176);

fn p(c: (u8, u8, u8)) -> tiny_skia::Paint<'static> {
    paint(c.0, c.1, c.2, 255)
}
fn fill(pm: &mut Pixmap, r: R, round: f32, c: (u8, u8, u8)) {
    if let Some(path) = rounded(r.x, r.y, r.w, r.h, round) {
        pm.fill_path(&path, &p(c), FillRule::Winding, Transform::identity(), None);
    }
}
fn edge(pm: &mut Pixmap, r: R, round: f32, c: (u8, u8, u8), wide: f32) {
    if let Some(path) = rounded(r.x, r.y, r.w, r.h, round) {
        pm.stroke_path(&path, &p(c), &Stroke { width: wide, ..Default::default() }, Transform::identity(), None);
    }
}
fn say(pm: &mut Pixmap, t: &str, bold: bool, size: f32, x: f32, y: f32, c: (u8, u8, u8)) {
    words(&mut pm.as_mut(), t, bold, size, x, y, &p(c));
}
/// A button as wide as its words. Returns how wide.
fn button(pm: &mut Pixmap, t: &str, x: f32, y: f32, k: f32, main: bool, z: Tap, at: &mut Vec<(R, Zone)>) -> f32 {
    let s = 13.0 * k;
    let w = measure(t, main, s) + 26.0 * k;
    let r = R { x, y, w, h: 30.0 * k };
    fill(pm, r, r.h / 2.0, if main { BUTTON } else { PLAIN });
    say(pm, t, main, s, x + 13.0 * k, y + 19.5 * k, INK);
    at.push((r, Zone::Jobs(z)));
    w
}

// ---- the side bar

/// The two tabs at the top of the side bar: Chats and Jobs. `off`: where its left edge is.
pub fn tabs(pm: &mut Pixmap, jobs: &Jobs, off: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let mut x = off + 12.0 * k;
    for (t, on, z) in [("Chats", !jobs.ui.tab, Tap::Chats), ("Jobs", jobs.ui.tab, Tap::Tab)] {
        let w = measure(t, true, 14.0 * k) + 24.0 * k;
        let r = R { x, y: 8.0 * k, w, h: 28.0 * k };
        if on {
            fill(pm, r, r.h / 2.0, LIT);
        }
        say(pm, t, true, 14.0 * k, x + 12.0 * k, 27.0 * k, if on { INK } else { DIM });
        at.push((r, Zone::Jobs(z)));
        x += w + 6.0 * k;
    }
}

/// The bridge's words for what's asked, short enough for the box.
fn wants(needs: &str) -> &str {
    match needs {
        n if n.starts_with("Allow or Deny: make") => "wants to make a file",
        n if n.starts_with("Allow or Deny") => "wants to change a file",
        _ => "press Go on the plan",
    }
}

/// The amber box of what needs you, from `y` down. Returns where it ends.
pub fn attention(pm: &mut Pixmap, jobs: &Jobs, off: f32, pw: f32, mut y: f32, k: f32, at: &mut Vec<(R, Zone)>) -> f32 {
    let l = jobs.needs();
    let Some((g, j)) = l.first() else { return y };
    let r = R { x: off + 10.0 * k, y, w: pw - 20.0 * k, h: 104.0 * k };
    fill(pm, r, 12.0 * k, (43, 34, 21));
    edge(pm, r, 12.0 * k, AMBER, 1.4 * k);
    let x = r.x + 12.0 * k;
    say(pm, &format!("NEEDS ATTENTION \u{b7} {}", l.len()), true, 11.5 * k, x, y + 20.0 * k, colour(1));
    say(pm, &fit(&j.text, 13.5 * k, r.w - 24.0 * k), false, 13.5 * k, x, y + 40.0 * k, INK);
    say(pm, &fit(&format!("{} \u{b7} {}", g.name, wants(&j.needs)), 12.0 * k, r.w - 24.0 * k), false, 12.0 * k, x, y + 58.0 * k, DIM);
    button(pm, "Open", x, y + 66.0 * k, k, true, Tap::Open(0), at);
    y += 112.0 * k;
    y
}

/// A row of the side bar: a title and, under it, how it stands.
fn line_of(pm: &mut Pixmap, title: &str, under: &str, col: u8, off: f32, pw: f32, y: &mut f32, k: f32, lit: bool, z: Option<Tap>, at: &mut Vec<(R, Zone)>) {
    let h = if under.is_empty() { 32.0 } else { 46.0 } * k;
    let r = R { x: off + 6.0 * k, y: *y, w: pw - 12.0 * k, h: h - 2.0 * k };
    if lit {
        fill(pm, r, 10.0 * k, LIT);
    }
    say(pm, &fit(title, 13.5 * k, pw - 32.0 * k), false, 13.5 * k, off + 16.0 * k, *y + 20.0 * k, INK);
    if !under.is_empty() {
        say(pm, &fit(under, 12.0 * k, pw - 32.0 * k), false, 12.0 * k, off + 16.0 * k, *y + 37.0 * k, colour(col));
    }
    if !lit {
        fill(pm, R { x: off + 16.0 * k, y: *y + h - k, w: pw - 32.0 * k, h: k }, 0.0, (44, 46, 58));
    }
    if let Some(z) = z {
        at.push((r, Zone::Jobs(z)));
    }
    *y += h;
}
fn head(pm: &mut Pixmap, t: &str, off: f32, y: &mut f32, k: f32) {
    say(pm, t, true, 11.5 * k, off + 16.0 * k, *y + 18.0 * k, DIM);
    *y += 26.0 * k;
}

/// The Jobs side of the side bar, from `y` down to `foot`, with its button at the bottom.
pub fn side(pm: &mut Pixmap, jobs: &Jobs, off: f32, pw: f32, ph: f32, mut y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let foot = ph - 52.0 * k;
    y = search_box(pm, jobs, off, pw, y, k, at);
    let q = words_of(&jobs.ui.query);
    if jobs.ui.finding && !q.is_empty() {
        return found(pm, jobs, &q, off, pw, ph, y, k, at);
    }
    let Some(g) = jobs.group() else {
        head(pm, "GROUPS", off, &mut y, k);
        for (n, g) in jobs.state.groups.iter().enumerate() {
            if y + 46.0 * k > foot {
                break;
            }
            let (how, col) = if g.jobs.iter().any(|j| !j.needs.is_empty()) {
                ("Waiting on You".to_string(), 1)
            } else if let Some(j) = g.jobs.iter().find(|j| matches!(j.st.as_str(), "planning" | "working")) {
                status(j)
            } else {
                ("Nothing running".to_string(), 0)
            };
            let under = if g.project.is_empty() { "No folder yet".to_string() } else { format!("{} \u{b7} {how}", g.project) };
            line_of(pm, &g.name, &under, col, off, pw, &mut y, k, false, Some(Tap::Group(n)), at);
        }
        foot_button(pm, "New Group", off, pw, ph, k, Tap::NewGroup, at);
        return;
    };
    say(pm, "\u{2039} All Groups", true, 12.5 * k, off + 16.0 * k, y + 16.0 * k, SOFT);
    at.push((R { x: off + 6.0 * k, y, w: 110.0 * k, h: 24.0 * k }, Zone::Jobs(Tap::Groups)));
    y += 26.0 * k;
    say(pm, &fit(&g.name, 17.0 * k, pw - 32.0 * k), true, 17.0 * k, off + 16.0 * k, y + 20.0 * k, INK);
    y += 26.0 * k;
    let under = if g.project.is_empty() { "No folder yet".to_string() } else { format!("{} \u{b7} files only", g.project) };
    say(pm, &fit(&under, 12.0 * k, pw - 32.0 * k), false, 12.0 * k, off + 16.0 * k, y + 14.0 * k, DIM);
    y += 22.0 * k;
    if g.project.is_empty() {
        for t in wrap("A group works in one folder on this PC. Choose it to give it jobs.", 12.5, pw / k - 32.0) {
            say(pm, &t, false, 12.5 * k, off + 16.0 * k, y + 18.0 * k, INK);
            y += 17.0 * k;
        }
        button(pm, "Choose a Folder", off + 16.0 * k, y + 12.0 * k, k, true, Tap::Folder, at);
        return;
    }
    if !g.held.is_empty() {
        for t in wrap(&g.held, 12.0, pw / k - 32.0).into_iter().take(3) {
            say(pm, &t, false, 12.0 * k, off + 16.0 * k, y + 16.0 * k, colour(1));
            y += 16.0 * k;
        }
    }
    let running = |j: &Row| matches!(j.st.as_str(), "planning" | "plan" | "working");
    let fits = |y: f32| y + 32.0 * k <= foot;
    head(pm, "NOW", off, &mut y, k);
    let now = g.jobs.iter().position(running);
    match now {
        Some(n) => {
            let j = &g.jobs[n];
            let (how, col) = status(j);
            line_of(pm, &j.text, &how, col, off, pw, &mut y, k, true, Some(Tap::Job(n)), at);
        }
        None => line_of(pm, "Nothing running", "", 0, off, pw, &mut y, k, false, None, at),
    }
    let queued: Vec<usize> = (0..g.jobs.len()).filter(|n| g.jobs[*n].st == "queued").collect();
    if now.is_none() && !queued.is_empty() {
        button(pm, "Next", off + 16.0 * k, y + 4.0 * k, k, true, Tap::Next, at);
        y += 38.0 * k;
    }
    let next_fits = y + 26.0 * k + 32.0 * k <= foot;
    if next_fits {
        head(pm, "UP NEXT", off, &mut y, k);
    }
    match queued.first().filter(|_| next_fits) {
        Some(&n) => line_of(pm, &g.jobs[n].text, "", 0, off, pw, &mut y, k, g.jobs[n].id == jobs.ui.job, Some(Tap::Job(n)), at),
        None if next_fits => line_of(pm, "Nothing yet", "", 0, off, pw, &mut y, k, false, None, at),
        None => {}
    }
    let done: Vec<usize> = (0..g.jobs.len()).rev().filter(|n| g.jobs[*n].st == "done").collect();
    for (name, list, open, z) in [("Queued", &queued[queued.len().min(1)..], jobs.ui.queued, Tap::Queued), ("Done", &done[..], jobs.ui.done, Tap::Done)] {
        if !fits(y) {
            break;
        }
        let count = format!("{} {}", list.len(), if open { "\u{25be}" } else { "\u{25b8}" });
        say(pm, &count, false, 12.0 * k, off + pw - 16.0 * k - measure(&count, false, 12.0 * k), y + 20.0 * k, DIM);
        line_of(pm, name, "", 0, off, pw, &mut y, k, false, Some(z), at);
        for &n in list.iter().take(if open { usize::MAX } else { 0 }) {
            if !fits(y) {
                break;
            }
            line_of(pm, &g.jobs[n].text, "", 0, off + 10.0 * k, pw - 10.0 * k, &mut y, k, g.jobs[n].id == jobs.ui.job, Some(Tap::Job(n)), at);
        }
    }
    if fits(y) {
        line_of(pm, "Project Notes", "", 0, off, pw, &mut y, k, false, Some(Tap::Notes), at);
    }
    if fits(y) {
        line_of(pm, "Group Chat", "", 0, off, pw, &mut y, k, false, Some(Tap::GroupChat), at);
    }
    foot_button(pm, "New Job", off, pw, ph, k, Tap::NewJob, at);
}
fn foot_button(pm: &mut Pixmap, t: &str, off: f32, pw: f32, ph: f32, k: f32, z: Tap, at: &mut Vec<(R, Zone)>) {
    let r = R { x: off + 10.0 * k, y: ph - 46.0 * k, w: pw - 20.0 * k, h: 38.0 * k };
    fill(pm, r, r.h / 2.0, BUTTON);
    say(pm, t, true, 13.5 * k, r.x + (r.w - measure(t, true, 13.5 * k)) / 2.0, r.y + 24.0 * k, INK);
    at.push((r, Zone::Jobs(z)));
}

// ---- the box

/// What the box shows of the jobs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Job,
    New,
    Notes,
}

/// The tracker over a job that's under way, in ordinary pixels.
pub fn tracker_tall(jobs: &Jobs, page: Page) -> f32 {
    match jobs.open() {
        Some(o) if page == Page::Job && matches!(o.row.st.as_str(), "planning" | "plan" | "working") => 84.0,
        _ => 0.0,
    }
}
pub fn tracker(pm: &mut Pixmap, jobs: &Jobs, k: f32, at: &mut Vec<(R, Zone)>) {
    let Some(o) = jobs.open() else { return };
    let w = pm.width() as f32;
    let r = R { x: 12.0 * k, y: 6.0 * k, w: w - 24.0 * k, h: 72.0 * k };
    fill(pm, r, 12.0 * k, (21, 18, 43));
    edge(pm, r, 12.0 * k, (90, 74, 192), k);
    let (how, col) = status(&o.row);
    let s = 13.0 * k;
    let hw = measure(&how, false, s);
    say(pm, &fit(&o.row.text, s, r.w - 36.0 * k - hw), true, s, r.x + 11.0 * k, r.y + 20.0 * k, INK);
    say(pm, &how, false, s, r.x + r.w - 11.0 * k - hw, r.y + 20.0 * k, colour(col));
    let bar = R { x: r.x + 11.0 * k, y: r.y + 28.0 * k, w: r.w - 22.0 * k, h: 5.0 * k };
    fill(pm, bar, 2.5 * k, (44, 45, 56));
    let done = (o.row.step as f32 / o.row.steps.max(1) as f32).clamp(0.06, 1.0);
    fill(pm, R { w: bar.w * done, ..bar }, 2.5 * k, (139, 120, 240));
    let now = if o.row.now.is_empty() { if o.row.st == "working" { "Starting" } else { "Nothing has changed yet" }.to_string() } else { format!("Step {} of {}: {}", o.row.step, o.row.steps, o.row.now) };
    let stop = measure("Stop", false, s) + 26.0 * k;
    if o.row.st != "plan" {
        button(pm, "Stop", r.x + r.w - 11.0 * k - stop, r.y + 38.0 * k, k, false, Tap::Stop, at);
    }
    say(pm, &fit(&now, 12.0 * k, r.w - stop - 30.0 * k), false, 12.0 * k, r.x + 11.0 * k, r.y + 57.0 * k, DIM);
}

/// One thing down the page.
enum Item {
    Said(String, Vec<String>),
    Step(Vec<String>),
    /// a card: its edge and fill, its heading, its words, lines of a change, buttons
    Card { edge: (u8, u8, u8), fill: (u8, u8, u8), title: Vec<String>, text: Vec<String>, diff: Diff, buttons: Vec<(String, bool, Tap)> },
    Middle(Vec<String>),
}
const LINE: f32 = 18.0;
const DIFF_LINE: f32 = 15.0;

/// The buttons in rows: which, at what place, and how many rows.
fn rows(b: &[(String, bool, Tap)], room: f32) -> (Vec<(f32, usize)>, usize) {
    let (mut at, mut x, mut row) = (vec![], 0.0, 0);
    for (t, main, _) in b {
        let w = measure(t, *main, 13.0) + 26.0;
        if x > 0.0 && x + w > room {
            (x, row) = (0.0, row + 1);
        }
        at.push((x, row));
        x += w + 8.0;
    }
    (at, row + 1)
}
impl Item {
    fn tall(&self, wide: f32) -> f32 {
        match self {
            Item::Said(_, l) => 20.0 + l.len() as f32 * LINE + 10.0,
            Item::Step(l) => l.len() as f32 * 16.0 + 6.0,
            Item::Card { title, text, diff, buttons, .. } => {
                let b = if buttons.is_empty() { 0.0 } else { rows(buttons, wide - 52.0).1 as f32 * 36.0 + 4.0 };
                let d = if diff.is_empty() { 0.0 } else { diff.len() as f32 * DIFF_LINE + 16.0 };
                20.0 + (title.len() + text.len()) as f32 * LINE + d + b + 10.0
            }
            Item::Middle(l) => l.len() as f32 * LINE + 24.0,
        }
    }
}

fn card(edge: (u8, u8, u8), fill: (u8, u8, u8), title: &str, text: Vec<String>, diff: Diff, buttons: Vec<(&str, bool, Tap)>, wide: f32) -> Item {
    let title = if title.is_empty() { vec![] } else { wrap(title, 14.5, wide - 52.0) };
    Item::Card { edge, fill, title, text, diff, buttons: buttons.into_iter().map(|b| (b.0.to_string(), b.1, b.2)).collect() }
}
/// The lines of a change as they're drawn: every one of them, and a long one goes on underneath ('p', 'm' and 'c' are more of
/// a '+', a '-' and a ' ' line). Nothing is left out or cut short: what's allowed here has to be all there to read.
type Diff = std::sync::Arc<Vec<(char, String)>>;
fn whole(l: &[(char, String)], wide: f32) -> Diff {
    use std::hash::{Hash, Hasher};
    // (the page is laid out afresh for every picture of it, and a big change takes a while to measure)
    // (kept by the lines themselves as well as their sum: two changes are never taken for one another)
    static LAST: Mutex<Vec<(u64, Vec<(char, String)>, Diff)>> = Mutex::new(vec![]);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (l, wide.to_bits()).hash(&mut h);
    let key = h.finish();
    let mut last = LAST.lock().unwrap();
    if let Some(d) = last.iter().find(|x| x.0 == key && x.1 == l) {
        return d.2.clone();
    }
    let room = (wide - 80.0).max(60.0);
    let mut out = vec![];
    for (mark, t) in l {
        if *mark == '~' {
            out.push(('~', String::new()));
            continue;
        }
        let more = match mark { '+' => 'p', '-' => 'm', _ => 'c' };
        for (n, part) in wrap(&t.replace('\t', "  "), 11.5, room).into_iter().enumerate() {
            out.push((if n == 0 { *mark } else { more }, part));
        }
    }
    let d: Diff = std::sync::Arc::new(out);
    if last.len() >= 6 {
        last.remove(0);
    }
    last.push((key, l.to_vec(), d.clone()));
    d
}
fn none() -> Diff {
    std::sync::Arc::new(vec![])
}

fn items(jobs: &Jobs, page: Page, bot: &str, wide: f32) -> Vec<Item> {
    let text = |t: &str| wrap(t, 14.0, wide - 52.0);
    let mid = |t: &str| wrap(t, 14.0, wide - 40.0);
    let blue = ((139, 120, 240), (21, 18, 43));
    let grey = ((53, 55, 68), (17, 18, 24));
    let amber = (AMBER, (54, 43, 24));
    let mut out = vec![];
    if page == Page::New {
        let g = jobs.group();
        let name = g.map_or("", |g| &g.name);
        out.push(Item::Middle(mid(&if name.is_empty() { "What\u{2019}s the job?".to_string() } else { format!("What\u{2019}s the job for {name}?") })));
        out.push(Item::Middle(mid("It reads and makes a plan first. Nothing changes until you press Go.")));
        if g.is_some_and(|g| g.jobs.iter().any(|j| j.st != "done")) {
            out.push(Item::Middle(mid("A job is already under way, so this one waits its turn.")));
        }
        return out;
    }
    if page == Page::Notes {
        let notes = jobs.group().map_or("", |g| &g.notes);
        out.push(card(grey.0, grey.1, "Project Notes", text("Read before every job in this group."), none(), vec![], wide));
        out.push(card(grey.0, grey.1, "", if notes.is_empty() { text("Nothing yet.") } else { text(notes) }, none(), vec![("Change in the App", true, Tap::App)], wide));
        return out;
    }
    let Some(o) = jobs.open() else { return vec![Item::Middle(mid("Fetching the job\u{2026}"))] };
    let who = jobs.group_of(&o.row.id).map(|g| g.leader.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| bot.to_string());
    for (by, t) in &o.log {
        match by.as_str() {
            "step" => out.push(Item::Step(wrap(t, 12.5, wide - 40.0))),
            by => out.push(Item::Said(if by == "you" { "You".into() } else { who.clone() }, wrap(t, 14.0, wide - 28.0))),
        }
    }
    let row = &o.row;
    if let Some(q) = &o.question {
        let title = format!("{who} wants to {} {}", if q.new { "make" } else { "change" }, q.file);
        let mut why = if q.runs { text("This file can run code on its own, so it asks even when working on its own.") } else { vec![] };
        why.extend(text("No answer in 5 minutes counts as Deny."));
        let mut b = vec![("Allow", true, Tap::Answer(q.n, 0)), ("Deny", false, Tap::Answer(q.n, 1))];
        if q.every {
            b.push(("Allow All for This Job", false, Tap::Answer(q.n, 2)));
        }
        out.push(card(amber.0, amber.1, &title, why, whole(&q.lines, wide), b, wide));
    } else if row.st == "plan" {
        let l: Vec<String> = o.plan.iter().enumerate().flat_map(|(i, p)| text(&format!("{}. {p}", i + 1))).chain(text(if row.own { "It will then work on its own. Stop and Undo still work." } else { "It will ask before each file change." })).collect();
        out.push(card(blue.0, blue.1, "Plan", l, none(), vec![("Go", true, Tap::Go), ("Cancel", false, Tap::Cancel)], wide));
    } else if row.st == "queued" {
        out.push(card(grey.0, grey.1, "Waiting Its Turn", vec![], none(), vec![("Do This Next", true, Tap::First), ("Remove", false, Tap::Remove)], wide));
    } else if row.st == "done" {
        let mut l = vec![];
        if let Some((what, how)) = &o.sum {
            l.extend(text("What changed"));
            l.extend(text(what));
            l.extend(text("How to try it"));
            l.extend(text(how));
        } else if !row.why.is_empty() {
            l.extend(text(&row.why));
        }
        let mut b = vec![];
        if o.undo {
            b.push(("Show Changes", false, Tap::Changes));
            b.push(("Undo", false, Tap::Undo));
        }
        b.push((if jobs.ui.sure == row.id { "Sure? Undo Goes Too" } else { "Remove" }, false, Tap::Remove));
        out.push(card(grey.0, grey.1, if o.sum.is_some() { "Job Summary".into() } else { status(row).0 }.as_str(), l, none(), b, wide));
    }
    if let Some(s) = jobs.since.as_ref().filter(|s| s.0 == row.id) {
        out.push(card(amber.0, amber.1, "Changed Since", text(&format!("These have been changed since the job: {}. Undo would put them back as they were before it.", s.1.join(", "))), none(), vec![("Undo Anyway", false, Tap::UndoAnyway)], wide));
    }
    if let Some(c) = jobs.changes.as_ref().filter(|c| c.0 == row.id) {
        for f in &c.1 {
            out.push(card(grey.0, grey.1, &f.name, if f.why.is_empty() { vec![] } else { text(&f.why) }, whole(&f.lines, wide), vec![], wide));
        }
    }
    out
}

/// How tall the page is, in ordinary pixels.
pub fn tall(jobs: &Jobs, page: Page, bot: &str, wide: f32) -> f32 {
    items(jobs, page, bot, wide).iter().map(|i| i.tall(wide)).sum::<f32>() + 10.0
}

/// The page, from `y` down.
pub fn draw(pm: &mut Pixmap, jobs: &Jobs, page: Page, bot: &str, mut y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let wide = w / k;
    for i in items(jobs, page, bot, wide) {
        let tall = i.tall(wide) * k;
        if y + tall > 0.0 && y < h {
            match &i {
                Item::Said(who, l) => {
                    say(pm, who, true, 13.0 * k, 14.0 * k, y + 16.0 * k, SOFT);
                    for (n, t) in l.iter().enumerate() {
                        say(pm, t, false, 14.0 * k, 14.0 * k, y + (36.0 + n as f32 * LINE) * k, INK);
                    }
                }
                Item::Step(l) => {
                    for (n, t) in l.iter().enumerate() {
                        say(pm, t, false, 12.5 * k, 26.0 * k, y + (12.0 + n as f32 * 16.0) * k, DIM);
                    }
                }
                Item::Middle(l) => {
                    for (n, t) in l.iter().enumerate() {
                        say(pm, t, false, 14.0 * k, (w - measure(t, false, 14.0 * k)) / 2.0, y + (28.0 + n as f32 * LINE) * k, DIM);
                    }
                }
                Item::Card { edge: e, fill: f, title, text, diff, buttons } => {
                    let c = R { x: 14.0 * k, y, w: w - 28.0 * k, h: tall - 10.0 * k };
                    fill(pm, c, 14.0 * k, *f);
                    edge(pm, c, 14.0 * k, *e, 1.4 * k);
                    let x = c.x + 12.0 * k;
                    let mut ly = y + 24.0 * k;
                    for t in title {
                        say(pm, t, true, 14.5 * k, x, ly, INK);
                        ly += LINE * k;
                    }
                    for t in text {
                        say(pm, t, false, 14.0 * k, x, ly, INK);
                        ly += LINE * k;
                    }
                    if !diff.is_empty() {
                        let top = ly - 8.0 * k;
                        let back = R { x: c.x + 8.0 * k, y: top, w: c.w - 16.0 * k, h: (diff.len() as f32 * DIFF_LINE + 10.0) * k };
                        fill(pm, back, 8.0 * k, (15, 16, 20));
                        for (n, (mark, t)) in diff.iter().enumerate() {
                            let dy = top + (5.0 + n as f32 * DIFF_LINE) * k;
                            if dy + DIFF_LINE * k < 0.0 || dy > h {
                                continue;
                            }
                            if let Some(bg) = match mark { '+' | 'p' => Some((31, 52, 39)), '-' | 'm' => Some((61, 36, 33)), _ => None } {
                                fill(pm, R { x: back.x, y: dy, w: back.w, h: DIFF_LINE * k }, 0.0, bg);
                            }
                            let shown: String = match mark { '~' => "\u{2026}".into(), '+' | '-' | ' ' => format!("{mark} {t}"), _ => format!("  {t}") };
                            say(pm, &fit(&shown, 11.5 * k, back.w - 14.0 * k), false, 11.5 * k, back.x + 7.0 * k, dy + 11.5 * k, INK);
                        }
                        ly = back.y + back.h + 16.0 * k;
                    }
                    let (places, _) = rows(buttons, wide - 52.0);
                    for ((t, main, z), (bx, row)) in buttons.iter().zip(places) {
                        button(pm, t, x + bx * k, ly - 6.0 * k + row as f32 * 36.0 * k, k, *main, *z, at);
                    }
                }
            }
        }
        y += tall;
    }
}

/// The row under Changes on a job's page: the model and effort for this job.
pub fn this_job(pm: &mut Pixmap, jobs: &Jobs, x: f32, y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    say(pm, "This job:", false, 12.5 * k, x, y + 19.0 * k, DIM);
    let mut x = x + measure("This job:", false, 12.5 * k) + 8.0 * k;
    for p in [Pick::Model, Pick::Effort] {
        x += button(pm, &jobs.button_says(p), x, y, k, false, Tap::Menu(p), at) + 6.0 * k;
    }
}

/// The row over the field: Changes for a job, or Ask and Do a Job in the group's chat.
pub fn row_over(pm: &mut Pixmap, jobs: &Jobs, page: Option<Page>, x: f32, y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let (label, a, b) = match page {
        None => ("", ("Ask", !jobs.ui.doing, Tap::Doing(false)), ("Do a Job", jobs.ui.doing, Tap::Doing(true))),
        Some(p) => {
            let own = jobs.own(p == Page::New);
            ("Changes:", ("Ask Me", !own, Tap::Own(false)), ("Work on Its Own", own, Tap::Own(true)))
        }
    };
    let mut x = x;
    if !label.is_empty() {
        say(pm, label, false, 12.5 * k, x, y + 19.0 * k, DIM);
        x += measure(label, false, 12.5 * k) + 8.0 * k;
    }
    for (t, on, z) in [a, b] {
        x += button(pm, t, x, y, k, on, z, at) + 6.0 * k;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_of_a_change_is_shown() {
        let long = format!("let a = 1;{}run_this();", " ".repeat(300));
        let mut l: Vec<(char, String)> = (0..500).map(|n| ('+', format!("line {n}"))).collect();
        l.push(('+', long.clone()));
        l.push(('~', String::new()));
        l.push((' ', "\tend".into()));
        let d = whole(&l, 400.0);
        assert_eq!(d.iter().filter(|x| x.0 == '+').count(), 501, "every line, however many");
        let again: String = d.iter().skip(500).take_while(|x| x.0 != '~').map(|x| x.1.as_str()).collect::<Vec<_>>().join(" ");
        assert!(d.iter().any(|x| x.0 == 'p') && again.contains("let a = 1;") && again.ends_with("run_this();"), "a long line goes on underneath: {again:?}");
        assert!(d.iter().all(|x| measure(&x.1, false, 11.5) <= 320.0), "and none is wider than the card");
        assert!(std::sync::Arc::ptr_eq(&d, &whole(&l, 400.0)) && d.last().unwrap().1 == "  end");
    }

    #[test]
    fn hears_and_draws() {
        let v = crate::json::parse(r#"{"t":"jobs","state":{"groups":[{"id":"t1","name":"Coding","leader":"Buddy","project":"recipe-box","notes":"Keep it simple.","jobs":[{"id":"j1","text":"Add a search box","st":"working","steps":3,"step":2,"now":"Add it","needs":"Allow or Deny: change list.js"}]}]},"one":{"id":"j1","text":"Add a search box","st":"working","needs":"Allow or Deny","log":[{"who":"you","text":"Add a search box."},{"who":"step","text":"Read 6 files"}],"plan":["Read","Add"],"question":{"n":4,"file":"list.js","every":true,"lines":[["-","draw();"],["+","box();"]]}}}"#).unwrap();
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        hear(&v);
        let h = std::mem::take(&mut *HEARD.lock().unwrap());
        let mut j = Jobs { state: Arc::new(h.state.unwrap()), one: h.one.map(Arc::new), ..Default::default() };
        (j.ui.job, j.ui.group, j.ui.tab) = ("j1".into(), "t1".into(), true);
        assert_eq!(j.needs().len(), 1);
        assert_eq!(status(&j.open().unwrap().row).0, "Waiting on You");
        let mut pm = Pixmap::new(400, 600).unwrap();
        let mut at = vec![];
        draw(&mut pm, &j, Page::Job, "Bot", 0.0, 1.0, &mut at);
        for a in 0..3 {
            assert!(at.iter().any(|(_, z)| *z == Zone::Jobs(Tap::Answer(4, a))), "{a}");
        }
        at.clear();
        side(&mut pm, &j, 0.0, 236.0, 600.0, 40.0, 1.0, &mut at);
        assert!(at.iter().any(|(_, z)| *z == Zone::Jobs(Tap::Job(0))) && at.iter().any(|(_, z)| *z == Zone::Jobs(Tap::NewJob)));
    }

    fn has(at: &[(R, Zone)], t: Tap) -> bool {
        at.iter().any(|(_, z)| *z == Zone::Jobs(t))
    }
    /// The tests share `HEARD`, so they take turns.
    static TURN: Mutex<()> = Mutex::new(());
    fn heard(v: &str) -> Heard {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        hear(&crate::json::parse(v).unwrap());
        std::mem::take(&mut *HEARD.lock().unwrap())
    }

    #[test]
    fn model_and_effort_for_one_job() {
        let h = heard(r#"{"t":"jobs","state":{"groups":[{"id":"t1","name":"Coding","project":"recipe-box","model":"opus","effort":"","jobs":[{"id":"j1","text":"Add a search box","st":"plan"}]}]},"one":{"id":"j1","text":"Add a search box","st":"plan","use_model":"","use_effort":"xhigh"},"models":[{"id":"","name":"Default (Opus 5.6)","about":"x"},{"id":"opus","name":"Opus 5.6","about":"For complex work"},{"id":"fable","name":"Fable 5.2","about":"Hard things","extra":true}]}"#);
        let mut j = Jobs { state: Arc::new(h.state.unwrap()), one: h.one.map(Arc::new), models: Arc::new(h.models.unwrap()), ..Default::default() };
        j.ui.job = "j1".into();
        assert_eq!((j.button_says(Pick::Model), j.button_says(Pick::Effort)), ("Model: Opus 5.6 \u{25be}".into(), "Effort: Extra High \u{25be}".into()));
        assert!(j.menu().is_empty() && j.chosen(0).is_none(), "nothing is down");
        j.ui.menu = Some(Pick::Model);
        let l = j.menu();
        assert_eq!(l.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["Same as the Project", "Opus 5.6", "Fable 5.2"]);
        assert_eq!((l[0].1.as_str(), l[0].2), ("Opus 5.6", true), "it shows what the project has");
        assert!(l[2].1.starts_with("Costs extra"), "one that's charged for says so");
        assert_eq!((j.chosen(0), j.chosen(2), j.chosen(3)), (Some(("model", String::new())), Some(("model", "fable".into())), None));
        j.ui.menu = Some(Pick::Effort);
        let l = j.menu();
        assert_eq!(l.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["Same as the Project", "Low", "Medium", "High", "Extra High", "Max"]);
        assert!(l[0].1.ends_with("Own Choice") && l[4].2 && !l[0].2);
        assert_eq!((j.chosen(1), j.chosen(5), j.chosen(6)), (Some(("effort", "low".into())), Some(("effort", "max".into())), None));
        let mut pm = Pixmap::new(400, 600).unwrap();
        // a big box and a small one: every choice can be pressed, inside it
        for tall in [500.0, 170.0] {
            let area = R { x: 0.0, y: 50.0, w: 400.0, h: tall };
            let mut at = vec![];
            menu(&mut pm, &j, area, 1.0, &mut at);
            for n in 0..6 {
                let (r, _) = at.iter().find(|(_, z)| *z == Zone::Jobs(Tap::Choose(n))).unwrap();
                assert!(r.y >= area.y && r.y + r.h <= area.y + area.h, "{tall} {n}");
            }
            assert_eq!(at.last().unwrap().1, Zone::Jobs(Tap::MenuShut), "and a press elsewhere puts it away");
        }
        let mut at = vec![];
        this_job(&mut pm, &j, 10.0, 10.0, 1.0, &mut at);
        assert!(has(&at, Tap::Menu(Pick::Model)) && has(&at, Tap::Menu(Pick::Effort)) && at.iter().all(|(r, _)| r.x + r.w <= 400.0));
    }

    #[test]
    fn search_past_jobs() {
        let h = heard(r#"{"t":"jobs","state":{"groups":[{"id":"t1","name":"Coding","jobs":[]}]},"found":{"q":"search","all":2,"hits":[{"job":"j1","name":"Add a search box","group":"Coding","st":"done","how":"done","when":"Today 14:05","bit":""},{"job":"j2","name":"Tidy the header","group":"Website","st":"done","how":"done","when":"12 Dec","bit":"\u2026moved the search button\u2026"}]}}"#);
        let mut j = Jobs { state: Arc::new(h.state.unwrap()), found: h.found.map(Arc::new), ..Default::default() };
        j.ui.tab = true;
        let draw = |j: &Jobs| {
            let mut pm = Pixmap::new(236, 600).unwrap();
            let mut at = vec![];
            side(&mut pm, j, 0.0, 236.0, 600.0, 40.0, 1.0, &mut at);
            at
        };
        let at = draw(&j);
        assert!(has(&at, Tap::Search) && has(&at, Tap::Group(0)) && !has(&at, Tap::Found(0)), "before anything is typed");
        (j.ui.finding, j.ui.query) = (true, "search ".into());
        let at = draw(&j);
        assert!(has(&at, Tap::Found(0)) && has(&at, Tap::Found(1)) && !has(&at, Tap::Group(0)) && !has(&at, Tap::NewGroup));
        j.ui.query = "searching".into();
        assert!(!has(&draw(&j), Tap::Found(0)), "what was found for something else isn't shown");
        assert_eq!(words_of("  two   words "), "two words");
    }
}
