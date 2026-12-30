//! What everyone's eyes get up to on the shelf of the chat box they share. Films: round 2's chat box, and round 3's Bubble
//! Keep-Up. Lengths are in the films' pixels (a pair at rest has 24 between its eyes), made as big as the eyes here are.
//! Times inside each one are the film's own; `at` runs all but the bubble a little faster.

use super::idle::{self, Cast, Prop};
use super::{Kind, Part, Pose, STILL, Shelf, cl, keys, mix, ph, rnd, sm};
use crate::acts::{Brush, Eye, ellipse, line, pill, solid};
use crate::spring::Eyes;
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use tiny_skia::{BlendMode, FillRule, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Transform};

/// 0 All Eyes On It (`Watching`), 1 You're On, 2 Round Of Applause, 3 Heave Ho, 4 Catching Yawns, 5 Bubble Keep-Up, 6 Pass It On.
/// 7 to 9, at New Chat and Clear, are in wipe.rs. From 10 on they're the desktop's games (`borrowed`).
pub const BUILT: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
/// Hide And Seek here: what's below somebody's name isn't seen.
pub const DUCKS: u8 = 12;
/// Which of the desktop's games it is.
pub fn borrowed(n: u8) -> Option<Kind> {
    Some(match n {
        10 => (Part::Idle, idle::WAVE),
        11 => (Part::Idle, idle::STARE),
        DUCKS => (Part::Idle, idle::HIDE),
        13 => (Part::Idle, idle::NOD),
        14 => (Part::Idle, idle::SNEEZE),
        15 => idle::COPYCAT,
        _ => return None,
    })
}
/// Round 2's films run this much faster than they were filmed.
const QUICK: f32 = 1.15;

/// What one of them needs to know besides the places.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct How {
    /// Bubble Keep-Up and the desktop's games: a different one for each
    pub seed: u32,
    /// You're On: who was picked, and who is now
    pub from: usize,
    pub to: usize,
    /// Round Of Applause: who did the work
    pub who: usize,
}

/// There's room for it, and enough of them.
pub fn fits(n: u8, s: &Shelf) -> bool {
    if let Some(k) = borrowed(n) {
        return idle::fits(k, &cast(k, &places(s), 0));
    }
    // (a bubble needs two to go between, in each row)
    s.rest.len() > 1 && (n != 5 || s.rest.len() <= 8 && rows(s).iter().all(|r| r.shelf.rest.len() > 1)) && (n != 3 || s.body.1 - s.body.0 > 80.0)
}
/// How long it takes, in seconds. (You're On is over sooner when they're nearer.)
pub fn length(n: u8, s: &Shelf) -> f32 {
    if let Some(k) = borrowed(n) {
        return idle::length(k, &cast(k, &places(s), 0));
    }
    let many = s.rest.len();
    match n {
        1 => {
            let l = places(s);
            let (u, each) = (l[0].u, l.get(1).map_or(0.0, |p| p.x - l[0].x));
            let next = over(clear(each, u), u);
            (nudged(1, each, u) + (0.14 + 1.6 * next).max(1.3)).max(nudged(s.row.min(many).max(3) - 1, each, u) + 1.3) / QUICK
        }
        2 => 4.95 / QUICK,
        3 => 4.3 / QUICK,
        4 => (yawns(many).1 + 1.1) / QUICK,
        5 => rows(s).last().map_or(0.0, |r| r.t + pops(&places(&r.shelf)) + 1.65),
        6 => (whispers(many).0 + 1.9) / QUICK,
        _ => 0.0,
    }
}
/// Everyone at that moment.
pub fn at(n: u8, t: f32, s: &Shelf, how: &How) -> Vec<Pose> {
    let l = places(s);
    if let Some(k) = borrowed(n) {
        return borrow(k, t, &l, how);
    }
    let q = t * QUICK;
    match n {
        1 => youre_on(q, &l, how),
        2 => (0..l.len()).map(|i| applause(i, q, s, &l, how.who)).collect(),
        3 => (0..l.len()).map(|i| heave(i, q, s, &l)).collect(),
        4 => (0..l.len()).map(|i| yawn(i, q, &l)).collect(),
        5 => keep_up(t, s, &l, how.seed),
        6 => (0..l.len()).map(|i| whisper(i, q, s, &l)).collect(),
        _ => vec![STILL; l.len()],
    }
}
/// What's drawn besides the eyes.
pub fn art(n: u8, b: &mut Brush, t: f32, s: &Shelf, how: &How, looks: &[Eyes]) {
    let l = places(s);
    if let Some(k) = borrowed(n) {
        return borrowed_art(k, b, t, s, &l, how, looks);
    }
    match n {
        2 => clap_marks(b, t * QUICK, s, &l, how, looks),
        5 => for r in rows(s).iter().filter(|r| t > r.t) {
            let l = places(&r.shelf);
            bubble(b, t - r.t, &game(r, &l, how.seed), l[0].u);
        },
        6 => dots(b, t * QUICK, &l, looks),
        _ => {}
    }
}

// --------------------------------------------------------------------------------- the sums ---

fn bump(t: f32, a: f32, b: f32) -> f32 {
    (PI * ph(t, a, b)).sin().powi(2)
}
fn hold(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    keys(t, &[(a, 0.0), (b, 1.0), (c, 1.0), (d, 0.0)])
}
fn wink(t: f32, at: f32) -> f32 {
    1.0 - 0.92 * bump(t, at - 0.13, at + 0.13)
}

/// Where a pair rests: its middle, between its eyes, half its width, and its place in the rows. `u`: a film's pixel here.
#[derive(Clone, Copy)]
struct Place {
    x: f32,
    y: f32,
    far: f32,
    half: f32,
    tall: f32,
    row: usize,
    col: usize,
    u: f32,
}
fn places(s: &Shelf) -> Vec<Place> {
    let far = |e: &[Eye; 2]| (e[1].x - e[0].x).abs().max(1.0);
    let u = s.rest.iter().map(far).fold(f32::MAX, f32::min) / 24.0;
    s.rest.iter().enumerate().map(|(i, e)| {
        let (x, y) = s.mid(i);
        let (row, col) = (i / s.row.max(1), i % s.row.max(1));
        Place { x, y, far: far(e), half: (far(e) + e[0].w.max(e[1].w)) / 2.0, tall: e[0].h.max(e[1].h), row, col, u }
    }).collect()
}
impl Place {
    /// Eyes slid over by that much.
    fn look(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x * self.u / (self.far * 0.27), y * self.u / (self.far * 0.19))
    }
    /// How far they slide to see a place in the box.
    fn see(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (6.2 * ((x - self.x) / (120.0 * self.u)).tanh(), 4.6 * ((y - self.y) / (90.0 * self.u)).tanh())
    }
    /// The clear room between two next to each other.
    fn room(&self, o: &Place) -> f32 {
        ((o.x - self.x).abs() - self.half - o.half).max(0.0)
    }
}
/// A gaze that goes from place to place: when it sets off, when it's there, and how far the eyes slide.
fn gaze(t: f32, l: &[(f32, f32, (f32, f32))]) -> (f32, f32) {
    l.iter().fold((0.0, 0.0), |v, (a, b, to)| {
        let k = sm(t, *a, *b);
        (mix(v.0, to.0, k), mix(v.1, to.1, k))
    })
}

// -------------------------------------------------------------------- the desktop's games ---
// The same poses as there, as big as the eyes are here. There are no walls, so whoever hides ducks down behind its name.

/// Who plays, and where. The one that counts, in Hide And Seek, is anyone.
fn cast(k: Kind, l: &[Place], seed: u32) -> Cast {
    let lead = ((rnd(seed, 77) * l.len() as f32) as usize).min(l.len().saturating_sub(1));
    let mut c = Cast { cells: l.iter().map(|p| (p.col as i32, p.row as i32)).collect(), seed, lead, shelf: Some(0.0) };
    if k == (Part::Idle, idle::NOD) && idle::fits(k, &c) {
        // it nudges its neighbour, if that isn't too far off
        let (a, b) = idle::nappers(&c);
        c.shelf = Some((l[a].room(&l[b]) - 2.5 * l[a].u).min(90.0 * l[a].u) / unit(l));
    }
    c
}
/// One of the desktop's units here.
fn unit(l: &[Place]) -> f32 {
    l.first().map_or(1.0, |p| p.u) * 24.0 / (2.0 * idle::EX)
}
fn borrow(k: Kind, t: f32, l: &[Place], how: &How) -> Vec<Pose> {
    let (c, u) = (cast(k, l, how.seed), unit(l));
    // (to a neighbour's place it's as far as that is here)
    let hides = k == (Part::Idle, idle::HIDE);
    let across = if hides && l.len() > 1 { (l[1].x - l[0].x).abs() / 480.0 } else { u };
    l.iter().enumerate().map(|(i, at)| {
        // (a bigger pair has further to go, to be out of sight)
        let down = if hides { at.far / (2.0 * idle::EX) } else { u };
        let (p, by) = (idle::pose(k, &c, i, t), idle::shake(k, &c, i, t));
        Pose { x: p.x * across + by.0 * u, y: p.y * down + by.1 * u, mood: None, ..p }
    }).collect()
}
fn borrowed_art(k: Kind, b: &mut Brush, t: f32, s: &Shelf, l: &[Place], how: &How, looks: &[Eyes]) {
    let (c, u) = (cast(k, l, how.seed), unit(l));
    let from = |at: (f32, f32), who: usize, y: f32| (at.0 - c.cells[who].0 as f32 * 480.0 - 240.0, at.1 - c.cells[who].1 as f32 * 480.0 - y);
    let out: Vec<Prop> = idle::props(k, &c, t).into_iter().filter_map(|p| Some(match p {
        Prop::Zed { at, size, who, a } => {
            let ((x, y), p) = (from(at, who, idle::EY), l.get(who)?);
            Prop::Zed { at: (p.x + x * u, p.y + y * u), size: size * u * 1.5, who, a }
        }
        Prop::Dot { at, r, a, .. } => {
            // the sneeze: it stays in the box, and off the names as far as it can
            let (who, to) = idle::sneezer(&c);
            let ((x, y), p) = (from(at, who, 264.0), l.get(who)?);
            let room = if to.0 > 0.0 { s.size.0 - p.x } else if to.0 < 0.0 { p.x } else { 80.0 };
            let (far, wide) = ((1.3 * u).min((room - 6.0) / 640.0), 0.6 * u);
            let (kx, ky) = if to.0 != 0.0 { (far, wide) } else { (wide, far) };
            Prop::Dot { at: (p.x + x * kx, p.y + y * ky), r: r * u * 1.3, who: None, a }
        }
        _ => return None,
    })).collect();
    let (k, at) = (b.at.sx, (b.at.tx, b.at.ty));
    idle::paint(&out, b.pm, k, at, looks);
}
/// The heights a pair shows between while it ducks down behind its name.
pub fn above(i: usize, s: &Shelf) -> (f32, f32) {
    let y = s.mid(i).1;
    (y - 40.0, y + 20.5)
}

