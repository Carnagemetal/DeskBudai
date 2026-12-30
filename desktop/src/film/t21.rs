//! Attic Box: an old chat is opened. By torchlight the leader finds a dusty trunk, and the old messages fly out of it as photos.
//! One wasn't meant to be seen. Then all the dust makes the leader sneeze, and the attic is gone.

use super::a09::path;
use super::bits::*;
use super::t01::{SKIN, chat_only, tune, upto};
use super::t17::{Clad, Out, block, clad, gasp, hand, plate, see, wood};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{Al, Eye2, GOLD};
use crate::spring::Eyes;

/// The trunk opens, each message flies out, then the other photo; the sneeze. And where the trunk stands.
const OPEN: f64 = 2.25;
const FLY: [f64; 4] = [2.75, 3.2, 4.75, 5.15];
const BABY: f64 = 3.65;
const CHOO: f64 = 6.35;
const TRUNK: (f64, f64) = (46.0, 187.0);
const BEAM: C = 0x4A3A3E;
const WARM: C = 0xFFE0A0;

pub const SCENE: Scene = Scene {
    id: "T21",
    name: "Attic Box",
    when: When::Old,
    len: |_| 9.0,
    sounds: |_| {
        let mut l = vec![(400.0, 120.0, 90.0, 600.0, 0.06, Sine), (1550.0, 300.0, 260.0, 90.0, 0.1, Square), (1700.0, 300.0, 260.0, 90.0, 0.1, Square), (OPEN * 1000.0, 180.0, 420.0, 420.0, 0.13, Square), (OPEN * 1000.0 + 250.0, 700.0, 250.0, 500.0, 0.12, Hiss)];
        l.extend(FLY.iter().flat_map(|a| [(a * 1000.0, 500.0, 1500.0, 420.0, 0.09, Hiss), (a * 1000.0 + 720.0, 880.0, 1100.0, 90.0, 0.09, Sine)]));
        l.push((BABY * 1000.0, 700.0, 1300.0, 200.0, 0.09, Sine));
        l.extend(tune(4.0, &[784.0, 659.0, 784.0, 659.0], 0.07, 110.0, Square));
        l.extend([(4480.0, 1500.0, 500.0, 180.0, 0.13, Hiss), (5850.0, 400.0, 700.0, 300.0, 0.08, Sine), (6080.0, 500.0, 900.0, 240.0, 0.09, Sine), (CHOO * 1000.0, 1400.0, 200.0, 420.0, 0.3, Hiss), (CHOO * 1000.0, 300.0, 90.0, 260.0, 0.2, Square)]);
        l.extend(bing(7.7));
        l
    },
    paint,
    words,
    actor,
    team: Some(team),
    shake: |t| jolt(t, CHOO, 4.0, 7.0),
    ..USUAL
};

// ------------------------------------------------------------------------------ the photos ---

