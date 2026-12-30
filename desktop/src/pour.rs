//! A joined group turning into its chat box and back ("Gather Round"). First the empty places over the bottom row fill
//! straight up, so it's a plain rounded box; that turns into the chat box while everyone's eyes and names ride along to
//! their places on its shelf. Any that would run into another on the way close their eyes and open them again there. One
//! curve moves everything, and it's all measured from the box's own top left corner. Closing, the empty places come back.
//! Only the drawing: win.rs says when, and has the window.
#![cfg_attr(not(windows), allow(dead_code))]

use crate::bubble::paint;
use crate::gfx::{measure, star, words as write};
use crate::skin::{R, SHADOW, cover, shade};
use crate::spring::{Eye, Eyes};
use tiny_skia::Pixmap;

/// How long opening and closing take, in seconds, and when the box is as good as open (typing can start).
pub const LEN: f32 = 0.85;
pub const SHUT: f32 = 0.75;
pub const READY: f32 = 0.75;
/// The empty places are filled by this part of the way.
const FILL: f32 = 0.36;
/// One that would be in the way: its eyes are closed by here, and open again from here.
const SLEEP: f32 = 0.28;
const WAKE: f32 = 0.72;
/// Of the box's corners (the small one's are 9% of its side).
const ROUND: f32 = 20.0;
/// How near they may come on the way: eyes to eyes, and to a name.
const APART: (f32, f32) = (10.0, 2.0);
/// The top of the box as chat.rs draws it: the room at the sides, how far down the shelf starts, how tall one's place on it
/// is and the gap below that, where the name stands, the line along the bottom and the room round a name. In ordinary pixels.
const SIDE: f32 = 18.0;
const SHELF: f32 = 64.0;
const CARD: f32 = 76.0;
const GAP: f32 = 8.0;
const NAMED: f32 = 58.0;
const LINE: f32 = 3.0;
const NAME: (f32, f32) = (11.0, 4.0);
/// How far down its title goes, and how far from the right each part of it is cut to be made wider: between what's on the
/// left and what's on the right.
const STATUS: f32 = 42.0;
const TOP_CUT: f32 = 214.0;
const BUTTONS_CUT: f32 = 52.0;
const BODY_CUT: f32 = 12.0;

/// The middle of the `n`th name on the shelf of a box that's `wide`, with `row` of them side by side, the line it stands on,
/// and how wide its place is.
pub fn on_shelf(n: usize, row: usize, wide: f32) -> (f32, f32, f32) {
    let card = (wide - 2.0 * SIDE) / row as f32;
    (SIDE + ((n % row) as f32 + 0.5) * card, SHELF + NAMED + (n / row) as f32 * (CARD + GAP), card)
}

/// One of the group. Lengths are in ordinary (100%) pixels.
#[derive(Clone)]
pub struct Mate {
    /// its place in the group
    pub col: i32,
    pub row: i32,
    /// the one that has the box
    pub main: bool,
    pub look: Eyes,
    /// where its eyes rest, left and right: the middle of each and the size of the room it takes up (as `spring::find` has
    /// them), from the top left corner of its black part
    pub rest: [Eye; 2],
    /// and in the box, from the top left corner of that
    pub place: [Eye; 2],
    pub name: Name,
}
/// The name under one's eyes.
#[derive(Clone)]
pub struct Name {
    pub text: String,
    /// the AI on its badge, on the desktop
    pub ai: String,
    /// it's the Main Companion
    pub star: bool,
    /// the next message goes to it
    pub picked: bool,
    /// its middle, the line it stands on, the letters' size and the room for them: on its black part, and in the box
    pub rest: [f32; 4],
    pub place: [f32; 4],
    /// how wide its place on the shelf is
    pub card: f32,
}

pub struct Pour {
    /// the screen's scale: 1 is 100%
    k: f32,
    /// the side of a small one's black part
    side: f32,
    /// in the order they're in in the box, and whether each rides along with its eyes open
    mates: Vec<Mate>,
    rides: Vec<bool>,
    cols: usize,
    rows: usize,
    /// which columns have nobody on top
    gaps: Vec<bool>,
    /// the group (its black parts together) and the box, measured from the same point
    group: R,
    pub box_: R,
    /// this much of the bottom of the box is the bar that's typed in
    foot: f32,
    /// this much of the line over the shelf goes with the box's right edge (a task group's name)
    pub line_end: f32,
}

