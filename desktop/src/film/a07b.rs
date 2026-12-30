//! Jack In The Box: something to celebrate. The leader turns the handle, waits, and leans in a bit closer; out it jumps, with
//! confetti. At the end it pops up once more. The others hide, juggle, and hold a balloon and rattles.

use super::a01b::*;
use super::a04::{idle, tune};
use super::a09::{path, slab};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Sine, Square};
use crate::grp::update::pen::{GOLD, PURE};
use std::rc::Rc;

/// Out it jumps; the button; in it goes; and out once more.
const OUT: f64 = 2.3;
const PRESS: f64 = 5.45;
const IN: f64 = 5.95;
const AGAIN: f64 = 6.6;
const WAIT: (f64, f64) = (5.1, 5.3);
/// The middle of the box.
const BX: f64 = 62.0;
const RED: C = 0xE8405A;
const GREEN: C = 0x2FB8A6;
const PURPLES: C = 0x7A4FE0;
const PAPERS: [C; 5] = [0xFF6B8B, 0xFFC740, 0x40D6BF, 0x94BEFF, 0xB8A1FF];

pub const SCENE: Scene = Scene {
    id: "A7B",
    name: "Jack In The Box",
    when: When::Party,
    len: |_| 8.2,
    wait: Some(WAIT),
    read: 2.7,
    tidy: false,
    sounds: |cx| {
        let mut l: Notes = [523.0, 587.0, 659.0, 523.0, 659.0, 587.0, 392.0].into_iter().enumerate().map(|(i, n)| (950.0 + (i * (95 + i * 9)) as f64, n, n, 100.0, 0.11, Sine)).collect();
        let a = OUT * 1000.0;
        l.extend([(2000.0, 300.0, 280.0, 70.0, 0.05, Square), (a, 140.0, 900.0, 320.0, 0.24, Sine), (a + 320.0, 900.0, 300.0, 200.0, 0.12, Sine), (a + 520.0, 350.0, 800.0, 180.0, 0.1, Sine)]);
        l.extend(tune(2.65, &[784.0, 988.0, 1175.0, 1568.0], 0.1, 95.0, Square));
        if cx.pressed.is_some() {
            l.extend(pop(PRESS));
        }
        l.push((IN * 1000.0, 800.0, 160.0, 350.0, 0.12, Sine));
        l.extend(thud(6.35));
        l.extend([(AGAIN * 1000.0, 300.0, 1100.0, 160.0, 0.14, Sine), (6900.0, 900.0, 300.0, 160.0, 0.1, Sine)]);
        l
    },
    sample: || Said::new("TODAY", "Happy birthday, Sam", &["Send A Message", "Thanks"], false),
    paint,
    words: |t, _, g| {
        let a = if t < OUT { mix(1.0, 0.28, on(t)) } else { keys(t, &[(OUT, 0.28), (OUT + 0.35, 0.0), (6.8, 0.0), (7.4, 1.0)]) };
        g.all_by(|_| (a, 0.0, -70.0 * bump(t, OUT, OUT + 0.7)));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(OUT + 0.08, 0.0), (OUT + 0.43, 1.0), (5.75, 1.0), (6.05, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, PRESS, PRESS + 0.28));
    }),
    shake: |t| jolt(t, OUT, 3.0, 7.0),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.7, 1.0), (6.9, 1.0), (7.5, 0.0)])
}
/// How far round the handle has been turned.
fn handle(t: f64) -> f64 {
    let u = t - 0.95;
    if u < 0.0 { 0.0 } else if u < 0.8 { 14.0 * u - 5.5 * u * u } else { 7.68 }
}

// ---- the box and who's in it

