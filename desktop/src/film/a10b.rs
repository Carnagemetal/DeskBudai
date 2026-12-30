//! Deck Chair: time for a break. The messages drift off on air beds, the text box is the beach, and the tide comes in while the
//! leader nods off in a deck chair. One big wave takes it all away and leaves the chat clean.

use super::a09::tune;
use super::a09b::*;
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const ASK: f64 = 5.0;
/// Where the chair stands.
const CX: f64 = 117.0;
const SAND: C = 0xF2D08C;
const FOAM: C = 0xFFFFFF;

pub const SCENE: Scene = Scene {
    id: "A10B",
    name: "Deck Chair",
    when: When::Break,
    len: |_| 9.0,
    wait: Some((3.05, 3.3)),
    read: 0.9,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = [0.2, 1.6, 3.0, 4.4].map(|a| (a * 1000.0, 500.0, 1400.0, 700.0, 0.05, Hiss)).into();
        l.extend([0.9, 2.3, 3.7].map(|a| (a * 1000.0, 1300.0, 400.0, 800.0, 0.05, Hiss)));
        l.extend(bing_at(0.7, 700.0));
        l.extend([(1500.0, 1500.0, 1900.0, 120.0, 0.06, Square), (1700.0, 1700.0, 1400.0, 160.0, 0.06, Square), (3000.0, 140.0, 90.0, 600.0, 0.07, Square), (4000.0, 140.0, 90.0, 600.0, 0.07, Square)]);
        l.extend(pop(ASK));
        l.extend([(5450.0, 500.0, 1000.0, 150.0, 0.12, Sine), (6500.0, 200.0, 1800.0, 700.0, 0.16, Hiss), (7250.0, 1700.0, 200.0, 800.0, 0.13, Hiss)]);
        l.extend(tune(7.8, &[659.0, 784.0, 1047.0], 0.08, 100.0, Square));
        l
    },
    sample: || Said::new("TIME FOR A BREAK", "Put your feet up for ten minutes", &["Ten Minutes", "Not Now"], false),
    paint: |t, cx, l| {
        if t < 7.2 {
            beach(l, t, cx.c);
        }
        big_wave(&mut l.m, t);
    },
    words: |t, cx, g| {
        if t > 7.15 {
            return g.all();
        }
        if t < 2.0 {
            g.with(|g| {
                g.alpha(keys(t, &[(0.25, 1.0), (0.6, 0.0)]));
                g.msg(0);
            });
        }
        (0..3).for_each(|i| air_bed(g, t, cx.c, i));
    },
    actor,
    team: Some(|t, cx, l| {
        crew(t, cx, l, &Crew {
            on: 0.7,
            off: 6.3,
            trip: 1.05,
            face: [true; 3],
            go: [Go { x: 36.0, y: 492.0, s: 0.34, from: 0.35, back: 6.35 }, Go { x: 206.0, y: 494.0, s: 0.34, from: 0.45, back: 6.3 }],
            does,
            hat: |x, _, c| {
                shape(x, 80.0, 65.0, &[(-15.0, 0.0), (-13.0, -14.0), (13.0, -14.0), (15.0, 0.0)], 0xEBCB82);
                x.rect(65.0, 60.0, 31.0, 4.0, c);
                shape(x, 80.0, 67.0, &[(-27.0, 0.0), (-22.0, -4.0), (22.0, -4.0), (27.0, 0.0), (18.0, 3.0), (-18.0, 3.0)], 0xD9B060);
            },
            holds,
        });
    }),
    top: Some(|t, cx, g| {
        let z = keys(t, &[(2.7, 0.0), (3.0, 1.0), (5.2, 1.0), (5.35, 0.0)]);
        if z > 0.0 {
            let mut x = Px::new(SW, SH);
            zzz(&mut x, 133.0, 132.0, cx.c, z);
            g.full(&x);
        }
        g.notice(14.0, 134.0, 420.0, shown(t, ASK), cx.press(t, ASK, ASK + 0.3));
    }),
    ..USUAL
};

