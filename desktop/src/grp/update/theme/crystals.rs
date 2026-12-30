//! The Crystals: old role-playing games. Your Turn: attack, magic, a potion, and then the special everyone waits for. The Great
//! Summons: everyone wakes a crystal, one after another, and together they call something enormous.

use super::kit::*;
use super::gear::{blue_box, face, gem, robe, wizard};
use super::super::pen::{C, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, put, show, tune};

/// Fire, ice, thunder and wind, then stone, moonlight, rain and blossom; and who calls each of them.
const POWER: [C; 8] = [0xFF7A4A, 0x7FD4FF, 0xFFD94A, 0x8AF0A0, 0xE0A060, 0xC79BFF, 0x5A8CFF, 0xFF9ED0];
const HATS: [C; 8] = [0xA8483E, 0x3E6CB0, 0x8A6A24, 0x3E8A5E, 0x7A5236, 0x6A46A0, 0x2C4A9E, 0xA84878];
const PALE_BLUE: C = 0x9FE0FF;
const LILAC: C = 0xC79BFF;
const NIGHT: C = 0x05040F;
const INK: C = 0x1B1440;
/// The tune for having won.
const WON: [f64; 9] = [392.0, 523.0, 0.0, 494.0, 587.0, 0.0, 659.0, 0.0, 784.0];

/// How much of a blow, bouncing up from who it hit.
fn number(f: &mut Px, u: f64, s: &str, x: f64, y: f64, c: C) {
    if (0.0..=0.95).contains(&u) {
        let up = 12.0 * ((u * 2.2).min(1.0) * PI).sin().abs() + if u > 0.45 { 2.0 * (u * 9.0).sin().abs() } else { 0.0 };
        f.words(s, x, y - up, 1.0, c, Some(0x10142E), flat);
    }
}
/// A magic circle, lying on the ground.
fn circle(x: &mut Px, cx: f64, cy: f64, (rx, ry): (f64, f64), c: C, t: f64) {
    x.ring_by(cx, cy, (rx, ry), c, 1.0);
    x.ring_by(cx, cy, (rx * 0.72, ry * 0.72), c, 1.0);
    for i in 0..8 {
        let (s, z) = (i as f64 / 8.0 * TAU + t * 0.8).sin_cos();
        x.disc(cx + z * rx * 0.86, cy + s * ry * 0.86, 1.2, c);
    }
    for i in 0..5 {
        let a = i as f64 / 5.0 * TAU - t * 0.5;
        let ((s, z), (s2, z2)) = (a.sin_cos(), (a + TAU * 0.4).sin_cos());
        x.line(cx + z * rx * 0.7, cy + s * ry * 0.7, cx + z2 * rx * 0.7, cy + s2 * ry * 0.7, c);
    }
}
fn staff(f: &mut Px, x: f64, y: f64, c: C) {
    f.rect(x - 1.0, y - 22.0, 2.0, 28.0, 0x7A5A3C);
    f.rect(x - 1.0, y - 22.0, 1.0, 28.0, 0xB08A5E);
    f.ring(x, y - 25.0, 3.4, 0xB9A06A);
    gem(f, x, y - 25.0, 3.0, c, 0.0);
}
/// A wizard's hat, this much of its usual size.
fn hat(f: &mut Px, cx: f64, cy: f64, c: C, k: f64) {
    f.with(|f| {
        f.shift(cx, cy);
        f.scale(k, k);
        f.shift(-cx, -cy);
        f.stamp(&wizard(c), cx, cy);
    });
}
/// While it waits they go up and down a little, a square at a time, each in its own time.
fn idle(n: &Now, i: usize) -> f64 {
    if n.at.held > 0.6 && (n.c * 2.6 + i as f64 * 1.7).sin() > 0.2 { SQ } else { 0.0 }
}

// ------------------------------------------------------------------------------ your turn ---

