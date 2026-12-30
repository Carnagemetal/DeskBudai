//! Dinner Gong: an announcement to the whole house. A gong drops from the top bar, the leader gives it three good bongs, and the
//! words ring out. The others are a saucepan band, a waiter with a pie and someone with a napkin and a fork.

use super::bits::*;
use super::*;
use crate::grp::update::Noise::Sine;
use crate::grp::update::pen::GOLD;

const GX: f64 = 58.0;
const GY: f64 = 112.0;
const HIT: [f64; 3] = [1.35, 1.95, 2.55];

pub const SCENE: Scene = Scene {
    id: "A1",
    name: "Dinner Gong",
    when: When::House,
    len: |_| 7.2,
    wait: Some((3.7, 5.55)),
    read: 3.2,
    tidy: false,
    sounds: |_| {
        let mut l = whoosh(0.45, false, 300.0);
        for (i, a) in HIT.iter().enumerate() {
            let a = a * 1000.0;
            l.extend([(a, 196.0, 190.0, 1500.0, 0.2 + 0.05 * i as f64, Sine), (a, 392.0, 385.0, 900.0, 0.1, Sine), (a, 554.0, 548.0, 500.0, 0.06, Sine)]);
        }
        l.extend(bing(3.0));
        l
    },
    sample: || Said::new("ANNOUNCEMENT \u{b7} ALEX", "Dinner's ready", &["On My Way", "Done"], false),
    paint,
    words: |t, _, g| {
        let k = keys(t, &[(0.4, 1.0), (0.8, 0.25), (5.9, 0.25), (6.4, 1.0)]);
        g.all_by(|i| {
            let s: f64 = HIT.iter().filter(|a| t > **a).map(|a| (-(t - a) * 5.0).exp() * ((t - a) * 42.0 + i as f64).sin()).sum();
            (k, 3.0 * s, 0.0)
        });
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(2.75, 0.0), (3.2, 1.0), (5.9, 1.0), (6.3, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, 5.6, 5.9));
    }),
    ..USUAL
};

