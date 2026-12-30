//! Tablecloth Trick: a new chat. The messages lie on a laid table. The leader, in a top hat, pulls the cloth away and nothing has
//! moved. A bow; then the first message starts to wobble, and they all fall off, with the crockery.

use super::a09::path;
use super::bits::*;
use super::t01::{chat_only, cut, field_row, tune};
use super::t17::{Clad, Out, ask, block, clad, gasp, hand, plate, see, wood};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::GOLD;

/// The tug, when each message falls, and when it all goes.
const PULL: f64 = 3.15;
const FALL: [f64; 4] = [4.95, 5.2, 5.45, 5.7];
const OUT: f64 = 7.55;
const WHITE: C = 0xFFFFFF;
const CLOTH: C = 0x7A1E34;

pub const SCENE: Scene = Scene {
    id: "T19",
    name: "Tablecloth Trick",
    when: When::New,
    len: |_| 9.1,
    sounds: |_| {
        let mut l = vec![(150.0, 700.0, 900.0, 50.0, 0.12, Square)];
        l.extend(whoosh(0.45, true, 300.0));
        l.extend((0..16).map(f64::from).map(|i| (2100.0 + i * 62.0, 180.0, 150.0, 45.0, 0.06 + 0.006 * i, Hiss)));
        l.push((PULL * 1000.0, 400.0, 2600.0, 260.0, 0.24, Hiss));
        l.extend(tune(3.95, &[523.0, 659.0, 784.0, 1047.0], 0.12, 120.0, Square));
        l.push((4650.0, 300.0, 240.0, 250.0, 0.07, Square));
        l.extend(FALL.iter().flat_map(|a| [(a * 1000.0, 900.0, 300.0, 300.0, 0.1, Sine), (a * 1000.0 + 480.0, 1800.0, 200.0, 240.0, 0.17, Hiss)]));
        l.extend((0..9).map(f64::from).map(|i| (6250.0 + i * i * 3.0 + i * 95.0, 1300.0 - i * 30.0, 1200.0, 40.0, 0.07, Square)));
        l.extend(bing(7.9));
        l
    },
    paint,
    words,
    actor,
    team: Some(team),
    shake: |t| 2.6 * FALL.iter().filter(|a| t > **a + 0.5).map(|a| (-(t - a - 0.5) * 9.0).exp()).sum::<f64>(),
    ..USUAL
};

/// Everything trembles while the cloth is tugged at.
fn tug(t: f64) -> f64 {
    keys(t, &[(2.1, 0.0), (2.4, 1.0), (PULL, 1.0), (PULL + 0.1, 0.0)])
}
fn words(t: f64, _: &Cx, g: &mut G) {
    let j = if t > PULL { (-(t - PULL) * 4.5).exp() } else { 0.0 };
    for (i, fall) in FALL.iter().enumerate() {
        let (n, y, u, side) = (i as f64, g.place(i).1, t - fall, if i % 2 == 1 { -1.0 } else { 1.0 });
        if u >= 1.1 {
            continue;
        }
        let w = keys(t, &[(4.45 + n * 0.1, 0.0), (4.9 + n * 0.15, 1.0)]);
        g.with(|g| {
            g.shift(13.5 * j * ((t - PULL) * 24.0 + n).sin() + 0.7 * (t * 50.0 + n * 2.0).sin() * keys(t, &[(2.1, 0.0), (3.1, 1.0), (PULL, 1.0), (PULL + 0.1, 0.0)]), 0.0);
            if u > 0.0 {
                g.shift(side * 30.0 * u, -60.0 * u + 760.0 * u * u);
                g.about(150.0, y + 20.0, side * (0.1 + 2.3 * u), 1.0);
            } else {
                g.about(20.0, y + 30.0, side * 0.045 * w * (1.0 + 0.5 * (t * 16.0 + n).sin()), 1.0);
            }
            g.msg(i);
        });
    }
    ask(g, keys(t, &[(OUT + 0.1, 0.0), (OUT + 0.6, 1.0)]), TOP);
}

// ------------------------------------------------------------------------------- the table ---

