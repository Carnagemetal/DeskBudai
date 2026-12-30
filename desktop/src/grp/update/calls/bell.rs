//! The Dinner Bell: ding ding! Nobody has ever arrived faster, or in a bib.

use super::*;
use Fill::*;

const DINGS: [f32; 3] = [1.2, 1.6, 2.0];
/// The one that says it's over.
const LAST: f32 = 0.4;

pub const CALL: Call = Call {
    name: "The Dinner Bell",
    second: true,
    lean: 0.00013,
    out: 2.4,
    eyes: |s, who, a, e| {
        let u = keys(a.t, &[(0.45, 0.0), (1.0, 1.0), (2.6, 1.0), (3.2, 0.0)]);
        match who {
            Role::Caller => {
                // (it pulls the rope with its teeth)
                e.y += DINGS.iter().map(|t| 13.0 * bump(a.t, t - 0.1, t + 0.26)).sum::<f32>() + 13.0 * bump(a.o, LAST - 0.1, LAST + 0.26);
                e.y += 36.0 * (u + keys(a.o, &[(-0.2, 0.0), (0.25, 1.0), (1.2, 1.0), (1.7, 0.0)]));
                e.size = 1.0 - 0.06 * u;
            }
            Role::Other(_) => e.x -= 14.0 * u,
            Role::Guest(i) => {
                e.y -= 16.0;
                e.x += 14.0 * (on(a.o, 0.8, 0.4) - 1.0 + on(a.t, 3.3 + s.nth(i, 0.2), 0.5));
                e.joy = e.joy.max(0.55 * bump(a.o, 0.3, 1.2));
            }
        }
    },
    place: |s, i, a| {
        let (h, begin, end) = (s.homes[i], 2.15 + s.nth(i, 0.22), 0.75 + s.back(i, 0.2));
        if a.t < begin || a.o >= end + 1.25 {
            return None;
        }
        if a.o < end {
            let (u, w) = (cl((a.t - begin) / 1.3), slowing(a.t, begin, 1.3));
            let y = h.1 - 10.0 * (1.0 - (w * TAU * 3.0).cos()) * (1.0 - w) * cl(u * 4.0);
            return Some(Spot { x: mix(s.right + 285.0, h.0, w), y, size: 1.0, lean: 0.10 * bump(a.t, begin + 0.75, begin + 1.55) });
        }
        let y = h.1 - 6.0 * (1.0 - (cl((a.o - end) / 1.25) * TAU * 4.0).cos()) * cl((a.o - end) * 3.0);
        Some(Spot { x: mix(h.0, s.right + 305.0, going(a.o, end, 1.25)), y, size: 1.0, lean: 0.0 })
    },
    under: |g, s, a| {
        let r = Ripple { col: 0xFFE08A, far: 760.0, long: 1.6, way: 0.3, wide: 1.5 };
        for t in DINGS {
            ripple(g, (s.mid, 40.0), a.t, t, &r);
        }
        ripple(g, (s.mid, 40.0), a.o, LAST, &r);
    },
    over: |g, s, a| {
        let u = sp(a.t, 0.4, 0.95, 3.0) * (1.0 - on(a.t, 2.75, 0.6)) + on(a.o, -0.25, 0.5) * (1.0 - on(a.o, 1.15, 0.55));
        if u <= 0.0 {
            return;
        }
        let swings = |by: f32| swing(a.t - by, 1.05, 0.42) + swing(a.o - by, 0.2, 0.36);
        let (turn, clap, top) = (swings(0.0), -26.0 * swings(0.1), -86.0 * (1.0 - u) - 6.0);
        let (sn, cs) = turn.sin_cos();
        let (kx, ky) = (s.mid + clap * cs - 61.0 * sn, top + 61.0 * cs + clap * sn);
        let (mx, my) = s.mouth(a, 0.0, 56.0);
        let end = mix(-20.0, my, u);
        g.shape(|p| {
            p.move_to(kx, ky);
            p.quad_to(mix(kx, mx, 0.3), mix(ky, my, 0.6), mx, end);
        }, No, One(0xC9A56A), 3.0);
        g.round([mx - 5.0, end - 3.0, 10.0, 14.0], 4.0, One(0xE9685F), No, 0.0);
        g.on(s.mid, top, turn, 1.0, 1.0, |g| {
            g.line("M0-20L0 12", One(0xC9A56A), 4.0);
            g.on(0.0, 12.0, 0.0, 1.0, 1.0, |g| bell(g, clap));
        });
    },
    in_under: |g, s, i, a| {
        let e = s.eye(Role::Guest(i), a);
        let lean = s.spot(i, a).map_or(0.0, |p| p.lean);
        g.on(125.0 + e.x, 164.0 + e.y + 2.0 * (a.on() * 9.0).sin() * (1.0 - on(a.t, 3.2 + s.nth(i, 0.2), 0.6)), e.roll - lean * 0.9, 1.0, 1.0, bib);
    },
    sound: |b, _, out| {
        use Noise::{Hiss, Sine};
        for t in if out { &[LAST][..] } else { &DINGS[..] } {
            for (f, to, ms, v) in [(1318.0, 1315.0, 700, 0.13), (2637.0, 2630.0, 420, 0.06), (3300.0, 3290.0, 160, 0.03)] {
                b.at(*t, f, to, ms, v, Sine);
            }
        }
        if !out {
            for i in 0..5 {
                b.at(2.45 + i as f32 * 0.15, 180.0, 110.0, 50, 0.12 - 0.012 * i as f32, Hiss);
            }
            b.at(3.15, 900.0, 260.0, 260, 0.06, Hiss);
        }
    },
    ..NONE
};

