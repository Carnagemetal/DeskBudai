//! Samurai. One Cut: eyes shut until all of it is in, then one cut, and the night falls in two. The group: one after another
//! they take their stance, and they cut together.

use super::kit::*;
use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, put, show};

/// Each clan's lacing: the light and the dark of it.
const RED: [C; 2] = [0xB5302E, 0x7E1D22];
const BLUE: [C; 2] = [0x2F5FA8, 0x1D3C70];
const GREEN: [C; 2] = [0x2E8B6A, 0x1B5A45];
const PURPLE: [C; 2] = [0x6B49B8, 0x43297F];
const ORANGE: [C; 2] = [0xD9772B, 0x944A14];
const TEAL: [C; 2] = [0x23909E, 0x125A66];
const PINK: [C; 2] = [0xC94F86, 0x842B54];
const SILVER: [C; 2] = [0xA9B0C4, 0x6A7188];
const PALE_GOLD: C = 0xFFF1B8;
const DAY: [C; 6] = [0x7E376C, 0xA5456E, 0xC95A68, 0xE27561, 0xF0935C, 0xF7B064];
const NIGHT: [C; 6] = [0x0B1030, 0x10183F, 0x172350, 0x1F2F61, 0x2A3E72, 0x385083];
const INK: C = 0x3A1520;

