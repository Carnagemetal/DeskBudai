//! Mad Lab: one of them is the experiment. The others charge it up, throw the switch and hold their breath. All in a row, the
//! experiment in the middle one: next to it are the coil and the switch (with two, one does both), and whoever is further out
//! has a machine of its own, with a cable along the wall.

use super::pen::{Al::*, *};
use super::{At, Beat, PI, Scene, TAU, blink, hill};
use crate::grp::{cl, ease, keys, mix};

const START: f32 = 1.6;
const FULL: f32 = 6.1;
const THROW: f32 = 6.35;
const BOLT: f32 = 6.6;
const EYE: f32 = 8.0;
const LIVE: f32 = 8.75;
const OUT: f32 = 10.5;
const GREEN: C = 0x6CF0A0;

pub const SCENE: Scene = Scene {
    name: "Mad Lab", cells: super::row, few: 2, many: 8, best: 3, len: 11.3, win: LIVE + 0.22,
    gates, rest: 5.9, bar: (0.1, 7.0),
    label: "CHARGING", lab: 0x7FC4FF, col: |_, _| 0x5EA9FF, num: WHITE,
    script: |t, _| charge(t),
    view, draw, sound,
};
/// When machine `j` starts up.
fn starts(j: usize) -> f32 {
    1.75 + j as f32 * 0.7
}
/// Whose machine it is: they start next to the middle and go outwards, the left one of two first. Nothing for those three.
fn machine(i: usize, n: usize) -> Option<usize> {
    let (m, d) = (n / 2, i.abs_diff(n / 2));
    (d > 1).then(|| (d - 2) * 2 + (i > m) as usize)
}
/// From three machines on it waits after each of them has started (and nobody is in the middle of a blink).
fn gates(n: usize) -> Vec<(u8, f32)> {
    let many = n.saturating_sub(3);
    if many < 3 {
        return vec![(35, 2.9), (70, 4.9)];
    }
    let each = |(j, t): (usize, f32)| (((j + 1) * 100 / (many + 1)) as u8, t);
    [2.2, 2.9, 3.8, 4.38, 5.05].into_iter().take(many).enumerate().map(each).collect()
}
/// The experiment, then a look along the machines, and back for the switch.
fn view(t: f32, n: usize) -> f32 {
    let (m, last) = ((n / 2) as f32, n.saturating_sub(1) as f32);
    keys(t, &[(1.3, m), (2.4, last.min(1.0)), (3.0, last.min(1.0)), (4.7, (last - 1.0).max(0.0)), (5.1, (last - 1.0).max(0.0)), (5.85, m)])
}
fn charge(t: f32) -> f32 {
    keys(t, &[(START, 0.0), (2.5, 0.2), (2.75, 0.24), (3.7, 0.52), (3.95, 0.55), (4.9, 0.82), (5.2, 0.85), (FULL, 1.0)])
}

const FLASK: [&str; 12] = ["...bb...", "..bggb..", "...gg...", "...gg...", "...gg...", "..g..g..", "..g..g..", ".gLLLLg.", ".gLLLlg.", "gLLLLLlg", "gLLLLLlg", "gggggggg"];
const TUBE: [&str; 8] = ["bggb", ".gg.", "g..g", "gLLg", "gLlg", "gLlg", "gLlg", ".gg."];

