//! Machine From Tomorrow. Arrival: somebody comes down the street in a ball of lightning, and the others are there to meet it.
//! Machine Vision: seen through a machine's red eyes, things from the desk are held up and named till there's a biscuit.

use super::super::pen::{C, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene};
use super::gear::face;
use super::kit::*;
use super::tale::{MID, Tale, World, cells, show};
use super::{EYES, Notes, Now, Pair, own, put, tune};
use std::rc::Rc;

/// A flat shape of these corners.
fn shape(x: &mut Px, l: &[(f64, f64)], c: C) {
    x.plate(0.0, 0.0, l, &[c; 5]);
}
/// A leather jacket with lapels and a zip.
fn jacket(c: C) -> Rc<Pic> {
    pic(&format!("machine jacket {c}"), 68, 44, (34.0, 2.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-9.0, 0.0), (9.0, 0.0), (22.0, 6.0), (27.0, 36.0), (-27.0, 36.0), (-22.0, 6.0)], &t);
        shape(x, &[(-6.0, 0.0), (6.0, 0.0), (0.0, 16.0)], 0xC9CCD8);
        x.plates(0.0, 0.0, &[(-9.0, -1.0), (-4.0, 0.0), (-1.0, 16.0), (-9.0, 11.0), (-13.0, 6.0)], &t);
        x.rect(0.0, 16.0, 1.0, 22.0, 0xAEB6CC);
        for j in (17..38).step_by(2) {
            x.dot(1.0, j as f64, 0x6B7288);
        }
        for q in [-1.0, 1.0] {
            x.rect(q * 20.0 - 3.0, 7.0, 6.0, 2.0, t[4]);
            for j in 0..3 {
                let j = j as f64 * 2.0;
                x.rect(q * (14.0 + j) - 1.0, 20.0 + j, 4.0, 1.0, 0xAEB6CC);
            }
        }
    })
}
fn cat(x: &mut Px, px: f64, y: f64, c: C, eye: C, awake: bool) {
    x.oval(px, y, 6.0, 5.0, c);
    for q in [-1.0, 1.0] {
        shape(x, &[(px + q * 6.0, y), (px + q * 5.0, y - 9.0), (px + q, y - 4.0)], c);
        if awake {
            x.rect(px + q * 3.0 - 1.0, y - 1.0, 2.0, 2.0, eye);
        } else {
            x.rect(px + q * 3.0 - 1.0, y, 2.0, 1.0, eye);
        }
    }
}
/// A kept picture with its nought here, turned by `a` and this many times as wide and as high.
fn tilt(f: &mut Px, x: f64, y: f64, a: f64, (sx, sy): (f64, f64), p: &Pic) {
    f.with(|f| {
        f.shift(r(x), r(y));
        if a != 0.0 {
            f.turn(a);
        }
        f.scale(sx, sy);
        f.show(&p.px, -p.at.0, -p.at.1);
    });
}
/// Light that's drawn once for each size, as it's needed all the time.
fn shine(x: &mut Px, px: f64, y: f64, rad: f64, c: C) {
    let rad = (r(rad / 3.0) * 3.0).max(4.0);
    let side = 2 * rad as i32 + 1;
    let p = pic(&format!("machine glow {c} {rad}"), side, side, (0.0, 0.0), |x| x.glow(rad, rad, rad as i32, c, 0.8));
    x.stamp(&p, r(px) - rad, r(y) - rad);
}
/// Words that are typed: `k` letters of them are there.
fn typed(f: &mut Px, s: &str, (x, y): (f64, f64), p: f64, c: C, edge: C, k: f64) {
    let n = s.len().min(k.max(0.0) as usize);
    if let Some(l) = s.get(..n).filter(|l| !l.is_empty()) {
        f.words(l, x - (s.len() - n) as f64 * 2.0 * p, y, p, c, Some(edge), flat);
    }
}
/// Draw in Companion `i`'s own window only (in the chat box there's just the one picture).
fn inside(w: &World, i: usize, x: &mut Px, f: &mut Px, draw: impl FnOnce(&mut Px, &mut Px)) {
    let (a, b) = w.cells[i];
    x.with(|x| f.with(|f| {
        if !w.chat {
            x.only(a, b, 80.0, 80.0);
            f.only(a, b, 80.0, 80.0);
        }
        draw(x, f);
    }));
}
/// How big words across the chat box are: the picture gets wider with more of them.
fn letters(w: &World) -> f64 {
    if w.w < 200.0 { 2.0 } else { r(w.w / 80.0) }
}

// ------------------------------------------------------------------------------- arrival ---

