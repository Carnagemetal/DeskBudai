//! Ice Cream Van: time for a break. A van drives in over the messages, jingling, and the leader builds a cone: one scoop, two,
//! five. The fifth was perhaps a mistake: it ends up on the leader's head.

use super::a04::swing;
use super::a09::tune;
use super::a09b::*;
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const ASK: f64 = 5.0;
/// The top scoop goes over.
const TIP: f64 = 5.5;
/// Where the cone is.
const CX: f64 = 131.0;
const SCOOPS: [C; 5] = [0xF7A6C0, 0xF5E6C0, 0x8A5A3C, 0x9ADCB8, 0xC6A6FF];
const PINK: C = 0xF07A9E;
const CHERRY: C = 0xE2384A;
const STALK: C = 0x6A8A3A;

pub const SCENE: Scene = Scene {
    id: "A10D",
    name: "Ice Cream Van",
    when: When::Break,
    len: |_| 8.9,
    wait: Some((4.45, 4.68)),
    read: 0.9,
    tidy: false,
    sounds: |_| {
        let mut l = tune(0.35, &[1047.0, 1319.0, 1568.0, 1319.0, 1760.0, 1568.0, 0.0, 1319.0, 1175.0, 1397.0, 1175.0, 1047.0], 0.09, 125.0, Sine);
        l.push((300.0, 110.0, 140.0, 1100.0, 0.06, Square));
        l.extend(bing_at(0.75, 740.0));
        for i in 0..5 {
            let a = scooped(i) * 1000.0;
            l.extend([(a, 400.0, 900.0 + i as f64 * 90.0, 260.0, 0.09, Sine), (a + 360.0, 260.0, 150.0, 110.0, 0.13, Sine)]);
        }
        l.push((4250.0, 1500.0, 2100.0, 80.0, 0.1, Sine));
        l.extend(pop(ASK));
        l.extend([(5200.0, 900.0, 300.0, 500.0, 0.1, Sine), (5900.0, 300.0, 120.0, 160.0, 0.2, Sine), (5920.0, 900.0, 300.0, 120.0, 0.12, Hiss)]);
        l.extend(tune(6.35, &[1047.0, 1319.0, 1568.0, 2093.0], 0.08, 120.0, Sine));
        l
    },
    sample: || Said::new("TIME FOR A BREAK", "One scoop or two?", &["Take A Break", "Not Now"], false),
    paint,
    words: |t, _, g| {
        let x = (van(t) + 54.0) * CP;
        for i in 0..4 {
            let n = i as f64;
            let y = g.place(i).1;
            g.with(|g| {
                if t < 2.0 {
                    // (squashed flat by the van)
                    let hit = ease((x - 40.0 - n * 18.0) / 190.0);
                    g.alpha(1.0 - hit * 1.05);
                    g.shift(0.0, mix(y, 498.0, hit) - 10.0 * ((hit * 1.6).min(1.0) * PI).sin());
                    g.scale(1.0 + 0.15 * hit, 1.0 - 0.72 * hit);
                    g.shift(0.0, -y);
                } else {
                    g.alpha(keys(t, &[(7.15 + n * 0.06, 0.0), (7.7 + n * 0.06, 1.0)]));
                }
                g.msg(i);
            });
        }
    },
    actor,
    team: Some(|t, cx, l| {
        crew(t, cx, l, &Crew {
            on: 0.7,
            off: 6.5,
            trip: 1.05,
            face: [true, false, false],
            go: [Go { x: CX * CP, y: 496.0, s: 0.34, from: 0.5, back: 6.2 }, Go { x: keys(t, &[(1.45, 206.0), (6.35, 206.0), (7.4, 60.0)]), y: 418.0, s: 0.3, from: 0.75, back: 6.4 }],
            does,
            hat: |x, _, c| {
                shape(x, 80.0, 66.0, &[(-21.0, 0.0), (-16.0, -14.0), (0.0, -9.0), (16.0, -14.0), (21.0, 0.0)], 0xFFFFFF);
                x.rect(60.0, 62.0, 41.0, 3.0, c);
                x.rect(79.0, 54.0, 2.0, 8.0, 0xC6CDE6);
            },
            holds,
        });
    }),
    top: Some(|t, cx, g| {
        if t > TIP && t < TIP + 0.46 {
            // the fifth scoop, on its way
            let u = (t - TIP) / 0.46;
            let (px, y) = (mix(CX - 9.0, 42.0, u), mix(100.0, 136.0, u) - 22.0 * (PI * u).sin());
            let mut x = Px::new(SW, SH);
            scoop(&mut x, px, y, SCOOPS[4], mix(1.0, 1.05, u));
            x.disc(px + 1.0, y - 9.0, 2.6, CHERRY);
            g.full(&x);
        }
        g.notice(14.0, 134.0, 420.0, shown(t, ASK), cx.press(t, ASK, ASK + 0.3));
    }),
    ..USUAL
};