fn q3(v: f32) -> f32 {
    (v / 3.0).round() * 3.0
}
/// Lightning, `reach` of the way over.
fn zap(p: &mut Pen, a: (f32, f32), b: (f32, f32), seed: f32, reach: f32, fat: f32, wild: f32) {
    if p.unseen(a.0.min(b.0) - 60.0, -20.0, (a.0 - b.0).abs() + 120.0, 290.0) {
        return;
    }
    let at = |i: usize| {
        let (n, k) = (i as f32, i as f32 / 8.0);
        let e = (PI * k).sin();
        (mix(a.0, b.0, k) + (rnd(seed + n * 3.1) - 0.5) * wild * e, mix(a.1, b.1, k) + (rnd(seed + n * 7.7 + 9.0) - 0.5) * wild * 1.7 * e)
    };
    let m = ((8.0 * reach).round() as usize).clamp(1, 8);
    let layers: &[(f32, C)] = if fat < 2.0 { &[(3.0, 0x8FCBFF)] } else { &[(fat * 2.0 + 3.0, 0x2F63D8), (fat + 3.0, 0x7FC4FF), (fat, PURE)] };
    for (s, c) in layers {
        for i in 0..m {
            p.dots(at(i), at(i + 1), *s, *c);
        }
    }
    if reach > 0.3 {
        for b in 0..2 {
            let n = b as f32;
            let i = 2 + (rnd(seed + n * 17.0) * 5.0) as usize;
            if i < m {
                let (x, y) = at(i);
                p.dots((x, y), (x + (rnd(seed + n) - 0.5) * 34.0, y + 14.0 + rnd(seed + n + 4.0) * 18.0), fat, 0x7FC4FF);
            }
        }
    }
}
/// It stands on the bench, `x` is its middle.
fn coil(p: &mut Pen, x: f32, k: f32, c: f32, s: f32) {
    p.rect(x - 21.0, 168.0, 42.0, 9.0, 0x3A3F55);
    p.rect(x - 15.0, 162.0, 30.0, 6.0, 0x59607C);
    for i in 0..13 {
        let (y, odd) = (84.0 + i as f32 * 6.0, i % 2 == 1);
        p.rect(x - 9.0, y, 18.0, 6.0, if odd { 0xD9792F } else { 0x8E4617 });
        p.rect(x - 9.0, y, 3.0, 6.0, if odd { 0xFFB067 } else { 0xB96428 });
    }
    for (y, w) in [(57.0, 15.0), (60.0, 24.0), (63.0, 30.0), (66.0, 33.0), (69.0, 33.0), (72.0, 30.0), (75.0, 24.0), (78.0, 15.0)] {
        p.rect(x - w / 2.0, y, w, 3.0, if y < 63.0 { 0xE6EBF7 } else if y < 72.0 { 0xAAB3CC } else { 0x6B7390 });
    }
    p.glow(x, 68.0, 0.0, 46.0, 0x5EA9FF, 0.75 * k * (0.8 + 0.2 * (c * 23.0 + s).sin()));
}
fn dial(p: &mut Pen, x: f32, y: f32, k: f32, c: f32) {
    p.rect(x - 24.0, y - 24.0, 48.0, 33.0, 0x2B3046);
    p.rect(x - 21.0, y - 21.0, 42.0, 27.0, 0xE9E4CF);
    for i in 0..=8 {
        let (s, z) = (PI * (1.0 + i as f32 / 8.0)).sin_cos();
        p.rect(q3(x + 17.0 * z) - 1.5, q3(y + 2.0 + 17.0 * s) - 1.5, 3.0, 3.0, if i > 5 { 0xE0483E } else if i > 3 { 0xE5A32B } else { 0x3E9A5B });
    }
    let (s, z) = (PI * (1.02 + 0.96 * cl(k + 0.025 * (c * 31.0).sin() * k))).sin_cos();
    p.dots((x, y + 2.0), (x + 13.0 * z, y + 2.0 + 13.0 * s), 3.0, 0x1B1D29);
}
#[allow(clippy::too_many_arguments)]
fn flask(p: &mut Pen, rows: &[&str], x: f32, col: C, light: C, k: f32, c: f32, s: f32) {
    let (h, w, foot) = (rows.len() as f32 * 3.0, rows[0].len() as f32 * 3.0, 177.0);
    p.art(rows, &[('b', 0x9AA3BC), ('g', 0xC9DDEB), ('L', col), ('l', light)], x, foot - h, 3.0, false);
    for i in 0..4 {
        let n = i as f32;
        let v = c * 0.95 + n * 0.27 + s;
        p.rect(q3(x + w / 2.0 - 4.5 + 9.0 * rnd(n + s + v.floor())), q3(foot - 8.0 - v.fract() * 12.0), 3.0, 3.0, light);
    }
    for i in 0..3 {
        let n = i as f32;
        let u = (c * 0.55 + n / 3.0 + s).fract();
        p.with(|p| {
            p.al *= (1.0 - u) * (0.25 + 0.65 * k);
            p.px(x + w / 2.0 - 3.0 + 7.0 * (u * 6.0 + n + s).sin(), foot - h - 4.0 - 30.0 * u, 1.0 + 0.8 * u, col);
        });
    }
}
fn lever(p: &mut Pen, x: f32, y: f32, k: f32) {
    p.rect(x - 12.0, y - 33.0, 24.0, 66.0, 0x30364C);
    p.rect(x - 9.0, y - 30.0, 18.0, 60.0, 0x454D69);
    for j in [-24.0, 18.0] {
        p.rect(x - 6.0, y + j, 12.0, 6.0, 0xD9A441);
    }
    p.rect(x - 4.5, y - 4.5, 9.0, 9.0, 0xC9D0E2);
    let (s, c) = mix(-1.15, 1.15, k).sin_cos();
    let (a, b) = (x - c * 24.0, y + s * 24.0);
    p.dots((x, y), (a, b), 6.0, 0xC9D0E2);
    p.rect(q3(a) - 6.0, q3(b) - 6.0, 12.0, 12.0, 0xE0483E);
    p.rect(q3(a) - 6.0, q3(b) - 6.0, 6.0, 3.0, 0xFF9A90);
}
fn goggles(p: &mut Pen, x: f32, y: f32) {
    p.with(|p| {
        p.al *= 0.13;
        p.oval(x, y, 33.0, 33.0, 0x78EBBE);
    });
    p.sheet(x, y, 84.0, 84.0, 3.0, |x, y| {
        let d = (x * x + y * y).sqrt();
        if d > 41.0 { None } else if d > 38.0 { Some(0x5E3D17) } else if d > 34.0 { Some(if x + y < -10.0 { 0xF2C46A } else { 0xC98B32 }) } else if d > 31.0 { Some(0x5E3D17) } else { None }
    });
}