mod turn {
    use super::*;
    const FULL: f64 = 7.2;
    const HIT: f64 = 7.95;
    const END: f64 = 12.0;
    const Q: [f64; 4] = [2.5, 4.1, 5.7, FULL];
    pub const FILM: Film = Film { end: END, shake, eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "The Crystals", cells: row, few: 1, many: 1, best: 1, len: 12.7, win: 11.0,
        // (before it runs in, before it says the spell, and when the number over its head has settled)
        gates: |_| vec![(25, 2.05), (50, 3.5), (75, 5.36)], rest: 6.75, bar: (0.2, 7.45),
        label: "SPECIAL", lab: 0xFFD94A, col: |_, _| 0xE86AA8, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn shake(t: f64) -> f64 {
        jolt(t, 2.5, 1.6, 8.0) + jolt(t, 4.1, 1.6, 7.0) + jolt(t, 4.85, 1.3, 8.0) + jolt(t, HIT, 3.0, 2.4)
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        for (k, l) in [[131.0, 165.0], [131.0, 165.0], [147.0, 175.0], [123.0, 156.0]].iter().enumerate() {
            for j in 0..8 {
                let f = l[j % 2] * if j % 4 == 3 { 1.5 } else { 1.0 };
                s.push((700.0 + k as f64 * 1680.0 + j as f64 * 210.0, f, f, 130.0, 0.09, Square));
            }
        }
        // the pointer going down the menu
        for a in [1500.0, 1800.0, 3100.0, 3400.0, 4950.0, 5150.0, 6400.0, 6600.0] {
            s.push((a, 1175.0, 1175.0, 35.0, 0.12, Square));
        }
        s.extend([(2420.0, 600.0, 1900.0, 110.0, 0.2, Hiss), (2500.0, 900.0, 160.0, 200.0, 0.3, Hiss), (3650.0, 500.0, 1400.0, 420.0, 0.13, Sine), (4100.0, 2400.0, 900.0, 360.0, 0.24, Hiss), (4100.0, 2093.0, 1047.0, 360.0, 0.12, Sine), (4850.0, 300.0, 90.0, 240.0, 0.26, Hiss), (4850.0, 140.0, 60.0, 200.0, 0.22, Sine)]);
        s.extend(tune(5.45, &[784.0, 988.0, 1175.0, 1568.0], 0.12, 90.0, Sine));
        s.extend(tune(6.85, &[523.0, 659.0, 784.0, 1047.0, 1319.0], 0.13, 70.0, Square));
        for i in 0..9 {
            let i = i as f64;
            s.push((7500.0 + i * 55.0, 400.0 + i * 110.0, 800.0 + i * 140.0, 110.0, 0.09, Sine));
        }
        for i in 0..7 {
            let i = i as f64;
            s.extend([(HIT * 1000.0 + i * 110.0, 1600.0 - i * 120.0, 110.0, 170.0, 0.28, Hiss), (HIT * 1000.0 + i * 110.0, 130.0, 45.0, 150.0, 0.22, Sine)]);
        }
        s.push((9150.0, 900.0, 60.0, 900.0, 0.2, Hiss));
        s.extend(tune(10.05, &WON, 0.13, 95.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.44);
        let run = keys(t, &[(2.15, 0.0), (2.42, 1.0), (2.62, 1.0), (2.95, 0.0)]);
        e.x = on * (mix(52.0, 0.0, ease((t - 9.9) / 0.4)) - 46.0 * run + jolt(t, 4.85, 10.0, 6.0));
        e.y = on * (30.0 - 8.0 * hill(t, 2.15, 2.45) - 7.0 * hill(t, 5.5, 5.95)) + idle(n, 0);
        if (t > 3.6 && t < 4.15) || (t > 7.5 && t < 7.9) {
            e.open *= 0.12;
        }
        if t > 4.85 && t < 5.45 {
            e.open *= 0.5;
        }
        if t > 7.35 && t < 8.9 {
            e.y -= on * 9.0 * ease((t - 7.35) / 0.3) * (1.0 - ease((t - 8.6) / 0.3));
        }
        e.blink(t, 1.7);
        e.joyful(t, 10.15, END - 0.35, 9.0);
        vec![e]
    }
    /// The great beetle, with its middle here. `gone`: how much of it there isn't any more.
    fn beetle(x: &mut Px, f: &mut Px, (bx, by): (f64, f64), n: &Now, gone: f64) {
        let t = n.t;
        let hit = [2.5, 4.1].iter().any(|a| t > a + 0.02 && t < a + 0.1) || (t > HIT && t < 8.8 && (t * 18.0).sin() > 0.0);
        let c = if t > 4.1 && t < 4.7 { 0xA8D8F8 } else { 0x6E3F8E };
        // (hit, all of it flashes white)
        let [c, edge, seam, spot, lid] = if hit { [PURE, 0x1A1026, PURE, PURE, 0xFFE14A] } else { [c, dark(c, 0.45), dark(c, 0.45), light(c, 0.3), dark(c, 0.45)] };
        let mut l = Px::new(80, 80);
        for q in [-1.0, 1.0] {
            for k in 0..3 {
                let k = k as f64;
                let knee = (bx + q * (18.0 + k), by - 8.0 - k * 3.0 + (n.c * 4.0 + k * 2.0).sin() * 1.2);
                l.line_by(bx + q * 10.0, by - 2.0 - k * 4.0, knee.0, knee.1, edge, 2.0);
                l.line_by(knee.0, knee.1, bx + q * (20.0 + k), by + 2.0 - k, edge, 2.0);
            }
        }
        l.oval(bx, by - 10.0, 15.0, 12.0, edge);
        l.oval(bx - 1.0, by - 11.0, 14.0, 11.0, c);
        l.rect(bx - 1.0, by - 21.0, 1.0, 20.0, seam);
        for i in 0..14 {
            l.rect(bx - 10.0 + rnd(i as f64) * 18.0, by - 19.0 + rnd(i as f64 + 5.0) * 14.0, 2.0, 1.0, spot);
        }
        l.oval(bx + 3.0, by, 8.0, 6.0, seam);
        l.oval(bx + 3.0, by - 1.0, 7.0, 5.0, c);
        l.line_by(bx + 3.0, by - 5.0, bx + 9.0, by - 17.0, 0xF1DDB0, 2.0);
        l.line_by(bx + 9.0, by - 17.0, bx + 5.0, by - 21.0, 0xF1DDB0, 2.0);
        for q in [-1.0, 1.0] {
            l.rect(bx + 2.0 + q * 3.0, by - 2.0, 3.0, 2.0, 0xFFE14A);
            l.rect(bx + 1.5 + q * 3.0, by - 3.0, 4.0, 1.0, lid);
        }
        l.rect(bx, by + 3.0, 6.0, 1.0, 0x1A1026);
        l.thin(1.0 - gone);
        x.show(&l, 0.0, 0.0);
        if gone > 0.0 {
            for i in 0..30 {
                let m = i as f64;
                f.rect(bx + (rnd(m + 5.0) - 0.5) * 30.0, by - rnd(m + 9.0) * 20.0 - gone * (0.6 + rnd(m)) * 30.0, 1.0, 2.0, if i % 2 != 0 { LILAC } else { PURE });
            }
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, (cx, cy)) = (n.t, mid[0]);
        // how dark it gets for the special
        let dk = if t > 7.4 && t < 9.3 { ease((t - 7.4) / 0.2).min(1.0 - ease((t - 9.1) / 0.2)) } else { 0.0 };
        x.bands(80.0, 0.0, 44.0, &[0x1B1440, 0x2B1D5A, 0x43297A, 0x643A94, 0x8A50A4, 0xB06AAE].map(|c| blend(c, NIGHT, dk * 0.75)));
        for i in 0..30 {
            x.dot(rnd(i as f64) * 80.0, rnd(i as f64 + 30.0) * 34.0, if i % 5 != 0 { 0xA89AD8 } else { PURE });
        }
        let far = dk * 0.6 + 0.25;
        for (a, h, w) in [(6.0, 22, 8.0), (18.0, 14, 6.0), (66.0, 26, 9.0), (76.0, 16, 7.0), (54.0, 12, 5.0)] {
            for j in 0..h {
                let (q, y) = (w * (j as f64 / 5.0).min(1.0) * 0.5, 46.0 - (h - j) as f64);
                x.rect(a - q, y, q, 1.0, blend(0x7FB8F0, 0x0A0A20, far));
                x.rect(a, y, q, 1.0, blend(0x4A78C8, 0x0A0A20, far));
            }
        }
        x.bands(80.0, 44.0, 80.0, &[0x3A3468, 0x453E78, 0x524A88].map(|c| blend(c, NIGHT, dk * 0.6)));
        for i in 0..18 {
            x.rect(rnd(i as f64) * 80.0, 46.0 + rnd(i as f64 + 30.0) * 33.0, 5.0, 1.0, 0x5E569A);
        }
        let gone = cl((t - 9.1) / 0.8);
        if gone < 1.0 {
            beetle(x, f, (22.0 + 12.0 * hill(t, 4.6, 5.05), 44.0 + (n.c * 2.0).sin() * 0.8), n, gone);
        }
        // us
        f.stamp(&robe(HATS[1], 0.8), cx, cy + 9.0);
        face(x, cx, cy, 27.0);
        hat(f, cx, cy, HATS[1], 0.86);
        let cast = (t > 3.6 && t < 4.4) || (t > 7.4 && t < 9.0);
        staff(f, cx + if t > 2.15 && t < 2.7 { -16.0 } else { 17.0 }, cy + if cast { 10.0 } else { 16.0 }, LILAC);
        if cast {
            let q = if t > 7.0 { 14 } else { 8 };
            for i in 0..q {
                let m = i as f64;
                let (u, (s, z)) = ((n.c * 1.6 + m / q as f64) % 1.0, (m * 2.4).sin_cos());
                f.rect(cx + z * 18.0 * (1.0 - u), cy + 4.0 + s * 14.0 * (1.0 - u) - 8.0 * u, 1.0, 2.0, if i % 2 != 0 { 0x7FD4FF } else { PURE });
            }
        }
        // 1: the slash
        let u = (t - 2.42) / 0.25;
        if u > 0.0 && u < 1.0 {
            for i in 0..20 {
                let k = i as f64 / 19.0;
                if k < u * 1.6 {
                    f.rect(34.0 - k * 24.0, 20.0 + k * 26.0 + 5.0 * (k * 3.0).sin(), 4.0 - 4.0 * (k - 0.5).abs(), 2.0, PURE);
                }
            }
        }
        number(f, t - 2.55, "128", 22.0, 26.0, PURE);
        // 2: ice, up out of the ground
        let u = t - 4.0;
        if u > 0.0 && u < 0.75 {
            for i in 0..7 {
                let m = i as f64;
                let h = (10.0 + 10.0 * rnd(m)) * (u * 7.0 - m * 0.2).min(1.0);
                let mut j = 0.0;
                while j < h {
                    let w = 1.0 - j / h;
                    f.rect(6.0 + m * 5.4 - 1.95 * w, 50.0 - j, (4.0 * w).max(1.0), 1.0, if j % 4.0 == 1.0 { PURE } else { PALE_BLUE });
                    j += 1.0;
                }
            }
        }
        f.burst(t, 4.55, (22.0, 38.0), 26, 50.0, &[PURE, PALE_BLUE], 0.5, 60.0, 7.0);
        number(f, t - 4.2, "ICE 340", 24.0, 20.0, PALE_BLUE);
        // it hits back; 3: a potion
        number(f, t - 4.9, "64", cx - 2.0, cy - 18.0, 0xFF8A7A);
        let u = (t - 5.4) / 0.35;
        if u > 0.0 && u < 1.0 {
            let (px, y) = (mix(cx - 20.0, cx, u), cy - 10.0 - 16.0 * (PI * u).sin());
            f.rect(px - 2.0, y - 2.0, 5.0, 6.0, 0x5CE07A);
            f.rect(px - 1.0, y - 4.0, 3.0, 2.0, 0xE8E2D0);
        }
        f.burst(t, 5.75, (cx, cy), 24, 34.0, &[0x5CE07A, 0xD6FFE0], 0.8, -40.0, 3.0);
        number(f, t - 5.75, "+99", cx - 2.0, cy - 18.0, 0x8AF0A0);
        // 4: the special, stars out of the sky
        if dk > 0.0 {
            for i in 0..16 {
                let m = i as f64;
                let (a, to) = (HIT - 0.15 + m * 0.06, (10.0 + rnd(m) * 26.0, 30.0 + rnd(m + 5.0) * 14.0));
                let u = (t - a) / 0.22;
                if u > 0.0 && u < 1.0 {
                    let (px, y) = (mix(to.0 + 44.0, to.0, u), mix(-24.0, to.1, u));
                    f.line_by(px + 12.0, y - 13.0, px, y, [LILAC, 0xFFD94A, 0x7FD4FF][i % 3], 2.0);
                    f.disc(px, y, 2.4, PURE);
                }
                f.burst(t, a + 0.22, to, 10, 50.0, &[PURE, 0xFFD94A, LILAC], 0.4, 20.0, m * 9.0);
            }
            circle(x, 22.0, 48.0, (20.0, 6.0), LILAC, n.c * 3.0);
        }
        if t > 8.15 && t < 9.3 {
            f.words("9999", 24.0, 14.0 - 3.0 * (t * 8.0).sin().abs(), 2.0, 0xFFD94A, Some(0x10142E), flat);
        }
        if t < 7.7 {
            menu(f, n);
        }
        if t > 10.1 {
            f.words("VICTORY", 40.0, 3.0, 2.0, 0xFFF1B8, Some(INK), drop_in(t, 10.1, 4.0));
            if t > 10.75 {
                f.words(n.new(), 40.0, 17.0, 2.0, PURE, Some(INK), flat);
            }
        }
        if t > 9.9 {
            for i in 0..18 {
                let u = ((t - 9.9) * 0.5 + rnd(i as f64)) % 1.0;
                f.rect(rnd(i as f64 + 3.0) * 80.0, u * 80.0, 1.0, 2.0, POWER[i % 4]);
            }
        }
    }
    /// The blue menu, with the pointer at whose turn it is next.
    fn menu(f: &mut Px, n: &Now) {
        let t = n.t;
        let row = Q.iter().position(|q| t < *q).unwrap_or(3);
        let (was, start) = if row > 0 { (row - 1, Q[row - 1] + 0.55) } else { (0, 1.0) };
        let at = if ease((t - start - 0.1) / 0.1) > 0.0 { row } else { was }.min(2) as f64;
        let ready = t > 6.1;
        blue_box(f, 1.0, 57.0, 43.0, 22.0);
        for (i, w) in ["ATTACK", "MAGIC", if ready { "SPECIAL" } else { "POTION" }].iter().enumerate() {
            let c = if i < 2 || !ready { WHITE } else if (n.c * 14.0).sin() > 0.0 { 0xFFD94A } else { 0xFF9ED0 };
            f.words(w, 13.0 + w.len() as f64 * 2.0, 60.0 + i as f64 * 6.0, 1.0, c, None, flat);
        }
        f.rect(3.0, 61.0 + at * 6.0, 4.0, 2.0, PURE);
        f.rect(7.0, 60.4 + at * 6.0, 1.0, 3.0, PURE);
        f.dot(8.0, 61.0 + at * 6.0, PURE);
    }
}

// ---------------------------------------------------------------------- the great summons ---

mod summons {
    use super::*;
    const FULL: f64 = 7.2;
    const CALL: f64 = 7.8;
    const FLY: f64 = 8.35;
    const END: f64 = 12.3;
    const Q: [f64; 4] = [2.6, 4.1, 5.6, FULL];
    /// One for each number from two to eight: they shake at other times.
    pub static FILMS: [Film; 7] = [film::<2>(), film::<3>(), film::<4>(), film::<5>(), film::<6>(), film::<7>(), film::<8>()];
    const fn film<const N: usize>() -> Film {
        Film { end: END, shake: shake::<N>, eyes, paint, over: None }
    }
    pub const SCENE: Scene = Scene {
        name: "The Crystals", cells: row, few: 2, many: 8, best: 4, len: 13.0, win: 11.35,
        // (at `rest` the last one is saying its spell, whatever their number: the crystal before that is up)
        gates, rest: 7.05, bar: (0.2, 7.45),
        label: "SUMMON", lab: LILAC, col: |_, _| 0xA070E8, num: WHITE,
        script: |t, n| quarters(t as f64, &wakes(n)) as f32,
        view: |t, n| if n == 2 { to_and_fro(t as f64, &Q) as f32 } else { along(t, n, 1.0, 6.00) },
        draw: |p, a| show(p, a, a.who.len(), &FILMS[a.who.len() - 2]), sound,
    };
    /// When each crystal wakes: one for everyone, or two each when there are only two of them.
    fn wakes(n: usize) -> Vec<f64> {
        turns(&Q, if n == 2 { 4 } else { n })
    }
    /// Where crystal `i` hangs, in squares: beside whoever wakes it, away from its staff. A second one is on the other side.
    fn hangs(i: usize, n: usize) -> f64 {
        (i % n * 80) as f64 + if (i % 2 != 0) != (n == 2 && i > 1) { 16.0 } else { 64.0 }
    }
    /// Everyone's looking at the one whose turn it is, and it hasn't lifted its staff yet. From five on there's no time between
    /// the turns for that: then it waits as soon as the crystal before is up, and the next one is saying its spell.
    fn gates(n: usize) -> Vec<(u8, f32)> {
        let q = wakes(n);
        let mut l = super::super::kit::gates(&q, 0.65);
        for (g, a) in l.iter_mut().skip(1).zip(&q) {
            g.1 = g.1.max((a + 0.5) as f32);
        }
        l
    }
    fn shake<const N: usize>(t: f64) -> f64 {
        wakes(N).iter().map(|a| jolt(t, *a, 0.9, 8.0)).sum::<f64>() + if t > CALL && t < 10.0 { 1.1 } else { 0.0 }
    }
    fn sound(b: &mut Beat, n: usize) {
        let mut s = vec![];
        // (more of them, closer together: each a little quieter)
        let loud = if n > 4 { 0.85 } else { 1.0 };
        for k in 0..9 {
            let (a, f) = (600.0 + k as f64 * 800.0, [220.0, 175.0, 196.0, 165.0][k % 4]);
            s.extend([(a, f, f, 780.0, 0.09, Sine), (a, f * 1.5, f * 1.5, 780.0, 0.06, Sine)]);
        }
        let calls = [(700.0, 90.0, Hiss), (2600.0, 1300.0, Sine), (2400.0, 200.0, Hiss), (500.0, 1500.0, Hiss), (240.0, 60.0, Hiss), (950.0, 470.0, Sine), (600.0, 1500.0, Sine), (1250.0, 1900.0, Sine)];
        for (i, (a, (from, to, what))) in wakes(n).iter().zip(calls).enumerate() {
            s.push((a * 1000.0, from, to, 420.0, 0.24 * loud, what));
            // (each a tone higher than the last)
            s.extend(tune(*a, &[440.0, 554.0, 659.0, 880.0].map(|f| f * (i as f64 / 6.0).exp2()), 0.11 * loud, 70.0, Sine));
        }
        let (c, fly) = (CALL * 1000.0, FLY * 1000.0);
        s.extend([(c, 60.0, 120.0, 700.0, 0.36, Sine), (c, 200.0, 2400.0, 600.0, 0.16, Hiss), (fly, 1200.0, 2300.0, 260.0, 0.18, Sine), (fly + 280.0, 2300.0, 1500.0, 420.0, 0.18, Sine)]);
        s.extend((0..5).map(|i| (fly + i as f64 * 330.0, 700.0, 180.0, 260.0, 0.24, Hiss)));
        s.push((10150.0, 1200.0, 2300.0, 200.0, 0.08, Sine));
        s.extend(tune(10.4, &WON, 0.13, 95.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let (on, q) = (on(t, END), wakes(n.many));
        // (what they do one after another at the end takes no longer with eight than with four)
        let quick = (3.0 / (n.many as f64 - 1.0)).min(1.0);
        (0..n.many).map(|i| {
            let (mut e, c) = (EYES, i as f64);
            e.size = small(t, END, 0.5);
            e.y = on * 44.0 + idle(n, i);
            let mut shut: f64 = 0.0;
            for a in q.iter().skip(i).step_by(n.many) {
                e.y -= on * 6.0 * hill(t, *a, a + 0.4);
                shut = shut.max(keys(t, &[(a - 0.6, 0.0), (a - 0.4, 1.0), (*a, 1.0), (a + 0.12, 0.0)]));
            }
            // (it has to wait in the middle of its spell: it has a look)
            shut *= 1.0 - ease((n.at.held - 0.4) as f64 / 0.4);
            e.open *= 1.0 - 0.88 * shut;
            if t > 7.35 && t < CALL {
                e.open *= 0.12;
            }
            if t > FLY - 0.2 && t < 10.4 {
                // they watch it go over
                let far = ((mix(-50.0, n.w + 60.0, (t - FLY) / 1.75) - (c * 80.0 + 40.0)) * 0.12).clamp(-14.0, 14.0);
                let q = keys(t, &[(FLY - 0.2, 0.0), (FLY, 1.0), (10.1, 1.0), (10.4, 0.0)]);
                e.x += on * far * q;
                e.y -= on * 9.0 * q;
                e.size *= 1.0 + 0.08 * q;
            } else if t > 1.0 && t < 7.0 && shut < 0.05 {
                // whose turn is it?
                if let Some(w) = q.iter().position(|q| t < q + 0.15).filter(|w| w % n.many != i) {
                    let since = if w > 0 { q[w - 1] + 0.25 } else { 1.0 };
                    e.x += on * 7.0 * ((w % n.many) as f64 - c).signum() * ease((t - since) / 0.25);
                }
            }
            e.blink(t, 1.4 + c * 0.2 * quick);
            e.joyful(t, 11.35 + c * 0.06 * quick, END - 0.3, 7.0);
            e
        }).collect()
    }
    /// The great bird, flying to the right. `s`: its size.
    fn bird(f: &mut Px, x: f64, y: f64, t: f64, s: f64) {
        let flap = (t * 7.0).sin();
        for q in [-1.0, 1.0] {
            for i in 0..30 {
                let u = i as f64 / 30.0;
                let long = (26.0 - 14.0 * u * u) * s * if q < 0.0 { 1.0 } else { 0.75 };
                let wy = y + q * (4.0 + u * long * 0.9) * s * (0.55 - 0.45 * flap * q) - 2.0 * u;
                f.rect(x - 4.0 * s - u * 10.0 * s - long * 0.35, wy, long * 0.7, 2.2, if i < 9 { 0xFFF6D0 } else if i < 18 { 0xFFD94A } else if i < 25 { 0xFF9A3C } else { 0xE8503C });
            }
        }
        for i in 0..34 {
            let m = i as f64;
            let u = m / 34.0;
            let (tx, ty) = (x - 14.0 * s - m * 1.5, y + 5.0 * (u * 7.0 - t * 9.0).sin() * u);
            f.rect(tx, ty - 3.0 * (1.0 - u), 2.0, 6.0 * (1.0 - u) + 1.0, if u < 0.35 { 0xFFF1B8 } else if u < 0.7 { 0xFFB03C } else { 0xE8503C });
            if i % 5 == 0 {
                f.disc(tx, ty + 6.0 * m.sin(), 1.5, 0x7FD4FF);
            }
        }
        f.oval(x - 4.0 * s, y, 10.0 * s, 5.0 * s, 0xFFE9A0);
        f.disc(x + 8.0 * s, y - 5.0 * s, 4.5 * s, 0xFFF6D0);
        f.line_by(x + 11.0 * s, y - 5.0 * s, x + 17.0 * s, y - 3.0 * s, 0xFF9A3C, 2.0);
        f.rect(x + 9.0 * s, y - 6.0 * s, 2.0, 2.0, 0x3A1A2A);
        for (i, c) in POWER.iter().take(3).enumerate() {
            let i = i as f64;
            f.line(x + 5.0 * s, y - 8.0 * s, x - 2.0 * s - i * 3.0, y - 15.0 * s + i * 2.0, *c);
        }
    }
    fn land(x: &mut Px, n: &Now, dawn: f64, wakes: &[f64]) {
        let (w, many) = (n.w, n.many as f64);
        let flash = if wakes.iter().any(|a| n.t > *a && n.t < a + 0.09) { 0.25 } else { 0.0 };
        let sky = [(0x141030, 0x4F86C8), (0x1D1740, 0x6EA2DA), (0x2A1F54, 0x94BEE6), (0x3A2A6A, 0xBCD8EE), (0x4E387E, 0xE4E4E0), (0x64468C, 0xFFE2B0)];
        x.bands(w, 0.0, 58.0, &sky.map(|(a, b)| blend(light(a, flash), b, dawn)));
        if dawn < 0.6 {
            for i in 0..r(3.5 * many) as i32 {
                let (px, y) = ((i as f64 * 37.0 + n.c * 7.0) % (w + 90.0) - 60.0, (i % 4) as f64 * 5.0);
                x.rect(px, 2.0 + y, 46.0, 4.0, blend(0x231B48, 0x9AB8DC, dawn));
                x.rect(px + 8.0, y, 26.0, 2.0, blend(0x2E2458, 0xB4CCE8, dawn));
            }
        }
        let hills = blend(0x1E1838, 0x6E86B8, dawn);
        for px in 0..w as i32 {
            let px = px as f64;
            let h = 9.0 * (px / 27.0 + 1.0).sin().abs() + 7.0 * (px / 11.0).sin().abs() + 6.0;
            x.rect(px, 58.0 - h, 1.0, h, hills);
        }
        x.rect(0.0, 57.0, w, 23.0, blend(0x2A2450, 0x6A9A78, dawn));
        let grass = blend(0x372F64, 0x86B890, dawn);
        for i in 0..15 * n.many {
            x.rect(rnd(i as f64) * w, 59.0 + rnd(i as f64 + 30.0) * 19.0, 5.0, 1.0, grass);
        }
    }
    /// What crystal `i` does once it's awake.
    fn power(x: &mut Px, i: usize, px: f64, y: f64, c: f64) {
        match i {
            0 => {
                for i in 0..7 {
                    let u = (c * 1.5 + i as f64 / 7.0) % 1.0;
                    x.rect(px + (i as f64 * 3.0 + c * 5.0).sin() * 5.0, y + 4.0 - u * 18.0, 2.0, 2.0, if u < 0.5 { 0xFFD94A } else { 0xFF7A4A });
                }
            }
            1 => {
                for i in 0..6 {
                    let (s, z) = (c + i as f64 * TAU / 6.0).sin_cos();
                    x.spark(px + z * 12.0, y + s * 7.0, 1.0, 0xE6F8FF);
                }
            }
            2 if (c * 13.0).sin() > 0.2 => {
                let mut at = (px, y);
                for i in 0..4 {
                    let to = (at.0 + (rnd((c * 10.0).floor() + i as f64) - 0.5) * 12.0, at.1 + 5.0);
                    x.line(at.0, at.1, to.0, to.1, PURE);
                    at = to;
                }
            }
            3 => {
                for i in 0..8 {
                    let a = c * 3.0 + i as f64 * TAU / 8.0;
                    let ((s, z), (s2, z2)) = (a.sin_cos(), (a + 0.5).sin_cos());
                    x.line(px + z * 13.0, y + s * 5.0, px + z2 * 13.0, y + s2 * 5.0, 0xD6FFE0);
                }
            }
            4 => {
                for i in 0..6 {
                    let ((s, z), big) = ((c * 1.6 + i as f64 * TAU / 6.0).sin_cos(), 2.0 + (i % 2) as f64);
                    x.rect(px + z * 12.0 - 1.0, y + s * 8.0 - 1.0, big + 1.0, big, 0x8A5A34);
                    x.rect(px + z * 12.0 - 1.0, y + s * 8.0 - 1.0, big, 1.0, 0xF1D0A0);
                }
            }
            5 => {
                // a new moon, and stars that come and go
                for j in -5..=5 {
                    let j = j as f64;
                    let (w, cut) = ((25.0 - j * j).sqrt(), (16.0 - j * j).max(0.0).sqrt());
                    x.rect(px - 13.0 - w, y + j - 6.0, (w - cut * 0.4 + 1.0).max(1.0), 1.0, 0xF4ECFF);
                }
                for (i, (a, b)) in [(10.0, -10.0), (13.0, 3.0), (-4.0, 11.0), (6.0, 12.0)].into_iter().enumerate() {
                    if (c * 3.0 + i as f64 * 1.7).sin() > 0.0 {
                        x.spark(px + a, y + b, 1.0, PURE);
                    }
                }
            }
            6 => {
                for i in 0..9 {
                    let u = (c * 1.3 + rnd(i as f64 + 3.0)) % 1.0;
                    x.rect(px - 12.0 + i as f64 * 3.0, y - 10.0 + u * 26.0, 1.0, 3.0, if i % 2 != 0 { 0xBCD4FF } else { PURE });
                }
            }
            7 => {
                for i in 0..8 {
                    let u = (c * 0.6 + i as f64 / 8.0) % 1.0;
                    x.rect(px + (i as f64 * 2.4 + c).cos() * (6.0 + 9.0 * u), y - 8.0 + u * 24.0, 2.0, 1.0 + (i % 2) as f64, if i % 3 != 0 { 0xFFC4E2 } else { PURE });
                }
            }
            _ => {}
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, many, q) = (n.t, n.many, wakes(n.many));
        let (half, quick) = (n.w / 2.0, (3.0 / (many as f64 - 1.0)).min(1.0));
        land(x, n, ease((t - 9.6) / 1.2), &q);
        // one circle on the ground, right across; each part of it lights up with the crystal over it
        if t > 1.2 {
            let wide = n.w / q.len() as f64;
            for part in 0..q.len() {
                let i = if many == 2 { [2, 0, 1, 3][part] } else { part };
                x.with(|x| {
                    x.only(part as f64 * wide, 0.0, wide, 80.0);
                    circle(x, half, 70.0, ((half - 8.0) * ease((t - 1.2) / 0.6), 9.0), if t > q[i] { POWER[i] } else { 0x4A4080 }, n.c);
                });
            }
        }
        for (i, q) in q.iter().enumerate() {
            let (own, awake, c) = (POWER[i], t > *q, i as f64);
            let px = hangs(i, many);
            let y = 26.0 - 8.0 * ease((t - q) / 0.4) + 1.5 * (n.c * 2.0 + c).sin();
            if t < 9.8 + c * 0.05 * quick {
                if awake {
                    x.glow(px, y, r(15.0 + 3.0 * (n.c * 6.0 + c).sin()) as i32, own, 0.7);
                    gem(x, px, y, 9.0, own, n.c);
                    power(x, i, px, y, n.c);
                } else {
                    gem(x, px, y, 7.0, 0x54508A, 0.0);
                }
            }
            if awake {
                f.burst(t, *q, (px, y), 24, 50.0, &[own, PURE], 0.5, 0.0, c * 31.0);
            }
            if t > 7.35 && t < FLY + 0.2 {
                let k = ease((t - 7.35) / 0.4);
                x.line_by(px, y, mix(px, half, k), mix(y, 14.0, k), own, 2.0);
            }
        }
        for (i, (cx, cy)) in mid.iter().enumerate() {
            f.stamp(&robe(dark(HATS[i], 0.3), 1.0), *cx, cy + 11.0);
            face(x, *cx, *cy, 29.0);
            hat(f, *cx, *cy, HATS[i], 0.92);
            let lift = q.iter().skip(i).step_by(many).any(|q| t > q - 0.6 && t < q + 0.4) || (t > 7.35 && t < 10.0);
            // (with two crystals each, its staff is the next one's colour once the first is up)
            let stone = if many == 2 && t > q[i] + 0.8 { i + 2 } else { i };
            staff(f, cx + if i % 2 != 0 { 21.0 } else { -21.0 }, cy + if lift { 13.0 } else { 20.0 }, POWER[stone]);
        }
        if t > CALL - 0.1 && t < 9.2 {
            let big = 22.0 * if t < FLY { ease((t - CALL + 0.1) / 0.4) } else { 1.0 - ease((t - FLY) / 0.7) };
            x.glow(half, 14.0, r(big * 1.5) as i32, 0xFFE9A0, 0.9);
            x.disc(half, 14.0, big * 0.7, PURE);
        }
        if t > FLY && t < 10.3 {
            let u = (t - FLY) / 1.75;
            let px = mix(-50.0, n.w + 60.0, u);
            bird(f, px, 24.0 + 7.0 * (u * 6.0).sin(), t, if many > 4 { 1.5 } else { 1.25 });
            for i in 0..r(7.5 * many as f64) as i32 {
                let q = rnd(i as f64);
                let at = px - 20.0 - q * 90.0;
                if at > 0.0 {
                    f.dot(at, 20.0 + rnd(i as f64 + 4.0) * 24.0 + q * 14.0, if i % 2 != 0 { 0xFFD94A } else { 0xFF9A3C });
                }
            }
            if u < 0.1 {
                f.rect_a(0.0, 0.0, n.w, 80.0, PURE, 0.8 * (1.0 - u * 10.0));
            }
        }
        if t > 9.8 {
            for i in 0..r(12.5 * many as f64) as usize {
                let u = ((t - 9.8) * 0.32 + rnd(i as f64)) % 1.0;
                f.rect(rnd(i as f64 + 3.0) * n.w + 5.0 * (n.c * 2.0 + i as f64).sin(), u * 80.0, 1.0, 2.0, POWER[i % q.len()]);
            }
        }
        if t > 11.3 {
            f.words("THE SKY ANSWERED", half, 4.0, 2.0, 0xFFF6D0, Some(0x2A2450), drop_in(t, 11.3, 5.0));
            if t > 11.7 {
                f.words(n.new(), half, 18.0, 2.0, PURE, Some(0x2A2450), flat);
            }
        }
    }
}
pub const SOLO: Scene = turn::SCENE;
pub const GROUP: Scene = summons::SCENE;

#[cfg(test)]
#[test]
fn theme_crystals() {
    super::tests::same_as_film("crystals", &turn::FILM, &summons::FILMS[2]);
    super::tests::sounds_like_film("crystals", [&SOLO, &GROUP]);
}
