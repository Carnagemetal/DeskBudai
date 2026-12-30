//! What the themed scenes are drawn with: a picture of small squares, 80 to a window, right across the group. One goes behind
//! the eyes and one in front of them, and mod.rs shows this window's 80 of each. Places are in those squares, and land on whole
//! ones. Everything is worked out in f64, as it was in the films' own drawings: the random numbers come out the same.

use super::super::pen::{C, Pen, glyph, rgb};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const PI: f64 = std::f64::consts::PI;
pub const TAU: f64 = std::f64::consts::TAU;
/// How many of the scenes' units (250 to a window) one square is.
pub const SQ: f64 = 3.125;
pub const BLACK: C = 0;

// ------------------------------------------------------------------------------------ sums ---

pub fn cl(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
pub fn mix(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}
pub fn ease(k: f64) -> f64 {
    let k = cl(k);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}
/// To the nearest whole one; a half goes up.
pub fn r(x: f64) -> f64 {
    (x + 0.5).floor()
}
/// From key to key (time, value), at rest at each.
pub fn keys(t: f64, l: &[(f64, f64)]) -> f64 {
    let mut v = l[0].1;
    for w in l.windows(2) {
        if t >= w[0].0 {
            v = mix(w[0].1, w[1].1, ease((t - w[0].0) / (w[1].0 - w[0].0)));
        }
    }
    v
}
/// A smooth bump: 0 at `a` and `b`, 1 half way. `bump` is quicker at its sides.
pub fn hill(t: f64, a: f64, b: f64) -> f64 {
    if t <= a || t >= b { 0.0 } else { (PI * (t - a) / (b - a)).sin().powi(2) }
}
pub fn bump(t: f64, a: f64, b: f64) -> f64 {
    if t <= a || t >= b { 0.0 } else { (PI * ease((t - a) / (b - a))).sin() }
}
/// The same number from 0 to 1 every time for `n`.
pub fn rnd(n: f64) -> f64 {
    let x = (n * 127.1 + 311.7).sin() * 43758.5453;
    x - x.floor()
}
/// 0 before the scene, 1 while it's on, and 0 once it's over.
pub fn on(t: f64, end: f64) -> f64 {
    keys(t, &[(0.2, 0.0), (0.7, 1.0), (end, 1.0), (end + 0.5, 0.0)])
}
/// 1 at rest, and `s` while the scene is on.
pub fn small(t: f64, end: f64, s: f64) -> f64 {
    mix(1.0, s, ease((t - 0.2) / 0.5).min(1.0 - ease((t - end) / 0.5)))
}
/// How much a jolt at `a` still shakes, dying away at this rate.
pub fn jolt(t: f64, a: f64, hard: f64, rate: f64) -> f64 {
    if t > a { hard * (-rate * (t - a)).exp() } else { 0.0 }
}
/// How full the bar is when it's only being shown: up a step at each of these times.
pub fn quarters(t: f64, q: &[f64]) -> f64 {
    q.iter().map(|a| ease((t - a + 0.75) / 0.75)).sum::<f64>() / q.len() as f64
}
/// The times of a scene that was drawn for four, shared out over `n` turns: the first and the last stay where they are.
pub fn turns(q: &[f64], n: usize) -> Vec<f64> {
    let last = q.len() - 1;
    (0..n).map(|i| {
        if n == 1 {
            return q[last];
        }
        let u = (i * last) as f64 / (n - 1) as f64;
        let k = (u as usize).min(last.saturating_sub(1));
        mix(q[k], q[(k + 1).min(last)], u - k as f64)
    }).collect()
}
/// Where it waits, for turns at these times: `lead` before each, and at the last one it's all in.
pub fn gates(q: &[f64], lead: f64) -> Vec<(u8, f32)> {
    q[..q.len() - 1].iter().enumerate().map(|(i, a)| (((i + 1) * 100 / q.len()) as u8, (a - lead) as f32)).collect()
}
/// Words that drop in one letter after another from `a`, for `words`.
pub fn drop_in(t: f64, a: f64, high: f64) -> impl Fn(usize) -> f64 {
    move |i| {
        let a = a + i as f64 * 0.035;
        if t < a { GONE } else { -high * hill(t, a, a + 0.3) }
    }
}
/// A letter that isn't there yet.
pub const GONE: f64 = 999.0;
pub fn flat(_: usize) -> f64 {
    0.0
}

// --------------------------------------------------------------------------------- colours ---

pub fn blend(a: C, b: C, k: f64) -> C {
    let (a, b, k) = (rgb(a), rgb(b), cl(k));
    let m = |a: u8, b: u8| r(mix(a as f64, b as f64, k)) as u32;
    m(a.0, b.0) << 16 | m(a.1, b.1) << 8 | m(a.2, b.2)
}
pub fn dark(c: C, k: f64) -> C {
    blend(c, 0, k)
}
pub fn light(c: C, k: f64) -> C {
    blend(c, 0xFFFFFF, k)
}
/// A shape's colours, lit from the top left: its dark edge, in the shade, itself, in the light, its bright edge.
pub type Tones = [C; 5];
pub fn tones(c: C) -> Tones {
    tones_by(c, 1.0)
}
pub fn tones_by(c: C, k: f64) -> Tones {
    [dark(c, 0.72 * k), dark(c, 0.42 * k), c, light(c, 0.26), light(c, 0.68)]
}

/// Squares come and go in a pattern, not by fading.
const BAY: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
/// The pattern's number at this square, 0 to 15.
pub fn bay(i: i32, j: i32) -> f64 {
    BAY[(j.rem_euclid(4) * 4 + i.rem_euclid(4)) as usize] as f64
}

// ----------------------------------------------------------------------------- the picture ---

#[derive(Clone, Copy)]
struct At {
    /// a square of what's drawn goes to (a x + c y + e, b x + d y + f)
    m: [f64; 6],
    /// left, top, right, foot; and only the side of this line where a x + b y + c is more than nought
    clip: [i32; 4],
    half: Option<(f64, f64, f64)>,
    al: f64,
    atop: bool,
}
pub struct Px {
    pub w: i32,
    pub h: i32,
    /// red, green, blue and how solid, with the colours already as faint as that makes them
    d: Vec<[u8; 4]>,
    at: At,
    kept: Vec<At>,
}
impl Px {
    pub fn new(w: i32, h: i32) -> Px {
        let at = At { m: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], clip: [0, 0, w, h], half: None, al: 1.0, atop: false };
        Px { w, h, d: vec![[0; 4]; (w * h) as usize], at, kept: vec![] }
    }
    /// Set one square, counted along the rows, as it is (colours already as faint as they are).
    pub(crate) fn set(&mut self, i: usize, c: [u8; 4]) {
        if let Some(to) = self.d.get_mut(i) {
            *to = c;
        }
    }
    /// Draw this with what it changes (where, how solid, only a part) put back afterwards.
    pub fn with(&mut self, f: impl FnOnce(&mut Self)) {
        self.kept.push(self.at);
        f(self);
        self.at = self.kept.pop().unwrap_or(self.at);
    }
    pub fn shift(&mut self, x: f64, y: f64) {
        let m = &mut self.at.m;
        (m[4], m[5]) = (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
    }
    pub fn scale(&mut self, x: f64, y: f64) {
        let m = &mut self.at.m;
        (m[0], m[1], m[2], m[3]) = (m[0] * x, m[1] * x, m[2] * y, m[3] * y);
    }
    /// In radians, clockwise.
    pub fn turn(&mut self, by: f64) {
        let (s, c) = by.sin_cos();
        let m = self.at.m;
        (self.at.m[0], self.at.m[1], self.at.m[2], self.at.m[3]) = (m[0] * c + m[2] * s, m[1] * c + m[3] * s, m[2] * c - m[0] * s, m[3] * c - m[1] * s);
    }
    /// How solid everything is from here on.
    pub fn alpha(&mut self, a: f64) {
        self.at.al = a;
    }
    /// Only over what's there already.
    pub fn atop(&mut self) {
        self.at.atop = true;
    }
    /// Nothing outside this box is drawn. (Moved by `shift`, but not turned.)
    pub fn only(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let (x, y) = (x + self.at.m[4], y + self.at.m[5]);
        let c = &mut self.at.clip;
        *c = [c[0].max(r(x) as i32), c[1].max(r(y) as i32), c[2].min(r(x + w) as i32), c[3].min(r(y + h) as i32)];
    }
    /// Only what's above the line from `a` to `b` (with `above`), or what's below it.
    pub fn only_side(&mut self, a: (f64, f64), b: (f64, f64), above: bool) {
        let (e, f) = (self.at.m[4], self.at.m[5]);
        let (a, b) = if (b.0 > a.0) == above { (a, b) } else { (b, a) };
        // (positive above a line that goes to the right)
        let (nx, ny) = (b.1 - a.1, a.0 - b.0);
        self.at.half = Some((nx, ny, -(nx * (a.0 + e) + ny * (a.1 + f))));
    }
    fn seen(&self, x: i32, y: i32) -> bool {
        let c = self.at.clip;
        x >= c[0] && x < c[2] && y >= c[1] && y < c[3] && self.at.half.is_none_or(|h| h.0 * (x as f64 + 0.5) + h.1 * (y as f64 + 0.5) + h.2 >= 0.0)
    }
    fn put(&mut self, x: i32, y: i32, c: [u8; 4]) {
        let to = &mut self.d[(y * self.w + x) as usize];
        if c[3] == 255 && !self.at.atop {
            *to = c;
            return;
        }
        let (back, front) = (255 - c[3] as u32, if self.at.atop { to[3] as u32 } else { 255 });
        for (i, t) in to.iter_mut().enumerate() {
            *t = ((c[i] as u32 * front + *t as u32 * back + 127) / 255).min(255) as u8;
        }
    }
    /// One square of the picture, as it is there now: its colour, if there's anything.
    pub fn get(&self, x: f64, y: f64) -> Option<C> {
        let (x, y) = ((r(x) + self.at.m[4]) as i32, (r(y) + self.at.m[5]) as i32);
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let d = self.d[(y * self.w + x) as usize];
        (d[3] > 0).then(|| (d[0] as u32) << 16 | (d[1] as u32) << 8 | d[2] as u32)
    }
    /// The squares a box covers, with whole numbers for its sides. `f` is asked for none outside the picture.
    fn each(&mut self, x: f64, y: f64, w: f64, h: f64, mut f: impl FnMut(&mut Self, i32, i32)) {
        let m = self.at.m;
        let (x, w) = if w < 0.0 { (x + w, -w) } else { (x, w) };
        let (y, h) = if h < 0.0 { (y + h, -h) } else { (y, h) };
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let c = self.at.clip;
        if m[..4] == [1.0, 0.0, 0.0, 1.0] {
            let (l, t) = (r(x + m[4]) as i32, r(y + m[5]) as i32);
            for j in t.max(c[1])..(t + h as i32).min(c[3]) {
                for i in l.max(c[0])..(l + w as i32).min(c[2]) {
                    if self.at.half.is_none() || self.seen(i, j) {
                        f(self, i, j);
                    }
                }
            }
            return;
        }
        // smaller or turned: the squares whose middle is in it
        let to = |x: f64, y: f64| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        let l = [to(x, y), to(x + w, y), to(x, y + h), to(x + w, y + h)];
        let (lo, hi) = l.iter().fold(((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)), |(a, b), p| ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1))));
        let det = m[0] * m[3] - m[1] * m[2];
        if det.abs() < 1e-9 {
            return;
        }
        for j in (lo.1.floor() as i32).max(c[1])..(hi.1.ceil() as i32).min(c[3]) {
            for i in (lo.0.floor() as i32).max(c[0])..(hi.0.ceil() as i32).min(c[2]) {
                let (u, v) = (i as f64 + 0.5 - m[4], j as f64 + 0.5 - m[5]);
                let (a, b) = ((m[3] * u - m[2] * v) / det, (m[0] * v - m[1] * u) / det);
                if a >= x && a < x + w && b >= y && b < y + h && self.seen(i, j) {
                    f(self, i, j);
                }
            }
        }
    }
    fn ink(&self, c: C, a: f64) -> [u8; 4] {
        let a = cl(a * self.at.al);
        let (x, y, z) = rgb(c);
        let k = |v: u8| r(v as f64 * a) as u8;
        [k(x), k(y), k(z), r(255.0 * a) as u8]
    }

    // ---- shapes: every side and corner goes to the nearest whole square

    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, c: C) {
        self.rect_a(x, y, w, h, c, 1.0);
    }
    pub fn rect_a(&mut self, x: f64, y: f64, w: f64, h: f64, c: C, a: f64) {
        let c = self.ink(c, a);
        if c[3] > 0 {
            self.each(r(x), r(y), r(w), r(h), |s, i, j| s.put(i, j, c));
        }
    }
    pub fn dot(&mut self, x: f64, y: f64, c: C) {
        self.rect(x, y, 1.0, 1.0, c);
    }
    pub fn clear(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.each(r(x), r(y), r(w), r(h), |s, i, j| {
            let n = (j * s.w + i) as usize;
            s.d[n] = [0; 4];
        });
    }
    pub fn disc(&mut self, x: f64, y: f64, rad: f64, c: C) {
        self.oval(x, y, rad, rad, c);
    }
    pub fn oval(&mut self, x: f64, y: f64, rx: f64, ry: f64, c: C) {
        let mut j = -ry.ceil();
        while j <= ry {
            let w = rx * (1.0 - j * j / ry / ry).max(0.0).sqrt();
            if w > 0.4 {
                self.rect(r(x - w), r(y) + j, r(2.0 * w).max(1.0), 1.0, c);
            }
            j += 1.0;
        }
    }
    pub fn ring(&mut self, x: f64, y: f64, rad: f64, c: C) {
        self.ring_by(x, y, (rad, rad), c, 1.0);
    }
    /// An oval one, this thick.
    pub fn ring_by(&mut self, x: f64, y: f64, (rx, ry): (f64, f64), c: C, thick: f64) {
        let n = r(rx.max(ry) * 7.0).max(8.0);
        for i in 0..n as i32 {
            let (s, z) = (i as f64 / n * TAU).sin_cos();
            self.rect(x + z * rx - thick / 2.0, y + s * ry - thick / 2.0, thick, thick, c);
        }
    }
    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: C) {
        self.line_by(x0, y0, x1, y1, c, 1.0);
    }
    pub fn line_by(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: C, thick: f64) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0);
        for i in 0..=n as i32 {
            let k = i as f64 / n;
            self.rect(mix(x0, x1, k) - thick / 2.0 + 0.5, mix(y0, y1, k) - thick / 2.0 + 0.5, thick, thick, c);
        }
    }
    /// A little star: a plus sign that reaches `s` each way.
    pub fn spark(&mut self, x: f64, y: f64, s: f64, c: C) {
        self.rect(x, y - s, 1.0, 2.0 * s + 1.0, c);
        self.rect(x - s, y, 2.0 * s + 1.0, 1.0, c);
    }
    /// A sky: these colours from `top` to `foot`, each going over into the next, from the left edge to `w`.
    pub fn bands(&mut self, w: f64, top: f64, foot: f64, l: &[C]) {
        let h = (foot - top) / l.len() as f64;
        for (i, c) in l.iter().enumerate() {
            let y = top + i as f64 * h;
            self.rect(0.0, y, w, h + 1.0, *c);
            if i > 0 {
                let mut a = 0.0;
                while a < w {
                    self.rect(a + (i % 2) as f64, y - 1.0, 1.0, 1.0, *c);
                    a += 2.0;
                }
            }
        }
    }
    /// Words in the app's square letters with their middle at `x` and top at `y`, `p` squares to each of theirs. Letter `i`
    /// is `wave(i)` lower, or not there at all (`GONE`).
    #[allow(clippy::too_many_arguments)]
    pub fn words(&mut self, s: &str, x: f64, y: f64, p: f64, c: C, edge: Option<C>, wave: impl Fn(usize) -> f64) {
        let left = r(x - (s.chars().count() as f64 * 4.0 - 1.0) * p / 2.0);
        let round: &[(f64, f64)] = &[(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0)];
        let l = edge.into_iter().flat_map(|e| round.iter().map(move |d| (*d, e))).chain([((0.0, 0.0), c)]);
        for ((dx, dy), c) in l {
            for (i, ch) in s.chars().enumerate() {
                let (Some(rows), d) = (glyph(ch.to_ascii_uppercase()), r(wave(i))) else { continue };
                if d >= 900.0 {
                    continue;
                }
                for (j, row) in rows.iter().enumerate() {
                    for k in (0..3).filter(|k| row >> (2 - k) & 1 == 1) {
                        self.rect(left + (i * 4 + k) as f64 * p + dx, r(y) + j as f64 * p + dy + d, p, p, c);
                    }
                }
            }
        }
    }
    /// A picture from rows of letters: `pal` says what colour each is.
    pub fn art(&mut self, rows: &[&str], pal: &[(char, C)], x: f64, y: f64, flip: bool) {
        for (j, row) in rows.iter().enumerate() {
            for i in 0..row.len() {
                let ch = row.as_bytes()[if flip { row.len() - 1 - i } else { i }] as char;
                if let Some(c) = pal.iter().find(|c| c.0 == ch) {
                    self.dot(x + i as f64, y + j as f64, c.1);
                }
            }
        }
    }

    // ---- bits that fly, and light

    /// Bits thrown out from here at `a`: how many, how fast, their colours; how long it takes, how they fall, and a number
    /// that makes it look different from the next.
    #[allow(clippy::too_many_arguments)]
    pub fn burst(&mut self, t: f64, a: f64, (x, y): (f64, f64), many: i32, fast: f64, cols: &[C], long: f64, fall: f64, seed: f64) {
        let u = (t - a) / long;
        if !(0.0..=1.0).contains(&u) {
            return;
        }
        for i in 0..many {
            let n = i as f64 + seed;
            let (s, z) = (rnd(n) * TAU).sin_cos();
            let (v, q) = (fast * (0.35 + 0.65 * rnd(n + 50.0)), u * long);
            if rnd(n + 90.0) < u * 0.9 {
                continue;
            }
            let big = if u < 0.4 && i % 3 == 0 { 2.0 } else { 1.0 };
            self.rect(x + z * v * q * (1.3 - 0.5 * u), y + s * v * q * (1.3 - 0.5 * u) + fall * q * q, big, big, cols[i as usize % cols.len()]);
        }
    }
    /// Puffs of steam or dust from here, that way. `STEAM` is its usual colours.
    #[allow(clippy::too_many_arguments)]
    pub fn steam(&mut self, t: f64, a: f64, (x, y): (f64, f64), (dx, dy): (f64, f64), long: f64, many: i32, cols: [C; 2], seed: f64) {
        let u = (t - a) / long;
        if !(0.0..=1.3).contains(&u) {
            return;
        }
        for i in 0..many {
            let (f, n) = (i as f64, i as f64 + seed);
            let q = u * 1.3 - f / many as f64 * 0.5;
            if (0.0..=1.0).contains(&q) {
                self.disc(x + dx * q * (0.7 + 0.6 * rnd(n)) + 6.0 * (rnd(n + 9.0) - 0.5) * q, y + dy * q * (0.7 + 0.6 * rnd(n + 4.0)) - 4.0 * q * q, (1.0 + 3.4 * q) * (1.0 - q * 0.55), cols[i as usize % 2]);
            }
        }
    }
    /// Light round a middle, in the pattern: strongest there, gone at `rad`. (Only the squares that are lit are gone to.)
    pub fn glow(&mut self, x: f64, y: f64, rad: i32, c: C, k: f64) {
        if k <= 0.0 {
            return;
        }
        let (mx, my, m, clip) = (r(x) as i32, r(y) as i32, self.at.m, self.at.clip);
        // (nothing outside what's wanted, unless it's turned or another size)
        let [l, t, right, foot] = if m[..4] == [1.0, 0.0, 0.0, 1.0] {
            let (e, f) = (m[4].floor() as i32, m[5].floor() as i32);
            [clip[0] - e - 1, clip[1] - f - 1, clip[2] - e + 1, clip[3] - f + 1]
        } else {
            [i32::MIN / 2, i32::MIN / 2, i32::MAX / 2, i32::MAX / 2]
        };
        for j in (-rad).max(t - my)..=rad.min(foot - my) {
            // (every fourth square along has the same number in the pattern)
            for i in 0..4 {
                let far = (1.0 - (bay(i, my + j) + 0.5) / 16.0 / k) * rad as f64;
                let half = far * far - (j * j) as f64;
                if far <= 0.0 || half <= 0.0 {
                    continue;
                }
                let half = half.sqrt();
                let (from, to) = (((mx as f64 - half).floor() as i32 + 1).max(l), ((mx as f64 + half).ceil() as i32 - 1).min(right));
                for a in (from + (i - from).rem_euclid(4)..=to).step_by(4) {
                    self.dot(a as f64, (my + j) as f64, c);
                }
            }
        }
    }

    // ---- shaded plates

    /// A shape of these corners, lit from the top left, with a bright edge and a dark one.
    pub fn plate(&mut self, x: f64, y: f64, l: &[(f64, f64)], t: &Tones) {
        self.plate_by(x, y, l, t, 0.5, 0.0);
    }
    /// `flat`: how far the light comes from the side, not the top (0 to 1). `gloss`: a bright streak this far along (0: none).
    pub fn plate_by(&mut self, x: f64, y: f64, l: &[(f64, f64)], t: &Tones, flat: f64, gloss: f64) {
        let side = |f: fn(f64, f64) -> f64, k: fn(&(f64, f64)) -> f64, from: f64| l.iter().map(k).fold(from, f);
        let (x0, x1) = (side(f64::min, |p| p.0, f64::MAX).floor(), side(f64::max, |p| p.0, f64::MIN).ceil());
        let (y0, y1) = (side(f64::min, |p| p.1, f64::MAX).floor(), side(f64::max, |p| p.1, f64::MIN).ceil());
        let (w, h) = ((x1 - x0) as i32, (y1 - y0) as i32);
        if w <= 0 || h <= 0 {
            return;
        }
        // (which squares are in it, with one more all round)
        let cols = (w + 2) as usize;
        let mut is = vec![false; cols * (h + 2) as usize];
        for j in 0..h {
            for i in 0..w {
                is[(j + 1) as usize * cols + i as usize + 1] = inside(l, x0 + i as f64 + 0.5, y0 + j as f64 + 0.5);
            }
        }
        for j in 0..h {
            for i in 0..w {
                let n = (j + 1) as usize * cols + i as usize + 1;
                if !is[n] {
                    continue;
                }
                let (fi, fj) = (i as f64, j as f64);
                let c = if !is[n + 1] || !is[n + cols] {
                    t[0]
                } else if !is[n - 1] || !is[n - cols] {
                    t[4]
                } else {
                    let v = (flat * fi / w as f64 + (1.0 - flat) * fj / h as f64) * 3.0 + (bay(x0 as i32 + i, y0 as i32 + j) / 16.0 - 0.5) * 0.55;
                    if gloss != 0.0 && (0.0..1.6).contains(&(fi - fj * 0.6 - w as f64 * gloss)) { t[4] } else if v < 0.85 { t[3] } else if v < 1.9 { t[2] } else { t[1] }
                };
                self.dot(x + x0 + fi, y + y0 + fj, c);
            }
        }
    }
    /// The same on both sides of `x`, the second one as in a mirror.
    pub fn plates(&mut self, x: f64, y: f64, l: &[(f64, f64)], t: &Tones) {
        self.plates_by(x, y, l, t, 0.5, 0.0);
    }
    pub fn plates_by(&mut self, x: f64, y: f64, l: &[(f64, f64)], t: &Tones, flat: f64, gloss: f64) {
        self.plate_by(x, y, l, t, flat, gloss);
        let l: Vec<_> = l.iter().map(|p| (-p.0, p.1)).collect();
        self.plate_by(x, y, &l, t, flat, gloss);
    }

    // ---- other pictures onto this one

    /// Another picture, with its top left corner here.
    pub fn show(&mut self, from: &Px, x: f64, y: f64) {
        let al = self.at.al;
        let m = self.at.m;
        if m[..4] == [1.0, 0.0, 0.0, 1.0] && al >= 1.0 && self.at.half.is_none() && !self.at.atop {
            // (as it is: whole lines at a time)
            let (l, t, c) = (r(r(x) + m[4]) as i32, r(r(y) + m[5]) as i32, self.at.clip);
            let (x0, x1) = (l.max(c[0]).max(0), (l + from.w).min(c[2]).min(self.w));
            if x0 >= x1 {
                return;
            }
            for j in t.max(c[1]).max(0)..(t + from.h).min(c[3]).min(self.h) {
                let line = |w: i32, y: i32, left: i32| (y * w + x0 - left) as usize..(y * w + x1 - left) as usize;
                for (to, c) in self.d[line(self.w, j, 0)].iter_mut().zip(&from.d[line(from.w, j - t, l)]) {
                    if c[3] == 255 {
                        *to = *c;
                    } else if c[3] > 0 {
                        let back = 255 - c[3] as u32;
                        for (t, c) in to.iter_mut().zip(c) {
                            *t = ((*c as u32 * 255 + *t as u32 * back + 127) / 255).min(255) as u8;
                        }
                    }
                }
            }
            return;
        }
        self.each(r(x), r(y), from.w as f64, from.h as f64, |s, i, j| {
            let m = s.at.m;
            // (where in the other one that is)
            let (u, v) = (i as f64 + 0.5 - m[4], j as f64 + 0.5 - m[5]);
            let det = m[0] * m[3] - m[1] * m[2];
            let (a, b) = (((m[3] * u - m[2] * v) / det - r(x)).floor() as i32, ((m[0] * v - m[1] * u) / det - r(y)).floor() as i32);
            if a >= 0 && b >= 0 && a < from.w && b < from.h {
                let mut c = from.d[(b * from.w + a) as usize];
                if al < 1.0 {
                    c = c.map(|v| r(v as f64 * al) as u8);
                }
                if c[3] > 0 {
                    s.put(i, j, c);
                }
            }
        });
    }
    /// A kept one, with its own nought here.
    pub fn stamp(&mut self, p: &Pic, x: f64, y: f64) {
        self.show(&p.px, r(x) - p.at.0, r(y) - p.at.1);
    }
    /// It grows from a point of its own (`from`) till at `k` 1 all of it is there; `far` is how far it reaches from there. What
    /// has just come is `hot`.
    #[allow(clippy::too_many_arguments)]
    pub fn grow(&mut self, p: &Pic, x: f64, y: f64, k: f64, from: (f64, f64), far: f64, hot: C) {
        if k <= 0.0 {
            return;
        }
        if k >= 1.0 {
            return self.stamp(p, x, y);
        }
        let e = k * 1.16;
        for j in 0..p.px.h {
            for i in 0..p.px.w {
                let d = p.px.d[(j * p.px.w + i) as usize];
                if d[3] <= 40 {
                    continue;
                }
                let (fi, fj) = (i as f64 - p.at.0, j as f64 - p.at.1);
                let (dx, dy) = (fi - from.0, fj - from.1);
                let far = dx.hypot(dy) / far + 0.09 * rnd((i * 13 + j * 57) as f64) + 0.05 * (dy.atan2(dx) * 9.0).sin();
                if far <= e {
                    let c = (d[0] as u32) << 16 | (d[1] as u32) << 8 | d[2] as u32;
                    self.dot(x + fi, y + fj, if e - far < 0.05 { hot } else { c });
                }
            }
        }
    }

    // ---- all of it at once

    /// Leave only `k` of the squares.
    pub fn thin(&mut self, k: f64) {
        if k >= 1.0 {
            return;
        }
        for j in 0..self.h {
            for i in 0..self.w {
                if (bay(i, j) + 0.5) / 16.0 > k {
                    self.d[(j * self.w + i) as usize] = [0; 4];
                }
            }
        }
    }
    /// All in shades of one colour, each as light as it was.
    pub fn tint(&mut self, c: C) {
        let lum = |c: [f64; 3]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
        let (x, y, z) = rgb(c);
        let own = [x, y, z].map(f64::from);
        for d in self.d.iter_mut().filter(|d| d[3] == 255) {
            let by = lum([d[0], d[1], d[2]].map(f64::from)) - lum(own);
            let mut n = own.map(|v| v + by);
            let (l, lo, hi) = (lum(n), n.iter().copied().fold(f64::MAX, f64::min), n.iter().copied().fold(f64::MIN, f64::max));
            if lo < 0.0 {
                n = n.map(|v| l + (v - l) * l / (l - lo));
            }
            if hi > 255.0 {
                n = n.map(|v| l + (v - l) * (255.0 - l) / (hi - l));
            }
            *d = [r(n[0]) as u8, r(n[1]) as u8, r(n[2]) as u8, 255];
        }
    }
    /// The `cols` windows' worth from `left` squares across, onto the pen's picture with its corner at the pen's nought.
    pub fn onto(&self, p: &mut Pen, left: i32, cols: i32, (dx, dy): (i32, i32)) {
        let (x, y, side) = (p.at.tx.round() as i32, p.at.ty.round() as i32, (p.at.sx * 250.0).round() as i32);
        let (w, h) = (p.pm.width() as i32, p.pm.height() as i32);
        let to = p.pm.data_mut();
        // (which of its squares each pixel across shows)
        let across: Vec<i32> = (x.max(0)..(x + side * cols).min(w)).map(|px| (px - x) * 80 / side - dx + left).collect();
        for py in y.max(0)..(y + side).min(h) {
            let j = (py - y) * 80 / side - dy;
            if j < 0 || j >= self.h {
                continue;
            }
            let row = &self.d[(j * self.w) as usize..((j + 1) * self.w) as usize];
            let first = ((py * w + x.max(0)) * 4) as usize;
            for (to, i) in to[first..].chunks_exact_mut(4).zip(&across) {
                let Some(c) = usize::try_from(*i).ok().and_then(|i| row.get(i)).filter(|c| c[3] > 0) else { continue };
                if c[3] == 255 {
                    to.copy_from_slice(c);
                } else {
                    for (t, c4) in to.iter_mut().zip(c) {
                        *t = (*c4 as u32 + (*t as u32 * (255 - c[3] as u32) + 127) / 255).min(255) as u8;
                    }
                }
            }
        }
    }
    /// The window whose top left square is `at`, onto the pen's picture with its corner at the pen's nought.
    pub fn window(&self, p: &mut Pen, at: (i32, i32)) {
        let side = (p.at.sx * 250.0).round() as i32;
        self.blow_up(p, (side, side), |x| x * 80 / side + at.0, |y| y * 80 / side + at.1);
    }
    /// All of it, `wide` by `high` real pixels from the pen's nought.
    pub fn fill(&self, p: &mut Pen, (wide, high): (f32, f32)) {
        let (w, h) = (wide.round().max(1.0) as i32, high.round().max(1.0) as i32);
        self.blow_up(p, (w, h), |x| x * self.w / w, |y| y * self.h / h);
    }
    fn blow_up(&self, p: &mut Pen, (wide, high): (i32, i32), col: impl Fn(i32) -> i32, row: impl Fn(i32) -> i32) {
        let (x, y) = (p.at.tx.round() as i32, p.at.ty.round() as i32);
        let (w, h) = (p.pm.width() as i32, p.pm.height() as i32);
        let to = p.pm.data_mut();
        let across: Vec<i32> = (x.max(0)..(x + wide).min(w)).map(|px| col(px - x)).collect();
        for py in y.max(0)..(y + high).min(h) {
            let j = row(py - y);
            if j < 0 || j >= self.h {
                continue;
            }
            let line = &self.d[(j * self.w) as usize..((j + 1) * self.w) as usize];
            let first = ((py * w + x.max(0)) * 4) as usize;
            for (to, i) in to[first..].chunks_exact_mut(4).zip(&across) {
                let Some(c) = usize::try_from(*i).ok().and_then(|i| line.get(i)).filter(|c| c[3] > 0) else { continue };
                if c[3] == 255 {
                    to.copy_from_slice(c);
                } else {
                    for (t, c4) in to.iter_mut().zip(c) {
                        *t = (*c4 as u32 + (*t as u32 * (255 - c[3] as u32) + 127) / 255).min(255) as u8;
                    }
                }
            }
        }
    }
    /// Every square's four numbers, a row after another.
    pub fn bytes(&self) -> &[u8] {
        self.d.as_flattened()
    }
    /// Change squares one by one: where it is, and its colour, as faint as it is.
    pub fn every(&mut self, mut f: impl FnMut(i32, i32, &mut [u8; 4])) {
        for (n, c) in self.d.iter_mut().enumerate() {
            f(n as i32 % self.w, n as i32 / self.w, c);
        }
    }
    #[cfg(test)]
    pub fn raw(&self) -> &[[u8; 4]] {
        &self.d
    }
}
pub const STEAM: [C; 2] = [0xE8EEF6, 0xAEB8C8];

