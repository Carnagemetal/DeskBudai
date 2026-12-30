//! High Noon: the chat is cleared by a quick draw. The sun sets behind the messages, a tumbleweed rolls by, and each message is
//! shot down in turn; the last one tries to creep away. Two of the others watch from behind a barrel (one of them plays the
//! mouth organ), and the rest hold up their marks.

use super::*;
use crate::grp::update::Noise::{self, *};
use crate::grp::update::pen::GOLD;
use std::rc::Rc;

// ------------------------------------------------------------ what this and the next four share ---

/// How big somebody is out in the chat: one square of a hat is one of the scene.
pub(super) const OUT: f64 = 0.896;
/// The colour of what each of the others wears.
pub(super) const WEAR: [C; 5] = [0x3F9A6C, 0xC9862E, 0x4672C4, 0x7F5CC2, 0xCF6656];

/// 0, 1, 2 and so on, below `n`.
pub(super) fn upto(n: f64) -> impl Iterator<Item = f64> {
    (0..n.ceil().max(0.0) as i32).map(f64::from)
}
/// From `a` in steps of `by`, below `b`.
pub(super) fn steps(a: f64, b: f64, by: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(a), move |v| Some(v + by)).take_while(move |v| *v < b)
}
/// Nothing over the header or the field.
pub(super) fn chat_only(l: &mut Layers) {
    for x in [&mut l.b, &mut l.f, &mut l.m] {
        x.clear(0.0, 0.0, 160.0, 44.0);
        x.clear(0.0, 189.0, 160.0, 30.0);
    }
}
/// Which row of somebody's clothes is where the field starts.
pub(super) fn field_row(y: f64, s: f64) -> f64 {
    r(80.0 + (FOOT - y) / (3.125 * s))
}
/// Nothing of the clothes from this row down.
pub(super) fn cut(x: &mut Px, row: f64) {
    x.clear(0.0, row, 160.0, 200.0);
}
/// A kept picture turned by `a`, `s` as big and, with `flip` -1, as in a mirror.
pub(super) fn spin(x: &mut Px, p: &Pic, px: f64, py: f64, a: f64, s: f64, flip: f64) {
    x.with(|x| {
        x.shift(r(px), r(py));
        x.turn(a);
        x.scale(s * flip, s);
        x.show(&p.px, -p.at.0, -p.at.1);
    });
}
/// Everything in the chat comes up from the bottom behind a dotted edge, or goes down again. `k` 0 to 1.
pub(super) fn wipe(x: &mut Px, k: f64) {
    if k >= 1.0 {
        return;
    }
    x.every(|i, j, c| {
        if (44..189).contains(&j) && (bay(i, j) + 0.5) / 16.0 > (k * 1.4 - (189 - j) as f64 / 145.0) / 0.4 {
            *c = [0; 4];
        }
    });
}
/// Wind from `a` to `b`.
pub(super) fn wind(a: f64, b: f64, loud: f64) -> Notes {
    steps(a, b, 0.55).map(|t| (t * 1000.0, 260.0 + 140.0 * (t * 2.0).sin(), 300.0 + 160.0 * (t * 2.0 + 1.0).sin(), 640.0, loud + 0.02 * (t * 1.7).sin(), Hiss)).collect()
}
pub(super) fn boom(t: f64, loud: f64) -> Notes {
    vec![(t * 1000.0, 130.0, 48.0, 280.0, loud, Sine), (t * 1000.0, 1500.0, 260.0, 120.0, loud * 0.6, Hiss)]
}
/// These notes (Hz; nought is a rest) from `a` on, one every `step` ms.
pub(super) fn tune(a: f64, notes: &[f64], loud: f64, step: f64, what: Noise) -> Notes {
    notes.iter().enumerate().filter(|n| *n.1 > 0.0).map(|(i, f)| (a * 1000.0 + i as f64 * step, *f, *f, step * 0.85, loud, what)).collect()
}
/// How big one of the others can be on the shelf so that clothes `w` squares wide fit its seat, `most` at the most.
pub(super) fn fits(cx: &Cx, w: f64, most: f64) -> f64 {
    let n = cx.others();
    let room = if n > 0 { ((cx.home.x - cx.seats[0].x).abs() / n as f64).clamp(40.0, 204.0) } else { 204.0 };
    most.min(room * 0.97 / (w * 3.125))
}
/// Dressed: it grows to `s` with its eyes `z` of that, and looks about less, so that the clothes still fit. `k` 0 to 1.
pub(super) fn sit(a: &mut Actor, k: f64, s: f64, z: f64) {
    let k = cl(k);
    a.s = mix(a.s, s, k);
    a.e.size *= mix(1.0, z, k);
    a.e.x *= mix(1.0, 0.42, k);
    a.e.y *= mix(1.0, 0.42, k);
}
/// Out of its seat and round by the right-hand side (as far as `far`) to a place low down in the chat. `k` 0 to 1.
pub(super) fn lane(a: &mut Actor, h: Spot, k: f64, x: f64, y: f64, far: f64) {
    let k = cl(k);
    let way = |p: f64, q: f64, u: f64, v: f64| (1.0 - k).powi(3) * p + 3.0 * (1.0 - k).powi(2) * k * q + 3.0 * (1.0 - k) * k * k * u + k.powi(3) * v;
    a.x = way(h.x, mix(h.x, 420.0, 0.6), far, x);
    a.y = way(h.y, 130.0, 420.0, y);
}
/// A hat falls in from above at `a` and goes up again at `b`: how far above its place it is.
pub(super) fn hat_drop(t: f64, a: f64, b: f64, late: f64) -> f64 {
    keys(t, &[(a + late, -155.0), (a + 0.45 + late, 0.0), (b + late, 0.0), (b + 0.38 + late, -112.0)])
}
pub(super) const SKIN: C = 0xE0A878;
pub(super) fn paw(x: &mut Px, px: f64, py: f64, c: C) {
    x.rect(px - 2.0, py - 2.0, 5.0, 5.0, c);
    x.rect(px - 2.0, py - 2.0, 5.0, 1.0, light(c, 0.4));
}

