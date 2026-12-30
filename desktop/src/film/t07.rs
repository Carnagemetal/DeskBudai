//! Your Turn: after a reply. The question winds itself up into a grumpy monster on a moonlit plain. The leader is a wizard with
//! a menu: Ask, Think, and then the answer itself is the spell that bursts it into stars. The others: a sword, someone who hands
//! over the magic, an archer, and falling stars from the shelf.
//!
//! Some of what's in here is shared by the next few scenes: how the others are dressed and placed, and a message in pieces.

use super::*;
use crate::grp::update::Noise::{self, *};
use crate::grp::update::pen::{Al, GOLD, PURE};
use crate::grp::update::theme::gear;

const BEAST: (f64, f64) = (43.0, 109.0);
const HERO: (f64, f64) = (117.0, 100.0);
const CAST: f64 = 3.75;
const HIT: f64 = 5.0;
const BOOM: f64 = 5.95;
const WIN: f64 = 6.25;
const OUT: f64 = 7.75;
/// When each line of the menu is picked.
const PICK: [f64; 3] = [1.95, 2.85, CAST - 0.15];
/// The colour round words, and the night when the spell is cast.
const INK: C = 0x10142E;
const NIGHT: C = 0x04030C;

pub const SCENE: Scene = Scene {
    id: "T7",
    name: "Your Turn",
    when: When::Reply,
    len: |_| 9.0,
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    over_team: Some(over_team),
    top: Some(spell),
    shake: |t| jolt(t, 1.3, 1.6, 6.0) + jolt(t, HIT, 3.4, 2.2) + jolt(t, BOOM, 4.0, 5.0),
    shelf: Some(shelf),
    ..USUAL
};

// ------------------------------------------------------------ shared with the next scenes ---

/// The others' clothes, and the colours of their eyes.
pub(super) const CLOTHES: [C; 5] = [0x2E8F6B, 0xC9822A, 0x3E6CB0, 0x7E5BC8, 0xC8523E];
pub(super) const OWN: [C; 5] = [0x7FE0A8, 0xF5BC5D, 0x94BEFF, 0xC6A6FF, 0xFF9E8C];
/// At this size a hat's squares are as big as the stage's.
pub(super) const FULL: f64 = 0.896;

/// The middle of the eyes in their picture of 160 by 160.
pub(super) fn middle(e: &Pair) -> (f64, f64) {
    (80.0 + r(e.x / SQ), 80.0 + r(e.y / SQ))
}
/// It looks towards this place (in a window of 250), this much.
pub(super) fn glance(e: &mut Pair, x: f64, y: f64, k: f64) {
    e.x += 22.0 * ((x - 125.0) / 125.0).tanh() * k;
    e.y += 17.0 * ((y - 107.0) / 125.0).tanh() * k;
}
/// One of the others, `w` dressed, on its way (`k`) from its seat to a place on the stage (in squares), where it's this big.
/// Dressed ones are drawn bigger, with smaller eyes: the eyes look the same.
#[allow(clippy::too_many_arguments)]
pub(super) fn place(q: &mut Actor, cx: &Cx, i: usize, w: f64, k: f64, (x, y): (f64, f64), s: f64, arc: f64) {
    let (n, seat) = (cx.others(), cx.seats[i].s);
    let dressed = if n > 4 { 0.42 } else if n > 3 { 0.48 } else { 0.54 } * seat / 0.32;
    q.put(cx.go_mate(i, k, x * CP, y * CP, s, arc));
    q.s = mix(mix(seat, s * 0.62, k), mix(dressed, s, k), w);
}
/// The same for one that stays in its seat.
pub(super) fn sit(q: &mut Actor, cx: &Cx, i: usize, w: f64) {
    place(q, cx, i, w, 0.0, (0.0, 0.0), 0.5, 0.0);
}
/// Its clothes, `w` of them there. Both are told where the middle of the eyes is, and the hat how far up it still is.
pub(super) fn wearing<'a>(q: &mut Actor<'a>, w: f64, under: impl Fn(&mut Px, f64, f64) + 'a, over: impl Fn(&mut Px, f64, f64, f64) + 'a) {
    let (x, y) = middle(&q.e);
    if w > 0.0 {
        q.under = Some(Box::new(move |p| {
            p.alpha(w);
            under(p, x, y);
        }));
        q.over = Some(Box::new(move |p| {
            p.alpha(w);
            over(p, x, y, r(14.0 * (1.0 - w)));
        }));
    }
    q.e.size *= mix(1.0, 0.6, w);
}
/// The lower down, the nearer.
pub(super) fn by_depth(l: &mut [Actor]) {
    l.sort_by(|a, b| a.z.unwrap_or(a.y).total_cmp(&b.z.unwrap_or(b.y)));
    l.iter_mut().for_each(|a| a.z = None);
}
/// A picture that reaches up over the shelf: nought is where the stage has it.
pub(super) fn tall(g: &mut G, f: impl FnOnce(&mut Px)) {
    let mut l = Px::new(SW, SH + SHELF);
    l.with(|l| {
        l.shift(0.0, SHELF as f64);
        f(l);
    });
    g.full(&l);
}
/// A colour from stop to stop.
pub(super) fn ramp(l: &[(f64, C)], v: f64) -> C {
    if v <= l[0].0 {
        return l[0].1;
    }
    l.windows(2).find(|w| v < w[1].0).map_or(l[l.len() - 1].1, |w| blend(w[0].1, w[1].1, (v - w[0].0) / (w[1].0 - w[0].0)))
}
/// Only half there.
pub(super) fn faint(x: &mut Px, a: f64, f: impl FnOnce(&mut Px)) {
    x.with(|x| {
        x.alpha(a);
        f(x);
    });
}
/// Where a piece of a message has got to: moved, turned (about its own middle), how big and how solid.
pub(super) struct Piece {
    pub at: (f64, f64),
    pub turn: f64,
    pub size: f64,
    pub a: f64,
}
/// Message `i` in pieces, so many across and down: `f` is told which one, and where its middle is.
pub(super) fn pieces(g: &mut G, i: usize, (across, down): (usize, usize), wide: f64, f: impl Fn(usize, usize, (f64, f64)) -> Piece) {
    if !g.has(i) {
        return;
    }
    let (x, y, w, h) = g.place(i);
    let wide = wide.max(g.reach(i) - 8.0);
    // (a little is left over at its foot: that goes with the last row, so that the cut isn't through the words)
    let (pw, ph) = (wide / across as f64, (h - 7.0) / down as f64);
    for b in 0..down {
        for a in 0..across {
            let (px, py) = (8.0 + pw * a as f64, y - 1.0 + ph * b as f64);
            let mid = (px + pw / 2.0, py + ph / 2.0);
            let q = f(a, b, mid);
            if q.a <= 0.0 {
                continue;
            }
            let (top, foot) = (if b == 0 { y } else { py }, if b + 1 == down { y + h } else { py + ph });
            g.with(|g| {
                g.alpha(q.a);
                g.shift(q.at.0, q.at.1);
                g.about(mid.0, mid.1, q.turn, q.size);
                g.part(i, ((px - x) / w, (top - y) / h, pw / w, (foot - top) / h));
            });
        }
    }
}
/// Notes one after another, each `step` ms; nought is a rest.
pub(super) fn tune(a: f64, notes: &[f64], loud: f64, step: f64, what: fn() -> Noise) -> Notes {
    notes.iter().enumerate().filter(|n| *n.1 > 0.0).map(|(i, n)| (a * 1000.0 + i as f64 * step, *n, *n, step * 0.85, loud, what())).collect()
}

