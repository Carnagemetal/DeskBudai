//! Elephants Never Forget: a reminder is due. A very careful elephant tiptoes into a very small china shop, trumpets the message,
//! and backs out again. One cup falls after all, and the trunk comes back to catch it. The others keep the plates up and say hush.

use super::a04::{idle, swing};
use super::a04b::{PART, Part, behind, cut, fade, news, sign};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Sine, Square};

/// The trumpeting; the button; it leaves; the cup falls.
const TOOT: f64 = 1.55;
const PRESS: f64 = 4.9;
const LEAVE: f64 = 5.75;
const FALL: f64 = 6.75;
const WAIT: (f64, f64) = (4.42, 4.8);
/// The elephant's greys, and its far legs'.
const GREY: Tones = [0x3F4763, 0x66708F, 0x8B96B5, 0xA9B4CF, 0xD3DBEE];
const SHADE: Tones = [GREY[0], GREY[0], GREY[1], GREY[1], GREY[2]];
const CHINA: Tones = [0x8E93A8, 0xC9CBDA, 0xF4F5FA, 0xFFFFFF, 0xFFFFFF];

pub const SCENE: Scene = Scene {
    id: "A5B",
    name: "Elephants Never Forget",
    when: When::Reminder,
    len: |_| 9.2,
    wait: Some(WAIT),
    read: 1.85,
    sounds: |_| {
        let toot = TOOT * 1000.0;
        let mut l: Notes = (0..7).map(|i| (560.0 + i as f64 * 140.0, 120.0, 80.0, 70.0, 0.15, Sine)).collect();
        l.extend((0..8).map(|i| (620.0 + i as f64 * 130.0, 2400.0 + 300.0 * rnd(i as f64), 2300.0, 40.0, 0.05, Sine)));
        l.extend([(toot, 320.0, 760.0, 240.0, 0.17, Square), (toot + 240.0, 760.0, 560.0, 620.0, 0.17, Square), (toot + 240.0, 380.0, 280.0, 620.0, 0.1, Square)]);
        l.extend((0..9).map(|i| (1900.0 + i as f64 * 80.0, 2600.0 + 300.0 * rnd(i as f64), 2500.0, 45.0, 0.06, Sine)));
        l.extend(pop(PRESS));
        l.extend([5350.0, 5600.0].map(|a| (a, 300.0, 200.0, 70.0, 0.13, Sine)));
        l.extend((0..6).map(|i| (5800.0 + i as f64 * 130.0, 120.0, 80.0, 70.0, 0.13, Sine)));
        l.extend([(FALL * 1000.0, 1500.0, 500.0, 280.0, 0.1, Sine), (7030.0, 400.0, 900.0, 120.0, 0.15, Sine)]);
        l
    },
    sample: || Said::new("REMINDER", "Post the birthday card", &["Done", "Later"], false),
    paint,
    words: |t, _, g| fade(g, there(t), 0.05, |_, _| {}),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| news(t, cx, g, (TOOT + 0.05, PRESS + 0.2), PRESS)),
    shake: |t| 2.5 * bump(t, TOOT, TOOT + 0.9),
    ..USUAL
};

fn there(t: f64) -> f64 {
    keys(t, &[(0.12, 0.0), (0.6, 1.0), (7.7, 1.0), (8.3, 0.0)])
}
/// How far across the elephant is, in squares, and how much it's walking.
fn across(t: f64) -> f64 {
    keys(t, &[(0.5, 239.0), (1.45, 108.0), (LEAVE, 108.0), (6.55, 245.0)])
}
fn walks(t: f64) -> f64 {
    keys(t, &[(0.5, 0.0), (0.6, 1.0), (1.35, 1.0), (1.5, 0.0), (LEAVE, 0.0), (LEAVE + 0.1, 1.0), (6.5, 1.0), (6.55, 0.0)])
}

// ---- the shop

