//! Hamster Power: a limit is nearly used up. The chat turns out to run on one hamster in a wheel, and it's tired: the lights go
//! down with it. The leader holds out a seed on a rod and then runs in the wheel itself, and everything is bright again. The
//! others turn a crank, cheer it on and hold lamps.

use super::a09::{path, slab};
use super::a12b::{Place, SKIN, card_open, dark_face, dress, dressed, gasp, hand, peek, see, sky, trip, with_face, wood};
use super::bits::*;
use super::t06::{blink_waiting, chat_only};
use super::t07::OWN;
use super::*;
use crate::grp::update::Noise::{Sine, Square};
use std::rc::Rc;
use std::sync::OnceLock;

const PRESS: f64 = 5.0;
/// The middle of the wheel, how big it is, and where the dynamo is, in squares.
const HUB: (f64, f64) = (46.0, 141.0);
const RIM: f64 = 40.0;
const DYNAMO: f64 = 146.0;
const YELLOW: C = 0xFFC740;
const GREY: C = 0x5E6680;
const UNLIT: C = 0x3A3F50;
/// The hamster's colours: its edge, itself, its belly, its ears and feet, its eyes.
const FUR: [C; 5] = [0xA8622E, 0xE59A4E, 0xFFF0DC, 0xF7C6B0, 0x2A1A10];

pub const SCENE: Scene = Scene {
    id: "A13B",
    name: "Hamster Power",
    when: When::Limit,
    len: |_| 8.9,
    wait: Some((4.835, 4.845)),
    read: 0.9,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = (0..12).map(f64::from).map(|i| ((0.7 + i * 0.11 + i * i * 0.022) * 1000.0, 420.0 - i * 18.0, 380.0 - i * 18.0, 45.0, 0.08, Square)).collect();
        l.extend(bing_at(0.7, 520.0));
        l.extend([(1600.0, 240.0, 60.0, 2300.0, 0.09, Square), (4000.0, 300.0, 200.0, 260.0, 0.08, Sine), (4350.0, 300.0, 200.0, 260.0, 0.08, Sine)]);
        l.extend(pop(PRESS));
        l.extend([(5500.0, 500.0, 1000.0, 150.0, 0.1, Sine), (5700.0, 60.0, 260.0, 700.0, 0.1, Square)]);
        l.extend((0..9).map(f64::from).map(|i| (5800.0 + i * 95.0, 420.0, 380.0, 40.0, 0.08, Square)));
        l.extend(super::a09::tune(6.15, &[523.0, 659.0, 784.0, 1047.0], 0.09, 90.0, Square));
        l
    },
    sample: || Said::new("CLAUDE LIMIT", "90% used. Resets at 17:00", &["Use Local AI", "OK"], false),
    paint,
    words: |t, _, g| {
        let a = keys(t, &[(0.25, 1.0), (0.75, 0.0), (7.0, 0.0), (7.6, 1.0)]) * power(t).clamp(0.04, 1.0);
        g.all_by(|_| (a, 0.0, 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        g.notice(14.0, 134.0, 420.0, card_open(t, 0.55, 0.9, PRESS), cx.press(t, PRESS, PRESS + 0.3));
    }),
    hud: |t| mix(0.38, 1.0, cl(power(t))),
    ..USUAL
};

/// How bright the lights are.
fn power(t: f64) -> f64 {
    let flickers = if t > 2.2 && t < 3.9 { 0.13 * (t * 9.0).sin() * (t * 3.3).sin() } else { 0.0 };
    flickers + keys(t, &[(1.5, 1.0), (3.3, 0.3), (3.9, 0.3), (4.3, 0.12), (5.75, 0.12), (6.15, 1.1), (6.9, 1.0)])
}
/// How far round the wheel is.
fn turned(t: f64) -> f64 {
    static ALL: OnceLock<Vec<f64>> = OnceLock::new();
    let l = ALL.get_or_init(|| {
        let speed = |t: f64| keys(t, &[(0.6, 0.0), (1.0, 13.0), (1.6, 13.0), (3.4, 3.4), (3.8, 2.4), (4.15, 0.0), (5.7, 0.0), (6.0, 15.0), (6.6, 13.0), (7.2, 0.0)]);
        (0..=1000).scan(0.0, |a, i| {
            *a += speed(i as f64 / 100.0) * 0.01;
            Some(*a)
        }).collect()
    });
    let v = cl(t / 10.0) * 999.0;
    mix(l[v as usize], l[v as usize + 1], v.fract())
}