fn words(t: f64, _: &Cx, g: &mut G) {
    for (i, a) in FLY.iter().enumerate() {
        let k = keys(t, &[(*a, 0.0), (a + 0.75, 1.0)]);
        if k <= 0.0 || !g.has(i) {
            continue;
        }
        g.with(|g| {
            if k < 1.0 {
                photo(g, i, k);
            } else {
                if t > CHOO {
                    g.shift(-7.0 * (-(t - CHOO) * 5.0).exp() * ((t - CHOO) * 30.0 + i as f64).sin(), 0.0);
                }
                g.msg(i);
            }
        });
    }
    // the one that nobody was meant to see: it's pulled away
    let (k, hides) = (keys(t, &[(BABY, 0.0), (BABY + 0.4, 1.0)]), keys(t, &[(4.42, 0.0), (4.72, 1.0)]));
    if k > 0.0 && hides < 1.0 {
        g.with(|g| {
            g.shift(mix(mix(TRUNK.0 * CP, 190.0, k), 372.0, hides), mix(mix(430.0, 372.0, k), 460.0, hides));
            g.turn(-0.5 * (1.0 - k) + 0.06 + 0.5 * hides);
            let s = mix(0.15, 1.0, k) * (1.0 - 0.75 * hides);
            g.scale(s, s);
            baby(g, t);
        });
    }
}
/// A message as a photo on its way out of the trunk; it's only a message again as it lands.
fn photo(g: &mut G, i: usize, k: f64) {
    let (_, y, _, h) = g.place(i);
    let h = h.min(CHAT[i].h);
    let (mid, s) = (y + h / 2.0, mix(0.22, 1.0, k));
    let paper = 1.0 - ease((k - 0.72) / 0.28);
    g.shift(mix(TRUNK.0 * CP, 224.0, k), mix(430.0, mid, k) - 90.0 * (PI * k).sin());
    g.turn((1.0 - k) * -1.1 + 0.25 * (k * 9.0).sin() * (1.0 - k));
    g.scale(s, s);
    g.with(|g| {
        g.alpha(paper);
        g.round(-222.0, -h / 2.0 - 14.0, 444.0, h + 34.0, 4.0, Some(0xEFE6D0), Some((0x8A7A5A, 1.0)));
        g.round(-210.0, -h / 2.0 - 4.0, 420.0, h + 8.0, 2.0, Some(0x4A3626), None);
    });
    g.shift(-224.0, -mid);
    g.msg(i);
    g.alpha(0.35 * paper);
    g.rect(14.0, y - 4.0, 420.0, h + 8.0, 0xC9862E);
}
/// The leader when it was very small, in a bonnet, drawn about nought.
fn baby(g: &mut G, t: f64) {
    g.round(-84.0, -72.0, 168.0, 156.0, 4.0, Some(0xEFE6D0), Some((0x8A7A5A, 1.5)));
    g.round(-74.0, -62.0, 148.0, 112.0, 2.0, Some(0x7A5A3E), None);
    let pool: Vec<_> = (0..60).map(|i| (i as f64 / 60.0 * TAU).sin_cos()).map(|(s, c)| (c * 62.0, (20.0 + s * 62.0).min(50.0))).collect();
    g.poly(&pool, 0x8E6C4C);
    g.with(|g| {
        g.shift(0.0, -6.0);
        g.scale(0.62, 0.62);
        g.shift(-125.0, -107.5);
        let mut e = EYES;
        e.blink(t, 4.15);
        g.p.eyes(&Eyes { theme: 2, col: (0xF6, 0xF6, 0xF8), upright: false }, &Eye2 { open: e.open as f32, ..crate::grp::update::pen::REST });
    });
    let bonnet = pic("t21 bonnet", 160, 160, (0.0, 0.0), |x| {
        for i in upto(33.75) {
            let (s, c) = (2.7 + i * 0.12).sin_cos();
            x.disc(80.0 + c * 27.0, 82.0 + s * 27.0, 5.0, 0xF5E6D6);
        }
        for i in upto(15.2) {
            let (s, c) = (2.8 + i * 0.25).sin_cos();
            x.disc(80.0 + c * 30.0, 82.0 + s * 30.0, 2.0, 0xFFFFFF);
        }
        x.oval(80.0, 103.0, 8.0, 5.0, 0xF2A0B4);
        x.oval(80.0, 102.0, 4.0, 3.0, 0xFFD9E0);
        x.ring(80.0, 108.0, 4.0, 0xF2C45E);
        // (nothing over the photo's edge)
        x.clear(0.0, 0.0, 160.0, 51.0);
        x.clear(0.0, 109.0, 160.0, 51.0);
    });
    g.px(&bonnet.px, -155.0, -161.0, 310.0 / 160.0);
    g.text("Me, One Day Old", 0.0, 72.0, true, 14.0, 0x5A4430, Al::Mid);
}

// ------------------------------------------------------------------------------- the attic ---