// ------------------------------------------------------------------------------------ High Noon ---

/// When each message is shot, and where (in the box's units).
const SHOTS: [f64; 4] = [3.0, 3.45, 3.9, 5.25];
const MARKS: [(f64, f64); 4] = [(146.0, 157.0), (172.0, 222.0), (150.0, 303.0), (120.0, 368.0)];
const PX: f64 = 352.0;
const PY: f64 = 420.0;
const DUSK: [C; 9] = [0x160C2A, 0x1E1034, 0x2A143C, 0x361842, 0x451C46, 0x5A2348, 0x7A2F48, 0xB04C42, 0xE07A3E];
const DAWN: [C; 9] = [0x3A1F4F, 0x4E2456, 0x6A2B5C, 0x8A355A, 0xAE4452, 0xCE5A46, 0xE67C42, 0xF4A04E, 0xFAC468];

pub const SCENE: Scene =
    Scene { id: "T1", name: "High Noon", when: When::Clear, len: |_| 8.8, sounds, paint, words, actor, team: Some(team), shake: |t| SHOTS.iter().map(|a| jolt(t, *a, 2.2, 9.0)).sum(), ..USUAL };

fn sounds(_: &Cx) -> Notes {
    let mut l = wind(0.4, 2.9, 0.05);
    l.extend([(1500.0, 330.0, 328.0, 420.0, 0.1, Sine), (1710.0, 392.0, 390.0, 300.0, 0.07, Sine), (2100.0, 330.0, 328.0, 420.0, 0.1, Sine), (2310.0, 262.0, 260.0, 500.0, 0.07, Sine)]);
    for (i, a) in SHOTS.iter().enumerate() {
        let a = a * 1000.0;
        l.extend([
            (a, 1800.0, 90.0, 300.0, 0.3, Hiss),
            (a, 160.0, 45.0, 240.0, 0.24, Sine),
            (a + 60.0, 2300.0 + i as f64 * 260.0, 3300.0, 220.0, 0.08, Sine),
            (a + 420.0, 700.0, 300.0, 80.0, 0.1, Square),
        ]);
    }
    l.extend(upto(5.0).map(|i| (4350.0 + i * 130.0, 500.0 + i * 30.0, 460.0, 40.0, 0.07, Square)));
    l.extend([(5950.0, 1400.0, 500.0, 420.0, 0.12, Hiss), (6550.0, 900.0, 1500.0, 220.0, 0.07, Square)]);
    l.extend(tune(6.95, &[392.0, 0.0, 523.0, 659.0], 0.1, 110.0, Square));
    l
}

