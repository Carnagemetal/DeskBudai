//! The small windows round a joined group, as pictures: the one bar along the bottom of them all that's typed in, the button
//! on a join that takes them apart, and the dashed outline where one that's held near will land. Only the drawing (as
//! premultiplied BGRA): win.rs has the windows.
#![cfg_attr(not(windows), allow(dead_code))]

use crate::bubble::paint;
use crate::chat::fit;
use crate::gfx::{rounded, words};
use crate::pics::{self, Tray};
use crate::skin::{R, cover, shade};
use tiny_skia::{FillRule, LineCap, PathBuilder, Pixmap, Stroke, StrokeDash, Transform};

/// How tall the bar is, how long it takes to slide out, and how big the button is with the ring round it. In ordinary
/// pixels, and ms.
pub const TALL: f32 = 62.0;
pub const SLIDE: f32 = 250.0;
pub const LINK: f32 = 36.0;

pub struct Pic {
    pub px: Vec<u32>,
    pub w: usize,
    pub h: usize,
}
fn bgra(pm: &Pixmap) -> impl Iterator<Item = u32> + '_ {
    pm.data().chunks_exact(4).map(|c| (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32)
}

/// Any picture, as its window wants it.
pub fn pic(pm: &Pixmap) -> Pic {
    Pic { px: bgra(pm).collect(), w: pm.width() as usize, h: pm.height() as usize }
}
/// What one of a group says, on a little pill, `seen` of the way solid.
pub fn pill(t: &str, k: f32, seen: f32) -> Pic {
    capsule(t, k, seen, (27, 29, 38), (117, 117, 127))
}
/// The name of a task group that has just been started, over the first of them.
pub fn name(t: &str, k: f32, seen: f32) -> Pic {
    capsule(t, k, seen, (84, 58, 217), (84, 58, 217))
}
fn capsule(t: &str, k: f32, seen: f32, fill: (u8, u8, u8), line: (u8, u8, u8)) -> Pic {
    let size = 14.0 * k;
    let t = fit(t, size, 260.0 * k);
    let (w, h) = (crate::gfx::measure(&t, false, size) + 28.0 * k, 30.0 * k);
    let Some(mut pm) = Pixmap::new((w + 2.0 * k).ceil() as u32, (h + 2.0 * k).ceil() as u32) else { return Pic { px: vec![0], w: 1, h: 1 } };
    if let Some(p) = rounded(k, k, w, h, h / 2.0) {
        pm.fill_path(&p, &paint(fill.0, fill.1, fill.2, 255), FillRule::Winding, Transform::identity(), None);
        pm.stroke_path(&p, &paint(line.0, line.1, line.2, 255), &Stroke { width: 1.2 * k, ..Default::default() }, Transform::identity(), None);
    }
    words(&mut pm.as_mut(), &t, false, size, 15.0 * k, 21.0 * k, &paint(240, 241, 246, 255));
    let seen = seen.clamp(0.0, 1.0);
    pm.data_mut().iter_mut().for_each(|v| *v = (*v as f32 * seen) as u8);
    pic(&pm)
}

