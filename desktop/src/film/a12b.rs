//! Fresh From The Oven: a long job is done. The messages go into a bowl as the mixture, the oven goes ding, and out comes a cake
//! that's iced and still warm. The leader has a bite once it's been read. The others pipe icing, stir and wait with a plate.
//! (What this one shares with the other ones here is at the end.)

use super::a09::{path, slab, tune};
use super::bits::*;
use super::t06::{blink_waiting, chat_only, cut_at};
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const PRESS: f64 = 5.0;
const DING: f64 = 1.75;
const BITE: f64 = 5.45;
/// Where the cake stands in the end, in squares.
const CAKE: (f64, f64) = (124.0, 184.0);
const OVEN: (f64, f64) = (-1.0, 88.0);
const SILVER: C = 0x8A93A8;
const PINK: C = 0xF7A6C0;
const RED: C = 0xD8434E;

pub const SCENE: Scene = Scene {
    id: "A12B",
    name: "Fresh From The Oven",
    when: When::Done,
    len: |_| 8.8,
    wait: Some((4.88, 4.9)),
    read: 0.95,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(300.0, 600.0, 250.0, 300.0, 0.07, Hiss)];
        l.extend((0..4).map(f64::from).map(|i| (500.0 + i * 110.0, 300.0 - i * 30.0, 180.0, 70.0, 0.12, Sine)));
        l.extend([900.0, 1150.0, 1400.0].map(|a| (a, 880.0, 870.0, 40.0, 0.06, Square)));
        l.extend([(DING * 1000.0, 2100.0, 2090.0, 600.0, 0.18, Sine), (1850.0, 200.0, 90.0, 200.0, 0.14, Hiss)]);
        l.extend(whoosh(2.0, true, 400.0));
        l.extend(thud(2.55));
        l.extend((0..6).map(f64::from).map(|i| (2700.0 + i * 70.0, 500.0 + i * 60.0, 560.0 + i * 60.0, 50.0, 0.07, Sine)));
        l.extend(tune(3.1, &[523.0, 659.0, 784.0, 1047.0], 0.11, 105.0, Square));
        l.extend(pop(PRESS));
        l.extend([(5450.0, 700.0, 250.0, 160.0, 0.14, Hiss), (5700.0, 300.0, 200.0, 90.0, 0.08, Hiss), (5900.0, 300.0, 200.0, 90.0, 0.08, Hiss)]);
        l.extend(tune(6.3, &[659.0, 784.0, 1047.0], 0.09, 100.0, Square));
        l
    },
    sample: || Said::new("RENDER FINISHED", "Holiday Film is ready", &["Open Folder", "Done"], false),
    paint,
    words: |t, _, g| {
        for i in 0..4 {
            let n = i as f64;
            let k = keys(t, &[(0.2 + n * 0.09, 0.0), (0.8 + n * 0.09, 1.0)]);
            if t < 1.4 {
                // (tossed into the oven, smaller and smaller)
                let y = g.place(i).1;
                g.with(|g| {
                    g.alpha(1.6 - k * 1.6);
                    g.shift(mix(0.0, 150.0, k), mix(y, 440.0, k) - 60.0 * (PI * k).sin());
                    g.turn(-0.5 * k);
                    g.scale(1.0 - 0.75 * k, 1.0 - 0.75 * k);
                    g.shift(0.0, -y);
                    g.msg(i);
                });
            }
        }
        g.all_by(|i| (keys(t, &[(7.1 + i as f64 * 0.06, 0.0), (7.7 + i as f64 * 0.06, 1.0)]), 0.0, 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        g.notice(14.0, 134.0, 420.0, card_open(t, 0.6, 0.95, PRESS), cx.press(t, PRESS, PRESS + 0.3));
    }),
    shake: |t| jolt(t, 2.52, 1.6, 9.0),
    ..USUAL
};

