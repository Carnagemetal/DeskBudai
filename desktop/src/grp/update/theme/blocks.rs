//! Block Jump: the old jumping games. Level One: a crate to bump at every quarter, bugs to bounce on, and a big bell at the end.
//! The Big Bug On The Roof: everyone gives it a bump as it goes by over their heads, and then all of them jump at once.

use super::kit::*;
use super::gear::{acorn, gem, leaf, walker};
use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, coin, put, show, tune};

const CREAM: C = 0xFFF6D0;
const INK: C = 0x174A7A;
const PALE_GOLD: C = 0xFFF1B8;
const BRICK: C = 0xB0643C;
const GRASS: C = 0x5CD65C;

/// A crate with a star on it, till it's used.
fn crate_box(x: &mut Px, px: f64, y: f64, used: bool, c: f64) {
    let own = if used { 0x8E7A66 } else { 0xF0A83A };
    x.rect(px - 6.0, y - 6.0, 12.0, 12.0, dark(own, 0.5));
    x.rect(px - 5.0, y - 5.0, 10.0, 10.0, own);
    x.rect(px - 5.0, y - 5.0, 10.0, 1.0, light(own, 0.5));
    x.rect(px - 5.0, y - 5.0, 1.0, 10.0, light(own, 0.3));
    for (a, b) in [(-4.0, -4.0), (3.0, -4.0), (-4.0, 3.0), (3.0, 3.0)] {
        x.dot(px + a, y + b, dark(own, 0.5));
    }
    if used {
        x.rect(px - 3.0, y - 1.0, 6.0, 2.0, 0x6E5C4A);
        return;
    }
    let star = if (c * 5.0 + px).sin() > 0.6 { PURE } else { 0xFFF6C8 };
    for (a, b, w) in [(0.0, -3.0, 1.0), (-1.0, -2.0, 3.0), (-3.0, -1.0, 7.0), (-2.0, 0.0, 5.0), (-2.0, 1.0, 5.0), (-3.0, 2.0, 2.0), (2.0, 2.0, 2.0)] {
        x.rect(px + a - 0.5, y + b, w, 1.0, star);
    }
}
fn bricks(x: &mut Px, px: f64, y: f64, c: C) {
    x.rect(px - 6.0, y - 6.0, 12.0, 12.0, dark(c, 0.45));
    for j in 0..3 {
        for i in 0..3 {
            let a = px - 6.0 + i as f64 * 5.0 - (j % 2) as f64 * 2.0;
            let (from, to, y) = (a.max(px - 6.0), (a + 4.0).min(px + 5.0), y - 6.0 + j as f64 * 4.0);
            if to > from {
                x.rect(from, y, to - from, 3.0, c);
                x.rect(from, y, to - from, 1.0, light(c, 0.35));
            }
        }
    }
}
/// A coin that's turning. `i`: how far round it is to begin with.
fn spin(f: &mut Px, x: f64, y: f64, t: f64, i: f64) {
    let w = (3.0 * (t * 8.0 + i).cos().abs()).max(0.7);
    for j in -4..=4 {
        let j = j as f64;
        let q = w * (1.0 - j * j / 20.0).sqrt();
        f.rect(x - q, y + j, 2.0 * q, 1.0, if j < 0.0 { 0xFFE98A } else { GOLD });
    }
    f.rect(x - 0.5, y - 2.0, 1.0, 4.0, 0xB07F1C);
}
/// A window's worth of ground, `far` along: its colour, the stones' and the grass's.
fn ground(x: &mut Px, [c, d, top]: [C; 3], far: f64) {
    x.rect(0.0, 62.0, 80.0, 18.0, c);
    for j in 0..3 {
        for i in -1..9 {
            let a = ((i * 10 + j % 2 * 5) as f64 - far).rem_euclid(90.0) - 10.0;
            let (from, to) = (a.max(0.0), (a + 8.0).min(80.0));
            if to > from {
                x.rect(from, 67.0 + j as f64 * 5.0, to - from, 4.0, d);
            }
        }
    }
    x.rect(0.0, 62.0, 80.0, 4.0, top);
    x.rect(0.0, 62.0, 80.0, 1.0, light(top, 0.45));
    for i in 0..80 {
        let n = i + far.floor() as i32;
        if n.rem_euclid(5) < 3 {
            x.rect(i as f64, 66.0, 1.0, if n.rem_euclid(10) < 5 { 2.0 } else { 1.0 }, top);
        }
    }
}
/// A big flower: a stalk with a leaf each side, and petals round a yellow middle.
fn flower(x: &mut Px, px: f64, h: f64, c: C) {
    x.rect(px - 1.0, 62.0 - h, 2.0, h, 0x2F8A4A);
    x.oval(px - 4.0, 59.0, 3.5, 1.6, 0x3EA85C);
    x.oval(px + 4.0, 58.0, 3.5, 1.6, 0x3EA85C);
    for i in 0..6 {
        let a = i as f64 / 6.0 * 2.0 * PI;
        x.disc(px + 4.6 * a.cos(), 61.0 - h + 4.0 * a.sin(), 2.9, if i % 2 == 0 { c } else { dark(c, 0.2) });
    }
    x.disc(px, 61.0 - h, 2.6, GOLD);
}
#[derive(Clone, Copy, PartialEq)]
enum Doing {
    Stands,
    Runs,
    Jumps,
}
/// How high a jump is, 0 to 1: at the top at `a`, and `w` each side of that.
fn hop(t: f64, a: f64, w: f64) -> f64 {
    let u = (t - a + w) / (2.0 * w);
    if u > 0.0 && u < 1.0 { 4.0 * u * (1.0 - u) } else { 0.0 }
}
/// One of us, `k` of the usual size, with its eyes' middle here: a body, an acorn cup for a hat and a leaf on it.
#[allow(clippy::too_many_arguments)]
fn hero(x: &mut Px, f: &mut Px, (cx, cy): (f64, f64), k: f64, [c, cap, green]: [C; 3], run: f64, doing: Doing) {
    let mut j = 0.0;
    while j < 21.0 * k {
        let q = (30.0 * k + 4.0) * if j < 15.0 * k { 1.0 } else { 1.0 - 0.09 / k * (j - 15.0 * k + 1.0) };
        x.rect(cx - q / 2.0, cy - 9.0 * k + j, q, 1.0, if j < 2.0 { 0x0D0A18 } else { 0x171326 });
        j += 1.0;
    }
    // (drawn at its full size first)
    let mut own = Px::new(68, 62);
    own.shift(34.0 - r(cx), 34.0 - r(cy));
    let air = doing == Doing::Jumps;
    for q in [-1.0, 1.0] {
        let s = if doing == Doing::Runs { (run * 16.0 + if q > 0.0 { PI } else { 0.0 }).sin() } else { 0.0 };
        own.rect(cx + q * 6.0 - 3.0 + s * 3.0, cy + 17.0 + if air { q } else { 0.0 } - s.max(0.0) * 2.0, 7.0, 4.0, 0x6E4A2A);
    }
    own.rect(cx - 9.0, cy + 10.0, 18.0, 8.0, c);
    own.rect(cx - 9.0, cy + 10.0, 18.0, 1.0, light(c, 0.4));
    own.rect(cx - 1.0, cy + 12.0, 2.0, 2.0, GOLD);
    for q in [-1.0, 1.0] {
        if air {
            own.rect(cx + q * 13.0 - 2.0, cy + 4.0, 5.0, 7.0, c);
        } else {
            own.rect(cx + q * 12.0 - 2.0, cy + 11.0, 4.0, 6.0, c);
        }
    }
    own.stamp(&acorn(cap), cx, cy + 1.0);
    leaf(&mut own, cx + 4.0, cy - 27.0, green);
    f.with(|f| {
        f.shift(r(cx - 34.0 * k), r(cy - 34.0 * k));
        f.scale(r(68.0 * k) / 68.0, r(62.0 * k) / 62.0);
        f.show(&own, 0.0, 0.0);
    });
}
/// While it waits, whoever stands skips on the spot, a square high, each in its own time.
fn idle(n: &Now, i: usize) -> f64 {
    if n.at.held > 0.6 && (n.c * 4.0 + i as f64 * 1.7).sin() > 0.55 { -SQ } else { 0.0 }
}
/// The tune under it: a note, and every other time a low one, `many` times.
fn music(s: &mut super::Notes, many: usize, high: [f64; 16], k: f64, loud: f64, low: [f64; 8]) {
    for i in 0..many {
        let (a, f, l) = (700.0 + i as f64 * 140.0, high[i % 16] * k, low[i / 2 % 8]);
        if f > 0.0 {
            s.push((a, f, f, 85.0, loud, Square));
        }
        if i % 2 == 0 {
            s.push((a, l, l, 110.0, 0.10, Sine));
        }
    }
}