// ------------------------------------------------------------------------------- You're On ---

/// How long it takes to go over and nudge the next one: longer when they're far apart.
fn over(room: f32, u: f32) -> f32 {
    0.42 * (room / (44.0 * u)).sqrt().max(1.0)
}
/// The room between two that far apart, as if both were small: one growing doesn't change the time.
fn clear(each: f32, u: f32) -> f32 {
    (each - 40.0 * u).max(0.0)
}
/// When the one that's picked is nudged, with it that many places off, `each` that wide.
fn nudged(far: usize, each: f32, u: f32) -> f32 {
    if far < 2 { 0.06 + over(clear(each, u), u) } else { 0.36 + 0.21 * (far - 1) as f32 }
}
/// How many places the nudge goes, and when it gets there. (0 places: it's in the other row, so a nod has to do.)
fn way(l: &[Place], h: &How) -> (usize, f32) {
    match (l.get(h.from), l.get(h.to)) {
        (Some(a), Some(b)) if a.row == b.row => {
            let far = a.col.abs_diff(b.col);
            (far, nudged(far, (b.x - a.x).abs(), a.u))
        }
        _ => (0, 0.4),
    }
}
/// You're On: how picked the one before (`from`) and the new one still are, for their size, their brightness and the line's
/// colour, and how far along the line has slid.
pub fn picked(t: f32, s: &Shelf, h: &How) -> (f32, f32, f32) {
    let (t, (_, hit)) = (t * QUICK, way(&places(s), h));
    (1.0 - sm(t, 0.05, 0.7), sm(t, hit - 0.14, hit + 0.51), sm(t, 0.0, hit + 0.3))
}
fn youre_on(t: f32, l: &[Place], h: &How) -> Vec<Pose> {
    let mut out = vec![STILL; l.len()];
    let (Some(a), Some(b)) = (l.get(h.from), l.get(h.to)) else { return out };
    if h.from == h.to {
        return out;
    }
    let (far, hit) = way(l, h);
    let d = (b.x - a.x).signum();
    for (i, (p, e)) in l.iter().zip(&mut out).enumerate() {
        // (how many places along the way: 0 is the one that starts it)
        let k = if d > 0.0 { p.col.wrapping_sub(a.col) } else { a.col.wrapping_sub(p.col) };
        if i == h.to {
            let w = bump(t, hit + 0.07, hit + 0.87);
            let side = if far > 0 { d } else { 0.0 };
            e.lid = [0.42 * sm(t, 0.0, 0.32) * (1.0 - sm(t, hit - 0.03, hit + 0.24)); 2];
            e.x = 6.0 * p.u * side * bump(t, hit, hit + 0.67);
            (e.lean, e.size, e.y) = (1.0 - 0.7 * w, 1.0 + 0.08 * w, -2.0 * p.u * w);
            e.open = [wink(t, hit + 1.05); 2];
        } else if p.row == a.row && k < far {
            let next = l[if d > 0.0 { i + 1 } else { i - 1 }];
            let (room, u) = (p.room(&next), p.u);
            if far == 1 {
                e.x = d * keys(t, &[(0.02, 0.0), (0.2, -3.0 * u), (hit + 0.14, (room - 5.0 * u).max(3.0 * u)), (hit + 0.14 + (hit - 0.06) * 1.6, 0.0)]);
                e.look = p.look((5.5 * d * hold(t, 0.0, 0.2, hit + 0.22, hit + 0.72), 0.0));
            } else {
                let at = 0.21 * k as f32;
                let back = if k > 1 { hold(t, at - 0.42, at - 0.17, at - 0.02, at + 0.23) } else { 0.0 };
                e.x = (0.51 * room).min(26.0 * u * (room / (51.0 * u)).sqrt()) * d * bump(t, at, at + 0.76);
                e.look = p.look((d * (5.5 * hold(t, at, at + 0.22, at + 0.6, at + 1.05) - 5.0 * back), 0.0));
            }
        } else {
            // the rest look on; from the other row, a nod
            let nod = i == h.from;
            let (x, y) = p.see((b.x, b.y));
            let lag = if nod { -0.15 } else { 0.05 * (i % 3) as f32 };
            let v = 0.85 * hold(t, hit - 0.25 + lag, hit + 0.1 + lag, hit + 0.55 + lag, hit + 1.05 + lag);
            e.look = p.look((x * v, y * v));
            if nod {
                e.y = 3.0 * p.u * (b.y - a.y).signum() * bump(t, 0.08, 0.7);
            }
        }
    }
    out
}

// ----------------------------------------------------------------------- Round Of Applause ---

const CLAPS: f32 = 2.2; // in a second
/// When the one that's `n`th to clap starts, and stops.
fn claps(i: usize, who: usize, many: usize) -> (f32, f32) {
    let n = i - usize::from(i > who);
    let a = 1.2 + (0.33 / (many.max(3) - 2) as f32).min(0.11) * n as f32;
    (a, a + 4.0 / CLAPS)
}
fn applause(i: usize, t: f32, s: &Shelf, l: &[Place], who: usize) -> Pose {
    let (p, mut e) = (l[i], STILL);
    let said = p.see((s.size.0 * 0.4, s.body.1 - 33.0));
    if i == who {
        let shy = hold(t, 1.0, 1.5, 2.2, 2.7);
        let beam = hold(t, 2.4, 2.85, 4.0, 4.5);
        e.look = p.look(gaze(t, &[(0.15, 0.6, said), (0.95, 1.4, (3.4, 3.4)), (2.2, 2.7, (0.0, 0.0))]));
        e.lid = [0.34 * shy; 2];
        e.size = 1.0 - 0.09 * shy + 0.07 * beam;
        e.x = 1.6 * p.u * (((t - 1.25) * 4.2).sin() * bump(t, 1.25, 2.55) + ((t - 2.75) * 5.5).sin() * bump(t, 2.65, 4.25));
        (e.happy, e.y) = (beam, -2.6 * p.u * bump(t, 2.45, 3.25));
    } else {
        let lag = [0.1, 0.05, 0.0, 0.08][i % 4];
        let o = l.get(who).map_or((0.0, 0.0), |o| p.see((o.x, o.y)));
        e.look = p.look(gaze(t, &[(0.15 + lag, 0.6 + lag, said), (0.8 + lag, 1.2 + lag, (o.0 * 0.75, o.1 * 0.75)), (3.65 + lag, 4.15 + lag, (0.0, 0.0))]));
        let (a, b) = claps(i, who, l.len());
        let env = hold(t, a, a + 0.25, b - 0.25, b);
        let beat = if t > a && t < b { 0.5 - 0.5 * (TAU * (t - a) * CLAPS).cos() } else { 0.0 };
        // together: they just touch
        let touch = (2.0 * p.half - p.far) / p.far;
        e.gap = 1.0 - (1.0 - touch).max(0.0) * beat * env + 0.06 * (1.0 - beat) * env;
        (e.wide, e.lean, e.y) = (1.0 - 0.05 * beat * env, 1.0 - 0.6 * env, -1.5 * p.u * beat * env);
        e.happy = 0.8 * hold(t, b - 0.1, b + 0.3, 3.75, 4.25);
    }
    e.open = [wink(t, [4.65, 0.85, 0.6, 4.6][i % 4]); 2];
    e
}
fn clap_marks(b: &mut Brush, t: f32, s: &Shelf, l: &[Place], how: &How, looks: &[Eyes]) {
    for (i, (p, look)) in l.iter().zip(looks).enumerate().filter(|(i, _)| *i != how.who) {
        let a = claps(i, how.who, l.len()).0;
        for c in 0..4 {
            let v = (t - a - (c as f32 + 0.5) / CLAPS) / 0.3;
            if v <= 0.0 || v >= 1.0 {
                continue;
            }
            let e = applause(i, t, s, l, how.who).eyes(&s.rest[i]);
            let (x, y) = ((e[0].x + e[1].x) / 2.0, (e[0].y + e[1].y - p.tall) / 2.0 - 2.5 * p.u);
            for d in [-0.6f32, 0.0, 0.6] {
                let r = (1.5 + 3.2 * sm(v, 0.0, 1.0)) * p.u;
                let to = r + 2.4 * p.u;
                b.stroke(line(&[(x + d.sin() * r, y - d.cos() * r), (x + d.sin() * to, y - d.cos() * to)]), look.col, 0.85 * (PI * v).sin(), 1.3 * p.u, Transform::identity());
            }
        }
    }
}

// -------------------------------------------------------------------------------- Heave Ho ---

