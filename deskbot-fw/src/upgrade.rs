//! An update: what the face does while it's coming in, following how much of it has, and when it's done. Three ways:
//! levelling up, hatching from an egg, or powering up. The eyes that look like eyes are the face's own, in whatever
//! style is chosen (`Eyes` says where); everything round them is drawn here, a row at a time, in flat colours.
//!
//! The egg and the power are pixel art, on a grid of big squares (`Pen::pixels`); the eyes never are.
//!
//! `Scene` works out one picture at a time (`prepare`), and `back` and `front` draw a row of it. Places are in pixels of
//! the 480x480 face, times in seconds.

use super::fanfare::{self, FLICKER, GENTLE};
use super::motion::{sqrt, wave};
use super::{H, Row, W, drawn, letter, mix565, rgb565};

const VIOLET: u16 = rgb565(184, 161, 255);
const TEAL: u16 = rgb565(64, 214, 191);
const GOLD: u16 = rgb565(255, 199, 64);
const SUN: u16 = rgb565(255, 224, 108);
const AMBER: u16 = rgb565(255, 184, 31);
const WHITE: u16 = rgb565(242, 245, 250);
const GREY: u16 = rgb565(153, 153, 173);
const SHELL: u16 = rgb565(242, 240, 255);
const DARK: u16 = rgb565(13, 8, 5);
const DUSK: u16 = rgb565(41, 31, 77);
const FLASH: u16 = rgb565(255, 245, 209);

/// How big the squares of the pixel art are. (They go into 240 exactly, so both halves are the same.)
const CELL: f32 = 6.0;

/// When the words start to go (ms after it began), and how long it all takes: until the last arrow has gone.
const fn ends(style: u8) -> i32 {
    match style {
        2 => 8400,
        3 => 6600,
        _ => 4800,
    }
}
pub const fn length(style: u8) -> i32 {
    ends(style) + 1450
}
/// How much has to be in for the egg to rock, and how hard it does; and for each burst of power.
const ROCKS: [(u8, f32); 7] = [(25, 0.5), (40, 0.7), (55, 0.9), (66, 1.1), (81, 1.2), (86, 1.3), (94, 1.5)];
const BURSTS: [(u8, f32); 4] = [(25, 1.0), (50, 1.0), (75, 1.0), (98, 1.0)];
/// The crack across the egg, from its middle.
const CRACK: [(f32, f32); 10] = [(-100.0, 14.0), (-74.0, -8.0), (-52.0, 16.0), (-30.0, -12.0), (-8.0, 14.0), (14.0, -14.0), (36.0, 12.0), (58.0, -10.0), (78.0, 14.0), (100.0, -4.0)];
/// Its spots: where, how wide, and whether they're violet.
const SPOTS: [(f32, f32, f32, bool); 7] = [(-52.0, -50.0, 24.0, true), (38.0, -72.0, 17.0, false), (66.0, 2.0, 26.0, true), (-6.0, -12.0, 13.0, false), (-72.0, 46.0, 20.0, false), (-22.0, 78.0, 27.0, true), (48.0, 80.0, 18.0, false)];
/// Half how wide it is, in fifths of two pixels, from 122 above its middle to 118 below.
const EGG: [u8; 241] = [
    19, 32, 41, 49, 55, 61, 66, 71, 75, 79, 83, 86, 90, 93, 96, 99, 102, 105, 108, 110, 113, 116, 118, 120, 123, 125, 127, 129, 131, 133,
    135, 137, 139, 141, 143, 144, 146, 148, 150, 151, 153, 155, 156, 158, 159, 161, 162, 164, 165, 166, 168, 169, 170, 172, 173, 174, 176, 177, 178, 179,
    180, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 204, 205, 206, 207, 208, 209,
    209, 210, 211, 212, 212, 213, 214, 214, 215, 216, 216, 217, 218, 218, 219, 220, 220, 221, 221, 222, 222, 223, 224, 224, 225, 225, 226, 226, 227, 227,
    227, 228, 228, 229, 229, 229, 230, 230, 231, 231, 231, 232, 232, 232, 232, 233, 233, 233, 233, 234, 234, 234, 234, 234, 234, 235, 235, 235, 235, 235,
    235, 235, 235, 235, 235, 235, 235, 235, 235, 234, 234, 234, 234, 234, 233, 233, 233, 232, 232, 232, 231, 231, 230, 230, 229, 229, 228, 228, 227, 226,
    226, 225, 224, 223, 223, 222, 221, 220, 219, 218, 217, 216, 215, 214, 212, 211, 210, 209, 207, 206, 204, 203, 201, 199, 198, 196, 194, 192, 190, 188,
    186, 184, 182, 179, 177, 174, 172, 169, 166, 163, 160, 157, 153, 150, 146, 142, 138, 133, 129, 124, 119, 113, 107, 100, 93, 85, 75, 64, 50, 30,
    0,
];
const EGG_TOP: f32 = -122.0;
const EGG_FOOT: f32 = 118.0;
/// Where its middle is: between the words above it and the box below.
const EGG_Y: f32 = 230.0;
/// The box with what's happening in it: left, top, right, foot.
const BOX: (f32, f32, f32, f32) = (36.0, 360.0, 444.0, 456.0);

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}
fn ease(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}
/// The sine of `x` radians.
fn sin(x: f32) -> f32 {
    wave(x * 0.159_154_94)
}
/// Up and down between -1 and 1, once for each whole `x`.
pub(super) fn wobble(x: f32) -> f32 {
    wave(x)
}
fn cos(x: f32) -> f32 {
    wave(x * 0.159_154_94 + 0.25)
}
/// Dying away: about e to the minus `x`, for `x` from 0 up.
pub(super) fn dying(x: f32) -> f32 {
    let d = 1.0 + x * (0.25 + x * (0.03125 + x * 0.0026));
    1.0 / (d * d * d * d)
}
fn floor(x: f32) -> i32 {
    x as i32 - (x < x as i32 as f32) as i32
}
fn part(x: f32) -> f32 {
    x - floor(x) as f32
}
/// Something between 0 and 1 that's always the same for these two.
fn dice(i: u32, n: u32) -> f32 {
    let mut h = (i + 1).wrapping_mul(0x9E37_79B1) ^ (n + 1).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    (h % 1000) as f32 / 1000.0
}
/// `a` with this much (0 to 1) of `b` over it.
fn over(a: u16, b: u16, k: f32) -> u16 {
    mix565(a, b, (k.clamp(0.0, 1.0) * 100.0 + 0.5) as i32)
}

/// Where the face's own eyes go: their middles, half their width and height, how much of it is up to this (0 = the face
/// does as it likes), whether they're there at all, and how far brows and mouth have gone.
#[derive(Clone, Copy, Default)]
pub struct Eyes {
    pub x: [f32; 2],
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub on: f32,
    pub gone: bool,
    pub bare: f32,
}
/// A five-cornered piece of something, and its colours (above and below `lit`).
#[derive(Clone, Copy, Default)]
struct Bit {
    at: [(f32, f32); 5],
    col: [u16; 2],
    lit: f32,
}
/// A tongue of flame: how far out it starts, its tip, and where the next one starts.
#[derive(Clone, Copy, Default)]
struct Tongue {
    a: (f32, f32),
    tip: (f32, f32),
    b: (f32, f32),
}
const TONGUES: usize = 7;
#[derive(Clone, Copy, Default)]
struct Blaze {
    col: u16,
    wide: f32,
    foot: f32,
    top: f32,
    peak: f32,
    t: [[Tongue; TONGUES + 1]; 2],
}
#[derive(Clone, Copy, Default)]
struct Egg {
    /// 0 = there isn't one
    size: f32,
    y: f32,
    lean: f32,
    squash: f32,
    crack: f32,
    gap: f32,
    look: f32,
    blink: f32,
    /// shell, violet, teal, and the same in the shade, and in the deepest; the line of the crack; round the outside; inside
    col: [[u16; 3]; 3],
    line: u16,
    edge: u16,
    inside: u16,
    shadow: bool,
}
const DOTS: usize = 80;
const BITS: usize = 26;
const BANDS: usize = 10;
/// The blaze thins out towards the middle: how far out each step is (of the hole in it), and how much is left there.
const THIN: [(f32, f32); 6] = [(0.93, 0.9), (0.86, 0.69), (0.79, 0.49), (0.72, 0.28), (0.62, 0.16), (0.5, 0.08)];
/// Rows are looked at in bands this tall, to know which of the many small things could be in one. (There's room for 16
/// more above and below, for when everything shakes.)
const TALL: usize = 16;
const NEAR: usize = 32;

pub struct Scene {
    pub style: u8,
    version: [u8; 3],
    /// what it was before, if that's known, and what the bot's called
    was: [u8; 3],
    name: [u8; 20],
    /// several show it together: the bar, the pieces and most words are for all of them, so they aren't in this picture
    pub shared: bool,
    /// only for fun, with no update about: no bar, no numbers and nothing about versions
    pub plain: bool,
    /// without the box of words: the Companions put that somewhere else
    pub wordless: bool,
    /// an update coming in: since when, how much of it is, how much is shown (that eases), the last picture, how many of
    /// the steps above have gone by, and when the last did
    coming: Option<(u64, u8)>,
    p: f32,
    drawn: u64,
    steps: u8,
    step_at: u64,
    /// what has made its sound: the last piece of experience or the last time the egg stirred, and how many of the steps;
    /// and when the power's next pulse is
    caught: i32,
    heard: u8,
    /// the last few pieces of experience, newest first: when each goes in (s), which note it has, and how many came before
    pieces: [(f32, u8, i32); 4],
    pulse: u64,
    // ---- this picture ----
    t: f32,
    pub eyes: Eyes,
    /// everything is moved by this much
    shake: (f32, f32),
    /// a flash of this over everything, 0 to 100
    flash: (u16, i32),
    /// eyes that are only light: how big, and how round their corners are
    ghost: f32,
    /// stars (x, y, size, colour) or sparks
    dots: [(f32, f32, f32, u16); DOTS],
    bits: [Bit; BITS],
    glow: [u16; BANDS],
    glow_r: f32,
    egg: Egg,
    blaze: [Blaze; 3],
    blaze_y: f32,
    fire: f32,
    pillar: f32,
    /// the colours of those steps, over each layer, and of the column of light from its middle out
    thin: [[u16; 6]; 3],
    column: [u16; 7],
    /// which dots and bits are in each band
    near: [([u32; 3], u32); NEAR],
    /// rings going out: how big, how thick, how bright
    rings: [(f32, f32, f32); 4],
    ring_y: f32,
    ground: f32,
    strain: (bool, f32),
    bolt: [Option<[(f32, f32); 8]>; 2],
    /// how high the broken ground is all round, 0 to 1
    rubble: f32,
}

