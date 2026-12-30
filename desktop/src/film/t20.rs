//! The Big Dig: an old chat is opened. Its messages are buried in the sand, and the leader brushes them free, row by row. One is
//! a bone, and it has an owner, who wants it back. One of the others digs, one has a metal detector, and the rest use sieves.

use super::bits::*;
use super::t01::{SKIN, chat_only, tune};
use super::t17::{Clad, DUSKY, Out, block, clad, gasp, hand, plate, see, shade};
use super::*;
use crate::grp::update::Noise::*;

/// When each row is brushed, how far down it goes, and where the leader's eyes are for it.
const ROWS: [(f64, f64); 4] = [(1.55, 2.2), (2.45, 3.1), (3.35, 4.0), (6.0, 6.7)];
const DEEP: [(f64, f64); 4] = [(126.0, 188.0), (190.0, 268.0), (276.0, 334.0), (338.0, 416.0)];
const EYES_AT: [f64; 4] = [158.0, 226.0, 304.0, 374.0];
const SAND: C = 0xE3B878;
const EARTH: C = 0xA8643E;
const BONE: C = 0xF5EBCF;
const WOOD: C = 0x8A5A30;

pub const SCENE: Scene = Scene {
    id: "T20",
    name: "The Big Dig",
    when: When::Old,
    len: |_| 9.1,
    sounds: |_| {
        let mut l: Notes = (0..4).map(|i| (350.0 + i as f64 * 220.0, 500.0, 260.0, 300.0, 0.09, Hiss)).collect();
        l.extend(ROWS.iter().flat_map(|q| (0..4).map(|i| (q.0 * 1000.0 + i as f64 * 165.0, 2300.0, 1500.0, 110.0, 0.08, Hiss))));
        l.extend(tune(2.2, &[659.0, 784.0], 0.08, 90.0, Square));
        l.extend(tune(3.1, &[659.0, 784.0], 0.08, 90.0, Square));
        l.extend([(4020.0, 300.0, 290.0, 180.0, 0.1, Square), (4350.0, 70.0, 160.0, 500.0, 0.22, Hiss), (4750.0, 130.0, 85.0, 450.0, 0.2, Square), (5250.0, 220.0, 160.0, 140.0, 0.14, Square), (5600.0, 160.0, 60.0, 400.0, 0.15, Hiss)]);
        l.extend(tune(6.7, &[659.0, 784.0, 988.0], 0.1, 100.0, Square));
        l.push((6950.0, 900.0, 180.0, 800.0, 0.14, Hiss));
        l.extend(bing(7.9));
        l
    },
    paint,
    words: |t, _, g| {
        for i in (0..4).filter(|i| t >= if *i == 2 { 5.0 } else { ROWS[*i].0 }) {
            g.msg(i);
        }
    },
    actor,
    team: Some(team),
    shake: |t| 2.4 * keys(t, &[(4.25, 0.0), (4.4, 1.0), (4.7, 1.0), (4.9, 0.0)]),
    ..USUAL
};

/// How far row `i` has been brushed, and how far up the bone's owner is.
fn brushed(t: f64, i: usize) -> f64 {
    cl((t - ROWS[i].0) / (ROWS[i].1 - ROWS[i].0))
}
fn risen(t: f64) -> f64 {
    keys(t, &[(4.3, 0.0), (4.75, 1.0), (5.55, 1.0), (5.95, 0.0)])
}
/// How far something is from when the owner comes up till it's gone.
fn during(t: f64, a: f64, b: f64, c: f64, d: f64) -> f64 {
    keys(t, &[(a, 0.0), (b, 1.0), (c, 1.0), (d, 0.0)])
}

// -------------------------------------------------------------------------------- the sand ---

