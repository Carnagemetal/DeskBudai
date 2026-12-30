//! Animated desk-bot face, version 2.
//!
//! Every frame the whole 480x480 picture is rendered row by row from simple shapes
//! (rounded eyes, eyelids, smile arcs, hearts, tears ...) and sent to the panel in
//! 16-row strips. One window write per strip means no flicker and no erase/redraw steps.
//! All shape maths is per-row integer maths, so it is fast without a frame buffer.
//!
//! This file has no hardware code: it draws through the `Canvas` trait, so it is
//! tested on a PC by rendering frames to PNG files.
//!
//! Moods: Neutral, Happy, Wow, Angry, Sad, Sleepy, Love, Laugh, Curious, Wink, Yawn, Dizzy.
//! Shake: feed `Face::motion()` the accelerometer's deviation from 1 g; repeated hard
//! shaking makes the face dizzy (spinning pupils, swaying, wobbly mouth, circling stars).
//! Touch: a tap makes it happy; holding makes it look at your finger (Wow), holding
//! longer shows heart eyes. Left alone it blinks, glances around, and now and then
//! laughs, winks, yawns or looks curious. After 25 s untouched it falls asleep.

pub trait Canvas {
    /// Draw `w` x `h` pixels of RGB565 (big-endian bytes) at (x, y). All values are even.
    fn blit(&mut self, x: u16, y: u16, w: u16, h: u16, data: &[u8]);
    /// The same, taken out of the middle of a bigger picture: each row starts `stride` bytes after the last.
    fn blit_part(&mut self, x: u16, y: u16, w: u16, h: u16, data: &[u8], stride: usize) {
        for (r, row) in data.chunks(stride).take(h as usize).enumerate() {
            self.blit(x, y + r as u16, w, 1, &row[..w as usize * 2]);
        }
    }
}

/// One row of the picture being drawn: a run of pixels [x0, x1) in one colour goes over what's there.
/// On the bot that's a row of the strip buffer; the desktop version collects the runs to draw them
/// with smooth edges at its own size.
pub trait Row {
    fn span(&mut self, x0: i32, x1: i32, col: u16);
    /// One pixel that's only partly covered, `a` out of 256.
    fn part(&mut self, x: i32, col: u16, a: i32) {
        if a >= 128 {
            self.span(x, x + 1, col);
        }
    }
    /// A run that can be seen through, `a` out of 256.
    fn veil(&mut self, x0: i32, x1: i32, col: u16, a: i32) {
        for x in x0..x1 {
            self.part(x, col, a);
        }
    }
}

use crate::model::Idle;
use core::sync::atomic::{AtomicI32, AtomicU32, Ordering::Relaxed};

#[path = "motion.rs"]
mod motion;
use motion::{Motion, Shape, Want};
#[path = "knock.rs"]
pub mod knock;
#[path = "fanfare.rs"]
pub mod fanfare;
#[path = "chimes.rs"]
pub mod chimes;
#[path = "upgrade.rs"]
mod upgrade;
#[path = "nonet.rs"]
pub mod nonet;
#[path = "postpen.rs"]
pub mod postpen;
#[path = "post.rs"]
pub mod post;
#[path = "shows.rs"]
pub mod shows;
#[path = "pixface.rs"]
pub mod pixface;

pub const W: i32 = 480;
pub const H: i32 = 480;
pub const STRIP_ROWS: usize = 16;
pub const ROW_BYTES: usize = 480 * 2;
const NSTRIPS: usize = 480 / STRIP_ROWS;

pub const fn rgb565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3)
}

const EYE_COL: u16 = 0xFFFF; // white
const MOUTH_COL: u16 = 0xFFFF;
const PUPIL_COL: u16 = 0x0000;
const BLUSH_COL: u16 = rgb565(185, 75, 90);
const HEART_COL: u16 = rgb565(235, 70, 100);
const TEAR_COL: u16 = rgb565(110, 170, 255);
const ZZZ_COL: u16 = rgb565(140, 160, 215);
const SHOW_COL: u16 = rgb565(224, 224, 224); // Zs and sheep as it starts up or shuts down
const TONGUE_COL: u16 = rgb565(200, 70, 90);
const STAR_COL: u16 = rgb565(255, 214, 80);
const RIM_COL: u16 = rgb565(150, 156, 176); // shaded edge of the eyeballs

/// Colour themes. Triple-tap the screen to cycle through them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Classic, // white on black, rounded friendly eyes
    Mecha,   // original robot look: amber glowing visor eyes with slit pupils, cyan mouth, sharper shapes
    Flow,    // eyes only: soft glowing eyes with no mouth or brows, fluid squash-and-stretch motion
}

struct Palette {
    eye: u16,
    rim: u16,
    pupil: u16,
    brow: u16,
    mouth: u16,
    blush: u16,
    heart: u16,
    tear: u16,
    zzz: u16,
    tongue: u16,
    star: u16,
    slit: i32, // pupil width as a percent of its normal width
    flow: bool, // eyes-only look: no brows or mouth, glow, fluid motion
}

impl Palette {
    /// Every colour as `f` makes it.
    fn under(&self, f: impl Fn(u16) -> u16) -> Palette {
        Palette {
            eye: f(self.eye),
            rim: f(self.rim),
            pupil: f(self.pupil),
            brow: f(self.brow),
            mouth: f(self.mouth),
            blush: f(self.blush),
            heart: f(self.heart),
            tear: f(self.tear),
            zzz: f(self.zzz),
            tongue: f(self.tongue),
            star: f(self.star),
            ..*self
        }
    }
}

const PALETTES: [Palette; 3] = [
    Palette { eye: EYE_COL, rim: RIM_COL, pupil: PUPIL_COL, brow: EYE_COL, mouth: MOUTH_COL, blush: BLUSH_COL, heart: HEART_COL, tear: TEAR_COL, zzz: ZZZ_COL, tongue: TONGUE_COL, star: STAR_COL, slit: 100, flow: false },
    Palette {
        eye: rgb565(255, 186, 56),
        rim: rgb565(176, 92, 20),
        pupil: rgb565(24, 8, 0),
        brow: rgb565(150, 168, 192),
        mouth: rgb565(84, 214, 255),
        blush: rgb565(150, 50, 24),
        heart: rgb565(255, 90, 60),
        tear: rgb565(84, 214, 255),
        zzz: rgb565(84, 140, 200),
        tongue: rgb565(255, 120, 60),
        star: rgb565(120, 236, 255),
        slit: 42,
        flow: false,
    },
    Palette {
        eye: rgb565(246, 246, 248),
        rim: rgb565(246, 246, 248),
        pupil: rgb565(18, 18, 24),
        brow: rgb565(246, 246, 248),
        mouth: rgb565(246, 246, 248),
        blush: rgb565(120, 120, 130),
        heart: rgb565(255, 120, 160),
        tear: rgb565(200, 212, 235),
        zzz: rgb565(170, 180, 205),
        tongue: rgb565(246, 246, 248),
        star: rgb565(255, 255, 255),
        slit: 100,
        flow: true,
    },
];

// 3D head: eyes and mouth sit on a sphere of radius HEAD_R px whose centre is at HEAD_CY
const HEAD_R: i32 = 196;
const HEAD_CY: i32 = 270;
const EYE_YAW: i32 = 85; // eyes are 30 deg either side of centre (1024 units = 360 deg)
const EYE_PITCH: i32 = -63; // 22 deg above the middle
const MOUTH_PITCH: i32 = 58; // 20 deg below the middle

const EYE_Y: i32 = 196;

// Left alone it stays up for two minutes (or long enough to do something, if that's seldom), doing something every so
// often: usually 25 to 45 seconds from the start of one to the start of the next (Idle::gap). Then it naps for 4 to 6
// minutes, wakes, has a look round, and so on.
const SLEEP_AFTER_MS: u64 = 120_000;
const NAP_MS: (u64, u32) = (240_000, 120_000); // at least, and up to so much more
// falling asleep: a yawn, then sheep jump a fence in a dream bubble, and it drops off
const YAWN_MS: u64 = 2600;
const FIRST_YAWN_MS: u64 = 10_000; // the first one, so long before
const SHEEP: u64 = 3;
const SHEEP_MS: u64 = 1700;
// three little bubbles rise from its head one after the other and the last swells into the dream; then the sheep; then
// the same backwards
const DREAM_IN_MS: u64 = 1300;
const DREAM_OUT_MS: u64 = 800;
const DREAM_MS: u64 = DREAM_IN_MS + SHEEP * SHEEP_MS + DREAM_OUT_MS;
// after being dizzy it shakes its head clear
const SHAKE_OFF_MS: u64 = 900;

// Shake-to-dizzy: every jolt of at least SHAKE_PEAK_MG counts, and the shaking must carry on for SHAKE_HOLD_MS.
const SHAKE_PEAK_MG: i32 = 800;
const SHAKE_HOLD_MS: i32 = 2000;

// ------------------------------------------------------------------------------------
// integer helpers
// ------------------------------------------------------------------------------------

/// Sine with a 1024-step period and amplitude 1024 (parabola approximation, no libm).
fn sin1024(ph: i32) -> i32 {
    let p = ph.rem_euclid(1024);
    let (q, sgn) = if p < 512 { (p, 1) } else { (p - 512, -1) };
    // parabola 4x(1-x) plus the classic 0.225 correction: error under 0.1 %
    let y = 4 * q * (512 - q) / 256;
    sgn * (y + 225 * (y * y / 1024 - y) / 1000)
}
fn cos1024(ph: i32) -> i32 {
    sin1024(ph + 256)
}

fn mix565(a: u16, b: u16, t: i32) -> u16 {
    let ch = |sh: u32, m: i32| {
        let (x, y) = (((a >> sh) as i32) & m, ((b >> sh) as i32) & m);
        (x + (y - x) * t / 100) as u16
    };
    (ch(11, 31) << 11) | (ch(5, 63) << 5) | ch(0, 31)
}

/// Everything draw_row needs for one frame, worked out once per frame in render().
#[derive(PartialEq)]
struct Layout {
    lcx: i32,
    rcx: i32,
    ecy: i32,
    lw: i32,
    rw: i32,
    lh: i32,
    rh: i32,
    mcx: i32,
    myb: i32,
    msc: i32, // mouth width percent (narrower when the head is turned)
    gaze: (i32, i32, i32, i32),
    pdx: i32, // pupils sit nearer the glass than the eyeball, so they shift a little less
    pdy: i32,
    hdx: i32, // the shine moves the other way
    hdy: i32,
    stars: [[(i32, i32); 10]; 3], // dizzy stars: outline vertices (all zero when not dizzy)
    shx: i32, // where the lit part of the eyeball sits (shifts as the head turns)
    shy: i32,
    fdy: (i32, i32), // per-eye vertical float (flow theme)
    sp_on: bool, // dizzy: draw a spiral in each eye
    sp_dot: i32, // how thick its line is
    ecol: (u16, u16), // eye colours: the eye further away is a little dimmer (flow theme)
    spiral: [[(i32, i32); SP_N]; 2], // spiral path points relative to each eye's centre, in 1/8 px
    /// marks above the head: (x, y, size, kind, brightness 0..100); kind 1 = "!", 2 = "?", 0 = none
    marks: [(i32, i32, i32, u8, i32); 3],
    /// falling asleep: how far the lids are down, as the px between the top of the eye and the lid's edge (0 = open)
    shut: (i32, i32),
    /// a yawn squeezes a tear out: (x, y, size), size 0 = none
    drop: (i32, i32, i32),
    /// counting sheep: how far the bubbles are (0 = none, 100 for each little one, then 150 for the dream), how far along the sheep is (0..1024), its number
    dream: (i32, i32, i32),
    /// Flow: the two eyes' outlines (px), their top and bottom, and what colour they are
    soft: Option<Soft>,
    /// there's confetti (Face::pieces), and whether it's in front of the eyes yet
    paper: Option<bool>,
    /// an update is coming in, or has: this many ms in, whether the eyes are there, and what's drawn instead of black
    /// (Face::scene has the rest)
    news: Option<(i32, bool, u16)>,
    /// starting up or shutting down, so many ms into it: Face::picture has the rest
    show: Option<i32>,
    /// it has just tapped the glass: how far into knocking it is, whether it's insistent, and how far down the eyes are
    knock: Option<(i32, bool, i32)>,
    /// a face of the user's own in place of the eyes
    own: Option<pixface::At>,
    /// something's being sent or has come in (Face::post): the row its card starts at, and which picture this is
    post: Option<(i32, u64)>,
}
#[derive(PartialEq, Clone, Copy)]
struct Soft {
    pts: [[(f32, f32); motion::N]; 2],
    ends: [(i32, i32); 2],
    col: u16,
}

/// Flow theme direction switches: +1 or -1 per axis. They are set so the eyes follow the way the device is tilted
/// or turned. If one axis feels backwards, flip just that one.
const FLOW_TILT_X: i32 = -1;
const FLOW_TILT_Y: i32 = -1;
const FLOW_GYRO_YAW: i32 = 1;
const FLOW_GYRO_PITCH: i32 = 1;

const SP_N: usize = 160;
const SP_DOT: i32 = 6; // radius of the dots the spiral is drawn with
const SP_R: i32 = 68; // how big it is

