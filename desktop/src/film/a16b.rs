//! The Lamplighter: Quiet Hours begin. There's a street lamp for every message, and down the ladder they're put out, one puff each.
//! The last one isn't sleepy, and needs another. In the morning they all light up again. One of the others holds the ladder, one is
//! after the moth, and the rest have candles of their own.

use super::a04::{card_tall, idle};
use super::a08b::{Job, block, chat_only, dressed, gasp, hand, shape, shut, worn_by};
use super::a09::path;
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use std::rc::Rc;

/// How far down each lamp is, and when it's put out. The last one lights up again, and is put out for good.
const LAMPS: [f64; 4] = [57.0, 82.0, 109.0, 134.0];
const OFF: [f64; 4] = [1.75, 2.4, 3.05, 3.7];
const AGAIN: f64 = 4.05;
const GOOD: f64 = 4.55;
const ASK: f64 = 5.5;
const DAWN: f64 = 6.95;
/// How far across they hang.
const POST: f64 = 147.0;
const SMOKE: [C; 2] = [0x8A90B4, 0x5E6690];

pub const SCENE: Scene = Scene {
    id: "A16B",
    name: "The Lamplighter",
    when: When::Bedtime,
    len: |_| 9.2,
    wait: Some((4.9, 5.45)),
    read: 1.1,
    sounds: |_| {
        let mut l = bing_at(1.0, 523.0);
        for a in OFF {
            l.extend([(a * 1000.0 - 130.0, 1400.0, 500.0, 190.0, 0.1, Hiss), (a * 1000.0, 500.0, 300.0, 130.0, 0.06, Sine)]);
        }
        l.extend([(AGAIN * 1000.0, 600.0, 1200.0, 90.0, 0.1, Sine), (GOOD * 1000.0 - 160.0, 1500.0, 400.0, 330.0, 0.15, Hiss)]);
        l.extend(pop(ASK));
        l.extend([523.0, 659.0, 784.0, 1047.0].iter().enumerate().map(|(i, f)| (DAWN * 1000.0 + i as f64 * 140.0, *f, *f, 240.0, 0.09, Sine)));
        l
    },
    sample: || Said::new("QUIET HOURS", "Quiet until 07:00", &["Good Night", "Not Yet"], false),
    paint,
    // (each is as bright as its lamp)
    words: |t, _, g| {
        let on = keys(t, &[(0.25, 0.0), (0.8, 1.0), (7.7, 1.0), (8.2, 0.0)]);
        g.all_by(|i| (mix(1.0, mix(0.16, 1.0, lit(i, t)), on), 0.0, 0.0));
    },
    actor,
    team: Some(team),
    // (it stands on the floor, however tall it is)
    top: Some(|t, cx, g| {
        let w = (g.buttons_wide(&cx.said.btn) + 32.0).clamp(316.0, 424.0);
        g.notice(12.0, 528.0 - card_tall(cx, w), w, shut(t, 0.75, 1.1, ASK), cx.press(t, ASK, ASK + 0.3));
    }),
    ..USUAL
};

/// How bright lamp `i` is.
fn lit(i: usize, t: f64) -> f64 {
    let dawn = DAWN + i as f64 * 0.14;
    if t > dawn {
        return cl((t - dawn) * 5.0);
    }
    if t < OFF[i] {
        return 1.0;
    }
    if i == 3 && t > AGAIN && t < GOOD {
        return 0.75 + 0.25 * (t * 40.0).sin();
    }
    cl(1.0 - (t - if i == 3 && t >= GOOD { GOOD } else { OFF[i] }) * 8.0)
}

// -------------------------------------------------------------------------------------- the street ---

