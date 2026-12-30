//! Suit Up: while it thinks, living armour creeps round the edge of the box and closes over everybody. The answer lands with a
//! blow, the blades swing out, and it all folds away again. One of the others hammers the last plates on, one can't keep its
//! helmet up, and one is ticklish.

use super::bits::*;
use super::t01::{WEAR, boom, fits, lane, paw, sit, spin, steps, upto};
use super::*;
use crate::grp::update::Noise::*;
use std::rc::Rc;

/// The answer lands, the blades come out, and the armour goes away.
const LAND: f64 = 5.3;
const SWING: f64 = 5.55;
const FOLD: f64 = 7.1;
const RED: C = 0x9C2B45;
const ORB: C = 0xE8B04A;
const HOT: C = 0xE8705A;
/// The skin under the plates, and the pale horn of their spikes.
const UNDER: Tones = [0x050409, 0x0D0B14, 0x171422, 0x241F33, 0x37304A];
const HORN: C = 0xC8BFA8;

pub const SCENE: Scene = Scene {
    id: "T3",
    name: "Suit Up",
    when: When::Think,
    len: |_| 9.4,
    wait: Some((3.65, 4.35)),
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    shake: |t| jolt(t, LAND, 3.0, 7.0) + jolt(t, SWING + 0.12, 1.6, 8.0),
    shelf: Some(shelf),
    shelf_front: Some(|t, cx, x| {
        if (0.4..=8.8).contains(&t) {
            x.shift(0.0, 35.0);
            rim(t, cx, x);
        }
    }),
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![];
    for a in upto(10.0).map(|i| (i * 0.48 + 0.8) * 1000.0) {
        l.extend([(a, 70.0, 55.0, 110.0, 0.2, Sine), (a + 130.0, 60.0, 48.0, 90.0, 0.12, Sine)]);
    }
    l.extend(upto(22.0).map(|i| (900.0 + i * 125.0, 500.0 + rnd(i) * 900.0, 260.0 + rnd(i + 5.0) * 300.0, 45.0, 0.05 + 0.03 * rnd(i), Hiss)));
    l.extend(boom(2.55, 0.2));
    l.extend(boom(LAND, 0.3));
    l.extend(upto(4.0).map(|i| (SWING * 1000.0 + i * 70.0, 2600.0 + i * 400.0, 4200.0, 150.0, 0.09, Sine)));
    l.extend([(SWING * 1000.0, 1800.0, 300.0, 300.0, 0.16, Hiss), (FOLD * 1000.0, 900.0, 300.0, 500.0, 0.1, Hiss)]);
    l.extend(bing(5.9));
    l.extend(upto(12.0).map(|i| (7150.0 + i * 85.0, 900.0 - i * 40.0, 400.0, 45.0, 0.06, Hiss)));
    l.extend(pop(8.45));
    l
}
/// How brightly the armour's heart glows, on this clock.
fn beat(c: f64) -> f64 {
    (c * 6.6).sin().max(0.0).powi(5)
}
/// The same all through the story.
fn glow(t: f64, c: f64) -> f64 {
    if t < LAND {
        beat(c)
    } else if t < FOLD {
        0.7 + 0.3 * (t * 6.0).sin()
    } else {
        0.3
    }
}
/// How far round the box the plates have come (a little over 1: all the way).
fn front(t: f64) -> f64 {
    keys(t, &[(0.7, 0.0), (3.5, 1.15), (FOLD, 1.15), (8.35, 0.0)])
}
/// How far in the armour holds the chat.
fn inset(t: f64) -> f64 {
    keys(t, &[(1.5, 0.0), (2.9, 1.0), (7.2, 1.0), (8.2, 0.0)])
}

