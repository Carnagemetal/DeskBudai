//! No Internet: what the face does when the internet goes, while it's away, and when it's back. Five little films in pixel
//! art, 80 by 80 squares, with the face's own smooth eyes in them (never pixel art). The bridge says which one (`FILMS`).
//!
//! A film is one story: it goes wrong, then a stretch in the middle that goes round and round, then it's put right. `Show`
//! keeps the time and paints a picture into `Px` (in PSRAM), and `row` draws one row of that. The Windows Companion compiles
//! this file too, for its face and for its chat box. Places are in squares, times in seconds.

use super::motion::{sqrt, wave};
use super::upgrade::Eyes;
use super::{Row, letter};
use crate::model::{BigVec, big_vec};

/// One square is this many of the bot's pixels.
pub const CELL: i32 = 6;
pub const SIDE: i32 = 80;
const N: usize = (SIDE * SIDE) as usize;
/// How many there are: Desert Island, The Lighthouse, Deep Dive, The Jungle, The Arcade (1 to 5).
pub const FILMS: u8 = 5;
/// The part in the middle that repeats: from, to, and how long it takes to be ready to start again.
const LOOPS: [(f32, f32, f32); FILMS as usize] = [(4.6, 7.8, 1.0), (4.9, 7.9, 0.8), (4.9, 7.55, 0.7), (4.25, 7.3, 0.6), (4.38, 8.15, 0.9)];
/// When the story is over.
const END: f32 = 12.0;
/// How long it takes to come in over the usual face and to go again, and to go over from the middle to its being put right.
const FADE_MS: u64 = 450;
const OVER: f32 = 0.35;
/// What's round the eyes, so that they show in any colour.
const INK: u32 = 0x0B0A16;
pub const INK_565: u16 = to565(INK);
const TAU: f32 = core::f32::consts::TAU;

/// Chance, the same each time: 65536ths.
const DICE: [u16; 400] = [
    53694, 6860, 52435, 41268, 51019, 36856, 64352, 60152, 53890, 62178, 49130, 42567, 13481, 61328, 7907, 54417, 11358, 4411, 61945, 13047,
    47721, 7001, 25787, 55762, 14921, 34915, 38243, 32102, 3544, 3732, 19061, 41521, 2613, 23593, 48813, 2511, 64775, 3362, 20100, 58025,
    8491, 36933, 19079, 36380, 31069, 47784, 41877, 29663, 14419, 39463, 3804, 30445, 1143, 20953, 63084, 12933, 4606, 29102, 27952, 57588,
    34693, 47271, 10449, 53981, 42363, 46023, 59399, 43241, 9023, 33869, 58820, 47916, 58504, 969, 9320, 46261, 17424, 45064, 59326, 57248,
    21344, 60282, 58482, 65300, 1496, 2979, 49297, 61518, 45226, 1445, 49154, 32243, 17422, 49201, 62872, 40922, 12300, 53658, 34741, 15023,
    59432, 8541, 48604, 5769, 39649, 26258, 21650, 20963, 49500, 36293, 19089, 5511, 6957, 57489, 9800, 35095, 32021, 34595, 17641, 24961,
    51635, 2411, 54782, 3741, 24434, 25180, 24643, 56486, 53760, 30511, 53746, 64702, 30592, 11042, 52761, 59601, 20126, 18419, 13652, 853,
    36140, 51345, 21521, 34711, 8184, 58040, 876, 35751, 31161, 19956, 23249, 22403, 23729, 2789, 44203, 18391, 20895, 46790, 27622, 674,
    6417, 47612, 15426, 41413, 25781, 7773, 8168, 6724, 48104, 24484, 46841, 28722, 17938, 32490, 48785, 23174, 5758, 59891, 22232, 56378,
    32033, 3205, 297, 46176, 22333, 51087, 31207, 26079, 21019, 59102, 34012, 39250, 37857, 51378, 60934, 58270, 35885, 25516, 11945, 48421,
    34222, 39606, 47524, 14539, 61246, 21462, 34431, 46877, 62106, 52612, 53138, 15792, 4711, 12156, 50118, 6596, 12182, 31594, 37292, 17087,
    52820, 58210, 41838, 7071, 4001, 32655, 57517, 28302, 9521, 8299, 49540, 55268, 21421, 30675, 32637, 2167, 28241, 21852, 41100, 31958,
    49314, 37354, 39415, 36785, 12570, 60738, 15736, 52303, 4579, 55253, 47251, 27491, 64033, 4806, 4370, 28191, 37653, 5669, 26755, 9849,
    14013, 10198, 18443, 33168, 39073, 45635, 40497, 3340, 31849, 43707, 42830, 39909, 60711, 61937, 2138, 65172, 37592, 60802, 21887, 59969,
    46212, 5418, 5772, 65134, 6558, 22914, 48814, 32004, 14551, 49869, 42481, 34854, 48838, 14807, 10987, 43315, 28408, 8597, 56825, 21876,
    46431, 57379, 37007, 15247, 15838, 25289, 9370, 32959, 11196, 37310, 3813, 35242, 45217, 17237, 63977, 9801, 50198, 61439, 62847, 35419,
    64642, 10301, 974, 1289, 22663, 29895, 49594, 40475, 37036, 7288, 54720, 46654, 64618, 14999, 21940, 51803, 40653, 57085, 46186, 14308,
    15232, 2458, 4060, 19633, 6387, 62157, 30401, 57909, 22662, 24834, 17278, 18828, 22412, 63354, 11075, 41348, 42706, 36411, 30854, 53973,
    55712, 16117, 46313, 28177, 64163, 47921, 64981, 55751, 38802, 38956, 61629, 56128, 63768, 58907, 38864, 12811, 19469, 39477, 21397, 40432,
    43911, 23164, 33054, 37989, 8317, 3345, 42202, 19477, 1220, 64912, 18550, 14640, 7174, 38008, 12873, 54137, 65279, 1018, 54038, 50410,
];
/// `rnd(n)`: 0 to 1.
#[inline(never)]
fn rnd(n: i32) -> f32 {
    DICE[n.unsigned_abs() as usize % DICE.len()] as f32 / 65536.0
}
const BY4: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
fn by4(x: i32, y: i32) -> f32 {
    BY4[((y & 3) * 4 + (x & 3)) as usize] as f32
}