/// Where the van is, in squares.
fn van(t: f64) -> f64 {
    keys(t, &[(0.3, -66.0), (1.45, 54.0), (6.35, 54.0), (7.4, -70.0)])
}
/// When scoop `i` sets off.
fn scooped(i: usize) -> f64 {
    1.95 + i as f64 * 0.42
}
/// How far scoop `i` sways: the higher, the further, and just before it falls, all to one side.
fn sway(t: f64, c: f64, i: f64) -> f64 {
    let far = (i + 1.0) * (i + 1.0);
    let calm = if t > TIP { (-(t - TIP) * 4.0).exp() } else { 1.0 };
    let over = if t > 4.9 && t < TIP + 0.3 { ease((t - 4.9) / (TIP - 4.9)) * (1.0 - ease((t - TIP) / 0.3)) } else { 0.0 };
    far * (0.13 * (c * 3.4).sin() * keys(t, &[(2.4, 0.0), (4.4, 1.0)]) * calm - 0.45 * over)
}

// ---- the park
fn park() -> Rc<Pic> {
    pic("a10d park", 160, 215, (0.0, 0.0), |x| {
        sky(x, 44, 150, &[0x6AC0F0, 0x9AD8F4, 0xC8ECF4, 0xFFF3D8]);
        cloud(x, 22.0, 100.0, 0.8, 0xFFFFFF);
        cloud(x, 104.0, 94.0, 0.6, 0xFFFFFF);
        for (px, rad) in [(4.0, 17.0), (34.0, 14.0), (66.0, 18.0), (96.0, 13.0), (122.0, 17.0), (154.0, 16.0)] {
            x.rect(px - 2.0, 140.0, 4.0, 26.0, 0x7A4E30);
            x.disc(px, 134.0, rad, 0x2F7A4A);
            x.disc(px - 2.0, 132.0, rad - 2.0, 0x4A9E58);
            x.disc(px - 5.0, 128.0, rad - 8.0, 0x7CC86A);
        }
        for j in (154..172).map(f64::from) {
            for i in (0..160).map(f64::from) {
                x.dot(i, j, [0x6AB85A, 0x7CC86A, 0x5CA850][r(rnd(i * 3.0 + j * 7.0) * 2.0) as usize]);
            }
        }
        for i in 0..20 {
            let n = i as f64;
            x.disc(rnd(n + 5.0) * 158.0, 157.0 + rnd(n + 25.0) * 12.0, 1.5, if i % 2 > 0 { 0xFFFFFF } else { 0xFFD94A });
        }
        // the road
        x.rect(0.0, 172.0, 160.0, 2.0, 0xE9E4D8);
        x.rect(0.0, 174.0, 160.0, 16.0, 0x5A5E70);
        for i in (0..90).map(f64::from) {
            x.dot(rnd(i) * 160.0, 175.0 + rnd(i + 4.0) * 14.0, 0x6E7284);
        }
        for i in (6..160).step_by(26) {
            x.rect(i as f64, 182.0, 13.0, 1.0, 0xF1E6D0);
        }
        // bunting
        for i in 0..160usize {
            let y = 90.0 + r(5.0 * ((i % 54) as f64 / 54.0 * PI).sin());
            x.dot(i as f64, y, 0xFFFFFF);
            if i % 9 == 0 {
                shape(x, i as f64 + 4.0, y + 1.0, &[(-4.0, 0.0), (4.0, 0.0), (0.0, 8.0)], [0xE2607A, 0xFFC740, 0x3E86DE, 0x40B89A][i / 9 % 4]);
            }
        }
    })
}
fn van_pic() -> Rc<Pic> {
    pic("a10d van", 120, 92, (60.0, 88.0), |x| {
        shape(x, 0.0, 0.0, &[(-50.0, -56.0), (34.0, -56.0), (44.0, -50.0), (52.0, -30.0), (54.0, -22.0), (54.0, -6.0), (-52.0, -6.0), (-52.0, -50.0)], 0xF7A6C0);
        x.rect(-52.0, -24.0, 106.0, 3.0, 0xFFFFFF);
        x.rect(-52.0, -21.0, 106.0, 12.0, PINK);
        for i in 0..15 {
            x.oval(-49.0 + i as f64 * 7.2, -20.0, 3.4, 4.0, 0xFFFFFF);
        }
        x.rect(-53.0, -9.0, 108.0, 4.0, 0x5E6680);
        shape(x, 38.0, -47.0, &[(0.0, 0.0), (5.0, 1.0), (12.0, 17.0), (0.0, 17.0)], 0x9AE0FF);
        x.rect(-50.0, -56.0, 84.0, 2.0, 0xFFE0EA);
        // the hatch
        panel(x, -27.0, -52.0, 60.0, 29.0, 0x5A2A44);
        x.rect(-25.0, -50.0, 56.0, 26.0, 0x2A1830);
        for i in 0..5 {
            x.disc(-20.0 + i as f64 * 4.0, -47.0, 1.0, 0xFFD94A);
        }
        panel(x, -30.0, -25.0, 66.0, 4.0, 0xF2F5FA);
        for q in WHEELS {
            x.disc(q, -7.0, 9.5, 0x5A2A44);
            x.disc(q, -7.0, 8.0, 0x1B1D27);
            x.disc(q, -7.0, 4.4, 0xFFFFFF);
            x.disc(q, -7.0, 2.0, PINK);
        }
        x.rect(51.0, -18.0, 4.0, 5.0, 0xFFE98A);
        // the great big cone on the roof
        shape(x, -41.0, -56.0, &[(-6.0, -14.0), (6.0, -14.0), (1.0, 0.0), (-1.0, 0.0)], 0xD99A4A);
        x.disc(-41.0, -73.0, 8.0, 0xF5E6C0);
        x.disc(-43.0, -75.0, 4.0, 0xFFFFFF);
        x.disc(-41.0, -82.0, 2.4, CHERRY);
    })
}
const WHEELS: [f64; 2] = [-32.0, 34.0];
fn awning(x: &mut Px, px: f64, y: f64) {
    for i in 0..64 {
        for j in 0..10 {
            let up = if j > 7 && i % 8 > 5 { 1.0 } else { 0.0 };
            x.dot(px - 29.0 + i as f64, y - 60.0 + j as f64 - up, dark(0x40B8A8, if i / 8 % 2 > 0 { 0.225 } else { j as f64 * 0.025 }));
        }
    }
    x.rect(px - 29.0, y - 60.0, 64.0, 1.0, 0xFFFFFF);
}
fn cone(x: &mut Px, px: f64, y: f64) {
    shape(x, px, y, &[(-9.0, -25.0), (9.0, -25.0), (1.0, 0.0), (-1.0, 0.0)], 0xE0A456);
    for j in 0..25i32 {
        for i in -9..9i32 {
            if ((i + j) % 6 == 0 || (i - j + 60) % 6 == 0) && (i.abs() as f64) < 9.0 * j as f64 / 25.0 {
                x.dot(px + i as f64, y - j as f64, 0xA86A2A);
            }
        }
    }
    x.rect(px - 10.0, y - 27.0, 20.0, 3.0, 0xF0BC7A);
}
/// A scoop of this colour, so big.
fn scoop(x: &mut Px, px: f64, y: f64, c: C, s: f64) {
    let t = tones(c);
    x.oval(px, y, 9.0 * s, 7.6 * s, t[1]);
    x.oval(px - 0.6, y - 0.8, 8.0 * s, 6.6 * s, c);
    x.oval(px - 3.0, y - 3.0, 3.0 * s, 2.0 * s, t[3]);
    for i in -3..4i32 {
        x.disc(px + i as f64 * 2.6 * s, y + 5.0 * s + (i % 2) as f64, 1.7 * s, c);
    }
    for i in (0..5).map(f64::from) {
        x.dot(px - 5.0 + rnd(i) * 10.0, y - 4.0 + rnd(i + 8.0) * 7.0, t[4]);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.15, 0.0), (0.8, 1.0), (6.95, 1.0), (7.5, 0.0)]);
    if on <= 0.0 {
        return;
    }
    l.b.stamp(&park(), 0.0, 0.0);
    chat_rows(&mut l.b);
    l.b.thin(on);
    let (m, x) = (&mut l.m, van(t));
    let moving = !(1.4..=6.4).contains(&t);
    let rattle = if moving { (t * 19.0).sin().abs() * 1.6 } else if t > scooped(0) - 0.1 && t < 4.0 { 0.8 * (t * 7.5).sin().abs() } else { 0.0 };
    m.stamp(&van_pic(), x, 190.0 - rattle);
    let (s, c) = (x * 0.12).sin_cos();
    for q in WHEELS {
        m.line(x + q - 4.0 * c, 183.0 - 4.0 * s, x + q + 4.0 * c, 183.0 + 4.0 * s, 0xC6CDE6);
    }
    awning(m, x, 190.0 - rattle);
    for i in (0..4).map(f64::from) {
        if moving {
            let u = (t * 2.0 + i / 4.0) % 1.0;
            m.disc(x - 54.0 - u * 12.0 * if t < 2.0 { 1.0 } else { -9.0 }, 184.0 - u * 7.0, 2.0 + 2.0 * u, 0xE8EEF6);
        }
        if !(2.0..=6.3).contains(&t) {
            // its tune
            let u = (t * 0.9 + i / 4.0) % 1.0;
            let (px, y) = (x - 20.0 + i * 14.0 + 4.0 * (u * 8.0).sin(), 112.0 - u * 24.0);
            m.rect(px, y, 1.0, 6.0, PURPLE);
            m.rect(px - 2.0, y + 5.0, 3.0, 2.0, PURPLE);
            m.rect(px, y, 3.0, 1.0, PURPLE);
        }
    }
    let k = keys(t, &[(1.35, 0.0), (1.75, 1.0), (6.7, 1.0), (7.05, 0.0)]);
    if k > 0.0 {
        thinned(m, k, |x| ice_cream(x, t, cx));
    }
    m.clear(0.0, 0.0, 160.0, 44.0);
    m.clear(0.0, 192.0, 160.0, 30.0);
    if t > 7.35 {
        m.thin(on);
    }
}
/// The cone and all that's on it. With nobody there to hold it, it has a stand.
fn ice_cream(x: &mut Px, t: f64, cx: &Cx) {
    if cx.others() == 0 {
        for q in [-1.0, 1.0] {
            x.line_by(CX + q * 5.0, 168.0, CX + q * 9.0, 188.0, 0x5E6680, 2.0);
        }
        x.rect(CX - 7.0, 167.0, 15.0, 2.0, 0x8A93A8);
    }
    cone(x, CX, 166.0);
    for (i, col) in SCOOPS.into_iter().enumerate() {
        let u = (t - scooped(i)) / 0.4;
        if u < 0.0 || i == 4 && t > TIP {
            continue;
        }
        let y = 134.0 - i as f64 * 8.6;
        if u < 1.0 {
            scoop(x, mix(58.0, CX, u), mix(146.0, y, u) - 26.0 * (PI * u).sin(), col, mix(0.6, 1.0, u));
        } else {
            scoop(x, CX + sway(t, cx.c, i as f64), y + 1.5 * swing(u, 1.0, 3.0, 9.0), col, 1.0);
        }
    }
    if t > 4.15 && t < TIP {
        let (px, up) = (CX + sway(t, cx.c, 4.6), 1.0 - cl((t - 4.15) / 0.25));
        x.rect(px, 88.0 - 10.0 * up, 1.0, 4.0, STALK);
        x.disc(px, 92.0 - 12.0 * up, 2.6, CHERRY);
    }
}

