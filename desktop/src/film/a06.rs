//! Rain On The Way: bad weather is coming. Clouds roll in, the first drop lands on the leader, and up goes its umbrella; the rain
//! drips off the words and fills the box from the bottom. Then the sun is back. The others have a bucket, a rubber ring and hats.

use super::a04::{card_tall, idle, swing, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine};

/// The first drop lands; the button.
const HIT: f64 = 1.02;
const PRESS: f64 = 4.85;
const WAIT: (f64, f64) = (4.25, 4.6);
/// The card: how far across, and how wide. Where the leader stands under its umbrella. The floor.
const NX: f64 = 14.0;
const NWIDE: f64 = 352.0;
const PX0: f64 = 80.0;
const EYE: f64 = 432.0;
const FLOOR: f64 = 189.0;
const DROPS: [C; 3] = [0xBFE0FF, 0x6FA8E0, 0xFFFFFF];

pub const SCENE: Scene = Scene {
    id: "A6",
    name: "Rain On The Way",
    when: When::Weather,
    len: |_| 8.6,
    wait: Some(WAIT),
    read: 1.28,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(200.0, 120.0, 70.0, 900.0, 0.2, Hiss), (980.0, 1400.0, 500.0, 70.0, 0.2, Sine)];
        l.extend(whoosh(1.3, true, 260.0));
        l.extend(pop(1.5));
        l.extend((0..26).map(|i| i as f64).map(|i| (1300.0 + i * 145.0, 2600.0 + 500.0 * rnd(i), 1800.0, 170.0, 0.035, Hiss)));
        l.extend((0..12).map(|i| i as f64).map(|i| (1600.0 + i * 290.0 + 90.0 * rnd(i), 900.0 + 500.0 * rnd(i + 4.0), 500.0, 40.0, 0.06, Sine)));
        l.extend([(2950.0, 600.0, 900.0, 90.0, 0.12, Sine), (3050.0, 900.0, 620.0, 110.0, 0.12, Sine)]);
        l.extend(pop(PRESS));
        l.extend(tune(5.45, &[523.0, 659.0, 784.0, 1047.0, 1319.0, 1568.0], 0.11, 130.0, Sine));
        l.extend(pop(6.3));
        l
    },
    sample: || Said::new("RAIN IN 25 MINUTES", "Take a coat if you're going out", &["Thanks"], false),
    paint,
    words: |t, cx, g| {
        let k = keys(t, &[(0.5, 0.0), (1.1, 1.0), (5.3, 1.0), (6.0, 0.0)]);
        g.all_by(|i| (mix(1.0, 0.22, k), 2.5 * k * (cx.c * 2.6 + i as f64 * 1.3).sin(), 1.5 * k * (cx.c * 3.4 + i as f64).sin()));
    },
    actor,
    team: Some(team),
    mid: Some(field),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(0.98, 0.0), (1.28, 1.0), (PRESS + 0.3, 1.0), (PRESS + 0.6, 0.0)]);
        g.notice(NX, card_top(cx), NWIDE, k, cx.press(t, PRESS, PRESS + 0.28));
    }),
    ..USUAL
};

/// The card's top: a tall one starts higher, so that the umbrella has room under it.
fn card_top(cx: &Cx) -> f64 {
    192f64.min(300.0 - card_tall(cx, NWIDE))
}
/// How hard it rains, and how full of water the box is.
fn wet(t: f64) -> f64 {
    keys(t, &[(1.15, 0.0), (1.9, 1.0), (5.0, 1.0), (5.5, 0.0)])
}
fn level(t: f64) -> f64 {
    keys(t, &[(1.7, 0.0), (4.2, 1.0), (5.75, 1.0), (6.7, 0.0)])
}

// ---- weather

