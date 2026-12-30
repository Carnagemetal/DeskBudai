//! Longship: five tales of a crew of eight, each with a helmet, a beard and a job of their own. Dragon Prow: an island turns out
//! to be a whale. The Forge: an axe is lifted into the storm. The Feast Hall: a band, a roast and a toast. Shield Wall: arrows
//! on locked shields, and three pushes. All Row: a sea serpent rises at every join, takes the rope and tows them home.

use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene};
use super::gear::{face, robe};
use super::kit::*;
use super::tale::{Tale, World, cells, show, spread};
use super::{EYES, Notes, Now, Pair, put, tune};
use std::rc::Rc;

type Spot = (f64, f64);

const INK: C = 0x1A1220;
const IRON: C = 0x8C95A8;
const SKIN: C = 0xD9A27C;
const WOOD: C = 0x8A5A34;
const DARK_WOOD: C = 0x3A2214;
const BRASS: C = 0xD9A441;
const CREAM: C = 0xF2E6C8;
const PALE_GOLD: C = 0xFFF1B8;
const FOAM: C = 0xEAF8FC;
const SPRAY: C = 0x9FD8E8;
/// Red-hot iron.
const HOT: Tones = [0x8A1E12, 0xE0481E, 0xFF8A2A, 0xFFC94A, 0xFFF6CC];

// ------------------------------------------------------------------------------- little sums ---

/// 0, 1, 2 and so on, for as long as it's less than `n`.
fn upto(n: f64) -> impl Iterator<Item = f64> {
    (0..n.ceil().max(0.0) as i32).map(f64::from)
}
/// Is this whole number one of every `n`?
fn each(i: f64, n: f64) -> bool {
    i % n == 0.0
}
fn either<T>(is: bool, a: T, b: T) -> T {
    if is { a } else { b }
}
/// How much all the blows so far still ring.
fn ringing(t: f64, l: &[f64], rate: f64) -> f64 {
    l.iter().map(|a| jolt(t, *a, 1.0, rate)).sum()
}
/// How many squares wide the top row is, if there are two.
fn top_wide(w: &World) -> f64 {
    w.cells.iter().filter(|c| c.1 == 0.0).count() as f64 * 80.0
}
/// Up in the top row of two.
fn upstairs(w: &World, i: usize) -> bool {
    w.two && !w.low(i)
}
/// Those along the foot, from the left.
fn below(w: &World) -> Vec<usize> {
    (0..w.n).filter(|i| !upstairs(w, *i)).collect()
}
/// The column where the story is, when these are the times of everyone's turns.
fn column(t: f32, many: usize, turn: impl Fn(usize) -> f64) -> f32 {
    let l: Vec<Spot> = cells(many).iter().enumerate().map(|(i, c)| (turn(i) - 0.3, c.0 as f64)).collect();
    if l.len() > 1 { keys(t as f64, &l) as f32 } else { 0.0 }
}
/// Something in someone's own window only: people upstairs mustn't hang into the room below.
fn in_cell(w: &World, i: usize, x: &mut Px, f: &mut Px, draw: impl FnOnce(&mut Px, &mut Px)) {
    let (a, b) = w.cells[i];
    x.with(|x| f.with(|f| {
        if w.two {
            x.only(a, b, 80.0, 80.0);
            f.only(a, b, 80.0, 80.0);
        }
        draw(x, f);
    }));
}
/// Only what's above the water.
fn above(x: &mut Px, w: f64, water: f64, draw: impl FnOnce(&mut Px)) {
    x.with(|x| {
        x.only(0.0, 0.0, w, water);
        draw(x);
    });
}
fn lay(x: &mut Px, p: &Pic, px: f64, y: f64, solid: f64) {
    if solid > 0.01 {
        x.with(|x| {
            x.alpha(solid.min(1.0));
            x.show(&p.px, px, y);
        });
    }
}
/// A long picture that goes by to the left, and round again.
fn passing(x: &mut Px, p: &Pic, by: f64, y: f64, solid: f64) {
    let long = p.px.w as f64;
    let from = -(by % long);
    for px in [from, from + long] {
        lay(x, p, px, y, solid);
    }
}
/// How much of one picture to draw when another as big goes over it, `over` solid: none, once that hides it.
fn under(over: f64) -> f64 {
    if over >= 1.0 { 0.0 } else { 1.0 }
}
/// A kept picture turned about a point of its own.
fn turned(x: &mut Px, p: &Pic, (px, y): Spot, own: Spot, by: f64) {
    x.with(|x| {
        x.shift(r(px), r(y));
        x.turn(by);
        x.show(&p.px, -own.0, -own.1);
    });
}

// --------------------------------------------------------------------------------- the crew ---

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hat {
    Horns,
    Nose,
    Wings,
    Fur,
    Comb,
    Antlers,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Beard {
    Plaits,
    Fork,
    Ring,
    Bushy,
}
#[derive(Clone, Copy)]
struct Mate {
    coat: C,
    helmet: C,
    hat: Hat,
    beard: C,
    style: Beard,
    fur: C,
}
const fn mate(coat: C, helmet: C, hat: Hat, beard: C, style: Beard, fur: C) -> Mate {
    Mate { coat, helmet, hat, beard, style, fur }
}
const CREW: [Mate; 8] = [
    mate(0x3F8F7A, 0x8A93A8, Hat::Horns, 0xC8682C, Beard::Plaits, 0x8A6B4C),
    mate(0x7A2E3A, 0x98A2B8, Hat::Nose, 0xE2B85A, Beard::Ring, 0xD8D0C4),
    mate(0xB5762A, 0x7A5A44, Hat::Fur, 0x5A3A2C, Beard::Bushy, 0x6A5040),
    mate(0x3A5CA5, 0x9AA4BC, Hat::Wings, 0xC9CEDC, Beard::Fork, 0x4E5668),
    mate(0x5E7A3A, 0xC09450, Hat::Comb, 0x34303E, Beard::Ring, 0x8A8478),
    mate(0x7A4E9A, 0x8E98AC, Hat::Antlers, 0xD8743A, Beard::Bushy, 0xC8B8A0),
    mate(0x2F7A92, 0xD8D4CC, Hat::Fur, 0xA89A8E, Beard::Plaits, 0x5A4A40),
    mate(0x9A3A4A, 0xC09450, Hat::Horns, 0xF0D890, Beard::Fork, 0x4A4450),
];
fn who(i: usize) -> &'static Mate {
    &CREW[i % CREW.len()]
}

/// A helmet. Its nought is the middle of the eyes under it, and so is a beard's.
fn helmet(c: C, hat: Hat) -> Rc<Pic> {
    pic(&format!("longship helmet {c} {hat:?}"), 80, 64, (40.0, 42.0), |x| {
        let (t, b) = (tones(c), tones(0xC79A4A));
        match hat {
            Hat::Horns => x.plates(0.0, 0.0, &[(14.0, -13.0), (21.0, -13.0), (26.0, -17.0), (29.0, -24.0), (29.0, -33.0), (33.0, -27.0), (34.0, -19.0), (30.0, -11.0), (23.0, -7.0), (16.0, -7.0)], &tones(0xE9DCC0)),
            Hat::Wings => for q in [-1.0, 1.0] {
                for i in upto(4.0) {
                    for k in upto(13.0 - i * 2.0) {
                        x.rect(q * (17.0 + k * 0.75) - either(q < 0.0, 1.0, 0.0), -9.0 - i * 3.0 - k * 0.9, 2.0, 2.0, if k % 4.0 == 3.0 { 0xB9C2D6 } else if i % 2.0 == 1.0 { 0xE6EAF4 } else { PURE });
                    }
                }
            },
            Hat::Antlers => x.plates(0.0, 0.0, &[(11.0, -15.0), (16.0, -18.0), (18.0, -26.0), (15.0, -32.0), (18.0, -33.0), (21.0, -27.0), (24.0, -33.0), (26.0, -31.0), (24.0, -24.0), (30.0, -26.0), (31.0, -24.0), (23.0, -18.0), (18.0, -12.0)], &tones(0xB88A58)),
            Hat::Comb => for i in upto(27.0) {
                let i = i - 13.0;
                x.rect(i, -26.0 + i * i * 0.045 - 8.0 + i.abs() * 0.18 - i % 2.0 + 2.0, 1.0, 11.0 - i.abs() * 0.18 + i % 2.0, either(each(i, 3.0), 0xE8705A, 0xC8443A));
            },
            Hat::Fur => {
                x.plate(0.0, 0.0, &[(-20.0, -7.0), (-20.0, -14.0), (-15.0, -21.0), (-5.0, -25.0), (6.0, -25.0), (15.0, -21.0), (20.0, -14.0), (20.0, -7.0)], &t);
                for i in upto(150.0) {
                    let (a, b) = (rnd(i) * 40.0 - 20.0, -24.0 + rnd(i + 200.0) * 17.0);
                    if x.get(a.floor(), b.floor()).is_some() {
                        x.rect(a, b, 1.0, 2.0, either(each(i, 2.0), t[1], t[3]));
                    }
                }
                for i in upto(41.0) {
                    x.rect(i - 20.0, -11.0, 1.0, 5.0 + r(rnd(i + 40.0) * 2.0), either((i - 20.0) % 3.0 != 0.0, 0xE8E0D2, 0xB9AE9C));
                }
                for q in [-18.0, 18.0] {
                    x.plate(q, 0.0, &[(-3.0, -6.0), (3.0, -6.0), (4.0, 8.0), (0.0, 11.0), (-3.0, 8.0)], &t);
                }
                return;
            }
            _ => {}
        }
        x.plate(0.0, 0.0, &[(-18.0, -6.0), (-18.0, -13.0), (-13.0, -20.0), (-5.0, -24.0), (0.0, -26.0), (5.0, -24.0), (13.0, -20.0), (18.0, -13.0), (18.0, -6.0)], &t);
        for (a, w, c) in [(-2.0, 4.0, b[2]), (-2.0, 1.0, b[4]), (1.0, 1.0, b[1])] {
            x.rect(a, -25.0, w, 18.0, c);
        }
        for (a, h, c) in [(-10.0, 5.0, b[2]), (-10.0, 1.0, b[4]), (-6.0, 1.0, b[0])] {
            x.rect(-19.0, a, 38.0, h, c);
        }
        for i in upto(7.0) {
            x.dot(-17.0 + i * 5.5, -8.0, b[0]);
        }
        if hat == Hat::Nose {
            x.plate(0.0, 0.0, &[(-2.0, -6.0), (3.0, -6.0), (3.0, 5.0), (0.0, 8.0), (-2.0, 5.0)], &b);
            x.rect(-3.0, -30.0, 6.0, 5.0, b[3]);
            x.rect(-1.0, -33.0, 2.0, 4.0, b[4]);
        }
        for q in [-18.0, 18.0] {
            x.plate(q, 0.0, &[(-3.0, -5.0), (2.0, -5.0), (2.0, 7.0), (-1.0, 10.0), (-3.0, 7.0)], &t);
        }
    })
}
fn beard(c: C, style: Beard) -> Rc<Pic> {
    pic(&format!("longship beard {c} {style:?}"), 60, 48, (30.0, 4.0), |x| {
        let t = tones_by(c, 0.8);
        let (wide, long) = if style == Beard::Bushy { (20.0, 21.0) } else { (17.0, 15.0) };
        for j in upto(long) {
            let w = if j < 4.0 { wide } else { wide * (1.0 - ((j - 3.0) / (long - 2.0)).powi(2)).max(0.0).sqrt() };
            let mut i = -r(w);
            while i <= w {
                if j >= 3.0 || i.abs() >= 13.0 - j * 3.0 {
                    let n = (i * 3.0 + j + 60.0 + r(rnd(i + 40.0) * 2.0)) % 5.0;
                    x.dot(i, 6.0 + j, if i.abs() >= w - 1.0 || j > long - 3.0 { t[0] } else if n == 0.0 { t[1] } else if n == 3.0 { t[3] } else { t[2] });
                }
                i += 1.0;
            }
        }
        for q in [-1.0, 1.0] {
            for i in upto(10.0) {
                x.rect(q * (i + 0.5) - either(q < 0.0, 1.0, 0.0) + 0.5, 8.0 - (i - 6.0).max(0.0) - either(i < 3.0, 1.0, 0.0), 1.0, 3.0, either(each(i, 3.0), t[2], t[3]));
            }
            if style == Beard::Fork {
                for j in upto(11.0) {
                    let (w, a) = (5.0 * (1.0 - j / 11.0), q * (6.0 + j * 0.5));
                    x.rect(a - w, 18.0 + j, 2.0 * w, 1.0, either(each(j, 3.0), t[1], t[2]));
                    x.dot(a - w, 18.0 + j, t[0]);
                }
            }
        }
    })
}
/// A plait hanging from the beard, with a ring round its end.
fn plait(f: &mut Px, x: f64, y: f64, c: C, sway: f64) {
    let t = tones_by(c, 0.8);
    for k in upto(3.0) {
        let a = x + sway * (k + 1.0) * 0.5;
        f.oval(a, y + k * 4.0, 3.2, 3.0, t[0]);
        f.oval(a - 0.5, y + k * 4.0 - 0.5, 2.2, 2.0, either(k == 1.0, t[2], t[3]));
    }
    let a = x + sway * 1.5;
    f.rect(a - 2.0, y + 9.0, 5.0, 2.0, 0xE0B04C);
    f.disc(a, y + 13.0, 1.8, t[2]);
}
/// Someone, with the middle of their eyes here. `mouth`: how far open, 0 to 1. `sway`: how far the plaits swing.
fn warrior(x: &mut Px, f: &mut Px, (cx, cy): Spot, m: &Mate, mouth: f64, sway: f64) {
    f.stamp(&robe(m.coat, 1.0), cx, cy + 13.0);
    face(x, cx, cy, 33.0);
    x.rect(cx - 16.0, cy + 10.0, 32.0, 6.0, 0x171326);
    let fur = pic(&format!("longship fur {}", m.fur), 56, 30, (28.0, 6.0), |x| {
        let t = tones_by(m.fur, 0.8);
        for i in upto(46.0) {
            let (h, q) = (5.0 + rnd(i * 3.0 + 46.0) * 4.0, (i / 46.0 - 0.5).abs() * 2.0);
            x.rect(i - 23.0, q * q * 5.0 - 1.0, 1.0, h + 2.0, t[0]);
            x.rect(i - 23.0, q * q * 5.0 - 1.0, 1.0, h, [t[3], t[2], t[1]][i as usize % 3]);
        }
    });
    f.stamp(&fur, cx, cy + 15.0);
    f.stamp(&beard(m.beard, m.style), cx, cy);
    match m.style {
        Beard::Plaits => for q in [-8.0, 8.0] {
            plait(f, cx + q, cy + 19.0, m.beard, sway);
        },
        Beard::Ring => plait(f, cx, cy + 22.0, m.beard, sway),
        _ => {}
    }
    let k = mouth;
    if k > 0.08 {
        let h = 0.6 + 3.4 * k;
        f.oval(cx, cy + 13.0, 3.5 + 2.5 * k, h, INK);
        if k > 0.3 {
            f.oval(cx, cy + 13.0, 2.5 + 2.5 * k, h - 1.0, 0x5A1520);
            f.rect(cx - 2.0 - 2.0 * k, cy + 14.0 - h, 4.0 + 4.0 * k, 1.0, PURE);
            if k > 0.6 {
                f.oval(cx, cy + 15.0, 3.0, 1.4, 0xE8707A);
            }
        }
    }
    f.stamp(&helmet(m.helmet, m.hat), cx, cy);
}
fn most(l: &[f64]) -> f64 {
    l.iter().copied().fold(0.0, f64::max)
}
fn limb(f: &mut Px, a: Spot, b: Spot, c: C, w: f64) {
    f.line_by(a.0, a.1, b.0, b.1, dark(c, 0.65), w + 2.0);
    f.line_by(a.0, a.1, b.0, b.1, c, w);
    f.line_by(a.0 - 1.0, a.1 - 1.0, b.0 - 1.0, b.1 - 1.0, light(c, 0.18), (w - 4.0).max(1.0));
}
fn fist(f: &mut Px, x: f64, y: f64, rad: f64) {
    f.disc(x, y, rad + 1.0, 0x3A2218);
    f.disc(x, y, rad, SKIN);
    f.disc(x - 1.0, y - 1.0, rad * 0.5, 0xF0C4A0);
    for i in upto(3.0) {
        f.rect(x - 2.0 + i * 2.0, y + 1.0, 1.0, 2.0, 0xA06A4C);
    }
}
/// An arm in two parts: a sleeve to the elbow, a bare forearm with a leather cuff, and a fist.
fn arm(f: &mut Px, shoulder: Spot, elbow: Spot, hand: Spot, c: C, rad: f64) {
    limb(f, elbow, hand, SKIN, 5.0);
    let at = |u: f64| (mix(elbow.0, hand.0, u), mix(elbow.1, hand.1, u));
    let (a, b, d) = (at(0.5), at(0.72), (at(0.62), at(0.65)));
    f.line_by(a.0, a.1, b.0, b.1, 0x5A3A24, 7.0);
    f.line_by(d.0.0, d.0.1, d.1.0, d.1.1, 0xE0B04C, 5.0);
    limb(f, shoulder, elbow, c, 8.0);
    f.disc(elbow.0, elbow.1, 4.0, dark(c, 0.2));
    fist(f, hand.0, hand.1, rad);
}
/// An arm on this side (`q` -1 or 1) that's up at `k` 1, with its hand `to` from the eyes, and waves by `wave`.
fn arm_up(f: &mut Px, (cx, cy): Spot, q: f64, m: &Mate, k: f64, wave: f64, to: Spot) {
    if k > 0.02 {
        arm(f, (cx + q * 15.0, cy + 24.0), (cx + q * (to.0 - 2.0), mix(cy + 36.0, cy + 15.0, k)), (cx + q * to.0 + wave, mix(cy + 42.0, cy + to.1, k)), m.coat, 3.4);
    }
}

// ------------------------------------------------------------------------ shields and things ---

/// A shield's two colours, and how they're painted: 0 quarters, 1 a swirl, 2 a ring, 3 a cross.
type Paint = (C, C, u8);
const SHIELDS_OF: [Paint; 8] = [(0xC23A3A, CREAM, 0), (0x2F6FA8, 0xF2C04C, 1), (0xD98A2A, 0x5A2A20, 3), (0x3E8A5E, CREAM, 2), (0x7A3E8A, 0xF2D27A, 0), (0xD8D4C8, 0xC23A3A, 1), (0x3A4A6A, 0x8FD0E0, 3), (0xE0B04C, 0x3E2A20, 2)];
fn shield(rad: f64, (a, b, kind): Paint, turn: f64) -> Rc<Pic> {
    let side = rad as i32 * 2 + 5;
    pic(&format!("longship shield {rad} {a} {b} {kind} {turn}"), side, side, (rad + 2.0, rad + 2.0), |x| {
        for j in upto(rad * 2.0 + 1.0).map(|j| j - rad) {
            for i in upto(rad * 2.0 + 1.0).map(|i| i - rad) {
                let d = i.hypot(j);
                if d > rad {
                    continue;
                }
                let an = ((j.atan2(i) + turn) / TAU + 2.0) % 1.0;
                let c = if d > rad - 1.0 {
                    INK
                } else if d > rad - 3.4 {
                    either(i + j < 0.0, 0xC9D0DE, 0x7E879C)
                } else {
                    let second = match kind {
                        0 => (an * 4.0).floor() % 2.0 == 1.0,
                        1 => ((an + d * 0.012) * 8.0).floor() % 2.0 == 1.0,
                        2 => d > rad * 0.5 && d <= rad * 0.62,
                        _ => i.abs() < rad * 0.16 || j.abs() < rad * 0.16,
                    };
                    let c = either(second, b, a);
                    if each(i + 40.0, 8.0) { dark(c, 0.3) } else if i + j > rad * 0.55 && each(i + j + 80.0, 2.0) { dark(c, 0.25) } else if i + j < -rad * 0.8 { light(c, 0.16) } else { c }
                };
                x.dot(i, j, c);
            }
        }
        x.disc(0.0, 0.0, rad * 0.25 + 1.0, INK);
        x.disc(0.0, 0.0, rad * 0.25, 0x8D96AA);
        x.disc(-1.0, -1.0, rad * 0.14, 0xE4E9F4);
        for i in upto(8.0) {
            let (s, c) = (i / 8.0 * TAU + 0.4).sin_cos();
            x.dot(c * (rad - 2.0), s * (rad - 2.0), 0x3A4052);
        }
    })
}
/// The carved dragon at the front of the ship.
fn dragon_prow() -> Rc<Pic> {
    pic("longship prow", 64, 104, (24.0, 16.0), |x| {
        let (t, gold) = (tones(0x9A6234), tones(BRASS));
        let path = |k: f64| (-(2.0 + 10.0 * (k * 2.6).sin()), 76.0 * k);
        for (more, c) in [(1.0, t[0]), (0.0, t[2])] {
            for i in upto(31.0) {
                let (a, b) = path(i / 30.0);
                x.disc(a, b, 4.0 + 3.5 * i / 30.0 + more, c);
            }
        }
        for i in upto(15.0) {
            let k = (i + 1.0) / 15.0;
            let (a, b) = path(k);
            x.rect(a + 1.0 + k * 2.0, b, 3.0 + k * 2.0, 1.0, t[3]);
            if each(i, 2.0) {
                x.rect(a - 7.0 - 3.5 * k, b - 1.0, 3.0, 3.0, BRASS);
                x.rect(a - 1.0, b, 2.0, 1.0, t[1]);
            }
        }
        x.plate(0.0, 0.0, &[(-7.0, -6.0), (-3.0, -11.0), (3.0, -10.0), (7.0, -7.0), (15.0, -6.0), (17.0, -3.0), (14.0, 0.0), (7.0, 1.0), (-1.0, 5.0), (-7.0, 3.0)], &t);
        x.plate(0.0, 0.0, &[(1.0, 3.0), (8.0, 3.0), (14.0, 4.0), (12.0, 7.0), (4.0, 7.0), (-1.0, 6.0)], &t);
        x.rect(7.0, 1.0, 7.0, 2.0, 0x5A1520);
        for i in upto(3.0) {
            x.rect(8.0 + i * 2.5, 1.0, 1.0, 2.0, PURE);
        }
        x.disc(3.0, -5.0, 2.0, 0xFFE08A);
        x.rect(3.4, -6.0, 1.0, 2.0, INK);
        x.dot(13.0, -5.0, INK);
        x.plate(0.0, 0.0, &[(-5.0, -8.0), (-10.0, -13.0), (-15.0, -13.0), (-12.0, -9.0), (-7.0, -4.0)], &gold);
    })
}
fn drinking_horn(f: &mut Px, x: f64, y: f64, raised: f64) {
    const LOW: [Spot; 5] = [(0.0, 0.0), (-1.0, 7.0), (3.0, 13.0), (10.0, 16.0), (17.0, 15.0)];
    const HIGH: [Spot; 5] = [(0.0, 0.0), (-3.0, 7.0), (-1.0, 14.0), (6.0, 19.0), (13.0, 20.0)];
    let at = |p: usize| (mix(LOW[p].0, HIGH[p].0, raised), mix(LOW[p].1, HIGH[p].1, raised));
    let t = tones(0xE6CFA0);
    for edge in [true, false] {
        for p in 0..4 {
            for j in upto(9.0).map(|j| j / 8.0) {
                let (q, a, b) = ((p as f64 + j) / 4.0, at(p), at(p + 1));
                let (px, py) = (x + mix(a.0, b.0, j), y + mix(a.1, b.1, j));
                if edge {
                    f.disc(px, py, 7.0 * (1.0 - q) + 1.6, t[0]);
                } else {
                    f.disc(px, py, 6.0 * (1.0 - q) + 1.0, if q > 0.75 { 0x5A4030 } else if q > 0.35 && q < 0.45 { BRASS } else { t[2] });
                    f.dot(px - 3.0 * (1.0 - q), py, t[4]);
                }
            }
        }
    }
    f.rect(x - 7.0, y - 3.0, 15.0, 3.0, BRASS);
    f.rect(x - 7.0, y - 3.0, 15.0, 1.0, 0xFFE9A0);
}
/// A lantern held up on the right. `lit`: how bright, 0 to 1; `low`: how far down it still is; `swing`: to the side.
#[allow(clippy::too_many_arguments)]
fn lantern(x: &mut Px, f: &mut Px, (cx, cy): Spot, m: &Mate, lit: f64, low: f64, swing: f64, c: f64) {
    let (px, y) = (cx + 25.0 + swing, cy - 20.0 + low);
    x.glow(px, y, r(4.0 + 18.0 * lit + (c * 9.0).sin()) as i32, 0xFFC96A, 0.95 * lit);
    limb(f, (cx + 15.0, cy + 23.0), (cx + 25.0, y + 16.0), m.coat, 6.0);
    f.rect(px - 5.0, y - 3.0, 11.0, 13.0, 0x3A2A1A);
    f.rect(px - 3.0, y - 1.0, 7.0, 9.0, blend(0x5A5048, 0xFFD36A, lit));
    f.rect(px - 1.0, y + 1.0 + either((c * 13.0).sin() > 0.0, 0.0, 1.0), 3.0, 6.0, blend(0x5A5048, 0xFFF6D0, lit));
    for h in [-5.0, 9.0] {
        f.rect(px - 6.0, y + h, 13.0, 2.0, BRASS);
    }
    fist(f, cx + 25.0, y + 13.0, 3.4);
}
/// A cook's pan held out on the right, `low` down till it comes up. What's in it is tossed when `toss` goes from 0 to 1.
fn pan(f: &mut Px, (cx, cy): Spot, m: &Mate, low: f64, toss: f64) {
    let (px, y) = (cx + 26.0, cy + 13.0 + low);
    let air = (PI * cl(toss)).sin();
    f.with(|f| {
        f.shift(r(px), r(y - 3.0 - 19.0 * air));
        f.turn(TAU * cl(toss));
        f.oval(0.0, 0.0, 6.5, 2.4, PURE);
        f.oval(0.5, -0.5, 2.6, 1.6, GOLD);
    });
    limb(f, (cx + 15.0, cy + 23.0), (cx + 13.0, y + 8.0), m.coat, 6.0);
    f.line_by(cx + 11.0, y + 7.0, px - 5.0, y + 2.0, DARK_WOOD, 3.0);
    f.oval(px, y + 1.0, 10.0, 3.4, 0x23262C);
    f.rect(px - 9.0, y - 1.0, 19.0, 1.0, 0x9AA4B8);
    fist(f, cx + 13.0, y + 6.0, 3.4);
}
/// A toss of the pan every 1.6 s from `a`.
fn tossing(t: f64, a: f64) -> f64 {
    if t < a { 0.0 } else { ((t - a) / 1.6 % 1.0) * 2.0 }
}

