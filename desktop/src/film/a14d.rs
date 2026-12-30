//! Guard Dog: someone is outside, and there's a terrible bark and a shadow as big as the house. Everyone hides under a saucepan;
//! then the hedge opens, and it's a very small dog with a lamp, barking through a watering can.

use super::a04::idle;
use super::a09::path;
use super::a14b::{card, panel};
use super::bits::*;
use super::t01::{SKIN, chat_only, cut, field_row, tune};
use super::t17::{Clad, Out, clad, gasp, hand, plate, see};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::theme::gear;

/// The button, and where the story waits for it; the barks; and where the hedge begins.
const PRESS: f64 = 5.1;
const WAIT: (f64, f64) = (4.9, 4.95);
const BARKS: [f64; 6] = [0.95, 1.35, 2.35, 2.75, 3.9, 4.3];
const YIPS: [f64; 4] = [6.2, 6.5, 7.0, 7.25];
const HEDGE: f64 = 152.0;
const INK: C = 0x1A1016;
const STEEL: C = 0x8A93A8;

pub const SCENE: Scene = Scene {
    id: "A14D",
    name: "Guard Dog",
    when: When::Door,
    len: |_| 9.1,
    wait: Some(WAIT),
    read: 0.9,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = BARKS.iter().flat_map(|a| [(a * 1000.0, 190.0, 80.0, 170.0, 0.3, Square), (a * 1000.0, 700.0, 200.0, 110.0, 0.2, Hiss)]).collect();
        l.extend(pop(PRESS));
        l.push((5550.0, 900.0, 300.0, 420.0, 0.12, Hiss));
        l.extend(YIPS.map(|a| (a * 1000.0, 1300.0, 900.0, 70.0, 0.12, Square)));
        l.extend(tune(6.55, &[784.0, 988.0, 1175.0], 0.09, 110.0, Square));
        l
    },
    sample: || Said::new("FRONT DOOR", "There is somebody outside", &["Go And See", "OK"], false),
    paint,
    words: |t, _, g| g.all_by(|i| (keys(t, &[(0.3, 1.0), (0.7, 0.1), (7.6, 0.1), (8.2, 1.0)]), 4.0 * loud(t) * (t * 50.0 + i as f64).sin(), 0.0)),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| card(t, cx, g, PRESS)),
    shake: |t| 3.6 * loud(t),
    ..USUAL
};

/// How loud the barking still is; how frightened everybody is by it; and how far the hedge has parted.
fn loud(t: f64) -> f64 {
    BARKS.iter().map(|a| jolt(t, *a, 1.0, 8.0)).sum()
}
fn fright(t: f64) -> f64 {
    BARKS.iter().map(|a| keys(t, &[(a - 0.06, 0.0), (a + 0.12, 1.0), (a + 0.2, 1.0), (a + 0.42, 0.0)])).fold(0.0, f64::max)
}
fn parted(t: f64) -> f64 {
    keys(t, &[(PRESS + 0.45, 0.0), (PRESS + 0.95, 1.0)])
}

// ---------------------------------------------------------------------------- what's drawn ---

