//! Runaway Alarm: a timer has gone off. The alarm clock bolts across the messages with its bells going, and knocks them about.
//! The leader runs after it, sits on it till it's quiet, and it walks off. The others help with a net, a pillow and a level.

use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Sine, Square};

/// Where the clock lands, and when.
const HOP: [(f64, f64, f64); 8] = [(0.22, 84.0, 44.0), (0.6, 84.0, 144.0), (1.05, 34.0, 162.0), (1.5, 96.0, 152.0), (1.95, 134.0, 174.0), (2.4, 66.0, 186.0), (2.85, 26.0, 172.0), (3.3, 84.0, 187.0)];
/// The leader sits down on it; it's quiet; one last ding; the button.
const SIT: f64 = 3.68;
const QUIET: f64 = 4.15;
const DING: f64 = 4.5;
const PRESS: f64 = 5.0;
const WAIT: (f64, f64) = (4.28, 4.42);
/// What it does to each message: when, how far it's turned, how far it's pushed.
const KICKS: [&[(f64, f64, f64)]; 4] = [&[(1.5, 0.035, 8.0)], &[(0.6, 0.05, 4.0), (1.5, -0.085, 10.0)], &[(1.05, -0.09, -6.0), (1.95, 0.06, 14.0)], &[(1.95, -0.05, 4.0), (2.4, 0.1, -6.0), (2.85, -0.075, -10.0), (3.3, -0.03, 6.0)]];

pub const SCENE: Scene = Scene {
    id: "A4",
    name: "Runaway Alarm",
    when: When::Timer,
    len: |_| 7.6,
    wait: Some(WAIT),
    read: 0.95,
    sounds: |_| {
        let mut l = whoosh(0.2, false, 360.0);
        l.extend(HOP[1..].iter().map(|h| (h.0 * 1000.0, 240.0, 110.0, 90.0, 0.2, Sine)));
        l.extend((0..36).map(|i| {
            let (a, b) = if i % 2 == 1 { (1980.0, 1960.0) } else { (2350.0, 2330.0) };
            (600.0 + i as f64 * 86.0, a, b, 64.0, if i > 31 { 0.05 } else { 0.1 }, Square)
        }));
        l.extend([(3680.0, 260.0, 70.0, 260.0, 0.28, Sine), (3700.0, 1300.0, 1250.0, 380.0, 0.05, Square), (DING * 1000.0, 2093.0, 2080.0, 900.0, 0.18, Sine)]);
        l.extend(pop(PRESS));
        l.extend((0..6).map(|i| (5700.0 + i as f64 * 140.0, 700.0 + (i % 2) as f64 * 160.0, 500.0, 50.0, 0.09, Sine)));
        l.extend(tune(5.75, &[523.0, 659.0, 784.0, 1047.0], 0.06, 120.0, Sine));
        l
    },
    sample: || Said::new("TIMER", "Pasta: 10 minutes are up", &["Stop", "5 More Minutes"], false),
    paint,
    words,
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(0.6, 0.0), (0.95, 1.0), (PRESS + 0.35, 1.0), (PRESS + 0.65, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, PRESS, PRESS + 0.28));
    }),
    ..USUAL
};

// ---- what several of the announcements have

