//! The window pouring into the tray by the clock when it's put away, and flowing back out when it's called.

use crate::face::shows::Window;

/// A picture, and the same at half size, a quarter and so on: small copies to squeeze from without sparkling.
struct Copies(Vec<(Vec<u32>, usize, usize)>);

impl Copies {
    fn new(px: &[u32], w: usize, h: usize) -> Copies {
        let mut all = vec![(px.to_vec(), w, h)];
        while let Some((p, w, h)) = all.last().filter(|l| l.1 > 8 && l.2 > 8 && all.len() < 6) {
            let (nw, nh) = (w / 2, h / 2);
            let half = (0..nw * nh)
                .map(|i| {
                    let (x, y) = (i % nw * 2, i / nw * 2);
                    let four = [p[y * w + x], p[y * w + x + 1], p[(y + 1) * w + x], p[(y + 1) * w + x + 1]];
                    [0, 8, 16, 24].iter().fold(0, |o, sh| o | (four.iter().map(|c| c >> sh & 255).sum::<u32>() + 2) / 4 << sh)
                })
                .collect();
            all.push((half, nw, nh));
        }
        Copies(all)
    }
}

/// `n` 256ths of the way from one colour to another.
#[inline(always)]
fn mix(a: u32, b: u32, n: u32) -> u32 {
    let two = |sh: u32| ((((a >> sh) & 0x00FF_00FF) * (256 - n) + ((b >> sh) & 0x00FF_00FF) * n) >> 8) & 0x00FF_00FF;
    two(0) | two(8) << 8
}

/// Everything in pixels of the desktop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Path {
    /// where the window is: left, top, width, height
    pub home: (f32, f32, f32, f32),
    /// the middle of where it goes, and how wide it is there
    pub to: (f32, f32),
    pub mouth: f32,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

