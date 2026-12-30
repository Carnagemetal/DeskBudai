//! Deep Dive: the chat sinks under the sea and the leader goes down in a little submarine. Its sonar lights up the words, a grumpy
//! fish knows where to look, and the answer comes out of a clam. Two of the others dive along, the rest pump the air.

use super::bits::*;
use super::t06::{CLOTHES, blink_waiting, chat_only, cut_at, dress, fits, hat_drop, lane, paw, upto};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::PURE;
use crate::grp::update::theme::tune;
use std::rc::Rc;

/// When the sonar goes; when the clam opens, the answer is lifted out, and it has settled.
const PINGS: [f64; 3] = [2.15, 3.15, 4.05];
const OPENS: f64 = 4.95;
const LIFTS: f64 = 5.35;
const SETTLES: f64 = 6.3;
const CLAM: (f64, f64) = (71.0, 183.0);
const WAIT: (f64, f64) = (4.8, 4.93);

pub const SCENE: Scene = Scene {
    id: "T14",
    name: "Deep Dive",
    when: When::Think,
    len: |_| 9.8,
    wait: Some(WAIT),
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    over_team: Some(hoses),
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(400.0, 200.0, 700.0, 1100.0, 0.12, Hiss), (1500.0, 90.0, 60.0, 900.0, 0.14, Sine)];
    for a in PINGS {
        l.extend([(a * 1000.0, 1240.0, 1230.0, 700.0, 0.15, Sine), (a * 1000.0 + 380.0, 1240.0, 1230.0, 500.0, 0.05, Sine)]);
    }
    l.extend((0..14).map(f64::from).map(|i| (1900.0 + i * 390.0, 500.0 + rnd(i) * 500.0, 1100.0 + rnd(i + 4.0) * 500.0, 70.0, 0.05, Sine)));
    l.extend([(3450.0, 95.0, 70.0, 420.0, 0.16, Square), (4100.0, 85.0, 110.0, 300.0, 0.12, Square), (OPENS * 1000.0, 300.0, 900.0, 260.0, 0.12, Sine)]);
    l.extend(tune(OPENS + 0.15, &[659.0, 784.0, 988.0], 0.08, 90.0, Sine));
    l.push((LIFTS * 1000.0, 220.0, 330.0, 700.0, 0.06, Square));
    l.extend(thud(SETTLES));
    l.extend(bing(SETTLES + 0.1));
    l.push((7700.0, 700.0, 200.0, 1000.0, 0.12, Hiss));
    l.extend(pop(8.9));
    l
}

// ----------------------------------------------------------------------------- where it all is ---

