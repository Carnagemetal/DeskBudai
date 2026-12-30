//! What joined Companions are doing on the desktop just now. Each has one of these: the one that has the group's box starts
//! the games, the bridge passes that on to all of them with the moment it begins, and each works its own part out.

use super::idle::{self, Cast, Prop};
use super::moves::{Moves, Other, Seen};
use super::update::gather;
use super::{Kind, Part, Picker, Pose, STILL, Settings, Smooth, built};
use crate::face::{Mood, Nudge};
use crate::json::Json;
use crate::spring::Eyes;
use crate::team::Team;
use serde_json::{Value, json};
use std::sync::Mutex;

/// What the bridge has told it, waiting for its next picture.
#[derive(Debug, PartialEq)]
pub enum Told {
    Set(Settings),
    /// show this one: Play was pressed in the app
    Show(Kind),
    /// from the one that has the box, for all of them: it begins `at` (ms since 1970)
    Play { kind: Kind, seed: u32, at: i64, with: Option<String> },
    Hush,
    Answering(String),
    /// one that's on its own is being carried about, over a place beside `near`
    Carry { id: String, on: bool, near: String },
    /// the whole group is, by this one of them
    Haul { id: String, on: bool },
}
pub static TOLD: Mutex<Vec<Told>> = Mutex::new(Vec::new());

/// A message about playing together. False: it isn't one.
pub fn read(v: &Json) -> bool {
    let Some(told) = heard(v) else { return false };
    if let (Some(t), Ok(mut l)) = (told, TOLD.lock()) {
        // (nobody is looking: only the settings matter then)
        if l.len() > 200 {
            l.retain(|t| matches!(t, Told::Set(_)));
        }
        l.push(t);
    }
    true
}
/// What it says, if that's anything it knows.
fn heard(v: &Json) -> Option<Option<Told>> {
    let id = |k: &str| v.str(k).unwrap_or("").to_string();
    let on = v.bool("on") == Some(true);
    let kind = || {
        let n = |k: &str| v.int(k).and_then(|n| u8::try_from(n).ok());
        Some((super::PARTS.get(n("part")? as usize)?.0, n("n")?)).filter(|k| built(*k))
    };
    let told = match v.str("t") {
        Some("group_set") => Some(Told::Set(Settings::from_json(&plain(v)))),
        Some("group_show") => kind().map(Told::Show),
        Some("group_play") => kind().map(|kind| Told::Play { kind, seed: v.int("seed").unwrap_or(0).max(0) as u32, at: v.num("at").unwrap_or(0.0) as i64, with: v.str("with").map(String::from) }),
        Some("group_hush") => Some(Told::Hush),
        Some("group_answering") => Some(Told::Answering(id("id"))),
        Some("group_carry") => Some(Told::Carry { id: id("id"), on, near: id("near") }),
        Some("group_haul") => Some(Told::Haul { id: id("id"), on }),
        _ => return None,
    };
    Some(told)
}
/// The settings are read the same way here and in the bridge.
fn plain(v: &Json) -> Value {
    match v {
        Json::Obj(l) => Value::Object(l.iter().map(|(k, v)| (k.clone(), plain(v))).collect()),
        Json::Bool(b) => json!(b),
        Json::Num(n) => json!(*n as i64),
        _ => Value::Null,
    }
}

/// How things are around this one, as its window and the engine know it.
#[derive(Clone, Debug, Default)]
pub struct Around {
    pub now: u64,
    /// ms since 1970: the clock they all share
    pub clock: i64,
    /// Windows' setting and a full screen program don't stand in the way
    pub may: bool,
    /// only its face is showing, with nothing going on; and the mouse isn't on it
    pub free: bool,
    pub untouched: bool,
    /// its games are switched on
    pub playful: bool,
    /// (as far as its window knows)
    pub clear: bool,
    /// its window's top left corner, where a window is 480 wide
    pub at: (f32, f32),
    /// the mouse is dragging it, on its own; or its whole group by it
    pub held: bool,
    pub hauling: bool,
    /// the nearest one it could join while it's dragged, or the one that's carried about: who, its middle from this one's
    /// (in windows), and whether it's over a place to join
    pub other: Option<(String, (f32, f32), bool)>,
    /// the box they share is open here, with nothing going on in it
    pub boxed: bool,
    /// nobody has used the chat box for long enough that a big animation may fill it
    pub alone: bool,
    /// who is answering, as the one that has the box knows
    pub answering: Option<String>,
}

struct Game {
    kind: Kind,
    cast: Cast,
    ids: Vec<String>,
    me: usize,
    begun: u64,
}

