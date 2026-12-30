//! The Quest. The Sealed Door: a lamp, a bomb, an arrow and a key each find a gem, and four gems open the door. Bring Back The
//! Light: a sunbeam goes from room to room as each clears the way for it, till it wakes the whole land.

use super::gear::{feather, gem, hood, robe};
use super::kit::*;
use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, put, show, tune};

const CREAM: C = 0xFFF6D0;
const PALE_GOLD: C = 0xFFF1B8;
const BRASS: C = 0xB9A06A;
const FACE: C = 0x171326;
const DUST: [C; 2] = [0x8A8FA6, 0x5E6480];

/// A brick wall from nought to (`w`, `h`); `seed` says which bricks catch the light.
fn bricks(x: &mut Px, w: f64, h: f64, c: C, seed: i32) {
    let (d, l) = (dark(c, 0.35), light(c, 0.14));
    x.rect(0.0, 0.0, w, h, c);
    for j in 0..(h / 6.0).ceil() as i32 {
        let y = j as f64 * 6.0;
        x.rect(0.0, y, w, 1.0, d);
        for i in 0..(w / 12.0).ceil() as i32 + 1 {
            let a = (i * 12 + j % 2 * 6) as f64;
            if a < w {
                x.rect(a, y, 1.0, 6.0, d);
                if rnd((i * 7 + j * 13 + seed) as f64) > 0.7 {
                    x.rect(a + 1.0, y + 1.0, (w - a - 1.0).min(10.0), 1.0, l);
                }
            }
        }
    }
}
fn torch(x: &mut Px, px: f64, y: f64, t: f64, lit: bool) {
    x.rect(px - 1.0, y, 3.0, 7.0, 0x6B4526);
    x.rect(px - 2.0, y - 1.0, 5.0, 2.0, 0x3A2A22);
    if !lit {
        return;
    }
    let h = 5.0 + 1.5 * (t * 17.0 + px).sin();
    for j in 0..h.ceil() as i32 {
        let j = j as f64;
        let w = (1.0 - j / h) * 3.0 + 0.5;
        x.rect(px - w + 0.5 + (t * 13.0 + j).sin() * 0.5, y - 2.0 - j, 2.0 * w, 1.0, if j < h * 0.4 { PALE_GOLD } else if j < h * 0.7 { GOLD } else { 0xF2803A });
    }
}
/// One of the explorers, with the middle of its eyes here.
fn explorer(x: &mut Px, f: &mut Px, (cx, cy): (f64, f64), hooded: C, robed: C, plume: C, wind: f64) {
    f.stamp(&robe(robed, 1.0), cx, cy + 11.0);
    x.rect(cx - 17.0, cy - 9.0, 34.0, 22.0, FACE);
    f.stamp(&hood(hooded), cx, cy);
    feather(f, cx + 2.0, cy - 11.0, plume, wind);
}
/// The bomb's fuse, still burning.
fn fuse(f: &mut Px, x: f64, y: f64, c: f64) {
    f.spark(x, y, if (c * 40.0).sin() > 0.0 { 2.0 } else { 1.0 }, 0xFFD36A);
}
/// Four notes going up as a gem is found, `up` twelfths of an octave higher than the first time.
fn found(a: f64, notes: &[f64], up: f64, loud: f64) -> super::Notes {
    tune(a, &notes.iter().map(|n| n * 2f64.powf(up / 12.0)).collect::<Vec<_>>(), loud, 75.0, Square)
}
const THEME: [f64; 8] = [294.0, 0.0, 440.0, 0.0, 392.0, 349.0, 330.0, 0.0];
const WON: [f64; 8] = [392.0, 440.0, 494.0, 523.0, 0.0, 659.0, 784.0, 1047.0];

// ------------------------------------------------------------------------- the sealed door ---

