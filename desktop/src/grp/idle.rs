//! The games joined Companions play on the desktop when nothing's going on, and Copycat, which is in the list of moves but
//! plays like one of these. The keys are in the time each was filmed at; the ways in here (length, pose, props) go
//! between that and real seconds. Some play on the shelf of the shared chat box as well: shelf.rs makes them small.
//!
//! Every window is 480 units across, so the one in column c, row r starts at (c * 480, r * 480) in the group's own space.

use super::{Kind, Part, Pose, STILL, cl, ease, keys, mix, ph, rnd, sm};
use crate::acts::{Brush, Eye};
use crate::face::Mood;
use crate::spring::Eyes;
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use tiny_skia::{FillRule, Mask, PathBuilder, Pixmap, Transform};

pub const BUILT: &[u8] = &[YAWNS, BUBBLE, PASS, WAVE, STARE, HIDE, NOD, SNEEZE];
const YAWNS: u8 = 0;
const BUBBLE: u8 = 1;
const PASS: u8 = 2;
pub const WAVE: u8 = 3;
pub const STARE: u8 = 4;
pub const HIDE: u8 = 5;
pub const NOD: u8 = 6;
pub const SNEEZE: u8 = 7;
pub const COPYCAT: Kind = (Part::Moves, 3);

/// Who's playing.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Cast {
    /// the column and row of each: everyone counts them in the same order
    pub cells: Vec<(i32, i32)>,
    /// whatever's left to chance comes from this
    pub seed: u32,
    /// the one that has the chat box
    pub lead: usize,
    /// They're on the shelf of their chat box, where there are no walls: they duck down behind their names. How far the one
    /// that knocks has to go there.
    pub shelf: Option<f32>,
}
impl Cast {
    fn n(&self) -> usize {
        self.cells.len()
    }
    /// From one to another, in windows.
    fn way(&self, from: usize, to: usize) -> (f32, f32) {
        let (a, b) = (self.cells[from], self.cells[to]);
        ((b.0 - a.0) as f32, (b.1 - a.1) as f32)
    }
    /// The same, one long.
    fn towards(&self, from: usize, to: usize) -> (f32, f32) {
        let (x, y) = self.way(from, to);
        let d = x.hypot(y).max(1.0);
        (x / d, y / d)
    }
    fn beside(&self, a: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.n()).filter(move |b| self.cells[*b].1 == self.cells[a].1 && (self.cells[*b].0 - self.cells[a].0).abs() == 1)
    }
    fn chance(&self, n: u32) -> f32 {
        rnd(self.seed, n)
    }
    fn one_of<T: Copy>(&self, n: u32, l: &[T]) -> T {
        l[((self.chance(n) * l.len() as f32) as usize).min(l.len() - 1)]
    }
    /// Everyone once, each next to the one before as far as it goes. A ring if it can be and that's asked for, which may
    /// start with the lead.
    fn path(&self, ring: bool) -> Vec<usize> {
        // (everyone's eyes ask for it at every picture)
        thread_local!(static LAST: RefCell<Option<(Cast, bool, Vec<usize>)>> = const { RefCell::new(None) });
        if let Some(l) = LAST.with_borrow(|l| l.as_ref().filter(|l| l.1 == ring && l.0 == *self).map(|l| l.2.clone())) {
            return l;
        }
        let l = self.find_path(ring);
        LAST.set(Some((self.clone(), ring, l.clone())));
        l
    }
    fn find_path(&self, ring: bool) -> Vec<usize> {
        fn far(c: &Cast, a: usize, b: usize) -> i32 {
            let w = c.way(a, b);
            (w.0 * w.0 + w.1 * w.1) as i32
        }
        fn go(c: &Cast, ring: bool, so: &mut Vec<usize>, cost: i32, best: &mut (i32, Vec<Vec<usize>>)) {
            // (every step there's still to go costs 8 or more)
            if cost.saturating_add((c.n() - so.len().max(1)) as i32 * 8) > best.0 {
                return;
            }
            if so.len() == c.n() {
                let open = ring && far(c, so[so.len() - 1], so[0]) != 1;
                let cost = cost + i32::from(open) * 4 + i32::from(ring && !open && so[0] != c.lead);
                if cost < best.0 {
                    *best = (cost, vec![]);
                }
                if cost == best.0 {
                    best.1.push(so.clone());
                }
                return;
            }
            for i in 0..c.n() {
                if !so.contains(&i) {
                    let d = so.last().map_or(0, |l| far(c, *l, i) * 8);
                    so.push(i);
                    go(c, ring, so, cost + d, best);
                    so.pop();
                }
            }
        }
        let mut best = (i32::MAX, vec![]);
        go(self, ring, &mut vec![], 0, &mut best);
        let k = (self.chance(1) * best.1.len() as f32) as usize;
        best.1.swap_remove(k.min(best.1.len() - 1))
    }
}

/// Whether these can play it.
pub fn fits(kind: Kind, c: &Cast) -> bool {
    let n = c.n();
    if !(2..=8).contains(&n) {
        return false;
    }
    match kind {
        (Part::Idle, YAWNS | PASS | WAVE | STARE | HIDE | SNEEZE) | COPYCAT => true,
        // (it's never sent straight up through the one above)
        (Part::Idle, BUBBLE) => c.cells.iter().any(|x| x.0 != c.cells[0].0),
        // (the wall between them is what's knocked on)
        (Part::Idle, NOD) => (0..n).any(|i| c.beside(i).next().is_some()),
        _ => false,
    }
}
/// It goes outside their windows, so it needs drawing round them as well.
pub fn outside(kind: Kind) -> bool {
    kind == (Part::Idle, BUBBLE)
}

/// How much quicker than it was filmed.
fn pace(kind: Kind) -> f32 {
    match kind {
        (Part::Idle, BUBBLE | WAVE | NOD) => 1.0,
        _ => 1.15,
    }
}
fn filmed(kind: Kind, c: &Cast) -> f32 {
    let n = c.n();
    match kind {
        (Part::Idle, YAWNS) => yawn_at(n, n - 1) + 4.1,
        (Part::Idle, BUBBLE) => game(c).pop + 1.65,
        (Part::Idle, PASS) => laugh_at(c, &c.path(true)) + 2.3,
        (Part::Idle, WAVE) => Wave::of(c).len(),
        (Part::Idle, STARE) => 7.5 + drop_outs(n),
        (Part::Idle, HIDE) => 8.0 + if in_square(c) { 0.0 } else { Hunt::new(c).more },
        (Part::Idle, NOD) => 6.1,
        (Part::Idle, SNEEZE) => 6.6,
        _ => copy_at(n, n - 1) + 3.05,
    }
}
/// How long it is, in seconds.
pub fn length(kind: Kind, c: &Cast) -> f32 {
    if fits(kind, c) { filmed(kind, c) / pace(kind) } else { 0.0 }
}
/// The time as it was filmed, while it's on.
fn when(kind: Kind, c: &Cast, t: f32) -> Option<f32> {
    let u = t * pace(kind);
    (fits(kind, c) && u > 0.0 && u < filmed(kind, c)).then_some(u)
}
/// How one of them is, `t` seconds in.
pub fn pose(kind: Kind, c: &Cast, i: usize, t: f32) -> Pose {
    let Some(t) = when(kind, c, t).filter(|_| i < c.n()) else { return STILL };
    let p = match kind {
        (Part::Idle, YAWNS) => yawns(c, i, t),
        (Part::Idle, BUBBLE) => bubble(c, i, t),
        (Part::Idle, PASS) => pass(c, i, t),
        (Part::Idle, WAVE) => wave(c, i, t),
        (Part::Idle, STARE) => stare(c, i, t),
        (Part::Idle, HIDE) => hide(c, i, t),
        (Part::Idle, NOD) => nod(c, i, t),
        (Part::Idle, SNEEZE) => sneeze(c, i, t),
        _ => copycat(c, i, t),
    };
    // (two looks the same way at once are hardly further than one)
    let most = |v: f32| v / (1.0 + v.powi(6)).powf(1.0 / 6.0);
    Pose { look: (most(p.look.0), most(p.look.1)), ..p }
}
/// What else there is to see, in the group's space.
pub fn props(kind: Kind, c: &Cast, t: f32) -> Vec<Prop> {
    let Some(t) = when(kind, c, t) else { return vec![] };
    match kind {
        (Part::Idle, YAWNS) => yawn_zeds(c, t),
        (Part::Idle, BUBBLE) => bubble_there(c, t),
        (Part::Idle, PASS) => whispers(c, t),
        (Part::Idle, HIDE) => hiding(c, t),
        (Part::Idle, NOD) => nod_zeds(c, t),
        (Part::Idle, SNEEZE) => puff(c, t),
        _ => vec![],
    }
}
/// How far its window itself is knocked.
pub fn shake(kind: Kind, c: &Cast, i: usize, t: f32) -> (f32, f32) {
    let Some(t) = when(kind, c, t).filter(|_| i < c.n()) else { return (0.0, 0.0) };
    match kind {
        (Part::Idle, NOD) => {
            let (s, m) = nappers(c);
            // (only away from the one that knocks: they'd overlap)
            if i == s { (-c.way(s, m).0 * (12.4 * jolt(t)).max(0.0), 0.0) } else { (0.0, 0.0) }
        }
        (Part::Idle, SNEEZE) => {
            // all of them together, so nothing comes apart
            let (d, f) = (t - ACHOO, sneezer(c).1);
            let k = if d > 0.0 { -9.0 * (d * TAU * 4.0).sin() * (-d * 9.0).exp() * sm(1.1 - d, 0.0, 0.5) } else { 0.0 };
            (f.0 * k, f.1 * k)
        }
        _ => (0.0, 0.0),
    }
}