fn wall() -> Rc<Pic> {
    pic("A16Bwall", 160, 150, (0.0, 0.0), |x| {
        for j in (0..150).step_by(6) {
            for i in (0..172).step_by(12) {
                let c = if rnd((i * 3 + j) as f64) > 0.72 { 0x2E3660 } else if rnd((i + j * 7) as f64) > 0.8 { 0x222848 } else { 0x282F54 };
                x.rect((i - j / 6 % 2 * 6) as f64, j as f64, 11.0, 5.0, c);
            }
        }
        for j in (5..150).step_by(6) {
            x.rect(0.0, j as f64, 160.0, 1.0, 0x1B2040);
        }
        block(x, 154.0, 0.0, 6.0, 150.0, 0x3A4270);
    })
}
fn lamp(x: &mut Px, y: f64, k: f64, c: f64) {
    const IRON: C = 0x15182E;
    x.line_by(159.0, y - 10.0, POST, y - 12.0, IRON, 2.0);
    x.line(159.0, y - 4.0, POST + 4.0, y - 11.0, IRON);
    x.rect(POST - 1.0, y - 12.0, 2.0, 3.0, IRON);
    shape(x, POST, y - 9.0, &[(-6.0, 3.0), (0.0, -2.0), (6.0, 3.0)], 0x2A2F4E);
    shape(x, POST, y - 6.0, &[(-5.0, 0.0), (5.0, 0.0), (4.0, 12.0), (-4.0, 12.0)], if k > 0.05 { blend(0x3A4270, 0xFFD36A, k) } else { 0x3A4270 });
    x.rect(POST - 5.0, y + 6.0, 10.0, 2.0, IRON);
    x.rect(POST - 1.0, y - 6.0, 1.0, 12.0, 0x2A2F4E);
    if k > 0.05 {
        x.oval(POST, y + 1.0, 2.4, 3.6, 0xFF9A3A);
        x.oval(POST, y + 2.0, 1.4, 2.4 + 0.4 * (c * 14.0 + y).sin(), 0xFFF6C8);
    }
}
/// The light a lamp throws on the wall behind its message.
fn beam(x: &mut Px, y: f64, k: f64) {
    for j in -13..14 {
        for q in 0..150 {
            let v = k * (1.0 - (150 - q) as f64 / 165.0) * (1.0 - (j as f64 / 14.0).powi(2)) * 0.62;
            if (bay(q, y as i32 + j) + 0.5) / 16.0 < v {
                x.dot(q as f64, y + j as f64, if q > 105 { 0xB98A4A } else { 0x6E5A58 });
            }
        }
    }
}
/// It loses its lamp each time, and in the end goes home too.
fn moth(x: &mut Px, t: f64, c: f64) {
    let y = keys(t, &[(1.0, LAMPS[0]), (OFF[0] + 0.2, LAMPS[0]), (OFF[0] + 0.6, LAMPS[1]), (OFF[1] + 0.2, LAMPS[1]), (OFF[1] + 0.6, LAMPS[2]), (OFF[2] + 0.2, LAMPS[2]), (OFF[2] + 0.6, LAMPS[3]), (ASK, LAMPS[3]), (ASK + 1.0, 206.0)]);
    if t <= 1.0 || y >= 190.0 {
        return;
    }
    let (px, y) = (POST - 10.0 + 5.0 * (c * 7.0).cos(), y + 5.0 * (c * 9.0).sin());
    for s in [-2.4, 2.4] {
        x.oval(px + s, y, if (c * 50.0).sin() > 0.0 { 2.4 } else { 1.0 }, 2.0, 0xD9CDE8);
    }
    x.rect(px, y - 2.0, 1.0, 4.0, 0x6A5A7E);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.2, 0.0), (0.85, 1.0), (7.75, 1.0), (8.3, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let b = &mut l.b;
    b.stamp(&wall(), 0.0, 42.0);
    for (i, y) in LAMPS.into_iter().enumerate() {
        let k = lit(i, t);
        beam(b, y, k);
        lamp(b, y, k, cx.c);
    }
    let dark = (0..4).map(|i| 1.0 - lit(i, t)).sum::<f64>() / 4.0;
    b.rect_a(0.0, 44.0, 160.0, 145.0, 0x070A20, 0.42 * dark);
    for q in [125.0, 138.0] {
        b.rect(q, 44.0, 2.0, 146.0, 0x7A5230);
        b.rect(q, 44.0, 1.0, 146.0, 0xB98350);
    }
    for y in (50..189).step_by(8).map(f64::from) {
        b.rect(126.0, y, 13.0, 2.0, 0x9A6A3E);
        b.rect(126.0, y, 13.0, 1.0, 0xC9945E);
    }
    // (the last smoke goes on up while it waits)
    for (i, a) in OFF.into_iter().chain([GOOD]).enumerate() {
        l.m.steam(cx.c, a, (POST, LAMPS[i.min(3)] - 6.0), (-6.0, -15.0), 0.9, 7, SMOKE, i as f64);
    }
    moth(&mut l.m, t, cx.c);
    for x in [&mut l.b, &mut l.m] {
        chat_only(x);
        x.thin(on);
    }
}

