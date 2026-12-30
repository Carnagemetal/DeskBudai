//! The Megaphone: up to the mouth, a deep breath, and OVER HERE! They pop up from behind the taskbar.

use super::*;
use Fill::*;

const WORDS: &str = "OVER HERE!";

pub const CALL: Call = Call {
    name: "The Megaphone",
    behind: true,
    out: 2.0,
    eyes: |s, who, a, e| {
        let (u, b, n) = (up(a), blown(a), breath(a));
        match who {
            Role::Caller => {
                e.x += -44.0 * u - 8.0 * n + 13.0 * b;
                e.y += -16.0 * u - 9.0 * n + 3.0 * b;
                e.size = 1.0 - 0.1 * u;
                e.roll = -0.08 * n + 0.06 * b + 0.008 * (a.on() * 40.0).sin() * b;
                e.open *= (1.0 + 0.07 * n) * (1.0 - 0.5 * b);
            }
            Role::Other(_) => {
                e.open *= 1.0 - 0.5 * b;
                e.x -= 10.0 * b;
            }
            Role::Guest(i) => {
                let t = a.t - s.nth(i, 0.2);
                e.x -= 18.0 * keys(t, &[(3.05, 0.0), (3.3, 1.0), (3.55, 1.0), (3.85, 0.0)]);
                blink(e, t, 3.1);
            }
        }
    },
    place: |s, i, a| {
        let (h, end) = (s.homes[i], 0.65 + s.nth(i, 0.15));
        let (p, q, v) = (sp(a.t, 2.65 + s.nth(i, 0.22), 0.85, 3.2), sp(a.t, 3.45 + s.nth(i, 0.22), 1.15, 3.0), going(a.o, end, 0.95));
        if p <= 0.0 || v >= 1.0 {
            return None;
        }
        // first only the eyes look over it
        let peep = (s.floor - 66.0).max(h.1);
        let y = mix(mix(s.floor + 243.0, peep, p), h.1, q) + (s.floor + 257.0 - h.1) * v - 26.0 * bump(a.o, end - 0.3, end + 0.1);
        Some(Spot { x: h.0, y, size: 1.0, lean: 0.0 })
    },
    under: |g, s, a| {
        let r = Ripple { col: 0xFFCD96, far: 200.0, long: 0.9, way: -0.05, wide: 0.55 };
        let at = s.mouth(a, 112.0, 54.0);
        for t in [1.52, 1.75, 1.98, 2.2] {
            ripple(g, at, a.t, t, &r);
        }
        ripple(g, at, a.o, 0.37, &r);
    },
    over: |g, s, a| {
        let (u, b) = (up(a), blown(a));
        if u > 0.0 {
            s.held(g, a, |g| g.on(56.0, 58.0 + (1.0 - u) * 130.0, -0.06 + 0.4 * (1.0 - u) + 0.012 * (a.on() * 44.0).sin() * b, 1.14 + 0.05 * b, u * 3.0, megaphone));
        }
    },
    front: |g, s, a| {
        // the words come out of it and settle over their places
        let (u, o) = (cl(a.t - 1.55), 1.0 - on(a.t, 2.55, 0.5));
        if u <= 0.0 || o <= 0.0 {
            return;
        }
        let q = 1.0 - (1.0 - u).powf(2.4);
        let (x, y) = s.mouth(a, 112.0, 54.0);
        let (h, two) = (s.homes[0], s.homes[1.min(s.n() - 1)]);
        g.on(mix(x - 4.0, (h.0 + two.0) / 2.0 + 25.0, q), mix(y, h.1 - 7.0, q), -0.10 * (1.0 - q), mix(0.1, 1.0, q) + 0.05 * (1.0 - o), cl(u * 6.0) * o, |g| {
            g.at = g.at.pre_scale(s.side, 1.0);
            g.words(WORDS, 50.0, 0xFFDF9A, |i| -3.0 * (a.t * 3.2 - i as f32 * 0.6).sin() * q);
        });
    },
    sound: |b, _, out| {
        use Noise::{Hiss, Sine, Square};
        if out {
            for (t, f, to, ms, v, w) in [(0.35, 415.0, 330.0, 260, 0.11, Square), (0.65, 560.0, 260.0, 220, 0.1, Sine), (0.77, 600.0, 280.0, 220, 0.1, Sine)] {
                b.at(t, f, to, ms, v, w);
            }
            return;
        }
        for (t, f, to, ms) in [(1.5, 330.0, 300.0, 170), (1.72, 415.0, 390.0, 150), (1.98, 370.0, 250.0, 420)] {
            b.at(t, f, to, ms, 0.12, Square);
            b.at(t, f * 2.0, to * 2.0, ms, 0.08, Sine);
        }
        for (t, f, to, ms, v, w) in [(1.08, 500.0, 900.0, 280, 0.03, Hiss), (2.7, 300.0, 620.0, 150, 0.13, Sine), (2.9, 340.0, 690.0, 150, 0.12, Sine), (3.5, 380.0, 560.0, 170, 0.1, Sine), (3.68, 420.0, 620.0, 170, 0.1, Sine)] {
            b.at(t, f, to, ms, v, w);
        }
    },
    ..NONE
};

fn up(a: T) -> f32 {
    sp(a.t, 0.35, 0.85, 3.0) * (1.0 - on(a.t, 2.75, 0.55)) + on(a.o, -0.3, 0.4) * (1.0 - on(a.o, 0.8, 0.5))
}
fn blown(a: T) -> f32 {
    blow(a.t, 1.5, 0.85) + blow(a.o, 0.35, 0.28)
}
fn breath(a: T) -> f32 {
    keys(a.t, &[(1.0, 0.0), (1.34, 1.0), (1.5, 0.0)]) + keys(a.o, &[(0.02, 0.0), (0.22, 1.0), (0.36, 0.0)])
}
fn megaphone(g: &mut Ink) {
    g.fill("M-22 8L-10 38Q-4 42 2 37L-2 10Z", One(0x343A4E));
    g.fill("M-36-11C0-14 22-24 42-37L42 37C22 24 0 14-36 11Z", Line([0.0, -36.0, 0.0, 36.0], &[0xFFA69A, 0xE9685F, 0xB23B38]));
    g.round([-46.0, -12.0, 14.0, 24.0], 6.0, Line([0.0, -12.0, 0.0, 12.0], &[0x59617A, 0x262B3A]), No, 0.0);
    g.oval(43.0, 0.0, 9.0, 38.0, Line([34.0, 0.0, 52.0, 0.0], &[0xFFFFFF, 0xCBD1E0]));
    g.oval(45.0, 0.0, 6.0, 31.0, Round([45.0, 0.0, 31.0], &[(0x5B1E22, 1.0), (0x93302F, 1.0)]));
    g.line("M-28-8Q8-12 34-26", See(0xFFEBE6, 0.7), 2.4);
}
