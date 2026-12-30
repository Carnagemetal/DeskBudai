//! What Companions do with their eyes when one's joined to them, taken out or dragged about. The windows go exactly where
//! the mouse takes them. Each Companion has a `Moves` of its own; they all see the same things happen, so they fit together.
//!
//! Three things are laid over each other: a scene with its own clock (a welcome, a goodbye), eyes that follow whoever is
//! carried about or is answering, and the lean against the way its own window is going. A scene can begin at any moment:
//! what was left of the one before, and the speed it had, dies away under it.

use super::{Pose, STILL, cl, ease, keys, mix};
use crate::face::Mood;
use crate::group::{Cell, floor};
use crate::team::Team;
use std::collections::VecDeque;

pub const BUILT: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const HELLO: u8 = 0;
const BYE: u8 = 1;
const PASS: u8 = 2;
const UPSY: u8 = 4;
const BUDGE: u8 = 5;
const PIGGY: u8 = 6;
const ROUND: u8 = 7;
const ABOARD: u8 = 8;
const TEASE: u8 = 9;
const DROP: u8 = 10;

/// The one at the other end of a drag, only while the mouse has it. Whoever is dragged: the nearest one it could join.
/// Everyone else: the single one that's being carried about.
#[derive(Clone, Copy)]
pub struct Other<'a> {
    pub who: &'a str,
    /// its middle from mine, in window widths
    pub way: (f32, f32),
    /// it's over a place where it would join me or my group (or I would join it)
    pub near: bool,
}
pub struct Seen<'a> {
    pub now: u64,
    /// 1 is 100%
    pub speed: f32,
    /// this one of the list may play
    pub allowed: &'a dyn Fn(u8) -> bool,
    pub team: &'a Team,
    /// I'm on my own, and the mouse is dragging me
    pub held: bool,
    /// my whole group is being dragged, by this one of us
    pub group_held: Option<&'a str>,
    /// my window's top left corner, where a window is 480 wide
    pub at: (f32, f32),
    pub other: Option<Other<'a>>,
    /// who is answering a question now
    pub answering: Option<&'a str>,
}
pub struct Out {
    /// for `Smooth`: always the same, as one thing already runs into the next here
    pub what: u32,
    pub pose: Pose,
    /// the little pill over the window: what it says, how solid it is, and how far it has risen
    pub say: Option<(String, f32, f32)>,
}

/// The scenes, and which part in it is mine. Their times are the films', in seconds.
#[derive(Clone, Copy, PartialEq, Debug)]
enum What {
    HelloNew,
    HelloRest,
    ByeGoer,
    ByeRest,
    PiggyTop,
    PiggyUnder,
    PiggyRest,
    BudgeHeld,
    BudgeRest,
    TeaseHeld,
    TeaseRest,
    RoundNew,
    RoundRest,
    PickedUp,
    PutDown,
    Dropped,
    Ride,
    Nod,
}
use What::*;
const ON: f32 = f32::INFINITY;
impl What {
    /// Its number in the list, and where in the film it starts and ends (`ON`: whenever what it's about does).
    fn film(self) -> (u8, f32, f32) {
        match self {
            HelloNew => (HELLO, 2.6, 6.0),
            HelloRest => (HELLO, 2.6, 6.05),
            ByeGoer => (BYE, 1.0, 5.5),
            ByeRest => (BYE, 1.0, 5.9),
            PiggyTop | PiggyUnder | PiggyRest => (PIGGY, 2.6, 6.45),
            BudgeHeld => (BUDGE, 2.1, ON),
            BudgeRest => (BUDGE, 2.3, ON),
            TeaseHeld => (TEASE, 1.95, 3.1),
            TeaseRest => (TEASE, 1.65, 3.3),
            RoundNew | RoundRest => (ROUND, 4.1, 6.3),
            PickedUp => (UPSY, 1.0, ON),
            PutDown => (UPSY, 4.9, 6.45),
            Dropped => (DROP, 1.9, 6.4),
            Ride => (ABOARD, 0.3, ON),
            Nod => (PASS, 0.0, 1.9),
        }
    }
    /// It's about being dragged myself.
    fn mine(self) -> bool {
        matches!(self, PickedUp | BudgeHeld | TeaseHeld)
    }
}
struct Play {
    what: What,
    t: f32,
    /// who it's about: that's where it looks
    who: String,
    /// the others do it a moment after each other
    late: f32,
    /// how far it was looking there already
    seen: f32,
    /// which side the rest of the group is on: -1, 0 or 1
    side: f32,
    say: Option<String>,
}

/// A value that follows another with no jolt, whatever the steps in time are.
#[derive(Clone, Copy, Default)]
struct Soft {
    v: f32,
    d: f32,
}
impl Soft {
    fn to(&mut self, goal: f32, w: f32, dt: f32) {
        let x = self.v - goal;
        let (c, e) = (self.d + w * x, (-w * dt).exp());
        self.v = goal + (x + c * dt) * e;
        self.d = (self.d - w * c * dt) * e;
    }
}

/// How the eyes are, as the films have it: looking across and down, size, width, each one open, smiling, sad.
type Eyes = [f32; 8];
const REST: Eyes = [0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0];

#[derive(Default)]
pub struct Moves {
    last: u64,
    // what was there the last time
    cells: Vec<Cell>,
    groups: Vec<Vec<Cell>>,
    host: String,
    here: Vec<(String, u64)>,
    held: bool,
    was_held: u64,
    carried: Option<(String, u64)>,
    riding: bool,
    // what's been going on
    play: Option<Play>,
    /// over a place to join: who, and when it last was
    hover: Option<(String, u64)>,
    teased: Option<String>,
    /// those that were in the group with this one a moment ago
    parted: Vec<(String, u64)>,
    answer: Option<(String, u64)>,
    // the eyes that follow someone: who, which way that is, how far they do
    after: String,
    way: (f32, f32),
    gaze: [Soft; 2],
    heed: Soft,
    /// one eye narrowed, and which
    doubt: Soft,
    narrow: usize,
    // its own window going along
    at: Option<(f32, f32)>,
    v: (f32, f32),
    vs: VecDeque<(u64, (f32, f32))>,
    lean: [Soft; 2],
    // shaken about
    sign: [f32; 2],
    turned: u64,
    shaken: f32,
    dizzy_till: u64,
    grip: Soft,
    dizzy: Soft,
    // what's left of the scene before
    cut: bool,
    left: [Soft; 8],
    eyes: Option<(Eyes, Eyes)>,
    say: Option<(String, f32, f32)>,
    /// this one is being shown from the app
    shown: Option<u8>,
}

const QUICKER: f32 = 1.15;
/// Nobody is welcomed who has only just started up (or this one has).
const SETTLE: u64 = 1500;
/// Let go over a place to join, it takes a moment to hear that it has.
const LANDS: u64 = 700;
/// Off that place for as long as this, it's been taken away again.
const AWAY: u64 = 120;
/// How long a parting is remembered.
const PARTED: u64 = 20_000;
/// As the bot has it: two seconds of shaking, and it's dizzy until two seconds after.
const SHAKE_MS: f32 = 2000.0;
const DIZZY_MS: u64 = 2000;

