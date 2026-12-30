//! Magic Beans: a new chat. The leader drops a bean in the text box, and up it goes: a beanstalk grows past the clouds with
//! everyone on it, the old messages ride away as leaves, and a snail is first to the flower at the top.

use super::a09::path;
use super::bits::*;
use super::t01::{SKIN, chat_only, steps, tune, upto};
use super::t07::ramp;
use super::t17::{Clad, DUSKY, Out, ask, block, clad, gasp, hand, plate, see, shade};
use super::*;
use crate::grp::update::Noise::*;

/// When it all goes away again, and where the bean drops in.
const OUT: f64 = 7.35;
const BEAN: f64 = 226.0;
const DARK: C = 0x1E5A34;
const LEAF: C = 0x4FB052;

pub const SCENE: Scene = Scene {
    id: "T18",
    name: "Magic Beans",
    when: When::New,
    len: |_| 9.0,
    sounds: |_| {
        let mut l = vec![(150.0, 700.0, 900.0, 50.0, 0.12, Square), (560.0, 900.0, 400.0, 220.0, 0.09, Sine), (960.0, 240.0, 140.0, 120.0, 0.2, Sine), (1150.0, 120.0, 500.0, 900.0, 0.12, Square), (2100.0, 300.0, 1400.0, 3000.0, 0.1, Hiss)];
        l.extend([1700.0, 2000.0, 2300.0, 2600.0].map(|a| (a, 500.0, 1100.0, 200.0, 0.09, Sine)));
        l.extend([(4200.0, 1200.0, 1500.0, 120.0, 0.07, Square), (5250.0, 500.0, 150.0, 420.0, 0.18, Hiss)]);
        l.extend(tune(5.7, &[523.0, 659.0, 784.0, 1047.0, 1319.0], 0.1, 120.0, Square));
        l.extend([(6500.0, 880.0, 1100.0, 90.0, 0.09, Square), (7100.0, 900.0, 200.0, 600.0, 0.1, Hiss)]);
        l.extend(bing(7.9));
        l
    },
    paint,
    words,
    actor,
    team: Some(team),
    shake: |t| keys(t, &[(1.1, 0.0), (1.4, 2.0), (2.2, 2.0), (2.7, 0.0)]),
    ..USUAL
};

/// How high up it has got.
fn high(t: f64) -> f64 {
    1150.0 * ease((t - 2.1) / 3.5)
}
/// How far down the picture the stalk's tip is, while it grows.
fn tip(t: f64) -> f64 {
    keys(t, &[(1.15, 192.0), (2.15, 72.0), (5.2, 72.0), (5.9, 96.0)])
}
/// Where the stalk is, this high up.
fn stem(a: f64) -> f64 {
    104.0 + 8.0 * (a / 17.0).sin() + 3.0 * (a / 7.3).sin()
}
fn there(t: f64) -> f64 {
    keys(t, &[(1.3, 0.0), (2.2, 1.0), (OUT, 1.0), (OUT + 0.65, 0.0)])
}

// ------------------------------------------------------------------------------- the words ---

/// Each message becomes a leaf and is swept away, the last one first.
fn words(t: f64, _: &Cx, g: &mut G) {
    for i in (0..4).rev() {
        let u = (t - 1.62 - (3 - i) as f64 * 0.24).max(0.0);
        if u > 1.7 || !g.has(i) {
            continue;
        }
        let ((_, y, _, h), side) = (g.place(i), if i % 2 == 1 { 1.0 } else { -1.0 });
        let h = h.min(CHAT[i].h);
        let (k, mid, far) = (ease(u / 0.4), y + h / 2.0, g.reach(i).max(398.0) + 12.0);
        g.with(|g| {
            g.shift(30.0 * k * if i % 2 == 1 { 1.0 } else { -0.4 }, -150.0 * u - 420.0 * u * u);
            g.about(200.0, mid, side * 0.13 * k + 0.03 * (t * 9.0 + i as f64).sin() * k, 1.0 - 0.12 * k);
            if k > 0.0 {
                g.with(|g| {
                    g.alpha(k);
                    g.poly(&blade((-6.0, far), mid, h * 0.95, h * 0.95), DARK);
                    g.poly(&blade((0.0, far - 6.0), mid, h * 0.87, h * 0.84), 0x2F8A48);
                });
            }
            g.msg(i);
        });
    }
    ask(g, keys(t, &[(OUT + 0.35, 0.0), (OUT + 0.8, 1.0)]), TOP);
}
/// A long leaf with its points at these two places, bent so far up and down.
fn blade((x0, x1): (f64, f64), y: f64, up: f64, down: f64) -> Vec<(f64, f64)> {
    let l = |k: f64, bend: f64| {
        let n = 1.0 - k;
        let x = n.powi(3) * x0 + 3.0 * n * n * k * 60.0 + 3.0 * n * k * k * (x1 - 80.0) + k.powi(3) * x1;
        (x, y + 3.0 * n * k * bend)
    };
    (0..=20).map(|i| l(i as f64 / 20.0, -up)).chain((0..20).rev().map(|i| l(i as f64 / 20.0, down))).collect()
}

