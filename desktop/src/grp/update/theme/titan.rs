//! Alert Titan. The Lift: a giant rides up from deep under the city, a gate opens at every quarter, and then it's outside. The
//! Visitor: the city sinks out of harm's way, a giant comes up in every window, and they hold the line together. The machine is
//! our own: a long hood, twin aerials and a collar like a tower crane.

use super::kit::*;
use super::super::pen::{C, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, put, show};
use std::rc::Rc;

/// Each giant's paint, and its lights.
const GREY: [C; 2] = [0xC9CEDC, 0xFF7A3C];
const GREEN: [C; 2] = [0x3F8F78, 0xD9F27A];
const AMBER: [C; 2] = [0xB9802A, 0xFFE08A];
const BLUE: [C; 2] = [0x4668B8, 0x8FF0FF];
const WINE: [C; 2] = [0x8C3A48, 0xFF9E8C];
const LILAC: [C; 2] = [0x7A5CB0, 0xFFB0F0];
const LEMON: [C; 2] = [0xD9C24A, 0xFF7A3C];
const CYAN: [C; 2] = [0x3E8FB0, 0xFFF1B8];
const DUSK: [C; 7] = [0x120A24, 0x241036, 0x3D1540, 0x611F45, 0x8F2E45, 0xC24C44, 0xE8793F];
const NIGHT: [C; 6] = [0x060817, 0x0A0E24, 0x0F1531, 0x161D40, 0x1E2850, 0x283562];
const INK: C = 0x120A24;
const ORANGE: C = 0xFF7A3C;

