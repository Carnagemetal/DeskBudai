//! The Night Owl: Quiet Hours begin. An owl clocks in for the night shift, and takes over the leader's corner, wide awake, for about
//! two seconds. The leader is off to bed in a hollow tree. One of the others has a hammock, one a nest, and the rest their blankets.

use super::a04::idle;
use super::a08b::{Job, block, chat_only, dimmed, dressed, hand, see, shape, shut, tune, worn_by};
use super::a09::path;
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE};
use crate::grp::update::theme::gear::leaf;
use std::rc::Rc;

const ASK: f64 = 5.0;
const DAWN: f64 = 7.35;
/// The owl's branch.
const BRANCH: f64 = 172.0;
const BARK: C = 0x5A3C26;
const FEATHER: C = 0x8A6240;
const DOWNY: C = 0xC99A68;
const SNORE: C = 0xC9D0F5;

pub const SCENE: Scene = Scene {
    id: "A16D",
    name: "The Night Owl",
    when: When::Bedtime,
    len: |_| 9.6,
    wait: Some((4.4, 4.95)),
    read: 0.95,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(700.0, 420.0, 330.0, 380.0, 0.09, Sine), (1150.0, 420.0, 330.0, 480.0, 0.09, Sine), (1300.0, 300.0, 600.0, 700.0, 0.05, Hiss)];
        l.extend(bing_at(1.0, 523.0));
        l.extend([(2600.0, 300.0, 110.0, 110.0, 0.26, Square), (2720.0, 1568.0, 1560.0, 380.0, 0.11, Sine)]);
        l.extend([3200.0, 3700.0, 4200.0, 4700.0].map(|a| (a, 900.0, 880.0, 25.0, 0.04, Square)));
        l.extend(pop(ASK));
        l.extend([(5150.0, 400.0, 700.0, 400.0, 0.06, Hiss), (6900.0, 120.0, 90.0, 240.0, 0.07, Sine), (7120.0, 1400.0, 1900.0, 130.0, 0.1, Sine)]);
        l.extend(tune(7.6, &[523.0, 659.0, 784.0, 1047.0], 0.08, 120.0, Sine));
        l
    },
    sample: || Said::new("QUIET HOURS", "The night shift is on until 07:00", &["Good Night", "Not Yet"], false),
    words: |t, _, g| dimmed(t, g, (0.25, 0.75, 7.6, 8.2), 0.13),
    paint,
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        g.notice(14.0, 134.0, 420.0, shut(t, 0.6, 0.95, ASK), cx.press(t, ASK, ASK + 0.3));
    }),
    shelf_front: Some(|t, cx, x| {
        if moves_in(t) {
            night_shift(t, cx, SHELF as f64, x);
        }
    }),
    ..USUAL
};

// ----------------------------------------------------------------------------------------- the owl ---

