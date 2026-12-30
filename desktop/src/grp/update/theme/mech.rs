//! Space Mech. Suit Up And Launch: a piece of armour locks on at every quarter, then the hangar opens. The Squadron: they
//! suit up one after another, the walls open on one big sky, and they fly as a team.

use super::kit::*;
use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::{EYES, Film, Now, Pair, put, show};

const SKY: C = 0x7FD9FF;
const BAR: C = 0x4FA8F0;
const INK: C = 0x0A1024;
const SPACE: C = 0x050816;
const GO_AHEAD: C = 0x57F09A;
const SPARKS: [C; 3] = [PURE, 0xFFE08A, SKY];

/// The machine round a face: round helm, one centre blade, a wide visor. How far in each part is, from 0 (away) to 1 (locked):
/// jaw, cheeks, crown, visor. `t`: for the light that goes across the visor.
fn mech(x: &mut Px, f: &mut Px, (cx, cy): (f64, f64), q: [f64; 4], trim: C, t: f64) {
    const A: C = 0xD9DEEA;
    const HI: C = 0xF7F9FD;
    const D: C = 0x8E95AB;
    const K1: C = 0x4A5068;
    let shade = dark(trim, 0.35);
    let at = |k: f64, dx: f64, dy: f64| (r(cx + dx * (1.0 - k)), r(cy + dy * (1.0 - k)));
    if q[3] > 0.0 {
        let (px, y) = at(q[3], 0.0, -70.0);
        x.rect(px - 23.0, y - 12.0, 46.0, 25.0, 0x0A0F1E);
        x.rect(px - 21.0, y - 10.0, 42.0, 21.0, 0x101A33);
        for i in 0..3 {
            x.rect(px - 21.0, y - 8.0 + i as f64 * 7.0, 42.0, 1.0, 0x182648);
        }
    }
    if q[0] > 0.0 {
        let (px, y) = at(q[0], 0.0, 60.0);
        for j in 0..12 {
            let n = j as f64;
            let w = 34.0 - n * 1.7;
            f.rect(px - w / 2.0, y + 12.0 + n, w, 1.0, if j < 2 { HI } else { A });
            f.rect(px + w / 2.0 - 4.0, y + 12.0 + n, 4.0, 1.0, D);
        }
        for i in 0..3 {
            f.rect(px - 7.0, y + 15.0 + i as f64 * 2.6, 14.0, 1.0, K1);
        }
        f.rect(px - 3.0, y + 22.0, 6.0, 2.0, trim);
    }
    if q[1] > 0.0 {
        for s in [-1.0, 1.0] {
            let (px, y) = at(q[1], s * 60.0, 0.0);
            // (from `a` out, `w` wide, on this side)
            let out = |a: f64, w: f64| if s < 0.0 { px - a - w } else { px + a };
            for j in 0..27 {
                let n = j as f64;
                let w = if j < 4 { 5.0 + n } else if j > 20 { 29.0 - n } else { 9.0 };
                f.rect(out(22.0, w), y - 13.0 + n, w, 1.0, if s < 0.0 { A } else { D });
                f.rect(out(20.0 + w, 2.0), y - 13.0 + n, 2.0, 1.0, if s < 0.0 { HI } else { K1 });
            }
            f.rect(out(20.0, 3.0), y + 8.0, 3.0, 7.0, A);
            f.rect(out(24.0, 5.0), y - 7.0, 5.0, 12.0, trim);
            for i in 0..4 {
                f.rect(out(24.0, 5.0), y - 6.0 + i as f64 * 3.0, 5.0, 1.0, shade);
            }
        }
    }
    if q[2] > 0.0 {
        let (px, y) = at(q[2], 0.0, -60.0);
        for j in 0..13 {
            let n = j as f64;
            let w = 2.0 * r(25.0 * (1.0 - ((12.5 - n) / 14.5).powi(2)).sqrt());
            f.rect(px - w / 2.0, y - 25.0 + n, w, 1.0, A);
            f.rect(px - w / 2.0 + 2.0, y - 25.0 + n, (w * 0.3).min(6.0), 1.0, HI);
            f.rect(px + w / 2.0 - 7.0, y - 25.0 + n, 7.0, 1.0, D);
        }
        f.rect(px - 25.0, y - 13.0, 50.0, 2.0, K1);
        for j in 0..17 {
            let (n, w) = (j as f64, if j < 9 { 2.0 } else { 4.0 });
            f.rect(px - w / 2.0, y - 34.0 + n, w, 1.0, if j < 3 { PURE } else { trim });
            f.dot(px + w / 2.0 - 1.0, y - 34.0 + n, shade);
        }
        f.rect(px - 15.0, y - 17.0, 4.0, 2.0, trim);
        f.rect(px + 11.0, y - 17.0, 4.0, 2.0, shade);
    }
    if q[3] >= 1.0 {
        let u = (t * 0.5) % 1.6;
        for j in 0..21 {
            let px = cx - 24.0 + u * 52.0 - j as f64 * 0.5;
            if (px - cx).abs() < 21.0 {
                f.rect_a(px, cy - 10.0 + j as f64, 1.0, 1.0, 0xB4EBFF, 0.35);
            }
        }
        f.rect(cx - 23.0, cy - 12.0, 46.0, 1.0, SKY);
        f.rect(cx - 23.0, cy + 12.0, 46.0, 1.0, 0x3D7FA8);
    }
}
/// The hangar, over `many` windows. `c`: for its lights.
fn hangar(x: &mut Px, many: i32, c: f64) {
    let w = many as f64 * 80.0;
    let p = pic(&format!("mech hangar {many}"), many * 80, 80, (0.0, 0.0), |x| {
        x.rect(0.0, 0.0, w, 80.0, 0x171C2C);
        for i in 0..many * 5 {
            let px = i as f64 * 16.0;
            x.rect(px, 0.0, 15.0, 60.0, 0x1E2539);
            x.rect(px, 0.0, 15.0, 1.0, 0x2A3350);
            for j in 0..4 {
                x.rect(px, 10.0 + j as f64 * 16.0, 15.0, 1.0, 0x151A29);
            }
        }
        for i in 0..many {
            let left = i as f64 * 80.0;
            for s in [4.0, 72.0] {
                x.rect(left + s, 0.0, 5.0, 64.0, 0x39425F);
                x.rect(left + s, 0.0, 1.0, 64.0, 0x56618A);
                for j in 0..8 {
                    x.rect(left + s, j as f64 * 8.0 + 3.0, 5.0, 3.0, 0x2A3148);
                }
            }
            x.rect(left + 14.0, 4.0, 52.0, 2.0, 0x39425F);
        }
        x.rect(0.0, 64.0, w, 16.0, 0x232B42);
        for i in 0..many * 8 {
            for k in 0..4 {
                x.rect(i as f64 * 10.0 + k as f64, 64.0 + k as f64, 5.0, 1.0, 0xE8B23A);
            }
        }
        x.rect(0.0, 68.0, w, 1.0, 0x101420);
    });
    x.stamp(&p, 0.0, 0.0);
    let lit = (c * 3.0).floor();
    for i in 0..many {
        for k in 0..5 {
            let k = k as f64;
            x.rect(i as f64 * 80.0 + 18.0 + k * 11.0, 6.0, 5.0, 1.0, if (lit + k) % 5.0 == 0.0 { 0xFFF1B8 } else { 0x7F8CB8 });
        }
    }
}

