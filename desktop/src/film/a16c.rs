//! Shut Up Shop: Quiet Hours begin. The sign is turned, and the shutter comes down over the chat, most of the way: the leader has to
//! jump on it. There's a knock: one late customer, who gets its cheese through a hatch. One of the others pulls at the shutter too,
//! one sweeps the pavement, and the rest turn signs of their own.

use super::a04::idle;
use super::a08b::{Job, OUTLINE, block, dressed, hand, mug_in, see, shape, shut, tune, worn_by};
use super::bits::*;
use super::t06::cut_at;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::PURE;
use std::rc::Rc;

const ASK: f64 = 5.1;
/// Where the shutter sticks, when it's jumped on, and when it goes up again.
const STUCK: f64 = 152.0;
const HITS: [f64; 3] = [2.35, 2.8, 3.25];
const UP: f64 = 7.0;
const RED: C = 0xD8434E;
const GREEN: C = 0x3F9A6C;
const CHEESE: [(f64, f64); 4] = [(-8.0, 3.0), (8.0, -4.0), (8.0, 4.0), (-8.0, 6.0)];

pub const SCENE: Scene = Scene {
    id: "A16C",
    name: "Shut Up Shop",
    when: When::Bedtime,
    len: |_| 9.1,
    wait: Some((4.6, 5.05)),
    read: 1.55,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(600.0, 900.0, 700.0, 60.0, 0.1, Square), (1000.0, 700.0, 250.0, 520.0, 0.16, Hiss), (1500.0, 300.0, 90.0, 160.0, 0.24, Square)];
        for (i, a) in HITS.iter().enumerate() {
            l.extend([(a * 1000.0, 170.0, 60.0, 160.0 + i as f64 * 60.0, 0.26, Sine), (a * 1000.0, 1300.0, 400.0, 120.0, 0.14, Hiss)]);
        }
        l.extend([3900.0, 4050.0].map(|a| (a, 900.0, 880.0, 40.0, 0.09, Square)));
        l.extend(pop(ASK));
        l.push((5650.0, 700.0, 500.0, 90.0, 0.1, Square));
        l.extend(tune(6.15, &[784.0, 988.0], 0.09, 120.0, Square));
        l.extend([(6750.0, 500.0, 700.0, 90.0, 0.08, Square), (UP * 1000.0, 250.0, 800.0, 650.0, 0.15, Hiss)]);
        l.extend(bing_at(7.7, 659.0));
        l
    },
    sample: || Said::new("QUIET HOURS", "Shut until 07:00", &["Good Night", "Stay Open"], false),
    shake: |t| HITS.iter().enumerate().filter(|(_, a)| t > **a + 0.05).map(|(i, a)| (2.0 + i as f64) * (-(t - a - 0.05) * 10.0).exp()).sum(),
    paint,
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = shut(t, 1.2, 1.55, ASK);
        // (it hangs from the awning)
        g.with(|g| {
            g.alpha(k);
            for x in [70.0, 378.0] {
                g.line(&[(x, 124.0), (x, 146.0)], 0xC9CFE0, 2.0);
            }
        });
        g.notice(14.0, 144.0, 420.0, k, cx.press(t, ASK, ASK + 0.3));
    }),
    ..USUAL
};

/// How far down the shutter is.
fn down(t: f64) -> f64 {
    if t > UP {
        return mix(178.0, 44.0, ease((t - UP) / 0.75));
    }
    let y = keys(t, &[(1.0, 44.0), (1.5, STUCK - 8.0), (1.62, STUCK - 14.0)]);
    (y + HITS.iter().zip([8.0, 9.0, 23.0]).map(|(a, d)| d * ease((t - a) / 0.09)).sum::<f64>()).min(178.0)
}

// ---------------------------------------------------------------------------------------- the shop ---

