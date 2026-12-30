//! Breaking News: the chat is cut short. A news desk slams in with papers everywhere, and the words run along the text box too.
//! The leader reads them out in a wig that won't sit still; the others have the camera, the powder and the microphone.

use super::a02::{swing, toss};
use super::a04::{idle, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;

const HIT: f64 = 0.28;
const PRESS: f64 = 4.5;
/// The desk and the card slide off.
const OUT: f64 = 4.95;
const WAIT: (f64, f64) = (4.42, 4.48);

pub const SCENE: Scene = Scene {
    id: "A2B",
    name: "Breaking News",
    when: When::Urgent,
    len: |_| 7.0,
    wait: Some(WAIT),
    read: 0.26,
    tidy: false,
    sounds: |_| {
        let mut l = whoosh(0.05, true, 200.0);
        l.extend(thud(HIT));
        l.extend((0..3).map(|i| (300.0 + i as f64 * 130.0, 740.0, 740.0, 90.0, 0.17, Square)));
        l.push((700.0, 988.0, 988.0, 360.0, 0.17, Square));
        l.extend((0..9).map(|i| (1300.0 + i as f64 * 330.0, 1900.0 - (i % 3) as f64 * 300.0, 900.0, 26.0, 0.07, Hiss)));
        l.extend(pop(PRESS));
        l.push((OUT * 1000.0, 260.0, 120.0, 700.0, 0.12, Hiss));
        l.extend(tune(5.2, &[784.0, 988.0, 1319.0], 0.1, 100.0, Square));
        l
    },
    sample: || Said::new("URGENT \u{b7} SAM", "Come to the front gate", &["On My Way", "Dismiss"], true),
    paint,
    words: |t, _, g| dim(g, on(t), 0.1, |g, i| g.shift(0.0, 6.0 * swing(t, HIT, 6.0, 34.0) * if i % 2 > 0 { 1.0 } else { -1.0 })),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let x = 470.0 * ease((t - OUT) / 0.75);
        if x < 465.0 {
            let k = keys(t, &[(0.04, 0.0), (0.26, 1.0)]);
            g.notice(14.0 + x - 14.0 * bump(t, OUT - 0.25, OUT + 0.1), 134.0, 420.0, k, cx.press(t, PRESS, PRESS + 0.28));
        }
    }),
    shake: |t| 6.0 * swing(t, HIT, 8.0, 40.0).abs(),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.08, 0.0), (0.4, 1.0), (5.3, 1.0), (5.9, 0.0)])
}

// ------------------------------------------------------------------------------- the studio ---

