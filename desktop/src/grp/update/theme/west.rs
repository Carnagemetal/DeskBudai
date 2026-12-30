//! Wild West. The Lasso: a gold star keeps getting away, till the rope is spinning fast enough to catch it. Runaway Train: one
//! coal goes up the train at every quarter, and then the bridge is out. What sunset.rs and town.rs have too is here at the top.

use super::kit::*;
use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, put, show};
use std::sync::OnceLock;

pub(super) const CREAM: C = 0xFFE9A8;
pub(super) const PALE_GOLD: C = 0xFFF1B8;
pub(super) const ROPE: C = 0xE9C27E;
pub(super) const WOOD: C = 0x5E3B21;
/// What the bar is filled with.
pub(super) const RUST: C = 0xE8833A;
pub(super) const LEATHER: C = 0x8A5230;
/// Everyone's hat, and their scarf and hat band, in Sunset Showdown and Guard The Town.
pub(super) const HATS: [C; 8] = [LEATHER, 0x4B3A58, 0xA8692F, 0x3B4A6B, 0x6B2F3A, 0x3F5E4A, 0xC9B48A, 0x2F3038];
pub(super) const SCARVES: [C; 8] = [0x40D6BF, 0xB8322F, 0x5B45B5, 0xFF9E8C, 0xFFC740, 0x7FD4FF, 0xE86FA8, 0x9BD65A];
const DUSK: [C; 8] = [0x3A1F4F, 0x57275A, 0x7A2F5C, 0xA03C56, 0xC6524A, 0xE27443, 0xF29A4C, 0xF9BD62];
const INK: C = 0x3A1520;

/// The times it waits at, each till the next equal part of the update is in.
pub(super) fn waits(l: &[f32]) -> Vec<(u8, f32)> {
    l.iter().enumerate().map(|(i, t)| (((i + 1) * 100 / (l.len() + 1)) as u8, *t)).collect()
}

