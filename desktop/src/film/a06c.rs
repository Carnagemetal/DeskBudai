//! The Frog Forecast: rain is coming. Umbrellas go up at the pond, and one frog has been waiting for this all week: it does
//! somersaults, and then a belly flop that soaks the leader under its leaf. The others are on a lily pad, snorkelling, or in a ring.

use super::a01b::*;
use super::a04::idle;
use super::a09::{path, slab};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const PRESS: f64 = 5.0;
const WAIT: (f64, f64) = (4.5, 4.7);
/// The somersaults, and the flop.
const JUMPS: [f64; 3] = [2.15, 3.0, 3.85];
const FLOP: f64 = 5.55;
const FOAM: C = 0xC4ECE8;

pub const SCENE: Scene = Scene {
    id: "A6C",
    name: "The Frog Forecast",
    when: When::Weather,
    len: |_| 7.9,
    wait: Some(WAIT),
    read: 1.4,
    tidy: false,
    sounds: |cx| {
        let mut l = vec![(1500.0, 2500.0, 2300.0, 4500.0, 0.03, Hiss)];
        for a in [600.0, 900.0, 1300.0, 2700.0, 3500.0, 4600.0] {
            l.extend([(a, 150.0, 190.0, 110.0, 0.12, Square), (a + 130.0, 170.0, 140.0, 140.0, 0.12, Square)]);
        }
        for a in JUMPS.map(|a| a * 1000.0) {
            l.extend([(a, 260.0, 720.0, 260.0, 0.1, Sine), (a + 580.0, 300.0, 120.0, 120.0, 0.12, Sine)]);
        }
        if cx.pressed.is_some() {
            l.extend(pop(PRESS));
        }
        l.extend([(FLOP * 1000.0, 260.0, 820.0, 300.0, 0.1, Sine), (6150.0, 900.0, 200.0, 500.0, 0.22, Hiss), (6700.0, 180.0, 220.0, 140.0, 0.12, Square)]);
        l
    },
    sample: || Said::new("WEATHER", "Rain from three o\u{2019}clock", &["Got It", "Remind Me"], false),
    paint,
    words: |t, cx, g| {
        let k = on(t);
        let bobs = 2.0 * keys(t, &[(0.0, 0.0), (0.3, 1.0), (7.6, 1.0), (7.9, 0.0)]);
        g.all_by(|i| (1.0 - k, 0.0, k * 26.0 + bobs * (cx.c * 3.0 + i as f64).sin()));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| ask(g, t, (1.1, 5.3), 134.0, cx.press(t, PRESS, PRESS + 0.28))),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.7, 1.0), (6.5, 1.0), (7.1, 0.0)])
}
fn rain(t: f64) -> f64 {
    keys(t, &[(0.9, 0.0), (1.6, 0.35), (2.3, 1.0), (6.0, 1.0), (6.5, 0.0)])
}

// ---- the frogs

