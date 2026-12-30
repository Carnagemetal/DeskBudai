//! The Paper Plane: an invitation goes out by plane, and the answer flies back with two aboard. (More of them come on more
//! planes.)

use super::*;
use crate::grp::update::pen::blend;
use Fill::*;

/// When the first plane is over its two's places, there and back. It stops there this long, and they hop off or on.
const COMES: f32 = 3.6;
const GOES: f32 = 0.75;
const STOP: f32 = 0.55;
const SMALL: f32 = 0.42;

pub const CALL: Call = Call {
    name: "The Paper Plane",
    second: true,
    lean: 0.0,
    out: 2.8,
    eyes: |s, who, a, e| {
        let t = a.t;
        if let Role::Guest(i) = who {
            e.x += mix(if a.is_out() { 14.0 } else { -14.0 }, 0.0, seated(s, i, a));
            return;
        }
        match who {
            Role::Caller => {
                let u = keys(t, &[(0.4, 0.0), (0.9, 1.0), (1.7, 1.0), (2.2, 0.0)]);
                e.y -= 20.0 * u;
                e.size = 1.0 - 0.06 * u;
                e.x += 12.0 * bump(t, 1.4, 2.4);
            }
            _ => e.x -= 14.0 * keys(t, &[(0.6, 0.0), (1.0, 1.0), (1.5, 1.0), (2.1, 0.0)]),
        }
        let late = s.late();
        e.y -= 22.0 * (keys(t, &[(1.7, 0.0), (2.2, 1.0), (3.5 + late, 1.0), (4.1 + late, 0.0)]) + keys(a.o, &[(0.05, 0.0), (0.45, 1.0), (1.2, 1.0), (1.8, 0.0)]));
    },
    place: |s, i, a| {
        let (h, u) = (s.homes[i], seated(s, i, a));
        if u >= 1.0 {
            return Some(Spot { x: h.0, y: h.1, size: 1.0, lean: 0.0 });
        }
        let p = flies(s, i / 2, a)?;
        let (lx, ly) = (if i % 2 == 0 { -24.0 } else { 84.0 }, -78.0);
        let (sn, c) = p.lean.sin_cos();
        let (x, y) = (p.x + lx * c - ly * sn, p.y + lx * sn + ly * c);
        Some(Spot { x: mix(x, h.0, u), y: mix(y, h.1, u) - (PI * u).sin() * 70.0, size: mix(SMALL, 1.0, u), lean: p.lean * (1.0 - u) })
    },
    over: |g, s, a| {
        // the sheet folds in the caller's window
        if a.t < 1.35 {
            sheet(g, s, a.t);
        }
    },
    back: |g, s, a| {
        for p in 0..planes(s) {
            let Some(w) = flies(s, p, a) else { continue };
            g.on(w.x, w.y, w.lean, 1.0, 1.0, |g| if a.is_out() { g.flipped(big) } else { big(g) });
        }
    },
    front: |g, s, a| {
        if a.t >= 1.35 {
            sheet(g, s, a.t);
        }
    },
    sound: |b, _, out| {
        use Noise::{Hiss, Sine};
        let l: &[(f32, f32, f32, i32, f32, Noise)] = if out {
            &[(-0.3, 300.0, 650.0, 700, 0.06, Hiss), (0.55, 400.0, 700.0, 180, 0.1, Sine), (0.78, 450.0, 760.0, 180, 0.1, Sine), (1.2, 650.0, 280.0, 1000, 0.06, Hiss)]
        } else {
            &[(0.7, 900.0, 1500.0, 120, 0.05, Hiss), (1.0, 1200.0, 700.0, 110, 0.05, Hiss), (1.3, 400.0, 1300.0, 700, 0.07, Hiss), (2.3, 300.0, 700.0, 1300, 0.06, Hiss), (3.7, 380.0, 640.0, 190, 0.1, Sine), (3.95, 430.0, 700.0, 190, 0.1, Sine), (4.45, 170.0, 90.0, 110, 0.15, Sine), (4.7, 165.0, 85.0, 110, 0.15, Sine)]
        };
        for (t, f, to, ms, v, w) in l {
            b.at(*t, *f, *to, *ms, *v, *w);
        }
    },
    ..NONE
};

