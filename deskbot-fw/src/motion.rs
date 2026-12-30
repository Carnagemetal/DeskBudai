//! How the face moves, in fractions of a pixel from start to finish: glances that ease in and out, a
//! head that follows them, springs with a little give, a slow float and breath that never quite repeat, and moods that
//! melt into one another. face.rs decides what it feels and where it looks; this works out how the eyes get there.
//! No tables and hardly any trigonometry: 80 points and a few multiplications for each.
//!
//! Time is stepped 4 ms at a time whatever the screen manages, so it moves the same at 30 or 60 pictures a second.

/// Points round each eye.
pub const N: usize = 40;
const STEP: f32 = 0.004;

// The chip multiplies fractions in a step or two but has no divider for them: every `/` is a slow call. So these start
// from a guess (the number's own bits, turned round) and multiply their way to the answer, right to about six digits.

/// One over `x` (not for 0).
#[inline(always)]
fn over(x: f32) -> f32 {
    let bits = x.to_bits();
    let mut y = f32::from_bits(0x7EF3_11C7u32.wrapping_sub(bits & 0x7FFF_FFFF) | (bits & 0x8000_0000));
    y *= 2.0 - x * y;
    y *= 2.0 - x * y;
    y * (2.0 - x * y)
}
/// One over the square root of `x`, for x above 0.
#[inline(always)]
fn over_sqrt(x: f32) -> f32 {
    let mut y = f32::from_bits(0x5F37_59DFu32.wrapping_sub(x.to_bits() >> 1));
    let half = 0.5 * x;
    y *= 1.5 - half * y * y;
    y *= 1.5 - half * y * y;
    y * (1.5 - half * y * y)
}
#[inline(always)]
pub(super) fn sqrt(x: f32) -> f32 {
    if x <= 0.0 { 0.0 } else { x * over_sqrt(x) }
}
/// The sine of `t` turns, to about a thousandth.
pub(super) fn wave(t: f32) -> f32 {
    let t = t - (t as i32) as f32;
    let t = if t < 0.0 { t + 1.0 } else { t };
    let (t, s) = if t >= 0.5 { (t - 0.5, -1.0) } else { (t, 1.0) };
    let p = 16.0 * t * (0.5 - t);
    s * p * (0.775 + 0.225 * p)
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
/// 0 to 1 with no jerk at either end.
fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}
/// The larger of the two, with the corner rounded over `s`.
fn soft_max(a: f32, b: f32, s: f32) -> f32 {
    0.5 * (a + b + sqrt((a - b) * (a - b) + s * s))
}

/// Something on a spring: `w` how quick, `z` how much give (1 = none).
#[derive(Clone, Copy, Default)]
struct Spring {
    x: f32,
    v: f32,
}
impl Spring {
    fn step(&mut self, to: f32, w: f32, z: f32) {
        self.v += (w * w * (to - self.x) - 2.0 * z * w * self.v) * STEP;
        self.x += self.v * STEP;
    }
}


/// What shapes an eye: half its width and height (px), its lean (sideways, as a share of its height), its lids
/// (measured from its middle in half heights: -1 is the very top), and where it is from the middle of the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub w: f32,
    pub h: f32,
    pub lean: f32,
    pub lid: f32,
    pub slope: f32,
    pub cup: f32,
    pub arch: f32,
    pub dx: f32,
    pub dy: f32,
}
const PARTS: usize = 9;
const LID: usize = 3;
const ARCH: usize = 6;
impl Shape {
    fn parts(&self) -> [f32; PARTS] {
        [self.w, self.h, self.lean, self.lid, self.slope, self.cup, self.arch, self.dx, self.dy]
    }
}

