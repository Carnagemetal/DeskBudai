//! Block Jump: clearing the chat. Every message sits on a row of bricks. The leader runs in with an acorn cap on and jumps
//! through them from below, one after another, up to a big bell under the header. One of the others runs along the text box and
//! heads the falling bricks, one waits on a cloud with a basket, and the rest catch coins on the shelf.

use super::t07::{CLOTHES, FULL, OWN, Piece, pieces, place, sit, tall, tune, wearing};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE};
use crate::grp::update::theme::gear;

/// How big the leader is while it jumps, and how far its feet and the top of its cap are from its eyes then.
const SMALL: f64 = 0.56;
const STAND: f64 = 20.5 * SMALL * SQ / CP;
const HIGH: f64 = 30.0 * SMALL * SQ / CP;
/// From one row to the next.
const GAP: f64 = 58.0;
/// For each row, the lowest first: when it's hit, and where, and which block of it stays.
const HITS: [f64; 4] = [1.55, 1.55 + 0.98, 1.55 + 2.0 * 0.98, 1.55 + 3.0 * 0.98];
const HOLE: [f64; 4] = [52.0, 104.0, 52.0, 104.0];
const LEFT: [f64; 4] = [88.0, 68.0, 88.0, 66.0];
const SIDE: [f64; 4] = [0.0, 34.0, 0.0, 34.0];
const BELL: f64 = 5.72;
const BELL_X: f64 = 80.0;
const BELL_Y: f64 = 147.0 - 3.0 * GAP - 90.0;
const END: f64 = 7.0;
const BRICK: C = 0xC06A3E;
const GRASS: C = 0x5CD65C;

pub const SCENE: Scene = Scene {
    id: "T8",
    name: "Block Jump",
    when: When::Clear,
    len: |_| 8.5,
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    over_team: Some(over_team),
    shake: |t| HITS.iter().map(|a| jolt(t, *a, 2.6, 9.0)).sum::<f64>() + jolt(t, BELL, 3.5, 5.0),
    shelf: Some(shelf),
    ..USUAL
};

fn coin_sound(a: f64, loud: f64) -> Notes {
    vec![(a * 1000.0, 988.0, 988.0, 70.0, loud, Square), (a * 1000.0 + 70.0, 1319.0, 1319.0, 220.0, loud, Square)]
}
fn sounds(_: &Cx) -> Notes {
    // (a tune of our own)
    const TUNE: [f64; 16] = [392.0, 0.0, 494.0, 587.0, 0.0, 494.0, 523.0, 659.0, 0.0, 587.0, 494.0, 0.0, 440.0, 523.0, 494.0, 0.0];
    let mut l = vec![(150.0, 700.0, 900.0, 50.0, 0.12, Square)];
    l.extend((0..32).filter(|i| TUNE[i % 16] > 0.0).map(|i| (800.0 + i as f64 * 150.0, TUNE[i % 16], TUNE[i % 16], 85.0, 0.06, Square)));
    for h in HITS {
        let a = h * 1000.0;
        l.extend([(a - 260.0, 260.0, 620.0, 190.0, 0.12, Square), (a, 200.0, 90.0, 90.0, 0.22, Square), (a + 10.0, 1600.0, 300.0, 240.0, 0.18, Hiss), (a + 270.0, 260.0, 760.0, 240.0, 0.11, Square)]);
        l.extend(coin_sound(h + 0.05, 0.12));
        l.extend(coin_sound(h + 0.2, 0.09));
    }
    let a = BELL * 1000.0;
    l.extend([(a - 340.0, 260.0, 900.0, 300.0, 0.13, Square), (a, 784.0, 780.0, 1500.0, 0.24, Sine), (a, 1976.0, 1960.0, 1000.0, 0.12, Sine), (a, 1175.0, 1170.0, 1200.0, 0.1, Sine)]);
    l.extend(tune(6.05, &[523.0, 659.0, 784.0, 1047.0, 988.0, 1175.0], 0.12, 95.0, || Square));
    l
}

