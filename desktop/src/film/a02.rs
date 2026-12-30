//! Red Alert: shutters slam, beacons turn, and the words are up at once. The leader, in a hard hat, waves you to the way out; the
//! others have a loudhailer, the way-out sign and a pot of paint, or wave batons from the shelf.

use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::PURE;
use crate::grp::update::theme::tune;

const HIT: f64 = 0.3;
const PRESS: f64 = 4.6;
const OUT: f64 = 5.15;
const GREEN: C = 0x3DDC84;

pub const SCENE: Scene = Scene {
    id: "A2",
    name: "Red Alert",
    when: When::Urgent,
    len: |_| 7.1,
    wait: Some((3.3, 4.2)),
    read: 0.26,
    tidy: false,
    sounds,
    sample: || Said::new("URGENT \u{b7} ALEX", "Please come downstairs", &["On My Way", "Dismiss"], true),
    paint,
    words: |t, _, g| {
        let k = keys(t, &[(0.08, 0.0), (0.3, 1.0), (5.35, 1.0), (5.85, 0.0)]);
        for i in 0..4 {
            g.with(|g| {
                g.alpha(mix(1.0, 0.13, k));
                g.shift(0.0, 327.0);
                g.scale(1.0, mix(1.0, 0.68, k));
                g.shift(0.0, -327.0 + swing(t, HIT, 6.0, 38.0) * if i % 2 > 0 { 6.0 } else { -6.0 });
                g.msg(i);
            });
        }
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(0.04, 0.0), (0.26, 1.0)]);
        let x = keys(t, &[(OUT, 0.0), (OUT + 0.5, 470.0)]);
        if x < 465.0 {
            // (a long one starts higher, over the shutter, so that it doesn't cover the hard hat)
            let y = (303.0 - g.notice_tall()).min(197.0);
            g.notice(14.0 + x - 18.0 * bump(t, OUT - 0.3, OUT + 0.1), y, 420.0, k, cx.press(t, PRESS, PRESS + 0.28));
        }
    }),
    shake: |t| 7.0 * swing(t, HIT, 8.0, 40.0),
    ..USUAL
};

/// What was hit at `a` swings, less and less: how fast that goes, and how quickly it swings.
pub(super) fn swing(t: f64, a: f64, fades: f64, fast: f64) -> f64 {
    if t < a { 0.0 } else { (-(t - a) * fades).exp() * ((t - a) * fast).sin() }
}
/// A hat (its middle at (80, `y`) in its picture) that's thrown off to the right, `u` of the way.
pub(super) fn toss(x: &mut Px, hat: &Px, y: f64, u: f64, dx: f64) {
    if u >= 1.0 {
        return;
    }
    x.with(|x| {
        x.shift(80.0 + dx + 105.0 * u, y - 70.0 * u * (1.0 - u) * 1.6 + 34.0 * u * u);
        x.turn(2.6 * u);
        x.show(hat, -80.0, -y);
    });
}

fn sounds(_: &Cx) -> Notes {
    let mut l = whoosh(0.05, false, 220.0);
    l.extend(thud(0.27));
    l.extend([(270.0, 90.0, 45.0, 420.0, 0.3, Sine), (330.0, 660.0, 880.0, 260.0, 0.16, Square), (640.0, 880.0, 660.0, 260.0, 0.13, Square), (1500.0, 660.0, 880.0, 260.0, 0.07, Square), (1810.0, 880.0, 660.0, 260.0, 0.06, Square)]);
    l.extend([1.1, 1.5, PRESS, 5.75].into_iter().flat_map(pop));
    l.extend(tune(PRESS + 0.25, &[784.0, 988.0, 1319.0], 0.12, 110.0, Square));
    l.extend(whoosh(OUT, true, 420.0));
    l.push((5400.0, 300.0, 120.0, 420.0, 0.12, Hiss));
    l
}

// ------------------------------------------------------------------------------- the things ---