// ------------------------------------------------------------------ suit up and launch ---

mod one {
    use super::*;
    const Q: [f64; 4] = [2.2, 3.7, 5.2, 6.6];
    /// the engines start, and it's out
    const GO: f64 = 7.85;
    const OUT: f64 = 8.75;
    const END: f64 = 11.4;
    /// what its eyes look like through the visor
    const VISOR: C = 0x94BEFF;
    pub const FILM: Film = Film { end: END, shake, eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "Space Mech", cells: row, few: 1, many: 1, best: 1, len: 12.2, win: 9.2,
        gates: |_| vec![(25, 1.5), (50, 3.0), (75, 4.5)], rest: 5.9, bar: (0.2, 7.0),
        label: "SUITING UP", lab: SKY, col: |_, _| BAR, num: WHITE,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn shake(t: f64) -> f64 {
        Q.iter().map(|a| jolt(t, *a, 1.6, 9.0)).sum::<f64>() + if t > GO - 0.1 && t < OUT { 1.6 * ease((t - GO + 0.1) / 0.4) } else { 0.0 }
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = vec![];
        for (i, a) in Q.iter().enumerate() {
            let (i, a) = (i as f64, a * 1000.0);
            s.extend([(a - 520.0, 160.0, 620.0 + i * 80.0, 480.0, 0.09, Hiss), (a, 140.0, 50.0, 240.0, 0.32, Sine), (a, 1900.0, 300.0, 110.0, 0.26, Hiss), (a + 120.0, 880.0 + i * 110.0, 880.0 + i * 110.0, 70.0, 0.13, Square)]);
        }
        s.push((6850.0, 300.0, 1200.0, 350.0, 0.14, Sine));
        s.extend([(7100.0, 660.0, 660.0, 90.0, 0.16, Square), (7350.0, 660.0, 660.0, 90.0, 0.16, Square), (7600.0, 990.0, 990.0, 220.0, 0.16, Square)]);
        s.extend([(GO * 1000.0, 200.0, 1800.0, 900.0, 0.3, Hiss), (GO * 1000.0, 70.0, 240.0, 900.0, 0.3, Sine), (OUT * 1000.0, 900.0, 80.0, 700.0, 0.2, Hiss)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.68);
        e.y = on * mix(15.0, 6.0, ease((t - OUT) / 0.5));
        // each part knocks it as it locks on
        for (a, hard) in Q.iter().zip([-7.0, 0.0, 7.0, 4.0]) {
            if t - a < 0.6 {
                e.y += jolt(t, *a, hard, 8.0);
            }
        }
        // and it looks where the next one comes from
        for (a, x, y) in [(Q[0], 0.0, 12.0), (Q[1], 14.0, 0.0), (Q[2], 0.0, -12.0)] {
            let k = on * keys(t, &[(a - 0.75, 0.0), (a - 0.45, 1.0), (a - 0.02, 1.0), (a + 0.2, 0.0)]);
            e.x += x * k;
            e.y += y * k;
        }
        e.blink(t, Q[1] - 0.02);
        e.blink(t, Q[3]);
        if t > Q[3] + 0.1 && t < END {
            e.col = (t >= Q[3] + 0.35 || (t * 18.0).floor() % 2.0 == 0.0).then_some((VISOR, 1.0));
        }
        if t > GO && t < OUT {
            e.open *= 0.62;
            e.h = 0.95;
        }
        e.joyful(t, 9.4, END - 0.4, 9.0);
        vec![e]
    }
    /// Stars that come past from the middle, this fast.
    fn stars(x: &mut Px, t: f64, fast: f64, many: i32) {
        for i in 0..many {
            let n = i as f64;
            let ((sin, cos), u) = ((rnd(n) * TAU).sin_cos(), (rnd(n + 40.0) + t * fast * (0.5 + 0.5 * rnd(n + 9.0))) % 1.0);
            let (far, long) = (u * u * 98.0 + 3.0, 1.0 + fast * u * 9.0);
            let mut k = 0.0;
            while k < long {
                x.rect(40.0 + cos * (far + k), 34.0 + sin * (far + k) * 0.9, if u > 0.75 { 2.0 } else { 1.0 }, 1.0, if u > 0.5 { PURE } else { 0x8FB4FF });
                k += 1.0;
            }
        }
    }
    fn inside(n: &Now, x: &mut Px, f: &mut Px) {
        let t = n.t;
        hangar(x, 1, n.c);
        if t > 6.8 {
            // the lights: one, two, go
            let (lit, c) = if t > 7.6 { (3, GO_AHEAD) } else { (if t > 7.35 { 2 } else { 1 }, GOLD) };
            for i in 0..3 {
                f.rect(30.0 + i as f64 * 8.0, 2.0, 5.0, 4.0, 0x101420);
                f.rect(31.0 + i as f64 * 8.0, 3.0, 3.0, 2.0, if i < lit { c } else { 0x3A2F2F });
            }
        }
        let by = 30.0 * ease((t - 7.2) / 0.6);
        if by > 0.0 {
            for j in 0..60 {
                let w = (by - (j as f64 - 34.0).abs() * 0.25).max(0.0);
                x.rect(40.0 - w, j as f64, 2.0 * w, 1.0, 0x04060F);
            }
            x.with(|x| {
                x.only(47.0 - by, 0.0, 2.0 * by - 14.0, 60.0);
                stars(x, t, 0.12 + 2.0 * ease((t - GO) / (OUT - GO)), 40);
            });
        }
        for s in [-1.0, 1.0] {
            x.line_by(40.0 + s * 34.0, 79.0, 40.0 + s * 6.0, 58.0, if t > 7.6 { GO_AHEAD } else { 0x39425F }, 2.0);
        }
    }
    fn outside(t: f64, x: &mut Px) {
        x.rect(0.0, 0.0, 80.0, 80.0, SPACE);
        stars(x, t, keys(t, &[(OUT, 1.8), (OUT + 1.0, 0.25), (END, 0.12)]), 60);
        let k = ease((t - OUT) / 1.4);
        x.disc(68.0, mix(110.0, 72.0, k), 26.0, 0x2C5F9E);
        x.disc(66.0, mix(110.0, 71.0, k), 23.0, 0x3F86C8);
        for i in 0..5 {
            let i = i as f64;
            x.rect(50.0 + i * 5.0, mix(110.0, 58.0 + i * 4.0, k), 12.0 - i, 2.0, 0x8FD3F0);
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        const LIGHT: C = 0xEAF6FF;
        let (t, (cx, cy)) = (n.t, mid[0]);
        if t < OUT { inside(n, x, f) } else { outside(t, x) }
        mech(x, f, (cx, cy), Q.map(|a| cl((t - a + 0.55) / 0.55)), 0xF0813A, n.c);
        for (i, (a, l)) in Q.iter().zip([[(-15.0, 12.0), (15.0, 12.0)], [(-24.0, 0.0), (24.0, 0.0)], [(-20.0, -13.0), (20.0, -13.0)], [(-22.0, 12.0), (22.0, 12.0)]]).enumerate() {
            for (k, (dx, dy)) in l.into_iter().enumerate() {
                let at = (cx + dx, cy + dy);
                f.burst(t, *a, at, 16, 45.0, &SPARKS, 0.45, 40.0, (i * 20 + k) as f64);
                f.steam(t, a + 0.03, at, (if dx > 0.0 { 16.0 } else { -16.0 }, -2.0), 0.6, 8, STEAM, i as f64);
            }
        }
        // out into the light, which goes square by square
        if t > OUT - 0.25 && t < OUT {
            f.disc(40.0, 34.0, 60.0 * ((t - OUT + 0.25) / 0.25).powi(2), LIGHT);
        }
        let u = (t - OUT) / 0.35;
        if (0.0..1.0).contains(&u) {
            for j in 0..80 {
                for i in 0..80 {
                    if (bay(i, j) + 0.5) / 16.0 > u {
                        f.dot(i as f64, j as f64, LIGHT);
                    }
                }
            }
        }
        if t > 9.3 {
            f.words("ALL SYSTEMS GO", 40.0, 62.0, 1.0, SKY, Some(INK), drop_in(t, 9.3, 4.0));
            if t > 9.8 {
                f.words(n.new(), 40.0, 69.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}

// ------------------------------------------------------------------------ the squadron ---

mod squadron {
    use super::*;
    const Q: [f64; 4] = [2.3, 3.8, 5.3, 6.7];
    const GO: f64 = 7.55;
    const HIT: f64 = 8.95;
    const END: f64 = 11.9;
    const TRIM: [C; 8] = [0x2FB58E, 0xF0813A, 0xF0AE2C, 0x4F7BE8, 0xD9485F, 0x8A5BE0, 0xC7C23A, 0x2FA9C9];
    /// (it waits before the next one's first part is seen. With many the turns are too close for that: then its jaw is on
    /// already, and that's the only moment when none of it is in the air. It rests like that with any number)
    const JAW: f64 = 0.425;
    pub static FILMS: [Film; 7] = [film::<2>(), film::<3>(), film::<4>(), film::<5>(), film::<6>(), film::<7>(), film::<8>()];
    pub const SCENE: Scene = Scene {
        name: "Space Mech", cells: row, few: 2, many: 8, best: 4, len: 12.7, win: 9.7,
        gates: |n| gates(&times(n), if n > 4 { JAW } else { 0.8 }), rest: 6.275, bar: (0.2, 6.95),
        label: "SUITING UP", lab: SKY, col: |_, _| BAR, num: WHITE,
        script: |t, n| quarters(t as f64, &times(n)) as f32,
        view: |t, n| if n == 2 { to_and_fro(t as f64, &Q) as f32 } else { along(t, n, 1.0, 5.40) },
        draw: |p, a| show(p, a, a.who.len(), &FILMS[a.who.len() - 2]), sound,
    };
    const fn film<const N: usize>() -> Film {
        Film { end: END, shake: shake::<N>, eyes, paint, over: None }
    }
    /// Everyone's turn; two of them have two each.
    fn times(many: usize) -> Vec<f64> {
        if many == 2 { Q.to_vec() } else { turns(&Q, many) }
    }
    fn shake<const N: usize>(t: f64) -> f64 {
        times(N).iter().map(|a| jolt(t, *a, 1.2, 9.0)).sum::<f64>() + jolt(t, HIT, 2.6, 5.0) + if t > GO && t < GO + 0.6 { 1.0 } else { 0.0 }
    }
    /// When part `k` of Companion `i` locks on. With two, the jaw and cheeks come in the first turn, the crown and visor in the
    /// second.
    fn lock(q: &[f64], many: usize, i: usize, k: usize) -> f64 {
        if many == 2 { q[i + k / 2 * 2] - 0.2 + (k % 2) as f64 * 0.2 } else { q[i] - 0.42 + k as f64 * 0.14 }
    }
    /// How long after one another they shoot.
    fn after(many: usize) -> f64 {
        0.09 * (3.0 / (many as f64 - 1.0)).min(1.0)
    }
    /// Which side of the middle Companion `i` is (-1, 0 or 1), and whether it's one of those next to it.
    fn side(i: usize, many: usize) -> (f64, bool) {
        let off = i as f64 - (many as f64 - 1.0) / 2.0;
        (if off == 0.0 { 0.0 } else { off.signum() }, off.abs() <= 1.0)
    }
    /// One rock in the middle. With an odd number there are two, one each side of the middle one, who shoots at both.
    fn rocks(n: &Now) -> &'static [f64] {
        if n.many % 2 == 0 { &[0.0] } else { &[-43.0, 43.0] }
    }
    fn sound(b: &mut Beat, many: usize) {
        let (mut s, q) = (vec![], times(many));
        let (parts, soft): (&[f64], f64) = (if many == 2 { &[0.22, 0.42] } else { &[0.0, 0.14, 0.28, 0.42] }, if many > 4 { 0.85 } else { 1.0 });
        for (i, a) in q.iter().enumerate() {
            for (k, d) in parts.iter().enumerate() {
                let at = (a - 0.42 + d) * 1000.0;
                s.extend([(at, 150.0, 55.0, 170.0, 0.24 * soft, Sine), (at, 1700.0 + k as f64 * 250.0, 300.0, 80.0, 0.18 * soft, Hiss)]);
            }
            let high = 660.0 + i as f64 * 330.0 / (q.len() - 1) as f64;
            s.push((a * 1000.0 + 130.0, high, high, 90.0, 0.14 * soft, Square));
        }
        s.extend([(7000.0, 180.0, 420.0, 550.0, 0.18, Hiss), (7000.0, 60.0, 90.0, 550.0, 0.2, Sine), (GO * 1000.0, 200.0, 1500.0, 800.0, 0.28, Hiss), (GO * 1000.0, 80.0, 260.0, 700.0, 0.26, Sine)]);
        for i in 0..many {
            s.push(((8.45 + i as f64 * after(many)) * 1000.0, 1800.0, 500.0, 280.0, if many > 4 { 0.09 } else { 0.12 }, Square));
        }
        s.extend([(HIT * 1000.0, 900.0, 60.0, 1100.0, 0.34, Hiss), (HIT * 1000.0, 120.0, 35.0, 900.0, 0.38, Sine)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let t = n.t;
        let on = on(t, END);
        let fly = keys(t, &[(GO, 0.0), (GO + 0.7, 1.0), (END - 0.3, 1.0), (END + 0.2, 0.0)]);
        let q = times(n.many);
        (0..n.many).map(|i| {
            let (mut e, m, a) = (EYES, i as f64, q[i]);
            // (where each flies, across and up, and which way it leans in to shoot: the middle one of an odd number stays there)
            let (side, near) = side(i, n.many);
            let (x, lean) = if near { (side * 34.0, side * -8.0) } else { (side * 10.0, side * -14.0) };
            let y = match n.many % 2 {
                1 if side == 0.0 => 14.0,
                1 if near => -10.0,
                _ => [4.0, -14.0, 14.0, -4.0][i % 4],
            };
            e.size = small(t, END, 0.66);
            e.y = on * (16.0 + fly * (y * 0.5 + 5.0 * (n.c * 2.1 + m * 1.6).sin()) - 18.0 * hill(t, GO, GO + 0.8) + own(&q, i, n.many).map(|a| jolt(t, a, 8.0, 8.0)).sum::<f64>());
            let lean = lean * keys(t, &[(8.1, 0.0), (8.35, 1.0), (HIT + 0.1, 1.0), (HIT + 0.4, 0.0)]);
            e.x = on * fly * (x + 5.0 * (n.c * 1.5 + m).sin() + lean);
            e.roll = on * fly * 0.07 * (n.c * 1.5 + m + 0.7).sin();
            // the ones who wait watch whoever's turn it is
            if t > 0.9 && t < a - 0.5 && q.iter().position(|q| t < q + 0.15).is_some_and(|k| k < i) {
                e.x -= on * 13.0 * keys(t, &[(0.9, 0.0), (1.2, 1.0), (a - 0.9, 1.0), (a - 0.6, 0.0)]);
            }
            own(&q, i, n.many).for_each(|a| e.blink(t, a - 0.02));
            if t > 8.3 && t < HIT {
                e.open *= 0.7;
            }
            e.joyful(t, 9.75 + m * 0.07, END - 0.4, 10.0);
            e
        }).collect()
    }
    /// An angry rock, this big. `hot`: how much of it glows already.
    fn rock(x: &mut Px, cx: f64, cy: f64, size: i32, hot: f64) {
        let rad = size as f64;
        for j in -size..=size {
            for i in -size..=size {
                let (n, m) = (i as f64, j as f64);
                let a = m.atan2(n);
                if n.hypot(m) >= rad * (0.8 + 0.12 * (a * 3.0 + 1.0).sin() + 0.08 * (a * 7.0).sin()) {
                    continue;
                }
                let c = if hot > 0.0 && rnd(n * 3.0 + m * 17.0) < hot * 0.6 {
                    [0xFFE08A, 0xFF9A3C, PURE][(i + j).unsigned_abs() as usize % 3]
                } else if rnd((n / 3.0).floor() * 7.0 + (m / 3.0).floor() * 31.0) > 0.82 {
                    0x3A3052
                } else if n + m < -rad * 0.5 {
                    0x8D7FA8
                } else if n + m < rad * 0.5 {
                    0x6A5C86
                } else {
                    0x463B60
                };
                x.dot(cx + n, cy + m, c);
            }
        }
        x.rect(cx - rad * 0.45, cy - 2.0, 4.0, 4.0, 0xFF5A4A);
        x.rect(cx + rad * 0.2, cy - 2.0, 4.0, 4.0, 0xFF5A4A);
        x.line_by(cx - rad * 0.6, cy - 6.0, cx - rad * 0.2, cy - 4.0, 0x2A2140, 2.0);
        x.line_by(cx + rad * 0.6, cy - 6.0, cx + rad * 0.15, cy - 4.0, 0x2A2140, 2.0);
    }
    fn space(n: &Now, x: &mut Px) {
        x.rect(0.0, 0.0, n.w, 80.0, SPACE);
        // (they only see it once the walls are open, and from then on it goes by faster)
        let by = n.t * if n.t > GO { 14.0 } else { 3.0 } + (n.c - n.t) * 3.0;
        for i in 0..n.many * 30 {
            let m = i as f64;
            x.dot((rnd(m) * n.w - by * (0.4 + rnd(m + 5.0))).rem_euclid(n.w), rnd(m + 50.0) * 80.0, if i % 5 != 0 { 0x8FA4DC } else { PURE });
        }
        x.disc(52.0, 84.0, 38.0, 0x2C5F9E);
        x.disc(49.0, 83.0, 34.0, 0x3F86C8);
        for i in 0..6 {
            x.rect(24.0 + i as f64 * 9.0, 54.0 + (i * 3 % 9) as f64, 16.0, 2.0, 0x8FD3F0);
        }
        x.disc(n.w - 38.0, 16.0, 8.0, 0xC9B8E8);
        x.disc(n.w - 40.0, 15.0, 6.0, 0xE6DBFA);
    }
    /// Each window's walls slide out to its sides; `w` is how much of each half is left.
    fn walls(x: &mut Px, n: &Now, w: f64) {
        let mut h = Px::new(n.w as i32, 80);
        hangar(&mut h, n.many as i32, n.c);
        for (i, s) in ["1", "2", "3", "4", "5", "6", "7", "8"][..n.many].iter().enumerate() {
            h.words(s, i as f64 * 80.0 + 40.0, 12.0, 2.0, 0x56618A, None, flat);
        }
        if w >= 40.0 {
            return x.show(&h, 0.0, 0.0);
        }
        for i in 0..n.many {
            let (left, by) = (i as f64 * 80.0, 40.0 - w);
            x.with(|x| {
                x.only(left - by, 0.0, 40.0, 80.0);
                x.show(&h, -by, 0.0);
            });
            x.with(|x| {
                x.only(left + 40.0 + by, 0.0, w, 80.0);
                x.show(&h, by, 0.0);
            });
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, q, rocks, centre) = (n.t, times(n.many), rocks(n), n.w / 2.0);
        let two = rocks.len() > 1;
        space(n, x);
        if t > 7.2 && t < HIT {
            for by in rocks {
                rock(x, centre + by, mix(-30.0, 24.0, ease((t - 7.3) / 1.1)), if two { 15 } else { 19 }, (t - 8.5) / 0.45);
            }
        }
        let w = r(40.0 * (1.0 - ease((t - 6.95) / 0.55)));
        if w > 0.0 {
            walls(x, n, w);
        }
        for (i, ((cx, cy), trim)) in mid.iter().zip(TRIM).enumerate() {
            let (a, side) = (8.45 + i as f64 * after(n.many), side(i, n.many).0);
            if t <= a || t >= HIT {
                continue;
            }
            // (to the right from the left half, to the left from the right one, and both ways from the middle)
            for way in [-1.0, 1.0].into_iter().filter(|w| *w != side) {
                let u = cl((t - a) / 0.12);
                let (px, y) = (cx + way * 24.0, cy - 4.0);
                // (an outer one shoots at the nearer rock, which is on its own side; the middle one at the one it faces)
                let by = if !two { 0.0 } else if side == 0.0 { way * 43.0 } else { side * 43.0 };
                let to = (mix(px, centre + by - way * if two { 7.0 } else { 10.0 }, u), mix(y, 24.0, u));
                x.line_by(px, y, to.0, to.1, light(trim, 0.25), 4.0);
                x.line_by(px, y, to.0, to.1, PURE, 2.0);
            }
        }
        // (quicker than in the film: all of it is gone before the next one's wait, however close that is)
        let room = gap(&q) - JAW;
        let (sparks, puff) = (room.min(0.4), ((room - 0.05) / 1.15).min(0.4));
        for (i, (at, trim)) in mid.iter().zip(TRIM).enumerate() {
            let ((cx, cy), m) = (*at, i as f64);
            if t > GO {
                for s in [-1.0, 1.0] {
                    for k in 0..8 {
                        let k = k as f64;
                        x.rect(cx + s * 17.0 - 3.0 + k * 0.4, cy + 22.0 + k, (6.0 - k * 0.7).max(1.0), 1.0, if k < 3.0 { PURE } else if k < 5.0 { SKY } else { 0x3D7FE0 });
                    }
                }
            }
            x.with(|x| f.with(|f| {
                if t < GO {
                    x.only(m * 80.0, 0.0, 80.0, 80.0);
                    f.only(m * 80.0, 0.0, 80.0, 80.0);
                }
                mech(x, f, *at, std::array::from_fn(|k| cl((t - lock(&q, n.many, i, k) + 0.35) / 0.35)), trim, n.c + m * 0.3);
            }));
            for (k, (dx, dy)) in [(0.0, 14.0), (24.0, 0.0), (0.0, -20.0), (-22.0, 8.0)].into_iter().enumerate() {
                f.burst(t, lock(&q, n.many, i, k), (cx + dx, cy + dy), 9, 40.0, &SPARKS, sparks, 40.0, (i * 40 + k * 9) as f64);
            }
            for a in own(&q, i, n.many) {
                f.steam(t, a + 0.05, (cx - 24.0, cy + 8.0), (-12.0, -3.0), puff, 8, STEAM, m);
                f.steam(t, a + 0.05, (cx + 24.0, cy + 8.0), (12.0, -3.0), puff, 8, STEAM, m + 5.0);
            }
        }
        if t > HIT && t < HIT + 0.09 {
            f.rect(0.0, 0.0, n.w, 80.0, PURE);
        }
        let (u, wide) = ((t - HIT) / 0.9, 150.0 * (n.w / 320.0).max(1.0));
        if u > 0.0 && u < 1.0 {
            for by in rocks {
                for (q, c) in [(1.0, PURE), (0.72, GOLD)] {
                    f.ring_by(centre + by, 24.0, (wide * u * q, 70.0 * u * q), c, if u < 0.4 { 3.0 } else { 1.0 });
                }
            }
        }
        for (i, by) in rocks.iter().enumerate() {
            f.burst(t, HIT, (centre + by, 24.0), if two { 80 } else { 120 }, wide, &[0xFFE08A, 0xFF9A3C, 0x8D7FA8, 0x6A5C86, PURE], 1.3, 22.0, 3.0 + i as f64 * 200.0);
        }
        if t > 9.65 {
            // (higher with an odd number, off the crest of the one in the middle)
            f.words("MISSION COMPLETE", centre, if two { 1.0 } else { 3.0 }, 2.0, SKY, Some(INK), drop_in(t, 9.65, 5.0));
            if t > 10.2 {
                f.words(n.new(), centre, 68.0, 2.0, PURE, Some(INK), flat);
            }
        }
    }
}
pub const SOLO: Scene = one::SCENE;
pub const GROUP: Scene = squadron::SCENE;

#[cfg(test)]
#[test]
fn theme_mech() {
    super::tests::same_as_film("mech", &one::FILM, &squadron::FILMS[2]);
    super::tests::sounds_like_film("mech", [&SOLO, &GROUP]);
}