/// A piece of china standing here: a plate, a cup or a vase. `lean`: how far it's tipped.
fn china(x: &mut Px, px: f64, y: f64, n: usize, lean: f64) {
    let c = [0x4C86EA, 0xD8508A, 0x34A37A, 0xE0922A][n % 4];
    x.with(|x| {
        x.shift(r(px), r(y));
        x.turn(lean);
        match n % 3 {
            0 => {
                x.disc(0.0, -9.0, 9.0, 0x9DA3B5);
                x.disc(0.0, -9.0, 8.0, 0xF4F5FA);
                x.ring(0.0, -9.0, 6.0, c);
                x.disc(0.0, -9.0, 2.0, c);
            }
            1 => {
                x.plate(0.0, 0.0, &[(-6.0, -9.0), (6.0, -9.0), (4.0, -1.0), (-4.0, -1.0)], &CHINA);
                x.rect(-6.0, -6.0, 12.0, 2.0, c);
                x.ring(8.0, -5.0, 2.5, 0xC9CBDA);
                x.rect(-7.0, -1.0, 14.0, 1.0, 0xC9CBDA);
            }
            _ => {
                x.plate(0.0, 0.0, &[(-3.0, -17.0), (3.0, -17.0), (3.0, -12.0), (7.0, -6.0), (4.0, 0.0), (-4.0, 0.0), (-7.0, -6.0), (-3.0, -12.0)], &tones(c));
                x.rect(-6.0, -7.0, 12.0, 1.0, 0xFFFFFF);
            }
        }
    });
}
/// Two shelves of it, that rattle with every step.
fn shop(x: &mut Px, t: f64) {
    x.bands(160.0, 44.0, 189.0, &[0x4A2F4E, 0x523456, 0x5A395E, 0x623E66]);
    for i in 0..16 {
        x.rect(i as f64 * 10.0, 44.0, 1.0, 145.0, 0x6E4872);
    }
    let rattle = (0.05 * walks(t) + 0.1 * swing(t, TOOT + 0.1, 1.6, 20.0).abs()) * (t * 22.0).sin();
    for (y, o) in [(112.0, 0), (142.0, 1)] {
        for i in 0..9 {
            china(x, 10.0 + i as f64 * 18.0, y, i + o * 2 + usize::from(i > 4), rattle * if i % 2 > 0 { 1.0 } else { -1.0 } * (1.0 + rnd((i + o * 9) as f64)));
        }
        x.rect(0.0, y, 160.0, 3.0, 0xC98A4B);
        x.rect(0.0, y, 160.0, 1.0, 0xF0C08A);
        x.rect(0.0, y + 3.0, 160.0, 2.0, 0x3A2240);
    }
    x.rect(0.0, 178.0, 160.0, 11.0, 0x7A4A34);
    x.rect(0.0, 178.0, 160.0, 1.0, 0xB8784E);
}

// ---- the elephant