fn gong(x: &mut Px, cx: f64, cy: f64, sw: f64, hot: f64) {
    let (at, rad) = (cx + sw, 39.0);
    for q in [-1.0, 1.0] {
        x.line_by(cx + q * 27.0, 45.0, at + q * 23.0, cy - 28.0, 0x5E3A1A, 3.0);
        x.line(cx + q * 27.0 - 1.0, 45.0, at + q * 23.0 - 1.0, cy - 28.0, 0xA8713A);
    }
    let lit = hot > 0.05;
    for (rad, c, dx) in [(rad, 0x4A3006, 0.0), (rad - 1.0, 0x8F6510, 0.0), (rad - 2.0, 0xC08C1C, -1.0), (rad - 5.0, 0x8F6510, 0.0), (rad - 6.0, 0xD9A32A, 0.0), (rad - 7.0, 0xE9B63A, -1.0), (26.0, 0xA87814, 0.0), (25.0, 0xE2AC30, 0.0), (24.0, 0xF0C04A, -1.0), (13.0, 0xA87814, 1.0), (12.0, if lit { 0xFFF0B8 } else { 0xF6CE62 }, 0.0), (8.0, if lit { 0xFFFBE6 } else { 0xFFE291 }, -1.0)] {
        x.disc(at + dx, cy, rad, c);
    }
    for i in 0..28 {
        let (s, c) = (i as f64 / 28.0 * TAU).sin_cos();
        x.dot(at + c * 35.0, cy + s * 35.0, if i > 13 && i < 24 { 0xFFF3C4 } else { 0x6D4A0A });
    }
    for i in 0..8 {
        for q in 0..6 {
            let (s, c) = (i as f64 / 8.0 * TAU + q as f64 * 0.07).sin_cos();
            x.dot(at + c * (16.0 + q as f64), cy + s * (16.0 + q as f64), 0xA87814);
        }
    }
    for i in 0..34 {
        let (s, c) = (3.5 + i as f64 * 0.03).sin_cos();
        x.rect(at + c * 30.0, cy + s * 30.0, 2.0, 1.0, 0xFFF0B8);
        let (s, c) = (0.4 + i as f64 * 0.03).sin_cos();
        x.dot(at + c * 30.0, cy + s * 30.0, 0xA87814);
    }
}
fn chef(x: &mut Px) {
    let t = tones(0xE9E9F2);
    for (a, b, rad) in [(-11.0, -32.0, 9.0), (0.0, -37.0, 11.0), (11.0, -32.0, 9.0)] {
        x.disc(80.0 + a, 80.0 + b, rad, t[1]);
        x.disc(79.0 + a, 79.0 + b, rad - 1.0, 0xF6F6FB);
    }
    x.plate(80.0, 80.0, &[(-15.0, -31.0), (15.0, -31.0), (14.0, -17.0), (-14.0, -17.0)], &t);
    x.rect(66.0, 62.0, 28.0, 3.0, 0xC9C9DA);
    for q in [-8.0, -1.0, 7.0] {
        x.rect(80.0 + q, 52.0, 1.0, 9.0, 0xC9C9DA);
    }
}
fn toque(x: &mut Px, c: C) {
    let t = tones(0xE9E9F2);
    for (a, b, rad) in [(-9.0, -27.0, 7.0), (0.0, -31.0, 9.0), (9.0, -27.0, 7.0)] {
        x.disc(80.0 + a, 80.0 + b, rad, t[1]);
        x.disc(79.0 + a, 79.0 + b, rad - 1.0, 0xF6F6FB);
    }
    x.plate(80.0, 80.0, &[(-13.0, -26.0), (13.0, -26.0), (13.0, -15.0), (-13.0, -15.0)], &t);
    x.rect(67.0, 62.0, 27.0, 3.0, c);
}
fn pan(x: &mut Px, a: f64, b: f64) {
    x.line_by(a + 10.0, b + 3.0, a + 27.0, b + 10.0, 0x15171D, 4.0);
    x.line_by(a + 10.0, b + 2.0, a + 27.0, b + 9.0, 0x4A4E5C, 2.0);
    for (dx, dy, rad, c) in [(0.0, 0.0, 14.0, 0x2B2E38), (0.0, 0.0, 13.0, 0x7A8096), (-1.0, -1.0, 11.0, 0xA3A9BC), (0.0, 0.0, 9.0, 0x868CA2), (-4.0, -4.0, 3.0, 0xDDE2EE)] {
        x.disc(a + dx, b + dy, rad, c);
    }
}
fn ladle(x: &mut Px, a: f64, b: f64) {
    x.line_by(a, b, a - 3.0, b - 26.0, 0x565B6C, 3.0);
    x.line(a - 1.0, b, a - 4.0, b - 26.0, 0xD9DEEA);
    x.disc(a + 1.0, b + 2.0, 6.0, 0x565B6C);
    x.disc(a, b + 1.0, 5.0, 0xC6CBDA);
}
/// A dish with a pie under a silver lid, which is `o` open.
fn cloche(x: &mut Px, a: f64, b: f64, o: f64, t: f64) {
    x.oval(a, b + 3.0, 27.0, 4.0, 0x565B6C);
    x.oval(a, b + 2.0, 27.0, 3.4, 0xC6CBDA);
    if o > 0.05 {
        x.oval(a, b - 1.0, 17.0, 5.0, 0x7A4316);
        x.oval(a, b - 4.0, 16.0, 6.0, 0xD98F3E);
        x.oval(a - 2.0, b - 6.0, 11.0, 3.5, 0xF2BC6A);
        for q in [-6.0, 0.0, 6.0] {
            x.rect(a + q - 1.0, b - 7.0, 3.0, 1.0, 0x7A4316);
        }
        for i in 0..9 {
            let n = i as f64;
            let u = (t * 0.8 + n / 9.0) % 1.0;
            x.disc(a - 10.0 + (i % 3) as f64 * 10.0 + 3.0 * (u * 6.0 + n).sin(), b - 10.0 - 26.0 * u, 2.4 * (1.0 - u) * o, 0xDDE2EE);
        }
    }
    let (y, h) = (b - 13.0 * o, 17.0);
    for j in 0..17 {
        let j = j as f64;
        let w = 22.0 * (1.0 - ((h - 1.0 - j) / h).powi(2)).sqrt();
        x.rect(a - w, y - h + j, 2.0 * w, 1.0, 0x9DA3B5);
        x.rect(a - w, y - h + j, w * 0.8, 1.0, 0xDDE2EE);
        x.rect(a - w * 0.6, y - h + j, w * 0.25, 1.0, 0xFFFFFF);
        x.rect(a + w * 0.7, y - h + j, w * 0.3, 1.0, 0x6B7080);
    }
    x.disc(a, y - h - 2.0, 2.4, 0xE9B63A);
}
fn fork(x: &mut Px, a: f64, b: f64, knife: bool) {
    x.rect(a - 1.0, b - 2.0, 3.0, 14.0, 0x565B6C);
    x.rect(a - 1.0, b - 2.0, 2.0, 14.0, 0xD9DEEA);
    if knife {
        x.rect(a - 1.0, b - 16.0, 4.0, 14.0, 0xD9DEEA);
        x.rect(a - 1.0, b - 16.0, 1.0, 14.0, 0xFFFFFF);
    } else {
        for q in [-3.0, 0.0, 3.0] {
            x.rect(a + q, b - 15.0, 1.0, 9.0, 0xD9DEEA);
        }
        x.rect(a - 3.0, b - 7.0, 7.0, 4.0, 0xD9DEEA);
    }
}

fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let y = GY + keys(t, &[(0.4, -92.0), (0.85, 0.0), (3.0, 0.0), (3.4, 22.0), (5.9, 22.0), (6.35, -125.0)]);
    let (mut sw, mut hot) = (0.0, 0.0f64);
    for a in HIT.iter().filter(|a| t > **a) {
        sw += 5.0 * (-(t - a) * 2.4).exp() * ((t - a) * 9.0).sin();
        hot = hot.max((-(t - a) * 6.0).exp());
    }
    if t > 0.4 && t < 6.4 {
        for a in HIT {
            for i in 0..3 {
                let u = (t - a - i as f64 * 0.12) / 0.9;
                if u > 0.0 && u < 1.0 {
                    l.b.ring_by(GX, y, (40.0 + 75.0 * u, 40.0 + 75.0 * u), blend(GOLD, PAPER, u), 2.0);
                }
            }
        }
        gong(&mut l.m, GX, y, sw, hot);
    }
    l.b.clear(0.0, 0.0, 160.0, 44.0);
    l.m.clear(0.0, 0.0, 160.0, 44.0);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.55, 0.0), (1.05, 1.0), (2.8, 1.0), (3.3, 0.0)]);
    let mut sq = 0.0f64;
    for a in HIT {
        let h = keys(t, &[(a - 0.3, 0.0), (a - 0.12, -26.0), (a, 20.0), (a + 0.26, 0.0)]);
        e.x -= h * 1.3;
        e.roll -= h * 0.004;
        sq = sq.max(bump(t, a - 0.02, a + 0.3));
    }
    e.open = 1.0 - 0.75 * sq;
    e.joyful(t, 3.5, 5.6, 8.0);
    let mut a = Actor::at(cx.go(k, 366.0, 300.0, 0.7, 20.0), e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        let c = keys(t, &[(0.6, -90.0), (1.05, 0.0), (2.75, 0.0), (3.15, -90.0)]);
        if c > -89.0 {
            x.with(|x| {
                x.shift(0.0, r(c));
                chef(x);
            });
        }
        if k < 0.3 || t > 3.25 {
            return;
        }
        let h: f64 = HIT.iter().map(|a| keys(t, &[(a - 0.3, 0.0), (a - 0.12, -1.0), (*a, 1.0), (a + 0.26, 0.0)])).sum();
        let (a, b) = (80.0 - 37.0 - h * 12.0, 106.0 - h * 4.0);
        x.line_by(a + 30.0, b + 14.0, a, b, 0x5E3A1A, 4.0);
        x.line_by(a + 30.0, b + 13.0, a, b - 1.0, 0xB07A40, 2.0);
        x.disc(a - 3.0, b - 2.0, 10.0, 0x5A1826);
        x.disc(a - 4.0, b - 3.0, 8.0, 0xB8324A);
        x.disc(a - 6.0, b - 5.0, 3.0, 0xE0687C);
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let w = worn(t, 0.7, if i < 3 { 5.75 } else { 5.9 }, i);
        let buzz: f64 = HIT.iter().filter(|a| t > **a).map(|a| (-(t - a) * 6.0).exp() * ((t - a) * 50.0 + n).sin()).sum();
        let hands: Art = if i < 3 {
            let late = [0.1, 0.26, 0.0][i];
            let k = keys(t, &[(0.72 + late, 0.0), (1.3 + late, 1.0), (5.8 + n * 0.1, 1.0), (6.55 + n * 0.1, 0.0)]);
            let (px, py) = [(396.0, 398.0), (306.0, 456.0), (388.0, 492.0)][i];
            q.near(cx, i, k, px, py, 0.44, 14.0, 1);
            match i {
                0 => {
                    let h: f64 = HIT.iter().map(|a| a + 0.16).chain([3.5, 3.72, 3.94, 4.7, 4.92, 5.14]).map(|a| bump(t, a - 0.13, a + 0.13)).sum();
                    q.e.open *= 1.0 - 0.45 * h;
                    q.e.x -= 6.0 * k;
                    Box::new(move |x| {
                        pan(x, 50.0, 112.0);
                        ladle(x, 33.0 + 11.0 * h, 106.0 - 3.0 * h);
                        if h > 0.7 {
                            for n in 0..4 {
                                let (s, c) = (-2.6 + n as f64 * 0.5).sin_cos();
                                x.line(48.0 + c * 18.0, 110.0 + s * 18.0, 48.0 + c * 24.0, 110.0 + s * 24.0, 0xFFE39A);
                            }
                        }
                    })
                }
                1 => {
                    let o = keys(t, &[(3.45, 0.0), (3.8, 1.0), (5.45, 1.0), (5.7, 0.0)]);
                    q.look(k * (1.0 - q.e.joy), 312.0, 520.0);
                    q.e.y *= 1.0 - 0.6 * q.e.joy;
                    let c = cx.c;
                    Box::new(move |x| cloche(x, 80.0, 124.0, o, c))
                }
                _ => {
                    q.look(k, 312.0, 488.0);
                    let u = 7.0 * (cx.c * 9.0).sin() * keys(t, &[(3.4, 0.0), (3.6, 1.0), (5.4, 1.0), (5.6, 0.0)]);
                    Box::new(move |x| {
                        x.plate(80.0, 97.0, &[(-13.0, 0.0), (13.0, 0.0), (0.0, 15.0)], &tones(c));
                        fork(x, 48.0, 100.0 - u, false);
                        fork(x, 111.0, 100.0 + u, true);
                    })
                }
            }
        } else {
            let u = 6.0 * (cx.c * 10.0 + n).sin() * (HIT.iter().map(|a| hill(t, *a, a + 0.5)).sum::<f64>() + keys(t, &[(3.5, 0.0), (3.7, 1.0), (5.6, 1.0), (5.8, 0.0)]));
            Box::new(move |x| {
                fork(x, 44.0, 84.0 - u, false);
                fork(x, 115.0, 84.0 + u, true);
            })
        };
        q.x += 2.2 * buzz;
        q.e.open *= 1.0 - 0.4 * HIT.iter().map(|a| bump(t, *a, a + 0.3)).sum::<f64>();
        let e = q.e;
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| toque(x, c));
            if w > 0.05 {
                thinned(x, w, |x| hands(x));
            }
        }));
    }
}