fn toy_box() -> Rc<Pic> {
    pic("a7b-box", 76, 54, (38.0, 50.0), |x| {
        slab(x, -32.0, -46.0, 64.0, 46.0, &tones(PURPLES));
        for (i, j) in (0..4).flat_map(|i| (0..3).map(move |j| (i, j))).filter(|(i, j)| (i + j) % 2 == 1) {
            for q in 0..16 {
                for w in 0..14 {
                    let (a, b) = (i * 16 + q - 32, j * 16 + w - 46);
                    if b < -1 && (bay(a + 38, b + 50) + 0.5) / 16.0 < 0.8 {
                        x.dot(a as f64, b as f64, 0x5C36B8);
                    }
                }
            }
        }
        x.rect(-32.0, -46.0, 64.0, 4.0, GOLD);
        x.rect(-32.0, -4.0, 64.0, 4.0, GOLD);
        x.rect(-32.0, -46.0, 4.0, 46.0, GOLD);
        x.rect(28.0, -46.0, 4.0, 46.0, 0xC9921A);
        // ---- a star
        for i in 0..10 {
            let (near, far) = if i % 2 == 1 { (6.0, 14.0) } else { (14.0, 6.0) };
            let ((s, c), (s2, c2)) = ((i as f64 / 10.0 * TAU - PI / 2.0).sin_cos(), ((i + 1) as f64 / 10.0 * TAU - PI / 2.0).sin_cos());
            x.plate(0.0, -24.0, &[(0.0, 0.0), (c * near, s * near), (c2 * far, s2 * far)], &[0xC9921A, 0xE0A92B, 0xFFC740, 0xFFD766, 0xFFE9A6]);
        }
    })
}
fn jack() -> Rc<Pic> {
    pic("a7b-jack", 100, 66, (50.0, 54.0), |x| {
        let (red, green) = (tones(RED), tones(GREEN));
        x.plate(0.0, 0.0, &[(-2.0, -14.0), (-14.0, -13.0), (-26.0, -24.0), (-38.0, -20.0), (-42.0, -8.0), (-34.0, -13.0), (-26.0, -8.0), (-18.0, 4.0), (-2.0, -4.0)], &red);
        x.plate(0.0, 0.0, &[(2.0, -14.0), (14.0, -13.0), (26.0, -24.0), (38.0, -20.0), (42.0, -8.0), (34.0, -13.0), (26.0, -8.0), (18.0, 4.0), (2.0, -4.0)], &green);
        x.plate(0.0, 0.0, &[(-12.0, -8.0), (-6.0, -26.0), (0.0, -34.0), (6.0, -26.0), (12.0, -8.0)], &tones(GOLD));
        for (a, b) in [(-42.0, -5.0), (42.0, -5.0), (0.0, -36.0)] {
            x.disc(a, b, 4.0, 0xC9921A);
            x.disc(a - 1.0, b - 1.0, 2.6, 0xFFE39A);
        }
        x.oval(0.0, 0.0, 17.0, 14.0, 0xC98A6A);
        x.oval(-0.5, -0.6, 16.0, 13.0, 0xF8D4B4);
        for q in [-1.0, 1.0] {
            x.oval(q * 6.5, -3.0, 3.4, 4.0, PURE);
            x.oval(q * 6.5, -2.0, 1.7, 2.4, 0x15171D);
            x.disc(q * 11.0, 4.0, 2.8, 0xF08A8A);
        }
        x.disc(0.0, 2.0, 2.6, RED);
        for i in (-7..=7).map(f64::from) {
            x.rect(i, 9.0 - i * i * 0.07, 1.0, 2.0, 0x8A2A3A);
        }
        for i in 0..8 {
            x.plate(-16.0 + i as f64 * 4.6, 13.0, &[(-3.0, 0.0), (3.0, 0.0), (0.0, 7.0)], if i % 2 == 1 { &red } else { &green });
        }
    })
}
/// Where it is on its spring. While the story waits it goes on swaying.
fn jack_at(t: f64, cx: &Cx) -> (f64, f64) {
    let u = t - OUT;
    let sways = 4.0 * (cx.c * 2.4).sin() * waiting(t, cx, WAIT.1);
    let x = BX + sways + if u > 0.0 && t < IN { 7.0 * (-u * 0.7).exp() * (u * 6.0).sin() } else { 0.0 };
    let y = if u < 0.0 {
        170.0
    } else if t > AGAIN {
        172.0 - 30.0 * (cl((t - AGAIN) / 0.6) * PI).sin().max(0.0)
    } else if t < IN {
        108.0 + 62.0 * (-u * 4.2).exp() * (u * 15.0).cos()
    } else {
        keys(t, &[(IN, 108.0), (IN + 0.4, 172.0)])
    };
    (x, y)
}
fn room(x: &mut Px, t: f64, c: f64) {
    x.bands(160.0, 44.0, 172.0, &[0x2B1B45, 0x33204F, 0x3B255A, 0x432B64]);
    for i in 0..5 {
        dith_box(x, (i * 32 + 16, 44), (16, 128), 0x54367A, 0.45);
    }
    for i in 0..20 {
        x.spark((i * 37 % 156 + 2) as f64, (52 + i * 53 % 112) as f64, 1.0, if i % 3 != 0 { 0x6B4A94 } else { 0x8A64B8 });
    }
    // ---- rays, once it's out
    if t > OUT - 0.1 {
        let far = keys(t, &[(OUT, 0.0), (OUT + 0.4, 110.0), (IN, 110.0), (IN + 0.4, 0.0)]);
        for i in 0..12 {
            let (sin, cos) = (i as f64 / 12.0 * TAU + c * 0.25).sin_cos();
            let mut q = 22.0;
            while q < far {
                let mut w = -q * 0.12;
                while w < q * 0.12 {
                    let (px, y) = (r(BX + cos * q - sin * w), r(118.0 + sin * q + cos * w));
                    if (bay(px as i32, y as i32) + 0.5) / 16.0 < 0.42 * (1.0 - q / 120.0) {
                        x.dot(px, y, 0x8A5AD0);
                    }
                    w += 1.0;
                }
                q += 1.0;
            }
        }
    }
    slab(x, 0.0, 172.0, 160.0, 17.0, &tones(0xB4703E));
    for i in 0..7 {
        x.rect(i as f64 * 23.0, 173.0, 1.0, 15.0, 0x7D4A28);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = on(t);
    if k <= 0.0 {
        return;
    }
    behind(l, k, |x| room(x, t, cx.c));
    cut(&mut l.b);
    if k < 0.35 {
        return;
    }
    let (x, y) = (&mut l.m, (1.0 - ease((k - 0.35) / 0.65)) * 60.0);
    let open = keys(t, &[(OUT - 0.03, 0.0), (OUT + 0.1, 1.9), (IN + 0.25, 1.9), (IN + 0.42, 0.0), (AGAIN, 0.0), (AGAIN + 0.08, 0.8), (AGAIN + 0.45, 0.8), (AGAIN + 0.6, 0.0)]);
    let jig = if t > 0.95 && t < 1.75 { (t * 40.0).sin() * 0.7 } else if t > 2.0 && t < OUT { 1.4 * (t * 70.0).sin() } else { 0.0 };
    let bx = BX + jig;
    // ---- the box's back wall, the spring, who's on it, and then its front
    if open > 0.05 {
        x.rect(bx - 32.0, 141.0 + y, 64.0, 8.0, 0x1C1030);
        let (jx, jy) = jack_at(t, cx);
        let jy = jy + y;
        let n = r(140.0 - jy).max(4.0) * 2.0;
        for i in 0..=n as i32 {
            let u = i as f64 / n;
            let (s, c) = (u * TAU * 6.0).sin_cos();
            x.rect(mix(bx, jx, 1.0 - u) + c * 9.0, mix(jy + 16.0, 152.0, u) + s * 2.0, 3.0, 2.0, if s > 0.0 { 0xE4E7F0 } else { 0x7B8098 });
        }
        let h = keys(t, &[(OUT + 0.1, 0.0), (OUT + 0.4, 1.0), (5.6, 1.0), (5.9, 0.0)]);
        if t < IN + 0.35 && h > 0.0 {
            for (s, c) in [(-1.0, RED), (1.0, GREEN)] {
                let hx = jx + s * mix(16.0, 34.0, h);
                x.line_by(jx + s * 13.0, jy + 18.0, hx, mix(jy + 20.0, 90.0 + y, h), c, 5.0);
                x.disc(hx, mix(jy + 20.0, 89.0 + y, h), 4.4, 0xF6F6F8);
            }
        }
        x.stamp(&jack(), jx, jy);
    }
    x.stamp(&toy_box(), bx, 189.0 + y);
    x.with(|x| {
        x.shift(r(bx - 32.0), r(143.0 + y));
        x.turn(-open);
        slab(x, 0.0, -6.0, 64.0, 6.0, &tones(PURPLES));
        x.rect(0.0, -1.0, 64.0, 1.0, GOLD);
    });
    let ((s, c), hx, hy) = (handle(t).sin_cos(), bx + 38.0, 166.0 + y);
    x.rect(bx + 32.0, 164.0 + y, 7.0, 4.0, 0x8E93A8);
    x.line_by(hx, hy, hx + c * 10.0, hy + s * 10.0, 0xC6CBDA, 3.0);
    x.disc(hx + c * 10.0, hy + s * 10.0, 3.4, 0xD8323F);
    // ---- confetti
    for i in 0..46 {
        let n = i as f64;
        let u = t - OUT - rnd(n) * 0.1;
        if !(0.0..=3.4).contains(&u) {
            continue;
        }
        let (s, c) = (-PI / 2.0 + (rnd(n + 7.0) - 0.5) * 2.2).sin_cos();
        let v = (60.0 + 80.0 * rnd(n + 3.0)) * (1.0 - (-2.0 * u).exp()) / 2.0 * 1.4;
        let py = 140.0 + s * v + 9.0 * u * u;
        if py < 189.0 {
            x.rect(BX + c * v + 3.0 * (u * 4.0 + n).sin(), py, 2.0, if (u * 9.0 + n).sin() > 0.0 { 2.0 } else { 1.0 }, PAPERS[i % 5]);
        }
    }
    cut(x);
}

// ---- who's there

/// A hat with a point and a bell on each side.
fn jester(x: &mut Px, c: C) {
    let side = [(2.0, 0.0), (-22.0, 2.0), (-30.0, -12.0), (-40.0, -6.0), (-34.0, -22.0), (-20.0, -24.0), (2.0, -10.0)];
    x.plate(80.0, 66.0, &side, &tones(c));
    x.disc(41.0, 61.0, 4.0, GOLD);
    x.plate(80.0, 66.0, &side.map(|(a, b): (f64, f64)| (-a, b)), &tones(0xF6F6F8));
    x.disc(119.0, 61.0, 4.0, GOLD);
}
fn balloon(x: &mut Px, col: C, c: f64) {
    for j in (0..30).map(f64::from) {
        x.rect(122.0 + 1.5 * (j * 0.2 + c * 2.0).sin(), 66.0 + j * 1.6, 1.0, 2.0, 0xC9CBDA);
    }
    let tone = tones(col);
    x.oval(122.0, 46.0, 15.0, 18.0, tone[1]);
    x.oval(121.0, 45.0, 14.0, 17.0, col);
    x.oval(116.0, 38.0, 4.0, 6.0, tone[4]);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    crew(t, cx, WAIT.1, l, vec![
        // ---- it hides behind a cushion
        Role::out(0.45, 6.6, spot(keys(t, &[(OUT, 268.0), (OUT + 0.45, 250.0)]), 478.0 + 4.0 * bump(t, OUT, OUT + 0.3), 0.38)).down().look(170.0, 400.0).hold(move |x, col, _| {
            let h = keys(t, &[(1.5, 16.0), (1.8, 0.0), (OUT + 0.5, 0.0), (OUT + 0.9, 26.0), (6.0, 26.0)]);
            let tone = tones(col);
            x.plate(80.0, r(76.0 + h), &[(-28.0, 0.0), (28.0, -2.0), (31.0, 30.0), (-31.0, 30.0)], &tone);
            for i in 0..4 {
                x.spark(60.0 + i as f64 * 13.0, r(90.0 + h), 2.0, tone[4]);
            }
        }).act(move |q, k, _| q.e.size = 1.0 + 0.12 * k * keys(t, &[(OUT - 0.4, 0.0), (OUT - 0.2, 1.0), (OUT + 0.6, 1.0), (OUT + 0.8, 0.0)])),
        // ---- in a box of its own
        Role::out(0.6, 6.65, spot(404.0, keys(t, &[(2.9, 460.0), (3.1, 420.0), (3.3, 446.0), (3.5, 440.0)]), 0.38)).hat(jester).hold(|x, col, _| {
            let tone = tones(col);
            slab(x, 46.0, 100.0, 68.0, 40.0, &tone);
            x.rect(46.0, 100.0, 68.0, 4.0, GOLD);
            for i in 0..4 {
                x.disc(56.0 + i as f64 * 16.0, 118.0, 4.0, tone[3]);
            }
        }),
        Role::out(0.75, 6.7, spot(42.0, 384.0 + 2.0 * (c * 2.2).sin(), 0.34)).hat(crown).look(170.0, 430.0).hold(move |x, col, _| balloon(x, col, c)),
        // ---- rattles
        Role::shelf(0.8, 6.6).hat(crown).hold(move |x, col, i| {
            let s = if t > OUT { 7.0 * (c * 13.0 + i as f64).sin() } else { 0.0 };
            for d in [-1.0, 1.0] {
                x.line_by(80.0 + d * 30.0, 112.0, 80.0 + d * 33.0, 92.0 + s * d, 0xF5EFDC, 3.0);
                x.disc(80.0 + d * 33.0, 84.0 + s * d, 8.0, col);
                x.disc(78.0 + d * 33.0, 82.0 + s * d, 3.0, PURE);
            }
        }),
    ]);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let (by, near, last) = (spot(356.0, 452.0, 0.56), spot(292.0, 372.0, 0.58), spot(330.0, 392.0, 0.58));
    let p = path(t, &[(0.25, cx.home), (1.0, by), (1.75, by), (2.2, near), (OUT, near), (2.72, spot(376.0, 356.0, 0.58)), (IN + 0.05, spot(376.0, 372.0, 0.58)), (6.35, last), (AGAIN, last), (6.85, spot(352.0, 376.0, 0.58)), (7.8, cx.home)]);
    // ---- it turns the handle, leans in, and jumps
    let turns = 6.0 * keys(t, &[(0.9, 0.0), (1.05, 1.0), (1.65, 1.0), (1.8, 0.0)]);
    let leans = keys(t, &[(1.8, 0.0), (2.0, 1.0), (OUT, 1.0), (OUT + 0.06, 0.0)]);
    let jumps = keys(t, &[(OUT, 0.0), (OUT + 0.08, 1.0), (2.75, 1.0), (2.95, 0.0)]);
    e.x += turns * handle(t).cos() - 10.0 * leans - 8.0 * keys(t, &[(OUT, 0.0), (2.6, 1.0), (5.4, 1.0), (5.6, 0.0)]);
    e.y += turns * handle(t).sin() + 8.0 * leans;
    e.lid = 0.22 * leans;
    e.size = 1.0 + 0.24 * jumps;
    e.joyful(t, 3.0, 3.9, 10.0);
    e.blink(t, 4.7);
    e.y += 9.0 * keys(t, &[(6.0, 0.0), (6.2, 1.0), (6.55, 1.0), (6.62, 0.0)]);
    e.size = e.size.max(1.0 + 0.18 * keys(t, &[(AGAIN + 0.02, 0.0), (AGAIN + 0.1, 1.0), (6.85, 1.0), (7.0, 0.0)]));
    e.joyful(t, 7.0, 7.8, 7.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let w = worn(t, 2.75, 7.0, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| crown(x, RED))));
    a
}
