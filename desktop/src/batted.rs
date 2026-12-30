//! Chat Box Post, the Message Animation for when the chat box is open: the eyes in its corner bat what's sent out of the
//! box, and bat the next one in, where it opens into Intercom's card. In a box that several share it goes along all of them.

use crate::face::post::{self, Film};
use crate::face::postpen::Pen;
use crate::face::{Mood, Nudge, Row};
use crate::acts::bump;
use crate::grp::{Pose, STILL, Shelf, cl, keys, mix, ph};
use tiny_skia::Pixmap;

/// The film is as if the box was this wide, with the eyes here in it.
const WIDE: f32 = 448.0;
const EYES: (f32, f32) = (362.0, 62.0);
/// Squares of the letter: half of the film's, so that the stamp sits right.
const LETTER: (u32, u32) = (40, 44);
/// How many pixels its picture has for each of them, and how big they're shown (of the film's units).
const FINER: u32 = 3;
const SQUARE: f32 = 1.3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Batted {
    /// out, not in
    pub sent: bool,
    /// and then one comes in, to try it
    pub again: bool,
    pub skip: bool,
    speed: u8,
    since: u64,
    /// seconds in, as filmed
    pub t: f32,
    /// how many share the box: it goes to each of them once
    many: u8,
}
/// From one to the next in a shared box, in seconds; and all of them together take no longer than this.
const HOP: f32 = 0.34;
const HOPS: f32 = 1.7;
/// The ones along the first row, and back along the second.
fn along(s: &Shelf, i: usize) -> usize {
    let (row, n) = (s.row.max(1), s.rest.len());
    let r = i / row;
    if r % 2 == 1 { r * row + ((r + 1) * row).min(n) - 1 - i } else { i }
}
impl Batted {
    /// None: the film isn't for the chat box.
    pub fn new(f: &Film, sent: bool, now: u64) -> Option<Batted> {
        f.boxed.then_some(Batted { sent, again: sent && f.side == 2, skip: f.skip, speed: f.speed, since: now, t: 0.0, many: 1 })
    }
    /// So many Companions share the box.
    pub fn among(self, many: usize) -> Batted {
        Batted { many: many.clamp(1, 64) as u8, ..self }
    }
    pub fn shared(&self) -> bool {
        self.many > 1
    }
    fn hop(&self) -> f32 {
        HOP.min(HOPS / (self.many.max(2) - 1) as f32)
    }
    /// How much longer it takes than with one.
    fn extra(&self) -> f32 {
        self.hop() * (self.many - 1) as f32
    }
    pub fn tick(&mut self, now: u64) {
        self.t = now.saturating_sub(self.since) as f32 / 1000.0 * self.speed as f32 / 100.0;
    }
    pub fn done(&self) -> bool {
        self.t >= self.extra() + if self.sent { 3.0 } else { 2.4 }
    }
    /// Its sound (`fanfare::post`), and how fast.
    pub fn sound(&self) -> (u8, u8) {
        (if self.sent { crate::face::fanfare::POST_OUT } else { crate::face::fanfare::POST_IN }, self.speed)
    }
    /// Where the letter is as filmed, how far round, and how big.
    fn letter(&self) -> Option<((f32, f32), f32, f32)> {
        let t = self.t;
        if self.sent {
            let (u, v) = (ph(t, 0.45, 1.1), ph(t, 1.1, 1.5));
            let at = if v > 0.0 { (mix(330.0, 520.0, v), mix(118.0, 40.0, v)) } else { (mix(230.0, 330.0, crate::grp::ease(u)), mix(564.0, 118.0, 1.0 - (1.0 - u) * (1.0 - u))) };
            (t > 0.42 && v < 1.0).then(|| (at, 0.5 * (u * 3.0).sin() * (1.0 - v) + 0.6 * v, keys(t, &[(0.42, 0.3), (0.62, 1.0)])))
        } else {
            let (u, v) = (ph(t, 0.0, 0.47), ph(t, 0.47, 0.83));
            let at = if v > 0.0 { (mix(352.0, 224.0, crate::grp::ease(v)), mix(112.0, 190.0, v)) } else { (mix(470.0, 352.0, u), mix(-20.0, 112.0, u * u)) };
            (self.open() < 0.35).then_some((at, -0.5 * (1.0 - v) * u, 1.0))
        }
    }
    /// How far the card has opened out of the letter.
    pub fn open(&self) -> f32 {
        if self.sent { 1.0 } else { keys(self.t - self.extra(), &[(0.71, 0.0), (1.15, 1.0)]) }
    }
    /// What the eyes do about it.
    pub fn nudge(&self) -> (Nudge, Option<Mood>) {
        let t = self.t;
        let (look, hit, roll, glad): (f32, f32, f32, bool) = if self.sent {
            (keys(t, &[(0.4, 0.0), (0.65, 1.0), (1.3, 1.0), (1.7, 0.0)]), keys(t, &[(0.86, 0.0), (1.0, -14.0), (1.1, 34.0), (1.4, 0.0)]), 7.0 * bump(ph(t, 1.0, 1.45)), t > 1.6 && t < 2.8)
        } else {
            (keys(t, &[(0.0, 0.6), (0.1, 1.0), (0.75, 1.0), (1.15, 0.0)]), keys(t, &[(0.21, 0.0), (0.35, -14.0), (0.47, 30.0), (0.8, 0.0)]), -7.0 * bump(ph(t, 0.35, 0.8)), t > 1.2 && t < 2.2)
        };
        let to = self.letter().map_or((0.0, 0.0), |l| (((l.0.0 - EYES.0) / 60.0).tanh(), ((l.0.1 - EYES.1) / 90.0).tanh()));
        let px = |v: f32| (v * crate::face::postpen::U).round() as i32;
        let (x, y) = (px(22.0 * to.0 * look), px(20.0 * to.1 * look + hit));
        (Nudge { x: [x; 2], y: [y; 2], size: [(100, 100); 2], tilt: [roll.round() as i32; 2], turn: 0 }, glad.then_some(Mood::Happy))
    }
    /// The letter in a shared box: its middle, how far round, and how big its squares are.
    pub fn at_shelf(&self, s: &Shelf) -> Option<((f32, f32), f32, f32)> {
        let n = s.rest.len();
        if n < 2 || self.t < 0.0 {
            return None;
        }
        let z = size(s);
        // it's hit from just under the eyes
        let spot = |i: usize| {
            let (i, m) = (along(s, i), s.mid(along(s, i)));
            (m.0, m.1 + s.rest[i][0].h.max(s.rest[i][1].h) / 2.0 + 6.0 * z)
        };
        let (hop, extra) = (self.hop(), self.hop() * (n - 1) as f32);
        // (the way out, past the side that the last one is nearer to)
        let last = spot(n - 1);
        let side = if last.0 * 2.0 >= s.size.0 { s.size.0 + 40.0 } else { -40.0 };
        let hops = |t: f32| {
            let i = ((t / hop) as usize).min(n - 2);
            let u = cl(t / hop - i as f32);
            (i, u, 20.0 * z * (1.0 - (2.0 * u - 1.0).powi(2)))
        };
        let fly = |a: (f32, f32), b: (f32, f32), u: f32, up: f32| (mix(a.0, b.0, u), mix(a.1, b.1, u) - up);
        let k = SQUARE * z;
        if self.sent {
            let t = self.t - HIT;
            let u = ph(self.t, 0.45, HIT);
            if t < 0.0 {
                let from = (s.size.0 * 0.5, s.size.1 - 36.0);
                return (self.t > 0.42).then(|| ((mix(from.0, spot(0).0, crate::grp::ease(u)), mix(from.1, spot(0).1, 1.0 - (1.0 - u) * (1.0 - u))), 0.5 * (u * 3.0).sin(), k * keys(self.t, &[(0.42, 0.3), (0.62, 1.0)])));
            }
            if t < extra {
                let (i, u, up) = hops(t);
                return Some((fly(spot(i), spot(i + 1), u, up), 0.35 * (t * 9.0).sin(), k));
            }
            let v = ph(t, extra, extra + 0.4);
            (v < 1.0).then(|| (fly(last, (side, last.1 - 60.0 * z), v, 0.0), 0.6 * v, k))
        } else {
            // in the same way, the other way round; and down into the messages from the first
            let t = self.t - HIT_IN;
            if t < 0.0 {
                let u = ph(self.t, 0.0, HIT_IN);
                return Some((fly((side, last.1 - 60.0 * z), last, u, 0.0), -0.5 * u, k));
            }
            if t < extra {
                let (i, u, up) = hops(t);
                return Some((fly(spot(n - 1 - i), spot(n - 2 - i), u, up), -0.35 * (t * 9.0).sin(), k));
            }
            let v = ph(t, extra, extra + 0.36);
            let to = (s.size.0 / 2.0, s.body.0 + 40.0);
            (self.open() < 0.35).then(|| (fly(spot(0), to, crate::grp::ease(v), 0.0), -0.3 * (1.0 - v), mix(k, SQUARE * s.size.0 / WIDE, v)))
        }
    }
    /// What everyone on the shelf does about it.
    pub fn poses(&self, s: &Shelf) -> Vec<Pose> {
        let (n, z) = (s.rest.len(), size(s));
        let at = self.at_shelf(s).map(|l| l.0);
        let (hit, end) = if self.sent { (HIT, HIT + self.hop() * n as f32 + 0.35) } else { (HIT_IN, HIT_IN + self.hop() * n as f32 + 0.45) };
        let watch = keys(self.t, &[(if self.sent { 0.4 } else { 0.0 }, 0.0), (if self.sent { 0.65 } else { 0.15 }, 1.0), (end - 0.35, 1.0), (end, 0.0)]);
        let mut l = vec![STILL; n];
        for turn in 0..n {
            let i = along(s, if self.sent { turn } else { n - 1 - turn });
            let (m, h) = (s.mid(i), hit + turn as f32 * self.hop());
            let t = self.t;
            let p = &mut l[i];
            if let Some(at) = at {
                p.look = (((at.0 - m.0) / 60.0).tanh() * watch, ((at.1 - m.1) / 90.0).tanh() * watch);
            }
            p.y = keys(t, &[(h - 0.22, 0.0), (h - 0.09, -4.0 * z), (h, 7.0 * z), (h + 0.28, 0.0)]);
            p.tilt = 6.0 * bump(ph(t, h - 0.08, h + 0.3)) * if self.sent { 1.0 } else { -1.0 };
            p.happy = keys(t, &[(end + turn as f32 * 0.03, 0.0), (end + 0.2 + turn as f32 * 0.03, 1.0), (end + 0.9, 1.0), (end + 1.1, 0.0)]);
        }
        l
    }
    /// The letter in a box of this size, with the eyes' middle there: its middle, how far round, and how big its squares are.
    pub fn at(&self, (w, h): (f32, f32), eyes: (f32, f32)) -> Option<((f32, f32), f32, f32)> {
        let ((x, y), turn, size) = self.letter()?;
        let z = w / WIDE;
        // it leaves by the side of the box, wherever in it the eyes are; and starts in the field
        let end = if self.sent { ph(self.t, 1.1, 1.5) * (w + 60.0 * z - eyes.0 - (520.0 - EYES.0) * z).max(0.0) } else { 0.0 };
        let start = if self.sent { 1.0 - ph(self.t, 0.45, 1.1) } else { 0.0 };
        let deep = (h - 36.0 - eyes.1 - (564.0 - EYES.1) * z) * start;
        let x = if self.sent { eyes.0 + (x - EYES.0) * z + end } else { mix(eyes.0 + (x - EYES.0) * z, w / 2.0, ph(self.t, 0.47, 0.83)) };
        Some(((x.max(40.0 * z), eyes.1 + (y - EYES.1) * z + deep), turn, size * SQUARE * z))
    }
}