fn bump(t: f32, a: f32, d: f32) -> f32 {
    (std::f32::consts::PI * ease((t - a) / d)).sin()
}
fn blink(t: f32, at: &[f32]) -> f32 {
    1.0 - at.iter().map(|a| bump(t, *a, 0.26)).fold(0.0, f32::max)
}
fn toward(way: (f32, f32)) -> (f32, f32) {
    (1.1 * (1.2 * way.0).tanh(), (1.2 * way.1).tanh())
}
fn soft_limit(v: f32, most: f32) -> f32 {
    most * (v / most).tanh()
}
fn late(way: (f32, f32)) -> f32 {
    0.15 * (way.0.abs().max(way.1.abs()) - 1.0).clamp(0.0, 3.0)
}
fn place(cells: &[Cell], id: &str) -> Option<(i32, i32)> {
    cells.iter().find(|c| c.0 == id).map(|c| (c.1, c.2))
}
fn between(cells: &[Cell], me: &str, id: &str) -> Option<(f32, f32)> {
    let (a, b) = (place(cells, me)?, place(cells, id)?);
    Some(((b.0 - a.0) as f32, (b.1 - a.1) as f32))
}
/// These, all of them and no others, were one group.
fn whole(groups: &[Vec<Cell>], ids: &[&Cell]) -> bool {
    groups.iter().any(|g| g.len() == ids.len() && ids.iter().all(|i| place(g, &i.0).is_some()))
}

impl Moves {
    /// None: nothing's going on, and the eyes are at rest.
    pub fn tick(&mut self, s: &Seen) -> Option<Out> {
        // (after a long gap it goes on from where it was)
        let dt = if self.last == 0 { 0.0 } else { s.now.saturating_sub(self.last).min(100) as f32 / 1000.0 };
        let real = s.now.saturating_sub(self.last) as f32 / 1000.0;
        self.last = s.now;
        if let Some(p) = &mut self.play {
            p.t += dt * s.speed * if p.what == Ride { 1.0 } else { QUICKER };
        }
        self.who_is_here(s);
        self.dragging(s);
        self.hovering(s);
        // its end; or it's been switched off meanwhile
        if self.play.as_ref().is_some_and(|p| p.t > p.what.film().2 + p.late || !(s.allowed)(p.what.film().0)) {
            self.start(s, None);
        }
        if s.held && self.play.is_none() && (s.allowed)(UPSY) {
            // (carried on, after something else)
            self.start(s, Some((PickedUp, "")));
            self.play.iter_mut().for_each(|p| p.t = 5.0);
        }
        self.follow(s, dt);
        self.swing(s, dt, real);
        self.shaking(s, dt);
        self.show(s, dt)
    }

    /// One of them is being shown from the app, though nobody has gone anywhere: which, whose, and how long for so far.
    pub fn show_one(&mut self, s: &Seen, one: Option<(u8, &str, f32)>) {
        let me = s.team.me.as_str();
        let Some((n, who, t)) = one else {
            // (it was cut short, or it's over)
            if self.shown.take().is_some() && self.play.as_ref().is_some_and(|p| p.what.film().2 == ON) {
                self.start(s, None);
            }
            return;
        };
        let mine = who == me;
        let near = nearest(&self.cells, me);
        if self.shown != Some(n) {
            self.shown = Some(n);
            let what = match (n, mine) {
                (HELLO, true) => Some(HelloNew),
                (HELLO, false) => Some(HelloRest),
                (BYE, true) => Some(ByeGoer),
                (BYE, false) => Some(ByeRest),
                (UPSY, true) => Some(PickedUp),
                (BUDGE, true) => Some(BudgeHeld),
                (BUDGE, false) => Some(BudgeRest),
                (PIGGY, true) => Some(PiggyTop),
                (PIGGY, false) => Some(if between(&self.cells, me, who) == Some((0.0, -1.0)) { PiggyUnder } else { PiggyRest }),
                (ROUND, true) => Some(RoundNew),
                (ROUND, false) => Some(RoundRest),
                (TEASE, true) => Some(TeaseHeld),
                (TEASE, false) => Some(TeaseRest),
                (DROP, true) => Some(Dropped),
                (ABOARD, _) => Some(Ride),
                _ => None,
            };
            if let Some(w) = what {
                self.start(s, Some((w, if mine { &near } else { who })));
                if let Some(p) = &mut self.play {
                    p.say = match w {
                        HelloRest if self.host == me => s.team.get(who).map(|m| format!("Hello, {}", m.name)),
                        ByeGoer => Some("Bye for now".into()),
                        _ => None,
                    };
                }
            }
        }
        // those that last as long as the mouse does
        let end = |w: What| match w {
            PickedUp => 2.2,
            BudgeHeld | BudgeRest => 2.8,
            Ride => 0.9,
            _ => ON,
        };
        if let Some(w) = self.play.as_ref().map(|p| p.what).filter(|w| t > end(*w)) {
            self.start(s, (w == PickedUp).then_some((PutDown, "")));
            if w == Ride {
                self.dizzy_till = s.now + DIZZY_MS;
            }
        }
    }

    /// Someone came or went: who, and what's my part in it?
    fn who_is_here(&mut self, s: &Seen) {
        let (t, me) = (s.team, s.team.me.as_str());
        if !t.several() || t.get(me).is_none() {
            // alone, or cut off from the bridge
            if !self.cells.is_empty() {
                self.start(s, None);
            }
            (self.cells, self.here, self.parted, self.hover, self.teased) = Default::default();
            return;
        }
        self.here.retain(|h| t.get(&h.0).is_some());
        for m in &t.list {
            if !self.here.iter().any(|h| h.0 == m.id) {
                self.here.push((m.id.clone(), s.now));
            }
        }
        if s.held {
            self.was_held = s.now;
        }
        if let Some(o) = s.other.filter(|_| !s.held) {
            self.carried = Some((o.who.into(), s.now));
        }
        self.parted.retain(|p| s.now.saturating_sub(p.1) < PARTED);
        if let Some(p) = s.other.and_then(|o| self.parted.iter_mut().find(|p| p.0 == o.who)) {
            p.1 = s.now;
        }
        if self.groups.len() == t.groups.len() && self.groups.iter().zip(&t.groups).all(|(a, b)| *a == b.cells) && !self.cells.is_empty() {
            return;
        }
        let cells = t.group().map_or_else(|| vec![(me.to_string(), 0, 0)], |g| g.cells.clone());
        let groups = std::mem::replace(&mut self.groups, t.groups.iter().map(|g| g.cells.clone()).collect());
        let was = std::mem::replace(&mut self.cells, cells.clone());
        let host = std::mem::replace(&mut self.host, t.group().map_or(String::new(), |g| g.host.clone()));
        if place(&was, me).is_none() {
            return;
        }
        let missing = |a: &'_ [Cell], b: &[Cell]| a.iter().filter(|c| place(b, &c.0).is_none()).cloned().collect::<Vec<_>>();
        let (came, went) = (missing(&cells, &was), missing(&was, &cells));
        let settled = |id: &str| self.here.iter().any(|h| h.0 == id && s.now.saturating_sub(h.1) >= SETTLE);
        if !settled(me) || came.iter().chain(&went).any(|c| !settled(&c.0)) {
            return;
        }
        let lately = |t: u64| t != 0 && s.now.saturating_sub(t) < 4000;
        let came_refs: Vec<&Cell> = came.iter().collect();
        let went_refs: Vec<&Cell> = went.iter().collect();
        match (&came[..], &went[..]) {
            ([one], []) => {
                // of two that were each on their own, the one that was dragged; else the one that hasn't got the box
                let mine = was.len() == 1 && self.carried.as_ref().is_none_or(|c| c.0 != one.0 || !lately(c.1)) && !groups.iter().any(|g| place(g, &one.0).is_some()) && (lately(self.was_held) || self.host != me);
                self.joined(s, if mine { me } else { &one.0 });
            }
            ([_, ..], []) if was.len() == 1 && whole(&groups, &came_refs) => self.joined(s, me),
            // (of two, the one that has the box stays)
            ([], [one]) => self.parting(s, if cells.len() == 1 && host != me && !self.groups.iter().any(|g| place(g, &one.0).is_some()) { me } else { &one.0 }, &was),
            ([], [_, ..]) if cells.len() == 1 && whole(&self.groups, &went_refs) => self.parting(s, me, &was),
            _ => {}
        }
    }
    fn joined(&mut self, s: &Seen, who: &str) {
        let (me, cells) = (s.team.me.as_str(), self.cells.clone());
        let landed = self.play.as_ref().is_some_and(|p| p.what.mine());
        let again = if who == me { self.parted.iter().any(|p| place(&cells, &p.0).is_some()) } else { self.parted.iter().any(|p| p.0 == who) };
        self.parted.retain(|p| p.0 != who && place(&cells, &p.0).is_none());
        (self.hover, self.teased, self.carried) = (None, None, None);
        let Some(at) = place(&cells, who) else { return };
        // two high: whoever moved, the upper one has landed on the lower one
        let pile: Vec<&Cell> = cells.iter().filter(|c| c.1 == at.0).collect();
        let near = nearest(&cells, me);
        let (what, about) = if let [a, b] = pile[..] {
            let (top, under) = if a.2 < b.2 { (a, b) } else { (b, a) };
            if top.0 == me { (PiggyTop, &under.0) } else if under.0 == me { (PiggyUnder, &top.0) } else { (PiggyRest, &top.0) }
        } else if who == me {
            (if again { RoundNew } else { HelloNew }, &near)
        } else {
            (if again { RoundRest } else { HelloRest }, &pile[0].0)
        };
        let about = about.clone();
        self.start(s, Some((what, &about)));
        if self.play.is_none() && landed {
            self.start(s, Some((PutDown, "")));
        }
        // one of those who were there says hello
        let host = if self.host == who { cells.iter().find(|c| c.0 != who).map_or("", |c| c.0.as_str()) } else { &self.host };
        if let Some(p) = self.play.as_mut().filter(|p| p.what == HelloRest && host == me) {
            p.say = s.team.get(who).map(|m| format!("Hello, {}", m.name));
        }
    }
    fn parting(&mut self, s: &Seen, who: &str, was: &[Cell]) {
        let me = s.team.me.as_str();
        let (what, about) = if who == me {
            self.parted = was.iter().filter(|c| c.0 != me).map(|c| (c.0.clone(), s.now)).collect();
            (ByeGoer, nearest(was, me))
        } else {
            self.parted.push((who.into(), s.now));
            let stood_on_it = between(was, me, who) == Some((0.0, 1.0)) && self.cells.len() > 1;
            (if stood_on_it { Dropped } else { ByeRest }, who.to_string())
        };
        // (it isn't in the group now: where it was)
        self.way = between(was, me, &about).unwrap_or(self.way);
        self.start(s, Some((what, &about)));
        if let Some(p) = self.play.as_mut().filter(|p| p.what == ByeGoer) {
            p.say = Some("Bye for now".into());
        }
    }