fn floor(x: f32) -> i32 {
    let i = x as i32;
    if (i as f32) > x { i - 1 } else { i }
}
fn ceil(x: f32) -> i32 {
    -floor(-x)
}
fn r(x: f32) -> i32 {
    floor(x + 0.5)
}
/// Rounded, still a fraction to go on with.
fn rf(x: f32) -> f32 {
    r(x) as f32
}
#[inline(never)]
fn sin(x: f32) -> f32 {
    wave(x * (1.0 / TAU))
}
#[inline(never)]
fn cos(x: f32) -> f32 {
    wave(x * (1.0 / TAU) + 0.25)
}
fn unit(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
/// What's left of `x` after whole `by`s, never below 0.
#[inline(never)]
fn rem(x: f32, by: f32) -> f32 {
    let v = x - by * floor(x / by) as f32;
    v.clamp(0.0, by)
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
fn ease(k: f32) -> f32 {
    let k = unit(k);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}
fn prog(t: f32, a: f32, b: f32) -> f32 {
    unit((t - a) / (b - a))
}
#[inline(never)]
fn sm(t: f32, a: f32, b: f32) -> f32 {
    ease(prog(t, a, b))
}
/// Up and down again, once, from `a` for `d`.
#[inline(never)]
fn pulse(t: f32, a: f32, d: f32) -> f32 {
    if t < a || t > a + d { 0.0 } else { wave((t - a) / d * 0.5) }
}
/// From key to key, at rest at each one.
#[inline(never)]
fn keys(t: f32, p: &[(f32, f32)]) -> f32 {
    let mut v = p[0].1;
    for w in p.windows(2) {
        if t >= w[0].0 {
            v = mix(w[0].1, w[1].1, ease((t - w[0].0) / (w[1].0 - w[0].0)));
        }
    }
    v
}
/// How far open after blinks at these times.
#[inline(never)]
fn blinks(t: f32, at: &[f32]) -> f32 {
    at.iter().fold(1.0, |o, a| o * (1.0 - 0.92 * pulse(t, *a, 0.18)))
}
#[inline(never)]
fn startled(t: f32, a: f32) -> f32 {
    let u = t - a;
    match u {
        _ if u < 0.0 => 1.0,
        _ if u < 0.1 => mix(1.0, 0.45, u / 0.1),
        _ if u < 0.26 => mix(0.45, 1.38, (u - 0.1) / 0.16),
        _ if u < 0.6 => mix(1.38, 1.18, (u - 0.26) / 0.34),
        _ => 1.18,
    }
}
fn blend(a: u32, b: u32, k: i32) -> u32 {
    let k = k.clamp(0, 256) as u32;
    let (ra, rb) = ((a & 0xFF00FF) * (256 - k) + (b & 0xFF00FF) * k, (a & 0x00FF00) * (256 - k) + (b & 0x00FF00) * k);
    (ra >> 8 & 0xFF00FF) | (rb >> 8 & 0x00FF00)
}
#[inline(never)]
fn bl(a: u32, b: u32, k: f32) -> u32 {
    blend(a, b, (unit(k) * 256.0 + 0.5) as i32)
}
fn mixes<const M: usize>(a: [u32; M], b: [u32; M], k: f32) -> [u32; M] {
    core::array::from_fn(|i| bl(a[i], b[i], k))
}
const fn to565(c: u32) -> u16 {
    ((c >> 19 & 31) << 11 | (c >> 10 & 63) << 5 | (c >> 3 & 31)) as u16
}

type Pt = (f32, f32);

/// The picture: 80 by 80 squares, and how they're drawn on.
pub struct Px {
    d: BigVec<u32>,
    /// how much of a colour goes on (256: all)
    a: i32,
    /// for something with a place of its own: where its middle (40, 40) is, and whether it's turned to face the other way
    at: Option<(i32, i32, bool)>,
    /// only here: left, top, right, bottom
    clip: [i32; 4],
}
const ALL: [i32; 4] = [0, 0, SIDE, SIDE];
impl Px {
    fn new() -> Px {
        let mut d = big_vec(&[]);
        d.resize(N, 0);
        Px { d, a: 256, at: None, clip: ALL }
    }
    #[inline(never)]
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (x, y) = match self.at {
            None => (x, y),
            Some((ax, ay, false)) => (x - 40 + ax, y - 40 + ay),
            Some((ax, ay, true)) => (ax + 40 - x - w, y - 40 + ay),
        };
        let [l, t, rr, b] = self.clip;
        let (x0, x1, y0, y1) = (x.max(l), (x + w).min(rr), y.max(t), (y + h).min(b));
        if x0 >= x1 {
            return;
        }
        for y in y0..y1 {
            let row = &mut self.d[(y * SIDE + x0) as usize..(y * SIDE + x1) as usize];
            if self.a >= 256 {
                row.fill(c);
            } else {
                row.iter_mut().for_each(|p| *p = blend(*p, c, self.a));
            }
        }
    }
    #[inline(never)]
    fn bx(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32) {
        self.fill(r(x), r(y), r(w), r(h), c);
    }
    /// Seen through: `k` of it.
    fn faint(&mut self, k: f32, f: impl FnOnce(&mut Px)) {
        let was = self.a;
        self.a = (was as f32 * unit(k)) as i32;
        if self.a > 0 {
            f(self);
        }
        self.a = was;
    }
    /// With its own middle at `x`, `y`.
    #[inline(never)]
    fn apart(&mut self, x: f32, y: f32, flip: bool, f: impl FnOnce(&mut Px)) {
        self.at = Some((r(x), r(y), flip));
        f(self);
        self.at = None;
    }
    #[inline(never)]
    fn disc(&mut self, cx: f32, cy: f32, rx: f32, c: u32) {
        self.oval(cx, cy, rx, rx, c);
    }
    #[inline(never)]
    fn oval(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: u32) {
        if ry <= 0.0 || rx <= 0.0 {
            return;
        }
        let (one, top) = (1.0 / (ry * ry), -ceil(ry));
        for j in top..=floor(ry) {
            let w = rx * sqrt((1.0 - (j * j) as f32 * one).max(0.0));
            if w > 0.4 {
                self.fill(r(cx - w), r(cy) + j, r(2.0 * w).max(1), 1, c);
            }
        }
    }
    #[inline(never)]
    fn ring(&mut self, cx: f32, cy: f32, rad: f32, c: u32) {
        let n = r(rad * 7.0).max(8);
        for i in 0..n {
            let a = i as f32 / n as f32;
            self.fill(r(cx + wave(a + 0.25) * rad - 0.5), r(cy + wave(a) * rad - 0.5), 1, 1, c);
        }
    }
    #[inline(never)]
    fn line(&mut self, a: Pt, b: Pt, c: u32, w: i32) {
        let n = ceil((b.0 - a.0).abs().max((b.1 - a.1).abs())).max(1);
        let (one, half) = (1.0 / n as f32, w as f32 / 2.0 - 0.5);
        for i in 0..=n {
            let k = i as f32 * one;
            self.fill(r(mix(a.0, b.0, k) - half), r(mix(a.1, b.1, k) - half), w, w, c);
        }
    }
    #[inline(never)]
    fn cross(&mut self, x: f32, y: f32, s: i32, c: u32) {
        let (x, y) = (r(x), r(y));
        self.fill(x, y - s, 1, 2 * s + 1, c);
        self.fill(x - s, y, 2 * s + 1, 1, c);
    }
    /// Bands of colour from `y0` to `y1`, each toothed into the one above it.
    #[inline(never)]
    fn bands(&mut self, y0: f32, y1: f32, cs: &[u32]) {
        let h = (y1 - y0) / cs.len() as f32;
        for (i, c) in cs.iter().enumerate() {
            let y = y0 + i as f32 * h;
            self.bx(0.0, y, SIDE as f32, h + 1.0, *c);
            if i > 0 {
                for a in (0..SIDE).step_by(2) {
                    self.fill(a + (i % 2) as i32, r(y - 1.0), 1, 1, *c);
                }
            }
        }
    }
    /// Which squares of a row are inside the outline: a bit for each, from `x0`.
    fn inside(p: &[Pt], x0: i32, y: i32) -> u64 {
        let (y, mut m, mut j) = (y as f32 + 0.5, 0u64, p.len() - 1);
        for i in 0..p.len() {
            let ((a, b), (d, e)) = (p[i], p[j]);
            if (b > y) != (e > y) {
                let n = ceil((d - a) * (y - b) / (e - b) + a - 0.5) - x0;
                m ^= if n >= 64 { !0 } else { (1u64 << n.max(0)) - 1 };
            }
            j = i;
        }
        m
    }
    /// A shape lit from the top left, with a bright edge and a dark one, its places from `ox`, `oy`.
    #[inline(never)]
    fn plate(&mut self, ox: f32, oy: f32, p: &[Pt], c: u32) {
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for q in p {
            (x0, x1, y0, y1) = (x0.min(q.0), x1.max(q.0), y0.min(q.1), y1.max(q.1));
        }
        let (x0, x1, y0, y1) = (floor(x0), ceil(x1), floor(y0), ceil(y1));
        let tone = [blend(c, 0, 184), blend(c, 0, 108), c, blend(c, 0xFFFFFF, 67), blend(c, 0xFFFFFF, 174)];
        let (ow, oh) = (1.5 / (x1 - x0).max(1) as f32, 1.5 / (y1 - y0).max(1) as f32);
        let (ox, oy) = (r(ox), r(oy));
        // (one square more on each side, to know where the edges are)
        let from = x0 - 1;
        let (mut up, mut m) = (0u64, Px::inside(p, from, y0));
        for y in y0..y1 {
            let down = if y + 1 < y1 { Px::inside(p, from, y + 1) } else { 0 };
            for x in x0..x1 {
                let b = 1u64 << (x - from);
                if m & b == 0 {
                    continue;
                }
                let c = if m & b << 1 == 0 || down & b == 0 {
                    tone[0]
                } else if m & b >> 1 == 0 || up & b == 0 {
                    tone[4]
                } else {
                    let v = (x - x0) as f32 * ow + (y - y0) as f32 * oh + (by4(x, y) * 0.0625 - 0.5) * 0.55;
                    if v < 0.85 { tone[3] } else if v < 1.9 { tone[2] } else { tone[1] }
                };
                self.fill(ox + x, oy + y, 1, 1, c);
            }
            (up, m) = (m, down);
        }
    }
    /// Any outline, in one flat colour.
    #[inline(never)]
    fn solid(&mut self, p: &[Pt], c: u32) {
        for y in 0..SIDE {
            let (yy, mut lo, mut hi, mut j) = (y as f32 + 0.5, f32::MAX, f32::MIN, p.len() - 1);
            for i in 0..p.len() {
                let ((a, b), (d, e)) = (p[i], p[j]);
                if (b > yy) != (e > yy) {
                    let x = (d - a) * (yy - b) / (e - b) + a;
                    (lo, hi) = (lo.min(x), hi.max(x));
                }
                j = i;
            }
            if hi > lo {
                let (a, b) = (r(lo.max(-1.0)), r(hi.min(SIDE as f32 + 1.0)));
                self.fill(a, y, b - a, 1, c);
            }
        }
    }
    /// Light, thinner further out.
    #[inline(never)]
    fn glow(&mut self, cx: f32, cy: f32, rad: i32, c: u32, a: f32) {
        if a <= 0.0 {
            return;
        }
        let far: [f32; 16] = core::array::from_fn(|i| {
            let d = rad as f32 * (1.0 - (i as f32 + 0.5) / 16.0 / a);
            if d > 0.0 { d * d } else { -1.0 }
        });
        let (cx, cy) = (r(cx), r(cy));
        for y in (cy - rad).max(0)..=(cy + rad).min(SIDE - 1) {
            for x in (cx - rad).max(0)..=(cx + rad).min(SIDE - 1) {
                let (i, j) = (x - cx, y - cy);
                if ((i * i + j * j) as f32) < far[BY4[((y & 3) * 4 + (x & 3)) as usize] as usize] {
                    self.fill(x, y, 1, 1, c);
                }
            }
        }
    }
    /// Words in the bot's own letters, their middle at `cx`: `p` to a square, and each letter may hop (None: not there yet).
    fn words(&mut self, s: &str, cx: f32, y: f32, p: i32, c: u32, line: Option<u32>, hop: impl Fn(i32) -> Option<f32>) {
        let (x0, y) = (r(cx - ((s.len() as i32 * 4 - 1) * p) as f32 / 2.0), r(y));
        let edges: &[(i32, i32)] = &[(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (1, -1), (-1, 1)];
        for (dx, dy, c) in edges.iter().filter_map(|e| line.map(|c| (e.0, e.1, c))).chain([(0, 0, c)]) {
            for (i, ch) in s.bytes().enumerate() {
                let Some(d) = hop(i as i32).map(r) else { continue };
                for (j, bits) in letter(ch).iter().enumerate() {
                    for k in (0..3).filter(|k| bits >> (2 - k) & 1 == 1) {
                        self.fill(x0 + (i as i32 * 4 + k) * p + dx, y + j as i32 * p + dy + d, p, p, c);
                    }
                }
            }
        }
    }
    #[inline(never)]
    fn say(&mut self, s: &str, cx: f32, y: f32, c: u32, line: Option<u32>) {
        self.words(s, cx, y, 1, c, line, |_| Some(0.0));
    }
    /// The same, its letters jumping up one after another from `a`.
    #[inline(never)]
    fn pop(&mut self, s: &str, cx: f32, y: f32, c: u32, t: f32, a: f32, h: f32) {
        self.words(s, cx, y, 1, c, None, |i| {
            let a = a + i as f32 * 0.035;
            let s = pulse(t, a, 0.3);
            (t >= a).then_some(-h * s * s)
        });
    }
    /// Bits flying out from a place at `a`.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn burst(&mut self, t: f32, a: f32, (cx, cy): Pt, n: i32, cols: &[u32], (sp, grav, len): (f32, f32, f32), sd: i32) {
        let u = (t - a) / len;
        if !(0.0..=1.0).contains(&u) {
            return;
        }
        let q = u * len;
        for i in 0..n {
            let (an, v) = (rnd(i + sd), sp * (0.35 + 0.65 * rnd(i + sd + 50)));
            if rnd(i + sd + 90) < u * u * 0.9 {
                continue;
            }
            let s = if u < 0.45 && i % 3 == 0 { 2 } else { 1 };
            self.fill(r(cx + wave(an + 0.25) * v * q), r(cy + wave(an) * v * q + grav * q * q), s, s, cols[i as usize % cols.len()]);
        }
    }
    #[inline(never)]
    fn spark(&mut self, t: f32, a: f32, cx: f32, cy: f32) {
        let u = (t - a) / 0.35;
        if (0.0..=1.0).contains(&u) {
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (0.0, -1.4), (1.3, 0.5), (-1.3, 0.6)] {
                self.cross(cx + dx * (2.0 + u * 7.0), cy + dy * (2.0 + u * 7.0), (u < 0.6) as i32, 0xFFF3B0);
            }
        }
    }
    #[inline(never)]
    fn flash(&mut self, t: f32, a: f32, d: f32, c: u32, al: f32) {
        if t >= a && t <= a + d {
            self.faint(al * (1.0 - (t - a) / d), |x| x.fill(0, 0, SIDE, SIDE, c));
        }
    }
    #[inline(never)]
    fn twinkle(&mut self, t: f32, at: &[(i32, i32)], c: u32) {
        for (i, p) in at.iter().enumerate() {
            let s = sin(t * 5.0 + i as f32 * 2.2);
            if s > 0.1 {
                self.cross(p.0 as f32, p.1 as f32, (s > 0.75) as i32, c);
            }
        }
    }
    #[inline(never)]
    fn waves(&mut self, y0: i32, cs: [u32; 3], ph: f32) {
        for y in y0..SIDE {
            let k = (y - y0) as f32 / 3.0;
            let c = cs[((k * 0.8) as usize).min(2)];
            self.fill(0, y, SIDE, 1, c);
            if (y - y0) % 3 == 0 {
                for x in 0..SIDE {
                    if sin((x as f32 + ph) * 0.22 + k * 2.1) > 0.86 {
                        self.fill(x, y, 1, 1, 0xBDF2FF);
                    }
                }
            }
        }
    }
    #[inline(never)]
    fn leaf(&mut self, x: f32, y: f32, c: u32) {
        for i in 0..8 {
            let s = wave(i as f32 / 14.0);
            self.bx(x + i as f32, y - s * 2.5, 1.0, 1.0 + s * 4.0, if i % 3 == 1 { blend(c, 0xFFFFFF, 77) } else { c });
        }
    }
    // ---- what the bot wears
    #[inline(never)]
    fn head(&mut self, cx: f32, cy: f32) {
        const P: [Pt; 10] = [(-15.0, -14.0), (-12.0, -17.0), (12.0, -17.0), (15.0, -14.0), (19.0, -8.0), (19.0, 10.0), (15.0, 15.0), (-15.0, 15.0), (-19.0, 10.0), (-19.0, -8.0)];
        self.plate(cx, cy, &P, 0x39405C);
        self.bx(cx - 16.0, cy - 10.0, 32.0, 20.0, INK);
        self.bx(cx - 14.0, cy - 12.0, 28.0, 24.0, INK);
    }
    #[inline(never)]
    fn body(&mut self, cx: f32, cy: f32, c: u32) {
        self.plate(cx, cy, &[(-12.0, 14.0), (12.0, 14.0), (21.0, 20.0), (25.0, 40.0), (-25.0, 40.0), (-21.0, 20.0)], c);
    }
}

/// Where the story is. `t`: the story's own time, which goes back each time round; `c`: a clock that doesn't, for what
/// sways and drifts; `m`: the story as far as it has ever got; `tail`: from the end of the middle back to its start.
#[derive(Clone, Copy)]
struct At {
    t: f32,
    c: f32,
    m: f32,
    tail: f32,
    /// the clock when it began to be put right
    back: Option<f32>,
}
/// How the eyes are: their middle, where they look, how open, how tall and wide, how far apart, and how pleased.
#[derive(Clone, Copy, Default)]
pub struct Look {
    pub x: f32,
    pub y: f32,
    pub lx: f32,
    pub ly: f32,
    pub open: f32,
    pub h: f32,
    pub w: f32,
    pub gap: f32,
    pub happy: f32,
}
impl Look {
    fn at(x: f32, y: f32, (lx, ly): Pt, open: f32, h: f32, happy: f32) -> Look {
        Look { x, y, lx, ly, open, h, w: 8.0, gap: 7.0, happy }
    }
    fn to(&self, o: &Look, k: f32) -> Look {
        let m = |a, b| mix(a, b, k);
        Look { x: m(self.x, o.x), y: m(self.y, o.y), lx: m(self.lx, o.lx), ly: m(self.ly, o.ly), open: m(self.open, o.open), h: m(self.h, o.h), w: m(self.w, o.w), gap: m(self.gap, o.gap), happy: m(self.happy, o.happy) }
    }
}

