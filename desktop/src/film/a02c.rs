//! Lighthouse: a storm in the chat, and the leader in a very small boat. The lighthouse's beam goes out over the sea and always
//! comes back to the words. Then it's calm, and the sun comes up. The others keep the light, or float about.

use super::a02::swing;
use super::a02b::{Part, back, behind, dim, dress};
use super::a04::{idle, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;

const PRESS: f64 = 4.6;
const WAIT: (f64, f64) = (3.4, 4.4);
/// The lighthouse's lamp.
const LAMP: (f64, f64) = (26.0, 98.0);

pub const SCENE: Scene = Scene {
    id: "A2C",
    name: "Lighthouse",
    when: When::Urgent,
    len: |_| 7.8,
    wait: Some(WAIT),
    read: 0.26,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(60.0, 140.0, 70.0, 900.0, 0.22, Hiss), (300.0, 98.0, 96.0, 900.0, 0.26, Sine), (320.0, 147.0, 145.0, 900.0, 0.14, Sine)];
        l.extend([1200.0, 2300.0, 3400.0].map(|a| (a, 500.0, 160.0, 900.0, 0.09, Hiss)));
        l.push((3000.0, 98.0, 96.0, 800.0, 0.14, Sine));
        l.extend(pop(PRESS));
        l.extend(tune(PRESS + 0.35, &[523.0, 659.0, 784.0, 1047.0], 0.1, 150.0, Sine));
        l.push((5700.0, 300.0, 900.0, 700.0, 0.09, Hiss));
        l
    },
    sample: || Said::new("URGENT \u{b7} ALEX", "Please ring me now", &["On My Way", "Dismiss"], true),
    paint,
    words: |t, cx, g| {
        // (they float too)
        let u = risen(t) * (1.0 - calm(t) * 0.7);
        dim(g, on(t), 0.16, |g, i| {
            let n = i as f64;
            g.shift(0.0, 8.0 * u * (cx.c * 2.3 + n * 1.4).sin());
            let y = g.place(i).1 + 25.0;
            g.about(200.0, y, 0.035 * u * (cx.c * 1.9 + n * 2.0).sin(), 1.0);
        });
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(0.04, 0.0), (0.26, 1.0), (PRESS + 0.35, 1.0), (PRESS + 0.65, 0.0)]);
        let h = g.notice(14.0, 134.0, 420.0, k, cx.press(t, PRESS, PRESS + 0.28));
        if k > 0.9 {
            // the beam on it
            let lit = cl(1.0 - (beam(t, cx.c) + 0.32) / 0.45);
            g.with(|g| {
                g.alpha(lit * 0.85);
                g.round(14.0, 134.0, 420.0, h, 16.0, None, Some((0xFFE7A8, 3.4)));
                g.alpha(0.12);
                g.round(14.0, 134.0, 420.0, h, 16.0, Some(0xFFE7A8), None);
            });
        }
    }),
    shake: |t| 2.0 * swing(t, 0.3, 4.0, 20.0).abs(),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.05, 0.0), (0.35, 1.0), (5.7, 1.0), (6.5, 0.0)])
}
/// How far the storm is over.
fn calm(t: f64) -> f64 {
    keys(t, &[(PRESS + 0.2, 0.0), (5.6, 1.0)])
}
/// How far the sea and the lighthouse are up.
fn risen(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.9, 1.0), (5.9, 1.0), (6.8, 0.0)])
}
/// Which way the beam goes: out over the sea and back to the words, every 2.8 s.
fn beam(t: f64, clock: f64) -> f64 {
    if t < 0.35 { -0.32 } else { -0.32 + 0.44 * (1.0 - ((clock - 0.35) * 2.25).cos()) }
}
/// How far wave `n` (0 is the furthest) is down at `x`.
fn wave(x: f64, t: f64, clock: f64, n: usize) -> f64 {
    let k = n as f64;
    (3.4 * (x * 0.065 + clock * 2.3 + k * 2.0).sin() + 1.7 * (x * 0.15 - clock * 3.0 + k).sin()) * (1.0 - 0.72 * calm(t))
}
fn swell(x: &mut Px, t: f64, clock: f64, n: usize) {
    let c = [[0x1D3E63, 0x2C5B87, 0x9CC6E6], [0x173454, 0x234E78, 0xBFE0F5], [0x112842, 0x1B4066, 0xE2F3FF]][n];
    let top = 215.0 - (215.0 - [156.0, 168.0, 181.0][n]) * risen(t);
    let runs = r(clock * 14.0) as i32 * if n % 2 > 0 { 1 } else { -1 } + n as i32 * 30;
    for i in 0..160 {
        let (a, w) = (i as f64, wave(i as f64, t, clock, n));
        let y = r(top + w);
        x.rect(a, y, 1.0, 215.0 - y, c[0]);
        x.rect(a, y, 1.0, 3.0, c[1]);
        if w < 1.5 {
            x.dot(a, y, c[2]);
        }
        if n == 0 || (i + runs).rem_euclid(23) < 5 {
            x.dot(a, y + 7.0 + n as f64, c[1]);
        }
    }
}
fn lamp(t: f64) -> C {
    blend(0xFFE39A, 0xFFD0A0, calm(t))
}