fn cloth() -> std::rc::Rc<Pic> {
    pic("t19 cloth", 176, 150, (0.0, 0.0), |x| {
        x.rect(0.0, 0.0, 176.0, 150.0, CLOTH);
        for j in 0..150 {
            for i in 0..176 {
                let u: i32 = (i + 12) % 24 - 12;
                let v: i32 = (j + (i + 12) / 24 % 2 * 12) % 24 - 12;
                let far = u.abs() + v.abs();
                let c = if far == 10 || far == 4 { 0x93304A } else if far < 4 { 0x5E1428 } else { continue };
                x.dot(i as f64, j as f64, c);
            }
        }
        x.rect(0.0, 138.0, 176.0, 1.0, 0x8A5F0C);
        x.rect(0.0, 135.0, 176.0, 3.0, 0xE9B63A);
        x.rect(0.0, 135.0, 176.0, 1.0, 0xFFE291);
        for i in (0..176).step_by(3) {
            x.rect(i as f64, 139.0, 2.0, 7.0, if i % 2 == 1 { 0xE9B63A } else { 0xB8860B });
        }
    })
}
fn table() -> std::rc::Rc<Pic> {
    pic("t19 table", 160, 150, (0.0, 0.0), |x| {
        wood(x, 0.0, 0.0, 160.0, 150.0, 0x5A3A26, 14.0);
        x.rect(0.0, 140.0, 160.0, 3.0, 0x7A5238);
        x.rect(0.0, 143.0, 160.0, 7.0, 0x38220F);
    })
}
/// The cloth, laid, and then pulled off to the right in waves.
fn laid(b: &mut Px, t: f64) {
    let (off, down) = (keys(t, &[(PULL, 0.0), (PULL + 0.3, 190.0)]), 44.0 + r(keys(t, &[(0.45, -150.0), (1.2, 0.0)])));
    if off >= 180.0 {
        return;
    }
    let lag = |j: f64| if off > 0.0 { 10.0 * (j * 0.16 + t * 26.0).sin() * (off / 30.0).min(1.0) } else { 0.0 };
    for j in (0..150).step_by(2) {
        let j = j as f64;
        b.with(|b| {
            b.only(0.0, down + j, 160.0, 2.0);
            b.show(&cloth().px, off + lag(j), down);
        });
    }
    if off > 0.0 {
        for j in (0..145).map(f64::from) {
            let x = off + lag(j);
            b.rect(x, 44.0 + j, 3.0, 1.0, 0xE9B63A);
            b.rect(x + 3.0, 44.0 + j, 2.0, 1.0, 0x4A0E1E);
        }
        for i in (0..12).map(f64::from) {
            b.rect(off - 30.0 - rnd(i) * 40.0, 50.0 + i * 11.0, 24.0 * rnd(i + 3.0) + 8.0, 1.0, 0xC9A08A);
        }
    }
}
/// Something that's drawn at nought, put here and turned.
fn turned(x: &mut Px, px: f64, y: f64, a: f64, f: impl FnOnce(&mut Px)) {
    x.with(|x| {
        x.shift(r(px), r(y));
        x.turn(a);
        f(x);
    });
}
fn cup(x: &mut Px) {
    x.oval(0.0, 2.0, 11.0, 3.0, tones(0xE9E4F2)[1]);
    x.oval(0.0, 1.0, 10.0, 2.0, WHITE);
    plate(x, 0.0, -9.0, &[(-7.0, 0.0), (7.0, 0.0), (5.0, 9.0), (-5.0, 9.0)], 0xE9E4F2);
    x.rect(-7.0, -9.0, 14.0, 2.0, 0x7A4316);
    x.rect(-6.0, -5.0, 12.0, 1.0, 0x8F74FF);
    x.ring(9.0, -5.0, 3.0, 0xCFC8E0);
}
fn candle(x: &mut Px, t: f64, lit: bool) {
    plate(x, 0.0, 0.0, &[(-7.0, 0.0), (7.0, 0.0), (9.0, 3.0), (-9.0, 3.0)], 0xD9A32A);
    plate(x, 0.0, -6.0, &[(-2.0, 0.0), (2.0, 0.0), (3.0, 6.0), (-3.0, 6.0)], 0xD9A32A);
    x.rect(-2.0, -20.0, 4.0, 14.0, 0xF5EFDC);
    x.rect(-2.0, -20.0, 1.0, 14.0, WHITE);
    if lit {
        x.oval(0.0, -24.0 + (t * 12.0).sin() * 0.5, 2.6, 4.0, 0xFF9A3A);
        x.oval(0.0, -23.0, 1.4, 2.4, 0xFFF1B8);
    }
}
/// The one plate that lands on its edge: it rolls off, comes back, and rings round and round till it lies down.
fn last_plate(m: &mut Px, t: f64, shift: f64, down: f64) {
    if t < 5.9 {
        let x = 92.0 + shift;
        m.oval(x, 179.0 + down, 11.0, 3.0, 0x8F8AA6);
        m.oval(x, 178.0 + down, 10.5, 2.4, WHITE);
        m.oval(x, 178.0 + down, 6.0, 1.4, 0xD9D3EA);
        return;
    }
    let u = t - 6.9;
    let (x, h) = if u < 0.0 {
        (mix(92.0, 30.0, ease((t - 5.9) / 0.5)) + mix(0.0, 54.0, ease((t - 6.35) / 0.6)), mix(2.4, 9.5, ease((t - 5.9) / 0.3)))
    } else {
        (84.0, if u > 0.0 { (8.0 * (u * (9.0 + u * 9.0)).cos().abs() * (-u * 2.2).exp()).max(1.2) } else { 0.0 } + 1.6)
    };
    let (y, (s, c)) = (183.0 - h, (t * 9.0).sin_cos());
    m.oval(x, y + 0.5, 10.0, h + 0.6, 0x8F8AA6);
    m.oval(x, y, 9.6, h, WHITE);
    m.oval(x, y, 6.0, h * 0.6, 0xD9D3EA);
    m.rect(x + c * 7.0, y + s * h * 0.7, 2.0, 1.0, 0x8F74FF);
}
fn crockery(m: &mut Px, t: f64) {
    let down = keys(t, &[(0.9, 60.0), (1.35, 0.0)]);
    let shift = if t > PULL { 5.0 * (-(t - PULL) * 4.0).exp() * (t * 30.0).sin() } else { 0.0 };
    let lean = keys(t, &[(4.45, 0.0), (5.0, 0.07)]) * (t * 22.0).sin();
    let (u, v) = ((t - 5.55).max(0.0), (t - 5.85).max(0.0));
    if u < 1.0 {
        turned(m, 24.0 + shift - 20.0 * u, 176.0 + down - 60.0 * u + 300.0 * u * u, lean - 4.0 * u, cup);
    }
    if v < 1.0 {
        let a = lean * 0.7 + if v > 0.0 { 3.0 * v + 0.01 } else { 0.0 };
        turned(m, 62.0 + shift * 0.7 + 16.0 * v, 178.0 + down - 50.0 * v + 300.0 * v * v, a, |x| candle(x, t, a == 0.0));
    }
    if t > 1.0 && t < 7.7 {
        last_plate(m, t, shift, down);
    }
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.45, 0.0), (1.15, 1.0), (OUT, 1.0), (OUT + 0.65, 0.0)]);
    if on <= 0.0 {
        return;
    }
    l.b.stamp(&table(), 0.0, 42.0);
    for j in (0..4).map(f64::from) {
        l.b.oval(80.0, 120.0, 66.0 - j * 3.0, 50.0 - j * 3.0, blend(0x5A3A26, 0x8A5A38, 0.12 * (j + 1.0)));
    }
    laid(&mut l.b, t);
    if t > 0.9 {
        crockery(&mut l.m, t);
    }
    for (i, a) in FALL.iter().enumerate() {
        let n = i as f64;
        l.m.burst(t, a + 0.62, (40.0 + n * 22.0, 186.0), 18, 46.0, &[WHITE, 0xD9D3EA, 0x8F74FF, 0xE9B63A], 0.6, 60.0, n * 9.0);
    }
    if t > 3.9 && t < 4.9 {
        for i in 0..26 {
            let n = i as f64;
            let u = (t - 3.9 - rnd(n) * 0.25) / 0.75;
            let (x, y) = (20.0 + rnd(n + 4.0) * 125.0, 60.0 + rnd(n + 9.0) * 110.0);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            if i % 3 > 0 {
                l.m.rect(x, y + u * 14.0, 2.0, 2.0, [0xFFE291, 0xB9A3FF, 0xFF8FB8][i % 3]);
            } else {
                l.m.spark(x, y, if u < 0.5 { 2.0 } else { 1.0 }, 0xFFF6D0);
            }
        }
    }
    chat_only(l);
    l.b.thin(on);
    l.m.thin(on);
}