fn hedge() -> std::rc::Rc<Pic> {
    pic("a14d hedge", 100, 60, (0.0, 0.0), |x| {
        for i in (0..100).map(f64::from) {
            x.rect(i, 5.0 + 3.0 * (i * 0.3).sin() + 2.0 * (i * 0.71).sin(), 1.0, 60.0, 0x2F6E3E);
        }
        for i in 0..420 {
            let (a, b) = (rnd(i as f64) * 98.0, 5.0 + rnd(i as f64 + 500.0) * 54.0);
            if x.get(a, b).is_some() {
                x.rect(a, b, 3.0, 2.0, [0x3F8A4A, 0x5CB05A, 0x245A34, 0x8AD06A][i % 4]);
                x.dot(a + 1.0, b - 1.0, 0x4FA052);
            }
        }
        for i in (0..9).map(f64::from) {
            let (a, b) = (6.0 + rnd(i + 40.0) * 88.0, 16.0 + rnd(i + 60.0) * 36.0);
            x.disc(a, b, 2.0, 0xFF8FB8);
            x.dot(a, b, 0xFFF1B8);
        }
    })
}
/// The shadow of the terrible dog, `s` big, its jaws open or not.
fn beast(x: &mut Px, px: f64, y: f64, s: f64, open: bool) {
    const SHADOW: C = 0x6E3A4E;
    let o = f64::from(open);
    let l = [(-30.0, 0.0), (-27.0, -24.0), (-20.0, -37.0), (-21.0, -53.0), (-11.0, -43.0), (-7.0, -52.0), (0.0, -41.0), (8.0, -39.0), (13.0, -33.0), (33.0, -32.0 - o * 3.0), (38.0, -34.0 - o * 3.0), (40.0, -29.0 - o * 3.0), (37.0, -25.0 - o), (16.0, -23.0), (34.0, -20.0 + o * 5.0), (31.0, -13.0 + o * 5.0), (14.0, -12.0), (16.0, 0.0)];
    x.plate(px, y, &l.map(|(a, b)| (a * s, b * s)), &[SHADOW; 5]);
    for i in (0..4).map(f64::from) {
        x.rect(px + (20.0 + i * 4.0) * s, y - 15.0 * s, 2.0 * s, 2.0 * s, 0xF0B08A);
    }
    x.rect(px + s, y - 31.0 * s, 5.0, 3.0, 0xFFE0B0);
}
/// The dog itself.
fn pup(x: &mut Px, px: f64, y: f64, t: f64, yips: bool) {
    const BROWN: C = 0x8A5A28;
    x.line_by(px - 7.0, y - 7.0, px - 11.0, y - 12.0 + (t * 22.0).sin() * 1.5, 0xE0A860, 2.0);
    x.oval(px - 2.0, y - 5.0, 6.0, 4.0, BROWN);
    x.oval(px - 2.5, y - 5.5, 5.2, 3.4, 0xE8B468);
    for q in [-6.0, -3.0, 1.0, 3.0] {
        x.rect(px + q, y - 2.0, 2.0, 3.0, 0xC98F48);
    }
    x.disc(px + 5.0, y - 11.0, 5.4, BROWN);
    x.disc(px + 4.6, y - 11.4, 4.8, 0xF0C47E);
    plate(x, px + 1.0, y - 15.0, &[(0.0, 0.0), (-4.0, 3.0), (-3.0, 8.0), (1.0, 5.0)], BROWN);
    plate(x, px + 8.0, y - 15.0, &[(0.0, 0.0), (4.0, 3.0), (3.0, 8.0), (-1.0, 5.0)], BROWN);
    for (a, b) in [(3.0, 13.0), (7.0, 13.0), (5.0, 10.0)] {
        x.rect(px + a, y - b, 2.0, 2.0, INK);
    }
    if yips {
        x.rect(px + 4.0, y - 8.0, 4.0, 3.0, 0xD8434E);
    }
    x.rect(px + 1.0, y - 7.0, 8.0, 2.0, 0xD8434E);
}
/// The front of the house in the evening, with a low light on it.
fn house(b: &mut Px) {
    b.bands(160.0, 44.0, 110.0, &[0x3E3A78, 0x6A5290, 0xA8708E, 0xE89A7A, 0xF8C07A]);
    b.rect(0.0, 92.0, 160.0, 98.0, 0xE0A07E);
    for row in 0..17 {
        for i in (0..172).step_by(12) {
            let (i, j) = (i as f64, row as f64 * 6.0);
            b.rect(i - (row % 2) as f64 * 6.0, 92.0 + j, 11.0, 5.0, if rnd(i + j) > 0.7 { 0xD9946E } else { 0xE4A886 });
        }
    }
    b.glow(70.0, 140.0, 60, 0xFFE0B0, 0.7);
    panel(b, 0.0, 88.0, 160.0, 5.0, 0x8A4A4E);
    for i in (0..160).step_by(10) {
        plate(b, i as f64, 80.0, &[(0.0, 8.0), (2.0, 0.0), (8.0, 0.0), (10.0, 8.0)], 0xA85A5A);
    }
    panel(b, 128.0, 106.0, 24.0, 82.0, 0x4A6A9A);
    panel(b, 132.0, 110.0, 16.0, 19.0, 0xFFE0A0);
    b.disc(147.0, 152.0, 1.6, 0xFFE291);
}
/// What makes the shadow: a very small dog, a lamp, and a watering can to bark through.
fn culprit(m: &mut Px, t: f64) {
    let hop = if t > 6.6 && t < 7.6 { ((t - 6.6) * 8.0).sin().abs() * 7.0 } else { 0.0 };
    panel(m, 58.0, 178.0, 30.0, 10.0, 0x8A5A30);
    m.rect(58.0, 182.0, 30.0, 1.0, 0x5F3C1E);
    pup(m, 70.0, 177.0 - hop, t, YIPS.iter().any(|a| t > *a && t < a + 0.14));
    plate(m, 82.0, 166.0, &[(0.0, 0.0), (13.0, -7.0), (13.0, 9.0), (0.0, 4.0)], 0xF5B53A);
    m.rect(83.0, 170.0, 2.0, 8.0, STEEL);
    panel(m, 40.0, 176.0, 9.0, 9.0, 0x4A4D66);
    m.disc(49.0, 180.0, 4.0, 0xFFF6C8);
    m.glow(54.0, 178.0, 12, 0xFFF1B8, 0.4);
    if t > 6.18 {
        m.words("YIP", 46.0, if t > 6.95 { 147.0 } else { 150.0 }, 2.0, 0xFFF1B8, Some(0x4A2438), flat);
    }
}
/// The one with the post, up the lamp post.
fn postman(b: &mut Px, now: f64, open: f64) {
    const COAT: C = 0x3A6AB0;
    b.rect(107.0, 96.0, 3.0, 94.0, 0x23252D);
    b.rect(107.0, 96.0, 1.0, 94.0, 0x5E6680);
    panel(b, 103.0, 98.0, 11.0, 10.0, 0xFFE291);
    let (x, y, calm) = (108.0 + 1.2 * (now * 30.0).sin() * (1.0 - open), 132.0, open > 0.9);
    plate(b, x, y, &[(-6.0, 0.0), (6.0, 0.0), (7.0, 16.0), (-7.0, 16.0)], COAT);
    for s in [-1.0, 1.0] {
        b.line_by(x + s * 6.0, y + 3.0, x - s, y + 8.0, 0x2A5090, 3.0);
        b.line_by(x + s * 5.0, y + 15.0, x - s * 2.0, y + 21.0, 0x2A3A6A, 3.0);
    }
    b.disc(x, y - 5.0, 6.0, 0xF0C49A);
    plate(b, x, y - 8.0, &[(-7.0, 0.0), (-6.0, -5.0), (6.0, -5.0), (7.0, 0.0)], COAT);
    b.rect(x - 9.0, y - 8.0, 8.0, 2.0, 0x23252D);
    for q in [-4.0, 2.0] {
        b.rect(x + q, y - 6.0, 2.0, if calm { 1.0 } else { 3.0 }, INK);
    }
    if !calm {
        b.disc(x, y - 1.0, 1.6, 0x7A2A2A);
    }
    panel(b, x - 13.0, y + 4.0, 9.0, 6.0, 0xF5EFDC);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.2, 0.0), (0.8, 1.0), (7.7, 1.0), (8.25, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let (w, open) = (loud(t), parted(t));
    house(&mut l.b);
    if open < 1.0 {
        let s = 1.62 + 0.12 * w + 0.03 * (cx.c * 2.2).sin();
        beast(&mut l.b, 62.0, 186.0, s * (1.0 - 0.75 * open), w > 0.25);
    }
    if t > PRESS + 0.3 {
        culprit(&mut l.m, t);
    }
    postman(&mut l.b, cx.c, open);
    // the hedge, in two halves
    let shake = 1.6 * w * (t * 70.0).sin();
    l.f.stamp(&hedge(), -22.0 - 62.0 * open + shake, HEDGE - 6.0);
    l.f.with(|f| {
        f.shift(r(178.0 + 62.0 * open - shake), HEDGE - 5.0);
        f.scale(-1.0, 1.0);
        f.show(&hedge().px, 0.0, 0.0);
    });
    for a in BARKS {
        l.f.burst(t, a, (72.0, HEDGE), 16, 60.0, &[0x5CB05A, 0x8AD06A, 0x2F6E3E], 0.7, 70.0, a * 9.0);
        let u = (t - a) / 0.37;
        if u > 0.0 && u < 1.0 {
            l.f.words("WOOF!", 62.0 + 6.0 * (a % 1.0), 160.0 - 5.0 * u, if u < 0.12 { 5.0 } else { 4.0 }, 0xFFF1B8, Some(0x4A1A2A), flat);
        }
    }
    chat_only(l);
    l.b.thin(on);
    l.m.thin(on);
    l.f.thin(on);
}

