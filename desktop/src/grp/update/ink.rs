//! Smooth shapes for what's drawn over the desktop (calls/): outlines written the way an SVG's are, with colours that run into
//! one another. It can also go through a drawing without a picture to find out how much room it takes.

use crate::gfx;
use tiny_skia::{Color, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Shader, SpreadMode, Stroke, Transform};

/// A colour, and how solid it is.
pub type Tone = (u32, f32);
pub enum Fill<'a> {
    No,
    One(u32),
    See(u32, f32),
    /// from one point to another, through these at even steps
    Line([f32; 4], &'a [u32]),
    LineSee([f32; 4], &'a [Tone]),
    /// from the middle (x, y) out to that far
    Round([f32; 3], &'a [Tone]),
}
use Fill::*;

pub struct Ink<'a> {
    pm: Option<&'a mut Pixmap>,
    pub at: Transform,
    /// how solid everything is
    pub al: f32,
    mask: Option<Mask>,
    /// how far what has been drawn reaches: left, top, right, bottom
    pub room: Option<[f32; 4]>,
}
impl<'a> Ink<'a> {
    pub fn new(pm: &'a mut Pixmap, at: Transform) -> Ink<'a> {
        Ink { pm: Some(pm), at, al: 1.0, mask: None, room: None }
    }
    /// It only finds out how much room it all takes.
    pub fn measure(at: Transform) -> Ink<'a> {
        Ink { pm: None, at, al: 1.0, mask: None, room: None }
    }
    /// The same again further on: moved, turned, bigger or smaller, and see-through.
    pub fn on(&mut self, x: f32, y: f32, turn: f32, size: f32, al: f32, f: impl FnOnce(&mut Self)) {
        if al <= 0.003 || size <= 0.003 {
            return;
        }
        let was = (self.at, self.al);
        let (s, c) = turn.sin_cos();
        self.at = self.at.pre_concat(Transform::from_row(c * size, s * size, -s * size, c * size, x, y));
        self.al *= al.min(1.0);
        f(self);
        (self.at, self.al) = was;
    }
    /// The same the other way round, left to right.
    pub fn flipped(&mut self, f: impl FnOnce(&mut Self)) {
        let was = self.at;
        self.at = was.pre_scale(-1.0, 1.0);
        f(self);
        self.at = was;
    }
    /// Only inside this (left, top, wide, high).
    pub fn only(&mut self, [x, y, w, h]: [f32; 4], f: impl FnOnce(&mut Self)) {
        let mut mask = self.pm.as_ref().and_then(|p| Mask::new(p.width(), p.height()));
        if let (Some(m), Some(r)) = (&mut mask, path(|b| rect(b, x, y, w, h))) {
            m.fill_path(&r, FillRule::Winding, true, self.at);
        }
        let was = std::mem::replace(&mut self.mask, mask);
        f(self);
        self.mask = was;
    }

    // ---------------------------------------------------------------------------- the shapes ---
    /// An outline, as an SVG has it: M, L, Q, C and Z.
    pub fn svg(&mut self, d: &str, fill: Fill, line: Fill, wide: f32) {
        self.shape(|b| svg(b, d), fill, line, wide);
    }
    pub fn shape(&mut self, f: impl FnOnce(&mut PathBuilder), fill: Fill, line: Fill, wide: f32) {
        if let Some(p) = path(f) {
            self.path(&p, fill, line, wide);
        }
    }
    pub fn fill(&mut self, d: &str, fill: Fill) {
        self.svg(d, fill, No, 0.0);
    }
    pub fn line(&mut self, d: &str, line: Fill, wide: f32) {
        self.svg(d, No, line, wide);
    }
    pub fn oval(&mut self, x: f32, y: f32, a: f32, b: f32, fill: Fill) {
        self.shape(|p| oval(p, x, y, a, b), fill, No, 0.0);
    }
    pub fn ring(&mut self, x: f32, y: f32, a: f32, b: f32, line: Fill, wide: f32) {
        self.shape(|p| oval(p, x, y, a, b), No, line, wide);
    }
    pub fn arc(&mut self, x: f32, y: f32, r: f32, from: f32, to: f32, line: Fill, wide: f32) {
        self.shape(|p| arc(p, x, y, r, from, to, false), No, line, wide);
    }
    pub fn round(&mut self, [x, y, w, h]: [f32; 4], r: f32, fill: Fill, line: Fill, wide: f32) {
        if let Some(p) = gfx::rounded(x, y, w, h, r) {
            self.path(&p, fill, line, wide);
        }
    }
    pub fn poly(&mut self, l: &[(f32, f32)], fill: Fill) {
        self.shape(|p| {
            lines(p, l);
            p.close();
        }, fill, No, 0.0);
    }
    pub fn along(&mut self, l: &[(f32, f32)], line: Fill, wide: f32) {
        self.shape(|p| lines(p, l), No, line, wide);
    }
    fn path(&mut self, p: &Path, fill: Fill, line: Fill, wide: f32) {
        if self.al <= 0.003 {
            return;
        }
        let b = p.bounds();
        // (it can't be seen at all, or it goes too far to be worked out)
        if !self.reach([b.left(), b.top(), b.right(), b.bottom()], wide) {
            return;
        }
        let (at, al, mask) = (self.at, self.al, self.mask.as_ref());
        let Some(pm) = self.pm.as_mut() else { return };
        if let Some(s) = shader(&fill, al) {
            pm.fill_path(p, &Paint { shader: s, ..Default::default() }, FillRule::Winding, at, mask);
        }
        if let Some(s) = shader(&line, al) {
            let how = Stroke { width: wide, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            pm.stroke_path(p, &Paint { shader: s, ..Default::default() }, &how, at, mask);
        }
    }
    /// It takes that much room. False: none of it is on the picture.
    fn reach(&mut self, [l, t, r, b]: [f32; 4], wide: f32) -> bool {
        let mut p = [(l, t), (r, t), (r, b), (l, b)].map(|(x, y)| Point { x, y });
        self.at.map_points(&mut p);
        let more = wide * self.at.sx.hypot(self.at.ky) + 2.0;
        let of = |f: fn(f32, f32) -> f32, v: fn(&Point) -> f32| p.iter().map(v).reduce(f).unwrap_or(0.0);
        let n = [of(f32::min, |p| p.x) - more, of(f32::min, |p| p.y) - more, of(f32::max, |p| p.x) + more, of(f32::max, |p| p.y) + more];
        if n.iter().any(|v| !v.is_finite() || v.abs() > 60_000.0) {
            return false;
        }
        if let Some(pm) = &self.pm {
            return n[2] > 0.0 && n[3] > 0.0 && n[0] < pm.width() as f32 && n[1] < pm.height() as f32;
        }
        self.room = Some(self.room.map_or(n, |o| [o[0].min(n[0]), o[1].min(n[1]), o[2].max(n[2]), o[3].max(n[3])]));
        true
    }
    /// A picture with its middle here, `k` of these units to one of its pixels.
    pub fn picture(&mut self, of: &Pixmap, k: f32) {
        let (w, h) = (of.width() as f32 * k, of.height() as f32 * k);
        if self.al <= 0.003 || !self.reach([-w / 2.0, -h / 2.0, w / 2.0, h / 2.0], 0.0) {
            return;
        }
        let at = self.at.pre_concat(Transform::from_row(k, 0.0, 0.0, k, -w / 2.0, -h / 2.0));
        let how = PixmapPaint { opacity: self.al, quality: FilterQuality::Bilinear, ..Default::default() };
        let mask = self.mask.as_ref();
        if let Some(pm) = self.pm.as_mut() {
            pm.draw_pixmap(0, 0, of.as_ref(), &how, at, mask);
        }
    }
    /// Nothing's left of what's in this.
    pub fn wipe(&mut self, [x, y, w, h]: [f32; 4], r: f32) {
        let (Some(pm), Some(p)) = (self.pm.as_mut(), gfx::rounded(x, y, w, h, r)) else { return };
        pm.fill_path(&p, &Paint { blend_mode: tiny_skia::BlendMode::Clear, ..Default::default() }, FillRule::Winding, self.at, None);
    }
    /// Words with their middle here, each letter `up` from the line (by its number).
    pub fn words(&mut self, s: &str, size: f32, c: u32, up: impl Fn(usize) -> f32) {
        let mut x = -gfx::measure(s, true, size) / 2.0;
        for (i, ch) in s.chars().enumerate() {
            let (p, adv) = gfx::letter(true, ch);
            if let Some(p) = p {
                self.on(x, size * 0.364 - up(i), 0.0, size, 1.0, |g| g.path(&p, One(c), No, 0.0));
            }
            x += adv * size;
        }
    }
}

fn shader(f: &Fill, al: f32) -> Option<Shader<'static>> {
    let col = |(c, a): Tone| Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, ((a * al).clamp(0.0, 1.0) * 255.0).round() as u8);
    let stops = |l: &mut dyn ExactSizeIterator<Item = Tone>| {
        let n = l.len().max(2) - 1;
        l.enumerate().map(|(i, t)| GradientStop::new(i as f32 / n as f32, col(t))).collect::<Vec<_>>()
    };
    let one = |t: Tone| Some(Shader::SolidColor(col(t)));
    let across = |[x0, y0, x1, y1]: [f32; 4], s: Vec<GradientStop>| LinearGradient::new(Point { x: x0, y: y0 }, Point { x: x1, y: y1 }, s, SpreadMode::Pad, Transform::identity());
    match f {
        No => None,
        One(c) => one((*c, 1.0)),
        See(c, a) => if *a * al < 0.003 { None } else { one((*c, *a)) },
        Line(at, l) => across(*at, stops(&mut l.iter().map(|c| (*c, 1.0)))),
        LineSee(at, l) => across(*at, stops(&mut l.iter().copied())),
        Round([x, y, r], l) => {
            let m = Point { x: *x, y: *y };
            RadialGradient::new(m, m, r.max(0.01), stops(&mut l.iter().copied()), SpreadMode::Pad, Transform::identity())
        }
    }
}
fn path(f: impl FnOnce(&mut PathBuilder)) -> Option<Path> {
    let mut b = PathBuilder::new();
    f(&mut b);
    b.finish()
}
pub fn lines(b: &mut PathBuilder, l: &[(f32, f32)]) {
    for (i, p) in l.iter().enumerate() {
        if i == 0 { b.move_to(p.0, p.1) } else { b.line_to(p.0, p.1) }
    }
}
fn rect(b: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32) {
    lines(b, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]);
    b.close();
}
pub fn oval(b: &mut PathBuilder, x: f32, y: f32, rx: f32, ry: f32) {
    let (rx, ry) = (rx.max(0.01), ry.max(0.01));
    let (a, c) = (rx * 0.5523, ry * 0.5523);
    b.move_to(x + rx, y);
    b.cubic_to(x + rx, y + c, x + a, y + ry, x, y + ry);
    b.cubic_to(x - a, y + ry, x - rx, y + c, x - rx, y);
    b.cubic_to(x - rx, y - c, x - a, y - ry, x, y - ry);
    b.cubic_to(x + a, y - ry, x + rx, y - c, x + rx, y);
    b.close();
}
/// Part of a circle. `on`: it goes on from where the outline has got to.
pub fn arc(b: &mut PathBuilder, x: f32, y: f32, r: f32, from: f32, to: f32, on: bool) {
    let n = ((to - from).abs() * (4.0 + r.sqrt())).ceil().clamp(4.0, 160.0) as usize;
    for i in 0..=n {
        let (s, c) = (from + (to - from) * i as f32 / n as f32).sin_cos();
        if i == 0 && !on { b.move_to(x + c * r, y + s * r) } else { b.line_to(x + c * r, y + s * r) }
    }
}
/// M, L, Q, C and Z, with the numbers in any of the ways they're usually written.
pub fn svg(b: &mut PathBuilder, d: &str) {
    let (mut what, mut l) = (' ', Vec::with_capacity(6));
    let put = |b: &mut PathBuilder, what: char, l: &mut Vec<f32>| {
        match (what, &l[..]) {
            ('M', &[x, y]) => b.move_to(x, y),
            ('L', &[x, y]) => b.line_to(x, y),
            ('Q', &[a, c, x, y]) => b.quad_to(a, c, x, y),
            ('C', &[a, c, e, f, x, y]) => b.cubic_to(a, c, e, f, x, y),
            _ => return,
        }
        l.clear();
    };
    let t = d.as_bytes();
    let mut i = 0;
    while i < t.len() {
        match t[i] {
            b'Z' => {
                b.close();
                i += 1;
            }
            c if c.is_ascii_uppercase() => {
                (what, i) = (c as char, i + 1);
                l.clear();
            }
            b' ' | b',' => i += 1,
            _ => {
                let end = (i + 1..t.len()).find(|j| !(t[*j].is_ascii_digit() || t[*j] == b'.')).unwrap_or(t.len());
                l.push(d[i..end].parse().unwrap_or(0.0));
                put(b, what, &mut l);
                i = end;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ink_outlines() {
        let p = path(|b| svg(b, "M-10-5L10,-5 10 5.5L-10 5.5Z")).unwrap();
        assert_eq!((p.bounds().left(), p.bounds().top(), p.bounds().right(), p.bounds().bottom()), (-10.0, -5.0, 10.0, 5.5));
        assert_eq!(p.len(), 5);
        // the room it says it needs is where it's drawn
        let draw = |g: &mut Ink| g.on(30.0, 40.0, 0.5, 2.0, 1.0, |g| g.svg("M-5-5L5-5L5 5L-5 5Z", One(0xFFFFFF), See(0xFF0000, 0.5), 2.0));
        let mut m = Ink::measure(Transform::identity());
        draw(&mut m);
        let r = m.room.unwrap();
        let mut pm = Pixmap::new(80, 80).unwrap();
        draw(&mut Ink::new(&mut pm, Transform::identity()));
        for (i, p) in pm.pixels().iter().enumerate().filter(|p| p.1.alpha() > 0) {
            let (x, y) = ((i % 80) as f32, (i / 80) as f32);
            assert!(x >= r[0] - 1.0 && x <= r[2] && y >= r[1] - 1.0 && y <= r[3], "{x} {y} {p:?} {r:?}");
        }
        assert!(pm.pixel(30, 40).unwrap().red() == 255);
        // wiped, and only a part of it
        let mut g = Ink::new(&mut pm, Transform::identity());
        g.wipe([0.0, 0.0, 80.0, 80.0], 0.0);
        g.only([0.0, 0.0, 30.0, 80.0], draw);
        assert!(pm.pixel(26, 40).unwrap().alpha() == 255 && pm.pixel(34, 40).unwrap().alpha() == 0);
    }
}
