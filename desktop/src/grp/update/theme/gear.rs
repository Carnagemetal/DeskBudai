//! Hats, faces and bits and pieces that several of the themed scenes have. The hats are drawn once and kept. A hat's nought is
//! the middle of the eyes under it.

use super::kit::*;
use super::super::pen::{C, GOLD, PURE};
use std::rc::Rc;

/// A dark face for the eyes to be in, `w` wide.
pub fn face(x: &mut Px, cx: f64, cy: f64, w: f64) {
    for j in 0..21 {
        let j = j as f64;
        let q = w * if j < 15.0 { 1.0 } else { 1.0 - 0.09 * (j - 14.0) };
        x.rect(cx - q / 2.0, cy - 9.0 + j, q, 1.0, if j < 3.0 { 0x0D0A18 } else { 0x171326 });
    }
}
pub fn hood(c: C) -> Rc<Pic> {
    pic(&format!("hood{c}"), 56, 56, (28.0, 30.0), |x| {
        let (t, d) = (tones(c), tones(dark(c, 0.32)));
        x.plate(0.0, 0.0, &[(-7.0, -24.0), (2.0, -28.0), (13.0, -25.0), (20.0, -21.0), (14.0, -19.0), (19.0, -8.0), (21.0, 10.0), (14.0, 18.0), (-14.0, 18.0), (-21.0, 10.0), (-19.0, -8.0)], &t);
        x.plate(0.0, 0.0, &[(-16.0, -9.0), (-11.0, -14.0), (11.0, -14.0), (16.0, -9.0), (17.0, 9.0), (11.0, 13.0), (-11.0, 13.0), (-17.0, 9.0)], &[d[0], d[1], d[1], d[1], d[2]]);
        x.clear(-15.0, -9.0, 30.0, 20.0);
        for q in [15.0, -16.0] {
            for j in 0..4 {
                x.clear(q, -7.0 + j as f64 * 4.0, 1.0, 3.0);
            }
        }
    })
}
pub fn feather(f: &mut Px, cx: f64, cy: f64, c: C, t: f64) {
    for i in 0..15 {
        let n = i as f64;
        let w = if i < 3 { 1.0 } else if i < 11 { 3.0 } else { 2.0 };
        let x = cx - 13.0 - n * 0.55 + (t * 3.0 + n * 0.3).sin() * n * 0.08;
        f.rect(x - w / 2.0, cy - 10.0 - n, w, 1.0, if i % 4 == 3 { light(c, 0.5) } else { c });
    }
}
/// A soldier's helmet, in blotches.
pub fn helmet(c: C) -> Rc<Pic> {
    pic(&format!("helm{c}"), 60, 50, (30.0, 30.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-18.0, -7.0), (-17.0, -15.0), (-11.0, -21.0), (0.0, -23.0), (11.0, -21.0), (17.0, -15.0), (18.0, -7.0)], &t);
        for (a, b, w, h) in [(-12.0, -17.0, 6.0, 3.0), (-3.0, -21.0, 7.0, 2.0), (5.0, -15.0, 7.0, 3.0), (-6.0, -13.0, 5.0, 2.0), (12.0, -12.0, 4.0, 3.0), (-16.0, -11.0, 4.0, 2.0)] {
            x.rect(a, b, w, h, dark(c, 0.4));
        }
        x.rect(-20.0, -8.0, 40.0, 2.0, t[1]);
        x.rect(-20.0, -8.0, 40.0, 1.0, t[4]);
        for q in [-1.0, 1.0] {
            x.rect(q * 17.0 - 1.0, -6.0, 2.0, 17.0, 0x3A3324);
        }
        x.rect(-19.0, -14.0, 38.0, 2.0, 0x23262C);
    })
}
/// Night goggles: up on the helmet at `down` 0, over the eyes at 1.
pub fn goggles(f: &mut Px, cx: f64, cy: f64, down: f64, c: C) {
    let (y, on) = (cy - 16.0 + down * 15.0, down > 0.5);
    for q in [-1.0, 1.0] {
        f.rect(cx + q * 8.0 - 5.0, y - 3.0, 10.0, if on { 9.0 } else { 6.0 }, 0x23262C);
        f.rect(cx + q * 8.0 - 4.0, y - 2.0, 8.0, if on { 7.0 } else { 4.0 }, 0x0F1512);
        f.disc(cx + q * 8.0, y + if on { 1.0 } else { 0.0 }, if on { 3.0 } else { 2.0 }, c);
    }
    f.rect(cx - 3.0, y - 1.0, 6.0, 2.0, 0x3B4048);
    f.rect(cx - 1.0, cy - 17.0, 2.0, (y - cy + 15.0).max(1.0), 0x3B4048);
}
pub fn wizard(c: C) -> Rc<Pic> {
    pic(&format!("wiz{c}"), 64, 64, (32.0, 44.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-13.0, -10.0), (-8.0, -23.0), (-4.0, -33.0), (6.0, -41.0), (17.0, -38.0), (10.0, -34.0), (9.0, -26.0), (13.0, -10.0)], &t);
        x.plate(0.0, 0.0, &[(-24.0, -7.0), (-15.0, -12.0), (15.0, -12.0), (24.0, -7.0), (14.0, -5.0), (-14.0, -5.0)], &t);
        x.rect(-13.0, -14.0, 26.0, 3.0, 0xF1DDB0);
        x.rect(-2.0, -15.0, 5.0, 5.0, GOLD);
        x.rect(-1.0, -14.0, 3.0, 3.0, 0xFFF1B8);
    })
}
/// A robe, `k` of its usual width.
pub fn robe(c: C, k: f64) -> Rc<Pic> {
    pic(&format!("rb{c}{k}"), 64, 40, (32.0, 2.0), |x| {
        let l = [(-9.0, 0.0), (9.0, 0.0), (20.0, 7.0), (25.0, 34.0), (-25.0, 34.0), (-20.0, 7.0)].map(|(a, b)| (a * k, b));
        x.plate(0.0, 0.0, &l, &tones(c));
        for j in 0..8 {
            let j = j as f64;
            x.dot(-7.0 + j * 0.8, j, 0xF1DDB0);
            x.dot(6.0 - j * 0.8, j, 0xF1DDB0);
        }
    })
}
pub fn acorn(c: C) -> Rc<Pic> {
    pic(&format!("acorn{c}"), 60, 48, (30.0, 34.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-19.0, -7.0), (-18.0, -14.0), (-11.0, -21.0), (0.0, -24.0), (11.0, -21.0), (18.0, -14.0), (19.0, -7.0)], &t);
        for j in 0..17 {
            for i in -18..=18 {
                if ((i + j * 2 + 40) % 6 == 0 || (i - j * 2 + 80) % 6 == 0) && x.get(i as f64, -24.0 + j as f64).is_some() {
                    x.dot(i as f64, -24.0 + j as f64, t[1]);
                }
            }
        }
        x.rect(-20.0, -8.0, 40.0, 3.0, t[1]);
        x.rect(-20.0, -8.0, 40.0, 1.0, t[3]);
        x.rect(-1.0, -29.0, 3.0, 6.0, 0x6E4A2A);
        x.rect(1.0, -30.0, 4.0, 2.0, 0x6E4A2A);
    })
}
pub fn leaf(f: &mut Px, x: f64, y: f64, c: C) {
    for i in 0..8 {
        let s = (i as f64 / 7.0 * PI).sin();
        f.rect(x + i as f64, y - s * 2.5, 1.0, 1.0 + s * 4.0, if i % 3 == 1 { light(c, 0.3) } else { c });
    }
}
pub fn gem(f: &mut Px, x: f64, y: f64, rad: f64, c: C, t: f64) {
    let mut j = -rad;
    while j <= rad {
        let w = (rad - j.abs()) * 0.8 + 0.5;
        f.rect(x - w, y + j, w, 1.0, light(c, if j < 0.0 { 0.55 } else { 0.2 }));
        f.rect(x, y + j, w, 1.0, if j < 0.0 { c } else { dark(c, 0.35) });
        j += 1.0;
    }
    if (t * 4.0 + x).sin() > 0.8 {
        f.spark(x - rad * 0.4, y - rad * 0.4, 1.0, PURE);
    }
}
/// A little flying bug.
pub fn flyer(x: &mut Px, px: f64, y: f64, c: C, t: f64, s: f64) {
    let (d, w) = (dark(c, 0.45), if (t * 50.0).sin() > 0.0 { 0.0 } else { 2.0 });
    for q in [-1.0, 1.0] {
        x.rect(px + if q < 0.0 { -9.0 * s } else { 4.0 * s }, y - 5.0 * s - w, 5.0 * s, 2.0 * s, 0xCFE2F2);
        x.rect(px + q * 6.0 * s - 1.0, y - 3.0 * s, 2.0, 2.0 * s, d);
    }
    x.oval(px, y, 5.0 * s, 4.0 * s, c);
    x.rect(px - 4.0 * s, y + s, 8.0 * s, 1.0, d);
    x.disc(px, y - 0.5 * s, 2.4 * s, 0x1A1016);
    x.disc(px, y - 0.5 * s, 1.5 * s, 0xFF5A4A);
    x.rect(px - 1.0, y + 4.0 * s, 2.0, 2.0 * s, d);
}
/// A little walking bug, or a flat one.
pub fn walker(x: &mut Px, px: f64, y: f64, c: C, t: f64, s: f64, flat: bool) {
    let (d, h) = (dark(c, 0.4), if flat { 0.35 } else { 1.0 });
    for q in [-1.0, 1.0] {
        x.rect(px + q * 3.0 * s - 1.5 * s + (t * 12.0).sin() * q, y - 2.0 * s, 3.0 * s, 2.0 * s, 0x2A1A20);
    }
    x.oval(px, y - 6.0 * s * h, 6.0 * s * if flat { 1.3 } else { 1.0 }, 5.0 * s * h, c);
    x.rect(px - 5.0 * s, y - 4.0 * s * h, 10.0 * s, 1.0, d);
    if flat {
        x.rect(px - 3.0, y - 3.0, 6.0, 1.0, 0x1A1016);
        return;
    }
    for q in [-1.0, 1.0] {
        x.rect(px + q * 2.6 * s - 1.2 * s, y - 9.0 * s, 2.6 * s, 3.0 * s, PURE);
        x.rect(px + q * 2.6 * s - 0.8 * s, y - 8.0 * s, 1.3 * s, 1.6 * s, 0x1A1016);
        x.rect(px + q * 3.0 * s - 0.5, y - 13.0 * s, 1.0, 3.0 * s, d);
        x.rect(px + q * 2.6 * s - 1.5 * s, y - 9.6 * s, 3.0 * s, 1.0, d);
    }
}
/// A plain dark box with an edge.
pub fn plain_box(f: &mut Px, x: f64, y: f64, w: f64, h: f64) {
    f.rect(x, y, w, h, 0x8A93C0);
    f.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 0x15151F);
}
/// A blue box for words, as in the old role-playing games.
pub fn blue_box(f: &mut Px, x: f64, y: f64, w: f64, h: f64) {
    f.rect(x, y, w, h, 0xF2F5FA);
    let mut j = 1.0;
    while j < h - 1.0 {
        f.rect(x + 1.0, y + j, w - 2.0, 1.0, blend(0x3A50C8, 0x141C5A, j / h));
        j += 1.0;
    }
    for (a, b) in [(0.0, 0.0), (w - 1.0, 0.0)] {
        f.dot(x + a, y + b, 0x8A93C0);
    }
}