/// What a click in the bar is on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum On {
    Field,
    Mic,
    /// add a picture, take one that waits out again, and send them
    Plus,
    Off(usize),
    Send,
    /// anywhere else on it: the group is dragged by it
    Edge,
    Out,
}
/// The bar under a group that's `wide` real pixels wide, at a scale of `k`. Its window has room for the shadow at both sides
/// and below (`margin`), and its top is the bottom of the group.
#[derive(Clone, PartialEq, Debug)]
pub struct Bar {
    pub wide: i32,
    pub k: f32,
    pub margin: i32,
    /// Pictures in Chat: the ones that wait are in a row of their own over the field
    pub pics: Tray,
}
/// How tall that row is.
const PICS: f32 = 54.0;
impl Bar {
    pub fn tall(&self) -> i32 {
        ((TALL + self.more()) * self.k).round() as i32
    }
    fn more(&self) -> f32 {
        if self.pics.some() { PICS } else { 0.0 }
    }
    fn strip(&self) -> R {
        R { x: self.margin as f32 + 16.0 * self.k, y: 12.0 * self.k, w: self.wide as f32 - 28.0 * self.k, h: 42.0 * self.k }
    }
    /// The + button, when pictures can be added.
    fn plus(&self) -> Option<R> {
        self.pics.on.then(|| R { x: self.margin as f32 + 12.0 * self.k, w: 40.0 * self.k, ..self.mic() })
    }
    fn mic(&self) -> R {
        let s = 40.0 * self.k;
        R { x: (self.margin + self.wide) as f32 - 12.0 * self.k - s, y: (11.0 + self.more()) * self.k, w: s, h: s }
    }
    fn field(&self) -> R {
        let x = self.margin as f32 + if self.pics.on { 60.0 } else { 12.0 } * self.k;
        R { x, y: self.mic().y, w: self.mic().x - 10.0 * self.k - x, h: 40.0 * self.k }
    }
    /// Where the words go: x, y, width and height in its window, clear of the field's rounded ends.
    pub fn text_box(&self) -> (i32, i32, i32, i32) {
        let (f, r) = (self.field(), 14.0 * self.k);
        ((f.x + r) as i32, f.y as i32, (f.w - 2.0 * r) as i32, f.h as i32)
    }
    pub fn hit(&self, x: i32, y: i32) -> On {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        if let Some(i) = pics::crosses(&self.pics, self.strip(), self.k).iter().position(|r| r.dist(0.0, fx, fy) <= 0.0) {
            On::Off(i)
        } else if self.plus().is_some_and(|r| r.dist(0.0, fx, fy) <= 0.0) {
            On::Plus
        } else if self.mic().dist(0.0, fx, fy) <= 0.0 {
            if self.pics.list.is_empty() { On::Mic } else { On::Send }
        } else if self.field().dist(0.0, fx, fy) <= 0.0 {
            On::Field
        } else if x >= self.margin && x < self.margin + self.wide && y >= 0 && y < self.tall() {
            On::Edge
        } else {
            On::Out
        }
    }
    /// How it looks when `out` of it (0 to 1) has come out from under the group. `hint`: what the empty field says, until the
    /// real one is over it. `state` 1: listening, 2: thinking, so the microphone's place is for stopping it.
    pub fn draw(&self, out: f32, hint: &str, state: u8) -> Pic {
        let (k, m) = (self.k, self.margin as f32);
        let (w, h) = ((self.wide + 2 * self.margin) as usize, (self.tall() + self.margin) as usize);
        let round = 20.0 * k;
        // it hangs from inside the group: only what's below the edge can be seen
        let low = self.tall() as f32 * out;
        let body = R { x: m, y: -4.0 * round, w: self.wide as f32, h: 4.0 * round + low };
        let mut px = vec![0u32; w * h];
        for (y, row) in px.chunks_exact_mut(w).enumerate() {
            let fy = y as f32 + 0.5;
            for (x, o) in row.iter_mut().enumerate() {
                let fx = x as f32 + 0.5;
                let d = body.dist(round, fx, fy);
                if d < -2.0 * k {
                    // (a faint seam under the faces)
                    let s = if y as f32 <= k { 34 } else { 0 };
                    *o = 0xFF00_0000 | s << 16 | s << 8 | s;
                    continue;
                }
                let on = cover(d);
                let (mut a, mut line) = (on, 0.0);
                if self.margin > 0 {
                    line = (0.5 + d + k).clamp(0.0, 1.0) * on;
                    a = on + shade(|x, y| body.dist(round, x, y), fx, fy, k) * (1.0 - on);
                }
                let c = |v: f32| (v * line).round() as u32;
                *o = ((a * 255.0).round() as u32) << 24 | c(104.0) << 16 | c(108.0) << 8 | c(117.0);
            }
        }
        // the field and the microphone move down with it
        let Some(mut pm) = Pixmap::new(w as u32, self.tall() as u32) else { return Pic { px, w, h } };
        let (up, id) = (low - self.tall() as f32, Transform::identity());
        let (f, b) = (self.field(), self.mic());
        if let Some(p) = rounded(f.x, f.y + up, f.w, f.h, f.h / 2.0) {
            pm.fill_path(&p, &paint(crate::skin::FIELD.0, crate::skin::FIELD.1, crate::skin::FIELD.2, 255), FillRule::Winding, id, None);
        }
        let size = 15.0 * k;
        words(&mut pm.as_mut(), &fit(hint, size, f.w - 30.0 * k), false, size, f.x + 15.0 * k, f.y + up + f.h / 2.0 + 5.3 * k, &paint(152, 154, 168, 255));
        if let Some(p) = rounded(b.x, b.y + up, b.w, b.h, b.h / 2.0) {
            pm.fill_path(&p, &match state { 0 => paint(84, 58, 217, 255), 1 => paint(214, 92, 74, 255), _ => paint(229, 72, 77, 255) }, FillRule::Winding, id, None);
        }
        let (cx, cy) = (b.x + b.w / 2.0, b.y + up + b.h / 2.0);
        if state == 2 {
            if let Some(p) = rounded(cx - 6.5 * k, cy - 6.5 * k, 13.0 * k, 13.0 * k, 2.5 * k) {
                pm.fill_path(&p, &paint(255, 255, 255, 255), FillRule::Winding, id, None);
            }
        } else if state == 0 && !self.pics.list.is_empty() {
            pics::arrow_up(&mut pm, (cx, cy), k);
        } else {
            crate::chat::mic_icon(&mut pm, cx, cy, k);
        }
        if let Some(r) = self.plus() {
            pics::plus(&mut pm, R { y: r.y + up, ..r }, k);
        }
        if self.pics.some() {
            let s = self.strip();
            pics::strip(&mut pm, &self.pics, R { y: s.y + up, ..s }, k);
        }
        for (o, c) in px.iter_mut().zip(bgra(&pm)) {
            if c >> 24 > 0 && *o >> 24 == 255 {
                let left = 255 - (c >> 24);
                let mix = |sh: u32| ((c >> sh & 255) + (*o >> sh & 255) * left / 255).min(255) << sh;
                *o = 0xFF00_0000 | mix(16) | mix(8) | mix(0);
            }
        }
        Pic { px, w, h }
    }
}

