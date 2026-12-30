//! Titan Lift: an old chat is opened again. Blast doors shut over the box and flash ALERT; behind them the leader climbs into a
//! giant, rides the lift up, and presses every message into its place from below. One of the others waves it in with light wands,
//! one rides along in a safety vest, and the rest turn the wheels.

use super::bits::bing;
use super::t01::{SKIN, WEAR, boom, chat_only, cut, field_row, fits, hat_drop, lane, paw, sit, steps, upto};
use super::*;
use crate::grp::update::Noise::*;
use std::rc::Rc;

/// The doors part; the giant is boarded, goes up, and stops at the top; it leaves.
const OPEN: f64 = 1.95;
const DOCK: f64 = 2.8;
const RIDE: f64 = 2.95;
const ARRIVE: f64 = 4.2;
const LEAVE: f64 = 7.0;
/// When it lifts each message, and how far down their lower edges are.
const LIFTS: [f64; 4] = [4.4, 5.1, 5.75, 6.4];
const EDGES: [f64; 4] = [184.0, 264.0, 330.0, 410.0];
/// A square of the giant, in the box's units.
const BIG: f64 = 3.75;
const ORANGE: C = 0xFF7A3C;
const STRIPE: C = 0xF0A030;
const NIGHT: C = 0x16080A;

pub const SCENE: Scene = Scene {
    id: "T4",
    name: "Titan Lift",
    when: When::Old,
    len: |_| 8.8,
    sounds,
    paint,
    words: |t, _, g| {
        for (i, a) in LIFTS.iter().enumerate().filter(|a| t >= a.1 - 0.12) {
            g.with(|g| {
                g.shift(0.0, below(t, *a));
                g.msg(i);
            });
        }
    },
    actor,
    team: Some(team),
    mid: Some(giant),
    shake: |t| [0.78, DOCK, ARRIVE].into_iter().chain(LIFTS.map(|a| a + 0.22)).map(|a| jolt(t, a, 2.6, 9.0)).sum::<f64>() + if riding(t) { 0.7 } else { 0.0 },
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(300.0, 300.0, 120.0, 420.0, 0.14, Hiss), (1950.0, 120.0, 300.0, 600.0, 0.18, Hiss), (2050.0, 60.0, 90.0, 750.0, 0.2, Square), (6950.0, 300.0, 110.0, 600.0, 0.16, Hiss)];
    for i in upto(2.0) {
        l.extend([(850.0 + i * 640.0, 740.0, 740.0, 300.0, 0.1, Square), (1170.0 + i * 640.0, 932.0, 932.0, 260.0, 0.1, Square)]);
    }
    l.extend(upto(8.0).map(|i| (2950.0 + i * 150.0, 80.0 + i * 5.0, 78.0 + i * 5.0, 150.0, 0.12, Square)));
    l.extend([3300.0, 3620.0, 3950.0].map(|a| (a, 1300.0, 300.0, 130.0, 0.12, Hiss)));
    for (a, loud) in [(0.78, 0.3), (DOCK, 0.3), (ARRIVE, 0.2)].into_iter().chain(LIFTS.map(|a| (a + 0.22, 0.26))) {
        l.extend(boom(a, loud));
    }
    l.extend(LIFTS.iter().enumerate().map(|(i, a)| (a * 1000.0 + 260.0, 784.0 + i as f64 * 130.0, 784.0 + i as f64 * 130.0, 120.0, 0.1, Square)));
    l.extend(bing(7.75));
    l
}
fn riding(t: f64) -> bool {
    t > RIDE && t < ARRIVE
}
/// The warning lamps are lit just now.
fn flash(t: f64) -> bool {
    t > 0.8 && (t - 0.85) % 0.64 < 0.36
}
/// How far a message that's lifted at `a` still is below its place.
fn below(t: f64, a: f64) -> f64 {
    keys(t, &[(a - 0.12, 190.0), (a + 0.24, 0.0)])
}
/// How far down the giant's eyes are.
fn eyes_at(t: f64) -> f64 {
    keys(t, &[(2.05, 840.0), (DOCK, 470.0), (RIDE, 470.0), (ARRIVE, 288.0), (4.75, 288.0), (5.05, 372.0), (5.45, 372.0), (5.7, 434.0), (6.1, 434.0), (6.35, 512.0), (6.95, 512.0), (7.55, 720.0)])
}
/// How far the shaft has gone by.
fn shaft(t: f64) -> f64 {
    420.0 * ease((t - 2.0) / 2.25) - 250.0 * ease((t - 4.6) / 3.0)
}
/// How far down the giant's palms are, in squares.
fn palms(t: f64) -> f64 {
    let mut v = 205.0;
    for (i, a) in LIFTS.into_iter().enumerate().filter(|a| t > a.1 - 0.12) {
        v = if t < a + 0.3 { (EDGES[i] + below(t, a)) / CP } else { mix(EDGES[i] / CP, 205.0, ease((t - a - 0.3) / 0.25)) };
    }
    v
}