// ------------------------------------------------------------------------------- land and sea ---

#[allow(clippy::too_many_arguments)]
fn hills(x: &mut Px, w: f64, base: f64, high: f64, c: C, seed: f64, snow: Option<C>) {
    for px in upto(w) {
        let wave = |n: f64, long: f64| {
            let u = px / long + seed * n;
            mix(rnd(u.floor() + seed), rnd(u.floor() + 1.0 + seed), u - u.floor())
        };
        let y = high * (wave(1.0, 22.0) * 0.75 + wave(3.0, 7.0) * 0.25);
        x.rect(px, base - y, 1.0, y + 1.0, c);
        match snow.filter(|_| y > high * 0.45) {
            Some(s) => x.rect(px, base - y, 1.0, (y - high * 0.4) * 0.5 + rnd(px) * 2.0, s),
            None => x.dot(px, base - y, light(c, 0.25)),
        }
    }
}
/// The sea from `top` to `foot`, streaming by; `many` glints to a square across.
#[allow(clippy::too_many_arguments)]
fn sea(x: &mut Px, w: f64, top: f64, foot: f64, c: C, by: f64, seed: f64, many: f64) {
    let m = (foot - top) / 4.0;
    for i in upto(4.0) {
        x.rect(0.0, top + i * m, w, m + 1.0, dark(c, i * 0.11));
    }
    for i in upto(w * many) {
        let d = rnd(i + seed).powf(1.3);
        let y = top + d * (foot - top);
        let px = (rnd(i + 90.0 + seed) * (w + 20.0) - by * (0.35 + d)).rem_euclid(w + 20.0) - 12.0;
        x.rect(px, y, 2.0 + (y - top) * 0.18, 1.0, if each(i, 3.0) { dark(c, 0.25) } else { light(c, 0.28) });
    }
}
/// The water that runs along the ship's side.
fn water(f: &mut Px, w: &World, c: f64, fast: f64, a: C, b: C) {
    for i in upto(w.w * 0.5) {
        let px = (rnd(i) * (w.w + 20.0) - c * fast).rem_euclid(w.w + 20.0) - 12.0;
        f.rect(px, w.h - 3.0 + rnd(i + 9.0) * 3.0 + 0.8 * (c * 3.0 + i).sin(), 5.0 + rnd(i) * 6.0, 2.0, either(each(i, 3.0), b, a));
    }
}
fn cloud(x: &mut Px, px: f64, y: f64, w: f64, c: C, top: C) {
    x.rect(px, y, w, 4.0, c);
    x.rect(px + w * 0.18, y - 3.0, w * 0.55, 3.0, top);
}
/// White water round something that stands in it, `on` of it.
#[allow(clippy::too_many_arguments)]
fn foam(x: &mut Px, px: f64, y: f64, w: f64, c: f64, on: f64, seed: f64) {
    if on <= 0.05 {
        return;
    }
    for i in upto(w * 0.8) {
        let a = rnd(i + seed) * 2.0 - 1.0;
        let rad = (1.6 + 3.0 * rnd(i + seed + 7.0) * (1.0 - a.abs() * 0.5)) * on * (0.85 + 0.15 * (c * 7.0 + i).sin());
        x.disc(px + a * w * mix(0.7, 1.0, on), y + (1.0 - a.abs()) * -3.0 * rnd(i + seed + 3.0) + 1.0 + (c * 5.0 + i * 1.7).sin(), rad, either(each(i, 3.0), 0xBFE4EE, PURE));
    }
    for i in upto(w * 0.5) {
        let (a, u) = (rnd(i + seed + 40.0) * 2.0 - 1.0, (c * 1.3 + rnd(i + seed)) % 1.0);
        x.rect(px + a * w * 1.15, y - 3.0 - rnd(i + seed + 50.0) * w * 0.5 * (1.0 - a * a) * (u * PI).sin() * on, 2.0, 2.0, either(each(i, 2.0), SPRAY, FOAM));
    }
}
/// The ship's side, right across. Its rail is `by` lower than usual, and it rises at the prow and, with `stern`, at the back.
fn hull(f: &mut Px, w: &World, rail: f64, stern: bool) {
    if stern {
        for i in upto(26.0) {
            let u = i / 26.0;
            let (a, q) = (9.0 - 7.0 * (u * 2.2).sin(), mix(rail + 66.0, rail + 30.0, u));
            f.disc(a, q, 4.5 - u * 2.0, DARK_WOOD);
            f.disc(a, q, 3.5 - u * 2.0, 0x9A6234);
        }
        f.ring_by(7.0, rail + 27.0, (3.5, 3.5), 0x9A6234, 2.0);
    }
    for px in upto(w.w) {
        let y = rail + 64.0 - ((px - (w.w - 46.0)) / 46.0).max(0.0).powi(2) * 8.0 - if stern { ((34.0 - px) / 34.0).max(0.0).powi(2) * 7.0 } else { 0.0 };
        f.rect(px, y, 1.0, w.h - y + 2.0, 0x7A4C2A);
        f.dot(px, y, 0xE0AA6C);
        f.dot(px, y + 1.0, 0xA87040);
        for k in [5.0, 9.0, 13.0] {
            f.dot(px, y + k, 0x4A2C18);
        }
        if each(px, 23.0) {
            for k in [3.0, 7.0, 11.0] {
                f.dot(px, y + k, BRASS);
            }
        }
    }
}
/// One stroke every 1.5 s: how far back the blade is, how far it's lifted, and how hard the pull.
fn stroke(t: f64) -> [f64; 3] {
    let u = ((t - 0.94) / 1.5).rem_euclid(1.0);
    let (down, back) = (cl(u / 0.45), cl((u - 0.45) / 0.55));
    if u < 0.45 { [ease(down), 0.0, (PI * down).sin()] } else { [1.0 - ease(back), (PI * back).sin(), 0.0] }
}
/// Someone's oar, its blade near `px`. `hard`: how much it splashes; `shipped`: 1 is all the way in.
#[allow(clippy::too_many_arguments)]
fn oar(f: &mut Px, (cx, cy): Spot, px: f64, m: &Mate, high: f64, [back, lift, _]: [f64; 3], hard: f64, shipped: f64) {
    if shipped > 0.97 {
        return;
    }
    let (bx, by) = (px - mix(6.0, 24.0, back) - 2.0, high - 3.0 - 9.0 * lift + 16.0 * shipped);
    let (hx, hy) = (px + mix(-1.0, 12.0, back), cy + 19.0 + mix(3.0, -1.0, back) + 2.0 * lift + 14.0 * shipped);
    limb(f, (cx + 14.0, cy + 23.0), (hx + 3.0, hy), m.coat, 6.0);
    limb(f, (cx - 10.0, cy + 25.0), (hx - 4.0, hy + 2.0), m.coat, 6.0);
    f.line_by(hx + 3.0, hy - 2.0, bx, by, DARK_WOOD, 4.0);
    f.line_by(hx + 3.0, hy - 2.0, bx, by, 0xD8A066, 2.0);
    f.oval(bx, by, 5.0, 3.2, DARK_WOOD);
    f.oval(bx, by, 4.0, 2.2, 0xC88A50);
    fist(f, hx - 4.0, hy + 2.0, 3.0);
    fist(f, hx + 3.0, hy, 3.0);
    if lift < 0.1 && shipped == 0.0 {
        for k in upto(5.0 + hard * 5.0) {
            f.rect(bx - 7.0 + k * (3.0 - hard), by - 3.0 - rnd(k + px) * (4.0 + hard * 9.0) * (back * 3.0).sin().abs(), 2.0, 2.0, either(each(k, 2.0), 0xA8E0E4, PURE));
        }
    }
}
/// The splash as the blades go in.
fn oar_splash(f: &mut Px, t: f64, px: f64, high: f64, seed: f64) {
    let k = ((t - 0.94) / 1.5).floor();
    f.burst(t, 0.98 + k * 1.5, (px, high - 3.0), 12, 34.0, &[FOAM, 0x8FD0E0], 0.55, 90.0, seed + k);
}

// --------------------------------------------------------------------------- how a tale goes ---

/// Everyone's eyes from rest to these and back again, and how far that is.
fn from_rest(b: Pair, t: f64, end: f64) -> (Pair, f64) {
    let on = on(t, end);
    (Pair { x: on * b.x, y: on * b.y, open: mix(1.0, b.open, on), size: mix(1.0, b.size, on), ..EYES }, on)
}
const SMALL: Pair = Pair { size: 0.5, y: 46.0, ..EYES };

/// The closing word from `a`: whole if it fits a window, else shared by two; in the chat box in the middle at `mid`, `room` of
/// it wide. During an update the new version comes with it, down where there are no eyes and no hats.
#[allow(clippy::too_many_arguments)]
fn closing(f: &mut Px, w: &World, n: &Now, a: f64, s: &str, (c, edge): (C, C), (mid, room): Spot) {
    let (t, l) = (n.t, s.len() as f64);
    if t < a {
        return;
    }
    let mut version = |x: f64, y: f64, p: f64| f.words(n.new(), x, y, p, PURE, Some(edge), drop_in(t, a + 0.1, 4.0));
    if w.chat {
        let p = (w.w * room / (l * 4.0)).floor().min(5.0);
        version(w.w * mid, r(w.h * 0.06) + 5.0 * p + 5.0, (p - 1.0).clamp(2.0, 3.0));
        return f.words(s, w.w * mid, r(w.h * 0.06), p, c, Some(edge), drop_in(t, a, 5.0));
    }
    let whole = l * 8.0 - 2.0 <= 78.0;
    let first = if whole { [0, 0, 0, 1, 1, 0, 1, 1, 1][w.n.min(8)] } else { usize::from(w.n == 4 || w.n == 8) };
    let (x, y) = w.cells[first];
    version(x + if whole || w.n == 1 { 40.0 } else { 120.0 }, y + 67.0, 2.0);
    let mut say = |s: &str, x: f64, p: f64, a: f64| f.words(s, x + 40.0, y + 3.0, p, c, Some(edge), drop_in(t, a, 4.0));
    match s.split_once(' ').filter(|_| !whole && w.n > 1) {
        Some((one, two)) => {
            say(one, x, 2.0, a);
            say(two, x + 80.0, 2.0, a + 0.2);
        }
        None => say(s, x, either(whole, 2.0, 1.0), a),
    }
}
/// These notes, `up` twelfths of an octave higher.
fn higher(l: &[f64], up: f64) -> Vec<f64> {
    l.iter().map(|n| n * 2f64.powf(up / 12.0)).collect()
}

// ----------------------------------------------------------------------------- dragon prow ---

/// The whale. In one row it leaps in the gap between two windows; with two, the top row has landed on an island, and the island
/// wakes up; in the chat box it fills the sky.
mod prow {
    use super::*;
    const TAIL: f64 = 2.6;
    const SLAP: f64 = 3.5;
    const WAKE: f64 = 4.9;
    const UP: f64 = 6.7;
    const SPOUT: f64 = 7.55;
    const FALL: f64 = 9.0;
    const SPLASH: f64 = 9.4;
    const END: f64 = 11.4;
    const BACK: C = 0x3E5F96;
    /// when each quarter of the bar is full
    const Q: [f64; 4] = [2.5, 4.0, 5.45, 6.6];
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits before the tail comes up, after it has gone, as the iceberg goes by, and before the leap or the spout)
    pub const SCENE: Scene = Scene {
        name: "Dragon Prow", cells, few: 1, many: 8, best: 4, len: 12.1, win: 10.6,
        gates: |_| vec![(25, 2.4), (50, 3.92), (75, 5.36)], rest: 6.4, bar: (0.2, 7.0),
        label: "SAILING", lab: 0x8FD0FF, col: |_, _| 0x4FA8D8, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |t, n| column(t, n, |i| turn(i, n)), draw: |p, a| show(p, a, &TALE), sound,
    };
    fn turn(i: usize, n: usize) -> f64 {
        spread(i, n, 2.1, 6.0, 0.0)
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: Notes = vec![];
        for i in upto(8.0) {
            s.extend([(500.0 + i * 1450.0, 420.0, 240.0, 900.0, 0.06, Hiss), (1000.0 + i * 1500.0, 700.0, 250.0, 300.0, 0.1, Hiss)]);
        }
        s.extend(tune(0.9, &[220.0, 0.0, 294.0, 330.0, 0.0, 294.0, 247.0, 220.0], 0.07, 190.0, Sine));
        // (everyone calls out in turn)
        for i in 1..many {
            s.push((turn(i, many) * 1000.0, 260.0 + i as f64 * 22.0, 340.0 + i as f64 * 22.0, 150.0, 0.08, Sine));
        }
        s.extend([(TAIL * 1000.0, 90.0, 150.0, 500.0, 0.2, Sine), (SLAP * 1000.0, 800.0, 90.0, 480.0, 0.4, Hiss), (SLAP * 1000.0, 120.0, 45.0, 350.0, 0.3, Sine), (4100.0, 60.0, 75.0, 800.0, 0.24, Sine), (4600.0, 1600.0, 300.0, 260.0, 0.18, Hiss), (5900.0, 45.0, 75.0, 800.0, 0.32, Sine),
            (UP * 1000.0, 300.0, 1500.0, 500.0, 0.32, Hiss), (SPOUT * 1000.0, 1400.0, 2400.0, 600.0, 0.2, Hiss), (7900.0, 180.0, 330.0, 420.0, 0.22, Sine), (8350.0, 330.0, 150.0, 500.0, 0.22, Sine), (SPLASH * 1000.0, 1100.0, 60.0, 950.0, 0.44, Hiss), (SPLASH * 1000.0, 95.0, 36.0, 700.0, 0.36, Sine)]);
        s.extend(tune(9.95, &[440.0, 554.0, 659.0, 0.0, 587.0, 740.0, 880.0], 0.12, 105.0, Square));
        put(b, s);
    }
    #[derive(PartialEq, Clone, Copy)]
    enum Job {
        Ride,
        Look,
        Steer,
        Row,
    }
    fn job(w: &World, i: usize) -> Job {
        if upstairs(w, i) { Job::Ride } else if i == w.n - 1 { Job::Look } else if i == 0 || w.two && !w.low(i - 1) { Job::Steer } else { Job::Row }
    }
    /// How much lower the ship is, and the island (`c` is for the waves).
    fn ship(t: f64, c: f64) -> f64 {
        1.4 * (c * 2.1).sin() - 2.5 * bump(t, SLAP, SLAP + 0.9) - 3.0 * bump(t, UP, UP + 1.0) - 6.0 * bump(t, SPLASH, SPLASH + 1.0)
    }
    fn island(t: f64, c: f64) -> f64 {
        0.7 * (c * 1.9).sin() * ease((t - WAKE) / 0.6) + 0.5 * (c * 31.0).sin() * hill(t, 4.1, WAKE + 0.3) - 3.0 * bump(t, WAKE, WAKE + 1.0) - 9.0 * bump(t, FALL - 0.5, FALL + 0.45) + 7.0 * bump(t, SPLASH - 0.05, SPLASH + 0.8)
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, k, job, at, alone) = (n.t, i as f64, job(w, i), turn(i, w.n), w.n == 1);
        let (px, y) = match job {
            Job::Ride => ([4.0, -6.0, 6.0, -4.0][i % 4], 30.0),
            _ if alone => if w.chat { (44.0, 44.0) } else { (34.0, 42.0) },
            Job::Look => (-26.0, 42.0),
            Job::Steer => (14.0, 46.0),
            Job::Row => (0.0, 44.0),
        };
        let (mut e, on) = from_rest(Pair { x: px, y, ..SMALL }, t, END);
        if alone && !w.chat {
            e.x = on * keys(t, &[(2.2, -14.0), (2.9, -28.0), (4.2, -22.0), (5.0, 10.0), (5.9, -14.0), (6.3, -14.0), (UP + 0.2, 34.0)]);
        }
        if job == Job::Look && !alone {
            e.x += on * (18.0 * (1.0 - ease((t - 2.4) / 0.4)) + 5.0 * hill(t, at, at + 1.0));
        }
        let [back, _, pull] = stroke(t);
        e.x += on * 3.0 * (t * 1.05 + k * 1.3).sin();
        let by = if job == Job::Ride { island(t, t) * SQ } else { ship(t, t) * SQ + either(t < UP, 3.0 * pull, 0.0) };
        e.y += on * (by - 7.0 * bump(t, UP + 0.1, UP + 1.0));
        if job == Job::Row {
            e.x += on * either(t < UP, 1.0, 0.3) * mix(-7.0, 5.0, back);
            e.open *= 1.0 - 0.5 * on * bump(t, at - 0.1, at + 0.6);
        }
        e.size *= if job == Job::Ride { 1.0 + 0.14 * on * hill(t, 4.3, 6.0) } else { 1.0 + 0.13 * on * hill(t, UP - 0.1, FALL) };
        for a in [1.3 + k.min(5.0) * 0.17, SLAP + 0.03, 5.6 + k * 0.09, SPLASH + 0.05] {
            e.blink(t, a);
        }
        e.joyful(t, if job == Job::Ride { 6.5 } else { 7.7 } + k * 0.07, 8.8 + k * 0.03, 6.0);
        e.joyful(t, 10.1 + k * 0.06, END - 0.35, 5.0);
        e
    }
    fn whale(s: f64) -> Rc<Pic> {
        pic(&format!("longship whale {s}"), r(50.0 * s) as i32, r(74.0 * s) as i32, (r(26.0 * s), r(60.0 * s)), |x| {
            let (t, q) = (tones(BACK), |a: f64, b: f64| ((a - 22.0) * s, (b - 57.0) * s));
            let side = [(2.0, 68.0), (2.0, 40.0), (5.0, 26.0), (11.0, 17.0), (19.0, 13.0), (27.0, 15.0), (31.0, 21.0), (29.0, 30.0), (24.0, 42.0), (23.0, 68.0)].map(|p| q(p.0, p.1));
            x.plate(0.0, 0.0, &side, &t);
            for j in upto(43.0 * s) {
                let (a, b) = q(mix(30.0, 21.0, j / 41.0 / s), 24.0 + j / s);
                for i in upto((9.0 - j / s * 0.05) * s) {
                    x.dot(a - i, b, either(each((i / s).floor(), 3.0), 0x9FB2CC, 0xE6EEF6));
                }
            }
            let (a, b) = (q(30.0, 22.0), q(17.0, 27.0));
            x.line_by(a.0, a.1, b.0, b.1, 0x1E3358, (s * 0.8).max(1.0));
            let (a, b) = q(15.0, 22.0);
            x.disc(a, b, 2.2 * s, PURE);
            x.disc(a + 0.5 * s, b, 1.1 * s, INK);
            x.rect(a, b - s * 0.6, (s * 0.5).max(1.0), (s * 0.5).max(1.0), PURE);
            let (a, b) = q(20.0, 27.0);
            x.oval(a, b, 1.6 * s, s * 0.8, 0xE8909A);
            x.plate(0.0, 0.0, &[(7.0, 34.0), (-2.0, 28.0), (-4.0, 33.0), (2.0, 42.0), (9.0, 43.0)].map(|p| q(p.0, p.1)), &t);
        })
    }
    fn tail(s: f64) -> Rc<Pic> {
        pic(&format!("longship tail {s}"), r(44.0 * s) as i32, r(48.0 * s) as i32, (r(22.0 * s), r(44.0 * s)), |x| {
            let l = [(-4.0, 40.0), (-3.0, 16.0), (-9.0, 13.0), (-17.0, 5.0), (-18.0, 1.0), (-8.0, 3.0), (0.0, 9.0), (8.0, 3.0), (18.0, 1.0), (17.0, 5.0), (9.0, 13.0), (3.0, 16.0), (4.0, 40.0)].map(|(a, b): Spot| (a * s, (b - 40.0) * s));
            x.plate(0.0, 0.0, &l, &tones(BACK));
        })
    }
    /// What it blows out, `k` of it.
    fn spout(x: &mut Px, px: f64, y: f64, high: f64, c: f64, k: f64) {
        if k <= 0.03 {
            return;
        }
        for i in upto(high * 3.0) {
            let (u, a) = ((rnd(i) + c * 1.3) % 1.0, (rnd(i + 9.0) - 0.5) * 1.7);
            x.disc(px + a * u * high * 0.75 * k, y - high * k * (u * 2.3).sin() * (1.0 - a.abs() * 0.25), 0.8 + u * 1.3, either(each(i, 3.0), 0xBFE6F4, PURE));
        }
    }
    const DROPS: [C; 3] = [PURE, 0xD8F0F6, SPRAY];

    /// The island that the top row is on, and what it is.
    struct Isle {
        wide: f64,
        /// where its face is, and how far down it is
        face: f64,
        y: f64,
        /// how much of it is blue by now
        blue: f64,
    }
    impl Isle {
        fn back(&self, whale: bool) -> Rc<Pic> {
            let wide = self.wide;
            pic(&format!("longship isle {wide} {whale}"), wide as i32, 150, (0.0, 0.0), |x| {
                let t = tones(if whale { BACK } else { 0x5E7A5A });
                let top = |px: f64| 63.0 + ((px - wide / 2.0).abs() / (wide / 2.0)).powi(6) * 34.0;
                for px in upto(wide) {
                    let y = top(px);
                    for y2 in upto(140.0 - r(y)).map(|j| j + r(y)) {
                        let (d, z) = ((y2 - y) / (126.0 - y), bay(px as i32, y2 as i32) / 16.0);
                        let c = if y2 - y < 1.0 { t[0] } else if y2 - y < 2.5 { t[4] } else if d < 0.18 + z * 0.14 { t[3] } else if d < 0.62 { t[2] } else if whale { either(each((px / 4.0).floor(), 3.0), 0x9FB2CC, 0xDDE8F2) } else if z > 0.5 { t[1] } else { t[2] };
                        x.dot(px, y2, c);
                    }
                }
                if !whale {
                    for i in upto(wide * 0.8) {
                        let px = rnd(i) * wide;
                        x.rect(px, top(px) + rnd(i + 5.0) * rnd(i + 9.0) * 50.0, 3.0, 2.0, either(each(i, 3.0), 0x8A8478, 0x7FA468));
                    }
                }
            })
        }
        fn draw(&self, x: &mut Px, top: f64, foot: f64) {
            x.with(|x| {
                x.only(0.0, top, self.wide, foot - top);
                if self.blue < 1.0 {
                    lay(x, &self.back(false), 0.0, r(self.y), 1.0);
                }
                lay(x, &self.back(true), 0.0, r(self.y), self.blue);
            });
        }
        fn features(&self, x: &mut Px, t: f64, c: f64) {
            let (mid, y, awake) = (self.face, self.y, keys(t, &[(WAKE, 0.0), (WAKE + 0.35, 1.0)]));
            for q in [-1.0, 1.0] {
                let (px, look) = (mid + q * 9.0, 1.2 * (c * 1.3).sin());
                let open = awake * (1.0 - 0.95 * bump(t, 5.7, 5.95)) * (1.0 - 0.95 * bump(t, 8.2, 8.4));
                if open > 0.15 {
                    x.oval(px, 90.0 + y, 6.0, 6.0 * open, 0x1E3358);
                    x.oval(px, 90.0 + y, 5.2, 5.2 * open, PURE);
                    x.oval(px + look, 92.0 + y - 1.5 * hill(t, 6.0, 9.0), 2.8, 2.8 * open, INK);
                    x.rect(px - 1.0 + look, 89.0 + y, 2.0, 2.0, PURE);
                } else if self.blue > 0.02 {
                    x.rect(px - 6.0, 91.0 + y, 12.0, 2.0, 0x1E3358);
                }
                if awake > 0.5 {
                    x.oval(mid + q * 15.0, 101.0 + y, 3.2, 1.6, 0xE8909A);
                }
            }
            let smile = ease((t - 5.4) / 0.4);
            for i in upto(25.0).map(|i| i - 12.0).filter(|i| i.abs() <= 12.0 * smile.max(0.4 * self.blue)) {
                x.rect(mid + i, 106.0 + y - i * i / 36.0 * smile, 1.0, 2.0, 0x1E3358);
            }
        }
    }
    /// One row: the tail, the iceberg, the shadow under the water, and then the whale itself.
    fn leap(x: &mut Px, w: &World, t: f64, c: f64, (px, s): Spot, water: f64) {
        let wide = w.w;
        if t > 4.0 && t < 6.4 {
            let bx = mix(wide + 6.0, -50.0, (t - 4.0) / 2.2);
            let berg = pic("longship berg", 40, 80, (0.0, 0.0), |x| x.plate(0.0, 0.0, &[(2.0, 38.0), (5.0, 22.0), (11.0, 18.0), (14.0, 6.0), (20.0, 2.0), (26.0, 12.0), (32.0, 17.0), (37.0, 38.0)], &[0x4E86AE, 0x7FB4D2, 0xB8DCEA, 0xDDF0F6, PURE]));
            x.stamp(&berg, bx, water - 37.0 + (c * 3.0).sin());
            for i in upto(9.0) {
                x.rect(bx + i * 4.4, water + (c * 6.0 + i).sin(), 4.0, 2.0, FOAM);
            }
        }
        if t > TAIL && t < SLAP + 0.4 {
            let (k, q, p) = (ease((t - TAIL) / 0.5), cl((t - SLAP + 0.12) / 0.2), tail(s));
            above(x, wide, water, |x| turned(x, &p, (px, water + 44.0 * s * (1.0 - k) + 44.0 * s * q * q), p.at, -0.12 + 0.16 * (c * 4.2).sin()));
            foam(x, px, water, 12.0 * s.powf(0.6), c, k, 3.0);
        }
        x.burst(t, SLAP, (px, water - 2.0), 50, 40.0 * s.powf(0.7), &DROPS, 1.0, 60.0, 40.0);
        if t > 5.6 && t < UP + 0.3 {
            let k = (t - 5.6) / 1.1;
            x.oval(mix(px + wide * 0.4, px, ease(k)), water + 6.0, 18.0 * s.powf(0.7) * (k * 3.0).min(1.0), 4.0, blend(0x5A6C9C, 0x0E2A48, 0.75));
            for i in upto(8.0) {
                x.ring_by(px + (rnd(i) - 0.5) * 30.0 * s, water - 1.0 - (c * 1.4 + rnd(i + 4.0)) % 1.0 * 4.0, (1.5, 1.2), 0xD8F0F6, 1.0);
            }
        }
        if t > UP && t < SPLASH + 0.1 {
            let (up, down, p) = (keys(t, &[(UP, 0.0), (UP + 0.55, 1.06), (UP + 0.85, 1.0)]), cl((t - FALL) / 0.42), whale(s));
            let y = water + (1.0 - up) * 64.0 * s + 66.0 * s * down * down + 1.5 * (c * 2.4).sin() * up;
            above(x, wide, water, |x| {
                turned(x, &p, (px - 5.0 * down * s, y), p.at, -0.13 * down - 0.03 * up + 0.05 * (c * 2.2).sin());
                spout(x, px - 2.0 * s, y - 43.0 * s, if s > 1.0 { 6.5 * s } else { 9.0 }, c, keys(t, &[(SPOUT, 0.0), (SPOUT + 0.25, 1.1), (8.7, 1.0), (FALL, 0.0)]));
                if t > 8.3 && t < 8.45 {
                    x.disc(px - 7.0 * s, y - 35.0 * s, 2.8 * s, BACK);
                }
            });
        }
        foam(x, px, water - 1.0, 20.0 * s.min(2.6), c, keys(t, &[(UP - 0.2, 0.0), (UP + 0.2, 1.3), (UP + 0.8, 1.0), (SPLASH, 1.0), (SPLASH + 1.1, 0.0)]), 4.0);
        x.burst(t, UP + 0.05, (px, water - 3.0), 44, 44.0 * s.powf(0.7), &[FOAM, SPRAY, PURE], 1.0, 60.0, 71.0);
    }
    /// The great splash, a third of it in front of everyone.
    fn splash(p: &mut Px, w: &World, t: f64, px: f64, front: bool) {
        let u = (t - SPLASH) / 0.95;
        if !(0.0..=1.0).contains(&u) {
            return;
        }
        let high = (PI * u.powf(0.6)).sin();
        for i in upto(w.w / 4.0 + 1.0).filter(|i| each(*i, 3.0) == front) {
            let a = i * 4.0 - 2.0;
            let h = high * (20.0 + (30.0 + either(w.chat, 22.0, 0.0)) * (-(a - px).abs() / 60.0).exp()) * (0.7 + 0.5 * rnd(i));
            let side = if a == px { 0.0 } else { (a - px).signum() };
            for k in upto(4.0) {
                p.disc(a + (rnd(i * 7.0 + k) - 0.5) * 9.0 + u * 8.0 * side, w.h - 1.0 - h * (k + rnd(i * 3.0 + k)) / 3.6, (5.0 - k * 1.1) * (0.6 + 0.6 * rnd(i + k * 9.0)), either(each(i * 2.0 + k, 3.0), 0xA8DCEC, FOAM));
            }
        }
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, many, wide, high, foot) = (n.t, n.c, w.n, w.w, w.h, w.cells[w.n - 1].1);
        let (far, by, day, now) = (foot + 46.0, ship(t, c), ease((t - 3.6) / 2.2), stroke(t));
        let isle = w.two.then(|| Isle { wide: top_wide(w), face: if many == 8 { 160.0 } else { 80.0 }, y: island(t, c), blue: ease((t - 4.2) / 1.3) });
        let (px, s) = match &isle {
            Some(i) => (i.face, 1.0),
            None if w.chat => if many == 1 { (44.0, 2.0) } else { (wide / 2.0, 3.5 * (wide / 240.0).max(1.0).sqrt()) },
            None => (if many == 1 { 19.0 } else { (many / 2) as f64 * 80.0 - 1.0 }, 1.0),
        };
        // ---- the morning
        let sky: Vec<C> = [(0x5B6FA0, 0x2F6FA8), (0x8088B0, 0x4F93C0), (0xB59AB4, 0x7DB6D2), (0xE8B49C, 0xB4D8DC), (0xFFD9A0, 0xF2E6C4)].iter().map(|q| blend(q.0, q.1, day)).collect();
        x.bands(wide, 0.0, far, &sky);
        let sun = (wide * either(w.two, 0.8, 0.62), far - 14.0 - 6.0 * day);
        x.glow(sun.0, sun.1, 22, 0xFFF1C0, 0.9);
        x.disc(sun.0, sun.1, 7.0, 0xFFF6D8);
        for i in upto((wide * high / 9000.0).ceil() + 1.0) {
            cloud(x, (rnd(i + 2.0) * wide - c * 2.4).rem_euclid(wide + 40.0) - 28.0, 6.0 + rnd(i + 30.0) * (far - 46.0), 16.0 + rnd(i) * 20.0, blend(0xE0C0C4, 0xEAF4F8, day), PURE);
        }
        let land = |day: bool| pic(&format!("longship fjord {wide} {day}"), wide as i32 + 60, 80, (0.0, 0.0), |x| {
            hills(x, wide + 60.0, 46.0, 22.0, if day { 0x7FA6BE } else { 0x9A86A8 }, 3.0, Some(0xF4F0F4));
            for px in upto(wide + 60.0) {
                let u = px / 24.0;
                let h = 4.0 + 25.0 * mix(rnd(u.floor() + 3.0), rnd(u.floor() + 4.0), ease(u - u.floor())).powf(1.3);
                x.rect(px, 46.0 - h, 1.0, h, if day { 0x3E6A6A } else { 0x54507A });
                x.rect(px, 46.0 - h, 1.0, 2.0, if day { 0x6FA08A } else { 0x8A7CA0 });
            }
        });
        passing(x, &land(false), c * 4.5, far - 46.0, under(day));
        passing(x, &land(true), c * 4.5, far - 46.0, day);
        let deep = blend(0x5A6C9C, 0x2E7A9A, day);
        sea(x, wide, far, high, deep, 9.0 + c * 28.0, 7.0, 0.9);
        // ---- the whale
        match &isle {
            Some(i) => {
                spout(x, i.face, 58.0 + i.y, 40.0, c, keys(t, &[(6.4, 0.0), (6.7, 1.15), (7.0, 1.0), (8.7, 1.0), (9.1, 0.0)]));
                i.draw(x, 0.0, far + 5.0);
                i.features(x, t, c);
                if i.wide < wide {
                    let g = ease((t - 5.2) / 0.6);
                    above(x, wide, far + 4.0, |x| turned(x, &tail(1.0), (wide - 34.0, far + 4.0 + 46.0 * (1.0 - g) - 2.0 * (c * 2.0).sin()), (22.0, 44.0), -0.12 + 0.14 * (c * 2.6).sin()));
                    foam(x, wide - 34.0, far + 3.0, 15.0, c, g, 5.0);
                }
                foam(x, i.wide / 2.0, far + 3.0, i.wide * 0.5, c, 0.6 + 0.4 * i.blue, 2.0);
            }
            None => leap(x, w, t, c, (px, s), far + 11.0),
        }
        splash(x, w, t, px, false);
        x.stamp(&dragon_prow(), wide - 12.0, foot + 24.0 + by * 1.2);
        // ---- the crew
        let cheer = |i: usize, a: f64| {
            let k = i as f64;
            keys(t, &[(a + k * 0.08, 0.0), (a + 0.35 + k * 0.08, 1.0), (8.9, 1.0), (9.3, 0.55), (9.7, 0.55), (10.1 + k * 0.05, 1.0), (END - 0.1, 1.0), (END + 0.3, 0.7)])
        };
        for (i, at) in mid.iter().enumerate() {
            let (job, a) = (job(w, i), turn(i, many));
            let shout = if job == Job::Ride { most(&[0.9 * hill(t, a, a + 0.9), hill(t, 4.6, 9.0)]) } else { most(&[0.7 * hill(t, a, a + 0.8), hill(t, UP + 0.1, 9.1) * if job == Job::Look { 1.0 } else { 0.7 }]) };
            let mouth = most(&[shout, 0.6 * bump(t, SLAP - 0.2, SLAP + 0.7), 0.8 * bump(t, SPLASH - 0.1, SPLASH + 0.7), keys(t, &[(10.0, 0.0), (10.3, 1.0), (END, 1.0), (END + 0.3, 0.0)])]);
            in_cell(w, i, x, f, |x, f| warrior(x, f, *at, who(i), mouth, 1.4 * (c * 2.1 + i as f64).sin() - 2.0 * bump(t, SPLASH, SPLASH + 1.0)));
        }
        if let Some(isle) = &isle {
            // a little tree stood on the island, until the spout
            let (u, tree) = (t - 6.42, pic("longship tree", 24, 28, (0.0, 0.0), |x| {
                x.rect(11.0, 18.0, 3.0, 8.0, 0x6A4630);
                for k in upto(3.0) {
                    x.plate(12.0, 16.0 - k * 5.0, &[(-9.0 + k * 2.0, 3.0), (0.0, -7.0), (9.0 - k * 2.0, 3.0)], &tones(0x3E7A4E));
                }
            }));
            if u < 0.0 {
                turned(f, &tree, (isle.face, 63.0 + isle.y), (12.0, 26.0), 0.05 * (c * 2.5).sin() + 0.1 * (c * 30.0).sin() * hill(t, 4.1, 5.1));
            } else if u < 1.1 {
                turned(f, &tree, (isle.face + 6.0 * u, 55.0 - 120.0 * u + 36.0 * u * u), (12.0, 14.0), u * 9.0);
            }
            // (the two next to its face have reins)
            let (reins, first) = (ease((t - 5.6) / 0.4), (isle.face / 80.0) as usize - 1);
            for (i, at) in mid.iter().enumerate().filter(|(i, _)| upstairs(w, *i)) {
                let ((cx, cy), m, a) = (*at, who(i), turn(i, many));
                in_cell(w, i, x, f, |_, f| {
                    let (k, rein) = (hill(t, a - 0.2, a + 1.2).max(cheer(i, 6.2)), (first..first + 2).contains(&i));
                    // (the hand that waves isn't the one with the rein)
                    arm_up(f, *at, either(if rein { i > first } else { i % 2 == 1 }, 1.0, -1.0), m, k, 2.5 * (c * 9.0 + i as f64).sin() * k, (25.0, -2.0));
                    if reins > 0.02 && rein {
                        let q = either(i == first, 1.0, -1.0);
                        arm(f, (cx + q * 15.0, cy + 22.0), (cx + q * 22.0, cy + 26.0), (cx + q * 18.0, cy + 31.0), m.coat, 3.4);
                        f.line(cx + q * 18.0, cy + 31.0, mix(cx + q * 18.0, isle.face + either(i == first, -1.0, 1.0), reins), 60.0 + isle.y + 1.5 * (c * 6.0).sin(), 0xF2E0A0);
                    }
                });
            }
            isle.draw(f, 0.0, 80.0);
        }
        let low = below(w);
        let (left, a) = (w.cells[low[0]].0, turn(low[0], many));
        let helm = 2.5 * (c * 1.3).sin() + either(many > 1, 7.0 * hill(t, a - 0.1, a + 1.1), 0.0) - 5.0 * bump(t, SPLASH, SPLASH + 1.0);
        if many > 1 {
            // the steering oar
            f.line_by(left + 20.0 + helm, foot + 44.0 + by, left + 2.0 - helm * 0.5, high, DARK_WOOD, 6.0);
            f.line_by(left + 20.0 + helm, foot + 44.0 + by, left + 2.0 - helm * 0.5, high, 0xA87040, 4.0);
        }
        hull(f, w, foot + by, many > 1);
        for i in low {
            let ((cx, cy), m, a, left) = (mid[i], who(i), turn(i, many), w.cells[i].0);
            match job(w, i) {
                Job::Look => {
                    let (point, right, ch) = (hill(t, a - 0.2, a + 1.0), many == 1 && !w.chat, cheer(i, UP + 0.9));
                    arm_up(f, (cx, cy), either(right, 1.0, -1.0), m, most(&[0.32 + 0.1 * (c * 2.0).sin(), ch, 0.75 * point]), 2.6 * (c * 9.0).sin() * ch, either(right, (22.0, 2.0), (24.0, -4.0)));
                }
                Job::Steer => {
                    f.line_by(left + 20.0 + helm, foot + 48.0 + by, left + 27.0 + helm * 0.6, foot + 66.0 + by, 0xA87040, 3.0);
                    arm(f, (cx - 14.0, cy + 22.0), (cx - 20.0, cy + 24.0), (left + 21.0 + helm, foot + 53.0 + by), m.coat, 3.0);
                }
                _ => {
                    let rest = ease((t - UP + 0.4) / 0.4);
                    let still = if t < UP { now[0] } else { 0.55 + 0.08 * (c * 2.0).sin() };
                    oar(f, (cx, cy), left + 48.0, m, high, [mix(now[0], still, rest), now[1] * (1.0 - rest), 0.0], hill(t, a - 0.2, a + 0.9), 0.0);
                    if t < UP {
                        oar_splash(f, t, left + 42.0, high, (i - below(w)[0]) as f64 * 7.0);
                    }
                }
            }
        }
        f.burst(t, SLAP + 0.05, (either(w.two, wide - 20.0, px), foot + 50.0), 34, 46.0, &DROPS, 0.9, 80.0, 12.0);
        for k in upto(5.0) {
            f.burst(t, 1.05 + k * 1.5, (wide - 6.0, foot + 66.0), 16, 40.0, &DROPS, 0.7, 80.0, 23.0 + k);
        }
        splash(f, w, t, px, true);
        f.burst(t, SPLASH, (px, foot + 56.0), 90, 80.0, &[PURE, FOAM, SPRAY], 1.25, 95.0, 60.0);
        for i in upto(wide / 6.0) {
            let u = t - SPLASH - 0.2 - rnd(i) * 0.3;
            if u > 0.0 && u < 1.8 {
                f.rect(rnd(i + 30.0) * wide, rnd(i + 3.0) * (foot + 40.0) + u * (4.0 + 16.0 * rnd(i + 8.0)), 1.0, 2.0 + rnd(i) * 2.0, FOAM);
            }
        }
        water(f, w, c, 34.0, deep, 0x8FD0E0);
        for i in upto(wide / 9.0) {
            let u = (c * 0.9 + rnd(i + 30.0)) % 1.0;
            f.rect(rnd(i + 3.0) * wide - u * 8.0, foot + 60.0 - (u * PI).sin() * (12.0 + 40.0 * rnd(i + 7.0)), 1.0, 2.0, FOAM);
        }
        closing(f, w, n, 10.25, "WHALE HELLO", (0xFFF1C0, 0x1E3F60), (0.5, 0.92));
    }
}
pub use prow::{SCENE as PROW, TALE as PROW_TALE};

