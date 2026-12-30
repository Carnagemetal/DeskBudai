//! Bug Hunt: a build has failed, because something has been eating the code. It has seen the net, and it isn't worried. Two swings
//! miss; with the third the leader has caught itself, and the bug walks off with a hat and a semicolon.

use super::a04::idle;
use super::a07c::{Trip, awake, dress, scenery, see, trim, watch};
use super::a07d::stamp_by;
use super::a09::{path, slab, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::Al;
use std::rc::Rc;

/// The two swings that miss, and the last one.
const SWING: [f64; 2] = [2.95, 4.1];
const LAST: f64 = 6.1;
const STAY: (f64, f64) = (5.46, 5.49);
const PRESS: f64 = 5.5;
const PLAIN: C = 0xF0F1F6;
const WORD: C = 0xC6A6FF;
const NAME: C = 0x8CC4F2;
const NUMBER: C = 0xFFC98A;
const STRAW: C = 0xD9C08A;
type Line = (f64, f64, &'static [(&'static str, C)]);
/// What there is to eat: how far down, how far in, and the words.
const CODE: [Line; 5] = [
    (262.0, 0.0, &[("fn ", WORD), ("build", NAME), ("() {", PLAIN)]),
    (294.0, 1.0, &[("let ", WORD), ("checks = ", PLAIN), ("all", NUMBER), (";", PLAIN)]),
    (326.0, 1.0, &[("run", NAME), ("(checks)", PLAIN), ("?;", 0xFF9E8C)]),
    (358.0, 1.0, &[("print", NAME), ("(", PLAIN), ("\"all good\"", 0x9BE8B0), (");", PLAIN)]),
    (390.0, 0.0, &[("}", PLAIN)]),
];
/// When and where it takes a bite.
const BITES: [(f64, f64, f64); 9] = [(1.05, 118.0, 262.0), (1.3, 178.0, 266.0), (1.6, 214.0, 290.0), (1.85, 150.0, 296.0), (2.1, 112.0, 322.0), (2.35, 186.0, 328.0), (2.6, 240.0, 356.0), (3.6, 168.0, 352.0), (3.85, 130.0, 360.0)];

pub const SCENE: Scene = Scene {
    id: "A15D",
    name: "Bug Hunt",
    when: When::Failed,
    len: |_| 9.1,
    wait: Some(STAY),
    read: 1.55,
    tidy: false,
    sounds: |_| {
        let net = |a: f64| (a * 1000.0 - 120.0, 500.0, 1700.0, 220.0, 0.13, Hiss);
        let mut l: Notes = BITES.iter().map(|b| (b.0 * 1000.0, 700.0, 250.0, 70.0, 0.14, Hiss)).collect();
        l.extend((0..12).map(|i| (900.0 + i as f64 * 140.0, 1400.0 + (i % 2) as f64 * 300.0, 1300.0, 25.0, 0.04, Square)));
        l.extend(SWING.iter().flat_map(|a| [net(*a), (a * 1000.0, 300.0, 900.0, 250.0, 0.1, Sine)]));
        l.extend([(3180.0, 240.0, 200.0, 260.0, 0.1, Square), (4800.0, 240.0, 200.0, 320.0, 0.1, Square), net(LAST)]);
        l.extend(pop(PRESS));
        l.extend(thud(LAST));
        l.extend(tune(6.6, &[784.0, 988.0, 784.0, 1175.0], 0.09, 120.0, Square));
        l
    },
    sample: || Said::new("BUILD FAILED", "DeskBudai: 3 of 14 checks failed", &["Open", "Later"], true),
    paint,
    words,
    actor,
    team: Some(team),
    top: Some(|t, cx, g| see(t, cx, g, (1.25, 5.75), (STAY.1, PRESS))),
    ..USUAL
};

