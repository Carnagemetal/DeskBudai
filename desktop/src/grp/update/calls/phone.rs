//! The Telephone: phone to the ear, and the system tray rings. Up they come, still talking, and glide over.

use super::*;
use Fill::*;

/// Where the handset is by the eyes, how it's turned and how big it is: its top by the outer eye, its bottom at the mouth.
const EAR: (f32, f32, f32, f32) = (90.0, 20.0, 1.92, 1.32);
const RINGS: [f32; 2] = [1.4, 1.8];

pub const CALL: Call = Call {
    name: "The Telephone",
    lean: 0.00005,
    out: 2.3,
    eyes: |s, who, a, e| {
        let t = a.t;
        match who {
            Role::Caller => {
                let (u, k) = (up(a), talk(t, 2.85, 3.25) + talk(t, 3.58, 3.88));
                e.x += -34.0 * u + 3.0 * (t * 2.1).sin() * u * (1.0 - on(t, 2.6, 0.5));
                on_phone(e, u, k);
                e.open *= 1.0 - 0.12 * k;
            }
            Role::Guest(0) => {
                let u = 1.0 - on(t, 3.8, 0.6);
                e.x -= 34.0 * u;
                on_phone(e, u, talk(t, 3.24, 3.58));
            }
            Role::Guest(i) => {
                let l = s.nth(i, 0.35) - s.step(0.35);
                e.x -= 22.0 * keys(t - l, &[(2.9, 0.0), (3.2, 1.0), (3.9, 1.0), (4.4, 0.0)]);
                blink(e, t - l, 3.05);
            }
            Role::Other(_) => {}
        }
        if let Role::Guest(_) = who {
            e.y += 7.0 * bump(a.o, 0.12, 0.5);
            e.x += 14.0 * on(a.o, 0.6, 0.4);
        }
    },
    place: |s, i, a| {
        let (h, tray) = (s.homes[i], s.tray);
        let (begin, over, end) = (2.05 + s.nth(i, 0.35), 3.75 + s.nth(i, 0.2), 0.65 + s.back(i, 0.2));
        if a.t < begin {
            return None;
        }
        // they stop on the way to talk, side by side (smaller, if there isn't much room between the tray and the first place)
        let h0 = s.homes[0];
        let far = tray.0 - mix(tray.0, h0.0, 0.44);
        let gap = (far.abs() / (s.n() - 1).max(1) as f32).clamp(90.0, 170.0);
        let half = (gap / 255.0).min(0.56);
        let m = (tray.0 - far + i as f32 * gap * if far < 0.0 { -1.0 } else { 1.0 }, (tray.1 - 145.0).min(mix(tray.1, h0.1, 0.44)) + 15.0 * (i % 2) as f32);
        if a.t < over {
            let u = sp(a.t, begin, 0.85, 3.0);
            let (x, y) = bez([tray, (tray.0 - 6.0, tray.1 - 70.0), (m.0 + 20.0, m.1 + 10.0), m], u);
            let float = 4.0 * ((a.t - begin) * 2.6).sin() * on(a.t, begin + 0.5, 0.5) * (1.0 - on(a.t, over - 0.3, 0.3));
            return Some(Spot { x, y: y + float, size: mix(0.08, half, u), lean: 0.0 });
        }
        if a.o < end {
            let u = ease((a.t - over) / 0.98);
            let (x, y) = bez([m, (m.0 - 20.0, m.1 - 60.0), (h.0 + 70.0, h.1 + 25.0), h], u);
            return Some(Spot { x, y, size: mix(half, 1.0, u), lean: 0.0 });
        }
        let u = ease((a.o - end) / 1.2);
        let (x, y) = bez([h, (h.0 + 60.0, h.1 + 195.0), (tray.0 - 40.0, tray.1 - 140.0), tray], u);
        (u < 1.0).then_some(Spot { x, y, size: mix(1.0, 0.06, u), lean: 0.0 })
    },
    under: |g, s, a| {
        let at = s.mouth(a, 22.0, 62.0);
        for t in [2.88, 3.06, 3.62] {
            ripple(g, at, a.t, t, &TALK);
        }
    },
    over: |g, s, a| {
        let u = up(a);
        if u > 0.0 {
            phone(g, s.mid - 125.0, &s.eye(Role::Caller, a), u);
        }
    },
    in_under: |g, s, i, a| {
        if i == 0 {
            let at = by_eyes(&s.eye(Role::Guest(0), a), 125.0, 22.0, 62.0);
            for t in [3.26, 3.42] {
                ripple(g, at, a.t, t, &Ripple { far: 60.0, ..TALK });
            }
        }
    },
    in_over: |g, s, i, a| {
        if i == 0 && a.t < 4.5 {
            phone(g, 0.0, &s.eye(Role::Guest(0), a), 1.0 - on(a.t, 3.72, 0.55));
        }
    },
    back: |g, s, a| {
        let (x, y) = s.tray;
        for t in [1.4, 1.55, 1.8, 1.95] {
            for way in [0.0, PI] {
                ripple(g, (x, y - 8.0), a.t, t, &Ripple { col: 0xFFBEAF, far: 70.0, long: 0.8, way, wide: 0.7 });
            }
        }
        // the icon shakes while it rings
        let r: f32 = RINGS.iter().map(|t| blow(a.t, *t, 0.26)).sum();
        if r > 0.0 {
            g.on(x, y, 0.16 * (a.t * 46.0).sin() * r, 1.0 + 0.25 * r, r * 4.0, |g| {
                g.round([-13.0, -13.0, 26.0, 26.0], 6.5, One(0), One(0x8A93C0), 1.0);
                for q in [-4.8, 4.8] {
                    g.oval(q, 0.0, 2.9, 4.8, One(0xFFFFFF));
                }
            });
        }
    },
    sound: |b, _, out| {
        use Noise::{Hiss, Sine};
        if out {
            for (t, f, to, ms, v, w) in [(0.35, 520.0, 390.0, 110, 0.09, Sine), (0.5, 560.0, 420.0, 110, 0.09, Sine), (0.7, 600.0, 300.0, 700, 0.05, Hiss), (1.5, 500.0, 220.0, 140, 0.1, Sine), (1.7, 460.0, 200.0, 140, 0.1, Sine)] {
                b.at(t, f, to, ms, v, w);
            }
            return;
        }
        for t in RINGS {
            for k in 0..6 {
                b.at(t + k as f32 * 0.05, if k % 2 == 1 { 1050.0 } else { 880.0 }, 960.0, 60, 0.11, Sine);
            }
        }
        for (t, f, to, ms, v, w) in [(1.0, 900.0, 700.0, 60, 0.07, Sine), (2.1, 300.0, 760.0, 380, 0.08, Sine), (2.45, 340.0, 820.0, 380, 0.07, Sine), (2.9, 360.0, 430.0, 110, 0.1, Sine), (3.05, 470.0, 400.0, 130, 0.1, Sine), (3.28, 560.0, 680.0, 100, 0.1, Sine), (3.42, 700.0, 560.0, 120, 0.1, Sine), (3.64, 380.0, 460.0, 110, 0.1, Sine), (3.85, 700.0, 380.0, 800, 0.05, Hiss)] {
            b.at(t, f, to, ms, v, w);
        }
    },
    ..NONE
};

