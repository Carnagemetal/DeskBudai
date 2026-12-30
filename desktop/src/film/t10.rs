//! Lift-Off: a new chat. A rocket comes up out of the text box, the leader gets in, and 3, 2, 1: the blast blows the old words
//! away. Through the clouds and past the Earth to the moon, where it lands and a flag goes up. The others put space suits on for
//! the countdown, fly along, one place each, and stand on the moon together.

use super::t07::{CLOTHES, Piece, by_depth, glance, pieces, place, ramp, tune, wearing};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::PURE;

const PAD: f64 = 112.0;
const GO: f64 = 3.25;
const LAND: f64 = 7.0;
const OUT: f64 = 8.15;
/// The sky's colours, by how high it is.
const SKY: [(f64, C); 9] = [(0.0, PAPER), (70.0, PAPER), (190.0, 0x1E3A6A), (330.0, 0x3E8AD6), (470.0, 0x7FC2F2), (600.0, 0x4A78C8), (730.0, 0x241F5A), (850.0, 0x070814), (2000.0, 0x070814)];
/// Where the others fly, and where they stand on the moon.
const FLY: [(f64, f64); 5] = [(22.0, 146.0), (143.0, 140.0), (27.0, 92.0), (141.0, 86.0), (55.0, 62.0)];
const MOON: [(f64, f64); 5] = [(20.0, 146.0), (149.0, 143.0), (59.0, 112.0), (145.0, 100.0), (64.0, 70.0)];
const FIRE: [C; 3] = [0xFFF6D0, 0xFFD94A, 0xF0782E];

pub const SCENE: Scene = Scene {
    id: "T10",
    name: "Lift-Off",
    when: When::New,
    len: |_| 9.4,
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    shake: |t| keys(t, &[(2.65, 0.0), (GO, 3.2), (3.9, 3.2), (4.8, 0.0)]) + jolt(t, LAND, 1.4, 9.0),
    shelf: Some(shelf),
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(150.0, 700.0, 900.0, 50.0, 0.12, Square), (500.0, 120.0, 240.0, 800.0, 0.1, Square), (1350.0, 300.0, 120.0, 120.0, 0.18, Hiss), (GO * 1000.0, 1320.0, 1320.0, 360.0, 0.18, Square), (2850.0, 200.0, 900.0, 900.0, 0.18, Hiss), (GO * 1000.0, 900.0, 240.0, 2300.0, 0.28, Hiss), (GO * 1000.0, 70.0, 45.0, 2200.0, 0.24, Sine), (4300.0, 500.0, 1200.0, 240.0, 0.08, Hiss), (4650.0, 500.0, 1200.0, 240.0, 0.08, Hiss), (6500.0, 500.0, 180.0, 520.0, 0.12, Hiss), (LAND * 1000.0, 140.0, 60.0, 150.0, 0.2, Sine)];
    l.extend([1600.0, 2150.0, 2700.0].map(|a| (a, 660.0, 660.0, 130.0, 0.18, Square)));
    l.extend(tune(5.7, &[659.0, 784.0, 988.0, 1319.0], 0.08, 210.0, || Sine));
    l.extend(tune(7.35, &[784.0, 988.0, 1175.0], 0.09, 130.0, || Sine));
    l
}

// --------------------------------------------------------------------------------- the way up ---

