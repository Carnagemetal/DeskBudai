//! Crystals, Wandering: the map from above, as in an old role-playing game. One Companion walks from the village to the crystal
//! at the shrine; or the party gathers, one more at every step, and an airship takes them all home.

use super::kit::*;
use super::gear::{blue_box, gem, walker, wizard};
use super::super::pen::{C, GOLD, Pen, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, row};
use super::{EYES, Film, Notes, Now, Pair, put, show, there, tune};
use std::rc::Rc;
use std::sync::LazyLock;

/// How many squares a tile of the map is.
const T: f64 = 12.0;
const GRASS: [C; 3] = [0x6CBF5A, 0x5FB04E, 0x86D470];
const SAND: [C; 3] = [0xE0C088, 0xC9A468, 0xF0D8A4];
const FOAM: C = 0xD6ECFF;
const WOOD: C = 0x7A5230;
const PLANK: C = 0xD8A668;
const STRAW: C = 0xE8E2D0;
const NIGHT: C = 0x10142E;
const PLUM: C = 0x2A2450;
const CREAM: C = 0xFFF1B8;
const LILAC: C = 0xD6B8FF;
const ICE: C = 0x7FD4FF;
const SHADE: C = 0x14281E;

/// Another picture, `k` of its size, with its square `at` here. Every square of it stays one colour.
pub fn shrunk(x: &mut Px, from: &Px, (cx, cy): (f64, f64), at: (f64, f64), k: f64) {
    x.with(|x| {
        x.shift(r(cx - at.0 * k), r(cy - at.1 * k));
        x.scale(r(from.w as f64 * k) / from.w as f64, r(from.h as f64 * k) / from.h as f64);
        x.show(from, 0.0, 0.0);
    });
}
/// How full the bar is when it's only being shown: a quarter more at each of these times, `long` in coming.
pub fn filling(t: f64, q: &[f64], long: f64) -> f64 {
    q.iter().map(|a| ease((t - a + long) / long)).sum::<f64>() / q.len() as f64
}
/// -1, 0 or 1.
fn sign(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x.signum() }
}
/// What's said, in a blue box, a letter at a time.
fn say(f: &mut Px, t: f64, (a, b): (f64, f64), wide: f64, s: &str, (x, y): (f64, f64)) {
    if t < a || t > b {
        return;
    }
    let k = ((t - a) / 0.12).min(1.0);
    blue_box(f, x, y, wide, (12.0 * k).max(3.0));
    let said: String = s.chars().take(((t - a - 0.1) * 70.0).max(0.0) as usize).collect();
    if k >= 1.0 && !said.is_empty() {
        f.words(&said, x + 4.5 + said.len() as f64 * 2.0, y + 4.0, 1.0, WHITE, None, flat);
    }
}
/// Clouds that let every other square through.
fn cloud(f: &mut Px, x: f64, y: f64, a: f64) {
    for (dx, dy, rad) in [(0.0, 0.0, 5.0f64), (8.0, -2.0, 7.0), (17.0, 0.0, 5.0)] {
        let mut j = -rad;
        while j <= rad {
            let mut i = -rad * 1.4;
            while i <= rad * 1.4 {
                let (px, py) = (r(x + dx + i), r(y + dy + j));
                if i * i / 1.96 + j * j < rad * rad && (px + py) % 2.0 == 0.0 {
                    f.rect_a(px, py, 1.0, 1.0, PURE, a);
                }
                i += 1.0;
            }
            j += 1.0;
        }
    }
}
fn shadow(x: &mut Px, px: f64, y: f64, (rx, ry): (f64, f64), a: f64) {
    x.with(|x| {
        x.alpha(a);
        x.oval(px, y, rx, ry, SHADE);
    });
}

// ---- the tiles: (`x`, `y`) is the corner, (`i`, `j`) which one it is