// ---- the sea
fn bay_view() -> Rc<Pic> {
    pic("a10b bay", 160, 215, (0.0, 0.0), |x| {
        sky(x, 44, 96, &[0x2F9AE0, 0x5CB8EE, 0x9ADCF6, 0xD8F4F6]);
        cloud(x, 30.0, 66.0, 1.0, 0xFFFFFF);
        cloud(x, 140.0, 92.0, 0.6, 0xFFFFFF);
        shape(x, 150.0, 96.0, &[(-34.0, 0.0), (-20.0, -9.0), (-6.0, -7.0), (4.0, -13.0), (12.0, -10.0), (12.0, 0.0)], 0x5E9A6A);
        sky(x, 96, 190, &[0x1F7FC0, 0x2A97CC, 0x3FB4D0, 0x6AD0CC]);
    })
}
/// Which row the water ends at here.
fn shore(t: f64, c: f64, i: f64) -> f64 {
    keys(t, &[(0.3, 150.0), (2.4, 150.0), (4.6, 175.0), (5.6, 183.0), (6.5, 184.0)]) + 1.8 * (c * 1.7 + i * 0.02).sin() + 1.3 * (i * 0.09 + c * 1.1).sin()
}
/// How far the chair floats up and to the side, once the tide's under it.
fn afloat(t: f64, c: f64) -> (f64, f64) {
    let up = keys(t, &[(4.2, 0.0), (5.2, 11.0)]);
    (keys(t, &[(4.6, 0.0), (6.4, -5.0)]), up - up / 11.0 * 2.0 * (going_on(t, c) * 3.0).sin())
}
fn beach(l: &mut Layers, t: f64, c: f64) {
    let on = keys(t, &[(0.15, 0.0), (0.75, 1.0)]);
    let low = 76.0 * (1.0 - on);
    let b = &mut l.b;
    b.stamp(&bay_view(), 0.0, 0.0);
    b.disc(134.0, 60.0, 9.0, 0xFFF1B8);
    b.disc(134.0, 60.0, 7.5, 0xFFD94A);
    for i in 0..46 {
        let n = i as f64;
        let y = 99.0 + rnd(n) * 76.0;
        let x = (rnd(n + 60.0) * 180.0 + c * (3.0 + rnd(n) * 5.0)) % 176.0 - 8.0;
        b.rect(x, y, 3.0 + (y - 96.0) * 0.09, 1.0, if i % 3 > 0 { 0x8AE0E6 } else { FOAM });
    }
    // a little boat
    let x = 20.0 + t * 3.2;
    shape(b, x, 97.0, &[(-7.0, -2.0), (7.0, -2.0), (5.0, 1.0), (-5.0, 1.0)], 0xFFFFFF);
    shape(b, x, 95.0, &[(0.0, -12.0), (6.0, 0.0), (0.0, 0.0)], 0xF07A5A);
    chat_rows(b);
    b.thin(on);
    // the sand comes up from below
    let m = &mut l.m;
    for i in (0..160).map(f64::from) {
        let y = r(shore(t, c, i) + low);
        m.rect(i, y, 1.0, 215.0 - y, SAND);
        m.rect(i, y - 3.0, 1.0, 2.0, FOAM);
        m.dot(i, y - 1.0, 0xA8E8E4);
        m.rect(i, y, 1.0, 3.0, 0xD9AE68);
    }
    for i in 0..120 {
        let n = i as f64;
        let (x, y) = (rnd(n) * 160.0, 158.0 + rnd(n + 7.0) * 56.0 + low);
        if y > shore(t, c, x) + low + 4.0 {
            m.rect(x, y, 2.0, 1.0, if i % 3 > 0 { 0xDDB46C } else { 0xFFEDB8 });
        }
    }
    m.oval(150.0, 205.0 + low, 3.0, 2.4, 0xF7A6A0);
    m.rect(150.0, 203.0 + low, 1.0, 4.0, 0xC86A6A);
    for i in 0..5 {
        let (s, k) = (i as f64 / 5.0 * TAU - 0.3).sin_cos();
        m.line_by(72.0, 206.0 + low, 72.0 + k * 6.0, 206.0 + low + s * 4.5, 0xF08A4A, 2.0);
    }
    castle(m, 46.0, r(188.0 + low), keys(t, &[(4.2, 1.0), (5.4, 0.0)]));
    if t > 1.2 && t < 5.0 {
        crab(m, keys(t, &[(1.2, 176.0), (2.6, 88.0), (3.4, 88.0), (5.0, -20.0)]), 205.0 + low, c);
    }
    let (side, up) = afloat(t, c);
    m.stamp(&chair(), CX + side, 188.0 - up + low * 1.3);
    let wet = keys(t, &[(4.2, 0.0), (5.2, 1.0)]);
    for i in (-24..25).filter(|_| wet > 0.0) {
        let n = i as f64;
        if 188.0 > shore(t, c, CX + n) - 20.0 {
            m.rect(CX - 3.0 + n, 184.0 + (n * 0.5 + c * 5.0).sin(), 1.0, 8.0 * wet, if i % 5 != 0 { 0x6AD0CC } else { FOAM });
        }
    }
}
/// The big one: up over the whole chat, and back down again.
fn big_wave(m: &mut Px, t: f64) {
    let top = keys(t, &[(6.55, 188.0), (7.15, 38.0), (7.3, 38.0), (7.95, 222.0)]);
    if t <= 6.5 || top >= 219.0 {
        return;
    }
    for i in 0..SW {
        let n = i as f64;
        let y = r(top + 5.0 * (n * 0.05 + t * 3.0).sin() + 2.0 * (n * 0.17 - t * 6.0).sin());
        for j in 44.max(y as i32)..SH {
            let u = (j as f64 - y) / 90.0 + (bay(i, j) / 16.0 - 0.5) * 0.25;
            m.dot(n, j as f64, if u < 0.03 { FOAM } else if u < 0.3 { 0x7ADAD8 } else if u < 0.7 { 0x3FB4D0 } else { 0x2A8AC0 });
        }
        for q in (0..3).map(f64::from).filter(|_| y >= 44.0) {
            m.dot(n, y + q + r(rnd(n + q * 9.0) * 4.0), FOAM);
        }
    }
    for i in (0..30).map(f64::from) {
        let y = top - 4.0 - 9.0 * (t * 7.0 + i).sin().abs();
        if y > 44.0 {
            m.rect(rnd(i) * 160.0, y, 2.0, 2.0, FOAM);
        }
    }
}
/// Message 1, 2 or 3 on its air bed: where it drifts, and the bed's colour. As much of the message is there as the bed is deep.
fn air_bed(g: &mut G, t: f64, c: f64, i: usize) {
    let (x, y, col) = [(16.0, 262.0, 0xE2607A), (70.0, 316.0, 0xE59A1E), (14.0, 366.0, 0x3E9A6A)][i];
    let (n, late) = (i as f64, i as f64 * 0.06);
    let k = keys(t, &[(0.25 + late, 0.0), (1.0 + late, 1.0)]);
    let (left, my, _, h) = g.place(i + 1);
    let wide = (g.reach(i + 1) - left).max(1.0);
    g.with(|g| {
        g.shift(mix(0.0, x + 7.0 * (c * 0.8 + n * 2.0).sin(), k), mix(my, y + 5.0 * (c * 1.9 + n * 1.7).sin(), k));
        g.turn(k * 0.035 * (c * 1.5 + n * 2.0).sin());
        g.with(|g| {
            g.alpha(k);
            g.with(|g| {
                g.alpha(0.55);
                g.rect(6.0, 46.0, 216.0, 5.0, 0xFFFFFF);
            });
            g.round(-4.0, -4.0, 238.0, 52.0, 14.0, Some(col), None);
            g.round(-4.0, -3.0, 238.0, 51.0, 14.0, None, Some((light(col, 0.5), 2.0)));
            for q in 1..6 {
                g.rect(q as f64 * 39.0, -3.0, 3.0, 50.0, light(col, 0.35));
            }
            g.alpha(0.82);
            g.round(6.0, 4.0, 212.0, 36.0, 8.0, Some(0x141828), None);
        });
        let s = mix(1.0, 0.62f64.min(206.0 / wide), k);
        g.shift(4.0 * k, 3.0 * k);
        g.scale(s, s);
        g.shift(0.0, -my);
        g.part(i + 1, (0.0, 0.0, 1.0, if k > 0.4 { (44.0 / h).min(1.0) } else { 1.0 }));
    });
}
fn chair() -> Rc<Pic> {
    pic("a10b chair", 56, 64, (28.0, 60.0), |x| {
        for q in [-1.0, 1.0] {
            x.line_by(q * 22.0, -54.0, q * 17.0, 0.0, 0x6E4424, 4.0);
            x.line(q * 22.0 - 1.0, -54.0, q * 17.0 - 1.0, 0.0, 0xC98A4B);
            x.line_by(q * 14.0, -20.0, q * 23.0, 0.0, 0x8A5A2C, 3.0);
        }
        for j in -54..-6 {
            let n = j as f64;
            let sag = if j > -24 { r(3.0 * ((n + 24.0) / 18.0 * PI).sin()) } else { 0.0 };
            let w = 19.0 - sag.abs() * 0.3 - (n + 54.0) * 0.05;
            let shade = if j > -24 { 0.18 + (n + 24.0) * 0.012 } else { (n + 54.0) * 0.004 };
            let mut i = -r(w);
            while i < w {
                x.dot(i, n, dark(if ((i + 40.0) / 6.0).floor() % 2.0 > 0.0 { 0xD8434E } else { 0x23408A }, shade));
                i += 1.0;
            }
        }
        x.rect(-25.0, -57.0, 50.0, 4.0, 0xC98A4B);
        x.rect(-25.0, -57.0, 50.0, 1.0, 0xF0BC7A);
        x.rect(-18.0, -8.0, 36.0, 3.0, 0x8A5A2C);
    })
}
/// A sandcastle, `k` of it still there.
fn castle(x: &mut Px, px: f64, y: f64, k: f64) {
    if k <= 0.0 {
        return;
    }
    let h = |q: f64| (q * k).max(1.0);
    block(x, px - 16.0, y - h(12.0), 32.0, h(12.0), 0xE9BE76);
    for (q, a) in [(-15.0, 17.0), (0.0, 26.0), (15.0, 17.0)] {
        block(x, px + q - 5.0, y - h(a), 10.0, h(a), 0xE9BE76);
        for m in [-5.0, -1.0, 3.0].into_iter().filter(|_| k > 0.7) {
            x.rect(px + q + m, y - h(a) - 2.0, 2.0, 3.0, 0xF6D79A);
        }
    }
    x.rect(px - 2.0, y - h(7.0), 5.0, h(7.0), 0x8A5A2C);
    if k > 0.25 {
        x.line(px, y - h(26.0), px, y - h(26.0) - 10.0, 0x8A5A2C);
        shape(x, px + 1.0, y - h(26.0) - 10.0, &[(0.0, 0.0), (9.0, 3.0), (0.0, 6.0)], PURPLE);
    }
}
fn crab(x: &mut Px, px: f64, y: f64, c: f64) {
    let w = (c * 16.0).sin() * 1.5;
    for q in [-1.0, 1.0] {
        for (a, w) in [(4.0, -w), (7.0, w), (9.0, -w)] {
            x.line(px + q * a * 0.7, y - 2.0, px + q * (a + 2.0), y + w * 0.5, 0x9C2F1E);
        }
        x.line_by(px + q * 6.0, y - 5.0, px + q * 11.0, y - 9.0 + w * q, 0xE2583D, 2.0);
        x.disc(px + q * 12.0, y - 11.0 + w * q, 3.0, 0xF0704A);
        x.rect(px + q * 12.0, y - 14.0 + w * q, 1.0, 3.0, 0x7E1F14);
        x.rect(px + q * 2.5, y - 11.0, 1.0, 4.0, 0x9C2F1E);
        x.disc(px + q * 2.5, y - 12.0, 1.5, 0xFFFFFF);
        x.dot(px + q * 2.5, y - 12.0, 0x1A1016);
    }
    x.oval(px, y - 4.0, 7.5, 4.5, 0xB8402A);
    x.oval(px - 0.5, y - 4.8, 6.5, 3.4, 0xF0704A);
}

