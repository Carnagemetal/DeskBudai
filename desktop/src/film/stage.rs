//! What the films draw on: the real chat box, whatever its size. The films were all drawn for one of 448 by 600; here the
//! header, the messages and the field of that are laid over the real ones, and the real messages are the ones that move.

use super::*;
use crate::acts::{Eye, solid};
use crate::gfx;
use crate::grp::update::pen::{Eye2, Pen, rgb};
use crate::spring::Eyes;
use tiny_skia::{BlendMode, Color, FilterQuality, Paint, Pixmap, PixmapPaint, Transform};

/// A message as it was in the box: its picture (nothing where the paper is), and where its corner was, in real pixels from the
/// corner of the box.
#[derive(Clone)]
pub struct Card {
    pub pm: Pixmap,
    pub x: f32,
    pub y: f32,
}
/// The box as it is, in real pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Room {
    /// the box's corner in the window's picture, and its size
    pub at: (f32, f32),
    pub size: (f32, f32),
    /// where the messages begin and end, from the corner
    pub body: (f32, f32),
    pub team: bool,
}
/// From the films' units to real pixels. Across it's the same everywhere; the messages may be a little taller than wide, so
/// that they fill the real room; and what's left over in a very tall box is at the top of them.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    room: Room,
    pub z: f64,
    pub zy: f64,
    zh: f64,
    left: f64,
    /// spare room between the header and the scene, in real pixels
    pub slack: f64,
    /// how far everything shakes just now, in real pixels
    shake: (f64, f64),
}
impl Map {
    pub fn new(room: Room) -> Map {
        let (w, body) = (room.size.0 as f64, (room.body.1 - room.body.0).max(1.0) as f64);
        let deep = FOOT - TOP;
        let z = (w / CW).min(body / deep / 0.8);
        let zy = (body / deep).min(z * 1.3);
        Map { room, z, zy, zh: room.body.0 as f64 / (TOP + if room.team { 99.0 } else { 0.0 }), left: (w - CW * z) / 2.0, slack: body - deep * zy, shake: (0.0, 0.0) }
    }
    pub fn x(&self, x: f64) -> f64 {
        self.left + x * self.z
    }
    /// How far down the box, for things that go from the header to the messages without a jump.
    pub fn y(&self, y: f64) -> f64 {
        let head = |y: f64| self.room.body.0 as f64 - (TOP - y) * self.zh;
        let body = |y: f64| self.room.body.1 as f64 - (FOOT - y) * self.zy;
        if self.slack < 1.0 {
            return if y < TOP { head(y) } else { body(y) };
        }
        // (over a stretch, so that nobody hurries)
        let (a, b) = (60.0, 240.0);
        if y <= a { head(y) } else if y >= b { body(y) } else { mix(head(a), body(b), (y - a) / (b - a)) }
    }
    /// The other way round.
    pub fn back(&self, x: f64, y: f64) -> (f64, f64) {
        let (mut lo, mut hi) = (-400.0, 900.0);
        for _ in 0..40 {
            let m = (lo + hi) / 2.0;
            if self.y(m) < y { lo = m } else { hi = m }
        }
        ((x - self.left) / self.z, (lo + hi) / 2.0)
    }
    /// Where the row of squares that a real row shows is: `rows` of them, the first of the messages being the 44th. None: above
    /// them all.
    fn row(&self, py: f64) -> Row {
        let (top, foot) = (self.room.body.0 as f64, self.room.body.1 as f64);
        if py < top {
            Row::At(((TOP - (top - py) / self.zh) / CP).floor() as i32)
        } else if py < top + self.slack {
            Row::Spare
        } else {
            Row::At(((FOOT - (foot - py) / self.zy) / CP).floor() as i32)
        }
    }
    /// How big a pair of eyes that rests like this is, and where, with the eyes this style has.
    pub fn rests(&self, look: &Eyes, e: &[Eye; 2], k: f32) -> Spot {
        let (h, y) = if look.theme == 2 { (78.0, 107.5) } else { (68.75, 98.0) };
        let s = (e[0].h.max(e[1].h) * k) as f64 / self.z / h;
        let (x, at) = (((e[0].x + e[1].x) / 2.0 * k) as f64, ((e[0].y + e[1].y) / 2.0 * k) as f64);
        let (x, y) = self.back(x, at + (107.5 - y) * s * self.z);
        Spot { x, y, s }
    }
}
enum Row {
    At(i32),
    Spare,
}