    /// Picked up or put down; all of us, or just me.
    fn dragging(&mut self, s: &Seen) {
        if s.held && !self.held {
            (self.hover, self.teased) = (None, None);
            self.start(s, Some((PickedUp, "")));
        }
        self.held = s.held;
        // (over a place to join, it waits to hear if it has)
        if !s.held && self.hover.is_none() && self.shown.is_none() && self.play.as_ref().is_some_and(|p| p.what.mine()) {
            self.start(s, Some((PutDown, "")));
        }
        let riding = s.group_held.is_some();
        if riding != self.riding && (riding || self.play.as_ref().is_some_and(|p| p.what == Ride)) {
            self.start(s, riding.then_some((Ride, "")));
        }
        self.riding = riding;
    }

    /// Over a place where it would join, and taken away from there.
    fn hovering(&mut self, s: &Seen) {
        let known = |who: &str| self.parted.iter().any(|p| p.0 == who);
        if let Some(o) = s.other.filter(|o| o.near) {
            if self.hover.as_ref().is_none_or(|h| h.0 != o.who) {
                let beside = !known(o.who) && !self.over(s, &o);
                if beside && (s.held || self.teased.as_deref() != Some(o.who)) {
                    self.start(s, Some((if s.held { BudgeHeld } else { BudgeRest }, o.who)));
                }
            }
            self.hover = Some((o.who.into(), s.now));
            return;
        }
        let Some((who, since)) = self.hover.clone() else {
            if s.other.is_none() {
                self.teased = None;
            }
            return;
        };
        let gone = s.now.saturating_sub(since);
        if s.held || s.other.is_some_and(|o| o.who == who) {
            if gone >= AWAY {
                self.hover = None;
                let (first, known) = (self.teased.as_ref() != Some(&who), known(&who));
                self.start(s, (!known && (s.held || first)).then_some((if s.held { TeaseHeld } else { TeaseRest }, &who)));
                if !known {
                    self.teased = Some(who);
                }
            }
        } else if gone >= LANDS {
            self.hover = None;
            if self.play.as_ref().is_some_and(|p| p.what == BudgeRest) {
                self.start(s, None);
            }
        }
    }
    /// The place it's at is on top of one of us (or under one that's alone).
    fn over(&self, s: &Seen, o: &Other) -> bool {
        if s.held {
            return o.way.1.abs() > 0.6;
        }
        let Some(me) = place(&self.cells, &s.team.me) else { return false };
        let at = (me.0 + o.way.0.round() as i32, me.1 + o.way.1.round() as i32);
        at.1 != floor(&self.cells) && self.cells.iter().any(|c| c.1 == at.0)
    }

    /// A scene begins, if it's allowed; None ends what there is.
    fn start(&mut self, s: &Seen, what: Option<(What, &str)>) {
        let what = what.filter(|w| (s.allowed)(w.0.film().0));
        if what.is_none() && self.play.is_none() {
            return;
        }
        self.cut = true;
        self.play = what.map(|(what, who)| {
            self.way = self.way_to(s, who).unwrap_or(self.way);
            let g = toward(self.way);
            let far = g.0 * g.0 + g.1 * g.1;
            let seen = self.eyes.map_or(0.0, |(e, _)| cl((e[0] * g.0 + e[1] * g.1) / far.max(0.1)));
            if !who.is_empty() {
                self.gaze = [g.0, g.1].map(|v| Soft { v, d: 0.0 });
            }
            // (the rest: whoever isn't in the pile it's about)
            let x = place(&self.cells, &s.team.me).map_or(0, |c| c.0);
            let side = self.cells.iter().map(|c| c.1 - x).sum::<i32>().signum() as f32;
            let late = if matches!(what, HelloRest | ByeRest | PiggyRest | BudgeRest | TeaseRest | RoundRest | Nod) { late(self.way) } else { 0.0 };
            Play { what, t: what.film().1, who: who.into(), late, seen, side, say: None }
        });
    }
    fn way_to(&self, s: &Seen, who: &str) -> Option<(f32, f32)> {
        s.other.filter(|o| o.who == who).map(|o| o.way).or_else(|| between(&self.cells, &s.team.me, who))
    }

