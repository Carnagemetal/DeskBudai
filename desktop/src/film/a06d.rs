//! Weather Desk: bad weather is coming. The leader reads the forecast in front of a map with stickers that won't stay up. Then the
//! map comes down too, and the rain cloud lands on its head. The others are the sun, the camera, the cue cards and the audience.

use super::a01b::*;
use super::a04::{idle, tune};
use super::a09::{dith, path, slab};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::PURE;
use std::rc::Rc;

const PRESS: f64 = 5.0;
const WAIT: (f64, f64) = (5.03, 5.06);
/// The map's top corner comes off; it lands.
const FALL: f64 = 5.4;
const LANDS: f64 = 5.92;
const RAIN: C = 0x8CC4F2;

pub const SCENE: Scene = Scene {
    id: "A6D",
    name: "Weather Desk",
    when: When::Weather,
    len: |_| 8.1,
    wait: Some(WAIT),
    read: 1.4,
    tidy: false,
    sounds: |cx| {
        let mut l = tune(0.3, &[659.0, 784.0, 659.0, 988.0], 0.1, 110.0, Square);
        l.extend(pop(1.0));
        l.extend(pop(1.2));
        l.push((2150.0, 700.0, 160.0, 420.0, 0.09, Sine));
        l.extend(thud(2.6));
        l.extend(pop(3.35));
        l.push((3950.0, 600.0, 140.0, 380.0, 0.09, Sine));
        l.extend(thud(4.35));
        if cx.pressed.is_some() {
            l.extend(pop(PRESS));
        }
        l.extend([(FALL * 1000.0, 300.0, 200.0, 260.0, 0.14, Square), (5900.0, 140.0, 60.0, 300.0, 0.26, Sine), (5920.0, 1500.0, 400.0, 260.0, 0.14, Hiss), (6200.0, 2400.0, 2200.0, 700.0, 0.05, Hiss)]);
        l
    },
    sample: || Said::new("WEATHER", "Showers this afternoon, 12\u{b0}", &["Got It", "Remind Me At Noon"], false),
    paint,
    words: |t, _, g| {
        let k = on(t);
        g.all_by(|i| (1.0 - k, if i % 2 == 1 { 300.0 } else { -300.0 } * ease((k - 0.2) / 0.8), 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| ask(g, t, (1.1, 5.3), 134.0, cx.press(t, PRESS, PRESS + 0.3))),
    shake: |t| jolt(t, LANDS, 4.0, 9.0),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.7, 1.0), (6.7, 1.0), (7.3, 0.0)])
}

// ---- the map and its stickers