/// How a pair is drawn: its style and colour, or a face of its own (a picture `side` across of the whole screen).
#[derive(Clone)]
pub struct Look {
    pub eyes: Eyes,
    pub own: Option<Pixmap>,
}
/// The pen a scene draws words, cards and lines with, in the box's units. What it changes (`shift`, `alpha`, `only`) lasts till
/// the end of `with`.
pub struct G<'a> {
    pub p: Pen<'a>,
    map: Map,
    pub cx: &'a Cx,
    cards: &'a [Option<Card>],
    /// how far the messages are on their way to where the film has them
    tidy: f64,
    t: f64,
    /// where a click presses which button, in real pixels of the window's picture: left, top, wide, tall
    pub taps: Vec<([f32; 4], usize)>,
    /// the box as it is without any of this
    real: &'a Pixmap,
}
pub use crate::grp::update::pen::Al;
impl<'a> G<'a> {
    pub fn with(&mut self, f: impl FnOnce(&mut Self)) {
        self.p.save();
        f(self);
        self.p.back();
    }
    pub fn shift(&mut self, x: f64, y: f64) {
        self.p.shift(x as f32, y as f32);
    }
    pub fn scale(&mut self, x: f64, y: f64) {
        self.p.scale(x as f32, y as f32);
    }
    /// In radians, clockwise.
    pub fn turn(&mut self, a: f64) {
        self.p.turn(a as f32);
    }
    /// Turned and made bigger about a point.
    pub fn about(&mut self, x: f64, y: f64, turn: f64, size: f64) {
        self.shift(x, y);
        self.turn(turn);
        self.scale(size, size);
        self.shift(-x, -y);
    }
    /// So much fainter than it was.
    pub fn alpha(&mut self, a: f64) {
        self.p.al *= cl(a) as f32;
    }
    /// Nothing outside this box is drawn. (Not once it's turned.)
    pub fn only(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.p.only(x as f32, y as f32, w as f32, h as f32);
    }
    /// Only where the messages are.
    pub fn only_chat(&mut self) {
        self.only(-9.0, TOP, CW + 18.0, FOOT - TOP);
    }