fn grass(p: &mut Px, x: f64, y: f64, i: i32, j: i32) {
    p.rect(x, y, T, T, GRASS[0]);
    for q in 0..4 {
        p.rect(x + rnd((i * 7 + j * 31 + q) as f64) * 10.0, y + rnd((i * 13 + j * 17 + q + 40) as f64) * 10.0, 2.0, 1.0, if q % 2 == 1 { GRASS[1] } else { GRASS[2] });
    }
}
fn path(p: &mut Px, x: f64, y: f64, i: i32, j: i32, is: impl Fn(i32, i32) -> bool) {
    p.rect(x, y, T, T, SAND[0]);
    for q in 0..4 {
        p.rect(x + rnd((i * 5 + j * 29 + q) as f64) * 10.0, y + rnd((i * 11 + j * 19 + q) as f64) * 10.0, 2.0, 1.0, if q % 2 == 1 { SAND[1] } else { SAND[2] });
    }
    // (grass along its edges)
    if !is(i, j - 1) {
        p.rect(x, y, T, 2.0, GRASS[1]);
        for q in 0..4 {
            p.rect(x + q as f64 * 3.0, y + 2.0, 2.0, 1.0, GRASS[1]);
        }
    }
    if !is(i, j + 1) {
        p.rect(x, y + T - 1.0, T, 1.0, GRASS[1]);
    }
    if !is(i - 1, j) {
        p.rect(x, y, 1.0, T, GRASS[1]);
    }
    if !is(i + 1, j) {
        p.rect(x + T - 1.0, y, 1.0, T, GRASS[1]);
    }
}
/// `step`: which of its two pictures this is.
fn water(p: &mut Px, x: f64, y: f64, (i, j): (i32, i32), step: i32, land: impl Fn(i32, i32) -> bool) {
    p.rect(x, y, T, T, 0x3F86D8);
    for q in 0..3 {
        p.rect(x + (rnd((i * 3 + j * 7 + q) as f64) * 9.0 + step as f64 * 2.0) % 9.0, y + 2.0 + q as f64 * 4.0, 4.0, 1.0, if q % 2 == 1 { 0x6FB0F0 } else { 0x5A9CE6 });
    }
    if land(i, j - 1) {
        p.rect(x, y, T, 3.0, 0xA9824E);
        p.rect(x, y + 3.0, T, 1.0, FOAM);
    }
    if land(i - 1, j) {
        p.rect(x, y, 1.0, T, FOAM);
    }
    if land(i + 1, j) {
        p.rect(x + T - 1.0, y, 1.0, T, FOAM);
    }
}
fn tree(p: &mut Px, x: f64, y: f64) {
    p.oval(x + 6.0, y + 11.0, 5.0, 1.5, 0x4A8E40);
    p.rect(x + 5.0, y + 7.0, 3.0, 5.0, WOOD);
    p.disc(x + 6.0, y + 3.0, 6.0, 0x1F6E42);
    p.oval(x + 5.0, y + 1.5, 4.6, 4.4, 0x2F9254);
    p.oval(x + 4.0, y, 2.0, 1.6, 0x5CBF72);
}
fn mountain(p: &mut Px, x: f64, y: f64, i: i32, j: i32) {
    grass(p, x, y, i, j);
    for q in 0..14 {
        let (w, y) = (q as f64 * 0.5, y - 2.0 + q as f64);
        p.rect(x + 6.0 - w, y, w, 1.0, 0xC9A88A);
        p.rect(x + 6.0, y, w, 1.0, 0x7E5F54);
        if q < 4 {
            p.rect(x + 6.0 - w, y, 2.0 * w, 1.0, PURE);
        }
    }
}
fn bridge(p: &mut Px, x: f64, y: f64) {
    p.rect(x, y + 1.0, T, T - 2.0, 0xA9743F);
    for q in 0..4 {
        p.rect(x + q as f64 * 3.0, y + 1.0, 1.0, T - 2.0, WOOD);
    }
    p.rect(x, y, T, 2.0, PLANK);
    p.rect(x, y + T - 2.0, T, 2.0, PLANK);
    p.rect(x, y + T, T, 1.0, 0x2A5A9C);
}
fn house(p: &mut Px, x: f64, y: f64, c: C) {
    p.rect(x + 1.0, y + 9.0, 22.0, 13.0, 0xF1E2C4);
    p.rect(x + 1.0, y + 21.0, 22.0, 1.0, 0xA98A62);
    for j in 0..11 {
        let (n, cut) = (j as f64, (4 - j).max(0) as f64);
        p.rect(x - 1.0 + cut, y + n, 26.0 - 2.0 * cut, 1.0, if j % 3 == 2 { dark(c, 0.3) } else { c });
    }
    p.rect(x - 1.0, y + 10.0, 26.0, 1.0, dark(c, 0.5));
    p.rect(x + 9.0, y + 14.0, 6.0, 8.0, 0x6E4A2A);
    p.dot(x + 13.0, y + 18.0, GOLD);
    for q in [3.0, 17.0] {
        p.rect(x + q, y + 14.0, 4.0, 4.0, 0x7FC4E8);
    }
}
fn castle(p: &mut Px, x: f64, y: f64) {
    for (a, w, h, o) in [(0.0, 8, 24, 0.0), (24.0, 8, 24, 0.0), (7.0, 18, 18, 8.0)] {
        let (x, y, wide, high) = (x + a, y + o, w as f64, h as f64);
        p.rect(x, y, wide, high, 0xC6CDE2);
        p.rect(x, y, 1.0, high, WHITE);
        p.rect(x + wide - 1.0, y, 1.0, high, 0x8A93B4);
        for q in (0..w).step_by(3) {
            p.rect(x + q as f64, y - 2.0, 2.0, 2.0, 0xC6CDE2);
        }
        for j in (4..h).step_by(5) {
            p.rect(x + (j % 2) as f64 * 3.0 + 1.0, y + j as f64, 3.0, 1.0, 0xA4ACC8);
        }
    }
    p.rect(x + 13.0, y + 16.0, 6.0, 10.0, 0x4A3428);
    p.rect(x + 14.0, y + 15.0, 4.0, 1.0, 0x4A3428);
    for a in [4.0, 28.0] {
        p.line(x + a, y - 2.0, x + a, y - 8.0, WOOD);
        p.rect(x + a + 1.0, y - 8.0, 5.0, 3.0, 0xC9566B);
    }
}
fn chest(p: &mut Px, x: f64, y: f64, open: bool) {
    p.rect(x - 5.0, y - 4.0, 10.0, 8.0, 0x8A4E26);
    p.rect(x - 5.0, y - 4.0, 10.0, 1.0, 0xD8964E);
    p.rect(x - 5.0, y - 1.0, 10.0, 1.0, 0x5A3016);
    p.rect(x - 1.0, y - 2.0, 2.0, 3.0, GOLD);
    if open {
        p.rect(x - 5.0, y - 8.0, 10.0, 4.0, 0xB06A34);
        p.rect(x - 4.0, y - 4.0, 8.0, 2.0, 0x2A140A);
    }
}
/// A small mage, `k` of a big one's size; the eyes go over it. `step`: where its legs are, if it walks. `arms`: 1 for up.
fn mage(f: &mut Px, (cx, cy): (f64, f64), k: f64, c: C, step: Option<f64>, arms: f64) {
    let mut own = Px::new(90, 90);
    let s = step.map_or(0.0, f64::sin);
    own.with(|x| {
        x.shift(45.0, 50.0);
        for q in [-1.0, 1.0] {
            x.rect(q * 6.0 - 3.0, 22.0 - 3.0 * (q * s).max(0.0), 7.0, 5.0, 0x5A3A28);
        }
        x.plate(0.0, 0.0, &[(-9.0, 10.0), (9.0, 10.0), (14.0, 16.0), (15.0, 25.0), (-15.0, 25.0), (-14.0, 16.0)], &tones(dark(c, 0.2)));
        for q in [-1.0, 1.0] {
            x.rect(q * 13.0 - 2.0, 13.0 + q * s * 2.0 - arms * 8.0, 5.0, 7.0, c);
        }
        x.rect(-16.0, -8.0, 32.0, 19.0, 0x171326);
        x.rect(-13.0, 11.0, 26.0, 1.0, 0x171326);
        x.stamp(&wizard(c), 0.0, 0.0);
    });
    shrunk(f, &own, (cx, cy - s.abs()), (45.0, 50.0), k);
}

// ---- what's heard

fn steps(s: &mut Notes, a: f64, b: f64) {
    let mut t = a;
    while t < b {
        s.push((t * 1000.0, 170.0, 120.0, 35.0, 0.07, Hiss));
        t += 0.19;
    }
}
/// Walking music.
fn roam(s: &mut Notes, a: f64, many: usize) {
    const HIGH: [f64; 32] = [392.0, 440.0, 523.0, 0.0, 587.0, 523.0, 440.0, 392.0, 330.0, 392.0, 440.0, 0.0, 392.0, 330.0, 294.0, 0.0, 349.0, 392.0, 440.0, 0.0, 523.0, 440.0, 392.0, 349.0, 330.0, 392.0, 523.0, 0.0, 494.0, 440.0, 494.0, 0.0];
    const LOW: [f64; 16] = [131.0, 165.0, 196.0, 165.0, 110.0, 131.0, 165.0, 131.0, 175.0, 220.0, 262.0, 220.0, 147.0, 175.0, 196.0, 175.0];
    for i in 0..many {
        let (at, h, l) = (a * 1000.0 + i as f64 * 165.0, HIGH[i % 32], LOW[i / 2 % 16]);
        if h > 0.0 {
            s.push((at, h, h, 140.0, 0.085, Square));
        }
        if i % 2 == 0 {
            s.push((at, l, l, 280.0, 0.10, Sine));
        }
    }
}
/// Someone talks.
fn chatter(s: &mut Notes, a: f64, many: i32, loud: f64) {
    for i in 0..many {
        s.push((a * 1000.0 + i as f64 * 32.0, 1175.0 + (i % 3) as f64 * 90.0, 1175.0, 16.0, loud, Square));
    }
}

