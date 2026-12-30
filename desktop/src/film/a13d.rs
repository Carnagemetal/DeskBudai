//! Desert Water Hole: a limit is nearly used up. The leader rides a camel past the messages, there's one drop left in the flask,
//! and the oasis ahead is only a mirage. But the camel has a tap in its hump, and soon there's an oasis of their own.

use super::a09::{slab, tune};
use super::a12b::{FACE, Place, SKIN, card_open, dark_face, dress, dressed, gasp, hand, peek, see, sky, speck, trip, with_face};
use super::bits::*;
use super::t06::{blink_waiting, chat_only};
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const PRESS: f64 = 5.0;
/// The tap is turned on.
const TAP: f64 = 5.55;
/// Where the camel's feet are, in squares.
const GROUND: f64 = 184.0;
const TIMBER: C = 0x8A5A2C;
const WATER: C = 0x6AD0E8;
const COAT: C = 0xC88A48;
const SHADE: C = 0x8E5A2C;

pub const SCENE: Scene = Scene {
    id: "A13D",
    name: "Desert Water Hole",
    when: When::Limit,
    len: |_| 9.0,
    wait: Some((4.89, 4.9)),
    read: 0.9,
    sounds: |_| {
        let mut l: Notes = (0..10).map(f64::from).map(|i| (700.0 + i * 440.0, 130.0, 100.0, 90.0, 0.09, Hiss)).collect();
        l.extend(bing_at(0.7, 470.0));
        l.extend([(1900.0, 500.0, 560.0, 120.0, 0.05, Sine), (2700.0, 1500.0, 700.0, 140.0, 0.12, Sine), (2980.0, 2600.0, 900.0, 420.0, 0.08, Hiss)]);
        l.extend(tune(3.75, &[659.0, 698.0, 659.0, 622.0, 659.0], 0.07, 170.0, Sine));
        l.push((5050.0, 900.0, 200.0, 400.0, 0.09, Sine));
        l.extend(pop(PRESS));
        l.extend([(TAP * 1000.0 - 150.0, 300.0, 340.0, 120.0, 0.12, Square), (TAP * 1000.0, 600.0, 1800.0, 1100.0, 0.12, Hiss)]);
        l.extend(tune(5.8, &[523.0, 659.0, 784.0, 1047.0, 1319.0], 0.1, 95.0, Square));
        l
    },
    sample: || Said::new("CLAUDE LIMIT", "One drop left. Fills up at 17:00", &["Use Local AI", "OK"], false),
    paint,
    words,
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        g.notice(14.0, 134.0, 420.0, card_open(t, 0.55, 0.9, PRESS), cx.press(t, PRESS, PRESS + 0.3));
    }),
    ..USUAL
};

/// How far they've come, in squares. While the story waits, they walk on.
fn come(t: f64, cx: &Cx) -> f64 {
    keys(t, &[(0.5, 0.0), (5.4, 105.0)]) + 8.0 * (cx.c - t)
}
/// How much the camel is walking.
fn walking(t: f64) -> f64 {
    keys(t, &[(0.6, 0.0), (0.9, 1.0), (5.1, 1.0), (5.4, 0.0)])
}
/// The time the riders bob by: the story's own, till that has waited a little; then the clock. (Those who watch them see them as
/// they were a moment before, and that's a moment of the story.)
fn bob(t: f64, cx: &Cx) -> f64 {
    ((t + (cx.c - t - 0.4).max(0.0)) * 14.0).sin() * walking(t)
}
/// Where the camel's middle is, in squares.
fn camel_x(t: f64) -> f64 {
    54.0 + keys(t, &[(3.7, 0.0), (4.9, 8.0)])
}
fn comes_in(t: f64) -> f64 {
    camel_x(t) - 90.0 * (1.0 - keys(t, &[(0.45, 0.0), (1.15, 1.0)]))
}