/// What the face wants this frame.
#[derive(Clone, Copy)]
pub struct Want {
    pub eyes: [Shape; 2],
    /// where it's looking (px), and whether that's something moving, to be followed rather than glanced at
    pub look: (f32, f32),
    pub follow: bool,
    /// how far it's pushed off by being tipped, turned or wandering (px), and rolled
    pub push: (f32, f32),
    pub roll: f32,
    /// 0 to 1: hearts for eyes, falling asleep
    pub love: f32,
    pub doze: f32,
    /// ms since a blink began
    pub blink: Option<f32>,
    /// what the games, a yawn, shaking its head and so on add: for each eye across, down, how wide, how tall, lean
    pub extra: [[f32; 5]; 2],
}

/// How much of a dome the glass over the eyes is: 0 is flat, 1 a ball not much bigger than the screen. Things near the
/// edge of it move less, so the eyes go further round.
const DOME: f32 = 0.75;

pub struct Motion {
    ms: u32,
    left: f32, // time not yet stepped
    look: (f32, f32),
    from: (f32, f32),
    to: (f32, f32),
    since: f32,
    takes: f32,
    // the head comes after the eyes; each eye has a sideways spring of its own
    head: [Spring; 2],
    slide: [Spring; 2],
    rise: Spring,
    roll: Spring,
    parts: [[Spring; PARTS]; 2],
    extra: [[f32; 5]; 2],
    love: f32,
    doze: f32,
    blink: Option<f32>,
    /// how curved the glass is: one over the ball's radius squared
    curve: f32,
    grow: f32,
    reach: f32,
    fresh: bool,
}

impl Motion {
    pub const fn new() -> Self {
        const S: Spring = Spring { x: 0.0, v: 0.0 };
        Motion { ms: 0, left: 0.0, look: (0.0, 0.0), from: (0.0, 0.0), to: (0.0, 0.0), since: 9.0, takes: 0.3, head: [S; 2], slide: [S; 2], rise: S, roll: S, parts: [[S; PARTS]; 2], extra: [[0.0, 0.0, 1.0, 1.0, 0.0]; 2], love: 0.0, doze: 0.0, blink: None, curve: DOME / (205.0 * 205.0), grow: 1.0 + 0.15 * DOME, reach: 1.0 + 0.6 * DOME, fresh: true }
    }
    /// Go straight to what's wanted next, without a journey there.
    pub fn restart(&mut self) {
        self.fresh = true;
    }
    pub fn step(&mut self, dt: f32, want: &Want) {
        if self.fresh {
            self.fresh = false;
            (self.look, self.from, self.to, self.since) = (want.look, want.look, want.look, 9.0);
            for e in 0..2 {
                for (s, v) in self.parts[e].iter_mut().zip(want.eyes[e].parts()) {
                    *s = Spring { x: v, v: 0.0 };
                }
                self.slide[e] = Spring { x: (want.look.0 + want.push.0) * self.reach, v: 0.0 };
            }
            self.rise = Spring { x: (want.look.1 + want.push.1) * self.reach, v: 0.0 };
            self.head = [Spring { x: want.look.0, v: 0.0 }, Spring { x: want.look.1, v: 0.0 }];
            self.roll = Spring { x: want.roll, v: 0.0 };
            (self.extra, self.love, self.doze) = (want.extra, want.love, want.doze);
        }
        if !want.follow && (want.look.0 - self.to.0).abs() + (want.look.1 - self.to.1).abs() > 0.5 {
            let (x, y) = want.look;
            let far = sqrt((x - self.look.0) * (x - self.look.0) + (y - self.look.1) * (y - self.look.1));
            (self.from, self.to, self.since) = (self.look, want.look, 0.0);
            // further takes longer, though not in proportion
            self.takes = 0.17 + 0.024 * sqrt(far);
        }
        self.blink = want.blink;
        self.left += dt.clamp(0.0, 0.1);
        while self.left >= STEP {
            self.left -= STEP;
            self.ms = self.ms.wrapping_add(4);
            self.tick(want);
        }
    }
    fn tick(&mut self, want: &Want) {
        if want.follow {
            let k = STEP / 0.045;
            self.look = (mix(self.look.0, want.look.0, k), mix(self.look.1, want.look.1, k));
            (self.from, self.to, self.since) = (self.look, self.look, 9.0);
        } else {
            self.since += STEP;
            let k = ease(self.since / self.takes);
            self.look = (mix(self.from.0, self.to.0, k), mix(self.from.1, self.to.1, k));
        }
        // tipped, everything slides that way on one loose spring, and goes a touch too far
        let (gx, gy) = ((self.look.0 + want.push.0) * self.reach, (self.look.1 + want.push.1) * self.reach);
        self.head[0].step(self.look.0, 9.0, 0.9);
        self.head[1].step(self.look.1, 9.0, 0.9);
        // the eye on the side it's going to sets off first
        let lead = if gx > self.slide[0].x { 1 } else { 0 };
        for e in 0..2 {
            self.slide[e].step(gx, if e == lead { 21.0 } else { 18.5 }, 0.68);
        }
        self.rise.step(gy, 19.0, 0.70);
        self.roll.step(want.roll + self.look.0 * 0.0005, 11.0, 0.55);
        for e in 0..2 {
            let to = want.eyes[e].parts();
            for (i, s) in self.parts[e].iter_mut().enumerate() {
                // lids are quick, sizes have more give
                let (w, z) = if (LID..=ARCH).contains(&i) { (19.0, 0.78) } else { (17.0, 0.60) };
                s.step(to[i], w, z);
            }
            // these are worked out in whole pixels, one a frame: smoothed, but only just
            for (x, to) in self.extra[e].iter_mut().zip(want.extra[e]) {
                *x = mix(*x, to, STEP / 0.018);
            }
        }
        self.love = mix(self.love, want.love, STEP / 0.07);
        self.doze = mix(self.doze, want.doze, STEP / 0.05);
    }

