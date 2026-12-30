//! Calling guests in: how the Companions that only come for an animation (guests.rs) arrive and leave. One of those that are
//! there calls them, with a whistle or a telephone or an air raid, they come across the desktop to their places, and when
//! it's over they're sent home the same way.
//!
//! It's drawn in a flat place of its own, 250 units to a window, that begins at the caller: its window's middle is at
//! (`mid`, 125), and the guests are to the right of it. On the screen it may be the other way round (`side`). Every window of
//! those that are there draws its own piece of it (`Stage::window`). The one that shows the guests draws everything that
//! isn't in one of those (`Stage::air`): the guests on their way, and what brings them.
//!
//! One file for each. They're worked out from the time alone, as the scenes are.

use super::gather::{self, Seat};
use super::ink::{self, Fill, Ink};
use super::pen::{Eye2, REST, rnd};
use super::{Beat, Noise, PI, TAU, blink, hill, joyful};
use crate::grp::{Pose, STILL, cl, ease, keys, mix};
use tiny_skia::{Pixmap, Transform};

mod bell;
mod drop;
mod horn;
mod lamp;
mod lift;
mod phone;
mod plane;
mod rod;
mod sky;
mod strike;
mod whistle;

pub static CALLS: [Call; 10] = [whistle::CALL, phone::CALL, horn::CALL, lamp::CALL, bell::CALL, rod::CALL, plane::CALL, strike::CALL, drop::CALL, lift::CALL];
pub const BUILT: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

/// How long it is till they're all in their places, and till the animation begins (s).
const PLAY: f32 = 4.85;
const IN: f32 = 5.7;
/// The caller picks its thing up again this long before the end of the animation.
pub const EARLY: f32 = 0.32;
/// Another guest or two, and it takes this much longer.
const EACH: f32 = 0.15;
/// The middle of the eyes in a window.
const EYES: f32 = 107.5;

/// Where a call is, in seconds as it was filmed: since it began, or since it was time to go home. (The other one is as good
/// as never.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct T {
    pub t: f32,
    pub o: f32,
}
impl T {
    pub fn coming(t: f32) -> T {
        T { t, o: -99.0 }
    }
    pub fn going(o: f32) -> T {
        T { t: 99.0, o }
    }
    fn is_out(&self) -> bool {
        self.o > -50.0
    }
    fn later(&self, by: f32) -> T {
        T { t: self.t + by, o: self.o + by }
    }
    /// A number that goes on and on, for what's never quite still.
    fn on(&self) -> f32 {
        if self.is_out() { self.o + 6.5 } else { self.t }
    }
}
/// Who somebody is in it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Caller,
    /// one of those that are there already: which
    Other(usize),
    Guest(usize),
}
/// Where the middle of a guest's window is, how big it is, and how far it leans.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub lean: f32,
}
type Draw = fn(&mut Ink, &Stage, T);
type InGuest = fn(&mut Ink, &Stage, usize, T);

pub struct Call {
    pub name: &'static str,
    /// one further back calls, if there is one: the next one watches it
    second: bool,
    /// the guests come up from behind the taskbar, and behind whoever is there
    behind: bool,
    /// how much a guest leans with its speed
    lean: f32,
    /// how long it takes them to go (s)
    out: f32,
    eyes: fn(&Stage, Role, T, &mut Eye2),
    place: fn(&Stage, usize, T) -> Option<Spot>,
    /// under and over the eyes, across all the windows of those that are there
    under: Draw,
    over: Draw,
    /// on the desktop, behind the guests and in front of them
    back: Draw,
    front: Draw,
    /// in a guest's own window (0 to 250), under and over its eyes
    in_under: InGuest,
    in_over: InGuest,
    sound: fn(&mut Beat, &Stage, bool),
}
/// A call with nothing in it, to fill in.
const NONE: Call = Call { name: "", second: false, behind: false, lean: 0.00011, out: 2.3, eyes: |_, _, _, _| {}, place: |_, _, _| None, under: |_, _, _| {}, over: |_, _, _| {}, back: |_, _, _| {}, front: |_, _, _| {}, in_under: |_, _, _, _| {}, in_over: |_, _, _, _| {}, sound: |_, _, _| {} };