// ================ 1 Desert Island ================
fn palm(x: &mut Px, c: f32, shake: f32, nuts: i32) {
    let (px, py, b) = (62.0, 68.0, 8.0 + sin((c + shake) * 1.7) * 1.2);
    for i in 0..34 {
        x.bx(px + sin(i as f32 / 34.0 * 1.5) * b, py - i as f32, 4.0, 1.0, if i % 4 < 2 { 0x8A5A30 } else { 0xA8743E });
    }
    let (tx, ty) = (px + 0.9975 * b + 2.0, py - 34.0);
    for (n, (dx, dy)) in [(-17.0, 6.0), (-13.0, -8.0), (2.0, -12.0), (15.0, -5.0), (16.0, 8.0)].into_iter().enumerate() {
        let sw = sin((c + shake) * 2.3 + n as f32) * 1.3;
        for i in 0..=14 {
            let k = i as f32 / 14.0;
            let s = wave(k * 0.5);
            x.bx(tx + dx * k, ty + (dy + sw) * k * k - s * 4.0, 2.0, 1.0 + s * 3.0, if i % 3 != 0 { 0x2E9A52 } else { 0x57C46C });
        }
    }
    if nuts > 1 {
        x.disc(tx - 2.0, ty + 3.0, 2.5, 0x6A4226);
    }
    x.disc(tx + 3.0, ty + 3.0, 2.5, 0x7E5230);
}
/// 0: working, 1: broken, 2: a new one.
fn phone(x: &mut Px, t: f32, px: f32, py: f32, state: u8) {
    x.bx(px, py, 9.0, 14.0, 0x20242E);
    x.bx(px + 2.0, py + 2.0, 5.0, 9.0, if state == 1 { 0x0A0C12 } else { 0x7FD8FF });
    match state {
        0 => {
            for i in 0..3 {
                let h = rf(2.0 + 2.0 * sin(t * 5.0 + i as f32).abs());
                x.bx(px + 2.0 + i as f32 * 2.0, py + 10.0 - h, 1.0, h, 0x20406A);
            }
            x.bx(px + 3.0, py + 3.0, 3.0, 2.0, 0xFFFFFF);
        }
        1 => {
            x.line((px + 2.0, py + 2.0), (px + 7.0, py + 10.0), 0xFFFFFF, 1);
            x.line((px + 7.0, py + 3.0), (px + 3.0, py + 8.0), 0xFFFFFF, 1);
        }
        _ => {
            for i in 0..3 {
                let i = i as f32 * 2.0;
                x.bx(px + 2.0 + i, py + 9.0 - i, 1.0, 2.0 + i, 0x1E7A44);
            }
        }
    }
}
fn parcel(x: &mut Px, px: f32, py: f32, sway: f32, open: f32) {
    let (bx, by) = (rf(px - 5.0), rf(py));
    if open > 0.0 {
        x.oval(px + sway, py - 13.0, 9.0 * open, 6.0 * open, 0xFF7A4A);
        x.line((px + sway - 8.0 * open, py - 11.0), (bx + 1.0, by), 0xFFFFFF, 1);
        x.line((px + sway + 8.0 * open, py - 11.0), (bx + 10.0, by), 0xFFFFFF, 1);
    }
    x.bx(bx, by, 11.0, 9.0, 0xB8804A);
    x.bx(bx + 5.0, by, 2.0, 9.0, 0xF2D48A);
    x.say("NET", bx + 5.0, by + 2.0, 0x4A2E18, None);
}
#[inline(never)]
fn island(x: &mut Px, o: At) {
    let At { t, c, m, tail, .. } = o;
    let n = sm(m, 3.0, 4.3) - sm(t, 8.0, 8.9);
    x.bands(0.0, 50.0, &mixes([0x5AB8F0, 0x7CCBF5, 0xA6DEF8, 0xD4F0FC], [0x1A1440, 0x3A2260, 0x7A3A72, 0xE0705A], n));
    if n > 0.02 {
        let y = rf(mix(14.0, 44.0, n) + sm(m, 4.5, 8.0) * 5.0 * n);
        x.faint(n * 2.0, |x| x.disc(14.0, y, 8.0, 0xFFC46A));
    }
    if n < 0.5 {
        for (a, b) in [(8.0, 12.0), (46.0, 6.0)] {
            let at = rem(a + c * 1.6, 96.0) - 8.0;
            x.faint(1.0 - n * 2.0, |x| {
                x.oval(at, b, 6.0, 2.0, 0xF4FBFF);
                x.oval(at + 4.0, b - 1.0, 4.0, 2.0, 0xF4FBFF);
            });
        }
    }
    x.waves(50, mixes([0x2A9AC8, 0x1F7FAE, 0x186690], [0x3A3A7A, 0x2C2C62, 0x20204A], n), c * 5.0);
    x.oval(40.0, 72.0, 34.0, 11.0, bl(0xEBCB7A, 0x6A5A4A, n));
    x.oval(40.0, 71.0, 29.0, 8.0, bl(0xF6DC94, 0x7C6A54, n));
    if t > 4.0 && t < 8.6 {
        for i in 0..3 {
            let k = i as f32;
            let (bx, by) = (rf(rem((c - 4.0) * 9.0 + k * 11.0, 110.0) - 12.0), rf(18.0 + k * 3.0 + sin(c * 3.0 + k) * 2.0));
            let f = if sin(c * 9.0 + k * 2.0) > 0.0 { -1.0 } else { 1.0 };
            for (dx, dy) in [(0.0, 0.0), (-2.0, f), (2.0, f)] {
                x.bx(bx + dx, by + dy, 2.0, 1.0, 0x2A1A3A);
            }
        }
    }
    palm(x, c, if t > 1.2 && t < 1.55 { sin(t * 40.0) * 0.35 } else { 0.0 }, if (1.55..10.0).contains(&t) { 1 } else { 2 });
    let (hx, hy) = island_at(t, c);
    x.head(hx, hy);
    x.body(hx, hy, bl(0xD85A4A, 0x8A4A5A, n));
    // the hat drops on as it gets dark
    if t > 3.4 {
        let k = prog(t, 3.4, 3.9);
        let y = rf(mix(-6.0, hy, k * k) - 2.0 * pulse(t, 3.9, 0.25));
        x.plate(hx, y, &[(-22.0, -13.0), (-8.0, -24.0), (8.0, -24.0), (22.0, -13.0), (0.0, -16.0)], 0xE0B86A);
        x.bx(hx - 12.0, y - 19.0, 24.0, 2.0, 0xC8485A);
    }
    if t < 9.9 {
        let broken = t >= 2.6;
        phone(x, t, 6.0, rf(60.0 + if broken { 1.0 } else { sin(t * 2.0) * 0.6 } + sm(t, 4.0, 4.6) * 22.0), broken as u8);
    }
    // the coconut: off the tree, off its head, on to the phone
    if (1.55..3.6).contains(&t) {
        let (cx, cy, a) = if t < 2.0 {
            let u = prog(t, 1.55, 2.0);
            (mix(74.0, hx + 10.0, u), mix(37.0, hy - 27.0, u * u) - wave(u * 0.5) * 3.0, t * 9.0)
        } else if t < 2.6 {
            let u = prog(t, 2.0, 2.6);
            (mix(hx + 10.0, 11.0, u), mix(hy - 27.0, 55.0, u * u) - wave(u * 0.5) * 13.0, t * 9.0)
        } else {
            let u = prog(t, 2.6, 3.6);
            (mix(11.0, -6.0, u), 55.0 - sin(u * 7.0).abs() * 8.0 * (1.0 - u) + u * 14.0, u * 8.0)
        };
        let (cx, cy) = (rf(cx), rf(cy));
        x.disc(cx, cy, 5.0, 0x7E5230);
        x.bx(cx + rf(cos(a) * 2.0) - 1.0, cy + rf(sin(a) * 2.0) - 1.0, 2.0, 2.0, 0x4A2E18);
    }
    x.spark(t, 2.0, hx + 10.0, hy - 24.0);
    x.spark(t, 2.6, 11.0, 58.0);
    x.burst(t, 2.6, (11.0, 62.0), 22, &[0xFFFFFF, 0x7FD8FF, 0xFFF3B0], (24.0, 40.0, 0.9), 0);
    if t > 2.0 && t < 2.45 {
        x.say("BONK", hx - 20.0, 22.0, 0xFFF3C4, Some(0x4A2E18));
    }
    // HELP, written in the sand with a stick, and a bottle bobbing
    if n > 0.3 {
        let y = rf(66.0 + sin(c * 3.0));
        x.faint((n - 0.3) * 2.0, |x| {
            x.bx(50.0, y, 12.0, 5.0, 0x5FB8A0);
            x.bx(62.0, y + 1.0, 4.0, 3.0, 0x5FB8A0);
            x.bx(66.0, y + 1.0, 2.0, 3.0, 0x8A5A2C);
            x.bx(53.0, y + 1.0, 6.0, 3.0, 0xF2E6C4);
        });
    }
    if t < 8.6 && tail < 0.5 {
        for i in 0..4 {
            let a = 4.6 + i as f32 * 0.7;
            if t > a {
                let left = 57 + i * 4;
                x.clip = [left, 72, left + 3, 72 + r(1.0 + 6.0 * prog(t, a, a + 0.55))];
                x.say("HELP", 64.0, 73.0, 0x2A1A10, None);
            }
        }
        x.clip = ALL;
    }
    if tail > 0.0 {
        // a wave comes up the sand and takes it away
        let up = r(9.0 * wave(tail * 0.5));
        let foam = 0x9FB4E0;
        for i in 0..32 {
            let y = SIDE - up + r(sin(i as f32 * 0.5 + c * 4.0));
            x.fill(48 + i, y, 1, SIDE - y, 0x3A3A7A);
            x.fill(48 + i, y, 1, 1 + i % 2, foam);
        }
    }
    if t > 4.6 && t < 7.3 {
        let u = (t - 4.6) / 0.7;
        let i = floor(u).min(3) as f32;
        let f = u - i;
        let (sx, sy) = (rf(59.0 + i * 4.0 + (f * 1.3).min(1.0) * 2.0), rf(75.0 + sin(f * 18.0) * 1.5));
        x.line((sx, sy), (sx - 8.0, sy - 12.0), 0x6A4226, 1);
    }
    // a plane, a parachute, a new phone
    if t > 8.1 && t < 11.4 {
        let (px, py) = (rf(mix(-16.0, 100.0, prog(t, 8.1, 11.0))), rf(12.0 + sin(t * 4.0)));
        x.oval(px, py, 11.0, 4.0, 0xE8ECF4);
        x.bx(px - 6.0, py - 6.0, 6.0, 6.0, 0xC8485A);
        x.bx(px - 12.0, py - 4.0, 3.0, 5.0, 0xC8485A);
        let p = floor(t * 30.0) % 2 == 1;
        x.bx(px + 11.0, py - 3.0 + if p { 0.0 } else { 2.0 }, 2.0, if p { 7.0 } else { 3.0 }, 0x59607A);
        x.bx(px + 2.0, py - 1.0, 4.0, 3.0, 0x20242E);
    }
    if t > 9.0 && t < 9.95 {
        let u = prog(t, 9.0, 9.95);
        parcel(x, mix(34.0, 11.0, ease(u)), mix(14.0, 60.0, u), sin(t * 5.0) * 3.0 * (1.0 - u), (u * 4.0).min(1.0));
    }
    if t >= 9.95 {
        phone(x, t, 6.0, rf(mix(66.0, 55.0, sm(t, 10.3, 10.6))), 2);
        if t < 10.3 {
            parcel(x, 11.0, 60.0, 0.0, 0.0);
        } else {
            x.bx(3.0, 66.0, 17.0, 8.0, 0xB8804A);
            x.bx(10.0, 66.0, 2.0, 8.0, 0xF2D48A);
            x.bx(1.0, 65.0, 5.0, 2.0, 0xD89A5A);
            x.bx(17.0, 65.0, 5.0, 2.0, 0xD89A5A);
        }
    }
    x.burst(t, 9.95, (11.0, 66.0), 14, &[0xF6DC94, 0xFFFFFF], (16.0, 30.0, 0.6), 0);
    x.burst(t, 10.55, (11.0, 58.0), 30, &[0x6BFF9A, 0xFFD24A, 0x7FE3F0, 0xFF9CC4], (26.0, 14.0, 1.1), 0);
    if t > 10.6 {
        x.twinkle(t, &[(4, 50), (20, 54), (14, 44), (52, 20)], 0xFFF3B0);
    }
}
fn island_at(t: f32, c: f32) -> Pt {
    let x = if t < 3.2 { 34.0 } else { rf(mix(34.0, 32.0, sm(t, 3.2, 4.0))) };
    (x, rf(44.0 + rf(2.0 * pulse(t, 2.0, 0.22)) + rf(-3.0 * pulse(t, 11.0, 0.4)) + sin(c * 2.0) * 0.5 + if t > 10.2 { 1.0 } else { 0.0 }))
}
#[inline(never)]
fn island_look(t: f32, c: f32) -> Look {
    let l = match t {
        _ if t < 1.55 => (keys(t, &[(0.0, -3.0), (1.0, -3.0), (1.4, 4.0)]), keys(t, &[(0.0, 3.0), (1.0, 3.0), (1.4, -2.5)])),
        _ if t < 2.6 => (keys(t, &[(1.55, 4.0), (2.0, 1.0), (2.6, -4.0)]), keys(t, &[(1.55, -2.5), (2.0, -3.0), (2.6, 3.0)])),
        _ if t < 4.6 => (keys(t, &[(2.6, -4.0), (3.2, -4.0), (3.6, 0.0), (4.2, -4.0)]), keys(t, &[(2.6, 3.0), (3.2, 3.0), (3.6, -2.0), (4.2, -1.0)])),
        _ if t < 7.4 => (3.0 + floor((t - 4.6) / 0.7).min(3) as f32 * 0.6 + sin(t * 9.0) * 0.3, 3.0),
        _ if t < 8.2 => (keys(t, &[(7.4, 4.0), (7.9, -4.0)]), keys(t, &[(7.4, 3.0), (7.9, -1.0)])),
        _ if t < 9.0 => (mix(-4.0, 3.0, prog(t, 8.2, 9.0)), -3.5),
        _ => (keys(t, &[(9.0, 0.0), (9.5, -3.0), (10.0, -4.5), (10.8, -4.0), (11.0, 0.0)]), keys(t, &[(9.0, -3.5), (9.5, 0.0), (10.0, 3.0), (10.8, 2.0), (11.0, 0.0)])),
    };
    let open = match t {
        _ if t < 2.0 => 1.15,
        _ if t < 2.6 => startled(t, 2.0),
        _ if t < 3.2 => startled(t, 2.6),
        _ if t < 10.2 => keys(t, &[(3.2, 1.18), (4.2, 0.55), (7.6, 0.55), (8.2, 1.2), (9.9, 1.15)]),
        _ => 1.25,
    };
    let (x, y) = island_at(t, c);
    Look::at(x, y, l, open * blinks(t, &[0.7, 3.3, 5.3, 6.8, 7.6]), if t > 4.0 && t < 8.0 { 11.0 } else { 13.0 }, sm(t, 10.7, 10.95))
}

