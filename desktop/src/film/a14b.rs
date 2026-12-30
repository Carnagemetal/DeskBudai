//! Letterbox Spy: someone is at the door. The leader pushes a home-made periscope out through the letterbox, and whoever is out
//! there has brought one too. They stare at each other, and then the door is opened: a small mole with a bunch of flowers.

use super::a04::idle;
use super::a09::path;
use super::bits::*;
use super::t01::{SKIN, chat_only, tune};
use super::t17::{Clad, Out, clad, gasp, hand, plate, see};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::theme::gear;

/// The button, and where the story waits for it.
const PRESS: f64 = 5.3;
const WAIT: (f64, f64) = (5.05, 5.1);
/// The door is seen from its edge, here; its slot, and the ground.
const DOOR: f64 = 86.0;
const SLOT: f64 = 148.0;
const FLOOR: f64 = 186.0;
/// Where the other one is.
const THERE: f64 = 134.0;
const PINK: C = 0xF2A0A8;
const GOLDEN: C = 0xE9B63A;
const BLUE: C = 0x2F6EA8;
const WHITE: C = 0xFFFFFF;

pub const SCENE: Scene = Scene {
    id: "A14B",
    name: "Letterbox Spy",
    when: When::Door,
    len: |_| 9.2,
    wait: Some(WAIT),
    read: 0.9,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(500.0, 784.0, 780.0, 500.0, 0.2, Sine), (800.0, 622.0, 618.0, 800.0, 0.2, Sine), (1550.0, 500.0, 900.0, 300.0, 0.08, Square), (1900.0, 900.0, 800.0, 60.0, 0.1, Square), (2300.0, 700.0, 650.0, 90.0, 0.06, Square)];
        l.extend([(2750.0, 400.0, 700.0, 280.0, 0.08, Square), (3500.0, 880.0, 870.0, 60.0, 0.1, Square), (3700.0, 880.0, 870.0, 60.0, 0.1, Square), (3950.0, 1200.0, 250.0, 200.0, 0.14, Sine)]);
        l.extend(pop(PRESS));
        l.push((5760.0, 180.0, 420.0, 330.0, 0.09, Hiss));
        l.extend(tune(6.35, &[659.0, 784.0, 988.0, 1319.0], 0.11, 110.0, Square));
        l.push((7650.0, 300.0, 120.0, 300.0, 0.1, Hiss));
        l
    },
    sample: || Said::new("FRONT DOOR", "Someone is at the door", &["Open It", "OK"], false),
    paint,
    words: |t, _, g| g.all_by(|_| (keys(t, &[(0.3, 1.0), (0.7, 0.1), (7.7, 0.1), (8.3, 1.0)]), 0.0, 0.0)),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| card(t, cx, g, PRESS)),
    ..USUAL
};

/// The card, till a little after its button is pressed. (The other callers have it too.)
pub(super) fn card(t: f64, cx: &Cx, g: &mut G, press: f64) {
    let k = keys(t, &[(0.55, 0.0), (0.9, 1.0), (press + 0.36, 1.0), (press + 0.66, 0.0)]);
    g.notice(14.0, 134.0, 420.0, k, cx.press(t, press, press + 0.3));
}
/// A flat box with a bright edge and a dark one.
pub(super) fn panel(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    let t = tones(c);
    x.rect(px, y, w, h, c);
    x.rect(px, y, w, 1.0, t[4]);
    x.rect(px, y, 1.0, h, t[3]);
    x.rect(px, y + h - 1.0, w, 1.0, t[0]);
    x.rect(px + w - 1.0, y, 1.0, h, t[1]);
}
/// How far the two periscopes are out: this side's, and the other one's.
fn ours(t: f64) -> f64 {
    keys(t, &[(1.55, 0.0), (2.05, 1.0), (3.95, 1.0), (4.15, 0.0), (4.65, 0.0), (5.0, 0.55), (PRESS + 0.1, 0.55), (PRESS + 0.4, 0.0)])
}
fn theirs(t: f64) -> f64 {
    keys(t, &[(2.75, 0.0), (3.15, 1.0), (3.95, 1.0), (4.12, 0.0), (4.7, 0.0), (5.05, 0.6), (PRESS + 0.2, 0.6), (PRESS + 0.4, 0.0)])
}
/// While they wait they look the other way now and then.
fn about(t: f64, cx: &Cx, from: f64) -> f64 {
    from * (1.0 - ease((cx.c - t - 0.5) / 0.5) * (1.0 - (cx.c * 1.3).cos()))
}