fn globe(x: &mut Px, clock: f64) {
    let rad = 38.0f64;
    x.disc(80.0, 120.0, rad + 2.0, 0x2F66D8);
    x.disc(80.0, 120.0, rad, 0x0E3FA8);
    for j in -38..=38 {
        for i in -38..=38 {
            let (a, b) = (i as f64, j as f64);
            if a.hypot(b) > rad - 1.0 {
                continue;
            }
            let up = (b / rad).asin();
            let round = (a / (rad * rad - b * b).sqrt()).clamp(-1.0, 1.0).asin() + clock * 0.7;
            let land = (round * 2.1 + 1.0).sin() + (round * 3.7 + up * 3.0).sin() * 0.7 + (up * 4.0 + round).cos() * 0.6;
            if land > 0.75 {
                x.dot(80.0 + a, 120.0 + b, if i + j > 18 { 0x2E8B6A } else { 0x4FD19A });
            } else if i + j > 26 {
                x.dot(80.0 + a, 120.0 + b, 0x0A2F86);
            }
        }
    }
}
/// A screen with a town at night.
fn town(x: &mut Px, left: f64, seed: f64) {
    x.rect(left, 96.0, 32.0, 40.0, 0x050B1E);
    x.rect(left + 1.0, 97.0, 30.0, 38.0, 0x13336F);
    for i in (0..6).map(f64::from) {
        let h = 8.0 + rnd(i + seed) * 20.0;
        x.rect(left + 2.0 + i * 5.0, 135.0 - h, 4.0, h, 0x2A5CB8);
        for q in (0..).map(|q| q as f64 * 4.0).take_while(|q| *q < h - 4.0).filter(|q| rnd(i * 7.0 + q) > 0.4) {
            x.rect(left + 3.0 + i * 5.0, 137.0 - h + q, 1.0, 2.0, 0xFFE39A);
        }
    }
}
fn studio(x: &mut Px, clock: f64) {
    x.bands(160.0, 44.0, 189.0, &[0x071436, 0x0A1C4A, 0x0D2560, 0x103078, 0x0D2560]);
    for j in (48..189).step_by(12) {
        x.rect(0.0, j as f64, 160.0, 1.0, 0x163A86);
    }
    for i in (0..160).step_by(20) {
        x.rect(i as f64, 44.0, 1.0, 145.0, 0x12327A);
    }
    globe(x, clock);
    town(x, 6.0, 0.0);
    town(x, 122.0, 9.0);
}
/// The desk with its mug, its middle and its foot here.
fn desk(x: &mut Px, a: f64, y: f64) {
    x.plate_by(a, y, &[(-62.0, -32.0), (62.0, -32.0), (56.0, -5.0), (-56.0, -5.0)], &tones(0x2A3A78), 0.2, 0.0);
    x.rect(a - 66.0, y - 36.0, 132.0, 5.0, 0xC6CBDA);
    x.rect(a - 66.0, y - 36.0, 132.0, 1.0, 0xFFFFFF);
    x.rect(a - 66.0, y - 32.0, 132.0, 1.0, 0x565B6C);
    x.rect(a - 34.0, y - 26.0, 68.0, 16.0, 0xD8303A);
    x.rect(a - 34.0, y - 26.0, 68.0, 1.0, 0xFF8A8A);
    x.words("NEWS", a, y - 23.0, 2.0, 0xFFFFFF, Some(0x8A1420), flat);
    for q in [-48.0, 48.0] {
        x.disc(a + q, y - 3.0, 3.0, 0x15171D);
        x.disc(a + q, y - 3.0, 1.4, 0x8E93A8);
    }
    x.rect(a + 40.0, y - 43.0, 8.0, 8.0, 0xF5F3EA);
    x.rect(a + 48.0, y - 41.0, 2.0, 4.0, 0xF5F3EA);
}
/// The words run along where the text box is, over and over.
fn ticker(x: &mut Px, y: f64, words: &str, clock: f64) {
    x.rect(0.0, y, 160.0, 26.0, 0xB51F2E);
    x.rect(0.0, y, 160.0, 2.0, 0xFFD766);
    x.rect(0.0, y + 20.0, 160.0, 6.0, 0x7A1420);
    let s = format!("BREAKING: {}  -  ", words.split_whitespace().collect::<Vec<_>>().join(" "));
    let wide = s.chars().count() as f64 * 8.0;
    let mut left = 20.0 - (clock * 46.0).rem_euclid(wide);
    while left < 160.0 {
        x.words(&s, left + wide / 2.0, y + 6.0, 2.0, 0xFFFFFF, None, flat);
        left += wide;
    }
    x.rect(0.0, y + 3.0, 26.0, 16.0, 0xFFD766);
    x.words("LIVE", 13.0, y + 8.0, 1.0, 0x7A1420, None, flat);
}
/// A sheet of paper in the air. `red`: it has a red headline.
fn sheet(x: &mut Px, a: f64, y: f64, turn: f64, red: bool) {
    let mut l = Px::new(24, 24);
    l.plate(12.0, 12.0, &[(-7.0, -9.0), (7.0, -9.0), (7.0, 9.0), (-7.0, 9.0)], &SHEET);
    for j in 0..5 {
        l.rect(7.0, 6.0 + j as f64 * 3.0, if j % 3 == 2 { 6.0 } else { 10.0 }, 1.0, 0x9DA3B5);
    }
    if red {
        l.rect(7.0, 6.0, 10.0, 2.0, 0xD8303A);
    }
    spin(x, &l, a, y, turn);
}

fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = on(t);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k, 0.0, |x| studio(x, cx.c));
    let dx = 190.0 * ease((t - OUT) / 0.75);
    if dx < 180.0 {
        desk(&mut l.m, 80.0 + dx, 189.0 + (1.0 - keys(t, &[(0.1, 0.0), (0.3, 1.0)])) * 46.0 - 3.0 * swing(t, 0.3, 9.0, 30.0));
    }
    let runs = keys(t, &[(0.12, 0.0), (0.34, 1.0), (5.3, 1.0), (5.75, 0.0)]);
    if runs > 0.0 {
        ticker(&mut l.m, 215.0 - 24.0 * runs, &cx.said.text, cx.c);
    }
    for i in 0..20 {
        let n = i as f64;
        let u = t - 0.28 - rnd(n) * 0.12 - if i > 13 { 1.5 } else { 0.0 };
        if !(0.0..=3.0).contains(&u) {
            continue;
        }
        let x = 80.0 + (rnd(n + 20.0) - 0.5) * 160.0 * (u * 1.7).min(1.0) + 6.0 * (u * 4.0 + n).sin() + if t > OUT { dx } else { 0.0 };
        let falls = if u > 1.6 { (u - 1.6).powi(2) * 50.0 } else { 0.0 };
        let y = 158.0 - 68.0 * (rnd(n + 40.0) * 0.4 + 0.6) * (PI * (u * 0.62).min(1.0)).sin() + falls;
        if y < 200.0 {
            let turn = rnd(n + 60.0) * 6.0 + u * 2.0 * if i % 2 > 0 { 1.0 } else { -1.0 };
            sheet(if i % 3 > 0 { &mut l.m } else { &mut l.f }, x, y.max(92.0), turn, i % 4 == 0);
        }
    }
    for x in [&mut l.m, &mut l.f] {
        x.clear(0.0, 0.0, 160.0, 44.0);
    }
}

// --------------------------------------------------------------------------------- the crew ---