/// The top of the sea, in squares; and how deep it feels.
fn level(t: f64) -> f64 {
    keys(t, &[(0.35, 192.0), (1.55, 46.0), (7.7, 46.0), (8.75, 194.0)])
}
fn depth(t: f64) -> f64 {
    keys(t, &[(1.7, 0.0), (2.7, 1.0), (7.2, 1.0), (7.9, 0.0)])
}
/// The submarine: how far it is from home (0 to 1), and where. While it waits it bobs by the clock `c`.
fn sub_at(t: f64, c: f64, cx: &Cx) -> (f64, Spot) {
    let k = keys(t, &[(0.45, 0.0), (1.45, 1.0), (8.05, 1.0), (8.95, 0.0)]);
    let x = keys(t, &[(2.0, 364.0), (3.0, 368.0), (4.3, 312.0), (6.75, 312.0), (7.4, 366.0)]);
    let y = keys(t, &[(1.75, 184.0), (3.05, 330.0), (3.2, 336.0), (4.35, 446.0), (6.95, 446.0), (7.8, 190.0)]);
    let h = cx.home;
    let still = keys(t, &[(4.2, 0.0), (WAIT.0, 1.0), (WAIT.1, 1.0), (5.6, 0.0)]);
    let bob = mix((t * 1.9).sin(), (c * 1.9).sin(), still);
    (k, Spot { x: mix(h.x, x, k), y: mix(h.y, y, k) + 3.0 * bob * k, s: mix(h.s, 0.78, k) })
}
/// The sonar's pings: how long ago, from where, how strong. It goes on pinging as long as there's no answer.
fn pings(t: f64, cx: &Cx) -> Vec<(f64, Spot, f64)> {
    let mut l: Vec<_> = PINGS.iter().filter(|a| t >= **a).map(|a| (t - a, sub_at(*a, *a, cx).1, 1.0)).collect();
    let (since, k) = (cx.c - WAIT.1 - 0.8, keys(t, &[(WAIT.1, 1.0), (WAIT.1 + 0.4, 0.0)]));
    if since > 0.0 && k > 0.0 {
        l.push((since % 2.0, sub_at(t, cx.c, cx).1, k));
    }
    l
}
/// How much what's here (in the box's units) is lit up by a ping going by.
fn lit(l: &[(f64, Spot, f64)], x: f64, y: f64) -> f64 {
    l.iter().map(|(age, p, k)| (age - (p.x - x).hypot(p.y - y) / CP / 110.0, k)).filter(|u| u.0 > 0.0).map(|u| (-1.5 * u.0).exp() * u.1).fold(0.0, f64::max)
}
fn angler_at(t: f64, c: f64) -> (f64, f64) {
    (keys(t, &[(2.4, -46.0), (3.3, 25.0), (6.9, 25.0), (7.9, -50.0)]), 163.0 + 1.5 * (c * 1.7).sin())
}
/// The answer on its way from the clam: how far, its size and its corner.
fn answer(t: f64) -> (f64, f64, f64, f64) {
    let u = keys(t, &[(LIFTS, 0.0), (SETTLES, 1.0)]);
    (u, mix(0.24, 1.0, u), mix(CLAM.0 * CP - 38.0, 12.0, u), mix(CLAM.1 * CP - 26.0, 336.0, u) - 40.0 * (PI * u).sin() * (1.0 - u))
}
fn words(t: f64, cx: &Cx, g: &mut G) {
    let (c, dp, l) = (cx.c, depth(t), pings(t, cx));
    for i in 0..3 {
        let (n, v) = (i as f64, lit(&l, 150.0, CHAT[i].y + 30.0));
        g.with(|g| {
            g.alpha(mix(1.0, 0.3 + 0.7 * v, dp * keys(t, &[(6.3, 1.0), (6.9, 0.0)])));
            g.shift(2.5 * (c * 1.5 + n).sin() * dp, 2.0 * (c * 1.9 + n * 1.3).sin() * dp);
            g.msg(i);
        });
    }
    if t <= OPENS + 0.1 || !g.has(3) {
        return;
    }
    let ((u, s, x, y), (_, top, _, tall)) = (answer(t), g.place(3));
    g.with(|g| {
        g.alpha(keys(t, &[(OPENS + 0.1, 0.0), (OPENS + 0.3, 1.0)]));
        g.shift(x, y);
        g.turn(0.1 * (t * 4.0).sin() * (1.0 - u) * u * 4.0);
        g.scale(s, s);
        g.shift(-12.0, -336.0);
        if u < 1.0 {
            g.with(|g| {
                g.alpha(1.0 - u);
                g.round(2.0, top - 10.0, 326.0, tall + 12.0, 18.0, Some(0x0E2A44), Some((0xBFFFE8, 4.0)));
            });
        }
        g.msg(3);
    });
}

// ----------------------------------------------------------------------- what lives down there ---

