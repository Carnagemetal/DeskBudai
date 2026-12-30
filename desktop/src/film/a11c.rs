//! The Missing Poster: something has dropped off the Wi-Fi. A poster goes up, and the detective follows little eye-prints with a
//! magnifying glass, all the way to the text box, where two eyes are waiting. The others are a hound, someone who writes it all
//! down, someone who dusts for prints, and readers of the Gazette.
//!
//! That it's found is only said if the words have a part for it, after an empty line.

use super::a04::idle;
use super::a07c::{Trip, awake, dress, lower, scenery, watch};
use super::a07d::stamp_by;
use super::a09::{dith, slab, tune};
use super::a11b::{MINT, back, bars, gone, is_back, lost, only_gone, signal, small_bot};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;
use std::sync::LazyLock;

const LOOK: f64 = 3.5;
/// (the glass rests here for a moment)
const STAY: (f64, f64) = (2.64, 2.7);
const JOIN: f64 = 5.0;
const DONE: f64 = 7.95;
const FOUND: C = 0x1F8A52;

pub const SCENE: Scene = Scene {
    id: "A11C",
    name: "The Missing Poster",
    when: When::Offline,
    len: |_| 9.3,
    wait: Some(STAY),
    read: 0.4,
    tidy: false,
    sounds: |_| {
        let mut l = bing_at(0.2, 440.0);
        l.extend(tune(0.7, &[220.0, 262.0, 311.0, 294.0], 0.07, 170.0, Sine));
        l.extend((0..12).map(|i| (1400.0 + i as f64 * 260.0, 700.0 + (i % 2) as f64 * 150.0, 600.0, 40.0, 0.05, Square)));
        l.extend(pop(LOOK));
        l.extend([(4500.0, 420.0, 620.0, 90.0, 0.1, Sine), (4680.0, 900.0, 300.0, 160.0, 0.1, Hiss)]);
        l.extend(thud(JOIN));
        l.extend(tune(5.2, &[523.0, 784.0, 1047.0], 0.12, 120.0, Square));
        l.push((5950.0, 120.0, 60.0, 160.0, 0.26, Sine));
        l.extend(pop(DONE));
        l.extend(whoosh(8.05, false, 400.0));
        l
    },
    sample: lost,
    paint,
    words: |t, _, g| g.all_by(|_| (mix(1.0, 0.5, on(t)), 0.0, 0.0)),
    mid: Some(prints),
    actor,
    extras: Some(|t, _| {
        let y = low(t);
        if y >= 59.0 {
            return vec![];
        }
        let mut e = EYES;
        e.joyful(t, JOIN + 0.4, 7.8, 8.0);
        e.x += 9.0 * keys(t, &[(JOIN, 0.0), (JOIN + 0.2, 1.0), (JOIN + 0.5, 0.0)]);
        vec![Actor::at(Spot { x: 88.0 * CP, y: (166.0 + y) * CP, s: 0.27 }, e, Whose::Extra(MINT))]
    }),
    team: Some(team),
    top: Some(|t, cx, g| {
        glass(t, g);
        gone(t, cx, g, JOIN - 0.35, (STAY.1, LOOK));
        back(t, cx, g, (JOIN + 0.25, 8.1), DONE);
    }),
    ..USUAL
};

fn on(t: f64) -> f64 {
    keys(t, &[(0.05, 0.0), (0.65, 1.0), (8.2, 1.0), (8.8, 0.0)])
}
/// How far down the one that's gone still is, or is again.
fn low(t: f64) -> f64 {
    keys(t, &[(4.75, 60.0), (JOIN + 0.05, -8.0), (JOIN + 0.25, 0.0), (8.05, 0.0), (8.55, 70.0)])
}