// ---- clothes and things
fn cowboy_hat(x: &mut Px, main: C, band: C) {
    let (d, l) = (dark(main, 0.3), light(main, 0.22));
    for j in upto(11.0) {
        let w = 20.0 - (if j < 3.0 { (3.0 - j) * 1.5 + 1.0 } else { 0.0 }) + j * 0.25;
        x.rect(-w / 2.0, j - 11.0, w, 1.0, main);
        x.rect(w / 2.0 - 3.0, j - 11.0, 3.0, 1.0, d);
        if j > 1.0 {
            x.rect(1.0 - w / 2.0, j - 11.0, 2.0, 1.0, l);
        }
    }
    x.rect(-2.0, -10.0, 4.0, 2.0, d);
    x.rect(-11.0, -3.0, 22.0, 3.0, band);
    x.rect(-1.5, -3.0, 3.0, 3.0, GOLD);
    x.rect(-17.0, 0.0, 34.0, 2.0, main);
    x.rect(-17.0, 0.0, 34.0, 1.0, l);
    x.rect(-15.0, 2.0, 30.0, 1.0, d);
    x.rect(-20.0, -1.0, 5.0, 2.0, main);
    x.rect(15.0, -1.0, 5.0, 2.0, main);
    x.rect(-21.0, -3.0, 3.0, 2.0, main);
    x.rect(18.0, -3.0, 3.0, 2.0, main);
}
fn hat(key: C, main: C, band: C) -> Rc<Pic> {
    pic(&format!("t1hat{key}"), 60, 34, (30.0, 20.0), |x| cowboy_hat(x, main, band))
}
fn scarf(x: &mut Px, cx: f64, y: f64, c: C) {
    let (d, l) = (dark(c, 0.3), light(c, 0.2));
    for j in upto(10.0) {
        let w = 31.0 - j * 3.0;
        x.rect(cx - w / 2.0, y + j, w, 1.0, if j % 3.0 == 2.0 { d } else { c });
        x.rect(cx - w / 2.0, y + j, 2.0, 1.0, l);
    }

    for (a, b) in [(-9.0, 1.0), (0.0, 2.0), (8.0, 1.0), (-4.0, 4.0), (4.0, 4.0), (0.0, 6.0)] {
        x.dot(cx + a, y + b, 0xFFE9D6);
    }
}
/// A face in the shade of its hat.
fn shade(x: &mut Px, cx: f64, cy: f64, w: f64) {
    for j in upto(20.0) {
        let q = w * (if j < 15.0 { 1.0 } else { 1.0 - 0.08 * (j - 14.0) });
        x.rect(cx - q / 2.0, cy - 8.0 + j, q, 1.0, if j < 3.0 { 0x170B12 } else { 0x2A1620 });
    }
}
/// A row of stitches right across what's there already, one square up and one down by turns.
fn stitches(x: &mut Px, half: i32, y: f64, c: C) {
    for i in -half..half {
        if x.get(i as f64, y).is_some() {
            x.rect(i as f64, y + if i.rem_euclid(6) < 3 { 0.0 } else { 1.0 }, 1.0, 2.0, c);
        }
    }
}
fn poncho() -> Rc<Pic> {
    pic("t1pon", 70, 46, (35.0, 2.0), |x| {
        x.plate(0.0, 0.0, &[(-10.0, 0.0), (10.0, 0.0), (23.0, 9.0), (29.0, 40.0), (-29.0, 40.0), (-23.0, 9.0)], &tones(0x8A4B32));
        for (y, c) in [(10.0, 0xE8B04A), (13.0, 0xC9342F), (24.0, 0xE8B04A)] {
            stitches(x, 30, y, c);
        }
    })
}
fn small_poncho(c: C) -> Rc<Pic> {
    pic(&format!("t1pn{c}"), 70, 46, (35.0, 2.0), |x| {
        x.plate(0.0, 0.0, &[(-9.0, 0.0), (9.0, 0.0), (20.0, 8.0), (24.0, 40.0), (-24.0, 40.0), (-20.0, 8.0)], &tones(blend(c, 0x3A2418, 0.45)));

        stitches(x, 24, 12.0, 0xF1DDB0);
    })
}
/// The pistol, pointing left and `a` down (radians).
fn pistol(x: &mut Px, gx: f64, gy: f64, a: f64) {
    let (s, c) = a.sin_cos();
    let mut q = |i: f64, j: f64, col: C| x.rect(gx - (i * c - j * s) * 1.2, gy + (i * s + j * c) * 1.2, 1.6, 1.6, col);
    for i in steps(0.0, 13.0, 0.7) {
        q(i, -3.0, 0xC6CDE0);
        q(i, -2.0, 0x7C849C);
    }
    for i in steps(1.0, 6.0, 0.7) {
        for j in steps(-3.0, 2.0, 1.0) {
            q(i, j, if j < -1.0 { 0xDDE2F0 } else { 0x8A91A8 });
        }
    }
    for j in upto(7.0) {
        for i in steps(-3.0, 1.0, 1.0) {
            q(i - j * 0.4, j - 1.0, if i < -2.0 { 0xB87A4A } else { 0x8A5230 });
        }
    }
}
/// Where its muzzle is, from the hand.
fn muzzle(a: f64) -> (f64, f64) {
    let (s, c) = a.sin_cos();
    (-(13.0 * c + 2.5 * s) * 1.2, (13.0 * s - 2.5 * c) * 1.2)
}
fn aim_at(i: usize) -> f64 {
    let (x, y) = MARKS[i];
    (y / CP - (PY / CP + 11.0)).atan2(PX / CP - 21.0 - x / CP)
}
fn aim(t: f64) -> f64 {
    let a: [f64; 4] = std::array::from_fn(aim_at);
    let v = keys(t, &[(2.82, 1.3), (2.97, a[0]), (3.12, a[0]), (3.4, a[1]), (3.57, a[1]), (3.85, a[2]), (4.02, a[2]), (4.5, a[3]), (5.6, a[3]), (5.85, -1.45), (6.5, -1.45), (6.85, 1.3 + TAU)]);
    v - SHOTS.iter().map(|s| jolt(t, *s, 0.5, 9.0)).sum::<f64>()
}

