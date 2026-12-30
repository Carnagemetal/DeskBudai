//! How joined Companions open and close the side bar of the chat box they share. Two rows do the same thing at the same
//! time, each along its own row; only the pile and the column are made of both.

use super::{Pose, STILL, Shelf, cl, mix, ph, sm};
use crate::acts::{Brush, Eye, ellipse, line, pill};
use crate::chat::SIDE_W;
use std::f32::consts::{PI, TAU};
use tiny_skia::{PathBuilder, Transform};

const STOMP: u8 = 0;
const BARGE: u8 = 1;
const LOOK: u8 = 2;
const WAVE: u8 = 3;
const TUG: u8 = 4;
const MAGNET: u8 = 5;
const HAUL: u8 = 6;
const BREATH: u8 = 7;
const WIND: u8 = 8;
pub const BUILT: &[u8] = &[STOMP, BARGE, LOOK, WAVE, TUG, MAGNET, HAUL, BREATH, WIND];

/// How far the side bar's button goes down when it's pressed, in pixels: the pile goes down with it.
pub const DOWN: f32 = 6.0;
const ROPE: (u8, u8, u8) = (240, 241, 246);

pub fn opens(n: u8) -> bool {
    n <= WAVE
}
/// There's room for it.
pub fn fits(n: u8, s: &Shelf) -> bool {
    let a = Team::new(s);
    (2..=8).contains(&a.l.len())
        && match n {
            STOMP => Pile::new(&a, s).high > 24.0 * a.u,
            HAUL => a.l.iter().all(|p| p.ry * 2.0 + 4.0 < column(&a, s).1),
            _ => true,
        }
}
/// How long it takes, in seconds.
pub fn length(n: u8, s: &Shelf) -> f32 {
    end(n, &Team::new(s), s) / pace(n)
}

/// How everything is at a moment.
pub struct Moved {
    /// how far the side bar is out, 0 to 1
    pub out: f32,
    pub poses: Vec<Pose>,
    /// how far its button is pressed, 0 to 1
    pub press: f32,
    /// the window is knocked this far
    pub knock: (f32, f32),
    /// what's on the side bar has faded, 0 to 1
    pub fade: f32,
}
pub fn at(n: u8, t: f32, s: &Shelf) -> Moved {
    let a = Team::new(s);
    let t = (t * pace(n)).clamp(0.0, end(n, &a, s));
    let mut m = Moved { out: 0.0, poses: vec![], press: 0.0, knock: (0.0, 0.0), fade: 0.0 };
    // (each one's place along its row sets when it's their turn, over no longer than four of them would take)
    let turn = |c: usize, each: f32| c as f32 * a.each(each);
    match n {
        STOMP => stomp(&mut m, t, &a, s),
        BARGE => barge(&mut m, t, &a, s),
        LOOK => {
            m.poses = a.each_one(|q, p| {
                let d = turn(q.col, 0.05);
                let k = sm(t, d, 0.5 + d) * (1.0 - sm(t, 1.05 + d * 0.6, 1.7 + d * 0.6));
                (p.x, p.gap, p.wide) = (-14.0 * a.u * k, 1.0 - 0.07 * k, 1.0 - 0.05 * k);
                q.glance(p, -0.9 * k);
            });
            m.out = shove(t, 0.34, 1.3);
        }
        WAVE => {
            m.poses = a.each_one(|q, p| {
                let s = turn(a.row - 1 - q.col, 0.19);
                let k = ph(t, s, s + 0.95);
                p.y = -15.0 * a.u * (PI * sm(k, 0.0, 1.0)).sin().powi(2);
                p.x = -a.u * track(k, &[(0.0, 0.0, 0.0), (0.55, if q.col > 0 { 9.0 } else { 13.0 }, 0.0), (1.0, 0.0, 0.0)]);
                p.tilt = 5.0 * (TAU * sm(k, 0.0, 1.0)).sin();
            });
            let hit = breaks(&a);
            m.out = shove(t, hit, hit + 0.85);
        }
        TUG => {
            let pull = sm(t, 0.88, 1.2) * (1.0 - sm(t, 1.4, 1.95));
            m.poses = a.each_one(|q, p| {
                p.x = tugged(t, &a);
                p.tilt = 5.0 * pull - 3.0 * sm(t, 0.5, 0.88) * (1.0 - sm(t, 0.88, 1.1));
                q.glance(p, -0.7 * sm(t, 0.05, 0.35) * (1.0 - sm(t, 1.3, 1.9)));
            });
            m.out = 1.0 - sm(t, 0.92, 1.72);
        }
        MAGNET => {
            let on = sm(t, 0.0, 0.62) * (1.0 - sm(t, 1.72, 2.55));
            let pull = sm(t, MAG + 0.38, MAG + 0.7) * (1.0 - sm(t, MAG + 0.85, MAG + 1.35));
            let mut next = 0.0;
            m.poses = a.each_one(|q, p| {
                // closed up behind the magnet, one after another
                let spot = if q.col == 0 { 48.0 * a.u + q.half } else { next + q.half };
                next = spot + q.half + 11.0 * a.u;
                let s = MAG - 0.24 + turn(a.row - 1 - q.col, 0.1);
                p.size = 1.0 + 0.1 * bump(t, s, s + 0.42);
                p.x = (spot - q.mid.0) * on + 5.0 * a.u * pull;
                p.tilt = 3.0 * pull;
                q.glance(p, -0.7 * sm(t, 0.1, 0.5) * (1.0 - sm(t, 1.6, 2.2)));
            });
            m.out = drawn(t);
        }
        HAUL => {
            m.out = hauled(t);
            let (go, back) = (sm(t, 0.0, 0.86), sm(t, 1.66, 2.55));
            let pull = sm(t, 0.9, 1.2) * (1.0 - sm(t, 1.3, 1.75));
            let (mid, each) = column(&a, s);
            let k = go * (1.0 - back);
            // with little room they go down sooner than across, so nobody's in the way
            let down = 1.0 - (1.0 - k).powf(if each < 70.0 { 1.6 } else { 1.0 });
            let mut i = -(a.l.len() as f32 - 1.0) / 2.0;
            m.poses = a.each_one(|q, p| {
                p.x = (-SIDE_W * m.out + 16.0 + q.half + 4.0 * pull - q.mid.0) * k;
                p.y = (mid + each * i - q.mid.1) * down;
                p.tilt = 5.0 * pull * k;
                i += 1.0;
            });
            m.fade = sm(t, 0.08, 0.5);
        }
        BREATH => {
            let k = sm(t, 0.0, 1.1) * (1.0 - sm(t, 1.15, 2.15));
            m.poses = a.each_one(|_, p| (p.size, p.y) = (1.0 + 0.2 * k, -5.0 * a.u * k));
            m.out = 1.0 - sm(t, 0.12, 1.12);
        }
        _ => {
            m.poses = a.each_one(|q, p| {
                let d = turn(q.col, 0.04);
                let small = sm(t, d, 0.4 + d) * (1.0 - sm(t, 1.4 + d, 1.8 + d));
                let k = sm(t, 0.1 + d, 1.65 + d);
                // (told as the shorter way round, so whatever takes over never unwinds it)
                p.turn = if k > 0.5 { k - 1.0 } else { k };
                (p.size, p.y) = (1.0 - 0.16 * small, -2.0 * a.u * small);
            });
            m.out = 1.0 - sm(t, 0.22, 1.62);
        }
    }
    m.out = cl(m.out);
    m
}