// ---- the trail
/// Its way through the chat, in the box's units: a smooth line through a few places.
static TRAIL: LazyLock<Vec<(f64, f64)>> = LazyLock::new(|| {
    const P: [(f64, f64); 10] = [(40.0, 310.0), (110.0, 326.0), (172.0, 314.0), (190.0, 352.0), (136.0, 392.0), (96.0, 406.0), (104.0, 450.0), (150.0, 482.0), (200.0, 486.0), (246.0, 502.0)];
    let mut l = vec![];
    for i in 0..P.len() - 1 {
        let (a, b, c, d) = (P[i.saturating_sub(1)], P[i], P[i + 1], P[(i + 2).min(P.len() - 1)]);
        for j in 0..8 {
            let u = j as f64 / 8.0;
            let q = |k: fn((f64, f64)) -> f64| 0.5 * (2.0 * k(b) + (k(c) - k(a)) * u + (2.0 * k(a) - 5.0 * k(b) + 4.0 * k(c) - k(d)) * u * u + (3.0 * k(b) - k(a) - 3.0 * k(c) + k(d)) * u * u * u);
            l.push((q(|p| p.0), q(|p| p.1)));
        }
    }
    l.push(P[P.len() - 1]);
    l
});
fn along(u: f64) -> (f64, f64) {
    let f = cl(u) * (TRAIL.len() - 1) as f64;
    let i = (f as usize).min(TRAIL.len() - 2);
    let (a, b, k) = (TRAIL[i], TRAIL[i + 1], f - i as f64);
    (mix(a.0, b.0, k), mix(a.1, b.1, k))
}
/// How much of it the detective has followed.
fn followed(t: f64) -> f64 {
    keys(t, &[(1.35, 0.0), (2.5, 0.42), (2.75, 0.42), (4.55, 1.0)])
}
/// The middle of the magnifying glass.
fn lens(t: f64) -> (f64, f64) {
    let p = along(followed(t));
    (p.0 + 40.0 * (1.0 - keys(t, &[(1.0, 0.0), (1.35, 1.0)])), p.1)
}
/// A pair of eye-prints: where, which way it was going, and how far along the trail.
struct Print {
    at: (f64, f64),
    way: f64,
    far: f64,
}
static PRINTS: LazyLock<Vec<Print>> = LazyLock::new(|| {
    let (mut l, mut last, mut gone, mut p) = (vec![], -99.0, 0.0, TRAIL[0]);
    for (i, q) in TRAIL.iter().enumerate() {
        gone += (q.0 - p.0).hypot(q.1 - p.1);
        p = *q;
        if gone - last >= 25.0 {
            let (a, b) = (TRAIL[i.saturating_sub(1)], TRAIL[(i + 1).min(TRAIL.len() - 1)]);
            l.push(Print { at: *q, way: (b.1 - a.1).atan2(b.0 - a.0), far: i as f64 / (TRAIL.len() - 1) as f64 });
            last = gone;
        }
    }
    l
});
impl Print {
    /// Its two ovals, `s` times as big as they are, with their middle here.
    fn shapes(&self, (x, y): (f64, f64), s: f64) -> [Vec<(f64, f64)>; 2] {
        let (sn, cs) = (self.way + PI / 2.0).sin_cos();
        [-1.0, 1.0].map(|q: f64| {
            let (ts, tc) = (0.12 * q).sin_cos();
            (0..20).map(|i| {
                let (b, a) = (i as f64 / 20.0 * TAU).sin_cos();
                let (a, b) = (a * 3.0, b * 5.0);
                let (a, b) = ((q * 5.0 + a * tc - b * ts) * s, (a * ts + b * tc) * s);
                (x + a * cs - b * sn, y + a * sn + b * cs)
            }).collect()
        })
    }
}
fn prints(t: f64, cx: &Cx, g: &mut G) {
    let (u, k) = (followed(t), keys(t, &[(0.6, 0.0), (1.0, 1.0), (7.9, 1.0), (8.3, 0.0)]));
    for p in PRINTS.iter() {
        let a = cl((t - 0.9 - p.far * 1.5) / 0.25) * k * if u > p.far + 0.02 { 0.95 } else { 0.5 };
        if a > 0.0 {
            g.with(|g| {
                g.alpha(a);
                p.shapes(p.at, 1.0).iter().for_each(|l| g.poly(l, MINT));
            });
        }
    }
    // whose eyes are those in the text box?
    let a = keys(t, &[(1.6, 0.0), (1.9, 0.8), (4.7, 0.8), (4.8, 0.0)]);
    if a > 0.0 {
        let open = if cx.c % 1.5 < 0.12 { 0.1 } else { 1.0 };
        g.alpha(a);
        for q in [-1.0, 1.0] {
            g.oval(246.0 + q * 8.0 + 4.0 * ((lens(t).0 - 246.0) / 90.0).tanh(), 566.0 + 2.0 * keys(t, &[(4.3, 0.0), (4.5, 1.0)]), 4.6, 7.0 * open, MINT);
        }
    }
}
fn arc((x, y): (f64, f64), rad: f64, from: f64, to: f64) -> Vec<(f64, f64)> {
    (0..=36).map(|i| mix(from, to, i as f64 / 36.0).sin_cos()).map(|(s, c)| (x + rad * c, y + rad * s)).collect()
}
/// The magnifying glass, and the prints under it: nearly twice as big.
fn glass(t: f64, g: &mut G) {
    let w = ((t - 1.05) / 0.3).min(1.0 - cl((t - 4.6) / 0.3));
    if w <= 0.0 {
        return;
    }
    let (x, y) = lens(t);
    g.with(|g| {
        g.alpha(w);
        for (c, w) in [(0x3A2418, 10.0), (0xA5663A, 5.0)] {
            g.line(&[(x + 20.0, y + 20.0), (x + 46.0, y + 44.0)], c, w);
            g.oval(x + 46.0, y + 44.0, w / 2.0, w / 2.0, c);
        }
        g.oval(x, y, 26.0, 26.0, 0x2A2F3A);
        for p in PRINTS.iter() {
            let (dx, dy) = ((p.at.0 - x) * 1.9, (p.at.1 - y) * 1.9);
            if dx.hypot(dy) >= 44.0 {
                continue;
            }
            for l in p.shapes((dx, dy), 1.9).iter().filter(|l| l.iter().any(|p| p.0.hypot(p.1) < 26.0)) {
                // (what's outside the glass is pushed in to its edge)
                let l: Vec<_> = l.iter().map(|p| (p, (26.0 / p.0.hypot(p.1).max(0.01)).min(1.0))).map(|(p, k)| (x + p.0 * k, y + p.1 * k)).collect();
                g.poly(&l, 0x9BF5C0);
            }
        }
        g.with(|g| {
            g.alpha(0.16);
            g.oval(x, y, 26.0, 26.0, 0xBEE1FF);
        });
        g.line(&arc((x, y), 27.0, 0.0, TAU), 0x5F430A, 7.0);
        g.line(&arc((x, y), 27.0, 0.0, TAU), 0xF0BE45, 4.0);
        g.line(&arc((x, y), 19.0, 3.5, 4.4), 0xFFFFFF, 2.5);
    });
}