#[derive(Clone, Copy)]
enum Mood {
    Plain,
    /// its mouth wide open
    Croaks,
    /// its eyes half shut
    Bored,
}
fn frog(c: C, mood: Mood) -> Rc<Pic> {
    pic(&format!("a6c-frog{c}-{}", mood as u8), 44, 34, (22.0, 28.0), |x| {
        let (tone, belly) = (tones(c), blend(c, 0xFFF6C8, 0.65));
        for q in [-1.0, 1.0] {
            x.oval(q * 13.0, -3.0, 7.0, 6.0, tone[1]);
            x.oval(q * 13.0 - 0.5, -4.0, 6.0, 5.0, c);
            x.oval(q * 14.0, 2.0, 5.0, 2.0, tone[1]);
        }
        x.oval(0.0, -7.0, 13.0, 10.0, tone[1]);
        x.oval(-0.5, -8.0, 12.4, 9.4, c);
        x.oval(-3.0, -12.0, 6.0, 3.0, tone[3]);
        x.oval(0.0, -3.0, 9.0, 6.0, belly);
        for q in [-8.0, 8.0] {
            x.disc(q, -17.0, 5.4, tone[1]);
            x.disc(q - 0.3, -17.4, 4.8, c);
            x.disc(q, -17.0, 3.6, 0xFFFBE8);
            match mood {
                Mood::Bored => x.rect(q - 3.0, -19.0, 7.0, 3.0, c),
                _ => x.rect(q - 1.0, -18.0, 2.0, 4.0, 0x15171D),
            }
        }
        if let Mood::Croaks = mood {
            x.oval(0.0, -8.0, 7.0, 4.0, 0x5A1A2A);
            x.rect(-7.0, -12.0, 15.0, 3.0, c);
            x.oval(0.0, -6.0, 4.0, 2.0, 0xE8707C);
        } else {
            for i in (-6..=6).map(f64::from) {
                x.dot(i, -9.0 + i.abs() * if let Mood::Bored = mood { 0.25 } else { -0.25 }, tone[0]);
            }
        }
        for q in [-5.0, 5.0] {
            x.rect(q - 2.0, 2.0, 5.0, 2.0, tone[2]);
        }
    })
}
fn pad(x: &mut Px, px: f64, y: f64, rad: f64) {
    x.oval(px, y + 2.0, rad, rad * 0.3, 0x0F3A36);
    x.oval(px, y, rad, rad * 0.3, 0x2F7A44);
    x.oval(px - 1.0, y - 0.6, rad - 1.5, rad * 0.25, 0x4FA35A);
    for i in 0..5 {
        let (s, c) = (i as f64 / 5.0 * TAU + 0.4).sin_cos();
        x.line(px, y, px + c * (rad - 3.0), y + s * (rad - 3.0) * 0.28, 0x74BD6C);
    }
}
/// A leaf on its stalk, held as an umbrella.
fn brolly(x: &mut Px, px: f64, y: f64, rad: f64, sag: f64) {
    x.line(px, y, px + 2.0, y + 16.0, 0x74BD6C);
    let n = rad as i32;
    for i in -n..=n {
        let f = i as f64;
        let h = rad * 0.42 * (1.0 - (f / (rad + 0.5)).powi(2)).sqrt();
        x.rect(px + f, y - h + sag * (f / rad).powi(2) * 4.0, 1.0, h + 1.5, if i % 5 == 0 { 0x2F7A44 } else if f < -rad * 0.3 { 0x8FD482 } else { 0x5CB262 });
    }
    x.rect(px - rad + 3.0, y - rad * 0.2, rad, 1.0, 0xB4E8A4);
}
/// Where the one that jumps is, and how far round it has turned.
fn jumper(t: f64) -> (f64, f64, f64) {
    let (mut y, mut turn) = (0.0, 0.0);
    for a in JUMPS {
        let u = (t - a) / 0.6;
        if u > 0.0 && u < 1.0 {
            y = -150.0 * u * (1.0 - u);
            turn = -TAU * ease(u);
        }
    }
    let [a, b, c] = JUMPS;
    let mut x = keys(t, &[(a, 88.0), (a + 0.6, 98.0), (b, 98.0), (b + 0.6, 84.0), (c, 84.0), (c + 0.6, 92.0)]);
    let f = (t - FLOP) / 0.62;
    if f > 0.0 {
        x = 92.0 - 6.0 * cl(f);
        y = if f < 1.0 { -190.0 * f * (1.0 - f) + 26.0 * f } else { 60.0 };
        turn = 1.45 * cl(f);
    }
    (x, 158.0 + y, turn)
}

// ---- the pond

