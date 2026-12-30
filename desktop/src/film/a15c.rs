//! Damp Squib: a build has failed. Three, two, one, and then the smallest noise a firework has ever made. A little flag comes out,
//! a cricket is heard, and the leader goes to have a look. It shouldn't have. The others watch from behind the sandbags.

use super::a04::{idle, swing};
use super::a07c::{Trip, awake, dress, scenery, see, stars, trim, watch};
use super::a07d::stamp_by;
use super::a09::{path, slab};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::{Al, GOLD};
use std::rc::Rc;

/// Three, two, one; pfft; and once more, in somebody's face.
const COUNT: [f64; 3] = [0.95, 1.5, 2.05];
const PFFT: f64 = 2.6;
const AGAIN: f64 = 6.75;
const STAY: (f64, f64) = (5.15, 5.2);
const PRESS: f64 = 5.6;
/// Where it stands, in squares across.
const X: f64 = 58.0;
const SMOKE: [C; 2] = [0x8E93A8, 0xC9CBDA];
const PAPER_T: Tones = [0x8E93A8, 0xC9CBDA, 0xF5F3EA, 0xFFFFFF, 0xFFFFFF];

pub const SCENE: Scene = Scene {
    id: "A15C",
    name: "Damp Squib",
    when: When::Failed,
    len: |_| 8.8,
    wait: Some(STAY),
    read: 3.05,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = COUNT.iter().flat_map(|a| [(a * 1000.0, 440.0, 440.0, 160.0, 0.18, Square), (a * 1000.0, 110.0, 110.0, 200.0, 0.12, Sine)]).collect();
        l.extend([(800.0, 3000.0, 2600.0, 1800.0, 0.05, Hiss), (PFFT * 1000.0, 420.0, 120.0, 170.0, 0.09, Hiss), (PFFT * 1000.0 + 60.0, 240.0, 150.0, 130.0, 0.08, Sine)]);
        l.extend([3.5, 3.62, 3.74, 4.6, 4.72, 4.84].map(|a| (a * 1000.0, 4200.0, 4100.0, 50.0, 0.03, Square)));
        l.extend(pop(PRESS));
        l.extend([(6300.0, 300.0, 300.0, 60.0, 0.08, Square), (AGAIN * 1000.0, 300.0, 90.0, 150.0, 0.16, Hiss), (AGAIN * 1000.0 + 40.0, 180.0, 90.0, 120.0, 0.12, Sine), (7150.0, 1400.0, 700.0, 90.0, 0.06, Sine)]);
        l
    },
    sample: || Said::new("BUILD FAILED", "DeskBudai: 1 of 14 checks failed", &["Open", "Later"], true),
    paint,
    words: |t, _, g| {
        let up: f64 = COUNT.iter().map(|a| 5.0 * hill(t, *a, a + 0.3)).sum();
        g.all_by(|_| (1.0 - on(t), 0.0, -up));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        count(t, g);
        see(t, cx, g, (2.75, 5.9), (STAY.1, PRESS));
    }),
    shake: |t| COUNT.iter().map(|a| jolt(t, *a, 2.4, 9.0)).sum(),
    ..USUAL
};

fn on(t: f64) -> f64 {
    keys(t, &[(0.05, 0.0), (0.6, 1.0), (7.5, 1.0), (8.1, 0.0)])
}
fn count(t: f64, g: &mut G) {
    for (i, a) in COUNT.iter().enumerate() {
        let u = t - a;
        if !(0.0..=0.55).contains(&u) {
            continue;
        }
        let (s, z) = (["3", "2", "1"][i], 1.0 + 0.35 * (-u * 14.0).exp());
        g.with(|g| {
            g.alpha((u / 0.08).min((0.55 - u) / 0.12));
            g.shift(224.0, 196.0);
            g.scale(z, z);
            for (x, y) in [(-4.0, 0.0), (4.0, 0.0), (0.0, -4.0), (0.0, 4.0)] {
                g.word(s, x, y - 38.0, 16.0, 0x2A1430, Al::Mid);
            }
            g.word(s, 0.0, -38.0, 16.0, 0xFFF1B8, Al::Mid);
        });
    }
}