// ---- the place
fn mesa(x: &mut Px, px: f64, py: f64, w: f64, h: f64, c: C) {
    let (d, l) = (dark(c, 0.22), light(c, 0.12));
    x.rect(px, py - h, w, h, c);
    x.rect(px - 2.0, py - h * 0.62, w + 4.0, h * 0.62, c);
    x.rect(px - 5.0, py - h * 0.25, w + 10.0, h * 0.25, c);
    x.rect(px + w * 0.7, py - h, w * 0.3, h, d);
    x.rect(px, py - h, w * 0.7, 1.0, l);
    for i in steps(2.0, h, 4.0) {
        x.rect(px, py - h + i, w, 1.0, d);
    }
}
fn cactus(x: &mut Px, px: f64, py: f64, h: f64, c: C) {
    let (d, l) = (dark(c, 0.35), light(c, 0.2));
    x.rect(px - 2.0, py - h, 5.0, h, c);
    x.rect(px - 2.0, py - h, 1.0, h, l);
    x.rect(px + 1.0, py - h, 2.0, h, d);
    x.rect(px - 1.0, py - h - 1.0, 3.0, 1.0, c);
    x.rect(px - 7.0, py - h * 0.55, 5.0, 3.0, c);
    x.rect(px - 7.0, py - h * 0.8, 3.0, h * 0.27, c);
    x.rect(px + 3.0, py - h * 0.4, 5.0, 3.0, d);
    x.rect(px + 6.0, py - h * 0.66, 3.0, h * 0.28, d);
}
fn tumbleweed(x: &mut Px, cx: f64, cy: f64, rad: f64, a: f64) {
    x.disc(cx, cy, rad, 0x5E3A1E);
    x.disc(cx - 1.0, cy - 1.0, rad - 2.0, 0x7A5028);
    for i in 0..6 {
        let (s, c) = (a + i as f64 * 1.05).sin_cos();
        x.ring(cx + c * rad * 0.3, cy + s * rad * 0.3, rad * 0.68, [0x9A6A36, 0xC08A48, 0xE0B070][i % 3]);
    }
}
fn saloon(x: &mut Px, px: f64, base: f64) {
    let (c, d, l) = (0x5A2C3A, 0x3A1A28, 0x8A4A4E);
    x.rect(px, base - 20.0, 40.0, 20.0, c);
    for i in steps(3.0, 40.0, 4.0) {
        x.rect(px + i, base - 20.0, 1.0, 20.0, d);
    }
    x.rect(px + 6.0, base - 25.0, 28.0, 5.0, c);
    x.rect(px + 5.0, base - 26.0, 30.0, 1.0, l);
    x.rect(px - 1.0, base - 21.0, 42.0, 1.0, l);
    x.rect(px + 5.0, base - 19.0, 30.0, 8.0, 0xF1C98A);
    x.words("SALOON", px + 20.0, base - 17.5, 1.0, 0x4A2418, None, flat);
    x.rect(px - 2.0, base - 10.0, 44.0, 2.0, d);
    x.rect(px - 1.0, base - 10.0, 2.0, 10.0, d);
    x.rect(px + 39.0, base - 10.0, 2.0, 10.0, d);
    x.rect(px + 15.0, base - 7.0, 10.0, 7.0, 0x1A0C16);
    x.rect(px + 15.0, base - 6.0, 4.0, 4.0, l);
    x.rect(px + 21.0, base - 6.0, 4.0, 4.0, l);
    for q in [4.0, 30.0] {
        x.rect(px + q, base - 7.0, 6.0, 5.0, 0xFFD98A);
    }
}
/// The sky, the clouds, the sun and some birds. `br`: how far the evening has come.
fn sky(b: &mut Px, t: f64, br: f64) {
    let sk: [C; 9] = std::array::from_fn(|i| blend(DUSK[i], DAWN[i], br));
    b.bands(160.0, 44.0, 164.0, &sk);
    b.rect(0.0, 164.0, 160.0, 25.0, sk[8]);
    if br < 0.9 {
        for i in upto(30.0) {
            b.dot(rnd(i + 2.0) * 160.0, 46.0 + rnd(i + 60.0) * 50.0, blend(0x8A6A9A, sk[2], br));
        }
    }

    for i in 0..6 {
        let n = i as f64;
        let (x, y, c) = ((n * 47.0 + t * 2.4) % 220.0 - 50.0, 56.0 + n * 15.0, sk[8.min(2 + i)]);
        b.rect(x, y, 46.0, 2.0, blend(c, 0xE8705A, 0.22 + 0.25 * br));
        b.rect(x + 9.0, y - 2.0, 24.0, 2.0, blend(c, 0xE8705A, 0.16 + 0.2 * br));
    }
    let sy = mix(148.0, 154.0, cl((t - 1.0) / 6.0)) + if t < 3.0 { 30.0 * (1.0 - ease((t - 0.6) / 0.7)) } else { 60.0 * ease((t - 6.95) / 0.75) };
    b.with(|b| {
        b.only(0.0, 44.0, 160.0, 120.0);
        b.glow(136.0, sy, 40, 0xE8784A, 0.5);
        b.disc(136.0, sy, 24.0, 0xFFC15C);
        b.disc(136.0, sy, 22.0, blend(0xFFE7A0, 0xFFB05A, cl((t - 1.0) / 6.0)));
        for i in upto(4.0) {
            b.rect(112.0, sy + 3.0 + i * 4.0, 48.0, 1.0, 0xF28A3E);
        }
    });
    if br > 0.2 {
        for i in upto(3.0) {
            let px = 60.0 + i * 13.0 + t * 3.0;
            let py = 52.0 + i * 5.0 + 2.0 * (t + i).sin();
            let w = if (t * 4.0 + i).sin() > 0.0 { 1.0 } else { 0.0 };
            b.rect(px, py, 2.0, 1.0, 0x2A1430);
            b.rect(px - 3.0, py - 1.0 - w, 3.0, 1.0, 0x2A1430);
            b.rect(px + 2.0, py - 1.0 - w, 3.0, 1.0, 0x2A1430);
        }
    }
}
/// The town and the desert; all of it comes up from below, `off` 1 to 0.
fn town(b: &mut Px, off: f64) {
    let up = |q: f64| off * q;
    mesa(b, 60.0, 164.0 + up(60.0), 24.0, 22.0, 0x6B2C41);
    mesa(b, 20.0, 164.0 + up(70.0), 14.0, 14.0, 0x5E2740);
    mesa(b, 140.0, 164.0 + up(60.0), 18.0, 26.0, 0x7A3444);
    let gy = 162.0 + up(50.0);
    for j in upto(30.0) {
        b.rect(0.0, gy + j, 160.0, 1.0, blend(0xC06A3C, 0x6E3230, j / 30.0));
    }
    for i in upto(60.0) {
        b.rect(rnd(i) * 160.0, gy + 2.0 + rnd(i + 40.0) * 26.0, 2.0 + rnd(i + 7.0) * 6.0, 1.0, if i % 2.0 != 0.0 { 0x8A4230 } else { 0xDC8E54 });
    }
    saloon(b, 6.0, gy + 4.0);
    cactus(b, 62.0, gy + 14.0, 20.0, 0x2F5A44);
    cactus(b, 94.0, gy + 5.0, 11.0, 0x2F5A44);

    // a fence and a skull by the road
    for i in upto(5.0) {
        b.rect(-2.0 + i * 10.0, gy + 12.0, 2.0, 11.0, 0x5E3420);
    }
    b.rect(-2.0, gy + 14.0, 44.0, 2.0, 0x8A5230);
    b.rect(-2.0, gy + 19.0, 44.0, 1.0, 0x8A5230);
    b.disc(80.0, gy + 20.0, 3.0, 0xE8DCC0);
    b.rect(78.0, gy + 22.0, 4.0, 3.0, 0xE8DCC0);
    b.rect(78.6, gy + 19.0, 1.0, 2.0, 0x3A1A20);
    b.rect(81.0, gy + 19.0, 1.0, 2.0, 0x3A1A20);
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    if !(0.3..=8.3).contains(&t) {
        return;
    }
    let on = keys(t, &[(0.3, 0.0), (1.3, 1.0), (7.35, 1.0), (8.25, 0.0)]);
    sky(&mut l.b, t, ease((t - 5.3) / 1.3));
    wipe(&mut l.b, on);
    town(&mut l.b, 1.0 - on);
    // the tumbleweed, along the top of the field
    let u = (t - 1.25) / 1.9;
    if u > 0.0 && u < 1.0 {
        let px = mix(-10.0, 172.0, u);
        let py = 180.0 - 10.0 * (u * 13.0).sin().abs();
        l.f.oval(px, 189.0, 6.0 * (1.0 - (181.0 - py) / 16.0), 1.0, 0x4A2028);

        tumbleweed(&mut l.f, px, py, 9.0, u * 22.0);
    }
    // the shots, what they hit, and the dust where it lands
    for (i, a) in SHOTS.into_iter().enumerate() {
        let (n, v, x, y) = (i as f64, t - a, MARKS[i].0 / CP, MARKS[i].1 / CP);
        if (0.0..0.09).contains(&v) {
            let (mx, my) = muzzle(aim_at(i));
            l.f.line(PX / CP - 21.0 + mx, PY / CP + 11.0 + my, x, y, 0xFFE9A8);
        }
        l.f.burst(t, a, (x, y), 26, 60.0, &[0xFFFFFF, GOLD, 0xC6CDE0], 0.55, 60.0, n * 13.0);
        if (0.0..0.14).contains(&v) {
            l.f.spark(x, y, r(3.0 + 30.0 * v), 0xFFFFFF);
        }
        for (dx, seed) in [(12.0, n), (-12.0, n + 3.0)] {
            l.m.steam(t, a + 0.72, (x, 188.0), (dx, -6.0), 0.5, 7, [0xC98A5A, 0x8A4A34], seed);
        }
    }
    chat_only(l);
}