    /// 0 to 1: how much they're hearts now.
    pub fn love(&self) -> f32 {
        self.love
    }
    /// A place on the flat face (px from its middle) as the dome shows it, with how much it's squeezed.
    fn under(&self, x: f32, y: f32) -> (f32, f32, f32) {
        let d = if self.curve > 0.0 { self.grow * over_sqrt(1.0 + (x * x + y * y) * self.curve) } else { 1.0 };
        (x * d, y * d, d)
    }
    /// Where the middle of eye `e` is without the extras, from the middle of the screen, and how near it looks.
    pub fn at(&self, e: usize) -> (f32, f32, f32) {
        let p = &self.parts[e];
        let near = 1.0 + if e == 1 { 1.0 } else { -1.0 } * self.head[0].x * 0.0011;
        let x = p[7].x * (1.0 - self.head[0].x.abs() * 0.0004) + self.slide[e].x + self.head[0].x * 0.25;
        let y = p[8].x + self.rise.x + self.head[1].x * 0.25;
        let (fx, fy) = self.float();
        let (x, y, d) = self.under(x + fx, y + fy);
        (x, y, near * d)
    }
    /// How big eye `e` is: half its width and height.
    pub fn size(&self, e: usize) -> (f32, f32) {
        (self.parts[e][0].x, self.parts[e][1].x)
    }
    /// The float: slow waves whose lengths have nothing in common.
    fn float(&self) -> (f32, f32) {
        (2.6 * self.slow(6100, 0.0) + 1.1 * self.slow(2900, 0.3), 3.4 * self.slow(4700, 0.2) + 1.2 * self.slow(2300, 0.0))
    }
    /// A wave that takes `ms`, `from` of the way through it to begin with.
    fn slow(&self, ms: u32, from: f32) -> f32 {
        wave((self.ms % ms) as f32 / ms as f32 + from)
    }

