//! End Of The Line: a long job is done. The messages roll by in crates on a factory belt; the leader pulls the lever of the stamp,
//! and the parcel is DONE, tied with a bow and packed off. The machine ties one round the leader too. The others have a clipboard,
//! a wheel to turn and stamps of their own.

use super::a09::{path, slab, tune};
use super::a12b::{FACE, Place, SKIN, card_open, dark_face, dress, dressed, gasp, hand, peek, see, sky, trip, with_face};
use super::bits::*;
use super::t06::{blink_waiting, chat_only};
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const PRESS: f64 = 5.0;
/// The stamp comes down; the bow is tied.
const STAMP: f64 = 1.72;
const TIE: f64 = 2.75;
/// How far down the belt is, in squares.
const BELT: f64 = 156.0;
const STEEL: C = 0x8A93A8;
const RUST: C = 0xC8503E;
const RED: C = 0xE2384A;
const GREEN: C = 0x2F9A5A;

pub const SCENE: Scene = Scene {
    id: "A12D",
    name: "End Of The Line",
    when: When::Done,
    len: |_| 9.0,
    wait: Some((4.89, 4.9)),
    read: 0.9,
    sounds: |_| {
        let mut l: Notes = (0..5).map(f64::from).map(|i| (600.0 + i * 170.0, 160.0, 130.0, 90.0, 0.09, Square)).collect();
        l.extend(bing_at(0.7, 660.0));
        l.extend([(STAMP * 1000.0 - 150.0, 900.0, 300.0, 130.0, 0.08, Hiss), (STAMP * 1000.0, 130.0, 45.0, 220.0, 0.32, Sine), (STAMP * 1000.0, 1800.0, 300.0, 70.0, 0.2, Hiss)]);
        l.extend((0..3).map(f64::from).map(|i| (1980.0 + i * 160.0, 160.0, 130.0, 90.0, 0.08, Square)));
        l.extend((0..4).map(f64::from).map(|i| (TIE * 1000.0 - 200.0 + i * 90.0, 700.0 + i * 200.0, 900.0 + i * 200.0, 70.0, 0.08, Sine)));
        l.extend(tune(3.15, &[784.0, 988.0, 1319.0], 0.1, 110.0, Square));
        l.extend(pop(PRESS));
        l.extend((0..6).map(f64::from).map(|i| (5350.0 + i * 150.0, 170.0 + i * 8.0, 140.0 + i * 8.0, 80.0, 0.09, Square)));
        l.extend((0..4).map(f64::from).map(|i| (5700.0 + i * 80.0, 700.0 + i * 200.0, 900.0 + i * 200.0, 60.0, 0.09, Sine)));
        l.extend(tune(6.2, &[659.0, 784.0, 659.0, 1047.0], 0.09, 100.0, Square));
        l
    },
    sample: || Said::new("RENDER FINISHED", "Holiday Film is packed and ready", &["Open Folder", "Done"], false),
    paint,
    words,
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        g.notice(14.0, 134.0, 420.0, card_open(t, 0.55, 0.9, PRESS), cx.press(t, PRESS, PRESS + 0.3));
    }),
    shake: |t| jolt(t, STAMP, 4.0, 9.0),
    ..USUAL
};

/// Where the parcel is, and how far the belt has run.
fn parcel_x(t: f64) -> f64 {
    keys(t, &[(0.75, -22.0), (1.45, 46.0), (1.95, 46.0), (2.45, 88.0), (5.3, 88.0), (6.5, 190.0)])
}
fn run(t: f64) -> f64 {
    keys(t, &[(0.6, 0.0), (1.45, 62.0), (1.95, 62.0), (2.45, 104.0), (5.35, 104.0), (6.9, 250.0)])
}