/// The face keeps its eyes well inside its window, so what moves the whole pair (x and y) is left out of the pose it's given,
/// and its picture is moved instead: that way they can come right up to a wall, or go through it.
pub fn split(p: Pose) -> (Pose, (f32, f32)) {
    (Pose { x: 0.0, y: 0.0, ..p }, (p.x, p.y))
}
/// Moves the face's picture, in units.
pub fn carry(pm: &mut Pixmap, by: (f32, f32)) {
    let k = pm.width() as f32 / 480.0;
    if by.0.abs().max(by.1.abs()) * k < 0.02 {
        return;
    }
    let was = pm.clone();
    pm.fill(tiny_skia::Color::BLACK);
    let q = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
    pm.draw_pixmap(0, 0, was.as_ref(), &q, Transform::from_translate(by.0 * k, by.1 * k), None);
}

// --------------------------------------------------------------------------------- the sums ---

/// Where the eyes are in a window at rest: how far each is from the middle, how high, and half their size.
pub const EX: f32 = 86.0;
pub const EY: f32 = 217.0;
const RX: f32 = 59.0;
const RY: f32 = 76.0;

/// Up and down again between two times, resting a moment at the top.
fn bump(t: f32, a: f32, b: f32) -> f32 {
    (PI * sm(t, a, b)).sin().powi(2)
}
fn arc(t: f32, a: f32, long: f32) -> f32 {
    (PI * sm(t, a, a + long)).sin().max(0.0)
}
fn hill(t: f32, a: f32, b: f32) -> f32 {
    (PI * ph(t, a, b)).sin().powi(2)
}
/// Up between the first two times, down between the last two.
fn hold(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    keys(t, &[(a, 0.0), (b, 1.0), (c, 1.0), (d, 0.0)])
}
/// The eyes slide over by this much, as a look.
fn look(p: &mut Pose, x: f32, y: f32) {
    p.look.0 += x / 62.0;
    p.look.1 += y / 52.0;
}
/// The pair leans over together, in degrees: the one goes up and the other down.
fn roll(p: &mut Pose, deg: f32) {
    p.tilt += deg;
    p.turn += deg / 360.0;
}
fn shut(p: &mut Pose, k: f32) {
    p.open = p.open.map(|o| o * (1.0 - k));
}
/// With the lids nearly all the way down there's only a line left.
fn asleep(p: &mut Pose) {
    let k = 0.78 * sm(p.lid[0], 0.5, 0.9);
    shut(p, k);
}

// ------------------------------------------------------------------------------ what's drawn ---

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prop {
    /// a round spot, in the colour of somebody's eyes or a pale one
    Dot { at: (f32, f32), r: f32, who: Option<usize>, a: f32 },
    Zed { at: (f32, f32), size: f32, who: usize, a: f32 },
    /// a soap bubble: turned, and stretched across and down
    Bubble { at: (f32, f32), r: f32, turn: f32, wide: (f32, f32), a: f32 },
    /// somebody's eyes in a window that isn't theirs: `from` is where their own starts, `cell` the one they're seen in
    Eyes { who: usize, from: (f32, f32), pose: Pose, cell: (i32, i32) },
}
const PALE: (u8, u8, u8) = (215, 232, 255);

/// The eyes at rest in each face style.
fn rest(look: &Eyes) -> [Eye; 2] {
    let (x, y, w, h, lean) = match look.theme {
        2 => (EX, EY, 114.0, 154.0, if look.upright { (0.0, 0.0) } else { (15.0, 10.0) }),
        _ => (98.0, 188.0, 110.0, 132.0, (0.0, 0.0)),
    };
    [Eye { x: 240.0 - x, y, w, h, rot: lean.0 }, Eye { x: 240.0 + x, y, w, h, rot: lean.1 }]
}

/// Draws them. `k` is how many of the picture's pixels a unit is, `at` where in it the group's space starts, in its pixels:
/// for the window in column c, row r that's (-c * its width, -r * its height).
pub fn paint(props: &[Prop], pm: &mut Pixmap, k: f32, at: (f32, f32), looks: &[Eyes]) {
    let col = |who: usize| looks.get(who).map_or(PALE, |l| l.col);
    let id = Transform::identity();
    for p in props {
        let mut b = Brush::new(pm, k, at.0 / k, at.1 / k);
        match *p {
            Prop::Dot { at, r, who, a } => b.fill(crate::acts::ellipse(at.0, at.1, r, r), who.map_or(PALE, col), a, id),
            Prop::Zed { at: (x, y), size, who, a } => {
                let (w, h) = (size * 0.42, size * 0.5);
                b.stroke(crate::acts::line(&[(x - w, y - h), (x + w, y - h), (x - w, y + h), (x + w, y + h)]), col(who), a, size * 0.2, id);
            }
            Prop::Bubble { at, r, turn, wide, a } => {
                let t = Transform::from_row(wide.0, 0.0, 0.0, wide.1, 0.0, 0.0).post_concat(Transform::from_rotate(turn)).post_translate(at.0, at.1);
                b.fill(crate::acts::ellipse(0.0, 0.0, r, r), (160, 200, 255), 0.16 * a, t);
                b.stroke(crate::acts::ellipse(0.0, 0.0, r, r), (205, 228, 255), 0.95 * a, 4.0, t);
                let shine: Vec<_> = (0..=10).map(|i| (3.5 + i as f32 * 0.1).sin_cos()).map(|(s, c)| (c * (r - 12.0), s * (r - 12.0))).collect();
                b.stroke(crate::acts::line(&shine), (205, 228, 255), 0.95 * a, 6.0, t);
            }
            Prop::Eyes { who, from, pose, cell } => {
                let Some(l) = looks.get(who) else { continue };
                let (x, y) = (at.0 + cell.0 as f32 * 480.0 * k, at.1 + cell.1 as f32 * 480.0 * k);
                let (w, h) = (pm.width(), pm.height());
                // (not in this picture at all)
                if x >= w as f32 || y >= h as f32 || x + 480.0 * k <= 0.0 || y + 480.0 * k <= 0.0 {
                    continue;
                }
                let (Some(mut own), Some(mut m), Some(r)) = (Pixmap::new(w, h), Mask::new(w, h), tiny_skia::Rect::from_xywh(x, y, 480.0 * k, 480.0 * k)) else { continue };
                m.fill_path(&PathBuilder::from_rect(r), FillRule::Winding, true, id);
                let eyes = pose.eyes(&rest(l));
                let mut b = Brush::new(&mut own, k, at.0 / k + from.0, at.1 / k + from.1);
                for e in eyes {
                    match l.theme {
                        // (the small eyes in the chat box have rounder ones than the face itself)
                        0 => {
                            b.fill(crate::acts::pill(e.x - e.w / 2.0, e.y - e.h / 2.0, e.w, e.h, 36.0), l.col, 1.0, id);
                            b.fill(crate::acts::ellipse(e.x, e.y, 19.0, 19.0f32.min(e.h * 0.4)), (0, 0, 0), 1.0, id);
                        }
                        1 => {}
                        _ => b.fill(crate::acts::ellipse(e.x, e.y, e.w / 2.0, e.h / 2.0), l.col, 1.0, Transform::from_rotate_at(e.rot, e.x, e.y)),
                    }
                }
                if l.theme == 1 {
                    b.eyes(*l, eyes, None);
                }
                pm.draw_pixmap(0, 0, own.as_ref(), &Default::default(), id, Some(&m));
            }
        }
    }
}

// --------------------------------------------------------------------------- Catching Yawns ---
// One yawns, it goes from one to the next, and the last tries not to.

/// When each yawns, in turn: the last holds out a while.
fn yawn_at(n: usize, j: usize) -> f32 {
    let gap = if n > 4 { 0.95 } else { 1.1 };
    let first = 0.5 + if j > 0 { 1.2 + (j - 1) as f32 * gap } else { 0.0 };
    if j + 1 == n { first + 0.4 } else { first }
}
fn yawns(c: &Cast, i: usize, t: f32) -> Pose {
    let (n, path) = (c.n(), c.path(false));
    let j = path.iter().position(|x| *x == i).unwrap_or(0);
    let (a, last) = (yawn_at(n, j), yawn_at(n, n - 1));
    let mut p = STILL;
    let doze = last + 1.8 + j as f32 * 0.05;
    let up = hold(t, a, a + 0.55, a + 0.95, a + 1.45);
    let heavy = if j + 1 == n { sm(t, a + 1.0, doze) * 0.9 } else { keys(t, &[(a + 1.0, 0.0), (a + 1.7, 0.52), (doze - 0.6, 0.52), (doze, 0.9)]) };
    let wake = 1.0 - sm(t, last + 2.2, last + 2.7);
    p.y = -40.0 * up + 20.0 * heavy * wake;
    p.happy = 0.9 * up;
    shut(&mut p, 0.62 * up);
    p.size += 0.07 * up;
    p.lid = [heavy * (1.0 - up) * wake; 2];
    asleep(&mut p);
    if j > 0 {
        // a glance at whoever just did
        let (d, was) = (c.towards(i, path[j - 1]), yawn_at(n, j - 1));
        let k = 34.0 * hold(t, was + 0.1, was + 0.55, a - 0.15, a + 0.3);
        look(&mut p, d.0 * k, d.1 * k);
    } else {
        // the first is awake again, and sees the rest of them
        let (d, k) = (c.towards(i, path[1]), 36.0 * hold(t, last + 2.6, last + 3.05, last + 3.4, last + 3.8));
        look(&mut p, d.0 * k, d.1 * k);
    }
    if j + 1 == n {
        // it won't have it: opens them wide and shakes it off, then gives in
        p.size *= 1.0 + 0.1 * hold(t, a - 1.05, a - 0.7, a - 0.1, a + 0.3);
        p.x += 18.0 * ((t - a + 0.8) * 11.0).sin() * bump(t, a - 0.85, a + 0.05);
    }
    p
}
fn yawn_zeds(c: &Cast, t: f32) -> Vec<Prop> {
    let last = yawn_at(c.n(), c.n() - 1);
    let mut l = vec![];
    for (j, who) in c.path(false).into_iter().enumerate() {
        for n in 0..2 {
            zed(&mut l, c, who, n, (t - last - 1.5 - n as f32 * 0.35 - j as f32 * 0.08) / 1.1, 1.0);
        }
    }
    l
}
/// A z on its way up, `k` of the way.
fn zed(l: &mut Vec<Prop>, c: &Cast, who: usize, n: usize, k: f32, a: f32) {
    if k > 0.0 && k < 1.0 {
        let (x, y, n) = (c.cells[who].0 as f32 * 480.0, c.cells[who].1 as f32 * 480.0, (n % 2) as f32);
        l.push(Prop::Zed { at: (x + 362.0 + 56.0 * k, y + 172.0 - 136.0 * k), size: 24.0 + n * 9.0 + 7.0 * k, who, a: (PI * k).sin() * 0.8 * a });
    }
}