/// A newsreader's hair, all in one piece.
fn wig(x: &mut Px) {
    let t = tones(0x6A3E1E);
    x.plate(80.0, 68.0, &[(-25.0, 8.0), (-26.0, -6.0), (-19.0, -17.0), (-6.0, -22.0), (12.0, -21.0), (24.0, -13.0), (27.0, 2.0), (25.0, 8.0), (21.0, 0.0), (14.0, -7.0), (0.0, -4.0), (-12.0, -9.0), (-20.0, 0.0)], &t);
    for i in (0..5).map(f64::from) {
        x.line(72.0 - i * 4.0, 48.0 + i * 1.5, 60.0 - i * 1.5, 58.0 + i * 3.0, t[3]);
    }
    x.line(76.0, 49.0, 84.0, 62.0, t[0]);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.1, 0.0), (0.8, 1.0), (5.75, 1.0), (6.6, 0.0)]);
    let mut p = cx.go(k, 224.0, 388.0, 0.82, 0.0);
    // (it knocks its papers straight on the desk)
    let knocks = keys(t, &[(1.5, 0.0), (1.7, 1.0), (3.0, 1.0), (3.2, 0.0)]);
    e.x = keys(t, &[(1.1, 0.0), (1.25, -9.0), (1.5, -9.0), (1.7, 0.0), (3.2, 0.0), (3.45, 10.0), (3.9, 10.0), (4.15, 0.0)]);
    p.y -= 3.0 * (t * 9.0).sin().abs() * knocks;
    e.open = 1.0 - 0.6 * bump(t, 0.95, 1.3);
    e.blink(t, 2.4);
    e.lid = 0.18 * keys(t, &[(1.7, 0.0), (1.9, 1.0), (3.2, 1.0), (3.4, 0.0)]);
    e.joyful(t, 4.95, 6.2, 8.0);
    idle(&mut e, t, cx, WAIT.1, 1.2);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        let (on, off) = (keys(t, &[(0.75, 0.0), (1.0, 1.0)]), cl((t - 5.4) / 0.6));
        if on > 0.0 && off < 1.0 {
            let mut hair = Px::new(160, 160);
            wig(&mut hair);
            hair.thin(on);
            let slides = 3.0 * swing(t, 1.0, 3.0, 14.0) - 4.0 * bump(t, 3.3, 4.2);
            x.with(|x| {
                x.shift(80.0, 56.0);
                x.turn(0.05 * swing(t, 1.0, 3.0, 14.0) - 0.16 * keys(t, &[(3.2, 0.0), (3.4, 1.0), (4.0, 1.0), (4.2, 0.0)]));
                x.shift(-80.0, -56.0 - 30.0 * (1.0 - on));
                if off > 0.0 {
                    toss(x, &hair, 56.0, off, e.x / SQ);
                } else {
                    x.show(&hair, e.x / SQ + slides, e.y / SQ);
                }
            });
        }
        if knocks > 0.0 {
            thinned(x, knocks, |x| {
                let b = 6.0 * (t * 9.0).sin().abs();
                x.plate(80.0, 112.0 - b, &[(-19.0, -11.0), (19.0, -11.0), (19.0, 9.0), (-19.0, 9.0)], &SHEET);
                for j in 0..5 {
                    x.rect(65.0, 105.0 - b + j as f64 * 3.0, if j == 4 { 18.0 } else { 30.0 }, 1.0, 0x9DA3B5);
                }
            });
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        idle(&mut q.e, t, cx, WAIT.1, 0.6 + i as f64 * 0.5);
        match i {
            0 => {
                let (k, w) = Part::new(0.5, 5.1).go(q, cx, i, t, (58.0, 466.0, 0.42));
                q.look(k * (1.0 - q.e.joy), 224.0, 380.0);
                dress(q, w, move |x| headset(x, c, 0.0, 0.0), move |x| camera(x, c, t < PRESS, clock));
            }
            1 => {
                let dabs = (clock * 6.0).sin().max(0.0);
                let (k, w) = Part::new(0.95, 5.0).go(q, cx, i, t, (342.0 - 5.0 * (t * 6.0).sin().max(0.0), 350.0, 0.4));
                q.look(k * (1.0 - q.e.joy), 224.0, 380.0);
                dress(q, w, move |x| beret(x, c), move |x| powder(x, dabs, clock));
            }
            2 => {
                let (k, w) = Part::new(0.6, 5.2).go(q, cx, i, t, (394.0, 478.0, 0.42));
                q.look(k * (1.0 - q.e.joy), 224.0, 300.0);
                dress(q, w, move |x| headset(x, c, 0.0, 0.0), move |x| microphone(x, 5.0 * (clock * 2.4).sin()));
            }
            _ => {
                let w = Part::new(0.8, 5.6).stay(t, i);
                let says = if t > PRESS { "BYE!" } else if i % 2 > 0 { "SMILE" } else { "LOOK!" };
                dress(q, w, move |x| headset(x, c, 0.0, 0.0), move |x| sign(x, 80.0, 97.0 + 2.0 * (clock * 4.0 + i as f64).sin(), says, c, 2.0));
            }
        }
    }
}
/// A film camera on its legs, looking right.
fn camera(x: &mut Px, c: C, films: bool, clock: f64) {
    x.line_by(118.0, 112.0, 104.0, 146.0, 0x565B6C, 3.0);
    x.line_by(118.0, 112.0, 132.0, 146.0, 0x565B6C, 3.0);
    x.plate(118.0, 100.0, &[(-16.0, -12.0), (14.0, -12.0), (14.0, 11.0), (-16.0, 11.0)], &tones(0x3B3E49));
    x.rect(132.0, 93.0, 10.0, 14.0, 0x15171D);
    x.rect(140.0, 91.0, 4.0, 18.0, 0x8E93A8);
    x.rect(141.0, 95.0, 2.0, 8.0, 0x8FC0F2);
    for q in [-7.0, 7.0] {
        x.disc(118.0 + q, 82.0, 7.0, 0x23262F);
        x.disc(118.0 + q, 82.0, 3.0, c);
    }
    if films {
        x.disc(107.0, 93.0, 2.4, if (clock * 5.0).sin() > -0.3 { 0xFF4636 } else { 0x7A1420 });
    }
}
fn beret(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 66.0, &[(-20.0, 2.0), (-22.0, -8.0), (-8.0, -17.0), (14.0, -14.0), (24.0, -4.0), (18.0, 2.0)], &t);
    x.rect(82.0, 46.0, 3.0, 5.0, t[0]);
}
/// A powder puff on a stick, `p` of the way to the leader's cheek.
fn powder(x: &mut Px, p: f64, clock: f64) {
    let a = 36.0 - 10.0 * p;
    x.line_by(62.0, 108.0, a + 8.0, 98.0, 0xC98A4B, 3.0);
    x.disc(a, 94.0, 11.0, 0xD98AA0);
    x.disc(a - 1.0, 93.0, 9.0, 0xFFC4D4);
    for i in 0..7 {
        let u = (clock * 1.9 + i as f64 / 7.0) % 1.0;
        x.disc(a - 8.0 - 16.0 * u, 92.0 + (rnd(i as f64) - 0.5) * 32.0 * u, 4.0 * (1.0 - u), if i % 2 > 0 { 0xFFE6EE } else { 0xF5C6A0 });
    }
}
/// A furry microphone on a long pole.
fn microphone(x: &mut Px, y: f64) {
    x.line_by(112.0, 112.0, 26.0, 22.0 + y, 0x15171D, 4.0);
    x.line_by(112.0, 111.0, 26.0, 21.0 + y, 0x8E93A8, 2.0);
    let mut l = Px::new(40, 24);
    for i in 0..120 {
        let n = i as f64;
        l.rect(3.0 + rnd(n) * 33.0, 3.0 + rnd(n + 130.0) * 17.0, 2.0, 2.0, if i % 3 > 0 { 0x565B6C } else { 0x8E93A8 });
    }
    l.oval(20.0, 12.0, 15.0, 7.0, 0x6B7080);
    for n in (0..40).map(f64::from) {
        l.rect(6.0 + rnd(n + 300.0) * 27.0, 6.0 + rnd(n + 340.0) * 12.0, 1.0, 2.0, 0xA9B1C4);
    }
    spin(x, &l, 20.0, 20.0 + y, -0.8);
}

