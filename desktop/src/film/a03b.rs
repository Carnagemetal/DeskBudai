//! Five-Minute Call: the curtain's down, and the leader, with a headset and a list, calls everyone to their places. At the button
//! the curtain opens on the meeting, and there are flowers. The others are a horse, a singing lion and the front row.

use super::a02b::{Part, SHEET, back, behind, cut, dim, dress, headset, see};
use super::a04::{idle, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;

const PRESS: f64 = 4.7;
const OPEN: f64 = 4.95;
const WAIT: (f64, f64) = (4.5, 4.65);
const KNOCKS: [f64; 3] = [1.15, 1.35, 1.55];

pub const SCENE: Scene = Scene {
    id: "A3B",
    name: "Five-Minute Call",
    when: When::Event,
    len: |_| 8.4,
    wait: Some(WAIT),
    read: 1.0,
    tidy: false,
    sounds: |_| {
        let mut l = whoosh(0.15, false, 650.0);
        l.extend(KNOCKS.into_iter().flat_map(thud));
        l.extend(bing_at(1.75, 660.0));
        l.extend((0..5).map(|i| (2300.0 + i as f64 * 330.0, 300.0, 200.0, 60.0, 0.09, Sine)));
        l.extend(pop(PRESS));
        l.extend(whoosh(OPEN, true, 750.0));
        l.extend(tune(OPEN + 0.35, &[523.0, 659.0, 784.0, 1047.0, 1319.0], 0.12, 110.0, Square));
        // clapping
        l.extend((0..22).map(|i| (5700.0 + i as f64 * 52.0, 1500.0 + 600.0 * rnd(i as f64), 900.0, 40.0, 0.07, Hiss)));
        l
    },
    sample: || Said::new("STARTS IN 5 MINUTES", "Team call at 15:00", &["Join", "Snooze"], false),
    paint,
    words: |t, _, g| dim(g, keys(t, &[(0.6, 0.0), (0.85, 1.0), (6.95, 1.0), (7.5, 0.0)]), 0.0, |_, _| {}),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| see(g, cx, t, 0.7, PRESS + 0.2, PRESS)),
    ..USUAL
};

// --------------------------------------------------------------------------------- the stage ---

