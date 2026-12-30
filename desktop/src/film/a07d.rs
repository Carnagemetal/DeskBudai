//! Pass The Parcel: round it goes, a layer comes off every time, and each layer says it isn't there yet. In the very middle is a
//! tiny cake with a candle, which grows up at once. On its own, the leader plays it by itself.

use super::a04::idle;
use super::a07c::{Trip, awake, dress, lower, scenery, see, trim};
use super::a09::{path, slab, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::{Al, GOLD};
use crate::grp::update::theme::gear::gem;
use std::rc::Rc;

const PRESS: f64 = 5.35;
const STAY: (f64, f64) = (5.15, 5.2);
/// When each layer comes off, and when the last one opens.
const RIP: [f64; 5] = [1.35, 2.0, 2.65, 3.3, 3.95];
const OPEN: f64 = 4.4;
const BLOW: f64 = 6.05;
const SIZE: [f64; 6] = [50.0, 40.0, 31.0, 22.0, 14.0, 8.0];
const SAYS: [&str; 5] = ["NOPE", "NOT YET", "NEARLY", "SO CLOSE", "OH!"];
/// Each layer's paper and what's on it.
const PAPERS: [(C, C); 6] = [(0xE8405A, 0xFFD98A), (0x2FA89A, 0xF6F6F8), (0x6C4AD8, 0xFFC740), (0xE58E2A, 0xFFF1B8), (0x3E8FE0, 0xF6F6F8), (0xF6F6F8, 0xE8405A)];
const SEATS: [(f64, f64); 3] = [(58.0, 350.0), (152.0, 412.0), (252.0, 420.0)];
const LEAD: (f64, f64) = (374.0, 392.0);
/// Whose turn each layer is, with none, one, two or more of the others (`ME`: the leader).
const ME: usize = 9;
const TURNS: [[usize; 6]; 4] = [[ME; 6], [0, ME, 0, ME, 0, ME], [0, 1, ME, 0, 1, ME], [0, 1, 2, ME, 1, ME]];

pub const SCENE: Scene = Scene {
    id: "A7D",
    name: "Pass The Parcel",
    when: When::Party,
    len: |_| 8.0,
    wait: Some(STAY),
    read: 1.35,
    tidy: false,
    sounds: |_| {
        let mut l = tune(0.5, &[523.0, 659.0, 784.0, 659.0, 523.0, 659.0, 784.0, 659.0], 0.07, 110.0, Square);
        l.iter_mut().for_each(|n| n.3 = 90.0);
        l.extend(RIP.iter().enumerate().map(|(i, a)| (a * 1000.0, i as f64)).flat_map(|(a, i)| [(a, 1500.0 + i * 150.0, 500.0, 240.0, 0.16, Hiss), (a + 260.0, 300.0 + i * 70.0, 500.0 + i * 90.0, 150.0, 0.12, Sine)]));
        l.extend(tune(OPEN + 0.1, &[784.0, 988.0, 1319.0], 0.12, 100.0, Square));
        l.extend(pop(PRESS));
        l.push((5900.0, 1800.0, 700.0, 300.0, 0.1, Hiss));
        l.extend(tune(6.2, &[523.0, 659.0, 784.0], 0.08, 110.0, Square));
        l
    },
    sample: || Said::new("TODAY", "It's Sam's birthday", &["Send A Message", "Thanks"], false),
    paint,
    words: |t, _, g| {
        g.all_by(|i| {
            let n = i as f64;
            let (u, v) = (ease((t - 0.15 - n * 0.06) / 0.5), ease((t - 6.75 - n * 0.05) / 0.5));
            (1.0 - u + v, 0.0, if t < 4.0 { 90.0 * u * u } else { 0.0 })
        });
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        says(t, cx, g);
        see(t, cx, g, (1.05, 5.65), (STAY.1, PRESS));
    }),
    ..USUAL
};