/// How much faster it goes than it was filmed.
fn pace(n: u8) -> f32 {
    if n == STOMP { 1.0 } else { 1.15 }
}
/// When it's all done, by the film's clock.
fn end(n: u8, a: &Team, s: &Shelf) -> f32 {
    match n {
        STOMP => Pile::new(a, s).end,
        BARGE => Relay::new(a, s).out + 1.05,
        LOOK => 1.8,
        WAVE => breaks(a) + 0.87,
        TUG => 2.5,
        BREATH => 2.15,
        WIND => 1.92,
        _ => 2.55,
    }
}

// ------------------------------------------------------------------------------- the sums ---

/// One pair at rest: its middle, how far it reaches to the side and up from there, how far apart the eyes are, its place.
struct One {
    mid: (f32, f32),
    half: f32,
    ry: f32,
    far: f32,
    col: usize,
}
impl One {
    /// Looking left or right without going any further: the look's own slide is taken off again.
    fn glance(&self, p: &mut Pose, k: f32) {
        p.look.0 = k;
        p.x -= k * self.far * 0.27;
        p.lean = 1.0 - 0.5 * k.abs();
    }
}
struct Team {
    l: Vec<One>,
    row: usize,
    /// the eyes' size beside the film's
    u: f32,
}
impl Team {
    fn new(s: &Shelf) -> Team {
        let row = s.row.clamp(1, s.rest.len().max(1));
        let l: Vec<One> = s.rest.iter().enumerate().map(|(i, e)| {
            let (mid, r) = (s.mid(i), around(e));
            One { mid, half: (r.2 - mid.0).max(mid.0 - r.0), ry: e[0].h.max(e[1].h) / 2.0, far: (e[1].x - e[0].x).abs(), col: i % row }
        }).collect();
        let u = l.iter().fold(f32::MAX, |m, p| m.min(p.half)) / 20.0;
        Team { u: u.clamp(0.4, 2.5), l, row }
    }
    fn each_one(&self, mut f: impl FnMut(&One, &mut Pose)) -> Vec<Pose> {
        self.l.iter().map(|q| {
            let mut p = STILL;
            f(q, &mut p);
            p
        }).collect()
    }
    /// The time between one and the next along a row: more than four take no longer than four.
    fn each(&self, d: f32) -> f32 {
        d * (3.0 / (self.row as f32 - 1.0).max(3.0))
    }
}
/// What a pair covers: left, top, right, bottom.
fn around(e: &[Eye; 2]) -> (f32, f32, f32, f32) {
    let one = |e: &Eye| {
        let ((s, c), r) = (e.rot.to_radians().sin_cos(), e.w.min(e.h) / 2.0);
        let (w, h) = (e.w / 2.0 - r, e.h / 2.0 - r);
        let (x, y) = (r + w * c.abs() + h * s.abs(), r + w * s.abs() + h * c.abs());
        (e.x - x, e.y - y, e.x + x, e.y + y)
    };
    let (a, b) = (one(&e[0]), one(&e[1]));
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}
/// One unbroken move through keys of a time, a value and the speed there.
fn track(t: f32, l: &[(f32, f32, f32)]) -> f32 {
    if t <= l[0].0 {
        return l[0].1;
    }
    let Some([a, b]) = l.windows(2).find(|w| t <= w[1].0).and_then(|w| w.first_chunk::<2>()) else { return l[l.len() - 1].1 };
    let d = b.0 - a.0;
    let k = (t - a.0) / d;
    let (k2, k3) = (k * k, k * k * k);
    (2.0 * k3 - 3.0 * k2 + 1.0) * a.1 + (k3 - 2.0 * k2 + k) * d * a.2 + (3.0 * k2 - 2.0 * k3) * b.1 + (k3 - k2) * d * b.2
}
fn bump(t: f32, a: f32, b: f32) -> f32 {
    (PI * ph(t, a, b)).sin().powi(2)
}
/// The push that opens it: it sets off readily, and settles for a long while.
fn shove(t: f32, a: f32, b: f32) -> f32 {
    track(ph(t, a, b), &[(0.0, 0.0, 0.0), (0.3, 0.42, 1.9), (1.0, 1.0, 0.0)])
}