#[derive(Clone, Copy, PartialEq)]
enum Crest {
    Moon,
    Sun,
    Horns,
    Fan,
    Fins,
    Ring,
    Leaf,
    Peak,
}
/// A helmet: its bowl, brow plate and hanging side plates; the crest says who it is. (`cx`, `cy`): the middle of the eyes.
/// `shine`: a glint goes across it, from 0 to 1.
fn kabuto(x: &mut Px, cx: f64, cy: f64, [c, d]: [C; 2], crest: Crest, shine: f64) {
    const K1: C = 0x20202E;
    for j in 0..11 {
        let j = j as f64;
        let w = 2.0 * r(20.0 * (1.0 - ((10.5 - j) / 11.5).powi(2)).sqrt());
        x.rect(cx - w / 2.0, cy - 24.0 + j, w, 1.0, K1);
        for i in -3..=3 {
            x.dot(cx + i as f64 * w / 7.4, cy - 24.0 + j, if i < 0 { 0x5A5C7A } else { 0x3A3B52 });
        }
    }
    x.rect(cx - 2.0, cy - 26.0, 4.0, 2.0, GOLD);
    x.rect(cx - 22.0, cy - 13.0, 44.0, 3.0, GOLD);
    x.rect(cx - 22.0, cy - 11.0, 44.0, 1.0, 0xB07F1C);
    x.rect(cx - 24.0, cy - 12.0, 3.0, 2.0, GOLD);
    x.rect(cx + 21.0, cy - 12.0, 3.0, 2.0, GOLD);
    for s in [-1.0, 1.0] {
        for j in 0..5 {
            let n = j as f64;
            let (px, y) = (cx + s * (22.0 + n * 1.1), cy - 10.0 + n * 5.0);
            x.rect(px - 3.5, y, 7.0, 4.0, if j % 2 == 1 { d } else { c });
            x.rect(px - 3.5, y + 4.0, 7.0, 1.0, K1);
            for i in 0..3 {
                x.rect(px - 2.5 + i as f64 * 2.4, y + 1.0, 1.0, 2.0, GOLD);
            }
        }
    }
    let b = cy - 14.0;
    match crest {
        Crest::Moon => {
            for j in -11..=2 {
                for i in -13..=13 {
                    let (n, m) = (i as f64, j as f64);
                    if n.hypot(m + 4.0) <= 11.6 && n.hypot(m + 8.0) > 9.6 {
                        x.dot(cx + n, b + m - 1.0, if i < -3 { PALE_GOLD } else { GOLD });
                    }
                }
            }
        }
        Crest::Sun => {
            for i in 0..8 {
                let (s, z) = (i as f64 / 8.0 * TAU).sin_cos();
                x.line(cx + z * 5.0, b - 6.0 + s * 5.0, cx + z * 8.0, b - 6.0 + s * 8.0, GOLD);
            }
            x.disc(cx, b - 6.0, 4.6, GOLD);
            x.disc(cx - 1.0, b - 7.0, 2.4, PALE_GOLD);
        }
        Crest::Horns => {
            for s in [-1.0, 1.0] {
                for i in 0..=11 {
                    let u = i as f64 / 11.0;
                    x.rect(cx + s * (3.0 + 9.0 * (u * 1.5).sin()) - 1.0, b - 1.0 - 12.0 * u, if i < 8 { 2.0 } else { 1.0 }, 2.0, if u > 0.6 { PALE_GOLD } else { GOLD });
                }
            }
        }
        Crest::Fan => {
            for i in -4i32..=4 {
                let (s, z) = (-PI / 2.0 + i as f64 * 0.29).sin_cos();
                x.line_by(cx, b, cx + z * 11.0, b + s * 11.0, if i % 2 != 0 { PALE_GOLD } else { GOLD }, 2.0);
            }
            x.disc(cx, b - 1.0, 2.0, 0xB5302E);
        }
        Crest::Fins => {
            for j in 0..13 {
                let (n, w) = (j as f64, if j < 3 { 2.0 } else { 3.0 });
                x.rect(cx - 2.5 - n * 0.35 - w, b - n, w, 1.0, PALE_GOLD);
                x.rect(cx + 2.5 + n * 0.35, b - n, w, 1.0, GOLD);
            }
        }
        Crest::Ring => {
            x.ring_by(cx, b - 6.0, (6.0, 6.0), GOLD, 2.0);
            x.ring(cx - 0.5, b - 6.5, 5.6, PALE_GOLD);
            x.disc(cx, b - 6.0, 1.6, 0xB5302E);
        }
        Crest::Leaf => {
            for a in [-2.5f64, -1.57, -0.64] {
                let (s, z) = a.sin_cos();
                for i in 2..12 {
                    let n = i as f64;
                    let w = 1.0 + 3.4 * ((n - 1.0) / 11.0 * PI).sin();
                    x.disc(cx + z * n, b - 1.0 + s * n, w / 2.0, if i % 3 != 0 { GOLD } else { PALE_GOLD });
                }
            }
        }
        Crest::Peak => {
            for j in 0..12 {
                let (n, w) = (j as f64, j as f64 * 1.7 + 1.0);
                x.rect(cx - w / 2.0, b - 12.0 + n, w, 1.0, if j < 4 { PURE } else { GOLD });
                x.rect(cx - w / 2.0, b - 12.0 + n, w * 0.3, 1.0, PALE_GOLD);
            }
        }
    }
    if shine > 0.0 && shine < 1.0 {
        for j in 0..11 {
            let px = cx - 22.0 + 44.0 * shine - j as f64 * 0.6;
            if (px - cx).abs() < 19.0 {
                x.rect(px, cy - 24.0 + j as f64, 2.0, 1.0, PURE);
            }
        }
    }
}
/// Petal `i` on the wind, over `w` squares.
fn petal(x: &mut Px, i: i32, t: f64, w: f64, fast: f64) {
    let n = i as f64;
    let cy = 5.0 + rnd(n) * 4.0;
    let u = ((t * fast + rnd(n + 30.0) * cy) % cy) / cy;
    let px = ((rnd(n + 3.0) * (w + 50.0) - u * (26.0 + rnd(n) * 20.0) + 5.0 * (u * 9.0 + n).sin()) % (w + 10.0) + w + 10.0) % (w + 10.0) - 5.0;
    x.rect(px, u * 86.0 - 3.0, if (u * 30.0 + n).sin() > 0.0 { 2.0 } else { 1.0 }, 1.0, if i % 3 != 0 { 0xFFB7CE } else { 0xFF8FB1 });
}
fn bamboo(x: &mut Px, px: f64, top: f64, foot: f64, w: f64, c: C) {
    let (d, l) = (dark(c, 0.35), light(c, 0.3));
    x.rect(px, top, w, foot - top, c);
    x.rect(px + w - 1.0, top, 1.0, foot - top, d);
    if w > 2.0 {
        x.rect(px, top, 1.0, foot - top, l);
    }
    let mut y = top + 4.0;
    while y < foot {
        x.rect(px - 1.0, y, w + 2.0, 1.0, d);
        x.rect(px, y + 1.0, w, 1.0, l);
        y += 11.0;
    }
}
fn leaf(x: &mut Px, px: f64, y: f64, s: f64, c: C) {
    for i in 0..6 {
        x.rect(px + s * i as f64, y + i as f64 * 0.6, 2.0, 1.0, c);
    }
}
/// The night in two halves that slide apart along the line (`cut` is how high it is at a place across), `by` so far.
fn halves(x: &mut Px, n: &Px, w: f64, cut: impl Fn(f64) -> f64, by: f64, since: f64) {
    for up in [true, false] {
        x.with(|x| {
            x.shift(0.0, r(if up { -by } else { by }));
            x.only_side((-9.0, cut(-9.0)), (w + 9.0, cut(w + 9.0)), up);
            x.show(n, 0.0, 0.0);
            x.show(n, r(if up { -4.0 } else { 4.0 } * ease(since / 0.12)), 0.0);
        });
    }
}

