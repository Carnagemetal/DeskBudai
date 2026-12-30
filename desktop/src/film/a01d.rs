//! Camp Triangle: an announcement to the whole house. The leader rings the triangle at the camp fire so hard that nobody watches
//! its marshmallow. The others sing, toast one of their own, or are nearly asleep.

use super::a01b::*;
use super::a04::{idle, swing, tune};
use super::a09::{path, slab};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::PURE;

const PRESS: f64 = 5.0;
const DINGS: [f64; 8] = [0.95, 1.2, 1.42, 1.6, 1.76, 1.9, 4.1, 4.3];
/// The marshmallow catches fire, and is blown out.
const BURN: f64 = 2.7;
const BLOW: f64 = 3.65;
const WAIT: (f64, f64) = (4.6, 4.75);
const FLAMES: [C; 3] = [0xF07A22, 0xFFC740, 0xFFF3C0];

pub const SCENE: Scene = Scene {
    id: "A1D",
    name: "Camp Triangle",
    when: When::House,
    len: |_| 7.6,
    wait: Some(WAIT),
    read: 1.45,
    tidy: false,
    sounds: |cx| {
        let mut l = vec![];
        for a in DINGS.map(|a| a * 1000.0) {
            l.extend([(a, 1760.0, 1750.0, 520.0, 0.12, Sine), (a, 2637.0, 2630.0, 300.0, 0.06, Sine)]);
        }
        l.extend((0..12).map(|i| (500.0 + i as f64 * 460.0, 900.0, 500.0, 40.0, 0.03, Hiss)));
        l.extend([(BURN * 1000.0, 400.0, 1400.0, 350.0, 0.09, Hiss), (BLOW * 1000.0, 1500.0, 400.0, 420.0, 0.13, Hiss), (4650.0, 300.0, 200.0, 120.0, 0.1, Sine)]);
        if cx.pressed.is_some() {
            l.extend(pop(PRESS));
        }
        l.extend(tune(5.2, &[523.0, 659.0, 784.0], 0.09, 120.0, Square));
        l
    },
    sample: || Said::new("ANNOUNCEMENT \u{b7} ALEX", "Supper's ready", &["On My Way", "Two Minutes"], false),
    paint,
    words: |t, _, g| {
        let k = on(t);
        let s: f64 = DINGS.iter().map(|a| swing(t, *a, 7.0, 46.0)).sum();
        g.all_by(|i| (mix(1.0, 0.1, k), s * if i % 2 == 1 { 2.4 } else { -2.4 }, 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| ask(g, t, (1.15, 5.4), 134.0, cx.press(t, PRESS, PRESS + 0.28))),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.7, 1.0), (6.2, 1.0), (6.85, 0.0)])
}

// ---- the camp

