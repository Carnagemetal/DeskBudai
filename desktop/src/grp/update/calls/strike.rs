//! The Airstrike: targets, three jets, and in they drop. The only thing that goes off is the confetti.

use super::*;
use Fill::*;

/// When the first of them is let go, and how long they fall.
const FIRST: f32 = 2.503;
const FALL: f32 = 0.62;
/// The jets' speed (units a second), and where they are behind the first one, with the colours of each and its trail.
const SPEED: f32 = 1546.0;
const JETS: [(f32, f32, u32, u32); 3] = [(0.0, 0.0, 0x7E67F5, 0xFFFFFF), (-170.0, -58.0, 0xF5BC5D, 0xFFC878), (-170.0, 58.0, 0x6FA8FF, 0x96C3FF)];

pub const CALL: Call = Call {
    name: "The Airstrike",
    lean: 0.0,
    out: 2.5,
    eyes: |s, who, a, e| {
        let t = a.t;
        if let Role::Guest(i) = who {
            let (_, land) = drops(s, i);
            e.open *= if t < land { 1.06 } else { 1.0 };
            blink(e, t, land + 0.62);
            blink(e, t, land + 0.92);
            let z = launch(s, i);
            e.y += 12.0 * bump(a.o, z - 0.3, z + 0.5);
            return;
        }
        let mut up_there = 22.0;
        if who == Role::Caller {
            let u = up(t);
            e.size = 1.0 - 0.2 * u;
            e.y -= 8.0 * u;
            e.x += 10.0 * (t * 2.3).sin() * u * (1.0 - on(t, 1.9, 0.3)) + 16.0 * u * on(t, 1.9, 0.6);
            up_there = 10.0;
        }
        e.y -= up_there * keys(t, &[(1.9, 0.0), (2.3, 1.0), (2.7, 1.0), (3.1, 0.0)]);
        // the ground shakes each time
        let (mut hop, mut shut) = (0.0f32, 0.0f32);
        for i in 0..s.n() {
            let (_, land) = drops(s, i);
            hop = hop.max(hill(t, land, land + 0.4));
            shut = shut.max(bump(t, land - 0.04, land + 0.42));
        }
        e.y -= 11.0 * hop + 24.0 * keys(a.o, &[(0.5, 0.0), (1.0, 1.0), (1.5, 1.0), (2.2, 0.0)]);
        e.open *= 1.0 - 0.75 * shut;
    },
    place: |s, i, a| {
        let (h, (begin, land), z) = (s.homes[i], drops(s, i), launch(s, i));
        if a.t < begin || a.o > z + 1.0 {
            return None;
        }
        if a.t < land {
            let u = (a.t - begin) / FALL;
            let y = mix(s.top - 95.0, h.1, 0.35 * u + 0.65 * u * u);
            return Some(Spot { x: mix(h.0 - 190.0, h.0, 1.0 - (1.0 - u).powf(1.35)), y, size: mix(0.22, 1.0, u.powf(1.1)), lean: -0.55 * (1.0 - u) });
        }
        let (v, b) = (cl((a.o - z) / 0.95), a.t - land);
        let y = h.1 - 20.0 * hill(a.t, land, land + 0.42) - 6.0 * hill(a.t, land + 0.42, land + 0.68) + 9.0 * bump(a.o, z - 0.32, z + 0.1) - high(s, i) * v * v * v;
        Some(Spot { x: h.0 + 2.2 * (b * 34.0).sin() * (-b * 5.0).exp(), y, size: 1.0, lean: 0.0 })
    },
    over: |g, s, a| {
        let u = up(a.t);
        if u > 0.0 {
            s.held(g, a, |g| g.on(0.0, (1.0 - u) * 190.0, 0.0, 1.0, 1.0, glasses));
        }
    },
    back: |g, s, a| {
        let t = a.t;
        for (i, h) in s.homes.iter().enumerate() {
            let (k, (_, land)) = (sp(t, 1.0 + s.nth(i, 0.28), 0.7, 3.4), drops(s, i));
            let o = k * (1.0 - on(t, land - 0.05, 0.15));
            if o > 0.0 && !a.is_out() {
                g.on(h.0, h.1, (1.0 - k) * 1.6 + t * 0.35, mix(1.7, 1.0, k) * (1.0 + 0.03 * (t * 9.0).sin()), o, target);
            }
            // the smoke they leave as they go up
            let z = launch(s, i);
            if a.o > z && a.o < z + 1.7 {
                for j in 0..48 {
                    let far = j as f32 * 17.0;
                    let u = (a.o - z - (far / high(s, i)).cbrt() * 0.95) / 0.75;
                    if u > 0.0 && u < 1.0 {
                        let (x, y, r) = (h.0 + 10.0 * (j as f32 * 2.1).sin(), h.1 + 137.0 - far + 20.0 * u, 20.0 + 34.0 * u);
                        g.oval(x, y, r, r, Round([x, y, r], &[(0xF0F2FC, 0.30 * (1.0 - u) * (u * 8.0).min(1.0)), (0xDCE2F4, 0.0)]));
                    }
                }
            }
        }
    },
    front: |g, s, a| {
        if a.is_out() {
            return;
        }
        for (dx, dy, col, trail) in JETS {
            let way = |t: f32| {
                let x = flown(s, t);
                (x + dx, s.top - 60.0 - 190.0 * ((x - s.centre() + 109.0) * 2.0 / 2320.0).powi(2) + dy * 0.8)
            };
            ribbon(g, a.t, &way, s.right + 100.0 - dx, trail);
            let (p, n) = (way(a.t), way(a.t + 0.015));
            if p.0 > s.left - 150.0 && p.0 < s.right + 150.0 {
                g.on(p.0, p.1, (n.1 - p.1).atan2(n.0 - p.0), 1.0, 1.0, |g| sky::jet(g, col));
            }
        }
        for (i, h) in s.homes.iter().enumerate() {
            let (_, land) = drops(s, i);
            sky::cloud(g, h.0, h.1 + 111.0, a.t, land - 0.04, 26, 128.0);
            sky::stars(g, h.0, h.1, a.t, land);
        }
    },
    sound: |b, s, out| {
        use Noise::{Hiss, Sine};
        for i in 0..s.n() {
            if out {
                b.at(launch(s, i), 300.0, 1700.0, 620, 0.09, Hiss);
                b.at(launch(s, i), 260.0, 1250.0, 520, 0.08, Sine);
                continue;
            }
            // (a whole row of them at once would be too loud)
            let k = (2.0 / s.n() as f32).min(1.0).sqrt();
            let (begin, land) = drops(s, i);
            b.at(begin, 1750.0, 520.0, (FALL * 1000.0) as i32, 0.10 * k, Sine);
            b.at(land, 150.0, 45.0, 300, 0.26 * k, Sine);
            b.at(land, 700.0, 120.0, 380, 0.17 * k, Hiss);
            b.at(land + 0.06, 900.0, 1500.0, 90, 0.05, Sine);
        }
        if !out {
            for t in [1.05, 1.18, 1.33, 1.46] {
                b.at(t, 1320.0, 1320.0, 70, 0.08, Sine);
            }
            b.at(1.95, 300.0, 1500.0, 650, 0.10, Hiss);
            b.at(2.55, 1500.0, 240.0, 900, 0.10, Hiss);
        }
    },
    ..NONE
};