// ---- the giant and the machinery
fn titan() -> Rc<Pic> {
    let (plate, steel, black, glow) = (tones(0xC9CEDC), tones(0x6A7086), tones(0x30364A), tones(ORANGE));
    pic("t4titan", 130, 130, (65.0, 32.0), |x| {
        // the arms, the neck and the body
        x.plates(0.0, 0.0, &[(26.0, 18.0), (33.0, 2.0), (41.0, 2.0), (43.0, 22.0)], &steel);
        x.plates(0.0, 0.0, &[(33.0, 2.0), (41.0, 2.0), (41.5, 6.0), (32.0, 6.0)], &glow);
        x.plate(0.0, 0.0, &[(-13.0, 14.0), (13.0, 14.0), (18.0, 32.0), (-18.0, 32.0)], &black);
        for i in upto(4.0) {
            x.rect(-10.0, 18.0 + i * 3.0, 20.0, 1.0, 0x12151F);
        }
        x.plates(0.0, 0.0, &[(0.0, 28.0), (22.0, 28.0), (40.0, 44.0), (40.0, 96.0), (0.0, 96.0)], &black);
        x.plates_by(0.0, 0.0, &[(9.0, 20.0), (24.0, 14.0), (30.0, 24.0), (22.0, 36.0), (10.0, 30.0)], &plate, 0.5, 0.4);
        x.plates(0.0, 0.0, &[(11.0, 22.0), (22.0, 17.0), (25.0, 21.0), (13.0, 27.0)], &steel);
        x.plates_by(0.0, 0.0, &[(24.0, 24.0), (34.0, 19.0), (46.0, 24.0), (50.0, 38.0), (46.0, 50.0), (30.0, 48.0), (23.0, 38.0)], &plate, 0.5, 0.35);
        x.plates(0.0, 0.0, &[(28.0, 44.0), (46.0, 46.0), (45.0, 53.0), (30.0, 53.0)], &steel);
        x.plates(0.0, 0.0, &[(34.0, 26.0), (42.0, 28.0), (42.0, 31.0), (34.0, 29.0)], &glow);
        x.plates_by(0.0, 0.0, &[(0.0, 34.0), (12.0, 32.0), (24.0, 40.0), (21.0, 58.0), (0.0, 62.0)], &plate, 0.5, 0.3);
        x.plates(0.0, 0.0, &[(10.0, 37.0), (20.0, 42.0), (19.0, 48.0), (10.0, 45.0)], &black);
        x.plate(0.0, 0.0, &[(-7.0, 40.0), (7.0, 40.0), (9.0, 50.0), (0.0, 57.0), (-9.0, 50.0)], &steel);
        x.plate(0.0, 0.0, &[(-4.0, 43.0), (4.0, 43.0), (5.0, 49.0), (0.0, 53.0), (-5.0, 49.0)], &glow);
        x.plates(0.0, 0.0, &[(0.0, 63.0), (18.0, 60.0), (15.0, 96.0), (0.0, 96.0)], &steel);

        // the head, open where the eyes are
        x.plate(0.0, 0.0, &[(-18.0, -12.0), (18.0, -12.0), (20.0, 2.0), (13.0, 16.0), (-13.0, 16.0), (-20.0, 2.0)], &tones(0x0A0D18));
        x.plates_by(0.0, 0.0, &[(0.0, -27.0), (8.0, -25.0), (17.0, -16.0), (21.0, -5.0), (14.0, -9.0), (5.0, -7.0), (0.0, -2.0)], &plate, 0.5, 0.3);
        x.plate(0.0, 0.0, &[(-2.5, -27.0), (2.5, -27.0), (2.5, -6.0), (0.0, -1.0), (-2.5, -6.0)], &glow);
        x.plates(0.0, 0.0, &[(21.0, -6.0), (25.0, -1.0), (23.0, 12.0), (14.0, 20.0), (11.0, 17.0), (17.0, 9.0), (18.0, 0.0)], &plate);
        x.plates(0.0, 0.0, &[(22.0, -3.0), (27.0, 1.0), (25.0, 9.0), (22.0, 8.0)], &steel);
        x.plate(0.0, 0.0, &[(-11.0, 12.0), (11.0, 12.0), (13.0, 17.0), (7.0, 23.0), (-7.0, 23.0), (-13.0, 17.0)], &plate);
        for i in upto(3.0) {
            x.rect(-6.0 + i, 15.0 + i * 2.0, 12.0 - i * 2.0, 1.0, 0x12151F);
        }
    })
}
/// One of its hands, palm up.
fn palm() -> Rc<Pic> {
    let (plate, steel, black, glow) = (tones(0xC9CEDC), tones(0x6A7086), tones(0x30364A), tones(ORANGE));
    pic("t4palm", 50, 70, (25.0, 8.0), |x| {
        x.plate(0.0, 0.0, &[(-7.0, 8.0), (7.0, 8.0), (9.0, 60.0), (-9.0, 60.0)], &black);
        x.plate_by(0.0, 0.0, &[(-10.0, 22.0), (10.0, 22.0), (11.0, 60.0), (-11.0, 60.0)], &plate, 0.5, 0.3);
        x.plate(0.0, 0.0, &[(-8.0, 28.0), (8.0, 28.0), (8.0, 32.0), (-8.0, 32.0)], &glow);
        x.plate(0.0, 0.0, &[(-15.0, 2.0), (15.0, 2.0), (12.0, 10.0), (-12.0, 10.0)], &steel);
        for i in upto(4.0) {
            x.plate(-15.0 + i * 8.0, 0.0, &[(0.0, -1.0), (7.0, -1.0), (7.0, 5.0), (0.0, 5.0)], &plate);
        }
    })
}
/// Slanting warning stripes, each this wide.
fn stripes(x: &mut Px, px: f64, py: f64, (w, h): (i32, i32), wide: i32) {
    for j in 0..h {
        for i in 0..w {
            x.dot(px + i as f64, py + j as f64, if (i + j) % (wide * 2) < wide { STRIPE } else { NIGHT });
        }
    }
}
/// Both doors, shut, with their sign and lamps on or off.
fn doors(on: bool) -> Rc<Pic> {
    pic(&format!("t4door{on}"), 160, 145, (0.0, 0.0), |x| {
        for px in [0.0, 80.0] {
            x.rect(px, 0.0, 80.0, 145.0, 0x4A5371);
            for j in 0..145 {
                for i in (0..80).filter(|i| bay(*i, j) / 16.0 < j as f64 / 145.0 * 0.5) {
                    x.dot(px + i as f64, j as f64, 0x3C4460);
                }
            }
            for (y, h) in [(6.0, 30.0), (106.0, 32.0)] {
                x.plate_by(px + 6.0, y, &[(4.0, 0.0), (64.0, 0.0), (68.0, 4.0), (68.0, h - 4.0), (64.0, h), (4.0, h), (0.0, h - 4.0), (0.0, 4.0)], &tones(0x5A648A), 0.5, 0.4);
                for j in upto(4.0) {
                    x.rect(px + 16.0, y + 8.0 + j * 4.0, 48.0, 1.0, 0x2A3048);
                }

                for (a, b) in [(4.0, 4.0), (63.0, 4.0), (4.0, h - 6.0), (63.0, h - 6.0)] {
                    x.rect(px + 6.0 + a, y + b, 2.0, 2.0, 0xA6B0D0);
                }
            }
            stripes(x, px, 40.0, (80, 8), 7);
            stripes(x, px, 94.0, (80, 8), 7);
            for (y, c) in [(39.0, 0x8A95B8), (48.0, 0x1A2034), (93.0, 0x8A95B8), (102.0, 0x1A2034)] {
                x.rect(px, y, 80.0, 1.0, c);
            }
        }
        let edge = if on { ORANGE } else { 0x5A2A20 };
        x.rect(16.0, 51.0, 128.0, 40.0, 0x1A1420);
        x.rect(18.0, 53.0, 124.0, 36.0, if on { 0x4A1410 } else { 0x241018 });
        x.rect(18.0, 53.0, 124.0, 1.0, edge);
        x.rect(18.0, 88.0, 124.0, 1.0, edge);
        x.words("ALERT", 80.0, 59.0, 5.0, if on { 0xFFD0A0 } else { 0xA84A2C }, Some(if on { 0xC8401C } else { 0x140A10 }), flat);
        for px in [8.0, 152.0] {
            x.rect(px - 5.0, 66.0, 10.0, 10.0, 0x23262C);
            x.disc(px, 71.0, 4.0, if on { 0xFF6A3C } else { 0x5A1A14 });
            if on {
                x.disc(px - 1.0, 70.0, 2.0, 0xFFE0B0);
            }
        }
        x.rect(79.0, 0.0, 1.0, 145.0, 0x0B0E1A);
        x.rect(80.0, 0.0, 1.0, 145.0, 0x8A95B8);
        for j in steps(0.0, 145.0, 12.0) {
            if j < 40.0 || j > 94.0 {
                x.rect(if j % 24.0 != 0.0 { 80.0 } else { 75.0 }, j, 5.0, 6.0, 0x2A3048);
            }
        }
    })
}
/// The walls of the shaft, going by, and the rails on both sides.
fn walls(b: &mut Px, t: f64) {
    let by = shaft(t);
    b.rect(0.0, 44.0, 160.0, 145.0, 0x0B0E1A);
    for j in steps(-1.0, 8.0, 1.0) {
        let y = 44.0 + ((j * 24.0 + by) % 168.0 + 168.0) % 168.0 - 24.0;
        for px in [14.0, 58.0, 102.0] {
            b.rect(px, y, 42.0, 22.0, 0x161D31);
            b.rect(px, y, 42.0, 1.0, 0x26304E);
            b.rect(px, y + 21.0, 42.0, 1.0, 0x0F1424);
            for q in upto(3.0) {
                b.rect(px + 6.0, y + 6.0 + q * 4.0, 30.0, 1.0, 0x0F1424);
            }
        }
        b.rect(56.0, y + 8.0, 2.0, 5.0, ORANGE);
        b.rect(101.0, y + 8.0, 2.0, 5.0, ORANGE);
    }
    for px in [6.0, 154.0] {
        b.rect(px - 5.0, 44.0, 10.0, 145.0, 0x39425F);
        b.rect(px - 5.0, 44.0, 1.0, 145.0, 0x6B7698);
        b.rect(px - 1.0, 44.0, 2.0, 145.0, 0x232C47);
        for j in steps(-1.0, 20.0, 1.0) {
            b.rect(px - 5.0, 36.0 + ((j * 8.0 + by) % 160.0 + 160.0) % 160.0, 10.0, 2.0, 0x232C47);
        }
    }
}
/// Three gates that part above the lift and slide away below it.
fn gates(f: &mut Px, t: f64) {
    for a in [3.02, 3.34, 3.66] {
        let y = 20.0 + (shaft(t) - shaft(a)) * 1.35;
        if t < a || t > ARRIVE + 0.4 || y > 200.0 {
            continue;
        }
        let w = 80.0 * (1.0 - ease((t - a - 0.02) / 0.2)) + 9.0;
        for x in [w - 80.0, 160.0 - w] {
            f.rect(x, y, 80.0, 16.0, 0x4A5371);
            f.rect(x, y, 80.0, 1.0, 0xA6B0D0);
            f.rect(x, y + 15.0, 80.0, 1.0, 0x1A2034);
            stripes(f, x, y + 11.0, (80, 4), 5);
        }
    }
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    if !(0.25..=8.2).contains(&t) {
        return;
    }
    if t > 0.8 {
        walls(&mut l.b, t);
        if riding(t) {
            // sparks off the rails
            for i in upto(30.0) {
                let u = (t * 2.4 + rnd(i)) % 1.0;
                let s = if i % 2.0 != 0.0 { 1.0 } else { -1.0 };
                l.m.rect((if s < 0.0 { 10.0 } else { 150.0 }) - s * u * 18.0 * rnd(i + 4.0), 184.0 - 120.0 * rnd(i + 8.0) + u * u * 50.0, 1.0, 2.0, if i % 3.0 != 0.0 { 0xFFE08A } else { 0xFFFFFF });
            }
        }
        l.b.thin(1.0 - ease((t - LEAVE) / 0.9));
    }
    gates(&mut l.f, t);
    let py = palms(t);
    if py < 200.0 && t > ARRIVE {
        for x in [34.0, 126.0] {
            l.m.stamp(&palm(), x, py + 1.0);
        }
    }
    // each message is pushed home
    for (i, a) in LIFTS.into_iter().enumerate() {
        for x in [34.0, 126.0] {
            l.m.burst(t, a + 0.24, (x, EDGES[i] / CP), 14, 50.0, &[0xFFE08A, 0xFFFFFF, ORANGE], 0.45, 60.0, i as f64 * 9.0 + x);
        }
        let u = (t - a - 0.24) / 0.35;
        if u > 0.0 && u < 1.0 {
            l.b.rect(2.0, CHAT[i].y / CP - 2.0, 156.0, (EDGES[i] - CHAT[i].y) / CP + 3.0, blend(0x5A3426, 0x0B0E1A, u));
        }
    }
    shut_doors(&mut l.m, t);
    for s in [-1.0, 1.0] {
        l.f.steam(t, DOCK, (80.0 + s * 20.0, 176.0), (s * 40.0, -8.0), 0.8, 14, STEAM, s + 4.0);
        l.f.steam(t, ARRIVE, (80.0 + s * 50.0, 176.0), (s * 26.0, -16.0), 0.8, 12, STEAM, s + 8.0);
    }
    chat_only(l);
}
/// The doors slam shut over everything in the chat, and part again.
fn shut_doors(m: &mut Px, t: f64) {
    let shut = keys(t, &[(0.3, 0.0), (0.78, 1.0), (OPEN, 1.0), (2.6, 0.0)]);
    if shut <= 0.0 {
        return;
    }
    let (p, out) = (doors(flash(t)), r(81.0 * (1.0 - shut)));
    for (dx, half) in [(-out, 0.0), (out, 80.0)] {
        m.with(|m| {
            m.shift(dx, 44.0);
            m.only(half, 0.0, 80.0, 145.0);
            m.show(&p.px, 0.0, 0.0);
        });
    }
    m.steam(t, 0.78, (80.0, 60.0), (-22.0, -6.0), 0.7, 12, STEAM, 3.0);
    m.steam(t, 0.78, (80.0, 170.0), (22.0, -6.0), 0.7, 12, STEAM, 7.0);
    m.steam(t, OPEN, (80.0, 180.0), (-30.0, -14.0), 0.8, 14, STEAM, 9.0);
    m.steam(t, OPEN, (80.0, 180.0), (30.0, -14.0), 0.8, 14, STEAM, 12.0);
}
/// The giant round the leader's eyes, with its heart glowing.
fn giant(t: f64, _: &Cx, g: &mut G) {
    let y = eyes_at(t);
    if y > 830.0 || t > 7.5 {
        return;
    }
    g.only(0.0, TOP, CW, FOOT - TOP);
    g.pic(&titan(), 224.0, y, BIG);
    g.alpha(0.35 * (0.5 + 0.5 * (t * 5.0).sin()));
    g.rect(224.0 - 5.0 * BIG, y + 44.0 * BIG, 10.0 * BIG, 8.0 * BIG, 0xFFBE78);
}

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let h = cx.home;
    let (k, x, y) = if t < DOCK {
        // into the giant's head
        let k = keys(t, &[(1.0, 0.0), (2.6, 1.0)]);
        (k, mix(h.x, 224.0, keys(t, &[(1.2, 0.0), (2.6, 1.0)])), mix(h.y, 470.0, k))
    } else if t < 6.7 {
        (1.0, 224.0, eyes_at(t))
    } else {
        // out to the right, and up home
        let up = keys(t, &[(7.0, 0.0), (7.95, 1.0)]);
        (1.0 - up, mix(224.0, mix(392.0, h.x, up), keys(t, &[(6.7, 0.0), (7.4, 1.0)])), mix(512.0, h.y, up))
    };
    let mut e = EYES;
    e.size = mix(1.0, 0.55, k);
    if t < 6.7 {
        e.y += 4.0 * [DOCK, ARRIVE].into_iter().chain(LIFTS.map(|a| a + 0.22)).map(|a| jolt(t, a, 1.0, 9.0) * ((t - a) * 22.0).sin()).sum::<f64>();
    }
    e.open = 1.0 + 0.08 * bump(t, 0.8, 1.4);
    e.open *= 1.0 - 0.85 * bump(t, DOCK - 0.12, DOCK + 0.3);
    let l = keys(t, &[(0.75, 0.0), (0.95, 1.0), (1.2, 1.0), (1.5, 0.0)]);
    e.x -= 8.0 * l;
    e.y += 5.0 * l;
    if riding(t) {
        e.open *= 0.7;
    }
    for a in LIFTS {
        e.y -= 8.0 * keys(t, &[(a - 0.1, 0.0), (a + 0.12, 1.0), (a + 0.35, 1.0), (a + 0.55, 0.0)]);
        e.open *= 1.0 - 0.35 * bump(t, a - 0.05, a + 0.35);
    }
    e.joyful(t, 7.95, 8.3, 4.0);
    Actor::at(Spot { x, y, s: mix(h.s, 1.15, k) }, e, Whose::Lead)
}

