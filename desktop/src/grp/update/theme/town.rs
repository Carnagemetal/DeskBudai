//! Guard The Town. On its own: bandits pop up all over town, and one goes in the jail at every quarter, till the boss turns up.
//! For a group: raid after raid, each one getting further in. The rope, the water tower, the barrels, then everyone.

use super::kit::*;
use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::west::*;
use super::{EYES, Film, Now, Pair, put, show};

const MORNING: [C; 6] = [0x5FB4DE, 0x74C1E4, 0x8ACDE8, 0xA3D9EC, 0xBEE4EF, 0xDAEFF0];
const SAND: C = 0xD9A066;
const WATER: C = 0x5FB4F0;
const FOAM: C = 0xE6F8FF;
const PAPER: C = 0xFFF1D6;
const SPARK: C = 0xFFE08A;

fn cloud(x: &mut Px, px: f64, y: f64, w: f64) {
    x.rect(px, y, w, 3.0, PURE);
    x.rect(px + (w / 4.0).floor(), y - 2.0, w / 2.0, 2.0, PURE);
}
fn pebble(i: i32) -> C {
    if i % 2 != 0 { 0xC08A50 } else { 0xE9BC88 }
}

// --------------------------------------------------------------------- the jail fills up ---

mod jail {
    use super::*;
    const FULL: f64 = 7.0;
    /// the boss turns up; the rope has it; the door's shut
    const BOSS: f64 = 7.6;
    const CAUGHT: f64 = 8.35;
    const SHUT: f64 = 9.0;
    const END: f64 = 11.7;
    const Q: [f64; 4] = [2.5, 4.0, 5.5, FULL];
    /// Where they pop up: behind a barrel on each side, then in the windows above.
    const SPOTS: [(f64, f64); 4] = [(13.0, 44.0), (68.0, 44.0), (12.0, 22.0), (68.0, 22.0)];
    pub const FILM: Film = Film { end: END, shake: |t| Q.iter().map(|a| jolt(t, *a, 1.2, 9.0)).sum::<f64>() + jolt(t, CAUGHT, 2.0, 6.0), eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "Guard The Town", cells: row, few: 1, many: 1, best: 1, len: 12.4, win: 9.75,
        // (each just before the next one pops up; the third just after a blink)
        gates: |_| vec![(25, 1.6), (50, 3.1), (75, 4.69)], rest: 6.1, bar: (0.2, 7.25),
        label: "LOCKED UP", lab: GOLD, col: |_, _| RUST, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn cell(i: usize) -> (f64, f64) {
        (26.0 + i as f64 * 9.4, 74.0)
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        let (mut t, mut i) = (0.8, 0);
        while t < 7.2 {
            let hz = [196.0, 262.0, 294.0, 262.0][i % 4];
            s.push((t * 1000.0, hz, hz, 110.0, 0.11, Square));
            t += 0.22;
            i += 1;
        }
        for (i, a) in Q.iter().enumerate() {
            let a = a * 1000.0;
            s.extend([(a - 750.0, 300.0, 900.0, 120.0, 0.16, Sine), (a - 360.0, 500.0, 1700.0, 200.0, 0.18, Hiss), (a - 200.0, 180.0, 90.0, 120.0, 0.2, Square), (a - 120.0, 900.0, 1800.0 + i as f64 * 200.0, 140.0, 0.10, Sine)]);
            s.extend([(a, 2400.0, 700.0, 60.0, 0.24, Hiss), (a, 260.0, 200.0, 220.0, 0.18, Square), (a, 130.0, 55.0, 200.0, 0.26, Sine)]);
        }
        s.extend([(7600.0, 70.0, 50.0, 600.0, 0.32, Sine), (7600.0, 400.0, 100.0, 300.0, 0.2, Hiss), (8050.0, 500.0, 1700.0, 260.0, 0.2, Hiss)]);
        s.extend([(8350.0, 110.0, 40.0, 420.0, 0.36, Sine), (8350.0, 1500.0, 200.0, 300.0, 0.28, Hiss), (9000.0, 2400.0, 700.0, 60.0, 0.24, Hiss), (9000.0, 200.0, 150.0, 300.0, 0.2, Square)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.54);
        e.y = on * mix(20.0, 14.0, ease((t - 9.6) / 0.4));
        for (i, a) in Q.into_iter().enumerate() {
            let k = keys(t, &[(a - 0.72, 0.0), (a - 0.55, 1.0), (a - 0.15, 1.0), (a + 0.1, 0.0)]);
            e.x += on * k * if i % 2 == 0 { -15.0 } else { 15.0 };
            e.y += on * k * if i < 2 { 7.0 } else { -9.0 };
            e.y += on * 4.0 * keys(t, &[(a - 0.02, 0.0), (a + 0.08, 1.0), (a + 0.25, 1.0), (a + 0.4, 0.0)]);
            if i % 2 != 0 {
                e.blink(t, a + 0.45);
            }
        }
        if t > BOSS && t < CAUGHT {
            e.size *= 1.12;
            e.y -= on * 6.0;
        }
        e.joyful(t, 9.85, END - 0.35, 6.0);
        vec![e]
    }
    fn town(n: &Now, x: &mut Px) {
        x.bands(80.0, 0.0, 58.0, &MORNING);
        x.disc(66.0, 9.0, 5.0, 0xFFF3C0);
        for i in 0..3 {
            let m = i as f64;
            cloud(x, (m * 41.0 + n.c * 3.0) % 110.0 - 20.0, 8.0 + m * 5.0, 16.0);
        }
        mesa(x, 30.0, 58.0, 20.0, 16.0, 0xC98A5A);
        for (px, w, c, window) in [(-4.0, 28.0, 0xB06A44, 3.0), (56.0, 30.0, 0x8E5A74, 62.0)] {
            house(x, &House { at: (px, 60.0), size: (w, 46.0), c, door: 9.0, ..HOUSE });
            x.rect(window, 16.0, 14.0, 13.0, 0x2A1A24);
            x.rect(window, 16.0, 14.0, 1.0, 0xF1DDB0);
        }
        x.rect(0.0, 58.0, 80.0, 22.0, SAND);
        for i in 0..22 {
            x.rect(rnd(i as f64) * 80.0, 60.0 + rnd(i as f64 + 40.0) * 19.0, 3.0, 1.0, pebble(i));
        }
        for px in [2.0, 68.0] {
            x.rect(px, 50.0, 10.0, 9.0, 0x8A5A34);
            x.rect(px, 53.0, 10.0, 1.0, WOOD);
        }
    }
    /// Up it pops, the rope has it, and off it flies to the jail.
    fn caught(x: &mut Px, f: &mut Px, i: usize, u: f64, (cx, cy): (f64, f64)) {
        let ((px, y), to, high) = (SPOTS[i], cell(i), i >= 2);
        if u < -0.2 {
            let up = ease((u + 0.8) / 0.16);
            x.with(|x| {
                if high { x.only(px - 9.0, 17.0, 17.0, 12.0) } else { x.only(px - 14.0, y - 30.0, 28.0, 37.0) }
                bandit(x, px, if high { 38.0 } else { 52.0 } + 16.0 * (1.0 - up), if high { 0.62 } else { 0.72 }, i, Mood { look: if u > -0.34 { Look::Wide } else { Look::Mean }, ..MEAN });
            });
        }
        // (how far it has flown)
        let q = cl((u + 0.2) / 0.2);
        let (fx, fy) = (mix(px, to.0, q), mix(y, to.1, q) - 16.0 * (PI * q).sin());
        if u >= -0.2 {
            bandit(f, fx, fy, mix(0.7, 0.42, q), i, Mood { look: Look::Dizzy, up: true, ..MEAN });
            f.ring_by(fx, fy - 10.0, (6.0, 3.0), ROPE, 1.0);
        }
        if u > -0.38 {
            let (k, hand) = (cl((u + 0.38) / 0.14), cx + if px < 40.0 { -16.0 } else { 16.0 });
            let end = if u > -0.2 { (fx, fy - 10.0) } else { (mix(hand, px, k), mix(cy + 14.0, y - 8.0, k)) };
            for j in 0..=24 {
                let v = j as f64 / 24.0;
                f.rect(mix(hand, end.0, v), mix(cy + 14.0, end.1, v) + 4.0 * (v * PI).sin() * (1.0 - k * 0.6), 1.5, 1.5, ROPE);
            }
            if u < -0.2 {
                f.ring_by(end.0, end.1, (5.0, 2.4), ROPE, 1.0);
            }
        }
    }
    fn boss(n: &Now, x: &mut Px, f: &mut Px, (cx, cy): (f64, f64)) {
        let t = n.t;
        if t >= CAUGHT {
            let q = cl((t - CAUGHT) / 0.6);
            return bandit(f, 40.0, mix(46.0, 75.0, q) - 20.0 * (PI * q).sin(), mix(1.5, 0.6, q), 2, Mood { look: Look::Dizzy, up: true, hat: false, ..MEAN });
        }
        let y = mix(-6.0, 30.0, ease((t - BOSS) / 0.3)) + 1.5 * (n.c * 26.0).sin();
        bandit(x, 40.0, y + 16.0, 1.5, 2, Mood { look: if t > 8.05 { Look::Wide } else { Look::Mean }, ..MEAN });
        let v = (t - 8.02) / 0.33;
        if v > 0.0 {
            for s in [-1.0, 1.0] {
                for j in 0..=26 {
                    let w = j as f64 / 26.0 * (v * 1.8).min(1.0);
                    f.rect(mix(cx + s * 16.0, 40.0, w) + s * 14.0 * (PI * w).sin(), mix(cy + 14.0, y - 6.0, w), 1.5, 1.5, ROPE);
                }
            }
            if v > 0.5 {
                for i in 0..3 {
                    f.ring_by(40.0, y - 14.0 + i as f64 * 5.0, (11.0, 2.6), ROPE, 1.0);
                }
            }
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, (cx, cy)) = (n.t, mid[0]);
        town(n, x);
        for (i, a) in Q.iter().enumerate() {
            if (-0.85..0.0).contains(&(t - a)) {
                caught(x, f, i, t - a, (cx, cy));
            }
        }
        shade(x, cx, cy, 32.0);
        f.rect(cx - 14.0, cy + 11.0, 28.0, 7.0, 0x5A3A28);
        hat(f, cx, cy - 7.0, LEATHER, 0xB8322F);
        star(f, cx, cy - 13.0, 3.4, 0.0);
        scarf(f, cx, cy + 8.0, 0xC9342F);
        // the jail along the front, and who's in it
        f.rect(17.0, 60.0, 46.0, 20.0, 0x4A3A44);
        f.rect(17.0, 60.0, 46.0, 2.0, 0x7A6672);
        f.rect(20.0, 63.0, 40.0, 14.0, 0x17101A);
        for (i, a) in Q.iter().enumerate().filter(|q| t >= *q.1) {
            let hop = if t < 9.7 { 1.2 * (n.c * 6.0 + i as f64 * 2.0).sin().abs() } else { 0.0 };
            bandit(f, cell(i).0, 76.0 - hop, 0.44, i, Mood { look: if t < a + 1.0 { Look::Dizzy } else { Look::Mean }, hat: false, ..MEAN });
        }
        if t > BOSS && t < SHUT {
            boss(n, x, f, (cx, cy));
        }
        if t >= SHUT - 0.05 && t < END + 0.6 {
            bandit(f, 40.0, 76.0, 0.6, 2, Mood { look: Look::Dizzy, hat: false, ..MEAN });
        }
        for i in 0..9 {
            f.rect(20.0 + i as f64 * 4.9, 62.0, 1.4, 16.0, 0xA9B2C8);
        }
        f.rect(17.0, 77.0, 46.0, 3.0, 0x5E4C58);
        if t > SHUT {
            f.rect(36.0, 67.0, 8.0, 7.0, GOLD);
            f.rect(37.0, 64.0, 6.0, 3.0, 0xB07F1C);
            f.rect(39.0, 69.0, 2.0, 3.0, 0x4A2418);
        }
        for (i, a) in Q.iter().enumerate() {
            f.burst(t, *a, (cell(i).0, 66.0), 14, 50.0, &[PURE, SPARK], 0.4, 40.0, i as f64 * 9.0);
        }
        f.burst(t, CAUGHT, (40.0, 40.0), 40, 90.0, &[PURE, SPARK, 0xC2523C], 0.6, 40.0, 70.0);
        if t > SHUT {
            f.burst(t, SHUT, (40.0, 68.0), 24, 70.0, &[PURE, GOLD], 0.5, 40.0, 99.0);
        }
        if t > 9.8 {
            f.words("ALL LOCKED UP", 40.0, 3.0, 1.0, 0x4A2418, Some(PAPER), drop_in(t, 9.8, 3.0));
            if t > 10.3 {
                f.words(n.new(), 40.0, 11.0, 2.0, 0x4A2418, Some(PAPER), flat);
            }
        }
    }
}

// ------------------------------------------------------------------------------- the raid ---

mod raid {
    use super::*;
    const FULL: f64 = 7.3;
    const END: f64 = 12.1;
    const Q: [f64; 4] = [2.6, 4.2, 5.8, FULL];
    const INK: C = 0x3A1F20;
    const BARREL: C = 0xA9743F;
    /// What they run into. (The pies are for the last lot, and it's in the first window.)
    #[derive(Clone, Copy, PartialEq)]
    enum Trap {
        Rope,
        Tower,
        Barrels,
        Pies,
    }
    /// A lot of them rides in from the right and meets one of us: in whose window, with what, when, and where.
    #[derive(Clone, Copy)]
    struct Raid {
        who: usize,
        trap: Trap,
        hit: f64,
        x: f64,
        /// how much further they come than with four: so much longer it takes them
        far: f64,
    }
    impl Raid {
        fn ride(&self) -> f64 {
            1.25 * self.far
        }
    }
    /// One each, or two each for two of us.
    fn times(many: usize) -> Vec<f64> {
        turns(&Q, if many == 2 { 4 } else { many })
    }
    fn raids(many: usize) -> Vec<Raid> {
        let l = times(many);
        l.iter().enumerate().map(|(i, hit)| {
            let trap = if i + 1 == l.len() { Trap::Pies } else { [Trap::Rope, Trap::Tower, Trap::Barrels][i % 3] };
            let who = if many == 2 { 1 - i % 2 } else { many - 1 - i };
            let x = who as f64 * 80.0 + match trap { Trap::Rope => 50.0, Trap::Tower => 46.0, Trap::Barrels => 28.0, Trap::Pies => 40.0 };
            Raid { who, trap, hit: *hit, x, far: ((many as f64 * 80.0 + 30.0 - x) / 310.0).max(1.0) }
        }).collect()
    }
    fn shaking<const MANY: usize>(t: f64) -> f64 {
        times(MANY).iter().map(|a| jolt(t, *a, if MANY > 4 { 1.0 } else { 1.3 }, 8.0)).sum::<f64>() + if t > 8.0 && t < 9.6 { 0.6 } else { 0.0 }
    }
    const fn film<const MANY: usize>() -> Film {
        Film { end: END, shake: shaking::<MANY>, eyes, paint, over: None }
    }
    /// For two of us, for three, and so on: each number has raids at times of its own.
    pub static FILMS: [Film; 7] = [film::<2>(), film::<3>(), film::<4>(), film::<5>(), film::<6>(), film::<7>(), film::<8>()];
    pub const SCENE: Scene = Scene {
        name: "Guard The Town", cells: row, few: 2, many: 8, best: 4, len: 12.8, win: 10.05,
        gates, rest: 7.15, bar: (0.2, 7.6),
        label: "DEFENDING", lab: GOLD, col: |_, _| RUST, num: WHITE,
        // (it fills more slowly than the others do, for as long as they ride)
        script: |t, n| (times(n).iter().map(|a| ease((t as f64 - a + 1.3) / 1.3)).sum::<f64>() / times(n).len() as f64) as f32, view, draw: |p, a| show(p, a, a.who.len(), &FILMS[a.who.len() - 2]), sound,
    };
    /// First an empty street. Then each is while the last lot sits there dazed, and before the next one's trap does anything:
    /// those may be at the gallop, as they are at the end with the bell ringing, but nobody is falling.
    fn gates(many: usize) -> Vec<(u8, f32)> {
        waits(match many {
            3 => &[1.25, 3.5],
            // (with five or more the next lot is there while the barrels are still flying: so it waits before those, for both)
            5 => &[1.25, 3.1, 4.3, 4.55],
            6 => &[1.25, 3.1, 4.0, 4.09, 5.95],
            7 => &[1.25, 3.04, 3.82, 3.86, 5.48, 6.22],
            8 => &[1.25, 3.03, 3.71, 3.76, 5.14, 5.77, 5.82],
            _ => &[1.25, 3.05, 4.6],
        })
    }
    /// From the right to the left, and there and back again with two.
    fn view(t: f32, many: usize) -> f32 {
        if many == 2 {
            return keys(t as f64, &[(3.3, 1.0), (4.0, 0.0), (4.9, 0.0), (5.6, 1.0), (6.4, 1.0), (7.1, 0.0)]) as f32;
        }
        many as f32 - 1.0 - along(t, many, 2.6, 7.0)
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s = vec![];
        let gallop = |s: &mut super::super::Notes, from: f64, to: f64, loud: f64| {
            let (mut t, mut i) = (from, 0);
            while t < to {
                s.push((t * 1000.0, 210.0, 120.0, 45.0, loud, Hiss));
                t += if i % 3 == 2 { 0.13 } else { 0.075 };
                i += 1;
            }
        };
        // (more of them, but not louder)
        let (soft, hoofs) = if many > 4 { (0.75, 0.65) } else { (1.0, 1.0) };
        let l = raids(many);
        for (i, o) in l.iter().enumerate() {
            gallop(&mut s, o.hit - o.ride(), o.hit - 0.02, (0.13 + 0.06 * i as f64 / (l.len() - 1) as f64) * hoofs);
            let a = o.hit * 1000.0;
            match o.trap {
                Trap::Rope => s.extend([(a, 700.0, 250.0, 90.0, 0.2 * soft, Square), (a + 60.0, 160.0, 50.0, 300.0, 0.32 * soft, Sine), (a + 60.0, 900.0, 200.0, 260.0, 0.26 * soft, Hiss)]),
                Trap::Tower => s.extend([(a - 150.0, 300.0, 150.0, 160.0, 0.18 * soft, Square), (a, 2600.0, 400.0, 900.0, 0.3 * soft, Hiss), (a, 200.0, 80.0, 500.0, 0.2 * soft, Sine)]),
                Trap::Barrels => {
                    for i in 0..4 {
                        let i = i as f64;
                        s.extend([(a - 420.0 + i * 130.0, 130.0, 100.0, 110.0, 0.22 * soft, Sine), (a + i * 70.0, 500.0 - i * 60.0, 180.0, 90.0, 0.18 * soft, Square), (a + i * 70.0, 1500.0, 400.0, 70.0, 0.18 * soft, Hiss)]);
                    }
                }
                Trap::Pies => {}
            }
        }
        let p = Q[3] * 1000.0;
        for i in 0..9 {
            let i = i as f64;
            s.extend([(6550.0 + i * 150.0, 1047.0, 1040.0, 260.0, 0.13, Sine), (6550.0 + i * 150.0, 2090.0, 2080.0, 160.0, 0.06, Sine)]);
            s.extend([(p + i * 95.0, 700.0, 200.0, 80.0, 0.17, Hiss), (p + i * 95.0, 220.0, 90.0, 90.0, 0.15, Sine)]);
        }
        gallop(&mut s, 8.0, 9.7, 0.16);
        s.extend([(8050.0, 500.0, 1500.0, 250.0, 0.10, Sine), (8300.0, 500.0, 1500.0, 250.0, 0.09, Sine)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let on = on(t, END);
        // who they're looking at: the next lot, from where the last one was
        let (l, edge) = (raids(n.many), n.w + 20.0);
        let next = l.iter().position(|o| t < o.hit + 0.1);
        let look = |cx: f64| next.map(|i| {
            let (o, ride) = (l[i], l[i].ride());
            let to = if t > o.hit - ride - 0.05 { mix(edge, o.x, cl((t - o.hit + ride) / ride)) } else { edge };
            match i.checked_sub(1).map(|i| l[i]) {
                Some(l) => mix(l.x, to, ease((t - l.hit - 0.1) / 0.35)) - cx,
                None => to - cx,
            }
        });
        (0..n.many).map(|i| {
            let (mut e, c) = (EYES, i as f64);
            e.size = small(t, END, 0.52);
            e.y = on * 2.0;
            if let Some(far) = look(c * 80.0 + 40.0) {
                e.x += on * (far * 0.2).clamp(-13.0, 13.0);
                e.y += on * (7.0 - far.abs() * 0.05).max(0.0);
            } else if t < 9.7 {
                e.x += on * 12.0 * keys(t, &[(7.5, 0.0), (7.8, 1.0), (9.3, 1.0), (9.6, 0.0)]);
            }
            for Raid { who, trap, hit: a, .. } in l.iter().copied() {
                if who != i {
                    e.size *= 1.0 + 0.06 * bump(t, a, a + 0.3);
                    continue;
                }
                e.y -= on * 6.0 * bump(t, a - 0.35, a + 0.15);
                if trap != Trap::Pies {
                    e.joyful(t, a + 0.3, a + 0.8, 5.0);
                }
            }
            if i == 0 && t > 6.5 && t < 7.3 {
                e.y += 2.5 * (n.c * 21.0).sin();
            }
            e.joyful(t, 10.15 + c * 0.07, END - 0.35, 8.0);
            e
        }).collect()
    }
    /// It gallops (`turn`) to the left (`way` -1) or the right, or lies on its back.
    fn horse(x: &mut Px, px: f64, y: f64, c: C, turn: f64, way: f64, down: bool) {
        let k = dark(c, 0.35);
        let mut b = |a: f64, up: f64, w: f64, h: f64, c: C| x.rect(px + if way < 0.0 { a } else { -a - w }, y + up, w, h, c);
        if down {
            b(-8.0, -6.0, 16.0, 6.0, c);
            b(6.0, -10.0, 5.0, 5.0, c);
            for a in [-7.0, -3.0, 3.0, 6.0] {
                b(a, -10.0, 2.0, 4.0, k);
            }
            return;
        }
        for (a, up, w, h, c) in [
            (-9.0, -12.0, 18.0, 7.0, c), (-14.0, -17.0, 5.0, 8.0, c), (-18.0, -17.0, 6.0, 4.0, c), (-13.0, -19.0, 2.0, 2.0, k),
            (-10.0, -17.0, 2.0, 6.0, k), (9.0, -12.0, 4.0, 2.0, k), (12.0, -11.0, 2.0, 5.0, k), (-16.0, -16.0, 1.0, 1.0, PURE),
        ] {
            b(a, up, w, h, c);
        }
        for (a, at) in [(-8.0, 0.0), (-5.0, 2.2), (4.0, 1.1), (7.0, 3.3)] {
            let s = (turn + at).sin();
            b(a + s * 3.0, -5.0, 2.0, 5.0 + (s * 2.0).min(0.0), k);
        }
    }
    /// A building to a window, each with a balcony.
    fn street(x: &mut Px, many: usize) {
        const TOWN: [(&str, C); 8] = [
            ("SHERIFF", 0xA8643E), ("STORE", 0x5E8A7A), ("SALOON", 0xA24A58), ("BANK", 0x8A7A4A),
            ("HOTEL", 0x5F6E9A), ("BAKERY", 0xB9803E), ("FORGE", 0x6E5A64), ("MAIL", 0x6E8A4E),
        ];
        let w = many as f64 * 80.0;
        for (i, (name, c)) in TOWN.into_iter().take(many).enumerate() {
            let (px, d, l) = (i as f64 * 80.0 + 8.0, dark(c, 0.3), light(c, 0.3));
            x.rect(px, 12.0, 64.0, 50.0, c);
            for i in (3..64).step_by(5) {
                x.rect(px + i as f64, 12.0, 1.0, 50.0, d);
            }
            x.rect(px - 2.0, 11.0, 68.0, 2.0, l);
            x.rect(px + 12.0, 3.0, 40.0, 9.0, c);
            x.rect(px + 11.0, 2.0, 42.0, 2.0, l);
            x.words(name, px + 32.0, 5.5, 1.0, PAPER, Some(INK), flat);
            x.rect(px + 8.0, 15.0, 48.0, 29.0, 0x24161E);
            x.rect(px + 27.0, 50.0, 10.0, 12.0, 0x24161E);
            for q in [8.0, 46.0] {
                x.rect(px + q, 50.0, 10.0, 7.0, 0xFFE0A0);
            }
        }
        x.rect(0.0, 58.0, 8.0, 4.0, 0xC08A50);
        for i in 0..many {
            x.rect(i as f64 * 80.0 + 72.0, 58.0, 16.0, 4.0, 0xC08A50);
        }
        x.rect(0.0, 61.0, w, 19.0, SAND);
        for i in 0..(17.5 * many as f64).ceil() as i32 {
            x.rect(rnd(i as f64) * w, 62.0 + rnd(i as f64 + 40.0) * 17.0, 4.0, 1.0, pebble(i));
        }
    }
    /// A rope across the street, pulled tight as they come.
    fn rope(t: f64, f: &mut Px, o: &Raid) {
        let (left, tight) = (o.who as f64 * 80.0 + 18.0, t > o.hit - 0.3 && t < o.hit + 0.7);
        let y = if tight { 64.0 } else { 75.0 };
        f.line_by(left + 26.0, y + if tight && t < o.hit + 0.2 { (t * 60.0).sin() } else { 0.0 }, left + 26.0, 76.0, WOOD, 2.0);
        for i in 0..=26 {
            let m = i as f64;
            f.dot(left + m, y + if tight { 0.0 } else { 3.0 } * (m / 26.0 * PI).sin(), ROPE);
        }
        f.line_by(left, 60.0, left, 76.0, WOOD, 2.0);
    }
    /// The water tower: it tips over them.
    fn tower(n: &Now, x: &mut Px, f: &mut Px, o: &Raid) {
        let (t, a, px) = (n.t, o.hit, o.who as f64 * 80.0 + 80.0);
        let tip = ease((t - a + 0.2) / 0.25) - ease((t - a - 1.2) / 0.5);
        for q in [-9.0, 9.0] {
            x.line_by(px + q, 62.0, px + q * 0.8, 34.0, WOOD, 2.0);
        }
        x.line(px - 8.0, 58.0, px + 8.0, 40.0, WOOD);
        x.with(|x| {
            x.shift(px, 34.0);
            x.turn(-tip * 0.9);
            for j in 0..16 {
                x.rect(-11.0, j as f64 - 16.0, 22.0, 1.0, if j % 5 == 4 { 0x4A3020 } else { BARREL });
            }
            x.rect(-12.0, -18.0, 24.0, 2.0, WOOD);
        });
        // (while it waits, it goes on pouring: each drop starts again, as long as there's any to come)
        let (since, waited) = (t - a + 0.1, n.c - t);
        if since > 0.0 && since < 1.0 {
            for i in 0..150 {
                let m = i as f64;
                let v = since - rnd(m) * 0.35;
                let v = if waited > 0.01 { (v + waited).rem_euclid(0.7) } else { v };
                if v > 0.0 && v < 0.7 && v <= since && v >= since - 0.5 {
                    f.rect(px - 12.0 - v * (20.0 + 50.0 * rnd(m + 3.0)), 27.0 + v * v * 140.0 + 4.0 * rnd(m + 5.0), 2.0, 2.0 + 3.0 * v, if i % 4 != 0 { WATER } else { FOAM });
                }
            }
        }
        let u = t - a - 0.25;
        if u > 0.0 && u < 2.2 {
            x.oval(px - 34.0, 74.0, 26.0 * (u * 4.0).min(1.0) * (1.0 - cl((u - 1.4) / 0.8)), 3.0, WATER);
        }
    }
    fn barrels(n: &Now, f: &mut Px, o: &Raid) {
        // (once the new version has started, their clock is behind the story's: they came down long ago)
        if n.c < n.t {
            return;
        }
        let (t, left) = (n.t, o.who as f64 * 80.0);
        for i in 0..4 {
            let m = i as f64;
            let s = t - (o.hit - 0.42 + m * 0.13);
            if s >= 1.3 {
                continue;
            }
            let (px, y) = if s > 0.42 {
                let v = s - 0.42;
                // (while it waits, they drop to the ground)
                let down = ease(n.at.held as f64 / 0.3);
                (left + 26.0 + v * 70.0 * (0.6 + 0.4 * m), mix(73.0 - 60.0 * v * (1.0 - v * 1.1) * 1.5, 73.0, down))
            } else if s > 0.0 {
                (left + s * 62.0, 73.0)
            } else {
                (left + 12.0 - m * 7.0 + if i > 1 { 7.0 } else { 0.0 }, if i > 1 { 60.0 } else { 69.0 })
            };
            f.disc(px, y, 5.0, BARREL);
            f.ring(px, y, 5.0, WOOD);
            let (si, co) = (s.max(0.0) * 14.0).sin_cos();
            f.line(px - co * 4.0, y - si * 4.0, px + co * 4.0, y + si * 4.0, WOOD);
        }
    }
    fn bell(n: &Now, x: &mut Px) {
        let swing = if n.t > 6.45 && n.t < 8.0 { (n.c * 21.0).sin() * 4.0 } else { 0.0 };
        x.rect(66.0, 3.0, 2.0, 9.0, WOOD);
        x.rect(76.0, 3.0, 2.0, 9.0, WOOD);
        x.rect(65.0, 2.0, 14.0, 2.0, WOOD);
        for j in 0..6 {
            let m = j as f64;
            x.rect(70.0 - m * 0.5 + swing * 0.3 * m / 3.0, 4.0 + m, 4.0 + m, 1.0, if j == 5 { 0xB07F1C } else { GOLD });
        }
    }
    /// They ride in, tumble, sit there dazed, and then make a run for it.
    fn raiders(n: &Now, f: &mut Px) {
        let (t, w, kinds) = (n.t, n.w, if n.many > 4 { 8 } else { 4 });
        for (lot, o) in raids(n.many).into_iter().enumerate() {
            // how far they fall, and how high
            let (slide, high) = match o.trap { Trap::Rope => (16.0, 26.0), Trap::Tower => (6.0, 10.0), Trap::Barrels => (4.0, 20.0), Trap::Pies => (4.0, 10.0) };
            let wet = o.trap == Trap::Tower;
            for i in 0..if o.trap == Trap::Pies { 3 } else { 2 } {
                let m = i as f64;
                let (go, at, stop, y) = (o.hit - o.ride() + m * 0.1, o.hit + m * 0.12, o.x + m * 22.0, 78.0 - m * 2.0);
                let (coat, kind) = ([0x6A4630, 0x3A3040, 0x8E6A4A][i % 3], (lot + i) % kinds);
                if t < go {
                    continue;
                }
                if t < at {
                    let (px, turn) = (mix(w + 30.0 + m * 22.0, stop, cl((t - go) / (at - go))), n.c * 24.0 + m);
                    let bob = 1.5 * (turn * 0.5).sin().abs();
                    horse(f, px, y - bob, coat, turn, -1.0, false);
                    bandit(f, px + 1.0, y - 9.0 - bob, 0.62, kind, Mood { left: 0.6, ..MEAN });
                    for q in 0..3 {
                        let u = (n.c * 3.0 + q as f64 / 3.0) % 1.0;
                        f.disc(px + 14.0 + u * 12.0, y - 1.0 - 3.0 * u, 1.0 + 2.0 * u, 0xE9CDA4);
                    }
                    continue;
                }
                // (a hair quicker down than in the film, so that nobody hangs in the air while it waits)
                let (u, turn) = (t - at, n.c * 30.0 + m);
                let (fall, back) = (cl(u / 0.3), (u - 1.0).max(0.0) * 150.0 * o.far);
                let px = stop - slide * fall + back;
                if px > w + 30.0 {
                    continue;
                }
                if u < 1.0 {
                    let hop = high * (PI * fall).sin();
                    horse(f, stop + 8.0, y, coat, 0.0, -1.0, !wet && u < 0.8);
                    bandit(f, px - 3.0, y + 1.0 - hop, 0.62, kind, Mood { look: Look::Dizzy, up: true, hat: wet && u < 0.1, ..MEAN });
                    for q in 0..3 {
                        let (s, c) = (n.c * 6.0 + q as f64 * 2.1).sin_cos();
                        f.rect(px - 3.0 + 7.0 * c, y - 22.0 + 2.0 * s - hop, 2.0, 2.0, SPARK);
                    }
                } else {
                    horse(f, px + 18.0, y - 1.5 * (turn * 0.5).sin().abs(), coat, turn, 1.0, false);
                    bandit(f, px - 2.0, y + 1.0, 0.62, kind, Mood { look: Look::Wide, up: true, hat: false, step: turn.sin(), ..MEAN });
                }
            }
        }
    }
    /// The last lot gets a pie each, and more: they fly right across the street.
    fn pies(n: &Now, f: &mut Px) {
        let t = n.t;
        let more = (((n.w - 176.0) / 36.0).floor() + 1.0).max(0.0) as usize;
        for i in 0..9 + more {
            let m = i as f64;
            let to = if i < 9 { 44.0 + (i % 3) as f64 * 22.0 + if i > 5 { 14.0 } else { 0.0 } } else { 120.0 + (m - 9.0) * 36.0 };
            // (thrown from close by)
            let who = match i {
                0..9 => [0, 1, 0, 1, 2, 0, 1, 0, 2][i] % n.many,
                _ if n.many == 4 => [1, 3, 2, 3, 2][i - 9],
                _ => ((to / 80.0) as usize + (i - 9) % 2).min(n.many - 1),
            };
            let a = Q[3] - 0.12 + m * 0.1;
            let u = (t - a) / 0.42;
            if u > 0.0 && u < 1.0 {
                let (px, y) = (mix(who as f64 * 80.0 + 40.0, to, u), mix(40.0, 64.0, u) - 18.0 * (PI * u).sin());
                f.oval(px, y, 4.0, 2.0, 0xC98A4A);
                f.oval(px, y - 1.5, 3.4, 1.8, 0xFFF6E6);
            }
            f.burst(t, a + 0.42, (to, 64.0), 12, 50.0, &[0xFFF6E6, PURE, 0xE9685F], 0.5, 60.0, m * 13.0);
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        const STREETS: [&str; 9] = ["", "", "town street 2", "town street 3", "town street 4", "town street 5", "town street 6", "town street 7", "town street 8"];
        let (t, w, middle) = (n.t, n.w, n.w / 2.0);
        x.bands(w, 0.0, 58.0, &MORNING);
        x.disc(middle - 10.0, 10.0, 6.0, 0xFFF3C0);
        for i in 0..(1.75 * n.many as f64).ceil() as i32 {
            cloud(x, (i as f64 * 57.0 + n.c * 3.0) % (w + 70.0) - 40.0, 4.0 + (i * 3 % 14) as f64, 20.0);
        }
        // (one in each gap between two buildings)
        for i in 0..n.many - 1 {
            let (at, wide, high, c) = [(64.0, 20.0, 22.0, 0xC98A5A), (70.0, 18.0, 18.0, 0xB97A50), (66.0, 16.0, 24.0, 0xC98A5A)][i % 3];
            mesa(x, i as f64 * 80.0 + at, 60.0, wide, high, c);
        }
        x.stamp(&pic(STREETS[n.many], w as i32, 80, (0.0, 0.0), |x| street(x, n.many)), 0.0, 0.0);
        for (i, ((cx, cy), (c, band))) in mid.iter().copied().zip(HATS.into_iter().zip(SCARVES)).enumerate() {
            let left = i as f64 * 80.0;
            hat(f, cx, cy - 7.0, c, band);
            if i == 0 {
                star(f, cx, cy - 13.0, 3.2, 0.0);
            }
            scarf(f, cx, cy + 8.0, band);
            f.rect(left + 12.0, 45.0, 56.0, 2.0, 0xE9C99A);
            for i in 0..10 {
                f.rect(left + 14.0 + i as f64 * 5.8, 47.0, 1.5, 5.0, 0xC79A62);
            }
            f.rect(left + 10.0, 52.0, 60.0, 2.0, 0x8A5A34);
        }
        let l = raids(n.many);
        for o in &l {
            match o.trap {
                Trap::Rope => rope(t, f, o),
                Trap::Tower => tower(n, x, f, o),
                Trap::Barrels => barrels(n, f, o),
                Trap::Pies => {}
            }
        }
        bell(n, x);
        raiders(n, f);
        for (i, o) in l.iter().enumerate() {
            let cols: &[C] = if o.trap == Trap::Tower { &[FOAM, WATER] } else { &[0xE9CDA4, PURE, SPARK] };
            f.burst(t, o.hit, (o.x, 68.0), 26, 70.0, cols, 0.6, 50.0, i as f64 * 30.0);
        }
        pies(n, f);
        if t > 7.9 && t < 9.9 {
            for i in 0..4 {
                let m = i as f64;
                tumbleweed(f, 60.0 + (t - 7.9) * 170.0 * (n.many as f64 / 4.0).max(1.0) - m * 34.0, 74.0 - 6.0 * (t * 7.0 + m).sin().abs(), 4.0, t * 9.0 + m);
            }
        }
        if t > 9.9 {
            // bunting comes down across the street
            let k = ease((t - 9.9) / 0.4);
            for i in 0..=13 * n.many {
                let px = i as f64 * 6.2;
                let y = -6.0 + k * (52.0 + 4.0 * ((px % 80.0) / 80.0 * PI).sin());
                for j in 0..4 {
                    let j = j as f64;
                    f.rect(px + j * 0.5, y + j, 4.0 - j, 1.0, [0xE9685F, 0xFFF6E6, WATER][i % 3]);
                }
            }
            f.words("TOWN SAVED", middle, 58.0, 2.0, PAPER, Some(INK), drop_in(t, 10.15, 5.0));
            if t > 10.7 {
                f.words(n.new(), middle, 69.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}
pub const SOLO: Scene = jail::SCENE;
pub const GROUP: Scene = raid::SCENE;

#[cfg(test)]
#[test]
fn theme_town() {
    super::tests::same_as_film("town", &jail::FILM, &raid::FILMS[2]);
    super::tests::sounds_like_film("town", [&SOLO, &GROUP]);
}