    // ---- shapes
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, c: C) {
        self.p.rect(x as f32, y as f32, w as f32, h as f32, c);
    }
    /// A box with round corners, filled, with a line round it, or both.
    #[allow(clippy::too_many_arguments)]
    pub fn round(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, fill: Option<C>, line: Option<(C, f64)>) {
        let [x, y, w, h, r] = [x, y, w, h, r].map(|v| v as f32);
        if let Some(c) = fill {
            self.p.lump(x, y, w, h, r, c);
        }
        if let Some((c, thick)) = line {
            let t = thick as f32;
            self.p.lump_line(x - t / 2.0, y - t / 2.0, w + t, h + t, r, c, t);
        }
    }
    pub fn oval(&mut self, x: f64, y: f64, rx: f64, ry: f64, c: C) {
        self.p.oval(x as f32, y as f32, rx as f32, ry as f32, c);
    }
    pub fn poly(&mut self, l: &[(f64, f64)], c: C) {
        let l: Vec<_> = l.iter().map(|p| (p.0 as f32, p.1 as f32)).collect();
        self.p.poly(&l, c);
    }
    pub fn line(&mut self, l: &[(f64, f64)], c: C, w: f64) {
        let l: Vec<_> = l.iter().map(|p| (p.0 as f32, p.1 as f32)).collect();
        self.p.line(&l, c, w as f32);
    }
    /// The same all over the box, header and all.
    pub fn dark(&mut self, c: C, a: f64) {
        self.wash(c, a, BlendMode::SourceOver);
    }
    /// The whole picture so far, mixed with a colour like this.
    pub fn wash(&mut self, c: C, a: f64, how: BlendMode) {
        let (r, g, b) = rgb(c);
        let a = cl(a * self.p.al as f64);
        if a < 0.004 {
            return;
        }
        let mut p = Paint::default();
        p.set_color(Color::from_rgba8(r, g, b, r8(a)));
        p.blend_mode = how;
        let m = self.map.room;
        if let Some(q) = tiny_skia::Rect::from_xywh(m.at.0, m.at.1, m.size.0, m.size.1) {
            self.p.pm.fill_rect(q, &p, Transform::identity(), None);
        }
    }
    /// The colours of everything so far taken out of it, this much.
    pub fn grey(&mut self, k: f64) {
        self.wash(0x808080, k, BlendMode::Saturation);
    }
    /// Everything so far in shades of this colour, each as light as it was. (tiny-skia's own way of doing it goes wrong in the dark.)
    pub fn tinge(&mut self, c: C, a: f64) {
        let lum = |c: [f32; 3]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
        let (a, own) = (a.clamp(0.0, 1.0) as f32 * self.p.al.clamp(0.0, 1.0), [rgb(c).0, rgb(c).1, rgb(c).2].map(f32::from));
        // (what each lightness turns into)
        let to: Vec<[f32; 3]> = (0..256).map(|l| {
            let l = l as f32;
            let n = own.map(|v| v + l - lum(own));
            let (lo, hi) = (n[0].min(n[1]).min(n[2]), n[0].max(n[1]).max(n[2]));
            let k = if lo < 0.0 { l / (l - lo) } else if hi > 255.0 { (255.0 - l) / (hi - l) } else { 1.0 };
            n.map(|v| l + (v - l) * k)
        }).collect();
        let (m, w, h) = (self.map.room, self.p.pm.width() as usize, self.p.pm.height() as usize);
        let edge = |v: f32, most: usize| (v.round().max(0.0) as usize).min(most);
        let (x0, x1) = (edge(m.at.0, w), edge(m.at.0 + m.size.0, w));
        for y in edge(m.at.1, h)..edge(m.at.1 + m.size.1, h) {
            for q in self.p.pm.data_mut()[(y * w + x0) * 4..(y * w + x1) * 4].chunks_exact_mut(4) {
                let n = to[lum([q[0], q[1], q[2]].map(f32::from)).round() as usize & 255];
                for (o, n) in q.iter_mut().zip(n) {
                    *o = (*o as f32 * (1.0 - a) + n * a).round() as u8;
                }
            }
        }
    }

    // ---- words
    pub fn wide(&self, s: &str, bold: bool, size: f64) -> f64 {
        gfx::measure(s, bold, size as f32) as f64
    }
    /// Words with their left end, middle or right end at `x`, standing on `y`. Gives how wide they are.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, s: &str, x: f64, y: f64, bold: bool, size: f64, c: C, al: Al) -> f64 {
        let w = self.wide(s, bold, size);
        let left = match al {
            Al::Left => x,
            Al::Mid => x - w / 2.0,
            Al::Right => x - w,
        };
        let a = self.p.al.clamp(0.0, 1.0);
        if a < 0.004 || s.is_empty() {
            return w;
        }
        let at = self.p.at;
        let how = solid(rgb(c), a);
        let plain = at.kx.abs() < 1e-4 && at.ky.abs() < 1e-4;
        // (letters keep their own shape, however tall the room is)
        let k = at.sx.hypot(at.ky);
        if k < 0.02 {
            return w;
        }
        // (all of it inside what's drawn on)
        let cut = self.p.clip;
        let (px, py) = (at.tx + left as f32 * at.sx, at.ty + y as f32 * at.sy);
        let inside = px >= cut[0] as f32 && py - size as f32 * k >= cut[1] as f32 && px + w as f32 * k + 2.0 <= cut[2] as f32 && py + size as f32 * k * 0.4 <= cut[3] as f32;
        if plain && inside && (at.sy / at.sx / (self.map.zy / self.map.z) as f32 - 1.0).abs() < 0.02 {
            gfx::words(&mut self.p.pm.as_mut(), s, bold, size as f32 * k, px, py, &how);
            return w;
        }
        // on a picture of their own, then turned
        let fs = size as f32 * k.max(0.4);
        let (pw, ph) = ((w as f32 * k.max(0.4)).ceil() as u32 + 4, (fs * 1.5).ceil() as u32 + 2);
        let Some(mut own) = Pixmap::new(pw, ph) else { return w };
        gfx::words(&mut own.as_mut(), s, bold, fs, 2.0, fs * 1.1, &solid(rgb(c), 1.0));
        let u = 1.0 / k.max(0.4);
        let fit = (self.map.z / self.map.zy) as f32;
        let t = at.pre_translate(left as f32, y as f32).pre_scale(u, u * fit).pre_translate(-2.0, -fs * 1.1);
        self.image(&own, t, FilterQuality::Bilinear);
        w
    }
    fn image(&mut self, pm: &Pixmap, t: Transform, quality: FilterQuality) {
        let how = PixmapPaint { opacity: self.p.al.clamp(0.0, 1.0), quality, ..Default::default() };
        let m = self.p.mask();
        self.p.pm.draw_pixmap(0, 0, pm.as_ref(), &how, t, m.as_ref());
    }

    /// Words in the app's square letters, `p` to a square, with their top at `y`.
    #[allow(clippy::too_many_arguments)]
    pub fn word(&mut self, s: &str, x: f64, y: f64, p: f64, c: C, al: Al) {
        self.p.word(s, x as f32, y as f32, p as f32, c, al);
    }

    // ---- pictures
    /// A picture of squares with its corner here, each `k` across (`CP` for the stage's own).
    pub fn px(&mut self, px: &Px, x: f64, y: f64, k: f64) {
        if let Some(pm) = pixmap(px) {
            self.image(&pm, self.p.at.pre_translate(x as f32, y as f32).pre_scale(k as f32, k as f32), FilterQuality::Nearest);
        }
    }
    /// A kept one, with its own nought here.
    pub fn pic(&mut self, p: &Pic, x: f64, y: f64, k: f64) {
        self.px(&p.px, x - p.at.0 * k, y - p.at.1 * k, k);
    }
    /// A whole picture of the stage, 160 by 215, or by 251 with the shelf at the top of it.
    pub fn full(&mut self, px: &Px) {
        let (map, a) = (self.map, self.p.al);
        lay(self.p.pm, px, &map, if px.h > SH { SHELF } else { 0 }, false, a);
    }

    // ---- the messages
    /// Message `i` (0 to 3) in its place, if there is one.
    pub fn msg(&mut self, i: usize) {
        self.part(i, (0.0, 0.0, 1.0, 1.0));
    }
    pub fn has(&self, i: usize) -> bool {
        self.cards.get(i).is_some_and(Option::is_some)
    }
    /// Where it is just now, in the box's units: left, top, wide, tall.
    pub fn place(&self, i: usize) -> (f64, f64, f64, f64) {
        let Some(c) = self.cards.get(i).and_then(Option::as_ref) else { return (12.0, CHAT[i].y, 330.0, CHAT[i].h) };
        let (z, zy) = (self.map.z, self.map.zy);
        let body = |y: f64| FOOT - (self.map.room.body.1 as f64 - y) / zy;
        let (w, h) = (c.pm.width() as f64 / z, c.pm.height() as f64 / zy);
        (((c.x as f64) - self.map.left) / z, mix(body(c.y as f64), CHAT[i].y, self.tidy), w, mix(h, h.min(CHAT[i].h + 6.0), self.tidy))
    }
    /// How far across its words really go, in the box's units (its picture can be wider than they are).
    pub fn reach(&self, i: usize) -> f64 {
        let Some(c) = self.cards.get(i).and_then(Option::as_ref) else { return 0.0 };
        let w = c.pm.width() as usize;
        let far = c.pm.data().chunks_exact(w * 4).filter_map(|l| l.chunks_exact(4).rposition(|p| p[3] > 8)).max().unwrap_or(0);
        self.place(i).0 + far as f64 / self.map.z
    }
    /// A piece of it: from, and how much, across and down (all 0 to 1). For breaking one up: move and turn each piece before.
    pub fn part(&mut self, i: usize, (fx, fy, fw, fh): (f64, f64, f64, f64)) {
        let (x, y, w, h) = self.place(i);
        let Some(c) = self.cards.get(i).and_then(Option::as_ref) else { return };
        let (z, zy) = (self.map.z, self.map.zy);
        let (pw, ph) = (w * z, h * zy);
        let cut = |v: f64, most: u32| (v.round().max(0.0) as u32).min(most);
        let (l, r) = (cut(fx * pw, c.pm.width()), cut((fx + fw) * pw, c.pm.width()));
        let (t, b) = (cut(fy * ph, c.pm.height()), cut((fy + fh) * ph, c.pm.height()));
        let Some(q) = (r > l && b > t).then(|| tiny_skia::IntRect::from_ltrb(l as i32, t as i32, r as i32, b as i32)).flatten() else { return };
        let Some(mut piece) = c.pm.clone_rect(q) else { return };
        // (one that's too long for its place goes out softly at the bottom)
        let soft = (14.0 * z) as u32;
        let end = (h * zy) as u32;
        if (c.pm.height() as f64) > ph + 1.0 && self.tidy > 0.0 {
            let row = piece.width() as usize * 4;
            for (j, l) in piece.data_mut().chunks_exact_mut(row).enumerate() {
                let left = (end.saturating_sub(t + j as u32) as f32 / soft.max(1) as f32).min(1.0);
                if left < 1.0 {
                    let left = mix(1.0, left as f64, self.tidy) as f32;
                    l.iter_mut().for_each(|v| *v = (*v as f32 * left) as u8);
                }
            }
        }
        let at = self.p.at.pre_translate((x + l as f64 / z) as f32, (y + t as f64 / zy) as f32).pre_scale(1.0 / z as f32, 1.0 / zy as f32);
        let still = (at.sx - 1.0).abs() < 0.004 && (at.sy - 1.0).abs() < 0.004 && at.kx.abs() < 1e-3 && at.ky.abs() < 1e-3;
        let (at, how) = if still { (Transform::from_translate(at.tx.round(), at.ty.round()), FilterQuality::Nearest) } else { (at, FilterQuality::Bilinear) };
        self.image(&piece, at, how);
    }
    /// All of them.
    pub fn all(&mut self) {
        (0..4).for_each(|i| self.msg(i));
    }
    /// All of them, each this solid, moved by this much.
    pub fn all_by(&mut self, f: impl Fn(usize) -> (f64, f64, f64)) {
        for i in 0..4 {
            let (a, x, y) = f(i);
            self.with(|g| {
                g.alpha(a);
                g.shift(x, y);
                g.msg(i);
            });
        }
    }
    /// What an empty chat says (the box has it already, under all this), this much of it.
    pub fn empty(&mut self, a: f64) {
        let a = cl(a) as f32;
        if a <= 0.0 {
            return;
        }
        let m = self.map.room;
        let (x, y) = (m.at.0.round() as i32, (m.at.1 + m.body.0).round() as i32);
        let Some(q) = tiny_skia::IntRect::from_xywh(x, y, m.size.0 as u32, (m.body.1 - m.body.0) as u32) else { return };
        if let Some(c) = self.real.clone_rect(q) {
            let how = PixmapPaint { opacity: a, ..Default::default() };
            self.p.pm.draw_pixmap(x, y, c.as_ref(), &how, Transform::identity(), None);
        }
    }

    // ---- an announcement's card
    /// The words of it, in lines that fit `room`, three at most.
    pub fn lines(&self, text: &str, size: f64, room: f64, most: usize) -> Vec<(String, bool)> {
        let mut l: Vec<(String, bool)> = vec![];
        for (n, part) in text.trim().lines().enumerate() {
            // (bold is a little wider than what `wrap` measures)
            l.extend(crate::bubble::wrap(part.trim(), if n > 0 { size } else { size * 1.06 } as f32, room as f32).into_iter().filter(|t| !t.trim().is_empty()).map(|t| (t, n == 0)));
        }
        if l.len() > most {
            l.truncate(most);
            if let Some((t, _)) = l.last_mut() {
                *t = format!("{}\u{2026}", t.trim_end().trim_end_matches(['.', ',']));
            }
        }
        l
    }
    pub fn notice_tall(&self) -> f64 {
        let s = &self.cx.said;
        34.0 + self.lines(&s.text, 16.5, 384.0, 3).len() as f64 * 24.0 + if s.btn.is_empty() { 14.0 } else { 48.0 }
    }
    /// The announcement's card with its corner here and `w` wide: `k` is how far open it is (it grows from its middle), `down`
    /// the button that's held down. Gives how tall it is. Its buttons can be pressed while it's open.
    pub fn notice(&mut self, x: f64, y: f64, w: f64, k: f64, down: Option<usize>) -> f64 {
        let said = self.cx.said.clone();
        self.card(&said, x, y, w, k, down, true)
    }
    /// The same for other words. `live`: its buttons are the real ones.
    #[allow(clippy::too_many_arguments)]
    pub fn card(&mut self, said: &Said, x: f64, y: f64, w: f64, k: f64, down: Option<usize>, live: bool) -> f64 {
        let lines = self.lines(&said.text, 16.5, w - 36.0, 3);
        let h = 34.0 + lines.len() as f64 * 24.0 + if said.btn.is_empty() { 14.0 } else { 48.0 };
        if k <= 0.0 {
            return h;
        }
        self.with(|g| {
            g.shift(x + w / 2.0, y + h / 2.0);
            g.scale(mix(0.12, 1.0, k), mix(0.28, 1.0, k));
            g.shift(-x - w / 2.0, -y - h / 2.0);
            g.alpha(k * 3.0);
            let (edge, ink) = if said.alert { (AMBER, AMBER) } else { (0x543AD9, LILAC) };
            g.round(x, y, w, h, 16.0, Some(0x282A36), Some((edge, 1.6)));
            g.alpha(k * 2.0 - 1.0);
            let mut hx = x + 16.0;
            if said.alert {
                g.poly(&[(hx + 7.0, y + 13.0), (hx, y + 26.0), (hx + 14.0, y + 26.0)], AMBER);
                g.rect(hx + 6.0, y + 17.0, 2.0, 5.0, 0);
                g.rect(hx + 6.0, y + 23.0, 2.0, 2.0, 0);
                hx += 20.0;
            }
            let head = crate::chat::fit(&said.head.to_uppercase(), 12.5, (w - 40.0) as f32);
            g.text(&head, hx, y + 25.0, true, 12.5, ink, Al::Left);
            for (i, (l, bold)) in lines.iter().enumerate() {
                g.text(l, x + 16.0, y + 50.0 + i as f64 * 24.0, *bold, 16.5, if *bold { 0xF4F5FA } else { 0xC9CBDA }, Al::Left);
            }
            g.buttons(&said.btn, x + 16.0, y + h - 44.0, down, live && k > 0.6);
        });
        h
    }
    /// A row of the announcement's buttons from here. Gives how wide it is. They're all 32 tall.
    pub fn buttons(&mut self, l: &[String], x: f64, y: f64, down: Option<usize>, live: bool) -> f64 {
        let mut bx = x;
        for (i, s) in l.iter().enumerate() {
            let q = self.wide(s, false, 13.5) + 28.0;
            self.round(bx, y, q, 32.0, 16.0, Some(if down == Some(i) { 0x7D63FF } else if i > 0 { 0x3E4150 } else { PURPLE }), None);
            self.text(s, bx + 14.0, y + 20.5, false, 13.5, 0xFFFFFF, Al::Left);
            if live {
                self.tap(i, bx, y, q, 32.0);
            }
            bx += q + 8.0;
        }
        (bx - x - 8.0).max(0.0)
    }
    /// How wide that row would be.
    pub fn buttons_wide(&self, l: &[String]) -> f64 {
        l.iter().map(|s| self.wide(s, false, 13.5) + 36.0).sum::<f64>() - 8.0
    }
    /// A click in this box presses button `i`.
    pub fn tap(&mut self, i: usize, x: f64, y: f64, w: f64, h: f64) {
        let mut l = [tiny_skia::Point::from_xy(x as f32, y as f32), tiny_skia::Point::from_xy((x + w) as f32, (y + h) as f32)];
        self.p.at.map_points(&mut l);
        self.taps.push(([l[0].x, l[0].y, l[1].x - l[0].x, l[1].y - l[0].y], i));
    }
    /// How far the scene is.
    pub fn now(&self) -> f64 {
        self.t
    }
}
fn r8(a: f64) -> u8 {
    (cl(a) * 255.0).round() as u8
}
fn pixmap(px: &Px) -> Option<Pixmap> {
    let mut pm = Pixmap::new(px.w as u32, px.h as u32)?;
    pm.data_mut().copy_from_slice(px.bytes());
    Some(pm)
}