/// The messages are boards at the side of the way, half sunk in the sand.
fn words(t: f64, cx: &Cx, g: &mut G) {
    for i in 0..4 {
        let n = i as f64;
        let k = keys(t, &[(0.25 + n * 0.04, 0.0), (1.0 + n * 0.04, 1.0)]);
        let back = keys(t, &[(7.35 + n * 0.05, 0.0), (7.85 + n * 0.05, 1.0)]);
        if t < 7.2 && i == 0 {
            g.with(|g| {
                g.alpha(1.0 - k * 1.6);
                g.msg(0);
            });
        } else if t < 7.2 && g.has(i) {
            let (x, y, lean) = [(300.0, 372.0, 0.12), (190.0, 384.0, -0.1), (440.0, 366.0, 0.09)][i - 1];
            let from = g.place(i).1;
            g.with(|g| {
                g.alpha(1.0 - keys(t, &[(6.9, 0.0), (7.2, 1.0)]));
                if k >= 1.0 {
                    g.only(-20.0, TOP, 500.0, y + 26.0 - TOP);
                }
                g.shift(mix(0.0, x - come(t, cx) * CP * 0.8, k), mix(from, y, k));
                g.turn(lean * k);
                g.with(|g| {
                    g.alpha(k);
                    g.round(-6.0, -6.0, 196.0, 56.0, 6.0, Some(0x4A3A48), Some((0xC89A5A, 3.0)));
                    if k < 1.0 {
                        // (its legs, till they're in the sand)
                        g.rect(20.0, 48.0, 8.0, 26.0, TIMBER);
                        g.rect(150.0, 48.0, 8.0, 26.0, TIMBER);
                    }
                });
                let s = mix(1.0, (182.0 / g.reach(i).max(1.0)).min(0.52), k);
                g.scale(s, s);
                g.shift(0.0, -from);
                g.msg(i);
                if k > 0.6 {
                    // (dusty)
                    g.alpha(0.16 * (k - 0.6) / 0.4);
                    g.round(-8.0, from - 10.0, 360.0, 104.0, 8.0, Some(0xF0C880), None);
                }
            });
        }
        g.with(|g| {
            g.alpha(back);
            g.msg(i);
        });
    }
}

