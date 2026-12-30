//! Running On Empty: a limit is nearly used up. The needle sinks to E and a little car runs dry at the pump, which is empty too.
//! The leader pushes, then finds one last drop; a home-made pump comes up out of the ground, fills the car, and off it goes.

use super::a04::{DUST, card_tall, idle, puffs, swing};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};

/// The home-made pump comes up; it pumps from, to; the car is off; the button.
const UP: f64 = 4.85;
const FILL: (f64, f64) = (5.3, 6.35);
const OFF: f64 = 6.8;
const PRESS: f64 = 4.6;
const WAIT: (f64, f64) = (4.3, 4.5);
/// Where the home-made pump is, in squares.
const PUMP: f64 = 66.0;

pub const SCENE: Scene = Scene {
    id: "A13",
    name: "Running On Empty",
    when: When::Limit,
    len: |_| 8.5,
    wait: Some(WAIT),
    read: 1.15,
    tidy: false,
    sounds: |_| {
        let mut l = whoosh(0.2, false, 420.0);
        l.extend((0..7).map(|i| i as f64).map(|i| (560.0 + i * (70.0 + i * 9.0), 130.0 - i * 6.0, 80.0, 60.0, 0.16, Square)));
        l.extend([(1300.0, 900.0, 300.0, 420.0, 0.1, Sine), (1430.0, 300.0, 90.0, 180.0, 0.16, Hiss), (1620.0, 260.0, 80.0, 160.0, 0.12, Hiss)]);
        l.extend([2150.0, 2500.0, 2850.0].map(|a| (a, 180.0, 240.0, 200.0, 0.08, Sine)));
        l.push((4100.0, 1500.0, 900.0, 70.0, 0.16, Sine));
        l.extend(pop(PRESS));
        l.extend(thud(UP + 0.35));
        l.extend((0..8).map(|i| i as f64).map(|i| (5300.0 + i * 132.0, 300.0 + i * 45.0, 360.0 + i * 55.0, 90.0, 0.13, Square)));
        l.extend(bing(FILL.1));
        l.extend((0..9).map(|i| i as f64).map(|i| (6500.0 + i * 70.0, 110.0 + i * 9.0, 130.0 + i * 9.0, 60.0, 0.15, Square)));
        l.push((OFF * 1000.0, 160.0, 420.0, 700.0, 0.13, Square));
        l.extend(whoosh(OFF + 0.1, true, 500.0));
        l
    },
    sample: || Said::new("CLAUDE LIMIT", "90% used. Resets at 17:00", &["Use Local AI", "OK"], false),
    paint,
    words: |t, _, g| {
        let a = mix(1.0, 0.1, there(t));
        g.all_by(|_| (a, 0.0, 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(0.85, 0.0), (1.15, 1.0), (PRESS + 0.3, 1.0), (PRESS + 0.6, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, PRESS, PRESS + 0.28));
    }),
    ..USUAL
};

/// How much of the scenery is there.
fn there(t: f64) -> f64 {
    keys(t, &[(0.15, 0.0), (0.75, 1.0), (7.35, 1.0), (8.0, 0.0)])
}
fn car_x(t: f64) -> f64 {
    keys(t, &[(0.45, -32.0), (1.35, 62.0), (2.1, 62.0), (3.2, 102.0), (OFF, 102.0), (OFF + 0.8, 204.0)])
}
/// What the needle shows, 0 to 1.
fn needle(t: f64) -> f64 {
    let v = keys(t, &[(0.55, 0.92), (1.35, 0.06), (FILL.0, 0.06), (FILL.1, 0.97)]);
    cl(v + 0.03 * swing(t, 1.3, 3.0, 16.0) + 0.03 * swing(t, FILL.1, 4.0, 18.0))
}

// ---- what's drawn