// ---- the kitchen
fn kitchen() -> Rc<Pic> {
    pic("a12b kitchen", SW, SH, (0.0, 0.0), |x| {
        sky(x, 44, 190, &[0x1E5A5C, 0x246A68, 0x2C7A74]);
        for j in (44..150).step_by(12) {
            for i in -1..14 {
                let px = i * 13 + if (j / 12) % 2 == 1 { 6 } else { 0 };
                block(x, px as f64, j as f64, 12.0, 11.0, if (i * 3 + j) % 5 == 0 { 0x3F9A8E } else { 0x2F8078 });
            }
        }
        x.rect(0.0, 150.0, 160.0, 2.0, 0xF1E6D0);
        for j in 0..4 {
            for i in 0..16 {
                x.rect(i as f64 * 10.0, 152.0 + j as f64 * 10.0, 10.0, 10.0, if (i + j) % 2 == 1 { 0xE8DCC4 } else { 0x8E4A40 });
            }
        }
        // a shelf with jars
        x.rect(106.0, 92.0, 54.0, 3.0, 0x8A5A34);
        x.rect(106.0, 92.0, 54.0, 1.0, 0xD9A066);
        for (px, c) in [(113.0, 0xE2483D), (125.0, 0xFFC740), (137.0, 0xF2F5FA), (150.0, 0x9468EA)] {
            slab(x, px - 4.0, 82.0, 9.0, 10.0, &tones(c));
            x.rect(px - 3.0, 80.0, 7.0, 2.0, 0xC6CDE6);
        }
    })
}
fn stove() -> Rc<Pic> {
    pic("a12b stove", 112, 108, (0.0, 0.0), |x| {
        slab(x, 0.0, 8.0, 108.0, 96.0, &tones(0xE9E2D0));
        slab(x, 2.0, 0.0, 104.0, 9.0, &tones(0x3A3F50));
        for px in [14.0, 40.0, 66.0, 92.0] {
            x.rect(px - 9.0, 0.0, 18.0, 2.0, 0x6A7188);
        }
        x.rect(2.0, 10.0, 104.0, 10.0, 0xCFC6AE);
        for i in 0..5 {
            let px = 14.0 + i as f64 * 13.0;
            x.disc(px, 15.0, 4.0, 0x8E8470);
            x.disc(px, 14.5, 3.0, RED);
            x.rect(px, 11.0, 1.0, 3.0, 0xFFFFFF);
        }
        x.rect(79.0, 11.0, 24.0, 8.0, 0x0D1A14);
        slab(x, 6.0, 24.0, 96.0, 70.0, &tones(0xD9D0BA));
        x.rect(16.0, 27.0, 76.0, 3.0, SILVER);
        x.rect(16.0, 27.0, 76.0, 1.0, 0xFFFFFF);
        for px in [4.0, 98.0] {
            x.rect(px, 104.0, 7.0, 4.0, 0x3A3F50);
        }
    })
}
/// The cake with the middle of its foot here, `h` tall and iced this far.
fn cake(x: &mut Px, px: f64, y: f64, h: f64, ice: f64, t: f64) {
    let mut l = Px::new(90, 90);
    let c = tones(0xE0A456);
    let mut j = 0.0;
    while j < h {
        let u = j / h;
        let w = 24.0 - if u < 0.25 { 2.0 - 2.0 * (u / 0.25 * PI * 0.5).sin() } else { 0.0 };
        let mut i = -w;
        while i < w {
            let cream = (j / 7.0).floor() % 2.0 == 1.0 && j % 7.0 < 2.0;
            let crumb = if i < -w * 0.6 { c[3] } else if i > w * 0.6 || rnd(i * 7.0 + j * 3.0) > 0.92 { c[1] } else { c[2] };
            l.dot(45.0 + i, 80.0 - j, if cream { 0xF7E3C0 } else { crumb });
            i += 1.0;
        }
        j += 1.0;
    }
    let top = 80.0 - h;
    l.oval(45.0, top, 24.0, if ice > 0.0 { 5.0 } else { 4.0 }, if ice > 0.0 { PINK } else { c[3] });
    if ice > 0.0 {
        for i in -24..25 {
            let runs = (5.0 + 5.0 * (i as f64 * 0.42).sin().abs()) * ice;
            l.rect(45.0 + i as f64, top, 1.0, runs, if i < -15 { 0xFFD0E0 } else if i > 16 { 0xD9779A } else { PINK });
        }
        for i in 0..7 {
            let (a, q) = ((i as f64 - 3.0) * 7.0, cl(ice * 7.0 - i as f64));
            if q > 0.0 {
                l.oval(45.0 + a, top - 2.0, 4.0 * q, 3.0 * q, 0xD9779A);
                l.oval(44.6 + a, top - 3.0, 3.2 * q, 2.4 * q, 0xFFFFFF);
                l.disc(45.0 + a, top - 6.0, 1.6 * q, 0xE2384A);
            }
        }
        for i in 0..16 {
            l.rect(25.0 + rnd(i as f64) * 40.0, top + rnd(i as f64 + 9.0) * 6.0, 2.0, 1.0, [0x40D6BF, 0xFFC740, 0x5438D9][i % 3]);
        }
    }
    x.show(&l, r(px - 45.0), r(y - 80.0));
    if ice > 0.7 {
        x.words("DONE", px, y - 12.0, 2.0, 0xFFFFFF, Some(0x8E3A5A), drop_in(t, 3.05, 6.0));
    }
}
/// The oven's inside: the glow, the shelf, and the tin with the cake rising in it.
fn inside(b: &mut Px, t: f64, (x, y): (f64, f64)) {
    let hot = if t < 3.2 { 1.0 } else { keys(t, &[(3.2, 1.0), (4.0, 0.35)]) };
    for j in 0..44 {
        for i in 0..76 {
            let q = ((i as f64 - 38.0) / 42.0).hypot((j as f64 - 40.0) / 40.0) + (bay(i, j) / 16.0 - 0.5) * 0.2;
            let c = if q < 0.45 { 0xFFC45A } else if q < 0.8 { 0xF08A2A } else if q < 1.1 { 0xA8421A } else { 0x4A1A14 };
            b.dot(x + 16.0 + i as f64, y + 36.0 + j as f64, blend(c, 0x1A1016, 1.0 - hot));
        }
    }
    for i in 0..5 {
        b.rect(x + 16.0, y + 74.0 + (i % 2) as f64, 76.0, 1.0, 0x5E6680);
    }
    if t > 0.5 && t < 2.05 {
        let foot = y + 73.0;
        cake(b, 54.0, foot, keys(t, &[(0.9, 8.0), (1.7, 22.0)]), 0.0, t);
        b.plate(54.0, r(foot + 1.0), &[(-25.0, -9.0), (25.0, -9.0), (22.0, 1.0), (-22.0, 1.0)], &tones(SILVER));
    }
}
/// Its door: up with a window in it, or down like a shelf.
fn door(b: &mut Px, open: f64, (x, y): (f64, f64)) {
    let y = y + 92.0;
    if open >= 0.98 {
        b.plate(x + 54.0, y, &[(-46.0, 0.0), (46.0, 0.0), (50.0, 7.0), (-50.0, 7.0)], &tones(0xD9D0BA));
        b.rect(x + 6.0, y + 6.0, 96.0, 2.0, SILVER);
        return;
    }
    let h = r(56.0 * (1.0 - open));
    for j in 0..h as i32 {
        let v = j as f64 / h;
        for i in 0..92 {
            let (px, py) = (x + 8.0 + i as f64, y - h + j as f64);
            if v > 0.2 && v < 0.86 && i > 8 && i < 83 {
                if (i + j * 2) % 23 < 3 {
                    speck(b, px, py, 0xFFE9C0, 0.35);
                }
                if !(0.24..=0.82).contains(&v) || !(10..=81).contains(&i) {
                    b.dot(px, py, SILVER);
                }
            } else {
                b.dot(px, py, if v < 0.06 { 0xFFFFFF } else if i < 2 { 0xF6F1E2 } else if i > 89 { 0xA89C80 } else { 0xE4DCC8 });
            }
        }
    }
    if h > 20.0 {
        b.rect(x + 18.0, y - h + 3.0, 72.0, 4.0, SILVER);
        b.rect(x + 18.0, y - h + 3.0, 72.0, 1.0, 0xFFFFFF);
    }
}
/// The stand, and the cake that hops onto it, gets iced, and has a bite taken out of it.
fn served(m: &mut Px, t: f64, now: f64) {
    let (cx, cy) = CAKE;
    let low = keys(t, &[(1.6, 40.0), (2.1, 0.0), (6.5, 0.0), (6.95, 46.0)]);
    m.plate(cx, r(cy + low), &[(-3.0, 0.0), (3.0, 0.0), (10.0, 6.0), (-10.0, 6.0)], &tones(0xC6CDE6));
    m.oval(cx, cy - 1.0 + low, 29.0, 3.5, SILVER);
    m.oval(cx, cy - 2.0 + low, 28.0, 3.0, 0xF2F5FA);
    if t <= 2.02 {
        return;
    }
    let u = keys(t, &[(2.02, 0.0), (2.52, 1.0)]);
    let (x, y) = (mix(54.0, cx, u), mix(OVEN.1 + 73.0, cy - 3.0, u) - 24.0 * (PI * u).sin() + low);
    let wobble = if t > 2.52 { 2.2 * (-(t - 2.52) * 6.0).exp() * ((t - 2.52) * 22.0).cos() } else { 0.0 };
    cake(m, x, y, 23.0 - wobble, ease((t - 2.65) / 0.5), t);
    if t > BITE {
        for j in 0..15 {
            for i in 0..14 {
                let (i, j) = (i as f64, j as f64);
                if (i - 14.0).hypot(j - 3.0) < 11.0 + 1.5 * (j * 1.6 + i).sin() {
                    m.clear(x + 12.0 + i, y - 28.0 + j, 1.0, 1.0);
                }
            }
        }
        m.burst(t, BITE, (x + 18.0, y - 24.0), 18, 30.0, &[0xE0A456, 0xF7E3C0, PINK], 0.7, 120.0, 3.0);
    }
    if u >= 1.0 && t < 6.4 {
        // (still warm)
        for i in 0..3 {
            let q = (now * 0.5 + i as f64 / 3.0) % 1.0;
            for j in 0..4 {
                speck(m, x - 12.0 + i as f64 * 12.0 + 2.5 * (q * 8.0 + i as f64).sin(), y - 36.0 - q * 14.0 + j as f64, 0xFFFFFF, 0.8 * (1.0 - q));
            }
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.15, 0.0), (0.7, 1.0), (7.0, 1.0), (7.55, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let (b, m) = (&mut l.b, &mut l.m);
    let (x, y) = OVEN;
    b.stamp(&kitchen(), 0.0, 0.0);
    b.stamp(&stove(), x, y);
    b.rect(x + 80.0, y + 12.0, 22.0, 6.0, 0x0D1A14);
    let left = if t < DING { format!("0:0{}", ((DING - t) * 4.0).ceil().max(0.0)) } else { "0:00".into() };
    b.words(&left, x + 91.0, y + 12.0, 1.0, if t > DING && t < 3.0 && (t * 3.0) % 1.0 < 0.5 { 0xFF6B5A } else { 0x6BFF9A }, None, flat);
    inside(b, t, OVEN);
    door(b, keys(t, &[(0.2, 1.0), (0.45, 1.0), (0.95, 0.0), (DING + 0.1, 0.0), (DING + 0.42, 1.0), (3.1, 1.0), (3.5, 0.0)]), OVEN);
    if t > DING && t < 3.4 {
        for i in 0..4 {
            let i = i as f64;
            b.steam(t, DING + 0.1 + i * 0.28, (30.0 + i * 16.0, 132.0), (4.0 * (i - 1.5), -46.0), 1.1, 12, [0xF6F1E6, 0xD9CDB8], i * 9.0);
        }
    }
    served(m, t, cx.c);
    if t > 3.2 && t < 4.2 {
        for i in 0..8 {
            let (s, c) = (i as f64 / 8.0 * TAU).sin_cos();
            m.spark(CAKE.0 + c * (30.0 + 4.0 * (t * 5.0).sin()), 162.0 + s * 22.0, r(2.0 * (t * 4.0 + i as f64 * 1.3).sin().abs()), 0xFFF1B8);
        }
    }
    for x in [b, m] {
        chat_only(x);
        x.thin(on);
    }
}

// ---- who's there
fn chef_hat(x: &mut Px, c: C) {
    for (a, b, rad) in [(-14.0, -14.0, 10.0), (0.0, -19.0, 12.0), (14.0, -14.0, 10.0)] {
        x.disc(80.0 + a, 66.0 + b, rad, 0xB9BCD2);
        x.disc(79.0 + a, 65.0 + b, rad - 1.5, 0xFFFFFF);
    }
    slab(x, 62.0, 54.0, 36.0, 13.0, &tones(0xF2F5FA));
    x.rect(62.0, 63.0, 36.0, 3.0, c);
}
fn icing_bag(x: &mut Px, c: C) {
    x.with(|x| {
        x.shift(114.0, 92.0);
        x.turn(0.5);
        x.plate(0.0, 0.0, &[(-3.0, -22.0), (3.0, -22.0), (9.0, 2.0), (-9.0, 2.0)], &tones(0xFFFFFF));
        x.plate(0.0, -24.0, &[(-2.0, -6.0), (2.0, -6.0), (3.0, 2.0), (-3.0, 2.0)], &tones(SILVER));
        x.rect(-8.0, 2.0, 17.0, 3.0, c);
    });
    hand(x, 110.0, 100.0, SKIN);
}
/// A bowl with a whisk that's `s` to one side.
fn bowl(x: &mut Px, s: f64, mixture: bool, c: C) {
    x.line_by(86.0 + s, 106.0, 96.0, 78.0, 0xC6CDE6, 2.0);
    for q in [-3.0, 0.0, 3.0] {
        x.line(86.0 + s + q, 110.0, 88.0 + s, 100.0, 0xC6CDE6);
    }
    x.plate(82.0, 106.0, &[(-20.0, 0.0), (20.0, 0.0), (12.0, 15.0), (-12.0, 15.0)], &tones(c));
    x.rect(63.0, 106.0, 39.0, 2.0, 0xFFFFFF);
    hand(x, 97.0, 80.0, SKIN);
    if mixture {
        x.disc(74.0, 103.0, 3.0, 0xF7E3C0);
    }
}
fn plate_and_fork(x: &mut Px, y: f64, slice: bool) {
    x.oval(112.0, y, 13.0, 4.0, SILVER);
    x.oval(112.0, y - 1.0, 12.0, 3.0, 0xF2F5FA);
    hand(x, 102.0, y + 3.0, SKIN);
    x.line_by(50.0, y + 8.0, 50.0, y - 12.0, 0xC6CDE6, 2.0);
    for q in [-2.0, 0.0, 2.0] {
        x.rect(50.0 + q, y - 18.0, 1.0, 7.0, 0xC6CDE6);
    }
    hand(x, 50.0, y + 4.0, SKIN);
    if slice {
        x.plate(112.0, r(y - 2.0), &[(-6.0, 0.0), (-6.0, -9.0), (5.0, -5.0), (7.0, 0.0)], &tones(PINK));
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    // (over to the oven, and back to the table with the cake)
    let u = keys(t, &[(1.55, 0.0), (1.95, 1.0), (2.05, 1.0), (2.55, 0.0)]);
    let at = Spot { x: 346.0, y: 322.0, s: 0.54 };
    let mut p = path(t, &[(0.35, cx.home), (1.2, at), (6.4, at), (7.65, cx.home)]);
    let lean = bump(t, 5.2, 5.75);
    p.x += 10.0 * lean - 120.0 * u;
    p.y += 30.0 * lean + 26.0 * u;
    see(&mut e, p, 150.0, 420.0, keys(t, &[(1.1, 0.0), (1.3, 1.0), (1.9, 1.0), (2.1, 0.0)]));
    see(&mut e, p, 346.0, 470.0, 0.8 * keys(t, &[(2.5, 0.0), (2.7, 1.0), (4.9, 1.0), (5.1, 0.0)]));
    gasp(&mut e, bump(t, DING - 0.05, 2.2) * 0.7);
    e.joyful(t, 3.3, 4.2, 6.0);
    e.blink(t, 4.6);
    blink_waiting(&mut e, t, cx, 4.9);
    let chews = keys(t, &[(5.75, 0.0), (5.85, 1.0), (6.25, 1.0), (6.35, 0.0)]);
    e.y += chews * 4.0 * (t * 20.0).sin();
    e.joy = e.joy.max(chews);
    e.joyful(t, 7.5, 8.0, 4.0);
    let (w, gloves) = (dressed(t, 0.8, 6.45, 0), dressed(t, 1.1, 3.0, 0));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| dark_face(x, &e, w, FACE)));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| chef_hat(x, RED));
        if gloves > 0.0 {
            thinned(x, gloves, |x| {
                for s in [-1.0, 1.0] {
                    let px = r(80.0 + s * (34.0 - 6.0 * u) - 12.0 * u);
                    x.plate(px, r(108.0 - 8.0 * u), &[(-7.0, -9.0), (6.0, -9.0), (8.0, 3.0), (6.0, 9.0), (-6.0, 9.0), (-8.0, 3.0)], &tones(RED));
                    x.plate(px, r(118.0 - 8.0 * u), &[(-7.0, 0.0), (7.0, 0.0), (8.0, 7.0), (-8.0, 7.0)], &tones(0xFFFFFF));
                }
            });
        }
        if chews > 0.1 {
            for (a, b) in [(-9.0, 20.0), (7.0, 22.0), (12.0, 17.0), (-14.0, 16.0), (2.0, 24.0)] {
                x.rect(80.0 + a, 80.0 + b, 3.0, 2.0, PINK);
            }
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    const ON: (f64, f64) = (0.75, 6.4);
    let now = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let w = dressed(t, ON.0, ON.1, i);
        let (held, holds): (f64, Art) = match i {
            0 => {
                let (k, held) = trip(q, cx, i, t, &Place { x: 244.0, y: 482.0, s: 0.34, go: 0.45, back: 6.4 }, ON);
                let s = keys(t, &[(2.55, 0.0), (2.7, 1.0), (3.2, 1.0), (3.4, 0.0)]);
                q.e.x += 5.0 * (t * 22.0).sin() * s;
                peek(q, 340.0, 450.0, k * keys(t, &[(2.4, 0.0), (2.6, 1.0), (6.1, 1.0), (6.3, 0.0)]));
                q.e.open *= 1.0 - 0.6 * s;
                gasp(&mut q.e, bump(t, BITE, 6.1));
                q.e.joyful(t, 3.4, 4.3, 5.0);
                (held, Box::new(move |x| icing_bag(x, c)))
            }
            1 => {
                let (k, held) = trip(q, cx, i, t, &Place { x: 44.0, y: 478.0, s: 0.34, go: 0.6, back: 6.3 }, ON);
                q.e.x += 4.0 * (now * 13.0).sin() * keys(t, &[(1.5, 0.0), (1.7, 1.0), (5.0, 1.0), (5.2, 0.0)]);
                peek(q, 340.0, 430.0, k * keys(t, &[(5.4, 0.0), (5.6, 1.0), (6.1, 1.0), (6.3, 0.0)]));
                q.e.joyful(t, 3.4, 4.4, 5.0);
                let s = 5.0 * (now * 13.0).sin() * if t < 5.2 { 1.0 } else { 0.0 };
                (held, Box::new(move |x| bowl(x, s, t > 2.0, c)))
            }
            _ => {
                let s = keys(t, &[(2.0, 0.0), (2.4, 1.0), (3.0, 1.0), (3.2, 0.0)]);
                q.e.joy = q.e.joy.max(s * 0.9);
                q.e.y -= 6.0 * s;
                q.e.joyful(t, 5.7, 6.5, 5.0);
                (w, Box::new(move |x| plate_and_fork(x, 100.0 - 3.0 * (now * 3.0 + n).sin(), t > 5.6 + n * 0.1)))
            }
        };
        with_face(q, held);
        dress(q, w, held, i < 2, move |x| chef_hat(x, c), holds);
    }
}

