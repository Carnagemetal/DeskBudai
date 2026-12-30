//! Space Launch: mission control fuels a rocket up and counts it down, and it goes up through the window above, with one of
//! them in it. For two to eight, in two rows: from seven on there are two rockets.

use super::pen::{Al::*, *};
use super::{At, Beat, PI, Scene, blink, hill, joyful};
use crate::grp::{cl, ease, keys, mix};

const GO: f32 = 6.9;
const CX: f32 = 413.0;
const FOOT: f32 = 470.0;
const P: f32 = 5.0;
const FUEL: C = 0xF0782E;

pub const SCENE: Scene = Scene {
    name: "Space Launch", cells: super::rows, few: 2, many: 8, best: 4, len: 12.2, win: 9.55,
    gates: |_| vec![(30, 1.55), (65, 3.0)], rest: 4.7, bar: (0.4, 8.9),
    label: "FUEL", lab: 0xFF9E8C, col: |_, _| FUEL, num: WHITE,
    script: |t, _| keys(t, &[(1.0, 0.0), (1.9, 0.24), (2.1, 0.27), (3.2, 0.61), (3.4, 0.64), (4.7, 1.0)]),
    view, draw, sound,
};

/// The desks while it's fuelled, the rockets while they go, and the middle for the words at the end.
fn view(t: f32, n: usize) -> f32 {
    let g = Ground::of(n);
    let (pads, end) = (g.pads.iter().sum::<usize>() as f32 / g.pads.len() as f32, g.cols as f32 - 1.0);
    keys(t, &[(1.0, if n == 3 { end } else { 0.0 }), (4.7, pads), (8.6, pads), (9.4, end / 2.0)])
}

#[derive(Clone, Copy, PartialEq)]
enum Job {
    Control,
    /// lives on the moon, above a pad
    Moon,
    Pad,
}
use Job::*;
/// Who does what, for a number of them: a column or two with a pad and the sky above it, and all the rest is mission control.
struct Ground {
    cells: &'static [(i32, i32)],
    pads: &'static [usize],
    /// how many windows wide it is, and how many of them there are in the top row
    cols: usize,
    top: usize,
    desks: usize,
}
impl Ground {
    fn of(n: usize) -> Ground {
        let n = n.clamp(2, 8);
        let (cols, pads): (usize, &[usize]) = (n.div_ceil(2), if n < 4 { &[0] } else if n < 7 { &[1] } else { &[1, 2] });
        Ground { cells: super::rows(n), pads, cols, top: n - cols, desks: n - 2 * pads.len() }
    }
    fn job(&self, i: usize) -> Job {
        match self.cells.get(i) {
            Some((c, r)) if self.pads.contains(&(*c as usize)) => if *r == 1 { Pad } else { Moon },
            _ => Control,
        }
    }
    /// How many there are before this one with the same job.
    fn nth(&self, i: usize) -> usize {
        (0..i).filter(|k| self.job(*k) == self.job(i)).count()
    }
    /// Who goes up from pad `j`.
    fn flyer(&self, j: usize) -> usize {
        (0..self.cells.len()).filter(|i| self.job(*i) == Pad).nth(j).unwrap_or(0)
    }
}
/// What it says above the desks after the first: while it's fuelled, while it's counted down, and after that.
const SAY: [[&str; 3]; 3] = [["STAND BY", "GO FOR LAUNCH", "BON VOYAGE!"], ["CHECKING LEAKS", "NO LEAKS!", "SAFE TRIP!"], ["WATCHING SKY", "SKY IS CLEAR", "STILL CLIMBING"]];

