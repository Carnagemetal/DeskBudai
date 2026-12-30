//! Wobbly Tower: a build has failed. One more block goes on a tower of ticks, everybody holds their breath, and down it comes:
//! two of the blocks were bad ones. They're held up to look at, and then it's all swept up.

use super::a09::{path, tune, wear};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const PUT: f64 = 1.3;
const FALL: f64 = 2.15;
const OPEN: f64 = 5.35;
const SHOW: f64 = 5.6;
/// From when to when it's swept up.
const SW0: f64 = 6.75;
const SW1: f64 = 7.7;
/// How far across the tower stands, in squares.
const TX: f64 = 112.0;
const BLOCKS: [C; 5] = [0xE0604E, 0xF0B23A, 0x4FA36A, 0x4C86D8, 0x8D6FD6];
const BAD: [usize; 2] = [3, 9];
const DUST: [C; 3] = [0xC9BFA6, 0x8E8470, 0xE6DDC6];

pub const SCENE: Scene = Scene {
    id: "A15",
    name: "Wobbly Tower",
    when: When::Failed,
    len: |_| 8.9,
    wait: Some((4.85, 5.2)),
    read: 2.7,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = (0..13).map(|i| i as f64).map(|i| (220.0 + i * 36.0, 420.0 + i * 45.0, 400.0 + i * 45.0, 45.0, 0.08, Square)).collect();
        l.extend([(PUT * 1000.0, 900.0, 500.0, 70.0, 0.18, Square), (1500.0, 260.0, 320.0, 160.0, 0.08, Sine), (1760.0, 320.0, 250.0, 180.0, 0.09, Sine), (1980.0, 250.0, 420.0, 200.0, 0.1, Sine)]);
        l.extend((0..8).map(|i| i as f64).map(|i| (FALL * 1000.0 + 230.0 + i * 45.0, 300.0 - i * 20.0, 90.0, 90.0, 0.2, Hiss)));
        l.extend(thud(FALL + 0.32));
        l.extend(tune(2.75, &[392.0, 330.0, 262.0], 0.11, 170.0, Square));
        l.extend(pop(OPEN));
        l.extend(bing_at(SHOW + 0.15, 392.0));
        l.extend((0..4).map(|i| (SW0 * 1000.0 + 100.0 + i as f64 * 230.0, 900.0, 2200.0, 170.0, 0.08, Hiss)));
        l
    },
    sample: || Said::new("BUILD FAILED", "DeskBudai: 2 of 14 checks failed", &["Open", "Later"], true),
    paint,
    words: |t, _, g| {
        let k = keys(t, &[(0.2, 1.0), (0.6, 0.5), (2.3, 0.5), (2.7, 0.13), (7.75, 0.13), (8.3, 1.0)]);
        let u = t - FALL - 0.3;
        g.all_by(|i| (k, 0.0, if u > 0.0 { -9.0 * (-u * 5.0).exp() * (u * 13.0 + i as f64).sin().abs() } else { 0.0 }));
    },
    mid: Some(held_up),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(2.42, 0.0), (2.75, 1.0), (7.55, 1.0), (7.9, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, OPEN, OPEN + 0.28));
    }),
    shake: |t| jolt(t, FALL + 0.3, 5.0, 7.0),
    ..USUAL
};

