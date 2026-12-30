//! Last Round: a timer has gone off. The leader boxes with a punch ball till the bell goes, flops down on the stool in its corner
//! with a towel on, and wins the belt anyway. The others: a sparring partner, one with a towel, the referee at the bell, and signs.

use super::a04::{idle, puffs, swing, tune};
use super::a04b::{PART, Part, behind, cut, fade, news, sign};
use super::bits::*;
use super::t01::steps;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};

/// Its punches; the button; the bell; it sits down; it's up again, and has won.
const PUNCH: [f64; 2] = [0.85, 1.42];
const PRESS: f64 = 4.9;
const BELL: [f64; 4] = [0.7, 0.98, 1.26, PRESS + 0.25];
const SIT: f64 = 2.15;
const UP: f64 = 5.2;
const WAIT: (f64, f64) = (4.3, 4.75);
const CORNER_RED: C = 0xD8403A;

pub const SCENE: Scene = Scene {
    id: "A4C",
    name: "Last Round",
    when: When::Timer,
    len: |_| 8.3,
    wait: Some(WAIT),
    read: 0.8,
    sounds: |_| {
        let mut l: Notes = PUNCH.iter().flat_map(|a| thud(*a)).collect();
        for a in BELL {
            l.extend([(a * 1000.0, 1568.0, 1560.0, 700.0, 0.17, Sine), (a * 1000.0, 2349.0, 2340.0, 360.0, 0.07, Sine)]);
        }
        l.push((SIT * 1000.0, 200.0, 80.0, 260.0, 0.24, Sine));
        l.extend([2600.0, 3200.0, 3800.0, 4400.0].map(|a| (a, 300.0, 220.0, 260.0, 0.07, Hiss)));
        l.push((3000.0, 1800.0, 700.0, 240.0, 0.1, Hiss));
        l.extend(pop(PRESS));
        l.extend(tune(UP + 0.25, &[523.0, 523.0, 659.0, 784.0, 1047.0], 0.13, 120.0, Square));
        l.extend((0..20).map(|i| (5500.0 + i as f64 * 52.0, 1300.0 + 700.0 * rnd(i as f64), 900.0, 40.0, 0.07, Hiss)));
        l
    },
    sample: || Said::new("TIMER", "Workout: 20 minutes are up", &["Stop", "5 More Minutes"], false),
    paint,
    words: |t, _, g| fade(g, there(t), 0.07, |_, _| {}),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| news(t, cx, g, (0.55, PRESS + 0.25), PRESS)),
    ..USUAL
};

fn there(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.5, 1.0), (6.7, 1.0), (7.3, 0.0)])
}

// ---- the hall and the ring