// --------------------------------------------------------------------------------------- everybody ---

fn flat_cap(x: &mut Px, c: C) {
    shape(x, 80.0, 66.0, &[(-18.0, 0.0), (-20.0, -8.0), (-10.0, -15.0), (8.0, -16.0), (20.0, -9.0), (21.0, 0.0)], c);
    for i in (-16..18).step_by(6).map(f64::from) {
        for j in [53.0, 58.0, 63.0] {
            if x.get(80.0 + i, j).is_some() {
                x.rect(80.0 + i, j, 1.0, 4.0, light(c, 0.3));
            }
        }
    }
    shape(x, 76.0, 65.0, &[(-20.0, 0.0), (16.0, 0.0), (12.0, 4.0), (-24.0, 4.0)], dark(c, 0.35));
}
/// Down the ladder, a lamp at a time; then a nap on it till it's light.
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let at = |i: usize, down: f64| Spot { x: 358.0, y: LAMPS[i] * CP + 4.0 + down, s: 0.42 };
    let p = path(t, &[
        (0.3, cx.home), (1.35, at(0, 0.0)), (OFF[0] + 0.08, at(0, 0.0)), (OFF[1] - 0.22, at(1, 0.0)), (OFF[1] + 0.08, at(1, 0.0)), (OFF[2] - 0.22, at(2, 0.0)), (OFF[2] + 0.08, at(2, 0.0)), (OFF[3] - 0.22, at(3, 0.0)), (OFF[3] + 0.05, at(3, 0.0)),
        (OFF[3] + 0.4, at(3, 16.0)), (AGAIN + 0.12, at(3, 16.0)), (AGAIN + 0.32, at(3, 0.0)), (7.35, at(3, 0.0)), (8.45, cx.home),
    ]);
    let puff: f64 = OFF.iter().chain([&GOOD]).map(|a| bump(t, a - 0.2, a + 0.2)).sum();
    e.x += 9.0 * puff + 7.0 * keys(t, &[(1.3, 0.0), (1.5, 1.0), (3.7, 1.0), (3.8, 0.0)]);
    e.h *= 1.0 - 0.35 * puff;
    gasp(&mut e, keys(t, &[(AGAIN, 0.0), (AGAIN + 0.12, 1.0), (AGAIN + 0.25, 1.0), (AGAIN + 0.35, 0.0)]));
    e.lid = 0.3 * keys(t, &[(AGAIN + 0.25, 0.0), (AGAIN + 0.4, 1.0), (GOOD + 0.2, 1.0), (GOOD + 0.4, 0.0)]) + 0.3 * ease((cx.c - 4.9) / 0.2) * keys(t, &[(ASK + 0.3, 1.0), (ASK + 0.6, 0.0)]);
    idle(&mut e, t, cx, 5.45, 1.4);
    let naps = keys(t, &[(ASK + 0.45, 0.0), (ASK + 0.85, 1.0), (DAWN, 1.0), (DAWN + 0.3, 0.0)]);
    e.open *= 1.0 - 0.94 * naps;
    e.joyful(t, 7.3, 8.3, 5.0);
    let (w, c) = (worn_by(t, 1.0, 7.3, 0), cx.c);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| flat_cap(x, 0x5A6A8A));
        if w > 0.5 {
            // a scarf, and the snuffer on its stick
            shape(x, 80.0, 95.0, &[(-20.0, -4.0), (20.0, -4.0), (16.0, 4.0), (-16.0, 4.0)], 0xD8434E);
            shape(x, 64.0, 97.0, &[(-4.0, 0.0), (4.0, 0.0), (5.0, 17.0), (-3.0, 17.0)], 0xB8324A);
            if t < ASK {
                x.line_by(96.0, 110.0, 108.0, 86.0 - 4.0 * puff, 0x8A5A30, 2.0);
                shape(x, 109.0, 80.0 - 4.0 * puff, &[(-3.0, 6.0), (0.0, -3.0), (4.0, 6.0)], 0xE9B63A);
                hand(x, 97.0, 107.0);
            }
        }
        if naps > 0.7 {
            for i in 0..3 {
                let u = (c * 0.55 + i as f64 / 3.0) % 1.0;
                x.words("Z", 58.0 - u * 16.0 + 3.0 * (u * 7.0).sin(), 46.0 - u * 24.0, if i % 2 == 1 { 1.0 } else { 2.0 }, 0xC9D0F5, None, flat);
            }
        }
    }));
    a
}
fn net(x: &mut Px, c: f64) {
    let a = 0.5 * (c * 6.0).sin();
    let (px, y) = (52.0 + 10.0 * a, 58.0 - 4.0 * a);
    x.line_by(64.0, 98.0, px + 4.0, y + 8.0, 0x8A5A30, 2.0);
    x.ring_by(px, y, (8.0, 5.0), 0xD9DEEA, 2.0);
    for i in (-6i32..7).step_by(2) {
        for j in (0..9 - i.abs()).step_by(2) {
            x.dot(px + i as f64 + (j % 4) as f64 / 2.0, y + 3.0 + j as f64, 0xD9DEEA);
        }
    }
    hand(x, 64.0, 98.0);
}
/// A candle, till it's blown out at `out`.
fn candle(x: &mut Px, t: f64, clock: f64, out: f64, seed: f64) {
    x.rect(102.0, 100.0, 12.0, 3.0, 0xC9962E);
    x.rect(106.0, 90.0, 4.0, 10.0, 0xF5EFDC);
    if t > out && t < DAWN {
        x.steam(clock, out, (108.0, 86.0), (3.0, -16.0), 1.0, 6, SMOKE, seed);
    } else {
        x.oval(108.0, 86.0, 2.0, 4.0, 0xFF9A3A);
        x.oval(108.0, 87.0, 1.0, 2.0, 0xFFF6C8);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    let wakes = |late: f64| keys(t, &[(DAWN, 1.0), (DAWN + late, 0.0)]);
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let (job, prop): (_, Art) = match i {
            0 => {
                let j = Job { x: 386.0, y: 492.0, s: 0.32, from: 0.7, back: 7.15, right: false };
                let k = j.go(q, cx, i, t);
                q.e.y -= 9.0 * k * (1.0 - q.e.joy);
                q.e.x -= 4.0 * k;
                // (it's asleep before anybody)
                q.e.open *= 1.0 - 0.9 * ease((clock - GOOD - 0.3) / 0.5) * wakes(0.2);
                (Some(j), Box::new(|x: &mut Px| {
                    hand(x, 56.0, 86.0);
                    hand(x, 56.0, 98.0);
                }))
            }
            1 => {
                let j = Job { x: 366.0, y: keys(t, &[(2.6, 156.0), (3.2, 226.0), (3.9, 226.0), (4.6, 300.0), (5.4, 300.0)]), s: 0.32, from: 2.0, back: 7.05, right: false };
                let k = j.go(q, cx, i, t);
                q.e.y += k * 7.0 * (1.0 - q.e.joy);
                q.e.x += k * 5.0 * (clock * 5.0).sin();
                q.e.open *= 1.0 - 0.9 * keys(t, &[(GOOD + 1.0, 0.0), (GOOD + 1.5, 1.0), (DAWN, 1.0), (DAWN + 0.2, 0.0)]) * k;
                (Some(j), Box::new(move |x: &mut Px| net(x, clock)))
            }
            _ => {
                let out = OFF[(i - 1).min(3)];
                let s = keys(t, &[(out + 0.2, 0.0), (out + 0.8, 1.0), (DAWN, 1.0), (DAWN + 0.25, 0.0)]);
                q.e.open *= 1.0 - 0.92 * s;
                q.e.y += 3.0 * s;
                (None, Box::new(move |x: &mut Px| candle(x, t, clock, out, i as f64)))
            }
        };
        q.e.joyful(t, 7.15, 7.9, 4.0);
        dressed(q, t, i, (0.8, 7.1), job, false, move |x| flat_cap(x, c), prop);
    }
}
