//! The Fishing Rod: a cast across to the system tray, a bite, and up they come. One is hooked, the others hold on.

use super::*;
use crate::grp::update::pen::blend;
use Fill::*;

/// When the first one is pulled out.
const PULL: f32 = 3.0;

pub const CALL: Call = Call {
    name: "The Fishing Rod",
    lean: 0.00003,
    out: 2.0,
    eyes: |s, who, a, e| {
        let t = a.t;
        match who {
            Role::Caller => {
                let (u, h) = (up(t), heave(t));
                e.x -= 30.0 * u + 10.0 * h;
                e.y -= 8.0 * u + 4.0 * h;
                e.size = 1.0 - 0.06 * u;
                e.roll = -0.09 * bump(t, 1.1, 1.75) + 0.05 * bump(t, 1.6, 2.2) - 0.10 * h;
                e.open *= 1.0 - 0.4 * h;
            }
            Role::Guest(i) => {
                let late = s.nth(i, 0.2);
                e.y += 9.0 * bump(t, PULL + 0.2 + late, PULL + 1.3 + late);
                e.open *= 1.0 + 0.06 * bump(t, PULL + late, PULL + 1.2 + late);
                blink(e, t, 4.2 + late);
            }
            Role::Other(_) => {}
        }
    },
    place,
    front: |g, s, a| {
        let u = up(a.t);
        if u <= 0.0 {
            return;
        }
        // (while it goes up and down, only what's in the window can be seen of it)
        if a.t < 1.0 || a.t > 4.2 {
            let far = 30_000.0;
            g.only([s.mid - far, 250.0 - far, 2.0 * far, far], |g| tackle(g, s, a, u));
        } else {
            tackle(g, s, a, u);
        }
        for t in [2.13, 2.72] {
            ripple(g, (s.tray.0, s.tray.1 - 22.0), a.t, t, &Ripple { col: 0xC8E1FF, far: 70.0, long: 0.8, way: -PI / 2.0, wide: 1.4 });
        }
    },
    sound: |b, _, out| {
        use Noise::{Hiss, Sine};
        let l: &[(f32, f32, f32, i32, f32, Noise)] = if out {
            &[(0.6, 380.0, 700.0, 300, 0.08, Sine), (1.5, 700.0, 240.0, 180, 0.11, Sine), (1.75, 660.0, 220.0, 180, 0.1, Sine)]
        } else {
            &[(1.4, 300.0, 1500.0, 420, 0.09, Hiss), (2.13, 900.0, 300.0, 120, 0.12, Sine), (2.5, 520.0, 340.0, 90, 0.1, Sine), (2.76, 520.0, 300.0, 110, 0.12, Sine), (3.0, 200.0, 900.0, 420, 0.1, Hiss), (3.05, 300.0, 760.0, 340, 0.1, Sine), (3.28, 340.0, 820.0, 340, 0.09, Sine), (4.15, 190.0, 115.0, 90, 0.14, Sine), (4.4, 185.0, 110.0, 90, 0.14, Sine)]
        };
        for (t, f, to, ms, v, w) in l {
            b.at(*t, *f, *to, *ms, *v, *w);
        }
    },
    ..NONE
};