// ------------------------------------------------------------------------------- everybody ---

/// A saucepan, upside down.
fn saucepan(x: &mut Px, c: C) {
    plate(x, 80.0, 68.0, &[(-20.0, 0.0), (-19.0, -17.0), (19.0, -17.0), (20.0, 0.0)], STEEL);
    x.rect(60.0, 50.0, 40.0, 3.0, 0xC6CDE0);
    x.rect(62.0, 54.0, 3.0, 12.0, 0xE8ECF6);
    panel(x, 99.0, 56.0, 24.0, 5.0, 0x2A2F40);
    x.rect(61.0, 65.0, 39.0, 3.0, c);
}
fn colander(x: &mut Px, c: C) {
    x.oval(80.0, 65.0, 20.0, 15.0, dark(c, 0.3));
    x.clear(50.0, 67.0, 60.0, 16.0);
    x.oval(79.0, 64.0, 18.0, 13.0, c);
    x.clear(50.0, 67.0, 60.0, 16.0);
    for i in (-14..15).step_by(5) {
        for j in [0.0, 4.0, 8.0] {
            x.rect(80.0 + i as f64, 54.0 + j, 2.0, 2.0, 0x171326);
        }
    }
    x.rect(57.0, 65.0, 46.0, 3.0, light(c, 0.4));
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, w) = (EYES, fright(t));
    let (hides, sees) = (Spot { x: 384.0, y: 412.0, s: 0.52 }, Spot { x: 378.0, y: 414.0, s: 0.52 });
    let mut p = path(t, &[(0.3, cx.home), (1.0, hides), (PRESS + 0.1, hides), (PRESS + 0.95, sees), (7.25, sees), (8.4, cx.home)]);
    p.y += 54.0 * keys(t, &[(0.95, 0.0), (1.05, 1.0), (1.9, 1.0), (2.2, 0.0), (2.34, 0.0), (2.44, 1.0), (3.2, 1.0), (3.5, 0.0), (3.9, 0.0), (4.0, 1.0), (4.6, 1.0), (4.9, 0.2), (PRESS + 0.1, 0.2), (PRESS + 0.4, 0.0)]);
    e.x += 2.5 * w * (t * 40.0).sin();
    see(&mut e, (p.x, p.y), (150.0, 470.0), 0.8 * (1.0 - cl(w * 2.0)) * keys(t, &[(1.3, 0.0), (1.6, 1.0), (7.0, 1.0), (7.2, 0.0)]));
    gasp(&mut e, 0.8 * w);
    e.open *= 1.0 - 0.3 * w;
    gasp(&mut e, bump(t, PRESS + 0.8, PRESS + 1.3));
    e.blink(t, 3.3);
    e.blink(t, 4.95);
    e.joyful(t, 6.45, 8.2, 8.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let (on, row) = (clad(t, 0.75, 7.2, 0), field_row(p.y, p.s));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, on, |x| saucepan(x, PURPLE));
        cut(x, row);
    }));
    a
}
/// One is in the hedge, one looks out of the window, and the rest hold wooden spoons.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let w = fright(t);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let out = match i {
            0 => Some(Out { x: 62.0, y: 404.0, s: 0.34, from: 0.6, till: 7.15, long: 1.05, right: true }),
            1 => Some(Out { x: 396.0, y: 326.0, s: 0.3, from: 0.7, till: 7.0, long: 1.05, right: false }),
            _ => None,
        };
        let k = out.map_or(0.0, |o| o.send(q, cx, i, t));
        match i {
            0 => {
                q.y += k * 40.0 * w;
                q.e.x -= 6.0 * k;
                gasp(&mut q.e, 0.5 * w);
                q.e.joyful(t, 6.4, 7.1, 6.0);
            }
            1 => {
                q.x += 2.0 * k * w * (t * 40.0).sin();
                let calm = 1.0 - q.e.joy;
                see(&mut q.e, (q.x, q.y), (180.0, 430.0), k * calm);
                gasp(&mut q.e, 0.5 * w);
                q.e.joyful(t, 6.4, 7.0, 6.0);
            }
            _ => {
                q.e.y += 9.0 * w;
                q.x += 1.5 * w * (t * 40.0 + n).sin();
                q.e.open *= 1.0 - 0.4 * w;
                q.e.joyful(t, 6.4, 7.0, 6.0);
            }
        }
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        let hat = move |x: &mut Px| if i % 2 == 1 { colander(x, c) } else { saucepan(x, c) };
        Clad { on: 0.65, off: 7.1, face: None }.wear(q, i, t, out, hat, move |x| match i {
            0 => {
                for i in 0..14 {
                    gear::leaf(x, 56.0 + i as f64 * 4.0, 100.0 + (i % 3) as f64 * 3.0, if i % 2 == 1 { 0x5CB05A } else { 0x3F8A4A });
                }
            }
            1 => {
                panel(x, 50.0, 100.0, 60.0, 5.0, 0x5A7AAA);
                hand(x, 62.0, 100.0, SKIN);
                hand(x, 98.0, 100.0, SKIN);
            }
            _ => {
                let a = loud(t) * 3.0 * (t * 50.0).sin();
                x.line_by(106.0, 106.0, 106.0 + a, 84.0, 0xA8713A, 2.0);
                x.oval(106.0 + a, 80.0, 4.0, 6.0, 0xC98A54);
                hand(x, 104.0, 102.0, SKIN);
            }
        });
    }
}
