//! The small one turning into the conversation box and back. Opening, the eyes hop over to the bottom right, push
//! down and leap, and take the lid of the box up with them. Closing, they hop to the middle and drop, and the lid
//! comes down with them. It starts from wherever the real eyes are, and ends with a blink that the real ones open
//! from, so there's no join to see.

use crate::skin::{FIELD, R, SHADOW, cover, shade};

/// Lengths in ordinary (100%) pixels, times in seconds.
pub const OPEN: f32 = 1.90;
pub const SHUT: f32 = 1.42;
/// The small one's typing bar popping out, and being pushed away again.
pub const BAR_UP: f32 = 0.85;
pub const BAR_DOWN: f32 = 1.25;
/// When the box is as good as open, so that typing can start.
pub const READY: f32 = 1.03;
/// The blink at either end: this long to close.
pub const LID: f32 = 0.095;

fn ph(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
fn out(k: f32) -> f32 {
    1.0 - (1.0 - k).powi(2)
}
fn bump(k: f32) -> f32 {
    (std::f32::consts::PI * k).sin()
}
/// Past the end, and back.
fn over(k: f32, c: f32) -> f32 {
    if k <= 0.0 { 0.0 } else if k >= 1.0 { 1.0 } else { 1.0 + (c + 1.0) * (k - 1.0).powi(3) + c * (k - 1.0).powi(2) }
}
fn smooth(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

/// One moment of it. Heights are from the floor, and across is from the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub w: f32,
    pub h: f32,
    pub round: f32,
    /// the middle of the eyes, and how far each is from it
    x: f32,
    y: f32,
    gap: f32,
    ew: f32,
    eh: f32,
    /// the words: how solid, and how far they've dropped
    ink: f32,
    drop: f32,
    /// how solid the typing bar under the small one is
    pub bar: f32,
}

/// An eye: its middle from the right and from the floor, and its size.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Eye {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The two windows it goes between: the small one's side and the box.
#[derive(Clone, Copy, Debug)]
pub struct Sizes {
    pub small: f32,
    pub box_: (f32, f32),
    /// how much taller the small one is with its typing bar showing
    pub bar: f32,
}

impl Sizes {
    /// Where the eyes are in the box's corner.
    fn corner(&self) -> (f32, f32) {
        (94.0, self.box_.1 - 54.0)
    }
    fn face(&self) -> Pose {
        let (s, u) = (self.small, self.small / 304.0);
        Pose { w: s, h: s, round: s * 0.09, x: s / 2.0, y: s * 0.507, gap: 49.0 * u, ew: 58.0 * u, eh: 94.0 * u, ink: 0.0, drop: 0.0, bar: 0.0 }
    }

    /// The typing bar coming out: a squish, then up they bounce as it pops into place.
    pub fn bar_open(&self, t: f32) -> Pose {
        let (f, u) = (self.face(), self.small / 304.0);
        let squish = bump(ph(t, 0.0, 0.22));
        let up = over(ph(t, 0.18, 0.62), 2.6);
        let hop = bump(ph(t, 0.22, 0.62)) * 40.0 * u;
        let thud = bump(ph(t, 0.62, 0.78));
        let mut p = f;
        p.h = self.small + self.bar * up;
        p.bar = up.clamp(0.0, 1.0);
        p.w = self.small * (1.0 + 0.05 * squish);
        p.y = f.y - 30.0 * u * squish + (p.h - self.small) + hop - 12.0 * u * thud;
        p.eh = f.eh * (1.0 - 0.55 * squish - 0.28 * thud) * (1.0 + 0.12 * bump(ph(t, 0.22, 0.45)));
        p.ew = f.ew * (1.0 + 0.3 * squish + 0.18 * thud);
        p
    }

    /// And going away: a tiny hop on the spot, then they push it down.
    pub fn bar_shut(&self, t: f32) -> Pose {
        let (f, u) = (self.face(), self.small / 304.0);
        let crouch = bump(ph(t, 0.0, 0.3));
        let hop = bump(ph(t, 0.25, 0.62)) * 24.0 * u;
        let push = smooth(ph(t, 0.62, 0.92));
        let press = bump(ph(t, 0.6, 1.0));
        let settle = bump(ph(t, 0.92, 1.22));
        let mut p = f;
        p.h = self.small + self.bar * (1.0 - push);
        p.bar = 1.0 - push;
        p.y = f.y + (p.h - self.small) + hop - (13.0 * crouch + 19.0 * press - 5.0 * settle) * u;
        p.eh = f.eh * (1.0 - 0.22 * crouch - 0.34 * press);
        p.ew = f.ew * (1.0 + 0.12 * crouch + 0.2 * press);
        p
    }

    pub fn open(&self, t: f32) -> Pose {
        let t = (t - LID * 0.8).max(0.0);
        let (f, u, s, (bw, bh)) = (self.face(), self.small / 304.0, self.small, self.box_);
        let (cx, cy) = self.corner();
        let low = s * 0.8;
        let mut p = f;
        if t < 0.12 {
            // a dip
            let a = smooth(ph(t, 0.0, 0.12));
            (p.y, p.ew, p.eh) = (mix(f.y, f.y - 18.0 * u, a), mix(f.ew, 68.0 * u, a), mix(f.eh, 68.0 * u, a));
        } else if t < 0.44 {
            // one arc over to the bottom right
            let q = ph(t, 0.12, 0.44);
            let (y0, up) = (f.y - 18.0 * u, 260.0 * u);
            (p.x, p.gap) = (mix(f.x, cx, q), mix(f.gap, 31.5, q));
            p.ew = mix(mix(68.0 * u, 46.0 * u, (q * 4.0).min(1.0)), 42.0, q);
            p.eh = mix(mix(68.0 * u, 96.0 * u, (q * 4.0).min(1.0)), 64.0, q);
            p.y = (y0 + up * q - (y0 + up - 22.0) * q * q).max(p.eh / 2.0 + 7.0);
        } else if t < 0.62 {
            // land, and push
            let a = out(ph(t, 0.44, 0.60));
            (p.x, p.gap, p.ew, p.eh) = (cx, 31.5, mix(44.0, 58.0, a), mix(62.0, 19.0, a));
            p.y = p.eh / 2.0 + 7.0;
            (p.w, p.h, p.round) = (mix(s, s * 1.06, a), mix(s, low, a), f.round * mix(1.0, 1.1, a));
        } else if t < 0.92 {
            // straight up, taking the lid along
            let (a, k) = (out(ph(t, 0.62, 0.92)), ph(t, 0.62, 0.68));
            (p.x, p.gap) = (cx, 31.5);
            p.y = mix(17.0, cy + 36.0, a);
            (p.ew, p.eh) = (mix(mix(58.0, 31.0, k), 35.0, a), mix(mix(19.0, 124.0, k), 60.0, a));
            p.w = mix(s * 1.06, bw, out(ph(t, 0.62, 0.86)));
            p.h = low.max(p.y + p.eh / 2.0 + 22.0);
            p.round = mix(f.round * 1.1, 20.0, a);
        } else {
            let q = t - 0.92;
            let land = (-((q - 0.12) / 0.04).powi(2)).exp();
            let ring = |fast: f32, dies: f32| (-dies * q).exp() * (std::f32::consts::TAU * fast * q).cos();
            // it settles on the last stretch, to the pixel
            let rest = 1.0 - smooth(ph(t, 1.2, 1.45));
            (p.w, p.h, p.round) = (bw, bh + 34.0 * ring(3.0, 9.0) * rest, 20.0);
            // then a look down at the words, and back
            let look = smooth(ph(t, 1.22, 1.36)) - smooth(ph(t, 1.56, 1.70));
            (p.x, p.y, p.gap) = (cx + 9.0 * look, cy + 36.0 * ring(2.6, 11.0) * rest - 8.0 * look, 31.5);
            (p.ew, p.eh) = (37.0 + 12.0 * land, 58.0 - 26.0 * land - 7.0 * look);
        }
        p.ink = ph(t, 0.86, 1.06);
        p.drop = 20.0 * (1.0 - out(p.ink));
        p
    }

    pub fn shut(&self, t: f32) -> Pose {
        let t = (t - LID * 0.8).max(0.0);
        let (f, u, s, (bw, bh)) = (self.face(), self.small / 304.0, self.small, self.box_);
        let (cx, cy) = self.corner();
        let mut p = Pose { w: bw, h: bh, round: 20.0, x: cx, y: cy, gap: 31.5, ew: 37.0, eh: 58.0, ink: 1.0, drop: 0.0, bar: 0.0 };
        const HOP: f32 = 0.09;
        const TOP: f32 = 0.27;
        const LAND: f32 = 0.70;
        // across to the middle on the way up, and part of the way down
        let over = smooth(ph(t, HOP, 0.42));
        (p.x, p.gap) = (mix(cx, bw / 2.0, over), mix(31.5, f.gap, over));
        let peak = cy + 15.0;
        let floor = 14.0 * u + 7.0;
        if t < HOP {
            // a crouch in the corner
            let a = smooth(ph(t, 0.0, HOP));
            (p.y, p.ew, p.eh) = (cy - 13.0 * a, mix(37.0, 47.0, a), mix(58.0, 32.0, a));
        } else if t < TOP {
            let q = ph(t, HOP, TOP);
            p.y = mix(cy - 13.0, peak, out(q));
            (p.ew, p.eh) = (mix(47.0, 40.0, (q * 2.0).min(1.0)), mix(32.0, 62.0, (q * 2.0).min(1.0)));
        } else if t < LAND {
            // and down, longer as they go
            let q = ph(t, TOP, LAND);
            (p.ew, p.eh) = (mix(40.0, 50.0 * u, q), mix(62.0, 108.0 * u, smooth(q)));
            p.y = mix(peak, floor + 38.0 * u, q.powf(1.9));
        } else {
            // the ground: they squash, and come up again softly
            let q = t - LAND;
            let (b, up) = (out(ph(q, 0.0, 0.06)), smooth(ph(q, 0.07, 0.36)));
            (p.ew, p.eh) = (mix(mix(50.0, 78.0, b) * u, f.ew, up), mix(mix(108.0, 28.0, b) * u, f.eh, up));
            p.y = mix(mix(floor + 38.0 * u, floor, b), f.y, up);
        }
        // the lid stays just over the eyes all the way, and slows to a stop on its own size
        let a = ph(t, TOP + 0.02, LAND + 0.13);
        let down = smooth(a.powf(1.25));
        (p.w, p.h, p.round) = (mix(bw, s, smooth(ph(t, TOP + 0.08, LAND + 0.13))), mix(bh, s, down), mix(20.0, f.round, down));
        p.h = p.h.max(p.y + p.eh / 2.0 + 8.0);
        p.x -= (bw - p.w) / 2.0 * over; // in the middle of what's left
        // the words go down with it like a blind, and fade
        (p.ink, p.drop) = (1.0 - smooth(ph(t, TOP, 0.50)), bh - p.h);
        p
    }
}

/// A pose with where the two eyes really are: at first where the face had them (`from`), at the end where it will
/// have them (`to`), with a blink at either end.
pub fn eyes(p: &Pose, t: f32, whole: f32, from: Option<[Eye; 2]>, to: Option<[Eye; 2]>) -> [Eye; 2] {
    let mut e = [Eye { x: p.x + p.gap, y: p.y, w: p.ew, h: p.eh }, Eye { x: p.x - p.gap, y: p.y, w: p.ew, h: p.eh }];
    let near = |e: &mut [Eye; 2], o: Option<[Eye; 2]>, k: f32| {
        if let Some(o) = o {
            for (e, o) in e.iter_mut().zip(o) {
                *e = Eye { x: mix(e.x, o.x, k), y: mix(e.y, o.y, k), w: mix(e.w, o.w, k), h: mix(e.h, o.h, k) };
            }
        }
    };
    near(&mut e, from, 1.0 - smooth(ph(t, LID * 0.8, LID * 0.8 + 0.13)));
    near(&mut e, to, smooth(ph(t, whole - LID - 0.30, whole - LID)));
    // closed when this takes over from the face, and when the face takes over from this
    let lid = ph(t, LID * 0.8, LID * 1.6).min(1.0 - ph(t, whole - LID, whole)).max(0.06);
    for e in &mut e {
        e.h *= lid;
    }
    e
}

/// Where the eyes are in a picture of the bot's screen (its first solid rows): their middles and sizes in its own
/// pixels, from the left and the top.
pub fn find(pm: &tiny_skia::Pixmap) -> Option<[Eye; 2]> {
    let (w, h) = (pm.width() as usize, pm.height() as usize);
    let lit = |x: usize, y: usize| {
        let c = &pm.data()[(y * w + x) * 4..];
        c[0].max(c[1]).max(c[2]) > 90
    };
    // the row with the most in it, away from the status bar, is through the eyes
    let mid = (h / 6..h * 3 / 4).max_by_key(|y| (0..w).filter(|x| lit(*x, *y)).count())?;
    let eye = |a: usize, b: usize| {
        let any = |y: usize| (a..b).any(|x| lit(x, y));
        if !any(mid) {
            return None;
        }
        let top = (0..=mid).rev().take_while(|y| any(*y)).last()?;
        let end = (mid..h).take_while(|y| any(*y)).last()? + 1;
        let on = |x: &usize| (top..end).any(|y| lit(*x, y));
        let (l, r) = ((a..b).find(on)?, (a..b).rev().find(on)? + 1);
        Some(Eye { x: (l + r) as f32 / 2.0, y: (top + end) as f32 / 2.0, w: (r - l) as f32, h: (end - top) as f32 })
    };
    // the gap between them: the widest dark stretch in that row with something either side
    let row: Vec<usize> = (0..w).filter(|x| lit(*x, mid)).collect();
    let gap = row.windows(2).max_by_key(|p| p[1] - p[0]).filter(|p| p[1] - p[0] > 1)?;
    let cut = (gap[0] + gap[1]) / 2;
    Some([eye(0, cut)?, eye(cut, w)?])
}

/// Eyes found in a picture whose top left corner is at `at` in a window `size` big (real pixels), as they're placed here.
pub fn place(e: [Eye; 2], at: (f32, f32), size: (f32, f32), k: f32) -> [Eye; 2] {
    e.map(|e| Eye { x: (size.0 - at.0 - e.x) / k, y: (size.1 - at.1 - e.y) / k, w: e.w / k, h: e.h / k })
}

/// The real face at the start: its picture, where its bottom right corner is from the box's (left and up), and where
/// its eyes are in it.
pub struct First {
    pub pm: tiny_skia::Pixmap,
    pub at: (f32, f32),
    pub mid: f32,
}

/// How the eyes are drawn: the face style (0 classic, 1 mecha, 2 flow) and their colour.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Eyes {
    pub theme: u8,
    pub col: (u8, u8, u8),
    /// they don't lean when they rest
    pub upright: bool,
}