/// How long after somebody was in the way the next game is tried, and what comes between a move and the first one.
const AGAIN: u64 = 40_000;
/// The numbers for `Smooth`: nothing, the moves, and then each game that's played.
const MOVES: u32 = 1;

#[derive(Default)]
pub struct Live {
    pub set: Settings,
    pub picker: Picker,
    moves: Moves,
    smooth: Smooth,
    game: Option<Game>,
    games: u32,
    next: Option<u64>,
    /// the same for the big ones
    next_big: Option<u64>,
    /// the group as it was last
    cells: Vec<crate::group::Cell>,
    answering: String,
    carried: Option<(String, String)>,
    hauled: Option<String>,
    /// `None`: it hasn't said yet, since the group or the one with its box changed
    told_answering: Option<String>,
    host: String,
    told_carry: Option<String>,
    told_haul: bool,
    /// one of the moves, shown from the app: which, whose, and since when
    shown: Option<(u8, String, u64)>,
    /// for the bridge
    pub say: Vec<Value>,
    /// asked for from the app
    pub show: Option<Kind>,
    /// how far the face's picture is carried in its window
    pub by: (f32, f32),
    /// the little pill over its window: what it says, how solid it is, and how far it has risen
    pub pill: Option<(String, f32, f32)>,
    t: f32,
}
impl Live {
    fn tell(&mut self, what: &str, mut m: Value) {
        (m["t"], m["do"]) = (json!("group"), json!(what));
        self.say.push(m);
    }
    pub fn playing(&self) -> bool {
        self.game.is_some()
    }
    /// Every frame counts.
    pub fn moving(&self) -> bool {
        self.game.is_some() || self.smooth.now.is_some() || self.carried.is_some()
    }
    /// The one that's carried about, and beside whom it could join.
    pub fn carried(&self) -> Option<(&str, &str)> {
        self.carried.as_ref().map(|c| (c.0.as_str(), c.1.as_str()))
    }
    /// Another of the group is dragging them all.
    pub fn hauled(&self) -> bool {
        self.hauled.is_some()
    }
    /// It's knocked about, so where the windows are isn't where they belong.
    pub fn shaking(&self) -> bool {
        self.game.as_ref().is_some_and(|g| matches!(g.kind, (Part::Idle, 6 | 7)))
    }
    pub fn allows(&self, k: Kind, may: bool) -> bool {
        may && self.set.allows(k)
    }
    /// Stop the game for all of them.
    pub fn hush(&mut self) {
        if self.game.take().is_some() {
            self.tell("hush", json!({}));
            self.next = None;
        }
    }