fn up(t: f32) -> f32 {
    sp(t, 0.35, 0.8, 3.0) * (1.0 - on(t, 2.75, 0.5))
}
/// How far along the first jet is. Over their places it always has the same speed, and it's only faster beyond them, if
/// the edge of the screen is a long way off.
fn flown(s: &Stage, t: f32) -> f32 {
    let (a, b) = s.homes.iter().fold((f32::MAX, f32::MIN), |m, h| (m.0.min(h.0), m.1.max(h.0)));
    let x = a - 163.0 + (t - FIRST) * SPEED;
    let (before, after) = (((FIRST - t) / 0.75).max(0.0), ((x - b) / SPEED / 0.75).max(0.0));
    x - (a - 1300.0 - s.left + 150.0).max(0.0) * before * before + (s.right - b - 700.0).max(0.0) * after * after
}
/// When one of them is let go, and when it lands. One above another comes after it.
fn drops(s: &Stage, i: usize) -> (f32, f32) {
    let first = s.homes.iter().map(|h| h.0).fold(f32::MAX, f32::min);
    let begin = FIRST + (s.homes[i].0 - first) / SPEED + above(s, i) * 0.22;
    (begin, begin + FALL)
}
/// 1: there's one of them under it.
pub fn above(s: &Stage, i: usize) -> f32 {
    let h = s.homes[i];
    if s.homes.iter().any(|o| (o.0 - h.0).abs() < 2.0 && o.1 > h.1 + 2.0) { 1.0 } else { 0.0 }
}
fn launch(s: &Stage, i: usize) -> f32 {
    0.5 + s.back(i, 0.2)
}
/// How far up they go: right off the screen.
fn high(s: &Stage, i: usize) -> f32 {
    900f32.max(s.homes[i].1 - s.sky + 200.0)
}
/// The coloured trail of a jet, in one piece: thin where it is, wide and faint at its end.
fn ribbon(g: &mut Ink, t: f32, way: &dyn Fn(f32) -> (f32, f32), end: f32, col: u32) {
    const LONG: f32 = 0.78;
    const N: usize = 36;
    let f = 1.0 - ease((t - 3.5) / 0.7);
    if f <= 0.0 || t < 1.4 {
        return;
    }
    let l: Vec<(f32, f32, f32)> = (0..=N).map(|i| {
        let u = i as f32 / N as f32;
        let p = way(t - LONG * (1.0 - u));
        (p.0 - 80.0, p.1, 2.5 + 34.0 * LONG * (1.0 - u) / 1.5)
    }).filter(|p| p.0 < end).collect();
    let (Some(a), Some(b)) = (l.first(), l.last()) else { return };
    let edge: Vec<(f32, f32)> = l.iter().map(|p| (p.0, p.1 - p.2)).chain(l.iter().rev().map(|p| (p.0, p.1 + p.2))).collect();
    g.poly(&edge, LineSee([a.0, 0.0, b.0, 0.0], &[(col, 0.0), (col, 0.21 * f), (col, 0.42 * f)]));
}
fn target(g: &mut Ink) {
    const RED: u32 = 0xFF8A7A;
    for j in 0..4 {
        let a = j as f32 * TAU / 4.0;
        for (r, w) in [(86.0, 4.0), (52.0, 3.0)] {
            g.arc(0.0, 0.0, r, a + 0.18, a + TAU / 4.0 - 0.18, One(RED), w);
        }
        let (s, c) = a.sin_cos();
        g.along(&[(c * 70.0, s * 70.0), (c * 106.0, s * 106.0)], One(RED), 4.0);
    }
    g.oval(0.0, 0.0, 6.0, 6.0, One(RED));
}
/// Binoculars, right over the eyes.
fn glasses(g: &mut Ink) {
    for x in [-50.0, 50.0] {
        g.ring(x, 0.0, 48.5, 50.0, One(0x2A3042), 11.0);
        g.ring(x, 0.0, 48.5, 50.0, One(0x7C89A8), 3.0);
        g.arc(x, 0.0, 40.0, -2.5, -1.7, See(0xBEE1FF, 0.75), 5.0);
    }
    g.round([-9.0, -15.0, 18.0, 30.0], 6.0, Line([0.0, -15.0, 0.0, 15.0], &[0x6D7894, 0x2A3042]), No, 0.0);
}