/// A knock at `a` that swings to and fro and dies away: how fast it dies, how fast it swings.
pub(super) fn swing(t: f64, a: f64, dies: f64, fast: f64) -> f64 {
    if t < a { 0.0 } else { (-(t - a) * dies).exp() * ((t - a) * fast).sin() }
}
/// A row of dust puffs along the floor, `u` of the way through.
pub(super) fn puffs(x: &mut Px, (px, py): (f64, f64), u: f64, many: i32, far: f64, cols: [C; 2]) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in 0..many {
        let n = i as f64;
        let q = (n / (many - 1) as f64 - 0.5) * 2.0;
        x.disc(px + q * far * (0.3 + u), py - rnd(n + 3.0) * 7.0 * u, (2.6 + rnd(n)) * (1.0 - u), cols[i as usize % 2]);
    }
}
pub(super) const DUST: [C; 2] = [0xC9CBDA, 0x8E93A8];
/// A tune from `a` on, a note each `step` ms.
pub(super) fn tune(a: f64, notes: &[f64], loud: f64, step: f64, what: crate::grp::update::Noise) -> Notes {
    notes.iter().enumerate().map(|(i, n)| (a * 1000.0 + i as f64 * step, *n, *n, step * 0.85, loud, what)).collect()
}
/// While the story waits, someone still blinks now and then: `first` s into it, and every few seconds.
pub(super) fn idle(e: &mut Pair, t: f64, cx: &Cx, end: f64, first: f64) {
    let waited = cx.c - t;
    if waited > 0.5 && t < end + 0.15 {
        e.open *= 1.0 - 0.94 * bump(waited % 3.7, first, first + 0.23) * (1.0 - ease((t - end) / 0.15));
    }
}
/// How tall `G::notice` is with these words, when it's `w` wide.
pub(super) fn card_tall(cx: &Cx, w: f64) -> f64 {
    let s = &cx.said;
    let lines: usize = s.text.trim().lines().enumerate().map(|(n, l)| crate::bubble::wrap(l.trim(), if n > 0 { 16.5 } else { 16.5 * 1.06 }, w as f32 - 36.0).iter().filter(|l| !l.trim().is_empty()).count()).sum();
    34.0 + lines.min(3) as f64 * 24.0 + if s.btn.is_empty() { 14.0 } else { 48.0 }
}

// ---- the clock