fn on(t: f64) -> f64 {
    keys(t, &[(0.05, 0.0), (0.6, 1.0), (7.7, 1.0), (8.3, 0.0)])
}
fn words(t: f64, _: &Cx, g: &mut G) {
    let k = on(t);
    g.all_by(|_| (1.0 - k, 0.0, 0.0));
    let a = cl((k - 0.3) / 0.7);
    for (i, (y, deep, l)) in CODE.iter().enumerate() {
        let a = a * cl((t - 0.3 - i as f64 * 0.05) / 0.2) * if t > 7.5 { a } else { 1.0 };
        if a <= 0.0 {
            continue;
        }
        g.with(|g| {
            g.alpha(a);
            g.text(&(i + 1).to_string(), 40.0, y + 6.0, false, 14.0, 0x5F7A6A, Al::Right);
            let mut x = 62.0 + deep * 24.0;
            for (s, c) in *l {
                x += g.text(s, x, y + 6.0, true, 17.0, *c, Al::Left);
            }
        });
    }
}

// ---- the bug
/// Where it is, in the box's units: it hops when the net comes down.
fn bug_at(t: f64) -> (f64, f64) {
    let [a, b] = SWING;
    let x = keys(t, &[(0.75, -40.0), (1.3, 150.0), (1.6, 206.0), (1.85, 150.0), (2.1, 112.0), (2.6, 236.0), (a, 236.0), (a + 0.45, 246.0), (3.4, 246.0), (3.85, 130.0), (b, 130.0), (b + 0.45, 64.0), (5.6, 64.0), (LAST, 112.0), (6.55, 146.0), (6.75, 146.0), (7.7, -90.0)]);
    let y = keys(t, &[(0.75, 270.0), (1.3, 270.0), (1.6, 296.0), (2.1, 326.0), (2.6, 360.0), (a, 360.0), (a + 0.45, 462.0), (3.4, 462.0), (3.85, 358.0), (b, 358.0), (b + 0.45, 470.0), (5.6, 470.0), (LAST, 478.0), (7.7, 484.0)]);
    (x, y - 46.0 * (bump(t, a, a + 0.45) + bump(t, b, b + 0.45)))
}
/// Where the others look: at its middle.
fn eyes_on(t: f64) -> (f64, f64) {
    let p = bug_at(t);
    (p.0, p.1 - 30.0)
}
/// It looks to the right. `hat`: with the leader's hat on.
fn beetle(hat: bool) -> Rc<Pic> {
    pic(&format!("a15d bug{hat}"), 64, 58, (30.0, 44.0), |x| {
        const EDGE: C = 0x14382E;
        x.oval(-2.0, -10.0, 19.0, 14.0, 0x1A4A3C);
        x.oval(-2.5, -11.0, 18.0, 13.0, 0x2F9E78);
        x.oval(-6.0, -16.0, 11.0, 6.0, 0x54CF9A);
        x.oval(-10.0, -19.0, 4.0, 2.0, 0xC9FFE2);
        for j in -24..3 {
            x.dot(-3.0 + (j as f64 + 10.0) * 0.05, j as f64, 0x1A4A3C);
        }
        for (a, b, rad) in [(-13.0, -8.0, 3.0), (-7.0, -3.0, 2.4), (4.0, -17.0, 3.0), (7.0, -6.0, 2.6)] {
            x.disc(a, b, rad, 0x6C4AD8);
        }
        x.disc(16.0, -11.0, 10.0, EDGE);
        x.disc(15.5, -11.5, 9.0, 0x247A5E);
        for (a, rad) in [(12.0, 5.0), (20.0, 5.4)] {
            x.disc(a, -17.0, rad, EDGE);
            x.disc(a, -17.0, rad - 1.0, 0xFFFBE8);
        }
        x.line_by(12.0, -22.0, 9.0, -31.0, EDGE, 2.0);
        x.line_by(20.0, -22.0, 25.0, -30.0, EDGE, 2.0);
        x.disc(9.0, -32.0, 2.0, 0xFFC740);
        x.disc(25.0, -31.0, 2.0, 0xFFC740);
        for i in -5..=5 {
            let i = i as f64;
            x.dot(17.0 + i, -6.0 - i.abs() * 0.4, 0x0B1F19);
        }
        x.rect(15.0, -6.0, 2.0, 2.0, 0xFFFFFF);
        x.rect(18.0, -6.0, 2.0, 2.0, 0xFFFFFF);
        if hat {
            let t = tones(STRAW);
            x.plate(16.0, -20.0, &[(-11.0, 0.0), (-10.0, -7.0), (-4.0, -12.0), (4.0, -12.0), (10.0, -7.0), (11.0, 0.0)], &t);
            x.rect(5.0, -23.0, 22.0, 3.0, 0x7A4A2A);
            x.plate(16.0, -20.0, &[(-17.0, 2.0), (-11.0, -1.0), (11.0, -1.0), (17.0, 2.0)], &t);
        }
    })
}
fn bug(x: &mut Px, t: f64, c: f64) {
    let (p, a, b) = (bug_at(t), bug_at(t - 0.04).0, bug_at(t + 0.04).0);
    let (px, y) = (p.0 / CP, p.1 / CP);
    let walks = (bug_at(t + 0.03).0 - bug_at(t - 0.03).0).abs() > 1.0;
    let stares = t > SWING[0] + 0.4 && t < 3.4 || t > SWING[1] + 0.45 && t < 5.6;
    let way = if stares || b >= a { 1.0 } else { -1.0 };
    for i in 0..3 {
        for q in 0..2 {
            let step = if walks { (t * 30.0 + i as f64 * 2.0 + q as f64 * 3.0).sin() * 3.0 } else { 0.0 };
            let lx = px + way * (-12.0 + i as f64 * 9.0);
            x.line_by(lx, y - 3.0, lx + way * (step - 2.0), y + 4.0, 0x0F2B23, 2.0);
        }
    }
    stamp_by(x, &beetle(t > LAST + 0.35), (px, y), if walks { 0.05 * (t * 26.0).sin() } else { 0.0 }, (way, 1.0));
    let open = if c % 1.7 < 0.1 { 1.0 } else { 4.0 };
    for a in [12.0, 20.0] {
        x.rect(px + way * (a + if walks { 1.0 } else { -way }) - 1.0, y - 19.0 + (4.0 - open) / 2.0, 2.0, open, 0x15171D);
    }
    // its tongue: after each miss, and now and then while nobody presses anything
    let more = if c - t > 1.0 { keys((c - t) % 4.2, &[(1.6, 0.0), (1.7, 1.0), (2.2, 1.0), (2.3, 0.0)]) * (1.0 - ease((t - STAY.1) / 0.1)) } else { 0.0 };
    let out = more + keys(t, &[(3.07, 0.0), (3.18, 1.0), (3.32, 1.0), (3.4, 0.0)]) + keys(t, &[(4.75, 0.0), (4.85, 1.0), (5.35, 1.0), (5.45, 0.0)]);
    if out > 0.1 {
        x.rect(px + way * 18.0 - 1.0, y - 5.0, 3.0, 6.0 * out, 0xFF7A8C);
    }
    // off it goes with a semicolon
    if t > LAST + 0.4 {
        let sx = px - way * 24.0;
        for (a, b, w, h) in [(-2.0, -22.0, 4.0, 4.0), (-2.0, -14.0, 4.0, 6.0), (-4.0, -9.0, 3.0, 3.0)] {
            x.rect(sx + a, y + b, w, h, NUMBER);
        }
    }
}