/// A whole picture of squares over the box. Its square `from` down is the box's nought. `fill`: its first row of the messages
/// goes on up through what's spare in a tall box, and its top row to the top.
fn lay(pm: &mut Pixmap, px: &Px, map: &Map, from: i32, fill: bool, a: f32) {
    let m = map.room;
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let (x0, y0) = (m.at.0.round() as i32, m.at.1.round() as i32);
    let (bw, bh) = (m.size.0.round() as i32, m.size.1.round() as i32);
    let across: Vec<i32> = (0..bw).map(|x| {
        let i = ((x as f64 + 0.5 - map.left - map.shake.0) / map.z / CP).floor() as i32;
        if fill { i.clamp(0, px.w - 1) } else { i }
    }).collect();
    let cells = px.bytes();
    let n = (a.clamp(0.0, 1.0) * 256.0) as u32;
    let to = pm.data_mut();
    for y in 0..bh {
        let py = y0 + y;
        if py < 0 || py >= h {
            continue;
        }
        let j = match map.row(y as f64 + 0.5 - map.shake.1) {
            Row::At(j) => j + from,
            Row::Spare if fill => 45 + from,
            Row::Spare => continue,
        };
        let j = if fill { j.max(0) } else { j };
        if j < 0 || j >= px.h {
            continue;
        }
        let row = &cells[(j * px.w * 4) as usize..((j + 1) * px.w * 4) as usize];
        for (x, i) in across.iter().enumerate() {
            let x = x0 + x as i32;
            if *i < 0 || *i >= px.w || x < 0 || x >= w {
                continue;
            }
            let c = &row[*i as usize * 4..*i as usize * 4 + 4];
            if c[3] == 0 {
                continue;
            }
            let o = ((py * w + x) * 4) as usize;
            let o = &mut to[o..o + 4];
            if n >= 256 && c[3] == 255 {
                o.copy_from_slice(c);
            } else {
                let back = 256 - (c[3] as u32 * n / 255).min(256);
                for (o, c) in o.iter_mut().zip(c) {
                    *o = ((*o as u32 * back + *c as u32 * n) >> 8).min(255) as u8;
                }
            }
        }
    }
}

