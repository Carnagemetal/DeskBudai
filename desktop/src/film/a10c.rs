//! Big Stretch: time for a break. A keep-fit class for the messages: they grow arms and legs and bend and reach in time with the
//! leader, apart from the one at the back, which has to lie down for a moment.

use super::a04::idle;
use super::a09::{dith, tune};
use super::a09b::*;
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;
use tiny_skia::Transform;

const ASK: f64 = 5.0;
const COLOURS: [C; 3] = [0xFF6FA8, 0x40D6BF, 0xFFC740];
const ARM: C = 0xF0C49A;

pub const SCENE: Scene = Scene {
    id: "A10C",
    name: "Big Stretch",
    when: When::Break,
    len: |_| 8.8,
    wait: Some((4.5, 4.75)),
    read: 0.9,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = (0..13).map(|i| {
            let a = 1200.0 + i as f64 * 375.0;
            if i % 2 > 0 { (a, 900.0, 500.0, 90.0, 0.05, Hiss) } else { (a, 120.0, 60.0, 90.0, 0.14, Sine) }
        }).collect();
        l.extend(tune(1.2, &[523.0, 0.0, 659.0, 0.0, 784.0, 0.0, 659.0, 0.0, 587.0, 0.0, 740.0, 0.0, 880.0, 0.0, 740.0, 0.0, 523.0, 0.0, 659.0, 0.0, 784.0, 0.0, 1047.0], 0.07, 187.0, Square));
        l.extend(bing_at(0.65, 740.0));
        l.extend(pop(3.3));
        l.extend([(4050.0, 500.0, 140.0, 350.0, 0.13, Sine), (4400.0, 700.0, 500.0, 180.0, 0.05, Hiss), (4800.0, 700.0, 500.0, 180.0, 0.05, Hiss)]);
        l.extend(pop(ASK));
        l.push((5500.0, 300.0, 700.0, 250.0, 0.1, Sine));
        l.extend(tune(6.3, &[784.0, 988.0, 1175.0], 0.1, 110.0, Square));
        l
    },
    sample: || Said::new("TIME FOR A BREAK", "Stand up and reach for the sky", &["Let's Go", "Not Now"], false),
    paint: |t, cx, l| {
        let on = keys(t, &[(0.2, 0.0), (0.75, 1.0), (6.6, 1.0), (7.2, 0.0)]);
        if on <= 0.0 {
            return;
        }
        l.b.stamp(&gym(), 0.0, 0.0);
        // lights from a mirror ball
        for i in 0..6 {
            let a = cx.c * 1.4 + i as f64 * 1.05;
            l.b.glow(80.0 + a.cos() * 70.0, 96.0 + (a * 1.3).sin() * 34.0, 7, COLOURS[i % 3], 0.5);
        }
        shape(&mut l.b, 130.0, 170.0, &[(-24.0, -9.0), (24.0, -9.0), (27.0, -2.0), (-27.0, -2.0)], PURPLE);
        block(&mut l.b, 103.0, 168.0, 54.0, 7.0, 0x3A2796);
        chat_rows(&mut l.b);
        l.b.thin(on);
        music(&mut l.m, 142.0, 189.0 + r(24.0 * (1.0 - on)), cx.c);
        chat_rows(&mut l.m);
    },
    words: |t, cx, g| {
        g.with(|g| {
            g.alpha(keys(t, &[(0.25, 1.0), (0.6, 0.0), (7.2, 0.0), (7.7, 1.0)]));
            g.msg(0);
        });
        (0..3).for_each(|i| class(g, t, cx.c, i));
        // a button comes off the last one
        if t > 3.3 && t < 4.7 && g.has(3) {
            let u = (t - 3.3) / 1.3;
            g.with(|g| {
                g.alpha(1.5 - u * 1.5);
                g.shift(200.0 + u * 70.0, 470.0 - 90.0 * ((u * 1.25).min(1.0) * PI).sin() + u * 40.0);
                g.turn(u * 9.0);
                g.round(-28.0, -12.0, g.wide("Copy", false, 12.5) + 20.0, 25.0, 12.5, Some(PURPLE), None);
                g.text("Copy", -18.0, 5.0, false, 12.5, 0xFFFFFF, Al::Left);
            });
        }
    },
    actor,
    team: Some(|t, cx, l| {
        crew(t, cx, l, &Crew {
            on: 0.7,
            off: 6.35,
            trip: 1.05,
            face: [true; 3],
            go: [Go { x: 258.0, y: 488.0, s: 0.3, from: 0.4, back: 6.35 }, Go { x: 404.0, y: 414.0, s: 0.3, from: 0.85, back: 6.05 }],
            does,
            hat: |x, _, c| headband(x, c),
            holds,
        });
    }),
    top: Some(|t, cx, g| {
        g.notice(14.0, 134.0, 420.0, shown(t, ASK), cx.press(t, ASK, ASK + 0.3));
    }),
    ..USUAL
};