// ---------------------------------------------------------------------------- what's drawn ---

/// Inside, on the left: wallpaper, and coats on their hooks.
fn hall() -> std::rc::Rc<Pic> {
    pic("a14b hall", 88, 150, (0.0, 0.0), |x| {
        x.rect(0.0, 0.0, 88.0, 150.0, 0x5A3A5E);
        for i in (4..88).step_by(12) {
            for j in 0..9 {
                let (a, b) = ((i + j % 2 * 6) as f64, 6.0 + j as f64 * 12.0);
                x.disc(a, b, 2.0, 0x6E4A72);
                x.rect(a - 1.0, b + 3.0, 3.0, 1.0, 0x4A2E4E);
            }
        }
        x.rect(0.0, 104.0, 88.0, 3.0, 0xD9C2A0);
        panel(x, 0.0, 107.0, 88.0, 37.0, 0x8A6A7E);
        for i in (3..88).step_by(17) {
            panel(x, i as f64, 111.0, 14.0, 28.0, 0x96768A);
        }
        x.rect(0.0, 144.0, 88.0, 8.0, 0x7A4E30);
        for a in [14.0, 24.0, 34.0] {
            x.rect(a, 84.0, 2.0, 6.0, 0xC9962E);
        }
        x.rect(10.0, 83.0, 32.0, 3.0, 0x7A4E30);
        plate(x, 16.0, 88.0, &[(-4.0, 0.0), (5.0, 0.0), (8.0, 18.0), (-7.0, 18.0)], 0xD8434E);
        x.line_by(34.0, 88.0, 34.0, 108.0, 0x3A4A8A, 2.0);
        plate(x, 34.0, 90.0, &[(-2.0, 0.0), (2.0, 0.0), (4.0, 16.0), (-4.0, 16.0)], 0x3A4A8A);
    })
}
/// Outside, on the right: a street in the evening, and a lamp.
fn street(b: &mut Px) {
    b.bands(160.0, 44.0, FLOOR, &[0x2E3E78, 0x44559A, 0x7270AE, 0xB9829C, 0xEDA688, 0xF8C89A]);
    for i in (0..9).map(f64::from) {
        b.dot(92.0 + rnd(i) * 66.0, 48.0 + rnd(i + 3.0) * 30.0, 0xE8E0FF);
    }
    for i in 0..4 {
        let (x, h) = (94.0 + i as f64 * 19.0, 22.0 + rnd(i as f64 + 2.0) * 14.0);
        plate(b, x, 150.0, &[(0.0, 0.0), (0.0, -h), (9.0, -h - 9.0), (18.0, -h), (18.0, 0.0)], 0x4A4A78);
        b.rect(x + 5.0, 155.0 - h, 4.0, 5.0, 0xFFD98A);
        b.rect(x + 11.0, 155.0 - h, 4.0, 5.0, if i % 2 == 1 { 0xFFD98A } else { 0x2E3058 });
    }
    b.rect(88.0, 150.0, 72.0, 40.0, 0x3F6A4A);
    for i in (0..50).map(f64::from) {
        b.rect(88.0 + rnd(i) * 72.0, 151.0 + rnd(i + 9.0) * 30.0, 1.0, 2.0, if rnd(i) > 0.5 { 0x5E8E5A } else { 0x2E5240 });
    }
    b.rect(88.0, FLOOR - 2.0, 72.0, 8.0, 0x8A8298);
    for i in (88..160).step_by(12) {
        b.rect(i as f64, FLOOR - 2.0, 1.0, 8.0, 0x5E586E);
    }
    b.rect(151.0, 108.0, 2.0, 70.0, 0x23252D);
    panel(b, 147.0, 98.0, 10.0, 11.0, 0xFFE291);
    b.glow(152.0, 103.0, 22, 0xFFD98A, 0.5);
}
fn mole(x: &mut Px, px: f64, y: f64, lift: f64) {
    x.oval(px, y - 9.0, 10.0, 11.0, 0x2A2236);
    x.oval(px - 0.5, y - 10.0, 9.0, 10.0, 0x4A3E5E);
    x.oval(px, y - 3.0, 6.0, 5.0, 0x6A5A7E);
    x.oval(px - 7.0, y - 10.0, 4.0, 3.0, PINK);
    x.disc(px - 8.0, y - 11.0, 1.6, 0xFFD9DC);
    for q in [-1.0, 5.0] {
        x.ring(px + q - 1.0, y - 15.0, 3.0, GOLDEN);
        x.rect(px + q - 1.0, y - 16.0, 1.0, 2.0, WHITE);
    }
    x.rect(px + 7.0, y - 22.0, 3.0, 5.0, 0x4A3E5E);
    plate(x, px + 1.0, y - 18.0, &[(-8.0, 0.0), (-6.0, -5.0), (6.0, -5.0), (8.0, 0.0)], 0x3F9A6C);
    x.oval(px - 9.0, y - 3.0 - lift, 3.0, 2.0, PINK);
    x.oval(px + 9.0, y - 3.0, 3.0, 2.0, PINK);
}
/// The top of a periscope, turned this far (nought: towards us).
fn lens(x: &mut Px, px: f64, y: f64, turn: f64, c: C) {
    panel(x, px - 3.0, y, 6.0, 3.0, dark(c, 0.2));
    panel(x, px - 5.0, y - 9.0, 10.0, 10.0, c);
    if turn.cos() > -0.3 {
        let a = px + turn.sin() * 5.0;
        x.disc(a, y - 4.0, 3.6, 0x23252D);
        x.disc(a, y - 4.0, 2.6, 0x9AE0FF);
        x.dot(a - 1.0, y - 6.0, WHITE);
    }
}
/// The flowerpot by the step, and whoever is behind it.
fn visitor(m: &mut Px, t: f64, cx: &Cx) {
    let (up, out) = (keys(t, &[(PRESS + 0.75, 0.0), (PRESS + 1.2, 1.0)]), theirs(t));
    let hop = up * 3.0 * (t * 6.0).sin().abs();
    if up > 0.0 {
        mole(m, THERE, FLOOR - 14.0 + 26.0 * (1.0 - up) - hop, 3.0 * (t * 8.0).sin());
    }
    if out > 0.0 {
        let y = FLOOR - 22.0 - out * 32.0;
        m.rect(THERE - 2.0, y, 5.0, 60.0, 0x7A4E8A);
        m.rect(THERE - 2.0, y, 1.0, 60.0, 0xB98ACF);
        for j in (0..50).step_by(9) {
            m.rect(THERE - 2.0, y + j as f64 + 4.0, 5.0, 2.0, 0x5A3468);
        }
        lens(m, THERE, y, about(t, cx, keys(t, &[(2.9, 1.4), (3.2, -1.4)])), 0x9468BA);
    }
    panel(m, THERE - 14.0, FLOOR - 20.0, 28.0, 4.0, 0xD9774A);
    plate(m, THERE, FLOOR - 16.0, &[(-12.0, 0.0), (12.0, 0.0), (9.0, 18.0), (-9.0, 18.0)], 0xB85A34);
    for i in (0..15).filter(|i| up <= 0.0 || *i < 3 || *i > 11) {
        let n = i as f64;
        let h = 7.0 + 5.0 * rnd(n);
        for j in super::t01::upto(h) {
            m.rect(THERE - 12.0 + n * 1.7 + (j * 0.3 + n).sin() * 1.2, FLOOR - 20.0 - j, 2.0, 1.0, if j > h - 4.0 { [0xFF8FB8, 0xFFD36A, WHITE][i % 3] } else { 0x4FA052 });
        }
    }
    if up > 0.3 {
        // (a bunch of flowers)
        let y = FLOOR - 26.0 - hop;
        for i in 0..7 {
            let (s, c) = (-2.4 + i as f64 * 0.28).sin_cos();
            m.line(THERE - 12.0, y + 6.0, THERE - 14.0 + c * 13.0, y - 6.0 + s * 6.0, 0x4FA052);
            m.disc(THERE - 14.0 + c * 14.0, y - 7.0 + s * 7.0, 3.0, [0xFF6FA0, 0xFFD36A, WHITE, LILAC][i % 4]);
            m.rect(THERE - 15.0 + c * 14.0, y - 8.0 + s * 7.0, 2.0, 2.0, 0xFFF1B8);
        }
        plate(m, THERE - 12.0, y + 3.0, &[(-3.0, 0.0), (3.0, 0.0), (1.0, 9.0), (-1.0, 9.0)], 0xF1EBDA);
    }
    if up >= 1.0 {
        for i in (0..4).map(f64::from) {
            gear::gem(m, 112.0 + i * 7.0 + 2.0 * (t * 3.0 + i).sin(), 148.0 - (t * 0.6 + i / 4.0) % 1.0 * 26.0, 2.0, 0xFF6FA0, t);
        }
    }
}
/// The door from its edge; its flap rattles as someone knocks. Then it swings open.
fn door(m: &mut Px, t: f64) {
    let open = keys(t, &[(PRESS + 0.45, 0.0), (PRESS + 0.95, 1.0)]);
    let (w, deep) = (8.0 + 16.0 * open, FLOOR - 100.0);
    panel(m, DOOR - 4.0, 96.0, 12.0, 4.0, 0xD9C2A0);
    if open > 0.02 {
        plate(m, DOOR, 100.0, &[(0.0, 0.0), (w, 5.0 * open), (w, deep + 4.0 * open), (0.0, deep)], BLUE);
        for (y, h) in [(8.0, 30.0), (56.0, 24.0)] {
            plate(m, DOOR, 100.0 + y, &[(w * 0.18, 0.0), (w * 0.82, 3.0 * open), (w * 0.82, h + 3.0 * open), (w * 0.18, h)], 0x285E92);
        }
        plate(m, DOOR, SLOT - 3.0, &[(w * 0.2, 0.0), (w * 0.8, 2.0 * open), (w * 0.8, 7.0 + 2.0 * open), (w * 0.2, 7.0)], 0xC9962E);
        return;
    }
    panel(m, DOOR, 100.0, 6.0, deep, BLUE);
    m.rect(DOOR - 1.0, SLOT - 4.0, 8.0, 9.0, 0xC9962E);
    m.rect(DOOR - 1.0, SLOT - 4.0, 8.0, 1.0, 0xFFF1B8);
    m.rect(DOOR - 1.0, SLOT - 1.0, 8.0, 4.0, 0x12141E);
    let flap = if ours(t) > 0.05 { 1.0 } else if t > 0.5 && t < 1.2 { 0.5 * (t * 14.0).sin().abs() } else { 0.0 };
    if flap > 0.0 {
        m.line_by(DOOR + 7.0, SLOT - 3.0, DOOR + 7.0 + 5.0 * flap, SLOT + 1.0 - 5.0 * flap, GOLDEN, 2.0);
    }
    m.disc(DOOR - 2.0, 164.0, 2.0, GOLDEN);
}
/// Along through the slot, then up.
fn periscope(m: &mut Px, t: f64, cx: &Cx) {
    const STEEL: C = 0x8A93A8;
    let out = ours(t);
    if out <= 0.0 {
        return;
    }
    let (y, x, up) = (SLOT + 1.0, mix(DOOR - 14.0, DOOR + 17.0, (out * 1.8).min(1.0)), cl(out * 1.8 - 0.8));
    m.rect(44.0, y - 2.0, x - 44.0, 5.0, STEEL);
    m.rect(44.0, y - 2.0, x - 44.0, 1.0, 0xE8ECF6);
    for i in super::t01::steps(50.0, x, 9.0) {
        m.rect(i, y - 2.0, 2.0, 5.0, 0x5E6680);
    }
    if up > 0.0 {
        let h = up * 17.0;
        m.rect(x - 3.0, y - h, 5.0, h + 3.0, STEEL);
        m.rect(x - 3.0, y - h, 1.0, h + 3.0, 0xE8ECF6);
        lens(m, x, y - h, about(t, cx, keys(t, &[(2.0, 0.0), (2.3, 1.3), (2.7, 1.3), (3.1, -1.2), (3.3, -1.2), (3.55, 1.4)])), 0xD8434E);
    }
    m.rect(DOOR, SLOT - 6.0, 6.0, 3.0, BLUE);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.2, 0.0), (0.8, 1.0), (7.75, 1.0), (8.3, 0.0)]);
    if on <= 0.0 {
        return;
    }
    street(&mut l.b);
    l.b.stamp(&hall(), 0.0, 42.0);
    visitor(&mut l.m, t, cx);
    door(&mut l.m, t);
    periscope(&mut l.m, t, cx);
    // (knock, knock)
    for i in 0..3 {
        let u = (t - 0.45 - i as f64 * 0.18) / 0.6;
        if t > 0.35 && t < 1.4 && u > 0.0 && u < 1.0 {
            for a in 0..11 {
                let (s, c) = (-0.8 + a as f64 * 0.16).sin_cos();
                l.m.rect(DOOR + 12.0 + c * (4.0 + 22.0 * u), 128.0 + s * (4.0 + 22.0 * u), 2.0, 2.0, 0xFFE291);
            }
        }
    }
    if t > 3.4 && t < 4.0 {
        for x in [DOOR + 17.0, THERE] {
            l.m.words("!", x, 112.0 - 3.0 * (t * 20.0).sin(), 3.0, 0xFFD94A, Some(0x140D24), flat);
        }
    }
    chat_only(l);
    l.b.thin(on);
    l.m.thin(on);
}