/// From here on it's in front of everything, on its way to the corner.
fn moves_in(t: f64) -> bool {
    t > ASK + 0.28
}
#[derive(Clone, Copy)]
struct Owl {
    flies: bool,
    /// how far its eyes are open, and where they look
    open: f64,
    look: f64,
    /// its sandwich box
    lunch: bool,
}
fn owl(x: &mut Px, px: f64, y: f64, c: f64, o: Owl) {
    if o.flies {
        let flap = (c * 17.0).sin();
        for s in [-1.0, 1.0] {
            for i in 0..17 {
                let n = i as f64;
                let top = y - 14.0 - flap * n * 0.75 + (n - 8.0).abs() * 0.15;
                x.rect(px + s * (8.0 + n), top, 1.0, 10.0 - n * 0.35, if i % 4 == 3 { BARK } else { FEATHER });
                x.rect(px + s * (8.0 + n), top + 7.0 - n * 0.3, 1.0, 2.0, DOWNY);
            }
        }
    }
    x.oval(px, y - 13.0, 12.5, 14.0, BARK);
    x.oval(px - 0.5, y - 13.5, 11.4, 13.0, FEATHER);
    x.oval(px, y - 8.0, 7.6, 8.0, DOWNY);
    for j in 0..4 {
        for i in [-4.0, 0.0, 4.0] {
            x.rect(px + i + (j % 2) as f64 * 2.0 - 1.0, y - 13.0 + j as f64 * 3.4, 2.0, 1.0, BARK);
        }
    }
    if !o.flies {
        for s in [-11.0, 11.0] {
            x.oval(px + s, y - 11.0, 3.4, 8.0, BARK);
            x.rect(px + s - 1.0, y - 14.0, 1.0, 8.0, DOWNY);
        }
    }
    for s in [-1.0, 1.0] {
        owl_eye(x, px, y, s, o);
    }
    shape(x, px, y - 17.0, &[(-2.0, 0.0), (2.0, 0.0), (0.0, 5.0)], 0xF2A03A);
    // its cap
    shape(x, px, y - 29.0, &[(-10.0, 3.0), (-8.0, -4.0), (8.0, -4.0), (10.0, 3.0)], 0x2F4A8A);
    x.rect(px - 12.0, y - 26.0, 24.0, 2.0, 0x1E2F5E);
    x.rect(px - 1.0, y - 31.0, 3.0, 3.0, GOLD);
    for s in [-4.0, 4.0] {
        x.rect(px + s - 1.0, y - 1.0, 4.0, 2.0, 0xF2A03A);
    }
    if o.lunch {
        block(x, px - 5.0, y + 1.0, 12.0, 8.0, 0xD8434E);
        x.ring_by(px + 1.0, y, (3.0, 2.0), 0x8A93A8, 1.0);
    }
}
fn owl_eye(x: &mut Px, px: f64, y: f64, s: f64, o: Owl) {
    let (ex, ey, op) = (px + s * 5.5, y - 19.0, cl(o.open));
    shape(x, px + s * 8.0, y - 24.0, &[(-4.0 * s, 2.0), (3.0 * s, -7.0), (3.0 * s, 3.0)], BARK);
    x.disc(ex, ey, 5.6, DOWNY);
    x.disc(ex, ey, 4.4, 0xFFF6E0);
    if op > 0.12 {
        x.oval(ex, ey, 3.6, 3.6 * op, 0xFFB03C);
        x.oval(ex + o.look, ey, 1.9, 1.9 * op, 0x1A1016);
        x.dot(ex - 1.0 + o.look, ey - 1.0, PURE);
        if op < 0.95 {
            x.rect(ex - 4.0, ey - 5.0, 9.0, 5.0 * (1.0 - op) + 1.0, FEATHER);
        }
    } else {
        x.disc(ex, ey, 4.4, FEATHER);
        x.rect(ex - 4.0, ey + 1.0, 8.0, 1.0, BARK);
    }
}
/// In from the left, onto the branch, then up to where the leader was, and home in the morning. `low`: how far down the picture
/// begins.
fn night_shift(t: f64, cx: &Cx, low: f64, x: &mut Px) {
    if t <= 1.2 || t >= 8.4 {
        return;
    }
    let c = cx.c;
    let (hx, hy) = (cx.home.x / CP, cx.home.y / CP + if cx.team { 8.64 } else { 16.86 });
    let px = keys(t, &[(1.2, -24.0), (2.15, 58.0), (ASK + 0.3, 58.0), (5.9, hx), (7.75, hx), (8.4, 186.0)]);
    let y = keys(t, &[(1.2, 104.0), (1.7, 130.0), (2.15, BRANCH), (ASK + 0.3, BRANCH), (5.9, hy), (7.75, hy), (8.4, if cx.team { -8.0 } else { 16.0 })]);
    let punches = keys(t, &[(2.4, 0.0), (2.55, 3.0), (2.7, 3.0), (2.9, 0.0)]);
    // off it nods, and wakes with a start
    let nods = 3.0 * keys(t, &[(6.3, 0.0), (6.9, 1.0), (7.1, 1.0), (7.11, 0.0)]) - 4.0 * hill(t, 7.14, 7.4);
    let open = keys(t, &[(2.0, 1.0), (5.9, 1.0), (6.4, 0.45), (6.55, 0.6), (6.9, 0.0), (7.12, 0.0), (7.2, 1.0)]);
    let o = Owl {
        flies: t < 2.15 || t > ASK + 0.3 && t < 5.9 || t > 7.75,
        open: if (c * 1.9).sin() > 0.985 { open * 0.1 } else { open },
        look: if t > 2.9 && t < ASK { 1.6 * (c * 1.3).sin() } else if t > 5.9 && t < 6.4 { 1.5 * (c * 9.0).sin() } else { 0.0 },
        lunch: t < 2.15,
    };
    owl(x, px + punches, low + y + nods, c, o);
    if t > 6.72 && t < 7.12 {
        x.words("Z", px - 15.0, low + y - 26.0 - 18.0 * (t - 6.72), 2.0, SNORE, Some(0x0E1A38), flat);
    }
}

// ---------------------------------------------------------------------------------------- the wood ---

