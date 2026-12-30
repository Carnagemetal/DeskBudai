//! Down The Pole: the bell goes, and the leader slides down the pole into its boots and helmet. The hose is stronger than it
//! looks, and in the end carries it back up. The others turn the tap, steer the engine and lose their hats.

use super::a02::{swing, toss};
use super::a02b::{Part, behind, cut, dim, dress};
use super::a04::{idle, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;

const PRESS: f64 = 4.6;
/// Down on the mat; and up again on the water.
const LAND: f64 = 1.05;
const JET: f64 = 4.85;
const WAIT: (f64, f64) = (4.45, 4.55);
/// Where the pole is, in squares.
const POLE: f64 = 112.0;

pub const SCENE: Scene = Scene {
    id: "A2D",
    name: "Down The Pole",
    when: When::Urgent,
    len: |_| 7.6,
    wait: Some(WAIT),
    read: 0.26,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = (0..4).map(|i| (60.0 + i as f64 * 110.0, 1320.0, 1310.0, 100.0, 0.15, Square)).collect();
        l.push((360.0, 1300.0, 300.0, 680.0, 0.12, Hiss));
        l.extend(thud(LAND));
        l.extend(pop(1.35));
        l.extend(thud(1.6));
        l.extend([2200.0, 2500.0, 2800.0].map(|a| (a, 1100.0, 600.0, 60.0, 0.1, Sine)));
        l.push((3100.0, 900.0, 1600.0, 1500.0, 0.08, Hiss));
        l.extend(pop(PRESS));
        l.extend([(JET * 1000.0, 500.0, 2200.0, 1500.0, 0.17, Hiss), (JET * 1000.0, 220.0, 880.0, 1100.0, 0.09, Sine)]);
        l.extend(tune(6.35, &[784.0, 1047.0], 0.1, 100.0, Square));
        l
    },
    sample: || Said::new("URGENT \u{b7} MUM", "Can you come to the car?", &["On My Way", "Dismiss"], true),
    paint,
    words: |t, _, g| dim(g, on(t), 0.05, |_, _| {}),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(0.04, 0.0), (0.26, 1.0), (PRESS + 0.35, 1.0), (PRESS + 0.65, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, PRESS, PRESS + 0.28));
    }),
    shake: |t| 5.0 * swing(t, LAND, 9.0, 36.0).abs(),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.05, 0.0), (0.35, 1.0), (6.0, 1.0), (6.6, 0.0)])
}
/// Where the leader is, and how far it's on its way back up.
fn leader(t: f64, cx: &Cx) -> (Spot, f64) {
    let h = cx.home;
    let (k, d) = (keys(t, &[(0.08, 0.0), (0.42, 1.0)]), cl((t - 0.36) / (LAND - 0.36)));
    let up = keys(t, &[(JET, 0.0), (6.75, 1.0)]);
    // (the hose pulls it about)
    let pulls = keys(t, &[(3.1, 0.0), (3.4, 1.0), (PRESS + 0.2, 1.0), (JET, 0.0)]);
    let x = mix(h.x, POLE * CP, k) + 9.0 * pulls * (t * 11.0).sin();
    let y = mix(mix(h.y, 70.0, k), 420.0, ease(d * 0.92 + 0.08) - ease(0.08) * (1.0 - d)) + 5.0 * pulls * (t * 17.0).sin();
    let s = mix(h.s, 0.78, ease((t - 0.1) / 0.8));
    (Spot { x: mix(x, h.x, up) - 70.0 * (PI * up).sin() * (up * 7.0).sin(), y: mix(y, h.y, up), s: mix(s, h.s, up) }, up)
}

// ------------------------------------------------------------------------------- the station ---