    /// The eyes go with whoever is carried about, or is answering.
    fn follow(&mut self, s: &Seen, dt: f32) {
        let me = place(&self.cells, &s.team.me).unwrap_or((0, 0));
        // how far it is from the nearest of us
        let far = |o: &Other| if s.held { o.way.0.hypot(o.way.1) } else { self.cells.iter().map(|c| (o.way.0 - (c.1 - me.0) as f32).hypot(o.way.1 - (c.2 - me.1) as f32)).fold(f32::MAX, f32::min) };
        let mut to: Option<(String, f32)> = None;
        let mut doubt = false;
        if let Some(o) = s.other.filter(|_| s.group_held.is_none()) {
            let far = far(&o);
            let teased = self.teased.as_deref() == Some(o.who) && !s.held && (s.allowed)(TEASE);
            let known = self.parted.iter().any(|p| p.0 == o.who);
            let which = if known { ROUND } else if self.over(s, &o) { PIGGY } else { BUDGE };
            // (once they're looking they go on a bit longer)
            let reach = if self.after == o.who && self.heed.v > 0.3 { 3.2 } else { 2.6 };
            if far < reach && ((s.allowed)(which) || teased) {
                to = Some((o.who.into(), if s.held { 0.85 } else { 1.0 }));
                // picked up again just after it left: that's enough of the goodbyes
                if known && self.play.as_ref().is_some_and(|p| p.what == ByeRest) {
                    self.start(s, None);
                }
            }
            doubt = teased && far < 1.6 && self.play.as_ref().is_none_or(|p| p.what != TeaseRest);
        }
        let speaks = s.answering.filter(|a| *a != s.team.me && place(&self.cells, a).is_some() && (s.allowed)(PASS));
        match (speaks, self.answer.take()) {
            (Some(a), was) => {
                let since = was.map_or(s.now, |w| w.1);
                let way = between(&self.cells, &s.team.me, a).unwrap_or_default();
                if to.is_none() && !s.held && s.group_held.is_none() && s.now.saturating_sub(since) as f32 * s.speed >= late(way) * 1000.0 {
                    to = Some((a.into(), 1.0));
                }
                self.answer = Some((a.into(), since));
            }
            // a nod of thanks, if it was more than a word
            (None, Some((who, since))) if s.answering.is_none() && self.play.is_none() && to.is_none() && self.after == who && self.heed.v > 0.5 && s.now.saturating_sub(since) > 600 => {
                self.start(s, Some((Nod, &who)));
            }
            _ => {}
        }
        let w = s.speed * 10.0;
        if let Some((who, _)) = &to {
            if self.after != *who && self.play.is_none() && self.heed.v < 0.01 {
                let g = toward(self.way_to(s, who).unwrap_or(self.way));
                self.gaze = [g.0, g.1].map(|v| Soft { v, d: 0.0 });
            }
            self.after.clone_from(who);
        }
        self.heed.to(to.map_or(0.0, |t| t.1), w * 0.8, dt);
        let who = self.play.as_ref().map(|p| p.who.clone()).filter(|w| !w.is_empty()).unwrap_or_else(|| self.after.clone());
        self.way = self.way_to(s, &who).unwrap_or(self.way);
        let g = toward(self.way);
        self.gaze[0].to(g.0, w, dt);
        self.gaze[1].to(g.1, w, dt);
        if self.doubt.v < 0.01 {
            self.narrow = usize::from(g.0 < 0.0);
        }
        self.doubt.to(f32::from(doubt), w, dt);
    }

    /// The eyes hang back when the window goes: a soft spring against the way it's going.
    fn swing(&mut self, s: &Seen, dt: f32, real: f32) {
        let going = s.held && (s.allowed)(UPSY) || s.group_held.is_some() && (s.allowed)(ABOARD);
        let was = std::mem::replace(&mut self.at, going.then_some(s.at)).filter(|_| going && real > 0.0);
        let v = was.map_or((0.0, 0.0), |a| ((s.at.0 - a.0) / real, (s.at.1 - a.1) / real));
        // (windows go a whole number of pixels, at uneven times)
        let k = 1.0 - (-dt / 0.03).exp();
        self.v = (mix(self.v.0, v.0, k), mix(self.v.1, v.1, k));
        self.vs.push_back((s.now, self.v));
        while self.vs.front().is_some_and(|q| s.now.saturating_sub(q.0) > 700) {
            self.vs.pop_front();
        }
        // each a moment after the one the mouse has
        let off = s.group_held.and_then(|h| between(&self.cells, &s.team.me, h)).map_or(0.0, |d| 50.0 * (d.0.abs() + d.1.abs()) / s.speed) as u64;
        let v = self.vs.iter().rev().find(|q| q.0 + off <= s.now).map_or((0.0, 0.0), |q| q.1);
        let steps = (dt * 240.0).ceil();
        for (l, v) in self.lean.iter_mut().zip([v.0, v.1]) {
            let (go, w, h) = (-0.8 * (v / 1170.0).tanh(), 13.0 * s.speed, dt / steps.max(1.0));
            for _ in 0..steps as u32 {
                l.d += (w * w * (go - l.v) - 1.04 * w * l.d) * h;
                l.v += l.d * h;
            }
        }
    }
    /// To and fro, to and fro: that makes them dizzy.
    fn shaking(&mut self, s: &Seen, dt: f32) {
        let on = s.group_held.is_some() && (s.allowed)(ABOARD);
        for (n, v) in [self.v.0, self.v.1].into_iter().enumerate() {
            if on && v.abs() > 240.0 && v.signum() != self.sign[n] {
                self.turned = if self.sign[n] == 0.0 { 0 } else { s.now };
                self.sign[n] = v.signum();
            }
        }
        if !on {
            (self.sign, self.turned) = ([0.0; 2], 0);
        }
        let shaking = self.turned != 0 && s.now.saturating_sub(self.turned) < 400;
        self.shaken = if shaking { self.shaken + dt * 1000.0 } else { 0.0 };
        if self.shaken >= SHAKE_MS {
            self.dizzy_till = s.now + DIZZY_MS;
        }
        if !(s.allowed)(ABOARD) {
            self.dizzy_till = 0;
        }
        self.grip.to(f32::from(shaking), 9.0 * s.speed, dt);
        self.dizzy.to(f32::from(s.now < self.dizzy_till), 12.0, dt);
    }

    fn show(&mut self, s: &Seen, dt: f32) -> Option<Out> {
        let g = (self.gaze[0].v, self.gaze[1].v);
        let goal = self.play.as_ref().map_or_else(|| {
            let mut e = REST;
            (e[0], e[1], e[2]) = (g.0 * self.heed.v, g.1 * self.heed.v, 1.0 + 0.07 * self.heed.v);
            e
        }, |p| p.eyes(g, self.heed.v));
        let (was, speed) = self.eyes.unwrap_or((REST, [0.0; 8]));
        let now: Eyes = std::array::from_fn(|i| {
            let l = &mut self.left[i];
            if self.cut {
                *l = Soft { v: was[i] - goal[i], d: speed[i] };
            }
            l.to(0.0, 12.0 * s.speed, dt);
            goal[i] + l.v
        });
        self.cut = false;
        let speed = if dt > 0.0 { std::array::from_fn(|i| (now[i] - was[i]) / dt) } else { speed };
        self.eyes = Some((now, speed));
        // what it says goes away softly too, if it's cut short
        let said = self.play.as_ref().and_then(|p| Some((p.say.clone()?, p.pill()?)));
        let step = 6.0 * s.speed * dt;
        self.say = match (self.say.take(), said) {
            (Some((t, a, up)), said) if said.as_ref().is_none_or(|n| n.0 != t) => Some((t, a - step, up)).filter(|n| n.1 > 0.0),
            (was, said) => said.map(|(t, (a, up))| (t, a.min(was.map_or(0.0, |w| w.1) + step), up)),
        };

        let settled = now.iter().zip(REST).all(|(a, b)| (a - b).abs() < 0.003) && [self.lean[0], self.lean[1], self.doubt, self.heed, self.grip, self.dizzy].iter().all(|v| v.v.abs() < 0.003);
        if settled && self.play.is_none() && self.say.is_none() && s.now >= self.dizzy_till {
            self.eyes = None;
            self.left = Default::default();
            return None;
        }
        let (l, d) = (self.lean.map(|l| l.v), self.doubt.v);
        let mut open = [now[4], now[5]].map(|o| cl(o * (1.0 - 0.2 * self.grip.v) * (1.0 - 0.12 * d)));
        open[self.narrow] = cl(open[self.narrow] * (1.0 - 0.55 * d));
        let pose = Pose {
            look: (soft_limit(now[0] + l[0], 1.0), soft_limit(now[1] + 0.9 * l[1], 1.25)),
            size: now[2],
            wide: now[3],
            open,
            happy: cl(now[6]),
            tilt: -14.0 * l[0],
            ..STILL
        };
        // (dizzy is a mood of the face's own, and so is what comes after)
        let mut pose = pose.mix(&STILL, cl(self.dizzy.v));
        pose.mood = if s.now < self.dizzy_till { Some(Mood::Dizzy) } else { (now[7] > 0.5).then_some(Mood::Sad) };
        Some(Out { what: 1, pose, say: self.say.clone() })
    }
}
fn nearest(cells: &[Cell], me: &str) -> String {
    let far = |c: &Cell| between(cells, me, &c.0).map_or(f32::MAX, |d| d.0.hypot(d.1));
    cells.iter().filter(|c| c.0 != me).min_by(|a, b| far(a).total_cmp(&far(b))).map_or(String::new(), |c| c.0.clone())
}

