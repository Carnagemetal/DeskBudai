//! The Long Road: a wizard, an archer, a smith, a wanderer, a bard, a scout, a healer and a cook, all made up for this. The
//! Cursed Ring goes from hand to hand and into the fire mountain. In Hold The Bridge they keep a beast of fire off with light,
//! arrows, a hammer, a pie, a lute, a rope, a lantern and a pan. Light The Beacons: a peak and a fire each, every one lit another
//! way. The Walking Company crosses a land each and meets on one summit.

use super::super::pen::{C, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene};
use super::gear::gem;
use super::kit::*;
use super::tale::{MID, Tale, World, cells, show, spread};
use super::{EYES, Notes, Now, Pair, put, tune};

type At2 = (f64, f64);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hero {
    /// the one who throws the ring
    Hooded,
    Wizard,
    Archer,
    Smith,
    Wanderer,
    Bard,
    Scout,
    Healer,
    Cook,
}
use Hero::*;
/// The company in its usual order.
const ALL: [Hero; 8] = [Wizard, Archer, Smith, Wanderer, Bard, Scout, Healer, Cook];
impl Hero {
    fn hue(self) -> C {
        match self {
            Hooded => 0x4F6A52,
            Wizard => 0x8790A6,
            Archer => 0x3F8A55,
            Smith => 0x9A4A36,
            Wanderer => 0x7A5A8E,
            Bard => 0xA03E6E,
            Scout => 0x3A6E9C,
            Healer => 0x2F8A84,
            Cook => 0xB9C0CC,
        }
    }
    fn trim(self) -> C {
        match self {
            Hooded => 0xE8D3A0,
            Archer => 0x7BE07B,
            Bard => 0xFFD36A,
            Scout => 0xCFE2F2,
            Healer => 0x9CF0D0,
            Cook => 0xD8483E,
            _ => 0xE8C874,
        }
    }
}
const FACE: C = 0x171326;
const CREAM: C = 0xFFF6D0;
const YELLOW: C = 0xFFE07A;
const AMBER: C = 0xFF9A34;
const EMBER: C = 0xE8542A;
const BRASS: C = 0xC99A45;
const PIPE: C = 0x3A2A1E;
const ROPE: C = 0xD8B27A;
const STARLIGHT: C = 0xCFE6FF;
const NOTES: [C; 3] = [0xFFD36A, 0xFF9ECF, 0x9CE8FF];

// ------------------------------------------------------------------------------------ sums ---

/// 1 from `a` to `b`, with this long to come and to go.
fn near(t: f64, a: f64, b: f64, by: f64) -> f64 {
    keys(t, &[(a, 0.0), (a + by, 1.0), (b, 1.0), (b + by, 0.0)])
}
/// The whole numbers from nought that are less than this.
fn upto(n: f64) -> impl Iterator<Item = f64> {
    (0..n.ceil().max(0.0) as i32).map(f64::from)
}
fn skies<const N: usize>(a: &[C; N], b: &[C; N], k: f64) -> [C; N] {
    std::array::from_fn(|i| blend(a[i], b[i], k))
}
fn shaken(t: f64, by: f64) -> At2 {
    (r(by * (t * 61.0).sin()), r(by * (t * 47.0 + 1.0).sin()))
}
/// How much bigger things in the sky are in the chat box when there are more than three, as it's so much wider then.
fn vast(w: &World) -> f64 {
    if w.chat { (w.w / 240.0).max(1.0) } else { 1.0 }
}
/// How many are in the top row.
fn top(n: usize) -> usize {
    if n > 4 { n / 2 } else { n }
}
/// The width of row `k` in squares: the top one of two is shorter if they're an odd number.
fn wide(w: &World, k: usize) -> f64 {
    if w.two && k == 0 { top(w.n) as f64 * 80.0 } else { w.w }
}
/// The story's time for what flies about after `a`: it comes down while the story waits, and doesn't hang there.
fn falling(n: &Now, a: f64) -> f64 {
    if n.t > a { n.t + n.at.held as f64 } else { n.t }
}
/// `n` turns from `a` to `b` by twos, for when there are too many to go one after another.
fn by_twos(i: usize, n: usize, a: f64, b: f64) -> f64 {
    mix(a, b - 0.2, (i / 2) as f64 / (n.div_ceil(2) - 1) as f64) + (i % 2) as f64 * 0.2
}
/// The bar is a step fuller at each place where the story may wait, and the last one is where it's all in.
fn waits(l: &[f64]) -> Vec<(u8, f32)> {
    gates(l, 0.0)
}
/// The middle for words, so that a gap between two of their letters is at the join of two windows.
fn seam(s: &str, x: f64, p: f64) -> f64 {
    let n = s.len() as f64;
    x - (4.0 * r(n / 2.0) - 0.5) * p + (4.0 * n - 1.0) * p / 2.0
}
/// The new version's number, small, under the last words. Nothing when it's only for fun.
fn number(f: &mut Px, n: &Now, a: f64, (x, y): At2, p: f64, edge: C) {
    if !n.new().is_empty() {
        f.words(n.new(), x, y, p, PURE, Some(edge), drop_in(n.t, a + 0.35, 3.0));
    }
}

/// Where someone's face is in the window, how big, where it looks (in units), and how high it has jumped.
#[derive(Clone, Copy, Default)]
struct Stand {
    x: f64,
    y: f64,
    k: f64,
    look: At2,
    air: f64,
}
impl Stand {
    fn eyes(&self, on: f64) -> Pair {
        Pair { x: on * ((self.x - 40.0) * SQ + self.look.0 * 0.5), y: on * (self.y * SQ - 107.5 + self.look.1), size: mix(1.0, 0.42 * self.k, on), ..EYES }
    }
    /// The same place while it comes from the plain face to there.
    fn at(&self, on: f64) -> At2 {
        (mix(40.0, self.x, on), mix(MID, self.y, on))
    }
}
/// Draw in Companion `i`'s own window only, when there's one above another.
fn part(w: &World, i: usize, x: &mut Px, f: &mut Px, draw: impl FnOnce(&mut Px, &mut Px)) {
    let (a, b) = w.cells[i];
    x.with(|x| f.with(|f| {
        if w.two {
            x.only(a, b, 80.0, 80.0);
            f.only(a, b, 80.0, 80.0);
        }
        draw(x, f);
    }));
}

// ----------------------------------------------------------------------- the company's things ---

fn sized(l: &[At2], k: f64) -> Vec<At2> {
    l.iter().map(|p| (p.0 * k, p.1 * k)).collect()
}
fn face(x: &mut Px, (cx, cy): At2, k: f64, c: C) {
    for j in upto(21.0 * k) {
        let u = j / k;
        let q = 32.0 * k * if u < 15.0 { 1.0 } else { 1.0 - 0.09 * (u - 14.0) };
        x.rect(cx - q / 2.0, cy - 9.0 * k + j, q, 1.0, if j < 3.0 * k { 0x0D0A18 } else { c });
    }
}
/// `h` long, and its hem blown this far to the side.
fn cloak(f: &mut Px, (cx, cy): At2, k: f64, (c, trim): (C, C), h: f64, blown: f64) {
    let p = pic(&format!("road cloak {c} {trim} {k} {h} {blown}"), 90, 70, (45.0, 4.0), |x| {
        x.plate(0.0, 0.0, &sized(&[(-9.0, 0.0), (9.0, 0.0), (19.0, 6.0), (23.0 + blown, h * 0.7), (24.0 + blown * 1.8, h), (-24.0 + blown, h), (-23.0, h * 0.7), (-19.0, 6.0)], k), &tones(c));
        for a in [-11.0, -3.0, 6.0, 13.0] {
            x.line(a * k * 0.8, 13.0 * k, a * k * 1.1 + blown * 0.6, h * k - 2.0, dark(c, 0.4));
        }
        x.rect(-2.0 * k, 1.0, 4.0 * k, 3.0 * k, trim);
        x.dot(-k, 1.0, PURE);
    });
    f.stamp(&p, cx, cy + 11.0 * k);
}
fn hood(f: &mut Px, (cx, cy): At2, k: f64, c: C) {
    let p = pic(&format!("road hood {c} {k}"), 60, 60, (30.0, 32.0), |x| {
        let d = tones(dark(c, 0.35));
        x.plate(0.0, 0.0, &sized(&[(-6.0, -23.0), (3.0, -27.0), (10.0, -22.0), (17.0, -15.0), (20.0, -4.0), (21.0, 10.0), (13.0, 18.0), (-13.0, 18.0), (-21.0, 10.0), (-20.0, -4.0), (-16.0, -15.0)], k), &tones(c));
        x.plate(0.0, 0.0, &sized(&[(-16.0, -9.0), (-10.0, -15.0), (10.0, -15.0), (16.0, -9.0), (17.0, 9.0), (11.0, 13.0), (-11.0, 13.0), (-17.0, 9.0)], k), &[d[0], d[1], d[1], d[1], d[2]]);
        x.clear(-15.0 * k, -9.0 * k, 30.0 * k, 20.0 * k);
    });
    f.stamp(&p, cx, cy);
}
fn tall_hat(f: &mut Px, (cx, cy): At2, k: f64) {
    let p = pic(&format!("road wizard {k}"), 70, 64, (34.0, 48.0), |x| {
        let t = tones(Wizard.hue());
        x.plate(0.0, 0.0, &sized(&[(-13.0, -10.0), (-10.0, -20.0), (-6.0, -30.0), (-9.0, -37.0), (-19.0, -41.0), (-6.0, -43.0), (3.0, -38.0), (8.0, -27.0), (13.0, -10.0)], k), &t);
        x.line(-7.0 * k, -28.0 * k, 2.0 * k, -26.0 * k, t[1]);
        x.line(-8.0 * k, -21.0 * k, -k, -20.0 * k, t[1]);
        x.rect(-13.0 * k, -14.0 * k, 26.0 * k, 3.0 * k, 0x5A4636);
        x.rect(5.0 * k, -14.0 * k, 3.0 * k, 3.0 * k, 0xD8B25A);
        x.plate(0.0, 0.0, &sized(&[(-26.0, -6.0), (-15.0, -12.0), (15.0, -12.0), (26.0, -8.0), (15.0, -6.0), (-15.0, -6.0)], k), &t);
    });
    f.stamp(&p, cx, cy);
}
fn beard(f: &mut Px, (cx, cy): At2, k: f64, c: C, long: f64, plaits: bool) {
    let p = pic(&format!("road beard {c} {k} {long}"), 50, 60, (25.0, 4.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &sized(&[(-15.0, -1.0), (-9.0, 1.0), (-4.0, -1.0), (4.0, -1.0), (9.0, 1.0), (15.0, -1.0), (14.0, 6.0), (9.0, long * 0.6), (2.0, long), (-2.0, long), (-9.0, long * 0.6), (-14.0, 6.0)], k), &t);
        for a in [-8.0, -3.0, 3.0, 8.0] {
            x.line(a * k, 4.0 * k, a * k * 0.6, long * k * 0.65, t[1]);
        }
        for q in [-1.0, 1.0].into_iter().filter(|_| plaits) {
            x.rect(q * 8.0 * k - 1.5 * k, long * k * 0.55, 3.0 * k, 5.0 * k, t[2]);
            x.rect(q * 8.0 * k - 1.5 * k, long * k * 0.55 + 3.0 * k, 3.0 * k, 2.0 * k, 0xD8B25A);
        }
    });
    f.stamp(&p, cx, cy + 9.0 * k);
}
fn helm(f: &mut Px, (cx, cy): At2, k: f64) {
    let p = pic(&format!("road helm {k}"), 60, 50, (30.0, 34.0), |x| {
        let (t, b) = (tones(0x7E889C), tones(BRASS));
        x.plate(0.0, 0.0, &sized(&[(-18.0, -8.0), (-17.0, -16.0), (-10.0, -23.0), (0.0, -26.0), (10.0, -23.0), (17.0, -16.0), (18.0, -8.0)], k), &t);
        x.plate(0.0, 0.0, &sized(&[(-3.0, -28.0), (3.0, -28.0), (3.0, -8.0), (-3.0, -8.0)], k), &b);
        x.plate(0.0, 0.0, &sized(&[(-20.0, -12.0), (20.0, -12.0), (20.0, -7.0), (-20.0, -7.0)], k), &b);
        for a in [-14.0, -8.0, 8.0, 14.0] {
            x.dot(a * k, -10.0 * k, 0x4A3416);
        }
        x.plates(0.0, 0.0, &sized(&[(16.0, -7.0), (20.0, -7.0), (20.0, 6.0), (17.0, 9.0)], k), &t);
    });
    f.stamp(&p, cx, cy);
}
fn curls(f: &mut Px, (cx, cy): At2, k: f64) {
    let c = 0x8A5530;
    for (a, b) in [(-18.5, -3.0), (18.5, -3.0), (-18.0, -9.0), (18.0, -9.0), (-13.0, -14.0), (13.0, -14.0), (-7.0, -18.0), (7.0, -18.0), (0.0, -19.0), (-9.0, -12.0), (-1.0, -13.0), (8.0, -12.0)] {
        f.disc(cx + a * k, cy + b * k, 4.4 * k, dark(c, 0.35));
        f.disc(cx + a * k - 0.5, cy + b * k - 0.7, 3.5 * k, c);
        f.rect(cx + a * k - 1.5 * k, cy + b * k - 2.2 * k, 2.0 * k, 1.0, light(c, 0.28));
    }
}
fn cap(f: &mut Px, (cx, cy): At2, k: f64) {
    let p = pic(&format!("road cap {k}"), 60, 50, (30.0, 34.0), |x| {
        x.plate(0.0, 0.0, &sized(&[(-19.0, -12.0), (-17.0, -19.0), (-7.0, -24.0), (8.0, -24.0), (20.0, -18.0), (22.0, -11.0), (14.0, -9.0), (-16.0, -9.0)], k), &tones(0xB84A7E));
        x.rect(-17.0 * k, -11.0 * k, 34.0 * k, 3.0 * k, 0x6E2A4C);
        x.rect(-11.0 * k, -11.0 * k, 3.0 * k, 3.0 * k, 0xFFD36A);
    });
    f.stamp(&p, cx, cy);
    for i in 0..16 {
        let n = i as f64;
        f.rect(cx + (-11.0 - n * 0.7) * k, cy + (-14.0 - n * 0.8) * k, if i < 3 { 1.0 } else if i < 12 { 3.0 } else { 2.0 }, 1.0, if i % 4 == 3 { PURE } else { 0x7FE0C8 });
    }
}
fn flying_cap(f: &mut Px, (cx, cy): At2, k: f64) {
    f.plates(r(cx), r(cy), &sized(&[(15.0, -9.0), (21.0, -9.0), (21.0, 7.0), (16.0, 10.0)], k), &tones(0x7A5230));
    let p = pic(&format!("road leather {k}"), 60, 50, (30.0, 34.0), |x| {
        x.plate(0.0, 0.0, &sized(&[(-19.0, -9.0), (-18.0, -17.0), (-10.0, -24.0), (10.0, -24.0), (18.0, -17.0), (19.0, -9.0)], k), &tones(0x9A6A3C));
        x.rect(-19.0 * k, -13.0 * k, 38.0 * k, 3.0, 0xE8DCC0);
        for q in [-7.0, 7.0] {
            x.disc(q * k, -17.0 * k, 4.4 * k, PIPE);
            x.disc(q * k, -17.0 * k, 3.0 * k, 0x7FD0E8);
            x.dot(q * k - 2.0, -19.0 * k, PURE);
        }
    });
    f.stamp(&p, cx, cy);
}
/// The healer's white cowl, with a leaf on its band.
fn cowl(f: &mut Px, (cx, cy): At2, k: f64) {
    let p = pic(&format!("road cowl {k}"), 60, 60, (30.0, 32.0), |x| {
        x.plate(0.0, 0.0, &sized(&[(-8.0, -22.0), (8.0, -22.0), (17.0, -16.0), (20.0, -4.0), (21.0, 10.0), (14.0, 19.0), (-14.0, 19.0), (-21.0, 10.0), (-20.0, -4.0), (-17.0, -16.0)], k), &tones(0xEDE4D0));
        x.rect(-17.0 * k, -14.0 * k, 34.0 * k, 3.0 * k, 0x2F8A84);
        x.oval(0.0, -14.0 * k, 3.0 * k, 5.0 * k, 0x3E8F46);
        x.oval(-0.5, -14.5 * k, 1.6 * k, 3.6 * k, 0x9CE07A);
        x.clear(-15.0 * k, -9.0 * k, 30.0 * k, 20.0 * k);
    });
    f.stamp(&p, cx, cy);
}
/// The cook's tall white hat, and a moustache.
fn cook_hat(f: &mut Px, (cx, cy): At2, k: f64) {
    let p = pic(&format!("road cook {k}"), 60, 64, (30.0, 42.0), |x| {
        for (c, o) in [(0xA9B0C0, 0.0), (0xF6F4EE, -1.0)] {
            for (a, b, big) in [(-10.0, -23.0, 8.0), (10.0, -23.0, 8.0), (0.0, -27.0, 9.0), (0.0, -20.0, 9.0)] {
                x.disc(a * k + o, b * k + o, big * k, c);
            }
        }
        x.plate(0.0, 0.0, &sized(&[(-15.0, -18.0), (15.0, -18.0), (16.0, -8.0), (-16.0, -8.0)], k), &tones_by(0xE8E6E0, 0.7));
        for a in [-8.0, 0.0, 8.0] {
            x.rect(a * k, -23.0 * k, 1.0, 8.0 * k, 0xC2C8D4);
        }
    });
    f.stamp(&p, cx, cy);
    for q in [-1.0, 1.0] {
        f.oval(cx + q * 4.0 * k, cy + 10.5 * k, 4.4 * k, 1.8 * k, 0xA8703C);
        f.dot(cx + q * 9.0 * k, cy + 8.5 * k, 0xA8703C);
    }
}
fn pack(x: &mut Px, (cx, cy): At2, k: f64) {
    x.plate(cx, cy, &sized(&[(-27.0, 4.0), (-14.0, 2.0), (-14.0, 34.0), (-29.0, 34.0), (-31.0, 16.0)], k), &tones(0x8A6238));
    let (px, py) = (cx - 23.0 * k, cy + k);
    x.oval(px, py, 6.0 * k, 4.0 * k, 0x5E4630);
    x.oval(px, py, 4.0 * k, 2.6 * k, 0x9C7A52);
    x.oval(px, py, 1.6 * k, 1.0, 0x5E4630);
}
fn bow(x: &mut Px, (cx, cy): At2, k: f64) {
    for i in -20..=20 {
        let n = i as f64;
        x.rect(cx + 24.0 * k - n * n * 0.022 * k, cy + (4.0 + n) * k, 2.0, k.max(1.0), if i % 5 != 0 { 0xA9743F } else { 0xD9A868 });
    }
    x.line(cx + 15.2 * k, cy - 16.0 * k, cx + 15.2 * k, cy + 24.0 * k, 0xD8D2C0);
}
fn quiver(x: &mut Px, (cx, cy): At2, k: f64) {
    x.line_by(cx - 15.0 * k, cy + 16.0 * k, cx - 23.0 * k, cy - 6.0 * k, 0x6B4526, 5.0 * k);
    for (i, c) in [0xE9685F, 0xF2F0E0, 0x7FE0A8].into_iter().enumerate() {
        let i = i as f64 * 3.0;
        x.line(cx - (20.0 + i) * k, cy - 5.0 * k, cx - (22.0 + i) * k, cy - 14.0 * k, 0xD8D2C0);
        x.rect(cx - (23.0 + i) * k, cy - 17.0 * k, 3.0, 4.0 * k, c);
    }
}
/// The wizard's staff, from its light down to its foot.
fn staff(f: &mut Px, (ax, ay): At2, (bx, by): At2, c: C, big: f64) {
    f.line_by(ax + 1.0, ay + 3.0, bx + 1.0, by, 0x4A3322, 3.0);
    f.line(ax, ay + 3.0, bx, by, 0x8A6240);
    for q in [-1.0, 1.0] {
        f.line(ax + q * 2.0, ay + 3.0, ax + q * 3.0, ay - 2.0, 0x6B4A30);
    }
    f.disc(ax, ay - 1.0, big + 1.0, c);
    f.disc(ax - 0.5, ay - 1.5, big * 0.5, PURE);
}
/// The smith's hammer, held here and leaning by `a` (0 is up, more is forward).
fn hammer(f: &mut Px, (x, y): At2, k: f64, a: f64) {
    let (s, c) = (a.sin(), -a.cos());
    f.line_by(x - s * 8.0 * k, y - c * 8.0 * k, x + s * 20.0 * k, y + c * 20.0 * k, 0x7A5534, 2.0);
    let (hx, hy, flat) = (r(x + s * 22.0 * k), r(y + c * 22.0 * k), s.abs() > 0.7);
    let l = if flat { [(-5.0, -8.0), (5.0, -8.0), (5.0, 8.0), (-5.0, 8.0)] } else { [(-8.0, -5.0), (8.0, -5.0), (8.0, 5.0), (-8.0, 5.0)] };
    f.plate(hx, hy, &sized(&l, k), &tones(0x8E98AC));
    let (a, b) = if flat { (5.0, 1.0) } else { (1.0, 5.0) };
    f.rect(hx - a * k, hy - b * k, if flat { 10.0 } else { 3.0 } * k, if flat { 3.0 } else { 10.0 } * k, BRASS);
}
fn lute(f: &mut Px, (x, y): At2, k: f64) {
    f.line_by(x + 5.0 * k, y - 3.0 * k, x + 21.0 * k, y - 13.0 * k, 0x6B4526, 2.0);
    f.rect(x + 20.0 * k, y - 16.0 * k, 3.0, 4.0, PIPE);
    f.oval(x, y, 8.0 * k, 6.5 * k, 0x5E3A1E);
    f.oval(x - 0.5, y - 0.7, 6.8 * k, 5.4 * k, 0xD08A44);
    f.disc(x + 1.0, y, 2.2 * k, 0x2A1810);
    f.line(x - 4.0 * k, y + 2.0 * k, x + 20.0 * k, y - 13.0 * k, 0xF6E8D0);
}
fn spyglass(f: &mut Px, (x, y): At2, k: f64) {
    f.line_by(x, y, x + 8.0 * k, y - 3.0 * k, 0x8A5E38, 4.0);
    f.line_by(x + 8.0 * k, y - 3.0 * k, x + 15.0 * k, y - 6.0 * k, BRASS, 5.0);
    f.rect(x + 16.0 * k - 1.0, y - 6.0 * k - 3.0, 2.0, 6.0, 0xBFE8F6);
}
/// The healer's lantern, hanging from this hand.
fn lantern(f: &mut Px, x: f64, y: f64) {
    f.line(x - 2.0, y + 3.0, x, y, 0x5A4636);
    f.line(x + 2.0, y + 3.0, x, y, 0x5A4636);
    f.rect(x - 3.0, y + 3.0, 7.0, 2.0, 0x7A5E3A);
    f.rect(x - 2.0, y + 5.0, 5.0, 6.0, 0x9CF0D0);
    f.rect(x - 1.0, y + 6.0, 3.0, 4.0, 0xF2FFF8);
    f.rect(x - 3.0, y + 11.0, 7.0, 2.0, 0x7A5E3A);
}
/// The cook's pan, held by the end of its handle and seen from the side: `tip` is how far its bowl is up, in radians.
fn pan(f: &mut Px, (x, y): At2, side: f64, tip: f64) {
    let (s, c) = tip.sin_cos();
    f.line_by(x, y, x + side * 8.0 * c, y - 8.0 * s, 0x6B4526, 2.0);
    let (bx, by) = (x + side * 14.0 * c, y - 14.0 * s);
    f.oval(bx, by, 7.0, 2.6, 0x2E323E);
    f.oval(bx, by - 0.6, 5.6, 1.4, 0x767E92);
}
/// An arm in this one's colour, to a hand here.
fn hold(f: &mut Px, (cx, cy): At2, k: f64, (x, y): At2, c: C) {
    let s = if x < cx { -13.0 } else { 13.0 };
    f.line_by(cx + s * k, cy + 20.0 * k, x, y, dark(c, 0.45), 4.0);
    f.line_by(cx + s * k, cy + 19.0 * k, x, y - 1.0, light(c, 0.15), 2.0);
    f.disc(x, y, 2.2, FACE);
}
/// One of the company, with the middle of its eyes here. `bare`: with its hands free.
fn hero(x: &mut Px, f: &mut Px, at: At2, k: f64, who: Hero, (long, blown): (f64, f64), bare: bool) {
    match who {
        Archer => {
            quiver(x, at, k);
            bow(x, at, k);
        }
        Wanderer => pack(x, at, k),
        _ => {}
    }
    cloak(f, at, k, (who.hue(), who.trim()), long, blown);
    face(x, at, k, if who == Hooded { 0x1E1318 } else { FACE });
    match who {
        Hooded => hood(f, at, k, 0x5C7A5E),
        Wizard => {
            beard(f, at, k, 0xD5DBE6, 24.0, false);
            tall_hat(f, at, k);
        }
        Archer => hood(f, at, k, 0x4F9E62),
        Smith => {
            beard(f, at, k, 0xC8642C, 19.0, true);
            helm(f, at, k);
        }
        Wanderer => curls(f, at, k),
        Bard => {
            cap(f, at, k);
            if !bare {
                lute(f, (at.0 + 3.0 * k, at.1 + 24.0 * k), k);
                f.disc(at.0 - 6.0 * k, at.1 + 22.0 * k, 2.0, FACE);
            }
        }
        Scout => flying_cap(f, at, k),
        Healer => cowl(f, at, k),
        Cook => cook_hat(f, at, k),
    }
}
fn note(f: &mut Px, x: f64, y: f64, c: C) {
    f.rect(x, y, 1.0, 6.0, c);
    f.rect(x, y, 4.0, 1.0, c);
    f.rect(x + 4.0, y, 1.0, 5.0, c);
    f.disc(x - 1.0, y + 6.0, 1.5, c);
    f.disc(x + 3.0, y + 5.0, 1.5, c);
}

// ------------------------------------------------------------------------------- the country ---

