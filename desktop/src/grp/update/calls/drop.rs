//! The Parachute Drop: a word on the radio, a small aeroplane, and out they jump. They leave in one of two ways: the wind
//! fills their parachutes again and carries them off, or a helicopter lifts them all away.

use super::*;
use Fill::*;

/// When the first of them jumps, how long they float, and the aeroplane's speed (units a second).
const FIRST: f32 = 2.654;
const FLOAT: f32 = 1.95;
const SPEED: f32 = 1086.0;
/// The helicopter's times are from when it comes into view.
const LIFT: f32 = 1.65;

pub const CALL: Call = Call {
    name: "The Parachute Drop",
    lean: 0.0,
    out: 3.0,
    eyes: |s, who, a, e| {
        let (t, late) = (a.t, s.late());
        if let Role::Guest(i) = who {
            let j = jumps(s, i);
            e.y += 12.0 * keys(t, &[(j + 0.3, 0.0), (j + 0.7, 1.0), (j + 1.6, 1.0), (j + 2.1, 0.0)]);
            blink(e, t, j + 2.0);
            if s.ring.other {
                e.y -= 15.0 * keys(a.o, &[(0.5, 0.0), (0.9, 1.0), (1.5, 1.0), (1.9, 0.0)]);
            } else {
                e.x += 14.0 * on(a.o, leaves(s, i), 0.6) - 10.0 * bump(a.o, 0.1, 0.9);
            }
            return;
        }
        if who == Role::Caller {
            let (u, k) = (up(t), talk(t, 1.0, 1.45));
            e.x -= 30.0 * u;
            e.y -= 16.0 * u + 5.0 * k;
            e.size = 1.0 - 0.08 * u;
            e.roll = 0.09 * u - 0.03 * k;
            e.open *= 1.0 - 0.12 * k;
        }
        let end = 1.9 + late;
        e.y -= 22.0 * (keys(t, &[(2.0, 0.0), (2.5, 1.0), (3.0 + late, 1.0), (4.2 + late, 0.0)]) + keys(a.o, &[(0.1, 0.0), (0.6, 1.0), (end, 1.0), (end + 0.7, 0.0)]));
    },
    place,
    under: |g, s, a| {
        let r = Ripple { way: PI * 0.7, ..TALK };
        for t in [1.03, 1.2, 1.38] {
            ripple(g, s.mouth(a, 4.0, 62.0), a.t, t, &r);
        }
        // and somebody answers
        for t in [1.62, 1.74] {
            ripple(g, s.mouth(a, 52.0, 40.0), a.t, t, &Ripple { col: 0xBEF0CD, far: 70.0, long: 0.7, way: -0.7, wide: 0.6 });
        }
    },
    over: |g, s, a| {
        let u = up(a.t);
        if u > 0.0 {
            s.held(g, a, |g| g.on(66.0, 86.0 + (1.0 - u) * 150.0, 0.26 + 0.5 * (1.0 - u), 1.12, 1.0, radio));
        }
    },
    back: |g, s, a| {
        if !a.is_out() {
            for (i, col) in s.cols.iter().enumerate() {
                let (j, land) = (jumps(s, i), jumps(s, i) + FLOAT);
                if a.t > j + 0.22 && a.t < land + 0.95 {
                    under_it(g, s, i, a, |g| sky::chute(g, sp(a.t, j + 0.22, 0.6, 3.2), on(a.t, land - 0.02, 0.85), *col));
                }
            }
        } else if s.ring.other {
            lifted(g, s, a);
        } else {
            wind(g, s, a.o + 0.05);
            for (i, col) in s.cols.iter().enumerate() {
                let open = sp(a.o, leaves(s, i) - 0.32, 0.75, 3.2);
                if open > 0.0 {
                    under_it(g, s, i, a, |g| sky::chute(g, open, 0.0, *col));
                }
            }
        }
    },
    front: |g, s, a| {
        let x = flown(s, a.t);
        if !a.is_out() && x > s.left - 250.0 && x < s.right + 250.0 {
            let u = (x + 560.0) / 2280.0;
            g.on(x, s.top - 108.0 - 34.0 * (PI * cl(u)).sin() + 4.0 * (a.t * 3.0).sin(), 0.05 * (PI * cl(u)).cos(), 0.92, 1.0, |g| sky::aeroplane(g, a.t));
        }
    },
    sound: |b, s, out| {
        use Noise::{Hiss, Sine, Square};
        if !out {
            for (t, f, to, ms, v, w) in [(0.95, 1500.0, 1400.0, 60, 0.05, Hiss), (1.01, 360.0, 430.0, 110, 0.1, Sine), (1.15, 470.0, 400.0, 120, 0.1, Sine), (1.3, 420.0, 520.0, 130, 0.1, Sine), (1.5, 1500.0, 1400.0, 70, 0.05, Hiss), (1.62, 700.0, 560.0, 90, 0.06, Sine), (1.73, 620.0, 760.0, 110, 0.06, Sine)] {
                b.at(t, f, to, ms, v, w);
            }
            // the engine goes by
            let long = 2.0 + s.late();
            for i in 0..(long / 0.07) as i32 {
                let (k, u) = (i as f32 * 0.07, i as f32 * 0.07 / long);
                b.at(1.65 + k, mix(125.0, 88.0, u), mix(124.0, 87.0, u), 75, (0.09 * (PI * (u + 0.02)).sin()).max(0.0), Square);
            }
            for i in 0..s.n() {
                let j = jumps(s, i);
                b.at(j, 520.0, 900.0, 120, 0.09, Sine);
                b.at(j + 0.35, 500.0, 1400.0, 170, 0.09, Hiss);
                b.at(j + FLOAT, 170.0, 90.0, 130, 0.17, Sine);
            }
        } else if s.ring.other {
            for i in 0..42 {
                let k = i as f32 * 0.085;
                let v = (k / 0.9).min(1.0) * ((3.7 - k) / 1.3).min(1.0);
                b.at(k - 0.15, 210.0, 90.0, 60, 0.13 * v, Hiss);
                b.at(k - 0.15, 74.0, 70.0, 60, 0.08 * v, Sine);
            }
            b.at(LIFT - 0.29, 900.0, 700.0, 50, 0.08, Sine);
            b.at(LIFT - 0.23, 1200.0, 900.0, 50, 0.08, Sine);
        } else {
            for (t, f, to, ms) in [(0.0, 240.0, 900.0, 900), (0.6, 700.0, 300.0, 900), (1.2, 260.0, 1000.0, 1100)] {
                b.at(t, f, to, ms, 0.09, Hiss);
            }
            for i in 0..s.n() {
                b.at(leaves(s, i) - 0.25, 500.0, 1400.0, 170, 0.08, Hiss);
            }
        }
    },
    ..NONE
};