fn isqrt(n: u32) -> u32 {
    if n < 2 {
        return n;
    }
    let mut x = 1u32 << ((32 - n.leading_zeros() + 1) / 2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

fn isqrt64(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let mut x = 1u64 << ((64 - n.leading_zeros() + 1) / 2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// Where the time goes in drawing the face, in microseconds added up till the bot takes them: working out the pose,
/// clearing, drawing the rows, nothing (it was the eyes on their own; asking the time twice a row cost too much),
/// checking what changed, and handing it to the screen.
pub static PART_US: [AtomicU32; 6] = [const { AtomicU32::new(0) }; 6];

/// Microseconds on the bot; nothing on the PC, where this isn't measured.
fn ticks() -> u32 {
    #[cfg(target_arch = "xtensa")]
    return embassy_time::Instant::now().as_micros() as u32;
    #[cfg(not(target_arch = "xtensa"))]
    0
}
/// Add the time since `from` to a part, and start the next.
fn lap(part: usize, from: &mut u32) {
    let now = ticks();
    PART_US[part].fetch_add(now.wrapping_sub(*from), Relaxed);
    *from = now;
}

// Columns painted in the current strip, so render() knows what to send without scanning pixels.
// Only render() touches these, from one task, so plain loads and stores are enough.
static SPAN_LO: AtomicI32 = AtomicI32::new(W);
static SPAN_HI: AtomicI32 = AtomicI32::new(0);

impl Row for [u8] {
    #[inline(always)]
    fn span(&mut self, x0: i32, x1: i32, col: u16) {
        let a = x0.max(0);
        let b = x1.min(W);
        if b <= a {
            return;
        }
        if a < SPAN_LO.load(Relaxed) {
            SPAN_LO.store(a, Relaxed);
        }
        if b > SPAN_HI.load(Relaxed) {
            SPAN_HI.store(b, Relaxed);
        }
        let hi = (col >> 8) as u8;
        let lo = col as u8;
        // two pixels a store where the buffer allows it: most of a picture is long runs of one colour
        let run = &mut self[(a * 2) as usize..(b * 2) as usize];
        // SAFETY: any four bytes make a u32
        let (head, mid, tail) = unsafe { run.align_to_mut::<u32>() };
        if head.len() % 2 != 0 {
            // (an oddly placed buffer: the colour's two bytes would land the wrong way round)
            run.chunks_exact_mut(2).for_each(|px| px.copy_from_slice(&[hi, lo]));
            return;
        }
        head.chunks_exact_mut(2).for_each(|px| px.copy_from_slice(&[hi, lo]));
        mid.fill(u32::from_ne_bytes([hi, lo, hi, lo]));
        tail.chunks_exact_mut(2).for_each(|px| px.copy_from_slice(&[hi, lo]));
    }
    #[inline(always)]
    fn part(&mut self, x: i32, col: u16, a: i32) {
        if (0..W).contains(&x) && a > 3 {
            let i = (x * 2) as usize;
            if x < SPAN_LO.load(Relaxed) {
                SPAN_LO.store(x, Relaxed);
            }
            if x >= SPAN_HI.load(Relaxed) {
                SPAN_HI.store(x + 1, Relaxed);
            }
            let px = &mut self[i..i + 2];
            let was = u16::from_be_bytes([px[0], px[1]]);
            px.copy_from_slice(&mix565(was, col, a.min(256) * 100 / 256).to_be_bytes());
        }
    }
    fn veil(&mut self, x0: i32, x1: i32, col: u16, a: i32) {
        let (x0, x1, k) = (x0.max(0), x1.min(W), a.min(256) * 100 / 256);
        if x1 <= x0 || k <= 0 {
            return;
        }
        SPAN_LO.fetch_min(x0, Relaxed);
        SPAN_HI.fetch_max(x1, Relaxed);
        // (most of it is over one colour)
        let (mut last, mut mixed) = (0, mix565(0, col, k).to_be_bytes());
        for px in self[(x0 * 2) as usize..(x1 * 2) as usize].chunks_exact_mut(2) {
            let was = u16::from_be_bytes([px[0], px[1]]);
            if was != last {
                (last, mixed) = (was, mix565(was, col, k).to_be_bytes());
            }
            px.copy_from_slice(&mixed);
        }
    }
}

#[inline(always)]
fn paint<R: Row + ?Sized>(row: &mut R, x0: i32, x1: i32, col: u16) {
    row.span(x0, x1, col);
}

/// Row interval of a rounded rectangle centred at (cx, cy).
fn rrect(y: i32, cx: i32, cy: i32, w: i32, h: i32, r: i32) -> Option<(i32, i32)> {
    if w <= 0 || h <= 0 {
        return None;
    }
    let top = cy - h / 2;
    let bot = top + h;
    if y < top || y >= bot {
        return None;
    }
    let r = r.min(w / 2).min(h / 2).max(0);
    let mut inset = 0;
    if r > 0 {
        let dy = if y < top + r {
            top + r - y
        } else if y >= bot - r {
            y - (bot - r) + 1
        } else {
            0
        };
        if dy > 0 {
            let t2 = 2 * dy - 1;
            let rr = (4 * r * r - t2 * t2).max(0);
            inset = r - (isqrt(rr as u32) as i32) / 2;
        }
    }
    let left = cx - w / 2;
    Some((left + inset, left + w - inset))
}

/// Row interval of an ellipse.
fn ellipse(y: i32, cx: i32, cy: i32, rx: i32, ry: i32) -> Option<(i32, i32)> {
    if rx <= 0 || ry <= 0 {
        return None;
    }
    let d2 = 2 * (y - cy) + 1;
    if rx > 250 || ry > 120 {
        // very large shapes: 64-bit maths (slow on the chip, never used by the face itself)
        let (ry4, d2s) = (4 * (ry as i64) * (ry as i64), (d2 as i64) * (d2 as i64));
        if d2s >= ry4 {
            return None;
        }
        let num = (rx as i64) * (rx as i64) * (ry4 - d2s) / ry4;
        let half = isqrt64(num as u64) as i32;
        return Some((cx - half, cx + half));
    }
    // normal case: everything fits in 32 bits, which the chip has a hardware divider for
    let ry4 = 4 * (ry as u32) * (ry as u32);
    let d2s = (d2 as i64 * d2 as i64) as u32;
    if d2s >= ry4 {
        return None;
    }
    let num = (rx as u32) * (rx as u32) * (ry4 - d2s) / ry4;
    let half = isqrt(num) as i32;
    Some((cx - half, cx + half))
}

fn fill<R: Row + ?Sized>(row: &mut R, iv: Option<(i32, i32)>, col: u16) {
    if let Some((a, b)) = iv {
        paint(row, a, b, col);
    }
}

/// An exclamation mark about `s` px tall centred on (cx, cy): a rounded bar and a dot.
fn bang<R: Row + ?Sized>(row: &mut R, y: i32, cx: i32, cy: i32, s: i32, col: u16) {
    let w = (s * 26 / 100).max(4);
    fill(row, rrect(y, cx, cy - s * 16 / 100, w, s * 62 / 100, w / 2), col);
    fill(row, ellipse(y, cx, cy + s * 37 / 100, w * 6 / 10, w * 6 / 10), col);
}

/// A question mark about `s` px tall centred on (cx, cy): a hook (most of a ring), a slant into a
/// short stem, and a dot.
fn question<R: Row + ?Sized>(row: &mut R, y: i32, cx: i32, cy: i32, s: i32, col: u16) {
    let th = (s * 14 / 100).max(3); // stroke thickness
    let ro = s * 28 / 100; // ring outer radius
    let ri = ro - th;
    let rcy = cy - s * 20 / 100; // ring centre
    if let Some((ox0, ox1)) = ellipse(y, cx, rcy, ro, ro) {
        if y <= rcy {
            // top half: the whole ring (left and right strokes)
            match ellipse(y, cx, rcy, ri, ri) {
                Some((ix0, ix1)) => {
                    paint(row, ox0, ix0, col);
                    paint(row, ix1, ox1, col);
                }
                None => paint(row, ox0, ox1, col),
            }
        } else if y <= rcy + ro * 55 / 100 {
            // lower right of the ring only: the hook comes round and down
            let ix1 = ellipse(y, cx, rcy, ri, ri).map(|(_, b)| b).unwrap_or(cx);
            paint(row, ix1, ox1, col);
        }
    }
    // slant from the hook back to the middle, then the stem
    let (sy0, sy1) = (rcy + ro * 45 / 100, rcy + ro * 105 / 100);
    if y >= sy0 && y < sy1 {
        let k = (y - sy0) * 100 / (sy1 - sy0).max(1);
        let xc = cx + (ro - th / 2) * 80 / 100 * (100 - k) / 100;
        paint(row, xc - th / 2, xc + th / 2 + 1, col);
    }
    fill(row, rrect(y, cx, rcy + ro * 125 / 100, th, ro * 50 / 100, th / 3), col);
    fill(row, ellipse(y, cx, cy + s * 38 / 100, th * 6 / 10 + 1, th * 6 / 10 + 1), col);
}

/// A rounded bar (eyebrow) from (cx - w/2, ..) to (cx + w/2, ..), `th` thick, centred on cy at its middle;
/// `slope16` is the rise of y per 16 px of x.
fn brow<R: Row + ?Sized>(row: &mut R, y: i32, cx: i32, cy: i32, w: i32, th: i32, slope16: i32, col: u16) {
    if th < 2 || w < 6 {
        return;
    }
    let half = th / 2;
    if slope16 == 0 {
        fill(row, rrect(y, cx, cy, w, th, half), col);
        return;
    }
    let drop = slope16 * (w / 2) / 16; // y at the right end minus y at the middle
    if y < cy - drop.abs() - half - 1 || y > cy + drop.abs() + half + 1 {
        return;
    }
    let (lo, hi) = ((y - cy - half) * 16, (y - cy + half) * 16);
    let (a, b) = if slope16 > 0 { (lo / slope16, hi / slope16) } else { (hi / slope16, lo / slope16) };
    paint(row, (cx + a).max(cx - w / 2), (cx + b).min(cx + w / 2), col);
    // round the ends
    fill(row, ellipse(y, cx - w / 2 + 1, cy - drop, half, half), col);
    fill(row, ellipse(y, cx + w / 2 - 1, cy + drop, half, half), col);
}

/// Black eyelid cut: everything in [bx0, bx1) above the line y = ly0 + (x - bx0) * slope16 / 16.
fn lid_cut<R: Row + ?Sized>(row: &mut R, y: i32, bx0: i32, bx1: i32, ly0: i32, slope16: i32, col: u16) {
    if slope16 == 0 {
        if y < ly0 {
            paint(row, bx0, bx1, col);
        }
        return;
    }
    let dy = y - ly0;
    if slope16 > 0 {
        // black where x > bx0 + dy*16/slope
        let xb = if dy < 0 { bx0 } else { bx0 + dy * 16 / slope16 + 1 };
        paint(row, xb.max(bx0), bx1, col);
    } else {
        // black where x < bx0 + dy*16/slope  (slope negative)
        let xb = bx0 + dy * 16 / slope16;
        paint(row, bx0, xb.min(bx1), col);
    }
}

/// Tangent of `deg` degrees, x1024, for tilt_ellipse (worked out once a frame, not once a row).
fn tan1024(deg: i32) -> i32 {
    let d = deg * 1024 / 360;
    sin1024(d) * 1024 / cos1024(d).max(1)
}

fn heart<R: Row + ?Sized>(row: &mut R, y: i32, cx: i32, cy: i32, r: i32, col: u16) {
    // two round lobes and a triangle below them
    let lobe = r * 9 / 10;
    fill(row, ellipse(y, cx - lobe, cy, r, r), col);
    fill(row, ellipse(y, cx + lobe, cy, r, r), col);
    let tip = cy + r * 22 / 10;
    if y >= cy && y < tip {
        let half = (r * 18 / 10) * (tip - y) / (tip - cy);
        paint(row, cx - half, cx + half, col);
    }
}

fn tear<R: Row + ?Sized>(row: &mut R, y: i32, cx: i32, cy: i32, r: i32, col: u16) {
    fill(row, ellipse(y, cx, cy, r, r), col);
    let tip = cy - r * 2;
    if y >= tip && y < cy {
        let half = r * (y - tip) / (2 * r).max(1);
        paint(row, cx - half, cx + half, col);
    }
}

/// Counting sheep, as an old black and white video game: a sheep runs along and jumps a fence, and the score goes up.
/// One letter is one fat pixel.
const SHEEP_RUN: [&[u8; 18]; 9] = [
    b"...###..###.......",
    b"..##########.##...",
    b".###########.####.",
    b"############.##.##",
    b"############.#####",
    b"############.####.",
    b"############......",
    b".###########......",
    b"..##########......",
];
/// Its legs: two steps of a trot, and stretched out for the jump.
const SHEEP_LEGS: [[&[u8; 18]; 3]; 3] = [
    [b"...#.#...#.#......", b"...#.....#........", b"...#.....#........"],
    [b"...#.#...#.#......", b".....#.....#......", b".....#.....#......"],
    [b"..##......##......", b".#..........#.....", b".................."],
];
const FENCE: [&[u8; 11]; 9] = [
    b"#....#....#",
    b"#....#....#",
    b"###########",
    b"#....#....#",
    b"#....#....#",
    b"###########",
    b"#....#....#",
    b"#....#....#",
    b"#....#....#",
];
const DREAM_MOON: [&[u8; 6]; 6] = [b"..###.", b".##...", b"##....", b"##....", b".##...", b"..###."];
const DIGITS: [[u8; 5]; 4] = [[0b111, 0b101, 0b101, 0b101, 0b111], [0b010, 0b110, 0b010, 0b010, 0b111], [0b111, 0b001, 0b111, 0b100, 0b111], [0b111, 0b001, 0b111, 0b001, 0b111]];

/// The dream bubble: `size` is how far the bubbles are (0..=450), the sheep `along` (0..1024) its way past the fence, number `n`.
fn dream<R: Row + ?Sized>(row: &mut R, y: i32, k: i32, (size, along, n): (i32, i32, i32), col: u16) {
    let px = 3 * k; // a fat pixel
    // the little ones leading up to it, square too: the smallest is nearest the head
    for (i, (x, by, r)) in [(120, 212, 4), (136, 188, 6), (159, 160, 9)].into_iter().enumerate() {
        // each pops out a touch too big, then settles
        let t = (size - 100 * i as i32).clamp(0, 100);
        let r = if t < 70 { r * t * 5 / 4 / 70 } else { r + r * (100 - t) / 120 } * px / 2;
        if r > 0 {
            let n = (r / 2).min(px);
            fill(row, rrect(y, x * k, by * k, 2 * r, 2 * (r - n), 0), col);
            fill(row, rrect(y, x * k, by * k, 2 * (r - n), 2 * r, 0), col);
            // hollow, like the big one
            let r = r - px;
            if r > 0 {
                let n = (r / 2).min(px);
                fill(row, rrect(y, x * k, by * k, 2 * r, 2 * (r - n), 0), 0);
                fill(row, rrect(y, x * k, by * k, 2 * (r - n), 2 * r, 0), 0);
            }
        }
    }
    // it swells out of the last one, quickly at first
    let left_to_go = 100 - ((size - 300).max(0) * 100 / 150).min(100);
    let s = 100 - left_to_go * left_to_go / 100;
    if s == 0 {
        return;
    }
    // the bubble in fat pixels. All of it stays below the status bar's 64 rows
    let (w, h) = ((85 * s / 100) | 1, (37 * s / 100) | 1);
    let (left, top) = ((304 - 120 * (100 - s) / 100) * k - w * px / 2, (128 + 26 * (100 - s) / 100) * k - h * px / 2);
    let cy = (y - top).div_euclid(px);
    if cy < 0 || cy >= h {
        return;
    }
    // how far its stepped corners come in on a line
    let inset = |r: i32| {
        let r = r.min(h - 1 - r);
        if r < 0 { w } else { [6, 4, 2, 1, 1].get(r as usize).copied().unwrap_or(0) }
    };
    let (a, b) = (inset(cy), w - 1 - inset(cy));
    if a > b {
        return;
    }
    let mut dot = |x0: i32, x1: i32, c: u16| paint(row, left + x0 * px, left + x1 * px, c);
    dot(a, b + 1, 0);
    // its outline: this line's ends, as far in as the line above or below it starts
    let next = inset(cy - 1).max(inset(cy + 1)).min(w);
    if next >= w {
        dot(a, b + 1, col);
        return;
    }
    let edge = (next - a).max(1);
    dot(a, a + edge, col);
    dot(b + 1 - edge, b + 1, col);
    if s < 100 {
        return;
    }
    let (lo, hi) = (a + edge, b + 1 - edge);
    let mut art = |bits: &[u8], x: i32| {
        // pixels side by side go as one run, so there's no seam between them
        let mut from = None;
        for i in 0..=bits.len() {
            let on = bits.get(i) == Some(&b'#');
            match from {
                None if on => from = Some(i),
                Some(f) if !on => {
                    let (l, r) = ((x + f as i32).max(lo), (x + i as i32).min(hi));
                    if r > l {
                        dot(l, r, col);
                    }
                    from = None;
                }
                _ => {}
            }
        }
    };
    let line = |r: i32, top: i32, n: usize| usize::try_from(r - top).ok().filter(|i| *i < n);
    if let Some(i) = line(cy, 5, DREAM_MOON.len()) {
        art(DREAM_MOON[i], 9);
    }
    for (x, r) in [(24, 7), (37, 4), (47, 9), (19, 14), (56, 13)] {
        if cy == r {
            art(b"#", x);
        }
    }
    // the ground, with a few pebbles
    const GROUND: i32 = 31;
    if cy == GROUND {
        for (l, r) in [(0, 17), (19, 52), (53, 70), (71, 85)] {
            art(&[b'#'; 40][..(r - l) as usize], l);
        }
    }
    for (x, r) in [(14, 33), (15, 33), (27, 34), (44, 33), (58, 34), (59, 34), (69, 33)] {
        if cy == r {
            art(b"#", x);
        }
    }
    if let Some(i) = line(cy, GROUND - 9, FENCE.len()) {
        art(FENCE[i], 38);
    }
    // the sheep moves a whole fat pixel at a time, like in the old games
    let x = -18 + along * 104 / 1024;
    let d = (x + 7 - 43).abs();
    let up = if d < 21 { 11 - 11 * d * d / 441 } else { 0 };
    let st = GROUND - 12 - up;
    if let Some(i) = line(cy, st, 12) {
        let bits = if i < 9 { SHEEP_RUN[i] } else { SHEEP_LEGS[if up > 1 { 2 } else { (x / 3 & 1) as usize }][i - 9] };
        art(bits, x);
    }
    // the score
    if let Some(i) = line(cy, 5, 5) {
        for (at, d) in [0, 0, 0, 0, n.clamp(0, 3)].into_iter().enumerate() {
            let bits = DIGITS[d as usize][i];
            for c in 0..3 {
                if bits >> (2 - c) & 1 == 1 {
                    art(b"#", 58 + at as i32 * 4 + c);
                }
            }
        }
    }
}

/// Rain, snow or thunder coming down over the whole screen, or a hot sun, `ms` into it, `left` before it's over.
fn sky<R: Row + ?Sized>(row: &mut R, y: i32, k: i32, kind: u8, ms: i32, left: i32) {
    // they start one after the other, and none are left at the end
    match kind {
        3 | 5 => {
            let col = rgb565(84, 150, 225);
            for i in 0..14 {
                let every = 760 + (i * 53) % 260;
                let at = ms - (i * 317) % 1100;
                let (n, t) = (at.div_euclid(every), at.rem_euclid(every));
                if at < 0 || t + left < every {
                    continue;
                }
                let x = 30 + (i * 137 + n * 71).rem_euclid(420);
                let top = (62 + t * 440 / every) * k;
                let dy = y - top;
                if (0..26 * k).contains(&dy) {
                    let x = x * k - dy / 4;
                    paint(row, x, x + 4 * k, col);
                }
            }
            // two flashes of lightning
            let t = ms % 3600;
            if kind == 5 && (900..1060).contains(&t) || kind == 5 && (1160..1420).contains(&t) {
                let col = rgb565(255, 214, 70);
                let (dy, h) = (y - 84 * k, 118 * k);
                if (0..h).contains(&dy) {
                    // a zigzag: down to the left, a step to the right, and on down
                    let (x, w) = if dy < 62 * k { (404 * k - dy * 34 / 62, 26 * k) } else { let d = dy - 62 * k; (392 * k - d * 34 / 56, (24 * k - d * 22 / 56).max(k)) };
                    paint(row, x, x + w, col);
                }
            }
        }
        4 => {
            for i in 0..16 {
                let every = 3000 + (i * 211) % 1500;
                let at = ms - (i * 463) % 3000;
                let (n, t) = (at.div_euclid(every), at.rem_euclid(every));
                if at < 0 || t + left < every {
                    continue;
                }
                let x = (28 + (i * 139 + n * 83).rem_euclid(424)) * k + sin1024(t * 1024 / 1700 + i * 200) * 14 * k / 1024;
                fill(row, ellipse(y, x, (68 + t * 416 / every) * k, (3 + i % 3) * k, (3 + i % 3) * k), rgb565(225, 232, 245));
            }
        }
        _ => {
            // the sun looks in at the top right corner, its rays turning
            let size = ms.min(left).clamp(0, 700) * 58 / 700;
            let (cx, cy, col) = (392 * k, 116 * k, rgb565(255, 190, 40));
            fill(row, ellipse(y, cx, cy, size * k * 6 / 10, size * k * 6 / 10), col);
            for i in 0..8 {
                let a = ms / 16 + i * 128;
                fill(row, ellipse(y, cx + cos1024(a) * size * k / 1024, cy + sin1024(a) * size * k / 1024, size * k / 9, size * k / 9), col);
            }
        }
    }
}

/// Letters three fat pixels wide and five tall.
fn letter(c: u8) -> [u8; 5] {
    match c {
        b'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        b'N' => [0b110, 0b101, 0b101, 0b101, 0b101],
        b'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        b'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        b'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        b'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        b'%' => [0b101, 0b001, 0b010, 0b100, 0b101],
        b'+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        b'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        b'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        b'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        b'A' => [0b111, 0b101, 0b111, 0b101, 0b101],
        b'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        b'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        b'0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        b'1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        b'2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        b'3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        b'4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        b'5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        b'6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        b'7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        b'8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        b'9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        b'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        b'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        b'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        b'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        b'J' => [0b001, 0b001, 0b001, 0b101, 0b111],
        b'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        b'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        b'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        b'Q' => [0b111, 0b101, 0b101, 0b111, 0b001],
        b'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        b'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        b'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        b'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        b'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        b'?' => [0b111, 0b001, 0b011, 0b000, 0b010],
        b'!' => [0b010, 0b010, 0b010, 0b000, 0b010],
        b'\'' => [0b010, 0b010, 0b000, 0b000, 0b000],
        b'-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        b' ' => [0; 5],
        _ => [0, 0, 0, 0, 0b010],
    }
}
/// There's a letter for this in a bot's name.
fn drawn(c: u8) -> bool {
    matches!(c, b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'!' | b'?' | b'-' | b'\'')
}
/// Where the eyes land on the glass: this far to each side of the middle.
const RAP_X: i32 = 82;

/// What a tap leaves on the glass for a moment, round each eye that landed: two rings going out, and a few short lines.
fn rapped<R: Row + ?Sized>(row: &mut R, y: i32, k: i32, t: i32, hard: bool, cy: i32) {
    let dy = 2 * (y - cy * k) + 1;
    // half the width of an ellipse in this row, in 256ths of a pixel
    let half = |rx: i32, ry: i32| {
        let left = 4 * ry as i64 * ry as i64 - dy as i64 * dy as i64;
        if ry <= 0 || left <= 0 {
            return -1;
        }
        // (on the bot it all fits in 32 bits)
        let s = if k == 1 { isqrt((left as u32) << 14) as i64 } else { isqrt64((left as u64) << 14) as i64 };
        (s * rx as i64 / ry as i64) as i32
    };
    for p in knock::taps(hard) {
        let d = (t - p.at) * 1000 / knock::RING_MS; // 0..1000
        if !(1..1000).contains(&d) {
            continue;
        }
        let col = mix565(0, rgb565(191, 179, 255), ((1000 - d) as f32 * p.hard / 10.0).min(100.0) as i32);
        let thick = (5 * k * (1000 - d) / 1000).max(1);
        // from the eye that lands; from both, one wave round the two of them
        let (left, right) = if p.side == 0 { (240 - RAP_X, 240 + RAP_X) } else { (240 + RAP_X * p.side, 240 + RAP_X * p.side) };
        let (left, right) = (left * k * 256, right * k * 256);
        for q in [0, 180] {
            let r = (d - q) * 110 * k / 1000;
            let out = if d > q { half(56 * k + r + thick / 2, 70 * k + r + thick / 2) } else { -1 };
            if out < 0 {
                continue;
            }
            let inner = half(56 * k + r + thick / 2 - thick, 70 * k + r + thick / 2 - thick);
            // (above and below the hole it goes right across)
            let runs = if inner < 0 { [(left - out, right + out), (0, 0)] } else { [(left - out, left - inner), (right + inner, right + out)] };
            for (a, b) in runs {
                // smooth at each end
                let (x0, x1) = (a >> 8, b >> 8);
                if x0 == x1 {
                    row.part(x0, col, b - a);
                } else {
                    row.part(x0, col, 256 - (a & 255));
                    paint(row, x0 + 1, x1, col);
                    row.part(x1, col, b & 255);
                }
            }
        }
        if d < 350 {
            let col = mix565(0, rgb565(230, 224, 255), (350 - d) * 100 / 350);
            for i in 0..16 {
                let (side, a) = (if i < 8 { -1 } else { 1 }, (i & 7) * 128 + 65);
                let (c, s) = (cos1024(a), sin1024(a) * 11 / 10);
                // (and from both, the lines that would meet in the middle are left out)
                if if p.side == 0 { c * side <= 0 } else { side != p.side } {
                    continue;
                }
                let cx = (240 + RAP_X * side) * k;
                // a row of dots makes a line with round ends
                let from = 80 * 8 + d * 60 * 8 / 1000;
                let (y0, y1) = (cy * k + s * from * k / 8192, cy * k + s * (from + 160) * k / 8192);
                if y < y0.min(y1) - 3 * k || y > y0.max(y1) + 3 * k {
                    continue;
                }
                for j in 0..9 {
                    let r = (from + j * 20) * k;
                    fill(row, ellipse(y, cx + c * r / 8192, cy * k + s * r / 8192, 5 * k / 2, 5 * k / 2), col);
                }
            }
        }
    }
}
/// How long a celebration goes on, and when the confetti pops.
pub const PARTY_MS: u64 = 5300;
pub const POP_MS: u64 = 1170;
pub const CONFETTI: usize = 84;
/// One piece of confetti, from where it popped (px, up is less): its four corners one after another, and its colour.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Piece {
    pub at: [(f32, f32); 4],
    pub col: u8,
}
impl Piece {
    /// The same one with where it popped at (x, y).
    fn from(mut self, x: f32, y: f32) -> Self {
        for c in &mut self.at {
            *c = (c.0 + x, c.1 + y);
        }
        self
    }
    /// From where to where it covers the line at `y`.
    fn row(&self, y: f32) -> Option<(f32, f32)> {
        let (mut a, mut b) = (f32::MAX, f32::MIN);
        for i in 0..4 {
            let (p, q) = (self.at[i], self.at[(i + 1) % 4]);
            if (p.1 <= y) != (q.1 <= y) {
                let x = p.0 + (y - p.1) * (q.0 - p.0) / (q.1 - p.1);
                (a, b) = (a.min(x), b.max(x));
            }
        }
        (b > a).then_some((a, b))
    }
}
pub const PARTY_COLOURS: [(u8, u8, u8); 6] = [(124, 98, 255), (255, 206, 72), (255, 92, 138), (64, 214, 190), (184, 160, 255), (255, 255, 255)];
/// Where piece `i` is `ms` after the pop. It's shot up, soon slows down, then flutters down turning over and over.
pub fn confetti(i: usize, ms: u64) -> Option<Piece> {
    let r = |n: u32| {
        let mut h = (i as u32 + 1).wrapping_mul(0x9E37_79B1) ^ n.wrapping_mul(0x85EB_CA6B);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 13;
        (h % 1000) as f32 / 1000.0
    };
    // a jet, and a smaller one just after it
    let late = if i % 3 == 2 { 210.0 + 190.0 * r(1) } else { 170.0 * r(1) };
    let t = (ms as f32 - late) / 1000.0;
    let life = 2.5 + 1.2 * r(2);
    if t <= 0.0 || t >= life {
        return None;
    }
    let wave = |a: f32| sin1024((a * 1024.0) as i32) as f32 / 1024.0;
    let side = r(3) * 2.0 - 1.0;
    let gone = t / (1.0 + 2.4 * t);
    let up = 720.0 + 950.0 * r(4) - 260.0 * side.abs();
    let sway = 16.0 * wave(t * (0.55 + 0.4 * r(5)) + r(6)) * (t * 1.5).min(1.0);
    let small = ((life - t) * 2.5).min(1.0);
    let (x, y) = (side * 800.0 * gone + sway, -up * gone + 185.0 * t * t / (0.7 + t));
    // it spins one way while it turns over
    let long = (7.0 + 5.5 * r(9)) * small;
    let (w, h) = (long * 0.62, long * (0.2 + 0.8 * wave(t * (1.1 + 1.3 * r(7)) + r(8)).abs()));
    let a = r(10) + t * (r(12) - 0.5) * 1.8;
    let (s, c) = (wave(a), wave(a + 0.25));
    let corner = |u: f32, v: f32| (x + u * w * c - v * h * s, y + u * w * s + v * h * c);
    Some(Piece { at: [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)], col: (r(13) * PARTY_COLOURS.len() as f32) as u8 })
}

/// The confetti on one line of the face.
fn paper<R: Row + ?Sized>(row: &mut R, y: i32, k: i32, pieces: &[Piece]) {
    let k = k as f32;
    for p in pieces {
        if let Some((a, b)) = p.row(y as f32 / k) {
            let c = PARTY_COLOURS[p.col as usize];
            paint(row, (a * k) as i32, (b * k + 0.5) as i32, rgb565(c.0, c.1, c.2));
        }
    }
}

/// A "Z" glyph: top bar, diagonal, bottom bar. `s` is its size, `t` the line thickness.
fn zed<R: Row + ?Sized>(row: &mut R, y: i32, x: i32, y0: i32, s: i32, t: i32, col: u16) {
    if y < y0 || y >= y0 + s {
        return;
    }
    let dy = y - y0;
    if dy < t || dy >= s - t {
        paint(row, x, x + s, col);
    } else {
        // diagonal from top-right to bottom-left
        let dx = (s - t) * (s - 1 - dy) / s;
        paint(row, x + dx, x + dx + t + 2, col);
    }
}

// ------------------------------------------------------------------------------------
// face state
// ------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Neutral,
    Happy,
    Wow,
    Angry,
    Sad,
    Sleepy,
    Love,
    Laugh,
    Curious,
    Wink,
    Yawn,
    Dizzy,
}

/// Everything that is smoothed from frame to frame. Sizes are in pixels.
#[derive(Clone, Copy, PartialEq)]
struct Pose {
    ew: i32,
    eh: i32,
    er: i32,
    lscale: i32, // percent of eye height, left eye
    rscale: i32,
    la: i32, // left eye: lid height at its left edge / right edge (px below the eye top)
    lb: i32,
    ra: i32,
    rb: i32,
    happy: i32, // crescent cut under the eyes
    heart: i32, // heart eye size (0 = normal eyes)
    sag: i32,   // mouth curve: + smile, - frown
    mw: i32,
    mt: i32,
    open_w: i32,
    open_h: i32,
    full: i32, // 1 = round open mouth, 0 = half-round (laugh)
    blush: i32,
    pupil: i32, // pupil diameter as a percent of eye width (0 = no pupil)
    dizzy: i32, // 0..100 blend of the dizzy animation
    bhl: i32,   // eyebrow height above the eye top, left / right
    bhr: i32,
    bt: i32,    // eyebrow tilt: + inner end up (sad), - inner end down (angry)
    bv: i32,    // eyebrow thickness, 0..100
    rl: i32,    // flow theme: tilt of the left / right eye in degrees, + = top leans right
    rr: i32,
}

const POSE_NEUTRAL: Pose = Pose {
    ew: 110, eh: 132, er: 40, lscale: 100, rscale: 100,
    la: 0, lb: 0, ra: 0, rb: 0, happy: 0, heart: 0,
    sag: 18, mw: 92, mt: 10, open_w: 0, open_h: 0, full: 0, blush: 0, pupil: 36, dizzy: 0, bhl: 27, bhr: 27, bt: 0, bv: 100, rl: 0, rr: 0,
};

fn target_pose(m: Mood, theme: Theme) -> Pose {
    // with only eyes, a yawn is all in how they move (prepare)
    let mut p = base_pose(if m == Mood::Yawn && theme == Theme::Flow { Mood::Neutral } else { m });
    if theme == Theme::Flow {
        // eyes only: pill-shaped, no pupils (except when dizzy), no mouth, brows or cheeks
        p.er = p.ew.min(p.eh) * 46 / 100;
        p.pupil = 0;
        p.mw = 0;
        p.open_w = 0;
        p.open_h = 0;
        p.blush = 0;
        p.bv = 0;
        // bigger eyes, each tilted a little; the tilt carries a lot of the expression
        p.ew = p.ew * 112 / 100;
        p.eh = p.eh * 115 / 100 + 8;
        let (rl, rr) = match m {
            Mood::Neutral | Mood::Yawn => (15, 10),
            Mood::Happy => (6, -6),
            Mood::Wow => (0, 0),
            Mood::Angry => (-18, 18),
            Mood::Sad => (20, -20),
            Mood::Sleepy => (6, 3),
            Mood::Curious => (6, 20),
            Mood::Wink => (12, 6),
            Mood::Laugh => (9, -9),
            _ => (0, 0),
        };
        p.rl = rl;
        p.rr = rr;
        if m == Mood::Sleepy {
            p.la = 56;
            p.lb = 56;
            p.ra = 56;
            p.rb = 56;
        }
    }
    if theme == Theme::Mecha {
        // sharper visor eyes: small corner radius and, when the eyes are plain open ones, a slight slant
        p.er = p.er.min(14);
        if p.la == 0 && p.lb == 0 && p.ra == 0 && p.rb == 0 && p.pupil > 0 && p.heart == 0 && p.happy == 0 {
            let slant = if m == Mood::Wow { 8 } else { 22 };
            p.lb = slant;
            p.ra = slant;
            p.bt -= 14;
        }
    }
    p
}

fn base_pose(m: Mood) -> Pose {
    let n = POSE_NEUTRAL;
    match m {
        Mood::Neutral => n,
        Mood::Happy => Pose { bhl: 40, bhr: 40, bt: 8, pupil: 0, eh: 120, happy: 104, sag: 34, mw: 120, blush: 34, ..n },
        Mood::Wow => Pose { bhl: 54, bhr: 54, bt: 4, pupil: 30, ew: 126, eh: 164, er: 60, sag: 0, mw: 0, open_w: 46, open_h: 62, full: 1, ..n },
        Mood::Angry => Pose { bhl: 26, bhr: 26, bt: -34, eh: 104, er: 30, la: 0, lb: 66, ra: 66, rb: 0, sag: -22, mw: 76, ..n },
        Mood::Sad => Pose { bhl: 36, bhr: 36, bt: 34, eh: 124, la: 60, lb: 0, ra: 0, rb: 60, sag: -18, mw: 60, mt: 9, ..n },
        Mood::Sleepy => Pose { bhl: 8, bhr: 8, bt: 0, bv: 65, eh: 116, la: 76, lb: 76, ra: 76, rb: 76, sag: 0, mw: 40, mt: 8, ..n },
        Mood::Love => Pose { bhl: 44, bhr: 44, bt: 10, pupil: 0, ew: 70, eh: 60, er: 30, heart: 92, sag: 34, mw: 100, blush: 36, ..n },
        Mood::Laugh => Pose { bhl: 46, bhr: 46, bt: 8, pupil: 0, eh: 120, happy: 104, sag: 0, mw: 0, open_w: 128, open_h: 78, full: 0, blush: 30, ..n },
        Mood::Curious => Pose { bhl: 58, bhr: 22, bt: 6, lscale: 118, rscale: 88, sag: 4, mw: 56, ..n },
        Mood::Wink => Pose { bhl: 40, bhr: 14, bt: 0, rscale: 7, sag: 30, mw: 100, blush: 20, ..n },
        Mood::Dizzy => Pose { bhl: 44, bhr: 44, bt: 0, ew: 120, eh: 124, er: 50, pupil: 50, sag: 0, mw: 84, mt: 10, dizzy: 100, ..n },
        Mood::Yawn => Pose { bhl: 48, bhr: 48, bt: 6, bv: 80, pupil: 0, eh: 80, happy: 60, sag: 0, mw: 0, open_w: 64, open_h: 90, full: 1, ..n },
    }
}

/// One step of a scripted idle behaviour: wait `t` ms, then look at gaze (gx, gy) and move
/// the body to (wx, wy) px. `mood`: 0 keep, 1 curious, 2 happy, 3 wow, 4 neutral.
#[derive(Clone, Copy)]
struct Step {
    t: u16,
    gx: i8,
    gy: i8,
    wx: i8,
    wy: i8,
    mood: u8,
}
const fn st(t: u16, gx: i8, gy: i8, wx: i8, wy: i8, mood: u8) -> Step {
    Step { t, gx, gy, wx, wy, mood }
}
// scan the room left, right, left, then back to the middle
const SCAN: &[Step] = &[st(0, -40, -2, -34, 0, 0), st(650, 40, -2, 34, 0, 0), st(800, -30, 6, -24, 4, 0), st(700, 0, 0, 0, 0, 0)];
// glance at something, look away, then snap back with wide eyes
const DOUBLE_TAKE: &[Step] = &[st(0, 38, -4, 30, -2, 0), st(1000, -6, 2, -4, 0, 0), st(450, 38, -6, 30, -4, 3), st(1000, 0, 0, 0, 0, 4)];
// look up and away as if thinking, then the other way
const THINK: &[Step] = &[st(0, 30, -24, 24, -14, 1), st(1700, -26, -14, -18, -8, 0), st(1300, 0, 0, 0, 0, 4)];
// shake the head "no"
const NOPE: &[Step] = &[st(0, -44, 0, -26, 0, 0), st(230, 44, 0, 26, 0, 0), st(230, -44, 0, -26, 0, 0), st(230, 44, 0, 26, 0, 0), st(230, 0, 0, 0, 0, 0)];
// nod "yes"
const YEP: &[Step] = &[st(0, 0, 24, 0, 10, 2), st(260, 0, -18, 0, -8, 0), st(260, 0, 24, 0, 10, 0), st(260, 0, -12, 0, -5, 0), st(260, 0, 0, 0, 0, 0)];

/// Offsets for the eyes while the Windows Companion plays or follows the mouse pointer.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Nudge {
    /// px, left and right eye
    pub x: [i32; 2],
    pub y: [i32; 2],
    /// percent of the usual width and height
    pub size: [(i32, i32); 2],
    pub tilt: [i32; 2],
    /// the two eyes going round each other: 1024 is once round
    pub turn: i32,
}