/// How far everyone leans to the side (-1 to 1), and how high they reach. The music goes on while the story waits.
fn pose(t: f64, c: f64) -> (f64, f64) {
    let (e, p) = (class_on(t), (going_on(t, c) - 1.2) / 1.5);
    (e * (p * TAU).sin(), e * (0.5 - 0.5 * (p * 2.0 * TAU).cos()))
}
fn class_on(t: f64) -> f64 {
    keys(t, &[(1.1, 0.0), (1.6, 1.0), (5.9, 1.0), (6.3, 0.0)])
}

// ---- the gym
fn gym() -> Rc<Pic> {
    pic("a10c gym", 160, 215, (0.0, 0.0), |x| {
        sky(x, 44, 152, &[0x2A1650, 0x45206E, 0x6E2C84, 0xA03C8A]);
        // mirrors
        for n in 0..4 {
            let px = 4.0 + n as f64 * 39.0;
            panel(x, px, 50.0, 35.0, 92.0, 0xC6B0F0);
            for j in 52..140 {
                for i in 2..33 {
                    let v = (i as f64 + j as f64 * 0.6 + n as f64 * 13.0) % 46.0;
                    x.dot(px + i as f64, j as f64, if v < 5.0 { 0x8A74C8 } else if v < 8.0 { 0x6E5AB0 } else { 0x4A3A8E });
                }
            }
        }
        for i in 0..160 {
            let y = 100.0 + r(((i % 24) as f64 - 12.0).abs() * 0.9);
            x.rect(i as f64, y, 1.0, 4.0, COLOURS[0]);
            x.rect(i as f64, y + 5.0, 1.0, 3.0, COLOURS[1]);
            x.rect(i as f64, y + 9.0, 1.0, 2.0, COLOURS[2]);
        }
        // the bar, and the floor
        x.rect(0.0, 128.0, 160.0, 2.0, 0xE8D9B0);
        x.rect(0.0, 130.0, 160.0, 1.0, 0x8A6A50);
        for i in (10..160).step_by(35) {
            x.rect(i as f64, 126.0, 3.0, 8.0, 0xB8A080);
        }
        wood(x, 0.0, 146.0, 160.0, 44.0, 0xC98A4B, 8);
        x.rect(0.0, 144.0, 160.0, 3.0, 0xF1E6D0);
        for i in 0..160 {
            dith(x, i as f64, (150 + i % 30) as f64, 0xFFE0A8, 0.35);
        }
    })
}
/// A music player with two loudspeakers.
fn music(x: &mut Px, px: f64, y: f64, c: f64) {
    let b = (c * 8.4).sin().abs();
    block(x, px - 17.0, y - 18.0, 34.0, 18.0, 0x3A3F50);
    x.rect(px - 12.0, y - 23.0, 24.0, 2.0, 0x8A93A8);
    x.rect(px - 12.0, y - 23.0, 2.0, 5.0, 0x8A93A8);
    x.rect(px + 10.0, y - 23.0, 2.0, 5.0, 0x8A93A8);
    for q in [-10.0, 10.0] {
        x.disc(px + q, y - 8.0, 6.0, 0x14161F);
        x.disc(px + q, y - 8.0, 3.5 + b * 1.2, COLOURS[0]);
        x.disc(px + q, y - 8.0, 1.5, 0x14161F);
    }
    x.rect(px - 3.0, y - 14.0, 6.0, 4.0, COLOURS[1]);
}