/// The button on a join: a link, or a broken one once it's been clicked. `seen` 0 to 1.
pub fn link(k: f32, broken: bool, seen: f32) -> Pic {
    let n = (LINK * k).round().max(8.0) as usize;
    let Some(mut pm) = Pixmap::new(n as u32, n as u32) else { return Pic { px: vec![0; n * n], w: n, h: n } };
    let (c, id) = (n as f32 / 2.0, Transform::identity());
    let a = |v: f32| (v * seen.clamp(0.0, 1.0)) as u8;
    let mut disc = |r: f32, p: &tiny_skia::Paint| {
        if let Some(s) = rounded(c - r, c - r, 2.0 * r, 2.0 * r, r) {
            pm.fill_path(&s, p, FillRule::Winding, id, None);
        }
    };
    disc(c - 0.5, &paint(0, 0, 0, a(255.0)));
    disc(14.0 * k, &if broken { paint(58, 61, 74, a(255.0)) } else { paint(84, 58, 217, a(255.0)) });
    // two links of a chain, one through the other, on a slant
    let turn = Transform::from_rotate_at(-45.0, c, c);
    let line = Stroke { width: 1.9 * k, line_cap: LineCap::Round, ..Default::default() };
    let white = paint(255, 255, 255, a(255.0));
    for side in [-1.0f32, 1.0] {
        let (r, far, near) = (2.9 * k, 7.2 * k * side, 1.0 * k * side);
        let mut b = PathBuilder::new();
        b.move_to(c + near, c - r);
        b.line_to(c + far - r * side, c - r);
        b.cubic_to(c + far + r * 0.35 * side, c - r, c + far + r * 0.35 * side, c + r, c + far - r * side, c + r);
        b.line_to(c + near, c + r);
        if !broken {
            b.move_to(c, c);
            b.line_to(c + 3.0 * k * side, c);
        }
        if let Some(p) = b.finish() {
            pm.stroke_path(&p, &white, &line, turn, None);
        }
    }
    if broken {
        let mut b = PathBuilder::new();
        b.move_to(c - 6.5 * k, c - 6.5 * k);
        b.line_to(c + 6.5 * k, c + 6.5 * k);
        if let Some(p) = b.finish() {
            pm.stroke_path(&p, &white, &line, id, None);
        }
    }
    Pic { px: bgra(&pm).collect(), w: n, h: n }
}