/// Flames `h` high and `rad` to each side.
fn fire(x: &mut Px, (px, py): At2, rad: f64, h: f64, c: f64, seed: f64) {
    if h < 1.0 {
        return;
    }
    for j in upto(h) {
        let u = j / h;
        let w = rad * (1.0 - u).powf(0.75) * (1.0 + 0.22 * (j * 1.1 - c * 13.0 + seed).sin());
        let o = (j * 0.7 - c * 9.0 + seed * 2.0).sin() * u * rad * 0.5;
        x.rect(px - w + o, py - j, 2.0 * w + 1.0, 1.0, EMBER);
        if u < 0.72 {
            x.rect(px - w * 0.68 + o, py - j, 1.36 * w + 1.0, 1.0, AMBER);
        }
        if u < 0.45 {
            x.rect(px - w * 0.38 + o, py - j, 0.76 * w + 1.0, 1.0, YELLOW);
        }
    }
    for i in 0..4 {
        let i = i as f64;
        let q = (c * 1.1 + rnd(i + seed)).rem_euclid(1.0);
        x.dot(px + (rnd(i + seed + 3.0) - 0.5) * rad * 3.0 + 2.0 * (c * 5.0 + i).sin(), py - h * 0.6 - q * h * 1.1, if q < 0.6 { 0xFFC05A } else { 0xC8541E });
    }
}
fn lava(x: &mut Px, (px, py): At2, (w, h): At2, c: f64, seed: f64) {
    if w < 1.0 || h < 1.0 {
        return;
    }
    x.rect(px, py, w, h, EMBER);
    for i in upto(w * h / 16.0) {
        let l = 2.0 + rnd(i + 3.0) * 6.0;
        let (a, b) = ((rnd(i + seed) * w + c * (3.0 + 5.0 * rnd(i + 5.0))).rem_euclid(w), (rnd(i + seed + 70.0) * h).floor());
        x.rect(px + a, py + b, l.min(w - a), 1.0, [AMBER, YELLOW, 0xB8341E][i as usize % 3]);
    }
    for i in upto(w) {
        x.dot(px + i, py + if (i * 0.5 + c * 4.0).sin() > 0.4 { -1.0 } else { 0.0 }, YELLOW);
    }
}
/// A stream of fire down a mountain from here, `long` squares.
fn stream(x: &mut Px, (px, py): At2, long: f64, c: f64, (bend, lean): (f64, f64), thick: f64) {
    for j in upto(long) {
        let hot = (j + (-c * 11.0).floor() + 999.0).rem_euclid(5.0) == 0.0;
        x.rect(px + (j * 0.2 + bend).sin() * 3.0 + lean * j, py + j, thick + j * 0.03, 1.0, if hot { YELLOW } else { AMBER });
    }
}
fn mount(x: &mut Px, (px, py): At2, w: f64, foot: f64, c: C, snow: f64, seed: f64) {
    let (l, d) = (light(c, 0.17), dark(c, 0.24));
    for u in upto(foot - py) {
        let (y, s) = (py + u, w / (foot - py));
        let a = px - u * s * (1.0 + 0.12 * (u * 0.5 + seed).sin()) - rnd(y + seed) * 1.5;
        let b = px + u * s * (1.0 + 0.12 * (u * 0.43 + seed + 2.0).sin()) + rnd(y + seed + 9.0) * 1.5;
        let m = px + (u * 0.55 + seed).sin() * u * 0.16 + u * 0.1;
        let white = u < snow + 2.0 * (u + seed).sin();
        x.rect(a, y, m - a + 1.0, 1.0, if white { 0xEAF1FA } else { l });
        x.rect(m, y, b - m, 1.0, if white { 0xA9BBD6 } else { d });
        if !white && u < snow + 5.0 {
            x.rect(a + 1.0, y, (m - a) * 0.35, 1.0, 0xEAF1FA);
            x.rect(m + 1.0, y, (b - m) * 0.3, 1.0, 0xA9BBD6);
        }
        if u % 3.0 == 0.0 && b - a > 8.0 {
            x.rect(mix(a, m, rnd(y + seed + 3.0)), y, 3.0, 1.0, if white { PURE } else { light(l, 0.1) });
        }
    }
}
fn pine(x: &mut Px, px: f64, y: f64, h: f64, c: C) {
    for j in upto(h) {
        let w = (j % 4.0 + 1.0) * 0.5 + j * 0.28;
        x.rect(px - w, y - h + j, w, 1.0, light(c, 0.16));
        x.rect(px, y - h + j, w, 1.0, c);
    }
    x.rect(px - 1.0, y, 2.0, 2.0, 0x3A2A22);
}
/// Mountains that stay the same, moved down by `low`: kept as a picture for windows. For the chat box they're drawn afresh, as
/// their few strips are quicker than every square of so big a picture.
fn standing(x: &mut Px, w: &World, key: &str, low: f64, draw: impl Fn(&mut Px)) {
    if w.chat {
        x.with(|x| {
            x.shift(0.0, low);
            draw(x);
        });
    } else {
        x.stamp(&pic(&format!("{key} {}", w.n), w.w as i32 + 8, w.h as i32 + 8, (4.0, 4.0), draw), 0.0, low);
    }
}
/// Where number `i` of `n` things `apart` from each other is when the land has gone by this far. They come round again.
fn passing(i: f64, apart: f64, n: f64, gone: f64) -> f64 {
    (i * apart - gone).rem_euclid(n * apart) - apart
}

// ------------------------------------------------------------------------- the cursed ring ---

// Nobody dares keep it: it goes from one to the next, and the last one throws it in.
mod ring {
    use super::*;
    const END: f64 = 10.7;
    const K: f64 = 0.72;
    /// it comes out of the first one's cloak; the last one throws it; it hangs over the fire, falls, and is gone
    const OUT: f64 = 0.95;
    const THROW: f64 = 6.6;
    const HANGS: f64 = 7.2;
    const FALLS: f64 = 7.6;
    const GONE_IN: f64 = 8.0;
    /// it waits with the ring in the last one's hand
    const REST: f64 = 5.62;
    const GLINT: C = 0xFFC740;
    const PALE: C = 0xFFE9A0;
    const INK: C = 0x3C141A;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    pub const SCENE: Scene = Scene {
        name: "The Cursed Ring", cells, few: 1, many: 8, best: 4, len: 11.5, win: 9.55,
        gates: |n| waits(&halts(n)), rest: REST as f32, bar: (0.2, 6.1),
        label: "PASS IT ON", lab: GLINT, col: |_, _| 0xE8902A, num: WHITE,
        script: |t, n| quarters(t as f64, &halts(n)) as f32, view, draw: |p, a| show(p, a, &TALE), sound,
    };
    /// Whose turn it is, from the first to the last: with two rows it goes along the lower one and up to the top one.
    fn order(w: &World) -> Vec<usize> {
        let up = if w.two { top(w.n) } else { 0 };
        (up..w.n).rev().filter(|_| w.two).chain(0..if w.two { up } else { w.n }).collect()
    }
    /// How long it flies from one to the next: quicker when there are a lot of them.
    fn flight(n: usize) -> f64 {
        [0.46, 0.34, 0.28][n.saturating_sub(6).min(2)]
    }
    fn leaves(q: usize, n: usize) -> f64 {
        if q + 1 >= n { THROW } else { mix(2.3, 5.5, (q as f64 + 0.5) / (n - 1) as f64) }
    }
    fn comes(q: usize, n: usize) -> f64 {
        if q == 0 { 1.7 } else { leaves(q - 1, n) + flight(n) }
    }
    /// It waits before each throw, with the ring well held.
    fn halts(n: usize) -> Vec<f64> {
        let mut l = match n {
            1 => vec![3.2, 4.1, 5.2],
            2 => vec![2.4, 3.4],
            _ => (0..n - 1).map(|q| if q == 0 { (leaves(0, n) - 0.5).max(2.13) } else { (comes(q, n) + 0.04).max(leaves(q, n) - 0.4) }).collect(),
        };
        l.push(REST);
        l
    }
    fn big(w: &World) -> bool {
        w.chat || w.n > 1
    }
    fn crater(w: &World) -> At2 {
        match (w.chat, w.n) {
            (true, 1) => (w.w * 0.62, 58.0),
            (true, _) => (w.w * 0.5, 78.0),
            (_, 1) => (62.0, 66.0),
            (_, n) => ((top(n) - 1) as f64 * 80.0, 31.0),
        }
    }
    /// where it hangs before it falls
    fn over(w: &World) -> At2 {
        let (a, b) = crater(w);
        (a - if big(w) { 0.0 } else { 4.0 }, b - if w.chat { 29.0 } else if w.n == 1 { 48.0 } else { 20.0 })
    }
    fn home(w: &World, l: &[usize], q: usize) -> At2 {
        let c = w.cells[l[q]];
        (c.0 + if big(w) { if w.chat && w.n == 1 { 14.0 } else { 40.0 } } else { 20.0 }, c.1 + if big(w) { 47.0 } else { 34.0 })
    }
    /// The side it goes away on, and the one it comes from (1 is right).
    fn to_side(w: &World, l: &[usize], q: usize) -> f64 {
        let x = home(w, l, q).0;
        if q + 1 == w.n { if over(w).0 > x { 1.0 } else { -1.0 } } else if home(w, l, q + 1).0 > x { 1.0 } else { -1.0 }
    }
    fn from_side(w: &World, l: &[usize], q: usize) -> f64 {
        match q {
            0 if w.n == 1 => 1.0,
            0 => -to_side(w, l, 0),
            _ if home(w, l, q).0 == home(w, l, q - 1).0 => -1.0,
            _ => -to_side(w, l, q - 1),
        }
    }
    /// Where the ring is and how big, if there is one.
    fn ring_at(w: &World, l: &[usize], t: f64) -> Option<(f64, f64, f64)> {
        let n = w.n;
        if !(OUT..GONE_IN).contains(&t) {
            return None;
        }
        let large = if !w.chat { 6.0 } else if n == 1 { 8.0 } else { 10.0 };
        if t >= THROW {
            let (a, s) = (ring_at(w, l, THROW - 1e-4)?, over(w));
            if t < FALLS {
                let u = cl((t - THROW) / (HANGS - THROW));
                let (e, high) = (1.0 - (1.0 - u) * (1.0 - u), if w.chat { 14.0 } else if n == 1 { 6.0 } else { 4.0 });
                return Some((mix(a.0, s.0, e), mix(a.1, s.1, e) - high * (PI * e).sin() + if u >= 1.0 { ((t - HANGS) * 8.0).sin() } else { 0.0 }, mix(5.0, large, e)));
            }
            let (p, u) = (crater(w), (t - FALLS) / (GONE_IN - FALLS));
            return Some((mix(s.0, p.0, u), mix(s.1, p.1 - 4.0, u * u), mix(large, 4.0, u)));
        }
        let q = (1..n).take_while(|q| t >= comes(*q, n)).count();
        let ((cx, cy), from, side) = (home(w, l, q), from_side(w, l, q), to_side(w, l, q));
        let (a, go) = (comes(q, n), leaves(q, n));
        let (first, last) = ((cx + from * 21.0, cy - 4.0), (cx + side * 21.0, cy - 6.0));
        if t >= go {
            let (u, b, by) = ((t - go) / flight(n), home(w, l, q + 1), from_side(w, l, q + 1));
            let high = if cx == b.0 { 0.0 } else if w.chat { 24.0 } else { 15.0 };
            return Some((mix(last.0, b.0 + by * 21.0, u), mix(last.1, b.1 - 4.0, u) - high * (PI * u).sin(), 5.0));
        }
        if q == 0 && t < a {
            let u = ease((t - OUT) / (a - OUT));
            return Some((first.0 + if n == 1 { 7.0 } else { 0.0 }, mix(cy + 22.0, first.1, u), 5.0 * u + 0.5));
        }
        if q + 1 == n {
            // (drawn back, to throw it)
            let back = keys(t, &[(THROW - 0.95, 0.0), (THROW - 0.25, 1.0), (THROW, 0.0)]);
            let away = if n == 1 { 7.0 * (1.0 - ease((t - 2.7) / 0.6)) } else { 0.0 };
            let shy = if n == 1 { 1.5 * ((t - a) * 3.0).sin() * (1.0 - ease((t - 5.0) / 0.4)) } else { 0.0 };
            return Some((mix(last.0 + away, cx - side * if big(w) { 14.0 } else { 9.0 }, back), mix(mix(first.1, last.1, back), cy + 17.0, (back * PI / 2.0).sin()) + shy, 5.0));
        }
        let long = ((go - a) * 0.8).min(0.5);
        let u = ease((t - (go - long - 0.02)) / long);
        let hot = if u <= 0.0 { 1.5 * ((t - a) * 7.0).sin().abs() } else { 0.0 };
        Some((mix(first.0, last.0, u), mix(first.1, last.1, u) + if from == side { 9.0 } else { 21.0 } * (PI * u).sin() - hot, 5.0))
    }
    fn view(t: f32, n: usize) -> f32 {
        let w = World::windows(n);
        let l = order(&w);
        let x = ring_at(&w, &l, (t as f64).max(OUT)).map_or(crater(&w).0, |p| p.0);
        (x / 80.0 - 0.5).clamp(0.0, w.w / 80.0 - 1.0) as f32
    }
    fn stand(w: &World, l: &[usize], q: usize, t: f64) -> Stand {
        let (n, qf) = (w.n, q as f64);
        let (from, side, a, go) = (from_side(w, l, q), to_side(w, l, q), comes(q, n), leaves(q, n));
        let (mut x, mut y) = (if n > 1 { 40.0 } else if w.chat { 14.0 } else { 20.0 }, if big(w) { 47.0 } else { 34.0 } + 0.7 * (t * 2.3 + qf * 1.7).sin());
        if q > 0 {
            x += from * 2.5 * hill(t, a - 0.4, a + 0.2);
        }
        y += 2.0 * hill(t, a - 0.02, a + 0.3);
        x += 0.5 * (t * 34.0).sin() * near(t, a + 0.1, go - 0.2, 0.1) * if q > 0 { 1.0 } else { near(t, 3.4, 4.1, 0.2) };
        x += keys(t, &[(go - 0.35, 0.0), (go - 0.08, -2.5 * side), (go + 0.1, 3.0 * side), (go + 0.5, 0.0)]);
        if q + 1 == n {
            let back = near(t, THROW - 0.7, THROW - 0.15, 0.15);
            x -= 2.0 * side * back;
            y += 2.0 * back - 4.0 * hill(t, THROW - 0.08, THROW + 0.35);
        }
        if n == 1 {
            x += 2.0 * ((t - 4.2) * 17.0).sin() * near(t, 4.2, 4.75, 0.1);
        }
        x += (t * 41.0 + qf).sin() * 1.2 * jolt(t, GONE_IN, 1.0, 2.0);
        y += 2.0 * near(t, GONE_IN, GONE_IN + 0.5, 0.12);
        for j in [8.95, 9.6, 10.1] {
            y -= 4.0 * hill(t, j + qf * 0.07, j + 0.4 + qf * 0.07);
        }
        Stand { x, y, k: K, ..Stand::default() }
    }
    fn sound(b: &mut Beat, n: usize) {
        let mut s: Notes = vec![(950.0, 300.0, 700.0, 700.0, 0.1, Sine), (2000.0, 330.0, 330.0, 500.0, 0.07, Sine), (2000.0, 466.0, 466.0, 500.0, 0.05, Sine)];
        s.extend((0..6).map(|i| (1200.0 + i as f64 * 330.0, 880.0 + (i % 3) as f64 * 140.0, 740.0 + (i % 4) as f64 * 90.0, 260.0, 0.05, Sine)));
        for q in 0..n - 1 {
            let (a, land, up) = (leaves(q, n) * 1000.0, comes(q + 1, n) * 1000.0, q as f64 * 30.0);
            s.extend([(a, 500.0, 1300.0, 200.0, 0.12, Sine), (land, 300.0 + up, 200.0, 80.0, 0.14, Square), (land, 988.0, 1319.0, 160.0, 0.06, Sine)]);
        }
        if n == 1 {
            // (it's pushed away, looked at again, and the head is shaken)
            s.extend([(2700.0, 500.0, 300.0, 200.0, 0.1, Sine), (4200.0, 260.0, 230.0, 90.0, 0.1, Square), (4400.0, 250.0, 220.0, 90.0, 0.1, Square), (4600.0, 240.0, 200.0, 120.0, 0.1, Square)]);
        }
        s.extend((0..6).map(|i| (5850.0 + i as f64 * 100.0, 300.0 + i as f64 * 30.0, 320.0 + i as f64 * 30.0, 80.0, 0.06, Square)));
        s.extend([(6580.0, 400.0, 1800.0, 240.0, 0.22, Hiss), (7150.0, 988.0, 988.0, 80.0, 0.13, Square), (7230.0, 1319.0, 1319.0, 260.0, 0.13, Square), (7600.0, 1300.0, 400.0, 420.0, 0.12, Sine), (8000.0, 1100.0, 70.0, 900.0, 0.4, Hiss), (8000.0, 120.0, 36.0, 900.0, 0.34, Sine)]);
        s.extend((0..7).map(|i| (8250.0 + i as f64 * 130.0, 260.0, 80.0, 150.0, 0.14 - i as f64 * 0.014, Hiss)));
        s.extend(tune(8.9, &[330.0, 392.0, 494.0, 0.0, 587.0, 659.0], 0.1, 140.0, Sine));
        s.push((9450.0, 180.0, 90.0, 160.0, 0.12, Square));
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, on, l) = (n.t, on(n.t, END), order(w));
        let q = l.iter().position(|o| *o == i).unwrap_or(0);
        let (qf, (a, b)) = (q as f64, w.cells[i]);
        let mut s = stand(w, &l, q, t);
        let p = crater(w);
        let (rx, ry, _) = ring_at(w, &l, t.max(OUT)).unwrap_or((p.0, p.1 - 4.0, 0.0));
        // (up the mountain, once it's gone in)
        let up = if t > GONE_IN { near(t, GONE_IN, 9.3, 0.4) * 10.0 } else { 0.0 };
        let look = near(t, OUT - 0.1, END - 0.35, 0.3);
        s.look = (look * ((rx - a - s.x) * 0.2).clamp(-6.0, 6.0), look * ((ry - up - b - s.y) * 0.15).clamp(-7.0, 4.0));
        let mut e = s.eyes(on);
        let (come, go) = (comes(q, w.n), leaves(q, w.n));
        e.size *= mix(1.0, 1.08, on) * (1.0 + 0.14 * near(t, come - 0.35, come + 0.05, 0.15) * if q > 0 || w.n == 1 { 1.0 } else { 0.6 } + 0.12 * near(t, GONE_IN + 0.3, GONE_IN + 0.7, 0.15));
        // whoever has it long enough gets its gold in their eyes
        let spell = if q == 0 { Some((1.95, go - 0.45)) } else if q + 1 == w.n && w.n < 5 { Some((come + 0.15, THROW - 0.9)) } else { None };
        if let Some((from, to)) = spell.filter(|g| g.1 - g.0 > 0.35) {
            if t > from + 0.115 && t < to + 0.115 {
                e.col = Some((0xFFD24A, 1.0));
            }
            e.blink(t, from);
            e.blink(t, to);
        }
        if q + 1 == w.n {
            e.open *= 1.0 - 0.4 * near(t, THROW - 0.8, THROW, 0.15);
        }
        e.open *= 1.0 - 0.75 * near(t, GONE_IN + 0.02, GONE_IN + 0.2, 0.1);
        e.blink(t, 1.05 + qf * 0.21);
        e.blink(t, 7.05 + qf * 0.06);
        if q + 1 < w.n {
            e.joyful(t, go + 0.1, go + 0.75, 0.0);
        }
        e.joyful(t, 8.85 + qf * 0.07, END - 0.4, 0.0);
        e
    }
    /// One wide mountain and those behind it, with the crater full of fire.
    fn mountains(n: &Now, w: &World, x: &mut Px, (px, py): At2, half: f64, roar: f64) {
        let c = n.c;
        x.glow(px, py - 4.0, r(if w.chat { w.w * 0.42 } else if w.two { 70.0 } else { 46.0 } * (1.0 + 0.05 * (c * 3.0).sin() + 0.25 * roar)) as i32, AMBER, 0.85);
        standing(x, w, "road fire mountain", 0.0, |x| {
            for i in 0..(w.w / 46.0).ceil() as i32 + 1 {
                let i = i as f64;
                mount(x, (i * 46.0 + 8.0, if w.chat { w.h * 0.5 } else if w.two { 80.0 } else { 44.0 } + rnd(i + 2.0) * 10.0), 30.0, w.h + 4.0, 0x3A161C, 0.0, i);
            }
            mount(x, (px, py - 7.0), if w.chat { w.w * 0.62 } else if w.two { 120.0 } else if w.n == 2 { 66.0 } else { 84.0 }, w.h + 4.0, 0x5A2A30, 0.0, 3.0);
            for j in 0..9 {
                let up = 9.0 - j as f64;
                x.rect(px - half - 3.0, py - up, 2.0 * half + 6.0, 1.0, if up < 3.0 { 0x5A2A30 } else { blend(AMBER, 0xC24A24, up / 9.0) });
            }
            for i in -3..4 {
                x.oval(px + i as f64 * half * 0.33, py - 5.0, half * 0.3, 3.0, YELLOW);
            }
        });
        for (o, long) in [(-0.5, 0.5), (0.15, 0.8), (0.6, 0.4)] {
            stream(x, (px + o * half, py), (w.h - py) * long * (0.9 + 0.1 * (c * 2.0 + o * 9.0).sin()), c, (o * 9.0, o * 0.35), 2.0 + roar * 1.5);
        }
        for i in -1..2 {
            let i = i as f64;
            fire(x, (px + i * half * 0.6, py - 4.0), half * 0.45, if w.chat { 16.0 } else { 8.0 } - i.abs() * 3.0 + (c * 5.0 + i).sin() * 1.5 + 10.0 * roar, c, i + 2.0);
        }
        if w.chat {
            x.rect(-3.0, w.h - 14.0, w.w + 6.0, 18.0, 0x24121A);
            x.rect(-3.0, w.h - 14.0, w.w + 6.0, 1.0, 0x8A4A3C);
            return;
        }
        for (i, (a, b)) in w.cells.iter().enumerate() {
            x.rect(a - 2.0, b + 70.0, 84.0, 14.0, 0x24121A);
            x.rect(a - 2.0, b + 70.0, 84.0, 1.0, 0x8A4A3C);
            for j in 0..6 {
                x.rect(a + rnd((i * 7 + j) as f64) * 74.0, b + 73.0 + rnd((j + i) as f64) * 5.0, 5.0, 1.0, 0x43232A);
            }
        }
    }
    /// For one on its own: a ledge inside the mountain, over the lava.
    fn cavern(c: f64, x: &mut Px, roar: f64) {
        for (a, w, h) in [(0.0, 10.0, 60.0), (30.0, 9.0, 16.0), (44.0, 6.0, 24.0), (70.0, 10.0, 44.0)] {
            for j in upto(h + 3.0) {
                let j = j - 3.0;
                let q = w * (1.0 - j / h * 0.7);
                x.rect(a + (w - q) / 2.0, j, q, 1.0, 0x1C0C12);
                x.dot(a + (w - q) / 2.0 + q - 1.0, j, 0x5A1E1C);
            }
        }
        x.glow(56.0, 64.0, r(38.0 + 2.0 * (c * 3.0).sin() + 10.0 * roar) as i32, AMBER, 0.8);
        lava(x, (30.0, 63.0), (60.0, 20.0), c, 0.0);
        for (a, b) in [(47.0, 70.0), (70.0, 74.0)] {
            x.oval(a + 2.0 * (c + a).sin(), b, 4.0, 1.4, 0x5A1E1C);
        }
        x.rect(-3.0, 59.0, 41.0, 24.0, 0x2A161A);
        x.rect(-3.0, 59.0, 41.0, 2.0, 0x6E3A34);
        for j in 0..21 {
            let j = j as f64;
            x.rect(37.0 - j * 0.5, 59.0 + j, 2.0, 1.0, AMBER);
        }
        let v = 2.0 * (c * 2.0).sin() + 8.0 * roar;
        fire(x, (60.0, 66.0), 5.0, 12.0 + v, c, 2.0);
        fire(x, (50.0, 66.0), 3.0, 7.0 + v * 0.4, c, 4.0);
        fire(x, (72.0, 66.0), 4.0, 9.0 + v * 0.4, c, 6.0);
    }
    /// The mountain takes it, and roars; afterwards it blows smoke rings.
    fn erupts(t: f64, w: &World, x: &mut Px, (px, py): At2, z: f64) {
        let (u, b) = (t - GONE_IN, py - 5.0);
        let high = (b + 4.0).min(78.0 * z) * ease(u / 0.3) * (1.0 - ease((u - 1.1) / 0.8));
        for j in upto(high) {
            let q = (5.0 * z + (t * 20.0).sin()) * (1.0 + 0.2 * (j * 0.4 / z - t * 18.0).sin()) + (8.0 - j).max(0.0) * 0.8;
            for (k, c) in [(1.0, AMBER), (0.6, YELLOW), (0.25, PURE)] {
                x.rect(px - q * k, b - j, 2.0 * q * k, 1.0, c);
            }
        }
        for i in upto(34.0 * z) {
            let (q, a) = ((u * 0.8 + rnd(i)) % 1.0, rnd(i + 7.0) - 0.5);
            if u > q * 0.8 && u < 1.5 + rnd(i) * 0.7 {
                let s = if i % 4.0 != 0.0 { 1.0 } else { 2.0 } * z.min(1.6);
                x.rect(px + a * 100.0 * z * q, b - 95.0 * z * q * (0.5 + rnd(i + 3.0) * 0.6) + 92.0 * z * q * q, s, s, [YELLOW, AMBER, EMBER][i as usize % 3]);
            }
        }
        if u < 0.3 {
            x.glow(px, b, r((20.0 + 130.0 * u) * z.min(1.4)) as i32, CREAM, 1.1 - u * 3.2);
        }
        let v = (t - 9.4) / 1.3;
        if v > 0.0 && v < 1.0 {
            let (s, up) = (z.min(1.6), if !w.chat && w.n > 1 { 13.0 } else { 34.0 });
            x.ring_by(px, b - 6.0 - v * up, ((3.0 + 8.0 * v) * s, (2.0 + 3.0 * v) * s), if v > 0.75 { 0x8A6A78 } else { 0xD8C4CC }, if v > 0.6 { 1.0 } else { 2.0 });
        }
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], _: &[At2]) {
        let (t, c, many, l) = (n.t, n.c, w.n, order(w));
        let (here, (px, py), large) = (on(t, END), crater(w), big(w));
        let roar = jolt(t, GONE_IN, 1.0, 0.9);
        let z = if w.chat { if many == 1 { 1.5 } else { 2.2 } } else if w.two { 1.5 } else { 1.0 };
        let at = ring_at(w, &l, t);
        x.bands(w.w, 0.0, w.h, &skies(&[0x2A1016, 0x3C141A, 0x541A1C, 0x74241E, 0x9A3420, 0xC24A24], &[0x4A5AA0, 0x7E6CA8, 0xC07A9E, 0xF09880, 0xFFBE78, 0xFFE3A0], ease((t - 8.9) / 1.1) * 0.75));
        let shake = shaken(t, 0.5 * near(t, 5.7, 6.5, 0.3) + jolt(t, GONE_IN, 2.6, 2.4));
        x.with(|x| f.with(|f| {
            x.shift(shake.0, shake.1);
            f.shift(shake.0, shake.1);
            if large { mountains(n, w, x, (px, py), if w.chat { 14.0 } else if w.two { 12.0 } else { 8.0 }, roar) } else { cavern(c, x, roar) }
            // embers drift up
            for i in upto(w.w * w.h / 420.0) {
                x.dot((rnd(i) * w.w + 4.0 * (c + i).sin()).rem_euclid(w.w), (rnd(i + 90.0) * w.h - c * (6.0 + 9.0 * rnd(i + 4.0)) * (1.0 + roar)).rem_euclid(w.h), if i % 3.0 != 0.0 { AMBER } else { YELLOW });
            }
            if t > GONE_IN {
                erupts(t, w, x, (px, py), z);
            }
            // it whispers round the first one
            let first = comes(0, many);
            if let Some((rx, ry, _)) = at.filter(|_| t < first + if many == 1 { 2.4 } else { 0.6 }) {
                let g = near(t, OUT, first + if many == 1 { 2.0 } else { 0.3 }, 0.4);
                x.glow(rx, ry, r(6.0 + 16.0 * g) as i32, 0xE0962A, 0.35 + 0.4 * g);
                for i in 0..14 {
                    let i = i as f64;
                    let q = (c * 0.5 + i / 14.0).rem_euclid(1.0);
                    if q < g {
                        f.rect(rx + (q * 7.0 + i * 2.4).sin() * (9.0 + 4.0 * q), ry + 8.0 - q * 30.0, if q < 0.5 { 2.0 } else { 1.0 }, 1.0, if i % 2.0 != 0.0 { PALE } else { GLINT });
                    }
                }
            }
            for (q, i) in l.iter().enumerate() {
                let who = [Hooded, Wizard, Smith, Wanderer, Bard, Scout, Healer, Cook][(many - 1 - q).min(7)];
                let (u, v) = stand(w, &l, q, t).at(here);
                let me = (w.cells[*i].0 + u, w.cells[*i].1 + v);
                part(w, *i, x, f, |x, f| holder(n, w, &l, q, who, me, at, x, f));
            }
            // the way it came stays in the air as golden dust, until the mountain has it
            for (from, to, m) in (0..many - 1).map(|q| (leaves(q, many), comes(q + 1, many), 20)).chain([(THROW, HANGS, if w.chat { 32 } else { 24 })]) {
                for i in 0..=m {
                    let (i, a) = (i as f64, mix(from, to - 0.001, i as f64 / m as f64));
                    if t < a {
                        break;
                    }
                    if t - GONE_IN - rnd(i + from * 9.0) * 0.5 > 0.0 {
                        continue;
                    }
                    if let Some(p) = ring_at(w, &l, a) {
                        // (brighter and bigger than in the film, where it was hard to see)
                        let (s, y) = (if t > GONE_IN { 1.0 } else if t - a < 0.35 || i % 4.0 == 0.0 { 3.0 } else { 2.0 }, p.1 + (c * 3.0 + i).sin() * 0.8);
                        if t < GONE_IN {
                            f.rect(p.0 - 1.0, y - 1.0, s + 1.0, s + 1.0, 0x9A5A14);
                        }
                        f.rect(p.0 - 1.0, y - 1.0, s, s, if (c * 5.0 + i * 1.9).sin() > 0.75 { PURE } else if i % 2.0 != 0.0 { GLINT } else { PALE });
                    }
                }
            }
            if let Some(p) = at {
                gold(n, w, &l, p, f);
            }
            for q in 1..many {
                if let Some(p) = ring_at(w, &l, comes(q, many) + 0.001) {
                    f.burst(falling(n, comes(q, many)), comes(q, many), (p.0, p.1), 9, 22.0, &[PURE, GLINT], 0.4, 10.0, q as f64 - 1.0);
                }
            }
            f.burst(t, HANGS - 0.05, over(w), 18, 34.0 * z.min(1.5), &[PURE, GLINT], 0.5, 0.0, 5.0);
        }));
        if t > 9.3 {
            let (s, drop) = ("GOOD RIDDANCE", drop_in(t, 9.3, 3.0));
            match (w.chat, many) {
                (true, 1) => f.words(s, w.w / 2.0, 5.0, 2.0, CREAM, Some(INK), drop),
                (true, _) => f.words(s, w.w / 2.0, 8.0, 3.0 * vast(w).floor(), CREAM, Some(INK), drop),
                (_, 1) => f.words(s, 40.0, 4.0, 1.0, CREAM, Some(INK), drop),
                _ => f.words(s, seam(s, px, 2.0), 4.0, 2.0, CREAM, Some(INK), drop),
            }
            let place = if w.chat { (w.w / 2.0, if many == 1 { 19.0 } else { 13.0 + 15.0 * vast(w).floor() }) } else if many == 1 { (40.0, 67.0) } else { (seam(n.new(), px, 2.0), 17.0) };
            number(f, n, 9.3, place, 2.0 * vast(w).floor(), INK);
        }
    }
    /// One of them: how the hands reach for it, hold it and pass it on.
    #[allow(clippy::too_many_arguments)]
    fn holder(n: &Now, w: &World, l: &[usize], q: usize, who: Hero, (cx, cy): At2, at: Option<(f64, f64, f64)>, x: &mut Px, f: &mut Px) {
        let (t, many) = (n.t, w.n);
        let blown = r(3.0 * near(t, GONE_IN + 0.05, 8.8, 0.2)) * if cx < crater(w).0 { 1.0 } else { -1.0 };
        hero(x, f, (cx, cy), K, who, (if big(w) { 26.0 } else { 20.0 }, blown + if many == 1 { 5.0 } else { 0.0 }), true);
        let (side, from, a, go) = (to_side(w, l, q), from_side(w, l, q), comes(q, many), leaves(q, many));
        let has = at.filter(|_| t >= if q > 0 { a } else if many == 1 { 3.1 } else { a - 0.2 } && t < go);
        if let Some(p) = has {
            hold(f, (cx, cy), K, (p.0, p.1 + 6.0), who.hue());
        }
        for s in [-1.0, 1.0] {
            if has.is_some_and(|p| (if p.0 < cx { -1.0 } else { 1.0 }) == s) {
                continue;
            }
            let mut up: f64 = 0.0;
            if s == from && many > 1 {
                up = near(t, a - if q > 0 { 0.4 } else { 0.5 }, a + if q > 0 { 0.0 } else { -0.2 }, 0.2);
            }
            if many == 1 && s == 1.0 {
                up = up.max(near(t, 2.5, 3.1, 0.3));
            }
            if s == side && t >= go {
                up = up.max(near(t, go - 0.02, go + 0.2, 0.3));
            }
            let wave = near(t, 8.85, END - 0.1, 0.25);
            up = up.max(near(t, HANGS - 0.1, GONE_IN + 0.1, 0.25)).max(wave);
            if up >= 0.06 {
                let hand = (cx + s * (14.0 + 7.0 * up) + 1.5 * (t * 13.0 + s).sin() * wave, cy + mix(22.0, if s == side { -2.0 } else { 3.0 }, up) - 3.0 * wave * (t * 6.5 + s + q as f64).sin().abs());
                hold(f, (cx, cy), K, hand, who.hue());
            }
        }
    }
    /// The ring itself, turning over while it flies.
    fn gold(n: &Now, w: &World, l: &[usize], (rx, ry, rad): (f64, f64, f64), f: &mut Px) {
        let (t, c, many) = (n.t, n.c, w.n);
        let flies = t > THROW || (0..many - 1).any(|q| t > leaves(q, many) && t < comes(q + 1, many));
        for i in (1..14).filter(|_| flies) {
            let a = t - i as f64 * 0.016;
            if let Some(p) = ring_at(w, l, a).filter(|_| a > leaves(0, many)) {
                let s = 3.0 - i as f64 * 0.15;
                f.rect(p.0 - 1.0, p.1 - 1.0, s, s, if i % 2 != 0 { GLINT } else { PALE });
            }
        }
        f.glow(rx, ry, r(rad * 2.0 + 4.0 * cl((t - THROW) / 0.5) + (c * 8.0).sin()) as i32, GLINT, 0.6);
        let high = if flies { rad * (0.45 + 0.4 * (t * 10.0).cos().abs()) } else { rad * 0.85 };
        f.ring_by(rx, ry, (rad, high), 0x7A4A10, 3.0);
        f.ring_by(rx, ry, (rad - 0.3, high - 0.3), 0xF0B030, 2.0);
        for i in 0..10 {
            let a = 3.3 + i as f64 * 0.13;
            f.dot(rx + a.cos() * rad - 0.5, ry + a.sin() * high - 0.5, 0xFFF8D8);
        }
        let hangs = t > HANGS && t < FALLS;
        if (c * 5.0).sin() > 0.5 || hangs {
            f.spark(rx - rad * 0.7, ry - rad * 0.6, if hangs { 2.0 } else { 1.0 }, PURE);
        }
    }
}
pub use ring::{SCENE as RING, TALE as RING_TALE};