// --------------------------------------------------------------------------- Bubble Keep-Up ---
// Everyone nudges a bubble along, a different way every time, until it pops.

const BALL: f32 = 42.0;
/// Someone sends it up again: who, when, where it is, and how much further their nudge has to go to meet it.
#[derive(Clone, Copy)]
struct Hit {
    who: usize,
    t: f32,
    at: (f32, f32),
    lift: f32,
}
/// From one to the next: how long, how far up, and how it wanders on the way.
#[derive(Clone, Copy)]
struct Leg {
    a: (f32, f32),
    b: (f32, f32),
    t: f32,
    long: f32,
    up: f32,
    sway: f32,
    turns: f32,
}
struct Game {
    from: (f32, f32),
    hits: Vec<Hit>,
    legs: Vec<Leg>,
    pop: f32,
}
impl Game {
    fn new(c: &Cast, go: u32) -> Game {
        let (n, mut at) = (c.n(), 0);
        let seed = c.seed.wrapping_add(go.wrapping_mul(7919));
        let mut roll = || {
            at += 1;
            rnd(seed, at)
        };
        // everyone at least once, and some go again: nobody twice running, nor straight up through the one above
        let ok = |a: usize, b: usize| c.cells[a].0 != c.cells[b].0;
        let mut who: Vec<usize> = vec![];
        for _ in 0..200 {
            who = (0..n).collect();
            for _ in 0..1 + (roll() * if n > 3 { 2.0 } else { 3.0 }) as usize {
                who.push(((roll() * n as f32) as usize).min(n - 1));
            }
            for i in (1..who.len()).rev() {
                who.swap(i, ((roll() * (i + 1) as f32) as usize).min(i));
            }
            if who.windows(2).all(|w| ok(w[0], w[1])) {
                break;
            }
        }
        // who it was on its way to when it popped
        let next: Vec<usize> = (0..n).filter(|i| ok(who[who.len() - 1], *i)).collect();
        who.push(next[((roll() * next.len() as f32) as usize).min(next.len() - 1)]);
        let spots: Vec<(f32, f32)> = who.iter().map(|i| {
            let side = if roll() < 0.5 { -EX } else { EX };
            (c.cells[*i].0 as f32 * 480.0 + 240.0 + side + mix(-10.0, 10.0, roll()), c.cells[*i].1 as f32 * 480.0 + EY - RY - BALL + 8.0)
        }).collect();
        let (mut t, mut hits, mut legs) = (mix(0.95, 1.15, roll()), vec![], vec![]);
        for k in 0..who.len() - 1 {
            let (a, b) = (spots[k], spots[k + 1]);
            let far = (b.0 - a.0).abs() / 480.0;
            let low = c.cells[who[k]].1 > 0 && c.cells[who[k + 1]].1 > 0;
            let up = if low { mix(110.0, 190.0, roll()) } else { mix(120.0, 250.0, roll()) + 28.0 * far };
            // (between the rows it goes higher, so that it still leaves one and comes down onto the other)
            let up = up + if (b.1 - a.1).abs() > 240.0 { 110.0 } else { 0.0 };
            let long = 0.5 + up / 860.0 + 0.1 * far;
            hits.push(Hit { who: who[k], t, at: a, lift: 0.0 });
            legs.push(Leg { a, b, t, long, up, sway: mix(-32.0, 32.0, roll()), turns: 1.0 + 0.5 * (roll() * 3.0).floor() });
            t += long;
        }
        let last = legs[legs.len() - 1];
        let (first, low) = (hits[0].at, c.cells[who[0]].1 > 0);
        // it drifts in from above, or for the bottom row from the side
        let side = if low && c.cells[who[0]].0 > 0 || !low && roll() < 0.5 { 1.0 } else { -1.0 };
        let (x, y) = if low { (mix(420.0, 480.0, roll()), mix(80.0, 140.0, roll())) } else { (mix(160.0, 300.0, roll()), mix(220.0, 280.0, roll())) };
        Game { from: (first.0 + side * x, first.1 - y), hits, legs, pop: last.t + last.long * mix(0.42, 0.8, roll()) }
    }
    fn raw(&self, t: f32) -> (f32, f32) {
        let h = self.hits[0];
        if t < h.t {
            let k = cl(t / h.t);
            return (mix(self.from.0, h.at.0, 1.0 - (1.0 - k).powf(1.7)) + 40.0 * (k * 7.0).sin() * (1.0 - k) * k, mix(self.from.1, h.at.1, k));
        }
        let l = self.legs.iter().find(|l| t < l.t + l.long).unwrap_or(&self.legs[self.legs.len() - 1]);
        let k = (t - l.t) / l.long;
        // up quickly, slower and slower, then sinking gently (0.298 is as high as that gets)
        let rise = |q: f32| (1.0 - (-q * k).exp()) / (1.0 - (-q).exp());
        (mix(l.a.0, l.b.0, rise(1.8)) + l.sway * (PI * l.turns * k).sin() * (PI * k).sin(), mix(l.a.1, l.b.1, k) - l.up * (rise(2.6) - k) / 0.298)
    }
    /// Where it is: a bubble has no hard corners in its path, so that's evened out over a tenth of a second.
    fn at(&self, t: f32) -> (f32, f32) {
        let (mut x, mut y, mut s) = (0.0, 0.0, 0.0);
        for j in -8..=8 {
            let (w, q) = ((j as f32 / 18.0 * PI).cos().powi(2), self.raw(t + j as f32 * 0.0085));
            (x, y, s) = (x + q.0 * w, y + q.1 * w, s + w);
        }
        (x / s, y / s)
    }
    /// How much it would float across people's eyes.
    /// (Once it's more than `most` it doesn't matter how much.)
    fn across(&self, c: &Cast, most: f32) -> f32 {
        let mut sum = 0.0;
        for i in 0..(self.pop / 0.04) as usize {
            let (x, y) = self.raw(i as f32 * 0.04);
            sum += c.cells.iter().flat_map(|(cx, cy)| [-EX, EX].map(|s| (*cx as f32 * 480.0 + 240.0 + s, *cy as f32 * 480.0 + EY)))
                .map(|e| (1.0 - ((x - e.0) / (RX + BALL)).hypot((y - e.1) / (RY + BALL - 14.0)) - 0.03).max(0.0)).sum::<f32>();
            if sum > most {
                break;
            }
        }
        sum
    }
}
/// The little push: a dip under it, then up.
fn push(h: &Hit, t: f32) -> f32 {
    17.0 * hill(t, h.t - 0.34, h.t + 0.06) - 40.0 * hill(t, h.t - 0.06, h.t + 0.42) - h.lift * hill(t, h.t - 0.14, h.t + 0.26)
}
/// The game these play. It's worked out once and kept.
fn game(c: &Cast) -> Rc<Game> {
    thread_local!(static LAST: RefCell<Option<(Cast, Rc<Game>)>> = const { RefCell::new(None) });
    if let Some(g) = LAST.with_borrow(|l| l.as_ref().filter(|l| l.0 == *c).map(|l| l.1.clone())) {
        return g;
    }
    // if it would go across somebody's eyes, it throws the dice again
    let mut best: Option<(f32, Game)> = None;
    for go in 0..80 {
        let g = Game::new(c, go);
        let x = g.across(c, best.as_ref().map_or(f32::MAX, |b| b.0));
        if best.as_ref().is_none_or(|b| x < b.0) {
            best = Some((x, g));
        }
        if best.as_ref().is_some_and(|b| b.0 < 1.5) {
            break;
        }
    }
    let mut g = best.map_or_else(|| Game::new(c, 0), |b| b.1);
    // so that eye and bubble really meet: how far apart they'd be at the nearest goes into the nudge
    for i in 0..g.hits.len() {
        for _ in 0..3 {
            let h = g.hits[i];
            let top = c.cells[h.who].1 as f32 * 480.0 + EY - RY - BALL;
            let gap = (0..64).map(|n| h.t - 0.12 + n as f32 * 0.005).map(|t| top + push(&h, t) - g.at(t).1).fold(f32::MAX, f32::min);
            g.hits[i].lift += gap - 1.0;
        }
    }
    let g = Rc::new(g);
    LAST.set(Some((c.clone(), g.clone())));
    g
}
fn bubble(c: &Cast, i: usize, t: f32) -> Pose {
    let (g, d, mut p) = (game(c), i as f32, STILL);
    let (x, y) = g.at((t - 0.07).clamp(0.0, g.pop));
    let on = hold(t, 0.1 + d * 0.06, 0.5 + d * 0.06, g.pop + 0.12, g.pop + 0.55);
    let (mut mine, mut kick) = (0.0f32, 0.0);
    for h in g.hits.iter().filter(|h| h.who == i) {
        mine = mine.max(hold(t, h.t - 0.34, h.t - 0.08, h.t + 0.1, h.t + 0.42));
        kick += push(h, t);
    }
    let on = on * (1.0 - mine);
    let (cx, cy) = (c.cells[i].0 as f32 * 480.0 + 240.0, c.cells[i].1 as f32 * 480.0 + EY);
    look(&mut p, on * 48.0 * ((x - cx) / 340.0).tanh(), on * 40.0 * ((y - cy) / 260.0).tanh());
    p.size += 0.05 * hold(t, g.pop, g.pop + 0.14, g.pop + 0.3, g.pop + 0.55);
    shut(&mut p, 0.94 * arc(t, g.pop + 0.02 + d * 0.02, 0.28));
    p.happy = hold(t, g.pop + 0.45 + d * 0.04, g.pop + 0.72 + d * 0.04, g.pop + 1.15, g.pop + 1.55);
    p.y = kick - 17.0 * hill(t, g.pop + 0.5 + d * 0.05, g.pop + 0.92 + d * 0.05);
    p
}
fn bubble_there(c: &Cast, t: f32) -> Vec<Prop> {
    let g = game(c);
    let (x, y) = g.at(t.min(g.pop));
    if t < g.pop {
        let q = 1.0 + 0.035 * (t * 7.0).sin();
        let press = 0.09 * g.hits.iter().map(|h| hill(t, h.t - 0.08, h.t + 0.14)).fold(0.0, f32::max);
        return vec![Prop::Bubble { at: (x, y), r: BALL, turn: 11.5 * (t * 2.1).sin(), wide: (q * (1.0 + press), (2.0 - q) * (1.0 - press)), a: cl(t / 0.35) }];
    }
    burst(10, (t - g.pop) / 0.42, |k, out, n| {
        let (s, c) = (n as f32 * TAU / 10.0 + 0.3).sin_cos();
        Prop::Dot { at: (x + c * (38.0 + 60.0 * out), y + s * (38.0 + 60.0 * out) + 28.0 * k * k), r: 6.0 * (1.0 - k * 0.5), who: None, a: 1.0 - k }
    })
}
/// Drops flying apart, `k` of the way: quickly, then slower.
fn burst(n: usize, k: f32, f: impl Fn(f32, f32, usize) -> Prop) -> Vec<Prop> {
    if (0.0..1.0).contains(&k) { (0..n).map(|i| f(k, 1.0 - (1.0 - k).powi(3), i)).collect() } else { vec![] }
}