// ------------------------------------------- what several of the announcements here share ---

pub(super) const SKIN: C = 0xE0A878;
pub(super) const FACE: C = 0x171326;

/// Clothes on from `a`, off again from `b`, one after another.
pub(super) fn dressed(t: f64, a: f64, b: f64, i: usize) -> f64 {
    let (a, b) = (a + i as f64 * 0.06, b + i as f64 * 0.05);
    keys(t, &[(a, 0.0), (a + 0.34, 1.0), (b, 1.0), (b + 0.34, 0.0)])
}
/// How far open the card with the words is: it opens from `a` to `b`, and closes once its button (at `press`) is pressed.
pub(super) fn card_open(t: f64, a: f64, b: f64, press: f64) -> f64 {
    keys(t, &[(a, 0.0), (b, 1.0), (press + 0.36, 1.0), (press + 0.66, 0.0)])
}
/// Where one of the others goes in the chat, how big it is there, and when it sets off, there and back.
pub(super) struct Place {
    pub x: f64,
    pub y: f64,
    pub s: f64,
    pub go: f64,
    pub back: f64,
}
/// It's on its way there or back: down past the names first, then across. Gives how far it is, and how much there is of what
/// it holds (it has it only down there), with the clothes on from and to `on`.
pub(super) fn trip(q: &mut Actor, cx: &Cx, i: usize, t: f64, p: &Place, on: (f64, f64)) -> (f64, f64) {
    let k = keys(t, &[(p.go, 0.0), (p.go + 1.05, 1.0), (p.back, 1.0), (p.back + 1.05, 0.0)]);
    let h = cx.seats[i];
    q.x = mix(h.x, p.x, ease((k - 0.05) / 0.7));
    q.y = h.y + 60.0 * ease(k / 0.35) + (p.y - h.y - 60.0) * ease((k - 0.35) / 0.65);
    q.s = mix(h.s, p.s, k);
    q.e.x *= 1.0 - k;
    q.e.y *= 1.0 - k;
    (k, dressed(t, on.0.max(p.go + 0.75), on.1.min(p.back - 0.2), 0))
}
/// It has a hat (`w` of it) and holds something (`held` of it). `cut`: none of it goes over the text box.
pub(super) fn dress<'a>(q: &mut Actor<'a>, w: f64, held: f64, cut: bool, hat: impl Fn(&mut Px) + 'a, holds: Art<'a>) {
    let (e, p) = (q.e, Spot { x: q.x, y: q.y, s: q.s });
    q.over = Some(Box::new(move |x| {
        don(x, &e, w, &hat);
        if held > 0.0 {
            thinned(x, held, |x| holds(x));
        }
        if cut {
            cut_at(x, p, FOOT);
        }
    }));
}
/// A dark face behind its eyes, so that they can be seen on the scenery.
pub(super) fn with_face(q: &mut Actor, w: f64) {
    let e = q.e;
    q.under = Some(Box::new(move |x| dark_face(x, &e, w, FACE)));
}
pub(super) fn dark_face(x: &mut Px, e: &Pair, w: f64, c: C) {
    don_from(x, e, w, 0.0, |x| {
        x.oval(80.0, 80.0, 26.0, 16.0, c);
        x.oval(80.0, 77.0, 26.0, 14.0, c);
    });
}
pub(super) fn hand(x: &mut Px, px: f64, y: f64, c: C) {
    x.rect(px - 2.0, y - 2.0, 5.0, 5.0, c);
    x.rect(px - 2.0, y - 2.0, 5.0, 1.0, light(c, 0.45));
    x.rect(px + 2.0, y - 1.0, 1.0, 4.0, dark(c, 0.3));
}
/// Eyes that are at `p` look at this place, this much.
pub(super) fn see(e: &mut Pair, p: Spot, x: f64, y: f64, k: f64) {
    e.x += k * 19.0 * ((x - p.x) / 120.0).tanh();
    e.y += k * 13.0 * ((y - p.y) / 120.0).tanh();
}
/// The same for one of the others.
pub(super) fn peek(q: &mut Actor, x: f64, y: f64, k: f64) {
    let p = Spot { x: q.x, y: q.y, s: q.s };
    see(&mut q.e, p, x, y, k);
}
pub(super) fn gasp(e: &mut Pair, k: f64) {
    e.size *= 1.0 + 0.14 * k;
    e.y -= 5.0 * k;
}
/// A plain box with a lit and a dark edge, and nothing on its face.
pub(super) fn block(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    let t = tones(c);
    x.rect(px, y, w, h, c);
    x.rect(px, y, w, 1.0, t[4]);
    x.rect(px, y, 1.0, h, t[3]);
    x.rect(px, y + h - 1.0, w, 1.0, t[0]);
    x.rect(px + w - 1.0, y, 1.0, h, t[1]);
}
/// Boards with their grain, each `n` tall.
pub(super) fn wood(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C, n: f64) {
    let (deep, pale) = (dark(c, 0.28), light(c, 0.14));
    x.rect(px, y, w, h, c);
    let mut j = 0.0;
    while j < h {
        x.rect(px, y + j, w, 1.0, deep);
        x.rect(px, y + j + 1.0, w, 1.0, pale);
        for i in (0..(w / 14.0).ceil() as i32).map(f64::from) {
            let a = rnd(i * 7.0 + j * 3.0 + px) * w;
            let long = 6.0 + rnd(i + j) * 16.0;
            x.rect(px + a, y + j + 3.0 + r(rnd(i * 3.0 + j) * (n - 5.0)), long.min(w - a), 1.0, if rnd(i + j * 5.0) > 0.5 { deep } else { pale });
        }
        x.rect(px + rnd(j + 5.0) * w, y + j, 1.0, n, deep);
        j += n;
    }
}
/// One square, if the pattern has it at this strength. (The place is rounded first.)
pub(super) fn speck(x: &mut Px, px: f64, y: f64, c: C, a: f64) {
    super::a09::dith(x, r(px), r(y), c, a);
}
/// These colours from row to row, each going over softly into the next.
pub(super) fn sky(x: &mut Px, from: i32, to: i32, l: &[C]) {
    let last = l.len() - 1;
    for j in from..to {
        let v = (j - from) as f64 / (to - from) as f64 * last as f64;
        for i in 0..x.w {
            let more = (bay(i, j) + 0.5) / 16.0 < v.fract();
            x.dot(i as f64, j as f64, l[last.min(v as usize + more as usize)]);
        }
    }
}
/// A beam of light from one place to another, this wide (from its middle) at either end.
pub(super) fn beam(x: &mut Px, from: (f64, f64, f64), to: (f64, f64, f64), c: C, a: f64) {
    let mut y = r(from.1);
    while y < to.1 {
        let k = (y - from.1) / (to.1 - from.1);
        let (m, w) = (mix(from.0, to.0, k), mix(from.2, to.2, k));
        let mut i = r(m - w);
        while i < m + w {
            speck(x, i, y, c, a * (1.0 - 0.55 * k) * (1.0 - (i - m).abs() / w * 0.55));
            i += 1.0;
        }
        y += 1.0;
    }
}
