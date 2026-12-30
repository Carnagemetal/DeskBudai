//! Sunset Showdown. On its own: the sun goes down as the update comes in, and when it touches the ground, they draw. For a
//! group: as many of them as of us, and one coin; when it lands, they draw.

use super::kit::*;
use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::west::*;
use super::{EYES, Film, Now, Pair, put, show};

/// The sky with the sun in it, and once it has gone.
const LOW: [C; 7] = [0x2A1846, 0x4B2356, 0x7A2F5C, 0xB0424F, 0xDD6240, 0xF28A3E, 0xF9B552];
const NIGHT: [C; 7] = [0x0D0B24, 0x151133, 0x1F1840, 0x2B1F4C, 0x3A2654, 0x4A2D58, 0x5A345A];
const INK: C = 0x1A1030;
const HAND: C = 0xE0A878;
const LONG_SHADOW: C = 0x280E22;

/// The sky, how dark it is, and the ground from `foot` down, with this many stars and stones.
fn evening(x: &mut Px, w: f64, foot: f64, night: f64, many: i32, high: f64) {
    let mut sky = LOW;
    sky.iter_mut().zip(NIGHT).for_each(|(c, n)| *c = blend(*c, n, night));
    x.bands(w, 0.0, foot, &sky);
    if night > 0.0 {
        for i in (0..many).map(f64::from).filter(|i| rnd(*i) < night) {
            x.dot(rnd(i + 2.0) * w, rnd(i + 60.0) * high, PURE);
        }
    }
}
/// It goes down behind the ground at `foot`; `low`: how far down it is. `slats`: from where, how wide, how many and how far apart.
fn sun(x: &mut Px, (px, y): (f64, f64), rad: f64, foot: f64, low: f64, slats: (f64, f64, i32, f64)) {
    x.with(|x| {
        x.only(0.0, 0.0, x.w as f64, foot);
        x.disc(px, y, rad, 0xFFC15C);
        x.disc(px, y, rad - 2.0, blend(0xFFE7A0, 0xFF7A3C, low));
        for i in 0..slats.2 {
            x.rect(slats.0, y + 3.0 + i as f64 * slats.3, slats.1, 1.0, blend(0xF28A3E, 0xB0424F, low));
        }
    });
}
fn stone(i: i32, night: f64) -> C {
    if i % 2 != 0 { blend(0x96492E, 0x3A2240, night) } else { blend(0xD98A52, 0x5E3A58, night) }
}
/// A hat that was shot off, turned by `a`.
fn lost_hat(x: &mut Px, px: f64, y: f64, a: f64, s: f64) {
    let (si, co) = a.sin_cos();
    for j in -6..=1 {
        for i in -9i32..=9 {
            if j >= 0 || i.abs() <= 4 {
                let (n, m) = (i as f64, j as f64);
                x.dot(px + (n * co - m * si) * s, y + (n * si + m * co) * s, if j == -1 { 0xB8322F } else { 0x2B2030 });
            }
        }
    }
}
/// A six-shooter that points to the right (`way` 1) or to the left (-1), turned by `a`.
fn gun(x: &mut Px, px: f64, y: f64, way: f64, a: f64, s: f64) {
    let (si, co) = a.sin_cos();
    let mut q = |i: f64, j: f64, c: C| x.dot(px + (i * co - j * si) * way * s, y + (i * si + j * co) * s, c);
    for i in 0..13 {
        q(i as f64, -3.0, 0xB9C0D2);
        q(i as f64, -2.0, 0x7C849C);
    }
    for i in 1..6 {
        for j in -3..2 {
            q(i as f64, j as f64, if j < -1 { 0xDDE2F0 } else { 0x8A91A8 });
        }
    }
    for j in 0..7 {
        for i in -3..1 {
            q(i as f64 - j as f64 * 0.4, j as f64 - 1.0, LEATHER);
        }
    }
}
/// The flash of a shot, from 0 to 1.
fn flash(f: &mut Px, px: f64, y: f64, u: f64) {
    if !(0.0..=1.0).contains(&u) {
        return;
    }
    let far = 9.0 * (1.0 - u * 0.5);
    for i in 0..8 {
        let (s, c) = (i as f64 / 8.0 * TAU + 0.2).sin_cos();
        let (far, c1) = if i % 2 != 0 { (far, GOLD) } else { (far * 0.6, PURE) };
        f.line_by(px, y, px + c * far, y + s * far, c1, 2.0);
    }
    f.disc(px, y, 3.0, PURE);
}