mod door {
    use super::*;
    const FULL: f64 = 7.0;
    const BANG: f64 = 3.65;
    const OPEN: f64 = 7.65;
    const END: f64 = 11.7;
    const Q: [f64; 4] = [2.4, 3.9, 5.4, FULL];
    const GEMS: [C; 4] = [0xFF6B5E, 0x4FC3F7, 0x7BE07B, 0xFFC740];
    /// where each gem is found, and where it goes in the door
    const FROM: [(f64, f64); 4] = [(12.0, 24.0), (12.0, 46.0), (69.0, 44.0), (40.0, 8.0)];
    const TO: [f64; 4] = [26.0, 35.0, 45.0, 54.0];
    pub const FILM: Film = Film { end: END, shake: |t| jolt(t, BANG, 2.0, 7.0) + if t > OPEN && t < 8.5 { 0.7 } else { 0.0 }, eyes, paint, over: None };
    // (it waits with the lamp not lit yet, the fuse burning, the bow drawn, and the key in the lock)
    pub const SCENE: Scene = Scene {
        name: "The Quest", cells: row, few: 1, many: 1, best: 1, len: 12.4, win: 10.05,
        gates: |_| vec![(25, 1.6), (50, 3.5), (75, 4.87)], rest: 6.55, bar: (0.2, 7.3),
        label: "GEMS", lab: 0x7BE07B, col: |_, _| 0x4FB86A, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn sound(b: &mut Beat, _: usize) {
        let mut s = tune(0.8, &THEME, 0.08, 170.0, Sine);
        s.extend([(1700.0, 500.0, 900.0, 120.0, 0.12, Sine), (1950.0, 900.0, 300.0, 300.0, 0.2, Hiss), (2050.0, 900.0, 300.0, 300.0, 0.16, Hiss)]);
        s.extend((0..5).map(|i| (3000.0 + i as f64 * 120.0, 1500.0, 1400.0, 40.0, 0.12, Hiss)));
        s.extend([(3650.0, 900.0, 80.0, 420.0, 0.4, Hiss), (3650.0, 120.0, 40.0, 380.0, 0.32, Sine), (4950.0, 300.0, 900.0, 90.0, 0.14, Hiss), (5120.0, 1200.0, 700.0, 80.0, 0.22, Square)]);
        s.extend([(6350.0, 1400.0, 1500.0, 60.0, 0.12, Square), (6700.0, 500.0, 420.0, 80.0, 0.22, Square), (6800.0, 300.0, 260.0, 120.0, 0.22, Square)]);
        for (i, a) in Q.iter().enumerate() {
            s.extend(found(*a, &[523.0, 659.0, 784.0, 1047.0], i as f64, 0.13));
        }
        s.extend([(OPEN * 1000.0, 70.0, 45.0, 900.0, 0.34, Sine), (OPEN * 1000.0, 300.0, 120.0, 900.0, 0.2, Hiss)]);
        s.extend(tune(8.75, &WON, 0.13, 120.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.52);
        e.y = on * (52.0 - 6.0 * ease((t - 9.0) / 0.4));
        // what it looks at
        for (a, b, x, y) in [(1.65, 2.3, -9.0, -6.0), (2.9, 4.0, -13.0, -2.0), (4.6, 5.4, 12.0, -8.0), (6.2, 7.0, 3.0, -10.0), (7.6, 8.8, 0.0, -8.0)] {
            let k = keys(t, &[(a, 0.0), (a + 0.15, 1.0), (b, 1.0), (b + 0.15, 0.0)]);
            e.x += on * x * k;
            e.y += on * y * k;
        }
        if t > BANG - 0.13 && t < 3.9 {
            e.open *= 0.12;
        }
        e.blink(t, 4.3);
        e.blink(t, 5.9);
        if t > 8.0 && t < 9.0 {
            e.size *= 1.08;
        }
        e.joyful(t, 10.1, END - 0.35, 6.0);
        vec![e]
    }
    fn wall(lit: bool) -> C {
        if lit { 0x4A5268 } else { 0x2A3044 }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, (cx, cy)) = (n.t, n.c, mid[0]);
        let lit = t > 2.0;
        let room = pic(&format!("quest door {lit}"), 80, 80, (0.0, 0.0), |x| {
            bricks(x, 80.0, 60.0, wall(lit), 0);
            x.rect(0.0, 58.0, 80.0, 22.0, if lit { 0x3C3A48 } else { 0x232434 });
            for i in 0..20 {
                x.rect(rnd(i as f64) * 78.0, 60.0 + rnd(i as f64 + 30.0) * 19.0, 5.0, 1.0, if lit { 0x54505F } else { 0x2E2F42 });
            }
            if lit {
                x.glow(12.0, 22.0, 20, 0xC98A4A, 0.55);
                x.glow(68.0, 22.0, 20, 0xC98A4A, 0.55);
            }
        });
        x.stamp(&room, 0.0, 0.0);
        torch(x, 12.0, 24.0, c, t > 1.95);
        torch(x, 68.0, 24.0, c, t > 2.05);
        // the cracked wall on the left, or the hole behind it, and the target on the right
        if t < BANG {
            for (a, b, c, d) in [(8.0, 40.0, 14.0, 46.0), (14.0, 46.0, 11.0, 52.0), (14.0, 46.0, 20.0, 50.0), (8.0, 40.0, 5.0, 46.0)] {
                x.line(a, b, c, d, 0x171A28);
            }
        } else {
            x.disc(12.0, 47.0, 9.0, 0x0D0E18);
            x.oval(12.0, 47.0, 9.5, 7.0, 0x0D0E18);
        }
        for (rad, c) in [(5.0, 0xE8E2D0), (3.6, 0xC9463F), (1.8, 0xE8E2D0)] {
            x.disc(69.0, 44.0, rad, c);
        }
        the_door(x, t, c);
        for (i, ((a, b), to)) in FROM.into_iter().zip(TO).enumerate() {
            let u = (t - Q[i] + 0.35) / 0.35;
            if u > 0.0 && u < 1.0 {
                gem(f, mix(a, to, u), mix(b, 12.0, u) - 10.0 * (PI * u).sin(), 3.0, GEMS[i], c);
            }
            f.burst(t, Q[i], (to, 12.0), 12, 26.0, &[PURE, GEMS[i]], 0.45, 0.0, i as f64 * 11.0);
        }
        explorer(x, f, (cx, cy), 0x5B4FA8, 0x3E3A6E, 0xFF9E5E, c);
        tools(f, t, c, (cx, cy));
        if t > 9.0 {
            let k = ease((t - 9.0) / 0.4);
            let y = mix(26.0, cy - 34.0, k);
            if k >= 1.0 {
                for i in 0..8 {
                    let (s, z) = (i as f64 / 8.0 * TAU + c).sin_cos();
                    f.line(40.0 + z * 9.0, y + s * 9.0, 40.0 + z * 12.0, y + s * 12.0, PALE_GOLD);
                }
            }
            gem(f, 40.0, y, 7.0, 0xC79BFF, c);
        }
        if t > 10.05 {
            f.words("NEW POWER FOUND", 40.0, 58.0, 1.0, PALE_GOLD, Some(0x14101F), drop_in(t, 10.05, 3.0));
            if t > 10.5 {
                f.words(n.new(), 40.0, 66.0, 2.0, PURE, Some(0x14101F), flat);
            }
        }
    }
    /// Its two halves slide into the wall, and the great gem is behind them.
    fn the_door(x: &mut Px, t: f64, c: f64) {
        let o = ease((t - OPEN) / 0.9);
        x.rect(19.0, 3.0, 42.0, 55.0, 0x6E7690);
        x.rect(19.0, 3.0, 42.0, 1.0, 0xA6AEC6);
        x.rect(22.0, 6.0, 36.0, 52.0, CREAM);
        if o > 0.0 {
            for i in 0..9 {
                x.rect(23.0 + i as f64 * 4.0, 6.0, 2.0, 52.0, 0xFFE9A0);
            }
            gem(x, 40.0, 26.0, 7.0, 0xC79BFF, c);
        }
        x.with(|x| {
            x.only(22.0, 6.0, 36.0, 52.0);
            for left in [true, false] {
                let px = if left { 22.0 - 18.0 * o } else { 40.0 + 18.0 * o };
                x.rect(px, 6.0, 18.0, 52.0, 0x7A5A3C);
                for i in 0..4 {
                    x.rect(px + i as f64 * 5.0, 6.0, 1.0, 52.0, 0x573E28);
                }
                x.rect(px, 18.0, 18.0, 2.0, BRASS);
                x.rect(px, 44.0, 18.0, 2.0, BRASS);
                x.rect(px + if left { 17.0 } else { 0.0 }, 6.0, 1.0, 52.0, 0x2A1C12);
            }
        });
        if o < 0.95 {
            for (i, to) in TO.into_iter().enumerate() {
                let px = to + if i < 2 { -18.0 } else { 18.0 } * o;
                x.disc(px, 12.0, 3.6, 0x2B1D12);
                if t > Q[i] {
                    gem(x, px, 12.0, 3.0, GEMS[i], c);
                }
            }
        }
        if o > 0.0 {
            x.glow(40.0, 24.0, r(30.0 * o) as i32, PALE_GOLD, 0.5 * (1.0 - ease(t - 9.4)));
        }
    }
    /// The lamp, the bomb, the bow and the key, one after another.
    fn tools(f: &mut Px, t: f64, c: f64, (cx, cy): (f64, f64)) {
        if t > 1.0 && t < 2.3 {
            let u = t - 1.65;
            let k = cl(u / 0.3);
            f.rect(cx - 24.0, cy + 14.0, 1.0, 6.0, BRASS);
            f.rect(cx - 27.0, cy + 19.0, 7.0, 8.0, BRASS);
            f.rect(cx - 26.0, cy + 20.0, 5.0, 6.0, 0xFFD36A);
            if u > 0.0 && u < 0.4 {
                f.disc(mix(cx - 24.0, 12.0, k), mix(cy + 20.0, 22.0, k) - 8.0 * (PI * k).sin(), 2.0, GOLD);
                f.disc(mix(cx - 20.0, 68.0, k), mix(cy + 20.0, 22.0, k) - 12.0 * (PI * k).sin(), 2.0, GOLD);
            }
        }
        if t > 2.75 && t < BANG {
            let u = ease((t - 2.95) / 0.4);
            let (px, y) = (mix(cx - 22.0, 14.0, u), mix(cy + 18.0, 54.0, u) - 10.0 * (PI * u).sin());
            f.disc(px, y, 4.5, 0x1C1F30);
            f.disc(px - 1.5, y - 1.5, 1.2, 0x8A93B8);
            f.line(px + 2.0, y - 4.0, px + 4.0, y - 7.0, 0xC9B58A);
            fuse(f, px + 4.0, y - 8.0, c);
        }
        if (BANG..4.6).contains(&t) {
            let u = t - BANG;
            if u < 0.12 {
                f.disc(12.0, 47.0, 18.0, PURE);
            }
            for i in 0..14 {
                let ((s, z), v) = ((rnd(i as f64) * TAU).sin_cos(), 30.0 + 30.0 * rnd(i as f64 + 9.0));
                f.rect(12.0 + z * v * u, 47.0 + s * v * u - 20.0 * u + 70.0 * u * u, 3.0, 3.0, if i % 2 != 0 { wall(true) } else { 0x2E3448 });
            }
            f.steam(t, BANG, (12.0, 48.0), (10.0, -14.0), 0.9, 10, DUST, 4.0);
        }
        if t > 4.45 && t < 5.5 {
            let (d, px) = (if t < 4.95 { 3.0 * ease((t - 4.55) / 0.3) } else { 0.0 }, cx + 22.0);
            for i in -9..=9 {
                let i = i as f64;
                f.rect(px + 4.0 - i * i * 0.07, cy + 12.0 + i, 2.0, 1.0, 0xA9743F);
            }
            f.line(px - 1.5, cy + 3.0, px - 1.5 - d, cy + 12.0, 0xE8E2D0);
            f.line(px - 1.5 - d, cy + 12.0, px - 1.5, cy + 21.0, 0xE8E2D0);
            let u = (t - 4.95) / 0.14;
            let (ax, ay, up) = if u < 0.0 { (px - d, cy + 12.0, 0.0) } else { (mix(px, 69.0, cl(u)), mix(cy + 12.0, 44.0, cl(u)), 2.0) };
            f.line(ax - 5.0, ay + up, ax + 4.0, ay, 0xE8E2D0);
            f.rect(ax + 4.0, ay - 1.0, 2.0, 2.0, 0x9FB0C8);
        }
        if t > 5.09 && t < 5.4 {
            f.spark(69.0, 44.0, r(6.0 * (1.0 - (t - 5.09) / 0.31)), PURE);
        }
        if t > 5.9 && t < FULL {
            let y = mix(-10.0, 22.0, ease((t - 5.9) / 0.45));
            f.rect(38.5, y - 3.0, 3.0, 9.0, GOLD);
            f.ring_by(40.0, y - 5.0, (3.0, 3.0), GOLD, 2.0);
            f.rect(41.0, y + 3.0, 2.0, 1.0, GOLD);
            f.rect(41.0, y + 5.0, 3.0, 1.0, GOLD);
            if t > 6.7 {
                f.spark(40.0, 22.0, r(7.0 * (1.0 - cl((t - 6.7) / 0.3))), PURE);
            }
        }
    }
}

// -------------------------------------------------------------------- bring back the light ---

mod light {
    use super::*;
    const FULL: f64 = 7.0;
    const WAKE: f64 = 7.7;
    const END: f64 = 12.0;
    /// how high the sunbeam is
    const BEAM: f64 = 19.0;
    const HOODS: [C; 8] = [0x2F8F6B, 0x5B4FA8, 0xB5762A, 0x3A6CB5, 0xA8483E, 0x8A7A3A, 0xA84F86, 0x4F8FA0];
    const PLUMES: [C; 8] = [0xFFC740, 0xFF9E5E, 0x7FE0A8, 0xFF6B7E, 0x7FD4FF, 0xC79BFF, 0x8AF0A0, 0xFFD6E8];
    /// The film's own, with four. `film` has the shaking for any other number: there's a bang for each cracked wall.
    pub const FILM: Film = Film { end: END, shake: shake::<4>, eyes, paint, over: None };
    fn film(many: usize) -> Film {
        const SHAKES: [fn(f64) -> f64; 7] = [shake::<2>, shake::<3>, shake::<4>, shake::<5>, shake::<6>, shake::<7>, shake::<8>];
        Film { shake: SHAKES[many.clamp(2, 8) - 2], ..FILM }
    }
    fn shake<const MANY: usize>(t: f64) -> f64 {
        let bangs: f64 = lit_at(MANY).iter().enumerate().filter(|(i, _)| job(*i, MANY) == Job::Bomb).map(|(_, q)| jolt(t, q - BANG, 1.8, 7.0)).sum();
        bangs + if t > WAKE + 0.35 && t < 8.8 { 0.8 } else { 0.0 }
    }
    /// What someone does to let the light on: the first three in turn, over and over, and the last one has the shield.
    #[derive(Clone, Copy, PartialEq)]
    enum Job {
        Block,
        Shutter,
        Bomb,
        Shield,
    }
    fn job(i: usize, many: usize) -> Job {
        if i + 1 == many { Job::Shield } else { [Job::Block, Job::Shutter, Job::Bomb][i % 3] }
    }
    /// The bomb goes off this long before its room is lit.
    const BANG: f64 = 0.3;
    /// When each room is lit.
    fn lit_at(many: usize) -> Vec<f64> {
        turns(&[2.5, 4.0, 5.5, FULL], many)
    }
    /// How far the sunbeam gets before this one has cleared the way.
    fn reach(i: usize, many: usize) -> f64 {
        i as f64 * 80.0 + [52.0, 69.0, 70.0, 46.0][job(i, many) as usize]
    }
    /// It waits with the block, the shutter, the bomb by the wall and the shield all just about to let the light on. With
    /// seven or eight the light is still on its way then, so it's a moment later: the lever is thrown but the shutter is still
    /// down, and the fuse is shorter. A block that comes after a bomb is down already, as only then have the bits of the wall
    /// before it all landed.
    fn waits(many: usize) -> Vec<(u8, f32)> {
        let mut l = gates(&lit_at(many), 0.0);
        for (i, g) in l.iter_mut().enumerate() {
            let lead = match job(i, many) {
                Job::Block if i > 0 => 0.04,
                Job::Block => 0.78,
                _ if many > 6 => 0.42,
                Job::Shutter => 0.6,
                _ => 0.56,
            };
            g.1 = (lit_at(many)[i] - lead) as f32;
        }
        l
    }
    pub const SCENE: Scene = Scene {
        name: "The Quest", cells: row, few: 2, many: 8, best: 4, len: 12.7, win: 10.2,
        gates: waits, rest: 6.85, bar: (0.2, 7.3),
        label: "LIGHT", lab: 0xFFE08A, col: |_, _| GOLD, num: WHITE,
        script: |t, n| quarters(t as f64, &lit_at(n)) as f32, view: |t, n| along(t, n, 1.0, 6.35), draw: |p, a| show(p, a, a.who.len(), &film(a.who.len())), sound,
    };
    fn sound(b: &mut Beat, many: usize) {
        let mut s = tune(0.8, &THEME, 0.08, 170.0, Sine);
        for (i, a) in lit_at(many).iter().enumerate() {
            let ms = a * 1000.0;
            match job(i, many) {
                Job::Block => s.extend((0..4).map(|i| (ms - 600.0 + i as f64 * 130.0, 120.0, 100.0, 120.0, 0.2, Hiss))),
                Job::Shutter => s.extend([(ms - 500.0, 500.0, 300.0, 90.0, 0.2, Square), (ms - 400.0, 160.0, 120.0, 350.0, 0.2, Hiss)]),
                Job::Bomb => {
                    s.extend((0..5).map(|i| (ms - 900.0 + i as f64 * 110.0, 1500.0, 1400.0, 40.0, 0.12, Hiss)));
                    s.extend([(ms - 300.0, 900.0, 80.0, 420.0, 0.4, Hiss), (ms - 300.0, 120.0, 40.0, 380.0, 0.32, Sine)]);
                }
                Job::Shield => s.push((ms - 250.0, 900.0, 1500.0, 120.0, 0.16, Sine)),
            }
            let i = i as f64;
            s.push((a * 1000.0, 600.0 + i * 150.0, 900.0 + i * 220.0, 420.0, 0.14, Sine));
            s.extend(found(a + 0.05, &[523.0, 659.0, 784.0], i * 2.0, 0.11));
        }
        s.extend([(WAKE * 1000.0, 70.0, 45.0, 1000.0, 0.34, Sine), (WAKE * 1000.0, 300.0, 140.0, 900.0, 0.18, Hiss)]);
        s.extend(tune(8.7, &WON, 0.13, 120.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let on = on(t, END);
        let lit = lit_at(n.many);
        // whose turn it is, and how quickly they look: there's less time for each when there are many
        let turn = lit.iter().position(|q| t < q + 0.2);
        let quick = (lit[1] - lit[0]).min(1.0);
        // (nobody keeps their eyes closed for as long as it waits)
        let wide = ease(n.at.held as f64 / 0.2);
        lit.iter().enumerate().map(|(i, a)| {
            let (mut e, c, job) = (EYES, i as f64, job(i, n.many));
            e.size = small(t, END, 0.52);
            e.y = on * 46.0;
            let k = keys(t, &[(a - quick, 0.0), (a - 0.8 * quick, 1.0), (a + 0.1, 1.0), (a + 0.3, 0.0)]);
            e.x += on * k * [11.0, 9.0, 12.0, 0.0][job as usize];
            e.y -= on * k * [0.0, 4.0, 0.0, 8.0][job as usize];
            if job == Job::Block && t > a - 0.7 && t < *a {
                e.open *= mix(0.5, 1.0, wide);
            }
            if let Some(w) = turn.filter(|w| k < 0.05 && t < FULL && *w != i) {
                let from = if w > 0 { lit[w - 1] + 0.3 * quick } else { 1.1 };
                e.x += on * if w > i { 8.0 } else { -8.0 } * if t > 1.1 { ease((t - from) / (0.25 * quick)) } else { 0.0 };
            }
            if job == Job::Bomb && t > a - 0.55 && t < a - 0.05 {
                e.open *= mix(0.12, 1.0, wide);
            }
            if t > WAKE && t < 9.4 {
                e.y -= on * 8.0 * ease((t - WAKE) / 0.3) * (1.0 - ease((t - 9.1) / 0.3));
            }
            e.blink(t, 1.5 + c * 0.21);
            e.blink(t, 8.2 + c * 0.12);
            e.joyful(t, 10.25 + c * 0.07, END - 0.35, 7.0);
            e
        }).collect()
    }
    /// The land behind the walls, but for its grass.
    fn land(x: &mut Px, w: f64) {
        x.bands(w, 0.0, 58.0, &[0x6FC3EA, 0x86CFEE, 0xA0DAF1, 0xBCE6F4, 0xDDF3F3, 0xFFF3D0]);
        x.disc(w / 2.0, 24.0, 12.0, CREAM);
        for px in 0..w as i32 {
            let px = px as f64;
            let h = 8.0 * (px / 40.0 + 1.0).sin() + 5.0 * (px / 17.0).sin() + 14.0;
            x.rect(px, 60.0 - h, 1.0, h, 0x7FBF8A);
        }
        for (a, h) in [(74.0, 26.0), (68.0, 34.0), (60.0, 29.0), (52.0, 22.0)] {
            let a = w - a;
            x.rect(a, 58.0 - h, 6.0, h, 0xD8DCEB);
            x.rect(a - 1.0, 57.0 - h, 8.0, 2.0, 0xA4ABC6);
            for j in 0..6 {
                let j = j as f64;
                x.rect(a + 3.0 - j * 0.6, 50.0 - h + j, 1.0 + j * 1.2, 1.0, 0xC9566B);
            }
        }
        x.rect(0.0, 57.0, w, 23.0, 0x5DAF5F);
    }
    /// One room's wall, with a post at each side.
    fn room(x: &mut Px, i: usize, lit: bool) {
        bricks(x, 80.0, 58.0, if lit { 0x5A6078 } else { 0x262B3E }, i as i32 * 9);
        if lit {
            x.glow(40.0, BEAM, 26, 0xC9A45E, 0.4);
        }
        for px in [0.0, 77.0] {
            x.rect(px, 0.0, 3.0, 58.0, if lit { 0x767D98 } else { 0x343A50 });
        }
    }
    /// Light from here over the whole picture, however far it reaches.
    fn flood(f: &mut Px, x: i32, y: i32, rad: f64, k: f64) {
        for j in 0..f.h {
            for i in 0..f.w {
                let d = ((i - x) as f64).hypot((j - y) as f64) / rad;
                if d < 1.0 && (bay(i, j) + 0.5) / 16.0 < (1.0 - d) * k {
                    f.dot(i as f64, j as f64, PURE);
                }
            }
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, w) = (n.t, n.c, n.w);
        let lit = lit_at(n.many);
        let wake = ease((t - WAKE) / 1.1);
        if wake > 0.0 {
            x.stamp(&pic(&format!("quest land {}", n.many), w as i32, 80, (0.0, 0.0), |x| land(x, w)), 0.0, 0.0);
            for i in 0..(n.many * 55).div_ceil(2) {
                let (px, y) = (rnd(i as f64) * w, 59.0 + rnd(i as f64 + 40.0) * 20.0);
                x.rect(px, y, 1.0, 2.0, 0x8AD47A);
                if i % 4 == 0 && t > 8.2 + rnd(i as f64) * 1.2 {
                    x.rect(px, y - 1.0, 2.0, 2.0, [PURE, 0xFF9E8C, 0xFFD36A, 0xC79BFF][i % 16 / 4]);
                }
            }
        }
        // the walls, which sink into the ground
        let down = r(wake * 66.0);
        if down < 62.0 {
            for (i, q) in lit.iter().enumerate() {
                let lit = t > *q;
                // (its light goes a little higher than the wall)
                let p = pic(&format!("quest room {i} {lit}"), 80, 66, (0.0, 8.0), |x| room(x, i, lit));
                x.stamp(&p, i as f64 * 80.0, down);
            }
            x.rect(0.0, 58.0, w, 22.0, if wake > 0.0 { 0x5DAF5F } else { 0x25263A });
            if wake <= 0.0 {
                for (i, _) in lit.iter().enumerate().filter(|q| t > *q.1) {
                    x.rect(i as f64 * 80.0, 58.0, 80.0, 22.0, 0x454455);
                }
                for i in 0..n.many * 15 {
                    x.rect(rnd(i as f64) * w, 60.0 + rnd(i as f64 + 30.0) * 19.0, 5.0, 1.0, 0x33344A);
                }
            }
        }
        if wake <= 0.0 {
            beam(x, t, c, &lit);
            for (i, q) in lit.iter().enumerate() {
                let left = i as f64 * 80.0;
                match job(i, n.many) {
                    // (after a bomb its dust settles sooner, as it may wait there)
                    Job::Block => block(x, f, t - q, left, if i > 0 { 0.54 } else { 0.7 }),
                    Job::Shutter => shutter(x, t - q, left),
                    // (and with many the next turn is so soon that the last bits have to be gone a little earlier)
                    Job::Bomb => cracked(x, f, t - q + BANG, c, left, if n.many > 6 { 0.88 } else { 1.0 }),
                    Job::Shield => {}
                }
            }
        }
        // the great crystal hangs in the last room, and the shield sends the beam up into it
        if wake < 1.0 {
            let (px, y, lit) = (w - 20.0, 8.0 - 30.0 * wake, t > FULL);
            x.line(px, -4.0, px, y - 6.0, BRASS);
            gem(x, px, y + 2.0, 7.0, if lit { 0xFFE08A } else { 0x5E6A9A }, c);
            if lit && wake <= 0.0 {
                x.line_by(w - 34.0, BEAM, px, y + 3.0, PALE_GOLD, 3.0);
                x.glow(px, 9.0, r(18.0 + 4.0 * (c * 9.0).sin()) as i32, 0xFFE9A0, 0.7);
            }
        }
        for (i, at) in mid.iter().enumerate().take(8) {
            explorer(x, f, *at, HOODS[i], dark(HOODS[i], 0.35), PLUMES[i], c + i as f64);
        }
        let up = if t >= WAKE { 1.0 - ease((t - WAKE) / 0.3) } else { ease((t - 6.4) / 0.3) };
        if up > 0.0 {
            let (px, y) = (w - mix(58.0, 36.0, up), mix(66.0, BEAM + 3.0, up));
            for j in -7..=7 {
                let j = j as f64;
                let w = if j < 0.0 { 6.0 } else { 6.0 * (1.0 - j * j / 50.0).sqrt() };
                f.rect(px - w, y + j, 2.0 * w, 1.0, if j.abs() > 5.0 { 0xE8E2D0 } else { 0x4F7FD0 });
            }
            f.rect(px - 1.0, y - 5.0, 2.0, 9.0, 0xE8E2D0);
            f.rect(px - 4.0, y - 2.0, 8.0, 2.0, 0xE8E2D0);
        }
        let u = (t - WAKE) / 0.35;
        if u > 0.0 && u < 1.0 {
            flood(f, w as i32 - 20, 10, r(30.0 + 260.0 * u), 1.0 - u * 0.6);
        }
        if t > 9.0 {
            for i in 0..(n.many * 13).div_ceil(2) {
                let i = i as f64;
                f.dot(rnd(i + 7.0) * w + 8.0 * (c + i).sin(), 70.0 - (c * 0.3 + rnd(i)) % 1.0 * 70.0, CREAM);
            }
        }
        if t > 10.2 {
            f.words("THE LAND WAKES", w / 2.0, 4.0, 2.0, CREAM, Some(0x234A33), drop_in(t, 10.2, 5.0));
            if t > 10.75 {
                f.words(n.new(), w / 2.0, 18.0, 2.0, PURE, Some(0x234A33), flat);
            }
        }
    }
    /// The sunbeam, as far as it gets by now, through the openings between the rooms.
    fn beam(x: &mut Px, t: f64, c: f64, lit: &[f64]) {
        let many = lit.len();
        x.rect(0.0, BEAM - 4.0, 4.0, 9.0, CREAM);
        for i in 1..many {
            x.rect(i as f64 * 80.0 - 4.0, BEAM - 5.0, 8.0, 11.0, 0x0D0E18);
        }
        let end = (1..many).filter(|i| t >= lit[i - 1]).fold(reach(0, many), |_, i| mix(reach(i - 1, many), reach(i, many), ease((t - lit[i - 1]) / 0.25)));
        for (j, c) in [(-2, GOLD), (-1, PALE_GOLD), (0, PURE), (1, PALE_GOLD), (2, GOLD)] {
            for px in 0..end.ceil() as i32 {
                if i32::abs(j) < 2 || (px + j) % 2 == 0 {
                    x.dot(px as f64, BEAM + j as f64, c);
                }
            }
        }
        for i in 0..many * 5 {
            let i = i as f64;
            x.dot((rnd(i) * end + c * 9.0) % end, BEAM - 6.0 + rnd(i + 9.0) * 12.0, 0xFFE9A0);
        }
    }
    /// A stone block that's pushed down, in the room that starts at `left`, `u` after that's lit. Its dust takes this `long`.
    fn block(x: &mut Px, f: &mut Px, u: f64, left: f64, long: f64) {
        let (px, y) = (left + 52.0, BEAM + 17.6 * ease((u + 0.65) / 0.6));
        x.rect(px, y - 7.0, 14.0, 14.0, 0x8088A0);
        x.rect(px, y - 7.0, 14.0, 1.0, 0xB4BCD2);
        x.rect(px + 2.0, y - 4.0, 10.0, 1.0, 0x5E6580);
        x.rect(px + 2.0, y + 1.0, 10.0, 1.0, 0x5E6580);
        x.rect(px, y + 6.0, 14.0, 1.0, 0x454B62);
        if u < 0.0 {
            f.steam(u, -0.65, (px + 8.0, BEAM + 14.0), (8.0, -5.0), long, 8, DUST, 2.0);
        }
    }
    /// A shutter with its lever.
    fn shutter(x: &mut Px, u: f64, left: f64) {
        let (px, foot) = (left + 69.0, left + 56.0);
        let lever = foot + mix(-5.0, 5.0, ease((u + 0.55) / 0.12));
        x.rect(px, BEAM - 9.0, 3.0, 4.0, BRASS);
        for j in 0..16 - r(15.0 * ease((u + 0.4) / 0.35)) as i32 {
            x.rect(px, BEAM - 8.0 + j as f64, 3.0, 1.0, if j % 3 != 0 { 0x8A5A34 } else { 0x5E3B21 });
        }
        x.rect(foot - 2.0, 30.0, 5.0, 5.0, 0x3A2A22);
        x.line(foot, 32.0, lever, 24.0, BRASS);
        x.disc(lever, 24.0, 1.8, 0xE9685F);
    }
    /// A cracked wall and the bomb for it, `u` after the bang. The bits of it fly for this `long`.
    fn cracked(x: &mut Px, f: &mut Px, u: f64, c: f64, left: f64, long: f64) {
        let mid = left + 74.0;
        if u < 0.0 {
            x.rect(mid - 4.0, BEAM - 10.0, 8.0, 22.0, 0x6B4A3E);
            for (a, b, c, d) in [(-3.0, -8.0, 1.0, -2.0), (1.0, -2.0, -2.0, 4.0), (1.0, -2.0, 3.0, 8.0)] {
                x.line(mid + a, BEAM + b, mid + c, BEAM + d, 0x2A1A18);
            }
        } else if u < long {
            for i in 0..10 {
                let ((s, z), v) = ((rnd(i as f64) * TAU).sin_cos(), 20.0 + 30.0 * rnd(i as f64 + 5.0));
                f.rect(mid + z * v * u, BEAM + s * v * u + 60.0 * u * u, 3.0, 3.0, if i % 2 != 0 { 0x6B4A3E } else { 0x8A6252 });
            }
        }
        if u > 0.0 && u < 0.1 {
            f.disc(mid, BEAM, 15.0, PURE);
        }
        f.steam(u, 0.0, (mid, BEAM), (-10.0, -10.0), 0.8, 10, [0xA89A94, 0x6E625E], 6.0);
        if u > -0.7 && u < 0.0 {
            let k = ease((u + 0.6) / 0.35);
            let (px, y) = (mid + mix(-16.0, -3.0, k), mix(56.0, BEAM + 8.0, k) - 8.0 * (PI * k).sin());
            f.disc(px, y, 4.0, 0x1C1F30);
            f.disc(px - 1.0, y - 1.0, 1.0, 0x8A93B8);
            fuse(f, px + 3.0, y - 6.0, c);
        }
    }
}
pub const SOLO: Scene = door::SCENE;
pub const GROUP: Scene = light::SCENE;

#[cfg(test)]
#[test]
fn theme_quest() {
    super::tests::same_as_film("quest", &door::FILM, &light::FILM);
    super::tests::sounds_like_film("quest", [&SOLO, &GROUP]);
}
