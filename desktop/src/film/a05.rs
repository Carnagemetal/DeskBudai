//! Pinned Up: a reminder is due. The leader slaps a big yellow note on the chat, hammers its pin in and nudges it straight. At
//! the end the note folds itself into a paper plane and flies off. The others have a spirit level, and wheel the bin out.

use super::a04::{DUST, idle, swing};
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine};
use std::rc::Rc;

/// The note lands; the hammer's taps; the nudge; the button; the tick; it folds; it flies.
const SLAP: f64 = 0.98;
const TAPS: [f64; 3] = [1.6, 1.95, 2.3];
const NUDGE: f64 = 3.55;
const PRESS: f64 = 4.75;
const TICK: f64 = 4.95;
const FOLD: f64 = 5.55;
const FLY: f64 = 6.2;
const WAIT: (f64, f64) = (4.3, 4.6);
/// Where the pin is, in the box's units, and how big the note is, in squares.
const PIN: (f64, f64) = (196.0, 166.0);
const NW: f64 = 104.0;
const NH: f64 = 90.0;

pub const SCENE: Scene = Scene {
    id: "A5",
    name: "Pinned Up",
    when: When::Reminder,
    len: |_| 8.2,
    wait: Some(WAIT),
    read: 1.1,
    tidy: false,
    sounds: |_| {
        let mut l = whoosh(0.35, false, 500.0);
        l.extend(thud(SLAP));
        l.push((980.0, 1800.0, 500.0, 90.0, 0.16, Hiss));
        for (i, a) in TAPS.iter().enumerate() {
            l.extend([(a * 1000.0, 880.0 + i as f64 * 90.0, 500.0, 60.0, 0.22, Sine), (a * 1000.0, 2400.0, 900.0, 40.0, 0.12, Hiss)]);
        }
        l.extend([(3120.0, 500.0, 640.0, 160.0, 0.07, Sine), (NUDGE * 1000.0, 300.0, 420.0, 130.0, 0.12, Sine)]);
        l.extend(bing_at(NUDGE + 0.35, 784.0));
        l.extend(pop(PRESS));
        l.push((TICK * 1000.0, 700.0, 1500.0, 300.0, 0.1, Hiss));
        l.extend(bing(TICK + 0.34));
        l.extend(pop(5.45));
        l.extend([(5600.0, 900.0, 1600.0, 110.0, 0.1, Hiss), (5820.0, 1100.0, 1900.0, 110.0, 0.1, Hiss), (6020.0, 1300.0, 2200.0, 90.0, 0.1, Hiss)]);
        l.extend(whoosh(6.35, true, 700.0));
        l
    },
    sample: || Said::new("REMINDER", "Put the bins out\nToday, before 7 pm", &["Done", "Later"], false),
    paint,
    words: |t, _, g| {
        let k = keys(t, &[(0.5, 0.0), (SLAP, 1.0), (5.7, 1.0), (6.4, 0.0)]);
        let taps: f64 = TAPS.iter().map(|a| 3.0 * swing(t, *a, 9.0, 34.0)).sum();
        g.all_by(|i| (mix(1.0, 0.3, k), 0.0, 9.0 * swing(t, SLAP, 7.0, 26.0) * if i % 2 == 1 { -1.0 } else { 1.0 } + taps));
    },
    actor,
    team: Some(team),
    mid: Some(mid),
    over_team: Some(bin),
    shake: |t| 4.0 * swing(t, SLAP, 9.0, 34.0).abs(),
    ..USUAL
};

// ---- the note