// -------------------------------------------------------------------------------- one cut ---

mod one {
    use super::*;
    const FULL: f64 = 6.6;
    const CUT: f64 = 7.35;
    /// it goes back in its sheath with a click, and only then does everything fall apart
    const CLICK: f64 = 8.15;
    const END: f64 = 11.2;
    const Q: [f64; 4] = [2.2, 3.7, 5.2, FULL];
    pub const FILM: Film = Film { end: END, shake: super::super::still, eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "Samurai", cells: row, few: 1, many: 1, best: 1, len: 12.0, win: 8.75,
        gates: |_| vec![(25, 2.1), (50, 3.6), (75, 5.1)], rest: 6.5, bar: (0.2, 6.85),
        label: "FOCUS", lab: 0xFF9E8C, col: |_, _| 0xD94A4A, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn cut(x: f64) -> f64 {
        70.0 - x * 0.62
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        for i in 0..4 {
            let a = i as f64 * 1500.0;
            s.extend([(800.0 + a, 220.0, 218.0, 700.0, 0.10, Sine), (800.0 + a, 330.0, 327.0, 900.0, 0.07, Sine), (1300.0 + a, 900.0, 500.0, 300.0, 0.03, Hiss)]);
        }
        for a in Q {
            s.extend([(a * 1000.0, 1100.0, 700.0, 60.0, 0.14, Sine), (a * 1000.0 + 10.0, 2400.0, 900.0, 30.0, 0.08, Hiss)]);
        }
        let (c, k) = (CUT * 1000.0, CLICK * 1000.0);
        s.extend([(c - 60.0, 3000.0, 5200.0, 110.0, 0.12, Hiss), (c, 2600.0, 4200.0, 420.0, 0.13, Sine), (c + 20.0, 3900.0, 3700.0, 700.0, 0.08, Sine)]);
        s.extend([(k - 40.0, 1900.0, 1200.0, 35.0, 0.22, Hiss), (k - 20.0, 700.0, 300.0, 60.0, 0.18, Sine), (k + 80.0, 300.0, 90.0, 700.0, 0.2, Hiss), (k + 330.0, 120.0, 50.0, 300.0, 0.25, Sine), (k + 480.0, 100.0, 45.0, 300.0, 0.2, Sine)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.78);
        e.y = on * mix(17.0, 6.0, ease((t - 8.6) / 0.4));
        if t < CUT - 0.05 {
            e.open = if t < 1.2 { 1.0 } else { mix(1.0, 0.05, ease((t - 1.2) / 0.7) * on).max(0.09) };
        } else {
            e.open *= if t < CUT + 0.02 { 0.6 } else { mix(0.32, 1.0, ease((t - CLICK - 0.25) / 0.25)) };
        }
        if t < FULL {
            e.y += on * 1.5 * (n.c * 1.6).sin();
        }
        if t > CUT - 0.04 && t < CUT + 0.2 {
            e.x += 24.0 * (-14.0 * (t - CUT).max(0.0)).exp();
        }
        e.joyful(t, 9.0, END - 0.4, 12.0);
        vec![e]
    }
    /// The bamboo by moonlight. `t`: for the wind.
    fn night(x: &mut Px, t: f64) {
        x.bands(80.0, 0.0, 80.0, &NIGHT);
        x.disc(57.0, 17.0, 13.0, 0x8FA0C8);
        x.disc(57.0, 17.0, 12.0, 0xF4EFD8);
        for (a, b, w, h) in [(52.0, 12.0, 4.0, 2.0), (59.0, 20.0, 3.0, 2.0), (56.0, 24.0, 5.0, 1.0)] {
            x.rect(a, b, w, h, 0xDDD6B8);
        }
        for i in 0..14 {
            x.dot(rnd(i as f64 + 2.0) * 80.0, rnd(i as f64 + 60.0) * 36.0, 0xC9D4F2);
        }
        let sw = (t * 0.9).sin() * 0.8;
        for px in [21.0, 34.0, 48.0, 64.0] {
            bamboo(x, px + sw * 0.5, 0.0, 80.0, 2.0, 0x24485A);
        }
        for (px, w, c) in [(4.0, 4.0, 0x3F8F5B), (13.0, 3.0, 0x357C50), (66.0, 3.0, 0x357C50), (73.0, 4.0, 0x3F8F5B)] {
            bamboo(x, px + sw, 0.0, 80.0, w, c);
        }
        for (px, y, s) in [(8.0, 9.0, 1.0), (17.0, 22.0, 1.0), (4.0, 30.0, -1.0), (72.0, 12.0, -1.0), (66.0, 28.0, -1.0), (77.0, 36.0, 1.0), (12.0, 48.0, 1.0), (70.0, 52.0, -1.0)] {
            leaf(x, px + sw, y, s, 0x5CB87A);
        }
        x.rect(0.0, 72.0, 80.0, 8.0, 0x16241F);
        for i in 0..20 {
            x.rect(rnd(i as f64) * 80.0, 71.0 + rnd(i as f64 + 9.0) * 3.0, 1.0, 2.0, 0x2C5A41);
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, (cx, cy)) = (n.t, mid[0]);
        let mut dark = Px::new(80, 80);
        // (the wind drops as it cuts)
        night(&mut dark, n.c - t + t.min(CUT) + (t - CLICK).max(0.0) * 0.3);
        // the strip of paper with the old number
        dark.rect(27.0, 60.0, 26.0, 13.0, 0x5E1D22);
        dark.rect(28.0, 61.0, 24.0, 11.0, 0xF2E6C8);
        dark.words(n.old("DUEL"), 40.0, 64.0, 1.0, 0x2A1A1E, None, flat);
        // day behind the night
        x.bands(80.0, 0.0, 80.0, &DAY);
        x.disc(40.0, 34.0, 24.0, 0xFBC884);
        x.disc(40.0, 34.0, 20.0, 0xF0584A);
        for (px, w) in [(4.0, 4.0), (13.0, 3.0), (66.0, 3.0), (73.0, 4.0)] {
            bamboo(x, px, cut(px), 80.0, w, 0x3F8F5B);
        }
        x.rect(0.0, 72.0, 80.0, 8.0, 0x4A7A4E);
        if t <= CLICK {
            x.show(&dark, 0.0, 0.0);
        } else {
            let by = (t - CLICK).powi(2) * 46.0;
            if by < 140.0 {
                halves(x, &dark, 80.0, cut, by, t - CLICK);
            }
        }
        if t > CUT && t < CLICK + 0.1 {
            for px in 0..80 {
                x.dot(px as f64, cut(px as f64), if t < CUT + 0.35 { PURE } else { 0x0B1030 });
            }
        }
        if t < CUT {
            (0..14).for_each(|i| petal(x, i, n.c, 80.0, 1.0));
        }
        kabuto(f, cx, cy, RED, Crest::Moon, (t - 1.1) / 0.5);
        if t < CUT {
            (14..20).for_each(|i| petal(f, i, n.c, 80.0, 1.0));
            // the blade: ready at the side, then one white line
            let k = ease((t - 5.6) / 0.8);
            if k > 0.0 {
                let px = mix(-26.0, 6.0, k);
                f.rect(px - 4.0, 68.0, 20.0, 3.0, 0x20202E);
                for i in 0..6 {
                    f.dot(px - 3.0 + i as f64 * 3.0, 69.0, 0xB5302E);
                }
                f.rect(px + 16.0, 66.0, 2.0, 7.0, GOLD);
                let out = 8.0 * ease((t - 6.7) / 0.35);
                f.rect(px + 18.0, 68.0, out, 2.0, 0xF2F5FA);
                if out > 4.0 {
                    f.spark(px + 18.0 + out, 68.0, 1.0 + r(2.0 * (n.c * 9.0).sin().abs()), PURE);
                }
            }
        }
        if t > CUT - 0.06 && t < CUT + 0.02 {
            f.rect(0.0, 0.0, 80.0, 80.0, 0x05060F);
        }
        let u = (t - CUT) / 0.42;
        if u > 0.0 && u < 1.0 {
            let w = 6.0 * (1.0 - u).powi(2);
            for px in 0..80 {
                let (px, q) = (px as f64, (PI * px as f64 / 80.0).sin());
                f.rect(px, cut(px) - w * q / 2.0, 1.0, (w * q).max(1.0), PURE);
            }
        }
        if t > CLICK {
            for i in 0..40 {
                let m = i as f64;
                let v = (t - CLICK) * (0.5 + rnd(m) * 0.7);
                if v < 1.6 {
                    let px = rnd(m + 7.0) * 80.0;
                    f.rect(px + 10.0 * (v * 4.0 + m).sin(), cut(px) - 10.0 * v + 34.0 * v * v, 2.0, 1.0, if i % 3 != 0 { 0x5CB87A } else { 0xFFB7CE });
                }
            }
        }
        if t > 8.8 {
            f.words("ONE CUT", 40.0, 58.0, 1.0, PALE_GOLD, Some(INK), drop_in(t, 8.8, 4.0));
            if t > 9.15 {
                f.words(n.new(), 40.0, 66.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}

// ---------------------------------------------------------------------------- the blades ----

/// Two to eight of them. Two draw their blades in turn, half and then all the way; more take one turn each. With an odd number
/// the sun comes up behind the middle one, and the castle stands beside it.
mod four {
    use super::*;
    const FULL: f64 = 6.7;
    const CUT: f64 = 7.4;
    const CLICK: f64 = 8.2;
    const END: f64 = 11.3;
    /// how long before a turn it waits: the last blade's spark is out, and the next one's eyes are still shut
    const LEAD: f64 = 0.15;
    const WHO: [([C; 2], Crest); 8] = [
        (GREEN, Crest::Horns), (RED, Crest::Sun), (BLUE, Crest::Moon), (PURPLE, Crest::Fan),
        (ORANGE, Crest::Fins), (TEAL, Crest::Ring), (PINK, Crest::Leaf), (SILVER, Crest::Peak),
    ];
    /// Where the cherry trees stand and which way they lean, and the lanterns, for each number of windows.
    const TREES: [&[(f64, f64)]; 7] = [
        &[(0.0, 1.0), (158.0, -1.0)],
        &[(82.0, 1.0), (236.0, -1.0)],
        &[(82.0, 1.0), (316.0, -1.0)],
        &[(82.0, 1.0), (322.0, -1.0), (396.0, -1.0)],
        &[(82.0, 1.0), (322.0, 1.0), (476.0, -1.0)],
        &[(82.0, 1.0), (242.0, 1.0), (478.0, -1.0), (556.0, -1.0)],
        &[(82.0, 1.0), (242.0, 1.0), (478.0, -1.0), (636.0, -1.0)],
    ];
    const LAMPS: [&[f64]; 7] = [&[], &[4.0], &[4.0, 238.0], &[4.0, 162.0], &[4.0, 162.0, 398.0], &[4.0, 162.0, 402.0], &[4.0, 162.0, 402.0, 558.0]];

    /// When someone takes its stance: Companion 0, 1, 2 and so on, and with two of them 0, 1, 0, 1.
    fn stances(many: usize) -> Vec<f64> {
        turns(&[2.3, 3.8, 5.3, FULL], if many == 2 { 4 } else { many })
    }
    /// How long after the first one Companion `c` cuts, and how much of the way up the scale it is: closer for more of them.
    fn after(c: usize, many: usize) -> f64 {
        c as f64 * (3.0 / (many as f64 - 1.0)).min(1.0)
    }
    pub const FILM: Film = Film { end: END, shake: |t| jolt(t, CLICK + 0.55, 1.4, 6.0), eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "Samurai", cells: row, few: 2, many: 8, best: 4, len: 12.1, win: 8.95,
        gates: |n| gates(&stances(n), LEAD), rest: 6.55, bar: (0.2, 6.95),
        label: "FOCUS", lab: 0xFF9E8C, col: |_, _| 0xD94A4A, num: WHITE,
        script: |t, n| quarters(t as f64, &stances(n)) as f32, view, draw: |p, a| show(p, a, a.who.len(), &FILM), sound,
    };
    fn view(t: f32, many: usize) -> f32 {
        if many == 2 {
            // (from one to the other and back again)
            return keys(t as f64, &[(2.6, 0.0), (3.4, 1.0), (4.1, 1.0), (4.9, 0.0), (5.6, 0.0), (6.3, 1.0)]) as f32;
        }
        along(t, many, 1.0, 6.05)
    }
    /// How high the cut is at a place across: from corner to corner, however wide it is.
    fn cut(w: f64) -> impl Fn(f64) -> f64 {
        move |x| 62.0 - x * 0.145 * 320.0 / w
    }
    fn sound(b: &mut Beat, many: usize) {
        let (mut s, q) = (vec![], stances(many));
        // a drum, a little quicker each time
        for i in 0..26 {
            let (n, soft) = (i as f64, i % 4 != 0);
            s.push((900.0 + n * 230.0 - n * n * 0.6, if soft { 95.0 } else { 75.0 }, if soft { 60.0 } else { 45.0 }, 150.0, if soft { 0.10 } else { 0.2 } * (0.6 + n * 0.02), Sine));
        }
        let loud = if many > 4 { 0.1 } else { 0.12 };
        for (i, a) in q.iter().enumerate() {
            let (i, a) = (i as f64 * 3.0 / (q.len() - 1) as f64, a * 1000.0);
            s.extend([(a - 90.0, 2600.0 + i * 300.0, 4200.0, 110.0, loud, Hiss), (a, 2200.0 + i * 250.0, 2600.0 + i * 250.0, 340.0, loud, Sine)]);
        }
        let (c, k) = (CUT * 1000.0, CLICK * 1000.0);
        s.push((c - 60.0, 3000.0, 5200.0, 120.0, 0.13, Hiss));
        for i in 0..many {
            let i = after(i, many);
            s.push((c + i * 45.0, 2400.0 + i * 300.0, 4000.0, 420.0, if many > 4 { 0.36 / many as f64 } else { 0.09 }, Sine));
        }
        s.extend([(k - 40.0, 1900.0, 1200.0, 35.0, 0.24, Hiss), (k - 20.0, 700.0, 300.0, 60.0, 0.18, Sine), (k + 60.0, 300.0, 60.0, 900.0, 0.24, Hiss), (k + 560.0, 110.0, 40.0, 500.0, 0.34, Sine)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, turns) = (n.t, stances(n.many));
        let on = on(t, END);
        (0..n.many).map(|i| {
            let (mut e, c, q) = (EYES, i as f64, turns[i]);
            e.size = small(t, END, 0.76);
            e.y = on * mix(17.0, 14.0, ease((t - 8.6) / 0.4));
            e.open = if t < 1.1 {
                1.0
            } else if t < q - 0.1 {
                mix(1.0, 0.09, ease((t - 1.1 - c * 0.08) / 0.5))
            } else if t < CUT - 0.1 {
                mix(0.09, 0.55, ease((t - q + 0.1) / 0.12))
            } else if t < CLICK + 0.2 {
                0.5
            } else {
                mix(0.5, 1.0, ease((t - CLICK - 0.2) / 0.2))
            };
            if t < CUT {
                e.x += jolt(t, latest(&turns, i, n.many, t), 22.0, 9.0);
                e.y += on * 1.4 * (n.c * 1.7 + c * 0.7).sin();
            }
            e.x += jolt(t, CUT + after(i, n.many) * 0.045, 30.0, 10.0);
            e.joyful(t, 9.05 + c * 0.07, END - 0.4, 12.0);
            e
        }).collect()
    }
    /// When Companion `c` last took its stance, or will first: with two of them each does it twice.
    fn latest(turns: &[f64], c: usize, many: usize, t: f64) -> f64 {
        if many == 2 && t > turns[c + 2] { turns[c + 2] } else { turns[c] }
    }
    fn castle(x: &mut Px, px: f64, y: f64, c: C, l: C) {
        for (w, h, up) in [(46.0, 12.0, 0.0), (36.0, 10.0, 14.0), (26.0, 9.0, 26.0), (16.0, 8.0, 37.0)] {
            let top = y - up - h;
            x.rect(px - w / 2.0 + 3.0, top, w - 6.0, h, c);
            x.rect(px - w / 2.0 - 1.0, top - 2.0, w + 2.0, 2.0, l);
            x.rect(px - w / 2.0 - 3.0, top - 3.0, 4.0, 2.0, l);
            x.rect(px + w / 2.0 - 1.0, top - 3.0, 4.0, 2.0, l);
            let mut i = 0.0;
            while i < w / 9.0 {
                x.rect(px - w / 2.0 + 6.0 + i * 8.0, top + 4.0, 2.0, 3.0, 0xFFC76B);
                i += 1.0;
            }
        }
        x.rect(px - 4.0, y - 52.0, 8.0, 3.0, l);
        x.rect(px, y - 56.0, 1.0, 5.0, l);
    }
    fn tree(x: &mut Px, px: f64, y: f64, s: f64) {
        x.line_by(px, y, px + 4.0 * s, y - 20.0, 0x3A2434, 3.0);
        x.line_by(px + 4.0 * s, y - 18.0, px + 16.0 * s, y - 28.0, 0x3A2434, 2.0);
        for (a, b, q) in [(2.0, -26.0, 9.0), (12.0, -31.0, 8.0), (20.0, -26.0, 6.0), (-6.0, -22.0, 6.0)] {
            x.disc(px + a * s, y + b, q, 0xB85A85);
            x.disc(px + a * s - 1.0, y + b - 2.0, q * 0.7, 0xE58BAE);
        }
    }
    fn trees(x: &mut Px, many: usize) {
        for (px, s) in TREES[many - 2] {
            tree(x, *px, 69.0, *s);
        }
    }
    fn night(x: &mut Px, n: &Now) {
        let (w, many) = (n.w, n.many);
        x.bands(w, 0.0, 80.0, &NIGHT);
        for i in 0..r(w * 50.0 / 320.0) as i32 {
            x.dot(rnd(i as f64 + 2.0) * w, rnd(i as f64 + 60.0) * 40.0, 0xC9D4F2);
        }
        // (between two of them, or at the side when there are only two)
        let moon = if many == 2 { 7.0 } else { 80.0 };
        x.disc(moon, 14.0, 11.0, 0x8FA0C8);
        x.disc(moon, 14.0, 10.0, 0xF4EFD8);
        // clouds go round: they come in at the left again once they're out at the right
        let round = match many {
            2 | 3 => w + 120.0,
            4 => 400.0,
            _ => many as f64 * 110.0,
        };
        for i in 0..many {
            let (px, y) = ((i as f64 * 110.0 + n.c * 3.0) % round - 50.0, (i % 4) as f64 * 5.0);
            x.rect(px, 22.0 + y, 46.0, 2.0, 0x2E4176);
            x.rect(px + 8.0, 20.0 + y, 26.0, 2.0, 0x2E4176);
        }
        for px in 0..w as i32 {
            let px = px as f64;
            let h = 10.0 * (px / 38.0).sin() + 7.0 * (px / 17.0 + 2.0).sin() + 18.0;
            x.rect(px, 68.0 - h, 1.0, h, 0x16204A);
        }
        castle(x, w / 2.0 + if many % 2 == 1 { 40.0 } else { 0.0 }, 68.0, 0x0E1433, 0x27356B);
        x.rect(0.0, 67.0, w, 13.0, 0x12182F);
        trees(x, many);
        for px in LAMPS[many - 2] {
            x.rect(*px, 48.0, 2.0, 20.0, 0x3A2434);
            x.rect(px - 3.0, 44.0, 8.0, 8.0, 0xE2483D);
            x.rect(px - 2.0, 46.0, 6.0, 4.0, 0xFFC76B);
        }
    }
    fn day(x: &mut Px, n: &Now) {
        let (w, mid) = (n.w, n.w / 2.0);
        // behind the middle one the sun is bigger and higher and the mountain wider, so that they show round its helmet
        let (high, sun, wide, steep) = if n.many % 2 == 1 { (36.0, 33.0, 120.0, 0.3) } else { (44.0, 24.0, 70.0, 0.52) };
        x.bands(w, 0.0, 70.0, &DAY);
        for i in (1..18).step_by(2) {
            let (s, z) = (PI + (i as f64 + 0.5) / 18.0 * PI + n.c * 0.05).sin_cos();
            for q in 22..(190.0 * (w / 320.0).max(1.0)).ceil() as i32 {
                let q = q as f64;
                x.rect(mid + z * q, 46.0 + s * q, q / 11.0, 1.0, 0xF2A46E);
            }
        }
        x.disc(mid, high, sun, 0xFBC884);
        x.disc(mid, high, sun - 4.0, 0xEE4B3E);
        for px in (mid - wide) as i32..(mid + wide) as i32 {
            let n = px as f64;
            let h = 34.0 - (n - mid).abs() * steep;
            if h > 0.0 {
                x.rect(n, 68.0 - h, 1.0, h, 0x6C5AA0);
                if h > 22.0 {
                    x.rect(n, 68.0 - h, 1.0, (h - 22.0 + (px % 3) as f64).max(1.0), PURE);
                }
            }
        }
        x.rect(0.0, 67.0, w, 13.0, 0x5E9A62);
        trees(x, n.many);
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, w, turns, cut) = (n.t, n.w, stances(n.many), cut(n.w));
        // (the line goes right across in about the same time, however far that is)
        let far = (t - CUT) * 1500.0 * w / 320.0;
        if t > CLICK {
            day(x, n);
        }
        let by = if t > CLICK { (t - CLICK).powi(2) * 70.0 + (t - CLICK) * 4.0 } else { 0.0 };
        if by < 170.0 {
            if t <= CLICK {
                night(x, n);
            } else {
                let mut dark = Px::new(w as i32, 80);
                night(&mut dark, n);
                halves(x, &dark, w, &cut, by, t - CLICK);
            }
            if t > CUT && t < CLICK + 0.1 {
                for px in 0..w as i32 {
                    if far > px as f64 {
                        x.dot(px as f64, cut(px as f64), if t < CUT + 0.45 { PURE } else { 0x0B1030 });
                    }
                }
            }
        }
        for i in 0..r(w * 30.0 / 320.0) as i32 {
            let after = t > CLICK;
            petal(if after || i % 4 != 0 { &mut *x } else { &mut *f }, i, n.c, w, if after { 1.5 } else { 1.0 });
        }
        // (with eight the next turn comes sooner, and the spark is out before it might have to wait for that)
        let glint = (FULL - turns[turns.len() - 2] - LEAD).min(0.5);
        for (c, (cx, cy)) in mid.iter().enumerate() {
            let (left, first, q) = (c as f64 * 80.0, turns[c], latest(&turns, c, n.many, t));
            let ready = t > first - 0.05;
            for j in 0..24 {
                let m = j as f64;
                x.rect(cx - 20.0 - m * 0.12, cy - 10.0 + m, 40.0 + m * 0.24, 1.0, if j < 20 { 0x1C1526 } else { 0x120D1A });
            }
            kabuto(f, *cx, *cy, WHO[c].0, WHO[c].1, if ready { (t - q) / 0.4 } else { -1.0 });
            if ready && t < CUT + 0.03 {
                // (two of them draw half of it first)
                let half = if n.many == 2 { 0.45 } else { 1.0 };
                let k = if q > first { mix(half, 1.0, ease((t - q) / 0.12)) } else { half * ease((t - q) / 0.12) };
                let (out, px) = (54.0 * k, left + 8.0);
                f.rect(px - 9.0, 66.0, 16.0, 3.0, 0x20202E);
                for i in 0..5 {
                    f.dot(px - 8.0 + i as f64 * 3.0, 67.0, WHO[c].0[0]);
                }
                f.rect(px + 7.0, 63.0, 2.0, 8.0, GOLD);
                for i in 0..54 {
                    let m = i as f64;
                    if m < out {
                        f.rect(px + 9.0 + m, 66.5 - m * m * 0.0022 * 1.6, 1.0, 2.0, if i % 9 < 2 { PURE } else { 0xC9D4E8 });
                    }
                }
                if t < q + glint {
                    f.spark(px + 9.0 + if n.many == 2 { out } else { 54.0 * cl((t - q) / 0.3) }, 60.0, 1.0 + r(3.0 * (1.0 - cl((t - q) / 0.5))), PURE);
                }
            }
            let u = (t - q) / 0.3;
            if u > 0.0 && u < 1.0 {
                for i in 0..34 {
                    let m = i as f64 / 34.0;
                    let (s, z) = mix(2.7, 5.3, m).sin_cos();
                    if m < u * 1.6 && m > u * 1.6 - 0.7 {
                        f.rect(left + 40.0 + z * 36.0, 48.0 + s * 30.0, 2.0, 3.0 * (1.0 - u) + 1.0, PURE);
                    }
                }
            }
        }
        if t > CUT - 0.06 && t < CUT {
            f.rect(0.0, 0.0, w, 80.0, 0x05060F);
        }
        let u = (t - CUT) / 0.55;
        if u > 0.0 && u < 1.0 {
            for px in 0..w as i32 {
                let px = px as f64;
                let h = far - px;
                if h > 0.0 {
                    let thick = 7.0 * (1.0 - u).powi(2) * (h / 30.0).min(1.0) * ((w - px) / 30.0 + 0.1).min(1.0);
                    f.rect(px, cut(px) - thick / 2.0, 1.0, thick.max(1.0), PURE);
                }
            }
        }
        if t > 8.95 {
            // (higher up over the middle one's crest, when there's one just there)
            let (top, drop) = if n.many % 2 == 1 { (1.0, 1.0) } else { (4.0, 5.0) };
            f.words("A NEW DAWN", w / 2.0, top, 2.0, PURE, Some(INK), drop_in(t, 8.95, drop));
            if t > 9.4 {
                f.words(n.new(), w / 2.0, 68.0, 2.0, PALE_GOLD, Some(INK), flat);
            }
        }
    }
}
pub const SOLO: Scene = one::SCENE;
pub const GROUP: Scene = four::SCENE;

#[cfg(test)]
#[test]
fn theme_samurai() {
    super::tests::same_as_film("samurai", &one::FILM, &four::FILM);
    super::tests::sounds_like_film("samurai", [&SOLO, &GROUP]);
}