type Bend = [(f64, f64); 4];
/// A point on a bend, `u` of the way along.
fn along(b: &Bend, u: f64) -> (f64, f64) {
    let mut l = *b;
    for n in (1..4).rev() {
        for i in 0..n {
            l[i] = (mix(l[i].0, l[i + 1].0, u), mix(l[i].1, l[i + 1].1, u));
        }
    }
    l[0]
}
/// How its trunk is bent: hanging, up to trumpet, or patting the leader.
fn bend(px: f64, t: f64, c: f64) -> Bend {
    let up = keys(t, &[(1.35, 0.0), (TOOT, 1.0), (2.55, 1.0), (2.95, 0.0)]);
    let pat = keys(t, &[(5.05, 0.0), (5.3, 1.0), (5.65, 1.0), (5.85, 0.0)]);
    let to = |a: Bend, b: Bend, k: f64| std::array::from_fn(|i| (mix(a[i].0, b[i].0, k), mix(a[i].1, b[i].1, k)));
    let root = (-52.0, 132.0);
    let hangs = [root, (-62.0, 148.0), (-54.0, 166.0), (-65.0, 172.0 + (c * 2.0).sin() * 2.0)];
    let toots = [root, (-72.0, 136.0), (-74.0, 112.0), (-58.0, 96.0)];
    let pats = [root, (-66.0, 122.0), (-76.0, 112.0), (-78.0, 136.0 + 5.0 * (t * 11.0).sin().abs())];
    to(to(hangs, toots, up), pats, pat).map(|p| (p.0 + px, p.1))
}
/// The trunk, with a red bow on it.
fn trunk(x: &mut Px, b: &Bend) {
    for pass in 0..3 {
        for i in 0..=46 {
            let u = i as f64 / 46.0;
            let ((px, y), rad, fold) = (along(b, u), mix(8.0, 4.0, u), i % 5 == 0);
            match pass {
                0 => x.disc(px, y, rad + 1.0, GREY[0]),
                1 => x.disc(px, y, rad, if fold { GREY[1] } else { GREY[2] }),
                _ => x.disc(px - rad * 0.3, y - rad * 0.35, rad * 0.45, if fold { GREY[2] } else { GREY[3] }),
            }
        }
    }
    let (px, y) = along(b, 0.72);
    x.ring_by(px, y, (5.0, 5.0), 0xD8303A, 2.0);
    for s in [-1.0, 1.0] {
        x.oval(px + s * 5.0, y - 5.0, 3.4, 2.4, 0xD8303A);
        x.oval(px + s * 5.0, y - 5.0, 1.4, 1.4, 0x7A1420);
    }
}
fn elephant(x: &mut Px, px: f64, t: f64, c: f64) {
    let (s, pace) = (walks(t), t * 11.0);
    let bob = 1.6 * pace.sin().abs() * s + 0.8 * (t * 2.2).sin();
    let leg = |x: &mut Px, at: f64, late: f64, t: &Tones| {
        let up = 7.0 * (pace + late).sin().max(0.0) * s;
        x.plate(px + at, 188.0 - up, &[(-8.0, -34.0), (8.0, -34.0), (7.0, -4.0), (9.0, 0.0), (-9.0, 0.0), (-7.0, -4.0)], t);
        for q in [-5.0, 0.0, 5.0] {
            x.rect(px + at + q - 1.0, 186.0 - up, 3.0, 2.0, 0xE8E0D0);
        }
    };
    leg(x, -18.0, 2.0, &SHADE);
    leg(x, 28.0, 4.6, &SHADE);
    // ---- its tail, its body
    let a = (0.5 * (c * 3.0).sin()).sin();
    for i in 0..20 {
        let n = i as f64;
        x.disc(px + 40.0 + n * 0.55 + a * n * 0.5, 130.0 + n * 1.25, 1.6, GREY[1]);
    }
    x.disc(px + 51.0 + a * 10.0, 156.0, 3.4, 0x2E3448);
    for (k, c, dx, dy) in [(1.0, GREY[0], 0.0, 0.0), (0.965, GREY[1], 0.0, 0.0), (0.93, GREY[2], -1.0, -1.5), (0.72, GREY[3], -5.0, -7.0)] {
        x.oval(px + 4.0 + dx, 138.0 - bob + dy, 42.0 * k, 30.0 * k, c);
    }
    leg(x, -26.0, 0.0, &GREY);
    leg(x, 20.0, 2.6, &GREY);
    head(x, px - 44.0, 126.0 - bob, t, c);
}
fn head(x: &mut Px, px: f64, y: f64, t: f64, c: f64) {
    for (rad, c, d) in [(21.0, GREY[0], 0.0), (20.0, GREY[2], 0.0), (14.0, GREY[3], -3.0)] {
        x.disc(px + d, y + d, rad, c);
    }
    let flap = 1.0 + 0.16 * (c * 2.6).sin() + 0.5 * bump(t, TOOT - 0.1, TOOT + 1.1);
    for (rad, c, d) in [(19.0, GREY[0], 0.0), (18.0, GREY[1], 0.0), (17.0, GREY[2], -1.0), (11.0, 0xC99AB4, 1.0)] {
        x.oval(px + 18.0 * flap + d, y + 1.0 + d, rad * flap.min(1.12), rad * 1.1, c);
    }
    x.plate(px - 9.0, y + 15.0, &[(-3.0, -4.0), (4.0, -4.0), (1.0, 8.0), (-7.0, 12.0), (-10.0, 10.0), (-4.0, 6.0)], &[0xA89878, 0xD9CDB0, 0xF5EFDC, 0xFFFFFF, 0xFFFFFF]);
    let shut = keys(t, &[(TOOT - 0.05, 0.0), (TOOT + 0.05, 1.0), (2.4, 1.0), (2.6, 0.0)]);
    if shut > 0.5 || (c * 1.7).sin() > 0.985 {
        x.rect(px - 11.0, y - 4.0, 6.0, 2.0, 0x15171D);
    } else {
        x.disc(px - 8.0, y - 4.0, 2.6, 0x15171D);
        x.dot(px - 9.0, y - 6.0, 0xFFFFFF);
    }
    for q in [0.0, 3.0, 6.0] {
        x.line(px - 11.0 + q, y - 8.0, px - 13.0 + q, y - 11.0, 0x15171D);
    }
}
/// The last cup: it wobbles, it falls, and the trunk is there after all.
fn last_cup(x: &mut Px, t: f64) {
    const CUP: (f64, f64) = (136.0, 142.0);
    let u = (t - FALL) / 0.3;
    if u <= 0.0 {
        if t > 5.9 {
            china(x, CUP.0, CUP.1, 1, 0.3 * (t * 13.0).sin() * keys(t, &[(5.9, 0.0), (6.7, 1.0)]));
        }
        return;
    }
    let y = if u < 1.0 { mix(CUP.1, 172.0, u * u) } else { 172.0 - 10.0 * keys(t, &[(7.05, 0.0), (7.3, 1.0)]) };
    let off = 60.0 * keys(t, &[(7.4, 0.0), (7.75, 1.0)]);
    let c = keys(t, &[(6.7, 0.0), (7.02, 1.0), (7.35, 1.0), (7.75, 0.0)]);
    if c > 0.0 {
        let from = if t < 7.2 { 60.0 * (1.0 - c) } else { 0.0 };
        trunk(x, &[(176.0, 150.0), (164.0, 186.0), (150.0, 190.0), (137.0, y + 5.0)].map(|p| (p.0 + off + from, p.1)));
    }
    china(x, CUP.0 + off, y, 1, if u < 1.0 { u * 2.0 } else { 0.0 });
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = there(t);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k, |x| shop(x, t));
    let (x, px) = (&mut l.m, across(t));
    if px < 230.0 {
        elephant(x, px, t, cx.c);
        let b = bend(px, t, cx.c);
        trunk(x, &b);
        let end = along(&b, 1.0);
        for i in (0..3).filter(|_| t > TOOT && t < 2.6) {
            let u = ((t - TOOT) * 1.7 + i as f64 / 3.0) % 1.0;
            for q in -4..=4 {
                let (s, c) = (-1.0 + q as f64 * 0.13).sin_cos();
                x.rect(end.0 + c * (6.0 + 20.0 * u), end.1 + s * (6.0 + 20.0 * u), 2.0, 2.0, if u < 0.6 { 0xFFE39A } else { 0xC99A3A });
            }
        }
    }
    last_cup(x, t);
    cut(x);
}