// ================ 2 The Lighthouse ================
/// A turning lamp seen from the front: two wedges whose width follows the turn.
fn beam(x: &mut Px, ph: f32, al: f32) {
    for s in [0.0, TAU / 2.0] {
        let c = cos(ph + s);
        let (dir, long, sp) = (if c >= 0.0 { 0.0 } else { TAU / 2.0 }, 100.0 * c.abs() + 4.0, 0.14 + 0.1 * (1.0 - c.abs()));
        let a = dir + sin(ph + s) * 0.18;
        let to = |a: f32| (64.0 + cos(a) * long, 18.0 + sin(a) * long);
        x.faint(al * (0.25 + 0.2 * c.abs()), |x| x.solid(&[(64.0, 18.0), to(a - sp), to(a + sp)], 0xFFF3B0));
    }
}
#[inline(never)]
fn lighthouse(x: &mut Px, o: At) {
    let At { t, c, m, tail, .. } = o;
    let (dark, dawn) = (sm(m, 2.35, 3.4) - sm(t, 7.9, 8.8), sm(t, 8.2, 10.2));
    let sky = mixes([0x0A0C1E, 0x121634, 0x1C2148, 0x262C58], [0x05060F, 0x090C1C, 0x0E122A, 0x141936], dark);
    x.bands(0.0, 54.0, &mixes(sky, [0x161A44, 0x3A2A68, 0x8A4A78, 0xF09A6A], dawn));
    let a = sm(t, 8.6, 9.8);
    if a > 0.0 {
        for i in 0..22 {
            let col = if rnd(i) > 0.6 { 0xDDE4FF } else { 0x6E78A8 };
            x.faint(a * (0.6 + 0.4 * sin(t * 4.0 + i as f32)), |x| x.bx(rnd(i + 9) * 80.0, rnd(i + 49) * 20.0, 1.0, 1.0, col));
        }
    }
    let storm = 1.0 - sm(m, 3.4, 5.0);
    if storm > 0.0 {
        for (a, b, w) in [(10.0, 8.0, 9.0), (24.0, 6.0, 12.0), (42.0, 10.0, 10.0), (70.0, 6.0, 11.0)] {
            x.faint(storm, |x| x.oval(a + sin(c * 0.8 + b) * 3.0 - (1.0 - storm) * 20.0, b, w, w * 0.5, 0x3A3E62));
        }
    }
    let sea = mixes([0x1E3A62, 0x162C4E, 0x10203A], [0x142A48, 0x0E2038, 0x0A1628], dark);
    // (it slows down as the storm goes, without a jump)
    x.waves(54, mixes(sea, [0x4A5A9A, 0x2E4478, 0x1E305A], dawn), if c < 3.0 { c * 9.0 } else { 27.0 + (c - 3.0) * 3.0 });
    let relit = match t {
        _ if t < 8.55 => 0.0,
        _ if t < 8.65 => 1.0,
        _ if t < 8.8 => 0.0,
        _ if t < 8.9 => 0.6,
        _ if t < 9.0 => 0.0,
        _ => 1.0,
    };
    let lamp = if t < 2.2 { 1.0 } else { relit };
    let turn = if t < 2.2 { t * 2.6 + 1.0 } else { (t - 9.0) * 2.4 + 0.4 };
    if t < 2.2 {
        beam(x, turn, 0.85);
    } else if t > 9.0 {
        beam(x, turn, sm(t, 9.0, 9.4) * 0.9);
    }
    let tx = if t < 3.0 { 64.0 } else { rf(mix(64.0, 66.0, sm(t, 3.0, 4.0) - sm(t, 8.0, 9.0))) };
    for y in 24..66 {
        let w = 10.0 + (y - 24) as f32 * 0.14;
        x.bx(tx - w / 2.0, y as f32, w, 1.0, if (y - 24) / 8 % 2 == 1 { 0xC8485A } else { 0xE8E4DA });
    }
    x.bx(tx - 8.0, 22.0, 16.0, 2.0, 0x2C303E);
    x.bx(tx - 5.0, 14.0, 10.0, 8.0, bl(0x2A3248, 0xFFF3B0, lamp));
    x.bx(tx - 1.0, 14.0, 2.0, 8.0, 0x2C303E);
    x.plate(tx, 14.0, &[(-7.0, 0.0), (0.0, -7.0), (7.0, 0.0)], 0xC8485A);
    x.bx(tx - 2.0, 56.0, 4.0, 7.0, 0x4A2E18);
    x.oval(tx, 72.0, 18.0, 9.0, 0x3A3A4E);
    x.oval(tx - 8.0, 73.0, 9.0, 5.0, 0x4C4C64);
    if lamp > 0.5 {
        x.glow(64.0, 18.0, 13, 0xFFF3B0, 0.85 + 0.1 * sin(t * 8.0));
        x.disc(64.0, 18.0, 3.0 + cos(turn * 2.0).max(0.0) * 2.0, 0xFFFBE0);
    }
    // the ship, waiting, and in it comes
    let drift = 12.0 + sin((c - 4.0) * 1.2) * 5.0;
    let sx = match t {
        _ if t < 4.0 => mix(4.0, 12.0, prog(t, 0.0, 4.0)),
        _ if t < 8.6 => drift,
        _ if t < 9.4 => mix(drift, -12.0, sm(t, 8.6, 9.4)),
        _ => mix(-12.0, 13.0, sm(t, 9.4, 11.2)),
    };
    let (sx, sy) = (rf(sx), rf(if t < 8.6 { 52.0 } else { mix(52.0, 56.0, sm(t, 9.0, 10.0)) } + sin(c * 2.2)));
    let lit = !(2.2..=9.2).contains(&t);
    x.plate(sx, sy, &[(-11.0, 0.0), (11.0, 0.0), (7.0, 6.0), (-8.0, 6.0)], 0x8A4A3A);
    x.bx(sx - 5.0, sy - 6.0, 9.0, 6.0, 0xD8D4C8);
    x.bx(sx - 1.0, sy - 11.0, 3.0, 5.0, 0x2C303E);
    for i in 0..3 {
        x.bx(sx - 4.0 + i as f32 * 3.0, sy - 4.0, 2.0, 2.0, if lit { 0xFFD24A } else { 0x3A4054 });
    }
    if !lit {
        x.bx(sx - 4.0, sy - 4.0, 2.0, 2.0, if rem(c * 2.0, 1.0) < 0.5 { 0x8A7A3A } else { 0x3A4054 });
    }
    // fog
    if dark > 0.0 {
        x.faint(dark, |x| {
            for y in (34..58).step_by(3) {
                let (a, b) = (c * if y % 2 == 1 { 7.0 } else { -5.0 }, c * 3.0);
                for i in (0..SIDE).step_by(2) {
                    if sin((i as f32 + a) * 0.12 + y as f32) + sin((i as f32 - b) * 0.05 + (y * 2) as f32) > -0.35 {
                        x.fill(i + y % 2, y, 1, 1, 0x3A4468);
                    }
                }
            }
        });
    }
    // the keeper, and a lantern
    let (cx, cy) = keeper_at(t, c);
    x.head(cx, cy);
    x.body(cx, cy, 0xE8B83A);
    x.plate(cx, cy, &[(-22.0, -10.0), (-14.0, -15.0), (-11.0, -23.0), (0.0, -26.0), (11.0, -23.0), (14.0, -15.0), (24.0, -8.0), (0.0, -13.0)], 0xE8B83A);
    let lu = sm(t, 3.3, 3.9) - sm(t, 9.0, 9.6);
    if lu > 0.0 {
        let (lx, ly, li) = (cx + 13.0 + rf(sin(c * 2.4) * 1.4), rf(56.0 + (1.0 - lu) * 32.0), sm(t, 4.0, 4.2));
        if li > 0.0 {
            x.glow(lx + 3.0, ly + 4.0, 15, 0xFFB44A, (0.75 + 0.08 * sin(c * 17.0)) * li);
        }
        x.line((cx + 10.0, ly - 6.0), (lx + 3.0, ly - 3.0), 0x2C303E, 1);
        x.bx(lx, ly, 7.0, 9.0, 0x2C303E);
        x.bx(lx + 1.0, ly + 2.0, 5.0, 5.0, if li > 0.0 { 0xFFD98A } else { 0x3A4054 });
        x.bx(lx + 2.0, ly - 3.0, 3.0, 3.0, 0x2C303E);
    }
    if t > 5.3 && t <= 7.9 {
        let u = sm(t, 5.3, 5.6);
        x.faint(u * (1.0 - tail * 1.5), |x| x.words("?", 16.0, rf(22.0 - u * 3.0 + sin(c * 3.0)), 2, 0x8E93A8, None, |_| Some(0.0)));
    }
    let rn = 1.0 - sm(m, 4.2, 6.5);
    if rn > 0.0 {
        for i in 0..ceil(60.0 * rn) {
            let fast = 80.0 + rnd(i) * 40.0;
            let (y, xx) = (rem(rnd(i + 90) * 90.0 + c * fast, 90.0) - 8.0, rem(rnd(i + 3) * 120.0 - rem(c * fast * 0.4, 120.0) + 240.0, 120.0) - 20.0);
            for j in 0..5 {
                x.bx(xx - j as f32 * 0.4, y + j as f32, 1.0, 1.0, 0x8FB4DE);
            }
        }
    }
    // lightning
    let bolt = |x: &mut Px, p: &[Pt], c: u32, w: i32| p.windows(2).for_each(|q| x.line(q[0], q[1], c, w));
    if t > 0.95 && t < 1.12 {
        x.flash(t, 0.95, 0.17, 0xC8D0FF, 0.45);
        bolt(x, &[(20.0, 8.0), (15.0, 18.0), (21.0, 19.0), (14.0, 32.0)], 0xC8D0FF, 1);
    }
    if t > 2.15 && t < 2.55 && !(2.3..=2.36).contains(&t) {
        bolt(x, &[(48.0, -2.0), (43.0, 9.0), (52.0, 9.0), (61.0, 18.0)], 0xFFF3B0, 2);
    }
    x.flash(t, 2.2, 0.3, 0xFFFFFF, 0.85);
    x.burst(t, 2.22, (64.0, 18.0), 40, &[0xFFF3B0, 0xFFB23E, 0xFFFFFF], (30.0, 34.0, 1.1), 0);
    if t > 2.6 && t < 4.6 {
        for j in 0..4 {
            let u = rem((t - 2.6) * 0.6 + j as f32 / 4.0, 1.0);
            x.faint((1.0 - u) * (1.0 - sm(t, 3.8, 4.6)), |x| x.disc(64.0 + u * 6.0 + sin(j as f32 * 2.0) * 2.0, 16.0 - u * 16.0, 1.5 + u * 3.0, 0x6A6E82));
        }
    }
    x.burst(t, 8.55, (64.0, 18.0), 20, &[0xFFF3B0, 0xFFFFFF], (22.0, 0.0, 0.7), 0);
    if t > 10.0 && t < 11.2 {
        x.say("TOOT!", 12.0, 26.0 - rf(sm(t, 10.0, 10.3) * 3.0), 0xFFF3C4, Some(0x4A2E18));
    }
}
fn keeper_at(t: f32, c: f32) -> Pt {
    let bob = rf(sin(c * 2.0) * 0.5 - 3.0 * pulse(t, 2.2, 0.45) - 3.0 * pulse(t, 10.4, 0.4) - 2.0 * pulse(t, 10.85, 0.35));
    (rf(if t < 3.0 { 26.0 } else { mix(26.0, 32.0, sm(t, 3.0, 3.9)) + 3.0 * sm(t, 8.4, 9.2) }), 42.0 + bob)
}
#[inline(never)]
fn lighthouse_look(t: f32, c: f32) -> Look {
    let l = if t < 2.2 {
        (keys(t, &[(0.0, 3.0), (0.9, 3.0), (1.05, -3.0), (1.5, -3.0), (1.9, 4.0)]), keys(t, &[(0.0, -1.5), (1.05, -2.5), (1.5, -2.5), (1.9, -2.5)]))
    } else {
        (
            keys(t, &[(2.2, 4.0), (3.2, 4.0), (3.7, 4.5), (4.3, 4.5), (4.8, -4.0), (6.3, -2.0), (7.0, 3.5), (7.5, 3.5), (8.1, -3.0), (8.5, 4.0), (9.6, 4.0), (10.1, -4.0), (10.7, 0.0)]),
            keys(t, &[(2.2, -2.5), (3.2, -2.0), (3.7, 2.5), (4.3, 2.5), (4.8, 0.0), (7.0, -2.5), (7.5, -2.5), (8.1, 0.0), (8.5, -3.0), (9.6, -2.5), (10.1, 1.5), (10.7, 0.0)]),
        )
    };
    let open = match t {
        _ if t < 2.2 => 1.15,
        _ if t < 3.0 => startled(t, 2.2),
        _ => keys(t, &[(3.0, 1.18), (3.7, 0.85), (5.0, 0.72), (8.4, 0.72), (8.7, 1.25)]),
    };
    let (x, y) = keeper_at(t, c);
    Look::at(x, y, l, open * blinks(t, &[0.5, 1.7, 3.15, 5.6, 6.6, 7.7, 9.7]), if t > 3.5 && t < 8.6 { 11.0 } else { 13.0 }, sm(t, 10.3, 10.55))
}

