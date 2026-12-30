//! The Butler: someone is at the door, but it's a very long corridor. The leader comes up it on foot, thinks better of it and
//! arrives on a scooter, with a card on a tray; then it's all the way back to let the visitor in.

use super::a04::idle;
use super::a14b::{card, panel};
use super::bits::*;
use super::t01::{SKIN, chat_only, cut, field_row, tune, upto};
use super::t17::{Clad, DUSKY, Out, block, clad, gasp, hand, plate, see, shade};
use super::*;
use crate::grp::update::Noise::*;

/// The button, and where the story waits for it.
const PRESS: f64 = 5.0;
const WAIT: (f64, f64) = (4.9, 4.98);
/// Where the corridor goes to.
const FAR: (f64, f64) = (80.0, 122.0);
const GOLDEN: C = 0xE9B63A;
const RED: C = 0xD8434E;
const HAIR: C = 0x2A2430;

pub const SCENE: Scene = Scene {
    id: "A14C",
    name: "The Butler",
    when: When::Door,
    len: |_| 9.2,
    wait: Some(WAIT),
    read: 0.9,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(450.0, 1568.0, 1560.0, 500.0, 0.13, Sine), (620.0, 1318.0, 1310.0, 600.0, 0.12, Sine)];
        l.extend((0..6).map(f64::from).map(|i| (1550.0 + i * 230.0, 200.0, 150.0, 40.0, 0.06 + 0.008 * i, Square)));
        l.extend(bing_at(1.0, 784.0));
        l.extend([(3050.0, 500.0, 900.0, 150.0, 0.08, Sine), (3200.0, 180.0, 320.0, 850.0, 0.09, Square), (4050.0, 1400.0, 700.0, 260.0, 0.12, Hiss)]);
        l.extend(pop(PRESS));
        l.extend([(5450.0, 300.0, 1300.0, 750.0, 0.12, Hiss), (6200.0, 220.0, 480.0, 300.0, 0.09, Hiss)]);
        l.extend(tune(6.35, &[659.0, 784.0, 988.0], 0.1, 110.0, Square));
        l
    },
    sample: || Said::new("FRONT DOOR", "You have a visitor", &["Answer It", "OK"], false),
    paint,
    words: |t, _, g| g.all_by(|_| (keys(t, &[(0.25, 1.0), (0.6, 0.08), (7.5, 0.08), (8.1, 1.0)]), 0.0, 0.0)),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| card(t, cx, g, PRESS)),
    ..USUAL
};

/// How far off the butler is: 1 is close, 11 the far end.
fn far(t: f64) -> f64 {
    keys(t, &[(0.35, 1.05), (1.3, 5.6), (1.5, 5.6), (2.5, 3.9), (3.1, 3.3), (4.1, 1.12), (5.45, 1.12), (6.2, 7.0)])
}
/// Which row the floor is, that far off.
fn floor(z: f64) -> f64 {
    FAR.1 + (189.0 - FAR.1) / z
}
/// On the scooter: once each way.
fn rides(t: f64, first: f64) -> f64 {
    keys(t, &[(2.95, 0.0), (first, 1.0), (4.05, 1.0), (4.2, 0.0)]) + keys(t, &[(5.3, 0.0), (5.45, 1.0), (6.2, 1.0), (6.3, 0.0)])
}

// ---------------------------------------------------------------------------- what's drawn ---