/// The clouds, `k` of the way in from the sides.
fn clouds(x: &mut Px, k: f64, t: f64) {
    const LUMPS: [(f64, f64, f64); 11] = [(4.0, 48.0, 14.0), (20.0, 50.0, 12.0), (34.0, 46.0, 15.0), (50.0, 51.0, 13.0), (64.0, 48.0, 12.0), (78.0, 50.0, 14.0), (94.0, 47.0, 13.0), (108.0, 52.0, 13.0), (124.0, 47.0, 15.0), (140.0, 50.0, 12.0), (156.0, 49.0, 14.0)];
    let mut l = Px::new(160, 90);
    for (less, dx, dy, c) in [(-1.0, 0.0, 1.0, 0x1B2130), (0.0, 0.0, 0.0, 0x343E54), (3.0, -1.0, -2.0, 0x4C5872), (7.0, -2.0, -3.0, 0x687692)] {
        for (i, (x, y, rad)) in LUMPS.iter().enumerate() {
            let from = if i < 5 { -100.0 } else if i > 5 { 100.0 } else { -110.0 };
            let rad = rad - less;
            l.oval(x + (1.0 - k) * from + dx + 1.5 * (t * 1.1 + i as f64).sin(), y + dy, rad, rad * 0.86, c);
        }
    }
    l.clear(0.0, 0.0, 160.0, 44.0);
    x.show(&l, 0.0, 0.0);
}
/// An umbrella with its top's edge at `by`, `o` open.
fn brolly(x: &mut Px, cx: f64, by: f64, o: f64, t: f64, col: C) {
    let (w, h, flap) = (mix(4.0, 31.0, o), mix(25.0, 18.0, o), (t * 5.0).sin() * 0.5);
    x.line_by(cx, by - 4.0, cx, by + 38.0, 0x8A5A2C, 2.0);
    x.rect(cx - 1.0, by - 4.0, 1.0, 42.0, 0xD9A066);
    for i in 0..7 {
        let (s, c) = (i as f64 / 6.0 * PI).sin_cos();
        x.rect(cx + 4.0 - c * 4.0, by + 38.0 + s * 4.0, 2.0, 2.0, 0xB8324A);
    }
    let most = w as i32;
    for i in -most..=most {
        let q = i as f64 / w;
        let top = by - h * (1.0 - q * q).max(0.0).sqrt();
        // (which of its six panels, and how far across that)
        let s = cl(q.abs()).asin() * q.signum() / (PI / 2.0) * 3.0 + 3.0;
        let panel = s.floor().min(5.0);
        let part = s - panel;
        let foot = by + 1.0 - 3.4 * (PI * part).sin() * o + flap * q;
        let c = if panel as i32 % 2 == 1 { 0xF5EFDC } else { col };
        let mut y = r(top);
        while y < foot {
            let v = (y - top) / (h + 1.0) + q * 0.35;
            x.dot(cx + i as f64, y, if y - top < 1.2 { light(c, 0.5) } else if part < 0.12 { dark(c, 0.35) } else if v > 0.75 { dark(c, 0.28) } else if v < 0.25 { light(c, 0.2) } else { c });
            y += 1.0;
        }
    }
    x.rect(cx - 1.0, by - h - 4.0, 2.0, 5.0, 0xFFC740);
}
fn duck(x: &mut Px, px: f64, py: f64) {
    const ROWS: [&str; 8] = ["...yyy....", "..yykyy...", "oooyyyy..y", "..yyyy..yy", ".yyyyyyyyy", ".ywwwyyyyd", ".yywyyyydd", "..ddddddd."];
    x.art(&ROWS, &[('y', 0xFFD23F), ('k', 0x15171D), ('o', 0xFF8A2A), ('w', 0xFFF0A8), ('d', 0xD99A1C)], px - 5.0, py - 8.0, false);
}
fn sunshine(x: &mut Px, t: f64, c: f64, sun: f64) {
    x.alpha(sun * 0.55);
    x.bands(160.0, 44.0, 189.0, &[0x1F4A7A, 0x2A5C8E, 0x3A719F, 0x4B84AB, 0x5E95B2]);
    x.alpha(1.0);
    let (px, py) = (139.0, mix(26.0, 66.0, sun));
    x.glow(px, py, 44, 0xFFD766, 0.75 * sun);
    for i in 0..12 {
        let (s, z) = (i as f64 / 12.0 * TAU + c * 0.5).sin_cos();
        let far = if i % 2 == 1 { 25 } else { 30 };
        for q in 18..far {
            let (f, big) = (q as f64, if q < far - 4 { 3.0 } else { 2.0 });
            x.rect(px + z * f - 1.0, py + s * f - 1.0, big, big, if i % 2 == 1 { 0xFFB52E } else { 0xFFD23F });
        }
    }
    for (d, rad, c) in [(0.0, 15.0, 0xE08A12), (0.0, 14.0, 0xFFC22E), (1.0, 11.0, 0xFFD95E), (4.0, 4.0, 0xFFF3C0)] {
        x.disc(px - d, py - d, rad, c);
    }
    // ---- a rainbow, from one side to the other
    let (k, a) = (keys(t, &[(5.4, 0.0), (6.35, 1.0)]), 0.6 * (1.0 - ease((t - 7.2) / 0.65)));
    if k <= 0.0 || a <= 0.0 {
        return;
    }
    x.alpha(a);
    for j in 100..189 {
        for i in 0..160 {
            let (dx, dy) = (i as f64 - 80.0, j as f64 - 189.0);
            let far = dx.hypot(dy);
            if (60.0..=84.0).contains(&far) && -dy.atan2(dx) / PI <= k {
                x.dot(i as f64, j as f64, [0xFF5A5A, 0xFF9F43, 0xFFD93D, 0x4FD18B, 0x4AA8FF, 0x9B7BFF][((84.0 - far) / 4.01) as usize]);
            }
        }
    }
    x.alpha(1.0);
}
/// Falling rain: some far off, and some near, which splashes on the card, on the umbrellas and on the floor.
fn rain(l: &mut Layers, t: f64, cx: &Cx, open: f64) {
    let (c, w) = (cx.c, wet(t));
    let card = t > 1.3 && t < 5.15;
    let lands = |x: f64| {
        let dome = |to: f64, wide: f64| (1.0 - ((x - to) / wide).powi(2)).max(0.0).sqrt();
        if card && x > NX / CP - 1.0 && x < (NX + NWIDE) / CP + 1.0 {
            card_top(cx) / CP
        } else if cx.others() > 0 && t > 1.75 && t < 5.2 && (x - 139.0).abs() < 14.0 {
            146.0 - 8.0 * dome(139.0, 14.5)
        } else if (x - PX0).abs() < 31.0 && open > 0.6 {
            EYE / CP - 17.0 - 18.0 * dome(PX0, 31.5)
        } else {
            FLOOR
        }
    };
    for i in 0..150 {
        let f = i as f64;
        let long = 0.5 + 0.2 * rnd(f);
        let q = (c + rnd(f + 200.0) * long) / long;
        let (n, u) = (q.floor(), q.fract());
        // (a drop that had begun goes on falling)
        if rnd(f + n * 3.0) > w || wet(t - u * long) < 0.05 {
            continue;
        }
        let x = r(rnd(f * 3.0 + n * 17.0) * 166.0);
        if i < 85 {
            let y = 58.0 + (FLOOR - 58.0) * u;
            let x = x - (y - 58.0) * 0.06;
            l.b.line(x, y, x - 0.5, y + 5.0, 0x3E5F86);
            continue;
        }
        let top = lands(x);
        let s = 58.0 + (top - 58.0) * u * 1.25;
        if s < top - 3.0 {
            let x = x - (s - 58.0) * 0.06;
            l.m.line(x, s, x - 0.5, s + 4.0, 0x8FC0F2);
        } else {
            let v = cl((u - 0.8) / 0.2);
            for d in [-1.0, 0.0, 1.0] {
                l.f.dot(x + d * (1.0 + 3.0 * v) - 2.0, top - 1.0 - 3.0 * (PI * v).sin() * if d == 0.0 { 0.5 } else { 1.0 }, 0xCFE6FF);
            }
        }
    }
    // ---- off both ends of the card
    let k = cl((t - 1.75) / 0.5) * keys(t, &[(4.95, 1.0), (5.15, 0.0)]);
    if card && k > 0.0 {
        let from = (card_top(cx) + 8.0) / CP;
        for x in [NX / CP - 1.0, (NX + NWIDE) / CP] {
            let mut y = from;
            while y < from + (FLOOR - from) * k {
                l.m.rect(x + 0.6 * (y * 0.3 - c * 16.0).sin(), y, 2.0, 1.0, if (y * 0.35 - c * 22.0).rem_euclid(5.0) < 1.6 { 0xE4F2FF } else { 0x6FA8E0 });
                y += 1.0;
            }
            for i in (0..4).filter(|_| k >= 1.0) {
                let u = (c * 2.6 + i as f64 / 4.0) % 1.0;
                l.m.dot(x + (i as f64 - 1.5) * 4.0 * u, FLOOR - 2.0 - 6.0 * (PI * u).sin(), 0xCFE6FF);
            }
        }
    }
    // ---- off the umbrella's
    if open > 0.9 && w > 0.3 {
        for (q, late) in [(-1.0, 0.0), (1.0, 0.25), (-1.0, 0.5), (1.0, 0.75)] {
            let (u, from) = ((c * 1.7 + late) % 1.0, EYE / CP - 15.0);
            l.m.rect(PX0 + q * 31.0, from + (FLOOR - from) * u * u, 1.0, 3.0, 0x8FC0F2);
        }
    }
}
fn water(x: &mut Px, lv: f64, c: f64) {
    let h = 6.0 * lv;
    for i in 0..160 {
        let i = i as f64;
        let y = FLOOR - h + 0.9 * (i * 0.22 + c * 3.4).sin();
        x.alpha(0.82);
        x.rect(i, y, 1.0, FLOOR - r(y) + 1.0, 0x3A78BE);
        x.alpha(1.0);
        x.dot(i, y, 0xBFE0FF);
    }
    for i in 0..7 {
        x.rect((i as f64 * 23.0 + c * 7.0) % 160.0, FLOOR - h / 2.0, 5.0, 1.0, 0x7DB4EA);
    }
}
/// A rubber duck jumps in from the card, floats across and hops out.
fn swim(x: &mut Px, t: f64, c: f64) {
    let (px, py) = if t < 3.0 {
        let u = (t - 2.55) / 0.45;
        (146.0 - 8.0 * u * u, mix(52.0, 200.0, u * u))
    } else {
        let u = t - 3.0;
        let o = ((t - 6.05) / 0.5).max(0.0);
        (mix(126.0, 60.0, cl(u / 3.05)) + 12.0 * (-u * 4.0).exp() - 16.0 * o, 202.0 - 3.0 * level(t) + 1.2 * (c * 4.0).sin() + 3.0 * swing(t, 3.0, 3.0, 9.0) - 26.0 * o + 52.0 * o * o)
    };
    duck(x, px, py);
    if t >= 3.0 {
        x.burst(t, 3.0, (137.0, 199.0), 14, 34.0, &DROPS[..2], 0.5, 70.0, 40.0);
        if t < 6.05 {
            x.rect(px - 9.0, py, 3.0, 1.0, 0xBFE0FF);
            x.rect(px + 7.0, py, 3.0, 1.0, 0xBFE0FF);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let c = cx.c;
    let sky = keys(t, &[(0.3, 0.0), (1.1, 1.0), (5.0, 1.0), (5.7, 0.0)]);
    let sun = keys(t, &[(5.05, 0.0), (5.8, 1.0), (7.3, 1.0), (7.95, 0.0)]);
    if sky > 0.0 {
        l.b.alpha(sky * 0.8);
        l.b.bands(160.0, 44.0, 189.0, &[0x1A2233, 0x1B2738, 0x1C2B3E, 0x1D3045, 0x1F364D]);
        l.b.alpha(1.0);
    }
    if sun > 0.0 {
        sunshine(&mut l.b, t, c, sun);
    }
    l.b.clear(0.0, 0.0, 160.0, 44.0);
    rain(l, t, cx, keys(t, &[(1.28, 0.0), (1.55, 1.0), (5.35, 1.0), (5.7, 0.0)]));
    let lv = level(t);
    if lv > 0.0 {
        water(&mut l.m, lv, c);
    }
    // ---- the first drop
    if t > 0.62 && t < HIT {
        let y = mix(56.0, EYE / CP - 15.0, cl((t - 0.62) / (HIT - 0.62)).powi(2));
        l.f.rect(PX0 - 1.0, y - 5.0, 2.0, 3.0, 0x8FC0F2);
        l.f.disc(PX0, y, 3.0, 0x4E92DA);
        l.f.disc(PX0, y, 2.0, 0x8FC0F2);
        l.f.rect(PX0 - 1.0, y - 1.0, 1.0, 2.0, 0xFFFFFF);
    }
    l.f.burst(t, HIT, (PX0, EYE / CP - 14.0), 18, 36.0, &DROPS, 0.5, 60.0, 3.0);
    if t > 2.55 && t < 6.6 {
        swim(&mut l.f, t, c);
    }
    // ---- the umbrella is shaken dry
    l.f.burst(t, 5.62, (PX0, EYE / CP - 22.0), 26, 46.0, &[0xBFE0FF, 0x8FC0F2, 0xFFFFFF], 0.6, 60.0, 70.0);
    let k = keys(t, &[(0.12, 0.0), (0.85, 1.0), (5.0, 1.0), (5.9, 0.0)]);
    if k > 0.0 {
        clouds(&mut l.m, k, c);
    }
}
/// Water in the text field too, inside its round ends.
fn field(t: f64, cx: &Cx, g: &mut G) {
    let (l, c) = (level(t), cx.c);
    if l <= 0.0 {
        return;
    }
    let (left, right, top, foot) = (68.0, CW - 68.0, CH - 54.0, CH - 14.0);
    let mut x = 66.0;
    while x < right {
        let mid = x + CP / 2.0;
        let in_round = (20.0 - (mid - left).min(right - mid)).clamp(0.0, 20.0);
        let cut = 20.0 - (400.0 - in_round * in_round).sqrt();
        let y = r((foot - 32.0 * l + 2.4 * (x * 0.05 + c * 3.6).sin() + 1.5 * (x * 0.11 - c * 5.0).sin()) / CP) * CP;
        if mid > left && mid < right {
            for (from, to, c) in [(y, y + CP, 0xBFE0FF), (y + CP, y + 14.0, 0x2F6CB2), (y + 14.0, foot, 0x28588F)] {
                let (a, b) = (from.max(top + cut), to.min(foot - cut));
                if b > a {
                    g.rect(x, a, CP + 0.1, b - a, c);
                }
            }
        }
        x += CP;
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let mut p = cx.go(keys(t, &[(0.2, 0.0), (0.9, 1.0), (7.0, 1.0), (7.9, 0.0)]), 224.0, EYE, 0.896, 0.0);
    p.y += 16.0 * bump(t, HIT - 0.02, HIT + 0.3);
    p.x += 5.0 * (t * 34.0).sin() * bump(t, 5.5, 5.85);
    e.open = 1.0 - 0.85 * keys(t, &[(HIT - 0.03, 0.0), (HIT + 0.06, 1.0), (1.22, 1.0), (1.42, 0.0)]);
    e.y = keys(t, &[(1.55, 0.0), (1.75, -7.0), (2.1, -7.0), (2.3, 0.0)]) + 8.0 * bump(t, 2.95, 3.4);
    e.x = keys(t, &[(2.4, 0.0), (2.65, 15.0), (3.05, 15.0), (3.3, 10.0), (4.3, -4.0), (4.6, 0.0), (5.5, 0.0), (5.75, 12.0), (6.4, 10.0), (6.7, 0.0)]);
    e.joyful(t, 3.4, 4.6, 4.0);
    e.joyful(t, 5.85, 7.4, 9.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(p, e, Whose::Lead);
    let (open, on) = (keys(t, &[(1.25, 0.0), (1.55, 1.0), (5.35, 1.0), (5.65, 0.0)]), keys(t, &[(1.12, 0.0), (1.3, 1.0), (5.7, 1.0), (6.0, 0.0)]));
    if on > 0.0 {
        let c = cx.c;
        a.over = Some(Box::new(move |x| {
            brolly(x, 80.0, mix(82.0, 63.0, on), open.max(0.01), c, 0xE2483D);
            x.thin(on);
        }));
    }
    a
}

// ---- the others

/// A rain hat with a wide brim.
fn rain_hat(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 68.0, &[(-18.0, 0.0), (-17.0, -10.0), (-9.0, -16.0), (9.0, -16.0), (17.0, -10.0), (18.0, 0.0)], &t);
    for d in [-9.0, 0.0, 9.0] {
        x.rect(80.0 + d, 55.0, 1.0, 11.0, t[1]);
    }
    x.plate(80.0, 68.0, &[(-19.0, -2.0), (19.0, -2.0), (28.0, 4.0), (20.0, 5.0), (-20.0, 5.0), (-28.0, 4.0)], &t);
}
fn shades(x: &mut Px, c: C) {
    for d in [-15.0, 15.0] {
        x.plate(80.0 + d, 80.0, &[(-13.0, -9.0), (13.0, -9.0), (12.0, 5.0), (7.0, 10.0), (-7.0, 10.0), (-12.0, 5.0)], &[dark(c, 0.25), 0x10131C, 0x1B2030, 0x2A3248, light(c, 0.35)]);
        x.line_by(73.0 + d, 81.0, 79.0 + d, 74.0, 0x9FB4E8, 2.0);
    }
    x.rect(76.0, 71.0, 8.0, 3.0, c);
}
/// A bucket for the drips, this full.
fn bucket(x: &mut Px, full: f64, drips: bool, c: f64) {
    let (px, py) = (48.0, 112.0);
    x.plate(px, py, &[(-13.0, -10.0), (13.0, -10.0), (10.0, 13.0), (-10.0, 13.0)], &tones(0x8E93A8));
    x.oval(px, py - 10.0, 13.0, 3.0, 0x565B6C);
    x.oval(px, py - 10.0 + 2.0 * (1.0 - full), 11.0, 2.2, if full > 0.15 { 0x5B9CE0 } else { 0x23252C });
    x.rect(px - 12.0, py - 2.0, 24.0, 2.0, 0xC6CBDA);
    for n in (0..4).filter(|_| drips).map(|n| n as f64) {
        let u = (c * 2.4 + n / 4.0) % 1.0;
        x.rect(px + (n - 1.5) * 5.0 * u, py - 12.0 - 9.0 * (PI * u).sin(), 2.0, 2.0, 0xBFE0FF);
    }
}
fn snorkel(x: &mut Px, c: C) {
    let t = tones(c);
    for d in [-14.0, 14.0] {
        x.plate(80.0 + d, 80.0, &[(-14.0, -15.0), (14.0, -15.0), (14.0, 14.0), (-14.0, 14.0)], &t);
        x.clear(69.0 + d, 68.0, 22.0, 23.0);
    }
    x.rect(76.0, 76.0, 8.0, 4.0, t[2]);
    x.line_by(109.0, 92.0, 113.0, 50.0, 0x23252C, 4.0);
    x.line_by(108.0, 92.0, 112.0, 50.0, t[3], 2.0);
    x.rect(110.0, 46.0, 6.0, 6.0, 0xFF7A3A);
}
/// The front of a striped swimming ring, and the splashes behind it.
fn swim_ring(x: &mut Px, col: C, c: f64) {
    for n in 0..58 {
        let f = n as f64;
        let h = 5.0 + 3.0 * (f / 57.0 * PI).sin();
        x.rect(51.0 + f, 99.0 - h / 2.0, 1.0, h + 3.0, if n / 8 % 2 == 1 { 0xF5F3EA } else { col });
        x.dot(51.0 + f, 99.0 - h / 2.0, 0xFFFFFF);
    }
    for n in 0..5 {
        let u = (c * 1.8 + n as f64 / 5.0) % 1.0;
        x.rect(112.0 + 16.0 * u, 104.0 - 9.0 * (PI * u).sin(), 2.0, 1.0, 0xCFE6FF);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let now = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let w = worn(t, 1.15, 5.35, i);
        // (sunglasses for everybody, once the sun is out)
        let sun = keys(t, &[(5.75 + n * 0.08, 0.0), (6.0 + n * 0.08, 1.0), (7.0 + n * 0.05, 1.0), (7.3 + n * 0.05, 0.0)]);
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        let own: Art = match i {
            0 => {
                let k = keys(t, &[(1.1, 0.0), (1.75, 1.0), (5.75, 1.0), (6.6, 0.0)]);
                let (open, on) = (keys(t, &[(1.6, 0.0), (1.9, 1.0), (5.2, 1.0), (5.5, 0.0)]), keys(t, &[(1.45, 0.0), (1.65, 1.0), (5.5, 1.0), (5.75, 0.0)]));
                q.near(cx, i, k, 390.0, 450.0, 0.42, 12.0, 2);
                q.look(k * (1.0 - q.e.joy), 390.0, 300.0);
                Box::new(move |x| thinned(x, on, |x| brolly(x, 80.0, 64.0, open.max(0.01), now, c)))
            }
            1 => {
                let k = keys(t, &[(1.35, 0.0), (2.05, 1.0), (5.4, 1.0), (6.1, 0.0)]);
                q.near(cx, i, k, 74.0, 430.0, 0.42, 12.0, 0);
                q.e.x -= k * 8.0 * (1.0 - sun);
                q.e.y += k * 9.0 * (now * 3.0).sin() * (1.0 - q.e.joy);
                let e = q.e;
                Box::new(move |x| {
                    don(x, &e, w, |x| rain_hat(x, c));
                    thinned(x, w, |x| bucket(x, level(t), wet(t) > 0.3, now));
                })
            }
            2 => {
                let k = keys(t, &[(2.0, 0.0), (2.85, 1.0), (5.75, 1.0), (6.6, 0.0)]);
                let x = keys(t, &[(2.6, 332.0), (3.15, 262.0), (5.8, 104.0)]);
                q.near(cx, i, k, x, 549.0 - 8.0 * level(t) + 2.5 * (now * 4.0).sin() * k, 0.36, 14.0, if t < 4.0 { 2 } else { 0 });
                q.e.x -= k * 7.0;
                let (e, w, has) = (q.e, worn(t, 1.9, 5.75, 0), keys(t, &[(2.1, 0.0), (2.4, 1.0), (5.7, 1.0), (6.0, 0.0)]));
                Box::new(move |x| {
                    don(x, &e, w, |x| snorkel(x, c));
                    thinned(x, has, |x| swim_ring(x, c, now));
                })
            }
            _ => {
                let e = q.e;
                Box::new(move |x| don(x, &e, w, |x| rain_hat(x, c)))
            }
        };
        let e = q.e;
        q.over = Some(Box::new(move |x| {
            own(x);
            don(x, &e, sun, |x| shades(x, c));
        }));
    }
}