/// Three lamps, a crowd that bobs up and down, and the canvas of the ring.
fn hall(x: &mut Px, c: f64) {
    x.bands(160.0, 44.0, 150.0, &[0x15101F, 0x1C1430, 0x261A40, 0x301F4C]);
    for (a, lean) in [(30.0, -0.16), (80.0, 0.0), (130.0, 0.16)] {
        for j in 44..150 {
            let down = (j - 44) as f64;
            let w = 2.0 + down * 0.2;
            for i in steps(-w, w, 1.0) {
                let px = r(a + i + down * lean);
                if (bay(px as i32, j) + 0.5) / 16.0 < 0.16 {
                    x.dot(px, j as f64, 0xFFF1C8);
                }
            }
        }
    }
    for j in 0..3 {
        for i in 0..19 {
            let (n, px, y) = (i + j * 30, (i * 9 + (j % 2) * 4) as f64, (j * 8) as f64);
            let (up, col) = ((c * 5.0 + n as f64 * 1.7).sin().max(0.0) * 2.0, [0x3A2A58, 0x44306A, 0x2E2148][n as usize % 3]);
            x.disc(px, 132.0 + y - up, 4.0, col);
            x.rect(px - 5.0, 136.0 + y - up, 10.0, 8.0, col);
        }
    }
    x.plate_by(80.0, 158.0, &[(-74.0, 0.0), (74.0, 0.0), (90.0, 31.0), (-90.0, 31.0)], &tones(0xC9CFDD), 0.0, 0.0);
    for i in 0..30 {
        x.rect(rnd(i as f64) * 160.0, 163.0 + rnd(i as f64 + 40.0) * 24.0, 3.0, 1.0, 0xA9B1C4);
    }
    x.oval(80.0, 174.0, 20.0, 6.0, 0x8FA4D8);
    x.oval(80.0, 174.0, 18.0, 5.0, 0xC9CFDD);
}
/// The posts and the three ropes. `sag`: somebody leans on them on the right.
fn ropes(x: &mut Px, t: f64, sag: f64) {
    for (a, c) in [(6.0, 0xD8303A), (154.0, 0x2F66D8)] {
        x.rect(a - 3.0, 112.0, 7.0, 66.0, 0x565B6C);
        x.rect(a - 3.0, 112.0, 2.0, 66.0, 0x9DA3B5);
        x.rect(a - 5.0, 114.0, 11.0, 34.0, c);
        x.rect(a - 5.0, 114.0, 2.0, 34.0, light(c, 0.5));
    }
    for (y, c) in [(119.0, 0xD8303A), (130.0, 0xF4F5FA), (141.0, 0x2F66D8)] {
        for i in 12..149 {
            let n = i as f64;
            let low = ((n - 12.0) / 137.0 * PI).sin() * 2.0 + sag * (-((n - 140.0) / 16.0).powi(2)).exp() * 3.0;
            x.rect(n, y + low + 0.6 * (t * 14.0 + n * 0.2).sin() * bump(t, SIT - 0.1, SIT + 0.7), 1.0, 2.0, c);
        }
    }
}
/// The bell on its board.
fn bell(x: &mut Px, px: f64, y: f64, t: f64) {
    let q: f64 = BELL.iter().filter(|a| t > **a).map(|a| (-(t - a) * 4.0).exp()).sum();
    let at = px + 1.5 * q * (t * 50.0).sin();
    x.rect(px - 15.0, y - 12.0, 30.0, 25.0, 0x5F3516);
    x.rect(px - 15.0, y - 12.0, 30.0, 1.0, 0xA5683A);
    x.disc(at, y, 10.0, 0x8A5A10);
    x.disc(at, y, 9.0, 0xF0C04A);
    x.disc(at - 3.0, y - 3.0, 3.0, 0xFFF1B8);
    x.disc(at, y, 2.0, 0x8A5A10);
    if q > 0.2 {
        for rad in [13.0, 18.0] {
            x.ring(px, y, rad + 3.0 * (1.0 - q), 0xFFE39A);
        }
    }
}
/// The punch ball on its spring. It's knocked out of the way in the end.
fn ball(x: &mut Px, t: f64) {
    let knocks: f64 = PUNCH.iter().map(|h| 0.85 * swing(t, *h, 2.4, 10.0)).sum();
    let a = (0.02 * (t * 3.0).sin() + knocks) * (1.0 - keys(t, &[(UP, 0.0), (UP + 0.3, 1.0)])) + 1.35 * keys(t, &[(UP + 0.1, 0.0), (UP + 0.45, 1.0)]);
    let foot = 106.0;
    x.oval(foot, 186.0, 13.0, 3.0, 0x23262F);
    x.oval(foot, 185.0, 12.0, 2.4, 0x565B6C);
    for i in 0..=30 {
        let u = i as f64 / 30.0;
        let (s, c) = (a * u).sin_cos();
        x.rect(foot + s * u * 42.0 - 1.0 + 1.4 * (i as f64 * 2.2).sin(), 184.0 - c * u * 42.0, 3.0, 2.0, if i % 2 > 0 { 0xE8EAF2 } else { 0x8E93A8 });
    }
    let (px, y) = (foot + a.sin() * 46.0, 184.0 - a.cos() * 46.0);
    x.disc(px, y, 13.0, 0x5A1420);
    x.disc(px, y, 12.0, 0xB8324A);
    x.disc(px - 3.0, y - 3.0, 7.0, 0xE0606E);
    x.disc(px - 5.0, y - 6.0, 2.0, 0xFFD0D6);
    x.rect(px - 12.0, y, 24.0, 1.0, 0x7A2233);
}
fn stool(x: &mut Px, px: f64) {
    for q in [-1.0, 1.0] {
        x.line_by(px + q * 8.0, 172.0, px + q * 12.0, 188.0, 0x8E93A8, 2.0);
    }
    x.rect(px - 9.0, 180.0, 19.0, 1.0, 0x8E93A8);
    x.oval(px, 171.0, 14.0, 4.0, 0x7A1420);
    x.oval(px, 170.0, 14.0, 3.4, CORNER_RED);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = there(t);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k, |x| hall(x, cx.c));
    let team = cx.others() > 0;
    l.m.with(|x| {
        x.shift(0.0, r((1.0 - keys(t, &[(0.1, 0.0), (0.5, 1.0), (6.6, 1.0), (7.15, 0.0)])) * 110.0));
        ropes(x, t, if team { 1.0 } else { 0.0 });
        ball(x, t);
        stool(x, if team { 59.0 } else { 50.0 });
        bell(x, 24.0, 101.0, t);
    });
    for h in PUNCH {
        puffs(&mut l.m, (97.0, 150.0), (t - h) / 0.4, 6, 10.0, [0xFFE39A, 0xFFFFFF]);
    }
    if t > UP + 0.2 {
        for i in 0..46 {
            let n = i as f64;
            let u = (t - UP - 0.2 - rnd(n) * 0.5) / 1.5;
            if u > 0.0 && u <= 1.0 {
                l.f.rect(rnd(n + 9.0) * 160.0 + 6.0 * (u * 9.0 + n).sin(), 88.0 + 104.0 * u * (0.7 + 0.3 * rnd(n + 3.0)), 2.0, 3.0 * (t * 9.0 + n).sin().abs() + 1.0, [0xF2C63A, CORNER_RED, 0x4C86EA, 0xF4F5FA][i % 4]);
            }
        }
    }
    cut(&mut l.m);
    cut(&mut l.f);
}