/// Soft at both ends.
fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}
fn seg(t: f32, a: f32, b: f32) -> f32 {
    ease((t - a) / (b - a))
}
fn quick(k: f32) -> f32 {
    k * (2.0 - k)
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
/// Two pixels mixed, `n` 256ths of the second.
fn over(a: u32, b: u32, n: u32) -> u32 {
    let two = |a: u32, b: u32| ((a & 0x00FF_00FF) * (256 - n) + (b & 0x00FF_00FF) * n >> 8) & 0x00FF_00FF;
    0xFF00_0000 | two(a, b) | two(a >> 8, b >> 8) << 8
}
fn part_of(v: f32) -> u32 {
    (v * 256.0) as u32
}
fn row_of(v: f32, most: usize) -> usize {
    (v.max(0.0) as usize).min(most)
}

/// A piece of the black shape, with its corners' roundness (top left, top right, bottom right, bottom left).
#[derive(Clone, Copy)]
struct Part {
    r: R,
    round: [f32; 4],
}
impl Part {
    /// How far outside it a point is (negative inside), and the way out from there.
    fn dist(&self, x: f32, y: f32) -> (f32, [f32; 2]) {
        let (cx, cy) = (self.r.x + self.r.w / 2.0, self.r.y + self.r.h / 2.0);
        let (right, low) = (x > cx, y > cy);
        let c = self.round[match (right, low) { (false, false) => 0, (true, false) => 1, (true, true) => 2, (false, true) => 3 }];
        let (qx, qy) = ((x - cx).abs() - self.r.w / 2.0 + c, (y - cy).abs() - self.r.h / 2.0 + c);
        let (sx, sy) = (if right { 1.0 } else { -1.0 }, if low { 1.0 } else { -1.0 });
        if qx > 0.0 && qy > 0.0 {
            let far = (qx * qx + qy * qy).sqrt();
            (far - c, [sx * qx / far, sy * qy / far])
        } else if qx > qy {
            (qx - c, [sx, 0.0])
        } else {
            (qy - c, [0.0, sy])
        }
    }
}
/// The black shape: its pieces joined into one, and the corners between them (which way the black is, and how round).
struct Shape {
    parts: Vec<Part>,
    nooks: Vec<(f32, f32, f32, f32)>,
    /// how far into the black those count
    deep: f32,
}
impl Shape {
    fn dist(&self, x: f32, y: f32) -> (f32, [f32; 2]) {
        for (nx, ny, to, r) in &self.nooks {
            // (the middle of the curve is out in the open)
            let (dx, dy) = ((nx + to * r - x) * to, y - (ny - r));
            if dx > 0.0 && dy > 0.0 && dx.max(dy) < r + self.deep {
                let far = (dx * dx + dy * dy).sqrt().max(1e-3);
                return (r - far, [to * dx / far, -dy / far]);
            }
        }
        self.parts.iter().map(|p| p.dist(x, y)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((f32::MAX, [0.0; 2]))
    }
}
/// Where one's eyes and name are, from the box's corner.
#[derive(Clone, Copy)]
struct Spot {
    eyes: [Eye; 2],
    /// the name's middle, the line it stands on, its size and the room for it
    name: [f32; 4],
    /// how much of the badge's room there still is
    badge: f32,
}
/// One moment of it, in ordinary pixels.
struct Pose {
    /// how far the box has got
    k: f32,
    box_: R,
    /// how far below the top of the box the empty places still are
    step: f32,
    round: f32,
    /// of the corners between those and the rest
    nook: f32,
    /// how tall the bar at the bottom is
    bar: f32,
    /// for each of them, where it is and how far open its eyes are
    mates: Vec<(Spot, f32)>,
}

impl Pour {
    pub fn new(k: f32, side: f32, mates: Vec<Mate>, group: R, box_: R, foot: f32) -> Pour {
        let (cols, rows) = ((group.w / side).round().max(1.0) as usize, (group.h / side).round().max(1.0) as usize);
        let gaps = (0..cols).map(|c| rows > 1 && !mates.iter().any(|m| (m.col as usize, m.row) == (c, 0))).collect();
        let mut p = Pour { k, side, rides: vec![true; mates.len()], mates, cols, rows, gaps, group, box_, foot, line_end: 0.0 };
        p.rides = p.who_rides();
        p
    }
    /// How long it takes.
    pub fn length(opening: bool) -> f32 {
        if opening { LEN } else { SHUT }
    }
    /// The picture it's all drawn in: its top left corner from the common point, and its size, in real pixels.
    pub fn canvas(&self) -> (i32, i32, usize, usize) {
        let (g, b, m) = (&self.group, &self.box_, SHADOW + 5.0);
        let lo = |a: f32, b: f32| ((a.min(b) - m) * self.k).floor() as i32;
        let hi = |a: f32, b: f32| ((a.max(b) + m) * self.k).ceil() as i32;
        let (x, y) = (lo(g.x, b.x), lo(g.y, b.y));
        (x, y, (hi(g.x + g.w, b.x + b.w) - x).max(1) as usize, (hi(g.y + g.h, b.y + b.h) - y).max(1) as usize)
    }
    /// Where the black part of the one that has the box is when they're apart, from the common point.
    pub fn home(&self) -> (f32, f32) {
        self.mates.iter().find(|m| m.main).map_or((0.0, 0.0), |m| (self.group.x + m.col as f32 * self.side, self.group.y + m.row as f32 * self.side))
    }

    /// As many as can without coming near each other or out of the black; the one that's picked, if there's a choice.
    fn who_rides(&self) -> Vec<bool> {
        let n = self.mates.len().min(16);
        let all: Vec<Vec<[R; 2]>> = self.mates.iter().map(|m| (0..=100).map(|i| { let k = i as f32 / 100.0; self.takes(m, &self.spot(m, k, k)) }).collect()).collect();
        let meet = |a: &[R; 2], b: &[R; 2], (eyes, name): (f32, f32)| {
            let hit = |a: &R, b: &R, gap: f32| a.x - gap < b.x + b.w && b.x - gap < a.x + a.w && a.y - gap < b.y + b.h && b.y - gap < a.y + a.h;
            hit(&a[0], &b[0], eyes) || hit(&a[0], &b[1], name) || hit(&a[1], &b[0], name) || hit(&a[1], &b[1], name)
        };
        let near = |a: usize, b: usize| all[a].iter().zip(&all[b]).any(|(a, b)| meet(a, b, APART));
        // (nor may one get to where another is closing its eyes, or opening them)
        let nodding: Vec<u32> = (0..n).map(|a| (0..n).filter(|b| (0..=50).filter(|i| !(15..36).contains(i)).any(|i| {
            let (m, k) = (&self.mates[a], ease(i as f32 / 50.0));
            let a = self.takes(m, &self.spot(m, k, if i > 25 { 1.0 } else { 0.0 }));
            let m = &self.mates[*b];
            meet(&a, &self.takes(m, &self.spot(m, k, k)), (APART.1, APART.1))
        })).fold(0, |m, b| m | 1 << b)).collect();
        let bad: Vec<u32> = (0..n).map(|a| {
            let out = all[a].iter().enumerate().any(|(i, l)| self.strays(l, i as f32 / 100.0));
            (0..n).filter(|b| if *b == a { out } else { near(a, *b) }).fold(0, |m, b| m | 1 << b)
        }).collect();
        let score = |set: u32| (0..n).filter(|i| set >> i & 1 == 1).map(|i| 10 + 5 * i32::from(self.mates[i].name.picked) + 2 * i32::from(self.mates[i].main)).sum::<i32>();
        let fits = |set: &u32| (0..n).all(|i| if set >> i & 1 == 1 { bad[i] & set == 0 } else { nodding[i] & set == 0 });
        let best = (0..1u32 << n).rev().filter(fits).max_by_key(|s| score(*s)).unwrap_or(0);
        (0..self.mates.len()).map(|i| best >> i & 1 == 1).collect()
    }
    /// The room the eyes and the name take up.
    fn takes(&self, m: &Mate, s: &Spot) -> [R; 2] {
        let [a, b] = s.eyes;
        let (x, y) = ((a.x - a.w / 2.0).min(b.x - b.w / 2.0), (a.y - a.h / 2.0).min(b.y - b.h / 2.0));
        let wide = measure(&m.name.text, true, s.name[2]).min(s.name[3]) + m.tail(s);
        [
            R { x, y, w: (a.x + a.w / 2.0).max(b.x + b.w / 2.0) - x, h: (a.y + a.h / 2.0).max(b.y + b.h / 2.0) - y },
            R { x: s.name[0] - wide / 2.0, y: s.name[1] - s.name[2] * 0.8, w: wide, h: s.name[2] },
        ]
    }
    /// Some of it is outside the box, or in an empty place beside one on top.
    fn strays(&self, l: &[R; 2], k: f32) -> bool {
        let (w, step) = (mix(self.group.w, self.box_.w, k), self.step(k));
        let wide = w / self.cols as f32;
        l.iter().any(|r| r.x < 2.0 || r.x + r.w > w - 2.0 || r.y < 2.0 || step > 1.0 && r.y < step + 2.0 && self.gaps.iter().enumerate().any(|(c, gap)| {
            let x = c as f32 * wide;
            *gap && r.x - 4.0 < x + wide && r.x + r.w + 4.0 > x
        }))
    }
    /// How far down the empty places are while closing: they come back as the box gets small. (Opening, they're always
    /// further on than this.)
    fn step(&self, k: f32) -> f32 {
        if self.rows > 1 { self.side * (1.0 - (k / 0.7).min(1.0)).powi(2) } else { 0.0 }
    }
    /// Where one is, `a` of the way to its place on the shelf in a box that's `k` of the way.
    fn spot(&self, m: &Mate, k: f32, a: f32) -> Spot {
        // (with two rows turning into one they go sideways a touch ahead, so nobody brushes past a name)
        let ax = if self.rows > 1 { 1.0 - (1.0 - a).powf(2.5) } else { a };
        let w = mix(self.group.w, self.box_.w, k);
        let across = |from: f32, to: f32| w * mix((m.col as f32 + from / self.side) / self.cols as f32, to / self.box_.w, ax);
        let down = |from: f32, to: f32| mix(m.row as f32 * self.side + from, to, a);
        let mid = |e: &[Eye; 2]| (e[0].x + e[1].x) / 2.0;
        let (from, to) = (mid(&m.rest), mid(&m.place));
        let x = across(from, to);
        let eyes = std::array::from_fn(|n| {
            let (s, e) = (m.rest[n], m.place[n]);
            Eye { x: x + mix(s.x - from, e.x - to, a), y: down(s.y, e.y), w: mix(s.w, e.w, a), h: mix(s.h, e.h, a) }
        });
        let (s, e) = (m.name.rest, m.name.place);
        Spot { eyes, name: [across(s[0], e[0]), down(s[1], e[1]), mix(s[2], e[2], a), mix(s[3], e[3], a)], badge: (1.0 - a).powi(2) }
    }
    /// How it is `p` of the way from the group to the box (closing, that runs backwards).
    fn pose(&self, p: f32, opening: bool) -> Pose {
        let (k, g, b) = (ease(p), &self.group, &self.box_);
        let y = mix(g.y, b.y, k);
        let box_ = R { x: mix(g.x, b.x, k), y, w: mix(g.w, b.w, k), h: mix(g.y + g.h, b.y + b.h, k) - y };
        let uneven = self.gaps.iter().any(|g| *g);
        let step = if !uneven { 0.0 } else if opening { self.side * (1.0 - seg(p, 0.0, FILL)) } else { self.step(k) };
        let round = mix(self.side * 0.09, ROUND, k);
        let mates = self.mates.iter().zip(&self.rides).map(|(m, rides)| {
            if *rides {
                return (self.spot(m, k, k), 1.0);
            }
            let there = p >= 0.5;
            (self.spot(m, k, if there { 1.0 } else { 0.0 }), if there { seg(p, WAKE, 1.0) } else { 1.0 - seg(p, 0.0, SLEEP) })
        }).collect();
        // (on the desktop those corners are sharp)
        Pose { k, box_, step, round, nook: round * seg(p, 0.0, 0.15), bar: self.foot * quick(k), mates }
    }
    /// The black shape, in the picture's pixels.
    fn shape(&self, p: &Pose, b: &R) -> Shape {
        let (k, step) = (self.k, p.step * self.k);
        let (r, nook) = ((p.round * k).min(b.w / 2.0), (p.nook * k).min(step / 2.0));
        if step < 0.05 {
            return Shape { parts: vec![Part { r: *b, round: [r; 4] }], nooks: vec![], deep: 12.0 * k };
        }
        let mut s = Shape { parts: vec![Part { r: R { y: b.y + step, h: b.h - step, ..*b }, round: [r; 4] }], nooks: vec![], deep: 12.0 * k };
        let wide = b.w / self.cols as f32;
        let mut c = 0;
        while c < self.cols {
            let from = c;
            while c < self.cols && self.gaps[c] == self.gaps[from] {
                c += 1;
            }
            if self.gaps[from] {
                continue;
            }
            let (x, w) = (b.x + from as f32 * wide, (c - from) as f32 * wide);
            let inner = r.min(step / 2.0);
            s.parts.push(Part { r: R { x, y: b.y, w, h: (step + 2.0 * r + 24.0 * k).min(b.h - r) }, round: [if from == 0 { r } else { inner }, if c == self.cols { r } else { inner }, 0.0, 0.0] });
            if from > 0 {
                s.nooks.push((x, b.y + step, -1.0, nook));
            }
            if c < self.cols {
                s.nooks.push((x + w, b.y + step, 1.0, nook));
            }
        }
        s
    }

    /// The picture `t` seconds after it began, as premultiplied BGRA the size `canvas` says. `words` is the box's own picture
    /// without any eyes, `ww` wide, with its shadow.
    pub fn draw(&self, t: f32, opening: bool, words: &[u32], ww: usize, (w, h): (usize, usize), out: &mut Vec<u32>) {
        out.clear();
        out.resize(w * h, 0);
        let p = (t / Self::length(opening)).clamp(0.0, 1.0);
        let p = self.pose(if opening { p } else { 1.0 - p }, opening);
        let k = self.k;
        let (ox, oy, ..) = self.canvas();
        let b = R { x: p.box_.x * k - ox as f32, y: p.box_.y * k - oy as f32, w: p.box_.w * k, h: p.box_.h * k };
        let shape = self.shape(&p, &b);
        // (the lines between them, and the light on their edges, go first)
        let old = 1.0 - seg(p.k, 0.0, 0.22);
        self.black(&shape, &b, old, (w, h), out);
        self.seams(&p, &b, old, (w, h), out);
        if ww > 0 && words.len() > ww {
            self.inside(&p, &b, &shape, words, ww, (w, h), out);
        }
        for (m, (s, open)) in self.mates.iter().zip(&p.mates).filter(|m| m.1.1 > 0.01) {
            self.name(m, s, (open * 1.15 - 0.15).clamp(0.0, 1.0), p.k, &b, (w, h), out);
            // (in the box the ones that aren't picked are a little darker)
            let lit = if m.name.picked { 1.0 } else { mix(1.0, 0.8, p.k) };
            for (n, e) in s.eyes.iter().enumerate() {
                eye(m, n, R { x: b.x + e.x * k, y: b.y + e.y * k, w: e.w * k, h: e.h * k }, (*open, lit), k, (w, h), out);
            }
        }
    }
    /// The black shape with its fine line and its shadow. `light`: how much of the desktop's slanted edge it has.
    fn black(&self, shape: &Shape, b: &R, light: f32, (w, h): (usize, usize), out: &mut [u32]) {
        let k = self.k;
        let m = (SHADOW + 5.0) * k;
        let edge = if light > 0.0 { 10.0 } else { 3.0 } * k;
        let (start, end) = (row_of(b.x - m, w), row_of((b.x + b.w + m).ceil(), w));
        // away from the corners every row is like the last, and every point in a row like the one before
        let round = shape.parts.iter().flat_map(|p| p.round).fold(m, f32::max) + 4.0 * k + 2.0;
        let ends: Vec<f32> = shape.parts.iter().map(|p| p.r.y).chain([b.y + b.h]).collect();
        let sides: Vec<f32> = shape.parts.iter().flat_map(|p| [p.r.x, p.r.x + p.r.w]).collect();
        let plain = |v: f32, l: &[f32]| l.iter().all(|e| (v - e).abs() > round);
        let first = row_of(b.y - m, h);
        for y in first..row_of((b.y + b.h + m).ceil(), h) {
            let fy = y as f32 + 0.5;
            if y > first && plain(fy, &ends) && plain(fy - 1.0, &ends) {
                out.copy_within((y - 1) * w + start..(y - 1) * w + end, y * w + start);
                continue;
            }
            let row = &mut out[y * w..(y + 1) * w];
            // deep inside there's nothing to work out
            let deep: Vec<(usize, usize)> = shape.parts.iter().filter_map(|p| {
                let c = p.round.iter().fold(0.0, |a: f32, b| a.max(*b)).max(edge);
                let off = (fy - p.r.y).min(p.r.y + p.r.h - fy);
                let in_ = if off > c { edge } else if off > edge { c } else { return None };
                let (a, z) = (row_of((p.r.x + in_).ceil(), w), row_of(p.r.x + p.r.w - in_, w));
                (z > a).then_some((a, z))
            }).collect();
            let mut x = start;
            while x < end {
                if let Some((_, z)) = deep.iter().find(|d| d.0 <= x && x < d.1) {
                    row[x..*z].fill(0xFF00_0000);
                    x = *z;
                    continue;
                }
                let fx = x as f32 + 0.5;
                let (d, way) = shape.dist(fx, fy);
                let on = cover(d);
                let mut next = x + 1;
                let off = if on < 1.0 { shape.dist(fx, fy - 4.0 * k).0 } else { 0.0 };
                let a = on + if on < 1.0 { shade(|_, _| off, fx, fy, k) * (1.0 - on) } else { 0.0 };
                row[x] = ((a * 255.0).round() as u32) << 24;
                if on > 0.0 {
                    let slant = (26.0 - 34.0 * (way[0] * 0.55 + way[1] * 0.83)) * (1.0 + d / (9.0 * k)).clamp(0.0, 1.0) * light;
                    let line = (0.5 + d + k).clamp(0.0, 1.0);
                    let c = |v: f32| (mix(slant.max(0.0), v, line) * on).round() as u32;
                    row[x] |= c(104.0) << 16 | c(108.0) << 8 | c(117.0);
                } else {
                    // (far off there's no shadow for a while)
                    next += (off - SHADOW * k - 1.0).max(0.0) as usize;
                }
                if plain(fx, &sides) {
                    let to = sides.iter().map(|e| e - round).filter(|e| *e > fx).fold(end as f32, f32::min) as usize;
                    if to > next {
                        let v = row[x];
                        row[x..to.min(end)].fill(v);
                        next = to;
                    }
                }
                x = next;
            }
        }
    }
    /// The faint lines between them, as on the desktop.
    fn seams(&self, p: &Pose, b: &R, on: f32, size: (usize, usize), out: &mut [u32]) {
        let (k, wide, n) = (self.k, b.w / self.cols as f32, part_of(on));
        if n == 0 {
            return;
        }
        let (side, step) = (self.side * k, p.step * k);
        for c in 0..self.cols {
            let x = b.x + c as f32 * wide;
            if c > 0 {
                let top = b.y + if self.gaps[c] || self.gaps[c - 1] { step.max(k) } else { k };
                fill(R { x, y: top, w: k, h: b.y + b.h - k - top }, (34, 34, 34), n, size, out);
            }
            if self.rows > 1 && !self.gaps[c] {
                fill(R { x: x + k, y: b.y + side, w: wide - k, h: k }, (34, 34, 34), n, size, out);
            }
        }
    }
    /// What's in the box, out of its own picture: the top stays at the top, the buttons over the conversation, that on the bar
    /// and the bar at the bottom. A box that's wider than its picture shows the two ends of it apart.
    #[allow(clippy::too_many_arguments)]
    fn inside(&self, p: &Pose, b: &R, shape: &Shape, words: &[u32], ww: usize, (w, h): (usize, usize), out: &mut [u32]) {
        let (k, wh) = (self.k, words.len() / ww);
        let edge = (SHADOW * k).round() as usize;
        let at = |v: f32| edge + (v * k).round() as usize;
        let (wide, tall) = (ww - 2 * edge, wh - 2 * edge);
        let last = self.mates.iter().map(|m| m.name.line()).fold(SHELF, f32::max) + LINE;
        // the conversation starts where the picture stops being black, down the left side
        let foot = wh - edge - ((self.foot * k).round() as usize).min(tall);
        let left = edge + (4.0 * k) as usize;
        let head = (at(last)..foot).find(|y| words[y * ww + left] & 0xFF_FFFF != 0).unwrap_or(foot);
        let paper = words[head * ww + left];
        let (x0, x1) = (b.x.round() as i32, (b.x + b.w).round() as i32);
        let (top, bottom, bar) = (b.y.round() as i32, (b.y + b.h).round() as i32, (p.bar * k).round() as i32);
        let low = top + (mix(self.group.h * k, (head - edge) as f32, if (head - edge) as f32 > self.group.h * k { quick(p.k) } else { p.k })).round() as i32;
        let ink = |a: f32, z: f32| part_of(seg(p.k, a, z));
        let (sheet, said, buttons, title) = (ink(0.0, 0.25), ink(0.48, 0.85), ink(0.52, 0.82), ink(0.42, 0.78));
        let typed = part_of(seg(p.bar / self.foot.max(1.0), 0.84, 1.0));
        let clear = (1.5 * k).ceil() as i32;
        let corner = (p.round * k).ceil() as i32;
        for y in (top + clear).max(0)..(bottom - clear).min(h as i32) {
            // which row of the picture, how much of it shows, on what, and where it's cut
            let (from, n, on, cut) = if y >= bottom - bar {
                ((y - bottom) + (wh - edge) as i32, typed, 0, wide as f32 / k / 2.0)
            } else if y >= low {
                (y - (bottom - bar) + foot as i32, said, over(0, paper, sheet), wide as f32 / k - BODY_CUT)
            } else if y - top < (SHELF * k) as i32 {
                (y - top + edge as i32, title, 0, if y - top < (STATUS * k) as i32 { wide as f32 / k - TOP_CUT } else { wide as f32 / k - 4.0 - self.line_end })
            } else {
                (y - low + head as i32, buttons, 0, wide as f32 / k - BUTTONS_CUT)
            };
            let there = match () {
                _ if y >= bottom - bar => from >= foot as i32,
                _ if y >= low => from >= head as i32,
                _ if y - top < (SHELF * k) as i32 => true,
                _ => from >= at(last) as i32,
            };
            let n = if there { n } else { 0 };
            if n == 0 && on & 0xFF_FFFF == 0 {
                continue;
            }
            // clear of the round corners, and of an empty place that isn't filled yet
            let up = (corner - (y - top).min(bottom - 1 - y)).max(0) as f32;
            let r = corner as f32;
            let bend = if up > 0.0 { (r - (r * r - up * up).max(0.0).sqrt()).ceil() as i32 + clear } else { clear };
            let (a, z) = ((x0 + bend).max(0), (x1 - bend).min(w as i32));
            let row = &mut out[y as usize * w..(y as usize + 1) * w];
            let line = &words[from as usize * ww + edge..][..wide];
            // from the left up to the cut, from the right after it, and in between what's at the cut
            let (cut, right) = (((cut * k) as i32).clamp(0, wide as i32), x1 - wide as i32);
            if p.step > 0.0 && (y - top) as f32 <= p.step * k + r {
                for x in a..z {
                    if shape.dist(x as f32 + 0.5, y as f32 + 0.5).0 <= -2.0 * k {
                        let s = line[(if x < right + cut { (x - x0).min(cut) } else { x - right }).clamp(0, wide as i32 - 1) as usize];
                        row[x as usize] = over(on, s, n);
                    }
                }
                continue;
            }
            let (one, two) = ((x0.min(right) + cut).clamp(a, z), (right + cut).clamp(a, z));
            let mut lay = |a: i32, z: i32, from: i32| {
                let (a, z) = (a.max(from), z.min(from + wide as i32));
                if a < z {
                    let (row, line) = (&mut row[a as usize..z as usize], &line[(a - from) as usize..(z - from) as usize]);
                    match n {
                        0 => row.fill(on),
                        256 => row.copy_from_slice(line),
                        _ => row.iter_mut().zip(line).for_each(|(o, s)| *o = over(on, *s, n)),
                    }
                }
            };
            lay(a, one, x0);
            lay(two, z, right);
            row[one as usize..two as usize].fill(over(on, line[(cut as usize).min(wide - 1)], n));
        }
        // what else there is at the names, and the lines under them, come last
        let late = seg(p.k, if self.rows > 1 { 0.8 } else { 0.6 }, 1.0);
        for ((m, (s, _)), rides) in self.mates.iter().zip(&p.mates).zip(&self.rides) {
            let ((x, y), to) = ((s.name[0], s.name[1]), m.name.place);
            let half = m.name.card / 2.0;
            let n = part_of(late);
            if n > 0 {
                let (dx, dy) = ((b.x + (x - to[0]) * k).round() as i32, (b.y + (y - to[1]) * k).round() as i32);
                let rows = (at(m.name.line() + LINE - CARD)..at(to[1] - NAME.0)).chain(at(to[1] + NAME.1)..at(m.name.line()));
                for sy in rows {
                    let y = sy as i32 - edge as i32 + dy;
                    if y < 0 || y as usize >= h {
                        continue;
                    }
                    for sx in at(to[0] - half)..at(to[0] + half).min(ww - edge) {
                        let (s, x) = (words[sy * ww + sx], sx as i32 - edge as i32 + dx);
                        if s & 0xFF_FFFF != 0 && x > x0 + clear && x < x1 - clear {
                            let o = &mut out[y as usize * w + x as usize];
                            *o = over(*o, s, n);
                        }
                    }
                }
            }
            let half = half * p.box_.w / self.box_.w * k;
            let (x, y) = (b.x + x * k, b.y + (m.name.line() + y - to[1]) * k);
            fill(R { x: x - half, y, w: 2.0 * half, h: LINE * k }, (43, 45, 57), n, (w, h), out);
            if m.name.picked {
                let half = half * seg(p.k, if !rides { 0.8 } else if self.rows > 1 { 0.75 } else { 0.55 }, 0.97);
                fill(R { x: x - half, y, w: 2.0 * half, h: LINE * k }, (139, 115, 255), 256, (w, h), out);
            }
        }
    }
    /// One's name, on its way from the desktop's size and badge to the shelf's. `on`: how solid.
    #[allow(clippy::too_many_arguments)]
    fn name(&self, m: &Mate, s: &Spot, on: f32, p: f32, b: &R, (w, h): (usize, usize), out: &mut [u32]) {
        let (k, name) = (self.k, &m.name);
        let size = s.name[2] * k;
        let text = cut_to(&name.text, size, s.name[3] * k);
        let (wide, star_w) = (measure(&text, true, size), m.star(s) * k);
        let badge = (m.tail(s) - m.star(s)) * k;
        let (x, y) = (b.x + s.name[0] * k - (badge + wide + star_w) / 2.0, b.y + s.name[1] * k);
        // a picture of its own, with room round it
        let (left, top) = (x.floor() - 2.0, (y - size * 1.1).floor());
        let Some(mut pm) = Pixmap::new((badge + wide + star_w) as u32 + 6, (size * 1.6) as u32 + 2) else { return };
        let (x, y) = (x - left, y - top);
        let to = if name.picked { (255.0, 255.0, 255.0) } else { (196.0, 198.0, 206.0) };
        let solid = |v: f32| (v * 255.0).round() as u8;
        let ink = paint(mix(244.0, to.0, p) as u8, mix(245.0, to.1, p) as u8, mix(250.0, to.2, p) as u8, 255);
        write(&mut pm.as_mut(), &text, true, size, x + badge, y, &ink);
        if name.star {
            star(&mut pm.as_mut(), x + badge + wide + size * 0.72, y - size * 0.36, size * mix(0.42, 0.4, p), &ink);
        }
        let mark = 1.0 - seg(p, 0.0, 0.25);
        if mark > 0.0 {
            let side = size * 1.05;
            if let Some(mut one) = Pixmap::new(side as u32 + 2, side as u32 + 2) {
                let (bx, by) = (x, y - side * 0.8);
                crate::chat::badge(&mut one, &name.ai, bx.fract(), by.fract(), side);
                let how = tiny_skia::PixmapPaint { opacity: mark, ..Default::default() };
                pm.draw_pixmap(bx as i32, by as i32, one.as_ref(), &how, tiny_skia::Transform::identity(), None);
            }
        }
        let on = solid(on) as u32;
        for (i, c) in pm.data().chunks_exact(4).enumerate().filter(|c| c.1[3] > 0) {
            let (x, y) = (left as i32 + (i % pm.width() as usize) as i32, top as i32 + (i / pm.width() as usize) as i32);
            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                let o = &mut out[y as usize * w + x as usize];
                let rest = 255 - c[3] as u32 * on / 255;
                let v = |sh: u32, c: u8| (c as u32 * on / 255 + (*o >> sh & 255) * rest / 255).min(255) << sh;
                *o = (*o & 0xFF00_0000) | v(16, c[0]) | v(8, c[1]) | v(0, c[2]);
            }
        }
    }
}
impl Mate {
    /// The room for the star after the name, and with that for the badge before it.
    fn star(&self, s: &Spot) -> f32 {
        if self.name.star { s.name[2] * (1.04 + 0.06 * s.badge) } else { 0.0 }
    }
    fn tail(&self, s: &Spot) -> f32 {
        self.star(s) + s.name[2] * 1.45 * s.badge
    }
}
impl Name {
    /// How far down the box the line under it is.
    fn line(&self) -> f32 {
        self.place[1] + CARD - LINE - NAMED
    }
}
/// As much of a name as there's room for.
fn cut_to(s: &str, size: f32, room: f32) -> String {
    if measure(s, true, size) <= room {
        return s.to_string();
    }
    let mut t = s.to_string();
    while !t.is_empty() && measure(&t, true, size) + measure("\u{2026}", true, size) > room {
        t.pop();
    }
    format!("{}\u{2026}", t.trim_end())
}
/// A plain block, `n` 256ths solid, with soft edges.
fn fill(r: R, (cr, cg, cb): (u32, u32, u32), n: u32, (w, h): (usize, usize), out: &mut [u32]) {
    let on = |at: usize, from: f32, len: f32| ((at as f32 + 1.0).min(from + len) - (at as f32).max(from)).clamp(0.0, 1.0);
    for y in row_of(r.y, h)..row_of((r.y + r.h).ceil(), h) {
        let up = on(y, r.y, r.h) * n as f32;
        for x in row_of(r.x, w)..row_of((r.x + r.w).ceil(), w) {
            let o = &mut out[y * w + x];
            *o = over(*o, cr << 16 | cg << 8 | cb, (up * on(x, r.x, r.w)) as u32);
        }
    }
}

/// How far each eye leans, in degrees, in the Flow style.
const LEAN: [f32; 2] = [15.0, 10.0];
/// Draw one eye with its middle at `e.x`, `e.y`, in a room `e.w` x `e.h`, `open` of the way and `lit` as bright.
fn eye(m: &Mate, n: usize, e: R, (open, lit): (f32, f32), k: f32, (w, h): (usize, usize), out: &mut [u32]) {
    let lean = if m.look.theme == 2 && !m.look.upright { LEAN[n.min(1)] } else { 0.0 };
    let (sn, cs) = lean.to_radians().sin_cos();
    let flow = m.look.theme == 2;
    // half as wide and as high as the eye itself, from the room it takes up leaning over (in Flow it's an oval)
    let (p, q, two) = ((e.w / 2.0).powi(2), (e.h / 2.0).powi(2), cs * cs - sn * sn);
    let a = ((p * cs * cs - q * sn * sn) / two).max(0.0).sqrt().clamp(e.w * 0.2, e.w / 2.0);
    let b = ((q * cs * cs - p * sn * sn) / two).max(0.0).sqrt().max(a * 0.5);
    // closing, it straightens up as it gets flat
    let (sn, cs) = (lean * open).to_radians().sin_cos();
    let b = (b * open).max(0.6 * k);
    let shape = R { x: -a, y: -b, w: 2.0 * a, h: 2.0 * b };
    let round = a.min(b) * if m.look.theme == 1 { 0.45 } else { 1.0 };
    let hole = match m.look.theme {
        0 => Some(R { x: -a * 0.44, y: -b * 0.4, w: a * 0.88, h: b * 0.8 }),
        1 => Some(R { x: -a * 0.18, y: -b * 0.68, w: a * 0.36, h: b * 1.36 }),
        _ => None,
    };
    let solid = (open * 5.0).min(1.0);
    let (rx, ry) = (a * cs + b * sn + 1.0, a * sn + b * cs + 1.0);
    let to = |v: f32, most: usize| (v.max(0.0) as usize).min(most);
    for y in to(e.y - ry, h)..to((e.y + ry).ceil(), h) {
        for x in to(e.x - rx, w)..to((e.x + rx).ceil(), w) {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (dx, dy) = (fx - e.x, fy - e.y);
            // turned back upright (it leans to the right at the top)
            let (ux, uy) = (dx * cs + dy * sn, dy * cs - dx * sn);
            let d = if flow {
                let f = (ux / a).hypot(uy / b).max(0.01);
                (f - 1.0) * f / (ux / (a * a)).hypot(uy / (b * b)).max(1e-4)
            } else {
                shape.dist(round, ux, uy)
            };
            let mut c = cover(d);
            if let Some(q) = hole {
                c *= 1.0 - cover(q.dist(q.w.min(q.h) / 2.0, ux, uy));
            }
            if c > 0.0 {
                c *= solid;
                let o = &mut out[y * w + x];
                let v = |sh: u32, v: u8| (mix((*o >> sh & 255) as f32, v as f32 * lit, c).round() as u32) << sh;
                *o = (*o & 0xFF00_0000) | v(16, m.look.col.0) | v(8, m.look.col.1) | v(0, m.look.col.2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A group as it comes at 100% with the usual sizes, in a box that's `box_` big. The one that has the box is first.
    fn pour(k: f32, cells: &[(i32, i32)], main: usize, picked: usize, box_: (f32, f32), down: bool) -> Pour {
        let side = 306.0;
        let n = cells.len();
        let per = n.div_ceil(n.div_ceil(((box_.0 - 36.0) / 60.0) as usize));
        let pair = |x: f32, y: f32, s: f32| [Eye { x: x - 0.16 * s, y, w: 0.238 * s, h: 0.323 * s }, Eye { x: x + 0.16 * s, y, w: 0.238 * s, h: 0.323 * s }];
        let cols = [(246, 246, 248), (245, 188, 93), (127, 224, 168), (143, 199, 255), (245, 154, 192), (201, 167, 255)];
        let names = ["DeskBudai", "Pip", "Sprout", "Tilly", "Fern", "Otto"];
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|i| (*i != main, cells[*i].1, cells[*i].0));
        let mates = order.iter().enumerate().map(|(i, c)| {
            let (x, y, card) = on_shelf(i, per, box_.0);
            let (lit, first) = (i == picked, i == 0);
            let star = |v: f32| if first { v } else { 0.0 };
            let name = Name { text: names[i].into(), ai: "claude".into(), star: first, picked: lit, rest: [side / 2.0, 266.0, 15.2, 240.8 - 22.0 - star(16.7)], place: [x, y, 12.5, card - 8.0 - star(13.0)], card };
            Mate { col: cells[*c].0, row: cells[*c].1, main: first, look: Eyes { theme: 2, col: cols[i], upright: i == 2 }, rest: pair(side / 2.0, 136.0, 280.0), place: pair(x, y - 31.0, if lit { 96.0 } else { 67.0f32 }.min(card)), name }
        }).collect();
        let far = |f: fn(&(i32, i32)) -> i32| cells.iter().map(f).max().unwrap() as f32 + 1.0;
        let group = R { x: 0.0, y: 0.0, w: far(|c| c.0) * side, h: far(|c| c.1) * side };
        let box_ = R { x: ((group.w - box_.0) / 2.0).round(), y: if down { 0.0 } else { group.h - box_.1 }, w: box_.0, h: box_.1 };
        Pour::new(k, side, mates, group, box_, 66.0)
    }
    /// Every way that two to six can be joined: a full bottom row, and any of them with one on top.
    fn ways() -> Vec<Vec<(i32, i32)>> {
        let mut l = vec![];
        for n in 2..=6usize {
            for cols in n.div_ceil(2)..=n {
                for top in (0..1u32 << cols).filter(|m| m.count_ones() as usize == n - cols) {
                    let low = i32::from(n > cols);
                    l.push((0..cols as i32).filter(|c| top >> c & 1 == 1).map(|c| (c, 0)).chain((0..cols as i32).map(|c| (c, low))).collect());
                }
            }
        }
        l
    }
    const L: [(i32, i32); 3] = [(0, 0), (0, 1), (1, 1)];

    #[test]
    fn every_shape_flows_into_its_box() {
        let mut blinks = [0; 7];
        for cells in ways() {
            let known: Vec<crate::group::Cell> = cells.iter().map(|c| (String::new(), c.0, c.1)).collect();
            let mut tidy = known.clone();
            crate::group::tidy(&mut tidy);
            assert_eq!(known, tidy, "one that can be");
            for n in 0..cells.len() * cells.len() {
                let (main, picked) = (n / cells.len(), n % cells.len());
                for (size, down) in [((400.0, 580.0), true), ((376.0, 400.0), false), ((720.0, 900.0), true)] {
                    let p = pour(1.0, &cells, main, picked, size, down);
                    if size.0 == 400.0 {
                        blinks[p.rides.iter().filter(|r| !**r).count()] += 1;
                    }
                    for opening in [true, false] {
                        goes(&p, opening, &format!("{cells:?}, main {main}, picked {picked}, {size:?}, opening {opening}"));
                    }
                }
            }
        }
        // hardly ever do more than two have to close their eyes
        println!("how many blink: {blinks:?}");
        assert!(blinks[0] > 0 && blinks[4..].iter().all(|n| *n == 0), "{blinks:?}");
    }
    /// One group there or back, at 60 pictures a second.
    fn goes(p: &Pour, opening: bool, who: &str) {
        let frames = (Pour::length(opening) * 60.0).round() as i32;
        let at = |i: i32| { let q = (i as f32 / frames as f32).clamp(0.0, 1.0); p.pose(if opening { q } else { 1.0 - q }, opening) };
        let (group, box_) = if opening { (at(0), at(frames)) } else { (at(frames), at(0)) };
        let same = |a: &R, b: &R| (a.x - b.x).abs() + (a.y - b.y).abs() + (a.w - b.w).abs() + (a.h - b.h).abs() < 0.01;
        assert!(same(&group.box_, &p.group) && same(&box_.box_, &p.box_) && box_.step == 0.0 && box_.round == ROUND && box_.bar == p.foot, "{who}");
        assert!(group.step == if p.gaps.contains(&true) { p.side } else { 0.0 } && group.nook == 0.0, "{who}");
        for (i, m) in p.mates.iter().enumerate() {
            for (pose, eyes, x, y) in [(&group, &m.rest, p.group.x + m.col as f32 * p.side, p.group.y + m.row as f32 * p.side), (&box_, &m.place, p.box_.x, p.box_.y)] {
                let (s, open) = &pose.mates[i];
                for (e, to) in s.eyes.iter().zip(eyes) {
                    assert!((pose.box_.x + e.x - x - to.x).abs() < 0.01 && (pose.box_.y + e.y - y - to.y).abs() < 0.01 && (e.w - to.w).abs() + (e.h - to.h).abs() < 0.01 && *open == 1.0, "{who}: {i} isn't where it should be");
                }
            }
        }
        let all = |q: &Pose| {
            let mut l = vec![(q.box_.x, true), (q.box_.x + q.box_.w, true), (q.box_.y, true), (q.box_.y + q.box_.h, true), (q.box_.y + q.step, true), (q.round, true), (q.bar, true)];
            for (s, open) in &q.mates {
                l.extend(s.eyes.iter().flat_map(|e| [q.box_.x + e.x, q.box_.y + e.y, e.w, e.h]).chain([q.box_.x + s.name[0], q.box_.y + s.name[1]]).map(|v| (v, *open > 0.0)));
                l.push((open * 40.0, true));
            }
            l
        };
        for i in 0..=frames {
            let (was, now, next) = (all(&at(i - 1)), at(i), all(&at(i + 1)));
            for (n, ((a, b), c)) in was.iter().zip(all(&now)).zip(&next).enumerate() {
                if a.1 && b.1 && c.1 {
                    let (step, push) = ((c.0 - b.0).abs(), (c.0 - 2.0 * b.0 + a.0).abs());
                    assert!(step < 60.0 && push < 10.0, "{who}: a jump of {step}, {push} in {n} at {i}");
                }
            }
            let shape = p.shape(&now, &now.box_);
            let open: Vec<_> = now.mates.iter().enumerate().filter(|m| m.1.1 > 0.02).map(|(i, m)| (i, p.takes(&p.mates[i], &m.0))).collect();
            for (n, (who_, l)) in open.iter().enumerate() {
                for r in l {
                    for (x, y) in [(r.x, r.y), (r.x + r.w, r.y), (r.x, r.y + r.h), (r.x + r.w, r.y + r.h), (r.x + r.w / 2.0, r.y)] {
                        let d = shape.dist(now.box_.x + x, now.box_.y + y).0;
                        assert!(d < -1.0, "{who}: {who_} is out of the black at {i}, by {d}");
                    }
                }
                for (other, o) in &open[n + 1..] {
                    let hit = |a: &R, b: &R| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
                    assert!(!l.iter().any(|a| o.iter().any(|b| hit(a, b))), "{who}: {who_} and {other} meet at {i}");
                }
            }
        }
    }

    #[test]
    fn its_picture() {
        let edge = SHADOW as usize;
        let (ww, wh) = (400 + 2 * edge, 580 + 2 * edge);
        let words = vec![0xFF20_3040u32; ww * wh];
        let mut px = vec![];
        let p = pour(1.0, &L, 0, 1, (400.0, 580.0), true);
        let (x, y, w, h) = p.canvas();
        let at = |px: &[u32], a: i32, b: i32| px[(b - y) as usize * w + (a - x) as usize];
        for (t, opening) in [(0.0, true), (SHUT, false)] {
            p.draw(t, opening, &words, ww, (w, h), &mut px);
            // as they stand: no gaps where they meet, and nothing in the corner of the L, which is sharp
            assert!([(152, 304), (308, 458), (303, 306), (2, 306), (301, 303), (304, 308)].iter().all(|c| at(&px, c.0, c.1) >> 24 == 255));
            assert!(at(&px, 0, 0) >> 24 < 255 && at(&px, 330, 280) >> 24 < 100 && at(&px, 309, 303) >> 24 < 255);
            for (cx, cy) in [(108, 136), (108, 442), (414, 442)] {
                assert!(at(&px, cx, cy) & 0xFF > 80, "an eye at {cx}, {cy}");
            }
        }
        // the empty place is filled before the box is a third of the way there
        p.draw(LEN * FILL, true, &words, ww, (w, h), &mut px);
        assert!((60..560).all(|x| at(&px, x, 20) >> 24 == 255));
        // open, with nothing left of the group round it, and the words over all of it
        let b = (p.box_.x as i32, p.box_.y as i32);
        for (t, opening) in [(LEN, true), (0.0, false)] {
            p.draw(t, opening, &words, ww, (w, h), &mut px);
            assert_eq!((at(&px, b.0 + 200, b.1 + 300), at(&px, b.0 + 30, b.1 + 575) & 0xFF_FFFF), (0xFF20_3040, 0x20_3040));
            assert!(at(&px, b.0 + 3, b.1 + 3) >> 24 < 255 && at(&px, b.0 - 23, b.1 + 200) == 0);
        }
        // a box off to the side of the group, and no words yet
        let mut p = pour(1.5, &L, 0, 0, (400.0, 580.0), true);
        (p.box_.x, p.box_.y) = (-350.0, -200.0);
        let (_, _, w, h) = p.canvas();
        p.draw(0.5, true, &[], 0, (w, h), &mut px);
        assert!(px.len() == w * h && px.contains(&0xFF00_0000));
    }

    /// How long a picture takes: `cargo test --release how_quick -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn how_quick() {
        for cells in [&L[..], &[(0, 0), (0, 1), (1, 1), (2, 1)], &[(1, 0), (0, 1), (1, 1), (2, 1)], &[(0, 0), (1, 0), (2, 0), (3, 0)]] {
            let p = pour(2.0, cells, 0, 1, (400.0, 580.0), true);
            let (_, _, w, h) = p.canvas();
            let words = vec![0xFF20_3040u32; (800 + 72) * (1160 + 72)];
            let (mut px, mut most) = (vec![], 0.0f32);
            let began = std::time::Instant::now();
            for i in 0..100 {
                let one = std::time::Instant::now();
                p.draw(LEN * i as f32 / 99.0, true, &words, 872, (w, h), &mut px);
                most = most.max(one.elapsed().as_secs_f32() * 1000.0);
            }
            println!("{cells:?}, {w} x {h}: {:.2} ms a picture, at most {most:.2}", began.elapsed().as_secs_f32() * 10.0);
        }
    }
}