/// A colour of the corridor `z` off, `side` from the middle or `down` from it, whichever is nearer.
fn corridor_at(side: f64, down: f64) -> (C, f64) {
    let odd = |n: f64| n as i64 % 2 != 0;
    let (wall, flat) = (78.0 / side.abs().max(0.01), if down > 0.0 { 67.0 / down } else { 76.0 / -down });
    let z = wall.min(flat);
    let c = if z > 12.0 {
        0xF6D9A0
    } else if wall < flat {
        let (h, n, v) = (down * z, (z * 2.2).floor(), z * 2.2 % 1.0);
        if h > 34.0 {
            if v < 0.08 { 0x3A1E2C } else { 0x6E3A4A }
        } else if h > 31.0 {
            GOLDEN
        } else if v > 0.25 && v < 0.75 && h > -34.0 && h < 8.0 {
            // (pictures in gold frames)
            if !(0.31..=0.69).contains(&v) || !(-30.0..=4.0).contains(&h) { 0xE0AC3A } else { [0x4A6A8A, 0x6A8A5A, 0x8A5A7A][n as usize % 3] }
        } else if odd(n + (h / 7.0).floor()) {
            0x7E2F46
        } else {
            0x872F4A
        }
    } else if down > 0.0 {
        let x = side * z;
        if x.abs() >= 34.0 {
            if odd((x / 14.0).floor() + (z * 3.0).floor()) { 0xD9CDB8 } else { 0x4A3A4A }
        } else if x.abs() > 29.0 {
            GOLDEN
        } else if odd((z * 2.4).floor() + f64::from(x.abs() > 14.0)) {
            0xA8243A
        } else {
            0x94203A
        }
    } else if odd((z * 1.6).floor()) {
        0xE6D6BC
    } else {
        0xD6C2A4
    };
    (c, z)
}
fn corridor() -> std::rc::Rc<Pic> {
    pic("a14c corridor", 160, 150, (0.0, -42.0), |x| {
        for j in 44..189 {
            for i in 0..160 {
                let (c, z) = corridor_at(i as f64 - FAR.0 + 0.5, j as f64 - FAR.1 + 0.5);
                x.dot(i as f64, j as f64, blend(c, 0xF6C98A, cl((z - 1.0) / 11.0) * 0.72 + (bay(i, j) / 16.0 - 0.5) * 0.05));
            }
        }
        // (chandeliers)
        for z in [1.35, 2.0, 3.0, 4.6, 7.0] {
            let y = FAR.1 - 60.0 / z;
            for i in upto(18.0 / z) {
                x.rect(FAR.0 - 9.0 / z + i, y, 1.0, (3.0 / z).max(1.0), GOLDEN);
            }
            for q in [-1.0, 0.0, 1.0] {
                x.rect(FAR.0 + q * 8.0 / z - 0.5, y - 6.0 / z, (2.0 / z).max(1.0), 5.0 / z, 0xFFF6D8);
            }
            x.line_by(FAR.0, FAR.1 - 76.0 / z, FAR.0, y, 0xB8860B, (2.0 / z).max(1.0));
        }
    })
}
/// Whoever came: they wave.
fn guest(x: &mut Px, px: f64, y: f64, s: f64, t: f64) {
    const COAT: C = 0x3F7AA8;
    const FACE: C = 0xF0C49A;
    let w = (t * 12.0).sin() * 2.0 * s;
    plate(x, px, y, &[(-6.0 * s, 0.0), (-5.0 * s, -13.0 * s), (5.0 * s, -13.0 * s), (6.0 * s, 0.0)], COAT);
    x.disc(px, y - 17.0 * s, 5.0 * s, FACE);
    plate(x, px, y - 20.0 * s, &[(-7.0 * s, 0.0), (-5.0 * s, -7.0 * s), (5.0 * s, -7.0 * s), (7.0 * s, 0.0)], 0xF5B53A);
    x.line_by(px + 5.0 * s, y - 11.0 * s, px + 10.0 * s, y - 18.0 * s + w, COAT, (2.0 * s).max(1.0));
    x.disc(px + 10.0 * s, y - 19.0 * s + w, 1.7 * s, FACE);
    for q in [-2.0, 2.0] {
        x.rect(px + q * s, y - 18.0 * s, s.max(1.0), (1.6 * s).max(1.0), 0x1A1016);
    }
}
/// The row of bells on the wall: the second one is the door's.
fn bells(b: &mut Px, t: f64) {
    b.rect(4.0, 99.0, 56.0, 5.0, 0x5F3C1E);
    b.rect(4.0, 99.0, 56.0, 1.0, 0xA8713A);
    for i in 0..5 {
        let a = if i == 1 && t > 0.45 && t < 2.2 { 0.6 * (-(t - 0.45) * 1.2).exp() * (t * 34.0).sin() } else { 0.0 };
        let x = 10.0 + i as f64 * 11.0;
        b.line(x, 104.0, x + 4.0 * a, 108.0, 0xB8860B);
        for j in (0..6).map(f64::from) {
            b.rect(x - 1.0 - j * 0.6 + (4.0 + j) * a, 108.0 + j, 3.0 + j * 1.2, 1.0, if j > 4.0 { 0xB07A12 } else { 0xF0B52E });
        }
        b.rect(x - 1.0 + 11.0 * a, 114.0, 2.0, 2.0, 0x8A5A10);
    }
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.2, 0.0), (0.75, 1.0), (7.55, 1.0), (8.15, 0.0)]);
    if on <= 0.0 {
        return;
    }
    l.b.stamp(&corridor(), 0.0, 0.0);
    // the front door at the very far end
    let open = keys(t, &[(6.2, 0.0), (6.45, 1.0)]);
    panel(&mut l.b, 72.0, 107.0, 16.0, 22.0, 0x8A5A30);
    l.b.rect(74.0, 109.0, 12.0, 20.0, 0x2F6E5A);
    if open > 0.0 {
        l.b.rect(76.0, 109.0, 10.0, 20.0, 0xBFE4FF);
        let near = keys(t, &[(6.4, 0.0), (6.95, 1.0)]);
        guest(&mut l.m, mix(80.0, 96.0, near), mix(129.0, 176.0, near), mix(0.7, 1.75, near), t);
    } else {
        l.b.disc(84.0, 119.0, 1.0, 0xFFE291);
    }
    l.b.glow(80.0, 118.0, r(16.0 + 10.0 * open) as i32, 0xFFF1C8, 0.35 + 0.35 * open);
    bells(&mut l.b, t);
    // the butler's shadow, and the wind of the scooter
    let (z, x) = (far(t), FAR.0);
    let y = floor(z);
    l.b.oval(x, (y - 1.0).min(187.0), 20.0 / z, 3.0 / z, 0x4A1426);
    if rides(t, 3.15) > 0.3 && z > 1.4 {
        for i in (0..10).map(f64::from) {
            l.b.rect(x + (rnd(i) - 0.5) * 50.0 / z, y - rnd(i + 4.0) * 40.0 / z, (10.0 / z).max(1.0), 1.0, 0xFFF6D8);
        }
    }
    if t > 4.05 && t < 4.6 {
        let u = (t - 4.05) / 0.55;
        for i in (0..14).map(f64::from) {
            l.m.disc(x + (rnd(i) - 0.5) * (50.0 + 40.0 * u), 186.0 - 12.0 * u * rnd(i + 5.0), 3.4 * (1.0 - u), 0xE8DCC8);
        }
    }
    chat_only(l);
    l.b.thin(on);
    l.m.thin(on);
}