/// One row being drawn: `y` is where it is on the face.
struct Pen<'a, R: Row + ?Sized> {
    row: &'a mut R,
    k: f32,
    y: f32,
    odd: bool,
    ox: f32,
    flash: (u16, i32),
    /// pixel art: how big its squares are in the row's own pixels (0 = it isn't), where they start from, and where the row
    /// really is (`y` is then the middle of its squares)
    cell: f32,
    from: f32,
    fine: f32,
}
impl<R: Row + ?Sized> Pen<'_, R> {
    /// From here on, in big squares.
    fn pixels(&mut self) -> &mut Self {
        let n = floor(self.y / CELL);
        (self.cell, self.from) = (CELL * self.k, self.ox * self.k);
        (self.y, self.odd) = ((n as f32 + 0.5) * CELL, n & 1 == 1);
        self
    }
    /// To the nearest edge of a square.
    fn snap(&self, x: f32) -> i32 {
        floor(floor((x - self.from) / self.cell + 0.5) as f32 * self.cell + self.from + 0.5)
    }
    fn tint(&self, col: u16) -> u16 {
        if self.flash.1 > 0 { mix565(col, self.flash.0, self.flash.1) } else { col }
    }
    /// From `a` to `b`, with smooth ends.
    fn run(&mut self, a: f32, b: f32, col: u16) {
        let col = self.tint(col);
        let most = (W + 4) as f32 * self.k;
        let (a, b) = (((a + self.ox) * self.k).max(-4.0), ((b + self.ox) * self.k).min(most));
        if b <= a {
            return;
        }
        if self.cell > 0.0 {
            let (a, b) = (self.snap(a), self.snap(b));
            if b > a {
                self.row.span(a, b, col);
            }
            return;
        }
        let (x0, x1) = (floor(a), floor(b));
        if x0 == x1 {
            self.row.part(x0, col, ((b - a) * 256.0) as i32);
        } else {
            self.row.part(x0, col, 256 - ((a - x0 as f32) * 256.0) as i32);
            self.row.span(x0 + 1, x1, col);
            self.row.part(x1, col, ((b - x1 as f32) * 256.0) as i32);
        }
    }
    /// The same to the nearest pixel: next to something else of about the same colour.
    fn flat(&mut self, a: f32, b: f32, col: u16) {
        if self.cell > 0.0 {
            return self.run(a, b, col);
        }
        let col = self.tint(col);
        let (a, b) = (floor((a + self.ox) * self.k + 0.5), floor((b + self.ox) * self.k + 0.5));
        if b > a {
            self.row.span(a, b, col);
        }
    }
    /// To the left (0) or right (1) of the middle, from `a` to `b` out: smooth at the far end only.
    fn wing(&mut self, s: usize, a: f32, b: f32, col: u16) {
        if self.cell > 0.0 {
            return if s == 0 { self.run(240.0 - b, 240.0 - a, col) } else { self.run(240.0 + a, 240.0 + b, col) };
        }
        let col = self.tint(col);
        let mid = (240.0 + self.ox) * self.k;
        let (a, b) = (a * self.k, b * self.k);
        if s == 0 {
            let x = floor(mid - b);
            self.row.part(x, col, ((x as f32 + 1.0 - mid + b) * 256.0) as i32);
            self.row.span(x + 1, floor(mid - a + 0.5), col);
        } else {
            let x = floor(mid + b);
            self.row.span(floor(mid + a + 0.5), x, col);
            self.row.part(x, col, ((mid + b - x as f32) * 256.0) as i32);
        }
    }
    /// How far this row of an ellipse goes to each side of its middle.
    fn half(&self, cy: f32, rx: f32, ry: f32) -> Option<f32> {
        let d = self.y - cy;
        (d.abs() < ry).then(|| rx * sqrt(1.0 - d * d / (ry * ry)))
    }
    fn oval(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: u16) {
        if let Some(h) = self.half(cy, rx, ry) {
            self.run(cx - h, cx + h, col);
        }
    }
    /// A star with four points.
    fn star(&mut self, x: f32, y: f32, r: f32, col: u16) {
        if self.cell > 0.0 {
            // a cross of squares
            let (arm, x) = (floor(r / CELL * 0.8 + 0.5), floor(x / CELL));
            let d = floor(self.y / CELL) - floor(y / CELL);
            let w = if d == 0 { arm } else if d.abs() <= arm { 0 } else { return };
            return self.run((x - w) as f32 * CELL, (x + w + 1) as f32 * CELL, col);
        }
        let d = (self.y - y).abs();
        if d < r {
            let q = 0.156 * r;
            let w = if d < q { r - d * (r - q) / q } else { (r - d) * q / (r - q) };
            self.run(x - w, x + w, col);
        }
    }
    /// A line with round ends, `r` half its thickness; only what's between `lo` and `hi`.
    fn line(&mut self, a: (f32, f32), b: (f32, f32), r: f32, col: u16, (lo, hi): (f32, f32)) {
        let (a, b) = if a.1 <= b.1 { (a, b) } else { (b, a) };
        let y = self.y;
        if y < a.1 - r || y > b.1 + r {
            return;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = sqrt(dx * dx + dy * dy).max(0.01);
        let (mut x0, mut x1) = (f32::MAX, f32::MIN);
        for p in [a, b] {
            let d = y - p.1;
            if d.abs() < r {
                let h = sqrt(r * r - d * d);
                (x0, x1) = (x0.min(p.0 - h), x1.max(p.0 + h));
            }
        }
        // the straight part: its four corners
        let (nx, ny) = (dy / long * r, -dx / long * r);
        let q = [(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)];
        for i in 0..4 {
            let (p, n) = (q[i], q[(i + 1) & 3]);
            if (p.1 <= y) != (n.1 <= y) {
                let x = p.0 + (y - p.1) * (n.0 - p.0) / (n.1 - p.1);
                (x0, x1) = (x0.min(x), x1.max(x));
            }
        }
        self.run(x0.max(lo), x1.min(hi), col);
    }
    /// Fat words: `drop(i)` is how far below its place letter `i` is, if it's there. With `edge`, only a dark edge round them.
    fn words(&mut self, text: &[u8], mut x: f32, top: f32, px: f32, col: u16, edge: bool, drop: impl Fn(i32) -> Option<f32>) {
        let more = if edge { 5.0 } else { 0.0 };
        if self.y < top - 32.0 - more {
            return;
        }
        for (i, &c) in text.iter().enumerate() {
            let w = if thin(c) { 1 } else { 3 };
            if let Some(d) = drop(i as i32) {
                // to a whole pixel, so that the letters stay sharp
                let dy = self.y - floor((top + d) * self.k + 0.5) as f32 / self.k;
                if dy >= -more && dy < 5.0 * px + more {
                    let bits = letter(c);
                    for (r, b) in bits.iter().enumerate() {
                        if dy < r as f32 * px - more || dy >= (r + 1) as f32 * px + more {
                            continue;
                        }
                        let b = if w == 1 { b << 1 } else { *b };
                        let mut n = 0;
                        while n < w {
                            let run = (n..w).take_while(|j| b >> (2 - j) & 1 == 1).count() as i32;
                            if run > 0 {
                                self.flat(x + n as f32 * px - more, x + (n + run) as f32 * px + more, col);
                            }
                            n += run.max(1);
                        }
                    }
                }
            }
            x += (w + 1) as f32 * px;
        }
    }
    /// The same with their middle at 240.
    fn middle(&mut self, text: &[u8], top: f32, px: f32, col: u16, edge: bool, drop: impl Fn(i32) -> Option<f32>) {
        self.words(text, 240.0 - width(text) as f32 * px / 2.0, top, px, col, edge, drop);
    }
}
/// Letters that are only a square wide.
fn thin(c: u8) -> bool {
    matches!(c, b'.' | b'!' | b'\'')
}
fn width(text: &[u8]) -> i32 {
    text.iter().map(|c| if thin(*c) { 2 } else { 4 }).sum::<i32>() - 1
}
/// A number as letters, up to 999.
fn digits(n: u32, out: &mut [u8], at: &mut usize) {
    if n > 99 {
        digits(n / 100, out, at);
    }
    if n > 9 {
        (out[*at], *at) = (b'0' + (n / 10 % 10) as u8, *at + 1);
    }
    (out[*at], *at) = (b'0' + (n % 10) as u8, *at + 1);
}

impl Scene {
    pub const fn new() -> Self {
        const T: Tongue = Tongue { a: (0.0, 0.0), tip: (0.0, 0.0), b: (0.0, 0.0) };
        Scene {
            style: 1,
            version: [0; 3],
            was: [0; 3],
            name: *b"DESKBUDAI\0\0\0\0\0\0\0\0\0\0\0",
            coming: None,
            shared: false,
            wordless: false,
            plain: false,
            p: 0.0,
            drawn: 0,
            steps: 0,
            step_at: 0,
            caught: -1,
            heard: 0,
            pieces: [(-9.0, 0, -1); 4],
            pulse: 0,
            t: 0.0,
            eyes: Eyes { x: [0.0; 2], y: 0.0, w: 0.0, h: 0.0, on: 0.0, gone: false, bare: 0.0 },
            shake: (0.0, 0.0),
            flash: (0, 0),
            ghost: 0.0,
            dots: [(0.0, 0.0, 0.0, 0); DOTS],
            bits: [Bit { at: [(0.0, 0.0); 5], col: [0; 2], lit: 0.0 }; BITS],
            glow: [0; BANDS],
            glow_r: 0.0,
            egg: Egg { size: 0.0, y: 0.0, lean: 0.0, squash: 0.0, crack: 0.0, gap: 0.0, look: 0.0, blink: 0.0, col: [[0; 3]; 3], line: 0, edge: 0, inside: 0, shadow: false },
            blaze: [Blaze { col: 0, wide: 0.0, foot: 0.0, top: 0.0, peak: 0.0, t: [[T; TONGUES + 1]; 2] }; 3],
            blaze_y: 0.0,
            fire: 0.0,
            pillar: 0.0,
            thin: [[0; 6]; 3],
            column: [0; 7],
            near: [([0; 3], 0); NEAR],
            rings: [(0.0, 0.0, 0.0); 4],
            ring_y: 0.0,
            ground: 0.0,
            strain: (false, 0.0),
            bolt: [None; 2],
            rubble: 0.0,
        }
    }