// -------------------------------------------------------------------------------- opening it ---

/// The pile on the button, bottom first: the lower row, then the upper, so nobody goes through anybody. And its moments.
struct Pile {
    order: Vec<usize>,
    /// between one setting off and the next, one being hit and the next, one going home and the next
    gap: f32,
    step: f32,
    home: f32,
    /// how long the way there takes, and back
    way: (f32, f32),
    land: f32,
    crouch: f32,
    hit: f32,
    button: f32,
    go: f32,
    end: f32,
    air: f32,
    high: f32,
}
impl Pile {
    fn new(a: &Team, s: &Shelf) -> Pile {
        let n = a.l.len();
        let last = n.max(2) as f32 - 1.0;
        let each = |d: f32, most: f32| d.min(most / last);
        let (gap, step, home) = (each(0.1, 0.45), each(0.075, 0.3), if a.l.len() > a.row { 0.08 } else { each(0.06, 0.3) });
        let top = a.l.first().map_or(0.0, |p| p.mid.1);
        // a taller box is a longer way
        let long = ((s.button.1 - top) / 435.0).max(1.0).sqrt();
        let way = (0.66 * long, 0.8 * long);
        let land = last * gap + way.0;
        let (crouch, hit) = (land + 0.16, land + 0.59);
        let button = hit + step * last;
        let go = button + 0.3;
        let air = 7.0 * a.u;
        let tall: f32 = a.l.iter().map(|p| p.ry * 2.0 + air).sum();
        Pile {
            order: (a.row.min(n)..n).chain(0..a.row.min(n)).collect(),
            gap, step, home, way, land, crouch, hit, button, go, end: go + last * home + way.1, air,
            high: (86.0 * a.u).min(s.button.1 - tall - 10.0),
        }
    }
}
fn stomp(m: &mut Moved, t: f32, a: &Team, s: &Shelf) {
    let p = Pile::new(a, s);
    let (n, top) = (p.order.len(), p.order.len().saturating_sub(1));
    // their weight, then the stomp
    let hit = track(t, &[(p.button - 0.012, 0.0, 0.0), (p.button + 0.055, 1.0, 0.0), (p.button + 0.13, 0.86, -1.0), (p.button + 0.42, 0.0, 0.0)]);
    m.press = cl(hit + 0.22 * sm(t, p.land - 0.2, p.land + 0.02) * (1.0 - sm(t, p.button - 0.012, p.button + 0.055)));
    m.out = track(ph(t, p.button + 0.01, p.button + 0.62), &[(0.0, 0.0, 0.0), (0.26, 0.5, 2.0), (1.0, 1.0, 0.0)]);
    m.knock.1 = 6.0 * (PI * ph(t, p.button, p.button + 0.18)).sin();
    m.poses = vec![STILL; n];
    let spread = 1.0 - sm(t, p.button + 0.1, p.go + 0.02);
    let mut under = s.button.1 - 1.0 + m.press * DOWN;
    for (i, who) in p.order.iter().enumerate() {
        let (q, up) = (&a.l[*who], (top - i) as f32);
        // each is hit a little after the one above, and harder, and sits lower for it
        let mine = p.hit + p.step * up;
        let hard = 0.2 + 0.26 * (up + 1.0) / n as f32;
        let mut low = track(t, &[(mine - 0.01, 0.0, 0.0), (mine + 0.06, hard, 0.0), (mine + 0.12, hard * 0.9, -1.2), (p.go - 0.02, 0.0, 0.0)]);
        // there's a little air under each, until the hit drives it down onto the next
        let air = if i > 0 { p.air } else { 2.0 };
        let bottom = if i == top {
            low += 0.16 * sm(t, p.crouch - 0.1, p.crouch) * (1.0 - sm(t, p.crouch, p.crouch + 0.13));
            // up, over, and down with a thump
            let k = ph(t, p.crouch, p.hit);
            let leap = p.high * 4.0 * k * (1.0 - k) * sm(k, 0.0, 0.2);
            under - air * (1.0 - sm(t, p.hit - 0.05, p.hit) * spread) - leap
        } else {
            under - air * (1.0 - track(t, &[(mine, 0.0, 0.0), (mine + p.step, 1.0, 0.675 / p.step)]) * spread)
        };
        let (tall, wide) = (1.0 - low, 1.0 + 0.32 * low);
        let spot = (s.button.0, bottom - q.ry * tall);
        under = bottom - 2.0 * q.ry * tall;
        // there in a high curve, and back along it
        let (off, back) = (i as f32 * p.gap, p.go + up * p.home);
        let k = if t < back { track((t - off) / p.way.0, &[(0.0, 0.0, 0.0), (0.5, 0.44, 1.55), (1.0, 1.0, 0.0)]) } else { 1.0 - sm(t, back, back + p.way.1) };
        let r = 1.0 - k;
        let curve = |a: f32, b: f32, c: f32, d: f32| r * r * r * a + 3.0 * r * r * k * b + 3.0 * r * k * k * c + k * k * k * d;
        let over = (spot.1 - 190.0).max(a.l[0].mid.1 - 60.0);
        m.poses[*who] = Pose {
            x: curve(0.0, -10.0, spot.0 - q.mid.0, spot.0 - q.mid.0),
            y: curve(0.0, -24.0, over - q.mid.1, spot.1 - q.mid.1),
            tall: mix(1.0, tall, k),
            wide: mix(1.0, wide, k),
            lean: mix(1.0, tall, k),
            ..STILL
        };
    }
}

