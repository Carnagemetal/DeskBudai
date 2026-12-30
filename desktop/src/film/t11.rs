//! Mad Lab: while it thinks. The question goes into a funnel bit by bit and through flasks, tubes and coils: it bubbles and
//! shakes (as long as it has to), and with a bang the answer pops out of the horn and floats to its place. The others: one
//! pushes the words down, one looks into the horn at just the wrong moment, and the rest duck under hard hats and give marks.

use super::t07::{CLOTHES, FULL, glance, place, sit, wearing};
use super::bits::bing;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::PURE;
use std::rc::Rc;

const POP: f64 = 5.75;
const OUT: f64 = 6.98;
const GREEN: C = 0x5CE07A;
const PINK: C = 0xFF6FB0;
const ORANGE: C = 0xFFB03C;
const BLUE: C = 0x8A7BFF;
const GLASS: C = 0xA9C6DA;
const EMPTY: C = 0x1C2A3A;
const BRASS: C = 0xD9A441;
const GILT: C = 0xFFE08A;
const SHINE: C = 0xFFF1B8;
/// The funnel's mouth, and in how many bits the question goes in there.
const FUNNEL: (f64, f64) = (16.0, 94.0);
const BITS: usize = 23;
const BITS_COL: [C; 5] = [0x7FD4FF, 0xFFD94A, 0xFF9A7A, 0x8AF0A0, 0xC79BFF];

pub const SCENE: Scene = Scene {
    id: "T11",
    name: "Mad Lab",
    when: When::Think,
    len: |_| 8.9,
    // (it all bubbles; the shaking has only just begun)
    wait: Some((4.35, 4.95)),
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    shake: |t| keys(t, &[(4.3, 0.0), (POP - 0.05, 3.0), (POP, 5.0), (POP + 0.6, 0.0)]),
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let a = POP * 1000.0;
    let mut l = vec![(500.0, 120.0, 200.0, 700.0, 0.08, Square), (4400.0, 90.0, 240.0, 1350.0, 0.16, Square), (4500.0, 300.0, 1700.0, 1240.0, 0.1, Hiss), (a, 240.0, 60.0, 280.0, 0.32, Sine), (a, 1800.0, 200.0, 600.0, 0.26, Hiss), (a + 60.0, 400.0, 1500.0, 120.0, 0.18, Sine), (6250.0, 700.0, 1100.0, 50.0, 0.1, Sine)];
    l.extend((0..BITS).map(|i| (1760.0 + i as f64 * 62.0, 900.0 + (i % 5) as f64 * 130.0, 700.0 + (i % 5) as f64 * 100.0, 45.0, 0.09, Sine)));
    l.extend((0..26).map(f64::from).map(|n| (2100.0 + n * 140.0 - n * n, 240.0 + rnd(n) * 260.0, 420.0 + rnd(n) * 420.0, 80.0, 0.09, Sine)));
    l.extend(bing(6.7));
    l
}

// ------------------------------------------------------------------------------ the messages ---

/// How far up the chat is scrolled to make room.
fn scrolled(t: f64) -> f64 {
    146.0 * keys(t, &[(0.4, 0.0), (1.1, 1.0), (7.35, 1.0), (8.0, 0.0)])
}
/// The question stays at the top; the answer grows out of the puff.
fn words(t: f64, _: &Cx, g: &mut G) {
    let up = scrolled(t);
    g.with(|g| {
        g.shift(0.0, -up);
        for i in 0..3 {
            g.with(|g| {
                g.alpha(if i < 2 { 1.0 - up / 110.0 } else { 1.0 });
                g.msg(i);
            });
        }
        let k = keys(t, &[(6.2, 0.0), (6.75, 1.0)]);
        if k > 0.0 {
            let (line, s) = (CHAT[3].y + 34.0, mix(0.3, 1.0, k));
            g.with(|g| {
                g.alpha(k * 2.0 - 0.6);
                g.shift(mix(395.0, 60.0, k) - 60.0 * s, mix(230.0 + up, line, k) - 50.0 * (PI * k).sin());
                g.scale(s, s);
                g.shift(0.0, -line);
                g.msg(3);
            });
        }
    });
    if t > 1.35 && t < 3.3 && g.has(2) {
        feed(t, up, g);
    }
}
/// The question's words go into the funnel bit by bit, each with a spot of colour.
fn feed(t: f64, up: f64, g: &mut G) {
    let (x, y, w, h) = g.place(2);
    let (left, top) = ((x + 44.0).min(x + w), y + 20.0f64.min(h));
    let (wide, deep) = ((g.reach(2) - left).clamp(20.0, w), (y + h - top).max(1.0));
    let rows = (deep / 21.0).round().clamp(1.0, 3.0);
    let cols = (BITS as f64 / rows).ceil();
    for i in 0..BITS {
        let u = (t - 1.35 - i as f64 * 0.062) / 0.5;
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let (a, b) = (i as f64 % cols, (i as f64 / cols).floor());
        let (px, py) = (left + a * wide / cols, top + b * deep / rows);
        let mid = (px + wide / cols / 2.0, py + deep / rows / 2.0);
        let to = (mix(mid.0, FUNNEL.0 * CP, ease(u * 1.2)), mix(mid.1 - up, FUNNEL.1 * CP, u * u) - 28.0 * (PI * u).sin());
        g.with(|g| {
            g.shift(to.0, to.1);
            for (dx, dy, s) in [(-3.0, 1.5, 2.0), (2.0, -3.5, 1.0), (1.5, 3.0, 1.0)] {
                g.rect(dx * CP, dy * CP, s * CP, s * CP, BITS_COL[i % 5]);
            }
            g.scale(1.25, 1.25);
            g.shift(-mid.0, -mid.1);
            g.part(2, ((px - x) / w, (py - y) / h, wide / cols / w, deep / rows / h));
        });
    }
}

