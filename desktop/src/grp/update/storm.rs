//! Storm Voyage: one ship across every window, and a pirate hat on each of them. It rolls, they all slide, and once it's
//! done the sun comes out and there's land. For any number in a row: the ship is as long as they are.

use super::pen::{Al::*, *};
use super::{At, Beat, PI, Scene, TAU, blink, hill, joyful};
use crate::grp::{ease, keys, mix};

const CALM: f32 = 7.6;
const FLASH: [f32; 2] = [1.9, 4.3];

pub const SCENE: Scene = Scene {
    name: "Storm Voyage", cells: super::row, few: 2, many: 8, best: 4, len: 12.0, win: 9.0,
    gates: |_| vec![(30, 2.8), (65, 5.3)], rest: 6.9, bar: (0.15, 7.8),
    label: "SAILING", lab: GOLD, col: |_, _| 0x5FB4F0, num: WHITE,
    script: |t, _| keys(t, &[(0.5, 0.0), (2.4, 0.28), (2.8, 0.31), (4.7, 0.62), (5.1, 0.65), (7.4, 1.0)]),
    view, draw, sound,
};
/// From one flash of lightning to the next, and to the middle for the sun and the land.
fn view(t: f32, n: usize) -> f32 {
    (n as f32 - 1.0) * keys(t, &[(2.4, 0.2), (4.1, 0.8), (6.0, 0.8), (8.2, 0.5)])
}
/// Where the masts are, in windows from the left: between two of them, or right at the ends when there are only two.
fn masts(n: usize) -> &'static [f32] {
    match n {
        0..=2 => &[0.13, 1.87],
        3 => &[1.0],
        4 => &[1.0, 3.0],
        5 => &[1.0, 4.0],
        6 => &[1.0, 5.0],
        7 => &[1.0, 6.0],
        _ => &[1.0, 3.0, 5.0, 7.0],
    }
}
const HAT: [&str; 13] = ["........hhhhhhhh........", "......hhdddddddddd......", ".....hdddwwwwwwdddd.....", "....hdddwwwwwwwwdddd....", "...hddddwkkwwkkwddddd...", "..yhddddwkkwwkkwdddddy..", ".yydddddwwwkkwwwdddddyy.", "yydddwdddwkwwkwdddwdddyy", "yyyddwwwddddddddwwwddyyy", ".yyyydddwwwwwwwwdddyyyy.", "..yyyywwwddddddwwwyyyy..", "....yyyyyyyyyyyyyyyy....", "........yyyyyyyy........"];
const FELT: [(char, C); 5] = [('d', 0x23253A), ('h', 0x4A4F74), ('k', 0x23253A), ('w', 0xF6F4FF), ('y', GOLD)];
const WOOD: [C; 3] = [0x8A5A34, 0xA9743F, 0x5E3B21];

/// How wide the sea is, and where on it the sun comes out: between two of them, never behind anyone's face.
fn wide_sun(n: usize) -> (f32, f32) {
    let w = n as f32 * 250.0;
    (w, match n {
        3 => 500.0,
        5 => 750.0,
        7 => 1000.0,
        _ => w / 2.0,
    })
}
/// As many of these as go with this many windows, from how many there are with four.
fn share(l: usize, n: usize) -> usize {
    (l * n + 2) / 4
}

/// The weather just now: how much of the scene is there, how calm it is, how far the ship leans and lifts.
struct Sea {
    on: f32,
    calm: f32,
    rough: f32,
    roll: f32,
    heave: f32,
    slide: f32,
}
fn sea(t: f32, c: f32, n: usize) -> Sea {
    let on = ease((t - 0.1) / 0.6) * (1.0 - ease((t - 11.1) / 0.6));
    let calm = ease((t - CALM + 0.6) / 1.3);
    let rough = on * (1.0 - calm);
    let w = TAU / 2.1;
    // (a longer ship leans less, or its ends would go under)
    Sea { on, calm, rough, roll: rough * ((c - 0.4) * w).sin() * 0.062 * (4.0 / n as f32).min(1.0), heave: 8.0 * rough * (c * w + 1.0).sin() + 3.0 * calm * on * (c * 2.0).sin(), slide: ((c - 0.62) * w).sin() * rough }
}

