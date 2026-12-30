//! Lost At Sea: something has dropped off the Wi-Fi, and it's out there on a raft in thick fog. The leader goes to look for it in
//! a tugboat with a very loud horn. A small voice says beep, a rope is thrown over, and the sun comes out.
//!
//! That it's back is only said if the words have a part for it, after an empty line.

use super::a04::idle;
use super::a07c::{Trip, awake, bobble, dress, scenery, trim, watch};
use super::a07d::stamp_by;
use super::a09::{dith, slab, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::{Al, GOLD};
use std::rc::Rc;

const LOOK: f64 = 3.5;
const STAY: (f64, f64) = (3.03, 3.045);
const HORN: [f64; 2] = [2.35, 3.05];
/// The rope is thrown, and it's on board.
const THROW: f64 = 4.55;
const JOIN: f64 = 4.95;
const DONE: f64 = 8.0;
/// The first beep and the second. While it waits there's one this often.
const BEEP: [f64; 2] = [2.88, 3.62];
const AGAIN: f64 = 2.6;
const ROPE: C = 0xF5EFDC;
const BRASS: C = 0xE9B63A;

pub const SCENE: Scene = Scene {
    id: "A11B",
    name: "Lost At Sea",
    when: When::Offline,
    len: |_| 9.4,
    wait: Some(STAY),
    read: 0.4,
    tidy: false,
    sounds: |_| {
        let mut l = bing_at(0.2, 440.0);
        l.extend(HORN.iter().flat_map(|a| [(a * 1000.0, 98.0, 92.0, 620.0, 0.24, Square), (a * 1000.0, 147.0, 139.0, 620.0, 0.14, Sine)]));
        l.extend([(2900.0, 1200.0, 1200.0, 70.0, 0.07, Square), (3650.0, 1200.0, 1200.0, 70.0, 0.09, Square), (3760.0, 1500.0, 1500.0, 90.0, 0.09, Square), (4550.0, 500.0, 1400.0, 350.0, 0.08, Hiss)]);
        l.extend(pop(LOOK));
        l.extend(thud(JOIN));
        l.extend(tune(5.25, &[523.0, 784.0, 1047.0], 0.12, 120.0, Square));
        l.extend(pop(DONE));
        l.push((8150.0, 147.0, 139.0, 450.0, 0.16, Square));
        l
    },
    sample: lost,
    paint,
    // (they float)
    words: |t, cx, g| g.all_by(|i| (1.0 - on(t), 0.0, 4.0 * (cx.c * 2.0 + i as f64).sin() * on(t))),
    mid: Some(raft),
    actor,
    extras: Some(|t, cx| {
        if on(t) < 0.5 {
            return vec![];
        }
        let mut e = EYES;
        e.open = keys(t, &[(2.45, 0.08), (2.75, 1.0)]);
        e.lid = if t < JOIN { 0.2 } else { 0.0 };
        e.x += keys(t, &[(2.8, 0.0), (3.1, 11.0), (JOIN + 0.4, 11.0), (JOIN + 0.8, 0.0)]);
        e.joyful(t, JOIN + 0.3, 7.6, 8.0);
        idle(&mut e, t, cx, STAY.1, 2.1);
        let x = raft_x(t);
        vec![Actor::at(Spot { x: (x + 1.0) * CP, y: (148.0 + swell(x, cx.c) + (1.0 - on(t)) * 60.0) * CP, s: 0.26 }, e, Whose::Extra(MINT))]
    }),
    team: Some(team),
    top: Some(|t, cx, g| {
        beeps(t, cx, g);
        gone(t, cx, g, JOIN - 0.35, (STAY.1, LOOK));
        back(t, cx, g, (JOIN + 0.25, 8.15), DONE);
    }),
    ..USUAL
};

// ------------------------------------------------- what something that's offline always has ---

/// Whoever's gone, and is back later.
pub(super) const MINT: C = 0x7FE0A8;
pub(super) fn lost() -> Said {
    Said::new("BOT OFFLINE", "Kitchen bot has lost its Wi-Fi\n\nKitchen bot is back", &["Look", "Dismiss"], true)
}
/// What's said at first, and what's said once it's back (what comes after an empty line, if there is one).
fn parts(said: &Said) -> (Said, &str) {
    let (gone, back) = said.text.split_once("\n\n").unwrap_or((&said.text, ""));
    (Said { text: gone.into(), ..said.clone() }, back.trim())
}
/// Is it really back?
pub(super) fn is_back(cx: &Cx) -> bool {
    !parts(&cx.said).1.is_empty()
}
/// What it's about while it's gone, without the rest.
pub(super) fn only_gone(cx: &Cx) -> Cx {
    Cx { said: parts(&cx.said).0, ..cx.clone() }
}
/// The card that says it's gone, till then. Its button is down from when it goes on till a moment after `press`.
pub(super) fn gone(t: f64, cx: &Cx, g: &mut G, till: f64, (on, press): (f64, f64)) {
    let k = keys(t, &[(0.15, 0.0), (0.4, 1.0), (till, 1.0), (till + 0.3, 0.0)]);
    g.card(&parts(&cx.said).0, 14.0, 134.0, 420.0, k, cx.press(t, on, press + 0.28), t < till + 0.05);
}
/// The card that says it's back, if it is.
pub(super) fn back(t: f64, cx: &Cx, g: &mut G, (a, b): (f64, f64), press: f64) {
    let (_, words) = parts(&cx.said);
    if !words.is_empty() {
        let k = keys(t, &[(a, 0.0), (a + 0.3, 1.0), (b, 1.0), (b + 0.3, 0.0)]);
        g.card(&Said::new("BACK ONLINE", words, &["Done"], false), 14.0, 134.0, 420.0, k, cx.press(t, press, press + 0.28), false);
    }
}
/// The bot that's gone, without its eyes.
pub(super) fn small_bot() -> Rc<Pic> {
    pic("a11b bot", 56, 58, (28.0, 29.0), |x| {
        x.plate(0.0, 0.0, &[(-17.0, 20.0), (17.0, 20.0), (21.0, 28.0), (-21.0, 28.0)], &tones(0x3A3F50));
        x.plate(0.0, 0.0, &[(-20.0, -24.0), (20.0, -24.0), (25.0, -19.0), (25.0, 16.0), (20.0, 21.0), (-20.0, 21.0), (-25.0, 16.0), (-25.0, -19.0)], &tones(0x4A4F63));
        x.plate(0.0, 0.0, &[(-17.0, -20.0), (17.0, -20.0), (21.0, -16.0), (21.0, 13.0), (17.0, 17.0), (-17.0, 17.0), (-21.0, 13.0), (-21.0, -16.0)], &[0, 0, 0, 0, 0x1A1C24]);
    })
}
/// The Wi-Fi sign over it: crossed out (`on` nought), or so much of it back.
pub(super) fn signal(x: &mut Px, px: f64, y: f64, on: f64) {
    for q in 0..3 {
        let rad = q as f64 * 4.0 + 3.0;
        let c = if on > q as f64 / 3.0 { 0x6BFF9A } else if on > 0.0 { 0x3A4A50 } else { 0x7A4048 };
        for i in -7..=7 {
            let (s, z) = (-PI / 2.0 + i as f64 * 0.11).sin_cos();
            x.rect(px + z * rad, y + s * rad, 2.0, 2.0, c);
        }
    }
    x.disc(px, y, 1.6, if on > 0.0 { 0x6BFF9A } else { 0x7A4048 });
    if on <= 0.0 {
        for i in -5..=5 {
            let i = i as f64;
            x.rect(px + i, y - 6.0 + i, 2.0, 1.0, 0xFF5A4A);
            x.rect(px + i, y - 6.0 - i, 2.0, 1.0, 0xFF5A4A);
        }
    }
}
/// How much of the sign is back, from `a` on.
pub(super) fn bars(t: f64, a: f64) -> f64 {
    if t > a { cl((t - a) / 0.5) + 0.01 } else { 0.0 }
}

// ---- the sea
fn on(t: f64) -> f64 {
    keys(t, &[(0.05, 0.0), (0.65, 1.0), (8.35, 1.0), (8.9, 0.0)])
}
/// How high the water stands here.
fn swell(x: f64, c: f64) -> f64 {
    2.2 * (x * 0.05 + c * 1.7).sin() + 1.2 * (x * 0.11 - c * 1.3).sin()
}
/// How much of the fog has gone: the horn blows holes in it.
fn clear(t: f64) -> f64 {
    keys(t, &[(HORN[0], 0.0), (HORN[0] + 0.5, 0.22), (HORN[1], 0.22), (HORN[1] + 0.6, 0.5), (JOIN, 0.55), (JOIN + 0.9, 1.0)])
}
fn raft_x(t: f64) -> f64 {
    keys(t, &[(0.4, 30.0), (4.6, 42.0), (JOIN, 44.0), (7.95, 46.0), (8.7, -60.0)])
}
fn tug_x(t: f64) -> f64 {
    keys(t, &[(0.7, 210.0), (2.0, 122.0), (3.6, 120.0), (4.6, 104.0), (7.95, 104.0), (8.75, -12.0)])
}
/// How hard the horn blows.
fn blow(t: f64, long: f64) -> f64 {
    HORN.iter().map(|a| keys(t, &[(a - 0.05, 0.0), (a + 0.05, 1.0), (a + long, 1.0), (a + 0.65, 0.0)])).sum()
}
fn tug() -> Rc<Pic> {
    pic("a11b tug", 76, 62, (38.0, 50.0), |x| {
        x.plate(0.0, 0.0, &[(-34.0, -12.0), (-26.0, -9.0), (34.0, -9.0), (31.0, 5.0), (-24.0, 5.0), (-31.0, -3.0)], &tones(0xC23A44));
        x.rect(-29.0, 1.0, 61.0, 4.0, 0x2A2F3E);
        x.rect(-32.0, -9.0, 65.0, 2.0, 0xF6F6F8);
        for q in [-20.0, -8.0, 20.0] {
            x.ring_by(q, -2.0, (3.4, 3.4), 0x15171D, 2.0);
        }
        slab(x, -14.0, -38.0, 34.0, 29.0, &tones(0xEDE6D6));
        x.rect(-11.0, -34.0, 28.0, 17.0, 0x1C2434);
        x.rect(-11.0, -34.0, 28.0, 1.0, 0x0D1220);
        x.plate(0.0, 0.0, &[(-18.0, -38.0), (24.0, -38.0), (22.0, -42.0), (-16.0, -42.0)], &tones(0x2E8C86));
        slab(x, 23.0, -32.0, 8.0, 23.0, &tones(0xF0B23A));
        x.rect(22.0, -32.0, 10.0, 4.0, 0x15171D);
        x.rect(-24.0, -28.0, 2.0, 20.0, 0x8A5A2C);
        x.disc(-23.0, -30.0, 3.0, 0xFFE39A);
    })
}
/// The sky and the far water, `f` of the fog gone.
fn sky(x: &mut Px, c: f64, f: f64) {
    let m = |a: C, b: C| blend(a, b, f);
    x.bands(160.0, 44.0, 146.0, &[m(0x46606A, 0x2C5F9E), m(0x4C6870, 0x3F7AB8), m(0x547279, 0x5E98CC), m(0x5D7D83, 0x86B6DA), m(0x66888C, 0xF0C89A)]);
    if f > 0.5 {
        let q = (f - 0.5) * 2.0;
        x.disc(128.0, 140.0, 16.0 * q, 0xFFD98A);
        x.disc(128.0, 140.0, 13.0 * q, 0xFFF1C4);
    } else {
        x.disc(128.0, 118.0, 8.0, 0x7F9A9C);
    }
    // gulls
    for i in 0..3 {
        let n = i as f64;
        let (px, y, w) = ((n * 60.0 + c * 6.0) % 190.0 - 15.0, 100.0 + n * 9.0, if (c * 7.0 + n).sin() > 0.0 { 1.0 } else { -1.0 });
        x.rect(px - 3.0, y - w, 3.0, 1.0, 0xDFE8EA);
        x.dot(px, y, 0xDFE8EA);
        x.rect(px + 1.0, y - w, 3.0, 1.0, 0xDFE8EA);
    }
    let rows: Vec<C> = (0..60).map(|j| blend(m(0x3F6A70, 0x2F7AA8), m(0x1C3E48, 0x164A70), (j as f64 - 5.0) / 45.0)).collect();
    for i in 0..160 {
        let top = r(144.0 + swell(i as f64, c) * 0.6) as i32;
        (top..189).for_each(|j| x.dot(i as f64, j as f64, rows[(j - 139).clamp(0, 59) as usize]));
    }
    for i in 0..20 {
        let n = i as f64;
        x.rect((rnd(n) * 180.0 + c * 7.0) % 175.0 - 8.0, 152.0 + rnd(n + 9.0) * 34.0, 6.0 + rnd(n + 3.0) * 10.0, 1.0, m(0x6F9698, 0x9AD0E4));
    }
}
/// The water in front of the boats.
fn near_water(x: &mut Px, c: f64, f: f64, down: f64) {
    let foam = blend(0xA9C8C8, 0xCDEAF4, f);
    let rows: Vec<C> = (0..80).map(|j| blend(blend(0x345C64, 0x2A719E, f), blend(0x16343E, 0x113F62, f), (j as f64 - 5.0) / 18.0)).collect();
    for i in 0..160 {
        let top = 172.0 + swell(i as f64, c * 1.1 + 2.0) + down;
        for j in r(top) as i32..189 {
            x.dot(i as f64, j as f64, if (j as f64) < top + 1.0 { foam } else { rows[(j - 167).clamp(0, 79) as usize] });
        }
    }
}
/// Banks of fog that drift. There's less round the boats.
fn fog(x: &mut Px, t: f64, c: f64, thick: f64, (raft, tug): (f64, f64)) {
    for b in 0..6 {
        let n = b as f64;
        let (y, v) = (100.0 + n * 15.0, if b % 2 == 1 { 9.0 } else { -7.0 } * c);
        for i in 0..160 {
            let px = i as f64;
            let h = 9.0 + 4.0 * ((px + v) * 0.06 + n * 2.0).sin() + 3.0 * ((px - v) * 0.13 + n).sin();
            let hole = cl(1.0 - ((px - raft) / 34.0).hypot((y - 150.0) / 32.0)) * cl((t - 3.0) * 1.3) + cl(1.0 - ((px - tug) / 30.0).hypot((y - 145.0) / 34.0)) * 0.8;
            let a = thick * (1.0 - hole);
            let mut j = -h;
            while a > 0.05 && j < h {
                dith(x, px, r(y + j), 0x8FA8AA, a * (1.0 - j.abs() / h));
                j += 1.0;
            }
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, f, c) = (on(t), clear(t), cx.c);
    if k <= 0.0 {
        return;
    }
    scenery(&mut l.b, k, |x| sky(x, c, f));
    let (x, down) = (&mut l.m, (1.0 - k) * 60.0);
    let (x1, x2) = (raft_x(t), tug_x(t));
    let (y1, y2) = (swell(x1, c) + down, swell(x2, c) + down);
    if t > THROW {
        let sag = if t > JOIN { 1.0 - 0.5 * keys(t, &[(JOIN, 0.0), (JOIN + 0.3, 1.0)]) } else { -1.0 };
        let far = 34.0 * keys(t, &[(THROW, 0.0), (JOIN, 1.0)]);
        for i in (0..=34).map(f64::from).take_while(|i| *i <= far) {
            let q = i / 34.0;
            x.rect(mix(x2 - 33.0, x1 + 16.0, q), mix(160.0 + y2, 166.0 + y1, q) + 7.0 * (PI * q).sin() * sag, 1.0, 2.0, ROPE);
        }
    }
    // a mast with a sock for a flag, and who's on the raft
    x.rect(x1 - 19.0, 118.0 + y1, 2.0, 54.0, 0x8A5A2C);
    for i in 0..14 {
        let n = i as f64;
        x.rect(x1 - 17.0 + n, 119.0 + 1.6 * (n * 0.5 - c * 5.0).sin() + y1, 1.0, if i > 9 { 9.0 } else { 7.0 }, if i % 4 < 2 { 0xD8504A } else { 0xF6F6F8 });
    }
    stamp_by(x, &small_bot(), (x1 + 1.0, 150.0 + y1), 0.04 * (c * 1.7).sin(), (0.72, 0.72));
    signal(x, x1 + 2.0, 126.0 + y1, bars(t, JOIN + 0.2));
    // the tug, its horn and its smoke
    x.stamp(&tug(), x2, 170.0 + y2);
    let loud = (blow(t, 0.55) + keys(t, &[(8.1, 0.0), (8.2, 1.0), (8.55, 1.0), (8.6, 0.0)])) * (1.0 + 0.3 * (t * 60.0).sin());
    x.plate(r(x2 - 15.0), r(132.0 + y2), &[(0.0, -2.0), (-9.0 - 3.0 * loud, -5.0 - 2.0 * loud), (-9.0 - 3.0 * loud, 6.0 + 2.0 * loud), (0.0, 3.0)], &tones(BRASS));
    x.rect(x2 - 15.0, 131.0 + y2, 4.0, 3.0, 0x8A5F0C);
    for i in 0..5 {
        let u = (c * 0.6 + i as f64 / 5.0) % 1.0;
        x.disc(x2 + 27.0 + 14.0 * u + 3.0 * (u * 5.0 + i as f64).sin(), 136.0 - u * 26.0 + y2, 1.5 + 4.0 * u, blend(0xC9CBDA, blend(0x547279, 0x5E98CC, f), u));
    }
    for u in HORN.iter().flat_map(|a| (0..4).map(move |i| (t - a - i as f64 * 0.11) / 0.85)).filter(|u| *u > 0.0 && *u < 1.0) {
        for q in 0..126 {
            let (s, z) = (-0.75 + q as f64 * 0.012).sin_cos();
            x.rect(x2 - 24.0 - u * 95.0 * z, 132.0 + y2 + u * 95.0 * s, 2.0, 2.0, blend(0xFFF1B8, 0x66888C, u));
        }
    }
    near_water(x, c, f, down);
    if f < 1.0 {
        fog(x, t, c, (0.62 - 0.62 * f) * k, (x1, x2));
    }
    trim(l);
}
/// The raft is made of buttons.
fn raft(t: f64, cx: &Cx, g: &mut G) {
    let (k, x) = (on(t), raft_x(t));
    if k < 0.6 {
        return;
    }
    g.alpha(k);
    g.shift(x * CP, (171.0 + swell(x, cx.c) + (1.0 - k) * 60.0) * CP);
    g.turn(0.03 * (cx.c * 1.7).sin());
    for (a, b, s, w) in [(-52.0, -6.0, "Hear It", 58.0), (8.0, -6.0, "Copy", 50.0), (-44.0, 12.0, "Copy", 50.0), (8.0, 12.0, "Hear It", 58.0)] {
        g.round(a, b, w, 21.0, 10.5, Some(0x3A3D4A), Some((0x6B6F80, 1.2)));
        g.text(s, a + 10.0, b + 15.0, false, 12.5, 0xFFFFFF, Al::Left);
    }
    g.rect(-30.0, -8.0, 5.0, 44.0, 0xC9A05A);
    g.rect(34.0, -8.0, 5.0, 44.0, 0xC9A05A);
}
/// The small voice. (The first one is by the clock: it goes on calling while nobody has pressed anything.)
fn beeps(t: f64, cx: &Cx, g: &mut G) {
    let since = (cx.c - BEEP[0]).rem_euclid(AGAIN);
    for u in [if t - since < STAY.1 && t > 2.85 { since } else { -1.0 }, t - BEEP[1]] {
        let a = (u / 0.12).min((0.65 - u) / 0.15);
        if a <= 0.0 {
            continue;
        }
        g.with(|g| {
            g.alpha(a);
            let x = raft_x(t) * CP + 30.0;
            g.round(x, 356.0, 64.0, 28.0, 8.0, Some(0xF6F6F8), None);
            g.word("BEEP", x + 32.0, 363.0, 2.8, 0x1F6A4A, Al::Mid);
        });
    }
}

// ---- who's looking for it
/// A captain's cap.
pub(super) fn cap(c: C) -> Rc<Pic> {
    pic(&format!("a11b cap{c}"), 84, 70, (42.0, 54.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-27.0, -24.0), (-20.0, -33.0), (0.0, -36.0), (20.0, -33.0), (27.0, -24.0), (21.0, -18.0), (-21.0, -18.0)], &[0x8E93A8, 0xC9CBDA, 0xF2F2F8, 0xFFFFFF, 0xFFFFFF]);
        x.rect(-21.0, -20.0, 42.0, 6.0, t[1]);
        x.rect(-21.0, -20.0, 42.0, 1.0, t[3]);
        x.disc(0.0, -21.0, 4.0, GOLD);
        x.rect(-1.0, -24.0, 2.0, 6.0, 0x8A5F0C);
        x.rect(-3.0, -20.0, 6.0, 1.0, 0x8A5F0C);
        x.plate(0.0, 0.0, &[(-20.0, -14.0), (20.0, -14.0), (14.0, -10.0), (-14.0, -10.0)], &[0x05060C, 0x15171D, 0x23252C, 0x3B3E49, 0x8E93A8]);
    })
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, h, x) = (EYES, cx.home, tug_x(t));
    let k = keys(t, &[(0.9, 0.0), (2.0, 1.0), (8.0, 1.0), (9.05, 0.0)]);
    let px = if t > 8.0 { (107.0 - 15.0 * keys(t, &[(8.0, 0.0), (8.4, 1.0)])) * CP } else { (x + 3.0) * CP };
    let p = Spot { x: mix(h.x, px, k), y: mix(h.y, (151.0 + swell(x, cx.c)) * CP, k), s: mix(h.s, 0.44, k) };
    e.x -= 9.0 * keys(t, &[(1.9, 0.0), (2.2, 1.0), (JOIN, 1.0), (JOIN + 0.4, 0.5), (7.9, 0.0)]);
    e.open *= 1.0 - 0.5 * blow(t, 0.5);
    e.size = 1.0 + 0.14 * keys(t, &[(3.62, 0.0), (3.75, 1.0), (4.1, 1.0), (4.3, 0.0)]);
    e.blink(t, 4.35);
    e.joyful(t, JOIN + 0.35, 6.2, 8.0);
    e.blink(t, 6.8);
    e.joyful(t, 7.2, 8.9, 6.0);
    idle(&mut e, t, cx, STAY.1, 1.5);
    let w = worn(t, 1.0, 8.05, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| x.stamp(&cap(0x24305C), 80.0, 80.0))));
    a
}
/// One is on the roof of the tug, one rows in a rubber ring, one bails out a tub, the rest look out through telescopes.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let (c, at) = (cx.c, (raft_x(t) * CP, 430.0));
    for (i, q) in l.iter_mut().enumerate() {
        let own = HATS[i];
        match i {
            0 => {
                let x = tug_x(t);
                let (k, w) = Trip { long: (1.3, 0.95), ..Trip::new(0.6, 8.0, 2) }.go(q, cx, t, i, ((x - 22.0) * CP, (133.0 + swell(x, c)) * CP, 0.34));
                watch(q, k, (at.0, 410.0));
                let h = blow(t, 0.55);
                q.e.open *= 1.0 - 0.7 * h;
                q.y -= 26.0 * k;
                q.e.y += 4.0 * (t * 50.0).sin() * h;
                dress(q, w, Some(bobble(own)), |_| {});
            }
            1 => {
                let (k, w) = Trip { long: (1.2, 0.9), ..Trip::new(0.8, 7.95, 2) }.go(q, cx, t, i, (236.0 + 8.0 * (c * 0.8).sin(), (170.0 + swell(84.0, c)) * CP, 0.36));
                watch(q, k, at);
                dress(q, w, Some(cap(own)), move |x| rubber_ring(x, own, 7.0 * (c * 4.0).sin()));
            }
            2 => {
                let (k, w) = Trip { long: (1.2, 0.9), ..Trip::new(0.9, 7.95, 2) }.go(q, cx, t, i, (404.0, (174.0 + swell(144.0, c + 1.0)) * CP, 0.32));
                watch(q, k, at);
                dress(q, w, None, move |x| {
                    x.plate(80.0, 100.0, &[(-34.0, 0.0), (34.0, 0.0), (26.0, 22.0), (-26.0, 22.0)], &tones(own));
                    x.rect(46.0, 100.0, 68.0, 3.0, 0xF6F6F8);
                    x.line_by(58.0, 84.0, 30.0, 76.0, 0xC9921A, 5.0);
                    slab(x, 26.0, 70.0, 7.0, 11.0, &tones(0xC9921A));
                });
            }
            _ => {
                let w = worn(t, 0.8, 7.65, i);
                q.e.x -= 8.0 * w * (1.0 - q.e.joy);
                dress(q, w, Some(cap(own)), |x| {
                    slab(x, 30.0, 74.0, 26.0, 11.0, &tones(0xC9921A));
                    slab(x, 18.0, 71.0, 13.0, 17.0, &tones(0xC9921A));
                    x.rect(17.0, 71.0, 2.0, 17.0, 0x8CC4F2);
                });
            }
        }
    }
    awake(l, t, cx, STAY.1);
}
fn rubber_ring(x: &mut Px, c: C, row: f64) {
    for i in 0..70 {
        let (s, z) = (i as f64 / 70.0 * TAU).sin_cos();
        x.disc(80.0 + z * 36.0, 104.0 + s * 9.0, 6.0, if i / 6 % 2 == 1 { 0xF6F6F8 } else { c });
    }
    for d in [-1.0, 1.0] {
        x.line_by(80.0 + d * 22.0, 100.0, 80.0 + d * 46.0, 112.0 + row, 0xA5663A, 3.0);
        slab(x, 80.0 + d * 50.0 - 4.0, r(110.0 + row), 8.0, 11.0, &tones(0xA5663A));
    }
}