// ------------------------------------------------------------------------------- Pass It On ---
// A whisper goes round (or along, if they're in a line), then they all giggle.

/// When each tells the next, and how many do: the last tells the first if they're side by side.
fn tell_at(n: usize, k: usize) -> f32 {
    0.7 + k as f32 * if n > 4 { 1.1 } else { 1.3 }
}
fn tells(c: &Cast, path: &[usize]) -> usize {
    let w = c.way(path[path.len() - 1], path[0]);
    path.len() - usize::from(w.0.abs() + w.1.abs() != 1.0)
}
fn laugh_at(c: &Cast, path: &[usize]) -> f32 {
    tell_at(path.len(), tells(c, path) - 1) + 1.5
}
fn pass(c: &Cast, i: usize, t: f32) -> Pose {
    let path = c.path(true);
    let (n, m) = (path.len(), tells(c, &path));
    let j = path.iter().position(|x| *x == i).unwrap_or(0);
    let mut p = STILL;
    if j < m {
        let (a, d) = (tell_at(n, j), c.towards(i, path[(j + 1) % n]));
        let k = hold(t, a - 0.25, a + 0.2, a + 0.85, a + 1.25);
        look(&mut p, d.0 * 48.0 * k, d.1 * 40.0 * k);
        p.lid = [0.34 * k; 2];
    }
    let from = (j + n - 1) % n;
    if from < m {
        let (got, d) = (tell_at(n, from) + 0.75, c.towards(i, path[from]));
        let k = hold(t, got - 0.65, got - 0.2, got + 0.35, got + 0.65);
        look(&mut p, d.0 * 40.0 * k, d.1 * 34.0 * k);
        // the last to hear is the most surprised
        let wow = hold(t, got, got + 0.22, got + 0.55, got + 0.9);
        p.size += if from + 1 == m { 0.1 } else { 0.04 } * wow;
        p.mood = (wow > 0.4).then_some(Mood::Wow);
    }
    // they look at each other and giggle
    let at = laugh_at(c, &path);
    let mid = |f: fn(&(i32, i32)) -> i32| {
        let l = c.cells.iter().map(f);
        ((l.clone().max().unwrap_or(0) + l.min().unwrap_or(0) - 2 * f(&c.cells[i])) as f32).clamp(-1.0, 1.0)
    };
    let k = hold(t, at, at + 0.45, at + 1.45, at + 1.95);
    look(&mut p, 34.0 * k * mid(|x| x.0), 30.0 * k * mid(|x| x.1));
    p.happy = k;
    p.y += 10.0 * ((t - at - 0.4) * 15.0 - j as f32 * 0.5).sin() * bump(t, at + 0.35, at + 1.55);
    p
}
fn whispers(c: &Cast, t: f32) -> Vec<Prop> {
    let path = c.path(true);
    let mut l = vec![];
    for j in 0..tells(c, &path) {
        let (who, next) = (path[j], path[(j + 1) % path.len()]);
        let ((x, y), d) = (c.cells[who], c.way(who, next));
        for n in 0..3 {
            let k = (t - tell_at(path.len(), j) - 0.12 - n as f32 * 0.14) / 0.55;
            if k > 0.0 && k < 1.0 {
                let u = mix(0.3, 0.7, ease(k));
                l.push(Prop::Dot { at: ((x as f32 + d.0 * u) * 480.0 + 240.0, (y as f32 + d.1 * u) * 480.0 + EY), r: 12.0 - 2.0 * n as f32, who: Some(who), a: (PI * k).sin() * 0.85 });
            }
        }
    }
    l
}

// ----------------------------------------------------------------------------- Mexican Wave ---
// Up they go one after another, along the row and back; one above another go up together.

struct Wave {
    /// how many go in turn, and whether it's columns that do
    n: i32,
    across: bool,
    /// from the far end first
    back: bool,
}
const NEXT: f32 = 0.17;
const FIRST: f32 = 0.72;
impl Wave {
    fn of(c: &Cast) -> Wave {
        let n = c.cells.iter().map(|x| x.0).max().unwrap_or(0) + 1;
        Wave { n: n.max(2), across: n > 1, back: c.chance(1) < 0.5 }
    }
    /// When it turns round.
    fn turn(&self) -> f32 {
        FIRST + (self.n - 1) as f32 * NEXT + 0.6
    }
    fn len(&self) -> f32 {
        self.turn() + (self.n - 1) as f32 * NEXT + 1.6
    }
    /// How far along it is, as one smooth number.
    fn front(&self, t: f32) -> f32 {
        let last = (self.n - 1) as f32;
        (-4..=4).map(|j| t + j as f32 * 0.03).map(|u| if u < self.turn() { ((u - FIRST) / NEXT).clamp(0.0, last) } else { (last - (u - self.turn()) / NEXT).max(0.0) }).sum::<f32>() / 9.0
    }
}
fn wave(c: &Cast, i: usize, t: f32) -> Pose {
    let (w, mut p) = (Wave::of(c), STILL);
    let len = w.len();
    let at = if w.across { c.cells[i].0 } else { c.cells[i].1 };
    let at = if w.back { w.n - 1 - at } else { at } as f32;
    let d = 36.0 * ((w.front(t) - at) / 1.1).tanh() * hold(t, 0.15, 0.45, len - 0.9, len - 0.45) * if w.back { -1.0 } else { 1.0 };
    look(&mut p, if w.across { d } else { 0.0 }, if w.across { 0.0 } else { d });
    let (mut up, mut dip) = (0.0f32, 0.0);
    p.happy = hold(t, len - 1.05, len - 0.8, len - 0.55, len - 0.12);
    for k in [FIRST + at * NEXT, w.turn() + ((w.n - 1) as f32 - at) * NEXT] {
        up = up.max(hill(t, k - 0.34, k + 0.4));
        dip += hill(t, k - 0.5, k - 0.14);
        p.happy = p.happy.max(hold(t, k - 0.3, k - 0.04, k + 0.2, k + 0.46));
    }
    p.y = -84.0 * up + 10.0 * dip - 15.0 * hill(t, len - 1.02, len - 0.62);
    p
}

// -------------------------------------------------------------------------- Staring Contest ---
// Who blinks first? With more than two, one after another is out, and the last two have a final.