/// How high it all is by now, in squares.
fn height(t: f64) -> f64 {
    keys(t, &[(GO, 0.0), (6.35, 980.0)])
}
/// The middle of the rocket's foot.
fn rocket_at(t: f64) -> (f64, f64) {
    (keys(t, &[(GO + 0.6, PAD), (5.0, 84.0), (5.8, 84.0), (LAND, 104.0)]), keys(t, &[(0.5, 310.0), (1.35, 189.0), (GO + 0.05, 189.0), (4.3, 166.0), (5.5, 160.0), (LAND, 164.0)]))
}
fn on(t: f64) -> f64 {
    keys(t, &[(0.45, 1.0), (OUT, 1.0), (OUT + 0.65, 0.0)])
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, k, (x, y)) = (EYES, keys(t, &[(1.1, 0.0), (1.85, 1.0), (7.3, 1.0), (8.35, 0.0)]), rocket_at(t));
    if t > 2.0 && t < 4.6 {
        let s = keys(t, &[(2.65, 0.0), (GO, 1.0), (4.0, 1.0), (4.6, 0.0)]);
        e.x += 3.0 * s * (t * 61.0).sin();
        e.y += 3.0 * s * (t * 53.0).sin();
        e.open *= 1.0 - 0.4 * s * keys(t, &[(GO, 0.0), (GO + 0.2, 1.0), (4.2, 1.0), (4.6, 0.0)]);
    }
    glance(&mut e, 60.0, 220.0, 0.7 * keys(t, &[(2.0, 0.0), (2.3, 1.0), (2.7, 1.0), (3.0, 0.0)]));
    glance(&mut e, 20.0, 90.0, 0.8 * keys(t, &[(5.8, 0.0), (6.1, 1.0), (6.6, 1.0), (6.9, 0.0)]));
    if t > 7.3 {
        e.roll += 0.14 * ((t - 7.3) * 3.0).sin() * (PI * cl((t - 7.3) / 1.05)).sin();
    }
    e.blink(t, 2.1);
    e.blink(t, 5.4);
    e.joyful(t, 8.45, 8.95, 5.0);
    Actor::at(cx.go(k, x * CP, (y - 65.0) * CP, 0.33, 18.0), e, Whose::Lead)
}

// ----------------------------------------------------------------------------------- pictures ---