// ---- pieces of armour
fn deep(c: C) -> Tones {
    tones(dark(c, 0.38))
}
fn skin() -> Rc<Pic> {
    pic("t3face", 60, 60, (30.0, 24.0), |x| x.plate(0.0, 0.0, &[(-19.0, -14.0), (19.0, -14.0), (22.0, 0.0), (16.0, 15.0), (6.0, 22.0), (-6.0, 22.0), (-16.0, 15.0), (-22.0, 0.0)], &UNDER))
}
/// The helmet round the eyes, with a spike this high.
fn mask(x: &mut Px, c: C, foot: f64, tip: f64) {
    let (t, d, horn) = (tones(c), deep(c), tones(HORN));
    x.plates_by(0.0, 0.0, &[(0.0, -24.0), (9.0, -23.0), (17.0, -16.0), (22.0, -6.0), (21.0, -3.0), (12.0, -10.0), (4.0, -5.0), (0.0, -3.0)], &t, 0.5, 0.3);
    x.plates(0.0, 0.0, &[(3.0, -23.0), (8.0, -22.5), (14.0, -15.0), (16.0, -9.5), (11.0, -11.0), (5.0, -8.0)], &d);
    x.plates(0.0, 0.0, &[(21.0, -4.0), (24.0, 3.0), (21.0, 13.0), (13.0, 20.0), (10.0, 17.0), (16.0, 9.0), (18.0, 2.0)], &t);
    x.plates(0.0, 0.0, &[(22.0, 2.0), (26.0, 5.0), (23.0, 14.0), (19.0, 16.0)], &horn);
    x.plate(0.0, 0.0, &[(-3.0, -6.0), (3.0, -6.0), (4.0, 6.0), (6.0, 10.0), (-6.0, 10.0), (-4.0, 6.0)], &d);
    x.plates(0.0, 0.0, &[(0.0, 10.0), (8.0, 8.0), (14.0, 13.0), (12.0, 19.0), (5.0, 25.0), (0.0, 25.0)], &t);
    for i in upto(3.0) {
        x.rect(-7.0 + i, 12.0 + i * 3.2, 5.0 - i, 1.0, UNDER[0]);
        x.rect(3.0, 12.0 + i * 3.2, 5.0 - i, 1.0, UNDER[0]);
    }
    x.plate(0.0, 0.0, &[(-3.0, -10.0), (-2.0, foot), (0.0, tip), (2.0, foot), (3.0, -10.0)], &horn);
}
fn small_helmet(c: C) -> Rc<Pic> {
    pic(&format!("t3hm{c}"), 80, 80, (40.0, 40.0), |x| mask(x, c, -22.0, -31.0))
}
fn horned_helmet() -> Rc<Pic> {
    pic("t3helm", 120, 100, (60.0, 45.0), |x| {
        x.plates(0.0, 0.0, &[(17.0, -11.0), (29.0, -15.0), (38.0, -29.0), (36.0, -14.0), (29.0, -5.0), (21.0, -3.0)], &deep(RED));
        x.plates(0.0, 0.0, &[(20.0, -6.0), (29.0, -8.0), (36.0, -14.0), (33.0, -3.0), (24.0, 3.0)], &tones(RED));
        mask(x, RED, -24.0, -40.0);
    })
}
fn blade() -> Rc<Pic> {
    pic("t3blade", 70, 30, (6.0, 15.0), |x| {
        x.plate_by(0.0, 0.0, &[(0.0, -4.0), (16.0, -9.0), (38.0, -8.0), (60.0, 3.0), (36.0, 1.0), (18.0, 5.0), (0.0, 5.0)], &tones(HORN), 0.5, 0.5);
        x.plate(0.0, 0.0, &[(-5.0, -6.0), (7.0, -7.0), (10.0, 0.0), (7.0, 7.0), (-5.0, 6.0)], &tones(RED));
        x.disc(1.0, 0.0, 2.4, 0x050409);
        x.disc(1.0, 0.0, 1.6, ORB);
    })
}
/// The glowing stone in it, `v` bright.
fn orb(x: &mut Px, px: f64, py: f64, rad: f64, v: f64) {
    x.disc(px, py, rad + 2.0, 0x050409);
    x.disc(px, py, rad + 1.2, HORN);
    x.disc(px, py, rad, blend(0x3A1A08, ORB, 0.25 + 0.75 * v));
    x.rect(px - rad * 0.6, py - rad * 0.6, (rad * 0.6).max(1.0), (rad * 0.5).max(1.0), light(ORB, 0.4 + 0.6 * v));
}
/// A plate that's only `k` grown, about this point of its own.
fn grown<const N: usize>(l: [(f64, f64); N], k: f64, x: f64, y: f64) -> [(f64, f64); N] {
    l.map(|(a, b)| (x + (a - x) * k, y + (b - y) * k))
}