fn map() -> Rc<Pic> {
    pic("a6d-map", 112, 96, (6.0, 4.0), |x| {
        slab(x, -4.0, -3.0, 108.0, 94.0, &tones(0x8A93AA));
        x.rect(0.0, 0.0, 100.0, 87.0, 0x2C6FA8);
        for i in 0..8 {
            x.rect(0.0, i as f64 * 11.0, 100.0, 1.0, 0x3B80BA);
        }
        for i in 0..10 {
            x.rect(i as f64 * 11.0, 0.0, 1.0, 87.0, 0x3B80BA);
        }
        let land = |i: i32, j: i32| {
            let (u, v) = (i as f64 - 50.0, j as f64 - 46.0);
            let a = v.atan2(u);
            (u / 1.25).hypot(v) < 27.0 + 5.0 * (a * 3.0 + 1.0).sin() + 4.0 * (a * 5.0).sin() + 2.0 * (a * 9.0).sin()
        };
        for j in 0..87 {
            for i in (0..100).filter(|i| land(*i, j)) {
                let (a, b) = (i as f64, j as f64);
                let c = if !land(i - 1, j) || !land(i, j - 1) {
                    0xC9E08A
                } else if !land(i + 2, j) || !land(i, j + 2) {
                    0x3F7A44
                } else if (a * 0.3).sin() + (b * 0.4 + a * 0.1).sin() > 1.1 {
                    0x4C9450
                } else {
                    0x6BB05C
                };
                x.dot(a, b, c);
            }
        }
        for (a, b) in [(40.0, 40.0), (60.0, 56.0), (34.0, 56.0)] {
            x.disc(a, b, 1.6, 0x15171D);
            x.rect(a + 3.0, b - 1.0, 9.0, 2.0, 0x2F5A34);
        }
        for (a, b) in [(62.0, 34.0), (67.0, 36.0), (57.0, 37.0)] {
            x.plate(a, b, &[(-4.0, 4.0), (0.0, -5.0), (4.0, 4.0)], &tones(0xA9A08A));
        }
    })
}
#[derive(Clone, Copy)]
enum Sticker {
    Sun,
    Shower,
    Rain,
}
fn sticker(k: Sticker) -> Rc<Pic> {
    pic(&format!("a6d-sticker{}", k as u8), 40, 34, (20.0, 17.0), |x| {
        const LUMPS: [(f64, f64, f64); 4] = [(-8.0, 1.0, 5.0), (-2.0, -3.0, 6.5), (6.0, -1.0, 5.5), (11.0, 2.0, 4.0)];
        // (first its white edge)
        for edge in [2.0, 0.0] {
            let col = |c: C| if edge > 0.0 { 0xF6F6F8 } else { c };
            if let Sticker::Sun = k {
                for i in 0..10 {
                    let (s, c) = (i as f64 / 10.0 * TAU).sin_cos();
                    let far = 11.5 + edge * 0.6;
                    x.line_by(c * 8.0, s * 8.0, c * far, s * far, col(0xF08A2A), if edge > 0.0 { 5.0 } else { 2.0 });
                }
                x.disc(0.0, 0.0, 8.5 + edge, col(0xF08A2A));
                continue;
            }
            for (a, b, rad) in LUMPS {
                x.disc(a, b, rad + edge, col(if let Sticker::Rain = k { 0x7B86A4 } else { 0xD9DEEA }));
            }
        }
        if let Sticker::Sun = k {
            x.disc(-0.5, -0.5, 7.4, 0xFFC740);
            x.disc(-2.5, -3.0, 3.0, 0xFFE9A6);
            return;
        }
        let rain = matches!(k, Sticker::Rain);
        for (a, b, rad) in [(-9.0, 0.0, 3.0), (-3.0, -5.0, 4.0), (5.0, -2.0, 3.0)] {
            x.disc(a, b, rad, if rain { 0xA9B0C6 } else { PURE });
        }
        x.rect(-10.0, 5.0, 22.0, 1.0, if rain { 0x5A6480 } else { 0x8E93A8 });
        for i in 0..3 {
            let a = i as f64 * 6.0;
            x.line_by(a - 6.0, 8.0, a - 8.0, 12.0, RAIN, if rain { 2.0 } else { 1.0 });
        }
    })
}
/// The sun that slips and is stuck on again, and then begins to slip once more: where on the map, and how far round.
fn slipping_sun(t: f64) -> (f64, f64, f64) {
    let y = keys(t, &[(2.15, 24.0), (2.62, 74.0), (2.95, 74.0), (3.35, 24.0), (4.55, 24.0), (5.0, 40.0)]);
    (keys(t, &[(2.95, 86.0), (3.35, 82.0)]), y, keys(t, &[(2.15, 0.0), (2.6, 1.2), (2.95, 1.2), (3.3, 0.0), (4.55, 0.0), (5.0, 0.5)]))
}
/// The cloud that comes off.
fn slipping_cloud(t: f64) -> (f64, f64, f64) {
    let wags = 0.35 * ((t - 3.5) * 9.0).sin() * keys(t, &[(3.5, 0.0), (3.7, 1.0), (4.2, 1.0), (4.4, 0.0)]);
    (24.0, keys(t, &[(3.5, 26.0), (3.75, 31.0), (3.95, 30.0), (4.35, 78.0)]), wags + keys(t, &[(3.95, 0.0), (4.35, -0.5)]))
}
fn studio(x: &mut Px, t: f64) {
    x.bands(160.0, 44.0, 189.0, &[0x1C1636, 0x241C48, 0x2C2358, 0x352A68, 0x2A2152]);
    for i in 0..9 {
        for j in 0..145 {
            dith(x, r(i as f64 * 20.0 + j as f64 * 0.25), 44.0 + j as f64, 0x4A3A8A, 0.5);
        }
    }
    // (the wall behind the map)
    if t > FALL {
        for i in 0..14 {
            for j in 0..7 {
                x.rect((8 + i * 8 + j % 2 * 4) as f64, (92 + j * 8) as f64, 7.0, 7.0, [0x7A4438, 0x8D5244, 0x6B3A30][((i + j * 2) % 3) as usize]);
            }
        }
    }
    for i in 0..160 {
        x.rect(i as f64, 180.0, 1.0, 9.0, if i % 16 < 8 { 0x4A3A2C } else { 0x5A4836 });
    }
    x.rect(0.0, 180.0, 160.0, 1.0, 0x8A6A4A);
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let k = on(t);
    if k <= 0.0 {
        return;
    }
    behind(l, k, |x| studio(x, t));
    // ---- down from the header; one corner comes off, then it falls, and later it goes for good
    let down = (1.0 - ease(cl((t - 0.2) / 0.75))) * -150.0;
    let hangs = keys(t, &[(FALL, 0.0), (FALL + 0.22, 0.34), (FALL + 0.34, 0.24), (FALL + 0.42, 0.3)]);
    let u = cl((t - FALL - 0.42) / 0.3);
    let gone = keys(t, &[(6.45, 0.0), (7.1, 120.0)]);
    l.m.with(|x| {
        x.shift(10.0, 90.0 + r(down + 75.0 * u * u + gone));
        x.turn(hangs * (1.0 - u * 0.8));
        x.stamp(&map(), 0.0, 0.0);
        let mut put = |k: Sticker, (px, y, a): (f64, f64, f64)| turned(x, &sticker(k), px, y, a, (1.0, 1.0));
        put(Sticker::Rain, (58.0, 68.0, 0.0));
        put(Sticker::Sun, (24.0, 66.0, keys(t, &[(2.7, 0.0), (3.1, 0.25)])));
        put(Sticker::Sun, slipping_sun(t));
        if t < FALL + 0.42 {
            put(Sticker::Shower, slipping_cloud(t));
        }
    });
    if t > 5.9 {
        for i in 0..12 {
            let n = i as f64;
            let u = (t - LANDS) / (0.5 + 0.3 * rnd(n));
            if u < 1.0 {
                l.m.disc(10.0 + rnd(n + 3.0) * 100.0, 186.0 - rnd(n + 5.0) * 16.0 * u, (2.0 + 3.0 * rnd(n)) * (1.0 - u), if i % 2 == 1 { 0x8E93A8 } else { 0xC9CBDA });
            }
        }
    }
    cut(&mut l.b);
    cut(&mut l.m);
}

