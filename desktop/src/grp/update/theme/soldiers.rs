//! Soldiers. Hold The Line: night goggles down, a bug drone shot at every quarter, then a flare, and help flies in. The Night
//! Drop: out of the plane together, a parachute at every quarter, they land as one, and the wall comes down.

use super::gear::{face, flyer, goggles, helmet, robe};
use super::kit::*;
use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, put, show, tune};

const STEEL: C = 0x23262C;
const NIGHT: C = 0x0E1626;
const STARS: C = 0x8FA3C4;
const CREAM: C = 0xFFF6D0;
const ALARM: C = 0xFF5A4A;
const WON: [f64; 7] = [392.0, 392.0, 523.0, 0.0, 523.0, 659.0, 784.0];
const CORNERS: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];

fn helicopter(x: &mut Px, px: f64, y: f64, c: f64) {
    const HULL: C = 0x2E3A36;
    const SKID: C = 0x59655E;
    let w = (c * 40.0).sin().abs() * 20.0 + 4.0;
    for (a, b, w, h, c) in [
        (-12.0, -5.0, 20.0, 10.0, HULL), (-9.0, -7.0, 14.0, 3.0, HULL), (-11.0, -3.0, 7.0, 5.0, 0x9FD8E8), (8.0, -3.0, 17.0, 3.0, 0x263029), (24.0, -8.0, 2.0, 8.0, 0x263029),
        (-9.0, 6.0, 16.0, 1.0, SKID), (-7.0, 4.0, 1.0, 2.0, SKID), (4.0, 4.0, 1.0, 2.0, SKID), (-2.0, -10.0, 2.0, 3.0, SKID), (-1.0 - w, -11.0, 2.0 * w, 1.0, 0xAEB8C8),
    ] {
        x.rect(px + a, y + b, w, h, c);
    }
    if (c * 9.0).sin() > 0.0 {
        x.rect(px + 23.0, y - 9.0, 2.0, 2.0, ALARM);
    }
}
/// A parachute with its top at `y`, `k` of the way open.
fn chute(f: &mut Px, cx: f64, y: f64, c: C, k: f64) {
    if k <= 0.0 {
        return;
    }
    let (w, h, pale) = (34.0 * k, 17.0 * k, light(c, 0.65));
    for j in 0..h.ceil() as i32 {
        let j = j as f64;
        let q = w * (1.0 - (1.0 - j / h).powi(2)).sqrt();
        let mut i = -q;
        while i < q {
            let stripe = ((i / w + 1.0) * 3.5) as i32;
            f.dot(cx + i, y + j, if stripe % 2 != 0 { c } else { pale });
            i += 1.0;
        }
    }
    for i in -3..=3 {
        f.oval(cx + i as f64 / 3.0 * w * 0.95, y + h, 2.4 * k, 2.0 * k, NIGHT);
    }
}

// --------------------------------------------------------------------------- hold the line ---