// ---- the messages in the class
/// An arm or a leg: from here, by way of there, to there.
fn limb(g: &mut G, a: (f64, f64), b: (f64, f64), c: (f64, f64), col: C) {
    let l: Vec<_> = (0..=12).map(|i| {
        let u = i as f64 / 12.0;
        let q = |a: f64, b: f64, c: f64| (1.0 - u) * (1.0 - u) * a + 2.0 * (1.0 - u) * u * b + u * u * c;
        (q(a.0, b.0, c.0), q(a.1, b.1, c.1))
    }).collect();
    g.line(&l, col, 8.0);
}
/// How one of them stands: the middle of its feet, how long its legs are, and how it's stretched and leaning.
struct Body {
    x: f64,
    foot: f64,
    leg: f64,
    size: (f64, f64),
    lean: f64,
    reach: f64,
    /// 0: it lies down
    fit: f64,
}
const WIDE: f64 = 212.0;
const TALL: f64 = 54.0;
/// Message 1, 2 or 3: as much of it as there's room for on its front.
fn class(g: &mut G, t: f64, c: f64, i: usize) {
    let (n, late, col) = (i as f64, i as f64 * 0.06, COLOURS[i]);
    let k = keys(t, &[(0.3 + late, 0.0), (1.05 + late, 1.0), (6.5 + late, 1.0), (7.35 + late, 0.0)]);
    if k <= 0.0 {
        return g.msg(i + 1);
    }
    // (the last one is always a little behind, and runs out of breath)
    let behind = if i == 2 { 0.3 } else { late };
    let (l, reach) = pose(t - behind, c - behind);
    let flop = if i == 2 { keys(t, &[(3.95, 0.0), (4.3, 1.0), (5.45, 1.0), (5.8, 0.0)]) } else { 0.0 };
    let fit = 1.0 - flop;
    let reach = reach * fit;
    let sy = (1.0 + 0.2 * reach - 0.12 * l.abs() * fit) * (1.0 - 0.5 * flop) + flop * (c * 17.0).sin() * 0.05;
    let b = Body { x: 126.0 + (n - 1.0) * 8.0, foot: [322.0, 404.0, 486.0][i], leg: 16.0 * fit, size: (1.0 / sy.sqrt(), sy), lean: l * fit * 0.44, reach, fit };
    if k > 0.6 {
        g.with(|g| {
            g.alpha((k - 0.6) / 0.4);
            limbs(g, &b, l, col);
        });
    }
    let (left, my, _, h) = g.place(i + 1);
    let across = (g.reach(i + 1) - left).max(1.0);
    g.with(|g| {
        g.shift(mix(0.0, b.x, k), mix(my, b.foot - b.leg, k));
        g.p.at = g.p.at.pre_concat(Transform::from_row(1.0, 0.0, (-b.lean * k) as f32, 1.0, 0.0, 0.0));
        g.scale(mix(1.0, b.size.0, k), mix(1.0, b.size.1, k));
        g.with(|g| {
            g.alpha(k);
            g.round(-WIDE / 2.0, -TALL, WIDE, TALL, 13.0, Some(0x262838), None);
            g.round(-WIDE / 2.0, -TALL + 1.25, WIDE, TALL - 1.25, 13.0, None, Some((col, 2.5)));
            // a headband
            g.round(-WIDE / 2.0 + 5.0, -TALL - 3.0, WIDE - 10.0, 8.0, 4.0, Some(col), None);
            g.alpha(0.6);
            g.rect(-WIDE / 2.0 + 14.0, -TALL - 1.5, WIDE - 28.0, 1.8, 0xFFFFFF);
        });
        let s = mix(1.0, 0.6f64.min(196.0 / across), k);
        g.shift(mix(0.0, -WIDE / 2.0 + 7.0, k), mix(0.0, -TALL + 11.0, k));
        g.scale(s, s);
        g.shift(0.0, -my);
        g.part(i + 1, (0.0, 0.0, 1.0, if k > 0.3 { (44.0 / h).min(1.0) } else { 1.0 }));
    });
    if flop > 0.4 && t < 5.5 {
        g.with(|g| {
            g.alpha(flop);
            for j in 0..4 {
                let u = (c * 1.2 + j as f64 / 4.0) % 1.0;
                g.oval(b.x + if j % 2 > 0 { 1.0 } else { -1.0 } * (70.0 + u * 34.0), b.foot - 34.0 - 20.0 * (u * PI).sin(), 2.6, 4.0, 0x7FC8F8);
            }
        });
    }
}
fn limbs(g: &mut G, b: &Body, l: f64, col: C) {
    let hip = b.foot - b.leg;
    let high = TALL * b.size.1;
    for s in [-1.0, 1.0] {
        let fx = b.x + s * 58.0;
        limb(g, (fx, hip - 3.0), (fx + s * (8.0 * b.reach + 3.0), b.foot - b.leg / 2.0), (fx, b.foot - 3.0), col);
        g.round(fx - 7.0 + s * 3.0, b.foot - 7.0, 18.0, 9.0, 4.0, Some(0xFFFFFF), Some((col, 1.5)));
        // (they swing out the other way; the arm on the side it leans away from goes over the top)
        let up = b.fit * (0.25 + 0.75 * b.reach.max(if s * l > 0.0 { 0.0 } else { l.abs() }));
        let (edge, over) = (b.x + s * (WIDE / 2.0 * b.size.0 - 3.0), b.lean * high * 0.5);
        let (ax, ay) = (edge + over, hip - high * 0.5);
        let (hx, hy) = (edge - over + s * (16.0 - 9.0 * up) - b.lean * 46.0 * up, ay + 30.0 - 68.0 * up);
        limb(g, (ax, ay), (edge - over + s * 17.0, (ay + hy) / 2.0 + 4.0), (hx, hy), col);
        g.oval(hx, hy, 5.5, 5.5, ARM);
    }
}