// ------------------------------------------------------------------------------ the scene ---

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(500.0, 300.0, 1200.0, 600.0, 0.08, Hiss), (1300.0, 90.0, 50.0, 420.0, 0.24, Square), (2080.0, 500.0, 260.0, 140.0, 0.14, Square), (3750.0, 200.0, 1500.0, 1150.0, 0.14, Sine), (3750.0, 300.0, 1800.0, 1150.0, 0.1, Hiss), (BOOM * 1000.0, 1100.0, 60.0, 800.0, 0.24, Hiss)];
    for a in PICK {
        l.extend([(a * 1000.0 - 420.0, 880.0, 880.0, 35.0, 0.1, Square), (a * 1000.0, 1175.0, 1175.0, 60.0, 0.13, Square)]);
    }
    for i in 0..7 {
        let a = (HIT - 0.05 + i as f64 * 0.09) * 1000.0;
        l.extend([(a, 1500.0 - i as f64 * 110.0, 160.0, 170.0, 0.2, Hiss), (a, 150.0, 50.0, 140.0, 0.2, Sine)]);
    }
    l.extend(tune(2.9, &[440.0, 554.0, 659.0], 0.1, 150.0, || Sine));
    l.extend(tune(BOOM + 0.05, &[1047.0, 1319.0, 1568.0, 2093.0], 0.08, 60.0, || Sine));
    l.extend(tune(WIN + 0.05, &[523.0, 659.0, 784.0, 0.0, 659.0, 784.0, 1047.0], 0.14, 105.0, || Square));
    l
}
fn on(t: f64) -> f64 {
    keys(t, &[(0.45, 0.0), (1.15, 1.0), (OUT, 1.0), (OUT + 0.6, 0.0)])
}
/// How dark it gets while the spell is cast.
fn gloom(t: f64) -> f64 {
    keys(t, &[(CAST, 0.0), (CAST + 0.35, 1.0), (BOOM - 0.1, 1.0), (BOOM + 0.3, 0.0)])
}
/// The line of a question mark, without its dot.
fn curl() -> Vec<(f64, f64)> {
    let arc = (0..=40).map(|i| (172.0 + i as f64 / 40.0 * 236.0).to_radians().sin_cos()).map(|(s, c)| (c * 18.0, -23.0 + s * 17.0));
    let stem = (1..=14).map(|i| i as f64 / 14.0).map(|u| (mix(13.4, 0.0, ease(u)), mix(-9.6, 9.0, u)));
    arc.chain(stem).collect()
}
/// The monster: a fat question mark with feet, warts and a grumpy face. `hot`: just hit.
fn beast(hot: bool) -> std::rc::Rc<Pic> {
    pic(if hot { "t7 beast hot" } else { "t7 beast" }, 80, 100, (40.0, 56.0), |x| {
        let (t, line) = (tones(if hot { 0xFFD0B0 } else { 0xD9553A }), curl());
        for q in [-1.0, 1.0] {
            x.plate(q * 6.0, 30.0, &[(-6.0, 0.0), (5.0, 0.0), (6.0, 6.0), (-7.0, 6.0)], &tones(0x6A2A3A));
        }
        for j in -50..34 {
            for i in -32..33 {
                let (fi, fj) = (i as f64, j as f64);
                let (mut b, mut n, mut rad) = (99.0, (0.0, 0.0), 10.5);
                for (a, c) in &line {
                    let d = (fi - a).hypot(fj - c);
                    if d < b {
                        (b, n) = (d, (fi - a, fj - c));
                    }
                }
                let dot = fi.hypot(fj - 24.0);
                if dot < 9.5 {
                    (b, n, rad) = (dot, (fi, fj - 24.0), 9.5);
                } else if j > 13 {
                    continue;
                }
                if b > rad {
                    continue;
                }
                let v = (-n.0 * 0.55 - n.1 * 0.8) / rad + (bay(i, j) / 16.0 - 0.5) * 0.35;
                x.dot(fi, fj, if b > rad - 1.2 { t[0] } else if v > 0.72 { t[4] } else if v > 0.3 { t[3] } else if v > -0.32 { t[2] } else { t[1] });
            }
        }
        for (a, b) in [(-20.0, -26.0), (-17.0, -15.0), (19.0, -17.0), (13.0, -6.0), (2.0, 3.0), (4.0, 25.0)] {
            x.rect(a, b, 3.0, 2.0, t[1]);
            x.dot(a, b, t[4]);
        }
        for q in [-1.0, 1.0] {
            x.rect(q * 8.0 - 4.0, -43.0, 8.0, 7.0, 0x3A1218);
            x.rect(q * 8.0 - 3.0, -42.0, 6.0, 5.0, 0xFFE98A);
            x.rect(q * 8.0 + if q > 0.0 { 0.0 } else { 1.0 }, -41.0, 2.0, 4.0, 0x1A0A10);
            for i in 0..10 {
                x.rect(q * (2.0 + i as f64), -43.0 - i as f64 * 0.55, 1.0, 3.0, 0x3A1218);
            }
        }
        x.rect(-7.0, -33.0, 14.0, 1.0, 0x3A1218);
        for a in [-8.0, 6.0] {
            x.rect(a, -32.0, 2.0, 2.0, 0x3A1218);
        }
        for a in [-4.0, 3.0] {
            x.rect(a, -33.0, 2.0, 3.0, PURE);
        }
    })
}
/// A blue box of the menu.
fn menu_box(f: &mut Px, x: f64, y: f64, w: f64, h: f64) {
    f.rect(x, y, w, h, 0xF2F5FA);
    f.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 0x8A93C0);
    for j in 2..h as i32 - 2 {
        f.rect(x + 2.0, y + j as f64, w - 4.0, 1.0, blend(0x3A50C8, 0x141C5A, j as f64 / h));
    }
    for (a, b) in [(0.0, 0.0), (w - 1.0, 0.0), (0.0, h - 1.0), (w - 1.0, h - 1.0)] {
        f.clear(x + a, y + b, 1.0, 1.0);
    }
}
fn crystal(x: &mut Px, (px, y): (f64, f64), w: f64, h: f64, c: C, dim: f64) {
    let q = |s: f64| blend(c, 0x05040F, s * 0.5 + dim * 0.55);
    let shape = [(-w, -h * 0.72), (-w * 0.2, -h), (w * 0.9, -h * 0.78), (w * 0.75, 0.0), (-w * 0.8, 0.0)];
    x.plate_by(px, y, &shape, &[q(1.1), q(0.8), q(0.45), q(0.2), light(q(0.0), 0.5)], 0.8, 0.0);
    let mut j = 0.0;
    while j < h * 0.76 {
        x.dot(px - w * 0.15, y - 1.0 - j, light(q(0.0), 0.35));
        j += 1.0;
    }
}
/// A magic circle on the ground.
fn circle(x: &mut Px, (cx, cy): (f64, f64), rad: f64, ry: f64, c: C, t: f64) {
    x.ring_by(cx, cy, (rad, ry), c, 1.0);
    x.ring_by(cx, cy, (rad * 0.74, ry * 0.74), c, 1.0);
    for i in 0..10 {
        let (s, z) = (i as f64 / 10.0 * TAU + t * 0.8).sin_cos();
        x.disc(cx + z * rad * 0.87, cy + s * ry * 0.87, 1.4, c);
    }
    for i in 0..5 {
        let a = i as f64 / 5.0 * TAU - t * 0.5;
        let ((s, z), (s2, z2)) = (a.sin_cos(), (a + TAU * 2.0 / 5.0).sin_cos());
        x.line(cx + z * rad * 0.72, cy + s * ry * 0.72, cx + z2 * rad * 0.72, cy + s2 * ry * 0.72, c);
    }
}
fn star(f: &mut Px, x: f64, y: f64, s: i32, c: C) {
    let z = s as f64;
    for j in -s..=s {
        let u = (j + s) as f64 / (2.0 * z);
        let w = if u < 0.35 { u * z * 0.8 } else if u < 0.55 { z * (1.15 - (u - 0.35) * 1.6) } else { z * (0.62 + (u - 0.55) * 0.5) };
        let gap = if u > 0.78 { (u - 0.78) * z * 2.4 } else { 0.0 };
        f.rect(x - w, y + j as f64, (w - gap).max(1.0), 1.0, if j < 0 { light(c, 0.5) } else { c });
        f.rect(x + gap, y + j as f64, (w - gap).max(1.0), 1.0, c);
    }
}
fn shelf(t: f64, _: &Cx, x: &mut Px) {
    let on = on(t);
    if on <= 0.0 {
        return;
    }
    x.rect(0.0, 0.0, 160.0, 36.0, blend(blend(0x0B0820, NIGHT, gloom(t) * 0.72), 0xF7B78A, ease((t - WIN + 0.2) / 0.5) * 0.1));
    for i in 0..34 {
        x.dot(rnd(i as f64 + 300.0) * 160.0, rnd(i as f64 + 340.0) * 36.0, if i % 5 > 0 { 0x5E528E } else { 0xC9BEEC });
    }
    x.thin(on);
}