/// What's asked for, as the bridge says it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub n: u8,
    /// the other one of two endings
    pub other: bool,
    /// there's nothing between coming and going but being pleased
    pub only: bool,
}
/// Everything about where a call takes place.
pub struct Stage {
    pub ring: Ring,
    call: &'static Call,
    /// 1, or -1: the guests are to the left of the caller on the screen
    side: f32,
    /// real pixels to a unit, and where the caller's middle really is
    unit: f32,
    from: (f32, f32),
    mid: f32,
    /// the middles of those that are there, the caller first; and who they are, by their places in `seats`
    those: Vec<(f32, f32)>,
    /// the guests' places, the nearest first
    homes: Vec<(f32, f32)>,
    roles: Vec<Role>,
    /// the top of the highest window
    top: f32,
    /// the edges of the screen, and the top of the taskbar
    left: f32,
    right: f32,
    sky: f32,
    floor: f32,
    tray: (f32, f32),
    /// the guests' colours
    cols: Vec<u32>,
}
/// Where the taskbar's icons are and what's left of the screen, in real pixels.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ground {
    pub tray: (f32, f32),
    pub area: (i32, i32, i32, i32),
}
impl Stage {
    pub fn new(ring: Ring, seats: &[Seat], wide: i32, ground: Ground, cols: Vec<u32>) -> Option<Stage> {
        let call = CALLS.get(ring.n as usize)?;
        let half = wide as f32 / 2.0;
        let at = |s: &Seat| (s.at.0 as f32 + half, s.at.1 as f32 + half);
        let guest = |i: &usize| gather::is_guest(&seats[*i].id);
        let (mut new, mut old): (Vec<usize>, Vec<usize>) = (0..seats.len()).partition(guest);
        if new.is_empty() || old.is_empty() {
            return None;
        }
        // whoever is nearest to them calls, or the next one
        let far = |a: usize, b: usize| (at(&seats[a]).0 - at(&seats[b]).0).hypot(at(&seats[a]).1 - at(&seats[b]).1);
        let near = |i: usize| new.iter().map(|g| far(i, *g)).fold(f32::MAX, f32::min);
        old.sort_by(|a, b| near(*a).total_cmp(&near(*b)));
        if call.second && old.len() > 1 {
            old.swap(0, 1);
        }
        let from = at(&seats[old[0]]);
        let mean = new.iter().map(|i| at(&seats[*i]).0).sum::<f32>() / new.len() as f32;
        let (side, unit, mid) = (if mean < from.0 - 1.0 { -1.0 } else { 1.0 }, wide as f32 / 250.0, if call.second { 125.0 } else { 375.0 });
        let to = |p: (f32, f32)| (mid + (p.0 - from.0) * side / unit, 125.0 + (p.1 - from.1) / unit);
        let way = |i: &usize| to(at(&seats[*i]));
        new.sort_by(|a, b| {
            let (a, b) = (way(a), way(b));
            ((a.0 - mid).abs() + (a.1 - 125.0).abs() * 0.1).total_cmp(&((b.0 - mid).abs() + (b.1 - 125.0).abs() * 0.1))
        });
        let mut roles = vec![Role::Caller; seats.len()];
        new.iter().enumerate().for_each(|(k, i)| roles[*i] = Role::Guest(k));
        old.iter().enumerate().skip(1).for_each(|(k, i)| roles[*i] = Role::Other(k - 1));
        let a = ground.area;
        let (e0, e1) = (to((a.0 as f32, a.1 as f32)), to((a.2 as f32, a.3 as f32)));
        let cols = new.iter().map(|i| cols.get(*i).copied().unwrap_or(0xF7BE5C)).collect();
        let (homes, those): (Vec<_>, Vec<_>) = (new.iter().map(way).collect(), old.iter().map(way).collect());
        let top = homes.iter().chain(&those).map(|p| p.1 - 125.0).fold(f32::MAX, f32::min);
        Some(Stage { ring, call, side, unit, from, mid, homes, those, roles, top, left: e0.0.min(e1.0), right: e0.0.max(e1.0), sky: e0.1, floor: e1.1, tray: to(ground.tray), cols })
    }
    fn n(&self) -> usize {
        self.homes.len()
    }
    /// How much longer it takes than with two of them.
    fn late(&self) -> f32 {
        EACH * self.n().saturating_sub(2) as f32
    }
    /// How long after the one before it each comes, if that's `s` with two of them.
    fn step(&self, s: f32) -> f32 {
        if self.n() < 3 { s } else { (s + self.late()) / (self.n() - 1) as f32 }
    }
    /// The same for guest `i`: how much later it comes, and (the last one goes first) how much later it goes.
    fn nth(&self, i: usize, s: f32) -> f32 {
        i as f32 * self.step(s)
    }
    fn back(&self, i: usize, s: f32) -> f32 {
        (self.n() - 1 - i) as f32 * self.step(s)
    }
    /// The middle of all their places, across.
    fn centre(&self) -> f32 {
        self.homes.iter().map(|h| h.0).sum::<f32>() / self.n() as f32
    }
    /// The highest of their windows' tops.
    fn roof(&self) -> f32 {
        self.homes.iter().map(|h| h.1 - 125.0).fold(f32::MAX, f32::min)
    }
    /// How long it is before the animation, and after it (s).
    pub fn comes(&self) -> f32 {
        IN + self.late()
    }
    pub fn goes(&self) -> f32 {
        self.call.out + self.late() + if self.ring.n == 8 && self.ring.other { 0.55 } else { 0.0 }
    }
    pub fn role(&self, seat: usize) -> Role {
        self.roles.get(seat).copied().unwrap_or(Role::Caller)
    }