// ================ 3 Deep Dive ================
fn cable(x: &mut Px, p: &[Pt], c: f32, live: f32) {
    p.windows(2).for_each(|w| x.line(w[0], w[1], 0xE8C04A, 2));
    if live <= 0.0 {
        return;
    }
    let mut far = 0;
    for w in p.windows(2) {
        let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let n = ceil(sqrt(dx * dx + dy * dy));
        for j in 0..n {
            if rem((far + j) as f32 - c * 40.0, 22.0) < 2.0 {
                let k = j as f32 / n as f32;
                x.faint(live, |x| x.bx(w[0].0 + dx * k, w[0].1 + dy * k - 1.0, 1.0, 2.0, 0xFFFFFF));
            }
        }
        far += n;
    }
}
fn fish(x: &mut Px, c: f32, fx: f32, fy: f32, col: u32, d: f32) {
    let fx = rf(fx);
    let fy = rf(fy + sin(c * 3.0 + fx * 0.1));
    let w = if sin(c * 12.0 + fx) > 0.0 { 1.0 } else { 0.0 };
    x.oval(fx, fy, 4.0, 2.5, col);
    x.plate(fx, fy, &[(-3.0 * d, 0.0), (-8.0 * d, -3.0 + w), (-8.0 * d, 3.0 - w)], col);
    x.bx(fx + 2.0 * d, fy - 1.0, 1.0, 1.0, INK);
}
fn shark(x: &mut Px, c: f32, sx: f32, sy: f32, jaw: f32, flip: bool) {
    x.apart(sx, sy, flip, |x| {
        let tl = rf(sin(c * 9.0) * 2.0);
        x.plate(40.0, 40.0, &[(-18.0, -1.0), (-8.0, -6.0), (8.0, -6.0), (18.0, -1.0), (26.0, -9.0 + tl), (23.0, 1.0 + tl), (26.0, 9.0 + tl), (16.0, 3.0), (0.0, 8.0), (-8.0, 5.0)], 0x8093A6);
        x.plate(40.0, 40.0, &[(-2.0, -5.0), (6.0, -15.0), (9.0, -5.0)], 0x6E8094);
        x.plate(40.0, 40.0, &[(-18.0, 1.0 + jaw), (-6.0, 3.0 + jaw * 0.3), (0.0, 7.0), (-12.0, 5.0 + jaw)], 0x9AACBE);
        for i in 0..5 {
            let k = i as f32;
            if jaw > 1.0 {
                x.bx(23.0 + k * 2.4, 41.0, 1.0, 2.0, 0xFFFFFF);
                x.bx(24.0 + k * 2.4, 40.0 + rf(jaw), 1.0, 2.0, 0xFFFFFF);
            } else {
                x.bx(24.0 + k * 2.0, 42.0 + (i % 2) as f32, 1.0, 2.0, 0xFFFFFF);
            }
        }
        x.bx(28.0, 37.0, 2.0, 2.0, INK);
        x.line((27.0, 35.0), (31.0, 36.0), 0x3A4658, 1);
    });
}
#[inline(never)]
fn dive(x: &mut Px, o: At) {
    let At { t, c, m, .. } = o;
    let dark = 0.55 * (sm(m, 2.45, 3.6) - sm(t, 9.55, 10.3));
    let d = |c: u32| bl(c, 0x02050C, dark);
    x.bands(0.0, 66.0, &[0x1E86B8, 0x17709E, 0x105A84, 0x0B466A, 0x083452].map(d));
    x.faint(0.12 * (1.0 - dark), |x| {
        for i in 0..4 {
            let (k, o) = (i as f32 * 20.0, sin(c * 0.7 + i as f32 * 1.7) * 4.0);
            x.solid(&[(8.0 + k, -1.0), (15.0 + k, -1.0), (4.0 + k + o, 66.0), (-8.0 + k + o, 66.0)], 0xCFF4FF);
        }
    });
    x.fill(0, 66, SIDE, 14, d(0xC8A86A));
    let dune = d(0xDEC084);
    for i in 0..SIDE {
        x.fill(i, 64 + r(2.0 * sin(i as f32 * 0.2)), 1, 3, dune);
    }
    for (a, col) in [(5.0, 0x3FA66A), (11.0, 0x2E8A58), (72.0, 0x3FA66A)] {
        let col = d(col);
        for j in 0..20 {
            let k = j as f32;
            x.bx(a + sin(k * 0.45 + a + c * 2.2) * 2.0 * (0.3 + k / 20.0), 66.0 - k, 2.0, 1.0, col);
        }
    }
    x.oval(66.0, 70.0, 5.0, 3.0, d(0xD8607A));
    // the cable: whole, bitten through, joined again
    if t < 2.4 {
        cable(x, &[(0.0, 58.0), (40.0, 62.0), (52.0, 60.0), (80.0, 54.0)], c, 1.0);
    } else if t >= 9.55 {
        cable(x, &[(0.0, 58.0), (40.0, 61.0), (64.0, 58.0), (80.0, 56.0)], c, sm(t, 9.55, 9.9));
    } else {
        let (k, j) = (prog(m, 2.4, 3.0), sm(t, 8.9, 9.55));
        let y = rf(mix(mix(60.0, 66.0, k) - sin(k * TAU * 1.5) * (1.0 - k) * 5.0, 58.0, j));
        cable(x, &[(0.0, 58.0), (mix(mix(52.0, 16.0, ease(k)), 64.0, j), y)], c, 0.0);
        cable(x, &[(mix(mix(53.0, 64.0, ease(k)), 64.0, j), y), (80.0, 56.0)], c, 0.0);
    }
    // the shark, far off first
    if t > 0.1 && t < 1.5 {
        x.faint(0.45, |x| {
            x.apart(mix(92.0, -14.0, prog(t, 0.1, 1.5)), 16.0 + sin(t * 4.0), false, |x| {
                x.plate(40.0, 40.0, &[(-9.0, 0.0), (-4.0, -3.0), (5.0, -3.0), (9.0, 0.0), (13.0, -5.0), (11.0, 1.0), (13.0, 5.0), (7.0, 2.0), (0.0, 4.0), (-6.0, 3.0)], 0x1A4A68);
                x.plate(40.0, 40.0, &[(-1.0, -2.0), (3.0, -7.0), (4.0, -2.0)], 0x1A4A68);
            })
        });
    }
    let (cx, cy) = diver_at(t, c);
    x.oval(cx, cy, 23.0, 22.0, 0xC9973F);
    x.oval(cx, cy, 19.0, 18.0, 0x8A6428);
    x.oval(cx, cy, 17.0, 16.0, INK);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.4;
        x.disc(cx + cos(a) * 21.0, cy + sin(a) * 20.0, 1.0, 0xFFE7A8);
    }
    x.bx(cx - 4.0, cy - 27.0, 8.0, 5.0, 0xC9973F);
    x.body(cx, cy + 6.0, 0x8A5A34);
    x.bx(cx - 9.0, cy + 20.0, 18.0, 4.0, 0xC9973F);
    if t > 1.2 && t < 4.6 {
        let (sx, sy, jaw, flip) = if t < 2.25 {
            (mix(104.0, 69.0, sm(t, 1.2, 2.25)), 57.0, 1.0 + 5.0 * sm(t, 1.5, 2.1), false)
        } else if t < 2.4 {
            (mix(69.0, 66.0, prog(t, 2.25, 2.4)), 57.0, 6.0 * (1.0 - prog(t, 2.3, 2.4)), false)
        } else if t < 3.3 {
            (66.0 + rf(sin(t * 34.0) * 2.0 * (1.0 - prog(t, 2.4, 3.3))), 57.0 + rf(sin(t * 25.0)), 0.0, false)
        } else {
            let u = sm(t, 3.3, 4.5);
            (mix(66.0, 112.0, u), mix(57.0, 46.0, u), 0.0, true)
        };
        shark(x, c, sx, sy, jaw, flip);
    }
    x.flash(t, 2.4, 0.18, 0xFFFFFF, 0.85);
    x.spark(t, 2.4, 52.0, 60.0);
    x.spark(t, 2.65, 62.0, 66.0);
    x.burst(t, 2.4, (52.0, 60.0), 26, &[0xFFF3B0, 0xFFFFFF, 0xE8C04A, 0xBDEBFF], (26.0, -6.0, 1.1), 0);
    if t > 2.4 && t < 2.95 {
        x.say("CHOMP!", 66.0, 43.0, 0xFFF3C4, Some(0x08203A));
    }
    if t > 3.0 && t < 9.0 && rem(c * 4.0, 1.0) < 0.25 {
        x.spark(0.08, 0.0, 16.0, 66.0);
    }
    // in the dark: a lamp on the helmet, and a jellyfish
    let lamp = sm(t, 4.0, 4.15) * (1.0 - sm(t, 9.6, 10.0));
    if lamp > 0.0 {
        x.glow(cx, cy - 28.0, 20, 0x8FF0E0, (0.45 + 0.05 * sin(c * 9.0)) * lamp);
        x.bx(cx - 2.0, cy - 27.0, 4.0, 3.0, 0xE8FFF8);
    }
    if t > 3.8 && t < 10.4 {
        let (came, gone, pl) = (sm(m, 3.8, 5.2), sm(t, 9.3, 10.4), sin(c * 3.6));
        let (jx, jy) = (mix(80.0, 68.0, came) + sin(c * 0.9) * 4.0, mix(-20.0, 15.0, came) - gone * 42.0 + pl * 2.5);
        x.glow(jx, jy, 12, 0xC86BD6, 0.35 + 0.15 * pl);
        x.oval(jx, jy, 6.0 - pl * 0.8, 5.0 + pl * 0.8, 0xC86BD6);
        x.bx(jx - 3.0, jy - 2.0, 2.0, 2.0, 0xF0C0F8);
        for i in 0..5 {
            for j in 0..12 {
                let k = j as f32;
                x.bx(jx - 5.0 + i as f32 * 2.5 + sin(k * 0.6 + i as f32 - c * 5.0) * (k / 8.0), jy + 4.0 + k, 1.0, 1.0, 0xC86BD6);
            }
        }
    }
    // fish
    if t < 1.9 {
        fish(x, c, mix(70.0, 100.0, prog(t, 0.0, 1.9)), 14.0, 0x7FE3F0, 1.0);
    }
    if t < 2.6 {
        fish(x, c, if t < 2.0 { 8.0 + t * 3.0 } else { mix(14.0, -20.0, prog(t, 2.0, 2.6)) }, 18.0, 0xFFD24A, if t < 2.0 { 1.0 } else { -1.0 });
    }
    if c > 4.5 && t < 9.0 {
        // (one goes by now and then, all the while)
        let u = rem((c - 4.5) / 4.5, 1.6);
        if u < 1.0 {
            x.faint(1.0 - sm(t, 8.6, 9.0), |x| fish(x, c, mix(-10.0, 90.0, u), 22.0, 0xFF9D5C, 1.0));
        }
    }
    if t > 9.7 {
        let k = sm(t, 9.7, 10.7);
        fish(x, c, mix(-12.0, 10.0, k) + sin(c) * 2.0, 16.0, 0xFFD24A, 1.0);
        fish(x, c, mix(-22.0, 18.0, k) + sin(c + 1.0) * 2.0, 25.0, 0xFF9D5C, 1.0);
        fish(x, c, mix(94.0, 70.0, k), 13.0, 0x7FE3F0, -1.0);
    }
    let (n, sd) = if dark > 0.3 { (7, 30) } else { (11, 3) };
    for i in 0..n {
        let y = rem(rnd(i + sd + 7) * 90.0 - c * 9.0 * (0.6 + rnd(i)), 90.0) - 6.0;
        x.ring(rnd(i + sd) * 80.0 + sin(c * 2.0 + i as f32) * 1.5, y, 1.0 + rnd(i) * 1.6, 0xBDEBFF);
    }
    if t > 2.4 && t < 3.8 {
        let u = prog(t, 2.4, 3.8);
        x.faint(1.0 - u, |x| (0..14).for_each(|i| x.ring(56.0 + (rnd(i) - 0.5) * 30.0 * u, 60.0 - u * 50.0 * rnd(i + 5), 1.0 + rnd(i + 2) * 2.0, 0xFFFFFF)));
    }
    // a crab, with two good claws
    if t > 7.6 {
        let walks = t < 8.9;
        let kx = rf(if walks { mix(94.0, 64.0, prog(t, 7.6, 8.9)) } else { 64.0 });
        let ky = rf(match t {
            _ if walks => 62.0 - 1.5 * sin(t * 14.0).abs(),
            _ if t < 10.3 => mix(62.0, 52.0, sm(t, 8.9, 9.55)),
            _ => 52.0 - 2.0 * sin(t * 7.0).abs() * (1.0 - sm(t, 11.0, 11.6)),
        });
        x.oval(kx, ky, 7.0, 6.0, 0xE8605A);
        x.bx(kx - 4.0, ky - 3.0, 3.0, 3.0, 0xFFFFFF);
        x.bx(kx + 1.0, ky - 3.0, 3.0, 3.0, 0xFFFFFF);
        x.bx(kx - 3.0, ky - 2.0, 2.0, 2.0, INK);
        x.bx(kx + 1.0, ky - 2.0, 2.0, 2.0, INK);
        for q in [-1.0, 1.0] {
            for i in 0..3 {
                let k = i as f32;
                let step = if walks { rf(sin(t * 20.0 + k * 2.0 + q)) } else { 0.0 };
                x.line((kx + q * 5.0, ky + 2.0 + k), (kx + q * (9.0 + k), ky + 6.0 + k + step), 0xB8403A, 1);
            }
            let up = if walks { 0.0 } else if t < 9.55 { -sm(t, 8.9, 9.3) } else { sm(t, 9.9, 10.3) };
            let px = kx + q * 12.0;
            let py = rf(ky - 9.0 + if up < 0.0 { -up * 13.0 } else { 0.0 } - up * (q * sin(t * 10.0)) * 2.0);
            x.line((kx + q * 6.0, ky), (px, py), 0xE8605A, 2);
            x.disc(px, py, 3.0, 0xE8605A);
            if sin(t * 9.0 + q) > 0.0 && !(t > 9.3 && t < 9.9) {
                x.bx(px - 0.5, py - 4.0, 1.0, 3.0, 0x0B466A);
            }
        }
        if t > 9.55 {
            x.bx(59.0, 57.0, 10.0, 3.0, 0xE8E4DA);
        }
    }
    x.spark(t, 9.55, 64.0, 57.0);
    x.burst(t, 9.55, (64.0, 58.0), 24, &[0xFFF3B0, 0xFFFFFF, 0x8FF0E0], (24.0, 0.0, 0.9), 0);
}
fn diver_at(t: f32, c: f32) -> Pt {
    let x = match t {
        _ if t < 2.6 => 30.0,
        _ if t < 8.6 => mix(30.0, 40.0, sm(t, 2.6, 4.0)),
        _ => mix(40.0, 34.0, sm(t, 8.6, 9.6)),
    };
    (rf(x), 34.0 + rf(sin(c * 1.8) * 1.2) + rf(-3.0 * pulse(t, 2.4, 0.4)) + rf(2.0 * (sm(t, 3.0, 4.0) - sm(t, 9.5, 10.2))) - rf(3.0 * pulse(t, 10.6, 0.4)))
}
#[inline(never)]
fn dive_look(t: f32, c: f32) -> Look {
    let l = if t < 2.4 {
        (keys(t, &[(0.0, 4.0), (1.1, -4.0), (1.5, 4.5)]), keys(t, &[(0.0, -3.0), (1.1, -3.0), (1.5, 3.0)]))
    } else {
        (
            keys(t, &[(2.4, 4.5), (3.2, 4.0), (3.9, 4.5), (4.3, 0.0), (5.0, 4.0), (5.6, 3.5), (6.6, 4.0), (7.0, -4.0), (7.6, 3.0), (8.0, 4.5), (8.9, 4.0), (10.3, 4.0), (10.7, 0.0)]),
            keys(t, &[(2.4, 3.0), (3.2, 3.0), (3.9, 0.0), (4.3, 1.0), (5.0, -3.5), (6.6, -3.0), (7.0, -2.0), (7.6, -1.0), (8.0, 3.0), (9.0, 2.0), (10.7, 0.0)]),
        )
    };
    let open = match t {
        _ if t < 1.5 => 1.1,
        _ if t < 2.4 => keys(t, &[(1.5, 1.1), (2.2, 1.3)]),
        _ if t < 3.1 => startled(t, 2.4),
        _ => keys(t, &[(3.1, 1.18), (3.9, 0.62), (4.9, 0.62), (5.3, 0.95), (7.8, 0.7), (8.2, 1.15)]),
    };
    let (x, y) = diver_at(t, c);
    Look::at(x, y, l, open * blinks(t, &[0.6, 3.4, 4.6, 6.2, 7.4, 9.1]), if t > 3.5 && t < 9.6 { 11.0 } else { 13.0 }, sm(t, 10.2, 10.45))
}