// ----------------------------------------------------------------------------- one to one ---

mod duel {
    use super::*;
    const FULL: f64 = 7.1;
    const DRAW: f64 = 8.0;
    const END: f64 = 11.7;
    const Q: [f64; 4] = [2.4, 3.9, 5.5, FULL];
    pub const FILM: Film = Film { end: END, shake: |t| jolt(t, DRAW, 1.8, 7.0), eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "Sunset Showdown", cells: row, few: 1, many: 1, best: 1, len: 12.4, win: 10.0,
        // (the sun rests; and it's before each of the close-ups, not in one)
        gates: |_| vec![(25, 1.55), (50, 2.7), (75, 4.25)], rest: 6.25, bar: (0.2, 7.3),
        label: "SUNSET", lab: GOLD, col: |_, _| RUST, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    /// How far open the close-up from `a` is.
    fn close_up(t: f64, a: f64) -> f64 {
        ease((t - a) / 0.16).min(1.0 - ease((t - a - 1.05) / 0.14))
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        for i in 0..7 {
            let a = 800.0 + i as f64 * 930.0;
            s.extend([(a, 330.0, 328.0, 420.0, 0.10, Sine), (a + 210.0, 392.0, 390.0, 300.0, 0.07, Sine)]);
        }
        for i in 0..13 {
            s.push((900.0 + i as f64 * 500.0, 1500.0, 1400.0, 24.0, 0.10, Hiss));
        }
        wind(&mut s, 7.6);
        for a in [2850.0, 4400.0] {
            s.extend([(a, 98.0, 98.0, 500.0, 0.2, Square), (a, 60.0, 60.0, 500.0, 0.22, Sine)]);
        }
        // the clock strikes
        for a in [5900.0, 6500.0, 7100.0] {
            s.extend([(a, 523.0, 520.0, 900.0, 0.13, Sine), (a, 1046.0, 1040.0, 600.0, 0.06, Sine)]);
        }
        let d = DRAW * 1000.0;
        s.extend([(d - 80.0, 2200.0, 900.0, 60.0, 0.16, Hiss), (d, 1800.0, 90.0, 360.0, 0.44, Hiss), (d, 160.0, 45.0, 320.0, 0.36, Sine), (d + 120.0, 2600.0, 3400.0, 260.0, 0.10, Sine)]);
        s.extend([(9150.0, 1200.0, 500.0, 160.0, 0.12, Sine), (9350.0, 700.0, 300.0, 90.0, 0.14, Square)]);
        for i in 0..6 {
            s.push((9500.0 + i as f64 * 85.0, 300.0, 160.0, 45.0, 0.12, Hiss));
        }
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        let k = ease((t - 9.7) / 0.5);
        e.size = small(t, END, 0.5);
        e.x = on * (mix(-45.0, -30.0, k) + 5.0 * keys(t, &[(1.0, 0.0), (1.3, 1.0), (9.6, 1.0), (9.8, 0.0)]));
        e.y = on * mix(48.0, 30.0, k);
        if t > 1.2 && t < DRAW {
            e.open *= mix(1.0, 0.5, ease((t - 1.2) / 0.4));
        }
        if t > 7.35 && t < DRAW {
            e.open *= 0.75;
        }
        e.blink(t, 2.1);
        e.blink(t, DRAW + 0.6);
        e.joyful(t, 10.1, END - 0.35, 5.0);
        vec![e]
    }
    fn street(x: &mut Px, low: f64, night: f64) {
        mesa(x, 34.0, 56.0, 9.0, 7.0, 0x6B2C41);
        x.rect(0.0, 55.0, 80.0, 25.0, blend(0xB8643A, 0x4A2C48, night));
        for i in 0..26 {
            let m = i as f64;
            x.rect(rnd(m) * 80.0, 57.0 + rnd(m + 40.0) * 22.0, 2.0 + rnd(m + 7.0) * 5.0, 1.0, stone(i, night));
        }
        let lit = night > 0.4;
        house(x, &House { at: (-6.0, 57.0), size: (24.0, 34.0), c: 0x6A3A2C, lit, door: 7.0, ..HOUSE });
        // its clock goes round with the sun
        x.rect(0.0, 10.0, 13.0, 15.0, 0x7E4634);
        x.rect(-1.0, 8.0, 15.0, 2.0, 0xA8644A);
        x.disc(6.5, 17.0, 4.5, 0xF1DDB0);
        let (s, c) = (-1.57 + low * 3.14).sin_cos();
        x.line(6.5, 17.0, 6.5 + 3.0 * c, 17.0 + 3.0 * s, 0x2A1A20);
        x.line(6.5, 17.0, 6.5, 13.5, 0x2A1A20);
        house(x, &House { at: (72.0, 57.0), size: (20.0, 30.0), c: 0x5C3044, lit, ..HOUSE });
    }
    /// The one in front of the sun, with a long shadow.
    fn outlaw(n: &Now, x: &mut Px, f: &mut Px, low: f64, night: f64) {
        let (t, shot) = (n.t, n.t > DRAW + 0.03);
        let run = ((t - 9.45) * 38.0).max(0.0);
        let px = 57.0 + run * 0.6;
        if run < 60.0 {
            if night < 0.9 {
                for i in 0..(4.0 + 18.0 * low).ceil() as i32 {
                    x.rect_a(px - 2.0 - i as f64 * 0.7, 58.0 + i as f64, 9.0, 1.0, LONG_SHADOW, 0.45);
                }
            }
            let step = if run > 0.0 { (n.c * 34.0).sin() } else { 0.0 };
            bandit(x, px, 58.0, 1.0, 0, Mood { look: if shot { Look::Wide } else { Look::Mean }, hat: !shot, up: shot, twitch: t > 4.0 && !shot && (n.c * 26.0).sin() > 0.0, step, left: if run > 0.0 { -1.0 } else { 0.4 } });
        }
        let u = t - DRAW;
        if shot && u < 1.9 {
            lost_hat(f, px + 10.0 * u, 28.0 - 58.0 * u + 46.0 * u * u, u * 13.0, 1.0);
        }
        if t > 9.1 && t < 9.45 {
            x.rect(px - 7.0, 54.0, 14.0, 2.0, WOOD);
        }
    }
    /// Two close-ups of eyes, right across: ours, then the outlaw's.
    fn close_ups(n: &Now, f: &mut Px) {
        let strip = |f: &mut Px, k: f64, draw: &dyn Fn(&mut Px)| {
            if k > 0.02 {
                let h = 22.0 * k;
                f.rect(0.0, 32.0 - h / 2.0 - 1.0, 80.0, h + 2.0, BLACK);
                f.with(|f| {
                    f.only(0.0, 32.0 - h / 2.0, 80.0, h);
                    draw(f);
                });
            }
        };
        strip(f, close_up(n.t, 2.8), &|f| {
            f.rect(0.0, 20.0, 80.0, 24.0, 0x8A4A2E);
            f.rect(0.0, 16.0, 80.0, 7.0, 0x5E3520);
            f.rect(0.0, 23.0, 80.0, 1.0, 0x3A1F14);
            for q in [21.0, 59.0] {
                f.oval(q, 33.0, 12.0, 5.0, 0xF6F6F8);
                f.rect(q - 14.0, 27.0, 28.0, 3.0, 0x5E3520);
            }
        });
        let t = n.t;
        strip(f, close_up(t, 4.35), &|f| {
            f.rect(0.0, 20.0, 80.0, 24.0, 0x4F2E80);
            f.rect(0.0, 20.0, 80.0, 5.0, 0x2B2030);
            f.rect(0.0, 40.0, 80.0, 5.0, 0x23182A);
            let side = if t > 4.95 { -3.0 } else if t > 4.75 { 3.0 } else { 0.0 };
            for q in [22.0, 58.0] {
                f.rect(q - 10.0, 29.0, 20.0, 7.0, PALE_GOLD);
                f.rect(q - 2.0 + side, 29.0, 5.0, 7.0, 0x1A1016);
                f.rect(q - 11.0, 27.0, 22.0, 3.0, 0x331B58);
            }
            if t > 4.9 {
                f.rect(71.0, 29.0 + (t - 4.9) * 14.0, 2.0, 3.0, 0x9ED8F5);
            }
        });
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, (cx, cy)) = (n.t, mid[0]);
        let (low, night) = (quarters(t, &Q), ease((t - DRAW - 0.6) / 1.6));
        evening(x, 80.0, 56.0, night, 26, 34.0);
        sun(x, (57.0, mix(20.0, 55.0, low) + 22.0 * night), 19.0, 56.0, low, (38.0, 38.0, 4, 4.0));
        street(x, low, night);
        tumbleweed(x, (n.c * 17.0) % 130.0 - 20.0, 60.0 - 4.0 * (n.c * 3.0).sin().abs(), 4.0, n.c * 5.0);
        outlaw(n, x, f, low, night);
        // us: hat, scarf and one hand
        shade(x, cx, cy, 32.0);
        f.rect(cx - 14.0, cy + 13.0, 28.0, 30.0, 0x5A3A28);
        f.rect(cx - 14.0, cy + 13.0, 28.0, 1.0, 0x8A5E40);
        f.rect(cx - 18.0, cy + 18.0, 5.0, 20.0, 0x4A2E20);
        f.rect(cx + 13.0, cy + 18.0, 5.0, 20.0, 0x4A2E20);
        hat(f, cx, cy - 7.0, LEATHER, 0xB8322F);
        scarf(f, cx, cy + 9.0, 0xC9342F);
        let u = t - DRAW;
        if u >= -0.06 && t < 9.9 {
            let a = if u < 0.3 { -0.5 * (-9.0 * u.max(0.0)).exp() } else { -1.2 * ease((t - 9.0) / 0.2) };
            f.rect(cx + 15.0, cy + 13.0, 6.0, 5.0, HAND);
            gun(f, cx + 20.0, cy + 12.0, 1.0, a - 0.45, 1.0);
            flash(f, cx + 34.0, cy + 2.0, u / 0.16);
            if t > 8.3 && t < 9.7 {
                for i in 0..5 {
                    let q = (n.c * 1.1 + i as f64 / 5.0) % 1.0;
                    f.disc(cx + 33.0 + 2.0 * (q * 7.0).sin(), cy + 1.0 - q * 18.0, 1.0 + 1.6 * q, 0xC9BFD0);
                }
            }
        } else {
            let itch = if u < 0.0 && t > 5.8 { r((n.c * 24.0).sin() * 0.7) } else { 0.0 };
            f.rect(cx + 13.0, cy + 28.0 + itch, 6.0, 5.0, HAND);
            gun(f, cx + 17.0, cy + 31.0, 1.0, 1.25, 0.7);
        }
        close_ups(n, f);
        if t > DRAW && t < DRAW + 0.05 {
            f.rect(0.0, 0.0, 80.0, 80.0, PURE);
        }
        if t > 10.1 {
            f.words("TOO SLOW", 46.0, 57.0, 1.0, CREAM, Some(INK), drop_in(t, 10.1, 4.0));
            if t > 10.5 {
                f.words(n.new(), 46.0, 66.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}
/// The wind till `end`.
fn wind(s: &mut super::Notes, end: f64) {
    let mut t = 0.5;
    while t < end {
        s.push((t * 1000.0, 240.0 + 80.0 * (t * 2.0).sin(), 280.0 + 90.0 * (t * 2.0 + 1.0).sin(), 640.0, 0.045, Hiss));
        t += 0.6;
    }
}

// --------------------------------------------------------------------------- all of them ---

mod gang {
    use super::*;
    const FULL: f64 = 6.9;
    /// the coin goes up, and comes down
    const TOSS: f64 = 7.25;
    const LAND: f64 = 8.75;
    const END: f64 = 12.0;
    const Q: [f64; 4] = [2.4, 3.9, 5.4, FULL];
    const MATCH: C = 0xFFE08A;
    const fn film<const MANY: usize>() -> Film {
        Film { end: END, shake: |t| (0..MANY).map(|i| jolt(t, shot(i, MANY), if MANY > 4 { 1.0 } else { 1.3 }, 9.0)).sum(), eyes, paint, over: None }
    }
    /// For two of us, for three, and so on: each number shoots at times of its own.
    pub static FILMS: [Film; 7] = [film::<2>(), film::<3>(), film::<4>(), film::<5>(), film::<6>(), film::<7>(), film::<8>()];
    pub const SCENE: Scene = Scene {
        name: "Sunset Showdown", cells: row, few: 2, many: 8, best: 4, len: 12.7, win: 10.35,
        gates, rest: 6.05, bar: (0.2, 7.1),
        label: "SUNSET", lab: GOLD, col: |_, _| RUST, num: WHITE,
        script: |t, n| quarters(t as f64, &times(n)) as f32, view, draw: |p, a| show(p, a, a.who.len(), &FILMS[a.who.len() - 2]), sound,
    };
    /// One turn each, or two each for two of us.
    fn times(many: usize) -> Vec<f64> {
        turns(&Q, if many == 2 { 4 } else { many })
    }
    /// What there is to do, one after the other: tip the hat, spin the gun, spit out the match, toss the star.
    #[derive(Clone, Copy, PartialEq)]
    enum Act {
        Tip,
        Spin,
        Spit,
        Toss,
    }
    /// Who does what, and when.
    fn acts(many: usize) -> impl Iterator<Item = (usize, Act, f64)> {
        const ALL: [Act; 4] = [Act::Tip, Act::Spin, Act::Spit, Act::Toss];
        times(many).into_iter().enumerate().map(move |(i, a)| (i % many, ALL[i % 4], a))
    }
    /// Each is before one of the turns, when nobody blinks, no hat is half way down and no match or star is in the air. With
    /// six or more there's no such moment between a spun gun and the next turn: it goes on spinning while it waits.
    fn gates(many: usize) -> Vec<(u8, f32)> {
        waits(match many {
            3 => &[1.55, 3.55],
            5 => &[1.55, 3.2, 4.3, 5.35],
            6 => &[1.55, 3.15, 3.6, 4.72, 5.5],
            7 => &[1.55, 2.85, 3.55, 4.41, 5.05, 5.9],
            // (the match and the star come so close together here that it waits before both of them)
            8 => &[1.55, 2.85, 3.2, 3.6, 4.7, 5.42, 5.85],
            _ => &[1.55, 2.85, 4.62],
        })
    }
    /// From the left to the right, and there and back again with two.
    fn view(t: f32, many: usize) -> f32 {
        if many == 2 {
            return keys(t as f64, &[(2.9, 0.0), (3.6, 1.0), (4.5, 1.0), (5.1, 0.0), (6.0, 0.0), (6.6, 1.0)]) as f32;
        }
        along(t, many, 1.0, 5.55)
    }
    /// How many are on the left, and face to the right.
    fn left(many: usize) -> usize {
        many.div_ceil(2)
    }
    /// Where the coin is, over a street this wide.
    fn coin(t: f64, w: f64) -> (f64, f64) {
        let u = (t - TOSS) / (LAND - TOSS);
        (mix(52.0, w - 52.0, u), 62.0 - 66.0 * (PI * u).sin())
    }
    /// When number `i` shoots.
    fn shot(i: usize, many: usize) -> f64 {
        LAND + 0.05 + i as f64 * if many > 4 { 0.5 / (many - 1) as f64 } else { 0.1 }
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s = vec![];
        // (more of them, but not louder)
        let soft = if many > 4 { 0.75 } else { 1.0 };
        for i in 0..7 {
            let a = 800.0 + i as f64 * 900.0;
            s.extend([(a, 330.0, 328.0, 420.0, 0.10, Sine), (a + 210.0, 392.0, 390.0, 300.0, 0.07, Sine)]);
        }
        wind(&mut s, 8.7);
        for (_, act, a) in acts(many) {
            let a = a * 1000.0;
            let (from, to, long, what) = match act {
                Act::Tip => (300.0, 120.0, 120.0, Sine),
                Act::Spin => (1900.0, 2500.0, 90.0, Hiss),
                Act::Spit => (500.0, 260.0, 160.0, Sine),
                Act::Toss => (2200.0, 1600.0, 70.0, Hiss),
            };
            s.extend([(a, from, to, long, 0.16 * soft, what), (a, 98.0, 98.0, 300.0, 0.14 * soft, Square)]);
            if act == Act::Spin {
                for i in 0..6 {
                    s.push((a + i as f64 * 70.0, 1300.0 + i as f64 * 60.0, 1000.0, 30.0, 0.10, Hiss));
                }
            }
        }
        let (a, l) = (TOSS * 1000.0, LAND * 1000.0);
        s.push((a, 2637.0, 2650.0, 420.0, 0.14, Sine));
        for i in 0..9 {
            s.push((a + 120.0 + i as f64 * 140.0, 2400.0, 2500.0, 40.0, 0.05, Sine));
        }
        s.extend([(l, 2093.0, 2080.0, 300.0, 0.2, Sine), (l, 3136.0, 3100.0, 200.0, 0.12, Sine)]);
        for i in 0..many {
            let (a, c) = (shot(i, many) * 1000.0, (i % 4) as f64);
            s.extend([(a, 1800.0, 90.0, 300.0, 0.34 * soft, Hiss), (a, 160.0, 45.0, 260.0, 0.28 * soft, Sine), (a + 80.0, 2300.0 + c * 300.0, 3300.0 + c * 200.0, 240.0, 0.07 * soft, Sine)]);
        }
        for i in 0..14 {
            s.push((9750.0 + i as f64 * 60.0, 300.0, 160.0, 45.0, 0.09, Hiss));
        }
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let on = on(t, END);
        let mut all: Vec<Pair> = (0..n.many).map(|i| {
            let (mut e, c) = (EYES, i as f64);
            e.size = small(t, END, 0.52);
            e.y = on * mix(46.0, 42.0, ease((t - 10.0) / 0.4));
            if t > 1.2 && t < LAND {
                e.open *= mix(1.0, 0.55, ease((t - 1.2 - c * 0.06) / 0.4));
            }
            // they all follow the coin
            if t > TOSS && t < LAND {
                let k = ease((t - TOSS) / 0.15) * (1.0 - ease((t - LAND + 0.12) / 0.1));
                e.x += on * k * ((coin(t, n.w).0 - (c * 80.0 + 40.0)) * 0.22).clamp(-15.0, 15.0);
                e.y -= on * k * 6.0;
                e.open = mix(e.open, 1.0, k);
            }
            e.blink(t, 2.9 + c * 0.37);
            e.x -= jolt(t, shot(i, n.many), 5.0, 9.0);
            e.joyful(t, 10.45 + c * 0.07, END - 0.35, 6.0);
            e
        }).collect();
        for (i, act, a) in acts(n.many) {
            let e = &mut all[i];
            match act {
                Act::Tip => e.y += on * 9.0 * bump(t, a - 0.25, a + 0.35),
                Act::Spin => e.y += on * 4.0 * bump(t, a - 0.1, a + 0.6),
                Act::Spit => e.x -= on * 9.0 * bump(t, a - 0.3, a + 0.3),
                Act::Toss => {}
            }
        }
        all
    }
    /// How many stars there are, and stones.
    fn strewn(many: usize) -> i32 {
        (17.5 * many as f64).ceil() as i32
    }
    /// The town, on both sides of the sun: more of it when there's room.
    fn street(n: &Now, x: &mut Px, night: f64) {
        const BROWN: C = 0x6A3A2C;
        const TAN: C = 0x7E4A38;
        const PLUM: C = 0x5C3044;
        let (w, mid, lit) = (n.w, n.w / 2.0, night > 0.4);
        mesa(x, mid + 46.0, 48.0, 24.0, 9.0, 0x6B2C41);
        mesa(x, mid - 64.0, 48.0, 14.0, 7.0, 0x6B2C41);
        x.rect(0.0, 47.0, w, 33.0, blend(0xB8643A, 0x4A2C48, night));
        for i in 0..strewn(n.many) {
            let m = i as f64;
            x.rect(rnd(m) * w, 49.0 + rnd(m + 40.0) * 30.0, 3.0 + rnd(m + 7.0) * 6.0, 1.0, stone(i, night));
        }
        let mut front = |left: f64, size: (f64, f64), c: C, sign: &'static str, step: bool, door: f64| house(x, &House { at: (left, 49.0), size, c, sign, step, door, lit });
        if n.many == 2 {
            front(1.0, (30.0, 30.0), BROWN, "BANK", true, 8.0);
            front(w - 32.0, (31.0, 32.0), PLUM, "SALOON", true, 8.0);
            return;
        }
        for i in (1..4).take_while(|i| *i as f64 * 80.0 + 62.0 < mid - 34.0) {
            let (left, odd) = (i as f64 * 80.0 + 8.0, i % 2 != 0);
            let (more, less) = if odd { (4.0, 0.0) } else { (0.0, 4.0) };
            front(left + 36.0, (15.0, 19.0), 0x5E3340, "", false, 5.0);
            front(left, (36.0, 27.0 + more), if odd { TAN } else { PLUM }, if odd { "STORE" } else { "JAIL" }, odd, 8.0);
            front(w - left - 51.0, (15.0, 21.0), BROWN, "", false, 5.0);
            front(w - left - 36.0, (36.0, 27.0 + less), if odd { BROWN } else { TAN }, if odd { "HOTEL" } else { "MAIL" }, !odd, 8.0);
        }
        front(2.0, (34.0, 30.0), BROWN, "BANK", true, 8.0);
        front(38.0, (22.0, 22.0), TAN, "", false, 8.0);
        front(w - 64.0, (38.0, 32.0), PLUM, "SALOON", true, 8.0);
        front(w - 24.0, (24.0, 23.0), BROWN, "", false, 8.0);
        cactus(x, 84.0, 49.0, 13.0, 0x2F5A44);
        cactus(x, w - 80.0, 49.0, 11.0, 0x2F5A44);
    }
    /// The gang on the far side of the street, each in its own window.
    fn bandits(n: &Now, x: &mut Px, low: f64, night: f64) {
        let (t, w, half) = (n.t, n.w, left(n.many));
        // (they run faster when it's further, and set off closer together)
        let far = (n.many as f64 / 4.0).max(1.0);
        for i in 0..n.many {
            let (c, hit, d) = (i as f64, shot(i, n.many) + 0.02, if i < half { -1.0 } else { 1.0 });
            let (run, shot) = (((t - 9.75 - c * 0.04 / far) * 110.0 * far).max(0.0), t > hit);
            // (each beside the one of us it's up against, and those in the middle a little closer)
            let px = c * 80.0 + 40.0 - d * if i + 1 == half || i == half { 28.0 } else { 32.0 } + d * run;
            if px > -20.0 && px < w + 20.0 {
                if night < 0.9 {
                    for i in 0..(3.0 + 9.0 * low).ceil() as i32 {
                        let m = i as f64;
                        x.rect_a(px - 4.0 + (px - w / 2.0) * 0.012 * m, 51.0 + m, 8.0, 1.0, LONG_SHADOW, 0.42);
                    }
                }
                let left = if t > TOSS && t < LAND { -0.5 * (coin(t, w).0 - px).signum() } else { 0.0 };
                let step = if run > 0.0 { (n.c * 34.0 + c).sin() } else { 0.0 };
                bandit(x, px, 51.0, 0.8, i, Mood { look: if shot { Look::Wide } else { Look::Mean }, hat: !shot, up: shot, twitch: t > 5.5 && !shot && (n.c * 24.0 + c * 2.0).sin() > 0.0, step, left });
            }
            let u = t - hit;
            if u > 0.0 && u < 1.8 {
                lost_hat(x, px + d * 14.0 * u, 25.0 - 52.0 * u + 44.0 * u * u, u * 12.0 * d, 0.85);
            }
        }
    }
    /// Us, each with a small thing to do.
    fn us(n: &Now, x: &mut Px, f: &mut Px, mid: &[(f64, f64)]) {
        let t = n.t;
        for (i, ((cx, cy), (c, band))) in mid.iter().copied().zip(HATS.into_iter().zip(SCARVES)).enumerate() {
            let hit = shot(i, n.many);
            let when = |what: Act| acts(n.many).find(|a| a.0 == i && a.1 == what).map(|a| a.2);
            let down = when(Act::Tip).map_or(0.0, |a| 3.0 * bump(t, a - 0.25, a + 0.35));
            shade(x, cx, cy, 30.0);
            f.rect(cx - 14.0, cy + 12.0, 28.0, 20.0, dark(c, 0.35));
            f.rect(cx - 14.0, cy + 12.0, 28.0, 1.0, c);
            hat(f, cx, cy - 7.0 + down, c, band);
            scarf(f, cx, cy + 8.0, band);
            let d = if i < left(n.many) { 1.0 } else { -1.0 };
            let hx = cx + d * 19.0;
            if t > hit - 0.09 && t < 10.1 {
                let u = t - hit;
                let a = if u < 0.4 { -0.55 * (-9.0 * u.max(0.0)).exp() } else { -1.1 * ease((t - 9.6) / 0.2) };
                gun(f, hx + d * 3.0, cy + 4.0, d, a, 1.0);
                f.rect(hx - 2.0, cy + 4.0, 6.0, 5.0, HAND);
                flash(f, hx + d * 18.0, cy + 1.0, u / 0.16);
            } else {
                match when(Act::Spin).filter(|a| t > a - 0.1 && t < a + 0.7) {
                    Some(a) => gun(f, hx, cy + 6.0 - 4.0 * (PI * cl((t - a + 0.1) / 0.8)).sin(), d, (n.c - a) * 24.0, 0.9),
                    None => gun(f, hx + d, cy + 20.0, d, 1.25, 0.7),
                }
                f.rect(hx - 2.0, cy + 17.0, 6.0, 4.0, HAND);
            }
            if let Some(a) = when(Act::Spit) {
                // it chews a match, spits it out, and has another
                let u = t - a;
                if !(0.0..=1.5).contains(&u) {
                    f.line(cx - 4.0, cy + 13.0, cx - 13.0, cy + 16.0 + (n.c * 5.0).sin(), MATCH);
                } else if u < 0.5 {
                    f.line(cx - 6.0 - u * 50.0, cy + 12.0 + u * u * 90.0, cx - 14.0 - u * 50.0, cy + 14.0 + u * u * 90.0, MATCH);
                }
            }
            let u = when(Act::Toss).map_or(0.0, |a| (t - a + 0.2) / 0.4);
            if u > 0.0 && u < 1.0 {
                star(f, cx + d * 18.0, cy + 17.0 - 10.0 * (PI * u).sin(), 3.0, 0.0);
            }
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, w, middle) = (n.t, n.w, n.w / 2.0);
        let (low, night) = (quarters(t, &times(n.many)), ease((t - 9.6) / 1.6));
        evening(x, w, 48.0, night, strewn(n.many), 30.0);
        sun(x, (middle, mix(18.0, 47.0, low) + 30.0 * night), 30.0, 48.0, low, (middle - 30.0, 60.0, 6, 4.5));
        street(n, x, night);
        tumbleweed(f, (n.c * 46.0) % (w + 100.0) - 40.0, 71.0 - 6.0 * (n.c * 3.2).sin().abs(), 5.0, n.c * 6.0);
        bandits(n, x, low, night);
        us(n, x, f, mid);
        if t > TOSS - 0.1 && t < LAND {
            let ((px, y), thin) = (coin(t, w), (3.4 * (t * 24.0).cos().abs()).max(0.6));
            for i in 1..6 {
                let a = t - i as f64 * 0.02;
                if a > TOSS {
                    let q = coin(a, w);
                    f.dot(q.0, q.1, MATCH);
                }
            }
            for j in -3..=3 {
                let m = j as f64;
                let half = thin * (1.0 - m * m / 14.0).sqrt();
                f.rect(px - half, y + m, 2.0 * half, 1.0, if j < 0 { PALE_GOLD } else { GOLD });
            }
        }
        if (LAND..9.7).contains(&t) {
            f.oval(w - 52.0, 63.0, 3.0, 1.4, GOLD);
            if t < LAND + 0.3 {
                f.spark(w - 52.0, 61.0, 2.0 + r(5.0 * (1.0 - (t - LAND) / 0.3)), PURE);
            }
        }
        if t > 10.45 {
            // (in two lines when there's only room for that)
            if n.many == 2 {
                f.words("TOWN AIN'T", middle, 2.0, 2.0, CREAM, Some(INK), drop_in(t, 10.45, 2.0));
                f.words("BIG ENOUGH", middle, 13.5, 2.0, CREAM, Some(INK), drop_in(t, 10.8, 3.0));
            } else {
                f.words("TOWN AIN'T BIG ENOUGH", middle, 4.0, 2.0, CREAM, Some(INK), drop_in(t, 10.45, 4.0));
            }
            if t > 11.0 {
                f.words(n.new(), middle, if n.many == 2 { 26.0 } else { 18.0 }, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}
pub const SOLO: Scene = duel::SCENE;
pub const GROUP: Scene = gang::SCENE;

#[cfg(test)]
#[test]
fn theme_sunset() {
    super::tests::same_as_film("sunset", &duel::FILM, &gang::FILMS[2]);
    super::tests::sounds_like_film("sunset", [&SOLO, &GROUP]);
}