// ---- who's there

/// A bow tie, this far out to each side and this tall.
fn bow(x: &mut Px, y: f64, wide: f64, tall: f64, c: C) {
    let tone = tones(c);
    x.plate(80.0, y, &[(-wide, -tall), (-2.0, 0.0), (-wide, tall)], &tone);
    x.plate(80.0, y, &[(wide, -tall), (2.0, 0.0), (wide, tall)], &tone);
}
fn camera(x: &mut Px, col: C, c: f64) {
    slab(x, 96.0, 66.0, 40.0, 30.0, &tones(0x3B3E49));
    slab(x, 90.0, 72.0, 7.0, 18.0, &tones(0x6B7080));
    x.disc(92.0, 81.0, 7.0, 0x15171D);
    x.disc(92.0, 81.0, 5.0, RAIN);
    x.rect(102.0, 70.0, 12.0, 3.0, if (c * 1.5) % 1.0 < 0.5 { 0xFF4A4A } else { 0x5A1422 });
    slab(x, 124.0, 60.0, 8.0, 8.0, &tones(col));
    for q in [-12.0, 12.0] {
        x.line_by(116.0, 96.0, 116.0 + q, 122.0, 0x6B7080, 3.0);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    crew(t, cx, WAIT.1, l, vec![
        // ---- another one with a bow tie, through a hole: the sun is its hat
        Role::out(0.55, 6.5, spot(42.0, 466.0, 0.4)).down().look(190.0, 330.0 + 50.0 * bump(t, 2.15, 3.2)).back(|x, _, _| {
            x.oval(80.0, 82.0, 37.0, 30.0, 0x120C24);
            x.oval(80.0, 82.0, 34.0, 27.0, 0x2A2152);
        }).hold(move |x, col, _| {
            bow(x, 103.0, 12.0, 6.0, col);
            x.rect(78.0, 101.0, 4.0, 5.0, tones(col)[1]);
            turned(x, &sticker(Sticker::Sun), 80.0, mix(20.0, 52.0, keys(t, &[(2.9, 0.0), (3.2, 1.0)])), 0.1 * (c * 4.0).sin(), (1.15, 1.15));
        }),
        Role::out(0.7, 6.55, spot(196.0, 474.0, 0.38)).hat(headphones).hold(move |x, col, _| camera(x, col, c)).act(|q, k, _| {
            q.e.x += 9.0 * k * (1.0 - q.e.joy);
            q.e.y -= 7.0 * k * (1.0 - q.e.joy);
        }),
        // ---- the cue cards
        Role::out(0.85, 6.6, spot(302.0, 484.0, 0.34)).hold(move |x, col, _| {
            slab(x, 46.0, 96.0, 68.0, 22.0, &[0x5F6474, 0xC9CBDA, 0xF5F3EA, PURE, PURE]);
            let s = if t < 2.2 { "SMILE" } else if t < 4.4 { "TAPE?" } else if t < FALL { "OH DEAR" } else { "CUT!" };
            x.words(s, 80.0, 102.0, 2.0, tones(col)[1], None, flat);
        }).act(|q, k, _| {
            q.e.x += 6.0 * k * (1.0 - q.e.joy);
            q.e.y -= 6.0 * k * (1.0 - q.e.joy);
        }),
        Role::shelf(0.9, 6.5).hold(|x, col, _| {
            for i in -26..=26 {
                let h = 16.0 * (1.0 - (i as f64 / 27.0).powi(2)).sqrt();
                x.rect(80.0 + i as f64, 58.0 - h, 1.0, h, if (i + 27) / 9 % 2 == 1 { 0xF6F6F8 } else { col });
            }
            x.rect(79.0, 58.0, 2.0, 10.0, 0x3B3E49);
        }),
    ]);
}
/// A bow tie, and hair that's very well combed.
fn presenter(x: &mut Px) {
    bow(x, 104.0, 14.0, 7.0, 0xD8323F);
    x.rect(77.0, 101.0, 6.0, 6.0, tones(0xD8323F)[1]);
    let hair = tones(0x4A2F22);
    x.plate(80.0, 66.0, &[(-20.0, 4.0), (-22.0, -6.0), (-12.0, -14.0), (4.0, -17.0), (20.0, -12.0), (25.0, -2.0), (14.0, -6.0), (2.0, -2.0), (-10.0, -4.0)], &hair);
    x.line(64.0, 56.0, 80.0, 51.0, hair[4]);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, c) = (EYES, cx.c);
    let desk = spot(372.0, 384.0, 0.56);
    let p = path(t, &[(0.35, cx.home), (1.2, spot(376.0, 384.0, 0.56)), (2.35, spot(376.0, 384.0, 0.56)), (2.85, spot(326.0, 464.0, 0.54)), (2.95, spot(326.0, 464.0, 0.54)), (3.4, spot(336.0, 330.0, 0.54)), (3.75, desk), (6.5, desk), (7.6, cx.home)]);
    // ---- it follows what falls, picks it up and sticks it on again; then it gives up
    e.x -= 9.0 * keys(t, &[(1.3, 0.0), (1.5, 1.0), (1.8, 1.0), (2.0, 0.0), (2.2, 0.0), (2.4, 1.0), (3.5, 1.0), (3.65, 0.0), (3.9, 0.0), (4.1, 1.0), (4.35, 1.0), (4.6, 0.0)]);
    e.y += 9.0 * keys(t, &[(2.2, 0.0), (2.6, 1.0), (2.95, 1.0), (3.2, 0.0), (4.0, 0.0), (4.35, 1.0), (4.5, 1.0), (4.7, 0.0)]);
    e.lid = 0.34 * keys(t, &[(4.45, 0.0), (4.7, 1.0), (5.3, 1.0), (5.45, 0.0)]);
    e.blink(t, 1.9);
    e.blink(t, 4.85);
    e.joyful(t, 1.25, 1.85, 4.0);
    let oh = keys(t, &[(FALL, 0.0), (FALL + 0.15, 1.0), (5.95, 1.0), (6.1, 0.0)]);
    e.size = 1.0 + 0.13 * oh;
    e.x -= 9.0 * oh;
    let up = keys(t, &[(6.15, 0.0), (6.3, 1.0), (6.6, 1.0), (6.8, 0.0)]);
    e.y += 8.0 * oh - 7.0 * up;
    e.lid = e.lid.max(0.36 * up);
    e.joyful(t, 7.0, 7.6, 6.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let w = worn(t, 0.85, 6.6, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, presenter);
        if t <= 5.6 {
            return;
        }
        // (the cloud on its head)
        let y = keys(t, &[(5.6, -70.0), (6.0, 30.0), (6.1, 26.0), (6.8, 26.0), (7.2, -60.0)]);
        turned(x, &sticker(Sticker::Rain), 80.0, y + 6.0, 0.0, (2.0, 2.0));
        for i in (0..12).filter(|_| t > 6.0 && t < 6.85).map(f64::from) {
            x.rect(54.0 + rnd(i + 5.0) * 54.0, y + 24.0 + (c * 1.9 + rnd(i)) % 1.0 * 64.0, 2.0, 5.0, RAIN);
        }
    }));
    a
}