fn star(p: &mut Pen, x: f32, y: f32, s: f32, c: f32, i: usize) {
    let n = i as f32;
    p.with(|p| {
        p.al *= 0.45 + 0.55 * (c * 1.7 + n * 2.1).sin().abs();
        let col = if i % 5 == 0 { 0xFFE9A8 } else if i % 7 == 0 { VIO } else { PURE };
        if i % 6 == 0 {
            p.plus(x + s / 2.0, y + s / 2.0, s, col);
        } else {
            p.rect(x, y, s, s, col);
        }
    });
}
/// Fuelled up to `k`, standing on (or flying at) `y`.
fn rocket(p: &mut Pen, t: f32, y: f32, k: f32, fire: f32) {
    let (x0, b) = (CX, y);
    if fire > 0.0 {
        let f = (t * 22.0).floor();
        for (q, (c, w, l)) in [(FUEL, 9.0, 1.0), (GOLD, 6.0, 0.74), (0xFFF6D0, 3.0, 0.46)].into_iter().enumerate() {
            let long = 24.0 * l * fire;
            for j in 0..long.round() as usize {
                let j = j as f32;
                let h = (w * (1.0 - (j / long).powf(1.6)) + (rnd(f + j * 3.0 + q as f32) - 0.5) * 1.8).max(0.0).round();
                p.rect(x0 - h * P, b + j * P, h * 2.0 * P, P, c);
            }
        }
    }
    for j in 0..12 {
        let (w, c) = ((1.0 + j as f32 * 0.55).round(), if j > 9 { 0x5B45B8 } else { 0x7E63E6 });
        p.rect(x0 - (10.0 + w) * P, b - 62.0 + j as f32 * P, w * P, P, c);
        p.rect(x0 + 10.0 * P, b - 62.0 + j as f32 * P, w * P, P, c);
    }
    p.rect(x0 - 6.0 * P, b - P * 2.0, 12.0 * P, P * 2.0, 0x4A4D5A);
    for j in 0..36 {
        let h = if j < 12 { (10.0 * ((j as f32 + 0.6) / 12.0).sqrt()).round().max(1.0) } else if j > 32 { 9.0 } else { 10.0 };
        let y = b - 190.0 + j as f32 * P;
        p.rect(x0 - h * P, y, h * 2.0 * P, P, if j < 7 { 0x7E63E6 } else { 0xE9ECF5 });
        p.rect(x0 + (h - 3.0) * P, y, 3.0 * P, P, if j < 7 { 0x5B45B8 } else { 0xB9BFD4 });
        if j >= 7 && h > 4.0 {
            p.rect(x0 - (h - 1.0) * P, y, P, P, PURE);
        }
    }
    p.rect(x0 - 10.0 * P, b - 190.0 + 26.0 * P, 20.0 * P, P, 0x7E63E6);
    p.rect(x0 - 10.0 * P, b - 190.0 + 33.0 * P, 20.0 * P, P, 0x7E63E6);
    // the tank: it fills up
    p.rect(x0 - 6.0 * P, b - 190.0 + 27.0 * P + 3.0, 12.0 * P, 5.0 * P, 0x22242D);
    p.rect(x0 - 6.0 * P + 3.0, b - 190.0 + 27.0 * P + 6.0, ((12.0 * P - 6.0) * k / 3.0).round() * 3.0, 5.0 * P - 6.0, FUEL);
    p.disc(x0, b - 106.0, 45.0, 0x7E63E6, P);
    p.disc(x0, b - 106.0, 40.0, 0x0B0E1E, P);
}