pub struct Face {
    pub mood: Mood,
    pose: Pose,
    mood_until: u64,
    touching: bool,
    press_start: u64,
    last_touch: u64,
    last_now: u64,
    gx: i32,
    gy: i32,
    tgx: i32,
    tgy: i32,
    next_look: u64,
    next_blink: u64,
    blink_start: Option<u64>,
    double_blink: bool,
    next_event: u64,
    rng: u32,
    shake: i32, // milliseconds of consistent shaking so far
    last_motion: u64,
    last_peak: u64,
    // tilt: eyes float inside the device on a spring, so they lag and swing when it moves
    tx: f32,
    ty: f32,
    tvx: f32,
    tvy: f32,
    base_x: f32,
    base_y: f32,
    fast_x: f32, // quick baseline: what is left of the reading after it is removed is the device being pushed about
    fast_y: f32,
    tilt_init: bool,
    last_tilt: u64,
    // personality: body wander, head lagging behind the eyes, eye flicks, scripted quirks
    wx: i32,
    wy: i32,
    twx: i32,
    twy: i32,
    hgx: i32,
    hgy: i32,
    jx: i32,
    jy: i32,
    next_drift: u64,
    next_sacc: u64,
    script: &'static [Step],
    script_i: usize,
    script_t: u64,
    // dirty-region sending: what each 16-row strip of the screen currently shows
    prev_ext: [(i32, i32); NSTRIPS],
    prev_hash: [u32; NSTRIPS],
    /// a bit for each strip sent without working out its hash, because the eyes on it were moving
    unhashed: u32,
    prev_band: (usize, usize),
    fx: i32, // smoothed finger position (x16)
    fy: i32,
    last_gyro: u64,
    pub theme: Theme,
    gyaw: i32, // device turning rate, smoothed (deg/s)
    gpitch: i32,
    fl_lx: f32, // where the eyes are, in fractions of a pixel
    fl_rx: f32,
    fl_y: f32,
    /// Listening to a question: smoothed voice level 0..1000, or -1 when not listening.
    listen: i32,
    /// Waiting for Claude's answer.
    thinking: bool,
    /// Rows above this are left alone (the status bar is drawn there).
    /// where to look, instead of glancing about: up to 44 across and 26 down
    pub look: Option<(i32, i32)>,
    /// it's in the corner of the conversation box: only the middle of the picture shows, so "!" and "?" go beside the
    /// eyes instead of above them
    pub corner: bool,
    /// how far the eyes have moved over for them, x16
    aside: i32,
    /// falling asleep since then (0 = not), and how far the lids are down (0..1000)
    drowsy: u64,
    /// on the battery: nothing played by itself, and no waking from a nap
    pub calm: bool,
    /// in a meeting, or while you work: no tricks and no naps, it just keeps you company
    pub quiet: bool,
    /// when it wakes from its nap by itself
    nap_ends: u64,
    /// the idle event it did last, so it doesn't do the same one twice running
    last_event: u32,
    /// how often it does something by itself, and what
    idle: Idle,
    /// how many more to do this time
    more: u8,
    shut: i32,
    /// when it was last drawn (asleep, not every time)
    drawn: u64,
    /// yawning since then (0 = not), and whether it has yawned since someone was last about
    yawn: u64,
    yawned: bool,
    /// weather on the face: what (3 rain, 4 snow, 5 thunder, 0 hot), from when until when
    pub sky: (u8, u64, u64),
    /// celebrating since
    party: Option<u64>,
    /// it has been updated: since when it's been showing off about it, and what to
    news: Option<u64>,
    /// that, or one coming in: what's drawn round the eyes
    scene: upgrade::Scene,
    /// it's levelling up, hatching or powering up just for fun: which, since when, and when somebody was last here
    treat: Option<(u8, u64, u64)>,
    /// there's nothing to be seen over the face that one of those would hide: a sign, a timer, a message
    pub room: bool,
    /// starting up or shutting down, and what that looks like now
    show: Option<shows::Show>,
    picture: shows::Picture,
    /// knocking on the glass since, whether it's insistent, and when it's all over
    knock: Option<(u64, bool, u64)>,
    /// it was cut short before the words could be read
    knock_cut: bool,
    /// something is being sent or has come in: what's playing, whether a new part of it has begun (its sound is due), and how
    /// much the mouth and brows are out of the way
    post: Option<alloc::boxed::Box<post::Post>>,
    /// No Internet: the film that's playing
    net: Option<alloc::boxed::Box<nonet::Show>>,
    post_new: bool,
    post_bare: f32,
    /// the card's picture on the screen, and a bit for each strip that has just that
    post_card: (u32, u32),
    /// the confetti is drawn on the face (the desktop version lets it out of its window instead)
    pub paper: bool,
    /// where each piece is on the screen now
    pieces: [Piece; CONFETTI],
    /// shaking off being dizzy since then
    shake_off: u64,
    /// the Windows Companion playing, or following the pointer
    pub play: Option<Nudge>,
    mo: Motion,
    mo_t: u64,
    /// tipped how far, before any spring (as `tx` and `ty`)
    tip: (f32, f32),
    /// what games and the like added last time: see motion::Want
    mo_extra: [[f32; 5]; 2],
    /// the outlines on the screen now: only a change big enough to see is drawn
    shown: Option<Soft>,
    /// those outlines ready to be drawn, and whether they're new in this picture
    sides: [motion::Sides; 2],
    moved: bool,
    pub top_reserved: i32,
    /// rows at the bottom the face leaves alone (the song marquee), 0 = none
    pub bottom_reserved: i32,
    /// there's a banner under the eyes, since when: they go up for it, and look down at it now and then
    pub peek: Option<u64>,
    /// something at the top of the screen needs somebody, since when: a glance up at it every few minutes
    pub glance: Option<u64>,
    /// the strips (a bit each) where something was drawn right at the sides since this was last looked at
    pub brushed: u32,
    /// Set to true to redraw and send the whole screen every frame (for testing).
    pub force_full: bool,
    /// eye colour chosen in the companion app (RGB565), instead of the face style's own
    pub eye_tint: Option<u16>,
    /// a face of the user's own, drawn in place of the eyes
    pub own: pixface::Own,
    /// the picture of it that's on the screen, and the rows it left alone, if nothing else was drawn with it
    own_shown: Option<(pixface::At, i32, i32)>,
    /// The Companion's Eye Tilt: resting eyes stand straight up instead of leaning.
    pub upright: bool,
    /// Pixel bytes sent to the screen since the counter was last read.
    pub bytes_sent: u32,
    /// The rows being drawn, 15 KB: on the heap, because on the stack they left the main task with next to none to spare
    /// (0.10.0 didn't start). In words, so the change check can read two pixels at a time.
    strip: alloc::vec::Vec<u32>,
}

fn step(p: &mut i32, t: i32, k: i32) {
    let d = (t - *p) * k / 100;
    *p += if d == 0 && t != *p { (t - *p).signum() } else { d };
}

/// How often the eyes glance up at what needs somebody.
const GLANCE_EVERY: u64 = 180_000;
/// How much of each side a border may have (`RING_SIDE` in ui.rs).
const SIDE: i32 = 28;

impl Face {
    pub fn new(seed: u32) -> Self {
        let mut pose = POSE_NEUTRAL;
        pose.eh = 0; // eyes open from nothing at start-up
        pose.sag = 0;
        pose.mw = 0;
        Face {
            mood: Mood::Neutral,
            pose,
            mood_until: 0,
            touching: false,
            press_start: 0,
            last_touch: 0,
            last_now: 0,
            gx: 0,
            gy: 0,
            tgx: 0,
            tgy: 0,
            next_look: 4000,
            next_blink: 1800,
            blink_start: None,
            double_blink: false,
            next_event: 14000,
            rng: seed | 1,
            shake: 0,
            last_motion: 0,
            last_peak: 0,
            tx: 0.0,
            ty: 0.0,
            tvx: 0.0,
            tvy: 0.0,
            base_x: 0.0,
            base_y: 0.0,
            tilt_init: false,
            fast_x: 0.0,
            fast_y: 0.0,
            last_tilt: 0,
            wx: 0,
            wy: 0,
            twx: 0,
            twy: 0,
            hgx: 0,
            hgy: 0,
            jx: 0,
            jy: 0,
            next_drift: 3000,
            next_sacc: 1000,
            script: &[],
            script_i: 0,
            script_t: 0,
            prev_ext: [(W, 0); NSTRIPS],
            prev_hash: [0; NSTRIPS],
            unhashed: 0,
            prev_band: (0, 0),
            fx: 240 * 16,
            fy: 240 * 16,
            theme: Theme::Flow,
            last_gyro: 0,
            gyaw: 0,
            gpitch: 0,
            fl_lx: 0.0,
            fl_rx: 0.0,
            fl_y: 0.0,
            listen: -1,
            thinking: false,
            look: None,
            play: None,
            mo: Motion::new(),
            mo_t: 0,
            tip: (0.0, 0.0),
            mo_extra: [[0.0, 0.0, 1.0, 1.0, 0.0]; 2],
            shown: None,
            sides: [const { motion::Sides::new() }; 2],
            moved: false,
            corner: false,
            aside: 0,
            drowsy: 0,
            calm: false,
            quiet: false,
            nap_ends: 0,
            last_event: 0,
            idle: Idle::default(),
            more: 0,
            shut: 0,
            drawn: 0,
            yawn: 0,
            yawned: false,
            sky: (0, 0, 0),
            party: None,
            news: None,
            knock: None,
            knock_cut: false,
            post: None,
            net: None,
            post_new: false,
            post_bare: 0.0,
            post_card: (0, 0),
            scene: upgrade::Scene::new(),
            treat: None,
            room: true,
            show: None,
            picture: shows::Picture::new(),
            paper: true,
            pieces: [Piece { at: [(0.0, 0.0); 4], col: 0 }; CONFETTI],
            shake_off: 0,
            top_reserved: 0,
            bottom_reserved: 0,
            peek: None,
            glance: None,
            brushed: 0,
            force_full: false,
            eye_tint: None,
            own: Default::default(),
            own_shown: None,
            upright: false,
            bytes_sent: 0,
            strip: alloc::vec![0; ROW_BYTES * STRIP_ROWS / 4],
        }
    }

    /// While you talk to it: wide, attentive eyes that look up a little and swell with your voice.
    /// `level` is the microphone level, 0..1000.
    pub fn listening(&mut self, on: bool, level: u16) {
        if !on {
            self.listen = -1;
            return;
        }
        let l = level.min(1000) as i32;
        // rise fast, fall slowly, so the eyes pulse with syllables instead of flickering
        self.listen = if self.listen < 0 { l } else if l > self.listen { (self.listen + l) / 2 } else { self.listen - (self.listen - l) / 6 };
    }

    /// While waiting for Claude: the eyes glance up and about as if thinking it over.
    pub fn thinking(&mut self, on: bool) {
        self.thinking = on;
    }