const UNDER: (f32, f32) = (0.59, 2.24); // while they're under the words
const BIG: f32 = 1.35; // they're nearer, down there
/// The under edge of the words, which is the top of everyone's eyes as well.
fn edge(t: f32, s: &Shelf, l: &[Place]) -> f32 {
    let tall = l.iter().map(|p| p.tall).fold(0.0, f32::max);
    let (from, end) = (s.body.1 - 10.0, s.body.0 - 4.0 - tall * BIG);
    let up = |k: f32| mix(from, end, k);
    keys(t, &[(0.57, s.body.1 + 3.0), (0.87, from), (0.97, from), (1.11, from + 4.0), (1.5, up(0.24)), (1.62, up(0.227)), (2.22, end)])
}
/// How far the old words have been pushed up by then.
pub fn lift(t: f32, s: &Shelf) -> f32 {
    (s.body.1 - 10.0 - edge(t * QUICK, s, &places(s))).max(0.0)
}
/// The eyes are down in the messages' area, not on the shelf.
pub fn below(t: f32) -> bool {
    (UNDER.0..UNDER.1).contains(&(t * QUICK))
}
/// The heights one pair shows between then: on the shelf it goes down behind its own name.
pub fn seen(i: usize, t: f32, s: &Shelf) -> (f32, f32) {
    if below(t) { s.body } else { above(i, s) }
}
fn heave(i: usize, t: f32, s: &Shelf, l: &[Place]) -> Pose {
    let (p, mut e) = (l[i], STILL);
    let (n, u) = (l.len(), p.u);
    let mid = ((s.size.0 / 2.0 - p.x) / (40.0 * u)).tanh();
    if t < UNDER.0 {
        let lag = [0.08, 0.03, 0.0, 0.06][i % 4];
        e.look = p.look(gaze(t, &[(0.0, 0.3, p.see((s.size.0 * 0.3, s.body.0 - 32.0)))]));
        e.y = 48.0 * u * sm(t, 0.17 + lag, 0.5 + lag);
    } else if t < UNDER.1 {
        // two rows stand in one, down there: those that were under each other are side by side
        let two = l.iter().any(|p| p.row > 0);
        let each = (s.size.0 - 36.0) / if two { n } else { s.row.min(n) } as f32;
        let before = l.iter().enumerate().filter(|(k, o)| (o.col, o.row, *k) < (p.col, p.row, i)).count();
        let x = if two { 18.0 + (before as f32 + 0.5) * each } else { p.x };
        e.size = BIG.min(0.41 * each / p.half);
        let eff = hold(t, 0.93, 1.13, 2.05, 2.2);
        let hv = bump(t, 0.95, 1.55) + bump(t, 1.55, 2.2);
        (e.tall, e.wide, e.lean) = (1.0 - eff * (0.06 + 0.14 * hv), 1.0 + eff * (0.04 + 0.08 * hv), 1.0 - 0.5 * eff);
        e.look = p.look((3.0 * mid * hold(t, 0.75, 0.87, 0.89, 1.07), 0.0));
        e.x = x - p.x;
        e.y = edge(t, s, l) + 1.0 + p.tall / 2.0 * e.size * e.tall - p.y;
    } else {
        let up = 2.3 + (0.21 / (n - 1).max(1) as f32).min(0.07) * i as f32;
        let hop = 3.2 + (0.18 / (n - 1).max(1) as f32).min(0.06) * i as f32;
        e.y = u * (48.0 * (1.0 - sm(t, up, up + 0.42)) - 2.6 * bump(t, up + 0.28, up + 0.8) - 1.4 * bump(t, hop, hop + 0.5));
        e.happy = 0.95 * hold(t, 3.05, 3.4, 3.8, 4.25);
        e.look = p.look((3.5 * mid * hold(t, 3.0, 3.35, 3.8, 4.2), 0.0));
    }
    e
}

// -------------------------------------------------------------------------- Catching Yawns ---

/// How long from one to the next, and when they're all asleep on their feet.
fn yawns(n: usize) -> (f32, f32) {
    let each = (2.55 / (n.max(2) - 1) as f32).min(1.1);
    (each, 0.9 + each * (n.max(2) - 1) as f32 + 1.85)
}
fn yawn(i: usize, t: f32, l: &[Place]) -> Pose {
    let (p, mut e) = (l[i], STILL);
    let (each, sleepy) = yawns(l.len());
    // (the last one holds it in as long as it can)
    let last = i + 1 == l.len();
    let at = |k: usize| 0.45 + each * k as f32 + if k + 1 == l.len() { 0.45 } else { 0.0 };
    let a = at(i);
    let up = keys(t, &[(a, 0.0), (a + 0.5, 1.0), (a + 0.85, 1.0), (a + 1.3, 0.0)]);
    let heavy = keys(t, &[(a + 0.85, 0.0), (a + 1.45, 0.5), ((sleepy - 0.95).max(a + 1.46), 0.5), (sleepy, 0.86), (sleepy + 0.4, 0.86), (sleepy + 1.0, 0.0)]);
    e.y = p.u * (-5.2 * up + 2.6 * heavy);
    (e.happy, e.tall, e.wide) = (up, 1.0 - 0.1 * up, 1.0 + 0.1 * up);
    e.lid = [heavy * (1.0 - up); 2];
    let mut lx = 0.0;
    if i > 0 && l[i - 1].row == p.row && each > 0.65 {
        lx = -5.5 * hold(t, at(i - 1) + 0.1, at(i - 1) + 0.5, a - 0.15, a + 0.3);
    }
    if last {
        let f = hold(t, a - 0.75, a - 0.45, a - 0.1, a + 0.2);
        (e.size, e.lean) = (1.0 + 0.13 * f, 1.0 - 0.6 * f);
        lx += 2.2 * ((t - a + 0.6) * 13.0).sin() * bump(t, a - 0.62, a - 0.02);
    }
    e.look = p.look((lx, 0.0));
    e
}

// ------------------------------------------------------------------------------ Pass It On ---

/// When everyone has heard it, and how long from one to the next.
fn whispers(n: usize) -> (f32, f32) {
    let each = (2.87 / (n.max(2) - 1) as f32).min(0.95);
    (0.5 + each * (n.max(2) - 1) as f32 + 0.45, each)
}
/// Along the first row and back along the second.
fn round_trip(l: &[Place]) -> Vec<usize> {
    let mut v: Vec<usize> = (0..l.len()).collect();
    v.sort_by_key(|i| (l[*i].row, if l[*i].row % 2 == 0 { l[*i].col } else { usize::MAX - l[*i].col }));
    v
}
fn whisper(i: usize, t: f32, s: &Shelf, l: &[Place]) -> Pose {
    let (p, mut e, path) = (l[i], STILL, round_trip(l));
    let (all, each) = whispers(l.len());
    let q = each / 0.95;
    let k = path.iter().position(|n| *n == i).unwrap_or(0);
    let way = |to: usize| {
        let sign = |d: f32| if d.abs() < 1.0 { 0.0 } else { d.signum() };
        (sign(l[to].x - p.x), sign(l[to].y - p.y))
    };
    let (mut lx, mut ly) = (0.0, 0.0);
    if let Some(next) = path.get(k + 1) {
        let (a, d) = (0.5 + each * k as f32, way(*next));
        let v = hold(t, a - 0.25 * q, a + 0.2 * q, a + 0.65 * q, a + 1.05 * q);
        (lx, ly) = (6.0 * d.0 * v, 3.6 * d.1 * v);
        e.lid = [0.3 * v; 2];
        e.x = 2.2 * p.u * d.0 * v;
    }
    if k > 0 {
        let (a, d) = (0.5 + each * (k - 1) as f32, way(path[k - 1]));
        let got = a + 0.55 * q;
        let v = hold(t, a - 0.1 * q, a + 0.3 * q, got + 0.05, got + 0.05 + 0.37 * q);
        let w = hold(t, got, got + 0.22, got + 0.36, got + 0.75);
        (lx, ly) = (lx + 5.0 * d.0 * v, ly + 3.0 * d.1 * v);
        (e.size, e.lean) = (1.0 + 0.11 * w, 1.0 - 0.7 * w);
    }
    // and they all giggle
    let m = hold(t, all, all + 0.45, all + 1.35, all + 1.85);
    lx += 4.5 * ((s.size.0 / 2.0 - p.x) / (80.0 * p.u)).tanh() * m;
    e.look = p.look((lx, ly));
    e.happy = m;
    e.y = 1.5 * p.u * ((t - all) * 14.0 - k as f32 * 0.6).sin() * bump(t, all + 0.35, all + 1.55);
    e
}
fn dots(b: &mut Brush, t: f32, l: &[Place], looks: &[Eyes]) {
    let (path, each) = (round_trip(l), whispers(l.len()).1);
    for (k, w) in path.windows(2).enumerate() {
        let (p, o, Some(look)) = (l[w[0]], l[w[1]], looks.get(w[0])) else { continue };
        if p.row != o.row {
            continue;
        }
        let (d, room) = ((o.x - p.x).signum(), 0.2 * p.room(&o));
        for n in 0..3 {
            let v = (t - 0.5 - each * k as f32 - 0.1 - n as f32 * 0.11) / (0.5 * (each / 0.95).max(0.7));
            if v > 0.0 && v < 1.0 {
                let r = (2.5 - 0.45 * n as f32) * p.u;
                let x = mix(p.x + d * (p.half + room), o.x - d * (o.half + room), sm(v, 0.0, 1.0));
                b.fill(ellipse(x, p.y + p.u, r, r), look.col, 0.9 * (PI * v).sin(), Transform::identity());
            }
        }
    }
}

// -------------------------------------------------------------------------- Bubble Keep-Up ---