// ------------------------------------------------------------------------------- the forge ---

/// One forges the axe and lifts it into the storm. The rest work the bellows, anvil, water, grindstone and roof; the seventh
/// cooks, and the eighth has the lantern.
mod forge {
    use super::*;
    use std::array::from_fn;
    const GUST: f64 = 6.7;
    const HIT: f64 = 8.5;
    const END: f64 = 11.4;
    /// the blows on the axe, and those on the other anvil
    const Q: [f64; 4] = [1.9, 3.2, 4.5, 5.8];
    const Q2: [f64; 6] = [2.55, 3.85, 5.15, 6.45, 7.1, 7.75];
    const COLD: Tones = [0x1E4A7A, 0x3E8AC8, 0x8FD0FF, 0xCDEBFF, PURE];
    const SPARKS: [C; 3] = [0xFFF6CC, 0xFFC94A, 0xFF8A2A];
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits before each next blow, and as the last one has cooled, before the wind takes the roof)
    pub const SCENE: Scene = Scene {
        name: "The Forge", cells, few: 1, many: 8, best: 4, len: 12.1, win: 10.45,
        gates: |_| vec![(25, 2.45), (50, 3.72), (75, 5.03)], rest: 6.3, bar: (0.2, 7.0),
        label: "FORGING", lab: 0xFFC94A, col: |t, _| if t as f64 > HIT { 0x8FD0FF } else { 0xFF8A2A }, num: WHITE,
        script: |t, _| quarters(t as f64, &[2.5, 3.8, 5.1, 6.45]) as f32,
        // (it's the one with the axe that it's all about)
        view: |t, n| mix(column(t, n, |i| turn(i, n)) as f64, cells(n)[axe_man(n)].0 as f64, ease((t as f64 - 6.6) / 0.8)) as f32,
        draw: |p, a| show(p, a, &TALE), sound,
    };
    #[derive(PartialEq, Clone, Copy)]
    enum Job {
        Axe,
        Bellows,
        Water,
        Anvil,
        Roof,
        Stone,
        Pan,
        Lamp,
    }
    fn jobs(n: usize) -> &'static [Job] {
        use Job::*;
        match n {
            0 | 1 => &[Axe],
            2 => &[Bellows, Axe],
            3 => &[Bellows, Axe, Water],
            4 => &[Bellows, Axe, Anvil, Water],
            5 => &[Roof, Axe, Bellows, Anvil, Water],
            6 => &[Roof, Axe, Stone, Bellows, Anvil, Water],
            7 => &[Roof, Axe, Stone, Bellows, Anvil, Water, Pan],
            _ => &[Roof, Axe, Stone, Lamp, Bellows, Anvil, Water, Pan],
        }
    }
    fn axe_man(n: usize) -> usize {
        usize::from(n > 1)
    }
    fn turn(i: usize, n: usize) -> f64 {
        spread(i, n, 2.1, 6.0, 0.0)
    }
    /// The hammer: 0 up, 1 down; and how far it's swung back.
    fn hammer(t: f64, l: &[f64]) -> f64 {
        let mut v = 1.0 - ease((t - 0.9) / 0.55);
        for u in l.iter().map(|a| t - a) {
            if (-0.12..0.0).contains(&u) {
                v = ((u + 0.12) / 0.12).powi(2);
            } else if (0.0..0.16).contains(&u) {
                v = 1.0 - 0.12 * (u / 0.16 * PI).sin();
            } else if (0.16..0.75).contains(&u) {
                v = 1.0 - ease((u - 0.16) / 0.59);
            }
        }
        v
    }
    fn swing(t: f64, l: &[f64]) -> f64 {
        l.iter().map(|a| bump(t, a - 0.55, a - 0.02)).fold(0.0, f64::max)
    }
    /// How far it has gone from the anvil up to the storm.
    fn lifted(t: f64) -> f64 {
        ease((t - 6.75) / 0.85)
    }
    fn pump(t: f64, at: f64) -> f64 {
        if t < at - 0.3 { 0.0 } else { 0.5 - 0.5 * ((t - at + 0.3) * 4.6).cos() }
    }
    fn begun(t: f64, at: f64) -> f64 {
        ease((t - at + 0.1) / 0.35)
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: Notes = upto(7.0).map(|i| (600.0 + i * 950.0, 140.0, 110.0, 800.0, 0.06, Hiss)).collect();
        for (i, a) in Q.iter().enumerate() {
            let (k, ms) = (2f64.powf(i as f64 / 6.0), a * 1000.0);
            s.extend([(ms - 500.0, 160.0, 320.0, 360.0, 0.08, Hiss), (ms, 1500.0 * k, 1420.0 * k, 320.0, 0.2, Square), (ms, 2300.0 * k, 2250.0 * k, 520.0, 0.13, Sine), (ms, 900.0, 200.0, 120.0, 0.32, Hiss)]);
            if jobs(many).contains(&Job::Anvil) {
                s.push((ms + 650.0, 1900.0 * k, 1850.0 * k, 200.0, 0.1, Square));
            }
        }
        for (i, j) in jobs(many).iter().enumerate() {
            let ms = turn(i, many) * 1000.0;
            match j {
                Job::Water => s.push((ms - 50.0, 3000.0, 800.0, 900.0, 0.16, Hiss)),
                Job::Bellows => s.push((ms, 200.0, 420.0, 500.0, 0.1, Hiss)),
                Job::Stone => s.push((ms, 2400.0, 3000.0, 600.0, 0.06, Hiss)),
                Job::Roof => s.push((ms, 300.0, 180.0, 90.0, 0.18, Square)),
                Job::Pan => s.push((ms, 3600.0, 2800.0, 700.0, 0.07, Hiss)),
                Job::Lamp => s.push((ms, 880.0, 990.0, 260.0, 0.1, Sine)),
                Job::Axe | Job::Anvil => {}
            }
        }
        s.extend([(GUST * 1000.0, 200.0, 900.0, 900.0, 0.3, Hiss), (7000.0, 500.0, 120.0, 260.0, 0.28, Hiss), (7150.0, 420.0, 110.0, 260.0, 0.24, Hiss), (7400.0, 90.0, 50.0, 700.0, 0.26, Sine), (7750.0, 300.0, 620.0, 350.0, 0.14, Sine),
            (HIT * 1000.0, 2600.0, 120.0, 520.0, 0.42, Hiss), (HIT * 1000.0, 1800.0, 90.0, 320.0, 0.2, Square), (HIT * 1000.0 + 120.0, 80.0, 34.0, 1100.0, 0.38, Sine), (9000.0, 660.0, 880.0, 340.0, 0.16, Sine), (9330.0, 880.0, 1180.0, 340.0, 0.16, Sine)]);
        s.extend(tune(9.6, &[294.0, 349.0, 440.0, 0.0, 523.0, 440.0, 587.0], 0.12, 120.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, i_, job, at, up) = (n.t, i as f64, jobs(w.n)[i], turn(i, w.n), lifted(n.t));
        let started = begun(t, at);
        let (x, y, open, size) = match job {
            Job::Axe => (mix(-12.0, -32.0, up), mix(20.0, 56.0, up), 1.0, mix(0.5, 0.54, up)),
            Job::Bellows => (22.0, 40.0, 1.0, 0.5),
            Job::Water => (-20.0, 46.0, 1.0, 0.5),
            Job::Anvil => (-18.0, 30.0, 0.8, 0.5),
            Job::Roof => (4.0, mix(50.0, 66.0, started), 1.0, 0.5),
            Job::Stone => (-30.0, 36.0, 0.8, 0.5),
            Job::Pan => (-22.0, 46.0, 1.0, 0.5),
            Job::Lamp => (-16.0, 44.0, 1.0, 0.5),
        };
        let (mut e, on) = from_rest(Pair { x, y, open, size, ..EYES }, t, END);
        match job {
            Job::Axe => {
                let (h, back) = (hammer(t, &Q) * (1.0 - up) * on, swing(t, &Q) * (1.0 - up) * on);
                e.x += 5.0 * back - 3.0 * h;
                e.y += 6.0 * h - 7.0 * back;
                e.open *= Q.iter().map(|a| 1.0 - 0.75 * bump(t, a - 0.12, a + 0.22)).product::<f64>();
            }
            Job::Anvil => {
                let (h, back) = (hammer(t, &Q2) * on, swing(t, &Q2) * on);
                e.x += 4.0 * back - 3.0 * h;
                e.y += 6.0 * h - 6.0 * back;
                e.open *= Q2.iter().map(|a| 1.0 - 0.7 * bump(t, a - 0.12, a + 0.22)).product::<f64>();
            }
            Job::Bellows => {
                let p = pump(t, at);
                e.y += on * (7.0 * p - 3.0);
                e.x += on * 3.0 * p;
            }
            Job::Water => {
                e.y += on * (8.0 * hill(t, at - 0.05, at + 0.5) + 2.0 * (t * 1.8).sin());
                e.x += on * (7.0 * hill(t, at - 0.5, at + 0.8) - 3.0 * (t * 1.2).sin());
            }
            Job::Roof => {
                e.y += on * (-8.0 * hill(t, 1.0, at - 0.05) + 6.0 * hill(t, at - 0.05, at + 0.4) + 2.0 * (t * 7.0).sin() * hill(t, GUST, 8.6));
                e.x += on * 3.0 * (t * 1.6).sin();
            }
            Job::Stone => {
                e.x += on * (4.0 * started * (t * 2.4).sin() + 8.0 * (1.0 - started));
                e.y += on * (5.0 * started + 1.5 * (t * 4.8).sin());
            }
            // (it follows the egg)
            Job::Pan => {
                e.y -= on * 9.0 * (PI * cl(tossing(t, at))).sin();
                e.x += on * (6.0 * started + 2.0 * (t * 1.4).sin());
            }
            Job::Lamp => {
                e.x += on * (9.0 * hill(t, at - 0.5, at + 0.8) + 3.0 * (t * 1.2).sin());
                e.y += on * 2.0 * (t * 1.7).sin();
            }
        }
        if job == Job::Axe {
            e.size *= 1.0 + 0.12 * on * hill(t, HIT + 0.2, 10.0);
        } else {
            let u = hill(t, GUST, HIT + 0.9);
            e.y -= on * 6.0 * u;
            e.size *= 1.0 + 0.1 * on * u;
        }
        e.blink(t, 1.2 + i_ * 0.13);
        e.blink(t, GUST + 0.1 + i_ * 0.05);
        e.open *= 1.0 - 0.85 * bump(t, HIT - 0.03, HIT + 0.3);
        if matches!(job, Job::Water | Job::Bellows) {
            e.joyful(t, at + 0.5, GUST - 0.3, 4.0);
        }
        e.joyful(t, 9.3 + i_ * 0.08, END - 0.35, either(job == Job::Axe, 4.0, 6.0));
        e
    }
    /// A place `u` along something that leans by `turn` from here, and `v` to its side.
    fn leaning(from: Spot, turn: f64) -> impl Fn(f64, f64) -> Spot {
        let (s, c) = turn.sin_cos();
        move |u, v| (from.0 + c * u - s * v, from.1 + s * u + c * v)
    }
    fn shaft(f: &mut Px, a: Spot, b: Spot, c: C) {
        f.line_by(a.0, a.1, b.0, b.1, 0x2E1C12, 4.0);
        f.line_by(a.0, a.1, b.0, b.1, c, 2.0);
    }
    fn lightning(f: &mut Px, l: &[Spot], c: C, edge: C) {
        for (c, w) in [(edge, 4.0), (c, 2.0)] {
            for p in l.windows(2) {
                f.line_by(p[0].0, p[0].1, p[1].0, p[1].1, c, w);
            }
        }
    }
    const RUNES: [[&str; 4]; 2] = [["101", "110", "101", "100"], ["110", "101", "110", "100"]];
    fn rune(f: &mut Px, x: f64, y: f64, which: usize, c: C) {
        f.art(&RUNES[which], &[('1', c)], x, y, false);
    }

    /// The wall, and over it the roof, which goes board by board: and there is the storm.
    fn roof(x: &mut Px, w: &World, t: f64, c: f64, flash: f64) {
        let (wide, foot, open) = (w.w, w.cells[w.n - 1].1, w.chat || w.two);
        let wall = pic(&format!("longship forge {wide} {}", w.h), wide as i32, w.h as i32, (0.0, 0.0), |x| {
            for j in upto(w.h / 7.0) {
                for i in upto(wide / 12.0 + 1.0) {
                    let (px, y) = (i * 12.0 - j % 2.0 * 6.0, j * 7.0);
                    let c = blend(0x33385A, if rnd(i + j * 9.0) > 0.5 { PURE } else { BLACK }, 0.05 + 0.12 * rnd(i * 5.0 + j));
                    x.rect(px, y, 12.0, 7.0, 0x1E2238);
                    x.rect(px + 1.0, y + 1.0, 11.0, 6.0, c);
                    x.rect(px + 1.0, y + 1.0, 11.0, 1.0, light(c, 0.15));
                }
            }
        });
        let left = w.cells[axe_man(w.n)].0;
        let low = if w.chat { foot + 12.0 } else if w.two { 80.0 } else { 36.0 };
        let (x0, x1) = if open { (0.0, wide) } else if w.n == 1 { (42.0, 80.0) } else { (left + 38.0, left + 82.0) };
        x.with(|x| {
            // (all of the rest is behind the boards)
            x.only(0.0, if open { low - 8.0 } else { 0.0 }, wide, w.h);
            x.stamp(&wall, 0.0, 0.0);
        });
        let many = ((x1 - x0) / 6.0).ceil();
        let gone = |q: f64| GUST + q / many * 0.75;
        let edge = |px: f64| r(low - rnd(px) * 7.0);
        if t > GUST {
            x.with(|x| {
                x.only(x0, 0.0, (upto(many).filter(|q| t >= gone(*q)).count() as f64 * 6.0).min(x1 - x0), low);
                for j in upto(low / 2.0) {
                    x.rect(0.0, j * 2.0, wide, 2.0, blend(blend(0x1B2750, 0x46609C, j * 2.0 / low), 0xB8D4F4, flash));
                }
                for i in upto(wide * low / 380.0 + 4.0) {
                    let rad = 8.0 + rnd(i + 5.0) * 9.0;
                    x.oval((rnd(i) * wide - c * (6.0 + 6.0 * rnd(i + 8.0))).rem_euclid(wide + 40.0) - 20.0, rnd(i + 3.0) * low * 0.62, rad, rad * 0.45, blend(either(each(i, 3.0), 0x40508A, 0x2C3866), 0xA8C4F0, flash));
                }
                for i in upto(wide * low / 170.0) {
                    let u = (c * (1.6 + rnd(i)) * 44.0 / low * 1.3 + rnd(i + 20.0)) % 1.0;
                    let (px, y) = (rnd(i + 7.0) * (wide + 20.0) - u * low * 0.3, u * (low + 6.0) - 6.0);
                    x.line(px, y, px - 2.0, y + 5.0, 0x7F9FD4);
                }
            });
        }
        let plank = pic("longship plank", 8, 36, (0.0, 0.0), |x| {
            x.rect(0.0, 0.0, 8.0, 36.0, 0x2A1A14);
            x.rect(1.0, 1.0, 6.0, 34.0, 0x7A4E2C);
            x.rect(1.0, 1.0, 1.0, 34.0, 0xB07A4A);
        });
        for q in upto(many) {
            let (px, h) = (x0 + q * 6.0, edge(x0 + q * 6.0));
            if t < gone(q) {
                // (they rattle first)
                let y = if t > GUST - 0.5 { -r(rnd(q + r(c * 24.0)) * 1.6) } else { 0.0 };
                x.with(|x| {
                    x.only(px, y, (x1 - px).min(6.0), h);
                    x.rect(px, y, 6.0, h, 0x5A3A26);
                    x.rect(px, y, 1.0, h, 0x7A5030);
                    x.rect(px + 5.0, y, 1.0, h, 0x2A1A14);
                    for k in upto(low / 13.0) {
                        x.rect(px + 2.0, y + k * 13.0 + 3.0, 1.0, 5.0, 0x4A2E1E);
                    }
                });
            } else {
                x.with(|x| {
                    x.only(px, h, 6.0, low - h);
                    x.stamp(&wall, 0.0, 0.0);
                });
            }
            x.rect(px, h, 6.0, 3.0, either(each(q, 2.0), 0x7A4E2C, 0x141A34));
        }
        if open && t < GUST + 0.75 {
            for y in upto((low - 18.0) / 26.0).map(|j| 10.0 + j * 26.0) {
                for q in upto(many).filter(|q| t < gone(*q)) {
                    x.rect(x0 + q * 6.0, y, 6.0, 4.0, 0x7A5030);
                    x.rect(x0 + q * 6.0, y, 6.0, 1.0, 0xB07A4A);
                }
            }
        }
        for q in upto(many).filter(|q| many < 16.0 || each(*q, 2.0)) {
            let u = t - gone(q);
            if (0.0..0.85).contains(&u) {
                turned(x, &plank, (x0 + q * 6.0 + 3.0 + u * 36.0, mix(low * 0.3, low * 0.7, rnd(q)) - u * 90.0 - u * u * 70.0), (4.0, 18.0), u * (4.0 + q % 5.0));
            }
        }
        if w.chat && t > GUST + 0.5 {
            for i in upto(4.0) {
                let u = ((t - GUST) * 0.3 + rnd(i + 8.0)) % 1.0;
                turned(x, &plank, ((rnd(i + 3.0) * wide * 0.8 + u * 50.0) % wide, foot * (1.0 - u * 1.3) + 4.0), (4.0, 18.0), rnd(i) * 6.0 + t * 2.4);
            }
        }
    }

    /// One moment of one of them at work.
    struct Work<'a> {
        t: f64,
        c: f64,
        eyes: Spot,
        /// their window's corner
        cell: Spot,
        /// when their turn is
        at: f64,
        m: &'a Mate,
        cheer: f64,
        sway: f64,
        chat: bool,
    }
    fn hammer_at(f: &mut Px, from: Spot, turn: f64, handle: Spot, head: [f64; 4]) {
        let p = leaning(from, turn);
        shaft(f, p(handle.0, 0.0), p(handle.1, 0.0), 0xA06E40);
        let [a, b, c, d] = head;
        f.plate(0.0, 0.0, &[p(a, b), p(c, b), p(c, d), p(a, d)], &tones(0x8D96AA));
        fist(f, from.0, from.1, 4.0);
    }
    fn hot(l: f64) -> Tones {
        HOT.map(|c| blend(c, 0xFFF6CC, (l * 0.6).min(0.6)))
    }
    fn axe_job(x: &mut Px, f: &mut Px, k: &Work) {
        let (t, c, (cx, cy), (a, b), up) = (k.t, k.c, k.eyes, k.cell, lifted(k.t));
        let (h, back, down, ring) = (hammer(t, &Q), swing(t, &Q), r(40.0 * up), ringing(t, &Q, 2.2));
        let hand = (cx + mix(34.0, 30.0, h) + 12.0 * (PI * cl(h)).sin(), cy + mix(9.0, 20.0, h) - 4.0 * back * (1.0 - h) + down * 0.8);
        let turn = mix(-1.3 + 0.28 * back, -2.95, h);
        if up < 0.7 {
            limb(f, (cx + 17.0, cy + 24.0), hand, SKIN, 7.0);
            limb(f, (cx - 18.0, cy + 24.0), (cx - 19.0, cy + 35.0), SKIN, 6.0);
        }
        let raised = ease((t - 7.45) / 0.55);
        let y = 48.0 * (1.0 - raised) - 3.0 * bump(t, 7.95, 8.5) + 3.0 * jolt(t, HIT, 1.0, 6.0) + 0.8 * (c * 2.3).sin() * raised;
        let (has, lit) = (t > 7.4, t >= HIT);
        if has {
            limb(f, (cx + 16.0, cy + 22.0), (cx + 27.0, cy - 3.0 + y), SKIN, 7.0);
        }
        let p = leaning((cx + 26.0, cy + 6.0 + y), -1.45);
        let (tip, blade) = (p(38.0, 9.0), p(31.0, 9.0));
        if lit {
            let u = t - HIT;
            x.glow(blade.0, blade.1, if k.chat { 34 } else { 22 }, 0x7EB0F0, 0.62 + if u > 0.7 { 0.33 * (-1.5 * (u - 0.7)).exp() } else { 0.33 } + 0.08 * (c * 6.0).sin());
            if u < 0.95 {
                // the bolt, which jumps about, and is gone for a moment twice
                let (long, seed) = (tip.1, if u < 0.35 { 0.0 } else { (u * 9.0).floor() });
                let parts = r(long / 11.0).max(3.0);
                let l: Vec<Spot> = upto(parts + 1.0).map(|q| (tip.0 + if q == parts { 0.0 } else { either(each(q + seed % 2.0, 2.0), 1.0, -1.0) * (3.0 + (long * 0.07).min(10.0) * rnd(q + 4.0 + seed)) }, mix(-2.0, tip.1, q / parts))).collect();
                if !(u > 0.38 && u < 0.5 || u > 0.8 && u < 0.86) {
                    let there = ((parts + 1.0) * cl(u / 0.07)).ceil().max(2.0) as usize;
                    lightning(f, &l[..there.min(l.len())], PURE, 0x8FD0FF);
                    if long > 40.0 && u >= 0.07 {
                        for p in [2, 4].iter().filter_map(|q| l.get(*q)) {
                            lightning(x, &[*p, (p.0 + 14.0, p.1 + 9.0), (p.0 + 11.0, p.1 + 17.0), (p.0 + 24.0, p.1 + 27.0)], 0xCDEBFF, 0x5E8FD0);
                        }
                    }
                }
            }
        }
        if t > 7.3 && t < 7.42 {
            lightning(x, &[(a + 52.0, b - 1.0), (a + 57.0, b + 9.0), (a + 50.0, b + 16.0), (a + 55.0, b + 24.0)], 0xCDEBFF, 0x5E8FD0);
        }
        let mouth = most(&[keys(t, &[(7.8, 0.0), (8.0, 0.7), (8.3, 0.4), (HIT, 0.4)]), k.cheer, either(t > 1.4, 0.55 * h * (1.0 - up), 0.0)]);
        warrior(x, f, k.eyes, k.m, mouth, 1.2 * (c * 3.0).sin() * up + 2.0 * h * (1.0 - up));
        if up < 1.0 {
            f.with(|f| {
                f.shift(a, b + down);
                let anvil = pic("longship anvil", 74, 20, (2.0, 0.0), |x| x.plate(-4.0, -64.0, &[(6.0, 64.0), (62.0, 64.0), (74.0, 66.0), (60.0, 71.0), (50.0, 72.0), (48.0, 80.0), (22.0, 80.0), (20.0, 72.0), (10.0, 70.0)], &tones(0x6A7288)));
                f.stamp(&anvil, 4.0, 64.0);
                // each blow makes it more of an axe
                const LUMP: [Spot; 7] = [(40.0, 57.0), (40.0, 64.0), (45.0, 64.0), (50.0, 65.0), (53.0, 62.0), (52.0, 57.0), (46.0, 56.0)];
                const AXE: [Spot; 7] = [(38.0, 58.0), (38.0, 64.0), (45.0, 64.0), (52.0, 66.0), (56.0, 60.0), (54.0, 53.0), (45.0, 58.0)];
                let done = cl(Q.iter().map(|q| ease((t - q) / 0.15)).sum::<f64>() / 4.0);
                f.line_by(16.0, 62.0, 44.0, 61.0, 0x2E1C12, 4.0);
                f.line_by(16.0, 62.0, 42.0, 61.0, WOOD, 2.0);
                let l: [Spot; 7] = from_fn(|i| (mix(LUMP[i].0, AXE[i].0, done), mix(LUMP[i].1, AXE[i].1, done)));
                f.plate(0.0, 0.0, &l, &hot(ring));
                fist(f, 20.0, 62.0, 4.0);
            });
            x.with(|x| {
                x.shift(a, b + down);
                x.glow(48.0, 60.0, r(13.0 + 7.0 * ring.min(1.0)) as i32, 0xFF8A2A, 0.8);
            });
            if up < 0.7 {
                hammer_at(f, hand, turn, (-4.0, 20.0), [14.0, -10.0, 23.0, 9.0]);
            }
            for (i, q) in Q.iter().enumerate() {
                f.burst(t, *q, (a + 50.0, b + 57.0), 46, 72.0, &SPARKS, 0.85, 90.0, i as f64 * 17.0);
                if t >= *q && t < q + 0.16 {
                    f.spark(a + 50.0, b + 56.0, r(8.0 * (1.0 - (t - q) / 0.16)) + 2.0, 0xFFF6CC);
                }
            }
        }
        if has {
            shaft(f, p(0.0, 0.0), p(34.0, 0.0), WOOD);
            f.plate_by(0.0, 0.0, &[p(25.0, 0.0), p(21.0, 11.0), p(28.0, 14.0), p(37.0, 13.0), p(39.0, 9.0), p(34.0, 0.0), p(34.0, -3.0), p(27.0, -3.0)], &either(lit, COLD, tones(IRON)), 0.3, 0.0);
            fist(f, cx + 27.0, cy - 3.0 + y, 4.0);
            if lit {
                for (i, which) in [0, 1].iter().enumerate() {
                    let (px, from) = (blade.0 - 4.0 + i as f64 * 4.0, 9.0 + i as f64 * 0.33);
                    if t > from || t < HIT + 0.4 {
                        rune(f, px, blade.1 - 2.0, *which, 0x0E3A7A);
                        if t > 9.0 && t < 9.3 + i as f64 * 0.33 {
                            f.spark(px + 1.0, blade.1, r(6.0 * (1.0 - (t - from) / 0.3)), PURE);
                        }
                    }
                }
                for q in upto(14.0) {
                    let (s, z) = (rnd(q) * TAU + c * 1.4).sin_cos();
                    let far = 9.0 + 10.0 * rnd(q + 5.0) + 2.0 * (c * 5.0 + q).sin();
                    f.rect(tip.0 + z * far, tip.1 + s * far + 3.0, 2.0, either(each(q, 2.0), 2.0, 1.0), either(each(q, 3.0), 0x8FD0FF, PURE));
                }
                if t > 9.4 && (c * 11.0).sin() > 0.7 {
                    f.line(blade.0 + 4.0, blade.1 - 6.0, blade.0 + 9.0 + 3.0 * (c * 40.0).sin(), blade.1 - 11.0, PURE);
                }
            }
            f.burst(t, HIT, tip, 44, 66.0, &[PURE, 0xCDEBFF, 0x8FD0FF], 0.9, 60.0, 31.0);
        }
    }
    fn bellows_job(x: &mut Px, f: &mut Px, k: &Work) {
        let (t, c, (cx, cy), (a, b)) = (k.t, k.c, k.eyes, k.cell);
        let (px, p, on) = (a + 13.0, pump(t, k.at), begun(t, k.at));
        let (heat, wind) = (0.5 + 0.5 * on * (0.8 + 0.35 * p), ease((t - GUST) / 0.4) * (1.0 - ease((t - 9.0) / 0.5)));
        x.rect(a, b + 38.0, 28.0, 50.0, 0x1C100E);
        x.oval(px, b + 38.0, 14.0, 12.0, 0x1C100E);
        x.glow(px, b + 50.0, r(14.0 + 10.0 * heat + (c * 9.0).sin()) as i32, 0xFF7A2A, 0.95);
        for q in upto(8.0) {
            let h = (12.0 + 11.0 * rnd(q + 3.0) + 4.0 * (c * (9.0 + q % 3.0 * 2.0) + q * 2.0).sin()) * heat;
            for z in upto(h) {
                let wide = (1.0 - z / h) * 3.4;
                x.rect((a + 3.0 + q * 3.0 - wide + (z * 0.5 + q + c * 8.0).sin() + wind * 7.0 * z / h).max(a), b + 60.0 - z, 2.0 * wide, 1.0, if z < h * 0.35 { PALE_GOLD } else if z < h * 0.65 { 0xFFC23C } else { 0xF2702A });
            }
        }
        x.rect(a, b + 60.0, 29.0, 4.0, 0xA08478);
        for q in upto(7.0) {
            let u = (c * 0.7 + rnd(q)) % 1.0;
            x.dot(a + 4.0 + rnd(q + 4.0) * 20.0 + u * 6.0, b + 56.0 - u * either(k.chat, 60.0, 50.0), if u < 0.5 { 0xFFC94A } else { 0xC2502A });
        }
        warrior(x, f, k.eyes, k.m, (0.3 + 0.3 * p * on).max(k.cheer), k.sway + p);
        let (hy, full) = (b + 52.0 + 9.0 * p, 1.0 - 0.4 * p);
        f.plate(a + 44.0, b + 70.0, &[(-18.0, 1.0), (-12.0, -7.0 * full), (14.0, -10.0 * full), (22.0, -8.0 * full), (22.0, 8.0), (14.0, 9.0), (-12.0, 5.0)], &tones(0x8A5434));
        for q in upto(5.0) {
            f.line(a + 36.0 + q * 5.0, b + 70.0 - (7.0 + q * 0.6) * full, a + 36.0 + q * 5.0, b + 75.0, 0x4A2818);
        }
        f.plate(a + 24.0, b + 71.0, &[(-8.0, -1.0), (3.0, -3.0), (3.0, 3.0), (-8.0, 1.0)], &tones(0x8D96AA));
        f.line_by(a + 62.0, b + 62.0 + 4.0 * p, a + 72.0, hy + 2.0, 0xD8A066, 3.0);
        limb(f, (cx - 14.0, cy + 22.0), (a + 50.0, b + 60.0 + 4.0 * p), k.m.coat, 6.0);
        limb(f, (cx + 15.0, cy + 22.0), (a + 70.0, hy + 3.0), k.m.coat, 6.0);
        fist(f, a + 50.0, b + 60.0 + 4.0 * p, 3.0);
        fist(f, a + 70.0, hy + 3.0, 3.4);
        if p > 0.5 && ((t - k.at + 0.3) * 4.6 - 1.57).cos() > 0.0 {
            for q in upto(4.0) {
                f.rect(a + 17.0 - (c * 40.0 + q * 4.0) % 10.0, b + 68.0 + q, 3.0, 1.0, 0xFFD9A0);
            }
        }
    }
    fn water_job(x: &mut Px, f: &mut Px, k: &Work) {
        let (t, c, (cx, cy), (a, b), at) = (k.t, k.c, k.eyes, k.cell, k.at);
        let dipped = begun(t, at);
        let y = -9.0 * (1.0 - dipped) + keys(t, &[(at - 0.5, 0.0), (at - 0.1, -5.0), (at + 0.08, 2.0), (at + 0.3, 0.0)]) + 0.8 * (c * 2.0).sin();
        warrior(x, f, k.eyes, k.m, most(&[0.8 * hill(t, at, at + 1.4), 0.25, k.cheer]), k.sway);
        if dipped < 0.5 {
            x.glow(a + 58.0, b + 54.0 + y, 12, 0xFF8A2A, 0.8);
            f.plate(a + 58.0, b + 57.0 + y, &[(-7.0, -3.0), (6.0, -3.0), (8.0, 1.0), (-6.0, 2.0)], &HOT);
        }
        f.plate(a + 58.0, b + 68.0, &[(-13.0, -9.0), (13.0, -9.0), (10.0, 14.0), (-10.0, 14.0)], &tones(WOOD));
        for q in [-5.0, 3.0] {
            f.rect(a + 47.0, b + 68.0 + q, 22.0, 2.0, 0x8D96AA);
        }
        f.oval(a + 58.0, b + 59.0, 12.0, 2.4, 0xCFEFF6);
        f.oval(a + 58.0, b + 59.0, 9.0, 1.5, 0x5FA8D0);
        let hy = cy + 18.0 + y * 0.5;
        f.line_by(a + 56.0, b + 59.0 + y, cx + 22.0, hy, 0x4A505E, 2.0);
        f.line_by(a + 59.0, b + 59.0 + y, cx + 24.0, hy, 0x8D96AA, 2.0);
        limb(f, (cx + 15.0, cy + 23.0), (cx + 23.0, hy), k.m.coat, 6.0);
        fist(f, cx + 23.0, hy, 3.4);
        limb(f, (cx - 14.0, cy + 23.0), (a + 44.0, b + 70.0), k.m.coat, 6.0);
        fist(f, a + 45.0, b + 70.0, 3.0);
        f.burst(t, at, (a + 58.0, b + 57.0), 26, 40.0, &[0xCFEFF6, 0x5FA8D0, PURE], 0.7, 80.0, 5.0);
        if t > at {
            let thick = 0.45 + 0.55 * jolt(t, at, 1.0, 1.1).max(ease(t - 7.0));
            for q in upto(13.0) {
                let u = ((c - at) * 0.55 + q / 13.0) % 1.0;
                if u > (t - at) * 0.9 {
                    continue;
                }
                let z = u * 13.0;
                f.disc(a + 62.0 + 7.0 * (z * 1.3 + c).sin() * u + z * 0.4 + 16.0 * hill(t, GUST, 9.0) * u, b + 55.0 - z * 3.6, (1.5 + z * 0.32) * thick * (1.0 - u * u * 0.5), STEAM[1 - q as usize % 2]);
            }
        }
        if dipped >= 0.5 && t < at + 1.6 {
            f.rect(a + 55.0, b + 56.0, 5.0, 3.0, blend(0xFF8A2A, 0x8D96AA, (t - at) / 1.6));
        }
    }
    fn anvil_job(x: &mut Px, f: &mut Px, k: &Work) {
        let (t, (cx, cy), (a, b)) = (k.t, k.eyes, k.cell);
        let (h, back, ring) = (hammer(t, &Q2), swing(t, &Q2), ringing(t, &Q2, 2.2));
        let hand = (cx + 26.0 + 3.0 * h, cy + 2.0 + 13.0 * h - 3.0 * back);
        limb(f, (cx + 16.0, cy + 23.0), hand, SKIN, 7.0);
        warrior(x, f, k.eyes, k.m, most(&[either(t > 1.4, 0.5 * h, 0.0), 0.3, k.cheer]), k.sway + 2.0 * h);
        let anvil = pic("longship small anvil", 70, 26, (0.0, 0.0), |x| x.plate(-12.0, -60.0, &[(14.0, 64.0), (62.0, 64.0), (74.0, 66.0), (60.0, 71.0), (50.0, 72.0), (48.0, 82.0), (24.0, 82.0), (22.0, 72.0), (14.0, 70.0)], &tones(0x6A7288)));
        f.stamp(&anvil, a + 12.0, b + 60.0);
        f.plate(a, b, &[(18.0, 63.0), (18.0, 59.0), (52.0, 58.0), (61.0, 61.0), (52.0, 63.0)], &hot(ring));
        x.glow(a + 44.0, b + 58.0, r(9.0 + 6.0 * ring.min(1.0)) as i32, 0xFF8A2A, 0.8);
        hammer_at(f, hand, mix(-1.85 + 0.3 * back, -3.0, h), (0.0, 18.0), [14.0, -6.0, 22.0, 6.0]);
        limb(f, (cx - 14.0, cy + 23.0), (a + 20.0, b + 61.0), SKIN, 6.0);
        fist(f, a + 20.0, b + 61.0, 3.4);
        for (i, q) in Q2.iter().enumerate() {
            f.burst(t, *q, (a + 44.0, b + 57.0), 30, 60.0, &SPARKS, 0.7, 90.0, i as f64 * 19.0 + 3.0);
            if t >= *q && t < q + 0.14 {
                f.spark(a + 42.0, b + 57.0, r(7.0 * (1.0 - (t - q) / 0.14)) + 1.0, 0xFFF6CC);
            }
        }
    }
    /// A shield held overhead, against the drips and then the rain.
    fn roof_job(x: &mut Px, f: &mut Px, k: &Work) {
        let (t, c, (cx, cy), b) = (k.t, k.c, k.eyes, k.cell.1);
        let (on, gale) = (begun(t, k.at), hill(t, GUST, 8.7));
        let (y, tilt) = (b + 13.0 + 34.0 * (1.0 - on) + r(2.0 * gale * (c * 19.0).sin()) - 2.0 * bump(t, HIT, HIT + 0.5), gale * 0.12 * (c * 13.0).sin());
        let over = if on < 0.95 { &mut *x } else { &mut *f };
        for i in upto(55.0) {
            let (px, h) = (i - 27.0, 6.0 * (1.0 - (i - 27.0).powi(2) / 760.0).sqrt());
            let y = y + px * tilt;
            over.rect(cx + px, y - h, 1.0, h + 3.0, if (px + 40.0) % 9.0 < 1.0 { DARK_WOOD } else if px % 2.0 != 0.0 { 0xC23A3A } else { 0xD0504A });
            over.dot(cx + px, y - h, 0xE4E9F4);
            over.rect(cx + px, y + 3.0, 1.0, 2.0, 0x7E879C);
        }
        over.oval(cx, y - 6.0, 5.0, 3.0, 0xC9D0DE);
        warrior(x, f, k.eyes, k.m, most(&[0.6 * on, 0.8 * hill(t, 1.3, k.at - 0.1), k.cheer]), k.sway);
        if on > 0.02 {
            for q in [-1.0, 1.0] {
                let hy = mix(cy + 30.0, b + 20.0, on);
                limb(f, (cx + q * 15.0, cy + 20.0), (cx + q * 24.0, hy + 2.0), k.m.coat, 6.0);
                fist(f, cx + q * 23.0, hy, 3.4);
            }
        }
        let wet = t > GUST + 0.4;
        for q in upto(either(wet, 9.0, 3.0)) {
            let (u, px) = ((c * either(wet, 2.4, 0.9) + rnd(q)) % 1.0, cx - 26.0 + q * 6.5);
            let top = if on > 0.9 { y - 9.0 } else { cy - 24.0 };
            if u < 0.7 {
                f.rect(px, mix(b - 4.0, top, u / 0.7), 1.0, 3.0, 0xCFE4FF);
            } else {
                for s in [-1.0, 1.0] {
                    f.dot(px + s * (u - 0.7) * 14.0, top - 3.0 * ((u - 0.7) / 0.3 * PI).sin(), 0xCFE4FF);
                }
            }
        }
    }
    fn stone_job(x: &mut Px, f: &mut Px, k: &Work) {
        let (c, (cx, cy), on) = (k.c, k.eyes, begun(k.t, k.at));
        let (px, y) = (k.cell.0 + 63.0, k.cell.1 + 66.0);
        warrior(x, f, k.eyes, k.m, k.cheer.max(0.3), k.sway);
        f.disc(px, y, 13.0, INK);
        f.disc(px, y, 12.0, 0x9A9688);
        f.ring(px, y, 8.0, 0x7A766A);
        f.ring(px, y, 4.0, 0xBDB8A8);
        for q in upto(3.0) {
            let (s, z) = (c * 7.0 + q * TAU / 3.0).sin_cos();
            f.line(px + z * 3.0, y + s * 3.0, px + z * 10.0, y + s * 10.0, 0x7A766A);
        }
        f.disc(px, y, 2.0, 0x5A3A24);
        f.rect(px - 14.0, y + 9.0, 28.0, 4.0, 0x7A4E2C);
        let (slide, up) = (2.5 * (c * 4.8).sin() * on, -9.0 * (1.0 - on));
        f.line_by(px - 20.0 + slide, y - 12.0 + up, px + 6.0 + slide, y - 13.0 + up * 1.4, 0xC9D0DE, 3.0);
        f.line(px - 20.0 + slide, y - 13.0 + up, px + 6.0 + slide, y - 14.0 + up * 1.4, PURE);
        limb(f, (cx + 12.0, cy + 24.0), (px - 17.0 + slide, y - 9.0 + up), k.m.coat, 6.0);
        fist(f, px - 17.0 + slide, y - 11.0 + up, 3.4);
        if on > 0.8 {
            for q in upto(18.0) {
                let u = (c * 2.6 + rnd(q)) % 1.0;
                f.rect(px + 4.0 + u * 20.0 * (0.4 + rnd(q + 3.0)), y - 12.0 - u * 22.0 * rnd(q + 6.0) + u * u * 12.0, 2.0, 1.0, either(each(q, 2.0), 0xFFF6CC, 0xFFC94A));
            }
        }
    }
    /// Supper: an egg in a pan over a bowl of coals.
    fn pan_job(x: &mut Px, f: &mut Px, k: &Work) {
        let (c, (a, b)) = (k.c, k.cell);
        x.glow(a + 58.0, b + 66.0, r(15.0 + (c * 8.0).sin()) as i32, 0xFF7A2A, 0.8);
        warrior(x, f, k.eyes, k.m, k.cheer.max(0.3), k.sway);
        for q in [-9.0, 9.0] {
            f.line_by(a + 58.0 + q, b + 68.0, a + 58.0 + q * 1.3, b + 80.0, 0x4A505E, 2.0);
        }
        f.oval(a + 58.0, b + 68.0, 14.0, 4.0, 0x4A505E);
        for q in upto(9.0) {
            f.rect(a + 47.0 + q * 2.5, b + 65.0 - 2.0 * (c * (7.0 + q % 3.0) + q * 2.0).sin().abs(), 2.0, 4.0, either(each(q, 2.0), 0xF2702A, 0xFFC23C));
        }
        pan(f, k.eyes, k.m, 14.0 * (1.0 - begun(k.t, k.at)), tossing(k.t, k.at));
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, wide, foot) = (n.t, n.c, w.w, w.cells[w.n - 1].1);
        roof(x, w, t, c, 0.5 * jolt(t, HIT, 1.0, 4.0) + 0.3 * jolt(t, 7.35, 1.0, 7.0));
        // tongs and hammers on the wall shake with every blow
        for (a, b) in below(w).iter().filter(|_| !w.chat).map(|i| w.cells[*i]) {
            let (a, by) = (a + 3.0, r(ringing(t, &Q, 9.0) * (c * 50.0).sin() * 1.4));
            for q in upto(3.0) {
                let px = a + 3.0 + q * 7.0 + by + r(1.4 * ease((t - GUST) / 0.4) * (c * 5.0 + q).sin());
                x.rect(px, b + 20.0, 2.0, 14.0, WOOD);
                if q == 1.0 { x.rect(px - 2.0, b + 17.0, 6.0, 5.0, 0x6E788E) } else { x.rect(px - 1.0, b + 16.0, 4.0, 5.0, 0xA8B0C2) }
            }
            x.rect(a, b + 16.0, 22.0, 1.0, 0x141A34);
        }
        x.rect(0.0, foot + 72.0, wide, 20.0, 0x1A1826);
        let cheer = keys(t, &[(HIT + 0.1, 0.0), (HIT + 0.4, 0.9), (9.1, 0.4), (9.4, 1.0), (END, 1.0), (END + 0.3, 0.0)]);
        for (i, eyes) in mid.iter().enumerate() {
            let job = jobs(w.n)[i];
            // (one on its own is the smith, in an apron)
            let m = if w.n == 1 { Mate { coat: 0x6A4630, ..CREW[1] } } else { *who(i) };
            let k = Work { t, c, eyes: *eyes, cell: w.cells[i], at: turn(i, w.n), m: &m, cheer, sway: 1.2 * (c * 3.0 + i as f64).sin() * lifted(t), chat: w.chat };
            in_cell(w, i, x, f, |x, f| {
                match job {
                    Job::Axe => axe_job(x, f, &k),
                    Job::Bellows => bellows_job(x, f, &k),
                    Job::Water => water_job(x, f, &k),
                    Job::Anvil => anvil_job(x, f, &k),
                    Job::Roof => roof_job(x, f, &k),
                    Job::Stone => stone_job(x, f, &k),
                    Job::Pan => pan_job(x, f, &k),
                    Job::Lamp => {
                        warrior(x, f, k.eyes, k.m, cheer.max(0.8 * hill(t, k.at, k.at + 1.2)), k.sway);
                        lantern(x, f, k.eyes, k.m, ease((t - k.at) / 0.35), 22.0 * (1.0 - ease((t - k.at + 0.7) / 0.4)), 1.5 * (c * 2.2).sin() + 4.0 * hill(t, GUST, 8.7) * (c * 7.0).sin(), c);
                    }
                }
                if upstairs(w, i) {
                    for px in upto(80.0).map(|q| q + k.cell.0) {
                        f.rect(px, 69.0, 1.0, 11.0, either(each(px, 16.0), 0x2A1A14, 0x7A4E2C));
                        f.dot(px, 69.0, 0xD8A066);
                        f.dot(px, 74.0, 0x4A2C18);
                    }
                }
            });
        }
        if w.chat && w.n > 1 {
            f.rect(0.0, w.h - 4.0, wide, 4.0, 0x1A1826);
        }
        closing(f, w, n, 10.2, "RUNE FORGED", (0xCDEBFF, 0x141A34), (0.5, 0.92));
    }
}
pub use forge::{SCENE as FORGE, TALE as FORGE_TALE};