// ---- round the box
/// How far above the header the box goes on.
fn above(cx: &Cx) -> f64 {
    if cx.team { 35.0 } else { 0.0 }
}
/// The way round the box from the corner where the leader is: down the right side, or (`left`) along the top and down the left.
/// `s` 0 to 1 ends in the middle at the bottom. The place, and which way is inwards.
fn path(cx: &Cx, left: bool, s: f64) -> (f64, f64, f64, f64) {
    let up = above(cx);
    let high = 214.0 + up;
    if !left {
        let q = s * (high + 80.0);
        return if q < high { (160.0, q - up, -1.0, 0.0) } else { (160.0 - (q - high), high - up, 0.0, -1.0) };
    }
    let q = s * (160.0 + high + 80.0);
    if q < 160.0 {
        (160.0 - q, -up, 0.0, 1.0)
    } else if q < 160.0 + high {
        (0.0, q - 160.0 - up, 1.0, 0.0)
    } else {
        (q - 160.0 - high, high - up, 0.0, -1.0)
    }
}
/// Two threads of the living stuff in the armour: a dark one with a lighter one on it.
fn sinew(x: &mut Px, px: f64, py: f64, w: f64, light: bool) {
    x.rect(px, py, w + 0.6, w + 0.6, 0x4E1226);
    x.rect(px, py, (w - 0.6).max(1.0), 1.0, if light { 0xD9486A } else { 0xA23A4C });
}
fn rim(t: f64, cx: &Cx, m: &mut Px) {
    // the tendrils go first
    let far = keys(t, &[(0.4, 0.0), (3.1, 1.0), (FOLD + 0.1, 1.0), (8.6, 0.0)]);
    let up = above(cx);
    for left in [true, false] {
        let long = if left { 454.0 } else { 294.0 } + up;
        for n in 0..4 {
            let (f, reach) = (n as f64, far * (1.0 - 0.05 * n as f64));
            let way = if n % 2 == 1 { 1.0 } else { -1.0 };
            let many = r(reach * long);
            for i in upto(many) {
                let s = i / long;
                let (x, y, nx, ny) = path(cx, left, s);
                let thick = cl((reach - s) * 9.0);
                let room = if !(46.0..=187.0).contains(&y) {
                    0.5
                } else if left {
                    0.8
                } else {
                    1.9
                };
                let off = (2.0 + f * 1.1 + (2.0 + f * 0.7) * (i * 0.11 + f * 1.9 + cx.c * 1.7 * way).sin() + 1.2 * (i * 0.31 + f).sin()) * room;
                let w = 1.0 + 1.6 * thick;
                sinew(m, x + nx * off - w / 2.0, y + ny * off - w / 2.0, w, n % 2 == 1);
            }
        }
        if far > 0.02 && far < 0.99 && r(far * long) > 3.0 {
            // (feelers at their tip)
            let (x, y, nx, ny) = path(cx, left, far);
            let (x, y) = (x + nx * 4.0, y + ny * 4.0);
            for q in upto(5.0) {
                let (s, c) = (q * 1.25 + t * 3.0).sin_cos();
                m.line(x, y, x + c * 6.0, y + s * 6.0, 0xD9486A);
            }
        }
    }
    // then the plates
    for (left, many) in if cx.team { [(false, 23), (true, 35)] } else { [(false, 21), (true, 32)] } {
        for i in 0..many {
            let s = (i as f64 + 0.5) / many as f64;
            let k = ease((front(t) - s) / 0.13);
            if k <= 0.0 {
                continue;
            }
            let (x, y, nx, ny) = path(cx, left, s);
            let odd = i % 3 == 1;
            let h = if odd { 4.0 } else { 4.8 };
            let shape = if nx != 0.0 {
                [(0.0, -7.5), (h, -6.0), (h, 4.0), (h - 2.0, 8.0), (0.0, 8.0)].map(|(a, b)| (a * nx, b))
            } else {
                [(-7.5, 0.0), (-6.0, h), (4.0, h), (8.0, h - 2.0), (8.0, 0.0)].map(|(a, b)| (a, b * ny))
            };
            m.plate(r(x), r(y), &grown(shape, k, 0.0, 0.0), &plate_col(k, odd));
        }
    }
}
/// Glowing hot while it still grows.
fn plate_col(k: f64, odd: bool) -> Tones {
    if k < 0.8 {
        tones(HOT)
    } else if odd {
        deep(RED)
    } else {
        tones(RED)
    }
}
/// The dark skin that fills in behind the words, with its veins.
fn hide(b: &mut Px, t: f64, c: f64) {
    let k = inset(t);
    if k <= 0.0 {
        return;
    }
    for j in steps(44.0, 189.0, 1.0) {
        let w = (6.0 + 4.0 * (j * 0.13).sin() + 3.0 * (j * 0.31).sin()) * k;
        b.rect(0.0, j, 8.0 + w, 1.0, 0x1C1424);
        b.rect(152.0 - w, j, 8.0 + w, 1.0, 0x1C1424);
    }
    for i in upto(16.0) {
        for q in upto(22.0 * k) {
            let y = 48.0 + i * 9.0 + 3.0 * (q * 0.3 + i + c * 1.5).sin();
            let col = blend(0x4A1A2C, PAPER, q / 22.0);
            b.dot(q, y, col);
            b.dot(159.0 - q, y, col);
        }
    }

    if t > LAND {
        let col = blend(PAPER, 0x4A1C30, 0.75 * ((t - LAND) * 4.0).min(1.0) * k);
        for i in upto(34.0) {
            let a = i / 34.0 * TAU + t * 0.12;
            for far in steps(52.0, 150.0, 2.0) {
                b.rect(64.0 + a.cos() * far, 128.0 + a.sin() * far, if i % 2.0 != 0.0 { 2.0 } else { 1.0 }, 1.0, col);
            }
        }
    }
}
/// Ribs down both sides of the chat, the bars above and below it, and the big stone at the bottom.
fn cage(l: &mut Layers, t: f64, cx: &Cx, bright: f64) {
    let (fr, up) = (front(t), above(cx));
    let m = &mut l.m;
    for i in 0..8 {
        let f = i as f64;
        for left in [false, true] {
            let s = if left { (212.0 + up + f * 18.0) / (454.0 + up) } else { (up + 52.0 + f * 18.0) / (294.0 + up) };
            let k = ease((fr - s - 0.06) / 0.14);
            if k <= 0.0 {
                continue;
            }
            let (x, y, way) = if left { (0.0, 46.0 + f * 18.0, k) } else { (160.0, 46.0 + f * 18.0, -k) };
            let spike = if left { [(4.0, 3.0), (11.0, -1.0), (9.0, 5.0), (6.0, 11.0)] } else { [(4.0, 3.0), (16.0, -2.0), (13.0, 5.0), (7.0, 12.0)] };
            let w = if left { (6.0, 8.0, 6.0) } else { (7.0, 11.0, 7.0) };
            m.plate(x, y, &spike.map(|(a, b)| (a * way, b)), &tones(HORN));
            m.plate_by(x, y, &[(0.0, 0.0), (w.0, 0.0), (w.1, 8.0), (w.2, 17.0), (0.0, 17.0)].map(|(a, b)| (a * way, b)), &plate_col(k, i % 2 == 1), 0.5, 0.3);
            if i % 2 == 0 {
                m.rect(if left { 3.0 } else { 156.0 }, y + 5.0, 1.0, 8.0 * k, blend(0x3A1A08, ORB, bright));
            }
        }
    }
    for i in 0..10 {
        let f = i as f64;
        for (y, from) in [(44.0, 0.35 - f / 9.0 * 0.2), (189.0, 0.75 + 0.2 * (1.0 - (f - 4.5).abs() / 9.0 * 2.0))] {
            let k = ease((fr - from) / 0.12);
            if k > 0.0 {
                m.plate(f * 16.0, y, &grown([(0.0, -2.5), (16.0, -2.5), (15.0, 2.5), (1.0, 2.5)], k, 8.0, 0.0), &if i % 2 == 1 { tones(RED) } else { deep(RED) });
            }
        }
    }
    let k = ease((fr - 0.98) / 0.12);
    if k > 0.0 {
        m.plate_by(80.0, 189.0, &grown([(-18.0, 0.0), (-9.0, -7.0), (9.0, -7.0), (18.0, 0.0), (9.0, 7.0), (-9.0, 7.0)], k, 0.0, 0.0), &tones(RED), 0.5, 0.4);
        m.plate(80.0, 189.0, &grown([(-11.0, 0.0), (-6.0, -5.0), (6.0, -5.0), (11.0, 0.0), (6.0, 5.0), (-6.0, 5.0)], k, 0.0, 0.0), &tones(HORN));
        orb(m, 80.0, 189.0, 3.6 * k, bright);
        if t < LAND {
            for i in [0.0, 0.5] {
                let u = (cx.c * 1.05 + i) % 1.0;
                l.b.ring_by(80.0, 189.0, (12.0 + 66.0 * u, 12.0 + 66.0 * u), blend(0xA83A52, PAPER, u), 2.0);
            }
        }
    }
}
/// The blades at the edges: three on the right, and two that cross at the bottom.
fn blades(m: &mut Px, t: f64) {
    if t <= SWING || t >= FOLD + 0.2 {
        return;
    }
    let out = |i: f64| keys(t, &[(SWING + i * 0.05, 0.0), (SWING + 0.16 + i * 0.05, 1.12), (SWING + 0.32 + i * 0.05, 1.0), (FOLD - 0.15, 1.0), (FOLD + 0.2, 0.0)]);
    for (i, (x, y, s, a)) in [(153.0, 82.0, 0.62, 0.35), (153.0, 112.0, 0.62, 0.1), (153.0, 146.0, 0.66, -0.1)].into_iter().enumerate() {
        spin(m, &blade(), x, y, mix(-1.5, a, out(i as f64)), s, -1.0);
    }
    for (x, way) in [(7.0, 1.0), (153.0, -1.0)] {
        spin(m, &blade(), x, 184.0, way * mix(-1.55, -0.36, out(3.0)), 1.02, way);
    }
    let u = (t - SWING - 0.35) / 0.5;
    if u > 0.0 && u < 1.0 {
        for x in [30.0 + 34.0 * u, 130.0 - 34.0 * u] {
            m.spark(x, 172.0 - 12.0 * u, r(4.0 * (u * PI).sin()), 0xFFFFFF);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if !(0.4..=8.8).contains(&t) {
        return;
    }
    hide(&mut l.b, t, cx.c);
    rim(t, cx, &mut l.m);
    cage(l, t, cx, glow(t, cx.c));
    blades(&mut l.m, t);
    l.m.burst(t, LAND, (72.0, 130.0), 34, 70.0, &[0xFFE0A0, 0xD9707A, 0xFFFFFF], 0.6, 30.0, 4.0);
    let u = (t - LAND) / 0.6;
    if u > 0.0 && u < 1.0 {
        l.b.ring_by(72.0, 130.0, (100.0 * u, 46.0 * u), blend(ORB, PAPER, u), 2.0);
    }
}
/// Tendrils creep along the shelf from seat to seat.
fn shelf(t: f64, cx: &Cx, x: &mut Px) {
    if !(0.5..=8.5).contains(&t) {
        return;
    }
    let from = cx.home.x / CP;
    let far = cx.seats.iter().map(|s| s.x).fold(cx.home.x, f64::min) / CP - 6.0;
    let to = mix(from, far, keys(t, &[(0.6, 0.0), (2.4, 1.0), (7.3, 1.0), (8.4, 0.0)]));
    for n in 0..4 {
        let (f, way) = (n as f64, if n % 2 == 1 { 1.0 } else { -1.0 });
        for px in upto(from - to - f * 3.0).map(|i| from - i) {
            let w = 1.0 + 1.2 * cl(1.0 - (px - to) / 14.0);
            let y = 34.0 + (2.0 + f) * (px * 0.13 + f * 1.9 + cx.c * 1.6 * way).sin() + (px * 0.37 + f).sin();
            sinew(x, px, y, w, n % 2 == 1);
        }
    }
}

/// The chat shrinks a little inside the armour. Three dots wait where the answer is going to be, and it drops onto them.
fn words(t: f64, cx: &Cx, g: &mut G) {
    let k = inset(t);
    g.shift(21.0 * k, 13.0 * k);
    g.scale(1.0 - 0.07 * k, 1.0 - 0.07 * k);
    (0..3).for_each(|i| g.msg(i));
    if t < LAND + 0.05 {
        g.with(|g| {
            g.alpha(keys(t, &[(0.3, 0.0), (0.7, 1.0), (LAND - 0.15, 1.0), (LAND + 0.05, 0.0)]));
            g.round(12.0, 336.0, 32.0, 32.0, 7.0, Some(0), Some((0x34363F, 1.0)));
            g.oval(23.0, 352.0, 3.0, 5.0, 0xFFFFFF);
            g.oval(33.0, 352.0, 3.0, 5.0, 0xFFFFFF);
            for i in upto(3.0) {
                let v = 0.5 + 0.5 * (cx.c * 6.0 - i * 1.1).sin();
                g.oval(63.0 + i * 15.0, 366.0 - 3.0 * v, 4.0 + v, 4.0 + v, blend(0x5A2436, 0xFF6B7E, v));
            }
        });
    }
    let q = keys(t, &[(LAND - 0.16, 0.0), (LAND, 1.0)]);
    g.alpha(q * 1.6);
    g.about(180.0, 370.0, 0.0, mix(1.5, 1.0, q));
    g.msg(3);
}

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let k = keys(t, &[(0.55, 0.0), (1.4, 1.0), (8.05, 1.0), (8.75, 0.0)]);
    let (x, y) = if cx.team { (372.0, 114.0) } else { (346.0, 100.0) };
    let mut e = EYES;
    let suit = if t < FOLD { ease((t - 1.35) / 1.15) } else { 1.0 - ease((t - 7.55) / 0.55) };
    e.open = 1.0 - 0.8 * bump(t, 2.2, 2.65) - 0.45 * keys(t, &[(1.5, 0.0), (1.8, 1.0), (2.2, 1.0), (2.5, 0.0)]);
    e.x += keys(t, &[(2.8, 0.0), (3.0, -9.0), (3.6, -9.0), (3.9, 7.0), (4.4, 7.0), (4.7, -9.0), (5.9, -9.0), (6.2, 0.0)]);
    e.y += 5.0 * keys(t, &[(4.7, 0.0), (5.0, 1.0), (5.8, 1.0), (6.0, 0.0)]);
    e.blink(t, 3.75);
    e.joyful(t, 6.05, 7.0, 0.0);
    e.blink(t, 8.5);

    e.size *= mix(1.0, 0.66, k);
    let mut a = Actor::at(cx.go(k, x, y, 0.75, 0.0), e, Whose::Lead);
    let (c, team) = (cx.c, cx.team);
    a.under = Some(Box::new(move |x| {
        x.grow(&skin(), 80.0, 80.0, suit * 1.1, (0.0, -14.0), 52.0, ORB);
        if t > 0.4 && t < 8.7 && suit < 0.6 {
            // before it's on, and once it's off: threads all round
            let out = keys(t, &[(0.4, 0.0), (1.2, 1.0), (8.1, 1.0), (8.65, 0.0)]);
            for i in upto(9.0) {
                let long = (20.0 + 8.0 * rnd(i)) * out;
                for far in upto(long) {
                    let w = if far < long * 0.6 { 2.0 } else { 1.0 };
                    let (s, z) = (i / 9.0 * TAU + 0.3 + 0.35 * (far * 0.22 + c * 3.0 + i).sin()).sin_cos();
                    let (px, py) = (80.0 + z * (far + 4.0), 80.0 + s * (far + 4.0) * 0.8);
                    x.rect(px, py, w + 1.0, w + 1.0, 0x4E1226);
                    x.rect(px, py, w, 1.0, if i % 2.0 != 0.0 { 0xD9486A } else { 0xA23A4C });
                }
            }
        }
    }));
    a.over = Some(Box::new(move |x| {
        let out = keys(t, &[(SWING, 0.0), (SWING + 0.16, 1.0), (FOLD - 0.1, 1.0), (FOLD + 0.15, 0.0)]);
        if out > 0.0 {
            let (up, s) = if team { (-1.15, 0.44) } else { (-0.95, 0.62) };
            for q in [-1.0, 1.0] {
                spin(x, &blade(), 80.0 + q * 22.0, 66.0, q * mix(0.4, up, out), s * out.max(0.05), q);
            }
        }
        x.grow(&horned_helmet(), 80.0, 80.0, suit, (0.0, -13.0), 56.0, ORB);
        if suit > 0.6 {
            orb(x, 80.0, 68.0, 2.6, if t < LAND { beat(c) } else { 0.8 });
        }
    }));
    a
}

// ---- the others
/// How far the hammer is swung: up to -1.1, down at 1. It's held still when the answer comes.
fn swing(t: f64, c: f64) -> f64 {
    mix(keys(stroke(c), &[(0.0, 1.0), (0.45, -1.1), (0.8, -1.1), (1.0, 1.0)]), -0.9, ease((t - LAND + 0.2) / 0.15))
}
/// How far it is from one blow (0) to the next (1).
fn stroke(c: f64) -> f64 {
    ((c - 0.238) / 0.952).rem_euclid(1.0)
}
fn hammer(x: &mut Px, t: f64, c: f64, col: C) {
    let (s, z) = (0.15 + (swing(t, c) + 1.1) / 2.1 * 1.75).sin_cos();
    let (hx, hy) = (106.0 + s * 22.0, 96.0 - z * 22.0);
    x.line_by(106.0, 96.0, hx, hy, 0x8A5A34, 3.0);
    x.line_by(hx - z * 6.0, hy - s * 6.0, hx + z * 6.0, hy + s * 6.0, 0x5C6076, 7.0);
    x.line(hx - z * 6.0, hy - s * 6.0 - 2.0, hx + z * 6.0, hy + s * 6.0 - 2.0, 0xC6CDE0);
    paw(x, 106.0, 96.0, col);
    let u = stroke(c) / 0.22;
    if t < LAND && u < 1.0 {
        for q in upto(9.0) {
            let (s, z) = (q / 9.0 * TAU).sin_cos();
            x.rect(126.0 + z * 14.0 * u, 108.0 + s * 8.0 * u - 4.0 * u, 2.0, 1.0, if q % 2.0 != 0.0 { 0xFFE0A0 } else { 0xFFFFFF });
        }
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let many = l.len();
    let c = cx.c;
    for (n, q) in l.iter_mut().enumerate() {
        // (the armour gets to the nearest first)
        let (i, col, late) = (n as f64, WEAR[n], (many - 1 - n) as f64);
        let (on, off) = (1.5 + 0.24 * late, 7.35 + 0.08 * i);
        let suit = if t < 6.5 { ease((t - on) / 0.8) } else { 1.0 - ease((t - off) / 0.5) };
        sit(q, keys(t, &[(on, 0.0), (f64::from(on) + 0.7, 1.0), (off + 0.1, 1.0), (off + 0.6, 0.0)]), fits(cx, 52.0, 0.44), 0.64);
        q.e.open *= 1.0 - 0.8 * bump(t, on + 0.45, on + 0.85);
        let (mut down, mut slip) = (0.0, 0.0);
        match n {
            0 => {
                down = keys(t, &[(f64::from(on) + 0.75, 0.0), (f64::from(on) + 1.7, 1.0), (6.55, 1.0), (7.45, 0.0)]);
                lane(q, cx.seats[0], down, 224.0, 472.0, 560.0);
                q.s = mix(q.s, 0.46, down);
                if down > 0.9 && t < LAND {
                    q.y += 4.0 * beat(c);
                }
            }
            1 => {
                slip = keys(t, &[(2.95, 0.0), (3.1, 1.0), (3.5, 1.0), (3.65, 0.0), (4.35, 0.0), (4.5, 1.0), (4.9, 1.0), (5.05, 0.0)]);
                q.e.x += 8.0 * slip * (t * 22.0).sin();
                q.e.open *= mix(1.0, 0.75, slip);
            }
            2 => {
                let tickle = keys(t, &[(2.7, 0.0), (2.95, 0.999), (4.7, 0.999), (5.0, 0.0)]);
                q.e.joy = q.e.joy.max(tickle);
                if t > 2.6 && t < 5.1 {
                    q.e.x += 3.0 * (c * 31.0).sin() * (0.5 + 0.5 * (c * 2.6).sin());
                }
            }
            _ => q.e.y += 3.0 * beat(c),
        }
        q.under = Some(Box::new(move |x| x.grow(&skin(), 80.0, 80.0, suit * 1.1, (0.0, -14.0), 52.0, ORB)));
        q.over = Some(Box::new(move |x| {
            let out = keys(t, &[(SWING + 0.05 * late, 0.0), (SWING + 0.18 + 0.05 * late, 1.0), (FOLD - 0.1, 1.0), (FOLD + 0.15, 0.0)]);
            if out > 0.0 {
                for s in [-1.0, 1.0] {
                    spin(x, &blade(), 80.0 + s * 15.0, 64.0, s * mix(0.3, -1.2, out), 0.42 * out, s);
                }
            }
            x.grow(&small_helmet(col), 80.0, 80.0 + 11.0 * slip, suit, (0.0, -13.0), 50.0, ORB);
            if suit > 0.6 {
                orb(x, 80.0, 68.0 + 11.0 * slip, 2.4, if t < LAND { beat(c) } else { 0.8 });
            }
            if slip > 0.05 {
                for px in [54.0, 106.0] {
                    paw(x, px, 90.0 + 5.0 * slip, col);
                }
            }
            if n == 0 && down > 0.55 {
                hammer(x, t, c, col);
            }
        }));
    }
}