const ROUND: f32 = 6.6; // the bubble
const S: f32 = 0.272; // round 3's pixels, in round 2's
/// When it pops: the same for as many of them, however many touches there are.
fn pops(l: &[Place]) -> f32 {
    let (n, each) = (l.len() as f32, apart(&l[0], &l[1]));
    1.05 + (0.6 + 0.14 * each * ((n + 1.0) / 3.0).min(2.0)) * (n + 1.1)
}
/// How far between two, in the film's places.
fn apart(a: &Place, b: &Place) -> f32 {
    (a.x - b.x).abs() / (91.0 * a.u)
}
/// Those that keep one bubble up. In two rows there's one for the top row, and when that has popped another for the lower one.
struct Row {
    shelf: Shelf,
    /// how many come before them, and when theirs begins
    first: usize,
    t: f32,
    /// it stays below this: the names of the row above
    under: f32,
}
fn rows(s: &Shelf) -> Vec<Row> {
    let row = s.row.max(1);
    let (mut out, mut t): (Vec<Row>, f32) = (vec![], 0.0);
    for (n, l) in s.rest.chunks(row).enumerate() {
        let shelf = Shelf { rest: l.to_vec(), row: l.len(), picked: 0, size: s.size, body: s.body, button: s.button };
        let under = if n > 0 { s.mid((n - 1) * row).1 + 32.0 } else { 0.0 };
        // (they've just seen the one before pop)
        let next = t + if l.len() > 1 { pops(&places(&shelf)) } else { 0.0 } + 0.6;
        out.push(Row { shelf, first: n * row, t, under });
        t = next;
    }
    out
}
struct Hit {
    who: usize,
    t: f32,
    x: f32,
    y: f32,
    /// how hard it's nudged, and how much further the eyes go so that they really meet
    push: f32,
    lift: f32,
}
/// From one touch to the next.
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
    hits: Vec<Hit>,
    legs: Vec<Leg>,
    from: (f32, f32),
    pop: f32,
    u: f32,
    under: f32,
}
/// Up quickly, slower and slower, then sinking gently: 1 at the top.
fn floats(k: f32) -> f32 {
    ((1.0 - (-2.6 * k).exp()) / 0.92573 - k) / 0.29842
}
/// The bubble's middle stays under this: clear of the box's edge, and of the title at the left.
/// In the lower row: of the names above it.
fn roof(x: f32, u: f32, under: f32) -> f32 {
    ROUND * u + mix(59.0, 6.0, sm(x, 145.0, 200.0)).max(under)
}
impl Leg {
    fn at(&self, k: f32, u: f32) -> (f32, f32) {
        let go = (1.0 - (-1.8 * k).exp()) / (1.0 - (-1.8f32).exp());
        let sway = self.sway * u * (PI * self.turns * k).sin() * (PI * k).sin();
        (mix(self.a.0, self.b.0, go) + sway, mix(self.a.1, self.b.1, k) - self.up * floats(k))
    }
}
impl Game {
    fn new(seed: u32, r: &Row, l: &[Place]) -> Game {
        let (s, under) = (&r.shelf, r.under);
        let (n, u, mut drawn) = (l.len(), l[0].u, 0);
        let mut roll = || {
            drawn += 1;
            rnd(seed, drawn)
        };
        let any = |r: f32, most: usize| ((r * most as f32) as usize).min(most - 1);
        // everyone at least once, and one or two go again; nobody twice running, and it never has far to go
        let ok = |a: usize, b: usize| a != b && (l[a].col.abs_diff(l[b].col) == 1 || apart(&l[a], &l[b]) < 2.2);
        let mut tries = 0;
        let who = loop {
            let mut w: Vec<usize> = (0..n).collect();
            for _ in 0..1 + any(roll(), 2) {
                w.push(any(roll(), n));
            }
            for i in (1..w.len()).rev() {
                w.swap(i, any(roll(), i + 1));
            }
            if w.windows(2).all(|p| ok(p[0], p[1])) {
                break w;
            }
            // (far apart it's rarely found: then it goes along the row)
            tries += 1;
            if tries == 200 {
                break (0..n).collect();
            }
        };
        // (it was on its way to one more when it popped)
        let last = who[who.len() - 1];
        let near: Vec<usize> = (0..n).filter(|i| ok(last, *i)).collect();
        let goal = near[any(roll(), near.len())];
        let mut hits: Vec<Hit> = who.iter().chain([&goal]).map(|w| {
            let e = s.rest[*w][any(roll(), 2)];
            Hit { who: *w, t: 0.0, x: e.x + mix(-1.4, 1.4, roll()) * u, y: e.y - e.h / 2.0 - (ROUND - 1.4) * u, push: 1.0, lift: 0.0 }
        }).collect();
        let mut t = mix(0.95, 1.15, roll());
        let mut legs = vec![];
        for i in 0..hits.len() {
            hits[i].t = t;
            let Some(b) = hits.get(i + 1) else { break };
            let (a, far) = (&hits[i], apart(&l[hits[i].who], &l[b.who]));
            let up = mix(60.0, 125.0, roll()) + 14.0 * far;
            let mut leg = Leg { a: (a.x, a.y), b: (b.x, b.y), t, long: 0.5 + up / 430.0 + 0.15 * far, up: up * S * u, sway: mix(-16.0, 16.0, roll()) * S, turns: [1.0, 1.5, 2.0][any(roll(), 3)] };
            // under the title it floats lower
            while leg.up > 1.0 && (1..40).any(|k| { let (x, y) = leg.at(k as f32 / 40.0, u); y < roof(x, u, under) }) {
                leg.up *= 0.88;
            }
            hits[i].push = (leg.up / (16.0 * u)).clamp(0.25, 1.0);
            t += leg.long;
            legs.push(leg);
        }
        hits.pop();
        let end = &legs[legs.len() - 1];
        let pop = end.t + end.long * mix(0.42, 0.8, roll());
        // it drifts in from the side with more room
        let first = (hits[0].x, hits[0].y);
        let side = if first.0 < s.size.0 * 0.6 { 1.0 } else { -1.0 };
        let x = (first.0 + side * mix(80.0, 150.0, roll()) * S * u).clamp(12.0 * u, s.size.0 - 12.0 * u);
        let y = (first.1 - mix(110.0, 140.0, roll()) * S * u).max(roof(x.min(first.0), u, under));
        // everyone's games are as long
        let quick = pops(l) / pop;
        hits.iter_mut().for_each(|h| h.t *= quick);
        legs.iter_mut().for_each(|l| (l.t, l.long) = (l.t * quick, l.long * quick));
        Game { hits, legs, from: (x, y), pop: pops(l), u, under }
    }
    fn raw(&self, t: f32) -> (f32, f32) {
        let h = &self.hits[0];
        if t < h.t {
            let k = cl(t / h.t);
            let x = mix(self.from.0, h.x, 1.0 - (1.0 - k).powf(1.7)) + 20.0 * S * self.u * (k * 7.0).sin() * (1.0 - k) * k;
            return (x, mix(self.from.1, h.y, k));
        }
        let l = self.legs.iter().find(|l| t < l.t + l.long).unwrap_or(&self.legs[self.legs.len() - 1]);
        l.at(cl((t - l.t) / l.long), self.u)
    }
    /// Where the bubble is. It has no hard corners in its path: evened out over a tenth of a second.
    fn at(&self, t: f32) -> (f32, f32) {
        let (mut x, mut y, mut all) = (0.0, 0.0, 0.0);
        for j in -8..=8 {
            let w = (j as f32 / 9.0 * PI / 2.0).cos().powi(2);
            let q = self.raw((t + j as f32 * 0.0085).max(0.0));
            (x, y, all) = (x + q.0 * w, y + q.1 * w, all + w);
        }
        (x / all, y / all)
    }
    /// How far down the one that touches it has its eyes: a little dip, and up to meet it.
    fn push(&self, h: &Hit, t: f32) -> f32 {
        let go = 9.0 * bump(t, h.t - 0.34, h.t + 0.06) - 21.0 * bump(t, h.t - 0.06, h.t + 0.42);
        go * S * self.u * h.push - h.lift * bump(t, h.t - 0.14, h.t + 0.26)
    }
    /// How much it floats across somebody's eyes.
    fn across(&self, s: &Shelf) -> f32 {
        let r = ROUND * self.u;
        (0..(self.pop / 0.04) as usize).map(|i| {
            let (x, y) = self.raw(i as f32 * 0.04);
            s.rest.iter().flatten().map(|e| (0.97 - ((x - e.x) / (e.w / 2.0 + r)).hypot((y - e.y) / (e.h / 2.0 + r * 0.67))).max(0.0)).sum::<f32>()
        }).sum()
    }
    /// If it would, throw the dice again.
    fn best(seed: u32, r: &Row, l: &[Place]) -> Game {
        let mut best: Option<(f32, Game)> = None;
        for go in 0..40 {
            let g = Game::new(seed.wrapping_mul(1000).wrapping_add(go), r, l);
            let across = g.across(&r.shelf);
            if best.as_ref().is_none_or(|b| across < b.0) {
                best = Some((across, g));
            }
            if across < 0.3 {
                break;
            }
        }
        let mut g = best.unwrap().1;
        // the eyes and the bubble really meet: how far apart they'd be at the nearest is made up for in the nudge
        for i in 0..g.hits.len() {
            for _ in 0..3 {
                let h = &g.hits[i];
                let top = h.y + (ROUND - 1.4) * g.u;
                let gap = (0..32).map(|k| {
                    let t = h.t - 0.12 + k as f32 * 0.01;
                    top + g.push(h, t) - g.at(t).1 - ROUND * g.u
                }).fold(f32::MAX, f32::min);
                g.hits[i].lift += gap - 0.1 * g.u;
            }
        }
        g
    }
}
thread_local! {
    /// The games that are on (one for each row), so they're only worked out once: the seed and everyone's places.
    static GAMES: RefCell<Vec<(u32, Vec<[Eye; 2]>, Rc<Game>)>> = const { RefCell::new(Vec::new()) };
}
fn game(r: &Row, l: &[Place], seed: u32) -> Rc<Game> {
    let rest = &r.shelf.rest;
    GAMES.with_borrow_mut(|had| {
        if let Some((_, _, g)) = had.iter().find(|(n, at, g)| *n == seed && at == rest && g.under == r.under) {
            return g.clone();
        }
        let g = Rc::new(Game::best(seed, r, l));
        if had.len() > 1 {
            had.remove(0);
        }
        had.push((seed, rest.clone(), g.clone()));
        g
    })
}
fn keep_up(t: f32, s: &Shelf, l: &[Place], seed: u32) -> Vec<Pose> {
    let mut out = vec![STILL; l.len()];
    // (everyone looks at each of the bubbles, whichever row it's for)
    for r in rows(s).iter().filter(|r| t > r.t || r.t == 0.0) {
        let (g, t) = (game(r, &places(&r.shelf), seed), t - r.t);
        let (x, y) = g.at((t - 0.07).clamp(0.0, g.pop));
        let pop = t - g.pop;
        for (i, (p, e)) in l.iter().zip(&mut out).enumerate() {
            let (u, n) = (p.u, i as f32 * (3.0 / l.len() as f32).min(1.0));
            let own = || g.hits.iter().filter(|h| h.who + r.first == i);
            let on = keys(t, &[(0.1 + n * 0.06, 0.0), (0.5 + n * 0.06, 1.0), (g.pop + 0.12, 1.0), (g.pop + 0.55, 0.0)]);
            // whoever touches it holds its eyes still under it
            let mine = own().map(|h| hold(t, h.t - 0.34, h.t - 0.08, h.t + 0.1, h.t + 0.42)).fold(0.0, f32::max);
            let free = on * (1.0 - mine);
            let look = p.look((free * 6.2 * ((x - p.x) / (60.0 * u)).tanh(), free * 3.8 * ((y - p.y) / (30.0 * u)).tanh()));
            e.look = (e.look.0 + look.0, e.look.1 + look.1);
            e.y += own().map(|h| g.push(h, t)).sum::<f32>() - 2.4 * u * bump(pop, 0.5 + n * 0.05, 0.92 + n * 0.05);
            e.size += 0.05 * hold(pop, 0.0, 0.14, 0.3, 0.55);
            e.open = e.open.map(|o| o * (1.0 - 0.94 * bump(pop, 0.02 + n * 0.02, 0.3 + n * 0.02)));
            e.happy = e.happy.max(hold(pop, 0.45 + n * 0.04, 0.72 + n * 0.04, 1.15, 1.55));
        }
    }
    out
}
fn bubble(b: &mut Brush, t: f32, g: &Game, u: f32) {
    let (x, y) = g.at(t.min(g.pop));
    let r = ROUND * u;
    if t < g.pop {
        let q = 1.0 + 0.035 * (t * 7.0).sin();
        let press = 0.09 * g.hits.iter().map(|h| bump(t, h.t - 0.08, h.t + 0.14)).fold(0.0, f32::max);
        let how = Transform::from_translate(x, y).pre_concat(Transform::from_rotate((0.2 * (t * 2.1).sin()).to_degrees())).pre_scale(q * (1.0 + press), (2.0 - q) * (1.0 - press));
        let a = cl(t / 0.35);
        b.fill(ellipse(0.0, 0.0, r, r), (160, 200, 255), 0.16 * a, how);
        b.stroke(ellipse(0.0, 0.0, r, r), (205, 228, 255), 0.95 * a, 1.1 * u, how);
        let shine: Vec<_> = (0..=6).map(|i| (3.5 + i as f32 / 6.0).sin_cos()).map(|(s, c)| (c * (r - 2.3 * u), s * (r - 2.3 * u))).collect();
        b.stroke(line(&shine), (205, 228, 255), 0.95 * a, 1.3 * u, how);
    } else if t < g.pop + 0.42 {
        let k = (t - g.pop) / 0.42;
        let far = (6.0 + 9.0 * (1.0 - (1.0 - k).powi(3))) * u;
        for n in 0..10 {
            let (s, c) = (n as f32 * TAU / 10.0 + 0.3).sin_cos();
            let r = 1.1 * u * (1.0 - k * 0.5);
            b.fill(ellipse(x + c * far, y + s * far + 3.8 * u * k * k, r, r), (215, 232, 255), 1.0 - k, Transform::identity());
        }
    }
}