mod arrival {
    use super::*;
    /// The lightning strikes at the first few of these, and the ball grows each time.
    const Q: [f64; 5] = [1.9, 2.9, 3.9, 4.9, 5.7];
    /// a bolt to everyone at once; the ball goes up, comes down and lands; it stands up; its glasses are thrown, and are on
    const ALL: f64 = 5.45;
    const OFF: f64 = 6.5;
    const FALL: f64 = 6.7;
    const HIT: f64 = 7.3;
    const UP: f64 = 8.05;
    const THROW: f64 = 8.75;
    const WORN: f64 = 9.35;
    const CHEER: f64 = 9.9;
    const END: f64 = 11.3;
    const LEAD: f64 = 0.12;
    const REST: f64 = 5.36;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits just before each strike, with everything held up ready, and then before the bolt to everyone)
    pub const SCENE: Scene = Scene {
        name: "Arrival", cells, few: 1, many: 8, best: 4, len: 11.9, win: CHEER as f32,
        gates: |n| gates(&turns_and_all(n), LEAD), rest: REST as f32, bar: (0.2, 6.2),
        label: "CHARGE", lab: BLUE, col: |_, _| 0x57A0FF, num: WHITE,
        script: |t, n| quarters(t as f64, &turns_and_all(n)) as f32, view: |_, n| cells(n)[middle(n, false)].0 as f32,
        draw: |p, a| show(p, a, &TALE), sound,
    };
    const BLUE: C = 0x9FD4FF;
    const HAIR: [C; 8] = [0x6E4A36, 0xD8A23A, 0x3A3344, 0xA8482E, 0x8A93A8, 0x5A7A4A, 0xC9B9A0, 0x4A3A6E];
    const COATS: [C; 8] = [0x3E6E5C, 0x5A6078, 0x8A5A2E, 0x3A5A94, 0x6A4E98, 0x94483E, 0x2E7A86, 0xA07A2C];
    const LENS: [(f64, f64); 6] = [(-8.0, -6.0), (8.0, -6.0), (7.0, 4.0), (3.0, 7.0), (-4.0, 7.0), (-8.0, 3.0)];

    /// What everybody else has brought.
    #[derive(Clone, Copy, PartialEq)]
    enum Job {
        Thrower,
        Glasses,
        Sign,
        Lid,
        Umbrella,
        Camera,
        Clock,
    }
    /// Who comes in the ball: the one in the middle, of the lower row if there are two.
    fn middle(n: usize, chat: bool) -> usize {
        if n < 5 || chat { (n - 1) / 2 } else { n / 2 + n.div_ceil(2) / 2 }
    }
    fn job(i: usize, w: &World) -> Job {
        let s = middle(w.n, w.chat);
        if i == s + 1 {
            return Job::Thrower;
        }
        // (with seven or eight, two more things, so that everyone has their own)
        if w.n > 6 {
            return [Job::Sign, Job::Lid, Job::Umbrella, Job::Camera, Job::Clock, Job::Glasses][(i + w.n - s - 2) % w.n % 6];
        }
        [Job::Umbrella, Job::Glasses, Job::Sign, Job::Lid][(i + 8 - s) % 4]
    }
    /// When it strikes, for this many.
    fn strikes(n: usize) -> Vec<f64> {
        match n {
            0..=5 => Q[..4].to_vec(),
            6 => Q.to_vec(),
            _ => (0..n - 1).map(|i| mix(Q[0], 4.85, i as f64 / (n - 2) as f64)).collect(),
        }
    }
    fn turns_and_all(n: usize) -> Vec<f64> {
        strikes(n).into_iter().filter(|q| *q < ALL).chain([ALL]).collect()
    }
    /// Everyone but the one in the ball, in turn; and whose strikes are whose.
    fn others(w: &World) -> Vec<usize> {
        let s = middle(w.n, w.chat);
        (0..w.n).filter(|i| *i != s).collect()
    }
    fn mine(i: usize, w: &World) -> Vec<f64> {
        let k = if i < middle(w.n, w.chat) { i } else { i - 1 };
        own(&strikes(w.n), k, w.n - 1).collect()
    }
    /// The middle of the ball, and how big it is in the end.
    fn ball(w: &World) -> (f64, f64, f64) {
        let s = middle(w.n, w.chat);
        let (a, b) = w.cells[s];
        match (w.chat, w.n) {
            (true, 1) => (w.w / 2.0, w.h * 0.46, 36.0),
            // (never so high up that it would have to fall too fast to see)
            (true, n) => (w.w / 2.0, (w.h * 0.37).max(b + MID - 96.0), if n > 3 { 52.0 } else { 46.0 }),
            (_, n) => (a + 40.0, b + if w.low(s) { 40.0 } else { 37.0 }, if n == 1 { 26.0 } else { 27.0 }),
        }
    }
    fn grown(t: f64, n: usize) -> f64 {
        let q = strikes(n);
        let mut l = vec![(1.0, 0.0), (1.45, 0.42)];
        if n < 7 {
            for (a, from, to) in [(q[0], 0.45, 0.58), (q[1], 0.6, 0.73), (q[2], 0.75, 0.87)] {
                l.extend([(a + 0.05, from), (a + 0.35, to)]);
            }
            l.extend([(q[3] + 0.05, 0.88), (q[3] + 0.4, 1.0)]);
        } else {
            let step = 0.55 / q.len() as f64;
            for (i, a) in q.iter().enumerate() {
                let k = 0.45 + i as f64 * step;
                l.extend([(a + 0.05, k), (a + 0.35, k + step - 0.01)]);
            }
        }
        l.extend([(OFF, 1.0), (FALL, 1.1), (HIT, 0.74)]);
        keys(t, &l)
    }
    fn shake(t: f64, n: usize) -> (f64, f64) {
        let s = strikes(n).iter().take(if n < 7 { 4 } else { 8 }).map(|a| jolt(t, *a, 0.9, 8.0)).sum::<f64>() + jolt(t, HIT, 2.4, 4.5);
        if s < 0.06 { (0.0, 0.0) } else { (s * (t * 61.0).sin(), s * (t * 53.0 + 1.0).sin()) }
    }
    /// Where the one in the ball has its eyes, from where they rest, in squares.
    fn star(w: &World, t: f64) -> (f64, f64) {
        let (bx, by, _) = ball(w);
        let (a, b) = w.cells[middle(w.n, w.chat)];
        let (dx, dy) = (bx - a - 40.0, by - b - MID);
        let k = ease((t - 0.2) / 1.15);
        let q = cl((t - FALL) / (HIT - FALL)).powf(1.55);
        let bob = 1.3 * (t * 2.3).sin() * keys(t, &[(1.2, 0.0), (1.8, 1.0), (ALL - 0.2, 1.0), (ALL + 0.1, 0.4), (OFF, 0.0)]);
        let y = if t > HIT {
            keys(t, &[(HIT, 15.6), (HIT + 0.16, 20.0), (UP, 18.0), (UP + 0.55, 5.6), (UP + 0.85, 8.0)])
        } else {
            mix(dy * k, 15.6, q) + bob - 4.0 * keys(t, &[(OFF - 0.1, 0.0), (FALL, 1.0)]) * (1.0 - q)
        };
        (dx * k * (1.0 - q), y)
    }
    fn look(i: usize, w: &World, t: f64) -> (f64, f64) {
        let ((a, b), (x, y), (p, q)) = (w.cells[middle(w.n, w.chat)], star(w, t), w.cells[i]);
        let (x, y) = (a + x - p, b + y - q - 16.0);
        let d = x.hypot(y).max(1e-6);
        let k = 2.4 * keys(t, &[(1.0, 0.0), (1.5, 1.0)]);
        (x / d * k, y / d * k)
    }
    fn sound(b: &mut Beat, n: usize) {
        let mut s: Notes = vec![];
        for i in 0..16 {
            let t = 1.0 + i as f64 * 0.36;
            s.push((t * 1000.0, 60.0 + t * 9.0, 62.0 + t * 9.0, 350.0, 0.07 + t * 0.008, Sine));
        }
        for i in 0..30 {
            let i = i as f64;
            s.push(((1.1 + i * 0.18) * 1000.0, 2400.0 + 900.0 * rnd(i), 700.0, 30.0 + 20.0 * rnd(i + 4.0), 0.05 + 0.05 * rnd(i + 8.0), Hiss));
        }
        let q: Vec<f64> = strikes(n).into_iter().filter(|q| *q < ALL).collect();
        for (i, a) in q.iter().enumerate() {
            let up = 2f64.powf(0.75 * i as f64 / (q.len() - 1) as f64);
            let ms = a * 1000.0;
            s.extend([(ms - 60.0, 3000.0, 300.0, 210.0, 0.24, Hiss), (ms, 180.0, 60.0, 260.0, 0.22, Sine), (ms + 40.0, 440.0 * up, 880.0 * up, 160.0, 0.08, Square)]);
        }
        s.extend([(1950.0, 1700.0, 1500.0, 60.0, 0.1, Square), (2050.0, 1300.0, 1250.0, 70.0, 0.08, Square), (ALL * 1000.0, 2600.0, 400.0, 900.0, 0.14, Hiss), (Q[4] * 1000.0, 3000.0, 400.0, 160.0, 0.12, Hiss)]);
        s.extend([(OFF * 1000.0, 1500.0, 260.0, 760.0, 0.14, Sine), (HIT * 1000.0, 1200.0, 60.0, 900.0, 0.3, Hiss), (HIT * 1000.0, 110.0, 34.0, 900.0, 0.3, Sine), (7700.0, 2200.0, 1200.0, 1100.0, 0.05, Hiss)]);
        s.extend([(THROW * 1000.0, 500.0, 1500.0, 420.0, 0.08, Sine), (WORN * 1000.0, 2093.0, 2093.0, 50.0, 0.14, Square), (WORN * 1000.0 + 240.0, 2637.0, 3136.0, 160.0, 0.09, Sine), (10500.0, 900.0, 1250.0, 120.0, 0.06, Square)]);
        // (not the film's own notes: these are nobody's)
        s.extend(tune(UP + 0.02, &[131.0, 165.0, 0.0, 156.0, 0.0, 233.0], 0.13, 130.0, Square));
        put(b, s);
    }
    fn eyes(m: &Now, w: &World, i: usize) -> Pair {
        let (n, t, s, mut e) = (w.n, m.t, middle(w.n, w.chat), EYES);
        let on = on(t, END);
        if on <= 0.0 {
            return e;
        }
        let (jx, jy) = shake(t, n);
        let waits: Vec<f64> = turns_and_all(n).iter().map(|q| if *q < ALL { q - LEAD } else { REST }).collect();
        if i == s {
            let (x, y) = star(w, t);
            let z = if w.chat { 0.6 } else { 0.42 };
            let size = if t < FALL { z * mix(0.74, 1.0, cl(grown(t, n))) * keys(t, &[(0.2, 1.3), (1.3, 1.0)]) } else { keys(t, &[(FALL, z), (HIT, 0.42), (UP, 0.42), (UP + 0.55, 0.5)]) };
            e.size = mix(1.0, size, on);
            let side = keys(t, &[(UP + 0.6, 0.0), (UP + 0.75, 1.0), (THROW + 0.05, 1.0), (THROW + 0.3, 0.0)]) * if n > 1 { 1.0 } else { -1.0 };
            e.x = on * (x * SQ + 7.0 * side);
            e.y = on * (y * SQ + 6.0 * bump(t, WORN - 0.04, WORN + 0.3));
            let mut o = 1.0 - keys(t, &[(1.0, 0.0), (1.4, 0.5), (HIT - 0.1, 0.5), (HIT + 0.1, 0.86), (UP - 0.05, 0.86), (UP + 0.45, 0.0)]);
            let q = strikes(n);
            o += q.iter().chain(&Q[q.len().min(5)..]).map(|a| 0.28 * bump(t, a - 0.05, a + 0.4)).sum::<f64>();
            // (a peep whenever it may have to wait)
            o += waits.iter().map(|a| 0.22 * bump(t, a - 0.09, a + 0.2)).sum::<f64>();
            if t > UP + 0.6 {
                o = mix(o, 0.8, keys(t, &[(WORN, 0.0), (WORN + 0.2, 1.0), (CHEER - 0.1, 1.0), (CHEER + 0.1, 0.0)]));
            }
            e.open = mix(1.0, o, on);
        } else {
            let away = (ball(w).0 - w.cells[i].0 - 40.0).signum();
            let (l, my) = (look(i, w, t), mine(i, w));
            // (with seven or eight the next strike is sooner)
            let long = if n > 6 { 0.42 } else { 0.55 };
            let flinch: f64 = strikes(n).iter().map(|q| if my.contains(q) { 1.0 } else { 0.35 } * bump(t, q - 0.04, q + long)).sum();
            let bang = keys(t, &[(HIT - 0.02, 0.0), (HIT + 0.14, 1.0), (HIT + 0.45, 1.0), (UP + 0.1, 0.0)]);
            e.size = mix(1.0, 0.5 + 0.05 * keys(t, &[(UP, 0.0), (UP + 0.4, 1.0), (THROW + 0.6, 1.0), (CHEER, 0.0)]), on);
            e.h = 1.0 + 0.12 * on;
            let bob = 1.6 * (t * 2.1 + i as f64 * 1.7).sin() * keys(t, &[(0.7, 0.0), (1.1, 1.0), (ALL, 0.6), (UP, 1.0)]);
            let narrow = if job(i, w) == Job::Lid { 0.3 * keys(t, &[(my[0] - 0.5, 0.0), (my[0] - 0.2, 1.0), (HIT, 1.0), (UP + 0.3, 0.0)]) } else { 0.0 };
            e.x = on * (-away * (6.0 + 9.0 * flinch + 11.0 * bang) + l.0 * SQ);
            e.y = on * (50.0 + bob + 7.0 * flinch + 9.0 * bang + l.1 * SQ * keys(t, &[(1.0, 0.0), (1.5, 1.0), (ALL - 0.3, 1.0), (ALL, 0.5), (HIT, 1.0)]));
            e.open = mix(1.0, (1.0 - narrow) * (1.0 - 0.55 * flinch.min(1.0)) * (1.0 - 0.85 * bang), on);
            // (nobody blinks where it may wait)
            let a = 2.35 + i as f64 * 0.43;
            e.blink(t, waits.iter().find(|q| (a..a + 0.23).contains(*q)).map_or(a, |q| q - 0.24));
            e.blink(t, 8.5 + i as f64 * 0.05);
        }
        e.x += on * jx * SQ;
        e.y += on * jy * SQ;
        e.joyful(t, CHEER + 0.07 * ((i + n - s) % n) as f64, END - 0.35, 7.0);
        e
    }

    // ---- what it's drawn with

    fn hair(c: C) -> Rc<Pic> {
        pic(&format!("machine hair {c}"), 52, 34, (26.0, 28.0), |x| {
            let l = [(-18.0, -5.0), (-18.0, -14.0), (-14.0, -20.0), (-8.0, -19.0), (-5.0, -23.0), (1.0, -20.0), (6.0, -24.0), (10.0, -20.0), (15.0, -21.0), (18.0, -13.0), (18.0, -5.0), (15.0, -9.0), (-15.0, -9.0)];
            x.plate(0.0, 0.0, &l, &tones(c));
            for a in [-10.0, -3.0, 5.0, 11.0] {
                x.line(a, -17.0, a + 2.0, -11.0, light(c, 0.3));
            }
        })
    }
    fn glasses() -> Rc<Pic> {
        pic("machine glasses", 48, 20, (24.0, 9.0), |x| {
            for q in [-1.0, 1.0] {
                x.with(|x| {
                    x.alpha(0.6);
                    shape(x, &LENS.map(|(a, b)| (q * 9.5 + a * q, b)), 0x1B2E6A);
                });
            }
            for q in [-1.0, 1.0] {
                for (i, p) in LENS.iter().enumerate() {
                    let to = LENS[(i + 1) % LENS.len()];
                    x.line(q * 9.5 + p.0 * q, p.1, q * 9.5 + to.0 * q, to.1, 0x8FA0D0);
                }
                x.line(q * 9.5 - 5.0, 2.0, q * 9.5 - 1.0, -4.0, 0xBFD6FF);
            }
            x.rect(-2.0, -5.0, 4.0, 2.0, 0x8FA0D0);
        })
    }
    fn lightning(x: &mut Px, (ax, ay): (f64, f64), (bx, by): (f64, f64), seed: f64, jag: f64) {
        for (c, thick) in [(0x7FC4FF, 3.0), (PURE, 1.0)] {
            let mut was = (ax, ay);
            for i in 1..=6 {
                let i = i as f64;
                let j = if i < 6.0 { jag } else { 0.0 };
                let to = (mix(ax, bx, i / 6.0) + (rnd(seed + i) - 0.5) * j, mix(ay, by, i / 6.0) + (rnd(seed + i + 30.0) - 0.5) * j);
                x.line_by(was.0, was.1, to.0, to.1, c, thick);
                was = to;
            }
        }
    }
    fn flame(x: &mut Px, px: f64, y: f64, h: f64, w: f64) {
        for j in 0..h.ceil() as i32 {
            let j = j as f64;
            let q = (1.0 - j / h) * w + 0.5;
            x.rect(px - q + (j * 0.7 + px).sin(), y - j, 2.0 * q, 1.0, if j < h * 0.35 { 0xFFF1B8 } else if j < h * 0.65 { 0xFFC740 } else { 0xF2803A });
        }
    }
    fn arm(f: &mut Px, ax: f64, ay: f64, x: f64, y: f64, c: C) {
        f.line_by(ax, ay, x, y, dark(c, 0.45), 6.0);
        f.line_by(ax, ay, x, y, light(c, 0.08), 4.0);
        f.disc(x, y, 3.0, 0x171326);
    }
    /// The alley one on its own is in, by night or in the light of the ball.
    fn alley(lit: bool) -> Px {
        let mut px = Px::new(80, 80);
        let x = &mut px;
        let two = |a: C, b: C| if lit { a } else { b };
        x.bands(80.0, 0.0, 62.0, if lit { &SKY } else { &[0x0C1024, 0x121732, 0x1A2040, 0x232A4C] });
        for (a, w, h) in [(22, 11, 34), (34, 9, 42), (44, 14, 30)] {
            let (left, top) = (a as f64, 58.0 - h as f64);
            x.rect(left, top, w as f64, h as f64, two(0x1A2A50, 0x141A34));
            for j in (0..).take_while(|j| (*j as f64) < h as f64 / 5.0 - 1.0) {
                for i in (0..).take_while(|i| (*i as f64) < w as f64 / 4.0 - 1.0) {
                    if rnd((a + i * 3 + j * 7) as f64) > 0.5 {
                        x.rect(left + 2.0 + i as f64 * 4.0, top + 3.0 + j as f64 * 5.0, 1.0, 2.0, 0xF2C463);
                    }
                }
            }
        }
        x.rect(0.0, 58.0, 80.0, 22.0, two(0x2E4068, 0x20263E));
        // a brick wall on each side, going away
        let line = two(0x33447A, 0x231F36);
        let course = |a: f64, j: i32| mix(-6.0 + a * 0.6, 76.0 - a * 0.85, j as f64 / 14.0);
        for mirror in [false, true] {
            let at = |a: f64| if mirror { 79.0 - a } else { a };
            for a in 0..22 {
                let a = a as f64;
                let (top, foot) = (course(a, 0), course(a, 14));
                x.rect(at(a), top, 1.0, foot - top, if lit { blend(0x4A5A8C, 0x8FC4F2, a / 34.0) } else { blend(0x3A3450, 0x23263E, a / 22.0) });
                for j in 0..14 {
                    x.dot(at(a), course(a, j), line);
                }
            }
            for j in 0..14 {
                for a in (0..4).map(|i| i * 6 + j % 2 * 3).filter(|a| *a < 22) {
                    x.rect(at(a as f64), course(a as f64, j), 1.0, 4.0, line);
                }
            }
        }
        let iron = two(0x8FA6D8, 0x5E6A94);
        x.rect(66.0, 12.0, 10.0, 2.0, iron);
        x.rect(68.0, 14.0, 1.0, 30.0, iron);
        x.rect(74.0, 14.0, 1.0, 30.0, iron);
        for j in 0..8 {
            x.rect(68.0, 16.0 + j as f64 * 4.0, 7.0, 1.0, iron);
        }
        for i in 0..26 {
            let i = i as f64;
            x.rect(14.0 + rnd(i) * 52.0, 60.0 + rnd(i + 20.0) * 19.0, 3.0 + rnd(i + 4.0) * 4.0, 1.0, two(0x7FB4F0, 0x38426A));
        }
        px
    }
    const SKY: [C; 4] = [0x101838, 0x16224A, 0x1D2E5C, 0x26406E];
    /// The street the rest are in: one over another if there are two rows.
    fn street(w: &World, lit: bool) -> Px {
        let mut px = Px::new(w.w as i32, w.h as i32);
        let rows = if w.two { 2 } else { 1 };
        let h = w.h / rows as f64;
        for row in 0..rows {
            let y = row as f64 * h;
            px.with(|x| {
                x.only(0.0, y, w.w, h);
                for (i, c) in SKY.iter().enumerate() {
                    x.rect(0.0, y + i as f64 * h / 5.0, w.w, h / 5.0 + 1.0, *c);
                }
                for k in 0..(w.w / 80.0).ceil() as i32 {
                    for (a, wide, q) in [(-4, 20.0, 0.62), (16, 14.0, 0.42), (30, 15.0, 0.55), (46, 18.0, 0.46), (64, 14.0, 0.66)] {
                        let left = (k * 80 + a) as f64;
                        x.rect(left, y + h * (1.0 - 0.22 - q), wide, h * q, if (a + k) % 3 != 0 { 0x1A2A50 } else { 0x22345F });
                        for j in 0..(h * q / 6.0 - 1.0).ceil() as i32 {
                            for i in 0..(wide / 4.0 - 1.0).ceil() as i32 {
                                if rnd((k * 80 + a + i * 3 + j * 7 + row) as f64) > 0.62 {
                                    x.rect(left + 2.0 + i as f64 * 4.0, y + h * (0.8 - q) + j as f64 * 6.0, 1.0, 2.0, 0xF2C463);
                                }
                            }
                        }
                    }
                }
                if row + 1 < rows {
                    x.rect(0.0, y + 62.0, w.w, 18.0, 0x33426E);
                    return;
                }
                x.rect(0.0, y + h * 0.76, w.w, h * 0.24, 0x2E4068);
                for i in 0..(w.w / 3.0).ceil() as i32 {
                    let i = i as f64;
                    x.rect(rnd(i) * w.w, y + h * 0.78 + rnd(i + 20.0) * h * 0.2, 3.0 + rnd(i + 4.0) * 4.0, 1.0, 0x7FB4F0);
                }
            });
        }
        if !lit {
            px.rect_a(0.0, 0.0, w.w, w.h, 0x08081C, 0.52);
        }
        px
    }
    /// Some squares in a row that are the same: where, how many, and their colours by night and in the light of the ball.
    struct Run {
        x: f64,
        y: f64,
        long: f64,
        night: C,
        lit: C,
    }
    /// The whole place, and what it was drawn for. (Showing two whole pictures every time is slow in the chat box.)
    struct Place {
        key: (i32, i32, bool),
        runs: Vec<Run>,
    }
    /// The place, three squares bigger on every side so that nothing black shows when it shakes: softly drawn out to that size,
    /// in sixteenths as the film's was.
    fn place(w: &World) -> Rc<Place> {
        let solo = w.n == 1 && !w.chat;
        let key = (w.w as i32, w.h as i32, solo);
        if let Some(p) = large(|p: &Place| p.key == key) {
            return p;
        }
        let (wide, high) = (w.w + 6.0, w.h + 6.0);
        let from = [false, true].map(|lit| if solo { alley(lit) } else { street(w, lit) });
        let at = |i: i32, all: f64, big: f64| {
            let u = (i as f64 + 0.5) * all / big - 0.5;
            (u.floor().max(0.0), (u.floor() + 1.0).clamp(0.0, all - 1.0), ((u - u.floor()) * 16.0).floor() / 16.0)
        };
        let mut l: Vec<Run> = vec![];
        for j in 0..high as i32 {
            let (y0, y1, v) = at(j, w.h, high);
            for i in 0..wide as i32 {
                let (x0, x1, u) = at(i, w.w, wide);
                let [night, lit] = [0, 1].map(|k| {
                    let c = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(a, b)| from[k].get(a, b).unwrap_or(BLACK));
                    if c == [c[0]; 4] { c[0] } else { blend(blend(c[0], c[1], u), blend(c[2], c[3], u), v) }
                });
                match l.last_mut().filter(|r| i > 0 && r.night == night && r.lit == lit) {
                    Some(r) => r.long += 1.0,
                    None => l.push(Run { x: i as f64, y: j as f64, long: 1.0, night, lit }),
                }
            }
        }
        let p = Rc::new(Place { key, runs: l });
        keep_large(p.clone());
        p
    }

    // ---- the story

    /// The bin, its lid and who lives in it; a crate, and a neighbour's window: only for one on its own.
    fn alone(m: &Now, w: &World, x: &mut Px, f: &mut Px, lit: f64) {
        let (t, c, u, solo) = (m.t, m.c, m.t - HIT, !w.chat);
        let up = keys(t, &[(Q[0] - 0.9, 0.0), (Q[0] - 0.55, 1.0), (Q[0] - 0.05, 1.0), (Q[0] + 0.1, 0.0)])
            .max(keys(t, &[(Q[1] + 0.2, 0.0), (Q[1] + 0.6, 1.0), (HIT - 0.06, 1.0), (HIT + 0.06, 0.0)]))
            .max(keys(t, &[(CHEER + 0.1, 0.0), (CHEER + 0.4, 1.0)]));
        let hop = if t > HIT {
            9.0 * (u * 6.0).sin().abs() * (-3.0 * u).exp()
        } else if t > Q[0] {
            6.0 * ((t - Q[0]) * 7.0).sin().abs() * (-3.0 * (t - Q[0])).exp()
        } else {
            0.0
        };
        let (px, y, top) = if solo { (8.0, 50.0, 57.0) } else { (17.0, w.h - 40.0, w.h - 34.0) };
        if up > 0.01 {
            let y = y + 13.0 * (1.0 - up);
            x.with(|x| {
                x.only(0.0, 0.0, w.w, top + 2.0);
                cat(x, px, y, 0x0B0E1E, 0xFFD36A, (c * 2.4).sin() > -0.9);
                if t > CHEER {
                    for q in [-1.0, 1.0] {
                        x.rect(px + q * 3.0 - 2.0, y - 1.0, 4.0, 3.0, 0x57A0FF);
                    }
                    x.rect(px - 6.0, y - 2.0, 12.0, 1.0, 0xBFD6FF);
                }
            });
        }
        if solo {
            x.rect(2.0, 57.0, 12.0, 15.0, blend(0x4A5474, 0x7C93C4, lit));
            for i in 0..3 {
                x.rect(4.0 + i as f64 * 4.0, 60.0, 1.0, 10.0, 0x2B334E);
            }
        } else {
            x.rect(8.0, top, 18.0, 20.0, 0x5C6A94);
            x.rect(8.0, top, 18.0, 1.0, 0xC9E4FF);
            for i in 0..4 {
                x.rect(10.0 + i as f64 * 4.0, top + 3.0, 1.0, 15.0, 0x2B334E);
            }
        }
        let (half, under, high) = if solo { (7.0, 2.0, 19.0) } else { (10.0, 3.0, 20.0) };
        let lid = top - under - hop - high * up;
        x.rect(px - half, lid, half * 2.0, 3.0, blend(0x6E7A9E, 0xC9E4FF, lit));
        x.rect(px - 2.0, lid - 1.0, 4.0, 1.0, 0xA9B6D8);
        if !solo {
            return;
        }
        let v = t - Q[2];
        if v < 0.0 {
            x.rect(67.0, 60.0, 12.0, 11.0, 0x7A5A3C);
            x.rect(67.0, 60.0, 12.0, 1.0, 0xE8D0A8);
            x.rect(67.0, 65.0, 12.0, 1.0, 0x4A3422);
        } else {
            for i in 0..9 {
                let n = i as f64;
                let (a, far) = (rnd(n) * 3.3 + 3.0, 25.0 + 25.0 * rnd(n + 5.0));
                let y = (64.0 + a.sin() * far * v + 75.0 * v * v).min(77.0 - rnd(n + 2.0) * 6.0);
                let to = if y < 70.0 { &mut *f } else { &mut *x };
                to.rect(73.0 + a.cos() * far * v.min(0.8) * 0.7, y, 4.0, 2.0, if i % 2 == 1 { 0x7A5A3C } else { 0xA98256 });
            }
        }
        let light = if t <= Q[1] { 0.0 } else if t < Q[1] + 0.4 && (t * 50.0).sin() > 0.0 { 0.3 } else { 1.0 };
        x.rect(3.0, 20.0, 9.0, 13.0, 0x141428);
        x.rect(4.0, 21.0, 7.0, 11.0, blend(0x1E2440, 0xE9A94A, light));
        x.rect(7.0, 21.0, 1.0, 11.0, 0x141428);
        if t > Q[1] + 0.7 {
            // (as the film has it: no height at all is a round one)
            let k = 3.0 * keys(t, &[(Q[1] + 0.7, 0.0), (Q[1] + 0.9, 1.0)]);
            x.oval(7.0, 29.0, 2.5, if k > 0.0 { k } else { 2.5 }, 0x2A1C28);
        }
    }
    /// The ball of lightning, with somebody curled up in it.
    fn sphere(m: &Now, w: &World, x: &mut Px, f: &mut Px, (px, y): (f64, f64), g: f64, rad: f64) {
        let (t, c, solo) = (m.t, m.c, w.n == 1 && !w.chat);
        let seed = (c * 9.0).floor();
        let all = t > ALL && t < OFF + 0.1;
        shine(x, px, y, rad * 1.8 + 2.0 * (c * 13.0).sin(), 0x5AA8FF);
        for (less, col) in [(0.0, 0x2F6FE0), (1.0, 0x57A0FF), (3.0, 0x1D3F96), (5.0, 0x142C70)] {
            x.disc(px, y, if less > 1.0 { (rad - less).max(1.0) } else { rad - less }, col);
        }
        let k = if w.chat { mix(1.35, 1.0, cl((t - FALL) / 0.6)) } else { 1.0 } * (g * 1.05).min(1.0);
        x.oval(px, y + 1.0, 13.0 * k, 10.0 * k, 0x0A1030);
        tilt(x, px, y + 4.0 * k, 0.05 * (c * 3.0).sin(), (k, k), &hair(0x33406E));
        x.rect(px - 13.0 * k, y - 4.0 * k, 26.0 * k, 10.0 * k, 0x0A1030);
        for q in [-1.0, 1.0] {
            x.oval(px + q * 8.0 * k, y + 13.0 * k + (c * 2.6 + q).sin(), 5.0 * k, 4.0 * k, 0x0D1538);
        }
        let round = |a: f64, rad: f64| (px + a.cos() * rad, y + a.sin() * rad);
        for i in 0..8 {
            let a = i as f64 / 8.0 * TAU + c * 0.9;
            lightning(x, round(a, rad - 2.0), round(a + 0.7, rad - 1.0), i as f64 * 7.0 + seed, 4.0);
        }
        if !all {
            for i in (0..5).map(f64::from).filter(|i| *i < 1.0 + 4.0 * g) {
                let v = (c * 3.0 + rnd(i)).rem_euclid(1.0);
                let a = rnd(i * 5.0 + (c * 3.0 + rnd(i)).floor()) * TAU;
                if v < 0.55 {
                    lightning(x, round(a, rad), round(a, rad + 7.0 + if w.chat { 18.0 } else { 8.0 } * rnd(i + seed)), i * 11.0 + seed, 5.0);
                }
            }
        }
        for i in 0..26 {
            let n = i as f64;
            let to = round(rnd(n + 3.0) * TAU, mix(rad + 22.0, rad, (c * 1.3 + rnd(n)).rem_euclid(1.0)));
            f.dot(to.0, to.1, if i % 2 == 1 { PURE } else { BLUE });
        }
        // the big ones, to whatever or whoever they strike
        let mut zap = |to: (f64, f64), k: f64, spark: bool, jag: f64| {
            let a = (to.1 - y).atan2(to.0 - px);
            lightning(x, round(a, rad), to, k * 13.0 + seed, jag);
            if spark {
                x.disc(to.0, to.1, 3.0, PURE);
                x.spark(to.0, to.1, 6.0 + seed % 2.0, BLUE);
            }
        };
        if all {
            let so_far = (t - ALL) * 9.0;
            for (i, to) in ends(w, solo, (px, y)).into_iter().enumerate().filter(|e| so_far > e.0 as f64) {
                zap(to, i as f64 + 20.0, false, 9.0);
            }
            for (_, i) in others(w).into_iter().enumerate().filter(|e| so_far > e.0 as f64) {
                zap(struck(w, i, px), i as f64, true, 14.0);
            }
        } else {
            for (k, _) in strikes(w.n).iter().enumerate().filter(|a| t - a.1 > -0.08 && t - a.1 < 0.34) {
                zap(target(w, k, (px, y)), k as f64, true, 14.0);
            }
        }
    }
    /// What else it strikes: things round the edges.
    fn ends(w: &World, solo: bool, (x, y): (f64, f64)) -> Vec<(f64, f64)> {
        if w.chat {
            vec![(6.0, 8.0), (w.w - 6.0, 12.0), (w.w * 0.3, 4.0), (w.w * 0.72, 3.0), (10.0, w.h * 0.6), (w.w - 10.0, w.h * 0.62)]
        } else if solo {
            vec![(8.0, 53.0), (72.0, 6.0), (73.0, 59.0), (14.0, 4.0)]
        } else {
            vec![(x - 28.0, y + 34.0), (x + 28.0, y + 33.0)]
        }
    }
    /// Where it strikes what Companion `i` holds up.
    fn struck(w: &World, i: usize, x: f64) -> (f64, f64) {
        let (a, b) = w.cells[i];
        (a + if a + 40.0 < x { 14.0 } else { 66.0 }, b + if w.chat { 30.0 } else if job(i, w) == Job::Sign { -1.0 } else { 8.0 })
    }
    fn target(w: &World, k: usize, at: (f64, f64)) -> (f64, f64) {
        if w.n == 1 {
            return ends(w, !w.chat, at)[k];
        }
        let l = others(w);
        struck(w, l[k % l.len()], at.0)
    }
    /// One of those who came to meet it. Where the glasses are thrown from, if it's the one who does.
    fn greeter(m: &Now, w: &World, x: &mut Px, f: &mut Px, i: usize, (cx, cy): (f64, f64), ball_x: f64, lit: f64) -> Option<(f64, f64)> {
        let (t, c, n, job, my) = (m.t, m.c, i as f64, job(i, w), mine(i, w));
        let ((a, b), l) = (w.cells[i], look(i, w, t));
        let (fx, fy) = (cx - l.0 * 0.6, cy - l.1 * 0.6);
        let (coat, d, first) = (COATS[i % 8], if ball_x > fx { 1.0 } else { -1.0 }, my[0]);
        let hit: f64 = my.iter().map(|z| bump(t, z - 0.12, z + 0.5)).sum();
        let bang = keys(t, &[(HIT, 0.0), (HIT + 0.12, 1.0), (HIT + 0.4, 1.0), (UP, 0.0)]);
        let up = keys(t, &[(first - 0.75, 0.0), (first - 0.35, 1.12), (first - 0.18, 1.0)]);
        let party = keys(t, &[(CHEER - 0.1, 0.0), (CHEER + 0.2, 1.0)]);
        let (down, wave) = (36.0 * (1.0 - up), (c * 9.0 + n).sin());
        f.stamp(&jacket(coat), fx, fy + 11.0);
        face(x, fx, fy, 32.0);
        tilt(f, fx, fy, 0.0, (1.0, 1.0 + 0.05 * (c * 17.0).sin() * bang), &hair(HAIR[if i < 6 { (i + 1) % 6 } else { i % 8 }]));
        if lit > 0.3 {
            f.rect(fx + d * 16.0, fy - 8.0, 1.0, 14.0, BLUE);
        }
        let mut from = None;
        match job {
            Job::Thrower => {
                let wind = keys(t, &[(THROW - 0.35, 0.0), (THROW - 0.08, 1.0), (THROW + 0.06, -1.0), (THROW + 0.4, -0.6)]);
                let to = (fx + d * (30.0 - 6.0 * wind.max(0.0)) + if t > THROW { 2.0 * wave * party } else { 0.0 }, fy + 6.0 + down + 8.0 * wind + 2.0 * hit * wave + 6.0 * bang + (c * 3.0).sin() * 0.8);
                arm(f, fx + d * 19.0, fy + 20.0, to.0, to.1 + 9.0, coat);
                if t <= THROW && up > 0.0 {
                    tilt(f, to.0, to.1, 0.12 * (c * 4.0).sin(), (0.72, 0.72), &glasses());
                    glint(f, c, n, up, to, d);
                }
                from = Some(to);
            }
            Job::Glasses => {
                let worn = keys(t, &[(WORN + 0.05, 0.0), (WORN + 0.45, 1.0)]);
                let to = (fx + d * 30.0 - d * 30.0 * worn, fy + 6.0 + down + 2.0 * hit * wave + 6.0 * bang - 6.0 * worn + (c * 3.0).sin() * 0.8);
                arm(f, fx + d * 19.0, fy + 20.0, mix(to.0, fx + d * 22.0, worn), to.1 + 9.0 + worn * 10.0 * (1.0 - party), coat);
                if worn >= 1.0 {
                    f.stamp(&glasses(), fx, fy);
                } else if up > 0.0 {
                    let k = mix(0.72, 1.0, worn);
                    tilt(f, to.0, to.1, 0.12 * (c * 4.0).sin() * (1.0 - worn), (k, k), &glasses());
                }
                if up > 0.0 {
                    glint(f, c, n, up, to, d);
                }
            }
            Job::Sign => {
                let sway = 3.0 * (c * 3.0 + n).sin() * keys(t, &[(first, 0.0), (first + 0.4, 1.0), (ALL - 0.2, 1.0), (ALL, 0.0), (UP, 0.0), (CHEER, 1.4)]);
                let low = 62.0 * (1.0 - up) + 5.0 * bang;
                // (it's turned round, and there's something else on the back)
                let flip = keys(t, &[(WORN + 0.1, 1.0), (WORN + 0.25, 0.0), (WORN + 0.4, 1.0)]);
                let px = fx + d * 27.0;
                f.line_by(px + 1.0 + sway, fy - 23.0 + low, px + 1.0, fy + 30.0 + low, 0x9A7040, 2.0);
                let (mid, wide) = ((px - 15.0).min(a + 47.0).max(a + 2.0) + sway + 15.5, 31.0 * flip);
                f.rect(mid - wide / 2.0, fy - 33.0 + low, wide, 11.0, 0xF1E7CC);
                f.rect(mid - wide / 2.0, fy - 33.0 + low, wide, 1.0, PURE);
                f.rect(mid - wide / 2.0, fy - 23.0 + low, wide, 1.0, 0xA89A78);
                if flip > 0.85 {
                    f.words(if t > WORN + 0.25 { "TAXI" } else { "WELCOME" }, mid, fy - 30.0 + low, 1.0, 0x3A2A40, None, flat);
                }
                arm(f, fx + d * 19.0, fy + 20.0, px, fy + 13.0 + low * 0.55, coat);
            }
            Job::Lid => {
                let high = (hit + bang).min(1.0);
                let px = fx + d * mix(25.0 + 2.0 * high, 12.0, party);
                let y = fy + mix(12.0 + down - 13.0 * high, -26.0 + 2.0 * wave * party, party) + (c * 2.7).sin();
                arm(f, fx + d * 17.0, fy + 22.0, px + d * 8.0 * party, y + 6.0 * party, coat);
                f.oval(px, y, 11.0, 11.0 - 5.0 * party, 0x4A5474);
                f.oval(px - 1.0, y - 1.0, 10.0, 10.0 - 5.0 * party, 0x7C93C4);
                f.ring_by(px, y, (7.0, 7.0 - 4.0 * party), 0xC9E4FF, 1.0);
                f.disc(px, y - 3.0 * party, 2.5, 0xC9E4FF);
                if hit > 0.3 {
                    f.spark(px + d * 7.0, y - 7.0, 4.0 + (c * 9.0).floor() % 3.0, PURE);
                }
            }
            Job::Umbrella => {
                let low = 60.0 * (1.0 - up);
                let open = keys(t, &[(first - 0.3, 0.12), (first - 0.02, 1.12), (first + 0.12, 1.0)]);
                // (the bang turns it inside out for a while)
                let out = keys(t, &[(HIT + 0.05, 0.0), (HIT + 0.2, 1.0), (UP + 0.5, 1.0), (UP + 0.68, 0.0)]);
                let spin = if t > CHEER { (t - CHEER) * 18.0 * party } else { 0.0 };
                let px = fx + d * 26.0 + (c * 2.3).sin();
                f.rect(px, fy - 26.0 + low, 2.0, 46.0, 0xD8DCEB);
                for j in 0..11 {
                    let j = j as f64;
                    let wide = 24.0 * open * (1.0 - (1.0 - j / 11.0).powi(2)).sqrt();
                    let y = fy - 33.0 + (j - 5.0) * (1.0 - 2.0 * out) * mix(1.5, 1.0, open.min(1.0)) + low + 2.0 * bang;
                    let mut k = -wide;
                    while k < wide {
                        let red = ((k / open + 24.0 + spin) / 8.0).floor().rem_euclid(2.0) == 1.0;
                        f.dot(px - d * 9.0 * open + k, y, if red { 0xE9685F } else { 0xFFE2D0 });
                        k += 1.0;
                    }
                }
                arm(f, fx + d * 19.0, fy + 22.0, px, fy + 15.0 + low * 0.5, coat);
            }
            Job::Camera => {
                let (px, y) = (fx + d * mix(29.0, 27.0, party), fy + 12.0 + down - 5.0 * hit + 5.0 * bang + (c * 2.4).sin());
                arm(f, fx + d * 18.0, fy + 22.0, px, y + 9.0, coat);
                f.rect(px - 9.0, y - 5.0, 18.0, 12.0, 0x14182C);
                f.rect(px - 8.0, y - 4.0, 16.0, 10.0, 0x4A5474);
                f.rect(px - 8.0, y - 4.0, 16.0, 2.0, 0xC9A06A);
                f.disc(px, y + 2.0, 4.0, 0x14182C);
                f.disc(px, y + 2.0, 2.5, 0x57A0FF);
                f.rect(px + d * 5.0 - 3.0, y - 10.0, 7.0, 5.0, 0xC9E4FF);
                // it takes one when it's struck, when they've landed, and at the end
                let snap = hit.max(bump(t, UP + 0.5, UP + 0.9)).max(bump(t, CHEER + 0.35, CHEER + 0.7));
                if snap > 0.3 {
                    f.spark(px + d * 5.0, y - 8.0, r(7.0 * snap), PURE);
                    f.disc(px + d * 5.0, y - 8.0, 3.0 * snap, PURE);
                }
                // a flat cap
                f.oval(fx, fy - 18.0, 19.0, 6.0, 0x7A6A4E);
                f.rect(fx + if d > 0.0 { 2.0 } else { -22.0 }, fy - 15.0, 20.0, 3.0, 0x4E4230);
            }
            Job::Clock => {
                let ring = (hit + bang + party).min(1.0);
                let (px, y) = (fx + d * 26.0 + 1.5 * ring * (c * 40.0).sin(), fy + 6.0 + down - 6.0 * ring);
                arm(f, fx + d * 18.0, fy + 22.0, px, y + 11.0, coat);
                for q in [-1.0, 1.0] {
                    f.disc(px + q * 6.0, y - 10.0 + ring * (c * 40.0 + q).sin(), 3.5, 0xFFC740);
                    f.line_by(px + q * 5.0, y + 7.0, px + q * 8.0, y + 11.0, 0x8A5A2E, 2.0);
                }
                f.disc(px, y, 9.5, 0xC9762E);
                f.disc(px, y, 7.5, 0xF1E7CC);
                f.line(px, y, px, y - 6.0, 0x3A2A40);
                let a = (t / CHEER).min(1.0) * TAU;
                f.line(px, y, px + a.sin() * 5.0, y - a.cos() * 5.0, 0xE9685F);
                // a woolly hat with a bobble
                f.with(|f| {
                    f.only(fx - 20.0, fy - 28.0, 40.0, 20.0);
                    f.disc(fx, fy - 9.0, 17.0, 0xE9685F);
                });
                f.rect(fx - 18.0, fy - 12.0, 36.0, 4.0, 0xFFE2D0);
                f.disc(fx, fy - 27.0, 3.0, 0xFFE2D0);
            }
        }
        if w.two && !w.low(i) {
            f.rect(a, b + 74.0, 80.0, 6.0, 0x33426E);
            f.rect(a, b + 74.0, 80.0, 1.0, BLUE);
        }
        from
    }
    /// A pair of glasses that catches the light now and then.
    fn glint(f: &mut Px, c: f64, n: f64, up: f64, (x, y): (f64, f64), d: f64) {
        let v = (c * 0.8 + n * 0.3).rem_euclid(1.0);
        if v < 0.3 && up >= 1.0 {
            f.spark(x + d * 6.0, y - 3.0, r(3.0 * (v / 0.3 * PI).sin()), PURE);
        }
    }
    /// The hole where it came down, and the smoke behind it.
    fn crater(m: &Now, w: &World, x: &mut Px, f: &mut Px, (ox, oy): (f64, f64)) {
        let (t, c, u) = (m.t, m.c, m.t - HIT);
        let (k, hot, mid) = (ease(u / 0.25), (1.0 - u * 0.28).max(0.25), ox + 40.0);
        if u < 0.8 {
            for i in 0..3 {
                let rad = cl(u / 0.8).powf(0.6) * (w.w * 0.55 + 20.0) - i as f64 * 3.0;
                if rad > 2.0 {
                    x.ring_by(mid, oy + 66.0, (rad, rad * if w.two || w.chat { 0.6 } else { 0.4 }), if i > 0 { 0x7FC4FF } else { PURE }, 2.0);
                }
            }
        }
        shine(x, mid, oy + 66.0, if w.chat { 60.0 } else { 39.0 } * hot, 0xF2803A);
        if k > 0.0 {
            x.oval(mid, oy + 70.0, 36.0 * k, 9.0 * k, 0x14101C);
            x.oval(mid, oy + 70.0, 30.0 * k, 7.0 * k, 0x262034);
            x.ring_by(mid, oy + 70.0, (35.0 * k, 8.5 * k), blend(0x6A2A2A, 0xFF9A4A, hot), 1.0);
        }
        for i in 0..22 {
            let a = rnd(i as f64) * TAU;
            if (c * 8.0 + i as f64 * 2.0).sin() > -0.3 {
                let to = if a < PI { &mut *f } else { &mut *x };
                to.rect(mid + a.cos() * 34.0 * k, oy + 70.0 + a.sin() * 8.0, 2.0, 1.0, 0xFFE08A);
            }
        }
        for i in 0..8 {
            let i = i as f64;
            let a = PI * (i + 0.5) / 4.0 + 0.1;
            let h = (5.0 + 2.0 * (c * 15.0 + i * 2.0).sin()) * (1.0 - u / 3.2).max(0.0) * k;
            if h > 1.0 && a.sin() < 0.2 {
                flame(x, mid + a.cos() * 35.0, oy + 70.0 + a.sin() * 8.5, h, 2.0);
            }
        }
        for i in 0..20 {
            let n = i as f64;
            let (side, q) = (if i % 2 == 1 { 1.0 } else { -1.0 }, (u * 0.45 + rnd(n)).rem_euclid(1.0));
            let k = (u * 3.0).min(1.0) * (1.0 - (t - 9.6) / 1.5).max(0.0) * (1.0 - q * 0.55);
            if k > 0.05 {
                x.disc(mid + side * (20.0 + 11.0 * rnd(n + 3.0) + 5.0 * q), oy + 72.0 - q * if w.chat { 100.0 } else { 62.0 }, k * (4.0 + 3.0 * rnd(n + 7.0)), if q > 0.5 { 0x39415F } else { 0x59617F });
            }
        }
    }
    /// It stands up in the smoke, and its glasses fly to it (from `from`).
    fn landed(m: &Now, w: &World, x: &mut Px, f: &mut Px, (cx, cy): (f64, f64), from: (f64, f64)) {
        let (t, c, u, n) = (m.t, m.c, m.t - HIT, w.n);
        let s = middle(n, w.chat);
        let ((ox, oy), k, hot) = (w.cells[s], ease(u / 0.25), (1.0 - u * 0.28).max(0.25));
        let mid = ox + 40.0;
        f.stamp(&jacket(0x3A3E55), cx, cy + 11.0);
        face(x, cx, cy, 32.0);
        f.stamp(&hair(if n == 1 { HAIR[0] } else { HAIR[(s + 1) % 6] }), cx, cy);
        for i in 0..70 {
            let a = i as f64 / 69.0 * PI;
            f.rect(mid + a.cos() * 35.0 * k, oy + 70.0 + a.sin() * 8.5 * k, 2.0, 2.0, if i % 7 < 2 { 0xFFE08A } else { blend(0x6A2A2A, 0xFF9A4A, hot) });
        }
        for (i, (a, b)) in [(8.0, 74.0), (18.0, 77.0), (62.0, 77.0), (72.0, 74.0), (30.0, 79.0)].into_iter().enumerate() {
            let h = (4.0 + 2.0 * (c * 17.0 + i as f64 * 3.0).sin()) * (1.0 - u / 3.4).max(0.0) * k;
            if h > 1.0 {
                flame(f, ox + a, oy + b, h, 1.6);
            }
        }
        let smoke = keys(t, &[(HIT + 0.02, 0.3), (HIT + 0.2, 1.0), (UP + 0.1, 1.0), (UP + 0.95, 0.0)]);
        if smoke > 0.0 {
            for i in 0..18 {
                let n = i as f64;
                let px = mid + (rnd(n) - 0.5) * (60.0 + 80.0 * (1.0 - smoke));
                f.disc(px, oy + 69.0 + rnd(n + 4.0) * 9.0 - 12.0 * (1.0 - smoke) * rnd(n + 6.0) + (c * 2.0 + n).sin(), (4.0 + 4.0 * rnd(n + 2.0)) * smoke, if i % 2 == 1 { 0x6E7698 } else { 0x59617F });
            }
        }
        f.burst(t, HIT, (mid, oy + 64.0), 50, 80.0, &[PURE, BLUE, 0xFFC46A], 1.0, 60.0, 5.0);
        if u < 0.12 && !w.chat {
            f.rect_a(ox, oy, 80.0, 80.0, 0xDDF0FF, 0.75 * (1.0 - u / 0.12));
        }
        if t > UP && t < THROW + 0.2 {
            let seed = (c * 9.0).floor();
            for q in [-1.0, 1.0] {
                if (c * 19.0 + q).sin() > -0.2 {
                    lightning(f, (cx + q * 20.0, cy + 22.0), (cx + q * (27.0 + 3.0 * rnd(seed)), cy + 6.0), q + 5.0 + seed, 5.0);
                }
            }
        }
        if t > THROW {
            let k = cl((t - THROW) / (WORN - THROW));
            if k >= 1.0 {
                f.stamp(&glasses(), cx, cy - 3.0 * bump(t, WORN, WORN + 0.22));
            } else {
                let y = if n == 1 { mix(from.1, cy, k * k) } else { mix(from.1, cy, k) - 34.0 * (PI * k).sin() };
                let big = mix(0.72, 1.0, k);
                tilt(f, mix(from.0, cx, k), y, (1.0 - ease(k)) * -TAU, (big, big), &glasses());
            }
            for (v, dx, dy, big) in [((t - WORN - 0.15) / 0.45, 13.0, -5.0, 6.0), ((t - 10.7) / 0.4, -6.0, -4.0, 5.0)] {
                if v > 0.0 && v < 1.0 {
                    f.spark(cx + dx, cy + dy, r(big * (PI * v).sin()), PURE);
                }
            }
        }
    }
    fn paint(m: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, n, s) = (m.t, m.c, w.n, middle(w.n, w.chat));
        let ((sa, sb), (bx, by), full) = (w.cells[s], mid[s], ball(w).2);
        let ((jx, jy), g, u) = (shake(t, n), grown(t, n), t - HIT);
        let (falling, solo) = (t < HIT, n == 1 && !w.chat);
        let rad = full * g + if g > 0.1 { 0.5 * (c * 9.0).sin() } else { 0.0 };
        let lit = if falling { cl((g - 0.2) / 0.65) * (0.86 + 0.14 * (c * 31.0).sin() * (c * 13.0).sin()) } else { (1.0 - u * 1.1).max(0.0) };
        for q in place(w).runs.iter() {
            x.rect(q.x + r(jx) - 3.0, q.y + r(jy) - 3.0, q.long, 1.0, if lit > 0.01 { blend(q.night, q.lit, lit) } else { q.night });
        }
        // a window or two that comes on to look
        if !solo {
            for (k, a) in strikes(n)[..4].iter().enumerate() {
                if t > a + 0.1 && (t > a + 0.45 || (t * 50.0).sin() > 0.0) {
                    let i = k as f64;
                    let (px, y) = (r(rnd((k + n) as f64) * (w.w - 24.0)) + 9.0, r(w.h / if w.two { 2.0 } else { 1.0 } * (0.24 + 0.12 * rnd(i + 5.0))));
                    x.rect(px, y, 6.0, 7.0, 0x141428);
                    x.rect(px + 1.0, y + 1.0, 4.0, 5.0, 0xE9A94A);
                    x.rect(px + if (c * 2.0 + i).sin() > 0.0 { 1.0 } else { 3.0 }, y + 3.0, 2.0, 3.0, 0x2A1C28);
                }
            }
        }
        if n == 1 {
            alone(m, w, x, f, lit);
        }
        // papers that go round it
        if t > 1.2 && t < HIT + 1.6 {
            for i in 0..if w.chat { 14 } else { 9 } {
                let i = i as f64;
                let (k, a) = (ease((t - 1.2 - i * 0.35) / 0.9), c * (1.5 + rnd(i)) + i * 1.9);
                let (far, out) = (mix(full + 12.0, rad + 6.0 + 6.0 * rnd(i + 3.0), k), if u > 0.0 { u * 46.0 } else { 0.0 });
                let y = mix(sb + 74.0, by + a.sin() * far * 0.8, k) + a.sin() * out + if u > 0.0 { u * u * 18.0 } else { 0.0 };
                let px = mix(sa + rnd(i) * 76.0, bx + a.cos() * far, k) + a.cos() * out;
                let to = if a.sin() > 0.0 { &mut *f } else { &mut *x };
                to.rect(px, y, (a * 2.0).cos().abs() * 3.0 + 1.0, 2.0, 0xE8E2D0);
            }
        }
        // the mark on the ground where it will come down
        if falling && g > 0.05 {
            let k = cl(g);
            let (y, wide) = if w.chat && n == 1 { (sb + 75.0, 50.0) } else { (sb + 73.0, 30.0) };
            let far = wide * k * if t > FALL { mix(1.0, 0.8, (t - FALL) / 0.6) } else { 1.0 };
            if w.chat {
                x.oval(sa + 40.0, y, far, 7.0 * k, 0x14101C);
            }
            x.ring_by(sa + 40.0, y, (far, if w.chat { 7.0 } else { 4.0 } * k), if (c * 21.0).sin() > -0.5 { 0x57A0FF } else { 0xBFE2FF }, 2.0);
        }
        if falling && rad > 2.0 {
            sphere(m, w, x, f, (bx, by), g, rad);
        }
        for (k, a) in strikes(n).iter().enumerate() {
            // (with seven or eight, they're gone before it may wait again)
            let long = if n > 6 { 0.36 } else { 0.6 };
            f.burst(t, *a, target(w, k, (bx, by)), 20, 44.0, &[PURE, BLUE, 0xFFE08A], long, 50.0, k as f64 * 17.0);
        }
        if !falling {
            crater(m, w, x, f, (sa, sb));
        }
        let mut from = (w.w / 2.0, -14.0);
        for i in others(w) {
            inside(w, i, x, f, |x, f| from = greeter(m, w, x, f, i, mid[i], bx, lit).unwrap_or(from));
        }
        if !falling {
            landed(m, w, x, f, (bx, by), from);
        }
        if t > CHEER {
            let (px, y, p, high) = if w.chat { (w.w / 2.0, r(w.h * 0.16), letters(w), 8.0) } else { (sa + 40.0, sb + 4.0, 1.0, 3.0) };
            f.words("RIGHT ON TIME", px, y, p, 0xCFE6FF, Some(0x0C1024), drop_in(t, CHEER, high));
            let y = if w.chat { y + 7.0 * p } else { y + 7.0 };
            f.words(m.new(), px, y, p, 0xFFE08A, Some(0x0C1024), drop_in(t, CHEER + 0.4, high));
        }
    }
}
pub use arrival::{SCENE as ARRIVAL, TALE as ARRIVAL_TALE};