// ================ 4 The Jungle ================
#[derive(Clone, Copy, Default)]
struct Ape {
    left: Option<Pt>,
    right: Option<Pt>,
    look: f32,
    blink: bool,
    chew: bool,
    grin: bool,
}
fn monkey(x: &mut Px, t: f32, mx: f32, my: f32, o: Ape) {
    let (mx, my, col, skin) = (rf(mx), rf(my), 0x9A5E34, 0xE8B888);
    x.line((mx + 4.0, my + 5.0), (mx + 13.0, my + 2.0), col, 2);
    x.line((mx + 13.0, my + 2.0), (mx + 12.0 + rf(sin(t * 4.0) * 2.0), my - 5.0), col, 2);
    x.oval(mx, my + 4.0, 5.0, 6.0, col);
    for (q, arm) in [(-1.0, o.left), (1.0, o.right)] {
        if let Some(a) = arm {
            x.line((mx + q * 3.0, my + 2.0), (mx + a.0, my + a.1), col, 2);
            x.bx(mx + a.0 - 1.0, my + a.1 - 1.0, 3.0, 3.0, skin);
        } else {
            x.line((mx + q * 4.0, my + 2.0), (mx + q * 7.0, my + 7.0), col, 2);
        }
        x.line((mx + q * 3.0, my + 8.0), (mx + q * 5.0, my + 12.0), col, 2);
    }
    x.oval(mx, my - 5.0, 6.0, 5.5, col);
    x.disc(mx - 6.0, my - 6.0, 2.5, col);
    x.disc(mx + 6.0, my - 6.0, 2.5, col);
    x.oval(mx, my - 4.0, 4.0, 3.5, skin);
    let e = rf(o.look);
    for at in [-3.0, 1.0] {
        x.bx(mx + at + e, my - if o.blink { 5.0 } else { 6.0 }, 2.0, if o.blink { 1.0 } else { 2.0 }, INK);
    }
    if o.chew {
        x.bx(mx - 1.0, my - 2.0, 3.0, if rem(t * 7.0, 1.0) < 0.5 { 2.0 } else { 1.0 }, 0x5A2A1A);
    } else if o.grin {
        x.bx(mx - 3.0, my - 2.0, 7.0, 2.0, 0x5A2A1A);
        x.bx(mx - 2.0, my - 2.0, 5.0, 1.0, 0xFFFFFF);
    } else {
        x.bx(mx - 2.0, my - 2.0, 5.0, 1.0, 0x5A2A1A);
    }
}
fn plug(x: &mut Px, px: f32, py: f32) {
    let (px, py) = (rf(px), rf(py));
    x.bx(px, py, 6.0, 4.0, 0xE8E8F0);
    x.bx(px - 2.0, py, 2.0, 1.0, 0xB8B8C0);
    x.bx(px - 2.0, py + 3.0, 2.0, 1.0, 0xB8B8C0);
}
fn banana(x: &mut Px, bx: f32, by: f32, open: bool) {
    let (bx, by) = (rf(bx), rf(by));
    x.oval(bx, by, 4.0, 2.0, 0xFFD24A);
    x.line((bx - 4.0, by - 1.0), (bx - 5.0, by - 3.0), 0xFFD24A, 2);
    x.line((bx - 3.0, by - 2.0), (bx + 3.0, by - 3.0), 0x8A6A20, 1);
    x.bx(bx + 4.0, by - 1.0, 1.0, 2.0, 0x8A6A20);
    if open {
        x.bx(bx + 1.0, by - 4.0, 3.0, 4.0, 0xFFF6D0);
        x.line((bx + 1.0, by), (bx - 1.0, by + 3.0), 0xFFD24A, 1);
        x.line((bx + 4.0, by), (bx + 6.0, by + 3.0), 0xFFD24A, 1);
    }
}
fn puff(x: &mut Px, a: f32, w: f32, age: f32) {
    let u = age / 2.4;
    if u > 0.0 && u < 1.0 {
        x.faint((1.0 - u) * 2.2, |x| x.oval(57.0 + sin(u * 5.0 + a) * 4.0 - u * 3.0, 48.0 - u * 46.0, w * (0.5 + u * 0.7), w * (0.4 + u * 0.45), 0xA8C0B0));
    }
}
#[inline(never)]
fn jungle(x: &mut Px, o: At) {
    let At { t, c, m, back, .. } = o;
    let dark = 0.55 * (sm(m, 2.6, 3.8) - sm(t, 9.85, 10.5));
    let d = |c: u32| bl(c, 0x04100C, dark);
    x.bands(0.0, 66.0, &[0x2E6A52, 0x357A58, 0x44905E, 0x5AA864].map(d));
    for a in [6, 22, 60, 74] {
        x.fill(a, 0, 5, 70, d(0x5A3A26));
        x.fill(a, 0, 1, 70, d(0x7A5236));
    }
    let bush = [0x1F5A34, 0x2A7A44, 0x3A9452].map(d);
    for i in 0..60 {
        x.oval(rnd(i) * 80.0 + sin(c * 1.3 + i as f32) * 0.7, rnd(i + 9) * 14.0 - 2.0, 4.0 + rnd(i + 3) * 4.0, 3.0, bush[i as usize % 3]);
    }
    let vine = d(0x86C45A);
    for a in [14.0, 50.0, 68.0] {
        for j in 0..22 {
            let k = j as f32;
            x.bx(a + sin(k * 0.4 + c * 1.4 + a) * 1.5 * (0.3 + k / 22.0), 8.0 + k, 1.0, 1.0, vine);
        }
    }
    x.fill(0, 66, SIDE, 14, d(0x4A3A24));
    let leaves = [0x2A7A44, 0x3A9452, 0x57B45C].map(d);
    for i in 0..30 {
        x.leaf(rnd(i + 5) * 80.0 - 4.0, 66.0 + rnd(i + 31) * 12.0, leaves[i as usize % 3]);
    }
    let (hx, hy) = explorer_at(t, c);
    x.head(hx, hy);
    x.body(hx, hy, 0x8A9A5A);
    let ph = hy + rf(-4.0 * pulse(t, 2.2, 0.55));
    x.plate(hx, ph, &[(-18.0, -10.0), (-14.0, -19.0), (-6.0, -24.0), (6.0, -24.0), (14.0, -19.0), (18.0, -10.0)], 0xD8C49A);
    x.bx(hx - 23.0, ph - 11.0, 46.0, 3.0, 0xC4AC7E);
    x.bx(hx - 16.0, ph - 15.0, 32.0, 2.0, 0x6A8A4A);
    // the socket
    x.bx(48.0, 62.0, 8.0, 8.0, 0x3A2A18);
    x.bx(49.0, 63.0, 6.0, 6.0, 0xC8C8D0);
    x.bx(51.0, 65.0, 1.0, 2.0, INK);
    x.bx(53.0, 65.0, 1.0, 2.0, INK);
    // the monkey: in on a vine, off with the plug, up there till there's a banana
    let hang = |x: &mut Px, a: Pt, b: Pt| x.line(a, b, 0x86C45A, 1);
    let mut o = Ape { left: Some((-9.0, 5.0)), right: Some((3.0, -9.0)), ..Ape::default() };
    let (mx, my);
    if t < 0.85 {
        (mx, my) = (110.0, -20.0);
    } else if t < 2.1 {
        let u = prog(t, 0.85, 2.1);
        let a = mix(1.25, -0.02, ease(u * 0.95));
        (mx, my) = (50.0 + sin(a) * 74.0, -20.0 + cos(a) * 74.0);
        hang(x, (50.0, -20.0), (mx - 6.0, my - 8.0));
        o = Ape { left: Some((-6.0, -9.0)), right: Some((-7.0, 6.0)), grin: u > 0.6, ..o };
    } else if t < 3.2 {
        let u = sm(t, 2.2, 3.1);
        (mx, my) = (mix(48.52, 66.0, u), mix(54.0, 26.0, u) - wave(u * 0.5) * 6.0);
        hang(x, (mix(50.0, 66.0, u), mix(-20.0, 0.0, u)), (mx + 3.0, my - 8.0));
        o.grin = true;
    } else if t < 8.4 {
        (mx, my) = (67.0 + sin(c * 1.6) * 1.6, 24.0 + cos(c * 3.2) * 0.6);
        hang(x, (66.0, 0.0), (mx + 3.0, my - 9.0));
        o.look = if t < 4.5 { -1.0 } else if t < 5.4 { 1.0 } else if t < 7.4 { 0.0 } else { -1.0 };
        o.blink = (t > 4.9 && t < 5.05) || (t > 6.8 && t < 6.95);
        o.grin = t < 3.8;
        if t > 5.7 && t < 6.5 {
            o.left = Some((-4.0 + rf(sin(t * 30.0)), -12.0));
        }
    } else if t < 9.25 {
        let u = sm(t, 8.5, 9.25);
        (mx, my) = (mix(67.0, 63.0, u), mix(24.0, 50.0, u) - wave(u * 0.5) * 5.0);
        hang(x, (66.0, 0.0), (mx + 3.0, my - 9.0));
        o = Ape { left: Some((-9.0, 0.0)), right: Some(if u < 0.7 { (3.0, -9.0) } else { (8.0, 2.0) }), look: -1.0, ..o };
    } else {
        let u = sm(t, 10.2, 10.6);
        (mx, my) = (mix(63.0, 66.0, u), if t < 10.2 { 50.0 } else { mix(50.0, 46.0, u) + sin(t * 3.0) * 0.7 });
        hang(x, (66.0, 0.0), (mx + 3.0, my - 9.0));
        let (left, right) = if t < 9.85 { ((-10.0, 3.0), (-6.0, 11.0)) } else { ((-4.0, 1.0), (8.0, 4.0)) };
        o = Ape { left: Some(left), right: Some(right), look: -1.0, chew: t > 10.3, grin: t > 9.85 && t < 10.3, blink: false };
    }
    let lead = |x: &mut Px, a: Pt| x.line((80.0, 44.0), a, 0x1A1A24, 1);
    let mut held = None;
    if !(2.1..9.85).contains(&t) {
        lead(x, (52.0, 66.0));
        plug(x, 50.0, 64.0);
    } else {
        let (mut px, mut py) = (mx - 12.0, my + 4.0);
        if t < 8.4 {
            py += if t > 3.2 { rf(sin(c * 2.4)) } else { 0.0 };
            let u = prog(t, 2.1, 2.3);
            (px, py) = (mix(50.0, px, u), mix(64.0, py, u));
            held = Some((px, py));
        } else if t < 9.35 {
            py = my + 2.0;
        } else {
            let u = sm(t, 9.35, 9.85);
            (px, py) = (mix(51.0, 50.0, u), mix(52.0, 64.0, u * u));
        }
        lead(x, (px + 6.0, py + 2.0));
        plug(x, px, py);
    }
    // a fire, and smoke signals: long, long, short
    if t > 3.3 && t < 10.2 {
        x.bx(50.0, 56.0, 18.0, 3.0, 0x6A4226);
        x.bx(53.0, 59.0, 14.0, 3.0, 0x4A2E18);
        let (fire, f) = (sm(t, 3.5, 4.1) * (1.0 - sm(t, 8.9, 9.8)), sin(c * 17.0) * 0.5 + sin(c * 29.0) * 0.5);
        if fire > 0.0 {
            x.glow(59.0, 54.0, 17, 0xFFB43A, (0.6 + f * 0.1) * fire);
            x.oval(59.0 + f, 53.0, 4.0 * fire, (5.0 + f) * fire, 0xFFB43A);
            x.oval(59.0, 54.0, 2.0 * fire, (3.0 + f * 0.5) * fire, 0xFFF3B0);
            for i in 0..5 {
                let u = rem(c * 0.9 + i as f32 / 5.0, 1.0);
                x.bx(59.0 + sin(u * 9.0 + i as f32) * 5.0, 50.0 - u * 16.0, 1.0, 1.0, 0xFFD24A);
            }
        }
    }
    let round = lap(3);
    for (a, w) in [(4.3, 4.0), (4.75, 4.0), (5.2, 2.2), (6.2, 4.0), (6.65, 2.2), (7.1, 2.2)] {
        // (those sent before it began to be put right are still going up)
        let last = back.unwrap_or(c);
        if last >= a {
            puff(x, a, w, c - (a + floor((last - a) / round) as f32 * round));
        }
    }
    if back.is_some() {
        puff(x, 7.55, 4.0, t - 7.55);
        puff(x, 9.0, 2.0, t - 9.0);
    }
    monkey(x, c, mx, my, o);
    if let Some((px, py)) = held {
        plug(x, px, py);
    }
    let ff = sm(m, 3.4, 4.4) - sm(t, 10.0, 10.8);
    if ff > 0.0 {
        for i in 0..8 {
            let k = i as f32;
            if sin(c * 4.0 + k * 1.9) > -0.2 {
                let (fx, fy) = (rnd(i + 2) * 76.0 + sin(c * 0.9 + k * 2.0) * 6.0, 8.0 + rnd(i + 12) * 40.0 + cos(c * 1.3 + k) * 4.0);
                x.faint(ff, |x| {
                    x.glow(fx, fy, 3, 0xFFF38A, 0.6);
                    x.bx(fx, fy, 2.0, 1.0, 0xFFF38A);
                });
            }
        }
    }
    x.spark(t, 2.15, 52.0, 65.0);
    x.burst(t, 2.15, (52.0, 65.0), 18, &[0xFFF3B0, 0xFFFFFF, 0x86C45A], (24.0, 30.0, 0.8), 0);
    if t > 2.2 && t < 3.2 {
        x.say("OOK!", 68.0, 8.0, 0xFFF3C4, Some(0x4A2E18));
    }
    if t > 7.3 && t < 10.25 {
        let u = sm(t, 7.4, 8.0);
        banana(x, mix(40.0, 45.0, u), mix(86.0, 53.0, u) + if t < 8.8 { sin(t * 8.0) } else { 0.0 }, false);
    } else if t >= 10.25 {
        banana(x, mx - 6.0, my + 1.0, true);
    }
    x.spark(t, 9.85, 52.0, 65.0);
    x.burst(t, 9.9, (54.0, 56.0), 36, &[0x6BFF9A, 0xFFD24A, 0x7FE3F0, 0xFF9CC4], (30.0, 10.0, 1.2), 0);
    if t > 10.1 {
        x.twinkle(t, &[(48, 28), (58, 20), (52, 12), (74, 30)], 0x6BFF9A);
    }
}
fn explorer_at(t: f32, c: f32) -> Pt {
    let jump = rf(-3.0 * pulse(t, 2.15, 0.4) - 2.0 * pulse(t, 10.9, 0.35) - 2.0 * pulse(t, 11.3, 0.3));
    (30.0, rf(mix(42.0, 40.0, sm(t, 3.0, 3.8) - sm(t, 9.8, 10.4))) + rf(sin(c * 2.0) * 0.5) + jump)
}
#[inline(never)]
fn jungle_look(t: f32, c: f32) -> Look {
    let l = match t {
        _ if t < 1.1 => (keys(t, &[(0.0, 0.0), (0.3, -3.0), (0.8, -3.0), (1.1, 4.5)]), keys(t, &[(0.0, 0.0), (0.8, 0.0), (1.1, -3.0)])),
        _ if t < 3.2 => (keys(t, &[(1.1, 4.5), (1.6, 4.0), (2.1, 4.5), (3.1, 4.5)]), keys(t, &[(1.1, -3.0), (2.1, 2.5), (2.4, 2.0), (3.1, -2.4)])),
        _ => (
            keys(t, &[(3.2, 4.5), (4.0, 4.0), (4.6, 3.0), (5.4, 3.0), (5.8, 4.5), (6.6, 4.5), (7.0, -3.0), (7.4, 0.0), (8.0, 3.0), (8.5, 4.0), (10.5, 4.0), (10.8, 0.0)]),
            keys(t, &[(3.2, -2.4), (4.0, 2.0), (4.6, 2.0), (5.4, -2.2), (6.6, -2.2), (7.0, 0.0), (7.4, 3.0), (8.0, 2.0), (8.5, -2.0), (9.3, 2.0), (10.5, 1.0), (10.8, 0.0)]),
        ),
    };
    let open = match t {
        _ if t < 2.1 => 1.15,
        _ if t < 3.0 => startled(t, 2.15),
        _ => keys(t, &[(3.0, 1.18), (4.0, 0.7), (7.0, 0.7), (7.3, 1.1), (9.0, 1.05)]),
    };
    let (x, y) = explorer_at(t, c);
    Look::at(x, y, l, open * blinks(t, &[0.55, 3.3, 4.9, 6.1, 7.2, 8.8]), if t > 3.5 && t < 9.8 { 11.0 } else { 13.0 }, sm(t, 10.2, 10.45))
}

