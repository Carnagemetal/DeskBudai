//! The Elevator: one press of the button, and up it comes from below the taskbar. Ding! Their windows are the car, and its
//! doors slide back inside them. (In two rows it has two floors.)

use super::*;
use Fill::*;

/// When the doors open, and when they shut.
const OPEN: f32 = 3.45;
const SHUT: f32 = 0.05;

pub const CALL: Call = Call {
    name: "The Elevator",
    behind: true,
    lean: 0.0,
    out: 2.3,
    eyes: |s, who, a, e| {
        let t = a.t;
        if let Role::Guest(i) = who {
            blink(e, t, 3.75 + s.nth(i, 0.12));
            // (they look at one another till they're out)
            let (h, c, _) = row(s, i);
            e.x += 14.0 * (c - h.0).clamp(-1.0, 1.0) * (1.0 - on(t, 3.9, 0.6));
            return;
        }
        if who == Role::Caller {
            let (u, b) = (keys(t, &[(0.4, 0.0), (0.85, 1.0), (1.6, 1.0), (2.1, 0.0)]), bump(t, 0.88, 1.32));
            e.x += -16.0 * u + 30.0 * b;
            e.y += -12.0 * u + 17.0 * b;
            e.size = 1.0 - 0.08 * u;
            e.roll = 0.09 * b;
            e.open *= 1.0 - 0.3 * b;
        }
        e.y += 16.0 * (keys(t, &[(1.7, 0.0), (2.1, 1.0), (2.4, 1.0), (3.2, 0.0)]) + keys(a.o, &[(0.9, 0.0), (1.4, 1.0), (1.9, 1.0), (2.4, 0.0)]));
    },
    place: |s, i, a| car(s, a).map(|y| Spot { x: s.homes[i].0, y: s.homes[i].1 + y, size: 1.0, lean: 0.0 }),
    under: |g, s, a| {
        for t in [1.1, 1.24] {
            ripple(g, (s.mid + 80.0, 188.0), a.t, t, &Ripple { col: 0xFFD68C, far: 90.0, long: 0.75, way: 0.0, wide: 3.14 });
        }
    },
    over: |g, s, a| {
        let u = sp(a.t, 0.3, 0.8, 3.0) * (1.0 - on(a.t, 1.75, 0.55));
        if u > 0.0 {
            button(g, s.mid + 80.0, 188.0 + (1.0 - u) * 100.0, on(a.t, 1.06, 0.1), 2.0 * bump(a.t, 0.98, 1.28));
        }
    },
    back: |g, s, a| {
        let Some(y) = car(s, a) else { return };
        // its cables, from the top of the screen
        let seen = if a.is_out() { on(a.o, 0.2, 0.6) - on(a.o, 1.5, 0.6) } else { 1.0 - on(a.t, 3.6, 0.6) };
        let c = s.centre();
        for x in [-50.0, -38.0, 38.0, 50.0] {
            let end = s.roof() + y;
            g.along(&[(c + x, s.sky - 20.0), (c + x, end)], See(0xBEC8DE, 0.55 * cl(seen)), 2.2);
        }
    },
    in_over: |g, s, i, a| {
        let lit = (1.0 - on(a.t, 4.1, 0.7)) * if a.is_out() { 0.0 } else { 1.0 } + on(a.o, -0.25, 0.5);
        if lit <= 0.0 {
            return;
        }
        let ((h, c, half), open) = (row(s, i), if a.is_out() { 1.0 - on(a.o, SHUT, 0.65) } else { sp(a.t, OPEN, 0.95, 2.6) });
        // (where the doors meet, from this window's left)
        let (c, slide) = (c - h.0 + 125.0, open * (half - 6.0));
        g.on(0.0, 0.0, 0.0, 1.0, cl(lit), |g| {
            if open < 0.995 {
                for d in [-1.0, 1.0] {
                    for k in 0..(half / 250.0).ceil() as usize {
                        g.on(c + d * (slide + k as f32 * 250.0), 0.0, 0.0, 1.0, 1.0, |g| if d < 0.0 { g.flipped(door) } else { door(g) });
                    }
                }
            }
            g.fill("M0 0L250 0L250 40L0 40Z", Line([0.0, 0.0, 0.0, 40.0], &[0x59617A, 0x343B52]));
            g.fill("M0 37L250 37L250 40L0 40Z", See(0x141826, 0.7));
            // which floor it's at
            g.on(c, 0.0, 0.0, 1.0, 1.0, |g| {
                g.at = g.at.pre_scale(s.side, 1.0);
                g.round([-46.0, 7.0, 92.0, 26.0], 6.0, One(0x12151F), No, 0.0);
                g.on(12.0, 21.0, 0.0, 1.0, 1.0, |g| g.words(floor(a), 19.0, 0xFFC46B, |_| 0.0));
                let moving = if a.is_out() { a.o > 0.7 } else { a.t < 3.3 };
                g.on(-20.0, 20.0, if a.is_out() { PI } else { 0.0 }, 1.0, 1.0, |g| g.fill("M-7 5L0-6L7 5Z", One(if moving { 0xFFC46B } else { 0x5A4A34 })));
            });
        });
    },
    sound: |b, _, out| {
        use Noise::{Hiss, Sine};
        if out {
            b.at(SHUT, 500.0, 900.0, 480, 0.05, Hiss);
            b.at(0.65, 1047.0, 1045.0, 300, 0.09, Sine);
            for i in 0..13 {
                let k = i as f32 * 0.09;
                b.at(0.95 + k, mix(118.0, 85.0, k), mix(117.0, 84.0, k), 95, 0.08 * (1.0 - k * 0.7), Sine);
            }
            return;
        }
        for (t, f, to, ms, v, w) in [(1.08, 700.0, 500.0, 50, 0.12, Hiss), (1.1, 988.0, 988.0, 160, 0.1, Sine), (3.26, 1318.0, 1315.0, 480, 0.13, Sine), (3.4, 1047.0, 1045.0, 620, 0.12, Sine), (3.48, 900.0, 500.0, 480, 0.05, Hiss)] {
            b.at(t, f, to, ms, v, w);
        }
        for i in 0..15 {
            let k = i as f32 * 0.09;
            let f = mix(95.0, 120.0, (k * 2.3).sin());
            b.at(1.85 + k, f, f + 1.0, 95, (0.08 * (PI * (k / 1.35 * 0.9 + 0.08)).sin()).max(0.0), Sine);
        }
    },
    ..NONE
};

