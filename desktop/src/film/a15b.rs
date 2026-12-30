//! Burst Pipe: a build has failed. A drip, a finger on it, another drip, and then all of it at once. The chat fills up with the
//! checks bobbing past, till the leader dives and pulls the plug. The others hold a finger on it, bail, swim, and bring a plunger.

use super::a04::idle;
use super::a07c::{Trip, awake, dress, scenery, see, trim, watch};
use super::a07d::stamp_by;
use super::a09::{path, slab};
use super::a11c::peaked;
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

/// The first drip, a finger on it; the second, a finger on that; and it bursts.
const DRIP: [(f64, f64); 2] = [(0.95, 1.5), (1.85, 2.3)];
const BURST: f64 = 2.55;
const STAY: (f64, f64) = (5.15, 5.2);
const PRESS: f64 = 5.7;
const PULL: f64 = 6.35;
/// Where the pipe leaks, in squares across.
const JOINTS: [f64; 2] = [44.0, 116.0];
const COPPER: Tones = [0x5A2A14, 0x8A4420, 0xC46A34, 0xE8935A, 0xFFD0A0];
const DROP: C = 0x8CC4F2;

pub const SCENE: Scene = Scene {
    id: "A15B",
    name: "Burst Pipe",
    when: When::Failed,
    len: |_| 8.8,
    wait: Some(STAY),
    read: 2.9,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = [1100.0, 1300.0].map(|a| (a, 1100.0, 500.0, 60.0, 0.14, Sine)).to_vec();
        l.extend(pop(DRIP[0].1));
        l.extend([2000.0, 2180.0].map(|a| (a, 1200.0, 560.0, 60.0, 0.14, Sine)));
        l.extend(pop(DRIP[1].1));
        l.extend([(2450.0, 120.0, 180.0, 120.0, 0.12, Square), (BURST * 1000.0, 500.0, 1400.0, 1600.0, 0.17, Hiss)]);
        l.extend(thud(BURST));
        l.push((4200.0, 240.0, 300.0, 300.0, 0.05, Sine));
        l.extend(pop(PRESS));
        l.extend([(PULL * 1000.0, 200.0, 600.0, 120.0, 0.2, Sine), (6500.0, 500.0, 110.0, 900.0, 0.12, Sine), (7450.0, 130.0, 90.0, 160.0, 0.14, Square), (7650.0, 1100.0, 500.0, 60.0, 0.12, Sine)]);
        l
    },
    sample: || Said::new("BUILD FAILED", "DeskBudai: 3 of 14 checks failed", &["Open", "Later"], true),
    paint,
    words: |t, cx, g| {
        let (k, l) = (mix(1.0, if t < BURST { 0.55 } else { 0.2 }, on(t)), level(t) * CP);
        for i in 0..4 {
            // (they float once the water has got to them)
            let (n, y) = (i as f64, g.place(i).1);
            let wet = if t > BURST && t < 7.4 { cl((y + 60.0 - l) / 60.0 + 0.4) } else { 0.0 };
            g.with(|g| {
                g.alpha(k);
                g.shift(3.0 * (cx.c * 1.7 + n).sin() * wet.min(0.2) * 5.0, 4.0 * (cx.c * 2.4 + n).sin() * wet);
                g.msg(i);
            });
        }
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        fingers(t, cx, g);
        see(t, cx, g, (2.62, 6.0), (STAY.1, PRESS));
    }),
    shake: |t| jolt(t, BURST, 4.0, 5.0),
    ..USUAL
};

fn on(t: f64) -> f64 {
    keys(t, &[(0.05, 0.0), (0.6, 1.0), (7.4, 1.0), (8.0, 0.0)])
}
/// How far down the water stands, in squares, and its waves.
fn level(t: f64) -> f64 {
    keys(t, &[(BURST, 192.0), (4.1, 132.0), (PULL, 129.0), (7.5, 194.0)])
}
fn wave(x: f64, c: f64) -> f64 {
    1.8 * (x * 0.07 + c * 2.6).sin() + 1.1 * (x * 0.16 - c * 2.0).sin()
}