// ================ 5 The Arcade ================
const GX: [i32; 3] = [34, 40, 46];
const GY: [i32; 3] = [37, 42, 47];
/// Noughts and crosses: which square, who (crosses: true), and when.
const MOVES: [(usize, usize, bool, f32); 7] = [(1, 1, true, 4.4), (0, 0, false, 4.88), (2, 0, true, 5.36), (0, 2, false, 5.84), (0, 1, true, 6.32), (2, 2, false, 6.8), (2, 1, true, 7.28)];
/// Where the ball is at a point of the game.
fn ball(t: f32) -> Pt {
    let tri = |v: f32, a: f32, b: f32| a + (rem(v, 2.0 * (b - a)) - (b - a)).abs();
    (tri(t * 31.0 + 4.0, 26.0, 54.0), tri(t * 19.0 + 10.0, 40.0, 47.0))
}
fn game(t: f32) -> f32 {
    match t {
        _ if t < 1.8 => t,
        _ if t < 2.05 => 1.8,
        _ if t < 2.2 => 1.45 + (t - 2.05),
        _ if t < 3.55 => 1.6 + floor((t - 2.2) * 3.0) as f32 / 6.0,
        _ => t - 9.1,
    }
}
#[inline(never)]
fn arcade(x: &mut Px, o: At) {
    let At { t, c, m, tail, .. } = o;
    let (out, boot) = (sm(m, 3.55, 4.0), sm(t, 8.75, 9.15));
    let (dim, off) = (0.5 * (out - boot), (3.6..8.85).contains(&t));
    let d = |c: u32| bl(c, 0x03030A, dim);
    x.bands(0.0, 62.0, &[0x1A1036, 0x231446, 0x2C1856].map(d));
    for (i, (a, col)) in [(0, 0xC8487A), (60, 0x3A8AC8)].into_iter().enumerate() {
        x.fill(a, 14, 20, 52, d(col));
        x.fill(a + 3, 19, 14, 13, if off { 0x07070E } else { 0x14204A });
        if !off {
            let q = r((rem(t * (7 + i * 3) as f32, 20.0) - 10.0).abs());
            x.fill(a + 4 + q, 21 + (floor(t * 4.0) + i as i32 * 3) % 8, 2, 2, if i == 1 { 0x6BFF9A } else { 0xFF9CC4 });
            x.fill(a + 5, 29, 8, 1, 0x3A5A8A);
        }
        x.fill(a + 4, 36, 3, 3, d(0xFFD24A));
        x.fill(a + 10, 36, 3, 3, d(0x6BFF9A));
    }
    x.fill(0, 62, SIDE, 18, d(0x3A2A5A));
    if t > 8.9 {
        x.glow(40.0, 36.0, 36, 0xB58CFF, 0.35 * sm(t, 8.9, 9.3) * (1.0 + 0.15 * sin(t * 6.0)));
    }
    // the cabinet it's in
    let stick = rf(match t {
        _ if t < 1.8 => sin(t * 7.0) * 3.0,
        _ if t < 3.5 => sin(t * 23.0) * 4.0,
        _ if t > 10.4 => sin(t * 7.0) * 2.0,
        _ => 0.0,
    });
    let col = bl(0x5A3AB8, 0x2E2458, out - boot);
    x.fill(17, 16, 46, 60, col);
    x.fill(17, 16, 2, 60, blend(col, 0xFFFFFF, 77));
    x.fill(21, 8, 38, 8, 0x14122A);
    x.fill(22, 22, 36, 28, INK);
    x.fill(17, 53, 46, 7, 0x2A2440);
    x.line((29.0, 55.0), (29.0 + stick, 50.0), 0xC9CDD8, 1);
    x.disc(29.0 + stick, 49.0, 2.5, 0xFF4A56);
    x.oval(29.0, 56.0, 2.0, 1.0, 0x8A2A34);
    for (i, (a, k)) in [(44.0, 0xFFD24A), (51.0, 0x6BFF9A)].into_iter().enumerate() {
        let down = !off && sin(t * 9.0 + i as f32 * 3.0) > 0.7;
        x.disc(a, 56.0 + down as i32 as f32, 2.0, if off { blend(k, 0, 115) } else { k });
    }
    // the game on its screen
    if !(3.55..=9.4).contains(&t) {
        let (bx, by) = ball(game(t));
        for (i, c) in [0xFF4F9A, 0xFFD24A, 0x6BFF9A, 0x3CE6F0].into_iter().enumerate() {
            x.fill(24 + i as i32 * 9 + i as i32 % 2, 24, 6, 2, c);
        }
        x.bx(unit((bx - 29.0) / 22.0) * 24.0 + 24.0, 48.0, 8.0, 1.0, 0xF2F5FA);
        x.bx(bx, by, 2.0, 2.0, 0xFFF3B0);
    }
    // switching off: the picture shrinks to a line
    let shrink = |x: &mut Px, wide: f32, tall: Option<f32>| match tall {
        Some(k) => x.bx(22.0, 36.0 - 14.0 * k, 36.0, rf(28.0 * k) + 1.0, 0xB8C8E8),
        None => x.bx(40.0 - 18.0 * wide, 36.0, rf(36.0 * wide) + 1.0, 1.0, 0xFFFFFF),
    };
    if (3.45..3.95).contains(&t) {
        let u = prog(t, 3.45, 3.7);
        shrink(x, 1.0 - prog(t, 3.7, 3.95), (u < 1.0).then_some(1.0 - u));
    }
    // noughts and crosses, over and over: then it's wiped for another
    if t > 4.0 && t < 8.6 {
        let p = sm(m, 4.0, 4.35);
        for a in [37, 43] {
            x.fill(a, 35, 1, r(15.0 * p), 0xC9CDD8);
        }
        for b in [39, 44] {
            x.fill(32, b, r(17.0 * p), 1, 0xC9CDD8);
        }
        x.clip = [32 + r(18.0 * tail * 1.3), 0, SIDE, SIDE];
        for (c, row, cross, a) in MOVES {
            if t <= a {
                continue;
            }
            let (px, py, p) = (GX[c], GY[row], unit((t - a) / 0.22));
            if cross {
                for i in 0..r(p * 3.0) {
                    x.fill(px - 1 + i, py - 1 + i, 1, 1, 0xFF4F9A);
                    x.fill(px + 1 - i, py - 1 + i, 1, 1, 0xFF4F9A);
                }
            } else {
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)].into_iter().take(r(p * 8.0) as usize) {
                    x.fill(px + dx, py + dy, 1, 1, 0x3CE6F0);
                }
            }
        }
        if t > 7.75 && (t < 8.3 || rem(t * 6.0, 1.0) < 0.6) {
            x.line((32.0, GY[1] as f32), (rf(mix(32.0, 48.0, sm(t, 7.75, 8.0))), GY[1] as f32), 0xFFD24A, 1);
        }
        x.clip = ALL;
    }
    if t > 7.95 && t < 8.7 {
        x.faint(1.0 - tail * 3.0, |x| x.pop("WIN!", 40.0, 9.0, 0xFFD24A, t, 7.95, 3.0));
    }
    // its plug, at the bottom corner
    let away = sm(t, 3.6, 3.9) - sm(t, 8.2, 8.75);
    x.fill(17, 69, 5, 10, 0x14122A);
    x.fill(18, 71, 1, 2, 0xC9CDD8);
    x.fill(18, 75, 1, 2, 0xC9CDD8);
    let px = r(10.0 - 6.0 * away);
    x.line((-1.0, 75.0), (px as f32, 73.0), 0x8E93A8, 1);
    x.fill(px, 70, 7, 6, 0xE8E4DA);
    x.fill(px + 7, 71, 2, 1, 0xC9CDD8);
    x.fill(px + 7, 74, 2, 1, 0xC9CDD8);
    x.spark(t, 8.75, 19.0, 73.0);
    x.burst(t, 8.75, (19.0, 73.0), 16, &[0xFFF3B0, 0xFFFFFF, 0x3CE6F0], (22.0, 20.0, 0.7), 0);
    if (8.85..9.05).contains(&t) {
        shrink(x, prog(t, 8.85, 9.05), None);
    } else if (9.05..9.35).contains(&t) {
        let v = prog(t, 9.05, 9.35);
        x.faint(1.0 - v, |x| shrink(x, 1.0, Some(v)));
    }
    if off && t > 4.1 && rem(c, 1.4) < 1.0 {
        x.say("OFFLINE", 44.0, 73.0, 0x8E93A8, None);
    }
    if t > 9.3 {
        x.pop("READY!", 40.0, 9.0, if t > 10.6 && rem(t * 4.0, 1.0) < 0.5 { 0xFFFFFF } else { 0x6BFF9A }, t, 9.3, 5.0);
    }
    if t > 1.95 && t < 3.5 && rem(t * 5.0, 1.0) < 0.65 {
        x.say("LAG!", 40.0, 9.0, 0xFF6B6B, None);
    }
    for (i, (a, bx, by, c)) in [(10.0, 10.0, 8.0, 0xFFD24A), (10.15, 70.0, 6.0, 0x6BFF9A), (10.35, 14.0, 44.0, 0x3CE6F0), (10.5, 68.0, 46.0, 0xFF4F9A), (10.7, 40.0, 70.0, 0xFFD24A)].into_iter().enumerate() {
        x.burst(t, a, (bx, by), 22, &[c, 0xFFFFFF], (20.0, 16.0, 0.9), i as i32 * 7);
        if t > a + 0.7 && sin(t * 6.0 + i as f32 * 2.0) > 0.0 {
            x.cross(bx, by, 2, c);
        }
    }
    // it lags: slices of the picture slide sideways
    if t > 2.0 && t < 3.5 {
        let (k, hard) = (floor(t * 14.0), sm(t, 2.0, 2.3));
        for i in 0..6 {
            let (y, h, by) = (r(8.0 + rnd(k * 7 + i) * 52.0), 1 + r(rnd(k + i * 13) * 4.0), r((rnd(k * 3 + i) - 0.5) * 14.0 * hard));
            for y in y..(y + h).min(SIDE) {
                let row = &mut x.d[(y * SIDE) as usize..((y + 1) * SIDE) as usize];
                let n = by.unsigned_abs() as usize;
                if by > 0 { row.copy_within(..SIDE as usize - n, n) } else { row.copy_within(n.., 0) }
            }
        }
        for i in 0..ceil(14.0 * hard) {
            x.bx(20.0 + rnd(k * 5 + i) * 32.0, 23.0 + rnd(k + i + 20) * 27.0, 3.0 + rnd(k + i + 4) * 8.0, 1.0, [0xFF4F9A, 0x3CE6F0, 0xF2F5FA][i as usize % 3]);
        }
    }
    x.flash(t, 8.85, 0.12, 0xFFFFFF, 0.35);
}
#[inline(never)]
fn arcade_look(t: f32) -> Look {
    let mut e = Look { x: 40.0, y: 36.0, open: 1.1, h: 13.0, w: 8.0, gap: 7.0, ..Look::default() };
    if t < 3.5 {
        let (bx, by) = ball(game(t));
        (e.lx, e.ly, e.h, e.y) = (unit((bx - 26.0) / 28.0) * 8.0 - 4.0, (by - 40.0) / 7.0 * 1.5 + 0.5, 11.0, 35.0);
        if t >= 1.8 {
            let k = floor(t * 14.0);
            e.lx += (rnd(k) - 0.5) * 5.0;
            e.ly += (rnd(k + 4) - 0.5) * 3.0;
            e.open = startled(t, 1.9);
        }
    }
    if (3.45..4.1).contains(&t) {
        e.open = keys(t, &[(3.45, 1.2), (3.65, 0.15), (3.95, 0.15), (4.1, 1.0)]);
        // (it goes small as it goes up to make room for the board)
        let k = sm(t, 3.6, 4.0);
        (e.y, e.h, e.w, e.gap) = (mix(35.0, 31.0, k), mix(11.0, 8.0, k), mix(8.0, 6.0, k), mix(7.0, 6.0, k));
    }
    if (4.1..8.85).contains(&t) {
        (e.y, e.lx, e.ly, e.w, e.h, e.gap, e.open) = (31.0, 0.0, 1.0, 6.0, 8.0, 6.0, 1.0);
        for (c, row, _, a) in MOVES {
            // (a glance, not a jump)
            let k = ease((t - a + 0.2) / 0.15);
            (e.lx, e.ly) = (mix(e.lx, (c as f32 - 1.0) * 3.0, k), mix(e.ly, row as f32, k));
        }
        let (won, plug) = (sm(t, 7.8, 7.95), sm(t, 8.2, 8.35));
        (e.lx, e.ly, e.open) = (mix(mix(e.lx, 0.0, won), -4.0, plug), mix(mix(e.ly, 0.0, won), 1.5, plug), 1.0 + 0.15 * won);
    }
    if t >= 8.85 {
        let k = sm(t, 8.85, 9.3);
        (e.y, e.w, e.h, e.gap) = (mix(31.0, 36.0, k), mix(6.0, 8.0, k), mix(8.0, 13.0, k), mix(6.0, 7.0, k));
        e.open = keys(t, &[(8.85, 0.15), (9.05, 0.15), (9.3, 1.25), (9.6, 1.1)]);
    }
    e.open *= blinks(t, &[0.7, 5.6, 7.3]);
    e.happy = if t < 8.3 { sm(t, 7.85, 8.0) - sm(t, 8.15, 8.3) } else { sm(t, 9.75, 10.0) };
    e
}