fn station(x: &mut Px, clock: f64) {
    x.rect(0.0, 44.0, 160.0, 145.0, 0x6E2F2A);
    for j in 0..19 {
        for i in -1..11 {
            let (a, y) = (i as f64 * 16.0 + (j % 2) as f64 * 8.0, 44.0 + j as f64 * 8.0);
            let c = if rnd((i * 7 + j * 13) as f64) > 0.72 { 0x9A4A3C } else if rnd((i * 3 + j * 5) as f64) > 0.6 { 0x7F3A30 } else { 0x8B4236 };
            x.rect(a + 1.0, y + 1.0, 15.0, 7.0, c);
            x.rect(a + 1.0, y + 1.0, 15.0, 1.0, 0xA85A48);
        }
    }
    x.rect(0.0, 176.0, 160.0, 13.0, 0x4A4E5C);
    x.rect(0.0, 176.0, 160.0, 1.0, 0x8E93A8);
    for i in (0..160).step_by(24) {
        x.line(i as f64, 189.0, i as f64 + 8.0, 177.0, 0x3B3E49);
    }
    // a dial on the wall
    x.disc(136.0, 104.0, 12.0, 0x3B1A18);
    x.disc(136.0, 104.0, 11.0, 0xE8EAF2);
    for i in 0..12 {
        let (s, z) = (i as f64 / 12.0 * TAU).sin_cos();
        x.dot(136.0 + z * 9.0 - 0.5, 104.0 + s * 9.0 - 0.5, 0x23262F);
    }
    x.line_by(136.0, 104.0, 136.0, 97.0, 0x23262F, 2.0);
    let (s, z) = (clock * 2.0).sin_cos();
    x.line(136.0, 104.0, 136.0 + 7.0 * s, 104.0 - 7.0 * z, 0xD8303A);
}
/// The pole, with its foot this far up, and the mat under it once it's down.
fn pole(x: &mut Px, up: f64) {
    for (dx, w, c) in [(-3.0, 7.0, 0x8A5A10), (-2.0, 5.0, 0xE9B63A), (-1.0, 1.0, 0xFFF1B8), (2.0, 1.0, 0xB07A12)] {
        x.rect(POLE + dx, 44.0, w, 136.0 - up, c);
    }
    if up < 5.0 {
        for (y, rx, ry, c) in [(181.0, 20.0, 4.0, 0x23262F), (180.0, 19.0, 3.4, 0xD8303A), (180.0, 12.0, 2.0, 0xF4F5FA), (180.0, 6.0, 1.0, 0xD8303A)] {
            x.oval(POLE, y, rx, ry, c);
        }
    }
}
fn engine(x: &mut Px, a: f64, clock: f64) {
    x.plate_by(a, 184.0, &[(-29.0, -68.0), (29.0, -68.0), (31.0, -4.0), (-31.0, -4.0)], &tones(0xD8303A), 0.25, 0.0);
    x.rect(a - 25.0, 121.0, 50.0, 24.0, 0x15171D);
    x.rect(a - 24.0, 122.0, 48.0, 22.0, 0x33527A);
    x.line_by(a - 20.0, 142.0, a - 8.0, 123.0, 0x6FA0D0, 3.0);
    x.line_by(a + 8.0, 142.0, a + 16.0, 126.0, 0x5688B8, 2.0);
    x.rect(a - 31.0, 147.0, 62.0, 3.0, 0xF4F5FA);
    x.words("FIRE", a, 152.0, 2.0, 0xFFD766, Some(0x7A1420), flat);
    for q in [-21.0, 21.0] {
        x.disc(a + q, 170.0, 6.0, 0x8E93A8);
        x.disc(a + q, 170.0, 4.6, 0xFFF1B8);
    }
    for i in 0..5 {
        x.rect(a - 11.0, 164.0 + i as f64 * 3.0, 22.0, 2.0, if i % 2 > 0 { 0x565B6C } else { 0xC6CBDA });
    }
    x.rect(a - 33.0, 179.0, 66.0, 5.0, 0xC6CBDA);
    x.rect(a - 33.0, 183.0, 66.0, 1.0, 0x565B6C);
    for q in [-23.0, 23.0] {
        x.rect(a + q - 5.0, 184.0, 10.0, 5.0, 0x15171D);
    }
    for (q, late) in [(-16.0, 0.0), (16.0, PI)] {
        let v = 0.5 + 0.5 * (clock * 4.0 + late).sin();
        x.glow(a + q, 113.0, 13, 0x5AA8FF, v * 0.7);
        x.rect(a + q - 6.0, 111.0, 12.0, 5.0, blend(0x1D3E7A, 0x8FD0FF, v));
    }
    x.rect(a - 10.0, 112.0, 20.0, 4.0, 0xC6CBDA);
}
/// The hose from the engine to the nozzle, `long` of it there: it wriggles once the water's in it.
fn hose(x: &mut Px, (ex, ey): (f64, f64), long: f64, full: f64, up: f64, clock: f64) {
    for i in (0..=70).take_while(|i| *i as f64 <= 70.0 * long) {
        let q = i as f64 / 70.0;
        let mid = (PI * q).sin();
        let a = mix(64.0, ex, q) + 3.0 * (q * 9.0 + clock * 6.0).sin() * full * mid;
        let y = (mix(172.0, ey, q) + 16.0 * mid * (1.0 - up) + 3.0 * (q * 12.0 - clock * 9.0).sin() * full * mid).min(186.0);
        x.disc(a, y, 2.6, if i % 6 < 1 { 0x8A6A3A } else { 0xD9B27A });
        x.dot(a - 1.0, y - 2.0, 0xFFE7C0);
    }
}
/// The water the leader rides on, `u` of its strength, from here down.
fn jet(x: &mut Px, a: f64, y: f64, u: f64, clock: f64) {
    let mut j = y.max(44.0);
    while j < 188.0 {
        let w = (2.5 + (j - y) / 60.0 * 5.0) * u;
        let m = a + (POLE - 10.0 - a) * cl((j - y) / 110.0) + 1.5 * (j * 0.3 - clock * 24.0).sin();
        x.rect(m - w, j, 2.0 * w, 1.0, 0x5B9CE0);
        x.rect(m - w * 0.5, j, w * 0.8, 1.0, 0xCFE6FF);
        x.dot(m + w - 1.0, j, 0x2F6CB2);
        j += 1.0;
    }
    for i in 0..30 {
        let n = i as f64;
        let (q, d) = ((clock * 1.9 + rnd(n)) % 1.0, (rnd(n + 40.0) - 0.5) * 2.0);
        x.disc(POLE - 8.0 + d * 66.0 * q * u, 187.0 - 34.0 * (PI * q).sin() * (1.0 - d.abs() * 0.6), 1.0 + 2.4 * (1.0 - q) * u, if i % 2 > 0 { 0xCFE6FF } else { 0x8FC0F2 });
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, clock) = (on(t), cx.c);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k, 0.0, |x| station(x, clock));
    let away = (1.0 - keys(t, &[(0.1, 0.0), (0.5, 1.0), (5.7, 1.0), (6.3, 0.0)])) * 150.0;
    let (p, up) = leader(t, cx);
    let (px, py) = (p.x / CP, p.y / CP);
    let m = &mut l.m;
    pole(m, away);
    engine(m, 33.0 - away * 0.7 + if t < PRESS { 0.6 * (clock * 30.0).sin() } else { 0.0 }, clock);
    let long = keys(t, &[(1.75, 0.0), (2.1, 1.0), (5.7, 1.0), (6.1, 0.0)]);
    if long > 0.0 {
        hose(m, (px - 10.0, py + 16.0), long, keys(t, &[(2.9, 0.25), (3.2, 1.0)]), up, clock);
    }
    if t > JET - 0.05 && t < 6.6 {
        jet(m, px - 10.0, py + 20.0, cl((t - JET) / 0.25) * (1.0 - cl((t - 6.0) / 0.5)), clock);
    } else if t > 2.2 && t < PRESS + 0.2 {
        let (a, y) = (px - 13.0, py + 16.0);
        if keys(t, &[(3.0, 0.0), (3.3, 1.0)]) < 0.5 {
            // (first there's only a drop, and another)
            for u in [2.2, 2.5, 2.8].map(|a| (t - a) / 0.35).into_iter().filter(|u| *u > 0.0 && *u < 1.0) {
                m.disc(a - 5.0, y + 3.0 + 22.0 * u * u, 1.6, 0x8FC0F2);
            }
        } else {
            for i in 0..46 {
                let n = i as f64;
                let u = (clock * 2.2 + n / 46.0) % 1.0;
                l.f.rect(a - 4.0 - 30.0 * u + (rnd(n) - 0.5) * 7.0 * u, y + 1.0 + 26.0 * u * u, 2.0, 2.0, if i % 3 > 0 { 0x8FC0F2 } else { 0xE4F2FF });
            }
        }
    }
    cut(m);
    cut(&mut l.f);
}