/// How far round the dynamo's wheel is.
fn crank(c: f32, k: f32) -> f32 {
    TAU * (0.55 * c + 2.4 * k)
}
/// The machines of those further out: `k` is the charge, `a` how far this one has started.
fn machines(p: &mut Pen, j: usize, t: f32, c: f32, k: f32, a: f32) {
    match j {
        0 => dynamo(p, c, k, a),
        1 => board(p, k, a),
        2 => boiler(p, c, k, a),
        3 => sums(p, t),
        _ => jars(p, t, c, k, a),
    }
}
/// Turned by hand.
fn dynamo(p: &mut Pen, c: f32, k: f32, a: f32) {
    let (x, y, r) = (125.0, 204.0, 36.0);
    p.rect(36.0, 186.0, 178.0, 60.0, 0x232838);
    p.rect(39.0, 189.0, 172.0, 54.0, 0x4A5269);
    for q in [48.0, 168.0] {
        for i in 0..7 {
            p.rect(q, 195.0 + i as f32 * 6.0, 34.0, 3.0, if i % 2 == 1 { 0xD9792F } else { 0x8E4617 });
        }
    }
    for i in 0..64 {
        let (s, z) = (i as f32 / 64.0 * TAU).sin_cos();
        p.rect(q3(x + r * z) - 3.0, q3(y + r * s) - 3.0, 6.0, 6.0, if i % 8 < 4 { 0xC98B32 } else { 0x8E5F1E });
    }
    let turn = crank(c, k * a);
    for i in 0..4 {
        let (s, z) = (turn + i as f32 * TAU / 4.0).sin_cos();
        p.dots((x, y), (x + (r - 4.0) * z, y + (r - 4.0) * s), 3.0, 0xAAB3CC);
    }
    p.rect(x - 6.0, y - 6.0, 12.0, 12.0, 0x5E3D17);
    let (s, z) = turn.sin_cos();
    let (hx, hy) = (q3(x + (r - 9.0) * z), q3(y + (r - 9.0) * s));
    p.rect(hx - 6.0, hy - 6.0, 12.0, 12.0, 0xE0483E);
    p.rect(hx - 6.0, hy - 6.0, 12.0, 3.0, 0xFF9A90);
    p.glow(x, y, 0.0, 50.0, 0x5EA9FF, 0.35 * k * a);
    for i in 0..3 {
        let n = i as f32;
        let v = c * 2.2 + n / 3.0;
        if a > 0.5 && k > 0.25 && rnd(v.floor() + n * 9.0) < k {
            let ((s, z), u) = ((n * 2.1 + c).sin_cos(), v.fract());
            p.dots((x + 40.0 * z, y + 30.0 * s), (x + (48.0 + 14.0 * u) * z, y + (36.0 + 12.0 * u) * s), 3.0, 0xCFE8FF);
        }
    }
}
/// The switchboard: a lamp for every bit of charge.
fn board(p: &mut Pen, k: f32, a: f32) {
    p.rect(40.0, 9.0, 170.0, 42.0, 0x232838);
    p.rect(43.0, 12.0, 164.0, 36.0, 0x3A4157);
    for (i, col) in [GREEN, GREEN, GOLD, GOLD, 0xFF8A4C, 0xFF8A4C].into_iter().enumerate() {
        let (on, x) = (cl(k * 6.2 - i as f32) * a, 52.0 + i as f32 * 26.0);
        p.glow(x + 8.0, 27.0, 0.0, 24.0, col, 0.7 * on);
        p.rect(x, 18.0, 16.0, 18.0, 0x141824);
        p.rect(x + 2.0, 20.0, 12.0, 14.0, if on > 0.5 { col } else { 0x4A5269 });
        p.rect(x + 3.0, 38.0, 10.0, 5.0, 0x8D96B0);
    }
    p.rect(30.0, 192.0, 190.0, 51.0, 0x232838);
    p.rect(33.0, 195.0, 184.0, 45.0, 0x4A5269);
    for i in 0..5 {
        let n = i as f32;
        let (down, x) = (ease(cl(k * 5.6 - n - 0.1) * a), 52.0 + n * 36.0);
        p.rect(x - 9.0, 201.0, 18.0, 33.0, 0x30364C);
        p.rect(x - 3.0, 217.0, 6.0, 6.0, 0xC9D0E2);
        p.dots((x, 220.0), (x, 220.0 + mix(-16.0, 14.0, down)), 6.0, 0xC9D0E2);
        p.rect(x - 6.0, q3(220.0 + mix(-19.0, 13.0, down)) - 3.0, 12.0, 9.0, 0xE0483E);
    }
}
fn boiler(p: &mut Pen, c: f32, k: f32, a: f32) {
    p.rect(48.0, 184.0, 154.0, 64.0, 0x3A2A22);
    p.rect(54.0, 188.0, 142.0, 56.0, 0x6E4A32);
    for i in 0..5 {
        p.rect(60.0 + i as f32 * 31.0, 190.0, 6.0, 5.0, 0xC98B32);
    }
    p.rect(80.0, 198.0, 90.0, 42.0, 0x1A1412);
    for i in 0..15 {
        let n = i as f32;
        let h = (8.0 + 6.0 * (c * 9.0 + n * 1.9).sin() + 5.0 * (c * 13.0 + n).sin()) * (0.35 + 0.9 * k * a);
        let mut j = 0.0;
        while j < h {
            p.rect(83.0 + n * 5.6, 237.0 - j, 5.6, 3.0, if j < h * 0.35 { 0xFFE08A } else if j < h * 0.7 { 0xFF9A3C } else { 0xD9482B });
            j += 3.0;
        }
    }
    for i in 0..4 {
        p.rect(98.0 + i as f32 * 18.0, 198.0, 3.0, 42.0, 0x4A3A30);
    }
    p.glow(125.0, 220.0, 0.0, 90.0, 0xFF9A3C, 0.35 * k * a);
    // its chimney
    p.rect(206.0, 20.0, 12.0, 166.0, 0x59607C);
    p.rect(206.0, 20.0, 4.0, 166.0, 0x8D96B0);
    p.rect(200.0, 14.0, 24.0, 9.0, 0x59607C);
    for i in 0..4 {
        let n = i as f32;
        let u = (c * 0.8 + n / 4.0).fract();
        p.with(|p| {
            p.al *= (1.0 - u) * 0.7 * k * a;
            p.px(212.0 + 10.0 * (u * 5.0 + n).sin(), 12.0 - 18.0 * u, 1.5 + 2.0 * u, 0xC9D0E2);
        });
    }
    dial(p, 110.0, 36.0, k * a, c);
}
/// Worked out on a blackboard, and ticked once the switch is thrown.
fn sums(p: &mut Pen, t: f32) {
    p.rect(28.0, 3.0, 194.0, 57.0, 0x6B4730);
    p.rect(34.0, 9.0, 182.0, 45.0, 0x173A30);
    let mut left = (cl((t - 2.6) / 3.4) * 19.0) as usize;
    for (s, x, y, col) in [("1+1=3", 46.0, 14.0, 0xDDF5E8), ("3X3=10", 130.0, 14.0, 0xDDF5E8), ("IT=ALIVE", 46.0, 34.0, 0xFFE9A8)] {
        let s = &s[..left.min(s.len())];
        left -= s.len();
        p.word(s, x, y, 3.0, col, Left);
        // (the letters have no equals sign)
        if let Some(i) = s.find('=') {
            for down in [3.0, 9.0] {
                p.rect(x + i as f32 * 12.0, y + down, 9.0, 3.0, col);
            }
        }
    }
    if t > THROW - 0.2 {
        for j in 0..8 {
            let n = j as f32;
            p.rect(166.0 + n * 3.0, if j < 3 { 38.0 + n * 3.0 } else { 44.0 - (n - 3.0) * 4.0 }, 3.0, 6.0, GREEN);
        }
    }
    // its books
    for i in 0..7 {
        let low = (i * 7 % 9) as f32;
        p.rect(40.0 + i as f32 * 13.0, 152.0 + low, 11.0, 25.0 - low, [0xA5303F, 0x2A9C8B, 0x5B45B5, 0xC98B32][i % 4]);
    }
    p.rect(30.0, 198.0, 190.0, 42.0, 0x3B2618);
    for x in [36.0, 132.0] {
        p.rect(x, 204.0, 82.0, 30.0, 0x4C301B);
    }
}
/// Three jars that fill with charge, under a window with the storm outside.
fn jars(p: &mut Pen, t: f32, c: f32, k: f32, a: f32) {
    p.rect(68.0, 3.0, 114.0, 54.0, 0x4C301B);
    p.rect(74.0, 9.0, 102.0, 42.0, 0x1A2448);
    for i in 0..14 {
        let n = i as f32;
        let u = (c * 1.3 + rnd(n)).fract();
        p.rect(76.0 + 98.0 * rnd(n + 5.0) - u * 6.0, 9.0 + 36.0 * u, 2.0, 6.0, 0x5E7AB8);
    }
    // (not while it waits)
    let flash = (1.0 - (t - 3.4).abs() * 3.0).max(1.0 - (t - 5.55).abs() * 3.0);
    if flash > 0.0 {
        p.with(|p| {
            p.al *= flash;
            for (a, b) in [((140.0, 9.0), (128.0, 24.0)), ((128.0, 24.0), (138.0, 27.0)), ((138.0, 27.0), (126.0, 48.0))] {
                p.dots(a, b, 3.0, 0xFFF9DC);
            }
        });
    }
    p.rect(122.0, 9.0, 6.0, 42.0, 0x4C301B);
    p.rect(74.0, 27.0, 102.0, 5.0, 0x4C301B);
    for i in 0..3 {
        let (x, v) = (48.0 + i as f32 * 56.0, cl(k * 3.0 - i as f32) * a);
        let h = q3(48.0 * v);
        p.rect(x, 186.0, 42.0, 57.0, 0x8D96B0);
        p.rect(x + 3.0, 189.0, 36.0, 51.0, 0x141824);
        p.rect(x + 3.0, 240.0 - h, 36.0, h, 0x2F63D8);
        if h > 3.0 {
            p.rect(x + 3.0, 240.0 - h, 36.0, 3.0, 0x8FCBFF);
        }
        p.rect(x + 15.0, 180.0, 12.0, 9.0, 0xC98B32);
        p.glow(x + 21.0, 216.0, 0.0, 40.0, 0x5EA9FF, 0.5 * v);
    }
}
/// Along the wall from `from` to `to`, with the charge running to the middle: `s` is the side it's on, `far` how far out.
fn cable(p: &mut Pen, s: f32, (from, to): (f32, f32), c: f32, on: bool, far: f32) {
    let mut x = from;
    while x < to {
        let u = ((if s < 0.0 { x } else { 250.0 - x }) + far * 250.0) / 125.0 - c * 1.6;
        let lit = on && u.rem_euclid(1.0) < 0.14;
        p.rect(x, q3(158.0 + 5.0 * (x / 250.0 * PI).sin()), 3.0, 5.0, if lit { 0x9FD6FF } else { 0x30364C });
        x += 3.0;
    }
}