    fn hear(&mut self, team: &Team, a: &Around) {
        let told = TOLD.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
        self.hears(told, team, a);
    }
    pub fn hears(&mut self, told: Vec<Told>, team: &Team, a: &Around) {
        for t in told {
            match t {
                Told::Set(s) => {
                    if s.every != self.set.every || s.on != self.set.on {
                        self.next = None;
                    }
                    if s.big_every != self.set.big_every || s.big_on != self.set.big_on {
                        self.next_big = None;
                    }
                    self.set = s;
                }
                // (win.rs opens or shuts the box first, if that's needed)
                Told::Show(k) if team.hosting().is_some() => self.show = Some(k),
                Told::Show(_) => {}
                Told::Play { kind, seed, at, with } => self.play(kind, seed, at, with, team, a),
                Told::Hush => {
                    if self.game.take().is_some() {
                        self.next = None;
                    }
                }
                Told::Answering(id) => self.answering = id,
                Told::Carry { id, on, near } => {
                    if on {
                        self.carried = Some((id, near));
                    } else if self.carried.as_ref().is_some_and(|c| c.0 == id) {
                        self.carried = None;
                    }
                }
                Told::Haul { id, on } => self.hauled = on.then_some(id),
            }
        }
    }
    fn play(&mut self, kind: Kind, seed: u32, at: i64, with: Option<String>, team: &Team, a: &Around) {
        let Some(g) = team.group() else { return };
        // (a clock that has been set meanwhile mustn't leave it waiting)
        let begun = a.now.saturating_add_signed((at - a.clock).clamp(-2000, 2000));
        if kind.0 == Part::Moves && kind != idle::COPYCAT {
            self.shown = with.map(|w| (kind.1, w, begun));
            return;
        }
        let cast = Cast { cells: g.cells.iter().map(|c| (c.1, c.2)).collect(), seed, lead: g.cells.iter().position(|c| c.0 == g.host).unwrap_or(0), shelf: None };
        let Some(me) = g.cells.iter().position(|c| c.0 == team.me).filter(|_| idle::fits(kind, &cast)) else { return };
        self.games = self.games % 1000 + 1;
        self.game = Some(Game { kind, cast, ids: g.cells.iter().map(|c| c.0.clone()).collect(), me, begun });
        if !a.free || !a.may {
            self.hush();
        }
    }
    /// Have all of them play this one.
    pub fn start(&mut self, kind: Kind, team: &Team, with: Option<&str>) {
        let mut m = json!({"part": kind.0 as u8, "n": kind.1, "seed": self.picker.roll(i32::MAX as u32)});
        if kind.0 == Part::Moves && kind != idle::COPYCAT {
            // it's about one of the others
            let l: Vec<String> = team.group().map_or(vec![], |g| g.cells.iter().filter(|c| c.0 != g.host).map(|c| c.0.clone()).collect());
            m["with"] = json!(with.map(String::from).or_else(|| l.get(self.picker.roll(l.len() as u32) as usize).cloned()));
        }
        self.tell("play", m);
    }
    /// The one with the box chooses a game now and then.
    fn choose(&mut self, team: &Team, a: &Around) {
        let Some(g) = team.hosting().filter(|g| !g.open && !g.bar && self.set.on) else {
            self.next = None;
            return;
        };
        let wait = |s: &mut Self| s.set.every as u64 * 60_000 * (70 + s.picker.roll(60) as u64) / 100;
        let next = self.next.unwrap_or_else(|| a.now + wait(self));
        self.next = Some(next);
        if a.now < next || self.game.is_some() {
            return;
        }
        if !a.free || !a.untouched || !a.may || a.held || a.hauling || self.carried.is_some() || !self.answering.is_empty() {
            self.next = Some(a.now + AGAIN);
            return;
        }
        let cast = Cast { cells: g.cells.iter().map(|c| (c.1, c.2)).collect(), ..Default::default() };
        let l: Vec<u8> = idle::BUILT.iter().copied().filter(|n| idle::fits((Part::Idle, *n), &cast) && self.set.allows((Part::Idle, *n))).collect();
        // (Copycat is one of the moves in the list, but it takes its turn with these)
        let copy = idle::fits(idle::COPYCAT, &cast) && self.set.allows(idle::COPYCAT) && self.picker.roll(l.len() as u32 + 1) == 0;
        let kind = if copy { Some(idle::COPYCAT) } else { self.picker.one_of(Part::Idle, &l, &self.set).map(|n| (Part::Idle, n)) };
        self.next = Some(a.now + wait(self));
        if let Some(k) = kind {
            self.start(k, team, None);
        }
    }
    /// A big one now and then: the one with the box chooses for its group, and one that isn't joined to any for itself. The
    /// bridge sees to it, as the windows may have to move, and guests may have to come.
    fn choose_big(&mut self, team: &Team, a: &Around) {
        if !self.set.big_on || team.group().map_or(!a.playful, |g| g.host != team.me || g.open && !self.set.big_box || g.bar) {
            self.next_big = None;
            return;
        }
        let wait = |s: &mut Self| s.set.big_every as u64 * 60_000 * (70 + s.picker.roll(60) as u64) / 100;
        let next = self.next_big.unwrap_or_else(|| a.now + wait(self));
        self.next_big = Some(next);
        if a.now < next {
            return;
        }
        if self.game.is_some() || !(a.boxed || a.free && a.untouched) || !a.may || a.held || a.hauling || self.carried.is_some() || !self.answering.is_empty() {
            self.next_big = Some(a.now + AGAIN);
            return;
        }
        let cells = team.group().map_or(vec![(0, 0)], |g| g.cells.iter().map(|c| (c.1, c.2)).collect::<Vec<_>>());
        // (its own chat box is open and nobody's using it: only what can fill that)
        let own_box = team.group().is_none() && a.boxed;
        if own_box && !self.set.big_box {
            self.next_big = Some(a.now + AGAIN);
            return;
        }
        let l: Vec<u8> = gather::BUILT.iter().copied().filter(|n| !own_box || gather::fills_box(*n)).filter(|n| {
            let many = gather::number(*n, cells.len(), self.set.wants(*n), false);
            many.is_some_and(|m| self.set.move_windows || a.boxed || m > cells.len()) || gather::as_they_stand(*n, &cells).is_some()
        }).collect();
        self.next_big = Some(a.now + wait(self));
        if let Some(n) = self.picker.one_of(Part::Big, &l, &self.set) {
            self.tell("up_play", json!({"n": n}));
        }
    }