// ------------------------------------------------------------------------------- live ones ---

/// A value that's always on its way to another, with no jolt whenever that changes.
#[derive(Clone, Copy, Default)]
struct Soft {
    v: f32,
    go: f32,
}
impl Soft {
    fn step(&mut self, to: f32, quick: f32, dt: f32) -> f32 {
        let x = self.v - to;
        let c = self.go + quick * x;
        let e = (-quick * dt).exp();
        *self = Soft { v: to + (x + c * dt) * e, go: (self.go - quick * c * dt) * e };
        self.v
    }
}
/// Where a pair that's live is off to: slid over, moved down, its lids, and how much bigger.
#[derive(Clone, Copy, Default)]
struct Goal {
    look: (f32, f32),
    y: f32,
    lid: [f32; 2],
    big: f32,
}
#[derive(Default)]
struct Live {
    each: Vec<[Soft; 6]>,
    /// since they last rested, for the blinks
    t: f32,
}
impl Live {
    /// None once they're all home.
    fn step(&mut self, dt: f32, l: &[Place], goal: Option<Vec<Goal>>) -> Option<Vec<Pose>> {
        if self.each.len() != l.len() {
            self.each = vec![Default::default(); l.len()];
        }
        let done = goal.is_none();
        self.t += dt;
        let out: Vec<Pose> = l.iter().enumerate().map(|(i, p)| {
            let g = goal.as_ref().map_or(Goal::default(), |g| g[i]);
            let quick = [11.0, 16.0, 13.5, 12.0][i % 4];
            let to = [g.look.0, g.look.1, g.y, g.lid[0], g.lid[1], g.big];
            let v: [f32; 6] = std::array::from_fn(|n| self.each[i][n].step(to[n], quick, dt));
            let blink = (self.t + [1.6, 2.6, 0.6, 3.1][i % 4]) % (4.3 + 0.37 * (i % 5) as f32);
            Pose { look: p.look((v[0], v[1])), y: v[2] * p.u, lid: [v[3], v[4]], size: 1.0 + v[5], open: [wink(blink, 4.1); 2], ..STILL }
        }).collect();
        if done && out.iter().all(Pose::resting) {
            *self = Live::default();
            return None;
        }
        Some(out)
    }
}

/// While you type everyone's eyes follow your words, then ride up with the message.
#[derive(Default)]
pub struct Reading {
    live: Live,
    was: Option<(f32, f32)>,
    /// since the caret last moved, if it has
    still: Option<f32>,
    /// since the message went off
    sent: Option<f32>,
}
impl Reading {
    /// `caret`: where the typing is up to in the box, while the field is in use. `sent`: a message has just gone. (The caret
    /// jumping back then isn't typing.) None: they're at rest.
    pub fn tick(&mut self, dt: f32, caret: Option<(f32, f32)>, sent: bool, s: &Shelf) -> Option<Vec<Pose>> {
        let moved = matches!((self.was, caret), (Some(a), Some(b)) if (a.0 - b.0).hypot(a.1 - b.1) > 0.5);
        self.was = caret;
        self.sent = self.sent.map(|t| t + dt * QUICK).filter(|t| *t < 1.6);
        self.still = self.still.map(|t| t + dt).filter(|t| *t < 3.0 && caret.is_some());
        if sent {
            (self.sent, self.still) = (Some(0.0), None);
        } else if moved && self.sent.is_none_or(|t| t > 0.4) {
            (self.sent, self.still) = (None, Some(0.0));
        }
        if self.sent.is_none() && self.still.is_none() && self.live.t == 0.0 {
            return None;
        }
        let l = places(s);
        let goal = if let Some(t) = self.sent {
            Some(l.iter().enumerate().map(|(i, p)| {
                let lag = [0.1, 0.0, 0.05, 0.08][i % 4];
                let look = if t < 0.8 + lag {
                    p.see((s.size.0 * 0.33, s.body.1 - 33.0))
                } else if i == s.picked {
                    (0.0, -2.2)
                } else {
                    p.see(s.mid(s.picked))
                };
                let pop = f32::from(i == s.picked && (0.75..1.1).contains(&t));
                Goal { look, y: -3.4 * pop, big: 0.1 * pop, ..Goal::default() }
            }).collect())
        } else {
            self.still.and(caret).map(|(x, y)| {
                l.iter().enumerate().map(|(i, p)| Goal { look: p.see((if i % 4 == 1 { x + 18.0 } else { x }, y)), y: 1.2, lid: [[0.1, 0.04, 0.12, 0.2][i % 4]; 2], big: 0.0 }).collect()
            })
        };
        self.live.step(dt, &l, goal)
    }
}

