//! Cuckoo Clock: a cuckoo clock comes down over the chat and strikes. The doors fly open, and nobody's in: only a sign on a spring.
//! The cuckoo comes running, and at the button it's out, right in the leader's face. The others are birds of a sort.

use super::a02::swing;
use super::a02b::{Part, behind, cut, dim, dress, see, sign};
use super::a04::idle;
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::theme::gear::leaf;

const PRESS: f64 = 4.8;
/// The cuckoo comes out, three times.
const OUT: f64 = 5.15;
const CALLS: [f64; 3] = [OUT, 5.72, 6.25];
const WAIT: (f64, f64) = (4.68, 4.78);
/// The middle of the clock, in squares.
const MID: f64 = 66.0;

pub const SCENE: Scene = Scene {
    id: "A3D",
    name: "Cuckoo Clock",
    when: When::Event,
    len: |_| 8.4,
    wait: Some(WAIT),
    read: 1.05,
    tidy: false,
    sounds: |_| {
        let mut l = whoosh(0.2, false, 600.0);
        l.extend(thud(0.95));
        l.extend((0..8).map(|i| (1000.0 + i as f64 * 460.0, if i % 2 > 0 { 900.0 } else { 1200.0 }, 800.0, 30.0, 0.1, Hiss)));
        l.extend([(1300.0, 900.0, 1500.0, 120.0, 0.1, Sine), (1420.0, 300.0, 900.0, 260.0, 0.1, Sine)]);
        l.extend((0..6).map(|i| (2950.0 + i as f64 * 115.0, 800.0 + (i % 2) as f64 * 200.0, 600.0, 50.0, 0.1, Sine)));
        l.push((3650.0, 500.0, 1300.0, 300.0, 0.1, Sine));
        l.extend(thud(4.3));
        l.extend(pop(PRESS));
        l.extend(CALLS.into_iter().flat_map(|a| [(a * 1000.0, 784.0, 784.0, 170.0, 0.2, Sine), (a * 1000.0 + 200.0, 622.0, 622.0, 240.0, 0.2, Sine)]));
        l.extend(whoosh(6.85, true, 550.0));
        l
    },
    sample: || Said::new("STARTS IN 5 MINUTES", "Catch-up with Priya, 14:00", &["Join", "Snooze"], false),
    paint,
    words: |t, _, g| dim(g, on(t), 0.12, |g, i| g.shift(0.0, 7.0 * swing(t, 0.95, 7.0, 26.0) * if i % 2 > 0 { 1.0 } else { -1.0 })),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| see(g, cx, t, 0.75, PRESS + 0.25, PRESS)),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.15, 0.0), (0.8, 1.0), (6.9, 1.0), (7.6, 0.0)])
}

// --------------------------------------------------------------------------------- the clock ---