// ------------------------------------------------------------------------------- everybody ---

/// A detective's hat with its flaps tied up.
fn sleuth(x: &mut Px, c: C) {
    plate(x, 80.0, 68.0, &[(-20.0, 0.0), (-18.0, -10.0), (-10.0, -18.0), (10.0, -18.0), (18.0, -10.0), (20.0, 0.0)], c);
    for i in (-16..18).step_by(8) {
        for (j, a) in [(0.0, 0.0), (7.0, 4.0)] {
            x.rect(80.0 + i as f64 + a, 53.0 + j, 4.0, 4.0, dark(c, 0.22));
        }
    }
    plate(x, 58.0, 64.0, &[(-6.0, -1.0), (5.0, -6.0), (4.0, 4.0)], dark(c, 0.2));
    plate(x, 102.0, 64.0, &[(6.0, -1.0), (-5.0, -6.0), (-4.0, 4.0)], dark(c, 0.2));
    plate(x, 80.0, 51.0, &[(-1.0, 0.0), (-7.0, -5.0), (-2.0, -5.0), (0.0, -2.0), (4.0, -6.0), (7.0, -3.0)], c);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let (hall, step) = (Spot { x: 92.0, y: 418.0, s: 0.54 }, Spot { x: 120.0, y: 404.0, s: 0.54 });
    let mut p = path(t, &[(0.3, cx.home), (1.2, hall), (PRESS + 0.15, hall), (PRESS + 0.85, step), (7.3, step), (8.5, cx.home)]);
    // (down behind the door: it's been seen)
    let ducks = bump(t, 3.98, 4.7);
    p.y += 34.0 * ducks;
    let peeps = keys(t, &[(1.4, 0.0), (1.65, 1.0), (3.95, 1.0), (4.1, 0.0), (4.7, 0.0), (4.95, 1.0), (PRESS, 1.0), (PRESS + 0.15, 0.0)]);
    e.size *= 1.0 + 0.1 * peeps;
    e.x += peeps * (7.0 + 4.0 * (cx.c * 1.8).sin());
    e.lid = if t < 3.4 || t > 4.6 { 0.24 * peeps } else { 0.0 };
    gasp(&mut e, keys(t, &[(3.42, 0.0), (3.55, 1.2), (3.95, 1.2), (4.1, 0.0)]));
    e.x += 3.2 * ducks * (t * 14.0).sin();
    see(&mut e, (p.x, p.y), (380.0, 440.0), keys(t, &[(PRESS + 0.5, 0.0), (PRESS + 0.8, 1.0), (7.1, 1.0), (7.3, 0.0)]));
    e.blink(t, 2.4);
    e.blink(t, 5.12);
    e.joyful(t, 6.45, 8.3, 8.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let w = clad(t, 0.95, 7.4, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| sleuth(x, 0x8A6A4A));
        let looks = clad(t, 1.35, PRESS + 0.1, 0);
        if looks > 0.0 {
            thinned(x, looks, |x| {
                for s in [-1.0, 1.0] {
                    x.ring_by(80.0 + s * 14.7 + e.x / SQ, 80.0 + e.y / SQ, (11.5, 13.5), 0x5E6680, 3.0);
                }
                x.line_by(106.0, 90.0, 100.0, r(80.0 + (SLOT * CP - p.y + 3.0) / (SQ * p.s)), 0x8A93A8, 5.0);
                hand(x, 60.0, 102.0, SKIN);
                hand(x, 102.0, 104.0, SKIN);
            });
        }
    }));
    a
}
/// One has a hand on the wall, one an ear to the brass, and the rest have cardboard periscopes of their own.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let out = match i {
            0 => Some(Out { x: 46.0, y: 494.0, s: 0.32, from: 0.6, till: 7.4, long: 1.05, right: true }),
            1 => Some(Out { x: 192.0, y: 494.0, s: 0.3, from: 0.75, till: 7.3, long: 1.05, right: true }),
            _ => None,
        };
        let k = out.map_or(0.0, |o| o.send(q, cx, i, t));
        match i {
            0 => {
                see(&mut q.e, (q.x, q.y), (200.0, 400.0), k);
                gasp(&mut q.e, bump(t, 3.45, 4.2));
                q.e.y += 9.0 * k * bump(t, 4.0, 4.8);
                q.e.joyful(t, 6.4, 7.3, 6.0);
            }
            1 => {
                q.e.x -= 4.0 * k;
                gasp(&mut q.e, bump(t, 3.45, 4.2));
                see(&mut q.e, (q.x, q.y), (360.0, 460.0), if t > PRESS { k } else { 0.0 });
                q.e.joyful(t, 6.4, 7.2, 6.0);
            }
            _ => {
                gasp(&mut q.e, 0.8 * bump(t, 3.45, 4.2));
                q.e.joyful(t, 6.4, 7.2, 6.0);
            }
        }
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        let now = cx.c;
        Clad { on: 0.75, off: 7.35, face: None }.wear(q, i, t, out, move |x| sleuth(x, c), move |x| match i {
            0 => {
                x.line_by(96.0, 96.0, 106.0, 66.0, SKIN, 3.0);
                hand(x, 106.0, 64.0, SKIN);
            }
            1 => {
                let up = keys(t, &[(PRESS, 0.0), (PRESS + 0.3, 14.0)]);
                x.rect(104.0, 92.0 - up, 14.0, 5.0, 0xC9962E);
                x.rect(104.0, 92.0 - up, 14.0, 1.0, 0xFFF1B8);
                hand(x, 102.0, 94.0 - up, SKIN);
            }
            _ => {
                let (d, h) = ((now * 1.7 + n).sin(), 10.0 + 18.0 * ours(t));
                x.rect(104.0, 106.0 - h, 6.0, h, 0xB08A5E);
                x.rect(104.0, 106.0 - h, 1.0, h, 0xD9BE94);
                panel(x, 101.0 + 2.0 * d, 102.0 - h, 11.0, 8.0, 0xB08A5E);
                x.disc(106.0 + 4.0 * d, 106.0 - h, 2.6, 0x9AE0FF);
                hand(x, 102.0, 104.0, SKIN);
            }
        });
    }
}