fn draw(p: &mut Pen, a: &At) {
    let (t, tc, k) = (a.t, a.c, a.k);
    let q = |l: &[(f32, f32)]| keys(t, l);
    let on = q(&[(0.25, 0.0), (0.8, 1.0), (11.1, 1.0), (11.65, 0.0)]);
    let space = q(&[(8.75, 0.0), (9.45, 1.0)]);
    let climbed = |u: f32| 26.0 * u * u + 64.9 * u * u * u + 17.0 * u * u * u * u;
    // (the second one goes a moment later)
    let height = |j: usize| FOOT - climbed((t - j as f32 * 0.16 - GO).max(0.0));
    let fire = q(&[(6.25, 0.0), (6.5, 0.25), (6.85, 0.35), (7.1, 1.0)]);
    let shake = q(&[(6.3, 0.0), (7.0, 1.0), (7.7, 1.0), (8.7, 0.0)]);
    let aboard = q(&[(0.55, 0.0), (1.15, 1.0)]);
    let g = &Ground::of(a.who.len());
    let (c, r) = g.cells.get(a.i).map_or((0, 0), |c| (c.0 as usize, c.1 as usize));
    let (cf, rf, job, j) = (c as f32, r as f32, g.job(a.i), g.nth(a.i));
    let wide = g.cols as f32 * 250.0;
    // (everything about a pad is drawn as if it were in the second column)
    let pads = || g.pads.iter().enumerate().map(|(j, c)| (j, *c as f32 * 250.0 - 250.0));
    // ---- its own eyes
    let mut e = REST;
    if job == Control {
        // mission control, looking at the rocket
        let to = if c > g.pads[0] { -1.0 } else { 1.0 };
        e.size = 1.0 - 0.17 * on;
        e.y = 6.0 * on;
        e.x = to * (9.0 + 3.0 * (tc * 1.3 + rf * 2.0).sin()) * q(&[(1.0, 0.0), (1.4, 1.0), (8.6, 1.0), (9.2, 0.0)]);
        // down to the desk and up again while it fuels, one after the other; a nod for each number
        let d = if g.desks > 2 { j as f32 * 1.8 / (g.desks as f32 - 1.0) } else { rf * 0.7 };
        e.y += 7.0 * q(&[(1.6 + d, 0.0), (1.9 + d, 1.0), (2.6 + d, 1.0), (2.9 + d, 0.0)]);
        for n in [5.1, 5.7, 6.3] {
            e.y += 7.0 * hill(t, n - 0.05 + rf * 0.03, n + 0.3 + rf * 0.03);
        }
        e.size += 0.08 * q(&[(6.6, 0.0), (6.95, 1.0), (7.6, 1.0), (8.2, 0.0)]);
        let up = q(&[(7.1, 0.0), (if r == 1 { 8.0 } else { 8.2 }, 1.0), (8.75, 1.0), (9.2, 0.0)]);
        e.y -= if r == 1 { 26.0 } else { 14.0 } * up;
        e.x += to * 9.0 * up + shake * 1.6 * (t * 61.0 + rf).sin();
        blink(&mut e, t, if r == 1 { 3.9 } else { 2.6 });
    } else if job == Moon {
        // the one that lives on the moon
        let m = on * (1.0 - space);
        e.size = 1.0 - 0.58 * m;
        e.x = -45.0 * m;
        e.y = 2.0 * m;
        let down = q(&[(4.9, 0.0), (5.2, 1.0), (7.3, 1.0), (8.3, -1.0), (8.7, -1.0), (9.2, 0.0)]);
        e.y += 11.0 * down;
        e.x += 6.0 * down.abs();
        e.size += 0.07 * q(&[(7.3, 0.0), (7.6, 1.0), (8.4, 1.0), (8.9, 0.0)]);
        // (not just when a real update waits)
        blink(&mut e, t, 2.2 + j as f32 * 0.8);
        if g.desks == 0 {
            for n in [5.1, 5.7, 6.3] {
                e.y += 7.0 * hill(t, n - 0.05, n + 0.3);
            }
        }
    } else {
        e.none = t < 9.0;
    }
    if t > 8.8 {
        let float = q(&[(9.3, 0.0), (9.8, 1.0), (10.7, 1.0), (11.3, 0.0)]);
        e.y += 5.0 * (t * 2.1 + cf * 1.7 + rf * 2.6).sin() * float;
        e.roll += 0.05 * (t * 1.6 + cf * 2.0 + rf).sin() * float;
        joyful(&mut e, t, 9.55 + (cf + rf) * 0.08, 11.1, 14.0);
        if job == Pad {
            e.open = q(&[(9.05, 0.05), (9.4, 1.0)]);
            e.w = q(&[(9.0, 0.0), (9.2, 1.0)]);
        }
    }
    // ---- behind them
    let (ox, oy) = (cf * 250.0, rf * 250.0);
    p.save();
    p.al = on;
    if job == Control {
        p.al = on * (1.0 - space);
        p.rect(0.0, 0.0, 250.0, 250.0, 0x101626);
        for i in 0..5 {
            p.rect(i as f32 * 50.0 + 1.0, 48.0, 48.0, 140.0, if i % 2 == 1 { 0x141B2E } else { 0x121829 });
        }
    } else {
        p.fade(0.0, 0.0, 250.0, 250.0, (-oy, 500.0 - oy), &[(0.0, 0x05060F, 1.0), (0.55, 0x101238, 1.0), (1.0, 0x3A2358, 1.0)]);
    }
    p.al = on * space;
    p.rect(0.0, 0.0, 250.0, 250.0, 0x05060F);
    if job != Control || space > 0.0 {
        p.al = on * if job != Control { 1.0 } else { space };
        for i in 0..46 {
            let n = i as f32;
            let x = 250.0 * rnd(n + cf * 60.0 + rf * 170.0);
            let y = (250.0 * rnd(n * 3.0 + cf * 31.0 + rf * 77.0) + 16.0 * (t - 8.4).max(0.0) * (0.4 + rnd(n))) % 250.0;
            if job == Pad && y > 150.0 && space < 1.0 {
                continue;
            }
            star(p, x, y, if i % 3 > 0 { 2.5 } else { 4.0 }, tc, i);
        }
    }
    if job == Moon {
        let (edge, face, dent) = if j == 0 { (0xD9DCE9, 0xECEEF6, 0xC3C7D9) } else { (0xE0A070, 0xF2BE8C, 0xCF8A5C) };
        p.al = on * (1.0 - space);
        p.disc(80.0, 110.0, 73.0, edge, 5.0);
        p.disc(76.0, 106.0, 65.0, face, 5.0);
        for (x, y, z) in [(34.0, 72.0, 9.0), (121.0, 151.0, 10.0), (42.0, 157.0, 7.0), (118.0, 68.0, 6.0)] {
            p.disc(x, y, z, dent, 5.0);
        }
        p.disc(80.0, 110.0, 49.0, 0x0B0E1E, 5.0);
    }
    if space > 0.0 {
        // the home planet, right across the bottom row; a ringed one and a small one above
        p.al = on * space;
        p.shift(-ox, -oy);
        let s = 40.0 * (1.0 - ease((t - 8.75) / 1.2));
        let z = (g.cols as f32 / 2.0).max(1.0);
        let (big, mid) = ((335.0 * z * z).round(), wide / 2.0);
        p.disc(mid, 455.0 + big + s, big, 0x2E63C9, 5.0);
        p.disc(mid, 461.0 + big + s, big - 7.0, 0x3F86E8, 5.0);
        let land = [(150.0, 500.0, 40.0), (190.0, 520.0, 34.0), (330.0, 486.0, 26.0), (365.0, 506.0, 46.0), (60.0, 560.0, 40.0), (250.0, 512.0, 30.0), (225.0, 494.0, 20.0), (20.0, 520.0, 44.0), (480.0, 524.0, 36.0)];
        for (x, y, r) in land.into_iter().take(if g.cols > 2 { 9 } else { 5 }) {
            p.disc((x - 250.0) * z + mid, y + s, r, 0x4BC98A, 5.0);
        }
        if r == 0 && c + 1 == g.top {
            p.with(|p| {
                p.shift(cf * 250.0 - 250.0, if g.top > 1 { 0.0 } else { 160.0 });
                p.disc(452.0, 48.0, 20.0, 0xFF9E8C, 4.0);
                p.rect(418.0, 48.0, 68.0, 5.0, GOLD);
                p.rect(426.0, 53.0, 52.0, 3.0, GOLD);
            });
        }
        if a.i == 0 {
            p.disc(38.0, 205.0, 12.0, VIO, 4.0);
        }
    }
    p.back();
    a.eyes(p, a.i, e);
    if job == Control && on > 0.0 {
        desk(p, a, &e, r, on, space);
    }
    // ---- over all of them
    p.shift(-ox, -oy);
    p.al = on;
    let jx = shake * if t < GO + 0.25 { 1.8 } else { 1.0 } * (t * 70.0).sin();
    for (_, x) in pads().filter(|_| space < 1.0) {
        p.with(|p| {
            p.shift(x, 0.0);
            p.only(250.0, 0.0, 250.0, 500.0);
            p.al = on * (1.0 - space);
            pad(p, t, tc, k);
        });
    }
    // the rockets, and whoever's in them
    for (j, x) in pads().filter(|(_, x)| *x + 250.0 == ox) {
        let y = height(j);
        if t < 9.4 && t > 0.3 {
            p.with(|p| {
                p.shift(x, 0.0);
                p.only(250.0, -60.0, 250.0, 560.0);
                p.shift(jx, 250.0 * (1.0 - ease((t - 0.3) / 0.5)));
                rocket(p, t, y, k, fire);
            });
        }
        if t < 9.0 {
            let z = mix(1.0, 0.43, aboard);
            let mut e = REST;
            e.x = 9.0 * (tc * 1.5).sin() * aboard * (1.0 - ease((t - 5.2) / 0.6));
            e.lid = 0.25 * q(&[(5.0, 0.0), (5.3, 1.0), (GO, 1.0), (GO + 0.2, 0.0)]);
            e.size = 1.0 + 0.14 * q(&[(GO, 0.0), (GO + 0.2, 1.0)]);
            e.y = 12.0 * q(&[(GO, 0.0), (GO + 0.25, 1.0), (8.2, 1.0), (8.6, 0.0)]);
            blink(&mut e, t, 3.0);
            blink(&mut e, t, 4.75);
            p.with(|p| {
                p.al = 1.0;
                p.shift(x + mix(375.0, CX, aboard) + jx, mix(357.5, y - 106.0, aboard));
                p.scale(z, z);
                p.shift(-125.0, -107.5);
                a.eyes(p, g.flyer(j), e);
            });
        }
    }
    // smoke: along the ground, through the join, and after it up the sky
    for (_, px) in pads().filter(|_| t > 6.25 && t < 10.0) {
        for i in 0..62 {
            let n = i as f32;
            let b = 6.28 + n * 0.033;
            let v = (t - b) / (1.5 + 0.7 * rnd(n));
            if !(0.0..=1.0).contains(&v) {
                continue;
            }
            let (s, late, bu) = (if i % 2 == 1 { 1.0 } else { -1.0 }, b > GO + 0.55, (b - GO).max(0.0));
            let x = px + CX + s * if late { 18.0 + 34.0 * v } else { 20.0 + (150.0 + 190.0 * rnd(n + 5.0)) * (1.0 - (1.0 - v).powi(2)) };
            let y = if late { FOOT - climbed(bu) + 72.0 + 30.0 * v } else { 466.0 - (20.0 + 70.0 * rnd(n + 9.0)) * v };
            let r = 13.0 + if late { 20.0 } else { 36.0 } * v.sqrt() * (0.7 + 0.5 * rnd(n));
            p.al = on * (1.0 - v).powf(0.8) * 0.95 * (1.0 - space * 0.7);
            p.disc(x, y + 4.0, r, 0x8E90A8, 5.0);
            p.disc(x - 2.0, y - 3.0, r * 0.8, [0xDADDE8, 0xC9CDDD, 0xEDEFF6][i % 3], 5.0);
        }
    }
    // boards on the control room's walls: the first says how far it is
    if space < 1.0 {
        p.al = on * (1.0 - space);
        let (say, col) = if t < 4.75 { ("FUELLING", 0xFF9E8C) } else if t < 5.1 { ("ALL SET", 0x4BE08A) } else if t < 5.7 { ("3", GOLD) } else if t < 6.3 { ("2", GOLD) } else if t < GO { ("1", GOLD) } else { ("LIFT OFF!", 0x4BE08A) };
        if job == Control {
            p.rect(ox + 16.0, oy + 10.0, 218.0, 36.0, 0x0A0F1C);
            p.rect(ox + 16.0, oy + 8.0, 218.0, 3.0, 0x46517A);
            p.rect(ox + 16.0, oy + 45.0, 218.0, 3.0, 0x46517A);
            if j == 0 {
                p.word(say, ox + 125.0, oy + 18.0, 4.2, col, Mid);
            } else {
                let step = if t < 4.75 { 0 } else if t < GO { 1 } else { 2 };
                p.word(SAY[(j - 1) % 3][step], ox + 125.0, oy + 20.0, 3.6, if step == 0 { GREY } else { TEAL }, Mid);
            }
        } else if g.desks == 0 && t < 8.6 && !(5.1..=GO).contains(&t) {
            // (nobody in mission control: it's up in the sky)
            p.big(say, 125.0, 13.0, 4.2, col, Mid);
        }
    }
    // the count, big, in the sky
    for (from, s) in [(5.1, "3"), (5.7, "2"), (6.3, "1")] {
        let v = t - from;
        if (0.0..=0.58).contains(&v) {
            p.al = on * (1.0 - ease((v - 0.42) / 0.16));
            for (_, x) in pads() {
                p.big(s, x + 440.0, mix(60.0, 84.0, ease(v / 0.14)), mix(20.0, 13.0, ease(v / 0.14)), GOLD, Mid);
            }
        }
    }
    if t > 9.2 {
        home(p, a, g, on);
    }
}