// ------------------------------------------------------------------------------- everybody ---

/// Hair combed flat, with a parting.
fn slick(x: &mut Px, c: C) {
    plate(x, 80.0, 67.0, &[(-20.0, 0.0), (-20.0, -10.0), (-13.0, -17.0), (-4.0, -18.0), (-7.0, -9.0), (12.0, -17.0), (20.0, -9.0), (20.0, 0.0), (15.0, -6.0), (-15.0, -6.0)], c);
    x.rect(68.0, 52.0, 10.0, 1.0, light(c, 0.5));
    x.rect(82.0, 55.0, 12.0, 1.0, light(c, 0.5));
}
fn bow_tie(x: &mut Px, c: C) {
    slick(x, HAIR);
    plate(x, 80.0, 95.0, &[(-10.0, -5.0), (0.0, 0.0), (-10.0, 6.0)], c);
    plate(x, 80.0, 95.0, &[(0.0, 0.0), (10.0, -5.0), (10.0, 6.0)], c);
    x.rect(78.0, 94.0, 4.0, 4.0, light(c, 0.4));
}
/// The butler's suit and legs, on the scooter or `step` into a stride.
fn suit(x: &mut Px, step: f64, scooter: bool) {
    const CLOTH: C = 0x23252F;
    plate(x, 80.0, 94.0, &[(-13.0, 0.0), (13.0, 0.0), (25.0, 10.0), (28.0, 46.0), (-28.0, 46.0), (-25.0, 10.0)], CLOTH);
    plate(x, 80.0, 94.0, &[(-7.0, 0.0), (7.0, 0.0), (4.0, 26.0), (-4.0, 26.0)], 0xF1EEF8);
    plate(x, 80.0, 95.0, &[(-8.0, -4.0), (0.0, 0.0), (-8.0, 5.0)], PURPLE);
    plate(x, 80.0, 95.0, &[(0.0, 0.0), (8.0, -4.0), (8.0, 5.0)], PURPLE);
    for q in [8.0, 16.0] {
        x.rect(79.0, 97.0 + q, 2.0, 2.0, 0x4A4D66);
    }
    let long = if scooter { 14.0 } else { 19.0 };
    block(x, 66.0, 138.0, 9.0, long - step.max(0.0), CLOTH);
    block(x, 85.0, 138.0, 9.0, long + step.min(0.0), CLOTH);
    if scooter {
        panel(x, 50.0, 151.0, 60.0, 4.0, RED);
        x.disc(56.0, 156.0, 3.0, 0x15171D);
        x.disc(104.0, 156.0, 3.0, 0x15171D);
        x.line_by(108.0, 152.0, 114.0, 112.0, 0x8A93A8, 2.0);
        x.rect(106.0, 110.0, 14.0, 3.0, 0x23252D);
    }
}
/// A visiting card on a silver tray, which slips this far.
fn tray(x: &mut Px, slip: f64) {
    x.oval(48.0, 113.0, 21.0, 3.6, 0x5E6680);
    x.oval(48.0, 112.0, 20.0, 2.8, 0xD9DEEA);
    x.oval(48.0, 112.0, 14.0, 1.6, 0xB4BCD0);
    plate(x, 48.0 + slip, 98.0, &[(-11.0, 0.0), (9.0, -3.0), (11.0, 11.0), (-9.0, 14.0)], 0xF5EFDC);
    x.rect(42.0 + slip, 103.0, 11.0, 1.0, PURPLE);
    x.rect(43.0 + slip, 106.0, 8.0, 1.0, 0x8A7A5A);
    hand(x, 58.0, 117.0, 0xFFFFFF);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, h, z) = (EYES, cx.home, far(t));
    let walks = t > 1.5 && t < 3.0;
    let bob = if walks { (t * 9.0).sin().abs() * 4.0 / z } else { 0.0 };
    let (k, back) = (keys(t, &[(0.3, 0.0), (0.95, 1.0)]), keys(t, &[(6.95, 0.0), (8.25, 1.0)]));
    let way = |home: f64, there: f64| mix(mix(home, there, k), home, back);
    let p = Spot { x: way(h.x, FAR.0 * CP), y: way(h.y, floor(z) * CP - 150.0 / z - bob * CP), s: way(h.s, 0.62 / z) };
    e.lid = 0.22 * keys(t, &[(1.4, 0.0), (1.6, 1.0), (2.9, 1.0), (3.1, 0.0)]);
    e.y -= 5.0 * keys(t, &[(4.3, 0.0), (4.5, 1.0), (5.0, 1.0), (5.2, 0.0)]);
    e.x += 10.0 * (cx.c * 1.6).sin() * keys(t, &[(4.2, 0.0), (4.45, 1.0), (5.2, 1.0), (5.35, 0.0)]);
    e.blink(t, 2.75);
    e.blink(t, 4.65);
    gasp(&mut e, bump(t, 3.0, 3.3));
    e.joyful(t, 6.45, 6.95, 3.0);
    e.joyful(t, 8.2, 8.7, 4.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let (w, row) = (clad(t, 0.9, 7.0, 0), if z < 1.6 { field_row(p.y, p.s) } else { 160.0 });
    let (step, scooter) = (if walks { 6.0 * (t * 9.0).sin() } else { 0.0 }, rides(t, 3.1) > 0.2);
    let slip = if t > 4.05 && t < 4.6 { 6.0 * (-(t - 4.05) * 5.0).exp() * ((t - 4.05) * 26.0).sin() } else { (cx.c * 2.0).sin() };
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        if w > 0.0 {
            don_from(x, &EYES, w, 20.0, |x| suit(x, step, scooter));
            shade(x, &e, w, DUSKY);
            cut(x, row);
        }
    }));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| slick(x, HAIR));
        if w > 0.6 {
            // (an eyeglass on a chain)
            x.ring_by(94.7 + e.x / SQ, 80.0 + e.y / SQ, (11.5, 13.5), GOLDEN, 1.0);
            x.line(106.0, 88.0, 104.0, 104.0, GOLDEN);
        }
        let has = clad(t, 1.2, PRESS + 0.3, 0);
        if has > 0.0 {
            thinned(x, has, |x| tray(x, slip));
        }
        cut(x, row);
    }));
    a
}
/// One holds the candles, one dusts, and the rest ring little bells.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c, now) = (i as f64, HATS[i], cx.c);
        let out = match i {
            0 => Some(Out { x: 58.0, y: 474.0, s: 0.36, from: 0.6, till: 7.15, long: 1.05, right: true }),
            1 => Some(Out { x: 396.0, y: 462.0, s: 0.36, from: 0.7, till: 7.05, long: 1.05, right: false }),
            _ => None,
        };
        let k = out.map_or(0.0, |o| o.send(q, cx, i, t));
        let calm = 1.0 - q.e.joy;
        match i {
            0 => {
                see(&mut q.e, (q.x, q.y), (224.0, 340.0), k * calm);
                gasp(&mut q.e, bump(t, 3.7, 4.3));
                q.e.joyful(t, 6.4, 7.2, 6.0);
            }
            1 => {
                see(&mut q.e, (q.x, q.y), (340.0, 390.0), 0.6 * k * calm);
                gasp(&mut q.e, bump(t, 3.7, 4.3));
                q.e.joyful(t, 6.4, 7.1, 6.0);
            }
            _ => {
                if t > 0.45 && t < 1.8 {
                    q.x += 4.0 * (-(t - 0.45) * 2.0).exp() * (t * 30.0 + n).sin();
                }
                gasp(&mut q.e, 0.7 * bump(t, 3.7, 4.3));
                q.e.joyful(t, 6.4, 7.1, 6.0);
            }
        }
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        Clad { on: 0.7, off: 7.1, face: None }.wear(q, i, t, out, move |x| bow_tie(x, c), move |x| match i {
            0 => candles(x, now),
            1 => {
                let s = 7.0 * (now * 12.0).sin();
                x.line_by(60.0, 104.0, 50.0 + s, 82.0, 0x8A5A30, 2.0);
                for i in 0..9 {
                    let n = i as f64;
                    x.disc(49.0 + s + (rnd(n) - 0.5) * 10.0, 77.0 + (rnd(n + 3.0) - 0.5) * 11.0, 3.4, if i % 2 == 1 { c } else { light(c, 0.4) });
                }
                hand(x, 60.0, 104.0, SKIN);
            }
            _ => {
                let a = 0.35 * (if (2.0..=6.3).contains(&t) { now * 2.0 } else { t * 16.0 } + n).sin();
                for j in (0..13).map(f64::from) {
                    let wide = 3.0 + j * 0.5;
                    x.rect(108.0 - wide + a * j, 88.0 + j, 2.0 * wide, 1.0, if j > 10.0 { 0xB07A12 } else { 0xF0B52E });
                    x.dot(108.0 - wide + a * j, 88.0 + j, 0xFFF1B8);
                }
                x.disc(108.0 + a * 16.0, 103.0, 2.0, 0x8A5A10);
                x.rect(107.0, 84.0, 3.0, 4.0, 0x8A5A30);
            }
        });
    }
}
fn candles(x: &mut Px, now: f64) {
    x.line_by(108.0, 120.0, 108.0, 84.0, GOLDEN, 2.0);
    x.line_by(100.0, 84.0, 116.0, 84.0, GOLDEN, 2.0);
    for q in [-8.0, 0.0, 8.0] {
        x.rect(107.0 + q, 75.0, 3.0, 8.0, 0xFFF6E0);
        x.oval(108.0 + q, 72.0 + (now * 11.0 + q).sin() * 0.6, 1.8, 3.0, 0xFFB03C);
    }
    hand(x, 104.0, 104.0, SKIN);
}