// ---- the cellar
fn bricks() -> Rc<Pic> {
    pic("a15b wall", SW, SH, (0.0, 0.0), |x| {
        for j in 0..145 {
            for i in 0..160 {
                let a = i + j / 12 % 2 * 8;
                if j % 12 == 0 || a % 16 == 0 {
                    x.dot(i as f64, 44.0 + j as f64, 0x151D28);
                } else if i % 2 == 0 {
                    x.rect(i as f64, 44.0 + j as f64, 2.0, 1.0, [0x243243, 0x273648, 0x212E3E][a as usize / 16 % 3]);
                }
            }
        }
    })
}
fn pipe() -> Rc<Pic> {
    pic("a15b pipe", 160, 60, (0.0, 0.0), |x| {
        let t = COPPER;
        let round = [t[1], t[3], t[4], t[3], t[2], t[2], t[2], t[1], t[1], t[0], t[0]];
        for px in [12.0, 138.0] {
            (0..11).for_each(|j| x.rect(px + j as f64, 0.0, 1.0, 50.0, round[j]));
        }
        (0..11).for_each(|j| x.rect(12.0, 44.0 + j as f64, 137.0, 1.0, round[j]));
        for px in [JOINTS[0], JOINTS[1], 80.0] {
            slab(x, px - 7.0, 42.0, 15.0, 15.0, &t);
            x.rect(px - 7.0, 42.0, 15.0, 2.0, t[4]);
            x.disc(px - 5.0, 49.0, 1.2, t[0]);
            x.disc(px + 5.0, 49.0, 1.2, t[0]);
        }
        slab(x, 10.0, 40.0, 15.0, 17.0, &t);
        slab(x, 136.0, 40.0, 15.0, 17.0, &t);
        // the wheel on top
        slab(x, 78.0, 34.0, 4.0, 9.0, &tones(0x8E93A8));
        for i in 0..30 {
            let (s, z) = (i as f64 / 30.0 * TAU).sin_cos();
            x.disc(80.0 + z * 9.0, 31.0 + s * 3.0, 1.6, 0xD8323F);
        }
        x.rect(72.0, 30.0, 17.0, 2.0, 0xD8323F);
    })
}
/// A check that went well, or one that didn't.
fn check(c: C, ok: bool) -> Rc<Pic> {
    pic(&format!("a15b check{c}{ok}"), 28, 16, (14.0, 8.0), |x| {
        slab(x, -12.0, -6.0, 24.0, 12.0, &tones(c));
        if ok {
            (0..3).map(f64::from).for_each(|i| x.rect(i - 4.0, i - 1.0, 1.0, 2.0, 0xFFFFFF));
            (0..5).map(f64::from).for_each(|i| x.rect(i - 1.0, 1.0 - i, 1.0, 2.0, 0xFFFFFF));
        } else {
            for i in (0..6).map(f64::from) {
                x.rect(i - 3.0, i - 3.0, 2.0, 1.0, 0xFFFFFF);
                x.rect(2.0 - i, i - 3.0, 2.0, 1.0, 0xFFFFFF);
            }
        }
    })
}
fn drip(x: &mut Px, px: f64, t: f64, (a, b): (f64, f64)) {
    if t < a || t > b {
        return;
    }
    for u in (0..3).map(|i| (t - a) * 1.6 - i as f64 * 0.34).filter(|u| *u >= 0.0) {
        let q = u % 1.0;
        x.oval(px, 102.0 + 80.0 * q * q, 1.6, 2.6, DROP);
    }
}
/// Water that shoots out this way.
fn jet(x: &mut Px, (px, y): (f64, f64), way: f64, c: f64, hard: f64, many: i32) {
    for i in 0..many {
        let n = i as f64;
        let u = (c * 2.2 + n / many as f64) % 1.0;
        let (s, z) = (way + (rnd(n) - 0.5) * 0.45).sin_cos();
        let (a, b) = (px + z * 70.0 * hard * u, y + s * 70.0 * hard * u + 90.0 * u * u);
        if b < 189.0 {
            x.rect(a, b, if u < 0.5 { 2.0 } else { 3.0 }, 2.0, if i % 3 > 0 { DROP } else { 0xE4F4FF });
        }
    }
}
fn water(x: &mut Px, t: f64, c: f64) {
    let l = level(t);
    for i in (0..9).filter(|_| t < 7.6) {
        let n = i as f64;
        let ok = ![2, 5, 7].contains(&i);
        let px = (n * 37.0 + c * (9.0 + (i % 3) as f64 * 4.0)) % 190.0 - 15.0;
        // (they go round the leader)
        let y = (l + wave(px, c) + 18.0 * (1.0 - (px - 80.0).abs() / 28.0).max(0.0)).min(183.0) + 2.0 - (i % 2) as f64;
        stamp_by(x, &check(if ok { [0x4FA36A, 0x3F8F8A, 0x4C86D8][i % 3] } else { 0xD8504A }, ok), (px, y), 0.18 * (c * 2.0 + n).sin(), (1.0, 1.0));
    }
    let deep: Vec<C> = (0..90).map(|j| blend(0x2F86C8, 0x123F74, j as f64 / 60.0)).collect();
    for i in 0..160 {
        let h = l + wave(i as f64, c) + 4.0;
        for j in r(h) as i32..189 {
            let (px, y) = (i as f64, j as f64);
            if y < h + 3.0 {
                x.dot(px, y, if y < h + 1.0 { 0xCFEBFF } else { 0x7FC0EE });
            } else {
                x.rect_a(px, y, 1.0, 1.0, deep[((y - h) as usize).min(89)], 0.62);
            }
        }
    }
    for i in (0..14).filter(|_| l < 180.0) {
        let n = i as f64;
        x.ring_by(rnd(n + 5.0) * 156.0, 189.0 - (c * 0.6 + rnd(n)) % 1.0 * (189.0 - l - 6.0), (1.5, 1.5), 0x9FD4F6, 1.0);
    }
    if t > PULL && l < 187.0 {
        let wide = 20.0 * keys(t, &[(PULL, 0.0), (6.7, 1.0), (7.4, 1.0), (7.6, 0.2)]);
        for u in (0..60).map(|i| i as f64 / 60.0) {
            let ((s, z), rad) = ((u * 14.0 - t * 12.0).sin_cos(), 3.0 + wide * u);
            x.rect(80.0 + z * rad, l + 5.0 + wave(80.0, c) + s * rad * 0.22, 2.0, 1.0, 0xE4F4FF);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, c) = (on(t), cx.c);
    scenery(&mut l.b, k, |x| x.stamp(&bricks(), 0.0, 0.0));
    if k >= 0.4 {
        let x = &mut l.m;
        let shake = if t > 2.4 && t < 4.6 { 0.9 * (t * 70.0).sin() } else { 0.0 };
        x.stamp(&pipe(), 0.0, 44.0 + shake - (1.0 - ease((k - 0.4) / 0.6)) * 70.0);
        for i in 0..2 {
            drip(x, JOINTS[i], t, DRIP[i]);
        }
        if t > BURST {
            let hard = keys(t, &[(BURST, 0.0), (BURST + 0.1, 1.0), (PULL, 1.0), (PULL + 0.4, 0.0)]);
            if hard > 0.05 {
                jet(x, (JOINTS[0] - 4.0, 100.0), 2.5, c, hard, 60);
                jet(x, (JOINTS[1] + 4.0, 100.0), 0.6, c + 0.3, hard, 60);
                jet(x, (80.0, 101.0), PI / 2.0 + 0.3 * (c * 3.0).sin(), c + 0.7, 0.6 * hard, 90);
            } else {
                drip(x, 80.0, t, (6.95, 7.9));
            }
            water(x, t, c);
        }
    }
    trim(l);
}
/// A finger on each leak (one of the others sees to the second), and the plug on its chain.
fn fingers(t: f64, cx: &Cx, g: &mut G) {
    let finger = pic("a15b finger", 12, 34, (5.0, 2.0), |x| {
        x.plate(0.0, 0.0, &[(-3.0, 0.0), (0.0, -2.0), (3.0, 0.0), (4.0, 22.0), (-4.0, 22.0)], &[0x8D86A0, 0xC6BED6, 0xF2EEF8, 0xFFFFFF, 0xFFFFFF]);
        slab(x, -5.0, 22.0, 10.0, 8.0, &tones(0x3E6FD8));
    });
    for i in 0..if cx.team { 1 } else { 2 } {
        let a = DRIP[i].1;
        let k = keys(t, &[(a - 0.2, 0.0), (a, 1.0), (BURST, 1.0), (BURST + 0.15, 0.0)]);
        g.with(|g| {
            g.alpha(k);
            g.px(&finger.px, JOINTS[i] * CP - 14.0, 282.0 + (1.0 - k) * 40.0, CP);
        });
    }
    let h = keys(t, &[(6.0, 0.0), (6.2, 1.0), (PULL, 1.0), (6.8, 0.0)]);
    if h > 0.0 {
        let y = (178.0 - 46.0 * keys(t, &[(PULL - 0.05, 0.0), (6.65, 1.0)])) * CP;
        g.with(|g| {
            g.alpha(h);
            (0..9).for_each(|i| g.rect(222.5, y - 60.0 + i as f64 * 7.0, 3.0, 4.0, 0xC6CBDA));
            g.round(206.0, y, 36.0, 16.0, 5.0, Some(0x23252D), Some((0x8E93A8, 2.0)));
        });
    }
}

// ---- the plumbers
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let s = |x, y| Spot { x, y, s: 0.56 };
    let (a, b) = DRIP[0];
    let two = if cx.team { s(68.0, 334.0) } else { s(222.0, 330.0) };
    let up = Spot { x: 224.0, y: 400.0, s: 0.58 };
    let mut p = path(t, &[(0.3, cx.home), (1.2, s(120.0, 372.0)), (b - 0.15, s(120.0, 372.0)), (b + 0.02, s(68.0, 334.0)), (1.9, s(68.0, 334.0)), (DRIP[1].1, two), (BURST, Spot { y: 332.0, ..two }), (3.2, up), (7.3, up), (8.55, cx.home)]);
    let floats = keys(t, &[(BURST + 0.1, 0.0), (3.2, 1.0), (7.2, 1.0), (7.8, 0.0)]);
    p.y = mix(p.y, ((level(t) - 1.0 + wave(80.0, cx.c)) * CP).min(470.0), floats);
    e.y -= 8.0 * keys(t, &[(a + 0.2, 0.0), (1.35, 1.0), (BURST, 1.0), (BURST + 0.2, 0.0)]);
    e.x -= 6.0 * keys(t, &[(1.15, 0.0), (1.35, 1.0), (1.8, 1.0), (2.0, 0.0)]);
    e.x += 12.0 * keys(t, &[(1.95, 0.0), (2.1, 1.0), (BURST, 1.0), (BURST + 0.2, 0.0)]);
    if !cx.team {
        e.w = 1.0 + 0.12 * bump(t, DRIP[1].1 - 0.2, BURST + 0.1);
    }
    e.size = 1.0 + 0.18 * keys(t, &[(2.42, 0.0), (BURST, 1.0), (3.1, 1.0), (3.3, 0.0)]);
    e.lid = 0.36 * keys(t, &[(3.6, 0.0), (3.85, 1.0), (5.6, 1.0), (5.8, 0.0)]);
    e.blink(t, 4.6);
    let dive = keys(t, &[(6.0, 0.0), (PULL - 0.05, 1.0), (PULL + 0.15, 0.0)]);
    e.y += 10.0 * dive;
    e.h = 1.0 - 0.3 * dive;
    e.joyful(t, PULL + 0.3, 7.0, 6.0);
    e.joyful(t, 7.6, 8.4, 6.0);
    idle(&mut e, t, cx, STAY.1, 1.6);
    let (w, ring) = (worn(t, 0.8, 7.5, 0), worn(t, 3.0, 7.0, 0));
    let mut q = Actor::at(p, e, Whose::Lead);
    q.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| x.stamp(&peaked(0x3E6FD8), 80.0, 80.0));
        don(x, &EYES, ring, |x| {
            for i in 0..80 {
                let (s, z) = (i as f64 / 80.0 * TAU).sin_cos();
                x.disc(80.0 + z * 32.0, 106.0 + s * 8.0, 5.5, if i / 7 % 2 == 1 { 0xF6F6F8 } else { 0xFFB23A });
            }
        });
    }));
    q
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    // (it's asked for moments round this one too, to smooth their way; before it has waited the waves go by those)
    let c1 = if c <= STAY.1 { t } else { c };
    // how high somebody floats here, so much deeper, but no lower than this
    let float = |x: f64, deep: f64, most: f64| ((level(t) + deep + wave(x, c1)) * CP).min(most);
    for (i, q) in l.iter_mut().enumerate() {
        let (own, late) = (HATS[i], DRIP[1].1);
        match i {
            0 => {
                let x = JOINTS[1] * CP;
                let to = (keys(t, &[(2.0, 340.0), (late - 0.05, x + 52.0), (BURST, x + 52.0), (BURST + 0.5, x + 4.0)]), keys(t, &[(2.0, 392.0), (late - 0.05, 334.0), (BURST, 334.0), (BURST + 0.5, float(JOINTS[1], 1.0, 490.0))]), 0.4);
                let (k, w) = Trip::new(0.75, 7.35, 2).go(q, cx, t, i, to);
                watch(q, k, (x, 280.0));
                q.e.y -= 6.0 * k * keys(t, &[(late - 0.2, 0.0), (late, 1.0), (BURST, 1.0), (BURST + 0.2, 0.0)]);
                q.e.size = 1.0 + 0.15 * k * keys(t, &[(BURST, 0.0), (BURST + 0.1, 1.0), (3.2, 1.0), (3.4, 0.0)]);
                dress(q, w, Some(peaked(own)), move |x| {
                    if t < BURST + 0.05 {
                        slab(x, 35.0, r(56.0 - 14.0 * keys(t, &[(late - 0.2, 0.0), (late, 1.0)])), 8.0, 24.0, &tones(0xF2C6A0));
                    }
                });
            }
            1 => {
                let (_, w) = Trip::new(0.9, 7.4, 1).go(q, cx, t, i, (44.0 + 5.0 * c.sin(), float(16.0, 3.0, 476.0), 0.36));
                dress(q, w, Some(peaked(own)), move |x| {
                    x.plate(80.0, 98.0, &[(-30.0, 0.0), (30.0, 0.0), (24.0, 28.0), (-24.0, 28.0)], &tones(0x8E93A8));
                    x.rect(49.0, 98.0, 62.0, 3.0, 0xE4E7F0);
                    for u in (0..4).filter(|_| t > BURST).map(|i| (c * 1.8 + i as f64 / 4.0) % 1.0) {
                        x.rect(112.0 + u * 9.0, 92.0 - 22.0 * (u * 3.0).sin(), 3.0, 3.0, DROP);
                    }
                });
            }
            2 => {
                let (_, w) = Trip::new(1.0, 7.4, 2).go(q, cx, t, i, (404.0 - 5.0 * (c * 1.3).sin(), float(144.0, 18.0, 500.0), 0.36));
                dress(q, w, None, move |x| snorkel(x, own));
            }
            _ => dress(q, worn(t, 0.9, 7.05, i), Some(peaked(own)), move |x| {
                let y = 6.0 * (c * 5.0).sin().abs();
                x.line_by(114.0, 112.0, 114.0, 72.0 - y, 0x8A5A2C, 3.0);
                x.plate(114.0, r(70.0 - y), &[(-11.0, 0.0), (-9.0, -12.0), (9.0, -12.0), (11.0, 0.0)], &tones(0xD8504A));
            }),
        }
    }
    awake(l, t, cx, STAY.1);
}
fn snorkel(x: &mut Px, c: C) {
    let t = tones(c);
    x.ring_by(80.0, 80.0, (28.0, 19.0), 0x15171D, 4.0);
    x.ring_by(80.0, 80.0, (28.0, 19.0), 0xFFC740, 2.0);
    x.rect(107.0, 34.0, 6.0, 60.0, t[1]);
    x.rect(107.0, 34.0, 2.0, 60.0, t[3]);
    x.rect(105.0, 30.0, 10.0, 6.0, 0xD8323F);
    x.line_by(109.0, 96.0, 92.0, 106.0, t[1], 5.0);
}