/// Where it is, in squares, and how far it's squashed by landing.
fn place(t: f64) -> (f64, f64, f64) {
    if t <= HOP[0].0 {
        return (84.0, 30.0, 0.0);
    }
    for (i, w) in HOP.windows(2).enumerate() {
        let ((a, x, y), (b, x1, y1)) = (w[0], w[1]);
        if t < b {
            let u = (t - a) / (b - a);
            let arch = 4.0 * u * (1.0 - u);
            return if i == 0 { (84.0, mix(y, y1, u * u), 0.0) } else { (mix(x, x1, u), mix(y, y1, u) - 13.0 * arch * 0.9, 1.0 - arch) };
        }
    }
    (84.0, 187.0, 1.0)
}
/// Where the one behind it has got to: a little late, and round the corners smoothly.
fn chase(t: f64) -> (f64, f64) {
    let l = (0..14).map(|i| place((t - 0.1 - 0.55 * i as f64 / 14.0).max(0.6)));
    l.fold((0.0, 0.0), |s, p| (s.0 + p.0 / 14.0, s.1 + p.1 / 14.0))
}
struct Clock {
    /// how hard it rings
    ring: f64,
    t: f64,
    squash: f64,
    /// which foot is up, and how far
    step: f64,
    turn: f64,
}
/// An alarm clock with two bells and two feet, standing at (px, py).
fn clock(x: &mut Px, px: f64, py: f64, o: &Clock) {
    let mut l = Px::new(64, 64);
    let (c, f, t) = (32.0, 60.0, tones(0xE2483D));
    let shake = o.ring * 1.2 * (o.t * 46.0).sin();
    for q in [-1.0, 1.0] {
        let u = if q * o.step > 0.0 { o.step.abs() * 4.0 } else { 0.0 };
        l.line_by(c + q * 8.0, f - 7.0, c + q * 11.0, f - 1.0 - u, 0x8A5A10, 3.0);
        l.rect(c + q * 11.0 - 3.0, f - 1.0 - u, 6.0, 2.0, 0xD99A1C);
    }
    l.line_by(c - 6.0, f - 41.0, c + 6.0, f - 41.0, 0xA87410, 2.0);
    for q in [-1.0, 1.0] {
        l.line_by(c + q * 7.0, f - 40.0, c + q * 9.0, f - 36.0, 0xA87410, 2.0);
    }
    for q in [-1.0, 1.0] {
        let (bx, by) = (c + q * 11.0, f - 31.0 - if shake * q > 0.0 { 1.0 } else { 0.0 });
        l.line_by(c + q * 7.0, f - 26.0, bx, by, 0x8A5A10, 2.0);
        for k in 0..7 {
            let k = k as f64;
            let w = 7.0 * (1.0 - ((6.0 - k) / 7.2).powi(2)).sqrt();
            for i in -r(w) as i32..r(w) as i32 {
                let i = i as f64;
                l.rect(bx + i - q * (k - 6.0) * 0.3, by - 6.0 + k + q * i * 0.35, 1.0, 2.0, if i < -w * 0.3 { 0xFFE39A } else if i > w * 0.45 { 0xB07A12 } else { 0xF0B52E });
            }
        }
    }
    l.rect(c - 1.0, f - 36.0, 2.0, 8.0, 0x6B7080);
    l.rect(c - 2.0 + shake * 3.0, f - 39.0, 4.0, 4.0, 0xC6CBDA);
    let y = f - 15.0;
    l.disc(c, y, 15.0, t[0]);
    l.disc(c, y, 14.0, t[1]);
    l.disc(c - 0.6, y - 0.6, 13.0, t[2]);
    l.ring(c, y, 12.5, t[3]);
    l.disc(c, y, 11.0, 0x8D3A30);
    l.disc(c, y, 10.0, 0xF5EFDC);
    for i in 0..12 {
        let (s, z) = (i as f64 / 12.0 * TAU).sin_cos();
        let q = if i % 3 > 0 { 1.0 } else { 2.0 };
        l.rect(c + z * 8.4 - 0.5, y + s * 8.4 - 0.5, q, q, 0x5A4A3A);
    }
    l.line_by(c, y, c, f - 21.0, 0x23252C, 2.0);
    l.line_by(c, y, c + 5.0, f - 12.0, 0x23252C, 2.0);
    let (s, z) = (o.t * 3.0).sin_cos();
    l.line(c, y, c + s * 7.0, y - z * 7.0, 0xE2483D);
    l.rect(c - 1.0, f - 16.0, 2.0, 2.0, 0xD99A1C);
    l.rect(c - 9.0, f - 24.0, 3.0, 2.0, 0xFFC8BE);
    x.with(|x| {
        x.shift(r(px + shake * 0.8), r(py));
        x.turn(o.turn);
        x.scale(1.0 + 0.22 * o.squash, 1.0 - 0.26 * o.squash);
        x.show(&l, -32.0, -60.0);
    });
    if o.ring > 0.3 {
        for q in [-1.0, 1.0] {
            for i in 0..2 {
                let far = 5.0 + i as f64 * 4.0 + (o.t * 9.0) % 3.0;
                for k in -3..=3 {
                    let (s, z) = (if q > 0.0 { -0.7 } else { PI + 0.7 } + k as f64 * 0.13).sin_cos();
                    x.dot(px + q * 12.0 + z * far, py - 34.0 + s * far, if i > 0 { 0xC99A3A } else { 0xFFE39A });
                }
            }
        }
    }
}

// ---- the scene