/// A hat with its brim at `y`.
pub(super) fn hat(x: &mut Px, cx: f64, y: f64, c: C, band: C) {
    let (d, l) = (dark(c, 0.3), light(c, 0.22));
    for j in 0..11 {
        let n = j as f64;
        let w = 20.0 - if j < 3 { 1.0 + (3.0 - n) * 1.5 } else { 0.0 } + n * 0.25;
        x.rect(cx - w / 2.0, y - 11.0 + n, w, 1.0, c);
        x.rect(cx + w / 2.0 - 3.0, y - 11.0 + n, 3.0, 1.0, d);
        if j > 1 {
            x.rect(cx - w / 2.0 + 1.0, y - 11.0 + n, 2.0, 1.0, l);
        }
    }
    x.rect(cx - 2.0, y - 10.0, 4.0, 2.0, d);
    x.rect(cx - 11.0, y - 3.0, 22.0, 3.0, band);
    x.rect(cx - 1.5, y - 3.0, 3.0, 3.0, GOLD);
    x.rect(cx - 17.0, y, 34.0, 2.0, c);
    x.rect(cx - 15.0, y + 2.0, 30.0, 1.0, d);
    for (a, b, w) in [(-20.0, -1.0, 5.0), (15.0, -1.0, 5.0), (-21.0, -3.0, 3.0), (18.0, -3.0, 3.0)] {
        x.rect(cx + a, y + b, w, 2.0, c);
    }
}
pub(super) fn scarf(x: &mut Px, cx: f64, y: f64, c: C) {
    let d = dark(c, 0.3);
    for j in 0..9 {
        let w = 30.0 - j as f64 * 3.2;
        x.rect(cx - w / 2.0, y + j as f64, w, 1.0, if j % 3 == 2 { d } else { c });
    }
    for (a, b) in [(-9.0, 1.0), (0.0, 2.0), (8.0, 1.0), (-4.0, 4.0), (4.0, 4.0)] {
        x.dot(cx + a, y + b, 0xFFE9D6);
    }
}
/// A sheriff's star, turned by `turn`.
pub(super) fn star(x: &mut Px, cx: f64, cy: f64, rad: f64, turn: f64) {
    let (far, fifth) = (rad.ceil() as i32, TAU / 5.0);
    for j in -far..=far {
        for i in -far..=far {
            let (n, m) = (i as f64, j as f64);
            let a = (m.atan2(n) + turn + PI / 2.0).rem_euclid(fifth) - fifth / 2.0;
            if n.hypot(m) <= rad * 0.45 / (1.0 - 0.55 * a.abs() / (fifth / 2.0)).max(0.45) {
                x.dot(cx + n, cy + m, if n + m < -rad * 0.25 { PALE_GOLD } else { GOLD });
            }
        }
    }
}
pub(super) fn cactus(x: &mut Px, px: f64, y: f64, h: f64, c: C) {
    let d = dark(c, 0.35);
    x.rect(px - 2.0, y - h, 5.0, h, c);
    x.rect(px + 1.0, y - h, 2.0, h, d);
    x.rect(px - 1.0, y - h - 1.0, 3.0, 1.0, c);
    x.rect(px - 7.0, y - h * 0.55, 5.0, 3.0, c);
    x.rect(px - 7.0, y - h * 0.8, 3.0, h * 0.27, c);
    x.rect(px + 3.0, y - h * 0.4, 5.0, 3.0, d);
    x.rect(px + 6.0, y - h * 0.66, 3.0, h * 0.28, d);
}
/// A flat-topped hill of rock.
pub(super) fn mesa(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    let d = dark(c, 0.22);
    x.rect(px, y - h, w, h, c);
    x.rect(px - 2.0, y - h * 0.62, w + 4.0, h * 0.62, c);
    x.rect(px - 5.0, y - h * 0.25, w + 10.0, h * 0.25, c);
    x.rect(px + w * 0.7, y - h, w * 0.3, h, d);
    let mut i = 2.0;
    while i < h {
        x.rect(px, y - h + i, w, 1.0, d);
        i += 4.0;
    }
}
pub(super) fn tumbleweed(x: &mut Px, cx: f64, cy: f64, rad: f64, t: f64) {
    for i in 0..5 {
        let (s, z) = (t + i as f64 * 1.26).sin_cos();
        x.ring(cx + z * rad * 0.3, cy + s * rad * 0.3, rad * 0.66, if i % 2 != 0 { 0x8A5A2E } else { 0xC08A48 });
    }
}
/// The dark of a face under a hat, for pale eyes.
pub(super) fn shade(x: &mut Px, cx: f64, cy: f64, w: f64) {
    for j in 0..20 {
        let n = j as f64;
        let w = if j < 15 { w } else { w * (1.0 - 0.08 * (n - 14.0)) };
        x.rect(cx - w / 2.0, cy - 8.0 + n, w, 1.0, if j < 3 { 0x170B12 } else { 0x2A1620 });
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Look {
    Mean,
    Wide,
    Dizzy,
}
/// What a bandit is up to.
#[derive(Clone, Copy)]
pub(super) struct Mood {
    pub look: Look,
    pub hat: bool,
    /// hands up
    pub up: bool,
    /// its fingers are itching
    pub twitch: bool,
    /// which foot is off the ground (more or less than nought), and how far to the left it looks
    pub step: f64,
    pub left: f64,
}
pub(super) const MEAN: Mood = Mood { look: Look::Mean, hat: true, up: false, twitch: false, step: 0.0, left: 0.0 };
/// A bug of a bandit, standing here: a hat, feelers, and a bandana over its nose. `s`: how big; `kind`: which colours.
pub(super) fn bandit(x: &mut Px, px: f64, y: f64, s: f64, kind: usize, m: Mood) {
    const SHELLS: [[C; 2]; 8] = [
        [0x7E4FB8, 0x4F2E80], [0x3F9A5C, 0x256239], [0xC2523C, 0x7E2E22], [0x3F78B8, 0x254A78],
        [0xC9862E, 0x7E5118], [0x2F9A98, 0x1C5F62], [0xB84E86, 0x742C54], [0x7E8A3A, 0x4C5420],
    ];
    const BLACK: C = 0x1A1016;
    let [c, d] = SHELLS[kind % 8];
    let mut b = |a: f64, up: f64, w: f64, h: f64, c: C| x.rect(px + a * s, y + up * s, (w * s).max(1.0), (h * s).max(1.0), c);
    for q in [-1.0, 1.0] {
        let lift = if q * m.step > 0.0 { -1.5 } else { 0.0 };
        b(q * 3.0 - 1.0, -4.0 + lift, 2.4, 4.0, 0x2A1A20);
        b(q * 3.0 - 1.6, -1.0 + lift, 3.6, 1.4, BLACK);
    }
    for j in 0..11 {
        let w = 11.0 - (j as f64 - 5.0).abs() * 0.7;
        b(-w / 2.0, -15.0 + j as f64, w, 1.1, if j % 4 == 3 { d } else { c });
    }
    b(-6.0, -8.0, 12.0, 2.0, WOOD);
    b(-1.0, -8.0, 2.0, 2.0, GOLD);
    for q in [-1.0, 1.0] {
        b(if q < 0.0 { -8.0 } else { 6.0 }, if m.up { -18.0 } else { -13.0 }, 2.0, if m.up { 6.0 } else { 7.0 }, d);
        if !m.up {
            b(if q < 0.0 { -8.6 } else { 6.0 }, if m.twitch && q > 0.0 { -7.8 } else { -7.0 }, 2.6, 2.2, c);
        }
    }
    for j in 0..9 {
        let w = 12.0 - (j as f64 - 4.0).abs() * 0.9;
        b(-w / 2.0, -24.0 + j as f64, w, 1.1, c);
    }
    for q in [-1.0, 1.0] {
        b(q * 4.0 - 0.5, -28.0, 1.0, 4.0, d);
        b(q * 5.0 - 0.7, -29.0, 1.6, 1.6, d);
    }
    for q in [-1.0, 1.0] {
        if m.look == Look::Dizzy {
            b(q * 3.0 - 1.6, -22.0, 3.4, 3.4, PURE);
            b(q * 3.0 - 0.4, -21.0, 1.0, 1.0, BLACK);
            continue;
        }
        let wide = m.look == Look::Wide;
        b(q * 3.0 - 1.6, if wide { -23.0 } else { -22.0 }, 3.4, if wide { 4.4 } else { 2.6 }, PALE_GOLD);
        b(q * 3.0 - 0.6 - m.left, -21.5, 1.4, 1.8, BLACK);
        if !wide {
            b(q * 3.0 - 1.8, -23.0, 3.8, 1.2, d);
        }
    }
    b(-5.4, -18.6, 10.8, 3.0, 0x23182A);
    b(-2.0, -16.0, 4.0, 2.0, 0x23182A);
    if m.hat {
        b(-4.5, -31.0, 9.0, 6.0, 0x2B2030);
        b(-4.5, -27.0, 9.0, 1.4, 0xB8322F);
        b(-9.0, -25.5, 18.0, 1.8, 0x2B2030);
    }
}

/// A wooden house front: where it stands, how big, its colour. An empty `sign` is no sign.
pub(super) struct House {
    pub at: (f64, f64),
    pub size: (f64, f64),
    pub c: C,
    pub sign: &'static str,
    /// a step up in the middle of its top
    pub step: bool,
    pub door: f64,
    /// there's light in its windows
    pub lit: bool,
}
pub(super) const HOUSE: House = House { at: (0.0, 0.0), size: (0.0, 0.0), c: 0, sign: "", step: false, door: 8.0, lit: false };
pub(super) fn house(x: &mut Px, o: &House) {
    let ((px, foot), (w, h), c) = (o.at, o.size, o.c);
    let (d, l, beam) = (dark(c, 0.3), light(c, 0.2), dark(c, 0.45));
    x.rect(px, foot - h, w, h, c);
    let mut i = 3.0;
    while i < w {
        x.rect(px + i, foot - h, 1.0, h, d);
        i += 4.0;
    }
    if o.step {
        x.rect(px + w * 0.2, foot - h - 4.0, w * 0.6, 4.0, c);
        x.rect(px + w * 0.2, foot - h - 5.0, w * 0.6, 1.0, l);
    }
    x.rect(px - 1.0, foot - h - 1.0, w + 2.0, 2.0, l);
    x.rect(px - 2.0, foot - h * 0.52, w + 4.0, 2.0, beam);
    for q in [0.0, w - 2.0] {
        x.rect(px + q, foot - h * 0.5, 2.0, h * 0.5, beam);
    }
    if !o.sign.is_empty() {
        let wide = o.sign.len() as f64 * 4.0 + 3.0;
        x.rect(px + w / 2.0 - wide / 2.0, foot - h + 3.0, wide, 8.0, 0xF1DDB0);
        x.rect(px + w / 2.0 - wide / 2.0, foot - h + 10.0, wide, 1.0, 0xB58E52);
        x.words(o.sign, px + w / 2.0, foot - h + 4.5, 1.0, 0x4A2418, None, flat);
    }
    x.rect(px + w / 2.0 - o.door / 2.0, foot - h * 0.42, o.door, h * 0.42, 0x1F1218);
    for q in [0.12, 0.72] {
        x.rect(px + w * q, foot - h * 0.4, w * 0.16, h * 0.2, if o.lit { 0xFFD98A } else { 0x2A1A24 });
    }
}

// ------------------------------------------------------------------------------ the lasso ---

mod lasso {
    use super::*;
    const FULL: f64 = 6.6;
    const THROW: f64 = 6.75;
    const CATCH: f64 = 7.1;
    /// it's on the hat
    const PIN: f64 = 7.75;
    const END: f64 = 10.6;
    const Q: [f64; 4] = [2.2, 3.7, 5.2, FULL];
    /// the star flies past, one second each time
    const PAST: [f64; 3] = [1.5, 3.0, 4.5];
    pub const FILM: Film = Film { end: END, shake: |t| jolt(t, PIN, 1.6, 6.0), eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "Wild West", cells: row, few: 1, many: 1, best: 1, len: 11.4, win: 8.0,
        gates: |_| vec![(25, 1.4), (50, 2.9), (75, 4.4)], rest: 6.5, bar: (0.2, 6.85),
        label: "ROPING", lab: GOLD, col: |_, _| RUST, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn passing(t: f64) -> Option<(usize, f64)> {
        PAST.iter().copied().enumerate().find(|a| t >= a.1 && t <= a.1 + 1.0)
    }
    fn star_at(n: &Now) -> Option<(f64, f64)> {
        let t = n.t;
        if let Some((i, a)) = passing(t) {
            let u = t - a;
            let x = mix(-10.0, 90.0, if i % 2 != 0 { 1.0 - u } else { u });
            return Some((x, 14.0 + i as f64 * 3.0 - 8.0 * (PI * u).sin() + 2.0 * (u * 20.0).sin()));
        }
        if t <= 5.7 || t >= PIN {
            return None;
        }
        let (x, y) = (mix(92.0, 68.0, ease((t - 5.7) / 0.6)), 15.0 + 2.5 * (n.c * 6.0).sin());
        if t <= CATCH {
            return Some((x, y));
        }
        let k = ease((t - CATCH) / (PIN - CATCH));
        Some((mix(x, 40.0, k), mix(y, 20.0, k) - 7.0 * (PI * k).sin()))
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        let mut t = 0.9;
        while t < THROW {
            let p = quarters(t, &Q);
            s.push((t * 1000.0, 300.0, 900.0, 110.0, 0.10 + 0.05 * p, Hiss));
            t += mix(0.42, 0.17, p);
        }
        for a in PAST {
            s.extend([(a * 1000.0, 1800.0, 2600.0, 260.0, 0.10, Sine), (a * 1000.0 + 260.0, 2600.0, 1700.0, 300.0, 0.08, Sine)]);
        }
        for i in 0..6 {
            let hz = if i % 2 != 0 { 147.0 } else { 196.0 };
            s.push((700.0 + i as f64 * 950.0, hz, hz, 160.0, 0.12, Square));
        }
        let (c, p) = (CATCH * 1000.0, PIN * 1000.0);
        s.extend([(THROW * 1000.0, 1500.0, 300.0, 340.0, 0.26, Hiss), (c, 1568.0, 1568.0, 90.0, 0.16, Square), (c + 60.0, 240.0, 130.0, 200.0, 0.2, Sine)]);
        s.extend([(p, 2093.0, 2093.0, 260.0, 0.18, Sine), (p, 3136.0, 3136.0, 360.0, 0.10, Sine), (p, 130.0, 60.0, 200.0, 0.25, Sine)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.8);
        e.y = on * mix(21.0, 6.0, ease((t - PIN - 0.1) / 0.4));
        if let Some(s) = star_at(n) {
            let v = match passing(t) {
                Some((_, a)) => ease((t - a) / 0.3).min(1.0 - ease((t - a - 0.7) / 0.3)),
                None => ease((t - 5.7) / 0.4) * mix(1.0, 0.3, ease((t - CATCH) / 0.4)),
            };
            e.x += on * v * (s.0 - 40.0) * 0.45;
            e.y += on * v * (s.1 - 40.0) * 0.12 * (1.0 - ease((t - CATCH) / (PIN - CATCH)));
        }
        if t > 5.9 && t < THROW {
            e.open *= mix(1.0, 0.55, ease((t - 5.9) / 0.3));
        }
        e.blink(t, 2.6);
        e.blink(t, PIN + 0.02);
        e.joyful(t, PIN + 0.35, END - 0.5, 12.0);
        vec![e]
    }
    fn desert(x: &mut Px) {
        x.bands(80.0, 0.0, 58.0, &DUSK);
        x.disc(58.0, 50.0, 13.0, 0xFFD97A);
        x.disc(58.0, 50.0, 11.0, CREAM);
        mesa(x, 3.0, 58.0, 14.0, 20.0, 0x8E3B44);
        mesa(x, 28.0, 58.0, 9.0, 11.0, 0xA34A47);
        mesa(x, 64.0, 58.0, 18.0, 15.0, 0x8E3B44);
        x.rect(0.0, 57.0, 80.0, 23.0, 0xC9743C);
        for i in 0..26 {
            let m = i as f64;
            x.rect(rnd(m) * 80.0, 58.0 + rnd(m + 40.0) * 22.0, 2.0 + rnd(m + 7.0) * 4.0, 1.0, if i % 2 != 0 { 0xB05F32 } else { 0xE09353 });
        }
        cactus(x, 8.0, 64.0, 20.0, 0x3E7A4A);
        cactus(x, 73.0, 62.0, 13.0, 0x356B42);
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, (cx, cy)) = (n.t, mid[0]);
        x.stamp(&pic("west desert", 80, 80, (0.0, 0.0), desert), 0.0, 0.0);
        tumbleweed(x, (n.c * 24.0) % 150.0 - 20.0, 62.0 - 5.0 * (n.c * 3.4).sin().abs(), 5.0, n.c * 5.0);
        hat(f, cx, cy - 10.0, LEATHER, 0xB8322F);
        scarf(f, cx, cy + 12.0, 0xC9342F);
        // the rope: faster with every quarter, and it goes on spinning while it waits
        let turn = t * mix(7.0, 19.0, quarters(t, &Q)) + (n.c - t) * 12.0;
        let (s, hand, done) = (star_at(n), (cx + 20.0, cy + 15.0), t > PIN + 0.1);
        if !done {
            let mut l = [cx, cy - 27.0 + turn.sin() * 1.2, 14.0, 3.6];
            if let (true, Some(s)) = (t > THROW, s) {
                let k = ease((t - THROW) / (CATCH - THROW));
                l = [mix(l[0], s.0, k), mix(l[1], s.1, k), mix(14.0, if t > CATCH { 4.0 } else { 9.0 }, k), mix(3.6, 5.0, k)];
            }
            let a = if t < THROW { turn } else { 0.0 };
            let (jx, jy, k) = (l[0] + a.cos() * l[2], l[1] + a.sin() * l[3], keys(t, &[(0.7, 0.0), (1.1, 1.0)]));
            if k > 0.0 {
                for (c, low) in [(WOOD, 1.0), (ROPE, 0.0)] {
                    for i in 0..=22 {
                        let u = i as f64 / 22.0;
                        if u <= k {
                            f.rect(mix(hand.0, jx, u) + (PI * u).sin() * (8.0 + 3.0 * (turn * 0.5).sin()), mix(hand.1, jy, u) + low, 1.5, 1.0, c);
                        }
                    }
                    f.ring_by(l[0], l[1] + low, (l[2] * k, l[3] * k), c, 1.0);
                }
            }
            f.rect(hand.0 - 2.0, hand.1 - 2.0, 5.0, 5.0, LEATHER);
            if let Some(s) = s {
                star(f, s.0, s.1, 6.0, if t < CATCH { n.c * 5.0 } else { 0.0 });
                if t < CATCH {
                    for i in 1..5 {
                        if (r(n.c * 30.0) as i64 + i) % 2 != 0 {
                            let i = i as f64;
                            f.dot(s.0 - if t % 3.0 < 1.5 { i * 3.0 } else { -i * 3.0 }, s.1 + rnd(i + r(n.c * 12.0)) * 5.0 - 2.0, PALE_GOLD);
                        }
                    }
                }
            }
        } else {
            star(f, cx, cy - 16.0, 5.6, 0.0);
        }
        f.burst(t, PIN, (cx, cy - 16.0), 34, 60.0, &[PALE_GOLD, GOLD, PURE], 0.7, 20.0, 0.0);
        if t > 8.05 {
            f.words("NEW SHERIFF", 40.0, 57.0, 1.0, CREAM, Some(INK), drop_in(t, 8.05, 4.0));
            if t > 8.5 {
                f.words(n.new(), 40.0, 65.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}

// -------------------------------------------------------------------------- runaway train ---

mod train {
    use super::*;
    const FULL: f64 = 6.7;
    const JUMP: f64 = 7.05;
    const END: f64 = 11.2;
    const REST: f32 = 5.8;
    const Q: [f64; 4] = [2.3, 3.8, 5.3, FULL];
    const CARS: [C; 7] = [0x3E8C67, 0x6B6F8E, 0xC28A35, 0x7A4FA0, 0xB5574A, 0x3C7FA6, 0x8C8A3E];
    /// Everyone's hat and its band.
    const RIDERS: [(C, C); 8] = [
        (LEATHER, 0x40D6BF), (0x4B3A58, 0xB8322F), (0xA8692F, 0x5B45B5), (0x3B4A6B, 0xFF9E8C),
        (0x2F5B4C, 0xF0B64A), (0xD8C3A0, 0x2F6FA8), (0x6E2F35, 0xF2E6C8), (0x5C5F6B, 0xC6A6FF),
    ];
    const fn film<const MANY: usize>() -> Film {
        Film { end: END, shake: |t| (0..MANY).map(|i| jolt(t, lands(middle(i), MANY), 1.5, 12.0)).sum(), eyes, paint, over: None }
    }
    /// For two of them, for three, and so on: each number lands at times of its own.
    pub static FILMS: [Film; 7] = [film::<2>(), film::<3>(), film::<4>(), film::<5>(), film::<6>(), film::<7>(), film::<8>()];
    pub const SCENE: Scene = Scene {
        name: "Wild West", cells: row, few: 2, many: 8, best: 4, len: 12.0, win: 8.9,
        // (four coals for any number of them, each all the way up the train. The second one is before somebody blinks)
        gates: |_| waits(&[1.4, 2.78, 4.4]), rest: REST, bar: (0.2, 6.9),
        label: "STEAM", lab: GOLD, col: |_, _| RUST, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |t, n| along(t, n, 1.0, 5.30), draw: |p, a| show(p, a, a.who.len(), &FILMS[a.who.len() - 2]), sound,
    };
    fn middle(i: usize) -> f64 {
        i as f64 * 80.0 + 40.0
    }
    /// A longer train goes faster over a wider gap: so the jump takes as long.
    fn longer(many: usize) -> f64 {
        (many as f64 / 4.0).max(1.0)
    }
    /// How fast it goes at the jump, and how wide the gap is where the bridge was.
    fn fast(many: usize) -> f64 {
        330.0 * longer(many)
    }
    fn wide(many: usize) -> f64 {
        165.0 * longer(many)
    }
    fn speed(t: f64, many: usize) -> f64 {
        let fast = fast(many);
        keys(t, &[(0.5, 0.0), (1.3, 70.0), (2.3, 110.0), (3.8, 160.0), (5.3, 215.0), (6.7, fast), (8.6, fast), (10.6, 60.0)])
    }
    /// How far it has come. While it waits, it rolls on.
    fn gone(n: &Now) -> f64 {
        static SUMS: [OnceLock<Vec<f64>>; 9] = [const { OnceLock::new() }; 9];
        let sums = SUMS[n.many].get_or_init(|| {
            let mut far = 0.0;
            std::iter::once(0.0).chain((1..=1300).map(|i| {
                far += speed(i as f64 / 100.0, n.many) / 100.0;
                far
            })).collect()
        });
        let q = cl(n.t / 13.0) * 1300.0;
        let i = (q as usize).min(1299);
        mix(sums[i], sums[i + 1], q - i as f64) + (n.c - n.t) * 140.0
    }
    /// Its rattling, in radians: no wilder for a long train.
    fn rattle(n: &Now, i: usize) -> f64 {
        n.t * speed(n.t, n.many).min(330.0) * 0.16 + (n.c - n.t) * 22.0 + i as f64 * 1.9
    }
    fn takes_off(x: f64, many: usize) -> f64 {
        JUMP + (many as f64 * 80.0 + 15.0 - x) / fast(many) - 0.08
    }
    fn lands(x: f64, many: usize) -> f64 {
        JUMP + (many as f64 * 80.0 + 20.0 + wide(many) - x) / fast(many) + 0.1
    }
    /// How high whatever is at `x` is over the gap.
    fn high(t: f64, x: f64, many: usize) -> f64 {
        let a = takes_off(x, many);
        12.0 * (PI * cl((t - a) / (lands(x, many) - a))).sin()
    }
    /// How long the coal takes from one hat to the next: it's always as long on its way.
    fn hop(many: usize) -> f64 {
        0.54 / (many - 1) as f64
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s = vec![];
        let (mut t, mut i) = (0.7, 0);
        while t < END {
            if !(t > JUMP && t < JUMP + 1.2) {
                s.extend([(t * 1000.0, if i % 2 != 0 { 210.0 } else { 170.0 }, 90.0, 55.0, 0.15, Hiss), (t * 1000.0 + 45.0, 1200.0, 600.0, 40.0, 0.06, Hiss)]);
            }
            t += cl(30.0 / speed(t, many).max(60.0));
            i += 1;
        }
        for q in Q {
            for c in 0..many {
                let (c, up) = (c as f64, c as f64 * 330.0 / (many - 1) as f64);
                s.push(((q - 0.75 + c * hop(many)) * 1000.0, 400.0 + up, 500.0 + up, 60.0, if many > 4 { 0.11 } else { 0.13 }, Square));
            }
            s.push((q * 1000.0, 300.0, 1100.0, 300.0, 0.2, Hiss));
        }
        // the whistle
        for (a, long, loud) in [(900.0, 420.0, 0.11), (5600.0, 420.0, 0.11), (8500.0, 300.0, 0.10)] {
            s.extend([(a, 880.0, 870.0, long, loud, Square), (a, 1108.0, 1096.0, long, loud - 0.02, Square)]);
        }
        let j = JUMP * 1000.0;
        s.extend([(j, 1500.0, 1500.0, 160.0, 0.13, Square), (j + 200.0, 300.0, 1200.0, 800.0, 0.16, Sine), (j + 1050.0, 110.0, 45.0, 380.0, 0.36, Sine), (j + 1050.0, 900.0, 200.0, 300.0, 0.28, Hiss)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let (on, v) = (on(t, END), speed(t, n.many).min(330.0));
        (0..n.many).map(|i| {
            let (mut e, x, c) = (EYES, middle(i), i as f64);
            let j = high(t, x, n.many);
            e.size = small(t, END, 0.78);
            e.y = on * (4.0 - j * SQ + 1.5 * rattle(n, i).sin() * cl(v / 200.0));
            e.x = if i == n.many - 1 { on * -16.0 } else { 0.0 };
            e.roll = on * -0.03 * cl(v / 300.0);
            if j > 0.0 {
                e.roll -= on * 0.12 * (PI * cl((t - takes_off(x, n.many)) / 0.68)).cos();
                e.size *= 1.0 + 0.12 * j / 12.0;
            }
            for q in Q {
                let a = q - 0.75 + c * hop(n.many);
                e.x += on * 8.0 * hill(t, a - 0.1, a + 0.25);
                e.y -= on * 7.0 * hill(t, a - 0.05, a + 0.22);
            }
            e.x += on * 14.0 * keys(t, &[(6.72, 0.0), (6.87, 1.0), (7.0, 1.0), (7.2, 0.0)]);
            e.blink(t, 1.6 + c * 0.4);
            // (the eighth one not just when it waits)
            let late = 4.2 + c * 0.21;
            e.blink(t, if i == 7 { late.max(REST as f64 + 0.01) } else { late });
            e.joyful(t, 8.65 + c * 0.08, END - 0.4, 14.0);
            e
        }).collect()
    }
    fn wheel(x: &mut Px, px: f64, y: f64, rad: f64, a: f64) {
        const BRASS: C = 0xC9924A;
        x.disc(px, y, rad, 0x23182A);
        x.ring(px, y, rad, BRASS);
        for i in 0..2 {
            let (s, c) = (a + i as f64 * 1.57).sin_cos();
            let (c, s) = (c * rad * 0.8, s * rad * 0.8);
            x.line(px - c, y - s, px + c, y + s, BRASS);
        }
    }
    /// The desert going by, the further off the slower.
    fn desert(n: &Now, x: &mut Px, far: f64) {
        let by = |place: f64, slow: f64, round: f64, left: f64| (place - far * slow).rem_euclid(round) - left;
        let w = n.w;
        // (as many hills and cactuses as it takes, and how far it is till they come round again)
        let round = |more: f64, apart: f64| ((w + more) / apart).ceil();
        let (tall, low, green) = (round(198.0, 74.0), round(340.0, 110.0), round(165.0, 97.0));
        // (the sun is between two of them)
        let sun = if n.many == 2 { 72.0 } else { w / 2.0 + 62.0 };
        x.bands(w, 0.0, 60.0, &DUSK);
        x.disc(sun, 44.0, 17.0, 0xFFD97A);
        x.disc(sun, 44.0, 14.0, CREAM);
        for i in 0..tall as i32 {
            let m = i as f64;
            mesa(x, by(m * 74.0, 0.08, tall * 74.0, 90.0), 62.0, 22.0 + rnd(m) * 20.0, 14.0 + rnd(m + 3.0) * 16.0, 0xA34A47);
        }
        for i in 0..low as i32 {
            let m = i as f64;
            mesa(x, by(m * 110.0, 0.25, low * 110.0, 120.0), 66.0, 26.0 + rnd(m + 9.0) * 26.0, 9.0 + rnd(m + 5.0) * 12.0, 0x7E3040);
        }
        x.rect(0.0, 64.0, w, 16.0, 0xC9743C);
        for i in 0..n.many * 10 {
            let m = i as f64;
            x.rect(by(rnd(m) * (w + 40.0), 1.0, w + 40.0, 20.0), 71.0 + rnd(m + 20.0) * 9.0, 4.0 + rnd(m) * 5.0, 1.0, if i % 2 != 0 { 0xB05F32 } else { 0xE09353 });
        }
        for i in 0..green as i32 {
            let m = i as f64;
            cactus(x, by(m * 97.0 + 30.0, 0.6, green * 97.0, 60.0), 65.0, 9.0 + rnd(m) * 8.0, 0x2F6340);
        }
        for i in -1..n.many as i32 * 10 + 2 {
            x.rect(i as f64 * 8.0 - far % 8.0, 69.0, 4.0, 2.0, WOOD);
        }
        x.rect(0.0, 67.0, w, 1.0, 0xE6E9F2);
        x.rect(0.0, 68.0, w, 1.0, 0x8A8FA3);
        gap(n, x);
    }
    fn gap(n: &Now, x: &mut Px) {
        let (w, wide) = (n.w, wide(n.many));
        let left = w + 20.0 - fast(n.many) * (n.t - JUMP);
        if n.t <= JUMP - 0.2 || left >= w + 10.0 || left <= -wide - 10.0 {
            return;
        }
        let (a, b) = (r(left).max(0.0), r(left + wide).min(w));
        if b <= a {
            return;
        }
        x.with(|x| {
            x.only(a, 60.0, b - a, 20.0);
            x.bands(w, 60.0, 80.0, &[0x8E3B44, 0x6B2C41, 0x472241, 0x2E1A3A]);
            x.rect(0.0, 77.0, w, 3.0, 0x3E8FC2);
            for i in 0..(w / 11.0).ceil() as i32 {
                x.rect((i as f64 * 11.0 + n.c * 40.0) % w, 78.0, 4.0, 1.0, 0x9ED8F5);
            }
        });
        for (px, s) in [(left, -1.0), (left + wide, 1.0)] {
            x.rect(px - if s > 0.0 { 0.0 } else { 6.0 }, 64.0, 6.0, 16.0, 0xA85A33);
            x.rect(px - if s > 0.0 { 1.0 } else { 5.0 }, 66.0, 6.0, 2.0, 0xE6E9F2);
            x.line_by(px, 68.0, px - s * 5.0, 72.0, WOOD, 2.0);
        }
    }
    /// One of those behind the engine. `y`: how much lower than it stands; `j`: the same for its wheels.
    fn car(f: &mut Px, i: usize, c: C, y: f64, j: f64, turn: f64) {
        let x = i as f64 * 80.0;
        f.rect(x + 4.0, 49.0 + y, 72.0, 3.0, light(c, 0.3));
        f.rect(x + 6.0, 52.0 + y, 68.0, 10.0, c);
        for i in 0..8 {
            f.rect(x + 9.0 + i as f64 * 8.0, 53.0 + y, 1.0, 8.0, dark(c, 0.3));
        }
        f.rect(x + 6.0, 61.0 + y, 68.0, 2.0, 0x23182A);
        f.rect(x + 74.0, 59.0 + y, 12.0, 2.0, 0x23182A);
        f.rect(x + 30.0, 54.0 + y, 20.0, 6.0, 0x2A1A20);
        f.words(["0", "1"][i % 2], x + 40.0, 54.5 + y, 1.0, GOLD, None, flat);
        wheel(f, x + 18.0, 65.0 + j, 4.4, turn);
        wheel(f, x + 62.0, 65.0 + j, 4.4, turn);
        if i == 0 {
            for i in 0..9 {
                let odd = i % 2 != 0;
                f.disc(x + 16.0 + i as f64 * 6.0, 48.0 + y - if odd { 1.0 } else { 0.0 }, 2.6, if odd { 0x1B1822 } else { 0x33303F });
            }
        }
    }
    /// The one in front, from `left` on. `fire`: how hot it is, 0 to 1.
    fn engine(f: &mut Px, left: f64, y: f64, j: f64, far: f64, fire: f64) {
        const IRON: C = 0x2B2D42;
        const STEEL: C = 0x55597C;
        const BRASS: C = 0xC9924A;
        for (x, up, w, h, c) in [
            (4.0, 49.0, 40.0, 14.0, 0xB8322F), (4.0, 49.0, 40.0, 2.0, 0xE9685F), (44.0, 45.0, 28.0, 17.0, IRON), (44.0, 45.0, 28.0, 3.0, STEEL),
            (50.0, 45.0, 2.0, 17.0, GOLD), (64.0, 45.0, 2.0, 17.0, GOLD), (61.0, 30.0, 7.0, 15.0, IRON), (59.0, 27.0, 11.0, 4.0, STEEL), (72.0, 48.0, 3.0, 6.0, GOLD),
        ] {
            f.rect(left + x, up + y, w, h, c);
        }
        f.line_by(left + 72.0, 63.0 + y, left + 79.0, 67.0 + y, BRASS, 2.0);
        f.rect(left + 72.0, 61.0 + y, 7.0, 2.0, BRASS);
        f.disc(left + 24.0, 56.0 + y, 4.0, blend(0x5A1A10, 0xFFC05A, fire));
        f.disc(left + 24.0, 57.0 + y, 2.4, blend(0x8A2A10, PALE_GOLD, fire));
        wheel(f, left + 14.0, 65.0 + j, 4.6, far * 0.2);
        wheel(f, left + 34.0, 65.0 + j, 4.6, far * 0.2);
        wheel(f, left + 58.0, 66.0 + j, 3.6, far * 0.25);
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, far) = (n.t, gone(n));
        desert(n, x, far);
        let puffs = r(34.0 * longer(n.many));
        for i in 0..puffs as i32 {
            let m = i as f64;
            let q = (n.c * 1.15 + m / puffs) % 1.0;
            x.disc(n.w - 15.0 - q * (50.0 + speed(t, n.many) * 0.95), 27.0 - high(t, n.w - 20.0, n.many) - 9.0 * q - 5.0 * (m * 2.1).sin() * q, 2.0 + 7.0 * q, if i % 3 != 0 { 0xD9C2C4 } else { 0xB898A4 });
        }
        // the train, over the foot of the eyes
        for i in 0..n.many {
            let j = -r(high(t, middle(i), n.many));
            let y = j + r(rattle(n, i).sin() * 0.6);
            if i < n.many - 1 {
                car(f, i, CARS[i], y, j, far * 0.2);
            } else {
                engine(f, i as f64 * 80.0, y, j, far, 0.4 + 0.6 * quarters(t, &Q));
            }
        }
        for ((cx, cy), (c, band)) in mid.iter().zip(RIDERS) {
            hat(f, *cx, cy - 10.5, c, band);
        }
        // a coal goes from hat to hat, up to the fire
        let fire = n.w - 56.0;
        for (i, q) in Q.iter().enumerate() {
            let u = (t - q + 0.8) / 0.8;
            if (0.0..=1.0).contains(&u) {
                let s = u * (n.many as f64 - 0.55);
                let (from, k) = (s.floor() * 80.0 + 40.0, s % 1.0);
                let (px, y) = (mix(from, (from + 80.0).min(fire), k), 44.0 - 22.0 * (PI * k).sin());
                f.disc(px, y, 4.0, 0x17141F);
                f.disc(px - 1.0, y - 1.0, 2.0, 0x4B4860);
            }
            f.burst(t, *q, (fire, 54.0), 26, 50.0, &[0xFFE08A, 0xFF9A3C, 0xD9482B], 0.5, 20.0, i as f64 * 9.0);
        }
        for i in 0..n.many {
            f.burst(t, lands(middle(i), n.many) - 0.02, (middle(i), 68.0), 22, 55.0, &[0xE7B48A, 0xC9743C, PURE], 0.6, 10.0, i as f64 * 30.0);
        }
        if t > 8.9 {
            f.words("YEEHAW!", n.w / 2.0, 3.0, 3.0, CREAM, Some(INK), drop_in(t, 8.9, 6.0));
            if t > 9.3 {
                f.words(n.new(), n.w / 2.0, 67.5, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}
pub const SOLO: Scene = lasso::SCENE;
pub const GROUP: Scene = train::SCENE;

#[cfg(test)]
#[test]
fn theme_west() {
    super::tests::same_as_film("west", &lasso::FILM, &train::FILMS[2]);
    super::tests::sounds_like_film("west", [&SOLO, &GROUP]);
}