/// Both halves of the curtain, this far open.
fn curtain(x: &mut Px, open: f64, t: f64, clock: f64) {
    if open >= 1.0 {
        return;
    }
    let (shut, stirs) = (1.0 - open, 0.35 * (1.0 + 3.0 * bump(t, OPEN - 0.2, 5.8)));
    for right in [false, true] {
        for i in 0..82 {
            let n = i as f64;
            let a = if right { 159.0 - n * shut + open * 8.0 } else { n * shut - open * 8.0 };
            let fold = (n * 0.62 + (clock * 1.3 + n * 0.07).sin() * stirs).sin();
            let c = if fold > 0.55 { 0xE0414A } else if fold > 0.0 { 0xBE2A36 } else if fold > -0.55 { 0x981C2A } else { 0x6E1020 };
            let hem = 1.2 * (n * 0.62).sin();
            x.rect(a, 44.0, 1.0 + shut, 141.0 + hem, c);
            x.rect(a, 180.0 + hem, 1.0 + shut, 4.0, if i % 4 < 2 { 0xFFD766 } else { 0xC98E14 });
        }
    }
}
/// The frill along the top.
fn frill(x: &mut Px, y: f64) {
    for i in 0..160 {
        let a = i as f64;
        let h = 9.0 + 5.0 * (a / 160.0 * PI * 5.0).sin().abs() + y;
        x.rect(a, 44.0, 1.0, h, match i % 11 { 0..3 => 0x8A1626, 3..7 => 0xC22C3A, _ => 0xA32030 });
        x.rect(a, 44.0 + h, 1.0, 3.0, if i % 3 > 0 { 0xFFD766 } else { 0xC98E14 });
    }
}
/// The front of the stage with its footlights, `up` of the way there.
fn footlights(x: &mut Px, up: f64) {
    let y = 189.0 - 12.0 * up;
    x.rect(0.0, y, 160.0, 14.0, 0x5A3820);
    for i in (0..160).step_by(20) {
        x.rect(i as f64, y, 1.0, 14.0, 0x3E2414);
        x.rect(i as f64 + 1.0, y, 18.0, 1.0, 0xA5683A);
    }
    for i in (10..160).step_by(28) {
        x.glow(i as f64, y + 4.0, 11, 0xFFE39A, 0.55 * up);
        x.disc(i as f64, y + 11.0, 6.0, 0x8A5A10);
        x.disc(i as f64, y + 11.0, 5.0, 0xF0C04A);
    }
}
/// What's behind the curtain: a screen with the meeting on it, and a place for you.
fn meeting(x: &mut Px, clock: f64) {
    x.bands(160.0, 44.0, 189.0, &[0x1C2050, 0x262B66, 0x343A80, 0x444C9A]);
    for i in 0..26 {
        x.spark(rnd(i as f64) * 160.0, 60.0 + rnd(i as f64 + 30.0) * 70.0, if i % 5 == 0 { 1.0 } else { 0.0 }, 0x8F9AE8);
    }
    x.plate(80.0, 140.0, &[(-46.0, -50.0), (46.0, -50.0), (46.0, 8.0), (-46.0, 8.0)], &tones(0x3B3E49));
    x.rect(37.0, 93.0, 86.0, 52.0, 0x0E1016);
    for (i, c) in [0xE58E2A, 0x4C86EA, 0x34B377].into_iter().enumerate() {
        let n = i as f64;
        let (a, y) = (39.0 + (i % 2) as f64 * 42.0, 95.0 + (i / 2) as f64 * 25.0);
        x.rect(a, y, 40.0, 23.0, dark(c, 0.55));
        x.disc(a + 20.0, y + 9.0, 5.0, 0xF0C8A0);
        x.oval(a + 20.0, y + 23.0, 10.0, 8.0, c);
        for q in [18.0, 22.0] {
            x.rect(a + q, y + 8.0, 1.0, 2.0, 0x15171D);
        }
        x.rect(a + 18.0, y + 11.0, 5.0, if (clock * 9.0 + n).sin() > 0.0 { 2.0 } else { 1.0 }, 0x8A3A2A);
        x.line_by(a + 29.0, y + 20.0, a + 33.0 + 2.0 * (clock * 10.0 + n).sin(), y + 11.0, 0xF0C8A0, 2.0);
    }
    let edge = blend(0x5438D9, 0xFFD766, 0.5 + 0.5 * (clock * 4.0).sin());
    x.rect(81.0, 120.0, 40.0, 23.0, edge);
    x.rect(82.0, 121.0, 38.0, 21.0, 0x23262F);
    x.words("YOU", 101.0, 127.0, 2.0, 0xFFFFFF, None, flat);
    x.rect(74.0, 148.0, 12.0, 16.0, 0x3B3E49);
    x.rect(60.0, 163.0, 40.0, 3.0, 0x565B6C);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let open = keys(t, &[(0.15, 1.0), (0.85, 0.0), (OPEN, 0.0), (5.75, 1.0)]);
    let up = keys(t, &[(0.2, 0.0), (0.7, 1.0), (6.7, 1.0), (7.3, 0.0)]);
    let m = &mut l.m;
    if keys(t, &[(OPEN - 0.1, 0.0), (OPEN, 1.0), (6.75, 1.0), (7.3, 0.0)]) > 0.0 {
        behind(&mut l.b, 1.0, -150.0 * (1.0 - keys(t, &[(6.6, 1.0), (7.3, 0.0)])), |x| meeting(x, cx.c));
        if t < 6.6 {
            m.glow(80.0, 150.0, 46, 0xFFF1B8, 0.4 * keys(t, &[(5.4, 0.0), (5.8, 1.0), (6.3, 1.0), (6.6, 0.0)]));
        }
    }
    if t > 0.1 && t < OPEN + 1.0 {
        curtain(m, open, t, cx.c);
    }
    if up > 0.0 {
        frill(m, -16.0 * (1.0 - up));
        footlights(m, up);
    }
    if t > 5.75 && t < 7.2 {
        // flowers from the front row
        for i in 0..14 {
            let n = i as f64;
            let u = (t - 5.75 - rnd(n) * 0.55) / 0.7;
            if u <= 0.0 || u > 1.35 {
                continue;
            }
            let q = u.min(1.0);
            let (a, y) = (mix(rnd(n + 9.0) * 160.0, 40.0 + rnd(n + 20.0) * 80.0, q), mix(195.0, 172.0, q) - 58.0 * (PI * q).sin());
            l.f.line(a, y, a - 3.0, y + 6.0, 0x23935A);
            l.f.disc(a, y, 2.6, [0xFF5A6A, 0xFFD23F, 0xFF8AC0, 0xF4F5FA][i % 4]);
            l.f.dot(a - 1.0, y - 1.0, 0xFFFFFF);
        }
    }
    cut(m);
    cut(&mut l.f);
}