// ---- the others
/// A hard hat with a lamp on it.
fn hard_hat(x: &mut Px, c: C, hy: f64, lit: bool) {
    let p = pic(&format!("t4hat{c}"), 50, 34, (25.0, 24.0), |x| {
        x.plate_by(0.0, 0.0, &[(-17.0, -6.0), (-16.0, -14.0), (-9.0, -20.0), (0.0, -22.0), (9.0, -20.0), (16.0, -14.0), (17.0, -6.0)], &tones(c), 0.5, 0.4);
        x.rect(-3.0, -22.0, 6.0, 15.0, 0xF2F0E8);
        x.rect(-3.0, -22.0, 1.0, 15.0, 0xFFFFFF);
        x.rect(-20.0, -7.0, 40.0, 3.0, dark(c, 0.25));
        x.rect(-20.0, -7.0, 40.0, 1.0, light(c, 0.5));
    });
    x.stamp(&p, 80.0, 78.0 + hy);
    x.disc(80.0, 54.0 + hy, 3.0, if lit { 0xFFB08A } else { 0x7A2A1A });
    if lit {
        x.disc(80.0, 53.0 + hy, 1.6, 0xFFFFFF);
    }
}
/// Two light wands: up and waving while it rides, crossed for stop, then one up.
fn wands(x: &mut Px, t: f64) {
    let w = (t * 9.0).sin();
    let to = if riding(t) {
        [(-26.0, 60.0 + 10.0 * w), (26.0, 60.0 + 10.0 * w)]
    } else if (ARRIVE..4.62).contains(&t) {
        [(12.0, 56.0), (-12.0, 56.0)]
    } else if t < 4.3 {
        [(-24.0, 100.0), (24.0, 100.0)]
    } else {
        [(-28.0, 96.0), (24.0, 62.0 + 4.0 * w)]
    };
    for (from, (ux, uy)) in [63.0, 97.0].into_iter().zip(to) {
        x.line_by(from, 104.0, 80.0 + ux, uy + 14.0, STRIPE, 4.0);
        paw(x, 80.0 + ux, uy + 14.0, SKIN);
        x.line_by(80.0 + ux, uy + 11.0, 80.0 + ux * 1.12, uy - 8.0, 0xFF5A3A, 4.0);
        x.line_by(80.0 + ux, uy + 10.0, 80.0 + ux * 1.12, uy - 7.0, 0xFFE0C0, 2.0);
    }
}
/// A wheel, turned this far, with a hand on it.
fn wheel(x: &mut Px, y: f64, a: f64, c: C) {
    x.disc(80.0, y, 9.0, 0x23283A);
    x.ring_by(80.0, y, (8.0, 8.0), c, 2.0);
    for q in upto(3.0) {
        let (s, z) = (a + q * TAU / 3.0).sin_cos();
        x.line(80.0, y, 80.0 + z * 8.0, y + s * 8.0, 0xA6B0D0);
    }
    paw(x, 80.0 + a.cos() * 9.0, y + a.sin() * 9.0, SKIN);
}
fn vest(x: &mut Px, k: f64) {
    let y = 64.0 * (1.0 - ease((k - 0.93) / 0.07));
    x.plate(80.0, r(95.0 + y), &[(-9.0, 0.0), (9.0, 0.0), (18.0, 7.0), (21.0, 34.0), (-21.0, 34.0), (-18.0, 7.0)], &tones(0xF0A030));
    x.rect(66.0, 97.0 + y, 5.0, 30.0, 0xE8ECF6);
    x.rect(89.0, 97.0 + y, 5.0, 30.0, 0xE8ECF6);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let turning = l.len().saturating_sub(2).max(1);
    let alarm = t > 0.8 && t < OPEN;
    for (n, q) in l.iter_mut().enumerate() {
        let (i, c, down) = (n as f64, WEAR[n], n < 2);
        let k = match n {
            0 => keys(t, &[(2.2, 0.0), (3.0, 1.0), (6.75, 1.0), (7.7, 0.0)]),
            1 => keys(t, &[(2.0, 0.0), (DOCK, 1.0), (6.0, 1.0), (6.9, 0.0)]),
            _ => 0.0,
        };
        let hy = hat_drop(t, 0.5, if down { 7.0 } else { 7.25 }, 0.07 * i);
        let dressed = keys(t, &[(0.5, 0.0), (0.95, 1.0), (7.2, 1.0), (7.7, 0.0)]);
        sit(q, dressed, if down { 0.48 } else { fits(cx, 40.0, 0.5) }, 0.58);
        let by = shaft(t) * 0.09;
        match n {
            0 => lane(q, cx.seats[0], k, 46.0, 484.0, 560.0),
            1 => {
                // (beside the giant, as far as the field)
                lane(q, cx.seats[1], k, 372.0, eyes_at(t).min(452.0) + 22.0, 560.0);
                if riding(t) {
                    q.e.y += 3.0 * (t * 23.0).sin();
                    q.e.open = 1.1;
                }
                if t > 4.3 && t < 6.0 {
                    q.e.x -= 8.0;
                }
            }
            _ => {
                if t > 2.0 && t < 6.6 {
                    q.e.y += 4.0 * (by * 2.0).sin();
                }
                if alarm {
                    q.e.open *= 1.08;
                }
                q.e.y -= LIFTS.iter().enumerate().filter(|a| a.0 % turning == n - 2).map(|(_, a)| 10.0 * hill(t, a + 0.1, a + 0.6)).sum::<f64>();
            }
        }
        let row = if down { field_row(q.y, q.s) } else { 160.0 };
        q.under = Some(Box::new(move |x| {
            let v = cl(1.0 + hy / 60.0);
            for j in upto(20.0) {
                let q = 32.0 * v * (if j < 15.0 { 1.0 } else { 1.0 - 0.09 * (j - 14.0) });
                x.rect(80.0 - q / 2.0, 72.0 + j, q, 1.0, 0x10131F);
            }

            if down && k > 0.9 {
                vest(x, k);
                cut(x, row);
            }
        }));
        q.over = Some(Box::new(move |x| {
            if hy > -108.0 {
                hard_hat(x, c, hy, alarm && flash(t));
            }
            if n == 0 && k > 0.85 {
                wands(x, t);
                cut(x, row);
            }
            if !down && dressed > 0.3 {
                wheel(x, 102.0 + 20.0 * (1.0 - dressed), by, c);
            }
        }));
    }
}