// ---- the tower
fn hard_hat(c: C) -> Rc<Pic> {
    pic(&format!("a15 hat{c}"), 64, 40, (32.0, 38.0), |x| {
        let t = tones(c);
        x.plate_by(0.0, 0.0, &[(-23.0, -15.0), (-22.0, -24.0), (-14.0, -32.0), (0.0, -35.0), (14.0, -32.0), (22.0, -24.0), (23.0, -15.0)], &t, 0.5, 0.2);
        x.rect(-4.0, -36.0, 8.0, 20.0, t[1]);
        x.rect(-3.0, -36.0, 5.0, 20.0, t[3]);
        x.rect(-3.0, -36.0, 1.0, 20.0, t[4]);
        x.plate(0.0, 0.0, &[(-27.0, -16.0), (27.0, -16.0), (25.0, -12.0), (-25.0, -12.0)], &t);
    })
}
/// A block with a tick on it, or a cracked one with a cross.
fn block(c: C, bad: bool) -> Rc<Pic> {
    pic(&format!("a15 block{c}{bad}"), 30, 14, (15.0, 7.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-13.0, -4.0), (12.0, -4.0), (12.0, 5.0), (-13.0, 5.0)], &t);
        x.rect(-10.0, -2.0, 1.0, 5.0, t[1]);
        x.rect(9.0, -2.0, 1.0, 5.0, t[1]);
        if bad {
            for i in 0..5 {
                let i = i as f64;
                x.rect(-3.0 + i, -2.0 + i, 2.0, 1.0, 0xFFFFFF);
                x.rect(1.0 - i, -2.0 + i, 2.0, 1.0, 0xFFFFFF);
            }
            for w in [(4.0, -5.0), (7.0, -1.0), (4.0, 1.0), (7.0, 4.0)].windows(2) {
                x.line(w[0].0, w[0].1, w[1].0, w[1].1, 0x1C1218);
            }
        } else {
            for i in 0..3 {
                x.rect(-3.0 + i as f64, i as f64 - 0.5, 1.0, 2.0, 0xFFFFFF);
            }
            for i in 0..5 {
                x.rect(i as f64, 1.0 - i as f64, 1.0, 2.0, 0xFFFFFF);
            }
        }
    })
}
/// Where block `i` is, and how far it's turned: in the tower, falling, or on the floor.
fn pose(i: usize, t: f64) -> (f64, f64, f64) {
    const LAID: [(f64, f64, f64); 14] = [(24.0, 185.0, 0.1), (140.0, 185.0, -0.2), (44.0, 185.0, 3.05), (96.0, 185.0, 0.15), (70.0, 185.0, -0.1), (14.0, 176.0, 0.3), (120.0, 176.0, -0.25), (60.0, 176.0, 3.3), (132.0, 176.0, 0.12), (36.0, 176.0, -0.2), (108.0, 177.0, 0.2), (82.0, 168.0, -0.12), (150.0, 168.0, 0.4), (52.0, 168.0, 0.1)];
    let n = i as f64;
    let y0 = 184.5 - n * 9.0;
    let (mut x, mut y, mut a) = (TX + ((i * 7 % 5) as f64 - 2.0) * 0.9, y0 + 70.0 * (1.0 - keys(t, &[(0.15 + n * 0.035, 0.0), (0.45 + n * 0.035, 1.0)])), 0.0);
    if i == 13 {
        // the leader puts this one on
        let p = keys(t, &[(0.55, 0.0), (1.05, 0.75), (PUT, 1.0)]);
        x = mix(82.0, TX, ease((p - 0.35) / 0.65));
        y = mix(66.0, y0 - 4.0, p) + 4.0 * ease((t - PUT + 0.08) / 0.08);
    }
    let sway = if t < PUT { 0.0 } else { keys(t.min(FALL), &[(PUT, 0.0), (PUT + 0.12, -2.0), (PUT + 0.36, 4.5), (PUT + 0.62, -6.5), (FALL + 0.1, 15.0)]) };
    if t >= PUT || i < 13 {
        let high = (n / 13.0).powf(1.7);
        x += sway * high;
        a = sway * high * 0.018;
    }
    let u = (t - FALL - (13.0 - n) * 0.012) / (0.34 + 0.02 * n);
    if u <= 0.0 {
        return (x, y, a);
    }
    let (k, (xf, yf, af)) = (cl(u), LAID[i]);
    let hop = if u > 1.0 && u < 1.7 { -7.0 * ((u - 1.0) / 0.7 * PI).sin() } else { 0.0 };
    let spin = if i <= 6 { 0.0 } else if i % 2 == 1 { TAU } else { -TAU };
    (mix(x, xf, k * (1.35 - 0.35 * k)), mix(y, yf, k * k) + hop, mix(a, af + spin, k))
}
/// How far the brooms are.
fn swept(t: f64) -> f64 {
    keys(t, &[(SW0, -12.0), (SW1, 186.0)])
}
/// How much the bad ones are held up.
fn hold(t: f64) -> f64 {
    keys(t, &[(SHOW, 0.0), (SHOW + 0.4, 1.0), (6.5, 1.0), (6.72, 0.0)])
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    if !(0.12..=8.0).contains(&t) {
        return;
    }
    let (m, f) = (&mut l.m, swept(t));
    for i in 0..14 {
        let bad = BAD.contains(&i) && t > FALL + 0.12;
        if bad && hold(t) > 0.02 || i == 13 && t < 0.55 {
            continue;
        }
        let (mut x, mut y, mut a) = pose(i, t);
        let near = f + 6.0 + (i % 3) as f64 * 3.0;
        if t > SW0 && x < near {
            let o = near - x;
            x += o;
            a += o * 0.05;
            y -= 2.0 * (o * 0.35).sin().abs();
        }
        if t >= FALL && x > 184.0 || y > 214.0 {
            continue;
        }
        m.with(|m| {
            m.shift(r(x), r(y));
            if a.abs() > 0.03 {
                m.turn(a);
            }
            m.stamp(&block(BLOCKS[i % 5], bad), 0.0, 0.0);
        });
    }
    // (they come up from behind the text box)
    if t < 1.05 {
        m.clear(0.0, 190.0, 160.0, 25.0);
    }
    for i in 0..34 {
        let n = i as f64;
        let u = (t - FALL - 0.24 - rnd(n) * 0.16) / (0.8 + 0.5 * rnd(n + 4.0));
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let (s, c) = (PI * (1.0 + rnd(n + 8.0))).sin_cos();
        let v = (14.0 + 52.0 * rnd(n + 2.0)) * (1.0 - (1.0 - u).powi(2));
        m.disc(mix(TX, 80.0, 0.6) + (rnd(n + 30.0) - 0.5) * 90.0 + c * v, 184.0 + s * v * 0.75, (2.0 + 7.0 * rnd(n + 6.0)) * (1.0 - u) * (0.5 + u), DUST[i % 3]);
    }
    if t > SW0 && t < SW1 + 0.3 {
        for i in 0..8 {
            let n = i as f64;
            let u = (t * 2.1 + n / 8.0) % 1.0;
            m.disc(f + 4.0 + u * 14.0 + rnd(n) * 4.0, 188.0 - u * 11.0 * rnd(n + 3.0), 2.6 * (1.0 - u), DUST[i % 3]);
        }
    }
}
/// The two bad ones, big, and in two halves.
fn held_up(t: f64, _: &Cx, g: &mut G) {
    let k = hold(t);
    if k <= 0.02 {
        return;
    }
    for (n, i) in BAD.into_iter().enumerate() {
        let (x, y, a) = pose(i, t);
        let a = (a + PI).rem_euclid(TAU) - PI;
        let p = block(BLOCKS[i % 5], true);
        let (to, lean) = if n > 0 { (346.0, 0.07) } else { (102.0, -0.07) };
        for (q, from, cols) in [(-1.0, 0, 20), (1.0, 20, 10)] {
            let mut half = Px::new(cols, 14);
            half.show(&p.px, -from as f64, 0.0);
            g.with(|g| {
                g.shift(mix(x * CP, to, k), mix(y * CP, 322.0, k));
                g.turn(mix(a, lean + 0.05 * (t * 5.0 + n as f64 * 2.0).sin(), k));
                g.scale(mix(1.0, 1.95, k), mix(1.0, 1.95, k));
                g.shift(q * 2.4 * k, -q * 1.2 * k);
                g.turn(q * 0.1 * k);
                g.px(&half, (from - 15) as f64 * CP, -7.0 * CP, CP);
            });
        }
    }
}