/// The rocket, with a round window. Nought is the middle of its foot.
fn rocket() -> std::rc::Rc<Pic> {
    pic("t10 rocket", 84, 130, (42.0, 122.0), |x| {
        let (w, v, o) = (tones(0xD9DEEC), tones(0x7E63E6), tones(0xF0782E));
        x.plate(0.0, 0.0, &[(-13.0, -6.0), (13.0, -6.0), (10.0, 0.0), (-10.0, 0.0)], &tones(0x6A6E82));
        for q in [-1.0, 1.0] {
            x.plate(0.0, 0.0, &[(17.0, -44.0), (24.0, -34.0), (32.0, -14.0), (32.0, 0.0), (25.0, -6.0), (17.0, -10.0)].map(|(a, b)| (a * q, b)), &v);
        }
        let mut side: Vec<(f64, f64)> = (0..=16).map(|i| i as f64 / 16.0).map(|u| (18.5 * (u * PI / 2.0).sin().powf(0.8), -116.0 + 42.0 * u)).collect();
        side.extend([(19.0, -50.0), (17.0, -5.0)]);
        let round: Vec<_> = side.iter().copied().chain(side.iter().rev().map(|(a, b)| (-a, *b))).collect();
        x.plate_by(0.0, 0.0, &round, &w, 0.92, 0.0);
        // (its nose is painted)
        for j in -116..-90 {
            for i in -20..20 {
                let (a, b) = (i as f64, j as f64);
                if let Some(c) = x.get(a, b) {
                    let u = (a + 16.0) / 32.0;
                    x.dot(a, b, if c >> 16 > 240 { v[4] } else if u < 0.3 { v[3] } else if u < 0.68 { v[2] } else { v[1] });
                }
            }
        }
        for (a, b, wide, h, c) in [(-19.0, -91.0, 38.0, 2.0, v[0]), (-18.0, -38.0, 36.0, 5.0, o[2]), (-18.0, -38.0, 36.0, 1.0, o[4]), (-18.0, -34.0, 36.0, 1.0, o[0])] {
            x.rect(a, b, wide, h, c);
        }
        for y in [-26.0, -17.0] {
            for i in 0..5 {
                x.dot(-13.0 + i as f64 * 6.0, y, w[1]);
            }
        }
        x.rect(-3.0, -30.0, 6.0, 30.0, v[2]);
        x.rect(-3.0, -30.0, 2.0, 30.0, v[4]);
        x.rect(2.0, -30.0, 1.0, 30.0, v[0]);
        for (a, b, rad, c) in [(0.0, -65.0, 16.5, 0x5A4214), (0.0, -65.0, 15.5, 0xD9A441), (-1.0, -66.0, 14.4, 0xFFE08A), (0.0, -65.0, 13.6, 0x8A6420), (0.0, -65.0, 12.8, 0x0B0E1C)] {
            x.disc(a, b, rad, c);
        }
        for i in 0..8 {
            let (s, c) = (i as f64 / 8.0 * TAU + 0.39).sin_cos();
            x.dot(c * 14.4 - 0.5, -65.0 + s * 14.4 - 0.5, 0x5A4214);
        }
        for i in 0..6 {
            x.dot(-9.0 + i as f64, -71.0 - i as f64, 0x31406A);
        }
    })
}
fn flame(f: &mut Px, x: f64, y: f64, k: f64, t: f64) {
    if k <= 0.0 {
        return;
    }
    let n = (t * 24.0).floor();
    for (q, (c, w, long)) in [(0xE8503C, 12.0, 1.0), (0xF0982E, 9.0, 0.8), (0xFFD94A, 6.0, 0.58), (0xFFF6D0, 3.0, 0.38)].into_iter().enumerate() {
        let (long, mut j) = (46.0 * long * k, 0.0);
        while j < long {
            let h = (w * (1.0 - (j / long).powf(1.7)) + (rnd(n + j * 3.0 + q as f64) - 0.5) * 2.6).max(0.5);
            f.rect(x - h, y + j, 2.0 * h, 1.0, c);
            j += 1.0;
        }
    }
}
/// The tower beside the rocket, with its arms this far out.
fn tower(x: &mut Px, px: f64, y: f64, arm: f64) {
    let t = tones(0xC8483A);
    for a in [0.0, 14.0] {
        x.rect(px + a, y - 104.0, 3.0, 104.0, t[1]);
        x.rect(px + a, y - 104.0, 1.0, 104.0, t[3]);
    }
    for j in 0..8 {
        let y = y - j as f64 * 13.0;
        x.line(px + 2.0, y, px + 14.0, y - 13.0, t[1]);
        x.line(px + 14.0, y, px + 2.0, y - 13.0, t[1]);
        x.rect(px, y - 13.0, 17.0, 2.0, t[2]);
    }
    x.rect(px - 1.0, y - 108.0, 19.0, 4.0, t[2]);
    x.rect(px + 7.0, y - 116.0, 2.0, 8.0, t[1]);
    for b in [-86.0, -42.0] {
        let w = (px - PAD - 17.0) * arm;
        x.rect(px - w, y + b, w, 4.0, 0x8A8FA3);
        x.rect(px - w, y + b, w, 1.0, 0xE1E4F0);
    }
}
/// A space suit with a round helmet, and a pack that fires.
fn suit(x: &mut Px, (px, y): (f64, f64), c: C, fire: f64, t: f64) {
    let n = (t * 20.0).floor();
    for v in [-9.0, 9.0] {
        let mut j = 0.0;
        while j < 16.0 * fire {
            x.rect(px + v - 3.0 + j * 0.18 + (rnd(n + j + v) - 0.5) * 2.0, y + 36.0 + j, 6.0 - j * 0.36, 1.0, FIRE[if j < 5.0 { 0 } else if j < 10.0 { 1 } else { 2 }]);
            j += 1.0;
        }
    }
    let white = tones(0xD9DEEC);
    x.rect(px - 15.0, y + 14.0, 30.0, 21.0, 0x5A6078);
    x.rect(px - 15.0, y + 14.0, 30.0, 2.0, 0x8A8FA3);
    x.plate(px, y, &[(-11.0, 14.0), (11.0, 14.0), (14.0, 34.0), (-14.0, 34.0)], &white);
    x.rect(px - 12.0, y + 21.0, 24.0, 4.0, c);
    x.rect(px - 3.0, y + 27.0, 6.0, 4.0, 0x30364C);
    for v in [-15.0, 15.0] {
        x.plate(px + v, y + 17.0, &[(-3.0, 0.0), (3.0, 0.0), (4.0, 12.0), (-4.0, 12.0)], &white);
    }
    for (rad, c) in [(20.5, 0x8A8FA3), (19.5, 0xF2F5FA), (17.6, 0x0B0E1C)] {
        x.disc(px, y + 1.0, rad, c);
    }
}
/// The clouds it goes up through. `foot` is where the bottom of the picture is.
fn clouds(x: &mut Px, c: f64, foot: f64, low: f64) {
    for i in 0..16 {
        let (y, px) = (foot - (170.0 + i as f64 * 31.0 - c) * 1.35, ((i * 67) % 170) as f64 - 6.0);
        if y <= -24.0 || y >= low {
            continue;
        }
        for (a, b, rad) in [(-18.0, 2.0, 9.0), (-5.0, -3.0, 13.0), (11.0, 0.0, 11.0), (23.0, 3.0, 7.0)] {
            x.oval(px + a, y + b + 1.0, rad, rad * 0.62, 0xC2D8EE);
            x.oval(px + a - 1.0, y + b - 1.0, rad * 0.9, rad * 0.5, PURE);
        }
    }
}
/// The sky's colour this many squares above the foot of the chat, on row `j`.
fn sky(c: f64, up: f64, j: i32) -> C {
    ramp(&SKY, c + up + (bay(0, j) / 16.0 - 0.5) * 6.0)
}
fn shelf(t: f64, _: &Cx, x: &mut Px) {
    let (c, on) = (height(t), on(t));
    if on <= 0.0 || c <= 0.0 {
        return;
    }
    let k = cl(c / 70.0);
    for j in 0..36 {
        x.rect(0.0, j as f64, 160.0, 1.0, blend(0, sky(c, 225.0 - j as f64, j), k));
    }
    for i in 0..70 {
        let n = i as f64;
        let y = 225.0 - (790.0 + rnd(n + 500.0) * 460.0 - c) * (0.7 + 0.3 * rnd(n + 7.0));
        if y > 0.0 && y < 36.0 {
            x.dot(rnd(n + 600.0) * 160.0, y, if i % 4 > 0 { 0x8E9AC8 } else { PURE });
        }
    }
    clouds(x, c, 225.0, 60.0);
    if c > 60.0 && c < 760.0 {
        for i in 0..5 {
            let u = (t * 1.9 + rnd(i as f64 + 70.0)) % 1.0;
            x.rect(rnd(i as f64 + 90.0) * 160.0, u * 60.0 - 14.0, 1.0, 14.0, 0xA8CCF0);
        }
    }
    x.rect_a(0.0, 0.0, 160.0, 36.0, 0x04081A, 0.62 * k);
    x.thin(on);
}