fn draw(p: &mut Pen, a: &At) {
    let (t, tc, k) = (a.t, a.c, a.k);
    let q = |l: &[(f32, f32)]| keys(t, l);
    let lab = q(&[(0.45, 0.0), (1.15, 1.0), (OUT, 1.0), (OUT + 0.55, 0.0)]);
    let work = q(&[(0.6, 0.0), (1.3, 1.0), (OUT - 0.2, 1.0), (OUT + 0.5, 0.0)]);
    let gog = if t < 5.0 { ease((t - 1.05) / 0.5) } else { 1.0 - ease((t - LIVE - 0.1) / 0.45) };
    let tick = (tc * 13.0).floor();
    let dark = q(&[(BOLT + 0.45, 0.0), (BOLT + 0.8, 1.0), (EYE + 0.1, 1.0), (LIVE, 0.0)]);
    let boom = if t < BOLT { 0.0 } else { (-(t - BOLT) * 4.2).exp() };
    let n = a.who.len();
    // whose window the experiment is in; with two, the other one has the coil and the switch
    let (c, m, duo) = (a.i, n / 2, n == 2);
    // which side of the slab it's on, and its machine, if it's further out
    let (s, own) = (if c < m { -1.0 } else { 1.0 }, machine(c, n));
    // a number of its own, for whatever goes round in it
    let cf = s + 1.0 + own.map_or(0.0, |j| j as f32 * 0.8);
    let run = own.map_or(1.0, |j| q(&[(starts(j), 0.0), (starts(j) + 0.4, 1.0)]));
    let mut e = REST;
    if c != m {
        e.size = mix(1.0, 0.8, work);
        e.x = if own.is_some() { 0.0 } else if duo { -9.0 } else if s < 0.0 { -17.0 } else { 9.0 } * work;
        e.y = -3.0 * work;
        let watch = q(&[(1.9, 0.0), (2.2, 1.0), (THROW - 0.4, 1.0), (THROW - 0.2, 0.0)]);
        e.x -= s * 4.0 * watch * (0.5 + 0.5 * (tc * 1.7 + cf).sin());
        e.y += 2.5 * (tc * 3.1 + cf * 2.0).sin() * watch;
        blink(&mut e, t, own.map_or(if s < 0.0 { 3.35 } else { 4.4 }, |j| 2.9 + j as f32 * 0.62));
        if let Some(j) = own {
            // at work on its machine
            let w = run * (1.0 - q(&[(THROW - 0.3, 0.0), (THROW, 1.0)]));
            e.y -= 11.0 * hill(t, starts(j), starts(j) + 0.45);
            match j {
                0 => {
                    let (s, z) = crank(tc, k * run).sin_cos();
                    e.x += 9.0 * z * w;
                    e.y += 6.0 * s * w;
                }
                1 => {
                    e.x += 14.0 * w * (cl(k) * 2.0 - 1.0);
                    e.y -= 5.0 * w;
                }
                2 => {
                    e.y += 6.0 * w * (tc * 6.3).sin();
                    e.h *= 1.0 - 0.05 * w * (tc * 6.3).sin();
                }
                3 => {
                    e.x += 10.0 * w * (tc * 2.6).sin();
                    e.y -= 5.0 * w;
                }
                _ => e.y += 5.0 * w * (tc * 2.2).sin(),
            }
        } else if s > 0.0 || duo {
            e.x += s * 5.0 * q(&[(THROW - 0.45, 0.0), (THROW - 0.15, 1.0), (THROW + 0.2, 1.0), (THROW + 0.5, 0.0)]);
            e.y += -8.0 * q(&[(THROW - 0.35, 0.0), (THROW - 0.05, 1.0), (THROW + 0.14, 0.0)]) + 7.0 * hill(t, THROW, THROW + 0.4);
        } else {
            e.x -= s * 7.0 * q(&[(THROW - 0.4, 0.0), (THROW - 0.1, 1.0), (THROW + 0.3, 1.0), (THROW + 0.5, 0.0)]);
        }
        let flash = q(&[(BOLT - 0.05, 0.0), (BOLT + 0.06, 1.0), (BOLT + 0.5, 1.0), (BOLT + 0.8, 0.0)]);
        e.h *= 1.0 - 0.5 * flash;
        e.w *= 1.0 + 0.08 * flash;
        let lean = q(&[(BOLT + 0.8, 0.0), (BOLT + 1.15, 1.0), (LIVE, 1.0), (LIVE + 0.25, 0.0)]);
        e.x -= s * 8.0 * lean;
        e.size += 0.05 * lean;
        e.joy = q(&[(LIVE + 0.1, 0.0), (LIVE + 0.35, 1.0), (OUT - 0.35, 1.0), (OUT + 0.05, 0.0)]);
        let late = if s > 0.0 { 0.09 } else { 0.0 };
        e.y -= 14.0 * hill(t, LIVE + 0.12 + late, LIVE + 0.6 + late) + 10.0 * hill(t, LIVE + 0.75, LIVE + 1.15);
    } else {
        e.joy = q(&[(LIVE + 0.45, 0.0), (LIVE + 0.7, 1.0), (OUT - 0.35, 1.0), (OUT + 0.05, 0.0)]);
        e.y = 8.0 * q(&[(0.9, 0.0), (1.5, 1.0), (EYE, 1.0), (LIVE, 0.0)]) - 11.0 * hill(t, LIVE + 0.4, LIVE + 0.85);
        e.x = if k > 0.5 && t < BOLT { 1.4 * (tc * 47.0).sin() * (k - 0.5) } else { 0.0 } + boom * 3.2 * (t * 70.0).sin();
        if t > EYE {
            e.x += -13.0 * q(&[(EYE + 0.38, 0.0), (EYE + 0.5, 1.0), (EYE + 0.62, 1.0), (EYE + 0.72, 0.0)]) + 12.0 * q(&[(LIVE - 0.1, 0.0), (LIVE + 0.02, 1.0), (LIVE + 0.15, 1.0), (LIVE + 0.3, 0.0)]);
        }
    }
    // ---- behind them
    p.save();
    p.al = lab;
    p.rect(0.0, 0.0, 250.0, 250.0, 0x0B0D15);
    for j in 0..14 {
        let off = (j % 2) as f32 * 18.0;
        for i in 0..8 {
            let x = i as f32 * 36.0 - off;
            p.rect(x + 3.0, j as f32 * 18.0 + 3.0, 33.0, 15.0, if rnd((j * 31 + i) as f32) > 0.75 { 0x1B2033 } else { 0x151927 });
        }
    }
    if c == m {
        if duo {
            // there's no coil on that side: it hangs from the ceiling
            p.rect(222.0, 0.0, 21.0, 9.0, 0x59607C);
            p.rect(225.0, 9.0, 15.0, 6.0, 0xD9792F);
            p.rect(228.0, 15.0, 9.0, 6.0, 0xE6EBF7);
        }
        slab(p, t, tc, k, boom);
    } else {
        // the bench: written for the left window, the other way round for the right ones
        let m = |x: f32| if s < 0.0 { x } else { 250.0 - x };
        p.rect(0.0, 177.0, 250.0, 6.0, 0x7A5230);
        p.rect(0.0, 183.0, 250.0, 6.0, 0x4C301B);
        p.rect(0.0, 189.0, 250.0, 61.0, 0x2E1D12);
        if n > 3 {
            // (it ends at the coil)
            let (from, to) = if own.is_some() { (0.0, 250.0) } else if s < 0.0 { (0.0, 204.0) } else { (46.0, 250.0) };
            cable(p, s, (from, to), tc, k * run > 0.03, c.abs_diff(a.who.len() / 2) as f32);
        }
        if own.is_none() {
            for x in [9.0, 90.0, 171.0] {
                p.rect(x, 198.0, 72.0, 42.0, 0x3B2618);
                p.rect(x + 30.0, 213.0, 12.0, 6.0, 0xC98B32);
            }
            coil(p, m(219.0), k, tc, cf);
            dial(p, m(34.0), 38.0, k, tc + cf);
        }
        let thrown = ease((t - THROW) / 0.16) * (1.0 - ease((t - LIVE) / 0.3));
        match own {
            Some(j) => machines(p, j, t, tc, k, run),
            None if s < 0.0 => {
                if duo {
                    p.with(|p| {
                        p.shift(250.0, 0.0);
                        p.scale(-1.0, 1.0);
                        lever(p, 232.0, 107.0, thrown);
                    });
                }
                flask(p, &FLASK, 9.0, 0x46D17C, 0xB4F5C9, k, tc, 0.1);
                flask(p, &TUBE, 42.0, 0xC77BFF, 0xEBD0FF, k, tc, 0.5);
                flask(p, &FLASK, 64.0, 0xFF8A4C, 0xFFD3AE, k, tc, 0.8);
                flask(p, &TUBE, 151.0, 0x4FC3FF, 0xC8ECFF, k, tc, 0.3);
            }
            None => {
                lever(p, 232.0, 107.0, thrown);
                flask(p, &TUBE, 82.0, 0xFF6C9B, 0xFFC9DA, k, tc, 0.4);
                flask(p, &FLASK, 163.0, 0x46C9D1, 0xBDF3F5, k, tc, 0.2);
                flask(p, &TUBE, 204.0, 0xE8D24A, 0xFFF6B8, k, tc, 0.7);
            }
        }
    }
    p.back();
    // ---- the eyes, and what's worn over them
    if c == m {
        let op = |a: f32| q(&[(0.8, 1.0), (1.35, 0.0), (a, 0.0), (a + 0.16, 0.5), (a + 0.3, 0.42), (a + 0.5, 1.0)]);
        let twitch = if t > 2.0 && t < BOLT { 0.05 * ((tc * 9.0).sin() - 0.7).max(0.0) * k * 3.0 } else { 0.0 };
        // (one opens before the other)
        for (x, w, at) in [(0.0, 125.0 + e.x, EYE), (125.0 + e.x, 125.0 - e.x, EYE + 0.42)] {
            p.with(|p| {
                p.only(x, 0.0, w, 250.0);
                let one = Eye2 { open: (op(at) + twitch).max(0.0), ..e };
                if let Some(w) = a.who.get(m) {
                    p.eyes(&w.look, &one);
                }
            });
        }
        if t > 1.5 && t < 4.6 {
            for n in 0..3 {
                let n = n as f32;
                let u = ((tc - 1.5).max(0.0) * 0.55 + n / 3.0).fract();
                p.al = (PI * u).sin() * (1.0 - ease((t - 4.1) / 0.4)) * ease((t - 1.5) / 0.4);
                p.word("Z", 176.0 + 14.0 * (u * 5.0 + n).sin() + 16.0 * u, 84.0 - 46.0 * u, 2.0 + u * 1.6, 0xDDE6FF, Mid);
            }
            p.al = 1.0;
        }
    } else {
        a.eyes(p, c, e);
        if gog > 0.0 {
            let (y, o) = (106.5 + e.y - 150.0 * (1.0 - gog), 46.0 * mix(1.0, e.size, 0.6));
            p.al = (lab * 1.2).min(1.0);
            for h in [-1.0, 1.0] {
                let x = 125.0 + e.x + h * o;
                goggles(p, x, y);
                if boom > 0.05 || k > 0.3 {
                    p.with(|p| {
                        p.al *= (0.35 * k + boom).min(1.0);
                        p.rect(x - 19.0, y - 21.0, 9.0, 3.0, PURE);
                        p.rect(x - 22.0, y - 18.0, 3.0, 9.0, PURE);
                    });
                }
                p.rect(125.0 + e.x + h * (o + 41.0) - if h < 0.0 { 6.0 } else { 0.0 }, y - 6.0, 6.0, 12.0, 0x5A3A22);
            }
            p.rect(125.0 + e.x - 6.0, y - 6.0, 12.0, 9.0, 0xC98B32);
            p.rect(125.0 + e.x - 6.0, y + 3.0, 12.0, 3.0, 0x5E3D17);
            p.al = 1.0;
        }
    }
    // ---- over all of them
    p.shift(c as f32 * -250.0, 0.0);
    let wide = n as f32 * 250.0;
    let slab = m as f32 * 250.0;
    let mid = slab + 125.0;
    // from coil to coil, and into the slab
    let right = if duo { (slab + 232.0, 21.0) } else { (slab + 281.0, 66.0) };
    let wires = [((slab - 31.0, 66.0), (slab + 27.0, 108.0), 1.0), (right, (slab + 223.0, 108.0), 2.0)];
    if k > 0.02 && t < BOLT {
        let r = cl((k - 0.04) / 0.62);
        for (from, to, s) in &wires {
            let on = k > 0.85 || rnd((tc * 6.0).floor() + s * 50.0) < 0.45 + 0.6 * k;
            if on {
                zap(p, *from, *to, tick * 1.7 + s * 90.0, r.max(0.22), 3.0, 13.0 + 5.0 * k);
            }
            if k > 0.75 {
                zap(p, *from, *to, tick * 2.3 + s * 40.0, 1.0, 1.5, 30.0);
            }
            if k > 0.35 && rnd(tick + s * 9.0) < 0.5 {
                let to = (from.0 + if *s == 1.0 { -1.0 } else { 1.0 } * (18.0 + 30.0 * rnd(tick + s)), 12.0 + 30.0 * rnd(tick * 3.0 + s));
                zap(p, *from, to, tick + s, 1.0, 2.0, 10.0);
            }
        }
    }
    if (BOLT..BOLT + 0.62).contains(&t) {
        p.with(|p| {
            p.al = 1.0 - ease((t - BOLT - 0.3) / 0.32);
            for (from, to, s) in &wires {
                zap(p, *from, *to, tick * (1.0 + 2.0 * s) + s * 7.0, 1.0, 7.0, 20.0);
            }
            zap(p, (mid, -6.0), (mid, 66.0), tick * 7.0 + 3.0, 1.0, 9.0, 26.0);
        });
    }
    if boom > 0.01 {
        p.rect_a(0.0, 0.0, wide, 250.0, 0xD6EAFF, 0.8 * boom);
    }
    if dark > 0.0 {
        // only the slab can be made out
        p.shade(mid, 110.0, 30.0, 330.0, (0.0, 0.0, wide, 250.0), 0x03040A, &[(0.0, 0.25 * dark), (0.35, 0.62 * dark), (1.0, 0.72 * dark)]);
    }
    if t > BOLT + 0.3 && t < LIVE + 0.6 {
        for i in 0..16 {
            let n = i as f32;
            let u = (t - BOLT - 0.3 - n * 0.09) / 1.3;
            if u > 0.0 && u < 1.0 {
                p.al = 0.5 * (1.0 - u);
                p.px(mid - 75.0 + 150.0 * rnd(n) + 12.0 * (u * 5.0 + n).sin(), 190.0 - 150.0 * u, 2.0 + 3.0 * u, 0xA9B1C6);
            }
        }
        p.al = 1.0;
    }
    if t > LIVE {
        let gone = 1.0 - ease((t - OUT) / 0.45);
        p.al = gone;
        p.word_by("IT LIVES!", mid, mix(-34.0, 15.0, ease((t - LIVE) / 0.22)), 6.0, Mid, |_| GREEN, |i| {
            let i = i as f32;
            -9.0 * hill(t, LIVE + 0.2 + i * 0.05, LIVE + 0.6 + i * 0.05) - 7.0 * hill(t, LIVE + 1.1 + i * 0.04, LIVE + 1.5 + i * 0.04)
        });
        if t > LIVE + 0.3 {
            p.word_by(a.to, mid, 170.0, 8.0, Mid, |_| WHITE, |i| {
                let i = i as f32;
                -9.0 * hill(t, LIVE + 0.3 + i * 0.06, LIVE + 0.75 + i * 0.06) + 90.0 * (1.0 - ease((t - LIVE - 0.3 - i * 0.04) / 0.15))
            });
        }
        // (with more of them the sparks fly further)
        let far = (n as f32 / 3.0).max(1.0);
        for i in 0..46.max(n * 14) {
            let n = i as f32;
            let u = (t - LIVE) * (0.5 + 0.4 * rnd(n));
            if u < 1.0 {
                p.al = (1.0 - u) * gone;
                let (s, z) = (rnd(n + 9.0) * TAU).sin_cos();
                p.px(mid + z * u * (130.0 + 230.0 * rnd(n + 3.0)) * far, 110.0 + s * u * 110.0 + 50.0 * u * u, 1.4, [GREEN, 0x7FC4FF, GOLD, PURE][i % 4]);
            }
        }
        p.al = 1.0;
    }
}
fn slab(p: &mut Pen, t: f32, tc: f32, k: f32, boom: f32) {
    p.rect(33.0, 27.0, 184.0, 186.0, 0x232838);
    p.rect(36.0, 30.0, 178.0, 180.0, 0x6F7891);
    p.rect(39.0, 33.0, 172.0, 174.0, 0x4A5269);
    p.rect(45.0, 39.0, 160.0, 162.0, 0x3A4157);
    for x in [42.0, 202.0] {
        for y in [36.0, 198.0] {
            p.rect(x, y, 6.0, 6.0, 0xAEB7CE);
        }
    }
    p.rect(99.0, 213.0, 51.0, 37.0, 0x2B3044);
    p.rect(87.0, 240.0, 75.0, 10.0, 0x3E4560);
    for x in [18.0, 214.0] {
        p.rect(x, 99.0, 18.0, 18.0, 0x8D96B0);
        p.rect(x + 3.0, 102.0, 12.0, 12.0, if k > 0.7 { 0xCFE8FF } else { 0x59607C });
    }
    // the straps, till they burst
    let pop = ease((t - LIVE) / 0.5);
    for (y, r) in [(54.0, -1.0), (168.0, 1.0)] {
        let d = pop * 70.0 * r;
        if pop < 1.0 {
            for h in [0.0, 1.0] {
                p.with(|p| {
                    p.al *= 1.0 - pop;
                    let x = 36.0 + h * 89.0 + if h > 0.0 { 1.0 } else { -1.0 } * pop * 60.0;
                    p.rect(x, y + d, 89.0, 12.0, 0x8A5A2E);
                    p.rect(x, y + d, 89.0, 3.0, 0xB57C45);
                });
            }
            if pop < 0.02 {
                p.rect(114.0, y - 3.0, 24.0, 18.0, 0xD9A441);
                p.rect(120.0, y + 3.0, 12.0, 6.0, 0x5E3D17);
            }
        }
    }
    p.glow(125.0, 110.0, 0.0, 120.0, 0x59A8FF, 0.55 * k * if t < BOLT { 1.0 } else { 0.0 } * (0.85 + 0.15 * (tc * 19.0).sin()) + boom);
    p.glow(125.0, 107.0, 0.0, 125.0, TEAL, 0.8 * keys(t, &[(EYE, 0.0), (EYE + 0.4, 1.0), (LIVE + 0.6, 1.0), (OUT, 0.3)]));
}

