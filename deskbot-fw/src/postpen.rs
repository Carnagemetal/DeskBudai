//! What the Message Animations (post.rs) are drawn with: a list of simple shapes, worked out once a picture, that any row of
//! the screen can then be filled from. Everything is given in the films' own units, 250 to a screen.

use super::{letter, motion, rgb565, Row, H, W};
use alloc::vec::Vec;

/// Bot pixels to one unit.
pub const U: f32 = 1.92;

pub const fn hex(c: u32) -> u16 {
    rgb565((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub fn floor(x: f32) -> i32 {
    let n = x as i32;
    if (n as f32) > x { n - 1 } else { n }
}
pub fn round(x: f32) -> i32 {
    floor(x + 0.5)
}
pub fn sin(x: f32) -> f32 {
    motion::wave(x / core::f32::consts::TAU)
}
pub fn cos(x: f32) -> f32 {
    motion::wave(x / core::f32::consts::TAU + 0.25)
}
/// The square root (0 for less than nothing).
pub fn root(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let y = f32::from_bits((x.to_bits() >> 1) + 0x1FBD_1DF5);
    let y = 0.5 * (y + x / y);
    0.5 * (y + x / y)
}
pub fn clamp(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
pub fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
pub fn ease(k: f32) -> f32 {
    let k = clamp(k);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}
/// A value that goes from key (when, what) to key, at rest at each one.
pub fn keys(t: f32, l: &[(f32, f32)]) -> f32 {
    let mut v = l[0].1;
    for w in l.windows(2) {
        if t >= w[0].0 {
            v = mix(w[0].1, w[1].1, ease((t - w[0].0) / (w[1].0 - w[0].0)));
        }
    }
    v
}
/// Up and down again between two times, and the same with softer ends.
pub fn bump(t: f32, a: f32, b: f32) -> f32 {
    if t <= a || t >= b { 0.0 } else { sin(core::f32::consts::PI * ease((t - a) / (b - a))) }
}
pub fn hill(t: f32, a: f32, b: f32) -> f32 {
    if t <= a || t >= b {
        return 0.0;
    }
    let s = sin(core::f32::consts::PI * (t - a) / (b - a));
    s * s
}
/// Always the same number, 0 to 1, for each `n`.
pub fn chance(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B1) ^ 0x5BD1_E995;
    x = (x ^ (x >> 15)).wrapping_mul(0x85EB_CA6B);
    ((x ^ (x >> 13)) & 0xFFFF) as f32 / 65_536.0
}

/// Where things land: x' = a x + c y + e, y' = b x + d y + f.
#[derive(Clone, Copy)]
struct Mat {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: f32,
}
impl Mat {
    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }
    fn then(&self, x: f32, y: f32, turn: f32, sx: f32, sy: f32) -> Mat {
        let (s, c) = if turn == 0.0 { (0.0, 1.0) } else { (sin(turn), cos(turn)) };
        let (e, f) = self.at(x, y);
        Mat { a: (self.a * c + self.c * s) * sx, b: (self.b * c + self.d * s) * sx, c: (self.c * c - self.a * s) * sy, d: (self.d * c - self.b * s) * sy, e, f }
    }
    fn straight(&self) -> bool {
        self.b.abs() < 0.002 && self.c.abs() < 0.002
    }
}

/// Pixel art: rows of letters, and what colour each letter is (any other is nothing).
pub type Art = [&'static str];
pub type Pal = &'static [(u8, u16)];
#[derive(Clone, Copy)]
enum Pic {
    Art(&'static Art),
    /// made for this picture: where it starts in `Pen::cells`
    Own(usize),
}
#[derive(Clone, Copy)]
enum What {
    /// straight, with its edges on whole pixels, so that two side by side meet
    Rect { x0: f32, x1: f32 },
    Quad([(f32, f32); 4]),
    /// `line`: only its edge, this wide
    Oval { x: f32, y: f32, rx: f32, ry: f32, line: f32 },
    /// a piece of a ring, to the right (1) or to the left (-1)
    Arc { x: f32, y: f32, r: f32, line: f32, side: f32 },
    Round { x0: f32, x1: f32, y0: f32, y1: f32, r: f32, line: f32 },
    /// where the row's start is in it, and how far each pixel goes, in cells
    Grid { pic: Pic, w: u16, h: u16, inv: Mat, pal: Pal },
    /// fat pixel letters: where they are in `Pen::cells`, and how big a pixel is
    Word { x: f32, y: f32, p: f32, from: usize, len: usize },
    /// the words given to it (`Words`)
    Words { x: f32, y: f32 },
}
struct Item {
    /// the rows and columns it may touch
    y0: f32,
    y1: f32,
    clip: (f32, f32),
    col: u16,
    a: f32,
    what: What,
}
/// Words in the bot's own letters, drawn beforehand: a bit a pixel, `scale` times as big as the screen.
#[derive(Default)]
pub struct Words {
    pub w: usize,
    pub h: usize,
    pub scale: usize,
    pub bits: Vec<u8>,
}
impl Words {
    pub fn new(w: usize, h: usize, scale: usize) -> Words {
        Words { w, h, scale, bits: alloc::vec![0; w.div_ceil(8) * h] }
    }
    pub fn set(&mut self, x: usize, y: usize) {
        if x < self.w && y < self.h {
            self.bits[y * self.w.div_ceil(8) + x / 8] |= 1 << (x % 8);
        }
    }
    fn has(&self, x: usize, y: usize) -> bool {
        self.bits[y * self.w.div_ceil(8) + x / 8] >> (x % 8) & 1 == 1
    }
}

pub struct Pen {
    list: Vec<Item>,
    /// where those in front of the eyes start
    front: usize,
    cells: Vec<u8>,
    m: Mat,
    /// how solid what's drawn now is, 0 to 1
    pub a: f32,
    /// only between these (x0, y0, x1, y1), in units
    clip: (f32, f32, f32, f32),
    pub words: Words,
}
const ALL: (f32, f32, f32, f32) = (-20.0, -20.0, W as f32 + 20.0, H as f32 + 20.0);
impl Default for Pen {
    fn default() -> Pen {
        Pen { list: Vec::new(), front: 0, cells: Vec::new(), m: Mat { a: U, b: 0.0, c: 0.0, d: U, e: 0.0, f: 0.0 }, a: 1.0, clip: ALL, words: Words::default() }
    }
}
impl Pen {
    /// A new picture. `by`: where its corner is, in units (one window of several).
    pub fn wipe(&mut self, by: (f32, f32)) {
        self.list.clear();
        self.cells.clear();
        self.front = usize::MAX;
        self.m = Mat { a: U, b: 0.0, c: 0.0, d: U, e: -by.0 * U, f: -by.1 * U };
        (self.a, self.clip) = (1.0, ALL);
    }
    /// What comes now goes over the eyes.
    pub fn over_eyes(&mut self) {
        self.front = self.front.min(self.list.len());
    }
    /// Draw something moved, turned and made bigger.
    pub fn at(&mut self, x: f32, y: f32, turn: f32, size: f32, f: impl FnOnce(&mut Pen)) {
        self.at_xy(x, y, turn, (size, size), f);
    }
    pub fn at_xy(&mut self, x: f32, y: f32, turn: f32, size: (f32, f32), f: impl FnOnce(&mut Pen)) {
        let was = self.m;
        self.m = was.then(x, y, turn, size.0, size.1);
        f(self);
        self.m = was;
    }
    /// Fainter.
    pub fn faint(&mut self, a: f32, f: impl FnOnce(&mut Pen)) {
        let was = self.a;
        self.a = was * clamp(a);
        f(self);
        self.a = was;
    }
    /// Only inside this box.
    pub fn inside(&mut self, x: f32, y: f32, w: f32, h: f32, f: impl FnOnce(&mut Pen)) {
        let was = self.clip;
        let (a, b) = (self.m.at(x, y), self.m.at(x + w, y + h));
        self.clip = (was.0.max(a.0), was.1.max(a.1), was.2.min(b.0), was.3.min(b.1));
        f(self);
        self.clip = was;
    }
    fn add(&mut self, y0: f32, y1: f32, col: u16, what: What) {
        let (y0, y1) = (y0.max(self.clip.1), y1.min(self.clip.3));
        if y1 > y0 && self.a > 0.015 && y1 > 0.0 && y0 < H as f32 {
            self.list.push(Item { y0, y1, clip: (self.clip.0, self.clip.2), col, a: self.a, what });
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: u16) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let m = self.m;
        if m.straight() {
            let (a, b) = (m.at(x, y), m.at(x + w, y + h));
            self.add(a.1.min(b.1), a.1.max(b.1), col, What::Rect { x0: a.0.min(b.0), x1: a.0.max(b.0) });
        } else {
            self.quad([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], col);
        }
    }
    /// Four corners in order, none of them pushed in.
    pub fn quad(&mut self, p: [(f32, f32); 4], col: u16) {
        let p = p.map(|p| self.m.at(p.0, p.1));
        let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        self.add(lo, hi, col, What::Quad(p));
    }
    /// One square of the app's pixel art, on its grid.
    pub fn dot(&mut self, x: f32, y: f32, size: f32, col: u16) {
        let c = 3.125 * size;
        self.rect(round(x / c) as f32 * c, round(y / c) as f32 * c, c, c, col);
    }
    fn size(&self) -> (f32, f32) {
        let m = self.m;
        if m.straight() { (m.a.abs(), m.d.abs()) } else { (root(m.a * m.a + m.b * m.b), root(m.c * m.c + m.d * m.d)) }
    }
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, line: f32, col: u16) {
        let ((x, y), (kx, ky)) = (self.m.at(x, y), self.size());
        let (rx, ry, line) = (rx * kx, ry * ky, line * ky);
        self.add(y - ry - line, y + ry + line, col, What::Oval { x, y, rx, ry, line });
    }
    /// Part of a ring round (x, y), towards one side and `tip` up or down from it.
    pub fn arc(&mut self, x: f32, y: f32, r: f32, line: f32, side: f32, tip: f32, col: u16) {
        let ((x, y), k) = (self.m.at(x, y), self.size().1);
        let (r, line) = (r * k, line * k);
        self.add(y + r * sin(tip - 0.6), y + r * sin(tip + 0.6), col, What::Arc { x, y, r, line, side });
    }
    /// A box with round corners. `line`: only its edge, this wide.
    pub fn round(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, line: f32, col: u16) {
        let (a, b, k) = (self.m.at(x, y), self.m.at(x + w, y + h), self.size().1);
        let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
        self.add(y0, y1, col, What::Round { x0, x1, y0, y1, r: (r * k).min((x1 - x0) / 2.0).min((y1 - y0) / 2.0), line: line * k });
    }
    /// Pixel art with its top left corner at (x, y) and squares of `p`.
    pub fn art(&mut self, art: &'static Art, pal: Pal, x: f32, y: f32, p: f32) {
        let (w, h) = (art.iter().map(|r| r.len()).max().unwrap_or(0), art.len());
        self.grid(Pic::Art(art), (w, h), pal, x, y, p);
    }
    /// The same, made on the spot: `f` says what's in each cell.
    pub fn made(&mut self, (w, h): (usize, usize), pal: Pal, x: f32, y: f32, p: f32, f: impl Fn(usize, usize) -> u8) {
        let from = self.cells.len();
        self.cells.extend((0..w * h).map(|i| f(i % w, i / w)));
        self.grid(Pic::Own(from), (w, h), pal, x, y, p);
    }
    fn grid(&mut self, pic: Pic, (w, h): (usize, usize), pal: Pal, x: f32, y: f32, p: f32) {
        // cells to pixels, and back
        let m = self.m.then(x, y, 0.0, p, p);
        let by = m.a * m.d - m.b * m.c;
        if by.abs() < 0.01 {
            return;
        }
        let (a, b, c, d) = (m.d / by, -m.b / by, -m.c / by, m.a / by);
        let inv = Mat { a, b, c, d, e: -(a * m.e + c * m.f), f: -(b * m.e + d * m.f) };
        let (lo, hi) = [(0, 0), (w, 0), (0, h), (w, h)].iter().fold((f32::MAX, f32::MIN), |s, c| {
            let y = m.at(c.0 as f32, c.1 as f32).1;
            (s.0.min(y), s.1.max(y))
        });
        self.add(lo, hi, 0, What::Grid { pic, w: w as u16, h: h as u16, inv, pal });
    }
    /// How wide words in the fat pixel letters are.
    pub fn wide(s: &str, p: f32) -> f32 {
        (s.chars().count() * 4) as f32 * p - p
    }
    /// Words in the app's pixel letters, from (x, y) to the right.
    pub fn word(&mut self, s: &str, x: f32, y: f32, p: f32, col: u16) {
        let from = self.cells.len();
        self.cells.extend(s.chars().map(|c| if c.is_ascii() { c.to_ascii_uppercase() as u8 } else { b'.' }));
        let (at, k) = (self.m.at(x, y), self.size().1);
        self.add(at.1, at.1 + 5.0 * p * k, col, What::Word { x: at.0, y: at.1, p: p * k, from, len: self.cells.len() - from });
    }
    /// The same with (x, y) in the middle of its top.
    pub fn word_mid(&mut self, s: &str, x: f32, y: f32, p: f32, col: u16) {
        self.word(s, x - Pen::wide(s, p) / 2.0, y, p, col);
    }
    /// `words`, with the middle of its top at (x, y).
    pub fn given(&mut self, x: f32, y: f32, col: u16) {
        let s = self.words.scale.max(1) as f32;
        let (at, w, h) = (self.m.at(x, y), self.words.w as f32 / s, self.words.h as f32 / s);
        self.add(at.1, at.1 + h, col, What::Words { x: at.0 - w / 2.0, y: at.1 });
    }

    /// Any of the rows from `y0` to `y1` have something in front of the eyes.
    pub fn touches(&self, y0: i32, y1: i32) -> bool {
        self.list[self.front.min(self.list.len())..].iter().any(|i| i.y1 > y0 as f32 && i.y0 < y1 as f32)
    }
    /// Row `y` of what's behind the eyes, or in front of them. `k`: how many times as big as the bot's screen the row is.
    pub fn row<R: Row + ?Sized>(&self, row: &mut R, k: i32, y: i32, front: bool) {
        let at = self.front.min(self.list.len());
        let (k, yy) = (k as f32, (y as f32 + 0.5) / k as f32);
        for i in if front { &self.list[at..] } else { &self.list[..at] } {
            if yy >= i.y0 && yy < i.y1 {
                self.draw(i, row, k, yy);
            }
        }
    }
    fn draw<R: Row + ?Sized>(&self, i: &Item, row: &mut R, k: f32, y: f32) {
        let clip = (i.clip.0.max(0.0), i.clip.1.min(W as f32));
        // from a to b (bot pixels), with soft ends when it's solid
        let mut run = |a: f32, b: f32, soft: bool| {
            let (a, b) = (a.max(clip.0) * k, b.min(clip.1) * k);
            if b <= a {
                return;
            }
            if i.a < 0.985 {
                row.veil(round(a), round(b), i.col, (i.a * 256.0) as i32);
            } else if !soft {
                row.span(round(a), round(b), i.col);
            } else {
                let (x0, x1) = (floor(a), floor(b));
                if x0 == x1 {
                    row.part(x0, i.col, ((b - a) * 256.0) as i32);
                } else {
                    row.part(x0, i.col, 256 - ((a - x0 as f32) * 256.0) as i32);
                    row.span(x0 + 1, x1, i.col);
                    row.part(x1, i.col, ((b - x1 as f32) * 256.0) as i32);
                }
            }
        };
        match i.what {
            What::Rect { x0, x1 } => run(x0, x1, false),
            What::Quad(p) => {
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                for n in 0..4 {
                    let (a, b) = (p[n], p[(n + 1) % 4]);
                    if (a.1 <= y) != (b.1 <= y) {
                        let x = a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1);
                        (lo, hi) = (lo.min(x), hi.max(x));
                    }
                }
                run(lo, hi, true);
            }
            What::Oval { x, y: cy, rx, ry, line } => {
                let across = |rx: f32, ry: f32| {
                    let d = (y - cy) / ry.max(0.01);
                    rx * root(1.0 - d * d)
                };
                if line == 0.0 {
                    let w = across(rx, ry);
                    run(x - w, x + w, true);
                } else {
                    let (o, i) = (across(rx + line / 2.0, ry + line / 2.0), across(rx - line / 2.0, ry - line / 2.0));
                    if i <= 0.0 {
                        run(x - o, x + o, true);
                    } else {
                        run(x - o, x - i, true);
                        run(x + i, x + o, true);
                    }
                }
            }
            What::Arc { x, y: cy, r, line, side } => {
                let across = |r: f32| root(r * r - (y - cy) * (y - cy));
                let (o, i) = (across(r + line / 2.0), across(r - line / 2.0));
                if side > 0.0 { run(x + i, x + o, true) } else { run(x - o, x - i, true) }
            }
            What::Round { x0, x1, y0, y1, r, line } => {
                let inset = |y0: f32, y1: f32, r: f32| {
                    let d = (y0 + r - y).max(y - (y1 - r)).max(0.0);
                    r - root(r * r - d * d)
                };
                let e = inset(y0, y1, r);
                if line == 0.0 || y < y0 + line || y >= y1 - line {
                    run(x0 + e, x1 - e, true);
                } else {
                    let i = line + inset(y0 + line, y1 - line, (r - line).max(0.0));
                    run(x0 + e, x0 + i, true);
                    run(x1 - i, x1 - e, true);
                }
            }
            What::Grid { pic, w, h, inv, pal } => {
                // along the row: where it's in the picture at all
                let (mut lo, mut hi) = (clip.0, clip.1);
                let (u0, v0) = (inv.c * y + inv.e, inv.d * y + inv.f);
                for (at, by, most) in [(u0, inv.a, w as f32), (v0, inv.b, h as f32)] {
                    if by.abs() < 1e-5 {
                        if at < 0.0 || at >= most {
                            return;
                        }
                    } else {
                        let (a, b) = (-at / by, (most - at) / by);
                        (lo, hi) = (lo.max(a.min(b)), hi.min(a.max(b)));
                    }
                }
                let (mut x, end) = (round(lo * k), round(hi * k));
                let (du, dv) = (inv.a / k, inv.b / k);
                while x < end {
                    let p = x as f32 + 0.5;
                    let (u, v) = ((u0 + du * p).clamp(0.0, w as f32 - 0.01), (v0 + dv * p).clamp(0.0, h as f32 - 0.01));
                    let (cu, cv) = (u as i32, v as i32);
                    // how many pixels until the next square, one way or the other
                    let far = |at: f32, cell: i32, by: f32| {
                        if by.abs() < 1e-6 {
                            1e6
                        } else if by > 0.0 {
                            (cell as f32 + 1.0 - at) / by
                        } else {
                            (at - cell as f32) / -by
                        }
                    };
                    let n = (far(u, cu, du).min(far(v, cv, dv)) as i32 + 1).min(end - x);
                    let c = match pic {
                        Pic::Art(a) => a[cv as usize].as_bytes().get(cu as usize).copied().unwrap_or(b'.'),
                        Pic::Own(from) => self.cells[from + cv as usize * w as usize + cu as usize],
                    };
                    if let Some((_, col)) = pal.iter().find(|p| p.0 == c) {
                        if i.a < 0.985 { row.veil(x, x + n, *col, (i.a * 256.0) as i32) } else { row.span(x, x + n, *col) }
                    }
                    x += n;
                }
            }
            What::Word { x, y: y0, p, from, len } => {
                let r = (((y - y0) / p) as usize).min(4);
                for (n, c) in self.cells[from..from + len].iter().enumerate() {
                    let x = x + n as f32 * 4.0 * p;
                    if x + 3.0 * p <= clip.0 || x >= clip.1 {
                        continue;
                    }
                    let bits = letter(*c)[r];
                    for b in 0..3 {
                        if bits >> (2 - b) & 1 == 1 {
                            run(x + b as f32 * p, x + (b + 1) as f32 * p, false);
                        }
                    }
                }
            }
            What::Words { x, y: y0 } => {
                let (t, s) = (&self.words, self.words.scale.max(1) as f32);
                let r = ((y - y0) * s) as usize;
                if r >= t.h {
                    return;
                }
                let mut n = 0;
                while n < t.w {
                    let a = n;
                    while n < t.w && t.has(n, r) {
                        n += 1;
                    }
                    if n > a {
                        run(x + a as f32 / s, x + n as f32 / s, false);
                    }
                    n += 1;
                }
            }
        }
    }
}