fn words(t: f64, _: &Cx, g: &mut G) {
    for i in 0..4 {
        let (u, (x, y), n) = (t - SHOTS[i], MARKS[i], i as f64);
        if u < 0.0 {
            // they shiver, and the last one hops a little further off each time nobody looks
            let k = keys(t, &[(2.2, 0.0), (2.6, 1.0)]) * if i == 3 && t > 4.95 { 1.8 } else { 1.0 };
            let q = if i == 3 { keys(t, &[(4.3, 0.0), (4.42, 1.0), (4.5, 1.0), (4.62, 2.0), (4.7, 2.0), (4.82, 3.0)]) } else { 0.0 };
            g.with(|g| {
                g.shift(k * 0.9 * (t * 47.0 + n * 2.0).sin() - q * 17.0, -4.0 * (q * PI).sin().abs());
                g.msg(i);
            });
            continue;
        }
        let down = -330.0 * u + 980.0 * u * u;
        if down < 560.0 && g.has(i) {
            g.with(|g| {
                g.shift(if i == 3 { -51.0 } else { 0.0 } + [-50.0, 40.0, -35.0, 45.0][i] * u, down);
                g.with(|g| {
                    g.about(x + 20.0, y, [-6.0, 7.0, -7.0, 8.0][i] * u * 0.9, 1.0 - 0.12 * (u * 2.0).min(1.0));
                    g.msg(i);
                });
                // the hole
                g.oval(x, y, 9.0, 9.0, 0x17101A);
            });
        }
    }
    g.empty(keys(t, &[(7.9, 0.0), (8.5, 1.0)]));
}

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let w = keys(t, &[(0.35, 0.0), (1.1, 1.0), (7.5, 1.0), (8.25, 0.0)]);
    let p = cx.go(w, PX, PY, OUT, 0.0);
    let mut e = EYES;
    e.open = mix(1.0, 0.42, keys(t, &[(1.55, 0.0), (1.9, 1.0), (5.6, 1.0), (5.8, 0.0)]));
    if t > 4.4 && t < 5.3 {
        e.open *= 0.8;
    }
    e.x += keys(t, &[(1.3, 0.0), (1.5, -7.0), (2.9, 7.0), (3.0, -7.0), (5.6, -7.0), (5.8, -8.0), (6.5, -6.0), (6.7, 0.0)]);
    e.open *= 1.0 - 0.75 * bump(t, 5.85, 6.35);

    e.x += SHOTS.iter().map(|a| jolt(t, *a, 5.0, 9.0)).sum::<f64>();
    e.joyful(t, 6.75, 7.4, 0.0);
    e.blink(t, 1.25);
    e.size *= mix(1.0, 0.56, w);
    let by = keys(t, &[(0.75, 64.0), (1.2, 0.0), (7.15, 0.0), (7.55, 64.0)]);
    let row = field_row(p.y, p.s);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        if by <= 60.0 {
            x.stamp(&poncho(), 80.0, 96.0 + by);
            shade(x, 80.0, 80.0 + by, 32.0);
            cut(x, row);
        }
    }));
    a.over = Some(Box::new(move |x| {
        if by < 60.0 {
            scarf(x, 80.0, 89.0 + by + keys(t, &[(1.4, 9.0), (1.65, 0.0)]), 0xC9342F);
            if t > 2.82 && t < 6.85 {
                draw_gun(x, t, by);
            } else {
                x.rect(60.0, 103.0 + by, 7.0, 6.0, SKIN);
            }
            cut(x, row);
        }
        // the hat, and a hand that tips it
        let hy = keys(t, &[(1.05, -96.0), (1.38, 0.0), (7.3, 0.0), (7.62, -120.0)]);
        let tip = keys(t, &[(6.75, 0.0), (6.95, 1.0), (7.12, 1.0), (7.28, 0.0)]);
        if hy > -90.0 || t > 7.3 && hy > -118.0 {
            let off = if t > 7.3 { hy } else { 0.0 };
            spin(x, &hat(0, 0x9A5E36, 0xB8322F), 80.0 + 3.0 * tip - off * 0.12, 73.0 + hy - 6.0 * tip, -0.3 * tip - off * 0.06, 1.0, 1.0);
        }
        if tip > 0.02 {
            x.line_by(98.0, 104.0, 101.0, 76.0 - 6.0 * tip + 14.0 * (1.0 - tip), 0x6E3A28, 5.0);
            x.rect(97.0, 71.0 - 6.0 * tip + 14.0 * (1.0 - tip), 7.0, 6.0, 0xE0A878);
        }
    }));
    a
}
/// The arm, the pistol, its flashes, and the smoke that's blown away afterwards.
fn draw_gun(x: &mut Px, t: f64, by: f64) {
    let a = aim(t);
    let (mx, my) = muzzle(a);
    let gx = 59.0 + keys(t, &[(5.6, 0.0), (5.85, -5.0), (6.5, -5.0), (6.8, 0.0)]);
    let gy = 91.0 + keys(t, &[(5.6, 0.0), (5.85, 7.0), (6.5, 7.0), (6.8, 0.0)]);
    x.line_by(68.0, 100.0 + by, gx + 2.0, gy + 2.0, 0x6E3A28, 5.0);
    pistol(x, gx, gy, a);
    x.rect(gx - 3.0, gy - 1.0, 7.0, 6.0, 0xE0A878);
    x.rect(gx - 3.0, gy - 1.0, 7.0, 1.0, 0xF4C8A0);
    for s in SHOTS {
        let u = (t - s) / 0.15;
        if (0.0..1.0).contains(&u) {
            let rad = 11.0 * (1.0 - u * 0.5);
            for i in upto(8.0) {
                let q = i / 8.0 * TAU + 0.2;
                x.line_by(
                    gx + mx,
                    gy + my,
                    gx + mx + q.cos() * rad * (if i % 2.0 != 0.0 { 1.0 } else { 0.6 }),
                    gy + my + q.sin() * rad * (if i % 2.0 != 0.0 { 1.0 } else { 0.6 }),
                    if i % 2.0 != 0.0 { GOLD } else { 0xFFFFFF },
                    2.0,
                );
            }
            x.disc(gx + mx, gy + my, 3.0, 0xFFFFFF);
        }
    }
    if t > 5.95 {
        x.steam(t, 5.95, (gx + mx + 2.0, gy + my), (-44.0, -7.0), 0.6, 16, [0xF2ECF6, 0xB8AAC4], 3.0);
        let q = (t - 5.95) / 0.35;
        if q < 1.0 {
            for i in upto(3.0) {
                x.rect(gx + 9.0 - q * 12.0, gy + my - 3.0 + i * 3.0, 6.0, 1.0, 0xF6F0FF);
            }
        }
    } else if t > 5.35 {
        for i in upto(9.0) {
            let q = (t * 0.9 + i / 9.0) % 1.0;
            x.disc(gx + mx + 2.5 * (q * 8.0 + i).sin(), gy + my - q * 20.0, 1.0 + 2.0 * q, if i % 2.0 != 0.0 { 0xD9D0E0 } else { 0xA89AB4 });
        }
    }
}