/// Where one will land: dashes round a place `side` real pixels across.
pub fn landing(side: i32, k: f32) -> Pic {
    let n = side.max(8) as usize;
    let Some(mut pm) = Pixmap::new(n as u32, n as u32) else { return Pic { px: vec![0; n * n], w: n, h: n } };
    let e = 4.0 * k;
    if let Some(p) = rounded(e, e, n as f32 - 2.0 * e, n as f32 - 2.0 * e, n as f32 * 0.08) {
        pm.fill_path(&p, &paint(139, 116, 255, 46), FillRule::Winding, Transform::identity(), None);
        pm.stroke_path(&p, &paint(190, 178, 255, 255), &Stroke { width: 2.0 * k, dash: StrokeDash::new(vec![8.0 * k, 6.0 * k], 0.0), ..Default::default() }, Transform::identity(), None);
    }
    Pic { px: bgra(&pm).collect(), w: n, h: n }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `SHOTS=folder` saves pictures.
    #[test]
    fn pictures() {
        let save = |name: &str, p: &Pic| {
            assert_eq!(p.px.len(), p.w * p.h);
            if let Ok(dir) = std::env::var("SHOTS") {
                std::fs::write(format!("{dir}/{name}-{}x{}.bgra", p.w, p.h), p.px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
            }
        };
        let b = Bar { wide: 1830, k: 2.0, margin: 36, pics: Default::default() };
        for (n, out) in [0.0, 0.5, 1.0].into_iter().enumerate() {
            let p = b.draw(out, "Message Buddy (Claude)", n as u8);
            save(&format!("bar-{n}"), &p);
            // solid black as far down as it's out, and nothing but shadow under that
            let at = |y: f32| p.px[(y * b.tall() as f32) as usize * p.w + p.w / 2] >> 24;
            assert!(out == 0.0 || at(out - 0.05) == 255, "{out}");
            assert!(out == 1.0 || at((out + 0.4).min(0.98)) < 130, "{out}");
        }
        let (x, y, w, h) = b.text_box();
        assert_eq!([b.hit(x, y + 4), b.hit(x + w, y + h - 4), b.hit(b.margin + b.wide - 50, 60), b.hit(b.margin + 4, 60), b.hit(4, 60)], [On::Field, On::Field, On::Mic, On::Edge, On::Out]);
        for (n, p) in [link(2.0, false, 1.0), link(2.0, true, 1.0), landing(610, 2.0)].iter().enumerate() {
            save(&format!("near-{n}"), p);
        }
        // the narrowest group there can be, with and without a line round it
        assert!(Bar { wide: 384, k: 1.0, margin: 0, pics: Default::default() }.text_box().2 > 200);
        assert_eq!(Bar { wide: 384, k: 1.0, margin: 0, pics: Default::default() }.draw(1.0, "", 0).w, 384);
        // with pictures waiting: a row of their own over the field
        let mut b = Bar { pics: Tray { on: true, ..Default::default() }, ..b };
        let (tall, y) = (b.tall(), b.text_box().1);
        assert_eq!(b.hit(b.margin + 50, 60), On::Plus);
        b.pics.list = vec![pics::Pic::new(&pics::tests::file(&pics::tests::plant(800, 600), image::ImageFormat::Png)).unwrap(); 2];
        b.pics.who = Some(pics::Who { names: "Claude".into(), ..Default::default() });
        assert!(b.tall() > tall && b.text_box().1 > y);
        let c = pics::crosses(&b.pics, b.strip(), b.k)[1];
        assert_eq!([b.hit((c.x + c.w / 2.0) as i32, (c.y + c.h / 2.0) as i32), b.hit(b.margin + b.wide - 50, b.tall() - 60)], [On::Off(1), On::Send]);
        save("bar-pictures", &b.draw(1.0, "Message Buddy (Claude)", 0));
    }
}