/// Layers of sand and earth, with old shells and stones in them.
fn ground() -> std::rc::Rc<Pic> {
    pic("t20 ground", 160, 147, (0.0, 0.0), |x| {
        const LAYERS: [C; 6] = [SAND, 0xD49A5C, 0xC07E4A, EARTH, 0x8E4E38, 0x6E3C34];
        for i in 0..160 {
            for j in 0..147 {
                let (a, b) = (i as f64, j as f64);
                let v = (b + 4.0 * (a * 0.045).sin() + 2.0 * (a * 0.13 + 2.0).sin() + b * 0.02 * (a * 0.02).sin()) / 147.0 * 6.0 + (bay(i, j) / 16.0 - 0.5) * 0.18;
                let c = LAYERS[v.clamp(0.0, 5.0) as usize];
                let n = rnd(a * 5.3 + b * 91.7);
                x.dot(a, b, if n > 0.965 { light(c, 0.28) } else if n < 0.03 { dark(c, 0.28) } else { c });
            }
        }
        for (a, b, rad) in [(146.0, 30.0, 6.0), (138.0, 92.0, 5.0), (20.0, 128.0, 5.0)] {
            for n in (0..70).map(|n| n as f64 * 0.2) {
                let (s, c) = n.sin_cos();
                x.dot(a + c * rad * (1.0 - n / 15.0), b + s * rad * (1.0 - n / 15.0), 0xF5E6C4);
            }
        }
        for (a, b, w) in [(110.0, 14.0, 7.0), (70.0, 60.0, 5.0), (128.0, 118.0, 9.0), (90.0, 136.0, 6.0), (40.0, 90.0, 6.0)] {
            x.oval(a, b, w, w * 0.55, 0x6A4A3A);
            x.oval(a - 1.0, b - 1.0, w - 1.5, w * 0.4, 0x9A7660);
            x.rect(a - w * 0.5, b - w * 0.3, w * 0.5, 1.0, 0xD9B89A);
        }
    })
}
/// The dark behind the messages, with the diggers' strings across.
fn pit(b: &mut Px, k: f64) {
    b.rect(0.0, 44.0, 160.0, 145.0, 0x241A18);
    for j in (48..189).step_by(5).map(f64::from) {
        for i in (0..160).step_by(7).map(f64::from) {
            if rnd(i + j * 3.0) > 0.55 {
                b.rect(i + rnd(j) * 5.0, j + rnd(i) * 4.0, 2.0, 1.0, if rnd(i * j) > 0.5 { 0x32251F } else { 0x1A1210 });
            }
        }
    }
    for y in [68.0, 97.0, 120.0, 150.0] {
        for i in (0..160).step_by(3) {
            b.rect(i as f64, y, 2.0, 1.0, 0x5A4636);
        }
    }
    b.thin(k);
}
/// The sand that's left, down to `level`, without what has been brushed away.
fn sand(t: f64, level: f64) -> Px {
    let mut l = Px::new(SW, SH);
    l.stamp(&ground(), 0.0, 42.0);
    for (i, (top, foot)) in DEEP.iter().map(|d| (d.0 / CP, d.1 / CP)).enumerate() {
        let k = brushed(t, i);
        if k <= 0.0 {
            continue;
        }
        let mut y = r(top);
        while y < foot {
            let w = if k >= 1.0 { 170.0 } else { k * 172.0 - 6.0 + 5.0 * (y * 1.3 + i as f64).sin() + 7.0 * (t * 30.0).sin() };
            if w > 0.0 {
                let wide = w - (1.0 - cl(((y - top) * 0.6).min((foot - y) * 0.6))) * 5.0;
                let from_right = i % 2 == 0;
                l.clear(if from_right { 160.0 - wide } else { 0.0 }, y, wide, 1.0);
                if k < 1.0 {
                    l.rect(if from_right { 158.0 - wide } else { wide }, y, 2.0, 1.0, 0xF5DDA8);
                }
            }
            y += 1.0;
        }
    }
    for i in (0..160).map(f64::from) {
        let y = level + 4.0 * (i * 0.05 + 1.0).sin() + 2.0 * (i * 0.21 + t * 3.0).sin();
        l.clear(i, 0.0, 1.0, y.max(0.0));
        if y > 44.0 && y < 189.0 && level > 46.0 {
            l.rect(i, y, 1.0, 2.0, 0xFFE9B8);
        }
    }
    l
}
fn bone(x: &mut Px, px: f64, y: f64, w: f64, s: f64) {
    for (a, b) in [(0.0, -3.0), (0.0, 3.0), (w, -3.0), (w, 3.0)] {
        x.disc(px + a, y + b * s, 4.4 * s, 0x8E7E5E);
        x.disc(px + a - 0.5, y + b * s - 0.5, 3.6 * s, BONE);
    }
    x.rect(px, y - 3.0 * s, w, 6.0 * s, BONE);
    x.rect(px + 3.0, y + 2.0 * s, w - 6.0, 1.0, 0xC9B88E);
    x.rect(px + 3.0, y - 3.0 * s, w - 6.0, 1.0, 0xFFFFFF);
}
/// The head of whoever it belongs to, its mouth this far open.
fn owner(x: &mut Px, px: f64, y: f64, t: f64, jaw: f64) {
    plate(x, px, y, &[(-22.0, 2.0), (-20.0, -14.0), (-10.0, -22.0), (6.0, -20.0), (14.0, -11.0), (36.0, -8.0), (40.0, -2.0), (38.0, 6.0), (8.0, 7.0), (-14.0, 8.0)], 0xEFE2BE);
    plate(x, px, y + 8.0 + jaw, &[(-14.0, 0.0), (34.0, 0.0), (31.0, 7.0), (-6.0, 9.0), (-15.0, 5.0)], 0xE0D0A6);
    for i in (0..8).map(f64::from) {
        plate(x, px + 4.0 + i * 4.0, y + 6.0, &[(0.0, 0.0), (3.0, 0.0), (1.5, 4.0)], 0xFFFFFF);
        if i < 7.0 {
            x.rect(px + 5.0 + i * 4.0, y + 6.0 + jaw, 2.0, 2.0, 0xFFFFFF);
        }
    }
    x.disc(px - 4.0, y - 8.0, 7.0, 0x4A3428);
    if (t * 2.1).sin() > 0.96 {
        x.rect(px - 8.0, y - 8.0, 8.0, 1.0, 0xFFD36A);
    } else {
        x.disc(px - 4.0, y - 8.0, 3.6, 0xFFD36A);
        x.rect(px - 5.0 + if t > 4.95 && t < 5.3 { -1.0 } else { 2.0 }, y - 9.0, 2.0, 3.0, 0x1A1016);
    }
    x.line_by(px - 12.0, y - 17.0, px + 3.0, y - 13.0, 0x8E7E5E, 2.0);
    x.disc(px + 31.0, y - 3.0, 1.6, 0x4A3428);
    for (a, b) in [(-16.0, -4.0), (-14.0, 0.0), (14.0, -4.0)] {
        x.rect(px + a, y + b, 3.0, 1.0, 0xC9B88E);
    }
}
/// The bone where a message should be; its owner comes up out of the sand and takes it down again.
fn finders(m: &mut Px, t: f64) {
    let (up, takes) = (risen(t), keys(t, &[(4.95, 0.0), (5.25, 1.0)]));
    let x = mix(44.0, 34.0, takes);
    let y = mix(109.0, 163.0, takes) + if t > 5.5 { 50.0 * ease((t - 5.55) / 0.4) } else { 0.0 };
    if t < 5.95 {
        let mut l = Px::new(SW, SH);
        bone(&mut l, x, y, mix(66.0, 40.0, takes), mix(1.5, 1.0, takes));
        if t < ROWS[2].1 {
            l.clear(0.0, 0.0, 160.0 - brushed(t, 2) * 172.0, SH as f64);
        }
        m.show(&l, 0.0, 0.0);
    }
    if up <= 0.0 {
        return;
    }
    let mut l = Px::new(SW, SH);
    owner(&mut l, 38.0, mix(212.0, 168.0, up) + 1.2 * (t * 3.0).sin(), t, keys(t, &[(4.8, 2.0), (4.95, 9.0), (5.25, 9.0), (5.35, 3.0)]));
    l.clear(0.0, 187.0 - r(3.0 * up), 160.0, 30.0);
    m.show(&l, 0.0, 0.0);
    if up > 0.9 && t > 5.25 && t < 5.9 {
        bone(m, x, y, 40.0, 1.0);
    }
    for i in 0..30 {
        let n = i as f64;
        m.rect(6.0 + rnd(n) * 72.0, 185.0 - rnd(n + 5.0) * 5.0 * up, 3.0, 3.0, if i % 2 == 1 { 0x8E4E38 } else { EARTH });
    }
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let level = keys(t, &[(0.35, 192.0), (1.25, 42.0), (6.95, 42.0), (7.75, 196.0)]);
    if level >= 190.0 {
        return;
    }
    let dark = during(t, 1.0, 1.4, 7.1, 7.8);
    if dark > 0.0 {
        pit(&mut l.b, dark);
    }
    l.m.show(&sand(t, level), 0.0, 0.0);
    if t > 6.9 && level < 189.0 {
        // (it runs out at the bottom)
        for i in (0..50).map(f64::from) {
            l.m.rect(rnd(i) * 160.0, level - 3.0 - rnd((i + t * 7.0).floor()) * 12.0, 1.0, 2.0, SAND);
        }
    }
    if t > ROWS[2].0 {
        finders(&mut l.m, t);
    }
    l.m.burst(t, 4.35, (40.0, 184.0), 30, 60.0, &[EARTH, SAND, 0x8E4E38], 0.8, 80.0, 4.0);
    // dust off the brush
    for (i, (a, b)) in ROWS.into_iter().enumerate().filter(|q| t > q.1.0 && t < q.1.1 + 0.3) {
        for n in 0..20 {
            let (f, k) = (n as f64, n as f64 / 20.0);
            let u = (t - a - k * (b - a)) / 0.4;
            if u > 0.0 && u < 1.0 {
                let (x, side) = if i % 2 == 0 { (160.0 - k * 165.0, -1.0) } else { (k * 165.0, 1.0) };
                l.m.rect(x + side * u * 16.0 * rnd(f), EYES_AT[i] / CP + (rnd(f + 4.0) - 0.3) * 22.0 + 18.0 * u * u, 2.0, 1.0, if n % 2 == 1 { 0xF5DDA8 } else { 0xD49A5C });
            }
        }
    }
    chat_only(l);
}