fn sound(b: &mut Beat, _: usize) {
    use super::Noise::*;
    for i in 0..13 {
        let t = START + 0.1 + i as f32 * 0.36;
        let k = charge(t);
        b.at(t, 70.0 + 90.0 * k, 95.0 + 130.0 * k, 400, 0.07 + 0.12 * k, Sine);
        b.at(t, 48.0 + 40.0 * k, 56.0 + 60.0 * k, 400, 0.02 + 0.05 * k, Square);
    }
    for i in 0..20 {
        let n = i as f32;
        let t = 1.9 + n * 0.215 + 0.08 * rnd(n);
        let k = charge(t);
        if rnd(n + 5.0) < 0.35 + 0.6 * k {
            b.at(t, 2600.0 + 1400.0 * rnd(n), 700.0, (60.0 + 90.0 * k) as i32, 0.12 + 0.2 * k, Hiss);
            b.at(t, 1500.0 * k + 300.0, 120.0, (50.0 + 50.0 * k) as i32, 0.04 + 0.06 * k, Square);
        }
    }
    for i in 0..15 {
        let f = 380.0 + 420.0 * rnd(i as f32 + 70.0);
        b.at(1.3 + i as f32 * 0.33, f, f * 1.7, 55, 0.07, Sine);
    }
    b.at(1.5, 1200.0, 1900.0, 40, 0.12, Square);
    b.at(THROW - 0.02, 240.0, 90.0, 130, 0.4, Square);
    b.at(THROW + 0.06, 1800.0, 300.0, 70, 0.4, Hiss);
    b.at(BOLT, 3600.0, 140.0, 900, 0.42, Hiss);
    b.at(BOLT, 420.0, 38.0, 850, 0.3, Sine);
    b.at(BOLT + 0.04, 900.0, 60.0, 420, 0.13, Square);
    b.at(BOLT + 0.26, 1500.0, 90.0, 900, 0.2, Hiss);
    for t in [7.3, 7.78, 8.26] {
        b.at(t, 78.0, 46.0, 130, 0.5, Sine);
        b.at(t + 0.17, 66.0, 42.0, 150, 0.36, Sine);
    }
    b.at(EYE, 300.0, 620.0, 140, 0.22, Sine);
    b.at(EYE + 0.42, 420.0, 900.0, 140, 0.24, Sine);
    b.at(LIVE - 0.09, 300.0, 1200.0, 260, 0.17, Square);
}