/// Night sky, moon, hills, crystals and the plain.
fn plain(b: &mut Px, t: f64) {
    let (dk, win) = (gloom(t), ease((t - WIN + 0.2) / 0.5));
    b.bands(160.0, 0.0, 124.0, &[0x0B0820, 0x120D30, 0x1B1343, 0x291A57, 0x3D2369, 0x572C75, 0x763A7C, 0x98507E, 0xBC6C7C, 0xDE8E78].map(|c| blend(blend(c, NIGHT, dk * 0.72), 0xF7B78A, win * 0.1)));
    for i in 0..70 {
        let n = i as f64;
        b.dot(rnd(n) * 160.0, rnd(n + 80.0) * 84.0, if i % 6 == 0 || (t * 2.0 + n * 2.0).sin() > 0.6 { PURE } else { 0x8E80C4 });
    }
    for j in -9..=9 {
        for i in -9..=9 {
            let (i, j) = (i as f64, j as f64);
            if i.hypot(j) < 9.2 && (i - 4.0).hypot(j + 3.0) > 8.0 {
                b.dot(84.0 + i, 60.0 + j, blend(if i.hypot(j) > 8.0 { 0xFFF6DC } else { 0xF1DDB0 }, NIGHT, dk * 0.5));
            }
        }
    }
    for i in 0..160 {
        let x = i as f64;
        let h = 8.0 * (x / 31.0 + 0.6).sin().abs() + 5.0 * (x / 12.0).sin().abs() + 7.0;
        b.rect(x, 124.0 - h, 1.0, h + 1.0, blend(0x33204F, NIGHT, dk * 0.6));
    }
    for (x, w, h, c) in [(8.0, 7.0, 52.0, 0x7FD4FF), (20.0, 5.0, 30.0, 0xC79BFF), (80.0, 6.0, 40.0, 0xFFD94A), (89.0, 4.0, 24.0, 0x7FD4FF), (150.0, 8.0, 58.0, 0x8AF0A0), (138.0, 5.0, 32.0, 0xFF9A7A)] {
        b.glow(x, 126.0 - h * 0.55, r(h * 0.42 + 2.0 * (t * 2.0 + x).sin()) as i32, c, 0.38 + 0.4 * dk);
        crystal(b, (x, 127.0), w, h, c, dk * 0.55);
    }
    b.bands(160.0, 124.0, 189.0, &[0x4A3370, 0x3F2C66, 0x35265B, 0x2B2050, 0x221945].map(|c| blend(c, NIGHT, dk * 0.6)));
    for i in 0..52 {
        let y = 126.0 + rnd(i as f64 + 30.0).powf(1.4) * 60.0;
        b.rect(rnd(i as f64) * 160.0, y, 4.0 + y * 0.04, 1.0, if i % 3 > 0 { 0x5C4486 } else { 0x6E5698 });
    }
    for (x, y) in [(8.0, 146.0), (70.0, 141.0), (92.0, 147.0), (152.0, 143.0)] {
        for i in 0..5 {
            let n = i as f64;
            b.line(x + n * 2.0 - 4.0, y, x + n * 2.0 - 5.0 + n * 0.6 + (t * 2.0 + n).sin() * 0.8, y - 4.0 - (i % 3) as f64 * 2.0, 0x6E9A78);
        }
    }
    faint(b, 0.45, |b| {
        b.oval(BEAST.0, 143.0, 24.0, 4.0, 0x060314);
        b.oval(HERO.0, 139.0, 25.0, 4.0, 0x060314);
    });
    if dk > 0.0 {
        faint(b, dk, |b| {
            circle(b, (BEAST.0, 140.0), 42.0, 8.0, 0xFFD94A, t * 3.0);
            circle(b, (HERO.0, 138.0), 30.0, 6.0, 0xC79BFF, -t * 3.0);
        });
    }
}
/// The monster stands there and grumbles, is hit, and bursts.
fn monster(f: &mut Px, t: f64) {
    let (there, big) = (ease((t - 1.1) / 0.6), t > HIT && t < BOOM);
    let x = BEAST.0 + if t > 2.1 { 5.0 * (-8.0 * (t - 2.1)).exp() * ((t - 2.1) * 40.0).sin() } else { 0.0 } + if big { 2.5 * (t * 48.0).sin() } else { 0.0 } - 3.0 * hill(t, 2.0, 2.3);
    let y = BEAST.1 + (t * 2.6).sin() * 1.5 - 5.0 * hill(t, 1.6, 1.9);
    if t >= BOOM || there <= 0.0 {
        return;
    }
    f.grow(&beast(big && (t * 18.0).sin() > 0.2), x, y, there, (0.0, -20.0), 58.0, 0xFFD0A0);
    if t > 1.7 && t < CAST {
        for i in 0..3 {
            let n = i as f64;
            let u = (t * 0.8 + n / 3.0) % 1.0;
            f.disc(x + 22.0 + u * 6.0, y - 46.0 - u * 12.0 - n * 2.0, 1.5 + 2.0 * u * (1.0 - u) * 4.0, 0x8E80C4);
        }
    }
    if big {
        // (cracks of light)
        let u = (t - HIT) / (BOOM - HIT);
        for i in 0..7 {
            let (a, mut p, mut j) = (i as f64 * 2.3, (x, y - 18.0), 0.0);
            while j < 7.0 * u + 1.0 {
                let (s, c) = (a + rnd(i as f64 * 9.0 + j) - 0.5).sin_cos();
                let q = (p.0 + c * 5.0, p.1 + s * 5.0);
                f.line(p.0, p.1, q.0, q.1, 0xFFF6D0);
                p = q;
                j += 1.0;
            }
        }
    }
}
/// The menu, which comes up out of the text box, and how much magic there is.
fn menu(f: &mut Px, t: f64) {
    let y = 143.0 + keys(t, &[(1.0, 50.0), (1.45, 0.0), (OUT - 0.1, 0.0), (OUT + 0.35, 50.0)]);
    menu_box(f, 3.0, y, 76.0, 45.0);
    menu_box(f, 81.0, y, 76.0, 45.0);
    if t < BOOM + 0.1 {
        let p = keys(t, &[(PICK[0] + 0.15, 0.0), (PICK[0] + 0.45, 1.0), (PICK[1] + 0.15, 1.0), (PICK[1] + 0.45, 2.0)]);
        for (i, w) in ["ASK", "THINK", "ANSWER"].into_iter().enumerate() {
            let c = if i == 2 && t > PICK[1] + 0.4 {
                if (t * 15.0).sin() > 0.0 { 0xFFD94A } else { 0xFFF1B8 }
            } else if t > PICK[i] && t < PICK[i] + 0.35 {
                0x7FD4FF
            } else {
                0xF2F5FA
            };
            f.words(w, 22.0 + w.len() as f64 * 4.0, y + 5.0 + i as f64 * 13.0, 2.0, c, None, flat);
        }
        // (the hand that points)
        let (x, y) = (7.0 + 1.2 * (t * 9.0).sin(), y + 7.0 + p * 13.0);
        for (a, b, w, h, c) in [(0.0, 0.0, 7.0, 5.0, PURE), (7.0, 0.0, 5.0, 2.0, PURE), (1.0, 5.0, 5.0, 1.0, 0xC9CFEA), (7.0, 2.0, 2.0, 2.0, 0xC9CFEA), (-2.0, 1.0, 2.0, 3.0, 0xE8503C)] {
            f.rect(x + a, y + b, w, h, c);
        }
    } else {
        f.words("YOU GOT", 41.0, y + 9.0, 2.0, 0xF2F5FA, None, flat);
        f.words("1 ANSWER", 41.0, y + 25.0, 2.0, 0xFFD94A, None, flat);
    }
    f.words("DESKBUDAI", 119.0, y + 7.0, 1.0, 0xF2F5FA, None, flat);
    let magic = keys(t, &[(1.4, 0.35), (2.85, 0.35), (CAST - 0.1, 1.0), (CAST + 0.4, 1.0), (HIT, 0.0), (WIN, 0.0), (WIN + 0.6, 1.0)]);
    for (i, (w, v, c)) in [("HP", 1.0, 0x5CE07A), ("MP", magic, 0x7FD4FF)].into_iter().enumerate() {
        let y = y + 19.0 + i as f64 * 12.0;
        f.words(w, 90.0, y, 1.0, 0xC9CFEA, None, flat);
        f.rect(97.0, y, 54.0, 5.0, 0x0B1034);
        f.rect(98.0, y + 1.0, 52.0 * v, 3.0, c);
        f.rect(98.0, y + 1.0, 52.0 * v, 1.0, light(c, 0.5));
    }
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let on = on(t);
    if on <= 0.0 {
        return;
    }
    plain(&mut l.b, t);
    let f = &mut l.m;
    monster(f, t);
    if t > 2.1 && t < 2.95 {
        f.words("12", BEAST.0 + 26.0, 58.0 - 9.0 * (((t - 2.1) * 2.2).min(1.0) * PI).sin().abs(), 3.0, PURE, Some(INK), flat);
    }
    f.burst(t, 2.1, (BEAST.0 + 14.0, 96.0), 12, 50.0, &[PURE, 0x94BEFF], 0.4, 20.0, 3.0);
    if t > 1.72 && t < 2.1 {
        let u = (t - 1.72) / 0.38;
        f.words("?", mix(HERO.0 - 20.0, BEAST.0 + 16.0, u), 98.0 - 18.0 * (PI * u).sin(), 2.0, 0x94BEFF, Some(INK), flat);
    }
    if t > 2.9 && t < CAST {
        for i in 0..(1 + ((t - 2.9) / 0.22) as i32).min(3) {
            let n = i as f64;
            f.disc(HERO.0 - 22.0 + n * 8.0, 62.0 - 3.0 * hill(t, 2.9 + n * 0.22, 3.2 + n * 0.22), 2.6, PURE);
        }
    }
    // it comes apart into stars, which stay up and fall softly
    if t > BOOM && t < OUT + 0.6 {
        for i in 0..34 {
            let (n, u) = (i as f64, t - BOOM);
            let ((s, c), v, q) = ((rnd(n) * TAU).sin_cos(), 30.0 + 66.0 * rnd(n + 40.0), 1.0 - (-u * 2.6).exp());
            let (x, y) = (BEAST.0 + c * v * q * 1.25 + 30.0 * q, BEAST.1 - 22.0 + s * v * q * 0.85 + 9.0 * u * u);
            if y < 150.0 {
                star(f, x, y, if i % 4 == 0 { 5 } else if i % 3 == 0 { 3 } else { 2 }, [0xFFE14A, 0xFF9A6A, 0xC79BFF, 0x7FD4FF][i % 4]);
            }
        }
    }
    menu(f, t);
    if t > HIT + 0.05 && t < WIN - 0.04 {
        l.f.words("9999", BEAST.0 + 5.0, 48.0 - 3.0 * hill(t, HIT + 0.05, HIT + 0.45), if t < HIT + 0.17 { 5.0 } else { 4.0 }, if (t * 16.0).sin() > 0.0 { 0xFFD94A } else { 0xFFF1B8 }, Some(INK), flat);
    }
    if t > WIN && t < OUT + 0.5 {
        l.f.words("VICTORY", 80.0, 48.0, 5.0, 0xFFF1B8, Some(0x2A1446), drop_in(t, WIN, 3.0));
    }
    if t > OUT {
        l.f.thin(on);
    }
    for x in [&mut l.b, &mut l.m] {
        x.clear(0.0, 189.0, 160.0, 26.0);
        x.thin(on);
    }
}
fn words(t: f64, _: &Cx, g: &mut G) {
    let (back, off) = (ease((t - OUT - 0.1) / 0.55), 1.0 - ease((t - 0.45) / 0.4));
    let solid = |i: usize| if i == 2 { if t < 0.45 { 1.0 } else { back } } else { off.max(back) };
    g.all_by(|i| (solid(i), 0.0, 0.0));
    if (0.45..1.75).contains(&t) && g.has(2) {
        unwind(t, off, g);
    }
}
/// The question's words come off the page bit by bit and wind themselves into a shape.
fn unwind(t: f64, off: f64, g: &mut G) {
    let (x, y, w, h) = g.place(2);
    // (what stays: the picture and the name)
    let (side, head) = ((44.0 / w).min(1.0), (20.0 / h).min(1.0));
    g.with(|g| {
        g.alpha(off);
        g.part(2, (0.0, 0.0, 1.0, head));
        g.part(2, (0.0, head, side, 1.0 - head));
    });
    let (line, room, deep) = (curl(), (g.reach(2) - x - w * side).clamp(30.0, w), h * (1.0 - head));
    let rows = (deep / 21.0).round().clamp(1.0, 3.0);
    let cols = (room / 9.0).round().clamp(6.0, 40.0 / rows.sqrt());
    let many = (rows * cols) as usize;
    for i in 0..many {
        let (col, row, n) = (i as f64 % cols, (i as f64 / cols).floor(), i as f64 * 22.0 / many as f64);
        let mid = (x + w * side + (col + 0.5) * room / cols, y + h * head + (row + 0.5) * deep / rows);
        let k = keys(t, &[(0.45 + n * 0.013, 0.0), (1.2 + n * 0.013, 1.0)]);
        let c = line[r(i as f64 / (many - 1) as f64 * (line.len() - 1) as f64) as usize];
        let to = ((BEAST.0 + c.0) * CP, (BEAST.1 + c.1) * CP);
        let up = (PI * k).sin();
        g.with(|g| {
            g.alpha(1.0 - ease((t - 1.4) / 0.3));
            g.shift(mix(mid.0, to.0, k) + 46.0 * up, mix(mid.1, to.1, k) - 40.0 * up);
            g.turn(k * TAU * (1.0 - k) * 1.2);
            g.scale(mix(1.0, 2.1, k), mix(1.0, 2.1, k));
            g.shift(-mid.0, -mid.1);
            g.part(2, (side + col * room / cols / w, head + row * (1.0 - head) / rows, room / cols / w, (1.0 - head) / rows));
        });
    }
}

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, k) = (EYES, keys(t, &[(0.55, 0.0), (1.3, 1.0), (OUT - 0.35, 1.0), (OUT + 0.55, 0.0)]));
    e.size = mix(1.0, 0.6, k);
    if t > CAST && t < HIT - 0.1 {
        e.open *= mix(1.0, 0.14, ease((t - CAST) / 0.2).min(1.0 - ease((t - HIT + 0.35) / 0.2)));
    }
    glance(&mut e, 0.0, 107.0, 0.7 * k * (1.0 - ease((t - WIN) / 0.3)));
    e.y -= 12.0 * keys(t, &[(CAST + 0.1, 0.0), (CAST + 0.7, 1.0), (BOOM, 1.0), (BOOM + 0.4, 0.0)]);
    e.x -= 16.0 * hill(t, 1.7, 2.15);
    e.blink(t, 1.55);
    e.blink(t, 3.15);
    e.joyful(t, WIN, OUT - 0.4, 5.0);
    let w = keys(t, &[(1.2, 0.0), (1.55, 1.0), (OUT - 0.45, 1.0), (OUT - 0.1, 0.0)]);
    let (x, y) = middle(&e);
    let mut a = Actor::at(cx.go(k, HERO.0 * CP, HERO.1 * CP, FULL, 0.0), e, Whose::Lead);
    if w > 0.0 {
        a.under = Some(Box::new(move |p| {
            p.alpha(w);
            p.stamp(&gear::robe(0x3E6CB0, 1.0), x, y + 8.0);
            gear::face(p, x, y, 33.0);
        }));
        a.over = Some(Box::new(move |p| {
            p.alpha(cl(w * 2.0));
            p.stamp(&gear::wizard(0x3E6CB0), x, y - r(16.0 * (1.0 - w)));
            staff(p, t, x - 25.0 - 6.0 * hill(t, 1.7, 2.2), y + 32.0 - 9.0 * keys(t, &[(CAST, 0.0), (CAST + 0.3, 1.0), (BOOM, 1.0), (BOOM + 0.3, 0.0)]));
        }));
    }
    a
}
/// The wizard's staff: light gathers round its stone while the spell is cast.
fn staff(p: &mut Px, t: f64, x: f64, y: f64) {
    let cast = t > CAST && t < BOOM;
    p.rect(x - 1.0, y - 34.0, 2.0, 38.0, 0x7A5A3C);
    p.rect(x - 1.0, y - 34.0, 1.0, 38.0, 0xB08A5E);
    p.ring(x, y - 38.0, 4.4, 0xB9A06A);
    if cast {
        p.glow(x, y - 38.0, 14, 0xFFD94A, 0.9);
    }
    gear::gem(p, x, y - 38.0, 4.0, if cast { 0xFFD94A } else { 0xC79BFF }, t);
    if cast {
        for i in 0..16 {
            let u = (t * 1.5 + i as f64 / 16.0) % 1.0;
            let (s, c) = (i as f64 * 2.4).sin_cos();
            p.rect(x + c * 24.0 * (1.0 - u), y - 38.0 + s * 22.0 * (1.0 - u), 2.0, 2.0, if i % 2 > 0 { 0xFFD94A } else { PURE });
        }
    }
}
/// The answer's words, in lines that fit beside the monster: each word, and where its middle is.
fn verse(g: &G) -> (Vec<(String, f64, f64)>, f64) {
    let text = g.cx.said.text.split_whitespace().collect::<Vec<_>>().join(" ");
    let (size, most) = [(23.0, 2), (18.0, 3), (15.0, 4)].into_iter().find(|(s, n)| g.lines(&text, *s, 246.0, 9).len() <= *n).unwrap_or((15.0, 4));
    let lines = g.lines(&text, size, 246.0, most);
    let (gap, mut l) = (7.0 * size / 23.0, vec![]);
    let top = if lines.len() > 2 { 142.0 } else { 152.0 };
    for (j, (line, _)) in lines.iter().enumerate() {
        let wide: Vec<(&str, f64)> = line.split_whitespace().map(|w| (w, g.wide(w, true, size))).collect();
        let mut x = 316.0 - (wide.iter().map(|w| w.1).sum::<f64>() + gap * (wide.len().max(1) - 1) as f64) / 2.0;
        for (w, q) in wide {
            l.push((w.to_string(), x + q / 2.0, top + j as f64 * size * 1.217));
            x += q + gap;
        }
    }
    (l, size)
}
/// The answer itself is the spell: it hangs in the air to be read, then goes in word by word.
fn spell(t: f64, _: &Cx, g: &mut G) {
    if !(CAST + 0.2..=BOOM).contains(&t) {
        return;
    }
    let (l, size) = verse(g);
    let last = (l.len().max(2) - 1) as f64;
    let (come, go) = (0.05f64.min(0.5 / last), 0.09f64.min(0.6 / last));
    for (i, (w, x0, y0)) in l.iter().enumerate() {
        let n = i as f64;
        let (a, u) = (ease((t - CAST - 0.2 - n * come) / 0.32), cl((t - (HIT - 0.3 + n * go)) / 0.3));
        if a <= 0.0 || u >= 1.0 {
            continue;
        }
        // (and a few of it behind)
        for j in (0..if u > 0.0 { 4 } else { 1 }).rev() {
            let v = (u - j as f64 * 0.07).max(0.0);
            let (q, up) = (v * v, (PI * v).sin());
            let x = mix(mix((HERO.0 - 25.0) * CP, *x0, a), BEAST.0 * CP, q);
            let y = mix(mix(190.0, *y0, a), (78.0 + (i % 3) as f64 * 12.0) * CP, q) - 10.0 * up;
            let s = mix(0.3, 1.0, a) * (1.0 + 0.35 * up);
            g.with(|g| {
                g.shift(x, y + 1.6 * (t * 5.0 + n).sin());
                g.scale(s, s);
                g.alpha(if j > 0 { 0.22 } else { 1.0 } * a);
                if j == 0 {
                    g.with(|g| {
                        g.alpha(0.13);
                        for b in 0..12 {
                            let ((s, c), far) = ((b as f64 / 6.0 * TAU).sin_cos(), if b < 6 { 2.0 } else { 4.5 });
                            g.text(w, c * far, s * far, true, size, 0xFFB03C, Al::Mid);
                        }
                    });
                }
                g.text(w, 0.0, 0.0, true, size, if j > 0 { 0xFFB03C } else { 0xFFF6D0 }, Al::Mid);
            });
        }
    }
}