fn pond(x: &mut Px, t: f64, c: f64) {
    x.bands(160.0, 44.0, 140.0, &[0x16343E, 0x1B444A, 0x235652, 0x2E6A5A, 0x417E62]);
    for i in 0..8 {
        cloud(x, (i as f64 * 31.0 + c * 3.0) % 190.0 - 15.0, 52.0 + (i % 3 * 9 + 34 * (i % 2)) as f64, 1.1, 0x3D5F66);
    }
    for i in 0..160 {
        let i = i as f64;
        let h = 20.0 + 7.0 * (i * 0.07).sin() + 4.0 * (i * 0.21).sin();
        x.rect(i, 140.0 - h, 1.0, h, 0x1B4A40);
    }
    for j in 138..189 {
        x.rect(0.0, j as f64, 160.0, 1.0, blend(0x3F8A86, 0x123C4A, (j - 138) as f64 / 50.0));
    }
    for i in 0..26 {
        let n = i as f64;
        let at = (rnd(n) * 180.0 + 400.0 + c * if i % 2 == 1 { 5.0 } else { -5.0 }).rem_euclid(180.0) - 10.0;
        x.rect(at, 141.0 + rnd(n + 9.0) * 46.0, 6.0 + rnd(n + 4.0) * 10.0, 1.0, if i % 3 != 0 { 0x62AAA0 } else { 0x8FCFC0 });
    }
    // ---- bulrushes
    for (px, h) in [(4.0, 46.0), (9.0, 58.0), (14.0, 40.0), (147.0, 52.0), (153.0, 64.0), (157.0, 44.0)] {
        let w = 2.0 * (c * 1.4 + px).sin();
        for j in 0..h as i32 {
            x.rect(px + w * (j as f64 / h).powi(2), 150.0 - j as f64, 1.5, 1.0, if j % 9 < 5 { 0x4FA35A } else { 0x3B8A4C });
        }
        slab(x, r(px - 2.0 + w), 141.0 - h, 4.0, 11.0, &tones(0x7A4A2C));
    }
    // ---- rain, and its rings
    let q = rain(t);
    for i in (0..70).map(f64::from).filter(|i| *i < 70.0 * q) {
        let (px, y) = (rnd(i + 40.0) * 160.0, 44.0 + (c * 1.9 + rnd(i)) % 1.0 * 105.0);
        x.line(px, y, px - 1.0, y + 5.0, 0x9FD0D8);
    }
    for i in (0..22).map(f64::from).filter(|i| *i < 22.0 * q) {
        let u = (c * 1.3 + rnd(i + 90.0)) % 1.0;
        x.ring_by(rnd(i + 120.0) * 156.0, 142.0 + rnd(i + 150.0) * 44.0, (1.0 + 6.0 * u, 0.6 + 2.0 * u), blend(FOAM, 0x2A6A70, u), 1.0);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, c) = (on(t), cx.c);
    if k <= 0.0 {
        return;
    }
    behind(l, k, |x| pond(x, t, c));
    cut(&mut l.b);
    if k < 0.35 {
        return;
    }
    let (x, y) = (&mut l.m, (1.0 - ease((k - 0.35) / 0.65)) * 60.0);
    pad(x, 25.0, 164.0 + y, 18.0);
    x.stamp(&frog(0x7C9A3C, if t > 1.7 { Mood::Bored } else { Mood::Plain }), 25.0, 161.0 + y);
    if t > 1.25 {
        brolly(x, 25.0, 130.0 + y, r(18.0 * keys(t, &[(1.25, 0.2), (1.6, 1.0)])), 0.4 + 0.3 * (c * 6.0).sin());
    }
    pad(x, 60.0, 178.0 + y, 15.0);
    x.stamp(&frog(0xD09A3C, if (c * 3.0).sin() > 0.7 { Mood::Croaks } else { Mood::Plain }), 60.0, 175.0 + y);
    if t > 1.4 {
        brolly(x, 60.0, 146.0 + y, r(15.0 * keys(t, &[(1.4, 0.2), (1.75, 1.0)])), 0.3 + 0.3 * (c * 6.0 + 2.0).sin());
    }
    pad(x, 131.0, 158.0 + y, 24.0);
    pad(x, 92.0, 162.0 + y + 2.0 * bump(t, FLOP - 0.05, FLOP + 0.4), 17.0);
    // ---- the one that jumps, and its splashes
    let (px, py, turn) = jumper(t);
    if py < 196.0 {
        turned(x, &frog(0x46B45A, if t > 1.5 { Mood::Croaks } else { Mood::Plain }), px, py - 3.0 + y, turn, (1.0, 1.0));
    }
    for a in JUMPS {
        x.burst(t, a + 0.58, (jumper(a + 0.6).0, 162.0), 14, 42.0, &[FOAM, 0x8FCFC0], 0.6, 130.0, r(a * 9.0));
    }
    for i in 0..3 {
        let u = (t - FLOP - 0.6 - i as f64 * 0.12) / 0.8;
        if u > 0.0 && u < 1.0 {
            x.ring_by(88.0, 184.0, (8.0 + 46.0 * u, 2.0 + 8.0 * u), blend(0xE4FBF6, 0x2A6A70, u), 2.0);
        }
    }
    l.f.burst(t, FLOP + 0.6, (88.0, 186.0), 70, 120.0, &[0xE4FBF6, FOAM, 0x62AAA0], 1.0, 190.0, 31.0);
    // ---- drops off the leader's leaf
    if t > 1.8 && t < 6.2 {
        for (d, late) in [(-20.0, 0.0), (20.0, 0.4)] {
            x.rect(131.0 + d, 126.0 + (c * 1.5 + late) % 1.0 * 30.0, 1.0, 2.0, FOAM);
        }
    }
    l.m.clear(0.0, 0.0, 160.0, 44.0);
}

// ---- who's there

