//! The brush the update scenes are drawn with: big flat squares, letters of squares, and a few rounds. Everything's in the
//! scene's own units (a window is 250 across), and squares land on whole pixels, so the pixel art is sharp at any size.

use crate::acts::{Brush, Eye, solid};
use crate::grp::{Pose, cl, shelf};
use crate::spring::Eyes;
use tiny_skia::{BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap, Point, RadialGradient, SpreadMode, Stroke, Transform};

/// A colour, 0xRRGGBB.
pub type C = u32;
pub const TEAL: C = 0x40D6BF;
pub const VIO: C = 0xB8A1FF;
pub const GOLD: C = 0xFFC740;
pub const SHELL: C = 0xF2F0FF;
pub const GREY: C = 0x9999AD;
pub const WHITE: C = 0xF2F5FA;
pub const PURE: C = 0xFFFFFF;
pub const DUSK: C = 0x291F4D;
pub const RED: C = 0xFF5B52;
/// The line round a window.
pub const LINE: C = 0x75757F;

pub fn rgb(c: C) -> (u8, u8, u8) {
    ((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub fn hex(c: (u8, u8, u8)) -> C {
    (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32
}
pub fn blend(a: C, b: C, k: f32) -> C {
    let (a, b, k) = (rgb(a), rgb(b), cl(k));
    let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * k).round() as u8;
    hex((m(a.0, b.0), m(a.1, b.1), m(a.2, b.2)))
}

/// The letters, three squares wide and five tall: a row each, the left square the highest bit.
pub(super) fn glyph(c: char) -> Option<[u8; 5]> {
    Some(match c {
        'A' => [7, 5, 7, 5, 5], 'B' => [6, 5, 6, 5, 6], 'C' => [7, 4, 4, 4, 7], 'D' => [6, 5, 5, 5, 6], 'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4], 'G' => [7, 4, 5, 5, 7], 'H' => [5, 5, 7, 5, 5], 'I' => [7, 2, 2, 2, 7], 'J' => [1, 1, 1, 5, 7],
        'K' => [5, 5, 6, 5, 5], 'L' => [4, 4, 4, 4, 7], 'M' => [5, 7, 7, 5, 5], 'N' => [6, 5, 5, 5, 5], 'O' => [7, 5, 5, 5, 7],
        'P' => [7, 5, 7, 4, 4], 'Q' => [7, 5, 5, 7, 1], 'R' => [6, 5, 6, 5, 5], 'S' => [7, 4, 7, 1, 7], 'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7], 'V' => [5, 5, 5, 5, 2], 'W' => [5, 5, 7, 7, 5], 'X' => [5, 5, 2, 5, 5], 'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7], '0' => [7, 5, 5, 5, 7], '1' => [2, 6, 2, 2, 7], '2' => [7, 1, 7, 4, 7], '3' => [7, 1, 7, 1, 7],
        '4' => [5, 5, 7, 1, 1], '5' => [7, 4, 7, 1, 7], '6' => [7, 4, 7, 5, 7], '7' => [7, 1, 2, 2, 2], '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7], '%' => [5, 1, 2, 4, 5], '+' => [0, 2, 7, 2, 0], '?' => [7, 1, 3, 0, 2], '!' => [2, 2, 2, 0, 2],
        '\'' => [2, 2, 0, 0, 0], '-' => [0, 0, 7, 0, 0], '.' => [0, 0, 0, 0, 2], ':' => [0, 2, 0, 2, 0], ' ' => [0; 5],
        _ => return None,
    })
}
/// A name in those letters, as far as it has any; at most `most` of them.
pub fn plain(name: &str, most: usize) -> String {
    let l: String = name.to_uppercase().chars().filter(|c| glyph(*c).is_some()).collect();
    let l: String = l.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(most).collect();
    let l = l.trim_end().to_string();
    if l.is_empty() { "BUDDY".into() } else { l }
}
pub fn wide(s: &str, p: f32) -> f32 {
    (s.chars().count() as f32 * 4.0 - 1.0) * p
}
/// The same number from 0 to 1 every time for `n`.
pub fn rnd(n: f32) -> f32 {
    let x = (n as f64 * 127.1 + 311.7).sin() * 43758.5453;
    (x - x.floor()) as f32
}

#[derive(Clone, Copy, PartialEq)]
pub enum Al {
    Left,
    Mid,
    Right,
}

pub struct Pen<'a> {
    pub pm: &'a mut Pixmap,
    pub at: Transform,
    /// how solid everything is
    pub al: f32,
    kept: Vec<(Transform, f32, [i32; 4])>,
    /// only what's in here is drawn, in the picture's pixels: left, top, right, foot
    pub clip: [i32; 4],
    /// light and shapes take away what's there instead
    pub cut: bool,
}
impl<'a> Pen<'a> {
    /// `k` is how many pixels a unit is; the scene's corner lands on (x, y), in pixels.
    pub fn new(pm: &'a mut Pixmap, k: f32, x: f32, y: f32) -> Pen<'a> {
        let clip = [0, 0, pm.width() as i32, pm.height() as i32];
        Pen { pm, at: Transform::from_row(k, 0.0, 0.0, k, x, y), al: 1.0, kept: vec![], clip, cut: false }
    }
    pub fn save(&mut self) {
        self.kept.push((self.at, self.al, self.clip));
    }
    pub fn back(&mut self) {
        if let Some(k) = self.kept.pop() {
            (self.at, self.al, self.clip) = k;
        }
    }
    /// Draw this with what it changes put back afterwards.
    pub fn with(&mut self, f: impl FnOnce(&mut Self)) {
        self.save();
        f(self);
        self.back();
    }
    pub fn shift(&mut self, x: f32, y: f32) {
        self.at = self.at.pre_translate(x, y);
    }
    pub fn scale(&mut self, x: f32, y: f32) {
        self.at = self.at.pre_scale(x, y);
    }
    /// In radians, clockwise.
    pub fn turn(&mut self, r: f32) {
        self.at = self.at.pre_concat(Transform::from_rotate(r.to_degrees()));
    }
    fn blend(&self) -> BlendMode {
        if self.cut { BlendMode::DestinationOut } else { BlendMode::SourceOver }
    }
    fn upright(&self) -> bool {
        self.at.kx.abs() < 1e-5 && self.at.ky.abs() < 1e-5
    }
    /// How many pixels a unit is.
    pub fn k(&self) -> f32 {
        (self.at.sx * self.at.sx + self.at.ky * self.at.ky).sqrt()
    }
    /// The pixels a box of these units covers.
    fn px_box(&self, x: f32, y: f32, w: f32, h: f32) -> [i32; 4] {
        let (a, b) = (self.at.sx * x + self.at.tx, self.at.sx * (x + w) + self.at.tx);
        let (c, d) = (self.at.sy * y + self.at.ty, self.at.sy * (y + h) + self.at.ty);
        [a.min(b).round() as i32, c.min(d).round() as i32, a.max(b).round() as i32, c.max(d).round() as i32]
    }
    /// Nothing outside this is drawn, till `back`.
    pub fn only(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let b = self.px_box(x, y, w, h);
        self.clip = [self.clip[0].max(b[0]), self.clip[1].max(b[1]), self.clip[2].min(b[2]), self.clip[3].min(b[3])];
    }
    /// The same, in the picture's pixels.
    pub fn only_px(&mut self, b: [i32; 4]) {
        self.clip = [self.clip[0].max(b[0]), self.clip[1].max(b[1]), self.clip[2].min(b[2]), self.clip[3].min(b[3])];
    }
    /// None of this could be seen (so there's no need to work it out).
    pub fn unseen(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        if !self.upright() {
            return false;
        }
        let b = self.px_box(x, y, w, h);
        b[2] < self.clip[0] || b[0] > self.clip[2] || b[3] < self.clip[1] || b[1] > self.clip[3]
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: C) {
        self.rect_a(x, y, w, h, c, 1.0);
    }
    pub fn rect_a(&mut self, x: f32, y: f32, w: f32, h: f32, c: C, a: f32) {
        let a = cl(self.al * a);
        if a < 0.004 || w <= 0.0 || h <= 0.0 {
            return;
        }
        if !self.upright() {
            if let Some(r) = tiny_skia::Rect::from_xywh(x, y, w, h) {
                self.pm.fill_rect(r, &solid(rgb(c), a), self.at, None);
            }
            return;
        }
        let mut b = self.px_box(x, y, w, h);
        // (never too thin to be seen)
        (b[2], b[3]) = (b[2].max(b[0] + 1), b[3].max(b[1] + 1));
        self.fill_px(b, c, a);
    }
    fn fill_px(&mut self, b: [i32; 4], c: C, a: f32) {
        let (x0, y0, x1, y1) = (b[0].max(self.clip[0]), b[1].max(self.clip[1]), b[2].min(self.clip[2]), b[3].min(self.clip[3]));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (r, g, b) = rgb(c);
        let n = (a * 256.0).round() as u32;
        let side = self.pm.width() as usize * 4;
        for row in self.pm.data_mut().chunks_exact_mut(side).skip(y0 as usize).take((y1 - y0) as usize) {
            let row = &mut row[x0 as usize * 4..x1 as usize * 4];
            if n >= 256 {
                row.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[r, g, b, 255]));
            } else {
                for p in row.chunks_exact_mut(4) {
                    for (p, c) in p.iter_mut().zip([r, g, b, 255]) {
                        *p = ((*p as u32 * (256 - n) + c as u32 * n + 128) >> 8) as u8;
                    }
                }
            }
        }
    }
    /// One of the squares of the app's pixel art, on their grid.
    pub fn px(&mut self, x: f32, y: f32, s: f32, c: C) {
        let q = 3.125 * s;
        self.rect((x / q).round() * q, (y / q).round() * q, q, q, c);
    }
    /// A round made of squares `p` across.
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: C, p: f32) {
        self.disc_a(x, y, r, c, p, 1.0);
    }
    pub fn disc_a(&mut self, x: f32, y: f32, r: f32, c: C, p: f32, a: f32) {
        let (x, y) = ((x / p).round() * p, (y / p).round() * p);
        if self.unseen(x - r - p, y - r - p, 2.0 * (r + p), 2.0 * (r + p)) {
            return;
        }
        let n = (r / p).ceil() as i32;
        for j in -n..n {
            let h = r * r - (j as f32 + 0.5).powi(2) * p * p;
            let w = if h > 0.0 { (h.sqrt() / p).round() } else { 0.0 };
            if w > 0.0 {
                self.rect_a(x - w * p, y + j as f32 * p, 2.0 * w * p, p, c, a);
            }
        }
    }
    /// A plus sign.
    pub fn plus(&mut self, x: f32, y: f32, p: f32, c: C) {
        self.rect(x - p * 0.5, y - p * 1.5, p, p * 3.0, c);
        self.rect(x - p * 1.5, y - p * 0.5, p, p, c);
        self.rect(x + p * 0.5, y - p * 0.5, p, p, c);
    }
    /// A picture from rows of letters: `pal` says what colour each is.
    pub fn art(&mut self, rows: &[&str], pal: &[(char, C)], x: f32, y: f32, p: f32, flip: bool) {
        for (j, r) in rows.iter().enumerate() {
            let n = r.len();
            // (next to each other, the same ones are one long one)
            let at = |i: usize| r.as_bytes()[if flip { n - 1 - i } else { i }] as char;
            let mut i = 0;
            while i < n {
                let ch = at(i);
                let many = (i..n).take_while(|k| at(*k) == ch).count();
                if let Some(c) = pal.iter().find(|c| c.0 == ch) {
                    self.rect(x + i as f32 * p, y + j as f32 * p, many as f32 * p, p, c.1);
                }
                i += many;
            }
        }
    }
    /// A picture `w` by `h` with its middle here, in squares of `q`: `f` says what colour each is, from where its own middle
    /// is, if any.
    pub fn sheet(&mut self, x: f32, y: f32, w: f32, h: f32, q: f32, f: impl Fn(f32, f32) -> Option<C>) {
        let (cols, rows) = ((w / q).ceil() as i32, (h / q).ceil() as i32);
        let (x0, y0) = (x - w / 2.0, y - h / 2.0);
        for j in 0..rows {
            let top = y0 + j as f32 * q;
            if self.unseen(x0, top, w, q) {
                continue;
            }
            let at = |i: i32| f((i as f32 + 0.5) * q - w / 2.0, (j as f32 + 0.5) * q - h / 2.0);
            let (mut i, mut was) = (0, None);
            for n in 0..=cols {
                let c = if n < cols && !self.unseen(x0 + n as f32 * q, top, q, q) { at(n) } else { None };
                if c != was || n == cols {
                    if let Some(c) = was {
                        self.rect(x0 + i as f32 * q, top, (n - i) as f32 * q, q, c);
                    }
                    (i, was) = (n, c);
                }
            }
        }
    }
    /// A line made of squares of `s`, on a grid of 3.
    pub fn dots(&mut self, (x0, y0): (f32, f32), (x1, y1): (f32, f32), s: f32, c: C) {
        let n = ((x1 - x0).abs().max((y1 - y0).abs()) / 3.0).ceil().max(1.0) as i32;
        let q = |v: f32| (v / 3.0).round() * 3.0;
        for i in 0..=n {
            let k = i as f32 / n as f32;
            self.rect(q(x0 + (x1 - x0) * k) - s / 2.0, q(y0 + (y1 - y0) * k) - s / 2.0, s, s, c);
        }
    }
    /// Words in the app's square letters: `p` is how big a square is, `y` their top. Each letter `i` is `wave(i)` lower.
    pub fn word_by(&mut self, s: &str, x: f32, y: f32, p: f32, al: Al, col: impl Fn(usize) -> C, wave: impl Fn(usize) -> f32) {
        let w = wide(s, p);
        let left = match al {
            Al::Left => x,
            Al::Mid => x - w / 2.0,
            Al::Right => x - w,
        };
        if self.al < 0.004 {
            return;
        }
        // to whole pixels, so that every square of a letter is as big as the next
        let k = self.k();
        let q = if self.upright() { (p * k + 0.3).floor().max(1.0) } else { p * k };
        for (i, ch) in s.chars().enumerate() {
            let Some(rows) = glyph(ch.to_ascii_uppercase()) else { continue };
            let (lx, ly) = (left + i as f32 * 4.0 * p, y + wave(i));
            if self.unseen(lx - p, ly - p, 5.0 * p, 7.0 * p) {
                continue;
            }
            // (a little smaller than asked for: it stays in the middle of its place)
            let off = (p * k - q) / 2.0;
            let (ox, oy) = ((self.at.sx * lx + self.at.tx + off * 3.0).round(), (self.at.sy * ly + self.at.ty + off * 5.0).round());
            for (j, r) in rows.iter().enumerate() {
                let mut n = 0;
                while n < 3 {
                    let run = (n..3).take_while(|b| r >> (2 - b) & 1 == 1).count();
                    if run > 0 {
                        if self.upright() {
                            let (a, b) = (ox + n as f32 * q, oy + j as f32 * q);
                            let al = cl(self.al);
                            self.fill_px([a as i32, b as i32, (a + run as f32 * q) as i32, (b + q) as i32], col(i), al);
                        } else {
                            self.rect(lx + n as f32 * p, ly + j as f32 * p, run as f32 * p + 0.05, p + 0.05, col(i));
                        }
                    }
                    n += run.max(1);
                }
            }
        }
    }
    pub fn word(&mut self, s: &str, x: f32, y: f32, p: f32, c: C, al: Al) {
        self.word_by(s, x, y, p, al, |_| c, |_| 0.0);
    }
    /// The same with a dark edge, over whatever is behind.
    pub fn big(&mut self, s: &str, x: f32, y: f32, p: f32, c: C, al: Al) {
        self.big_edge(s, x, y, p, c, al, 0x0B0713);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn big_edge(&mut self, s: &str, x: f32, y: f32, p: f32, c: C, al: Al, edge: C) {
        for (a, b) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0), (-1.0, 1.0)] {
            self.word(s, x + a * p * 0.7, y + b * p * 0.7, p, edge, al);
        }
        self.word(s, x, y, p, c, al);
    }

    // ---- rounds, lines and light ----

    fn paint(&mut self, path: Option<tiny_skia::Path>, c: C, a: f32) {
        let a = cl(self.al * a);
        let Some(p) = path.filter(|_| a > 0.004) else { return };
        let m = self.mask();
        let mut how = solid(rgb(c), a);
        how.blend_mode = self.blend();
        self.pm.fill_path(&p, &how, FillRule::Winding, self.at, m.as_ref());
    }
    /// For what isn't drawn a square at a time, while only a part is to be drawn on.
    pub fn mask(&self) -> Option<tiny_skia::Mask> {
        let (w, h) = (self.pm.width(), self.pm.height());
        if self.clip == [0, 0, w as i32, h as i32] {
            return None;
        }
        let mut m = tiny_skia::Mask::new(w, h)?;
        let [a, b, c, d] = self.clip;
        if c > a && d > b {
            let r = tiny_skia::Rect::from_ltrb(a as f32, b as f32, c as f32, d as f32)?;
            m.fill_path(&PathBuilder::from_rect(r), FillRule::Winding, false, Transform::identity());
        }
        Some(m)
    }
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: C) {
        self.paint(crate::acts::ellipse(x, y, rx, ry), c, 1.0);
    }
    pub fn poly(&mut self, l: &[(f32, f32)], c: C) {
        self.poly_a(l, c, 1.0);
    }
    pub fn poly_a(&mut self, l: &[(f32, f32)], c: C, a: f32) {
        let mut b = PathBuilder::new();
        for (i, p) in l.iter().enumerate() {
            if i == 0 { b.move_to(p.0, p.1) } else { b.line_to(p.0, p.1) }
        }
        b.close();
        self.paint(b.finish(), c, a);
    }
    /// A box with round corners, and the line round one.
    pub fn lump(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: C) {
        self.paint(crate::acts::pill(x, y, w, h, r), c, 1.0);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn lump_line(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: C, thick: f32) {
        self.stroke(crate::acts::pill(x + thick / 2.0, y, w - thick, h - thick / 2.0, r), c, thick);
    }
    pub fn line(&mut self, l: &[(f32, f32)], c: C, w: f32) {
        self.stroke(crate::acts::line(l), c, w);
    }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, c: C, w: f32) {
        self.stroke(crate::acts::ellipse(x, y, r, r), c, w);
    }
    fn stroke(&mut self, p: Option<tiny_skia::Path>, c: C, w: f32) {
        let a = cl(self.al);
        let Some(p) = p.filter(|_| a > 0.004 && w > 0.05) else { return };
        let s = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        let m = self.mask();
        self.pm.stroke_path(&p, &solid(rgb(c), a), &s, self.at, m.as_ref());
    }
    /// Light: this colour in the middle, gone at `r`. (Up to `from` it's as strong as it gets.)
    pub fn glow(&mut self, x: f32, y: f32, from: f32, r: f32, c: C, a: f32) {
        let a = cl(self.al * a);
        if a < 0.004 || r <= 0.0 || self.unseen(x - r, y - r, 2.0 * r, 2.0 * r) {
            return;
        }
        let stops = vec![GradientStop::new(cl(from / r), tone(c, a)), GradientStop::new(1.0, tone(c, 0.0))];
        let Some(shader) = RadialGradient::new(Point::from_xy(x, y), Point::from_xy(x, y), r, stops, SpreadMode::Pad, Transform::identity()) else { return };
        let p = Paint { shader, anti_alias: false, blend_mode: self.blend(), ..Paint::default() };
        self.lit(x - r, y - r, 2.0 * r, 2.0 * r, &p);
    }
    /// The light of something blazing in the middle of a window `s` across, added to what's there.
    pub fn light(&mut self, (x, y): (f32, f32), s: f32, a: f32) {
        let mid = Point::from_xy(x + s * 0.5, y + s * 0.52);
        let stops = vec![GradientStop::new(0.05, tone(0xFFECAA, cl(a))), GradientStop::new(1.0, tone(0xFFBE3C, cl(a * 0.55)))];
        let Some(shader) = RadialGradient::new(mid, mid, s * 0.76, stops, SpreadMode::Pad, Transform::identity()) else { return };
        self.lit(x, y, s, s, &Paint { shader, anti_alias: false, blend_mode: BlendMode::Plus, ..Paint::default() });
    }
    /// A shade over a box, lighter round a middle: (how far from `from` to `r`, how solid).
    #[allow(clippy::too_many_arguments)]
    pub fn shade(&mut self, x: f32, y: f32, from: f32, r: f32, (bx, by, bw, bh): (f32, f32, f32, f32), c: C, stops: &[(f32, f32)]) {
        let al = self.al;
        let l = stops.iter().map(|(k, a)| GradientStop::new((from + (r - from) * k) / r, tone(c, a * al))).collect();
        let Some(shader) = RadialGradient::new(Point::from_xy(x, y), Point::from_xy(x, y), r, l, SpreadMode::Pad, Transform::identity()) else { return };
        self.lit(bx, by, bw, bh, &Paint { shader, anti_alias: false, ..Paint::default() });
    }
    /// From the top of this down: (how far, colour, how solid).
    pub fn fade(&mut self, x: f32, y: f32, w: f32, h: f32, (from, to): (f32, f32), stops: &[(f32, C, f32)]) {
        let al = self.al;
        let l = stops.iter().map(|(k, c, a)| GradientStop::new(*k, tone(*c, a * al))).collect();
        let Some(shader) = LinearGradient::new(Point::from_xy(0.0, from), Point::from_xy(0.0, to), l, SpreadMode::Pad, Transform::identity()) else { return };
        let p = Paint { shader, anti_alias: false, ..Paint::default() };
        self.lit(x, y, w, h, &p);
    }
    /// From left to right.
    pub fn fade_across(&mut self, x: f32, y: f32, w: f32, h: f32, stops: &[(f32, C, f32)]) {
        let al = self.al;
        let l = stops.iter().map(|(k, c, a)| GradientStop::new(*k, tone(*c, a * al))).collect();
        let Some(shader) = LinearGradient::new(Point::from_xy(x, 0.0), Point::from_xy(x + w, 0.0), l, SpreadMode::Pad, Transform::identity()) else { return };
        let p = Paint { shader, anti_alias: false, ..Paint::default() };
        self.lit(x, y, w, h, &p);
    }
    fn lit(&mut self, x: f32, y: f32, w: f32, h: f32, p: &Paint) {
        // (only as much of it as can be seen)
        let (mut l, mut t, mut r, mut b) = (x, y, x + w, y + h);
        if self.upright() {
            let (sx, sy) = (self.at.sx, self.at.sy);
            l = l.max((self.clip[0] as f32 - self.at.tx) / sx);
            r = r.min((self.clip[2] as f32 - self.at.tx) / sx);
            t = t.max((self.clip[1] as f32 - self.at.ty) / sy);
            b = b.min((self.clip[3] as f32 - self.at.ty) / sy);
        }
        if let Some(q) = tiny_skia::Rect::from_ltrb(l, t, r, b) {
            let m = if self.upright() { None } else { self.mask() };
            self.pm.fill_rect(q, p, self.at, m.as_ref());
        }
    }

    // ---- eyes ----

    /// A Companion's eyes in its own style and colour, with the window's corner at nought.
    pub fn eyes(&mut self, look: &Eyes, e: &Eye2) {
        if e.none || self.al < 0.01 {
            return;
        }
        let col = hex(look.col);
        if e.strain > 0.5 {
            // screwed up tight
            self.with(|p| {
                p.shift(125.0 + e.x, 107.5 + e.y);
                p.turn(e.roll);
                for s in [-1.0, 1.0] {
                    let (x, a, b) = (s * 46.0 * e.size, 17.0 * e.size * e.w, 13.0 * e.size * e.h);
                    p.line(&[(x + s * a, -b), (x - s * a, 0.0), (x + s * a, b)], col, 9.0);
                }
            });
            return;
        }
        let pose = Pose { open: [e.open; 2], lid: [e.lid; 2], happy: e.joy, size: 1.0, wide: e.w, tall: e.h, tilt: e.roll.to_degrees(), ..Default::default() };
        // each style's own at rest, in these units, moved by hand: they come together less than they shrink
        let (gap, y, w, h, lean) = match look.theme {
            2 => (46.0, 107.5, [52.0, 49.4], [78.0, 74.1], if look.upright { [0.0; 2] } else { [14.0, 6.0] }),
            _ => (50.0, 98.0, [57.3; 2], [68.75; 2], [0.0; 2]),
        };
        let (s, c) = e.roll.sin_cos();
        let near = gap * (1.0 + (e.size - 1.0) * 0.6);
        let l = std::array::from_fn(|i| {
            let d = if i == 0 { -near } else { near };
            let j = e.joy;
            Eye {
                x: 125.0 + e.x + d * c,
                y: y + e.y + d * s,
                w: w[i] * e.size * e.w * (1.0 + 0.18 * j),
                h: (h[i] * e.size * e.h * e.open * (1.0 - 0.2 * j)).max(4.8),
                rot: lean[i] * cl(e.open) * (1.0 - j) + e.roll.to_degrees(),
            }
        });
        // (they can be turned, faded or cut off by the scene: then they go by a picture of their own)
        let whole = self.clip == [0, 0, self.pm.width() as i32, self.pm.height() as i32];
        if self.upright() && self.al > 0.996 && whole {
            let at = self.at;
            shelf::pair(&mut Brush { pm: self.pm, at }, *look, l, &pose, 1.0);
            return;
        }
        let Some(mut own) = Pixmap::new(self.pm.width(), self.pm.height()) else { return };
        // (turned: the eyes' places are, and each one leans as much more)
        let (k, turn) = (self.k(), self.at.ky.atan2(self.at.sx));
        let l = l.map(|e| {
            let mut m = [Point::from_xy(e.x, e.y)];
            self.at.map_points(&mut m);
            Eye { x: m[0].x / k, y: m[0].y / k, rot: e.rot + turn.to_degrees(), ..e }
        });
        let pose = Pose { tilt: pose.tilt + turn.to_degrees(), ..pose };
        shelf::pair(&mut Brush { pm: &mut own, at: Transform::from_scale(k, k) }, *look, l, &pose, 1.0);
        let m = self.mask();
        let how = tiny_skia::PixmapPaint { opacity: cl(self.al), ..Default::default() };
        self.pm.draw_pixmap(0, 0, own.as_ref(), &how, Transform::identity(), m.as_ref());
    }
}
fn tone(c: C, a: f32) -> Color {
    let (r, g, b) = rgb(c);
    Color::from_rgba8(r, g, b, (cl(a) * 255.0) as u8)
}

/// How a pair is just now, from how it rests. In the scene's units.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Eye2 {
    pub x: f32,
    pub y: f32,
    pub open: f32,
    pub lid: f32,
    pub joy: f32,
    pub size: f32,
    pub w: f32,
    pub h: f32,
    /// tilted, in radians
    pub roll: f32,
    /// more than a half: screwed up tight, > <
    pub strain: f32,
    /// they aren't there
    pub none: bool,
}
pub const REST: Eye2 = Eye2 { x: 0.0, y: 0.0, open: 1.0, lid: 0.0, joy: 0.0, size: 1.0, w: 1.0, h: 1.0, roll: 0.0, strain: 0.0, none: false };