// ------------------------------------------------------------------------- hold the bridge ---

// The wizard holds the light, and the others set about the beast and the bridge.
mod bridge {
    use super::*;
    const END: f64 = 11.1;
    const K: f64 = 0.68;
    const STEPS: [f64; 3] = [1.1, 1.5, 1.95];
    const ROAR: f64 = 2.4;
    const FLAME: f64 = 2.95;
    /// all at once, and then the staff comes down
    const TOGETHER: f64 = 7.15;
    const SLAM: f64 = 7.65;
    const GOES: f64 = 8.0;
    /// it looks over the edge again
    const PEEK: (f64, f64) = (9.15, 10.0);
    /// it waits with the bow drawn, the hammer up and the light gathering
    const REST: f64 = 7.08;
    const INK: C = 0x140E1A;
    const STONE: [C; 2] = [0x6E7088, 0x44465C];
    const DUST: [C; 2] = [0x8A8CA4, 0x6E7088];
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    pub const SCENE: Scene = Scene {
        name: "Hold The Bridge", cells, few: 1, many: 8, best: 4, len: 11.9, win: 10.2,
        gates: |n| waits(&halts(n)), rest: REST as f32, bar: (0.2, 7.5),
        label: "HOLD ON", lab: STARLIGHT, col: |_, _| 0x6FA8E8, num: WHITE,
        script: |t, n| quarters(t as f64, &halts(n)) as f32,
        view: |_, n| if n > 1 { beast_x(&World::windows(n)) as f32 / 80.0 - 0.5 } else { 0.0 },
        draw: |p, a| show(p, a, &TALE), sound,
    };
    fn wizard(w: &World) -> usize {
        usize::from(!w.chat && w.n > 2 && w.n != 5)
    }
    fn role(i: usize, w: &World) -> Hero {
        let s = wizard(w);
        ALL[if i == s { 0 } else if i < s { i + 1 } else { i }]
    }
    fn beast_x(w: &World) -> f64 {
        match (w.chat, w.n) {
            (true, n) => w.w * if n == 1 { 0.68 } else { 0.5 },
            (_, 1) => 57.0,
            (_, 2 | 5) => 80.0,
            _ => 160.0,
        }
    }
    fn beast_y(w: &World) -> f64 {
        if w.chat { if w.n == 1 { 46.0 } else { 84.0 * vast(w) } } else if w.two { 46.0 } else if w.n == 1 { 25.0 } else { 27.0 }
    }
    fn beast_size(w: &World) -> f64 {
        if w.chat { if w.n == 1 { 1.5 } else { 2.5 * vast(w) } } else if w.two { 2.0 } else { 1.0 }
    }
    fn floor(w: &World) -> f64 {
        if w.two { 142.0 } else if w.chat { w.h - 20.0 } else { 62.0 }
    }
    fn home_x(i: usize, w: &World) -> f64 {
        if w.n == 1 { if w.chat { 14.0 } else { 19.0 } } else if !w.chat && i == wizard(w) { 32.0 } else { 40.0 }
    }
    /// The side the beast is on for this one (1 is right).
    fn toward(i: usize, w: &World) -> f64 {
        if beast_x(w) >= w.cells[i].0 + home_x(i, w) { 1.0 } else { -1.0 }
    }
    /// When this one does what it does: in turn, and then all at once. More than six go by twos.
    fn acts(i: usize, w: &World) -> Vec<f64> {
        let (s, m) = (wizard(w), w.n - 1);
        if i == s {
            return if m == 0 { vec![5.0, 6.2] } else { vec![] };
        }
        let q = if i < s { i } else { i - 1 };
        match m {
            1 => vec![4.2, 5.25, 6.2, TOGETHER],
            2 => vec![4.1 + q as f64 * 0.75, 5.6 + q as f64 * 0.75, TOGETHER],
            3..=5 => vec![spread(q, m, 4.0, 6.2, 0.0), TOGETHER],
            _ => vec![by_twos(q, m, 4.0, 6.2), TOGETHER],
        }
    }
    /// It waits before the roar, and then before whatever is thrown when nothing else is in the air.
    fn halts(n: usize) -> Vec<f64> {
        let w = World::windows(n);
        let mut l: Vec<f64> = (0..n).flat_map(|i| acts(i, &w)).filter(|a| *a < REST - 0.3).collect();
        l.sort_by(f64::total_cmp);
        let mut to = vec![2.36];
        for a in l {
            if a - to[to.len() - 1] > 0.75 {
                to.push(a - if n < 4 { 0.26 } else { 0.16 });
            }
        }
        to.push(REST);
        to
    }
    /// How long what it sends takes to get there.
    fn reach(who: Hero) -> f64 {
        match who {
            Archer => 0.34,
            Smith => 0.02,
            Wanderer => 0.5,
            Bard => 0.6,
            Scout => 0.4,
            Healer => 0.2,
            Cook => 0.35,
            _ => 0.3,
        }
    }
    /// The middle of its face, and how big it is.
    fn beast(w: &World, t: f64) -> (f64, f64, f64) {
        let (s, off) = (beast_size(w), w.h + 24.0 * beast_size(w));
        if t > PEEK.0 - 0.02 {
            let s = s.min(1.5);
            let (off, up) = (w.h + 24.0 * s, floor(w) - 4.0 * s);
            let x = if w.chat && w.n > 1 { 80.0 } else { beast_x(w) };
            return (x + 1.5 * (t * 5.0).sin() * near(t, PEEK.0 + 0.3, PEEK.1, 0.1), keys(t, &[(PEEK.0, off), (PEEK.0 + 0.4, up), (PEEK.1, up), (PEEK.1 + 0.35, off)]), s);
        }
        let mut x = beast_x(w);
        let mut y = keys(t, &[(1.45, off), (2.35, beast_y(w))]) + 1.2 * s * (t * 3.0).sin() * ease((t - 2.3) / 0.3) - 2.0 * s * near(t, ROAR, ROAR + 0.4, 0.12);
        for i in 0..w.n {
            for a in acts(i, w) {
                let u = t - a - reach(role(i, w));
                if u > 0.0 {
                    x += if w.cells[i].0 + home_x(i, w) < beast_x(w) { 3.2 } else { -3.2 } * s * ((u / 0.12).min(1.0) * PI / 2.0).sin() * (-5.0 * u).exp();
                    y += s * (u * 22.0).sin() * (-6.0 * u).exp() * (u * 10.0).min(1.0);
                }
            }
        }
        y += 3.0 * s * near(t, 7.3, 8.0, 0.3);
        if t > GOES {
            let u = t - GOES;
            y += 8.0 * s * ease(u / 0.35) + if u > 0.4 { 230.0 * s * (u - 0.4) * (u - 0.4) } else { 0.0 };
            x += if u < 0.7 { 3.0 * s * (u * 20.0).sin() } else { 0.0 };
        }
        (x, y.min(off), s)
    }
    fn stand(i: usize, w: &World, t: f64) -> Stand {
        let (who, q, fi) = (role(i, w), toward(i, w), i as f64);
        let (mut x, mut y) = (home_x(i, w), 43.0 + 0.6 * (t * 2.4 + fi).sin());
        for a in STEPS {
            y -= 2.0 * hill(t, a, a + 0.28);
        }
        x -= q * 3.0 * near(t, ROAR + 0.05, 2.9, 0.2);
        if who == Wizard {
            x -= q * 2.5 * near(t, FLAME, 3.7, 0.15);
            y -= keys(t, &[(6.6, 0.0), (7.35, 2.0), (7.5, 2.5), (SLAM, -2.0), (8.1, 0.0)]);
        }
        for a in acts(i, w) {
            if matches!(who, Wizard | Archer | Smith | Wanderer | Cook) {
                x += q * keys(t, &[(a - 0.5, 0.0), (a - 0.12, -2.0), (a + 0.03, 3.0), (a + 0.4, 0.0)]);
            }
            match who {
                Wizard | Smith => y -= keys(t, &[(a - 0.45, 0.0), (a - 0.12, 3.0), (a, -1.5), (a + 0.35, 0.0)]),
                Bard => y -= 2.0 * ((t - a) * 9.0).sin().abs() * near(t, a - 0.4, a + 0.6, 0.15),
                Scout => x += q * keys(t, &[(a + 0.35, 0.0), (a + 0.6, -3.5), (a + 0.75, -2.5), (a + 0.95, -3.5), (a + 1.1, 0.0)]),
                Healer => y -= 2.5 * near(t, a - 0.4, a + 0.4, 0.2),
                _ => {}
            }
        }
        y += jolt(t, SLAM, 1.5, 7.0) * ((t - SLAM) * 20.0).clamp(0.0, 1.0);
        for j in [8.75, 10.35] {
            y -= 4.0 * hill(t, j + fi * 0.07, j + 0.42 + fi * 0.07);
        }
        Stand { x, y, k: K, ..Stand::default() }
    }
    fn sound(b: &mut Beat, n: usize) {
        let (w, mut s): (World, Notes) = (World::windows(n), vec![]);
        for (i, a) in STEPS.iter().enumerate() {
            let i = i as f64 * 0.04;
            s.extend([(a * 1000.0, 90.0, 40.0, 300.0, 0.24 + i, Sine), (a * 1000.0, 200.0, 70.0, 200.0, 0.13 + i, Hiss)]);
        }
        s.extend([(2380.0, 180.0, 60.0, 700.0, 0.24, Square), (2400.0, 500.0, 120.0, 700.0, 0.22, Hiss), (2950.0, 520.0, 700.0, 850.0, 0.08, Sine), (3800.0, 1047.0, 1568.0, 240.0, 0.1, Sine)]);
        s.extend((0..7).map(|i| i as f64).map(|i| (2950.0 + i * 110.0, 900.0 - i * 20.0, 500.0, 130.0, 0.16, Hiss)));
        for i in 0..n {
            let (who, l) = (role(i, &w), acts(i, &w));
            for a in l.into_iter().filter(|a| *a < TOGETHER) {
                let (ms, hit) = (a * 1000.0, (a + reach(who)) * 1000.0);
                match who {
                    Bard => s.extend(tune(a - 0.3, &[587.0, 740.0, 880.0, 740.0], 0.09, 110.0, Square)),
                    Scout => s.extend([(ms - 500.0, 300.0, 700.0, 450.0, 0.08, Hiss), (ms, 700.0, 1500.0, 200.0, 0.13, Hiss)]),
                    Healer => s.extend([(ms - 100.0, 660.0, 1320.0, 400.0, 0.1, Sine), (ms, 990.0, 1980.0, 300.0, 0.06, Sine)]),
                    Smith => s.extend([(ms, 1500.0, 1400.0, 110.0, 0.18, Square), (ms, 700.0, 100.0, 200.0, 0.22, Hiss)]),
                    Cook => s.extend([(ms, 700.0, 1500.0, 300.0, 0.13, Hiss), (hit, 620.0, 590.0, 260.0, 0.16, Square)]),
                    _ => s.push((ms, 900.0 + (i % 5) as f64 * 100.0, 2000.0, 160.0, 0.13, Hiss)),
                }
                s.extend([(hit, 260.0, 120.0, 160.0, 0.2, Sine), (hit + 20.0, 300.0, 120.0, 300.0, 0.1, Square)]);
            }
        }
        s.extend((0..7).map(|i| (6650.0 + i as f64 * 125.0, 360.0 * 1.13f64.powi(i), 390.0 * 1.13f64.powi(i), 120.0, 0.1, Sine)));
        s.extend([(7150.0, 700.0, 1800.0, 200.0, 0.16, Hiss), (7650.0, 1600.0, 60.0, 900.0, 0.38, Hiss), (7650.0, 130.0, 38.0, 900.0, 0.34, Sine), (8300.0, 420.0, 80.0, 800.0, 0.15, Square)]);
        s.extend((0..6).map(|i| (7850.0 + i as f64 * 110.0, 500.0, 120.0, 110.0, 0.18, Hiss)));
        s.extend([(9200.0, 300.0, 150.0, 110.0, 0.14, Hiss), (9550.0, 520.0, 620.0, 130.0, 0.12, Square), (9720.0, 620.0, 480.0, 180.0, 0.12, Square), (10020.0, 700.0, 150.0, 420.0, 0.1, Sine)]);
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, who, (a, b), fi) = (n.t, role(i, w), w.cells[i], i as f64);
        let (bx, by, _) = beast(w, t);
        let look = near(t, 1.0, END - 0.4, 0.3);
        let to = if t < PEEK.0 { beast_x(w) } else { mix(beast_x(w), bx, near(t, PEEK.0, PEEK.1 + 0.2, 0.2)) };
        let mut s = stand(i, w, t);
        s.look = (look * ((to - a - s.x) * 0.2).clamp(-8.0, 8.0), look * ((by.min(w.h) - b - s.y) * 0.12).clamp(-6.0, 5.0));
        let mut e = s.eyes(on(t, END));
        e.size *= 1.0 + 0.14 * near(t, ROAR, 2.85, 0.12) + 0.12 * near(t, PEEK.0 + 0.2, 9.7, 0.12);
        let grim = near(t, 2.2, 8.2, 0.3);
        e.open *= 1.0 - match who { Wizard => 0.25, Smith => 0.4, _ => 0.0 } * grim;
        e.open *= 1.0 - 0.45 * near(t, FLAME, 3.7, 0.12) * if who == Wizard { 1.0 } else { 0.3 };
        e.open *= 1.0 - 0.7 * near(t, SLAM, SLAM + 0.2, 0.08);
        if who == Bard {
            for a in acts(i, w) {
                e.joyful(t, a - 0.4, (a + 0.5).min(SLAM - 0.5), 0.0);
            }
        }
        e.blink(t, 1.25 + fi * 0.13);
        // (seven or eight of them may be waiting then)
        if w.n < 7 {
            e.blink(t, 3.95 + fi * 0.07);
        }
        e.blink(t, 8.5 + fi * 0.05);
        e.joyful(t, 8.7 + fi * 0.07, 9.05, 0.0);
        e.joyful(t, 10.2 + fi * 0.06, END - 0.4, 0.0);
        e
    }
    /// All horns and wings, with cracks of fire in it: angry, or only sorry to go.
    fn beast_pic(angry: bool) -> std::rc::Rc<Pic> {
        pic(&format!("road beast {angry}"), 100, 110, (50.0, 40.0), |x| {
            for q in [-1.0, 1.0] {
                for i in 0..17 {
                    let n = i as f64;
                    x.line_by(q * 10.0, 10.0, q * (14.0 + n * 1.1), -20.0 + n * 2.2 + (i % 4) as f64 * 2.0, if i % 4 != 0 { 0x3A1014 } else { 0x5E1A18 }, 2.0);
                }
            }
            x.plate(0.0, 0.0, &[(-8.0, 4.0), (8.0, 4.0), (19.0, 10.0), (22.0, 24.0), (17.0, 66.0), (-17.0, 66.0), (-22.0, 24.0), (-19.0, 10.0)], &[0x12060A, 0x260C10, 0x3A1216, 0x5A1C1A, 0xC24A24]);
            let cracks: [&[At2]; 5] = [&[(-10.0, 14.0), (-4.0, 20.0), (-7.0, 28.0), (0.0, 34.0), (-3.0, 46.0)], &[(10.0, 13.0), (5.0, 21.0), (9.0, 29.0), (3.0, 36.0)], &[(-14.0, 24.0), (-10.0, 34.0), (-12.0, 46.0)], &[(14.0, 26.0), (12.0, 36.0), (14.0, 50.0)], &[(0.0, 14.0), (1.0, 24.0)]];
            for p in cracks.iter().flat_map(|l| l.windows(2)) {
                x.line(p[0].0, p[0].1, p[1].0, p[1].1, 0xFFB03A);
            }
            x.plate(0.0, 0.0, &[(-9.0, -9.0), (-4.0, -12.0), (4.0, -12.0), (9.0, -9.0), (10.0, 0.0), (6.0, 9.0), (-6.0, 9.0), (-10.0, 0.0)], &[0x12060A, 0x260C10, 0x451518, 0x6A2420, EMBER]);
            for q in [-1.0, 1.0] {
                for i in 0..=14 {
                    let a = i as f64 / 14.0;
                    x.disc(q * (8.0 + 9.0 * (a * 2.3).sin()), -8.0 - 13.0 * a, 2.6 * (1.0 - a) + 0.6, if i % 4 == 3 { 0x6E5A4A } else { 0xC9B49A });
                }
                if angry {
                    x.line_by(q * 7.0, -6.0, q * 2.0, -2.5, 0xFFF1B8, 2.0);
                    x.line(q * 7.0, -7.5, q, -4.5, 0x1A080A);
                } else {
                    x.disc(q * 4.5, -3.0, 2.6, 0xFFF1B8);
                    x.dot(q * 4.5, -3.0, 0x1A080A);
                }
            }
        })
    }
    fn claw(f: &mut Px, (x, y): At2, (a, b): At2) {
        f.line_by(x, y, a, b, 0x260C10, 6.0);
        f.line_by(x, y - 1.0, a, b - 1.0, 0x5A1C1A, 3.0);
        f.disc(a, b, 4.0, 0x3A1216);
        for i in -1..2 {
            let i = i as f64;
            f.line(a + i * 3.0, b, a + i * 4.0 - 3.0, b + if b < y { -6.0 } else { 5.0 }, 0xF1E6D0);
        }
    }
    fn draw_beast(n: &Now, w: &World, x: &mut Px, (px, py, s): (f64, f64, f64)) {
        let (t, c) = (n.t, n.c);
        x.glow(px, py + 4.0 * s, r(36.0 * s) as i32, 0xFF7A2A, 0.75);
        let mouth = if t > PEEK.0 - 0.1 { 0.3 } else if t < GOES { keys(t, &[(2.25, 0.0), (ROAR, 1.5), (2.85, 1.4), (3.7, 1.2), (3.9, 0.4), (7.0, 0.5), (7.15, 1.0)]) } else { 1.3 };
        for i in 0..9 {
            let n = i as f64;
            fire(x, (px + (-14.0 + n * 3.5) * s, py + (4.0 - 6.0 * (n / 8.0 * PI).sin()) * s), 3.0 * s, (10.0 + 4.0 * (i % 2) as f64) * s, c, n);
        }
        let p = beast_pic(t < GOES);
        x.with(|x| {
            // (a hair over: a square right between two of the picture's is the first one)
            x.shift(r(px - 50.0 * s) + 1e-6, r(py - 40.0 * s) + 1e-6);
            x.scale(s, s);
            x.show(&p.px, 0.0, 0.0);
        });
        let m = (3.0 + 4.0 * mouth) * s;
        x.rect(px - 5.0 * s, py + 3.0 * s, 10.0 * s, m, 0xFFC740);
        x.rect(px - 4.0 * s, py + 4.0 * s, 8.0 * s, m - 2.0 * s, EMBER);
        for i in 0..4 {
            x.rect(px + (-5.0 + i as f64 * 3.0) * s, py + 3.0 * s, s, 2.0 * s, 0xF1E6D0);
        }
        // pie on its face
        for a in (0..w.n).filter(|i| role(*i, w) == Wanderer).flat_map(|i| acts(i, w)) {
            let u = t - a - 0.5;
            if u > 0.0 && u < 1.2 && t < PEEK.0 {
                for j in 0..6 {
                    let j = j as f64;
                    x.disc(px + (rnd(j + 3.0) - 0.5) * 11.0 * s, py + (3.0 + (rnd(j + 9.0) - 0.5) * 7.0 + u * u * 7.0 * rnd(j + 1.0)) * s, (1.2 + rnd(j) * 1.4) * s * (1.0 - u * 0.5), if j % 2.0 != 0.0 { 0xFFF1D0 } else { 0xE8B060 });
                }
            }
        }
        if t > GOES && t < PEEK.0 - 0.1 {
            let v = ((t - GOES) * 24.0).sin() * 4.0 * s;
            claw(x, (px - 15.0 * s, py + 14.0 * s), (px - 20.0 * s + v, py - 8.0 * s));
            claw(x, (px + 15.0 * s, py + 14.0 * s), (px + 20.0 * s - v, py - 9.0 * s));
        }
    }
    /// The bridge, one for each row, and the crack in the lowest.
    fn bridges(t: f64, w: &World, x: &mut Px, f: &mut Px) {
        let (low, mid, cracked) = (floor(w), beast_x(w), ease((t - 7.0) / 0.55));
        let floors: &[f64] = if w.two { &[62.0, 142.0] } else { &[low] };
        for (k, fy) in floors.iter().enumerate() {
            let (long, deep) = (wide(w, k), w.h - fy);
            let p = pic(&format!("road bridge {long} {deep}"), long as i32 + 8, deep as i32 + 4, (4.0, 0.0), |x| {
                for a in -4..long as i32 + 4 {
                    let q = ((a + 40) % 40) as f64 / 20.0 - 1.0;
                    x.rect(a as f64, 5.0, 1.0, (deep + 4.0).min(6.0 + 9.0 * q * q), if a % 5 != 0 { 0x3E4056 } else { 0x2A2B3E });
                }
                for a in upto((long + 16.0) / 8.0).map(|a| a * 8.0 - 8.0) {
                    x.rect(a, 0.0, 8.0, 6.0, 0x6E7088);
                    x.rect(a, 0.0, 8.0, 1.0, 0xB4B6CC);
                    x.rect(a, 5.0, 8.0, 1.0, 0x33344A);
                    x.rect(a, 1.0, 1.0, 5.0, 0x44465C);
                }
            });
            x.stamp(&p, 0.0, *fy);
        }
        if cracked > 0.0 {
            let z = beast_size(w).min(1.6);
            for p in [(-22.0f64, 1.0), (-15.0, 5.0), (-9.0, 2.0), (-2.0, 7.0), (6.0, 3.0), (13.0, 6.0), (22.0, 1.0)].windows(2) {
                if p[0].0.abs().max(p[1].0.abs()) / 22.0 <= cracked + 0.05 {
                    x.line(mid + p[0].0 * z, low + p[0].1, mid + p[1].0 * z, low + p[1].1, if t < 9.0 { STARLIGHT } else { 0x6A7C9C });
                }
            }
        }
        for i in 0..16 {
            let n = i as f64;
            let u = t - if i < 4 { 7.2 } else { SLAM } - rnd(n + 2.0) * 0.35;
            let y = low + 7.0 + rnd(n + 4.0) * 4.0 + 90.0 * u * u;
            if u > 0.0 && y < w.h + 4.0 {
                f.rect(mid - 22.0 + rnd(n) * 44.0 + (rnd(n + 7.0) - 0.5) * 20.0 * u, y, 3.0 + (i % 2) as f64, 3.0, STONE[usize::from(i % 3 == 0)]);
            }
        }
        f.steam(t, SLAM, (mid - 8.0, low + 4.0), (-16.0, -9.0), 0.9, 10, DUST, 4.0);
        f.steam(t, SLAM, (mid + 8.0, low + 4.0), (16.0, -9.0), 0.9, 10, DUST, 8.0);
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], _: &[At2]) {
        let (t, here) = (n.t, on(n.t, END));
        let (mid, big) = (beast_x(w), beast_size(w));
        let b = beast(w, t);
        let hot = near(t, 1.3, 8.5, 0.8);
        let sky = skies(&[0x0C0A16, 0x120E1C, 0x17141F, 0x1E1824, 0x26202C, 0x302834], &[0x0E0A16, 0x180F1E, 0x241420, 0x381A22, 0x582220, 0x7E301E], hot);
        x.bands(w.w, 0.0, w.h, &skies(&sky, &[0x1A2038, 0x26304E, 0x354468, 0x4A5C82, 0x64789A, 0x8294B0], ease((t - 8.6) / 1.2) * 0.7));
        let shake = shaken(t, jolt(t, STEPS[0], 1.2, 9.0) + jolt(t, STEPS[1], 1.5, 9.0) + jolt(t, STEPS[2], 1.8, 9.0) + jolt(t, SLAM, 3.0, 3.4) + 1.1 * near(t, ROAR, 2.85, 0.15));
        x.with(|x| f.with(|f| {
            x.shift(shake.0, shake.1);
            f.shift(shake.0, shake.1);
            for a in upto((w.w + 6.0) / 40.0).map(|a| a * 40.0 - 6.0) {
                x.rect(a, -3.0, 8.0, w.h + 6.0, 0x1C1622);
                x.rect(a, -3.0, 1.0, w.h + 6.0, 0x3E3040);
                x.rect(a + 6.0, -3.0, 2.0, w.h + 6.0, 0x120E18);
                for j in upto((w.h - 8.0) / 50.0) {
                    x.rect(a - 2.0, 8.0 + j * 50.0, 12.0, 3.0, 0x2A2230);
                }
            }
            x.glow(mid, w.h + 6.0, r(40.0 * big * (0.45 + 0.55 * hot)) as i32, 0xFF7A2A, 0.8);
            for (i, a) in [STEPS[0], STEPS[1], STEPS[2], ROAR, SLAM].into_iter().enumerate() {
                let u = t - a;
                for j in upto(w.w / 10.0).filter(|_| u > 0.0 && u < 1.1) {
                    x.rect(rnd(j + i as f64 * 9.0) * w.w, rnd(j) * 8.0 + 80.0 * u * u, 1.0, 2.0, 0x8A7E90);
                }
            }
            if b.1 < w.h + 22.0 * b.2 && t > 1.4 {
                draw_beast(n, w, x, b);
            }
            bridges(t, w, x, f);
            // it comes back, only to say goodbye
            if t > PEEK.0 + 0.15 && t < PEEK.1 + 0.25 {
                let (g, wave) = (ease((t - PEEK.0 - 0.2) / 0.15) * (1.0 - ease((t - PEEK.1) / 0.2)), near(t, 9.6, PEEK.1 - 0.05, 0.08));
                let (low, s) = (floor(w), b.2);
                for q in [-1.0, 1.0] {
                    let up = if q > 0.0 { wave } else { 0.0 };
                    let (hx, hy) = (b.0 + q * 17.0 * s + 2.0 * s * (t * 22.0).sin() * up, low + mix(9.0, 0.0, g) - 9.0 * s * up);
                    if up > 0.05 {
                        x.line_by(b.0 + 15.0 * s, low, hx, hy, 0x5A1C1A, 4.0);
                    }
                    x.disc(hx, hy, 4.0 * s, 0xC24A24);
                    x.disc(hx, hy + 0.8, 3.2 * s, 0x6A2420);
                    for i in -1..2 {
                        x.rect(hx + i as f64 * 2.6 * s, hy + if up > 0.3 { -5.0 * s } else { 1.0 }, s, 3.0 * s, 0xF1E6D0);
                    }
                }
            }
            for i in 0..w.n {
                let (u, v) = stand(i, w, t).at(here);
                let me = (w.cells[i].0 + u, w.cells[i].1 + v);
                let l = acts(i, w);
                let light = (role(i, w) == Wizard).then(|| starlight(n, w, i, me, &l, b, x));
                part(w, i, x, f, |x, f| fighter(n, w, i, me, &l, light, x, f));
                sent(n, w, i, me, &l, light, b, x, f);
            }
        }));
        let edge = Some(INK);
        if w.chat && t > 2.6 && t < 8.4 {
            let drop = drop_in(t, 2.6, 3.0);
            let up = 60.0 * vast(w) * ease((t - 8.0) / 0.35);
            f.words("HOLD ON!", w.w / 2.0, if w.n == 1 { 4.0 } else { 7.0 }, if w.n == 1 { 1.0 } else { 3.0 * vast(w).floor() }, STARLIGHT, edge, |i| drop(i) - up);
        }
        if t > 10.2 {
            let (s, drop) = ("MIND THE GAP", drop_in(t, 10.2, 3.0));
            match (w.chat, w.n) {
                (true, 1) => f.words(s, w.w / 2.0, 5.0, 2.0, CREAM, edge, drop),
                (true, _) => f.words(s, w.w / 2.0, 8.0, 3.0 * vast(w).floor(), CREAM, edge, drop),
                (_, 1) => f.words(s, 52.0, 4.0, 1.0, CREAM, edge, drop),
                _ => f.words(s, seam(s, mid, 2.0), 3.0, 2.0, CREAM, edge, drop),
            }
            let place = if w.chat { (w.w / 2.0, if w.n == 1 { 19.0 } else { 13.0 + 15.0 * vast(w).floor() }) } else if w.n == 1 { (40.0, 67.0) } else { (seam(n.new(), mid, 2.0), 16.0) };
            number(f, n, 10.2, place, 2.0 * vast(w).floor(), INK);
        }
    }
    /// The light at the top of the staff, and the beast's fire splitting on it. Where it is, how far the staff is up, and how
    /// bright it is.
    fn starlight(n: &Now, w: &World, i: usize, (cx, cy): At2, l: &[f64], (bx, by, s): (f64, f64, f64), x: &mut Px) -> (f64, f64, f64, f64) {
        let (t, c, q) = (n.t, n.c, toward(i, w));
        let wider = if w.chat { 1.5 } else { 1.0 };
        let sum = |k: &dyn Fn(f64) -> f64| l.iter().map(|a| k(*a)).sum::<f64>();
        let up = keys(t, &[(2.6, 0.0), (2.9, 4.0), (3.8, 4.0), (4.1, 0.0), (6.7, 0.0), (7.4, if w.chat { 7.0 } else { 2.0 }), (SLAM, -2.0), (8.2, 0.0)]) + sum(&|a| keys(t, &[(a - 0.45, 0.0), (a - 0.1, 5.0), (a, -1.0), (a + 0.3, 0.0)]));
        let lean = sum(&|a| keys(t, &[(a - 0.3, 0.0), (a - 0.1, -2.0), (a + 0.02, 5.0), (a + 0.4, 0.0)]));
        let (ax, ay) = (cx + q * (17.0 + lean), cy - 31.0 - up);
        let bright = keys(t, &[(0.8, 0.25), (2.5, 0.3), (2.95, 1.0), (3.7, 1.0), (4.2, 0.55), (6.6, 0.6), (7.15, 1.0), (7.5, 1.25), (SLAM, 1.45), (8.3, 0.5), (9.0, 0.3)]) + sum(&|a| keys(t, &[(a - 0.5, 0.0), (a, 0.4), (a + 0.3, 0.0)]));
        x.glow(ax, ay, r(if w.chat { 34.0 } else { 24.0 } * (0.3 + 0.75 * bright).min(1.35)) as i32, STARLIGHT, 0.85);
        for j in (0..16).filter(|_| bright > 0.45) {
            let n = j as f64;
            let (sin, cos) = (n / 16.0 * TAU + 0.2 + c * 0.5).sin_cos();
            let long = (if j % 2 != 0 { 12.0 } else { 18.0 } * bright + (c * 20.0 + n).sin() * 1.2) * wider;
            if long > 7.0 {
                x.line(ax + cos * 6.0, ay + sin * 6.0, ax + cos * long, ay + sin * long, PURE);
            }
        }
        if t > 6.4 && t < SLAM {
            for j in 0..16 {
                let far = (1.0 - (c * 1.2 + rnd(j as f64)).rem_euclid(1.0)) * 34.0 * wider;
                let (sin, cos) = (rnd(j as f64 + 4.0) * TAU).sin_cos();
                x.dot(ax + cos * far, ay + sin * far, 0xDDF0FF);
            }
        }
        let breath = near(t, FLAME, 3.72, 0.12);
        if breath > 0.05 {
            let (hx, hy, g, many) = (ax + q * 13.0, ay + 5.0, s.sqrt().min(1.5), if w.chat { 80 } else { 46 });
            for j in 0..many {
                let f = j as f64;
                let (u, side) = ((t * 2.1 + f / many as f64) % 1.0, rnd(f) - 0.5);
                let (past, to) = (cl((u - 0.75) / 0.25), (u / 0.8).min(1.0));
                let a = mix(bx - q * 4.0 * s, hx, to) + q * past * 8.0 * rnd(f + 5.0);
                let d = mix(by + 7.0 * s, hy, to) + side * 10.0 * g * u + if side < 0.0 { -1.0 } else { 1.0 } * past * (8.0 + 16.0 * rnd(f + 9.0));
                x.disc(a, d, (1.4 + 3.6 * (u * 1.4).min(1.0) * (1.0 - past * 0.7)) * breath * g, [EMBER, AMBER, YELLOW][j % 3]);
            }
            for j in 0..26 {
                let (sin, cos) = (if q > 0.0 { 0.0 } else { PI } - 1.35 + j as f64 / 25.0 * 2.7).sin_cos();
                x.rect(cx + q * 5.0 + cos * 24.0, cy - 15.0 + sin * 28.0, 2.0, 2.0, if (j + (t * 20.0) as i32) % 2 != 0 { PURE } else { 0x9CC8FF });
            }
        }
        (ax, ay, up, bright)
    }
    /// One of them, with what's in hand.
    #[allow(clippy::too_many_arguments)]
    fn fighter(n: &Now, w: &World, i: usize, me: At2, l: &[f64], light: Option<(f64, f64, f64, f64)>, x: &mut Px, f: &mut Px) {
        let (t, c, who, q, (cx, cy)) = (n.t, n.c, role(i, w), toward(i, w), me);
        let sum = |k: &dyn Fn(f64) -> f64| l.iter().map(|a| k(*a)).sum::<f64>();
        let hem = (if w.chat { 22.0 } else { 18.0 }, r(-q * (3.0 * near(t, 2.0, 8.4, 0.3) + 2.0 * near(t, ROAR, 3.7, 0.15))));
        if who == Archer {
            // (the bow is in hand here, and not on the back)
            quiver(x, me, K);
            cloak(f, me, K, (who.hue(), who.trim()), hem.0, hem.1);
            face(x, me, K, FACE);
            hood(f, me, K, 0x4F9E62);
        } else {
            hero(x, f, me, K, who, hem, false);
        }
        let hand = |f: &mut Px, x: f64, y: f64| hold(f, me, K, (x, y), who.hue());
        match who {
            Wizard => {
                let (ax, ay, up, bright) = light.unwrap_or_default();
                let foot = (cx + q * 17.0, cy + 20.0 - up);
                staff(f, (ax, ay + 1.0), foot, if bright > 0.6 { PURE } else { 0xB9D8FF }, 2.0 + bright.min(1.0));
                hand(f, mix(ax, foot.0, 0.72), mix(ay, foot.1, 0.72));
            }
            Archer => {
                let (sx, drawn) = (cx + q * 18.0, 6.0 * sum(&|a| keys(t, &[(a - 0.55, 0.0), (a - 0.12, 1.0), (a, 1.0), (a + 0.03, 0.0)])));
                for j in -14..=14 {
                    let j = j as f64;
                    f.rect(sx + q * (6.0 - j * j * 0.03), cy + 8.0 + j, 2.0, 1.0, 0xD9A868);
                }
                f.line(sx, cy - 5.0, sx - q * drawn, cy + 8.0, 0xF2F0E0);
                f.line(sx - q * drawn, cy + 8.0, sx, cy + 21.0, 0xF2F0E0);
                if drawn > 0.2 {
                    f.line(sx - q * drawn, cy + 8.0, sx + q * (11.0 - drawn), cy + 7.0, 0xE8E2D0);
                }
                hand(f, sx - q * (drawn - 1.0), cy + 9.0);
            }
            Smith => {
                let a = 0.25 + sum(&|a| keys(t, &[(a - 0.5, 0.0), (a - 0.14, -1.3), (a, 1.6), (a + 0.2, 1.45), (a + 0.5, 0.0)]));
                hammer(f, (cx + q * 25.0, cy + 8.0), K, q * a);
                hand(f, cx + q * 24.0, cy + 10.0);
                let y = cy + if w.chat { 21.0 } else { 19.0 };
                for (j, a) in l.iter().enumerate() {
                    f.burst(falling(n, *a), *a, (cx + q * 33.0, y), 18, 60.0, &[PURE, STARLIGHT], 0.6, 60.0, (i + j * 7) as f64);
                    if t > *a && t < a + 0.4 {
                        f.line(cx + q * 30.0, y, cx + q * (34.0 + 14.0 * (t - a)), y + 4.0, STARLIGHT);
                    }
                }
            }
            Wanderer => {
                let d = sum(&|a| keys(t, &[(a - 0.55, 0.0), (a - 0.15, -1.0), (a, 1.0), (a + 0.45, 0.0)]));
                let (hx, hy) = (cx + q * mix(17.0, 25.0, d.max(0.0)), cy + 14.0 - 17.0 * d.abs());
                hand(f, hx, hy);
                if l.iter().any(|a| t > a - 0.75 && t < *a) {
                    pie(f, hx, hy - 4.0);
                }
            }
            Scout => {
                let ready = l.iter().any(|a| t > a - 0.6 && t < *a);
                let y = cy + if ready { -2.0 } else { 4.0 };
                hand(f, cx + q * 19.0, y);
                if !l.iter().any(|a| t > *a && t < a + 1.2) {
                    let g = if ready { 1.0 } else { 0.55 };
                    f.ring_by(cx + q * 19.0 + 2.0 * (c * if ready { 16.0 } else { 3.0 }).sin(), y - if ready { 9.0 } else { 2.0 }, (7.0 * g, if ready { 2.0 + (c * 16.0).sin().abs() } else { 5.0 * g }), ROPE, 2.0);
                }
            }
            Bard => {
                if near(t, l.first().map_or(END, |a| a - 0.5), SLAM, 0.2) > 0.1 {
                    f.disc(cx + 3.0 * K + 3.0 * (c * 26.0).sin(), cy + 25.0 * K, 2.0, FACE);
                }
            }
            Healer => {
                let y = cy + 5.0 - 9.0 * raised(t, l);
                x.glow(cx + q * 20.0, y + 8.0, r(9.0 + 8.0 * raised(t, l) + (c * 5.0).sin()) as i32, 0x9CF0D0, 0.7);
                lantern(f, cx + q * 20.0, y);
                hand(f, cx + q * 20.0, y);
            }
            Cook => {
                let d = sum(&|a| keys(t, &[(a - 0.5, 0.0), (a - 0.12, -1.0), (a, 1.0), (a + 0.4, 0.0)]));
                let (hx, hy) = (cx + q * (17.0 + 4.0 * d), cy + 12.0 - 10.0 * d.abs());
                if !l.iter().any(|a| t > *a && t < a + AWAY) {
                    pan(f, (hx, hy), q, 0.5 - d);
                }
                hand(f, hx, hy);
            }
            Hooded => {}
        }
    }
    /// How far up the healer has the lantern.
    fn raised(t: f64, l: &[f64]) -> f64 {
        l.iter().map(|a| near(t, a - 0.45, a + 0.4, 0.3)).fold(0.0, f64::max)
    }
    /// how long the pan takes to hit it and come back
    const AWAY: f64 = 0.8;
    fn pie(f: &mut Px, x: f64, y: f64) {
        f.oval(x, y, 5.0, 3.0, 0x8A5230);
        f.oval(x, y - 1.0, 4.4, 2.4, 0xE8B060);
    }
    /// What they send at it, over everyone's windows.
    #[allow(clippy::too_many_arguments)]
    fn sent(n: &Now, w: &World, i: usize, (cx, cy): At2, l: &[f64], light: Option<(f64, f64, f64, f64)>, (bx, by, s): (f64, f64, f64), x: &mut Px, f: &mut Px) {
        let (t, who, q) = (n.t, role(i, w), toward(i, w));
        let (far, b) = ((bx - cx).abs() > 60.0, w.cells[i].1);
        for a in l {
            let (a, u) = (*a, t - a);
            match who {
                Wizard => {
                    let (ax, ay, ..) = light.unwrap_or_default();
                    if u > 0.0 && u < 0.3 {
                        for j in 0..8 {
                            let v = u / 0.3 - j as f64 * 0.05;
                            if v > 0.0 {
                                f.disc(mix(ax, bx - q * 4.0 * s, v), mix(ay, by, v) - 6.0 * (PI * v).sin(), 3.0 - j as f64 * 0.3, if j < 3 { PURE } else { 0x9CC8FF });
                            }
                        }
                    }
                    if u > 0.3 && u < 0.85 {
                        f.burst(t, a + 0.3, (bx - q * 4.0 * s, by), 20, 46.0 * s.sqrt(), &[PURE, STARLIGHT, YELLOW], 0.5, 10.0, 7.0);
                        f.words("BONK", if w.chat { bx } else { 60.0 }, by + if w.chat { 18.0 * s } else { -20.0 } - 6.0 * u, if w.chat { 2.0 } else { 1.0 }, YELLOW, Some(0x20121E), flat);
                    }
                }
                Archer => {
                    let to = (bx - q * 10.0 * s, if far { by - 2.0 } else { by + 16.0 * s });
                    let at = |v: f64| (mix(cx + q * 24.0, to.0, v), mix(cy + 7.0, to.1, v) - if far { 16.0 } else { 8.0 } * (PI * v).sin());
                    for v in [u / 0.34, (u - 0.16) / 0.34].into_iter().filter(|v| (0.0..=1.0).contains(v)) {
                        let ((a, d), (e, g)) = (at(v), at(v - 0.12));
                        if far {
                            // (from far away they were too small to see)
                            let tail = at(v - 0.3);
                            f.line_by(tail.0, tail.1, a, d, 0x2A1E1A, 4.0);
                            f.line_by(tail.0, tail.1, a, d, 0xE8E2D0, 2.0);
                            f.disc(tail.0, tail.1, 2.4, 0xE9685F);
                            f.disc(a, d, 2.6, STARLIGHT);
                            f.dot(a, d, PURE);
                        } else {
                            f.line(e, g, a, d, 0xE8E2D0);
                            f.rect(a - if q < 0.0 { 1.0 } else { 0.0 }, d - 1.0, 2.0, 2.0, STARLIGHT);
                        }
                    }
                    f.burst(falling(n, a + 0.34), a + 0.34, to, 12, 30.0, &[PURE, STARLIGHT, 0xFFB03A], 0.4, 20.0, 3.0);
                }
                Wanderer => {
                    if u > 0.0 && u < 0.5 {
                        let v = u / 0.5;
                        let (a, d) = (mix(cx + q * 25.0, bx, v), mix(cy - 7.0, by + 2.0 * s, v) - if s > 1.0 { 14.0 } else { 19.0 } * (PI * v).sin());
                        for j in 1..7 {
                            let j = j as f64;
                            f.dot(a - q * j * 3.0, d + j * (1.5 - 3.0 * v), 0xF1DDB0);
                        }
                        pie(f, a, d);
                        f.dot(a - 2.0, d - 2.0, 0x8A5230);
                        f.dot(a + 1.0, d - 2.0, 0x8A5230);
                    }
                    f.burst(falling(n, a + 0.5), a + 0.5, (bx, by + 3.0 * s), 24, 40.0 * s.sqrt(), &[0xFFF1D0, 0xE8B060, PURE], 0.6, 60.0, 13.0);
                }
                Bard => {
                    let to = if far { bx + (cx - bx) * 0.4 } else { cx + q * 28.0 };
                    for j in 0..6 {
                        let v = (u + 0.4 - j as f64 * 0.13) / 0.8;
                        if (0.0..=1.0).contains(&v) {
                            note(f, mix(cx + q * 18.0, to, v) + 2.0 * (v * 9.0 + j as f64).sin(), mix(cy + 10.0, b + 12.0, v) - 10.0 * (PI * v).sin(), NOTES[j % 3]);
                        }
                    }
                }
                Scout => {
                    let out = keys(u, &[(0.0, 0.0), (0.4, 1.0), (1.0, 1.0), (1.28, 0.0)]);
                    if u > 0.0 && u < 1.3 && out > 0.04 {
                        let from = (cx + q * 19.0, cy + 4.0);
                        let (a, d) = (mix(from.0, bx - q * if s > 1.0 { 8.0 } else { 17.0 } * s, out), mix(from.1, by + 34.0 * s, out) - if u < 0.4 { 12.0 * (PI * out).sin() } else { 0.0 });
                        let sag = if (0.4..1.0).contains(&u) { 2.0 + (u * 40.0).sin() } else { 9.0 };
                        for j in 0..=30 {
                            let v = j as f64 / 30.0;
                            f.rect(mix(from.0, a, v), mix(from.1, d, v) + sag * (PI * v).sin(), 2.0, 1.0, if j % 3 != 0 { ROPE } else { 0x9A7444 });
                        }
                        for j in 0..4 {
                            f.ring_by(a, d + j as f64 * 1.5 - 3.0, (4.0, 2.0), ROPE, 1.0);
                        }
                    }
                }
                // a beam from the lantern: it can't look into it
                Healer => {
                    if u > 0.0 && u < 0.55 {
                        let (from, to) = ((cx + q * 20.0, cy + 4.0), (bx - q * 5.0 * s, by + s));
                        let (v, thick) = (ease(u / 0.2), 1.0 - ease((u - 0.35) / 0.2));
                        for (c, big) in [(0x5FC8A0, 6.0), (0x9CF0D0, 4.0), (0xF2FFF8, 1.6)] {
                            f.line_by(from.0, from.1, mix(from.0, to.0, v), mix(from.1, to.1, v), c, (big * thick).max(1.0));
                        }
                    }
                    f.burst(falling(n, a + 0.2), a + 0.2, (bx - q * 5.0 * s, by + s), 16, 34.0 * s.sqrt(), &[PURE, 0x9CF0D0], 0.5, 10.0, 21.0);
                }
                // the pan spins there and back again
                Cook => {
                    let hit = a + 0.35;
                    if u > 0.0 && u < AWAY {
                        let v = if t < hit { u / 0.35 } else { 1.0 - (t - hit) / (AWAY - 0.35) };
                        let (a, d) = (mix(cx + q * 21.0, bx - q * 8.0 * s, v), mix(cy + 2.0, by, v) + if t < hit { -14.0 } else { 10.0 } * (PI * v).sin());
                        let (sin, cos) = (t * 26.0).sin_cos();
                        f.line_by(a, d, a + cos * 11.0, d + sin * 11.0, 0x6B4526, 2.0);
                        f.disc(a, d, 5.6, 0x767E92);
                        f.disc(a, d, 4.4, 0x2E323E);
                        f.dot(a - 2.0, d - 2.0, 0xC8D0E0);
                    }
                    f.burst(falling(n, hit), hit, (bx - q * 8.0 * s, by), 16, 40.0 * s.sqrt(), &[PURE, YELLOW, 0xC8D0E0], 0.5, 30.0, 17.0);
                }
                Smith | Hooded => {}
            }
        }
        let (u, wider) = (t - SLAM, if w.chat { 1.5 } else { 1.0 });
        if who == Wizard && u > 0.0 && u < 0.7 {
            let v = u / 0.7;
            f.ring_by(cx + q * 17.0, b + 62.0, (6.0 + 70.0 * v * wider, 4.0 + 30.0 * v * wider), 0xDDF0FF, 2.0);
            if u < 0.28 {
                x.glow(cx + q * 17.0, b + 56.0, r((26.0 + 130.0 * u) * wider) as i32, PURE, 1.1 - u * 3.4);
            }
        }
    }
}
pub use bridge::{SCENE as BRIDGE, TALE as BRIDGE_TALE};