fn words(t: f64, _: &Cx, g: &mut G) {
    let down = 115.0 * keys(t, &[(0.62, 0.0), (1.0, 1.0), (5.35, 1.0), (6.1, 0.0)]);
    for (i, l) in KICKS.iter().enumerate() {
        let (mut a, mut x, mut b, mut was) = (0.0, 0.0, 0.0, (0.0, 0.0));
        for (s, turn, push) in *l {
            let k = ease((t - s) / 0.16);
            if t > *s {
                a = mix(was.0, *turn, k) + swing(t, *s, 7.0, 20.0) * 0.04;
                x = mix(was.1, *push, k);
            }
            b += 5.0 * swing(t, *s, 8.0, 24.0);
            was = (*turn, *push);
        }
        let f = 1.0 - ease((t - 5.4 - i as f64 * 0.1) / 0.4);
        let (_, y, _, h) = g.place(i);
        g.with(|g| {
            g.alpha(mix(1.0, 0.62, down / 112.0));
            g.shift(x * f, down + b);
            g.about(200.0, y + h / 2.0, a * f, 1.0);
            g.msg(i);
        });
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if t < 0.2 {
        return;
    }
    let m = &mut l.m;
    for h in &HOP[1..] {
        puffs(m, (h.1, h.2), (t - h.0) / 0.4, 7, 14.0, DUST);
    }
    let (x, y, s) = place(t);
    let sit = keys(t, &[(SIT - 0.12, 0.0), (SIT, 1.0), (SIT + 0.16, 0.72), (5.25, 0.72), (5.5, 0.0)]);
    let away = keys(t, &[(5.65, 0.0), (6.75, 1.0)]);
    let walks = away > 0.0 && away < 1.0;
    let walk = |k: f64| if walks { k * (t * 11.0).sin() } else { 0.0 };
    let ding = if t > DING && t < DING + 0.3 { 0.5 * (1.0 - (t - DING) / 0.3) } else { 0.0 };
    let ring = if t < 0.6 { 0.4 } else if t < SIT { 1.0 } else { keys(t, &[(SIT, 0.85), (QUIET, 0.0)]) + ding };
    let x = x + 100.0 * away;
    if x < 180.0 {
        clock(m, x, y - walk(1.5).abs(), &Clock {
            ring,
            t: t.min(QUIET + 0.4),
            squash: if t < 3.3 { 0.55 * (s - 0.4).max(0.0) } else { sit - 0.4 * bump(t, DING - 0.02, DING + 0.22) },
            step: walk(1.0),
            turn: if t < 3.3 && t > 0.6 { 0.16 * (t * 7.0).sin() } else { walk(0.06) },
        });
    }
    if t > QUIET && t < 5.2 {
        for (i, q) in [(0.0, -1.0), (1.0, 1.0)] {
            m.steam(cx.c, QUIET + i * 0.25, (84.0 + q * 22.0, 172.0), (q * 12.0, -10.0), 0.7, 6, DUST, i);
        }
    }
    m.clear(0.0, 0.0, 160.0, 44.0);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, h) = (EYES, cx.home);
    let (gx, gy) = chase(t.min(3.4));
    let k = keys(t, &[(0.3, 0.0), (1.15, 1.0)]);
    let q = keys(t, &[(2.95, 0.0), (SIT, 1.0)]);
    let back = keys(t, &[(5.2, 0.0), (6.1, 1.0)]);
    let mut x = mix(gx, 84.0, q) * CP;
    let mut y = (mix(gy - 16.0, 137.0, q) - 15.0 * (PI * q).sin() * (1.0 - q * 0.5)).max(103.0) * CP;
    let shaken = if t > SIT { keys(t, &[(SIT, 1.0), (QUIET, 0.0)]) } else { 0.0 };
    y += 11.0 * keys(t, &[(SIT - 0.05, 0.0), (SIT + 0.05, 1.0), (SIT + 0.2, 0.25), (5.1, 0.25), (5.3, 0.0)]) - 13.0 * bump(t, DING, DING + 0.3);
    x += 2.4 * shaken * (t * 46.0).sin();
    let way = |a: f64, b: f64| mix(mix(a, b, k), a, back);
    let p = Spot { x: way(h.x, x), y: way(h.y, y), s: way(h.s, mix(0.66, 0.8, q)) };
    if t < 3.0 && t > 0.4 {
        let (cx, cy, _) = place(t);
        let on = cl((t - 0.4) / 0.4);
        e.x += on * 14.0 * ((cx * CP - p.x) / 60.0).tanh();
        e.y += on * 10.0 * ((cy * CP - 60.0 - p.y) / 60.0).tanh();
    }
    e.open = 1.0 - 0.5 * keys(t, &[(SIT - 0.05, 0.0), (SIT + 0.05, 1.0), (QUIET, 0.9), (QUIET + 0.2, 0.0)]);
    e.size = 1.0 + 0.13 * bump(t, DING - 0.03, DING + 0.45);
    e.y += keys(t, &[(QUIET + 0.05, 0.0), (QUIET + 0.25, 8.0), (DING, 8.0), (DING + 0.1, 0.0)]);
    if t > DING + 0.45 {
        e.joyful(t, DING + 0.5, 5.5, 4.0);
    }
    e.x += 16.0 * keys(t, &[(5.9, 0.0), (6.1, 1.0), (6.5, 1.0), (6.9, 0.0)]);
    e.blink(t, 6.75);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    Actor::at(p, e, Whose::Lead)
}