// ---- who's there
fn broom(x: &mut Px, px: f64, y: f64, a: f64) {
    let (hx, hy) = (px - 24.0 - a * 5.0, y - 46.0);
    x.line_by(px, y, hx, hy, 0x5E3A1A, 4.0);
    x.line_by(px - 1.0, y, hx - 1.0, hy, 0xB07A40, 2.0);
    x.plate(r(px), r(y), &[(-7.0, -2.0), (7.0, -2.0), (8.0, 3.0), (-8.0, 3.0)], &tones(0xB8324A));
    for i in -9..11i32 {
        for j in 0..11 + i.rem_euclid(3) {
            let (n, j) = (i as f64, j as f64);
            x.dot(px + n * (1.0 + j * 0.03) + a * j * 0.25, y + 3.0 + j, if i % 3 != 0 { 0xC9921A } else { 0xF0BE45 });
        }
    }
}
/// Everybody holds their breath.
fn gulp(t: f64) -> f64 {
    keys(t, &[(PUT + 0.1, 0.0), (PUT + 0.3, 1.0), (FALL + 0.05, 1.0), (FALL + 0.3, 0.0)])
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let p = |x, y, s| Spot { x, y, s };
    let p = path(t, &[(0.3, cx.home), (1.05, p(216.0, 160.0, 0.58)), (FALL - 0.05, p(206.0, 164.0, 0.58)), (2.75, p(224.0, 338.0, 0.62)), (6.5, p(224.0, 338.0, 0.62)), (7.0, p(60.0, 418.0, 0.56)), (SW1, p(330.0, 418.0, 0.56)), (SW1 + 0.05, p(330.0, 418.0, 0.56)), (8.55, cx.home)]);
    let sweep = keys(t, &[(6.6, 0.0), (6.8, 1.0), (SW1, 1.0), (SW1 + 0.2, 0.0)]);
    e.size = 1.0 + 0.13 * gulp(t);
    e.x += 13.0 * keys(t, &[(0.95, 0.0), (1.15, 1.0), (FALL, 1.0), (FALL + 0.3, 0.3), (2.8, 0.0)]) + 8.0 * sweep;
    e.y += 7.0 * keys(t, &[(0.95, 0.0), (1.2, 1.0), (PUT + 0.1, 0.4), (FALL, 0.4), (FALL + 0.25, 1.6), (2.85, 1.6), (3.9, 1.5), (4.1, 0.0), (4.6, 0.0), (4.8, 1.4), (5.3, 1.4), (5.5, 0.0)]) + 5.0 * sweep;
    e.open *= 1.0 - 0.8 * bump(t, FALL + 0.22, FALL + 0.6);
    e.blink(t, 4.05);
    e.lid = 0.3 * keys(t, &[(2.75, 0.0), (3.0, 1.0), (6.5, 1.0), (6.7, 0.0)]);
    if t < 6.5 {
        e.x += 9.0 * ((t - SHOW) * 5.0).sin() * hold(t) * keys(t, &[(SHOW + 0.35, 0.0), (SHOW + 0.5, 1.0), (6.3, 1.0), (6.5, 0.0)]);
    }
    e.joyful(t, 7.75, 8.4, 7.0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        wear(x, &hard_hat(0xF0B23A), cl((t - 0.6) / 0.35).min(1.0 - cl((t - 8.1) / 0.35)));
        don_from(x, &EYES, worn(t, 6.6, 7.72, 0), 10.0, |x| broom(x, 113.0, 132.0, (t * 14.0).sin() * 1.4));
    }));
    a
}
/// How many are all right, if the words say how many of how many aren't.
fn fine(text: &str) -> Option<u32> {
    let l: Vec<&str> = text.split_whitespace().collect();
    l.windows(3).filter(|w| w[1] == "of").find_map(|w| w[2].parse::<u32>().ok()?.checked_sub(w[0].parse().ok()?)).filter(|n| (1..1000).contains(n))
}
/// One props the tower up and one spots on the other side; they hold up a bad block each and help to sweep. The rest hold their
/// breath in hard hats on the shelf, then look on the bright side.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let (w, b) = (worn(t, 0.55, 7.95, i), gulp(t));
        let shut = 1.0 - 0.85 * bump(t, FALL + 0.2, FALL + 0.75);
        q.e.size = 1.0 + 0.13 * b;
        if b > 0.05 {
            q.e.joy *= 1.0 - b;
        }
        if i < 2 {
            helper(t, cx, i, q);
            q.e.open *= shut;
            q.e.joyful(t, 7.65, 8.5, 8.0);
            let e = q.e;
            q.over = Some(Box::new(move |x| {
                don(x, &e, w, |x| x.stamp(&hard_hat(c), 80.0, 80.0));
                if i == 0 {
                    don_from(x, &EYES, worn(t, 7.05, 7.72, 0), 10.0, |x| broom(x, 112.0, 122.0, (t * 14.0).sin() * 1.2));
                } else {
                    // a dustpan
                    don_from(x, &EYES, worn(t, 6.62, 7.7, 0), 10.0, |x| {
                        x.plate(78.0, 122.0, &[(-16.0, 0.0), (14.0, -9.0), (17.0, -6.0), (17.0, 2.0), (-16.0, 3.0)], &tones(c));
                        x.rect(92.0, 107.0, 3.0, 9.0, tones(c)[1]);
                    });
                }
            }));
            continue;
        }
        q.e.open *= shut;
        q.e.lid = 0.2 * keys(t, &[(2.85, 0.0), (3.0, 1.0), (3.2, 1.0), (3.4, 0.0)]);
        q.e.joyful(t, 3.4 + (n - 2.0) * 0.1, 4.6, 10.0);
        let (e, now) = (q.e, cx.c);
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| x.stamp(&hard_hat(c), 80.0, 80.0));
            don_from(x, &EYES, worn(t, 3.1 + (n - 2.0) * 0.12, 7.2, 0), 14.0, |x| if i == 2 { bright_side(x, &cx.said.text) } else { flags(x, now, n, c) });
        }));
    }
}
/// One of the two that come down.
fn helper(t: f64, cx: &Cx, i: usize, q: &mut Actor) {
    let (n, s, right) = (i as f64, if i > 0 { 1.0 } else { -1.0 }, i > 0);
    let k = keys(t, &[(0.35 + n * 0.1, 0.0), (1.1 + n * 0.1, 1.0), (7.85, 1.0), (8.6, 0.0)]);
    let (px, y) = if right {
        (keys(t, &[(FALL, 392.0), (2.75, 396.0), (5.3, 396.0), (SHOW + 0.35, 346.0), (6.5, 346.0), (6.95, 412.0)]), keys(t, &[(FALL, 474.0), (FALL + 0.35, 400.0), (2.75, 372.0), (5.3, 372.0), (SHOW + 0.35, 400.0), (6.5, 400.0), (6.95, 462.0)]))
    } else {
        (keys(t, &[(FALL, 238.0), (2.75, 52.0), (5.3, 52.0), (SHOW + 0.35, 102.0), (6.5, 102.0), (7.1, 70.0), (SW1 + 0.12, 206.0)]), keys(t, &[(FALL, 474.0), (FALL + 0.35, 400.0), (2.75, 372.0), (5.3, 372.0), (SHOW + 0.35, 400.0), (6.5, 400.0), (6.85, 322.0), (7.08, 322.0), (7.45, 446.0)]))
    };
    q.near(cx, i, k, px, y, 0.38, 0.0, 1);
    let b = gulp(t);
    if t < FALL {
        q.e.x -= s * k * 11.0;
        q.e.y -= k * 5.0 * (1.0 - b);
        q.x -= s * k * 2.0 * (t * 7.0).sin();
    }
    q.e.y -= k * 8.0 * b;
    q.e.x -= k * s * 8.0 * keys(t, &[(2.7, 0.0), (2.95, 1.0), (5.2, 1.0), (5.4, 0.0)]);
    q.e.y += k * 9.0 * keys(t, &[(2.7, 0.0), (2.95, 1.0), (4.0, 1.0), (4.2, 0.0), (4.4, 0.0), (4.6, 1.0), (5.2, 1.0), (5.4, 0.0)]);
    q.e.y -= k * 8.0 * keys(t, &[(SHOW, 0.0), (SHOW + 0.3, 1.0), (6.45, 1.0), (6.6, 0.0)]);
    q.e.lid = 0.26 * keys(t, &[(2.85, 0.0), (3.1, 1.0), (6.5, 1.0), (6.75, 0.0)]);
}
/// A card with how many were all right, or just a tick.
fn bright_side(x: &mut Px, text: &str) {
    x.plate(80.0, 90.0, &[(-23.0, 0.0), (23.0, 0.0), (23.0, 14.0), (-23.0, 14.0)], &[0x8E8470, 0xE6DDC6, 0xF5EFDC, 0xFFFFFF, 0xFFFFFF]);
    if let Some(n) = fine(text) {
        let s = format!("{n} OK");
        x.words(&s, 80.5, 92.0, if s.len() > 5 { 1.0 } else { 2.0 }, 0x2F8F5B, None, flat);
    } else {
        x.line_by(75.0, 97.0, 78.0, 100.0, 0x2F8F5B, 2.0);
        x.line_by(78.0, 100.0, 85.0, 93.0, 0x2F8F5B, 2.0);
    }
}
fn flags(x: &mut Px, now: f64, n: f64, c: C) {
    for s in [-1.0, 1.0] {
        let h = 4.0 * (now * 9.0 + n).sin() * s;
        x.rect(80.0 + s * 24.0 - 1.0, 92.0 + h, 2.0, 14.0, 0x8A5A2C);
        for y in 0..8 {
            x.rect(80.0 + s * 24.0 + if s > 0.0 { 1.0 } else { -11.0 }, 90.0 + h + y as f64, 10.0, 1.0, if y % 4 < 2 { c } else { 0xFFFFFF });
        }
    }
}