// -------------------------------------------------------------------------- how it goes up ---

/// Where the bottom of row `n` is once it's in its place (0 is the lowest), and where one stands on what's left of it.
fn foot(n: usize) -> f64 {
    147.0 - n as f64 * GAP
}
fn ledge(n: usize) -> f64 {
    foot(n) - 14.0
}
/// Message 3 is on the lowest row. Where its foot is in the chat, and how tall it is, in squares.
fn row(n: usize) -> (usize, f64, f64) {
    let i = 3 - n;
    (i, (CHAT[i].y + CHAT[i].h) / CP, CHAT[i].h / CP)
}
fn on(t: f64) -> f64 {
    keys(t, &[(0.45, 0.0), (1.15, 1.0), (END, 1.0), (END + 0.65, 0.0)])
}
/// The messages move into their rows, 0 to 1.
fn sorted(t: f64) -> f64 {
    keys(t, &[(0.6, 0.0), (1.3, 1.0)])
}
/// How far everything has moved down by now.
fn cam(t: f64) -> f64 {
    keys(t, &[(HITS[0] + 0.2, 0.0), (HITS[1] - 0.1, 34.0), (HITS[1] + 0.2, 38.0), (HITS[2] - 0.1, 34.0 + GAP), (HITS[2] + 0.2, 38.0 + GAP), (HITS[3] - 0.1, 34.0 + 2.0 * GAP), (HITS[3] + 0.2, 38.0 + 2.0 * GAP), (HITS[3] + 0.85, 46.0 + 3.0 * GAP)])
}
/// The leader's feet: where they are, and if they're in the air.
#[derive(Clone, Copy)]
struct Feet {
    x: f64,
    y: f64,
    air: bool,
}
fn feet(t: f64) -> Feet {
    let at = |x, y, air| Feet { x, y, air };
    for n in 0..4 {
        let (h, x1) = (HITS[n], HOLE[n]);
        let (x0, base) = if n > 0 { (LEFT[n - 1], ledge(n - 1)) } else { (HOLE[0], 188.0) };
        let top = foot(n) + HIGH + STAND;
        if t < h - 0.26 {
            return at(x0, base, false);
        } else if t < h {
            let u = (t - h + 0.26) / 0.26;
            return at(mix(x0, x1, u), mix(base, top, 1.0 - (1.0 - u).powi(2)), true);
        } else if t < h + 0.2 {
            let u = (t - h) / 0.2;
            return at(x1, mix(top, base, u * u), true);
        } else if t < h + 0.27 {
            return at(x1, base, false);
        } else if t < h + 0.67 {
            let u = (t - h - 0.27) / 0.4;
            return at(mix(x1, LEFT[n], u), mix(base, ledge(n), u) - 80.0 * u * (1.0 - u), true);
        }
    }
    let (x, base, top) = (LEFT[3], ledge(3), BELL_Y + 22.0 + HIGH + STAND);
    if t < BELL - 0.34 {
        at(x, base, false)
    } else if t < BELL {
        let u = (t - BELL + 0.34) / 0.34;
        at(mix(x, BELL_X, u), mix(base, top, 1.0 - (1.0 - u).powi(2)), true)
    } else {
        let u = ((t - BELL) / 0.36).min(1.0);
        at(mix(BELL_X, BELL_X + 2.0, u), mix(top, base, u * u), u < 1.0)
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, k, home) = (EYES, keys(t, &[(0.5, 0.0), (1.15, 1.0)]), keys(t, &[(6.75, 0.0), (7.55, 1.0)]));
    let f = feet(t.max(1.2));
    let (x, y) = (f.x * CP, (f.y - STAND + cam(t)) * CP);
    let mut p = cx.go(k * (1.0 - home), x, y, SMALL, 0.0);
    e.size = mix(1.0, 0.6, k * (1.0 - home));
    if home > 0.0 {
        (p.x, p.y) = (mix(x, cx.home.x, home), mix(y, cx.home.y, home) - 20.0 * (PI * home).sin());
    }
    for h in HITS {
        if t > h - 0.03 && t < h + 0.12 {
            e.open *= 0.35;
        }
        e.y -= 5.0 * keys(t, &[(h - 0.4, 0.0), (h - 0.2, 1.0), (h, 1.0), (h + 0.15, 0.0)]);
    }
    e.blink(t, 5.2);
    e.joyful(t, BELL + 0.1, 6.75, 0.0);
    let w = keys(t, &[(1.0, 0.0), (1.22, 1.0), (6.7, 1.0), (6.95, 0.0)]);
    let mut a = Actor::at(p, e, Whose::Lead);
    if w > 0.0 {
        a.under = Some(Box::new(move |p| {
            p.alpha(w);
            gear::face(p, 80.0, 80.0, 33.0);
        }));
        a.over = Some(Box::new(move |p| {
            p.alpha(cl(w * 2.0));
            body(p, (80.0, 80.0), CLOTHES[0], f.air);
            let y = 81.0 - r(14.0 * (1.0 - w));
            p.stamp(&gear::acorn(0xC98A3A), 80.0, y);
            gear::leaf(p, 84.0, y - 28.0, GRASS);
        }));
    }
    a
}
/// Shoes, a jacket and hands.
fn body(p: &mut Px, (x, y): (f64, f64), c: C, air: bool) {
    for q in [-1.0, 1.0] {
        p.rect(x + q * 7.0 - 4.0, y + 16.0 + if air { q * 1.5 } else { 0.0 }, 8.0, 4.0, 0x6E4A2A);
    }
    p.rect(x - 10.0, y + 10.0, 20.0, 8.0, c);
    p.rect(x - 10.0, y + 10.0, 20.0, 1.0, light(c, 0.4));
    p.rect(x - 1.0, y + 12.0, 2.0, 2.0, GOLD);
    for q in [-1.0, 1.0] {
        p.rect(x + q * 15.0 - 2.0, if air { y + 2.0 } else { y + 11.0 }, 5.0, 7.0, c);
    }
}