    fn rand(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    /// Show a mood for `ms` milliseconds (used by the PC bridge later: thinking, error ...).
    /// Someone is here: no falling asleep for now (the desktop version's conversation box).
    #[allow(dead_code)]
    pub fn stay_awake(&mut self, now: u64) {
        self.last_touch = now;
    }

    /// Someone is here, or it has slept enough: if it was asleep the eyes open and it looks round the room.
    pub fn wake_up(&mut self, now: u64) {
        (self.drowsy, self.yawned, self.last_touch) = (0, false, now);
        if self.mood == Mood::Sleepy {
            self.mood = Mood::Neutral;
            (self.script, self.script_i, self.script_t) = (SCAN, 0, now + 700);
            self.next_event = self.next_event.max(now + self.idle.gap().0.min(25_000));
        }
    }

    /// A length of time in an idle animation, at the speed chosen.
    fn paced(&self, ms: u64) -> u64 {
        ms * 100 / self.idle.pace.max(1) as u64
    }

    /// Idle animation number `n`: 0 to 9 in the order of the app's list, and 11 to 13 (`Idle::TREATS`).
    fn do_idle(&mut self, n: u32, now: u64) {
        match n {
            0 => self.react(Mood::Laugh, now, self.paced(1500)),
            1 => self.react(Mood::Curious, now, self.paced(2400)),
            2 => self.react(Mood::Wink, now, self.paced(900)),
            3 => self.react(Mood::Yawn, now, self.paced(YAWN_MS)),
            4 => self.react(Mood::Happy, now, self.paced(1800)),
            5..=9 => {
                self.script = [SCAN, DOUBLE_TAKE, THINK, NOPE, YEP][n as usize - 5];
                self.script_i = 0;
                self.script_t = now + self.paced(self.script[0].t as u64);
            }
            n if Idle::TREATS.contains(&n) => self.treat = Some(((n - Idle::TREATS.start) as u8 + 1, now, self.last_touch)),
            _ => {}
        }
    }

    /// Asked for from the app, to see what it looks like: straight away, awake or not.
    pub fn show_idle(&mut self, n: u32, now: u64) {
        self.end_treat(now);
        self.wake_up(now);
        self.react(Mood::Neutral, now, 0);
        self.do_idle(n, now);
        self.next_event = self.next_event.max(now + 8000);
    }

    /// How often it does something by itself, and what: as chosen in the app.
    pub fn set_idle(&mut self, idle: Idle, now: u64) {
        if idle != self.idle {
            (self.idle, self.more) = (idle, 0);
            self.next_event = self.next_event.min(now + idle.gap().0); // (it was waiting for the old time)
        }
    }

    /// How long the coming in lasts when it's only for fun (ms).
    const TREAT_MS: u64 = 7500;
    /// It levels up, hatches or powers up just for fun: what goes with an update isn't shown, and anything else that
    /// wants the face ends it.
    fn treating(&mut self, now: u64) {
        let Some((style, at, _)) = self.treat else { return };
        let t = now.saturating_sub(at);
        let busy = self.listen >= 0 || self.thinking || self.touching || self.corner || self.party.is_some() || self.knock.is_some() || self.show.is_some() || !self.room;
        if busy || t > Self::TREAT_MS && self.news.is_none() && (!self.scene.is_coming() || t > Self::TREAT_MS + 3000) {
            return self.end_treat(now);
        }
        if t <= Self::TREAT_MS {
            // (in fits and starts, as an update comes in)
            let k = t as f32 / Self::TREAT_MS as f32;
            let pct = (112.0 * (k + 0.05 * upgrade::wobble(k * 3.0))) as i32;
            if !self.scene.is_coming() {
                self.attend(now);
                self.scene.plain = true;
            }
            self.scene.coming(now, style, Some(pct.clamp(0, 100) as u8));
        } else if self.scene.is_coming() {
            self.scene.done(style, [0; 3]);
            self.news = Some(now);
        }
    }
    /// Enough of that. (It didn't have company meanwhile, so it's as sleepy as it was.)
    pub fn end_treat(&mut self, now: u64) {
        let Some((_, _, last)) = self.treat.take() else { return };
        self.scene.coming(now, 0, None);
        (self.scene.plain, self.news) = (false, None);
        if !self.touching {
            self.last_touch = self.last_touch.min(last);
        }
        self.next_event = now + self.idle.gap().0;
        if matches!(self.mood, Mood::Happy | Mood::Wow | Mood::Angry) {
            self.mood = Mood::Neutral;
        }
    }

    /// One of the idle animations that are on, and not the one it did last if there's another. The big ones come less often.
    fn pick_event(&mut self) -> Option<u32> {
        let (idle, last, room) = (self.idle, self.last_event, self.room);
        let big = self.rand() % 3 == 0 || !(0..Idle::NAPS).any(|n| idle.is_on(n));
        let all = move || (0..Idle::TREATS.end).filter(move |n| Idle::is_face(*n) && (big && room || *n < Idle::NAPS));
        let on = move |n: &u32| idle.is_on(*n) && *n != last;
        match all().filter(on).count() as u32 {
            0 => idle.is_on(last).then_some(last),
            n => {
                let k = self.rand() % n;
                all().filter(on).nth(k as usize)
            }
        }
    }

    /// Is there weather on the face now? Not while it's listening, thinking or asleep.
    fn sky_on(&self, now: u64) -> bool {
        now < self.sky.2 && self.listen < 0 && !self.thinking && !self.corner && self.drowsy == 0 && self.mood != Mood::Sleepy
    }
    /// Something long has finished: it squashes down, trembles with excitement, and bursts up as the
    /// confetti pops. Not while it's listening or thinking.
    pub fn party(&mut self, now: u64) -> bool {
        if self.listen >= 0 || self.thinking || self.show.is_some() {
            return false;
        }
        self.party = Some(now);
        (self.sky.2, self.drowsy, self.yawn, self.shake_off, self.last_touch) = (0, 0, 0, 0, now);
        self.script = &[];
        self.blink_start = None;
        true
    }

    /// It has new firmware, and it's rather pleased. `style`: how it shows it (1 levels up, 2 hatches, 3 powers up; 0,
    /// not chosen, is 1).
    pub fn updated(&mut self, now: u64, version: [u8; 3], style: u8) -> bool {
        if self.listen >= 0 || self.thinking || self.show.is_some() {
            return false;
        }
        self.end_treat(now);
        self.scene.done(style, version);
        (self.news, self.party) = (Some(now), None);
        self.attend(now);
        true
    }
    pub fn showing_off(&self) -> bool {
        self.news.is_some() || self.show.is_some() || self.post.is_some() || self.treat.is_some() || self.net.is_some()
    }
    /// No Internet: play film `film` (1 to 5) at `speed` per cent, or only its end, now that it's `back`. False: something
    /// else has the face.
    pub fn play_net(&mut self, now: u64, film: u8, speed: u8, back: bool) -> bool {
        if self.listen >= 0 || self.thinking || self.show.is_some() || self.is_coming() || self.corner || self.post.is_some() || self.knock.is_some() || film == 0 {
            return false;
        }
        self.end_treat(now);
        (self.news, self.party) = (None, None);
        self.attend(now);
        self.net = Some(alloc::boxed::Box::new(nonet::Show::new(film, speed, back, now)));
        true
    }
    pub fn net(&mut self) -> Option<&mut nonet::Show> {
        self.net.as_deref_mut()
    }
    #[allow(dead_code)]
    pub fn net_on(&self) -> bool {
        self.net.is_some()
    }
    /// Something else is wanted there: the usual face, at once.
    pub fn stop_net(&mut self, now: u64) {
        if self.net.take().is_some() {
            (self.mood, self.next_event) = (Mood::Neutral, now + 6000);
        }
    }
    /// A sound of it that's due now (`fanfare::post`), and how fast it goes.
    pub fn net_sound(&mut self) -> Option<(u8, u8)> {
        let n = self.net.as_mut()?;
        n.sound().map(|s| (s, n.pace()))
    }
    /// Message Animations: play this one. False: it's busy with something that comes first.
    pub fn play_post(&mut self, p: post::Post, now: u64) -> bool {
        if self.listen >= 0 || self.thinking || self.show.is_some() || self.is_coming() || self.corner {
            return false;
        }
        // (one that's only for fun gives way)
        self.end_treat(now);
        (self.news, self.party, self.post_new) = (None, None, true);
        self.stop_knock(now);
        self.attend(now);
        self.post = Some(alloc::boxed::Box::new(p));
        true
    }
    pub fn post(&mut self) -> Option<&mut post::Post> {
        self.post.as_deref_mut()
    }
    pub fn posting(&self) -> Option<&post::Post> {
        self.post.as_deref()
    }
    pub fn stop_post(&mut self) {
        self.post = None;
    }
    /// A sound that's due now (`fanfare::post`), and how fast it goes.
    pub fn post_sound(&mut self) -> Option<(u8, u8)> {
        let p = self.post.as_mut()?;
        if let Some(s) = p.own_sound() {
            return Some((s, p.pace()));
        }
        core::mem::take(&mut self.post_new).then(|| p.sound().map(|s| (s, p.pace()))).flatten()
    }
    /// It's coming on, or going off: play that (see shows.rs). It has the screen to itself, whatever it was up to.
    pub fn enter(&mut self, show: shows::Show) {
        (self.news, self.party, self.knock) = (None, None, None);
        self.attend(show.at);
        self.stop_moving(show.at);
        self.show = Some(show);
    }
    /// The one that's playing.
    pub fn show(&self) -> Option<&shows::Show> {
        self.show.as_ref()
    }
    /// Enough of that: the usual face, looking straight ahead.
    pub fn end_show(&mut self, now: u64) {
        if self.show.take().is_none() {
            return;
        }
        self.stop_moving(now);
        self.shown = None;
        if self.theme != Theme::Flow {
            // it has been eyes alone: the rest of the face grows in
            (self.pose.pupil, self.pose.mw, self.pose.bv, self.pose.sag) = (0, 0, 0, 0);
        }
    }
    /// An update is coming in, this much of it so far (or it's over: None). It has the whole screen to itself.
    #[allow(dead_code)]
    pub fn coming(&mut self, now: u64, style: u8, pct: Option<u8>) {
        if self.treat.is_some() {
            if pct.is_none() {
                return; // (that isn't what's coming in)
            }
            self.end_treat(now);
        }
        if pct.is_some() && !self.scene.is_coming() {
            self.end_show(now);
            (self.news, self.party, self.knock, self.listen, self.thinking) = (None, None, None, -1, false);
            self.attend(now);
        }
        self.scene.coming(now, style, pct);
    }
    /// Several Companions show an update together: what goes with all of them (the bar, the words, the pieces) isn't in
    /// each one's own picture.
    #[allow(dead_code)]
    pub fn share(&mut self, on: bool) {
        self.scene.shared = on;
    }
    /// With nothing about an update in it.
    #[allow(dead_code)]
    pub fn plain(&mut self, on: bool) {
        self.scene.plain = on;
    }
    /// Without the box of words, and where that would be.
    #[allow(dead_code)]
    pub fn wordless(&mut self, on: bool) {
        self.scene.wordless = on;
    }
    #[allow(dead_code)]
    pub fn words_at(&self) -> Option<(f32, f32, f32, f32)> {
        self.scene.words_at()
    }
    #[allow(dead_code)]
    pub fn is_coming(&self) -> bool {
        self.scene.is_coming() && self.treat.is_none()
    }
    /// A sound that's due while an update comes in (in `lead` ms, if that can be known): one of `fanfare::coming`'s.
    #[allow(dead_code)]
    pub fn coming_sound(&mut self, now: u64, lead: u64) -> Option<u8> {
        if self.treat.is_some() { None } else { self.scene.sound(now, lead) }
    }
    /// For the words of an update: what the bot's called, and which version it had (zeros if that isn't known).
    pub fn about(&mut self, name: &str, was: [u8; 3]) {
        self.scene.about(name, was);
    }
    /// Whatever it was up to, it's awake and looking straight ahead.
    fn attend(&mut self, now: u64) {
        (self.sky.2, self.drowsy, self.yawn, self.shake_off, self.last_touch) = (0, 0, 0, 0, now);
        self.script = &[];
        self.blink_start = None;
    }
    pub fn partying(&self) -> bool {
        self.party.is_some()
    }

    /// A task is coming up, or it's due (`hard`): it knocks on the glass, then moves up for the words (see `knock_words`).
    pub fn knock(&mut self, now: u64, hard: bool) -> bool {
        if self.listen >= 0 || self.thinking || self.show.is_some() {
            return false;
        }
        let end = now + (knock::words(hard).1 + knock::READ_MS) as u64;
        (self.knock, self.knock_cut, self.party, self.news) = (Some((now, hard, end)), false, None, None);
        (self.sky.2, self.drowsy, self.yawn, self.shake_off, self.last_touch) = (0, 0, 0, 0, now);
        self.script = &[];
        self.blink_start = None;
        true
    }
    pub fn knocking(&self) -> bool {
        self.knock.is_some()
    }
    /// Something else needs the face. It knocks again later if the words weren't there for two seconds.
    pub fn stop_knock(&mut self, now: u64) {
        if let Some((at, hard, _)) = self.knock.take() {
            self.knock_cut = now < at + (knock::words(hard).1 + 2000) as u64;
        }
    }
    /// It was cut short (asked once).
    pub fn knock_missed(&mut self) -> bool {
        core::mem::take(&mut self.knock_cut)
    }
    /// How far the words under the eyes have come up, 1..=100, while there are any.
    pub fn knock_words(&self, now: u64) -> Option<i32> {
        let (at, hard, end) = self.knock?;
        let since = now.checked_sub(at + knock::words(hard).1 as u64)?;
        let left = end.checked_sub(now)?;
        Some((since.min(left) as i32 * 100 / 250).clamp(1, 100))
    }
    /// How far the Windows Companion's window has jumped, as a part of its size, and its turn, while it's knocking.
    #[allow(dead_code)]
    pub fn jolt(&self, now: u64) -> Option<(f32, f32)> {
        let (at, hard, _) = self.knock?;
        let t = now.saturating_sub(at) as i32;
        let l = knock::taps(hard);
        if t < l[0].at || t >= l[l.len() - 1].at + 300 {
            return None;
        }
        let (mut y, mut turn) = (0.0, 0.0);
        for p in l {
            let d = t - p.at;
            if (0..300).contains(&d) {
                let left = p.hard * (1.0 - d as f32 / 300.0);
                // 40 and 38 radians a second
                y -= 0.028 * left * sin1024(d * 1024 / 157) as f32 / 1024.0;
                turn += if p.side == 0 { 0.4 } else { p.side as f32 } * 0.05 * left * cos1024(d * 1024 / 165) as f32 / 1024.0;
            }
        }
        Some((y, turn))
    }

    /// Rain, snow, thunder or heat for a moment, and what it makes of it. Nothing if it's busy or asleep.
    pub fn weather(&mut self, kind: u8, now: u64, ms: u64) {
        self.sky = (kind, now, now + ms);
        if !self.sky_on(now) {
            self.sky.2 = 0;
            return;
        }
        self.react(match kind { 4 => Mood::Love, 5 => Mood::Wow, 0 => Mood::Happy, _ => Mood::Sad }, now, ms.min(3500));
    }

    /// Take over from an animation of the eyes: look straight ahead, blink now (twice, if asked), and only a while later
    /// start glancing about again.
    pub fn settle(&mut self, now: u64, twice: bool) {
        self.stop_moving(now);
        (self.blink_start, self.double_blink) = (Some(now), twice);
    }
    /// The pose of a mood, with the eyes' lean taken out if they're to stand straight.
    fn target(&self, m: Mood) -> Pose {
        let mut p = target_pose(m, self.theme);
        if self.upright && self.theme == Theme::Flow {
            (p.rl, p.rr) = match m {
                Mood::Neutral | Mood::Yawn | Mood::Sleepy | Mood::Wink => (0, 0),
                Mood::Curious => (0, 10),
                _ => (p.rl, p.rr),
            };
        }
        p
    }
    /// Awake, open-eyed and looking straight ahead, there and then, and for a while yet.
    fn stop_moving(&mut self, now: u64) {
        const CALM: u64 = 1400;
        self.end_treat(now);
        self.mood = Mood::Neutral;
        self.pose = self.target(Mood::Neutral);
        self.script = &[];
        (self.gx, self.gy, self.tgx, self.tgy, self.hgx, self.hgy) = (0, 0, 0, 0, 0, 0);
        (self.wx, self.wy, self.twx, self.twy, self.jx, self.jy) = (0, 0, 0, 0, 0, 0);
        (self.tx, self.ty, self.tvx, self.tvy, self.gyaw, self.gpitch) = (0.0, 0.0, 0.0, 0.0, 0, 0);
        self.tip = (0.0, 0.0);
        self.mo.restart();
        (self.shut, self.drowsy, self.shake_off, self.last_touch) = (0, 0, 0, now);
        self.blink_start = None;
        (self.next_look, self.next_drift, self.next_sacc) = (now + CALM, now + CALM, now + CALM);
        self.next_blink = self.next_blink.max(now + 2 * CALM);
        self.next_event = self.next_event.max(now + 8000);
    }

    pub fn react(&mut self, mood: Mood, now: u64, ms: u64) {
        self.end_treat(now);
        self.mood = mood;
        self.mood_until = now + ms;
        // (or a routine it was in the middle of would put its own mood back)
        self.script = &[];
    }

    /// Feed the accelerometer / gyro: `dev_mg` is how hard the device is being moved (milli-g; a
    /// still device is near 0). It goes dizzy only after about 2 seconds of consistent hard shaking:
    /// bumps, a short shake, or pauses in the shaking start the count again.
    pub fn motion(&mut self, now: u64, dev_mg: i32) {
        let dt = now.saturating_sub(self.last_motion).clamp(1, 100) as i32;
        self.last_motion = now;
        if dev_mg >= SHAKE_PEAK_MG {
            self.last_peak = now.max(1);
        }
        let since = now.saturating_sub(self.last_peak);
        let active = self.last_peak != 0 && since < 300; // a real shake has a hard jolt every few tenths of a second
        if active {
            self.shake = (self.shake + dt).min(4000);
        } else if since > 400 {
            self.shake = 0; // the shaking stopped: start again
        }
        if self.mood != Mood::Dizzy && self.shake >= SHAKE_HOLD_MS {
            self.end_treat(now);
            self.mood = Mood::Dizzy;
            self.script = &[];
            self.script = &[];
            self.mood_until = now + 2500;
            self.last_touch = now; // shaking counts as attention, so no falling asleep straight after
            self.next_event = now + 9000;
        } else if self.mood == Mood::Dizzy && active {
            self.mood_until = now + 2000;
        }
    }

    /// Call after something else has drawn on the screen and it was cleared to black:
    /// the next frame then redraws the face from scratch.
    pub fn screen_cleared(&mut self) {
        self.prev_ext = [(W, 0); NSTRIPS];
        self.prev_hash = [0; NSTRIPS];
        self.unhashed = 0;
        self.prev_band = (0, NSTRIPS);
        self.own_shown = None;
    }

    /// Something else was on the whole of the screen: all of it has to be drawn over, without a black moment first.
    #[allow(dead_code)]
    pub fn screen_taken(&mut self) {
        self.screen_cleared();
        (self.prev_ext, self.post_card) = ([(0, W); NSTRIPS], (0, 0));
    }

    /// The eye colour: the app's choice, or the face style's own.
    fn eye(&self) -> u16 {
        self.eye_tint.unwrap_or(PALETTES[self.theme as usize].eye)
    }

    /// Where the left eye is across the screen, (the desktop version's tests).
    #[cfg(test)]
    pub fn eye_x(&self) -> f32 {
        self.mo.at(0).0
    }
    /// Take a face of the user's own (None: back to the eyes). `play`: show each of its moods once.
    pub fn set_own(&mut self, face: Option<pixface::PixFace>, play: bool, now: u64) {
        if play {
            self.wake_up(now);
        }
        self.own.set(face, play, now);
        self.own_shown = None;
        self.shown = None;
    }
    /// Put the user's own face where the eyes would be: it goes where they go, a little less far. Starting up, shutting down
    /// and updates keep the eyes, which those are drawn with.
    fn put_own(&mut self, lay: &mut Layout, now: u64) {
        if self.own.face.is_none() || lay.show.is_some() || lay.news.is_some() {
            return;
        }
        let want = match self.mood {
            _ if self.listen >= 0 => pixface::LISTENING,
            _ if self.thinking => pixface::THINKING,
            _ if self.own.talking => pixface::TALKING,
            _ if self.party.is_some() => pixface::HAPPY,
            Mood::Sleepy => pixface::SLEEPING,
            Mood::Happy | Mood::Laugh | Mood::Love | Mood::Wink => pixface::HAPPY,
            _ => pixface::IDLE,
        };
        let marks = lay.marks.iter().any(|m| m.3 != 0);
        let given = self.own.face.as_ref().is_some_and(|f| f.has(want));
        // where the eyes are when they look straight ahead
        let rest = if PALETTES[self.theme as usize].flow { HEAD_CY + 236 * sin1024(-48) / 1024 } else { HEAD_CY + HEAD_R * sin1024(EYE_PITCH) / 1024 };
        let aside = if self.corner { self.aside / 16 } else { 0 };
        let by = |v: i32| (v * 6 / 10).clamp(-34, 34);
        let (mut x, y) = (by((lay.lcx + lay.rcx) / 2 + aside - 240), by(lay.ecy - rest));
        let room = if self.corner {
            // only the middle of the picture shows there
            let marks = marks && !given;
            x -= if marks { aside } else { 0 };
            (240, 232, if marks { 240 } else { 272 })
        } else {
            // always clear of the status bar, so it doesn't change size when that comes and goes
            let (top, bottom) = (self.top_reserved.max(64), H - self.bottom_reserved);
            (240, (top + bottom) / 2, (bottom - top).max(96))
        };
        let press = self.knock.map_or(1.0, |(at, hard, _)| {
            let t = now.saturating_sub(at) as i32;
            1.0 + 0.12 * knock::near(hard, false, t).max(knock::near(hard, true, t))
        });
        // (a message has them moved further than that: as far as that says)
        let far = self.post.as_ref().map_or((0, 0), |p| ((p.eyes.x * postpen::U) as i32, (p.eyes.y * postpen::U) as i32));
        let y = if far.1 != 0 { by(lay.ecy - far.1 - rest) } else { y };
        x = if far.0 != 0 { by((lay.lcx + lay.rcx) / 2 - far.0 - 240) } else { x };
        lay.own = self.own.at(now, want, self.blink_start.map(|t| now.saturating_sub(t)), (x, y), room, press);
        if let Some(own) = &mut lay.own {
            (own.x, own.y) = (own.x + far.0, own.y + far.1);
        }
        if let Some(own) = lay.own {
            if own.given {
                lay.marks = [(0, 0, 0, 0, 0); 3];
            }
            // nothing of the eyes is left
            (lay.soft, lay.sp_on, lay.drop, lay.dream, self.shown, self.moved) = (None, false, (0, 0, 0), (0, 0, 0), None, false);
        }
    }
    pub fn set_theme(&mut self, t: Theme) {
        self.theme = t;
        self.mo.restart();
    }

    /// Feed the gyro: how fast the device is turning about the screen's vertical axis (`yaw_dps`,
    /// like turning a steering wheel flat on a table) and about its horizontal axis (`pitch_dps`,
    /// tipping the top edge away). The face lags behind the turn a little and catches up.
    pub fn gyro(&mut self, now: u64, yaw_dps: i32, pitch_dps: i32) {
        let dt = now.saturating_sub(self.last_gyro).clamp(1, 100) as i32;
        self.last_gyro = now;
        let k = (dt * 100 / 110).clamp(5, 100);
        // ignore the sensor's idle noise, and only react to real turning
        let dead = |r: i32| if r > 15 { r - 15 } else if r < -15 { r + 15 } else { 0 };
        step(&mut self.gyaw, dead(yaw_dps).clamp(-500, 500), k);
        step(&mut self.gpitch, dead(pitch_dps).clamp(-500, 500), k);
    }

    /// Feed the device's sideways pull in milli-g, in screen directions: `sx` > 0 when
    /// things inside would slide towards the right edge, `sy` > 0 towards the bottom edge
    /// (that is, gravity or movement pulls that way). The resting orientation is learned
    /// and slowly forgotten, so a bot standing upright starts out centred; tilting or
    /// moving it makes the face swing like something hung inside the case.
    pub fn tilt(&mut self, now: u64, sx: i32, sy: i32) {
        let dt = (now.saturating_sub(self.last_tilt).clamp(1, 50) as f32) / 1000.0;
        self.last_tilt = now;
        let (ax, ay) = (sx as f32 / 1000.0, sy as f32 / 1000.0);
        if !self.tilt_init {
            self.tilt_init = true;
            self.base_x = ax;
            self.base_y = ay;
            self.fast_x = ax;
            self.fast_y = ay;
        }
        // the resting reading drifts towards the current one over a few seconds
        let k = dt / 5.0;
        self.base_x += (ax - self.base_x) * k;
        self.base_y += (ay - self.base_y) * k;
        let mut tgx = (ax - self.base_x) / 0.80;
        let mut tgy = (ay - self.base_y) / 0.80;
        let flow = PALETTES[self.theme as usize].flow;
        if flow {
            // pushing the device sideways or back and forth: the eyes lag behind it like something loose inside,
            // so they swing the opposite way (a small dead zone keeps hand tremor out)
            let kf = dt / 0.30;
            self.fast_x += (ax - self.fast_x) * kf;
            self.fast_y += (ay - self.fast_y) * kf;
            let dz = 0.05f32;
            tgx += (ax - self.fast_x - (ax - self.fast_x).clamp(-dz, dz)) / 0.18;
            tgy += (ay - self.fast_y - (ay - self.fast_y).clamp(-dz, dz)) / 0.18;
        }
        let tgx = tgx.clamp(-1.5, 1.5);
        let tgy = tgy.clamp(-1.5, 1.5);
        self.tip = (tgx, tgy);
        // damped spring: about 2.4 swings a second; flow uses nearly critical damping so there is no wobble
        let (w, z) = if flow { (13.0f32, 0.90f32) } else { (13.0f32, 0.50f32) };
        self.tvx += (w * w * (tgx - self.tx) - 2.0 * z * w * self.tvx) * dt;
        self.tvy += (w * w * (tgy - self.ty) - 2.0 * z * w * self.tvy) * dt;
        self.tx = (self.tx + self.tvx * dt).clamp(-2.0, 2.0);
        self.ty = (self.ty + self.tvy * dt).clamp(-2.0, 2.0);
    }

    /// Advance the animation and draw one full frame. `touch` is the finger position
    /// while pressed, None otherwise.
    pub fn frame<C: Canvas>(&mut self, c: &mut C, now: u64, touch: Option<(u16, u16)>) {
        self.frame_with(c, now, touch, None);
    }
    /// The same, with a card that may come up over it (Message Animations): its picture, as the screen takes it, and a
    /// number that's another one when that has changed.
    pub fn frame_with<C: Canvas>(&mut self, c: &mut C, now: u64, touch: Option<(u16, u16)>, card: Option<(&[u8], u32)>) {
        self.update(now, touch);
        // asleep it only breathes, and the sheep are a slow old game: 20 and 30 pictures a second are plenty, and
        // leave the chip to rest
        // (the bubbles coming and going are drawn every time, so they're smooth)
        let t = now.saturating_sub(self.drowsy + YAWN_MS);
        let bubbles = self.drowsy != 0 && (t < DREAM_IN_MS || (DREAM_MS - DREAM_OUT_MS..DREAM_MS).contains(&t));
        // (pixel art, and the whole screen of it: 25 a second look the same)
        let every = if self.net.is_some() && !self.force_full {
            40
        } else if self.mood != Mood::Sleepy || self.force_full || touch.is_some() || bubbles {
            0
        } else if self.shut > 900 && self.drowsy == 0 {
            50
        } else {
            33
        };
        if every > 0 && now.saturating_sub(self.drawn) < every {
            return;
        }
        self.drawn = now;
        // (here and not further in, where there's less of the stack left)
        if let Some(n) = &mut self.net {
            n.paint(now);
        }
        self.render(c, now, card);
    }

    pub fn update(&mut self, now: u64, touch: Option<(u16, u16)>) {
        let dt = now.saturating_sub(self.last_now).clamp(1, 200) as i32;
        self.last_now = now;

        // ---- touch ----
        let dizzy = self.mood == Mood::Dizzy; // shaking wins over touching: a hand holding the device touches the glass
        match touch {
            Some((x, y)) => {
                let (x, y) = (x as i32, y as i32);
                if !self.touching {
                    self.touching = true;
                    self.press_start = now;
                    self.fx = x * 16;
                    self.fy = y * 16;
                    if !dizzy {
                        // wake up and show pupils straight away so they can follow the finger
                        self.mood = Mood::Neutral;
                        self.script = &[];
                        self.blink_start = None;
                    }
                }
                self.last_touch = now;
                // smooth the finger position so the pupils glide instead of jumping with every noisy report
                let kf = (dt * 100 / 45).clamp(10, 100);
                step(&mut self.fx, x * 16, kf);
                step(&mut self.fy, y * 16, kf);
                let held = now - self.press_start;
                if held >= 250 && !dizzy {
                    self.mood = Mood::Wow;
                    self.mood_until = now + 400;
                }
                // full pupil travel when the finger is ~170 px sideways / ~130 px up or down from the eyes
                self.tgx = ((self.fx - 240 * 16) * 44 / (170 * 16)).clamp(-44, 44);
                self.tgy = ((self.fy - EYE_Y * 16) * 26 / (130 * 16)).clamp(-26, 26);
                // the whole face leans a little towards the finger
                self.twx = ((self.fx - 240 * 16) * 16 / (100 * 16)).clamp(-44, 44);
                self.twy = ((self.fy - 240 * 16) * 11 / (100 * 16)).clamp(-28, 28);
            }
            None => {
                // a finger only counts as lifted after a short gap: the touch chip skips reports while you drag
                if self.touching && now.saturating_sub(self.last_touch) >= 110 {
                    self.touching = false;
                    let held = self.last_touch.saturating_sub(self.press_start);
                    if !dizzy {
                        self.mood = Mood::Happy;
                        self.mood_until = now + if held < 400 { 2600 } else { 1800 };
                    }
                    self.tgx = 0;
                    self.tgy = 0;
                    self.twx = 0;
                    self.twy = 0;
                    self.next_event = now + 12000;
                }
            }
        }

        // ---- celebrating ----
        if self.listen >= 0 || self.thinking {
            self.party = None;
        }
        if let Some(t) = self.party.map(|p| now.saturating_sub(p)) {
            if t >= PARTY_MS {
                self.party = None;
                self.mood = Mood::Neutral;
            } else {
                // up after the confetti, then a good laugh, then pleased with itself
                let since = t as i64 - POP_MS as i64;
                self.mood = if since < -40 { Mood::Neutral } else if since < 350 { Mood::Wow } else if since < 2230 { Mood::Laugh } else { Mood::Happy };
                self.mood_until = now + 100;
                self.script = &[];
                (self.tgx, self.tgy, self.twx, self.twy) = (0, if (-40..630).contains(&since) { -20 } else { 0 }, 0, 0);
                (self.last_touch, self.next_event) = (now, now + 6000);
                self.next_blink = self.next_blink.max(now + 500);
                self.blink_start = None;
            }
        }

        // ---- knocking on the glass ----
        if self.listen >= 0 || self.thinking {
            self.stop_knock(now);
        }
        if let Some((at, hard, end)) = self.knock {
            let t = now.saturating_sub(at) as i32;
            let (up, read) = knock::words(hard);
            if now >= end {
                self.knock = None;
                self.mood = Mood::Neutral;
            } else {
                if touch.is_some() && t > read + 400 {
                    // read
                    self.knock = Some((at, hard, end.min(now + 250)));
                }
                // it frowns until you look up
                self.mood = if hard && t < up { Mood::Angry } else { Mood::Neutral };
                self.mood_until = now + 100;
                self.script = &[];
                // the gentle one glances aside and blinks before it dares
                (self.tgx, self.tgy, self.twx, self.twy) = (if !hard && (100..430).contains(&t) { -30 } else { 0 }, 0, 0, 0);
                (self.last_touch, self.next_event) = (now, now + 6000);
                if t < up {
                    self.blink_start = (!hard && (700..860).contains(&t)).then_some(at + 700);
                    self.next_blink = now + 900;
                }
            }
        }

        // ---- an update: coming in, or it's pleased about it ----
        self.treating(now);
        if self.listen >= 0 || self.thinking || self.party.is_some() {
            self.news = None;
        }
        // ---- the internet has gone, or it's back ----
        let taken = self.listen >= 0 || self.thinking || self.corner || self.scene.is_coming() || self.show.is_some() || self.party.is_some() || self.news.is_some() || self.knock.is_some() || self.post.is_some();
        if self.net.as_ref().is_some_and(|n| taken || n.over(now)) {
            self.net = None;
            self.mood = if taken { self.mood } else { Mood::Neutral };
            self.next_event = now + 6000;
        }
        if let Some(n) = &self.net {
            self.mood = if n.happy { Mood::Happy } else { Mood::Neutral };
            self.mood_until = now + 100;
            (self.script, self.blink_start) = (&[], None);
            (self.tgx, self.tgy, self.twx, self.twy) = (0, 0, 0, 0);
            (self.last_touch, self.next_event) = (now, now + 6000);
            self.next_blink = self.next_blink.max(now + 900);
        }
        let coming = self.scene.is_coming();
        if let Some(t) = if coming { Some(0) } else { self.news.map(|p| now.saturating_sub(p) as i32) } {
            if t >= upgrade::length(self.scene.style) {
                self.news = None;
                self.mood = Mood::Neutral;
            } else {
                self.mood = match self.scene.style {
                    _ if self.corner => Mood::Happy,
                    3 if coming || t < 6420 => Mood::Angry,
                    // (Flow's plain eyes are the wide ones: straight up)
                    _ if coming && self.theme != Theme::Flow => Mood::Neutral,
                    _ if coming => Mood::Wow,
                    // up it jumps, open-mouthed
                    1 if t < 350 && self.theme != Theme::Flow => Mood::Neutral,
                    1 if t < 2000 => Mood::Wow,
                    2 if t < fanfare::HATCH + if self.theme == Theme::Flow { 1700 } else { 1000 } => Mood::Wow,
                    2 if t < fanfare::HATCH + 1600 && self.theme != Theme::Flow => Mood::Neutral,
                    _ => Mood::Happy,
                };
                (self.tgx, self.tgy) = (0, 0);
                (self.twx, self.twy) = (0, 0);
                self.mood_until = now + 100;
                self.script = &[];
                (self.last_touch, self.next_event) = (now, now + 6000);
                self.next_blink = self.next_blink.max(now + 500);
                self.blink_start = None;
            }
        }

        // ---- something is being sent, or has come in ----
        if self.post.is_some() && (self.listen >= 0 || self.thinking || self.corner || coming || self.show.is_some() || self.party.is_some() || self.news.is_some() || self.knock.is_some()) {
            self.post = None;
        }
        if let Some(p) = &mut self.post {
            let u = postpen::U;
            let (l, r) = (self.mo.at(0), self.mo.at(1));
            let drift = (((l.0 + r.0) / 2.0) / u, ((l.1 + r.1) / 2.0 + 240.0 - post::MID.1 * u) / u);
            match p.step(now, drift) {
                Some(new) => {
                    self.post_new |= new;
                    self.mood = if p.eyes.glad { Mood::Happy } else { Mood::Neutral };
                    self.mood_until = now + 100;
                    (self.tgx, self.tgy, self.twx, self.twy, self.jx, self.jy) = (0, 0, 0, 0, 0, 0);
                    self.script = &[];
                    (self.last_touch, self.next_event) = (now, now + 6000);
                    // (while its words are being read it may blink)
                    if !(p.up() && p.lift == 0.0) {
                        self.next_blink = self.next_blink.max(now + 600);
                        self.blink_start = None;
                    }
                }
                None => {
                    self.post = None;
                    self.mood = Mood::Neutral;
                }
            }
        }
        let bare = (dt as f32 / 180.0).min(1.0);
        self.post_bare = if self.post.is_some() { (self.post_bare + bare).min(1.0) } else { (self.post_bare - bare).max(0.0) };

        // ---- starting up or shutting down: nothing else moves it ----
        if let Some(show) = self.show {
            let over = show.over(show.t(now));
            if over && show.again && !show.opening {
                // seen from the app: it comes straight back
                self.enter(shows::Show { opening: true, at: now, ..show });
            } else if (over && show.opening) || self.listen >= 0 || self.thinking || self.corner {
                self.end_show(now);
            } else {
                self.stop_moving(now);
                self.play = None;
            }
        }

        // ---- listening and thinking take over from everything else ----
        if self.listen >= 0 {
            self.mood = Mood::Wow;
            self.mood_until = now + 600;
            self.script = &[];
            self.blink_start = None;
            self.tgx = 0;
            self.tgy = -14;
            self.twx = 0;
            self.twy = -8;
            self.last_touch = now; // no dozing off mid-question
            self.next_event = now + 8000;
        } else if self.thinking && self.mood != Mood::Dizzy {
            if self.script.is_empty() {
                self.script = THINK;
                self.script_i = 0;
                self.script_t = now;
            }
            self.mood = Mood::Curious;
            self.mood_until = now + 600;
            self.last_touch = now;
            self.next_event = now + 8000;
        }

        // ---- mood expiry, sleep, random idle events ----
        // naps switched off: it never tires (on the battery the screen is soon off anyway)
        let no_naps = (self.quiet || !self.idle.is_on(Idle::NAPS)) && !self.calm;
        if no_naps && !self.touching {
            self.last_touch = now;
        }
        let up = SLEEP_AFTER_MS.max(self.idle.gap().0 + self.idle.gap().1 as u64 + 15_000);
        if !self.touching && self.mood != Mood::Neutral && (self.mood != Mood::Sleepy || no_naps) && now > self.mood_until {
            if self.mood == Mood::Dizzy {
                // it shakes its head, and blinks to make sure
                self.shake_off = now.max(1);
                self.next_blink = now + SHAKE_OFF_MS + 80;
                self.next_event = self.next_event.max(now + 6000);
            }
            self.mood = Mood::Neutral;
        }
        if now.saturating_sub(self.last_touch) <= up {
            (self.drowsy, self.nap_ends) = (0, 0);
            // getting tired: a yawn, a while before it drops off
            let quiet = now.saturating_sub(self.last_touch);
            if quiet < up - FIRST_YAWN_MS {
                self.yawned = false;
            } else if !self.yawned && self.mood == Mood::Neutral {
                self.yawned = true;
                self.script = &[];
                self.react(Mood::Yawn, now, YAWN_MS);
                self.next_event = now + 30_000; // nothing lively after that
            }
        } else if self.drowsy == 0 && matches!(self.mood, Mood::Neutral | Mood::Sleepy) {
            self.drowsy = now.max(1);
            self.script = &[];
            self.react(Mood::Yawn, now, YAWN_MS);
        } else if self.drowsy != 0 && self.mood == Mood::Neutral {
            self.mood = Mood::Sleepy;
            self.tgx = 0;
            self.tgy = 0;
            if self.nap_ends <= now {
                self.nap_ends = now + NAP_MS.0 + (self.rand() % NAP_MS.1) as u64;
            }
        } else if self.drowsy != 0 && self.mood == Mood::Sleepy && now >= self.nap_ends && !self.calm {
            self.wake_up(now); // slept enough
        }
        if self.play.is_some() {
            // the companion is busy playing or following the pointer: a rest after it
            self.next_event = self.next_event.max(now + self.idle.gap().0);
        }
        if self.mood == Mood::Neutral && !self.touching && self.script.is_empty() && self.play.is_none() && !self.calm && !self.quiet && now >= self.next_event {
            let n = self.pick_event();
            self.last_event = n.unwrap_or(self.last_event);
            if let Some(n) = n {
                self.do_idle(n, now); // (none: they're all off)
            }
            // more than one at a time: the next as soon as this one is over
            self.more = if self.more > 0 { self.more - 1 } else { self.idle.many.max(1) - 1 };
            let (least, extra) = if self.more > 0 { (4500, 1500) } else { self.idle.gap() };
            self.next_event = now + least + (self.rand() % extra.max(1)) as u64;
        }

        // ---- scripted quirks ----
        if !self.script.is_empty() && now >= self.script_t {
            let s = self.script[self.script_i];
            self.tgx = s.gx as i32;
            self.tgy = s.gy as i32;
            self.twx = s.wx as i32;
            self.twy = s.wy as i32;
            let m = match s.mood {
                1 => Some(Mood::Curious),
                2 => Some(Mood::Happy),
                3 => Some(Mood::Wow),
                4 => Some(Mood::Neutral),
                _ => None,
            };
            if let Some(m) = m {
                self.mood = m;
                self.mood_until = now + 1300;
            }
            self.script_i += 1;
            if self.script_i >= self.script.len() {
                self.script = &[];
                self.next_look = now + 3000;
            } else {
                self.script_t = now + self.paced(self.script[self.script_i].t as u64);
            }
        }

        // ---- idle: the eyes glance first, the head follows them a moment later ----
        let idle = !self.touching && self.script.is_empty() && matches!(self.mood, Mood::Neutral | Mood::Curious);
        if idle && now >= self.next_look {
            let (ogx, _) = (self.tgx, self.tgy);
            if self.tgx != 0 || self.tgy != 0 {
                self.tgx = 0;
                self.tgy = 0;
                self.next_look = now + 2500 + (self.rand() % 4500) as u64;
            } else {
                self.tgx = (self.rand() % 81) as i32 - 40;
                self.tgy = (self.rand() % 41) as i32 - 20;
                self.next_look = now + 1400 + (self.rand() % 1600) as u64;
            }
            // a big look often starts with a blink
            if (self.tgx - ogx).abs() > 50 && self.blink_start.is_none() && self.rand() % 3 == 0 {
                self.blink_start = Some(now);
            }
        }
        // the whole face drifts about the screen
        if idle && now >= self.next_drift {
            self.twx = (self.rand() % 73) as i32 - 36;
            self.twy = (self.rand() % 49) as i32 - 24;
            self.next_drift = now + 4500 + (self.rand() % 5500) as u64;
        }
        if !idle && !self.touching && self.script.is_empty() {
            self.twx = 0;
            self.twy = if self.mood == Mood::Sleepy { 16 } else { 0 };
        }
        // tiny eye flicks, like a real gaze that never sits perfectly still
        if now >= self.next_sacc {
            self.jx = (self.rand() % 7) as i32 - 3;
            self.jy = (self.rand() % 5) as i32 - 2;
            self.next_sacc = now + 350 + (self.rand() % 1100) as u64;
        }
        if self.mood == Mood::Sleepy {
            self.tgy = 12;
        }
        if self.mood == Mood::Dizzy {
            self.tgx = 0;
            self.tgy = 0;
            self.twx = 0;
            self.twy = 0;
        }

        // something to look at (the desktop version: what's being typed or written)
        if let Some((x, y)) = self.look.filter(|_| !self.touching && !matches!(self.mood, Mood::Dizzy)) {
            self.tgx = x;
            self.tgy = y;
            self.last_touch = now; // and no dozing off
        } else if let Some(at) = self.peek.filter(|_| !self.touching && !matches!(self.mood, Mood::Dizzy)) {
            let t = now.saturating_sub(at) % 7000;
            if t < 2600 {
                (self.tgx, self.tgy, self.next_event) = (if t < 1300 { -14 } else { 14 }, 26, now + 1500);
            } else if t < 2700 {
                (self.tgx, self.tgy) = (0, 0);
            }
            self.last_touch = now;
        } else if let Some(at) = self.glance.filter(|_| !self.touching && !matches!(self.mood, Mood::Dizzy | Mood::Sleepy)) {
            let t = now.saturating_sub(at) % GLANCE_EVERY;
            if (400..2200).contains(&t) {
                (self.tgx, self.tgy, self.next_event) = (0, -30, now + 1500);
            } else if (2200..2300).contains(&t) {
                (self.tgx, self.tgy) = (0, 0);
            }
        }

        // ---- blink ----
        let can_blink = matches!(self.mood, Mood::Neutral | Mood::Curious | Mood::Sad | Mood::Angry);
        if can_blink {
            match self.blink_start {
                // (not while the eyes are still opening out from a grin: they would vanish)
                None if now >= self.next_blink && self.pose.happy < 6 => self.blink_start = Some(now),
                Some(t0) if now - t0 >= 262 => {
                    if self.double_blink {
                        self.double_blink = false;
                        self.blink_start = Some(now);
                    } else {
                        self.blink_start = None;
                        self.double_blink = self.rand() % 6 == 0;
                        self.next_blink = now + 2200 + (self.rand() % 4200) as u64;
                    }
                }
                _ => {}
            }
        } else {
            self.blink_start = None;
        }

        // a yawn runs its course, unless something happens
        if self.mood == Mood::Yawn {
            if self.yawn == 0 {
                self.yawn = now.max(1);
                self.mood_until = self.mood_until.max(now + YAWN_MS);
            }
            (self.tgx, self.tgy, self.twx, self.twy) = (0, 0, 0, 0);
        } else {
            self.yawn = 0;
        }

        // ---- falling asleep: the lids come down a little with every sheep, then all the way ----
        let to = if self.drowsy != 0 && self.mood == Mood::Sleepy {
            let t = now.saturating_sub(self.drowsy + YAWN_MS);
            if t > DREAM_MS { 1000 } else { 330 + 190 * (t.saturating_sub(DREAM_IN_MS) / SHEEP_MS).min(2) as i32 }
        } else {
            0
        };
        let most = if to > self.shut { dt * 1000 / 1500 } else { dt * 1000 / 220 };
        self.shut += (to - self.shut).clamp(-most, most);

        // ---- smooth the pose toward the mood's target ----
        let mut t = self.target(self.mood);
        if self.drowsy != 0 && self.mood == Mood::Sleepy {
            (t.la, t.lb, t.ra, t.rb) = (0, 0, 0, 0); // those lids do it instead
        }
        let kd = if PALETTES[self.theme as usize].flow { 200 } else { 130 }; // flow morphs between moods more slowly
        let k = (dt * 100 / kd).clamp(6, 100);
        let p = &mut self.pose;
        step(&mut p.ew, t.ew, k);
        step(&mut p.eh, t.eh, k);
        step(&mut p.er, t.er, k);
        step(&mut p.lscale, t.lscale, k);
        step(&mut p.rscale, t.rscale, k);
        step(&mut p.la, t.la, k);
        step(&mut p.lb, t.lb, k);
        step(&mut p.ra, t.ra, k);
        step(&mut p.rb, t.rb, k);
        step(&mut p.happy, t.happy, k);
        step(&mut p.heart, t.heart, k);
        step(&mut p.sag, t.sag, k);
        step(&mut p.mw, t.mw, k);
        step(&mut p.mt, t.mt, k);
        step(&mut p.open_w, t.open_w, k);
        step(&mut p.open_h, t.open_h, k);
        step(&mut p.blush, t.blush, k);
        step(&mut p.pupil, t.pupil, k);
        step(&mut p.dizzy, t.dizzy, (k / 2).max(1));
        step(&mut p.bhl, t.bhl, k);
        step(&mut p.bhr, t.bhr, k);
        step(&mut p.bt, t.bt, k);
        step(&mut p.bv, t.bv, k);
        step(&mut p.rl, t.rl, k);
        step(&mut p.rr, t.rr, k);
        p.full = t.full;
        let kg = if self.touching { 70 } else { k.min(60) };
        let flick = !self.touching && matches!(self.mood, Mood::Neutral | Mood::Curious | Mood::Sad | Mood::Angry);
        let (jx, jy) = if flick { (self.jx, self.jy) } else { (0, 0) };
        step(&mut self.gx, (self.tgx + jx) * 16, kg);
        step(&mut self.gy, (self.tgy + jy) * 16, kg);
        // head turns slower than the eyes, body drifts slower still
        step(&mut self.hgx, self.tgx * 16, if self.touching { 30 } else { k.min(16) });
        step(&mut self.hgy, self.tgy * 16, if self.touching { 30 } else { k.min(16) });
        let kw = (dt * 100 / 500).clamp(1, 30);
        step(&mut self.wx, self.twx * 16, kw);
        step(&mut self.wy, self.twy * 16, kw);
    }

    /// Everything about this frame's picture: the pose and where each part goes.
    #[inline(always)]
    fn prepare(&mut self, now: u64) -> (Pose, Layout) {
        let mut pm = self.pose;
        if self.listen >= 0 {
            // the eyes swell a little with your voice (up to ~10% wider and ~16% taller)
            let l = self.listen;
            pm.ew += pm.ew * l * 10 / 100_000;
            pm.eh += pm.eh * l * 16 / 100_000;
        }
        let dz = pm.dizzy;
        let isflow = PALETTES[self.theme as usize].flow;

        // blink and breathing change the drawn eye height only
        let mut blink = 100;
        if let Some(t0) = self.blink_start {
            let t = (now - t0) as i32;
            blink = ((95 - t).abs() * 100 / 95).clamp(6, 100);
        }
        let breathe = if !isflow && (self.mood == Mood::Neutral || self.mood == Mood::Sleepy) {
            let ph = (now % 4000) as i32;
            let tri = if ph < 2000 { ph } else { 4000 - ph };
            (tri * 8 / 2000) - 4
        } else {
            0
        };
        let shake = if !isflow && self.mood == Mood::Laugh { if (now / 85) % 2 == 0 { -4 } else { 4 } } else { 0 };

        // ---- 3D head: yaw and pitch from where it is looking and from the tilt spring ----
        let tx = (self.tx * 100.0) as i32; // percent, about -200..200
        let ty = (self.ty * 100.0) as i32;
        let (tx, ty) = if isflow { (tx * FLOW_TILT_X, ty * FLOW_TILT_Y) } else { (tx, ty) };
        let sway = sin1024((now * 1024 / 1500) as i32) * 34 / 1024 * dz / 100; // dizzy head wobble
        // turning the device makes the head lag behind it (inertia), then catch up
        let calm = 100 - dz; // shaking has its own animation: no extra tilt or gyro swing on top
        let gg = if isflow { 1000 } else { 100 }; // flow: turning the device moves the eyes a lot more
        let (gsy, gsp) = if isflow { (FLOW_GYRO_YAW, FLOW_GYRO_PITCH) } else { (-1, -1) };
        let gcl = if isflow { 70 } else { 14 };
        let (gyaw, gpitch) = ((gsy * self.gyaw * 30 * gg / 120000 * calm / 100).clamp(-gcl, gcl), (gsp * self.gpitch * 20 * gg / 120000 * calm / 100).clamp(-gcl * 3 / 4, gcl * 3 / 4));
        let mv = if isflow { 38 } else { 100 }; // flow: small glances and wander
        let tg = if isflow { 190 } else { 100 }; // flow: tilting the device moves the eyes more
        let yaw = ((self.hgx * 70 / (44 * 16)) * mv / 100 + tx * 22 * tg / 10000 * calm / 100 + sway + gyaw).clamp(-if isflow { 100 } else { 80 }, if isflow { 100 } else { 80 });
        let pitch = ((self.hgy * 46 / (26 * 16)) * mv / 100 + ty * 18 * tg / 10000 * calm / 100 + gpitch).clamp(-if isflow { 66 } else { 54 }, if isflow { 66 } else { 54 });
        // body wander plus a slow float, a bounce when happy and a sway when in love
        let bounce = if !isflow && matches!(self.mood, Mood::Happy | Mood::Laugh) { -(sin1024((now * 1024 / 320) as i32).abs()) * 8 / 1024 } else { 0 };
        let lovesway = if !isflow && self.mood == Mood::Love { sin1024((now * 1024 / 1100) as i32) * 8 / 1024 } else { 0 };
        let roam = mv;
        let ox = (self.wx + 8).div_euclid(16) + if isflow { 0 } else { sin1024((now * 1024 / 2300) as i32) * 4 / 1024 } + lovesway;
        let ox = ox * roam / 100;
        let oy = (self.wy + 8).div_euclid(16) + if isflow { 0 } else { sin1024((now * 1024 / 1700) as i32) * 3 / 1024 } + bounce;
        let oy = oy * roam / 100;
        // parallax: things further inside the case shift more than ones near the glass
        let (parx, pary) = (((tx * 16 * tg / 10000 + gsy * self.gyaw * 10 * gg / 120000) * calm / 100).clamp(-if isflow { 44 } else { 26 }, if isflow { 44 } else { 26 }), ((ty * 12 * tg / 10000 + gsp * self.gpitch * 8 * gg / 120000) * calm / 100).clamp(-if isflow { 34 } else { 20 }, if isflow { 34 } else { 20 }));

        // flow: the eyes sit on a bigger sphere and are foreshortened harder, so turning the head reads as real depth
        let (hr, eyaw, ep) = if isflow { (236, 64, -48) } else { (HEAD_R, EYE_YAW, EYE_PITCH) };
        let (la, ra) = (-eyaw + yaw, eyaw + yaw);
        let c0 = cos1024(eyaw);
        let strength = if isflow { 160 } else { 100 };
        let lwp = (100 + (cos1024(la) * 100 / c0 - 100) * strength / 100).clamp(40, 175); // foreshortening of each eye
        let rwp = (100 + (cos1024(ra) * 100 / c0 - 100) * strength / 100).clamp(40, 175);
        let nr = if isflow { 60 } else { 70 };
        let near = |wp: i32| 100 + (wp - 100) * nr / 100; // nearer eye is also taller
        let vs = (100 + (cos1024(ep + pitch) * 100 / cos1024(ep) - 100) * strength / 100).clamp(if isflow { 66 } else { 80 }, if isflow { 128 } else { 115 });
        let base_h = pm.eh + breathe;
        let lay = Layout {
            lcx: 240 + hr * sin1024(la) / 1024 + parx + ox,
            rcx: 240 + hr * sin1024(ra) / 1024 + parx + ox,
            ecy: HEAD_CY + hr * sin1024(ep + pitch) / 1024 + shake + pary + oy,
            lw: pm.ew * lwp / 100,
            rw: pm.ew * rwp / 100,
            lh: (base_h * pm.lscale / 100 * blink / 100 * near(lwp) / 100 * vs / 100).max(0),
            rh: (base_h * pm.rscale / 100 * blink / 100 * near(rwp) / 100 * vs / 100).max(0),
            mcx: 240 + HEAD_R * 94 / 100 * sin1024(yaw) / 1024 + parx * 55 / 100 + ox,
            myb: HEAD_CY + HEAD_R * sin1024(MOUTH_PITCH + pitch) / 1024 + shake / 2 + pary * 55 / 100 + oy,
            msc: (cos1024(yaw) * 100 / 1024).clamp(55, 100),
            gaze: (0, 0, 0, 0),
            pdx: -parx * 50 / 100,
            pdy: -pary * 50 / 100,
            hdx: -parx * 55 / 100,
            hdy: -pary * 55 / 100,
            stars: [[(0, 0); 10]; 3],
            shx: (yaw * 10 / 72).clamp(-8, 8) - 2,
            shy: (pitch * 8 / 50).clamp(-6, 6) - 3,
            fdy: (0, 0),
            sp_on: false,
            sp_dot: SP_DOT,
            ecol: {
                let e = self.eye();
                if isflow {
                    let dim = |wp: i32| mix565(e, 0, ((100 - wp).max(0) * 55 / 100).min(38));
                    (dim(lwp), dim(rwp))
                } else {
                    (e, e)
                }
            },
            spiral: [[(0, 0); SP_N]; 2],
            marks: [(0, 0, 0, 0, 0); 3],
            shut: (0, 0),
            drop: (0, 0, 0),
            dream: (0, 0, 0),
            soft: None,
            paper: None,
            news: None,
            show: None,
            knock: None,
            own: None,
            post: None,
        };
        // dizzy: each pupil circles
        let ph = (now * 1024 / 650) as i32;
        // (gaze values are in 1/16 units here for smooth sub-pixel pupil motion)
        let lgx = self.gx + (cos1024(ph) * 44 * 16 / 1024 - self.gx) * dz / 100;
        let lgy = self.gy + (sin1024(ph) * 26 * 16 / 1024 - self.gy) * dz / 100;
        let rgx = self.gx + (cos1024(ph + 300) * 44 * 16 / 1024 - self.gx) * dz / 100;
        let rgy = self.gy + (sin1024(ph + 300) * 26 * 16 / 1024 - self.gy) * dz / 100;
        pm.sag += sin1024((now * 1024 / 900) as i32) * 26 / 1024 * dz / 100;
        pm.bt += sin1024((now * 1024 / 700) as i32) * 16 / 1024 * dz / 100;
        let lid = (self.hgy * 9 / (26 * 16)).clamp(-5, 9);
        if !isflow && pm.eh > 90 && pm.happy < 20 {
            pm.la += lid;
            pm.lb += lid;
            pm.ra += lid;
            pm.rb += lid;
        }
        // dizzy: three little five-pointed stars orbit above the head, each spinning on its own axis
        let mut stars = [[(0, 0); 10]; 3];
        if pm.dizzy > 25 {
            let r = 8 + 9 * pm.dizzy / 100;
            for (i, st) in stars.iter_mut().enumerate() {
                let a = (now * 1024 / 1100) as i32 + i as i32 * 341;
                let (scx, scy) = (240 + cos1024(a) * (150 + (100 - dz)) / 1024, 78 + sin1024(a) * 22 / 1024);
                let spin = (now * 1024 / 600) as i32 + i as i32 * 130;
                for (k, v) in st.iter_mut().enumerate() {
                    let ang = spin + k as i32 * 1024 / 10;
                    let rr = if k % 2 == 0 { r } else { r * 42 / 100 };
                    *v = (scx + cos1024(ang) * rr / 1024, scy + sin1024(ang) * rr / 1024);
                }
            }
        }
        let mut lay = Layout { gaze: (lgx, lgy, rgx, rgy), stars, ..lay };
        // ---- where the eyes are ----
        let base = {
            // where the eyes are when it looks straight ahead
            let (home_x, home_y) = (hr * sin1024(eyaw) / 1024, HEAD_CY + hr * sin1024(ep) / 1024 + if isflow { 22 } else { 0 } - 240);
            // the pose it's making its way to; the engine has springs of its own for getting there
            let t = self.target(self.mood);
            let sway = sin1024((now * 1024 / 1500) as i32) as f32 * 30.0 / 1024.0 * dz as f32 / 100.0;
            let swell = self.listen.max(0) as f32 / 1000.0;
            let sign = if isflow { -1.0 } else { 1.0 };
            // (powering up, Flow's eyes stay straight, and frown a little less)
            let mild = isflow && self.mood == Mood::Angry && (self.news.is_some() || self.scene.is_coming());
            let turn = |r: i32, most: f32| (r as f32 * 0.36).clamp(-most, most);
            let eye = |e: usize| {
                let (la, lb, scale, lean) = if e == 0 { (t.la, t.lb, t.lscale, t.rl) } else { (t.ra, t.rb, t.rscale, t.rr) };
                let h = t.eh as f32 * scale as f32 / 200.0;
                let half = (h).max(8.0);
                // (dozing off has lids of its own)
                let lids = (la != 0 || lb != 0) && !(self.drowsy != 0 && self.mood == Mood::Sleepy);
                let happy = t.happy > 0;
                Shape {
                    w: t.ew as f32 / 2.0 * (1.0 + swell * 0.10),
                    h: h * (1.0 + swell * 0.16),
                    lean: if mild { 0.0 } else if isflow { -(tan1024(lean) as f32) / 1024.0 } else { 0.0 },
                    lid: if mild { -0.68 } else if lids { -1.0 + (la + lb) as f32 / 2.0 / half } else { -1.5 },
                    slope: if mild { if e == 0 { 0.36 } else { -0.36 } } else if lids { (lb - la) as f32 / 2.0 / half } else { 0.0 },
                    cup: if happy { 0.0 } else { 1.5 },
                    arch: if happy { 0.72 } else { 0.0 },
                    dx: if e == 0 { -home_x as f32 } else { home_x as f32 },
                    dy: home_y as f32 + if self.mood == Mood::Curious && isflow { if e == 0 { -8.0 } else { 9.0 } } else { 0.0 },
                }
            };
            let laugh = if self.mood == Mood::Laugh { -(sin1024((now * 1024 / 300) as i32).abs() as f32) * 9.0 / 1024.0 } else { 0.0 };
            let calm = (100 - dz) as f32 / 100.0;
            let mut want = Want {
                eyes: [eye(0), eye(1)],
                look: ((self.tgx + if self.touching { 0 } else { self.jx }) as f32 * 1.5, (self.tgy + if self.touching { 0 } else { self.jy }) as f32 * 1.35),
                follow: self.touching || self.look.is_some(),
                push: (
                    self.tip.0 * sign * 70.0 * calm + turn(self.gyaw, 100.0) * -sign * calm + self.twx as f32 * 0.38 + sway,
                    self.tip.1 * sign * 62.0 * calm + turn(self.gpitch, 70.0) * -sign * calm + self.twy as f32 * 0.38 + laugh,
                ),
                roll: self.tip.0 * sign * 0.20 * calm,
                love: if t.heart > 0 { 1.0 } else { 0.0 },
                doze: self.shut as f32 / 1000.0,
                blink: self.blink_start.map(|b| now.saturating_sub(b) as f32),
                extra: self.mo_extra,
            };
            // far to one side it slows down and stops, so that an eye never leaves the screen
            let hold = |a: &mut f32, b: &mut f32, c: [&mut f32; 2], room: f32| {
                let (all, room) = ((*a + *b + (*c[0] + *c[1]) / 2.0).abs(), room.max(24.0));
                let free = room * 0.55;
                if all > free {
                    let over = all - free;
                    let k = (free + over / (1.0 + over / (room - free))) / all;
                    *a *= k;
                    *b *= k;
                    c.into_iter().for_each(|c| *c *= k);
                }
            };
            let most = |f: fn(&Shape) -> f32| f(&want.eyes[0]).max(f(&want.eyes[1]));
            let (rx, ry) = (238.0 - most(|e| e.dx.abs() + e.w), 238.0 - most(|e| e.dy.abs() + e.h));
            let [l, r] = &mut want.extra;
            let ([lx, ly, ..], [rx2, ry2, ..]) = (l, r);
            if self.corner {
                // only the middle of the picture shows there; and when they move over for the marks, the dome goes with them
                *lx += (self.aside / 16) as f32;
                *rx2 += (self.aside / 16) as f32;
                // (short glances: the Close button is just to the left)
                let on = self.aside as f32 / 960.0;
                let short = |v: f32, to: f32| v + (to - v) * on;
                (want.look.0, want.push.0) = (short(want.look.0, (want.look.0 * 0.4).clamp(-8.0, 30.0)), short(want.push.0, want.push.0 * 0.4));
                hold(&mut want.look.1, &mut want.push.1, [ly, ry2], ry - 104.0);
            } else {
                hold(&mut want.look.0, &mut want.push.0, [lx, rx2], rx);
                hold(&mut want.look.1, &mut want.push.1, [ly, ry2], ry);
            }
            let dt = now.saturating_sub(self.mo_t) as f32 / 1000.0;
            self.mo_t = now;
            self.mo.step(dt, &want);
            let (l, r) = (self.mo.at(0), self.mo.at(1));
            let round = |v: f32| (v + 240.5) as i32;
            (lay.lcx, lay.rcx, lay.ecy) = (round(l.0), round(r.0), round((l.1 + r.1) / 2.0));
            // (fractions of a pixel for the desktop version)
            (self.fl_lx, self.fl_rx, self.fl_y) = (l.0 + 240.0, r.0 + 240.0, (l.1 + r.1) / 2.0 + 240.0);
            if isflow {
                let (a, b) = (self.mo.size(0), self.mo.size(1));
                (lay.lw, lay.rw, lay.lh, lay.rh) = ((a.0 * 2.0) as i32, (b.0 * 2.0) as i32, (a.1 * 2.0) as i32, (b.1 * 2.0) as i32);
            } else {
                // eyeballs, brows and mouth are drawn the usual way, where this puts them
                let wide = |v: i32, d: f32| (v as f32 * d) as i32;
                (lay.lw, lay.rw) = (wide(pm.ew, l.2) & !1, wide(pm.ew, r.2) & !1);
                (lay.lh, lay.rh) = (wide(pm.eh * pm.lscale / 100 * blink / 100, (1.0 + l.2) / 2.0), wide(pm.eh * pm.rscale / 100 * blink / 100, (1.0 + r.2) / 2.0));
                let mid = (l.0 + r.0) / 2.0;
                lay.mcx = round(mid * 0.92);
                lay.myb = HEAD_CY + HEAD_R * sin1024(MOUTH_PITCH) / 1024 + ((l.1 + r.1) / 2.0 - home_y as f32) as i32;
            }
            (lay.lcx, lay.rcx, lay.ecy, lay.lw, lay.rw, lay.lh, lay.rh)
        };
        let flow = PALETTES[self.theme as usize].flow;
        if dz > 0 {
            // going dizzy the eyes round off into discs, and a swirl winds into them; coming round is the other way about
            let left = ((35 - dz) * 100 / 35).max(0);
            for v in [&mut lay.lw, &mut lay.rw, &mut lay.lh, &mut lay.rh] {
                *v = 2 * SP_R + (*v - 2 * SP_R) * left / 100;
            }
            pm.er = SP_R + (pm.er - SP_R) * left / 100;
            for v in [&mut pm.pupil, &mut pm.la, &mut pm.lb, &mut pm.ra, &mut pm.rb] {
                *v = *v * left / 100;
            }
        }
        if dz > 35 {
            // a spiral of about 2.5 turns in each, both turning clockwise, drawn as a trail of dots
            lay.sp_on = true;
            let ph = ((now * 1024 / 950) & 1023) as i32;
            for e in 0..2 {
                // at first the line is so thick that it fills the disc, then the gaps open
                lay.sp_dot = SP_DOT + (15 - SP_DOT) * (80 - dz).max(0) / 45;
                let rr = (SP_R - lay.sp_dot) * 8;
                for i in 0..SP_N {
                    let t = i as i32 * 1024 / (SP_N as i32 - 1);
                    let r = rr * t / 1024;
                    let a = ph + t * 5 / 2;
                    lay.spiral[e][i] = (r * cos1024(a) / 1024, r * sin1024(a) / 1024);
                }
            }
        }
        let lean0 = (pm.rl, pm.rr);
        if flow {
            // dizzy: the eyes swing their lean back and forth
            let dzs = sin1024((now * 1024 / 600) as i32) * 22 / 1024 * dz / 100;
            pm.rl += dzs;
            pm.rr -= dzs;
        }

        // ---- shaking its head clear after being dizzy ----
        if self.shake_off != 0 {
            let t = now.saturating_sub(self.shake_off) as i32;
            if t < SHAKE_OFF_MS as i32 {
                let left = SHAKE_OFF_MS as i32 - t;
                let dx = sin1024(t * 1024 / 165) * 46 / 1024 * left / SHAKE_OFF_MS as i32;
                lay.lcx += dx;
                lay.rcx += dx;
                lay.mcx += dx * 7 / 10;
                if flow {
                    pm.rl += dx / 3;
                    pm.rr += dx / 3;
                }
            } else {
                self.shake_off = 0;
            }
        }
        // ---- a yawn: they stretch tall, squeeze tight and tremble, and a tear comes; then they open again, heavily ----
        if self.yawn != 0 && self.mood == Mood::Yawn {
            let t = now.saturating_sub(self.yawn) as i32;
            // 0..100 between two times, easing at both ends
            let ramp = |a: i32, b: i32| {
                let x = ((t - a) * 100 / (b - a)).clamp(0, 100);
                x * x * (300 - 2 * x) / 10_000
            };
            let stretch = ramp(0, 650) - ramp(650, 950);
            let tight = ramp(650, 1000) - ramp(1750, 2550);
            // blinking the last of it away
            let heavy = ramp(1750, 2100) - ramp(2250, 2600);
            let tremble = if tight > 85 { sin1024(t * 1024 / 95) * 3 / 1024 } else { 0 };
            for h in [&mut lay.lh, &mut lay.rh] {
                *h = *h * (100 + stretch * 24 / 100 - if flow { tight * 84 / 100 } else { tight * 20 / 100 } - heavy * 18 / 100) / 100;
            }
            for w in [&mut lay.lw, &mut lay.rw] {
                *w = *w * (100 - stretch * 9 / 100 + tight * 20 / 100) / 100;
            }
            lay.ecy += tight * 12 / 100 - stretch * 20 / 100;
            lay.lcx += tremble + tight * 7 / 100; // and towards each other
            lay.rcx += tremble - tight * 7 / 100;
            if t > 1150 && t < 2500 {
                let fall = (t - 1700).max(0);
                let size = ((t - 1150) / 45).min(9);
                lay.drop = (lay.rcx + lay.rw / 2 - 6, lay.ecy + 18 + fall * fall / 5200, size);
            }
        }
        let mut tremble = (0.0f32, 0.0f32);
        // ---- celebrating: squashed down and shaking more and more, a burst upwards as the confetti pops, two smaller
        // leaps, and a little dance ----
        if let Some(t) = self.party.map(|p| now.saturating_sub(p) as i32) {
            let ramp = |a: i32, b: i32| {
                let x = ((t - a) * 100 / (b - a)).clamp(0, 100);
                x * x * (300 - 2 * x) / 10_000
            };
            let leap = |a: i32, len: i32, high: i32| if (a..a + len).contains(&t) { sin1024((t - a) * 512 / len) * high / 1024 } else { 0 };
            let pop = POP_MS as i32;
            // down in two goes: it gathers itself once more just before
            let down = ramp(0, 260) * 72 / 100 + ramp(pop - 190, pop - 70) * 45 / 100;
            let low = down - down * ramp(pop - 45, pop + 60) / 100 + (ramp(pop + 370, pop + 450) - ramp(pop + 450, pop + 550)) / 2;
            let up = leap(pop - 30, 440, 74) + leap(pop + 470, 340, 38) + leap(pop + 850, 280, 18);
            let thrill = if t < pop - 30 { ramp(200, pop - 60) } else { 0 };
            // (added at the very end, or the springs would smooth it away)
            tremble = (sin1024(t * 1024 / 82) as f32 * thrill as f32 * 13.0 / 102_400.0, sin1024(t * 1024 / 59 + 200) as f32 * thrill as f32 * 5.0 / 102_400.0);
            let up = if self.corner { up / 3 } else { up };
            let dance = sin1024((t - pop - 1230) * 1024 / 560) * (ramp(pop + 1230, pop + 1480) - ramp(pop + 2230, pop + 2630)) / 100 * 15 / 1024;
            lay.ecy += low * 38 / 100 - up;
            lay.myb += low * 18 / 100 - up;
            for v in [&mut lay.lcx, &mut lay.rcx, &mut lay.mcx] {
                *v += dance;
            }
            for h in [&mut lay.lh, &mut lay.rh] {
                *h = *h * (100 - low * 42 / 100 + up / 5) / 100;
            }
            for w in [&mut lay.lw, &mut lay.rw] {
                *w = *w * (100 + low * 17 / 100 - up / 10) / 100;
            }
            if self.paper && t as u64 > POP_MS {
                for (i, p) in self.pieces.iter_mut().enumerate() {
                    *p = confetti(i, t as u64 - POP_MS).map_or(Piece::default(), |c| c.from(240.0, 236.0));
                }
                // up from behind them, and down in front
                lay.paper = Some(t as u64 > POP_MS + 620);
            }
        }
        // ---- pleased about an update, in the corner of the conversation box: only a hop, there's no room for the rest ----
        if let Some(t) = self.news.filter(|_| self.corner).map(|p| now.saturating_sub(p) as i32) {
            let up = if (0..460).contains(&(t - 350)) { sin1024((t - 350) * 512 / 460) * 14 / 1024 } else { 0 };
            lay.ecy -= up;
            lay.myb -= up;
        }
        // ---- knocking: room for the words ----
        if let Some((at, hard, end)) = self.knock.filter(|_| !self.corner) {
            let t = now.saturating_sub(at) as i32;
            let up = if t >= knock::words(hard).0 && now + 250 < end { 52 } else { 0 };
            // (with brows and a mouth there's less room: they move closer together)
            lay.ecy -= if flow { up } else { up * 30 / 52 };
            lay.myb -= up;
        }
        // ---- a banner: room for that ----
        if self.peek.is_some() && !self.corner && self.net.is_none() {
            lay.ecy -= if flow { 48 } else { 26 };
            lay.myb -= 48;
        }
        // ---- falling asleep, and asleep ----
        if self.shut > 0 {
            // at the end only a curve along the bottom of each eye is left
            let gap = |h: i32| h * (1000 - self.shut) / 1000 + 15;
            lay.shut = (gap(lay.lh), gap(lay.rh));
            let deep = (self.shut - 800).max(0) / 2; // breathing slowly: 0..100
            let breath = sin1024((now * 1024 / 4200) as i32);
            lay.ecy += breath * 6 / 1024 * deep / 100;
            let wide = 100 + breath * 4 / 1024 * deep / 100;
            lay.lw = lay.lw * wide / 100;
            lay.rw = lay.rw * wide / 100;
        }
        if self.drowsy != 0 && self.mood == Mood::Sleepy && !self.corner {
            let t = now.saturating_sub(self.drowsy + YAWN_MS);
            if t < DREAM_MS {
                let size = (t * 450 / DREAM_IN_MS).min((DREAM_MS - t) * 450 / DREAM_OUT_MS).min(450) as i32;
                let s = t.saturating_sub(DREAM_IN_MS).min(SHEEP * SHEEP_MS - 1);
                lay.dream = (size, (s % SHEEP_MS * 1024 / SHEEP_MS) as i32, (s / SHEEP_MS) as i32 + 1);
                lay.ecy += 52 * size.min(200) / 200; // out of the bubbles' way
            }
        }
        // ---- in the corner of the conversation box the eyes move over for the marks ----
        if self.corner {
            let on = self.listen >= 0 || self.thinking;
            step(&mut self.aside, if on { 60 * 16 } else { 0 }, 14);
            let by = self.aside / 16;
            lay.lcx -= by;
            lay.rcx -= by;
            lay.mcx -= by;
            let size = 100 - by / 5;
            for v in [&mut lay.lw, &mut lay.rw, &mut lay.lh, &mut lay.rh] {
                *v = *v * size / 100;
            }
        }

        // ---- "!" while listening, "?" while thinking, above the head ----
        let head_x = (lay.lcx + lay.rcx) / 2;
        let head_top = lay.ecy - lay.lh.max(lay.rh) / 2;
        if self.corner && self.listen >= 0 {
            for i in 0..3 {
                let ph = ((now + i as u64 * 140) % 700) as i32;
                let hop = if ph < 350 { ph } else { 700 - ph } * 14 / 350;
                lay.marks[i] = (382 + i as i32 * 36, 236 - hop, if i == 1 { 62 } else { 50 } + self.listen * 14 / 1000, 1, 100);
            }
        } else if self.corner && self.thinking {
            for i in 0..3 {
                let t = ((now + i as u64 * 600) % 1800) as i32;
                let k = t * 100 / 1800;
                let bright = if k < 20 { k * 5 } else if k > 70 { (100 - k) * 100 / 30 } else { 100 };
                lay.marks[i] = (386 + i as i32 * 30 + sin1024((t * 1024 / 900) as i32) * 6 / 1024, 300 - k * 150 / 100, 44 + i as i32 * 5, 2, bright);
            }
        } else if self.listen >= 0 {
            // three exclamation marks hopping one after another, bigger when you speak up
            let boost = self.listen * 14 / 1000;
            for i in 0..3 {
                let ph = ((now + i as u64 * 140) % 700) as i32; // 0..700
                let hop = if ph < 350 { ph } else { 700 - ph } * 14 / 350;
                let size = if i == 1 { 62 } else { 48 } + boost;
                let x = head_x + (i as i32 - 1) * 54;
                let yy = (head_top - 44 - hop - if i == 1 { 8 } else { 0 }).max(size / 2 + 6);
                lay.marks[i] = (x, yy, size, 1, 100);
            }
        } else if self.thinking {
            // question marks drifting up and fading, one after another
            for i in 0..3 {
                let t = ((now + i as u64 * 600) % 1800) as i32; // 0..1800
                let k = t * 100 / 1800;
                let size = 42 + i as i32 * 7;
                let x = head_x + 74 + (i as i32 - 1) * 42 + sin1024((t * 1024 / 900) as i32) * 6 / 1024;
                let yy = (head_top - 20 - k * 60 / 100).max(size / 2 + 6);
                let bright = if k < 20 { k * 5 } else if k > 70 { (100 - k) * 100 / 30 } else { 100 };
                lay.marks[i] = (x, yy, size, 2, bright);
            }
        }

        if let Some(n) = self.play {
            if n.turn != 0 {
                let (mid, r) = ((lay.lcx + lay.rcx) / 2, (lay.rcx - lay.lcx) / 2);
                let (c, s) = (r * cos1024(n.turn) / 1024, r * sin1024(n.turn) / 1024);
                (lay.lcx, lay.rcx) = (mid - c, mid + c);
                (lay.fdy.0, lay.fdy.1) = (-s, s);
            }
            lay.lcx += n.x[0];
            lay.rcx += n.x[1];
            // what both eyes do the whole face does
            let both = if n.y[0].abs() < n.y[1].abs() { n.y[0] } else { n.y[1] };
            lay.ecy += both;
            lay.fdy.0 += n.y[0] - both;
            lay.fdy.1 += n.y[1] - both;
            lay.mcx += (n.x[0] + n.x[1]) / 2;
            lay.myb += both;
            lay.lw = lay.lw * n.size[0].0 / 100;
            lay.lh = lay.lh * n.size[0].1 / 100;
            lay.rw = lay.rw * n.size[1].0 / 100;
            lay.rh = lay.rh * n.size[1].1 / 100;
            if flow {
                pm.rl += n.tilt[0];
                pm.rr += n.tilt[1];
            }
        }
        if dz > 0 {
            let left = (35 - dz).max(0);
            (pm.rl, pm.rr) = (pm.rl * left / 35, pm.rr * left / 35);
        }
        let (lcx, rcx, ecy, lw, rw, lh, rh) = base;
        // whatever moved them since (a game, a yawn, shaking its head...) goes in with the engine's own, next time
        let part = |now: i32, was: i32| if was > 4 { now as f32 / was as f32 } else { 1.0 };
        let lean = |now: i32, was: i32| if dz > 0 { 0.0 } else { -((now - was) as f32) * 0.0175 };
        self.mo_extra = [
            [(lay.lcx - lcx) as f32, (lay.ecy - ecy + lay.fdy.0) as f32, part(lay.lw, lw), part(lay.lh, lh), lean(pm.rl, lean0.0)],
            [(lay.rcx - rcx) as f32, (lay.ecy - ecy + lay.fdy.1) as f32, part(lay.rw, rw), part(lay.rh, rh), lean(pm.rr, lean0.1)],
        ];
        for v in [&mut lay.lcx, &mut lay.rcx, &mut lay.mcx] {
            *v += tremble.0 as i32;
        }
        lay.ecy += tremble.1 as i32;
        // against the glass and back, as sharply as that (so not through the springs either): bigger, and flattened a little
        let mut press = [(1.0f32, 1.0f32, 0.0f32); 2];
        let mut apart = 0.0f32;
        if let Some((at, hard, _)) = self.knock {
            let t = now.saturating_sub(at) as i32;
            for (e, p) in press.iter_mut().enumerate() {
                let z = knock::near(hard, e == 1, t);
                let on = z.max(0.0);
                *p = ((1.0 + 0.34 * z) * (1.0 + 0.16 * on), (1.0 + 0.34 * z) * (1.0 - 0.1 * on), -10.0 * on);
            }
            // both at once: a little apart, or they'd run into each other
            apart = 16.0 * knock::near(hard, false, t).min(knock::near(hard, true, t)).max(0.0);
            lay.lcx -= apart as i32;
            lay.rcx += apart as i32;
            for (v, by) in [(&mut lay.lw, press[0].0), (&mut lay.rw, press[1].0), (&mut lay.lh, press[0].1), (&mut lay.rh, press[1].1)] {
                *v = (*v as f32 * by) as i32;
            }
            lay.fdy.0 += press[0].2 as i32;
            lay.fdy.1 += press[1].2 as i32;
            if !self.corner && knock::taps(hard).iter().any(|p| (0..knock::RING_MS).contains(&(t - p.at))) {
                lay.knock = Some((t, hard, if flow { 224 } else { 196 }));
            }
        }
        // ---- an update: the eyes go where the scene has them (exactly, so not through the springs either) ----
        let coming = self.scene.is_coming();
        let mut place = None;
        let film = self.net.as_ref().map(|n| (n.eyes, n.n));
        if !self.corner && (coming || self.news.is_some() || film.is_some()) {
            let e = if let Some((e, n)) = film {
                lay.news = Some((n, true, nonet::INK_565));
                e
            } else {
                self.scene.prepare(now, self.news.map_or(0, |p| now.saturating_sub(p) as i32));
                let e = self.scene.eyes;
                lay.news = Some((self.scene.clock(), !e.gone, self.scene.dark()));
                e
            };
            place = Some(e);
            if !flow {
                // this style's eyes are wider, and everything else goes by their size
                let to = |v: i32, to: f32| v + ((to - v as f32) * e.on + if to > v as f32 { 0.5 } else { -0.5 }) as i32;
                let (tall, open) = (pm.eh.max(1), lay.lh.max(1));
                (lay.lcx, lay.rcx, lay.ecy) = (to(lay.lcx, e.x[0]), to(lay.rcx, e.x[1]), to(lay.ecy, e.y));
                (lay.lw, lay.rw, lay.lh, lay.rh) = (to(lay.lw, e.w * 2.44) & !1, to(lay.rw, e.w * 2.44) & !1, to(lay.lh, e.h * 2.0), to(lay.rh, e.h * 2.0));
                let size = (e.w / 42.0).min(1.0);
                let by = |v: &mut i32, k: f32| *v = (*v as f32 * (1.0 + (k - 1.0) * e.on)) as i32;
                for v in [&mut pm.la, &mut pm.lb, &mut pm.ra, &mut pm.rb, &mut pm.happy] {
                    by(v, lay.lh as f32 / open as f32 * (1.0 - e.bare));
                }
                let round = if pm.er > 14 { size } else { 1.0 };
                by(&mut pm.er, round);
                // (on its way to being an egg)
                pm.er += ((e.w * 1.2 - pm.er as f32).max(0.0) * e.bare) as i32;
                pm.eh = to(tall, (124.0 * size).max(e.h * 2.0));
                (pm.lscale, pm.rscale) = (to(pm.lscale, 100.0), to(pm.rscale, 100.0));
                (pm.dizzy, lay.drop.2) = (0, 0);
                let mid = (e.x[0] + e.x[1]) / 2.0;
                (lay.mcx, lay.myb) = (to(lay.mcx, mid), to(lay.myb, e.y + 14.0 + 98.0 * size));
                for v in [&mut pm.mw, &mut pm.open_w, &mut pm.open_h, &mut pm.sag] {
                    by(v, size * (1.0 - e.bare));
                }
                by(&mut pm.blush, 0.0);
                by(&mut pm.pupil, 1.0 - e.bare);
                pm.bv = (pm.bv as f32 * (1.0 - e.bare)) as i32;
                (pm.bhl, pm.bhr) = (to(pm.bhl, pm.bhl as f32 * size), to(pm.bhr, pm.bhr as f32 * size));
            }
        }
        // ---- something sent, or come in: the eyes are moved, turned and made smaller as one (exactly, too) ----
        let eyes = self.post.as_ref().map(|p| p.eyes);
        // (the brows and mouth keep out of the way of it)
        if !flow && self.post_bare > 0.0 {
            let k = 1.0 - self.post_bare;
            for v in [&mut pm.mw, &mut pm.open_w, &mut pm.open_h, &mut pm.sag, &mut pm.blush, &mut pm.bv] {
                *v = (*v as f32 * k) as i32;
            }
        }
        if let Some(p) = &self.post {
            let u = postpen::U;
            lay.post = Some(((H as f32 * (1.0 - p.lift) + 0.5) as i32, now));
            if !flow {
                let e = p.eyes;
                let (mid, half) = ((lay.lcx + lay.rcx) as f32 / 2.0 + e.x * u, (lay.rcx - lay.lcx) as f32 / 2.0 * (1.0 + (e.size - 1.0) * 0.4));
                let (s, c) = (postpen::sin(e.roll) * half, postpen::cos(e.roll) * half);
                (lay.lcx, lay.rcx) = (postpen::round(mid - c), postpen::round(mid + c));
                lay.ecy = postpen::round(lay.ecy as f32 + e.y * u);
                (lay.fdy.0, lay.fdy.1) = (lay.fdy.0 - s as i32, lay.fdy.1 + s as i32);
                let by = |v: &mut i32, k: f32| *v = (*v as f32 * k) as i32;
                for v in [&mut lay.lw, &mut lay.rw] {
                    by(v, e.size * e.w);
                    *v &= !1;
                }
                for v in [&mut lay.lh, &mut lay.rh, &mut pm.la, &mut pm.lb, &mut pm.ra, &mut pm.rb] {
                    by(v, e.size * e.h);
                }
                for v in [&mut pm.er, &mut pm.happy, &mut pm.eh] {
                    by(v, e.size);
                }
            }
        }
        if flow {
            let over = if self.corner { 240.0 - (self.aside / 16) as f32 } else { 240.0 } + tremble.0;
            let mut s = Soft { pts: self.mo.eyes(), ends: [(0, 0); 2], col: mix565(self.eye(), PALETTES[self.theme as usize].heart, (self.mo.love() * 100.0) as i32) };
            for (e, pts) in s.pts.iter_mut().enumerate().filter(|_| self.knock.is_some()) {
                let (mid, by) = (self.mo.at(e), press[e]);
                for p in pts.iter_mut() {
                    *p = (mid.0 + (p.0 - mid.0) * by.0 + if e == 0 { -apart } else { apart }, mid.1 + (p.1 - mid.1) * by.1 + by.2);
                }
            }
            if let Some(p) = place {
                // the shape is still its own: made the size it's to be, and moved there
                for (e, pts) in s.pts.iter_mut().enumerate() {
                    // (the dome makes them a little narrower than they are)
                    let (mid, size) = (self.mo.at(e), self.mo.size(e));
                    let size = (size.0 * 0.9, size.1 * 0.95);
                    let (kx, ky) = (1.0 + (p.w / (size.0 * mid.2).max(4.0) - 1.0) * p.on, 1.0 + (p.h / (size.1 * mid.2).max(4.0) - 1.0) * p.on);
                    let (x, y) = (mid.0 + (p.x[e] - 240.0 - mid.0) * p.on, mid.1 + (p.y - 240.0 - mid.1) * p.on);
                    for q in pts.iter_mut() {
                        *q = (x + (q.0 - mid.0) * kx, y + (q.1 - mid.1) * ky);
                    }
                }
            }
            if let Some(e) = eyes {
                let u = postpen::U;
                let (a, b) = (self.mo.at(0), self.mo.at(1));
                let c = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let (sn, cs, near) = (postpen::sin(e.roll), postpen::cos(e.roll), 1.0 + (e.size - 1.0) * 0.6);
                for (n, pts) in s.pts.iter_mut().enumerate() {
                    let m = self.mo.at(n);
                    for q in pts.iter_mut() {
                        let (x, y) = ((m.0 - c.0) * near + (q.0 - m.0) * e.size * e.w, (m.1 - c.1) * near + (q.1 - m.1) * e.size * e.h);
                        *q = (c.0 + e.x * u + x * cs - y * sn, c.1 + e.y * u + x * sn + y * cs);
                    }
                }
            }
            for (pts, ends) in s.pts.iter_mut().zip(&mut s.ends) {
                let (mut top, mut bot) = (f32::MAX, f32::MIN);
                for p in pts.iter_mut() {
                    *p = (p.0 + over, p.1 + 240.0 + tremble.1);
                    (top, bot) = (top.min(p.1), bot.max(p.1));
                }
                *ends = (top as i32 - 1, bot as i32 + 2);
            }
            if self.show.is_some() {
                return self.show_eyes(now, pm, lay, s);
            }
            // hardly moved: leave it, and there's nothing to send to the screen
            let far = |a: &Soft, b: &Soft| a.pts.iter().flatten().zip(b.pts.iter().flatten()).any(|(a, b)| (a.0 - b.0).abs() > 0.14 || (a.1 - b.1).abs() > 0.14);
            match &self.shown {
                Some(o) if o.col == s.col && !far(o, &s) => s = *o,
                _ => {
                    self.shown = Some(s);
                    self.moved = true;
                    for (sides, pts) in self.sides.iter_mut().zip(&s.pts) {
                        sides.set(pts);
                    }
                }
            }
            lay.soft = Some(s);
        } else if self.show.is_some() {
            // this style's eyes are drawn another way: the same shape, as an outline
            let mut s = Soft { pts: [[(0.0, 0.0); motion::N]; 2], ends: [(0, 0); 2], col: self.eye() };
            for (pts, (cx, w, h)) in s.pts.iter_mut().zip([(lay.lcx, lay.lw, lay.lh), (lay.rcx, lay.rw, lay.rh)]) {
                let r = pm.er.min(w / 2).min(h / 2) as f32;
                let (w, h) = (w as f32 / 2.0 - r, h as f32 / 2.0 - r);
                for (i, p) in pts.iter_mut().enumerate() {
                    // ten to a corner
                    let a = (i % 10) as f32 / 9.0 * 0.25 + (i / 10) as f32 * 0.25;
                    let (sx, sy) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][i / 10 % 4];
                    *p = (cx as f32 + sx * w + r * motion::wave(a + 0.25), lay.ecy as f32 + sy * h + r * motion::wave(a));
                }
            }
            return self.show_eyes(now, pm, lay, s);
        }
        (pm, lay)
    }
    /// The picture of it starting up or shutting down, from its own eyes in `s`.
    fn show_eyes(&mut self, now: u64, pm: Pose, mut lay: Layout, mut s: Soft) -> (Pose, Layout) {
        let Some(show) = self.show else { return (pm, lay) };
        for p in s.pts.iter_mut().flatten() {
            *p = (p.0 - 240.0, p.1 - 240.0);
        }
        show.picture(show.t(now), &s.pts, &mut self.picture);
        s.pts = self.picture.pts;
        s.col = mix565(EYE_COL, self.eye(), (self.picture.own * 100.0) as i32);
        for (sides, pts) in self.sides.iter_mut().zip(&s.pts) {
            sides.set(pts);
        }
        self.shown = None;
        lay.soft = Some(s);
        lay.show = Some(now.saturating_sub(show.at) as i32);
        (pm, lay)
    }