/// The push passed along the shelf: when each sets off and gets to the next, and where that is.
struct Relay {
    /// how fast, in pixels a second, and that beside the film's
    fast: f32,
    q: f32,
    go: Vec<f32>,
    hit: Vec<f32>,
    to: Vec<f32>,
    back: Vec<f32>,
    /// when it gets to the wall
    out: f32,
}
const DRAWN: f32 = 0.38;
impl Relay {
    fn new(a: &Team, s: &Shelf) -> Relay {
        let n = a.l.len();
        let to = |i: usize, q: f32| {
            let me = &a.l[i];
            if me.col == 0 { me.half + 7.0 * q } else { a.l[i - 1].mid.0 + a.l[i - 1].half + me.half + 5.0 * q }
        };
        // a longer way goes faster, as long as each has room to get going
        let way = |i: &usize| a.l[*i].mid.0 - to(*i, 1.0);
        let first = 1..a.row.min(n);
        let q = (first.clone().map(|i| way(&i)).sum::<f32>() / 130.0).sqrt().min(first.map(|i| way(&i)).fold(f32::MAX, f32::min) / 21.0).max(1.0);
        let fast = 300.0 * q;
        let mut r = Relay { fast, q, go: vec![0.0; n], hit: vec![0.0; n], to: (0..n).map(|i| to(i, q)).collect(), back: vec![0.0; n], out: 0.0 };
        let rows: Vec<_> = (0..n).step_by(a.row).map(|f| f..(f + a.row).min(n)).collect();
        for row in &rows {
            for i in row.clone().rev() {
                let me = &a.l[i];
                if i + 1 == row.end {
                    r.back[i] = (20.0 * q).min(s.size.0 - 4.0 - me.half - me.mid.0).max(0.0);
                    r.go[i] = DRAWN;
                    r.hit[i] = DRAWN + 2.0 * (me.mid.0 + r.back[i] - r.to[i]) / fast;
                } else {
                    r.go[i] = r.hit[i + 1] - 0.06;
                    r.hit[i] = r.hit[i + 1] + (me.mid.0 - r.to[i]) / fast + 0.03;
                }
            }
            r.out = r.out.max(r.hit[row.start]);
        }
        // both rows get to the wall together
        for row in rows {
            let wait = r.out - r.hit[row.start];
            for i in row {
                r.go[i] += wait;
                r.hit[i] += wait;
            }
        }
        r
    }
}
fn barge(m: &mut Moved, t: f32, a: &Team, s: &Shelf) {
    let r = Relay::new(a, s);
    let mut i = 0;
    m.poses = a.each_one(|q, p| {
        let (go, hit, to, back) = (r.go[i], r.hit[i], r.to[i], r.back[i]);
        let first = q.mid.0;
        let stop = (hit + 0.17, to - r.q * if q.col > 0 { 13.0 } else { 5.0 });
        let x = if t > stop.0 {
            mix(stop.1, first, sm(t, stop.0 + 0.02, stop.0 + 0.85))
        } else if back > 0.0 {
            if t < go { first + back * sm(t, go - DRAWN, go) } else { track(t, &[(go, first + back, 0.0), (hit, to, -r.fast), (stop.0, stop.1, 0.0)]) }
        } else {
            track(t, &[(go, first, 0.0), (hit, to, -r.fast), (stop.0, stop.1, 0.0)])
        };
        p.x = x - first;
        let lean = sm(t, go, hit) * (1.0 - sm(t, hit, hit + 0.5));
        let soft = bump(t, hit - 0.08, hit + 0.3);
        (p.tilt, p.wide, p.gap) = (-5.0 * lean, 1.0 - 0.08 * soft, 1.0 - 0.06 * soft);
        q.glance(p, -0.8 * lean);
        i += 1;
    });
    m.out = shove(t, r.out + 0.02, r.out + 0.85);
}
/// When the wave breaks against the wall.
fn breaks(a: &Team) -> f32 {
    (a.row as f32 - 1.0) * a.each(0.19) + 0.42
}

// -------------------------------------------------------------------------------- closing it ---

/// How far they're all pulled along by the rope, and pull it.
fn tugged(t: f32, a: &Team) -> f32 {
    a.u * (31.0 * sm(t, 0.9, 1.6) - 7.0 * sm(t, 0.5, 0.9) - 24.0 * sm(t, 1.75, 2.5))
}
/// When the magnet starts to show.
const MAG: f32 = 0.62;
/// How far the side bar is out while the magnet draws it in.
fn drawn(t: f32) -> f32 {
    1.0 - sm(t, MAG + 0.34, MAG + 1.08)
}