// ---- the desert
fn air() -> Rc<Pic> {
    pic("a13d air", SW, SH, (0.0, 0.0), |x| {
        sky(x, 44, 150, &[0x3FA0D8, 0x7CC4E4, 0xC8E4E0, 0xFBEEC4, 0xFFE6A0]);
        x.disc(80.0, 60.0, 17.0, 0xFFF3C0);
        x.disc(80.0, 60.0, 13.0, 0xFFFBE8);
        x.glow(80.0, 60.0, 46, 0xFFF8D8, 0.8);
    })
}
/// A row of dunes: how low it is, how high its hills are and how wide, where it starts, and its colours from the light side.
fn dunes(x: &mut Px, come: f64, low: f64, high: f64, wide: f64, from: f64, c: [C; 4]) {
    for i in 0..SW {
        let u = (i as f64 + come) / wide + from;
        let top = low - high * (0.5 + 0.5 * u.sin()) - high * 0.3 * (u * 2.3 + 1.0).sin();
        for j in r(top) as i32..190 {
            let v = j as f64 - top;
            let k = (1.0 - u.cos()) * 0.85 + v / 45.0 + (bay(i, j) / 16.0 - 0.5) * 0.9;
            x.dot(i as f64, j as f64, if v < 1.0 { c[0] } else if k < 0.7 { c[1] } else if k < 1.6 { c[2] } else { c[3] });
        }
    }
}
/// A pool with palms, grown this much.
fn oasis(x: &mut Px, px: f64, y: f64, k: f64) {
    x.oval(px, y, 26.0 * k, 5.0, 0x2F8AC0);
    x.oval(px, y - 1.0, 24.0 * k, 4.0, WATER);
    x.rect(px - 10.0, y - 2.0, 12.0, 1.0, 0xFFFFFF);
    for (a, h, lean) in [(-18.0, 30.0, -3.0), (-9.0, 38.0, 4.0), (17.0, 32.0, 5.0)] {
        let mut i = 0.0;
        while i < h * k {
            x.rect(px + a + lean * (i / h) * (i / h), y - 2.0 - i, 3.0 - i / h, 1.0, if i % 4.0 == 0.0 { 0x6E4424 } else { 0xA8703A });
            i += 1.0;
        }
        if k > 0.8 {
            for q in 0..6 {
                let (s, c) = (-2.9 + q as f64 * 0.55).sin_cos();
                for i in 0..13 {
                    let i = i as f64;
                    x.disc(px + a + lean + 1.0 + c * i, y - 2.0 - h + s * i * 0.55 + i * i * 0.05, 1.7 - i * 0.09, if q % 2 == 1 { 0x2F7A4A } else { 0x5CB85A });
                }
            }
        }
    }
}
/// The oasis ahead that isn't there, swimming in the heat.
fn mirage(b: &mut Px, t: f64, now: f64) {
    let k = keys(t, &[(3.5, 0.0), (4.0, 1.0), (4.95, 1.0), (5.35, 0.0)]);
    if k <= 0.0 {
        return;
    }
    let (mut l, mut n) = (Px::new(SW, SH), Px::new(SW, SH));
    oasis(&mut l, 124.0, 140.0, 1.0);
    for j in 88..148 {
        let j = j as f64;
        n.with(|n| {
            n.only(0.0, j, 160.0, 1.0);
            n.show(&l, r(1.2 * (j * 0.3 + now * 6.0).sin() * (1.0 + 3.0 * (1.0 - k))), 0.0);
        });
    }
    let x = r(121.0 + 1.5 * (now * 4.0).sin());
    slab(&mut n, x - 18.0, 91.0, 37.0, 10.0, &tones(0xF7F0DC));
    n.words("NOT YET", x, 93.0, 1.0, 0x8E4A2C, None, flat);
    n.thin(k);
    b.show(&n, 0.0, 0.0);
}
/// A camel with two humps, facing right, its feet here; the rider sits between them.
fn camel(x: &mut Px, px: f64, y: f64, now: f64, walk: f64) {
    let a = now * 7.0;
    let leg = |x: &mut Px, at: f64, late: f64, c: C| {
        let (u, up) = (walk * (a + late).sin() * 6.0, walk * (a + late).cos().max(0.0) * 3.0);
        x.line_by(px + at, y - 26.0, px + at + u * 0.5, y - 13.0 - up, c, 5.0);
        x.line_by(px + at + u * 0.5, y - 13.0 - up, px + at + u, y - 3.0 - up, c, 3.0);
        slab(x, r(px + at + u - 3.0), r(y - 4.0 - up), 7.0, 4.0, &tones(SHADE));
    };
    leg(x, -19.0, 0.0, SHADE);
    leg(x, 16.0, 2.4, SHADE);
    let tail = (now * 4.0).sin() * 2.0;
    x.line_by(px - 29.0, y - 40.0, px - 33.0, y - 26.0 + tail, SHADE, 2.0);
    x.disc(px - 33.0, y - 25.0 + tail, 2.4, 0x5A3418);
    x.oval(px, y - 33.0, 28.0, 12.0, SHADE);
    x.oval(px - 0.5, y - 34.0, 27.0, 11.0, COAT);
    for q in [-17.0, 15.0] {
        x.plate(r(px + q), y - 40.0, &[(-12.0, 4.0), (-8.0, -10.0), (-2.0, -16.0), (3.0, -15.0), (9.0, -8.0), (13.0, 4.0)], &tones(COAT));
        x.rect(px + q - 4.0, y - 57.0, 7.0, 3.0, SHADE);
    }
    leg(x, -13.0, 3.1, COAT);
    leg(x, 22.0, 5.5, COAT);
    // neck and head
    let nod = (a * 2.0).sin() * walk;
    for i in 0..=16 {
        let u = i as f64 / 16.0;
        x.disc(px + 25.0 + u * 13.0 + 4.0 * (u * 3.0).sin(), y - 36.0 + 9.0 * (u * PI).sin() - u * 19.0 + nod, 5.0 - 1.6 * u, COAT);
    }
    let (hx, hy) = (px + 42.0, y - 58.0 + nod);
    x.plate(r(hx), r(hy), &[(-7.0, -5.0), (4.0, -7.0), (13.0, -3.0), (16.0, 2.0), (13.0, 7.0), (-4.0, 6.0), (-8.0, 1.0)], &tones(COAT));
    x.rect(hx + 4.0, hy + 3.0 + if (now * 6.0).sin() > 0.0 { 1.0 } else { 0.0 }, 11.0, 1.0, SHADE);
    x.plate(r(hx - 5.0), r(hy - 6.0), &[(-3.0, 1.0), (-2.0, -6.0), (2.0, 0.0)], &tones(COAT));
    x.disc(hx + 4.0, hy - 1.5, 1.8, 0xFFFFFF);
    x.rect(hx + 4.0, hy - 2.0, 2.0, 2.0, 0x1A1016);
    x.rect(hx + 1.0, hy - 4.0, 6.0, 2.0, 0xA86E38);
    // the saddle cloth
    x.plate(r(px), y - 41.0, &[(-12.0, -2.0), (10.0, -2.0), (14.0, 13.0), (-15.0, 13.0)], &tones(0x8E2A5A));
    x.rect(px - 14.0, y - 31.0, 28.0, 2.0, 0xFFC740);
    x.rect(px - 13.0, y - 37.0, 26.0, 1.0, 0x40D6BF);
    for i in (-14..14).step_by(4) {
        x.rect(px + i as f64, y - 28.0, 2.0, 3.0, 0xFFC740);
    }
}
/// The tap in its hump, and what comes out of it.
fn tap(m: &mut Px, t: f64, px: f64) {
    let k = keys(t, &[(5.2, 0.0), (5.45, 1.0)]);
    if k <= 0.0 {
        return;
    }
    let (x, y) = (px + 18.0, GROUND - 46.0);
    slab(m, r(x - 2.0), y - 3.0, 14.0 * k, 5.0, &tones(0xC9921A));
    m.rect(x + 3.0, y - 7.0, 3.0, 5.0, 0xC9921A);
    let turn = if t > TAP - 0.15 { ((t - TAP + 0.15) / 0.2).min(1.0) * TAU } else { 0.0 };
    let w = turn.cos().abs();
    m.rect(x + 4.0 - 4.0 * w, y - 9.0, 8.0 * w + 1.0, 2.0, 0xE2384A);
    m.plate(r(px + 15.0), GROUND - 38.0, &[(-10.0, 0.0), (12.0, 0.0), (12.0, 9.0), (-10.0, 9.0)], &tones(0xF7F0DC));
    m.words("LOCAL", px + 16.0, GROUND - 36.0, 1.0, 0x2F7AA8, None, flat);
    if t <= TAP {
        return;
    }
    let u = cl((t - TAP) / 0.4);
    let mut i = 0.0;
    while i < 60.0 * u {
        let q = i / 60.0;
        m.disc(x + 12.0 + q * 28.0, y + q * q * 50.0 - 6.0 * q, 2.4, if i % 3.0 == r(t * 20.0) % 3.0 { 0xFFFFFF } else { WATER });
        i += 1.0;
    }
    let grown = keys(t, &[(TAP + 0.3, 0.0), (TAP + 1.1, 1.0)]);
    if grown > 0.0 {
        oasis(m, px + 58.0, GROUND + 1.0, grown);
    }
    if u >= 1.0 {
        for i in (0..12).map(f64::from) {
            let v = (t * 2.0 + rnd(i)) % 1.0;
            m.rect(x + 40.0 + (rnd(i + 3.0) - 0.5) * 26.0 * v, GROUND - 1.0 - 14.0 * (v * PI).sin(), 1.0, 2.0, 0xC8F0FA);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.15, 0.0), (0.7, 1.0), (7.1, 1.0), (7.65, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let (b, m, far, now) = (&mut l.b, &mut l.m, come(t, cx), cx.c);
    b.stamp(&air(), 0.0, 0.0);
    dunes(b, far * 0.25, 126.0, 9.0, 34.0, 1.0, [0xFBE6B0, 0xEFD090, 0xE0B874, 0xCFA05E]);
    mirage(b, t, now);
    dunes(b, far * 0.55, 146.0, 8.0, 27.0, 3.0, [0xF9DC98, 0xEBC47A, 0xD9A95C, 0xC29046]);
    dunes(m, far * 0.8, 166.0, 7.0, 31.0, 5.0, [0xF6D58A, 0xEBC070, 0xD9A654, 0xC08A40]);
    for i in (0..30).map(f64::from) {
        m.rect((rnd(i) * 190.0 - far * 0.9).rem_euclid(190.0) - 10.0, 172.0 + rnd(i + 3.0) * 16.0, 4.0, 1.0, 0xC89A50);
    }
    let x = comes_in(t);
    m.oval(x, GROUND + 1.0, 34.0, 3.0, 0xA87A38);
    camel(m, x, GROUND, now, walking(t));
    // one drop, and what becomes of it
    if t > 2.62 && t < 3.0 {
        let u = (t - 2.62) / 0.38;
        m.oval(x + 27.0, 102.0 + u * u * 78.0, 1.8, 2.6, WATER);
    }
    if t > 2.98 && t < 3.7 {
        m.steam(t, 2.98, (x + 27.0, 180.0), (2.0, -16.0), 0.7, 7, [0xFFFFFF, 0xE8E0D0], 3.0);
    }
    tap(m, t, x);
    // the air shimmers
    for i in (0..4).map(f64::from) {
        let o = now * 1.5 + i;
        for q in (0..9).map(f64::from) {
            speck(b, (q * 21.0 + o * 9.0) % 170.0 - 5.0, 90.0 + i * 17.0 + 1.5 * (q + o * 3.0).sin(), 0xFFFFFF, 0.5);
        }
    }
    for x in [b, m] {
        chat_only(x);
        x.thin(on);
    }
}

// ---- who's there
fn sun_helmet(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 66.0, &[(-17.0, 0.0), (-16.0, -11.0), (-8.0, -18.0), (8.0, -18.0), (16.0, -11.0), (17.0, 0.0)], &t);
    x.plate(80.0, 68.0, &[(-26.0, 2.0), (-18.0, -4.0), (18.0, -4.0), (26.0, 2.0), (18.0, 1.0), (-18.0, 1.0)], &t);
    x.rect(64.0, 61.0, 32.0, 3.0, dark(c, 0.4));
    x.disc(80.0, 48.0, 2.5, light(c, 0.3));
}
/// A leather flask, tipped over this far.
fn flask(x: &mut Px, turn: f64) {
    x.with(|x| {
        x.shift(118.0, 84.0);
        x.turn(turn);
        x.plate(0.0, 4.0, &[(-8.0, -7.0), (8.0, -7.0), (10.0, 6.0), (7.0, 13.0), (-7.0, 13.0), (-10.0, 6.0)], &tones(0xA8703A));
        slab(x, -4.0, -10.0, 8.0, 7.0, &tones(0xC6CDE6));
        x.disc(0.0, 6.0, 4.0, COAT);
    });
    hand(x, 111.0, 92.0, SKIN);
}
fn parasol(x: &mut Px, c: C) {
    x.line_by(108.0, 122.0, 108.0, 40.0, TIMBER, 2.0);
    for i in -26i32..27 {
        let h = 15.0 * (1.0 - (i as f64 / 27.0).powi(2)).sqrt();
        x.rect(100.0 + i as f64, 44.0 - h, 1.0, h, if (i + 27) / 9 % 2 == 1 { c } else { 0xFFFFFF });
    }
    hand(x, 108.0, 104.0, SKIN);
}
/// It's buried in the sand with only a periscope out; later it has a rubber ring.
fn buried(x: &mut Px, t: f64, c: C) {
    if t < 5.75 {
        x.oval(80.0, 124.0, 40.0, 20.0, 0xC08A40);
        x.oval(79.0, 122.0, 38.0, 19.0, 0xEBC070);
        slab(x, 104.0, 72.0, 8.0, 40.0, &tones(0xC6CDE6));
        slab(x, 100.0, 64.0, 14.0, 9.0, &tones(0x8A93A8));
        x.rect(99.0, 66.0, 3.0, 5.0, WATER);
    } else {
        x.oval(80.0, 122.0, 30.0, 9.0, c);
        x.oval(80.0, 120.0, 28.0, 7.0, light(c, 0.4));
    }
}
/// A paper fan, and drops of sweat.
fn fan(x: &mut Px, t: f64, now: f64, n: f64, c: C) {
    x.with(|x| {
        x.shift(108.0, 112.0);
        x.turn(if t < 5.6 { (now * 12.0 + n).sin() * 0.4 } else { 0.1 });
        x.line_by(0.0, 0.0, 0.0, -12.0, TIMBER, 2.0);
        for j in 0..16 {
            let w = 2.0 + j as f64 * 0.75;
            x.rect(-w, -12.0 - j as f64, 2.0 * w, 1.0, if j % 4 < 2 { c } else { 0xFFFFFF });
        }
    });
    hand(x, 108.0, 110.0, SKIN);
    if t < 5.4 {
        for j in 0..2 {
            let u = (now * 0.9 + j as f64 / 2.0 + n * 0.3) % 1.0;
            x.oval(56.0 - u * 5.0, 68.0 + u * 26.0, 2.0, 3.0, 0x7FC8F8);
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    // (up onto the camel, and home again)
    let (k, back, h) = (keys(t, &[(0.35, 0.0), (1.3, 1.0)]), keys(t, &[(6.6, 0.0), (8.1, 1.0)]), cx.home);
    let ride = Spot { x: camel_x(t) * CP, y: 352.0 + 4.0 * bob(t, cx), s: 0.46 };
    let way = |a: f64, b: f64| mix(mix(a, b, k), a, back);
    let p = Spot { x: way(h.x, ride.x), y: way(h.y, ride.y), s: way(h.s, ride.s) };
    let drinks = keys(t, &[(2.0, 0.0), (2.35, 1.0), (2.95, 1.0), (3.2, 0.0)]);
    e.open *= 1.0 - 0.35 * keys(t, &[(1.3, 0.0), (1.6, 1.0), (1.9, 1.0), (2.1, 0.0)]);
    e.y -= 8.0 * drinks;
    see(&mut e, p, p.x + 60.0, 500.0, keys(t, &[(2.65, 0.0), (2.75, 1.0), (3.4, 1.0), (3.6, 0.0)]));
    gasp(&mut e, keys(t, &[(3.75, 0.0), (3.95, 1.2), (5.0, 1.2), (5.2, 0.0)]));
    see(&mut e, p, 350.0, 360.0, keys(t, &[(3.7, 0.0), (3.9, 1.0), (5.05, 1.0), (5.2, 0.0)]));
    see(&mut e, p, p.x + 60.0, 430.0, keys(t, &[(5.2, 0.0), (5.4, 1.0), (6.0, 1.0), (6.1, 0.0)]));
    e.blink(t, 5.12);
    e.blink(t, 1.75);
    blink_waiting(&mut e, t, cx, 4.9);
    e.joyful(t, 5.75, 7.8, 6.0);
    let (w, holds) = (dressed(t, 1.05, 6.7, 0), dressed(t, 1.85, 3.2, 0));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| dark_face(x, &e, w, FACE)));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| sun_helmet(x, 0xE8D3A0));
        if holds > 0.0 {
            thinned(x, holds, |x| flask(x, 2.3 * drinks));
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    const ON: (f64, f64) = (0.7, 6.65);
    let now = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let w = dressed(t, ON.0, ON.1, i);
        let (held, holds): (f64, Art) = match i {
            0 => {
                // (it rides behind, under a parasol)
                let place = Place { x: (comes_in(t) * CP - 94.0).max(30.0), y: 368.0 + 3.0 * bob(t, cx), s: 0.32, go: 0.6, back: 6.55 };
                let (k, held) = trip(q, cx, i, t, &place, ON);
                q.e.open *= 1.0 - 0.4 * keys(t, &[(1.6, 0.0), (2.0, 1.0), (3.7, 1.0), (3.9, 0.0)]);
                peek(q, 350.0, 330.0, k * keys(t, &[(3.8, 0.0), (4.0, 1.0), (5.0, 1.0), (5.2, 0.0)]));
                gasp(&mut q.e, bump(t, 3.75, 4.6));
                q.e.joyful(t, 5.7, 6.6, 5.0);
                (held, Box::new(move |x| parasol(x, c)))
            }
            1 => {
                let (k, held) = trip(q, cx, i, t, &Place { x: 396.0, y: 492.0, s: 0.32, go: 0.75, back: 6.5 }, ON);
                q.e.x -= 6.0 * k;
                peek(q, 200.0, 420.0, k * 0.7);
                gasp(&mut q.e, bump(t, 5.05, 5.6));
                q.y -= 10.0 * keys(t, &[(5.7, 0.0), (6.0, 1.0)]) * k;
                q.e.joyful(t, 5.9, 6.6, 5.0);
                (held, Box::new(move |x| buried(x, t, c)))
            }
            _ => {
                q.e.open *= 1.0 - 0.35 * keys(t, &[(1.6, 0.0), (2.0, 1.0), (5.2, 1.0), (5.4, 0.0)]);
                q.e.joyful(t, 5.8, 6.7, 5.0);
                (w, Box::new(move |x| fan(x, t, now, i as f64, c)))
            }
        };
        with_face(q, held);
        dress(q, w, held, i == 1, move |x| sun_helmet(x, c), holds);
    }
}