fn wood() -> Rc<Pic> {
    pic("A16Dwood", 160, 150, (0.0, 0.0), |x| {
        x.bands(160.0, 0.0, 150.0, &[0x0E1A38, 0x12244A, 0x17305A, 0x1E4066, 0x27506C]);
        x.disc(46.0, 66.0, 27.0, 0x2E4A74);
        x.disc(46.0, 66.0, 23.0, 0xE9E4C4);
        x.disc(45.0, 65.0, 21.5, 0xFBF6DA);
        for (a, b, q) in [(-9.0, -6.0, 5.0), (6.0, 3.0, 4.0), (-3.0, 11.0, 3.0), (9.0, -10.0, 3.0)] {
            x.disc(46.0 + a, 66.0 + b, q, 0xE2DAB4);
        }
        for i in (0..40).map(f64::from) {
            x.dot(rnd(i) * 160.0, rnd(i + 50.0) * 90.0, 0xC9D6F5);
        }
        for i in (0..9).map(f64::from) {
            let h = 44.0 + rnd(i + 3.0) * 26.0;
            for j in 0..h.ceil() as i32 {
                let w = (j % 13) as f64 * 0.55 + j as f64 * 0.12;
                x.rect(i * 20.0 - 2.0 - w, 144.0 - h + j as f64, 2.0 * w + 1.0, 1.0, 0x14303E);
            }
        }
        for i in (0..7).map(f64::from) {
            let h = 26.0 + rnd(i + 13.0) * 18.0;
            for j in 0..h.ceil() as i32 {
                let w = (j % 10) as f64 * 0.7 + j as f64 * 0.16;
                x.rect(i * 27.0 + 8.0 - w, 150.0 - h + j as f64, 2.0 * w + 1.0, 1.0, 0x0D2028);
            }
        }
    })
}
/// The tree on the right, with a hole to sleep in.
fn trunk() -> Rc<Pic> {
    pic("A16Dtrunk", 60, 150, (0.0, 0.0), |x| {
        for j in 0..150 {
            let b = j as f64;
            let w = 30.0 + 4.0 * (b * 0.05).sin() + (b - 120.0).max(0.0) * 0.4;
            x.rect(60.0 - w, b, w, 1.0, 0x4A3428);
            x.rect(60.0 - w, b, 2.0, 1.0, 0x7A5A40);
            for i in (4..60).step_by(5).map(f64::from).take_while(|i| *i < w) {
                if rnd(i + (j / 9) as f64 * 3.0) > 0.4 {
                    x.dot(60.0 - w + i + (b * 0.2 + i).sin(), b, 0x33221C);
                }
            }
        }
        x.oval(43.0, 98.0, 17.0, 15.0, 0x7A5A40);
        x.oval(43.0, 98.0, 15.4, 13.4, 0x2A1A16);
        x.oval(43.0, 100.0, 13.5, 10.5, 0x120A0E);
    })
}
fn branch(x: &mut Px) {
    for i in (0..112).map(f64::from) {
        let y = BRANCH - i * 0.05 + 2.0 * (i * 0.09).sin();
        x.rect(i - 4.0, y, 1.0, 6.0, 0x5A4030);
        x.dot(i - 4.0, y, 0x8A6A4C);
        x.dot(i - 4.0, y + 5.0, 0x33221C);
    }
    for (a, down) in [(14.0, 0.0), (58.0, 14.0), (88.0, 0.0)] {
        for q in 0..3 {
            let n = q as f64 * 4.0;
            leaf(x, a + n, BRANCH - 2.0 - n + down, if q % 2 == 1 { 0x2F6A4A } else { 0x3F8A5A });
        }
    }
}
/// The clock on the branch that shifts are stamped on. The night goes by on it in no time.
fn time_clock(t: f64, c: f64, x: &mut Px) {
    const X: f64 = 82.0;
    const Y: f64 = 112.0;
    const DARK: C = 0x23252D;
    block(x, X - 13.0, Y, 26.0, 46.0, 0x8A5A30);
    block(x, X - 10.0, Y + 3.0, 20.0, 17.0, 0xF1EBDA);
    let m = c * 0.4 + 4.0 * ease((t - 5.8) / 1.4) * TAU;
    for i in 0..12 {
        let (s, z) = (i as f64 / 12.0 * TAU).sin_cos();
        x.dot(X + z * 7.0, Y + 11.0 + s * 7.0, 0x4A4438);
    }
    for (a, long, c) in [(m - 1.57, 6.0, DARK), (m / 12.0 + 2.6, 4.0, 0xD8434E)] {
        x.line(X, Y + 11.0, X + a.cos() * long, Y + 11.0 + a.sin() * long, c);
    }
    block(x, X - 9.0, Y + 25.0, 18.0, 6.0, DARK);
    x.rect(X - 6.0, Y + 27.0, 12.0, 2.0, 0x0A0C14);
    block(x, X - 7.0, Y + 36.0, 14.0, 6.0, if t > 2.6 { 0x6BFF9A } else { 0xD8434E });
    let k = keys(t, &[(2.3, 0.0), (2.55, 1.0), (2.75, 1.0), (3.0, 0.0)]);
    if t > 2.2 && t < 3.3 {
        block(x, X - 6.0 - 14.0 * (1.0 - k), Y + 27.0 - k, 12.0, 9.0, 0xF5EFDC);
        x.rect(X - 4.0 - 14.0 * (1.0 - k), Y + 30.0, 8.0, 1.0, PURPLE);
    }
    if t > 2.58 && t < 2.72 {
        for i in 0..6 {
            x.rect(X + (i as f64 - 2.5) * 7.0, Y - 3.0 - (i % 2) as f64 * 3.0, 2.0, 2.0, 0xFFE291);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.2, 0.0), (0.9, 1.0), (7.7, 1.0), (8.3, 0.0)]);
    if on > 0.0 {
        let (b, c) = (&mut l.b, cx.c);
        b.stamp(&wood(), 0.0, 42.0);
        b.rect_a(0.0, 44.0, 160.0, 145.0, 0xF0A878, 0.5 * keys(t, &[(DAWN, 0.0), (DAWN + 0.5, 1.0)]));
        // fireflies
        for i in (0..8).map(f64::from) {
            if (c * 2.4 + i * 1.9).sin() > 0.0 {
                let (x, y) = (20.0 + rnd(i) * 90.0 + 7.0 * (c * 0.8 + i * 2.0).sin(), 130.0 + rnd(i + 5.0) * 44.0 + 5.0 * (c * 1.1 + i).sin());
                b.glow(x, y, 5, 0xD9F58A, 0.5);
                b.rect(x, y, 2.0, 2.0, 0xF5FFC8);
            }
        }
        b.stamp(&trunk(), 100.0, 42.0);
        branch(b);
        time_clock(t, c, &mut l.m);
        chat_only(b);
        b.thin(on);
    }
    night_shift(t, cx, 0.0, if moves_in(t) { &mut l.f } else { &mut l.m });
    l.m.clear(0.0, 0.0, 160.0, 44.0);
    l.m.clear(0.0, 189.0, 160.0, 26.0);
    l.m.thin(on);
}