    fn render<C: Canvas>(&mut self, c: &mut C, now: u64, card: Option<(&[u8], u32)>) {
        let mut at = ticks();
        self.moved = false;
        let (pm, mut lay) = self.prepare(now);
        self.put_own(&mut lay, now);
        // the same picture as last time with nothing over it: it's there already
        let alone = lay.own.filter(|o| (o.given || self.mood != Mood::Sleepy) && lay.marks.iter().all(|m| m.3 == 0) && lay.paper.is_none() && lay.knock.is_none() && lay.post.is_none() && !self.sky_on(now) && !self.force_full);
        let alone = alone.map(|o| (o, self.top_reserved, self.bottom_reserved));
        if alone.is_some() && alone == self.own_shown {
            return;
        }
        self.own_shown = alone;
        lap(0, &mut at);
        let flow = PALETTES[self.theme as usize].flow;

        // ---- which strips of the screen can have anything in them this frame? (generous on purpose) ----
        let maxh = lay.lh.max(lay.rh);
        let mut top = lay.ecy - maxh / 2 - 14;
        let mut bot = lay.ecy + maxh / 2 + 14;
        // eyebrows sit above the nominal (un-blinked) eye
        top = top.min(lay.ecy - pm.eh * pm.lscale.max(pm.rscale) / 200 - pm.bhl.max(pm.bhr) - 24);
        if pm.heart > 14 {
            top = top.min(lay.ecy - pm.heart - 20);
            bot = bot.max(lay.ecy + pm.heart + 20);
        }
        if pm.blush > 3 {
            bot = bot.max(lay.ecy + 112 + pm.blush + 10);
        }
        if self.mood == Mood::Sad {
            bot = bot.max(lay.ecy + maxh / 2 + 150);
        }
        if lay.drop.2 > 0 {
            bot = bot.max(lay.drop.1 + 24);
        }
        bot = bot.max(lay.myb + pm.open_h.max(40) + pm.sag.abs() + 30);
        top = top.min(lay.myb - 30);
        if self.mood == Mood::Sleepy || pm.dizzy > 25 {
            top = 0;
        }
        if let Some(s) = &lay.soft {
            top = top.min(s.ends[0].0.min(s.ends[1].0));
            bot = bot.max(s.ends[0].1.max(s.ends[1].1));
        }
        if self.sky_on(now) || lay.paper.is_some() || lay.news.is_some() || lay.show.is_some() || lay.own.is_some() || lay.post.is_some() {
            (top, bot) = (0, H);
        }
        if let Some((_, _, cy)) = lay.knock {
            (top, bot) = (top.min(cy - 182), bot.max(cy + 182));
        }
        if lay.sp_on {
            bot = bot.max(lay.ecy + 62 + SP_DOT + 14);
        }
        for &(_, my, ms, kind, _) in lay.marks.iter() {
            if kind != 0 {
                top = top.min(my - ms / 2 - 6);
            }
        }
        if flow {
            top -= 24; // stretch and tilt margin
            bot += 24;
        }
        let band = ((top.max(0) as usize) / STRIP_ROWS, ((bot.max(0) as usize) / STRIP_ROWS + 1).min(NSTRIPS));
        let (s0, s1) = if self.force_full { (0, NSTRIPS) } else { (band.0.min(self.prev_band.0), band.1.max(self.prev_band.1)) };
        self.prev_band = band;

        // the card that's coming up: the row it starts at, once there is one
        let card = lay.post.and_then(|(top, _)| card.map(|c| (top, c.0, c.1))).filter(|c| c.0 < H);
        if card.is_none_or(|c| c.0 > 0 || c.2 != self.post_card.0) {
            self.post_card = (card.map_or(0, |c| c.2), 0);
        }

        // (zero at the start; after each strip only what was drawn is cleared again)
        let mut wipe = (0usize, 0usize);
        let mut words = core::mem::take(&mut self.strip);
        words.fill(0);
        for si in s0..s1 {
            at = ticks();
            let y0 = (si * STRIP_ROWS) as i32;
            // (only the card is here, and it's on the screen already)
            let plain = card.is_some_and(|c| c.0 <= 0) && self.post.as_ref().is_some_and(|p| !p.pen.touches(y0, y0 + STRIP_ROWS as i32));
            if plain && self.post_card.1 >> si & 1 == 1 {
                continue;
            }
            self.post_card.1 = if plain { self.post_card.1 | 1 << si } else { self.post_card.1 & !(1 << si) };
            // SAFETY: a byte view of `words`; the u32 view below is only made once drawing is done
            let buf: &mut [u8] = unsafe { core::slice::from_raw_parts_mut(words.as_mut_ptr() as *mut u8, ROW_BYTES * STRIP_ROWS) };
            SPAN_LO.store(W, Relaxed);
            SPAN_HI.store(0, Relaxed);
            // clear only what the last strip left behind: its drawn columns
            let (wa, wb) = wipe;
            if wb > wa {
                for r in 0..STRIP_ROWS {
                    buf[r * ROW_BYTES + wa..r * ROW_BYTES + wb].fill(0);
                }
            }
            lap(1, &mut at);
            for r in 0..STRIP_ROWS {
                let row = &mut buf[r * ROW_BYTES..(r + 1) * ROW_BYTES];
                if let Some((top, picture, _)) = card {
                    let from = (y0 + r as i32 - top).max(0) as usize * ROW_BYTES;
                    if let Some(its) = picture.get(from..from + ROW_BYTES).filter(|_| y0 + r as i32 >= top) {
                        row.copy_from_slice(its);
                        SPAN_LO.store(0, Relaxed);
                        SPAN_HI.store(W, Relaxed);
                    }
                }
                self.draw_row::<1, _>(&pm, row, y0 + r as i32, now, &lay);
            }
            wipe = ((SPAN_LO.load(Relaxed).min(W) * 2) as usize, (SPAN_HI.load(Relaxed).max(0) * 2) as usize);

            lap(2, &mut at);

            // where was something drawn (paint() kept track), and is it different from what the screen has?
            let (mut x0, mut x1) = (SPAN_LO.load(Relaxed) & !1, (SPAN_HI.load(Relaxed) + 1) & !1);
            if x1 <= x0 {
                (x0, x1) = (W, 0);
            }
            // (eyes that are moving are different in every strip they're on, so there's no need to look)
            let moving = self.moved && lay.soft.as_ref().is_some_and(|s| s.ends.iter().any(|e| e.0 < y0 + STRIP_ROWS as i32 && e.1 > y0));
            let mut hash: u32 = 0x811C_9DC5;
            if x1 > x0 && !moving {
                let wpr = ROW_BYTES / 4;
                let (wa, wb) = ((x0 / 2) as usize, (x1 / 2) as usize);
                for r in 0..STRIP_ROWS {
                    for &w in &words[r * wpr + wa..r * wpr + wb] {
                        hash = (hash.rotate_left(5) ^ w).wrapping_mul(0x9E37_79B1);
                    }
                }
            }
            // SAFETY: as above; nothing draws on it till the next strip
            let buf: &[u8] = unsafe { core::slice::from_raw_parts(words.as_ptr() as *const u8, ROW_BYTES * STRIP_ROWS) };
            let prev = self.prev_ext[si];
            let bit = 1u32 << si;
            let unchanged = !moving && self.unhashed & bit == 0 && (x0, x1) == prev && hash == self.prev_hash[si];
            self.unhashed = if moving { self.unhashed | bit } else { self.unhashed & !bit };
            let both_empty = x0 >= x1 && prev.0 >= prev.1;
            self.prev_ext[si] = (x0, x1);
            self.prev_hash[si] = hash;
            lap(4, &mut at);
            if !self.force_full && (unchanged || both_empty) {
                continue;
            }

            // send the changed columns only: what is there now plus what was there before (to wipe it)
            let (ux0, ux1) = if self.force_full { (0, W) } else { (x0.min(prev.0), x1.max(prev.1)) };
            if ux1 <= ux0 {
                continue;
            }
            let (wb, xb) = (((ux1 - ux0) * 2) as usize, (ux0 * 2) as usize);
            if ux0 < SIDE || ux1 > W - SIDE {
                self.brushed |= bit;
            }
            c.blit_part(ux0 as u16, y0 as u16, (ux1 - ux0) as u16, STRIP_ROWS as u16, &buf[xb..], ROW_BYTES);
            self.bytes_sent += (wb * STRIP_ROWS) as u32;
            lap(5, &mut at);
        }
        self.strip = words;
    }