// ------------------------------------------------------------------------------- everybody ---

fn sun_hat(x: &mut Px, c: C) {
    const PALE: C = 0xD9C08A;
    let t = tones(PALE);
    plate(x, 80.0, 66.0, &[(-19.0, 0.0), (-18.0, -8.0), (-11.0, -16.0), (0.0, -18.0), (11.0, -16.0), (18.0, -8.0), (19.0, 0.0)], PALE);
    x.rect(78.0, 47.0, 4.0, 3.0, t[1]);
    for q in [-9.0, 0.0, 9.0] {
        for j in (0..13).map(f64::from) {
            x.dot(80.0 + q * (0.4 + j * 0.05), 50.0 + j, t[1]);
        }
    }
    x.rect(61.0, 61.0, 38.0, 4.0, c);
    x.rect(61.0, 61.0, 38.0, 1.0, light(c, 0.4));
    plate(x, 80.0, 65.0, &[(-22.0, 0.0), (22.0, 0.0), (28.0, 5.0), (-28.0, 5.0)], PALE);
}
fn brush(x: &mut Px, side: f64, a: f64) {
    let px = 80.0 + side * 33.0 + a;
    x.line_by(80.0 + side * 24.0, 104.0, px, 92.0, WOOD, 4.0);
    plate(x, px, 80.0, &[(-4.0, 0.0), (4.0, 0.0), (4.0, 14.0), (-4.0, 14.0)], 0xC9862E);
    for i in 0..5 {
        x.rect(px - 6.0 + i as f64 * 3.0, 64.0 + (i as f64 - 2.0).abs(), 2.0, 17.0, if i % 2 == 1 { BONE } else { 0xC9B88E });
    }
    hand(x, 80.0 + side * 27.0, 101.0, SKIN);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, h, w, y) = (EYES, cx.home, ROWS, EYES_AT);
    let x = keys(t, &[(0.6, h.x), (1.5, 372.0), (w[0].0 + 0.05, 372.0), (w[0].1, 64.0), (w[1].0, 64.0), (w[1].1, 392.0), (w[2].0, 392.0), (w[2].1, 70.0), (4.35, 70.0), (4.95, 330.0), (5.55, 330.0), (6.0, 66.0), (6.75, 392.0), (7.3, 392.0), (8.2, h.x)]);
    let y = keys(t, &[(0.6, h.y), (1.5, y[0]), (w[0].1 - 0.05, y[0]), (w[1].0 + 0.05, y[1]), (w[1].1 - 0.05, y[1]), (w[2].0 + 0.05, y[2]), (4.3, y[2]), (4.95, 404.0), (5.5, 404.0), (6.0, y[3]), (6.8, y[3]), (7.2, 390.0), (8.2, h.y)]);
    let s = keys(t, &[(0.6, h.s), (1.5, 0.44), (7.3, 0.44), (8.2, h.s)]);
    let busy = if ROWS.iter().any(|q| t > q.0 - 0.05 && t < q.1 + 0.05) { 1.0 } else { 0.0 };
    e.lid = 0.2 * busy;
    e.y += 5.0 * busy;
    e.blink(t, 2.3);
    gasp(&mut e, during(t, 4.3, 4.45, 5.2, 5.5));
    see(&mut e, (x, y), (110.0, 450.0), during(t, 4.4, 4.8, 5.5, 5.7));
    e.x += 5.0 * (t * 46.0).sin() * during(t, 4.35, 4.5, 4.8, 5.0);
    e.joyful(t, 2.12, 2.35, 4.0);
    e.joyful(t, 6.8, 8.0, 8.0);
    let w = clad(t, 1.15, 7.35, 0);
    let mut a = Actor::at(Spot { x, y, s }, e, Whose::Lead);
    a.under = Some(Box::new(move |x| shade(x, &e, w, DUSKY)));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| sun_hat(x, 0xB8324A));
        if w > 0.4 && t < 7.0 && !(t > 4.35 && t < 5.7) {
            let right = !(t > ROWS[1].0 - 0.1 && t < ROWS[1].1 + 0.1 || t > 5.8);
            brush(x, if right { 1.0 } else { -1.0 }, busy * 9.0 * (t * 34.0).sin());
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let out = match i {
            // (whoever digs is lifted up by what comes out)
            0 => Some(Out { x: 112.0, y: if t < 4.2 || t > 6.0 { 488.0 } else { 488.0 - 118.0 * risen(t) }, s: 0.36, from: 1.0, till: 7.0, long: 1.25, right: true }),
            1 => Some(Out { x: 384.0 + 10.0 * (t * 1.8).sin() * keys(t, &[(3.9, 1.0), (4.4, 0.0)]), y: 484.0, s: 0.38, from: 1.15, till: 7.15, long: 1.25, right: true }),
            _ => None,
        };
        let k = out.map_or(0.0, |o| o.send(q, cx, i, t));
        match i {
            0 => {
                q.e.y += 5.0 * (t * 9.0).sin() * keys(t, &[(3.9, 1.0), (4.2, 0.0)]) * k;
                gasp(&mut q.e, during(t, 4.35, 4.6, 5.7, 5.95));
                q.e.y += 9.0 * k * during(t, 4.7, 4.85, 5.4, 5.6);
                q.e.joyful(t, 6.0, 6.6, 6.0);
            }
            1 => {
                q.e.y += 6.0 * k;
                q.e.x += 8.0 * k * (t * 1.8).sin();
                see(&mut q.e, (q.x, q.y), (120.0, 460.0), k * during(t, 4.4, 4.6, 5.7, 5.9));
                q.e.joyful(t, 6.8, 7.4, 6.0);
            }
            _ => {
                q.x += 1.5 * (t * 15.0 + n).sin() * keys(t, &[(0.0, 0.0), (0.3, 1.0), (6.4, 1.0), (6.6, 0.0)]);
                gasp(&mut q.e, 0.7 * during(t, 4.4, 4.6, 5.6, 5.8));
                q.e.y += 5.0 * keys(t, &[(0.0, 0.0), (0.3, 1.0), (4.1, 1.0), (4.2, 0.0)]);
                q.e.joyful(t, 6.8, 7.3, 6.0);
            }
        }
        Clad { on: 0.85, off: 7.1, face: Some(DUSKY) }.wear(q, i, t, out, move |x| sun_hat(x, c), move |x| match i {
            0 => shovel(x, t),
            1 => detector(x, t, c),
            _ => sieve(x, t, n),
        });
    }
}
fn shovel(x: &mut Px, t: f64) {
    let d = if t < 4.2 { (t * 9.0).sin() } else { 0.0 };
    x.line_by(104.0, 86.0 - 4.0 * d, 116.0, 110.0 + 5.0 * d, WOOD, 3.0);
    plate(x, 116.0, 110.0 + 5.0 * d, &[(-5.0, 0.0), (5.0, 0.0), (4.0, 9.0), (0.0, 12.0), (-4.0, 9.0)], 0xA3A9BC);
    hand(x, 106.0, 92.0 - 3.0 * d, SKIN);
    for i in (0..8).filter(|_| t < 4.2) {
        let u = (t * 1.43 + i as f64 * 0.05) % 1.0;
        if u < 0.6 {
            x.rect(116.0 + u * 26.0, 104.0 - 60.0 * u * (1.0 - u * 1.3) + i as f64, 2.0, 2.0, if i % 2 == 1 { SAND } else { 0xC07E4A });
        }
    }
}
fn detector(x: &mut Px, t: f64, c: C) {
    let a = 5.0 * (t * 2.4).sin();
    x.line_by(106.0, 86.0, 60.0 + a, 116.0, 0x7A8096, 3.0);
    x.oval(58.0 + a, 117.0, 13.0, 4.0, 0x23252D);
    x.oval(58.0 + a, 116.0, 12.0, 3.0, c);
    block(x, 98.0, 82.0, 14.0, 8.0, 0x3A4051);
    x.rect(101.0, 84.0, 5.0, 3.0, if (t * 16.0).sin() > 0.0 { 0x6BFF9A } else { 0x1E4A2E });
    // (and its headphones)
    for s in [-1.0, 1.0] {
        block(x, 80.0 + s * 21.0 - 3.0, 76.0, 6.0, 11.0, 0x23252D);
    }
    hand(x, 106.0, 90.0, SKIN);
}
fn sieve(x: &mut Px, t: f64, n: f64) {
    let s = 3.0 * (t * 15.0 + n).sin();
    plate(x, 80.0 + s, 94.0, &[(-20.0, 0.0), (20.0, 0.0), (17.0, 7.0), (-17.0, 7.0)], 0x9A6A3A);
    x.rect(64.0 + s, 94.0, 32.0, 3.0, SAND);
    hand(x, 59.0 + s, 97.0, SKIN);
    hand(x, 101.0 + s, 97.0, SKIN);
    for j in (0..8).map(f64::from).filter(|_| t < 6.4) {
        x.rect(68.0 + rnd(j) * 24.0, 101.0 + (t * 2.2 + rnd(j + n)) % 1.0 * 8.0, 1.0, 2.0, SAND);
    }
}
