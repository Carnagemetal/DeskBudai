//! Wrong Socket: something has dropped off the Wi-Fi, and at the old telephone exchange there's one plug left over. It doesn't
//! belong to the duck, nor to the moon. In the last one it fits, and a screen wakes up. The others sort out the cords.
//!
//! That it's back is only said if the words have a part for it, after an empty line.

use super::a04::idle;
use super::a07c::{Trip, awake, dress, scenery, trim, watch};
use super::a09::{path, slab, tune};
use super::a11b::{MINT, back, gone, lost};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Sine, Square};
use crate::grp::update::pen::Al;
use std::rc::Rc;

const LOOK: f64 = 3.5;
const STAY: (f64, f64) = (3.15, 3.25);
/// The two wrong ones, and the right one.
const TRY: [f64; 2] = [1.75, 2.85];
const JOIN: f64 = 4.9;
const DONE: f64 = 7.95;
/// How far across the sockets are, in squares, and what's on their labels.
const SOCKETS: [f64; 4] = [26.0, 62.0, 98.0, 134.0];
const NAMES: [&str; 4] = ["OVEN", "DUCK", "MOON", "BOT"];
const CORDS: [C; 5] = [0xD8504A, 0x2FA89A, 0xE9B63A, 0x6C8CE8, 0xC46AD0];
const LOOSE: C = CORDS[2];

pub const SCENE: Scene = Scene {
    id: "A11D",
    name: "Wrong Socket",
    when: When::Offline,
    len: |_| 9.3,
    wait: Some(STAY),
    read: 0.4,
    tidy: false,
    sounds: |_| {
        let mut l = bing_at(0.2, 440.0);
        l.extend((0..4).map(|i| (700.0 + i as f64 * 90.0, 900.0, 860.0, 50.0, 0.06, Square)));
        l.extend(thud(TRY[0]));
        l.extend([(1900.0, 420.0, 330.0, 130.0, 0.16, Square), (2080.0, 420.0, 330.0, 130.0, 0.16, Square), (2260.0, 420.0, 300.0, 170.0, 0.16, Square)]);
        l.extend(thud(TRY[1]));
        l.extend([(3000.0, 880.0, 870.0, 500.0, 0.08, Sine), (3100.0, 1320.0, 1310.0, 400.0, 0.06, Sine)]);
        l.extend(pop(LOOK));
        l.extend(thud(JOIN));
        l.extend((0..9).map(|i| i as f64).map(|i| (4980.0 + i * 55.0, 600.0 + i * 90.0, 640.0 + i * 90.0, 60.0, 0.09, Square)));
        l.extend(tune(5.6, &[523.0, 784.0, 1047.0], 0.11, 120.0, Square));
        l.extend(pop(DONE));
        l.push((8100.0, 500.0, 200.0, 300.0, 0.08, Sine));
        l
    },
    sample: lost,
    paint,
    words: |t, _, g| g.all_by(|_| (1.0 - on(t), 0.0, 30.0 * on(t))),
    actor,
    extras: Some(|t, _| {
        if !(JOIN + 0.2..=8.35).contains(&t) {
            return vec![];
        }
        let mut e = EYES;
        e.open = keys(t, &[(JOIN + 0.2, 0.05), (JOIN + 0.5, 1.0)]);
        e.joyful(t, JOIN + 0.8, 7.8, 6.0);
        vec![Actor::at(Spot { x: (SOCKETS[3] + 0.8) * CP, y: 105.5 * CP, s: 0.155 }, e, Whose::Extra(MINT))]
    }),
    team: Some(team),
    top: Some(|t, cx, g| {
        // (what the moon says is by the clock, so that it isn't said for ever)
        for (u, s, x) in [(t - TRY[0] - 0.12, "QUACK?", SOCKETS[1]), (cx.c.max(t) - TRY[1] - 0.15, "OOOH?", SOCKETS[2])] {
            let a = (u / 0.1).min((0.85 - u) / 0.15);
            if a > 0.0 {
                g.with(|g| {
                    g.alpha(a);
                    let w = s.len() as f64 * 12.0 + 14.0;
                    g.round(x * CP - w / 2.0, 340.0, w, 30.0, 8.0, Some(0xF6F6F8), None);
                    g.word(s, x * CP, 347.5, 3.0, 0x3A2214, Al::Mid);
                });
            }
        }
        gone(t, cx, g, JOIN - 0.35, (STAY.1, LOOK));
        back(t, cx, g, (JOIN + 0.25, 8.1), DONE);
    }),
    ..USUAL
};