/// The box with its eyes and words as premultiplied BGRA, `w` x `h` real pixels. Its bottom right corner is at `at`.
/// `words` is the conversation box's own picture without the eyes (`ww` wide, shadow and all), `k` the screen's scale.
/// `field` is the typing bar under the small one: from the box's top left, in real pixels.
#[allow(clippy::too_many_arguments)]
pub fn draw(p: &Pose, look: Eyes, eyes: [Eye; 2], first: Option<(&First, f32)>, field: Option<R>, words: &[u32], ww: usize, k: f32, (w, h): (usize, usize), at: (f32, f32), out: &mut Vec<u32>) {
    out.clear();
    out.resize(w * h, 0);
    let b = R { x: at.0 - p.w * k, y: at.1 - p.h * k, w: p.w * k, h: p.h * k };
    let r = p.round * k;
    let m = SHADOW * k + 5.0 * k;
    let (x0, x1) = (((b.x - m).max(0.0)) as usize, ((b.x + b.w + m).ceil().max(0.0) as usize).min(w));
    let wh = words.len() / ww.max(1);
    // the words' picture, with its own corner on the box's
    let edge = (SHADOW * k).round();
    let (left, top) = (at.0 + edge - ww as f32, at.1 + edge - wh as f32 + p.drop * k);
    let ink = (p.ink * 256.0) as u32;
    let clear = 2.0 * k; // the picture's own edge line stays out of it
    for y in ((b.y - m).max(0.0)) as usize..((b.y + b.h + m).ceil().max(0.0) as usize).min(h) {
        let row = &mut out[y * w..(y + 1) * w];
        let fy = y as f32 + 0.5;
        let sy = fy - top;
        let line = (ink > 0 && sy >= edge + clear && sy < wh as f32 - edge - clear).then(|| &words[sy as usize * ww..(sy as usize + 1) * ww]);
        for (x, o) in row.iter_mut().enumerate().take(x1).skip(x0) {
            let fx = x as f32 + 0.5;
            // deep inside there's nothing to work out
            let inside = fx > b.x + r && fx < b.x + b.w - r && fy > b.y + 2.0 * k && fy < b.y + b.h - 2.0 * k || fy > b.y + r && fy < b.y + b.h - r && fx > b.x + 2.0 * k && fx < b.x + b.w - 2.0 * k;
            let mut c = 0xFF00_0000u32;
            if inside {
                if let Some(l) = line {
                    let sx = fx - left;
                    if sx >= edge + clear && sx < ww as f32 - edge - clear {
                        let s = l[sx as usize];
                        c |= ((s & 0x00FF_00FF) * ink >> 8) & 0x00FF_00FF | ((s & 0x0000_FF00) * ink >> 8) & 0x0000_FF00;
                    }
                }
            } else {
                let d = b.dist(r, fx, fy);
                let on = cover(d);
                let rim = if d > -3.0 * k { (0.5 + d + k).clamp(0.0, 1.0) * on } else { 0.0 };
                let a = if d > 0.0 { on + shade(|x, y| b.dist(r, x, y), fx, fy, k) * (1.0 - on) } else { on };
                c = ((a * 255.0).round() as u32) << 24 | ((104.0 * rim) as u32) << 16 | ((108.0 * rim) as u32) << 8 | (117.0 * rim) as u32;
            }
            *o = c;
        }
    }
    if let Some(f) = field.filter(|_| p.bar > 0.0) {
        let f = R { x: b.x + f.x, y: b.y + f.y, ..f };
        for y in f.y.max(0.0) as usize..((f.y + f.h).ceil().max(0.0) as usize).min(h).min((b.y + b.h) as usize) {
            for x in f.x.max(0.0) as usize..((f.x + f.w).ceil().max(0.0) as usize).min(w) {
                let n = cover(f.dist(f.h * 0.3, x as f32 + 0.5, y as f32 + 0.5)) * p.bar;
                if n > 0.0 {
                    let o = &mut out[y * w + x];
                    let c = |sh: u32, v: u8| (mix((*o >> sh & 255) as f32, v as f32, n) as u32) << sh;
                    *o = (*o & 0xFF00_0000) | c(16, FIELD.0) | c(8, FIELD.1) | c(0, FIELD.2);
                }
            }
        }
    }
    // ---- the real face, its lids coming down
    if let Some((f, open)) = first {
        let (fw, fh) = (f.pm.width() as usize, f.pm.height() as usize);
        let (left, top) = ((at.0 - f.at.0 - fw as f32).round() as i32, at.1 - f.at.1 - fh as f32);
        for y in 0..fh {
            // the row it shows is further from the eyes' middle the more they're closed
            let from = f.mid + (y as f32 + 0.5 - f.mid) / open;
            let oy = top as i32 + y as i32;
            if from < 0.0 || from >= fh as f32 || oy < 0 || oy as usize >= h {
                continue;
            }
            for (x, c) in f.pm.data()[from as usize * fw * 4..][..fw * 4].chunks_exact(4).enumerate() {
                let ox = left + x as i32;
                if ox >= 0 && (ox as usize) < w && c[0] | c[1] | c[2] != 0 {
                    let o = &mut out[oy as usize * w + ox as usize];
                    let top = |sh: u32, c: u8| (*o >> sh & 255).max(c as u32) << sh;
                    *o = (*o & 0xFF00_0000) | top(16, c[0]) | top(8, c[1]) | top(0, c[2]);
                }
            }
        }
        return;
    }
    // ---- the eyes
    for i in eyes {
        let e = R { x: at.0 - (i.x + i.w / 2.0) * k, y: at.1 - (i.y + i.h / 2.0) * k, w: i.w * k, h: i.h * k };
        let er = e.w.min(e.h) / 2.0 * if look.theme == 1 { 0.45 } else { 1.0 };
        // a pupil, or a slit
        let hole = match look.theme {
            0 => Some(R { x: e.x + e.w * 0.28, y: e.y + e.h * 0.3, w: e.w * 0.44, h: e.h * 0.4 }),
            1 => Some(R { x: e.x + e.w * 0.41, y: e.y + e.h * 0.16, w: e.w * 0.18, h: e.h * 0.68 }),
            _ => None,
        };
        for y in e.y.max(0.0) as usize..((e.y + e.h).ceil().max(0.0) as usize).min(h) {
            for x in e.x.max(0.0) as usize..((e.x + e.w).ceil().max(0.0) as usize).min(w) {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut n = cover(e.dist(er, fx, fy));
                if let Some(q) = hole {
                    n *= 1.0 - cover(q.dist(q.w.min(q.h) / 2.0, fx, fy));
                }
                if n > 0.0 {
                    let o = &mut out[y * w + x];
                    let c = |sh: u32, v: u8| (mix((*o >> sh & 255) as f32, v as f32, n) as u32) << sh;
                    *o = 0xFF00_0000 | c(16, look.col.0) | c(8, look.col.1) | c(0, look.col.2);
                }
            }
        }
    }
}