fn up(t: f32) -> f32 {
    sp(t, 0.35, 0.9, 3.0) * (1.0 - on(t, 2.35, 0.55))
}
/// The first and the last place it flies over.
fn ends(s: &Stage) -> (f32, f32) {
    s.homes.iter().fold((f32::MAX, f32::MIN), |m, h| (m.0.min(h.0), m.1.max(h.0)))
}
/// (It mustn't take too long over a long row of them.)
fn speed(s: &Stage) -> f32 {
    let (a, b) = ends(s);
    SPEED.max((b - a) / (0.25 + s.late()))
}
fn flown(s: &Stage, t: f32) -> f32 {
    let ((a, b), v) = (ends(s), speed(s));
    let x = a - 40.0 + (t - FIRST) * v;
    // (faster beyond them, if the edges of the screen are far away)
    let (before, after) = (((FIRST - t) / 1.05).max(0.0), ((x - b) / v / 0.8).max(0.0));
    x - (a - 40.0 - v * 1.05 - s.left + 250.0).max(0.0) * before * before + (s.right - b - v * 0.8).max(0.0) * after * after
}
fn jumps(s: &Stage, i: usize) -> f32 {
    FIRST + (s.homes[i].0 - ends(s).0) / speed(s) + strike::above(s, i) * 0.3
}
/// When the wind takes one of them.
fn leaves(s: &Stage, i: usize) -> f32 {
    0.6 + s.back(i, 0.38)
}
/// How far the helicopter has taken them, and how they swing.
fn carried(s: &Stage, o: f32) -> (f32, f32, f32) {
    let v = cl((o - LIFT) / 1.85);
    let w = v * v * v * (1.6 - 0.6 * v);
    (330.0 * w * v, -900f32.max(s.homes.iter().map(|h| h.1).fold(f32::MIN, f32::max) - s.sky + 250.0) * w, 0.05 * (v * 5.0).sin() * v)
}
fn place(s: &Stage, i: usize, a: T) -> Option<Spot> {
    let (h, j) = (s.homes[i], jumps(s, i));
    if a.t < j {
        return None;
    }
    let still = Spot { x: h.0, y: h.1, size: 1.0, lean: 0.0 };
    if !a.is_out() {
        let d = 1.0 - cl((a.t - j) / FLOAT);
        let (q, w) = (d * cl((1.0 - d) * 4.0), d * 7.0 + i as f32);
        let y = mix(s.top - 118.0, h.1, 1.0 - d.powf(1.7)) + 5.0 * bump(a.t, j + FLOAT, j + FLOAT + 0.38);
        return Some(Spot { x: h.0 - 46.0 * d.powf(2.2) + 20.0 * w.sin() * q * d, y, size: mix(0.2, 1.0, 1.0 - d.powf(1.6)), lean: 0.10 * (w + 0.9).sin() * q });
    }
    if s.ring.other {
        let (x, y, lean) = carried(s, a.o);
        return (a.o < LIFT + 1.85).then_some(Spot { x: h.0 + x, y: h.1 + y, lean, ..still });
    }
    let u = (a.o - leaves(s, i)) / 2.0;
    if u <= 0.0 {
        return Some(still);
    }
    let w = u * u * (1.5 - 0.5 * u);
    let lean = 0.26 * ease(u * 1.7) + 0.07 * (u * 8.0).sin() * u;
    (u < 1.0).then_some(Spot { x: h.0 + 1050f32.max(s.right - h.0 + 260.0) * w, y: h.1 - 250.0 * u.powf(1.7) - 16.0 * (u * 7.0).sin() * u, lean, size: 1.0 })
}
/// Draws `f` where that guest's window is, with its middle at (0, 0).
fn under_it(g: &mut Ink, s: &Stage, i: usize, a: T, f: impl FnOnce(&mut Ink)) {
    if let Some(p) = s.spot(i, a) {
        g.on(p.x, p.y, p.lean, p.size, 1.0, f);
    }
}
/// Long thin lines that rush by. `o`: how long it has blown.
fn wind(g: &mut Ink, s: &Stage, o: f32) {
    for j in 0..9 {
        let u = (o - j as f32 * 0.24) / 1.15;
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let y = s.roof() - 60.0 + any(j, 5) * 330.0;
        let (x, n) = (s.mid - 635.0 + any(j, 40) * 500.0 + 1500.0 * ease(u) * 0.86, 220.0 + 140.0 * any(j, 0));
        let l: Vec<(f32, f32)> = (0..=24).map(|m| x + n * m as f32 / 24.0).map(|x| (x, y - 26.0 * (x * 0.004 + j as f32).sin())).collect();
        g.along(&l, LineSee([x, 0.0, x + n, 0.0], &[(0xDCE8FF, 0.0), (0xDCE8FF, 0.34 * (PI * u).sin()), (0xDCE8FF, 0.0)]), 3.0);
    }
}
/// The helicopter, its line with a bar on it as wide as all their places, and a line to each of them.
fn lifted(g: &mut Ink, s: &Stage, a: T) {
    let (t, (first, last)) = (a.o, ends(s));
    let (u, l, c) = (slowing(t, -0.3, 1.35), carried(s, t), on(t, 0.85, 0.55));
    let x = mix(s.right + 365.0, s.centre(), u) + l.0;
    let y = s.top + mix(-250.0, -92.0, u) + 4.0 * (a.on() * 2.6).sin() * (1.0 - on(t, LIFT - 0.25, 0.3)) + l.1;
    if t > LIFT + 1.85 {
        return;
    }
    if c > 0.0 {
        let hy = mix(y + 8.0, s.top - 42.0 + l.1, c);
        let sway = 8.0 * (t * 3.4).sin() * (-(t - 0.85) * 1.1).exp();
        g.shape(|p| {
            p.move_to(x, y);
            p.quad_to(x + sway * 0.4, (y + hy) / 2.0, x + sway, hy);
        }, No, See(0xE8EEFA, 0.9), 2.4);
        let (d, k) = (on(t, LIFT - 0.4, 0.35), on(t, LIFT - 0.7, 0.5));
        let half = ((last - first) / 2.0).max(40.0) * k;
        g.along(&[(x + sway - half, hy), (x + sway + half, hy)], One(0x8E98B4), 5.0);
        for (i, h) in s.homes.iter().enumerate().filter(|_| d > 0.0) {
            if let Some(b) = s.spot(i, a) {
                let from = x + sway + (h.0 - s.centre()).clamp(-half, half);
                g.along(&[(from, hy), (mix(from, b.x, d), mix(hy, b.y - 125.0, d))], See(0xE8EEFA, 0.9), 2.2);
            }
        }
    }
    g.on(x, y, -0.10 * (1.0 - u) + 0.12 * cl((t - LIFT - 0.35) / 1.2), 0.86, 1.0, |g| sky::helicopter(g, t));
}
fn radio(g: &mut Ink) {
    g.line("M15-40L19-84", One(0x59617A), 5.0);
    g.oval(19.0, -86.0, 4.5, 4.5, One(0x8E98B4));
    g.round([-25.0, -42.0, 50.0, 88.0], 10.0, Line([-25.0, 0.0, 25.0, 0.0], &[0x6D7894, 0x4B546E, 0x2A3042]), No, 0.0);
    g.round([-18.0, -34.0, 36.0, 17.0], 4.0, One(0x9FE3B4), No, 0.0);
    for j in 0..4 {
        g.round([-16.0, -6.0 + j as f32 * 8.0, 32.0, 3.4], 1.7, One(0x1B2030), No, 0.0);
    }
    g.oval(14.0, 34.0, 4.5, 4.5, One(0xE9685F));
    g.line("M-20-36L-20 38", See(0xFFFFFF, 0.25), 2.0);
}