// ----------------------------------------------------------------------------- the wanderer ---

mod one {
    use super::*;
    /// the crystal wakes up
    const LIT: f64 = 8.0;
    const END: f64 = 12.3;
    const Q: [f64; 4] = [2.5, 4.3, 5.9, 7.4];
    /// the map, in tiles
    const NX: i32 = 24;
    const NY: i32 = 17;
    /// Where it walks: (when, which tile). The village, the wood, a bridge, then up to the shrine.
    const WAY: [(f64, i32, i32); 11] = [(0.9, 3, 13), (2.05, 7, 13), (2.95, 7, 13), (3.3, 9, 13), (3.75, 9, 10), (4.05, 11, 10), (4.7, 11, 10), (5.45, 15, 10), (6.2, 15, 10), (6.75, 18, 10), (7.35, 18, 5)];
    pub const FILM: Film = Film { end: END, shake: |t| if t > 5.9 && t < 6.1 { 1.0 } else { jolt(t, LIT, 1.6, 3.0) }, eyes, paint, over: None };
    // (it waits while it's spoken to, in front of the chest, face to face with the bug, and below the sleeping crystal)
    pub const SCENE: Scene = Scene {
        name: "Crystals, Wandering", cells: row, few: 1, many: 1, best: 1, len: 13.0, win: 11.05,
        gates: |_| vec![(25, 2.4), (50, 4.15), (75, 5.46)], rest: 7.38, bar: (0.2, 7.6),
        label: "JOURNEY", lab: 0xFFD94A, col: |_, _| ICE, num: WHITE,
        script: |t, _| filling(t as f64, &Q, 0.9) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        roam(&mut s, 0.7, 41);
        for (a, b) in [(0.95, 2.0), (3.0, 4.0), (4.75, 5.4), (6.25, 7.3)] {
            steps(&mut s, a, b);
        }
        chatter(&mut s, 2.15, 14, 0.07);
        chatter(&mut s, 4.42, 8, 0.07);
        s.extend(tune(2.5, &[659.0, 784.0, 1047.0], 0.12, 70.0, Square));
        s.push((4150.0, 300.0, 160.0, 160.0, 0.16, Hiss));
        s.extend(tune(4.3, &[523.0, 659.0, 784.0, 1047.0, 1319.0], 0.12, 75.0, Square));
        s.extend([(5480.0, 200.0, 900.0, 160.0, 0.16, Square), (5700.0, 600.0, 1700.0, 110.0, 0.2, Hiss), (5820.0, 900.0, 140.0, 180.0, 0.28, Hiss), (5820.0, 300.0, 120.0, 140.0, 0.16, Square)]);
        s.extend(tune(5.92, &[784.0, 988.0, 1175.0], 0.12, 70.0, Square));
        s.extend(tune(7.4, &[523.0, 659.0, 784.0, 1047.0], 0.11, 80.0, Sine));
        let l = LIT * 1000.0;
        s.extend([(l, 400.0, 2400.0, 900.0, 0.16, Sine), (l, 1047.0, 1040.0, 1400.0, 0.16, Sine), (l + 80.0, 1568.0, 1560.0, 1300.0, 0.10, Sine), (l, 90.0, 60.0, 500.0, 0.24, Sine)]);
        s.extend(tune(9.0, &[523.0, 587.0, 659.0, 784.0, 0.0, 659.0, 784.0, 1047.0], 0.12, 130.0, Square));
        put(b, s);
    }
    /// Where it is on the map, which way it faces, and whether it walks.
    fn place(t: f64) -> ((f64, f64), (f64, f64), bool) {
        let at = |k: (f64, i32, i32)| (k.1 as f64 * T + 6.0, k.2 as f64 * T + 6.0);
        if t <= WAY[0].0 {
            return (at(WAY[0]), (0.0, 1.0), false);
        }
        for w in WAY.windows(2).filter(|w| t < w[1].0) {
            let (a, b, u) = (at(w[0]), at(w[1]), (t - w[0].0) / (w[1].0 - w[0].0));
            let go = a != b;
            return ((mix(a.0, b.0, u), mix(a.1, b.1, u)), (sign(b.0 - a.0), if go { sign(b.1 - a.1) } else { 1.0 }), go);
        }
        (at(WAY[WAY.len() - 1]), (0.0, 1.0), false)
    }
    /// The map's corner that's in the window's.
    fn corner(t: f64) -> (f64, f64) {
        let (x, y) = place(t).0;
        ((x - 40.0).clamp(0.0, NX as f64 * T - 80.0), (y - 44.0).clamp(0.0, NY as f64 * T - 80.0))
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        let (((x, y), _, go), (a, b)) = (place(t), corner(t));
        e.size = small(t, END, 0.165);
        // (it turns to look, not all at once)
        let (mut lx, mut ly) = (0.0, 0.0);
        for d in [0.0, 0.04, 0.08, 0.12] {
            let (_, to, go) = place(t - d);
            lx += to.0 / 4.0;
            ly += if go { to.1 } else { 0.2 } / 4.0;
        }
        e.x = on * ((x - a - 40.0) * SQ + lx * 6.0);
        let hop = 8.0 * hill(t, 2.5, 2.8) + 8.0 * hill(t, 4.35, 4.65) + 12.0 * hill(t, 5.55, 5.95);
        let up = 6.0 * keys(t, &[(7.5, 0.0), (7.7, 1.0), (10.0, 1.0), (10.4, 0.0)]);
        e.y = on * ((y - b) * SQ - 107.5 + ly * 3.0 - if go { 1.5 * (n.c * 16.0).sin().abs() } else { 0.0 } - hop - up);
        for a in [1.35, 3.5, 7.62] {
            e.blink(t, a);
        }
        e.joyful(t, 4.4, 4.6, 0.0);
        e.joyful(t, 8.4, 9.4, 8.0);
        e.joyful(t, 11.1, END - 0.35, 7.0);
        vec![e]
    }
    /// The tiles it walks over.
    fn walked() -> Vec<(i32, i32)> {
        let mut l = vec![(2, 13), (1, 13)];
        for w in WAY.windows(2) {
            let ((mut i, mut j), to) = ((w[0].1, w[0].2), (w[1].1, w[1].2));
            while (i, j) != to {
                l.push((i, j));
                (i, j) = (i + (to.0 - i).signum(), j + (to.1 - j).signum());
            }
        }
        l
    }
    /// All of the map, in two pictures for the water.
    fn world(step: i32) -> Rc<Pic> {
        pic(&format!("wander-world{step}"), NX * T as i32, NY * T as i32, (0.0, 0.0), |x| {
            let l = walked();
            let is = |i: i32, j: i32| l.contains(&(i, j));
            let near = |i: i32, j: i32| is(i, j) || is(i + 1, j) || is(i - 1, j) || is(i, j + 1) || is(i, j - 1);
            let river = |i: i32, j: i32| if j < 6 { (12..=13).contains(&i) } else { (13..=14).contains(&i) };
            let wet = |i: i32, j: i32| river(i, j) || j >= 16 || i < 1;
            let shrine = |i: i32, j: i32| (16..=20).contains(&i) && (2..=5).contains(&j);
            let village = |i: i32, j: i32| i <= 8 && (10..=15).contains(&j);
            let tiles = || (0..NY).flat_map(|j| (0..NX).map(move |i| (i, j, i as f64 * T, j as f64 * T)));
            for (i, j, px, y) in tiles() {
                if is(i, j) && river(i, j) {
                    water(x, px, y, (i, j), step, |_, _| false);
                    bridge(x, px, y);
                } else if is(i, j) {
                    path(x, px, y, i, j, is);
                } else if wet(i, j) {
                    water(x, px, y, (i, j), step, |a, b| !wet(a, b));
                } else if shrine(i, j) {
                    x.rect(px, y, T, T, if (i + j) % 2 == 1 { 0xCFC6E8 } else { 0xB9AEDC });
                    x.rect(px, y, T, 1.0, 0xE8E2F8);
                } else {
                    grass(x, px, y, i, j);
                }
            }
            for (i, j, px, y) in tiles().filter(|(i, j, ..)| !is(*i, *j) && !wet(*i, *j) && !shrine(*i, *j)) {
                let (many, bare, home) = (rnd((i * 17 + j * 41) as f64), !near(i, j), village(i, j));
                if j <= 1 || i >= 22 || (15..=21).contains(&i) && j <= 6 && bare {
                    mountain(x, px, y, i, j);
                } else if bare && ((8..=12).contains(&i) && (6..=12).contains(&j) && many > 0.22 || !home && many > 0.72) {
                    tree(x, px, y);
                } else if many > if home { 0.8 } else { 0.55 } {
                    for (a, b) in [(2, 3.0), (7, 6.0), (4, 9.0)] {
                        x.rect(px + a as f64, y + b, 2.0, 2.0, [0xFF9E8C, PURE, 0xFFE14A][((i + j + a) % 3) as usize]);
                        x.dot(px + a as f64, y + b + 2.0, 0x3E8A3A);
                    }
                }
            }
            house(x, 2.0 * T, 10.0 * T + 6.0, 0xC9566B);
            house(x, 5.0 * T + 4.0, 10.0 * T + 6.0, 0x4A78C8);
            for q in 0..9 {
                x.rect(T + q as f64 * 7.0, 15.0 * T - 2.0, 2.0, 6.0, 0xB98A58);
                x.rect(T + q as f64 * 7.0, 15.0 * T, 7.0, 1.0, PLANK);
            }
            // the shrine's pillars, and where the crystal is
            for (a, b) in [(16.0, 2.0), (20.0, 2.0), (16.0, 5.0), (20.0, 5.0)] {
                let (a, b) = (a * T, b * T);
                x.rect(a + 3.0, b - 6.0, 6.0, 14.0, 0xE8E2F8);
                x.rect(a + 7.0, b - 6.0, 2.0, 14.0, 0x9A8FC4);
                x.rect(a + 2.0, b - 8.0, 8.0, 2.0, PURE);
                x.rect(a + 2.0, b + 7.0, 8.0, 2.0, 0x9A8FC4);
            }
            x.rect(18.0 * T - 1.0, 3.0 * T + 3.0, 14.0, 9.0, 0x8A7FB8);
            x.rect(18.0 * T - 1.0, 3.0 * T + 3.0, 14.0, 2.0, 0xE8E2F8);
        })
    }
    fn villager(x: &mut Px, px: f64, y: f64, hop: f64) {
        x.oval(px, y + 7.0, 5.0, 1.5, 0x4A8E40);
        let y = y - hop;
        x.rect(px - 4.0, y - 1.0, 8.0, 8.0, 0xB8542F);
        x.disc(px, y - 5.0, 4.6, 0xF2C79A);
        x.oval(px, y - 8.0, 4.8, 2.4, STRAW);
        x.rect(px - 3.0, y - 5.0, 1.0, 2.0, 0x2A1A20);
        x.rect(px + 1.0, y - 5.0, 1.0, 2.0, 0x2A1A20);
        x.rect(px - 3.0, y - 2.0, 5.0, 3.0, STRAW);
    }
    fn hen(x: &mut Px, px: f64, y: f64, right: bool) {
        x.rect(px - 3.0, y - 3.0, 6.0, 4.0, PURE);
        let head = px + if right { 2.0 } else { -4.0 };
        x.rect(head, y - 6.0, 2.0, 4.0, PURE);
        x.rect(head, y - 7.0, 2.0, 1.0, 0xE8503C);
        x.rect(px - 1.0, y + 1.0, 1.0, 2.0, 0xF0A83A);
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, (cx, cy)) = (n.t, n.c, mid[0]);
        let (a, b) = corner(t);
        let at = |x: f64, y: f64| (x - a, y - b);
        x.show(&world((c * 2.5).floor().rem_euclid(2.0) as i32).px, -r(a), -r(b));
        let (px, y) = at(8.0 * T + 6.0, 12.0 * T + 1.0);
        villager(x, px, y, if t > 2.2 && t < 2.9 { (c * 12.0).sin().abs() } else { 0.0 });
        let (px, y) = at(3.0 * T + 20.0 + 8.0 * (c * 0.9).sin(), 14.0 * T + 4.0);
        hen(x, px, y, (c * 0.9).cos() > 0.0);
        let (px, y) = at(12.0 * T + 3.0, 9.0 * T + 4.0);
        chest(x, px, y, t > 4.2);
        if t > 4.22 && t < 5.1 {
            gem(f, px, y - 8.0 - 9.0 * ease((t - 4.22) / 0.25), 4.0, ICE, c);
            f.burst(t, 4.3, (px, y - 14.0), 16, 34.0, &[PURE, ICE], 0.6, 10.0, 5.0);
        }
        // the bug on the bridge
        let (px, y) = at(16.0 * T + 8.0, 10.0 * T + 10.0);
        let u = t - 5.82;
        if u < 0.0 {
            walker(x, px, y - 2.0 * (c * 5.0).sin().abs(), 0x8A4FC8, c, 1.0, false);
        } else if t < 6.6 {
            x.with(|x| {
                x.shift(px + u * 70.0, y - 60.0 * u + 90.0 * u * u);
                x.turn(u * 14.0);
                walker(x, 0.0, 5.0, 0x8A4FC8, c, 1.0, false);
            });
            f.burst(t, 5.82, (px, y - 6.0), 20, 50.0, &[PURE, 0xFFD94A], 0.5, 30.0, 9.0);
            f.words("+50", px, y - 16.0 - 12.0 * u, 1.0, 0xFFD94A, Some(NIGHT), flat);
        }
        // the crystal, asleep and then awake
        let (kx, ky) = at(18.0 * T + 6.0, 3.0 * T - 2.0 + 1.5 * (c * 2.0).sin());
        if t > LIT {
            x.glow(kx, ky, r(20.0 + 3.0 * (c * 6.0).sin()) as i32, LILAC, 0.8);
            gem(x, kx, ky, 10.0, 0xC79BFF, c);
            let u = (t - LIT) / 1.1;
            for (q, col) in [(0.0, PURE), (0.14, LILAC), (0.28, ICE)] {
                if u > q && u < q + 1.0 {
                    f.ring_by(kx, ky, ((u - q) * 120.0, (u - q) * 120.0), col, 2.0);
                }
            }
            if u < 0.06 {
                f.rect(0.0, 0.0, 80.0, 80.0, PURE);
            }
            for i in 0..34 {
                let m = i as f64;
                if t - LIT > rnd(m) * 0.7 {
                    f.rect(rnd(m + 3.0) * 80.0 + 4.0 * (t * 2.0 + m).sin(), ((t - LIT) * 0.4 + rnd(m)) % 1.0 * 80.0, 1.0, 2.0, [PURE, LILAC, ICE, 0xFFE08A][i % 4]);
                }
            }
        } else {
            gem(x, kx, ky, 8.0, 0x6E6690, 0.0);
        }
        // ourselves
        shadow(x, cx, cy + 14.0, (8.0, 2.0), 0.35);
        let up = t > 7.45 && t < 10.0 || t > 4.3 && t < 4.7;
        mage(x, (cx, cy), 0.55, 0x3E6CB0, place(t).2.then_some(c * 16.0), if up { 1.0 } else { 0.0 });
        if t > 5.6 && t < 5.85 {
            for i in 0..9 {
                let m = i as f64;
                f.rect(cx + 12.0 + (t - 5.6) * 40.0 + 3.0 * (m / 8.0 * PI).sin(), cy - 10.0 + m * 2.4, 2.0, 2.0, PURE);
            }
        }
        if t > 5.42 && t < 5.62 {
            f.words("!", cx, cy - 28.0, 1.0, PURE, Some(NIGHT), flat);
        }
        for i in 0..3 {
            let m = i as f64;
            cloud(f, (m * 70.0 + c * 9.0 - a * 0.6).rem_euclid(190.0) - 50.0, (m * 53.0 - b * 0.6).rem_euclid(110.0) - 15.0, 0.34);
        }
        say(f, t, (2.1, 2.98), 62.0, "TAKE THIS MAP", (2.0, 2.0));
        say(f, t, (4.22, 4.95), 54.0, "FOUND A GEM", (2.0, 2.0));
        if t > 11.0 {
            f.words("YOU MADE IT", 40.0, 60.0, 1.0, CREAM, Some(PLUM), drop_in(t, 11.0, 3.0));
            if t > 11.4 {
                f.words(n.new(), 40.0, 67.0, 2.0, PURE, Some(PLUM), flat);
            }
        }
    }
}