/// Mission control's headset, and its desk.
fn desk(p: &mut Pen, a: &At, e: &Eye2, r: usize, on: f32, space: f32) {
    let (t, tc, k) = (a.t, a.c, a.k);
    p.save();
    p.al = on;
    let (hx, hy) = (125.0 + e.x * 0.9, 108.5 + e.y * 0.8);
    for i in 0..=44 {
        let (s, c) = (PI * (1.0 + i as f32 / 44.0)).sin_cos();
        p.px(hx + c * 85.0 - 3.0, hy + 4.0 + s * 62.0 - 3.0, 2.1, 0xC9CEDB);
    }
    for s in [-1.0, 1.0] {
        p.rect(hx + s * 85.0 - 9.0, hy - 12.0, 18.0, 40.0, 0xC9CEDB);
        p.rect(hx + s * 85.0 - 5.0, hy - 6.0, 10.0, 28.0, a.hue(a.i));
    }
    for i in 0..8 {
        p.px(hx - 82.0 + i as f32 * 5.0, hy + 30.0 + i as f32 * 3.2, 1.6, 0xC9CEDB);
    }
    p.rect(hx - 44.0, hy + 51.0, 13.0, 10.0, if t > 4.9 && t < 7.3 && (t * 20.0).sin() > 0.0 { RED } else { 0x8B90A3 });
    if space < 1.0 {
        p.al = on * (1.0 - space);
        p.shift(0.0, 75.0 * space);
        p.rect(0.0, 192.0, 250.0, 58.0, 0x2B3350);
        p.rect(0.0, 192.0, 250.0, 5.0, 0x46517A);
        p.rect(16.0, 203.0, 96.0, 38.0, 0x0A0F1C);
        if r == 1 {
            for i in 0..22 {
                let n = i as f32;
                let h = 8.0 + 22.0 * k * (0.6 + 0.4 * rnd(n + (tc * 6.0).floor()));
                p.rect(19.0 + n * 4.1, 238.0 - h, 3.0, h, if n / 22.0 < k { FUEL } else { 0x2A3350 });
            }
        } else {
            for i in 0..15 {
                p.rect(22.0 + i as f32 * 6.0, 236.0 - 28.0 * (i as f32 / 14.0).powf(0.6), 4.0, 2.5, 0x2F5B52);
            }
            let v = cl((t - GO) / 1.9);
            p.rect(20.0 + 84.0 * v, 233.0 - 28.0 * v.powf(0.6), 7.0, 7.0, 0x4BE08A);
        }
        for i in 0..14 {
            let n = i as f32;
            let lit = rnd(n + (tc * 3.0 + n * 0.3).floor() * 7.0 + r as f32 * 40.0) > 0.45;
            p.rect(126.0 + (i % 7) as f32 * 16.0, 206.0 + (i / 7) as f32 * 18.0, 10.0, 10.0, if lit { [TEAL, GOLD, RED, VIO][i % 4] } else { 0x1A2036 });
        }
    }
    p.back();
}
/// The ground and the tower.
fn pad(p: &mut Pen, t: f32, tc: f32, k: f32) {
    p.rect(250.0, 470.0, 250.0, 30.0, 0x1C1836);
    p.rect(250.0, 470.0, 250.0, 4.0, 0x4A4470);
    for i in 0..8 {
        p.rect(256.0 + i as f32 * 32.0, 480.0, 18.0, 6.0, 0x2C2850);
    }
    let tx = 292.0;
    p.rect(tx - 16.0, 285.0, 6.0, 185.0, 0x8F3F4E);
    p.rect(tx + 12.0, 285.0, 6.0, 185.0, 0x8F3F4E);
    for j in 0..9 {
        for i in 0..5 {
            let n = i as f32;
            p.px(tx - 13.0 + n * 6.0, if j % 2 == 1 { 289.0 + n * 4.0 } else { 305.0 - n * 4.0 } + j as f32 * 20.0, 1.5, 0x6E2F3E);
        }
    }
    if (tc * 5.0).sin() > 0.0 {
        p.rect(tx - 3.0, 274.0, 9.0, 9.0, RED);
    }
    p.rect(tx - 3.0, 283.0, 9.0, 4.0, 0x8F3F4E);
    let arm = 1.0 - ease((t - 5.9) / 0.6);
    p.rect(tx + 15.0, 330.0, 20.0 + 34.0 * arm, 8.0, 0x8F3F4E);
    p.rect(tx + 15.0, 424.0, 24.0 + 36.0 * arm, 7.0, FUEL);
    if k > 0.0 && k < 1.0 {
        for i in 0..3 {
            p.rect(tx + 18.0 + (tc * 70.0 + i as f32 * 20.0) % 58.0, 425.5, 6.0, 4.0, PURE);
        }
    }
}
/// Among the stars: a little rocket goes round behind the words.
fn home(p: &mut Pen, a: &At, g: &Ground, on: f32) {
    let (t, all) = (a.t, g.cols as f32 * 250.0);
    // (lower where the words have only half of a row)
    let high = if g.top < g.cols && g.top < 3 { 70.0 } else { 190.0 };
    let v = (t - 9.2) / 2.3;
    let way = |v: f32| (mix(-40.0, all + 40.0, v), 330.0 - high * (PI * (0.1 + 0.8 * v)).sin());
    if v < 1.0 {
        for i in 1..16 {
            let w = v - i as f32 * 0.012;
            if w > 0.0 {
                p.al = on * (1.0 - i as f32 / 16.0);
                let (x, y) = way(w);
                p.px(x, y + (rnd(i as f32) - 0.5) * 7.0, 1.5, [GOLD, PURE, VIO][i % 3]);
            }
        }
        p.al = on;
        let (x, y) = way(v);
        let turn = (-high * 0.8 * PI * (PI * (0.1 + 0.8 * v)).cos()).atan2(all + 80.0);
        p.with(|p| {
            p.shift(x, y);
            p.turn(turn + PI / 2.0);
            p.art(&["..v..", ".vvv.", ".www.", ".wkw.", ".www.", "vwwwv", "vwwwv", "v.o.v"], &[('v', 0x7E63E6), ('w', PURE), ('k', 0x0B0E1E), ('o', FUEL)], -12.0, -20.0, 5.0, false);
        });
    }
    for (s, x, y, px, c, f) in [("IN ORBIT", g.top as f32 * 125.0, 14.0, if g.top > 1 { 8.0 } else { 7.0 }, VIO, 0.0), (a.to, all / 2.0, 420.0, 6.0, WHITE, 8.0)] {
        let w = wide(s, px);
        for (i, ch) in s.chars().enumerate() {
            let v = t - 9.55 - (f + i as f32) * 0.05;
            if v >= 0.0 {
                p.al = on * (1.0 - ease((t - 10.95) / 0.35));
                p.big(ch.encode_utf8(&mut [0; 4]), x - w / 2.0 + i as f32 * 4.0 * px, y + (1.0 - cl(v / 0.26)).powi(2) * 60.0 - 8.0 * hill(v, 0.2, 0.5), px, c, Left);
            }
        }
    }
}