// ----------------------------------------------------------------------- light the beacons ---

// A peak and a fire each, and each lights it another way. For one on its own the far mountains answer.
mod beacons {
    use super::*;
    const END: f64 = 11.2;
    const K: f64 = 0.82;
    const DAWN: f64 = 7.15;
    const HORN: f64 = 8.0;
    const RIDE: f64 = 8.55;
    /// how long the flame is in the air
    const FLY: f64 = 0.42;
    /// all of them are lit, and it's still night
    const REST: f64 = 7.04;
    const INK: C = 0x38234E;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    pub const SCENE: Scene = Scene {
        name: "Light The Beacons", cells, few: 1, many: 8, best: 4, len: 12.0, win: 9.95,
        gates: |n| waits(&halts(n)), rest: REST as f32, bar: (0.2, 7.5),
        label: "BEACONS", lab: YELLOW, col: |_, _| 0xF0822E, num: WHITE,
        script: |t, n| quarters(t as f64, &halts(n)) as f32, view, draw: |p, a| show(p, a, &TALE), sound,
    };
    fn role(i: usize, n: usize) -> Hero {
        if n == 1 { Wanderer } else { ALL[i % 8] }
    }
    fn lit(i: usize, n: usize) -> f64 {
        match n {
            1 => 3.3,
            2..=6 => spread(i, n, 2.4, 6.5, 0.0),
            _ => by_twos(i, n, 2.4, 6.5),
        }
    }
    /// It waits with the bow drawn, the hammer up and so on, and nothing in the air.
    fn halts(n: usize) -> Vec<f64> {
        let mut l: Vec<f64> = if n == 1 { vec![2.84, 4.2, 5.05, 5.9] } else { (0..n).step_by(if n > 6 { 2 } else { 1 }).map(|i| lit(i, n) - FLY - 0.12).collect() };
        l.push(REST);
        l
    }
    /// The top of this one's peak.
    fn peak(w: &World, i: usize) -> At2 {
        let (a, b) = w.cells[i];
        match (w.chat, w.n) {
            (true, 1) => (a + 66.0, 34.0),
            (true, _) => (a + [62.0, 58.0, 60.0, 60.0][i % 4], [86.0, 58.0, 78.0, 66.0][i % 4]),
            _ => (a + 62.0, b + [24.0, 20.0, 22.0, 18.0, 22.0, 20.0, 24.0, 19.0][i % 8]),
        }
    }
    fn view(t: f32, n: usize) -> f32 {
        let (t, c) = (t as f64, cells(n));
        let mut to = c[0].0 as f64;
        for i in 1..n {
            to += (c[i].0 - c[i - 1].0) as f64 * ease((t - mix(lit(i - 1, n), lit(i, n), 0.35)) / 0.4);
        }
        to as f32
    }
    fn stand(i: usize, w: &World, t: f64) -> Stand {
        let (who, a, fi) = (role(i, w.n), lit(i, w.n), i as f64);
        let (mut x, mut y) = (if w.n == 1 && w.chat { 18.0 } else { 31.0 }, 53.0 + 0.6 * (t * 2.2 + fi).sin());
        match who {
            Wizard => y -= keys(t, &[(a - 0.95, 0.0), (a - 0.52, 3.0), (a - 0.4, -1.0), (a, 0.0)]),
            Archer => x -= keys(t, &[(a - 1.0, 0.0), (a - 0.5, 3.0), (a - 0.4, -1.5), (a - 0.1, 0.0)]),
            Smith => {
                x += keys(t, &[(a - 1.1, 0.0), (a - 0.65, -3.0), (a - 0.44, 3.0), (a, 0.0)]);
                y += keys(t, &[(a - 0.55, 0.0), (a - 0.42, 3.0), (a - 0.1, 0.0)]) - 2.0 * near(t, HORN, 9.2, 0.2);
            }
            Wanderer => x += keys(t, &[(a - 1.0, 0.0), (a - 0.6, -4.0), (a - 0.4, 5.0), (a, 0.0)]),
            Bard => y -= 2.5 * ((t - a) * 8.0).sin().abs() * near(t, a - 1.1, a - 0.35, 0.15),
            Scout => {
                x -= 2.0 * near(t, a - 1.0, a - 0.45, 0.25);
                y -= 1.5 * near(t, a - 1.0, a, 0.25);
            }
            Healer => y -= 2.0 * near(t, a - 1.0, a - 0.1, 0.25),
            Cook => y += keys(t, &[(a - 0.95, 0.0), (a - 0.5, 3.0), (a - 0.38, -3.0), (a, 0.0)]),
            Hooded => {}
        }
        y -= 4.0 * hill(t, a + 0.06, a + 0.46) + 3.0 * hill(t, DAWN + 0.1 + fi * 0.06, DAWN + 0.5 + fi * 0.06);
        for j in [9.75, 10.35] {
            y -= 3.5 * hill(t, j + fi * 0.07, j + 0.42 + fi * 0.07);
        }
        Stand { x, y, k: K, ..Stand::default() }
    }
    fn sound(b: &mut Beat, n: usize) {
        let mut s: Notes = (0..10).map(|i| (600.0 + i as f64 * 600.0, 500.0, 380.0, 600.0, 0.035, Hiss)).collect();
        for i in 0..n {
            let a = lit(i, n);
            let (ms, go) = (a * 1000.0, (a - FLY) * 1000.0);
            match role(i, n) {
                Wizard => s.extend([(ms - 900.0, 300.0, 1200.0, 500.0, 0.1, Sine), (go, 900.0, 2200.0, 330.0, 0.13, Sine)]),
                Archer => s.extend([(go, 900.0, 2400.0, 180.0, 0.2, Hiss), (go, 240.0, 150.0, 120.0, 0.14, Square)]),
                Smith => s.extend([(go, 1500.0, 1450.0, 120.0, 0.24, Square), (go, 300.0, 80.0, 200.0, 0.24, Hiss)]),
                Bard => s.extend(tune(a - 0.95, &[587.0, 740.0, 880.0], 0.06, 100.0, Square)),
                Scout => s.extend((0..3).map(|j| (ms - 560.0 + j as f64 * 90.0, 1800.0, 1700.0, 40.0, 0.09, Square))),
                Healer => s.extend([(ms - 850.0, 660.0, 990.0, 400.0, 0.08, Sine), (go, 990.0, 1980.0, 380.0, 0.09, Sine)]),
                Cook => s.extend([(ms - 900.0, 1200.0, 900.0, 420.0, 0.07, Hiss), (go, 500.0, 900.0, 160.0, 0.16, Square)]),
                _ => s.push((go, 400.0, 1400.0, 240.0, 0.16, Hiss)),
            }
            s.extend([(ms, 300.0, 1100.0, 380.0, if n > 6 { 0.2 } else { 0.28 }, Hiss), (ms, 110.0, 60.0, 300.0, if n > 6 { 0.16 } else { 0.22 }, Sine)]);
            s.extend(tune(a + 0.05, &[392.0, 494.0, 587.0].map(|f| f * 2f64.powf(i as f64 / 6.0)), 0.09, 90.0, Square));
        }
        if n == 1 {
            for (i, a) in [4300.0, 5150.0, 6000.0].into_iter().enumerate() {
                let up = 2f64.powf((i + 1) as f64 / 6.0);
                s.extend([(a, 400.0, 900.0, 300.0, 0.12, Hiss), (a + 40.0, 587.0 * up, 587.0 * up, 160.0, 0.07, Square)]);
            }
        }
        s.extend((0..6).map(|i| i as f64).map(|i| ((DAWN + i * 0.13) * 1000.0, 500.0 + i * 70.0, 900.0 + i * 70.0, 130.0, 0.1, Hiss)));
        s.extend([(8000.0, 196.0, 196.0, 400.0, 0.2, Square), (8410.0, 294.0, 294.0, 850.0, 0.2, Square), (8000.0, 98.0, 98.0, 400.0, 0.14, Sine), (8410.0, 147.0, 147.0, 850.0, 0.15, Sine)]);
        // hooves: they come, and are gone
        s.extend((0..24).map(|i| {
            let fi = i as f64;
            (8600.0 + fi * 105.0 - if i % 3 == 2 { 25.0 } else { 0.0 }, if i % 3 != 0 { 190.0 } else { 240.0 }, 110.0, 60.0, 0.15 * ((fi + 0.3) / 5.0).min(1.0) * if i > 17 { (24.0 - fi) / 7.0 } else { 1.0 }, Hiss)
        }));
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, many, (a, b), fi) = (n.t, w.n, w.cells[i], i as f64);
        let (who, mine, mut s) = (role(i, many), lit(i, many), stand(i, w, t));
        let (mut gx, mut gy) = (0.0, 0.0);
        // they look at whoever is at work
        for j in 0..many {
            let from = if j > 0 { mix(lit(j - 1, many), lit(j, many), 0.35) } else { 0.9 };
            let to = if j + 1 < many { mix(lit(j, many), lit(j + 1, many), 0.35) } else if many == 1 { 4.1 } else { 7.0 };
            let (v, p) = (ease((t - from) / 0.4) - ease((t - to) / 0.4), peak(w, j));
            gx += v * ((p.0 - a - s.x) * 0.2).clamp(-6.0, 6.0);
            gy += v * ((p.1 - b - s.y) * 0.2).clamp(-7.0, 5.0);
        }
        if many == 1 {
            gx += near(t, 6.0, 7.0, 0.35) * 5.0 - near(t, 4.2, 5.6, 0.35) * 6.0;
            gy -= near(t, 4.2, 7.0, 0.35) * 4.0;
        }
        let (dawn, ride) = (near(t, DAWN, 8.4, 0.3), near(t, RIDE + 0.1, 9.7, 0.3));
        gx += dawn * if i % 2 != 0 { -4.0 } else { 4.0 } + ride * (-5.0 + 10.0 * ease((t - RIDE - 0.4) / 1.1));
        gy += 5.0 * ride - 6.0 * dawn;
        s.look = (gx, gy);
        let mut e = s.eyes(on(t, END));
        match who {
            Archer => e.open *= 1.0 - 0.4 * near(t, mine - 0.9, mine - 0.45, 0.15),
            Scout => e.open *= 1.0 - 0.35 * near(t, mine - 0.9, mine - 0.45, 0.15),
            Wanderer => e.open *= 1.0 - 0.35 * near(t, mine - 0.75, mine - 0.45, 0.1),
            Smith => e.open *= 1.0 - 0.45 * near(t, HORN, 9.2, 0.15),
            Bard => e.joyful(t, mine - 1.0, mine - 0.5, 0.0),
            _ => {}
        }
        e.size *= 1.0 + 0.12 * near(t, mine - 0.05, mine + 0.1, 0.15);
        e.blink(t, 1.15 + fi * if many > 6 { 0.06 } else { 0.17 });
        e.blink(t, 7.05 + fi * 0.08);
        e.joyful(t, mine + 0.2, mine + 0.8, 0.0);
        e.joyful(t, 9.75 + fi * 0.07, END - 0.4, 0.0);
        e
    }
    /// Everyone's own peak, flat at the top for the fire.
    fn peaks(w: &World, z: f64, dawn: f64, x: &mut Px) {
        for (i, (a, b)) in w.cells.iter().enumerate() {
            let ((px, py), half) = (peak(w, i), r(8.0 * z));
            x.with(|x| {
                if w.chat { x.only(0.0, py + 3.0, w.w, w.h) } else { x.only(*a, py + 3.0, 80.0, b + 77.0 - py) }
                mount(x, (px, py - 12.0 * z), if w.chat { 52.0 } else { 42.0 }, b + 82.0, blend(0x26345A, 0x5A4A62, dawn), 0.0, i as f64 * 3.0 + 1.0);
                x.rect(px - half, py + 3.0, 2.0 * half + 1.0, 1.0, blend(0x5A6C98, 0xC08A6A, dawn));
            });
        }
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], _: &[At2]) {
        let (t, c, many, here) = (n.t, n.c, w.n, on(n.t, END));
        let (dawn, z) = (ease((t - DAWN) / 1.6), if w.chat { 1.7 } else { 1.0 });
        x.bands(w.w, 0.0, w.h, &skies(&[0x070B1A, 0x0B1226, 0x101A34, 0x162342, 0x1D2D50, 0x25375E], &[0x1E1838, 0x38234E, 0x5E3058, 0x94445A, 0xC8644E, 0xF0924E], dawn));
        for i in upto(w.w * w.h / 200.0).filter(|i| rnd(i + 7.0) > dawn * 0.45) {
            x.dot(rnd(i) * w.w, rnd(i + 200.0) * w.h * 0.45, if i % 5.0 != 0.0 || (c * 3.0 + i).sin() < 0.0 { 0x9FB2D8 } else { PURE });
        }
        if dawn < 1.0 {
            let rad = if w.chat { if many == 1 { 6.0 } else { 9.0 } } else { 5.0 };
            let (mx, my) = (if w.chat { w.w * 0.16 } else if many == 1 { 14.0 } else if w.two { 92.0 } else { w.w - 70.0 }, if w.chat { w.h * 0.12 } else { 11.0 } - dawn * 30.0);
            x.glow(mx, my, r(rad * 3.0) as i32, 0x8FA6D8, 0.5);
            x.disc(mx, my, rad, 0xE8EEF8);
            x.disc(mx + rad * 0.35, my - rad * 0.1, rad * 0.25, 0xC2CDE2);
            x.disc(mx - rad * 0.35, my + rad * 0.35, rad * 0.2, 0xC2CDE2);
        }
        let chat = [(w.h * 0.44, w.h * 0.4)];
        let rows: &[At2] = if w.chat { &chat } else if w.two { &[(30.0, 34.0), (110.0, 34.0)] } else { &[(30.0, 34.0)] };
        // the far range
        for (y, high) in rows {
            for i in upto(w.w / 27.0 + 1.0) {
                mount(x, (i * 27.0 + 6.0, y + rnd(i) * 9.0), 24.0, y + high, blend(0x1E2C4E, 0x7E4058, dawn), 0.0, i);
            }
        }
        // and its answers
        let last = (w.w / 27.0 + 1.0).floor() - 1.0;
        for (k, (y, _)) in rows.iter().enumerate() {
            for i in upto(last + 1.0) {
                let a = if many == 1 { 4.3 + (last - i) * if w.chat { 0.45 } else { 0.85 } } else { DAWN + i * 0.07 + k as f64 * 0.15 };
                if t > a {
                    let (px, py) = (i * 27.0 + 6.0, y + rnd(i) * 9.0);
                    x.glow(px, py - 2.0, r(6.0 * ease((t - a) / 0.2) + (c * 9.0 + i).sin() + if many == 1 { 6.0 } else { 3.0 } * (-4.0 * (t - a)).exp()) as i32, 0xFFC05A, 0.9);
                    x.rect(px, py - 1.0, 2.0, 3.0, YELLOW);
                    x.rect(px, py - 2.0 - if (c * 11.0 + i).sin() > 0.0 { 1.0 } else { 0.0 }, 1.0, 2.0, AMBER);
                    x.burst(falling(n, a), a, (px, py - 2.0), 8, 22.0, &[YELLOW, AMBER], 0.5, 30.0, i);
                }
            }
        }
        let since = |i: usize| t - lit(i, many);
        for i in (0..many).filter(|i| since(*i) > 0.0) {
            let ((px, py), u) = (peak(w, i), since(i));
            x.glow(px, py - 8.0, r((24.0 * ease(u / 0.35) + 1.2 * (c * 7.0 + i as f64).sin() + 12.0 * (-5.0 * u).exp()) * z) as i32, AMBER, 0.85);
        }
        peaks(w, z, dawn, x);
        for i in 0..many {
            part(w, i, x, f, |x, _| beacon(c, x, peak(w, i), z, since(i), i as f64));
        }
        let (ground, edge) = (blend(0x0F1830, 0x33203A, dawn), blend(0x24335A, 0x6E4460, dawn));
        for (a, b) in &w.cells {
            for i in 0..80 {
                let px = a + i as f64;
                let h = 9.0 + 3.0 * (px / 13.0).sin() + 2.0 * (px / 5.0).sin();
                x.rect(px, b + 80.0 - h, 1.0, h + if w.chat { 4.0 } else { 0.0 }, ground);
                x.dot(px, b + 80.0 - h, edge);
            }
        }
        if w.chat {
            x.rect(0.0, w.h - 10.0, w.w, 10.0, ground);
        }
        for i in 0..many {
            let (u, v) = stand(i, w, t).at(here);
            let me = (w.cells[i].0 + u, w.cells[i].1 + v);
            let to = (peak(w, i).0, peak(w, i).1 - 4.0 * z);
            part(w, i, x, f, |x, f| lighter(n, w, i, me, to, x, f));
            flame(n, w, i, me, to, f);
            f.burst(falling(n, lit(i, many)), lit(i, many), to, 26, 42.0 * z.sqrt(), &[YELLOW, AMBER, PURE], 0.7, 40.0, i as f64 * 17.0);
        }
        riders(t, w, f);
        if t > 9.9 {
            let (s, drop, edge) = ("ALL LIT", drop_in(t, 9.9, 4.0), Some(INK));
            let mid = 80.0 * if many == 4 { 2.0 } else { 1.0 } + 28.0;
            let ((px, py), p) = match (w.chat, many) {
                (true, 1) => ((w.w * 0.3, 5.0), 2.0),
                (true, _) => ((w.w / 2.0, 4.0), 4.0 * vast(w).floor()),
                (_, 1) => ((26.0, 5.0), 1.0),
                _ => ((mid, 3.0), 2.0),
            };
            f.words(s, px, py, p, CREAM, edge, drop);
            number(f, n, 9.9, if many == 1 && !w.chat { (40.0, 67.0) } else { (px, py + 5.0 * p + 3.0) }, 2.0 * vast(w).floor(), INK);
        }
    }
    /// The logs, and the fire on them once it's lit.
    fn beacon(c: f64, x: &mut Px, (px, py): At2, z: f64, u: f64, seed: f64) {
        let (half, g) = (r(8.0 * z), cl(u / 0.4));
        if u > 0.0 {
            x.glow(px, py - 2.0, r((13.0 * g + 7.0 * (-5.0 * u).exp()) * z) as i32, AMBER, 0.5);
        }
        for j in 0..3 {
            let j = j as f64;
            let y = py + 2.0 - j * 2.0;
            x.rect(px - half + 1.0 + j, y, 2.0 * half - 2.0 - 2.0 * j, 2.0, 0x7A5230);
            x.rect(px - half + 1.0 + j, y, 2.0 * half - 2.0 - 2.0 * j, 1.0, 0xA87848);
            for q in 0..3 {
                x.dot(px - half + 2.0 + j + q as f64 * half * 0.7, y + 1.0, 0x4A2E1C);
            }
        }
        if u > 0.0 {
            fire(x, (px, py - 2.0), (3.0 + 3.0 * g) * z, ((13.0 + 2.0 * (c * 5.0 + seed).sin()) * g + 8.0 * (-6.0 * u).exp()) * z, c, seed + 1.0);
            for q in 0..5 {
                let q = q as f64;
                let v = (c * 0.6 + q / 5.0 + seed * 0.3).rem_euclid(1.0);
                if v < g {
                    x.dot(px + 4.0 * (v * 6.0 + q * 2.0).sin() * z, py - 10.0 * z - v * 22.0 * z, 0xFFC05A);
                }
            }
        }
    }
    /// The last of its flight, 0 to 1, for this one's flame.
    fn flown(t: f64, a: f64) -> f64 {
        (t - (a - FLY)) / FLY
    }
    /// One of them, getting the flame ready.
    fn lighter(n: &Now, w: &World, i: usize, me: At2, to: At2, x: &mut Px, f: &mut Px) {
        let (t, c, who, a, (cx, cy), b) = (n.t, n.c, role(i, w.n), lit(i, w.n), me, w.cells[i].1);
        let wave = near(t, 9.7, END - 0.1, 0.25);
        let hand = |f: &mut Px, x: f64, y: f64| hold(f, me, K, (x, y), who.hue());
        let waves = |f: &mut Px| hand(f, cx + 18.0 + 2.0 * (t * 11.0).sin(), cy + mix(18.0, 1.0, wave));
        if who == Smith {
            let y = keys(t, &[(a - 1.5, 16.0), (a - 1.15, 0.0), (a + 0.3, 0.0), (a + 0.75, 16.0)]);
            if y < 15.0 {
                f.plate(r(cx + 38.0), r(b + 76.0 + y), &[(-9.0, 6.0), (-8.0, -4.0), (-2.0, -8.0), (6.0, -6.0), (9.0, 6.0)], &tones(0x6E7690));
            }
        }
        hero(x, f, me, K, who, (34.0, 0.0), false);
        match who {
            Wizard => {
                let up = keys(t, &[(a - 0.95, 0.0), (a - 0.52, 7.0), (a - 0.4, -1.0), (a, 0.0)]) + 3.0 * wave;
                let hot = near(t, a - 1.0, a - 0.4, 0.3).max(0.45 * ease((t - a) / 0.5));
                let top = (cx + 21.0, cy - 20.0 - up);
                x.glow(top.0, top.1, r(6.0 + 8.0 * hot) as i32, 0xFFC05A, 0.7);
                for j in (0..8).filter(|_| t > a - 1.0 && t < a - 0.4) {
                    let j = j as f64;
                    let far = 13.0 * (1.0 - (c * 1.8 + j / 8.0).rem_euclid(1.0));
                    f.dot(top.0 + (j * 2.4).cos() * far, top.1 + (j * 2.4).sin() * far, YELLOW);
                }
                staff(f, top, (top.0, b + 82.0), if hot > 0.4 { YELLOW } else { 0xB9D8FF }, 2.0);
                hand(f, top.0, cy + 12.0 - up);
            }
            Archer => {
                let (sx, go) = (cx + 15.2 * K, a - FLY);
                let d = keys(t, &[(a - 1.0, 0.0), (a - 0.5, 1.0), (go, 1.0), (go + 0.03, 0.0)]);
                if t > a - 1.2 && t < go + 0.02 {
                    let nock = (sx - 7.0 * d, cy + 17.0 * K);
                    f.line(sx, cy + 6.0 * K, nock.0, nock.1, 0xF2F0E0);
                    f.line(nock.0, nock.1, sx, cy + 27.0 * K, 0xF2F0E0);
                    f.line_by(nock.0, nock.1, nock.0 + 15.0, cy + 10.0 - 3.0 * d, 0xE8E2D0, 2.0);
                    fire(f, (nock.0 + 16.0, cy + 10.0 - 3.0 * d), 2.0, 7.0 * cl((t - a + 1.2) / 0.3), c, 3.0);
                }
                if wave > 0.05 { waves(f) } else { hand(f, mix(cx + 20.0, sx - 6.0 * d, near(t, a - 1.1, a - 0.4, 0.12)), cy + 13.0) }
            }
            Smith => {
                let lean = keys(t, &[(a - 1.1, 0.0), (a - 0.62, -0.95), (a - 0.44, 2.0), (a - 0.2, 1.9), (a + 0.3, 0.0)]);
                let (horn, y) = (keys(t, &[(HORN - 0.35, 0.0), (HORN, 1.0), (9.35, 1.0), (9.65, 0.0)]), cy + 14.0 - 4.0 * near(t, a - 1.3, a + 0.35, 0.25));
                if t < HORN - 0.38 {
                    hammer(f, (cx + 22.0, y), K, lean);
                    hand(f, cx + 22.0, y);
                } else if horn > 0.0 {
                    let low = (1.0 - horn) * 26.0;
                    for j in 0..=22 {
                        let u = j as f64 / 22.0;
                        f.disc(cx + 6.0 + 20.0 * u, cy + 10.0 - 11.0 * u * u + low, 1.2 + 3.6 * u, if j % 8 < 2 { BRASS } else { 0xEFE4CC });
                    }
                    f.oval(cx + 27.0, cy - 2.0 + low, 3.0, 4.0, 0x4A3A2E);
                    hand(f, cx + 15.0, cy + 12.0 + low);
                    for j in (0..4).filter(|_| near(t, HORN, 9.2, 0.1) > 0.1) {
                        let far = 5.0 + (t * 16.0 + j as f64 * 5.0) % 20.0;
                        for v in -5..=5 {
                            let (sin, cos) = (v as f64 * 0.16 - 0.45).sin_cos();
                            f.dot(cx + 27.0 + cos * far, cy - 2.0 + sin * far, 0xFFF1B8);
                        }
                    }
                } else {
                    waves(f);
                }
                f.burst(t, a - 0.44, (cx + 37.0, b + 69.0), 18, 40.0, &[PURE, YELLOW], 0.4, 40.0, 8.0);
            }
            Wanderer => {
                let d = keys(t, &[(a - 1.2, 0.0), (a - 0.95, 1.0), (a - 0.6, -0.7), (a - 0.4, 1.6), (a, 0.8)]);
                let near_by = d.abs().min(1.0);
                let sway = if t > a + 0.9 { 2.0 * (c * if wave > 0.1 { 10.0 } else { 3.0 }).sin() } else { 0.0 };
                let hx = cx + if d < 0.0 { -1.0 } else { 1.0 } * (16.0 + 5.0 * near_by) + sway;
                let hy = if t > a { mix(cy + 16.0, cy - 1.0, ease((t - a - 0.5) / 0.4)) } else { cy + mix(16.0, -1.0, near_by) };
                if d.abs() > 0.12 {
                    hand(f, hx, hy);
                    if t < a - FLY || t > a + 0.6 {
                        let tip = (hx + 1.0 + sway * 0.5, hy - 8.0);
                        f.line_by(hx, hy + 3.0, tip.0, tip.1, 0x6B4526, 2.0);
                        fire(f, tip, 2.5, 8.0 * if t > a + 0.6 { ease((t - a - 0.7) / 0.3) } else { (d.abs() * 1.4).min(1.0) }, c, 5.0);
                    }
                }
            }
            Bard => {
                if near(t, a - 1.1, a - 0.3, 0.12).max(near(t, DAWN + 0.4, END - 0.2, 0.3)) > 0.1 {
                    f.disc(cx + 3.0 * K + 3.5 * (c * 24.0).sin(), cy + 25.0 * K, 2.0, FACE);
                }
                for j in (0..4).filter(|_| near(t, a + 0.5, END, 0.3) > 0.5) {
                    let v = (c * 0.55 + j as f64 / 4.0).rem_euclid(1.0);
                    if v < 0.85 {
                        note(f, cx + 21.0 + v * 20.0 + 2.0 * (v * 9.0 + j as f64).sin(), cy + 12.0 - v * 26.0, NOTES[j % 3]);
                    }
                }
                if t > a - 1.1 && t < a - FLY {
                    let v = (t - a + 1.1) / 0.68;
                    f.disc(cx + 3.0, cy + 20.0, 2.0 + 3.0 * v, 0xFFF1B8);
                    f.spark(cx + 3.0, cy + 20.0, r(3.0 + 5.0 * v * (c * 20.0).sin().abs()), PURE);
                }
            }
            Scout => {
                let (gx, gy) = (cx + 17.0, cy + 11.0 - 5.0 * near(t, a - 1.1, a + 0.5, 0.3));
                let (lx, ly, u) = (gx + 16.0 * K, gy - 6.0 * K, flown(t, a));
                hand(f, cx + 19.0, gy + 1.0);
                spyglass(f, (gx, gy), K);
                if t > a - 0.6 && t < a + 0.45 && (((t - a) * 30.0).sin() > -0.2 || u > 0.0 && u < 1.0) {
                    f.spark(lx, ly, r(if t < a - FLY { 6.0 * ease((t - a + 0.6) / 0.18) } else { 5.0 }), PURE);
                    f.disc(lx, ly, 2.4, 0xDFF4FF);
                    if u > 0.0 {
                        for j in 0..=(26.0 * u.min(1.0)) as i32 {
                            let q = j as f64 / 26.0;
                            f.rect(mix(lx, to.0, q) - 1.0 - q, mix(ly, to.1, q), 2.0 + 2.0 * q, 2.0, if (j + (t * 30.0) as i32) % 3 != 0 { 0xCFF0FF } else { PURE });
                        }
                    }
                }
            }
            // sparks off the lantern gather, and then they fly
            Healer => {
                let up = near(t, a - 1.0, a - 0.1, 0.3).max(wave);
                let (hx, hy) = (cx + 21.0, cy + 8.0 - 12.0 * up);
                x.glow(hx, hy + 8.0, r(8.0 + 6.0 * up + (c * 4.0).sin()) as i32, 0x9CF0D0, 0.7);
                lantern(f, hx, hy);
                hand(f, hx, hy);
                for j in (0..9).filter(|_| t > a - 1.0 && t < a - FLY) {
                    let j = j as f64;
                    let (sin, cos) = (j * 0.7 + c * 5.0).sin_cos();
                    let far = 9.0 * ease((t - a + 1.0) / 0.4);
                    f.dot(hx + cos * far, hy + 8.0 + sin * far * 0.8, if j % 2.0 != 0.0 { YELLOW } else { 0xDFFFD0 });
                }
            }
            // a pancake, well alight
            Cook => {
                let d = keys(t, &[(a - 0.95, 0.0), (a - 0.5, -0.5), (a - FLY + 0.02, 1.0), (a, 0.2)]) + 0.5 * wave * (c * 11.0).sin();
                let (hx, hy) = (cx + 15.0, cy + 15.0 - 5.0 * d);
                if t > a - 1.3 && t < a - FLY {
                    let hot = ease((t - a + 1.3) / 0.3);
                    f.oval(hx + 14.0, hy - 2.0 - 7.0 * d, 5.0, 2.0, 0xE8B060);
                    fire(f, (hx + 14.0, hy - 3.0 - 7.0 * d), 3.0, 9.0 * hot, c, 9.0);
                }
                pan(f, (hx, hy), 1.0, 0.5 * d);
                hand(f, hx, hy);
            }
            Hooded => {}
        }
    }
    /// The flame on its way to the peak.
    fn flame(n: &Now, w: &World, i: usize, (cx, cy): At2, to: At2, f: &mut Px) {
        let (t, a) = (n.t, lit(i, w.n));
        let (u, high, b) = (flown(t, a), if w.chat { 14.0 } else { 8.0 }, w.cells[i].1);
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        // (the places of `many` bits, one behind the other, the first one last)
        let trail = |from: At2, many: usize, gap: f64| (0..many).rev().map(move |j| (j, u - j as f64 * gap)).filter(|p| p.1 > 0.0).map(move |(j, q)| (mix(from.0, to.0, q), mix(from.1, to.1, q) - high * (PI * q).sin(), j, q));
        match role(i, w.n) {
            Wizard => trail((cx + 21.0, cy - 22.0), 11, 0.04).for_each(|(x, y, j, _)| f.disc(x, y, 2.4 - j as f64 * 0.18, if j < 2 { PURE } else if j % 2 != 0 { YELLOW } else { AMBER })),
            Archer => trail((cx + 27.0, cy + 7.0), 12, 0.035).for_each(|(x, y, j, _)| {
                let s = if j < 4 { 2.0 } else { 1.0 };
                f.rect(x, y, s, s, if j < 3 { YELLOW } else if j % 2 != 0 { AMBER } else { EMBER });
            }),
            Smith => {
                for j in 0..24 {
                    let s = j as f64;
                    let q = u * 1.15 - rnd(s) * 0.2;
                    if q > 0.0 && q < 1.0 {
                        let (arc, big) = ((PI * q).sin(), if j % 4 != 0 { 1.0 } else { 2.0 });
                        f.rect(mix(cx + 36.0, to.0 + (rnd(s + 5.0) - 0.5) * 8.0, q) + (rnd(s + 8.0) - 0.5) * 22.0 * arc, mix(b + 70.0, to.1, q) - 7.0 * arc, big, big, [PURE, YELLOW, AMBER][j % 3]);
                    }
                }
            }
            Wanderer => {
                let from = (cx + 22.0, cy - 6.0);
                trail(from, 9, 0.05).filter(|p| p.2 > 0).for_each(|(x, y, j, _)| {
                    let s = if j < 4 { 2.0 } else { 1.0 };
                    f.rect(x, y, s, s, 0xFFC05A);
                });
                let (x, y) = (mix(from.0, to.0, u), mix(from.1, to.1, u) - high * (PI * u).sin());
                f.line_by(x - (t * 24.0).cos() * 4.0, y - (t * 24.0).sin() * 4.0, x, y, 0x6B4526, 2.0);
                f.disc(x, y, 2.8, AMBER);
                f.disc(x, y, 1.4, YELLOW);
            }
            Bard => trail((cx + 3.0, cy + 20.0), 12, 0.04).for_each(|(x, y, j, q)| {
                let x = x + 4.0 * (q * 14.0).sin();
                if j == 0 {
                    f.disc(x, y, 2.6, PURE);
                    f.spark(x, y, 4.0, 0xFFF1B8);
                } else if j % 4 == 0 {
                    note(f, x, y - 3.0, NOTES[j / 4 % 3]);
                } else {
                    let s = if j < 5 { 2.0 } else { 1.0 };
                    f.rect(x, y, s, s, if j % 2 != 0 { YELLOW } else { 0xFF9ECF });
                }
            }),
            Healer => trail((cx + 21.0, cy + 4.0), 14, 0.03).for_each(|(x, y, j, q)| {
                let (s, side) = (if j % 3 == 0 { 2.0 } else { 1.0 }, 5.0 * (q * 12.0 + j as f64 * 2.4).sin() * (PI * q).sin());
                f.rect(x + side, y - side * 0.6, s, s, [0xDFFFD0, YELLOW, 0x9CF0D0][j % 3]);
            }),
            Cook => trail((cx + 29.0, cy + 6.0), 8, 0.05).for_each(|(x, y, j, q)| {
                if j > 0 {
                    f.disc(x, y, 2.4 - j as f64 * 0.25, if j % 2 != 0 { AMBER } else { EMBER });
                    return;
                }
                f.oval(x, y - 2.0, 4.0, 3.0, YELLOW);
                f.oval(x, y, 5.0, 1.0 + 3.0 * (q * 9.0).sin().abs(), 0xE8B060);
            }),
            Scout | Hooded => {}
        }
    }
    const RIDER: [&str; 11] = ["..........hh......", ".........hhhh..k..", ".........hhhh..mm.", "........cccc..mmm.", ".......ccccc.kmemm", "......ccccc.kmmmmm", ".....cccccckmmmmm.", "kk..bccccbkmmmm...", ".kkbbbbbbbbbmm....", ".k.bbbbbbbbbbb....", "...bbbbbbbbbb....."];
    fn rider(f: &mut Px, x: f64, y: f64, c: C, step: f64) {
        let (x, y) = (r(x), y - r(1.5 + 1.5 * step.sin()));
        for (o, q, far) in [(-5.0, 0.5, true), (3.0, 3.4, true), (-4.0, 0.0, false), (4.0, 2.9, false)] {
            let (s, cos) = (step + q).sin_cos();
            let (kx, ky, hue, lifts) = (x + o + s * 3.0, y - if cos > 0.0 { 3.0 } else { 2.0 }, if far { 0xA88A66 } else { 0xD4B48C }, cos > 0.0);
            f.line_by(x + o, y - 5.0, kx, ky, hue, 2.0);
            f.line(kx, ky, kx + if lifts { -2.0 } else { 1.0 }, y + if lifts { 0.0 } else { 2.0 }, hue);
        }
        f.line(x + 3.0, y - 6.0, x + 3.0, y - 20.0, 0xE8D3A0);
        for i in 0..9 {
            let i = i as f64;
            f.rect(x + 2.0 - i, y - 20.0 + (i * 0.8 - step).sin() * 0.9, 1.0, 5.0 - i * 0.35, c);
        }
        f.art(&RIDER, &[('h', 0xD9C08A), ('c', c), ('m', 0xF6E8D0), ('b', 0xE2C8A4), ('k', 0x6E4A2A), ('e', 0x2A1A14)], x - 9.0, y - 15.0, false);
    }
    /// Help comes riding by, along every row.
    fn riders(t: f64, w: &World, f: &mut Px) {
        if t <= RIDE {
            return;
        }
        for k in 0..if w.two { 2 } else { 1 } {
            let (long, y) = (wide(w, k), if w.chat { w.h - 1.0 } else { 80.0 * (k + 1) as f64 + 3.0 });
            let fast = ((long + 226.0) / 2.15).max(130.0);
            f.with(|f| {
                f.only(0.0, y - 40.0, long, if w.chat { 60.0 } else { 37.0 });
                for (j, c) in [0xE9685F, 0x7FE0A8, 0xFFD36A, 0x94BEFF].into_iter().enumerate() {
                    let x = (t - RIDE - k as f64 * 0.12) * fast - 18.0 - j as f64 * if long < 100.0 { 44.0 } else { 62.0 };
                    if x > -16.0 && x < long + 30.0 {
                        for q in 0..5 {
                            let v = (t * 3.0 + q as f64 / 5.0) % 1.0;
                            f.disc(x - 8.0 - v * 14.0, y - 1.0 - v * 4.0, (1.0 - v) * 2.4, 0xA8707A);
                        }
                        rider(f, x, y, c, t * 20.0 + j as f64);
                    }
                }
            });
        }
    }
}
pub use beacons::{SCENE as BEACONS, TALE as BEACONS_TALE};