// ---------------------------------------------------------------------------- what's drawn ---

fn leaf(x: &mut Px, px: f64, y: f64, s: f64, side: f64) {
    for i in upto(18.0 * s) {
        let u = i / (18.0 * s);
        let h = 6.5 * s * (PI * (u * 1.05).min(1.0)).sin().max(0.0).powf(0.8);
        let (a, y) = (px + side * i, y - 7.0 * s * (u * 2.2).sin());
        x.rect(a, y - h, 1.0, h, light(LEAF, 0.22));
        x.rect(a, y, 1.0, h * 0.8, LEAF);
        x.dot(a, y + h * 0.8, DARK);
        x.dot(a, y, 0xA8E88A);
    }
}
fn cloud(x: &mut Px, px: f64, y: f64, s: f64, a: C, b: C) {
    let l = [(-20.0, 3.0, 9.0), (-6.0, -3.0, 13.0), (11.0, 0.0, 11.0), (24.0, 4.0, 7.0)];
    for (i, j, rad) in l {
        x.oval(px + i * s, y + j * s + 1.5, rad * s, rad * s * 0.66, b);
    }
    for (i, j, rad) in l {
        x.oval(px + i * s - 1.0, y + j * s - 1.0, rad * s * 0.92, rad * s * 0.54, a);
    }
}
/// The snail: its scarf blows till it's `up` there.
fn snail(x: &mut Px, px: f64, y: f64, t: f64, up: bool) {
    for i in 0..20 {
        let n = i as f64;
        x.rect(px - 10.0 + n, y + 4.0 - if i > 14 { (n - 14.0) * 0.8 } else { 0.0 }, 2.0, 4.0, if i % 5 > 0 { 0xF0D9A8 } else { 0xDDBE86 });
    }
    x.disc(px - 2.0, y - 2.0, 8.0, 0x6E3A1A);
    x.disc(px - 2.0, y - 2.0, 7.0, 0xC8783C);
    x.ring(px - 2.0, y - 2.0, 4.4, 0x8A4A20);
    x.disc(px - 2.5, y - 2.5, 2.0, 0xF2B45E);
    x.rect(px - 6.0, y - 7.0, 4.0, 1.0, 0xFFD9A0);
    for q in [0.0, 4.0] {
        x.line(px + 9.0 + q * 0.6, y, px + 9.0 + q, y - 8.0, 0xF0D9A8);
        x.disc(px + 9.0 + q, y - 9.0, 1.6, if up { 0xFFFFFF } else { 0x3A4A6A });
        x.dot(px + 9.0 + q, y - 9.0, 0x15171D);
    }
    if up {
        for i in 0..4 {
            x.dot(px + 9.0 + i as f64, y + 4.0 - if i == 0 || i == 3 { 1.0 } else { 0.0 }, 0x7A3A1A);
        }
        return;
    }
    x.rect(px + 6.0, y - 11.0, 9.0, 1.0, 0xB8324A);
    for i in (0..10).map(f64::from) {
        x.rect(px + 4.0 - i * 0.5, y + 1.0 + i + (t * 20.0 + i).sin(), 2.0, 1.0, 0xE84A5A);
    }
}
/// From the ground up to the evening sun, `c` high.
fn sky(b: &mut Px, t: f64, c: f64) {
    const SKY: [(f64, C); 7] = [(0.0, PAPER), (130.0, 0x1E3E78), (330.0, 0x3E8AD6), (640.0, 0x7CC4F0), (900.0, 0xF6C98A), (1250.0, 0xFFE7B0), (1500.0, 0xFFF1D0)];
    for y in 44..189 {
        b.rect(0.0, y as f64, 160.0, 1.0, ramp(&SKY, c + 189.0 - y as f64 + bay(0, y)));
    }
    let sun = 84.0 - (1150.0 - c) * 0.4;
    if c > 800.0 {
        for i in 0..12 {
            let (s, z) = (i as f64 / 12.0 * TAU + t * 0.12).sin_cos();
            for far in steps(30.0, 70.0, 1.5) {
                b.rect(30.0 + z * far, sun + s * far, 2.0, 2.0, 0xFFF3C8);
            }
        }
    }
    if c > 700.0 {
        b.disc(30.0, sun, 21.0, 0xFFD36A);
        b.disc(30.0, sun, 19.0, 0xFFF3B8);
    }
    for i in 0..18 {
        let n = i as f64;
        let a = 210.0 + n * 47.0;
        let y = 189.0 - (a - c) * 1.15;
        if y > 30.0 && y < 230.0 && a < 1080.0 {
            cloud(b, n * 61.0 % 170.0 - 4.0, y, 0.6 + 0.5 * rnd(n), 0xFFFFFF, 0xC9DDF2);
        }
    }
    if t > 2.3 && t < 5.3 {
        for i in 0..22 {
            let u = (t * 2.2 + rnd(i as f64)) % 1.0;
            b.rect(rnd(i as f64 + 40.0) * 160.0, 40.0 + u * 170.0, 1.0, 13.0, 0xD9EEFF);
        }
    }
    // a bird goes by
    if t > 3.7 && t < 4.8 {
        let (y, f) = (keys(t, &[(3.7, 40.0), (4.8, 200.0)]), (t * 26.0).sin() * 4.0);
        b.oval(54.0, y, 6.0, 4.0, 0x4C6AA8);
        b.disc(61.0, y - 3.0, 3.4, 0x4C6AA8);
        b.rect(64.0, y - 3.0, 4.0, 2.0, 0xF5B53A);
        b.dot(62.0, y - 4.0, 0xFFFFFF);
        b.line_by(52.0, y, 46.0, y - 7.0 - f, 0x7FA0DC, 3.0);
        b.line_by(49.0, y + 1.0, 42.0, y + 3.0, 0x34508A, 2.0);
    }
}
/// The stalk: two twisted strands, leaves, the curly tip, and at last the flower.
fn stalk(b: &mut Px, t: f64, c: f64, top: f64) {
    for y in r(top.max(40.0)) as i32..189 {
        let y = y as f64;
        let (a, w) = (c + 189.0 - y, (1.2 + (y - top) * 0.12).min(5.0));
        let (x, q) = (stem(a), (a / 6.0).sin() * w * 0.55);
        b.rect(x - w - 1.0, y, 2.0 * w + 2.0, 1.0, 0x1A4A2A);
        b.rect(x - w, y, 2.0 * w, 1.0, 0x3C9A48);
        b.rect(x + q - 1.5, y, 3.0, 1.0, 0x7ED86A);
        b.rect(x - q - 1.0, y, 2.0, 1.0, 0x256E38);
    }
    let first = (c / 24.0).floor() as i32;
    for i in (first - 1..first + 8).filter(|i| *i > 0) {
        let n = i as f64;
        let (y, side) = (189.0 - (n * 24.0 + 10.0 - c), if i % 2 == 1 { 1.0 } else { -1.0 });
        let k = cl((y - top) / 22.0);
        if k > 0.0 && y < 196.0 && y > 34.0 {
            leaf(b, stem(n * 24.0 + 10.0) + side * 3.0, y, 0.45 + 0.75 * k * (0.7 + 0.4 * rnd(n)), side);
        }
    }
    for i in (0..14).map(f64::from) {
        let ((s, z), far) = ((i * 0.45).sin_cos(), 9.0 - i * 0.55);
        b.rect(stem(c + 189.0 - top) + 8.0 - z * far, top - s * far, 2.0, 2.0, 0x7ED86A);
    }
    let k = ease((t - 5.8) / 0.35) * (1.0 - ease((t - OUT + 0.25) / 0.2));
    if k > 0.0 {
        let (x, y) = (stem(c + 189.0 - tip(5.9)) + 8.0, top - 9.0);
        for i in 0..7 {
            let (s, z) = (i as f64 / 7.0 * TAU + 0.2).sin_cos();
            b.disc(x + z * 8.0 * k, y + s * 8.0 * k, 4.6 * k, if i % 2 == 1 { 0xFF8FB8 } else { 0xFF6FA0 });
        }
        b.disc(x, y, 4.6 * k, 0xF5B53A);
        b.disc(x - 1.0, y - 1.0, 2.6 * k, 0xFFE28A);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if t > OUT + 0.75 {
        return;
    }
    let (c, on) = (high(t), there(t));
    if on > 0.0 {
        sky(&mut l.b, t, c);
    }
    if t < 3.0 {
        l.b.thin(on);
    }
    if t > 1.12 {
        stalk(&mut l.b, t, c, tip(t) + if t > OUT - 0.3 { 240.0 * ease((t - OUT + 0.3) / 0.8).powi(2) } else { 0.0 });
    }
    // the clouds they come out through
    if on > 0.0 && t > 4.85 {
        let y = keys(t, &[(4.85, 34.0), (5.45, 182.0), (5.75, 174.0)]);
        for row in [0.0, 1.0] {
            for i in (0..7).map(f64::from) {
                let (a, b) = if row > 0.0 { (0xFFFFFF, 0xD6DCF0) } else { (0xF2F6FF, 0xB9C9E8) };
                cloud(&mut l.m, i * 27.0 - 4.0 + row * 12.0 + 3.0 * (t + i).sin(), y + 4.0 + row * 9.0 + 2.0 * (t * 1.5 + i).sin(), 0.95, a, b);
            }
        }
    }
    l.m.thin(on);
    if on < 1.0 && t > 5.0 {
        l.b.thin(on);
    }
    // the snail holds on, and is first to the flower
    if t > 2.0 && t < OUT + 0.2 {
        let y = if t < 5.2 { keys(t, &[(2.0, 205.0), (2.8, 150.0), (4.9, 132.0), (5.2, 150.0)]) } else { keys(t, &[(5.2, 150.0), (6.4, 113.0), (OUT - 0.2, 113.0), (OUT + 0.2, 210.0)]) };
        let x = stem(c + 189.0 - y);
        snail(&mut l.m, x - 11.0, y, t, t > 6.35);
        if t > 6.45 && t < 7.0 {
            for (q, up) in [(0.0, 0.0), (1.0, 5.0), (2.0, 0.0)] {
                l.m.spark(x - 22.0 + q * 7.0, y - 18.0 - up, 1.0, 0xFFFFFF);
            }
        }
    }
    chat_only(l);
    bean(&mut l.f, t, cx.team);
}
/// It drops into the text box with a splash.
fn bean(f: &mut Px, t: f64, team: bool) {
    if t > 0.5 && t < 1.25 {
        let k = cl((t - 0.5) / 0.45);
        let y = if team { mix(40.0, 552.0, k * k) / CP } else { mix(80.0, 552.0, k * k) / CP - 7.8 * (PI * k).sin() };
        let x = mix(344.0, BEAN, k) / CP;
        f.oval(x, y, 4.5, 3.4, 0x2E6E3A);
        f.oval(x - 0.6, y - 0.6, 3.5, 2.5, 0x8AE06A);
        f.rect(x - 2.0, y - 2.0, 2.0, 1.0, 0xE8FFD0);
    }
    let u = (t - 0.95) / 0.6;
    if u > 0.0 && u < 1.0 {
        for i in 0..8 {
            let (s, c) = (i as f64 * 0.8).sin_cos();
            f.spark(BEAN / CP + c * 18.0 * u, 197.0 + s * 7.0 * u, if u < 0.5 { 1.0 } else { 0.0 }, 0xC8FF9A);
        }
    }
}

// ------------------------------------------------------------------------------- everybody ---

fn straw_hat(x: &mut Px, c: C) {
    const STRAW: C = 0xE3B95C;
    let t = tones(STRAW);
    x.oval(80.0, 66.0, 29.0, 5.0, t[0]);
    x.oval(80.0, 65.0, 28.0, 4.4, t[2]);
    x.oval(76.0, 64.0, 18.0, 2.0, t[3]);
    plate(x, 80.0, 64.0, &[(-14.0, 0.0), (-13.0, -10.0), (-8.0, -14.0), (8.0, -14.0), (13.0, -10.0), (14.0, 0.0)], STRAW);
    for j in 0..4 {
        for i in (-12..13).step_by(4) {
            x.rect(80.0 + i as f64 + (j % 2) as f64 * 2.0, 52.0 + j as f64 * 3.0, 2.0, 1.0, t[1]);
        }
    }
    x.rect(66.0, 60.0, 28.0, 4.0, c);
    x.rect(66.0, 60.0, 28.0, 1.0, light(c, 0.4));
}
/// The leaf the leader rides on.
fn seat(x: &mut Px, t: f64) {
    for i in (0..70).map(f64::from) {
        let h = 13.0 * (PI * (i / 68.0).min(1.0)).sin();
        let y = 108.0 - 6.0 * (i * 0.045).sin() + 1.5 * (i * 0.2 + t * 8.0).sin();
        x.rect(45.0 + i, y - h * 0.4, 1.0, h * 0.5, 0x8AE06A);
        x.rect(45.0 + i, y + h * 0.1, 1.0, h * 0.6, LEAF);
        x.dot(45.0 + i, y + h * 0.7, DARK);
        x.dot(45.0 + i, y, 0xD0FFB0);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, at) = (EYES, |x, y, s| Spot { x, y, s });
    let mut p = path(t, &[(1.0, cx.home), (2.05, at(362.0, 420.0, 0.56)), (2.9, at(372.0, 300.0, 0.58)), (5.0, at(372.0, 290.0, 0.58)), (5.75, at(374.0, 340.0, 0.58)), (7.1, at(374.0, 340.0, 0.58)), (8.2, cx.home)]);
    let float = keys(t, &[(2.0, 0.0), (2.5, 1.0), (6.8, 1.0), (7.1, 0.0)]);
    p.x += 6.0 * (t * 2.1).sin() * float;
    p.y += 5.0 * (t * 3.0).sin() * float;
    e.y += 8.0 * hill(t, 0.42, 0.7);
    see(&mut e, (p.x, p.y), (BEAN, 540.0), 0.7 * keys(t, &[(0.6, 0.0), (0.8, 1.0), (1.3, 1.0), (1.6, 0.0)]));
    gasp(&mut e, bump(t, 1.3, 1.8));
    e.open *= 1.0 - 0.25 * keys(t, &[(2.4, 0.0), (2.8, 1.0), (5.0, 1.0), (5.3, 0.0)]);
    see(&mut e, (p.x, p.y), (250.0, 300.0), 0.9 * keys(t, &[(6.2, 0.0), (6.4, 1.0), (6.9, 1.0), (7.1, 0.0)]));
    e.h *= 1.0 - 0.35 * keys(t, &[(6.45, 0.0), (6.6, 1.0), (6.9, 1.0), (7.05, 0.0)]);
    e.blink(t, 5.55);
    e.joyful(t, 5.75, 6.15, 8.0);
    e.joyful(t, 8.25, 8.55, 4.0);
    let w = clad(t, 1.35, 6.95, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        shade(x, &e, w, DUSKY);
        if t > 1.8 && t < 7.2 {
            thinned(x, clad(t, 1.8, 6.95, 0), |x| seat(x, t));
        }
    }));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| straw_hat(x, PURPLE));
        // (its ribbon, in the wind)
        if w > 0.9 && t > 2.3 && t < 5.2 {
            for i in (0..12).map(f64::from) {
                x.rect(94.0 + i, 62.0 + i * 0.3 + 2.0 * (t * 22.0 + i * 0.6).sin(), 1.0, 3.0, 0x7D63FF);
            }
        }
    }));
    a
}
/// One rides a leaf, one comes with a watering can that turns into a parasol, and the rest grow flowers of their own.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let out = match i {
            0 => Some(Out { x: 78.0 + 4.0 * (t * 2.0).sin(), y: keys(t, &[(1.3, 470.0), (2.2, 470.0), (2.9, 300.0), (5.0, 250.0), (6.0, 300.0)]), s: 0.4, from: 1.2, till: 6.8, long: 1.3, right: false }),
            1 => Some(Out { x: 366.0, y: keys(t, &[(1.6, 486.0), (2.3, 470.0), (2.9, 440.0), (5.2, 452.0), (5.9, 462.0)]), s: 0.36, from: 1.45, till: 6.9, long: 1.3, right: true }),
            _ => None,
        };
        let k = out.map_or(0.0, |o| o.send(q, cx, i, t));
        match i {
            0 => {
                if t > 2.4 && t < 5.2 {
                    q.e.x += 3.0 * (t * 40.0).sin();
                    q.e.open *= 0.75;
                }
                q.e.joyful(t, 5.8, 7.0, 7.0);
            }
            1 => {
                if t < 2.2 {
                    see(&mut q.e, (q.x, q.y), (250.0, 540.0), k);
                }
                q.e.joyful(t, 5.8, 7.0, 7.0);
            }
            _ => {
                if t > 2.1 && t < 5.3 {
                    q.e.y += 3.0 * (t * 14.0 + n * 1.6).sin();
                }
                q.e.joyful(t, 5.8, 6.9, 6.0);
            }
        }
        let look = Clad { on: 0.75, off: 6.95, face: Some(DUSKY) };
        look.wear(q, i, t, out, move |x| straw_hat(x, c), move |x| match i {
            0 => glider(x, t),
            1 => can(x, t, c),
            _ => potted(x, t, n),
        });
    }
}
fn glider(x: &mut Px, t: f64) {
    if t <= 2.1 {
        return;
    }
    for i in (0..44).map(f64::from) {
        let (w, y) = (8.0 * (PI * (i / 42.0).min(1.0)).sin(), 101.0 + 2.0 * (i * 0.2 + t * 9.0).sin());
        x.rect(58.0 + i, y - w * 0.3, 1.0, w, LEAF);
        x.dot(58.0 + i, y + w * 0.4, DARK);
    }
    hand(x, 64.0, 101.0, SKIN);
    hand(x, 97.0, 101.0, SKIN);
}
fn can(x: &mut Px, t: f64, c: C) {
    block(x, 92.0, 96.0, 18.0, 14.0, 0x8A93A8);
    x.line_by(92.0, 100.0, 82.0, 94.0, 0x8A93A8, 3.0);
    x.rect(79.0, 92.0, 4.0, 5.0, 0xC6CDE0);
    if t < 2.2 {
        for i in 0..7 {
            let u = (t * 2.0 + i as f64 / 7.0) % 1.0;
            x.rect(79.0 - u * 9.0, 97.0 + u * 22.0, 1.0, 2.0, 0x8CD0FF);
        }
    } else {
        x.line_by(112.0, 100.0, 118.0, 54.0, 0x6E4A2A, 2.0);
        x.oval(116.0, 54.0, 14.0, 7.0, c);
        x.clear(100.0, 56.0, 34.0, 8.0);
    }
    hand(x, 104.0, 96.0, SKIN);
}
fn potted(x: &mut Px, t: f64, n: f64) {
    let k = keys(t, &[(1.5 + n * 0.15, 0.0), (2.4 + n * 0.15, 1.0)]);
    let h = 22.0 * k;
    for j in upto(h) {
        x.rect(107.0 + 1.5 * (j * 0.4).sin(), 106.0 - j, 2.0, 1.0, 0x3C9A48);
    }
    if k > 0.3 {
        leaf(x, 108.0, 106.0 - h * 0.5, 0.35, 1.0);
    }
    if k > 0.9 {
        let o = ease((t - 5.7 - n * 0.1) / 0.3);
        for a in 0..5 {
            let (s, c) = (a as f64 * 1.26).sin_cos();
            x.disc(108.0 + c * 4.0 * o, 104.0 - h + s * 4.0 * o, 2.4, [0xFF8FB8, 0xFFD36A, 0x9AD0FF][n as usize % 3]);
        }
        x.disc(108.0, 104.0 - h, 2.0, 0xFFF1B8);
    }
    block(x, 101.0, 103.0, 14.0, 7.0, 0xB8653A);
}
