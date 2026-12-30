//! The picture in the window: the bot's screen in a black border, which is also what it's dragged by,
//! and while a question is being typed, a field for it along the bottom. Round its edge there can be a
//! fine line, a slight bevel and a soft shadow, so it stands out from whatever is behind it. Drawn at
//! the exact size it's shown, as premultiplied BGRA for a see-through window.

use crate::engine::W;
use tiny_skia::Pixmap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    /// on the screen, at this point of the bot's 480 x 480
    Screen(u16, u16),
    /// the border: drag to move
    Border,
    /// the field questions are typed in
    Field,
    Out,
    /// a web address in the conversation
    Link,
    /// words that can be marked, and the edges the box is made bigger or smaller by (see chat::Zone::Edge)
    Words,
    Edge(u8),
    /// the Stop button on one that's thinking
    Stop,
}

/// The field's colour (red, green, blue).
pub const FIELD: (u8, u8, u8) = (38, 40, 50);

#[derive(Clone, Copy)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl R {
    /// How far (x, y) is outside this shape with corners of radius r (negative inside).
    pub fn dist(&self, r: f32, x: f32, y: f32) -> f32 {
        let (cx, cy) = (self.x + self.w / 2.0, self.y + self.h / 2.0);
        let (qx, qy) = ((x - cx).abs() - self.w / 2.0 + r, (y - cy).abs() - self.h / 2.0 + r);
        (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
    }
}

/// What a group does to one's outline: the sides another is joined to (left, top, right, bottom), those that are lit up as
/// it's about to join, and whether it's the one that what's typed in the bar goes to.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Shape {
    pub joins: [bool; 4],
    pub glow: [bool; 4],
    pub picked: bool,
}

/// A picture as dim as the rest of it.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn dimmed(mut pm: Pixmap, bright: u8) -> Pixmap {
    let light = 50 + (bright.min(100) as u32) * 206 / 100;
    if light < 256 {
        pm.data_mut().chunks_exact_mut(4).for_each(|p| p[..3].iter_mut().for_each(|c| *c = ((*c as u32 * light) >> 8) as u8));
    }
    pm
}

/// How wide the black part is and how much room there is round it, in real pixels, for this size and scale.
pub fn measures(size: u16, dpi: u32, lined: bool) -> (i32, i32) {
    let k = dpi.clamp(72, 480) as f32 / 96.0;
    let side = ((size as f32 * k).round() as usize).clamp(120, 2160);
    let edge = ((size as f32 * 0.045).max(12.0) * k).round() as usize;
    ((side + 2 * edge) as i32, if lined { (SHADOW * k).round() as i32 } else { 0 })
}

pub struct Skin {
    /// the whole window, in real pixels
    pub w: usize,
    pub h: usize,
    /// the border's width and the screen's side, in real pixels
    edge: usize,
    pub side: usize,
    /// room round the outside for the shadow
    pub margin: usize,
    pub(crate) body: R,
    radius: f32,
    /// where questions are typed, while that's open
    pub(crate) field: Option<R>,
    /// its Stop button is on show
    pub stop: bool,
    /// how much can be seen past its right side: nothing, if another is joined there
    joined: bool,
    k: f32,
    /// everything but the screen
    base: Vec<u32>,
    /// the line at the very edge: which pixels, and how much of each (of 255)
    line: Vec<(u32, u8)>,
    /// the colour that line has now, if it isn't the usual one (a task group's)
    pub tint: Option<(u8, u8, u8)>,
    out: Vec<u32>,
}

/// How much of a pixel is inside a shape whose edge is `d` away.
pub fn cover(d: f32) -> f32 {
    (0.5 - d).clamp(0.0, 1.0)
}

/// How dark the soft shadow of a shape is at (x, y), for a scale of `k`.
pub fn shade(dist: impl Fn(f32, f32) -> f32, x: f32, y: f32, k: f32) -> f32 {
    let d = dist(x, y - 4.0 * k).max(0.0) / (14.0 * k);
    0.36 * (1.0 - d).max(0.0).powi(2)
}
/// Room the shadow needs, in ordinary pixels.
pub const SHADOW: f32 = 18.0;

