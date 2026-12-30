//! What comes down from the sky, or goes up into it.

use super::*;
use crate::grp::update::pen::blend;
use Fill::*;

/// A parachute's cloth: `w` to each side and `h` high, over (0, 0).
pub fn canopy(g: &mut Ink, w: f32, h: f32, col: u32) {
    const N: i32 = 7;
    let to = |i: i32| ((i as f32 / N as f32 * 2.0 - 1.0) * PI / 2.0).sin() * w;
    for i in 0..N {
        let (a, b) = (to(i), to(i + 1));
        g.shape(|p| {
            p.move_to(0.0, -h);
            p.cubic_to(a * 0.75, -h, a, -h * 0.45, a, 0.0);
            p.quad_to((a + b) / 2.0, -h * 0.13, b, 0.0);
            p.cubic_to(b, -h * 0.45, b * 0.75, -h, 0.0, -h);
            p.close();
        }, One(if i % 2 == 1 { 0xF4F5FB } else { col }), No, 0.0);
    }
    g.shape(|p| {
        p.move_to(-w, 0.0);
        p.cubic_to(-w, -h * 1.33, w, -h * 1.33, w, 0.0);
        p.close();
    }, LineSee([-w, 0.0, w, 0.0], &[(0xFFFFFF, 0.22), (0xFFFFFF, 0.0), (0x0A0F32, 0.38)]), No, 0.0);
}
/// The whole parachute, over a window with its middle at (0, 0): `open` of the way open, and `gone` of the way folded up
/// beside it once it has landed.
pub fn chute(g: &mut Ink, open: f32, gone: f32, col: u32) {
    let y = mix(-150.0, -222.0, open) + gone * 96.0;
    let (w, h) = (112.0 * mix(0.12, 1.0, open) * (1.0 - 0.25 * gone), 78.0 * mix(0.5, 1.0, open) * (1.0 - 0.8 * gone));
    g.on(gone * 22.0, 0.0, 0.0, 1.0, (1.0 - ease((gone - 0.35) / 0.65)) * (open * 4.0).min(1.0), |g| {
        for q in [-1.0, -0.33, 0.33, 1.0] {
            g.shape(|p| {
                p.move_to(q * w * 0.98, y);
                p.quad_to(q * w * 0.8, (y - 125.0) / 2.0 + 8.0 * gone * q, q * 92.0 - gone * 22.0, -125.0);
            }, No, See(0xE2E8F6, 0.85), 1.6);
        }
        g.on(0.0, y, 0.0, 1.0, 1.0, |g| canopy(g, w, h, col));
    });
}
/// A balloon on a string from the top of a window, `k` of the way blown up.
pub fn balloon(g: &mut Ink, t: f32, i: usize, k: f32, col: u32) {
    let (y, w) = (-125.0 - 78.0 * k, 5.0 * (t * 3.0).sin());
    g.shape(|p| {
        p.move_to(0.0, -125.0);
        p.cubic_to(w, -125.0 - 25.0 * k, -w, -125.0 - 40.0 * k, 0.0, y + 36.0 * k);
    }, No, See(0xEBEEF8, 0.9), 1.8);
    g.on(0.0, y, 0.03 * (t * 2.6 + i as f32).sin(), k, 1.0, |g| {
        let dark = |k| blend(col, 0x1B1B4A, k);
        g.fill("M0 40C-16 30-36 12-36-12C-36-52 36-52 36-12C36 12 16 30 0 40Z", Round([-10.0, -18.0, 54.0], &[(blend(col, 0xFFFFFF, 0.55), 1.0), (col, 1.0), (dark(0.35), 1.0)]));
        g.fill("M-5 44L5 44L0 37Z", One(dark(0.3)));
        g.on(-14.0, -22.0, 0.5, 1.0, 1.0, |g| g.oval(0.0, 0.0, 6.0, 10.0, See(0xFFFFFF, 0.6)));
    });
}
/// A small aeroplane with its propeller going, facing right. (0, 0) is under the middle of it.
pub fn aeroplane(g: &mut Ink, t: f32) {
    g.on(0.0, -34.0, 0.0, 1.0, 1.0, |g| {
        // the tail, the body, the stripe along it, and the wing
        g.fill("M-150-34Q-176-92-190-96L-160-98Q-134-80-104-40Z", Line([0.0, -98.0, 0.0, -34.0], &[0x8A70FF, 0x5A3FD6]));
        g.fill("M-172-30C-120-46-90-46-60-46L82-46C132-46 158-34 160-14C158 8 120 18 60 18C-40 18-120-2-172-30Z", Line([0.0, -46.0, 0.0, 18.0], &[0xFFFFFF, 0xE4E9F5, 0xA9B4CD]));
        g.fill("M-166-27C-60-12 60-10 160-16C160-10 158-6 154-3C60 4-60-2-150-20Z", One(0x6D50F0));
        g.round([-196.0, -42.0, 58.0, 9.0], 4.5, Line([0.0, -42.0, 0.0, -33.0], &[0x9A84FF, 0x5A3FD6]), No, 0.0);
        g.fill("M-34 2L58 2Q66 10 54 13L-62 22Q-66 10-34 2Z", Line([0.0, 0.0, 0.0, 22.0], &[0xF6F8FD, 0xB3BDD4]));
        g.line("M-70-46Q10-38 88-46", One(0x59617A), 4.0);
        g.fill("M86-46Q100-66 94-76L88-76Q88-60 72-46Z", See(0xBEE1FF, 0.55));
        g.oval(163.0, -15.0, 10.0, 12.0, One(0xE9685F));
        let f = 0.55 + 0.25 * (t * 70.0).sin();
        g.oval(170.0, -15.0, 5.0, 48.0, See(0xE1E8F8, 0.30 * f + 0.08));
        g.oval(170.0, -15.0, 3.0, 48.0 * (t * 41.0).cos().abs() + 2.0, See(0xEBF0FC, 0.55));
    });
}
/// A small jet of a display team, facing right.
pub fn jet(g: &mut Ink, col: u32) {
    let (dark, light) = (|k| blend(col, 0x141A3A, k), blend(col, 0xFFFFFF, 0.25));
    g.fill("M-62-6L-84-40L-64-40L-24-10Z", Line([0.0, -40.0, 0.0, -6.0], &[col, dark(0.35)]));
    g.fill("M-78-8C-30-16 20-16 46-11Q80-5 100 2C60 12-20 14-78 8Z", Line([0.0, -16.0, 0.0, 13.0], &[0xFFFFFF, 0xDDE3F0, 0x98A4BF]));
    g.fill("M18-14Q40-27 62-8Q40-8 18-14Z", Line([18.0, -24.0, 62.0, -6.0], &[0xBFE6FF, 0x4C79B8]));
    g.fill("M28 3L-44 30L-62 28L-30 3Z", Line([0.0, 3.0, 0.0, 30.0], &[light, dark(0.25)]));
    g.round([-86.0, -7.0, 12.0, 14.0], 4.0, One(0x4B546E), No, 0.0);
}
/// A helicopter, facing right. (0, 0) is at the foot of it, where a line comes out.
pub fn helicopter(g: &mut Ink, t: f32) {
    // the boom, the fin and the little rotor
    g.fill("M-60-52L-176-62L-178-52L-60-22Z", Line([0.0, -62.0, 0.0, -22.0], &[0xF2F5FC, 0xA9B4CD]));
    g.fill("M-166-58Q-182-92-194-94L-176-96Q-160-84-150-58Z", Line([0.0, -96.0, 0.0, -58.0], &[0x8A70FF, 0x5A3FD6]));
    g.oval(-184.0, -72.0, 20.0, 20.0, See(0xE1E8F8, 0.16));
    g.on(-184.0, -72.0, t * 31.0, 1.0, 1.0, |g| g.line("M-19 0L19 0", See(0xEBF0FC, 0.6), 3.0));
    // the cabin and its windows
    g.fill("M-78-34C-76-74-30-80 14-78C62-76 92-44 92-24C92-4 60 0 20 0L-30 0C-62 0-78-12-78-34Z", Line([0.0, -78.0, 0.0, 0.0], &[0xFFFFFF, 0xE4E9F5, 0xA3AEC8]));
    g.fill("M30-70C62-66 84-44 86-28L34-28Q28-50 30-70Z", Line([30.0, -70.0, 86.0, -28.0], &[0xCDEBFF, 0x5C8BC8]));
    g.round([-34.0, -62.0, 48.0, 30.0], 7.0, Line([0.0, -62.0, 0.0, -32.0], &[0xCDEBFF, 0x6C97D0]), No, 0.0);
    g.fill("M-77-24C-20-14 50-14 91-20C90-13 86-9 80-7C30-3-30-3-66-10Z", One(0x6D50F0));
    g.line("M-34 0L-38 16M36 0L32 16M-66 16L62 16Q74 16 78 8", One(0x7C869E), 4.0);
    // the rotor
    g.round([-8.0, -98.0, 16.0, 22.0], 4.0, One(0x59617A), No, 0.0);
    g.oval(0.0, -99.0, 158.0, 6.0, See(0xE1E8F8, 0.22));
    let k = 156.0 * (t * 37.0).cos();
    g.along(&[(-k, -99.0), (k, -99.0)], See(0xF0F4FE, 0.65), 4.0);
}
/// A puff of `n` soft balls of smoke, `far` wide.
pub fn cloud(g: &mut Ink, x: f32, y: f32, t: f32, a: f32, n: usize, far: f32) {
    let u = (t - a) / 1.45;
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let (k, f) = (1.0 - (1.0 - u).powf(3.4), (u * 14.0).min(1.0) * (1.0 - ease((u - 0.12) / 0.88)));
    for j in 0..n {
        let (s, c) = (j as f32 / n as f32 * TAU * 3.0 + any(j, n) * 0.8).sin_cos();
        let d = far * k * (0.15 + 0.95 * any(j, 3));
        let (x, y) = (x + c * d * 1.35, y + s * d * 0.5 - 34.0 * u * any(j, 5));
        let r = far * (0.40 + 0.30 * any(j, 9)) * (0.45 + 0.75 * k);
        let (one, two) = if j % 3 > 0 { (0xFAF8FC, 0xF2F0FA) } else { (0xDEE0F2, 0xD0D4EC) };
        g.oval(x, y, r, r, Round([x, y - r * 0.12, r], &[(one, 0.62 * f), (two, 0.42 * f), (0xD6DAF0, 0.13 * f), (0xD2D7F0, 0.0)]));
    }
}
/// Stars that fly out from where one has landed.
pub fn stars(g: &mut Ink, x: f32, y: f32, t: f32, a: f32) {
    let u = (t - a) / 0.7;
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let star: [(f32, f32); 10] = std::array::from_fn(|m| {
        let ((s, c), v) = ((m as f32 * TAU / 10.0).sin_cos(), if m % 2 == 1 { 4.0 } else { 9.5 });
        (c * v, s * v)
    });
    for j in 0..12 {
        let turn = j as f32 / 12.0 * TAU + 0.2;
        let ((s, c), d) = (turn.sin_cos(), 60.0 + 170.0 * (1.0 - (1.0 - u).powf(2.6)));
        g.on(x + c * d * 1.15, y + s * d * 0.8 + 40.0 * u * u, turn + u * 3.0, 1.0 - u * 0.5, 1.0 - ease((u - 0.45) / 0.55), |g| g.poly(&star, One([0xFFDB6B, 0xFF8FBC, 0x6FE3F0][j % 3])));
    }
}