/// A giant from the chest up. Its nought is the middle of its eyes.
fn body([c, lamp]: [C; 2]) -> Rc<Pic> {
    pic(&format!("titan{c}"), 130, 130, (65.0, 45.0), |x| {
        let (a, d, k, y) = (&tones(c), &tones(blend(c, 0x0A0F1E, 0.5)), &tones(0x30364A), &tones(lamp));
        const SLOT: C = 0x12151F;
        // behind: the aerials and the power packs
        x.plates(0.0, 0.0, &[(13.0, -14.0), (16.0, -40.0), (18.0, -40.0), (19.0, -12.0)], k);
        x.plates(0.0, 0.0, &[(15.5, -41.0), (18.5, -41.0), (18.5, -36.0), (15.5, -36.0)], y);
        x.plates(0.0, 0.0, &[(26.0, 18.0), (33.0, 2.0), (41.0, 2.0), (43.0, 22.0)], d);
        x.plates(0.0, 0.0, &[(33.0, 2.0), (41.0, 2.0), (41.5, 6.0), (32.0, 6.0)], y);
        // neck and frame
        x.plate(0.0, 0.0, &[(-13.0, 14.0), (13.0, 14.0), (18.0, 32.0), (-18.0, 32.0)], k);
        for i in 0..4 {
            x.rect(-10.0, 18.0 + i as f64 * 3.0, 20.0, 1.0, SLOT);
        }
        x.plates(0.0, 0.0, &[(0.0, 28.0), (22.0, 28.0), (40.0, 44.0), (40.0, 84.0), (0.0, 84.0)], k);
        // collar
        x.plates_by(0.0, 0.0, &[(9.0, 20.0), (24.0, 14.0), (30.0, 24.0), (22.0, 36.0), (10.0, 30.0)], a, 0.5, 0.4);
        x.plates(0.0, 0.0, &[(11.0, 22.0), (22.0, 17.0), (25.0, 21.0), (13.0, 27.0)], d);
        // shoulders: tall round drums
        x.plates_by(0.0, 0.0, &[(24.0, 24.0), (34.0, 19.0), (46.0, 24.0), (50.0, 38.0), (46.0, 50.0), (30.0, 48.0), (23.0, 38.0)], a, 0.5, 0.35);
        x.plates(0.0, 0.0, &[(28.0, 44.0), (46.0, 46.0), (45.0, 53.0), (30.0, 53.0)], d);
        x.plates(0.0, 0.0, &[(34.0, 26.0), (42.0, 28.0), (42.0, 31.0), (34.0, 29.0)], y);
        x.plates(0.0, 0.0, &[(31.0, 53.0), (45.0, 53.0), (44.0, 84.0), (34.0, 84.0)], d);
        // chest: the hatch it's flown from, and vents
        x.plates_by(0.0, 0.0, &[(0.0, 34.0), (12.0, 32.0), (24.0, 40.0), (21.0, 58.0), (0.0, 62.0)], a, 0.5, 0.3);
        x.plates(0.0, 0.0, &[(10.0, 37.0), (20.0, 42.0), (19.0, 48.0), (10.0, 45.0)], k);
        x.plate(0.0, 0.0, &[(-7.0, 40.0), (7.0, 40.0), (9.0, 50.0), (0.0, 57.0), (-9.0, 50.0)], d);
        x.plate(0.0, 0.0, &[(-4.0, 43.0), (4.0, 43.0), (5.0, 49.0), (0.0, 53.0), (-5.0, 49.0)], y);
        x.plates(0.0, 0.0, &[(0.0, 63.0), (18.0, 60.0), (15.0, 84.0), (0.0, 84.0)], d);
        // the head: a dark face, a long hood that comes down in the middle, cheek guards and chin
        x.plate(0.0, 0.0, &[(-18.0, -12.0), (18.0, -12.0), (20.0, 2.0), (13.0, 16.0), (-13.0, 16.0), (-20.0, 2.0)], &tones(0x0A0D18));
        x.plates_by(0.0, 0.0, &[(0.0, -27.0), (8.0, -25.0), (17.0, -16.0), (21.0, -5.0), (14.0, -9.0), (5.0, -7.0), (0.0, -2.0)], a, 0.5, 0.3);
        x.plate(0.0, 0.0, &[(-2.5, -27.0), (2.5, -27.0), (2.5, -6.0), (0.0, -1.0), (-2.5, -6.0)], y);
        x.plates(0.0, 0.0, &[(21.0, -6.0), (25.0, -1.0), (23.0, 12.0), (14.0, 20.0), (11.0, 17.0), (17.0, 9.0), (18.0, 0.0)], a);
        x.plates(0.0, 0.0, &[(22.0, -3.0), (27.0, 1.0), (25.0, 9.0), (22.0, 8.0)], d);
        x.plate(0.0, 0.0, &[(-11.0, 12.0), (11.0, 12.0), (13.0, 17.0), (7.0, 23.0), (-7.0, 23.0), (-13.0, 17.0)], a);
        for i in 0..3 {
            let i = i as f64;
            x.rect(-6.0 + i, 15.0 + i * 2.0, 12.0 - i * 2.0, 1.0, SLOT);
        }
    })
}
/// Slanting warning stripes, which move along with `t`.
fn stripes(x: &mut Px, px: f64, y: f64, w: f64, h: i32, t: f64, c: C) {
    let by = (t * 10.0).floor() as i64;
    for j in 0..h {
        for i in 0..w.ceil().max(0.0) as i32 {
            x.dot(px + i as f64, y + j as f64, if ((i + j) as i64 + by).rem_euclid(10) < 5 { c } else { 0x16080A });
        }
    }
}
/// A block of flats: its left side and foot, how wide and high, its colour.
type Block = (f64, f64, f64, f64, C);
/// `lit`: how many of its windows are. `k`: how far it has sunk, from 0 (up) to 1 (gone below the street). `seed`: which one.
fn flats(x: &mut Px, (px, foot, w, high, c): Block, t: f64, lit: f64, k: f64, seed: f64) {
    let h = r(high * (1.0 - k));
    if h <= 0.0 {
        return;
    }
    let top = foot - h;
    let shade = dark(c, 0.3);
    x.rect(px, top, w, h, c);
    x.rect(px + w - 2.0, top, 2.0, h, shade);
    x.rect(px, top, w, 1.0, light(c, 0.25));
    let mut j = 2.0;
    while j < h - 1.0 {
        let mut i = 1.0;
        while i < w - 3.0 {
            if rnd(seed + i * 3.0 + j * 17.0) < lit {
                x.rect(px + i, top + j, 2.0, 1.0, if rnd(seed + i + j) > 0.75 { 0x8FD9FF } else { 0xFFD98A });
            }
            i += 3.0;
        }
        j += 3.0;
    }
    if w > 8.0 && high > 22.0 {
        x.rect(px + w / 2.0, top - 4.0, 1.0, 4.0, shade);
        if (t * 4.0 + seed).sin() > 0.0 {
            x.dot(px + w / 2.0, top - 5.0, 0xFF4A3C);
        }
    }
    if k > 0.02 && k < 0.98 {
        for i in (0..w as i32).step_by(2) {
            x.dot(px + i as f64, foot - 1.0, if i % 4 != 0 { ORANGE } else { PURE });
        }
    }
}
/// Its eyes light up: a streak across each, `v` of its full length.
fn glare(f: &mut Px, cx: f64, cy: f64, c: C, v: f64) {
    if v <= 0.0 {
        return;
    }
    for q in [-1.0, 1.0] {
        let mut i = -9.0 * v;
        while i <= 9.0 * v {
            f.dot(cx + q * 9.5 + i, cy, light(c, 1.0 - i.abs() / 9.0));
            i += 1.0;
        }
    }
}

// ------------------------------------------------------------------------------- the lift ---