fn inside(l: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut is = false;
    let mut b = l[l.len() - 1];
    for a in l {
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            is = !is;
        }
        b = *a;
    }
    is
}

/// A picture that's drawn once and kept. Its own nought is at `at` in it.
pub struct Pic {
    pub px: Px,
    pub at: (f64, f64),
}
thread_local! {
    static KEPT: RefCell<HashMap<String, Rc<Pic>>> = RefCell::default();
}
/// The one called `key`, `w` by `h` with its nought at `at`: drawn (with nought there) if it hasn't been yet.
pub fn pic(key: &str, w: i32, h: i32, at: (f64, f64), draw: impl FnOnce(&mut Px)) -> Rc<Pic> {
    if let Some(p) = KEPT.with_borrow(|k| k.get(key).cloned()) {
        return p;
    }
    let mut px = Px::new(w, h);
    px.with(|px| {
        px.shift(at.0, at.1);
        draw(px);
    });
    let p = Rc::new(Pic { px, at });
    KEPT.with_borrow_mut(|k| {
        if k.len() > 160 {
            k.clear();
        }
        k.insert(key.into(), p.clone());
    });
    p
}
/// None of them is needed any more.
pub fn forget() {
    KEPT.with_borrow_mut(HashMap::clear);
    LARGE.set(None);
}
thread_local! {
    static LARGE: RefCell<Option<Rc<dyn std::any::Any>>> = const { RefCell::new(None) };
}
/// Something too big to keep more than one of: the last one, if it's the right one.
pub fn large<T: 'static>(right: impl Fn(&T) -> bool) -> Option<Rc<T>> {
    LARGE.with_borrow(Clone::clone)?.downcast::<T>().ok().filter(|t| right(t))
}
pub fn keep_large<T: 'static>(t: Rc<T>) {
    LARGE.set(Some(t));
}

// ------------------------------------------------------------- turns that go round again ---

/// When it's Companion `i`'s turn, if there are more turns than Companions: they go round again.
pub fn own(q: &[f64], i: usize, many: usize) -> impl Iterator<Item = f64> {
    q.iter().copied().skip(i).step_by(many)
}
/// The least time from one turn to the next.
pub fn gap(q: &[f64]) -> f64 {
    q.windows(2).map(|w| w[1] - w[0]).fold(f64::MAX, f64::min)
}
/// Who the story is with when two take turns at these times: it goes over to the other one between them.
pub fn to_and_fro(t: f64, q: &[f64]) -> f64 {
    q.windows(2).enumerate().map(|(i, w)| if i % 2 == 0 { 1.0 } else { -1.0 } * ease((t - w[0] - 0.2) / (w[1] - w[0] - 0.8))).sum()
}