    /// Somebody's eyes, as they're drawn here (`side`).
    fn eye(&self, who: Role, a: T) -> Eye2 {
        let mut e = REST;
        let (t, late) = (a.t, self.late());
        let k = match who {
            Role::Caller => 0,
            Role::Other(k) => k + 1,
            Role::Guest(i) => i,
        };
        if !matches!(who, Role::Guest(_)) {
            blink(&mut e, t, 0.3 + k as f32 * 0.09);
            e.x += 16.0 * (keys(t, &[(2.2, 0.0), (2.7, 1.0), (4.3 + late, 1.0), (4.8 + late, 0.0)]) + keys(a.o, &[(0.2, 0.0), (0.7, 1.0), (1.8, 1.0), (2.3, 0.0)]));
        }
        if a.is_out() {
            e.joy = if self.ring.only { 1.0 - ease((a.o + EARLY) / 0.4) } else { 0.0 };
        } else {
            joyful(&mut e, t, PLAY + late + (k % 4) as f32 * 0.07, if self.ring.only { 90.0 } else { self.comes() - 0.4 }, 10.0);
        }
        (self.call.eyes)(self, who, a, &mut e);
        e
    }
    /// The same as they are on the screen.
    pub fn eyes(&self, who: Role, a: T) -> Eye2 {
        let e = self.eye(who, a);
        Eye2 { x: e.x * self.side, roll: e.roll * self.side, ..e }
    }
    /// And for its own face to follow.
    pub fn pose(&self, who: Role, a: T) -> Pose {
        let e = self.eyes(who, a);
        Pose { x: e.x / 0.52, y: e.y / 0.52, open: [e.open; 2], happy: e.joy, size: e.size, tilt: e.roll.to_degrees(), ..STILL }
    }
    /// Draws `f` where the caller's eyes are: (0, 0) is half way between them, and it moves, leans and breathes with them.
    /// The mouth would be at about (0, 54).
    fn held(&self, g: &mut Ink, a: T, f: impl FnOnce(&mut Ink)) {
        let e = self.eye(Role::Caller, a);
        g.on(self.mid + e.x, EYES + e.y, e.roll, e.size, 1.0, f);
    }
    /// Where something there is.
    fn mouth(&self, a: T, x: f32, y: f32) -> (f32, f32) {
        by_eyes(&self.eye(Role::Caller, a), self.mid, x, y)
    }