/// Each message goes into a crate on the belt; in the end they're back where they were.
fn words(t: f64, _: &Cx, g: &mut G) {
    for i in 0..4 {
        let n = i as f64;
        let late = (3.0 - n) * 0.1;
        let k = keys(t, &[(0.2 + late * 0.6, 0.0), (0.8 + late * 0.6, 1.0)]);
        if t < 2.6 && g.has(i) {
            let (x, y) = ((n * 44.0 - 26.0 + run(t)) * CP + 30.0, (BELT - 17.0) * CP);
            let from = g.place(i).1;
            g.with(|g| {
                g.shift(mix(0.0, x - 10.0, k), mix(from, y, k) - 50.0 * (PI * k).sin());
                g.with(|g| {
                    g.alpha(k * 3.0 - 1.4);
                    g.round(-4.0, -6.0, 104.0, 53.0, 2.0, Some(0xC98A4B), Some((0x8A5A2C, 1.5)));
                    g.rect(-4.0, -6.0, 104.0, 8.0, 0xE8BC86);
                });
                let s = mix(1.0, (96.0 / g.reach(i).max(1.0)).min(0.3), k);
                g.shift(2.0 * k, 4.0 * k);
                g.scale(s, s);
                g.shift(0.0, -from);
                g.msg(i);
            });
        }
        let back = keys(t, &[(7.2 + n * 0.06, 0.0), (7.75 + n * 0.06, 1.0)]);
        g.with(|g| {
            g.alpha(back);
            g.msg(i);
        });
    }
}