// --------------------------------------------------------------------------------- the lab ---

fn bubbles(x: &mut Px, (px, y): (f64, f64), rad: f64, h: f64, w: f64, c: C, gone: f64) {
    for i in 0..8 {
        let n = i as f64;
        let u = (gone * (0.7 + 0.4 * rnd(n + px)) + rnd(n * 3.0 + px)) % 1.0;
        x.ring(px + (rnd(n + px + 20.0) - 0.5) * w, y - u * h, 1.0 + rnd(n) * rad, light(c, 0.55));
    }
}
/// A round flask, `k` full, with the middle of its foot here. `boil`: how much it bubbles.
struct Flask {
    rad: i32,
    k: f64,
    c: C,
    boil: f64,
    neck: f64,
}
/// (With the story's time and the clock's.)
fn flask(x: &mut Px, (px, y): (f64, f64), f: &Flask, (t, clock): (f64, f64)) {
    let (rad, c) = (f.rad as f64, f.c);
    let (cy, line) = (y - rad, rad - 2.0 * rad * f.k);
    for j in -f.rad..=f.rad {
        let j = j as f64;
        let w = (rad * rad - j * j).sqrt();
        x.rect(px - w, cy + j, 2.0 * w, 1.0, EMPTY);
        if j > line {
            x.rect(px - w + 1.5, cy + j, 2.0 * w - 3.0, 1.0, dark(c, 0.1 + 0.35 * (j + rad) / (2.0 * rad)));
            x.rect(px - w + 3.0, cy + j, w * 0.6, 1.0, light(c, 0.18));
        }
    }
    if f.k > 0.0 {
        let w = (rad * rad - line * line).max(0.0).sqrt() - 2.0;
        let mut i = -w;
        while w > 0.0 && i < w {
            x.rect(px + i, cy + line + (i * 0.7 + clock * 9.0).sin() * f.boil, 1.0, 2.0, light(c, 0.6));
            i += 1.0;
        }
        x.with(|x| {
            x.only(px - rad * 0.8, cy + line, rad * 1.6, 2.0 * rad * f.k);
            bubbles(x, (px, y - 2.0), 1.6, 2.0 * rad * f.k, rad * 1.1, c, clock * 0.6 + t * f.boil);
        });
    }
    let top = cy - rad - f.neck;
    x.ring(px, cy, rad, GLASS);
    x.rect(px - 4.0, top, 8.0, f.neck + 3.0, EMPTY);
    x.rect(px - 5.0, top, 1.0, f.neck + 2.0, GLASS);
    x.rect(px + 4.0, top, 1.0, f.neck + 2.0, GLASS);
    x.rect(px - 6.0, top - 2.0, 12.0, 2.0, 0xD6E8F4);
    let mut i = 0.0;
    while i < rad * 0.9 {
        let (s, z) = (200.0 + i / rad * 60.0).to_radians().sin_cos();
        x.rect(px + z * (rad - 3.0), cy + s * (rad - 3.0), 2.0, 1.0, PURE);
        i += 1.0;
    }
}
fn burner(x: &mut Px, px: f64, y: f64, t: f64, k: f64) {
    x.rect(px - 10.0, y - 14.0, 20.0, 2.0, 0x8A8FA3);
    for q in [-10.0, 8.0] {
        x.rect(px + q, y - 14.0, 2.0, 14.0, 0x5A6078);
    }
    x.rect(px - 2.0, y - 6.0, 4.0, 5.0, BRASS);
    x.rect(px - 5.0, y - 1.0, 10.0, 2.0, 0x8A6420);
    let (n, mut j) = ((t * 16.0).floor(), 0.0);
    while j < 7.0 + 3.0 * k {
        x.rect(px - 3.0 + j * 0.3 + rnd(n + j) - 0.5, y - 7.0 - j, (6.0 - j * 0.7).max(1.0), 1.0, if j < 3.0 { 0x4F9BFF } else if j < 6.0 { 0xFFD94A } else { 0xFF7A4A });
        j += 1.0;
    }
}
/// A glass tube through these points, filled up to `k` with something that flows.
fn tube(x: &mut Px, l: &[(f64, f64)], c: C, k: f64, t: f64) {
    for (c, w) in [(GLASS, 5.0), (EMPTY, 3.0)] {
        for p in l.windows(2) {
            x.line_by(p[0].0, p[0].1, p[1].0, p[1].1, c, w);
        }
    }
    let long: Vec<f64> = l.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).collect();
    let (far, mut s, mut i, mut from) = (long.iter().sum::<f64>() * k.min(1.0), 0.0, 0, 0.0);
    while s < far {
        while i + 1 < long.len() && s > from + long[i] {
            from += long[i];
            i += 1;
        }
        let u = (s - from) / long[i];
        x.rect(mix(l[i].0, l[i + 1].0, u) - 1.0, mix(l[i].1, l[i + 1].1, u) - 1.0, 3.0, 3.0, if (s - t * 40.0).rem_euclid(12.0) < 4.0 { light(c, 0.6) } else { c });
        s += 1.0;
    }
}
fn dial(x: &mut Px, px: f64, y: f64, k: f64, rad: f64) {
    for (more, c) in [(1.5, 0x5A4214), (0.5, BRASS), (-1.0, 0xEFE9D4)] {
        x.disc(px, y, rad + more, c);
    }
    for i in 0..=6 {
        let (s, c) = (PI * (0.85 + i as f64 / 6.0 * 1.3)).sin_cos();
        x.dot(px + c * (rad - 2.6) - 0.5, y + s * (rad - 2.6) - 0.5, if i > 4 { 0xD8313A } else { 0x3A3324 });
    }
    let (s, c) = (PI * (0.85 + cl(k) * 1.3)).sin_cos();
    x.line(px, y, px + c * (rad - 3.0), y + s * (rad - 3.0), 0xD8313A);
    x.disc(px, y, 1.4, 0x3A3324);
}
/// A small crooked bolt from here to there.
fn bolt(x: &mut Px, a: (f64, f64), b: (f64, f64), n: f64) {
    let mut p = a;
    for i in 1..=7 {
        let (f, u, loose) = (i as f64, i as f64 / 7.0, if i < 7 { 1.0 } else { 0.0 });
        let q = (mix(a.0, b.0, u) + (rnd(n + f) - 0.5) * 7.0 * loose, mix(a.1, b.1, u) + (rnd(n + f + 30.0) - 0.5) * 9.0 * loose);
        x.line(p.0, p.1, q.0, q.1, 0xC9E4FF);
        p = q;
    }
}
fn jars(x: &mut Px, px: f64, y: f64, l: &[C]) {
    let w = l.len() as f64 * 9.0 + 3.0;
    x.rect(px - 2.0, y, w, 3.0, 0x6E4527);
    x.rect(px - 2.0, y, w, 1.0, 0xB07A48);
    for (i, c) in l.iter().enumerate() {
        let (a, h) = (px + i as f64 * 9.0, 8.0 + (i % 2) as f64 * 3.0);
        x.rect(a, y - h, 7.0, h, GLASS);
        x.rect(a + 1.0, y - h + 3.0, 5.0, h - 3.0, *c);
        x.rect(a + 1.0, y - h + 3.0, 1.0, h - 4.0, PURE);
        x.rect(a + 1.0, y - h - 1.0, 5.0, 2.0, 0x8A5A34);
    }
}
fn wall(x: &mut Px) {
    for y in 70..189 {
        x.rect(0.0, y as f64, 160.0, 1.0, blend(0x1C1830, 0x2A2140, (y - 70) as f64 / 110.0));
    }
    for j in 0..16 {
        for i in -1..13 {
            let k = rnd((j * 31 + i * 7) as f64);
            if k > 0.42 {
                x.rect((i * 14 + (j % 2) * 7) as f64, 72.0 + j as f64 * 7.4, 12.0, 5.4, if k > 0.85 { 0x352B52 } else { 0x262040 });
            }
        }
    }
    for i in (0..160).filter(|i| i % 9 < 6) {
        x.rect(i as f64, 68.0 + (i % 2) as f64, 1.0, 2.0, 0x352B52);
    }
    jars(x, 113.0, 168.0, &[]);
    jars(x, 44.0, 88.0, &[0xC2523C, 0x3E8A5E]);
    jars(x, 100.0, 88.0, &[0x3E6CB0, 0x8A6A24]);
}
/// All the glass and brass on the bench. `c` is the clock that never stops.
fn rig(x: &mut Px, t: f64, c: f64) {
    let hot = keys(t, &[(3.8, 0.0), (POP - 0.1, 1.0), (POP + 0.1, 1.0), (POP + 0.9, 0.1)]);
    wall(x);
    x.glow(58.0, 140.0, 34, blend(GREEN, ORANGE, hot), 0.35);
    x.glow(104.0, 140.0, 34, blend(PINK, ORANGE, hot), 0.35);
    // ---- the coils at each side
    for px in [8.0, 151.0] {
        x.rect(px - 5.0, 160.0, 10.0, 16.0, 0x5A6078);
        x.rect(px - 5.0, 160.0, 3.0, 16.0, 0x8A8FA3);
        for j in 0..8 {
            x.rect(px - 4.0, 132.0 + j as f64 * 3.4, 8.0, 2.0, if j % 2 > 0 { 0xD98A3C } else { 0x8A5020 });
        }
        x.oval(px, 128.0, 6.5, 4.0, 0x8A8FA3);
        x.oval(px - 1.0, 127.0, 5.0, 2.6, 0xD6DCEA);
    }
    if t > 4.2 && t < POP + 0.1 {
        let n = (c * 11.0).floor();
        bolt(x, (8.0, 124.0), (30.0, 110.0), n);
        bolt(x, (151.0, 124.0), (132.0, 112.0), n + 50.0);
    }
    // ---- funnel, first flask, second flask, still, horn
    tube(x, &[(16.0, 108.0), (16.0, 150.0), (24.0, 150.0)], GREEN, ease((t - 1.75) / 0.4), c);
    tube(x, &[(36.0, 118.0), (36.0, 106.0), (56.0, 106.0), (56.0, 128.0)], GREEN, ease((t - 2.4) / 0.5), c);
    tube(x, &[(66.0, 142.0), (80.0, 142.0), (80.0, 150.0), (92.0, 150.0)], BLUE, ease((t - 3.2) / 0.4), c);
    let coil: Vec<_> = [(104.0, 112.0), (104.0, 122.0)].into_iter().chain((3..=26).map(f64::from).map(|i| (112.0 + i * 0.72, 122.0 + 7.0 * (i * 1.05).sin()))).collect();
    tube(x, &coil, blend(ORANGE, PINK, 0.3), ease((t - 4.0) / 0.8), c);
    tube(x, &[(130.0, 124.0), (140.0, 124.0), (140.0, 104.0)], ORANGE, ease((t - 4.7) / 0.5), c);
    burner(x, 36.0, 176.0, c, hot);
    burner(x, 104.0, 176.0, c, hot);
    let full = [keys(t, &[(1.9, 0.0), (3.0, 0.42), (3.6, 0.42), (5.2, 0.72)]), keys(t, &[(2.7, 0.0), (3.6, 0.35), (5.4, 0.74)]), keys(t, &[(3.6, 0.0), (5.3, 0.8)])];
    flask(x, (36.0, 162.0), &Flask { rad: 14, k: full[0], c: blend(GREEN, BLUE, ease(t - 3.4) * 0.5), boil: 0.3 + hot * 1.4, neck: 12.0 }, (t, c));
    flask(x, (60.0, 176.0), &Flask { rad: 15, k: full[1], c: blend(BLUE, PINK, hot), boil: 0.3 + hot * 1.6, neck: 14.0 }, (t, c));
    flask(x, (104.0, 162.0), &Flask { rad: 17, k: full[2], c: blend(PINK, ORANGE, hot), boil: 0.4 + hot * 2.0, neck: 12.0 }, (t, c));
    let steam = keys(t, &[(1.8, 0.0), (3.5, 0.35), (POP - 0.1, 1.05), (POP + 0.2, 1.05), (POP + 0.8, 0.05)]);
    dial(x, 80.0, 168.0, steam + hot * 0.05 * (c * 40.0 - 0.2).sin(), 7.0);
    dial(x, 128.0, 152.0, steam + hot * 0.05 * (c * 40.0 + 0.1).sin(), 9.0);
    x.rect(117.0, 162.0, 34.0, 14.0, 0x30364C);
    x.rect(117.0, 162.0, 34.0, 1.0, 0x565F82);
    for (i, lamp) in [GREEN, 0xFFD94A, 0xFF9A3C, 0xFF4A4A].into_iter().enumerate() {
        let (px, on) = (122.0 + i as f64 * 8.0, t > 1.9 + i as f64 * 0.85 && t <= POP);
        x.disc(px, 169.0, 2.4, if on { lamp } else { 0x1C2030 });
        if on {
            x.dot(px - 1.0, 167.0, PURE);
        }
    }
    brass(x, 16.0, 95.0, 15, |j| 13.0 - j * 0.75);
    x.oval(16.0, 95.0, 12.0, 2.0, 0x5A4214);
    let puffy = 1.0 + 0.12 * hot * (c * 30.0).sin();
    brass(x, 140.0, 85.0, 20, |j| (3.0 + (19.0 - j) * 0.62) * puffy);
    x.oval(140.0, 85.0, 14.0 * puffy, 2.6, 0x3A2A10);
    // ---- the bench
    x.rect(0.0, 176.0, 160.0, 13.0, 0x6E4527);
    x.rect(0.0, 176.0, 160.0, 2.0, 0xD8A668);
    x.rect(0.0, 178.0, 160.0, 1.0, 0x8A5A34);
    for i in 0..26 {
        x.rect(rnd(i as f64) * 156.0, 180.0 + rnd(i as f64 + 9.0) * 8.0, 7.0, 1.0, 0x4A2C1A);
    }
    if hot > 0.0 {
        for (px, y, s) in [(36.0, 121.0, 3.0), (60.0, 130.0, 5.0), (104.0, 115.0, 7.0)] {
            for i in 0..7 {
                let n = i as f64;
                let u = (c * 1.4 + n / 7.0 + s * 0.1) % 1.0;
                if rnd(n + s) < hot {
                    x.disc(px + (n + c * 3.0).sin() * 4.0 * u, y - u * 16.0, 1.0 + 3.0 * u, if i % 2 > 0 { 0xC9CFE0 } else { 0xE8EEF6 });
                }
            }
        }
    }
}
/// A brass funnel or horn, so many rows deep: `wide` is half of how wide each is.
fn brass(x: &mut Px, px: f64, y: f64, deep: i32, wide: impl Fn(f64) -> f64) {
    for j in 0..deep {
        let (w, y) = (wide(j as f64), y + j as f64);
        x.rect(px - w, y, 2.0 * w, 1.0, if j < 2 { GILT } else { BRASS });
        x.rect(px - w, y, 2.0, 1.0, SHINE);
        x.rect(px + w - 3.0, y, 3.0, 1.0, 0x8A6420);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let down = keys(t, &[(0.5, 130.0), (1.3, 0.0), (OUT, 0.0), (OUT + 0.55, 130.0)]);
    if down >= 130.0 {
        return;
    }
    let x = &mut l.b;
    x.with(|x| {
        x.shift(0.0, r(down));
        rig(x, t, cx.c);
    });
    x.burst(t, 1.9, FUNNEL, 16, 26.0, &BITS_COL, 0.7, 20.0, 4.0);
    if t > POP - 0.02 && t < POP + 1.6 {
        // the bang
        let u = t - POP;
        for i in 0..52 {
            let n = i as f64;
            let ((s, c), q) = ((rnd(n) * TAU).sin_cos(), 1.0 - (-u * 4.0).exp());
            let (far, big) = ((16.0 + 58.0 * rnd(n + 9.0)) * q, (4.0 + 9.0 * rnd(n + 3.0)) * (1.0 - ease((u - 0.25 - 0.5 * rnd(n)) / 0.7)));
            if big > 0.5 {
                x.disc(mix(140.0, 96.0, q) + c * far * 1.35, mix(88.0, 118.0, q) + s * far * 0.75 - 10.0 * u, big, [0x6A6480, 0x8E88A8, 0x4A4560, ORANGE, 0xC9C4DC][i % if u < 0.18 { 5 } else { 3 }]);
            }
        }
        x.burst(t, POP, (140.0, 86.0), 46, 95.0, &[0xFFD94A, PINK, GREEN, PURE], 0.9, 60.0, 11.0);
    }
    if t > POP + 0.1 && t < 7.0 {
        // the answer, as a puff, on its way to its place
        let (k, big) = (keys(t, &[(POP + 0.15, 0.0), (6.75, 1.0)]), 1.0 - ease((t - 6.38) / 0.32));
        for i in 0..20 {
            let n = i as f64;
            let (s, c) = (n / 20.0 * TAU + t * 2.0).sin_cos();
            x.disc(mix(140.0, 46.0, k) + c * (6.0 + 20.0 * k) * (1.0 + 0.2 * rnd(n)), mix(80.0, 82.0, k) - 22.0 * (PI * k).sin() + s * (5.0 + 6.0 * k), (4.0 + 3.0 * rnd(n)) * big, if i % 3 > 0 { 0xF2F5FA } else { 0xFFE3B0 });
        }
    }
    x.clear(0.0, 0.0, 160.0, 44.0);
    x.clear(0.0, 189.0, 160.0, 26.0);
}

// ------------------------------------------------------------------------------- everybody ---

/// One tuft of hair: from where, how long, how wide, which way.
fn tuft(x: &mut Px, (a, b): (f64, f64), long: f64, w: f64, way: f64, t: &Tones) {
    let (s, c) = way.sin_cos();
    x.plate(0.0, 0.0, &[(a - s * w, b + c * w), (a + c * long, b + s * long), (a + s * w, b - c * w)], t);
}
const HEAD: [(f64, f64); 6] = [(-16.0, -7.0), (-14.0, -14.0), (-6.0, -18.0), (6.0, -18.0), (14.0, -14.0), (16.0, -7.0)];
/// The professor's white hair, which stands out at the sides.
fn wild_hair() -> Rc<Pic> {
    pic("t11 hair", 84, 64, (42.0, 40.0), |x| {
        let g = tones(0xD3D8E8);
        let t = [g[1], g[2], 0xE6EAF4, 0xF4F6FC, PURE];
        for q in [-1.0, 1.0] {
            for (a, b, long, way) in [(13.0, 6.0, 16.0, 0.35), (14.0, 0.0, 20.0, 0.02), (14.0, -6.0, 21.0, -0.35), (12.0, -11.0, 20.0, -0.75), (8.0, -14.0, 17.0, -1.1)] {
                tuft(x, (q * a, b), long, 4.5, if q > 0.0 { way } else { PI - way }, &t);
            }
        }
        for (a, long, way) in [(-4.0, 13.0, -1.9), (3.0, 16.0, -1.5), (0.0, 11.0, -1.2)] {
            tuft(x, (a, -13.0), long, 4.0, way, &t);
        }
        x.plate(0.0, 0.0, &HEAD, &[0xC2C9DC, 0xDCE1EE, 0xE6EAF4, 0xF4F6FC, PURE]);
    })
}
fn hair(c: C) -> Rc<Pic> {
    pic(&format!("t11 hair {c}"), 84, 64, (42.0, 40.0), |x| {
        let t = [dark(c, 0.45), dark(c, 0.2), c, light(c, 0.3), light(c, 0.6)];
        for (a, b, long, way) in [(-13.0, -6.0, 12.0, -2.7), (-10.0, -12.0, 16.0, -2.2), (-3.0, -14.0, 17.0, -1.75), (4.0, -14.0, 18.0, -1.4), (10.0, -12.0, 16.0, -0.95), (13.0, -6.0, 12.0, -0.45)] {
            tuft(x, (a, b), long, 4.5, way, &t);
        }
        x.plate(0.0, 0.0, &HEAD, &t);
    })
}
fn hard_hat(c: C) -> Rc<Pic> {
    pic(&format!("t11 hard hat {c}"), 60, 44, (30.0, 30.0), |x| {
        x.plate(0.0, 0.0, &[(-17.0, -8.0), (-15.0, -17.0), (-7.0, -23.0), (7.0, -23.0), (15.0, -17.0), (17.0, -8.0)], &tones(c));
        x.rect(-3.0, -24.0, 6.0, 16.0, light(c, 0.35));
        x.plate(0.0, 0.0, &[(-20.0, -9.0), (20.0, -9.0), (20.0, -5.0), (-20.0, -5.0)], &tones(c));
    })
}
fn goggles(x: &mut Px, px: f64, y: f64) {
    for q in [-1.0, 1.0] {
        x.rect(px + q * 20.0 - 2.0, y - 2.0, 4.0, 4.0, 0x5E3D17);
        x.rect(px + q * 20.0 - 2.0, y - 2.0, 4.0, 1.0, 0xA9743F);
    }
    for q in [-1.0, 1.0] {
        for (rad, c) in [(10.0, 0x5E3D17), (9.0, BRASS), (8.2, GILT)] {
            x.ring_by(px + q * 10.7, y, (rad, rad * 1.12), c, 2.0);
        }
    }
    x.rect(px - 1.0, y - 1.0, 3.0, 2.0, GILT);
}
/// A dark face: its colour, and the shade under the hair.
fn face(x: &mut Px, px: f64, y: f64, w: f64, (c, brow): (C, C)) {
    for j in 0..21 {
        let q = w * if j < 15 { 1.0 } else { 1.0 - 0.09 * (j - 14) as f64 };
        x.rect(px - q / 2.0, y - 9.0 + j as f64, q, 1.0, if j < 3 { brow } else { c });
    }
}
const CLEAN: (C, C) = (0x171326, 0x0D0A18);
/// Smoke from a singed head.
fn smoke(x: &mut Px, px: f64, y: f64, u: f64) {
    x.disc(px, y, (1.0 + 2.0 * u) * (1.0 - u * 0.4), 0x6A6480);
}
/// While it waits, everybody goes on blinking in their own time.
fn blinks(e: &mut Pair, t: f64, clock: f64, late: f64) {
    let waits = keys(t, &[(4.2, 0.0), (4.35, 1.0), (4.95, 1.0), (5.1, 0.0)]) * ease((clock - t - 0.3) / 0.5);
    e.open *= 1.0 - 0.94 * waits * bump((clock + late) % 3.7, 1.0, 1.23);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, k) = (EYES, keys(t, &[(0.6, 0.0), (1.35, 1.0), (OUT - 0.1, 1.0), (OUT + 0.75, 0.0)]));
    let soot = keys(t, &[(POP + 0.02, 0.0), (POP + 0.08, 1.0), (6.65, 1.0), (6.95, 0.0)]);
    let hot = keys(t, &[(3.8, 0.0), (POP - 0.1, 1.0), (POP, 0.0)]);
    e.size = mix(1.0, 0.62, k);
    glance(&mut e, 0.0, 90.0, 0.7 * keys(t, &[(1.4, 0.0), (1.7, 1.0), (2.7, 1.0), (3.0, 0.0)]));
    glance(&mut e, 70.0, 250.0, 0.7 * keys(t, &[(2.9, 0.0), (3.2, 1.0), (3.7, 1.0), (4.0, 0.0)]));
    glance(&mut e, 240.0, 200.0, 0.6 * keys(t, &[(4.0, 0.0), (4.3, 1.0), (4.8, 1.0), (5.1, 0.0)]));
    e.size *= 1.0 + 0.12 * hot;
    e.x += hot * 2.5 * (cx.c * 58.0).sin();
    if t > POP && t < POP + 0.35 {
        e.open *= 0.1 + 0.9 * ease((t - POP - 0.15) / 0.2);
    }
    for a in [2.0, 6.25, 6.55] {
        e.blink(t, a);
    }
    blinks(&mut e, t, cx.c, 0.0);
    e.joyful(t, 7.95, 8.5, 6.0);
    if soot > 0.0 {
        e.col = Some((0xA7A3B4, soot));
    }
    let mut p = cx.go(k, 80.0 * CP, mix(112.0, 108.0, hot) * CP, FULL, 0.0);
    if t > OUT - 0.2 {
        p.x = mix(224.0, cx.home.x, keys(t, &[(OUT - 0.15, 0.0), (OUT + 0.42, 1.0)])) + 34.0 * hill(t, OUT, OUT + 0.95);
        p.y = mix(112.0 * CP, cx.home.y, keys(t, &[(OUT + 0.1, 0.0), (OUT + 0.9, 1.0)]));
    }
    let w = keys(t, &[(1.15, 0.0), (1.45, 1.0), (OUT - 0.15, 1.0), (OUT + 0.1, 0.0)]);
    let (x, y) = (80.0 + r(e.x / SQ * 0.6), 80.0 + r(e.y / SQ * 0.6));
    let mut a = Actor::at(p, e, Whose::Lead);
    if w > 0.0 {
        a.under = Some(Box::new(move |p| {
            p.alpha(w);
            p.with(|p| {
                p.shift(x, y);
                p.scale(1.0 / (1.0 + 0.12 * soot), 1.0 + 0.16 * soot);
                p.stamp(&wild_hair(), 0.0, 2.0);
            });
            face(p, x, y, 36.0, if soot > 0.3 { (0x2E2A34, 0x1A171F) } else { CLEAN });
        }));
        a.over = Some(Box::new(move |p| {
            p.alpha(w);
            goggles(p, x, y - r(8.0 * (1.0 - w)));
            if soot > 0.2 {
                sooty(p, x, y, t);
            }
        }));
    }
    a
}
/// Soot round the goggles, and smoke.
fn sooty(p: &mut Px, x: f64, y: f64, t: f64) {
    for i in 0..46 {
        let n = i as f64;
        let ((s, c), rad) = ((rnd(n) * TAU).sin_cos(), 11.0 + rnd(n + 7.0) * 9.0);
        let (a, b) = (c * rad * 1.1, s * rad * 0.8);
        if (a.abs() - 10.0).abs() > 6.0 || b.abs() > 8.0 {
            p.rect(x + a, y + b, 2.0, 2.0, if i % 2 > 0 { 0x0B090F } else { 0x3A3542 });
        }
    }
    for i in 0..9 {
        let n = i as f64;
        let u = (t * 0.9 + n / 9.0) % 1.0;
        smoke(p, x - 14.0 + n * 3.5 + (u * 6.0 + n).sin() * 2.0, y - 20.0 - u * 20.0, u);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        blinks(&mut q.e, t, cx.c, 0.6 + i as f64 * 0.77);
        match i {
            0 => pusher(t, cx, q),
            1 => peeper(t, cx, q),
            _ => judge(t, cx, q, i),
        }
    }
}
/// The one who pushes the words down with a plunger.
fn pusher<'a>(t: f64, cx: &'a Cx, q: &mut Actor<'a>) {
    let w = keys(t, &[(1.0, 0.0), (1.3, 1.0), (OUT - 0.1, 1.0), (OUT + 0.2, 0.0)]);
    let k = keys(t, &[(0.75, 0.0), (1.5, 1.0), (OUT - 0.05, 1.0), (OUT + 0.8, 0.0)]);
    let hop = 2.0 * (t * 4.0).sin().abs() * keys(t, &[(1.6, 0.0), (1.8, 1.0), (3.0, 1.0), (3.2, 0.0)]);
    place(q, cx, 0, w, k, (35.0, 90.0 - hop), 0.48, 0.0);
    let push = keys(t, &[(1.7, 0.0), (1.9, 1.0), (3.1, 1.0), (3.3, 0.0)]) * (t * 13.0).sin() * 5.0;
    q.e.open *= 1.0 - 0.85 * keys(t, &[(POP, 0.0), (POP + 0.05, 1.0), (POP + 0.3, 1.0), (POP + 0.5, 0.0)]);
    wearing(q, w, |p, x, y| {
        p.stamp(&hair(CLOTHES[0]), x, y + 1.0);
        face(p, x, y, 35.0, CLEAN);
    }, move |p, x, y, u| {
        goggles(p, x, y - r(u / 2.0));
        if t <= 1.5 || t >= 3.6 {
            return;
        }
        p.alpha(keys(t, &[(1.5, 0.0), (1.7, 1.0), (3.35, 1.0), (3.6, 0.0)]));
        let (a, b) = (x - 37.0, y + push);
        p.rect(a - 1.0, b - 34.0, 3.0, 34.0, 0x8A5A34);
        p.rect(a - 1.0, b - 34.0, 1.0, 34.0, 0xD8A668);
        p.oval(a, b + 1.0, 8.0, 4.0, 0xA83224);
        p.oval(a, b, 7.0, 3.0, 0xE8503C);
        p.line_by(x - 16.0, y + 9.0, a, b - 16.0, 0xE9E4F5, 4.0);
    });
}
/// The one who looks into the horn.
fn peeper<'a>(t: f64, cx: &'a Cx, q: &mut Actor<'a>) {
    let w = keys(t, &[(2.4, 0.0), (2.7, 1.0), (OUT - 0.05, 1.0), (OUT + 0.25, 0.0)]);
    let k = keys(t, &[(2.3, 0.0), (3.2, 1.0), (OUT, 1.0), (OUT + 0.85, 0.0)]);
    let thrown = keys(t, &[(POP, 0.0), (POP + 0.22, 1.0), (POP + 0.75, 0.0)]);
    let peek = keys(t, &[(4.0, 0.0), (4.4, 1.0), (POP - 0.02, 1.0), (POP + 0.1, 0.0)]);
    let soot = keys(t, &[(POP, 0.0), (POP + 0.08, 1.0), (6.75, 1.0), (7.05, 0.0)]);
    place(q, cx, 1, w, k, (139.0 - 8.0 * thrown, 67.0 + 4.0 * peek - 17.0 * thrown), 0.48, -34.0);
    glance(&mut q.e, 125.0, 260.0, 0.9 * peek);
    q.e.size *= 1.0 + 0.12 * peek;
    q.e.open *= 1.0 - 0.9 * keys(t, &[(POP, 0.0), (POP + 0.04, 1.0), (POP + 0.3, 1.0), (POP + 0.5, 0.0)]);
    let grey = keys(t, &[(POP + 0.02, 0.0), (POP + 0.08, 0.75), (6.75, 0.75), (7.1, 0.0)]);
    if grey > 0.0 {
        q.e.col = Some((0x4A4552, grey));
    }
    wearing(q, w, move |p, x, y| {
        p.with(|p| {
            p.shift(x, y);
            p.scale(1.0, 1.0 + 0.35 * soot);
            p.stamp(&hair(if soot > 0.3 { 0x4A4552 } else { CLOTHES[1] }), 0.0, 1.0);
        });
        face(p, x, y, 35.0, if soot > 0.3 { (0x2E2A34, CLEAN.1) } else { CLEAN });
    }, move |p, x, y, u| {
        goggles(p, x, y - r(u / 2.0));
        if soot > 0.2 {
            for j in 0..7 {
                let v = (t * 0.9 + j as f64 / 7.0) % 1.0;
                smoke(p, x - 12.0 + j as f64 * 4.0, y - 20.0 - v * 18.0, v);
            }
        }
    });
}
/// Those on the shelf, in hard hats: they duck, and hold up their marks.
fn judge<'a>(t: f64, cx: &'a Cx, q: &mut Actor<'a>, i: usize) {
    let late = i as f64 * 0.1;
    let w = keys(t, &[(3.6 + late, 0.0), (3.9 + late, 1.0), (7.3, 1.0), (7.6, 0.0)]);
    let duck = keys(t, &[(POP - 0.45, 0.0), (POP - 0.2, 1.0), (POP + 0.45, 1.0), (POP + 0.75, 0.0)]);
    let card = keys(t, &[(6.55 + i as f64 * 0.08, 0.0), (6.8 + i as f64 * 0.08, 1.0), (7.25, 1.0), (7.5, 0.0)]);
    sit(q, cx, i, w);
    q.e.y += 13.0 * duck;
    q.e.open *= 1.0 - 0.9 * duck;
    wearing(q, w, |p, x, y| face(p, x, y, 33.0, CLEAN), move |p, x, y, u| {
        p.stamp(&hard_hat([0xFFC740, 0xFFC740, 0x5B9BE8, 0xA98AF0, 0xFF8A6A][i]), x, y - u + r(3.0 * duck));
        if card <= 0.0 {
            return;
        }
        p.alpha(card);
        let y = y + 30.0 + r(18.0 * (1.0 - card));
        p.rect(x - 1.0, y + 8.0, 2.0, 12.0, 0x8A5A34);
        p.rect(x - 13.0, y - 8.0, 26.0, 18.0, 0x2A2540);
        p.rect(x - 12.0, y - 7.0, 24.0, 16.0, 0xF5EFDC);
        p.words(if i == 3 { "9" } else { "10" }, x, y - 4.0, 2.0, 0xD8313A, None, flat);
    });
}
