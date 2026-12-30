//! Living Armour. The Seed: it lands and takes hold, a part more at every quarter, and with all of it in come the blades. It
//! Spreads: it crosses from window to window and arms whoever it finds. The armour is our own.

use super::kit::*;
use super::super::pen::{C, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, put, show};
use std::rc::Rc;

/// Each suit's plates, and its lights.
const RED: [C; 2] = [0x9C2B45, 0xE8B04A];
const GREEN: [C; 2] = [0x1F8A66, 0xD9F27A];
const STEEL: [C; 2] = [0x8A93AE, 0x7FD9FF];
const AMBER: [C; 2] = [0xC27A1E, 0xFF6B4A];
const BLUE: [C; 2] = [0x2F5FC2, 0x8FF0FF];
const RUST: [C; 2] = [0xB0442E, 0xFFD9A0];
const LILAC: [C; 2] = [0x7550B8, 0xFFA6E8];
const LEMON: [C; 2] = [0xC9B23A, 0x6BE0C8];
const CYAN: [C; 2] = [0x2C8CA8, 0xFFF1A0];
/// What's worn under the plates.
const UNDER: Tones = [0x050409, 0x0D0B14, 0x171422, 0x241F33, 0x37304A];
const BONE: C = 0xC8BFA8;
const SEED: C = 0xE8B04A;
const VINE: [C; 2] = [0xD9707A, 0x6E2438];
const INK: C = 0x07080F;
const PALE: C = 0xFFF6D0;
const LIT: C = 0xFFC740;

/// One part of a suit in this colour. Nought is the middle of the eyes.
fn part(name: &str, c: C, draw: fn(&mut Px, &Tones, &Tones, &Tones)) -> Rc<Pic> {
    pic(&format!("armour {name}{c}"), 120, 110, (60.0, 45.0), |x| draw(x, &tones(c), &tones(dark(c, 0.38)), &tones(BONE)))
}
fn suit(x: &mut Px, _: &Tones, _: &Tones, _: &Tones) {
    x.plates(0.0, 0.0, &[(0.0, 16.0), (9.0, 16.0), (12.0, 27.0), (40.0, 36.0), (44.0, 64.0), (0.0, 64.0)], &UNDER);
    x.plate(0.0, 0.0, &[(-19.0, -14.0), (19.0, -14.0), (22.0, 0.0), (16.0, 15.0), (6.0, 22.0), (-6.0, 22.0), (-16.0, 15.0), (-22.0, 0.0)], &UNDER);
    for i in 0..5 {
        for k in -8..=8 {
            let k = k as f64;
            x.dot(k, 20.0 + i as f64 * 3.0 + k.abs() * 0.25, UNDER[4]);
        }
    }
}
fn helm(x: &mut Px, a: &Tones, d: &Tones, b: &Tones) {
    x.plates(0.0, 0.0, &[(17.0, -11.0), (29.0, -15.0), (38.0, -29.0), (36.0, -14.0), (29.0, -5.0), (21.0, -3.0)], d);
    x.plates(0.0, 0.0, &[(20.0, -6.0), (29.0, -8.0), (36.0, -14.0), (33.0, -3.0), (24.0, 3.0)], a);
    x.plates_by(0.0, 0.0, &[(0.0, -24.0), (9.0, -23.0), (17.0, -16.0), (22.0, -6.0), (21.0, -3.0), (12.0, -10.0), (4.0, -5.0), (0.0, -3.0)], a, 0.5, 0.3);
    x.plates(0.0, 0.0, &[(3.0, -23.0), (8.0, -22.5), (14.0, -15.0), (16.0, -9.5), (11.0, -11.0), (5.0, -8.0)], d);
    x.plates(0.0, 0.0, &[(21.0, -4.0), (24.0, 3.0), (21.0, 13.0), (13.0, 20.0), (10.0, 17.0), (16.0, 9.0), (18.0, 2.0)], a);
    x.plates(0.0, 0.0, &[(22.0, 2.0), (26.0, 5.0), (23.0, 14.0), (19.0, 16.0)], b);
    x.plate(0.0, 0.0, &[(-3.0, -6.0), (3.0, -6.0), (4.0, 6.0), (6.0, 10.0), (-6.0, 10.0), (-4.0, 6.0)], d);
    x.plates(0.0, 0.0, &[(0.0, 10.0), (8.0, 8.0), (14.0, 13.0), (12.0, 19.0), (5.0, 25.0), (0.0, 25.0)], a);
    for i in 0..3 {
        let i = i as f64;
        x.rect(-7.0 + i, 12.0 + i * 3.2, 5.0 - i, 1.0, UNDER[0]);
        x.rect(3.0, 12.0 + i * 3.2, 5.0 - i, 1.0, UNDER[0]);
    }
    x.rect(-0.5, 10.0, 1.0, 14.0, a[1]);
    x.plate(0.0, 0.0, &[(-3.0, -10.0), (-2.0, -24.0), (0.0, -40.0), (2.0, -24.0), (3.0, -10.0)], b);
    x.rect(0.0, -32.0, 1.0, 18.0, PURE);
}
fn chest(x: &mut Px, a: &Tones, d: &Tones, b: &Tones) {
    x.plates_by(0.0, 0.0, &[(1.0, 28.0), (12.0, 26.0), (27.0, 33.0), (29.0, 43.0), (20.0, 50.0), (1.0, 47.0)], a, 0.5, 0.35);
    x.plates(0.0, 0.0, &[(13.0, 27.0), (26.0, 33.0), (27.0, 37.0), (12.0, 31.0)], b);
    x.plates(0.0, 0.0, &[(1.0, 49.0), (18.0, 52.0), (15.0, 60.0), (1.0, 60.0)], d);
    x.plates(0.0, 0.0, &[(3.0, 51.0), (13.0, 53.0), (12.0, 56.0), (3.0, 55.0)], &tones(0x5C6076));
    for (rad, c) in [(6.0, UNDER[0]), (5.0, BONE), (4.0, UNDER[0])] {
        x.disc(0.0, 37.0, rad, c);
    }
}
fn arms(x: &mut Px, a: &Tones, d: &Tones, b: &Tones) {
    x.plates(0.0, 0.0, &[(25.0, 40.0), (41.0, 42.0), (43.0, 62.0), (30.0, 62.0)], d);
    x.plates(0.0, 0.0, &[(23.0, 33.0), (42.0, 33.0), (45.0, 45.0), (34.0, 47.0), (26.0, 42.0)], d);
    x.plates_by(0.0, 0.0, &[(20.0, 29.0), (27.0, 22.0), (38.0, 22.0), (45.0, 31.0), (44.0, 38.0), (33.0, 37.0), (23.0, 35.0)], a, 0.5, 0.4);
    x.plates(0.0, 0.0, &[(21.0, 29.0), (28.0, 23.0), (37.0, 23.0), (42.0, 28.0), (30.0, 27.0)], b);
}
fn blades(x: &mut Px, _: &Tones, _: &Tones, b: &Tones) {
    x.plates(0.0, 0.0, &[(33.0, 23.0), (39.0, 3.0), (40.0, 24.0)], b);
    x.plates(0.0, 0.0, &[(41.0, 26.0), (52.0, 12.0), (45.0, 32.0)], b);
    x.plates(0.0, 0.0, &[(30.0, -14.0), (39.0, -38.0), (37.0, -13.0)], b);
}