/// All Eyes On It: the rest watch the one that's working out an answer. When it lands they all look, then go still.
#[derive(Default)]
pub struct Watching {
    live: Live,
    /// who has it, since when, and since the answer landed
    who: Option<(usize, f32)>,
    landed: Option<(usize, f32)>,
    /// the question marks: whose they are, how long they've been coming, and how much they show
    asks: (usize, f32, Soft),
}
impl Watching {
    /// `landed`: the answer has just come. None: they're at rest.
    pub fn tick(&mut self, dt: f32, thinking: Option<usize>, landed: bool, s: &Shelf) -> Option<Vec<Pose>> {
        let l = places(s);
        let was = self.who.map(|w| w.0);
        self.landed = self.landed.map(|(i, t)| (i, t + dt * QUICK)).filter(|l| l.1 < 1.6);
        self.who = thinking.filter(|i| *i < l.len()).map(|i| (i, self.who.filter(|w| w.0 == i).map_or(0.0, |w| w.1 + dt)));
        if landed {
            self.landed = was.or(thinking).filter(|i| *i < l.len()).map(|i| (i, 0.0));
        }
        if self.who.is_none() && self.landed.is_none() && self.live.t == 0.0 {
            return None;
        }
        let mark = self.who.filter(|_| self.landed.is_none());
        let shown = self.asks.2.step(f32::from(mark.is_some_and(|m| m.0 == self.asks.0)), 11.0, dt);
        self.asks.1 += dt;
        // (the last one's have to be gone first)
        if let Some((i, t)) = mark.filter(|_| shown < 0.02) {
            (self.asks.0, self.asks.1) = (i, t);
        }
        let goal = if let Some((who, t)) = self.landed {
            Some(l.iter().enumerate().map(|(i, p)| {
                let lag = [0.12, 0.04, 0.0, 0.08][i % 4];
                if t < lag || t > 1.45 + lag {
                    return Goal { look: if t < lag && i != who { p.see(s.mid(who)) } else { (0.0, 0.0) }, ..Goal::default() };
                }
                // along the lines of it, there and back
                let (x, y) = p.see((s.size.0 * 0.475, s.body.1 - 43.0));
                let pop = f32::from(i == who && t < 0.35);
                Goal { look: (x * 0.7 + 1.8 * ((t - 0.45) * 5.2).sin() * hold(t, 0.4, 0.8, 1.25, 1.5), y), y: -3.0 * pop, big: 0.13 * pop, ..Goal::default() }
            }).collect())
        } else {
            self.who.map(|(who, t)| l.iter().enumerate().map(|(i, p)| {
                if i == who {
                    let (s, c) = ((t * 1.9 - 0.5).sin(), (t * 1.9).cos());
                    return Goal { look: (3.2 * s, -2.6 + 1.1 * c), lid: [0.2, 0.06], ..Goal::default() };
                }
                let one = p.see((l[who].x, l[who].y - 4.0));
                let peer = glance(i, t, who, &l);
                Goal { look: peer.unwrap_or(one), y: if peer.is_some() { -1.3 } else { 0.0 }, ..Goal::default() }
            }).collect())
        };
        self.live.step(dt, &l, goal)
    }
    /// The question marks that come off the one that's thinking.
    pub fn art(&self, b: &mut Brush, s: &Shelf, looks: &[Eyes]) {
        let (who, t, show) = self.asks;
        let l = places(s);
        let (Some(p), Some(look)) = (l.get(who).filter(|_| show.v > 0.01), looks.get(who)) else { return };
        let room = l.get(who + 1).filter(|o| o.row == p.row).map_or(44.0 * p.u, |o| p.room(o));
        let k = b.at.sx;
        for (n, (x, size)) in [(0.3, 9.0), (0.5, 11.0), (0.36, 9.0)].into_iter().enumerate() {
            let on = t - 0.35 - [0.0, 0.55, 1.1][n];
            if on < 0.0 {
                continue;
            }
            let v = on % 1.65 / 1.65;
            let size = size * p.u;
            let x = p.x + p.half + x * room - 0.27 * size + 1.5 * p.u * (v * 5.0 + n as f32).sin();
            let y = p.y + p.u * (14.0 - 22.0 * sm(v * 0.85, 0.0, 1.0));
            let ink = solid(look.col, 0.9 * (PI * v).sin() * cl(show.v));
            crate::gfx::words(&mut b.pm.as_mut(), "?", true, size * k, b.at.tx + x * k, b.at.ty + y * k, &ink);
        }
    }
}
/// Every so often two of those that watch look at one another.
fn glance(i: usize, t: f32, who: usize, l: &[Place]) -> Option<(f32, f32)> {
    let (n, turn) = ((t / 5.2) as u32, t % 5.2);
    let rest: Vec<usize> = (0..l.len()).filter(|k| *k != who).collect();
    if rest.len() < 2 || !(1.95..2.7).contains(&turn) {
        return None;
    }
    let a = (rnd(who as u32, n) * rest.len() as f32) as usize % rest.len();
    let (a, b) = (rest[a], rest[(a + 1) % rest.len()]);
    let o = if i == a { l[b] } else if i == b { l[a] } else { return None };
    let (x, y) = l[i].see((o.x, o.y));
    Some((x, y - 2.6))
}

// ------------------------------------------------------------------------- drawing the eyes ---