fn sky(x: &mut Px, clock: f64, calm: f64) {
    let day = [0x2F4F86, 0x5E6FA0, 0xA987A0, 0xE8A98A, 0xFFD3A0];
    let l: Vec<C> = [0x0B1220, 0x101B2E, 0x16263E, 0x1D334F, 0x274463].iter().zip(day).map(|(a, b)| blend(*a, b, calm)).collect();
    x.bands(160.0, 44.0, 170.0, &l);
    for i in 0..9 {
        let a = (i as f64 * 37.0 + clock * (5 + i % 3 * 3) as f64) % 210.0 - 25.0;
        let c = blend(if i % 2 > 0 { 0x22304A } else { 0x1A2740 }, 0xF2C4B0, calm * 0.8);
        for (dx, dy, rad) in [(-9.0, 2.0, 7.0), (0.0, -1.0, 9.0), (10.0, 2.0, 7.0)] {
            x.oval(a + dx, 58.0 + (i % 4) as f64 * 11.0 + dy, rad, rad * 0.6, c);
        }
    }
    if calm > 0.0 {
        x.disc(110.0, 170.0 - 20.0 * calm, 14.0, 0xFFE7A8);
    }
}
/// On its rocks, `dy` lower than it will be.
fn lighthouse(x: &mut Px, dy: f64, lamp: C) {
    let a = LAMP.0;
    for (dx, y, rad) in [(-13.0, 182.0, 11.0), (4.0, 180.0, 15.0), (20.0, 184.0, 10.0)] {
        x.disc(a + dx, y + dy, rad, 0x1A2030);
        x.disc(a + dx - 1.0, y - 1.0 + dy, rad - 1.5, 0x38425A);
        x.disc(a + dx - 3.0, y - 4.0 + dy, rad * 0.5, 0x566280);
    }
    for j in 0..68 {
        let w = 8.0 + j as f64 * 0.085;
        let [lit, plain, shade] = if (j + 4) / 12 % 2 > 0 { [0xFF8A7A, 0xD8403A, 0x8A1E22] } else { [0xFFFFFF, 0xE8EAF2, 0x9DA3B5] };
        for i in -(w as i32)..=w as i32 {
            let v = i as f64 / w;
            x.dot(a + i as f64, 106.0 + j as f64 + dy, if v < -0.5 { lit } else if v > 0.45 { shade } else { plain });
        }
    }
    for y in [126.0, 150.0] {
        x.rect(a - 2.0, y + dy, 5.0, 7.0, 0x15171D);
        x.rect(a - 1.0, y + 1.0 + dy, 3.0, 5.0, 0xFFD766);
    }
    x.rect(a - 12.0, 104.0 + dy, 25.0, 3.0, 0x3B3E49);
    x.rect(a - 12.0, 104.0 + dy, 25.0, 1.0, 0xC6CBDA);
    x.rect(a - 7.0, 91.0 + dy, 15.0, 13.0, 0x23262F);
    x.rect(a - 6.0, 92.0 + dy, 13.0, 11.0, lamp);
    x.rect(a, 92.0 + dy, 1.0, 11.0, 0x8A6A20);
    x.plate(a + 0.5, 91.0 + dy, &[(-10.0, 0.0), (0.0, -5.0), (10.0, 0.0)], &tones(0xD8403A));
}
fn light_beam(x: &mut Px, dy: f64, angle: f64, k: f64, c: C) {
    for j in 44..189 {
        for i in LAMP.0 as i32 + 7..160 {
            let (a, b) = (i as f64 - LAMP.0, j as f64 - LAMP.1 - dy);
            let q = (b.atan2(a) - angle).abs();
            if q < 0.24 && (bay(i, j) + 0.5) / 16.0 < (1.0 - q / 0.24) * 0.8 * k * (1.0 - 0.45 * a / 134.0) {
                x.dot(i as f64, j as f64, c);
            }
        }
    }
    x.glow(LAMP.0, LAMP.1 + dy, 20, 0xFFF1B8, 0.7 * k);
}

fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, calm, clock) = (on(t), calm(t), cx.c);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k * 0.95, 0.0, |x| sky(x, clock, calm));
    for n in (0..60).map(f64::from).filter(|n| calm < 1.0 && rnd(n + 9.0) <= k * (1.0 - calm)) {
        let u = (clock * 1.5 + rnd(n)) % 1.0;
        let x = 170.0 * rnd(n + 80.0) - 30.0 * u;
        l.b.line(x, 44.0 + 145.0 * u, x - 2.0, 50.0 + 145.0 * u, 0x4A6A92);
    }
    let up = risen(t);
    let dy = (1.0 - up) * 110.0;
    let mut sea = Px::new(SW, SH);
    swell(&mut sea, t, clock, 0);
    if up > 0.0 {
        lighthouse(&mut sea, dy, lamp(t));
    }
    let shines = keys(t, &[(0.05, 0.0), (0.3, 1.0), (5.5, 1.0), (6.1, 0.0)]) * (1.0 - 0.55 * calm);
    if shines > 0.0 {
        light_beam(&mut sea, dy, beam(t, clock), shines, lamp(t));
    }
    swell(&mut sea, t, clock, 1);
    sea.clear(0.0, 0.0, 160.0, 44.0);
    l.m.show(&sea, 0.0, 0.0);
    if up > 0.02 {
        swell(&mut l.f, t, clock, 2);
        l.f.clear(0.0, 0.0, 160.0, 44.0);
        // spray off the rocks
        for n in (0..10).map(f64::from).filter(|_| calm < 0.6 && up > 0.9) {
            let u = (clock * 1.1 + n / 10.0) % 1.0;
            l.f.rect(LAMP.0 + 18.0 + 14.0 * u * rnd(n), 182.0 - 22.0 * (PI * u).sin() * rnd(n + 5.0), 2.0, 2.0, 0xCFE6FF);
        }
    }
}