// -------------------------------------------------------------------------- the feast hall ---

/// One raises the horn, the next bring the roast and the bread, and the others are the band. Then all sing.
mod feast {
    use super::*;
    const TOAST: f64 = 7.45;
    const SING: f64 = 7.95;
    const BEAT: f64 = 0.42;
    const END: f64 = 11.4;
    const REST: f64 = 6.95;
    const NOTES: [C; 4] = [0x7FE0A8, 0xFF9E8C, 0xFFD36A, 0x94BEFF];
    const HALL_SHIELDS: [Paint; 4] = [SHIELDS_OF[0], SHIELDS_OF[1], SHIELDS_OF[2], SHIELDS_OF[3]];
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits before the next one's turn, not while the jug pours, and then before the toast)
    pub const SCENE: Scene = Scene {
        name: "The Feast Hall", cells, few: 1, many: 8, best: 4, len: 12.1, win: 10.6,
        gates: |n| gates(&waits(n), 0.0), rest: REST as f32, bar: (0.2, 7.35),
        label: "FEAST", lab: 0xFFC94A, col: |_, _| 0xD98A4A, num: WHITE,
        script: |t, n| quarters(t as f64, &waits(n).iter().map(|a| a + 0.05).collect::<Vec<_>>()) as f32,
        view: |t, n| mix(column(t, n, |i| turn(i, n)) as f64, cells(n)[parts(n).iter().position(|p| *p == Part::Horn).unwrap_or(0)].0 as f64, hill(t as f64, 6.6, 9.4).sqrt()) as f32,
        draw: |p, a| show(p, a, &TALE), sound,
    };
    #[derive(PartialEq, Clone, Copy)]
    enum Part {
        Horn,
        Roast,
        Bread,
        Drum,
        Lute,
        Pipe,
        Jingle,
        Pan,
    }
    fn parts(n: usize) -> &'static [Part] {
        use Part::*;
        match n {
            0 | 1 => &[Horn],
            2 => &[Roast, Horn],
            3 => &[Roast, Horn, Drum],
            4 => &[Roast, Horn, Lute, Drum],
            5 => &[Lute, Drum, Roast, Horn, Bread],
            6 => &[Lute, Drum, Pipe, Roast, Horn, Bread],
            7 => &[Lute, Drum, Pipe, Roast, Horn, Bread, Pan],
            _ => &[Lute, Drum, Pipe, Jingle, Roast, Horn, Bread, Pan],
        }
    }
    fn turn(i: usize, n: usize) -> f64 {
        spread(i, n, 1.9, 5.9, 0.7)
    }
    /// The times it waits at, and the last one is where it rests.
    fn waits(n: usize) -> Vec<f64> {
        if n == 1 {
            return vec![1.4, 2.65, 4.1, REST];
        }
        let step = turn(1, n) - turn(0, n);
        let pours: Vec<f64> = (0..n).filter(|i| parts(n)[*i] == Part::Horn).map(|i| turn(i, n)).collect();
        let mut l: Vec<f64> = vec![1.1];
        for i in 1..n {
            let a = turn(i - 1, n) + (step - 0.65).max(0.45);
            let a = if pours.iter().any(|h| a > h + 0.15 && a < h + 1.8) { pours[0] + 1.8 } else { a };
            if a > l[l.len() - 1] + 0.3 && a < REST - 0.4 {
                l.push(a);
            }
        }
        l.push(REST);
        l
    }
    fn singing(t: f64) -> f64 {
        keys(t, &[(SING - 0.1, 0.0), (SING + 0.3, 1.0), (10.5, 1.0), (11.0, 0.0)])
    }
    fn beats(t: f64) -> f64 {
        (t - SING) / BEAT
    }
    /// To the side and up again, on the beat.
    fn sway(t: f64) -> f64 {
        singing(t) * (beats(t) * PI).sin()
    }
    fn bob(t: f64) -> f64 {
        sway(t).abs()
    }
    /// Everyone's own thing comes up at `at`, a little too far at first.
    fn brought(t: f64, at: f64) -> f64 {
        keys(t, &[(at - 0.1, 0.0), (at + 0.3, 1.1), (at + 0.5, 1.0)])
    }
    fn drumming(t: f64, at: f64) -> f64 {
        if t < at { 0.0 } else { (beats(t) / 2.0 * PI).sin().abs().powf(1.5) }
    }
    fn side(x: f64) -> f64 {
        if x == 0.0 { 0.0 } else { x.signum() }
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: Notes = upto(11.0).map(|i| (500.0 + i * 1050.0, 500.0, 380.0, 900.0, 0.05, Hiss)).collect();
        s.extend(tune(0.9, &[196.0, 0.0, 247.0, 294.0, 0.0, 262.0, 247.0, 196.0], 0.07, 190.0, Sine));
        for (i, p) in parts(many).iter().enumerate() {
            let (a, ms) = (turn(i, many), turn(i, many) * 1000.0);
            s.extend(tune(a + 0.12, &higher(&[392.0, 494.0, 587.0], i as f64 * 6.0 / many as f64), 0.1, 80.0, Square));
            match p {
                Part::Horn => {
                    s.extend(upto(9.0).map(|i| (ms + 600.0 + i * 75.0, 380.0 + i * 50.0, 430.0 + i * 50.0, 90.0, 0.1, Hiss)));
                    let loaf = if many == 1 { 3200.0 } else { ms - 150.0 };
                    s.extend([(loaf, 260.0, 120.0, 120.0, 0.26, Hiss), (loaf + 170.0, 300.0, 160.0, 80.0, 0.14, Hiss)]);
                }
                Part::Roast => s.extend([(ms - 400.0, 300.0, 700.0, 500.0, 0.12, Hiss), (ms, 300.0, 90.0, 180.0, 0.3, Hiss)]),
                Part::Drum => s.extend(upto(((7.0 - a) / 0.42).floor()).map(|i| (ms + 300.0 + i * 420.0, 130.0, 90.0, 120.0, 0.12, Sine))),
                Part::Jingle => s.extend(upto(4.0).map(|i| (ms + i * 105.0, 5200.0, 4800.0, 60.0, 0.06, Hiss))),
                Part::Pan => s.push((ms, 3600.0, 2800.0, 700.0, 0.07, Hiss)),
                _ => {}
            }
        }
        if many == 1 {
            s.extend([(1500.0, 300.0, 700.0, 500.0, 0.12, Hiss), (2000.0, 300.0, 90.0, 180.0, 0.3, Hiss)]);
        }
        s.extend([(7100.0, 300.0, 700.0, 260.0, 0.12, Sine), (TOAST * 1000.0, 1700.0, 1650.0, 200.0, 0.2, Square), (TOAST * 1000.0, 900.0, 200.0, 260.0, 0.3, Hiss)]);
        for (i, n) in [392.0, 392.0, 494.0, 587.0, 494.0, 440.0, 392.0, 0.0, 440.0, 494.0, 587.0, 392.0].iter().enumerate().filter(|n| *n.1 > 0.0) {
            let ms = (SING + i as f64 * BEAT / 2.0) * 1000.0;
            s.extend([(ms, *n, *n, BEAT * 430.0, 0.13, Square), (ms, n * 0.75, n * 0.75, BEAT * 430.0, 0.07, Sine)]);
        }
        for (i, n) in [196.0, 196.0, 247.0, 196.0, 220.0, 196.0].iter().enumerate() {
            let ms = (SING + i as f64 * BEAT) * 1000.0;
            s.extend([(ms, n / 2.0, n / 2.4, 140.0, 0.22, Sine), (ms, 200.0, 120.0, 60.0, 0.18, Hiss)]);
        }
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, k, part, at, alone) = (n.t, i as f64, parts(w.n)[i], turn(i, w.n), w.n == 1);
        let got = cl(brought(t, at));
        let mut b = Pair { y: either(upstairs(w, i), 36.0, 28.0), ..SMALL };
        match part {
            Part::Horn => {
                let from = if alone { keys(t, &[(1.2, 4.0), (1.8, -10.0), (2.6, -6.0), (3.1, 4.0), (4.2, -9.0)]) } else { -10.0 };
                b.x = mix(from, -24.0, ease((t - 7.05) / 0.4));
                b.y = if alone { 26.0 } else { b.y };
            }
            Part::Roast => b.x = mix(4.0, -10.0, got),
            Part::Lute => b.y += 2.0,
            // (half shut as it plays, and a little less so for a breath where it may have to wait)
            Part::Pipe => b.open = mix(1.0, 0.5 + waits(w.n).iter().map(|a| 0.07 * hill(t, a - 0.25, a + 0.25)).sum::<f64>(), got),
            Part::Bread => b.y = 38.0,
            Part::Pan => b.x = -20.0 * got,
            Part::Jingle => b.x = -14.0 * got,
            Part::Drum => {}
        }
        let (mut e, on) = from_rest(b, t, END);
        if t < 7.0 {
            // everyone looks at the one whose turn it is
            for q in (0..w.n).filter(|q| *q != i) {
                e.x += on * side(w.cells[q].0 - w.cells[i].0) * 5.0 * hill(t, turn(q, w.n) - 0.35, turn(q, w.n) + 0.6);
            }
        }
        e.x += on * (sway(t) * either(part == Part::Horn, 6.0, 7.0) + 1.6 * (t * 1.3 + k).sin());
        e.y += on * (-6.0 * bob(t) + 4.0 * hill(t, at - 0.45, at) - 8.0 * bump(t, at - 0.02, at + 0.5) - 6.0 * bump(t, TOAST - 0.25, TOAST + 0.25) + 1.5 * (t * 1.9 + k * 2.0).sin());
        match part {
            Part::Drum if t > at + 0.3 => e.y += on * 3.0 * drumming(t, at),
            Part::Lute if t > at => e.x += on * 3.0 * (t * 3.7).sin(),
            Part::Roast => e.open *= 1.0 - 0.35 * on * bump(t, at + 0.6, at + 1.4),
            Part::Pan => e.y -= on * 6.0 * (PI * cl(tossing(t, at))).sin(),
            _ => {}
        }
        for a in [1.2 + k * 0.19, at + 0.05, TOAST - 0.02 + k * 0.02] {
            e.blink(t, a);
        }
        if part != Part::Pipe {
            e.joyful(t, at + 0.35, at + 1.3, 3.0);
        }
        e.joyful(t, if matches!(part, Part::Roast | Part::Pipe) { 10.2 } else { 7.55 + k * 0.04 }, END - 0.35, 0.0);
        e
    }
    fn hall(x: &mut Px, w: &World) {
        let (wide, high) = (w.w, w.h);
        for i in upto(wide / 6.0) {
            x.rect(i * 6.0, 0.0, 6.0, high, either(each(i, 2.0), 0x442A1E, 0x4C3022));
            x.rect(i * 6.0, 0.0, 1.0, high, 0x2A1811);
        }
        let mut beams = |y: f64, h: f64, x0: f64, x1: f64| {
            for (k, c) in [0x7A5030, 0x66422A, 0x543524].iter().enumerate() {
                let (mid, k) = ((x0 + x1) / 2.0, k as f64 * 4.0);
                x.line_by(mid, y - 6.0 + k, x0 - 2.0, y + h + k, *c, 3.0);
                x.line_by(mid, y - 6.0 + k, x1 + 2.0, y + h + k, *c, 3.0);
            }
        };
        if w.chat {
            let y = w.cells[0].1;
            beams(2.0, y * 0.55, 0.0, wide);
            x.rect(0.0, r(y * 0.42), wide, 4.0, 0x7A5030);
            x.rect(0.0, r(y * 0.42), wide, 1.0, 0xB07A4A);
            return;
        }
        for a in upto(wide / 80.0).map(|i| i * 80.0) {
            beams(either(w.two, 0.0, 2.0), 16.0, a, a + 80.0);
            if w.two {
                beams(82.0, 12.0, a, a + 80.0);
            }
        }
        for (a, b) in &w.cells {
            x.rect(*a, *b, 3.0, 80.0, 0x7A5030);
            x.rect(*a, *b, 1.0, 80.0, 0xB07A4A);
        }
    }
    fn fire(x: &mut Px, px: f64, y: f64, c: f64, lit: f64, s: f64) {
        x.glow(px, y - 4.0, r((7.0 + 9.0 * lit.min(1.2)) * s + (c * 8.0 + px).sin()) as i32, 0xFF9A3C, 0.85);
        x.rect(px - 5.0 * s, y, 11.0 * s, 3.0, 0x2A2A36);
        for i in upto(8.0 * s + 0.01).map(|i| i - 4.0 * s) {
            let h = ((10.0 * s - i.abs() * 1.4 + 3.0 * rnd(i + px + 9.0) + 2.0 * (c * (9.0 + i.abs() % 4.0) + i * 2.0 + px).sin()) * lit).max(1.0);
            for (k, col) in [(1.0, 0xF2702A), (0.65, 0xFFC23C), (0.3, PALE_GOLD)] {
                x.rect(px + i, y - h * k, 1.0, h * k, col);
            }
        }
    }
    /// The ring of fires that hangs in the tall hall, and shields on its walls.
    fn chandelier(x: &mut Px, w: &World, t: f64, c: f64, lit: f64) {
        let (wide, foot, alone) = (w.w, w.cells[0].1, w.n == 1);
        let s = if alone { 1.0 } else { 1.7 * (wide / 240.0).max(1.0).sqrt() };
        let (y, px) = (foot * 0.62 + r(2.0 * bob(t)), wide / 2.0 + (1.5 * (c * 1.1).sin() + 4.0 * sway(t)) * s);
        for q in [-1.0, 1.0] {
            x.line(wide / 2.0, 0.0, px + q * 30.0 * s, y + 3.0, 0x8D96AA);
        }
        for i in upto(5.0) {
            fire(x, r(px + (i - 2.0) * 14.0 * s), y - 1.0, c, lit, s * 1.15);
        }
        for (h, rad, tall, col) in [(5.0, 37.0, 5.0, INK), (4.0, 36.0, 4.0, 0x7E879C), (3.0, 34.0, 2.6, 0x4A5068)] {
            x.oval(px, y + h * s, rad * s, tall * s, col);
        }
        for i in upto(7.0) {
            x.rect(px + (i - 3.0) * 10.0 * s, y + 6.4 * s, 2.0 * s, 2.0 * s, BRASS);
        }
        for i in 0..if alone { 2 } else { 4 } {
            let (q, k) = (either(i % 2 == 1, 1.0, -1.0), i as f64);
            let p = shield(either(alone, 10.0, 17.0), HALL_SHIELDS[i], 0.2);
            let y = if i > 1 { r(foot * 0.85) } else { r(foot * 0.42) + either(alone, 18.0, 26.0) };
            turned(x, &p, (wide / 2.0 + q * (wide / 2.0 - 18.0), y), p.at, 0.2 * jolt(t, TOAST, 1.0, 1.6) * (t * 14.0 + k).sin() + 0.06 * sway(t));
        }
        for i in upto(14.0) {
            let u = (c * 0.25 + rnd(i)) % 1.0;
            x.dot(px + (rnd(i + 4.0) - 0.5) * 70.0 * s + 4.0 * (c + i).sin(), y - 6.0 - u * y * 0.8, if u < 0.5 { 0xFFC94A } else { 0xC2502A });
        }
    }
    /// Two friends come in at the sides when there's only one at the table.
    fn friends(x: &mut Px, (a, b): Spot, t: f64) {
        for (z, (px, coat, hair, q)) in [(a + 8.0, 0x8A3E3A, 0xC8A050, -1.0), (a + 73.0, 0x3E5E8A, 0xB0582E, 1.0)].into_iter().enumerate() {
            let k = ease((t - 6.0 - z as f64 * 0.15) / 0.6);
            if k <= 0.0 {
                continue;
            }
            let step = if k < 1.0 { (t * 14.0).sin().abs() } else { 0.0 };
            let (px, y, mug) = (px + q * 22.0 * (1.0 - k) + 1.6 * sway(t), b + 42.0 - step * 2.0 - 2.0 * bob(t) - 3.0 * bump(t, TOAST - 0.2, TOAST + 0.3), ease((t - 7.1) / 0.3));
            x.rect(px - 6.0, y + 6.0, 13.0, 34.0, coat);
            x.disc(px, y, 6.0, 0x171326);
            x.oval(px, y - 3.0, 6.5, 4.0, 0x7E879C);
            x.rect(px - 6.0, y - 2.0, 13.0, 1.0, 0xC79A4A);
            x.oval(px, y + 6.0, 5.0, 4.0, hair);
            if singing(t) > 0.3 && (beats(t) * TAU + z as f64).sin() > -0.3 {
                x.oval(px, y + 6.0, 2.0, 1.5, INK);
            }
            for s in [-3.0, 3.0] {
                if t > 7.2 { x.rect(px + s - 1.0, y, 2.0, 1.0, PURE) } else { x.rect(px + s - 1.0, y - 1.0, 2.0, 3.0, PURE) }
            }
            if mug > 0.0 {
                let (hx, hy) = (px - q * 9.0, y + 10.0 - 15.0 * mug);
                x.line_by(px - q * 6.0, y + 10.0, hx, hy, coat, 4.0);
                x.rect(hx - 2.0, hy - 7.0, 5.0, 6.0, 0xC9A05A);
                x.rect(hx - 3.0, hy - 9.0, 7.0, 3.0, 0xFFF6E0);
            }
        }
    }
    fn loaf(f: &mut Px, x: f64, y: f64, rad: f64) {
        f.oval(x, y + 1.0, rad, rad * 0.57, 0x6A3E1E);
        f.oval(x, y, rad - 1.0, rad * 0.45, 0xD09A5A);
        for i in upto(3.0) {
            f.rect(x - rad * 0.6 + i * rad * 0.45, y - 2.0, 1.0, 2.0, 0xF6DDA8);
        }
    }
    fn roast() -> Rc<Pic> {
        pic("longship roast", 44, 22, (18.0, 16.0), |f| {
            f.oval(0.0, 4.0, 16.0, 3.0, 0x4A505E);
            f.oval(0.0, 3.0, 15.0, 2.4, 0x9AA4B8);
            f.oval(0.0, -2.0, 12.0, 7.5, 0x5A2814);
            f.oval(0.0, -2.5, 11.0, 6.5, 0xA8562A);
            f.oval(-3.0, -5.0, 5.0, 2.4, 0xD98A4A);
            f.rect(-5.0, -7.0, 3.0, 1.0, 0xFFD8A0);
            f.line_by(10.0, -5.0, 16.0, -8.0, 0xF4EAD8, 2.0);
            f.disc(17.0, -9.0, 2.0, 0xF4EAD8);
            for q in [-11.0, 11.0] {
                f.disc(q, 2.0, 2.4, 0x5FAF4F);
            }
        })
    }
    /// How far up a drumstick on this side is.
    fn stick(c: f64, on: bool, side: f64) -> f64 {
        if on { ((beats(c) + either(side > 0.0, 0.5, 0.0)).rem_euclid(1.0) * 2.0 - 1.0).abs().powi(2) } else { 1.0 }
    }
    fn sticks(f: &mut Px, (cx, cy): Spot, skin: f64, c: f64, on: bool, m: &Mate) {
        for s in [-1.0, 1.0] {
            let k = stick(c, on, s);
            let hand = (cx + s * 25.0, skin - 7.0 - 8.0 * k);
            limb(f, (cx + s * 15.0, cy + 23.0), hand, m.coat, 6.0);
            f.line_by(hand.0, hand.1, cx + s * 8.0, skin - 6.0 - 9.0 * k, 0xE0AA6C, 2.0);
            f.disc(cx + s * 8.0, skin - 7.0 - 9.0 * k, 2.4, 0xC23A3A);
            fist(f, hand.0, hand.1, 3.2);
        }
    }
    /// The horn: the jug fills it, and then it's raised.
    #[allow(clippy::too_many_arguments)]
    fn horn_part(x: &mut Px, f: &mut Px, eyes: Spot, (a, b): Spot, m: &Mate, t: f64, c: f64, at: f64, mouth: f64, swing: f64) {
        let ((cx, cy), down) = (eyes, 1.0 - brought(t, at));
        let (up, full, by) = (ease((t - 7.05) / 0.4), cl((t - at - 0.45) / 0.7), 3.0 * sway(t));
        let (hx, hy) = (mix(a + 61.0, cx + 30.0, up) + by, mix(b + 49.0 + 34.0 * down, cy - 13.0, up) - 4.0 * bump(t, TOAST - 0.15, TOAST + 0.35));
        let elbow = (mix(cx + 22.0, cx + 28.0, up) + by, mix(cy + 27.0 + 26.0 * down, hy + 16.0, up));
        let there = t > at - 0.1;
        if there {
            limb(f, (cx + 16.0, cy + 22.0), elbow, m.coat, 7.0);
        }
        warrior(x, f, eyes, m, mouth, swing);
        if there {
            drinking_horn(f, hx, hy, up);
            fist(f, elbow.0, elbow.1, 4.0);
            if full > 0.5 {
                for z in upto(9.0) {
                    f.disc(hx - 6.0 + z * 1.6, hy - 3.0 - 3.0 * (full - 0.5) * 2.0 * rnd(z + (c * 6.0).floor()), 2.4, either(each(z, 2.0), PURE, 0xFFF6E0));
                }
            }
        }
        if t > at + 0.2 && t < at + 1.75 {
            let k = keys(t, &[(at + 0.2, 0.0), (at + 0.5, 1.0), (at + 1.3, 1.0), (at + 1.7, 0.0)]);
            let jug = pic("longship jug", 22, 24, (0.0, 0.0), |q| {
                q.plate(10.0, 2.0, &[(-5.0, 0.0), (5.0, 0.0), (5.0, 4.0), (8.0, 9.0), (8.0, 16.0), (5.0, 20.0), (-5.0, 20.0), (-8.0, 16.0), (-8.0, 9.0), (-5.0, 4.0)], &tones(0x8A5A3C));
                q.ring_by(18.0, 11.0, (3.4, 5.0), 0x5A3420, 2.0);
                q.rect(4.0, 11.0, 13.0, 2.0, BRASS);
            });
            let y = mix(b - 20.0, b + 29.0, k);
            turned(f, &jug, (hx + 14.0, y), (10.0, 12.0), -1.25 * keys(t, &[(at + 0.4, 0.0), (at + 0.6, 1.0), (at + 1.25, 1.0), (at + 1.4, 0.0)]));
            if t > at + 0.6 && t < at + 1.25 {
                for z in upto(hy - 3.0 - y - 4.0).map(|z| z + y + 4.0) {
                    f.rect(hx + 1.5 + 0.8 * (z * 0.6 - c * 30.0).sin(), z, 2.0, 1.0, either(each(z.floor(), 3.0), 0xFFE9A0, 0xF2C04C));
                }
            }
        }
        f.burst(t, TOAST, (hx, hy - 6.0), 50, 50.0, &[PURE, 0xFFF6E0, 0xF2C04C], 1.0, 70.0, 9.0);
        for z in upto(6.0) {
            f.burst(t, SING + BEAT * (z + 0.5), (hx, hy - 6.0), 11, 34.0, &[PURE, 0xFFF6E0], 0.6, 70.0, z * 13.0);
        }
    }
    fn lute_part(f: &mut Px, (cx, cy): Spot, m: &Mate, k: f64, playing: f64, c: f64) {
        let (px, y, strum) = (cx - 6.0, cy + 27.0 + 34.0 * (1.0 - k), playing * (c * 15.0).sin());
        f.line_by(px, y, px + 34.0, y - 22.0, DARK_WOOD, 5.0);
        f.line_by(px, y, px + 34.0, y - 22.0, WOOD, 3.0);
        f.oval(px, y, 11.0, 9.0, DARK_WOOD);
        f.oval(px, y, 10.0, 8.0, 0xC07A3A);
        f.oval(px - 2.0, y - 2.0, 7.0, 5.0, 0xE0A258);
        f.disc(px + 1.0, y - 1.0, 3.0, DARK_WOOD);
        f.line(px - 6.0, y + 4.0, px + 32.0, y - 21.0, 0xFFF6E0);
        limb(f, (cx - 15.0, cy + 22.0), (px - 10.0, y + 2.0 + strum), m.coat, 5.0);
        fist(f, px - 1.0 + strum, y + 1.0 + strum * 2.4, 3.6);
        let fret = 3.0 * side((c * 3.1).sin()) * k;
        fist(f, px + 26.0 - fret * 0.9, y - 17.0 + fret * 0.6, 3.4);
    }
    fn pipe_part(f: &mut Px, (cx, cy): Spot, m: &Mate, k: f64, c: f64) {
        let y = cy + 22.0 * (1.0 - k);
        f.line_by(cx - 2.0, y + 14.0, cx + 26.0, y + 20.0, DARK_WOOD, 4.0);
        f.line_by(cx - 2.0, y + 14.0, cx + 26.0, y + 20.0, 0xE0AA6C, 2.0);
        for z in upto(4.0) {
            f.dot(cx + 7.0 + z * 4.0, y + 15.0 + z, INK);
        }
        for s in [-1.0, 1.0] {
            let play = s * (c * 15.0).sin() * k;
            limb(f, (cx + s * 15.0, cy + 26.0), (cx + 10.0 + s * 4.0, y + 21.0), m.coat, 5.0);
            fist(f, cx + 10.0 + s * 5.0 + play * 0.6, y + 19.0 + play * 0.8, 3.0);
        }
    }
    /// A hoop with little bells, shaken overhead.
    fn jingle_part(f: &mut Px, (cx, cy): Spot, m: &Mate, k: f64, c: f64) {
        let shake = (c * 14.0).sin() * k;
        let (px, y) = (cx + 26.0 + shake, mix(cy + 40.0, cy - 8.0, k));
        f.ring_by(px, y, (7.0, 7.0), DARK_WOOD, 4.0);
        f.ring_by(px, y, (7.0, 7.0), 0xD8A066, 2.0);
        for i in upto(6.0) {
            let (s, z) = (i / 6.0 * TAU + 0.3 * shake).sin_cos();
            f.disc(px + z * 7.0, y + s * 7.0, 1.8, either(shake > 0.6, PALE_GOLD, BRASS));
        }
        arm(f, (cx + 15.0, cy + 24.0), (cx + 24.0, y + 23.0), (px, y + 9.0), m.coat, 3.4);
    }
    fn bread_part(x: &mut Px, f: &mut Px, (cx, cy): Spot, b: f64, m: &Mate, t: f64, c: f64, at: f64) {
        let k = brought(t, at);
        if k <= 0.02 {
            return;
        }
        let (down, by) = (36.0 * (1.0 - k) + 1.2 * (c * 2.6).sin() - 3.0 * bob(t), 1.5 * sway(t));
        for z in [-1.0, 1.0] {
            limb(f, (cx + z * 15.0, cy + 20.0), (cx + z * 22.0 + by, b + 23.0 + down), m.coat, 6.0);
        }
        // (it comes up from behind them)
        let p = if k < 0.93 && t < at + 0.4 { &mut *x } else { &mut *f };
        p.rect(cx - 24.0 + by, b + 18.0 + down, 48.0, 3.0, WOOD);
        p.rect(cx - 24.0 + by, b + 18.0 + down, 48.0, 1.0, 0xD8A066);
        for (z, (px, y)) in [(-14.0, 14.0), (1.0, 14.0), (15.0, 14.0), (-6.0, 8.0), (8.0, 8.0)].into_iter().enumerate() {
            let z = z as f64;
            let hop = either(t > at + 0.3, 6.0 * bump(t, at + 0.35 + z * 0.04, at + 0.7 + z * 0.04), 0.0) + 7.0 * bump(t, TOAST + z * 0.03, TOAST + 0.4 + z * 0.03);
            loaf(p, cx + px + by, b + y + down - hop, 8.0);
        }
        for z in [-1.0, 1.0] {
            fist(f, cx + z * 22.0 + by, b + 21.0 + down, 3.4);
        }
    }
    fn drum(f: &mut Px, cx: f64, y: f64, w: f64, high: f64, skin: f64) {
        let sides: [Spot; 4] = [(-w + 1.0, skin), (w - 1.0, skin), (w - 1.0 - either(w > 16.0, 3.0, 2.0), high), (-w + 1.0 + either(w > 16.0, 3.0, 2.0), high)];
        f.plate(cx, y, &sides, &tones(0xA84A3A));
    }
    fn note(f: &mut Px, a: f64, b: f64, c: C) {
        for (x, y, w, h) in [(0.0, 5.0, 3.0, 2.0), (2.0, 0.0, 1.0, 6.0), (2.0, 0.0, 4.0, 2.0), (5.0, 0.0, 1.0, 5.0), (4.0, 4.0, 2.0, 2.0)] {
            f.rect(a + x, b + y, w, h, c);
        }
    }
    /// Bread that's thrown onto the table, and bounces.
    fn thrown(f: &mut Px, t: f64, at: f64, (x, y): Spot, from: f64, rattle: f64, rad: f64, seed: f64) {
        let u = cl((t - at) / 0.45);
        if u <= 0.0 {
            return;
        }
        let land = at + 0.45;
        let h = if u < 1.0 { 22.0 * (PI * u).sin() } else { 4.0 * ((t - land) * 13.0).sin().abs() * jolt(t, land, 1.0, 7.0) };
        loaf(f, mix(x + 44.0, x, u), mix(from, y, u) - h + rattle, rad);
        f.burst(t, land, (x, y), 10, 24.0, &[0xF6DDA8, 0xD09A5A], 0.5, 70.0, seed);
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, many, wide, foot) = (n.t, n.c, w.n, w.w, w.cells[w.n - 1].1);
        let (part, song, alone) = (parts(many), singing(t), many == 1);
        let lit = 0.45 + 0.55 * ease((t - 1.2) / 4.0) + 0.8 * jolt(t, TOAST, 1.0, 3.0);
        let thump = -r(2.5 * bump(t, TOAST, TOAST + 0.25) + 1.5 * song * (beats(t) * TAU).cos().max(0.0).powi(6));
        if w.chat {
            // (so much of it is plain boards that it's quicker to draw it than to copy it)
            hall(x, w);
            chandelier(x, w, t, c, lit);
        } else {
            x.stamp(&pic(&format!("longship hall {}", w.n), wide as i32, w.h as i32, (0.0, 0.0), |x| hall(x, w)), 0.0, 0.0);
            for (i, (a, b)) in w.cells.iter().enumerate() {
                fire(x, a + either(i % 2 == 1, 12.0, 68.0), b + 22.0, c, lit, 1.0);
            }
        }
        if alone {
            friends(x, w.cells[0], t);
        }
        for (i, eyes) in mid.iter().enumerate() {
            let ((cx, cy), at, m, (a, b)) = (*eyes, turn(i, many), who(if alone { 2 } else { i }), w.cells[i]);
            let k = brought(t, at);
            let there = t > at - 0.1;
            let mouth = most(&[song * (0.35 + 0.65 * bob(t)), 0.7 * hill(t, at, at + 0.7), 0.9 * bump(t, TOAST - 0.35, TOAST + 0.35), keys(t, &[(10.4, 0.0), (10.7, 1.0), (END, 1.0), (END + 0.3, 0.0)])]);
            let swing = 1.2 * sway(t) + (c * 2.0 + i as f64).sin() * 0.6;
            in_cell(w, i, x, f, |x, f| {
                match part[i] {
                    Part::Horn => horn_part(x, f, *eyes, (a, b), m, t, c, at, mouth, swing),
                    Part::Pipe => warrior(x, f, *eyes, m, (0.3 * k).max(0.8 * bump(t, TOAST - 0.3, TOAST + 0.2)), swing),
                    _ => warrior(x, f, *eyes, m, mouth, swing),
                }
                match part[i] {
                    Part::Pipe if there => pipe_part(f, *eyes, m, k, c),
                    Part::Lute if there => lute_part(f, *eyes, m, k, either(t > at + 0.4, 1.0, 0.0), c),
                    Part::Jingle if there => jingle_part(f, *eyes, m, k, c),
                    Part::Pan if there => pan(f, *eyes, m, 30.0 * (1.0 - k), tossing(t, at)),
                    Part::Bread => bread_part(x, f, *eyes, b, m, t, c, at),
                    Part::Roast if there => {
                        let y = cy + 12.0 + 44.0 * (1.0 - k) + if t > at + 0.5 { 1.5 * (c * 3.0).sin() - 3.0 * drumming(t, at) * song } else { 0.0 } - 5.0 * bump(t, TOAST - 0.2, TOAST + 0.3);
                        let px = cx + 25.0 + 2.4 * sway(t);
                        limb(f, (cx + 15.0, cy + 23.0), (px, y), m.coat, 7.0);
                        f.line_by(px, y - 4.0, px, y - 12.0, 0xF4EAD8, 2.0);
                        f.disc(px, y - 3.0, 1.8, 0xF4EAD8);
                        f.oval(px, y - 17.0, 6.0, 7.0, 0x5A2814);
                        f.oval(px, y - 17.0, 5.0, 6.0, 0xB0602E);
                        f.oval(px - 2.0, y - 20.0, 2.0, 2.4, 0xE09A5A);
                        fist(f, px, y - 1.0, 3.6);
                    }
                    Part::Drum if there => {
                        let y = b + 66.0 + 26.0 * (1.0 - k);
                        drum(f, cx, y, 18.0, 16.0, -4.0);
                        for z in upto(7.0).map(|z| z - 3.0) {
                            f.line(cx + z * 5.0, y - 3.0, cx + z * 5.0 + 3.0, y + 14.0, 0xF2C04C);
                        }
                        f.oval(cx, y - 4.0, 18.0, 4.0, INK);
                        f.oval(cx, y - 4.0, 17.0, 3.2, CREAM);
                        if w.two {
                            sticks(f, *eyes, y, c, t > at + 0.4, m);
                        }
                    }
                    _ => {}
                }
                if upstairs(w, i) {
                    f.rect(a, 74.0, 80.0, 6.0, 0x7A4E2C);
                    f.rect(a, 74.0, 80.0, 1.0, 0xD8A066);
                }
            });
        }
        // ---- the long table
        let top = foot + 64.0;
        let table = pic(&format!("longship table {wide}"), wide as i32, 40, (0.0, 0.0), |q| {
            q.rect(0.0, 0.0, wide, 40.0, 0x7A4E2C);
            q.rect(0.0, 0.0, wide, 1.0, 0xE0AA6C);
            q.rect(0.0, 1.0, wide, 1.0, 0xA87040);
            for i in upto(wide * 0.3) {
                q.rect(rnd(i) * wide, 3.0 + rnd(i + 9.0) * 14.0, 5.0 + rnd(i + 3.0) * 8.0, 1.0, 0x5E3A20);
            }
        });
        f.stamp(&table, 0.0, top);
        for i in below(w) {
            let ((a, _), at) = (w.cells[i], if alone { 2.0 } else { turn(i, many) });
            if part[i] == Part::Roast || alone {
                if t > at - 0.55 {
                    let px = a + either(alone, 18.0, 22.0) + keys(t, &[(at - 0.55, -48.0), (at, 3.0), (at + 0.25, 0.0)]);
                    f.with(|f| {
                        f.only(if i == 0 { 0.0 } else { a }, top - 40.0, wide, 60.0);
                        f.stamp(&roast(), px, top + 1.0 + thump);
                        for z in upto(7.0) {
                            let u = (c * 0.55 + z / 7.0) % 1.0;
                            f.rect(px - 11.0 + z * 1.7 - u * 5.0 + 1.5 * (u * 6.0 + z).sin(), top - 12.0 - u * 13.0 + thump, either(u < 0.5, 2.0, 1.0), 1.0, if u < 0.6 { 0xF4E6D8 } else { 0xA89080 });
                        }
                    });
                }
                f.burst(t, at, (a + 30.0, top), 14, 30.0, &[0x5FAF4F, 0xD98A4A, 0xF4EAD8], 0.6, 80.0, 3.0);
            }
            match part[i] {
                Part::Horn if alone => thrown(f, t, 2.75, (a + 52.0, top + 6.0), top - 8.0, thump, 6.0, 7.0),
                Part::Horn => {
                    thrown(f, t, at - 0.6, (a + 16.0, top + 2.0), top - 8.0, thump, 7.0, 5.0);
                    f.oval(a + 66.0, top + 5.0, 6.0, 2.4, 0x4A505E);
                    // an apple that the toast sets rolling
                    let (px, y) = (a + 66.0 - 24.0 * ease((t - TOAST) / 0.7), top + 3.0 + 3.0 * ease((t - TOAST) / 0.7) - 9.0 * (PI * cl((t - TOAST) / 0.55)).sin());
                    f.oval(px, y, 4.5, 3.0, 0xC9463F);
                    f.rect(px - 2.0, y - 2.0, 2.0, 1.0, 0xFFB0A8);
                }
                Part::Bread => {
                    f.oval(a + 20.0, top + 5.0, 8.0, 2.4, 0x9AA4B8);
                    f.oval(a + 20.0, top + 2.0 + thump, 6.0, 3.4, 0xF2C04C);
                }
                Part::Lute | Part::Drum => loaf(f, a + 12.0, top + 6.0 + thump, 6.0),
                Part::Pan => {
                    f.oval(a + 18.0, top + 6.0, 9.0, 2.4, 0x9AA4B8);
                    for (q, h) in [(-4.0, 0.0), (3.0, 0.0), (0.0, -3.0)] {
                        f.oval(a + 18.0 + q, top + 3.0 + h + thump, 3.4, 2.8, PURE);
                    }
                }
                _ => {}
            }
        }
        // (in one row the drum stands on the table)
        if let Some(i) = part.iter().position(|p| *p == Part::Drum).filter(|i| !w.two && t > turn(*i, many) - 0.1) {
            let (cx, at) = (mid[i].0, turn(i, many));
            let y = foot + 58.0 + 26.0 * (1.0 - brought(t, at));
            f.oval(cx, y - 2.0, 16.0, 4.0, INK);
            f.oval(cx, y - 2.0, 15.0, 3.0, CREAM);
            drum(f, cx, y + 2.0, 16.0, 20.0, 0.0);
            for z in upto(5.0).map(|z| z - 2.0) {
                f.line(cx + z * 5.0, y + 3.0, cx + z * 5.0 + 3.0, y + 18.0, 0xF2C04C);
            }
            sticks(f, mid[i], y + 2.0, c, t > at + 0.4, who(i));
        }
        // ---- music from those who play, and then everywhere
        for (i, p) in mid.iter().enumerate().filter(|(i, _)| matches!(part[*i], Part::Lute | Part::Drum | Part::Pipe | Part::Jingle)) {
            let at = turn(i, many) + 0.5;
            for z in upto(3.0).filter(|z| t > at + z * 0.55 && t < SING + 0.4) {
                let u = ((c - at) * 0.6 + z / 3.0) % 1.0;
                note(f, p.0 + (z - 1.0) * 16.0 + 4.0 * (u * 6.0 + z).sin(), p.1 - 22.0 - u * 24.0, NOTES[(i + z as usize) % 4]);
            }
        }
        if song > 0.0 {
            for i in upto(many as f64 * either(w.chat, 3.0, 1.4) + 2.0) {
                let u = ((t - SING) * 0.55 + rnd(i + 2.0)).rem_euclid(1.0);
                if rnd(i + 40.0) > song * 1.02 || t - SING < u * 0.6 {
                    continue;
                }
                let px = 6.0 + rnd(i + 13.0) * (wide - 16.0) + 3.0 * (u * 7.0 + i).sin();
                // (not where there's no window)
                let px = if w.two && top_wide(w) < wide && px > top_wide(w) - 10.0 { px - 80.0 } else { px };
                note(f, px, if w.chat { foot * 0.98 - u * foot * 0.6 } else { 20.0 - u * 24.0 }, NOTES[i as usize % 4]);
            }
        }
        closing(f, w, n, 10.35, "SKAL", (0xFFE9A0, 0x2A1811), (0.5, 0.92));
    }
}
pub use feast::{SCENE as FEAST, TALE as FEAST_TALE};