    /// The outlines of the two eyes, from the middle of the screen.
    pub fn eyes(&self) -> [[(f32, f32); N]; 2] {
        let (fx, fy) = self.float();
        let breath = 0.013 * self.slow(3900, 0.0);
        let shut = match self.blink.map(|b| b / 1000.0) {
            None => 0.0,
            Some(b) if b < 0.075 => ease(b / 0.075),
            Some(b) => 1.0 - ease((b - 0.095) / 0.165),
        };
        let roll = self.roll.x + 0.012 * self.slow(5300, 0.6);
        let (c, s) = (1.0 - roll * roll * 0.5, roll);
        let mut out = [[(0.0, 0.0); N]; 2];
        for (e, pts) in out.iter_mut().enumerate() {
            let p = &self.parts[e];
            let v = |i: usize| p[i].x;
            let [ox, oy, ow, oh, ol] = self.extra[e];
            // turning the head brings one eye nearer
            let side = if e == 1 { 1.0 } else { -1.0 };
            let near = 1.0 + side * self.head[0].x * 0.0011;
            // stretched along the way it's going, by as much as it's made thinner
            let (vx, vy) = (self.slide[e].v, self.rise.v);
            let speed = sqrt(vx * vx + vy * vy);
            let long = (speed / 5200.0).min(0.15);
            let (ux, uy) = if speed > 1.0 { (vx / speed, vy / speed) } else { (1.0, 0.0) };
            let (w, h) = (v(0) * ow * near * (1.0 - breath) * (1.0 + 0.07 * shut), v(1) * oh * (0.5 + 0.5 * near) * (1.0 + breath));
            let lid = mix(v(3), 1.0, shut * 0.52).min(0.95);
            let cup = mix(v(5), 0.0, shut * 0.52);
            let (mx, my) = (v(7) * (1.0 - self.head[0].x.abs() * 0.0004) + self.slide[e].x + self.head[0].x * 0.25 + fx + ox, v(8) + self.rise.x + self.head[1].x * 0.25 + fy + 5.0 * shut + oy);
            // falling asleep, the lid is the eye's own curve coming down over it, flatter while it's only heavy, till
            // only a line along the bottom is left
            let gap = 2.0 * (1.0 - self.doze) + 15.0 / h.max(20.0);
            let flat = 1.0 / (1.0 + 1.1 * (gap - 0.2).max(0.0));
            for (i, q) in pts.iter_mut().enumerate() {
                let a = i as f32 * (1.0 / N as f32);
                let (cx, sy) = (wave(a + 0.25), wave(a));
                let (x, mut y) = (cx, sy);
                // the lids, meeting in the middle when it blinks
                y = soft_max(y, lid + v(4) * x, 0.2);
                y = -soft_max(-y, -(cup + v(6) * (x * x * 1.25 - 0.55)), 0.2);
                if self.doze > 0.01 {
                    y = soft_max(y, sqrt((1.0 - x * x * flat * flat).max(0.0)) - gap, 0.06);
                }
                let (mut x, mut y) = (x * w + y * h * (v(2) + ol), y * h * (1.0 - 0.80 * shut));
                if self.love > 0.01 {
                    // a heart: the usual curve for one, going round from the same place
                    let a = a + 0.25;
                    let n = wave(a);
                    let (hx, hy) = (n * n * n * 50.0 * ow, (-(13.0 * wave(a + 0.25) - 5.0 * wave(2.0 * a + 0.25) - 2.0 * wave(3.0 * a + 0.25) - wave(4.0 * a + 0.25)) * 3.3 - 6.0) * oh);
                    (x, y) = (mix(x, hx, self.love), mix(y, hy, self.love));
                }
                let along = x * ux + y * uy;
                let (x, y) = (x + along * ux * long - (x - along * ux) * long * 0.5, y + along * uy * long - (y - along * uy) * long * 0.5);
                let (x, y) = (x + mx, y + my);
                let (x, y, _) = self.under(x * c - y * s, x * s + y * c);
                *q = (x, y);
            }
        }
        out
    }
}