fn gauge(x: &mut Px, cx: f64, cy: f64, v: f64, c: f64) {
    let rad = 22.0;
    x.rect(cx - 2.0, cy + rad - 1.0, 5.0, 190.0 - cy - rad, 0x3B3E49);
    x.rect(cx - 2.0, cy + rad - 1.0, 1.0, 190.0 - cy - rad, 0x8E93A8);
    x.rect(cx - 7.0, 186.0, 15.0, 3.0, 0x565B6C);
    for (d, less, c) in [(0.0, 0.0, 0x15171D), (0.0, 1.0, 0xC6CBDA), (1.0, 2.0, 0x7A7F92), (0.0, 3.0, 0x0E1016), (0.0, 4.0, 0x1C2029)] {
        x.disc(cx + d, cy + d, rad - less, c);
    }
    let at = |v: f64| (PI * (1.12 + 0.76 * v)).sin_cos();
    for i in 0..=40 {
        let v = i as f64 / 40.0;
        let (s, z) = at(v);
        let big = i % 10 == 0;
        for q in 0..if big { 5 } else { 2 } {
            let far = rad - 6.0 - q as f64;
            x.dot(cx + z * far, cy + 4.0 + s * far, if big { 0xF4F5FA } else if v < 0.2 { 0xFF4636 } else if v > 0.75 { 0x3DDC84 } else { 0x8E93A8 });
        }
    }
    x.words("E", cx - rad + 9.0, cy + 7.0, 1.0, 0xFF7A6A, None, flat);
    x.words("F", cx + rad - 9.0, cy + 7.0, 1.0, 0x8FF0B8, None, flat);
    let (s, z) = at(v);
    x.line_by(cx, cy + 4.0, cx + z * (rad - 8.0), cy + 4.0 + s * (rad - 8.0), 0xFF9F43, 2.0);
    x.disc(cx, cy + 4.0, 3.0, 0xD9DEEA);
    x.disc(cx, cy + 4.0, 1.5, 0x565B6C);
    // (its little lamp)
    let low = if v < 0.2 { 0.5 + 0.5 * (c * 7.0).sin() } else { 0.0 };
    let lamp = if low > 0.02 { blend(0x4A3208, 0xFFC22E, low) } else { 0x2A2D37 };
    x.rect(cx - 3.0, cy + 10.0, 6.0, 5.0, lamp);
    x.rect(cx + 3.0, cy + 11.0, 1.0, 3.0, lamp);
    x.rect(cx - 2.0, cy + 11.0, 3.0, 1.0, 0x15171D);
}
fn car(x: &mut Px, px: f64, py: f64, roll: f64) {
    let t = tones(0x3E7FD6);
    x.oval(px, py + 1.0, 24.0, 2.0, 0x0D0F14);
    x.plate(px, py, &[(-24.0, -12.0), (-21.0, -15.0), (-8.0, -15.0), (-6.0, -13.0), (8.0, -13.0), (20.0, -12.0), (24.0, -9.0), (25.0, -4.0), (-24.0, -4.0)], &t);
    x.rect(px - 8.0, py - 15.0, 15.0, 3.0, 0x15171D);
    x.rect(px - 9.0, py - 17.0, 4.0, 5.0, 0x8A3A2A);
    x.line_by(px + 6.0, py - 13.0, px + 3.0, py - 22.0, 0xC6CBDA, 2.0);
    x.line(px + 8.0, py - 14.0, px + 5.0, py - 21.0, 0x8FC0F2);
    for (a, b, w, h, c) in [(22.0, -10.0, 3.0, 3.0, 0xFFF1B8), (-24.0, -10.0, 2.0, 3.0, 0xFF5A4A), (-26.0, -5.0, 53.0, 2.0, 0xC6CBDA), (-3.0, -12.0, 1.0, 7.0, t[1]), (-1.0, -9.0, 3.0, 1.0, 0xF4F5FA)] {
        x.rect(px + a, py + b, w, h, c);
    }
    x.plate(px + 13.0, py - 9.0, &[(-4.0, -2.0), (4.0, -3.0), (4.0, 2.0), (-3.0, 3.0)], &tones(0xE9A91C));
    x.rect(px - 17.0, py - 13.0, 4.0, 3.0, 0xF4F5FA);
    for q in [-14.0, 15.0] {
        x.disc(px + q, py - 4.0, 6.0, 0x0D0F14);
        x.disc(px + q, py - 4.0, 3.4, 0xC6CBDA);
        for i in 0..3 {
            let (s, z) = (roll + i as f64 * 2.09).sin_cos();
            x.dot(px + q + z * 2.2 - 0.5, py - 4.0 + s * 2.2 - 0.5, 0x3B3E49);
        }
    }
}
/// The old pump: nothing in it, and cobwebs on it.
fn old_pump(x: &mut Px, px: f64, py: f64) {
    x.plate(px, py, &[(-11.0, -3.0), (11.0, -3.0), (12.0, 0.0), (-12.0, 0.0)], &tones(0x6B7080));
    x.plate(px, py, &[(-9.0, -38.0), (9.0, -38.0), (9.0, -3.0), (-9.0, -3.0)], &tones(0xC23A34));
    x.plate(px, py, &[(-7.0, -36.0), (7.0, -36.0), (7.0, -24.0), (-7.0, -24.0)], &[0x8E93A8, 0xC9BFA0, 0xE8DFC0, 0xF5EFDC, 0xFFFFFF]);
    x.words("000", px, py - 33.0, 1.0, 0x3B2A1A, None, flat);
    for i in 0..7 {
        x.rect(px - 6.0 + rnd(i as f64) * 12.0, py - 20.0 + rnd(i as f64 + 9.0) * 15.0, 2.0, 1.0, 0x7A1E1A);
    }
    x.disc(px, py - 44.0, 6.0, 0x8E93A8);
    x.disc(px, py - 44.0, 5.0, 0xD9DEEA);
    x.rect(px - 3.0, py - 45.0, 6.0, 1.0, 0xC23A34);
    for i in 0..14 {
        let f = i as f64;
        x.rect(px - 10.0 - 3.0 * (f / 13.0 * PI).sin(), py - 28.0 + f * 1.5, 2.0, 2.0, 0x15171D);
    }
    for (a, b) in [(8.0, 7.0), (4.0, 10.0), (10.0, 3.0)] {
        x.line(px + 9.0, py - 38.0 + a, px + 9.0 - b, py - 38.0, 0xC9CBDA);
    }
}
/// The home-made one, from a barrel, with a crank at `turn`. `full`: what's left in its glass.
fn home_pump(x: &mut Px, px: f64, py: f64, turn: f64, full: f64) {
    x.plate(px, py, &[(-11.0, -24.0), (11.0, -24.0), (13.0, -13.0), (11.0, 0.0), (-11.0, 0.0), (-13.0, -13.0)], &tones(0x7A5AD6));
    for y in [-20.0, -6.0] {
        x.rect(px - 13.0, py + y, 26.0, 3.0, 0x565B6C);
        x.rect(px - 13.0, py + y, 26.0, 1.0, 0xC6CBDA);
    }
    x.rect(px - 10.0, py - 16.0, 20.0, 9.0, 0x15171D);
    x.words("LOCAL", px, py - 14.0, 1.0, 0x8FF0B8, None, flat);
    x.rect(px - 9.0, py - 31.0, 5.0, 7.0, 0x0E1A14);
    x.rect(px - 8.0, py - 30.0 + 5.0 * (1.0 - full), 3.0, 1.0 + 5.0 * full, 0x3DDC84);
    x.rect(px - 9.0, py - 32.0, 5.0, 1.0, 0xC6CBDA);
    x.plate(px + 5.0, py - 24.0, &[(-6.0, -8.0), (6.0, -8.0), (2.0, -3.0), (2.0, 0.0), (-2.0, 0.0), (-2.0, -3.0)], &tones(0xC98A4B));
    let (cx, cy) = (px - 17.0, py - 13.0);
    x.rect(cx, cy - 1.0, 5.0, 3.0, 0x8E93A8);
    x.disc(cx, cy, 3.0, 0xC6CBDA);
    let (s, z) = turn.sin_cos();
    x.line_by(cx, cy, cx + z * 6.0, cy + s * 8.0, 0x8E93A8, 2.0);
    x.disc(cx + z * 6.0, cy + s * 8.0, 2.4, 0xE2483D);
}
/// The desert as the sun goes down.
fn desert(x: &mut Px, c: f64) {
    x.bands(160.0, 44.0, 166.0, &[0x1D1B3A, 0x2A2148, 0x3E2852, 0x5A3155, 0x7C3F52, 0xA2544B, 0xC4703F]);
    for i in 0..22 {
        x.dot(rnd(i as f64 + 70.0) * 160.0, 46.0 + rnd(i as f64 + 90.0) * 45.0, if i % 3 > 0 { 0x8A7FB0 } else { 0xD9DEEA });
    }
    x.disc(96.0, 160.0, 16.0, 0xE8944A);
    x.disc(96.0, 160.0, 13.0, 0xF7B55A);
    for i in 0..160 {
        let i = i as f64;
        let far = 158.0 - 6.0 * (i * 0.045 + 1.0).sin() - 3.0 * (i * 0.13).sin();
        x.rect(i, far, 1.0, 170.0 - far, 0x4A2A3E);
        let near = 164.0 - 3.0 * (i * 0.06 + 4.0).sin();
        x.rect(i, near, 1.0, 170.0 - near, 0x3A2234);
    }
    x.bands(160.0, 168.0, 189.0, &[0x8A5A3A, 0x7A4E34, 0x6B432E, 0x5C3A2A]);
    for i in 0..60 {
        x.rect(rnd(i as f64 + 300.0) * 160.0, 169.0 + rnd(i as f64 + 330.0) * 19.0, 2.0, 1.0, if i % 2 == 1 { 0xA06C46 } else { 0x4C3024 });
    }
    for (px, h) in [(112.0, 13.0), (152.0, 9.0)] {
        let y = 168.0 - h;
        for (a, b, w, h) in [(0.0, 0.0, 4.0, h), (-4.0, 5.0, 4.0, 2.0), (-4.0, 2.0, 2.0, 4.0), (4.0, 7.0, 3.0, 2.0), (5.0, 4.0, 2.0, 4.0)] {
            x.rect(px + a, y + b, w, h, 0x2A3A2E);
        }
    }
    // ---- tumbleweed
    let w = c - 1.6;
    let (px, py) = (170.0 - w * 48.0, 180.0 - 8.0 * (w * 4.4).sin().abs());
    if w > 0.0 && px > -10.0 {
        for i in 0..26 {
            let (s, z) = (i as f64 * 2.4 - w * 6.0).sin_cos();
            let far = 1.0 + rnd(i as f64) * 6.0;
            x.rect(px + z * far, py + s * far, 2.0, 1.0, if i % 2 == 1 { 0xC9A06A } else { 0x8A6236 });
        }
    }
}
fn can(x: &mut Px, px: f64, py: f64, turn: f64, c: C) {
    let mut l = Px::new(40, 40);
    l.plate(20.0, 20.0, &[(-9.0, -9.0), (6.0, -9.0), (9.0, -5.0), (9.0, 11.0), (-9.0, 11.0)], &tones(c));
    l.line_by(14.0, 16.0, 26.0, 28.0, dark(c, 0.4), 2.0);
    l.line_by(26.0, 16.0, 14.0, 28.0, dark(c, 0.4), 2.0);
    l.rect(13.0, 8.0, 8.0, 2.0, 0x3B3E49);
    l.line_by(27.0, 13.0, 33.0, 8.0, 0xC6CBDA, 3.0);
    x.with(|x| {
        x.shift(r(px), r(py));
        x.turn(turn);
        x.show(&l, -20.0, -20.0);
    });
}
/// The hose from the home-made pump to the car, with green going along it.
fn hose(x: &mut Px, from: f64, to: f64, t: f64) {
    for i in 0..=30 {
        let q = i as f64 / 30.0;
        let (a, b) = (mix(from, to, q), mix(180.0, 176.0, q) + 6.0 * (PI * q).sin() - 2.0);
        let green = t > FILL.0 && t < FILL.1 + 0.1 && (q * 3.0 - t * 5.0).rem_euclid(1.0) < 0.4;
        x.rect(a, b, 3.0, 3.0, if green { 0x3DDC84 } else { 0x15171D });
        if green {
            x.dot(a, b, 0xD8FFE4);
        }
    }
}