/// When the first of them hits it in a shared box, on its way out and in.
const HIT: f32 = 1.0;
const HIT_IN: f32 = 0.47;
/// How big it all is beside the film: the shelf's places are smaller the more there are.
fn size(s: &Shelf) -> f32 {
    let gap = (1..s.rest.len()).map(|i| (s.mid(i).0 - s.mid(i - 1).0).abs()).fold(f32::MAX, f32::min);
    (gap / 95.0).clamp(0.55, 1.0)
}

struct Dots<'a>(&'a mut [u8]);
impl Row for Dots<'_> {
    fn span(&mut self, x0: i32, x1: i32, col: u16) {
        let c = crate::gfx::rgb(col);
        for x in x0.max(0)..x1.min(self.0.len() as i32 / 4) {
            self.0[x as usize * 4..x as usize * 4 + 4].copy_from_slice(&[c.0, c.1, c.2, 255]);
        }
    }
}
/// The letter, stamped: its middle is the middle of the picture. It's always the same one.
pub fn letter() -> &'static Pixmap {
    static PIC: std::sync::OnceLock<Pixmap> = std::sync::OnceLock::new();
    PIC.get_or_init(|| {
        let mut pm = Pixmap::new(LETTER.0 * FINER, LETTER.1 * FINER).unwrap();
        let p = 2.0 * FINER as f32 / crate::face::postpen::U;
        let mut pen = Pen::default();
        pen.wipe((0.0, 0.0));
        pen.at(10.0 * p, 15.5 * p, 0.0, 1.0, |pen| post::envelope(pen, p, 0.0, 1.0));
        let w = pm.width() as usize * 4;
        for (y, l) in pm.data_mut().chunks_exact_mut(w).enumerate() {
            pen.row(&mut Dots(l), 1, y as i32, false);
        }
        pm
    })
}

