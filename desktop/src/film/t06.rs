//! Night Watch: goggles down and lamp on. A bug drone hides behind the words till the light finds it; it gives up, a flare goes
//! up, and the answer comes down by parachute. Two of the others keep watch in the chat, one of them inside a bush.

use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::PURE;
use crate::grp::update::theme::gear::{face, helmet, robe};
use crate::grp::update::theme::tune;
use tiny_skia::BlendMode;

/// When the goggles come down, the drone is caught, the flare goes up and bursts, and the answer lands.
const DOWN: f64 = 1.45;
const CAUGHT: f64 = 3.95;
const FLARE: f64 = 4.75;
const BURST: f64 = 5.15;
const LANDS: f64 = 7.15;
const LAMP: (f64, f64) = (88.0, 168.0);
const WAIT: (f64, f64) = (3.1, 3.25);
pub(super) const SKIN: C = 0xE0A878;

pub const SCENE: Scene = Scene {
    id: "T6",
    name: "Night Watch",
    when: When::Think,
    len: |_| 9.3,
    wait: Some(WAIT),
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    top: Some(top),
    shake: |t| if t > LANDS { 1.6 * (-8.0 * (t - LANDS)).exp() } else { 0.0 },
    ..USUAL
};

// ------------------------------------------------------- what other films with dressed-up Companions have too ---

/// The colour of what each of the others wears.
pub(super) const CLOTHES: [C; 5] = [0x3F9A6C, 0xC9862E, 0x4672C4, 0x7F5CC2, 0xCF6656];
/// One after another from `a`, up to `b`.
pub(super) fn upto(a: f64, b: f64) -> impl Iterator<Item = f64> {
    (0..).map(move |i| a + i as f64).take_while(move |v| *v < b)
}
/// The size at which something `wide` squares across fits in one seat on the shelf, `most` at most.
pub(super) fn fits(cx: &Cx, wide: f64, most: f64) -> f64 {
    let mut l: Vec<f64> = cx.seats.iter().map(|s| s.x).chain([cx.home.x]).collect();
    l.sort_by(f64::total_cmp);
    let room = l.windows(2).map(|w| w[1] - w[0]).filter(|d| *d > 30.0).fold(204.0, f64::min);
    most.min(room * 0.97 / (wide * SQ))
}
/// Dressed: it grows to size `s` with its eyes `z` of that, and looks about less, so that the clothes still fit.
pub(super) fn dress(a: &mut Actor, k: f64, s: f64, z: f64) {
    let k = cl(k);
    a.s = mix(a.s, s, k);
    a.e.size *= mix(1.0, z, k);
    a.e.x *= mix(1.0, 0.42, k);
    a.e.y *= mix(1.0, 0.42, k);
}
/// Out of its seat, round by the right-hand side (as far as `side`), to a place low down in the chat.
pub(super) fn lane(a: &mut Actor, seat: Spot, k: f64, x: f64, y: f64, side: f64) {
    let k = cl(k);
    let curve = |p: f64, q: f64, r: f64, v: f64| (1.0 - k).powi(3) * p + 3.0 * (1.0 - k).powi(2) * k * q + 3.0 * (1.0 - k) * k * k * r + k.powi(3) * v;
    a.x = curve(seat.x, mix(seat.x, 420.0, 0.6), side, x);
    a.y = curve(seat.y, 130.0, 420.0, y);
}
/// How high over its place a hat is that drops on at `a` and goes again at `b`.
pub(super) fn hat_drop(t: f64, a: f64, b: f64, late: f64) -> f64 {
    keys(t, &[(a + late, -155.0), (a + 0.45 + late, 0.0), (b + late, 0.0), (b + 0.38 + late, -112.0)])
}
pub(super) fn paw(x: &mut Px, a: f64, b: f64, c: C) {
    x.rect(a - 2.0, b - 2.0, 5.0, 5.0, c);
    x.rect(a - 2.0, b - 2.0, 5.0, 1.0, light(c, 0.4));
}
/// What somebody wears stops where the text box starts (or at `y`).
pub(super) fn cut_at(x: &mut Px, p: Spot, y: f64) {
    x.clear(0.0, r(80.0 + (y - p.y) / (SQ * p.s)), 160.0, 200.0);
}
/// It blinks now and then while it waits; `end` is when it goes on.
pub(super) fn blink_waiting(e: &mut Pair, t: f64, cx: &Cx, end: f64) {
    if t <= end {
        e.blink((cx.c - end) % 3.1, 1.6);
    }
}
pub(super) fn chat_only(l: &mut Px) {
    l.clear(0.0, 0.0, 160.0, 44.0);
    l.clear(0.0, 189.0, 160.0, 30.0);
}
/// It comes up from the bottom of the chat with a soft dotted edge.
pub(super) fn wipe(x: &mut Px, k: f64) {
    if k >= 1.0 {
        return;
    }
    for j in 44..189 {
        let v = (k * 1.4 - (189 - j) as f64 / 145.0) / 0.4;
        for i in (0..160).filter(|i| (bay(*i, j) + 0.5) / 16.0 > v) {
            x.clear(i as f64, j as f64, 1.0, 1.0);
        }
    }
}