// ---- the others

fn muffs(x: &mut Px, c: C) {
    let t = tones(c);
    let mut a = PI;
    while a <= TAU {
        x.rect(80.0 + a.cos() * 30.0 - 1.0, 82.0 + a.sin() * 24.0 - 1.0, 3.0, 3.0, t[1]);
        a += 0.03;
    }
    for d in [-31.0, 31.0] {
        x.oval(80.0 + d, 83.0, 8.0, 10.0, t[0]);
        x.oval(80.0 + d, 83.0, 7.0, 9.0, t[2]);
        x.oval(79.0 + d, 80.0, 4.0, 5.0, t[3]);
    }
}
/// A net on a pole: `sw` from drawn back (under 0) to over its own head (1), then lifted off again.
fn net(x: &mut Px, sw: f64, lift: f64, c: C) {
    let a = mix(-2.35, -1.571, sw.max(0.0)) + sw.min(0.0) * 0.8;
    let on = cl((sw - 0.75) * 4.0) * (1.0 - lift);
    let (px, py) = (mix(80.0 + a.cos() * 50.0, 80.0, on), mix(96.0 + a.sin() * 44.0, 62.0, on) - 22.0 * lift);
    let (ex, ey) = (mix(px, 104.0, on), mix(py, 68.0, on));
    x.line_by(109.0, 114.0, ex, ey, 0x5F3818, 4.0);
    x.line_by(109.0, 113.0, ex, ey - 1.0, 0xD9A066, 2.0);
    let (wide, deep) = (mix(16.0, 31.0, on.max(lift * 0.6)), mix(24.0, 44.0, on));
    let way = if sw < 0.5 { -1.0 } else { 1.0 };
    let most = wide as i32;
    for y in (0..).step_by(3).take_while(|y| (*y as f64) < deep) {
        let edge = wide * (1.0 - (y as f64 / deep).powi(2) * 0.85).sqrt();
        for n in (-most..=most).filter(|n| (n.abs() as f64) < edge && ((n + y + 90) % 6 == 0 || (n - y + 90) % 6 == 0)) {
            x.dot(px + n as f64, py + y as f64 * way, 0xE8EAF2);
            x.dot(px + n as f64, py + (y + 1) as f64 * way, 0xA9B1C4);
        }
    }
    x.ring_by(px, py, (wide, 5.0), c, 2.0);
}
fn pillow(x: &mut Px, px: f64, py: f64, c: C) {
    x.plate(px, py, &[(-13.0, -17.0), (-9.0, -15.0), (9.0, -15.0), (13.0, -17.0), (12.0, -9.0), (12.0, 9.0), (13.0, 17.0), (9.0, 15.0), (-9.0, 15.0), (-13.0, 17.0), (-12.0, 9.0), (-12.0, -9.0)], &tones(0xD9DEEA));
    for j in 0..5 {
        x.rect(px - 10.0, py - 12.0 + j as f64 * 6.0, 20.0, 2.0, c);
    }
}
/// A spirit level, to set the messages straight with.
fn level(x: &mut Px, push: f64, bubble: f64) {
    let a = 34.0 - push;
    x.rect(a, 96.0, 34.0, 9.0, 0x5F4508);
    x.rect(a, 96.0, 34.0, 8.0, 0xF2C63A);
    x.rect(a, 96.0, 34.0, 1.0, 0xFFF3B0);
    x.rect(a + 11.0, 98.0, 12.0, 4.0, 0x8FF0B8);
    x.rect(a + 16.0 + r(3.0 * bubble), 98.0, 3.0, 3.0, 0xFFFFFF);
    x.rect(a + 14.0, 98.0, 1.0, 4.0, 0x23252C);
    x.rect(a + 20.0, 98.0, 1.0, 4.0, 0x23252C);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let loud = keys(t, &[(0.5, 0.0), (0.7, 1.0), (QUIET - 0.1, 1.0), (QUIET + 0.1, 0.0)]);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        if i > 1 {
            q.x += 1.3 * (t * 44.0 + n * 2.0).sin() * loud;
        }
        match i {
            0 => {
                let w = worn(t, 2.0, 4.4, 0);
                let k = keys(t, &[(2.0, 0.0), (2.85, 1.0), (4.35, 1.0), (5.1, 0.0)]);
                let sw = keys(t, &[(2.85, 0.0), (3.0, -0.35), (3.2, 1.0)]);
                let lift = keys(t, &[(4.05, 0.0), (4.35, 1.0)]);
                q.near(cx, i, k, 388.0, 430.0, 0.46, 16.0, if t > 4.0 { 2 } else { 0 });
                q.e.open *= 1.0 - 0.5 * bump(t, 3.15, 3.45);
                q.e.x += k * keys(t, &[(2.85, -10.0), (3.3, 0.0), (3.7, 9.0), (4.1, -9.0), (4.4, 0.0)]);
                q.over = Some(Box::new(move |x| thinned(x, w, |x| net(x, sw, lift, c))));
            }
            1 => {
                let w = worn(t, 0.75, 5.05, 0) * loud;
                let k = keys(t, &[(2.85, 0.0), (3.65, 1.0), (4.95, 1.0), (5.75, 0.0)]);
                let h = keys(t, &[(3.5, 0.0), (3.75, 1.0), (QUIET + 0.1, 1.0), (QUIET + 0.4, 0.0)]);
                q.near(cx, i, k, 62.0, 452.0, 0.44, 16.0, 2);
                q.look(k, 240.0, 470.0);
                q.e.open *= 1.0 - 0.45 * h * loud;
                let e = q.e;
                let has = keys(t, &[(2.75, 0.0), (3.1, 1.0), (5.0, 1.0), (5.3, 0.0)]);
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| muffs(x, c));
                    thinned(x, has, |x| pillow(x, mix(116.0, 112.0, h), 100.0 + 2.0 * (t * 20.0).sin() * h * loud, c));
                }));
            }
            2 => {
                let k = keys(t, &[(4.75, 0.0), (5.4, 1.0), (6.15, 1.0), (6.9, 0.0)]);
                let y = keys(t, &[(5.6, 300.0), (6.05, 404.0)]);
                q.near(cx, i, k, 390.0, mix(300.0, y, k), 0.42, 14.0, 2);
                q.e.x -= k * 13.0;
                let e = q.e;
                let push = 4.0 * (t * 14.0).sin() * keys(t, &[(5.3, 0.0), (5.4, 1.0), (5.85, 1.0), (5.95, 0.0)]);
                let has = keys(t, &[(4.7, 0.0), (5.0, 1.0), (6.1, 1.0), (6.4, 0.0)]);
                q.over = Some(Box::new(move |x| {
                    don(x, &e, loud, |x| muffs(x, c));
                    thinned(x, has, |x| level(x, push, (t * 5.0).sin()));
                }));
            }
            _ => {
                let (e, w) = (q.e, worn(t, 0.7 + n * 0.06, 4.9, 0));
                q.over = Some(Box::new(move |x| don(x, &e, w, |x| muffs(x, c))));
            }
        }
    }
}