/// All there is to a picture.
pub struct Show<'a> {
    pub scene: &'a Scene,
    pub t: f64,
    pub cx: &'a Cx,
    pub room: Room,
    /// the leader, then the others, then any who only watch from their seats
    pub looks: &'a [Look],
    pub cards: &'a [Option<Card>],
    /// the messages over those: they make room for the film, and come back at the end if they're still there
    pub rest: Option<&'a Card>,
    /// those that have no part in it, in their seats
    pub idle: &'a [(Spot, Look)],
}
/// Draw this moment over the box's picture (without anybody's eyes). Gives where its buttons can be pressed.
pub fn draw(pm: &mut Pixmap, s: &Show) -> Vec<([f32; 4], usize)> {
    let (sc, t, cx) = (s.scene, s.t, s.cx);
    let mut map = Map::new(s.room);
    let shake = (sc.shake)(t) + sc.jolt.map_or(0.0, |f| f(t, cx));
    let shake = (shake * (t * 71.0).sin(), shake * (t * 59.0 + 1.0).sin());
    map.shake = (shake.0 * map.z, shake.1 * map.zy);
    let len = (sc.len)(cx);
    let real = pm.clone();
    let mut l = Layers { b: Px::new(SW, SH), m: Px::new(SW, SH), f: Px::new(SW, SH) };
    (sc.paint)(t, cx, &mut l);
    let m = s.room;
    let whole = |pm: &mut Pixmap, y: f32, h: f32, c: C| {
        if let Some(r) = tiny_skia::Rect::from_xywh(m.at.0, m.at.1 + y, m.size.0, h) {
            pm.fill_rect(r, &solid(rgb(c), 1.0), Transform::identity(), None);
        }
    };
    whole(pm, 0.0, m.size.1, 0);
    whole(pm, m.body.0, m.body.1 - m.body.0, PAPER);
    // ---- behind everything
    if let (true, Some(f)) = (cx.team, sc.shelf) {
        let mut tall = Px::new(SW, SH + SHELF);
        let mut shelf = Px::new(SW, SHELF);
        f(t, cx, &mut shelf);
        tall.show(&shelf, 0.0, 0.0);
        tall.show(&l.b, 0.0, SHELF as f64);
        lay(pm, &tall, &map, SHELF, true, 1.0);
    } else {
        lay(pm, &l.b, &map, 0, true, 1.0);
    }
    // ---- the words
    let tidy = if !sc.tidy { 0.0 } else if sc.when.clears() { ease(t / 0.5) } else { ease(t / 0.5).min(1.0 - ease((t - len + 0.6) / 0.6)) };
    let k = (map.z as f32, map.zy as f32);
    let mut pen = Pen::new(pm, k.0, m.at.0 + map.left as f32, 0.0);
    pen.at.sy = k.1;
    pen.at.ty = m.at.1 + m.body.1 - FOOT as f32 * k.1;
    pen.at = pen.at.pre_translate(shake.0 as f32, shake.1 as f32);
    let mut g = G { p: pen, map, cx, cards: s.cards, tidy, t, taps: vec![], real: &real };
    g.with(|g| {
        let top = if !sc.free { m.body.0 } else if m.team { m.body.0 * 99.0 / 223.0 } else { 0.0 };
        g.p.only_px([m.at.0 as i32, (m.at.1 + top).round() as i32, (m.at.0 + m.size.0) as i32, (m.at.1 + m.body.1).round() as i32]);
        if let Some(c) = s.rest.filter(|_| tidy < 1.0) {
            let how = PixmapPaint { opacity: 1.0 - ease(tidy * 1.6) as f32, ..Default::default() };
            let mask = g.p.mask();
            g.p.pm.draw_pixmap((m.at.0 + c.x).round() as i32, (m.at.1 + c.y).round() as i32, c.pm.as_ref(), &how, Transform::identity(), mask.as_ref());
        }
        (sc.words)(t, cx, g);
    });
    // ---- the header's words and the field, as they really are
    let hud = cl((sc.hud)(t)) as f32;
    if hud > 0.0 {
        header(g.p.pm, &real, &map, hud);
    }
    g.full(&l.m);
    if let Some(f) = sc.mid {
        g.with(|g| f(t, cx, g));
    }
    // ---- everybody
    let look = |w: Whose| match w {
        Whose::Lead => s.looks.first(),
        Whose::Mate(i) => s.looks.get(i + 1),
        Whose::Extra(_) => None,
    };
    for a in sc.extras.map(|f| f(t, cx)).unwrap_or_default() {
        act(&mut g, &a, look(a.who));
    }
    for (at, l) in s.idle {
        let mut e = EYES;
        e.blink(t, 2.3 + (at.x * 0.01).fract());
        act(&mut g, &Actor::at(*at, e, Whose::Lead), Some(l));
    }
    let mut others = mates(t, cx, sc);
    others.sort_by(|a, b| a.z.unwrap_or(0.0).total_cmp(&b.z.unwrap_or(0.0)));
    for a in &others {
        act(&mut g, a, look(a.who));
    }
    if let Some(f) = sc.over_team.filter(|_| cx.team) {
        g.with(|g| f(t, cx, g));
    }
    let lead = (sc.actor)(t, cx);
    act(&mut g, &lead, look(Whose::Lead));
    if let Some(f) = sc.top {
        g.with(|g| f(t, cx, g));
    }
    if let (true, Some(f)) = (cx.team, sc.shelf_front) {
        let mut tall = Px::new(SW, SH + SHELF);
        let mut shelf = Px::new(SW, SHELF);
        f(t, cx, &mut shelf);
        tall.show(&shelf, 0.0, 0.0);
        g.full(&tall);
    }
    g.full(&l.f);
    std::mem::take(&mut g.taps)
}
/// The real header and field over what's behind them: what's black in them isn't there.
fn header(pm: &mut Pixmap, real: &Pixmap, map: &Map, a: f32) {
    let (m, w) = (map.room, pm.width() as usize);
    let (dx, dy) = (map.shake.0.round() as i32, map.shake.1.round() as i32);
    let (x0, x1) = (m.at.0.max(0.0) as usize, ((m.at.0 + m.size.0) as usize).min(w));
    let rows = |a: f32, b: f32| (m.at.1 + a).round().max(0.0) as usize..((m.at.1 + b).round() as usize).min(real.height() as usize);
    let n = (a * 256.0) as u32;
    let to = pm.data_mut();
    let body = rows(m.body.0, m.body.1);
    for y in rows(0.0, m.body.0).chain(rows(m.body.1, m.size.1)) {
        // (shaken: none of the messages gets in)
        if body.contains(&y.wrapping_add_signed(-dy as isize)) {
            continue;
        }
        for x in x0..x1 {
            let i = (y * w + x) * 4;
            let Some(c) = real.pixel(x.wrapping_add_signed(-dx as isize) as u32, y.wrapping_add_signed(-dy as isize) as u32) else { continue };
            let c = [c.red(), c.green(), c.blue()];
            let most = c[0].max(c[1]).max(c[2]) as u32;
            if most == 0 {
                continue;
            }
            // (a button's dark grey covers what's behind it; the soft edge of a letter lets it through)
            let solid = (most * 7).min(256) * n >> 8;
            for (o, c) in to[i..i + 3].iter_mut().zip(c) {
                *o = ((*o as u32 * (256 - solid) + c as u32 * n) >> 8).min(255) as u8;
            }
        }
    }
}
/// Somebody, with what they wear.
fn act(g: &mut G, a: &Actor, look: Option<&Look>) {
    let k = (g.map.z * a.s) as f32;
    let m = g.map.room.at;
    let (x, y) = (m.0 as f64 + g.map.x(a.x), m.1 as f64 + g.map.y(a.y));
    let was = g.p.at;
    let shaken = (was.tx - (m.0 + g.map.left as f32), was.ty - (m.1 + g.map.room.body.1 - FOOT as f32 * g.map.zy as f32));
    g.p.save();
    g.p.at = Transform::from_row(k, 0.0, 0.0, k, x as f32 + shaken.0, y as f32 + shaken.1);
    let clothes = |g: &mut G, f: &Option<Art>| {
        if let Some(f) = f {
            let mut px = Px::new(160, 160);
            f(&mut px);
            // (squares as sharp as they can be: the same size, give or take a pixel)
            blit(g.p.pm, &px, (x as f32 + shaken.0, y as f32 + shaken.1), k * SQ as f32);
        }
    };
    clothes(g, &a.under);
    if !a.e.none {
        let e = &a.e;
        g.p.shift(-125.0, -107.5);
        match look.and_then(|l| l.own.as_ref()) {
            // a face of one's own can't be drawn as eyes: it's moved about as it is
            Some(face) => {
                let z = 250.0 / face.width().max(1) as f32;
                let t = g.p.at.pre_translate(125.0 + e.x as f32, 107.5 + e.y as f32).pre_concat(Transform::from_rotate((e.roll as f32).to_degrees())).pre_scale(e.size as f32, e.size as f32).pre_translate(-125.0, -107.5).pre_scale(z, z);
                let how = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
                g.p.pm.draw_pixmap(0, 0, face.as_ref(), &how, t, None);
            }
            None => {
                let col = match a.who {
                    Whose::Extra(c) => rgb(c),
                    _ => look.map_or((246, 246, 248), |l| l.eyes.col),
                };
                let col = e.col.map_or(col, |(c, k)| rgb(blend(crate::grp::update::pen::hex(col), c, k)));
                let l = Eyes { col, ..look.map_or(Eyes { theme: 2, col, upright: false }, |l| l.eyes) };
                let f = |v: f64| v as f32;
                g.p.eyes(&l, &Eye2 { x: f(e.x), y: f(e.y), open: f(e.open), lid: f(e.lid), joy: f(e.joy), size: f(e.size), w: f(e.w), h: f(e.h), roll: f(e.roll), strain: f(e.strain), none: false });
            }
        }
    }
    clothes(g, &a.over);
    g.p.back();
}
/// 160 by 160 squares, each `q` pixels across, with their middle here.
fn blit(pm: &mut Pixmap, px: &Px, (cx, cy): (f32, f32), q: f32) {
    if q <= 0.01 {
        return;
    }
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let (x0, y0) = (cx - 80.0 * q, cy - 80.0 * q);
    let cells = px.bytes();
    let edge = |v: f32, most: i32| (v.round() as i32).clamp(0, most);
    let (l, r, t, b) = (edge(x0, w), edge(x0 + 160.0 * q, w), edge(y0, h), edge(y0 + 160.0 * q, h));
    let across: Vec<usize> = (l..r).map(|x| (((x as f32 + 0.5 - x0) / q) as usize).min(159) * 4).collect();
    let to = pm.data_mut();
    for y in t..b {
        let j = (((y as f32 + 0.5 - y0) / q) as usize).min(159);
        let row = &cells[j * 640..(j + 1) * 640];
        let line = &mut to[((y * w + l) * 4) as usize..((y * w + r) * 4) as usize];
        for (o, i) in line.chunks_exact_mut(4).zip(&across) {
            let c = &row[*i..*i + 4];
            if c[3] == 255 {
                o.copy_from_slice(c);
            } else if c[3] > 0 {
                let back = 255 - c[3] as u32;
                for (o, c) in o.iter_mut().zip(c) {
                    *o = (*c as u32 + (*o as u32 * back + 127) / 255).min(255) as u8;
                }
            }
        }
    }
}
