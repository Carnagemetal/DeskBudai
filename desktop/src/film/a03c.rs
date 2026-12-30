//! On The Grid: karts line up under five red lights, which come on one by one. At the button the lights go out and the kart is
//! off, without its driver. The others have karts of their own, one of them a shopping trolley, or hold up a sign.

use super::a02b::{Part, behind, cut, dim, dress, see, sign};
use super::a04::{card_tall, idle, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use std::rc::Rc;

const PRESS: f64 = 4.7;
/// The lights go out; the karts go.
const GO: f64 = 5.0;
const RUN: f64 = 5.35;
const LIGHTS: [f64; 5] = [1.35, 1.95, 2.55, 3.15, 3.75];
const WAIT: (f64, f64) = (4.42, 4.65);
/// Where the others' karts stand, in squares.
const PLACES: [(f64, f64); 3] = [(44.0, 160.0), (139.0, 148.0), (84.0, 130.0)];

pub const SCENE: Scene = Scene {
    id: "A3C",
    name: "On The Grid",
    when: When::Event,
    len: |_| 8.0,
    wait: Some(WAIT),
    read: 0.95,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = (0..4).map(|i| (350.0 + i as f64 * 200.0, 90.0 + i as f64 * 8.0, 120.0, 190.0, 0.13, Square)).collect();
        l.extend(LIGHTS.map(|a| (a * 1000.0, 660.0, 660.0, 240.0, 0.16, Sine)));
        l.extend((0..3).map(|i| (1600.0 + i as f64 * 900.0, 95.0, 170.0, 420.0, 0.09, Square)));
        l.extend(pop(PRESS));
        l.extend([(GO * 1000.0, 1320.0, 1320.0, 520.0, 0.18, Sine), (RUN * 1000.0, 140.0, 620.0, 700.0, 0.17, Square), (RUN * 1000.0, 900.0, 300.0, 600.0, 0.12, Hiss), (6000.0, 700.0, 420.0, 260.0, 0.1, Sine)]);
        l.extend(tune(6.5, &[659.0, 784.0], 0.09, 130.0, Sine));
        l
    },
    sample: || Said::new("STARTS IN 5 MINUTES", "Planning meeting, 11:30", &["Join", "Snooze"], false),
    paint,
    words: |t, _, g| dim(g, on(t), 0.05, |g, i| g.shift(2.0 * (t * 50.0 + i as f64).sin() * bump(t, RUN - 0.2, RUN + 0.7), 0.0)),
    actor,
    team: Some(team),
    over_team: Some(karts),
    top: Some(|t, cx, g| see(g, cx, t, 0.65, PRESS + 0.2, PRESS)),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.12, 0.0), (0.65, 1.0), (6.5, 1.0), (7.2, 0.0)])
}
/// How far a kart still has to roll to its place, and how far it has shot off from it (`late` after the first).
fn rolls(t: f64) -> f64 {
    keys(t, &[(0.35, -150.0), (1.25, 0.0)])
}
fn dash(t: f64, late: f64) -> f64 {
    let u = t - RUN - late;
    if u < 0.0 { -6.0 * keys(t, &[(GO + late, 0.0), (RUN + late, 1.0)]) } else { -6.0 + 430.0 * u * u + 60.0 * u }
}

// --------------------------------------------------------------------------------- the track ---

