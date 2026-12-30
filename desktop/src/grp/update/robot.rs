//! Giant Robot: each part locks on as the update comes in; then they all climb in and become one. For any number, in two
//! rows: more of them bring more parts (a hammer, a shield, wings), and with two or three it's a slim one in a single column.

use super::pen::{Al::*, *};
use super::{At, Beat, PI, Scene, hill};
use crate::grp::{cl, ease, keys, mix};

/// When each part locks on, for four; the others share these out.
const LOCK: [f32; 4] = [2.2, 3.9, 5.6, 7.2];
const JOIN: f32 = 7.75;
const ON: f32 = 8.65;
const OFF: f32 = 11.0;

pub const SCENE: Scene = Scene {
    name: "Giant Robot", cells: super::rows, few: 2, many: 8, best: 4, len: 12.2, win: 9.15,
    gates, rest: REST_AT, bar: (0.15, 7.75),
    label: "ASSEMBLING", lab: GREY, col: |_, _| VIO, num: VIO,
    script, view: |_, n| middle(n) / 250.0 - 0.5, draw, sound,
};
const REST_AT: f32 = 6.5;
/// How long one of them is on the way to its seat (s).
const HOP: f32 = 0.55;

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Legs,
    LegL,
    LegR,
    Body,
    Arms,
    ArmL,
    ArmR,
    Fist,
    Hammer,
    Shield,
    Head,
}
use Part::*;
/// Which parts lock on at each step (the sparks fly from the last of them).
fn steps(n: usize) -> &'static [&'static [Part]] {
    match n {
        0..=2 | 4 => &[&[Legs], &[Body], &[Arms], &[Head]],
        3 => &[&[Legs], &[Body, ArmL, Fist], &[Head]],
        5 => &[&[Legs], &[Body], &[Arms], &[Hammer], &[Head]],
        6 => &[&[LegL], &[LegR], &[Body], &[ArmL], &[ArmR], &[Head]],
        7 => &[&[LegL], &[LegR], &[Body], &[ArmL], &[ArmR], &[Hammer], &[Head]],
        _ => &[&[LegL], &[LegR], &[Body], &[ArmL], &[ArmR], &[Shield], &[Hammer], &[Head]],
    }
}
/// Who sits where, in the order they're cast.
fn jobs(n: usize) -> &'static [Part] {
    match n {
        0..=2 => &[Arms, Legs],
        3 => &[Head, Legs, Fist],
        4 => &[ArmL, ArmR, LegL, LegR],
        5 => &[ArmL, ArmR, LegL, LegR, Hammer],
        6 => &[ArmL, Head, ArmR, LegL, Body, LegR],
        7 => &[ArmL, Head, ArmR, LegL, Body, LegR, Hammer],
        _ => &[Body, ArmL, ArmR, Head, Shield, LegL, LegR, Hammer],
    }
}
/// The step a part comes in: by itself, or with the other one of its pair.
fn step(n: usize, k: Part) -> usize {
    let pair = match k {
        LegL | LegR => Legs,
        ArmL | ArmR => Arms,
        Legs => LegL,
        Arms => ArmL,
        k => k,
    };
    steps(n).iter().position(|l| l.contains(&k) || l.contains(&pair)).unwrap_or(0)
}
fn locks(n: usize) -> Vec<f32> {
    if n == 4 { LOCK.to_vec() } else { super::turns(&LOCK, steps(n).len()) }
}
/// Where the robot stands.
fn middle(n: usize) -> f32 {
    match n {
        0..=3 => 125.0,
        4 | 5 => 250.0,
        6 | 7 => 375.0,
        _ => 500.0,
    }
}
/// It waits before each part. With more of them that's soon after the one before: just before the next one's heard coming
/// or, where there's hardly any time between them, before the ratchet clicks.
fn gates(n: usize) -> Vec<(u8, f32)> {
    if n == 4 {
        return vec![(25, 1.55), (50, 3.25), (75, 4.95)];
    }
    let l = locks(n);
    (0..l.len() - 1).map(|i| {
        let at = match n {
            _ if i == 0 => 1.55,
            0..=4 => l[i] - 0.65,
            5 | 6 => l[i] - 0.57,
            _ => l[i - 1] + 0.15,
        };
        (((i + 1) as f32 * 100.0 / l.len() as f32).round() as u8, at)
    }).collect()
}
fn script(t: f32, n: usize) -> f32 {
    let l = locks(n);
    let mut k = vec![(0.6, 0.0)];
    for (i, a) in l.iter().enumerate() {
        let full = (i + 1) as f32 / l.len() as f32;
        k.push((a - 0.1, full));
        if i + 1 < l.len() {
            k.push((a + 0.3, full + 0.02));
        }
    }
    keys(t, &k)
}
const STEEL: [C; 3] = [0xC9CEDB, WHITE, 0x8A8FA3];
const VIOLET: [C; 3] = [0x8B73E8, VIO, 0x5B45B5];
const GREEN: [C; 3] = [0x2FB5A1, 0x7FEBDA, 0x1E7F71];
const BRASS: [C; 3] = [0xF0AE2C, 0xFFD978, 0xB87A12];
const INK: C = 0x141420;