// ----------------------------------------------------------------------------- shield wall ---

/// A shield each, locked in turn. Two rows make a roof of shields to stand on. The arrows come, and then all push together.
mod shields {
    use super::*;
    const VOLLEY: f64 = 6.7;
    const PUSH: [f64; 3] = [8.7, 9.3, 9.9];
    const END: f64 = 11.5;
    const REST: f64 = 6.25;
    /// the shields of those behind, which close the gaps
    const BEHIND: [Paint; 4] = [(0x5E6E8A, 0xE8D8B0, 0), (CREAM, 0x7A3E8A, 1), (0x4A505E, BRASS, 3), (0x8A3A2E, CREAM, 0)];
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits with the next shield swung back, and when all are locked, before the arrows)
    pub const SCENE: Scene = Scene {
        name: "Shield Wall", cells, few: 1, many: 8, best: 4, len: 12.2, win: 10.95,
        gates: |n| gates(&waits(n), 0.0), rest: REST as f32, bar: (0.2, 6.75),
        label: "SHIELDS", lab: 0xF2C04C, col: |_, _| 0xC23A3A, num: WHITE,
        script: |t, n| quarters(t as f64, &waits(n).iter().map(|a| a + 0.05).collect::<Vec<_>>()) as f32,
        view: |t, n| column(t, n, |i| turn(i, n)), draw: |p, a| show(p, a, &TALE), sound,
    };
    fn turn(i: usize, n: usize) -> f64 {
        if n == 1 { 2.3 } else { spread(i, n, 2.1, 5.8, 0.0) }
    }
    /// The times it waits at, and the last one is where it rests.
    fn waits(n: usize) -> Vec<f64> {
        let mut l: Vec<f64> = if n == 1 {
            vec![1.65, 3.15, 4.65]
        } else {
            let step = turn(1, n) - turn(0, n);
            (0..n - 1).map(|i| turn(i, n) + (step - 0.65).max(0.3)).collect()
        };
        l.push(REST);
        l
    }
    /// When arrow `k` of two hits the shield of `i`.
    fn hit(i: usize, k: usize) -> f64 {
        7.25 + rnd((i * 5 + k * 3 + 2) as f64) * 0.75
    }
    fn pushes(t: f64, from: f64, to: f64) -> f64 {
        PUSH.iter().map(|a| bump(t, a + from, a + to)).sum()
    }
    /// Forward with each push, and leaning back before it.
    fn heave(t: f64) -> f64 {
        pushes(t, -0.12, 0.42)
    }
    fn lean(t: f64) -> f64 {
        pushes(t, -0.32, 0.0)
    }
    fn braced(t: f64) -> f64 {
        keys(t, &[(6.95, 0.0), (7.2, 1.0), (8.1, 1.0), (8.4, 0.0)])
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: Notes = upto(8.0).flat_map(|i| [(700.0 + i * 750.0, 75.0, 55.0, 160.0, 0.2, Sine), (1075.0 + i * 750.0, 75.0, 60.0, 100.0, 0.1, Sine)]).collect();
        let locks: Vec<f64> = if many == 1 { vec![2.3, 3.8, 5.3] } else { (0..many).map(|i| turn(i, many)).collect() };
        for (i, a) in locks.iter().enumerate() {
            let (ms, up) = (a * 1000.0, 2f64.powf(i as f64 * 0.7 / locks.len() as f64));
            s.extend([(ms - 350.0, 200.0, 420.0, 300.0, 0.1, Hiss), (ms, 500.0, 90.0, 220.0, 0.38, Hiss), (ms, 160.0, 70.0, 260.0, 0.3, Sine), (ms + 20.0, 880.0 * up, 860.0 * up, 260.0, 0.12, Square)]);
        }
        s.extend([(6400.0, 147.0, 147.0, 600.0, 0.2, Square), (6400.0, 220.0, 220.0, 600.0, 0.12, Sine), (VOLLEY * 1000.0, 700.0, 1500.0, 600.0, 0.2, Hiss)]);
        for i in 0..(many * 2).min(10) {
            let (ms, k) = (hit(i / 2, i % 2) * 1000.0, i as f64);
            s.extend([(ms, 700.0 - k * 20.0, 120.0, 90.0, 0.28, Hiss), (ms, 240.0 + k * 14.0, 120.0, 80.0, 0.18, Square)]);
        }
        for (i, a) in PUSH.iter().enumerate() {
            s.extend([(a * 1000.0, 120.0 + i as f64 * 12.0, 90.0, 380.0, 0.24, Square), (a * 1000.0, 380.0, 150.0, 360.0, 0.32, Hiss), (a * 1000.0, 70.0, 45.0, 340.0, 0.34, Sine)]);
        }
        s.extend(tune(10.3, &[294.0, 294.0, 392.0, 0.0, 440.0, 392.0, 587.0], 0.13, 100.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, k, at) = (n.t, i as f64, turn(i, w.n));
        let (locked, push, brace) = (ease((t - at + 0.15) / 0.3), heave(t), braced(t));
        let y = if upstairs(w, i) { 18.0 } else if w.chat { 6.0 } else { 12.0 + (i % 2) as f64 * 3.0 };
        let (mut e, on) = from_rest(Pair { size: 0.52, x: either(i % 2 == 1, -5.0, 5.0), y, open: 1.0 - 0.22 * locked, ..EYES }, t, END);
        e.y += on * (5.0 * (1.0 - locked) - 9.0 * bump(t, at - 0.55, at - 0.03) + 8.0 * bump(t, at - 0.03, at + 0.4) + 15.0 * brace + 5.0 * push + 4.0 * lean(t) + 2.0 * (t * 2.0 + k * 1.4).sin() * (1.0 - 0.6 * locked));
        e.x += on * (keys(t, &[(6.3, 0.0), (6.7, 8.0), (8.2, 8.0), (8.4, 0.0)]) * (0.6 + 0.4 * (1.0 - k / w.n as f64)) + 10.0 * push - 6.0 * lean(t) + 2.0 * (t * 1.3 + k).sin());
        if t < 6.3 {
            // they look at the one whose turn it is
            for q in (0..w.n).filter(|q| w.cells[*q].0 != w.cells[i].0) {
                e.x += on * (w.cells[q].0 - w.cells[i].0).signum() * 5.0 * hill(t, turn(q, w.n) - 0.3, turn(q, w.n) + 0.5);
            }
        }
        if w.n == 1 {
            e.x += on * 9.0 * (hill(t, 4.9, 5.9) - hill(t, 3.4, 4.4));
        }
        e.open *= 1.0 - 0.5 * brace * on;
        e.y -= on * 8.0 * hill(t, 6.3, 7.0);
        e.size *= 1.0 + 0.12 * on * hill(t, 6.3, 7.1);
        e.blink(t, at);
        e.blink(t, 1.2 + k * 0.17);
        for a in [hit(i, 0), hit(i, 1)] {
            e.open *= 1.0 - 0.7 * bump(t, a, a + 0.2);
        }
        e.joyful(t, 10.45 + k * 0.05, END - 0.35, 6.0);
        e
    }
    fn banner(x: &mut Px, px: f64, y: f64, s: f64, c: C, clock: f64) {
        let high = 20.0 * s;
        x.line_by(px, y - 2.0, px, y + high * 3.0, 0x5A3A24, 2.0);
        for i in upto(20.0 * s) {
            let u = i / s;
            let wave = r(((u * 0.4 - clock * 5.0).sin() * u * 0.12 + (u * 0.35 - clock * 3.2).sin()) * s);
            for j in upto(high) {
                let v = j / s;
                if u < 20.0 - ((v - 13.0) * 2.0).max(0.0) {
                    let chevron = |a: f64| (v - a - (u - 9.0).abs() * 0.7).abs() < 1.6;
                    x.dot(px + 1.0 + i, y + j + wave, if chevron(4.0) || chevron(10.0) { CREAM } else { c });
                }
            }
        }
    }
    fn arrow_in(f: &mut Px, x: f64, y: f64, long: f64, c: C) {
        f.line_by(x, y, x + long, y - long * 0.62, 0x2A1A12, 3.0);
        f.line(x, y, x + long, y - long * 0.62, 0xD8B080);
        for k in upto(3.0) {
            let (px, py) = (x + long - k * 2.0, y - long * 0.62 + k * 1.2);
            f.rect(px, py - 3.0, 2.0, 3.0, c);
            f.rect(px + 1.0, py + 1.0, 2.0, 2.0, c);
        }
    }
    /// A shield that's slammed into its place from below.
    fn slam(f: &mut Px, t: f64, x: f64, y: f64, at: f64, p: &Pic) {
        let k = ease((t - at + 0.16) / 0.18);
        if k > 0.0 {
            f.stamp(p, x + 3.0 * heave(t), y + 36.0 * (1.0 - k) - 3.5 * braced(t) + 2.0 * bump(t, at, at + 0.25));
        }
    }
    /// The shields of `many` side by side, the first of them `first`: loose, swung back, slammed into the wall. Those between
    /// two follow.
    #[allow(clippy::too_many_arguments)]
    fn wall(f: &mut Px, w: &World, t: f64, c: f64, mid: &[Spot], left: f64, y: f64, first: usize, many: usize) {
        let (at, push) = (|k: usize| turn(first + k, w.n), heave(t));
        for k in 0..=many {
            let (when, by) = if w.n == 1 { ([3.8, 5.3][k], [-1.0, 1.0][k]) } else if k == 0 { (at(0) + 0.2, -1.0) } else if k == many { (at(many - 1) + 0.3, 1.0) } else { (at(k) + 0.12, 2.0) };
            slam(f, t, left + k as f64 * 80.0 + by, y - 8.0, when, &shield(20.0, BEHIND[(k + first) % 4], 0.2));
        }
        for k in 0..many {
            let (i, a, seat) = (first + k, at(k), left + k as f64 * 80.0 + 41.0);
            let (shut, back, s) = (if t < a - 0.13 { 0.0 } else { cl((t - a + 0.13) / 0.13).powi(2) }, bump(t, a - 0.6, a + 0.05), either(i % 2 == 1, -12.0, 13.0));
            let (cx, cy) = mid[i];
            let px = mix(cx + s, seat, shut) + 4.0 * push + 5.0 * s.signum() * back - 2.0 * lean(t);
            let py = mix(cy + 27.0 + 1.2 * (c * 2.0 + i as f64).sin(), y, shut) - 4.0 * back - 5.0 * braced(t) + 2.5 * bump(t, a, a + 0.3);
            f.stamp(&shield(either(shut < 0.5, 20.0, 24.0), SHIELDS_OF[i % 8], 0.15), px, py);
            if t >= a && t < a + 0.2 {
                for z in [-24.0, 24.0] {
                    f.spark(seat + z, y - 12.0, r(9.0 * (1.0 - (t - a) / 0.2)), PALE_GOLD);
                }
            }
            f.burst(t, a, (seat, y), 26, 50.0, &[PALE_GOLD, GOLD, 0xC9D0DE], 0.6, 60.0, i as f64 * 13.0);
            for z in [-18.0, 18.0] {
                f.steam(t, a, (seat, y + 3.0), (z, -6.0), 0.8, 7, [0xA89A84, 0x7E7056], i as f64 + either(z > 0.0, 4.0, 0.0));
            }
        }
    }
    /// The two arrows that hit the shield of `i`, and drop out of it at the end.
    fn arrows(f: &mut Px, w: &World, t: f64, i: usize) {
        let ((a, b), n) = (w.cells[i], i as f64);
        for k in 0..2 {
            let (at, z) = (hit(i, k), k as f64);
            let (x, y) = (a + either(k == 1, 62.0, 22.0) + rnd(n + z) * 8.0, b + either(k == 1, 66.0, 72.0) - rnd(n * 3.0 + z) * 4.0);
            let (long, c, u) = (11.0 + rnd(n + z * 5.0) * 3.0, if (i + k) % 2 == 1 { 0xFF8A6A } else { PURE }, (t - at + 0.45) / 0.45);
            if u < 0.0 {
                continue;
            }
            if u < 1.0 {
                arrow_in(f, x + (1.0 - u) * 130.0, y - (1.0 - u) * 81.0 - 12.0 * (PI * u).sin(), long, c);
                continue;
            }
            let (still, out) = (y - 5.0 * braced(t), ease((t - 10.75 - z * 0.12) / 0.45));
            if out < 1.0 {
                arrow_in(f, x + 4.0 * heave(t), still + jolt(t, at, 1.6, 9.0) * ((t - at) * 60.0).sin() + 24.0 * out * out, long, c);
            }
            if t < at + 0.14 {
                f.spark(x, still, r(6.0 * (1.0 - (t - at) / 0.14)), PALE_GOLD);
            }
            f.burst(t, at, (x, y), 9, 28.0, &[0xD8B080, CREAM], 0.45, 70.0, n * 7.0 + z);
        }
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, many, wide, high, foot) = (n.t, n.c, w.n, w.w, w.h, w.cells[w.n - 1].1);
        let (far, alone, top) = (foot + 48.0, many == 1, top_wide(w));
        let (big, red, walked, push) = (w.chat || w.two, ease((t - 3.6) / 2.6), PUSH.iter().map(|a| ease((t - a) / 0.32)).sum::<f64>() * 13.0, heave(t));
        // ---- a grey day that turns red
        let sky: Vec<C> = [(0x5E7C9C, 0x201C34), (0x6E8CA8, 0x2A2438), (0x8FA8BC, 0x4A3048), (0xB0C2CC, 0x7A3E4A), (0xCED8DA, 0xB05A48), (0xE8E6DA, 0xE88A4E)].iter().map(|q| blend(q.0, q.1, red)).collect();
        x.bands(wide, 0.0, far + 4.0, &sky[usize::from(!big)..]);
        let rad = if w.chat { either(alone, 16.0, 30.0) } else { either(w.two, 18.0, 9.0) };
        let sx = if w.chat { wide * 0.5 } else if w.two { 80.0 } else if alone { 62.0 } else { wide * 0.72 };
        let sy = if w.chat { foot - either(alone, 14.0, 20.0) } else { either(w.two, 34.0, 26.0) } - 14.0 * (1.0 - red) * either(big, 1.4, 0.8);
        let sun = blend(0xFFF9E8, 0xFFB060, red);
        x.glow(sx, sy, r(rad * 2.0) as i32, sun, 0.7);
        x.disc(sx, sy, rad, sun);
        x.disc(sx - rad * 0.1, sy - rad * 0.1, rad * 0.86, blend(PURE, 0xFFD08A, red));
        for i in upto(wide * high / 6000.0 + 1.0) {
            cloud(x, (rnd(i + 4.0) * wide - c * 3.0).rem_euclid(wide + 50.0) - 40.0, 4.0 + rnd(i + 31.0) * (far - 34.0), 18.0 + rnd(i) * 24.0, blend(0xE8EEF0, 0x3A2A40, red), blend(0xF6F8F8, 0x5A3A4A, red));
        }
        let land = |red: bool| pic(&format!("longship field {wide} {red}"), wide as i32 + 60, 114, (0.0, 0.0), |q| {
            let w = wide + 60.0;
            hills(q, w, 54.0, 22.0, if red { 0x5A3448 } else { 0x8296A0 }, 4.0, (!red).then_some(0xF2F4F2));
            hills(q, w, 56.0, 10.0, if red { 0x3E2838 } else { 0x5E7A6A }, 11.0, None);
            q.rect(0.0, 54.0, w, 60.0, if red { 0x3A2A2C } else { 0x5A7A50 });
            for i in upto(wide) {
                q.rect(rnd(i) * w, 55.0 + rnd(i + 30.0) * 30.0, 1.0, 2.0, if red { 0x5E4438 } else { 0x86A464 });
            }
        });
        lay(x, &land(false), -walked, far - 54.0, under(red));
        lay(x, &land(true), -walked, far - 54.0, red);
        // ---- spears and banners sway, lean in, and jab at every push
        let (jab, head) = (7.0 * pushes(t, -0.05, 0.4), pic("longship spear", 9, 14, (4.0, 7.0), |q| q.plate(0.0, 0.0, &[(-3.0, 2.0), (0.0, -6.0), (3.0, 2.0), (0.0, 5.0)], &tones(0xA8B0C2))));
        let mut spear = |px: f64, y0: f64, y1: f64, i: f64| {
            let (by, up) = (6.0 * red + 5.0 * push + 1.2 * (c * 1.6 + i).sin(), 3.0 * (c * 2.2 + i * 0.9).sin().max(0.0) * (1.0 - red * 0.6) - jab);
            x.line_by(px, y1, px + by, y0 + up, 0x4A3020, 2.0);
            x.stamp(&head, px + by, y0 - 1.0 + up);
        };
        for i in upto(wide / 38.0) {
            spear(6.0 + i * 38.0, if w.chat { foot - 22.0 - rnd(i) * 20.0 } else { foot + 7.0 }, high, i);
        }
        if w.two {
            for i in upto((top / 38.0).floor().max(4.0)).filter(|i| many > 6 || *i < 4.0) {
                spear(6.0 + i * 38.0, 8.0, 80.0, i + 3.0);
            }
        }
        if w.chat {
            let (s, down) = (either(alone, 1.5, 2.4), high * 0.14 * ease((t - 10.0) / 0.45));
            banner(x, wide * 0.06, foot * 0.08 + 4.0 + down, s, 0xB03A3A, c);
            banner(x, wide * 0.94 - 20.0 * s, foot * 0.16 + 6.0 + down, s, 0x5B3E8A, c);
        } else if alone {
            banner(x, 1.0, 3.0, 0.8, 0xB03A3A, c);
        } else {
            for i in (1..either(w.two, top as usize / 80, many)).step_by(2) {
                banner(x, i as f64 * 80.0 + 1.0, 3.0, 1.0, if i % 4 == 1 { 0xB03A3A } else { 0x5B3E8A }, c);
            }
        }
        // ---- arrows on their way
        for i in upto(wide * high / either(w.chat, 900.0, 2000.0) + 6.0) {
            let u = (t - VOLLEY - rnd(i) * 1.5) / 0.8;
            let (px, y) = (rnd(i + 3.0) * (wide + 60.0) + 40.0 - u * 110.0, -10.0 + u * if w.chat { foot * 1.05 } else { either(w.two, 90.0, 52.0) } * (0.6 + 0.6 * rnd(i + 22.0)));
            if u <= 0.0 || u >= 1.0 || top < wide && w.two && px > top - 10.0 && y < 82.0 {
                continue;
            }
            x.line(px, y, px + 12.0, y - 7.0, CREAM);
            x.rect(px - 1.0, y, 2.0, 2.0, 0xDDE4F0);
            x.rect(px + 11.0, y - 9.0, 3.0, 2.0, either(each(i, 2.0), PURE, 0xFF8A6A));
        }
        // ---- the crew, and their shields
        for (i, eyes) in mid.iter().enumerate() {
            let at = turn(i, many);
            let roar = PUSH.iter().map(|a| keys(t, &[(a - 0.12, 0.0), (a + 0.02, 1.0), (a + 0.35, 1.0), (a + 0.55, 0.1)])).fold(0.0, f64::max);
            let mouth = most(&[0.8 * bump(t, at - 0.1, at + 0.6), keys(t, &[(6.35, 0.0), (6.5, 0.6), (6.9, 0.6), (7.05, 0.1)]), roar, keys(t, &[(10.4, 0.0), (10.6, 1.0), (END, 1.0), (END + 0.3, 0.0)])]);
            in_cell(w, i, x, f, |x, f| warrior(x, f, *eyes, who(i), mouth, 1.5 * push - 1.2 * (c * 2.0 + i as f64).sin()));
        }
        if w.two {
            let up = top as usize / 80;
            f.with(|f| {
                f.only(0.0, 0.0, top, 80.0);
                wall(f, w, t, c, mid, 0.0, 76.0, 0, up);
                (0..up).for_each(|i| arrows(f, w, t, i));
            });
            // the roof of shields goes up piece by piece over the heads of the lower row
            let parts = (wide / 20.0).ceil() + 1.0;
            for k in upto(parts) {
                let a = 1.0 + k / parts * 1.1;
                let q = ease((t - a) / 0.22);
                if q > 0.0 {
                    let (px, y) = (k * 20.0 + 2.0, 79.0 - 16.0 * (1.0 - q) + 3.0 * bump(t, a + 0.1, a + 0.4) + 2.0 * bump(t, 7.3 + rnd(k) * 0.7, 7.6 + rnd(k) * 0.7) - r(1.5 * push));
                    x.oval(px, y + 1.0, 14.0, 8.0, INK);
                    x.oval(px, y, 13.0, 7.0, SHIELDS_OF[k as usize % 4].0);
                    x.oval(px, y, 4.0, 2.4, 0x8D96AA);
                }
            }
            f.with(|f| {
                f.only(0.0, 80.0, wide, 80.0);
                wall(f, w, t, c, mid, 0.0, 156.0, up, many - up);
                (up..many).for_each(|i| arrows(f, w, t, i));
            });
        } else {
            if w.chat && alone {
                slam(f, t, 14.0, foot + 76.0, 4.1, &shield(22.0, BEHIND[1], 0.4));
                slam(f, t, wide - 14.0, foot + 76.0, 5.6, &shield(22.0, BEHIND[2], 0.4));
            }
            wall(f, w, t, c, mid, w.cells[0].0, foot + either(w.chat, 79.0, 77.0), 0, many);
            (0..many).for_each(|i| arrows(f, w, t, i));
        }
        // ---- dust and grass
        for (j, a) in PUSH.iter().enumerate() {
            for i in below(w) {
                let (px, b) = w.cells[i];
                f.steam(t, *a, (px + 20.0, b + 80.0), (-22.0, -9.0), 0.7, 8, [0xA88A74, 0x7E6656], (i + j * 5) as f64);
                f.burst(t, a + 0.03, (px + 40.0, b + 78.0), 10, 40.0, &[0x7E6656, 0xA88A74, 0x5E4438], 0.6, 70.0, (i + j * 9) as f64);
            }
        }
        for i in upto(wide / 3.0) {
            let col = if each(i, 2.0) { blend(0x4E6A44, 0x5E4438, red) } else { blend(0x86A464, 0xA88A74, red) };
            f.rect((rnd(i) * wide - walked).rem_euclid(wide), high - 1.0 - rnd(i + 4.0) * 7.0 - 3.0 * push * rnd(i + 9.0), 2.0, 2.0, col);
        }
        closing(f, w, n, 10.4, "HOLD FAST", (0xFFE9A0, 0x3E1E28), (0.5, 0.92));
    }
}
pub use shields::{SCENE as SHIELDS, TALE as SHIELDS_TALE};