    /// One picture's worth. What the eyes do, if they're to do anything but rest.
    pub fn tick(&mut self, team: &Team, a: &Around) -> Option<(Nudge, Option<Mood>)> {
        // (first who is in it: what's said next is about them)
        self.regroup(team);
        self.hear(team, a);
        self.ticks(team, a)
    }
    /// Somebody came or went: what was going on is over.
    fn regroup(&mut self, team: &Team) {
        let cells = team.group().map_or(&[][..], |g| &g.cells);
        let host = team.group().map_or("", |g| &g.host);
        if self.cells != cells || self.host != host {
            (self.cells, self.host) = (cells.to_vec(), host.into());
            (self.next, self.next_big, self.hauled) = (None, None, None);
            // (whoever has the box now says how it is)
            self.answering.clear();
            self.told_answering = None;
            // (each of them sees this: nobody has to be told)
            self.game = None;
            if self.shown.as_ref().is_some_and(|s| !cells.iter().any(|c| c.0 == s.1)) {
                self.shown = None;
            }
        }
    }
    pub fn ticks(&mut self, team: &Team, a: &Around) -> Option<(Nudge, Option<Mood>)> {
        self.regroup(team);
        if self.carried.as_ref().is_some_and(|c| team.get(&c.0).is_none()) {
            self.carried = None;
        }
        let speed = self.set.speed as f32 / 100.0;
        // ---- the others are told what the mouse is doing with this one, and who's answering
        if a.held {
            let near = a.other.as_ref().filter(|o| o.2).map_or(String::new(), |o| o.0.clone());
            if self.told_carry.as_ref() != Some(&near) {
                self.tell("carry", json!({"on": true, "near": near}));
                self.told_carry = Some(near);
            }
        } else if self.told_carry.take().is_some() {
            self.tell("carry", json!({"on": false}));
        }
        if a.hauling != self.told_haul {
            self.told_haul = a.hauling;
            self.tell("haul", json!({"on": a.hauling}));
        }
        if team.hosting().is_some() {
            let who = a.answering.clone().unwrap_or_default();
            if self.told_answering.as_ref() != Some(&who) {
                self.tell("answering", json!({"id": who}));
                self.told_answering = Some(who);
            }
        } else {
            self.told_answering = None;
        }

        // ---- the game
        if self.game.is_some() && (!a.free || !a.may || !a.untouched && self.set.skip || a.held || a.hauling || self.hauled.is_some()) {
            self.hush();
        }
        self.choose(team, a);
        self.choose_big(team, a);
        self.t = self.game.as_ref().map_or(0.0, |g| a.now.saturating_sub(g.begun) as f32 / 1000.0 * speed);
        if self.game.as_ref().is_some_and(|g| self.t >= idle::length(g.kind, &g.cast)) {
            self.game = None;
        }

        // ---- being joined, taken out and dragged about
        let mut showing = None;
        if let Some((n, who, since)) = self.shown.clone() {
            let t = a.now.saturating_sub(since) as f32 / 1000.0 * speed;
            if a.now >= since {
                showing = Some((n, who, t));
            }
            if t > 8.0 || !a.free || a.held || a.hauling || self.carried.is_some() {
                (self.shown, showing) = (None, None);
            }
        }
        let pass = showing.as_ref().filter(|s| s.0 == 2 && s.2 < 2.6).map(|s| s.1.clone());
        let answering = pass.or(Some(self.answering.clone()).filter(|w| !w.is_empty()));
        let (set, may) = (&self.set, a.may);
        let allowed = |n: u8| may && set.allows((Part::Moves, n)) || showing.as_ref().is_some_and(|s| s.0 == n);
        let seen = Seen {
            now: a.now,
            speed,
            allowed: &allowed,
            team,
            held: a.held,
            group_held: self.hauled.as_deref().or(a.hauling.then_some(team.me.as_str())),
            at: a.at,
            other: a.other.as_ref().map(|(who, way, near)| Other { who, way: *way, near: *near }),
            answering: answering.as_deref(),
        };
        self.moves.show_one(&seen, showing.as_ref().map(|s| (s.0, s.1.as_str(), s.2)));
        let moved = self.moves.tick(&seen);
        self.pill = moved.as_ref().and_then(|m| m.say.clone());

        // ---- the two together
        let (what, pose) = match (&self.game, moved) {
            (Some(g), _) => (MOVES + self.games, Some(if a.now < g.begun { STILL } else { idle::pose(g.kind, &g.cast, g.me, self.t) })),
            (None, Some(m)) => (MOVES, Some(m.pose)),
            _ => (0, None),
        };
        let pose: Option<Pose> = self.smooth.step(a.now, what, pose);
        let (pose, by) = pose.map_or((None, (0.0, 0.0)), |p| {
            let (p, by) = idle::split(p);
            (Some(p), by)
        });
        self.by = by;
        pose.map(|p| p.nudge())
    }