/// A striped shutter `h` tall, with its edge at the bottom (`upper`) or at the top.
fn shutter(x: &mut Px, y: f64, h: i32, upper: bool) {
    for j in 0..h {
        for i in 0..160 {
            let yellow = (i + if upper { j } else { -j } + 320) % 20 < 10;
            let (a, b) = match j % 6 {
                0 => (0xFFD766, 0x3B3E49),
                5 => (0xA87410, 0x101116),
                _ => (0xE9A91C, 0x23252C),
            };
            x.dot(i as f64, y + j as f64, if yellow { a } else { b });
        }
    }
    let e = if upper { y + h as f64 } else { y - 5.0 };
    x.rect(0.0, e, 160.0, 5.0, 0x6B7080);
    x.rect(0.0, e, 160.0, 1.0, 0xC6CBDA);
    x.rect(0.0, e + 4.0, 160.0, 1.0, 0x2B2E38);
    for i in (6..160).step_by(12) {
        x.rect(i as f64, e + 2.0, 2.0, 1.0, 0x2B2E38);
    }
}
/// A beacon's light over the chat, both ways.
fn beam(x: &mut Px, (a, b): (f64, f64), angle: f64, c: C, k: f64) {
    if k <= 0.0 {
        return;
    }
    for j in 44..189 {
        for i in 0..160 {
            let (dx, dy) = (i as f64 - a, j as f64 - b);
            let q = (dy.atan2(dx) - angle).sin().abs().asin();
            if q < 0.3 && (bay(i, j) + 0.5) / 16.0 < (1.0 - q / 0.3) * (0.62 - 0.42 * dx.hypot(dy) / 150.0) * k {
                x.dot(i as f64, j as f64, c);
            }
        }
    }
}
fn beacon(x: &mut Px, a: f64, b: f64, angle: f64, c: C) {
    x.glow(a, b - 6.0, 15, c, 0.55);
    x.rect(a - 9.0, b - 3.0, 18.0, 4.0, 0x4A4E5C);
    x.rect(a - 9.0, b - 3.0, 18.0, 1.0, 0x9DA3B5);
    let t = tones(c);
    for j in 0..11 {
        let (n, w) = (j as f64, if j < 3 { 4.0 + j as f64 } else { 7.0 });
        x.rect(a - w, b - 14.0 + n, 2.0 * w, 1.0, if j < 2 { t[3] } else { t[2] });
        x.rect(a + w - 2.0, b - 14.0 + n, 2.0, 1.0, t[1]);
    }
    let m = angle.cos() * 4.0;
    x.rect(a + m - 2.0, b - 12.0, 4.0, 8.0, t[4]);
    x.rect(a + m - 1.0, b - 12.0, 2.0, 8.0, PURE);
    x.rect(a - 5.0, b - 12.0, 1.0, 4.0, t[4]);
}
/// The leader's hard hat, standing on `y`.
fn hard_hat(x: &mut Px, y: f64) {
    let t = tones(0xF6BC22);
    x.plate(80.0, y, &[(-22.0, 1.0), (-21.0, -9.0), (-15.0, -17.0), (-6.0, -21.0), (6.0, -21.0), (15.0, -17.0), (21.0, -9.0), (22.0, 1.0)], &t);
    x.rect(76.0, y - 23.0, 8.0, 20.0, 0xFFDA6E);
    x.rect(76.0, y - 23.0, 1.0, 20.0, 0xFFF2C0);
    x.rect(83.0, y - 23.0, 1.0, 20.0, 0xA87410);
    for q in [-1.0, 1.0] {
        x.rect(79.0 + q * 13.0, y - 15.0, 2.0, 12.0, 0xC98E14);
    }
    x.plate(80.0, y, &[(-28.0, 0.0), (28.0, 0.0), (24.0, 4.0), (-24.0, 4.0)], &t);
    x.rect(74.0, y - 9.0, 12.0, 8.0, 0x3B3E49);
    x.disc(80.0, y - 5.0, 3.0, 0xFFF6D0);
}
/// The others' one, a little flatter.
fn their_hat(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 68.0, &[(-22.0, 1.0), (-21.0, -9.0), (-15.0, -15.0), (-6.0, -18.0), (6.0, -18.0), (15.0, -15.0), (21.0, -9.0), (22.0, 1.0)], &t);
    x.rect(76.0, 48.0, 8.0, 18.0, t[3]);
    x.rect(76.0, 48.0, 1.0, 18.0, t[4]);
    x.rect(83.0, 48.0, 1.0, 18.0, t[1]);
    x.plate(80.0, 68.0, &[(-28.0, 0.0), (28.0, 0.0), (24.0, 4.0), (-24.0, 4.0)], &t);
    x.rect(75.0, 60.0, 10.0, 6.0, 0x3B3E49);
    x.disc(80.0, 63.0, 2.0, 0xFFF6D0);
}
/// A baton that lights up, held at (a, b).
fn baton(x: &mut Px, a: f64, b: f64, angle: f64, c: C) {
    let (s, z) = angle.sin_cos();
    x.glow(a + z * 17.0, b + s * 17.0, 13, c, 0.5);
    for (from, to, c, thick) in [(-5.0, 4.0, 0x3B3E49, 5.0), (6.0, 26.0, c, 5.0), (7.0, 25.0, 0xFFF0DC, 2.0)] {
        x.line_by(a + z * from, b + s * from, a + z * to, b + s * to, c, thick);
    }
}

fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = keys(t, &[(0.05, 0.0), (0.3, 1.0), (5.35, 1.0), (5.85, 0.0)]);
    if k <= 0.0 {
        return;
    }
    let bounce = (swing(t, HIT, 9.0, 34.0) * 3.0).max(0.0);
    let safe = ease((t - PRESS - 0.1) / 0.35);
    let (c, a) = (blend(0xFF4636, GREEN, safe), cx.c * 2.3);
    let on = keys(t, &[(0.25, 0.0), (0.6, 1.0), (5.3, 1.0), (5.6, 0.0)]);
    beam(&mut l.b, (18.0, 164.0), a, c, on);
    beam(&mut l.b, (142.0, 164.0), PI - a, c, on);
    if safe > 0.0 {
        // arrows to the way out
        l.b.alpha(safe * keys(t, &[(5.3, 1.0), (5.7, 0.0)]));
        for i in 0..9 {
            let x = (i as f64 * 20.0 + t * 60.0) % 180.0 - 14.0;
            for w in (0..9).map(f64::from) {
                l.b.rect(x + w.min(8.0 - w) * 1.4, 82.0 + w * 2.0, 5.0, 2.0, GREEN);
            }
        }
        l.b.alpha(1.0);
    }
    let m = &mut l.m;
    let (top, foot) = (44.0 - (1.0 - k) * 30.0, 167.0 + (1.0 - k) * 30.0);
    for (x, q) in [(18.0, a), (142.0, PI - a)] {
        beacon(m, x, foot - 5.0 + 20.0 * (1.0 - k), q, c);
    }
    shutter(m, top - bounce, 22, true);
    shutter(m, foot + bounce, 26, false);
    m.clear(0.0, 0.0, 160.0, 44.0);
    m.clear(0.0, 189.0, 160.0, 26.0);
    let u = (t - HIT) / 0.6;
    if u > 0.0 && u < 1.0 {
        for i in 0..8 {
            let x = 8.0 + i as f64 * 21.0 + if i % 2 > 0 { 6.0 * u } else { -6.0 * u };
            m.disc(x, 72.0 + 7.0 * u, 3.0 * (1.0 - u), 0x8E93A8);
            m.disc(x, 160.0 - 5.0 * u, 3.0 * (1.0 - u), 0x8E93A8);
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, c) = (EYES, cx.c);
    let k = keys(t, &[(0.12, 0.0), (0.85, 1.0), (5.7, 1.0), (6.5, 0.0)]);
    let slides = keys(t, &[(0.92, -70.0), (1.12, 15.0), (1.34, 14.0), (1.6, 0.0)]);
    let gone = cl((t - 5.5) / 0.6);
    let safe = keys(t, &[(PRESS + 0.1, 0.0), (PRESS + 0.45, 1.0), (5.6, 1.0), (5.9, 0.0)]);
    e.open = 1.0 - 0.75 * bump(t, 1.05, 1.35);
    e.blink(t, 2.9);
    e.x = 14.0 * safe + 5.0 * ((c - 1.7) * 3.2).sin() * keys(t, &[(1.7, 0.0), (2.0, 1.0), (PRESS - 0.3, 1.0), (PRESS, 0.0)]);
    e.joyful(t, PRESS + 0.5, 6.1, 6.0);
    let mut a = Actor::at(cx.go(k, 224.0, 408.0, 0.896, 0.0), e, Whose::Lead);
    if t < 0.9 || gone >= 1.0 {
        return a;
    }
    a.over = Some(Box::new(move |x| {
        let (o, dx) = (ease((t - 1.45) / 0.3) * (1.0 - ease((t - 5.45) / 0.25)), e.x / SQ);
        if o > 0.02 {
            for q in [-1.0, 1.0] {
                // both ways, and then: that way!
                let there = -0.35 + 0.4 * (t * 9.0 + if q > 0.0 { 0.0 } else { 0.5 }).sin();
                let angle = mix(-PI / 2.0 + q * (0.55 + 0.75 * (c * 5.2).sin()), there, safe);
                baton(x, 80.0 + q * 38.0 + dx - if q < 0.0 { 20.0 * safe } else { 0.0 }, mix(126.0, 91.0, o), angle, blend(0xFF5A2A, GREEN, safe));
            }
            x.thin(o);
        }
        let mut hat = Px::new(160, 160);
        hard_hat(&mut hat, 68.0 + slides);
        toss(x, &hat, 60.0, gone, dx);
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    let safe = keys(t, &[(PRESS + 0.1, 0.0), (PRESS + 0.4, 1.0)]);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c, w) = (i as f64, HATS[i], worn(t, 0.55, 5.5, i));
        if i < 3 {
            let k = keys(t, &[(0.55 + n * 0.2, 0.0), (1.2 + n * 0.2, 1.0), (5.35 + n * 0.12, 1.0), (6.2 + n * 0.12, 0.0)]);
            let (x, y, s) = [(392.0, 350.0, 0.38), (62.0, 350.0, 0.38), (224.0, 500.0, 0.36)][i];
            q.near(cx, i, k, x, y, s, 10.0, 0);
            if i == 2 {
                q.x = mix(q.x, 126.0, ease(k * 2.6) * ease((1.0 - k) * 9.0));
            }
        }
        let holds: Art = match i {
            0 => {
                let shouts = keys(t, &[(1.7, 0.0), (1.9, 1.0), (5.2, 1.0), (5.4, 0.0)]);
                q.e.x -= 8.0 * w;
                q.e.open *= 1.0 - 0.25 * shouts * (0.5 + 0.5 * (clock * 9.0).sin());
                Box::new(move |x| loudhailer(x, clock, shouts > 0.5, c, blend(0xFFC65C, GREEN, safe)))
            }
            1 => {
                q.e.x += 8.0 * w;
                Box::new(move |x| way_out(x, clock, safe))
            }
            2 => {
                let s = 9.0 * (clock * 5.0).sin() * keys(t, &[(1.5, 0.0), (1.8, 1.0), (5.0, 1.0), (5.2, 0.0)]);
                q.e.x += (6.0 + s) * w;
                Box::new(move |x| paint_pot(x, 122.0 + s * 1.3))
            }
            _ => Box::new(move |x| {
                for d in [-1.0, 1.0] {
                    let angle = -PI / 2.0 + mix(d * (0.3 + 0.3 * (clock * 5.2).sin()), 0.4 + 0.25 * (t * 9.0).sin(), safe);
                    baton(x, 80.0 + d * 30.0, 98.0, angle, blend(0xFF5A2A, GREEN, safe));
                }
            }),
        };
        let e = q.e;
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| their_hat(x, c));
            if w > 0.05 {
                thinned(x, w, |x| holds(x));
            }
        }));
    }
}
fn loudhailer(x: &mut Px, clock: f64, loud: bool, c: C, sound: C) {
    x.plate(44.0, 98.0, &[(8.0, -4.0), (8.0, 5.0), (-12.0, 13.0), (-12.0, -12.0)], &tones(c));
    x.rect(29.0, 85.0, 3.0, 27.0, 0xF4F5FA);
    x.rect(52.0, 95.0, 6.0, 7.0, 0x3B3E49);
    x.line_by(46.0, 105.0, 48.0, 114.0, 0x3B3E49, 3.0);
    for n in (0..3).map(f64::from).filter(|_| loud) {
        let u = (clock * 1.6 + n / 3.0) % 1.0;
        let mut a = -0.5f64;
        while a <= 0.5 {
            if rnd(n + a * 9.0) > u * 0.7 {
                x.rect(28.0 - u * 18.0 * a.cos(), 98.0 + u * 22.0 * a.sin() * 1.5 + a.sin() * 12.0, 2.0, 1.0, sound);
            }
            a += 0.05;
        }
    }
}
/// A sign on a stick, with arrows.
fn way_out(x: &mut Px, clock: f64, safe: f64) {
    let y = 112.0 + 4.0 * (clock * 4.0).sin();
    x.rect(79.0, y, 3.0, 34.0, 0x6B7080);
    x.plate(80.0, y + 4.0, &[(-27.0, -11.0), (27.0, -11.0), (27.0, 11.0), (-27.0, 11.0)], &tones(blend(0xE9A91C, 0x23B266, safe)));
    let on = (clock * 2.0) % 1.0 * 4.0;
    for n in (0..3).map(f64::from) {
        for j in (0..9).map(f64::from) {
            x.rect(62.0 + n * 13.0 + on + j.min(8.0 - j), y + j, 4.0, 1.0, 0x15171D);
        }
    }
}
/// A pot of yellow paint, and the roller at `a`.
fn paint_pot(x: &mut Px, a: f64) {
    x.line_by(100.0, 100.0, a, 92.0, 0x6B7080, 2.0);
    x.rect(a - 3.0, 78.0, 8.0, 24.0, 0xA87410);
    x.rect(a - 3.0, 78.0, 6.0, 24.0, 0xFFD766);
    x.rect(a - 3.0, 78.0, 2.0, 24.0, 0xFFF2C0);
    x.plate(46.0, 96.0, &[(-10.0, -6.0), (10.0, -6.0), (8.0, 9.0), (-8.0, 9.0)], &tones(0x8E93A8));
    x.rect(37.0, 90.0, 18.0, 3.0, 0xFFD766);
    x.rect(41.0, 93.0, 3.0, 5.0, 0xFFD766);
}