    /// Row `y` of the picture. `K` is the scale it's drawn at: 1 on the bot; the desktop version uses a
    /// bigger one, with the pose, the layout and `y` already that much bigger, for smoother edges.
    #[inline(always)]
    fn draw_row<const K: i32, R: Row + ?Sized>(&self, p: &Pose, row: &mut R, y: i32, now: u64, lay: &Layout) {
        if y < self.top_reserved * K || y >= (H - self.bottom_reserved) * K {
            return; // the status bar's rows, or the song marquee's
        }
        if let Some(s) = lay.soft.as_ref().filter(|_| lay.show.is_some()) {
            for (e, (pts, sides)) in s.pts.iter().zip(&self.sides).enumerate() {
                self.picture.rows(e, y, K, |y, bright| {
                    let col = if bright < 100 { mix565(0, s.col, bright) } else { s.col };
                    let paint = |a, b, n| if n >= 1.0 { row.span(a, b, col) } else { row.part(a, col, (n * 256.0) as i32) };
                    if K == 1 {
                        sides.row(y, paint);
                    } else {
                        motion::row::<K>(pts, y, paint);
                    }
                });
            }
            self.picture.over(row, y, K, SHOW_COL);
            return;
        }
        // the page a card is on comes up from below, in front of everything but what's brought it
        let post = lay.post.and_then(|(top, _)| Some((self.post.as_deref()?, top * K)));
        if let Some((p, top)) = post {
            if y >= top {
                p.pen.row(row, K, y, true);
                return;
            }
            p.pen.row(row, K, y, false);
        }
        self.features::<K, R>(p, row, y, now, lay);
        if let Some((p, _)) = post {
            p.pen.row(row, K, y, true);
        }
    }
    #[inline(always)]
    fn features<const K: i32, R: Row + ?Sized>(&self, p: &Pose, row: &mut R, y: i32, now: u64, lay: &Layout) {
        let pal = &PALETTES[self.theme as usize];
        let eye = self.eye();
        if let (Some(at), Some(own)) = (&lay.own, &self.own.face) {
            if let Some((t, hard, cy)) = lay.knock {
                rapped(row, y, K, t, hard, cy);
            }
            if lay.paper == Some(false) {
                paper(row, y, K, &self.pieces);
            }
            own.row(at, y, |a, b, col| row.span(a, b, col));
            if self.sky_on(now) {
                sky(row, y, K, self.sky.0, now.saturating_sub(self.sky.1) as i32, self.sky.2.saturating_sub(now) as i32);
            }
            if lay.paper == Some(true) {
                paper(row, y, K, &self.pieces);
            }
            self.signs::<K, R>(row, y, now, lay, eye, pal.zzz, !at.given);
            return;
        }
        // (while there's a flash of light, that's what's behind it, and it's on everything else too)
        let (seen, dark) = lay.news.map_or((true, 0), |n| (n.1, n.2));
        let lit;
        let (pal, eye) = if lay.news.is_some() && self.net.is_none() && self.scene.tints() {
            lit = pal.under(|c| self.scene.tinted(c));
            (&lit, self.scene.tinted(eye))
        } else {
            (pal, eye)
        };
        let mut pq = *p;
        pq.mw = pq.mw * lay.msc / 100;
        pq.open_w = pq.open_w * lay.msc / 100;
        let p = &pq;
        let (lcx, rcx, ecy, lh, rh) = (lay.lcx, lay.rcx, lay.ecy, lay.lh, lay.rh);
        let (mcx, myb) = (lay.mcx, lay.myb);

        // cheeks
        if p.blush > 3 * K {
            let by = ecy + 112 * K;
            fill(row, ellipse(y, lcx - 14 * K, by, p.blush, p.blush * 11 / 20), pal.blush);
            fill(row, ellipse(y, rcx + 14 * K, by, p.blush, p.blush * 11 / 20), pal.blush);
        }

        if let Some(n) = &self.net {
            n.row(row, K, y);
        } else if lay.news.is_some() {
            self.scene.back(row, K, y, (!pal.flow).then_some(p.er.max(14 * K) as f32 / K as f32));
        }
        if let Some((t, hard, cy)) = lay.knock {
            rapped(row, y, K, t, hard, cy);
        }
        if lay.paper == Some(false) {
            paper(row, y, K, &self.pieces);
        }
        // eyes
        if !seen {
            // the scene has something else there
        } else if let Some(s) = lay.soft.as_ref().filter(|_| !lay.sp_on) {
            for ((pts, ends), sides) in s.pts.iter().zip(&s.ends).zip(&self.sides) {
                if y < ends.0 * K || y >= ends.1 * K {
                    continue;
                }
                let col = if lay.news.is_some() && self.net.is_none() { self.scene.tinted(s.col) } else { s.col };
                let paint = |a, b, n| if n >= 1.0 { row.span(a, b, col) } else { row.part(a, col, (n * 256.0) as i32) };
                if K == 1 {
                    sides.row(y, paint);
                } else {
                    motion::row::<K>(pts, y, paint);
                }
            }
        } else if p.heart > 14 * K && lay.soft.is_none() {
            heart(row, y, lcx, ecy - p.heart / 4, p.heart / 2 * 10 / 18, pal.heart);
            heart(row, y, rcx, ecy - p.heart / 4, p.heart / 2 * 10 / 18, pal.heart);
        } else {
            for (ei, (cx, w, h, la, lb, gx, gy, dy)) in [
                (lcx, lay.lw, lh, p.la, p.lb, lay.gaze.0, lay.gaze.1, lay.fdy.0),
                (rcx, lay.rw, rh, p.ra, p.rb, lay.gaze.2, lay.gaze.3, lay.fdy.1),
            ]
            .into_iter()
            .enumerate()
            {
                let ecy = ecy + dy;
                if lay.sp_on {
                    // dizzy: the swirl is all there is
                    let col = if ei == 0 { lay.ecol.0 } else { lay.ecol.1 };
                    for &(sx, sy) in lay.spiral[ei].iter() {
                        let (sx, sy) = (sx * K / 8, sy * K / 8);
                        let dyy = y - (ecy + sy);
                        let dot = lay.sp_dot * K;
                        if dyy.abs() < dot {
                            let half = isqrt((dot * dot - dyy * dyy) as u32) as i32;
                            paint(row, cx + sx - half, cx + sx + half + 1, col);
                        }
                    }
                    continue;
                }
                let body = rrect(y, cx, ecy, w, h, p.er);
                // eyeball: shaded rim, bright face lit from the top left
                let t = (h - 24 * K).clamp(0, 56 * K) * 100 / (56 * K);
                if t > 0 {
                    fill(row, body, mix565(eye, pal.rim, t));
                    fill(row, rrect(y, cx + lay.shx, ecy + lay.shy, w - 18 * K, h - 18 * K, p.er - 9 * K), eye);
                } else {
                    fill(row, body, if ei == 0 { lay.ecol.0 } else { lay.ecol.1 });
                }
                if let Some((ba, bb)) = body {
                    if p.pupil > 2 && h > 48 * K {
                        // pupil slides around inside the eye, squashed when the eye is
                        let pr = w * p.pupil / 200;
                        let pry = pr.min(h * 40 / 100);
                        let mdx = (w / 2 - pr - 6 * K).max(0);
                        let mdy = (h / 2 - pry - 6 * K).max(0);
                        let ox = (gx * mdx / (44 * 16)).clamp(-mdx, mdx);
                        let oy = (gy * mdy / (26 * 16)).clamp(-mdy, mdy);
                        // on a ball the pupil gets narrower as it turns away from you
                        let prx = pr * (100 - 22 * ox.abs() / mdx.max(1)) / 100 * pal.slit / 100;
                        let pcx = cx + ox + lay.pdx;
                        let pcy = ecy + oy + lay.pdy;
                        if let Some((a, b)) = ellipse(y, pcx, pcy, prx, pry) {
                            paint(row, a.max(ba), b.min(bb), pal.pupil);
                        }
                        // little highlight
                        let (hx, hy) = (pcx - prx / 3 + lay.hdx, pcy - pry / 3 + lay.hdy);
                        if let Some((a, b)) = ellipse(y, hx, hy, (prx / 4).max(2 * K), (pry / 4).max(2 * K)) {
                            paint(row, a.max(ba), b.min(bb), eye);
                        }
                    }
                }
                // falling asleep: the lid is the eye's own shape, coming down over it
                let shut = if ei == 0 { lay.shut.0 } else { lay.shut.1 };
                if shut != 0 {
                    let up = ecy - shut;
                    let iv = rrect(y, cx, up, w + 4 * K, h, p.er);
                    let (a, b) = (cx - w * 65 / 100, cx + w * 65 / 100);
                    if y < up {
                        paint(row, a, b, 0);
                    } else if let Some((c, d)) = iv {
                        paint(row, c.max(a), d.min(b), 0);
                    }
                }
                if la != 0 || lb != 0 {
                    let top = ecy - h / 2;
                    let slope = (lb - la) * 16 / w.max(1);
                    if y >= top && y < top + h {
                        lid_cut(row, y, cx - w / 2, cx + w / 2, top + la, slope, dark);
                    }
                }
                if p.happy > 2 * K {
                    if let Some((a, b)) = ellipse(y, cx, ecy + h * 55 / 100, w * 72 / 100, p.happy) {
                        // (with things going on behind it, only the eye itself is cut away)
                        let (lo, hi) = if lay.news.is_some() { body.map_or((0, 0), |b| (b.0 - 2 * K, b.1 + 2 * K)) } else { (0, W * K) };
                        paint(row, a.max(lo), b.min(hi), dark);
                    }
                }
            }
        }

        // eyebrows: they carry most of the expression
        if !pal.flow {
            let th = 10 * K * p.bv / 100;
            for (cx, w, sc, bh, la, lb, inner_right) in [
                (lcx, lay.lw, p.lscale, p.bhl, p.la, p.lb, true),
                (rcx, lay.rw, p.rscale, p.bhr, p.ra, p.rb, false),
            ] {
                if sc < 30 {
                    continue; // winking eye keeps its brow only as a low bar
                }
                let ntop = ecy - p.eh * sc / 200;
                let by = (ntop + (la + lb) / 2 - bh).max(th / 2 + 6 * K); // never off the top of the screen
                // inner end of the left eyebrow is its right end
                let slope = -p.bt * 16 / (w * 9 / 10).max(1) * if inner_right { 1 } else { -1 };
                brow(row, y, cx, by, w * 9 / 10, th, slope, pal.brow);
            }
        }

        // mouth
        if p.open_h > 4 * K && p.open_w > 4 * K {
            if p.full != 0 {
                let cy = myb + p.open_h / 2 - 8 * K;
                fill(row, ellipse(y, mcx, cy, p.open_w / 2, p.open_h / 2), pal.mouth);
                fill(row, ellipse(y, mcx, cy + p.open_h / 6, p.open_w / 3, p.open_h / 3), dark);
            } else if y >= myb {
                fill(row, ellipse(y, mcx, myb, p.open_w / 2, p.open_h), pal.mouth);
                if y < myb + p.open_h - 2 * K {
                    // tongue, clipped to the mouth
                    if let (Some((a, b)), Some((ta, tb))) = (
                        ellipse(y, mcx, myb, p.open_w / 2, p.open_h),
                        ellipse(y, mcx, myb + p.open_h, p.open_w * 28 / 100, p.open_h * 5 / 10),
                    ) {
                        paint(row, ta.max(a + 4 * K), tb.min(b - 4 * K), pal.tongue);
                    }
                }
            }
        } else if p.mw > 4 * K {
            let s = p.sag;
            let mag = s.abs();
            if K > 1 && mag >= 3 * K {
                // drawn big, the quick way below shows its flat ends: here it's a ring cut off square to
                // itself, with a round end on each side
                let ym = if s > 0 { y } else { 2 * myb - y };
                let c2 = (p.mw as i64) * (p.mw as i64) / 4;
                let r = ((c2 + (mag as i64) * (mag as i64)) / (2 * mag as i64)) as i32;
                let yc = myb + mag - r;
                let (half, rm) = (p.mt / 2, r - p.mt / 2);
                let xe = (p.mw / 2 - half).max(1).min(rm);
                let ye = yc + isqrt64((rm as i64 * rm as i64 - xe as i64 * xe as i64) as u64) as i32;
                if ym > yc {
                    let across = |r: i32| isqrt64((r as i64 * r as i64 - (ym - yc) as i64 * (ym - yc) as i64).max(0) as u64) as i32;
                    let (o, i) = (across(r), across(r - p.mt));
                    let cut = if ye > yc { ((ym - yc) as i64 * xe as i64 / (ye - yc) as i64).min(o as i64) as i32 } else { o };
                    if i == 0 {
                        paint(row, mcx - cut, mcx + cut, pal.mouth);
                    } else if cut > i {
                        paint(row, mcx - cut, mcx - i, pal.mouth);
                        paint(row, mcx + i, mcx + cut, pal.mouth);
                    }
                }
                fill(row, ellipse(ym, mcx - xe, ye, half, half), pal.mouth);
                fill(row, ellipse(ym, mcx + xe, ye, half, half), pal.mouth);
            } else if mag < 3 * K {
                fill(row, rrect(y, mcx, myb + 2 * K, p.mw, p.mt, p.mt / 2), pal.mouth);
            } else {
                // circular arc through the mouth corners; frown = smile flipped upside down
                let ym = if s > 0 { y } else { 2 * myb - 1 - y };
                if ym >= myb && ym <= myb + mag {
                    let c2 = (p.mw as i64) * (p.mw as i64) / 4;
                    let r = (c2 + (mag as i64) * (mag as i64)) / (2 * mag as i64);
                    let yc = myb as i64 + mag as i64 - r;
                    let d2 = 2 * (ym as i64 - yc) + 1;
                    let ro = r;
                    let ri = r - p.mt as i64;
                    let ho = if d2 * d2 < 4 * ro * ro { (isqrt64((4 * ro * ro - d2 * d2) as u64) / 2) as i32 } else { 0 };
                    let hi = if ri > 0 && d2 * d2 < 4 * ri * ri { (isqrt64((4 * ri * ri - d2 * d2) as u64) / 2) as i32 } else { 0 };
                    if hi > 0 {
                        paint(row, mcx - ho, mcx - hi, pal.mouth);
                        paint(row, mcx + hi, mcx + ho, pal.mouth);
                    } else {
                        paint(row, mcx - ho, mcx + ho, pal.mouth);
                    }
                }
                // rounded ends
                let capy = if s > 0 { myb + p.mt / 2 } else { myb - p.mt / 2 + 1 };
                fill(row, ellipse(y, mcx - p.mw / 2 + p.mt / 2, capy, p.mt / 2, p.mt / 2), pal.mouth);
                fill(row, ellipse(y, mcx + p.mw / 2 - p.mt / 2, capy, p.mt / 2, p.mt / 2), pal.mouth);
            }
        }

        // a tear running down while sad
        if self.mood == Mood::Sad {
            let ph = ((now % 2600) as i32) * 100 / 2600;
            let ty = ecy + lh / 2 + 6 * K + ph * 130 * K / 100;
            if ph < 92 {
                tear(row, y, lcx - lay.lw / 2 + 14 * K, ty, 9 * K, pal.tear);
            }
        }

        if lay.drop.2 > 0 {
            tear(row, y, lay.drop.0, lay.drop.1, lay.drop.2, pal.tear);
        }

        // dizzy stars circling above the head
        if p.dizzy > 25 {
            for st in lay.stars.iter() {
                // scan-convert the 10-point outline: x where each edge crosses this row, filled in pairs
                let mut xs = [0i32; 10];
                let mut n = 0;
                for k in 0..10 {
                    let ((x0, y0), (x1, y1)) = (st[k], st[(k + 1) % 10]);
                    if (y0 <= y && y < y1) || (y1 <= y && y < y0) {
                        xs[n] = x0 + (y - y0) * (x1 - x0) / (y1 - y0);
                        n += 1;
                    }
                }
                let xs = &mut xs[..n];
                xs.sort_unstable();
                for pair in xs.chunks_exact(2) {
                    paint(row, pair[0], pair[1] + 1, pal.star);
                }
            }
        }

        if lay.dream.0 > 0 {
            dream(row, y, K, lay.dream, eye);
        }

        if self.sky_on(now) {
            sky(row, y, K, self.sky.0, now.saturating_sub(self.sky.1) as i32, self.sky.2.saturating_sub(now) as i32);
        }

        if lay.news.is_some() && self.net.is_none() {
            self.scene.front(row, K, y, self.eye());
        }
        if lay.paper == Some(true) {
            paper(row, y, K, &self.pieces);
        }

        self.signs::<K, R>(row, y, now, lay, eye, pal.zzz, true);
    }