// ------------------------------------------------- what several of the announcements share ---

/// White paper.
pub(super) const SHEET: Tones = [0x8E93A8, 0xC9CBDA, 0xEDEBE2, 0xF7F5EE, 0xFFFFFF];

/// The messages as far down as `lo` when `k` is 1, each moved by `f` first.
pub(super) fn dim(g: &mut G, k: f64, lo: f64, f: impl Fn(&mut G, usize)) {
    let a = mix(1.0, lo, k);
    for i in (0..4).filter(|_| a >= 0.01) {
        g.with(|g| {
            g.alpha(a);
            f(g, i);
            g.msg(i);
        });
    }
}
/// A background where the messages are, this solid and `dy` lower.
pub(super) fn behind(x: &mut Px, k: f64, dy: f64, f: impl FnOnce(&mut Px)) {
    let mut l = Px::new(SW, SH);
    f(&mut l);
    x.with(|x| {
        x.only(0.0, 44.0, 160.0, 145.0);
        x.alpha(k);
        x.show(&l, 0.0, dy);
    });
}
/// Nothing over the header or the field.
pub(super) fn cut(x: &mut Px) {
    x.clear(0.0, 0.0, 160.0, 44.0);
    x.clear(0.0, 189.0, 160.0, 26.0);
}
/// Another picture with its middle here, turned.
pub(super) fn spin(x: &mut Px, l: &Px, a: f64, y: f64, turn: f64) {
    x.with(|x| {
        x.shift(r(a), r(y));
        x.turn(turn);
        x.show(l, -l.w as f64 / 2.0, -l.h as f64 / 2.0);
    });
}
/// A piece of card with a word on it, `p` squares to each of its letters'.
pub(super) fn sign(x: &mut Px, a: f64, y: f64, s: &str, c: C, p: f64) {
    let w = (s.chars().count() as f64 * 4.0 - 1.0) * p + 6.0;
    x.rect(a - w / 2.0, y, w, p * 5.0 + 6.0, 0x5F6474);
    x.rect(a - w / 2.0, y - 1.0, w, p * 5.0 + 6.0, 0xF5F3EA);
    x.words(s, a, y + 2.0, p, c, None, flat);
}
/// Headphones with a little microphone, moved by this much.
pub(super) fn headset(x: &mut Px, c: C, dx: f64, dy: f64) {
    let mut a = PI;
    while a <= TAU {
        x.rect(80.0 + a.cos() * 29.0 - 1.0 + dx, 80.0 + a.sin() * 24.0 - 1.0 + dy, 3.0, 3.0, 0x3B3E49);
        a += 0.03;
    }
    for q in [-29.0, 29.0] {
        x.oval(80.0 + q + dx, 82.0 + dy, 6.0, 9.0, 0x15171D);
        x.oval(80.0 + q + dx, 82.0 + dy, 5.0, 8.0, c);
        x.oval(79.0 + q + dx, 79.0 + dy, 2.0, 3.0, light(c, 0.5));
    }
    x.line_by(54.0 + dx, 90.0 + dy, 64.0 + dx, 101.0 + dy, 0x3B3E49, 2.0);
    x.disc(66.0 + dx, 101.0 + dy, 3.0, 0x15171D);
}