fn on(t: f64) -> f64 {
    keys(t, &[(0.05, 0.0), (0.65, 1.0), (8.2, 1.0), (8.8, 0.0)])
}

// ---- the exchange
fn board() -> Rc<Pic> {
    pic("a11d board", 160, 145, (0.0, 0.0), |x| {
        for j in 0..145 {
            x.rect(0.0, j as f64, 160.0, 1.0, match j % 24 { 0 => 0x3A2214, 1 => 0x7D5029, _ => 0x5E3A20 });
        }
        for i in 0..90 {
            let n = i as f64;
            x.rect(rnd(n) * 156.0, rnd(n + 30.0) * 145.0, 5.0 + rnd(n + 60.0) * 12.0, 1.0, 0x543218);
        }
        slab(x, 4.0, 42.0, 152.0, 74.0, &tones(0x8A5A34));
        x.rect(7.0, 45.0, 146.0, 68.0, 0x2A1A12);
        for (px, name) in SOCKETS.iter().zip(NAMES) {
            slab(x, px - 16.0, 47.0, 33.0, 29.0, &tones(0xA5763F));
            x.rect(px - 13.0, 50.0, 27.0, 23.0, 0x10131C);
            slab(x, px - 13.0, 78.0, 27.0, 9.0, &[0x6B5636, 0xC9B88F, 0xF1E6CF, 0xF8F0DC, 0xFFFFFF]);
            x.words(name, px + 0.5, 80.0, 1.0, 0x2A251E, None, flat);
            for (dx, dy, rad, c) in [(0.0, 0.0, 8.0, 0x5F430A), (0.0, 0.0, 7.0, 0xE0A92B), (-1.0, -1.0, 5.6, 0xF0BE45), (0.0, 0.0, 3.6, 0x0C0806)] {
                x.disc(px + dx, 99.0 + dy, rad, c);
            }
        }
        (0..19).for_each(|i| x.disc(11.0 + i as f64 * 7.7, 109.5, 1.4, 0x8A5F0C));
        slab(x, 0.0, 122.0, 160.0, 10.0, &tones(0xA5663A));
        slab(x, 0.0, 132.0, 160.0, 13.0, &tones(0x7A4A2C));
    })
}
/// Where the odd plug is, in squares.
fn plug_at(t: f64) -> (f64, f64) {
    let [_, two, three, four] = SOCKETS;
    let l = [(0.0, 80.0, 172.0), (1.2, 80.0, 172.0), (TRY[0] - 0.12, two, 152.0), (TRY[0], two, 143.0), (TRY[0] + 0.42, two, 143.0), (TRY[1] - 0.15, three, 152.0), (TRY[1], three, 143.0), (TRY[1] + 0.45, three, 143.0), (3.75, 96.0, 164.0), (4.3, 96.0, 164.0), (JOIN - 0.12, four, 152.0), (JOIN, four, 143.0)];
    (keys(t, &l.map(|p| (p.0, p.1))), keys(t, &l.map(|p| (p.0, p.2))))
}
/// A cord from here to there, with a bend `s` to the side.
fn cord(x: &mut Px, a: (f64, f64), b: (f64, f64), c: C, s: f64, now: f64, n: f64) {
    for (w, c, dx) in [(3.0, dark(c, 0.45), 0.0), (1.0, light(c, 0.25), 1.0)] {
        let at = |i: i32| {
            let u = i as f64 / 60.0;
            let up = (PI * u).sin();
            (mix(a.0, b.0, u) + s * (u * TAU + n).sin() * up, mix(a.1, b.1, u) + (9.0 + 3.0 * (now * 1.5 + n).sin()) * up)
        };
        for i in 1..=60 {
            let (o, q) = (at(i - 1), at(i));
            x.line_by(o.0 - dx, o.1, q.0 - dx, q.1, c, w);
        }
    }
}
fn plug(x: &mut Px, px: f64, y: f64, c: C) {
    slab(x, r(px - 3.0), r(y + 1.0), 7.0, 12.0, &tones(c));
    x.rect(px - 2.0, y + 13.0, 5.0, 3.0, 0x23252D);
    x.rect(px - 1.0, y - 6.0, 3.0, 7.0, 0xE0A92B);
    x.rect(px - 1.0, y - 6.0, 1.0, 7.0, 0xFFF3C4);
}
/// The little window over socket `i`: an oven, a duck, the moon, and a screen that's asleep.
fn window(i: usize, t: f64, c: f64) -> Px {
    let mut x = Px::new(27, 23);
    let up = match i {
        0 => 1.0,
        1 => keys(t, &[(TRY[0] + 0.05, 0.0), (TRY[0] + 0.2, 1.0), (TRY[1] - 0.1, 1.0), (TRY[1] + 0.05, 0.0)]),
        2 => keys(t, &[(TRY[1] + 0.05, 0.0), (TRY[1] + 0.2, 1.0), (4.2, 1.0), (4.35, 0.0)]),
        _ => keys(t, &[(JOIN + 0.1, 0.0), (JOIN + 0.4, 1.0), (8.2, 1.0), (8.4, 0.0)]),
    };
    x.rect(0.0, 0.0, 27.0, 23.0, blend(0x10131C, [0x5A3018, 0x2F6A8A, 0x232A5A, 0x1C5A48][i], up));
    match i {
        0 => {
            slab(&mut x, 3.0, 5.0, 21.0, 18.0, &tones(0x8E93A8));
            x.rect(6.0, 11.0, 15.0, 9.0, 0x2A1208);
            for q in 0..5 {
                let q = q as f64;
                x.rect(7.0 + q * 3.0, 18.0 - 2.0 * (c * 8.0 + q).sin().abs(), 2.0, 3.0, 0xFF9A2E);
            }
            (0..4).for_each(|q| x.disc(6.0 + q as f64 * 5.0, 8.0, 1.0, 0x15171D));
        }
        1 if up > 0.0 => {
            let (y, o) = (26.0 - 15.0 * up, if (c * 16.0).sin() > 0.0 { 2.0 } else { 0.0 });
            x.oval(13.0, y + 10.0, 10.0, 7.0, 0xF6D24A);
            x.disc(13.0, y, 7.0, 0xF6D24A);
            x.disc(12.0, y - 1.0, 5.0, 0xFFE98A);
            x.plate(18.0, r(y), &[(0.0, -2.0 - o * 0.5), (7.0, -o), (0.0, 1.0)], &tones(0xF08A2A));
            x.plate(18.0, r(y + 1.0), &[(0.0, 0.0), (6.0, 1.0 + o), (0.0, 2.0)], &tones(0xF08A2A));
            x.rect(14.0, y - 3.0, 2.0, 3.0, 0x15171D);
        }
        2 if up > 0.0 => {
            for q in 0..7 {
                x.dot(((q * 11) % 25 + 1) as f64, ((q * 7) % 21 + 1) as f64, 0xFFFFFF);
            }
            let y = 30.0 - 18.0 * up;
            x.disc(13.0, y, 8.0, 0xD9BC6C);
            x.disc(12.5, y - 0.5, 7.0, 0xFBEBB4);
            x.disc(16.0, y + 3.0, 1.6, 0xE8CD80);
            for s in [-3.0, 3.0] {
                x.rect(12.0 + s, y - 2.0, 2.0, if c % 1.4 < 0.12 { 1.0 } else { 3.0 }, 0x6B5626);
            }
            x.disc(13.0, y + 4.0, 1.6, 0x6B5626);
        }
        3 => {
            x.rect(3.0, 2.0, 21.0, 19.0, 0x4A4F63);
            x.rect(5.0, 4.0, 17.0, 14.0, 0);
            if up < 0.5 {
                x.words("ZZ", 14.0, 8.0, 1.0, 0x5A6A74, None, flat);
            }
        }
        _ => {}
    }
    x
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, c) = (on(t), cx.c);
    scenery(&mut l.b, k, |x| {
        x.stamp(&board(), 0.0, 44.0);
        for i in 0..19 {
            let n = i as f64;
            let lit = t >= JOIN || rnd(n + (c * 1.6 + rnd(n)).floor()) > 0.72;
            x.disc(11.0 + n * 7.7, 153.5, 1.6, if !lit { 0x5A3A1C } else if t > JOIN + 0.05 + n * 0.03 { 0x6BFF9A } else { 0xFFB84A });
        }
    });
    if k >= 0.6 {
        let (x, down) = (&mut l.m, (1.0 - ease((k - 0.6) / 0.4)) * 50.0);
        x.with(|x| {
            x.alpha(cl((k - 0.6) * 3.0));
            (0..4).for_each(|i| x.show(&window(i, t, c), SOCKETS[i] - 13.0, 94.0));
        });
        // everybody else's cords, in a tangle, then the odd one
        cord(x, (14.0, 178.0 + down), (SOCKETS[0], 150.0), CORDS[0], 16.0, c, 0.0);
        plug(x, SOCKETS[0], 143.0, CORDS[0]);
        cord(x, (150.0, 178.0 + down), (116.0, 172.0 + down), CORDS[1], 26.0, c, 2.0);
        cord(x, (40.0, 179.0 + down), (72.0, 175.0 + down), CORDS[4], 22.0, c, 1.0);
        cord(x, (128.0, 180.0 + down), (60.0, 178.0 + down), CORDS[3], 30.0, c, 4.0);
        let p = plug_at(t);
        cord(x, (96.0, 182.0 + down), (p.0, p.1 + 15.0), LOOSE, 10.0 * (1.0 - keys(t, &[(JOIN, 0.0), (JOIN + 0.3, 0.6)])), c, 3.0);
        plug(x, p.0, p.1 + if p.1 > 160.0 { down } else { 0.0 }, LOOSE);
        for (now, a, c) in [(t, TRY[0], 0xFFE39A), (c, TRY[1], 0xFFE39A), (t, JOIN, 0x6BFF9A)] {
            x.burst(now, a, (plug_at(a).0, 142.0), 14, 46.0, &[c, 0xFFFFFF], 0.45, 60.0, r(a * 7.0));
        }
        for u in (0..3).map(|i| (t - JOIN - i as f64 * 0.14) / 0.9).filter(|u| *u > 0.0 && *u < 1.0) {
            x.ring_by(SOCKETS[3], 143.0, (8.0 + 120.0 * u, 8.0 + 120.0 * u), blend(0x6BFFD0, 0x5E3A20, u), 2.0);
        }
    }
    trim(l);
}