// ---- everybody
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (h, x) = (cx.home, (van(t) - 12.0).max(24.0) * CP);
    let (k, back) = (keys(t, &[(0.3, 0.0), (1.5, 1.0)]), keys(t, &[(6.45, 0.0), (7.7, 1.0)]));
    let from = |home: f64, there: f64| mix(mix(home, there, k), home, back);
    let p = Spot { x: if back > 0.0 { mix(42.0 * CP, h.x, back) } else { mix(h.x, x, k) }, y: from(h.y, 416.0), s: from(h.s, 0.44) };
    let mut e = EYES;
    for i in 0..5 {
        let n = bump(t, scooped(i) - 0.18, scooped(i) + 0.16);
        e.y -= 9.0 * n;
        e.x += 6.0 * n;
    }
    see(&mut e, p, (366.0, 300.0), keys(t, &[(2.4, 0.0), (2.6, 1.0), (5.6, 1.0), (5.75, 0.0)]) * 0.8);
    gasp(&mut e, keys(t, &[(4.9, 0.0), (5.2, 1.0), (5.85, 1.0), (5.95, 0.0)]));
    // (it lands)
    if t > 5.95 {
        e.y += 7.0 * (-(t - 5.95) * 6.0).exp() * ((t - 5.95) * 20.0).cos();
    }
    e.y -= 6.0 * keys(t, &[(6.0, 0.0), (6.15, 1.0), (6.4, 1.0), (6.55, 0.0)]);
    e.blink(t, 6.05);
    e.blink(t, 1.8);
    super::a04::idle(&mut e, t, cx, 4.68, 1.3);
    e.joyful(t, 3.2, 3.7, 3.0);
    e.joyful(t, 6.75, 7.9, 4.0);
    let w = dressed(t, 1.25, 6.75, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| {
            shape(x, 80.0, 66.0, &[(-23.0, 0.0), (-17.0, -15.0), (0.0, -9.0), (17.0, -15.0), (23.0, 0.0)], 0xFFFFFF);
            x.rect(58.0, 62.0, 45.0, 4.0, PINK);
            x.rect(79.0, 53.0, 2.0, 9.0, 0xC6CDE6);
        });
        if t > TIP + 0.4 {
            don_from(x, &e, dressed(t, 5.6, 6.75, 0), 0.0, |x| {
                scoop(x, 80.0, 46.0, SCOOPS[4], 2.1);
                x.disc(80.0, 28.0, 5.0, CHERRY);
                x.disc(78.0, 26.0, 1.6, 0xFFFFFF);
                x.line_by(80.0, 24.0, 84.0, 17.0, STALK, 2.0);
                for i in 0..4 {
                    x.oval(66.0 + i as f64 * 9.0, 57.0 + (i % 2) as f64 * 3.0, 3.0, 5.0, SCOOPS[4]);
                }
            });
        }
    }));
    a
}
/// The second hands out two of the scoops.
fn hands_out(t: f64) -> f64 {
    [1, 3].map(|i| bump(t, scooped(i) - 0.2, scooped(i) + 0.1)).iter().sum()
}
fn licks(t: f64, c: f64, i: usize) -> f64 {
    (c * 6.0 + i as f64).sin().max(0.0) * keys(t, &[(2.0, 0.0), (2.3, 1.0), (5.4, 1.0), (5.6, 0.0)])
}
/// The first holds the cone, the second helps, and the rest have one of their own.
fn does(q: &mut Actor, i: usize, k: f64, t: f64, c: f64) {
    let p = Spot { x: q.x, y: q.y, s: q.s };
    match i {
        0 => {
            see(&mut q.e, Spot { y: p.y + 60.0, ..p }, (p.x, 340.0), k * keys(t, &[(1.9, 0.0), (2.1, 1.0), (6.2, 1.0), (6.4, 0.0)]));
            gasp(&mut q.e, bump(t, 4.7, 6.0));
            q.y += 3.0 * k * (0..5).map(|i| bump(t, scooped(i) + 0.36, scooped(i) + 0.6)).sum::<f64>();
            q.e.joyful(t, 6.1, 6.8, 5.0);
            q.x += k * sway(t, c, 1.6) * 1.5;
        }
        1 => {
            q.e.y -= 6.0 * hands_out(t);
            see(&mut q.e, p, (366.0, 320.0), k * keys(t, &[(2.0, 0.0), (2.2, 1.0), (5.8, 1.0), (5.9, 0.0)]));
            see(&mut q.e, p, (120.0, 380.0), k * keys(t, &[(5.95, 0.0), (6.1, 1.0), (6.4, 1.0), (6.5, 0.0)]));
            q.e.joyful(t, 6.1, 6.8, 4.0);
        }
        _ => {
            q.e.y += 4.0 * licks(t, c, i);
            gasp(&mut q.e, bump(t, 5.4, 6.1));
            q.e.joyful(t, 6.1, 6.9, 5.0);
        }
    }
}
fn holds(x: &mut Px, h: &Hold) {
    match h.i {
        0 => {
            hand(x, 73.0, 62.0, SKIN);
            hand(x, 87.0, 62.0, SKIN);
        }
        1 => {
            let up = 18.0 * hands_out(h.t);
            x.line_by(112.0, 104.0, 120.0, 92.0 - up, 0xC6CDE6, 2.0);
            x.oval(121.0, 90.0 - up, 5.0, 4.0, 0x8A93A8);
            hand(x, 112.0, 104.0, SKIN);
        }
        i => {
            let l = 3.0 * licks(h.t, h.c, i);
            shape(x, 107.0, 118.0 - l, &[(-7.0, -18.0), (7.0, -18.0), (1.0, 0.0), (-1.0, 0.0)], 0xE0A456);
            x.disc(107.0, 96.0 - l, 9.0, dark(h.col, 0.2));
            x.disc(106.0, 95.0 - l, 8.0, light(h.col, 0.25));
            hand(x, 107.0, 108.0 - l, SKIN);
        }
    }
}