fn paper() -> Rc<Pic> {
    pic("a5note", NW as i32, NH as i32, (0.0, 0.0), |x| {
        let (w, h) = (NW as i32, NH as i32);
        for j in 0..h {
            for i in (0..w).filter(|i| i + j <= w + h - 15) {
                let (a, b) = (i as f64, j as f64);
                let v = (a * 0.3 + b) / (NW * 0.3 + NH) * 3.0 + (bay(i, j) / 16.0 - 0.5) * 0.8;
                let c = match j {
                    14 => 0xE3B52C,
                    0..14 => if v + 0.4 > 0.7 { 0xF2C63A } else { 0xF7CF4C },
                    _ => if i == 0 { 0xFFF3B0 } else if v < 0.9 { 0xFFE37A } else if v < 2.2 { 0xFFDA5E } else { 0xF6CC48 },
                };
                x.dot(a, b, c);
            }
        }
        for j in (30..h - 4).step_by(12) {
            for i in (4..w - 4).filter(|i| i + j < w + h - 18) {
                x.dot(i as f64, j as f64, 0xEBC445);
            }
        }
        // (its corner, folded over)
        for j in 0..14 {
            for i in 0..14 - j {
                x.dot((w - 15 + i) as f64, (h - 15 + j) as f64, if i + j > 11 { 0xA87C14 } else if i + j < 3 { 0xFFF6C8 } else { 0xE9BD3C });
            }
        }
        x.rect(0.0, NH - 1.0, NW - 14.0, 1.0, 0xB98A18);
    })
}
/// The pin, `out` squares out of the wall.
fn pin(x: &mut Px, px: f64, py: f64, out: f64) {
    x.line(px, py + 1.0, px - 1.0 - out * 0.5, py + 3.0 + out, 0xC6CBDA);
    let (a, b) = (px + out * 0.6, py - out);
    x.disc(a, b, 5.0, 0x7A1420);
    x.disc(a - 0.4, b - 0.4, 4.0, 0xE2483D);
    x.disc(a - 1.4, b - 1.6, 1.5, 0xFFC0B8);
}
/// How far the note hangs askew.
fn askew(t: f64) -> f64 {
    let still = keys(t, &[(0.35, 0.1), (0.7, 0.16), (SLAP, -0.1), (NUDGE - 0.05, -0.1), (NUDGE + 0.22, 0.018), (NUDGE + 0.5, 0.0)]);
    still + TAPS.iter().enumerate().map(|(i, a)| (0.085 - 0.015 * i as f64) * swing(t, *a, 4.2, 12.0)).sum::<f64>()
}
/// The plane's way: where it is, where it points, and how much of the way is behind it.
fn flight(t: f64) -> (f64, f64, f64, f64) {
    let u = cl((t - FLY) / 1.15);
    let at = |k: f64| {
        let mut l = [(200.0, 288.0), (110.0, 400.0), (150.0, 150.0), (330.0, 205.0), (520.0, 120.0)];
        for n in (1..l.len()).rev() {
            for i in 0..n {
                l[i] = (mix(l[i].0, l[i + 1].0, k), mix(l[i].1, l[i + 1].1, k));
            }
        }
        l[0]
    };
    let v = u * u * (1.6 - 0.6 * u);
    let (a, b) = (at(v), at(v + 0.01));
    (a.0, a.1, (b.1 - a.1).atan2(b.0 - a.0), u)
}
/// The note as it folds: `corners` first, then all of it (`whole`) into a plane, turned by `by`.
fn plane(x: &mut Px, (px, py): (f64, f64), corners: f64, whole: f64, by: f64) {
    let (s, c) = by.sin_cos();
    let to = |p: (f64, f64)| (px + p.0 * c - p.1 * s, py + p.0 * s + p.1 * c);
    let fold = |a: (f64, f64), b: (f64, f64)| to((mix(a.0, b.0, whole), mix(a.1, b.1, whole)));
    let (w, h) = (NW / 2.0, NH / 2.0);
    let shape = |x: &mut Px, l: &[(f64, f64)], c: C| x.plate(0.0, 0.0, l, &[c; 5]);
    if whole <= 0.0 {
        let q = w * corners;
        shape(x, &[(-w + q, -h), (w - q, -h), (w, -h + q), (w, h), (-w, h), (-w, -h + q)].map(to), 0xFFDA5E);
        for d in [-1.0, 1.0] {
            shape(x, &[(d * (w - q), -h), (d * w, -h + q), (d * (w - q), -h + q)].map(to), if d > 0.0 { 0xC99A22 } else { 0xE9BD3C });
        }
        let mut j = -h + w + 4.0;
        while j < h - 2.0 {
            x.line(px - w + 4.0, py + j, px + w - 4.0, py + j, 0xEBC445);
            j += 12.0;
        }
        x.rect(px - w, py + h - 2.0, NW, 1.0, 0xD9A92C);
        return;
    }
    let nose = fold((0.0, -h), (0.0, -24.0));
    let tail = fold((0.0, h), (0.0, 9.0));
    for (d, c) in [(1.0, 0xE3B52C), (-1.0, 0xFFE88E)] {
        let tip = (d * 17.0, 15.0);
        shape(x, &[nose, fold((d * w, w - h), tip), fold((d * w, h), tip), tail], c);
    }
    shape(x, &[nose, fold((-1.0, h), (-4.0, 14.0)), fold((1.0, h), (4.0, 14.0))], 0xA87C14);
    let tip = fold((-w, w - h), (-17.0, 15.0));
    x.line(nose.0, nose.1, tip.0, tip.1, 0xFFF6C8);
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    if t > SLAP && t < SLAP + 0.6 {
        let u = (t - SLAP) / 0.6;
        for i in 0..22 {
            let n = i as f64;
            let s = if i % 2 == 1 { 1.0 } else { -1.0 };
            l.m.disc(70.0 + s * (52.0 + 13.0 * u), 62.0 + rnd(n) * 84.0, 3.4 * (1.0 - u) * (0.5 + rnd(n + 7.0)), DUST[usize::from(i % 3 > 0)]);
        }
    }
    if t >= FOLD {
        let (x, y, way, u) = flight(t);
        if u < 1.0 {
            for i in [1.0, 3.0, 5.0, 7.0].map(|i| t - i * 0.05).into_iter().filter(|a| u > 0.05 && *a > FLY) {
                let p = flight(i);
                l.f.rect(p.0 / CP, p.1 / CP, 2.0, 2.0, 0xC9CBDA);
            }
            let by = mix(0.0, way + PI / 2.0, ease((t - FLY + 0.1) / 0.3));
            plane(&mut l.f, (mix(PIN.0, x, ease((t - FLY) / 0.2)) / CP, y / CP), ease((t - FOLD) / 0.3), ease((t - FOLD - 0.26) / 0.42), by);
        }
    }
    let po = (t - 5.42) / 0.6;
    if po > 0.0 && po < 1.0 {
        pin(&mut l.f, PIN.0 / CP + 26.0 * po, PIN.1 / CP - 34.0 * po + 150.0 * po * po, 3.0);
    }
}
/// The reminder's words, as big as they fit on the note: each line, how big, and how far down it stands.
fn written(g: &G) -> Vec<(String, f64, f64, bool)> {
    let text = g.cx.said.text.trim();
    let (head, rest) = text.split_once('\n').unwrap_or((text, ""));
    let (top, foot) = (68.0, if g.cx.said.btn.is_empty() { 186.0 } else { 150.0 });
    let mut out = vec![];
    for size in [32.0, 27.0, 23.0, 19.0, 16.0, 14.0] {
        let small = (size * 0.5f64).max(13.0);
        let most = if size > 14.0 { 9 } else { 5 };
        let (a, b) = (g.lines(head, size, 262.0, most), g.lines(rest, small, 262.0, if size > 14.0 { 9 } else { 1 }));
        let tall = a.len() as f64 * size * 1.16 + b.len() as f64 * small * 1.35 + if b.is_empty() { 0.0 } else { small * 0.2 };
        out.clear();
        let mut y = (top + foot - tall) / 2.0;
        for (l, _) in a {
            out.push((l, size, y + size * 0.87, true));
            y += size * 1.16;
        }
        y += small * 0.2;
        for (l, _) in b {
            out.push((l, small, y + small * 1.15, false));
            y += small * 1.35;
        }
        if tall <= foot - top {
            break;
        }
    }
    out
}
fn mid(t: f64, cx: &Cx, g: &mut G) {
    if (0.33..FOLD).contains(&t) {
        g.with(|g| note(t, cx, g));
    }
    if t < 5.42 && t > 1.3 {
        let mut l = Px::new(24, 24);
        let hit = TAPS.iter().filter(|a| t >= **a).count();
        pin(&mut l, 11.0, 13.0, [6.0, 4.0, 2.0, 0.0][hit]);
        g.alpha(ease((t - 1.3) / 0.15));
        g.px(&l, PIN.0 - 11.0 * CP, PIN.1 - 13.0 * CP, CP);
    }
}
fn note(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(0.35, 0.0), (SLAP, 1.0)]);
    g.only_chat();
    g.shift(mix(300.0, PIN.0, k), mix(-110.0, PIN.1, k) - 10.0 * bump(t, SLAP - 0.25, SLAP));
    g.about(0.0, 0.0, askew(t), 1.0 + 0.05 * bump(t, SLAP - 0.3, SLAP) - 0.02 * bump(t, SLAP, SLAP + 0.2));
    let (x, y, tall) = (-NW * 1.4, -20.0, NH * CP);
    g.with(|g| {
        g.alpha(0.4);
        let far = 7.0 + 16.0 * bump(t, 0.35, SLAP + 0.1);
        g.poly(&[(x, y), (-x, y), (-x, y + tall - 42.0), (-x - 42.0, y + tall), (x, y + tall)].map(|p| (p.0 + far, p.1 + far)), 0);
    });
    g.pic(&paper(), x, y, CP);
    // ---- what's written on it, till it folds
    g.alpha(1.0 - ease((t - FOLD + 0.16) / 0.14));
    let said = &cx.said;
    let head = crate::chat::fit(&said.head.to_uppercase(), 14.0, 230.0);
    let w = g.text(&head, 0.0, 62.0, true, 14.0, if said.alert { 0xA8201A } else { 0x7A5806 }, Al::Mid);
    if said.alert {
        for q in [-1.0, 1.0] {
            let a = q * (w / 2.0 + 14.0);
            g.poly(&[(a, 50.0), (a - 7.0, 62.0), (a + 7.0, 62.0)], 0xA8201A);
            g.rect(a - 1.0, 54.0, 2.0, 4.0, 0xFFDA5E);
            g.rect(a - 1.0, 59.0, 2.0, 1.5, 0xFFDA5E);
        }
    }
    for (l, size, y, big) in written(g) {
        g.text(&l, 0.0, y, true, size, if big { 0x2A2108 } else { 0x5E4610 }, Al::Mid);
    }
    let there = 1.0 - ease((t - PRESS - 0.3) / 0.25);
    if there > 0.0 && !said.btn.is_empty() {
        g.with(|g| {
            g.alpha(there);
            let w = g.buttons_wide(&said.btn);
            let k = (274.0 / w).min(1.0);
            g.shift(0.0, 176.0);
            g.scale(k, k);
            g.buttons(&said.btn, -w / 2.0, -16.0, cx.press(t, PRESS, PRESS + 0.28), t > SLAP && t < PRESS);
        });
    }
    // ---- a big tick, if it was the first button
    let c = cl((t - TICK) / 0.36);
    if c > 0.0 && cx.pressed == Some(0) {
        let l = [(-74.0, 96.0), (-22.0, 156.0), (92.0, 20.0)];
        let to = |a: (f64, f64), b: (f64, f64), k: f64| (mix(a.0, b.0, k), mix(a.1, b.1, k));
        let mut way = vec![l[0], to(l[0], l[1], cl(c / 0.35))];
        if c > 0.35 {
            way.push(to(l[1], l[2], ease((c - 0.35) / 0.65)));
        }
        g.line(&way, 0x0F5B33, 30.0);
        g.line(&way, 0x35C97A, 21.0);
    }
}