mod line {
    use super::*;
    const FULL: f64 = 7.0;
    const FLARE: f64 = 7.5;
    /// the flare is up, and the crate is down
    const LIT: f64 = 7.95;
    const CRATE: f64 = 9.55;
    const END: f64 = 11.8;
    const Q: [f64; 4] = [2.4, 3.9, 5.4, FULL];
    /// where each drone is when it's hit
    const AT: [(f64, f64); 4] = [(16.0, 16.0), (63.0, 20.0), (24.0, 26.0), (50.0, 12.0)];
    const GREEN: C = 0x2FBF62;
    pub const FILM: Film = Film { end: END, shake, eyes, paint, over: None };
    // (it waits with a drone caught in its sights)
    pub const SCENE: Scene = Scene {
        name: "Soldiers", cells: row, few: 1, many: 1, best: 1, len: 12.5, win: 10.7,
        gates: |_| vec![(25, 2.2), (50, 3.7), (75, 5.2)], rest: 6.8, bar: (0.2, 7.3),
        label: "HOLDING", lab: 0x6BFF9A, col: |_, _| 0x4FB86A, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn shake(t: f64) -> f64 {
        Q.iter().map(|a| jolt(t, *a, 1.5, 8.0)).sum::<f64>() + jolt(t, CRATE, 1.5, 6.0) + if t > 8.3 && t < 9.4 { 0.4 } else { 0.0 }
    }
    fn goggled(t: f64) -> bool {
        t > 1.35 && t < 7.75
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![(1300.0, 1200.0, 2400.0, 120.0, 0.14, Square), (1420.0, 2400.0, 2400.0, 200.0, 0.06, Sine)];
        // a heart beating
        for i in 0..9 {
            let a = 800.0 + i as f64 * 800.0;
            s.extend([(a, 90.0, 90.0, 90.0, 0.12, Sine), (a + 160.0, 90.0, 90.0, 70.0, 0.09, Sine)]);
        }
        for (i, a) in Q.iter().enumerate() {
            let (i, a) = (i as f64 * 20.0, a * 1000.0);
            s.extend((0..9).map(|j| (a - 1000.0 + j as f64 * 85.0, 190.0 + i, 210.0 + i, 80.0, 0.05, Square)));
            s.extend((0..4).map(|j| (a - 600.0 + j as f64 * 110.0, 1760.0, 1760.0, 45.0, 0.11, Square)));
            s.extend([(a - 140.0, 1700.0, 300.0, 140.0, 0.3, Hiss), (a, 800.0, 90.0, 340.0, 0.32, Hiss), (a, 130.0, 45.0, 300.0, 0.28, Sine), (a + 60.0, 2093.0, 2093.0, 60.0, 0.12, Square)]);
        }
        s.extend([(FLARE * 1000.0, 400.0, 1800.0, 420.0, 0.16, Hiss), (LIT * 1000.0, 1200.0, 300.0, 200.0, 0.2, Hiss)]);
        for i in 0..34 {
            let n = i as f64;
            s.push((8000.0 + n * 85.0, 95.0, 60.0, 60.0, 0.14 * (n / 8.0).min(1.0) * if i > 24 { (34.0 - n) / 10.0 } else { 1.0 }, Hiss));
        }
        s.extend([(CRATE * 1000.0, 300.0, 70.0, 240.0, 0.3, Hiss), (CRATE * 1000.0, 110.0, 50.0, 240.0, 0.26, Sine)]);
        s.extend(tune(9.85, &WON, 0.12, 110.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.5);
        e.y = on * 52.0;
        if goggled(t) {
            e.col = Some((0x8CFFB0, 1.0));
        }
        if let Some(i) = Q.iter().position(|a| t < a + 0.12).filter(|_| t > 1.2) {
            let a = Q[i];
            let k = keys(t, &[(a - 1.0, 0.0), (a - 0.75, 1.0), (a - 0.02, 1.0), (a + 0.1, 0.0)]);
            e.x += on * k * (AT[i].0 - 40.0) * 0.45;
            e.y -= on * k * 7.0;
            e.open *= 1.0 - 0.4 * k;
        }
        // each shot kicks a little
        e.y += on * Q.iter().map(|a| jolt(t, a - 0.14, 5.0, 14.0)).sum::<f64>();
        if t > FLARE && t < 9.6 {
            e.y -= on * 9.0 * ease((t - FLARE) / 0.2) * (1.0 - ease((t - 9.4) / 0.2));
        }
        e.blink(t, 7.72);
        e.joyful(t, 10.75, END - 0.35, 6.0);
        vec![e]
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, (cx, cy)) = (n.t, n.c, mid[0]);
        let flare = if t > LIT { ((t - LIT) / 0.1).min(1.0) * (1.0 - (t - LIT) * 0.4).max(0.35) } else { 0.0 };
        let dawn = ease((t - 9.3) / 1.2);
        town(x, t, c, flare, dawn);
        for (i, a) in Q.iter().enumerate() {
            drone(x, f, t - a, c, i, (cx, cy));
        }
        if t > FLARE && t < LIT {
            for i in 0..8 {
                let q = (t - FLARE) / 0.45 - i as f64 * 0.05;
                if q > 0.0 {
                    f.rect(cx + 18.0 + 4.0 * q, mix(cy, 4.0, q), 2.0, 2.0, if i > 0 { 0xFF8A6A } else { PURE });
                }
            }
        }
        if flare > 0.0 && t < 10.2 {
            let y = 5.0 + (t - LIT) * 3.0;
            x.disc(cx + 23.0, y, 3.0, PURE);
            x.spark(cx + 23.0, y, r(5.0 + 2.0 * (c * 30.0).sin()), 0xFF8A6A);
        }
        if t > 8.2 {
            let px = if t < 9.9 { mix(100.0, 40.0, ease((t - 8.2) / 0.9)) } else { mix(40.0, -40.0, ease((t - 9.9) / 0.9)) };
            if px > -36.0 {
                helicopter(x, px, 12.0 + 1.5 * (c * 3.0).sin(), c);
            }
        }
        // us, with the blaster and the aerial
        f.stamp(&robe(0x3C4A38, 1.0), cx, cy + 11.0);
        face(x, cx, cy, 32.0);
        f.stamp(&helmet(0x5E6E4E), cx, cy);
        goggles(f, cx, cy, 0.0, 0x6BFF9A);
        if t > 0.8 && t < 9.0 {
            let up = if t < FLARE { 0.0 } else { 2.4 };
            for i in 0..4 {
                let i = i as f64;
                f.rect(cx + 12.0 + i, cy + 14.0 - i * 3.0 - up, 5.0, 4.0, 0x2B3330);
            }
            f.rect(cx + 15.0, cy - 3.0 - up, 3.0, 8.0, 0x414B47);
        }
        if Q.iter().any(|a| t > a - 0.14 && t < a - 0.04) {
            f.disc(cx + 17.0, cy - 5.0, 4.0, 0xFFF1B8);
        }
        f.line(cx - 17.0, cy + 16.0, cx - 21.0, cy - 24.0, STEEL);
        f.rect(cx - 22.0, cy - 26.0, 2.0, 2.0, if (c * 6.0).sin() > 0.0 { ALARM } else { 0x5A2A2A });
        // sandbags, and the crate on them
        for j in 0..2 {
            for i in 0..8 {
                let (px, y) = ((i * 11 - 6 + j * 5) as f64, (67 + j * 6) as f64);
                f.rect(px, y, 10.0, 5.0, blend(0x7A6E52, 0xB08A66, dawn));
                f.rect(px + 1.0, y - 1.0, 8.0, 1.0, blend(0xA09270, 0xE0B488, dawn));
                f.rect(px, y + 5.0, 10.0, 1.0, 0x3A3424);
            }
        }
        if t > 8.95 {
            let u = cl((t - 8.95) / 0.6);
            let (px, y) = (if t > CRATE { 14.0 } else { mix(40.0, 14.0, u) }, mix(20.0, 68.0, u * u));
            chute(f, px, y - 32.0, 0xE9685F, if t < CRATE { ease((t - 9.0) / 0.2) } else { 1.0 - (t - CRATE) * 3.0 });
            f.rect(px - 8.0, y - 11.0, 16.0, 11.0, 0x6E7A4E);
            f.rect(px - 8.0, y - 11.0, 16.0, 1.0, 0xA8B47E);
            f.rect(px - 8.0, y - 6.0, 16.0, 1.0, 0x454E30);
            f.spark(px, y - 8.0, 2.0, 0xF1F5DC);
        }
        if goggled(t) {
            all_green(x, f, t, c);
        }
        if t > 10.7 {
            f.words("LINE HELD", 40.0, 4.0, 1.0, 0xFFF1D6, Some(0x1C2432), drop_in(t, 10.7, 3.0));
            if t > 11.05 {
                f.words(n.new(), 40.0, 12.0, 2.0, PURE, Some(0x1C2432), flat);
            }
        }
    }
    /// The sky, red while the flare is up and then dawn, with the town dark before it.
    fn town(x: &mut Px, t: f64, c: f64, flare: f64, dawn: f64) {
        const DARK: [C; 6] = [0x0A1020, 0x0E1628, 0x131D32, 0x19263D, 0x213149, 0x2B3D55];
        const DAWN: [C; 6] = [0x2E3560, 0x4B4474, 0x7A5680, 0xB56E7E, 0xE8906E, 0xFFC47E];
        let sky: [C; 6] = std::array::from_fn(|i| blend(blend(DARK[i], 0xC9544A, flare * 0.35), DAWN[i], dawn));
        x.bands(80.0, 0.0, 60.0, &sky);
        for i in 0..26 {
            x.dot(rnd(i as f64) * 80.0, rnd(i as f64 + 30.0) * 30.0, if dawn > 0.6 { 0x7A5680 } else { STARS });
        }
        let (wall, pane) = (blend(0x1A2234, 0x5A4058, dawn), blend(0x0C111C, 0x3A2A40, dawn));
        for (a, w, h) in [(-2i32, 16.0, 26.0), (14, 10.0, 18.0), (54, 13.0, 22.0), (66, 18.0, 32.0)] {
            let left = a as f64;
            x.rect(left, 60.0 - h, w, h, wall);
            for j in 0..(h / 6.0 - 1.0f64).ceil() as i32 {
                for i in 0..(w / 5.0 - 1.0f64).ceil() as i32 {
                    if rnd((a + i * 3 + j * 7) as f64) > 0.55 {
                        x.rect(left + 2.0 + i as f64 * 5.0, 62.0 - h + j as f64 * 6.0, 2.0, 3.0, pane);
                    }
                }
            }
            x.rect(left + w * 0.4, 57.0 - h, w * 0.4, 3.0, wall);
        }
        if t < 7.8 {
            // a searchlight, to and fro
            let s = ((c * 0.8).sin() * 0.5).sin();
            for i in 0..46 {
                let n = i as f64;
                let mut k = -n * 0.14;
                while k < n * 0.14 {
                    if (i + r(k) as i32) % 2 == 0 {
                        x.dot(60.0 + s * n * 1.1 + k, 56.0 - n * 1.2, 0x3E5270);
                    }
                    k += 2.0;
                }
            }
        }
        x.rect(0.0, 58.0, 80.0, 22.0, blend(0x1C2432, 0x5E4A4A, dawn));
    }
    /// Drone `i`, `u` after it's hit: it flies in, the sights close on it, one shot, and it's gone.
    fn drone(x: &mut Px, f: &mut Px, u: f64, c: f64, i: usize, (cx, cy): (f64, f64)) {
        let (px, y) = AT[i];
        if u > -1.05 && u < 0.0 {
            let k = ease((u + 1.05) / 0.5);
            let (dx, dy) = (mix(if px < 40.0 { -10.0 } else { 90.0 }, px, k) + 2.0 * (c * 9.0).sin(), y + 2.0 * (c * 7.0).cos());
            flyer(x, dx, dy, 0x8A93A8, c, 1.15);
            if u > -0.62 {
                let q = cl((u + 0.62) / 0.35);
                let rad = mix(16.0, 8.0, q);
                for (a, b) in CORNERS {
                    f.rect(dx + a * rad - if a > 0.0 { 3.0 } else { 0.0 }, dy + b * rad, 4.0, 1.0, ALARM);
                    f.rect(dx + a * rad, dy + b * rad - if b > 0.0 { 3.0 } else { 0.0 }, 1.0, 4.0, ALARM);
                }
                if q >= 1.0 {
                    f.rect(dx, dy - rad - 3.0, 1.0, 2.0, ALARM);
                }
            }
            if u > -0.14 {
                let q = (u + 0.14) / 0.14;
                let (a, b) = (mix(cx + 16.0, dx, q), mix(cy - 2.0, dy, q));
                f.line_by(mix(cx + 16.0, a, 0.6), mix(cy - 2.0, b, 0.6), a, b, 0xFFF1B8, 2.0);
            }
        }
        if (0.0..0.8).contains(&u) {
            if u < 0.09 {
                f.disc(px, y, 12.0, PURE);
            }
            f.burst(u, 0.0, (px, y), 30, 50.0, &[0xFFE08A, 0xFF9E5E, 0x8A93A8, 0x4FC3F7], 0.75, 46.0, i as f64 * 19.0);
            if u < 0.35 {
                for (a, b) in CORNERS {
                    f.line(px + a * 4.0, y + b * 4.0, px + a * 8.0, y + b * 8.0, PURE);
                }
            }
            f.words("+100", px, y - 4.0 - 12.0 * u, 1.0, 0xFFE08A, Some(NIGHT), flat);
        }
    }
    /// As it is through the goggles.
    fn all_green(x: &mut Px, f: &mut Px, t: f64, c: f64) {
        x.tint(GREEN);
        f.with(|f| {
            f.atop();
            f.alpha(0.42);
            f.rect(0.0, 0.0, 80.0, 80.0, GREEN);
        });
        for j in (0..80).step_by(3) {
            f.rect_a(0.0, j as f64, 80.0, 1.0, 0x001408, 0.22);
        }
        let now = (c * 20.0).floor();
        for i in 0..40 {
            let i = i as f64;
            f.rect_a(rnd(i + now) * 80.0, rnd(i * 3.0 + now) * 80.0, 1.0, 1.0, 0xA0FFBE, 0.35);
        }
        // they come on, and go off, with a flash
        let flash = if t < 1.55 { 0.8 * (1.0 - (t - 1.35) / 0.2) } else { 0.7 * ((t - 7.62) / 0.13) };
        f.rect_a(0.0, 0.0, 80.0, 80.0, 0x96FFB4, flash);
        f.rect(4.0, 4.0, 2.0, 2.0, if (c * 6.0).sin() > 0.0 { ALARM } else { 0x123018 });
    }
}

// -------------------------------------------------------------------------- the night drop ---

mod drop {
    use super::*;
    const FULL: f64 = 7.0;
    const JUMP: f64 = 1.55;
    const LAND: f64 = 7.35;
    const BOOM: f64 = 9.0;
    const END: f64 = 12.1;
    const CHUTES: [C; 8] = [0x40B89A, 0xE8E2D0, 0xE9A23B, 0x5B8FE0, 0xE9685F, 0xA98AE0, 0xF2E27A, 0x7FD4FF];
    const HELMETS: [C; 8] = [0x4E6E5E, 0x5E6470, 0x7A6A46, 0x465A7E, 0x7A4E48, 0x5C4E7A, 0x6E6E42, 0x46707E];
    const SMOKE: [C; 2] = [0x8A8A9A, 0x5E5E70];
    const BRICK: C = 0x4E5868;
    const EDGE: C = 0x6E7A8E;
    /// The film's own, with four. `film` has the shaking for any other number: there's a jerk for each parachute.
    pub const FILM: Film = Film { end: END, shake: shake::<4>, eyes, paint, over: None };
    fn film(many: usize) -> Film {
        const SHAKES: [fn(f64) -> f64; 7] = [shake::<2>, shake::<3>, shake::<4>, shake::<5>, shake::<6>, shake::<7>, shake::<8>];
        Film { shake: SHAKES[many.clamp(2, 8) - 2], ..FILM }
    }
    /// When each parachute opens.
    fn opens(many: usize) -> Vec<f64> {
        turns(&[2.6, 4.0, 5.4, FULL], many)
    }
    // (it waits as they fall, just before the next parachute: even with eight the one before is all open by then)
    pub const SCENE: Scene = Scene {
        name: "Soldiers", cells: row, few: 2, many: 8, best: 4, len: 12.8, win: 10.9,
        gates: |n| gates(&opens(n), 0.12), rest: 6.88, bar: (0.2, 7.25),
        label: "DROPPING", lab: 0x9FD8E8, col: |_, _| 0x4FA3D8, num: WHITE,
        script: |t, n| quarters(t as f64, &opens(n)) as f32, view: |t, n| along(t, n, 1.0, 6.38), draw: |p, a| show(p, a, a.who.len(), &film(a.who.len())), sound,
    };
    fn shake<const MANY: usize>(t: f64) -> f64 {
        opens(MANY).iter().map(|a| jolt(t, *a, 0.9, 8.0)).sum::<f64>() + jolt(t, LAND, 1.5, 8.0) + jolt(t, BOOM, 3.4, 4.0) + if t > 0.6 && t < JUMP { 0.5 } else { 0.0 }
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: super::super::Notes = (0..12).map(|i| (500.0 + i as f64 * 90.0, 80.0, 70.0, 90.0, 0.16, Hiss)).collect();
        s.extend([(1250.0, 880.0, 880.0, 90.0, 0.16, Square), (JUMP * 1000.0, 1175.0, 1175.0, 220.0, 0.18, Square), (JUMP * 1000.0, 300.0, 1400.0, 300.0, 0.24, Hiss)]);
        // the wind, less and less of it
        for i in 0..18 {
            let a = 1.7 + i as f64 * 0.3;
            s.push((a * 1000.0, 700.0, 640.0, 330.0, 0.09 * (1.0 - cl((a - 2.0) / 7.0)), Hiss));
        }
        for (i, a) in opens(many).iter().enumerate() {
            let (a, note) = (a * 1000.0, 523.0 * 2f64.powf(i as f64 / 4.0));
            s.extend([(a, 300.0, 900.0, 120.0, 0.28, Hiss), (a + 90.0, 160.0, 90.0, 200.0, 0.22, Sine), (a + 120.0, note, note, 140.0, 0.12, Square)]);
        }
        s.extend([(LAND * 1000.0, 300.0, 70.0, 240.0, 0.32, Hiss), (LAND * 1000.0, 110.0, 50.0, 240.0, 0.28, Sine)]);
        s.extend([8100.0, 8400.0, 8700.0].map(|a| (a, 1320.0, 1320.0, 80.0, 0.16, Square)));
        s.extend([(BOOM * 1000.0, 900.0, 60.0, 800.0, 0.44, Hiss), (BOOM * 1000.0, 100.0, 34.0, 800.0, 0.4, Sine)]);
        s.extend(tune(10.0, &WON, 0.12, 110.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, w) = (n.t, n.c);
        let on = on(t, END);
        opens(n.many).iter().enumerate().map(|(i, a)| {
            let (mut e, c) = (EYES, i as f64);
            e.size = small(t, END, 0.52);
            let free = keys(t, &[(JUMP, 0.0), (JUMP + 0.25, 1.0), (a - 0.02, 1.0), (a + 0.18, 0.0)]);
            let hang = keys(t, &[(*a, 0.0), (a + 0.2, 1.0), (7.2, 1.0), (7.38, 0.0)]);
            e.y = on * mix(38.0, 46.0, ease((t - 7.1) / 0.25));
            e.y += on * (free * 6.0 * (w * 5.0 + c * 1.7).sin() - 14.0 * bump(t, *a, a + 0.6) + hang * 3.0 * (w * 2.2 + c).sin());
            e.x += on * (free * 5.0 * (w * 4.1 + c * 2.1).sin() + hang * 6.0 * (w * 1.7 + c).sin());
            if free > 0.5 {
                e.open *= 0.62;
            }
            if t > LAND {
                // down it goes, and it ducks before the bang
                e.y += on * 9.0 * bump(t, LAND, 7.75);
                e.y += on * 12.0 * keys(t, &[(7.95, 0.0), (8.15, 1.0), (BOOM + 0.25, 1.0), (BOOM + 0.5, 0.0)]);
                if t > 8.75 && t < BOOM + 0.35 {
                    e.open *= 0.12;
                }
            }
            if t > 0.9 && t < JUMP {
                e.x += on * if i + 1 < n.many { 7.0 } else { -7.0 } * bump(t, 0.9, 1.45);
            }
            e.blink(t, 9.9 + c * 0.08);
            e.joyful(t, 10.95 + c * 0.06, END - 0.35, 6.0);
            e
        }).collect()
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, w) = (n.t, n.c, n.w);
        let opens = opens(n.many);
        // out through the floor of the plane
        let out = ease((t - JUMP) / 0.25);
        if t < JUMP + 0.25 {
            plane(x, t, c, n.many);
        }
        if t >= JUMP {
            x.with(|x| {
                x.only(0.0, 80.0 - 80.0 * out, w, 80.0 * out);
                outside(x, f, t, c, &opens);
            });
        }
        for (i, (cx, cy)) in mid.iter().copied().enumerate().take(8) {
            let (a, h) = (opens[i], HELMETS[i]);
            let gone = ease((t - LAND) / 0.35);
            if t > a && gone < 1.0 {
                let (y, k) = (cy - 49.0 + gone * 40.0, ease((t - a) / 0.18) * (1.0 - 0.6 * gone));
                for q in [-1.0, 1.0] {
                    for far in [31.0, 12.0] {
                        x.line(cx + q * 15.0, cy + 8.0, cx + q * far * k, y + 17.0 * k, 0xC9D2E0);
                    }
                }
                chute(f, cx, y, CHUTES[i], k);
            }
            f.stamp(&robe(dark(h, 0.3), 1.0), cx, cy + 11.0);
            if t > JUMP && t < a {
                // the sleeves flap
                for q in [-1.0, 1.0] {
                    f.rect(cx + q * 22.0 - 2.0, cy + 4.0 + 2.0 * (c * 20.0 + q).sin(), 5.0, 9.0, dark(h, 0.3));
                }
            }
            face(x, cx, cy, 32.0);
            f.stamp(&helmet(h), cx, cy);
            f.rect(cx - 2.0, cy - 19.0, 4.0, 3.0, CHUTES[i]);
            if t >= JUMP - 0.7 {
                goggles(f, cx, cy, 0.0, CHUTES[i]);
            }
            if t > LAND && t < 7.9 {
                for (way, seed) in [(16.0, 0.0), (-16.0, 5.0)] {
                    f.steam(t, LAND, (cx, 76.0), (way, -4.0), 0.6, 6, [0x5E6C84, 0x3E4A60], i as f64 + seed);
                }
            }
        }
        if t > 8.1 && t < BOOM {
            f.words(["3", "2", "1"][(((t - 8.1) / 0.3) as usize).min(2)], w / 2.0, 6.0, 3.0, 0xFF8A6A, Some(NIGHT), flat);
        }
        if t > 10.9 {
            f.words("AREA CLEAR", w / 2.0, 8.0, 2.0, CREAM, Some(0x3A2440), drop_in(t, 10.9, 5.0));
            if t > 11.4 {
                f.words(n.new(), w / 2.0, 22.0, 2.0, PURE, Some(0x3A2440), flat);
            }
        }
    }
    fn plane(x: &mut Px, t: f64, c: f64, many: usize) {
        let w = many as f64 * 80.0;
        x.rect(0.0, 0.0, w, 80.0, 0x1C232B);
        for i in 0..many * 4 + 1 {
            x.rect(i as f64 * 20.0, 0.0, 3.0, 80.0, 0x2B3540);
            x.rect(i as f64 * 20.0, 0.0, 1.0, 80.0, 0x465463);
        }
        x.rect(0.0, 12.0, w, 2.0, 0x3A4654);
        x.rect(0.0, 64.0, w, 16.0, 0x12171D);
        for i in 0..many * 10 {
            x.rect(i as f64 * 8.0, 66.0, 4.0, 1.0, 0x2B3540);
        }
        for i in 0..many {
            let i = i as f64;
            let left = i * 80.0;
            x.disc(left + 66.0, 8.0, 3.0, if t > 1.25 { 0x5CE07A } else { ALARM });
            x.rect(left + 8.0, 20.0, 16.0, 12.0, 0x0A0F18);
            x.rect(left + 8.0, 20.0, 16.0, 1.0, 0x465463);
            x.rect(left + 9.0 + (c * 60.0 + i * 13.0) % 14.0, 24.0, 3.0, 1.0, STARS);
        }
    }
    fn outside(x: &mut Px, f: &mut Px, t: f64, c: f64, opens: &[f64]) {
        const DARK: [C; 6] = [0x0A1024, 0x0F1830, 0x14203C, 0x1B2A49, 0x243656, 0x2F4463];
        const DAWN: [C; 6] = [0x3A3E70, 0x6A4C7E, 0xA4607E, 0xE08070, 0xFFB070, 0xFFD890];
        let (many, w) = (opens.len(), opens.len() as f64 * 80.0);
        let low = cl((t - JUMP) / (LAND - JUMP));
        let dawn = ease((t - BOOM) / 1.6);
        let sky: [C; 6] = std::array::from_fn(|i| blend(DARK[i], DAWN[i], dawn));
        x.bands(w, 0.0, 80.0, &sky);
        // (the moon isn't behind anyone's parachute)
        let moon = w - if many < 4 { 20.0 } else { 70.0 };
        x.disc(moon, 14.0, 8.0, blend(0xDDE6F5, 0xFFE9B0, dawn));
        x.disc(moon - 3.0, 12.0, 7.0, blend(0xF4F8FF, CREAM, dawn));
        for i in 0..many * 15 {
            x.dot(rnd(i as f64) * w, rnd(i as f64 + 30.0) * 60.0, if dawn > 0.5 { 0x8A5C80 } else { STARS });
        }
        // clouds go up past them, and streaks past whoever still falls freely
        if low < 1.0 {
            let fell = c - JUMP;
            for i in 0..many * 4 {
                let i = i as f64;
                let fast = if t < opens[0] { 95.0 } else { 55.0 };
                let y = (rnd(i) * 120.0 - fell * fast * (0.6 + rnd(i + 4.0) * 0.6)).rem_euclid(130.0) - 20.0;
                let (px, w) = (rnd(i + 9.0) * w, 16.0 + rnd(i + 2.0) * 20.0);
                x.rect(px, y, w, 3.0, 0x33476A);
                x.rect(px + 4.0, y - 2.0, w * 0.6, 2.0, 0x435A82);
            }
            for i in 0..(many * 17).div_ceil(2) {
                let i = i as f64;
                let who = (rnd(i) * many as f64) as usize;
                if t <= opens[who.min(many - 1)] {
                    let y = (rnd(i + 3.0) * 110.0 - fell * 190.0).rem_euclid(110.0) - 15.0;
                    f.rect(who as f64 * 80.0 + rnd(i + 7.0) * 80.0, y, 1.0, 9.0, 0x7F98C4);
                }
            }
        }
        // the ground comes nearer
        let by = mix(130.0, 58.0, low.powf(1.6));
        let hill = blend(0x141C2C, 0x5E4660, dawn);
        for px in (0..w as i32).step_by(2) {
            let px = px as f64;
            let h = 5.0 * (px / 19.0).sin() + 4.0 * (px / 7.0).sin() + 10.0;
            x.rect(px, by - h, 2.0, h + 1.0, hill);
        }
        x.rect(0.0, by, w, 90.0, blend(0x1C2432, 0x6E5450, dawn));
        for i in 0..many * 15 {
            x.rect(rnd(i as f64) * w, by + 2.0 + rnd(i as f64 + 30.0) * 20.0, 4.0, 1.0, blend(0x2B3648, 0x8E6C5E, dawn));
        }
        if t < BOOM { wall(x, w, by - 30.0, t) } else { bang(x, f, w, t) }
    }
    /// How wide the wall in the middle is, when it's `w` across.
    fn wide(w: f64) -> f64 {
        (w - 40.0).min(128.0)
    }
    /// The wall, with four charges on it once they're down.
    fn wall(x: &mut Px, w: f64, y: f64, t: f64) {
        let (mid, wide) = (w / 2.0, wide(w));
        let left = mid - wide / 2.0;
        x.rect(left, y, wide, 32.0, BRICK);
        for j in 0..5 {
            x.rect(left, y + j as f64 * 7.0, wide, 1.0, 0x363E4C);
        }
        for i in 0..=(wide / 16.0) as i32 {
            x.rect(left + i as f64 * 16.0, y, 1.0, 32.0, 0x363E4C);
        }
        x.rect(left - 4.0, y - 3.0, wide + 8.0, 4.0, EDGE);
        x.rect(left - 4.0, y - 3.0, wide + 8.0, 1.0, 0xA0ACC0);
        for i in 0..=(wide / 8.0) as i32 {
            x.rect(left - 2.0 + i as f64 * 8.0, y - 6.0, 3.0, 3.0, EDGE);
        }
        if t > 8.0 {
            let on = ((t - 8.1) / 0.3 * 2.0).floor() as i32 % 2 != 0;
            for i in 0..4 {
                let px = mid - 44.0 + i as f64 * 29.0;
                x.rect(px - 3.0, y + 14.0, 7.0, 5.0, 0xC9463F);
                x.rect(px - 1.0, y + 15.0, 3.0, 2.0, if on { PURE } else { 0x5A1A1A });
            }
        }
    }
    fn bang(x: &mut Px, f: &mut Px, w: f64, t: f64) {
        let (u, mid, wide) = (t - BOOM, w / 2.0, wide(w));
        for i in 0..70 {
            let n = i as f64;
            let (x0, y0) = (mid - wide / 2.0 + rnd(n) * wide, 30.0 + rnd(n + 20.0) * 28.0);
            let px = x0 + (x0 - mid) * 1.3 * (0.6 + rnd(n + 5.0)) * u;
            let y = y0 - (40.0 + 50.0 * rnd(n + 8.0)) * u + 90.0 * u * u;
            let w = 3.0 + rnd(n) * 4.0;
            if y < 76.0 {
                let to = if i % 3 != 0 { &mut *x } else { &mut *f };
                to.rect(px, y, w, 3.0 + rnd(n + 1.0) * 3.0, if i % 2 != 0 { BRICK } else { EDGE });
            } else {
                x.rect(px, 60.0 + rnd(n + 2.0) * 14.0, w, 2.0, BRICK);
            }
        }
        if u < 0.14 {
            f.rect(0.0, 0.0, w, 80.0, PURE);
        }
        let q = u / 0.7;
        if q < 1.0 {
            for i in 0..12 {
                let n = i as f64;
                x.disc(mid + (n - 6.0) * 12.0 * q, 46.0 - 14.0 * q * rnd(n), (6.0 + 14.0 * rnd(n + 3.0)) * (1.0 - q), [0xFFF1B8, GOLD, 0xF2803A][i % 3]);
            }
        }
        for (way, seed) in [(120.0, 3.0), (-120.0, 9.0)] {
            x.steam(t, BOOM + 0.1, (mid, 54.0), (way, -20.0), 1.6, 18, SMOKE, seed);
        }
    }
}
pub const SOLO: Scene = line::SCENE;
pub const GROUP: Scene = drop::SCENE;

#[cfg(test)]
#[test]
fn theme_soldiers() {
    super::tests::same_as_film("soldiers", &line::FILM, &drop::FILM);
    super::tests::sounds_like_film("soldiers", [&SOLO, &GROUP]);
}