/// A round thing, lit from the top left.
fn ball(x: &mut Px, cx: f64, cy: f64, rx: f64, ry: f64, c: C) {
    let t = tones(c);
    for j in upto(-ry.ceil(), ry + 1e-9) {
        for i in upto(-rx.ceil(), rx + 1e-9) {
            let d = i * i / rx / rx + j * j / ry / ry;
            if d > 1.0 {
                continue;
            }
            let v = (i / rx * 0.45 + j / ry * 0.8 + 1.0) / 2.0 + (bay(i as i32, j as i32) / 16.0 - 0.5) * 0.16;
            x.dot(cx + i, cy + j, if d > 0.88 { if v < 0.35 { t[4] } else { t[0] } } else if v < 0.26 { t[3] } else if v < 0.66 { t[2] } else { t[1] });
        }
    }
}
/// The submarine, with a round window for the eyes.
fn submarine() -> Rc<Pic> {
    const YELLOW: C = 0xF2B828;
    pic("t14sub", 84, 76, (44.0, 42.0), |x| {
        x.plate(0.0, 0.0, &[(22.0, -6.0), (34.0, -14.0), (34.0, 14.0), (22.0, 6.0)], &tones(0xC8501E));
        x.plate(0.0, 0.0, &[(-8.0, -28.0), (10.0, -28.0), (14.0, -16.0), (-12.0, -16.0)], &tones(YELLOW));
        x.rect(-9.0, -30.0, 20.0, 2.0, 0xC8501E);
        x.rect(2.0, -39.0, 3.0, 10.0, 0x8E99B4);
        x.rect(-5.0, -40.0, 10.0, 4.0, 0x8E99B4);
        x.rect(-6.0, -40.0, 2.0, 4.0, 0x8FD9FF);
        ball(x, 0.0, 0.0, 29.0, 21.0, YELLOW);
        for i in (-26..=26).map(f64::from) {
            x.rect(i, 21.0 * (1.0 - i * i / 841.0).sqrt() * 0.55, 1.0, 2.0, 0xC8501E);
        }
        for (rad, c) in [(2.4, 0x7A4A10), (1.5, 0x8FE0FF)] {
            x.disc(17.0, -3.0, rad, c);
            x.disc(23.0, -3.0, rad, c);
        }
        x.plate(0.0, 0.0, &[(-16.0, 18.0), (14.0, 18.0), (18.0, 25.0), (-20.0, 25.0)], &tones(0x8E99B4));
        for (rx, ry, c) in [(19.0, 14.5, 0x7A4A10), (18.0, 13.6, 0xE8C870), (16.4, 12.0, 0x8A6420), (15.8, 11.5, 0x0C1C34)] {
            x.oval(-5.0, -1.0, rx, ry, c);
        }
        for i in 0..10 {
            let (s, c) = (i as f64 / 10.0 * TAU).sin_cos();
            x.dot(-5.0 + c * 17.2, -1.0 + s * 12.8, PURE);
        }
    })
}
fn propeller(x: &mut Px, a: f64, b: f64, turned: f64) {
    let h = 12.0 * turned.sin().abs();
    x.rect(a - 1.0, b - 2.0, 3.0, 4.0, 0x59607A);
    x.rect(a + 1.0, b - h, 2.0, 2.0 * h + 1.0, 0xC6CDE0);
    x.rect(a + 1.0, b - h, 1.0, 2.0 * h + 1.0, PURE);
}
/// A little fish, on its way to the left (`way` -1) or the right.
fn fish(x: &mut Px, (a, b): (f64, f64), s: f64, c: C, way: f64, clock: f64) {
    let w = (clock * 12.0 + a * 0.1).sin() * 1.4;
    x.oval(a, b, 4.0 * s, 2.4 * s, c);
    x.rect(a - 2.0 * s, b - 1.6 * s, 4.0 * s, 1.0, light(c, 0.5));
    for i in upto(0.0, 3.0 * s) {
        x.rect(a - way * (4.0 * s + i), b - i * 0.8 + w * 0.5, 1.0, 1.0 + i * 1.6, dark(c, 0.2));
    }
    x.dot(a + way * 2.0 * s, b - 1.0, 0x0A1020);
    x.rect(a - s, b - 0.5, 1.0, 2.0 * s, light(c, 0.65));
}
fn kelp(x: &mut Px, a: f64, h: i32, clock: f64, c: C) {
    for j in 0..h {
        let n = j as f64;
        let sway = 3.5 * (n * 0.13 + clock * 1.3 + a).sin() * (n / h as f64);
        x.rect(a + sway, 186.0 - n, 2.0, 1.0, c);
        if j % 6 == 3 {
            x.rect(a + sway + if j % 12 == 3 { 2.0 } else { -4.0 }, 186.0 - n, 4.0, 2.0, light(c, 0.15));
        }
    }
}
fn coral(x: &mut Px, a: f64, b: f64, c: C, s: f64) {
    for (lean, h) in [(-0.7f64, 8.0), (-0.25, 13.0), (0.2, 11.0), (0.65, 8.0)] {
        for j in upto(0.0, h * s) {
            x.rect(a + lean.sin() * j - 1.0, b - j, 3.0, 1.0, if j > h * s - 3.0 { light(c, 0.4) } else { c });
        }
    }
}
/// The clam, `o` open, with its light inside.
fn clam(x: &mut Px, a: f64, b: f64, o: f64) {
    let t = tones(0xB06A9A);
    if o > 0.05 {
        x.oval(a, b - 3.0, 12.0, 4.0, 0x5A2A4A);
        x.glow(a, b - 6.0, r(14.0 * o) as i32, 0xFFF6D0, 0.9 * o);
    }
    for j in (0..8).map(f64::from) {
        let w = 14.0 * (1.0 - (j / 8.0).powi(2)).sqrt();
        x.rect(a - w, b + j - 2.0, 2.0 * w, 1.0, t[2]);
        x.rect(a - w, b + j - 2.0, 3.0, 1.0, t[3]);
    }
    for i in (-3..=3).map(f64::from) {
        x.line(a + i * 3.8, b - 1.0, a + i * 2.0, b + 4.0, t[1]);
    }
    let (h, top) = (8.0 + 3.0 * o, b - 3.0 - 13.0 * o * 0.55);
    for j in upto(0.0, h) {
        let v = j / h;
        let w = 14.0 * (1.0 - (1.0 - v).powi(2)).max(0.0).sqrt();
        x.rect(a - w + 2.0 * o, top - h + j, 2.0 * w, 1.0, if o > 0.5 { blend(0xF6D0E4, 0xB06A9A, v) } else { t[2] });
        x.rect(a - w + 2.0 * o, top - h + j, 3.0, 1.0, t[4]);
    }
    for i in (-3..=3).map(f64::from) {
        x.line(a + i * 2.0 + 2.0 * o, top - h + 2.0, a + i * 3.8 + 2.0 * o, top - 1.0, if o > 0.5 { 0xD89ABC } else { t[1] });
    }
}
/// An anglerfish that got out of bed on the wrong side: `seen` how much of it is lit, its lure at `lure`.
fn angler(x: &mut Px, (a, b): (f64, f64), clock: f64, seen: f64, glad: bool, (lx, ly): (f64, f64)) {
    let (c, d, w) = (blend(0x141E38, 0x4A5C8E, seen), blend(0x0E1630, 0x2C3862, seen), (clock * 3.0).sin());
    for i in (0..9).map(f64::from) {
        x.rect(a - 20.0 - i, b - i * 0.9 + w, 1.0, 2.0 + i * 1.8, d);
    }
    x.plate(r(a - 4.0), r(b - 12.0), &[(-8.0, 2.0), (0.0, -7.0), (5.0, -4.0), (9.0, 2.0)], &tones(d));
    ball(x, a, b, 20.0, 14.0, c);
    x.oval(a - 6.0, b + 5.0 + w, 5.0, 3.0, d);
    x.line_by(a + 3.0, b - 13.0, a + 10.0, b - 20.0, d, 2.0);
    x.line(a + 10.0, b - 20.0, lx, ly - 2.0, d);
    x.glow(lx, ly, r(12.0 + 3.0 * (0.75 + 0.25 * (clock * 7.0).sin())) as i32, 0xBFFFE8, 0.75);
    x.disc(lx, ly, 3.0, 0x7FFFD0);
    x.disc(lx - 0.5, ly - 0.5, 1.6, PURE);
    if seen <= 0.12 {
        return;
    }
    let white = blend(0x141E38, 0xF6F2E0, seen);
    x.oval(a + 9.0, b - 4.0, 4.4, 3.8, white);
    x.rect(a + 9.0 + if lx > a + 12.0 { 1.0 } else { 0.0 }, b - 4.0, 3.0, 3.0, 0x0A1020);
    if glad {
        x.line_by(a + 4.0, b - 9.0, a + 13.0, b - 10.0, d, 2.0);
    } else {
        x.line_by(a + 3.0, b - 10.0, a + 14.0, b - 6.0, d, 3.0);
    }
    for i in 0..17 {
        let (n, down) = (i as f64, if glad { -1.0 } else { 1.0 });
        let y = b + 7.0 - down * 3.4 * (n / 16.0 * PI).sin() + if glad { -1.0 } else { 2.0 };
        x.rect(a + 1.0 + n, y, 1.0, 3.0, 0x0A1020);
        if i % 3 < 2 {
            x.rect(a + 1.0 + n, y + if i % 3 == 0 { -1.0 } else { 1.0 }, 1.0, 3.0, white);
        }
    }
}