/// How much longer it takes with more than two, and when each of those is out.
fn drop_outs(n: usize) -> f32 {
    n.saturating_sub(2) as f32 * 0.85
}
fn out_at(j: usize) -> f32 {
    2.5 + j as f32 * 0.85
}
/// In the order they go: the last two are side by side, if any are.
fn starers(c: &Cast) -> Vec<usize> {
    let n = c.n();
    let pairs: Vec<(usize, usize)> = (0..n).flat_map(|a| c.beside(a).filter(move |b| *b > a).map(move |b| (a, b))).collect();
    let (a, b) = if pairs.is_empty() { (0, 1) } else { c.one_of(2, &pairs) };
    let mut l: Vec<usize> = (0..n).filter(|i| *i != a && *i != b).collect();
    l.sort_by(|x, y| c.chance(10 + *x as u32).total_cmp(&c.chance(10 + *y as u32)));
    l.extend([a, b]);
    l
}
fn stare(c: &Cast, i: usize, t: f32) -> Pose {
    let (n, l) = (c.n(), starers(c));
    let (a, b, more) = (l[n - 2], l[n - 1], drop_outs(n));
    match l.iter().position(|x| *x == i) {
        Some(j) if j + 2 < n => blinks_early(c, i, t, out_at(j), (a, b), 4.9 + more),
        _ => duel(c, i, if i == a { b } else { a }, i == a, holding(t, more)),
    }
}
/// The final's own time: it stands still for `more` seconds while the others go, slowing down and picking up again gently.
fn holding(t: f32, more: f32) -> f32 {
    const FROM: f32 = 2.1;
    const EASE: f32 = 0.6;
    if more < EASE {
        return t;
    }
    let slow = |x: f32| x - x * x / (2.0 * EASE);
    let (x, on) = (t - FROM, FROM + EASE + more - t);
    if x <= 0.0 {
        t
    } else if on <= 0.0 {
        t - more
    } else {
        FROM + slow(x.min(EASE)) + EASE / 2.0 - slow(on.min(EASE))
    }
}
/// It stares at the nearest one, has to blink at `at`, sulks for a moment and watches the last two, `end` being when that's
/// decided.
fn blinks_early(c: &Cast, i: usize, t: f32, at: f32, (a, b): (usize, usize), end: f32) -> Pose {
    let mut p = STILL;
    let far = |v: usize| { let w = c.way(i, v); w.0.hypot(w.1) };
    let near = (0..c.n()).filter(|x| *x != i).min_by(|x, y| far(*x).total_cmp(&far(*y))).unwrap_or(0);
    let d = c.towards(i, near);
    // (between the two of them)
    let (x, y) = (c.way(i, a), c.way(i, b));
    let m = ((x.0 + y.0) / 2.0, (x.1 + y.1) / 2.0);
    let k = m.0.hypot(m.1).max(1.0);
    let hard = hold(t, at - 1.0, at - 0.3, at, at + 0.15);
    p.x = 3.2 * hard * ((t - at) * 17.0).sin();
    p.size += 0.09 * hard;
    shut(&mut p, 0.95 * bump(t, at, at + 0.5));
    let sulk = hold(t, at + 0.45, at + 0.8, at + 1.15, at + 1.6);
    p.lid = [0.3 * hold(t, 1.0, 1.6, at, at + 0.2) + 0.42 * sulk; 2];
    let stare = hold(t, 0.4, 1.05, at + 0.1, at + 0.5);
    let watch = hold(t, at + 1.2, at + 1.7, end + 1.6, end + 2.2);
    look(&mut p, d.0 * 46.0 * stare + m.0 / k * 50.0 * watch, d.1 * 38.0 * stare + m.1 / k * 42.0 * watch + 14.0 * sulk);
    p.happy = hold(t, end, end + 0.4, end + 1.5, end + 2.0);
    let e = end + 0.2 + i as f32 * 0.05;
    p.y = 22.0 * sulk - 14.0 * bump(t, e, e + 0.6);
    p
}
/// The two that are left.
fn duel(c: &Cast, i: usize, other: usize, first: bool, t: f32) -> Pose {
    let (d, mut p) = (c.towards(i, other), STILL);
    let loses = (c.chance(1) < 0.5) == first;
    let e = if loses { 0.0 } else { 0.95 };
    let near = hold(t, 1.3, 3.4, 4.55, 5.2);
    let mut to = 36.0 * hold(t, 0.4, 1.05, 4.75 + e, 5.35 + e) + 26.0 * near;
    let mut lid = 0.3 * hold(t, 1.0, 1.6, 4.4, 4.8);
    if loses {
        // it struggles, holds on, and blinks
        let hard = hold(t, 2.5, 3.7, 4.35, 4.6);
        p.x = 3.2 * hard * ((t - 2.5) * 17.0).sin();
        p.size += 0.09 * hard;
        shut(&mut p, 0.3 * bump(t, 2.5, 3.3) + 0.45 * bump(t, 3.2, 3.95) + 0.95 * bump(t, 4.3, 4.85));
        // a sulk, then a smile after all
        let sulk = hold(t, 4.8, 5.3, 5.95, 6.4);
        to += 28.0 * (hold(t, 6.0, 6.45, 6.8, 7.3) - sulk);
        p.y = 22.0 * sulk;
        lid += 0.42 * sulk;
        p.happy = hold(t, 6.25, 6.6, 6.8, 7.25);
    } else {
        // steady as a rock, then very pleased
        p.size += 0.07 * near;
        p.happy = hold(t, 4.95, 5.35, 6.6, 7.1);
        p.y = -16.0 * (bump(t, 5.15, 5.75) + bump(t, 5.65, 6.25));
    }
    p.lid = [lid; 2];
    look(&mut p, d.0 * to, d.1 * to * 0.8);
    p
}

// ---------------------------------------------------------------------------- Hide And Seek ---
// The lead counts. The rest go out of sight past an outside wall (in the chat box: down behind their names), but one goes and
// hides at a neighbour's place. Four in a square have a version of their own.

/// Out of sight past the wall, and with one eye round it.
const GONE: f32 = 465.0;
const PEEP: f32 = 262.0;
/// Next door, above or below, and the one across.
fn hiders(c: &Cast) -> [usize; 3] {
    let at = c.cells[c.lead.min(3)];
    [(1 - at.0, at.1), (at.0, 1 - at.1), (1 - at.0, 1 - at.1)].map(|x| c.cells.iter().position(|y| *y == x).unwrap_or(0))
}
fn in_square(c: &Cast) -> bool {
    c.shelf.is_none() && c.n() == 4 && c.cells.iter().all(|x| x.0 < 2 && x.1 < 2)
}
/// For any number, in any shape: who goes where, and where the one that counts looks.
struct Hunt {
    /// which way each goes out of sight
    way: Vec<(f32, f32)>,
    /// the one that hides at another's place, and whose that is
    swap: Option<(usize, usize)>,
    /// whose places are looked at, in turn: there's nobody till the last
    looks: Vec<usize>,
    /// how long each of those takes, and how much longer than two of them it all is
    each: f32,
    more: f32,
}
impl Hunt {
    fn new(c: &Cast) -> Hunt {
        let (n, lead) = (c.n(), c.lead.min(c.n() - 1));
        let far = |i: usize| { let w = c.way(lead, i); w.0.hypot(w.1) };
        // the one that's furthest off has most time to get there
        let swap = (0..n).filter(|i| *i != lead).flat_map(|i| c.beside(i).filter(|h| *h != lead).map(move |h| (i, h))).min_by(|a, b| far(b.0).total_cmp(&far(a.0)));
        let way = (0..n).map(|i| {
            let ((x, y), side) = (c.cells[i], c.way(lead, i).0);
            let end = side != 0.0 && !c.cells.iter().any(|o| o.1 == y && (o.0 - x) as f32 * side > 0.0);
            // past the end of its row, or over the wall below or above. (Not through the one that's coming to its place)
            if c.shelf.is_none() && end && swap.is_none_or(|s| s.1 != i) {
                (side.signum(), 0.0)
            } else if c.shelf.is_some() || !c.cells.contains(&(x, y + 1)) {
                (0.0, 1.0)
            } else {
                (0.0, -1.0)
            }
        }).collect();
        let mut looks: Vec<usize> = (0..n).filter(|i| *i != lead && swap.is_none_or(|s| s.0 != *i && s.1 != *i)).collect();
        looks.truncate(3);
        if let Some(s) = swap {
            looks.push(s.1);
        }
        let each = if n > 4 { 0.75 } else { 0.95 };
        Hunt { way, swap, more: looks.len().saturating_sub(2) as f32 * each, looks, each }
    }
}
fn hide(c: &Cast, i: usize, t: f32) -> Pose {
    if in_square(c) {
        return hide_four(c, i, t);
    }
    let (h, lead, mut p) = (Hunt::new(c), c.lead.min(c.n() - 1), STILL);
    // (`u`: from when it finds them, whatever came before)
    let (more, u) = (h.more, t - h.more);
    let n = if i == lead {
        let count = hold(t, 0.35, 0.75, 2.75, 3.1);
        shut(&mut p, 0.94 * count);
        p.y = 10.0 * count;
        for (n, w) in h.looks.iter().enumerate() {
            let (a, d) = (3.0 + n as f32 * h.each, c.towards(lead, *w));
            let (b, e) = if n + 1 == h.looks.len() { (6.1 + more, 6.6 + more) } else { (a + h.each - 0.05, a + h.each + 0.4) };
            let k = hold(t, a, a + 0.45, b, e);
            look(&mut p, d.0 * 50.0 * k, d.1 * 42.0 * k);
        }
        p.size += 0.14 * hold(u, 4.4, 4.65, 4.95, 5.35);
        p.happy = hold(u, 5.05, 5.45, 7.2, 7.7);
        0.0
    } else if let Some((_, to)) = h.swap.filter(|s| s.0 == i) {
        // caught, it looks up or down, then off to one side, all innocence
        let (side, down) = (c.way(i, to).0, c.way(i, lead).1);
        p.x = side * (480.0 * hold(t, 1.35, 2.45, 5.45 + more, 6.45 + more) - 34.0 * hold(u, 4.75, 5.15, 5.5, 6.1));
        p.y = down * 30.0 * hold(u, 4.2, 4.6, 4.8, 5.15);
        p.happy = hold(u, 6.5, 6.9, 7.2, 7.7);
        1.0
    } else {
        let (d, host, n) = (h.way[i], h.swap.is_some_and(|s| s.1 == i), (i % 4) as f32);
        // (a face looks about a little on its own, too)
        const SPARE: f32 = 60.0;
        // the furthest it goes: all of it out of sight, and with its top half back
        let (gone, peep) = match d {
            _ if c.shelf.is_some() => (250.0, 135.0),
            (0.0, y) if y > 0.0 => (480.0 - EY + RY + SPARE, 480.0 - EY - 6.0),
            (0.0, _) => (EY + RY + SPARE, EY - 6.0),
            _ => (GONE, PEEP),
        };
        // (whose place is taken goes first and comes back last: on the shelf only once there's room again)
        let (go, late) = if host { (0.9, 0.25) } else { (0.95 + (i % 3) as f32 * 0.12, n * 0.05) };
        let k = if host && c.shelf.is_some() {
            keys(t, &[(go - 0.15, 0.0), (go + 0.65, gone), (6.12 + more, gone), (6.85 + more, 0.0)])
        } else {
            keys(t, &[(go, 0.0), (go + 0.9, gone), (4.65 + more + late, gone), (5.2 + more + late, peep), (5.85 + more + late, peep), (6.55 + more + late, 0.0)])
        };
        (p.x, p.y) = (d.0 * k, d.1 * k);
        p.happy = hold(u, 5.5, 6.0, 7.2, 7.7);
        1.0 + n
    };
    p.y += 8.0 * ((u - 6.6) * 13.0 - n * 0.6).sin() * bump(u, 6.55, 7.6);
    p
}
/// Next door goes past the outside wall, and so does the one above or below; the one across hides at that one's place.
fn hide_four(c: &Cast, i: usize, t: f32) -> Pose {
    let (lead, [beside, below, across], mut p) = (c.lead.min(3), hiders(c), STILL);
    let (side, down) = c.way(lead, across);
    let giggle = |n: f32| hold(t, 6.45 + n * 0.05, 6.85 + n * 0.05, 7.2, 7.7);
    let n = if i == lead {
        let count = hold(t, 0.35, 0.75, 2.75, 3.1);
        shut(&mut p, 0.94 * count);
        p.y = 10.0 * count;
        // nobody next door... and that's not who should be there
        look(&mut p, side * 50.0 * hold(t, 3.0, 3.5, 3.9, 4.35), down * 42.0 * hold(t, 3.95, 4.45, 6.1, 6.6));
        p.size += 0.14 * hold(t, 4.4, 4.65, 4.95, 5.35);
        p.happy = hold(t, 5.05, 5.45, 7.2, 7.7);
        0.0
    } else if i == beside {
        p.x = side * (keys(t, &[(1.0, 0.0), (1.9, GONE), (4.7, GONE), (5.3, PEEP), (5.7, PEEP), (6.45, 0.0)]) - 24.0 * hold(t, 0.6, 0.9, 1.0, 1.3));
        p.happy = hold(t, 5.5, 6.0, 7.2, 7.7);
        1.0
    } else if i == below {
        p.x = -side * (keys(t, &[(0.9, 0.0), (1.75, GONE), (4.8, GONE), (5.35, PEEP), (6.05, PEEP), (6.75, 0.0)]) - 16.0 * hold(t, 0.5, 0.8, 0.9, 1.2));
        p.happy = giggle(2.0);
        3.0
    } else {
        debug_assert_eq!(i, across);
        // caught, it looks up, then off to one side, all innocence
        p.x = side * (34.0 * hold(t, 4.75, 5.15, 5.5, 6.1) - 480.0 * hold(t, 1.35, 2.45, 5.45, 6.45));
        p.y = -down * 30.0 * hold(t, 4.2, 4.6, 4.8, 5.15);
        p.happy = giggle(1.0);
        2.0
    };
    p.y += 8.0 * ((t - 6.6) * 13.0 - n * 0.6).sin() * bump(t, 6.55, 7.6);
    p
}
fn hiding(c: &Cast, t: f32) -> Vec<Prop> {
    let (who, there) = if in_square(c) {
        let [_, below, across] = hiders(c);
        (across, below)
    } else {
        let Some(s) = Hunt::new(c).swap else { return vec![] };
        s
    };
    let pose = hide(c, who, t);
    // (until it's by the wall there's nothing of it next door)
    if pose.x.abs() < 40.0 {
        return vec![];
    }
    let from = c.cells[who];
    vec![Prop::Eyes { who, from: (from.0 as f32 * 480.0, from.1 as f32 * 480.0), pose, cell: c.cells[there] }]
}