    /// What goes round a face: Zzz, "!" and "?".
    #[inline(always)]
    fn signs<const K: i32, R: Row + ?Sized>(&self, row: &mut R, y: i32, now: u64, lay: &Layout, eye: u16, zzz: u16, naps: bool) {
        // sleepy Zzz drifting up and to the right, bigger as they go
        if naps && self.mood == Mood::Sleepy && (self.drowsy == 0 || lay.shut.0 > 0 && self.shut > 900) {
            for i in 0..3 {
                let t = (((now + i as u64 * 1000) % 3000) as i32) * 100 / 3000;
                let size = 13 * K + t * 24 * K / 100;
                let (zx, zy) = if self.corner {
                    (386 * K + t * 46 * K / 100, 250 * K - t * 146 * K / 100)
                } else {
                    (304 * K + t * 110 * K / 100, 190 * K - t * 108 * K / 100)
                };
                if t < 90 {
                    zed(row, y, zx, zy, size, 5 * K, zzz);
                }
            }
        }

        // listening "!" / thinking "?"
        for &(mx, my, ms, kind, bright) in lay.marks.iter() {
            if lay.news.is_some() || kind == 0 || bright <= 0 || y < my - ms / 2 - 2 * K || y > my + ms / 2 + 2 * K {
                continue;
            }
            let col = mix565(0, eye, bright);
            if kind == 1 {
                bang(row, y, mx, my, ms, col);
            } else {
                question(row, y, mx, my, ms, col);
            }
        }
    }