/// A paper crown, as out of a cracker.
pub(super) fn crown(c: C) -> Rc<Pic> {
    pic(&format!("a7d crown{c}"), 84, 70, (42.0, 54.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-22.0, -13.0), (-24.0, -30.0), (-15.0, -22.0), (-9.0, -34.0), (-2.0, -23.0), (4.0, -35.0), (10.0, -23.0), (17.0, -32.0), (19.0, -22.0), (25.0, -29.0), (22.0, -13.0)], &t);
        x.rect(-21.0, -16.0, 42.0, 1.0, t[4]);
        for q in [-12.0, 0.0, 12.0] {
            gem(x, q, -19.0, 2.0, 0xFFE08A, 0.0);
        }
    })
}
/// A kept picture turned, and made bigger or smaller, about its own nought.
pub(super) fn stamp_by(x: &mut Px, p: &Pic, (px, y): (f64, f64), turn: f64, (sx, sy): (f64, f64)) {
    x.with(|x| {
        x.shift(r(px), r(y));
        x.turn(turn);
        x.scale(sx, sy);
        x.stamp(p, 0.0, 0.0);
    });
}

// ---- the parcel
/// How far under the middle of somebody's eyes it's held.
fn under(n: usize) -> f64 {
    if n == 5 { 43.0 } else { 12.0 + SIZE[n] * 0.8 }
}
/// Whose turn it is with this many of the others.
fn turn(cx: &Cx, n: usize) -> usize {
    TURNS[cx.others().min(3)][n]
}
/// Where layer `n` is unwrapped, in squares.
fn spot(cx: &Cx, n: usize) -> (f64, f64) {
    if cx.others() == 0 {
        return (80.0 + [-9.0, 8.0, -6.0, 6.0, -3.0, 0.0][n], 175.0);
    }
    match SEATS.get(turn(cx, n)) {
        Some(s) => (s.0 / CP, (s.1 / CP + under(n)).min(186.0)),
        None => (LEAD.0 / CP, LEAD.1 / CP + under(n)),
    }
}
/// Where it is now, on its way from hand to hand, and how many layers are off.
fn parcel(t: f64, cx: &Cx) -> (f64, f64, usize) {
    let n = RIP.iter().filter(|a| t > **a).count();
    let (a, b) = (spot(cx, n.saturating_sub(1)), spot(cx, n));
    let u = if n > 0 { ease((t - RIP[n - 1] - 0.12) / 0.42) } else { 1.0 };
    (mix(a.0, b.0, u), mix(a.1, b.1, u) - 16.0 * (PI * u).sin() * if cx.others() > 0 { 1.0 } else { 0.6 }, n)
}
fn wrapped(n: usize) -> Rc<Pic> {
    pic(&format!("a7d parcel{n}"), 60, 60, (30.0, 46.0), |x| {
        let (s, h, (a, b)) = (SIZE[n], SIZE[n] * 0.8, PAPERS[n]);
        slab(x, r(-s / 2.0), r(-h), s, h, &tones(a));
        for j in (1..60).take_while(|j| (*j as f64) < h - 1.0) {
            for i in 1..s as i32 - 1 {
                let there = match n {
                    0 => (i + j) % 8 < 3,
                    1 => (i - 4) % 8 < 3 && (j + 4) % 8 < 3,
                    2 => i % 9 == 4 && j % 9 > 1 && j % 9 < 7 || j % 9 == 4 && i % 9 > 1 && i % 9 < 7,
                    3 => (i / 4 + j / 4) % 2 == 1,
                    4 => i % 5 < 2,
                    _ => false,
                };
                if there {
                    x.dot(i as f64 - s / 2.0, j as f64 - h, if (i + j) as f64 > s * 1.35 { dark(b, 0.25) } else { b });
                }
            }
        }
        let (w, c) = (r(s * 0.12).max(2.0), if n % 2 == 1 { 0xE8405A } else { GOLD });
        x.rect(-w / 2.0, -h, w, h, c);
        if s > 12.0 {
            x.rect(-s / 2.0, -h * 0.55, s, w, c);
        }
        for q in [-1.0, 1.0] {
            if s > 12.0 {
                x.oval(q * s * 0.13, -h - 2.0, s * 0.11, s * 0.075, c);
            } else {
                x.rect(q * 2.0 - 1.0, -h - 2.0, 2.0, 2.0, c);
            }
        }
    })
}
fn cupcake() -> Rc<Pic> {
    pic("a7d cake", 24, 26, (12.0, 22.0), |x| {
        x.plate(0.0, 0.0, &[(-7.0, -8.0), (7.0, -8.0), (5.0, 0.0), (-5.0, 0.0)], &tones(0x7A4FE0));
        for q in [-5.0, -2.0, 1.0, 4.0] {
            x.rect(q, -7.0, 1.0, 7.0, 0xB8A1FF);
        }
        x.oval(0.0, -10.0, 8.0, 4.0, 0xF2A7BE);
        x.oval(-1.0, -12.0, 5.5, 3.0, 0xFBD0DC);
        x.oval(0.0, -14.0, 3.0, 2.0, 0xFFFFFF);
        x.rect(-1.0, -20.0, 2.0, 6.0, GOLD);
    })
}
fn room() -> Rc<Pic> {
    pic("a7d room", SW, SH, (0.0, 0.0), |x| {
        x.bands(160.0, 44.0, 166.0, &[0x4A1D3F, 0x5A2349, 0x6A2A54, 0x77315D]);
        for i in 0..13 {
            for j in 0..9 {
                let (px, y) = (i as f64 * 13.0 + if j % 2 == 1 { 6.0 } else { 0.0 }, 50.0 + j as f64 * 14.0);
                x.disc(px, y, 1.6, 0x8A3D6C);
                x.dot(px - 3.0, y, 0x7A355F);
                x.dot(px + 3.0, y, 0x7A355F);
            }
        }
        // bunting
        for i in 0..160 {
            let (n, y) = (i as f64, 88.0 + 7.0 * ((i % 54) as f64 / 54.0 * PI).sin());
            x.dot(n, y, 0xF5EFDC);
            if i % 9 == 4 {
                let c = PAPERS[i / 9 % 5].0;
                for q in 0..7 {
                    let m = q as f64;
                    x.rect(n - 3.0 + m * 0.5, y + 1.0 + m, 7.0 - m, 1.0, if q == 0 { light(c, 0.4) } else { c });
                }
            }
        }
        slab(x, 0.0, 166.0, 160.0, 23.0, &tones(0x8A4A62));
        for i in 0..27 {
            for j in [168.0, 173.0, 178.0, 183.0] {
                x.rect(i as f64 * 6.0 + if j % 2.0 == 1.0 { 3.0 } else { 0.0 }, j, 2.0, 1.0, 0xA8627C);
            }
        }
        for (px, c) in [(20.0, 0x2FA89A), (140.0, 0xE58E2A)] {
            x.oval(px, 182.0, 17.0, 7.0, dark(c, 0.4));
            x.oval(px, 180.0, 17.0, 7.0, c);
            x.oval(px - 3.0, 178.0, 12.0, 4.0, light(c, 0.2));
        }
    })
}
/// The torn paper of layer `n`: up, down, onto the floor, and swept away at the end.
fn scraps(x: &mut Px, t: f64, cx: &Cx, n: usize) {
    let (u, (sx, sy), m) = (t - RIP[n], spot(cx, n), n as f64);
    if u < 0.0 {
        return;
    }
    for i in 0..9 {
        let k = i as f64;
        let (s, z) = (-PI / 2.0 + (rnd(k + m * 9.0) - 0.5) * 2.6).sin_cos();
        let (v, floor) = (60.0 + 50.0 * rnd(k + m * 7.0 + 3.0), 184.0 - rnd(k + m * 5.0) * 8.0);
        let y = (sy - 14.0 + s * v * u + 95.0 * u * u).min(floor);
        let swept = keys(t, &[(5.95, 0.0), (6.75, 1.0)]);
        let px = mix((sx + z * v * (1.0 - (-2.2 * u).exp()) / 1.6).clamp(4.0, 156.0), -30.0, ease(swept * 1.4 - rnd(k + m) * 0.4));
        if px < -20.0 {
            continue;
        }
        let (big, c) = (SIZE[n] * 0.13 + 1.5, if i % 2 == 0 { PAPERS[n].0 } else { PAPERS[n].1 });
        x.with(|x| {
            x.shift(r(px), r(y));
            x.turn(if y < floor { u * (6.0 * rnd(k) - 3.0) } else { rnd(k) * 3.0 });
            // (as big as it is, not to the nearest square)
            for (up, more, c) in [(0.0, 1.0, dark(c, 0.35)), (1.0, 0.0, c)] {
                x.with(|x| {
                    x.shift(-big - 1.0, -big * 0.6 - up);
                    x.scale(2.0 * big + more, big * 1.2 + more);
                    x.rect(0.0, 0.0, 1.0, 1.0, c);
                });
            }
        });
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = keys(t, &[(0.1, 0.0), (0.7, 1.0), (6.7, 1.0), (7.3, 0.0)]);
    scenery(&mut l.b, k, |x| x.stamp(&room(), 0.0, 0.0));
    if k >= 0.4 {
        let x = &mut l.m;
        (0..5).for_each(|n| scraps(x, t, cx, n));
        let (px, y, n) = parcel(t, cx);
        if t < OPEN {
            let shake = if n < 5 { bump(t, RIP[n] - 0.28, RIP[n]) * (t * 60.0).sin() * 1.6 } else { (t * 50.0).sin() * keys(t, &[(4.3, 0.0), (4.35, 1.0)]) };
            x.stamp(&wrapped(n), px + shake, y + (1.0 - ease((k - 0.4) / 0.6)) * 60.0);
        } else {
            cake(x, t, cx.c, px, y);
        }
    }
    trim(l);
}
fn cake(x: &mut Px, t: f64, c: f64, px: f64, y: f64) {
    let big = mix(0.3, 1.5, ease((t - OPEN) / 0.3));
    stamp_by(x, &cupcake(), (px, y + keys(t, &[(6.0, 0.0), (6.5, 40.0)])), 0.0, (big, big));
    if t < BLOW {
        let q = (c * 14.0).sin() * 0.6;
        x.oval(px + q - 0.5, y - 34.0, 2.4, 4.0, 0xFF9A2E);
        x.oval(px + q - 0.5, y - 33.0, 1.3, 2.0, 0xFFF1B8);
    } else {
        x.steam(t, BLOW, (px, y - 32.0), (4.0, -16.0), 0.7, 6, [0xC9CBDA, 0x8D8FA8], 3.0);
    }
    let u = (t - OPEN) / 0.7;
    for i in (0..9).filter(|_| u < 1.0) {
        let (s, z) = (i as f64 / 9.0 * TAU).sin_cos();
        x.rect(px + z * (8.0 + 22.0 * u), y - 14.0 + s * (8.0 + 16.0 * u), 2.0, 2.0, 0xFFE39A);
    }
}
/// What each layer has to say.
fn says(t: f64, cx: &Cx, g: &mut G) {
    for (n, a) in RIP.iter().enumerate() {
        let u = t - a - 0.04;
        if !(0.0..=0.62).contains(&u) {
            continue;
        }
        let ((px, y), some) = (spot(cx, n), cx.others() > 0);
        let w = (SAYS[n].len() as f64 * 4.0 - 1.0) * 3.4 + 22.0;
        let mid = (px * CP + if some { 0.0 } else { 128.0 }).min(440.0 - w / 2.0).max(w / 2.0 + 8.0);
        let top = if some { y * CP - 26.0 } else { y * CP - 34.0 - 22.0 * ease(u * 3.0) };
        g.with(|g| {
            g.alpha((u / 0.12).min((0.62 - u) / 0.12));
            g.round(mid - w / 2.0, top, w, 32.0, 6.0, Some(0xFFFBEC), Some((0x2A1430, 2.0)));
            g.word(SAYS[n], mid, top + 7.5, 3.4, 0x7A1F45, Al::Mid);
        });
    }
}

// ---- who's playing
/// Tearing a layer off, and what's thought of what's under it: how much of each, for whoever's turn it is.
fn tears(t: f64, n: usize) -> (f64, f64) {
    let a = RIP[n];
    (bump(t, a - 0.3, a + 0.05), keys(t, &[(a, 0.0), (a + 0.1, 1.0), (a + 0.35, 1.0), (a + 0.5, 0.0)]))
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, some) = (EYES, cx.others() > 0);
    let y = if some { LEAD.1 } else { 330.0 + lower(cx, 95.0) * CP };
    let (at, after) = (Spot { x: if some { LEAD.0 } else { 224.0 }, y, s: 0.58 }, Spot { x: if some { LEAD.0 } else { 224.0 }, y: y + if some { 8.0 } else { 14.0 }, s: 0.6 });
    let (p, q) = (path(t, &[(0.25, cx.home), (1.1, at), (4.2, at), (4.5, after), (6.3, after), (7.5, cx.home)]), parcel(t, cx));
    let look = keys(t, &[(1.1, 0.0), (1.35, 1.0), (5.2, 1.0), (5.4, 0.0)]);
    e.x += look * 14.0 * ((q.0 * CP - p.x) / 100.0).tanh();
    e.y += look * 10.0 * ((q.1 * CP - 30.0 - p.y) / 80.0).tanh();
    for n in (0..5).filter(|n| turn(cx, *n) == ME) {
        let (h, wow) = tears(t, n);
        e.h *= 1.0 - 0.25 * h;
        e.x += 2.0 * (t * 50.0).sin() * h;
        e.size = 1.0 + 0.14 * wow;
    }
    e.joyful(t, OPEN + 0.25, 5.5, 8.0);
    let blow = keys(t, &[(5.8, 0.0), (5.95, 1.0), (6.15, 1.0), (6.3, 0.0)]);
    e.h *= 1.0 - 0.4 * blow;
    e.y += 9.0 * blow;
    e.joyful(t, 6.4, 7.4, 6.0);
    idle(&mut e, t, cx, STAY.1, 1.6);
    let w = worn(t, 0.75, 6.6, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| x.stamp(&crown(GOLD), 80.0, 80.0))));
    a
}
/// Three of them play too; the rest clap to the music.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let Some(s) = SEATS.get(i) else {
            let beat = if t < RIP[4] { 6.0 * (t * 12.0 + n).sin() } else { 0.0 };
            dress(q, worn(t, 0.6, 6.25, i), Some(crown(c)), move |x| hands(x, c, beat));
            continue;
        };
        let (k, w) = Trip::new(0.4 + n * 0.12, 6.55, if i > 0 { 2 } else { 1 }).go(q, cx, t, i, (s.0, s.1, 0.4));
        let p = parcel(t, cx);
        q.look(k * (1.0 - q.e.joy), p.0 * CP, p.1 * CP - 30.0);
        for n in (0..5).filter(|n| turn(cx, *n) == i) {
            let (h, wow) = tears(t, n);
            q.x += 2.4 * (t * 55.0).sin() * h * k;
            q.e.h *= 1.0 - 0.25 * h;
            q.e.size = q.e.size.max(1.0 + 0.16 * k * wow);
        }
        q.e.joyful(t, OPEN + 0.2, 5.6, 6.0);
        dress(q, w, Some(crown(c)), |_| {});
    }
    awake(l, t, cx, STAY.1);
}
fn hands(x: &mut Px, c: C, beat: f64) {
    for d in [-1.0, 1.0] {
        let (px, y) = (80.0 + d * 32.0, beat * d);
        x.plate(px, r(98.0 + y), &[(-7.0, -9.0), (7.0, -9.0), (7.0, 8.0), (-7.0, 8.0)], &tones(0xF8D4B4));
        x.rect(px - 7.0, r(104.0 + y), 15.0, 4.0, c);
        for n in 0..3 {
            x.rect(px - 4.0 + n as f64 * 4.0, r(86.0 + y), 3.0, 5.0, 0xF8D4B4);
        }
    }
}