// ------------------------------------------------------------------------------ Nodding Off ---
// One drops off, and the one next door knocks on the wall with its eyes.

/// The knocks: when, and how hard.
const TAPS: [(f32, f32); 3] = [(2.95, 0.8), (3.3, 0.8), (3.72, 1.15)];
/// The one that drops off, at the end of a row, and the one that wakes it.
pub fn nappers(c: &Cast) -> (usize, usize) {
    let l: Vec<_> = (0..c.n()).filter(|i| c.beside(*i).count() == 1).filter_map(|i| Some((i, c.beside(i).next()?))).collect();
    c.one_of(1, &l)
}
fn jolt(t: f32) -> f32 {
    TAPS.iter().filter(|h| t > h.0).map(|h| h.1 * ((t - h.0) * TAU * 6.0).sin() * (-(t - h.0) * 15.0).exp()).sum::<f32>() * (1.0 - sm(t, 4.1, 4.5))
}
fn nod(c: &Cast, i: usize, t: f32) -> Pose {
    let ((s, m), mut p) = (nappers(c), STILL);
    let blink = |a: f32, b: f32| 0.94 * arc(t, a, b - a);
    if i == s {
        let to = c.way(s, m).0;
        let breath = hold(t, 1.95, 2.4, 2.95, 3.72);
        p.lid = [keys(t, &[(0.15, 0.0), (0.75, 0.55), (0.82, 0.55), (1.05, 0.1), (1.2, 0.1), (2.0, 0.9), (2.97, 0.9), (3.1, 0.76), (3.3, 0.9), (3.32, 0.9), (3.48, 0.7), (3.68, 0.85), (3.74, 0.85), (3.96, 0.0)]); 2];
        asleep(&mut p);
        let shy = hold(t, 4.75, 5.05, 5.45, 5.85);
        p.y = keys(t, &[(0.15, 0.0), (0.75, 19.0), (0.82, 19.0), (1.05, -4.0), (1.2, -4.0), (2.0, 44.0), (3.74, 44.0), (3.98, -17.0), (4.3, 0.0)]) + 4.2 * ((t - 1.95) * 3.3).sin() * breath + 17.0 * shy;
        roll(&mut p, to * (3.4 * shy - 5.7 * hold(t, 1.2, 2.05, 3.74, 3.95)));
        p.size += 0.13 * hold(t, 3.74, 3.92, 4.15, 4.45);
        shut(&mut p, blink(4.2, 4.42) + blink(4.95, 5.2));
        look(&mut p, to * 46.0 * hold(t, 4.38, 4.68, 5.5, 5.95), 0.0);
        p.happy = shy;
    } else if i == m {
        let to = c.way(m, s).0;
        let (mut out, mut hit) = (0.0f32, 0.0f32);
        for (at, _) in TAPS {
            let d = t - at;
            if d > -0.15 && d <= 0.0 {
                // it's stopped short, by the wall
                out = out.max(ease((d + 0.15) / 0.15 * 0.62) / ease(0.62));
            } else if d > 0.0 {
                out = out.max(1.0 - ease((d - 0.02) / 0.22));
                hit = hit.max((d / 0.02).min(1.0) * (-d * 14.0).exp());
            }
        }
        // it notices, sidles over, and taps on the wall with both eyes
        // (on the shelf there's no wall: it goes all the way over)
        let (off, back, reach) = c.shelf.map_or((2.5, 4.2, 240.0 - EX - RX), |r| (2.1, 4.45, r));
        let near = hold(t, off, 2.78, 3.82, back);
        p.x = to * near * mix(reach - 62.0, reach, out);
        look(&mut p, to * (38.0 * hold(t, 2.0, 2.35, 2.55, 2.8) + 42.0 * hold(t, 3.95, 4.25, 5.35, 5.85)), 0.0);
        roll(&mut p, to * near * (4.0 + 5.2 * out));
        p.wide -= 0.12 * hit;
        p.tall += 0.05 * hit;
        p.size += 0.06 * hold(t, 2.05, 2.3, 2.5, 2.8);
        shut(&mut p, blink(1.35, 1.58));
        p.happy = hold(t, 4.55, 4.85, 5.35, 5.75);
        p.y = -12.0 * hill(t, 4.55, 5.0);
    } else {
        // the rest look on
        let (d, e) = (c.towards(i, s), i as f32 * 0.04);
        let k = 46.0 * hold(t, 2.6 + e, 2.95 + e, 5.4, 5.95);
        look(&mut p, d.0 * k, d.1 * k * 0.8);
        p.size += 0.07 * hold(t, 3.75, 3.95, 4.15, 4.45);
        shut(&mut p, blink(2.55 + e, 2.78 + e));
        p.happy = hold(t, 4.7 + e, 5.0 + e, 5.4, 5.8);
    }
    p
}
fn nod_zeds(c: &Cast, t: f32) -> Vec<Prop> {
    let mut l = vec![];
    for n in 0..4 {
        zed(&mut l, c, nappers(c).0, n, (t - 1.85 - n as f32 * 0.36) / 1.05, 1.0 - sm(t, 3.7, 3.85));
    }
    l
}

// ------------------------------------------------------------------------------- Big Sneeze ---
// It builds, the others lean away, and it blows along the line.