    /// Where a guest is. None: it isn't there.
    pub fn spot(&self, i: usize, a: T) -> Option<Spot> {
        let at = |a| (self.call.place)(self, i, a);
        let p = at(a)?;
        // (its speed; as it sets off and as it goes there's only one side to go by)
        let v = match (at(a.later(0.02)), at(a.later(-0.02))) {
            (Some(n), Some(o)) => (n.x - o.x) / 0.04,
            (Some(n), None) => (n.x - p.x) / 0.02,
            (None, Some(o)) => (p.x - o.x) / 0.02,
            _ => 0.0,
        };
        Some(Spot { lean: p.lean + (v * self.call.lean).clamp(-0.2, 0.2), ..p })
    }

    // ------------------------------------------------------------------------ the pictures ---
    /// What's in the window of one of those that are there, under its eyes or over them. `k`: pixels to a unit.
    pub fn window(&self, pm: &mut Pixmap, seat: &Seat, a: T, over: bool, al: f32) {
        let (k, half) = (pm.width() as f32 / 250.0, 125.0 * self.unit);
        let (x, y) = ((seat.at.0 as f32 + half - self.from.0) / self.unit, (seat.at.1 as f32 + half - self.from.1) / self.unit);
        // (from the units here to this window)
        let mut g = Ink::new(pm, Transform::from_row(k * self.side, 0.0, 0.0, k, (125.0 - x - self.mid * self.side) * k, -y * k));
        g.al = al;
        if over {
            (self.call.over)(&mut g, self, a);
            g.at = Transform::from_scale(k, k);
            self.confetti(&mut g, a, (x + y * 3.0).abs() / 250.0);
        } else {
            (self.call.under)(&mut g, self, a);
        }
    }
    /// The same for a guest's.
    pub fn guest(&self, pm: &mut Pixmap, i: usize, a: T, over: bool) {
        let k = pm.width() as f32 / 250.0;
        let mut g = Ink::new(pm, Transform::from_row(k * self.side, 0.0, 0.0, k, if self.side < 0.0 { 250.0 * k } else { 0.0 }, 0.0));
        if over {
            (self.call.in_over)(&mut g, self, i, a);
        } else {
            self.confetti(&mut g, a, i as f32 + 2.0);
            (self.call.in_under)(&mut g, self, i, a);
        }
    }
    fn confetti(&self, g: &mut Ink, a: T, c: f32) {
        for i in 0..11 {
            let n = i as f32;
            let u = (a.t - PLAY - self.late() - rnd(n + c * 20.0) * 0.45) / 1.25;
            if u > 0.0 && u < 1.0 {
                let x = 14.0 + rnd(n + c * 31.0 + 7.0) * 222.0 + 8.0 * (u * 7.0 + n).sin();
                let col = [0xFF8FBC, 0x6FE3F0, 0xFFDB6B, 0xC6A6FF][i % 4];
                g.on(x, -8.0 + u * 230.0, u * 5.0 + n, 1.0, 1.0 - ease((u - 0.55) / 0.45), |g| g.round([-4.0, -2.2, 8.0, 4.4], 1.6, Fill::One(col), Fill::No, 0.0));
            }
        }
    }
    /// Everything outside their windows, and where its top left corner is on the screen. `pics`: the guests' windows as they
    /// are now, in real pixels, with whatever margin they have.
    pub fn air(&self, pics: &[Option<Pixmap>], a: T, al: f32, area: (i32, i32, i32, i32)) -> Option<(Pixmap, (i32, i32))> {
        // (what's in the taskbar near the tray is in it too)
        let tray = ((self.tray.0 - self.mid) * self.side * self.unit + self.from.0, (self.tray.1 - 125.0) * self.unit + self.from.1);
        let more = 60.0 * self.unit;
        let area = [area.0 as f32, area.1 as f32, (area.2 as f32).max(tray.0 + more), (area.3 as f32).max(tray.1 + more)];
        let at = |x: f32, y: f32| Transform::from_row(self.unit * self.side, 0.0, 0.0, self.unit, self.from.0 - self.mid * self.side * self.unit - x, self.from.1 - 125.0 * self.unit - y);
        let mut m = Ink::measure(at(0.0, 0.0));
        self.everything(&mut m, pics, a);
        let r = m.room?;
        let (x, y) = (r[0].max(area[0]).floor(), r[1].max(area[1]).floor());
        let (w, h) = (r[2].min(area[2]).ceil() - x, r[3].min(area[3]).ceil() - y);
        if w < 1.0 || h < 1.0 {
            return None;
        }
        let mut pm = Pixmap::new(w as u32, h as u32)?;
        let mut g = Ink::new(&mut pm, at(x, y));
        g.al = al;
        self.everything(&mut g, pics, a);
        Some((pm, (x as i32, y as i32)))
    }
    fn everything(&self, g: &mut Ink, pics: &[Option<Pixmap>], a: T) {
        (self.call.back)(g, self, a);
        if self.call.behind {
            // (they come up from behind the taskbar, and behind those that are there)
            let wide = 60_000.0 / self.unit;
            g.only([-wide / 2.0, -wide / 2.0, wide, wide / 2.0 + self.floor], |g| self.guests(g, pics, a));
        }
        for p in &self.those {
            g.wipe([p.0 - 125.0, p.1 - 125.0, 250.0, 250.0], 24.0);
        }
        if !self.call.behind {
            self.guests(g, pics, a);
        }
        (self.call.front)(g, self, a);
    }
    fn guests(&self, g: &mut Ink, pics: &[Option<Pixmap>], a: T) {
        for (i, p) in pics.iter().enumerate() {
            let Some((s, p)) = self.spot(i, a).zip(p.as_ref()) else { continue };
            // (they're the right way round whichever side they're on)
            let turn = s.lean * self.side;
            g.on(s.x, s.y, 0.0, 1.0, (s.size * 9.0).min(1.0), |g| {
                g.at = g.at.pre_scale(self.side, 1.0);
                g.on(0.0, 0.0, turn, s.size, 1.0, |g| g.picture(p, 1.0 / self.unit));
            });
        }
    }