// ------------------------------------------------------------------------- the party gathers ---

mod party {
    use super::*;
    /// the airship goes up, sets off to the left, and is gone
    const UP: f64 = 8.05;
    const OFF: f64 = 8.4;
    const GONE_BY: f64 = 10.5;
    const END: f64 = 12.6;
    const HATS: [C; 8] = [0xA8483E, 0x3E6CB0, 0x8A6A24, 0x3E8A5E, 0x8A4F9E, 0xC2703A, 0x4FA0A8, 0xA84F78];
    /// what flies when each of them joins
    const CHEER: [C; 8] = [PURE, ICE, 0xFFD94A, 0x8AF0A0, 0xE0A8FF, 0xFFB08A, 0x9FF0F0, 0xFFA8D0];
    const SAYS: [&str; 8] = ["", "I WILL JOIN", "ME TOO", "WAIT FOR ME", "COUNT ME IN", "ROOM FOR ME", "HELLO ALL", "OFF WE GO"];
    /// how big the mages are, and their eyes
    const BIG: f64 = 0.5;
    const EYE: f64 = 0.16;

    pub const FILM: Film = Film { end: END, shake: super::super::still, eyes: |n| vec![Pair { none: true, ..EYES }; n.many], paint, over: Some(over) };
    // (it waits when the party has stopped and the next one has seen it, but hasn't said anything; then below the airship)
    pub const SCENE: Scene = Scene {
        name: "Crystals, Wandering", cells: row, few: 2, many: 8, best: 4, len: 13.3, win: 11.3,
        gates: |n| gates(&trip(n).q, trip(n).still - 0.01), rest: 7.2, bar: (0.2, 7.55),
        label: "JOURNEY", lab: 0xFFD94A, col: |_, _| ICE, num: WHITE,
        script: |t, n| quarters(t as f64, &trip(n).q) as f32, view: |t, n| super::super::super::along(t, n, 1.0, 6.70), draw: |p, a| show(p, a, a.who.len(), &FILM), sound,
    };
    fn sound(b: &mut Beat, many: usize) {
        let (o, mut s) = (trip(many), vec![]);
        roam(&mut s, 0.7, 42);
        for (a, b) in [(0.95, 2.3), (2.9, 3.9), (4.5, 5.5), (6.05, 6.9)] {
            steps(&mut s, a, b);
        }
        for (i, a) in o.q[..o.q.len() - 1].iter().enumerate() {
            chatter(&mut s, a - 0.12, 6, 0.06);
            s.extend(tune(a + 0.08, &[523.0, 659.0, 784.0, 1047.0].map(|f| f * 2f64.powf(i as f64 / 6.0)), 0.12, 70.0, Square));
        }
        for i in 0..many {
            let (n, down) = (i as f64, o.drop_at(i) * 1000.0);
            s.extend([((7.35 + n * o.apart) * 1000.0, 300.0 + n * 60.0, 700.0 + n * 80.0, 110.0, 0.11, Square), (down, 900.0, 320.0, 380.0, 0.10, Sine), (down + 480.0, 160.0, 70.0, 110.0, 0.2, Hiss)]);
        }
        let mut t = UP;
        while t < GONE_BY {
            s.push((t * 1000.0, 120.0, 95.0, 70.0, 0.10, Hiss));
            t += 0.09;
        }
        s.push((UP * 1000.0, 200.0, 520.0, 600.0, 0.14, Sine));
        s.extend(tune(8.5, &[523.0, 0.0, 659.0, 784.0, 0.0, 1047.0, 988.0, 784.0, 880.0, 0.0, 784.0, 659.0], 0.11, 140.0, Square));
        put(b, s);
    }