// ---- the factory
fn hall() -> Rc<Pic> {
    pic("a12d hall", SW, SH, (0.0, 0.0), |x| {
        sky(x, 44, 190, &[0x22324E, 0x2A3E5E, 0x32496C]);
        for i in (0..160).step_by(20) {
            let i = i as f64;
            x.rect(i, 44.0, 1.0, 146.0, 0x1C2A44);
            x.rect(i + 1.0, 44.0, 1.0, 146.0, 0x3E5880);
            x.rect(i + 9.0, 50.0, 2.0, 2.0, 0x5E7AA8);
            x.rect(i + 9.0, 120.0, 2.0, 2.0, 0x5E7AA8);
        }
        // a copper pipe
        x.rect(0.0, 89.0, 160.0, 5.0, 0x8A5A2C);
        x.rect(0.0, 89.0, 160.0, 1.0, 0xE0A050);
        for i in (0..160).step_by(26) {
            slab(x, i as f64 + 4.0, 87.0, 5.0, 9.0, &tones(0xB8763A));
        }
        slab(x, 136.0, 94.0, 5.0, 60.0, &tones(STEEL));
        for i in 0..160 {
            for j in 182..190 {
                x.dot(i as f64, j as f64, if (i + j) % 16 < 8 { 0xFFC740 } else { 0x23252D });
            }
        }
    })
}
fn cogs(b: &mut Px, t: f64) {
    for (x, y, rad, way, c) in [(16.0, 114.0, 12.0, 1.0, 0xD99A3A), (33.0, 103.0, 8.0, -1.5, RUST), (148.0, 118.0, 11.0, 1.0, 0x40A89A)] {
        for i in 0..10 {
            let (s, z) = (run(t) * 0.05 * way + i as f64 / 10.0 * TAU).sin_cos();
            b.disc(x + z * rad, y + s * rad, 2.4, dark(c, 0.25));
        }
        b.disc(x, y, rad, dark(c, 0.2));
        b.disc(x - 0.6, y - 0.6, rad - 1.5, c);
        b.disc(x, y, rad * 0.35, 0x22324E);
    }
}
fn stamp(m: &mut Px, t: f64) {
    let (x, low) = (46.0, keys(t, &[(1.45, 0.0), (1.55, -3.0), (STAMP, 28.0), (1.85, 28.0), (2.1, 0.0)]));
    slab(m, x - 20.0, 86.0, 40.0, 12.0, &tones(RUST));
    for q in [-12.0, 8.0] {
        m.rect(x + q, 84.0, 4.0, 14.0, 0x8E3428);
    }
    m.rect(x - 3.0, 96.0, 7.0, 6.0 + low, 0xC6CDE6);
    m.rect(x - 3.0, 96.0, 2.0, 6.0 + low, 0xFFFFFF);
    slab(m, x - 17.0, r(99.0 + low), 34.0, 6.0, &tones(STEEL));
    m.rect(x - 15.0, 105.0 + low, 30.0, 2.0, GREEN);
    m.rect(x - 1.0, 90.0, 3.0, 3.0, if t > STAMP && t < 2.0 { 0x6BFF9A } else { 0xFF6B5A });
}
/// The machine with two arms that ties the bows.
fn tier(m: &mut Px, t: f64) {
    let k = keys(t, &[(2.4, 0.0), (2.55, 1.0), (3.15, 1.0), (3.35, 0.0)]) + keys(t, &[(5.4, 0.0), (5.55, 1.0), (6.0, 1.0), (6.2, 0.0)]);
    slab(m, 73.0, 86.0, 30.0, 10.0, &tones(0x40A89A));
    m.disc(88.0, 92.0, 4.0, RED);
    m.ring(88.0, 92.0, 4.0, 0x8E1F2C);
    for s in [-1.0, 1.0] {
        let (elbow, y) = (88.0 + s * (24.0 - 4.0 * k), 104.0 + 5.0 * k);
        let (ex, ey) = (88.0 + s * (20.0 - 9.0 * k), 104.0 + 14.0 * k + 3.0 * (t * 26.0).sin() * k);
        m.line_by(88.0 + s * 12.0, 96.0, elbow, y, 0x5E6680, 3.0);
        m.line_by(elbow, y, ex, ey, STEEL, 3.0);
        m.disc(ex, ey, 2.6, 0xFFC740);
    }
}
fn belt(m: &mut Px, t: f64) {
    let a = run(t);
    m.rect(0.0, BELT, 160.0, 8.0, 0x15171F);
    m.rect(0.0, BELT, 160.0, 1.0, 0x6A7188);
    for i in -1..17 {
        m.rect(i as f64 * 10.0 + a % 10.0, BELT + 1.0, 1.0, 6.0, 0x3A3F50);
    }
    let (s, c) = (a * 0.16).sin_cos();
    for i in 0..9 {
        let (x, y) = (9.0 + i as f64 * 18.0, BELT + 13.0);
        m.disc(x, y, 6.0, 0x4A5068);
        m.disc(x, y, 4.6, 0xA9B0C6);
        m.line(x - 3.0 * c, y - 3.0 * s, x + 3.0 * c, y + 3.0 * s, 0x3A3F50);
    }
    m.rect(0.0, BELT + 8.0, 160.0, 2.0, RUST);
    m.rect(0.0, BELT + 19.0, 160.0, 3.0, 0x8E3428);
}
/// The parcel, stamped or not, with this much of its ribbon and bow.
fn parcel(x: &mut Px, px: f64, y: f64, stamped: bool, bow: f64) {
    slab(x, r(px - 22.0), y - 30.0, 44.0, 30.0, &tones(0xD9A066));
    x.rect(px - 22.0, y - 30.0, 44.0, 5.0, 0xE8BC86);
    x.rect(px - 2.0, y - 30.0, 4.0, 30.0, 0xC98A4B);
    if stamped {
        x.words("DONE", px, y - 20.0, 2.0, GREEN, Some(0xE9F6E0), flat);
    }
    if bow <= 0.0 {
        return;
    }
    let (round, b) = ((bow * 2.0).min(1.0), cl(bow * 2.0 - 1.0));
    x.rect(px - 22.0, y - 26.0, 44.0 * round, 3.0, RED);
    x.rect(px + 13.0, y - 30.0, 4.0, 30.0 * round, RED);
    if b > 0.0 {
        for s in [-1.0, 1.0] {
            x.plate(r(px), y - 31.0, &[(0.0, 0.0), (s * 13.0 * b, -9.0 * b), (s * 14.0 * b, 3.0 * b)], &tones(RED));
            x.plate(r(px), y - 31.0, &[(0.0, 0.0), (s * 8.0 * b, 6.0 * b), (s * 4.0 * b, 7.0 * b)], &tones(dark(RED, 0.2)));
        }
        x.disc(px, y - 32.0, 3.0 * b, 0xFF8A9A);
    }
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.1, 0.0), (0.65, 1.0), (7.0, 1.0), (7.55, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let (b, m) = (&mut l.b, &mut l.m);
    b.stamp(&hall(), 0.0, 0.0);
    cogs(b, t);
    stamp(m, t);
    tier(m, t);
    belt(m, t);
    let x = parcel_x(t);
    if x > -22.0 && t > 0.7 {
        let hit = if t > STAMP && t < STAMP + 0.2 { 1.0 } else { 0.0 };
        parcel(m, x, BELT + hit, t > STAMP + 0.02, keys(t, &[(2.5, 0.0), (3.05, 1.0)]));
    }
    let u = (t - STAMP) / 0.5;
    if u > 0.0 && u < 1.0 {
        for i in 0..10 {
            let n = i as f64;
            m.disc(46.0 + if i < 5 { -1.0 } else { 1.0 } * (24.0 + u * 16.0 * rnd(n)), BELT - 2.0 - 8.0 * u * rnd(n + 4.0), 2.6 * (1.0 - u), 0xD9DEEA);
        }
    }
    if t > 3.0 && t < 4.4 {
        for i in 0..7 {
            let (s, c) = (i as f64 / 7.0 * TAU).sin_cos();
            m.spark(88.0 + c * 30.0, 138.0 + s * 21.0, r(2.0 * (t * 4.0 + i as f64 * 1.7).sin().abs()), 0xFFF1B8);
        }
    }
    for x in [b, m] {
        chat_only(x);
        x.thin(on);
    }
}