    /// What's heard, coming or going.
    pub fn beats(&self, out: bool) -> Beat {
        let mut b = Beat::default();
        (self.call.sound)(&mut b, self, out);
        if !out {
            for (i, f) in [523.0, 659.0, 784.0, 1047.0].into_iter().enumerate() {
                b.at(PLAY + self.late() + 0.05 + i as f32 * 0.105, f, f, 89, 0.13, Noise::Sine);
            }
        }
        b
    }
}
/// The same, 16 kHz. `speed`: 1 as it was filmed.
pub fn sound(s: &Stage, out: bool, speed: f32) -> Vec<i16> {
    let from = if out { -EARLY } else { 0.0 };
    super::played(s.beats(out).all.into_iter(), from, speed)
}
/// How long call `n` takes with that many guests, before and after (s).
pub fn lasts(ring: Ring, guests: usize) -> (f32, f32) {
    let seat = |i: usize| Seat { id: if i == 0 { String::new() } else { gather::guest(i) }, at: (i as i32 * 250, 0), cell: (i as i32, 0) };
    Stage::new(ring, &(0..=guests).map(seat).collect::<Vec<_>>(), 250, Ground::default(), vec![]).map_or((0.0, 0.0), |s| (s.comes(), s.goes()))
}

// ------------------------------------------------------------------------- what they share ---