/// Where the word "Chats" ends.
const TOP: f32 = 42.0;
/// The column at the side bar's far edge, under the word "Chats": the height of its middle, and the room each has.
fn column(a: &Team, s: &Shelf) -> (f32, f32) {
    let n = a.l.len().max(1) as f32;
    let each = (70.0 * a.u.max(1.0)).min((s.size.1 - TOP - 10.0) / n);
    let half = each * n / 2.0;
    ((s.size.1 * 0.467).clamp(half + TOP, (s.size.1 - half - 10.0).max(half + TOP)), each)
}
fn hauled(t: f32) -> f32 {
    1.0 - sm(t, 0.86, 1.72)
}

// ------------------------------------------------------------------ what's drawn with the eyes ---

/// Behind the eyes: the rope they all hold, or the edge they have a grip on.
pub fn under(n: u8, b: &mut Brush, t: f32, s: &Shelf) {
    let (a, t) = (Team::new(s), t * pace(n));
    let id = Transform::identity();
    match n {
        TUG => {
            let Some(hand) = hand(t, &a) else { return };
            let last = &a.l[a.row.min(a.l.len()) - 1];
            let end = last.mid.0 + tugged(t, &a) + last.half + 14.0 * a.u;
            let mut pts = vec![(hand.0 + 3.0, a.l[0].mid.1), (end, a.l[0].mid.1)];
            // with two rows it goes round the end and along the other
            if let Some(q) = a.l.get(a.row) {
                let (x, r, y0, y1) = (end.min(s.size.0 - 6.0), 12.0, a.l[0].mid.1, q.mid.1);
                pts.pop();
                pts.extend((0..=8).map(|i| i as f32 / 8.0 * PI / 2.0).map(|v| (x - r + r * v.sin(), y0 + r - r * v.cos())));
                pts.extend((0..=8).map(|i| i as f32 / 8.0 * PI / 2.0).map(|v| (x - r + r * v.cos(), y1 - r + r * v.sin())));
                pts.push((q.mid.0 + tugged(t, &a) - q.half - 14.0 * a.u, y1));
            }
            b.stroke(line(&some(&pts, sm(t, 0.0, 0.4))), ROPE, sm(t, 0.0, 0.25) * (1.0 - sm(t, 1.6, 1.95)), 2.4, id);
        }
        HAUL => {
            let grip = sm(t, 0.6, 0.88) * (1.0 - sm(t, 1.5, 1.74));
            let (mid, each) = column(&a, s);
            let tall = a.l.len() as f32 * each * mix(0.6, 1.0, grip);
            b.fill(pill(-SIDE_W * hauled(t) + 3.5, mid - tall / 2.0, 3.5, tall, 1.75), ROPE, grip, id);
        }
        _ => {}
    }
}
/// In front of them: the noose round "Chats", or the magnet.
pub fn art(n: u8, b: &mut Brush, t: f32, s: &Shelf) {
    let (a, t) = (Team::new(s), t * pace(n));
    match n {
        TUG => noose(b, t, &a),
        MAGNET => {
            for q in a.l.iter().filter(|q| q.col == 0) {
                magnet(b, 21.0 * a.u, q.mid.1, t - MAG, a.u, drawn(t));
            }
        }
        _ => {}
    }
}
/// The first so much of a line.
fn some(pts: &[(f32, f32)], k: f32) -> Vec<(f32, f32)> {
    let far = |w: &[(f32, f32)]| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
    let mut left = k * pts.windows(2).map(far).sum::<f32>();
    let mut l = vec![pts[0]];
    for w in pts.windows(2) {
        let d = far(w).max(0.001);
        let k = cl(left / d);
        l.push((mix(w[0].0, w[1].0, k), mix(w[0].1, w[1].1, k)));
        left -= d;
        if left <= 0.0 {
            break;
        }
    }
    l
}
/// Where the first one holds the rope.
fn hand(t: f32, a: &Team) -> Option<(f32, f32)> {
    a.l.first().map(|q| (q.mid.0 + tugged(t, a) - q.half - 5.0 * a.u, q.mid.1 - 6.0 * a.u))
}
fn noose(b: &mut Brush, t: f32, a: &Team) {
    let Some(hand) = hand(t, a) else { return };
    let (fly, reel) = (sm(t, 0.2, 0.74), sm(t, 1.18, 1.58));
    let gone = sm(t, 0.12, 0.3) * (1.0 - sm(t, 1.32, 1.53));
    if gone <= 0.0 {
        return;
    }
    let word = (-SIDE_W * (1.0 - sm(t, 0.92, 1.72)) + 38.0, 25.0);
    let c = (
        mix(mix(hand.0 - 10.0, word.0, fly), hand.0 - 8.0, reel),
        mix(mix(hand.1 - 2.0, word.1, fly) - 10.0 * (PI * fly).sin(), hand.1, (PI / 2.0 * reel).sin()),
    );
    let (size, tight) = (sm(fly, 0.0, 0.6) * (1.0 - reel), sm(t, 0.7, 0.86));
    let (rx, ry) = (mix(5.0, mix(37.0, 29.0, tight), size), mix(4.0, mix(17.0, 12.5, tight), size));
    // the knot is on the side nearest the hand
    let near = ((hand.1 - c.1) / ry).atan2((hand.0 - c.0) / rx);
    let ring: Vec<_> = (0..=60).map(|i| near + i as f32 / 60.0 * TAU).map(|v| (c.0 + rx * v.cos(), c.1 + ry * v.sin())).collect();
    let sag = 9.0 * (PI * fly).sin() * (1.0 - reel);
    let lead: Vec<_> = (0..=30).map(|i| i as f32 / 30.0).map(|k| (mix(hand.0 + 3.0, ring[0].0, k), mix(a.l[0].mid.1, ring[0].1, k) + sag * 4.0 * k * (1.0 - k))).collect();
    let id = Transform::identity();
    b.stroke(line(&ring), ROPE, gone, 2.4, id);
    b.stroke(line(&lead), ROPE, gone, 2.4, id);
    b.fill(ellipse(ring[0].0, ring[0].1, 3.0, 3.0), ROPE, gone, id);
}
/// The same magnet a Companion on its own has.
fn magnet(b: &mut Brush, mx: f32, my: f32, t: f32, u: f32, out: f32) {
    let soft = |a: f32, b: f32| {
        let k = ph(t, a, b);
        k * k * (3.0 - 2.0 * k)
    };
    let show = soft(0.05, 0.25) * (1.0 - soft(1.1, 1.35));
    if show <= 0.0 {
        return;
    }
    let at = Transform::from_translate(mx, my).pre_scale(show * 0.62 * u, show * 0.62 * u);
    let mut p = PathBuilder::new();
    p.move_to(-13.0, -15.0);
    p.line_to(2.0, -15.0);
    p.cubic_to(10.3, -15.0, 17.0, -8.3, 17.0, 0.0);
    p.cubic_to(17.0, 8.3, 10.3, 15.0, 2.0, 15.0);
    p.line_to(-13.0, 15.0);
    b.stroke(p.finish(), ROPE, 1.0, 14.0, at);
    for y in [-22.0, 8.0] {
        b.fill(pill(-24.0, y, 12.0, 14.0, 1.5), (128, 132, 146), 1.0, at);
    }
    // the lines of its field, drawn in, as long as there's side bar behind them
    let field = 0.7 * show * ph(t, 0.2, 0.3) * ph(SIDE_W * out, 16.0, 50.0);
    let at = Transform::from_translate(mx, my).pre_scale(u, u);
    for j in 0..3 {
        let k = 1.0 - (t.max(0.0) * 1.6 + j as f32 / 3.0) % 1.0;
        let r = 8.0 + k * 22.0;
        for d in [-1.0f32, 1.0] {
            let mut p = PathBuilder::new();
            p.move_to(-18.0, d * 9.0);
            p.cubic_to(-18.0 - r * 0.7, d * (9.0 + r * 0.55), -18.0 - r * 1.1, d * r * 0.3, -18.0 - r, 0.0);
            b.stroke(p.finish(), ROPE, (1.0 - k) * field, 1.8, at);
        }
    }
}