fn track(x: &mut Px, clock: f64) {
    x.bands(160.0, 44.0, 86.0, &[0x4E9BD8, 0x74B4E4, 0x9CCCEE]);
    x.rect(0.0, 84.0, 160.0, 30.0, 0x33384A);
    for j in 0..5 {
        for i in 0..33 {
            let n = (i + j * 40) as f64;
            let (a, y) = (i as f64 * 5.0 + (j % 2) as f64 * 2.5, 90.0 + j as f64 * 5.0 - (clock * 6.0 + n * 2.3).sin().max(0.0) * 1.5);
            x.disc(a, y, 2.0, [0xF0C8A0, 0x8A5636, 0xD09468, 0x5A3A26][(rnd(n) * 4.0) as usize]);
            x.rect(a - 2.0, y + 2.0, 4.0, 3.0, [0xD8403A, 0x4C86EA, 0xF2C63A, 0x34B377, 0xE8EAF2][(rnd(n + 500.0) * 5.0) as usize]);
        }
    }
    x.rect(0.0, 113.0, 160.0, 4.0, 0xC6CBDA);
    for i in 0..20 {
        x.rect(i as f64 * 8.0, 117.0, 8.0, 4.0, if i % 2 > 0 { 0xE8EAF2 } else { 0xD8303A });
    }
    x.bands(160.0, 121.0, 189.0, &[0x565A68, 0x4E5260, 0x464A57, 0x3E424E]);
    for i in 0..70 {
        x.rect(rnd(i as f64) * 160.0, 122.0 + rnd(i as f64 + 80.0) * 66.0, 2.0, 1.0, if i % 2 > 0 { 0x666B7A } else { 0x373A45 });
    }
    for y in [136.0, 160.0] {
        for i in (0..160).step_by(22) {
            x.rect(i as f64, y, 12.0, 1.0, 0xC9CBDA);
        }
    }
    for j in 0..17 {
        for q in 0..2 {
            x.rect(150.0 - j as f64 * 0.6 + q as f64 * 4.0, 121.0 + j as f64 * 4.0, 4.0, 4.0, if (j + q) % 2 > 0 { 0x15171D } else { 0xF4F5FA });
        }
    }
}
/// The five lights, on a board with its top at `y`.
fn lights(x: &mut Px, y: f64, t: f64) {
    x.plate_by(80.0, y, &[(-50.0, 0.0), (50.0, 0.0), (50.0, 19.0), (-50.0, 19.0)], &tones(0x23262F), 0.2, 0.0);
    for q in [-44.0, 44.0] {
        x.rect(80.0 + q, 44.0, 3.0, y - 44.0, 0x8E93A8);
    }
    let green = keys(t, &[(GO, 0.0), (GO + 0.15, 1.0)]);
    for (i, a) in LIGHTS.into_iter().enumerate() {
        let px = 42.0 + i as f64 * 19.0;
        let lit = keys(t, &[(a, 0.0), (a + 0.12, 1.0), (GO, 1.0), (GO + 0.12, 0.0)]);
        x.glow(px, y + 10.0, 14, 0xFF4636, 0.6 * lit);
        x.glow(px, y + 10.0, 14, 0x3DDC84, 0.5 * green);
        x.disc(px, y + 10.0, 8.0, 0x0A0B0E);
        x.disc(px, y + 10.0, 7.0, if green > 0.0 { blend(0x2A1214, 0x2FCB74, green) } else { blend(0x3A1416, 0xFF3A2E, lit) });
        x.disc(px - 2.0, y + 8.0, 2.0, if green > 0.5 { 0xC8FFE0 } else if lit > 0.5 { 0xFFD0C8 } else { 0x6A3A3A });
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Kart {
    Plain,
    Trolley,
    /// with a big key in its back
    WoundUp,
}
/// A kart on the ground here, its wheels turned this far.
#[allow(clippy::too_many_arguments)]
fn kart(x: &mut Px, a: f64, y: f64, c: C, turn: f64, n: &str, kind: Kart, clock: f64) {
    let trolley = kind == Kart::Trolley;
    x.oval(a, y + 1.0, 27.0, 2.0, 0x15171D);
    if trolley {
        for i in (0..8).map(f64::from) {
            x.line(a - 20.0 + i * 5.0, y - 19.0, a - 16.0 + i * 4.4, y - 6.0, 0xC6CBDA);
        }
        for j in [0.0, 6.0, 12.0] {
            x.line(a - 21.0 + j * 0.3, y - 19.0 + j, a + 17.0 - j * 0.3, y - 19.0 + j, 0xE8EAF2);
        }
        x.line_by(a - 21.0, y - 19.0, a - 28.0, y - 22.0, c, 3.0);
        x.rect(a - 17.0, y - 5.0, 34.0, 3.0, 0x8E93A8);
    } else {
        x.plate(a, y, &[(-25.0, -9.0), (-12.0, -9.0), (-8.0, -6.0), (8.0, -6.0), (14.0, -11.0), (24.0, -8.0), (28.0, -3.0), (-25.0, -3.0)], &tones(c));
        x.rect(a - 24.0, y - 17.0, 12.0, 9.0, 0x3B3E49);
        for i in (0..4).map(f64::from) {
            x.rect(a - 24.0, y - 16.0 + i * 2.0, 12.0, 1.0, 0x8E93A8);
        }
        x.rect(a - 30.0, y - 12.0, 7.0, 3.0, 0xC6CBDA);
        x.line_by(a + 12.0, y - 9.0, a + 6.0, y - 17.0, 0xC6CBDA, 2.0);
        x.line_by(a + 3.0, y - 19.0, a + 9.0, y - 14.0, 0x15171D, 2.0);
        if kind == Kart::WoundUp {
            let w = 8.0 * (clock * 5.0).cos().abs();
            x.line_by(a - 18.0, y - 17.0, a - 18.0, y - 27.0, 0xC98E14, 2.0);
            x.rect(a - 18.0 - w, y - 32.0, w * 2.0 + 1.0, 6.0, 0xE9B63A);
            x.rect(a - 18.0 - w * 0.5, y - 30.0, w + 1.0, 2.0, 0x8A5A10);
        }
        x.disc(a + 17.0, y - 6.0, 4.4, 0xF4F5FA);
        x.words(n, a + 17.0, y - 8.0, 1.0, 0x15171D, None, flat);
    }
    for q in [-17.0, 18.0] {
        x.disc(a + q, y - 5.0, if trolley { 4.0 } else { 7.0 }, 0x0D0F14);
        x.disc(a + q, y - 5.0, if trolley { 2.0 } else { 4.0 }, 0xC6CBDA);
        for i in (0..3).filter(|_| !trolley) {
            let (s, z) = (turn + i as f64 * 2.09).sin_cos();
            x.rect(a + q + z * 2.6 - 0.5, y - 5.5 + s * 2.6, 2.0, 2.0, 0x3B3E49);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, clock) = (on(t), cx.c);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k, 0.0, |x| track(x, clock));
    let m = &mut l.m;
    // (lower under a card with more words)
    lights(m, 88.0 + ((card_tall(cx, 420.0) - 106.0) / CP).max(0.0) - 60.0 * (1.0 - k), t);
    cut(m);
    let a = 106.0 + rolls(t) + dash(t, 0.0);
    if a < 215.0 {
        let shakes = if t > 1.2 && t < GO { 0.8 * (clock * 46.0).sin() } else { 0.0 };
        kart(m, a, 187.0 + shakes * 0.6, 0xD8403A, a * 0.2, "7", Kart::Plain, clock);
    }
    if t > 1.2 && t < RUN + 0.6 {
        for i in 0..5 {
            let u = (clock * 2.0 + i as f64 / 5.0) % 1.0;
            m.disc(a - 32.0 - 14.0 * u, 175.0 - 5.0 * u, 1.0 + 3.0 * u * (1.0 - u) * 4.0, 0x8E93A8);
        }
    }
    dust(m, (86.0, 184.0), (6.0, 9.0), 16, |n| (t - RUN) * 1.3 - n * 0.03, 5.5);
    cut(m);
}
/// Where a kart has just been.
fn dust(x: &mut Px, (a, y): (f64, f64), (apart, up): (f64, f64), many: i32, u: impl Fn(f64) -> f64, big: f64) {
    for i in 0..many {
        let n = i as f64;
        let u = u(n);
        if u > 0.0 && u < 1.0 {
            x.disc(a + n * apart, y - up * u, big * (PI * u).sin(), if i % 2 > 0 { 0xC9CBDA } else { 0x9DA3B5 });
        }
    }
}
/// The others' karts, in front of them.
fn karts(t: f64, cx: &Cx, g: &mut G) {
    if !(0.3..=7.0).contains(&t) {
        return;
    }
    let mut all = Px::new(SW, SH);
    for (i, (px, y)) in PLACES.into_iter().enumerate().take(cx.others()) {
        let n = i as f64;
        let a = px + rolls(t - 0.1 - n * 0.08) + dash(t, 0.08 + n * 0.07) * 0.9;
        if a > 200.0 {
            continue;
        }
        let mut l = Px::new(80, 50);
        let shakes = if t > 1.3 && t < GO { 0.8 * (cx.c * 44.0 + n * 2.0).sin() } else { 0.0 };
        kart(&mut l, 40.0, 44.0 + shakes, HATS[i], a * 0.3, &(i + 1).to_string(), [Kart::Plain, Kart::Trolley, Kart::WoundUp][i], cx.c);
        all.with(|x| {
            x.shift(a - 26.0, y - 29.0);
            x.scale(53.0 / 80.0, 33.0 / 50.0);
            x.show(&l, 0.0, 0.0);
        });
        if t > RUN + 0.05 {
            dust(&mut all, (px - 12.0, y), (6.0, 5.0), 7, |m| (t - RUN - 0.08 - n * 0.07) * 1.4 - m * 0.05, 3.6);
        }
    }
    cut(&mut all);
    g.full(&all);
}

// ------------------------------------------------------------------------------- the drivers ---

fn helmet(c: C) -> Rc<Pic> {
    pic(&format!("A3C race{c}"), 60, 52, (30.0, 30.0), |x| {
        x.plate(0.0, 0.0, &[(-18.0, -3.0), (-18.0, -13.0), (-12.0, -21.0), (0.0, -24.0), (12.0, -21.0), (18.0, -13.0), (18.0, -3.0), (16.0, -8.0), (-16.0, -8.0)], &tones(c));
        x.rect(-3.0, -23.0, 6.0, 14.0, 0xF4F5FA);
        x.rect(-3.0, -23.0, 1.0, 14.0, light(0xF4F5FA, 0.5));
        x.rect(-18.0, -15.0, 36.0, 5.0, 0x2B2F3A);
        for q in [-8.0, 8.0] {
            x.plate(q, -13.0, &[(-6.0, -4.0), (6.0, -4.0), (6.0, 3.0), (3.0, 5.0), (-3.0, 5.0), (-6.0, 3.0)], &[0x3A2410, 0xB4661C, 0xF08A2A, 0xFFC65C, 0xFFF1B8]);
        }
    })
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.45, 0.0), (1.3, 1.0), (6.55, 1.0), (7.5, 0.0)]);
    let mut p = cx.go(k, 102.0 * CP, 163.0 * CP, 0.66, 0.0);
    // (the kart goes, and it hangs in the air a moment)
    let left = keys(t, &[(RUN + 0.03, 0.0), (RUN + 0.2, 1.0), (6.45, 1.0), (6.6, 0.0)]);
    let shakes = if t > 1.3 && t < GO { 1.4 * (cx.c * 46.0).sin() } else { 0.0 };
    p.y += k * (shakes - 16.0 * bump(t, RUN, RUN + 0.55) + 24.0 * keys(t, &[(RUN + 0.5, 0.0), (6.1, 1.0), (6.6, 0.0)]));
    p.x -= 8.0 * bump(t, GO, RUN + 0.05);
    e.size = 1.0 + 0.15 * left;
    e.y = -10.0 * keys(t, &[(1.3, 0.0), (1.5, 1.0), (4.0, 1.0), (4.2, 0.0)]);
    e.x = 8.0 * keys(t, &[(4.2, 0.0), (4.4, 1.0), (RUN, 1.0), (RUN + 0.15, 0.0)]) + 14.0 * keys(t, &[(RUN + 0.1, 0.0), (RUN + 0.25, 1.0), (5.9, 1.0), (6.05, 0.0)]) - 12.0 * keys(t, &[(6.05, 0.0), (6.2, 1.0), (6.35, 1.0), (6.5, 0.0)]);
    e.lid = 0.3 * keys(t, &[(4.2, 0.0), (4.4, 1.0), (GO, 1.0), (RUN, 0.0)]);
    e.open = 1.0 - 0.5 * bump(t, 6.0, 6.25);
    e.blink(t, 2.9);
    e.joyful(t, 6.55, 7.4, 0.0);
    idle(&mut e, t, cx, WAIT.1, 1.2);
    let mut a = Actor::at(p, e, Whose::Lead);
    let w = keys(t, &[(0.9, 0.0), (1.2, 1.0), (6.55, 1.0), (6.85, 0.0)]);
    if w > 0.0 {
        a.over = Some(Box::new(move |x| thinned(x, w, |x| x.stamp(&helmet(0xD8403A), 80.0 + e.x / SQ, 82.0 + e.y / SQ - 26.0 * (1.0 - w)))));
    }
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        idle(&mut q.e, t, cx, WAIT.1, 0.6 + n * 0.5);
        let hat = move |x: &mut Px| x.stamp(&helmet(c), 80.0, 82.0);
        if let Some((x, y)) = PLACES.get(i) {
            let (k, w) = Part::new(0.6 + n * 0.14, 6.35 + n * 0.08).go(q, cx, i, t, ((x - 2.0) * CP, (y - 13.0) * CP, 0.36));
            // (they sit there without their karts too)
            let u = keys(t, &[(RUN + 0.1 + n * 0.07, 0.0), (RUN + 0.3 + n * 0.07, 1.0), (6.2, 1.0), (6.4, 0.0)]);
            q.e.x += k * (8.0 * (1.0 - u) + 13.0 * u * ((t - RUN) * 7.0 + n).sin());
            q.e.size = 1.0 + 0.16 * u;
            q.y += k * (if t < GO { 1.3 * (t * 44.0 + n).sin() } else { 0.0 } + 12.0 * bump(t, RUN + 0.1, RUN + 0.7));
            dress(q, w, hat, |_| {});
        } else {
            let (says, c) = if t > GO { ("GO!", 0x23935A) } else if t > LIGHTS[4] { ("SET", 0xB8324A) } else { ("READY", 0xB8324A) };
            dress(q, Part::new(0.8, 6.4).stay(t, i), hat, move |x| sign(x, 80.0, 99.0, says, c, 2.0));
        }
    }
}