// ---- the office
fn office() -> Rc<Pic> {
    pic("a11c office", SW, SH, (0.0, 0.0), |x| {
        x.bands(160.0, 44.0, 189.0, &[0x241A14, 0x2B1F17, 0x33251B, 0x3A2A1E]);
        for i in 0..8 {
            x.rect(i as f64 * 20.0, 44.0, 1.0, 145.0, 0x1C140F);
            x.rect(i as f64 * 20.0 + 1.0, 44.0, 1.0, 145.0, 0x463423);
        }
        // light through a blind
        for n in 0..9 {
            for j in 0..7 {
                for i in 0..120 {
                    let (i, j) = (i as f64, j as f64);
                    let y = 60.0 + n as f64 * 14.0 + i * 0.35 + j;
                    if y < 189.0 {
                        dith(x, 20.0 + i, r(y), 0x8A6A3A, 0.34 * (1.0 - (i - 60.0).abs() / 64.0) * (1.0 - j / 9.0));
                    }
                }
            }
        }
    })
}
fn poster(x: &mut Px, t: f64, cx: &Cx) {
    let up = keys(t, &[(0.3, -90.0), (0.75, 0.0), (8.1, 0.0), (8.5, -120.0)]);
    if up <= -89.0 {
        return;
    }
    let found = t > JOIN + 0.95 && is_back(cx);
    x.with(|x| {
        x.shift(130.0, r(91.0 + up + lower(&only_gone(cx), 91.0)));
        x.turn(0.025 * (cx.c * 1.6).sin());
        slab(x, -22.0, 0.0, 45.0, 58.0, &[0x6B5636, 0xB9A27C, 0xE8D9B4, 0xF4EAD2, 0xFFFFFF]);
        x.rect(-1.0, 1.0, 3.0, 3.0, 0xD8323F);
        x.words("MISSING", 0.5, 6.0, 1.0, 0x7A2233, None, flat);
        slab(x, -15.0, 15.0, 31.0, 27.0, &[0x5A4A30, 0x8A7A5A, 0xBFD6E8, 0xCFE2F0, 0xDCECF6]);
        stamp_by(x, &small_bot(), (1.0, 30.0), 0.0, (0.46, 0.46));
        for q in [-4.0, 4.0] {
            x.rect(q, 26.0, 2.0, 4.0, MINT);
        }
        if !found {
            x.words("BOT", 0.5, 46.0, 1.0, 0x3A3226, None, flat);
            return;
        }
        x.shift(2.0, -15.0);
        x.turn(-0.2);
        x.rect(-21.0, 41.0, 33.0, 11.0, 0xEAF7EE);
        for (a, b, w, h) in [(-21.0, 41.0, 33.0, 1.0), (-21.0, 51.0, 33.0, 1.0), (-21.0, 41.0, 1.0, 11.0), (11.0, 41.0, 1.0, 11.0)] {
            x.rect(a, b, w, h, FOUND);
        }
        x.words("FOUND", -4.5, 44.0, 1.0, FOUND, None, flat);
    });
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    scenery(&mut l.b, on(t), |x| x.stamp(&office(), 0.0, 0.0));
    if on(t) <= 0.0 {
        return;
    }
    let (x, y) = (&mut l.m, low(t));
    poster(x, t, cx);
    if y < 59.0 {
        // (it climbs out of the text box)
        stamp_by(x, &small_bot(), (88.0, 168.0 + y), 0.0, (0.75, 0.75));
        signal(x, 76.0, 146.0 + y, bars(t, JOIN + 0.25));
        for i in 0..8 {
            let n = i as f64;
            let u = (t - JOIN + 0.15 - rnd(n) * 0.1) / 0.6;
            if u > 0.0 && u < 1.0 {
                x.disc(72.0 + n * 5.0, 190.0 - rnd(n + 3.0) * 14.0 * u, (2.0 + 2.0 * rnd(n)) * (1.0 - u), if i % 2 == 1 { 0x8E93A8 } else { 0xC9CBDA });
            }
        }
    }
    x.clear(0.0, 0.0, 160.0, 44.0);
}