/// A picture of the window (`w` x `h`) turned by `turn` about its middle, on a clear square `side` wide whose
/// middle it's `off` away from. All premultiplied.
pub fn turned(px: &[u32], w: usize, h: usize, turn: f32, off: (f32, f32), side: usize, out: &mut Vec<u32>) {
    out.clear();
    out.resize(side * side, 0);
    let (sn, cs) = turn.sin_cos();
    let mid = side as f32 / 2.0;
    let at = |x: i32, y: i32| if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h { px[y as usize * w + x as usize] } else { 0 };
    // two pixels mixed, `n` 256ths of the second
    let mix = |a: u32, b: u32, n: u32| {
        let two = |sh: u32| ((((a >> sh) & 0x00FF_00FF) * (256 - n) + ((b >> sh) & 0x00FF_00FF) * n) >> 8) & 0x00FF_00FF;
        two(0) | two(8) << 8
    };
    for (i, row) in out.chunks_exact_mut(side).enumerate() {
        let dy = i as f32 + 0.5 - mid - off.1;
        for (j, o) in row.iter_mut().enumerate() {
            let dx = j as f32 + 0.5 - mid - off.0;
            let (x, y) = (dx * cs + dy * sn + w as f32 / 2.0 - 0.5, dy * cs - dx * sn + h as f32 / 2.0 - 0.5);
            if x < -1.0 || y < -1.0 || x > w as f32 || y > h as f32 {
                continue;
            }
            let (ix, iy) = (x.floor(), y.floor());
            let (fx, fy) = (((x - ix) * 256.0) as u32, ((y - iy) * 256.0) as u32);
            let (ix, iy) = (ix as i32, iy as i32);
            *o = mix(mix(at(ix, iy), at(ix + 1, iy), fx), mix(at(ix, iy + 1), at(ix + 1, iy + 1), fx), fy);
        }
    }
}