// --------------------------------------------------------------------------------- all row ---

/// One ship and one serpent: an oar each, and a coil at every join. Two rows have a deck for the sail, lantern, lookout and
/// cook. When it's dark it rises all round them, takes the rope and tows them home.
mod row {
    use super::*;
    const RISE: f64 = 6.7;
    const TOW: f64 = 9.0;
    /// when they stop rowing
    const STOP: f64 = 6.55;
    const END: f64 = 11.6;
    /// the serpent: its edge, its back, its side and what glints; its belly; its fins
    const SCALES: [C; 4] = [0x0C2E38, 0x1E6E6A, 0x34A88E, 0x7FE0B0];
    const BELLY: C = 0xF2E0A0;
    const FIN: C = 0xF29A5E;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits between two strokes, with the oars out of the water, and when they've stopped, before it rises)
    pub const SCENE: Scene = Scene {
        name: "All Row", cells, few: 1, many: 8, best: 4, len: 12.3, win: 10.8,
        gates: |_| vec![(25, 2.4), (50, 3.9), (75, 5.4)], rest: 6.5, bar: (0.2, 7.05),
        label: "ROWING", lab: 0x7FE0B0, col: |_, _| 0x34A88E, num: WHITE,
        script: |t, _| quarters(t as f64, &[2.5, 4.0, 5.5, 6.6]) as f32, view: |t, n| column(t, n, |i| turn(&World::windows(n), i)),
        draw: |p, a| show(p, a, &TALE), sound,
    };
    #[derive(PartialEq, Clone, Copy)]
    enum Job {
        Oar,
        Rope,
        Lamp,
        Horn,
        Pan,
    }
    fn job(w: &World, i: usize) -> Job {
        if upstairs(w, i) { [Job::Rope, Job::Lamp, Job::Horn, Job::Pan][i % 4] } else { Job::Oar }
    }
    fn turn(w: &World, i: usize) -> f64 {
        if job(w, i) == Job::Lamp { 3.7 } else { spread(i, w.n, 1.95, 5.6, 0.0) }
    }
    fn ship(t: f64, c: f64) -> f64 {
        1.1 * (c * 1.7).sin() - 2.5 * bump(t, 7.1, 8.2) - 2.5 * bump(t, TOW, TOW + 0.9)
    }
    fn rowing(t: f64) -> f64 {
        keys(t, &[(0.6, 0.0), (1.0, 1.0), (STOP - 0.1, 1.0), (STOP + 0.25, 0.0)])
    }
    /// The pulls on the sail's rope, and how far it's down.
    fn tugs(at: f64) -> [f64; 7] {
        [at, at + 0.5, at + 1.0, 6.05, 6.45, TOW, TOW + 0.35]
    }
    fn sail(t: f64, at: f64) -> f64 {
        keys(t, &[(at, 0.0), (at + 0.3, 0.35), (at + 0.5, 0.35), (at + 0.8, 0.7), (at + 1.0, 0.7), (at + 1.3, 1.0), (5.9, 1.0), (6.7, 0.0), (TOW, 0.0), (TOW + 0.6, 1.0)])
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: Notes = vec![];
        for i in upto(4.0) {
            let a = 1000.0 + i * 1500.0;
            s.extend([(a, 700.0, 250.0, 420.0, 0.2, Hiss), (a, 90.0, 65.0, 200.0, 0.26, Sine), (a + 750.0, 180.0, 150.0, 160.0, 0.08, Square), (a + 800.0, 85.0, 65.0, 120.0, 0.12, Sine)]);
        }
        s.extend(upto(8.0).map(|i| (400.0 + i * 1400.0, 350.0, 230.0, 1100.0, 0.06, Hiss)));
        s.extend(tune(1.05, &[220.0, 0.0, 262.0, 0.0, 294.0, 0.0, 262.0, 0.0, 220.0, 0.0, 262.0, 0.0, 330.0, 0.0, 294.0, 0.0], 0.08, 187.0, Sine));
        let w = World::windows(many);
        for i in 0..many {
            s.extend(tune(turn(&w, i) + 0.1, &higher(&[440.0, 523.0, 659.0], i as f64 * 4.0 / many as f64), 0.09, 80.0, Square));
        }
        let parts = serpent(&w).len();
        for i in 0..parts {
            let ms = rises(i, parts) * 1000.0;
            s.extend([(ms, 250.0, 1100.0, 450.0, 0.24, Hiss), (ms, 60.0 + i as f64 * 12.0, 130.0 + i as f64 * 20.0, 500.0, 0.26, Sine)]);
        }
        s.extend([(8300.0, 240.0, 420.0, 500.0, 0.18, Sine), (8700.0, 420.0, 300.0, 400.0, 0.16, Sine), (TOW * 1000.0, 300.0, 1300.0, 900.0, 0.2, Hiss)]);
        s.extend(tune(9.6, &[392.0, 440.0, 523.0, 0.0, 587.0, 523.0, 659.0, 784.0], 0.12, 115.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, k, job, at, last, alone) = (n.t, i as f64, job(w, i), turn(w, i), i == w.n - 1, w.n == 1);
        // (when it comes up next to them)
        let comes = RISE + 0.8 * (w.cells[i].0 / 80.0) / (w.w / 80.0 - 1.0).max(1.0) + 0.1;
        let (px, y) = match job {
            Job::Oar if alone => (either(w.chat, -8.0, -22.0), 40.0),
            Job::Oar => (if last { -24.0 } else { either(i % 2 == 1, 4.0, -4.0) }, 36.0),
            Job::Rope => (6.0, 44.0),
            Job::Lamp => (-4.0, 44.0),
            Job::Horn => (-8.0, 44.0),
            Job::Pan => (-20.0, 44.0),
        };
        let (mut e, on) = from_rest(Pair { x: px, y, ..SMALL }, t, END);
        let ([back, _, pull], row) = (stroke(t), rowing(t));
        e.y += on * (ship(t, t) * SQ - 9.0 * bump(t, comes - 0.05, comes + 0.7));
        match job {
            Job::Oar => {
                e.y += on * row * 5.0 * pull;
                e.x += on * row * mix(-8.0, 5.0, back);
                e.open *= 1.0 - on * row * (0.4 + 0.3 * hill(t, at - 0.2, at + 0.9)) * pull;
            }
            Job::Rope => e.y += on * (tugs(at).iter().map(|a| 7.0 * bump(t, a - 0.02, a + 0.4)).sum::<f64>() - 4.0 * hill(t, at - 0.6, at)),
            Job::Lamp => e.x += on * (9.0 * hill(t, at - 0.5, at + 0.8) + 3.0 * (t * 1.2).sin()),
            Job::Horn => e.x += on * (5.0 * (t * 1.1).sin() - 4.0 * hill(t, at - 0.1, at + 1.2)),
            Job::Pan => e.y -= on * 7.0 * (PI * cl(tossing(t, at))).sin(),
        }
        let looks = w.n > 1 && last;
        e.x += on * (keys(t, &[(RISE - 0.1, 0.0), (RISE + 0.3, -7.0), (RISE + 0.8, either(looks, -3.0, 6.0)), (TOW - 0.2, either(looks, -2.0, 5.0)), (TOW + 0.3, 0.0)]) + 1.5 * (t * 1.3 + k).sin());
        e.size *= 1.0 + 0.12 * on * hill(t, comes, TOW);
        // (the seventh and eighth have blinked by the first wait)
        for a in [1.3 + (i % 6) as f64 * 0.17, RISE - 0.1 + k * 0.03, 8.3 + k * 0.11] {
            e.blink(t, a);
        }
        if job == Job::Lamp {
            e.joyful(t, at + 0.3, at + 1.6, 4.0);
        }
        e.joyful(t, either(job == Job::Lamp || last || i % 3 == 0, 8.0, 9.2) + k * 0.05, END - 0.35, 6.0);
        e
    }

    // ---- the serpent

    #[derive(Clone, Copy)]
    enum Part {
        Tail,
        /// how far each foot is from the middle, how high, how thick
        Coil(f64, f64, f64),
        /// where its head is, how thick, how big the head
        Neck(f64, f64, f64),
    }
    /// Its parts from the left, and where each comes up.
    fn serpent(w: &World) -> Vec<(f64, Part)> {
        use Part::*;
        let foot = w.cells[0].1;
        if w.chat {
            if w.n == 1 {
                return vec![(14.0, Coil(17.0, 56.0, 8.0)), (118.0, Neck(30.0, 11.0, 1.3))];
            }
            let z = w.w / 240.0;
            let s = if z > 1.0 { z.sqrt() } else { (z + 0.2).min(1.0) };
            return vec![(46.0 * z, Coil(32.0 * z, foot - 10.0, r(12.0 * s.max(1.0)))), (124.0 * z, Coil(24.0 * z, foot * 0.62, r(11.0 * s.max(1.0)))), (184.0 * z, Neck(40.0, 17.0 * s, 2.1 * s))];
        }
        if w.two {
            let mut l = vec![(10.0, Tail), (80.0, Coil(19.0, 104.0, 9.0))];
            if w.n > 6 {
                l.push((160.0, Coil(19.0, 96.0, 9.0)));
            }
            // (its head comes up beside the deck if there's nobody up there, or else over it)
            l.push(if top_wide(w) < w.w { (w.w - 83.0, Neck(97.0, 7.5, 1.0)) } else { (w.w - 84.0, Neck(19.0, 8.5, 1.1)) });
            return l;
        }
        if w.n == 1 {
            return vec![(2.0, Coil(14.0, 48.0, 7.0)), (57.0, Neck(16.0, 7.5, 1.0))];
        }
        let mut l = vec![(10.0, Tail)];
        l.extend((0..w.n - 2).map(|k| ((k as f64 + 1.0) * 80.0, Coil(17.0, either(k % 2 == 1, 52.0, 48.0), 7.0))));
        l.push((w.w - 83.0, Neck(16.0, 7.5, 1.0)));
        l
    }
    fn rises(i: usize, parts: usize) -> f64 {
        RISE + i as f64 * 1.25 / (parts.max(2) - 1) as f64 * either(parts > 2, 1.0, 0.7)
    }
    /// One coil, with its nought between its feet.
    fn coil(w: f64, high: f64, rad: f64) -> Rc<Pic> {
        let (side, up) = ((w + rad * 2.0).ceil() + 2.0, (high + rad * 2.0).ceil() + 2.0);
        pic(&format!("longship coil {w} {high} {rad}"), side as i32 * 2 + 1, up as i32 + 14, (side, up), |x| {
            let n = r(high * 1.6);
            let at = |i: f64| {
                let (s, c) = (i / n * PI).sin_cos();
                (-c, -s, -w * c, -high * s)
            };
            for (more, c) in [(1.0, SCALES[0]), (0.0, SCALES[1])] {
                for i in upto(n + 1.0) {
                    let (_, _, a, b) = at(i);
                    x.disc(a, b, rad + more, c);
                }
            }
            for i in upto(n + 1.0) {
                let (ux, uy, a, b) = at(i);
                x.disc(a + ux * rad * 0.28, b + uy * rad * 0.28, rad * 0.64, SCALES[2]);
            }
            for i in upto(n + 1.0) {
                let (ux, uy, a, b) = at(i);
                if each(i, r(rad * 0.45)) {
                    x.disc(a - ux * (rad - 2.0), b - uy * (rad - 2.0), rad * 0.24, BELLY);
                    x.rect(a + ux * 2.0 - 1.0, b + uy * 2.0 - 1.0, 2.0, 2.0, SCALES[3]);
                }
                if i % r(rad * 0.75) == 2.0 && i > n * 0.1 && i < n * 0.9 {
                    for k in upto(rad * 0.7) {
                        x.disc(a + ux * (rad + k), b + uy * (rad + k), rad * 0.34 - k * 0.42, FIN);
                    }
                }
            }
            for z in [-w, w] {
                x.rect(z - rad, 0.0, rad * 2.0 + 1.0, 14.0, SCALES[1]);
            }
        })
    }
    /// Its head, or the neck below that, `high` above the water, with its nought on the water. (Two pictures, as one would be
    /// mostly empty.)
    fn neck(high: f64, rad: f64, s: f64, head: bool, shut: bool) -> Rc<Pic> {
        let cut = (high - 9.0 * s).floor();
        let side = (6.0 * s + rad).ceil() + 3.0;
        let (left, right, up, foot) = if head { ((26.0 * s + rad).ceil() + 2.0, (42.0 * s + rad).ceil() + 2.0, (high + 18.0 * s).ceil() + 2.0, -cut) } else { (side, side, cut, rad.ceil() + 9.0) };
        pic(&format!("longship neck {high} {rad} {s} {head} {shut}"), (left + right) as i32, (up + foot) as i32, (left, up), |x| {
            let at = |i: f64| {
                let u = i / 50.0;
                (-6.0 * s * (u * PI).sin() + u * 6.0 * s, mix(6.0, -high, u))
            };
            for (more, by, c) in [(1.0, 0.0, SCALES[0]), (0.0, 0.0, SCALES[1]), (-2.0 * s, -1.0, SCALES[2])] {
                for i in upto(51.0) {
                    let (a, b) = at(i);
                    x.disc(a + by, b, rad + more, c);
                }
            }
            for i in upto(17.0) {
                let (a, b) = at(i * 3.0);
                x.rect(a + rad * 0.3, b, rad * 0.65, 1.0, BELLY);
            }
            let (a, b) = at(50.0);
            const HEAD: [Spot; 11] = [(-14.0, -3.0), (-10.0, -9.0), (0.0, -11.0), (8.0, -8.0), (14.0, -4.0), (24.0, -3.0), (27.0, 1.0), (24.0, 5.0), (10.0, 7.0), (-4.0, 9.0), (-13.0, 6.0)];
            const GILL: [Spot; 4] = [(2.0, -3.0), (-8.0, -6.0), (-5.0, 0.0), (2.0, 3.0)];
            if s == 1.0 {
                x.with(|x| {
                    x.shift(r(a + 4.0), r(b - 1.0));
                    x.plate(0.0, 0.0, &HEAD, &tones(SCALES[2]));
                    x.line(6.0, 5.0, 24.0, 3.0, SCALES[0]);
                    x.rect(24.0, 1.0, 1.0, 2.0, SCALES[0]);
                    x.dot(22.0, -2.0, SCALES[0]);
                    x.disc(2.0, -4.0, 4.0, PURE);
                    x.disc(3.0, -3.0, 2.2, INK);
                    x.dot(2.0, -5.0, PURE);
                    x.oval(10.0, 2.0, 2.0, 1.0, 0xFF9EA0);
                    for i in upto(3.0) {
                        x.plate(-11.0 - i, -6.0 + i * 6.0, &GILL, &tones(FIN));
                    }
                });
            } else {
                let q = |u: f64, v: f64| (a + (u + 4.0) * s, b + (v - 2.0) * s);
                x.plate(0.0, 0.0, &HEAD.map(|p| q(p.0, p.1)), &tones(SCALES[2]));
                let (m, e, end) = (q(6.0, 5.0), q(1.0, -3.0), q(24.0, 3.0));
                x.line_by(m.0, m.1, end.0, end.1, SCALES[0], s * 0.7);
                x.disc(e.0, e.1, 4.0 * s, PURE);
                x.disc(e.0 + s, e.1 + s * 0.6, 2.2 * s, INK);
                x.rect(e.0, e.1 - s, s, s, PURE);
                let cheek = q(10.0, 2.0);
                x.oval(cheek.0, cheek.1, 2.2 * s, s, 0xFF9EA0);
                for i in upto(3.0) {
                    let g = q(-12.0 - i, -6.0 + i * 6.0);
                    x.plate(g.0, g.1, &GILL.map(|p| (p.0 * s, p.1 * s)), &tones(FIN));
                }
            }
            if shut {
                x.disc(11.0 * s, -high - 5.0 * s, 4.6 * s, SCALES[2]);
                x.rect(7.0 * s, -high - 4.0 * s, 8.0 * s, s.max(1.0), SCALES[0]);
            }
        })
    }
    /// All of it as it rises, part by part. Where the rope goes, if its head is there.
    fn rise(x: &mut Px, w: &World, t: f64, c: f64, water: f64, tow: f64) -> Option<Spot> {
        let (l, mut bit) = (serpent(w), None);
        for (i, (px, part)) in l.iter().enumerate() {
            let (px, at, n) = (*px, rises(i, l.len()), i as f64);
            if t < at - 0.1 {
                continue;
            }
            let k = keys(t, &[(at, 0.0), (at + 0.6, 1.05), (at + 0.9, 1.0)]);
            let wave = 1.8 * (c * 2.1 - n * 1.2).sin() * k;
            above(x, w.w, water, |x| match *part {
                Part::Tail => {
                    let (y, sway, high) = (52.0 * (1.0 - k) + wave, 2.5 * (c * 3.0).sin(), either(w.two, 40.0, 46.0));
                    for u in upto(35.0).map(|q| q / 34.0) {
                        let (a, b) = (11.0 - 6.0 * (u * 3.0).sin() + sway * u * u * 2.0 + either(w.two, 0.0, 2.0 * u), water + 4.0 + y - (high + 4.0) * u);
                        x.disc(a, b, 5.5 * (1.0 - u * 0.7) + 1.0, SCALES[0]);
                        x.disc(a, b, 5.5 * (1.0 - u * 0.7), SCALES[2]);
                    }
                    let fin = pic("longship tail fin", 30, 24, (0.0, 0.0), |x| x.plate(15.0, 14.0, &[(0.0, 4.0), (-9.0, -4.0), (-6.0, -9.0), (0.0, -4.0), (7.0, -9.0), (9.0, -3.0)], &tones(FIN)));
                    turned(x, &fin, (12.0 + sway * 2.0, water - high + y), (15.0, 16.0), 0.1 + sway * 0.06);
                }
                Part::Coil(wide, high, rad) => x.stamp(&coil(wide, high, rad), px, water + r((1.0 - k) * (high + rad * 2.0 + 4.0) + wave + 1.0)),
                Part::Neck(top, rad, s) => {
                    let shut = t > 8.3 && t < 8.46 || t > 10.1 && t < 10.25;
                    let nod = 0.05 * (c * 2.1).sin() + 0.09 * bump(t, 8.2, 8.8) + 0.05 * tow;
                    for p in [neck(water - top, rad, s, false, false), neck(water - top, rad, s, true, shut)] {
                        turned(x, &p, (px, water + (1.0 - k) * (water - top + 22.0 * s) + wave + 3.0 * bump(t, 8.2, 8.8)), p.at, nod * either(top < 30.0 && s < 1.2, 0.6, 0.8));
                    }
                    bit = Some((px + 4.0 * s + nod * 40.0, mix(water, top, 0.62) + wave));
                }
            });
            let feet = match *part {
                Part::Coil(wide, ..) => vec![px - wide, px + wide],
                Part::Tail => vec![11.0],
                Part::Neck(..) => vec![px],
            };
            for (q, z) in feet.iter().enumerate() {
                foam(x, *z, water, either(w.chat, 11.7, 9.0), c, ease((t - at) / 0.25), n * 9.0 + q as f64);
                x.burst(t, at + 0.04, (*z, water - 2.0), 32, 52.0, &[PURE, 0xA8E0E4, SCALES[3]], 0.9, 75.0, n * 37.0 + q as f64 * 20.0);
            }
        }
        bit
    }

    // ---- night falls

    fn sky(x: &mut Px, w: &World, t: f64, c: f64, far: f64, dusk: f64, night: f64) {
        let (wide, high) = (w.w, w.h);
        let l: Vec<C> = [(0x4E9CC8, 0x4A4A86, 0x070B22), (0x74B6D6, 0x8A5A8E, 0x0A1230), (0x9CCEE0, 0xD0707E, 0x0F1B40), (0xC4E2E4, 0xF0946C, 0x15264E), (0xF4E8C8, 0xFFC880, 0x1C335C)].iter().map(|q| blend(blend(q.0, q.1, dusk), q.2, night)).collect();
        x.bands(wide, 0.0, far + 2.0, &l);
        if night < 1.0 {
            let (y, rad) = (mix(far * 0.35, far + 12.0, ease((t - 1.0) / 4.4)), either(w.chat, 14.0, 9.0));
            x.glow(wide * 0.72, y, rad as i32 * 2, 0xFFE0A0, 0.6 * (1.0 - night));
            x.disc(wide * 0.72, y, rad, blend(0xFFF9E0, 0xFF9A5E, dusk));
        }
        if night > 0.0 {
            for i in upto(wide * high / 220.0).filter(|i| rnd(i + 9.0) < night && (!each(*i, 6.0) || (c * 4.0 + i).sin() > -0.3)) {
                x.dot(rnd(i) * wide, rnd(i + 50.0) * far, either(each(i, 5.0), PURE, 0x8FA3D0));
            }
        }
        if night < 1.0 {
            let col = blend(blend(PURE, 0xFFC0A0, dusk), 0x0F1B40, night);
            for i in upto(wide * high / 9000.0 + 2.0) {
                cloud(x, (rnd(i + 2.0) * wide - c * 3.0).rem_euclid(wide + 40.0) - 34.0, 8.0 + rnd(i + 30.0) * (far - 40.0), 20.0 + rnd(i) * 14.0, col, col);
            }
        }
        // the northern lights
        let (big, on) = (if w.chat || w.two { either(w.n == 1, 1.5, 2.2) } else { 1.0 }, cl((night - 0.5) * 2.0) * (0.7 + 0.3 * ease((t - RISE) / 1.2)));
        if on <= 0.0 {
            return;
        }
        for (col, phase, y0) in [(0x4FE89A, 0.0, 9.0), (0x3EC8C0, 2.2, 17.0), (0xA070E8, 4.1, 4.0)] {
            let bright = light(col, 0.35);
            // (twice as coarse in the chat box when it's very wide, or it takes too long)
            let col_w = if wide > 320.0 { 2.0 } else { 1.0 };
            for px in upto(wide / col_w).map(|i| i * col_w) {
                let y = r(y0 * big + 6.0 * big * (px / 27.0 / big * 1.4 + phase + c * 0.55).sin() + 3.0 * (px / 11.0 + phase * 2.0 - c * 0.8).sin());
                let h = (15.0 + 5.0 * (px / 9.0 + phase + c).sin() + 4.0 * rnd((px / 2.0).floor())) * big * on;
                for j in upto(h) {
                    let k = if j < h * 0.6 { j / (h * 0.6) } else { (1.0 - j / h) * 2.5 } * 0.9 * on;
                    if (bay((px / col_w) as i32, (y + j) as i32) + 0.5) / 16.0 < k {
                        x.rect(px, y + j, col_w, 1.0, if j > h * 0.55 { bright } else { col });
                    }
                }
            }
        }
    }
    /// Over two rows: the mast, and a striped sail that the rope drops and gathers.
    fn rigging(x: &mut Px, wide: f64, t: f64, c: f64, by: f64, out: f64) {
        let (mid, y0) = (wide / 2.0, r(by * 0.6));
        let belly = (4.0 + 3.0 * (c * 1.9).sin() + 3.0 * ease((t - TOW - 0.1) / 0.6)) * out;
        x.rect(mid - 2.0, 0.0, 4.0, 150.0, 0x4A2C18);
        x.rect(mid - 1.0, 0.0, 2.0, 150.0, WOOD);
        for px in upto(wide - 16.0).map(|i| i + 8.0) {
            let u = (px - 8.0) / (wide - 16.0);
            let y = mix(9.0 + 2.0 * (u * PI * 6.0).sin().abs(), 40.0 + belly * (PI * u).sin() + 1.5 * (c * 3.0 + u * 9.0).sin(), out);
            let (white, shade) = ((u * (wide / 16.0)).floor() % 2.0 == 1.0, (u * wide / 16.0 * PI + 0.5).sin() > 0.6);
            x.rect(px, 3.0 + y0, 1.0, y - 3.0, match (white, shade) {
                (true, true) => 0xDCD0B4,
                (true, false) => 0xF4ECD8,
                (false, true) => 0xA02E30,
                _ => 0xC23A3A,
            });
            x.dot(px, y - 1.0 + y0, 0x7A2A2A);
            if out < 0.5 && each(px, 14.0) {
                x.rect(px, 4.0 + y0, 2.0, y - 3.0, 0xD8C8A0);
            }
        }
        x.rect(4.0, 1.0 + y0, wide - 8.0, 4.0, 0x6E4426);
        x.rect(4.0, 1.0 + y0, wide - 8.0, 1.0, 0xB07A4A);
        for (a, b) in [(9.0, 3.0), (wide - 9.0, wide - 3.0)] {
            x.line(a, mix(10.0, 39.0, out) + y0, b, 76.0, 0xD8C8A0);
        }
    }
    /// Someone on the upper deck.
    fn deckhand(x: &mut Px, f: &mut Px, w: &World, i: usize, eyes: Spot, t: f64, c: f64, by: f64) {
        let ((cx, cy), m, a, job, at, k) = (eyes, who(i), w.cells[i].0, job(w, i), turn(w, i), i as f64);
        let cheer = keys(t, &[(9.4 + k * 0.1, 0.0), (9.7 + k * 0.1, 1.0), (END, 1.0), (END + 0.3, 0.0)]);
        let own = match job {
            Job::Lamp => 0.9 * hill(t, at + 0.2, at + 1.4),
            Job::Rope => tugs(at).iter().map(|q| 0.8 * bump(t, *q, q + 0.4)).fold(0.4, f64::max),
            _ => 0.4,
        };
        warrior(x, f, eyes, m, most(&[own, hill(t, RISE + 0.2, 8.6) * 0.9, cheer]), 1.4 * (c * 1.7 + k).sin());
        match job {
            Job::Rope => {
                let (h, out) = (9.0 * tugs(at).iter().map(|q| bump(t, q - 0.12, q + 0.38)).sum::<f64>() - 3.0, sail(t, at));
                f.line_by(cx + 24.0, 0.0, cx + 24.0 + 0.8 * (c * 4.0).sin(), 72.0, 0xE8D8B0, 2.0);
                for y in upto(12.0) {
                    f.rect(cx + 23.0, (y * 6.0 + out * 30.0) % 72.0, 2.0, 1.0, 0xA08A5A);
                }
                limb(f, (cx + 15.0, cy + 23.0), (cx + 23.0, cy + 12.0 + h), m.coat, 6.0);
                limb(f, (cx - 14.0, cy + 23.0), (cx + 22.0, cy + 24.0 + h * 0.6), m.coat, 5.0);
                fist(f, cx + 24.0, cy + 11.0 + h, 3.4);
                fist(f, cx + 24.0, cy + 22.0 + h * 0.6, 3.4);
            }
            Job::Lamp => {
                let (lit, low, swing) = (ease((t - at) / 0.35) * (1.0 - 0.4 * bump(t, at + 0.1, at + 0.3)), 22.0 * (1.0 - ease((t - at + 0.7) / 0.4)), 1.5 * (c * 2.2).sin() + 3.0 * (c * 9.0).sin() * cheer);
                lantern(x, f, eyes, m, lit, low, swing, c);
                if t > at && t < at + 0.3 {
                    f.spark(cx + 25.0 + swing, cy - 16.0 + low, r(9.0 * (1.0 - (t - at) / 0.3)), 0xFFF6D0);
                }
            }
            Job::Horn => {
                let (low, blows) = (26.0 * (1.0 - ease((t - at + 0.5) / 0.4)), hill(t, at, at + 1.1).max(hill(t, RISE, RISE + 1.1)));
                limb(f, (cx - 14.0, cy + 23.0), (cx - 22.0, cy + 20.0 + low), m.coat, 6.0);
                arm_up(f, eyes, 1.0, m, ease((t - RISE) / 0.35).max(0.8 * hill(t, at - 0.2, at + 1.3)), 2.5 * (c * 8.0).sin() * cheer.max(blows), (24.0, -6.0));
                drinking_horn(f, cx - 17.0, cy + 13.0 + low - 2.0 * blows, 0.0);
                fist(f, cx - 20.0, cy + 22.0 + low, 3.2);
                if blows > 0.1 {
                    for u in upto(3.0).map(|q| (c * 1.6 + q / 3.0) % 1.0) {
                        for z in upto(7.0).map(|z| z - 3.0) {
                            f.rect(cx - 22.0 - u * 14.0 + z.abs() * 0.8, cy + 12.0 - u * 4.0 + z * (1.0 + u * 1.6), 1.0, 2.0, PALE_GOLD);
                        }
                    }
                }
            }
            Job::Pan => pan(f, eyes, m, 24.0 * (1.0 - ease((t - at + 0.1) / 0.35)), tossing(t, at)),
            Job::Oar => {}
        }
        for px in upto(80.0).map(|q| q + a) {
            f.rect(px, 69.0 + by, 1.0, 15.0, 0x7A4C2A);
            f.dot(px, 69.0 + by, 0xE0AA6C);
            f.dot(px, 74.0 + by, 0x4A2C18);
        }
        for q in 0..2 {
            f.stamp(&shield(6.0, SHIELDS_OF[(i * 2 + q) % 8], 0.2), a + [18.0, 62.0][q], 75.0 + by);
        }
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, many, wide, high, foot) = (n.t, n.c, w.n, w.w, w.h, w.cells[w.n - 1].1);
        let (far, by, dusk, night, tow, alone) = (foot + 48.0, ship(t, c), ease((t - 2.4) / 2.0), ease((t - 4.4) / 2.0), ease((t - TOW - 0.1) / 0.6), many == 1);
        // (how far they've come, faster once they're towed)
        let gone = c * 26.0 + tow * (t - TOW).max(0.0) * 50.0;
        sky(x, w, t, c, far, dusk, night);
        for (i, (a, b, snow, solid)) in [(0x7FA0B4, 0x4E7E72, PURE, under(dusk)), (0x8A6088, 0x5A3E68, 0xFFC8B0, dusk * under(night)), (0x0E1A38, 0x0A1430, 0x5A78B0, night)].into_iter().enumerate() {
            let land = pic(&format!("longship coast {wide} {i}"), wide as i32 + 60, 80, (0.0, 0.0), |x| {
                hills(x, wide + 60.0, 50.0, 24.0, a, 2.0, Some(snow));
                hills(x, wide + 60.0, 52.0, 12.0, b, 8.0, None);
            });
            passing(x, &land, c * 3.5, far - 50.0, solid);
        }
        let deep = blend(blend(0x2E86A8, 0x6A5A8E, dusk), 0x1C4A6E, night);
        sea(x, wide, far, high, deep, 9.0 + gone, 3.0, 0.7);
        if night > 0.4 {
            for i in upto(wide / 6.0) {
                x.rect((rnd(i) * (wide + 20.0) - gone * 0.6).rem_euclid(wide + 20.0) - 10.0, far + 2.0 + rnd(i + 20.0) * 28.0, 4.0 + rnd(i + 3.0) * 6.0, 1.0, either(each(i, 2.0), 0x5A6EB0, 0x3FA88A));
            }
        }
        if w.two {
            rigging(x, top_wide(w), t, c, by, sail(t, turn(w, 0)));
        }
        let bit = rise(x, w, t, c, far + 12.0, tow);
        if w.two {
            // posts and rope ladders up to the deck
            let deck = top_wide(w);
            for px in [2.0, deck - 3.0] {
                x.line_by(px, 76.0, px, high, 0x6E4426, 3.0);
            }
            for px in [4.0, deck - 13.0] {
                for y in upto((foot - 22.0) / 6.0) {
                    x.rect(px, 84.0 + y * 6.0, 9.0, 1.0, 0xC8B080);
                }
            }
            for px in [3.0, 12.0, deck - 14.0, deck - 5.0] {
                x.rect(px, 80.0, 1.0, 60.0, 0xC8B080);
            }
            for (i, eyes) in mid.iter().enumerate().filter(|(i, _)| upstairs(w, *i)) {
                in_cell(w, i, x, f, |x, f| deckhand(x, f, w, i, *eyes, t, c, r(by)));
            }
        }
        let front = (wide - 17.0, foot + either(alone, 26.0, 24.0) + by);
        if let Some((a, b)) = bit.filter(|_| tow > 0.0) {
            // it takes the rope and tows us home
            let (px, py) = (front.0, front.1 + 14.0);
            let (mx, my) = ((a + px) / 2.0, (b + py) / 2.0 + 7.0 * (1.0 - tow) + 2.0 * (c * 5.0).sin() + 3.0);
            let at = |u: f64| ((1.0 - u).powi(2) * px + 2.0 * u * (1.0 - u) * mx + u * u * a, (1.0 - u).powi(2) * py + 2.0 * u * (1.0 - u) * my + u * u * b);
            for k in upto(12.0).filter(|k| k / 12.0 <= tow) {
                let (a, b) = (at(k / 12.0), at((k + 1.0) / 12.0));
                x.line_by(a.0, a.1, b.0, b.1, BELLY, 2.0);
            }
            if tow > 0.9 {
                x.ring_by(a, b, (either(alone || !w.chat, 6.0, 14.0), 3.0), BELLY, 2.0);
            }
        }
        x.stamp(&dragon_prow(), front.0, front.1);
        // ---- the rowers
        let (low, now, row) = (below(w), stroke(t), rowing(t));
        for i in &low {
            let (k, at, last) = (*i as f64, turn(w, *i), *i == many - 1);
            let cheer = keys(t, &[(9.35 + k * 0.07, 0.0), (9.7 + k * 0.07, 1.0), (END, 1.0), (END + 0.3, 0.6)]);
            in_cell(w, *i, x, f, |x, f| {
                let mouth = most(&[0.5 * row * now[2] * (1.0 + 0.8 * hill(t, at - 0.2, at + 0.9)), hill(t, RISE + 0.3, TOW) * either(last, 1.0, 0.65), cheer * (0.7 + 0.3 * (t * 7.0 + k).sin().abs())]);
                warrior(x, f, mid[*i], who(*i), mouth, 1.6 * (c * 1.7 + k).sin());
                for q in [-1.0, 1.0] {
                    // (the last one's right is the prow)
                    if q < 0.0 || !last || alone {
                        arm_up(f, mid[*i], q, who(*i), cheer, 2.5 * (c * 9.0 + k * 1.3).sin(), (24.0, -3.0));
                    }
                }
            });
        }
        hull(f, w, foot - 2.0 + by, !alone || w.chat);
        for k in 0..=(wide / 80.0) as usize {
            let px = if w.chat { w.cells[0].0 } else { 0.0 } + k as f64 * 80.0;
            if px > 4.0 && px < wide - 4.0 {
                f.stamp(&shield(8.0, SHIELDS_OF[k % 8], 0.0), px, foot + 66.0 + by);
            }
        }
        for i in &low {
            let blade = [mix(0.45 + 0.06 * (c * 2.0).sin(), now[0], row), now[1] * row, 0.0];
            let (at, left) = (turn(w, *i), w.cells[*i].0);
            oar(f, mid[*i], left + 46.0 - if alone { 7.0 } else { either(*i == many - 1, 6.0, 0.0) }, who(*i), high, blade, hill(t, at - 0.2, at + 0.9) * row, ease((t - 9.05) / 0.35));
            if t < STOP {
                oar_splash(f, t, left + 38.0, high, *i as f64 * 7.0);
            }
        }
        water(f, w, gone / 26.0, 32.0, deep, blend(0x8FD0E0, 0x3FA88A, night));
        if tow > 0.0 {
            for i in upto(16.0) {
                let u = (c * 2.0 + rnd(i)) % 1.0;
                f.rect(wide - 2.0 - u * 46.0 * tow, high - 1.0 - 4.0 * (u * 3.0).sin(), 2.0, 1.0, FOAM);
            }
        }
        // sparks of light over the water at night
        for i in upto(wide * high / 1400.0).filter(|i| rnd(i + 3.0) < ease((t - 5.8) / 1.4)) {
            let u = (c * 0.16 + rnd(i + 8.0)) % 1.0;
            f.dot(rnd(i) * wide + 4.0 * (c + i).sin(), (1.0 - u) * (foot + 50.0), 0xCFFFE8);
        }
        closing(f, w, n, 10.5, "HOME WE GO", (0xCFFFE8, 0x0A2434), (0.36, 0.68));
    }
}
pub use row::{SCENE as ROW, TALE as ROW_TALE};