/// The roof's beams, a round window with the moon, a dressmaker's dummy and a gramophone in the gloom, and cobwebs.
fn attic() -> std::rc::Rc<Pic> {
    pic("t21 attic", 160, 150, (0.0, 0.0), |x| {
        const LIT: C = 0x6A5450;
        const NIGHT: C = 0x25356A;
        const SHADE: C = 0x15111C;
        wood(x, 0.0, 0.0, 160.0, 150.0, 0x2C2430, 11.0);
        for j in (0..118).map(f64::from) {
            let a = 62.0 - j * 0.62;
            if a > 0.0 {
                x.rect(0.0, j, a, 1.0, 0x1D1826);
                x.rect(160.0 - a, j, a, 1.0, 0x1D1826);
            }
            x.rect(a - 1.0, j, 5.0, 1.0, BEAM);
            x.dot(a - 1.0, j, LIT);
            x.rect(156.0 - a, j, 5.0, 1.0, BEAM);
            x.dot(156.0 - a, j, LIT);
        }
        for (y, h, c) in [(16.0, 5.0, BEAM), (16.0, 1.0, LIT), (21.0, 1.0, SHADE), (126.0, 24.0, 0x3E3032)] {
            x.rect(0.0, y, 160.0, h, c);
        }
        for i in (0..160).step_by(20) {
            x.rect(i as f64, 126.0, 1.0, 24.0, 0x241A1E);
        }
        x.rect(0.0, 126.0, 160.0, 1.0, 0x5E4A48);
        for (a, b, rad, c) in [(122.0, 46.0, 17.0, SHADE), (122.0, 46.0, 15.0, LIT), (122.0, 46.0, 13.0, NIGHT), (126.0, 43.0, 6.0, 0xF2EFD0), (129.0, 41.0, 5.0, NIGHT)] {
            x.disc(a, b, rad, c);
        }
        for (a, b) in [(115.0, 40.0), (117.0, 52.0), (127.0, 55.0)] {
            x.dot(a, b, 0xFFFFFF);
        }
        x.rect(121.0, 33.0, 2.0, 26.0, LIT);
        x.rect(109.0, 45.0, 26.0, 2.0, LIT);
        plate(x, 142.0, 100.0, &[(-9.0, -26.0), (9.0, -26.0), (7.0, -12.0), (11.0, 0.0), (-11.0, 0.0), (-7.0, -12.0)], 0x5A4A5E);
        x.rect(141.0, 100.0, 3.0, 26.0, 0x3E3032);
        x.rect(135.0, 124.0, 15.0, 3.0, 0x3E3032);
        x.disc(142.0, 72.0, 3.0, 0x7A6A7E);
        block(x, 96.0, 112.0, 24.0, 14.0, 0x4A3430);
        plate(x, 112.0, 112.0, &[(-3.0, 0.0), (-6.0, -12.0), (-22.0, -26.0), (2.0, -30.0), (2.0, -12.0), (3.0, 0.0)], 0x7A6238);
        for (px, side) in [(0.0, 1.0), (160.0, -1.0)] {
            for rad in (1..5).map(f64::from) {
                for n in (0..32).map(|n| n as f64 * 0.05) {
                    let far = rad * 9.0 * (1.0 - 0.12 * (n * 8.0).sin().powi(2));
                    x.dot(px + side * n.cos() * far, 22.0 + n.sin() * far, 0x8A8296);
                }
            }
            for k in (0..4).map(f64::from) {
                let (s, c) = (0.2 + k * 0.4).sin_cos();
                x.line(px, 22.0, px + side * c * 36.0, 22.0 + s * 36.0, 0x6A6278);
            }
        }
    })
}
/// It rattles, opens, lights up, and falls shut at the sneeze.
fn trunk(b: &mut Px, t: f64) {
    const LEATHER: C = 0x8A4A30;
    let open = keys(t, &[(OPEN, 0.0), (OPEN + 0.4, 1.0), (CHOO + 0.05, 1.0), (CHOO + 0.2, 0.0)]);
    let rattle = 1.4 * (t * 55.0).sin() * keys(t, &[(1.55, 0.0), (1.7, 1.0), (1.9, 1.0), (2.0, 0.0)]);
    let (x, y) = (TRUNK.0 + r(rattle), TRUNK.1);
    if open > 0.1 {
        let a = open * 15.0;
        plate(b, x, y - 21.0, &[(-36.0, 0.0), (36.0, 0.0), (32.0, -a), (-32.0, -a)], 0x6E3A2A);
        plate(b, x, y - 21.0, &[(-31.0, -1.0), (31.0, -1.0), (28.0, 3.0 - a), (-28.0, 3.0 - a)], 0xB08A6A);
        b.glow(x, y - 24.0, 26, WARM, 0.35 * open);
    } else {
        plate(b, x, y - 20.0, &[(-36.0, 0.0), (-35.0, -7.0), (-28.0, -10.0), (28.0, -10.0), (35.0, -7.0), (36.0, 0.0)], LEATHER);
    }
    block(b, x - 36.0, y - 21.0, 72.0, 22.0, LEATHER);
    for q in [-28.0, 0.0, 24.0] {
        b.rect(x + q, y - 21.0, 5.0, 22.0, 0xC9962E);
        b.rect(x + q, y - 21.0, 1.0, 22.0, 0xFFE291);
        b.rect(x + q + 4.0, y - 21.0, 1.0, 22.0, 0x7A560E);
    }
    b.rect(x - 36.0, y - 6.0, 72.0, 2.0, 0x5A2A1C);
    block(b, x - 4.0, y - 20.0, 13.0, 9.0, 0xE0B040);
    b.disc(x + 2.0, y - 16.0, 1.6, 0x3A2410);
    block(b, x - 24.0, y - 16.0, 16.0, 8.0, 0xD9CDB0);
    b.rect(x - 22.0, y - 14.0, 11.0, 1.0, 0x8A7A5A);
    b.rect(x - 22.0, y - 12.0, 7.0, 1.0, 0x8A7A5A);
}
/// The torch: a warm patch that looks for the trunk, and its beam.
fn torchlight(b: &mut Px, t: f64) {
    let k = keys(t, &[(1.05, 0.0), (1.25, 1.0), (6.0, 1.0), (6.3, 0.0)]);
    if k <= 0.0 {
        return;
    }
    let (x, y) = (keys(t, &[(1.0, 120.0), (1.45, 70.0), (1.6, TRUNK.0)]), keys(t, &[(1.0, 80.0), (1.45, 130.0), (1.6, 160.0)]));
    b.glow(x, y, 46, 0xD9A860, 0.45 * k);
    for i in 0..60 {
        let u = i as f64 / 60.0;
        let w = 2.0 + u * 24.0;
        for q in upto(w).map(|q| q * 2.0 - w) {
            if (bay(i, r(q + 40.0) as i32) + 0.5) / 16.0 < 0.2 * k {
                b.dot(mix(112.0, x, u), mix(146.0, y, u) + q, WARM);
            }
        }
    }
}
/// It lets itself down to look.
fn spider(m: &mut Px, t: f64) {
    const LEGS: C = 0x1A1420;
    if t <= 2.9 || t >= 5.6 {
        return;
    }
    let y = keys(t, &[(2.9, 44.0), (3.9, 76.0), (4.9, 76.0), (5.6, 44.0)]);
    m.line(147.0, 44.0, 147.0, y, 0xA8A0B8);
    m.disc(147.0, y + 3.0, 4.0, LEGS);
    m.disc(146.0, y + 2.0, 2.4, 0x4A3E5A);
    for s in [-1.0, 1.0] {
        for q in (0..3).map(f64::from) {
            m.line(147.0 + s * 3.0, y + 2.0 + q * 2.0, 147.0 + s * (8.0 + q % 2.0), y - 1.0 + q * 4.0 + (t * 8.0 + q).sin(), LEGS);
        }
    }
    m.rect(145.0, y + 3.0, 2.0, 2.0, 0xFFFFFF);
    m.rect(148.0, y + 3.0, 2.0, 2.0, 0xFFFFFF);
}
/// It hangs in the air, comes out of the trunk, and is blown everywhere by the sneeze.
fn dust(m: &mut Px, t: f64) {
    for i in 0..34 {
        let n = i as f64;
        if i < 16 {
            m.dot(rnd(n + 4.0) * 160.0, 44.0 + (t * 0.07 + rnd(n)) % 1.0 * 140.0, 0x8A7E8E);
        }
        let v = (t - OPEN - 0.1 - rnd(n) * 0.4) / 1.1;
        if v > 0.0 && v < 1.0 {
            m.disc(TRUNK.0 + (rnd(n + 9.0) - 0.5) * (40.0 + 60.0 * v), TRUNK.1 - 34.0 - 50.0 * v * rnd(n + 30.0), (1.0 + 4.0 * v) * (1.0 - v), if i % 2 == 1 { 0xB9AC98 } else { 0x8E8478 });
        }
    }
    for i in (0..60).filter(|_| t > CHOO && t < CHOO + 0.7) {
        let n = i as f64;
        let v = (t - CHOO - rnd(n) * 0.12) / 0.55;
        if v > 0.0 && v < 1.0 {
            m.disc(125.0 - v * 170.0 * (0.4 + 0.6 * rnd(n + 3.0)), 148.0 + (rnd(n + 8.0) - 0.6) * 130.0 * v, (1.5 + 4.5 * v) * (1.0 - v * 0.8), if i % 3 > 0 { 0xD9CDB8 } else { 0xFFFFFF });
        }
    }
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.35, 0.0), (1.1, 1.0), (CHOO + 0.02, 1.0), (CHOO + 0.6, 0.0)]);
    if on <= 0.0 {
        return;
    }
    l.b.stamp(&attic(), 0.0, 42.0);
    torchlight(&mut l.b, t);
    trunk(&mut l.b, t);
    spider(&mut l.m, t);
    dust(&mut l.m, t);
    chat_only(l);
    l.b.thin(on);
    l.m.thin(on);
}