// ---- the leader

fn hammer(x: &mut Px, t: f64, (px, py): (f64, f64)) {
    let mut a = 0.0;
    for (i, q) in TAPS.iter().enumerate() {
        let from = if i > 0 { TAPS[i - 1] + 0.09 } else { 0.0 };
        if t >= from && (i == 2 || t < q + 0.09) {
            a += keys(t, &[(q - 0.26, if i > 0 { 0.35 } else { 0.8 }), (q - 0.12, 1.05), (*q, 0.0), (q + 0.05, 0.03), (q + 0.09, if i < 2 { 0.35 } else { 0.6 })]);
        }
    }
    let (hx, hy) = (54.0, 92.0);
    let (dx, dy) = (px + 2.0 - hx, py - 9.0 - hy);
    let (s, c) = (dy.atan2(dx) + a).sin_cos();
    let (tx, ty) = (hx + c * dx.hypot(dy), hy + s * dx.hypot(dy));
    x.line_by(hx - c * 8.0, hy - s * 8.0, tx, ty, 0x6B3F1A, 5.0);
    x.line_by(hx - c * 8.0, hy - s * 8.0 - 1.0, tx, ty - 1.0, 0xC98A4B, 3.0);
    for (far, dx, dy, col, thick) in [(8.0, 0.0, 0.0, 0x2B2E38, 11.0), (8.0, -1.0, -1.0, 0x8E93A8, 8.0), (7.0, -2.0, -3.0, 0xE8EAF2, 2.0)] {
        x.line_by(tx + s * far + dx, ty - c * far + dy, tx - s * far + dx, ty + c * far + dy, col, thick);
    }
    for v in TAPS.map(|q| (t - q) / 0.22).into_iter().filter(|v| *v > 0.0 && *v < 1.0) {
        for i in 0..7 {
            let (s, c) = (i as f64 / 7.0 * TAU + 0.3).sin_cos();
            x.line(px + c * (9.0 + 8.0 * v), py + s * (9.0 + 8.0 * v), px + c * (12.0 + 9.0 * v), py + s * (12.0 + 9.0 * v), 0xFFF1B8);
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, h) = (EYES, cx.home);
    let x = keys(t, &[(0.2, h.x), (SLAP, 262.0), (SLAP + 0.15, 262.0), (1.42, 306.0), (2.45, 306.0), (2.85, 392.0), (NUDGE - 0.15, 394.0), (NUDGE + 0.1, 384.0), (NUDGE + 0.45, 392.0), (6.75, 392.0), (7.55, h.x)]);
    let y = keys(t, &[(0.2, h.y), (SLAP, 164.0), (1.42, 170.0), (2.6, 170.0), (3.1, 300.0), (6.75, 300.0), (7.55, h.y)]);
    let s = keys(t, &[(0.2, h.s), (SLAP, 0.6), (2.55, 0.6), (3.05, 0.54), (6.75, 0.54), (7.55, h.s)]);
    e.roll = 0.3 * keys(t, &[(2.95, 0.0), (3.2, 1.0), (3.4, 1.0), (NUDGE, 0.0)]);
    e.x = -10.0 * keys(t, &[(1.35, 0.0), (1.5, 1.0), (2.5, 1.0), (2.7, 0.0)]) - 13.0 * keys(t, &[(2.95, 0.0), (3.15, 1.0), (5.9, 1.0), (6.2, 0.0)]);
    e.y = keys(t, &[(SLAP - 0.15, 0.0), (SLAP, 8.0), (SLAP + 0.25, 0.0)]);
    e.open = 1.0 - 0.6 * bump(t, SLAP - 0.03, SLAP + 0.25);
    for a in TAPS {
        e.open *= 1.0 - 0.7 * bump(t, a - 0.04, a + 0.16);
    }
    e.joyful(t, NUDGE + 0.45, PRESS - 0.1, 6.0);
    if t > FLY && t < 7.4 {
        let ((a, b, ..), w) = (flight(t), keys(t, &[(FLY, 0.0), (FLY + 0.2, 1.0), (7.05, 1.0), (7.4, 0.0)]));
        e.x += w * 18.0 * ((a - x) / 90.0).tanh();
        e.y += w * 13.0 * ((b - y) / 90.0).tanh();
    }
    e.joyful(t, 7.2, 7.75, 0.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(Spot { x, y, s }, e, Whose::Lead);
    let k = keys(t, &[(1.28, 0.0), (1.45, 1.0), (2.45, 1.0), (2.65, 0.0)]);
    if k > 0.0 {
        // (the pin, in the squares of its own picture)
        let u = 1.0 / (SQ * s);
        let at = (80.0 + (PIN.0 - x) * u, 80.0 + (PIN.1 - y) * u);
        a.over = Some(Box::new(move |x| {
            hammer(x, t, at);
            x.thin(k);
        }));
    }
    a
}

// ---- the others

/// How far across the bin is.
fn bin_x(t: f64) -> f64 {
    if t < 5.2 {
        112.0
    } else if t < 5.9 {
        mix(112.0, 340.0, ease((t - 5.2) / 0.5))
    } else {
        340.0 + 150.0 * ((t - 5.9) / 0.6).powi(2).min(1.4)
    }
}
/// A green bin on wheels. Its lid opens for the last bag.
fn bin(t: f64, cx: &Cx, g: &mut G) {
    if cx.others() < 2 || !(2.3..=6.9).contains(&t) {
        return;
    }
    let mut l = Px::new(SW, SH);
    let (x, y, c) = (bin_x(t) / CP, 188.0, tones(0x3F8F5A));
    let open = keys(t, &[(5.35, 0.0), (5.55, 1.0), (5.85, 1.0), (6.0, 0.0)]);
    l.plate(x, y, &[(-13.0, -31.0), (13.0, -31.0), (11.0, -3.0), (-10.0, -3.0)], &c);
    for q in [-6.0, 0.0, 6.0] {
        l.rect(x + q, y - 26.0, 1.0, 20.0, c[1]);
    }
    l.disc(x - 9.0, y - 4.0, 4.0, 0x0A0B0E);
    l.disc(x - 9.0, y - 4.0, 2.0, 0x8E93A8);
    l.rect(x + 6.0, y - 3.0, 5.0, 3.0, c[0]);
    l.rect(x - 18.0, y - 32.0, 6.0, 3.0, c[1]);
    if open > 0.02 {
        let (s, z) = (-1.9 * open).sin_cos();
        for n in 0..28 {
            let f = n as f64;
            l.rect(x - 14.0 + z * f, y - 33.0 + s * f, 2.0, 3.0, if n > 25 { c[4] } else { c[3] });
        }
    } else {
        l.plate(x, y, &[(-15.0, -35.0), (-10.0, -37.0), (12.0, -37.0), (15.0, -34.0), (15.0, -31.0), (-15.0, -31.0)], &c);
    }
    l.thin(keys(t, &[(2.4, 0.0), (2.85, 1.0)]));
    g.full(&l);
}
fn beanie(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 67.0, &[(-21.0, 0.0), (-19.0, -9.0), (-11.0, -15.0), (11.0, -15.0), (19.0, -9.0), (21.0, 0.0)], &t);
    for n in 0..8 {
        x.rect(62.0 + n as f64 * 5.0, 56.0, 1.0, 8.0, t[1]);
    }
    x.rect(57.0, 64.0, 46.0, 5.0, t[1]);
    x.rect(57.0, 64.0, 46.0, 1.0, t[4]);
}
/// A paper hat, as a builder folds one.
fn paper_hat(x: &mut Px, c: C) {
    for j in 0..13 {
        let f = j as f64;
        x.rect(61.0 + f * 0.4, 68.0 - f, 38.0 - f * 0.8, 1.0, if j % 4 == 3 { 0xC9CBDA } else { 0xE8E6DC });
    }
    x.plate(80.0, 69.0, &[(-24.0, -3.0), (24.0, -3.0), (22.0, 1.0), (-22.0, 1.0)], &[0x8E93A8, 0xC9CBDA, 0xE8E6DC, 0xF5F3EA, 0xFFFFFF]);
    x.rect(70.0, 58.0, 20.0, 4.0, c);
}
/// A spirit level held up under the note.
fn level(x: &mut Px, c: C, by: f64) {
    let y = 43.0;
    for d in [-1.0, 1.0] {
        x.line_by(80.0 + d * 33.0, y + 5.0, 80.0 + d * 27.0, 75.0, c, 3.0);
    }
    x.rect(38.0, y - 5.0, 84.0, 10.0, 0x4A3506);
    x.rect(38.0, y - 5.0, 84.0, 9.0, c);
    x.rect(38.0, y - 5.0, 84.0, 2.0, light(c, 0.5));
    x.rect(66.0, y - 3.0, 28.0, 5.0, 0xD8FFE4);
    x.rect(72.0, y - 3.0, 1.0, 5.0, 0x23252C);
    x.rect(87.0, y - 3.0, 1.0, 5.0, 0x23252C);
    x.disc(80.0 + (by * -75.0).clamp(-10.0, 10.0), y - 1.0, 2.4, 0x23B266);
}
/// The last bag of rubbish, thrown `u` of the way.
fn bag(x: &mut Px, u: f64, c: C) {
    let (a, b) = (mix(54.0, 18.0, u), 102.0 - 92.0 * u * (1.0 - u) - 8.0 * u);
    x.oval(a, b + 4.0, 12.0, 11.0, 0x0A0B0E);
    x.oval(a, b + 4.0, 11.0, 10.0, 0x30343F);
    x.disc(a - 3.0, b + 1.0, 5.0, 0x5A6072);
    x.rect(a - 3.0, b - 11.0, 7.0, 5.0, 0x30343F);
    x.rect(a - 4.0, b - 8.0, 9.0, 2.0, c);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        match i {
            0 => {
                let k = keys(t, &[(0.35, 0.0), (1.1, 1.0), (4.85, 1.0), (5.65, 0.0)]);
                let (w, by) = (worn(t, 0.5, 4.9, 0), askew(t));
                q.near(cx, i, k, 232.0, 476.0, 0.44, 14.0, 1);
                q.e.y -= k * 8.0;
                q.e.x += k * 30.0 * by;
                let e = q.e;
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| paper_hat(x, c));
                    thinned(x, w, |x| level(x, c, by));
                }));
            }
            1 => {
                let k = keys(t, &[(1.2, 0.0), (2.1, 1.0), (6.3, 1.0), (7.1, 0.0)]);
                let (w, x) = (worn(t, 1.3, 6.35, 0), bin_x(t));
                q.near(cx, i, k, (x - 60.0).min(290.0), 472.0, 0.42, 14.0, if t < 4.0 { 2 } else { 0 });
                q.look(k * (1.0 - 0.6 * q.e.joy), x, 460.0);
                let e = q.e;
                q.over = Some(Box::new(move |x| don(x, &e, w, |x| beanie(x, c))));
            }
            2 => {
                let k = keys(t, &[(1.15, 0.0), (2.15, 1.0), (6.5, 1.0), (7.35, 0.0)]);
                let (w, u) = (worn(t, 1.25, 6.45, 0), cl((t - 5.55) / 0.3));
                q.near(cx, i, k, 408.0, 474.0, 0.4, 14.0, if t < 4.0 { 2 } else { 1 });
                q.look(k * (1.0 - 0.6 * q.e.joy), 330.0, 440.0);
                let e = q.e;
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| beanie(x, c));
                    if u < 1.0 {
                        thinned(x, (w * 1.2).min(1.0), |x| bag(x, u, c));
                    }
                }));
            }
            // (marks out of ten for the straightening)
            _ => {
                let u = keys(t, &[(NUDGE + 0.3, 0.0), (NUDGE + 0.6, 1.0), (PRESS + 0.1, 1.0), (PRESS + 0.4, 0.0)]);
                let (e, w, y) = (q.e, worn(t, 1.0 + n * 0.1, 7.1, 0), 20.0 * (1.0 - u));
                let (mark, col) = if i % 2 == 1 { ("10", 0x23935A) } else { ("9", 0xB8324A) };
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| beanie(x, c));
                    thinned(x, u, |x| {
                        x.rect(103.0, 74.0 + y, 20.0, 20.0, 0x5F6474);
                        x.rect(103.0, 73.0 + y, 19.0, 20.0, 0xF5F3EA);
                        x.words(mark, 113.0, 77.0 + y, 2.0, col, None, flat);
                    });
                }));
            }
        }
    }
}