/// First the sword, then the one who hands over the magic, then the archer; from the fourth on they lend their stars.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (a, c) = (1.0 + i as f64 * 0.1, CLOTHES[i]);
        let w = keys(t, &[(a, 0.0), (a + 0.35, 1.0), (OUT - 0.35 + i as f64 * 0.04, 1.0), (OUT + i as f64 * 0.04, 0.0)]);
        let k = if i < 3 { keys(t, &[(a, 0.0), (a + 0.75, 1.0), (OUT + [0.14, 0.34, -0.2][i], 1.0), (OUT + [0.9, 1.1, 0.6][i], 0.0)]) } else { 0.0 };
        let robed = move |c: C| move |p: &mut Px, x: f64, y: f64| {
            p.stamp(&gear::robe(c, 1.0), x, y + 8.0);
            gear::face(p, x, y, 32.0);
        };
        match i {
            0 => {
                let d = keys(t, &[(1.72, 0.0), (2.05, 1.0), (2.25, 1.0), (2.7, 0.0)]);
                place(q, cx, i, w, k, (82.0 - 17.0 * d, 117.0 - if d < 1.0 { 9.0 * (PI * d).sin() } else { 0.0 }), 0.5, 20.0);
                let swing = keys(t, &[(1.75, -0.6), (2.02, -1.5), (2.14, 1.1), (2.5, -0.6)]);
                wearing(q, w, robed(c), move |p, x, y, u| {
                    p.stamp(&gear::helmet(0xB9C2D4), x, y - u);
                    p.rect(x - 1.0, y - 27.0 - u, 3.0, 7.0, c);
                    sword(p, x - 19.0, y + 22.0, -PI / 2.0 - 0.5 - swing);
                });
            }
            1 => {
                place(q, cx, i, w, k, (148.0, 118.0), 0.46, 0.0);
                if t < 5.0 {
                    q.y -= 75.0 * (PI * k * k).sin();
                }
                if t > 2.75 && t < 3.6 {
                    q.e.open *= 0.2;
                }
                wearing(q, w, robed(0xE9E4F5), move |p, x, y, u| {
                    p.stamp(&gear::hood(0xE9E4F5), x, y - u);
                    p.rect(x - 2.0, y - 23.0 - u, 5.0, 1.0, c);
                    p.rect(x, y - 25.0 - u, 1.0, 5.0, c);
                });
            }
            2 => {
                place(q, cx, i, w, k, (75.0, 96.0), 0.42, 34.0);
                let draw = keys(t, &[(4.0, 0.0), (4.7, 1.0), (HIT - 0.1, 1.0), (HIT, 0.0)]);
                wearing(q, w, robed(c), move |p, x, y, u| {
                    p.stamp(&gear::hood(c), x, y - u);
                    bow(p, x, y, draw);
                });
            }
            _ => {
                sit(q, cx, i, w);
                q.y += 10.0 * w;
                if t > 4.35 && t < 4.9 {
                    q.e.open *= 0.2;
                }
                wearing(q, w, |p, x, y| gear::face(p, x, y, 32.0), move |p, x, y, u| p.with(|p| {
                    p.shift(x, y);
                    p.scale(0.86, 0.7);
                    p.stamp(&gear::wizard(c), 0.0, -u);
                }));
            }
        }
    }
    by_depth(l);
}
/// A sword with its hilt here, pointing that way.
fn sword(p: &mut Px, x: f64, y: f64, way: f64) {
    let (s, c) = way.sin_cos();
    for j in 0..30 {
        let (px, py) = (x + c * j as f64, y + s * j as f64);
        p.rect(px - 1.0, py, 3.0, 2.0, if j < 6 { 0x7A4A2A } else { 0xE6ECF8 });
        if j > 6 {
            p.rect(px - 1.0, py, 1.0, 2.0, PURE);
        }
    }
    p.line_by(x + c * 6.0 - 4.0, y + s * 6.0 - 1.0, x + c * 6.0 + 4.0, y + s * 6.0 + 1.0, GOLD, 2.0);
}
fn bow(p: &mut Px, x: f64, y: f64, draw: f64) {
    for i in 0..=44 {
        let (s, c) = (-1.1 + i as f64 * 0.05).sin_cos();
        p.rect(x - 10.0 - c * 18.0, y + 17.0 + s * 22.0, 2.0, 2.0, 0x8A5A34);
    }
    for end in [-3.0, 37.0] {
        p.line(x - 18.0, y + end, x - 18.0 + draw * 13.0, y + 17.0, 0xE8E2F0);
    }
    if draw > 0.05 {
        p.line_by(x - 34.0 + draw * 8.0, y + 17.0, x - 14.0 + draw * 9.0, y + 17.0, 0xFFD94A, 2.0);
    }
}
fn over_team(t: f64, cx: &Cx, g: &mut G) {
    let n = cx.others();
    tall(g, |f| {
        // the sword's cut
        if t > 2.02 && t < 2.3 {
            let u = (t - 2.02) / 0.28;
            for i in 0..26 {
                let v = i as f64 / 25.0;
                if v < u * 1.7 && v > u * 1.7 - 1.0 {
                    f.rect(64.0 - 14.0 * (v * 2.6).sin(), 92.0 + v * 36.0, 5.0 - 6.0 * (v - 0.5).abs(), 2.0, PURE);
                }
            }
        }
        // the magic that's handed over
        if n > 1 && t > 2.75 && t < 3.75 {
            for i in 0..18 {
                let u = (t - 2.75 - i as f64 * 0.03) / 0.45;
                if u > 0.0 && u < 1.0 {
                    f.spark(mix(148.0, 94.0, u), mix(108.0, 82.0, u) - 14.0 * (PI * u).sin() + 3.0 * (i as f64 * 2.0).sin(), if i % 3 > 0 { 1.0 } else { 2.0 }, if i % 2 > 0 { 0x7FD4FF } else { PURE });
                }
            }
        }
        // the arrow
        if n > 2 && t > HIT - 0.1 && t < HIT + 0.12 {
            let u = (t - HIT + 0.1) / 0.22;
            let (x, y) = (mix(66.0, 40.0, u), mix(102.0, 92.0, u));
            f.rect(x, y, 12.0, 1.0, 0xFFD94A);
            f.rect(x - 1.0, y - 1.0, 3.0, 3.0, PURE);
        }
        // the stars from the shelf
        for i in 3..n {
            for j in 0..5 {
                let u = (t - 4.5 - j as f64 * 0.09 - (i - 3) as f64 * 0.12) / 0.6;
                if u > 0.0 && u < 1.0 {
                    let (x, y) = (mix(cx.seats[i].x / CP, BEAST.0, u * u), mix(4.0, 84.0, u * u));
                    for z in [3.0, 2.0, 1.0] {
                        f.rect(x + z * 2.0, y - z * 2.4, 2.0, 2.0, blend(OWN[i], 0x0B0820, z * 0.22));
                    }
                    star(f, x, y, 4, OWN[i]);
                }
            }
        }
    });
}