// ------------------------------------------------------------------------------ what they wear ---

/// A fire helmet with its brim at `y`.
fn helmet(x: &mut Px, c: C, y: f64) {
    let t = tones(c);
    x.plate(80.0, y, &[(-22.0, 0.0), (-20.0, -12.0), (-10.0, -20.0), (10.0, -20.0), (20.0, -12.0), (22.0, 0.0)], &t);
    x.rect(78.0, y - 25.0, 5.0, 23.0, t[3]);
    x.rect(78.0, y - 25.0, 1.0, 23.0, t[4]);
    x.plate(80.0, y, &[(-31.0, 3.0), (-24.0, -3.0), (24.0, -3.0), (31.0, 3.0), (20.0, 2.0), (-20.0, 2.0)], &t);
    x.plate(80.0, y - 9.0, &[(-7.0, -7.0), (7.0, -7.0), (6.0, 4.0), (0.0, 8.0), (-6.0, 4.0)], &tones(0xF0C04A));
    x.rect(79.0, y - 13.0, 3.0, 7.0, 0x8A5A10);
}
fn boots(x: &mut Px, c: C, y: f64) {
    let t = tones(c);
    for q in [-1.0, 1.0] {
        let (right, left) = if q > 0.0 { (11.0, -7.7) } else { (7.7, -11.0) };
        x.plate(80.0 + q * 13.0, y, &[(-7.0, -13.0), (7.0, -13.0), (7.0, 0.0), (right, 2.0), (right, 7.0), (left, 7.0), (left, 2.0), (-7.0, 0.0)], &t);
        x.rect(80.0 + q * 13.0 - 7.0, y - 13.0, 14.0, 2.0, t[4]);
    }
}
fn nozzle(x: &mut Px, turn: f64) {
    x.with(|x| {
        x.shift(66.0, 99.0);
        x.turn(turn);
        x.plate(0.0, 0.0, &[(-17.0, -4.0), (-2.0, -6.0), (12.0, -6.0), (12.0, 6.0), (-2.0, 6.0), (-17.0, 4.0)], &tones(0xE9B63A));
        x.rect(2.0, -7.0, 5.0, 14.0, 0xD8303A);
    });
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let (p, up) = leader(t, cx);
    let lands = bump(t, LAND - 0.03, LAND + 0.35);
    e.open = 1.0 - 0.65 * lands;
    e.h = 1.0 + 0.12 * bump(t, 0.4, LAND);
    e.x = keys(t, &[(1.7, 0.0), (2.0, -11.0), (2.9, -11.0), (3.1, 0.0)]);
    e.y = 6.0 * lands + keys(t, &[(2.2, 0.0), (2.4, 9.0), (2.9, 9.0), (3.05, 0.0)]);
    e.size = 1.0 + 0.13 * keys(t, &[(3.1, 0.0), (3.3, 1.0), (4.5, 1.0), (4.7, 0.0)]) + 0.12 * bump(t, JET, 5.6);
    e.roll = 0.12 * (up * 9.0).sin() * (PI * up).sin();
    e.blink(t, 2.1);
    e.joyful(t, 5.4, 6.95, 0.0);
    idle(&mut e, t, cx, WAIT.1, 1.2);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        let (dx, off) = (e.x / SQ, cl((t - 6.0) / 0.6));
        let has = keys(t, &[(LAND, 0.0), (LAND + 0.15, 1.0), (5.9, 1.0), (6.2, 0.0)]);
        if has > 0.0 {
            let mut l = Px::new(160, 160);
            boots(&mut l, 0xF2C63A, 117.0);
            l.thin(has);
            x.show(&l, 0.0, -4.0 * bump(t, 1.3, 1.6));
        }
        if t > 1.3 && off < 1.0 {
            let mut hat = Px::new(160, 160);
            helmet(&mut hat, 0xD8303A, 69.0 + keys(t, &[(1.3, -70.0), (1.6, 0.0)]) - 5.0 * bump(t, 1.6, 1.85));
            if off > 0.0 {
                toss(x, &hat, 58.0, off, dx);
            } else {
                x.show(&hat, dx, e.y / SQ);
            }
        }
        let holds = keys(t, &[(1.9, 0.0), (2.1, 1.0), (5.9, 1.0), (6.2, 0.0)]);
        if holds > 0.0 {
            thinned(x, holds, |x| nozzle(x, if up > 0.0 { -1.1 * ease((t - JET + 0.1) / 0.25) } else { 0.0 }));
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        idle(&mut q.e, t, cx, WAIT.1, 0.6 + n * 0.5);
        match i {
            0 => {
                let full = keys(t, &[(2.9, 0.0), (3.2, 1.0)]);
                let x = 206.0 + if t > 1.6 && t < PRESS { 1.4 * (clock * 30.0).sin() * full } else { 0.0 };
                let (k, w) = Part { ways: (1, 2), ..Part::new(0.55, 5.6) }.go(q, cx, i, t, (x, 462.0, 0.42));
                q.look(k * (1.0 - q.e.joy), 205.0, 520.0);
                let turn = 2.4 * (clock - 0.8 * (t - 5.0).max(0.0)) + 0.6 * (clock * 8.0).sin() * ease((t - 2.9) / 0.2);
                dress(q, w, move |x| helmet(x, c, 69.0), move |x| hydrant(x, turn));
            }
            1 => {
                // (its helmet is too big)
                let y = 444.0 + keys(t, &[(1.75, 0.0), (2.0, 6.0), (2.2, 0.0)]);
                let (k, w) = Part { long: 0.75, ..Part::new(0.95, 6.15) }.go(q, cx, i, t, (412.0, y, 0.42));
                q.e.open *= 1.0 - 0.6 * bump(t, 1.6, 1.95);
                q.e.y += k * 8.0 * (clock * 2.6).sin() * (1.0 - q.e.joy);
                let slips = 11.0 * keys(t, &[(2.1, 0.0), (2.4, 1.0), (3.0, 1.0), (3.15, 0.0), (3.7, 0.0), (3.95, 1.0), (4.3, 1.0), (4.45, 0.0)]);
                dress(q, w, move |x| helmet(x, c, 69.0 + slips), |x| boots(x, 0xFF8AC0, 118.0));
            }
            2 => {
                let (k, w) = Part { ways: (1, 1), ..Part::new(0.6, 5.65) }.go(q, cx, i, t, (33.0 * CP, 372.0, 0.34));
                q.look(k * (1.0 - q.e.joy), 93.0 + 160.0 * (clock * 2.4).sin(), 350.0);
                dress(q, w, move |x| helmet(x, c, 69.0), move |x| wheel(x, 0.5 * (clock * 5.0).sin()));
            }
            _ => {
                let w = Part::new(0.8, 5.7).stay(t, i);
                dress(q, w, move |x| helmet(x, c, 69.0), move |x| bucket(x, 80.0 + 13.0 * (clock * 4.0 + n * 1.6).sin(), c));
            }
        }
    }
}
/// With a wheel on it to open it.
fn hydrant(x: &mut Px, turn: f64) {
    x.plate(80.0, 133.0, &[(-13.0, -20.0), (13.0, -20.0), (11.0, -2.0), (15.0, -1.0), (15.0, 3.0), (-15.0, 3.0), (-15.0, -1.0), (-11.0, -2.0)], &tones(0xE9A91C));
    x.ring_by(80.0, 107.0, (15.0, 7.0), 0x7A1420, 3.0);
    x.ring_by(80.0, 106.0, (15.0, 7.0), 0xFF5A4A, 2.0);
    for i in 0..4 {
        let (s, z) = (turn + i as f64 * 1.57).sin_cos();
        x.line_by(80.0, 106.0, 80.0 + z * 14.0, 106.0 + s * 6.0, 0xFF5A4A, 2.0);
    }
    x.disc(80.0, 106.0, 3.0, 0xF4F5FA);
}
/// The engine's steering wheel.
fn wheel(x: &mut Px, turn: f64) {
    let (s, z) = turn.sin_cos();
    x.ring_by(80.0, 108.0, (17.0, 9.0), 0x15171D, 3.0);
    x.line_by(80.0 - z * 16.0, 108.0 - s * 8.0, 80.0 + z * 16.0, 108.0 + s * 8.0, 0x15171D, 3.0);
}
fn bucket(x: &mut Px, a: f64, c: C) {
    let mut u = PI;
    while u < TAU {
        x.dot(a + u.cos() * 9.0, 101.0 + u.sin() * 6.0, 0xC6CBDA);
        u += 0.1;
    }
    x.plate(a, 103.0, &[(-10.0, -2.0), (10.0, -2.0), (7.0, 11.0), (-7.0, 11.0)], &tones(c));
    x.oval(a, 101.0, 9.0, 2.0, 0x8FC0F2);
}