/// Where row `y` crosses an outline: up to four places, in order, with how many pixels each edge is spread over and
/// one over that (the chip is slow at dividing, so it's done once a crossing, not once a pixel).
fn crossings(shape: &[(f32, f32); N], y: f32, xs: &mut [(f32, f32, f32); 4]) -> usize {
    let mut n = 0;
    let mut a = shape[N - 1];
    for &b in shape {
        if (a.1 <= y) != (b.1 <= y) && n < 4 {
            let s = (b.0 - a.0) / (b.1 - a.1);
            let spread = (s.abs() * 0.5).clamp(1.0, 24.0);
            xs[n] = (a.0 + (y - a.1) * s, spread, 1.0 / spread);
            n += 1;
        }
        a = b;
    }
    for i in 1..n {
        let mut j = i;
        while j > 0 && xs[j].0 < xs[j - 1].0 {
            xs.swap(j, j - 1);
            j -= 1;
        }
    }
    n & !1
}
/// One side of an outline: the rows it's on (`lo` up to `hi`), a place on it, how far across it goes for each row down,
/// and how many pixels its edge is spread over, with one over that.
#[derive(Clone, Copy)]
struct Side {
    lo: f32,
    hi: f32,
    x: f32,
    y: f32,
    slope: f32,
    spread: f32,
    inv: f32,
}
/// How many rows of the screen share a list of the sides that are on them, and how many lists that makes.
const BAND: usize = 16;
const BANDS: usize = 480 / BAND;

/// An outline made ready to be drawn a row at a time on the bot: what needs dividing is done once a side instead of once
/// a row, and a row only looks at the few sides near it instead of at all of them.
pub struct Sides {
    side: [Side; N],
    /// a bit for each side that's on any of these rows
    on: [u64; BANDS],
}
impl Sides {
    pub const fn new() -> Self {
        Sides { side: [Side { lo: 0.0, hi: 0.0, x: 0.0, y: 0.0, slope: 0.0, spread: 1.0, inv: 1.0 }; N], on: [0; BANDS] }
    }
    pub fn set(&mut self, shape: &[(f32, f32); N]) {
        self.on = [0; BANDS];
        let mut a = shape[N - 1];
        for (i, &b) in shape.iter().enumerate() {
            let (lo, hi) = if a.1 < b.1 { (a.1, b.1) } else { (b.1, a.1) };
            if hi > lo && hi > 0.0 && lo < 480.0 {
                let slope = (b.0 - a.0) * over(b.1 - a.1);
                let spread = (slope.abs() * 0.5).clamp(1.0, 24.0);
                self.side[i] = Side { lo, hi, x: a.0, y: a.1, slope, spread, inv: if spread > 1.0 { over(spread) } else { 1.0 } };
                for on in &mut self.on[lo.max(0.0) as usize / BAND..=(hi as usize / BAND).min(BANDS - 1)] {
                    *on |= 1 << i;
                }
            }
            a = b;
        }
    }
    /// The same as `crossings`, for `y` in row `row` of the screen.
    #[inline(always)]
    fn crossings(&self, on: u64, y: f32, xs: &mut [(f32, f32, f32); 4]) -> usize {
        let mut n = 0;
        // (a half at a time: the chip's registers are 32 bits)
        for (from, half) in [(0, on as u32), (32, (on >> 32) as u32)] {
            let mut left = half;
            while left != 0 {
                let s = &self.side[(from + left.trailing_zeros()) as usize % N];
                left &= left - 1;
                if s.lo <= y && y < s.hi && n < 4 {
                    // (kept in order, left to right, as they come)
                    let new = (s.x + (y - s.y) * s.slope, s.spread, s.inv);
                    let mut j = n;
                    while j > 0 && new.0 < xs[j - 1].0 {
                        xs[j] = xs[j - 1];
                        j -= 1;
                    }
                    xs[j] = new;
                    n += 1;
                }
            }
        }
        n & !1
    }
    /// Row `y` of the outline, as `row` draws it.
    #[inline(always)]
    pub fn row(&self, y: i32, paint: impl FnMut(i32, i32, f32)) {
        let on = self.on[(y.max(0) as usize / BAND).min(BANDS - 1)];
        if on == 0 {
            return;
        }
        let mut xs = [[(0.0f32, 1.0f32, 1.0f32); 4]; 2];
        let n = [self.crossings(on, y as f32 + 0.25, &mut xs[0]), self.crossings(on, y as f32 + 0.75, &mut xs[1])];
        runs(&xs, n, paint);
    }
}