// ------------------------------------------------------------------------------ level one ---

mod level {
    use super::*;
    const FULL: f64 = 7.1;
    const END: f64 = 12.0;
    /// it rings the bell
    const BELL: f64 = 7.95;
    const Q: [f64; 4] = [2.4, 3.9, 5.4, FULL];
    /// it bounces on a bug between one crate and the next
    const BUGS: [f64; 2] = [3.15, 4.65];
    /// where it runs, in squares across the window
    const AT: f64 = 40.0 - 21.0 / SQ;
    const TOWER: f64 = 40.0 + 5.55 * 26.0;
    pub const FILM: Film = Film { end: END, shake, eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "Block Jump", cells: row, few: 1, many: 1, best: 1, len: 12.7, win: 10.75,
        // (its feet are on the ground: the second and third are as it lands from a bug)
        gates: |_| vec![(25, 1.95), (50, 3.615), (75, 5.115)], rest: 6.98, bar: (0.2, 7.45),
        label: "LEVEL", lab: GRASS, col: |_, _| 0xF0A83A, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn crates() -> impl Iterator<Item = (usize, f64)> {
        Q.into_iter().take(3).enumerate()
    }
    /// How far along the level it has run.
    fn far(t: f64) -> f64 {
        (t - 0.8).clamp(0.0, 5.55) * 26.0
    }
    /// How high it is, off the ground.
    fn high(t: f64) -> f64 {
        let mut y: f64 = 0.0;
        for (_, a) in crates() {
            y = y.max(14.0 * hop(t, a, 0.3));
        }
        for a in BUGS {
            y = y.max(14.0 * hop(t, a - 0.22, 0.22)).max(12.0 * hop(t, a + 0.24, 0.24)).max(7.0 * bump(t, a - 0.09, a + 0.09));
        }
        // (it lands from the bug as it jumps for the crate: that's where it may have to wait, so it has to be right down)
        if y < 2.0 { 0.0 } else { y }
    }
    fn shake(t: f64) -> f64 {
        crates().map(|(_, a)| jolt(t, a, 0.9, 10.0)).sum::<f64>() + jolt(t, BELL, 2.0, 4.0)
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        music(&mut s, 44, [330.0, 0.0, 392.0, 330.0, 0.0, 262.0, 294.0, 330.0, 349.0, 0.0, 440.0, 349.0, 0.0, 294.0, 330.0, 349.0], 1.0, 0.085, [131.0, 196.0, 131.0, 196.0, 175.0, 262.0, 175.0, 262.0]);
        for (_, a) in crates() {
            s.extend([((a - 0.3) * 1000.0, 260.0, 620.0, 200.0, 0.13, Square), (a * 1000.0, 180.0, 120.0, 70.0, 0.2, Square)]);
            s.extend(coin(a + 0.04, 0.13));
        }
        for a in BUGS {
            s.extend([((a - 0.44) * 1000.0, 260.0, 560.0, 160.0, 0.12, Square), (a * 1000.0, 500.0, 140.0, 100.0, 0.2, Square), (a * 1000.0, 300.0, 90.0, 90.0, 0.2, Hiss)]);
        }
        s.push((FULL * 1000.0, 330.0, 1300.0, 420.0, 0.15, Square));
        s.extend(tune(FULL, &[523.0, 587.0, 659.0, 698.0, 784.0], 0.1, 60.0, Square));
        let l = BELL * 1000.0;
        s.extend([(7650.0, 260.0, 760.0, 260.0, 0.14, Square), (l, 1047.0, 1040.0, 1300.0, 0.24, Sine), (l, 2637.0, 2620.0, 900.0, 0.12, Sine), (l, 1568.0, 1560.0, 1100.0, 0.10, Sine)]);
        for i in 0..4 {
            let i = i as f64;
            s.extend([(8600.0 + i * 330.0, 700.0, 150.0, 240.0, 0.2, Hiss), (8600.0 + i * 330.0, 1300.0 + i * 200.0, 2000.0 + i * 200.0, 120.0, 0.08, Sine)]);
        }
        s.extend(tune(10.0, &[392.0, 494.0, 587.0, 523.0, 784.0], 0.12, 105.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.37);
        let up = high(t) + 8.0 * ease((t - 6.45) / 0.18) + if t > 7.55 && t < 8.6 { 9.0 * hop(t, BELL, 0.35) } else { 0.0 };
        e.x = on * mix(-26.0, 0.0, ease((t - 6.35) / 0.5));
        e.y = on * (52.0 - up * SQ);
        if t > 0.8 && t < 6.35 && high(t) < 0.5 {
            e.y += on * 1.6 * (n.c * 16.0).sin().abs();
        }
        if t > 0.8 && t < 6.4 {
            e.x += on * 5.0;
        }
        for (_, a) in crates() {
            e.y -= on * 4.0 * keys(t, &[(a - 0.45, 0.0), (a - 0.3, 1.0), (a + 0.1, 1.0), (a + 0.25, 0.0)]);
            if t > a - 0.02 && t < a + 0.12 {
                e.open *= 0.35;
            }
        }
        if t > 7.2 && t < 8.0 {
            e.y -= on * 4.0;
        }
        if t > 6.6 {
            e.y += idle(n, 0);
        }
        e.blink(t, 1.4);
        e.blink(t, 6.75);
        e.joyful(t, 8.15, 9.3, 0.0);
        e.joyful(t, 10.8, END - 0.35, 8.0);
        vec![e]
    }
    fn hills(x: &mut Px, s: f64, wind: f64) {
        x.bands(80.0, -6.0, 62.0, &[0x58A8F0, 0x6EB8F4, 0x88C8F8, 0xA6D8FA, 0xC6E8FC, 0xE6F6FE]);
        for i in 0..4 {
            let (px, y) = ((i as f64 * 43.0 - s * 0.2 - wind).rem_euclid(130.0) - 28.0, 12.0 + (i % 3) as f64 * 7.0);
            for (a, b, rad) in [(0.0, 0.0, 5.0), (7.0, -2.0, 6.0), (14.0, 0.0, 5.0)] {
                x.oval(px + a, y + b, rad, rad * 0.7, PURE);
            }
        }
        for i in 0..4 {
            let (px, h) = ((i as f64 * 46.0 + 10.0 - s * 0.45).rem_euclid(150.0) - 34.0, (i % 2) as f64 * 8.0);
            x.oval(px, 64.0, 19.0, 18.0 + h, 0x5CC07A);
            x.oval(px - 3.0, 64.0, 14.0, 14.0 + h, 0x78D490);
        }
    }
    /// The bell at the end of the level, on its tower.
    fn tower(x: &mut Px, px: f64, t: f64) {
        x.rect(px - 26.0, 60.0, 52.0, 8.0, 0xC9B8A0);
        for j in 0..2 {
            for i in 0..6 {
                x.rect(px - 25.0 + i as f64 * 9.0, 61.0 + j as f64 * 4.0, 8.0, 3.0, 0xE2D4BC);
            }
        }
        x.rect(px - 27.0, 59.0, 54.0, 2.0, 0xF2E8D4);
        for q in [-24.0, 20.0] {
            x.rect(px + q, 4.0, 4.0, 56.0, 0xA9743F);
            x.rect(px + q, 4.0, 1.0, 56.0, 0xD8A668);
        }
        x.rect(px - 26.0, 2.0, 52.0, 4.0, 0x8A5A34);
        for i in 0..9 {
            x.rect(px - 26.0 + i as f64 * 6.0, 0.0, 4.0, 2.0, 0xE8503C);
        }
        let swing = jolt(t, BELL, 5.0, 0.8) * ((t - BELL) * 11.0).sin();
        for j in 0..11 {
            let m = j as f64;
            let (w, bx) = (if j < 2 { 2.0 } else { 3.0 + m * 0.65 }, px + swing * m / 11.0);
            x.rect(bx - w, 6.0 + m, 2.0 * w, 1.0, if j > 8 { 0xB07F1C } else { GOLD });
            x.rect(bx - w, 6.0 + m, 2.0, 1.0, PALE_GOLD);
        }
        x.rect(px - 1.0 + swing * 1.2, 17.0, 3.0, 2.0, 0x6E4A2A);
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, s, (cx, cy)) = (n.t, far(n.t), mid[0]);
        x.with(|x| {
            x.shift(0.0, 6.0);
            // (when it waits, the clouds go on)
            hills(x, s, (n.c - t) * 3.0);
            ground(x, [BRICK, 0x8A4A2A, GRASS], s);
            for (a, h, c) in [(38.0, 9.0, 0xE8503C), (84.0, 14.0, 0x7A4FC8), (120.0, 8.0, 0xF0A83A), (158.0, 12.0, 0xE8503C)] {
                if a - s > -20.0 && a - s < 100.0 {
                    flower(x, a - s, h, c);
                }
            }
        });
        for (i, a) in crates() {
            let (u, px) = (t - a, AT + far(a) - s);
            if px > -24.0 && px < 104.0 {
                bricks(x, px - 12.0, 12.0, BRICK);
                bricks(x, px + 12.0, 12.0, BRICK);
                crate_box(x, px, 12.0 - 3.0 * bump(t, a, a + 0.2), t >= a, n.c);
            }
            if u > 0.0 && u < 0.7 {
                let y = 6.0 - 7.7 * (u / 0.7 * PI).sin();
                if i < 2 { spin(f, px, y, t, i as f64) } else { gem(f, px, y, 5.0, 0x7FD4FF, t) }
            }
            f.burst(t, a + 0.05, (px, 6.0), 10, 40.0, &[PURE, GOLD], 0.4, 30.0, i as f64 * 9.0);
            if u > 0.5 && u < 1.1 {
                f.words(if i < 2 { "+1" } else { "+10" }, px, 6.0 - (u - 0.5) * 8.0, 1.0, PURE, Some(INK), flat);
            }
        }
        for (i, a) in BUGS.into_iter().enumerate() {
            let px = AT + far(a) - s + (a - t).max(0.0) * 9.0;
            if px > -16.0 && px < 96.0 && t < a + 0.6 {
                walker(x, px, 68.0, [0x8A4FC8, 0xC2523C][i], n.c, 1.0, t >= a);
            }
            f.burst(t, a, (px, 64.0), 8, 40.0, &[PURE, 0xFFE08A], 0.3, 0.0, i as f64 * 7.0);
        }
        // the bell tower comes in from the right
        if TOWER - s < 110.0 {
            tower(x, TOWER - s, t);
        }
        if t > 7.05 && t < BELL {
            f.words("!", cx + 17.0, cy - 20.0, 1.0, PURE, Some(INK), flat);
        }
        let doing = if high(t) > 1.0 || (t > 7.6 && t < 8.3) { Doing::Jumps } else if t > 0.8 && t < 6.35 { Doing::Runs } else { Doing::Stands };
        hero(x, f, (cx, cy), 0.8, [0x2E8F6B, 0xC98A3A, GRASS], n.c, doing);
        if t > BELL {
            party(f, t);
        }
        if t > 10.75 {
            f.words("LEVEL CLEAR", 40.0, 58.0, 1.0, CREAM, Some(INK), drop_in(t, 10.75, 3.0));
            if t > 11.1 {
                f.words(n.new(), 40.0, 66.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
    /// The bell's rings, fireworks and paper.
    fn party(f: &mut Px, t: f64) {
        for q in 0..3 {
            let rad = (t - BELL) * 60.0 - q as f64 * 12.0;
            if rad > 0.0 && rad < 70.0 {
                f.ring_by(40.0, 13.0, (rad, rad * 0.8), PALE_GOLD, 1.0);
            }
        }
        for (i, (at, c)) in [((14.0, 16.0), 0xFF6B5E), ((66.0, 20.0), 0x4FC3F7), ((24.0, 30.0), 0xFFD94A), ((58.0, 12.0), LILAC)].into_iter().enumerate() {
            f.burst(t, 8.6 + i as f64 * 0.33, at, 26, 60.0, &[c, PURE], 0.9, 36.0, i as f64 * 29.0);
        }
        for i in 0..30 {
            let m = i as f64;
            if t - BELL > rnd(m) * 0.8 {
                f.rect(rnd(m + 3.0) * 80.0 + 3.0 * (t * 3.0 + m).sin(), ((t - BELL) * 0.45 + rnd(m)) % 1.0 * 80.0, 2.0, 1.0, [0xFF6B5E, 0x4FC3F7, 0xFFD94A, GRASS][i % 4]);
            }
        }
    }
    const LILAC: C = 0xC79BFF;
}

// ------------------------------------------------------------- the big bug on the roof ---

mod roof {
    use super::*;
    const FULL: f64 = 7.2;
    /// they all jump
    const ALL: f64 = 8.35;
    const END: f64 = 12.3;
    const Q: [f64; 4] = [2.6, 4.1, 5.6, FULL];
    /// each one's clothes: the body's colour, the cap's and the leaf's
    const WHO: [[C; 3]; 8] = [
        [0x2E8F6B, 0xC98A3A, GRASS],
        [0x5B6FC8, 0x8A7FD0, 0xC79BFF],
        [0xC2783A, 0xE0A848, 0xFF9E5E],
        [0x3A6CB5, 0xA8643E, 0x7FD4FF],
        [0xC25A8E, 0xE88AB8, 0xFFE14A],
        [0x8E3A34, 0x5E5058, 0xFF7A4A],
        [0x1F7F8E, 0xD8785A, 0x8AF0C8],
        [0x7A5AB0, 0xC8B070, PALE_GOLD],
    ];
    /// each one's world (hills, a cave, a desert, snow, sweets, a volcano, under the sea, the moon): its sky, its ground and its bricks
    const SKY: [[C; 3]; 8] = [
        [0x58A8F0, 0xA6D8FA, 0xE6F6FE],
        [0x1E1A3C, 0x33285C, 0x54407E],
        [0xF08A5A, 0xF8B070, 0xFFE0A0],
        [0x8AB8E8, 0xBCD8F4, 0xF0F8FF],
        [0xF48AC0, 0xFFC0DC, 0xFFF0D8],
        [0x2A1018, 0x6A2024, 0xE0602E],
        [0x0E4A78, 0x1E86A0, 0x7ADCC8],
        [0x10142E, 0x28305E, 0x5A64A0],
    ];
    const LAND: [[C; 3]; 8] = [
        [BRICK, 0x8A4A2A, GRASS],
        [0x4A3E78, 0x372C5E, 0x7A6AC0],
        [0xD89A50, 0xB0743A, 0xF0C878],
        [0x8AB0D8, 0x6A90BC, 0xF4FBFF],
        [0xE88AB4, 0xC86A98, 0xFFF0F6],
        [0x4A2A30, 0x341C22, 0xF0782E],
        [0xC8B080, 0xA89060, 0xF2E2B0],
        [0x7A80A0, 0x5E6486, 0xD0D6EC],
    ];
    const WALL: [C; 8] = [BRICK, 0x5E4E98, 0xC98A48, 0x6A94C4, 0xD87AA8, 0x7A3A38, 0x2E8A8A, 0x4E5A88];
    /// One for each number from two to eight: they shake at other times.
    pub static FILMS: [Film; 7] = [film::<2>(), film::<3>(), film::<4>(), film::<5>(), film::<6>(), film::<7>(), film::<8>()];
    const fn film<const N: usize>() -> Film {
        Film { end: END, shake: shake::<N>, eyes, paint, over: None }
    }
    pub const SCENE: Scene = Scene {
        name: "Block Jump", cells: row, few: 2, many: 8, best: 4, len: 13.0, win: 11.15,
        // (the bug is nearly there, and nobody has jumped yet: with six or more they jump so soon that it's only just before that)
        gates: |n| gates(&times(n), if n > 5 { LEAD } else { 0.37 }), rest: (FULL - LEAD) as f32, bar: (0.2, 7.45),
        label: "BUMPED", lab: 0xFFD94A, col: |_, _| 0xF0A83A, num: WHITE,
        script: |t, n| quarters(t as f64, &times(n)) as f32,
        view: |t, n| if n == 2 { to_and_fro(t as f64, &Q) as f32 } else { along(t, n, 1.0, 6.33) },
        draw: |p, a| show(p, a, a.who.len(), &FILMS[a.who.len() - 2]), sound,
    };
    /// It can wait this long before a bump: whoever gives it jumps 0.27 before.
    const LEAD: f64 = 0.3;
    /// When the bug gets its bumps: one from everyone, or two each when there are only two of them.
    fn times(n: usize) -> Vec<f64> {
        turns(&Q, if n == 2 { 4 } else { n })
    }
    /// One bump: when, whose, and what comes of it.
    struct Hit {
        at: f64,
        who: usize,
        /// where the bug is then
        x: f64,
        /// how far that throws it, how long it slides, and when it walks again; quicker and further when the next is close
        thrown: f64,
        slides: f64,
        walks: f64,
        /// by when the coin, the sparks and the dust are gone and it's back on its feet: it may have to wait there
        calm: f64,
    }
    impl Hit {
        /// How long it's in the air.
        fn flies(&self) -> f64 {
            self.slides.min(self.calm)
        }
    }
    fn hits(n: usize) -> Vec<Hit> {
        let q = times(n);
        let x = |i: usize| (i % n * 80) as f64 + 34.0;
        q.iter().enumerate().map(|(i, at)| {
            let (gap, thrown) = match q.get(i + 1) {
                Some(next) => (next - at, (x(i + 1) - x(i)).signum() * mix(36.0, 60.0, cl((1.4 - next + at) / 0.7))),
                None => (9.0, 0.0),
            };
            Hit { at: *at, who: i % n, x: x(i), thrown, slides: (gap * 0.64).min(0.55), walks: (gap * 0.7).min(0.7), calm: gap - LEAD - 0.01 }
        }).collect()
    }
    fn high(t: f64, l: &[Hit], who: usize) -> f64 {
        let own = l.iter().filter(|h| h.who == who).map(|h| 14.0 * hop(t, h.at, 0.27)).fold(0.0, f64::max);
        own.max(if t > 8.0 && t < 8.8 { 17.0 * hop(t, ALL, 0.3) } else { 0.0 }).max(5.0 * hop(t, 7.72, 0.14))
    }
    /// The bug strolls along the blocks, and gets knocked on into the next window at every bump; the last one knocks it back,
    /// and it walks to the middle. With two of them it goes to and fro.
    fn bug_x(t: f64, l: &[Hit], half: f64) -> f64 {
        if t < l[0].at {
            return mix(-26.0, l[0].x, cl((t - 0.8) / (l[0].at - 0.8)));
        }
        for (h, next) in l.iter().zip(&l[1..]) {
            if t < h.at + h.slides {
                return mix(h.x, h.x + h.thrown, ease((t - h.at) / h.slides));
            }
            if t < next.at {
                return mix(h.x + h.thrown, next.x, cl((t - h.at - h.walks) / (next.at - h.at - h.walks)));
            }
        }
        let last = l[l.len() - 1].x;
        let back = (last - 42.0).min(half + 72.0);
        if t < FULL + 0.55 {
            mix(last, back, ease((t - FULL) / 0.55))
        } else if t < ALL {
            mix(back, half, cl((t - FULL - 0.6) / 0.5))
        } else {
            half + (t - ALL) * 26.0
        }
    }
    fn bug_y(t: f64, l: &[Hit]) -> f64 {
        if t > ALL {
            return 95.0 * (t - ALL).powi(2) - 150.0 * (t - ALL);
        }
        -l.iter().map(|h| 11.0 * hop(t, h.at + h.flies() / 2.0 + 0.005, h.flies() / 2.0 - 0.005)).fold(0.0, f64::max)
    }
    fn knocked(t: f64, l: &[Hit]) -> bool {
        l.iter().any(|h| t > h.at && t < h.at + (h.slides + 0.05).min(h.calm))
    }
    fn shake<const N: usize>(t: f64) -> f64 {
        // (with six or more it lands just where they may have to wait, and it mustn't go on shaking there)
        let lands = if N > 5 { 0.0 } else { 1.0 };
        hits(N).iter().map(|h| jolt(t, h.at, 1.2, 8.0) + jolt(t, h.at + h.flies(), if h.at < FULL { lands } else { 1.0 }, 10.0)).sum::<f64>() + jolt(t, ALL, 3.0, 4.0)
    }
    fn sound(b: &mut Beat, n: usize) {
        let (mut s, l) = (vec![], hits(n));
        // (more of them, closer together: each a little quieter)
        let loud = if n > 4 { 0.85 } else { 1.0 };
        music(&mut s, 46, [220.0, 0.0, 262.0, 220.0, 0.0, 175.0, 196.0, 220.0, 233.0, 0.0, 294.0, 233.0, 0.0, 196.0, 220.0, 233.0], 1.5, 0.075, [110.0, 165.0, 110.0, 165.0, 117.0, 175.0, 117.0, 175.0]);
        // its feet
        let mut a = 1.0;
        while a < 7.0 {
            if !l.iter().any(|h| a > h.at - 0.05 && a < h.at + 0.7) {
                s.push((a * 1000.0, 95.0, 55.0, 110.0, 0.2, Sine));
            }
            a += 0.36;
        }
        for (i, h) in l.iter().enumerate() {
            let (i, k, lands) = (i as f64, h.at * 1000.0, (h.at + h.flies()) * 1000.0);
            s.extend([(k - 270.0, 260.0 + i * 30.0, 620.0 + i * 40.0, 190.0, 0.13 * loud, Square), (k, 170.0, 110.0, 90.0, 0.24 * loud, Square), (k, 700.0, 1500.0, 200.0, 0.12 * loud, Sine), (lands, 120.0, 45.0, 200.0, 0.3 * loud, Sine), (lands, 300.0, 80.0, 140.0, 0.2 * loud, Hiss)]);
            s.extend(coin(h.at + 0.05, 0.12 * loud));
        }
        let l = ALL * 1000.0;
        s.extend([(7600.0, 300.0, 520.0, 120.0, 0.1, Square), (8050.0, 260.0, 900.0, 280.0, 0.18, Square), (l, 900.0, 70.0, 500.0, 0.42, Hiss), (l, 150.0, 40.0, 450.0, 0.36, Sine), (l + 60.0, 400.0, 2600.0, 900.0, 0.14, Sine)]);
        for i in 0..10 {
            s.extend(coin(8.6 + i as f64 * 0.12, 0.09));
        }
        s.push((9550.0, 2600.0, 2600.0, 300.0, 0.12, Sine));
        s.extend(tune(10.15, &[392.0, 494.0, 587.0, 523.0, 784.0], 0.12, 105.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let (on, l, half) = (on(t, END), hits(n.many), n.w / 2.0);
        // (what they do one after another at the end takes no longer with eight than with four)
        let quick = (3.0 / (n.many as f64 - 1.0)).min(1.0);
        (0..n.many).map(|i| {
            let (mut e, c) = (EYES, i as f64);
            e.size = small(t, END, 0.31);
            e.y = on * (62.0 - high(t, &l, i) * SQ) + idle(n, i);
            if t > 0.9 && t < 9.4 {
                // they watch the bug
                let d = if t < ALL { bug_x(t, &l, half) } else { half } - (c * 80.0 + 40.0);
                let k = on * keys(t, &[(0.9, 0.0), (1.2, 1.0), (9.1, 1.0), (9.4, 0.0)]);
                e.x += k * (d * 0.11).clamp(-11.0, 11.0);
                e.y -= k * (8.0 - d.abs() * 0.05).max(2.0);
            }
            for a in l.iter().filter(|h| h.who == i).map(|h| h.at).chain([ALL]) {
                if t > a - 0.02 && t < a + 0.13 {
                    e.open *= 0.35;
                }
            }
            e.blink(t, 1.6 + c * 0.23 * quick);
            e.blink(t, 9.55 + c * 0.1 * quick);
            for h in l.iter().filter(|h| h.who == i) {
                e.joyful(t, h.at + 0.42, h.at + 0.8, 0.0);
            }
            e.joyful(t, 11.15 + c * 0.07 * quick, END - 0.3, 9.0);
            e
        }).collect()
    }
    fn cactus(x: &mut Px, px: f64, y: f64, h: f64, c: C) {
        let d = dark(c, 0.35);
        for (a, up, w, tall, c) in [(-2.0, h, 5.0, h, c), (1.0, h, 2.0, h, d), (-1.0, h + 1.0, 3.0, 1.0, c), (-7.0, h * 0.55, 5.0, 3.0, c), (-7.0, h * 0.8, 3.0, h * 0.27, c), (3.0, h * 0.4, 5.0, 3.0, d), (6.0, h * 0.66, 3.0, h * 0.28, d)] {
            x.rect(px + a, y - up, w, tall, c);
        }
    }
    /// What there is in window `i`'s world that doesn't move.
    fn world(x: &mut Px, i: usize) {
        let [a, b, c] = SKY[i];
        x.bands(80.0, -6.0, 62.0, &[a, blend(a, b, 0.5), b, blend(b, c, 0.5), c]);
        match i {
            0 => {
                x.oval(14.0, 64.0, 17.0, 20.0, 0x5CC07A);
                x.oval(58.0, 64.0, 17.0, 20.0, 0x5CC07A);
                flower(x, 68.0, 8.0, 0xE8503C);
            }
            1 => {
                for i in 0..9 {
                    let (m, mut j) = (i as f64, 0.0);
                    while j < 6.0 + rnd(m) * 10.0 {
                        x.rect(m * 10.0 + 2.0 + j * 0.2, 62.0 - j, 5.0 - j * 0.3, 1.0, 0x2A2150);
                        j += 1.0;
                    }
                }
            }
            2 => {
                x.disc(58.0, 34.0, 8.0, 0xFFF1C8);
                for px in 0..80 {
                    let h = 6.0 * (px as f64 / 14.0).sin() + 12.0;
                    x.rect(px as f64, 62.0 - h, 1.0, h, 0xE8A868);
                }
                cactus(x, 12.0, 62.0, 14.0, 0x4E9E5A);
            }
            3 => {
                for px in [16.0, 62.0] {
                    for j in 0..22 {
                        let m = j as f64;
                        x.rect(px - m * 0.45, 40.0 + m, m * 0.9 + 1.0, 1.0, if j % 7 < 2 { PURE } else { 0x4E8E7E });
                    }
                }
            }
            4 => {
                // lollies
                for (px, h, rad, c) in [(14.0, 24.0, 8.0, 0x8A5AD8), (64.0, 16.0, 7.0, 0x40C8C0)] {
                    x.rect(px - 1.0, 62.0 - h, 2.0, h, PURE);
                    x.disc(px, 62.0 - h, rad, c);
                    x.ring(px, 62.0 - h, rad * 0.6, PURE);
                    x.disc(px, 62.0 - h, 1.5, PURE);
                }
            }
            5 => {
                for j in 0..26 {
                    let m = j as f64;
                    x.rect(51.0 - m * 0.7, 36.0 + m, 10.0 + m * 1.4, 1.0, if j % 6 == 5 { 0x3A161C } else { 0x4E2026 });
                }
                x.rect(51.0, 36.0, 10.0, 2.0, 0xFFC65C);
                for j in 0..16 {
                    let m = j as f64;
                    x.rect(55.0 + 2.0 * (m * 0.7).sin(), 38.0 + m, 2.0, 1.0, if j % 3 != 0 { 0xF0782E } else { 0xFFC65C });
                }
            }
            6 => {
                for i in 0..5 {
                    x.line_by(58.0, 62.0, 50.0 + i as f64 * 4.0, 50.0 - (i % 2) as f64 * 4.0, 0xFF7A6E, 2.0);
                }
            }
            _ => {
                for i in 0..20 {
                    x.dot(rnd(i as f64 + 2.0) * 80.0, rnd(i as f64 + 50.0) * 46.0 - 4.0, if i % 4 != 0 { 0xAEB8E8 } else { PURE });
                }
                x.disc(62.0, 32.0, 9.0, 0xF0D8A8);
                x.line_by(48.0, 36.0, 76.0, 28.0, 0xC79BFF, 2.0);
                for px in [12.0, 30.0] {
                    x.oval(px, 63.0, 7.0, 4.0, 0x9AA0C0);
                }
                x.rect(12.0, 40.0, 1.0, 22.0, 0xC9CEDB);
                x.rect(13.0, 40.0, 10.0, 6.0, 0x40D6BF);
            }
        }
        ground(x, LAND[i], 0.0);
    }
    /// And what does.
    fn stirs(x: &mut Px, i: usize, c: f64) {
        match i {
            1 => {
                for (px, h) in [(12.0, 10.0), (66.0, 14.0)] {
                    gem(x, px, 60.0 - h * 0.5, 5.0, 0x7FD4FF, c);
                    gem(x, px + 6.0, 59.0, 3.0, 0xC79BFF, c);
                }
            }
            3 => {
                for i in 0..16 {
                    let m = i as f64;
                    x.dot(rnd(m + 4.0) * 80.0 + 3.0 * (c + m).sin(), (c * 0.2 + rnd(m)) % 1.0 * 62.0, PURE);
                }
            }
            5 => {
                for i in 0..10 {
                    let m = i as f64;
                    let u = (c * 0.35 + rnd(m)) % 1.0;
                    x.dot(56.0 + (rnd(m + 4.0) - 0.5) * 50.0 * u, 36.0 - u * 30.0 + u * u * 16.0, 0xFFB05C);
                }
            }
            6 => {
                for (px, h, c1) in [(10.0, 18, 0x2EA878), (18.0, 12, 0x3EC890), (70.0, 20, 0x2EA878)] {
                    for j in 0..h {
                        let m = j as f64;
                        x.rect(px + 2.0 * (m * 0.4 + c * 2.0).sin(), 61.0 - m, 3.0, 1.0, c1);
                    }
                }
                for i in 0..9 {
                    let m = i as f64;
                    x.ring(rnd(m + 7.0) * 80.0, 60.0 - (c * 0.22 + rnd(m)) % 1.0 * 60.0, 1.5, 0xD8FFF4);
                }
            }
            _ => {}
        }
    }
    /// The big bug, crown and all, with its feet at nought.
    fn bug(f: &mut Px, x: f64, y: f64, step: f64, hurt: bool) {
        const SHELL: C = 0x5E2A3E;
        for q in [-1.0, 1.0] {
            f.rect(x + q * 7.0 - 3.0, y - 3.0 + (step * q * 2.0).min(0.0), 7.0, 3.0, 0x2A1A20);
        }
        f.oval(x, y - 10.0, 14.0, 10.0, SHELL);
        f.oval(x, y - 11.0, 13.0, 9.0, 0xB8405A);
        for (a, b) in [(-7.0, -14.0), (6.0, -15.0), (-2.0, -17.0), (9.0, -9.0), (-10.0, -9.0)] {
            f.disc(x + a, y + b, 1.8, 0xF0A83A);
        }
        f.rect(x - 13.0, y - 6.0, 26.0, 2.0, SHELL);
        for q in [-1.0, 1.0] {
            f.disc(x + q * 5.0, y - 10.0, 3.2, PURE);
            f.disc(x + q * 5.0 + if hurt { 0.0 } else { 1.0 }, y - 9.5, if hurt { 1.0 } else { 1.6 }, 0x1A1016);
            if !hurt {
                f.line_by(x + q * 8.0, y - 14.0, x + q * 2.0, y - 12.0, 0x2A0E1A, 2.0);
            }
            f.line_by(x + q * 5.0, y - 19.0, x + q * 8.0, y - 24.0, SHELL, 2.0);
        }
        for i in 0..5 {
            let up = if i % 2 != 0 { 0.0 } else { 2.0 };
            f.rect(x - 6.0 + i as f64 * 3.0, y - 27.0 - up, 3.0, 4.0 + up, GOLD);
        }
        f.rect(x - 6.0, y - 23.0, 15.0, 2.0, 0xB07F1C);
        if hurt {
            f.disc(x, y - 4.0, 2.0, 0x1A1016);
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, l, half) = (n.t, hits(n.many), n.w / 2.0);
        // little worlds side by side
        for i in 0..n.many {
            let left = i as f64 * 80.0;
            x.stamp(&pic(&format!("jump-world{i}"), 80, 80, (0.0, 6.0), |x| world(x, i)), left, 6.0);
            x.with(|x| {
                // (not over the ground)
                x.only(left, 0.0, 80.0, 68.0);
                x.shift(left, 6.0);
                stirs(x, i, n.c);
            });
        }
        // the row of blocks, all the way across; whoever jumps knocks their own
        for i in 0..(n.w / 12.0).ceil() as i32 {
            let px = 4.0 + i as f64 * 12.0;
            let c = ((px / 80.0) as usize).min(n.many - 1);
            let near = (px - (c as f64 * 80.0 + 40.0)).abs();
            let k = if near < 14.0 { 1.0 } else if near < 26.0 { 0.4 } else { 0.0 };
            let (mut y, mut used) = (21.0 - 8.0 * (1.0 - near / 60.0).max(0.0) * bump(t, ALL, ALL + 0.28), t < ALL);
            for h in l.iter().filter(|h| h.who == c) {
                y -= 5.0 * k * bump(t, h.at, h.at + 0.22);
                used &= t >= h.at;
            }
            if near < 5.0 {
                crate_box(x, px, y, used, n.c);
            } else {
                bricks(x, px, y, WALL[c]);
            }
        }
        let (px, y) = (bug_x(t, &l, half), 15.0 + bug_y(t, &l));
        if y > -40.0 && px > -30.0 && t < 9.3 {
            let (off, hurt) = (t >= ALL, knocked(t, &l));
            f.with(|f| {
                f.shift(px, y);
                f.scale(0.72, 0.72);
                f.shift(-px, -y);
                if off {
                    f.shift(px, y - 9.0);
                    f.turn((t - ALL) * 9.0);
                    f.shift(-px, 9.0 - y);
                }
                bug(f, px, y, if off || hurt { 0.0 } else { (n.c * 9.0).sin() }, off || hurt);
            });
        }
        // all that's left of it is a twinkle
        if t > 9.5 && t < 9.9 {
            f.spark(half + 36.0, 8.0, r(7.0 * (1.0 - (t - 9.5) / 0.4)), PURE);
        }
        for h in &l {
            let (c, u) = (h.who as f64, (t - h.at) / h.calm.min(0.7));
            let mx = c * 80.0 + 40.0;
            if u > 0.0 && u < 1.0 {
                spin(f, mx + if h.who % 2 != 0 { -13.0 } else { 13.0 }, 13.0 - 16.0 * (u * PI).sin(), t, c);
            }
            f.burst(t, h.at, (mx, 28.0), 12, 44.0, &[PURE, GOLD], h.calm.min(0.4), 60.0, c * 13.0);
        }
        if t > ALL {
            f.burst(t, ALL, (half, 18.0), 46, 130.0, &[PURE, GOLD, 0xFF6B5E, 0x4FC3F7], 0.8, 40.0, 70.0);
            for i in 0..11 * n.many {
                let m = i as f64;
                let u = t - ALL - 0.1 - rnd(m) * 1.2;
                if u > 0.0 && u < 1.3 {
                    let y = 4.0 + 80.0 * u * u;
                    spin(f, rnd(m + 5.0) * n.w, if y > 64.0 { 64.0 - 14.0 * ((u - 0.82) * 7.0).sin().abs() * (1.3 - u) } else { y }, t, m);
                }
            }
        }
        for (i, at) in mid.iter().enumerate() {
            let air = high(t, &l, i) > 1.0;
            hero(x, f, *at, 0.68, WHO[i], n.c, if air { Doing::Jumps } else { Doing::Stands });
            if !air {
                // (a puff goes on for 1.3 times as long as it says)
                for (a, long) in l.iter().filter(|h| h.who == i).map(|h| (h.at + 0.27, ((h.calm - 0.27) / 1.3).min(0.4))).chain([(ALL + 0.3, 0.4)]) {
                    f.steam(t, a, (at.0, 67.0), (12.0, -3.0), long, 5, [PURE, 0xD8D0C0], i as f64);
                }
            }
        }
        if t > 11.1 {
            f.words("EVERYBODY JUMPED", half, 2.0, 2.0, CREAM, Some(0x2A1E48), drop_in(t, 11.1, 5.0));
            if t > 11.65 {
                f.words(n.new(), half, 68.0, 2.0, PURE, Some(0x2A1E48), flat);
            }
        }
    }
}
pub const SOLO: Scene = level::SCENE;
pub const GROUP: Scene = roof::SCENE;

#[cfg(test)]
#[test]
fn theme_blocks() {
    super::tests::same_as_film("blocks", &level::FILM, &roof::FILMS[2]);
    super::tests::sounds_like_film("blocks", [&SOLO, &GROUP]);
}