/// When one of the others takes part: it sets off at `from` and goes back at `to`.
pub(super) struct Part {
    pub from: f64,
    pub to: f64,
    /// how long it's on its way there
    pub long: f64,
    /// how it gets there and back (see `Actor::near`)
    pub ways: (u8, u8),
}
impl Part {
    pub fn new(from: f64, to: f64) -> Part {
        Part { from, to, long: 0.85, ways: (2, 2) }
    }
    /// It goes to this place in the chat and back. Gives how far it is, and how much of what it wears is there.
    pub fn go(&self, q: &mut Actor, cx: &Cx, i: usize, t: f64, (x, y, s): (f64, f64, f64)) -> (f64, f64) {
        let k = keys(t, &[(self.from, 0.0), (self.from + self.long, 1.0), (self.to, 1.0), (self.to + 0.9, 0.0)]);
        q.near(cx, i, k, x, y, s, 12.0, if t < (self.from + self.to) / 2.0 { self.ways.0 } else { self.ways.1 });
        (k, self.stay(t, 0))
    }
    /// It stays on the shelf, and is dressed a little after the one before it.
    pub fn stay(&self, t: f64, i: usize) -> f64 {
        worn(t, self.from - 0.1, self.to - 0.25, i)
    }
}
/// A hat that comes down onto it, and what it has in front of it, `w` of them there. (Its eyes have to be as they'll be.)
pub(super) fn dress<'a>(q: &mut Actor<'a>, w: f64, hat: impl Fn(&mut Px) + 'a, holds: impl Fn(&mut Px) + 'a) {
    let e = q.e;
    q.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| hat(x));
        if w >= 0.03 {
            thinned(x, w, |x| holds(x));
        }
    }));
}
/// What's behind its eyes.
pub(super) fn back<'a>(q: &mut Actor<'a>, w: f64, f: impl Fn(&mut Px) + 'a) {
    q.under = Some(Box::new(move |x| {
        if w >= 0.03 {
            thinned(x, w, |x| f(x));
        }
    }));
}
/// The announcement's card where most have it, from `a` to `b`; its button goes down at `press`.
pub(super) fn see(g: &mut G, cx: &Cx, t: f64, a: f64, b: f64, press: f64) {
    g.notice(14.0, 134.0, 420.0, keys(t, &[(a, 0.0), (a + 0.3, 1.0), (b, 1.0), (b + 0.3, 0.0)]), cx.press(t, press, press + 0.28));
}