// ---- everybody
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (l, reach) = pose(t, cx.c);
    let mut p = trip(t, cx, 0.35, &[(1.15, 364.0, 336.0, 0.54), (6.4, 364.0, 336.0, 0.54)], 7.65);
    let k = keys(t, &[(0.35, 0.0), (1.15, 1.0), (6.4, 1.0), (7.6, 0.0)]);
    p.x += 13.0 * l * k;
    p.y -= 9.0 * reach * k;
    let mut e = EYES;
    e.roll = 0.13 * l * k;
    see(&mut e, p, (180.0, 480.0), keys(t, &[(3.95, 0.0), (4.15, 1.0), (4.9, 1.0), (5.1, 0.0)]));
    gasp(&mut e, bump(t, 3.9, 4.7) * 0.8);
    e.joyful(t, 2.0, 3.2, 0.0);
    e.joyful(t, 5.7, 6.6, 6.0);
    e.blink(t, 3.5);
    idle(&mut e, t, cx, 4.75, 1.4);
    let w = dressed(t, 0.75, 6.45, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        don_from(x, &EYES, w, 14.0, |x| trainer(x, l, reach));
        dark_face(x, &e, w, SHADE);
    }));
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| headband(x, COLOURS[1]))));
    a
}
/// The leader's own arms and legs. The feet stay where they are on the box.
fn trainer(x: &mut Px, l: f64, reach: f64) {
    let (dx, dy) = (-13.0 * l / 1.69, 9.0 * reach / 1.69);
    let foot = 80.0 + 134.0 / 1.69 - 9.0 + dy;
    for s in [-1.0, 1.0] {
        let fx = 80.0 + s * 16.0 + dx;
        x.line_by(80.0 + s * 8.0, 122.0, fx, foot - 9.0, ARM, 5.0);
        block(x, fx - 4.0, foot - 16.0, 8.0, 8.0, COLOURS[2]);
        shape(x, fx + s * 2.0, foot, &[(-7.0, -6.0), (7.0, -6.0), (8.0, 0.0), (-8.0, 0.0)], 0xFFFFFF);
        let up = 0.25 + 0.75 * reach.max(if s * l > 0.0 { 0.0 } else { l.abs() });
        let (hx, hy, elbow) = (80.0 + s * (40.0 - 14.0 * up), 118.0 - 74.0 * up, mix(110.0, 86.0, up));
        x.line_by(80.0 + s * 13.0, 104.0, 80.0 + s * 34.0, elbow, ARM, 5.0);
        x.line_by(80.0 + s * 34.0, elbow, hx, hy, ARM, 5.0);
        block(x, hx - 4.0, hy - 1.0, 8.0, 5.0, COLOURS[1]);
        x.disc(hx, hy - 4.0, 4.0, ARM);
    }
    shape(x, 80.0, 98.0, &[(-14.0, 0.0), (14.0, 0.0), (17.0, 14.0), (13.0, 32.0), (-13.0, 32.0), (-17.0, 14.0)], 0xFF4F98);
    x.rect(65.0, 112.0, 30.0, 4.0, COLOURS[1]);
}
/// A headband, with curls over it.
fn headband(x: &mut Px, c: C) {
    shape(x, 80.0, 68.0, &[(-24.0, -3.0), (24.0, -3.0), (25.0, 5.0), (-25.0, 5.0)], c);
    x.rect(57.0, 68.0, 46.0, 2.0, light(c, 0.55));
    for i in 0..9 {
        let n = i as f64;
        x.disc(64.0 + n * 4.0, 60.0 - 3.0 * (n / 8.0 * PI).sin(), 3.4, if i % 2 > 0 { 0x8A4A2A } else { 0xA8623A });
    }
}
fn hop(t: f64, c: f64) -> f64 {
    (going_on(t, c) * 4.2).sin().abs() * class_on(t)
}
/// The first has a hoop, the second bounces on a ball, and the rest lift weights.
fn does(q: &mut Actor, i: usize, k: f64, t: f64, c: f64) {
    match i {
        0 => {
            q.x += 10.0 * (going_on(t, c) * 8.4).sin() * k * class_on(t);
            q.e.y -= 5.0 * pose(t - 0.05, c - 0.05).1 * k;
            q.e.joyful(t, 5.6, 6.4, 4.0);
            let p = Spot { x: q.x, y: q.y, s: q.s };
            see(&mut q.e, p, (240.0, 390.0), k * keys(t, &[(3.3, 0.0), (3.45, 1.0), (4.0, 1.0), (4.15, 0.0)]));
        }
        1 => {
            q.y += k * (26.0 - 22.0 * hop(t, c));
            q.e.joyful(t, 2.0, 5.8, 0.0);
        }
        _ => {
            let late = i as f64 * 0.1;
            q.e.y -= 5.0 * pose(t - late, c - late).1;
            q.e.joyful(t, 5.6, 6.4, 4.0);
        }
    }
}
fn holds(x: &mut Px, h: &Hold) {
    let (t, c, col) = (h.t, h.c, h.col);
    match h.i {
        0 => {
            let (s, k) = (c * 8.4).sin_cos();
            shape(x, 80.0, 98.0, &[(-10.0, 0.0), (10.0, 0.0), (13.0, 28.0), (-13.0, 28.0)], col);
            for i in 0..70 {
                let (qs, qc) = (i as f64 / 70.0 * TAU).sin_cos();
                let px = 80.0 + qc * 30.0 + 4.0 * k;
                // (its far side goes behind the back)
                if qs > -0.2 || (px - 80.0).abs() > 13.0 {
                    x.rect(px, 114.0 + qs * 7.0 + 2.0 * s, 3.0, 3.0, if i % 14 < 7 { COLOURS[0] } else { 0xFFFFFF });
                }
            }
        }
        1 => {
            let flat = 3.0 * (1.0 - hop(t, c));
            x.oval(80.0, 130.0, 24.0 + flat, 24.0 - flat, tones(col)[1]);
            x.oval(79.0, 129.0, 24.0 + flat * 2.0 / 3.0, 23.0 - flat, col);
            x.oval(72.0, 118.0, 6.0, 4.0, light(col, 0.5));
            x.ring_by(80.0, 130.0, (24.0, 5.0), tones(col)[1], 1.0);
        }
        i => {
            let late = i as f64 * 0.1;
            let up = pose(t - late, c - late).1;
            for (px, k) in [(45.0, (1.0 - up).max(0.0) * class_on(t)), (115.0, up)] {
                let y = 104.0 - 34.0 * k;
                x.rect(px - 9.0, y, 18.0, 2.0, 0xC6CDE6);
                panel(x, px - 10.0, y - 5.0, 5.0, 12.0, col);
                panel(x, px + 6.0, y - 5.0, 5.0, 12.0, col);
                hand(x, px, y + 1.0, SKIN);
            }
        }
    }
}