// ------------------------------------------------------------------------------- everybody ---

/// A spotted scarf tied round the head.
fn headscarf(x: &mut Px, c: C) {
    plate(x, 80.0, 67.0, &[(-20.0, 0.0), (-19.0, -10.0), (-10.0, -17.0), (10.0, -17.0), (19.0, -10.0), (20.0, 0.0)], c);
    for (a, b) in [(-12.0, -4.0), (-6.0, -11.0), (0.0, -4.0), (6.0, -11.0), (12.0, -4.0)] {
        x.rect(79.0 + a, 66.0 + b, 2.0, 2.0, 0xFFFFFF);
    }
    plate(x, 84.0, 51.0, &[(-2.0, 0.0), (-10.0, -7.0), (-4.0, -9.0), (0.0, -3.0)], c);
    plate(x, 84.0, 51.0, &[(0.0, 0.0), (8.0, -8.0), (11.0, -3.0), (3.0, 2.0)], c);
    x.disc(84.0, 51.0, 2.4, light(c, 0.3));
}
/// An old lampshade.
fn lampshade(x: &mut Px, c: C) {
    plate(x, 80.0, 68.0, &[(-22.0, 0.0), (-12.0, -22.0), (12.0, -22.0), (22.0, 0.0)], blend(0xE8C890, c, 0.35));
    for i in (-20..21).step_by(4) {
        x.rect(80.0 + i as f64, 68.0, 2.0, 3.0, GOLD);
    }
    x.rect(68.0, 46.0, 24.0, 1.0, 0xFFFFFF);
}
fn torch(x: &mut Px) {
    block(x, 46.0, 101.0, 18.0, 7.0, 0xD8434E);
    plate(x, 46.0, 104.0, &[(0.0, -5.0), (-9.0, -8.0), (-9.0, 8.0), (0.0, 5.0)], 0xA3A9BC);
    x.rect(35.0, 97.0, 2.0, 15.0, 0xFFF6C8);
    hand(x, 58.0, 107.0, SKIN);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let there = Spot { x: 352.0, y: 432.0, s: 0.6 };
    let mut p = path(t, &[(0.45, cx.home), (1.45, there), (7.0, there), (8.05, cx.home)]);
    p.x += keys(t, &[(4.36, 0.0), (4.55, -46.0), (4.8, 0.0)]);
    see(&mut e, (p.x, p.y), (TRUNK.0 * CP, 440.0), 0.9 * keys(t, &[(1.4, 0.0), (1.6, 1.0), (3.6, 1.0), (3.75, 0.0)]));
    see(&mut e, (p.x, p.y), (190.0, 360.0), keys(t, &[(3.7, 0.0), (3.9, 1.0), (4.4, 1.0), (4.7, 0.0)]));
    gasp(&mut e, keys(t, &[(4.0, 0.0), (4.12, 1.0), (4.45, 1.0), (4.6, 0.0)]));
    let away = keys(t, &[(4.7, 0.0), (4.85, 1.0), (5.1, 1.0), (5.3, 0.0)]);
    e.x += 13.0 * away;
    e.y -= 9.0 * away;
    let ah = keys(t, &[(5.8, 0.0), (6.0, 0.6), (6.1, 0.45), (CHOO - 0.05, 1.0), (CHOO, 1.0), (CHOO + 0.06, 0.0)]);
    let choo = bump(t, CHOO - 0.05, CHOO + 0.35);
    e.open *= 1.0 - 0.55 * ah;
    if t > CHOO - 0.04 && t < CHOO + 0.4 {
        e.strain = 1.0;
    }
    e.y += 17.0 * choo - 13.0 * ah;
    e.x -= 12.0 * choo;
    e.blink(t, 2.6);
    e.joyful(t, 6.95, 8.0, 6.0);
    let (w, lit) = (clad(t, 1.0, 6.95, 0), clad(t, 1.0, 5.7, 0));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| headscarf(x, 0x5C6BC0));
        if lit > 0.0 {
            thinned(x, lit, torch);
        }
        // (it blushes)
        if t > 4.0 && t < 4.9 {
            for s in [-1.0, 1.0] {
                for i in 0..4 {
                    x.rect(76.0 + s * 23.0 + i as f64 * 2.0, 95.0 + (i % 2) as f64, 1.0, 2.0, 0xFF8FA8);
                }
            }
        }
    }));
    a
}
/// One looks into the trunk, one is caught in a cobweb, and the rest have feather dusters.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let out = match i {
            0 => Some(Out { x: 44.0, y: keys(t, &[(1.5, 440.0), (2.3, 440.0), (2.6, 412.0), (4.9, 412.0), (5.3, 440.0)]), s: 0.34, from: 0.95, till: 6.7, long: 1.25, right: true }),
            1 => Some(Out { x: 262.0, y: 496.0, s: 0.34, from: 0.9, till: 6.6, long: 1.25, right: false }),
            _ => None,
        };
        let k = out.map_or(0.0, |o| o.send(q, cx, i, t));
        match i {
            0 => {
                q.e.y -= 5.0 * k * keys(t, &[(2.2, 0.0), (2.4, 1.0), (2.6, 1.0), (2.8, 0.0)]);
                see(&mut q.e, (q.x, q.y), (190.0, 380.0), k * keys(t, &[(2.7, 0.0), (2.9, 1.0), (5.8, 1.0), (6.0, 0.0)]));
                q.e.joyful(t, 4.0, 4.6, 8.0);
                gasp(&mut q.e, bump(t, CHOO, CHOO + 0.4));
            }
            1 => {
                q.e.y -= 5.0 * k;
                q.e.x += k * 6.0 * (t * 3.0).sin();
                q.e.joyful(t, 4.0, 4.6, 8.0);
            }
            _ => {
                q.e.joyful(t, 4.0, 4.65, 8.0);
                gasp(&mut q.e, 0.8 * bump(t, CHOO, CHOO + 0.4));
            }
        }
        let hat = move |x: &mut Px| if i % 2 == 1 { lampshade(x, c) } else { headscarf(x, c) };
        Clad { on: 0.8, off: 6.6, face: None }.wear(q, i, t, out, hat, move |x| match i {
            0 => {
                if t > 2.3 && t < 6.3 {
                    hand(x, 62.0, 104.0, SKIN);
                    hand(x, 98.0, 104.0, SKIN);
                }
            }
            1 => webbed(x, t, c),
            _ => {
                let s = 5.0 * (t * 6.0 + n).sin();
                duster(x, (107.0, 107.0), (108.0 + s * 0.5, 90.0), (108.0 + s * 0.6, 86.0), (8.0, 9.0, 3.0), c);
            }
        });
    }
}
/// A feather duster: its handle, from and to, the middle of its feathers, and how far they go.
fn duster(x: &mut Px, a: (f64, f64), b: (f64, f64), at: (f64, f64), (w, h, rad): (f64, f64, f64), c: C) {
    x.line_by(a.0, a.1, b.0, b.1, 0x8A5A30, 2.0);
    for i in 0..8 {
        let n = i as f64;
        x.disc(at.0 + (rnd(n) - 0.5) * w, at.1 + (rnd(n + 3.0) - 0.5) * h, rad, if i % 2 == 1 { c } else { light(c, 0.35) });
    }
}
fn webbed(x: &mut Px, t: f64, c: C) {
    const WEB: C = 0xCFC8DC;
    for rad in (1..4).map(f64::from) {
        for n in (0..32).map(|n| 0.2 + n as f64 * 0.09).filter(|n| *n < 3.0) {
            x.dot(80.0 + n.cos() * rad * 9.0, 90.0 + n.sin() * rad * 7.0 + 1.5 * (n * 9.0).sin(), WEB);
        }
    }
    for n in (0..5).map(|n| 0.3 + n as f64 * 0.55) {
        x.line(80.0, 90.0, 80.0 + n.cos() * 30.0, 90.0 + n.sin() * 23.0, WEB);
    }
    let s = 5.6 * (t * 7.0).sin();
    duster(x, (108.0, 104.0), (112.0 + s, 82.0), (112.0 + s, 78.0), (9.0, 10.0, 3.4), c);
}