// --------------------------------------------------------------------------------------- everybody ---

/// A mask to sleep in, with closed eyes on it, pushed `up` on the forehead or not.
fn sleep_mask(x: &mut Px, c: C, up: f64) {
    let y = 80.0 - up;
    x.rect(54.0, y - 7.0, 52.0, 14.0, dark(c, 0.35));
    for s in [66.0, 94.0] {
        x.oval(s, y, 12.0, 9.0, c);
        x.oval(s - 2.0, y - 3.0, 6.0, 3.0, light(c, 0.25));
        for i in 0..12 {
            let (z, q) = (0.4 + i as f64 * 0.2).sin_cos();
            x.rect(s + q * 7.0, y + z * 4.0, 2.0, 1.0, 0x171326);
        }
    }
}
fn lantern(x: &mut Px) {
    x.line(112.0, 104.0, 112.0, 96.0, 0x5E6680);
    block(x, 106.0, 104.0, 12.0, 14.0, 0xFFD36A);
    x.rect(105.0, 102.0, 14.0, 2.0, 0xC9962E);
    x.rect(105.0, 118.0, 14.0, 2.0, 0xC9962E);
    x.oval(112.0, 112.0, 2.0, 4.0, 0xFF9A3A);
    hand(x, 111.0, 96.0);
}
/// It shows the owl round with a lantern, yawns, and sleeps in the tree till the owl wakes it.
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let (here, bed) = (Spot { x: 330.0, y: 350.0, s: 0.5 }, Spot { x: 143.0 * CP, y: 141.0 * CP, s: 0.3 });
    let p = path(t, &[(0.3, cx.home), (1.35, here), (ASK + 0.1, here), (5.75, bed), (7.75, bed), (8.95, cx.home)]);
    see(&mut e, p, (170.0, 420.0), 0.8 * keys(t, &[(1.3, 0.0), (1.5, 1.0), (ASK, 1.0), (ASK + 0.2, 0.0)]));
    e.y += 7.0 * hill(t, 2.95, 3.3);
    let yawn = keys(cx.c, &[(3.9, 0.0), (4.15, 1.0), (4.55, 1.0), (4.75, 0.0)]);
    e.open *= 1.0 - 0.6 * yawn;
    e.y -= 6.0 * yawn;
    idle(&mut e, t, cx, 4.95, 1.4);
    e.lid = 0.25 * keys(t, &[(3.5, 0.0), (3.8, 1.0), (ASK, 1.0), (ASK + 0.2, 0.3), (5.7, 0.3), (5.8, 0.0)]);
    let asleep = keys(t, &[(5.85, 0.0), (6.2, 1.0), (7.0, 1.0), (7.1, 0.2), (7.3, 0.2), (7.42, 0.0)]);
    e.open *= 1.0 - 0.94 * asleep;
    see(&mut e, p, (370.0, 80.0), keys(t, &[(7.0, 0.0), (7.1, 1.0), (7.35, 1.0), (7.5, 0.0)]));
    e.h *= 1.0 - 0.3 * keys(t, &[(7.05, 0.0), (7.12, 1.0), (7.25, 1.0), (7.35, 0.0)]);
    e.joyful(t, 8.0, 9.1, 5.0);
    let (w, c) = (worn_by(t, 1.0, 7.65, 0), cx.c);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| sleep_mask(x, 0x7D63FF, 20.0));
        if t > 1.2 && t < ASK + 0.3 {
            thinned(x, worn_by(t, 1.2, ASK - 0.05, 0), lantern);
        }
        if t > 6.1 && t < 7.0 {
            for i in [0.0, 0.5] {
                let u = (c * 0.7 + i) % 1.0;
                x.words("Z", 104.0 + u * 18.0, 44.0 - u * 26.0, 4.0, SNORE, None, flat);
            }
        }
    }));
    a
}
fn hammock(x: &mut Px, c: C) {
    for i in -34i32..35 {
        let a = i as f64;
        let y = 104.0 - (a / 34.0).powi(2) * 16.0;
        x.rect(80.0 + a, y - 6.0, 1.0, 12.0, if i % 8 < 4 { c } else { light(c, 0.5) });
        x.dot(80.0 + a, y + 5.0, dark(c, 0.4));
    }
    x.line(46.0, 88.0, 38.0, 44.0, 0xD9CDB8);
    x.line(114.0, 88.0, 122.0, 44.0, 0xD9CDB8);
}
fn nest(x: &mut Px) {
    for i in 0..46 {
        let n = i as f64;
        x.line(52.0 + rnd(n) * 50.0, 96.0 + rnd(n + 4.0) * 14.0, 58.0 + rnd(n + 8.0) * 52.0, 98.0 + rnd(n + 12.0) * 14.0, [FEATHER, 0xB98A5A, BARK][i % 3]);
    }
}
fn blanket(x: &mut Px, c: C) {
    block(x, 52.0, 95.0, 56.0, 12.0, light(c, 0.2));
    for q in (0..56).step_by(8).map(f64::from) {
        x.rect(52.0 + q, 95.0, 4.0, 12.0, c);
    }
    x.rect(52.0, 95.0, 56.0, 3.0, 0xF5EFDC);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    // (the masks come down at bedtime)
    let up = keys(t, &[(ASK + 0.2, 21.0), (ASK + 0.55, 0.0), (DAWN, 0.0), (DAWN + 0.25, 21.0)]);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let (job, prop): (_, Art) = match i {
            0 => {
                let j = Job { x: 108.0, y: 318.0 + 3.0 * (clock * 1.8).sin(), s: 0.32, from: 0.75, back: 7.5, right: false };
                let k = j.go(q, cx, i, t);
                q.e.x *= 0.3;
                q.e.lid = 0.3 * k;
                (Some(j), Box::new(move |x: &mut Px| hammock(x, c)))
            }
            1 => {
                let j = Job { x: 232.0, y: 498.0, s: 0.3, from: 0.9, back: 7.45, right: true };
                let k = j.go(q, cx, i, t);
                q.e.x *= 0.3;
                q.e.y += k * 2.0 * (clock * 1.8).sin();
                (Some(j), Box::new(nest))
            }
            _ => {
                q.e.y += 2.5 * (clock * 1.7 + n).sin();
                (None, Box::new(move |x: &mut Px| {
                    blanket(x, c);
                    if t > ASK + 0.9 && t < DAWN {
                        let u = (clock * 0.6 + n * 0.3) % 1.0;
                        x.words("Z", 108.0 + u * 4.0, 62.0 - u * 14.0, 2.0, SNORE, None, flat);
                    }
                }))
            }
        };
        q.e.joyful(t, 7.6, 8.4, 4.0);
        dressed(q, t, i, (0.8, 7.35), job, false, move |x| sleep_mask(x, c, up), prop);
    }
}