/// A jewel, `lit` so far.
fn orb(f: &mut Px, x: f64, y: f64, rad: f64, lit: f64, c: C) {
    f.disc(x, y, rad + 1.6, UNDER[0]);
    f.disc(x, y, rad + 0.7, BONE);
    f.disc(x, y, rad, blend(0x3A1A08, c, 0.25 + 0.75 * lit));
    f.rect(x - rad * 0.6, y - rad * 0.6, (rad * 0.6).max(1.0), (rad * 0.5).max(1.0), light(c, 0.4 + 0.6 * lit));
}
/// Light in the joints between the plates.
fn seams(f: &mut Px, cx: f64, cy: f64, c: C, lit: f64) {
    if lit <= 0.02 {
        return;
    }
    let c = blend(0x1A1020, c, lit);
    for s in [-1.0, 1.0] {
        for (a, b, to, y) in [(5.0, 44.0, 17.0, 47.0), (12.0, 30.0, 25.0, 36.0), (28.0, 29.0, 41.0, 32.0), (20.0, -1.0, 22.0, 9.0), (6.0, -9.0, 13.0, -13.0)] {
            f.line(cx + s * a, cy + b, cx + s * to, cy + y, c);
        }
    }
}
/// A tendril from one place to another, `k` of its way there. `ph`: which one, so that they don't all wave alike.
fn vine(f: &mut Px, (x0, y0): (f64, f64), (x1, y1): (f64, f64), k: f64, t: f64, ph: f64) {
    let (s, z) = (y1 - y0).atan2(x1 - x0).sin_cos();
    let mut i = 0.0;
    while i <= 46.0 * k {
        let u = i / 46.0;
        let o = (PI * u).sin() * (5.0 * (u * 8.0 + ph + t * 1.6).sin() + 2.0 * (u * 19.0 + ph * 2.0).sin());
        let (x, y, w) = (mix(x0, x1, u) - s * o, mix(y0, y1, u) + z * o, 2.0 * (1.3 - 0.6 * u));
        f.rect(x, y, w + 0.6, w + 0.6, VINE[1]);
        f.rect(x, y, (w - 0.4).max(1.0), 1.0, VINE[0]);
        i += 1.0;
    }
}
/// Where it happens: a cave of roots, with more and more sparks in the air.
fn lair(x: &mut Px, w: f64, t: f64, k: f64) {
    x.bands(w, 0.0, 80.0, &[0x07080F, 0x0B0D18, 0x101322, 0x151A2C, 0x101322]);
    let all = pic(&format!("armour roots{w}"), w as i32, 80, (0.0, 0.0), |x| {
        for i in 0..(w / 20.0) as i32 {
            let i = i as f64;
            for j in 0..80 {
                let j = j as f64;
                let half = 3.0 + 3.0 * (j * 0.05 + i).sin().abs() + 1.5 * (j * 0.4 + i * 3.0).sin();
                x.rect(i * 20.0 + 6.0 - half, j, 2.0 * half, 1.0, 0x0C0F1C);
                x.dot(i * 20.0 + 6.0 - half, j, 0x1F2740);
            }
        }
    });
    x.stamp(&all, 0.0, 0.0);
    for i in 0..(w / 6.0).ceil() as i32 {
        let i = i as f64;
        let u = (t * (0.1 + 0.15 * rnd(i)) + rnd(i + 9.0)) % 1.0;
        x.dot(rnd(i + 3.0) * w + 3.0 * (u * 9.0 + i).sin(), 80.0 - u * 84.0, blend(0x1F2740, SEED, (0.3 + 0.7 * k) * rnd(i + 5.0)));
    }
}
/// The seed it all grows from.
fn seed(f: &mut Px, x: f64, y: f64, t: f64) {
    for i in 0..6 {
        for q in 5..9 {
            let q = q as f64;
            let (s, z) = (i as f64 / 6.0 * TAU + t * 0.7 + (t * 4.0 + q * 0.4).sin() * 0.25).sin_cos();
            f.rect(x + z * q, y + s * q, 2.0, 2.0, RED[0]);
        }
    }
    for i in 0..6 {
        let a = i as f64 / 6.0 * TAU + t * 0.4;
        let (b, c) = (a + 1.05, if i % 2 == 1 { RED[0] } else { 0x6E1E32 });
        f.plate(r(x), r(y), &[(0.0, 0.0), (a.cos() * 8.0, a.sin() * 8.0), (b.cos() * 8.0, b.sin() * 8.0)], &tones(c));
    }
    orb(f, x, y, 2.6, 0.5 + 0.5 * (t * 6.0).sin(), SEED);
}
/// Steam from its cheeks and shoulders.
fn jet(f: &mut Px, t: f64, a: f64, cx: f64, cy: f64, seed: f64) {
    jet_by(f, t, a, cx, cy, seed, 1.0);
}
/// That takes `k` of its usual time.
fn jet_by(f: &mut Px, t: f64, a: f64, cx: f64, cy: f64, seed: f64, k: f64) {
    for s in [-1.0, 1.0] {
        f.steam(t, a, (cx + s * 7.0, cy + 17.0), (s * 24.0, 3.0), 0.75 * k, 12, STEAM, seed);
        f.steam(t, a + 0.06 * k, (cx + s * 36.0, cy + 24.0), (s * 8.0, -20.0), 0.8 * k, 12, STEAM, seed + 4.0);
    }
}
struct Worn {
    /// how much of it has grown: the suit under it, the helmet, the chest, the arms
    k: [f64; 4],
    /// where the suit starts to grow from
    from: (f64, f64),
    /// how far its blades are out
    blades: f64,
    /// how much the joints glow, and its heartbeat
    lit: f64,
    beat: f64,
}
fn wear(f: &mut Px, x: &mut Px, (cx, cy): (f64, f64), [c, lamp]: [C; 2], w: &Worn) {
    let [under, head, body, arm] = w.k;
    if under > 0.0 {
        x.grow(&part("suit", c, suit), cx, cy, under, w.from, 95.0, lamp);
    }
    if w.blades > 0.0 {
        f.with(|f| {
            f.only(cx - 60.0, cy - 50.0, 120.0, 110.0);
            f.stamp(&part("blades", c, blades), cx, cy + r(9.0 * (1.0 - w.blades)));
        });
    }
    if body > 0.0 {
        f.grow(&part("chest", c, chest), cx, cy, body, (0.0, 37.0), 50.0, lamp);
    }
    if arm > 0.0 {
        f.grow(&part("arms", c, arms), cx, cy, arm, (0.0, 37.0), 62.0, lamp);
    }
    if head > 0.0 {
        f.grow(&part("helm", c, helm), cx, cy, head, (0.0, -13.0), 50.0, lamp);
    }
    if arm.min(head) >= 0.99 {
        seams(f, cx, cy, lamp, w.lit);
    }
    if head > 0.0 {
        orb(f, cx, cy - 12.0, 2.8, w.beat.max(w.lit), lamp);
    }
    if body >= 0.5 {
        orb(f, cx, cy + 37.0, 3.4, (w.beat * 0.8).max(w.lit), lamp);
    }
}
/// Its heart, this fast.
fn beat(c: f64, fast: f64) -> f64 {
    (c * fast).sin().max(0.0).powi(6)
}
/// Rays from behind it, turning slowly.
fn rays(x: &mut Px, (cx, cy): (f64, f64), many: i32, turn: f64, far: f64, thick: f64, c: C) {
    for i in (0..many).step_by(2) {
        let (s, z) = (i as f64 / many as f64 * TAU + turn).sin_cos();
        let mut q = 24.0;
        while q < far {
            x.rect(cx + z * q, cy + s * q, q / thick, 1.0, c);
            q += 1.0;
        }
    }
}