/// How far each eye leans in the Flow style, in degrees.
const LEAN: [f32; 2] = [15.0, 10.0];
/// Eyes as `spring::find` finds them (the room they take up) turned into the eyes themselves, for `Shelf::rest`: in the Flow
/// style they lean.
pub fn leaning(look: Eyes, room: [Eye; 2]) -> [Eye; 2] {
    if look.theme != 2 || look.upright {
        return room;
    }
    std::array::from_fn(|i| {
        let (e, (sn, cs)) = (room[i], LEAN[i].to_radians().sin_cos());
        let (p, q, two) = ((e.w / 2.0).powi(2), (e.h / 2.0).powi(2), cs * cs - sn * sn);
        let a = ((p * cs * cs - q * sn * sn) / two).max(0.0).sqrt().clamp(e.w * 0.2, e.w / 2.0);
        let b = ((q * cs * cs - p * sn * sn) / two).max(0.0).sqrt().max(a * 0.5);
        Eye { w: 2.0 * a, h: 2.0 * b, rot: LEAN[i], ..e }
    })
}
/// A pair in the face style's shape and colour, `bright` of the way lit, with the pose's smile and lids cut out of it.
/// `eyes` are that pose's.
pub fn pair(b: &mut Brush, look: Eyes, eyes: [Eye; 2], p: &Pose, bright: f32) {
    let dim = |c: u8| (c as f32 * cl(bright)).round() as u8;
    let col = solid((dim(look.col.0), dim(look.col.1), dim(look.col.2)), 1.0);
    for (i, e) in eyes.into_iter().enumerate() {
        // closing, it straightens up as it gets flat
        let rot = p.tilt + (e.rot - p.tilt) * cl(p.open[i]);
        let turned = Transform::from_translate(e.x, e.y).pre_concat(Transform::from_rotate(rot));
        let (a, h) = (e.w / 2.0, e.h / 2.0);
        let round = a.min(h) * if look.theme == 1 { 0.45 } else { 1.0 };
        let hole = match look.theme {
            0 => Some((a * 0.44, h * 0.4)),
            1 => Some((a * 0.18, h * 0.68)),
            _ => None,
        }.and_then(|(a, h)| pill(-a, -h, 2.0 * a, 2.0 * h, a.min(h)));
        let Some(shape) = (if look.theme == 2 { ellipse(0.0, 0.0, a, h) } else { pill(-a, -h, 2.0 * a, 2.0 * h, round) }) else { continue };
        let draw = |pm: &mut Pixmap, at: Transform| {
            pm.fill_path(&shape, &col, FillRule::Winding, at, None);
            if let Some(q) = &hole {
                pm.fill_path(q, &solid((0, 0, 0), 1.0), FillRule::Winding, at, None);
            }
        };
        let (lid, happy) = (cl(p.lid[i]), cl(p.happy));
        if lid < 0.002 && happy < 0.002 {
            draw(b.pm, b.at.pre_concat(turned));
            continue;
        }
        // on a little picture of its own, so that what's cut away shows what was behind
        let (k, far) = (b.at.sx, a.max(h) + 1.5);
        let (x, y) = ((b.at.tx + (e.x - far) * k).floor(), (b.at.ty + (e.y - far) * k).floor());
        let side = (2.0 * far * k).ceil() as u32 + 1;
        let Some(mut own) = Pixmap::new(side, side) else { continue };
        let at = b.at.post_translate(-x, -y);
        draw(&mut own, at.pre_concat(turned));
        let cut = Paint { blend_mode: BlendMode::DestinationOut, anti_alias: true, ..Paint::default() };
        let level = at.pre_concat(Transform::from_translate(e.x, e.y)).pre_concat(Transform::from_rotate(p.tilt));
        let mut take = |p: Option<Path>| {
            if let Some(p) = p {
                own.fill_path(&p, &cut, FillRule::Winding, level, None);
            }
        };
        if lid >= 0.002 {
            take(lid_over(a, h, lid));
        }
        if happy >= 0.002 {
            let (top, tall) = (mix(h + 0.33 * a, -0.1 * h, happy), 1.75 * a);
            take(ellipse(0.0, top + tall, 1.4 * a, tall));
        }
        b.pm.draw_pixmap(x as i32, y as i32, own.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
}
/// What an upper lid hides: down to a soft curve.
fn lid_over(a: f32, h: f32, lid: f32) -> Option<Path> {
    let edge = mix(-h - 0.2 * a, 0.4 * h, lid);
    let (wide, top) = (4.4 * a, -h - 3.0 * a);
    let mut b = PathBuilder::new();
    b.move_to(-wide, top);
    b.line_to(wide, top);
    b.line_to(wide, edge);
    b.quad_to(0.0, edge + 0.36 * a * lid, -wide, edge);
    b.close();
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    const COLS: [(u8, u8, u8); 8] = [(246, 246, 248), (143, 178, 255), (123, 227, 173), (245, 188, 93), (198, 166, 255), (255, 158, 140), (120, 214, 255), (246, 226, 110)];
    fn looks(n: usize, theme: u8) -> Vec<Eyes> {
        (0..n).map(|i| Eyes { theme, col: COLS[i % 8], upright: false }).collect()
    }
    /// The shelf as chat.rs lays it out. `up`: how picked each one is.
    fn shelf(n: usize, wide: f32, up: impl Fn(usize) -> f32, picked: usize) -> Shelf {
        let room = wide - 36.0;
        let row = n.div_ceil(n.div_ceil((room / 60.0) as usize));
        let w = room / row as f32;
        let rest = (0..n).map(|i| {
            let (x, y) = (18.0 + ((i % row) as f32 + 0.5) * w, 91.0 + (i / row) as f32 * 84.0);
            let k = (67.0 + 29.0 * up(i)).min(w) / 67.0;
            leaning(looks(1, 2)[0], [-1.0, 1.0].map(|s| Eye { x: x + s * 11.5 * k, y, w: 15.5 * k, h: 21.0 * k, rot: 0.0 }))
        }).collect();
        let head = 200.0 + if n > row { 84.0 } else { 0.0 };
        Shelf { rest, row, picked, size: (wide, 578.0), body: (head, 472.0), button: (38.0, 523.0) }
    }
    fn sized(n: usize, wide: f32) -> Shelf {
        shelf(n, wide, |i| f32::from(i == n / 2), n / 2)
    }
    /// The room a pair takes up: left, top, right, bottom.
    fn room(e: &[Eye; 2]) -> [f32; 4] {
        let r = e.map(|e| {
            let ((s, c), a, b) = (e.rot.to_radians().sin_cos(), e.w / 2.0, e.h / 2.0);
            let (w, h) = ((a * c).hypot(b * s), (a * s).hypot(b * c));
            [e.x - w, e.y - h, e.x + w, e.y + h]
        });
        [r[0][0].min(r[1][0]), r[0][1].min(r[1][1]), r[0][2].max(r[1][2]), r[0][3].max(r[1][3])]
    }
    fn all_shapes(mut f: impl FnMut(&Shelf, &str)) {
        for n in 2..=8 {
            for wide in [360.0, 400.0, 480.0, 700.0] {
                f(&sized(n, wide), &format!("{n} in {wide}"));
            }
        }
    }
    /// One played through at 60 steps a second.
    fn played(n: u8, how: &How, name: &str, at_rest: impl Fn(f32) -> Shelf) {
        let s = at_rest(0.0);
        let long = length(n, &s);
        let mut was: Option<(Vec<[Eye; 2]>, Vec<(f32, f32)>, bool)> = None;
        for f in 0..=(long * 60.0).ceil() as u32 {
            let t = f as f32 / 60.0;
            let s = at_rest(t);
            let (poses, u, under) = (at(n, t, &s, how), places(&s)[0].u, n == 3 && below(t));
            if f == 0 || t >= long {
                assert!(poses.iter().all(Pose::resting), "{n}, {name}: not at rest at {t}: {poses:?}");
            }
            let now: Vec<[Eye; 2]> = poses.iter().zip(&s.rest).map(|(p, e)| p.eyes(e)).collect();
            let mut r: Vec<_> = now.iter().map(room).collect();
            if n == DUCKS {
                // (what shows of them)
                for (i, a) in r.iter_mut().enumerate() {
                    a[3] = a[3].min(above(i, &s).1);
                    a[1] = a[1].min(a[3]);
                }
            }
            for (i, a) in r.iter().enumerate() {
                if a[1] >= a[3] {
                    continue;
                }
                if under {
                    assert!(a[0] > 2.0 && a[2] < s.size.0 - 2.0, "{n}, {name}: {i} out of the box at {t}");
                } else if n != 3 {
                    let y = s.mid(i).1;
                    assert!(a[0] > 2.0 && a[2] < s.size.0 - 2.0 && a[1] > y - 29.0 && a[3] < y + 22.5, "{n}, {name}: {i} is out of its place at {t}: {a:?}");
                }
                for (j, b) in r.iter().enumerate().skip(i + 1) {
                    let apart = (a[0] - b[2]).max(b[0] - a[2]).max(a[1] - b[3]).max(b[1] - a[3]);
                    assert!(apart > -0.6 || n == 3 && !under, "{n}, {name}: {i} and {j} overlap by {} at {t}", -apart);
                }
            }
            // (those far apart have further to go, and one that knocks stops short)
            let wide = if matches!(n, 1 | 13) || n == DUCKS && places(&s).len() > 2 { (places(&s)[0].room(&places(&s)[1]) / 44.0).sqrt().max(1.0) } else { 1.0 };
            let most = if n == 3 { (18.0, 4.0) } else if n == 13 { (4.6 * u * wide, 2.2 * u) } else { (4.6 * u * wide, 1.1 * u) };
            let mut steps = vec![];
            if let Some((before, last, _)) = was.as_ref().filter(|w| w.2 == under) {
                for (i, (a, b)) in now.iter().flatten().zip(before.iter().flatten()).enumerate() {
                    let step = (a.x - b.x, a.y - b.y);
                    assert!(step.0.hypot(step.1) < most.0, "{n}, {name}: eye {i} jumps {step:?} at {t}");
                    if let Some(l) = last.get(i) {
                        assert!((step.0 - l.0).hypot(step.1 - l.1) < most.1, "{n}, {name}: eye {i} jerks {l:?} to {step:?} at {t}");
                    }
                    assert!((a.w - b.w).abs().max((a.h - b.h).abs()) < places(&s)[i / 2].far / 3.0, "{n}, {name}: eye {i} snaps at {t}");
                    steps.push(step);
                }
            }
            was = Some((now, steps, under));
        }
    }
    #[test]
    fn grp_shelf_smooth() {
        all_shapes(|s, name| {
            let n = s.rest.len();
            for k in [2, 3, 4, 6] {
                assert!(fits(k, s));
                for who in 0..if k == 2 { n } else { 1 } {
                    played(k, &How { who, ..How::default() }, &format!("{name}, {who}"), |_| sized(n, s.size.0));
                }
            }
            for k in 10..=15 {
                assert!(fits(k, s));
                for seed in 0..4 {
                    played(k, &How { seed: seed * 977 + 5, ..How::default() }, &format!("{name}, {seed}"), |_| sized(n, s.size.0));
                }
            }
            for (from, to) in (0..n).flat_map(|a| (0..n).map(move |b| (a, b))).filter(|(a, b)| a != b) {
                let how = How { from, to, ..How::default() };
                played(1, &how, &format!("{name}, {from} to {to}"), |t| {
                    let (a, b, _) = picked(t, s, &how);
                    shelf(n, s.size.0, |i| if i == from { a } else if i == to { b } else { 0.0 }, to)
                });
                let end = picked(length(1, s), s, &how);
                assert!(end.0 < 0.001 && end.1 > 0.999 && end.2 > 0.999, "{name}: {end:?}");
            }
        });
    }
    /// Far apart, in the widest box there can be, it's still worked out in a moment.
    #[test]
    fn grp_shelf_wide() {
        let from = std::time::Instant::now();
        for n in 2..=8 {
            let s = sized(n, 1000.0);
            for seed in 0..12 {
                let g = game(&rows(&s)[0], &places(&s), seed);
                assert!((0..n).all(|i| g.hits.iter().any(|h| h.who == i)), "{n}, {seed}: someone's left out");
            }
        }
        assert!(from.elapsed().as_millis() < 4000, "{:?}", from.elapsed());
    }
    #[test]
    fn grp_shelf_bubble() {
        let (mut close, mut games) = (0, 0);
        all_shapes(|s, name| {
            assert!(fits(5, s));
            for seed in 0..12 {
                let how = How { seed, ..How::default() };
                played(5, &how, &format!("{name}, {seed}"), |_| sized(s.rest.len(), s.size.0));
                let mut all = 0;
                for w in rows(s) {
                    let l = places(&w.shelf);
                    let g = game(&w, &l, seed);
                    assert!((0..l.len()).all(|i| g.hits.iter().any(|h| h.who == i)), "{name}: someone's left out");
                    all += l.len();
                    let (r, mut was) = (ROUND * g.u, g.at(0.0));
                    for f in 0..=(g.pop * 60.0) as u32 {
                        let t = f as f32 / 60.0;
                        let (x, y) = g.at(t);
                        assert!((x - was.0).hypot(y - was.1) < 4.8 + 3.6 * apart(&l[0], &l[1]).max(1.0), "{name}, {seed}: the bubble jumps at {t}: {:?}", (x - was.0, y - was.1));
                        // (it's never over the names above it, either)
                        assert!(x > r + 1.0 && x < s.size.0 - r - 1.0 && y > roof(x, g.u, w.under) - 2.5, "{name}, {seed}: the bubble's at {x}, {y} at {t}");
                        was = (x, y);
                        games += 1;
                        for (p, e) in at(5, w.t + t, s, &how).iter().zip(&s.rest) {
                            let m = p.eyes(e);
                            close += u32::from(m.iter().any(|e| ((x - e.x) / (e.w / 2.0 + r)).hypot((y - e.y) / (e.h / 2.0 + r)) < 0.86));
                        }
                    }
                }
                assert_eq!(all, s.rest.len());
            }
        });
        assert!(close * 100 < games, "the bubble's in somebody's eyes {close} times in {games}");
    }
    #[test]
    fn grp_shelf_heaves() {
        all_shapes(|s, name| {
            let (mut was, mut t) = (0.0, 0.0);
            while t < length(3, s) {
                let up = lift(t, s);
                assert!((-1.2..20.0).contains(&(up - was)), "{name}: the words jump at {t}");
                if below(t) && up > 1.0 {
                    for (p, e) in at(3, t, s, &How::default()).iter().zip(&s.rest) {
                        let gap = room(&p.eyes(e))[1] - (s.body.1 - 10.0 - up);
                        assert!((0.0..4.0).contains(&gap), "{name}: {gap} between the eyes and the words at {t}");
                    }
                }
                (was, t) = (up, t + 1.0 / 60.0);
            }
            assert!(was > s.body.1 - 10.0 - s.body.0, "{name}: some of the words are left");
        });
    }
    /// The live ones, with everything happening at awkward moments.
    #[test]
    fn grp_shelf_live() {
        for hz in [60.0f32, 144.0, 25.0] {
            all_shapes(|s, name| {
                let l = places(s);
                let ok = |was: &mut Vec<Pose>, now: Option<Vec<Pose>>, t: f32| {
                    let now = now.unwrap_or(vec![STILL; l.len()]);
                    for (i, (a, b)) in now.iter().zip(&*was).enumerate() {
                        let (a, b) = (a.eyes(&s.rest[i]), b.eyes(&s.rest[i]));
                        let far = (a[0].x - b[0].x).hypot(a[0].y - b[0].y);
                        assert!(far < 2.2 * 60.0 / hz, "{name}, {hz}: {i} jumps {far} at {t}");
                    }
                    *was = now;
                };
                let (mut r, mut w) = (Reading::default(), Watching::default());
                let (mut a, mut b) = (vec![STILL; l.len()], vec![STILL; l.len()]);
                let mut woke = (false, false);
                for f in 0..(hz * 24.0) as u32 {
                    let t = f as f32 / hz;
                    let one = |at: f32| t >= at && t - at < 1.0 / hz;
                    // typed over two lines, sent, and typed again before they're done
                    let caret = (t > 1.0 && t < 14.0).then(|| if t < 4.0 { (84.0 + (t * 9.0).floor() * 7.0 % 220.0, 543.0) } else if t < 4.7 { (84.0, 543.0) } else { (84.0 + (t.min(8.0) * 9.0).floor() * 5.0 % 220.0, 543.0) });
                    let p = r.tick(1.0 / hz, caret, one(4.0), s);
                    woke.0 |= p.is_some();
                    assert!(p.is_none() || t > 1.0 && t < 13.0, "{name}: reading at {t}");
                    ok(&mut a, p, t);
                    let who = if t > 1.0 && t < 9.0 { Some(0) } else if t > 9.3 && t < 10.0 { Some(1) } else { None };
                    let p = w.tick(1.0 / hz, who, one(9.0) || one(10.0), s);
                    woke.1 |= p.is_some();
                    assert!(p.is_none() || t > 1.0 && t < 13.5, "{name}: watching at {t}");
                    ok(&mut b, p, t);
                }
                assert!(woke.0 && woke.1);
            });
        }
    }

    // ---- pictures: `GRPSHOTS=folder` saves a sheet of moments for each
    fn png(pm: &Pixmap) -> Vec<u8> {
        let crc = |d: &[u8]| !d.iter().fold(!0u32, |c, b| (0..8).fold(c ^ *b as u32, |c, _| if c & 1 == 1 { 0xEDB8_8320 ^ c >> 1 } else { c >> 1 }));
        let (w, h) = (pm.width(), pm.height());
        let raw: Vec<u8> = pm.data().chunks_exact(w as usize * 4).flat_map(|r| std::iter::once(0).chain(r.iter().copied())).collect();
        let mut z = vec![0x78, 1];
        for (i, c) in raw.chunks(65535).enumerate() {
            z.push(u8::from((i + 1) * 65535 >= raw.len()));
            z.extend((c.len() as u16).to_le_bytes());
            z.extend((!(c.len() as u16)).to_le_bytes());
            z.extend(c);
        }
        let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), v| ((a + *v as u32) % 65521, (b + a + *v as u32) % 65521));
        z.extend((b << 16 | a).to_be_bytes());
        let head = [&w.to_be_bytes()[..], &h.to_be_bytes(), &[8, 6, 0, 0, 0]].concat();
        let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
        for (name, d) in [(b"IHDR", head), (b"IDAT", z), (b"IEND", vec![])] {
            out.extend((d.len() as u32).to_be_bytes());
            let d = [&name[..], &d].concat();
            out.extend(&d);
            out.extend(crc(&d).to_be_bytes());
        }
        out
    }
    /// The box round it, plainly: what's behind the eyes, the names, and how far the words have gone.
    fn behind(b: &mut Brush, s: &Shelf, up: f32) {
        let id = Transform::identity();
        b.fill(pill(0.0, 0.0, s.size.0, s.size.1, 20.0), (0, 0, 0), 1.0, id);
        b.fill(pill(1.0, s.body.0, s.size.0 - 2.0, s.body.1 - s.body.0, 0.1), (22, 23, 29), 1.0, id);
        for i in 0..6 {
            let y = s.body.1 - 24.0 - i as f32 * 24.0 - up;
            if y > s.body.0 && i > 0 || y > s.body.0 {
                b.fill(pill(61.0, y, 220.0 - (i * 37 % 90) as f32, 12.0, 3.0), (232, 233, 238), 0.7, id);
            }
        }
        b.fill(pill(20.0, 16.0, 100.0, 18.0, 3.0), (90, 70, 200), 1.0, id);
        b.fill(pill(20.0, 45.0, 90.0, 11.0, 3.0), (90, 92, 100), 1.0, id);
        b.fill(pill(66.0, 523.0, s.size.0 - 132.0, 40.0, 20.0), (38, 40, 50), 1.0, id);
        for (i, p) in places(s).iter().enumerate() {
            b.fill(pill(p.x - 22.0, p.y + 22.0, 44.0, 9.0, 3.0), if i == s.picked { (255, 255, 255) } else { (120, 122, 130) }, 1.0, id);
        }
    }
    fn sheet(name: &str, dir: &str, across: usize, down: usize, (w, h): (f32, f32), k: f32, mut each: impl FnMut(usize, &mut Pixmap)) {
        let (cw, ch) = ((w * k) as u32 + 6, (h * k) as u32 + 6);
        let mut all = Pixmap::new(cw * across as u32, ch * down as u32).unwrap();
        all.fill(tiny_skia::Color::from_rgba8(70, 76, 92, 255));
        for i in 0..across * down {
            let mut pm = Pixmap::new(cw - 6, ch - 6).unwrap();
            each(i, &mut pm);
            all.draw_pixmap(((i % across) as u32 * cw) as i32, ((i / across) as u32 * ch) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        std::fs::write(format!("{dir}/{name}.png"), png(&all)).unwrap();
    }
    fn show(b: &mut Brush, s: &Shelf, poses: &[Pose], looks: &[Eyes], bright: impl Fn(usize) -> f32) {
        for (i, p) in poses.iter().enumerate() {
            pair(b, looks[i], p.eyes(&s.rest[i]), p, bright(i));
        }
    }
    #[test]
    fn grp_shelf_pictures() {
        let Ok(dir) = std::env::var("GRPSHOTS") else { return };
        let k = 1.5;
        for (n, many, wide, theme) in [(1, 4, 400.0, 2), (2, 4, 400.0, 2), (3, 4, 400.0, 2), (3, 8, 400.0, 2), (4, 4, 400.0, 2), (4, 8, 400.0, 2), (5, 4, 400.0, 2), (5, 7, 480.0, 2), (6, 4, 400.0, 2), (6, 7, 400.0, 2), (2, 5, 360.0, 0), (4, 3, 360.0, 1),
            (5, 8, 400.0, 2)].into_iter().chain((10..=15).flat_map(|n| [3, 5, 8].map(|many| (n, many, 400.0, 2)))) {
            let how = How { seed: 7, from: 2, to: if many == 4 { 0 } else { 1 }, who: many / 2 };
            let still = sized(many, wide);
            let looks = looks(many, theme);
            let (h, across, down) = if n == 3 { (578.0, 8, 3) } else if many > still.row { (250.0, 5, 6) } else { (140.0, 5, 8) };
            sheet(&format!("{n}-{many}-{theme}"), &dir, across, down, (wide, h), if n == 3 { 0.75 } else { k }, |i, pm| {
                let k = pm.width() as f32 / wide;
                let t = length(n, &still) * i as f32 / (across * down - 1) as f32;
                let lit = |i: usize| if n == 1 { let (a, b, _) = picked(t, &still, &how); if i == how.from { a } else if i == how.to { b } else { 0.0 } } else { f32::from(i == many / 2) };
                let s = shelf(many, wide, lit, many / 2);
                let up = if n == 3 { lift(t, &s) } else { 0.0 };
                let mut plain = pm.clone();
                behind(&mut Brush::new(&mut plain, k, 0.0, 0.0), &s, up);
                *pm = plain.clone();
                let poses = at(n, t, &s, &how);
                for (i, p) in poses.iter().enumerate() {
                    pair(&mut Brush::new(pm, k, 0.0, 0.0), looks[i], p.eyes(&s.rest[i]), p, 0.8 + 0.2 * lit(i));
                }
                if n == 3 || n == DUCKS {
                    // (kept to where they show)
                    let mut kept = plain.clone();
                    for i in 0..many {
                        let mut one = plain.clone();
                        pair(&mut Brush::new(&mut one, k, 0.0, 0.0), looks[i], poses[i].eyes(&s.rest[i]), &poses[i], 0.8 + 0.2 * lit(i));
                        let (a, b) = if n == 3 { seen(i, t, &s) } else { above(i, &s) };
                        let w = pm.width() as usize * 4;
                        let rows = (a * k) as usize * w..(b * k) as usize * w;
                        for (to, (from, was)) in kept.data_mut()[rows.clone()].iter_mut().zip(one.data()[rows.clone()].iter().zip(&plain.data()[rows])) {
                            if from != was {
                                *to = *from;
                            }
                        }
                    }
                    *pm = kept;
                }
                art(n, &mut Brush::new(pm, k, 0.0, 0.0), t, &s, &how, &looks);
            });
        }
        let (s, looks) = (sized(4, 400.0), looks(4, 2));
        let (mut r, mut w) = (Reading::default(), Watching::default());
        let mut frames = vec![];
        for f in 0..=60 * 10 {
            let t = f as f32 / 60.0;
            let a = r.tick(1.0 / 60.0, Some((84.0 + 40.0 * ((t * 1.5).floor()).min(6.0), 543.0)), f == 300, &s);
            let b = w.tick(1.0 / 60.0, (t < 6.0).then_some(2), f == 360, &s);
            if f % 24 == 0 && frames.len() < 24 {
                let mut pm = Pixmap::new(600, 210).unwrap();
                let mut brush = Brush::new(&mut pm, k, 0.0, 0.0);
                behind(&mut brush, &s, 0.0);
                w.art(&mut brush, &s, &looks);
                show(&mut brush, &s, &b.unwrap_or(vec![STILL; 4]), &looks, |i| 0.8 + 0.2 * f32::from(i == 2));
                let mut two = Pixmap::new(600, 210).unwrap();
                let mut brush = Brush::new(&mut two, k, 0.0, 0.0);
                behind(&mut brush, &s, 0.0);
                show(&mut brush, &s, &a.unwrap_or(vec![STILL; 4]), &looks, |i| 0.8 + 0.2 * f32::from(i == 2));
                frames.push((two, pm));
            }
        }
        sheet("live", &dir, 6, 8, (400.0, 140.0), k, |i, pm| *pm = if i < 24 { frames[i].0.clone() } else { frames[i - 24].1.clone() });
        // how long eight of them take at 200%, with the smile and the lids
        let s = sized(8, 700.0);
        let mut pm = Pixmap::new(1400, 1156).unwrap();
        let from = std::time::Instant::now();
        for f in 0..200 {
            let poses = at(4, f as f32 / 40.0, &s, &How::default());
            show(&mut Brush::new(&mut pm, 2.0, 0.0, 0.0), &s, &poses, &super::tests::looks(8, 2), |_| 0.8);
        }
        println!("eight pairs: {:?} a frame", from.elapsed() / 200);
        let from = std::time::Instant::now();
        (0..20).for_each(|n| drop(Game::best(n, &rows(&s)[0], &places(&s))));
        println!("a game: {:?}", from.elapsed() / 20);
    }
}