// --------------------------------------------------------------------- the walking company ---

// A land each to cross, and then one summit for everybody. One on its own, and the chat box, cross four lands one after another.
mod walk {
    use super::*;
    const END: f64 = 11.4;
    const K: f64 = 0.82;
    /// they walk from here to here; then the lands fall away
    const SETS_OFF: f64 = 0.6;
    const CLIMB: f64 = 7.35;
    const FLAG: f64 = 9.25;
    /// what's in the way in the four lands, and when one land gives way to the next
    const IN_THE_WAY: [f64; 4] = [1.65, 3.3, 5.0, 6.65];
    const NEXT: [f64; 3] = [2.3, 4.0, 5.7];
    const LATER: f64 = 0.13;
    /// every land has been crossed
    const REST: f64 = 7.1;
    const INK: C = 0x3A2A5A;
    const SNOW: [C; 2] = [PURE, 0xD4E2F2];
    const FLAG_RED: C = 0xE9685F;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    pub const SCENE: Scene = Scene {
        name: "The Walking Company", cells, few: 1, many: 8, best: 4, len: 12.2, win: 10.05,
        gates: |n| waits(&halts(n)), rest: REST as f32, bar: (0.2, 7.6),
        label: "THE ROAD", lab: 0x9CE07A, col: |_, _| 0x5DB062, num: WHITE,
        script: |t, n| quarters(t as f64, &halts(n)) as f32,
        view: |_, n| (World::windows(n).w / 160.0 - 0.5) as f32, draw: |p, a| show(p, a, &TALE), sound,
    };
    fn role(i: usize, n: usize) -> Hero {
        if n == 1 { Wanderer } else { ALL[i % 8] }
    }
    /// They cross the same lands, one after another.
    fn together(w: &World) -> bool {
        w.n == 1 || w.chat
    }
    /// When this one meets what's in its way.
    fn meets(i: usize, n: usize) -> f64 {
        if n > 6 { by_twos(i, n, 2.2, 6.4) } else { spread(i, n, 2.2, 6.4, 0.0) }
    }
    /// It waits before something's in the way, with nobody in the air.
    fn halts(n: usize) -> Vec<f64> {
        let mut l: Vec<f64> = match n {
            1 => vec![1.12, 2.87, 4.55, 6.27],
            // (with six there's hardly a moment when nobody jumps)
            6 => vec![1.75, 2.59, 4.39, 5.12],
            _ => (0..n).step_by(if n > 6 { 2 } else { 1 }).map(|i| meets(i, n) - 0.45).collect(),
        };
        l.push(REST);
        l
    }
    /// How much of a walk it is, 0 to 1.
    fn strides(t: f64) -> f64 {
        near(t, SETS_OFF, CLIMB - 0.15, 0.25)
    }
    /// What this one does about what's in the way in its land at `a`: how high it jumps, and what that does to where it is.
    fn meet(land: usize, a: f64, t: f64, s: &mut Stand, smash: bool) -> f64 {
        let up = match land {
            0 => 11.0 * hill(t, a - 0.32, a + 0.34),
            1 => {
                s.y += 3.0 * hill(t, a - 0.02, a + 0.28);
                s.x += 1.6 * ((t - a) * 30.0).sin() * near(t, a + 0.42, a + 0.72, 0.1);
                0.0
            }
            2 if smash => {
                s.x += keys(t, &[(a - 0.6, 0.0), (a - 0.2, -3.0), (a, 3.0), (a + 0.4, 0.0)]);
                0.0
            }
            2 => 14.0 * hill(t, a - 0.36, a + 0.38),
            3 => 13.0 * hill(t, a - 0.34, a + 0.36),
            4 => 6.0 * hill(t, a - 0.42, a - 0.02) + 17.0 * hill(t, a, a + 0.62),
            5 => 12.0 * hill(t, a - 0.32, a + 0.34),
            6 => 14.0 * hill(t, a - 0.36, a + 0.38),
            7 => 12.0 * hill(t, a - 0.34, a + 0.36),
            _ => 0.0,
        };
        s.y -= up;
        up
    }
    /// How long after the first one the others in the chat box do the same.
    fn after(i: usize, w: &World) -> f64 {
        if w.chat { i as f64 * LATER * (3.0 / w.n as f64).min(1.0) } else { 0.0 }
    }
    fn stand(i: usize, w: &World, t: f64) -> Stand {
        let fi = i as f64;
        let y = if w.chat { 51.0 } else { mix([46.0, 47.0, 48.0, 47.0][if w.n == 1 { 3 } else { i.min(3) }], 49.0, ease((t - CLIMB) / 1.1)) };
        let mut s = Stand { x: if w.n == 1 && !w.chat { 34.0 } else { 38.0 }, y, k: K, ..Stand::default() };
        s.y -= 1.4 * (t * 7.0 + fi * 0.8).sin().abs() * strides(t);
        s.air = if together(w) {
            (0..4).map(|j| meet(if j == 1 && i != w.n / 2 { 9 } else if w.chat && j == 2 { 0 } else { j }, IN_THE_WAY[j] + after(i, w), t, &mut s, false)).fold(0.0, f64::max)
        } else {
            meet(i, meets(i, w.n), t, &mut s, true)
        };
        for j in 0..3 {
            let a = CLIMB + 0.1 + j as f64 * 0.38 + fi * 0.05;
            s.y -= 6.0 * hill(t, a, a + 0.35);
        }
        for j in [9.95, 10.55] {
            s.y -= 4.0 * hill(t, j + fi * 0.08, j + 0.45 + fi * 0.08);
        }
        s
    }
    fn sound(b: &mut Beat, n: usize) {
        let mut s: Notes = (0..30).map(|i| (650.0 + i as f64 * 222.0, if i % 2 != 0 { 230.0 } else { 180.0 }, 110.0, 50.0, 0.09, Hiss)).collect();
        s.extend(tune(0.8, &[392.0, 0.0, 440.0, 494.0, 0.0, 440.0, 392.0, 330.0, 0.0, 392.0, 0.0, 494.0, 587.0, 0.0, 494.0, 440.0, 392.0], 0.055, 222.0, Sine));
        for i in 0..if n == 1 { 4 } else { n } {
            let a = if n == 1 { IN_THE_WAY[i] } else { meets(i, n) };
            let ms = a * 1000.0;
            match i {
                1 => s.extend([(ms, 600.0, 160.0, 120.0, 0.18, Hiss), (ms + 630.0, 900.0, 300.0, 240.0, 0.16, Hiss)]),
                2 if n > 1 => s.extend([(ms - 20.0, 1300.0, 1200.0, 70.0, 0.18, Square), (ms, 900.0, 80.0, 320.0, 0.26, Hiss), (ms, 130.0, 50.0, 240.0, 0.2, Sine)]),
                4 => s.extend([(ms - 400.0, 400.0, 700.0, 160.0, 0.1, Sine), (ms, 250.0, 1100.0, 320.0, 0.14, Sine)]),
                _ => s.extend([(ms - 300.0, 400.0, 900.0, 160.0, 0.13, Sine), (ms + 330.0, 1200.0, 400.0, 240.0, 0.13, Hiss)]),
            }
            s.extend(tune(a + 0.4, &[523.0, 659.0, 784.0].map(|f| f * 2f64.powf(i as f64 / 6.0)), 0.08, 80.0, Square));
        }
        s.extend((0..3).map(|i| i as f64).map(|i| ((CLIMB + 0.1 + i * 0.38) * 1000.0, 400.0 + i * 120.0, 800.0 + i * 160.0, 150.0, 0.12, Sine)));
        s.extend([(7400.0, 500.0, 1100.0, 1100.0, 0.08, Hiss), (8300.0, 262.0, 330.0, 900.0, 0.07, Sine), (8500.0, 392.0, 494.0, 900.0, 0.07, Sine), (8950.0, 1400.0, 300.0, 280.0, 0.14, Hiss), (9250.0, 400.0, 80.0, 200.0, 0.3, Hiss), (9250.0, 140.0, 60.0, 200.0, 0.24, Sine)]);
        s.extend(tune(9.45, &[392.0, 494.0, 587.0, 784.0], 0.1, 110.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, fi, all) = (n.t, i as f64, together(w));
        let mut s = stand(i, w, t);
        let looks = near(t, FLAG - 0.4, 9.9, 0.25);
        let flag = flag_at(w).0;
        s.look = (6.0 * ease((t - 0.7) / 0.4) * (1.0 - ease((t - CLIMB) / 0.8)) + looks * ((flag - w.cells[i].0 - s.x) * 0.2).clamp(-6.0, 6.0), -s.air * 0.15 - 5.0 * near(t, CLIMB + 0.1, 8.8, 0.3) - 4.0 * looks);
        let mut e = s.eyes(on(t, END));
        let mine = if all { 0.0 } else { meets(i, w.n) };
        // (under the snow)
        let snow = if all { (i == w.n / 2).then(|| IN_THE_WAY[1] + after(i, w)) } else { (i == 1).then_some(mine) };
        if let Some(a) = snow {
            e.open *= 1.0 - 0.92 * near(t, a - 0.03, a + 0.5, 0.08);
        }
        if !all && i == 2 {
            e.open *= 1.0 - 0.4 * near(t, mine - 0.6, mine, 0.12);
        }
        if all {
            e.size *= 1.0 + 0.12 * near(t, IN_THE_WAY[3] - 0.3, IN_THE_WAY[3] + 0.3, 0.15);
        }
        for a in [1.15 + fi * if w.n > 6 { 0.05 } else { 0.2 }, CLIMB + 0.2 + fi * 0.06, 8.9 + fi * 0.05] {
            e.blink(t, a);
        }
        if all {
            for (j, a) in IN_THE_WAY.iter().enumerate() {
                let a = a + after(i, w) + 0.4;
                e.joyful(t, a + if j == 1 && snow.is_some() { 0.35 } else { 0.0 }, a + 0.65, 0.0);
            }
        } else {
            let a = mine + if i == 1 { 0.8 } else { 0.4 };
            e.joyful(t, a, a + 0.9, 0.0);
        }
        e.joyful(t, 9.95 + fi * 0.07, END - 0.4, 0.0);
        e
    }

    // ---- the lands: 80 by 80 each. `u` is the time in it, `a` the same but never stopping, `s` how far they've come

    fn far_mount(key: &str, w: f64, py: f64, c: C, snow: f64, seed: f64) -> std::rc::Rc<Pic> {
        pic(&format!("road far {key}"), w as i32 * 2 + 10, 80, (w + 5.0, 0.0), |x| mount(x, (0.0, py), w, 70.0, c, snow, seed))
    }
    fn land(j: usize, x: &mut Px, u: f64, a: f64, s: f64) {
        match j {
            0 => hills(x, u, a, s),
            1 => snowfield(x, s),
            2 => mine(x, a, s),
            3 => fire_mountain(x, u, a, s),
            4 => forest(x, a, s),
            5 => shore(x, a, s),
            6 => desert(x, a, s),
            _ => marsh(x, a, s),
        }
    }
    /// Little round doors in the green hills, and a stream to jump.
    fn hills(x: &mut Px, u: f64, a: f64, s: f64) {
        x.bands(80.0, 0.0, 50.0, &[0x6FC3EA, 0x8AD0F0, 0xA8DEF5, 0xD4F0F6]);
        x.disc(64.0, 12.0, 6.0, CREAM);
        for i in upto(3.0) {
            let px = passing(i, 46.0, 3.0, s * 0.25);
            x.oval(px, 10.0 + i * 4.0, 6.0, 2.0, PURE);
            x.oval(px + 5.0, 8.0 + i * 4.0, 4.0, 2.0, PURE);
        }
        for i in upto(4.0) {
            x.oval(passing(i, 52.0, 4.0, s * 0.4), 64.0, 36.0, 25.0, if i % 2.0 != 0.0 { 0x7CC878 } else { 0x5DB062 });
        }
        for i in upto(3.0) {
            let px = passing(i, 70.0, 3.0, s * 0.55) + 20.0;
            x.disc(px, 45.0, 5.0, 0xB98A5A);
            x.disc(px, 45.0, 3.8, if i % 2.0 != 0.0 { 0x3E8F56 } else { 0xE9A23B });
            x.dot(px + 3.0, 45.0, 0xFFD36A);
        }
        for i in upto(4.0) {
            let px = passing(i, 44.0, 4.0, s * 0.7);
            x.rect(px, 48.0, 2.0, 7.0, 0x6B4526);
            x.oval(px + 1.0, 44.0, 6.0, 5.0, 0x3E8F46);
            x.oval(px, 42.0, 4.0, 3.0, 0x6CBF60);
        }
        x.rect(0.0, 66.0, 80.0, 14.0, 0x4E9E50);
        for i in upto(40.0) {
            x.rect(passing(i, 4.5, 40.0, s) + 4.0, 66.0 + rnd(i + 9.0) * 13.0, 1.0, 2.0, 0x84D476);
        }
        let px = 34.0 + (2.5 - u) * 16.0;
        for j in upto(14.0) {
            x.rect(px - 6.0 - j * 0.3, 66.0 + j, 12.0 + j * 0.6, 1.0, if (j + (a * 9.0).floor()).rem_euclid(4.0) != 0.0 { 0x4FA3D8 } else { 0xBCE6F4 });
        }
    }
    fn snowfield(x: &mut Px, s: f64) {
        x.bands(80.0, 0.0, 60.0, &[0x5E7698, 0x7890B0, 0x94AAC6, 0xB2C4DA]);
        for i in 0..3 {
            let p = if i % 2 != 0 { far_mount("snow 1", 34.0, 4.0, 0x5E7498, 28.0, 5.0) } else { far_mount("snow 0", 34.0, 10.0, 0x6E84A8, 22.0, 2.0) };
            x.stamp(&p, passing(i as f64, 54.0, 3.0, s * 0.35) + 20.0, 0.0);
        }
        for i in upto(4.0) {
            pine(x, passing(i, 36.0, 4.0, s * 0.8) + 10.0, 68.0, 16.0 + i % 2.0 * 5.0, 0x3E6A64);
        }
        x.rect(0.0, 66.0, 80.0, 14.0, 0xE4EDF8);
        for i in upto(30.0) {
            x.rect(passing(i, 5.0, 30.0, s) + 3.0, 68.0 + rnd(i + 9.0) * 11.0, 4.0, 1.0, 0xB8CBE4);
        }
    }
    const GEMS: [C; 3] = [0x4FC3F7, 0xC79BFF, 0x7BE07B];
    fn mine(x: &mut Px, a: f64, s: f64) {
        x.rect(0.0, 0.0, 80.0, 80.0, 0x14121E);
        for i in upto(30.0) {
            x.rect(passing(i, 6.0, 30.0, s * 0.4) + 4.0, rnd(i + 3.0) * 60.0, 2.0, 1.0, 0x232032);
        }
        for i in upto(3.0) {
            let px = passing(i, 58.0, 3.0, s * 0.7);
            x.rect(px, 0.0, 14.0, 68.0, 0x2E2B40);
            x.rect(px, 0.0, 2.0, 68.0, 0x565270);
            x.rect(px + 11.0, 0.0, 3.0, 68.0, 0x1E1B2C);
            for j in upto(5.0) {
                x.rect(px - 1.0, j * 14.0 + 4.0, 16.0, 2.0, 0x403C58);
            }
            for k in 14..58 {
                let k = k as f64;
                let y = 4.0 + 18.0 * ((k - 36.0).abs() / 22.0).powi(2);
                x.rect(px + k, 0.0, 1.0, y, 0x2E2B40);
                x.dot(px + k, y, 0x565270);
            }
            x.line(px + 36.0, 4.0, px + 36.0, 14.0, 0x565270);
            x.glow(px + 36.0, 19.0, 12, 0xFFC05A, 0.75);
            x.rect(px + 33.0, 15.0, 6.0, 7.0, YELLOW);
            x.rect(px + 33.0, 14.0, 6.0, 1.0, 0x7A5230);
            x.rect(px + 33.0, 22.0, 6.0, 1.0, 0x7A5230);
        }
        for i in 0..5 {
            let (px, c) = (passing(i as f64, 31.0, 5.0, s * 0.85), GEMS[i % 3]);
            x.glow(px, 60.0, 8, c, 0.5);
            gem(x, r(px), 60.0, 5.0, c, a);
        }
        x.rect(0.0, 66.0, 80.0, 14.0, 0x262336);
        for i in upto(9.0) {
            x.rect(passing(i, 13.0, 9.0, s), 70.0, 9.0, 2.0, 0x5E4430);
        }
        x.rect(0.0, 69.0, 80.0, 1.0, 0x8E98AC);
        x.rect(0.0, 74.0, 80.0, 1.0, 0x8E98AC);
    }
    const FIRE_SKY: [C; 5] = [0x1C0E18, 0x34121C, 0x56181C, 0x842A1E, 0xB8441F];
    fn fire_mountain(x: &mut Px, u: f64, a: f64, s: f64) {
        x.bands(80.0, 0.0, 67.0, &FIRE_SKY);
        let top = 58.0 - s * 0.12;
        x.glow(top, 12.0, r(26.0 + 2.0 * (a * 5.0).sin()) as i32, AMBER, 0.8);
        for i in upto(9.0) {
            let q = (a * 0.25 + i / 9.0).rem_euclid(1.0);
            x.disc(top - q * 44.0, 9.0 - q * 9.0, 3.0 + q * 6.0, if i % 2.0 != 0.0 { 0x3A2430 } else { 0x4E303A });
        }
        x.stamp(&far_mount("fire", 40.0, 14.0, 0x4A2A34, 0.0, 4.0), top, 0.0);
        x.rect(top - 6.0, 12.0, 13.0, 4.0, YELLOW);
        for j in upto(46.0) {
            x.rect(top - 1.0 + (j * 0.3).sin() * 3.0 + j * 0.2, 15.0 + j, 2.0 + j * 0.06, 1.0, if (j as i64 + (-a * 8.0).floor() as i64) % 5 != 0 { AMBER } else { YELLOW });
        }
        fire(x, (top, 12.0), 5.0, 9.0 + 2.0 * (a * 4.0).sin(), a, 2.0);
        for i in upto(3.0) {
            x.plate(r(passing(i, 48.0, 3.0, s * 0.75)), 68.0, &[(-9.0, 0.0), (-6.0, -9.0), (-1.0, -15.0), (4.0, -8.0), (8.0, 0.0)], &tones(0x3A1E28));
        }
        x.rect(0.0, 66.0, 80.0, 14.0, 0x2A161E);
        for i in upto(20.0) {
            x.rect(passing(i, 8.0, 20.0, s) + 5.0, 69.0 + rnd(i) * 10.0, 4.0, 1.0, 0x48262E);
        }
        for i in upto(16.0) {
            x.dot((rnd(i) * 80.0 + a * 6.0).rem_euclid(80.0), (rnd(i + 4.0) * 64.0 - a * 14.0).rem_euclid(64.0), 0xFFB05A);
        }
        let px = 38.0 + (7.0 - u) * 16.0;
        if px < 92.0 && px > -12.0 {
            x.glow(px, 66.0, 14, AMBER, 0.7);
            lava(x, (px - 8.0, 67.0), (16.0, 13.0), a, 2.0);
        }
    }
    fn forest(x: &mut Px, a: f64, s: f64) {
        x.rect(0.0, 0.0, 80.0, 80.0, 0x16302C);
        for i in upto(5.0) {
            x.rect(passing(i, 22.0, 5.0, s * 0.3), 0.0, 7.0, 68.0, 0x1E4238);
        }
        for j in 0..4 {
            for i in 0..12 {
                x.rect((18 + i + j * 14) as f64, j as f64 * 3.0, 3.0, 60.0, if i % 3 != 0 { 0x245040 } else { 0x2E6450 });
            }
        }
        for i in upto(3.0) {
            let px = passing(i, 46.0, 3.0, s * 0.8) + 4.0;
            x.rect(px, 0.0, 13.0, 68.0, 0x4A3426);
            x.rect(px, 0.0, 2.0, 68.0, 0x7A5A3E);
            x.rect(px + 10.0, 0.0, 3.0, 68.0, 0x2E2018);
            x.oval(px + 6.0, 30.0 + i * 8.0, 3.0, 4.0, 0x2E2018);
            // (someone looks out of the hollow tree)
            for q in [-1.5, 1.5].into_iter().filter(|_| (a * 1.3 + i * 2.0).sin() > -0.8) {
                x.dot(px + 5.5 + q, 29.0 + i * 8.0, YELLOW);
            }
            x.rect(px - 3.0, 62.0, 19.0, 6.0, 0x4A3426);
        }
        for i in upto(10.0) {
            x.oval(passing(i, 10.0, 10.0, s * 0.5) + 4.0, 0.0, 9.0, 7.0, if i % 2.0 != 0.0 { 0x2F7A4E } else { 0x3E9460 });
        }
        for i in upto(4.0) {
            let px = passing(i, 24.0, 4.0, s) + 6.0;
            x.glow(px, 61.0, 9, 0x7FE8FF, 0.6);
            x.rect(px - 1.0, 60.0, 3.0, 7.0, 0xE8F0E0);
            x.oval(px, 60.0, 5.0, 3.0, 0x4FC3E8);
            x.dot(px - 2.0, 58.0, PURE);
            x.dot(px + 2.0, 59.0, PURE);
        }
        x.rect(0.0, 66.0, 80.0, 14.0, 0x24402E);
        for i in upto(30.0) {
            x.rect(passing(i, 5.0, 30.0, s) + 4.0, 67.0 + rnd(i + 5.0) * 11.0, 1.0, 2.0, 0x4E9460);
        }
        for i in upto(9.0) {
            x.dot(rnd(i + 40.0) * 80.0 + 4.0 * (a * 1.7 + i).sin(), 12.0 + rnd(i + 44.0) * 44.0 + 3.0 * (a * 2.3 + i * 2.0).sin(), 0xFFF1A0);
        }
    }
    fn shore(x: &mut Px, a: f64, s: f64) {
        x.bands(80.0, 0.0, 44.0, &[0xF0A0A0, 0xF6B69A, 0xFBCFA0, 0xFFE6B8]);
        x.disc(20.0, 34.0, 9.0, CREAM);
        x.rect(0.0, 44.0, 80.0, 20.0, 0x3E8FB8);
        for i in upto(34.0) {
            x.rect((rnd(i) * 88.0 - a * 4.0 * (1.0 + rnd(i + 3.0))).rem_euclid(88.0) - 6.0, 45.0 + rnd(i + 9.0) * 17.0, 5.0, 1.0, if i % 3.0 != 0.0 { 0x7CC4DC } else { 0xFFE6B8 });
        }
        // a lighthouse on its rock, and gulls
        let px = 62.0 - (s - 38.0) * 0.12;
        x.plate(r(px), 50.0, &[(-13.0, 4.0), (-8.0, -3.0), (8.0, -3.0), (13.0, 4.0)], &tones(0x6E6070));
        for j in 0..32 {
            let (y, wide, red) = (15.0 + j as f64, 9.0 - j as f64 * 0.13, (j >> 3) % 2 != 0);
            x.rect(px - wide / 2.0, y, wide, 1.0, if red { FLAG_RED } else { 0xF6F0E4 });
            x.rect(px + wide / 2.0 - 2.0, y, 2.0, 1.0, if red { 0xA8443E } else { 0xC8BCAE });
        }
        x.rect(px - 5.0, 9.0, 11.0, 6.0, YELLOW);
        x.rect(px - 6.0, 7.0, 13.0, 2.0, 0x6E4A3A);
        x.glow(px, 11.0, r(13.0 + 2.5 * (a * 4.0).sin()) as i32, 0xFFF1B8, 0.6);
        for (gx, gy) in [(30.0, 14.0), (38.0, 10.0), (10.0, 18.0)] {
            let (px, l) = ((gx + a * 5.0).rem_euclid(90.0) - 5.0, 1.5 * (a * 9.0 + gx).sin());
            x.line(px - 3.0, gy - l, px, gy + 1.0, PURE);
            x.line(px, gy + 1.0, px + 3.0, gy - l, PURE);
        }
        let wave = 1.5 * (a * 2.0).sin();
        for i in upto(80.0) {
            x.rect(i, 62.0 + wave + (i * 0.4 + a).sin() * 1.5, 1.0, 4.0 - wave, PURE);
        }
        x.rect(0.0, 66.0, 80.0, 14.0, 0xE8C88A);
        for i in upto(26.0) {
            x.rect(passing(i, 5.0, 26.0, s) + 4.0, 68.0 + rnd(i + 5.0) * 11.0, 3.0, 1.0, if i % 2.0 != 0.0 { 0xC8A060 } else { 0xF6E0A8 });
        }
    }
    fn cactus(x: &mut Px, px: f64, y: f64, h: f64, c: C) {
        let (d, l) = (dark(c, 0.35), light(c, 0.3));
        for (o, foot, high) in [(0.0, 0.0, h), (-6.0, h * 0.35, h * 0.35), (6.0, h * 0.5, h * 0.3)] {
            x.rect(px + o - 1.0, y - foot - high, 4.0, high, c);
            x.rect(px + o - 1.0, y - foot - high, 1.0, high, l);
            x.rect(px + o + 2.0, y - foot - high, 1.0, high, d);
        }
        x.rect(px - 7.0, y - h * 0.35, 7.0, 3.0, d);
        x.rect(px + 2.0, y - h * 0.5, 7.0, 3.0, d);
    }
    fn desert(x: &mut Px, a: f64, s: f64) {
        x.bands(80.0, 0.0, 56.0, &[0x58A8D8, 0x8CC4DC, 0xC4DCD0, 0xF2E0B0]);
        x.glow(18.0, 14.0, r(15.0 + 1.5 * (a * 3.0).sin()) as i32, CREAM, 0.7);
        x.disc(18.0, 14.0, 6.0, CREAM);
        for i in upto(3.0) {
            x.plate(r(passing(i, 58.0, 3.0, s * 0.25)) + 20.0, 56.0, &[(-17.0, 4.0), (-12.0, -16.0), (-9.0, -20.0), (9.0, -20.0), (13.0, -15.0), (18.0, 4.0)], &tones_by(0xC8784A, 0.6));
        }
        for i in upto(5.0) {
            let px = passing(i, 40.0, 5.0, s * 0.5);
            x.oval(px, 68.0, 27.0, 15.0, 0xE0A860);
            x.oval(px - 5.0, 69.0, 21.0, 13.0, 0xF0C078);
        }
        for i in upto(3.0) {
            cactus(x, passing(i, 47.0, 3.0, s * 0.8) + 8.0, 67.0, 18.0 + i * 3.0, 0x4E9A5A);
        }
        x.rect(0.0, 66.0, 80.0, 14.0, 0xE8B870);
        for i in upto(26.0) {
            x.rect(passing(i, 5.0, 26.0, s) + 4.0, 68.0 + rnd(i + 5.0) * 11.0, 4.0, 1.0, if i % 2.0 != 0.0 { 0xC89050 } else { 0xFAD898 });
        }
        // sand on the wind
        for i in upto(12.0) {
            x.rect((rnd(i) * 90.0 - a * (18.0 + 14.0 * rnd(i + 2.0))).rem_euclid(90.0) - 5.0, 46.0 + rnd(i + 7.0) * 26.0, 4.0, 1.0, 0xFFE8B8);
        }
    }
    fn marsh(x: &mut Px, a: f64, s: f64) {
        x.bands(80.0, 0.0, 52.0, &[0x24384E, 0x34566A, 0x4E7A80, 0x86A890]);
        x.disc(60.0, 13.0, 7.0, 0xEAF4DC);
        x.disc(57.0, 11.0, 6.0, 0x2A4256);
        for i in upto(3.0) {
            let px = passing(i, 50.0, 3.0, s * 0.4) + 12.0;
            // bare trees
            x.rect(px, 22.0, 4.0, 34.0, 0x22343C);
            for (dx, dy, from) in [(-10.0, 16.0, 32.0), (11.0, 14.0, 30.0), (-6.0, 12.0, 25.0), (8.0, 26.0, 40.0)] {
                x.line_by(px + 2.0, from, px + 2.0 + dx, dy, 0x22343C, 2.0);
            }
        }
        x.rect(0.0, 52.0, 80.0, 28.0, 0x2E5C5E);
        for i in upto(30.0) {
            x.rect(passing(i, 6.0, 30.0, s * 0.7 + 3.0 * (a * 0.8 + i).sin()) + 3.0, 53.0 + rnd(i + 9.0) * 14.0, 6.0, 1.0, if i % 3.0 != 0.0 { 0x4E8A86 } else { 0xA8D0B8 });
        }
        for i in upto(5.0) {
            // bulrushes
            let px = passing(i, 26.0, 5.0, s * 0.85) + 5.0;
            for (o, h) in [(0.0, 21.0), (4.0, 15.0), (-4.0, 13.0)] {
                let sway = 1.5 * (a * 1.6 + i + o).sin();
                x.line(px + o, 67.0, px + o + sway, 67.0 - h, 0x5E8A4A);
                x.rect(px + o + sway - 1.0, 65.0 - h, 3.0, 6.0, 0x7A4E2E);
            }
        }
        // mist
        for i in upto(8.0) {
            x.oval((rnd(i) * 110.0 + a * 3.0 * (1.0 + rnd(i + 3.0))).rem_euclid(110.0) - 15.0, 50.0 + rnd(i + 5.0) * 5.0, 11.0, 1.6, 0xA8C4B4);
        }
        // planks to walk on
        x.rect(0.0, 70.0, 80.0, 10.0, 0x1E3A3C);
        for i in upto(12.0) {
            let px = passing(i, 9.0, 12.0, s);
            x.rect(px, 67.0, 8.0, 5.0, 0x8A6A44);
            x.rect(px, 67.0, 8.0, 1.0, 0xC09A68);
            x.rect(px + 3.0, 72.0, 2.0, 8.0, 0x5A4430);
        }
        for i in upto(8.0) {
            if (a * 2.0 + i * 1.7).sin() > -0.3 {
                x.dot(rnd(i + 40.0) * 80.0 + 5.0 * (a * 1.1 + i).sin(), 20.0 + rnd(i + 44.0) * 38.0 + 3.0 * (a * 1.9 + i * 2.0).sin(), 0xD8FF9A);
            }
        }
    }

    // ---- the same four over all of the chat box, `w` by `h`

    fn wide_land(j: usize, x: &mut Px, (w, h): At2, a: f64, (s, t): At2) {
        let g = h - 16.0;
        let fits = |apart: f64| (w / apart).ceil() + 2.0;
        match j {
            0 => {
                x.bands(w, 0.0, h * 0.7, &[0x5FB6E4, 0x6FC3EA, 0x8AD0F0, 0xA8DEF5, 0xD4F0F6]);
                x.rect(0.0, h * 0.7 + 1.0, w, g - h * 0.7, 0xD4F0F6);
                x.glow(w * 0.76, h * 0.2, r(h * 0.16) as i32, CREAM, 0.7);
                x.disc(w * 0.76, h * 0.2, h * 0.06, CREAM);
                for i in upto(fits(70.0)) {
                    let (px, y) = (passing(i, 70.0, fits(70.0), s * 0.25), h * (0.14 + 0.16 * rnd(i + 2.0)));
                    x.oval(px, y, 13.0, 4.0, PURE);
                    x.oval(px + 9.0, y - 4.0, 8.0, 4.0, PURE);
                }
                for i in upto(fits(80.0)) {
                    x.oval(passing(i, 80.0, fits(80.0), s * 0.35), g + 6.0, 62.0, h * 0.34, if i % 2.0 != 0.0 { 0x8FD08A } else { 0x7CC878 });
                }
                for i in upto(fits(66.0)) {
                    x.oval(passing(i, 66.0, fits(66.0), s * 0.5), g + 6.0, 48.0, h * 0.2, if i % 2.0 != 0.0 { 0x6CBF60 } else { 0x5DB062 });
                }
                for i in upto(fits(74.0)) {
                    let px = passing(i, 74.0, fits(74.0), s * 0.6);
                    x.disc(px + 20.0, g - 14.0, 8.0, 0xB98A5A);
                    x.disc(px + 20.0, g - 14.0, 6.0, if i % 2.0 != 0.0 { 0x3E8F56 } else { 0xE9A23B });
                    x.dot(px + 24.0, g - 14.0, 0xFFD36A);
                    x.rect(px + 50.0, g - 22.0, 3.0, 22.0, 0x6B4526);
                    x.oval(px + 51.0, g - 28.0, 11.0, 9.0, 0x3E8F46);
                    x.oval(px + 49.0, g - 31.0, 7.0, 5.0, 0x6CBF60);
                }
                x.rect(0.0, g, w, 18.0, 0x4E9E50);
                for i in upto(w / 3.0) {
                    x.rect(passing(i, 4.5, (w / 3.0).ceil(), s) % w, g + rnd(i + 9.0) * 15.0, 1.0, 2.0, 0x84D476);
                }
            }
            1 => {
                x.bands(w, 0.0, h * 0.8, &[0x4E6688, 0x5E7698, 0x7890B0, 0x94AAC6, 0xB2C4DA]);
                let z = (w / 240.0).max(1.0);
                for i in 0..fits(80.0 * z) as i32 {
                    let one = i % 2 != 0;
                    let p = pic(&format!("road wide snow {one} {h}"), (120.0 * z) as i32, h as i32, ((60.0 * z).floor(), 0.0), |x| mount(x, (0.0, h * if one { 0.3 } else { 0.2 }), 48.0 * z, g + 4.0, if one { 0x5E7498 } else { 0x6E84A8 }, r(h * 0.2), if one { 5.0 } else { 2.0 }));
                    x.stamp(&p, passing(i as f64, 80.0 * z, fits(80.0 * z), s * 0.35) + 30.0, 0.0);
                }
                for i in upto(fits(34.0)) {
                    let (px, high) = (passing(i, 34.0, fits(34.0), s * 0.75) + 10.0, h * (0.24 + 0.12 * rnd(i * 3.0)));
                    pine(x, px, g + 2.0, r(high), 0x3E6A64);
                    for j in upto(4.0) {
                        x.rect(px - 2.0 - j * high * 0.05, g + 5.0 - high + j * high * 0.22, 4.0 + j * high * 0.1, 2.0, 0xE4EDF8);
                    }
                }
                x.rect(0.0, g, w, 18.0, 0xE4EDF8);
                for i in upto(w / 4.0) {
                    x.rect(passing(i, 5.0, (w / 4.0).ceil(), s) % w, g + 2.0 + rnd(i + 9.0) * 13.0, 4.0, 1.0, 0xB8CBE4);
                }
            }
            2 => {
                x.rect(0.0, 0.0, w, h, 0x14121E);
                for i in upto(w) {
                    x.rect(passing(i, 6.0, fits(6.0), s * 0.4) % w, rnd(i + 3.0) * g, 2.0, 1.0, 0x232032);
                }
                for i in upto(fits(80.0)) {
                    let px = passing(i, 80.0, fits(80.0), s * 0.7);
                    x.rect(px, 0.0, 18.0, g, 0x2E2B40);
                    x.rect(px, 0.0, 3.0, g, 0x565270);
                    x.rect(px + 14.0, 0.0, 4.0, g, 0x1E1B2C);
                    for j in upto((g - 6.0) / 22.0) {
                        x.rect(px - 1.0, 6.0 + j * 22.0, 20.0, 3.0, 0x403C58);
                    }
                    for k in 18..80 {
                        let k = k as f64;
                        let y = 8.0 + h * 0.22 * ((k - 49.0).abs() / 31.0).powi(2);
                        x.rect(px + k, 0.0, 1.0, y, 0x2E2B40);
                        x.dot(px + k, y, 0x565270);
                    }
                    let l = h * 0.26 + 1.5 * (a * 2.0 + i).sin();
                    x.line(px + 49.0, 8.0, px + 49.0, l, 0x565270);
                    x.glow(px + 49.0, l + 5.0, r(24.0 + 1.5 * (a * 9.0 + i).sin()) as i32, 0xFFC05A, 0.8);
                    x.rect(px + 45.0, l, 9.0, 10.0, YELLOW);
                    x.rect(px + 45.0, l - 1.0, 9.0, 2.0, 0x7A5230);
                    x.rect(px + 45.0, l + 10.0, 9.0, 1.0, 0x7A5230);
                }
                for i in upto(fits(38.0)) {
                    let (px, c) = (passing(i, 38.0, fits(38.0), s * 0.85), GEMS[i as usize % 3]);
                    x.glow(px, g - 8.0, 13, c, 0.5);
                    gem(x, r(px), r(g - 7.0), 7.0, c, a);
                    gem(x, r(px) + 7.0, r(g - 4.0), 4.0, c, a + 1.0);
                }
                // bats
                for i in upto(4.0) {
                    let (px, y, l) = (w - (a * 46.0 + i * w * 0.31).rem_euclid(w * 1.3) + 10.0, h * (0.32 + 0.1 * i) + 5.0 * (a * 5.0 + i).sin(), 3.0 * (a * 22.0 + i).sin());
                    x.line_by(px - 5.0, y - l, px, y, 0x6A5E88, 2.0);
                    x.line_by(px, y, px + 5.0, y - l, 0x6A5E88, 2.0);
                }
                x.rect(0.0, g, w, 18.0, 0x262336);
                for i in upto(w / 13.0 + 2.0) {
                    x.rect(passing(i, 13.0, fits(13.0), s), g + 4.0, 9.0, 2.0, 0x5E4430);
                }
                x.rect(0.0, g + 3.0, w, 1.0, 0x8E98AC);
                x.rect(0.0, g + 9.0, w, 1.0, 0x8E98AC);
            }
            _ => {
                x.bands(w, 0.0, g, &FIRE_SKY);
                let (px, top, half) = (w * 0.6 - t * 0.1, h * 0.26, w * 0.045 + 4.0);
                x.glow(px, top, r(h * (0.3 + 0.02 * (a * 5.0).sin())) as i32, AMBER, 0.8);
                for i in upto(10.0) {
                    let q = (a * 0.25 + i / 10.0).rem_euclid(1.0);
                    x.disc(px - q * w * 0.5, top - 4.0 - q * h * 0.14, 5.0 + q * 12.0, if i % 2.0 != 0.0 { 0x3A2430 } else { 0x4E303A });
                }
                mount(x, (r(px), top - 8.0), w * 0.4, g + 4.0, 0x4A2A34, 0.0, 4.0);
                x.rect(px - half - 2.0, top - 8.0, 2.0 * half + 4.0, 9.0, AMBER);
                x.rect(px - half, top - 2.0, 2.0 * half, 4.0, YELLOW);
                for o in [-0.4, 0.3] {
                    stream(x, (px + o * half, top), g - top, a, (o * 9.0, o * 0.4), 2.0);
                }
                for i in -1..2 {
                    let i = i as f64;
                    fire(x, (px + i * half * 0.6, top - 1.0), half * 0.5, 12.0 - i.abs() * 4.0 + 3.0 * (a * 4.0 + i).sin(), a, i + 2.0);
                }
                for i in upto(20.0) {
                    let q = (a * 0.7 + rnd(i)).rem_euclid(1.0);
                    x.rect(px + (rnd(i + 7.0) - 0.5) * w * 0.7 * q, top - h * 0.3 * q + h * 0.6 * q * q, 2.0, 2.0, if i % 2.0 != 0.0 { YELLOW } else { AMBER });
                }
                for i in upto(fits(60.0)) {
                    x.plate(r(passing(i, 60.0, fits(60.0), s * 0.75)), r(g + 2.0), &[(-15.0, 0.0), (-10.0, -15.0), (-2.0, -25.0), (7.0, -13.0), (13.0, 0.0)], &tones(0x3A1E28));
                }
                x.rect(0.0, g, w, 18.0, 0x2A161E);
                for i in upto(w / 7.0) {
                    x.rect(passing(i, 8.0, (w / 7.0).ceil(), s) % w, g + 3.0 + rnd(i) * 11.0, 4.0, 1.0, 0x48262E);
                }
                for i in upto(w / 4.0) {
                    x.dot((rnd(i) * w + a * 6.0).rem_euclid(w), (rnd(i + 4.0) * g - a * 14.0).rem_euclid(g), 0xFFB05A);
                }
            }
        }
    }

    // ---- the summit: one sky, one sun and one flag for everybody

    /// Where the flag stands: how far across, its foot and its top.
    fn flag_at(w: &World) -> (f64, f64, f64) {
        match (w.chat, w.n) {
            (true, 1) => (w.w * 0.78, w.h - 10.0, 46.0),
            // (between two of them, and not in front of anyone)
            (true, n) => (w.w / 2.0 - if n % 2 == 0 { 1.0 } else { 41.0 }, w.h - 10.0, if n > 3 { w.h - 120.0 } else { w.h * 0.45 }),
            (_, 1) => (66.0, 76.0, 19.0),
            (_, 4) => (160.0, 76.0, 14.0),
            _ => (80.0, if w.two { 71.0 } else { 76.0 }, 14.0),
        }
    }
    fn rock(x: &mut Px, w: f64, y: f64, chat: bool, deep: impl Fn(i32) -> f64) {
        for i in 0..w as i32 {
            let px = i as f64;
            let top = y + (px - w / 2.0).abs() * if chat { 0.05 } else { 0.03 } + 1.4 * (px / 6.0).sin();
            x.rect(px, top, 1.0, deep(i), 0x6A5670);
            x.dot(px, top, 0xFFE3B0);
            x.dot(px, top + 1.0, 0xA8849A);
            if rnd(px) > 0.75 {
                x.rect(px, top + 4.0 + rnd(px + 4.0) * 5.0, 4.0, 1.0, 0x523F5C);
            }
        }
    }
    fn summit(n: &Now, w: &World, x: &mut Px, f: &mut Px) {
        let (t, c, one) = (n.t, n.c, w.n == 1 && !w.chat);
        let (sun, up) = (ease((t - 8.2) / 1.2), ease((t - CLIMB - 0.6) / 0.6));
        let rad = if w.chat { if w.n == 1 { 17.0 } else { 28.0 } } else if w.n == 1 { 12.0 } else if w.two { 20.0 } else { 16.0 };
        let (sx, sy) = (if one { 28.0 } else { w.w / 2.0 }, mix(w.h + rad, if w.chat { w.h * 0.36 } else if w.two { 44.0 } else if one { 26.0 } else { 36.0 }, sun));
        x.bands(w.w, 0.0, w.h, &skies(&[0x26305E, 0x3A3E74, 0x5A5088, 0x7E6496, 0xA87C9E, 0xC898A4], &[0x4A5AA0, 0x7E6CA8, 0xC07A9E, 0xF09880, 0xFFBE78, 0xFFE3A0], sun));
        x.glow(sx, sy, r(if w.chat { w.h * 0.42 } else { rad * (2.1 + 0.9 * sun) }) as i32, 0xFFF1B8, 0.85);
        for i in (0..16).filter(|_| sun > 0.5) {
            let (sin, cos) = (i as f64 / 16.0 * TAU + c * 0.12).sin_cos();
            let (from, long) = (rad + 4.0, if i % 2 != 0 { 10.0 } else { 15.0 } * rad / 22.0 * (sun - 0.5) * 2.0 + (c * 3.0 + i as f64).sin());
            x.line(sx + cos * from, sy + sin * from, sx + cos * (from + long), sy + sin * (from + long), CREAM);
        }
        x.disc(sx, sy, rad, CREAM);
        standing(x, w, "road summit", r((1.0 - ease((t - CLIMB) / 1.5)) * 30.0), |x| {
            let apart = if w.chat { 34.0 * vast(w) } else if w.two { 40.0 } else { 27.0 };
            for i in upto(w.w / apart + 1.0) {
                if !w.chat || (i * apart + 6.0 - w.w / 2.0).abs() > rad * 0.9 {
                    let top = if w.chat { w.h * 0.42 } else if w.two { 92.0 } else { 42.0 } + rnd(i) * if w.chat { 16.0 } else { 8.0 };
                    mount(x, (i * apart + 6.0, top), if w.chat { 28.0 * vast(w) } else if w.two { 30.0 } else { 22.0 }, w.h, 0x9A6E9E, if w.chat || w.two { 8.0 } else { 6.0 }, i);
                }
            }
        });
        for i in upto(w.w / 4.0) {
            x.oval((rnd(i) * (w.w + 30.0) + c * 2.5 * (1.0 + rnd(i + 3.0))).rem_euclid(w.w + 30.0) - 15.0, if w.chat { w.h * 0.68 } else { w.h - 20.0 } + rnd(i + 50.0) * if w.chat { w.h * 0.16 } else { 11.0 }, 9.0 + rnd(i + 9.0) * 8.0, 3.0, if i % 3.0 != 0.0 { 0xFFE6D0 } else { 0xF2B8B0 });
        }
        let low = (1.0 - up) * 24.0;
        if w.two {
            for k in 0..=top(w.n) {
                for j in 0..80 {
                    let (px, j) = (k as f64 * 80.0, j as f64);
                    let q = 5.0 + 3.0 * (j * 0.3 + px).sin() + ((j - 40.0).abs() / 40.0).powi(2) * 9.0;
                    x.rect(px - q, 76.0 + j + low, 2.0 * q, 1.0, 0x5E4C66);
                    x.dot(px - q, 76.0 + j + low, 0xA8849A);
                }
            }
            rock(x, wide(w, 0), 71.0 + low, false, |i| 10.0 + 4.0 * (i as f64 / 5.0).sin().abs() + 3.0 * rnd((i >> 1) as f64));
            rock(x, w.w, 151.0 + low, false, |_| 30.0);
        } else {
            rock(x, w.w, if w.chat { w.h - 16.0 } else { 72.0 } + low, w.chat, |_| 40.0);
        }
        // the flag comes down out of the sky and sticks
        let (fx, foot, top) = flag_at(w);
        if t > FLAG - 0.35 {
            let y = if t < FLAG { mix(-w.h, 0.0, ((t - FLAG + 0.35) / 0.35).powi(2)) } else { 0.0 };
            let shivers = jolt(t, FLAG, 3.0, 5.0) * ((t - FLAG) * 30.0).sin();
            let (long, high) = (if one { 12 } else if w.chat { 26 } else { 22 }, if w.chat { 15.0 } else { 12.0 });
            f.line_by(fx, foot + y, fx + shivers, top + y, 0x5E3E24, 2.0);
            f.line(fx, foot + y, fx + shivers, top + y, 0xB08050);
            for i in 0..long {
                let (px, fi) = (fx + 2.0 + shivers + i as f64, i as f64);
                let fy = top + 1.0 + y + (fi * 0.45 - c * 7.0).sin() * 1.6 * (fi / 5.0).min(1.0);
                f.rect(px, fy, 1.0, high - if i > long - 6 { (i - long + 6) as f64 * 1.4 } else { 0.0 }, if i % 7 == 6 { 0xC9463F } else { FLAG_RED });
                if matches!(i, 5 | 6 | 11 | 12) {
                    f.rect(px, fy + 4.0, 1.0, if w.chat { 5.0 } else { 4.0 }, PURE);
                }
            }
        }
        f.steam(t, FLAG, (fx, foot), (14.0, -4.0), 0.6, 7, [0xE8C4CC, 0xA8849A], 2.0);
        f.steam(t, FLAG, (fx, foot), (-14.0, -4.0), 0.6, 7, [0xE8C4CC, 0xA8849A], 8.0);
        for (a, b) in [(0.06, 0.14), (0.13, 0.2), (0.84, 0.12), (0.9, 0.17)].into_iter().filter(|_| t > 8.7) {
            let (px, y, l) = (a * w.w + (t - 8.7) * 6.0, b * if w.chat { w.h } else { 70.0 }, 2.0 * (t * 9.0 + a * 50.0).sin());
            x.line(px - 4.0, y - l, px, y + 1.0, 0x5E3E5E);
            x.line(px, y + 1.0, px + 4.0, y - l, 0x5E3E5E);
        }
    }
    /// What's in the way in this land, over the one who meets it: `a` when they meet, (`left`, `top`) the window's corner.
    #[allow(clippy::too_many_arguments)]
    fn in_the_way(n: &Now, x: &mut Px, f: &mut Px, land: usize, a: f64, (left, top): At2, (cx, cy): At2, smash: bool) {
        let (t, c, px) = (n.t, n.c, cx + (a - n.t) * 16.0);
        let seen = |px: f64, by: f64| px < left + 80.0 + by && px > left - by;
        match land {
            0 => f.burst(falling(n, a + 0.32), a + 0.32, (cx, top + 70.0), 12, 24.0, &[0xBCE6F4, PURE], 0.5, 50.0, 6.0),
            // snow falls off a branch, sits there as a hat, and is shaken off
            1 => {
                if t > a - 0.42 && t < a {
                    let u = (t - a + 0.42) / 0.42;
                    let y = mix(top - 8.0, cy - 23.0, u * u);
                    f.oval(cx, y, 8.0, 4.0, PURE);
                    f.oval(cx + 3.0, y + 1.0, 4.0, 2.0, 0xD4E2F2);
                }
                if t >= a && t < a + 0.66 {
                    let o = if t > a + 0.42 { 0.8 * ((t - a) * 30.0).sin() } else { 0.0 };
                    f.oval(cx + o, cy - 24.0, 9.0, 4.0, PURE);
                    f.oval(cx + 3.0 + o, cy - 23.0, 4.0, 2.0, 0xD4E2F2);
                }
                f.burst(falling(n, a), a, (cx, cy - 22.0), 14, 30.0, &SNOW, 0.5, 50.0, 4.0);
                f.burst(falling(n, a + 0.64), a + 0.64, (cx, cy - 22.0), 34, 56.0, &[PURE, 0xD4E2F2, 0xB8CBE4], 0.8, 70.0, 14.0);
            }
            // a boulder: the smith breaks it, and there's a gem in it; the others jump
            2 => {
                let bx = if smash { px + 25.0 } else { px };
                if seen(bx, 14.0) && (!smash || t < a) {
                    let l: &[At2] = if smash { &[(-10.0, 2.0), (-9.0, -9.0), (-3.0, -15.0), (6.0, -13.0), (11.0, -4.0), (11.0, 2.0)] } else { &[(-7.0, 2.0), (-6.0, -5.0), (-1.0, -9.0), (5.0, -7.0), (7.0, 2.0)] };
                    f.plate(r(bx), top + 69.0, l, &tones(0x6A6484));
                    gem(f, r(bx) - 1.0, top + if smash { 60.0 } else { 64.0 }, 3.0, 0xC79BFF, c);
                }
                if smash {
                    f.burst(falling(n, a), a, (cx + 25.0, top + 60.0), 40, 62.0, &[0x6A6484, 0x9A94B4, 0xC79BFF, PURE], 0.8, 90.0, 22.0);
                    if t >= a {
                        let u = t - a;
                        let y = if u < 0.5 { top + 58.0 - 30.0 * (u * TAU).sin() + u * 8.0 } else { top + 62.0 };
                        gem(f, r((cx + 25.0 + u.min(0.5) * 20.0 - (u - 0.5).max(0.0) * 16.0).min(left + 74.0)), r(y), 5.0, 0xC79BFF, c);
                    }
                }
            }
            3 => f.burst(falling(n, a + 0.34), a + 0.34, (cx, top + 68.0), 24, 46.0, &[YELLOW, AMBER, EMBER], 0.8, 90.0, 33.0),
            // a mushroom that throws them up
            4 => {
                let low = keys(t, &[(a - 0.08, 0.0), (a, 5.0), (a + 0.12, -3.0), (a + 0.3, 1.0), (a + 0.5, 0.0)]);
                if seen(px, 16.0) {
                    let y = top + 68.0;
                    x.rect(px - 3.0, y - 9.0 + low, 6.0, 10.0 - low, 0xF1E6D0);
                    x.oval(px, y - 10.0 + low, 12.0 + low * 0.6, 6.0 - low * 0.4, 0xD8483E);
                    for (p, q) in [(-6.0, -1.0), (0.0, -4.0), (6.0, -1.0)] {
                        x.oval(px + p, y - 10.0 + low + q, 1.8, 1.4, 0xFFF1D8);
                    }
                }
                f.burst(falling(n, a), a, (cx, top + 58.0), 14, 34.0, &[0xFFF1A0, 0x7FE8FF], 0.6, 20.0, 3.0);
            }
            // a crab in a hurry
            5 => {
                let px = px + (a - t) * 8.0;
                if seen(px, 14.0) {
                    let (y, q) = (top + 74.0, (c * 16.0).sin());
                    f.oval(px, y - 3.0, 6.0, 4.0, FLAG_RED);
                    f.oval(px, y - 4.0, 4.0, 1.5, 0xFF9A84);
                    for s in [-1.0, 1.0] {
                        for j in 0..3 {
                            f.line(px + s * 4.0, y - 1.0, px + s * (7.0 + j as f64), y + 2.0 + q * if j % 2 != 0 { 1.0 } else { -1.0 }, 0xB8443E);
                        }
                        f.line_by(px + s * 5.0, y - 5.0, px + s * 9.0, y - 9.0, 0xB8443E, 2.0);
                        f.disc(px + s * 9.0, y - 10.0 - (c * 9.0).sin().abs() * 1.2, 2.4, FLAG_RED);
                        f.rect(px + s * 2.0 - 0.5, y - 9.0, 1.0, 3.0, PURE);
                        f.dot(px + s * 2.0 - 0.5, y - 9.0, 0x2A1A20);
                    }
                }
            }
            // a fat little cactus in flower
            6 => {
                if seen(px, 14.0) {
                    let y = top + 72.0;
                    f.oval(px, y - 5.0, 7.0, 6.0, 0x2E6E42);
                    f.oval(px - 0.5, y - 5.5, 6.0, 5.0, 0x5DB062);
                    for o in [-3.0, 0.0, 3.0] {
                        f.rect(px + o, y - 9.0, 1.0, 8.0, 0x2E6E42);
                        f.dot(px + o + 1.0, y - 7.0 + o.abs() * 0.5, PURE);
                    }
                    f.disc(px, y - 12.0, 2.6, 0xFF7FA8);
                    f.dot(px, y - 12.0, YELLOW);
                }
                f.burst(falling(n, a + 0.36), a + 0.36, (cx, top + 69.0), 20, 36.0, &[0xFAD898, 0xC89050], 0.6, 60.0, 41.0);
            }
            // a frog, which jumps as well
            _ => {
                let px = px + (a - t) * 6.0;
                if seen(px, 14.0) {
                    let y = top + 70.0 - 3.0 * hill(t, a + 0.3, a + 0.7);
                    f.oval(px, y - 3.0, 7.0, 4.0, 0x3E8F46);
                    f.oval(px, y - 1.5, 5.0, 2.0, 0xC8E89A);
                    for s in [-1.0, 1.0] {
                        f.oval(px + s * 6.0, y - 0.5, 3.0, 1.6, 0x2E6E42);
                        f.disc(px + s * 3.5, y - 7.0, 2.2, 0x6CBF60);
                        f.dot(px + s * 3.5, y - 7.0, 0x14201A);
                    }
                    if (c * 1.4).sin() > 0.2 {
                        f.oval(px, y, 3.0, 1.6 + (c * 9.0).sin().abs(), 0xF2F0B0);
                    }
                }
                f.burst(falling(n, a + 0.34), a + 0.34, (cx, top + 71.0), 16, 30.0, &[0xA8D0B8, PURE], 0.5, 60.0, 47.0);
            }
        }
    }
    fn snowing(n: &Now, f: &mut Px, (left, top): At2, (w, h): At2, many: f64, fallen: f64) {
        for i in upto(many) {
            let (x, y) = ((rnd(i) * w - n.c * 14.0 * (1.0 + rnd(i + 2.0))).rem_euclid(w), (rnd(i + 60.0) * h + n.c * 22.0 * (0.6 + rnd(i + 1.0))).rem_euclid(h));
            if y > fallen * h {
                f.rect(left + x, top + y, if i % 4.0 != 0.0 { 1.0 } else { 2.0 }, 1.0, PURE);
            }
        }
    }
    /// How long into its land one is that's met what's there at `a`, with its face at `cx`, and how far it has come.
    fn come(j: usize, a: f64, cx: f64, t: f64) -> At2 {
        let u = t.clamp(SETS_OFF, CLIMB) - a + [2.5, 4.0, 5.5, 7.0][j.min(3)] - if j < 4 { (cx - [34.0, 42.0, 40.0, 38.0][j]) / 16.0 } else { 0.0 };
        (u, 16.0 * (u - 0.5))
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], _: &[At2]) {
        let (t, here, all) = (n.t, on(n.t, END), together(w));
        // (what moves by itself goes on while the story waits)
        let more = n.c - n.t;
        let fallen = if t > CLIMB { ease((t - CLIMB) / 1.15) * 1.12 } else { 0.0 };
        let home = if w.n == 1 && !w.chat { 34.0 } else { 38.0 };
        if t > CLIMB {
            summit(n, w, x, f);
        }
        // the lands, and how they fall away
        if fallen < 1.1 && all {
            let low = r(fallen * w.h);
            x.with(|x| {
                x.only(0.0, low, w.w, w.h);
                x.shift(0.0, low);
                let one = |x: &mut Px, j: usize| {
                    if w.chat {
                        let u = t.clamp(SETS_OFF, CLIMB);
                        let s = (u - 0.5) * 34.0;
                        wide_land(j, x, (w.w, w.h), u + more, (s, s));
                    } else {
                        let (u, s) = come(j, IN_THE_WAY[j], home, t);
                        land(j, x, u, u + more, s);
                    }
                };
                let j = NEXT.iter().filter(|a| t > **a + 0.55).count();
                one(x, j);
                if let Some(a) = NEXT.get(j).filter(|a| t > **a) {
                    let v = (t - a) / 0.55;
                    let edge = r(w.w * (1.0 - v * v * (3.0 - 2.0 * v)));
                    x.with(|x| {
                        x.only(edge, 0.0, w.w, w.h);
                        one(x, j + 1);
                    });
                    let (c, lit) = [(0xE4EDF8, PURE), (0x2E2B40, 0x565270), (0x3A1E28, 0x6E3A34)][j];
                    for y in upto(w.h) {
                        let q = if w.chat { 5.0 } else { 3.0 } + 2.0 * (y * 0.35).sin() + 2.0 * rnd(y);
                        x.rect(edge - q, y, 2.0 * q, 1.0, c);
                        x.dot(edge - q, y, lit);
                    }
                }
            });
        } else if fallen < 1.0 {
            for (i, (a, b)) in w.cells.iter().enumerate() {
                let low = r(fallen * 80.0);
                let (u, s) = come(i, meets(i, w.n), home, t);
                x.with(|x| {
                    x.only(*a, b + low, 80.0, 80.0 - low);
                    x.shift(*a, b + low);
                    land(i, x, u, u + more, s);
                });
            }
        }
        if t > CLIMB && t < 8.9 {
            let (goes, high) = (1.0 - ease((t - 8.4) / 0.5), if all { w.h } else { 80.0 });
            for k in 0..if w.two { 2 } else { 1 } {
                let (long, top) = (wide(w, k), k as f64 * high);
                let edge = top + fallen * high;
                for i in upto(long / 8.0).filter(|_| fallen < 1.05) {
                    x.oval(rnd(i) * long + (t + i).sin() * 4.0, edge + rnd(i + 3.0) * 7.0 - 3.0, 9.0 + rnd(i + 6.0) * 8.0, 4.0, if i % 3.0 != 0.0 { 0xF4EEF6 } else { 0xD8C8DC });
                }
                for i in upto(long / 10.0) {
                    x.oval(rnd(i + 30.0) * long - (t - CLIMB) * 14.0, top + high - 4.0 + rnd(i + 9.0) * 5.0, (9.0 + rnd(i + 6.0) * 6.0) * goes * ease((t - CLIMB) / 0.5), 4.0, if i % 3.0 != 0.0 { 0xFFEFE4 } else { 0xE8C4CC });
                }
            }
        }
        if all {
            snowing(n, f, (0.0, 0.0), (w.w, w.h), w.w * w.h / 200.0 * near(t, NEXT[0] + 0.2, NEXT[1] + 0.1, 0.3), fallen);
        } else {
            snowing(n, f, w.cells[1], (80.0, 80.0), 34.0, fallen);
        }
        for i in 0..w.n {
            let s = stand(i, w, t);
            let (u, v) = s.at(here);
            let me = (w.cells[i].0 + u, w.cells[i].1 + v);
            part(w, i, x, f, |x, f| walker(n, w, i, me, s.air, here, x, f));
        }
        if t > 10.0 {
            let (s, drop, edge) = ("WE MADE IT", drop_in(t, 10.0, 3.0), Some(INK));
            let (px, y, p) = match (w.chat, w.n) {
                (true, 1) => (w.w / 2.0, 5.0, 2.0),
                (true, _) => (w.w / 2.0, 12.0, 4.0 * vast(w).floor()),
                (_, 1) => (42.0, 4.0, 1.0),
                (_, 3 | 6 | 7) => (120.0, 2.0, 2.0),
                (_, 4 | 8) => (seam(s, 160.0, 2.0), 2.0, 2.0),
                _ => (seam(s, 80.0, 2.0), 2.0, 2.0),
            };
            f.words(s, px, y, p, CREAM, edge, drop);
            // (beside the flag)
            let place = if w.chat { (px, y + 5.0 * p + 4.0) } else { (match w.n { 1 => 40.0, 4 => 134.0, 8 => 160.0, _ => 130.0 }, if w.n == 1 { 67.0 } else { 15.0 }) };
            number(f, n, 10.0, place, 2.0 * vast(w).floor(), INK);
        }
    }
    /// One of them on the way, with what's met there.
    #[allow(clippy::too_many_arguments)]
    fn walker(n: &Now, w: &World, i: usize, me: At2, air: f64, here: f64, x: &mut Px, f: &mut Px) {
        let (t, c, who, corner, (cx, cy)) = (n.t, n.c, role(i, w.n), w.cells[i], me);
        let (all, going) = (together(w), strides(t));
        if !all && t < CLIMB + 0.1 {
            in_the_way(n, x, f, i, meets(i, w.n), corner, me, true);
        } else if !w.chat && all && t < CLIMB {
            let j = NEXT.iter().filter(|a| t >= **a + 0.3).count();
            in_the_way(n, x, f, j, IN_THE_WAY[j], corner, me, false);
        }
        if w.chat {
            if i == w.n / 2 && t > 2.6 && t < 4.4 {
                in_the_way(n, x, f, 1, IN_THE_WAY[1] + after(i, w), corner, me, false);
            }
            for (j, cols) in [(0, [0xBCE6F4, 0x84D476]), (2, [0x8E98AC, 0xC79BFF]), (3, [YELLOW, AMBER])] {
                let a = IN_THE_WAY[j] + after(i, w) + 0.34;
                f.burst(t, a, (cx, w.h - 10.0), 10, 24.0, &cols, 0.5, 50.0, (i + j) as f64);
            }
        }
        // (they stand still while the story waits)
        let walks = (if t < CLIMB { going } else if t < 8.6 { 1.0 } else { 0.0 }) > 0.3 && n.at.held == 0.0;
        let step = if air > 3.0 { 0.5 } else { t * 7.0 + i as f64 * 0.8 };
        let foot = cy + 36.0 * K;
        for q in [-1.0, 1.0] {
            let a = step + if q > 0.0 { PI } else { 0.0 };
            let (o, up) = if walks { (5.0 * K * a.cos(), (-a.sin()).max(0.0) * 3.0 * K) } else { (q * 5.0 * K, 0.0) };
            x.rect(cx + o - 2.0 * K, foot - 7.0 * K - up, 4.0 * K, 7.0 * K, PIPE);
            x.rect(cx + o - 2.0 * K, foot - up - 1.0, 6.0 * K, 2.0, 0x5E4430);
        }
        let wave = near(t, 9.95, END - 0.1, 0.25);
        hero(x, f, me, K, who, (20.0, r(mix(-4.0, 4.0, ease((t - 8.6) / 0.5)))), false);
        let hand = |f: &mut Px, x: f64, y: f64| hold(f, me, K, (x, y), who.hue());
        let waves = |f: &mut Px, side: f64| {
            if wave > 0.05 {
                hand(f, cx + side * 20.0 + 2.0 * (t * 11.0).sin(), cy + mix(18.0, 1.0, wave));
            }
        };
        let planted = if t < CLIMB { 2.0 * (t * 7.0).sin().max(0.0) } else { 0.0 };
        match who {
            Wizard => {
                staff(f, (cx + 22.0, cy - 21.0 - planted), (cx + 22.0, cy + 29.0 - planted), 0xFFF1B8, 2.0);
                hand(f, cx + 22.0, cy + 14.0 - planted);
            }
            Archer => waves(f, 1.0),
            Smith => {
                let a = meets(i, w.n);
                let hits = if all { 0.0 } else { keys(t, &[(a - 0.65, 0.0), (a - 0.2, -1.3), (a, 1.45), (a + 0.2, 1.3), (a + 0.55, 0.0)]) };
                hammer(f, (cx + 24.0, cy + 12.0), K, 0.3 + 0.12 * (t * 7.0).sin() * going + hits - 0.3 * wave * (t * 9.0).sin());
                hand(f, cx + 23.0, cy + 13.0);
            }
            Wanderer => {
                f.line_by(cx + 22.0, cy - 6.0 - planted, cx + 21.0, cy + 28.0 - planted, 0xB08050, 2.0);
                hand(f, cx + 22.0, cy + 14.0 - planted);
                waves(f, -1.0);
            }
            Bard => {
                f.disc(cx + 3.0 * K + 3.5 * (c * 18.0).sin(), cy + 25.0 * K, 2.0, FACE);
                for j in (0..3).filter(|_| here > 0.8) {
                    let v = (c * 0.6 + j as f64 / 3.0).rem_euclid(1.0);
                    if v < 0.85 {
                        note(f, cx + 20.0 + v * 14.0 + 2.0 * (v * 9.0).sin(), cy + 8.0 - v * 26.0, NOTES[j]);
                    }
                }
            }
            Scout => {
                hand(f, cx + 18.0, cy + 13.0);
                spyglass(f, (cx + 16.0, cy + 12.0 - 1.5 * (t * 3.5).sin().abs()), K);
                waves(f, -1.0);
            }
            Healer => {
                let (hx, hy) = (cx + 21.0 + (c * 3.5).sin(), cy + 9.0 - 10.0 * wave);
                x.glow(hx, hy + 8.0, r(9.0 + (c * 4.0).sin()) as i32, 0x9CF0D0, 0.6);
                lantern(f, hx, hy);
                hand(f, hx, hy);
            }
            // (it's always time for a bite)
            Cook => {
                let (hx, hy, toss) = (cx + 16.0, cy + 14.0 - 4.0 * wave, (c * 0.9).rem_euclid(1.0));
                pan(f, (hx, hy), 1.0, 0.2);
                f.oval(hx + 14.0, hy - 5.0 - 13.0 * (PI * toss).sin(), 4.0, 0.8 + 2.4 * (toss * TAU).sin().abs(), 0xE8B060);
                hand(f, hx, hy);
            }
            Hooded => {}
        }
    }
}
pub use walk::{SCENE as WALK, TALE as WALK_TALE};

#[cfg(test)]
mod tests {
    use super::super::tale::tests::{no_flicker, same_as_film, sound_and_whole};
    use super::*;
    #[test]
    fn tale_road_ring() {
        same_as_film("L1", &RING_TALE);
        sound_and_whole(&RING, &RING_TALE);
        no_flicker(RING.name, &RING_TALE, RING.len);
    }
    #[test]
    fn tale_road_bridge() {
        same_as_film("L2", &BRIDGE_TALE);
        sound_and_whole(&BRIDGE, &BRIDGE_TALE);
        no_flicker(BRIDGE.name, &BRIDGE_TALE, BRIDGE.len);
    }
    #[test]
    fn tale_road_beacons() {
        same_as_film("L5", &BEACONS_TALE);
        sound_and_whole(&BEACONS, &BEACONS_TALE);
        no_flicker(BEACONS.name, &BEACONS_TALE, BEACONS.len);
    }
    #[test]
    fn tale_road_walk() {
        same_as_film("L6", &WALK_TALE);
        sound_and_whole(&WALK, &WALK_TALE);
        no_flicker(WALK.name, &WALK_TALE, WALK.len);
    }
}