/// A mask and a snorkel, up to its neck in the water.
fn snorkel(x: &mut Px, col: C, c: f64) {
    let tone = tones(col);
    x.ring_by(80.0, 80.0, (28.0, 19.0), 0x15171D, 4.0);
    x.ring_by(80.0, 80.0, (28.0, 19.0), col, 2.0);
    x.rect(107.0, 38.0, 6.0, 56.0, tone[1]);
    x.rect(107.0, 38.0, 2.0, 56.0, tone[3]);
    x.rect(105.0, 34.0, 10.0, 6.0, 0xD8323F);
    x.line_by(109.0, 96.0, 92.0, 106.0, tone[1], 5.0);
    for (from, tall, col) in [(106.0, 14.0, 0x2A6A70), (105.0, 2.0, 0x8FCFC0)] {
        for i in (-30..31).map(f64::from) {
            x.rect(80.0 + i, from + 2.0 * (i * 0.3 + c * 4.0).sin(), 1.0, tall, col);
        }
    }
    if (c * 3.0).sin() > 0.4 {
        for i in (0..4).map(f64::from) {
            x.rect(109.0 + 4.0 * (i * 2.0 + c * 6.0).sin(), 30.0 - i * 5.0, 2.0, 3.0, FOAM);
        }
    }
}
fn swim_ring(x: &mut Px, col: C) {
    for i in 0..60 {
        let (s, c) = (i as f64 / 60.0 * TAU).sin_cos();
        x.disc(80.0 + c * 31.0, 106.0 + s * 9.0, 5.5, if i / 5 % 2 == 1 { 0xF6F6F8 } else { col });
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    crew(t, cx, WAIT.1, l, vec![
        Role::out(0.5, 6.3, spot(178.0, 372.0, 0.36)).down().hat(leaf_hat).hold(|x, col, _| {
            x.oval(80.0, 120.0, 30.0, 9.0, 0x0F3A36);
            x.oval(80.0, 117.0, 30.0, 9.0, 0x2F7A44);
            x.oval(79.0, 116.0, 27.0, 7.0, tones(col)[3]);
        }).act(move |q, k, _| q.e.x += 8.0 * (c * 2.0).sin() * k * (1.0 - q.e.joy)),
        Role::out(0.65, 6.35, spot(310.0 + 10.0 * (c * 1.1).sin(), 494.0 + 3.0 * (c * 2.6).sin(), 0.38)).hold(move |x, col, _| snorkel(x, col, c)),
        Role::out(0.8, 6.4, spot(226.0 + 6.0 * (c * 1.4).sin(), 500.0 + 3.0 * (c * 2.2 + 1.0).sin(), 0.34)).hat(leaf_hat).hold(|x, col, _| swim_ring(x, col)),
        // ---- a cup for what drips from above
        Role::shelf(0.85, 6.3).hat(leaf_hat).hold(move |x, col, i| {
            slab(x, 103.0, 92.0, 16.0, 14.0, &tones(col));
            x.rect(103.0, 92.0, 16.0, 2.0, 0x8FCFC0);
            x.rect(110.0, 40.0 + (c * 1.6 + i as f64 * 0.3) % 1.0 * 50.0, 2.0, 4.0, FOAM);
        }),
    ]);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, c) = (EYES, cx.c);
    let mut p = path(t, &[(0.3, cx.home), (1.2, spot(367.0, 382.0, 0.54)), (6.3, spot(367.0, 382.0, 0.54)), (7.4, cx.home)]);
    p.y += 1.2 * (c * 2.2).sin() * keys(t, &[(1.0, 0.0), (1.3, 1.0), (6.0, 1.0), (6.3, 0.0)]);
    // ---- it looks up at the rain, then follows the frog
    e.y -= 9.0 * keys(t, &[(1.5, 0.0), (1.7, 1.0), (2.0, 1.0), (2.2, 0.0)]);
    e.x -= 11.0 * keys(t, &[(2.2, 0.0), (2.5, 1.0), (5.2, 1.0), (5.4, 0.0)]);
    e.y -= 9.0 * JUMPS.iter().chain([&FLOP]).map(|a| bump(t, *a, a + 0.62)).sum::<f64>();
    e.x -= 8.0 * bump(t, FLOP, FLOP + 0.6);
    e.blink(t, 4.75);
    e.joyful(t, 3.4, 3.9, 4.0);
    let wet = keys(t, &[(6.13, 0.0), (6.22, 1.0), (6.7, 1.0), (6.9, 0.0)]);
    e.open *= 1.0 - 0.85 * wet;
    e.joyful(t, 6.8, 7.4, 7.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let w = worn(t, 0.8, 6.45, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| leaf_hat(x, if wet > 0.0 { 0x3F8A4C } else { 0x5CB262 }));
        for i in (0..8).filter(|_| wet > 0.0).map(f64::from) {
            x.rect(48.0 + i * 9.0, 62.0 + (c * 1.8 + rnd(i)) % 1.0 * 50.0, 2.0, 4.0, FOAM);
        }
    }));
    a
}