    /// How far its window is knocked, in window widths.
    pub fn shake(&self) -> (f32, f32) {
        let v = self.game.as_ref().filter(|_| self.t > 0.0).map_or((0.0, 0.0), |g| idle::shake(g.kind, &g.cast, g.me, self.t));
        (v.0 / 480.0, v.1 / 480.0)
    }
    fn props(&self) -> Option<(&Game, Vec<Prop>)> {
        let g = self.game.as_ref().filter(|_| self.t > 0.0)?;
        Some((g, idle::props(g.kind, &g.cast, self.t))).filter(|p| !p.1.is_empty())
    }
    fn looks(g: &Game, team: &Team) -> Vec<Eyes> {
        g.ids.iter().map(|i| team.get(i).map_or(Eyes { theme: 2, col: (246, 246, 248), upright: false }, |m| m.eyes())).collect()
    }
    /// There's more to draw than the eyes.
    pub fn draws(&self) -> bool {
        self.by != (0.0, 0.0) || self.props().is_some()
    }
    /// What there is to see of the game in its own window, over the face.
    pub fn draw(&self, team: &Team, pm: &mut tiny_skia::Pixmap) {
        if let Some((g, l)) = self.props() {
            let (c, k) = (g.cast.cells[g.me], pm.width() as f32 / 480.0);
            idle::paint(&l, pm, k, (-c.0 as f32 * 480.0 * k, -c.1 as f32 * 480.0 * k), &Self::looks(g, team));
        }
    }
    /// It goes outside the windows, and this one has to draw it there.
    pub fn outside(&self, team: &Team) -> bool {
        team.hosting().is_some() && self.game.as_ref().is_some_and(|g| self.t > 0.0 && idle::outside(g.kind))
    }
    /// The same all round the group: `k` pixels to a window's 480, with `room` pixels round it all. The windows themselves
    /// are left clear, as each draws what's in it.
    pub fn draw_outside(&self, team: &Team, side: f32, room: f32) -> Option<tiny_skia::Pixmap> {
        let (g, l) = self.props()?;
        let far = |f: fn(&(i32, i32)) -> i32| g.cast.cells.iter().map(f).max().unwrap_or(0) as f32 + 1.0;
        let mut pm = tiny_skia::Pixmap::new((far(|c| c.0) * side + 2.0 * room) as u32, (far(|c| c.1) * side + 2.0 * room) as u32)?;
        idle::paint(&l, &mut pm, side / 480.0, (room, room), &Self::looks(g, team));
        let clear = tiny_skia::Paint { blend_mode: tiny_skia::BlendMode::Clear, ..Default::default() };
        for c in &g.cast.cells {
            if let Some(r) = tiny_skia::Rect::from_xywh(room + c.0 as f32 * side, room + c.1 as f32 * side, side, side) {
                pm.fill_rect(r, &clear, tiny_skia::Transform::identity(), None);
            }
        }
        Some(pm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group::Cell;
    use crate::team::{Group, Member};

    /// Some Companions on one desktop, with a bridge between them that takes a moment.
    struct Desk {
        ids: Vec<&'static str>,
        groups: Vec<Group>,
        on: Vec<Live>,
        around: Vec<Around>,
        now: u64,
        post: Vec<(u64, usize, Told)>,
        /// how each one's eyes were, and what has been said
        eyes: Vec<Option<(Nudge, Option<Mood>)>>,
        said: Vec<(usize, Value)>,
    }
    const CLOCK: i64 = 1_798_000_000_000;
    impl Desk {
        fn new(ids: &[&'static str], cells: &[(&str, i32, i32)]) -> Desk {
            let cells: Vec<Cell> = cells.iter().map(|c| (c.0.to_string(), c.1, c.2)).collect();
            let groups = if cells.is_empty() { vec![] } else { vec![Group { host: cells[0].0.clone(), to: cells[0].0.clone(), cells, ..Default::default() }] };
            let on = ids.iter().enumerate().map(|(i, _)| Live { picker: Picker::new(i as u64 * 977 + 5), set: Settings { every: 1, ..Default::default() }, ..Default::default() }).collect();
            let around = ids.iter().map(|_| Around { may: true, free: true, untouched: true, playful: true, ..Default::default() }).collect();
            Desk { ids: ids.to_vec(), groups, on, around, now: 1000, post: vec![], eyes: vec![None; ids.len()], said: vec![] }
        }
        fn team(&self, i: usize) -> Team {
            Team { me: self.ids[i].into(), list: self.ids.iter().map(|id| Member { id: id.to_string(), name: id.to_string(), size: 280, eye: -1, theme: 2, ..Default::default() }).collect(), groups: self.groups.clone(), ..Default::default() }
        }
        fn step(&mut self) {
            self.now += 16;
            for i in 0..self.ids.len() {
                let team = self.team(i);
                // (each started its own clock at a moment of its own)
                let own = i as u64 * 7777;
                let a = Around { now: self.now + own, clock: CLOCK + self.now as i64, ..self.around[i].clone() };
                let mut mail = vec![];
                self.post.retain_mut(|p| if p.0 <= self.now && p.1 == i { mail.push(std::mem::replace(&mut p.2, Told::Hush)); false } else { true });
                self.on[i].regroup(&team);
                self.on[i].hears(mail, &team, &a);
                self.eyes[i] = self.on[i].ticks(&team, &a);
                for m in std::mem::take(&mut self.on[i].say) {
                    self.bridge(i, &m);
                    self.said.push((i, m));
                }
            }
        }
        /// As `together` in the bridge's companions.rs has it.
        fn bridge(&mut self, from: usize, m: &Value) {
            let to = |n: usize| -> Option<Told> {
                let s = |k: &str| m[k].as_str().unwrap_or("").to_string();
                let on = m["on"] == json!(true);
                Some(match m["do"].as_str()? {
                    "play" => Told::Play { kind: (super::super::PARTS[m["part"].as_u64()? as usize].0, m["n"].as_u64()? as u8), seed: m["seed"].as_u64()? as u32, at: CLOCK + self.now as i64 + 180, with: m["with"].as_str().map(String::from) },
                    "hush" => Told::Hush,
                    "answering" => Told::Answering(s("id")),
                    "carry" if n != from => Told::Carry { id: self.ids[from].into(), on, near: s("near") },
                    "haul" => Told::Haul { id: self.ids[from].into(), on },
                    _ => return None,
                })
            };
            for n in 0..self.ids.len() {
                if let Some(t) = to(n) {
                    self.post.push((self.now + 5 + 9 * n as u64, n, t));
                }
            }
        }
        fn run(&mut self, secs: f32) {
            (0..(secs * 62.5) as u32).for_each(|_| self.step());
        }
        fn did(&self, what: &str) -> usize {
            self.said.iter().filter(|s| s.1["do"] == what).count()
        }
    }
    const THREE: [(&str, i32, i32); 3] = [("a", 0, 0), ("b", 1, 0), ("c", 2, 0)];

    #[test]
    fn grp_live_games() {
        let mut d = Desk::new(&["a", "b", "c"], &THREE);
        // only the one with the box starts them, about every minute, and everyone's in it at the same time
        let (mut games, mut all, mut was) = (0, 0, false);
        for _ in 0..60 * 63 * 12 {
            d.step();
            let n = d.on.iter().filter(|l| l.playing()).count();
            if n == 3 {
                let t: Vec<f32> = d.on.iter().map(|l| l.t).collect();
                assert!(t.iter().all(|x| (x - t[0]).abs() < 0.03), "{t:?}");
                all += 1;
            }
            games += u32::from(n > 0 && !was);
            was = n > 0;
        }
        assert!((8..=18).contains(&games) && all > 1000, "{games} {all}");
        assert!(d.said.iter().all(|s| s.0 == 0 && (s.1["do"] == "play" || s.1["do"] == "up_play" || s.1["id"] == "")), "{:?}", d.said);
        // switched off, there are none
        d.on.iter_mut().for_each(|l| (l.set.on, l.set.big_on) = (false, false));
        d.run(8.0);
        d.said.clear();
        d.run(200.0);
        assert!(d.said.is_empty() && d.eyes.iter().all(Option::is_none));
    }
    /// The big ones have a timer of their own: the one with the box chooses for its group, and one on its own for itself.
    #[test]
    fn grp_live_big_ones() {
        let mut d = Desk::new(&["a", "b", "c", "e"], &THREE);
        d.on.iter_mut().for_each(|l| (l.set.big_every, l.set.parts) = (5, 1 << Part::Big as u8));
        d.run(60.0 * 60.0);
        let who = |d: &Desk, i: usize| d.said.iter().filter(|s| s.0 == i && s.1["do"] == "up_play").map(|s| s.1["n"].as_u64().unwrap() as u8).collect::<Vec<_>>();
        let (ours, own) = (who(&d, 0), who(&d, 3));
        assert!((9..=17).contains(&ours.len()) && ours.iter().all(|n| gather::suits(*n, 3)) && ours.iter().any(|n| *n >= 3), "{ours:?}");
        assert!((9..=17).contains(&own.len()) && own.iter().any(|n| !gather::suits(*n, 1)), "{own:?}");
        assert!(who(&d, 1).is_empty() && who(&d, 2).is_empty());
        // with just whoever is there, one on its own has only those it can do alone
        d.on.iter_mut().for_each(|l| l.set.take = crate::grp::HERE);
        d.said.clear();
        d.run(3.0 * 3600.0);
        let own = who(&d, 3);
        assert!(own.len() > 20 && own.iter().all(|n| gather::suits(*n, 1)), "{own:?}");
        // not while its chat box is open or with its games off, and never when that list is off
        d.said.clear();
        (d.around[3].free, d.groups[0].open) = (false, true);
        d.on.iter_mut().for_each(|l| l.set.big_box = false);
        d.run(20.0 * 60.0);
        (d.around[3].free, d.around[3].playful) = (true, false);
        d.run(20.0 * 60.0);
        d.around[3].playful = true;
        d.groups[0].open = false;
        d.on.iter_mut().for_each(|l| l.set.parts = 0);
        d.run(20.0 * 60.0);
        assert_eq!(d.did("up_play"), 0);
        // but in the box they share they do, if they may play there
        d.on.iter_mut().for_each(|l| (l.set.big_box, l.set.parts) = (true, 1 << Part::Big as u8));
        (d.around[0].free, d.around[0].boxed, d.groups[0].open, d.around[3].playful) = (false, true, true, false);
        d.run(30.0 * 60.0);
        assert!((4..=9).contains(&who(&d, 0).len()) && d.did("up_play") == who(&d, 0).len());
        // and in a box of one's own, those that fill it
        (d.around[3].free, d.around[3].boxed, d.around[3].playful) = (false, true, true);
        d.said.clear();
        d.run(60.0 * 60.0);
        assert!(who(&d, 3).len() > 5 && who(&d, 3).iter().all(|n| gather::fills_box(*n)), "{:?}", who(&d, 3));
    }
    /// The one with the box goes while somebody is answering: nobody goes on waiting for that.
    #[test]
    fn grp_live_answer_over() {
        let mut d = Desk::new(&["a", "b", "c"], &THREE);
        d.around[0].answering = Some("c".into());
        d.run(0.5);
        assert!(d.on.iter().all(|l| l.answering == "c"));
        let g = &mut d.groups[0];
        g.cells.remove(0);
        (g.host, g.to) = ("b".into(), "b".into());
        d.run(0.5);
        assert!(d.on[1..].iter().all(|l| l.answering.is_empty()));
        // and one that still has the box says it again
        d.around[1].answering = Some("c".into());
        d.run(0.5);
        d.groups[0].cells.push(("a".into(), 2, 0));
        d.run(0.5);
        assert!(d.on.iter().all(|l| l.answering == "c"));
        // another one gets the box meanwhile: that one says how it is, even after a late word from the one before
        d.groups[0].host = "a".into();
        d.around.iter_mut().for_each(|a| a.answering = None);
        for n in 0..3 {
            d.post.push((d.now, n, Told::Answering("c".into())));
        }
        d.run(0.5);
        assert!(d.on.iter().all(|l| l.answering.is_empty()));
    }
    #[test]
    fn grp_live_stops() {
        for (skip, how) in [(true, 0), (true, 1), (false, 1), (false, 0), (true, 2), (true, 3)] {
            let mut d = Desk::new(&["a", "b", "c"], &THREE);
            d.on.iter_mut().for_each(|l| l.set.skip = skip);
            let team = d.team(0);
            d.on[0].start((Part::Idle, 3), &team, None);
            if how == 3 {
                d.around[1].free = false; // one of them is in use as it's told
            }
            d.run(if how == 3 { 0.1 } else { 1.5 });
            assert_eq!(d.on.iter().all(Live::playing), how != 3);
            match how {
                0 => d.around[2].free = false,
                1 => d.around[1].untouched = false,
                2 => {
                    // one is taken out
                    d.groups[0].cells.pop();
                }
                _ => {}
            }
            d.run(0.1);
            let goes_on = how == 1 && !skip;
            assert!(d.on.iter().all(|l| l.playing() == goes_on), "{skip} {how}");
            assert!(d.did("hush") <= 1);
            d.around.iter_mut().for_each(|a| (a.free, a.untouched) = (true, true));
            d.run(9.0);
            assert!(d.eyes.iter().all(Option::is_none), "{skip} {how}: they're not at rest");
        }
    }
    #[test]
    fn grp_live_carried() {
        let mut d = Desk::new(&["a", "b", "c"], &THREE[..2]);
        d.run(3.0);
        // the third is brought close
        d.around[2].held = true;
        d.around[2].other = Some(("b".into(), (-1.4, 0.0), false));
        for i in 0..2 {
            d.around[i].other = Some(("c".into(), (2.4 - i as f32, 0.0), false));
        }
        d.run(1.0);
        assert!(d.eyes.iter().all(Option::is_some) && d.on[0].carried() == Some(("c", "")), "they see it");
        d.around[2].other = Some(("b".into(), (-1.05, 0.0), true));
        d.run(0.2);
        assert_eq!(d.on[1].carried(), Some(("c", "b")));
        d.around[2] = Around { held: false, other: None, ..d.around[0].clone() };
        d.around.iter_mut().for_each(|a| a.other = None);
        d.groups[0].cells.push(("c".into(), 2, 0));
        d.run(1.5);
        assert!(d.on[1].carried().is_none() && d.on[0].pill.as_ref().is_some_and(|p| p.0 == "Hello, c"), "{:?}", d.on[0].pill);
        d.run(8.0);
        assert!(d.eyes.iter().all(Option::is_none));
        assert_eq!((d.did("carry"), d.did("hush")), (3, 0));
        // all of them are moved, then one answers
        d.around[1].hauling = true;
        d.run(0.6);
        assert!(d.eyes.iter().all(Option::is_some));
        d.around[1].hauling = false;
        d.run(4.0);
        d.around[0].answering = Some("c".into());
        d.run(1.0);
        assert!(d.eyes[0].is_some() && d.eyes[1].is_some() && d.eyes[2].is_none());
        d.around[0].answering = None;
        d.run(4.0);
        assert!(d.eyes.iter().all(Option::is_none) && (d.did("haul"), d.did("answering")) == (2, 4));
    }
    /// Play in the app shows any of them, whether it's liked or not, and it all comes to rest again.
    #[test]
    fn grp_live_shown() {
        for cells in [&THREE[..], &THREE[..2], &[("a", 0, 0), ("b", 0, 1)]] {
            for n in 0..=10u8 {
                let ids: Vec<&'static str> = ["a", "b", "c"][..cells.len()].to_vec();
                let mut d = Desk::new(&ids, cells);
                d.on.iter_mut().for_each(|l| (l.set.every, l.set.dislike) = (30, [!0; super::super::LISTS]));
                d.run(2.0);
                let team = d.team(0);
                d.on[0].start((Part::Moves, n), &team, None);
                let mut busy = 0;
                for _ in 0..62 * 12 {
                    d.step();
                    busy += u32::from(d.eyes.iter().any(Option::is_some));
                }
                assert!(busy > 60, "{n}: nothing to see ({busy})");
                assert!(d.eyes.iter().all(Option::is_none), "{n}: not at rest");
            }
        }
    }
    #[test]
    fn grp_live_told() {
        let say = |t: &str| heard(&crate::json::parse(t).unwrap());
        assert!(say(r#"{"t":"group_near","side":1}"#).is_none() && say(r#"{"t":"reply","text":"x"}"#).is_none());
        for t in [r#"{"t":"group_play","part":0,"n":99}"#, r#"{"t":"group_play","part":7,"n":0}"#, r#"{"t":"group_show"}"#] {
            assert_eq!(say(t), Some(None), "what isn't there is left out: {t}");
        }
        let l = [r#"{"t":"group_set","speed":150,"on":true,"every":3,"like_idle":2}"#, r#"{"t":"group_play","part":0,"n":3,"seed":7,"at":1798000000180}"#].map(|t| say(t).flatten().unwrap());
        assert!(matches!(&l[0], Told::Set(s) if (s.speed, s.every, s.like[0]) == (150, 3, 2)));
        assert_eq!(l[1], Told::Play { kind: (Part::Idle, 3), seed: 7, at: 1_798_000_000_180, with: None });
    }
}