/// A soft start, hardly any overshoot, and a soft stop: from 0 to 1 in about `long`.
fn sp(t: f32, a: f32, long: f32, b: f32) -> f32 {
    let u = (t - a) / long;
    if u <= 0.0 {
        return 0.0;
    }
    if u > 2.2 {
        return 1.0;
    }
    let v = 1.0 - (-5.0 * u).exp() * ((b * u).cos() + 5.0 / b * (b * u).sin());
    if u > 1.8 { mix(v, 1.0, ease((u - 1.8) / 0.4)) } else { v }
}
fn on(t: f32, a: f32, long: f32) -> f32 {
    ease((t - a) / long)
}
fn bump(t: f32, a: f32, b: f32) -> f32 {
    if t <= a || t >= b { 0.0 } else { (PI * ease((t - a) / (b - a))).sin() }
}
/// It gets there fast and slows down, or the other way about.
fn slowing(t: f32, a: f32, long: f32) -> f32 {
    1.0 - (1.0 - cl((t - a) / long)).powf(2.8)
}
fn going(t: f32, a: f32, long: f32) -> f32 {
    cl((t - a) / long).powf(2.3)
}
fn bez(p: [(f32, f32); 4], u: f32) -> (f32, f32) {
    let v = 1.0 - u;
    let k = [v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u];
    (0..4).fold((0.0, 0.0), |s, i| (s.0 + k[i] * p[i].0, s.1 + k[i] * p[i].1))
}
/// Something that's blown, from `a` for `long`.
fn blow(t: f32, a: f32, long: f32) -> f32 {
    keys(t, &[(a - 0.12, 0.0), (a + 0.06, 1.0), (a + long, 1.0), (a + long + 0.22, 0.0)])
}
/// Talking, from `a` to `b`.
fn talk(t: f32, a: f32, b: f32) -> f32 {
    if t <= a || t >= b { 0.0 } else { (PI * (t - a) / (b - a)).sin().max(0.0).sqrt() * (0.5 + 0.5 * ((t - a) * TAU * 2.6 - PI / 2.0).sin()) }
}
fn by_eyes(e: &Eye2, mid: f32, a: f32, b: f32) -> (f32, f32) {
    let (s, c) = e.roll.sin_cos();
    (mid + e.x + (a * c - b * s) * e.size, EYES + e.y + (a * s + b * c) * e.size)
}
/// What a call sounds like, going out from it as rings: how far, how long (s), which way and how wide.
struct Ripple {
    col: u32,
    far: f32,
    long: f32,
    way: f32,
    wide: f32,
}
const LOUD: Ripple = Ripple { col: 0xFFF0C8, far: 620.0, long: 1.5, way: 0.0, wide: 0.75 };
const TALK: Ripple = Ripple { col: 0xFFE1CD, far: 46.0, long: 0.6, way: PI * 0.62, wide: 0.55 };
fn ripple(g: &mut Ink, (x, y): (f32, f32), t: f32, a: f32, r: &Ripple) {
    let u = (t - a) / r.long;
    if u > 0.0 && u < 1.0 {
        let k = 0.5 * (PI * u.powf(0.45)).sin() * (1.0 - u * 0.5);
        g.arc(x, y, 24.0 + r.far * (1.0 - (1.0 - u).powf(1.6)), r.way - r.wide, r.way + r.wide, Fill::See(r.col, k), 5.0 - 2.0 * u);
    }
}
/// Somewhere between 0 and 1 that's never the same twice.
fn any(i: usize, n: usize) -> f32 {
    rnd((i + n) as f32)
}