    /// This frame's picture made ready to be drawn `K` times as big, row by row (the desktop version).
    #[allow(dead_code)]
    pub fn still<const K: i32>(&mut self, now: u64, touch: Option<(u16, u16)>) -> Still {
        self.update(now, touch);
        if let Some(n) = self.net.as_mut().filter(|_| now.saturating_sub(self.drawn) >= 33) {
            self.drawn = now;
            n.paint(now);
        }
        let (mut p, mut l) = self.prepare(now);
        self.put_own(&mut l, now);
        if let Some(o) = &mut l.own {
            (o.x, o.y, o.side) = (o.x * K, o.y * K, o.side * K);
        }
        for v in [
            &mut p.ew, &mut p.eh, &mut p.er, &mut p.la, &mut p.lb, &mut p.ra, &mut p.rb, &mut p.happy, &mut p.heart, &mut p.sag, &mut p.mw, &mut p.mt, &mut p.open_w, &mut p.open_h, &mut p.blush,
            &mut p.bhl, &mut p.bhr, &mut p.bt, &mut l.lcx, &mut l.rcx, &mut l.ecy, &mut l.lw, &mut l.rw, &mut l.lh, &mut l.rh, &mut l.mcx, &mut l.myb, &mut l.pdx, &mut l.pdy, &mut l.hdx, &mut l.hdy,
            &mut l.shx, &mut l.shy, &mut l.fdy.0, &mut l.fdy.1, &mut l.shut.0, &mut l.shut.1, &mut l.drop.0, &mut l.drop.1, &mut l.drop.2,
        ] {
            *v *= K;
        }
        for v in l.stars.iter_mut().flatten() {
            *v = (v.0 * K, v.1 * K);
        }
        for m in l.marks.iter_mut() {
            (m.0, m.1, m.2) = (m.0 * K, m.1 * K, m.2 * K);
        }
        // where the eyes are is known to a fraction of a pixel
        let rest = |v: f32| (v * K as f32) as i32 - (v + 0.5) as i32 * K;
        l.lcx += rest(self.fl_lx);
        l.rcx += rest(self.fl_rx);
        l.ecy += rest(self.fl_y);
        // what moves by the clock alone: tears and Zzz
        let clock = if matches!(self.mood, Mood::Sad | Mood::Sleepy) || self.sky_on(now) { now } else { 0 };
        Still { pose: p, lay: l, now, key: (clock, self.theme as u8, self.eye(), self.top_reserved, self.bottom_reserved) }
    }
    #[allow(dead_code)]
    pub fn still_row<const K: i32, R: Row + ?Sized>(&self, s: &Still, row: &mut R, y: i32) {
        self.draw_row::<K, R>(&s.pose, row, y, s.now, &s.lay);
    }
}

/// A frame of the face, for `Face::still_row`.
#[allow(dead_code)]
pub struct Still {
    pose: Pose,
    lay: Layout,
    now: u64,
    key: (u64, u8, u16, i32, i32),
}
#[allow(dead_code)]
impl Still {
    /// The row a card starts at, as it comes up over the face (Message Animations).
    pub fn card_from(&self) -> Option<i32> {
        self.lay.post.map(|p| p.0).filter(|y| *y < H)
    }
    /// Would it look the same as `o`?
    pub fn same(&self, o: &Still) -> bool {
        self.key == o.key && self.pose == o.pose && self.lay == o.lay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ellipse_ref(y: i32, cx: i32, cy: i32, rx: i32, ry: i32) -> Option<(i32, i32)> {
        if rx <= 0 || ry <= 0 {
            return None;
        }
        let d2 = 2 * (y - cy) + 1;
        let (ry4, d2s) = (4 * (ry as i64) * (ry as i64), (d2 as i64) * (d2 as i64));
        if d2s >= ry4 {
            return None;
        }
        let num = (rx as i64) * (rx as i64) * (ry4 - d2s) / ry4;
        let half = isqrt64(num as u64) as i32;
        Some((cx - half, cx + half))
    }

    #[test]
    fn ellipse_matches_reference() {
        for rx in (1..=250).step_by(3) {
            for ry in (1..=120).step_by(3) {
                for y in -130..130 {
                    assert_eq!(ellipse(y, 7, 0, rx, ry), ellipse_ref(y, 7, 0, rx, ry), "rx {rx} ry {ry} y {y}");
                }
            }
        }
    }
}