/// `b` over `a`, `n` 256ths of it: to go from the last drawn picture to the real one without a jump.
pub fn blend(a: &mut [u32], b: &[u32], n: u32) {
    for (a, b) in a.iter_mut().zip(b) {
        let two = |sh: u32| ((((*a >> sh) & 0x00FF_00FF) * (256 - n) + ((*b >> sh) & 0x00FF_00FF) * n) >> 8) & 0x00FF_00FF;
        *a = two(0) | two(8) << 8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_never_jumps() {
        for s in [160.0, 304.0, 520.0] {
            let z = Sizes { small: s, box_: (400.0, 580.0), bar: 34.0 };
            for (f, end) in [(Sizes::bar_open as fn(&Sizes, f32) -> Pose, BAR_UP), (Sizes::bar_shut, BAR_DOWN)] {
                let mut was = f(&z, 0.0);
                for i in 1..=(end * 1000.0) as i32 {
                    let p = f(&z, i as f32 / 1000.0);
                    assert!((p.h - was.h).abs() < 4.0 && (p.y - was.y).abs() < 4.0, "{s} at {i} ms: {was:?} {p:?}");
                    assert!(p.y - p.eh / 2.0 > 0.0 && p.y + p.eh / 2.0 < p.h, "{s} at {i} ms: the eyes are out of the box: {p:?}");
                    was = p;
                }
            }
            for (f, end, first, last) in [(Sizes::open as fn(&Sizes, f32) -> Pose, OPEN, (s, s), (400.0, 580.0)), (Sizes::shut, SHUT, (400.0, 580.0), (s, s))] {
                let (a, b) = (f(&z, 0.0), f(&z, end));
                assert!((a.w - first.0).abs() + (a.h - first.1).abs() < 1.0 && (b.w - last.0).abs() + (b.h - last.1).abs() < 1.0, "{a:?} {b:?}");
                let mut was = a;
                for i in 1..=(end * 1000.0) as i32 {
                    let p = f(&z, i as f32 / 1000.0);
                    let step = [p.w - was.w, p.h - was.h, p.x - was.x, p.y - was.y, p.ew - was.ew, p.eh - was.eh].iter().fold(0.0f32, |a, d| a.max(d.abs()));
                    assert!(step < 16.0, "{s} at {i} ms: {step} {was:?} {p:?}");
                    assert!(p.y - p.eh / 2.0 > 0.0 && p.y + p.eh / 2.0 < p.h, "{s} at {i} ms: the eyes are out of the box: {p:?}");
                    was = p;
                }
            }
            // closing, the lid only ever comes down, and never bounces
            let mut h = 1000.0;
            for i in 0..=1420 {
                let p = z.shut(i as f32 / 1000.0);
                assert!(p.h <= h + 0.01 && p.h >= s.min(580.0) - 0.01, "{s} at {i} ms: {h} {p:?}");
                h = p.h;
            }
        }
    }
}