// ---- the leader

/// A boxing glove, its thumb on the `side` away from it.
fn glove(x: &mut Px, px: f64, y: f64, c: C, side: f64) {
    x.disc(px, y, 12.0, dark(c, 0.55));
    x.disc(px, y, 11.0, c);
    x.disc(px - 3.0, y - 3.0, 6.0, light(c, 0.28));
    x.disc(px - side * 9.0, y + 3.0, 5.0, dark(c, 0.2));
    x.rect(px - 7.0, y + 9.0, 14.0, 6.0, 0xF4F5FA);
    x.rect(px - 7.0, y + 13.0, 14.0, 2.0, 0x9DA3B5);
}
/// A boxer's padded headgear.
fn headgear(x: &mut Px, c: C) {
    let t = tones(c);
    for a in steps(PI * 0.9, PI * 2.1, 0.02) {
        for n in 0..6 {
            let far = n as f64;
            x.rect(80.0 + a.cos() * (28.0 + far), 82.0 + a.sin() * (20.0 + far), 2.0, 2.0, if n > 4 { t[3] } else if n < 1 { t[0] } else { t[2] });
        }
    }
    x.rect(70.0, 58.0, 20.0, 4.0, 0xF4F5FA);
}
fn towel_and_sweat(x: &mut Px, t: f64) {
    if t > 2.4 && t < 5.2 {
        for i in 0..46 {
            let n = i as f64;
            x.rect(57.0 + n, 52.0 + 3.0 * (n / 45.0 * TAU).sin(), 1.0, 8.0, if i % 9 < 2 { 0x4C86EA } else { 0xF4F5FA });
        }
    }
    if t > 1.7 && t < 3.0 {
        for i in 0..3 {
            let n = i as f64;
            x.rect(50.0 + n * 30.0, 66.0 + 34.0 * ((t * 1.2 + n / 3.0) % 1.0), 2.0, 4.0, 0x8FC0F2);
        }
    }
}
fn belt(x: &mut Px) {
    x.rect(46.0, 100.0, 68.0, 9.0, 0x3A2414);
    x.rect(46.0, 100.0, 68.0, 1.0, 0x8A5A2C);
    x.oval(80.0, 104.0, 13.0, 10.0, 0x8A5A10);
    x.oval(80.0, 104.0, 12.0, 9.0, 0xF0C04A);
    x.spark(80.0, 104.0, 5.0, 0xFFF6D0);
    for q in [-24.0, 24.0] {
        x.disc(80.0 + q, 104.0, 4.0, 0xF0C04A);
    }
}
/// How tired it is, and how far it has won.
fn tired(t: f64) -> f64 {
    keys(t, &[(1.5, 0.0), (1.8, 1.0), (UP, 1.0), (UP + 0.2, 0.0)])
}
fn won(t: f64) -> f64 {
    keys(t, &[(UP + 0.1, 0.0), (UP + 0.4, 1.0), (6.5, 1.0), (6.8, 0.0)])
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.08, 0.0), (0.8, 1.0), (6.75, 1.0), (7.65, 0.0)]);
    let down = keys(t, &[(1.75, 0.0), (SIT, 1.0)]);
    let sit = keys(t, &[(1.75, 0.0), (SIT, 1.0), (UP - 0.02, 1.0), (UP + 0.3, 0.0)]);
    let (w, win) = (tired(t), won(t));
    let boxes = keys(t, &[(0.72, 196.0), (0.85, 214.0), (1.0, 196.0), (1.3, 196.0), (1.42, 214.0), (1.7, 190.0)]);
    let x = mix(mix(boxes, if cx.others() > 0 { 166.0 } else { 140.0 }, sit), 212.0, win);
    let y = mix(404.0, 428.0, sit) - 26.0 * (PI * down).sin() + 4.0 * (t * 5.0).sin() * w - 14.0 * ((t - UP) * 6.0).sin().abs() * win;
    e.lid = 0.45 * w;
    e.open = (1.0 - 0.25 * w) * (1.0 - 0.6 * bump(t, SIT - 0.03, SIT + 0.3));
    e.roll = 0.13 * w * (t * 1.7).sin();
    e.x = keys(t, &[(0.4, 0.0), (0.6, 10.0), (1.4, 10.0), (1.6, 0.0)]);
    // (a splash of cold water)
    e.open *= 1.0 - 0.7 * bump(t, 3.0, 3.5);
    if t > 3.2 && t < 3.9 {
        e.lid *= 1.0 - bump(t, 3.2, 3.9);
        e.x += 9.0 * (t * 28.0).sin() * bump(t, 3.25, 3.75);
    }
    e.joyful(t, UP + 0.15, 7.5, 0.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(cx.go(k, x, y, 0.7, 0.0), e, Whose::Lead);
    let on = keys(t, &[(0.25, 0.0), (0.5, 1.0), (6.6, 1.0), (6.95, 0.0)]);
    a.held(on, move |x| kit(x, t, &e));
    a
}
/// All it wears: the headgear, the gloves, the towel, the water, the belt.
fn kit(x: &mut Px, t: f64, e: &Pair) {
    let (w, win) = (tired(t), won(t));
    x.with(|x| {
        x.shift(r(e.x / SQ), r(e.y / SQ));
        headgear(x, CORNER_RED);
    });
    let jab: f64 = PUNCH.iter().map(|h| keys(t, &[(h - 0.16, 0.0), (*h, 1.0), (h + 0.2, 0.0)])).sum();
    let b = (t * 5.0).sin() * 2.0;
    glove(x, mix(mix(54.0, 44.0, w), 48.0, win), mix(mix(108.0, 124.0 + b, w), 52.0, win), CORNER_RED, -1.0);
    glove(x, mix(mix(106.0 + 16.0 * jab, 118.0, w), 114.0, win), mix(mix(106.0 - 8.0 * jab, 124.0 - b, w), 52.0, win), CORNER_RED, 1.0);
    if w > 0.3 && win < 0.1 {
        towel_and_sweat(x, t);
    }
    if t > 2.9 && t < 3.5 {
        for i in 0..30 {
            let n = i as f64;
            let u = (t - 2.9) * 2.6 - rnd(n) * 0.5;
            if u > 0.0 && u < 1.0 {
                x.disc(mix(30.0, 80.0 + (rnd(n + 5.0) - 0.5) * 60.0, u), mix(50.0, 76.0, u) - 14.0 * (PI * u).sin() + 30.0 * (u - 0.7).max(0.0), 2.0, if i % 2 > 0 { 0xCFE6FF } else { 0x8FC0F2 });
            }
        }
    }
    if win > 0.0 {
        belt(x);
    }
}