// ------------------------------------------------------------------------------ words step back ---

type Area = (f32, f32, f32, f32);
/// Words and buttons fade while a pair goes over them, evened out over a quarter of a second so that nothing flickers.
/// Make one for each picture, then ask it about each word.
pub struct Clear {
    rest: Vec<Area>,
    near: Vec<Vec<Area>>,
}
impl Clear {
    pub fn new(n: u8, t: f32, s: &Shelf) -> Clear {
        // (over less time near the ends, where everyone's at rest)
        let wide = (0.128 / pace(n)).min(t).min(length(n, s) - t).max(0.0);
        let near = (-4..=4).map(|i| {
            let t = t + i as f32 / 4.0 * wide;
            let mut l: Vec<Area> = at(n, t, s).poses.iter().zip(&s.rest).map(|(p, e)| around(&p.eyes(e))).collect();
            // (and the magnet's field, over the side bar's edge)
            if n == MAGNET && (0.2..1.3).contains(&(t * pace(n) - MAG)) {
                l.extend((0..s.rest.len()).step_by(s.row.max(1)).map(|i| s.mid(i).1).map(|y| (-32.0, y - 24.0, 2.0, y + 24.0)));
            }
            l
        }).collect();
        Clear { rest: s.rest.iter().map(around).collect(), near }
    }
    /// Nothing outside this is changed.
    pub fn reach(&self) -> Area {
        self.near.iter().flatten().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |m, b| (m.0.min(b.0 - 9.0), m.1.min(b.1 - 9.0), m.2.max(b.2 + 9.0), m.3.max(b.3 + 9.0)))
    }
    /// How visible what's there should be, 0 to 1. Left, top, right, bottom.
    pub fn of(&self, r: Area) -> f32 {
        let seen = |l: &[Area]| {
            l.iter().fold(1.0f32, |m, b| {
                let k = ph((b.0 - r.2).max(r.0 - b.2).max(b.1 - r.3).max(r.1 - b.3), -2.0, 9.0);
                m.min(mix(0.1, 1.0, k * k * (3.0 - 2.0 * k)))
            })
        };
        // (what's close to them anyway, like their names, isn't faded by it)
        cl(self.near.iter().map(|l| seen(l)).sum::<f32>() / self.near.len() as f32 / seen(&self.rest))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::spring::Eyes;
    use tiny_skia::Pixmap;

    /// The shelf as chat.rs lays it out.
    fn shelf(n: usize, w: f32, h: f32, picked: usize) -> Shelf {
        let room = w - 36.0;
        let row = n.div_ceil(n.div_ceil((room / 60.0) as usize));
        let cell = room / row as f32;
        let rest = (0..n).map(|i| {
            let k = if i == picked { 96.0f32 } else { 67.0 }.min(cell) / 168.0;
            let (x, y) = (18.0 + (i % row) as f32 * cell + cell / 2.0, 91.0 + (i / row) as f32 * 84.0);
            [Eye { x: x - 29.5 * k, y, w: 34.0 * k, h: 54.0 * k, rot: 16.0 }, Eye { x: x + 29.5 * k, y, w: 41.0 * k, h: 54.0 * k, rot: 0.0 }]
        }).collect();
        Shelf { rest, row, picked, size: (w, h), body: (116.0 + 84.0 * n.div_ceil(row) as f32, h - 106.0), button: (38.0, h - 56.0) }
    }
    fn shelves() -> Vec<Shelf> {
        let mut l = vec![];
        for n in 2..=8 {
            for (w, h) in [(360.0, 400.0), (360.0, 900.0), (400.0, 578.0), (520.0, 640.0), (540.0, 400.0), (700.0, 900.0)] {
                l.extend([0, 1, n - 1].map(|p| shelf(n, w, h, p)));
            }
        }
        l
    }
    #[test]
    fn side_moves() {
        for n in BUILT {
            let (mut most, mut jolt, mut near, mut edge, mut bar) = (0.0f32, 0.0f32, 99.0f32, 99.0f32, 0.0f32);
            for s in shelves() {
                let what = format!("{n}, {} in rows of {}, {:?}", s.rest.len(), s.row, s.size);
                assert!(fits(*n, &s), "no room: {what}");
                let last = length(*n, &s);
                let steps = (last * 60.0).ceil() as usize;
                let all: Vec<Moved> = (0..=steps).map(|i| at(*n, (i as f32 / 60.0).min(last), &s)).collect();
                let (from, to) = if opens(*n) { (0.0, 1.0) } else { (1.0, 0.0) };
                for (m, out) in [(&all[0], from), (&all[steps], to)] {
                    assert_eq!(m.out, out, "{what}");
                    assert!(m.press == 0.0 && m.knock.1.abs() < 0.01 && m.poses.iter().all(|p| p.resting()), "not at rest: {what} {:?}", m.poses);
                }
                let eyes: Vec<Vec<[Eye; 2]>> = all.iter().map(|m| m.poses.iter().zip(&s.rest).map(|(p, e)| p.eyes(e)).collect()).collect();
                for (j, (m, e)) in all.iter().zip(&eyes).enumerate() {
                    let t = j as f32 / 60.0;
                    for (i, a) in e.iter().enumerate() {
                        let r = around(a);
                        edge = edge.min((r.0 + SIDE_W * m.out).min(s.size.0 - r.2).min(r.1).min(s.size.1 - r.3));
                        assert!(edge > 0.0, "outside: {what} at {t}: {r:?}");
                        for b in &e[i + 1..] {
                            for (a, b) in a.iter().flat_map(|a| b.iter().map(move |b| (a, b))) {
                                let (a, b) = (around(&[*a, *a]), around(&[*b, *b]));
                                let d = (a.0 - b.2).max(b.0 - a.2).max(a.1 - b.3).max(b.1 - a.3);
                                near = near.min(d);
                                // (the stomp presses them together)
                                assert!(d > if *n == STOMP { -1.0 } else { 1.0 }, "they overlap by {d}: {what} at {t}");
                            }
                        }
                        if j > 0 {
                            for k in 0..2 {
                                let (p, q) = (eyes[j - 1][i][k], eyes[j.max(2) - 2][i][k]);
                                let d = (a[k].x - p.x).hypot(a[k].y - p.y);
                                let v = (a[k].x - 2.0 * p.x + q.x).hypot(a[k].y - 2.0 * p.y + q.y);
                                most = most.max(d);
                                jolt = jolt.max(v);
                            }
                        }
                    }
                    if j > 0 {
                        let d = (m.out - all[j - 1].out) * (to - from);
                        assert!(d >= -1e-6, "the side bar goes back: {what} at {t}");
                        bar = bar.max(d * SIDE_W);
                    }
                }
            }
            println!("{n}: a frame {most}, jolt {jolt}, nearest {near}, edge {edge}, bar {bar}");
            // (the longest way is right across the biggest box in under a second; a stomp and a barge stop short)
            let (far, hard) = match *n {
                STOMP => (40.0, 15.0),
                HAUL => (45.0, 3.5),
                MAGNET => (25.0, 3.5),
                _ => (13.0, 3.5),
            };
            assert!(most < far && jolt < hard && bar < 18.0, "{n} jumps: {most}, {jolt}, {bar}");
        }
    }
    #[test]
    fn side_words_stay_at_rest() {
        let s = shelf(4, 400.0, 578.0, 2);
        for n in BUILT {
            for t in [0.0, length(*n, &s)] {
                assert!(Clear::new(*n, t, &s).of((230.0, 111.0, 270.0, 124.0)) > 0.99, "{n}");
            }
        }
        // Stack Stomp goes past New Chat
        assert!((0..60).any(|i| Clear::new(STOMP, i as f32 / 60.0, &s).of((18.0, 153.0, 95.0, 181.0)) < 0.7));
    }

    /// Pictures to look at: `GRPSHOTS=folder cargo test --release side_shots`.
    #[test]
    fn side_shots() {
        let Ok(dir) = std::env::var("GRPSHOTS") else { return };
        const COL: [(u8, u8, u8); 8] = [(196, 198, 204), (112, 142, 205), (123, 227, 173), (197, 150, 70), (198, 166, 255), (255, 158, 140), (246, 246, 248), (148, 190, 255)];
        for (name, s) in [("4", shelf(4, 400.0, 578.0, 2)), ("2", shelf(2, 400.0, 578.0, 1)), ("7", shelf(7, 360.0, 480.0, 0)), ("8", shelf(8, 700.0, 640.0, 3))] {
            for n in BUILT.iter().filter(|n| fits(**n, &s)) {
                let (k, cols, rows) = (0.45, 8, 3);
                let cell = (s.size.0 + SIDE_W + 24.0, s.size.1 + 24.0);
                let mut pm = Pixmap::new((cell.0 * k * cols as f32) as u32, (cell.1 * k * rows as f32) as u32).unwrap();
                pm.fill(tiny_skia::Color::from_rgba8(70, 78, 110, 255));
                for i in 0..cols * rows {
                    let t = length(*n, &s) * i as f32 / (cols * rows - 1) as f32;
                    let (m, clear) = (at(*n, t, &s), Clear::new(*n, t, &s));
                    let mut b = Brush::new(&mut pm, k, (i % cols) as f32 * cell.0 + SIDE_W + 12.0, (i / cols) as f32 * cell.1 + 12.0 + m.knock.1);
                    let (id, left, grey) = (Transform::identity(), -SIDE_W * m.out, (110, 114, 130));
                    b.fill(pill(left, 0.0, s.size.0 - left, s.size.1, 20.0), (0, 0, 0), 1.0, id);
                    b.fill(pill(0.0, s.body.0, s.size.0, s.body.1 - s.body.0, 1.0), (23, 24, 29), 1.0, id);
                    if m.out > 0.0 {
                        b.fill(pill(0.0, 0.0, 1.5, s.size.1, 0.5), (60, 62, 76), 1.0, id);
                    }
                    if m.out > 0.3 {
                        b.fill(pill(left + 17.0, 18.0, 42.0, 14.0, 3.0), (240, 241, 246), 1.0, id);
                        for y in 0..6 {
                            b.fill(pill(left + 14.0, 60.0 + 46.0 * y as f32, SIDE_W * m.out - 28.0, 30.0, 6.0), grey, 0.6 * (1.0 - 0.88 * m.fade), id);
                        }
                    }
                    let mut words = vec![(20.0, 15.0, 150.0, 38.0), (19.0, 44.0, 112.0, 57.0), (18.0, s.body.0 - 46.0, 95.0, s.body.0 - 18.0), (s.size.0 / 2.0 - 125.0, 311.0, s.size.0 / 2.0 + 125.0, 325.0), (18.0, s.size.1 - 92.0, 152.0, s.size.1 - 75.0)];
                    words.extend((0..s.rest.len()).map(|i| s.mid(i)).map(|(x, y)| (x - 20.0, y + 21.0, x + 20.0, y + 33.0)));
                    for r in words {
                        b.fill(pill(r.0, r.1, r.2 - r.0, r.3 - r.1, 4.0), grey, 0.7 * clear.of(r), id);
                    }
                    let d = m.press * DOWN;
                    b.fill(ellipse(38.0, s.button.1 + 20.0 + d, 20.0, 20.0 - 0.8 * d), (60, 62, 80), 1.0, id);
                    under(*n, &mut b, t, &s);
                    for (i, (p, e)) in m.poses.iter().zip(&s.rest).enumerate() {
                        b.eyes(Eyes { theme: 2, col: COL[i], upright: false }, p.eyes(e), None);
                    }
                    art(*n, &mut b, t, &s);
                }
                png(&format!("{dir}/side-{n}-{name}.png"), &pm);
            }
        }
    }
    /// A plain PNG, not squeezed.
    pub fn png(path: &str, pm: &Pixmap) {
        let (w, h) = (pm.width(), pm.height());
        let raw: Vec<u8> = pm.data().chunks((w * 4) as usize).flat_map(|r| std::iter::once(0).chain(r.iter().copied())).collect();
        let mut z = vec![0x78, 1];
        for (i, c) in raw.chunks(65535).enumerate() {
            z.push(u8::from((i + 1) * 65535 >= raw.len()));
            z.extend((c.len() as u16).to_le_bytes());
            z.extend((!(c.len() as u16)).to_le_bytes());
            z.extend(c);
        }
        let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), v| ((a + *v as u32) % 65521, (b + (a + *v as u32) % 65521) % 65521));
        z.extend((b << 16 | a).to_be_bytes());
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        let head = [&w.to_be_bytes()[..], &h.to_be_bytes(), &[8, 6, 0, 0, 0]].concat();
        for (name, data) in [(b"IHDR", head), (b"IDAT", z), (b"IEND", vec![])] {
            let part = [&name[..], &data].concat();
            let crc = part.iter().fold(!0u32, |c, v| (0..8).fold(c ^ *v as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }));
            out.extend((data.len() as u32).to_be_bytes());
            out.extend(part);
            out.extend((!crc).to_be_bytes());
        }
        std::fs::write(path, out).unwrap();
    }
}