// ---- the others
/// Up to the chest in a barrel; `hit`: how hard it was just shaken.
fn barrel(x: &mut Px, by: f64, hit: f64) {
    for j in upto(24.0) {
        let w = 17.0 + 3.0 * (j / 23.0 * PI).sin();
        let y = 98.0 + by + j;
        x.rect(80.0 - w, y, 2.0 * w, 1.0, if j % 9.0 == 4.0 { 0x3A2A20 } else { 0xA9743F });
        x.rect(80.0 - w, y, 3.0, 1.0, 0xD09A5E);
        x.rect(80.0 + w - 4.0, y, 4.0, 1.0, 0x6E4422);
        for q in [-8.0, 1.0, 9.0] {
            x.dot(80.0 + q, y, 0x6E4422);
        }
    }
    x.rect(64.0, 97.0 + by, 32.0, 2.0, 0x2A1A14);
    paw(x, 61.0, 104.0 + by, SKIN);
    paw(x, 98.0, 104.0 + by, SKIN);
    if hit > 0.1 {
        for q in upto(7.0) {
            x.rect(68.0 + q * 4.0, 95.0 - 14.0 * hit * rnd(q + 3.0) + by, 2.0, 2.0, if q % 2.0 != 0.0 { 0xF0F1F6 } else { 0xFFE9A8 });
        }
    }
}
fn mouth_organ(x: &mut Px, by: f64, t: f64) {
    x.rect(70.0, 94.0 + by, 20.0, 5.0, 0x8A93A8);
    x.rect(70.0, 94.0 + by, 20.0, 1.0, 0xE8ECF6);
    for q in upto(6.0) {
        x.rect(72.0 + q * 3.0, 96.0 + by, 2.0, 2.0, 0x2A2F40);
    }

    paw(x, 69.0, 96.0 + by, SKIN);
    paw(x, 91.0, 96.0 + by, SKIN);
    if t > 1.7 && t < 2.85 {
        for q in upto(3.0) {
            let u = ((t - 1.7) * 0.8 + q / 3.0) % 1.0;
            let px = 98.0 + u * 20.0 + 4.0 * (u * 7.0 + q).sin();
            let py = 82.0 - u * 26.0;
            if u < 0.9 {
                x.rect(px, py, 3.0, 2.0, 0xFFE9A8);
                x.rect(px + 2.0, py - 6.0, 1.0, 6.0, 0xFFE9A8);
                x.rect(px + 2.0, py - 6.0, 3.0, 1.0, 0xFFE9A8);
            }
        }
    }
}
/// A card with its marks out of ten, `up` this far.
fn marks(x: &mut Px, i: usize, up: f64) {
    if up <= 0.02 {
        return;
    }
    let y = mix(128.0, 95.0, up);
    x.rect(69.0, y, 22.0, 16.0, 0x8A5230);
    x.rect(70.0, y + 1.0, 20.0, 14.0, 0xFFF6E0);
    x.words(["10", "9", "10"][(i - 2) % 3], 80.0, y + 3.0, 2.0, 0xB8322F, None, flat);
    paw(x, 68.0, y + 9.0, SKIN);
    paw(x, 92.0, y + 9.0, SKIN);
    x.clear(0.0, 119.0, 160.0, 41.0);
}
/// The first two come down into the chat, the rest dress up on the shelf.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let pops = |i: f64| SHOTS.iter().map(|s| hill(t, s + 0.04 * i, s + 0.42 + 0.04 * i)).sum::<f64>();
    for (n, q) in l.iter_mut().enumerate() {
        let (i, c, down) = (n as f64, WEAR[n], n < 2);
        let k = if down { keys(t, &[(0.5 + 0.12 * i, 0.0), (1.4 + 0.12 * i, 1.0), (7.25 + 0.1 * i, 1.0), (8.2 + 0.1 * i, 0.0)]) } else { 0.0 };
        let dressed = if down { k } else { keys(t, &[(0.7 + 0.08 * i, 0.0), (1.1 + 0.08 * i, 1.0), (7.2, 1.0), (7.7, 0.0)]) };
        let hy = if down { hat_drop(t, 1.25, 7.15, 0.08 * i) } else { hat_drop(t, 0.85, 7.1, 0.08 * i) };
        let by = keys(t, &[(1.0 + 0.1 * i, 60.0), (1.4 + 0.1 * i, 0.0), (7.0, 0.0), (7.35, 60.0)]);
        sit(q, dressed, if down { 0.5 } else { fits(cx, 43.0, 0.5) }, 0.58);
        let (h, pop) = (cx.seats[n], if down { 0.0 } else { pops(i) });
        if down {
            let foot = if n == 0 { 470.0 } else { 478.0 };
            if t > 5.0 && k < 1.0 {
                (q.x, q.y) = (mix(h.x, if n == 0 { 150.0 } else { 50.0 }, k), mix(h.y, foot, k));
            } else {
                // (out of the way of what falls)
                let x = if n == 0 { keys(t, &[(2.9, 170.0), (3.7, 138.0), (3.9, 138.0), (4.15, 218.0), (4.35, 218.0), (4.55, 145.0), (5.4, 145.0), (5.8, 150.0)]) } else { 50.0 };
                lane(q, h, k, x, foot, 560.0);
            }
        }
        let mut hit = 0.0;
        if n == 0 {
            hit = [3.81, 4.21, 4.58, 5.86].iter().map(|s| jolt(t, *s, 1.0, 9.0)).sum();
            q.y += 9.0 * hit * k;
            if t > 6.0 {
                q.e.joyful(t, 6.1, 7.0, 6.0);
            }
        } else if n == 1 {
            q.y += 34.0 * k * keys(t, &[(2.85, 0.0), (3.05, 1.0), (5.7, 1.0), (6.0, 0.0)]);
            if t > 2.9 && t < 5.6 {
                q.e.open *= 1.05;
            }
        } else {
            q.e.open *= 1.0 - 0.6 * pop;
        }
        let row = if down { field_row(q.y, q.s) } else { 160.0 };
        q.under = Some(Box::new(move |x| {
            if by > 58.0 {
                return;
            }
            if down {
                x.stamp(&small_poncho(c), 80.0, 95.0 + by);
                shade(x, 80.0, 80.0 + by, 32.0);
                cut(x, row);
            } else {
                shade(x, 80.0, 80.0, 32.0 * cl(1.0 - by / 60.0));
            }
        }));
        q.over = Some(Box::new(move |x| {
            if by < 58.0 && (down || by < 20.0) {
                scarf(x, 80.0, 89.0 + if down { by } else { 0.0 }, c);
                match n {
                    0 => barrel(x, by, hit),
                    1 => mouth_organ(x, by, t),
                    _ => {}
                }
            }
            cut(x, row);
            if hy > -108.0 {
                let tilt = if n % 2 == 1 { 0.35 * pop } else { -0.35 * pop };
                spin(x, &hat(c, blend(c, 0x4A2A1A, 0.35), 0xF1DDB0), 80.0, 73.0 + hy - 13.0 * pop, tilt, 1.0, 1.0);
            }
            if !down {
                marks(x, n, keys(t, &[(5.85 + 0.12 * i, 0.0), (6.1 + 0.12 * i, 1.0), (6.95, 1.0), (7.15, 0.0)]));
            }
        }));
    }
}