fn planes(s: &Stage) -> usize {
    s.n().div_ceil(2)
}
/// How long after the one before it each plane comes.
fn apart(s: &Stage) -> f32 {
    if planes(s) > 1 { s.late().max(0.3) / (planes(s) - 1) as f32 } else { 0.0 }
}
/// How far a guest is from the plane to its place.
fn seated(s: &Stage, i: usize, a: T) -> f32 {
    let (p, k) = ((i / 2) as f32, (i % 2) as f32);
    if a.is_out() {
        let begin = GOES - 0.25 + (planes(s) as f32 - 1.0 - p) * apart(s) + (1.0 - k) * 0.24;
        1.0 - ease((a.o - begin) / 0.85)
    } else {
        ease((a.t - COMES - p * apart(s) - 0.02 - k * 0.24) / 0.95)
    }
}
/// Where plane `p` is: in from the right, slower over their places, and off to the left and up. The way home is the other way.
fn flies(s: &Stage, p: usize, a: T) -> Option<Spot> {
    let two = &s.homes[p * 2..(p * 2 + 2).min(s.n())];
    let (x, y) = (two.iter().map(|h| h.0).sum::<f32>() / two.len() as f32, s.top - 96.0);
    let (over, t) = if a.is_out() { (GOES + (planes(s) - 1 - p) as f32 * apart(s), a.o) } else { (COMES + p as f32 * apart(s), a.t) };
    if t < over - 1.45 || t > over + STOP + 1.35 {
        return None;
    }
    let (left, right) = (s.left, s.right);
    let (to, from) = if a.is_out() {
        let m = (x - 10.0, y);
        ([(left - 540.0, y - 54.0), (m.0 - 490.0, y - 4.0), (m.0 - 180.0, y), m], [m, (m.0 + 160.0, y), (m.0 + 380.0, y - 32.0), (right + 425.0, y - 164.0)])
    } else {
        let m = (x + 10.0, y);
        ([(right + 385.0, y - 139.0), (m.0 + 420.0, y - 32.0), (m.0 + 160.0, y), m], [m, (m.0 - 200.0, y), (m.0 - 510.0, y - 4.0), (left - 340.0, y - 54.0)])
    };
    let (l, u) = if t < over { (to, 1.0 - (1.0 - cl((t - over + 1.45) / 1.45)).powf(1.9)) } else { (from, cl((t - over - STOP) / 1.35).powf(1.9)) };
    let (at, n, o) = (bez(l, u), bez(l, (u + 0.01).min(1.0)), bez(l, (u - 0.01).max(0.0)));
    let turn = (n.1 - o.1).atan2(n.0 - o.0);
    // (it faces left when it comes)
    let lean = if a.is_out() { turn } else { turn - PI * if turn > 0.0 { 1.0 } else { -1.0 } };
    Some(Spot { x: at.0, y: at.1 + 3.0 * (a.on() * 2.6).sin(), size: 1.0, lean })
}
/// The letter: it's folded into a plane, and flies off with a dotted line after it.
fn sheet(g: &mut Ink, s: &Stage, t: f32) {
    let (f, u, a) = (on(t, 0.65, 0.65), cl((t - 1.25) / 1.2), sp(t, 0.35, 0.8, 3.0));
    if u >= 1.0 || a <= 0.0 {
        return;
    }
    let x = s.mid;
    let way = [(x, 192.0), (x + 205.0, 215.0), (x + 435.0, 60.0), ((x + 1115.0).max(s.right + 80.0), (s.sky - 60.0).min(-300.0))];
    let q = u * u * (1.5 - 0.5 * u);
    let (p, n) = (bez(way, q), bez(way, (q + 0.01).min(1.0)));
    for j in 1..16 {
        let v = q - j as f32 * 0.022;
        if v >= 0.02 {
            let z = bez(way, v);
            g.oval(z.0, z.1, 2.2, 2.2, See(0xFFFFFF, 0.42 * (1.0 - j as f32 / 16.0)));
        }
    }
    let turn = (n.1 - p.1).atan2(n.0 - p.0) * on(t, 1.1, 0.4);
    g.on(p.0, p.1 + (1.0 - a) * 90.0, turn, mix(1.0, 0.9, u), a * 3.0, |g| {
        if f >= 1.0 {
            return little(g);
        }
        let m = |x: f32, y: f32, x1: f32, y1: f32| (mix(x, x1, f), mix(y, y1, f));
        g.poly(&[m(44.0, -30.0, 62.0, 2.0), m(-44.0, -30.0, -50.0, -34.0), m(-44.0, 0.0, -30.0, 0.0), m(44.0, 0.0, 62.0, 2.0)], One(0xFFFFFF));
        g.poly(&[m(44.0, 0.0, 62.0, 2.0), m(-44.0, 0.0, -30.0, 0.0), m(-44.0, 30.0, -58.0, 16.0), m(44.0, 30.0, 62.0, 2.0)], One(blend(0xFFFFFF, 0xCBD3E5, f)));
        for y in [-17.0, -6.0, 5.0, 16.0] {
            g.along(&[(-30.0, y), (if y > 10.0 { 6.0 } else { 30.0 }, y)], See(0xA9B2C8, 1.0 - f), 2.4);
        }
    });
}
fn little(g: &mut Ink) {
    g.fill("M62 2L-50-34L-30 0Z", Line([-50.0, -34.0, 20.0, 4.0], &[0xFFFFFF, 0xE3E8F4]));
    g.fill("M62 2L-30 0L-36 17Z", One(0xB4BED4));
    g.fill("M62 2L-30 0L-58 16Z", Line([-50.0, 16.0, 40.0, 0.0], &[0xEEF2FA, 0xCBD3E5]));
}
/// The one that can carry two, facing left.
fn big(g: &mut Ink) {
    g.fill("M-245-14L150-58L96-12Z", Line([0.0, -58.0, 0.0, -10.0], &[0xDDE4F2, 0xF7F9FE]));
    g.fill("M-245-14L96-12L70 34Z", Line([0.0, -12.0, 0.0, 34.0], &[0xA9B4CD, 0x8E9AB8]));
    g.fill("M-245-14L96-12L190 26Z", Line([-200.0, 0.0, 190.0, 20.0], &[0xFFFFFF, 0xDCE3F1]));
    g.line("M-245-14L96-12", See(0x6E7DA0, 0.5), 1.4);
}