// ------------------------------------------------------------------------------- the story ---

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(DOWN * 1000.0, 1200.0, 2400.0, 120.0, 0.12, Square), (DOWN * 1000.0 + 110.0, 2400.0, 2400.0, 200.0, 0.05, Sine)];
    for i in 0..30 {
        let s = 30.0 * (i as f64).sin();
        l.push((1550.0 + i as f64 * 85.0, 190.0 + s, 210.0 + s, 80.0, if i > 17 && i < 28 { 0.012 } else { 0.045 }, Square));
    }
    l.push((1750.0, 300.0, 280.0, 120.0, 0.16, Square));
    l.extend([2.3, 2.8, 3.2, 3.5].map(|a| (a * 1000.0 - 200.0, 240.0, 300.0, 200.0, 0.05, Hiss)));
    l.extend([(CAUGHT * 1000.0, 1760.0, 1760.0, 70.0, 0.13, Square), (CAUGHT * 1000.0 + 110.0, 1760.0, 1760.0, 70.0, 0.13, Square), (4500.0, 700.0, 1100.0, 140.0, 0.09, Sine), (FLARE * 1000.0, 400.0, 1800.0, 420.0, 0.16, Hiss), (BURST * 1000.0, 900.0, 200.0, 300.0, 0.14, Hiss)]);
    for i in 0..3 {
        let a = 5.3 + i as f64 * 0.55;
        l.push((a * 1000.0, 260.0 + 140.0 * (a * 2.0).sin(), 300.0 + 160.0 * (a * 2.0 + 1.0).sin(), 640.0, 0.05 + 0.02 * (a * 1.7).sin(), Hiss));
    }
    l.extend(thud(LANDS));
    l.extend(tune(7.3, &[392.0, 392.0, 523.0, 0.0, 659.0, 784.0], 0.1, 110.0, Square));
    l
}
/// How much of the goggles' green there is.
fn green(t: f64) -> f64 {
    keys(t, &[(DOWN + 0.05, 0.0), (DOWN + 0.25, 1.0), (BURST - 0.05, 1.0), (BURST + 0.25, 0.0)])
}
/// Where the light falls. While there's no answer it goes on looking, slowly over the whole chat and back.
fn aim(t: f64, cx: &Cx) -> (f64, f64) {
    let x = keys(t, &[(1.75, 120.0), (2.3, 34.0), (2.8, 96.0), (3.2, 16.0), (3.5, 58.0), (3.85, 13.0), (4.05, 18.0), (4.5, 124.0)]);
    let y = keys(t, &[(1.75, 78.0), (2.3, 58.0), (2.8, 104.0), (3.2, 102.0), (3.5, 54.0), (3.85, 73.0), (4.05, 76.0), (4.5, 80.0)]);
    let (k, d) = (keys(t, &[(WAIT.0 - 0.3, 0.0), (WAIT.0, 1.0), (WAIT.1, 1.0), (WAIT.1 + 0.35, 0.0)]), cx.c - t);
    (x + k * 50.0 * (1.0 - (d * 0.9).cos()), y - k * 18.0 * (1.0 - (d * 1.4).cos()))
}
fn drone_at(t: f64) -> (f64, f64) {
    let x = keys(t, &[(1.5, 172.0), (2.05, 64.0), (2.5, 108.0), (2.95, 9.5), (3.95, 9.5), (4.1, 20.0), (4.5, 126.0), (5.15, 126.0), (5.7, 184.0)]);
    let y = keys(t, &[(1.5, 112.0), (2.05, 108.0), (2.5, 60.0), (2.95, 73.0), (3.95, 73.0), (4.1, 77.0), (4.5, 80.0), (5.15, 80.0), (5.7, 60.0)]);
    (x, y)
}
fn flare_at(t: f64) -> (f64, f64) {
    (143.0 + 3.0 * (t * 1.3).sin(), if t < BURST { mix(150.0, 58.0, ease((t - FLARE) / (BURST - FLARE))) } else { 58.0 + (t - BURST) * 7.0 })
}
/// The answer on its way down: how far it has landed, its size and corner, and how it swings.
struct Drop {
    l: f64,
    s: f64,
    x: f64,
    y: f64,
    swing: f64,
}
fn answer(t: f64) -> Drop {
    let l = keys(t, &[(6.45, 0.0), (LANDS, 1.0)]);
    let (y, swing) = (mix(58.0, 300.0, cl((t - 5.25) / 1.35)), 9.0 * ((t - 5.25) * 3.1).sin());
    Drop { l, s: mix(0.5, 1.0, l), x: mix(284.0 + swing, 12.0, l), y: mix(y.min(296.0), 336.0, l), swing }
}
fn words(t: f64, cx: &Cx, g: &mut G) {
    for i in 0..3 {
        g.with(|g| {
            if i == 1 && t > 3.2 && t < CAUGHT {
                g.shift((cx.c * 60.0).sin() * 0.8, 0.0);
            }
            g.msg(i);
        });
    }
    if t <= 5.25 || !g.has(3) {
        return;
    }
    let (d, (_, y, _, h)) = (answer(t), g.place(3));
    g.with(|g| {
        g.shift(d.x, d.y);
        g.turn(d.swing * 0.012 * (1.0 - d.l));
        g.scale(d.s, d.s);
        g.shift(-12.0, -336.0);
        if d.l < 1.0 {
            g.with(|g| {
                g.alpha(1.0 - d.l);
                g.round(4.0, y - 8.0, 322.0, h + 8.0, 14.0, Some(PAPER), Some((0x4FA08A, 2.5)));
            });
        }
        g.msg(3);
    });
}