// ---- the shed
fn shed() -> Rc<Pic> {
    pic("a13b shed", SW, SH, (0.0, 0.0), |x| {
        wood(x, 0.0, 44.0, 160.0, 120.0, 0x3E4A78, 13.0);
        for i in (0..160).step_by(32) {
            x.rect(i as f64, 44.0, 1.0, 120.0, 0x2A3458);
        }
        sky(x, 164, 190, &[0x6A4A5A, 0x54384A, 0x402A3C]);
        x.rect(0.0, 163.0, 160.0, 2.0, 0x8A6A7A);
        for i in (0..60).map(f64::from) {
            x.rect(rnd(i) * 160.0, 166.0 + rnd(i + 5.0) * 22.0, 3.0, 1.0, 0xE0B86A);
        }
        slab(x, 98.0, 140.0, 26.0, 24.0, &tones(0x8E5A34));
        x.words("NUTS", 111.0, 149.0, 1.0, 0xF7F0DC, None, flat);
        x.oval(DYNAMO, 150.0, 12.0, 13.0, GREY);
        x.oval(DYNAMO, 150.0, 10.0, 11.0, UNLIT);
        x.disc(DYNAMO, 150.0, 3.0, 0xC8503E);
    })
}
#[derive(Clone, Copy, PartialEq)]
enum Does {
    Runs,
    Puffs,
    Munches,
}
/// The hamster with its feet here. `a`: how far round the wheel is; `now`: the clock.
fn hamster(x: &mut Px, px: f64, y: f64, a: f64, now: f64, does: Does) {
    let [edge, fur, belly, ear, eye] = FUR;
    let a = a * 2.2;
    let hop = if does == Does::Runs { a.sin().abs() * 2.0 } else { 0.0 };
    let y = y - hop;
    if does == Does::Runs {
        for q in [-1.0, 1.0] {
            for s in [0.0, 1.0] {
                let u = (a + q * 1.4 + s * PI).sin() * 5.0;
                x.line_by(px + q * 7.0, y - 3.0, px + q * 7.0 + u, y + 1.0 + hop * if s > 0.0 { 1.0 } else { 0.4 }, 0xB8763A, 2.0);
                x.rect(px + q * 7.0 + u - 1.0, y + hop * 0.5, 4.0, 2.0, ear);
            }
        }
    }
    let puff = if does == Does::Puffs { 1.2 * (now * 13.0).sin() } else { 0.0 };
    x.oval(px, y - 9.0, 14.0 + puff, 9.5 + puff * 0.6, edge);
    x.oval(px - 0.5, y - 9.8, 13.0 + puff, 8.4 + puff * 0.6, fur);
    x.oval(px + 2.0, y - 5.5, 9.5, 4.6, belly);
    x.disc(px - 13.0, y - 8.0, 2.4, ear);
    // the head
    let (hx, hy) = (px + 12.0, y - if does == Does::Puffs { 12.0 } else { 14.0 });
    for q in [-5.0, 4.0] {
        x.disc(hx + q, hy - 8.0, 3.6, edge);
        x.disc(hx + q, hy - 8.0, 2.0, ear);
    }
    x.oval(hx, hy, 9.4, 8.4, edge);
    x.oval(hx - 0.4, hy - 0.7, 8.5, 7.6, fur);
    let cheek = if does == Does::Munches { 1.2 * (now * 22.0).sin() } else { 0.0 };
    x.oval(hx + 3.0, hy + 3.4, 6.0 + cheek, 4.2, belly);
    match does {
        Does::Puffs => {
            x.rect(hx - 2.0, hy - 2.0, 4.0, 1.0, eye);
            x.rect(hx + 4.0, hy - 2.0, 4.0, 1.0, eye);
            x.disc(hx + 5.0, hy + 5.0, 2.0, 0x8E2A3A);
        }
        Does::Munches => {
            for q in [-1.0, 4.0] {
                x.line(hx + q, hy - 2.0, hx + q + 1.0, hy - 3.0, eye);
                x.dot(hx + q + 2.0, hy - 2.0, eye);
            }
        }
        Does::Runs => {
            for q in [0.0, 6.0] {
                x.disc(hx + q, hy - 2.0, 1.7, eye);
                x.dot(hx + q, hy - 3.0, 0xFFFFFF);
            }
        }
    }
    x.rect(hx + 4.0, hy + 1.0, 2.0, 2.0, 0xD8707A);
}
/// A sunflower seed.
fn seed(x: &mut Px, px: f64, y: f64) {
    for j in -5..6 {
        let j = f64::from(j);
        let w = if j < 0.0 { (5.0 + j) * 0.62 } else { 3.2 - j * 0.35 };
        x.rect(px - w, y + j, 2.0 * w, 1.0, 0x3A3440);
        x.dot(px - w * 0.3, y + j, 0xF1E6D0);
    }
}
fn bulb(x: &mut Px, px: f64, y: f64, k: f64, c: C) {
    if k > 0.15 {
        x.glow(px, y + 3.0, r(8.0 + 7.0 * k) as i32, c, 0.75 * k.min(1.0));
    }
    x.rect(px - 2.0, y - 5.0, 4.0, 4.0, 0x8A93A8);
    x.oval(px, y + 2.0, 4.4, 5.0, blend(UNLIT, c, k));
    x.disc(px - 1.0, y, 1.8, blend(GREY, 0xFFFFFF, k));
}
/// The wheel on its stand, and the belt to the dynamo.
fn wheel(b: &mut Px, a: f64) {
    let (x, y) = HUB;
    b.line_by(x, y, x - 26.0, 188.0, GREY, 4.0);
    b.line_by(x, y, x + 26.0, 188.0, GREY, 4.0);
    b.line(x - 1.0, y, x - 27.0, 188.0, 0xA9B0C6);
    b.rect(x - 32.0, 186.0, 64.0, 3.0, GREY);
    b.ring_by(x, y, (RIM, RIM), 0xC8503E, 3.0);
    b.ring(x, y, RIM - 3.0, 0x8E3428);
    for i in 0..10 {
        let (s, c) = (a + i as f64 / 10.0 * TAU).sin_cos();
        b.line_by(x + c * (RIM - 2.0), y + s * (RIM - 2.0), x + c * (RIM - 7.0), y + s * (RIM - 7.0), 0xE8A090, 2.0);
    }
    for i in 0..3 {
        let (s, c) = (a * 0.5 + i as f64 / 3.0 * TAU).sin_cos();
        b.line(x, y, x + c * (RIM - 7.0), y + s * (RIM - 7.0), 0x6A3040);
    }
    b.disc(x, y, 4.0, YELLOW);
    b.line(x, y - 3.0, DYNAMO, 147.0, 0x23252D);
    b.line(x, y + 3.0, DYNAMO, 153.0, 0x23252D);
    for i in 0..3 {
        let (s, c) = (a + i as f64 / 3.0 * TAU).sin_cos();
        b.line_by(DYNAMO, 150.0, DYNAMO + 9.0 * c, 150.0 + 9.0 * s, 0x8A93A8, 2.0);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.15, 0.0), (0.7, 1.0), (6.95, 1.0), (7.5, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let (b, lit, a, now) = (&mut l.b, power(t).max(0.0), turned(t), cx.c);
    b.stamp(&shed(), 0.0, 0.0);
    wheel(b, a);
    // a string of bulbs; the rest gets darker and darker
    for i in 0..160 {
        b.dot(i as f64, 90.0 + 3.0 * ((i % 27) as f64 / 27.0 * PI).sin(), 0x15171F);
    }
    b.line(DYNAMO, 137.0, 152.0, 92.0, 0x15171F);
    b.rect_a(0.0, 44.0, 160.0, 146.0, 0x050818, (1.0 - lit) * 0.62);
    for (i, c) in [0xFFD94A, 0xFF9E5C, 0x6BE0B8, 0x94BEFF, 0xF7A6E0, 0xFFD94A].into_iter().enumerate() {
        let n = i as f64;
        bulb(b, 13.0 + n * 27.0, 97.0, lit * if t > 2.2 && t < 4.0 && (t * 7.0 + n * 2.0).sin() > 0.75 { 0.55 } else { 1.0 }, c);
    }
    // the hamster: in the wheel, then out for a snack
    let out = keys(t, &[(5.05, 0.0), (5.5, 1.0)]);
    let does = if t < 4.0 { Does::Runs } else if t < 5.55 { Does::Puffs } else { Does::Munches };
    let (x, y) = (mix(HUB.0 - 2.0, 109.0, out), mix(HUB.1 + RIM - 4.0, 187.0, out) - 26.0 * (PI * out).sin());
    hamster(b, x, y, a, now, does);
    if t > 4.62 {
        seed(b, x + 20.0, y - 9.0);
    }
    if t > 2.1 && t < 5.0 {
        for i in 0..3 {
            let u = (now * 1.3 + i as f64 / 3.0) % 1.0;
            b.rect(x + 4.0 - u * 12.0 - i as f64 * 3.0, y - 24.0 - 6.0 * (u * PI).sin(), 2.0, 3.0, 0x7FC8F8);
        }
    }
    if t > 6.0 && t < 6.8 {
        for i in (0..9).map(f64::from) {
            let ((s, c), u) = ((rnd(i) * TAU).sin_cos(), (t * 3.0 + rnd(i + 4.0)) % 1.0);
            b.line(DYNAMO + c * (12.0 + u * 6.0), 150.0 + s * (12.0 + u * 6.0), DYNAMO + c * (15.0 + u * 8.0), 150.0 + s * (15.0 + u * 8.0), 0xFFE98A);
        }
    }
    chat_only(b);
    b.thin(on);
}

// ---- who's there
/// A miner's helmet; its lamp is this bright.
fn helmet(x: &mut Px, c: C, lamp: C, rad: f64) {
    x.plate(80.0, 66.0, &[(-22.0, 0.0), (-20.0, -12.0), (-10.0, -18.0), (10.0, -18.0), (20.0, -12.0), (22.0, 0.0)], &tones(c));
    x.rect(57.0, 63.0, 46.0, 4.0, if c == YELLOW { 0xB8860B } else { tones(c)[1] });
    x.disc(80.0, 56.0, rad, GREY);
    x.disc(80.0, 56.0, if c == YELLOW { 4.0 } else { 3.6 }, lamp);
}
/// The seed on its rod: `k` of the way over to the hamster.
fn rod(x: &mut Px, t: f64, now: f64) {
    let k = keys(t, &[(3.1, 0.0), (3.9, 1.0)]);
    let (px, y) = (mix(66.0, 22.0, k), mix(70.0, 76.0, k));
    let (sway, down) = (3.0 * (now * 4.0).sin(), mix(20.0, 58.0, k));
    x.line_by(112.0, 104.0, px, y, 0x8A5A2C, 2.0);
    hand(x, 106.0, 101.0, SKIN);
    x.line(px, y, px + sway, y + down, 0xD9DEEA);
    if t < 4.62 {
        x.with(|x| {
            x.shift(px + sway, y + down + 5.0);
            x.scale(1.6, 1.6);
            seed(x, 0.0, 0.0);
        });
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let runs = keys(t, &[(5.72, 0.0), (5.85, 1.0), (6.7, 1.0), (6.95, 0.0)]);
    let (at, wheel) = (Spot { x: 344.0, y: 330.0, s: 0.54 }, Spot { x: 130.0, y: 424.0, s: 0.54 });
    let mut p = path(t, &[(0.35, cx.home), (1.15, at), (5.15, at), (5.75, wheel), (6.85, wheel), (8.15, cx.home)]);
    p.y -= 46.0 * bump(t, 5.15, 5.75) + runs * (turned(t) * 1.1).sin().abs() * 7.0;
    p.x += runs * 4.0 * (turned(t) * 0.9).sin();
    see(&mut e, p, 130.0, 450.0, 0.9 * keys(t, &[(1.2, 0.0), (1.5, 1.0), (5.0, 1.0), (5.2, 0.0)]));
    see(&mut e, p, 280.0, 270.0, keys(t, &[(2.3, 0.0), (2.5, 1.6), (2.9, 1.6), (3.1, 0.0)]));
    gasp(&mut e, bump(t, 4.0, 4.5));
    e.open *= 1.0 - 0.22 * runs;
    e.x += 7.0 * runs;
    e.blink(t, 1.9);
    e.blink(t, 4.85);
    blink_waiting(&mut e, t, cx, 4.845);
    e.joyful(t, 7.0, 8.0, 4.0);
    let (w, holds, now) = (dressed(t, 1.0, 6.9, 0), dressed(t, 2.95, 4.9, 0), cx.c);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| dark_face(x, &e, w, 0x0F1330)));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| helmet(x, YELLOW, 0xFFF6D8, 5.5));
        if holds > 0.0 {
            thinned(x, holds, |x| rod(x, t, now));
        }
    }));
    a
}
/// A lamp in the colour of its own eyes.
fn own_lamp(x: &mut Px, v: f64, c: C) {
    if v > 0.2 {
        x.glow(112.0, 88.0, 18, c, v * 0.8);
    }
    x.rect(109.0, 96.0, 7.0, 8.0, 0x8A93A8);
    x.oval(112.0, 88.0, 8.0, 9.0, blend(UNLIT, c, v));
    x.disc(110.0, 85.0, 3.0, blend(GREY, 0xFFFFFF, v));
    hand(x, 112.0, 106.0, SKIN);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    const ON: (f64, f64) = (0.7, 6.8);
    let (lit, now) = (cl(power(t)), cx.c);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let w = dressed(t, ON.0, ON.1, i);
        let (held, holds): (f64, Art) = match i {
            0 => {
                // (it turns a crank of its own)
                let (k, held) = trip(q, cx, i, t, &Place { x: 414.0, y: 484.0, s: 0.32, go: 0.85, back: 6.75 }, ON);
                let busy = keys(t, &[(2.4, 0.0), (2.8, 1.0), (4.6, 1.0), (5.0, 0.0)]);
                let (s, z) = (now * 15.0).sin_cos();
                q.e.y += 4.0 * s * busy;
                q.e.x += 3.0 * z * busy;
                q.e.open *= 1.0 - 0.35 * busy;
                peek(q, 140.0, 460.0, k * (1.0 - busy));
                q.e.joyful(t, 6.15, 7.0, 5.0);
                let a = if t > 2.4 && t < 4.9 { now * 15.0 } else { 0.0 };
                (held, Box::new(move |x| {
                    for s in [-1.0, 1.0] {
                        let (sin, cos) = (a + s * PI / 2.0).sin_cos();
                        x.line_by(80.0, 118.0, 80.0 + 9.0 * cos, 118.0 + 9.0 * sin, 0x8A93A8, 3.0);
                        hand(x, 80.0 + 9.0 * cos, 118.0 + 9.0 * sin, SKIN);
                    }
                    x.disc(80.0, 118.0, 4.0, c);
                }))
            }
            1 => {
                // (and this one cheers, with a pompom in each hand)
                let y = keys(t, &[(5.0, 484.0), (5.4, 420.0), (6.6, 420.0)]);
                let (k, held) = trip(q, cx, i, t, &Place { x: 350.0, y, s: 0.32, go: 1.05, back: 6.65 }, ON);
                peek(q, 130.0, 460.0, k * 0.8);
                if t < 5.2 {
                    q.e.y -= 5.0 * (now * if t < 4.0 { 8.0 } else { 3.0 }).sin().abs() * k;
                }
                q.e.joyful(t, 6.15, 7.0, 5.0);
                let u = if t < 4.0 { 8.0 * (t * 16.0).sin() } else { 0.0 };
                (held, Box::new(move |x| {
                    for s in [-1.0, 1.0] {
                        for i in 0..9 {
                            let n = i as f64;
                            x.disc(80.0 + s * 38.0 + (rnd(n) - 0.5) * 14.0, 92.0 + s * u + (rnd(n + 5.0) - 0.5) * 14.0, 3.6, if i % 2 == 1 { c } else { 0xFFFFFF });
                        }
                    }
                }))
            }
            _ => {
                peek(q, 130.0, 460.0, 0.4 * (1.0 - lit));
                q.e.joyful(t, 6.15, 7.0, 5.0);
                let v = lit * if t > 2.2 && t < 4.0 && (t * 7.0 + n * 2.0).sin() > 0.7 { 0.5 } else { 1.0 };
                (w, Box::new(move |x| own_lamp(x, v, OWN[i])))
            }
        };
        with_face(q, held);
        dress(q, w, held, i < 2, move |x| helmet(x, c, blend(UNLIT, 0xFFF1B8, lit), 5.0), holds);
    }
}