impl Path {
    /// The tray must be clear of the window, above or below it.
    pub fn new(home: (f32, f32, f32, f32), to: (f32, f32), k: f32) -> Path {
        let (top, bottom) = (home.1, home.1 + home.3);
        let y = if to.1 < top + home.3 / 2.0 { to.1.min(top - 8.0) } else { to.1.max(bottom + 8.0) };
        Path { home, to: (to.0, y), mouth: 18.0 * k }
    }
    /// The part of the desktop it passes over: left, top, width, height.
    pub fn area(&self) -> (i32, i32, usize, usize) {
        let (x, y, w, h) = self.home;
        let m = self.mouth;
        // (and room to wobble when it lands)
        let (dx, dy) = (w * 0.05, h * 0.1);
        let (x0, y0) = ((x - dx).min(self.to.0 - m).floor(), (y - dy).min(self.to.1).floor());
        let (x1, y1) = ((x + w + dx).max(self.to.0 + m).ceil(), (y + h).max(self.to.1).ceil());
        (x0 as i32, y0 as i32, (x1 - x0) as usize, (y1 - y0) as usize)
    }
    /// Draw the picture of the window `p` of the way there (0 at home, 1 gone), on a clear canvas the size of `area`.
    pub fn draw(&self, px: &[u32], w: usize, h: usize, p: f32, out: &mut Vec<u32>) {
        let (hh, whole) = (self.home.3, self.whole());
        // first its near edge is drawn down into the tray, and the rest pours after it, in one flow
        let from = smooth((p - 0.12) / 0.88).powf(1.15) * whole;
        let till = hh + (whole - hh) * smooth(p / 0.55);
        self.funnel(px, w, h, (from, till), smooth(p / 0.72), (1.0 - p) / 0.1, out);
    }
    /// What `w` says it's doing, in a show (see shows.rs). True once it has gone.
    pub fn show(&self, px: &[u32], w: usize, h: usize, does: Window, out: &mut Vec<u32>) -> bool {
        match does {
            Window::Home(sx, sy) => {
                self.stand(px, w, h, (sx, sy), out);
                false
            }
            Window::Pour(p) => {
                self.draw(px, w, h, p, out);
                p >= 1.0
            }
            // knocked down: its far edge goes at the speed it was hit, its near one a little faster
            Window::Fall(d) => {
                let (hh, whole) = (self.home.3, self.whole());
                let from = d * hh;
                self.funnel(px, w, h, (from, whole.min(hh + from * 1.3)), smooth(from / (whole * 0.55)), (whole - from) / (whole * 0.12), out);
                from >= whole
            }
        }
    }
    /// From the far edge of the window to the tray.
    fn whole(&self) -> f32 {
        if self.to.1 < self.home.1 { self.home.1 + self.home.3 - self.to.1 } else { self.to.1 - self.home.1 }
    }
    /// In its place, stretched by this much about the middle of its foot.
    fn stand(&self, px: &[u32], w: usize, h: usize, (sx, sy): (f32, f32), out: &mut Vec<u32>) {
        let (ax, ay, aw, ah) = self.area();
        out.clear();
        out.resize(aw * ah, 0);
        let (hx, hy, _, _) = self.home;
        let (cx, foot) = (hx - ax as f32 + w as f32 / 2.0, hy - ay as f32 + h as f32);
        let dot = |x: i32, y: i32| if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h { px[y as usize * w + x as usize] } else { 0 };
        for (y, row) in out.chunks_exact_mut(aw).enumerate() {
            let v = h as f32 + (y as f32 + 0.5 - foot) / sy - 0.5;
            if v <= -1.0 || v >= h as f32 {
                continue;
            }
            let (y0, fy) = (v.floor() as i32, ((v - v.floor()) * 256.0) as u32);
            for (x, o) in row.iter_mut().enumerate() {
                let u = w as f32 / 2.0 + (x as f32 + 0.5 - cx) / sx - 0.5;
                if u <= -1.0 || u >= w as f32 {
                    continue;
                }
                let (x0, fx) = (u.floor() as i32, ((u - u.floor()) * 256.0) as u32);
                *o = mix(mix(dot(x0, y0), dot(x0 + 1, y0), fx), mix(dot(x0, y0 + 1), dot(x0 + 1, y0 + 1), fx), fy);
            }
        }
    }
    /// The window drawn out into a funnel, from `from` to `till` of the way between its far edge and the tray.
    fn funnel(&self, px: &[u32], w: usize, h: usize, (from, till): (f32, f32), pinch: f32, fade: f32, out: &mut Vec<u32>) {
        let (ax, ay, aw, ah) = self.area();
        out.clear();
        out.resize(aw * ah, 0);
        let (hx, hy, hw, hh) = self.home;
        // going up is the same upside down
        let up = self.to.1 < hy;
        let whole = self.whole();
        let fade = fade.clamp(0.0, 1.0);
        if till - from < 1.0 || fade <= 0.0 {
            return;
        }
        let copies = Copies::new(px, w, h);
        for d in from.floor() as i32..=(till.ceil() as i32) {
            // how far this line is from the far edge, and which line of the window is there
            let mid = d as f32 + 0.5;
            // (only part of the first line and the last is inside)
            let part = till.min(d as f32 + 1.0) - from.max(d as f32);
            if part <= 0.0 {
                continue;
            }
            let v = ((mid - from) / (till - from)).clamp(0.0, 1.0);
            let line = if up { hy + hh - mid } else { hy + mid };
            let row = line.floor() as i32 - ay;
            if row < 0 || row >= ah as i32 {
                continue;
            }
            // the sides of the funnel here
            let bend = smooth(mid / whole) * pinch;
            let l = hx + (self.to.0 - self.mouth / 2.0 - hx) * bend;
            let r = hx + hw + (self.to.0 + self.mouth / 2.0 - hx - hw) * bend;
            if r - l < 0.5 {
                continue;
            }
            let squeeze = (hw / (r - l)).min(hh / (till - from) * 4.0).max(hh / (till - from)).max(1.0);
            let n = (squeeze.log2().round() as usize).min(copies.0.len() - 1);
            let (src, sw, sh) = &copies.0[n];
            let (sw, sh) = (*sw, *sh);
            let v = if up { 1.0 - v } else { v };
            let sy = (v * sh as f32 - 0.5).clamp(0.0, sh as f32 - 1.0);
            let (y0, fy) = (sy as usize, ((sy.fract()) * 256.0) as u32);
            let y1 = (y0 + 1).min(sh - 1);
            let o = &mut out[row as usize * aw..(row as usize + 1) * aw];
            let (a, b) = (((l - ax as f32).floor().max(0.0)) as usize, ((r - ax as f32).ceil().max(0.0) as usize).min(aw));
            let step = sw as f32 / (r - l);
            for (x, o) in o.iter_mut().enumerate().take(b).skip(a) {
                let gx = x as f32 + ax as f32;
                // how much of this pixel is inside
                let on = ((r.min(gx + 1.0) - l.max(gx)).clamp(0.0, 1.0) * part.min(1.0) * fade * 256.0) as u32;
                if on == 0 {
                    continue;
                }
                let sx = ((gx + 0.5 - l) * step - 0.5).clamp(0.0, sw as f32 - 1.0);
                let (x0, fx) = (sx as usize, (sx.fract() * 256.0) as u32);
                let x1 = (x0 + 1).min(sw - 1);
                let c = mix(mix(src[y0 * sw + x0], src[y0 * sw + x1], fx), mix(src[y1 * sw + x0], src[y1 * sw + x1], fx), fy);
                *o = if on >= 256 { c } else { mix(0, c, on) };
            }
        }
    }
}