/// `i`: whose window it is; the rest of the sea isn't worked out.
fn sky(p: &mut Pen, t: f32, c: f32, s: &Sea, i: usize, many: usize) {
    let (wide, sun) = wide_sun(many);
    let Sea { on, calm, rough, .. } = *s;
    let m = |a: C, b: C| blend(a, b, calm);
    const NIGHT: [C; 9] = [0x0B0F22, 0x0D1228, 0x10172F, 0x131B37, 0x161F3E, 0x1A2446, 0x1E294D, 0x222E55, 0x26335C];
    const DAY: [C; 9] = [0x2A6FB8, 0x3179BE, 0x3A85C4, 0x4692CA, 0x559FD0, 0x67ADD6, 0x7CBBDC, 0x93C9E2, 0xABD7E8];
    p.al = on;
    for j in 0..9 {
        p.rect(0.0, j as f32 * 22.0, wide, 22.0, m(NIGHT[j], DAY[j]));
    }
    p.rect(0.0, 198.0, wide, 52.0, m(NIGHT[8], DAY[8]));
    if calm > 0.0 {
        let y0 = mix(200.0, 92.0, calm);
        for (a, r) in [(0.18, 78.0), (0.3, 60.0), (1.0, 42.0)] {
            p.al = on * calm * a;
            let mut y = -r;
            while y < r {
                let w = ((r * r - y * y as f32).sqrt() / 6.0).round() * 6.0;
                p.rect(sun - w, y0 + y, 2.0 * w, 6.0, if r < 50.0 { 0xFFE06C } else { GOLD });
                y += 6.0;
            }
        }
        p.al = on;
    }
    // the island, coming up on the right
    p.with(|p| {
        p.shift(0.0, 186.0 * 0.38);
        p.scale(0.62, 0.62);
        let x = mix(1750.0 + (wide - 1000.0) / 0.62, 806.0 + (sun - 500.0) / 0.62, ease((t - 5.4) / 2.8));
        p.rect(x - 90.0, 158.0, 190.0, 30.0, m(0x1B2238, 0xE8C878));
        p.rect(x - 65.0, 148.0, 140.0, 12.0, m(0x1B2238, 0xF2DA98));
        p.rect(x - 4.0, 88.0, 9.0, 62.0, m(0x161C30, 0x8A5A34));
        for (a, b, w) in [(-42.0, 80.0, 40.0), (4.0, 80.0, 42.0), (-30.0, 68.0, 28.0), (4.0, 68.0, 30.0), (-52.0, 90.0, 20.0), (34.0, 90.0, 20.0)] {
            p.rect(x + a, b, w, 10.0, m(0x141A2C, 0x3FA86B));
        }
    });
    // clouds roll away
    for i in 0..share(9, many) {
        let n = i as f32;
        let (x, y, w) = ((n * 137.0 + c * 26.0) % (180.0 + wide) - 90.0, 6.0 + (i % 3) as f32 * 17.0 - calm * 95.0, 110.0 + (i % 4) as f32 * 26.0);
        p.rect(x, y, w, 20.0, if i % 2 == 1 { 0x2B3150 } else { 0x242A46 });
        p.rect(x + 14.0, y - 10.0, w - 40.0, 12.0, if i % 2 == 1 { 0x343B5E } else { 0x2B3150 });
        p.rect(x + 20.0, y + 18.0, w - 54.0, 9.0, 0x1D223A);
    }
    for (n, a) in FLASH.into_iter().enumerate() {
        let u = t - a;
        if !(0.0..=0.55).contains(&u) {
            continue;
        }
        let al = (1.0 - u / 0.55).powf(1.4);
        p.al = on * al * 0.28;
        p.rect(0.0, 0.0, wide, 200.0, 0xAFC4FF);
        p.al = on * al;
        let (mut x, mut y) = ([0.3, 0.69][n] * wide, 22.0);
        for i in 0..7 {
            let to = x + (rnd((i + n * 9) as f32) - 0.5) * 52.0;
            for k in 0..4 {
                p.rect((mix(x, to, k as f32 / 4.0) / 5.0).round() * 5.0, y + k as f32 * 6.0, if i < 6 { 9.0 } else { 6.0 }, 6.0, 0xFFF9DC);
            }
            x = to;
            y += 21.0;
        }
        p.al = on;
    }
    // the waves behind
    let (deep, top) = (m(0x17264A, 0x2C86B8), m(0x2B4172, 0x8FD8EE));
    for i in i * 25..(i + 1) * 25 {
        let x = i as f32 * 10.0;
        let y = 172.0 + 11.0 * (rough * 0.85 + 0.15) * (x / 60.0 - c * 1.7).sin() + 4.4 * rough * (x / 60.0 * 2.3 + c * 2.38).sin();
        let y = (y / 5.0).round() * 5.0;
        p.rect(x, y, 10.0, 260.0 - y, deep);
        p.rect(x, y, 10.0, 5.0, top);
    }
}
fn ship(p: &mut Pen, c: f32, s: &Sea, n: usize) {
    let wide = wide_sun(n).0;
    p.al = s.on;
    p.shift(wide / 2.0, 190.0 + s.heave + mix(120.0, 0.0, s.on));
    p.turn(s.roll);
    p.shift(-wide / 2.0, -190.0);
    let [wood, light, dark] = WOOD;
    for x in masts(n).iter().map(|m| m * 250.0) {
        p.rect(x - 6.0, -10.0, 12.0, 185.0, dark);
        p.rect(x - 6.0, -10.0, 4.0, 185.0, light);
        let puff = 8.0 * (c * 2.4 + x).sin() * s.on;
        for j in 0..8 {
            let b = ((PI * (j as f32 + 0.5) / 8.0).sin() * (8.0 + puff * 0.4) / 4.0).round() * 4.0;
            p.rect(x - 44.0 - b / 2.0, 8.0 + j as f32 * 7.0, 88.0 + b, 7.2, if j % 4 == 1 { 0xE9685F } else { SHELL });
        }
        p.rect(x - 54.0, 2.0, 108.0, 7.0, dark);
    }
    for y in 0..9 {
        let n = y as f32;
        let ins = 18.0 + n * n * 1.1;
        p.rect(ins, 176.0 + n * 9.0, wide - 2.0 * ins, 9.2, if y % 3 == 2 { dark } else { wood });
        p.rect(ins, 176.0 + n * 9.0, wide - 2.0 * ins, 2.0, light);
    }
    p.rect(4.0, 168.0, wide - 8.0, 10.0, 0xF0AE2C);
    p.rect(4.0, 168.0, wide - 8.0, 3.0, 0xFFD978);
    let gap = (wide - 181.0) / (2 * n - 1) as f32;
    for i in 0..2 * n {
        p.rect(70.0 + i as f32 * gap, 196.0, 24.0, 20.0, dark);
        p.rect(74.0 + i as f32 * gap, 200.0, 16.0, 12.0, 0x1B1410);
    }
}
fn front(p: &mut Pen, a: &At, s: &Sea) {
    let (t, c, many) = (a.t, a.c, a.who.len());
    let wide = wide_sun(many).0;
    let Sea { on, calm, rough, .. } = *s;
    if on > 0.0 {
        p.al = on;
        let (deep, top) = (blend(0x1E3866, 0x3AA0CC, calm), blend(0x6C8FC9, 0xE6F8FF, calm));
        for i in a.i * 25..(a.i + 1) * 25 {
            let x = i as f32 * 10.0;
            let y = 214.0 + 9.0 * (rough * 0.9 + 0.18) * (x / 48.0 - c * 2.3).sin() + 5.0 * rough * (x / 21.0 + c * 3.0).sin();
            let y = (y / 5.0).round() * 5.0;
            p.rect(x, y, 10.0, 60.0, deep);
            p.rect(x, y, 10.0, 5.0, top);
        }
        // spray over the rail, and rain
        for i in 0..share(26, many) {
            let n = i as f32;
            let u = ((c + rnd(n) * 1.05) / 1.05).fract();
            p.al = on * rough * (1.0 - u);
            p.px(wide * rnd(n + 20.0) + 30.0 * u, 210.0 - 75.0 * u * rnd(n + 5.0) + 70.0 * u * u, 1.2, 0xCFE6FF);
        }
        p.al = on * rough * 0.5;
        for i in 0..share(70, many) {
            let n = i as f32;
            let u = (c * 1.5 + rnd(n)).fract();
            p.rect((wide + 100.0) * rnd(n + 300.0) - u * 70.0, -10.0 + 240.0 * u, 2.0, 12.0, 0x9DB4E6);
        }
    }
    if t > 8.8 && t < 11.7 {
        for i in 0..share(40, many) {
            let n = i as f32;
            let u = (t - 8.8) * (0.4 + 0.35 * rnd(n));
            if u > 0.0 && u < 1.0 {
                p.al = 1.0 - u;
                p.px(wide * rnd(n + 60.0), 10.0 + 150.0 * u * u + 20.0 * (u * 8.0 + n).sin(), 1.4, [TEAL, VIO, GOLD, PURE][i % 4]);
            }
        }
    }
    if t > 8.7 && t < 11.4 {
        p.al = 1.0 - ease((t - 11.1) / 0.3);
        for (dx, dy, c) in [(-3.0, 0.0, DUSK), (3.0, 0.0, DUSK), (0.0, -3.0, DUSK), (0.0, 3.0, DUSK), (0.0, 0.0, PURE)] {
            p.word_by("LAND AHOY!", wide / 2.0 + dx, 184.0 + dy, 5.6, Mid, |_| c, |i| -8.0 * hill(t, 8.75 + i as f32 * 0.05, 9.2 + i as f32 * 0.05));
            if t > 9.2 {
                p.word(a.to, wide / 2.0 + dx, 223.0 + dy, 4.0, c, Mid);
            }
        }
    }
    p.al = 1.0;
}