// ----------------------------------------------------------------------------- the scenery ---

fn bricks(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    x.rect(px, y, w, h, dark(c, 0.5));
    let mut j = 0.0;
    while j * 4.0 < h - 1.0 {
        let mut i = -1.0;
        while i * 9.0 < w {
            let left = i * 9.0 + (j % 2.0) * 4.0;
            let (a, b, tall) = ((left + 1.0).max(1.0), (left + 9.0).min(w - 1.0), (h - 2.0 - j * 4.0).min(3.0));
            if b > a && tall > 0.0 {
                x.rect(px + a, y + 1.0 + j * 4.0, b - a, tall, c);
                x.rect(px + a, y + 1.0 + j * 4.0, b - a, 1.0, light(c, 0.36));
            }
            i += 1.0;
        }
        j += 1.0;
    }
}
/// The stone block that stays behind.
fn stone(x: &mut Px, px: f64, y: f64) {
    const C: C = 0x8E7A66;
    x.rect(px - 9.0, y, 18.0, 13.0, dark(C, 0.55));
    x.rect(px - 8.0, y + 1.0, 16.0, 11.0, C);
    x.rect(px - 8.0, y + 1.0, 16.0, 1.0, light(C, 0.5));
    x.rect(px - 8.0, y + 1.0, 1.0, 11.0, light(C, 0.3));
    for (a, b) in [(-7.0, 2.0), (6.0, 2.0), (-7.0, 10.0), (6.0, 10.0)] {
        x.dot(px + a, y + b, 0x4A3A2C);
    }
    x.rect(px - 4.0, y + 6.0, 8.0, 2.0, 0x6E5C4A);
}
/// A coin that spins.
fn coin(f: &mut Px, x: f64, y: f64, t: f64, s: f64) {
    let w = (3.0 * (t * 8.0).cos().abs()).max(0.8) * s;
    let mut j = -4.0 * s;
    while j <= 4.0 * s {
        let q = w * (1.0 - j * j / (17.0 * s * s)).max(0.0).sqrt();
        f.rect(x - q, y + j, (2.0 * q).max(1.0), 1.0, if j < 0.0 { 0xFFE98A } else { GOLD });
        j += 1.0;
    }
    f.rect(x - 0.5, y - 2.0 * s, 1.0, 4.0 * s, 0xB07F1C);
}
fn cloud(x: &mut Px, px: f64, y: f64, s: f64) {
    const PUFFS: [(f64, f64, f64); 4] = [(-13.0, 1.0, 7.0), (-3.0, -3.0, 10.0), (9.0, 0.0, 8.0), (17.0, 3.0, 5.0)];
    for (a, b, rad) in PUFFS {
        x.oval(px + a * s, y + b * s + 1.0, rad * s, rad * s * 0.75, 0xCFE6F8);
    }
    for (a, b, rad) in PUFFS {
        x.oval(px + a * s - 1.0, y + b * s - 1.0, rad * s * 0.9, rad * s * 0.62, PURE);
    }
}
fn toadstool(x: &mut Px, px: f64, y: f64, h: f64, c: C) {
    x.rect(px - 3.0, y - h, 7.0, h, 0xF1DDB0);
    x.rect(px - 3.0, y - h, 2.0, h, PURE);
    x.oval(px, y - h, 13.0, 7.0, dark(c, 0.3));
    x.oval(px - 1.0, y - h - 1.0, 12.0, 6.0, c);
    for (a, b) in [(-6.0, -1.0), (0.0, -4.0), (7.0, 0.0)] {
        x.disc(px + a, y - h - 1.0 + b, 1.8, 0xFFF6E6);
    }
}
/// A bit of brick that flies about.
fn rubble(f: &mut Px, x: f64, y: f64, w: f64, h: f64) {
    f.rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 0x5A2A18);
    f.rect(x, y, w, h, BRICK);
    f.rect(x, y, w, 1.0, 0xE8A47C);
}
/// Rings of sound from the bell.
fn rings(x: &mut Px, t: f64, y: f64, far: f64) {
    if t <= BELL {
        return;
    }
    for q in 0..4 {
        let rad = 20.0 + (t - BELL) * 85.0 - q as f64 * 16.0;
        if rad > 20.0 && rad < far {
            x.ring_by(BELL_X, y, (rad, rad * 0.85), if q % 2 > 0 { PURE } else { 0xFFF1B8 }, 2.0);
        }
    }
}
fn shelf(t: f64, _: &Cx, x: &mut Px) {
    let (on, c) = (on(t), cam(t));
    if on <= 0.0 {
        return;
    }
    x.rect(0.0, 0.0, 160.0, 36.0, 0x2F7FD8);
    for i in 0..5 {
        let (n, m) = (i as f64, (i % 3) as f64);
        cloud(x, (n * 61.0 + 20.0 + t * (3.0 + m)) % 210.0 - 25.0, (n * 47.0 + c * (0.25 + 0.1 * m)) % 100.0 - 20.0, 0.7 + 0.2 * m);
    }
    rings(x, t, BELL_Y + c + 46.0, 150.0);
    x.rect_a(0.0, 0.0, 160.0, 36.0, 0x080E28, 0.82);
    x.thin(on);
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let (on, c) = (on(t), cam(t));
    if on <= 0.0 {
        return;
    }
    sky(&mut l.b, t, c);
    l.b.with(|b| {
        b.only(0.0, 44.0, 160.0, 171.0);
        rows(b, t, c);
    });
    wreck(&mut l.m, t, c);
    if BELL_Y + c > -40.0 {
        bell(&mut l.m, t, BELL_Y + c);
        rings(&mut l.b, t, BELL_Y + c + 10.0, 110.0);
    }
    if t > BELL {
        for (i, (x, y)) in [(24.0, 70.0), (136.0, 84.0), (60.0, 62.0), (110.0, 120.0), (34.0, 130.0), (124.0, 150.0)].into_iter().enumerate() {
            l.m.burst(t, BELL + 0.15 + i as f64 * 0.14, (x, y), 30, 70.0, &[[0xFF6B5E, PURE], [0xFFD94A, PURE], [0xC79BFF, PURE]][i % 3], 0.9, 40.0, i as f64 * 31.0);
        }
        l.m.words("LEVEL CLEAR", 80.0, 58.0, 3.0, 0xFFF6D0, Some(0x174A7A), drop_in(t, BELL + 0.3, 4.0));
    }
    l.m.clear(0.0, 0.0, 160.0, 44.0);
    for x in [&mut l.b, &mut l.m] {
        x.clear(0.0, 189.0, 160.0, 26.0);
    }
    // (the sky goes on up behind the header, darker there so that the writing stays clear)
    for y in 0..44 {
        l.b.rect_a(0.0, y as f64, 160.0, 1.0, 0x080E28, mix(0.82, 0.55, y as f64 / 44.0));
    }
    l.b.thin(on);
    l.m.thin(on);
}
fn sky(b: &mut Px, t: f64, c: f64) {
    b.bands(160.0, 0.0, 189.0, &[0x2F7FD8, 0x3F90E4, 0x56A4EE, 0x70B7F4, 0x8CCAF8, 0xAADAFB, 0xC8E8FD, 0xE2F4FE]);
    for i in 0..9 {
        let (n, m) = (i as f64, (i % 3) as f64);
        cloud(b, (n * 61.0 + t * (3.0 + m)) % 210.0 - 25.0, (n * 47.0 + c * (0.25 + 0.1 * m)) % 250.0 - 16.0, 0.8 + 0.3 * m);
    }
    let ground = 189.0 + c;
    for i in 0..5 {
        let (x, rad, y) = (i as f64 * 42.0 - 6.0, 26.0 + (i % 2) as f64 * 10.0, ground + 4.0 - c * 0.45);
        b.oval(x + 3.0, y, rad, rad * 1.35, 0x4AAE66);
        b.oval(x, y, rad - 3.0, rad * 1.3, 0x62C47C);
        for (a, q) in [(-6.0, -24.0), (5.0, -27.0), (-1.0, -14.0)] {
            b.rect(x + a, y + q, 2.0, 5.0, 0x2F8A50);
        }
    }
    if ground < 230.0 {
        for (x, h, q) in [(16.0, 26.0, 0xE8503C), (134.0, 36.0, 0x7A4FC8), (150.0, 18.0, 0xF0A83A)] {
            toadstool(b, x, ground - 2.0, h, q);
        }
    }
}
/// Each message sits on its own row of bricks, with grass on top.
fn rows(b: &mut Px, t: f64, c: f64) {
    for n in 0..4 {
        let (_, foot0, tall) = row(n);
        let (x, y, h) = (1.0 + SIDE[n], mix(foot0, foot(n) - 2.0, sorted(t)) + c - tall - 7.0, tall + 10.0);
        if t >= HITS[n] || y + h <= 44.0 {
            continue;
        }
        bricks(b, x, y, 123.0, h, BRICK);
        b.rect(x + 2.0, y + 3.0, 119.0, h - 7.0, 0x231A22);
        b.rect(x, y - 1.0, 123.0, 2.0, GRASS);
        b.rect(x, y - 1.0, 123.0, 1.0, 0xB4F58A);
        for a in (0..123).step_by(5) {
            b.rect(x + a as f64, y + 1.0, 3.0, 1.0 + (a % 2) as f64, GRASS);
        }
    }
}
/// What flies out of the rows that have been hit, and the block that's left of each.
fn wreck(w: &mut Px, t: f64, c: f64) {
    for n in 0..4 {
        if t < HITS[n] {
            continue;
        }
        let (u, y) = (t - HITS[n], foot(n) + c);
        for a in 0..30 {
            let f = a as f64 + n as f64 * 40.0;
            let (x0, y0) = (2.0 + SIDE[n] + rnd(f) * 114.0, y - 3.0 - rnd(f + 9.0) * 20.0);
            let d = (x0 - HOLE[n]) / 40.0;
            let x = x0 + (d * 50.0 + (rnd(a as f64) - 0.5) * 30.0) * u;
            let yy = y0 - (50.0 + 50.0 * rnd(a as f64 + 3.0) - 18.0 * d.abs()) * u + 230.0 * u * u;
            if yy < 205.0 && u < 1.1 {
                rubble(w, x, yy, if a % 3 > 0 { 4.0 } else { 7.0 }, 3.0);
            }
        }
        for a in 0..7 {
            let f = a as f64;
            let yy = y - 18.0 - (95.0 + 20.0 * rnd(f * 3.0 + n as f64)) * u + 190.0 * u * u;
            if u < 1.0 && yy < 200.0 {
                coin(w, HOLE[n] + (f - 3.0) * (8.0 + 22.0 * u), yy, t + f / 8.0, 1.5);
            }
        }
        stone(w, LEFT[n], y - 14.0);
    }
}
/// The bell, on a beam between two posts.
fn bell(w: &mut Px, t: f64, y: f64) {
    let swing = if t > BELL { ((t - BELL) * 10.0).sin() * 7.0 * (-0.9 * (t - BELL)).exp() } else { 0.0 };
    for q in [-46.0, 46.0] {
        w.rect(BELL_X + q - 3.0, y - 12.0, 6.0, 74.0, 0x8A5A34);
        w.rect(BELL_X + q - 3.0, y - 12.0, 2.0, 74.0, 0xD8A668);
        bricks(w, BELL_X + q - 7.0, y + 60.0, 14.0, 10.0, BRICK);
    }
    w.rect(BELL_X - 52.0, y - 14.0, 104.0, 6.0, 0x8A5A34);
    w.rect(BELL_X - 52.0, y - 14.0, 104.0, 2.0, 0xD8A668);
    for i in 0..11 {
        let x = BELL_X - 54.0 + i as f64 * 10.0;
        w.rect(x, y - 20.0, 8.0, 5.0, 0xE8503C);
        w.rect(x, y - 20.0, 8.0, 1.0, 0xFF9A84);
    }
    w.rect(BELL_X - 2.0, y - 8.0, 4.0, 4.0, 0x6E4A2A);
    let tn = tones(0xE8A92B);
    for j in 0..26 {
        let f = j as f64;
        let q = if j < 4 { 4.0 + f * 1.6 } else if j < 20 { 10.0 + f * 0.32 } else { 16.0 + (f - 20.0) * 1.1 };
        let (x, y) = (BELL_X + swing * f / 26.0, y - 5.0 + f);
        w.rect(x - q, y, 2.0 * q, 1.0, if j > 22 { tn[1] } else { tn[2] });
        for (a, wide, c) in [(-q, 1.0, tn[0]), (2.0 - q, 3.0, tn[4]), (5.0 - q, q * 0.5, tn[3]), (q * 0.45, q * 0.5, tn[1]), (q - 1.0, 1.0, tn[0])] {
            w.rect(x + a, y, wide, 1.0, c);
        }
    }
    w.disc(BELL_X + swing * 1.35, y + 23.0, 3.4, 0x6E4A2A);
}
/// The messages in their rows, and in bits once they're hit.
fn words(t: f64, _: &Cx, g: &mut G) {
    for n in (0..4).rev() {
        let (i, foot0, _) = row(n);
        let (k, u, f) = (sorted(t), t - HITS[n], n as f64);
        g.with(|g| {
            g.shift(SIDE[n] * k * CP, ((foot(n) - 2.0 - foot0) * k + cam(t)) * CP);
            if u < 0.0 {
                g.msg(i);
            } else if u < 0.95 {
                pieces(g, i, (7, 2), 340.0, |a, b, _| {
                    let (a, b) = (a as f64, b as f64);
                    let d = a - ((HOLE[n] - 3.0) / 118.0 * 7.0 - 0.5 - SIDE[n] / 118.0 * 7.0);
                    let q = rnd(a * 3.0 + b * 7.0 + f);
                    Piece { at: ((d * 46.0 + (q - 0.5) * 50.0) * u, -(150.0 + 120.0 * rnd(a + b * 9.0 + f * 3.0) - 26.0 * d.abs()) * u + 620.0 * u * u), turn: (d * 1.1 + (q - 0.5) * 5.0) * u, size: 1.0, a: 1.0 - ease((u - 0.6) / 0.35) }
                });
            }
        });
    }
    g.empty(ease((t - END - 0.55) / 0.5));
}