// ---------------------------------------------------------------------------------- the scene ---

fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let (c, on) = (height(t), on(t));
    if on <= 0.0 || t < 0.45 {
        return;
    }
    if c > 0.0 {
        above(&mut l.b, t, c);
    }
    let ground = keys(t, &[(5.7, 240.0), (6.75, 160.0)]);
    if ground < 230.0 {
        moon(&mut l.b, ground);
    }
    launch(&mut l.m, t, c, ground);
    let up = ease((t - 7.15) / 0.3);
    if up > 0.0 {
        flag(&mut l.m, 36.0, ground + 4.0, up, t);
    }
    // ---- the countdown
    for (n, a, b) in [("3", 1.6, 2.15), ("2", 2.15, 2.7), ("1", 2.7, GO)] {
        if t >= a && t < b {
            let s = if t - a < 0.09 { 8.0 } else { 7.0 };
            l.m.words(n, 46.0, 152.0 - (s - 7.0) * 2.0, s, if n == "1" { 0xFF9A6A } else { 0xFFD94A }, Some(0x0B0E1C), flat);
        }
    }
    for x in [&mut l.b, &mut l.m] {
        x.clear(0.0, 189.0, 160.0, 26.0);
        x.thin(on);
    }
}
/// The sky on the way up: clouds, then stars, then the Earth.
fn above(b: &mut Px, t: f64, c: f64) {
    let k = cl(c / 70.0);
    for j in 0..189 {
        b.rect(0.0, j as f64, 160.0, 1.0, blend(if j < 44 { 0 } else { PAPER }, sky(c, 189.0 - j as f64, j), k));
    }
    for i in 0..120 {
        let n = i as f64;
        let (x, y) = (rnd(n + 200.0) * 160.0, 189.0 - (790.0 + rnd(n) * 420.0 - c) * (0.7 + 0.3 * rnd(n + 7.0)));
        if y <= 0.0 || y >= 189.0 {
            continue;
        }
        if i % 13 == 0 {
            b.spark(x, y, if (t * 3.0 + n).sin() > 0.3 { 2.0 } else { 1.0 }, PURE);
        } else {
            b.dot(x, y, if i % 4 > 0 { 0x8E9AC8 } else { PURE });
        }
    }
    clouds(b, c, 189.0, 215.0);
    if c > 860.0 {
        b.with(|b| {
            b.shift(r(mix(-60.0, 0.0, ease((t - 5.5) / 1.3))), 78.0);
            earth(b);
        });
    }
    if c > 60.0 && c < 760.0 {
        for i in 0..16 {
            let u = (t * 1.9 + rnd(i as f64)) % 1.0;
            b.rect(rnd(i as f64 + 60.0) * 160.0, u * 230.0 - 20.0, 1.0, 14.0, 0xA8CCF0);
        }
    }
    // (darker behind the header, so that the writing stays clear)
    for j in 0..44 {
        b.rect_a(0.0, j as f64, 160.0, 1.0, 0x04081A, 0.62 * k * (1.0 - 0.4 * j as f64 / 44.0));
    }
}
fn earth(b: &mut Px) {
    b.disc(36.0, 0.0, 17.0, 0x1B3F8E);
    b.disc(35.0, -1.0, 16.0, 0x3E8AD6);
    for (x, y, rad, h) in [(-6.0, -6.0, 6.0, 4.0), (5.0, 2.0, 7.0, 5.0), (-8.0, 6.0, 4.0, 3.0), (7.0, -9.0, 4.0, 2.0)] {
        b.oval(35.0 + x, y, rad, h, 0x5CC07A);
    }
    for (x, y, w) in [(-10.0, -1.0, 12.0), (0.0, -8.0, 9.0), (-4.0, 9.0, 11.0)] {
        b.rect(35.0 + x, y, w, 2.0, PURE);
    }
    b.ring(36.0, 0.0, 18.0, 0x7FC2F2);
}
/// The moon comes up from behind the text box.
fn moon(b: &mut Px, top: f64) {
    for i in 0..160 {
        let x = i as f64;
        let y = top + ((x - 80.0) / 80.0).powi(2) * 13.0 + 1.2 * (x / 9.0).sin() + 0.8 * (x / 4.0).sin();
        b.rect(x, y, 1.0, 60.0, 0x9DA3B8);
        b.rect(x, y, 1.0, 2.0, 0xF0F2FA);
        b.rect(x, y + 2.0, 1.0, 2.0, 0xC9CEDE);
        for j in 5..30 {
            if bay(i, j) / 16.0 < (j - 5) as f64 / 26.0 {
                b.dot(x, y + j as f64, 0x7A8098);
            }
        }
    }
    for (x, y, rad) in [(22.0, 20.0, 9.0), (62.0, 12.0, 6.0), (138.0, 22.0, 10.0), (84.0, 24.0, 5.0), (44.0, 26.0, 4.0)] {
        b.oval(x, top + y, rad, rad * 0.36, 0x6E748C);
        b.oval(x + 1.0, top + y + 1.0, rad - 1.5, rad * 0.26, 0x868CA4);
        b.rect(x - rad * 0.6, top + y + rad * 0.36, rad * 1.2, 1.0, 0xE1E4F0);
    }
}
/// The tower, the steam that rolls out along the text box, the rocket and its fire, and the dust as it lands.
fn launch(m: &mut Px, t: f64, c: f64, ground: f64) {
    if t > 1.0 && t < 4.6 {
        tower(m, PAD + 25.0, 189.0 + keys(t, &[(0.6, 130.0), (1.45, 0.0)]) + c, 1.0 - ease((t - 2.55) / 0.45));
    }
    if t > 2.7 && t < 5.0 {
        for i in 0..64 {
            let (n, left) = (i as f64, i % 2 > 0);
            let u = cl((t - 2.7 - 0.02 * n) / 1.9);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let far = 6.0 + if left { 122.0 } else { 64.0 } * (0.4 + 0.75 * rnd(n)) * (1.0 - (1.0 - u).powi(2));
            m.disc(PAD + if left { -far } else { far }, 187.0 - rnd(n + 9.0) * 16.0 * u - 14.0 * u * u + c, 2.0 + 9.0 * (PI * (u * 1.25 + 0.12).min(1.0)).sin() * (0.6 + 0.5 * rnd(n + 4.0)), [0xF2F5FA, 0xD3DAE8, 0xAEB8CE][i % 3]);
        }
    }
    let (x, y) = rocket_at(t);
    if t > 0.5 && y < 300.0 {
        let fire = keys(t, &[(2.75, 0.0), (GO, 0.75), (GO + 0.5, 1.25), (5.8, 1.1), (6.4, 0.45), (LAND - 0.05, 0.3), (LAND + 0.05, 0.0)]);
        flame(m, x + if fire > 0.6 { (t * 50.0).sin() * 0.6 } else { 0.0 }, y - 1.0, fire * if t < GO + 0.3 { 0.55 } else { 1.0 }, t);
        if t > 4.2 && t < 6.2 {
            for i in 0..24 {
                let u = (t * 1.7 + i as f64 / 24.0) % 1.0;
                m.disc(x + (rnd(i as f64) - 0.5) * (8.0 + 22.0 * u), y + 30.0 + u * 60.0, 1.0 + 12.0 * u * (1.0 - u), if i % 2 > 0 { 0xC9D2E6 } else { PURE });
            }
        }
        m.stamp(&rocket(), x + if t > 2.8 && t < 4.0 { (t * 60.0).sin() * 0.6 } else { 0.0 }, y);
    }
    if t > 6.5 && t < 7.4 {
        for i in 0..22 {
            let n = i as f64;
            let u = cl((t - 6.55 - n * 0.012) / 0.75);
            if u > 0.0 && u < 1.0 {
                let far = 10.0 + 38.0 * u * rnd(n + 2.0);
                m.disc(x + if i % 2 > 0 { -far } else { far }, ground + 5.0 - 6.0 * u * rnd(n), 1.0 + 3.0 * (1.0 - u), 0xE1E4F0);
            }
        }
    }
}
/// A flag of our own, with a speech bubble on it, `up` of it up.
fn flag(m: &mut Px, x: f64, y: f64, up: f64, t: f64) {
    let top = y - 36.0 * up;
    m.rect(x, top, 2.0, 36.0 * up, 0xD9DEEC);
    let mut i = 0;
    while (i as f64) < 26.0 * up {
        let (px, y) = (x + 2.0 + i as f64, top + (i as f64 * 0.35 - t * 4.0).sin() * 1.2);
        m.rect(px, y, 1.0, 17.0, 0x7E63E6);
        m.dot(px, y, 0xB8A1FF);
        if i > 5 && i < 21 {
            m.rect(px, y + 4.0, 1.0, 8.0, PURE);
        }
        if i > 7 && i < 11 {
            m.rect(px, y + 12.0, 1.0, 2.0, PURE);
        }
        if [9, 13, 17].contains(&i) {
            m.rect(px, y + 7.0, 1.0, 2.0, 0x7E63E6);
        }
        i += 1;
    }
}
/// The old words tremble, and are blown away from where the rocket is.
fn words(t: f64, _: &Cx, g: &mut G) {
    if t < 2.65 {
        g.all();
    } else if t < GO + 1.1 {
        let hard = keys(t, &[(2.65, 0.0), (GO, 1.0)]) * 1.8;
        for i in 0..4 {
            let m = i as f64;
            pieces(g, i, (8, 2), 344.0, |a, b, (x, y)| {
                let (a, b) = (a as f64, b as f64);
                let (dx, dy) = (x - PAD * CP, y - 560.0);
                let d = dx.hypot(dy);
                let u = (t - GO - 0.02 - d / 1500.0 - 0.12 * rnd(a + b * 8.0 + m * 17.0)).max(0.0);
                let v = 720.0 + 500.0 * rnd(a * 3.0 + b + m * 5.0);
                let shake = (hard * (t * 66.0 + a * 2.0 + m).sin(), hard * (t * 58.0 + a + b * 3.0 + m * 2.0).sin());
                Piece { at: (shake.0 + (dx / d - 0.35) * v * u * (1.0 + u), shake.1 + dy / d * v * 0.55 * u + 120.0 * u * u - 60.0 * u), turn: (rnd(a + b * 3.0 + m * 7.0) - 0.5) * 11.0 * u, size: 1.0 - 0.4 * cl(u), a: 1.0 - ease((u - 0.35) / 0.4) }
            });
        }
    }
    g.empty(ease((t - OUT - 0.45) / 0.5));
}

fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, CLOTHES[i]);
        let w = keys(t, &[(2.0 + n * 0.12, 0.0), (2.4 + n * 0.12, 1.0), (8.2 + n * 0.03, 1.0), (8.5 + n * 0.04, 0.0)]);
        let a = 3.85 + [0.0, 0.08, 0.5, 0.6, 0.85][i];
        let k = keys(t, &[(a, 0.0), (a + 0.95, 1.0), (7.6 + [0.0, 0.3, 0.12, 0.42, -0.12][i], 1.0), (8.5 + [0.0, 0.2, 0.12, 0.28, -0.1][i], 0.0)]);
        // (from flying to standing on the moon)
        let m = keys(t, &[(6.1 + n * 0.08, 0.0), (7.0 + n * 0.05, 1.0)]);
        let hop = if i < 3 { -7.0 * ((t - 7.0) * 3.0 + n).sin().abs() * keys(t, &[(7.05, 0.0), (7.2, 1.0), (7.5, 1.0), (7.65, 0.0)]) } else { 3.0 * (t * 1.7 + n).sin() * m };
        let at = (mix(FLY[i].0 + 3.0 * (t * 1.8 + n * 2.0).sin(), MOON[i].0, m), mix(FLY[i].1 + 4.0 * (t * 2.3 + n * 1.7).sin(), MOON[i].1, m) + hop);
        place(q, cx, i, w, k, at, 0.5, 0.0);
        q.e.roll += 0.12 * (t * 1.6 + n).sin() * k * (1.0 - m);
        let fire = keys(t, &[(a - 0.1, 0.0), (a + 0.2, 1.0), (6.5, 1.0), (7.0, 0.0), (7.55 + n * 0.07, 0.0), (7.75 + n * 0.07, 0.8), (8.2, 0.8), (8.4, 0.0)]);
        wearing(q, w, move |p, x, y| suit(p, (x, y), c, fire, t), move |p, x, y, _| {
            for j in 0..8 {
                p.rect(x - 13.0 + j as f64 * 0.7, y - 7.0 - j as f64, 2.0, 1.0, 0xDCE8FF);
            }
            if i == 0 && t > 7.0 && t < 7.75 {
                // (the arm that puts the flag in)
                p.line_by(x + 15.0, y + 20.0, x + 26.0, y + 12.0, 0xD9DEEC, 5.0);
                p.disc(x + 27.0, y + 11.0, 3.4, c);
            }
            p.rect(x + 13.0, y - 27.0, 1.0, 9.0, 0xC9CEDB);
            p.disc(x + 13.0, y - 28.0, 2.0, if (t * 9.0 + n).sin() > 0.0 { 0xFF4A4A } else { 0x8E1E26 });
        });
    }
    by_depth(l);
}
