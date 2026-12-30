//! The Whistle: a deep breath, two sharp blasts, and they swoop in. A short peep sends them home.

use super::*;
use Fill::*;

/// When it blows, and how long for: twice to call them, once to send them home.
const BLASTS: [(f32, f32); 2] = [(1.2, 0.3), (1.75, 0.55)];
const PEEP: (f32, f32) = (0.4, 0.2);

pub const CALL: Call = Call {
    name: "The Whistle",
    out: 2.3,
    eyes: |_, who, a, e| match who {
        Role::Caller => {
            let (u, b, n) = (up(a), blown(a), breath(a));
            e.x += -30.0 * u - 7.0 * n + 9.0 * b;
            e.y += -20.0 * u - 9.0 * n + 4.0 * b;
            e.size = 1.0 - 0.07 * u;
            e.roll = -0.07 * n + 0.075 * b;
            e.open *= (1.0 + 0.07 * n) * (1.0 - 0.55 * b);
        }
        Role::Other(_) => e.open *= 1.0 - 0.35 * blown(a),
        Role::Guest(i) => {
            let t = a.t - i as f32 * 0.35;
            e.x += 16.0 * (on(a.o, 0.7, 0.4) - 1.0 + on(t, 3.4, 0.7));
            e.y += 8.0 * bump(t, 3.75, 4.3);
            blink(e, t, 3.95);
        }
    },
    place: |s, i, a| {
        let (h, begin, end) = (s.homes[i], 2.25 + s.nth(i, 0.35), 0.7 + s.back(i, 0.2));
        if a.t < begin || a.o >= end + 1.2 {
            return None;
        }
        let (x, y) = if a.o < end {
            bez([(s.right + 285.0, s.sky - 113.0), (s.right + 105.0, h.1 + 205.0), (h.0 + 200.0, h.1 + 140.0), h], slowing(a.t, begin, 1.75))
        } else {
            bez([h, (h.0 + 90.0, h.1 + 105.0), (s.right + 45.0, h.1 + 175.0), (s.right + 305.0, s.sky - 153.0)], going(a.o, end, 1.2))
        };
        Some(Spot { x, y, size: 1.0, lean: 0.0 })
    },
    under: |g, s, a| {
        let at = s.mouth(a, 72.0, 70.0);
        for t in [1.22, 1.38, 1.78, 1.95, 2.12] {
            ripple(g, at, a.t, t, &LOUD);
        }
        ripple(g, at, a.o, 0.42, &LOUD);
    },
    over: |g, s, a| {
        let (u, b) = (up(a), blown(a));
        if u > 0.0 {
            s.held(g, a, |g| g.on(50.0, 68.0 + (1.0 - u) * 120.0, 0.10 + 0.35 * (1.0 - u) + 0.012 * (a.on() * 52.0).sin() * b, 1.12, u * 3.0, whistle));
        }
    },
    sound: |b, _, out| {
        let mut blast = |(a, long): (f32, f32)| {
            for k in 0..(long / 0.04).round() as i32 {
                b.at(a + k as f32 * 0.04, if k % 2 == 1 { 2180.0 } else { 2300.0 }, 2260.0, 44, 0.13, Noise::Sine);
            }
        };
        if out {
            blast(PEEP);
            b.at(0.6, 380.0, 1300.0, 900, 0.06, Noise::Hiss);
            return;
        }
        BLASTS.into_iter().for_each(blast);
        for (t, f, to, ms, v, w) in [(0.85, 500.0, 900.0, 260, 0.03, Noise::Hiss), (1.43, 500.0, 900.0, 240, 0.03, Noise::Hiss), (2.3, 1300.0, 380.0, 1100, 0.07, Noise::Hiss), (2.65, 1200.0, 360.0, 1100, 0.06, Noise::Hiss), (3.9, 200.0, 120.0, 90, 0.14, Noise::Sine), (4.25, 190.0, 115.0, 90, 0.14, Noise::Sine)] {
            b.at(t, f, to, ms, v, w);
        }
    },
    ..NONE
};

fn up(a: T) -> f32 {
    sp(a.t, 0.35, 0.8, 3.0) * (1.0 - on(a.t, 2.6, 0.55)) + on(a.o, -0.3, 0.4) * (1.0 - on(a.o, 0.8, 0.5))
}
fn blown(a: T) -> f32 {
    BLASTS.iter().map(|b| blow(a.t, b.0, b.1)).sum::<f32>() + blow(a.o, PEEP.0, PEEP.1)
}
/// The breath before each.
fn breath(a: T) -> f32 {
    let one = |t: f32, b: f32| keys(t, &[(b - 0.42, 0.0), (b - 0.12, 1.0), (b + 0.03, 0.0)]);
    BLASTS.iter().map(|b| one(a.t, b.0)).sum::<f32>() + one(a.o, PEEP.0)
}
fn whistle(g: &mut Ink) {
    let body = |b: &mut tiny_skia::PathBuilder| {
        ink::svg(b, "M-46-20L6-20");
        ink::arc(b, 6.0, 4.0, 24.0, -PI / 2.0, PI * 0.86, true);
        ink::svg(b, "Q-20-2-46-2Z");
    };
    g.shape(body, Line([0.0, -22.0, 0.0, 30.0], &[0xFFFFFF, 0xD5DBE8, 0x8D96AC, 0xC4CBDA]), One(0x6D7690), 1.2);
    g.fill("M-16-20L-4-20L-10-9Z", One(0x20242F));
    g.oval(6.0, 5.0, 13.0, 13.0, Round([2.0, 0.0, 17.0], &[(0x4A5268, 1.0), (0x1B1F2B, 1.0)]));
    g.ring(6.0, 5.0, 13.0, 13.0, See(0xFFFFFF, 0.35), 1.2);
    g.line("M-42-16L2-16", See(0xFFFFFF, 0.9), 2.4);
    g.ring(34.0, 8.0, 6.0, 6.0, One(0xAEB6C8), 3.0);
}