mod lift {
    use super::*;
    use std::sync::OnceLock;
    const UP: f64 = 7.35;
    const TOP: f64 = 8.15;
    const END: f64 = 11.7;
    const Q: [f64; 4] = [2.4, 3.9, 5.4, 6.8];
    pub const FILM: Film = Film { end: END, shake, eyes, paint, over: None };
    // (it waits with the next gate shut above it)
    pub const SCENE: Scene = Scene {
        name: "Alert Titan", cells: row, few: 1, many: 1, best: 1, len: 12.4, win: 9.6,
        gates: |_| vec![(25, 2.22), (50, 3.72), (75, 5.22)], rest: 6.62, bar: (0.2, 7.0),
        label: "LAUNCH", lab: 0xFF9A5C, col: |_, _| ORANGE, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn shake(t: f64) -> f64 {
        let ride = if t > 0.95 && t < TOP { 0.35 + 0.5 * quarters(t, &Q) } else { 0.0 };
        Q.iter().map(|a| jolt(t, *a, 1.1, 9.0)).sum::<f64>() + ride + jolt(t, TOP, 2.6, 4.5)
    }
    /// How far up the lift has come, in squares: added up once from how fast it goes, a hundredth of a second at a time.
    fn way(t: f64) -> f64 {
        static WAY: OnceLock<Vec<f64>> = OnceLock::new();
        let l = WAY.get_or_init(|| {
            let mut sum = 0.0;
            (0..1300).map(|i| {
                if i > 0 {
                    sum += keys(i as f64 / 100.0, &[(0.9, 0.0), (1.8, 60.0), (5.4, 110.0), (7.2, 190.0), (TOP, 60.0), (TOP + 0.05, 0.0)]) / 100.0;
                }
                sum
            }).collect()
        });
        l[((t.max(0.0) * 100.0) as usize).min(l.len() - 1)]
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        // the alarm, and the lift's rattle, quicker and quicker
        for i in 0..9 {
            let hz = if i % 2 == 1 { 740.0 } else { 932.0 };
            s.push((900.0 + i as f64 * 760.0, hz, hz, 240.0, 0.07, Square));
        }
        for i in 0..34 {
            let n = i as f64;
            let a = 1000.0 + n * 200.0 - n * n * 0.6;
            s.extend([(a, 70.0 + n * 2.2, 68.0 + n * 2.2, 210.0, 0.13, Square), (a, 300.0 + n * 12.0, 260.0 + n * 12.0, 120.0, 0.05, Hiss)]);
        }
        for a in Q {
            let a = a * 1000.0;
            s.extend([(a - 140.0, 200.0, 520.0, 150.0, 0.16, Hiss), (a, 130.0, 48.0, 280.0, 0.32, Sine), (a, 1700.0, 300.0, 110.0, 0.22, Hiss)]);
        }
        let o = TOP * 1000.0;
        s.extend([(UP * 1000.0, 200.0, 1500.0, 800.0, 0.26, Hiss), (o, 90.0, 38.0, 800.0, 0.38, Sine), (o, 1500.0, 120.0, 600.0, 0.32, Hiss)]);
        s.extend([(o + 650.0, 120.0, 240.0, 500.0, 0.2, Sine), (o + 700.0, 1900.0, 1900.0, 90.0, 0.12, Square), (o + 820.0, 2500.0, 2500.0, 160.0, 0.12, Square)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.52);
        e.y = on * (-2.0 + if t < TOP { 1.2 * (n.c * 23.0).sin() } else { -16.0 * hill(t, TOP - 0.1, TOP + 0.5) });
        e.open = if t < 1.5 {
            mix(1.0, 0.25, ease((t - 0.8) / 0.5))
        } else if t < TOP + 0.55 {
            0.25 + 0.2 * Q.iter().map(|a| bump(t, *a, a + 0.5)).sum::<f64>()
        } else {
            mix(0.25, 1.0, ease((t - TOP - 0.55) / 0.12))
        };
        if t > 0.9 && t < UP {
            e.y -= on * 8.0 * keys(t, &[(1.6, 0.0), (2.0, 1.0), (2.6, 1.0), (2.9, 0.0)]);
        }
        if t > TOP + 0.55 && t < END {
            e.col = Some((0xFFC740, 1.0));
        }
        // a look to each side
        e.x += on * 8.0 * keys(t, &[(TOP + 0.8, 0.0), (TOP + 0.95, -1.0), (TOP + 1.1, -1.0), (TOP + 1.25, 1.0), (TOP + 1.4, 1.0), (TOP + 1.5, 0.0)]);
        e.joyful(t, 9.95, END - 0.4, 5.0);
        vec![e]
    }
    /// The shaft going by, its gates and the sparks off the rails.
    fn shaft(n: &Now, x: &mut Px, f: &mut Px) {
        // (while it waits, the lift goes on up past more of the same)
        let (t, d) = (n.t, way(n.t) + (n.c - n.t) * 100.0);
        let by = |j: i32, step: f64, round: f64| (j as f64 * step + d).rem_euclid(round);
        x.rect(0.0, 0.0, 80.0, 80.0, 0x0B0E1A);
        for j in -1..6 {
            let y = by(j, 20.0, 120.0) - 20.0;
            x.rect(0.0, y, 80.0, 18.0, 0x141A2B);
            x.rect(0.0, y, 80.0, 1.0, 0x232C47);
            x.rect(14.0, y + 6.0, 8.0, 5.0, 0x0B0E1A);
            x.rect(58.0, y + 6.0, 8.0, 5.0, 0x0B0E1A);
            x.rect(38.0, y + 2.0, 4.0, 2.0, ORANGE);
        }
        for px in [4.0, 74.0] {
            x.rect(px - 2.0, 0.0, 5.0, 80.0, 0x39425F);
            x.rect(px - 2.0, 0.0, 1.0, 80.0, 0x6B7698);
            for j in -1..11 {
                x.rect(px - 2.0, by(j, 8.0, 88.0) - 8.0, 5.0, 2.0, 0x232C47);
            }
        }
        for j in -1..3 {
            f.rect_a(0.0, by(j, 40.0, 120.0) - 20.0, 80.0, 8.0, 0xFFC08A, 0.16);
        }
        // a gate for each quarter: it slides apart above, and goes by
        for (i, a) in Q.into_iter().enumerate() {
            let k = ease((t - a + 0.18) / 0.22);
            let y = if t < a { mix(-30.0, 2.0, ease((t - a + 0.9) / 0.6)) } else { 2.0 + (way(t) - way(a)) * 1.1 };
            if t < a - 0.95 || y > 90.0 {
                continue;
            }
            for px in [-40.0 * k, 40.0 + 40.0 * k] {
                f.rect(px, y, 40.0, 13.0, 0x4A5371);
                f.rect(px, y, 40.0, 1.0, 0x8A95B8);
                f.rect(px, y + 12.0, 40.0, 1.0, 0x1A2034);
                stripes(f, px.max(0.0), y + 9.0, (px + 40.0).min(80.0) - px.max(0.0), 3, 0.0, 0xE8B23A);
            }
            if k < 0.5 {
                f.words(&format!("B{}", 4 - i), 40.0, y + 2.5, 1.0, PURE, None, flat);
            }
        }
        if t > 1.0 {
            for i in 0..26 {
                let (m, s) = (i as f64, if i % 2 == 1 { 1.0 } else { -1.0 });
                let go = n.c * 2.4 + rnd(m);
                let u = go % 1.0;
                if rnd(m + go.floor()) < 0.35 + 0.6 * n.k() {
                    f.rect(if s < 0.0 { 7.0 } else { 73.0 } - s * u * 12.0 * rnd(m + 4.0), 70.0 - 20.0 * rnd(m + 8.0) + u * u * 50.0, 1.0, 2.0, if i % 3 != 0 { 0xFFE08A } else { PURE });
                }
            }
        }
        // daylight from above
        if t > UP {
            let k = 80.0 * ease((t - UP) / (TOP - UP));
            for j in 0..k.ceil() as i32 {
                for i in 0..80 {
                    if (bay(i, j) + 0.5) / 16.0 < (k - j as f64) / 26.0 {
                        x.dot(i as f64, j as f64, 0xFFD9A0);
                    }
                }
            }
        }
    }
    fn town(x: &mut Px, c: f64) {
        x.bands(80.0, 0.0, 80.0, &DUSK);
        x.disc(18.0, 30.0, 9.0, 0xFFB45C);
        x.disc(18.0, 30.0, 7.5, 0xFFE0A0);
        for i in 0..4 {
            let i = i as f64;
            x.rect((i * 37.0 + c * 2.0) % 110.0 - 20.0, 14.0 + i * 8.0, 24.0, 2.0, 0x8F2E45);
        }
        for (i, (px, h, w)) in [(-2.0, 44.0, 12.0), (9.0, 30.0, 9.0), (60.0, 34.0, 9.0), (68.0, 52.0, 13.0), (22.0, 22.0, 8.0), (52.0, 24.0, 8.0)].into_iter().enumerate() {
            flats(x, (px, 80.0, w, h, if i % 2 == 1 { 0x2B1A3A } else { 0x38203F }), c, 0.35, 0.0, i as f64 * 31.0);
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, (cx, cy), out) = (n.t, n.c, mid[0], n.t > TOP);
        if out {
            town(x, c);
        } else {
            shaft(n, x, f);
        }
        x.stamp(&body(GREY), cx, cy);
        // the arms that hold it let go
        if t < TOP + 0.55 {
            let (wide, low) = if out { ((t - TOP) * 90.0, (t - TOP) * 60.0) } else { (0.0, 0.0) };
            for s in [-1.0, 1.0] {
                let to = if s < 0.0 { -2.0 - wide } else { 82.0 + wide };
                f.line_by(cx + s * 38.0, cy + 14.0, to, cy + 2.0 + low, 0x12151F, 3.0);
                f.line(cx + s * 38.0, cy + 14.0, to, cy + 1.0 + low, 0x6B7698);
            }
        }
        if out {
            for (i, (px, h, w)) in [(-3.0, 20.0, 11.0), (9.0, 13.0, 9.0), (19.0, 17.0, 8.0), (53.0, 16.0, 9.0), (63.0, 12.0, 8.0), (71.0, 22.0, 12.0)].into_iter().enumerate() {
                flats(f, (px, 80.0, w, h, if i % 2 == 1 { 0x1A1028 } else { 0x22142F }), c, 0.5, 0.0, i as f64 * 17.0 + 5.0);
            }
            f.steam(t, TOP, (20.0, 66.0), (-26.0, -12.0), 1.3, 18, STEAM, 3.0);
            f.steam(t, TOP, (60.0, 66.0), (26.0, -12.0), 1.3, 18, STEAM, 8.0);
            f.burst(t, TOP, (40.0, 74.0), 60, 120.0, &[0xFFE08A, 0x8A95B8, 0xC24C44], 1.0, 90.0, 3.0);
            if t < TOP + 0.08 {
                f.rect(0.0, 0.0, 80.0, 80.0, 0xFFF1D6);
            }
            glare(f, cx, cy - 0.5, 0xFFC740, bump(t, TOP + 0.5, TOP + 0.95));
            // a helicopter
            let h = (c * 16.0) % 130.0 - 20.0;
            f.rect(h, 9.0, 5.0, 2.0, 0x0B0E1A);
            f.rect(h - 4.0, 8.0, 5.0, 1.0, 0x0B0E1A);
            f.dot(h + 1.0, 7.0, 0x0B0E1A);
            if (c * 20.0).sin() > 0.0 {
                f.rect(h - 1.0, 6.0, 7.0, 1.0, 0x6B7698);
            }
            f.dot(h + 4.0, 11.0, if (c * 8.0).sin() > 0.0 { 0xFF4A3C } else { PURE });
        } else {
            stripes(f, 0.0, 0.0, 80.0, 4, c, ORANGE);
            if (c * 3.0).floor() % 2.0 == 1.0 && t > 0.8 {
                f.words("ALERT", 40.0, 6.0, 1.0, ORANGE, Some(0x0B0E1A), flat);
            }
        }
        if t > 9.75 {
            f.words("TITAN IS UP", 40.0, 60.0, 1.0, 0xFFD9A0, Some(INK), drop_in(t, 9.75, 4.0));
            if t > 10.2 {
                f.words(n.new(), 40.0, 68.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}

// ---------------------------------------------------------------------------- the visitor ---

mod visitor {
    use super::*;
    const HOLD: f64 = 7.6;
    const BREAK: f64 = 9.0;
    const END: f64 = 12.0;
    /// it goes down this long before its giant is up
    const DOWN: f64 = 0.85;
    /// and this long before it's up, it waits
    const WAIT: f64 = 0.12;
    const Q: [f64; 4] = [2.7, 4.1, 5.5, 6.9];
    const WHO: [[C; 2]; 8] = [GREEN, GREY, AMBER, BLUE, WINE, LILAC, LEMON, CYAN];
    pub static FILMS: [Film; 7] = [film::<2>(), film::<3>(), film::<4>(), film::<5>(), film::<6>(), film::<7>(), film::<8>()];
    // (it waits with the next giant up and its eyes not lit yet)
    pub const SCENE: Scene = Scene {
        name: "Alert Titan", cells: row, few: 2, many: 8, best: 4, len: 12.7, win: 10.05,
        gates: |n| gates(&times(n), WAIT), rest: 6.78, bar: (0.2, 7.15),
        label: "LAUNCH", lab: 0xFF9A5C, col: |_, _| ORANGE, num: WHITE,
        script: |t, n| {
            let q = times(n);
            (q.iter().map(|a| ease((t as f64 - a + 1.1) / 1.1)).sum::<f64>() / q.len() as f64) as f32
        },
        view: |t, n| if n == 2 { to_and_fro(t as f64, &Q) as f32 } else { along(t, n, 1.0, 6.28) },
        draw: |p, a| show(p, a, a.who.len(), &FILMS[a.who.len() - 2]), sound,
    };
    const fn film<const N: usize>() -> Film {
        Film { end: END, shake: shake::<N>, eyes, paint, over: None }
    }
    /// Everyone's turn. Two of them have two each: up they come, and then each puts up its half of the shield.
    fn times(many: usize) -> Vec<f64> {
        if many == 2 { Q.to_vec() } else { turns(&Q, many) }
    }
    /// When Companion `i` puts up its part of the shield.
    fn guard(i: usize, many: usize) -> f64 {
        if many == 2 { Q[i + 2] } else { HOLD }
    }
    /// With many the turns are close together: nobody is on the way down while the one before still waits.
    fn down(q: &[f64]) -> f64 {
        DOWN.min(gap(q) + WAIT + 0.03)
    }
    fn shake<const N: usize>(t: f64) -> f64 {
        let hold = if t > HOLD && t < BREAK { 0.6 + 1.2 * (t - HOLD) / (BREAK - HOLD) } else { 0.0 };
        times(N).iter().map(|a| jolt(t, a - 0.05, if N > 4 { 1.1 } else { 1.4 }, 8.0)).sum::<f64>() + hold + jolt(t, BREAK, 2.8, 3.5)
    }
    fn sound(b: &mut Beat, many: usize) {
        let (mut s, v) = (vec![], if many > 4 { 0.75 } else { 1.0 });
        for i in 0..9 {
            let hz = if i % 2 == 1 { 740.0 } else { 932.0 };
            s.push((800.0 + i as f64 * 760.0, hz, hz, 260.0, 0.07, Square));
        }
        // the visitor hums
        for i in 0..8 {
            let (n, up) = (i as f64 * 900.0, (i % 3) as f64 * 160.0);
            s.extend([(900.0 + n, 55.0, 50.0, 850.0, 0.13, Sine), (1100.0 + n, 1240.0 + up, 1000.0 + up, 500.0, 0.04, Sine)]);
        }
        for (i, a) in times(many).iter().enumerate() {
            let (hz, a) = (1300.0 + (i % 4) as f64 * 200.0, a * 1000.0);
            if i < many {
                s.extend([(a - DOWN * 1000.0, 300.0, 120.0, 300.0, 0.12 * v, Hiss), (a - 450.0, 90.0, 220.0, 430.0, 0.16 * v, Square), (a - 50.0, 120.0, 42.0, 320.0, 0.36 * v, Sine)]);
                s.extend([(a - 50.0, 1700.0, 250.0, 160.0, 0.24 * v, Hiss), (a + 240.0, hz, hz, 120.0, 0.11 * v, Square)]);
            } else {
                // (half the shield)
                s.extend([(a, 240.0, 960.0, 420.0, 0.17, Sine), (a, 120.0, 42.0, 320.0, 0.26, Sine), (a, 500.0, 1900.0, 300.0, 0.14, Hiss), (a + 240.0, hz, hz, 120.0, 0.11, Square)]);
            }
        }
        let (h, k) = (HOLD * 1000.0, BREAK * 1000.0);
        s.extend([(h, 160.0, 900.0, 1380.0, 0.17, Sine), (h, 80.0, 160.0, 1380.0, 0.17, Square), (h, 400.0, 2000.0, 1380.0, 0.12, Hiss)]);
        s.extend([(k, 80.0, 32.0, 1100.0, 0.38, Sine), (k, 2400.0, 200.0, 1300.0, 0.3, Hiss)]);
        for i in 0..8 {
            let hz = 1500.0 + rnd(i as f64) * 1600.0;
            s.push((k + 300.0 + i as f64 * 80.0, hz, hz, 160.0, 0.05, Sine));
        }
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let on = on(t, END);
        let q = times(n.many);
        let down = down(&q);
        q[..n.many].iter().enumerate().map(|(w, &a)| {
            let (mut e, i) = (EYES, w as f64);
            // (which way the visitor is, and how far)
            let side = if n.many == 4 { [1.0, 0.35, -0.35, -1.0][w] } else { 1.0 - 2.0 * i / (n.many as f64 - 1.0) };
            if t <= a - 0.5 {
                // it looks up at the visitor, then goes down
                let look = ease((t - 1.0) / 0.3);
                e.size = small(t, END, 0.72);
                e.x = on * 13.0 * side * look;
                e.y = mix(on * (14.0 - 14.0 * look), 250.0, ease((t - a + down) / 0.33));
                if t > 1.0 && t < 1.7 {
                    e.size *= 1.0 + 0.08 * bump(t, 1.0, 1.4);
                }
            } else {
                // and comes up as a giant
                e.size = mix(0.5, 1.0, ease((t - END) / 0.5));
                e.y = on * 28.0 + (1.0 - cl((t - a + 0.45) / 0.42)).powi(3) * 260.0 - 6.0 * hill(t, a - 0.05, a + 0.3);
                e.open = mix(0.12, 1.0, ease((t - a - 0.22) / 0.1));
                e.x = on * 9.0 * side * keys(t, &[(a + 0.4, 0.0), (a + 0.6, 1.0), (BREAK, 1.0), (BREAK + 0.3, 0.0)]);
                if n.many == 2 {
                    // it puts its back into it
                    let a = guard(w, 2);
                    e.y -= on * 9.0 * bump(t, a - 0.15, a + 0.4);
                    e.open *= 1.0 - 0.5 * bump(t, a - 0.2, a + 0.5);
                }
                if t > HOLD - 0.1 && t < BREAK {
                    e.open *= 0.55;
                    e.x += 1.2 * (n.c * 60.0 + i).sin();
                }
            }
            e.joyful(t, 10.15 + i * 0.07, END - 0.4, 6.0);
            e
        }).collect()
    }
    /// A great bell with one ring round it and rows of slow lights. `crack`: how far it has cracked; `look`: which way.
    fn guest(x: &mut Px, cx: f64, cy: f64, t: f64, crack: f64, look: f64) {
        const SHADE: C = 0x2A2148;
        const SKIN: C = 0x4A3C78;
        for i in 0..9 {
            let i = i as f64;
            let mut k = 0.0;
            while k < 20.0 + 6.0 * (t * 1.4 + i).sin() {
                x.rect(cx + (i - 4.0) * 11.9 + 2.5 * (k * 0.3 + t * 2.0 + i).sin(), cy + 8.0 + k, 2.0, 1.0, if k % 5.0 != 0.0 { SKIN } else { 0xFF6BD0 });
                k += 1.0;
            }
        }
        for j in -22..=10 {
            let y = j as f64;
            let w = 44.0 * (1.0 - ((y - 10.0) / 33.0).powi(2)).max(0.0).sqrt();
            let mut i = -w;
            while i < w {
                let v = (i + w) / (2.0 * w) + (y + 22.0) / 70.0 + (bay(r(i) as i32, j) / 16.0 - 0.5) * 0.18;
                x.dot(cx + i, cy + y, if v < 0.35 { 0x7A68B8 } else if v < 0.75 { SKIN } else { SHADE });
                i += 1.0;
            }
        }
        for row in 0..3 {
            for i in -6..=6 {
                let (q, i) = (row as f64, i as f64);
                if (i * (6.0 - q)).abs() < 38.0 - q * 7.0 {
                    x.rect(cx + i * (6.0 - q), cy + 4.0 - q * 8.0, 2.0, 2.0, if (t * 3.0 + i * 0.8 + q).sin() > 0.2 { 0xFF6BD0 } else { 0x8A2F78 });
                }
            }
        }
        x.disc(cx, cy - 9.0, 7.0, INK);
        x.disc(cx, cy - 9.0, 5.5, 0xFFD9F2);
        x.disc(cx + 2.4 * look.cos(), cy - 9.0 + 2.0 * look.sin(), 2.8, 0xC2188A);
        for i in 0..120 {
            let (s, z) = (i as f64 / 120.0 * TAU + t * 0.3).sin_cos();
            if s > -0.15 || (z * 62.0).abs() > 42.0 {
                x.rect(cx + z * 62.0, cy + 6.0 + s * 9.0, 2.0, 2.0, if i % 10 < 2 { PURE } else { 0xB8A1FF });
            }
        }
        if crack > 0.0 {
            for q in 0..6 {
                let q = q as f64;
                let (mut px, mut y, mut a, mut k) = (cx, cy - 9.0, q / 6.0 * TAU + 0.4, 0.0);
                while k < 30.0 * crack {
                    a += (rnd(k + q * 31.0) - 0.5) * 0.9;
                    px += a.cos() * 1.5;
                    y += a.sin() * 1.2;
                    x.rect(px, y, 2.0, 1.0, 0xFFF6D0);
                    k += 1.0;
                }
            }
        }
    }
    fn search_light(x: &mut Px, px: f64, a: f64) {
        let (s, z) = a.sin_cos();
        for i in 0..80 {
            let q = i as f64;
            let w = 1.0 + q * 0.09;
            let mut m = -w;
            while m <= w {
                if (q + r(m)) % 2.0 == 0.0 {
                    x.dot(px + z * q + m, 72.0 + s * q, 0x3A4B80);
                }
                m += 2.0;
            }
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, w, centre, q) = (n.t, n.c, n.w, n.w / 2.0, times(n.many));
        // (what a giant stirs up as it comes is gone before the next one's wait)
        let (down, room) = (down(&q), gap(&q) - WAIT);
        let clear = ease((t - BREAK - 0.3) / 1.3);
        let sky: [C; 6] = std::array::from_fn(|i| blend(NIGHT[i], DUSK[i + 1], clear));
        x.bands(w, 0.0, 80.0, &sky);
        for i in 0..n.many * 15 {
            x.dot(rnd(i as f64 + 2.0) * w, rnd(i as f64 + 60.0) * 50.0, 0x8FA4DC);
        }
        let y = mix(-46.0, 20.0, ease((t - 0.5) / 1.4)) + 1.5 * (c * 1.1).sin() - 7.0 * ease((t - HOLD) / 0.5) + if t > HOLD { 1.5 * (c * 31.0).sin() } else { 0.0 };
        if t < BREAK {
            for i in 0..n.many {
                let (px, s) = (i as f64 * 80.0 + [30.0, 38.0, 46.0, 52.0][i % 4], if i % 2 == 0 { 1.0 } else { -1.0 });
                search_light(x, px, -PI / 2.0 + s * 0.45 * (c * 0.9 + px).sin());
            }
        }
        if t < BREAK + 0.06 {
            // it watches the window that's next
            let next = q.iter().position(|q| t < *q);
            let look = if t > HOLD { PI / 2.0 } else { next.map_or(1.57, |i| mix(2.7, 0.44, (i % n.many) as f64 / (n.many - 1) as f64)) };
            guest(x, centre, y, c, if t > HOLD + 0.4 { (t - HOLD - 0.4) / (BREAK - HOLD - 0.4) } else { 0.0 }, look);
        }
        // the back row of the city sinks, and comes home when it's safe
        let sink = if t < BREAK { ease((t - 1.3) / 2.6) } else { 1.0 - ease(t - BREAK - 0.7) };
        for i in 0..(n.many * 15).div_ceil(2) {
            let m = i as f64;
            let px = m * 11.0 - 4.0;
            let h = 16.0 + rnd(m) * 30.0 - if px > centre - 50.0 && px < centre + 40.0 { 10.0 } else { 0.0 };
            flats(x, (px, 80.0, 10.0, h, if i % 2 == 1 { 0x141B38 } else { 0x1A2246 }), c, 0.22 + 0.6 * clear, sink * (0.78 + 0.2 * rnd(m + 3.0)), m * 13.0);
        }
        for (i, ((cx, cy), &a)) in mid.iter().zip(&q).enumerate() {
            let (left, m, who) = (i as f64 * 80.0, i as f64, WHO[i]);
            x.with(|x| f.with(|f| {
                x.only(left, 0.0, 80.0, 80.0);
                f.only(left, 0.0, 80.0, 80.0);
                // the hatch in the street
                if t > a - down - 0.1 && t < a + 0.5 {
                    let w = 30.0 * ease((t - a + down - 0.1) / 0.3) * (1.0 - ease((t - a - 0.2) / 0.3));
                    x.rect(left + 40.0 - w, 76.0, 2.0 * w, 4.0, 0xFF9A5C);
                    let mut j = 0.0;
                    while j < w * 2.0 {
                        x.rect(left + 40.0 - w + j, 74.0 - 3.0 * rnd(j + (c * 20.0).floor()), 1.0, 3.0, 0xFFE08A);
                        j += 2.0;
                    }
                }
                if t > a - 0.5 && t < END + 0.6 {
                    x.stamp(&body(who), *cx, *cy);
                    let mut puffs = |a: f64, long: f64, seed: f64| for s in [-1.0, 1.0] {
                        f.steam(t, a, (cx + s * 28.0, 74.0), (s * 14.0, -16.0), long, 14, STEAM, m * 5.0 + seed + s);
                    };
                    if t < a + 0.9 {
                        puffs(a - 0.1, ((room + 0.1) / 1.15).min(1.0), 1.0);
                    }
                    if n.many == 2 {
                        puffs(guard(i, 2) - 0.05, 1.0, 41.0);
                        let a = guard(i, 2);
                        glare(f, *cx, *cy, who[1], bump(t, a - 0.05, a + 0.45));
                    }
                    glare(f, *cx, *cy, who[1], bump(t, a + 0.18, a + room.min(0.6)));
                }
            }));
        }
        // the front row: low roofs
        for i in 0..(w / 12.0).ceil() as i32 {
            let m = i as f64;
            flats(f, (m * 12.0 - 3.0, 80.0, 11.0, 5.0 + rnd(m + 77.0) * 7.0, if i % 2 == 1 { 0x0B1024 } else { 0x0F1530 }), c, 0.3 + 0.5 * clear, 0.0, m * 7.0 + 3.0);
        }
        if t > guard(0, n.many) && t < BREAK + 0.1 {
            shield(n, f);
        }
        if t > BREAK {
            let u = (t - BREAK) / 1.1;
            if u < 1.0 {
                // (right to the ends of the row)
                let far = if n.many > 4 { centre + 10.0 } else { 170.0 };
                f.ring_by(centre, y, (far * u, 80.0 * u), PURE, 3.0);
                f.ring_by(centre, y, ((far - 40.0) * u, 60.0 * u), 0xFF6BD0, 2.0);
            }
            f.burst(t, BREAK, (centre, y), if n.many > 4 { n.many as i32 * 42 } else { 170 }, 190.0 * (n.many as f64 / 5.0).max(1.0), &[0xFFD9F2, 0xFF6BD0, 0xB8A1FF, 0xFFF6D0, 0x7A68B8], 1.7, 26.0, 3.0);
            for i in 0..(n.many * 23).div_ceil(2) {
                let m = i as f64;
                let v = t - BREAK - 0.3 - rnd(m) * 0.8;
                if v > 0.0 && v < 2.2 {
                    f.rect(rnd(m + 7.0) * w + 5.0 * (v * 4.0 + m).sin(), v * 38.0 - 4.0, 1.0, 2.0, [0xFFD9F2, 0xB8A1FF, 0xFFF6D0][i % 3]);
                }
            }
            if t < BREAK + 0.08 {
                f.rect(0.0, 0.0, w, 80.0, PURE);
            }
        }
        if t < HOLD {
            stripes(f, 0.0, 0.0, w, 3, c, ORANGE);
        }
        if t > 10.15 {
            // (with an odd number there's a giant's head in the middle: one goes just above it, the other below)
            let (words, new) = if n.many % 2 == 1 { (1.0, 66.0) } else { (4.0, 22.0) };
            f.words("CITY SAFE", centre, words, 3.0, 0xFFF6D0, Some(INK), drop_in(t, 10.15, 6.0));
            if t > 10.65 {
                f.words(n.new(), centre, new, 2.0, PURE, Some(INK), flat);
            }
        }
    }
    /// An arc from each that join into one, and the sparks where the visitor leans on it.
    fn shield(n: &Now, f: &mut Px) {
        let (t, c, centre) = (n.t, n.c, n.w / 2.0);
        let push = cl((t - HOLD) / (BREAK - HOLD));
        for (w, who) in WHO[..n.many].iter().enumerate() {
            let k = ease((t - guard(w, n.many)) / 0.45);
            if k <= 0.0 {
                continue;
            }
            for i in -40i32..=40 {
                if i.abs() as f64 > 40.0 * k {
                    continue;
                }
                let px = (w as i32 * 80 + 40 + i) as f64;
                let y = 19.0 - 8.0 * ((px - centre) / centre * 1.45).cos() - push * 3.0 + 1.2 * (px * 0.3 + c * 22.0).sin();
                f.rect(px, y, 1.0, 3.0, if (px + (c * 30.0).floor()) % 6.0 < 1.0 { PURE } else { who[1] });
                if i % 2 == 0 {
                    f.rect(px, y + 3.0, 1.0, 2.0, blend(who[1], 0x0A0E24, 0.45));
                }
            }
        }
        for i in 0..if t > HOLD { 60 } else { 0 } {
            let m = i as f64;
            let (q, off) = ((c * 3.0 + rnd(m)) % 1.0, (rnd(m + 9.0) - 0.5) * 100.0);
            f.rect(centre + off + off * q * 0.3, 12.0 - 9.0 * q + 30.0 * q * q, 1.0, 2.0, if i % 3 != 0 { 0xFF6BD0 } else { PURE });
        }
    }
}
pub const SOLO: Scene = lift::SCENE;
pub const GROUP: Scene = visitor::SCENE;

#[cfg(test)]
#[test]
fn theme_titan() {
    super::tests::same_as_film("titan", &lift::FILM, &visitor::FILMS[2]);
    super::tests::sounds_like_film("titan", [&SOLO, &GROUP]);
}