fn front() -> Rc<Pic> {
    pic("A16Cfront", 160, 150, (0.0, 0.0), |x| {
        for j in (0..150).map(f64::from) {
            x.rect(0.0, j, 160.0, 1.0, blend(0x3A2A2A, 0x6E4A32, j / 150.0));
        }
        for i in 0..160 {
            for j in 0..136 {
                if (bay(i, j) + 0.5) / 16.0 < 0.5 * (1.0 - ((i - 80) as f64 / 95.0).hypot((j - 50) as f64 / 95.0)) {
                    x.dot(i as f64, j as f64, 0x8A6238);
                }
            }
        }
        x.rect(0.0, 134.0, 160.0, 16.0, 0x5E6680);
        for i in (0..160).step_by(20) {
            x.rect(i as f64, 136.0, 1.0, 14.0, 0x3E4560);
        }
        x.rect(0.0, 134.0, 160.0, 2.0, 0xA3ABC2);
    })
}
fn shutter() -> Rc<Pic> {
    pic("A16Cshutter", 160, 150, (0.0, 0.0), |x| {
        for j in (0..150).step_by(8).map(f64::from) {
            x.rect(0.0, j, 160.0, 8.0, 0x4E8A8E);
            x.rect(0.0, j, 160.0, 1.0, 0x8FC6C4);
            x.rect(0.0, j + 1.0, 160.0, 2.0, 0x66A2A4);
            x.rect(0.0, j + 6.0, 160.0, 2.0, 0x2A5258);
            for i in (4..160).step_by(19).map(f64::from) {
                x.dot(i + rnd(i + j) * 4.0, j + 4.0, 0x3A6E74);
            }
        }
        x.rect(0.0, 142.0, 160.0, 8.0, 0xC9962E);
        x.rect(0.0, 142.0, 160.0, 1.0, 0xFFF1B8);
        x.rect(0.0, 148.0, 160.0, 2.0, 0x7A560E);
    })
}
/// The late customer, with its basket or its cheese.
fn mouse(x: &mut Px, px: f64, y: f64, c: f64, served: bool) {
    const FUR: C = 0xA898AC;
    x.oval(px, y - 7.0, 6.0, 7.0, 0x7A6A7E);
    x.oval(px - 0.5, y - 7.5, 5.0, 6.0, FUR);
    for s in [-5.0, 5.0] {
        x.disc(px + s, y - 19.0, 4.0, 0x7A6A7E);
        x.disc(px + s, y - 19.0, 2.6, 0xF2A0B0);
    }
    x.disc(px, y - 15.0, 5.0, FUR);
    let b = if (c * 2.3).sin() > 0.95 { 1.0 } else { 3.0 };
    x.rect(px - 3.0, y - 17.0, 2.0, b, 0x1A1016);
    x.rect(px + 2.0, y - 17.0, 2.0, b, 0x1A1016);
    x.dot(px, y - 13.0, 0xF27A90);
    x.line(px - 6.0, y - 3.0, px - 13.0, y - 5.0 + 2.0 * (c * 4.0).sin(), 0xF2A0B0);
    if served {
        shape(x, px, y - 10.0, &CHEESE, 0xF5C53A);
        x.disc(px + 3.0, y - 7.0, 1.4, 0xC9921A);
        x.rect(px - 3.0, y - 6.0, 2.0, 1.0, 0xC9921A);
    } else {
        block(x, px + 5.0, y - 7.0, 8.0, 6.0, 0xA8713A);
        x.ring_by(px + 9.0, y - 8.0, (3.6, 3.0), 0x7A4E28, 1.0);
    }
}
/// OPEN or SHUT on a board that turns: `f` from 1 (open) to -1.
fn sign(x: &mut Px, px: f64, y: f64, (half, tall): (f64, f64), f: f64) {
    let w = (half * f.abs()).max(1.0);
    block(x, px - w, y, 2.0 * w, tall, if f > 0.0 { GREEN } else { RED });
    if f.abs() > 0.6 {
        x.words(if f > 0.0 { "OPEN" } else { "SHUT" }, px, y + if tall > 14.0 { 3.0 } else { 2.0 }, 2.0, PURE, None, flat);
    }
}
fn awning(x: &mut Px, dy: f64) {
    for i in 0..160 {
        let (a, u) = (i as f64, (i % 11) as f64 - 5.0);
        let c = if i / 11 % 2 == 1 { 0xF5EFDC } else { RED };
        let h = 7.0 + (30.0 - u * u).max(0.0).sqrt() * 0.75;
        x.rect(a, 38.0 + dy, 1.0, h, c);
        x.rect(a, 38.0 + dy + h, 1.0, 1.0, dark(c, 0.4));
        if i % 11 == 0 {
            x.rect(a, 38.0 + dy, 1.0, h - 3.0, dark(c, 0.25));
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.15, 0.0), (0.7, 1.0), (7.75, 1.0), (8.3, 0.0)]);
    if on <= 0.0 {
        return;
    }
    l.b.stamp(&front(), 0.0, 42.0);
    let (m, y) = (&mut l.m, down(t));
    if y > 45.0 {
        m.with(|m| {
            m.only(0.0, 44.0, 160.0, y - 44.0);
            // (between two rows it's a little of both, so that the slats slide)
            m.stamp(&shutter(), 0.0, y.floor() - 150.0);
            m.alpha(y.fract());
            m.stamp(&shutter(), 0.0, y.floor() - 149.0);
        });
        for q in [70.0, 84.0] {
            m.rect(q, y - 6.0, 3.0, 5.0, 0x5A3E08);
        }
        m.rect(68.0, y - 3.0, 22.0, 3.0, 0xFFE291);
        m.rect(68.0, y, 22.0, 1.0, 0x7A560E);
    }
    // the hatch in it, and the night outside
    let h = keys(t, &[(5.6, 0.0), (5.8, 1.0), (6.7, 1.0), (6.9, 0.0)]);
    if h > 0.0 {
        block(m, 50.0, 126.0, 62.0, 2.0 + 24.0 * h, 0x1A2A30);
        m.rect(51.0, 127.0, 60.0, 22.0 * h, 0xF0B45E);
        m.glow(81.0, 140.0, 26, 0xFFE0A0, 0.4 * h);
        block(m, 48.0, 126.0 + 24.0 * h, 66.0, 4.0, 0xC9962E);
    }
    let night = keys(t, &[(ASK + 0.3, 0.0), (ASK + 0.8, 1.0), (UP - 0.1, 1.0), (UP + 0.4, 0.0)]);
    if night > 0.0 {
        m.rect_a(0.0, 44.0, 160.0, 145.0, 0x0A0E28, 0.46 * night);
        if h > 0.0 {
            m.rect(51.0, 127.0, 60.0, 22.0 * h, 0xD99A48);
        }
    }
    customer(t, cx.c, m);
    for a in HITS {
        m.burst(t, a + 0.05, (79.0, y), 14, 50.0, &[0xFFE291, PURE, 0x8FC6C4], 0.45, 60.0, a * 7.0);
    }
    awning(m, keys(t, &[(0.2, -16.0), (0.75, 0.0), (7.4, 0.0), (7.95, -16.0)]));
    if t < 1.65 && t > 0.3 {
        turned(t, m);
    }
    l.b.clear(0.0, 0.0, 160.0, 44.0);
    l.b.clear(0.0, 189.0, 160.0, 30.0);
    l.m.clear(0.0, 0.0, 160.0, 44.0);
    l.m.clear(0.0, 189.0, 160.0, 26.0);
    l.b.thin(on);
    l.m.thin(on);
}
fn customer(t: f64, c: f64, m: &mut Px) {
    if t > 3.2 && t < 7.5 {
        let x = keys(t, &[(3.2, -20.0), (3.85, 26.0), (6.75, 26.0), (7.5, -20.0)]);
        let hop = if !(3.85..=6.75).contains(&t) { 2.0 * (c * 16.0).sin().abs() } else { 0.0 };
        mouse(m, x, 187.0 - hop, c, t > 6.42);
    }
    if t > 3.88 && t < 4.25 {
        m.words("KNOCK KNOCK", 27.0, 158.0, 1.0, 0xFFF1B8, Some(OUTLINE), flat);
    }
    if t > 5.95 && t <= 6.45 {
        let u = (t - 5.95) / 0.47;
        shape(m, mix(66.0, 28.0, u), mix(146.0, 178.0, u) - 14.0 * (u * 3.1).sin(), &CHEESE, 0xF5C53A);
    }
}
/// The shop's own sign on its string: turned over, it swings, and is taken away.
fn turned(t: f64, m: &mut Px) {
    let f = keys(t, &[(0.85, 1.0), (1.08, -1.0)]);
    let swing = if t > 0.95 { 2.5 * (-(t - 0.95) * 2.0).exp() * ((t - 0.95) * 12.0).sin() } else { 0.0 };
    let x = 128.0 + keys(t, &[(1.3, 0.0), (1.65, 48.0)]) + swing;
    m.line(x - 8.0, 150.0, x, 142.0, 0xD9CDB8);
    m.line(x + 8.0, 150.0, x, 142.0, 0xD9CDB8);
    sign(m, x, 150.0, (22.0, 16.0), f);
    if t < 1.3 {
        hand(m, x - (22.0 * f.abs()).max(1.0) - 1.0, 158.0);
    }
}