// ---- the firework
fn squib() -> Rc<Pic> {
    pic("a15c squib", 64, 104, (32.0, 100.0), |x| {
        slab(x, -19.0, -68.0, 38.0, 62.0, &tones(0xD8344A));
        for j in 0..62 {
            for i in (0..38).filter(|i| (i + j) % 22 < 9) {
                x.dot(i as f64 - 19.0, j as f64 - 68.0, if i < 5 { 0xFFFFFF } else if i > 31 { 0xC9A05A } else { 0xFFE39A });
            }
        }
        x.rect(-19.0, -68.0, 38.0, 5.0, 0x8A5F0C);
        x.rect(-19.0, -68.0, 38.0, 4.0, GOLD);
        x.rect(-19.0, -11.0, 38.0, 5.0, GOLD);
        slab(x, -15.0, -49.0, 30.0, 17.0, &[0x5F6474, 0xC9CBDA, 0xF5F3EA, 0xFFFFFF, 0xFFFFFF]);
        x.words("BUILD", 0.5, -43.0, 1.0, 0xD8344A, None, flat);
        for q in [-1.0, 1.0] {
            x.plate(q * 19.0, 0.0, &[(0.0, -26.0), (q * 11.0, -4.0), (q * 11.0, 0.0), (0.0, -8.0)], &tones(0x6C4AD8));
        }
        x.rect(-13.0, -6.0, 26.0, 6.0, 0x3B3E49);
    })
}
fn lid() -> Rc<Pic> {
    pic("a15c lid", 50, 34, (25.0, 32.0), |x| {
        x.plate(0.0, 0.0, &[(-22.0, 0.0), (-10.0, -18.0), (0.0, -29.0), (10.0, -18.0), (22.0, 0.0)], &tones(0x6C4AD8));
        for (a, b) in [(-6.0, -8.0), (5.0, -12.0), (8.0, -4.0), (-12.0, -3.0)] {
            x.spark(a, b, 1.0, 0xFFE39A);
        }
    })
}
fn beach(x: &mut Px, c: f64) {
    x.bands(160.0, 44.0, 166.0, &[0x2A1C4C, 0x43265F, 0x65336C, 0x8C4470, 0xB75C6C, 0xDB8066, 0xF2A96A]);
    stars(x, c, 18, 84.0);
    let still = pic("a15c beach", SW, SH, (0.0, 0.0), |x| {
        x.disc(136.0, 156.0, 15.0, 0xFFD98A);
        x.disc(136.0, 156.0, 13.0, 0xFFEEC0);
        for (c, foot, high, f) in [(0x7A3F62, 166.0, 24.0, 0.04), (0x5A2F54, 168.0, 14.0, 0.07)] {
            for i in 0..160 {
                let q = (i as f64 * f + foot).sin().abs() * high;
                x.rect(i as f64, foot - q, 1.0, q + 3.0, c);
            }
        }
        for j in 166..189 {
            x.rect(0.0, j as f64, 160.0, 1.0, blend(0xC98A6A, 0x6A3F4E, (j - 166) as f64 / 23.0));
        }
        for i in 0..26 {
            let n = i as f64;
            let (px, y) = (rnd(n) * 160.0, 168.0 + rnd(n + 7.0) * 19.0);
            x.line(px, y, px + 5.0 + rnd(n) * 7.0, y + (rnd(n + 3.0) - 0.5) * 5.0, 0x8A5458);
        }
    });
    x.stamp(&still, 0.0, 0.0);
}
/// The fuse, `u` of it burnt.
fn fuse(x: &mut Px, t: f64, u: f64, down: f64) {
    let at = |u: f64| (mix(128.0, X + 13.0, u), 186.0 - 3.0 * (u * 9.0).sin());
    for q in (0..60).map(|i| i as f64 / 59.0).filter(|q| *q >= u) {
        let p = at(q);
        x.rect(p.0, p.1 + down, 2.0, 1.0, 0xE8DCC0);
        x.rect(p.0, p.1 + 1.0 + down, 2.0, 1.0, 0x7A6A50);
    }
    if t > 0.8 {
        let (p, now) = (at(u), r(t * 18.0));
        x.glow(r(p.0), r(p.1), 9, 0xFFB84A, 0.7);
        for i in 0..9 {
            let n = i as f64;
            let ((s, z), rad) = ((rnd(n + now) * TAU).sin_cos(), 2.0 + rnd(n * 3.0 + now) * 8.0);
            x.dot(p.0 + z * rad, p.1 - s.abs() * rad, 0xFFF1B8);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = on(t);
    scenery(&mut l.b, k, |x| beach(x, cx.c));
    if k >= 0.4 {
        let (x, down) = (&mut l.m, (1.0 - ease((k - 0.4) / 0.6)) * 110.0);
        let px = X + if t > 0.9 && t < PFFT { 0.5 * (t * 60.0).sin() * keys(t, &[(1.4, 0.0), (PFFT, 1.6)]) } else { 0.0 };
        x.oval(X, 186.0 + down, 30.0, 4.0, 0x5A3444);
        x.stamp(&squib(), px, 186.0 + down);
        // its lid lifts a little, thinks better of it, and sits crooked
        let up = keys(t, &[(PFFT, 0.0), (PFFT + 0.12, 13.0), (PFFT + 0.3, 7.0), (3.2, 2.0)]) + 4.0 * bump(t, AGAIN, AGAIN + 0.35);
        let turn = keys(t, &[(PFFT, 0.0), (PFFT + 0.2, 0.5), (3.2, 0.22)]);
        stamp_by(x, &lid(), (px + turn * 8.0, 119.0 - up + down), turn, (1.0, 1.0));
        if t < PFFT + 0.1 {
            fuse(x, t, cl((t - 0.8) / (PFFT - 0.85)), down);
        }
        for (a, many, big, side) in [(PFFT, 7, 1.0, 0.0), (AGAIN, 9, 1.1, 18.0)] {
            for i in 0..many {
                let n = i as f64;
                let q = (t - a - n * 0.05) / 1.3;
                if q > 0.0 && q < 1.0 {
                    x.disc(px + 6.0 + 4.0 * (q * 5.0 + n).sin() + (rnd(n) - 0.5) * 9.0 + side * q, 113.0 - q * 26.0 - n * 0.6, (1.0 + 3.4 * q) * big * (1.0 - q * 0.6), SMOKE[i as usize % 2]);
                }
            }
        }
        // the little flag
        let f = keys(t, &[(2.95, 0.0), (3.25, 1.0)]);
        if f > 0.0 && t < 8.0 {
            let y = 117.0 + down - 22.0 * f;
            x.line(px - 3.0, 118.0 + down, px - 3.0, y, 0xC6CBDA);
            if f > 0.6 {
                slab(x, r(px - 25.0), r(y - 1.0), 22.0, 10.0, &PAPER_T);
                x.words("PFFT", px - 13.5, y + 1.5, 1.0, 0xD8344A, None, flat);
            }
        }
        for (a, b) in [(106.0, 186.0), (122.0, 186.0), (138.0, 186.0), (154.0, 186.0), (114.0, 178.0), (130.0, 178.0), (146.0, 178.0), (122.0, 170.0), (138.0, 170.0)] {
            x.plate(a, r(b + down), &[(-9.0, -3.0), (-6.0, -6.0), (6.0, -6.0), (9.0, -3.0), (9.0, 1.0), (6.0, 3.0), (-6.0, 3.0), (-9.0, 1.0)], &tones(0xB99A68));
            x.rect(a + 5.0, b - 3.0 + down, 1.0, 4.0, 0x8A6F45);
        }
        cricket(x, t, cx.c);
    }
    trim(l);
}
/// A cricket, for the silence. It chirps now and then, as long as nobody says anything.
fn cricket(x: &mut Px, t: f64, c: f64) {
    if t <= 3.2 || t >= 6.1 {
        return;
    }
    let j = bump(t, 4.05, 4.4) * 9.0;
    let px = keys(t, &[(3.2, 14.0), (4.05, 14.0), (4.4, 24.0), (5.9, 24.0)]);
    let ago = (c - t).max(0.0) % 2.6;
    let leg = if c - t > 1.0 { 2.0 * swing(ago, 1.2, 5.0, 40.0).abs() } else { 0.0 };
    x.rect(px - 3.0, 183.0 - j, 6.0, 3.0, 0x4F8F3A);
    x.rect(px + 2.0, 182.0 - j, 2.0, 2.0, 0x74BD6C);
    x.line(px - 2.0, 184.0 - j, px - 5.0, 180.0 - j - leg, 0x2F5A2A);
    x.rect(px + 4.0, 179.0 - j, 1.0, 3.0, 0x2F5A2A);
}

// ---- who's watching
fn helmet(c: C) -> Rc<Pic> {
    pic(&format!("a15c tin{c}"), 84, 70, (42.0, 54.0), |x| {
        let t = tones(c);
        x.plate_by(0.0, 0.0, &[(-21.0, -16.0), (-19.0, -26.0), (-10.0, -32.0), (0.0, -34.0), (10.0, -32.0), (19.0, -26.0), (21.0, -16.0)], &t, 0.5, 0.25);
        x.plate(0.0, 0.0, &[(-31.0, -14.0), (-22.0, -18.0), (22.0, -18.0), (31.0, -14.0), (28.0, -11.0), (-28.0, -11.0)], &t);
        x.rect(-20.0, -11.0, 1.0, 10.0, 0x6E4A2A);
        x.rect(20.0, -11.0, 1.0, 10.0, 0x6E4A2A);
    })
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let s = |x, y, s| Spot { x, y, s };
    let (up, low) = (s(390.0, 412.0, 0.56), s(390.0, 438.0, 0.56));
    let (after, near, back) = (s(390.0, 404.0, 0.56), s(252.0, 350.0, 0.58), s(262.0, 344.0, 0.58));
    let p = path(t, &[(0.2, cx.home), (0.9, up), (2.2, up), (2.5, low), (3.05, low), (3.4, after), (5.75, after), (6.35, near), (6.95, near), (7.2, back), (7.55, back), (8.6, cx.home)]);
    for a in COUNT {
        e.y -= 6.0 * bump(t, a, a + 0.25);
        e.size = e.size.max(1.0 + 0.07 * bump(t, a, a + 0.3));
    }
    e.open *= 1.0 - 0.86 * keys(t, &[(2.25, 0.0), (2.45, 1.0), (2.95, 1.0), (3.1, 0.0)]);
    e.x -= 10.0 * keys(t, &[(3.1, 0.0), (3.4, 1.0), (5.4, 1.0), (5.7, 0.8), (6.95, 0.8), (7.1, 0.0)]);
    e.lid = 0.36 * keys(t, &[(3.7, 0.0), (4.0, 1.0), (5.5, 1.0), (5.7, 0.0)]);
    e.blink(t, 3.5);
    e.blink(t, 4.7);
    let lean = keys(t, &[(6.3, 0.0), (6.5, 1.0), (AGAIN, 1.0), (AGAIN + 0.05, 0.0)]);
    e.y += 5.0 * lean;
    e.lid = e.lid.max(0.2 * lean);
    e.open *= 1.0 - 0.9 * keys(t, &[(AGAIN + 0.02, 0.0), (AGAIN + 0.1, 1.0), (7.0, 1.0), (7.1, 0.0)]);
    e.blink(t, 7.2);
    e.lid = e.lid.max(0.3 * keys(t, &[(7.1, 0.0), (7.2, 1.0), (7.5, 1.0), (7.7, 0.0)]));
    e.joyful(t, 7.6, 8.4, 6.0);
    idle(&mut e, t, cx, STAY.1, 1.6);
    let w = worn(t, 0.55, 7.6, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| x.stamp(&helmet(0x6E8A4C), 80.0, 80.0));
        if t > AGAIN + 0.08 && t < 8.0 {
            soot(x, t);
        }
    }));
    a
}
fn soot(x: &mut Px, t: f64) {
    thinned(x, 1.0 - cl((t - 7.55) / 0.4), |x| {
        for i in 0..70 {
            let n = i as f64;
            let ((s, z), rad) = ((rnd(n) * TAU).sin_cos(), 8.0 + rnd(n + 90.0) * 24.0);
            x.disc(80.0 + z * rad * 1.2, 80.0 + s * rad * 0.75, 1.0 + rnd(n + 30.0) * 1.6, 0x2A2530);
        }
    });
    for i in 0..3 {
        let n = i as f64;
        x.steam(t, AGAIN + 0.1 + n * 0.2, (66.0 + n * 14.0, 46.0), (2.0, -22.0), 0.8, 5, [SMOKE[1], SMOKE[0]], n);
    }
}
/// One covers its ears, one has a list to tick, one hides, the rest look through field glasses.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let at = X * CP;
    for (i, q) in l.iter_mut().enumerate() {
        let hat = Some(helmet(HATS[i]));
        match i {
            0 => {
                let y = keys(t, &[(COUNT[0], 448.0), (PFFT - 0.2, 472.0), (PFFT + 0.3, 472.0), (3.4, 440.0), (5.9, 440.0), (6.4, 462.0)]);
                let (k, w) = Trip { way: (2, 1), ..Trip::new(0.4, 7.4, 2) }.go(q, cx, t, i, (296.0, y, 0.4));
                watch(q, k, (at, 380.0));
                q.e.open *= 1.0 - 0.8 * k * keys(t, &[(2.3, 0.0), (2.45, 1.0), (3.0, 1.0), (3.2, 0.0)]);
                q.e.lid = q.e.lid.max(0.25 * keys(t, &[(3.5, 0.0), (3.7, 1.0), (5.5, 1.0), (5.7, 0.0)]));
                let h = keys(t, &[(COUNT[0] - 0.1, 0.0), (COUNT[0] + 0.1, 1.0), (3.1, 1.0), (3.4, 0.0)]);
                dress(q, w, hat, move |x| {
                    for s in [-1.0, 1.0].into_iter().filter(|_| h > 0.0) {
                        slab(x, r(75.0 + s * (29.0 + 8.0 * (1.0 - h))), 74.0, 10.0, 14.0, &[0x8D86A0, 0xC6BED6, 0xF2EEF8, 0xFFFFFF, 0xFFFFFF]);
                    }
                });
            }
            1 => {
                let y = keys(t, &[(2.0, 452.0), (2.4, 470.0), (3.5, 470.0), (3.8, 446.0)]);
                let (k, w) = Trip::new(0.6, 7.45, 1).go(q, cx, t, i, (52.0, y, 0.36));
                watch(q, k, (at, 340.0));
                dress(q, w, hat, move |x| {
                    slab(x, 96.0, 92.0, 26.0, 30.0, &tones(0xA5763F));
                    x.rect(99.0, 96.0, 20.0, 23.0, 0xF5F3EA);
                    for j in 0..4 {
                        let y = j as f64 * 5.0;
                        x.rect(102.0, 99.0 + y, 3.0, 3.0, if j == 3 && t > 3.0 { 0xD8504A } else if t > COUNT[j.min(2)] { 0x2F9E63 } else { 0xC9CBDA });
                        x.rect(107.0, 100.0 + y, 9.0, 1.0, 0x8E93A8);
                    }
                    x.rect(104.0, 89.0, 10.0, 5.0, 0x8E93A8);
                });
            }
            2 => {
                let (k, w) = Trip::new(0.75, 7.5, 2).go(q, cx, t, i, (236.0, 500.0, 0.34));
                watch(q, k, (at, 360.0));
                let h = k * keys(t, &[(COUNT[1], 0.0), (2.2, 1.0), (3.3, 1.0), (3.6, 0.0)]);
                q.e.y += 10.0 * h;
                q.e.open *= 1.0 - 0.5 * h;
                dress(q, w, hat, |_| {});
            }
            _ => dress(q, worn(t, 0.6, 7.15, i), hat, |x| {
                for s in [-15.0, 15.0] {
                    slab(x, 71.0 + s, 72.0, 18.0, 17.0, &tones(0x3B3E49));
                    x.disc(80.0 + s, 80.0, 6.5, 0xF2A96A);
                    x.rect(76.0 + s, 76.0, 3.0, 2.0, 0xFFFFFF);
                }
                x.rect(76.0, 77.0, 8.0, 5.0, 0x23252C);
            }),
        }
    }
    awake(l, t, cx, STAY.1);
}
