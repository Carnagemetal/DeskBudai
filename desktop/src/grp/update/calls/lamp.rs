//! The Searchlight: a pair of eyes shines in the sky, and help floats down. Balloons take them home.

use super::*;
use Fill::*;

pub const CALL: Call = Call {
    name: "The Searchlight",
    second: true,
    out: 3.0,
    eyes: |s, who, a, e| {
        let u = keys(a.t, &[(1.0, 0.0), (1.5, 1.0), (2.9, 1.0), (3.5, 0.0)]);
        match who {
            Role::Caller => {
                e.y -= 14.0 * u;
                e.x += 12.0 * u;
            }
            Role::Other(_) => e.y -= 24.0 * u,
            Role::Guest(i) => {
                let land = lands(s, i);
                if a.t < land {
                    e.y += 10.0 * cl((land - a.t) / 2.1 * 2.2);
                    blink(e, a.t, land - 0.9);
                }
                e.y += 12.0 * cl(rises(s, i, a) * 3.0);
            }
        }
    },
    lean: 0.0,
    place: |s, i, a| {
        let (h, n) = (s.homes[i], i as f32);
        let (u, v) = ((a.t - lands(s, i) + 2.1) / 2.1, rises(s, i, a));
        if u <= 0.0 || v >= 1.0 {
            return None;
        }
        // (from above the top of the screen, however far that is)
        let high = 740f32.max(h.1 - s.sky + 260.0);
        if v > 0.0 {
            return Some(Spot { x: h.0 + 16.0 * (v * 6.0).sin() * v, y: h.1 - (high + 60.0) * v * v * (1.6 - 0.6 * v), size: 1.0, lean: 0.05 * (v * 6.0 + 0.7).sin() * v });
        }
        if u >= 1.0 {
            return Some(Spot { x: h.0, y: h.1 + 5.0 * bump(a.t, lands(s, i), lands(s, i) + 0.38), size: 1.0, lean: 0.0 });
        }
        let d = 1.0 - u;
        let q = cl(d * 2.2).powi(2);
        let w = d * 6.4 + n * 1.5;
        Some(Spot { x: h.0 + 26.0 * w.sin() * q, y: h.1 - high * d * d * (1.55 - 0.55 * d), size: 1.0, lean: 0.075 * (w + 0.9).sin() * q })
    },
    under: |g, s, a| light(g, s, a.t),
    back: |g, s, a| light(g, s, a.t),
    front: |g, s, a| {
        for i in 0..s.n() {
            let (land, col) = (lands(s, i), s.cols[i]);
            let Some(p) = s.spot(i, a) else { continue };
            g.on(p.x, p.y, p.lean, 1.0, 1.0, |g| {
                if a.t < land + 0.9 {
                    sky::chute(g, 1.0, on(a.t, land - 0.02, 0.85), col);
                }
                let begin = 0.1 + i as f32 * s.step(0.15);
                if a.o > begin {
                    sky::balloon(g, a.on(), i, sp(a.o, begin, 0.85, 3.0), col);
                }
            });
        }
    },
    sound: |b, s, out| {
        use Noise::{Hiss, Sine};
        if out {
            for (t, f, to, ms, v) in [(0.1, 260.0, 520.0, 380, 0.09), (0.25, 300.0, 580.0, 380, 0.09), (0.7, 330.0, 900.0, 1000, 0.07)] {
                b.at(t, f, to, ms, v, Sine);
            }
            return;
        }
        for (t, f, to, ms, v, w) in [(0.8, 300.0, 140.0, 70, 0.2, Hiss), (0.9, 120.0, 130.0, 1400, 0.09, Sine), (1.15, 392.0, 392.0, 380, 0.09, Sine), (1.5, 523.0, 523.0, 380, 0.09, Sine), (1.85, 784.0, 784.0, 700, 0.09, Sine), (2.1, 700.0, 350.0, 1500, 0.05, Hiss)] {
            b.at(t, f, to, ms, v, w);
        }
        for i in 0..s.n() {
            b.at(lands(s, i) - 0.05, 170.0, 88.0, 140, 0.2, Sine);
        }
    },
    ..NONE
};

fn lands(s: &Stage, i: usize) -> f32 {
    3.75 + s.nth(i, 0.45)
}
fn rises(s: &Stage, i: usize, a: T) -> f32 {
    cl((a.o - 0.75 - s.nth(i, 0.22)) / 2.0)
}
/// The lamp in the corner of the caller's window, its beam, and what it shines on the sky.
fn light(g: &mut Ink, s: &Stage, t: f32) {
    let (up, on) = (sp(t, 0.4, 0.9, 3.0) * (1.0 - on(t, 3.6, 0.6)), keys(t, &[(1.0, 0.0), (1.35, 1.0), (3.1, 1.0), (3.6, 0.0)]));
    if up <= 0.0 {
        return;
    }
    let left = s.mid - 125.0;
    let (ax, ay, sx, sy) = (left + 62.0, 206.0, left + 352.0 + 7.0 * (t * 1.1).sin(), s.top - 104.0);
    let turn = (sy - ay).atan2(sx - ax);
    if on > 0.0 {
        let n = (-turn.sin(), turn.cos());
        for q in 0..4 {
            let f = 1.0 - q as f32 * 0.2;
            let edge = |x: f32, y: f32, w: f32| (x + n.0 * w * f, y + n.1 * w * f);
            g.poly(&[edge(ax, ay, 9.0), edge(sx, sy, 46.0), edge(sx, sy, -46.0), edge(ax, ay, -9.0)], LineSee([ax, ay, sx, sy], &[(0xFFECAA, 0.20 * on), (0xFFECAA, 0.05 * on)]));
        }
        g.oval(sx, sy, 104.0, 72.0, Round([sx, sy, 104.0], &[(0xFFF0BE, 0.42 * on), (0xFFF0BE, 0.0)]));
        g.oval(sx, sy, 66.0, 45.0, See(0xFFF3C8, 0.96 * on));
        for q in [-19.0, 19.0] {
            g.on(sx + q, sy, if q < 0.0 { 0.2 } else { 0.08 }, 1.0, 1.0, |g| g.oval(0.0, 0.0, 10.0, 17.0, See(0x1A1C3E, on)));
        }
    }
    let y = (1.0 - up) * 90.0;
    g.round([ax - 12.0, 212.0 + y, 24.0, 50.0], 5.0, Line([ax - 12.0, 0.0, ax + 12.0, 0.0], &[0x59617A, 0x2A3042]), No, 0.0);
    g.on(ax, ay + y, turn, 1.0, 1.0, |g| {
        g.round([-26.0, -17.0, 44.0, 34.0], 9.0, Line([0.0, -17.0, 0.0, 17.0], &[0x8E98B4, 0x4B546E, 0x2E3548]), No, 0.0);
        let glass = [(0xFFFFFF, 1.0), (0xFFECAA, 1.0)];
        g.oval(18.0, 0.0, 6.0, 17.0, if on > 0.0 { Round([18.0, 0.0, 18.0], &glass) } else { One(0xC9D0E0) });
    });
}