// ---- who works there
/// Headphones with a microphone.
fn headset(c: C) -> Rc<Pic> {
    pic(&format!("a11d set{c}"), 84, 70, (42.0, 34.0), |x| {
        for i in 0..105 {
            let (s, z) = (PI + i as f64 * 0.03).sin_cos();
            x.rect(z * 29.0 - 1.0, s * 24.0 - 1.0, 3.0, 3.0, 0x3B3E49);
        }
        for q in [-1.0, 1.0] {
            x.oval(q * 29.0, 2.0, 6.0, 9.0, 0x15171D);
            x.oval(q * 29.0, 2.0, 5.0, 8.0, c);
            x.oval(q * 29.0 - 1.0, -1.0, 2.0, 3.0, light(c, 0.5));
        }
        x.line_by(-26.0, 10.0, -16.0, 21.0, 0x3B3E49, 2.0);
        x.disc(-14.0, 21.0, 3.0, 0x15171D);
    })
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, q) = (EYES, plug_at(t));
    let s = |x, y| Spot { x, y, s: 0.54 };
    let holds = keys(t, &[(0.9, 0.0), (1.3, 1.0), (JOIN, 1.0), (JOIN + 0.5, 0.0)]);
    let mut p = path(t, &[(0.3, cx.home), (1.2, s(200.0, 488.0)), (JOIN - 0.4, s(200.0, 488.0)), (JOIN, s(268.0, 482.0)), (5.3, s(268.0, 482.0)), (5.9, s(206.0, 484.0)), (8.0, s(206.0, 484.0)), (9.05, cx.home)]);
    p.x += holds * (q.0 - 80.0) * 0.35 * (1.0 - ease((t - 4.3) / 0.3));
    e.x += holds * 11.0 * ((q.0 * CP - p.x) / 80.0).tanh();
    e.y -= holds * 9.0 * if q.1 < 160.0 { 1.0 } else { 0.2 };
    for a in TRY {
        let s = keys(t, &[(a + 0.08, 0.0), (a + 0.18, 1.0), (a + 0.55, 1.0), (a + 0.7, 0.0)]);
        e.size = e.size.max(1.0 + 0.14 * s);
        e.y -= 4.0 * s;
    }
    e.lid = 0.32 * (keys(t, &[(2.35, 0.0), (2.45, 1.0), (2.65, 1.0), (2.75, 0.0)]) + keys(t, &[(3.6, 0.0), (3.8, 1.0), (4.2, 1.0), (4.35, 0.0)]));
    e.blink(t, 4.05);
    e.joyful(t, JOIN + 0.35, 6.2, 8.0);
    e.blink(t, 6.8);
    let up = keys(t, &[(6.3, 0.0), (6.6, 1.0), (7.2, 1.0), (7.4, 0.0)]);
    e.y -= 6.0 * up;
    e.x += 11.0 * up;
    e.joyful(t, 7.4, 8.9, 6.0);
    idle(&mut e, t, cx, STAY.1, 1.5);
    let w = worn(t, 0.75, 8.15, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| x.stamp(&headset(0x5438D9), 80.0, 80.0))));
    a
}
/// One has got itself into a tangle, one works the buttons, one finds the duck very funny, the rest are thinking.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let (c, p) = (cx.c, plug_at(t));
    let at = (p.0 * CP, p.1 * CP);
    for (i, q) in l.iter_mut().enumerate() {
        let (own, hat) = (HATS[i], Some(headset(HATS[i])));
        match i {
            0 => {
                let (k, w) = Trip::new(0.5, 7.95, 1).go(q, cx, t, i, (66.0, 488.0, 0.42));
                let h = keys(t, &[(1.6, 0.0), (1.8, 1.0), (4.6, 1.0), (4.8, 0.0)]) * k;
                q.x += 4.0 * (c * 13.0).sin() * h * (0.5 + 0.5 * (c * 2.0).sin());
                q.e.h *= 1.0 - 0.2 * h;
                q.e.roll += 0.1 * (c * 3.0).sin() * k;
                dress(q, w, hat, move |x| tangle(x, c));
            }
            1 => {
                let (k, w) = Trip::new(0.7, 8.0, 2).go(q, cx, t, i, (392.0, 492.0, 0.38));
                watch(q, k, at);
                dress(q, w, hat, move |x| {
                    slab(x, 44.0, 100.0, 24.0, 16.0, &tones(own));
                    for i in 0..6 {
                        let lit = (i + (c * 4.0).floor() as i64) % 5 == 0;
                        x.rect(47.0 + (i % 3) as f64 * 7.0, 103.0 + (i / 3) as f64 * 6.0, 4.0, 3.0, if lit { 0xFFE39A } else { 0xF6F6F8 });
                    }
                });
            }
            2 => {
                let (k, w) = Trip::new(0.85, 8.05, 2).go(q, cx, t, i, (316.0, 504.0, 0.34));
                watch(q, k, at);
                let l = keys(t, &[(TRY[0] + 0.1, 0.0), (TRY[0] + 0.3, 1.0), (2.6, 1.0), (2.75, 0.0)]);
                q.e.joy = q.e.joy.max(l * k);
                q.e.y -= 5.0 * (t * 12.0).sin().abs() * l;
                dress(q, w, hat, |_| {});
            }
            _ => dress(q, worn(t, 0.7, 7.7, i), hat, move |x| {
                for n in 0..=(c * 1.4 + i as f64).floor() as i64 % 3 {
                    x.rect(92.0 + n as f64 * 7.0, 118.0, 4.0, 4.0, 0xF6F6F8);
                }
            }),
        }
    }
    awake(l, t, cx, STAY.1);
}
fn tangle(x: &mut Px, now: f64) {
    for (n, (c, y, slope)) in [(CORDS[0], -20.0, 0.3), (CORDS[4], 16.0, -0.25), (CORDS[3], 28.0, 0.1)].into_iter().enumerate() {
        for i in -32..=32 {
            let i = i as f64;
            let y = 80.0 + y + 6.0 * (i * 0.1 + n as f64 * 2.0 + now * 2.0).sin() + i * slope;
            x.rect(80.0 + i, y, 2.0, 4.0, dark(c, 0.4));
            x.rect(80.0 + i, y, 2.0, 2.0, light(c, 0.2));
        }
    }
}