/// A steel plate: a dark edge, lit from the top left, rivets.
fn plate(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, c: [C; 3]) {
    if p.unseen(x, y, w, h) {
        return;
    }
    p.rect(x, y, w, h, INK);
    p.rect(x + 5.0, y + 5.0, w - 10.0, h - 10.0, c[0]);
    p.rect(x + 5.0, y + 5.0, w - 10.0, 5.0, c[1]);
    p.rect(x + 5.0, y + 5.0, 5.0, h - 10.0, c[1]);
    p.rect(x + 5.0, y + h - 15.0, w - 10.0, 10.0, c[2]);
    p.rect(x + w - 15.0, y + 5.0, 10.0, h - 10.0, c[2]);
    if w > 50.0 && h > 50.0 {
        for (a, b) in [(15.0, 15.0), (w - 25.0, 15.0), (15.0, h - 30.0), (w - 25.0, h - 30.0)] {
            p.rect(x + a, y + b, 5.0, 5.0, 0x5D6275);
        }
    }
}
fn slot(p: &mut Pen, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x - 5.0, y - 5.0, w + 10.0, h + 10.0, INK);
    p.rect(x, y, w, h, 0x07070D);
}

fn draw(p: &mut Pen, a: &At) {
    let (t, tc, n) = (a.t, a.c, a.who.len());
    let cells = super::rows(n);
    let Some(cell) = cells.get(a.i) else { return };
    let wide = cells.iter().map(|c| c.0 + 1).max().unwrap_or(1) as f32 * 250.0;
    let (lock, mid) = (locks(n), middle(n));
    // the robot is drawn round 250; `slim`: it stands in one column; how far away the sides are
    let (off, slim, left, right) = (mid - 250.0, n < 4, mid, wide - mid);
    let q = |l: &[(f32, f32)]| keys(t, l);
    let out = ease((t - OFF) / 0.75);
    let come = |k: Part| 1.0 - cl((t - lock[step(n, k)] + 0.6) / 0.6).powi(3);
    let up = q(&[(ON, 0.0), (ON + 0.35, 1.0), (10.5, 1.0), (10.95, 0.0)]);
    // (what a part set off when it locked on ends by itself while they wait)
    let since = |at: f32| t - at + if t > at { a.held } else { 0.0 };
    let jolts = || lock.iter().copied().chain([ON]).enumerate();
    let shake: f32 = jolts().map(|(i, at)| (i, since(at))).filter(|(_, d)| *d > 0.0 && *d < 0.4).map(|(i, d)| if i == lock.len() { 5.0 } else { 7.0 } * (-d * 11.0).exp() * (d * 75.0).sin()).sum();
    // the right arm goes up less with a hammer in it
    let hammer = n == 5 || n > 6;
    let arm = [195.0 - 75.0 * up, 195.0 - if hammer { 40.0 } else { 75.0 } * up];
    let fist = 305.0 - 30.0 * up;
    let hx = if n == 7 { 750.0 } else { 625.0 };
    p.shift(cell.0 as f32 * -250.0, cell.1 as f32 * -250.0);
    // ---- the hangar: a grid, and the robot in blue lines
    for i in 0..=(wide / 25.0) as i32 {
        p.rect(i as f32 * 25.0, 0.0, 1.0, 500.0, 0x11162A);
    }
    for i in 0..=20 {
        p.rect(0.0, i as f32 * 25.0, wide, 1.0, 0x11162A);
    }
    p.with(|p| {
        p.shift(off, 0.0);
        p.al = 0.75 * q(&[(0.2, 0.0), (1.1, 1.0), (OFF, 1.0), (OFF + 0.5, 0.0)]);
        let mut dashed = |x: f32, y: f32, w: f32, h: f32| {
            let mut d = 0.0f32;
            while d < w {
                let l = (w - d).min(10.0);
                p.rect(x + d, y - 1.5, l, 3.0, 0x2C6E96);
                p.rect(x + d, y + h - 1.5, l, 3.0, 0x2C6E96);
                d += 17.0;
            }
            d = 0.0;
            while d < h {
                let l = (h - d).min(10.0);
                p.rect(x - 1.5, y + d, 3.0, l, 0x2C6E96);
                p.rect(x + w - 1.5, y + d, 3.0, l, 0x2C6E96);
                d += 17.0;
            }
        };
        const BROAD: [(f32, f32, f32, f32); 6] = [(165.0, 370.0, 75.0, 130.0), (260.0, 370.0, 75.0, 130.0), (135.0, 185.0, 230.0, 185.0), (45.0, 195.0, 80.0, 190.0), (375.0, 195.0, 80.0, 190.0), (175.0, 35.0, 150.0, 140.0)];
        const SLIM: [(f32, f32, f32, f32); 5] = [(190.0, 370.0, 55.0, 130.0), (255.0, 370.0, 55.0, 130.0), (193.0, 185.0, 114.0, 185.0), (133.0, 195.0, 48.0, 190.0), (195.0, 35.0, 110.0, 140.0)];
        for (x, y, w, h) in if slim { &SLIM[..] } else { &BROAD[..] } {
            dashed(*x, *y, *w, *h);
        }
        match n {
            0..=2 => dashed(319.0, 195.0, 48.0, 190.0),
            3 => dashed(412.0, 270.0, 176.0, 170.0),
            _ if hammer => dashed(hx - 70.0, 290.0, 140.0, 140.0),
            _ => {}
        }
        if n > 7 {
            dashed(-180.0, 265.0, 140.0, 190.0);
        }
    });
    p.with(|p| {
        p.shift(off + shake * 0.6, shake);
        if n > 5 {
            wings(p, t, n > 7);
        }
        // legs
        let (lw, foot) = if slim { (55.0, 5.0) } else { (75.0, 10.0) };
        for (k, x) in [(LegL, if slim { 190.0 } else { 165.0 }), (LegR, if slim { 255.0 } else { 260.0 })] {
            let d = (come(k) + out) * 170.0;
            plate(p, x, 365.0 + d, lw, 95.0, VIOLET);
            plate(p, x - foot, 455.0 + d, lw + 2.0 * foot, 50.0, STEEL);
            slot(p, x + 8.0, 403.0 + d, lw - 16.0, 44.0);
        }
        // what's in its hands
        if n > 7 {
            let d = (come(Shield) + out) * 330.0;
            let (x, y) = (-180.0 - d, arm[0] + 70.0);
            plate(p, -60.0 - d, arm[0] + 155.0, 130.0, 18.0, BRASS);
            plate(p, x, y, 140.0, 150.0, GREEN);
            plate(p, x + 15.0, y + 145.0, 110.0, 30.0, GREEN);
            plate(p, x + 35.0, y + 170.0, 70.0, 25.0, GREEN);
            plate(p, x + 20.0, y + 20.0, 100.0, 18.0, STEEL);
            slot(p, x + 40.0, y + 73.0, 60.0, 44.0);
        }
        if hammer {
            let d = (come(Hammer) + out) * (right - 130.0);
            let (x, y) = (hx + d, arm[1]);
            p.rect(385.0 + d, y + 150.0, hx - 440.0, 28.0, INK);
            for (at, h, c) in [(155.0, 18.0, 0xA9743F), (155.0, 5.0, 0xD9A06A), (168.0, 5.0, 0x6B4426)] {
                p.rect(390.0 + d, y + at, hx - 450.0, h, c);
            }
            plate(p, x - 70.0, y + 95.0, 140.0, 140.0, STEEL);
            plate(p, x - 80.0, y + 90.0, 38.0, 150.0, VIOLET);
            plate(p, x + 42.0, y + 90.0, 38.0, 150.0, VIOLET);
            plate(p, x - 30.0, y + 108.0, 60.0, 20.0, BRASS);
            slot(p, x - 30.0, y + 143.0, 60.0, 44.0);
        }
        if n == 3 {
            // one arm ends in a fist as big as a window
            let d = (come(Fist) + out) * 330.0;
            plate(p, 312.0 + d, 195.0, 48.0, 60.0, VIOLET);
            p.rect(320.0 + d, 250.0, 32.0, fist - 205.0, INK);
            p.rect(326.0 + d, 250.0, 20.0, fist - 205.0, 0x8A8FA3);
            plate(p, 316.0 + d, fist + 20.0, 110.0, 46.0, STEEL);
            for i in 0..3 {
                p.rect(345.0 + d + i as f32 * 22.0, fist + 28.0, 8.0, 30.0, 0x5D6275);
            }
            plate(p, 412.0 + d, fist - 28.0, 40.0, 142.0, VIOLET);
            plate(p, 446.0 + d, fist - 20.0, 142.0, 126.0, BRASS);
            for i in 0..4 {
                plate(p, 566.0 + d, fist - 18.0 + i as f32 * 31.0, 34.0, 29.0, BRASS);
            }
            slot(p, 468.0 + d, fist + 30.0, 64.0, 44.0);
        }
        // arms
        let (aw, inset) = if slim { (48.0, 8.0) } else { (80.0, 10.0) };
        for (k, x, s, y) in [(ArmL, if slim { 133.0 } else { 45.0 }, -1.0, arm[0]), (ArmR, if slim { 319.0 } else { 375.0 }, 1.0, arm[1])] {
            if n == 3 && k == ArmR {
                continue;
            }
            let far = if slim { 80.0 } else if s < 0.0 { left - 80.0 } else { right - 80.0 };
            let x = x + s * ((come(k) + out) * far);
            plate(p, x - 5.0, y, aw + 10.0, 50.0, VIOLET);
            plate(p, x + 5.0, y + 45.0, aw - 10.0, 105.0, STEEL);
            slot(p, x + inset, y + 53.0, aw - 2.0 * inset, 44.0);
            plate(p, x, y + 140.0, aw, 50.0, BRASS);
        }
        // the chest comes in two halves; from six on somebody sits in it
        let (d, half, seat) = (come(Body), if slim { 62.0 } else { 120.0 }, if n > 5 { 30.0 } else { 0.0 });
        for (s, far) in [(-1.0, left), (1.0, right)] {
            let x = 250.0 + s * (d + out) * (far + 20.0);
            p.with(|p| {
                p.only(if s < 0.0 { x - 125.0 } else { x }, 170.0, 125.0, 220.0);
                plate(p, x - half, 180.0, 2.0 * half, 195.0, STEEL);
                plate(p, x - half + 25.0, 200.0 - seat / 3.0, 2.0 * half - 50.0, 40.0 + seat, GREEN);
                for i in 0..4 {
                    let i = i as f32;
                    let (at, w) = if slim { (i * 25.0 - 46.0, 17.0) } else { (i * 45.0 - 80.0, 25.0) };
                    p.rect(x + at, 330.0, w, 20.0, INK);
                }
            });
        }
        if d < 0.02 && out < 0.01 {
            if seat > 0.0 {
                slot(p, 210.0, 196.0, 80.0, 44.0);
            }
            let b = cl((t - lock[step(n, Body)]) / 0.3) * (0.55 + 0.225 * (tc * 5.0).sin() + 0.45 * up);
            let full = q(&[(lock[lock.len() - 1], 0.3), (ON, 1.0)]);
            p.rect(215.0, 250.0, 70.0, 65.0, INK);
            p.rect(220.0, 255.0, 60.0, 55.0, 0x2A1B05);
            p.rect_a(225.0, 260.0, 50.0, 45.0, GOLD, b);
            p.rect_a(235.0, 270.0, 30.0, 25.0, 0xFFF5D1, b);
            if full > 0.3 && t < 10.9 {
                p.glow(250.0, 282.0, 10.0, 150.0, 0xFFD66E, 0.6 * (full - 0.3));
            }
        }
        // the head
        let d = -(come(Head) + out) * 230.0;
        let (w, eyes) = if slim { (58.0, 47.0) } else { (80.0, 60.0) };
        plate(p, 235.0 - w, 85.0 + d, 30.0, 60.0, BRASS);
        plate(p, 235.0 + w, 85.0 + d, 30.0, 60.0, BRASS);
        plate(p, 250.0 - w, 45.0 + d, 2.0 * w, 130.0, STEEL);
        p.rect(235.0, 15.0 + d, 30.0, 35.0, INK);
        p.rect(240.0, 20.0 + d, 20.0, 30.0, GOLD);
        p.rect(250.0 - eyes, 75.0 + d, 2.0 * eyes, 65.0, INK);
        p.rect(255.0 - eyes, 80.0 + d, 2.0 * eyes - 10.0, 55.0, 0x07070D);
        for i in 0..5 {
            let (x, w) = if slim { (212.0 + i as f32 * 16.0, 10.0) } else { (200.0 + i as f32 * 22.0, 12.0) };
            p.rect(x, 150.0 + d, w, 10.0, INK);
        }
    });
    for (i, at) in jolts() {
        let u = since(at) / 0.6;
        if (0.0..=1.0).contains(&u) {
            let from = steps(n).get(i).and_then(|l| l.last());
            let (x, y, w) = from.map_or((215.0, 282.0, 70.0), |k| sparks(*k, slim, hx));
            p.al = 1.0 - u;
            for k in 0..22 {
                let n = k as f32;
                p.px(off + x + w * rnd(n + i as f32 * 40.0) + (rnd(n + 7.0) - 0.5) * 140.0 * u, y - 50.0 * u * rnd(n + 3.0) + 110.0 * u * u, 1.4, if k % 2 == 1 { GOLD } else { PURE });
            }
            p.al = 1.0;
        }
    }
    // where each part's seat is, and how far apart the eyes are in one that's a pair
    let seat = |k: Part| {
        let (x, y, gap) = match k {
            ArmL => (85.0, arm[0] + 75.0, 0.0),
            ArmR => (415.0, arm[1] + 75.0, 0.0),
            LegL => (200.0, 425.0, 0.0),
            LegR => (300.0, 425.0, 0.0),
            Head => (250.0, 108.0, 0.0),
            Body => (250.0, 220.0, 0.0),
            Hammer => (hx, arm[1] + 165.0, 0.0),
            Shield => (-110.0, arm[0] + 165.0, 0.0),
            Fist => (500.0, fist + 52.0, 0.0),
            Legs => (250.0, 425.0, 65.0),
            Arms => (250.0, arm[0] + 75.0, 186.0),
        };
        (x + off, y, gap)
    };
    crew(p, a, &lock, hx, seat);
    // ---- what it says
    let b = q(&[(8.95, 0.0), (9.2, 1.0), (10.55, 1.0), (10.8, 0.0)]);
    if b > 0.0 {
        let y = 505.0 - 110.0 * b;
        let (w, inset, s) = match n {
            0..=2 => (240.0, 20.0, 3.8),
            3..=6 => (380.0, 26.0, 4.6),
            _ => (400.0, 26.0, 4.6),
        };
        let x = if n == 3 { 250.0 } else { mid } - w / 2.0;
        p.rect(x, y, w, 95.0, VIO);
        p.rect(x + 6.0, y + 6.0, w - 12.0, 83.0, DUSK);
        p.rect(x + 12.0, y + 12.0, w - 24.0, 71.0, SHELL);
        let typed = ((t - 9.1) / 0.024).max(0.0) as usize;
        let all = ["BOTH", "ALL THREE", "ALL FOUR", "ALL FIVE", "ALL SIX", "ALL SEVEN", "ALL EIGHT"][n.clamp(2, 8) - 2];
        let line = format!("{all} COMBINED");
        let told: String = line.chars().take(typed).collect();
        p.word(&told, x + inset, y + 22.0, s, DUSK, Left);
        let what = match a.to {
            // (there's less room with two)
            "" if n < 3 => "ONE BOT",
            "" => "ONE BIG BOT",
            to => to,
        };
        let told: String = format!("INTO {what}!").chars().take(typed.saturating_sub(line.len())).collect();
        p.word(&told, x + inset, y + 54.0, s, DUSK, Left);
    }
}
/// Out from behind its shoulders, once they're all in.
fn wings(p: &mut Pen, t: f32, long: bool) {
    let k = (1.0 - (1.0 - cl((t - ON) / 0.35)).powi(3)) * (1.0 - ease((t - 10.5) / 0.45));
    if k <= 0.01 {
        return;
    }
    let (most, less, steep) = if long { (380.0, 52.0, 0.62) } else { (315.0, 42.0, 0.72) };
    for s in [-1.0, 1.0] {
        for (i, slope) in [-2.0f32, -0.6, 0.9, 2.4].into_iter().enumerate() {
            let short = 3 - i;
            let n = ((most - less * short as f32) * k / 10.0) as i32;
            let main = if short % 2 == 1 { VIOLET } else { STEEL };
            // the dark edge of a feather first, then the feather, with a pointed green tip
            for edge in [true, false] {
                for j in 0..=n {
                    let (x, tip) = (if s < 0.0 { 240.0 } else { 250.0 } + s * j as f32 * 10.0, j - n + 3);
                    let y = ((62.0 + i as f32 * 30.0 + slope * steep * j as f32) / 2.5).round() * 2.5;
                    let h = 36.0 - tip.max(0) as f32 * 7.0;
                    if edge {
                        p.rect(x - 5.0, y - 5.0, 20.0, h + 10.0, INK);
                    } else {
                        let c = if tip > 0 { GREEN } else { main };
                        p.rect(x, y, 10.0, h, c[0]);
                        p.rect(x, y, 10.0, 5.0, c[1]);
                        p.rect(x, y + h - 9.0, 10.0, 9.0, c[2]);
                    }
                }
            }
        }
    }
}
/// Where the sparks fly from when this part locks on: from the left, from the top, how wide.
fn sparks(k: Part, slim: bool, hx: f32) -> (f32, f32, f32) {
    match k {
        Legs if slim => (190.0, 365.0, 120.0),
        Arms if slim => (133.0, 200.0, 234.0),
        Head if slim => (195.0, 175.0, 110.0),
        Body if slim => (190.0, 185.0, 120.0),
        Legs => (165.0, 365.0, 170.0),
        LegL => (165.0, 365.0, 75.0),
        LegR => (260.0, 365.0, 75.0),
        Body => (135.0, 185.0, 230.0),
        Arms => (40.0, 200.0, 420.0),
        ArmL => (40.0, 200.0, 90.0),
        ArmR => (370.0, 200.0, 90.0),
        Fist => (412.0, 280.0, 176.0),
        Hammer => (hx - 70.0, 290.0, 140.0),
        Shield => (-180.0, 265.0, 140.0),
        Head => (170.0, 175.0, 160.0),
    }
}
/// All of them: at home, into their seats, up to the visor, and home again.
fn crew(p: &mut Pen, a: &At, lock: &[f32], hx: f32, seat: impl Fn(Part) -> (f32, f32, f32)) {
    let (t, n) = (a.t, a.who.len());
    let (mid, slim) = (middle(n), n < 4);
    let small = if slim { 0.47 } else { 0.62 };
    let q = |l: &[(f32, f32)]| keys(t, l);
    // `gap`: how many times further apart than usual the eyes are
    let pair = |p: &mut Pen, i: usize, x: f32, y: f32, s: f32, gap: f32, mut e: Eye2| {
        let half = (75.0 + 50.0 * gap) * s;
        if p.unseen(x - half, y - 107.5 * s, 2.0 * half, 215.0 * s) {
            return;
        }
        if gap > 1.001 {
            // (bigger eyes are further apart: so bigger, and each one as much smaller again)
            e.size = 1.0 + (gap - 1.0) / 0.6;
            (e.w, e.h) = (1.0 / e.size, 1.0 / e.size);
        }
        p.with(|p| {
            p.shift(x - 125.0 * s, y - 107.5 * s);
            p.scale(s, s);
            a.eyes(p, i, e);
        });
    };
    if t > JOIN + 0.7 && t < 10.55 {
        // they're one now, with the first one's eyes
        let pop = 1.0 + 0.25 * hill(t - JOIN - 0.7, 0.0, 0.5);
        let e = Eye2 { open: if t < ON { 0.25 + 0.05 * (t * 9.0).sin() } else { mix(0.25, 1.0, ease((t - ON) / 0.2)) }, joy: q(&[(9.25, 0.0), (9.5, 1.0), (10.2, 1.0), (10.45, 0.0)]), ..REST };
        return pair(p, 0, mid, 108.0, small * pop, 1.0, e);
    }
    // where they look: at the part that's coming, or that has just come
    let next = lock.iter().position(|a| t < a + 0.1);
    let aim = |s: usize, hx0: f32, hy: f32| {
        let Some(k) = steps(n).get(s).and_then(|l| l.last()) else { return (0.0, 0.0) };
        let (tx, ty) = match k {
            Legs => (250.0, 430.0),
            LegL => (200.0, 430.0),
            LegR => (300.0, 430.0),
            Body | Arms => (250.0, 280.0),
            ArmL => (85.0, 280.0),
            ArmR => (415.0, 280.0),
            Fist => (500.0, 357.0),
            Hammer => (hx, 360.0),
            Shield => (-110.0, 360.0),
            Head => (250.0, 100.0),
        };
        (((tx + mid - 250.0 - hx0) / 200.0f32).clamp(-1.0, 1.0) * 14.0, ((ty - hy) / 12.0f32).clamp(-12.0, 12.0))
    };
    let stops = if a.real && n != 4 { gates(n) } else { vec![] };
    let m = ease((t - JOIN) / 0.75);
    for (i, (job, cell)) in jobs(n).iter().zip(super::rows(n)).enumerate() {
        let (hx, hy) = (cell.0 as f32 * 250.0 + 125.0, cell.1 as f32 * 250.0 + 107.5);
        let (sx, sy, apart) = seat(*job);
        let on = step(n, *job);
        let second = jobs(n)[..i].iter().any(|k| step(n, *k) == on);
        let mut hop = lock[on] + match (n, on) {
            (4, 2) => if second { 0.15 } else { 0.1 },
            _ => if second { 0.25 } else { 0.15 },
        };
        // (nobody hangs in the air for minutes: who couldn't be there before a wait sets off after it)
        for s in stops.iter().map(|g| g.1).chain((!stops.is_empty()).then_some(REST_AT)) {
            if hop < s && s < hop + HOP * 0.92 {
                hop = s;
            }
        }
        let h = ease((t - hop) / HOP);
        // over the bottom row's end there's no window: they go round that corner, not through it
        let corner = cell.1 > 0 && hx > (n / 2) as f32 * 250.0;
        let (x, y, s);
        if t > 10.5 {
            let u = (t - 10.55 - i as f32 * 0.04) / 0.7;
            let back = ease(u);
            let (kx, ky) = if corner { (ease((u - 0.3) / 0.7), ease(u / 0.7)) } else { (back, back) };
            x = mix(mid, hx, kx);
            y = mix(108.0, hy, ky) - if corner { 0.0 } else { 50.0 * (PI * back).sin() };
            s = mix(small, 1.0, kx);
        } else {
            let hopped = if *job == Head && n < 8 { 0.0 } else { 60.0 * (PI * h).sin() };
            let (x0, y0) = (mix(hx, sx, h), mix(hy, sy, h) - hopped);
            let s0 = mix(1.0 - 0.12 * ease((t - 0.5) / 0.5), 0.4, h);
            let u = (t - JOIN) / 0.75;
            let (kx, ky) = if corner { (ease(u / 0.7), ease((u - 0.3) / 0.7)) } else { (m, m) };
            x = mix(x0, mid, kx);
            y = mix(y0, 108.0, ky) - if corner || *job == Head { 0.0 } else { 70.0 * (PI * m).sin() };
            s = mix(s0, small, m);
        }
        let mut e = REST;
        let look = ease((t - 0.6) / 0.4) * (1.0 - h);
        if n == 4 {
            if let Some(s) = next.filter(|_| h < 0.1 && t > 0.6) {
                let l = aim(s, hx, hy);
                (e.x, e.y) = (look * l.0, look * l.1);
            }
        } else if t > 0.6 {
            let s = next.unwrap_or(lock.len());
            let (to, was) = (aim(s, hx, hy), s.checked_sub(1).map(|w| (aim(w, hx, hy), ease((t - lock[w] - 0.1) / 0.28))));
            let (was, k) = was.unwrap_or((to, 1.0));
            (e.x, e.y) = (look * mix(was.0, to.0, k), look * mix(was.1, to.1, k));
        }
        if cell.1 == 0 {
            super::blink(&mut e, t, lock[0] - 0.05);
        }
        e.joy = q(&[(hop + 0.6, 0.0), (hop + 0.85, 1.0), (hop + 1.3, 1.0), (hop + 1.6, 0.0)]) * (1.0 - m);
        e.joy = e.joy.max(q(&[(11.25, 0.0), (11.45, 1.0), (11.7, 1.0), (12.0, 0.0)]));
        // one in two seats has an eye in each
        let own = if a.who.get(i).is_some_and(|w| w.look.theme == 2) { 92.0 } else { 100.0 };
        let gap = if apart > 0.0 && t <= 10.5 { mix(1.0, apart / (own * s), h * (1.0 - m)) } else { 1.0 };
        pair(p, i, x, y, s, gap, e);
    }
}