// ---- everybody
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (side, up) = afloat(t, cx.c);
    let k = keys(t, &[(0.35, 0.0), (1.3, 1.0), (6.5, 1.0), (7.55, 0.0)]);
    let p = cx.go(k, (CX + side) * CP, (148.0 - up) * CP, 0.5, 0.0);
    let mut e = EYES;
    e.open *= keys(t, &[(1.9, 1.0), (2.5, 0.12), (5.35, 0.12), (5.5, 1.0)]);
    // (it breathes in its sleep)
    e.y += keys(t, &[(2.1, 0.0), (2.6, 6.0), (5.35, 6.0), (5.5, 0.0)]) + 2.0 * (going_on(t, cx.c) * 2.0).sin() * keys(t, &[(2.5, 0.0), (2.8, 1.0), (5.2, 1.0), (5.35, 0.0)]);
    gasp(&mut e, keys(t, &[(5.42, 0.0), (5.55, 1.3), (6.3, 1.3), (6.5, 0.0)]));
    e.x += 14.0 * ((t - 5.6) * 8.0).sin() * keys(t, &[(5.6, 0.0), (5.7, 1.0), (6.1, 1.0), (6.3, 0.0)]);
    e.joyful(t, 7.4, 8.2, 5.0);
    let w = dressed(t, 1.0, 6.6, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| hanky(x, 0xF2F5FA))));
    a
}
/// A handkerchief with a knot in each corner.
fn hanky(x: &mut Px, c: C) {
    shape(x, 80.0, 66.0, &[(-21.0, 0.0), (-19.0, -11.0), (-9.0, -17.0), (9.0, -17.0), (19.0, -11.0), (21.0, 0.0)], c);
    for (a, b) in [(-21.0, -1.0), (21.0, -1.0), (-13.0, -15.0), (13.0, -15.0)] {
        x.disc(80.0 + a, 66.0 + b, 3.4, dark(c, 0.18));
        x.disc(79.0 + a, 65.0 + b, 2.4, light(c, 0.4));
    }
    for i in (-15..16).step_by(6) {
        for j in [-12.0, -6.0] {
            x.rect(80.0 + i as f64, 66.0 + j, 2.0, 2.0, blend(c, 0x3E6CB0, 0.45));
        }
    }
}
/// How far the spade is in the sand.
fn digging(t: f64, c: f64) -> f64 {
    (c * 7.0).sin().max(0.0) * keys(t, &[(1.7, 0.0), (1.9, 1.0), (4.0, 1.0), (4.2, 0.0)])
}
/// The first is buried in the sand till the water comes, the second digs, and the rest sit in the sun.
fn does(q: &mut Actor, i: usize, k: f64, t: f64, c: f64) {
    match i {
        0 => {
            let out = keys(t, &[(4.4, 0.0), (4.7, 1.0)]);
            q.e.open *= keys(t, &[(1.6, 1.0), (2.0, 0.2), (4.35, 0.2), (4.5, 1.0)]);
            gasp(&mut q.e, out * keys(t, &[(4.5, 1.0), (5.2, 0.0)]));
            q.y -= 6.0 * out * k * (1.0 + (c * 3.0).sin());
            let p = Spot { x: q.x, y: q.y, s: q.s };
            see(&mut q.e, p, (330.0, 440.0), k * keys(t, &[(4.9, 0.0), (5.1, 1.0), (6.2, 1.0), (6.4, 0.0)]));
        }
        1 => {
            q.e.x -= 10.0 * k * keys(t, &[(1.7, 0.0), (1.9, 1.0), (4.2, 1.0), (4.6, 0.0)]);
            q.e.y += 5.0 * digging(t, c);
            gasp(&mut q.e, bump(t, 4.3, 5.2));
            q.e.joyful(t, 5.5, 6.2, 3.0);
        }
        _ => {
            let late = i as f64 * 0.3;
            q.e.open *= 1.0 - 0.75 * keys(t, &[(2.6 + late, 0.0), (3.0 + late, 1.0), (4.7, 1.0), (4.9, 0.0)]);
            gasp(&mut q.e, bump(t, 5.4, 6.2));
        }
    }
}
fn holds(x: &mut Px, h: &Hold) {
    match h.i {
        0 => {
            // a heap of sand, and then a snorkel
            let out = keys(h.t, &[(4.4, 0.0), (4.8, 1.0)]);
            x.oval(80.0, 122.0, 44.0, 26.0 * (1.0 - out) + 1.0, 0xD9AE68);
            x.oval(79.0, 121.0, 42.0, 25.0 * (1.0 - out) + 0.5, SAND);
            if out > 0.0 {
                x.line_by(112.0, 92.0, 112.0, 50.0, h.col, 4.0);
                x.rect(110.0, 46.0, 5.0, 5.0, 0xFFFFFF);
                x.line_by(98.0, 96.0, 112.0, 92.0, h.col, 3.0);
            }
        }
        1 => {
            let s = digging(h.t, h.c) * 8.0;
            x.line_by(56.0, 82.0 + s, 46.0, 112.0 + s, 0xC98A4B, 3.0);
            shape(x, 44.0, 112.0 + s, &[(-7.0, 0.0), (6.0, 0.0), (4.0, 13.0), (-5.0, 13.0)], h.col);
            hand(x, 57.0, 84.0 + s, SKIN);
            shape(x, 112.0, 100.0, &[(-10.0, 0.0), (10.0, 0.0), (7.0, 17.0), (-7.0, 17.0)], 0xE2483D);
        }
        _ => {
            for q in [-1.0, 1.0] {
                x.plate_by(r(80.0 + q * 14.7), 78.0, &[(-11.0, -7.0), (11.0, -7.0), (9.0, 5.0), (-9.0, 5.0)], &tones(0x1B1D27), 0.5, 0.4);
            }
            x.rect(77.0, 73.0, 6.0, 2.0, 0x1B1D27);
            x.line_by(108.0, 112.0, 108.0, 92.0, 0xC98A4B, 2.0);
            shape(x, 108.0, 96.0, &[(-5.0, -20.0), (5.0, -20.0), (5.0, 0.0), (-5.0, 0.0)], h.col);
        }
    }
}