    /// The way they go, which depends on how many they are.
    struct Trip {
        many: usize,
        /// how wide the land is, in squares, and the river's first tile
        w: f64,
        river: i32,
        /// the turns: at each but the last someone joins; two of them find a chest at the second and the third
        q: Vec<f64>,
        /// The path's corners, in squares, and how long it all is.
        path: [(f64, f64); 8],
        all: f64,
        /// How far along it the first one is, and when; and how long before each turn it stops.
        walk: Vec<(f64, f64)>,
        still: f64,
        /// Where each waits to be fetched, and from when it comes along.
        wait: Vec<(f64, f64)>,
        join: Vec<f64>,
        chests: Vec<(f64, f64)>,
        /// Half the airship's length, where its middle is at first, and where it's out of sight.
        half: f64,
        from: f64,
        gone: f64,
        /// how long after each other they jump on
        apart: f64,
    }
    static TRIPS: LazyLock<Vec<Trip>> = LazyLock::new(|| (2..=8).map(Trip::new).collect());
    fn trip(many: usize) -> &'static Trip {
        &TRIPS[many.clamp(2, 8) - 2]
    }
    impl Trip {
        fn new(many: usize) -> Trip {
            let (n, w) = (many as f64, many as f64 * 80.0);
            // (as many times as wide as for four)
            let wide = w / 320.0;
            let q = turns(&[2.5, 4.1, 5.7, 7.3], if many == 2 { 4 } else { many });
            let river = r(15.0 * wide) - if many == 2 { 2.0 } else { 0.0 };
            let bank = river * T;
            let (up, down, last) = ((88.0 * wide).min(bank - 44.0), (150.0 * wide).min(bank - 20.0), (236.0 * wide).max(bank + 56.0));
            let path = [(up.min(50.0) - 10.0, 56.0), (up, 56.0), (up, 46.0), (down, 46.0), (down, 58.0), (last, 58.0), (last, 46.0), ((w - 44.0).max(last + 4.0), 46.0)];
            let all = path.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
            let half = ((n - 1.0) * 6.5 + 10.5).max(24.0);
            let join = [0.0].iter().chain(&q[..many - 1]).copied().collect();
            let mut o = Trip { many, w, river: river as i32, q, path, all, walk: vec![], still: 0.15, wait: vec![path[0]], join, chests: vec![], half, from: w - half - 12.0, gone: -half - 40.0, apart: 0.4 / n };
            if many == 4 {
                o.walk = vec![(0.9, 0.0), (2.35, 86.0), (2.85, 86.0), (3.95, 194.0), (4.45, 194.0), (5.55, 240.0), (6.0, 240.0), (6.95, all)];
                o.wait = vec![(40.0, 56.0), (120.0, 30.0), (227.0, 34.0), (262.0, 64.0)];
                return o;
            }
            // where they stop: far enough along for all who are there already to have come out onto the path
            let last = o.q.len() - 2;
            let stops: Vec<f64> = (0..=last).map(|i| {
                let k = if many == 2 { [0.34, 0.55, 0.8][i] } else { mix(0.3, 0.9, i as f64 / last as f64) };
                (20.0 * (i + 1).min(many - 1) as f64 + 14.0).max(all * k)
            }).collect();
            // (less time for it when the turns come quickly)
            let quick = (o.q[1] - o.q[0]).min(1.0);
            o.still = 0.1 * quick;
            o.walk.push((0.9, 0.0));
            for (q, s) in o.q.iter().zip(&stops) {
                o.walk.extend([(q - o.still, *s), (q + 0.3 * quick, *s)]);
            }
            // (the last stretch takes a moment too, however late they set off on it)
            o.walk.push(((o.q[last] + 0.3 * quick + 0.3).max(6.95), all));
            for i in 1..many {
                // beside the path, by turns above and below it, and not in the river
                let (x, y) = o.along(stops[i - 1] - 20.0 * i as f64).0;
                let x = x + 6.0;
                let x = if x <= bank - 9.0 || x >= bank + 45.0 { x } else if x < bank + 18.0 { bank - 12.0 } else { bank + 47.0 };
                o.wait.push((x, if i % 2 == 1 { (y - 20.0).max(28.0) } else { 64.0 }));
            }
            if many == 2 {
                o.chests = [(1, 6.0), (2, 2.0)].map(|(i, by)| {
                    let (x, y) = o.along(stops[i] + 12.0).0;
                    (x + by, y - 6.0)
                }).into();
            }
            o
        }
        /// The place this far along the path, and which way that part goes.
        fn along(&self, s: f64) -> ((f64, f64), (f64, f64)) {
            let mut left = s.clamp(0.0, self.all);
            for (i, w) in self.path.windows(2).enumerate() {
                let (a, b) = (w[0], w[1]);
                let long = (b.0 - a.0).hypot(b.1 - a.1);
                if left <= long || i == self.path.len() - 2 {
                    let u = left / long;
                    return ((mix(a.0, b.0, u), mix(a.1, b.1, u)), (sign(b.0 - a.0), sign(b.1 - a.1)));
                }
                left -= long;
            }
            (self.path[0], (0.0, 0.0))
        }
        /// How far along it the first one is.
        fn lead(&self, t: f64) -> f64 {
            if t <= self.walk[0].0 {
                return 0.0;
            }
            self.walk.windows(2).find(|w| t < w[1].0).map_or(self.all, |w| mix(w[0].1, w[1].1, (t - w[0].0) / (w[1].0 - w[0].0)))
        }
        /// The airship's middle.
        fn ship_at(&self, t: f64, c: f64) -> (f64, f64) {
            let x = if t < OFF { self.from } else { mix(self.from, self.gone, cl((t - OFF) / (GONE_BY - OFF)).powf(1.15)) };
            (x, 39.0 + (1.5 * (c * 3.0).sin() - 4.0) * ease((t - UP) / 0.5))
        }
        /// When this one jumps off, over its own window.
        fn drop_at(&self, i: usize) -> f64 {
            let x = i as f64 * 80.0 + 40.0;
            if x >= self.from { OFF + 0.02 } else { OFF + (GONE_BY - OFF) * ((self.from - x) / (self.from - self.gone)).powf(1.0 / 1.15) }
        }
        fn aboard(&self, t: f64, i: usize) -> bool {
            t > 7.5 + i as f64 * self.apart && t < self.drop_at(i) + 0.12
        }
    }
    struct One {
        i: usize,
        x: f64,
        y: f64,
        /// which way it looks
        to: (f64, f64),
        walks: bool,
    }
    fn who(o: &Trip, t: f64, c: f64, i: usize) -> One {
        let (n, s, home, j) = (i as f64, o.lead(t), o.wait[i], o.join[i]);
        let (mut x, mut y, mut to, mut walks) = (home.0, home.1, (0.0, 0.0), false);
        if t < j {
            to.0 = sign(o.along(s).0.0 - x);
        } else {
            // in behind the others, and along with them
            let place = s - 20.0 * n;
            let (tr, way) = o.along(place);
            let k = if i > 0 { ease((t - j - 0.12) / 0.34) } else { 1.0 };
            (x, y, to) = (mix(x, tr.0, k), mix(y, tr.1, k), way);
            walks = k > 0.0 && k < 1.0 || k >= 1.0 && o.lead(t + 0.02) - s > 0.01 && place > 0.0;
            if i == 0 && !walks {
                to.1 = 1.0;
            }
        }
        // onto the airship
        let seat = |(x, y): (f64, f64)| (x + 0.5 + (n - (o.many as f64 - 1.0) / 2.0) * 13.0, y - 11.0);
        let k = ease((t - 7.35 - o.apart * n) / 0.3);
        if k > 0.0 {
            let s = seat(o.ship_at(t, c));
            (x, y, walks) = (mix(x, s.0, k), mix(y, s.1, k) - 12.0 * (PI * k).sin(), k < 1.0);
            if t > UP {
                to.0 = -1.0;
            }
        }
        // and off again
        let d = o.drop_at(i);
        let k = (t - d) / 0.5;
        if k > 0.0 {
            let (s, u) = (seat(o.ship_at(d, c - t + d)), k.min(1.0));
            (x, y, walks) = (mix(s.0, n * 80.0 + 40.0, ease(u)), mix(s.1, 54.0, u * u) - 6.0 * (PI * u).sin(), false);
            to.0 = if u < 1.0 { -1.0 } else { -0.5 * (1.0 - cl(k - 1.5)) };
        }
        One { i, x, y, to, walks }
    }
    fn land(o: &Trip, step: i32) -> Rc<Pic> {
        let (river, across) = (o.river, (o.w / T).ceil() as i32);
        pic(&format!("wander-land{step}-{}", o.many), o.w as i32 + 4, 84, (0.0, 0.0), |x| {
            let is = |i: i32, j: i32| {
                let (px, y) = (i as f64 * T + 6.0, j as f64 * T + 6.0);
                o.path.windows(2).any(|w| px >= w[0].0.min(w[1].0) - 7.0 && px <= w[0].0.max(w[1].0) + 7.0 && y >= w[0].1.min(w[1].1) - 1.0 && y <= w[0].1.max(w[1].1) + 11.0)
            };
            let wet = |i: i32, _: i32| (river..river + 3).contains(&i);
            let tiles = || (0..7).flat_map(|j| (0..across).map(move |i| (i, j, i as f64 * T, j as f64 * T)));
            for (i, j, px, y) in tiles() {
                if is(i, j) && wet(i, j) {
                    water(x, px, y, (i, j), step, |_, _| false);
                    bridge(x, px, y);
                } else if is(i, j) {
                    path(x, px, y, i, j, is);
                } else if wet(i, j) {
                    water(x, px, y, (i, j), step, |a, b| !wet(a, b));
                } else {
                    grass(x, px, y, i, j);
                }
            }
            for (i, j, px, y) in tiles().filter(|(i, j, ..)| !is(*i, *j) && !wet(*i, *j)) {
                let many = rnd((i * 17 + j * 41 + 3) as f64);
                // (nothing grows where someone waits)
                if o.wait.iter().any(|w| (px + 6.0 - w.0).abs() < 14.0 && (y - 2.0 - w.1).abs() < 14.0) {
                    continue;
                }
                // flowers by the houses, a wood as far as the river, then a few trees and the mountains
                if i < 6.min(river - 1) {
                    for (a, b) in [(2.0, 3.0), (7.0, 6.0)].into_iter().filter(|_| many > 0.75 && j > 0) {
                        x.rect(px + a, y + b, 2.0, 2.0, if (i + j) % 2 == 1 { 0xFF9E8C } else { 0xFFE14A });
                    }
                } else if i >= river + 5 {
                    if j < 1 || j > 5 && many > 0.4 || i < river + 7 && j < 3 && many > 0.3 {
                        mountain(x, px, y, i, j);
                    }
                } else if many > if i < river - 1 { 0.3 } else { 0.6 } {
                    tree(x, px, y);
                }
            }
            house(x, 6.0, 6.0, 0xC9566B);
            if river > 7 {
                house(x, 48.0, 4.0, 0x4A78C8);
            }
            castle(x, o.w - 36.0, 8.0);
        })
    }
    fn hull(f: &mut Px, half: f64, (x, y): (f64, f64), from: i32) {
        for j in from..11 {
            let n = j as f64;
            let w = half - n.max(0.0).powi(2) * 0.17;
            f.rect(x - w, y + n, 2.0 * w, 1.0, if j < 0 { 0xF1DDB0 } else if j < 2 { 0xE0B070 } else if j % 4 == 3 { 0x6E4424 } else { 0xA56A38 });
        }
        for i in 0..=((half - 10.0) / 5.0) as i32 {
            f.rect(x - half + 10.0 + i as f64 * 10.0, y + 4.0, 3.0, 3.0, ICE);
        }
    }
    fn ship(f: &mut Px, half: f64, (x, y): (f64, f64), c: f64, go: bool) {
        for q in [4.0 - half, half - 4.0] {
            f.rect(x + q - 1.0, y - 19.0, 2.0, 20.0, WOOD);
            f.rect(x + q - 1.0, y - 19.0, 1.0, 20.0, PLANK);
            let w = 3.0 + 11.0 * (c * if go { 44.0 } else { 5.0 } + q).sin().abs();
            f.rect(x + q - w, y - 21.0, 2.0 * w, 2.0, STRAW);
            f.disc(x + q, y - 20.0, 2.0, GOLD);
        }
        f.rect(x - half - 10.0, y - 12.0, 1.0, 13.0, WOOD);
        for i in 0..7 {
            f.rect(x - half - 9.0 + i as f64, y - 12.0 + (c * 9.0 + i as f64 * 0.9).sin(), 1.0, 4.0, 0xC9566B);
        }
        hull(f, half, (x, y), 0);
        for i in 0..9 {
            let n = i as f64;
            f.rect(x - half - 2.0 - n, y - 1.0 - n * 0.5, 9.0 - n * 0.6, 3.0, 0xA56A38);
        }
        f.rect(x - half - 11.0, y - 6.0, 3.0, 3.0, GOLD);
        let w = (c * if go { 50.0 } else { 4.0 }).sin().abs();
        f.rect(x + half + 1.0, y - 6.0 * w + 4.0, 2.0, 12.0 * w + 1.0, STRAW);
    }
    fn paint(n: &Now, x: &mut Px, _: &mut Px, _: &[Pair], _: &[(f64, f64)]) {
        let o = trip(n.many);
        x.show(&land(o, (n.c * 2.5).floor().rem_euclid(2.0) as i32).px, 0.0, 0.0);
        for (at, q) in o.chests.iter().zip(&o.q[1..]) {
            chest(x, at.0, at.1, n.t > q - 0.05);
        }
        shadow(x, o.ship_at(n.t, n.c).0, 60.0, (o.half - 4.0, 4.0), 0.3);
    }
    /// A picture over them, in the squares of all the land; only this window's part of it is kept. (`k`: how much of it is
    /// there yet.)
    fn sheet(n: &Now, p: &mut Pen, k: f64, draw: impl FnOnce(&mut Px)) {
        if k > 0.0 {
            let mut x = Px::new(80, 80);
            x.shift(n.at.i as f64 * -80.0, 0.0);
            draw(&mut x);
            x.thin(k);
            p.with(|p| {
                p.shift(n.at.i as f32 * 250.0, 0.0);
                x.onto(p, 0, 1, (0, 0));
            });
        }
    }
    /// One of them, and its own eyes, that have come from the middle of its window.
    fn mage_and_eyes(n: &Now, p: &mut Pen, k: f64, o: &One) {
        let (t, c, i, on, all) = (n.t, n.c, o.i, on(n.t, END), trip(n.many));
        let join = all.join[i];
        let far = o.i as f64;
        let hop = if o.walks { (c * 16.0 + far).sin().abs() } else { 0.0 };
        let ex = mix(far * 80.0 + 40.0, o.x + o.to.0 * 1.4, on);
        let ey = mix(107.5 / SQ, o.y + if o.to.1 == 0.0 { 0.2 } else { o.to.1 } * 0.8 - hop * 0.8, on);
        let here = n.at.i as f64 * 80.0 + 40.0;
        if (o.x - here).abs() < 66.0 {
            sheet(n, p, k, |x| {
                if !all.aboard(t, i) {
                    shadow(x, o.x, o.y + 12.0, (7.0, 2.0), 0.35);
                }
                let up = i > 0 && t > join && t < join + 0.3 || t > 11.3 && t < END;
                mage(x, (o.x, o.y), BIG, HATS[i], o.walks.then_some(c * 16.0 + far), if up { 1.0 } else { 0.0 });
            });
        }
        if (ex - here).abs() < 80.0 {
            let mut e = EYES;
            if i > 0 {
                e.joyful(t, join + 0.05, join + 0.3, 0.0);
            }
            e.joyful(t, 11.35 + far * 0.06, END - 0.3, 0.0);
            e.blink(t, 1.3 + far * 0.33);
            e.blink(t, 9.9 + far * 0.2);
            let s = mix(1.0, EYE, on);
            p.with(|p| {
                p.shift((ex * SQ - 125.0 * s) as f32, (ey * SQ - 107.5 * s) as f32);
                p.scale(s as f32, s as f32);
                n.eyes(p, i, &e);
            });
        }
    }
    fn over(n: &Now, p: &mut Pen) {
        let (t, c, k, o) = (n.t, n.c, there(n.t, END), trip(n.many));
        let (mut on_foot, on_ship): (Vec<One>, Vec<One>) = (0..o.many).map(|i| who(o, t, c, i)).partition(|m| !o.aboard(t, m.i));
        if t < OFF {
            // (whoever is nearer goes in front)
            on_foot.sort_by(|a, b| a.y.total_cmp(&b.y));
        }
        on_foot.iter().for_each(|m| mage_and_eyes(n, p, k, m));
        let at = o.ship_at(t, c);
        if at.0 > o.gone + 6.0 {
            sheet(n, p, k, |x| ship(x, o.half, at, c, t > UP - 0.2));
            on_ship.iter().for_each(|m| mage_and_eyes(n, p, k, m));
            sheet(n, p, k, |x| hull(x, o.half, at, -2));
        }
        sheet(n, p, k, |x| {
            for i in 1..o.many {
                let (a, (px, y), s) = (o.join[i], o.wait[i], SAYS[i]);
                if t > a - 0.2 && t < a + 0.12 {
                    x.words("!", px, y - 27.0, 1.0, PURE, Some(NIGHT), flat);
                }
                x.burst(t, a + 0.1, (px, y - 8.0), 14, 36.0, &[PURE, CHEER[i]], 0.5, 10.0, i as f64 * 17.0);
                let wide = s.len() as f64 * 4.0 + 16.0;
                let (wide, left) = if o.many == 4 { [(60.0, 83.0), (36.0, 190.0), (60.0, 246.0)][i - 1] } else { (wide, (px - wide / 2.0).min(o.w - wide - 2.0).max(2.0)) };
                // (a little later than the film's, so that it isn't half said while it waits there; and it's gone before the
                // next one speaks)
                say(x, t, (a - o.still + 0.02, a + 0.1 + (o.q[1] - o.q[0] - 0.27).min(0.5)), wide, s, (left, 2.0));
            }
            for (i, ((px, y), a)) in o.chests.iter().zip(&o.q[1..]).enumerate() {
                if t > *a && t < a + 0.9 {
                    gem(x, *px, y - 8.0 - 9.0 * ease((t - a) / 0.25), 4.0, if i == 1 { 0xFFD94A } else { ICE }, c);
                }
                x.burst(t, *a, (*px, y - 10.0), 14, 34.0, &[PURE, 0xFFD94A], 0.6, 10.0, i as f64 * 9.0);
            }
            for i in 0..(o.w / 107.0).ceil() as i32 {
                cloud(x, (i as f64 * 130.0 + c * 9.0) % (o.w + 90.0) - 50.0, 8.0 + (i % 3) as f64 * 24.0, 0.3);
            }
            if t > 11.1 {
                x.words("WHAT A JOURNEY", o.w / 2.0, 5.0, 2.0, CREAM, Some(PLUM), drop_in(t, 11.1, 5.0));
                if t > 11.6 {
                    x.words(n.new(), o.w / 2.0, 19.0, 2.0, PURE, Some(PLUM), flat);
                }
            }
        });
    }
}
pub const SOLO: Scene = one::SCENE;
pub const GROUP: Scene = party::SCENE;

#[cfg(test)]
#[test]
fn theme_wander() {
    super::tests::same_as_film("wander", &one::FILM, &party::FILM);
    super::tests::sounds_like_film("wander", [&SOLO, &GROUP]);
}