// ------------------------------------------------------------------------------- everybody ---

fn top_hat(x: &mut Px) {
    plate(x, 80.0, 66.0, &[(-14.0, 0.0), (-15.0, -23.0), (15.0, -23.0), (14.0, 0.0)], 0x23252F);
    x.rect(66.0, 60.0, 28.0, 4.0, 0xB8324A);
    x.rect(66.0, 60.0, 28.0, 1.0, light(0xB8324A, 0.4));
    plate(x, 80.0, 65.0, &[(-24.0, 0.0), (24.0, 0.0), (21.0, 4.0), (-21.0, 4.0)], 0x23252F);
}
fn cape(x: &mut Px) {
    plate(x, 80.0, 93.0, &[(-12.0, 0.0), (12.0, 0.0), (27.0, 12.0), (33.0, 48.0), (-33.0, 48.0), (-27.0, 12.0)], 0x2B2038);
    plate(x, 80.0, 93.0, &[(-6.0, 0.0), (6.0, 0.0), (12.0, 48.0), (-12.0, 48.0)], 0xF1EEF8);
    plate(x, 80.0, 95.0, &[(-8.0, -3.0), (0.0, 0.0), (-8.0, 4.0)], 0xB8324A);
    plate(x, 80.0, 95.0, &[(0.0, 0.0), (8.0, -3.0), (8.0, 4.0)], 0xB8324A);
    x.rect(79.0, 94.0, 2.0, 3.0, 0xFFE291);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let there = Spot { x: 384.0, y: 428.0, s: 0.58 };
    let mut p = path(t, &[(0.55, cx.home), (1.5, there), (7.0, there), (8.2, cx.home)]);
    p.x += keys(t, &[(2.0, 0.0), (2.4, -14.0), (PULL, -14.0), (PULL + 0.24, 22.0), (3.8, 0.0)]);
    let bow = keys(t, &[(3.95, 0.0), (4.2, 1.0), (4.45, 1.0), (4.7, 0.0)]);
    p.y += 26.0 * bow;
    e.y += 9.0 * bow;
    e.lid = 0.3 * keys(t, &[(2.0, 0.0), (2.2, 1.0), (PULL, 1.0), (PULL + 0.1, 0.0)]);
    e.x += keys(t, &[(1.6, 0.0), (1.8, -14.0), (2.6, -14.0), (2.8, 0.0), (PULL, 0.0), (3.4, -14.0), (3.6, -14.0), (3.8, 0.0)]);
    e.joyful(t, 3.85, 4.5, 8.0);
    see(&mut e, (p.x, p.y), (150.0, 180.0), 0.9 * keys(t, &[(4.7, 0.0), (4.9, 1.0), (5.1, 1.0), (5.3, 0.0)]));
    see(&mut e, (p.x, p.y), (150.0, 480.0), 0.9 * keys(t, &[(5.15, 0.0), (5.4, 1.0), (6.2, 1.0), (6.4, 0.0)]));
    gasp(&mut e, keys(t, &[(4.75, 0.0), (4.9, 1.0), (5.9, 1.0), (6.1, 0.0)]));
    e.joyful(t, 8.2, 8.7, 4.0);
    // (the hat comes down over the eyes in the end: nobody saw a thing)
    let hides = keys(t, &[(6.2, 0.0), (6.55, 1.0), (6.95, 1.0), (7.2, 0.0)]);
    let (w, row) = (clad(t, 1.0, 7.1, 0), field_row(p.y, p.s));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        if w > 0.0 {
            don_from(x, &EYES, w, 20.0, cape);
            cut(x, row);
        }
    }));
    a.over = Some(Box::new(move |x| {
        if t > 1.7 && t < 3.7 {
            let a = if t > PULL { 18.0 * ease((t - PULL) / 0.2) } else { 0.0 };
            hand(x, 52.0 + a, 108.0, WHITE);
            hand(x, 62.0 + a, 114.0, WHITE);
            if t < PULL + 0.25 {
                plate(x, 40.0 + a, 104.0, &[(0.0, 0.0), (14.0, 2.0), (14.0, 12.0), (2.0, 14.0)], CLOTH);
            }
        }
        if bow > 0.0 {
            hand(x, 52.0 - 8.0 * bow, 102.0, WHITE);
            hand(x, 108.0 + 8.0 * bow, 102.0, WHITE);
        }
        don(x, &Pair { y: e.y + SQ * (23.0 * hides + 8.0 * bow), ..e }, w, top_hat);
        if hides > 0.5 {
            hand(x, 56.0, 86.0, WHITE);
            hand(x, 104.0, 86.0, WHITE);
        }
        cut(x, row);
    }));
    a
}
/// An assistant who points, a cook with a net, and an orchestra with drums.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let points = keys(t, &[(3.75, 0.0), (4.0, 1.0), (4.75, 1.0), (4.95, 0.0)]);
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let out = match i {
            0 => Some(Out { x: 300.0, y: 470.0, s: 0.36, from: 0.9, till: 6.7, long: 1.3, right: false }),
            1 => Some(Out { x: keys(t, &[(4.6, 118.0), (5.0, 150.0), (5.5, 80.0), (6.1, 190.0), (6.4, 150.0)]), y: 492.0, s: 0.34, from: 4.0, till: 6.55, long: 1.3, right: true }),
            _ => None,
        };
        let k = out.map_or(0.0, |o| o.send(q, cx, i, t));
        match i {
            0 => {
                q.e.x -= 8.0 * k * points;
                gasp(&mut q.e, 0.7 * keys(t, &[(4.7, 0.0), (4.9, 1.0), (6.3, 1.0), (6.6, 0.0)]));
                q.e.joyful(t, 3.8, 4.6, 8.0);
            }
            1 => {
                q.e.y -= 9.0 * k;
                gasp(&mut q.e, 0.8 * k);
            }
            _ => {
                q.e.y += 2.5 * (t * 50.0 + i as f64).sin() * tug(t);
                gasp(&mut q.e, 0.7 * keys(t, &[(4.7, 0.0), (4.9, 1.0), (6.2, 1.0), (6.4, 0.0)]));
                q.e.joyful(t, 3.85, 4.65, 8.0);
            }
        }
        Clad { on: 0.8, off: 7.0, face: None }.wear(q, i, t, out, move |x| team_hat(x, i, c), move |x| match i {
            0 => assistant(x, points, c),
            1 => net(x),
            _ => drum(x, t),
        });
    }
}
fn team_hat(x: &mut Px, i: usize, c: C) {
    match i {
        // (feathers, a cook's cap, a bandsman's hat)
        0 => {
            x.oval(80.0, 64.0, 17.0, 3.0, dark(c, 0.3));
            for j in 0..3 {
                for q in 0..19 - j * 4 {
                    let n = q as f64;
                    x.rect(80.0 + j as f64 * 4.0 + (n * 0.2).sin() * 3.0, 63.0 - n, 5.0 - n * 0.12, 1.0, if q % 3 > 0 { light(c, 0.3) } else { c });
                }
            }
            x.rect(64.0, 63.0, 32.0, 3.0, GOLD);
            x.disc(80.0, 64.0, 3.0, WHITE);
        }
        1 => {
            x.oval(80.0, 65.0, 19.0, 10.0, 0xE9E9F2);
            x.clear(56.0, 66.0, 50.0, 12.0);
            x.rect(60.0, 64.0, 40.0, 3.0, c);
        }
        _ => {
            x.rect(60.0, 62.0, 40.0, 4.0, dark(c, 0.3));
            plate(x, 80.0, 62.0, &[(-16.0, 0.0), (-14.0, -12.0), (14.0, -12.0), (16.0, 0.0)], c);
            x.rect(64.0, 57.0, 32.0, 2.0, GOLD);
        }
    }
}
fn assistant(x: &mut Px, a: f64, c: C) {
    x.line_by(60.0, 100.0, 44.0 - 6.0 * a, 102.0 - 30.0 * a, 0xE9E9F2, 4.0);
    hand(x, 42.0 - 6.0 * a, 100.0 - 32.0 * a, WHITE);
    x.line_by(100.0, 100.0, 112.0, 104.0 - 8.0 * a, 0xE9E9F2, 4.0);
    hand(x, 114.0, 104.0 - 8.0 * a, WHITE);
    plate(x, 80.0, 94.0, &[(-9.0, 0.0), (9.0, 0.0), (17.0, 34.0), (-17.0, 34.0)], c);
    for i in 0..6 {
        x.dot(72.0 + i as f64 * 3.0, 98.0 + (i * 7 % 20) as f64, 0xFFF1B8);
    }
    if a > 0.5 {
        for i in (0..3).map(f64::from) {
            x.spark(30.0 - i * 5.0, 62.0 + i * 7.0, 1.0, 0xFFE291);
        }
    }
}
fn net(x: &mut Px) {
    x.line_by(52.0, 106.0, 108.0, 106.0, 0x8A5A30, 3.0);
    for i in 0..56 {
        for j in 0..16 {
            if (i + j) % 5 == 0 || (i - j + 60) % 5 == 0 {
                x.dot(52.0 + i as f64, 107.0 + j as f64 * (1.0 - ((i - 28) as f64 / 30.0).powi(2)), 0xE9E9F2);
            }
        }
    }
    hand(x, 52.0, 105.0, super::t01::SKIN);
    hand(x, 108.0, 105.0, super::t01::SKIN);
}
fn drum(x: &mut Px, t: f64) {
    block(x, 64.0, 97.0, 32.0, 11.0, 0xD8434E);
    x.rect(64.0, 97.0, 32.0, 2.0, WHITE);
    x.rect(64.0, 106.0, 32.0, 2.0, GOLD);
    for s in [-1.0, 1.0] {
        let a = tug(t) * 4.0 * (t * 48.0 + s * 1.5).sin();
        x.line_by(80.0 + s * 22.0, 88.0 - a, 80.0 + s * 7.0, 95.0 - a.max(0.0), 0xE8C890, 2.0);
    }
}