/// Put a picture on the window's: its own middle there, that far round, that much bigger. It stays inside the box, which is solid.
pub fn stamp(out: &mut [u32], w: usize, pm: &Pixmap, mid: (f32, f32), of: (f32, f32), turn: f32, size: (f32, f32), a: f32) {
    let (s, c) = turn.sin_cos();
    let (pw, ph_) = (pm.width() as f32, pm.height() as f32);
    let (dx, dy) = (of.0.max(pw - of.0) * size.0, of.1.max(ph_ - of.1) * size.1);
    let r = (dx * c.abs() + dy * s.abs() + 1.0, dx * s.abs() + dy * c.abs() + 1.0);
    let tall = out.len() / w.max(1);
    let to = |v: f32, most: usize| v.clamp(0.0, most as f32) as usize;
    let texel = |x: i32, y: i32| if x < 0 || y < 0 || x >= pm.width() as i32 || y >= pm.height() as i32 { [0.0; 4] } else {
        let i = (y as usize * pm.width() as usize + x as usize) * 4;
        std::array::from_fn(|n| pm.data()[i + n] as f32)
    };
    for y in to(mid.1 - r.1, tall)..to(mid.1 + r.1 + 1.0, tall) {
        for x in to(mid.0 - r.0, w)..to(mid.0 + r.0 + 1.0, w) {
            let o = &mut out[y * w + x];
            if *o >> 24 != 255 {
                continue;
            }
            let (ex, ey) = (x as f32 + 0.5 - mid.0, y as f32 + 0.5 - mid.1);
            let (u, v) = ((ex * c + ey * s) / size.0 + of.0 - 0.5, (ey * c - ex * s) / size.1 + of.1 - 0.5);
            let (i, j) = (u.floor(), v.floor());
            let (fu, fv) = (u - i, v - j);
            let near = [texel(i as i32, j as i32), texel(i as i32 + 1, j as i32), texel(i as i32, j as i32 + 1), texel(i as i32 + 1, j as i32 + 1)];
            let got: [f32; 4] = std::array::from_fn(|n| mix(mix(near[0][n], near[1][n], fu), mix(near[2][n], near[3][n], fu), fv) * cl(a));
            if got[3] < 0.5 {
                continue;
            }
            let left = 1.0 - got[3] / 255.0;
            let mixed = |sh: u32, n: usize| ((((*o >> sh) & 255) as f32 * left + got[n]).min(255.0) as u32) << sh;
            *o = 0xFF00_0000 | mixed(16, 0) | mixed(8, 1) | mixed(0, 2);
        }
    }
}