fn sound(b: &mut Beat, _: usize) {
    use super::Noise::*;
    b.at(0.45, 300.0, 520.0, 160, 0.1, Sine);
    for i in 0..13 {
        let (n, t) = (i as f32, 1.05 + i as f32 * 0.28);
        b.at(t, 190.0 + 22.0 * n, 230.0 + 24.0 * n, 190, 0.1, Sine);
        if i % 2 == 1 {
            b.at(t + 0.05, 900.0, 500.0, 90, 0.06, Hiss);
        }
    }
    b.at(4.75, 1047.0, 1047.0, 80, 0.12, Square);
    b.at(4.84, 1319.0, 1319.0, 130, 0.12, Square);
    for t in [5.1, 5.7, 6.3] {
        b.at(t, 784.0, 784.0, 140, 0.16, Square);
    }
    b.at(GO, 1568.0, 1568.0, 380, 0.16, Square);
    b.at(6.3, 260.0, 500.0, 700, 0.16, Hiss);
    b.at(6.85, 700.0, 1300.0, 900, 0.34, Hiss);
    b.at(7.4, 1200.0, 900.0, 1000, 0.34, Hiss);
    b.at(8.1, 900.0, 260.0, 1100, 0.26, Hiss);
    b.at(6.85, 48.0, 95.0, 1500, 0.2, Sine);
    b.at(7.0, 160.0, 900.0, 1700, 0.07, Sine);
    for i in 0..5 {
        let f = 1568.0 * 2f32.powf(i as f32 * 0.2);
        b.at(9.05 + i as f32 * 0.09, f, f, 120, 0.05, Sine);
    }
}