/// How far below their places they all are.
fn car(s: &Stage, a: T) -> Option<f32> {
    let (u, v, top) = (sp(a.t, 1.75, 1.5, 2.6), ease((a.o - 0.85) / 1.35), s.roof() + 125.0);
    if a.t < 1.75 || v >= 1.0 {
        return None;
    }
    Some(mix(s.floor + 232.0 - top, 0.0, u) + (s.floor + 247.0 - top) * v)
}
/// A guest's place, the middle of those in its row, and half as far as they reach.
fn row(s: &Stage, i: usize) -> ((f32, f32), f32, f32) {
    let h = s.homes[i];
    let (a, b) = s.homes.iter().filter(|o| (o.1 - h.1).abs() < 2.0).fold((f32::MAX, f32::MIN), |m, o| (m.0.min(o.0), m.1.max(o.0)));
    (h, (a + b) / 2.0, (b - a) / 2.0 + 125.0)
}
fn floor(a: T) -> &'static str {
    match a {
        a if a.is_out() => if a.o < 1.2 { "G" } else if a.o < 1.6 { "B1" } else { "B2" },
        a if a.t < 2.25 => "B2",
        a if a.t < 2.8 => "B1",
        _ => "G",
    }
}
/// The right hand door: its edge is at 0.
fn door(g: &mut Ink) {
    g.fill("M0 40L250 40L250 254L0 254Z", Line([0.0, 0.0, 250.0, 0.0], &[0xEEF2FA, 0xC3CBDC, 0xDDE3EF, 0xA4AEC6]));
    g.round([30.0, 66.0, 190.0, 160.0], 8.0, No, See(0x5A6684, 0.35), 2.4);
    g.round([33.0, 69.0, 190.0, 160.0], 8.0, No, See(0xFFFFFF, 0.5), 1.6);
    g.fill("M0 40L4 40L4 254L0 254Z", See(0x323A52, 0.55));
}
fn button(g: &mut Ink, x: f32, y: f32, lit: f32, down: f32) {
    g.round([x - 27.0, y - 40.0, 54.0, 80.0], 11.0, Line([x - 27.0, 0.0, x + 27.0, 0.0], &[0xC9D0E0, 0xF3F6FC, 0x9AA5BE]), No, 0.0);
    g.oval(x, y, 46.0, 46.0, Round([x, y, 46.0], &[(0xFFC45A, 0.55 * lit), (0xFFC45A, 0.0)]));
    g.oval(x, y, 18.0, 18.0, One(0x59617A));
    let r = 15.5 - down * 0.5;
    g.oval(x, y + down * 0.4, r, r, One(if lit > 0.5 { 0xFFE0A0 } else { 0xEEF1F8 }));
    g.on(x, y, 0.0, 1.0, 1.0, |g| g.fill("M-7 4L0-7L7 4Z", One(if lit > 0.5 { 0xC8721F } else { 0x59617A })));
    for q in [-18.0, 18.0] {
        g.oval(x + q, y - 32.0, 2.0, 2.0, One(0x7C869E));
    }
}