// ---- the leader

/// White gloves that wave the elephant in and out.
fn gloves(x: &mut Px, s: f64) {
    for q in [-1.0, 1.0] {
        let (px, y) = (80.0 + q * 37.0 - s, 96.0);
        x.plate(px, y, &[(-7.0, -4.0), (7.0, -4.0), (7.0, 9.0), (-7.0, 9.0)], &CHINA);
        for i in 0..3 {
            x.rect(px - 6.0 + i as f64 * 5.0, y - 12.0, 3.0, 9.0, 0xF4F5FA);
        }
        x.rect(px - 7.0, y + 8.0, 14.0, 3.0, PURPLE);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.2, 0.0), (1.0, 1.0), (7.45, 1.0), (8.5, 0.0)]);
    let blown = bump(t, TOOT, 2.6);
    let pats: f64 = [5.3, 5.58].iter().map(|a| bump(t, a - 0.05, a + 0.2)).sum();
    let mut p = cx.go(k, 53.0 + keys(t, &[(6.6, 0.0), (6.95, 120.0)]), 452.0, 0.6, 0.0);
    p.x -= 8.0 * blown;
    p.y += 11.0 * pats;
    let up = keys(t, &[(2.8, 0.0), (3.0, 1.0), (4.2, 1.0), (4.4, 0.0)]);
    e.open = (1.0 - 0.45 * blown) * (1.0 - 0.5 * pats);
    e.x = 11.0 * keys(t, &[(0.6, 0.0), (0.8, 1.0), (1.4, 1.0), (1.55, 0.0)]) + 9.0 * up + 14.0 * keys(t, &[(6.0, 0.0), (6.2, 1.0), (7.3, 1.0), (7.5, 0.0)]);
    e.y = -5.0 * up;
    e.size = 1.0 + 0.15 * keys(t, &[(FALL, 0.0), (FALL + 0.1, 1.0), (7.05, 1.0), (7.2, 0.0)]);
    e.blink(t, 3.5);
    e.joyful(t, 5.25, 6.1, 0.0);
    e.joyful(t, 7.2, 8.4, 5.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(p, e, Whose::Lead);
    let w = keys(t, &[(0.7, 0.0), (0.9, 1.0), (1.45, 1.0), (1.6, 0.0)]) + keys(t, &[(LEAVE, 0.0), (LEAVE + 0.15, 1.0), (6.45, 1.0), (6.6, 0.0)]);
    a.held(w, move |x| gloves(x, (t * 9.0).sin() * 4.8 * if t < 3.0 { 1.0 } else { -1.0 }));
    a
}