fn sound(b: &mut Beat, n: usize) {
    use super::Noise::*;
    // (more of them, a little quieter)
    let q = if n > 4 { 0.85 } else { 1.0 };
    for (i, a) in locks(n).into_iter().enumerate() {
        b.at(a - 0.56, 180.0, 700.0 + i as f32 * 90.0, 520, 0.09 * q, Hiss);
        b.at(a, 150.0, 48.0, 300, 0.34 * q, Sine);
        b.at(a, 1900.0, 260.0, 130, 0.3 * q, Hiss);
        b.at(a + 0.04, 90.0, 60.0, 160, 0.12, Square);
        for k in 0..5 {
            b.at(a + 0.19 + k as f32 * 0.055, 2600.0 + k as f32 * 160.0, 2100.0, 26, 0.12, Hiss);
        }
    }
    for i in 0..11 {
        b.at(0.9 + i as f32 * 0.56, 98.0 + (i % 2) as f32 * 12.0, 98.0, 90, 0.07, Square);
    }
    b.at(JOIN, 220.0, 880.0, 750, 0.17, Sine);
    b.at(JOIN, 110.0, 440.0, 750, 0.07, Square);
    b.at(ON, 1600.0, 140.0, 620, 0.26, Hiss);
    b.at(ON, 392.0, 392.0, 500, 0.12, Square);
    b.at(ON, 196.0, 196.0, 700, 0.12, Square);
    b.at(ON, 98.0, 98.0, 800, 0.2, Sine);
}