impl Play {
    /// How solid the pill is, and how far it's up.
    fn pill(&self) -> Option<(f32, f32)> {
        let [a, b, c, d] = if self.what == ByeGoer { [1.9, 2.3, 3.1, 3.6] } else { [3.3, 3.7, 5.0, 5.5] };
        let k = keys(self.t, &[(a, 0.0), (b, 1.0), (c, 1.0), (d, 0.0)]);
        (k > 0.0).then(|| (k, keys(self.t, &[(a, 0.0), (b + 0.1, 1.0)])))
    }
    /// `g`: which way the one it's about is. `heed`: how far the eyes are after someone else anyway.
    fn eyes(&self, g: (f32, f32), heed: f32) -> Eyes {
        let t = self.t - self.late;
        let k = |l: &[(f32, f32)]| keys(t, l);
        // up at one time, down again at another
        let hold = |a: f32, b: f32, c: f32, d: f32| keys(t, &[(a, 0.0), (b, 1.0), (c, 1.0), (d, 0.0)]);
        // the look there: from what it was already, till a time
        let look = |full: f32, till: f32, off: f32| { let a = self.what.film().1; keys(t, &[(a, self.seen), (a + full, 1.0), (till, 1.0), (off, 0.0)]) };
        let hop = |d: f32| hold(3.1 + d, 3.4 + d, 3.8 + d, 4.15 + d) * ((t - 3.1 - d) * 11.0).sin() * 0.3;
        // (across, down, size, width, open, smile)
        let e = |w: f32, x: f32, y: f32, size: f32, wide: f32, open: f32, joy: f32| [g.0 * w + x, g.1 * w + y, size, wide, open, open, joy, 0.0];
        match self.what {
            HelloNew => e(k(&[(2.6, 0.8), (3.0, 0.2), (3.7, 0.2), (4.2, 1.0), (5.2, 1.0), (5.8, 0.0)]), 0.0, hold(2.7, 3.1, 3.7, 4.2) * 0.8, 1.0 - 0.08 * hold(3.0, 3.4, 3.8, 4.3), 1.0, blink(t, &[3.65]), hold(4.3, 4.75, 5.2, 5.7)),
            HelloRest => e(k(&[(2.6, self.seen), (3.0, 1.0), (3.9, 1.0), (4.5, 0.6), (5.3, 0.6), (5.9, 0.0)]), 0.0, 0.5 * bump(t, 3.5, 0.45) + 0.4 * bump(t, 3.95, 0.45), 1.0, 1.0, blink(t, &[5.7]), hold(2.95, 3.4, 4.5, 5.0)),
            ByeGoer => {
                let mut e = e(k(&[(1.0, self.seen), (1.35, 1.0), (1.5, 1.0), (2.0, 0.8), (3.0, 0.8), (3.5, -0.6), (3.75, -0.6), (4.25, 1.0), (4.9, 1.0), (5.4, 0.0)]), 0.0, 0.0, 1.0, 1.0, blink(t, &[2.55]), 0.85 * hold(1.0, 1.35, 1.6, 2.0));
                // a wink over its shoulder
                e[if g.0 < 0.0 { 4 } else { 5 }] *= 1.0 - 0.93 * bump(t, 4.35, 0.6);
                e
            }
            ByeRest => e(look(0.6, 4.7, 5.4), 0.0, 0.45 * hold(2.6, 3.4, 4.4, 5.0), 1.0 + 0.05 * bump(t, 4.3, 0.9), 1.0, blink(t, &[4.9, 5.25]) * (1.0 - 0.18 * hold(2.8, 3.5, 4.4, 4.9)), 0.9 * hold(4.5, 4.85, 5.3, 5.8)),
            // it looks down, at the one it's on; a glance at the rest
            PiggyTop => e(0.0, 0.5 * self.side * hold(4.6, 5.0, 5.5, 6.1), k(&[(2.6, 0.6), (3.3, 0.3), (3.6, 1.05), (5.5, 1.05), (6.1, 0.0)]), 1.0, 1.0, blink(t, &[3.25, 6.05]), hold(4.4, 4.75, 5.35, 5.8)),
            PiggyUnder => {
                let w = hold(2.65, 2.95, 3.35, 3.95); // the weight
                e(0.0, 0.0, k(&[(2.62, -0.95 * self.seen), (2.95, 0.95), (3.35, 0.95), (4.0, -1.0), (5.5, -1.0), (6.1, 0.0)]), 1.0, 1.0 + 0.14 * w, blink(t, &[5.9]) * (1.0 - 0.6 * w), hold(4.5, 4.85, 5.35, 5.8))
            }
            // up at it, down at the one below, and up again
            PiggyRest => e(look(0.4, 5.5, 6.1), 0.0, 0.85 * hold(2.85, 3.3, 3.8, 4.3), 1.0 + 0.09 * bump(t, 2.8, 0.9), 1.0, blink(t, &[3.75, 6.15]), hold(4.6, 5.0, 5.45, 5.9)),
            BudgeHeld => e(k(&[(2.1, self.seen), (2.6, 0.85)]), 0.0, hop(0.1), k(&[(2.1, 1.0), (2.5, 1.1), (3.9, 1.1), (4.5, 1.05)]), 1.0, 1.0, 0.0),
            // over the other way to make room, then back to look, with little bounces
            BudgeRest => {
                let mut e = e(k(&[(2.3, self.seen.max(0.5)), (2.75, -0.9), (3.1, -0.9), (3.5, 0.85)]), 0.0, hop(0.0), k(&[(2.3, 1.07), (2.9, 1.07), (3.3, 1.0)]), 1.0, blink(t, &[2.4]) * (1.0 - 0.3 * hold(2.45, 2.75, 3.1, 3.4)), k(&[(3.1, 0.0), (3.5, 1.0)]));
                // (only across)
                e[1] = g.1 * 0.85 + hop(0.0);
                e
            }
            TeaseHeld => {
                let h = hold(1.95, 2.2, 2.55, 3.0);
                e(0.8 * heed, 0.0, h * 0.16 * (t * 15.0).sin(), 1.0, 1.0, 1.0, h)
            }
            TeaseRest => {
                let sad = hold(1.8, 2.3, 2.8, 3.2);
                let mut e = e(k(&[(1.65, self.seen), (2.0, 0.85), (2.8, 0.85), (3.3, 0.85 * heed)]), 0.0, 0.7 * sad, k(&[(1.65, 1.0), (3.0, 1.0), (3.3, 1.0 + 0.07 * heed)]), 1.0, 1.0 - 0.18 * sad, 0.0);
                e[7] = sad;
                e
            }
            RoundNew => e(look(0.4, 5.4, 6.0), 0.0, 0.0, 1.0, 1.0, blink(t, &[6.0]), hold(4.5, 4.85, 5.4, 5.85)),
            RoundRest => {
                // it can't see past its neighbour: up on tiptoe. A neighbour nods
                let tip = if self.late > 0.0 { hold(4.1, 4.5, 4.9, 5.3) } else { 0.0 };
                let nod = if self.late > 0.0 { 0.0 } else { 0.45 * bump(t, 4.4, 0.45) };
                e(look(0.4, 5.5, 6.1), 0.0, nod - 0.75 * tip, 1.0 + 0.07 * tip, 1.0, blink(t, &[5.95]), hold(4.6, 5.0, 5.45, 5.9))
            }
            // a look up at who has it, wide eyes, then just carried along
            PickedUp => e(heed, 0.0, k(&[(1.0, 0.0), (1.35, -0.6), (1.9, 0.15)]), k(&[(1.05, 1.0), (1.4, 1.15), (3.6, 1.1), (4.9, 1.04)]), 1.0, 1.0 - 0.2 * hold(2.6, 3.0, 3.6, 4.0), 0.0),
            PutDown => e(0.0, k(&[(5.15, 0.0), (5.4, 0.22), (5.65, -0.16), (5.95, 0.0)]), 0.0, k(&[(4.9, 1.04), (5.3, 1.0)]), 1.0, blink(t, &[5.2, 6.15]), hold(5.35, 5.7, 5.95, 6.3)),
            Dropped => {
                let w = hold(2.55, 2.8, 3.05, 3.6);
                let side = if self.side == 0.0 { 1.0 } else { self.side };
                e(0.0, side * k(&[(3.7, 0.0), (4.1, -0.8), (4.7, -0.8), (5.1, 0.75), (5.6, 0.75), (6.1, 0.0)]), k(&[(1.9, 0.0), (2.2, 1.05), (2.45, 0.2), (2.6, 0.2), (2.8, 0.8), (3.05, 0.8), (3.6, 0.0)]),
                    1.0 + 0.15 * hold(1.9, 2.2, 2.5, 2.8), 1.0 + 0.12 * w, blink(t, &[3.6, 3.95, 6.05]) * (1.0 - 0.55 * w), hold(4.2, 4.55, 5.4, 5.85))
            }
            Ride => e(0.0, 0.0, 0.0, 1.0 + 0.06 * hold(0.3, 0.6, 1.2, 1.6), 1.0, 1.0, 0.0),
            Nod => e(k(&[(0.0, 1.0), (1.0, 1.0), (1.6, 0.0)]), 0.0, 0.45 * bump(t, 0.05, 0.45), k(&[(0.0, 1.07), (0.5, 1.0)]), 1.0, blink(t, &[0.95]), 0.9 * hold(0.55, 0.85, 1.25, 1.75)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::team::{Group, Member};

    /// A desktop: each of them with its own Moves, all told the same things.
    struct Desk {
        now: u64,
        speed: f32,
        off: u32,
        jitter: bool,
        n: u32,
        ids: Vec<String>,
        groups: Vec<Vec<Cell>>,
        on: Vec<Moves>,
        out: Vec<Option<Out>>,
        rate: Vec<Pose>,
        /// everything each has played, and said
        did: Vec<Vec<What>>,
        said: Vec<Vec<String>>,
        /// the one the mouse has: who, where (its middle, in windows from the first one's), and over which place
        mouse: Option<(usize, (f32, f32), bool)>,
        ride: Option<usize>,
        at: (f32, f32),
        answering: Option<usize>,
    }
    fn cells(l: &[(usize, i32, i32)]) -> Vec<Cell> {
        l.iter().map(|c| (c.0.to_string(), c.1, c.2)).collect()
    }
    impl Desk {
        fn new(n: usize, groups: Vec<Vec<Cell>>) -> Desk {
            let mut d = Desk {
                now: 5000, speed: 1.0, off: 0, jitter: false, n: 0, ids: (0..n).map(|i| i.to_string()).collect(), groups, on: (0..n).map(|_| Moves::default()).collect(), out: (0..n).map(|_| None).collect(),
                rate: vec![Pose { size: 0.0, wide: 0.0, ..STILL }; n], did: vec![vec![]; n], said: vec![vec![]; n], mouse: None, ride: None, at: (0.0, 0.0), answering: None,
            };
            d.run(2000);
            assert!(d.did.iter().all(|l| l.is_empty()) && d.out.iter().all(|o| o.is_none()), "nothing at the start");
            d
        }
        fn step(&mut self) {
            self.n += 1;
            let dt = if self.jitter { [16, 33, 17, 45, 16, 25][self.n as usize % 6] } else { 16 + u64::from(self.n % 3 > 0) };
            self.now += dt;
            let list: Vec<Member> = self.ids.iter().map(|i| Member { id: i.clone(), name: format!("N{i}"), ..Default::default() }).collect();
            let groups: Vec<Group> = self.groups.iter().map(|c| Group { cells: c.clone(), host: crate::group::host(c, "0").into(), ..Default::default() }).collect();
            let off = self.off;
            let allowed = move |n: u8| off >> n & 1 == 0;
            for i in 0..self.on.len() {
                let me = i.to_string();
                let team = Team { me: me.clone(), list: list.clone(), groups: groups.clone(), ..Default::default() };
                // (loose ones aren't anywhere in particular: near the mouse, they're at the place of the first)
                let mine = team.cell(&me).unwrap_or((0, 0));
                let held = self.mouse.filter(|m| m.0 == i);
                let who = self.mouse.map(|m| m.0.to_string()).unwrap_or_default();
                let other = self.mouse.map(|(_, p, near)| if held.is_some() {
                    let near_one = self.groups.first().map_or(("0".to_string(), 0, 0), |g| g.iter().filter(|c| c.0 != me).min_by_key(|c| ((c.1 as f32 - p.0).hypot(c.2 as f32 - p.1) * 1000.0) as i32).unwrap().clone());
                    (near_one.0, (near_one.1 as f32 - p.0, near_one.2 as f32 - p.1), near)
                } else {
                    (who, (p.0 - mine.0 as f32, p.1 - mine.1 as f32), near)
                });
                let ride = self.ride.map(|r| r.to_string());
                let answering = self.answering.map(|r| r.to_string());
                let at = held.map_or(self.at, |m| (m.1.0 * 480.0, m.1.1 * 480.0));
                let s = Seen {
                    now: self.now, speed: self.speed, allowed: &allowed, team: &team, held: held.is_some(), group_held: ride.as_deref(), at,
                    other: other.as_ref().map(|o| Other { who: &o.0, way: o.1, near: o.2 }), answering: answering.as_deref(),
                };
                let out = self.on[i].tick(&s);
                if let Some(p) = &self.on[i].play {
                    if self.did[i].last() != Some(&p.what) {
                        self.did[i].push(p.what);
                    }
                }
                self.check(i, out, dt as f32 / 1000.0);
            }
        }
        fn check(&mut self, i: usize, out: Option<Out>, dt: f32) {
            let (a, b) = (self.out[i].as_ref().map_or(STILL, |o| o.pose), out.as_ref().map_or(STILL, |o| o.pose));
            let l = |o: &Option<Out>| o.as_ref().and_then(|o| o.say.clone()).map_or(0.0, |s| s.1);
            let f = dt * self.speed.max(1.0);
            let what = self.on[i].play.as_ref().map(|p| (p.what, p.t));
            for (name, a, b, most) in [("across", a.look.0, b.look.0, 13.0), ("down", a.look.1, b.look.1, 14.0), ("size", a.size, b.size, 1.6), ("width", a.wide, b.wide, 1.5), ("open", a.open[0], b.open[0], 27.0), ("open", a.open[1], b.open[1], 27.0),
                ("smile", a.happy, b.happy, 9.0), ("tilt", a.tilt, b.tilt, 200.0), ("pill", l(&self.out[i]), l(&out), 6.5)] {
                assert!(((b - a) / f).abs() <= most, "{i} jumps {name}: {a} to {b} in {dt} at {}, {what:?}, after {:?}", self.now, self.did[i]);
            }
            // no sudden starts and stops either
            let r = Pose { look: ((b.look.0 - a.look.0) / dt, (b.look.1 - a.look.1) / dt), size: (b.size - a.size) / dt, ..STILL };
            let was = self.rate[i];
            if !self.jitter {
                let hard = (r.look.0 - was.look.0).abs().max((r.look.1 - was.look.1).abs()).max((r.size - was.size).abs() * 5.0);
                assert!(hard < 4.0 * self.speed.max(1.0).powi(2), "{i} jerks {hard} at {}, {what:?}, after {:?}", self.now, self.did[i]);
            }
            self.rate[i] = r;
            // each eye as it's drawn, about 100 by 150 (pill-shaped), inside the window and over the name
            let n = b.nudge().0;
            for e in 0..2 {
                let (x, y) = (240 + n.x[e] + [-46, 46][e], 206 + n.y[e]);
                let (w, h) = (52 * n.size[e].0 / 100, 76 * n.size[e].1 / 100);
                assert!(x - w > 5 && x + w < 475 && y - h > 5 && y + h < 400, "{i}: an eye at {x},{y}, {w}x{h}");
                assert!((0.0..=1.0).contains(&b.open[e]) && n.size[e].0 < 135 && n.size[e].1 < 130);
            }
            if let Some((t, ..)) = out.as_ref().and_then(|o| o.say.clone()) {
                if !self.said[i].contains(&t) {
                    self.said[i].push(t);
                }
            }
            self.out[i] = out;
        }
        fn run(&mut self, ms: u64) {
            let end = self.now + ms;
            while self.now < end {
                self.step();
            }
        }
        /// The mouse takes the one it has there.
        fn carry(&mut self, to: (f32, f32), ms: u64) {
            let (who, from, _) = self.mouse.unwrap();
            let (start, end) = (self.now, self.now + ms);
            while self.now < end {
                let k = ease((self.now - start) as f32 / ms as f32);
                let p = (mix(from.0, to.0, k), mix(from.1, to.1, k));
                let g = self.groups.first().cloned().unwrap_or(vec![("0".into(), 0, 0)]);
                let near = crate::group::free(&g).iter().any(|f| (f.0 as f32 - p.0).hypot(f.1 as f32 - p.1) < 0.12);
                self.mouse = Some((who, p, near));
                self.step();
            }
        }
        /// Let go where it is; a moment later they hear that it's joined.
        fn drop_at(&mut self, at: Option<(i32, i32)>) {
            let who = self.mouse.take().unwrap().0;
            self.run(80);
            if let Some(at) = at {
                let to = self.groups.first().map_or("0".to_string(), |g| g[0].0.clone());
                assert!(crate::group::join(&mut self.groups, &who.to_string(), &to, at));
            }
        }
        fn leave(&mut self, who: usize) {
            assert!(crate::group::leave(&mut self.groups, &who.to_string()));
        }
        fn rests(&mut self) {
            self.run((7000.0 / self.speed.min(1.0)) as u64);
            for (i, o) in self.out.iter().enumerate() {
                assert!(o.is_none(), "{i} hasn't come to rest: {:?} {:?}", self.did[i], o.as_ref().map(|o| o.pose));
            }
        }
        fn forget(&mut self) {
            self.did.iter_mut().for_each(|l| l.clear());
            self.said.iter_mut().for_each(|l| l.clear());
        }
    }
    /// A row of so many, or with some on top.
    fn layouts(n: usize) -> Vec<Vec<Cell>> {
        let mut l = vec![cells(&(0..n).map(|i| (i, i as i32, 0)).collect::<Vec<_>>())];
        for up in 1..=n / 2 {
            let low = n - up;
            l.push(cells(&(0..n).map(|i| if i < low { (i, i as i32, 1) } else { (i, (low - 1 - (i - low)) as i32, 0) }).collect::<Vec<_>>()));
        }
        l
    }

    #[test]
    fn welcomes() {
        for jitter in [false, true] {
            for n in 1..=5 {
                for g in if n == 1 { vec![] } else { layouts(n) }.into_iter().map(|g| vec![g]).chain((n == 1).then(Vec::new)) {
                    let (low, last) = g.first().map_or((0, 0), |g| (floor(g), g.iter().map(|c| c.1).max().unwrap()));
                    let mut d = Desk::new(n + 1, g);
                    d.jitter = jitter;
                    d.mouse = Some((n, (last as f32 + 4.0, 1.5), false));
                    d.carry((last as f32 + 1.05, low as f32), 1200);
                    d.run(1400);
                    assert_eq!(d.did[n], [PickedUp, BudgeHeld]);
                    assert!((0..n).all(|i| d.did[i] == [BudgeRest]), "{:?}", d.did);
                    assert!((0..n).all(|i| d.out[i].as_ref().unwrap().pose.look.0 > 0.4), "all look at it");
                    d.drop_at(Some((last + 1, low)));
                    d.run(1000);
                    d.rests();
                    assert_eq!(d.did[n], [PickedUp, BudgeHeld, HelloNew]);
                    assert!((0..n).all(|i| d.did[i] == [BudgeRest, HelloRest]), "{:?}", d.did);
                    let hello: Vec<_> = d.said.iter().flatten().collect();
                    assert_eq!(hello, [&format!("Hello, N{n}")], "one of them says it");
                }
            }
        }
    }
    #[test]
    fn goodbyes_and_round() {
        for n in 3..=6 {
            let mut d = Desk::new(n, vec![cells(&(0..n).map(|i| (i, i as i32, 0)).collect::<Vec<_>>())]);
            d.leave(n - 1);
            d.run(5500);
            assert!(d.did[..n - 1].iter().all(|l| *l == [ByeRest]) && d.did[n - 1] == [ByeGoer]);
            assert_eq!(d.said[n - 1], ["Bye for now"]);
            d.rests();
            d.forget();
            // taken round to the other side: their eyes go with it
            d.mouse = Some((n - 1, (n as f32 - 0.7, 0.0), false));
            d.carry((n as f32 * 0.5, -1.5), 900);
            d.run(300);
            assert!(d.out[..n - 1].iter().all(|o| o.as_ref().unwrap().pose.look.1 < -0.3), "up");
            d.carry((-1.05, 0.0), 900);
            d.run(500);
            assert!(d.out[..n - 1].iter().all(|o| o.as_ref().unwrap().pose.look.0 < -0.4), "left");
            d.drop_at(Some((-1, 0)));
            d.rests();
            assert!(d.did[..n - 1].iter().all(|l| *l == [RoundRest]), "{:?}", d.did);
            assert_eq!(d.did[n - 1], [PickedUp, RoundNew]);
            assert!(d.said.iter().all(|s| s.is_empty()));
        }
    }
    #[test]
    fn piggyback_and_drop() {
        let mut d = Desk::new(4, vec![cells(&[(0, 0, 0), (1, 1, 0), (2, 2, 0)])]);
        d.mouse = Some((3, (1.0, -3.0), false));
        d.carry((1.0, -1.05), 1000);
        d.run(400);
        assert!(d.out[1].as_ref().unwrap().pose.look.1 < -0.5, "someone overhead");
        d.drop_at(Some((1, -1)));
        d.rests();
        assert_eq!(d.did, [vec![PiggyRest], vec![PiggyUnder], vec![PiggyRest], vec![PickedUp, PiggyTop]]);
        d.forget();
        // the lower one goes
        d.leave(1);
        d.rests();
        assert_eq!(d.did, [vec![ByeRest], vec![ByeGoer], vec![ByeRest], vec![Dropped]]);
        // the two that are left
        d.leave(0);
        d.rests();
        d.forget();
        d.leave(2);
        d.rests();
        assert_eq!((d.did[3].clone(), d.did[2].clone(), d.groups.len()), (vec![ByeRest], vec![ByeGoer], 0));
    }
    #[test]
    fn teasing() {
        let mut d = Desk::new(4, vec![cells(&[(0, 0, 0), (1, 1, 0), (2, 2, 0)])]);
        d.mouse = Some((3, (-3.0, 0.0), false));
        d.carry((-1.0, 0.0), 1000);
        d.run(700);
        d.carry((-2.0, 0.0), 700);
        let mut sad = 0;
        for _ in 0..70 {
            d.step();
            sad += usize::from(d.out[..3].iter().all(|o| o.as_ref().is_some_and(|o| o.pose.mood == Some(Mood::Sad))));
        }
        assert!(sad > 15, "their faces fall: {sad}");
        d.carry((-1.05, 0.0), 700);
        d.run(600);
        let p = d.out[0].as_ref().unwrap().pose;
        assert!(p.open[1] < 0.6 && p.open[0] > 0.8, "one eye narrowed: {:?}", p.open);
        d.drop_at(Some((-1, 0)));
        d.rests();
        assert_eq!(d.did[0], [BudgeRest, TeaseRest, HelloRest]);
        assert_eq!(d.did[3], [PickedUp, BudgeHeld, TeaseHeld, PickedUp, BudgeHeld, HelloNew]);
        // put down on its own: a smile of relief
        d.leave(3);
        d.rests();
        d.forget();
        d.mouse = Some((3, (-6.0, 0.0), false));
        d.carry((-9.0, 2.0), 900);
        d.drop_at(None);
        d.run(900);
        assert!(d.out[3].as_ref().unwrap().pose.happy > 0.4);
        d.rests();
        assert_eq!(d.did, [vec![], vec![], vec![], vec![PickedUp, PutDown]]);
    }
    #[test]
    fn all_aboard() {
        for n in 2..=6 {
            for (speed, jitter) in [(1.0, false), (0.5, true), (2.0, false)] {
                for g in layouts(n) {
                    let mut d = Desk::new(n, vec![g]);
                    (d.speed, d.jitter, d.ride) = (speed, jitter, Some(n - 1));
                    // a gentle ride: each leans a moment after the last, and nobody's dizzy
                    let mut first = vec![0; n];
                    for f in 1..60 {
                        d.at.0 += 12.0;
                        d.step();
                        for (i, t) in first.iter_mut().enumerate() {
                            if *t == 0 && d.out[i].as_ref().unwrap().pose.look.0 < -0.12 {
                                *t = f;
                            }
                        }
                    }
                    assert!(first.iter().all(|t| *t > 0) && first[0] > first[n - 1], "{first:?}");
                    let shake = |d: &mut Desk, ms: u64| {
                        let (t, x) = (d.now, d.at.0);
                        while d.now < t + ms {
                            d.at.0 = x + 54.0 * ((d.now - t) as f32 * 0.0195).sin();
                            d.step();
                        }
                    };
                    let dizzy = |d: &Desk| d.out.iter().filter(|o| o.as_ref().is_some_and(|o| o.pose.mood == Some(Mood::Dizzy))).count();
                    shake(&mut d, 1200);
                    d.run(900);
                    assert_eq!(dizzy(&d), 0, "a short shake is nothing");
                    shake(&mut d, 2700);
                    assert_eq!(dizzy(&d), n, "all of them");
                    d.ride = None;
                    d.run(1500);
                    assert_eq!(dizzy(&d), n);
                    d.run(1000);
                    assert_eq!(dizzy(&d), 0);
                    d.rests();
                }
            }
        }
    }
    #[test]
    fn whoever_answers() {
        let mut d = Desk::new(4, vec![cells(&[(0, 0, 0), (1, 1, 0), (2, 2, 0)])]);
        d.answering = Some(2);
        d.run(3000);
        assert!(d.out[0].as_ref().unwrap().pose.look.0 > 0.6 && d.out[1].as_ref().unwrap().pose.look.0 > 0.6 && d.out[2].is_none() && d.out[3].is_none());
        d.answering = Some(1);
        d.run(1500);
        assert!(d.out[2].as_ref().unwrap().pose.look.0 < -0.6);
        d.answering = None;
        d.rests();
        assert_eq!(d.did, [vec![Nod], vec![], vec![Nod], vec![]]);
    }
    #[test]
    fn not_a_welcome() {
        // they come up one after another, and are in their group at once
        let mut d = Desk::new(3, vec![]);
        d.groups = vec![cells(&[(0, 0, 0), (1, 1, 0), (2, 2, 0), (3, 3, 0)])];
        d.ids.push("3".into());
        d.run(3000);
        // several changes at once
        d.groups = vec![];
        d.run(500);
        d.groups = vec![cells(&[(0, 0, 0), (1, 1, 0), (2, 2, 0)])];
        d.run(500);
        // the bridge goes and comes back
        let ids = std::mem::take(&mut d.ids);
        let groups = std::mem::take(&mut d.groups);
        d.run(3000);
        (d.ids, d.groups) = (ids, groups);
        d.run(3000);
        assert!(d.did.iter().all(|l| l.is_empty()), "{:?}", d.did);
    }
    #[test]
    fn anything_any_time() {
        for seed in 1..160u64 {
            let mut p = crate::grp::Picker::new(seed * 7919);
            let n = 2 + p.roll(5) as usize;
            let l = layouts(n);
            let mut d = Desk::new(n + 1, vec![l[p.roll(l.len() as u32) as usize].clone()]);
            d.jitter = seed % 3 == 0;
            d.speed = [1.0, 0.5, 2.0][seed as usize % 3];
            for _ in 0..25 {
                let free = d.groups.first().map_or(vec![(1, 0)], |g| crate::group::free(g));
                let to = free[p.roll(free.len() as u32) as usize];
                let who = p.roll(n as u32 + 1) as usize;
                let joined = d.groups.iter().any(|g| place(g, &who.to_string()).is_some());
                match p.roll(6) {
                    0 | 1 if !joined && (who != 0 || !d.groups.is_empty()) => {
                        d.mouse = Some((who, (p.roll(8) as f32 - 3.0, p.roll(5) as f32 - 2.0), false));
                        for _ in 0..1 + p.roll(3) {
                            d.carry((to.0 as f32 + 0.05, to.1 as f32), 200 + p.roll(900) as u64);
                            d.run(p.roll(500) as u64);
                            if p.roll(2) == 0 {
                                d.carry((p.roll(8) as f32 - 3.0, p.roll(5) as f32 - 2.0), 200 + p.roll(900) as u64);
                            }
                        }
                        let near = d.mouse.unwrap().2;
                        d.drop_at(near.then_some(to));
                    }
                    2 if joined => d.leave(who),
                    3 if joined => {
                        d.ride = Some(who);
                        let (t, x) = (d.now, d.at.0);
                        let ms = p.roll(4000) as u64;
                        while d.now < t + ms {
                            d.at.0 = x + 60.0 * ((d.now - t) as f32 * 0.018).sin();
                            d.step();
                        }
                        d.ride = None;
                    }
                    4 => d.answering = [None, Some(who)][p.roll(2) as usize],
                    5 => d.off = if p.roll(3) == 0 { 1 << p.roll(11) } else { 0 },
                    _ => {}
                }
                d.run(p.roll(1800) as u64);
            }
            d.answering = None;
            d.rests();
        }
    }
    #[test]
    fn switched_off() {
        for off in [!0u32, !(1 << HELLO)] {
            let mut d = Desk::new(4, vec![cells(&[(0, 0, 0), (1, 1, 0), (2, 2, 0)])]);
            d.off = off;
            d.mouse = Some((3, (-3.0, 0.0), false));
            d.carry((-1.0, 0.0), 1000);
            d.carry((-2.0, 0.0), 700);
            d.carry((-1.0, 0.0), 700);
            assert!(d.out.iter().all(|o| o.is_none()) && d.did.iter().all(|l| l.is_empty()));
            d.drop_at(Some((-1, 0)));
            d.run(50);
            d.answering = Some(1);
            assert_eq!(d.did.iter().all(|l| l.is_empty()), off == !0);
            d.rests();
            (d.answering, d.ride) = (None, Some(1));
            d.at.0 += 100.0;
            d.run(500);
            d.ride = None;
            d.leave(3);
            d.run(500);
            assert!(d.out.iter().all(|o| o.is_none()));
        }
    }
}