// ---- the jungle
fn jungle(x: &mut Px, c: f64) {
    x.bands(160.0, 44.0, 189.0, &[0x0E2A24, 0x113229, 0x143A2E, 0x184434, 0x1A4A38]);
    slab(x, 8.0, 84.0, 130.0, 64.0, &[0x0A1C18, 0x10231F, 0x122822, 0x142C26, 0x2F5A4A]);
    x.rect(8.0, 84.0, 130.0, 5.0, 0x1F4438);
    for (i, c) in [0xFF7A6A, 0xFFC740, 0x6BE08A].into_iter().enumerate() {
        x.disc(13.0 + i as f64 * 5.0, 86.5, 1.4, c);
    }
    for i in 0..14 {
        let n = i as f64;
        let h = 16.0 + rnd(n) * 16.0;
        for j in (0..32).map(f64::from).take_while(|j| *j < h) {
            x.rect(n * 13.0 - 4.0 + 3.0 * (j * 0.1 + n + c * 0.6).sin(), 189.0 - j, (1.0 - j / h) * 3.0 + 0.6, 1.0, if i % 2 == 1 { 0x2F7A4A } else { 0x246040 });
        }
    }
}
/// A big leaf from here, that way, so big.
fn leaf(x: &mut Px, (px, y): (f64, f64), way: f64, s: f64, c: C) {
    let (sn, cs) = way.sin_cos();
    for i in (0..60).take_while(|i| (*i as f64) < 34.0 * s) {
        let n = i as f64;
        let h = 8.0 * s * (PI * (n / (34.0 * s) * 1.05).min(1.0)).sin();
        let mut q = -h;
        while q <= h {
            if q.abs() <= h * 0.45 || (i + r(q.abs()) as i32) % 7 >= 2 {
                x.rect(px + cs * n - sn * q, y + sn * n + cs * q, 1.6, 1.6, if q.abs() < 1.0 { 0xA8E8B0 } else if q < 0.0 { light(c, 0.15) } else { c });
            }
            q += 1.0;
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, c) = (on(t), cx.c);
    scenery(&mut l.b, k, |x| jungle(x, c));
    if k >= 0.4 {
        let (x, down) = (&mut l.m, (1.0 - ease((k - 0.4) / 0.6)) * 50.0);
        for (a, px, y) in BITES.iter().filter(|b| t > b.0 && t < 7.75) {
            let (s, px, y) = (ease((t - a) / 0.12), px / CP, y / CP);
            for (p, q, rad) in [(0.0, 0.0, 5.5), (4.0, -3.0, 3.4), (-4.0, 3.0, 3.4), (-3.0, -4.0, 3.0)] {
                x.disc(px + p * s, y + q * s, rad * s, 0x0A1512);
            }
            x.disc(px + 1.0, y + 1.0, 3.4 * s, 0x143A2E);
            x.burst(t, *a, (px, y), 9, 34.0, &[PLAIN, NAME, NUMBER], 0.5, 80.0, r(a * 9.0));
        }
        for (px, y, way, s, own) in [(0.0, 196.0, -0.9, 1.3, 0x2F8A52), (14.0, 200.0, -1.4, 1.1, 0x3FA362), (160.0, 196.0, -2.2, 1.4, 0x2F8A52), (147.0, 200.0, -1.8, 1.0, 0x46B06C), (158.0, 92.0, 2.6, 1.0, 0x2F7A4A), (0.0, 96.0, 0.5, 0.9, 0x2F7A4A)] {
            leaf(x, (px, y + down), way + 0.04 * (c * 1.4 + px).sin(), s, own);
        }
        if t > 0.75 && t < 7.75 {
            bug(x, t, c);
        }
    }
    trim(l);
}

// ---- the hunters
/// A hat for the jungle.
fn pith(c: C) -> Rc<Pic> {
    pic(&format!("a15d pith{c}"), 84, 70, (42.0, 54.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-20.0, -17.0), (-19.0, -27.0), (-11.0, -35.0), (0.0, -37.0), (11.0, -35.0), (19.0, -27.0), (20.0, -17.0)], &t);
        x.disc(0.0, -38.0, 2.5, t[2]);
        x.rect(-20.0, -21.0, 40.0, 5.0, 0x7A4A2A);
        x.rect(-20.0, -21.0, 40.0, 1.0, 0xA5663A);
        x.rect(-9.0, -31.0, 2.0, 2.0, t[0]);
        x.rect(9.0, -31.0, 2.0, 2.0, t[0]);
        x.plate(0.0, 0.0, &[(-24.0, -18.0), (24.0, -18.0), (35.0, -9.0), (29.0, -8.0), (17.0, -12.0), (-17.0, -12.0), (-29.0, -8.0), (-35.0, -9.0)], &t);
    })
}
/// The net, held here, that way.
fn net(x: &mut Px, (px, y): (f64, f64), way: f64) {
    let (s, c) = way.sin_cos();
    let (ex, ey) = (px + c * 30.0, y + s * 30.0);
    let (mx, my) = (ex + c * 15.0, ey + s * 15.0);
    x.line_by(px, y, ex, ey, 0x5E3A1A, 4.0);
    x.line_by(px, y - 1.0, ex, ey - 1.0, 0xB07A40, 2.0);
    for i in (0..8).map(|i| i as f64 * 4.0 - 14.0) {
        for j in (-12..=12).map(f64::from).filter(|j| (i / 14.0).powi(2) + (j / 12.0).powi(2) < 1.0) {
            x.dot(mx + c * i - s * j, my + s * i + c * j, 0xDDE2EE);
            x.dot(mx + c * j - s * i * 0.85, my + s * j + c * i * 0.85, 0xDDE2EE);
        }
    }
    for i in 0..60 {
        let (s, c) = (i as f64 / 60.0 * TAU).sin_cos();
        x.rect(mx + c * 15.0, my + s * 13.0, 2.0, 2.0, 0xC9921A);
    }
}
/// The net over its own head.
fn caught(x: &mut Px, t: f64) {
    let q = 6.0 * jolt(t, LAST, 1.0, 5.0) * ((t - LAST) * 22.0).sin();
    for j in 0..62 {
        let n = j as f64;
        let (half, dx) = (33.0 * (1.0 - ((n - 62.0) / 64.0).powi(2)).max(0.0).sqrt(), q * (1.0 - n / 62.0));
        for i in (-r(half) as i32..=33).filter(|i| *i as f64 <= half) {
            if (i + j + 80) % 7 == 0 || (i - j + 160) % 7 == 0 {
                x.dot(80.0 + i as f64 + dx, 40.0 + n, 0xDDE2EE);
            }
        }
        x.dot(80.0 - half + dx, 40.0 + n, 0xFFFFFF);
        x.dot(80.0 + half + dx, 40.0 + n, 0xFFFFFF);
    }
    x.ring_by(80.0, 102.0, (34.0, 6.0), 0xC9921A, 3.0);
    x.line_by(112.0, 104.0, 146.0, 120.0, 0x5E3A1A, 4.0);
    x.line_by(112.0, 103.0, 146.0, 119.0, 0xB07A40, 2.0);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, [a, b]) = (EYES, SWING);
    let s = |x, y| Spot { x, y, s: 0.56 };
    let p = path(t, &[(0.4, cx.home), (1.45, s(340.0, 420.0)), (a - 0.35, s(340.0, 420.0)), (a + 0.02, s(326.0, 408.0)), (3.45, s(326.0, 408.0)), (b - 0.05, s(226.0, 404.0)), (4.75, s(226.0, 404.0)), (5.3, s(340.0, 410.0)), (LAST - 0.35, s(340.0, 410.0)), (LAST, s(240.0, 404.0)), (7.6, s(240.0, 404.0)), (8.75, cx.home)]);
    let (q, l) = (eyes_on(t), keys(t, &[(1.4, 0.0), (1.6, 1.0), (LAST - 0.1, 1.0), (LAST + 0.1, 0.9), (7.5, 0.9), (7.6, 0.0)]));
    e.x += l * 13.0 * ((q.0 - p.x) / 90.0).tanh();
    e.y += l * 9.0 * ((q.1 - p.y) / 80.0).tanh();
    e.lid = 0.26 * keys(t, &[(2.2, 0.0), (2.4, 1.0), (a - 0.1, 1.0), (a, 0.0)]) + 0.3 * keys(t, &[(3.55, 0.0), (3.75, 1.0), (b - 0.1, 1.0), (b, 0.0)]) + 0.34 * keys(t, &[(4.7, 0.0), (4.9, 1.0), (5.5, 1.0), (5.7, 0.0)]);
    for a in SWING {
        e.size = e.size.max(1.0 + 0.13 * keys(t, &[(a + 0.05, 0.0), (a + 0.15, 1.0), (a + 0.45, 1.0), (a + 0.6, 0.0)]));
    }
    e.blink(t, 5.05);
    e.blink(t, 6.45);
    e.lid = e.lid.max(0.36 * keys(t, &[(6.6, 0.0), (6.75, 1.0), (7.3, 1.0), (7.5, 0.0)]));
    e.joyful(t, 7.8, 8.7, 6.0);
    idle(&mut e, t, cx, STAY.1, 1.1);
    let hat = if t < LAST { worn(t, 1.0, LAST + 0.1, 0) } else { 1.0 - cl((t - LAST - 0.05) / 0.25) };
    let holds = if t < LAST + 0.05 && worn(t, 1.3, LAST - 0.12, 0) > 0.0 { keys(t, &[(1.3, 0.0), (1.6, 1.0)]) } else { 0.0 };
    let over = keys(t, &[(LAST + 0.05, 0.0), (LAST + 0.15, 1.0), (7.5, 1.0), (7.7, 0.0)]);
    let way = -1.25 + SWING.into_iter().chain([LAST]).map(|s| keys(t, &[(s - 0.32, 0.0), (s - 0.12, 0.5), (s + 0.06, -2.3), (s + 0.35, -2.3), (s + 0.6, 0.0)])).sum::<f64>();
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, hat, |x| x.stamp(&pith(STRAW), 80.0, 80.0));
        don(x, &EYES, holds, |x| net(x, (122.0, 112.0), way));
        if over > 0.0 {
            thinned(x, over, |x| caught(x, t));
        }
    }));
    a
}
/// One has a jar ready, one looks through a glass, one peeps out from below, the rest point at it.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let at = eyes_on(t);
    for (i, q) in l.iter_mut().enumerate() {
        let (c, hat) = (HATS[i], Some(pith(HATS[i])));
        match i {
            0 => {
                let (k, w) = Trip::new(0.5, 7.6, 2).go(q, cx, t, i, (392.0, 478.0, 0.34));
                watch(q, k, at);
                let u = bump(t, SWING[1] + 0.3, SWING[1] + 0.8) * k;
                q.y -= 34.0 * u;
                q.e.size = 1.0 + 0.12 * u;
                let open = keys(t, &[(1.6, 0.0), (1.8, 1.0), (7.0, 1.0)]);
                dress(q, w, hat, move |x| {
                    slab(x, 98.0, 88.0, 24.0, 34.0, &[0x5A7A80, 0x8FB0B8, 0xB8D4DA, 0xDDF0F4, 0xFFFFFF]);
                    x.rect(101.0, 93.0, 18.0, 26.0, 0x24463E);
                    slab(x, r(97.0 - 3.0 * open), r(84.0 - 10.0 * open), 26.0, 5.0, &tones(c));
                });
            }
            1 => {
                let (k, w) = Trip::new(0.7, 7.65, 2).go(q, cx, t, i, (410.0, keys(t, &[(2.0, 300.0), (5.0, 330.0)]), 0.34));
                watch(q, k, at);
                let s = 3.0 * (cx.c * 6.0).sin();
                dress(q, w, hat, move |x| {
                    for (rad, c) in [(13.0, 0x5F430A), (11.0, NAME), (9.0, 0xCFE8FA)] {
                        x.disc(42.0 + s, 104.0, rad, c);
                    }
                    x.line_by(52.0 + s, 113.0, 62.0 + s, 122.0, tones(c)[1], 5.0);
                });
            }
            2 => {
                let (k, w) = Trip::new(0.8, 7.65, 2).go(q, cx, t, i, (304.0, 492.0 + 3.0 * (cx.c * 2.0).sin(), 0.34));
                watch(q, k, at);
                q.e.size = 1.0 + 0.14 * k * keys(t, &[(SWING[0], 0.0), (SWING[0] + 0.12, 1.0), (3.4, 1.0), (3.6, 0.0)]);
                dress(q, w, hat, |_| {});
            }
            _ => {
                let (p, seat) = (bug_at(t), cx.seats[i].x);
                dress(q, worn(t, 0.7, 7.35, i), hat, move |x| {
                    let (s, z) = (p.1 - 1.0).atan2(p.0 - seat).sin_cos();
                    let px = 80.0 + 30.0 * z;
                    slab(x, r(px - 4.0), 104.0, 8.0, 10.0, &[0x8D86A0, 0xC6BED6, 0xF2EEF8, 0xFFFFFF, 0xFFFFFF]);
                    x.line_by(px, 108.0, px + 16.0 * z, 108.0 + 16.0 * s, 0xF2EEF8, 4.0);
                });
            }
        }
    }
    awake(l, t, cx, STAY.1);
}