/// The boat the leader sits in, with its oars, and its paper hat.
fn boat(x: &mut Px, row: f64, dip: f64, dx: f64) {
    let t = tones(0xA5683A);
    x.plate_by(80.0, 95.0, &[(-40.0, 0.0), (40.0, 0.0), (30.0, 20.0), (-30.0, 20.0)], &t, 0.2, 0.0);
    x.rect(37.0, 93.0, 86.0, 4.0, 0xD9A066);
    x.rect(37.0, 93.0, 86.0, 1.0, 0xFFE0B0);
    for y in [102.0, 108.0] {
        x.rect(46.0, y, 68.0, 1.0, t[0]);
    }
    x.plate(98.0, 104.0, &[(-6.0, -5.0), (6.0, -5.0), (6.0, 5.0), (-6.0, 5.0)], &tones(0x4C86EA));
    x.line(92.0, 99.0, 104.0, 109.0, 0xF4F5FA);
    for d in [-1.0, 1.0] {
        let (a, y) = (80.0 + d * (44.0 + 4.0 * row), 113.0 + 4.0 * dip);
        x.line_by(80.0 + d * 22.0, 88.0, a, y, 0xD9A066, 2.0);
        x.oval(a + d * 2.0, y + 3.0, 4.0, 6.0, 0xC98A4B);
    }
    let paper = super::a02b::SHEET;
    x.plate(80.0 + dx, 67.0, &[(-24.0, 0.0), (0.0, -27.0), (24.0, 0.0)], &paper);
    x.plate(80.0 + dx, 68.0, &[(-29.0, -7.0), (29.0, -7.0), (24.0, 2.0), (-24.0, 2.0)], &paper);
    for j in (0..4).map(f64::from) {
        x.rect(68.0 + dx - j * 2.0, 50.0 + j * 3.4, 22.0 + j * 4.0, 1.0, 0xB4B7C6);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, c) = (EYES, cx.c);
    let k = keys(t, &[(0.1, 0.0), (0.95, 1.0), (6.2, 1.0), (7.2, 0.0)]);
    let storm = 1.0 - calm(t);
    let p = cx.go(k, 268.0 + 10.0 * (t * 1.1).sin() * k, 428.0 + 2.8 * wave(96.0, t, t, 1) * k, 0.74, 0.0);
    e.roll = 0.1 * k * (c * 2.3 + 1.0).sin() * (0.3 + 0.7 * storm);
    e.x = k * (-13.0 + 4.0 * (c * 2.0).sin());
    e.y = k * (-5.0 + 7.0 * ((beam(t, c) + 0.1) * 2.0).sin());
    e.size = 1.0 + 0.1 * k * storm * bump(t, 1.9, 2.6);
    e.open = 1.0 - 0.3 * bump(t, 2.9, 3.2);
    e.joyful(t, PRESS + 0.35, 6.9, 6.0);
    if t > 6.9 {
        e.x *= 1.0 - ease((t - 6.9) / 0.3);
    }
    idle(&mut e, t, cx, WAIT.1, 1.2);
    let mut a = Actor::at(p, e, Whose::Lead);
    let w = keys(t, &[(0.45, 0.0), (0.75, 1.0), (6.0, 1.0), (6.4, 0.0)]);
    if w > 0.0 {
        a.over = Some(Box::new(move |x| thinned(x, w, |x| boat(x, (c * 4.0).sin(), (c * 4.0).cos(), e.x / SQ))));
    }
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        idle(&mut q.e, t, cx, WAIT.1, 0.6 + n * 0.5);
        match i {
            0 => {
                let (k, w) = Part { ways: (1, 1), ..Part::new(0.55, 5.75) }.go(q, cx, i, t, (LAMP.0 * CP + 2.0, 322.0, 0.3));
                q.look(k * (1.0 - q.e.joy), 200.0 + 200.0 * (clock * 2.25).cos(), 420.0);
                dress(q, w, move |x| keepers_cap(x, c), move |x| beard(x, clock));
            }
            1 => {
                let (k, w) = Part::new(0.7, 5.7).go(q, cx, i, t, (398.0, 472.0 + 2.8 * wave(142.0, t, clock, 1), 0.4));
                q.look(k * (1.0 - q.e.joy), 250.0, 430.0);
                q.e.roll = 0.12 * k * (clock * 2.2).sin();
                dress(q, w, |_| {}, move |x| life_ring(x, c));
            }
            2 => {
                let (k, w) = Part::new(0.85, 5.8).go(q, cx, i, t, (152.0, 478.0 + 2.8 * wave(54.0, t, clock, 1), 0.38));
                q.look(k * (1.0 - q.e.joy), 270.0, 420.0);
                q.e.roll = 0.09 * k * (clock * 2.5 + 1.0).sin();
                dress(q, w, move |x| shower_cap(x, c), move |x| bath(x, clock));
            }
            _ => back(q, Part::new(0.8, 5.7).stay(t, i), move |x| flags(x, c, clock * 3.0 + n)),
        }
    }
}
fn keepers_cap(x: &mut Px, c: C) {
    x.plate(80.0, 68.0, &[(-17.0, -1.0), (-18.0, -10.0), (-9.0, -16.0), (9.0, -16.0), (18.0, -10.0), (17.0, -1.0)], &tones(c));
    x.plate(80.0, 69.0, &[(-21.0, -3.0), (21.0, -3.0), (14.0, 2.0), (-14.0, 2.0)], &tones(0x23262F));
    x.disc(80.0, 58.0, 3.0, 0xFFD766);
}
fn beard(x: &mut Px, clock: f64) {
    for i in 0..34 {
        let n = i as f64;
        x.rect(63.0 + n, 93.0, 1.0, 8.0 + 7.0 * (n / 33.0 * PI).sin() + 2.0 * (n * 1.7 + clock * 3.0).sin(), if i % 5 == 0 { 0xC9CBDA } else { 0xF4F5FA });
    }
    x.rect(73.0, 91.0, 14.0, 4.0, 0xF4F5FA);
}
fn life_ring(x: &mut Px, c: C) {
    let mut a = 0.0;
    while a < TAU {
        x.disc(80.0 + a.cos() * 38.0, 94.0 + a.sin() * 13.0, 5.0, if (a / TAU * 8.0) as i32 % 2 > 0 { 0xF4F5FA } else { c });
        a += 0.02;
    }
    x.clear(56.0, 78.0, 48.0, 13.0);
    x.rect(60.0, 91.0, 41.0, 9.0, 0x17304D);
}
fn shower_cap(x: &mut Px, c: C) {
    for i in 0..9 {
        let (s, z) = (i as f64 / 8.0 * PI).sin_cos();
        x.disc(80.0 - z * 19.0, 65.0 - s * 9.0, 5.0, if i % 2 > 0 { c } else { light(c, 0.3) });
    }
    x.rect(58.0, 66.0, 44.0, 3.0, 0xF4F5FA);
}
/// It has come in its bath.
fn bath(x: &mut Px, clock: f64) {
    x.plate_by(80.0, 94.0, &[(-34.0, 0.0), (34.0, 0.0), (28.0, 22.0), (-28.0, 22.0)], &tones(0xE8EAF2), 0.2, 0.0);
    x.rect(44.0, 92.0, 72.0, 4.0, 0xFFFFFF);
    x.rect(44.0, 95.0, 72.0, 1.0, 0x9DA3B5);
    x.rect(110.0, 76.0, 4.0, 17.0, 0xD9A32A);
    x.rect(100.0, 76.0, 14.0, 4.0, 0xD9A32A);
    x.disc(112.0, 74.0, 3.0, 0xFFE39A);
    for n in (0..8).map(f64::from) {
        let u = (clock * 0.7 + n / 8.0) % 1.0;
        x.ring(58.0 + n * 6.0 + 3.0 * (clock * 2.0 + n).sin(), 92.0 - 26.0 * u, 1.5 + 2.0 * rnd(n), 0xD8F0FF);
    }
}
/// Two signal flags that wave.
fn flags(x: &mut Px, c: C, waves: f64) {
    for d in [-1.0, 1.0] {
        let (s, z) = (-PI / 2.0 + d * (0.35 + 0.3 * (waves + d).sin())).sin_cos();
        let (a, y) = (80.0 + d * 18.0 + z * 30.0, 78.0 + s * 30.0);
        x.line_by(80.0 + d * 18.0, 84.0, a, y, 0xC98A4B, 2.0);
        for j in 0..11 {
            for m in 0..11 {
                x.dot(a + d * (m as f64 - 9.0) - 1.0, y + j as f64, if m > j { c } else { 0xFFE39A });
            }
        }
    }
}