// ---- the scene

fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = there(t);
    if k <= 0.0 {
        return;
    }
    let mut s = Px::new(SW, SH);
    desert(&mut s, cx.c);
    s.clear(0.0, 0.0, 160.0, 44.0);
    s.clear(0.0, 189.0, 160.0, 26.0);
    l.b.alpha(k * 0.92);
    l.b.show(&s, 0.0, 0.0);
    l.b.alpha(1.0);
    let m = &mut l.m;
    let down = (1.0 - keys(t, &[(0.25, 0.0), (0.8, 1.0), (7.25, 1.0), (7.85, 0.0)])) * 100.0;
    // (lower under a tall card)
    let clear = ((134.0 + card_tall(cx, 420.0)) / CP - 97.0).max(0.0);
    gauge(m, 25.0, 121.0 + clear + down, needle(t), cx.c);
    old_pump(m, 145.0, 188.0 + down);
    let x = car_x(t);
    let hard = if t < 0.95 { 0.6 } else if t < 1.35 { 1.3 } else if t > 6.45 { 0.8 } else { 0.0 };
    let shake = hard * (t * 52.0).sin() + 2.5 * swing(t, 1.42, 7.0, 16.0).abs();
    let up = keys(t, &[(UP, 0.0), (UP + 0.4, 1.0), (OFF + 0.05, 1.0), (OFF + 0.45, 0.0)]);
    if up > 0.0 {
        let gone = cl((t - FILL.0) / (FILL.1 - FILL.0));
        home_pump(m, PUMP, 188.0 + 44.0 * (1.0 - up), (t - FILL.0 + 0.1).clamp(0.0, 1.15) * 13.0, 1.0 - gone * 0.9);
        if t < 6.5 && up > 0.9 {
            hose(m, PUMP + 11.0, x - 22.0, t);
        }
    }
    if x > -30.0 && x < 190.0 {
        car(m, x, 188.0 + shake * 0.6, x * 0.22);
    }
    if up > 0.0 && up < 1.0 {
        for i in 0..8 {
            let f = i as f64;
            m.disc(PUMP - 16.0 + f * 4.5, 187.0 - 3.0 * rnd(f), 3.0 * (PI * up).sin(), if i % 2 == 1 { 0xA06C46 } else { 0x7A4E34 });
        }
    }
    if t > 0.5 && t < 1.4 {
        for i in 0..6 {
            let q = (t * 2.2 + i as f64 / 6.0) % 1.0;
            m.disc(x - 27.0 - 14.0 * q, 184.0 - 7.0 * q, 1.0 + 9.0 * q * (1.0 - q), 0x8E93A8);
        }
    }
    puffs(m, (x - 28.0, 180.0), (t - 1.4) / 0.7, 9, 15.0, [0x565B6C, 0x3B3E49]);
    puffs(m, (x + 18.0, 174.0), (t - 1.6) / 0.8, 8, 12.0, DUST);
    if t > OFF {
        for i in 0..14 {
            let q = (t - OFF) * 1.1 - i as f64 * 0.05;
            if q > 0.0 && q < 0.8 {
                m.disc(x - 28.0 - i as f64 * 4.0, 185.0 - 8.0 * q, 4.0 * (1.0 - q / 0.8), if i % 2 == 1 { 0xC9A06A } else { 0xA06C46 });
            }
        }
    }
    m.clear(0.0, 0.0, 160.0, 44.0);
    m.clear(0.0, 189.0, 160.0, 26.0);
    // ---- the last drop
    if t > 4.02 && t < 4.5 + 1e-6 {
        let q = (cx.c - 4.02) / 0.2;
        if q < 1.0 {
            let y = mix(150.0, 172.0, q * q);
            l.f.disc(88.0, y, 2.0, 0xFFC22E);
            l.f.rect(88.0, y - 3.0, 1.0, 2.0, 0xFFF1B8);
        } else {
            l.f.burst(cx.c, 4.22, (88.0, 172.0), 8, 18.0, &[0xFFC22E, 0xFFF1B8], 0.35, 50.0, 5.0);
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, h) = (EYES, cx.home);
    let car = car_x(t) * CP;
    let mut p = h;
    // (from one place to the next: from, till, where, how big, how high the way there arches)
    let in_seat = [(3.2, 3.75, 186.0, 404.0, 0.62, 16.0), (4.8, 5.2, PUMP * CP, 412.0, 0.62, 8.0), (6.4, 6.78, car - 14.0, 452.0, 0.58, 30.0)];
    let way = [(0.2, 1.15, car - 14.0, 452.0, 0.58, if cx.others() > 3 { -90.0 } else { 0.0 }), (1.62, 2.08, car - 108.0, 474.0, 0.58, 34.0)];
    for (a, b, x, y, s, arch) in way.into_iter().chain(in_seat) {
        let k = keys(t, &[(a, 0.0), (b, 1.0)]);
        p = Spot { x: mix(p.x, x, k), y: mix(p.y, y, k) - arch * (PI * k).sin(), s: mix(p.s, s, k) };
    }
    let back = keys(t, &[(OFF + 0.12, 0.0), (OFF + 1.05, 1.0)]);
    p = Spot { x: mix(p.x.min(h.x.max(372.0)), h.x, back), y: mix(p.y, h.y, back), s: mix(p.s, h.s, back) };
    let push = keys(t, &[(2.05, 0.0), (2.2, 1.0), (3.1, 1.0), (3.25, 0.0)]);
    let shake = keys(t, &[(3.7, 0.0), (3.85, 1.0), (4.0, 1.0), (4.1, 0.0)]);
    let crank = keys(t, &[(5.2, 0.0), (5.3, 1.0), (6.3, 1.0), (6.42, 0.0)]);
    let (s, c) = ((t - FILL.0) * 13.0).sin_cos();
    p.y += 5.0 * s * crank - 3.0 * (t * 9.0).sin().abs() * push;
    p.x += 4.0 * c * crank;
    e.x = keys(t, &[(0.6, 0.0), (0.9, -12.0), (1.3, -12.0), (1.5, 8.0), (1.7, 0.0), (2.1, 8.0), (3.1, 8.0), (3.3, 0.0), (3.8, 10.0), (4.4, 10.0), (4.6, 0.0), (5.5, -13.0), (6.1, -13.0), (6.35, 0.0), (6.8, 10.0), (7.2, 0.0)]);
    e.y = keys(t, &[(0.6, 0.0), (0.9, -9.0), (1.3, -9.0), (1.5, 8.0), (1.75, 0.0), (3.7, 0.0), (4.05, 9.0), (4.4, 9.0), (4.6, 0.0), (5.5, -7.0), (6.1, -7.0), (6.35, 0.0)]);
    e.roll = 0.07 * push;
    e.open = (1.0 - 0.7 * bump(t, 1.36, 1.62)) * (1.0 - 0.35 * keys(t, &[(4.2, 0.0), (4.35, 1.0), (4.6, 1.0), (4.75, 0.0)]));
    e.joyful(t, FILL.1 - 0.05, 7.5, 8.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(p, e, Whose::Lead);
    let w = keys(t, &[(3.5, 0.0), (3.75, 1.0), (4.65, 1.0), (4.85, 0.0)]);
    if w > 0.0 {
        a.over = Some(Box::new(move |x| {
            can(x, 115.0, 86.0, 2.2 + 0.4 * (t * 24.0).sin() * shake, 0xC23A34);
            x.thin(w);
        }));
    }
    a
}

// ---- the others

fn cap(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 68.0, &[(-20.0, 1.0), (-19.0, -8.0), (-11.0, -15.0), (11.0, -15.0), (19.0, -8.0), (20.0, 1.0)], &t);
    x.rect(76.0, 55.0, 8.0, 5.0, 0xF4F5FA);
    x.plate(80.0, 68.0, &[(-20.0, -1.0), (8.0, -1.0), (8.0, 3.0), (-30.0, 3.0)], &t);
}
fn sponge(x: &mut Px, c: f64) {
    let (a, y) = (80.0 + (c * 8.0).sin() * 15.0, 114.0 + 3.0 * (c * 16.0).cos());
    x.plate(a, y, &[(-9.0, -5.0), (9.0, -5.0), (9.0, 5.0), (-9.0, 5.0)], &tones(0xF2C63A));
    for n in 0..7 {
        let u = (c * 1.1 + n as f64 / 7.0) % 1.0;
        x.disc(a - 14.0 + n as f64 * 5.0, y + 5.0 - 14.0 * u, 2.6 * (1.0 - u) + 0.4, if n % 2 == 1 { 0xD8F0FF } else { 0xFFFFFF });
    }
}
/// Bellows, squeezed this much.
fn bellows(x: &mut Px, s: f64) {
    let o = 9.0 * (1.0 - s) + 3.0;
    for n in 0..26 {
        let h = o * (1.0 - n as f64 / 40.0);
        x.rect(66.0 + n as f64, 109.0 - h, 1.0, 2.0 * h, if n % 5 < 2 { 0x6E1626 } else { 0xB8324A });
    }
    x.rect(64.0, 108.0 - o, 30.0, 2.0, 0xD9A066);
    x.rect(64.0, 108.0 + o, 30.0, 2.0, 0x8A5A2C);
    x.rect(92.0, 107.0, 10.0, 4.0, 0xC6CBDA);
}
/// A chequered flag being waved.
fn flag(x: &mut Px, t: f64, late: f64) {
    let (s, c) = (-1.1 + 0.45 * (t * 9.0 + late).sin()).sin_cos();
    let (px, py) = (105.0 + c * 14.0, 88.0 + s * 22.0);
    x.line_by(104.0, 94.0, px, py, 0xC98A4B, 2.0);
    for n in 0..13 {
        for m in 0..12 {
            x.dot(px + n as f64, py - 8.0 + m as f64 + 1.6 * (t * 14.0 - n as f64 * 0.4).sin(), if (n / 3 + m / 3) % 2 == 1 { 0x15171D } else { 0xF4F5FA });
        }
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let now = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        match i {
            // (it pulls the car on a rope, then finds its own can is empty too)
            0 => {
                let k = keys(t, &[(1.2, 0.0), (2.0, 1.0), (6.5, 1.0), (7.25, 0.0)]);
                let pull = keys(t, &[(2.0, 0.0), (2.2, 1.0), (3.1, 1.0), (3.35, 0.0)]);
                let has = keys(t, &[(3.4, 0.0), (3.65, 1.0), (4.75, 1.0), (5.0, 0.0)]);
                let wave = keys(t, &[(6.0, 0.0), (6.2, 1.0), (6.4, 1.0), (6.55, 0.0)]);
                let w = worn(t, 1.0, 6.6, 0);
                q.near(cx, i, k, (car_x(t) * CP + 112.0).min(398.0), 472.0 - (t * 9.0).sin().abs() * (7.0 * pull + 9.0 * wave), 0.42, 14.0, 2);
                q.e.x += k * (10.0 * pull - 6.0 * has);
                let e = q.e;
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| cap(x, c));
                    thinned(x, pull * w, |x| {
                        for n in 0..=34 {
                            let u = n as f64 / 34.0;
                            x.rect(mix(78.0, 30.0, u), 100.0 + 4.0 * (PI * u).sin() * (1.0 - pull * 0.7) + 2.0 * u, 2.0, 2.0, if n % 4 < 2 { 0xD9A066 } else { 0x8A5A2C });
                        }
                    });
                    thinned(x, has, |x| can(x, 44.0, 92.0, -2.3 + 0.35 * (now * 17.0).sin() * if t < 4.0 { 1.0 } else { 0.2 }, c));
                }));
            }
            1 => {
                let k = keys(t, &[(2.75, 0.0), (3.5, 1.0), (6.3, 1.0), (7.1, 0.0)]);
                let w = worn(t, 2.6, 6.4, 0);
                q.near(cx, i, k, 318.0, 398.0, 0.4, 14.0, 2);
                q.e.y += k * 9.0;
                q.e.x += k * (now * 8.0).sin() * 5.0;
                let e = q.e;
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| cap(x, c));
                    thinned(x, w * k, |x| sponge(x, now));
                }));
            }
            2 => {
                let k = keys(t, &[(4.55, 0.0), (5.25, 1.0), (7.05, 1.0), (7.8, 0.0)]);
                let w = worn(t, 4.4, 7.1, 0);
                let s = (t * 12.0).sin().max(0.0) * keys(t, &[(5.25, 0.0), (5.35, 1.0), (6.3, 1.0), (6.4, 0.0)]);
                q.near(cx, i, k, 104.0, 466.0 + 5.0 * s, 0.38, 14.0, 2);
                q.e.open *= 1.0 - 0.35 * s;
                let e = q.e;
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| cap(x, c));
                    thinned(x, w * k, |x| bellows(x, s));
                }));
            }
            _ => {
                let wave = keys(t, &[(6.3, 0.0), (6.55, 1.0), (7.3, 1.0), (7.55, 0.0)]);
                let has = keys(t, &[(2.4, 0.0), (2.7, 1.0), (4.5, 1.0), (4.8, 0.0)]);
                q.e.y -= 4.0 * wave * (t * 8.0 + n).sin().abs();
                let (e, w) = (q.e, worn(t, 1.0 + n * 0.07, 7.3, 0));
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| cap(x, c));
                    thinned(x, has, |x| can(x, 113.0, 84.0, -2.1 + 0.4 * (now * 13.0 + n).sin(), c));
                    thinned(x, wave, |x| flag(x, t, n));
                }));
            }
        }
    }
}