    /// It's done: from now on, `prepare` is told how long ago that was.
    pub fn done(&mut self, style: u8, version: [u8; 3]) {
        (self.style, self.version, self.coming) = (if style == 0 { 1 } else { style.min(3) }, version, None);
    }
    /// What the bot's called and which version it had (zeros if that isn't known), for the words.
    pub fn about(&mut self, name: &str, was: [u8; 3]) {
        self.was = was;
        // (only what there are letters for)
        if !name.is_empty() && name.len() <= self.name.len() && name.bytes().all(|c| c == b' ' || drawn(c.to_ascii_uppercase())) {
            self.name = [0; 20];
            self.name.iter_mut().zip(name.bytes()).for_each(|(a, b)| *a = b.to_ascii_uppercase());
        }
    }
    /// How much of an update has come in, or None when it's over.
    pub fn coming(&mut self, now: u64, style: u8, pct: Option<u8>) {
        let Some(pct) = pct.map(|p| p.min(100)) else {
            self.coming = None;
            return;
        };
        if self.coming.is_none() {
            (self.style, self.p, self.drawn, self.steps, self.step_at) = (if style == 0 { 1 } else { style.min(3) }, 0.0, now, 0, 0);
            (self.caught, self.heard, self.pulse, self.pieces) = (-1, 0, now + 700, [(-9.0, 0, -1); 4]);
        }
        self.coming = Some((self.coming.map_or(now, |c| c.0), pct));
        if self.style == 1 {
            // the next piece sets off once there's enough more for it: so each has a note of its own, however long this takes
            let t = (now.saturating_sub(self.coming.map_or(now, |c| c.0)) % 6_000_000) as f32 / 1000.0;
            let (last, note) = (self.pieces[0], (pct as usize * fanfare::PIECES as usize / 101) as u8);
            if (last.2 < 0 || note > last.1) && t >= last.0 - Self::FLY + Self::EVERY {
                self.pieces.rotate_right(1);
                self.pieces[0] = (t + Self::FLY, note, last.2 + 1);
            }
        }
        while self.steps_all().get(self.steps as usize).is_some_and(|s| s.0 <= pct) {
            (self.steps, self.step_at) = (self.steps + 1, now);
        }
    }
    pub fn is_coming(&self) -> bool {
        self.coming.is_some()
    }
    /// Something that's different for every picture.
    pub fn clock(&self) -> i32 {
        (self.t * 1000.0) as i32
    }
    /// What's behind everything: black, unless there's a flash.
    pub fn dark(&self) -> u16 {
        self.flashed(0)
    }
    fn flashed(&self, col: u16) -> u16 {
        mix565(col, self.flash.0, self.flash.1)
    }
    /// The eyes aren't all in their own colours: there's a flash, or they're turning into an egg.
    pub fn tints(&self) -> bool {
        self.flash.1 > 0 || self.eyes.bare > 0.0
    }
    pub fn tinted(&self, col: u16) -> u16 {
        self.flashed(over(col, SHELL, self.eyes.bare))
    }
    fn steps_all(&self) -> &'static [(u8, f32)] {
        if self.style == 2 { &ROCKS } else { &BURSTS }
    }

    /// Work out the picture for `now`; `t`: how long ago the update was done (ms), if one isn't coming in.
    pub fn prepare(&mut self, now: u64, t: i32) {
        (self.flash, self.ghost, self.glow_r, self.egg.size, self.fire, self.pillar, self.ground) = ((0, 0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (self.shake, self.strain, self.bolt, self.rubble) = ((0.0, 0.0), (false, 0.0), [None; 2], 0.0);
        self.rings = [(0.0, 0.0, 0.0); 4];
        self.dots.iter_mut().for_each(|d| d.2 = 0.0);
        self.bits.iter_mut().for_each(|b| b.lit = -1.0);
        if let Some((since, pct)) = self.coming {
            let dt = (now.saturating_sub(self.drawn) as f32 / 1000.0).min(0.25);
            self.drawn = now;
            self.p += (pct as f32 - self.p) * dt * 4.0;
            // (a long one: the loops all fit in 100 minutes)
            self.t = (now.saturating_sub(since) % 6_000_000) as f32 / 1000.0;
            self.eyes = Eyes { x: [158.0, 322.0], y: 268.0, w: 42.0, h: 62.0, on: ease(ramp(self.t, 0.0, 0.25)), gone: false, bare: 0.0 };
            let since_step = if self.steps == 0 { 99.0 } else { now.saturating_sub(self.step_at) as f32 / 1000.0 };
            match self.style {
                2 => self.egg_coming(since_step),
                3 => self.power_coming(since_step),
                _ => self.level_coming(),
            }
        } else {
            self.t = t as f32 / 1000.0;
            let end = ends(self.style) as f32 / 1000.0;
            let on = ease(ramp(self.t, 0.0, 0.2)) * (1.0 - ease(ramp(self.t, end + 0.95, end + 1.4)));
            self.eyes = Eyes { x: [158.0, 322.0], y: 178.0 + sin(self.t * 7.0) * 5.0, w: 44.0, h: 50.0, on, gone: false, bare: 0.0 };
            match self.style {
                2 => self.hatching(),
                3 => self.powered(),
                _ => self.levelled(),
            }
        }
        // where the small things are
        self.near = [([0; 3], 0); NEAR];
        let band = |y: f32| ((y + TALL as f32) as i32 / TALL as i32).clamp(0, NEAR as i32 - 1) as usize;
        for (i, d) in self.dots.iter().enumerate().filter(|d| d.1.2 > 0.0) {
            // (stars go up from their middle, sparks don't)
            let tall = if self.style == 3 { (0.0, d.2 * 4.0) } else { (d.2 + CELL, d.2 + CELL) };
            for n in &mut self.near[band(d.1 - tall.0)..=band(d.1 + tall.1)] {
                n.0[i / 32] |= 1 << (i % 32);
            }
        }
        for (i, b) in self.bits.iter().enumerate().filter(|b| b.1.lit > 0.0) {
            let (top, foot) = b.at.iter().fold((f32::MAX, f32::MIN), |m, c| (m.0.min(c.1), m.1.max(c.1)));
            for n in &mut self.near[band(top)..=band(foot)] {
                n.1 |= 1 << i;
            }
        }
        if self.fire > 0.0 {
            for (l, b) in self.thin.iter_mut().zip(&self.blaze) {
                for (c, s) in l.iter_mut().zip(THIN) {
                    *c = over(0, over(b.col, over(0, AMBER, self.fire), 0.8 * (1.0 - s.1)), s.1);
                }
            }
        }
        for (i, c) in self.column.iter_mut().enumerate() {
            *c = over(0, rgb565(255, 219, 107), (0.93 - i as f32 * 0.143) * self.pillar);
        }
    }
    fn near(&self, y: f32) -> &([u32; 3], u32) {
        &self.near[((y + TALL as f32).max(0.0) as usize / TALL).min(NEAR - 1)]
    }

    // ---------------------------------------------------------------- 1: level up

    /// At least this long between two pieces of experience, and how long each takes to get there (s).
    const EVERY: f32 = 0.385;
    const FLY: f32 = 0.62;
    /// A sound that's due while an update comes in, in `lead` ms if that can be known: one of `fanfare::coming`'s. Each is
    /// only given once.
    pub fn sound(&mut self, now: u64, lead: u64) -> Option<u8> {
        let (since, pct) = self.coming?;
        let soon = now + lead;
        let t = (soon.saturating_sub(since) % 6_000_000) as f32 / 1000.0;
        // (the last step it has got to: if several come at once, they make one sound)
        let step = (self.steps > self.heard && t > 1.0).then(|| self.steps - 1);
        if step.is_some() {
            self.heard = self.steps;
        }
        match self.style {
            2 => {
                let n = floor(t / Self::STIR);
                let stirs = n != self.caught && self.steps > 0 && now.saturating_sub(self.step_at) > 1200;
                self.caught = n;
                step.map(|s| fanfare::ROCK + s).or(stirs.then_some(fanfare::STIR))
            }
            3 => {
                if let Some(s) = step {
                    self.pulse = soon + 650;
                    return Some(fanfare::BURST + s);
                }
                (soon >= self.pulse).then(|| {
                    self.pulse = soon + fanfare::coming_ms(fanfare::PULSE + pct) as u64;
                    fanfare::PULSE + pct
                })
            }
            _ => {
                let p = self.pieces.iter().rev().find(|p| p.2 > self.caught && p.0 <= t)?;
                self.caught = p.2;
                Some(p.1)
            }
        }
    }
    fn level_coming(&mut self) {
        let t = self.t;
        let k = 0.5 + 0.5 * self.p / 100.0;
        let since = self.pieces.iter().map(|p| t - p.0).filter(|s| *s >= 0.0).fold(9.0, f32::min);
        let catch = if since < 0.3 { sin(since / 0.3 * 3.1416) } else { 0.0 };
        // it looks at the one that's nearest
        let mut look = 0.0;
        for p in self.pieces.iter().rev().filter(|p| p.2 >= 0) {
            let s = 1.0 - (p.0 - t) / Self::FLY;
            if s > 0.0 && s < 1.0 && look == 0.0 {
                look = if self.shared { -16.0 } else { side(p.2) * 16.0 } * s;
            }
        }
        let blink = if t % 2.3 > 2.2 { 0.12 } else { 1.0 };
        let e = &mut self.eyes;
        for (x, s) in e.x.iter_mut().zip([-1.0, 1.0]) {
            *x = 240.0 + s * 82.0 * (0.62 + 0.38 * k) + look * (1.0 - catch);
        }
        (e.y, e.w, e.h) = (268.0 - catch * 16.0, 42.0 * k * (1.0 + 0.14 * catch), 62.0 * k * (1.0 - 0.06 * catch) * blink);
    }
    fn levelled(&mut self) {
        let (t, e) = (self.t, &mut self.eyes);
        if t < 0.35 {
            let q = ease(t / 0.35);
            (e.y, e.w, e.h) = (268.0 + 26.0 * q, 42.0 * (1.0 + 0.22 * q), 62.0 * (1.0 - 0.34 * q));
        } else if t < 2.1 {
            let u = t - 0.35;
            let high = sin(u * 5.6).abs() * if u < 0.561 { 92.0 * 0.8 } else { 38.0 };
            let st = if u < 0.28 { 0.12 * cos(u * 5.6) } else { 0.0 };
            // (out of the squash quickly, not at once)
            let q = 1.0 - ramp(u, 0.0, 0.05);
            (e.y, e.w, e.h) = (294.0 - 79.0 * ease(ramp(u, 0.0, 0.3)) - high, 42.0 * (1.0 - st + 0.3 * q), 62.0 * (1.0 + st - 0.4 * q));
        } else {
            e.y += 20.0 * (1.0 - ramp(t, 2.1, 2.3));
        }
    }

    // ---------------------------------------------------------------- 2: evolution

    fn egg_look(&mut self, white: f32) {
        let w = rgb565(255, 255, 255);
        for (s, col) in self.egg.col.iter_mut().enumerate() {
            for (c, was) in col.iter_mut().zip([SHELL, VIOLET, TEAL]) {
                *c = over(over(was, rgb565(64, 51, 128), [0.0, 0.2, 0.42][s]), w, white);
            }
        }
        self.egg.edge = over(rgb565(92, 76, 156), w, white);
        (self.egg.line, self.egg.inside) = (over(rgb565(41, 31, 77), w, white), over(rgb565(18, 13, 36), w, white));
    }
    /// Left alone, the egg stirs this often (s).
    const STIR: f32 = 2.6;
    /// The two eyes run together into something round, from 0 to 1.
    fn merge(&mut self, u: f32) {
        let e = &mut self.eyes;
        e.x = [240.0 - 82.0 * (1.0 - u), 240.0 + 82.0 * (1.0 - u)];
        (e.y, e.w, e.h, e.bare) = (EGG_Y, 42.0 + 40.0 * u * u, 62.0 + 38.0 * u * u, (u * 3.0).min(1.0));
    }
    fn egg_coming(&mut self, since: f32) {
        let t = self.t;
        let u = ease(ramp(t, 0.35, 0.95));
        self.merge(u);
        if u < 0.98 {
            return;
        }
        (self.eyes.gone, self.eyes.bare) = (true, 1.0);
        let pop = t - 0.93;
        let mut lean = 0.0;
        if since < 0.8 {
            lean = ROCKS[self.steps as usize - 1].1 * 0.13 * sin(since * 21.0) * dying(since * 5.0);
        } else if self.steps > 0 {
            // a slow one: it still stirs now and then
            lean = 0.05 * sin(part(t / Self::STIR) * Self::STIR * 21.0) * dying(part(t / Self::STIR) * Self::STIR * 4.0) * ramp(since, 0.8, 2.0);
        }
        self.egg_look(0.0);
        self.egg = Egg {
            size: 0.9,
            y: EGG_Y,
            lean,
            squash: if pop < 1.5 { -0.16 * dying(pop * 7.0) * cos(pop * 24.0) } else { 0.0 },
            crack: ((self.p - 22.0) / 62.0).clamp(0.0, 1.0),
            gap: ((self.p - 84.0) / 16.0).max(0.0) * 32.0 * (0.8 + 0.25 * sin(t * 9.0)),
            look: 5.0 * sin(t * 3.0),
            blink: if t % 1.6 > 1.5 { 0.1 } else { 1.0 },
            shadow: true,
            ..self.egg
        };
        if pop < 0.5 {
            for i in 0..8 {
                let a = i as f32 * 0.7854;
                self.dots[i] = (240.0 + cos(a) * (100.0 + pop * 180.0), EGG_Y + sin(a) * (106.0 + pop * 40.0), 14.0 * (1.0 - pop * 2.0), if i % 2 == 1 { VIOLET } else { TEAL });
            }
        }
    }
    fn hatching(&mut self) {
        let t = self.t;
        let u = t - fanfare::HATCH as f32 / 1000.0;
        if u < 0.0 {
            self.eyes.bare = 1.0;
            let light = ease(ramp(t, 0.7, 1.7));
            if light > 0.0 {
                self.glow_r = 250.0 + 40.0 * sin(t * 6.0) + 150.0 * ramp(t, 3.7, 4.6);
                for (i, c) in self.glow.iter_mut().enumerate() {
                    *c = glow((i as f32 + 0.5) / BANDS as f32, light);
                }
                for (i, r) in self.rings.iter_mut().enumerate() {
                    let s = part(t * 0.9 + i as f32 / 4.0);
                    *r = (70.0 + s * 220.0, 3.0, 0.55 * (1.0 - s) * light);
                }
                let col = over(0, rgb565(217, 217, 255), 0.9 * light);
                for (i, d) in self.dots.iter_mut().take(46).enumerate() {
                    let i = i as u32;
                    let s = part(t * (0.7 + 0.5 * dice(i, 1)) + dice(i, 2));
                    let (a, r) = (dice(i, 0) * 6.2832 + s, (1.0 - s) * 300.0 + 30.0);
                    *d = (240.0 + cos(a) * r, 240.0 + sin(a) * r * 0.95, 9.0 * sin(s * 3.1416) + 1.0, col);
                }
            }
            // what it was, or what it's going to be? Quicker and quicker
            let puff = 1.0 + 0.05 * sin(t * 10.0);
            if t < 0.22 && !self.shared && !self.plain {
                self.merge(ease(ramp(t, 0.0, 0.2)));
                return;
            }
            self.eyes.gone = true;
            let turns: &[i32] = if self.shared || self.plain { &GENTLE } else { &FLICKER };
            if turns.iter().filter(|f| **f as f32 <= t * 1000.0).count() % 2 == 1 {
                self.ghost = puff;
                return;
            }
            self.egg_look(light);
            // (between several, or with no restart in between, the egg is already there)
            let pop = if self.shared || self.plain { t + 1.0 } else { t - 0.22 };
            let shut = 1.0 - light;
            self.egg = Egg {
                size: 0.9 * if light >= 1.0 { puff } else { 1.0 },
                y: EGG_Y,
                lean: 0.09 * sin(t * 19.0) * shut,
                squash: if pop < 1.0 { -0.16 * dying(pop * 7.0) * cos(pop * 24.0) } else { 0.0 },
                crack: 1.0,
                gap: 32.0 * shut * (0.8 + 0.25 * sin(t * 9.0)) * ramp(pop, 0.0, 0.12),
                look: 5.0 * sin(t * 3.0),
                blink: if t % 1.6 > 1.5 { 0.1 } else { 1.0 },
                shadow: false,
                ..self.egg
            };
            return;
        }
        self.flash = (rgb565(255, 255, 255), (92.0 * (1.0 - ramp(u, 0.2, 0.9))) as i32);
        if u < 2.0 {
            let gone = 1.0 - u.min(1.5) / 1.5;
            let q = 1.0 - gone * gone;
            for (i, d) in self.dots.iter_mut().take(24).enumerate() {
                let i = i as u32;
                let (a, v) = (dice(i, 0) * 6.2832, 140.0 + dice(i, 1) * 220.0);
                *d = (240.0 + cos(a) * v * q, 225.0 + sin(a) * v * q, (5.0 + dice(i, 2) * 9.0) * (1.0 - ramp(u, 0.7, 2.0)), [WHITE, VIOLET, rgb565(153, 230, 255)][i as usize % 3]);
            }
            for (i, b) in self.bits.iter_mut().take(12).enumerate() {
                let away = i as f32 - 5.5;
                let y = 250.0 + (-330.0 - 90.0 * dice(i as u32, 3)) * u + 640.0 * u * u;
                let col = [SHELL, VIOLET, SHELL, TEAL][i % 4];
                *b = bit((240.0 + away * 62.0 * u, y), 17.0 + dice(i as u32, 4) * 13.0, u * away * 1.6, &[(-1.0, 0.5), (-0.3, -0.8), (0.2, -0.2), (1.0, -0.6), (0.5, 0.7)], [col; 2]);
            }
        }
        let e = &mut self.eyes;
        if u < 1.7 {
            let k = 1.0 + 0.14 * dying(u * 3.0) * cos(u * 13.0);
            (e.y, e.w, e.h) = (205.0 + sin(u * 3.0) * 4.0, 42.0 * k, 62.0 * (2.0 - k) * if (1.05..1.15).contains(&u) { 0.12 } else { 1.0 });
        } else {
            e.y += 18.0 * (1.0 - ramp(u, 1.7, 1.9));
        }
    }

    // ---------------------------------------------------------------- 3: power up

    fn sparks(&mut self, t: f32, k: f32, n: usize) {
        for (i, d) in self.dots.iter_mut().take(n).enumerate() {
            let r = i as u32;
            let s = part(t * (0.6 + dice(r, 0)) + dice(r, 1));
            let x = dice(r, 2) * 480.0;
            *d = (x + (240.0 - x) * s * 0.25, 480.0 - s * 440.0, 2.0 + 3.5 * dice(r, 3), over(0, [GOLD, SUN, AMBER][i % 3], k * (1.0 - s)));
        }
    }
    fn stones(&mut self, t: f32, k: f32) {
        if k <= 0.02 {
            return;
        }
        // more and more of them, and bigger
        for (i, b) in self.bits.iter_mut().take(4 + (22.0 * k) as usize).enumerate() {
            let r = i as u32 + 40;
            let s = part(t * (0.11 + 0.13 * dice(r, 1)) + dice(r, 2));
            let mut x = 18.0 + dice(r, 0) * 444.0;
            if x > 150.0 && x < 330.0 && s > 0.3 {
                x += if x < 240.0 { -150.0 } else { 130.0 };
            }
            let a = k * sin(s * 3.1416);
            let col = over(0, rgb565(117, 107, 112), a);
            *b = bit((x, 470.0 - s * 400.0), (6.0 + dice(r, 3) * 13.0) * (0.75 + 0.6 * k), t * (dice(r, 4) - 0.5) * 3.0, &[(-1.0, -0.2), (-0.3, -1.0), (0.8, -0.6), (1.0, 0.4), (0.1, 0.9)], [col, over(col, rgb565(255, 204, 89), 0.55 * a)]);
        }
    }
    /// The blaze round the face: `h` how high, `a` how bright.
    fn burn(&mut self, y: f32, t: f32, h: f32, a: f32) {
        if a < 0.03 {
            return;
        }
        // (twelve pictures a second, as sprites have)
        let t = floor(t * 12.0) as f32 / 12.0;
        (self.blaze_y, self.fire) = (y, a);
        let q = (h / 130.0).clamp(0.0, 1.0);
        let mut under = 0;
        for (j, (b, (col, sc, al))) in self.blaze.iter_mut().zip([(AMBER, 1.0, 0.5), (rgb565(255, 190, 60), 0.8, 0.55), (rgb565(255, 216, 104), 0.62, 0.6)]).enumerate() {
            under = over(under, col, al);
            let wide = (168.0 + 22.0 * q) * (0.86 + 0.14 * sc);
            (b.col, b.wide, b.foot, b.top, b.peak) = (over(0, under, a), wide, y + 150.0, y - 60.0 - (70.0 + 120.0 * q) * sc, 20.0 * q);
            for (s, ts) in b.t.iter_mut().enumerate() {
                let sign = if s == 0 { -1.0 } else { 1.0 };
                let from = part(t * 1.5 + j as f32 * 0.33 + 0.5 * s as f32);
                // where the edge is, part `i` of the way up
                let edge = |i: usize| {
                    let u = ((i as f32 + from) / TONGUES as f32).min(1.0);
                    let c = wave(0.21 * u + 0.25);
                    let w = if u < 0.98 { wide * sqrt(c) * sqrt(sqrt(c)) } else { 12.0 };
                    (w, b.foot + (b.top - b.foot) * u, u)
                };
                for (i, tongue) in ts.iter_mut().enumerate() {
                    let (a, b) = (edge(i), edge(i + 1));
                    let f = (16.0 + 30.0 * q) * sc * (0.75 + 0.25 * sin(t * 17.0 + 240.0 + sign * a.0));
                    *tongue = Tongue { a: (a.0, a.1), tip: (a.0 + f * (1.0 - 0.4 * b.2), a.1 - (46.0 + 44.0 * q) * sc * (1.0 - 0.25 * b.2)), b: (b.0, b.1) };
                }
            }
        }
    }
    fn lightning(&mut self, n: usize, chance: f32, from: (f32, f32), out: (f32, f32), down: (f32, f32)) {
        let tick = floor(self.t * 20.0) as u32 + 777 * n as u32;
        if dice(tick, 9) >= chance {
            return;
        }
        let s = if dice(tick, 8) < 0.5 { -1.0 } else { 1.0 };
        let (a, b) = ((240.0 + s * from.0, from.1), (240.0 + s * (out.0 + dice(tick, 7) * (out.1 - out.0)), down.0 + dice(tick, 6) * (down.1 - down.0)));
        let mut p = [a; 8];
        for (i, q) in p.iter_mut().enumerate().skip(1) {
            let (u, j) = (i as f32 / 7.0, if i < 7 { 40.0 } else { 0.0 });
            *q = (a.0 + (b.0 - a.0) * u + j * (dice(tick, 10 + i as u32) - 0.5), a.1 + (b.1 - a.1) * u + j * (dice(tick, 20 + i as u32) - 0.5));
        }
        self.bolt[n] = Some(p);
    }
    fn tremble(&mut self, by: f32) {
        let tick = floor(self.t * 20.0) as u32;
        self.shake = ((dice(tick, 1) - 0.5) * 2.0 * by, (dice(tick, 2) - 0.5) * 2.0 * by);
    }
    fn power_coming(&mut self, since: f32) {
        let t = self.t;
        let burst = (1.0 - since / 0.7).max(0.0);
        // all of it grows with the update, and jumps at each burst
        let level = (self.p / 100.0).clamp(0.0, 1.0);
        self.tremble((1.0 + 6.0 * level + (4.0 + 5.0 * level) * burst) * ramp(t, 0.4, 0.8));
        self.rubble = level * (0.35 + 0.65 * level) + 0.12 * burst * level;
        self.sparks(t, 0.25 + 0.75 * level, 16 + (64.0 * level) as usize);
        self.ground = 0.2 + 0.8 * level;
        self.stones(t, level);
        if since < 0.6 {
            let d = since / 0.6;
            self.rings[0] = (70.0 + d * 300.0, 22.0 * (1.0 - d) + 1.0, 0.8 * (1.0 - d));
        }
        self.ring_y = 285.0;
        let lit = ramp(self.p, 3.0, 24.0);
        self.burn(300.0, t, (26.0 + 70.0 * level + 60.0 * burst) * lit, (0.5 + 0.3 * level + 0.2 * burst) * lit);
        self.eyes.y = 290.0;
        if t < 0.7 {
            self.eyes.h = 62.0 * (1.0 - 0.75 * ramp(t, 0.3, 0.7));
        } else if burst > 0.45 {
            (self.eyes.w, self.eyes.h) = (42.0 + 4.0 * burst, 62.0 * (0.35 + 0.65 * burst));
        } else {
            (self.eyes.gone, self.strain) = (true, (true, 290.0));
        }
        if level > 0.3 {
            self.lightning(0, 0.7 * level, (130.0, 300.0), (190.0, 235.0), (190.0, 430.0));
        }
        if level > 0.65 {
            self.lightning(1, 0.8 * level, (120.0, 250.0), (180.0, 238.0), (20.0, 300.0));
        }
    }
    fn powered(&mut self) {
        let t = self.t;
        let u = t - fanfare::BLAST as f32 / 1000.0;
        self.ring_y = 215.0;
        if u < 0.0 {
            // still, and then it all comes at once
            let k = ease(ramp(t, 0.5, 2.3));
            // (with no restart in between it's all there already, only a little lower)
            let (k, low) = if self.plain { (0.8 + 0.2 * k, 55.0 * (1.0 - ease(ramp(t, 0.0, 0.6)))) } else { (k, 0.0) };
            self.tremble(9.0 * k);
            self.sparks(t * 1.5, k, 80);
            self.stones(t + 3.0, k);
            self.ground = k;
            self.rubble = (1.0 + 0.15 * k) * if self.plain { 1.0 } else { ease(ramp(t, 0.1, 1.0)) };
            self.burn(245.0 + low, t, 120.0 * k, 0.8 * k);
            self.eyes.y = 235.0 + low;
            if t < 0.16 && !self.plain {
                self.eyes.h = 62.0 * (1.0 - 0.85 * t / 0.16);
            } else {
                (self.eyes.gone, self.strain) = (true, (true, 235.0 + low));
            }
            if k > 0.35 {
                self.lightning(0, 0.4 + 0.5 * k, (120.0, 240.0), (180.0, 238.0), (30.0, 440.0));
                self.lightning(1, k - 0.1, (120.0, 240.0), (180.0, 238.0), (30.0, 440.0));
            }
            return;
        }
        let end = ends(3) as f32 / 1000.0;
        self.tremble(13.0 * (1.0 - ramp(u, 0.0, 0.7)));
        let fade = 1.0 - ramp(t, end - 0.6, end - 0.15);
        self.rubble = 1.15 * fade * (1.0 - 0.45 * ramp(u, 0.3, 1.6));
        self.pillar = 1.0 - ramp(u, 0.35, 1.1);
        for (r, d) in self.rings.iter_mut().zip([0.0, 0.16, 0.34]) {
            let s = (u - d) / 0.75;
            if s > 0.0 && s < 1.0 {
                *r = (60.0 + s * 330.0, 30.0 * (1.0 - s) + 1.0, 1.0 - s);
            }
        }
        if fade > 0.0 {
            self.sparks(t * 1.4, 0.8 * fade, 56);
        }
        self.stones(t, 1.0 - ramp(u, 0.5, 1.6));
        let float = sin(u * 3.0) * 6.0;
        self.burn(208.0 + float, t, 150.0 + 60.0 * (1.0 - ramp(u, 0.0, 0.8)), 0.95 * fade);
        let e = &mut self.eyes;
        if t < end - 0.2 {
            (e.y, e.w, e.h) = (196.0 + float, 42.0 + 10.0 * dying(u * 4.0), 60.0 + 8.0 * dying(u * 4.0));
        } else {
            // (from one to the other, not all at once)
            let k = ease(ramp(t, end - 0.2, end));
            (e.y, e.w, e.h) = (e.y + 10.0 + (18.0 + float - 10.0) * (1.0 - k), 42.0 + 2.0 * k, 60.0 - 10.0 * k);
        }
        self.lightning(0, 0.28 * fade, (135.0, 200.0), (185.0, 238.0), (20.0, 330.0));
        self.flash = (FLASH, (90.0 * (1.0 - ramp(u, 0.05, 0.4))) as i32);
    }
}
/// Which bits are set.
fn set(mut bits: u32) -> impl Iterator<Item = usize> {
    core::iter::from_fn(move || {
        let i = bits.trailing_zeros();
        bits &= bits.wrapping_sub(1);
        (i < 32).then_some(i as usize)
    })
}
/// Which side piece `i` of experience comes from.
fn side(i: i32) -> f32 {
    if dice(i as u32, 0) < 0.5 { -1.0 } else { 1.0 }
}
/// The light round the egg, from its middle (0) to its edge (1).
fn glow(r: f32, light: f32) -> u16 {
    let k = if r < 0.55 { r / 0.55 } else { (r - 0.55) / 0.45 };
    let (a, b) = if r < 0.55 { ((122.0, 102.0, 204.0), (19.0, 44.0, 78.0)) } else { ((19.0, 44.0, 78.0), (0.0, 0.0, 0.0)) };
    let c = |a: f32, b: f32| ((a + (b - a) * k) * light) as u8;
    rgb565(c(a.0, b.0), c(a.1, b.1), c(a.2, b.2))
}
/// A piece this big, turned by `a`.
fn bit(at: (f32, f32), size: f32, a: f32, shape: &[(f32, f32); 5], col: [u16; 2]) -> Bit {
    let (s, c) = (sin(a) * size, cos(a) * size);
    let mut b = Bit { at: [(0.0, 0.0); 5], col, lit: at.1 + size * 0.1 };
    for (p, q) in b.at.iter_mut().zip(shape) {
        *p = (at.0 + q.0 * c - q.1 * s, at.1 + q.0 * s + q.1 * c);
    }
    b
}

// -------------------------------------------------------------------- drawing: row `y` of the picture `prepare` made

impl Scene {
    fn pen<'a, R: Row + ?Sized>(&self, row: &'a mut R, k: i32, y: i32) -> Pen<'a, R> {
        // (shaken by whole pixels, so that squares stay square)
        let (sx, sy) = (floor(self.shake.0 + 0.5) as f32, floor(self.shake.1 + 0.5) as f32);
        let y1 = (y as f32 + 0.5) / k as f32 - sy;
        Pen { row, k: k as f32, y: y1, odd: y & 1 == 1, ox: sx, flash: self.flash, cell: 0.0, from: 0.0, fine: y1 }
    }
    /// What's behind the eyes. `corner`: how round the corners of the style's own eyes are, if they aren't ovals.
    pub fn back<R: Row + ?Sized>(&self, row: &mut R, k: i32, y: i32, corner: Option<f32>) {
        if self.flash.1 > 0 {
            row.span(0, W * k, mix565(0, self.flash.0, self.flash.1));
        }
        if self.coming.is_some() {
            let mut pen = self.pen(row, k, y);
            match self.style {
                2 => {
                    let p = pen.pixels();
                    self.stars(p);
                    self.draw_egg(p);
                }
                3 => self.draw_power(pen.pixels()),
                _ if self.shared => {}
                _ => self.experience(&mut pen),
            }
            return;
        }
        match self.style {
            2 => {
                if self.glow_r > 0.0 {
                    self.draw_glow(self.pen(row, k, y).pixels());
                } else {
                    self.arrows(&mut self.pen(row, k, y));
                }
                let mut pen = self.pen(row, k, y);
                let p = pen.pixels();
                self.stars(p);
                self.draw_bits(p);
                self.draw_egg(p);
                let p = &mut self.pen(row, k, y);
                if self.ghost > 0.0 {
                    let (w, h) = (42.0 * self.ghost, 62.0 * self.ghost);
                    for x in [158.0, 322.0] {
                        match corner {
                            None => p.oval(x, 235.0, w, h, 0xFFFF),
                            Some(r) => {
                                let (w, d) = (w * 1.2, (p.y - 235.0).abs() - (h - r));
                                if d < r {
                                    let cut = if d > 0.0 { r - sqrt(r * r - d * d) } else { 0.0 };
                                    p.run(x - w + cut, x + w - cut, 0xFFFF);
                                }
                            }
                        }
                    }
                }
            }
            3 => {
                self.draw_power(self.pen(row, k, y).pixels());
                self.arrows(&mut self.pen(row, k, y));
            }
            _ => self.arrows(&mut self.pen(row, k, y)),
        }
    }
    /// What's in front of them: the words, and lightning.
    pub fn front<R: Row + ?Sized>(&self, row: &mut R, k: i32, y: i32, eye: u16) {
        let p = &mut self.pen(row, k, y);
        if self.strain.0 {
            for (x, s) in [(158.0, -1.0), (322.0, 1.0)] {
                let (tip, y) = ((x - s * 30.0, self.strain.1), self.strain.1);
                p.line((x + s * 36.0, y - 24.0), tip, 7.5, eye, (0.0, 480.0));
                p.line(tip, (x + s * 36.0, y + 24.0), 7.5, eye, (0.0, 480.0));
            }
        }
        for b in self.bolt.iter().flatten() {
            let mut pen = self.pen(row, k, y);
            let p = pen.pixels();
            for (r, col) in [(CELL * 1.3, rgb565(120, 96, 40)), (CELL * 0.5, 0xFFFF)] {
                for s in b.windows(2) {
                    p.line(s[0], s[1], r, col, (-20.0, 500.0));
                }
            }
        }
        let p = &mut self.pen(row, k, y);
        if let Some((_, pct)) = self.coming {
            // (the words stay still)
            (p.ox, p.y) = (0.0, (y as f32 + 0.5) / k as f32);
            if self.plain {
                return;
            }
            if self.style == 2 && self.t > 0.5 {
                self.evolving(p, self.t - 0.5);
            }
            if p.y > 140.0 || self.shared {
                return;
            }
            let mut n = [0u8; 4];
            let mut len = 0;
            digits(pct as u32, &mut n, &mut len);
            n[len] = b'%';
            let n = &n[..len + 1];
            if self.style == 1 {
                self.bar(p, n);
                return;
            }
            for edge in [true, false] {
                if edge && self.style != 3 {
                    continue;
                }
                let (what, top): (&[u8], f32) = if self.style == 2 { (b"EVOLVING", 22.0) } else { (b"POWERING UP", 48.0) };
                p.middle(what, top, 5.0, if edge { DARK } else { GREY }, edge, |_| Some(0.0));
                p.middle(n, top + 36.0, 10.0, if edge { DARK } else { VIOLET }, edge, |_| Some(0.0));
            }
            return;
        }
        if self.plain && self.style == 2 {
            return;
        }
        if self.style == 2 && self.t * 1000.0 < fanfare::HATCH as f32 {
            self.evolving(p, self.t - 0.1);
            return;
        }
        // what it's done, and which version it is now
        let start = match self.style {
            2 => fanfare::HATCH as f32 / 1000.0 + 0.9,
            3 => fanfare::BLAST as f32 / 1000.0 + 0.6,
            _ => 0.8,
        };
        let end = ends(self.style) as f32 / 1000.0;
        // levelling up, the word bounces once more before it goes, in a wave from left to right
        let done: &[u8] = match (self.style, self.plain) {
            (3, true) => b"MAX POWER!",
            (3, _) => b"IT'S OVER",
            (_, true) => b"LEVEL UP!",
            _ => b"LEVELLED UP",
        };
        let bounce = |i: i32| {
            let u = (self.t - (end - 1.35) - i as f32 * 0.07) / 0.42;
            if self.style == 1 && u > 0.0 && u < 1.0 { sin(u * 3.1416) * 30.0 } else { 0.0 }
        };
        if self.t < start || p.y < 330.0 || self.shared && self.style != 2 {
            return;
        }
        let mut v = [0u8; 11];
        let mut len = 0;
        for (i, part) in self.version.into_iter().enumerate() {
            if i > 0 {
                (v[len], len) = (b'.', len + 1);
            }
            digits(part as u32, &mut v, &mut len);
        }
        if self.style == 2 {
            self.evolved(p, self.t - start, self.t - end, &v[..len]);
            return;
        }
        // each letter hops in after the one before, and drops out again
        let drop = |first: i32| {
            move |i: i32| {
                let late = (first + i) as f32;
                let (a, b) = (self.t - start - late * 0.055, self.t - end - late * 0.028);
                if a <= 0.0 || b > 0.45 {
                    return None;
                }
                let u = 1.0 - ramp(a, 0.0, 0.26);
                let hop = if a < 0.42 { sin(ramp(a, 0.15, 0.42) * 3.1416) * 14.0 } else { 0.0 };
                Some(u * u * 120.0 - hop + if b > 0.0 { b * b * 1700.0 } else { 0.0 })
            }
        };
        for edge in [true, false] {
            if edge && self.style != 3 {
                continue;
            }
            if self.plain {
                p.middle(done, 382.0, 9.0, if edge { DARK } else { VIOLET }, edge, |i| drop(0)(i).map(|d| d - bounce(i)));
                continue;
            }
            p.middle(done, 366.0, 7.0, if edge { DARK } else { VIOLET }, edge, |i| drop(0)(i).map(|d| d - bounce(i)));
            p.middle(&v[..len], 408.0, 10.0, if edge { DARK } else { WHITE }, edge, drop(done.len() as i32));
        }
    }

    /// Where the box of words is, if there is one: its left, top, right and bottom.
    #[allow(dead_code)]
    pub fn words_at(&self) -> Option<(f32, f32, f32, f32)> {
        if self.style != 2 || self.plain {
            return None;
        }
        let hatched = fanfare::HATCH as f32 / 1000.0;
        let drop = match self.coming {
            Some(_) => (self.t > 0.5).then_some(0.0),
            None if self.t < hatched => (self.t > 0.1).then_some(0.0),
            None => (self.t > hatched + 0.9).then(|| (self.t - ends(2) as f32 / 1000.0).max(0.0)).map(|u| u * u * 1100.0),
        }?;
        (BOX.1 + drop < 480.0).then_some((BOX.0, BOX.1 + drop, BOX.2, BOX.3 + drop))
    }
    fn name(&self) -> &[u8] {
        &self.name[..self.name.iter().position(|c| *c == 0).unwrap_or(self.name.len())]
    }
    /// The box while the egg is there: who's evolving.
    fn evolving<R: Row + ?Sized>(&self, p: &mut Pen<R>, t: f32) {
        if t > 0.0 {
            self.says(p, t, 0.0, &[b"WHAT? ", self.name()], &[b"IS EVOLVING!"]);
        }
    }
    /// And at the end: what it was, and what it is now.
    fn evolved<R: Row + ?Sized>(&self, p: &mut Pen<R>, t: f32, gone: f32, now: &[u8]) {
        let mut v = [0u8; 11];
        let mut len = 0;
        for (i, part) in self.was.into_iter().enumerate() {
            if i > 0 {
                (v[len], len) = (b'.', len + 1);
            }
            digits(part as u32, &mut v, &mut len);
        }
        let known = self.was != [0; 3] && self.was != self.version;
        let drop = if gone > 0.0 { gone * gone * 1100.0 } else { 0.0 };
        if known {
            self.says(p, t, drop, &[&v[..len], b" EVOLVED"], &[b"INTO ", now, b"!"]);
        } else {
            self.says(p, t, drop, &[self.name()], &[b"EVOLVED INTO ", now, b"!"]);
        }
    }
    /// A box of words along the bottom, `drop` below its place, with two lines typed out a letter at a time.
    fn says<R: Row + ?Sized>(&self, p: &mut Pen<R>, t: f32, drop: f32, one: &[&[u8]], two: &[&[u8]]) {
        let (x0, y0, x1, y1) = BOX;
        let y = p.y - drop;
        if self.wordless || !(y0..y1).contains(&y) {
            return;
        }
        // round the outside: a square off each corner, light, dark, and then the paper
        let d = floor((y - y0).min(y1 - y) / CELL);
        if d == 0 {
            p.flat(x0 + CELL, x1 - CELL, VIOLET);
            return;
        }
        p.flat(x0, x1, VIOLET);
        p.flat(x0 + CELL, x1 - CELL, DUSK);
        if d == 1 {
            p.flat(x0, x0 + CELL, VIOLET);
            return;
        }
        p.flat(x0 + 2.0 * CELL, x1 - 2.0 * CELL, SHELL);
        let mut typed = floor(t / 0.035);
        let long = |l: &[&[u8]]| l.iter().map(|w| width(w) + 1).sum::<i32>() - 1;
        let px = if long(one).max(long(two)) > 72 { 4.0 } else { 5.0 };
        for (line, top) in [(one, y0 + 20.0), (two, y0 + 52.0)] {
            let mut x = x0 + 24.0;
            for w in line {
                let n = typed;
                p.words(w, x, top + drop, px, DUSK, false, |i| (i < n).then_some(0.0));
                typed -= w.len() as i32;
                x += (width(w) + 1) as f32 * px;
            }
        }
    }

    /// Experience coming in from the sides, and +10 for some of it.
    fn experience<R: Row + ?Sized>(&self, p: &mut Pen<R>) {
        let t = self.t;
        for &(at, _, i) in self.pieces.iter().filter(|p| p.2 >= 0) {
            let (s, d) = ((t - at) / Self::FLY + 1.0, t - at);
            if s > 0.0 && s < 1.0 {
                let from = 180.0 + 260.0 * dice(i as u32, 1);
                let (x, y) = (240.0 + side(i) * 270.0 * (1.0 - s), from + (262.0 - from) * s - sin(s * 3.1416) * 70.0);
                let dy = (p.y - y).abs();
                let col = if i % 3 == 0 { GOLD } else { TEAL };
                if dy < 4.5 {
                    p.flat(x - 13.5, x + 13.5, col);
                } else if dy < 13.5 {
                    p.flat(x - 4.5, x + 4.5, col);
                }
            }
            if i % 3 == 0 && (0.0..0.6).contains(&d) {
                p.words(b"+10", 225.0 + side(i) * 92.0, 205.0 - d * 70.0, 5.0, over(0, GOLD, 1.0 - d / 0.6), false, |_| Some(0.0));
            }
        }
    }
    fn bar<R: Row + ?Sized>(&self, p: &mut Pen<R>, n: &[u8]) {
        let y = p.y;
        if !(68.0..106.0).contains(&y) {
            return;
        }
        p.words(b"XP", 66.0, 72.0, 6.0, GOLD, false, |_| Some(0.0));
        if y < 74.0 || y >= 100.0 {
            p.flat(130.0, 350.0, WHITE);
        } else {
            p.flat(124.0, 130.0, WHITE);
            p.flat(350.0, 356.0, WHITE);
            if (80.0..94.0).contains(&y) {
                p.flat(136.0, 136.0 + 8.0 * floor(self.p.min(100.0) * 0.26 + 0.5) as f32, TEAL);
            }
        }
        p.words(n, 368.0, 72.0, 6.0, WHITE, false, |_| Some(0.0));
    }
    /// Arrows going up, as in a game, until the words have gone.
    fn arrows<R: Row + ?Sized>(&self, p: &mut Pen<R>) {
        const X: [i16; 12] = [58, 422, 240, 118, 362, 28, 300, 180, 452, 90, 390, 215];
        let start = match self.style {
            2 => fanfare::HATCH as f32 / 1000.0 + 0.9,
            3 => fanfare::BLAST as f32 / 1000.0 + 0.5,
            _ => 0.35,
        };
        let last = floor((ends(self.style) as f32 / 1000.0 + 0.3 - start) / 0.13);
        let now = self.t - start;
        for i in floor((now - 1.15) / 0.13).max(0)..(floor(now / 0.13) + 1).min(last) {
            let s = now - i as f32 * 0.13;
            if !(0.0..1.15).contains(&s) {
                continue;
            }
            let px = if i % 3 != 0 { 7.0 } else { 5.0 };
            // (to a whole pixel: they're made of squares)
            let dy = p.y - floor(470.0 - s * 373.9) as f32;
            if dy < 0.0 || dy >= 7.0 * px {
                continue;
            }
            let n = floor(dy / px);
            let col = over(0, TEAL, ((1.15 - s) / 0.3).min(1.0) * if i % 3 != 0 { 0.95 } else { 0.6 });
            let x = X[i as usize % 12] as f32 - px / 2.0;
            for r in [n, n - 3] {
                if (0..4).contains(&r) {
                    let d = r as f32 * px;
                    p.flat(x - d, x - d + px, col);
                    p.flat(x + d, x + d + px, col);
                }
            }
        }
    }
    fn stars<R: Row + ?Sized>(&self, p: &mut Pen<R>) {
        for (i, bits) in self.near(p.y).0.into_iter().enumerate() {
            for b in set(bits) {
                let d = &self.dots[i * 32 + b];
                p.star(d.0, d.1, d.2, d.3);
            }
        }
    }
    fn draw_bits<R: Row + ?Sized>(&self, p: &mut Pen<R>) {
        let y = p.y;
        for i in set(self.near(y).1) {
            let b = &self.bits[i];
            let mut xs = [0.0f32; 4];
            let mut n = 0;
            for i in 0..5 {
                let (a, c) = (b.at[i], b.at[(i + 1) % 5]);
                if (a.1 <= y) != (c.1 <= y) && n < 4 {
                    xs[n] = a.0 + (y - a.1) * (c.0 - a.0) / (c.1 - a.1);
                    n += 1;
                }
            }
            let xs = &mut xs[..n & !1];
            xs.sort_unstable_by(f32::total_cmp);
            for q in xs.chunks_exact(2) {
                p.run(q[0], q[1], b.col[(y > b.lit) as usize]);
            }
        }
    }
    /// Light from the middle, in rings of one colour each, and brighter rings going out through it.
    fn draw_glow<R: Row + ?Sized>(&self, p: &mut Pen<R>) {
        let step = self.glow_r / BANDS as f32;
        // every other row half a ring further on, so that their edges don't show
        let more = if p.odd { 0.5 } else { 0.0 };
        let mut from = 0.0;
        for (i, col) in self.glow.iter().enumerate() {
            if let Some(h) = p.half(235.0, (i as f32 + 0.5 + more) * step, (i as f32 + 0.5 + more) * step) {
                if from == 0.0 {
                    p.flat(240.0 - h, 240.0 + h, *col);
                } else {
                    p.flat(240.0 - h, 240.0 - from, *col);
                    p.flat(240.0 + from, 240.0 + h, *col);
                }
                from = h;
            }
        }
        for r in &self.rings {
            if r.2 > 0.01 {
                let i = r.0 / step;
                let col = self.glow.get(i as usize).copied().unwrap_or(0);
                self.ring(p, 240.0, 240.0, (r.0, r.0), r.1, over(col, rgb565(191, 199, 255), r.2));
            }
        }
    }
    fn ring<R: Row + ?Sized>(&self, p: &mut Pen<R>, cx: f32, cy: f32, (rx, ry): (f32, f32), thick: f32, col: u16) {
        let q = if p.cell > 0.0 { thick.max(CELL) } else { thick } / 2.0;
        let Some(o) = p.half(cy, rx + q, ry + q) else { return };
        match p.half(cy, rx - q, ry - q) {
            Some(i) => {
                p.run(cx - o, cx - i, col);
                p.run(cx + i, cx + o, col);
            }
            None => p.run(cx - o, cx + o, col),
        }
    }

    // ---- the egg

    fn draw_egg<R: Row + ?Sized>(&self, p: &mut Pen<R>) {
        let e = &self.egg;
        if e.size <= 0.0 {
            return;
        }
        if e.shadow {
            p.oval(240.0, e.y + 109.0, 84.0, 11.0, rgb565(35, 32, 54));
        }
        // it stands on its foot: squashed from there, and leaning from there (a slant is near enough for so little)
        let foot = e.y + EGG_FOOT * e.size;
        let y = (p.y - foot) / (e.size * (1.0 - e.squash)) + EGG_FOOT;
        if y < EGG_TOP - e.gap - 4.0 || y >= EGG_FOOT {
            return;
        }
        let fine = (p.fine - foot) / (e.size * (1.0 - e.squash)) + EGG_FOOT;
        let mut t = Pen { row: &mut *p.row, k: p.k, y, odd: p.odd, ox: p.ox + 240.0 + (foot - p.y) * e.lean, flash: p.flash, cell: p.cell, from: p.from, fine };
        let wide = e.size * (1.0 + e.squash);
        if wide != 1.0 {
            // only while it's settling, or nothing but light: its spots don't matter then
            t.k *= wide;
            t.ox /= wide;
        }
        let p = &mut t;
        const ALL: (f32, f32) = (-200.0, 200.0);
        if e.gap < 0.5 {
            self.shell(p, y, ALL);
        } else if y > 17.0 {
            self.shell(p, y, ALL);
        } else if y < -15.0 - e.gap {
            self.shell(p, y + e.gap, ALL);
        } else {
            // someone's in there
            if let Some(w) = egg(y / 0.95) {
                p.run(-w * 0.95, w * 0.95, e.inside);
            }
            let big = core::mem::replace(&mut p.cell, 0.0);
            p.y = p.fine;
            for x in [-24.0, 24.0] {
                p.oval(x + e.look, 2.0 - e.gap * 0.35, 10.0, 15.0 * e.blink, WHITE);
            }
            (p.cell, p.y) = (big, y);
            self.half_shell(p, y, true);
            self.half_shell(p, y + e.gap, false);
        }
        if e.crack <= 0.0 {
            return;
        }
        for up in [0.0, e.gap] {
            let y = y + up;
            if y > -19.0 && y < 21.0 {
                p.y = y;
                let n = e.crack * 9.0;
                let w = egg(y).unwrap_or(0.0);
                for i in 0..9 {
                    let f = (n - i as f32).min(1.0);
                    if f <= 0.0 {
                        break;
                    }
                    let (a, b) = (CRACK[i], CRACK[i + 1]);
                    p.line(a, (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f), CELL * 0.55, e.line, (-w, w));
                }
            }
            if e.gap < 0.5 {
                break;
            }
        }
        if e.crack > 0.5 {
            p.y = y + e.gap;
            p.line(CRACK[3], (-40.0, -40.0), CELL * 0.5, e.line, ALL);
            p.line((-40.0, -40.0), (-24.0, -56.0), CELL * 0.5, e.line, ALL);
        }
        if e.crack > 0.8 {
            p.y = y;
            p.line(CRACK[6], (48.0, 38.0), CELL * 0.5, e.line, ALL);
            p.line((48.0, 38.0), (34.0, 56.0), CELL * 0.5, e.line, ALL);
        }
    }
    /// The part of the shell below the crack in this row, or above it.
    fn half_shell<R: Row + ?Sized>(&self, p: &mut Pen<R>, y: f32, below: bool) {
        let mut open: Option<(f32, f32)> = None;
        for s in CRACK.windows(2) {
            let (a, b) = (s[0], s[1]);
            let (ia, ib) = ((y > a.1) == below, (y > b.1) == below);
            let x = a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1);
            let now = match (ia, ib) {
                (true, true) => (a.0, b.0),
                (true, false) => (a.0, x),
                (false, true) => (x, b.0),
                _ => continue,
            };
            open = match open {
                Some(o) if now.0 <= o.1 + 0.01 => Some((o.0, now.1)),
                o => {
                    if let Some(o) = o {
                        self.shell(p, y, o);
                    }
                    Some(now)
                }
            };
        }
        if let Some(o) = open {
            self.shell(p, y, o);
        }
    }
    /// Row `y` of the whole shell (from its middle), as far as it's between these two.
    fn shell<R: Row + ?Sized>(&self, p: &mut Pen<R>, y: f32, (lo, hi): (f32, f32)) {
        let Some(w) = egg(y) else { return };
        let (a, b) = ((-w).max(lo), w.min(hi));
        if b <= a {
            return;
        }
        let was = core::mem::replace(&mut p.y, y);
        let col = &self.egg.col;
        // round the outside: as far in as the rows above and below go, and always a square
        let next = |y: f32| egg(y).unwrap_or(0.0);
        let inner = next(y - CELL).min(next(y + CELL)).min(w - CELL).max(0.0);
        p.run(a, b, self.egg.edge);
        let (a, b) = (a.max(-inner), b.min(inner));
        if b <= a {
            p.y = was;
            return;
        }
        // the shade is outside these two, to the right and below
        let reach = |p: &Pen<R>, x: f32, y: f32| p.half(y, 104.0, 124.0).map_or(-200.0, |h| h - x);
        let sun = [reach(p, 24.0, -20.0), reach(p, 4.0, -8.0)];
        let paint = |p: &mut Pen<R>, from: f32, to: f32, c: usize| {
            for (i, (lo, hi)) in [(-200.0, sun[0]), (sun[0], sun[1].max(sun[0])), (sun[1].max(sun[0]), 200.0)].into_iter().enumerate() {
                p.run(from.max(lo), to.min(hi), col[i][c]);
            }
        };
        paint(p, a, b, 0);
        // and where they meet, every other square is the other's
        for (i, x) in sun.into_iter().enumerate() {
            let n = floor(x / CELL + 0.5);
            let n = n - ((n & 1 == 1) != p.odd) as i32;
            let x = n as f32 * CELL;
            p.run(x.max(a), (x + CELL).min(b), col[i + (n as f32 * CELL + 3.0 < sun[i]) as usize][0]);
        }
        for (x, sy, r, violet) in SPOTS {
            if let Some(h) = p.half(sy, r, r * 0.9) {
                paint(p, (x - h).max(a), (x + h).min(b), 2 - violet as usize);
            }
        }
        // a little shine, slanted
        if let Some(h) = p.half(-78.0, 13.5, 18.0) {
            let x = -42.0 - (y + 78.0) * 0.35;
            p.run((x - h).max(a), (x + h).min(b), 0xFFFF);
        }
        p.y = was;
    }

    // ---- the blaze

    /// The ground breaking up round it, higher towards the sides, and glowing along the top.
    fn draw_rubble<R: Row + ?Sized>(&self, p: &mut Pen<R>) {
        const WIDE: f32 = 4.0 * CELL;
        if self.rubble < 0.03 || p.y < 330.0 {
            return;
        }
        let up = 480.0 - p.y;
        for i in 0..20 {
            let r = i as u32 + 90;
            let out = (i as f32 - 9.5).abs() / 9.5;
            // (each comes up in its own time, and is never quite still)
            let k = ramp(self.rubble, 0.6 * dice(r, 1), 0.6 * dice(r, 1) + 0.55);
            let high = k * (16.0 + 24.0 * dice(r, 0) + 84.0 * out * out) + 5.0 * k * dice(r, floor(self.t * 12.0) as u32 & 63);
            let x = i as f32 * WIDE;
            // one side of each is higher than the other
            let lean = if dice(r, 2) < 0.5 { [0.0, CELL] } else { [CELL, 0.0] };
            for (j, l) in lean.into_iter().enumerate() {
                let (a, left) = (x + j as f32 * WIDE / 2.0, high - l - up);
                if left > 0.0 {
                    let col = if left < CELL { rgb565(214, 150, 48) } else if left < 2.0 * CELL { rgb565(120, 96, 78) } else if (i + j) % 3 == 0 { rgb565(54, 44, 46) } else { rgb565(74, 62, 60) };
                    p.run(a, a + WIDE / 2.0, col);
                }
            }
        }
    }
    fn draw_power<R: Row + ?Sized>(&self, p: &mut Pen<R>) {
        let y = p.y;
        let light = self.pillar > 0.03;
        let step = 30.0 * self.pillar;
        if light {
            for (i, col) in self.column.iter().enumerate() {
                let (a, b) = (i as f32 * step, (i + 1) as f32 * step);
                p.flat(240.0 - b, 240.0 - a, *col);
                p.flat(240.0 + a, 240.0 + b, *col);
            }
        }
        for (i, bits) in self.near(y).0.into_iter().enumerate() {
            for b in set(bits) {
                let d = &self.dots[i * 32 + b];
                if y >= d.1 && y < d.1 + d.2 * 4.0 {
                    let x = floor(d.0 / CELL) as f32 * CELL;
                    p.run(x, x + CELL, d.3);
                }
            }
        }
        if self.ground > 0.0 && y > 395.0 {
            for i in 0..3 {
                let s = part(self.t * 1.4 + i as f32 / 3.0);
                let r = 70.0 + 240.0 * s;
                self.ring(p, 240.0, 446.0, (r, r * 0.13), 4.0, over(0, rgb565(255, 199, 77), 0.7 * self.ground * (1.0 - s)));
            }
        }
        self.draw_bits(p);
        self.draw_rubble(p);
        // how far out each layer of the blaze goes in this row, and the hole in the middle where the face is
        let mut edge = [[0.0f32; 3]; 2];
        let top = self.blaze_y - 156.0;
        let hole = if self.fire > 0.0 { p.half(self.blaze_y + 22.0, 168.0, 178.0) } else { None };
        if self.fire > 0.0 && y < self.blaze[0].foot + 16.0 {
            let clear = hole.unwrap_or(0.0);
            for (s, edge) in edge.iter_mut().enumerate() {
                let out = |p: &mut Pen<R>, a: f32, b: f32, col: u16| {
                    let a = a.max(clear);
                    if b > a {
                        p.wing(s, a, b, col);
                    }
                };
                for (b, e) in self.blaze.iter().zip(edge.iter_mut()) {
                    *e = b.edge(y, s);
                }
                for (j, b) in self.blaze.iter().enumerate() {
                    // each goes in as far as the next one's edge, and a little under it
                    let inner = if j < 2 { (edge[j + 1] - 1.0).max(0.0) } else { 0.0 };
                    let body = edge[j];
                    for t in &b.t[s] {
                        if y >= t.a.1 {
                            break; // (the rest are higher up)
                        }
                        if y >= t.tip.1 {
                            let v = (y - t.tip.1) / (t.a.1 - t.tip.1);
                            let o = t.a.0 + (t.tip.0 - t.a.0) * (1.0 - v * v * v);
                            let i = if y >= t.b.1 { body } else { t.tip.0 + (t.b.0 - t.tip.0) * (y - t.tip.1) / (t.b.1 - t.tip.1) };
                            if i <= body + 1.0 {
                                edge[j] = edge[j].max(o);
                            } else {
                                out(p, i, o, b.col);
                            }
                        }
                    }
                    out(p, inner, edge[j], b.col);
                }
            }
            if y > top && clear > 0.0 {
                // it thins out towards the middle
                let mut from = clear;
                for (i, (r, left)) in THIN.into_iter().enumerate() {
                    // (every other row a little further out, so that the steps don't show)
                    let r = if p.odd { r + 0.035 } else { r };
                    let to = p.half(self.blaze_y + 22.0, 168.0 * r, 178.0 * r).unwrap_or(0.0);
                    for (s, e) in edge.iter().enumerate() {
                        let reach = from.min(e[0].max(e[1]).max(e[2]));
                        if reach <= to {
                            continue;
                        }
                        let mid = (reach + to) / 2.0;
                        let on = if mid < e[2] { 2 } else if mid < e[1] { 1 } else { 0 };
                        let col = if light { over(self.column.get((mid / step) as usize).copied().unwrap_or(0), self.blaze[on].col, left) } else { self.thin[on][i] };
                        if s == 0 { p.flat(240.0 - reach, 240.0 - to, col) } else { p.flat(240.0 + to, 240.0 + reach, col) }
                    }
                    from = to;
                    if to <= 0.0 {
                        break;
                    }
                }
            }
        }
        // rings going out through all of it: the light goes on top of what's there
        for r in self.rings.iter().filter(|r| r.2 > 0.02) {
            let q = r.1.max(CELL) / 2.0;
            let Some(o) = p.half(self.ring_y, r.0 + q, r.0 + q) else { continue };
            let i = p.half(self.ring_y, r.0 - q, r.0 - q).unwrap_or(0.0);
            for s in 0..2 {
                let e = &edge[s];
                let clear = hole.unwrap_or(0.0);
                let zones = [(clear, 0), (e[2], self.blaze[2].col), (e[1], self.blaze[1].col), (e[0], self.blaze[0].col), (400.0, 0)];
                let mut from = i;
                for (to, under) in zones {
                    let to = o.min(to);
                    if to > from {
                        let col = over(under, rgb565(255, 214, 97), r.2);
                        if s == 0 { p.run(240.0 - to, 240.0 - from, col) } else { p.run(240.0 + from, 240.0 + to, col) }
                        from = to;
                    }
                }
            }
        }
    }
}
impl Blaze {
    /// How far out it goes at `y`, without its tongues.
    fn edge(&self, y: f32, s: usize) -> f32 {
        let t = &self.t[s];
        let across = |a: (f32, f32), b: (f32, f32)| a.0 + (b.0 - a.0) * (a.1 - y) / (a.1 - b.1);
        if y >= self.foot + 16.0 {
            0.0
        } else if y < self.top {
            // a point in the middle
            ((y - self.top + self.peak) * 12.0 / self.peak.max(1.0)).max(0.0)
        } else if y >= t[0].a.1 {
            across((self.wide * 0.55, self.foot + 16.0), t[0].a)
        } else {
            t.iter().find(|t| y >= t.b.1 && y < t.a.1).map_or(0.0, |t| across(t.a, t.b))
        }
    }
}
/// Half as wide as the egg is at `y` from its middle.
fn egg(y: f32) -> Option<f32> {
    let i = y - EGG_TOP;
    let n = i as usize;
    (i >= 0.0 && n < EGG.len()).then(|| {
        // (each is for the middle of its row)
        let (a, b) = (EGG[n] as f32, EGG[if part(i) < 0.5 { n.saturating_sub(1) } else { (n + 1).min(EGG.len() - 1) }] as f32);
        (a + (b - a) * (part(i) - 0.5).abs()) * 0.4
    })
}
const _: () = assert!(H == 480);