// --------------------------------------------------------------------------------------- everybody ---

fn apron(x: &mut Px, c: C) {
    shape(x, 80.0, 95.0, &[(-9.0, 0.0), (9.0, 0.0), (12.0, 10.0), (22.0, 14.0), (24.0, 48.0), (-24.0, 48.0), (-22.0, 14.0), (-12.0, 10.0)], c);
    x.rect(68.0, 112.0, 24.0, 10.0, dark(c, 0.25));
    x.rect(68.0, 112.0, 24.0, 1.0, light(c, 0.4));
    x.line(72.0, 95.0, 66.0, 84.0, light(c, 0.3));
    x.line(88.0, 95.0, 94.0, 84.0, light(c, 0.3));
}
fn paper_cap(x: &mut Px, c: C) {
    shape(x, 80.0, 67.0, &[(-19.0, 0.0), (-15.0, -13.0), (-8.0, -17.0), (8.0, -17.0), (15.0, -13.0), (19.0, 0.0)], 0xF5EFDC);
    shape(x, 80.0, 67.0, &[(-21.0, 0.0), (-19.0, -7.0), (19.0, -7.0), (21.0, 0.0)], c);
}
/// To the sign, then to the shutter, which it hangs on and jumps on; then to the hatch in it, and home.
fn place(t: f64, cx: &Cx) -> Spot {
    if t <= 1.6 {
        let (a, b) = (Spot { x: 262.0, y: 440.0, s: 0.5 }, Spot { x: 222.0, y: 300.0, s: 0.56 });
        return super::a09::path(t, &[(0.15, cx.home), (0.85, a), (1.08, a), (1.6, b)]);
    }
    let bar = |up: f64| STUCK * CP - up;
    let y = keys(t, &[(1.6, 300.0), (2.0, bar(88.0)), (HITS[0], bar(88.0)), (HITS[0] + 0.1, bar(68.0)), (HITS[1], bar(68.0)), (HITS[1] + 0.1, bar(44.0)), (HITS[2], bar(44.0)), (HITS[2] + 0.12, 436.0)]);
    let jump: f64 = HITS.iter().map(|a| 46.0 * hill(t, a - 0.4, *a)).sum();
    let q = keys(t, &[(5.2, 0.0), (5.75, 1.0)]);
    let h = keys(t, &[(6.95, 0.0), (8.3, 1.0)]);
    let to = |v: f64, home: f64| mix(v, home, h);
    Spot { x: to(mix(222.0, 227.0, q), cx.home.x), y: to(mix(y - jump, 388.0, q), cx.home.y), s: to(mix(0.56, 0.46, q), cx.home.s) }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let p = place(t, cx);
    for a in HITS {
        let k = bump(t, a, a + 0.22);
        e.y += 9.0 * k;
        e.open *= 1.0 - 0.5 * k;
    }
    e.lid = 0.26 * keys(t, &[(1.7, 0.0), (1.9, 1.0), (3.2, 1.0), (3.4, 0.0)]);
    e.joyful(t, 3.42, 3.75, 3.0);
    let hears = keys(t, &[(3.85, 0.0), (4.0, 1.0), (4.4, 1.0), (4.6, 0.0)]);
    e.x -= 14.0 * hears;
    e.y += 8.0 * hears;
    e.blink(cx.c, 4.75);
    idle(&mut e, t, cx, 5.05, 1.4);
    see(&mut e, p, (80.0, 480.0), keys(t, &[(5.85, 0.0), (6.0, 1.0), (6.55, 1.0), (6.7, 0.0)]));
    e.joyful(t, 6.45, 6.85, 3.0);
    e.joyful(t, 7.4, 8.4, 5.0);
    let w = worn_by(t, 0.75, 7.0, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        don_from(x, &EYES, worn_by(t, 1.55, 5.1, 0), 20.0, |x| apron(x, RED));
        if t > 3.3 {
            cut_at(x, p, FOOT);
        }
        mug_in(x, &e, worn_by(t, 1.6, 6.9, 0), 0x17262C);
    }));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| paper_cap(x, RED));
        if t > 1.7 && t < 5.2 {
            hand(x, 60.0, 110.0);
            hand(x, 100.0, 110.0);
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let jolts = |long: f64, from: f64| HITS.iter().map(|a| bump(t, a - from, a + long)).sum::<f64>();
        let (job, prop): (_, Art) = match i {
            0 => {
                let j = Job { x: 110.0, y: if t < 1.0 { 430.0 } else { down(t) * CP - 34.0 }, s: 0.34, from: 1.3, back: 2.95, right: false };
                let k = j.go(q, cx, i, t);
                q.y += if t < 3.3 { k * 5.0 * (t * 14.0).sin() } else { 0.0 };
                q.e.open *= 1.0 - 0.3 * jolts(0.25, 0.05);
                q.e.joyful(t, 6.3, 7.0, 5.0);
                (Some(j), Box::new(|x: &mut Px| {
                    hand(x, 68.0, 106.0);
                    hand(x, 92.0, 106.0);
                }))
            }
            1 => {
                // sweeping, till it's time to put the light out
                let sweeps = keys(t, &[(ASK, 1.0), (ASK + 0.2, 0.0)]);
                let j = Job { x: 392.0 + 12.0 * (clock * 2.4).sin() * sweeps, y: 490.0, s: 0.34, from: 0.75, back: 6.9, right: true };
                let k = j.go(q, cx, i, t);
                q.e.x -= 5.0 * k;
                q.e.y += 4.0 * k * (1.0 - q.e.joy);
                let at = Spot { x: q.x, y: q.y, s: q.s };
                see(&mut q.e, at, (80.0, 490.0), 0.8 * k * keys(t, &[(3.8, 0.0), (4.0, 1.0), (6.6, 1.0), (6.8, 0.0)]));
                q.e.joyful(t, 6.45, 7.0, 5.0);
                let s = 8.0 * (clock * 4.8).sin() * sweeps;
                (Some(j), Box::new(move |x: &mut Px| {
                    x.line_by(60.0, 82.0, 50.0 + s, 114.0, 0x8A5A30, 2.0);
                    shape(x, 50.0 + s, 112.0, &[(-7.0, 0.0), (7.0, 0.0), (10.0, 12.0), (-10.0, 12.0)], 0xE3B95C);
                    hand(x, 58.0, 92.0);
                }))
            }
            _ => {
                q.e.open *= 1.0 - 0.4 * jolts(0.25, 0.0);
                q.e.joyful(t, 6.45, 7.0, 5.0);
                let late = 0.1 * i as f64;
                let f = keys(t, &[(0.9 + late, 1.0), (1.15 + late, -1.0)]);
                (None, Box::new(move |x: &mut Px| sign(x, 80.0, 95.0, (18.0, 13.0), f)))
            }
        };
        dressed(q, t, i, (0.65, 7.0), job, false, move |x| paper_cap(x, c), prop);
    }
}