// ---- who's there
fn hair_net(x: &mut Px, c: C) {
    let (bright, soft) = (light(c, 0.35), light(c, 0.1));
    for j in 0..17 {
        let w = 23.0 * (1.0 - ((16 - j) as f64 / 17.0).powi(2)).sqrt();
        let mut i = -r(w);
        while i <= w {
            let n = i as i32;
            let (px, y) = (80.0 + i, 50.0 + j as f64);
            if (n + j + 60) % 5 == 0 || (n - j + 60) % 5 == 0 || j < 1 {
                x.dot(px, y, bright);
            } else if (n + j) % 2 != 0 {
                x.dot(px, y, soft);
            }
            i += 1.0;
        }
    }
    x.rect(56.0, 66.0, 49.0, 3.0, c);
    for i in (0..49).step_by(3) {
        x.rect(56.0 + i as f64, 66.0, 1.0, 3.0, light(c, 0.5));
    }
}
fn big_bow(x: &mut Px) {
    for s in [-1.0, 1.0] {
        x.plate(80.0, 52.0, &[(0.0, 0.0), (s * 23.0, -15.0), (s * 26.0, 7.0)], &tones(RED));
        x.plate(80.0, 52.0, &[(0.0, 0.0), (s * 17.0, -8.0), (s * 18.0, 3.0)], &tones(dark(RED, 0.3)));
        x.plate(80.0, 54.0, &[(0.0, 0.0), (s * 13.0, 16.0), (s * 5.0, 17.0)], &tones(dark(RED, 0.15)));
    }
    x.disc(80.0, 52.0, 6.0, light(RED, 0.35));
    x.disc(78.0, 50.0, 2.0, 0xFFFFFF);
}
fn white_coat(x: &mut Px) {
    x.plate(80.0, 96.0, &[(-13.0, 0.0), (13.0, 0.0), (24.0, 9.0), (26.0, 30.0), (-26.0, 30.0), (-24.0, 9.0)], &tones(0xF2F5FA));
    x.rect(79.0, 97.0, 2.0, 29.0, 0xC6CDE6);
    x.rect(88.0, 106.0, 8.0, 8.0, 0xD9DEEA);
    x.rect(90.0, 102.0, 2.0, 6.0, PURPLE);
}
/// The stamp's lever, pulled over to `a`.
fn lever(x: &mut Px, a: f64) {
    let (px, y) = (50.0 - 24.0 * a.sin(), 132.0 - 34.0 * a.cos());
    x.line_by(50.0, 132.0, px, y, STEEL, 3.0);
    x.disc(px, y, 5.0, RED);
    slab(x, 42.0, 130.0, 16.0, 10.0, &tones(0x5E6680));
    hand(x, px + 6.0, y + 6.0, 0xFFFFFF);
}
/// A clipboard: each thing is ticked off as it's done.
fn clipboard(x: &mut Px, t: f64) {
    slab(x, 96.0, 92.0, 20.0, 26.0, &tones(0xC98A4B));
    x.rect(98.0, 95.0, 16.0, 21.0, 0xFFFFFF);
    x.rect(102.0, 90.0, 8.0, 4.0, STEEL);
    for (i, at) in [STAMP + 0.1, 3.1, 4.0].into_iter().enumerate() {
        let y = 100.0 + i as f64 * 6.0;
        x.line(100.0, y, 101.0, y + 2.0, if t > at { GREEN } else { 0xC9C0D0 });
        if t > at {
            x.line(101.0, y + 2.0, 104.0, y - 2.0, GREEN);
        }
        x.rect(106.0, y, 7.0, 1.0, 0x8E8470);
    }
    hand(x, 98.0, 110.0, SKIN);
}
/// The wheel that runs the belt.
fn wheel(x: &mut Px, a: f64, c: C) {
    x.plate(112.0, 122.0, &[(-5.0, -8.0), (5.0, -8.0), (7.0, 12.0), (-7.0, 12.0)], &tones(0x5E6680));
    x.ring_by(112.0, 108.0, (14.0, 14.0), c, 3.0);
    for i in 0..4 {
        let (s, z) = (a + i as f64 * TAU / 4.0).sin_cos();
        x.line_by(112.0, 108.0, 112.0 + 13.0 * z, 108.0 + 13.0 * s, c, 2.0);
    }
    hand(x, 112.0 + 13.0 * a.cos(), 108.0 + 13.0 * a.sin(), SKIN);
}
/// A little stamp of its own, `s` of the way down onto a ticket.
fn own_stamp(x: &mut Px, s: f64, inked: bool, c: C) {
    let y = 92.0 + 12.0 * s;
    x.plate(112.0, r(y), &[(-3.0, -12.0), (3.0, -12.0), (3.0, 0.0), (8.0, 4.0), (8.0, 9.0), (-8.0, 9.0), (-8.0, 4.0), (-3.0, 0.0)], &tones(c));
    x.rect(104.0, y + 8.0, 17.0, 2.0, GREEN);
    hand(x, 112.0, y - 10.0, SKIN);
    slab(x, 100.0, 112.0, 25.0, 7.0, &tones(0xF7F0DC));
    if inked {
        x.words("OK", 112.0, 113.0, 1.0, GREEN, None, flat);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let pull = bump(t, STAMP - 0.25, STAMP + 0.2);
    // (at the lever, and then right under the machine)
    let (at, under) = (Spot { x: 384.0, y: 338.0, s: 0.54 }, Spot { x: 247.0, y: 366.0, s: 0.54 });
    let mut p = path(t, &[(0.35, cx.home), (1.15, at), (5.15, at), (5.6, under), (6.1, under), (7.5, cx.home)]);
    p.y += 8.0 * pull;
    see(&mut e, p, 130.0, 400.0, keys(t, &[(1.15, 0.0), (1.35, 1.0), (1.95, 1.0), (2.1, 0.0)]));
    see(&mut e, p, 270.0, 410.0, 0.8 * keys(t, &[(2.15, 0.0), (2.4, 1.0), (4.7, 1.0), (4.9, 0.0)]));
    gasp(&mut e, bump(t, 5.5, 6.05) * 1.2);
    if t > 5.55 && t < 6.05 {
        e.x += 5.0 * (t * 40.0).sin();
    }
    e.joyful(t, 3.15, 3.9, 6.0);
    e.blink(t, 4.5);
    blink_waiting(&mut e, t, cx, 4.9);
    e.joyful(t, 6.15, 7.9, 5.0);
    let (net, bow, coat, holds) = (dressed(t, 0.75, 5.4, 0), dressed(t, 5.72, 7.5, 0), dressed(t, 0.75, 6.7, 0), dressed(t, 1.05, 5.0, 0));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        if t < 5.5 {
            don_from(x, &e, coat, 0.0, white_coat);
        }
        dark_face(x, &e, coat, FACE);
    }));
    a.over = Some(Box::new(move |x| {
        don(x, &e, net, |x| hair_net(x, 0x5AA8E8));
        don_from(x, &e, bow, 0.0, big_bow);
        if holds > 0.0 {
            thinned(x, holds, |x| lever(x, 0.5 - pull));
        }
    }));
    a
}
/// How far down the shelf's stamps are: one after another, again and again.
fn stamping(now: f64, t: f64, i: usize) -> f64 {
    let first = 0.9 + i as f64 * 0.1;
    if now < first { 0.0 } else { bump((now - first) % 0.9, 0.0, 0.4) * keys(t, &[(5.3, 1.0), (5.45, 0.0)]) }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    const ON: (f64, f64) = (0.7, 6.5);
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let w = dressed(t, ON.0, ON.1, i);
        let (held, holds): (f64, Art) = match i {
            0 => {
                let (k, held) = trip(q, cx, i, t, &Place { x: 26.0, y: 398.0, s: 0.34, go: 0.5, back: 6.4 }, ON);
                let x = q.x + 100.0;
                peek(q, x, 420.0, k * keys(t, &[(1.3, 0.0), (1.5, 1.0), (2.2, 1.0), (2.4, 0.0)]));
                gasp(&mut q.e, bump(t, STAMP - 0.05, 2.2));
                peek(q, 300.0, 330.0, k * keys(t, &[(5.4, 0.0), (5.6, 1.0), (6.2, 1.0), (6.4, 0.0)]));
                q.e.joyful(t, 5.95, 6.6, 4.0);
                (held, Box::new(move |x| clipboard(x, t)))
            }
            1 => {
                let (k, held) = trip(q, cx, i, t, &Place { x: 200.0, y: 496.0, s: 0.3, go: 0.6, back: 6.4 }, ON);
                if t < 1.45 || t > 1.95 && t < 2.45 || t > 5.35 && t < 6.4 {
                    q.e.y += 5.0 * (t * 14.0).sin();
                } else {
                    peek(q, 270.0, 390.0, k * 0.8);
                }
                gasp(&mut q.e, bump(t, STAMP - 0.05, 2.2));
                q.e.joyful(t, 5.95, 6.6, 4.0);
                (held, Box::new(move |x| wheel(x, run(t) * 0.35, c)))
            }
            _ => {
                let s = stamping(cx.c, t, i);
                q.e.y += 6.0 * s;
                q.e.joyful(t, 5.95, 6.7, 5.0);
                (w, Box::new(move |x| own_stamp(x, s, t > 1.1 + i as f64 * 0.1, c)))
            }
        };
        with_face(q, held);
        // (the clipboard is nowhere near the text box)
        dress(q, w, held, i == 1, move |x| hair_net(x, c), holds);
    }
}