fn pine(x: &mut Px, px: f64, y: f64, h: f64, c: C) {
    let mut j = 0.0;
    while j < h {
        let w = ((j % 9.0) / 9.0 * 0.45 + 0.55) * j * 0.27 + 1.0;
        x.rect(px - w, y - h + j, 2.0 * w, 1.0, c);
        j += 1.0;
    }
    x.rect(px - 1.0, y, 3.0, 3.0, c);
}
fn night(x: &mut Px, c: f64) {
    x.bands(160.0, 44.0, 189.0, &[0x0A0F2A, 0x0F1838, 0x152347, 0x1C3056, 0x254062, 0x31526A]);
    stars(x, c, 44, 130.0);
    x.disc(22.0, 100.0, 8.0, 0xF2D98A);
    x.disc(25.0, 98.0, 7.0, 0x152347);
    for i in 0..160 {
        let i = i as f64;
        let h = 52.0 + 9.0 * (i * 0.06).sin() + 4.0 * (i * 0.15).sin();
        x.rect(i, 189.0 - h, 1.0, h, 0x16283A);
    }
    for i in 0..14 {
        let i = i as f64;
        pine(x, i * 13.0 - 3.0, 182.0, 44.0 + rnd(i) * 26.0, 0x0F2130);
    }
    for i in 0..9 {
        let i = i as f64;
        pine(x, i * 21.0 + 6.0, 188.0, 34.0 + rnd(i + 20.0) * 24.0, 0x0B1822);
    }
    // ---- the fire's light, on the ground too
    let f = 1.0 + 0.06 * (c * 11.0).sin() + 0.04 * (c * 17.0).sin();
    x.glow(62.0, 166.0, r(58.0 * f) as i32, 0x8A3A1A, 0.62);
    x.glow(62.0, 170.0, r(32.0 * f) as i32, 0xD06A24, 0.6);
    for i in 0..160 {
        let i = i as f64;
        let h = 12.0 + 1.5 * (i * 0.1).sin();
        x.rect(i, 189.0 - h, 1.0, h, blend(0x1A3024, 0x8A5A2A, (0.75 - (i - 62.0).abs() / 62.0).max(0.0)));
    }
}
fn fire(x: &mut Px, px: f64, y: f64, c: f64, s: f64) {
    for (o, (col, k)) in [(0xC8381E, 1.0f64), (0xF07A22, 0.78), (0xFFC740, 0.52), (0xFFF3C0, 0.28)].into_iter().enumerate() {
        for i in (-11..=11).map(f64::from).filter(|i| i.abs() < 11.5 * k.sqrt()) {
            let h = 26.0 * (1.0 - (i / 11.5).powi(2)) * (0.72 + 0.28 * (c * 9.0 + i * 0.9 + o as f64).sin() + 0.14 * (c * 17.0 + i * 2.0).sin()) * k * s;
            x.rect(px + i, y - h, 1.0, h, col);
        }
    }
    for i in (0..9).filter(|_| s > 0.5) {
        let u = (c * 0.7 + i as f64 / 9.0) % 1.0;
        x.dot(px - 8.0 + (i * 7 % 17) as f64 + 4.0 * (u * 7.0 + i as f64).sin(), y - 18.0 - u * 46.0, if u < 0.5 { 0xFFC740 } else { 0xD8602A });
    }
}
fn logs(x: &mut Px, px: f64, y: f64) {
    for b in [0.18, -0.18] {
        for i in -15..=15 {
            x.rect(px + i as f64, y - 2.0 + i as f64 * b, 1.0, 5.0, if i % 7 == 0 { 0x4A2C18 } else { 0x7A4A2C });
        }
    }
    for s in [-15.0, 15.0] {
        x.disc(px + s, y + 1.0, 3.0, 0xC99A66);
        x.disc(px + s, y + 1.0, 1.4, 0x7A4A2C);
    }
    for i in -3..4 {
        x.oval(px + i as f64 * 6.0, y + 5.0, 3.0, 2.2, if i % 2 != 0 { 0x6B7080 } else { 0x8E93A8 });
    }
}
/// A marshmallow, this well done, and the flames round it.
fn marshmallow(x: &mut Px, px: f64, y: f64, done: f64) {
    let c = blend(0xFFF6E6, 0x4A3028, done);
    slab(x, r(px - 4.0), r(y - 5.0), 9.0, 9.0, &[dark(c, 0.35), dark(c, 0.15), c, light(c, 0.3), light(c, 0.6)]);
}
fn alight(x: &mut Px, px: f64, y: f64, c: f64, k: f64) {
    if k <= 0.0 {
        return;
    }
    for (col, q) in FLAMES.into_iter().zip([1.0f64, 0.65, 0.35]) {
        for i in (-6..=6).map(f64::from).filter(|i| i.abs() <= 6.0 * q.sqrt()) {
            let h = 17.0 * (1.0 - (i / 6.6).powi(2)) * (0.75 + 0.25 * (c * 14.0 + i).sin()) * q * k;
            x.rect(px + i, y + 3.0 - h, 1.0, h, col);
        }
    }
}
fn triangle(x: &mut Px, t: f64) {
    let drop = keys(t, &[(0.3, -80.0), (0.8, 0.0), (6.15, 0.0), (6.6, -90.0)]);
    if drop < -79.0 {
        return;
    }
    let (s, c) = (DINGS.iter().map(|a| swing(t, *a, 3.0, 20.0)).sum::<f64>() * 0.09).sin_cos();
    let (px, y) = (103.0, 88.0 + drop);
    x.rect(px, 44.0, 1.0, (y + 4.0 - 44.0).ceil().max(0.0), 0xC9BFA6);
    let l = [(0.0, 4.0), (17.0, 34.0), (-17.0, 34.0), (-2.0, 8.0)].map(|(a, b)| (px + a * c - b * s, y + a * s + b * c));
    for (col, w, o) in [(0x3B3E49, 5.0, 0.0), (0xA3A9BC, 3.0, 0.0), (PURE, 1.0, -1.0)] {
        for q in l.windows(2) {
            x.line_by(q[0].0 + o, q[0].1 + o, q[1].0 + o, q[1].1 + o, col, w);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, c) = (on(t), cx.c);
    if k <= 0.0 {
        return;
    }
    behind(l, k, |x| night(x, c));
    let (x, y) = (&mut l.m, (1.0 - k) * 70.0);
    // ---- a tent, the fire, and the marshmallow nobody watches
    x.plate(136.0, r(184.0 + y), &[(-24.0, 4.0), (-2.0, -34.0), (2.0, -34.0), (24.0, 4.0)], &tones(0xC97A3A));
    x.plate(136.0, r(184.0 + y), &[(-9.0, 4.0), (0.0, -28.0), (9.0, 4.0)], &[0x140C10, 0x1D1218, 0x2A1A20, 0x3A2428, 0x6A4030]);
    x.rect(135.0, 146.0 + y, 2.0, 6.0, 0x8A5A2C);
    logs(x, 62.0, 184.0 + y);
    fire(x, 62.0, 183.0 + y, c, cl(k * 1.4 - 0.3));
    if k > 0.5 && t < 6.3 {
        let done = keys(t, &[(1.6, 0.0), (BURN, 0.35), (BLOW, 1.0)]);
        let hot = keys(t, &[(BURN, 0.0), (BURN + 0.2, 1.0), (BLOW + 0.1, 1.0), (BLOW + 0.35, 0.0)]);
        let (px, y) = (if cx.others() > 1 { 82.0 } else { 78.0 }, 157.0 + y);
        x.line_by(98.0, y + 31.0, px + 3.0, y + 1.0, 0x8A5A2C, 2.0);
        marshmallow(x, px, y, done);
        alight(x, px, y - 2.0, c, hot);
        for i in (0..3).filter(|_| t > BLOW).map(f64::from) {
            x.steam(t, BLOW + 0.15 + i * 0.35, (px, y - 6.0), (3.0, -20.0), 0.9, 7, [0x8E93A8, 0x5F6474], i);
        }
    }
    triangle(x, t);
    for a in DINGS {
        let u = (t - a) / 0.5;
        if u > 0.0 && u < 1.0 {
            x.ring(103.0, 110.0, 20.0 + 20.0 * u, blend(0xFFF3C0, 0x152347, u));
        }
    }
    cut(&mut l.b);
    cut(&mut l.m);
}

// ---- who's there

fn guitar(x: &mut Px, c: C, now: f64) {
    let s = (now * 16.0).sin();
    for (rad, c) in [(15.0, 0x8A5A2C), (13.0, 0xF5EFDC), (3.0, 0xC9BFA6)] {
        x.disc(66.0, 124.0, rad, c);
    }
    x.line_by(78.0, 118.0, 118.0, 100.0, 0x6E4A2A, 5.0);
    x.line_by(78.0, 117.0, 118.0, 99.0, 0xA5663A, 2.0);
    slab(x, 116.0, 94.0, 9.0, 9.0, &tones(c));
    for q in [-1.0, 1.0] {
        x.line(62.0, 125.0 + q, 120.0, 99.0 + q, 0xE4E7F0);
    }
    x.disc(64.0 + 3.0 * s, 122.0 + 5.0 * s, 3.0, 0xF6F6F8);
}
fn blanket(x: &mut Px, c: C) {
    let tone = tones(c);
    x.plate(80.0, 92.0, &[(-27.0, 4.0), (-20.0, 0.0), (20.0, 0.0), (27.0, 4.0), (28.0, 30.0), (-28.0, 30.0)], &tone);
    x.rect(54.0, 97.0, 52.0, 4.0, 0xF5EFDC);
    for i in 0..5 {
        x.rect(58.0 + i as f64 * 10.0, 106.0, 5.0, 2.0, tone[4]);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    let (x, y) = if t > BURN && t < 4.4 { (222.0, 440.0) } else { (180.0, 470.0) };
    crew(t, cx, WAIT.1, l, vec![
        // ---- it sings, and is a little put out by the smoke
        Role::out(0.45, 6.05, spot(70.0, 420.0, 0.42)).down().hat(ranger).hold(move |x, col, _| guitar(x, col, c)).act(move |q, k, _| {
            q.e.roll += 0.1 * (c * 8.0).sin() * k;
            q.e.y -= 4.0 * (c * 8.0).sin().abs() * k;
            q.e.joyful(t, 1.6, 2.6, 0.0);
            q.e.lid = q.e.lid.max(0.2 * keys(t, &[(2.7, 0.0), (2.9, 1.0), (3.8, 1.0), (4.0, 0.0)]));
        }),
        // ---- it toasts its own, properly
        Role::out(0.6, 6.1, spot(270.0, 496.0, 0.36)).hat(ranger).look(x, y).hold(move |x, _, _| {
            x.line_by(54.0, 118.0, 14.0, 92.0, 0x8A5A2C, 2.0);
            marshmallow(x, 14.0, 90.0, 0.15 + 0.3 * keys(t, &[(1.5, 0.0), (5.0, 1.0)]));
        }).act(move |q, k, _| q.e.size = 1.0 + 0.13 * k * keys(t, &[(BURN + 0.1, 0.0), (BURN + 0.3, 1.0), (BLOW, 1.0), (BLOW + 0.3, 0.0)])),
        // ---- in a blanket, nearly asleep
        Role::out(0.7, 6.15, spot(384.0, 474.0, 0.34)).hat(woolly).hold(|x, c, _| blanket(x, c)).act(move |q, k, _| {
            q.e.lid = q.e.lid.max(0.42 * k * (1.0 - hill(t, DINGS[0], 2.3)));
            q.e.joy *= 0.3;
        }),
        Role::shelf(0.8, 6.2).hat(ranger).hold(|x, _, i| {
            x.line_by(104.0, 112.0, 122.0, 78.0, 0x8A5A2C, 2.0);
            marshmallow(x, 122.0, 76.0, 0.1 + 0.2 * (i % 2) as f64);
        }),
    ]);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let p = path(t, &[(0.25, cx.home), (0.95, spot(366.0, 330.0, 0.6)), (2.75, spot(366.0, 330.0, 0.6)), (3.5, spot(316.0, 400.0, 0.58)), (4.75, spot(316.0, 400.0, 0.58)), (5.15, spot(330.0, 392.0, 0.58)), (5.95, spot(330.0, 392.0, 0.58)), (7.0, cx.home)]);
    let hit: f64 = DINGS.iter().map(|a| bump(t, a - 0.09, a + 0.09)).sum();
    // ---- it smells something, and blows it out
    let sad = keys(t, &[(2.45, 0.0), (2.7, 1.0), (4.7, 1.0), (5.0, 0.0)]);
    let blow = keys(t, &[(3.45, 0.0), (3.6, 1.0), (3.95, 1.0), (4.1, 0.0)]);
    e.x -= 7.0 * hit + 10.0 * sad + 8.0 * blow;
    e.y += 3.0 * hit + 8.0 * sad;
    e.size = 1.0 + 0.16 * keys(t, &[(2.45, 0.0), (2.65, 1.0), (3.3, 1.0), (3.5, 0.0)]);
    e.h = 1.0 - 0.42 * blow;
    e.lid = 0.3 * keys(t, &[(4.15, 0.0), (4.4, 1.0), (4.9, 1.0), (5.1, 0.0)]);
    e.blink(t, 2.15);
    e.joyful(t, 5.2, 6.9, 7.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let (w, beater) = (worn(t, 0.55, 6.2, 0), worn(t, 0.7, 2.3, 0));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| ranger(x, 0xC9A05A));
        don(x, &EYES, beater, |x| {
            x.line_by(46.0, 112.0, 20.0 + hit * 8.0, 92.0 - hit * 4.0, 0x3B3E49, 4.0);
            x.line_by(46.0, 111.0, 20.0 + hit * 8.0, 91.0 - hit * 4.0, 0xC6CBDA, 2.0);
        });
    }));
    a
}