fn draw(p: &mut Pen, a: &At) {
    let (t, c, i, n) = (a.t, a.c, a.i, a.who.len());
    let s = sea(t, c, n);
    let left = i as f32 * -250.0;
    if s.on > 0.0 {
        p.with(|p| {
            p.shift(left, 0.0);
            sky(p, t, c, &s, i, n);
        });
        p.with(|p| {
            p.shift(left, 0.0);
            ship(p, c, &s, n);
        });
    }
    let mut e = REST;
    e.x = 30.0 * s.slide;
    e.y = 9.0 * s.on + (s.heave + (i as f32 * 250.0 + 125.0 - wide_sun(n).0 / 2.0) * s.roll.sin()) * 0.8 * s.on;
    e.roll = s.roll * 1.2;
    e.h = 1.0 - 0.13 * s.slide.abs();
    e.size = mix(1.0, 0.8, s.on);
    for f in FLASH {
        let j = keys(t, &[(f + 0.02, 0.0), (f + 0.12, 1.0), (f + 0.4, 1.0), (f + 0.7, 0.0)]);
        e.size += 0.1 * j;
        e.y -= 6.0 * j;
    }
    blink(&mut e, t, 3.2 + i as f32 * 0.21);
    // they look at each other (one right in the middle looks ahead)
    e.x += (n as f32 - 1.0 - 2.0 * i as f32).clamp(-1.0, 1.0) * 14.0 * keys(t, &[(7.7, 0.0), (8.0, 1.0), (8.5, 1.0), (8.8, 0.0)]);
    joyful(&mut e, t, 8.65 + i as f32 * 0.07, 10.8, 16.0);
    a.eyes(p, i, e);
    if s.on > 0.0 {
        p.with(|p| {
            p.al = s.on;
            p.shift(125.0 + e.x, 107.5 + e.y - 46.0 * e.size * (1.0 - 0.35 * e.joy) - mix(90.0, 0.0, ease((t - 0.15) / 0.5)));
            p.turn(e.roll);
            p.art(&HAT, &FELT, -57.6, -48.0, 4.8, false);
        });
    }
    p.shift(left, 0.0);
    front(p, a, &s);
}