fn up(a: T) -> f32 {
    sp(a.t, 0.35, 0.9, 3.0) * (1.0 - on(a.t, 3.85, 0.6))
}
fn on_phone(e: &mut Eye2, u: f32, k: f32) {
    e.y -= 10.0 * u + 5.0 * k;
    e.size = 1.0 - 0.08 * u;
    e.roll = 0.12 * u - 0.03 * k;
}
/// The handset, `u` of the way up, in the window that begins at `x`, with its cord going out of the bottom.
fn phone(g: &mut Ink, x: f32, e: &Eye2, u: f32) {
    let (px, py) = by_eyes(e, x + 125.0, EAR.0, EAR.1);
    let (y, r, z) = (py + (1.0 - u) * 190.0, EAR.2 + e.roll - 0.9 * (1.0 - u), EAR.3 * e.size);
    let (s, c) = r.sin_cos();
    let (x0, y0, x1, y1) = (px + (37.0 * c - 20.0 * s) * z, y + (37.0 * s + 20.0 * c) * z, x + 182.0, 262.0);
    let cord: Vec<(f32, f32)> = (0..=120).map(|i| {
        let u = i as f32 / 120.0;
        let (s, c) = (u * TAU * 9.0).sin_cos();
        (mix(x0, x1, u) - 10.0 * (u * PI).sin() + 5.0 * c, mix(y0, y1, u) + 3.5 * s)
    }).collect();
    g.along(&cord, One(0xC93A37), 2.6);
    g.on(px, y, r, z, 1.0, |g| {
        g.fill("M-50 16C-58-10-34-22 0-22C34-22 58-10 50 16C48 22 26 22 24 15C22 2 16-4 0-4C-16-4-22 2-24 15C-26 22-48 22-50 16Z", Line([0.0, -20.0, 0.0, 22.0], &[0xFF9087, 0xDF4A44, 0xA62C2C]));
        g.line("M-40-10Q-20-18 2-18", See(0xFFE1DC, 0.75), 2.6);
    });
}