// ================ the story, and its picture ================
/// How long once round the middle takes, for the film at `i`.
fn lap(i: usize) -> f32 {
    let (a, b, tail) = LOOPS[i];
    b - a + tail
}
fn paint(film: usize, x: &mut Px, o: At) {
    match film {
        0 => island(x, o),
        1 => lighthouse(x, o),
        2 => dive(x, o),
        3 => jungle(x, o),
        _ => arcade(x, o),
    }
}
fn look(film: usize, t: f32, c: f32) -> Look {
    match film {
        0 => island_look(t, c),
        1 => lighthouse_look(t, c),
        2 => dive_look(t, c),
        3 => jungle_look(t, c),
        _ => arcade_look(t),
    }
}
/// How far the picture jumps when something hits, in whole squares: when, how hard, for how long.
fn shaken(film: usize, t: f32) -> (i32, i32) {
    const HITS: [&[(f32, f32, f32)]; FILMS as usize] = [&[(2.0, 1.0, 0.25), (2.6, 3.0, 0.4)], &[(2.2, 4.0, 0.6)], &[(2.4, 4.0, 0.55)], &[(2.15, 2.0, 0.35)], &[(2.3, 2.0, 0.3), (2.9, 2.0, 0.3), (3.4, 3.0, 0.3)]];
    HITS[film].iter().filter(|h| t >= h.0 && t <= h.0 + h.2).fold((0, 0), |(x, y), (a, hard, d)| {
        let k = hard * (1.0 - (t - a) / d);
        (x + r(k * sin((t - a) * 83.0)), y + r(k * cos((t - a) * 67.0)))
    })
}

/// Where film `film` is with its clock at `c`; `back`: the clock when it began to be put right.
fn at(film: usize, c: f32, back: Option<f32>) -> At {
    let (a, b, tail) = LOOPS[film];
    if let Some(from) = back {
        let t = b + c - from;
        return At { t: t.min(END), c, m: t, tail: 0.0, back };
    }
    // (the first time round it's the film, straight on)
    let w = if c < a { c } else { a + rem(c - a, b - a + tail) };
    At { t: w.min(b), c, m: c.min(b), tail: unit((w - b) / tail), back: None }
}
fn looks(film: usize, o: At) -> Look {
    let e = look(film, o.t, o.c);
    if o.tail > 0.0 { e.to(&look(film, LOOPS[film].0, o.c), ease(o.tail)) } else { e }
}
/// Some squares of the picture before, fewer the nearer `k` is to 1.
fn over(d: &mut [u32], was: &[u32], k: f32) {
    for (i, (p, w)) in d.iter_mut().zip(was).enumerate() {
        if by4(i as i32 % SIDE, i as i32 / SIDE) + 0.5 > k * 16.0 {
            *p = *w;
        }
    }
}
/// For the Companion's chat box, which keeps its own time. When the part that goes round begins (`turns`), how long putting
/// it right takes (`rest`), and the picture and the eyes (`moment`) with the clock at `c`. `back`: how long it has been put
/// right for, and the clock when that began (None: nothing came before it).
#[allow(dead_code)]
pub mod boxed {
    use super::*;
    pub fn turns(film: usize) -> f32 {
        LOOPS[film].0
    }
    pub fn rest(film: usize) -> f32 {
        END - LOOPS[film].1
    }
    pub fn moment(film: usize, c: f32, back: Option<(f32, Option<f32>)>) -> (alloc::vec::Vec<u32>, Look, (i32, i32)) {
        let mut x = Px::new();
        let Some((since, from)) = back else {
            let o = super::at(film, c, None);
            paint(film, &mut x, o);
            return (x.d.to_vec(), looks(film, o), shaken(film, o.t));
        };
        let from_c = from.unwrap_or(LOOPS[film].1);
        let was = from.filter(|_| since < OVER).map(|c| {
            let o = super::at(film, c, None);
            paint(film, &mut x, o);
            (x.d.to_vec(), looks(film, o))
        });
        let o = super::at(film, from_c + since, Some(from_c));
        paint(film, &mut x, o);
        let mut e = looks(film, o);
        if let Some((d, l)) = was {
            over(&mut x.d, &d, since / OVER);
            e = l.to(&e, ease(since / OVER));
        }
        (x.d.to_vec(), e, shaken(film, o.t))
    }
}

/// One of the films, playing: it goes, goes round, and is put right.
pub struct Show {
    film: usize,
    speed: f32,
    x: Px,
    /// the picture it's going over from, as it begins to be put right, and how the eyes were
    was: Option<(BigVec<u32>, Look)>,
    /// the story's clock (seconds), and when it last moved on (ms)
    c: f32,
    last: u64,
    began: u64,
    /// it's to be put right; and the clock when that began
    wanted: bool,
    back: Option<f32>,
    /// leaving, from this moment, and how much of it there is (0 to 1)
    out: Option<u64>,
    seen: f32,
    shake: (i32, i32),
    look: Look,
    /// where the face's own eyes go
    pub eyes: Eyes,
    /// smiling
    pub happy: bool,
    /// a sound that's due
    sound: Option<u8>,
    /// goes up with every picture
    pub n: i32,
}
impl Show {
    /// Film `film` (1 to 5) at `speed` per cent. `back`: the internet is back, and it's the last part that's wanted.
    pub fn new(film: u8, speed: u8, back: bool, now: u64) -> Show {
        let film = (film.clamp(1, FILMS) - 1) as usize;
        let from = LOOPS[film].1;
        let mut s = Show {
            film,
            speed: speed.clamp(50, 200) as f32 / 100_000.0,
            x: Px::new(),
            was: None,
            c: if back { from } else { 0.0 },
            last: now,
            began: now,
            wanted: back,
            back: back.then_some(from),
            out: None,
            seen: 0.0,
            shake: (0, 0),
            look: Look::default(),
            eyes: Eyes::default(),
            happy: false,
            sound: Some(super::fanfare::NET + film as u8 * 2 + back as u8),
            n: 0,
        };
        s.paint(now);
        s
    }
    #[allow(dead_code)]
    pub fn film(&self) -> u8 {
        self.film as u8 + 1
    }
    /// Its speed, per cent.
    pub fn pace(&self) -> u8 {
        (self.speed * 100_000.0 + 0.5) as u8
    }
    pub fn sound(&mut self) -> Option<u8> {
        self.sound.take()
    }
    /// The internet is back: the end of it, as soon as it has gone wrong.
    pub fn put_right(&mut self) {
        self.wanted = true;
    }
    pub fn ending(&self) -> bool {
        self.wanted
    }
    /// How long it has been up (ms), and whether it has got to the part that goes round.
    pub fn age(&self, now: u64) -> (u64, bool) {
        (now.saturating_sub(self.began), self.c >= LOOPS[self.film].0)
    }
    /// Go, and give the usual face back.
    pub fn leave(&mut self, now: u64) {
        self.out.get_or_insert(now);
    }
    pub fn leaving(&self) -> bool {
        self.out.is_some()
    }
    pub fn over(&self, now: u64) -> bool {
        self.out.is_some_and(|t| now.saturating_sub(t) >= FADE_MS)
    }
    /// Move on, and paint the picture for `now`.
    #[inline(never)]
    pub fn paint(&mut self, now: u64) {
        self.c += now.saturating_sub(self.last).min(200) as f32 * self.speed;
        self.last = now;
        if self.wanted && self.back.is_none() && self.c >= LOOPS[self.film].0 {
            self.was = Some((self.x.d.clone(), self.look));
            self.back = Some(self.c);
            self.sound = Some(super::fanfare::NET + self.film as u8 * 2 + 1);
        }
        let o = at(self.film, self.c, self.back);
        if self.back.is_some_and(|b| LOOPS[self.film].1 + self.c - b >= END) {
            self.leave(now);
        }
        paint(self.film, &mut self.x, o);
        let mut e = looks(self.film, o);
        if let Some((d, l)) = &self.was {
            let k = (self.c - self.back.unwrap_or(0.0)) / OVER;
            if k >= 1.0 {
                self.was = None;
            } else {
                over(&mut self.x.d, d, k);
                e = l.to(&e, ease(k));
            }
        }
        self.look = e;
        self.shake = shaken(self.film, o.t);
        let fade = |t: u64| now.saturating_sub(t) as f32 / FADE_MS as f32;
        self.seen = unit(fade(self.began)).min(1.0 - unit(self.out.map_or(0.0, fade)));
        self.happy = e.happy > 0.5;
        let (cx, cy, q) = (e.x + e.lx + self.shake.0 as f32, e.y + e.ly + self.shake.1 as f32, CELL as f32);
        let (w, h, down) = if self.happy {
            // smiling: as wide and as tall as the arcs are
            let k = (1.0 + 0.22 * wave(unit((e.happy - 0.5) * 2.0) * 0.5)) * e.w / 8.0;
            (4.8 * k, 2.7 * k, -0.4)
        } else {
            let o = e.open * (1.0 - 1.7 * e.happy);
            (e.w / 2.0 * if o < 1.0 { 1.0 + (1.0 - o.max(0.0)) * 0.22 } else { (1.0 + (o - 1.0) * 0.35).min(1.14) }, (e.h * o).max(2.4) / 2.0, 0.0)
        };
        self.eyes = Eyes { x: [(cx - e.gap) * q, (cx + e.gap) * q], y: (cy + down) * q, w: w * q, h: h * q, on: ease(self.seen), gone: false, bare: 0.0 };
        self.n = self.n.wrapping_add(1);
    }
    /// Row `y` of it, `k` times the bot's pixels.
    pub fn row<R: Row + ?Sized>(&self, row: &mut R, k: i32, y: i32) {
        let (q, y) = (CELL * k, y / (CELL * k));
        // (what the shaking leaves bare is the edge of the picture again)
        let v = (y - self.shake.1).clamp(0, SIDE - 1);
        let from = &self.x.d[(v * SIDE) as usize..((v + 1) * SIDE) as usize];
        let all = self.seen >= 1.0;
        let (mut at, mut was) = (0, None);
        for x in 0..=SIDE {
            let c = (x < SIDE).then(|| from[(x - self.shake.0).clamp(0, SIDE - 1) as usize]).filter(|_| all || by4(x, y) + 0.5 < self.seen * 16.0);
            if c != was {
                if let Some(c) = was {
                    row.span(at * q, x * q, to565(c));
                }
                (at, was) = (x, c);
            }
        }
    }
}

/// One picture of film `film` (1 to 5) at `t` seconds into its story, round once, for tests and the picture sheet.
#[cfg(test)]
pub fn picture(film: u8, t: f32) -> alloc::vec::Vec<u32> {
    let mut x = Px::new();
    paint(film as usize - 1, &mut x, At { t, c: t, m: t, tail: 0.0, back: (t >= LOOPS[film as usize - 1].1).then_some(LOOPS[film as usize - 1].1) });
    x.d.to_vec()
}