// ----------------------------------------------------------------------------- the picture ---

/// The water, the light that falls into it, and the bottom.
fn sea(b: &mut Px, c: f64, dp: f64) {
    const WATER: [(C, C); 7] = [(0x2C86B4, 0x123A5C), (0x2678A8, 0x10304F), (0x206A9A, 0x0E2844), (0x1A5A8A, 0x0C213A), (0x164C78, 0x0A1B31), (0x123E66, 0x08162A), (0x0F3256, 0x071224)];
    b.bands(160.0, 44.0, 190.0, &WATER.map(|(up, down)| blend(up, down, dp)));
    for i in (0..5).map(f64::from) {
        let x0 = 20.0 + i * 32.0 + 6.0 * (c * 0.5 + i).sin();
        for j in 0..110 {
            let n = j as f64;
            let (w, x) = ((5.0 + n * 0.09) * (1.0 + 0.3 * (c * 0.7 + i * 2.0).sin()), x0 + n * 0.35);
            for e in upto(0.0, w) {
                if (bay(r(x + e) as i32, j) + 0.5) / 16.0 < (0.5 - n / 230.0) * (1.0 - 0.55 * dp) {
                    b.dot(x + e, 44.0 + n, blend(0x7FD0E8, 0x2A6A8A, dp));
                }
            }
        }
    }
    let (hills, sand, specks) = (blend(0x1A4A6E, 0x0B2036, dp), blend(0xC8A868, 0x3E4A58, dp * 0.75), blend(0xA88A50, 0x2E3846, dp * 0.75));
    for x in (0..160).map(f64::from) {
        let h = 5.0 * (x / 21.0 + 2.0).sin() + 3.0 * (x / 9.0).sin() + 13.0;
        b.rect(x, 178.0 - h, 1.0, h + 12.0, hills);
    }
    for x in (0..160).map(f64::from) {
        let h = 1.6 * (x / 13.0).sin() + 1.2 * (x / 5.0).sin();
        b.rect(x, 180.0 - h, 1.0, 12.0, sand);
        if x % 5.0 == 0.0 {
            b.rect(x, 183.0 - h + (x % 3.0) * 2.0, 2.0, 1.0, specks);
        }
    }
    for (x, h, late) in [(8.0, 34, 0.0), (14.0, 24, 2.0), (150.0, 64, 1.0), (143.0, 44, 3.0), (156.0, 50, 5.0)] {
        kelp(b, x, h, c + late, blend(0x2F8A5A, 0x164A44, dp));
    }
    coral(b, 97.0, 185.0, blend(0xE86A7A, 0x6A3450, dp * 0.7), 1.0);
    coral(b, 128.0, 186.0, blend(0xF0A04A, 0x6A4A3A, dp * 0.7), 0.8);
    coral(b, 42.0, 187.0, blend(0xA07AE0, 0x44386A, dp * 0.7), 0.6);
}
/// Two shoals that go between the messages, again and again.
fn shoals(b: &mut Px, c: f64, dp: f64, l: &[(f64, Spot, f64)]) {
    for i in 0..9 {
        let (n, q) = (i as f64, (i % 3) as f64);
        let u = (c - 1.7 - q * 0.12) / 4.6;
        let at = (mix(178.0, -24.0, u % 1.6) + q * 11.0, 97.0 + (i / 3) as f64 * 5.0 + 3.0 * (c * 2.0 + n).sin() + q);
        if u > 0.0 && at.0 > -12.0 && at.0 < 172.0 {
            let col = blend([0xFF9E5E, 0xFFD36A, 0xFF8AA0][i % 3], 0x2A5070, dp * (1.0 - lit(l, at.0 * CP, at.1 * CP)) * 0.55);
            fish(b, at, 1.0, col, -1.0, c);
        }
    }
    for i in 0..4 {
        let (n, u) = (i as f64, (c - 3.6) / 4.2);
        let at = (mix(-20.0, 180.0, u % 1.5) - n * 10.0, 66.0 + 3.0 * (c * 2.3 + n).sin() + (i % 2) as f64 * 5.0);
        if u > 0.0 && at.0 > -10.0 && at.0 < 170.0 {
            fish(b, at, 1.2, blend(0x7FD0FF, 0x2A5070, dp * 0.35), 1.0, c);
        }
    }
}
/// The claw on its cable, which fetches the answer.
fn claw(m: &mut Px, t: f64, p: Spot) {
    let k = keys(t, &[(LIFTS - 0.75, 0.0), (LIFTS - 0.2, 1.0), (SETTLES + 0.1, 1.0), (SETTLES + 0.5, 0.0)]);
    if k <= 0.0 {
        return;
    }
    let (u, s, ax, ay) = answer(t);
    let (hx, hy) = (p.x / CP - 19.0, p.y / CP + 12.0);
    let ex = mix(hx, mix(CLAM.0 + 6.0, (ax + 322.0 * s) / CP - 2.0, u), k);
    let ey = mix(hy, mix(CLAM.1 - 12.0, (ay + 14.0 * s) / CP, u), k);
    for i in 0..=30 {
        let v = i as f64 / 30.0;
        m.rect(mix(hx, ex, v) - 1.0, mix(hy, ey, v) - 10.0 * (PI * v).sin() * k - 1.0, 3.0, 3.0, if i % 2 > 0 { 0x8E99B4 } else { 0x59607A });
    }
    let shut = keys(t, &[(LIFTS - 0.2, 0.0), (LIFTS, 1.0), (SETTLES, 1.0), (SETTLES + 0.12, 0.0)]);
    m.disc(ex, ey, 3.0, 0xC8501E);
    for q in [-1.0, 1.0] {
        let knee = ey + q * mix(6.0, 3.0, shut);
        m.line_by(ex, ey, ex - 5.0, knee, 0xC6CDE0, 2.0);
        m.line_by(ex - 5.0, knee, ex - 9.0, ey + q * mix(3.0, 1.0, shut), 0xC6CDE0, 2.0);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (lv, dp, c) = (level(t), depth(t), cx.c);
    if t < 0.35 || lv > 191.0 {
        return;
    }
    let (heard, p) = (pings(t, cx), sub_at(t, c, cx).1);
    let b = &mut l.b;
    sea(b, c, dp);
    for (age, p, k) in &heard {
        for (n, (col, thick)) in [(0x9FFFE8, 2.0), (0x3AA89A, 1.0)].into_iter().enumerate() {
            let u = age - n as f64 * 0.16;
            if (0.0..=1.5).contains(&u) {
                b.ring_by(p.x / CP, p.y / CP, (110.0 * u, 110.0 * u), blend(col, 0x0C213A, (u / 1.55).max(1.0 - k)), thick);
            }
        }
    }
    shoals(b, c, dp, &heard);
    if t > 4.0 && t < 9.0 {
        let down = keys(t, &[(4.0, 12.0), (4.3, 2.0), (7.0, 2.0), (7.5, 16.0)]);
        clam(b, CLAM.0, CLAM.1 + down, keys(t, &[(OPENS, 0.0), (OPENS + 0.25, 1.1), (OPENS + 0.4, 1.0), (SETTLES - 0.2, 1.0), (SETTLES, 0.0)]));
    }
    if t > 2.4 && t < 8.0 {
        // (its lure points at the clam)
        let (at, q) = (angler_at(t, c), keys(t, &[(4.25, 0.0), (4.65, 1.0), (6.7, 1.0), (7.0, 0.0)]));
        let seen = lit(&heard, 70.0, 456.0).max(keys(t, &[(4.3, 0.0), (4.7, 0.85), (7.6, 0.85), (7.9, 0.0)]));
        let glad = keys(t, &[(SETTLES + 0.05, 0.0), (SETTLES + 0.2, 1.0)]) > 0.5;
        angler(b, at, c, seen, glad, (at.0 + mix(24.0, 44.0, q), at.1 + mix(-12.0, -2.0, q) + 1.5 * (c * 2.3).sin()));
    }
    let m = &mut l.m;
    for i in 0..22 {
        let n = i as f64;
        let u = (c * (0.28 + 0.2 * rnd(n)) + rnd(n + 5.0)) % 1.0;
        let sway = (u * 9.0 + n).sin();
        let (x, y) = if i < 9 { (p.x / CP + 22.0 + 4.0 * sway, p.y / CP - u * 60.0) } else { (rnd(n + 7.0) * 160.0 + 3.0 * sway, 190.0 - u * 150.0) };
        if t <= 1.3 || y <= lv + 2.0 {
            continue;
        }
        if i % 4 == 0 {
            m.ring(x, y, 2.0, 0x9FE0F0);
            m.dot(x - 1.0, y - 1.0, PURE);
        } else {
            m.dot(x, y, 0xBFEFFF);
        }
    }
    claw(m, t, p);
    m.burst(t, SETTLES, (60.0, 132.0), 20, 46.0, &[0xBFFFE8, PURE, 0x8FE0FF], 0.6, -20.0, 5.0);
    // nothing is wet above the waves
    for x in (0..160).map(f64::from) {
        let top = lv + (1.8 * (x * 0.12 + c * 4.0).sin() + 1.2 * (x * 0.05 - c * 2.6).sin()) * if lv > 48.0 { 1.0 } else { 0.3 };
        l.b.clear(x, 0.0, 1.0, r(top));
        l.m.clear(x, 0.0, 1.0, r(top));
        if lv > 47.0 && t > 0.4 {
            l.m.rect(x, top, 1.0, 2.0, 0xE6FBFF);
            l.m.rect(x, top + 2.0, 1.0, 1.0, 0x8FD9F0);
        }
    }
    chat_only(&mut l.b);
    chat_only(&mut l.m);
}

// --------------------------------------------------------------------------------- the crew ---

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let ((k, mut p), mut e) = (sub_at(t, cx.c, cx), EYES);
    let up = if t < 4.0 { keys(t, &[(0.75, 120.0), (1.6, 0.0)]) } else { keys(t, &[(7.85, 0.0), (8.4, 130.0)]) };
    e.size *= mix(1.0, 0.6, k);
    e.x += keys(t, &[(2.3, 0.0), (2.5, -7.0), (3.2, -7.0), (3.35, 4.0), (3.45, -8.0), (6.9, -8.0), (7.2, 0.0)]);
    e.y += keys(t, &[(3.4, 0.0), (4.2, 4.0), (6.2, 3.0), (6.6, -2.0), (7.0, 0.0)]);
    let scare = keys(t, &[(3.55, 0.0), (3.68, 1.0), (4.1, 1.0), (4.3, 0.0)]);
    e.open = 1.0 + 0.12 * scare;
    if t > 5.0 && t < 6.2 {
        e.open *= 0.8;
    }
    e.blink(t, 2.6);
    e.blink(t, 4.55);
    blink_waiting(&mut e, t, cx, WAIT.1);
    e.joyful(t, 6.35, 7.1, 3.0);
    // (only what's under water is seen of the submarine)
    let (sea, dry) = (level(t) * CP, p);
    let cut = move |x: &mut Px| {
        if sea >= 140.0 || t >= 7.7 {
            x.clear(0.0, 0.0, 160.0, r(80.0 + (sea - dry.y) / (SQ * dry.s)).max(0.0));
        }
        cut_at(x, dry, FOOT);
    };
    p.x += 2.0 * (t * 45.0).sin() * scare;
    let mut a = Actor::at(p, e, Whose::Lead);
    if !(0.75..=8.5).contains(&t) || up > 90.0 {
        return a;
    }
    let c = cx.c;
    a.under = Some(Box::new(move |x| {
        x.stamp(&submarine(), 85.0, 81.0 + up);
        propeller(x, 119.0, 81.0 + up, c * 17.0);
        cut(x);
    }));
    a.over = Some(Box::new(move |x| {
        for i in (0..7).map(f64::from) {
            x.rect_a(68.0 + i, 75.0 - i * 0.8 + up, 2.0, 1.0, PURE, 0.55);
            if i < 4.0 {
                x.rect_a(72.0 + i, 77.0 - i * 0.8 + up, 2.0, 1.0, PURE, 0.35);
            }
        }
        cut(x);
    }));
    a
}
/// A diver's brass helmet with a round window.
fn brass(c: C) -> Rc<Pic> {
    pic(&format!("t14brass{c}"), 64, 64, (32.0, 32.0), |x| {
        ball(x, 0.0, 0.0, 22.0, 21.0, 0xD09A3E);
        for j in (-24..24).map(f64::from) {
            for i in (-24..24).map(f64::from).filter(|i| i * i / 17.0 / 17.0 + j * j / 14.5 / 14.5 < 1.0) {
                x.clear(i, j, 1.0, 1.0);
            }
        }
        for i in 0..160 {
            let a = i as f64 / 160.0 * TAU;
            x.rect(a.cos() * 17.5, a.sin() * 15.0, 2.0, 2.0, if i % 20 < 2 { 0xFFF6D0 } else if a > 3.5 && a < 5.0 { 0xFFE9A6 } else { 0x8A6420 });
        }
        x.plate(0.0, 0.0, &[(-15.0, 17.0), (15.0, 17.0), (18.0, 23.0), (-18.0, 23.0)], &tones(c));
        for q in [-1.0, 1.0] {
            x.disc(q * 21.0, 0.0, 4.0, 0x8A6420);
            x.disc(q * 21.0, 0.0, 2.6, c);
        }
        x.rect(-4.0, -24.0, 8.0, 4.0, 0x8A6420);
        x.rect(-4.0, -24.0, 8.0, 1.0, 0xFFE9A6);
    })
}
/// A diver's suit, `f` of its size, and its boots.
fn suit(x: &mut Px, c: C, f: f64, kick: f64) {
    let l = [(-10.0, 0.0), (10.0, 0.0), (17.0, 7.0), (18.0, 22.0), (10.0, 28.0), (-10.0, 28.0), (-18.0, 22.0), (-17.0, 7.0)].map(|(a, b)| (a * f, b * f));
    x.plate(80.0, 95.0, &l, &tones(blend(c, 0x6A5A3A, 0.2)));
    if f <= 0.9 {
        return;
    }
    for q in [-1.0, 1.0] {
        let foot = 80.0 + q * (9.0 + 3.0 * kick * q);
        x.line_by(80.0 + q * 7.0, 121.0, foot, 133.0, dark(c, 0.3), 5.0);
        x.rect(foot - 5.0, 132.0, 10.0, 3.0, 0x23283A);
    }
    x.rect(66.0, 107.0, 28.0, 3.0, 0x4A3020);
    x.rect(77.0, 106.0, 6.0, 5.0, 0xE8C870);
}
/// Where the second diver swims to: to the anglerfish, to stroke it.
fn friend_x(t: f64) -> f64 {
    keys(t, &[(4.1, 128.0), (4.8, 34.0)])
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, a) in l.iter_mut().enumerate() {
        let (n, c, dives) = (i as f64, CLOTHES[i], i < 2);
        let k = if dives { keys(t, &[(1.2 + 0.5 * n, 0.0), (2.6 + 0.6 * n, 1.0), (7.0 + 0.2 * n, 1.0), (8.0 + 0.2 * n, 0.0)]) } else { 0.0 };
        let hat = hat_drop(t, 0.55, if dives { 8.15 } else { 7.9 }, 0.08 * n);
        let on = keys(t, &[(0.6, 0.0), (1.05, 1.0), (8.15, 1.0), (8.6, 0.0)]);
        let size = fits(cx, 44.0, 0.5);
        dress(a, on, if dives { mix(size, 0.46, k) } else { size }, 0.62);
        // the first one works on the clam with a crowbar
        let pries = if i == 0 { keys(t, &[(4.35, 0.0), (4.55, 1.0), (OPENS + 0.15, 1.0), (OPENS + 0.4, 0.0)]) } else { 0.0 };
        if i == 0 {
            lane(a, cx.seats[0], k, keys(t, &[(4.2, 236.0), (4.6, 240.0), (OPENS + 0.2, 240.0), (SETTLES, 236.0)]), keys(t, &[(4.2, 470.0), (4.5, 488.0), (OPENS + 0.3, 488.0), (SETTLES, 474.0)]), 560.0);
        }
        if i == 1 {
            lane(a, cx.seats[1], k, friend_x(t), keys(t, &[(4.1, 462.0), (4.8, 458.0), (SETTLES - 0.3, 452.0), (SETTLES + 0.2, 446.0)]), 500.0);
        }
        a.y += 3.0 * (clock * 2.1 + n * 2.0).sin() * k;
        a.x += 2.0 * (clock * 26.0).sin() * pries;
        a.e.open *= 1.0 - 0.4 * pries;
        let strokes = if i == 1 { keys(t, &[(4.95, 0.0), (5.15, 1.0), (6.7, 1.0), (6.9, 0.0)]) } else { 0.0 };
        if i == 1 && t > 5.1 && t < 6.7 {
            a.e.joy = a.e.joy.max(keys(t, &[(5.1, 0.0), (5.3, 0.999), (6.5, 0.999), (6.7, 0.0)]));
        }
        let pumps = if i > 1 { (clock * 6.5 + n * 1.1).sin() * keys(t, &[(1.2, 0.0), (1.5, 1.0), (7.7, 1.0), (7.9, 0.0)]) } else { 0.0 };
        a.e.y += 2.5 * pumps;
        let p = Spot { x: a.x, y: a.y, s: a.s };
        a.under = Some(Box::new(move |x| {
            if dives && k > 0.4 {
                suit(x, c, keys(k, &[(0.4, 0.0), (0.7, 1.0)]), (clock * 5.0 + n).sin());
                cut_at(x, p, FOOT);
            }
            if hat > -60.0 {
                let v = cl(1.0 + hat / 60.0);
                x.oval(80.0, 80.0 + hat, 16.5 * v, 14.0 * v, 0x0C1C34);
            }
        }));
        a.over = Some(Box::new(move |x| {
            if hat > -108.0 {
                x.stamp(&brass(c), 80.0, 80.0 + hat);
                for q in (0..6).map(f64::from) {
                    x.rect_a(68.0 + q, 74.0 - q * 0.8 + hat, 2.0, 1.0, PURE, 0.5);
                }
            }
            if i == 0 && k > 0.9 {
                if pries > 0.05 {
                    x.line_by(68.0, 104.0, 38.0, 112.0 - 8.0 * pries, 0x5C6076, 4.0);
                    x.line(68.0, 103.0, 38.0, 111.0 - 8.0 * pries, 0xC6CDE0);
                    paw(x, 66.0, 103.0, c);
                    paw(x, 58.0, 106.0, c);
                } else {
                    let s = 6.0 * (clock * 4.0).sin();
                    x.line_by(66.0, 103.0, 52.0, 106.0 + s, c, 4.0);
                    paw(x, 51.0, 106.0 + s, c);
                    x.line_by(94.0, 103.0, 108.0, 106.0 - s, c, 4.0);
                    paw(x, 109.0, 106.0 - s, c);
                }
            }
            if i == 1 && k > 0.9 {
                let s = 3.0 * (clock * 9.0).sin() * strokes;
                x.line_by(94.0, 103.0, mix(108.0, 104.0, strokes), mix(108.0, 113.0 + s, strokes), c, 4.0);
                paw(x, mix(109.0, 105.0, strokes), mix(108.0, 115.0 + s, strokes), c);
                x.line_by(66.0, 103.0, 54.0, 108.0, c, 4.0);
                paw(x, 53.0, 108.0, c);
            }
            if dives {
                cut_at(x, p, FOOT);
            }
            if i > 1 && on > 0.4 {
                pump(x, 106.0 + 3.0 * pumps + 18.0 * (1.0 - on), c);
            }
            if on > 0.9 && k > 0.9 {
                for q in (0..3).map(f64::from) {
                    let u = (clock * 0.9 + q / 3.0 + n * 0.2) % 1.0;
                    x.ring(104.0 + 3.0 * (u * 8.0).sin(), 70.0 - u * 44.0, 1.6 + q * 0.5, 0xBFEFFF);
                }
            }
        }));
    }
}
/// The air pump, with its handle at `y`.
fn pump(x: &mut Px, y: f64, c: C) {
    x.rect(79.0, y - 8.0, 3.0, 12.0, 0x8E99B4);
    x.rect(70.0, y - 9.0, 21.0, 3.0, 0xE8C870);
    x.rect(70.0, y - 9.0, 21.0, 1.0, 0xFFF1B8);
    x.plate(80.0, 112.0, &[(-9.0, 0.0), (9.0, 0.0), (9.0, 10.0), (-9.0, 10.0)], &tones(0xC8501E));
    paw(x, 70.0, y - 8.0, c);
    paw(x, 91.0, y - 8.0, c);
    x.clear(0.0, 122.0, 160.0, 38.0);
}
/// Air hoses from the header to each diver, down the right-hand side.
fn hoses(t: f64, cx: &Cx, g: &mut G) {
    let f = keys(t, &[(3.2, 0.0), (3.8, 1.0), (6.7, 1.0), (7.0, 0.0)]);
    if f <= 0.0 {
        return;
    }
    for i in 0..cx.others().min(2) {
        let (x, y, n) = if i > 0 { (friend_x(t), 430.0, 1.0) } else { (236.0, 452.0, 0.0) };
        let l = [(440.0, 124.0), (448.0, 430.0 + n * 90.0), (x + 110.0 + n * 80.0, 520.0 + n * 10.0), (x + 20.0 + n * 4.0, y + 4.0)];
        for j in upto(0.0, 90.0 * f + 1e-9) {
            let v = j / 90.0;
            let w = 1.0 - v;
            let curve = |p: fn(&(f64, f64)) -> f64| w.powi(3) * p(&l[0]) + 3.0 * w * w * v * p(&l[1]) + 3.0 * w * v * v * p(&l[2]) + v.powi(3) * p(&l[3]);
            let (a, b) = (curve(|p| p.0), curve(|p| p.1) + 3.0 * (v * 9.0 + cx.c * 2.0).sin());
            g.rect(r(a / CP) * CP, r(b / CP) * CP, 3.0, 3.0, blend(CLOTHES[i], 0x0E2844, if j % 4.0 < 2.0 { 0.25 } else { 0.6 }));
        }
    }
}