// -------------------------------------------------------------------------- machine vision ---

mod vision {
    use super::*;
    /// The first thing is held up; they've all been seen; the biscuit comes, is found, is bitten twice, shared out and eaten.
    const FIRST: f64 = 1.05;
    const SEEN: f64 = 6.05;
    const BISCUIT: f64 = 6.15;
    const FOUND: f64 = 6.95;
    const BITES: [f64; 2] = [8.4, 8.9];
    const SHARE: f64 = 8.95;
    const EAT: f64 = 9.85;
    const CHEER: f64 = 10.05;
    const END: f64 = 11.3;
    const REST: f64 = 6.72;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits with each thing held up, just before its name is known, and then with the biscuit not quite in the finder)
    pub const SCENE: Scene = Scene {
        name: "Machine Vision", cells, few: 1, many: 8, best: 4, len: 11.9, win: (CHEER + 0.05) as f32,
        gates: |n| gates(&named(n), 0.07), rest: REST as f32, bar: (0.2, 7.4),
        label: "SCANNED", lab: SHADES[5], col: |_, _| 0xE8402E, num: WHITE,
        script: |t, n| quarters(t as f64, &named(n)) as f32,
        view: |t, n| {
            let k = ((t as f64 - FIRST) / step(n)).floor().max(0.0) as usize;
            cells(n)[plan(n).get(k).map_or(n - 1, |q| q.who)].0 as f32
        },
        draw: |p, a| show(p, a, &TALE), sound,
    };
    /// All it sees is red.
    const SHADES: [C; 6] = [0x1E0206, 0x4A0810, 0x86121A, 0xC42A2A, 0xFF5A48, 0xFFC0A8];
    const CRUST: C = 0xE8806A;
    const TOP: C = 0xFFB498;
    const CRUMBS: [C; 3] = [TOP, CRUST, PURE];
    const HOLLOW: C = 0x160205;
    const NAMES: [&str; 7] = ["MUG: EMPTY", "PLANT: THIRSTY", "CAT: BOSS", "LAMP: BRIGHT", "KEYS: FOUND", "BOOK: LATE", "CLOCK: SLOW"];
    const MUG: usize = 0;
    const PLANT: usize = 1;
    const CAT: usize = 2;
    const LAMP: usize = 3;
    const KEYS: usize = 4;

    /// One thing that's held up: who by, the how manyeth it is, when, and which. `last`: they keep it up till there's a biscuit.
    #[derive(Clone, Copy)]
    struct Shown {
        who: usize,
        k: usize,
        t: f64,
        what: usize,
        last: bool,
    }
    /// Five things, or as many as it takes for everyone to have shown one; and how long each has (s).
    fn things(n: usize) -> usize {
        (n - 1).max(5)
    }
    fn step(n: usize) -> f64 {
        (SEEN - FIRST) / things(n) as f64
    }
    fn plan(n: usize) -> Vec<Shown> {
        let (m, all) = ((n - 1).max(1), things(n));
        // (everybody's last one is their own, and what's left goes before those)
        let mut spare = (0..NAMES.len()).filter(|z| n == 1 || *z >= m.min(all));
        (0..all).map(|k| {
            let (who, last) = (k % m, n > 1 && k + m >= all);
            Shown { who, k, t: FIRST + k as f64 * step(n), what: if last { who } else { spare.next().unwrap_or(k) }, last }
        }).collect()
    }
    fn named(n: usize) -> Vec<f64> {
        plan(n).iter().map(|q| q.t + 0.5 * step(n)).chain([FOUND]).collect()
    }
    /// What this one is showing, or showed last.
    fn showing(l: &[Shown], i: usize, t: f64) -> Option<Shown> {
        l.iter().rfind(|q| q.who == i && t >= q.t - 0.02).copied()
    }
    /// How far up it is.
    fn raised(q: &Shown, n: usize, t: f64) -> f64 {
        let one = step(n);
        let down = if q.last { SHARE - 0.35 + 0.05 * q.who as f64 } else { q.t + ((n - 1).max(1) as f64 - 0.26) * one };
        keys(t, &[(q.t, 0.0), (q.t + 0.28 * one, 1.12), (q.t + 0.4 * one, 1.0), (down, 1.0), (down + 0.24, 0.0)])
    }
    /// Which way Companion `i` looks: at whoever is showing something, then at the biscuit.
    fn look(i: usize, w: &World, l: &[Shown], t: f64) -> (f64, f64) {
        let to = |k: i32| {
            let who = if k < 0 { i } else { l.get(k as usize).map_or(w.n - 1, |q| q.who) };
            if who == i {
                return (0.0, 1.6);
            }
            let (x, y) = (w.cells[who].0 - w.cells[i].0, w.cells[who].1 - w.cells[i].1);
            let d = x.hypot(y);
            (2.6 * x / d, 1.8 * y / d + 0.3)
        };
        let (one, all) = (step(w.n), l.len() as i32);
        let k = if t < FIRST { -1 } else { (((t - FIRST) / one).floor() as i32).min(all) };
        let e = if k < 0 { 1.0 } else if k >= all { ease((t - SEEN) / 0.4) } else { ease(((t - FIRST) / one - k as f64) / 0.4) };
        let ((ax, ay), (bx, by)) = (to(k - 1), to(k));
        let s = ease((t - 0.6) / 0.5) * (1.0 - ease((t - CHEER) / 0.3));
        (mix(ax, bx, e) * s, mix(ay, by, e) * s)
    }
    /// A wobble after every bite.
    fn wobble(t: f64, much: f64, quick: f64, rate: f64) -> f64 {
        BITES.iter().map(|a| jolt(t, *a, much, rate) * ((t - a) * quick).sin()).sum()
    }
    fn sound(b: &mut Beat, n: usize) {
        let mut s: Notes = vec![(500.0, 300.0, 1200.0, 350.0, 0.08, Sine)];
        for i in 0..9 {
            let ms = 800.0 + i as f64 * 750.0;
            s.extend([(ms, 82.0, 82.0, 260.0, 0.09, Sine), (ms + 375.0, 62.0, 62.0, 200.0, 0.07, Sine)]);
        }
        for q in plan(n) {
            let (ms, one) = (q.t * 1000.0, step(n));
            s.extend((0..4).map(|j| j as f64).map(|j| (ms + (100.0 + j * 70.0) * one, 900.0 + j * 90.0, 900.0 + j * 90.0, 28.0, 0.06, Square)));
            s.extend([(ms + 420.0 * one, 1319.0, 1319.0, 60.0, 0.12, Square), (ms + 490.0 * one, 1760.0, 1760.0, 100.0, 0.12, Square)]);
            s.extend((0..5).map(|j| (ms + (600.0 + j as f64 * 42.0) * one, 2400.0, 2400.0, 14.0, 0.05, Square)));
        }
        s.push((BISCUIT * 1000.0, 220.0, 900.0, 420.0, 0.12, Sine));
        s.extend([6500.0, 6650.0, 6770.0, 6860.0].map(|ms| (ms, 1568.0, 1568.0, 40.0, 0.12, Square)));
        s.extend([(FOUND * 1000.0, 2093.0, 2093.0, 320.0, 0.16, Square), (FOUND * 1000.0, 120.0, 60.0, 260.0, 0.26, Sine), (9000.0, 600.0, 1600.0, 380.0, 0.08, Sine)]);
        for a in BITES {
            s.extend((0..3).map(|j| j as f64).map(|j| (a * 1000.0 + j * 55.0, 2600.0 - j * 500.0, 500.0, 60.0, 0.28 - 0.06 * j, Hiss)));
        }
        s.extend((0..4).map(|j| j as f64).map(|j| (EAT * 1000.0 + j * 60.0, 2400.0 - j * 300.0, 500.0, 50.0, 0.18 - 0.03 * j, Hiss)));
        put(b, s);
    }
    fn eyes(m: &Now, w: &World, i: usize) -> Pair {
        let (n, t, mut e) = (w.n, m.t, EYES);
        let on = on(t, END);
        if on <= 0.0 {
            return e;
        }
        let (l, last, id) = (plan(n), i + 1 == n, i as f64);
        let (lx, ly) = look(i, w, &l, t);
        e.col = Some((0xFFE6DC, on));
        let (mut z, mut y) = (if w.chat { 0.52 } else { 0.54 }, if !w.chat { -14.0 } else if n == 1 { 30.0 } else { 10.0 });
        let over = w.cells[n - 1].0 - w.cells[i].0;
        let lean = if w.chat || over == 0.0 { 0.0 } else { 8.0 * over.signum() };
        if last {
            let k = keys(t, &[(FOUND - 0.12, 0.0), (FOUND + 0.12, 1.06), (FOUND + 0.3, 1.0), (8.2, 1.0), (8.4, 0.4)]);
            y += 4.0 * k;
            z *= 1.0 + 0.08 * k;
        } else {
            z *= 1.0 + 0.06 * bump(t, FOUND, FOUND + 0.8);
        }
        e.size = mix(1.0, z, on);
        let idle = (t * 2.0 + id * 1.3).sin() * 1.4 * keys(t, &[(0.7, 0.0), (1.2, 1.0)]);
        e.x = on * (lx * SQ + if last { 0.0 } else { lean * keys(t, &[(FOUND - 0.4, 0.0), (FOUND, 1.0), (CHEER - 0.2, 1.0), (CHEER, 0.0)]) });
        e.y = on * (y + ly * SQ * if t < FOUND { 1.0 } else { keys(t, &[(FOUND - 0.01, 1.0), (FOUND + 0.4, 0.2)]) } + idle);
        let mut o = 1.0;
        if let Some(q) = showing(&l, i, t) {
            let v = (t - q.t) / step(n);
            e.y += on * 5.0 * bump(v, 0.05, 0.42);
            match q.what {
                MUG => e.x += on * 4.0 * ((v - 0.6).max(0.0) * 9.0).sin() * hill(v, 0.6, 1.1),
                CAT => e.y -= on * 6.0 * bump(v, 0.66, 0.95),
                LAMP => o *= 1.0 - 0.55 * bump(v, 0.62, 1.0),
                _ => {}
            }
        }
        if last {
            for a in BITES {
                e.y += on * if w.chat { 4.0 } else { 9.0 } * bump(t, a - 0.18, a + 0.22);
                o *= 1.0 - 0.8 * bump(t, a - 0.15, a + 0.25);
            }
        } else {
            e.y -= on * 6.0 * bump(t, SHARE + 0.1, SHARE + 0.55 + 0.05 * id);
        }
        for j in [0.0, 0.22] {
            let chew = bump(t, EAT - 0.02 + j, EAT + 0.2 + j);
            o *= 1.0 - 0.6 * chew;
            e.y += on * 4.0 * chew;
        }
        e.open = mix(1.0, o, on);
        e.blink(t, 0.75 + id * 0.06);
        e.blink(t, 7.6 + id * 0.07);
        e.joyful(t, CHEER + 0.2 + 0.07 * id, END - 0.35, 7.0);
        e
    }

    // ---- what it's drawn with

    fn biscuit(bites: usize) -> Rc<Pic> {
        pic(&format!("machine biscuit {bites}"), 30, 28, (15.0, 13.0), |x| {
            x.oval(0.0, 1.0, 13.0, 11.0, SHADES[2]);
            x.oval(0.0, 0.0, 12.5, 10.5, CRUST);
            x.oval(-1.0, -1.0, 10.5, 8.5, TOP);
            for (a, b) in [(-6.0, -4.0), (2.0, -7.0), (6.0, -1.0), (-2.0, 1.0), (-8.0, 3.0), (4.0, 5.0), (-1.0, 6.0)] {
                x.rect(a - 1.0, b - 1.0, 3.0, 3.0, SHADES[1]);
                x.dot(a - 1.0, b - 1.0, SHADES[3]);
            }
            for (a, b) in [(9.0, -10.0), (-1.0, -10.0)].into_iter().take(bites) {
                for (i, j) in (-8..9).flat_map(|j| (-8..9).map(move |i| (i as f64, j as f64))) {
                    if i.hypot(j) < 6.0 + 1.2 * (j.atan2(i) * 7.0).sin() {
                        x.clear(a + i, b + j, 1.0, 1.0);
                    }
                }
            }
        })
    }
    fn small_biscuit(f: &mut Px, x: f64, y: f64) {
        f.oval(x, y, 6.0, 5.0, CRUST);
        f.oval(x - 1.0, y - 1.0, 4.5, 3.6, TOP);
    }
    /// Something from the desk. `nap`: the cat has its eyes shut.
    fn thing(what: usize, nap: bool) -> Rc<Pic> {
        const R: [C; 6] = SHADES;
        pic(&format!("machine thing {what} {nap}"), 60, 60, (30.0, 30.0), |f| match what {
            MUG => {
                f.rect(-9.0, -9.0, 15.0, 18.0, R[4]);
                f.rect(-9.0, -9.0, 3.0, 18.0, R[5]);
                f.oval(-1.5, -9.0, 7.5, 2.0, R[0]);
                f.ring_by(-1.5, -9.0, (7.5, 2.0), R[5], 1.0);
                f.ring_by(8.0, 0.0, (4.0, 5.0), R[4], 2.0);
            }
            PLANT => {
                shape(f, &[(-8.0, 1.0), (8.0, 1.0), (6.0, 11.0), (-6.0, 11.0)], R[3]);
                f.rect(-9.0, -1.0, 18.0, 3.0, R[4]);
                for (a, b) in [(-10.0, -6.0), (-5.0, -11.0), (1.0, -13.0), (6.0, -10.0), (11.0, -5.0)] {
                    f.line_by(0.0, -1.0, a, b, R[5], 2.0);
                    f.disc(a, b, 2.5, R[4]);
                }
            }
            CAT => {
                f.oval(0.0, 6.0, 9.0, 7.0, R[0]);
                cat(f, 0.0, -4.0, R[0], R[5], true);
                for q in [-1.0, 1.0] {
                    f.line(q * 6.0, -3.0, q * 11.0, -4.0, R[4]);
                }
                f.ring_by(0.0, 6.0, (9.0, 7.0), R[3], 1.0);
                if nap {
                    f.rect(-4.0, -6.0, 8.0, 3.0, R[0]);
                }
            }
            LAMP => {
                shape(f, &[(-6.0, -12.0), (6.0, -12.0), (11.0, -1.0), (-11.0, -1.0)], R[5]);
                f.rect(-1.0, -1.0, 2.0, 10.0, R[4]);
                f.rect(-7.0, 8.0, 14.0, 3.0, R[3]);
                f.rect(-11.0, -1.0, 22.0, 1.0, PURE);
            }
            KEYS => {
                f.ring_by(0.0, -5.0, (6.0, 6.0), R[5], 2.0);
                for (a, b) in [(-6.0, 10.0), (1.0, 12.0), (7.0, 9.0)] {
                    f.line_by(0.0, 0.0, a, b, R[4], 2.0);
                    f.rect(a, b - 3.0, 3.0, 1.0, R[5]);
                    f.rect(a, b, 3.0, 1.0, R[5]);
                }
            }
            5 => {
                f.rect(-11.0, -10.0, 22.0, 19.0, R[4]);
                f.rect(-11.0, -10.0, 3.0, 19.0, R[5]);
                f.rect(-6.0, -6.0, 14.0, 2.0, R[1]);
                f.rect(-6.0, -2.0, 10.0, 1.0, R[1]);
                f.rect(-9.0, 7.0, 20.0, 2.0, PURE);
            }
            _ => {
                for q in [-1.0, 1.0] {
                    f.disc(q * 6.0, -10.0, 3.5, R[5]);
                    f.line_by(q * 5.0, 8.0, q * 8.0, 11.0, R[3], 2.0);
                }
                f.disc(0.0, 0.0, 10.5, R[4]);
                f.disc(0.0, 0.0, 8.0, R[5]);
                f.line_by(0.0, 0.0, 0.0, -6.0, R[1], 2.0);
                f.line_by(0.0, 0.0, 4.0, 2.0, R[1], 2.0);
            }
        })
    }
    /// It, moving in its own way at `v` (0 to 1) of its time, `z` times as big.
    fn draw_thing(f: &mut Px, c: f64, q: &Shown, v: f64, (x, y): (f64, f64), z: f64) {
        let mut a = 0.05 * (c * 3.0 + q.who as f64).sin();
        let mut squash = 1.0;
        match q.what {
            MUG => a += 2.5 * hill(v, 0.52, 1.12),
            PLANT => {
                squash = 1.0 - 0.16 * hill(v, 0.55, 1.1);
                a += 0.18 * (v * 8.0).sin() * hill(v, 0.5, 1.2);
            }
            CAT => a += 0.1 * (c * 4.0).sin(),
            KEYS => a += 0.45 * (v * 17.0).sin() * hill(v, 0.4, 1.15),
            LAMP if v > 0.6 && v < 1.3 && (v * 40.0).sin() > -0.6 => shine(f, x, y, 24.0 * z, SHADES[5]),
            // (the clock's bells ring)
            6 => a += 0.2 * (v * 50.0).sin() * hill(v, 0.5, 1.1),
            _ => {}
        }
        tilt(f, x, y, a, (z, z * squash), &thing(q.what, q.what == CAT && (c * 2.7).sin() > 0.86));
        match q.what {
            // the last drop, a paw, a leaf
            MUG if v > 0.8 && v < 1.2 => f.rect(x + 2.0 * z, y + (10.0 + 270.0 * (v - 0.8) * (v - 0.8)) * z, 2.0 * z, 2.0 * z, SHADES[5]),
            CAT => {
                let s = hill(v, 0.64, 0.96);
                if s > 0.05 {
                    f.line_by(x + 5.0 * z, y + 2.0 * z, x + (5.0 + 15.0 * s) * z, y + (2.0 - 9.0 * s) * z, SHADES[0], 3.0 * z);
                }
            }
            PLANT if v > 0.7 => f.rect(x + (8.0 + 3.0 * (v * 7.0).sin()) * z, (y + 40.0 * z).min(y + (-8.0 + 26.0 * (v - 0.7)) * z), 3.0 * z, z, SHADES[4]),
            _ => {}
        }
    }
    /// The finder: four corners.
    fn finder(f: &mut Px, x: f64, y: f64, w: f64, h: f64, c: C) {
        let (x, y) = (r(x), r(y));
        for (a, b) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            f.rect(x + a * (w - 5.0), y + b * (h - 1.0), 5.0, 1.0, c);
            f.rect(x + a * (w - 1.0), y + b * (h - 5.0), 1.0, 5.0, c);
        }
    }
    /// What's on its head: `sway` shakes it.
    fn aerial(x: &mut Px, kind: usize, (cx, cy): (f64, f64), sway: f64, c: f64, light: C) {
        let (arm, bright) = (SHADES[3], SHADES[4]);
        match kind {
            0 => {
                x.line_by(cx, cy - 10.0, cx + sway, cy - 15.0, arm, 2.0);
                x.disc(cx + sway, cy - 16.0, 2.0, light);
            }
            1 => {
                for q in [-1.0, 1.0] {
                    x.line_by(cx + q * 8.0, cy - 10.0, cx + q * 10.0 + sway, cy - 15.0, arm, 2.0);
                    x.disc(cx + q * 10.0 + sway, cy - 15.0, 1.6, light);
                }
            }
            2 => {
                let h = 1.2 * sway.abs();
                x.rect(cx - 9.0, cy - 14.0 - h, 18.0, 4.0 + h, arm);
                x.rect(cx - 9.0, cy - 14.0 - h, 18.0, 1.0, light);
            }
            // a dish that looks round, a propeller, a spring, and a funnel that puffs
            3 => {
                let turn = (c * 1.6).sin();
                x.rect(cx - 1.0, cy - 13.0, 2.0, 4.0, arm);
                x.oval(cx, cy - 16.0, 3.0 + 6.0 * turn.abs(), 3.5, bright);
                x.oval(cx, cy - 16.0, 1.5 + 4.5 * turn.abs(), 2.4, SHADES[2]);
                x.disc(cx + turn * 5.0, cy - 17.0, 1.2, light);
            }
            4 => {
                x.rect(cx - 5.0, cy - 12.0, 10.0, 3.0, arm);
                x.rect(cx - 1.0, cy - 17.0, 2.0, 5.0, bright);
                let wide = 3.0 + 8.0 * (c * 11.0).cos().abs();
                x.rect(cx - wide, cy - 18.0, 2.0 * wide, 2.0, light);
            }
            5 => {
                for j in 0..4 {
                    let j = j as f64;
                    x.rect(cx - 3.0 + sway * j * 0.3, cy - 11.0 - j * 2.0, 6.0, 1.0, bright);
                }
                x.disc(cx + sway * 1.3, cy - 19.0, 2.6, light);
            }
            _ => {
                x.rect(cx - 5.0, cy - 17.0, 7.0, 8.0, arm);
                x.rect(cx - 6.0, cy - 18.0, 9.0, 2.0, bright);
                for j in 0..3 {
                    let q = (c * 0.8 + j as f64 / 3.0).rem_euclid(1.0);
                    x.disc(cx - 1.0 + 5.0 * q, cy - 20.0 - 9.0 * q, 1.0 + 2.0 * q, SHADES[3]);
                }
            }
        }
    }
    fn hand(f: &mut Px, x: f64, y: f64, rad: f64) {
        f.disc(x, y, rad, HOLLOW);
        f.ring(x, y, rad, SHADES[3]);
    }

    // ---- the story

    /// Whether what has just been found shows yet: it flickers first.
    fn flickers(v: f64) -> bool {
        v > 0.42 || v > 0.12 && (v * 70.0).sin() > -0.4
    }
    /// The middle of what Companion `i` holds up: in the chat box everything is up in the sky.
    fn held(w: &World, i: usize) -> (f64, f64) {
        if w.chat { (w.w / 2.0, w.h * 0.34) } else { (w.cells[i].0 + 40.0, w.cells[i].1 + 54.0) }
    }
    /// The sky of the chat box: whatever is held up is there as well, and very big.
    fn sky(m: &Now, w: &World, x: &mut Px, f: &mut Px, l: &[Shown], mid: &[(f64, f64)], from: (f64, f64)) {
        let (t, c, n, big) = (m.t, m.c, w.n, held(w, 0));
        let (z, p) = (if n == 1 { 2.4 } else { (3.6 * w.w / 240.0).clamp(3.6, 7.0) }, letters(w));
        let (wide, high) = (r(34.0 * z), r(30.0 * z));
        let frame = |f: &mut Px, m: f64, c: C| finder(f, big.0 - wide / 2.0 - m, big.1 - high / 2.0 - m, wide + 2.0 * m, high + 2.0 * m, c);
        let one = step(n);
        if let Some(q) = l.iter().rfind(|q| t >= q.t).filter(|_| t < SEEN) {
            let v = (t - q.t) / one;
            let k = keys(v, &[(0.02, 0.0), (0.32, 1.08), (0.42, 1.0), (0.8, 1.0), (0.99, 0.0)]);
            let (hx, hy) = (mid[q.who].0, mid[q.who].1 + 22.0);
            if k > 0.04 {
                let to = (if v < 0.5 { mix(hx, from.0, k.min(1.0)) } else { big.0 }, mix(hy, big.1, k.min(1.0)) + if v > 0.5 { (1.0 - k) * -8.0 } else { 0.0 });
                draw_thing(x, c, q, v, to, z * k.max(0.1));
            }
            if v > 0.1 && v < 0.9 {
                let knock = if q.what == CAT { 3.0 * hill(v, 0.7, 1.0) } else { 0.0 };
                frame(f, (1.0 - ease((v - 0.1) / 0.35)) * 18.0 + knock, if v > 0.45 { PURE } else { SHADES[5] });
            }
            let s = NAMES[q.what];
            let p = if w.w >= 200.0 { p } else if s.len() < 13 { 2.0 } else { 1.0 };
            typed(f, s, (w.w / 2.0, 4.0), p, PURE, SHADES[0], if v < 0.97 { (v - 0.45) * 30.0 } else { 0.0 });
        }
        let up = keys(t, &[(BISCUIT, 0.0), (BISCUIT + 0.45, 1.1), (BISCUIT + 0.6, 1.0)]);
        let out = keys(t, &[(EAT - 0.35, 0.0), (EAT, 1.0)]);
        if up > 0.02 && out < 1.0 {
            let s = z * up * (1.0 - 0.72 * out);
            let (hx, hy) = (mid[n - 1].0, mid[n - 1].1 + 22.0);
            let k = up.min(1.0) * (1.0 - out);
            let bites = BITES.iter().filter(|a| t > **a).count();
            tilt(x, mix(hx, from.0, k), mix(hy, big.1, k) + 1.5 * (c * 2.4).sin(), wobble(t, 0.12, 22.0, 6.0) + 0.04 * (c * 1.7).sin(), (s, s), &biscuit(bites));
        }
        if t > 6.45 && t < BITES[0] && flickers(t - FOUND + 0.42) {
            frame(f, (1.0 - ease((t - 6.45) / 0.45)) * 22.0, PURE);
            let long = (big.0 - wide / 2.0 - 3.0) * ease((t - FOUND) / 0.25);
            f.rect(0.0, big.1, long, 1.0, SHADES[5]);
            f.rect(w.w - long, big.1, long, 1.0, SHADES[5]);
        }
        if t < BITES[1] {
            typed(f, "TARGET FOUND", (w.w / 2.0, 4.0), p, PURE, SHADES[0], (t - FOUND) * 30.0);
            if n == 1 {
                typed(f, "YUM", (16.0, big.1 - 14.0), 2.0, SHADES[5], SHADES[0], (t - FOUND - 0.3) * 20.0);
                let far = if t < FOUND + 0.1 { "3 M" } else if t < FOUND + 0.3 { "2 M" } else { "1 M" };
                typed(f, far, (w.w - 16.0, big.1 - 14.0), 2.0, SHADES[5], SHADES[0], (t - FOUND + 0.1) * 30.0);
            }
        }
        for (i, a) in BITES.iter().enumerate() {
            let i = i as f64;
            f.burst(t, *a, (big.0 + (6.0 - i * 8.0) * z, big.1 - 9.0 * z), 34, 50.0 * z / 2.4, &CRUMBS, 1.0, 90.0, i * 23.0);
        }
    }
    /// One of them, with what's in its hands and what's written round it.
    fn robot(m: &Now, w: &World, x: &mut Px, f: &mut Px, l: &[Shown], i: usize, (px, py): (f64, f64)) {
        let (t, c, n, id, last) = (m.t, m.c, w.n, i as f64, i + 1 == w.n);
        let ((a, b), (lx, ly), one) = (w.cells[i], look(i, w, l, t), step(n));
        let (cx, cy, mid) = (px - lx * 0.55, py - ly * 0.55, a + 40.0);
        let hands = if !w.chat { b + 54.0 } else if n == 1 { b + 68.0 } else { b + 58.0 };
        let q = showing(l, i, t);
        let v = q.map_or(0.0, |q| (t - q.t) / one);
        let busy = q.is_some() && v < 1.0;
        let sway = 2.2 * (c * 11.0 + id).sin() * (bump(t, FOUND - 0.1, FOUND + 1.0) + if busy { 0.5 * hill(v, 0.3, 1.0) } else { 0.0 } + keys(t, &[(CHEER, 0.0), (CHEER + 0.3, 0.8)]));
        x.stamp(&jacket(if last { 0x6E0C14 } else { 0x5A0A12 }), cx, cy + 11.0);
        for j in 0..21 {
            let j = j as f64;
            let wide = 38.0 * if j < 15.0 { 1.0 } else { 1.0 - 0.09 * (j - 14.0) };
            x.rect(cx - wide / 2.0, cy - 9.0 + j, wide, 1.0, if j < 3.0 { 0x0A0102 } else { HOLLOW });
        }
        for q in [-1.0, 1.0] {
            x.rect(cx + q * 21.0 - 2.0, cy - 4.0, 4.0, 9.0, SHADES[3]);
            x.rect(cx + q * 21.0 - 2.0, cy - 4.0, 1.0, 9.0, SHADES[4]);
        }
        // (with seven or eight, one of its own for everyone: the one with the biscuit has two)
        let kind = if n < 7 { i % 3 } else if last { 1 } else { [0, 2, 3, 4, 5, 6, 7][i] };
        if kind == 7 {
            aerial(x, 0, (cx - 6.0, cy + 1.0), sway, c, SHADES[5]);
            aerial(x, 0, (cx + 6.0, cy + 1.0), -sway, c, SHADES[5]);
            aerial(x, 0, (cx, cy - 2.0), sway, c, PURE);
        } else {
            aerial(x, kind, (cx, cy), sway, c, if (c * 9.0 + id).sin() > 0.0 { SHADES[5] } else { SHADES[4] });
        }
        if w.chat && n == 1 {
            let lift = keys(t, &[(FIRST - 0.3, 0.0), (FIRST + 0.1, 1.0)]);
            for q in [-1.0, 1.0] {
                let hx = cx + q * (30.0 + 1.5 * (c * 2.6 + q).sin());
                let hy = cy + mix(30.0, 1.0, lift) + 3.0 * (c * 3.0 + q).sin() - if busy { 5.0 * bump(v, 0.1, 0.6) } else { 0.0 } - 4.0 * keys(t, &[(CHEER, 0.0), (CHEER + 0.3, 1.0)]) * ((t - CHEER) * 7.0).sin().abs();
                x.line_by(cx + q * 18.0, cy + 26.0, hx, hy + 1.0, SHADES[2], 5.0);
                hand(f, hx, hy, 3.4);
            }
            f.burst(t, EAT, (cx, cy + 14.0), 16, 30.0, &CRUMBS, 0.6, 70.0, 9.0);
            return;
        }
        // what's in its hands: something from the desk, the biscuit, or its share of that
        let got = SHARE + 0.02 + 0.05 * id;
        let own = q.filter(|_| !(last && t > BISCUIT - 0.05) && (last || t <= got));
        let (up, whole, share) = if let Some(q) = &own {
            (raised(q, n, t), false, false)
        } else if last && t >= BISCUIT - 0.05 {
            (keys(t, &[(BISCUIT, 0.0), (BISCUIT + 0.38, 1.12), (BISCUIT + 0.55, 1.0)]), true, false)
        } else if !last && t > got {
            (keys(t, &[(got, 0.0), (got + 0.33, 1.0)]), false, true)
        } else {
            (0.0, false, false)
        };
        let lift = if last {
            5.0 * keys(t, &[(8.2, 0.0), (8.4, 1.0)]) + BITES.iter().map(|z| 4.0 * bump(t, z - 0.16, z + 0.12)).sum::<f64>()
        } else if share {
            6.0 * keys(t, &[(EAT - 0.2, 0.0), (EAT, 1.0), (EAT + 0.5, 1.0), (EAT + 0.7, 0.0)])
        } else {
            0.0
        };
        let y = hands + 38.0 * (1.0 - up) - lift + 0.8 * (c * 2.6 + id).sin();
        if up > 0.0 {
            for q in [-1.0, 1.0] {
                x.line_by(cx + q * 19.0, cy + 26.0, mid + q * 13.0, y + 5.0, SHADES[2], 5.0);
            }
            if whole {
                tilt(f, mid, y, wobble(t, 0.16, 24.0, 7.0), (1.0, 1.0), &biscuit(BITES.iter().filter(|a| t > **a).count()));
            } else if let Some(q) = &own {
                draw_thing(f, c, q, v, (mid, y), 1.0);
            } else if t >= SHARE + 0.05 * id + 0.5 && t < EAT {
                small_biscuit(f, mid, y + 1.0);
                f.rect(mid - 2.0, y - 1.0, 2.0, 2.0, SHADES[1]);
                f.rect(mid + 2.0, y + 1.0, 2.0, 2.0, SHADES[1]);
            }
            for q in [-1.0, 1.0] {
                hand(f, mid + q * 13.0, y + 6.0, 3.0);
            }
        }
        if last && n > 1 && t < BISCUIT + 0.3 {
            // nothing to show yet: the finder hunts over it
            if t > 0.9 {
                finder(f, a + 22.0 + 9.0 * (c * 1.7).sin(), b + if w.chat { 46.0 } else { 42.0 } + 7.0 * (c * 2.3 + 1.0).sin(), 36.0, 26.0, SHADES[4]);
            }
            if !w.chat {
                let dots = &"SCANNING..."[..9 + (c * 3.0).floor().rem_euclid(3.0) as usize];
                typed(f, dots, (a + 22.0, b + 3.0), 1.0, SHADES[5], SHADES[0], (t - 0.7) * 20.0);
            }
        }
        if last {
            for (j, z) in BITES.iter().enumerate() {
                let j = j as f64;
                f.burst(t, *z, (a + 46.0 - j * 8.0, y - 8.0), 20, 34.0, &CRUMBS, 0.8, 80.0, j * 23.0);
            }
        }
        if share {
            f.burst(t, EAT, (mid, y - 3.0), 18, 32.0, &CRUMBS, 0.7, 80.0, id * 7.0);
        }
        label(m, w, f, i, own.as_ref(), up, whole, share, v, y);
        if n == 1 && t > 9.3 {
            cat(f, a + 69.0, b + 84.0 - 14.0 * keys(t, &[(9.3, 0.0), (9.6, 1.0)]), SHADES[0], SHADES[5], (c * 3.0).sin() > -0.9);
            let u = (t - 9.6) / 0.4;
            if u > 0.0 && u < 1.0 {
                f.rect(mix(a + 46.0, a + 69.0, u), mix(y - 4.0, b + 68.0, u) - 12.0 * (PI * u).sin(), 3.0, 3.0, TOP);
            }
        }
        if !w.chat && t > CHEER {
            f.words("YUM CONFIRMED", mid, b + 3.0, 1.0, PURE, Some(SHADES[0]), drop_in(t, CHEER + 0.05 * (n - 1 - i) as f64, 3.0));
            if last {
                f.words(m.new(), mid, b + 72.0, 1.0, PURE, Some(SHADES[0]), drop_in(t, CHEER + 0.4, 3.0));
            }
        }
        if w.two && !w.low(i) {
            f.rect(a, b + 79.0, 80.0, 1.0, SHADES[4]);
        }
    }
    /// The finder on what's held, and its name.
    #[allow(clippy::too_many_arguments)]
    fn label(m: &Now, w: &World, f: &mut Px, i: usize, own: Option<&Shown>, up: f64, whole: bool, share: bool, v: f64, y: f64) {
        let (t, c, dim) = (m.t, m.c, SHADES[0]);
        let (a, b) = w.cells[i];
        let (mid, foot) = (a + 40.0, b + if w.chat { 75.0 } else { 73.0 });
        let square = |f: &mut Px, m: f64, knock: f64, c: C| finder(f, a + 22.0 - m + knock, y - 15.0 - m - knock, 36.0 + 2.0 * m, 29.0 + 2.0 * m, c);
        if let Some(q) = own {
            if up > 0.3 {
                let knock = if q.what == CAT { 4.0 * hill(v, 0.74, 1.1) } else { 0.0 };
                if v > 0.1 && (!(0.42..=0.62).contains(&v) || (v * 60.0).sin() > 0.0) {
                    square(f, (1.0 - ease((v - 0.1) / 0.34)) * 16.0, knock, if v > 0.42 && v < 0.95 { PURE } else { SHADES[5] });
                }
                let s = NAMES[q.what];
                let s = if w.chat { s.split(':').next().unwrap_or(s) } else { s };
                typed(f, s, (mid, foot), 1.0, PURE, dim, if up > 0.97 { (v - 0.45) * 34.0 } else { 0.0 });
            }
            if !w.chat {
                typed(f, &format!("SCAN {}", if w.n == 1 { q.k } else { i } + 1), (a + 14.0, b + 3.0), 1.0, SHADES[5], dim, 99.0);
                for j in (0..6).filter(|_| v < 1.0) {
                    let j = j as f64;
                    f.rect(a + 70.0, b + 3.0 + j * 3.0, 2.0 + rnd(j + (c * 8.0).floor() * 3.0) * 7.0, 2.0, SHADES[4]);
                }
            }
        }
        if whole && t < BITES[0] + 0.02 {
            if t > 6.45 && flickers(t - FOUND + 0.42) {
                square(f, (1.0 - ease((t - 6.45) / 0.45)) * 18.0, 0.0, PURE);
                if !w.chat {
                    let e = 18.0 * ease((t - FOUND) / 0.25);
                    f.rect(a, y, e, 1.0, PURE);
                    f.rect(a + 80.0 - e, y, e, 1.0, PURE);
                }
            }
            typed(f, "BISCUIT", (mid, foot), 1.0, PURE, dim, (t - FOUND) * 30.0);
            if !w.chat {
                typed(f, "TARGET", (a + 15.0, b + 3.0), 1.0, PURE, dim, (t - FOUND) * 30.0);
                typed(f, "FOUND", (a + 67.0, b + 3.0), 1.0, PURE, dim, (t - FOUND - 0.2) * 30.0);
            }
        }
        if share && t > SHARE + 0.62 {
            typed(f, if w.chat { "CRUMB" } else { "CRUMB: MINE" }, (mid, foot), 1.0, PURE, dim, (t - SHARE - 0.62) * 34.0);
        }
    }
    fn paint(m: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, n) = (m.t, m.c, w.n);
        let (l, one) = (plan(n), step(n));
        // light goes round behind whatever is looked at
        let k = ((t - FIRST) / one).floor();
        let at = |k: f64| held(w, if k < 0.0 { l[0].who } else { l.get(k as usize).map_or(n - 1, |q| q.who) });
        let e = ease(((t - FIRST) / one - k) / 0.5);
        let ((ax, ay), (bx, by)) = (at(k - 1.0), at(k));
        let from = (mix(ax, bx, e), mix(ay, by, e));
        x.rect(0.0, 0.0, w.w, w.h, SHADES[1]);
        rays(x, w, from, 0.1 + 0.12 * c + 0.5 * ease((t - FOUND + 0.1) / 0.8));
        if w.chat {
            sky(m, w, x, f, &l, mid, from);
        }
        for i in 0..n {
            inside(w, i, x, f, |x, f| robot(m, w, x, f, &l, i, mid[i]));
        }
        // everyone's share, on its way
        let hand = held(w, n - 1);
        for i in 0..n - 1 {
            let u = (t - SHARE - 0.05 * i as f64) / 0.5;
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let ((a, b), (hx, hy)) = (w.cells[i], if w.chat { hand } else { (hand.0, hand.1 - 6.0) });
            let (px, y) = (mix(hx, a + 40.0, u), mix(hy, b + if w.chat { 58.0 } else { 54.0 }, u) - if w.two { 20.0 } else { 26.0 } * (PI * u).sin());
            small_biscuit(x, px, y);
            x.rect(px - 2.0 + 2.0 * (c * 20.0).cos(), y - 1.0 + 2.0 * (c * 20.0).sin(), 2.0, 2.0, SHADES[1]);
            for j in 1..4 {
                let j = j as f64;
                x.dot(mix(hx, a + 40.0, (u - j * 0.06).max(0.0)), y + 3.0 + j, SHADES[5]);
            }
        }
        if w.chat && t > CHEER {
            let (y, p) = (r(w.h * 0.2), letters(w));
            f.words("YUM CONFIRMED", w.w / 2.0, y, p, PURE, Some(SHADES[0]), drop_in(t, CHEER, 8.0));
            f.words(m.new(), w.w / 2.0, y + 7.0 * p, p, SHADES[5], Some(SHADES[0]), drop_in(t, CHEER + 0.4, 8.0));
        }
        // the line that goes down over it all, and the lines of the picture itself
        if t > 0.6 && t < FOUND {
            let y = ((c - 0.6) * 46.0).rem_euclid(w.h + 30.0);
            if y < w.h {
                f.rect_a(0.0, y, w.w, 1.0, SHADES[5], 0.55);
                f.rect_a(0.0, y - 2.0, w.w, 1.0, SHADES[4], 0.3);
            }
        }
        for j in (0..w.h as i32).step_by(3) {
            f.rect_a(0.0, j as f64, w.w, 1.0, 0x1E0004, 0.2);
        }
    }
    fn rays(x: &mut Px, w: &World, (ox, oy): (f64, f64), turn: f64) {
        let far = w.w + w.h;
        for i in 0..18 {
            let a = i as f64 / 18.0 * TAU + turn;
            let l = [(ox, oy), (ox + a.cos() * far, oy + a.sin() * far), (ox + (a + 0.17).cos() * far, oy + (a + 0.17).sin() * far)];
            for y in 0..w.h as i32 {
                let mid = y as f64 + 0.5;
                let (mut lo, mut hi) = (f64::MAX, f64::MIN);
                for (e, p) in l.iter().enumerate() {
                    let q = l[(e + 1) % 3];
                    if (p.1 > mid) != (q.1 > mid) {
                        let v = (q.0 - p.0) * (mid - p.1) / (q.1 - p.1) + p.0;
                        (lo, hi) = (lo.min(v), hi.max(v));
                    }
                }
                let (lo, hi) = (lo.max(0.0), hi.min(w.w));
                if hi > lo {
                    x.rect(lo, y as f64, hi - lo, 1.0, SHADES[2]);
                }
            }
        }
    }
}
pub use vision::{SCENE as VISION, TALE as VISION_TALE};

#[cfg(test)]
mod tests {
    use super::super::tale::tests::{no_flicker, same_as_film, sound_and_whole};
    use super::*;
    #[test]
    fn tale_machine_arrival() {
        same_as_film("T1", &ARRIVAL_TALE);
        sound_and_whole(&ARRIVAL, &ARRIVAL_TALE);
        no_flicker(ARRIVAL.name, &ARRIVAL_TALE, ARRIVAL.len);
    }
    #[test]
    fn tale_machine_vision() {
        same_as_film("T2", &VISION_TALE);
        sound_and_whole(&VISION, &VISION_TALE);
        no_flicker(VISION.name, &VISION_TALE, VISION.len);
    }
}