// ---------------------------------------------------------------------------------- everyone ---

fn clipboard(x: &mut Px, y: f64, t: f64) {
    x.plate(98.0, y, &[(-14.0, -17.0), (14.0, -17.0), (14.0, 15.0), (-14.0, 15.0)], &tones(0x9A5B2C));
    x.rect(86.0, y - 13.0, 24.0, 25.0, SHEET[3]);
    x.rect(93.0, y - 19.0, 10.0, 5.0, 0xC6CBDA);
    for j in (0..5).map(f64::from) {
        x.rect(92.0, y - 10.0 + j * 5.0, 15.0, 1.0, 0x8E93A8);
        if t > 2.0 + j * 0.45 {
            x.line(87.0, y - 10.0 + j * 5.0, 90.0, y - 9.0 + j * 5.0, 0x23935A);
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.25, 0.0), (1.1, 1.0), (6.7, 1.0), (7.7, 0.0)]);
    let knock: f64 = KNOCKS.iter().map(|a| bump(t, a - 0.1, a + 0.1)).sum();
    let x = keys(t, &[(1.9, 266.0), (2.9, 296.0), (3.4, 296.0), (4.4, 256.0), (5.1, 256.0), (5.6, 224.0)]);
    let mut p = cx.go(k, x, keys(t, &[(5.0, 376.0), (5.6, 430.0)]), 0.72, 0.0);
    p.y -= 4.0 * (t * 7.0).sin().abs() * keys(t, &[(1.9, 0.0), (2.1, 1.0), (4.2, 1.0), (4.4, 0.0)]);
    let bow = bump(t, 5.75, 6.45);
    e.y = 12.0 * bow + keys(t, &[(2.0, 0.0), (2.2, 9.0), (2.7, 9.0), (2.9, 0.0), (3.5, 0.0), (3.7, 9.0), (4.1, 9.0), (4.3, 0.0)]);
    e.x = -7.0 * knock + keys(t, &[(2.9, 0.0), (3.05, 11.0), (3.4, 11.0), (3.55, 0.0)]);
    e.open = 1.0 - 0.65 * bow;
    e.blink(t, 3.2);
    e.joyful(t, 5.2, 5.75, 4.0);
    e.joyful(t, 6.35, 7.4, 6.0);
    idle(&mut e, t, cx, WAIT.1, 1.2);
    let mut a = Actor::at(p, e, Whose::Lead);
    let w = keys(t, &[(0.6, 0.0), (0.95, 1.0), (6.35, 1.0), (6.7, 0.0)]);
    if w > 0.0 {
        a.over = Some(Box::new(move |x| thinned(x, w, |x| {
            headset(x, 0x5438D9, r(e.x / SQ), r(e.y / SQ));
            let has = keys(t, &[(1.7, 0.0), (1.9, 1.0), (PRESS + 0.1, 1.0), (PRESS + 0.3, 0.0)]);
            if has > 0.0 {
                clipboard(x, 112.0 + 14.0 * (1.0 - has), t);
            }
            if knock > 0.05 {
                for i in (0..3).map(f64::from) {
                    x.line_by(44.0 - 6.0 * knock, 70.0 + i * 9.0, 38.0 - 8.0 * knock, 66.0 + i * 13.0, 0xFFE39A, 2.0);
                }
            }
        })));
    }
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let (clock, alone) = (cx.c, cx.others() < 2);
    // (the horse walks up and down)
    let horse = 134.0 + 20.0 * ((clock - 1.6) * 1.1).sin() * keys(t, &[(1.6, 0.0), (2.2, 1.0), (5.2, 1.0), (5.8, 0.0)]);
    let steps = move |late: f64| 5.0 * (clock * 8.0 + late).sin() * if t < 5.4 { 1.0 } else { 0.2 };
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        idle(&mut q.e, t, cx, WAIT.1, 0.6 + n * 0.5);
        match i {
            0 => {
                let (k, w) = Part { ways: (1, 2), ..Part::new(0.7, 6.5) }.go(q, cx, i, t, (horse, 462.0, 0.4));
                q.look(k * (1.0 - q.e.joy), horse + 150.0, 440.0);
                let s = steps(0.0);
                back(q, w, move |x| {
                    hide(x, 80.0, 30.0);
                    legs(x, 84.0, s);
                    for i in (0..14).filter(|_| alone) {
                        x.rect(46.0 + rnd(i as f64) * 5.0, 72.0 + i as f64 * 3.0, 4.0, 2.0, if i % 2 > 0 { 0xF5EFDC } else { 0xE3BE8A });
                    }
                });
                dress(q, w, |_| {}, move |x| horses_head(x, 2.0 * (clock * 8.0).sin(), c));
            }
            1 => {
                let (k, w) = Part::new(1.0, 6.2).go(q, cx, i, t, (horse - 76.0, 464.0, 0.38));
                q.look(k * (1.0 - q.e.joy), horse, 440.0);
                q.e.lid = q.e.lid.max(0.3 * k * (1.0 - q.e.joy));
                let s = steps(1.5);
                back(q, w, move |x| {
                    hide(x, 86.0, 34.0);
                    legs(x, 78.0, s);
                    let a = (0.4 * (clock * 9.0).sin()).sin();
                    for i in (0..22).map(f64::from) {
                        x.disc(50.0 - i * 0.5 + a * i * 0.8, 74.0 + i * 1.8, 3.4, c);
                    }
                });
            }
            2 => {
                let (k, w) = Part::new(0.9, 6.55).go(q, cx, i, t, (392.0, 452.0, 0.42));
                q.look(k * (1.0 - q.e.joy), 300.0, 300.0);
                let sings = keys(t, &[(2.0, 0.0), (2.2, 1.0), (4.3, 1.0), (4.5, 0.0)]);
                q.e.open *= 1.0 - 0.55 * sings * (0.5 + 0.5 * (t * 3.1).sin());
                q.e.y -= 5.0 * sings * k;
                back(q, w, mane);
                dress(q, w, |_| {}, move |x| ruff(x, c, t, clock));
            }
            _ => {
                q.e.y -= 3.0 * (t * 8.0 + n).sin().abs() * keys(t, &[(5.6, 0.0), (5.8, 1.0), (6.4, 1.0), (6.6, 0.0)]);
                dress(q, Part::new(0.9, 6.6).stay(t, i), move |x| top_hat(x, c), move |x| bow_tie(x, c));
            }
        }
    }
}
/// Half of the horse's body, `w` squares to each side.
fn hide(x: &mut Px, a: f64, w: f64) {
    x.plate_by(a, 92.0, &[(-w, -24.0), (w, -24.0), (w, 24.0), (-w, 24.0)], &tones(0xC98A4B), 0.2, 0.0);
}
fn legs(x: &mut Px, a: f64, s: f64) {
    for q in [-1.0, 1.0] {
        x.line_by(a + q * 10.0, 112.0, a + q * 10.0 + s * q, 130.0, dark(0xC98A4B, 0.15), 6.0);
        x.rect(a + q * 10.0 + s * q - 4.0, 129.0, 8.0, 5.0, 0x3A2414);
    }
}
fn horses_head(x: &mut Px, b: f64, c: C) {
    let t = tones(0xC98A4B);
    x.plate(122.0, 62.0 + b, &[(-16.0, 24.0), (-10.0, -14.0), (4.0, -20.0), (22.0, -6.0), (24.0, 4.0), (12.0, 6.0), (2.0, 0.0), (-2.0, 26.0)], &t);
    x.rect(127.0, 48.0 + b, 4.0, 4.0, 0x15171D);
    x.dot(128.0, 48.0 + b, 0xFFFFFF);
    x.rect(142.0, 58.0 + b, 2.0, 2.0, 0x5A3820);
    x.plate(114.0, 42.0 + b, &[(-3.0, 4.0), (0.0, -8.0), (5.0, 3.0)], &t);
    for i in (0..9).map(f64::from) {
        x.disc(107.0 - i * 0.6, 46.0 + i * 5.0 + b, 4.0, c);
    }
    x.rect(99.0, 109.0, 14.0, 1.0, 0x8A5A2C);
}
fn mane(x: &mut Px) {
    for (a, b, rad) in [(-24.0, -6.0, 13.0), (24.0, -6.0, 13.0), (-14.0, -24.0, 14.0), (14.0, -24.0, 14.0), (0.0, -34.0, 15.0), (-28.0, 12.0, 10.0), (28.0, 12.0, 10.0)] {
        x.disc(80.0 + a, 80.0 + b, rad, 0xC98E14);
        x.disc(79.0 + a, 79.0 + b, rad - 1.6, 0xFFD766);
    }
    for j in (0..21).map(f64::from) {
        let w = 56.0 * if j < 15.0 { 1.0 } else { 1.0 - 0.09 * (j - 14.0) };
        x.rect(80.0 - w / 2.0, 73.0 + j, w, 1.0, 0x17181D);
    }
}
/// A feather boa, and what it sings.
fn ruff(x: &mut Px, c: C, t: f64, clock: f64) {
    for i in 0..30 {
        let (s, z) = (i as f64 / 29.0 * PI).sin_cos();
        x.disc(80.0 + z * 32.0, 100.0 + s * 13.0 + (clock * 5.0 + i as f64).sin(), 4.4, if i % 2 > 0 { c } else { light(c, 0.35) });
    }
    for i in (0..3).filter(|_| t > 2.0 && t < 4.4) {
        let u = ((t - 2.0) * 0.8 + i as f64 / 3.0) % 1.0;
        let (a, y) = (48.0 - 22.0 * u, 80.0 - 34.0 * u + 4.0 * (u * 9.0).sin());
        x.disc(a, y, 3.0, 0xFFFFFF);
        x.rect(a + 2.0, y - 9.0, 1.0, 9.0, 0xFFFFFF);
        x.rect(a + 2.0, y - 9.0, 4.0, 2.0, 0xFFFFFF);
    }
}
fn top_hat(x: &mut Px, c: C) {
    let t = tones(0x23262F);
    x.plate(80.0, 67.0, &[(-14.0, 0.0), (-15.0, -21.0), (15.0, -21.0), (14.0, 0.0)], &t);
    x.rect(66.0, 60.0, 28.0, 4.0, c);
    x.rect(57.0, 66.0, 46.0, 3.0, t[2]);
    x.rect(57.0, 66.0, 46.0, 1.0, t[4]);
}
fn bow_tie(x: &mut Px, c: C) {
    x.plate(80.0, 103.0, &[(-3.0, 0.0), (-15.0, -6.0), (-15.0, 7.0), (-3.0, 2.0), (3.0, 2.0), (15.0, 7.0), (15.0, -6.0), (3.0, 0.0)], &tones(c));
    x.rect(78.0, 101.0, 5.0, 6.0, light(c, 0.4));
}