// ---- who's on the case
/// A checked hat with ear flaps, for a detective.
fn deerstalker(c: C) -> Rc<Pic> {
    pic(&format!("a11c deer{c}"), 84, 70, (42.0, 54.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-24.0, -13.0), (-23.0, -22.0), (-14.0, -31.0), (0.0, -34.0), (14.0, -31.0), (23.0, -22.0), (24.0, -13.0)], &t);
        for i in -24..24 {
            for j in -34..-13 {
                let (a, b) = (i as f64, j as f64);
                if x.get(a, b).is_none() {
                    continue;
                }
                if (i + 60) % 7 == 0 || (j + 60) % 7 == 0 {
                    x.dot(a, b, t[1]);
                }
                if (i + 64) % 14 == 0 || (j + 63) % 14 == 0 {
                    x.dot(a, b, 0xB8504A);
                }
            }
        }
        for q in [-1.0, 1.0] {
            x.plate(q * 26.0, 0.0, &[(-7.0, -16.0), (7.0, -16.0), (10.0 * q, -9.0), (-7.0, -10.0)], &t);
        }
        x.rect(-5.0, -38.0, 4.0, 4.0, t[2]);
        x.rect(1.0, -38.0, 4.0, 4.0, t[2]);
        x.rect(-1.0, -37.0, 2.0, 3.0, t[0]);
    })
}
/// A flat cap with its peak to the left and a badge.
pub(super) fn peaked(c: C) -> Rc<Pic> {
    pic(&format!("a11c peak{c}"), 84, 70, (42.0, 54.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-22.0, -14.0), (-21.0, -25.0), (-12.0, -33.0), (8.0, -33.0), (19.0, -27.0), (22.0, -14.0)], &t);
        x.rect(-22.0, -18.0, 44.0, 4.0, t[1]);
        x.plate(0.0, 0.0, &[(-24.0, -15.0), (-38.0, -12.0), (-37.0, -9.0), (-14.0, -11.0), (-8.0, -14.0)], &t);
        x.disc(1.0, -25.0, 5.0, 0xF6F6F8);
        x.line_by(-1.0, -23.0, 3.0, -27.0, t[1], 2.0);
    })
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, (lx, ly), h) = (EYES, lens(t), cx.home);
    let k = keys(t, &[(0.55, 0.0), (1.3, 1.0), (8.0, 1.0), (9.0, 0.0)]);
    let d = keys(t, &[(4.6, 0.0), (5.2, 1.0)]);
    let to = (mix(lx + 62.0, 374.0, d), mix(ly - 10.0, if cx.team { 428.0 } else { 444.0 }, d));
    let p = Spot { x: mix(h.x, to.0, k), y: mix(h.y, to.1, k), s: mix(h.s, 0.52, k) };
    let peer = keys(t, &[(1.1, 0.0), (1.3, 1.0), (4.6, 1.0), (4.8, 0.0)]);
    let there = keys(t, &[(4.55, 0.0), (4.7, 1.0), (5.2, 1.0), (5.3, 0.0)]);
    e.x -= 11.0 * peer + 8.0 * there + 7.0 * keys(t, &[(5.2, 0.0), (5.4, 1.0), (7.6, 1.0), (7.8, 0.0)]);
    e.y += 6.0 * peer + 9.0 * there;
    e.lid = 0.2 * keys(t, &[(1.3, 0.0), (1.5, 1.0), (4.2, 1.0), (4.35, 0.0)]);
    e.size = 1.0 + 0.1 * keys(t, &[(2.5, 0.0), (2.58, 1.0), (2.7, 1.0), (2.8, 0.0)]) + 0.16 * keys(t, &[(4.35, 0.0), (4.5, 1.0), (5.1, 1.0), (5.3, 0.0)]);
    e.joyful(t, 5.5, 6.3, 8.0);
    e.blink(t, 6.9);
    e.joyful(t, 7.2, 8.8, 6.0);
    idle(&mut e, t, cx, STAY.1, 1.5);
    let w = worn(t, 0.75, 8.15, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| x.stamp(&deerstalker(0xA87F4C), 80.0, 80.0))));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let (c, at) = (cx.c, lens(t));
    for (i, q) in l.iter_mut().enumerate() {
        let own = HATS[i];
        match i {
            0 => {
                // a hound, a little way ahead with its nose down
                let (p, d) = (along((followed(t) + 0.2).min(1.0)), keys(t, &[(3.7, 0.0), (4.6, 1.0)]));
                let (k, w) = Trip::new(0.55, 8.0, 1).go(q, cx, t, i, (mix(p.0, 136.0, d), mix(p.1, 478.0, d), 0.34));
                q.e.y += k * 7.0 * (1.0 - q.e.joy);
                q.y += 2.4 * k * (c * 9.0).sin().abs() * if t < 4.8 { 1.0 } else { 0.0 };
                dress(q, w, None, move |x| hound(x, own, 3.0 * (c * 11.0).sin()));
            }
            1 => {
                let (k, w) = Trip::new(0.75, 8.05, 1).go(q, cx, t, i, (38.0, 486.0, 0.3));
                watch(q, k, at);
                dress(q, w, Some(peaked(own)), move |x| {
                    slab(x, 98.0, 96.0, 24.0, 28.0, &tones(own));
                    x.rect(101.0, 100.0, 18.0, 21.0, 0xF5F3EA);
                    for j in 0..4 {
                        let j = j as f64;
                        x.rect(103.0, 103.0 + j * 4.0, cl((c * 1.2 - j) % 5.0) * 13.0, 1.0, 0x5F6474);
                    }
                    let s = 3.0 * (c * 14.0).sin();
                    x.line_by(122.0 + s, 94.0, 114.0 + s, 108.0, 0xFFC740, 2.0);
                });
            }
            2 => {
                let (k, w) = Trip::new(0.85, 8.1, 2).go(q, cx, t, i, (408.0, 496.0, 0.3));
                watch(q, k, at);
                dress(q, w, Some(deerstalker(own)), move |x| brush(x, own, c));
            }
            _ => dress(q, worn(t, 0.7, 7.75, i), Some(deerstalker(own)), |x| {
                x.plate(80.0, 64.0, &[(-34.0, 36.0), (34.0, 36.0), (34.0, 58.0), (-34.0, 58.0)], &[0x8E8470, 0xC9BFA6, 0xE6DDC6, 0xF1EBDA, 0xFFFFFF]);
                x.words("GAZETTE", 80.0, 103.0, 1.0, 0x2A251E, None, flat);
                (0..3).for_each(|j| x.rect(50.0, 111.0 + j as f64 * 3.0, 60.0, 1.0, 0xA89E88));
            }),
        }
    }
    awake(l, t, cx, STAY.1);
}
fn hound(x: &mut Px, c: C, s: f64) {
    let t = tones(blend(c, 0x7A4A2C, 0.35));
    for q in [-1.0, 1.0] {
        x.plate(80.0, 80.0, &[(q * 18.0, -20.0), (q * 30.0, -18.0), (q * 40.0, 6.0 + s * q), (q * 37.0, 24.0 + s * q), (q * 28.0, 20.0 + s * q), (q * 22.0, -2.0)], &t);
    }
    x.plate(80.0, 80.0, &[(-19.0, -19.0), (-12.0, -26.0), (12.0, -26.0), (19.0, -19.0), (12.0, -15.0), (-12.0, -15.0)], &t);
    x.oval(80.0, 101.0 + s.abs() * 0.5, 6.0, 4.4, 0x15171D);
    x.rect(77.0, 99.0, 2.0, 1.0, 0x8E93A8);
}
/// A brush that dusts for prints.
fn brush(x: &mut Px, own: C, c: f64) {
    let s = 10.0 * (c * 7.0).sin();
    x.line_by(58.0, 110.0, 42.0 + s, 96.0, 0x8A5A2C, 3.0);
    x.plate(r(39.0 + s), 88.0, &[(-8.0, -6.0), (8.0, -6.0), (4.0, 10.0), (-4.0, 10.0)], &tones(own));
    for i in 0..7 {
        x.rect(33.0 + s + i as f64 * 2.0, 78.0 + (i % 2) as f64, 1.0, 6.0, 0xF6F6F8);
    }
    for i in 0..6 {
        let u = (c * 1.4 + i as f64 / 6.0) % 1.0;
        x.dot(30.0 + s + i as f64 * 4.0, 76.0 - u * 14.0, 0xE6DDC6);
    }
}