#[cfg(test)]
mod tests {
    use super::super::tale::tests::{no_flicker, same_as_film, sound_and_whole};
    use super::*;
    #[test]
    fn tale_longship_prow() {
        same_as_film("V1", &PROW_TALE);
        sound_and_whole(&PROW, &PROW_TALE);
        no_flicker(PROW.name, &PROW_TALE, PROW.len);
    }
    #[test]
    fn tale_longship_forge() {
        same_as_film("V2", &FORGE_TALE);
        sound_and_whole(&FORGE, &FORGE_TALE);
        no_flicker(FORGE.name, &FORGE_TALE, FORGE.len);
    }
    #[test]
    fn tale_longship_feast() {
        same_as_film("V3", &FEAST_TALE);
        sound_and_whole(&FEAST, &FEAST_TALE);
        no_flicker(FEAST.name, &FEAST_TALE, FEAST.len);
    }
    #[test]
    fn tale_longship_shields() {
        same_as_film("V5", &SHIELDS_TALE);
        sound_and_whole(&SHIELDS, &SHIELDS_TALE);
        no_flicker(SHIELDS.name, &SHIELDS_TALE, SHIELDS.len);
    }
    #[test]
    fn tale_longship_row() {
        same_as_film("V6", &ROW_TALE);
        sound_and_whole(&ROW, &ROW_TALE);
        no_flicker(ROW.name, &ROW_TALE, ROW.len);
    }
}