// --------------------------------------------------------------------------------- the others ---

/// Where the one who runs along the text box is.
fn runner(t: f64) -> f64 {
    keys(t, &[(1.7, 24.0), (2.7, 128.0), (2.95, 128.0), (3.95, 24.0), (4.15, 24.0), (5.15, 112.0)])
}
/// Where the cloud with the basket is.
fn basket_at(t: f64) -> (f64, f64) {
    (140.0 + 3.0 * (t * 1.3).sin(), 150.0 + 4.0 * (t * 1.9).sin())
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let n = cx.others();
    for (i, q) in l.iter_mut().enumerate() {
        let (c, late) = (CLOTHES[i], i as f64 * 0.1);
        let off = if i > 0 { 6.6 } else { 7.1 };
        let w = keys(t, &[(1.0 + late, 0.0), (1.3 + late, 1.0), (off, 1.0), (off + 0.35, 0.0)]);
        q.e.open = q.e.open.max(0.1);
        let mut runs = None;
        match i {
            0 => {
                let run = cl((runner(t + 0.03) - runner(t)).abs() * 1.5);
                let k = keys(t, &[(0.75, 0.0), (1.55, 1.0), (7.1, 1.0), (7.95, 0.0)]);
                let mut up = HITS.iter().map(|h| 17.0 * hill(t, h + 0.42, h + 0.92)).fold(0.0, f64::max);
                if t > BELL {
                    up = 11.0 * ((t - BELL) * 6.0).sin().abs() * keys(t, &[(BELL + 0.1, 0.0), (BELL + 0.3, 1.0), (6.6, 1.0), (6.9, 0.0)]);
                }
                runs = Some(up > 2.0 || run > 0.3 && (t * 26.0).sin() > 0.0);
                place(q, cx, i, w, k, (runner(t), 188.0 - STAND * 0.88 - up - 1.4 * run * (t * 13.0).sin().abs()), 0.5, 10.0);
            }
            1 => {
                place(q, cx, i, w, keys(t, &[(1.0, 0.0), (1.9, 1.0), (6.2, 1.0), (7.1, 0.0)]), basket_at(t), 0.5, 0.0);
                q.e.y -= HITS.iter().map(|h| 8.0 * hill(t, h + 0.5, h + 0.75)).sum::<f64>();
            }
            _ => {
                sit(q, cx, i, w);
                q.e.y -= HITS.iter().enumerate().filter(|(h, _)| h % (n - 2) == i - 2).map(|(_, h)| 16.0 * hill(t, h + 0.5, h + 0.8)).sum::<f64>();
            }
        }
        wearing(q, w, |p, x, y| gear::face(p, x, y, 33.0), move |p, x, y, u| {
            if let Some(air) = runs {
                body(p, (x, y), c, air);
            }
            p.stamp(&gear::acorn(blend(0xC98A3A, c, 0.35)), x, y + 1.0 - u);
            gear::leaf(p, x + 4.0, y - 27.0 - u, GRASS);
        });
    }
    if n > 1 && t > 1.0 && t < 7.6 {
        let (x, y) = basket_at(t);
        l.push(Actor::prop(Spot { x: x * CP, y: y * CP, s: FULL }, Box::new(move |p| basket(p, t))));
    }
}
/// A cloud with a basket on it, which fills with coins.
fn basket(x: &mut Px, t: f64) {
    x.alpha(keys(t, &[(1.1, 0.0), (1.8, 1.0), (6.9, 1.0), (7.4, 0.0)]));
    cloud(x, 80.0, 97.0, 0.8);
    for j in 0..9 {
        let (f, v) = (j as f64, 13.0 - j as f64 * 0.5);
        x.rect(80.0 - v, 86.0 + f, 2.0 * v, 1.0, if j % 2 > 0 { 0xB07A48 } else { 0x8A5A34 });
        let mut a = -v;
        while a < v {
            x.rect(80.0 + a + (j % 2) as f64 * 2.0, 86.0 + f, 2.0, 1.0, 0xD8A668);
            a += 4.0;
        }
    }
    x.rect(66.0, 85.0, 28.0, 2.0, 0xD8A668);
    let mut a = 0.0;
    while a < ((t - 2.1) * 1.6).clamp(0.0, 6.0) {
        coin(x, 71.0 + a * 3.6, 84.0 - (a % 2.0) * 2.0, 0.0, 0.8);
        a += 1.0;
    }
}
/// The brick that falls to each hit and is headed in two, the coins that fly to the basket and up to the shelf, and fireworks.
fn over_team(t: f64, cx: &Cx, g: &mut G) {
    let (n, down) = (cx.others(), cam(t));
    tall(g, |f| {
        for (k, h) in HITS.into_iter().enumerate() {
            let (s, x, v) = (k as f64, runner(h + 0.67), (t - h - 0.67) / 0.75);
            f.burst(t, h + 0.67, (x, 142.0), 10, 34.0, &[PURE, GOLD], 0.4, 30.0, s * 5.0);
            if v > 0.0 && v < 1.0 {
                for a in [-1.0, 1.0] {
                    rubble(f, x + a * 26.0 * v - 3.0, 142.0 - 34.0 * (PI * v * 0.8).sin() + 30.0 * v * v, 6.0, 3.0);
                }
            } else if v > -0.6 && v <= 0.0 {
                rubble(f, x - 5.0, 142.0 + v * 70.0, 10.0, 4.0);
            }
            let from = (HOLE[k], foot(k) + down);
            if n > 2 {
                let (to, u) = (cx.seats[2 + k % (n - 2)].x / CP, (t - h - 0.05) / 0.55);
                for j in 0..3 {
                    let v = u * 1.2 - j as f64 * 0.1;
                    if u > 0.0 && u < 1.0 && v > 0.0 && v < 1.0 {
                        coin(f, mix(from.0, to, v), mix(from.1 - 10.0, -15.0, v) - 26.0 * (PI * v).sin(), t + j as f64 / 8.0, 1.2);
                    }
                }
                f.burst(t, h + 0.6, (to, -6.0), 14, 26.0, &[GOLD, PURE], 0.45, 20.0, s * 9.0);
            }
            let u = (t - h - 0.15) / 0.5;
            if n > 1 && u > 0.0 && u < 1.0 {
                for j in 0..2 {
                    coin(f, mix(from.0 + 12.0, 140.0, u), mix(from.1 - 20.0, 156.0, u) - 24.0 * (PI * u).sin() - j as f64 * 7.0, t + j as f64 / 8.0, 1.2);
                }
            }
        }
        for i in 2..n {
            for j in 0..2 {
                f.burst(t, BELL + 0.2 + (i - 2) as f64 * 0.12 + j as f64 * 0.4, (cx.seats[i].x / CP, -14.0), 24, 46.0, &[OWN[i], PURE, GOLD], 0.8, 50.0, (i * 17 + j) as f64);
            }
        }
    });
}