// ----------------------------------------------------------------------------- the picture ---

fn lamp(x: &mut Px, a: f64) {
    let (px, py) = LAMP;
    x.line_by(px - 6.0, 189.0, px, py + 3.0, 0x3B4540, 2.0);
    x.line_by(px + 6.0, 189.0, px, py + 3.0, 0x3B4540, 2.0);
    x.rect(px - 1.0, py + 4.0, 3.0, 16.0, 0x59655E);
    let (s, c) = a.sin_cos();
    for r in (0..24).map(|i| -7.0 + i as f64 * 0.6) {
        let w = 5.0 + r * 0.28;
        let mut e = -w;
        while e <= w {
            x.dot(px + c * r - s * e, py + s * r + c * e, if r > 5.0 { 0xF2FFE8 } else if e < -w * 0.4 { 0xA8B8AC } else if e > w * 0.5 { 0x3B4540 } else { 0x6E7E74 });
            e += 0.7;
        }
    }
}
fn sandbags(x: &mut Px, down: f64) {
    for j in 0..2 {
        for i in 0..9 {
            let (px, py) = (62.0 + i as f64 * 12.0 + if j > 0 { 0.0 } else { 6.0 }, 177.0 + j as f64 * 6.0 + down);
            x.plate(px, py, &[(1.0, 0.0), (11.0, 0.0), (12.0, 2.0), (12.0, 4.0), (11.0, 6.0), (1.0, 6.0), (0.0, 4.0), (0.0, 2.0)], &tones(if i % 3 > 0 { 0x7A6E52 } else { 0x6A6048 }));
        }
    }
}
/// The bug drone, with one big red eye. `wide`: it has been seen.
fn drone(x: &mut Px, a: f64, b: f64, c: f64, wide: bool) {
    let (w, body, edge) = (if (c * 55.0).sin() > 0.0 { 2.0 } else { 0.0 }, 0x8A93A8, 0x4A5268);
    for q in [-1.0, 1.0] {
        let wing = a + if q < 0.0 { -13.0 } else { 5.0 };
        x.rect(wing, b - 7.0 - w, 9.0, 2.0, 0xE6F0FF);
        x.rect(wing, b - 5.0 - w, 9.0, 1.0, 0x9FB4C8);
        x.line_by(a + q * 4.0, b - 1.0, a + q * 8.0, b - 5.0, edge, 2.0);
        x.line(a + q * 3.0, b + 4.0, a + q * 5.0, b + 8.0, edge);
    }
    x.oval(a, b, 7.0, 5.5, edge);
    x.oval(a - 0.5, b - 0.5, 6.0, 4.6, body);
    x.rect(a - 4.0, b - 4.0, 5.0, 1.0, 0xD9E0F0);
    x.disc(a, b, if wide { 4.0 } else { 3.2 }, 0x1A1016);
    x.disc(a, b, if wide { 3.0 } else { 2.0 }, 0xFF5A4A);
    x.rect(a - 1.0, b - 1.5, 1.5, 1.5, 0xFFE0D8);
    x.rect(a, b - 9.0, 1.0, 4.0, edge);
    x.rect(a - 0.5, b - 10.0, 2.0, 2.0, if (c * 9.0).sin() > 0.0 { 0xFF5A4A } else { 0x5A2A2A });
}
fn parachute(x: &mut Px, cx: f64, y: f64, c: C, k: f64, wide: f64) {
    let (w, h) = (26.0 * k, 19.0 * k);
    for j in upto(0.0, h) {
        let q = w * wide * (1.0 - (1.0 - j / h).powi(2)).max(0.0).sqrt();
        for i in upto(-q, q) {
            let stripe = ((i / (w * wide) + 1.0) * 3.5).floor() as i32;
            x.dot(cx + i, y + j, dark(if stripe % 2 != 0 { c } else { 0xF6EFE0 }, 0.05 + 0.28 * (i / q + 1.0) / 2.0));
        }
    }
    for i in 0..7 {
        let a = (i as f64 - 3.0) / 3.0 * w * wide * 0.93;
        x.oval(cx + a, y + h, 2.6 * k * wide + 0.3, 1.6, if i % 2 > 0 { dark(c, 0.2) } else { 0xD9CDB8 });
    }
}
/// The town at night. The flare (`lit`) turns it red.
fn town(b: &mut Px, lit: f64) {
    const SKY: [(C, C); 6] = [(0x141B2A, 0x3A1E34), (0x17202F, 0x4A2438), (0x1B2636, 0x5C2C3C), (0x202D3E, 0x6E3840), (0x283748, 0x7E4644), (0x324454, 0x8E5648)];
    b.bands(160.0, 44.0, 176.0, &SKY.map(|(c, red)| blend(c, red, lit * 0.75)));
    for i in 0..34 {
        b.dot(rnd(i as f64) * 160.0, 46.0 + rnd(i as f64 + 30.0) * 70.0, 0x5E7080);
    }
    for (a, w, h, s) in [(-4.0, 24.0, 34.0, 1.0), (22.0, 14.0, 22.0, 2.0), (38.0, 20.0, 42.0, 3.0), (60.0, 16.0, 26.0, 4.0), (104.0, 18.0, 30.0, 5.0), (124.0, 20.0, 46.0, 6.0), (146.0, 18.0, 34.0, 7.0)] {
        let (c, y) = (blend(0x0E1420, 0x2E1626, lit), 178.0 - h);
        b.rect(a, y, w, h + 12.0, c);
        b.rect(a, y, w, 1.0, blend(0x2A3648, 0xC86A54, lit));
        for q in upto(0.0, w / 4.0).map(|q| q * 4.0).filter(|q| rnd(s * 9.0 + q) > 0.45) {
            b.rect(a + q, y - 2.0 - rnd(q + s) * 4.0, 3.0, 6.0, c);
        }
        for j in upto(0.0, h / 7.0 - 1.0) {
            for i in upto(0.0, w / 6.0 - 1.0).filter(|i| rnd(s * 13.0 + i * 3.0 + j * 7.0) > 0.4) {
                let on = rnd(s + i * 5.0 + j * 3.0) > 0.86;
                b.rect(a + 3.0 + i * 6.0, y + 4.0 + j * 7.0, 3.0, 4.0, if on { blend(0x4A5A50, 0xFFB06A, lit) } else { 0x080C14 });
            }
        }
    }
    b.rect(0.0, 176.0, 160.0, 14.0, blend(0x121A22, 0x3A2230, lit));
}
/// The lamp's light on the town: a cone, and a round spot at its end.
fn beam(b: &mut Px, (tx, ty): (f64, f64), angle: f64, k: f64) {
    let (long, (s, c)) = ((tx - LAMP.0).hypot(ty - LAMP.1), angle.sin_cos());
    for y in 44..189 {
        for x in 0..160 {
            let (fx, fy) = (x as f64, y as f64);
            let (dx, dy) = (fx - LAMP.0, fy - LAMP.1);
            let (r, q, far) = (dx * c + dy * s, (dy * c - dx * s).abs(), (fx - tx).hypot(fy - ty));
            let wide = 3.0 + (r / long) * 13.0;
            let spot = far < 17.0;
            if !spot && !(r > 5.0 && r < long && q < wide) {
                continue;
            }
            let v = if spot { ((17.0 - far) / 3.0 + 0.45).min(1.0) } else { (1.0 - q / wide) * 0.9 + 0.12 } * k;
            if (bay(x, y) + 0.5) / 16.0 < v {
                b.dot(fx, fy, if spot { 0x5E7A68 } else { 0x33473E });
            }
        }
    }
}
/// The drone, behind the words while it hides; then found out, and with a white flag.
fn draw_drone(t: f64, cx: &Cx, l: &mut Layers) {
    let c = cx.c;
    let ((dx, dy), hides, q) = (drone_at(t), t > 2.8 && t < 3.98, if t < CAUGHT { 1.0 } else { 0.5 });
    let x = dx + if hides { 0.7 * (c * 40.0).sin() } else { 2.0 * (c * 9.0).sin() * q };
    let y = dy + if hides { 0.5 - 7.0 * keys(t, &[(3.0, 0.0), (3.12, 1.0), (3.3, 1.0), (3.42, 0.0)]) } else { 2.5 * (c * 7.0).cos() * q };
    drone(if hides || t < 2.35 { &mut l.b } else { &mut l.m }, x, y, c, t > CAUGHT - 0.05);
    let m = &mut l.m;
    if t > CAUGHT && t < 4.5 {
        m.words("!", x + if t < 4.2 { 17.0 } else { -14.0 }, y - 12.0, 3.0, 0xFFF1B8, Some(0x0E1626), drop_in(t, CAUGHT, 5.0));
    }
    if t > 4.45 {
        let f = ease((t - 4.45) / 0.2);
        m.line(x - 9.0, y + 6.0, x - 13.0, y - 12.0 * f, 0xC9B58A);
        for i in upto(0.0, 11.0 * f) {
            m.rect(x - 14.0 - i, y - 13.0 * f + 1.2 * (i * 0.6 + c * 10.0).sin(), 1.0, 8.0, if i % 4.0 == 3.0 { 0xD5DCE8 } else { PURE });
        }
    }
}
fn flare(m: &mut Px, t: f64, lit: f64) {
    if t < BURST {
        for i in 0..14 {
            let n = i as f64;
            let (a, b) = flare_at(t - n * 0.022);
            if t - n * 0.022 > FLARE {
                m.rect(a + (n * 2.0).sin() * 1.2, b + n * 0.3, 2.0, 2.0, if i < 3 { PURE } else if i < 8 { 0xFFB08A } else { 0xA85A4A });
            }
        }
        return;
    }
    m.burst(t, BURST, (143.0, 58.0), 34, 55.0, &[PURE, 0xFFB08A, 0xFF8A6A], 0.8, 22.0, 6.0);
    if lit <= 0.02 {
        return;
    }
    let (x, y) = flare_at(t);
    for i in 0..12 {
        let n = i as f64;
        let ((s, c), r) = ((n / 12.0 * TAU + t).sin_cos(), (6.0 + 3.0 * (t * 19.0 + n * 2.0).sin()) * lit);
        m.line(x, y, x + c * r, y + s * r, if i % 2 > 0 { 0xFF9E7A } else { 0xFFE0C8 });
    }
    m.disc(x, y, 4.0 * lit, PURE);
    for i in 0..8 {
        let n = i as f64;
        let u = (t * 1.2 + n / 8.0) % 1.0;
        m.rect(x + 3.0 * (n * 3.0 + t * 4.0).sin(), y - 4.0 - u * 16.0, 2.0 - u, 2.0 - u, blend(0xFFB08A, 0x4A2438, u));
    }
}
/// The parachute and its lines, till it lies beside the answer.
fn draw_parachute(m: &mut Px, t: f64) {
    let d = answer(t);
    let fold = ease((t - 6.75) / 0.6);
    if fold >= 1.0 {
        return;
    }
    let (cx, top) = ((360.0 + d.swing * 1.4) / CP, d.y.min(300.0) / CP);
    let y = top - 30.0 + 22.0 * fold;
    if d.l < 0.12 {
        let (left, right) = ((d.x + 4.0) / CP, (d.x + 300.0 * d.s) / CP);
        for (a, b) in [(-21.0, left), (-8.0, mix(left, right, 0.33)), (8.0, mix(left, right, 0.66)), (21.0, right.min(158.0))] {
            m.line(cx + a, y + 17.0, b, top, 0xD9E0F0);
        }
    }
    parachute(m, cx + 14.0 * fold, y + 8.0 * fold, 0x4FA08A, 0.86 - 0.45 * fold, 1.0 + 0.2 * (t * 4.0).sin() * fold);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if !(0.35..=8.6).contains(&t) {
        return;
    }
    let on = keys(t, &[(0.35, 0.0), (1.2, 1.0), (7.65, 1.0), (8.5, 0.0)]);
    let lit = if t > BURST { ((t - BURST) / 0.25).min(1.0) * (1.0 - ease((t - 6.6) / 1.2)) } else { 0.0 };
    town(&mut l.b, lit);
    wipe(&mut l.b, on);
    if lit > 0.0 {
        let (x, y) = flare_at(t);
        l.b.glow(x, y, r(54.0 + 4.0 * (t * 17.0).sin()) as i32, 0xA8505A, 0.36 * lit);
    }
    let light = keys(t, &[(1.7, 0.0), (1.85, 1.0), (BURST + 0.2, 1.0), (BURST + 0.6, 0.0)]);
    let to = aim(t, cx);
    let angle = (to.1 - LAMP.1).atan2(to.0 - LAMP.0);
    if light > 0.0 && on >= 1.0 {
        beam(&mut l.b, to, angle, light);
    }
    if t > 1.5 && t < 6.3 {
        draw_drone(t, cx, l);
    }
    let m = &mut l.m;
    let down = keys(t, &[(0.45, 34.0), (1.05, 0.0), (7.65, 0.0), (8.15, 34.0)]);
    m.with(|m| {
        m.shift(0.0, r(down));
        lamp(m, if t < 1.7 { -1.9 } else { angle });
    });
    sandbags(m, down);
    if t > FLARE && t < 7.8 {
        flare(m, t, lit);
    }
    if t > 5.2 && t < 8.1 {
        draw_parachute(m, t);
    }
    if t > LANDS - 0.05 {
        for (x, dx, seed) in [(20.0, -14.0, 2.0), (110.0, 16.0, 5.0)] {
            m.steam(t, LANDS - 0.05, (x, 146.0), (dx, -4.0), 0.6, 8, [0x6E7484, 0x4A5060], seed);
        }
    }
    chat_only(&mut l.b);
    chat_only(&mut l.m);
}
/// Everything as it's seen through the goggles: green, with fine lines, specks and dark corners.
fn top(t: f64, cx: &Cx, g: &mut G) {
    let k = green(t);
    if k <= 0.0 {
        return;
    }
    g.with(|g| {
        g.alpha(k);
        g.tinge(0x2FBF62, 1.0);
        g.wash(0x8CFFB0, 1.0, BlendMode::Multiply);
        g.wash(0x04220E, 1.0, BlendMode::Plus);
        let up = if cx.team { SHELF } else { 0 };
        let mut x = Px::new(SW, SH + up);
        let tall = x.h as f64;
        for j in upto(0.0, tall / 2.0) {
            x.rect_a(0.0, j * 2.0, 160.0, 1.0, 0x001408, 0.19);
        }
        let q = (cx.c * 15.0).floor();
        for i in 0..90 {
            x.rect_a(rnd(i as f64 + q) * 160.0, rnd(i as f64 * 3.0 + q) * tall, 1.0, 1.0, 0xAAFFC8, 0.22);
        }
        let (mid, far) = (tall / 2.0 * CP, 400.0 + cx.gh() / 3.0);
        x.every(|i, j, c| {
            let d = ((i as f64 + 0.5) * CP - 224.0).hypot((j as f64 + 0.5) * CP - mid);
            let a = 0.6 * cl((d - 220.0) / (far - 220.0));
            for (v, s) in c.iter_mut().zip([0.0, 12.0, 4.0, 255.0]) {
                *v = (s * a + *v as f64 * (1.0 - a)).round() as u8;
            }
        });
        if (cx.c * 6.0).sin() > 0.0 {
            x.disc(if cx.team { 148.0 } else { 80.0 }, 8.0, 1.4, 0xFF6A5A);
        }
        g.full(&x);
    });
}