fn up(t: f32) -> f32 {
    sp(t, 0.35, 0.9, 3.0) * (1.0 - on(t, 4.25, 0.6))
}
fn heave(t: f32) -> f32 {
    bump(t, 2.92, 4.1)
}
fn place(s: &Stage, i: usize, a: T) -> Option<Spot> {
    let (h, tray) = (s.homes[i], s.tray);
    let (begin, end) = (PULL + s.nth(i, 0.2), 0.55 + s.back(i, 0.24));
    if a.t < begin {
        return None;
    }
    if a.o < end {
        let (u, k) = (sp(a.t, begin, 1.5, 2.6), i.min(1) as f32);
        let (x, y) = bez([tray, (tray.0 + 10.0 + 60.0 * k, tray.1 - 310.0), (h.0 + 190.0 - 70.0 * k, h.1 - 220.0), h], u);
        // (they swing on the line)
        let lean = mix(-0.08, 0.10, k) * ((a.t - begin) * 5.0).sin() * bump(a.t, begin, begin + 1.5);
        return Some(Spot { x, y, size: mix(0.07, 1.0, cl(u).powf(0.8)), lean });
    }
    let u = ease((a.o - end) / 1.02);
    let (x, y) = bez([h, (h.0 + 90.0, h.1 - 235.0), (tray.0 + 10.0, tray.1 - 490.0), tray], u);
    (u < 1.0).then_some(Spot { x, y, size: mix(1.0, 0.06, u.powf(1.3)), lean: 0.0 })
}
/// The rod, bent as it's pulled, its reel, the line and the float.
fn tackle(g: &mut Ink, s: &Stage, a: T, up: f32) {
    let t = a.t;
    let (h, tray, e) = (heave(t), s.tray, s.eye(Role::Caller, a));
    const LONG: f32 = 250.0;
    let bend = keys(t, &[(1.05, 0.0), (1.4, -1.0), (1.75, 0.5), (2.2, 0.0)]) + 1.5 * h + 0.3 * bump(t, 2.45, 2.7) + 0.45 * bump(t, 2.72, 2.96);
    let turn = -0.80 - 0.42 * keys(t, &[(1.0, 0.0), (1.4, 1.0), (1.75, 0.0)]) - 0.16 * h;
    let foot = (s.mid + e.x + 28.0, EYES + e.y + 88.0 + (1.0 - up) * 110.0);
    let off = |turn: f32, far: f32| (foot.0 + turn.cos() * far, foot.1 + turn.sin() * far);
    let mid = off(turn, LONG * 0.55);
    let tip = off(turn + 0.2 * bend + 0.04, LONG * (1.0 - 0.03 * bend.abs()));
    // the float: in the air, bobbing at the tray, on the one it has hooked, and back at the rod
    let bob = (tray.0, tray.1 - 16.0 + 2.0 * (t * 3.0).sin() + 7.0 * bump(t, 2.45, 2.7) + 11.0 * bump(t, 2.7, 3.05));
    let cast = ease((t - 1.5) / 0.65);
    let hook = if t < PULL {
        (mix(tip.0 + 3.0, bob.0, cast), mix(tip.1 + 34.0, bob.1, cast) - 150.0 * (PI * cast).sin())
    } else {
        let (w, k, off) = (place(s, 0, a), on(t, PULL, 0.14), on(t, 4.0, 0.5));
        let w = w.map_or(s.homes[0], |w| (w.x, w.y - 125.0 * w.size - 8.0));
        (mix(mix(bob.0, w.0, k), tip.0 + 4.0, off), mix(mix(bob.1, w.1, k), tip.1 + 40.0, off))
    };
    let sag = mix(6.0, 70.0, cast) * (1.0 - on(t, 2.72, 0.25)) + 3.0;
    g.shape(|p| {
        p.move_to(tip.0, tip.1);
        p.quad_to((tip.0 + hook.0) / 2.0, (tip.1 + hook.1) / 2.0 + sag, hook.0, hook.1);
    }, No, See(0xE8EEFA, 0.85), 1.5);
    let along = |u: f32| {
        let q = |a: f32, b: f32, c: f32| mix(mix(a, b, u), mix(b, c, u), u);
        (q(foot.0, mid.0, tip.0), q(foot.1, mid.1, tip.1))
    };
    for i in 0..26 {
        let u = i as f32 / 26.0;
        let col = match i {
            0..5 => 0xC98F5A,
            9 | 16 => 0xE9685F,
            _ => blend(0x7C4A22, 0xF0D2A2, u),
        };
        g.along(&[along(u), along((i as f32 + 1.15) / 26.0)], One(col), mix(10.0, 2.2, u.powf(0.6)));
    }
    let reel = off(turn, 36.0);
    g.on(reel.0, reel.1, if t < 2.1 { 0.0 } else { -9.0 * sp(t, PULL, 1.1, 3.0) }, 1.0, 1.0, |g| {
        g.oval(0.0, 0.0, 12.0, 12.0, Round([-3.0, -3.0, 14.0], &[(0xEEF1F8, 1.0), (0x7C869E, 1.0)]));
        g.line("M0 0L14 0", One(0x3A4152), 3.0);
        g.oval(14.0, 0.0, 3.6, 3.6, One(0x3A4152));
    });
    g.on(hook.0, hook.1, 0.12 * (t * 3.0).sin(), 1.0, 1.0, |g| {
        g.shape(|p| {
            p.move_to(0.0, 8.0);
            p.line_to(0.0, 15.0);
            ink::arc(p, -5.0, 15.0, 5.0, 0.0, PI * 0.95, true);
        }, No, One(0xD5DBE8), 2.4);
        for (from, col) in [(PI, 0xE9685F), (0.0, 0xF6F6F8)] {
            g.shape(|p| {
                ink::arc(p, 0.0, 0.0, 8.0, from, from + PI, false);
                p.close();
            }, One(col), No, 0.0);
        }
    });
}