/// Row `y` of an outline: `solid(from, to)` for the runs inside it, and `edge(x, how much)` (0 to 1) for the pixels
/// only partly in it. Two looks a row.
/// `K` is how many times as big it's drawn: one look and whole pixels are enough when each is only a part of a real one.
pub fn row<const K: i32>(shape: &[(f32, f32); N], y: i32, mut paint: impl FnMut(i32, i32, f32)) {
    if K > 1 {
        let mut xs = [(0.0f32, 1.0f32, 1.0f32); 4];
        let n = crossings(shape, (y as f32 + 0.5) / K as f32, &mut xs);
        for p in xs[..n].chunks_exact(2) {
            let (a, b) = ((p[0].0 * K as f32 + 0.5) as i32, (p[1].0 * K as f32 + 0.5) as i32);
            if b > a {
                paint(a, b, 1.0);
            }
        }
        return;
    }
    let mut xs = [[(0.0f32, 1.0f32, 1.0f32); 4]; 2];
    let n = [crossings(shape, y as f32 + 0.25, &mut xs[0]), crossings(shape, y as f32 + 0.75, &mut xs[1])];
    runs(&xs, n, paint);
}
/// What two looks at a row found, painted.
#[inline(always)]
fn runs(xs: &[[(f32, f32, f32); 4]; 2], n: [usize; 2], mut paint: impl FnMut(i32, i32, f32)) {
    let most = n[0].max(n[1]);
    if most == 0 {
        return;
    }
    let part = |x: i32, a: usize, b: usize| {
        let m = x as f32 + 0.5;
        let mut k = 0.0;
        for s in 0..2 {
            for p in xs[s][a.min(n[s])..b.min(n[s])].chunks_exact(2) {
                k += 0.5 * (((m - p[0].0) * p[0].2 + 0.5).clamp(0.0, 1.0) - ((m - p[1].0) * p[1].2 + 0.5).clamp(0.0, 1.0)).max(0.0);
            }
        }
        k
    };
    let floor = |x: f32| if x < 0.0 { x as i32 - 1 } else { x as i32 };
    // the same number of crossings both times: each pair is a run with an edge at either end. If not, pixel by pixel
    let same = n[0] == n[1];
    let mut i = 0;
    while i < most {
        let end = if same { i + 2 } else { most };
        let (mut a, mut a1, mut b0, mut b) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        for s in 0..2 {
            let run = &xs[s][i.min(n[s])..end.min(n[s])];
            if let (Some(l), Some(r)) = (run.first(), run.last()) {
                (a, a1) = (a.min(floor(l.0 - l.1 * 0.5)), a1.max(floor(l.0 + l.1 * 0.5) + 1));
                (b0, b) = (b0.min(floor(r.0 - r.1 * 0.5)), b.max(floor(r.0 + r.1 * 0.5) + 1));
            }
        }
        if same && b0 > a1 {
            // the usual run: only one of its edges matters at each end, so the other isn't worked out
            let (l, r) = ([xs[0][i], xs[1][i]], [xs[0][i + 1], xs[1][i + 1]]);
            let side = |e: &[(f32, f32, f32); 2], x: i32| {
                let m = x as f32 + 0.5;
                0.5 * (((m - e[0].0) * e[0].2 + 0.5).clamp(0.0, 1.0) + ((m - e[1].0) * e[1].2 + 0.5).clamp(0.0, 1.0))
            };
            for x in a..a1 {
                paint(x, x + 1, side(&l, x));
            }
            paint(a1, b0, 1.0);
            for x in b0..b {
                paint(x, x + 1, 1.0 - side(&r, x));
            }
            i = end;
            continue;
        }
        for x in a..b {
            paint(x, x + 1, part(x, i, end));
        }
        i = end;
    }
}