/// The time that's in the words ("14:00"), if there is one: hours and minutes.
fn time_in(s: &str) -> Option<(f64, f64)> {
    let b = s.as_bytes();
    b.iter().enumerate().filter(|c| *c.1 == b':').find_map(|(i, _)| {
        let digit = |n: Option<usize>| n.and_then(|n| b.get(n)).filter(|c| c.is_ascii_digit()).map(|c| (c - b'0') as f64);
        let (m, n) = (digit(Some(i + 1))?, digit(Some(i + 2))?);
        let h = digit(i.checked_sub(1))? + 10.0 * digit(i.checked_sub(2)).unwrap_or(0.0);
        (h < 24.0 && m < 6.0).then_some((h, m * 10.0 + n))
    })
}
fn wall(x: &mut Px) {
    x.bands(160.0, 44.0, 170.0, &[0x2E4A3C, 0x33523F, 0x385A44, 0x3D6249]);
    for j in 0..9 {
        for i in 0..11 {
            let (a, y) = (i as f64 * 16.0 + (j % 2) as f64 * 8.0, 50.0 + j as f64 * 14.0);
            x.disc(a, y, 2.0, 0x4F7F5C);
            x.dot(a - 3.0, y, 0xE8B04A);
            x.dot(a + 3.0, y, 0xE8B04A);
            x.rect(a, y + 3.0, 1.0, 4.0, 0x4F7F5C);
        }
    }
    x.rect(0.0, 168.0, 160.0, 3.0, 0xC98A4B);
    x.rect(0.0, 171.0, 160.0, 18.0, 0x7A4A24);
    for i in (0..160).step_by(18) {
        x.rect(i as f64, 171.0, 1.0, 18.0, 0x4A2A14);
        x.rect(i as f64 + 1.0, 171.0, 16.0, 1.0, 0xA5683A);
    }
}
/// All of it, this much lower than it hangs. The hands are five minutes before the time in the words, and get there.
fn clock(x: &mut Px, dy: f64, t: f64, cx: &Cx) {
    let (y, c) = (|n: f64| n + dy, cx.c);
    // the weights
    for (q, n) in [(-24.0, 172.0), (24.0, 180.0)] {
        let end = y(n + 4.0 * (c * 0.9 + q).sin());
        let mut a = y(150.0);
        while a < end {
            x.rect(MID + q, a, 2.0, 2.0, 0xD9A32A);
            a += 3.0;
        }
        for j in 0..13 {
            let w = 5.0 * ((j + 2) as f64 / 15.0 * PI).sin();
            let mut i = -w;
            while i <= w {
                x.dot(MID + q + i + 1.0, end + j as f64, if (r(i) as i32 + j) % 3 == 0 { 0x3E2414 } else { 0x7A4A24 });
                i += 1.0;
            }
        }
    }
    let swings = 9.0 * (c * 3.4).sin();
    x.line_by(MID, y(152.0), MID + swings, y(178.0), 0xC98E14, 2.0);
    x.disc(MID + swings, y(180.0), 7.0, 0x8A5A10);
    x.disc(MID + swings, y(180.0), 6.0, 0xF0C04A);
    x.disc(MID + swings - 2.0, y(178.0), 2.0, 0xFFF1B8);
    house(x, dy, keys(t, &[(1.3, 0.0), (1.5, 1.0), (4.15, 1.0), (4.35, 0.0), (OUT - 0.05, 0.0), (OUT + 0.08, 1.0), (6.5, 1.0), (6.7, 0.0)]));
    x.disc(MID, y(142.0), 17.0, 0x5F3516);
    x.disc(MID, y(142.0), 15.0, 0xF5EFDC);
    for i in 0..12 {
        let (s, z) = (i as f64 / 12.0 * TAU).sin_cos();
        let q = if i % 3 > 0 { 1.0 } else { 2.0 };
        x.rect(MID + s * 12.5 - 1.0, y(142.0) - z * 12.5 - 1.0, q, q, 0x5F3516);
    }
    let (h, m) = time_in(&cx.said.text).unwrap_or((3.0, 0.0));
    let long = m / 60.0 * TAU - 0.52 + 0.12 * keys(t, &[(1.0, 0.0), (PRESS, 1.0)]) + 0.4 * keys(t, &[(PRESS, 0.0), (OUT, 1.0)]);
    for (a, l) in [(long, 11.0), ((h + m / 60.0) / 12.0 * TAU, 7.0)] {
        x.line_by(MID, y(142.0), MID + a.sin() * l, y(142.0) - a.cos() * l, 0x23262F, 2.0);
    }
    x.disc(MID, y(142.0), 1.6, 0xD8403A);
    for i in 0..4 {
        let (n, green) = (i as f64, if i % 2 > 0 { 0x4F7F3A } else { 0x6BA04C });
        leaf(x, MID + 28.0 + n * 3.0, y(124.0) + n * 4.0, green);
        leaf(x, MID - 35.0 - n * 3.0, y(124.0) + n * 4.0, green);
    }
}
/// The clock's house, with its doors this far open.
fn house(x: &mut Px, dy: f64, open: f64) {
    let (y, wood) = (|n: f64| n + dy, tones(0x8A5226));
    x.plate_by(MID, dy, &[(-31.0, 104.0), (31.0, 104.0), (29.0, 161.0), (-29.0, 161.0)], &wood, 0.2, 0.0);
    for i in (0..8).map(f64::from) {
        x.rect(MID - 28.0 + i * 8.0, y(106.0), 1.0, 53.0, wood[1]);
    }
    x.plate(MID, dy, &[(-42.0, 107.0), (0.0, 84.0), (42.0, 107.0), (39.0, 113.0), (0.0, 92.0), (-39.0, 113.0)], &tones(0x5F3516));
    for i in (0..13).map(f64::from) {
        x.rect(MID - 39.0 + i * 6.4, y(109.0 - i.min(12.0 - i) * 3.6), 3.0, 4.0, 0xA5683A);
    }
    x.rect(MID - 13.0, y(103.0), 26.0, 20.0, 0x2A160A);
    x.rect(MID - 12.0, y(104.0), 24.0, 18.0, 0x0D0805);
    let w = 12.0 * (1.0 - 0.78 * open);
    for a in [MID - 12.0 - open * 4.0, MID + 12.0 - w + open * 4.0] {
        x.rect(a, y(104.0), w, 18.0, 0xD8403A);
        x.rect(a, y(104.0), w, 1.0, 0xFF8A7A);
        x.rect(a, y(121.0), w, 1.0, 0x7A1420);
        if w > 7.0 {
            x.disc(a + w / 2.0, y(112.0), 2.4, 0xFFE39A);
        }
    }
    x.rect(MID - 15.0, y(122.0), 30.0, 3.0, 0xC98A4B);
}
fn spring(x: &mut Px, a: f64, b: f64, to: (f64, f64)) {
    for i in 0..=40 {
        let u = i as f64 / 40.0;
        x.rect(mix(a, to.0, u), mix(b, to.1, u) + 3.4 * (u * 34.0).sin(), 2.0, 2.0, if i % 4 < 2 { 0xE8EAF2 } else { 0x8E93A8 });
    }
}
/// The cuckoo, each of its squares two across. `calls`: with its beak open; `left`: it looks that way.
fn cuckoo(x: &mut Px, a: f64, y: f64, calls: bool, left: bool) {
    const BIRD: [&str; 10] = ["....ff....", "...f.f....", "..bbbb....", ".bbkbby...", ".bbbbbyyy.", "bbbbbby...", "bbwwbb....", "bbwwwb....", ".bbwwb....", "..bbb....."];
    for (j, row) in BIRD.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            let c = match ch {
                'b' => 0x3E8FD6,
                'f' => 0xF0C04A,
                'k' => 0x15171D,
                'y' if calls && j == 4 => 0xE07A1C,
                'y' => 0xFFA63A,
                'w' => 0xE8F2FA,
                _ => continue,
            };
            let i = if left { 9 - i } else { i } as f64;
            x.rect(a + (i - 5.0) * 2.0, y + (j as f64 - 9.0) * 2.0 + if calls && ch == 'y' && j > 4 { 2.0 } else { 0.0 }, 2.0, 2.0, c);
        }
    }
}
/// It's late: it runs along the floor with its case, and hops in.
fn late(x: &mut Px, t: f64) {
    let (u, v) = (cl((t - 2.9) / 0.75), cl((t - 3.65) / 0.42));
    let (a, y) = if v <= 0.0 { (mix(176.0, 96.0, u), 187.0 - 5.0 * (t * 15.0).sin().abs()) } else { (mix(96.0, MID, v), mix(187.0, 122.0, v) - 26.0 * (PI * v).sin()) };
    for i in (0..4).filter(|_| t < 3.7) {
        let u = (t * 4.0 + i as f64 / 4.0) % 1.0;
        x.disc(a + 8.0 + 8.0 * u, 187.0 - 3.0 * u, 2.4 * (1.0 - u), 0xC9CBDA);
    }
    cuckoo(x, a, y, false, true);
    x.plate(a + 10.0, y - 6.0, &[(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)], &tones(0x9A5B2C));
    if t < 3.9 {
        for q in [0.0, 1.0] {
            x.rect(a - 12.0 - q * 3.0, y - 20.0 - q * 3.0, 2.0, 3.0, 0x8FC0F2);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = on(t);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k * 0.96, 0.0, wall);
    let m = &mut l.m;
    clock(m, keys(t, &[(0.2, -160.0), (0.95, 0.0), (6.85, 0.0), (7.5, -165.0)]) + 3.0 * swing(t, 0.95, 5.0, 18.0), t, cx);
    let shows = keys(t, &[(1.45, 0.0), (1.68, 1.0), (3.75, 1.0), (3.95, 0.0)]);
    if shows > 0.0 {
        let (a, y) = (MID + 36.0 * shows, 112.0 + 3.0 * swing(t, 1.65, 3.0, 18.0));
        spring(m, MID, 113.0, (a, y));
        sign(m, a + 8.0, y - 7.0, "BACK SOON", 0xB8324A, 1.0);
    }
    if t > 2.85 && t < 4.2 {
        late(m, t);
    }
    let out = keys(t, &[(OUT, 0.0), (OUT + 0.22, 1.0), (5.55, 0.55), (5.8, 1.0), (6.1, 0.55), (6.3, 0.9), (6.6, 0.0)]);
    if out > 0.02 {
        let (a, y) = (MID + 46.0 * out, 116.0 - 4.0 * out);
        spring(m, MID, 115.0, (a, y));
        cuckoo(m, a + 5.0, y + 9.0, out > 0.8, false);
        for i in (0..3).map(f64::from).filter(|_| out > 0.75) {
            m.line(a + 18.0, y - 4.0 + i * 3.0, a + 24.0, y - 8.0 + i * 6.0, 0xFFE39A);
        }
    }
    for i in (0..9).filter(|_| t > OUT) {
        // feathers
        let n = i as f64;
        let u = (t - OUT - rnd(n) * 0.2) / 1.4;
        if u > 0.0 && u < 1.0 {
            m.rect(MID + 44.0 + (rnd(n + 5.0) - 0.3) * 50.0 * u + 3.0 * (u * 12.0 + n).sin(), 104.0 + (rnd(n + 9.0) - 0.6) * 30.0 * u + 50.0 * u * u, 3.0, 2.0, if i % 2 > 0 { 0x3E8FD6 } else { 0xE8F2FA });
        }
    }
    cut(m);
}

// ---------------------------------------------------------------------------------- everyone ---

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.35, 0.0), (1.2, 1.0), (6.85, 1.0), (7.75, 0.0)]);
    let (x, s) = if cx.others() > 0 { (384.0, 0.64) } else { (336.0, 0.72) };
    let mut p = cx.go(k, x, 404.0, s, 0.0);
    let hit = keys(t, &[(OUT + 0.12, 0.0), (OUT + 0.3, 1.0), (5.75, 0.35), (6.4, 0.0)]);
    p.x += 8.0 * hit;
    e.roll = 0.16 * hit * ((t - OUT) * 9.0).sin() + 0.14 * keys(t, &[(2.0, 0.0), (2.25, 1.0), (2.7, 1.0), (2.9, 0.0)]);
    e.x = -13.0 * keys(t, &[(1.0, 0.0), (1.25, 1.0), (2.9, 1.0), (3.05, 0.0)]) + keys(t, &[(2.95, 0.0), (3.1, 11.0), (3.4, -8.0), (3.7, -12.0), (6.6, -12.0), (6.85, 0.0)]);
    e.y = keys(t, &[(1.0, 0.0), (1.25, -7.0), (2.9, -7.0), (3.1, 11.0), (3.6, 11.0), (3.9, -7.0), (6.6, -7.0), (6.85, 0.0)]);
    e.size = 1.0 + 0.13 * bump(t, 1.5, 1.95) + 0.18 * bump(t, OUT, OUT + 0.7);
    e.lid = 0.36 * keys(t, &[(2.2, 0.0), (2.4, 1.0), (2.9, 1.0), (3.0, 0.0)]);
    e.blink(t, 2.05);
    e.blink(t, 4.45);
    e.joyful(t, 5.7, 7.6, 6.0);
    idle(&mut e, t, cx, WAIT.1, 1.2);
    Actor::at(p, e, Whose::Lead)
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, own) = (i as f64, HATS[i]);
        idle(&mut q.e, t, cx, WAIT.1, 0.6 + n * 0.5);
        // (they call too)
        let calls: f64 = 3.0 * CALLS.iter().map(|a| bump(t, a + 0.05 * n, a + 0.4 + 0.05 * n)).sum::<f64>().max(0.0);
        match i {
            0 => {
                // it pulls the chain
                let y = 468.0 - 14.0 * (c * 3.0).sin() - 26.0 * keys(t, &[(4.0, 0.0), (4.3, 1.0), (4.6, 0.0)]);
                let (k, w) = Part { ways: (1, 1), ..Part::new(0.95, 6.6) }.go(q, cx, i, t, (104.0, y, 0.36));
                q.look(k * (1.0 - q.e.joy), 110.0, 440.0);
                q.e.open *= 1.0 - 0.4 * k * (c * 3.0 + 1.0).sin().max(0.0);
                dress(q, w, move |x| crest(x, own), move |x| {
                    beak(x, calls);
                    x.line_by(120.0, 96.0, 108.0, 34.0, 0xD9A32A, 2.0);
                });
            }
            1 => {
                let (k, w) = Part::new(1.1, 6.7).go(q, cx, i, t, ((MID + 38.0) * CP, 398.0, 0.36));
                q.look(k * (1.0 - q.e.joy), 190.0, 400.0);
                q.e.roll = 0.06 * k * (c * 4.0).sin();
                dress(q, w, move |x| crest(x, own), move |x| {
                    beak(x, calls);
                    winds(x, (c * 4.0).cos());
                });
            }
            2 => {
                // it rides on the pendulum
                let there = keys(t, &[(2.6, 0.0), (2.8, 1.0), (6.2, 1.0), (6.45, 0.0)]);
                let swings = mix((t * 3.4).sin(), (c * 3.4).sin(), there);
                let (k, w) = Part { ways: (1, 1), ..Part::new(1.45, 6.75) }.go(q, cx, i, t, ((MID + 9.0 * swings) * CP, 478.0, 0.32));
                q.e.roll = -0.22 * k * (c * 3.4).sin();
                q.e.x -= k * 8.0 * (c * 3.4).cos();
                dress(q, w, move |x| crest(x, own), move |x| beak(x, calls));
            }
            _ => dress(q, Part::new(1.1, 6.9).stay(t, i), move |x| crest(x, own), move |x| beak(x, calls)),
        }
    }
}
fn beak(x: &mut Px, open: f64) {
    x.plate(80.0, 96.0 - open, &[(-9.0, 0.0), (9.0, 0.0), (0.0, -6.0)], &tones(0xFFA63A));
    x.plate(80.0, 97.0 + open, &[(-8.0, 0.0), (8.0, 0.0), (0.0, 8.0)], &tones(0xE07A1C));
}
fn crest(x: &mut Px, c: C) {
    for (a, h) in [(-9.0, 13.0), (0.0, 19.0), (9.0, 14.0)] {
        x.plate(80.0 + a, 66.0, &[(-5.0, 0.0), (-3.0, -h), (2.0, -h - 4.0), (4.0, -h + 3.0), (5.0, 0.0)], &tones(c));
    }
}
/// A big key, in the clock's side, as wide as `w` makes it look.
fn winds(x: &mut Px, w: f64) {
    x.line_by(20.0, 92.0, 44.0, 94.0, 0x8A5A10, 4.0);
    x.line_by(20.0, 91.0, 44.0, 93.0, 0xF0C04A, 2.0);
    for (rx, ry, least, c) in [(7.0, 8.0, 2.0, 0xC98E14), (4.0, 4.0, 1.0, 0xFFE39A)] {
        for s in [-10.0, 10.0] {
            x.oval(48.0, 94.0 + s * w, rx, (ry * w.abs()).max(least), c);
        }
    }
}