const ACHOO: f32 = 3.0;
/// Who sneezes, and which way: at the most of them, along the row if it can be.
pub fn sneezer(c: &Cast) -> (usize, (f32, f32)) {
    let who = ((c.chance(1) * c.n() as f32) as usize).min(c.n() - 1);
    let ahead = |d: &(f32, f32)| (0..c.n()).filter(|i| *i != who).filter(|i| c.way(who, *i) == *d).count() * 10 + (0..c.n()).filter(|i| c.way(who, *i).0 * d.0 + c.way(who, *i).1 * d.1 > 0.0).count();
    let ways = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
    (who, ways.into_iter().rev().max_by_key(|d| ahead(d) + usize::from(d.1 == 0.0 && ahead(d) >= 10) * 10).unwrap_or(ways[0]))
}
fn sneeze(c: &Cast, i: usize, t: f32) -> Pose {
    let ((who, to), mut p, a) = (sneezer(c), STILL, ACHOO);
    let late = if i == who { 0.35 } else { 0.0 };
    if i == who {
        // ah... ah... ah...
        let up = keys(t, &[(0.5, 0.0), (0.95, 0.35), (1.1, 0.3), (1.55, 0.65), (1.7, 0.6), (2.25, 1.0), (a - 0.18, 1.0), (a + 0.02, 0.0)]);
        let down = hold(t, a - 0.16, a + 0.06, a + 0.3, a + 0.85);
        let shy = hold(t, a + 0.6, a + 1.05, a + 1.9, a + 2.3);
        p.y = -50.0 * up + 44.0 * down + 18.0 * shy;
        p.lid = [0.42 * up + 0.4 * shy; 2];
        p.size += 0.06 * up;
        shut(&mut p, 0.28 * up + 0.92 * down);
        look(&mut p, to.0 * 20.0 * down + keys(t, &[(a + 0.75, 0.0), (a + 1.15, -26.0), (a + 1.3, -26.0), (a + 1.8, 26.0), (a + 1.95, 26.0), (a + 2.4, 0.0)]), 0.0);
    } else {
        let (w, d) = (c.way(who, i), c.towards(who, i));
        let far = w.0.abs().max(w.1.abs()) - 1.0;
        let off = far.min(2.0) * 0.2;
        let see = hold(t, 0.9 + off, 1.4 + off, 1.8, 2.3);
        let away = hold(t, 1.9, 2.6, a, a + 0.3);
        let hit = a + 0.05 + far * 0.13;
        // those behind it only feel a bit of it
        let hard = if d.0 * to.0 + d.1 * to.1 > 0.3 { (1.0 - far * 0.3).max(0.35) } else { 0.55 };
        let blow = hard * keys(t, &[(hit, 0.0), (hit + 0.24, 1.0), (hit + 0.4, 1.0), (hit + 1.0, -0.1), (hit + 1.45, 0.0)]);
        let back = hold(t, a + 1.1, a + 1.6, a + 2.6, a + 3.2);
        let k = if far > 0.0 { 14.0 } else { 34.0 } * away - 34.0 * see - 36.0 * back;
        look(&mut p, d.0 * k, d.1 * k);
        (p.x, p.y) = (d.0 * 60.0 * blow, d.1 * 50.0 * blow - 10.0 * blow);
        roll(&mut p, d.0 * (2.9 * away + 17.0 * blow));
        p.size += 0.1 * away;
        shut(&mut p, 0.72 * blow.max(0.0));
    }
    p.happy = hold(t, a + 1.65 + late, a + 2.05 + late, a + 2.65, a + 3.1);
    let e = late * 0.5 + i as f32 * 0.05;
    p.y -= 12.0 * bump(t, a + 1.95 + e, a + 2.6 + e);
    p
}
fn puff(c: &Cast, t: f32) -> Vec<Prop> {
    let (who, to) = sneezer(c);
    let (x, y) = (c.cells[who].0 as f32 * 480.0 + 240.0, c.cells[who].1 as f32 * 480.0 + 264.0);
    (0..9).flat_map(|n| {
        burst(1, (t - ACHOO - (n % 3) as f32 * 0.04) / (0.75 + (n % 4) as f32 * 0.1), move |k, out, _| {
            let (s, c) = ((n as f32 - 4.0) * 0.13).sin_cos();
            let (along, off) = (132.0 + c * (300.0 + (n * 106 % 220) as f32) * out, s * 300.0 * out);
            Prop::Dot { at: (x + to.0 * along - to.1 * off, y + to.1 * along + to.0 * off), r: 6.4 + (n % 3) as f32 * 1.8, who: None, a: (k * 8.0).min(1.0) * (1.0 - k).powf(1.3) * 0.8 }
        })
    }).collect()
}

// --------------------------------------------------------------------------------- Copycat ---
// One looks up and winks, the next copies it, and the last gets it all wrong.