// ---- the others

fn flowers(x: &mut Px, c: C) {
    for i in 0..7 {
        let n = i as f64;
        let (px, y) = (62.0 + n * 6.0, 64.0 - 6.0 * (n / 6.0 * PI).sin());
        for a in 0..5 {
            let (s, z) = (a as f64 * 1.26).sin_cos();
            x.disc(px + z * 3.0, y + s * 3.0, 2.0, if i % 2 > 0 { c } else { 0xF4F5FA });
        }
        x.disc(px, y, 1.6, 0xFFD23F);
    }
}
fn headband(x: &mut Px, c: C) {
    x.rect(53.0, 60.0, 54.0, 6.0, c);
    x.rect(53.0, 60.0, 54.0, 1.0, light(c, 0.5));
    x.plate(108.0, 64.0, &[(-2.0, -3.0), (10.0, -8.0), (8.0, 0.0), (11.0, 7.0), (-2.0, 3.0)], &tones(c));
}
/// Two gloves that push the elephant from behind, and what that costs.
fn push(x: &mut Px, t: f64, clock: f64, c: C) {
    let p = 5.0 * (t * 4.0).sin().max(0.0);
    for (y, d) in [(70.0, 6.0), (102.0, -4.0)] {
        x.disc(43.0 - p, y, 6.0, 0xC9CBDA);
        x.disc(43.0 - p, y, 5.0, 0xFFFFFF);
        x.line_by(48.0 - p, y, 58.0, y + d, c, 3.0);
    }
    if (clock * 4.0).sin() > 0.0 {
        x.rect(112.0, 66.0 + 20.0 * ((clock * 2.0) % 1.0), 2.0, 4.0, 0x8FC0F2);
    }
}
/// A stack of cups on its head, on a tray.
fn stack(x: &mut Px, t: f64, c: C) {
    let w = (t * 3.0).sin() * 0.12 + 0.2 * swing(t, TOOT + 0.1, 2.0, 12.0);
    for i in (0..4).rev() {
        let n = i as f64;
        china(x, 80.0 + w.sin() * n * 16.0, 62.0 - n * 9.0, 1, w * n * 0.6);
    }
    x.rect(60.0, 61.0, 40.0, 3.0, c);
    x.rect(60.0, 61.0, 40.0, 1.0, 0xFFFFFF);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let part = match i {
            // (this one rides on it)
            0 => Part { a: 1.3, out: 0.8, b: 5.55, at: Some(((across(t) + 12.0).min(130.0) * CP, 278.0 - 2.24 * (t * 2.2).sin(), 0.34)), look: Some((150.0, 300.0)), ..PART },
            1 => Part { a: 0.75, b: 5.6, at: Some((412.0 - 6.0 * (t * 4.0).sin().max(0.0), 438.0, 0.38)), look: Some((330.0, 400.0)), ..PART },
            2 => Part { a: 1.25, b: 5.7, at: Some((226.0, 470.0 + 2.0 * (t * 6.0).sin(), 0.38)), way: (1, 2), look: Some((130.0, 430.0)), ..PART },
            _ => Part { a: 1.0, b: 7.3, ..PART },
        };
        let (k, on) = part.join(q, t, cx, i);
        let w = k * (1.0 - q.e.joy);
        match i {
            0 => q.e.y -= k * 5.0 * bump(t, TOOT, TOOT + 0.9),
            1 => {
                q.e.lid = q.e.lid.max(0.36 * w);
                q.e.x -= 11.0 * w;
                q.e.roll = -0.08 * w;
            }
            2 => q.e.x += w * 8.0 * (t * 3.0).sin(),
            _ => q.e.open *= 1.0 - 0.7 * bump(t, TOOT + 0.05 * n, TOOT + 0.9),
        }
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        match i {
            0 => q.hat(on, move |x| flowers(x, c)),
            1 => {
                q.hat(on, move |x| headband(x, c));
                q.held(on, move |x| push(x, t, clock, c));
            }
            2 => q.held(on, move |x| stack(x, t, c)),
            _ => q.held(on, move |x| sign(x, 80.0, 99.0, if t > 7.0 { "PHEW" } else { "SHH!" }, c)),
        }
    }
}