fn sound(b: &mut Beat, _: usize) {
    use super::Noise::*;
    for i in 0..7 {
        let n = i as f32;
        b.at(0.3 + n * 1.05, 240.0, 620.0, 760, 0.17 - 0.012 * n, Hiss);
        b.at(0.8 + n * 1.05, 620.0, 200.0, 800, 0.13 - 0.01 * n, Hiss);
    }
    for a in FLASH {
        b.at(a, 1400.0, 160.0, 300, 0.3, Hiss);
        b.at(a + 0.15, 130.0, 45.0, 1100, 0.36, Sine);
        b.at(a + 0.22, 220.0, 90.0, 900, 0.24, Hiss);
    }
    for i in 0..4 {
        b.at(2.7 + i as f32 * 1.3, 180.0, 150.0, 170, 0.1, Square);
        b.at(2.88 + i as f32 * 1.3, 150.0, 185.0, 150, 0.08, Square);
    }
    for (f, d) in [(523.0, 0.0), (659.0, 0.16), (784.0, 0.32)] {
        b.at(CALM + d, f, f, 150, 0.13, Square);
    }
    b.at(8.3, 1500.0, 1900.0, 90, 0.1, Sine);
    b.at(8.42, 1900.0, 1400.0, 120, 0.1, Sine);
    b.at(8.75, 300.0, 620.0, 260, 0.16, Hiss);
}