/// When each has its go.
fn copy_at(n: usize, j: usize) -> f32 {
    match j {
        0 => 0.9,
        _ if j + 1 == n => copy_at(n, j - 1) + if n == 2 { 1.4 } else { 1.1 },
        1 => 2.45,
        _ => 2.45 + (j - 1) as f32 * 1.3,
    }
}
fn copycat(c: &Cast, i: usize, t: f32) -> Pose {
    let path = c.path(false);
    let j = path.iter().position(|x| *x == i).unwrap_or(0);
    let (n, a, mut p) = (path.len(), copy_at(path.len(), j), STILL);
    let end = copy_at(n, n - 1) + 0.45;
    let blink = 0.94 * arc(t, end + 1.9 + j as f32 * 0.05, 0.26);
    let mut glance = |to: usize, k: f32| {
        let d = c.towards(i, to);
        look(&mut p, d.0 * 62.0 * k, d.1 * 44.0 * k);
    };
    if j > 0 {
        glance(path[j - 1], hold(t, a - 1.7, a - 1.2, a - 0.5, a - 0.05));
    }
    if j + 1 == n {
        // down instead of up, and both of them shut; then a sheepish smile
        glance(path[j - 1], 0.3 * hold(t, end + 0.3, end + 0.7, end + 1.4, end + 1.9));
        p.look.1 += 0.75 * arc(t, a, 0.8) + 0.45 * hold(t, end + 0.3, end + 0.7, end + 1.4, end + 1.9);
        p.size += 0.1 * arc(t, a, 0.8);
        shut(&mut p, 0.93 * arc(t, a + 0.25, 0.6));
        p.happy = keys(t, &[(end + 0.8, 0.0), (end + 1.2, 0.8), (end + 1.6, 0.8), (end + 2.1, 0.0)]);
    } else {
        if j == 0 {
            glance(path[1], 0.9 * hold(t, 0.4, 0.9, 1.3, 1.7));
        }
        // it looks on to the next, to see what it makes of it
        let (to, from) = if j == 0 { (0.6, copy_at(n, 1) - 0.45) } else { (0.3, a + 0.55) };
        glance(path[j + 1], keys(t, &[(from, 0.0), (from + 0.4, 1.0), (end + 0.05, 1.0), (end + 0.4, to), (end + 1.6, to), (end + 2.1, 0.0)]));
        let laugh = hold(t, end, end + 0.35, end + 1.5, end + 2.0);
        p.look.1 += 0.18 * laugh * ((t - j as f32 * 0.12) * 13.0).sin() - 0.75 * arc(t, a, 0.8);
        p.happy = laugh;
        p.open[1] = 1.0 - 0.93 * arc(t, a + 0.25, 0.6);
    }
    shut(&mut p, blink);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::face::{Face, Theme};

    /// Every way they can be joined: the bottom row full, any of them on top. With 7 and 8, some of them.
    fn layouts() -> Vec<Vec<(i32, i32)>> {
        let (mut l, mut big) = (vec![], 0);
        for cols in 1..=8i32 {
            for top in 0..1u32 << cols {
                let mut c: Vec<_> = (0..cols).filter(|x| top >> x & 1 == 1).map(|x| (x, 0)).collect();
                c.extend((0..cols).map(|x| (x, i32::from(top > 0))));
                if (7..=8).contains(&c.len()) {
                    big += 1;
                }
                if (2..=6).contains(&c.len()) || (7..=8).contains(&c.len()) && (big % 9 == 1 || cols > 6 || cols == 4) {
                    l.push(c);
                }
            }
        }
        l
    }
    fn kinds() -> Vec<Kind> {
        BUILT.iter().map(|n| (Part::Idle, *n)).chain([COPYCAT]).collect()
    }
    fn numbers(p: &Pose) -> [(f32, f32); 15] {
        // each with the most it may change in a sixtieth of a second
        [(p.x, 24.0), (p.y, 18.0), (p.look.0, 0.165), (p.look.1, 0.165), (p.open[0], 0.33), (p.open[1], 0.33), (p.lid[0], 0.2), (p.lid[1], 0.2), (p.happy, 0.16), (p.size, 0.04),
            (p.wide, 0.11), (p.tall, 0.06), (p.tilt, 3.0), (p.turn, 0.01), (p.gap, 0.02)]
    }
    #[test]
    fn grp_idle_smooth() {
        let mut played = [0; 9];
        for cells in layouts() {
            for seed in 0..if cells.len() > 6 { 4u32 } else { 7 } {
                let c = Cast { lead: (seed as usize * 3 + 1) % cells.len(), cells: cells.clone(), seed: seed * 977 + 5, shelf: None };
                for (n, k) in kinds().into_iter().enumerate().filter(|(_, k)| fits(*k, &c)) {
                    played[n] += 1;
                    let end = length(k, &c);
                    assert!((3.0..16.0).contains(&end), "{k:?} {cells:?} takes {end}");
                    for i in 0..c.n() {
                        assert!(pose(k, &c, i, 0.0).resting() && pose(k, &c, i, 0.017).resting() && pose(k, &c, i, end - 0.017).resting(), "{k:?} {i} {:?}", pose(k, &c, i, end - 0.017));
                        let mut was = STILL;
                        for f in 0..=(end * 60.0) as usize + 2 {
                            let t = f as f32 / 60.0;
                            let p = pose(k, &c, i, t);
                            for (m, (a, b)) in numbers(&p).into_iter().zip(numbers(&was)).enumerate() {
                                assert!(a.0.is_finite() && (a.0 - b.0).abs() <= a.1, "{k:?} {cells:?} {seed}: {i}'s number {m} goes from {} to {} at {t}", b.0, a.0);
                            }
                            assert!(p.look.0.hypot(p.look.1) < 1.35 && p.open.iter().chain(&p.lid).all(|v| (0.0..=1.01).contains(v)), "{k:?} {t} {p:?}");
                            // they stay in their window, but for those that hide
                            if k.1 != HIDE {
                                for e in p.eyes(&rest(&eyes_of(2, i))) {
                                    assert!((-3.0..=483.0).contains(&(e.x - e.w / 2.0)) && (-3.0..=483.0).contains(&(e.x + e.w / 2.0)) && e.y > e.h / 2.0 && e.y + e.h / 2.0 < 420.0, "{k:?} {cells:?} {i} {t} {e:?}");
                                }
                            }
                            let s = shake(k, &c, i, t);
                            assert!(s.0.hypot(s.1) < 14.0);
                            was = p;
                        }
                    }
                    assert!(props(k, &c, 0.0).is_empty() && props(k, &c, end).is_empty());
                }
            }
        }
        assert!(played.iter().all(|n| *n > 0), "{played:?}");
    }
    /// Everyone but the one that counts hides, and it finds the one that's at somebody else's place.
    #[test]
    fn grp_hide_all() {
        for cells in layouts() {
            for lead in 0..cells.len() {
                let c = Cast { cells: cells.clone(), lead, ..Default::default() };
                let (h, k) = (Hunt::new(&c), (Part::Idle, HIDE));
                assert!(h.swap.is_some() || c.n() < 6, "{cells:?} {lead}");
                assert_eq!(hide(&c, lead, 2.0).x, 0.0);
                let gone = |i: usize| (0..200).map(|f| pose(k, &c, i, f as f32 * 0.04)).map(|p| p.x.abs().max(p.y.abs())).fold(0.0, f32::max);
                assert!((0..c.n()).all(|i| i == lead || gone(i) > 270.0), "{cells:?} {lead}");
            }
        }
    }
    /// Two that stare, and four in a square that hide, do just what they did before there were more.
    #[test]
    fn grp_as_before() {
        let two = Cast { cells: vec![(0, 0), (1, 0)], seed: 5, ..Default::default() };
        let four = Cast { cells: vec![(0, 0), (1, 0), (0, 1), (1, 1)], seed: 5, ..Default::default() };
        assert!((length((Part::Idle, STARE), &two) - 6.5217).abs() < 0.001 && (length((Part::Idle, HIDE), &four) - 6.9565).abs() < 0.001);
        // (some places and sizes, as they were then)
        let sum = |p: Pose| p.x + 100.0 * (p.look.0 + p.look.1) + p.y + 10.0 * (p.happy + p.lid[0] + p.open[0] + p.size);
        let near = |k: u8, c: &Cast, l: &[(f32, &[f32])]| for (t, all) in l {
            for (i, was) in all.iter().enumerate() {
                let now = sum(pose((Part::Idle, k), c, i, *t));
                assert!((now - was).abs() < 0.05, "{k}, {i} at {t}: {now}, not {was}");
            }
        };
        near(STARE, &two, &[(1.2, &[79.94, -35.51]), (3.4, &[110.05, -65.39]), (4.0, &[101.67, -66.82]), (4.7, &[1.10, -40.86]), (6.0, &[71.74, 23.17])]);
        near(HIDE, &four, &[(1.2, &[20.60, 185.77, -268.29, 19.91]), (3.4, &[97.44, 485.00, -445.00, -460.00]), (4.0, &[98.86, 485.00, -445.00, -490.00]), (4.7, &[107.42, 282.00, -242.00, -426.00]), (6.0, &[27.94, 29.53, 32.43, 31.28])]);
    }
    /// Working one out, and every picture after that, takes no time to speak of.
    #[test]
    fn grp_idle_quick() {
        let slow = |f: &dyn Fn()| (0..3).map(|_| { let t = std::time::Instant::now(); f(); t.elapsed().as_micros() }).min().unwrap_or(0);
        let mut worst = [(0, 0); 9];
        for cells in layouts().into_iter().filter(|l| l.len() > 5) {
            for (n, k) in kinds().into_iter().enumerate() {
                let go = std::cell::Cell::new(0);
                let c = |seed: u32| Cast { cells: cells.clone(), seed, ..Default::default() };
                // (never the same one twice running: nothing's been kept)
                let first = slow(&|| { go.set(go.get() + 1); length(k, &c(go.get())); pose(k, &c(go.get()), 0, 2.0); });
                let one = c(3);
                pose(k, &one, 0, 2.0);
                let next = slow(&|| { (0..one.n()).for_each(|i| { pose(k, &one, i, 3.0); }); props(k, &one, 3.0); });
                worst[n] = (worst[n].0.max(first), worst[n].1.max(next));
            }
        }
        println!("{worst:?}");
        assert!(worst.iter().all(|w| w.0 < 30_000 && w.1 < 3000), "{worst:?}");
    }
    #[test]
    fn grp_bubble_met() {
        for cells in layouts() {
            for seed in 0..12 {
                let c = Cast { cells: cells.clone(), seed, ..Default::default() };
                if fits((Part::Idle, BUBBLE), &c) {
                    let g = game(&c);
                    assert!((0..c.n()).all(|i| g.hits.iter().any(|h| h.who == i)), "someone's left out");
                    assert!(g.hits.windows(2).all(|w| cells[w[0].who].0 != cells[w[1].who].0));
                    assert!(g.hits.iter().all(|h| h.lift.abs() < 60.0), "{:?}", g.hits.iter().zip(&g.legs).map(|(h, l)| (h.lift, h.at, h.t, l.up, l.long)).collect::<Vec<_>>());
                }
            }
        }
    }
    fn eyes_of(theme: u8, i: usize) -> Eyes {
        Eyes { theme, col: [(246, 246, 248), (127, 224, 168), (245, 188, 93), (148, 190, 255), (198, 166, 255), (255, 158, 140)][i % 6], upright: false }
    }
    /// `GRPSHOTS=folder` saves pictures of each with the real faces, a row for each moment (raw RGBA).
    #[test]
    fn grp_shots() {
        let Ok(dir) = std::env::var("GRPSHOTS") else { return };
        let side = 150usize;
        let sets = [vec![(0, 0), (1, 0)], vec![(0, 0), (0, 1)], vec![(0, 0), (1, 0), (2, 0)], vec![(0, 0), (1, 0), (0, 1), (1, 1)], vec![(0, 0), (1, 0), (2, 0), (3, 0)], vec![(1, 0), (0, 1), (1, 1), (2, 1)],
            vec![(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)], vec![(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (3, 1)], (0..8).map(|i| (i % 4, i / 4)).collect()];
        let theme: u8 = std::env::var("GRPTHEME").ok().and_then(|t| t.parse().ok()).unwrap_or(2);
        for k in kinds() {
            for (m, cells) in sets.iter().enumerate() {
                let c = Cast { cells: cells.clone(), seed: 7 + m as u32, ..Default::default() };
                if !fits(k, &c) {
                    continue;
                }
                let (cols, rows) = (cells.iter().map(|x| x.0).max().unwrap() as usize + 1, cells.iter().map(|x| x.1).max().unwrap() as usize + 1);
                let (gw, gh, up) = (cols * (side + 2) + 14, rows * (side + 2) + 54, 44);
                let (across, down) = (if gw > 500 { 4 } else { 6 }, if gw > 500 { 6 } else { 4 });
                let mut sheet = Pixmap::new((gw * across) as u32, (gh * down) as u32).unwrap();
                sheet.fill(tiny_skia::Color::from_rgba8(70, 74, 110, 255));
                let looks: Vec<Eyes> = (0..c.n()).map(|i| eyes_of(theme, i)).collect();
                let mut faces: Vec<Face> = (0..c.n()).map(|i| {
                    let mut f = Face::new(i as u32 + 3);
                    f.set_theme([Theme::Classic, Theme::Mecha, Theme::Flow][theme as usize]);
                    let (r, g, b) = looks[i].col;
                    f.eye_tint = Some((r as u16 >> 3) << 11 | (g as u16 >> 2) << 5 | b as u16 >> 3);
                    f
                }).collect();
                let shots = across * down;
                let end = (length(k, &c) * 60.0) as usize;
                let mut next = 0;
                for f in 0..end + 150 {
                    let t = (f as f32 - 150.0) / 60.0;
                    let now = 1000 + f as u64 * 1000 / 60;
                    let here = f >= 150 && (f - 150) * shots / end >= next;
                    for i in 0..c.n() {
                        let (p, by) = split(pose(k, &c, i, t));
                        let (n, mood) = p.nudge();
                        faces[i].stay_awake(now);
                        faces[i].play = Some(n);
                        faces[i].react(mood.unwrap_or(Mood::Neutral), now, 100);
                        faces[i].update(now, None);
                        let s = faces[i].still::<{ crate::engine::FINE }>(now, None);
                        if here {
                            let mut pm = Pixmap::new(side as u32, side as u32).unwrap();
                            crate::engine::paint_face(&faces[i], &s, &mut pm);
                            carry(&mut pm, by);
                            let u = side as f32 / 480.0;
                            paint(&props(k, &c, t), &mut pm, u, (-cells[i].0 as f32 * side as f32, -cells[i].1 as f32 * side as f32), &looks);
                            let sh = shake(k, &c, i, t);
                            let at = ((next % across * gw + 6 + cells[i].0 as usize * (side + 2)) as f32 + sh.0 * u, (next / across * gh + up + cells[i].1 as usize * (side + 2)) as f32 + sh.1 * u);
                            sheet.draw_pixmap(at.0 as i32, at.1 as i32, pm.as_ref(), &Default::default(), Transform::identity(), None);
                        }
                    }
                    if here {
                        // what's outside their windows
                        if outside(k) {
                            let mut all = Pixmap::new(gw as u32, up as u32).unwrap();
                            paint(&props(k, &c, t), &mut all, side as f32 / 480.0, (6.0, up as f32), &looks);
                            sheet.draw_pixmap((next % across * gw) as i32, (next / across * gh) as i32, all.as_ref(), &Default::default(), Transform::identity(), None);
                        }
                        next += 1;
                        if next == shots { break; }
                    }
                }
                std::fs::write(format!("{dir}/{:?}{}-{m}-{}x{}.rgba", k.0, k.1, sheet.width(), sheet.height()), sheet.data()).unwrap();
            }
        }
    }
}