// ---- the others

fn cap(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 67.0, &[(-20.0, 1.0), (-18.0, -10.0), (-6.0, -15.0), (8.0, -15.0), (19.0, -9.0), (20.0, 1.0)], &t);
    x.plate(80.0, 67.0, &[(6.0, -2.0), (30.0, 0.0), (30.0, 4.0), (6.0, 4.0)], &t);
}
/// A towel, flapped to fan the leader.
fn towel(x: &mut Px, c: f64, col: C) {
    let a = (c * 9.0).sin();
    for i in 0..24 {
        for j in 0..24 {
            let n = i as f64;
            let y = 86.0 + j as f64 + a * n * 0.5 + 2.0 * (n * 0.3 - c * 9.0).sin();
            x.dot(108.0 + n, y, if j == 3 || j == 20 { col } else if (i + j) % 9 == 0 { 0xD9DEEA } else { 0xF4F5FA });
        }
    }
}
/// The referee's bow tie, and the hammer for the bell.
fn hammer(x: &mut Px, t: f64, c: C) {
    let hit = BELL.iter().map(|a| keys(t, &[(a - 0.14, 0.0), (*a, 1.0), (a + 0.2, 0.0)])).fold(0.0, f64::max);
    let (s, z) = (-2.3 - 0.75 * hit).sin_cos();
    x.plate(80.0, 98.0, &[(-3.0, 0.0), (-12.0, -5.0), (-12.0, 6.0), (-3.0, 2.0), (3.0, 2.0), (12.0, 6.0), (12.0, -5.0), (3.0, 0.0)], &tones(c));
    let (px, y) = (54.0 + z * 26.0, 100.0 + s * 26.0);
    x.line_by(54.0, 100.0, px, y, 0xC98A4B, 3.0);
    x.plate(px, y, &[(-8.0, -6.0), (8.0, -6.0), (8.0, 6.0), (-8.0, 6.0)], &tones(0x8E93A8));
}
/// The sparring partner's gloves, up and then hanging down; it's worn out too.
fn sparring(x: &mut Px, t: f64, c: f64, col: C) {
    let w = keys(t, &[(1.7, 0.0), (2.2, 1.0), (5.35, 1.0), (5.6, 0.0)]);
    let (j, b) = (5.0 * (t * 13.0).sin() * (1.0 - w), w * (t * 5.0).sin() * 2.0);
    glove(x, mix(50.0 + j, 36.0, w), mix(104.0, 122.0, w) + b, col, -1.0);
    glove(x, mix(108.0 - j, 124.0, w), mix(104.0, 120.0, w) - b, col, 1.0);
    if w > 0.5 {
        x.rect(48.0, 64.0 + 30.0 * ((c * 1.1) % 1.0), 2.0, 4.0, 0x8FC0F2);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let part = match i {
            0 => Part { a: 0.5, b: 6.2, at: Some((374.0, keys(t, &[(1.6, 404.0), (2.3, 440.0)]), 0.44)), look: Some((200.0, 400.0)), ..PART },
            1 => Part { a: 1.35, b: 6.3, at: Some((46.0, 404.0, 0.4)), look: Some((150.0, 430.0)), ..PART },
            2 => Part { a: 0.1, out: 0.6, b: 6.4, at: Some((120.0, 302.0, 0.34)), way: (1, 1), look: Some((60.0, 290.0)), ..PART },
            _ => Part { a: 0.9, b: 6.4, ..PART },
        };
        let (k, on) = part.join(q, t, cx, i);
        if i == 0 {
            let w = keys(t, &[(1.7, 0.0), (2.2, 1.0), (5.3, 1.0), (5.6, 0.0)]);
            q.e.lid = q.e.lid.max(0.42 * w * (1.0 - q.e.joy));
            q.e.roll = 0.14 * w * k;
            q.y += k * 3.0 * (t * 5.0).sin() * w;
        } else if i > 2 {
            q.e.y -= k * 2.0 * (t * 4.0 + n).sin().abs();
        }
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        match i {
            0 => {
                q.hat(on, move |x| headgear(x, c));
                q.held(on, move |x| sparring(x, t, clock, c));
            }
            1 => {
                q.hat(on, move |x| cap(x, c));
                q.held(on, move |x| towel(x, clock, c));
            }
            2 => {
                q.hat(on, |x| x.plate(80.0, 67.0, &[(-15.0, 1.0), (-14.0, -8.0), (-5.0, -13.0), (5.0, -13.0), (14.0, -8.0), (15.0, 1.0)], &tones(0x23262F)));
                q.held(on, move |x| hammer(x, t, c));
            }
            _ => q.held(on, move |x| sign(x, 80.0 + 4.0 * (t * 2.5 + n).sin(), 98.0, if t > UP { "YES!" } else { "END" }, c)),
        }
    }
}