fn swing(t: f32, a: f32, far: f32) -> f32 {
    let u = t - a;
    if u <= 0.0 { 0.0 } else { far * (u * 4.0).min(1.0) * (-u * 0.95).exp() * (u * TAU * 1.25).sin() }
}
/// The bell, hanging from (0, 0), with its clapper that far over.
fn bell(g: &mut Ink, clap: f32) {
    g.oval(clap, 49.0, 7.0, 7.0, Round([clap - 2.0, 46.0, 9.0], &[(0xC89A45, 1.0), (0x6E4A14, 1.0)]));
    g.fill("M0 0C20 0 24 14 25 28C26 38 32 42 37 47L-37 47C-32 42-26 38-25 28C-24 14-20 0 0 0Z", Line([-36.0, 0.0, 36.0, 0.0], &[0x9A6A1E, 0xF6CF68, 0xFFF1B8, 0xE0A93C, 0x8A5A16]));
    g.round([-39.0, 44.0, 78.0, 6.0], 3.0, Line([-39.0, 0.0, 39.0, 0.0], &[0x8A5A16, 0xFFE08A, 0xE0A93C, 0x8A5A16]), No, 0.0);
    g.oval(0.0, -2.0, 6.0, 5.0, One(0xC28F33));
}
/// A checked bib, tied round the neck it hasn't got.
fn bib(g: &mut Ink) {
    const EDGE: &str = "M-40 0Q0 12 40 0C46 30 34 58 0 60C-34 58-46 30-40 0Z";
    g.fill(EDGE, One(0xFBF7F2));
    // the checks, each as far as the bib's edge
    let half = |y: f32| if y < 24.0 { 40.0 + y * 0.07 } else { 41.5 * (1.0 - ((y - 24.0) / 36.0).powi(2)).max(0.0).sqrt() };
    let red = |g: &mut Ink, x0: f32, x1: f32, y0: f32, y1: f32| {
        let edge = |x: f32, y: f32| (x.clamp(-half(y), half(y)), y.max(12.0 * (0.5 - (x / 40.0).powi(2) * 0.5).max(0.0)));
        let n = 5;
        let y = |j: i32| mix(y0, y1, j as f32 / n as f32);
        let l: Vec<(f32, f32)> = (0..=n).map(|j| edge(x0, y(j))).chain((0..=n).rev().map(|j| edge(x1, y(j)))).collect();
        g.poly(&l, See(0xDE524E, 0.5));
    };
    for i in [-4, -2, 0, 2, 4] {
        red(g, i as f32 * 10.0, i as f32 * 10.0 + 10.0, 0.0, 59.0);
    }
    for j in [0, 2, 4] {
        red(g, -50.0, 50.0, j as f32 * 10.0, j as f32 * 10.0 + 10.0);
    }
    g.fill(EDGE, LineSee([-46.0, 0.0, 46.0, 0.0], &[(0x140A28, 0.25), (0x140A28, 0.0), (0x140A28, 0.25)]));
    g.line(EDGE, One(0xE6726C), 2.4);
    g.line("M-40 0Q-56-14-60-30M40 0Q56-14 60-30", One(0xE6726C), 3.0);
}