impl Skin {
    /// `size` is the screen's side in ordinary pixels, `dpi` the scale Windows uses (96 = 100%).
    pub fn new(size: u16, dpi: u32, typing: bool, lined: bool) -> Skin {
        Skin::shaped(size, dpi, typing, lined, Shape::default())
    }
    pub fn shaped(size: u16, dpi: u32, typing: bool, lined: bool, shape: Shape) -> Skin {
        let k = dpi.clamp(72, 480) as f32 / 96.0;
        let side = ((size as f32 * k).round() as usize).clamp(120, 2160);
        let edge = ((size as f32 * 0.045).max(12.0) * k).round() as usize;
        let margin = if lined { (SHADOW * k).round() as usize } else { 0 };
        let bw = side + 2 * edge;
        let radius = bw as f32 * 0.09;
        let m = margin as f32;
        // under the screen: the field, as wide as the screen, with a border of its own below
        let field = typing.then(|| R { x: m + edge as f32, y: m + (edge + side + edge / 2) as f32, w: side as f32, h: (34.0 * k).round() });
        let bh = field.map_or(bw, |f| (f.y - m + f.h) as usize + edge);
        let (w, h) = (bw + 2 * margin, bh + 2 * margin);
        let real = R { x: m, y: m, w: bw as f32, h: bh as f32 };
        // where another is joined on, the outline runs straight on into that one
        let on = |n: usize| if shape.joins[n] { radius * 2.0 + m } else { 0.0 };
        let body = R { x: real.x - on(0), y: real.y - on(1), w: real.w + on(0) + on(2), h: real.h + on(1) + on(3) };
        let past = |x: f32, y: f32| [real.x - x, real.y - y, x - real.x - real.w, y - real.y - real.h];
        let base = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
                let past = past(x, y);
                if (0..4).any(|n| shape.joins[n] && past[n] > 0.0) {
                    return 0;
                }
                let d = body.dist(radius, x, y);
                let c = field.map_or(0.0, |f| cover(f.dist(f.h * 0.3, x, y)));
                let mut col = [FIELD.0 as f32 * c, FIELD.1 as f32 * c, FIELD.2 as f32 * c];
                let on = cover(d);
                let mut alpha = on;
                if lined {
                    if d > -10.0 * k && d < 1.0 {
                        // the bevel: brightest where it faces the light at the top left
                        let (nx, ny) = (body.dist(radius, x + 0.5, y) - body.dist(radius, x - 0.5, y), body.dist(radius, x, y + 0.5) - body.dist(radius, x, y - 0.5));
                        let light = -(nx * 0.55 + ny * 0.83);
                        let v = (26.0 + 34.0 * light) * (1.0 - (-d / (9.0 * k)).clamp(0.0, 1.0));
                        // and the line at the very edge
                        let line = (0.5 + d + 1.0 * k).clamp(0.0, 1.0);
                        for (o, g) in col.iter_mut().zip([104.0, 108.0, 117.0]) {
                            *o = o.max(v) + (g - o.max(v)) * line;
                        }
                    }
                    alpha = on + shade(|x, y| body.dist(radius, x, y), x, y, k) * (1.0 - on);
                }
                // a faint seam between two, and the lit side of one that's about to join
                if (0..4).any(|n| shape.joins[n] && n < 2 && past[n] > -1.0 * k) {
                    col = col.map(|c| c.max(34.0));
                }
                for n in (0..4).filter(|n| shape.glow[*n]) {
                    let v = (1.0 + past[n] / (9.0 * k)).clamp(0.0, 1.0);
                    let v = if past[n] > -2.5 * k { 1.0 } else { v * v * 0.8 };
                    for (o, g) in col.iter_mut().zip([139.0, 116.0, 255.0]) {
                        *o += (g - *o) * v;
                    }
                }
                if shape.picked {
                    // a line all round its own place, joined or not
                    let d = past.into_iter().fold(d, f32::max);
                    let v = cover((d + 5.0 * k).abs() - 1.25 * k);
                    for (o, g) in col.iter_mut().zip([139.0, 116.0, 255.0]) {
                        *o += (g - *o) * v;
                    }
                }
                let part = |v: f32| (v * on).round() as u32;
                ((alpha * 255.0).round() as u32) << 24 | part(col[0]) << 16 | part(col[1]) << 8 | part(col[2])
            })
            .collect();
        let line = (0..w * h)
            .filter_map(|i| {
                let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
                let past = past(x, y);
                if (0..4).any(|n| shape.joins[n] && past[n] > 0.0) {
                    return None;
                }
                let d = body.dist(radius, x, y);
                // (a little wider than the usual one, so that its colour can be seen)
                let v = (0.5 + d + 2.0 * k).clamp(0.0, 1.0) * cover(d);
                (v > 0.01).then_some((i as u32, (v * 255.0) as u8))
            })
            .collect();
        Skin { w, h, edge, side, margin, body: real, radius, field, stop: false, joined: shape.joins[2], k, base, line, tint: None, out: vec![0; w * h] }
    }

    pub fn hit(&self, x: i32, y: i32) -> Hit {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        if self.stop && self.stop_at().dist(0.0, fx, fy) <= 0.0 {
            return Hit::Stop;
        }
        if self.body.dist(self.radius, fx, fy) > 0.0 {
            return Hit::Out;
        }
        let at = (self.margin + self.edge) as i32;
        let inside = |v: i32| v >= at && v < at + self.side as i32;
        if inside(x) && inside(y) {
            let (a, b) = self.on_screen(x, y);
            return Hit::Screen(a, b);
        }
        if self.field.is_some_and(|f| f.dist(0.0, fx, fy) <= 0.0) {
            return Hit::Field;
        }
        Hit::Border
    }
    /// Where its Stop button goes: over its top right corner, a little way out if there's room.
    fn stop_at(&self) -> R {
        let k = self.k;
        let (w, h) = ((crate::gfx::measure("Stop", true, 13.0 * k) + 24.0 * k).round(), (30.0 * k).round());
        let out = if self.joined || self.margin == 0 { -8.0 * k } else { 10.0 * k };
        R { x: (self.body.x + self.body.w + out - w).round(), y: (self.body.y + 14.0 * k).round(), w, h }
    }
    /// Where the words go in the field: (x, y, width, height), clear of its rounded ends.
    pub fn text_box(&self) -> Option<(i32, i32, i32, i32)> {
        self.field.map(|f| {
            let r = (f.h * 0.3).ceil();
            ((f.x + r) as i32, f.y as i32, (f.w - 2.0 * r) as i32, f.h as i32)
        })
    }
    /// A point of the window as a point on the bot's screen, held to its edges (a drag may leave it).
    pub fn on_screen(&self, x: i32, y: i32) -> (u16, u16) {
        let at = (self.margin + self.edge) as i32;
        let f = |v: i32| (((v - at) as f32 + 0.5) * W as f32 / self.side as f32).clamp(0.0, W as f32 - 1.0) as u16;
        (f(x), f(y))
    }

    /// The whole picture: the bot's screen (drawn `side` pixels wide) in its border, dimmed to
    /// `bright` percent.
    pub fn compose(&mut self, screen: &Pixmap, bright: u8) -> &[u32] {
        self.out.copy_from_slice(&self.base);
        if let Some(c) = self.tint {
            for &(i, v) in &self.line {
                let (o, v) = (&mut self.out[i as usize], v as u32);
                let mix = |sh: u32, c: u8| ((*o >> sh & 255) * (255 - v) + c as u32 * v) / 255 << sh;
                *o = (*o & 0xFF00_0000) | mix(16, c.0) | mix(8, c.1) | mix(0, c.2);
            }
        }
        // (a new size: the screen follows with the next frame)
        if screen.width() as usize == self.side {
            self.put_screen(screen, bright);
        }
        if self.stop {
            self.put_stop();
        }
        &self.out
    }
    /// The same with a picture that goes right across the black part, border and all.
    pub fn compose_whole(&mut self, all: &Pixmap, bright: u8) -> &[u32] {
        self.out.copy_from_slice(&self.base);
        let wide = self.side + 2 * self.edge;
        if all.width() as usize == wide {
            self.put(all, wide, self.margin, bright);
        }
        &self.out
    }
    fn put_stop(&mut self) {
        let (b, k) = (self.stop_at(), self.k);
        let Some(mut pm) = Pixmap::new(b.w as u32 + 2, b.h as u32 + 2) else { return };
        if let Some(p) = crate::gfx::rounded(1.0, 1.0, b.w, b.h, 9.0 * k) {
            let id = tiny_skia::Transform::identity();
            pm.fill_path(&p, &crate::bubble::paint(44, 46, 58, 255), tiny_skia::FillRule::Winding, id, None);
            pm.stroke_path(&p, &crate::bubble::paint(110, 114, 130, 255), &tiny_skia::Stroke { width: k, ..Default::default() }, id, None);
        }
        crate::gfx::words(&mut pm.as_mut(), "Stop", true, 13.0 * k, 1.0 + 12.0 * k, 1.0 + 19.5 * k, &crate::bubble::paint(255, 255, 255, 255));
        for (i, c) in pm.data().chunks_exact(4).enumerate() {
            let (x, y) = (b.x as usize - 1 + i % pm.width() as usize, b.y as usize - 1 + i / pm.width() as usize);
            if c[3] > 0 && x < self.w && y < self.h {
                let o = &mut self.out[y * self.w + x];
                let left = 255 - c[3] as u32;
                let mix = |sh: u32, v: u8| (v as u32 + (*o >> sh & 255) * left / 255).min(255) << sh;
                *o = mix(24, c[3]) | mix(16, c[0]) | mix(8, c[1]) | mix(0, c[2]);
            }
        }
    }
    fn put_screen(&mut self, screen: &Pixmap, bright: u8) {
        self.put(screen, self.side, self.margin + self.edge, bright);
    }
    /// A picture this wide, with its corner there.
    fn put(&mut self, screen: &Pixmap, side: usize, at: usize, bright: u8) {
        // 10% still has to be readable
        let light = 50 + (bright.min(100) as u32) * 206 / 100;
        for (y, row) in screen.data().chunks_exact(side * 4).enumerate() {
            let o = (at + y) * self.w + at;
            for (o, p) in self.out[o..o + side].iter_mut().zip(row.chunks_exact(4)) {
                // the bevel can reach into the screen's own corners, where the screen is black
                let c = |i: usize, sh: u32| (((p[i] as u32 * light) >> 8).max((*o >> sh) & 255)).min(*o >> 24) << sh;
                *o = (*o & 0xFF00_0000) | c(0, 16) | c(1, 8) | c(2, 0);
            }
        }
    }
}