// ------------------------------------------------------------------------------- the seed ---

mod one {
    use super::*;
    const FULL: f64 = 6.9;
    const LAND: f64 = 1.4;
    const FLASH: f64 = 7.6;
    const OFF: f64 = 11.1;
    const END: f64 = 11.8;
    const Q: [f64; 4] = [2.6, 4.05, 5.5, FULL];
    pub const FILM: Film = Film { end: END, shake, eyes, paint, over: None };
    // (it waits with the next part grown but not closed yet)
    pub const SCENE: Scene = Scene {
        name: "Living Armour", cells: row, few: 1, many: 1, best: 1, len: 12.5, win: 8.9,
        gates: |_| vec![(25, 2.48), (50, 3.93), (75, 5.38)], rest: 6.78, bar: (0.2, 7.2),
        label: "BONDING", lab: SEED, col: |_, _| 0xD9486A, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn shake(t: f64) -> f64 {
        jolt(t, LAND, 1.5, 8.0) + Q.iter().map(|a| jolt(t, *a, 1.1, 9.0)).sum::<f64>() + jolt(t, FLASH, 2.4, 4.0)
    }
    /// How much of part `i` is there: it grows till its quarter, and at the end they go again, last one first.
    fn grown(t: f64, i: usize) -> f64 {
        if t < OFF { ease((t - Q[i] + 0.95) / 0.95) } else { 1.0 - ease((t - OFF - (3 - i) as f64 * 0.07) / 0.35) }
    }
    fn sound(b: &mut Beat, _: usize) {
        let (l, k) = (LAND * 1000.0, FLASH * 1000.0);
        let mut s = vec![(850.0, 1400.0, 500.0, 480.0, 0.10, Sine), (l, 160.0, 60.0, 220.0, 0.3, Sine), (l, 900.0, 300.0, 90.0, 0.2, Hiss)];
        for i in 0..13 {
            let a = 1800.0 + i as f64 * 400.0;
            s.extend([(a, 70.0, 55.0, 110.0, 0.24, Sine), (a + 130.0, 60.0, 48.0, 90.0, 0.15, Sine)]);
        }
        for i in 0..30 {
            let n = i as f64;
            s.push((1700.0 + n * 170.0, 500.0 + rnd(n) * 900.0, 260.0 + rnd(n + 5.0) * 300.0, 45.0, 0.06 + 0.03 * rnd(n), Hiss));
        }
        for (i, a) in Q.iter().enumerate() {
            let (n, a) = (i as f64, a * 1000.0);
            s.extend([(a, 150.0, 55.0, 240.0, 0.28, Sine), (a, 2400.0 + n * 200.0, 900.0, 70.0, 0.2, Hiss), (a + 20.0, 1250.0 + n * 160.0, 1200.0 + n * 160.0, 260.0, 0.10, Sine)]);
        }
        s.extend([(7200.0, 110.0, 900.0, 390.0, 0.2, Sine), (k, 80.0, 40.0, 700.0, 0.34, Sine), (k, 1800.0, 300.0, 900.0, 0.26, Hiss)]);
        for i in 0..3 {
            s.push((k + 60.0 + i as f64 * 70.0, 2600.0 + i as f64 * 500.0, 4200.0, 150.0, 0.11, Sine));
        }
        s.push((OFF * 1000.0, 900.0, 300.0, 500.0, 0.12, Hiss));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.54);
        e.y = on * (mix(0.0, mix(-3.0, -14.0, ease((t - 8.5) / 0.4)), ease((t - 1.0) / 0.5)) + jolt(t, LAND, 8.0, 7.0));
        if t > 0.7 && t < LAND {
            e.y -= on * 8.0 * ease((t - 0.8) / 0.3);
        }
        // it winces as each part closes
        if t > LAND && t < FLASH {
            let s: f64 = Q.iter().map(|a| hill(t, a - 0.7, a + 0.15)).sum();
            e.open *= 1.0 - 0.5 * s;
            e.x += 2.0 * (n.c * 37.0).sin() * s;
        }
        e.x += on * 9.0 * keys(t, &[(2.75, 0.0), (2.95, 1.0), (3.15, 1.0), (3.35, -1.0), (3.6, -1.0), (3.75, 0.0)]);
        if t > 7.1 && t < FLASH {
            e.open *= mix(1.0, 0.07, ease((t - 7.1) / 0.25));
        }
        if t > FLASH && t < OFF + 0.2 {
            e.col = Some((LIT, 1.0));
        }
        e.joyful(t, 9.15, OFF - 0.3, 6.0);
        if t > OFF {
            e.blink(t, OFF + 0.12);
        }
        vec![e]
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, (cx, cy)) = (n.t, n.c, mid[0]);
        let beat = beat(c, 7.85);
        let lit = if t > FLASH && t < OFF { 0.7 + 0.3 * (c * 6.0).sin() } else if (FULL..FLASH).contains(&t) { 0.35 * beat } else { 0.0 };
        lair(x, 80.0, c, n.k());
        if t > FLASH {
            let glow = if t < OFF { 0.5 + 0.5 * (-2.0 * (t - FLASH)).exp() } else { 0.0 };
            rays(x, (cx, cy + 10.0), 32, c * 0.15, 75.0 * ((t - FLASH) * 6.0).min(1.0), 13.0, blend(0x101322, VINE[1], glow));
        }
        if t > LAND && t < Q[0] + 0.2 {
            let k = ease(t - LAND) * if t > Q[0] - 0.2 { 1.0 - ease((t - Q[0] + 0.2) / 0.4) } else { 1.0 };
            for i in 0..10 {
                let i = i as f64;
                let (s, z) = ((i + 0.5) / 10.0 * PI * 1.9 - PI * 1.45).sin_cos();
                vine(f, (cx, cy - 12.0), (cx + z * 34.0, cy + s * 30.0 + 8.0), k, c, i * 1.7);
            }
        }
        let blades = if t < OFF { ease((t - FLASH) / 0.14) } else { 1.0 - ease((t - OFF) / 0.2) };
        wear(f, x, (cx, cy), RED, &Worn { k: std::array::from_fn(|i| grown(t, i)), from: (0.0, -12.0), blades, lit, beat });
        // the seed comes down, sits on its brow, and goes again
        let gone = (t - OFF - 0.35) / 0.6;
        if t > 0.7 && t < LAND {
            let u = (t - 0.7) / (LAND - 0.7);
            seed(f, 40.0 + 22.0 * (u * 5.0).sin() * (1.0 - u), mix(-10.0, cy - 12.0, u * u), c * 3.0);
        } else if (LAND..Q[1] - 0.4).contains(&t) {
            orb(f, cx, cy - 12.0, 3.6, 0.4 + 0.6 * beat, SEED);
        } else if gone > 0.0 && gone < 1.1 {
            seed(f, 40.0 + 24.0 * (gone * 4.0).sin(), mix(cy - 12.0, -14.0, gone * gone), c * 3.0);
        }
        f.burst(t, LAND, (cx, cy - 12.0), 24, 60.0, &[0xFFE0A0, VINE[0]], 0.6, 40.0, 0.0);
        for (i, (a, y)) in Q.into_iter().zip([10.0, -6.0, 37.0, 28.0]).enumerate() {
            f.burst(t, a, (cx, cy + y), 20, 70.0, &[PURE, 0xFFE0A0], 0.45, 30.0, i as f64 * 20.0);
            if i > 0 {
                jet(f, t, a, cx, cy, i as f64 * 7.0);
            }
        }
        if t > FLASH {
            jet(f, t, FLASH, cx, cy, 50.0);
            jet(f, t, FLASH + 0.22, cx, cy, 60.0);
            f.burst(t, FLASH, (cx, cy + 37.0), 60, 110.0, &[LIT, PALE, VINE[0]], 0.9, 0.0, 9.0);
            let u = (t - FLASH) / 0.6;
            if u < 1.0 {
                f.ring_by(cx, cy + 37.0, (80.0 * u, 80.0 * u), LIT, 3.0);
                f.ring(cx, cy + 37.0, 58.0 * u, PALE);
            }
            if t < FLASH + 0.07 {
                f.rect(0.0, 0.0, 80.0, 80.0, PALE);
            }
        }
        if t > 9.0 && t < OFF + 0.1 {
            f.words("FULLY ARMED", 40.0, 61.0, 1.0, LIT, Some(INK), drop_in(t, 9.0, 4.0));
            if t > 9.45 {
                f.words(n.new(), 40.0, 68.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}

// ------------------------------------------------------------------------------ it spreads ---

mod spreads {
    use super::*;
    const FLASH: f64 = 7.75;
    const OFF: f64 = 11.2;
    const END: f64 = 11.9;
    const Q: [f64; 4] = [2.6, 4.1, 5.6, 7.0];
    const WHO: [[C; 2]; 8] = [GREEN, STEEL, AMBER, BLUE, RUST, LILAC, LEMON, CYAN];
    pub static FILMS: [Film; 7] = [film::<2>(), film::<3>(), film::<4>(), film::<5>(), film::<6>(), film::<7>(), film::<8>()];
    // (it waits as the last part of the next suit has just grown, which with many takes less time)
    pub const SCENE: Scene = Scene {
        name: "Living Armour", cells: row, few: 2, many: 8, best: 4, len: 12.6, win: 9.05,
        gates: |n| gates(&times(n), if n > 4 { 0.05 } else { 0.08 }), rest: 6.95, bar: (0.2, 7.3),
        label: "BONDING", lab: SEED, col: |_, _| 0xD9486A, num: WHITE,
        script: |t, n| {
            let q = times(n);
            (q.iter().map(|a| ease((t as f64 - a + 1.2) / 1.2)).sum::<f64>() / q.len() as f64) as f32
        },
        view: |t, n| if n == 2 { to_and_fro(t as f64, &Q) as f32 } else { along(t, n, 1.0, 6.42) },
        draw: |p, a| show(p, a, a.who.len(), &FILMS[a.who.len() - 2]), sound,
    };
    const fn film<const N: usize>() -> Film {
        Film { end: END, shake: shake::<N>, eyes, paint, over: None }
    }
    /// Everyone's turn; two of them have two each.
    fn times(many: usize) -> Vec<f64> {
        if many == 2 { Q.to_vec() } else { turns(&Q, many) }
    }
    /// With many the turns are close together, and all of one goes this much faster.
    fn quick(q: &[f64]) -> f64 {
        ((gap(q) + 0.1) / 1.15).min(1.0)
    }
    fn shake<const N: usize>(t: f64) -> f64 {
        times(N).iter().map(|a| jolt(t, *a, 0.9, 9.0)).sum::<f64>() + jolt(t, FLASH, 2.4, 4.0)
    }
    /// How much of part `i` Companion `c` has on. With two, the suit and the helmet come in the first turn, the chest and the
    /// arms in the second.
    fn grown(t: f64, q: &[f64], many: usize, c: usize, i: usize) -> f64 {
        if t >= OFF {
            let after = 0.05f64.min(0.15 / (many as f64 - 1.0));
            return 1.0 - ease((t - OFF - c as f64 * after - (3 - i) as f64 * 0.06) / 0.3);
        }
        let k = quick(q);
        let from = if many == 2 { q[c + i / 2 * 2] - 0.68 + (i % 2) as f64 * 0.3 } else { q[c] - 1.15 * k + i as f64 * 0.27 * k };
        ease((t - from) / (0.36 * k))
    }
    fn sound(b: &mut Beat, many: usize) {
        let (mut s, q) = (vec![], times(many));
        let (fast, soft) = (quick(&q), if many > 4 { 0.75 } else { 1.0 });
        for i in 0..16 {
            let i = i as f64;
            let a = 900.0 + i * (420.0 - i * 4.0);
            s.extend([(a, 70.0, 55.0, 110.0, 0.22, Sine), (a + 140.0, 60.0, 48.0, 90.0, 0.14, Sine)]);
        }
        for i in 0..36 {
            let n = i as f64;
            s.push((1000.0 + n * 165.0, 500.0 + rnd(n) * 900.0, 260.0 + rnd(n + 5.0) * 300.0, 45.0, 0.06 + 0.03 * rnd(n), Hiss));
        }
        for (c, a) in q.iter().enumerate() {
            let c = (c % 4) as f64;
            for i in if many == 2 { 2..4 } else { 0..4 } {
                let i = i as f64;
                let (at, hz) = ((a - (0.85 - i * 0.27) * fast) * 1000.0, 900.0 + i * 180.0 + c * 120.0);
                s.extend([(at, 2000.0 + i * 300.0 + c * 150.0, 900.0, 60.0, 0.15 * soft, Hiss), (at, hz, hz - 20.0, 150.0, 0.08 * soft, Sine)]);
            }
            s.push((a * 1000.0, 140.0, 50.0, 260.0, 0.26 * soft, Sine));
        }
        for c in 0..many {
            let u = c as f64 / many as f64;
            s.push((7250.0 + u * 360.0, 90.0 + u * 100.0, 60.0 + u * 80.0, 140.0, 0.24 * soft, Sine));
        }
        let k = FLASH * 1000.0;
        s.extend([(k, 75.0, 38.0, 900.0, 0.36, Sine), (k, 1900.0, 250.0, 1000.0, 0.26, Hiss)]);
        for i in 0..4 {
            s.push((k + 50.0 + i as f64 * 60.0, 2500.0 + i as f64 * 450.0, 4200.0, 170.0, 0.10, Sine));
        }
        s.push((OFF * 1000.0, 900.0, 300.0, 500.0, 0.12, Hiss));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let on = on(t, END);
        let q = times(n.many);
        let (next, before) = (q.iter().position(|q| t < q - 0.1), if n.many == 2 { 0.75 } else { 1.1 * quick(&q) });
        q[..n.many].iter().enumerate().map(|(c, a)| {
            let (mut e, m, wince) = (EYES, c as f64, own(&q, c, n.many).map(|a| hill(t, a - before, a + 0.1)).sum::<f64>());
            e.size = small(t, END, 0.54);
            e.y = on * mix(0.0, mix(-3.0, -8.0, ease((t - 8.8) / 0.4)), ease((t - a + 1.0) / 0.4));
            // they watch it come
            if next.is_some_and(|i| i < c) && t > 0.9 {
                e.x -= on * (10.0 + 3.0 * (n.c * 3.0 + m).sin()) * keys(t, &[(0.9, 0.0), (1.2, 1.0), (a - 1.35, 1.0), (a - 1.1, 0.0)]);
            }
            e.open *= 1.0 - 0.5 * wince;
            e.x += 2.0 * (n.c * 37.0 + m).sin() * wince;
            e.blink(t, 1.0 + m * 0.31);
            if t > 7.25 && t < FLASH {
                e.open *= mix(1.0, 0.07, ease((t - 7.25) / 0.25));
            }
            e.joyful(t, 9.3 + m * 0.07, OFF - 0.35, 6.0);
            e
        }).collect()
    }
    /// The tendrils that cross from window to window, once for these turns: from where they've let go to where they've got.
    /// They start at `begin`, and there's this much time from turn to turn.
    fn spread(n: &Now, x: &mut Px, f: &mut Px, begin: f64, q: &[f64], gap: f64) {
        let (t, c, last) = (n.t, n.c, q.len() - 1);
        let (come, go) = ((gap * 0.75).min(1.0), (gap / 0.75).min(1.0));
        let (mut to, mut from) = (vec![(begin, -10.0)], vec![]);
        for (i, a) in q.iter().enumerate() {
            let left = i as f64 * 80.0;
            to.extend([(a - come, left + if i == 0 { 40.0 } else { 42.0 }), (a - 0.1, if i == last { n.w + 15.0 } else { left + 84.0 })]);
            from.extend([(a - 0.3 * go, if i == 0 { -20.0 } else { left - 10.0 }), (a + 0.4 * go, if i == last { n.w + 20.0 } else { left + 60.0 })]);
        }
        let (front, tail) = (keys(t, &to), keys(t, &from));
        if front > tail {
            for i in 0..13 {
                let m = i as f64;
                let (to, own) = if i % 3 != 0 { (&mut *x, 0xA23A4C) } else { (&mut *f, VINE[0]) };
                let mut px = (tail + 10.0 * rnd(m)).max(-4.0);
                while px < front - 9.0 * rnd(m + 4.0) {
                    let y = 6.0 + m * 6.0 + 5.0 * (px * 0.07 + m * 1.9 + c * 1.2).sin() + 2.4 * (px * 0.16 + m).sin();
                    to.rect(px, y, 1.0, 3.0, VINE[1]);
                    to.dot(px, y, own);
                    px += 1.0;
                }
            }
        }
        if front < n.w + 10.0 && front > 0.0 {
            for i in 0..9 {
                let m = i as f64;
                let y = 8.0 + m * 8.0;
                vine(f, (front - 16.0 - 4.0 * (i % 3) as f64, y), (front + 7.0 + 5.0 * (c * 3.0 + m).sin(), y + 6.0 * (c * 2.0 + m * 2.0).sin()), 1.0, c * 2.0, m);
            }
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, done) = (n.t, n.c, n.t > FLASH);
        let beat = beat(c, if t < FLASH { 7.5 } else { 8.5 });
        let q = times(n.many);
        let gap = gap(&q);
        // (all the steam of one turn is gone before the next one's wait)
        let brief = ((gap - 0.05) / 0.98).min(1.0);
        lair(x, n.w, c, n.k());
        if done {
            for (i, (cx, cy)) in mid.iter().enumerate() {
                x.with(|x| {
                    x.only(i as f64 * 80.0, 0.0, 80.0, 80.0);
                    rays(x, (*cx, cy + 8.0), 24, c * 0.15 + i as f64, 42.0 * ((t - FLASH) * 6.0).min(1.0), 12.0, blend(0x101322, WHO[i][0], 0.55));
                });
            }
        }
        // (it comes round again when there are more turns than windows)
        for (q, begin) in q.chunks(n.many).zip([0.9, 4.0]) {
            spread(n, x, f, begin, q, gap);
        }
        let after = if n.many > 4 { 0.15 / (n.many - 1) as f64 } else { 0.05 };
        for (i, (cx, cy)) in mid.iter().copied().enumerate() {
            let (m, lamp) = (i as f64, WHO[i][1]);
            let blades = if t < OFF { ease((t - FLASH - m * after) / 0.14) } else { 1.0 - ease((t - OFF) / 0.2) };
            let lit = if done && t < OFF { 0.7 + 0.3 * (c * 6.0).sin() } else { 0.0 };
            x.with(|x| f.with(|f| {
                x.only(m * 80.0, 0.0, 80.0, 80.0);
                f.only(m * 80.0, 0.0, 80.0, 80.0);
                wear(f, x, (cx, cy), WHO[i], &Worn { k: std::array::from_fn(|j| grown(t, &q, n.many, i, j)), from: (-30.0, 8.0), blades, lit, beat });
                for (k, a) in own(&q, i, n.many).enumerate() {
                    f.burst(t, a, (cx, cy + 20.0), 24, 75.0, &[PURE, lamp], 0.5, 30.0, m * 20.0 + k as f64 * 50.0);
                    jet_by(f, t, a, cx, cy, m * 9.0 + k as f64 * 20.0, brief);
                }
                if done {
                    jet(f, t, FLASH, cx, cy, 50.0 + m);
                    f.burst(t, FLASH, (cx, cy + 37.0), 30, 90.0, &[PALE, lamp], 0.8, 0.0, 9.0 + m * 50.0);
                    let u = (t - FLASH) / 0.6;
                    if u < 1.0 {
                        f.ring_by(cx, cy + 37.0, (60.0 * u, 60.0 * u), lamp, 2.0);
                    }
                }
            }));
        }
        // one heartbeat runs through all of them
        let h = (t - 7.25) / 0.42;
        if h > 0.0 && h < 1.1 {
            for q in -30..8 {
                let m = q as f64;
                let up = if q > -9 && q < 0 { 9.0 * ((m + 9.0) / 9.0 * TAU).sin() } else { 0.0 };
                f.rect(h * n.w + m, 70.0 - up, 1.0, 2.0, if q > -9 { PURE } else { LIT });
            }
        }
        if done && t < FLASH + 0.07 {
            f.rect(0.0, 0.0, n.w, 80.0, PALE);
        }
        if t > 9.15 && t < OFF + 0.1 {
            // (with an odd number there's a helmet in the middle at the top: both go below it)
            let (words, new) = if n.many % 2 == 1 { (57.0, 68.0) } else { (66.0, 3.0) };
            f.words("ARMED TOGETHER", n.w / 2.0, words, 2.0, LIT, Some(INK), drop_in(t, 9.15, 5.0));
            if t > 9.7 {
                f.words(n.new(), n.w / 2.0, new, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}
pub const SOLO: Scene = one::SCENE;
pub const GROUP: Scene = spreads::SCENE;

#[cfg(test)]
#[test]
fn theme_armour() {
    super::tests::same_as_film("armour", &one::FILM, &spreads::FILMS[2]);
    super::tests::sounds_like_film("armour", [&SOLO, &GROUP]);
}