// --------------------------------------------------------------------------------- the crew ---

/// Goggles over the eyes, `k` of the way down.
fn goggles(x: &mut Px, e: &Pair, k: f64, shell: C) {
    let y = 80.0 - 17.0 * (1.0 - k) + e.y / SQ;
    for q in [-1.0, 1.0] {
        let (a, h) = (80.0 + q * 11.0 + e.x / SQ, mix(0.45, 1.0, k));
        x.oval(a, y, 10.0, 11.0 * h, 0x23262C);
        x.oval(a - 0.5, y - 0.5, 8.6, 9.6 * h, shell);
        x.oval(a, y, 7.4, 8.6 * h, 0x0A120E);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let k = keys(t, &[(0.35, 0.0), (1.05, 1.0), (7.95, 1.0), (8.7, 0.0)]);
    let p = cx.go(k, 346.0, 432.0, 0.896, 0.0);
    let mut e = EYES;
    let down = keys(t, &[(DOWN - 0.25, 0.0), (DOWN, 1.0), (BURST - 0.15, 1.0), (BURST + 0.1, 0.0)]);
    let hat = keys(t, &[(0.8, -95.0), (1.15, 0.0), (7.75, 0.0), (8.05, -110.0)]);
    let body = keys(t, &[(0.6, 50.0), (1.05, 0.0), (7.75, 0.0), (8.15, 60.0)]);
    let looks = keys(t, &[(1.7, 0.0), (1.85, 1.0), (4.7, 1.0), (4.9, 0.0)]);
    e.x += looks * mix(-10.0, 2.0, cl(aim(t, cx).0 / 125.0));
    e.y -= looks * 3.0;
    if t > 1.7 && t < CAUGHT {
        e.open *= 0.8;
    }
    e.y -= 6.0 * keys(t, &[(4.85, 0.0), (5.0, 1.0), (5.9, 1.0), (6.5, 0.0)]);
    e.x -= 6.0 * keys(t, &[(6.4, 0.0), (6.7, 1.0), (7.3, 1.0), (7.5, 0.0)]);
    e.blink(t, DOWN - 0.05);
    e.blink(t, BURST);
    blink_waiting(&mut e, t, cx, WAIT.1);
    e.open *= 1.0 + 0.1 * bump(t, CAUGHT, CAUGHT + 0.4);
    e.joyful(t, 7.3, 7.95, 4.0);
    e.size *= mix(1.0, 0.56, k);
    let salute = keys(t, &[(7.3, 0.0), (7.5, 1.0), (7.75, 1.0), (7.9, 0.0)]);
    let fires = keys(t, &[(4.5, 0.0), (4.7, 1.0), (5.0, 1.0), (5.3, 0.0)]);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        if body < 48.0 {
            x.stamp(&robe(0x3C4A38, 1.0), 80.0, 91.0 + body);
            face(x, 80.0, 80.0 + body, 33.0);
            cut_at(x, p, 498.0);
        }
        if down > 0.0 && hat > -20.0 {
            goggles(x, &e, down, 0x4A545C);
            x.rect(78.0 + e.x / SQ, 78.0 - 17.0 * (1.0 - down) + e.y / SQ, 5.0, 3.0, 0x4A545C);
        }
    }));
    a.over = Some(Box::new(move |x| {
        if hat > -94.0 || t > 7.7 && hat > -108.0 {
            x.stamp(&helmet(0x5E6E4E), 80.0, 80.0 + hat);
            if down < 0.5 && hat > -60.0 {
                for q in [-1.0, 1.0] {
                    x.rect(75.0 + q * 8.0, 62.0 + hat, 10.0, 6.0, 0x23262C);
                    x.rect(76.0 + q * 8.0, 63.0 + hat, 8.0, 4.0, 0x3E5A48);
                }
                x.rect(77.0, 64.0 + hat, 6.0, 2.0, 0x3B4048);
            }
            if hat > -30.0 && down > 0.5 {
                x.rect(61.0, 70.0 + hat, 38.0, 2.0, 0x23262C);
            }
        }
        // the flare pistol, and the salute
        if fires > 0.02 && body < 5.0 {
            x.line_by(97.0, 104.0, mix(100.0, 106.0, fires), mix(104.0, 62.0, fires), 0x3C4A38, 5.0);
            x.rect(mix(97.0, 103.0, fires), mix(100.0, 57.0, fires), 7.0, 6.0, SKIN);
            x.rect(mix(99.0, 105.0, fires), mix(94.0, 49.0, fires), 3.0, 9.0, 0xC9463F);
        }
        if salute > 0.02 {
            x.line_by(99.0, 106.0, 106.0, 86.0, 0x3C4A38, 5.0);
            x.line_by(106.0, 86.0, 99.0, mix(100.0, 74.0, salute), 0x4E5E48, 4.0);
            x.rect(94.0, mix(100.0, 70.0, salute), 8.0, 4.0, SKIN);
        }
        cut_at(x, p, 498.0);
    }));
    a
}
/// The bush one of them hides in: `down` is how far below its place it still is.
fn bush(x: &mut Px, c: f64, down: f64, hat: f64, walks: f64) {
    for q in 0..26 {
        let n = q as f64;
        let (s, z) = (n / 26.0 * TAU).sin_cos();
        x.disc(80.0 + z * 25.0 + (rnd(n) - 0.5) * 5.0, r(104.0 + down + s * 12.0 + walks * 2.0 * n.sin()), 6.0, if q % 3 > 0 { 0x2F5A34 } else { 0x3F7A44 });
    }
    x.oval(80.0, 108.0 + down, 22.0, 12.0, 0x2F5A34);
    for q in 0..46 {
        let n = q as f64;
        x.rect(80.0 + (rnd(n + 3.0) - 0.5) * 56.0, 94.0 + rnd(n + 40.0) * 30.0 + down, 3.0, 2.0, if q % 3 > 0 { 0x5FA05A } else { 0x7FC070 });
    }
    for q in [-15.0, -7.0, 3.0, 11.0, 17.0] {
        let sway = 3.0 * (c * 3.0 + q).sin();
        x.line_by(80.0 + q, 66.0 + hat, 80.0 + q * 1.3 + sway, 50.0 + hat, 0x3F7A44, 2.0);
        x.disc(80.0 + q * 1.3 + sway, 50.0 + hat, 3.0, 0x5FA05A);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, a) in l.iter_mut().enumerate() {
        let (n, c, out) = (i as f64, CLOTHES[i], i < 2);
        let k = if out { keys(t, &[(0.5 + 0.14 * n, 0.0), (1.45 + 0.14 * n, 1.0), (8.15 + 0.1 * n, 1.0), (9.1 + 0.1 * n, 0.0)]) } else { 0.0 };
        let hat = if out { hat_drop(t, 1.2, 7.75, 0.08 * n) } else { hat_drop(t, 0.7, 7.6, 0.08 * n) };
        let on = if out { k } else { keys(t, &[(0.7, 0.0), (1.1, 1.0), (7.7, 1.0), (8.15, 0.0)]) };
        let body = if out { 64.0 * (1.0 - ease((k - 0.93) / 0.07)) } else { 64.0 };
        let down = if i == 0 { 0.0 } else { keys(t, &[(DOWN - 0.2 + 0.07 * n, 0.0), (DOWN + 0.05 + 0.07 * n, 1.0), (BURST - 0.1, 1.0), (BURST + 0.15, 0.0)]) };
        dress(a, on, if out { 0.5 } else { fits(cx, 42.0, 0.5) }, 0.58);
        // the bush takes a step whenever nobody looks
        let step = keys(t, &[(2.0, 0.0), (2.25, 1.0), (2.7, 1.0), (2.95, 2.0), (4.1, 2.0), (4.35, 3.0)]);
        if out {
            lane(a, cx.seats[i], k, if i > 0 { 166.0 } else { 42.0 + 17.0 * step }, if i > 0 { 480.0 } else { 486.0 }, 560.0);
        }
        let walks = if i == 0 { bump(t, 2.0, 2.25) + bump(t, 2.7, 2.95) + bump(t, 4.1, 4.35) } else { 0.0 };
        a.y -= 7.0 * walks;
        let (dx, dy) = drone_at(t);
        if i > 0 && t > 1.7 && t < 5.6 {
            a.e.x = 8.0 * ((dx * CP - a.x) / 120.0).tanh();
            a.e.y = -7.0 * cl((a.y - dy * CP) / 200.0);
        }
        if i == 0 && t > 1.9 && t < 4.6 {
            a.e.x = 10.0 * (cx.c * 2.2).sin();
        }
        a.e.open *= 1.0 + 0.1 * bump(t, CAUGHT + 0.05 * n, CAUGHT + 0.5 + 0.05 * n);
        let up = if i == 1 { keys(t, &[(6.45, 0.0), (6.75, 1.0), (7.3, 1.0), (7.5, 0.0)]) } else { 0.0 };
        let salute = if i == 1 { 0.0 } else { keys(t, &[(7.0 + 0.07 * n, 0.0), (7.2 + 0.07 * n, 1.0), (7.5 + 0.03 * n, 1.0), (7.65 + 0.03 * n, 0.0)]) };
        a.y -= 8.0 * up;
        let (e, p, clock) = (a.e, Spot { x: a.x, y: a.y, s: a.s }, cx.c);
        a.under = Some(Box::new(move |x| {
            if out && body < 58.0 {
                x.stamp(&robe(blend(c, 0x2A3428, 0.55), 0.8), 80.0, 91.0 + body);
            }
            if hat > -60.0 {
                face(x, 80.0, 80.0, 33.0 * cl(1.0 + hat / 60.0));
            }
            if out {
                cut_at(x, p, FOOT);
            }
            if down > 0.0 && hat > -20.0 {
                goggles(x, &e, down, blend(0x4A545C, c, 0.4));
            }
        }));
        a.over = Some(Box::new(move |x| {
            if hat > -108.0 {
                x.stamp(&helmet(blend(c, 0x4E5E40, 0.45)), 80.0, 80.0 + hat);
                x.rect(78.0, 60.0 + hat, 5.0, 3.0, c);
            }
            if i == 0 && body < 55.0 {
                bush(x, clock, body, hat, walks);
            }
            let sleeve = blend(c, 0x2A3428, 0.4);
            if up > 0.02 {
                for q in [-1.0, 1.0] {
                    x.line_by(80.0 + q * 17.0, 106.0, 80.0 + q * 21.0, mix(108.0, 64.0, up), sleeve, 4.0);
                    paw(x, 80.0 + q * 21.0, mix(106.0, 60.0, up), SKIN);
                }
            }
            if salute > 0.02 {
                x.line_by(97.0, if out { 106.0 } else { 100.0 }, 104.0, 88.0, sleeve, 4.0);
                x.line_by(104.0, 88.0, 97.0, mix(100.0, 74.0, salute), blend(c, 0x2A3428, 0.3), 4.0);
                x.rect(92.0, mix(100.0, 70.0, salute), 8.0, 4.0, SKIN);
            }
            if out {
                cut_at(x, p, FOOT);
            }
        }));
    }
}
