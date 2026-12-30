//! Tea Break: time for a break. A kettle comes up over the text box and boils till the chat is misted up like a window, and the
//! leader writes in the mist with a finger. Then there's tea, and half of the biscuit falls in. The others have a mug each.

use super::a09::{dith, path, wear};
use super::bits::*;
use super::*;
use crate::acts::solid;
use crate::grp::update::Noise::{Hiss, Sine};
use crate::grp::update::pen::{Pen, rgb};
use std::rc::Rc;
use std::sync::OnceLock;
use tiny_skia::{BlendMode, FilterQuality, LineCap, LineJoin, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform};

const POUR: f64 = 3.15;
const DUNK: f64 = 4.45;
const PLOP: f64 = 5.2;
const ASK: f64 = 6.35;
/// Where the kettle stands, and the mug.
const KX: f64 = 37.0;
const KY: f64 = 160.0;
const MX: f64 = 94.0;
/// When the finger starts to write, and when it's done.
const W0: f64 = 1.55;
const W1: f64 = 2.85;
const MIST: C = 0x8FA3B8;
const CHINA: Tones = [0x7D7690, 0xC6BED6, 0xF2EEF8, 0xFFFFFF, 0xFFFFFF];
const CROCK: C = 0xD8624E;

pub const SCENE: Scene = Scene {
    id: "A10",
    name: "Tea Break",
    when: When::Break,
    len: |_| 8.4,
    wait: Some((5.55, 5.95)),
    read: 1.6,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(300.0, 200.0, 400.0, 700.0, 0.05, Hiss), (700.0, 300.0, 900.0, 500.0, 0.06, Hiss), (950.0, 1500.0, 2350.0, 450.0, 0.07, Sine), (1400.0, 2350.0, 2300.0, 500.0, 0.06, Sine)];
        l.extend([1.6, 1.85, 2.1, 2.35, 2.6].map(|a| (a * 1000.0, 1900.0, 2500.0, 90.0, 0.05, Sine)));
        l.extend(bing_at(1.5, 660.0));
        l.extend([(3500.0, 500.0, 900.0, 850.0, 0.09, Hiss), (4650.0, 300.0, 220.0, 90.0, 0.12, Sine), (PLOP * 1000.0 + 180.0, 420.0, 900.0, 90.0, 0.2, Sine), (PLOP * 1000.0 + 260.0, 900.0, 300.0, 160.0, 0.06, Hiss), (5750.0, 330.0, 262.0, 420.0, 0.09, Sine)]);
        l.extend(pop(ASK));
        l.extend(whoosh(6.7, false, 500.0));
        l
    },
    sample: || Said::new("TEA BREAK", "Two hours at it. Kettle on?", &["Take Five", "Not Now"], false),
    paint: |t, _, l| {
        if t > 0.35 && t < 3.05 {
            for n in 0..14 {
                let (f, high) = (n as f64, n <= 5);
                let (dx, dy) = if high { (16.0 + (n % 3) as f64 * 6.0, -44.0) } else { (26.0 + (n % 3) as f64 * 8.0, -15.0) };
                l.m.steam(t, 0.4 + f * 0.19, (KX + 32.0, KY - 17.0), (dx, dy), 0.9, if n > 3 { 13 } else { 6 }, STEAM, f * 7.0);
            }
        }
    },
    words: |t, _, g| {
        let k = keys(t, &[(1.0, 1.0), (1.6, 0.22), (6.9, 0.22), (7.5, 1.0)]);
        g.all_by(|_| (k, 0.0, 0.0));
    },
    mid: Some(|t, cx, g| {
        misted(t, g);
        g.px(&tea(t, cx.c), 0.0, 0.0, CP);
    }),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let (x, y, _) = tip(t);
        let a = cl((t - W0 + 0.2) / 0.2).min(1.0 - cl((t - W1) / 0.25));
        if a > 0.0 {
            g.with(|g| {
                g.alpha(a);
                g.px(&glove().px, x - 6.0, y - 3.0 + (1.0 - a) * 18.0, CP);
            });
        }
        let k = keys(t, &[(1.3, 0.0), (1.65, 1.0), (6.65, 1.0), (7.05, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, ASK, ASK + 0.28));
    }),
    ..USUAL
};

// ---- what there is for tea
fn kettle() -> Rc<Pic> {
    pic("a10 kettle", 84, 72, (40.0, 44.0), |x| {
        let t = tones(0x2F9C95);
        x.plate(0.0, 0.0, &[(17.0, -2.0), (29.0, -17.0), (34.0, -17.0), (33.0, -12.0), (22.0, 11.0), (16.0, 12.0)], &t);
        x.rect(28.0, -19.0, 7.0, 3.0, 0xC9921A);
        for i in 0..=40 {
            let (s, c) = (PI + i as f64 / 40.0 * PI).sin_cos();
            x.disc(c * 17.0, -14.0 + s * 20.0, 2.0, if i > 10 && i < 30 { 0x3A2A20 } else { 0x8A93AA });
            if i > 12 && i < 28 {
                x.dot(c * 17.0, -16.0 + s * 20.0, 0x8A6A50);
            }
        }
        x.plate_by(0.0, 0.0, &[(-13.0, -15.0), (13.0, -15.0), (20.0, -6.0), (24.0, 8.0), (23.0, 20.0), (-23.0, 20.0), (-24.0, 8.0), (-20.0, -6.0)], &t, 0.5, 0.2);
        x.rect(-23.0, 15.0, 46.0, 1.0, t[1]);
        x.rect(-22.0, 20.0, 44.0, 2.0, 0x1B2C30);
        x.plate(0.0, 0.0, &[(-13.0, -18.0), (13.0, -18.0), (15.0, -14.0), (-15.0, -14.0)], &tones(0x3FB8B0));
        x.disc(0.0, -20.0, 3.0, 0xC9921A);
        x.disc(-1.0, -21.0, 1.4, 0xFFE08A);
        for (a, b) in [(-6.0, 4.0), (2.0, 1.0), (9.0, 6.0)] {
            for (i, j) in [(0.0, -3.0), (3.0, 0.0), (0.0, 3.0), (-3.0, 0.0)] {
                x.disc(a + i, b + j, 1.6, 0xF5EFDC);
            }
            x.disc(a, b, 1.4, 0xFFC740);
        }
    })
}
fn mug() -> Rc<Pic> {
    pic("a10 mug", 44, 36, (16.0, 30.0), |x| {
        for i in 0..=24 {
            let (s, c) = (-1.4 + i as f64 / 24.0 * 2.8).sin_cos();
            x.disc(12.0 + c * 8.0, -12.0 + s * 7.0, 1.6, if i < 10 { 0xFFFFFF } else { 0xBDB4C8 });
        }
        x.plate(0.0, 0.0, &[(-14.0, -24.0), (14.0, -24.0), (13.0, -2.0), (11.0, 0.0), (-11.0, 0.0), (-13.0, -2.0)], &CHINA);
        x.rect(-14.0, -9.0, 27.0, 3.0, PURPLE);
        x.rect(-13.0, -24.0, 26.0, 2.0, 0x5A3416);
        x.oval(-4.0, -15.0, 2.0, 3.0, 0x2A2540);
        x.oval(4.0, -15.0, 2.0, 3.0, 0x2A2540);
    })
}
/// One of the others' mugs, with steam while it's hot.
fn small_mug(x: &mut Px, px: f64, y: f64, c: C, now: f64, hot: bool) {
    x.shift(px, y);
    x.scale(1.5, 1.5);
    for i in 0..=12 {
        let (s, c) = (-1.4 + i as f64 / 12.0 * 2.8).sin_cos();
        x.disc(8.0 + c * 5.0, -7.0 + s * 4.5, 1.2, 0xDDD6E8);
    }
    x.plate(0.0, 0.0, &[(-9.0, -15.0), (9.0, -15.0), (8.0, 0.0), (-8.0, 0.0)], &CHINA);
    x.rect(-9.0, -7.0, 17.0, 3.0, c);
    x.rect(-8.0, -15.0, 16.0, 1.0, 0x5A3416);
    if hot {
        for i in 0..3 {
            let n = i as f64;
            let u = (now * 0.6 + n / 3.0) % 1.0;
            for j in 0..3 {
                dith(x, r(-4.0 + n * 4.0 + 1.5 * (u * 7.0 + n).sin()), r(-18.0 - u * 12.0 + j as f64), 0xDCE4EE, 0.9 * (1.0 - u));
            }
        }
    }
}
/// The biscuit.
fn biscuit() -> Rc<Pic> {
    pic("a10 biscuit", 26, 26, (13.0, 13.0), |x| {
        x.disc(0.0, 0.0, 11.0, 0x8A5A2C);
        x.disc(-0.5, -0.5, 10.0, 0xD09A54);
        x.disc(-1.5, -1.5, 8.0, 0xE2B26E);
        for i in 0..12 {
            let (s, c) = (i as f64 * 2.4).sin_cos();
            let rad = 2.0 + i as f64 * 0.55;
            x.dot(c * rad - 0.5, s * rad - 0.5, 0x8A5A2C);
        }
    })
}
/// As much of it as is left: its half that has been in the tea is the low one.
fn piece(wet: bool, keep: impl Fn(bool) -> bool) -> Px {
    let mut x = Px::new(26, 26);
    x.stamp(&biscuit(), 13.0, 13.0);
    if wet {
        x.with(|x| {
            x.atop();
            for j in 14..26 {
                for i in 0..26 {
                    dith(x, i as f64, j as f64, 0x7A4A22, 0.6);
                }
            }
        });
    }
    x.every(|i, j, c| {
        if !keep(j as f64 > 14.0 + 1.4 * (i as f64 * 1.5).sin()) {
            *c = [0; 4];
        }
    });
    x
}
/// A knitted cosy, for a hat.
fn cosy(c: C) -> Rc<Pic> {
    pic(&format!("a10 cosy{c}"), 60, 56, (30.0, 52.0), |x| {
        let own = c == CROCK;
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-25.0, -14.0), (-24.0, -25.0), (-17.0, -34.0), (-6.0, -39.0), (6.0, -39.0), (17.0, -34.0), (24.0, -25.0), (25.0, -14.0)], &t);
        for j in -39..-13 {
            for i in -25..25 {
                if x.get(i as f64, j as f64).is_none() {
                    continue;
                }
                let pale = (j + 40) / 6 % 2 == 1;
                if pale {
                    x.dot(i as f64, j as f64, if i < -14 { 0xFFFFFF } else if i > 15 { 0xC9BFA6 } else { 0xF1E6CF });
                }
                if (i + 60) % 5 == 0 {
                    x.dot(i as f64, j as f64, if pale { 0xC9BFA6 } else if own { 0x93362A } else { t[1] });
                }
            }
        }
        x.plate(0.0, 0.0, &[(-27.0, -17.0), (27.0, -17.0), (27.0, -11.0), (-27.0, -11.0)], &tones(if own { 0xB8463A } else { dark(c, 0.15) }));
        for i in (-25..26).step_by(4) {
            x.rect(i as f64, -16.0, 1.0, 4.0, if own { 0x7A2A20 } else { t[0] });
        }
        x.disc(0.0, -43.0, 6.0, 0xC9BFA6);
        x.disc(-1.0, -44.0, 5.0, 0xF1E6CF);
        for i in 0..7 {
            x.dot(-4.0 + (i * 5 % 9) as f64, -47.0 + (i * 3 % 7) as f64, 0xFFFFFF);
        }
    })
}
fn glove() -> Rc<Pic> {
    pic("a10 glove", 24, 34, (3.0, 2.0), |x| {
        let t = [0x8D86A0, 0xC6BED6, 0xF2EEF8, 0xFFFFFF, 0xFFFFFF];
        x.plate(0.0, 0.0, &[(-2.0, 0.0), (1.0, -2.0), (4.0, 1.0), (8.0, 11.0), (16.0, 13.0), (18.0, 20.0), (14.0, 27.0), (6.0, 26.0), (2.0, 18.0)], &t);
        x.rect(9.0, 15.0, 1.0, 5.0, t[1]);
        x.rect(13.0, 16.0, 1.0, 5.0, t[1]);
        x.plate(0.0, 0.0, &[(5.0, 25.0), (15.0, 26.0), (16.0, 31.0), (5.0, 31.0)], &tones(PURPLE));
    })
}

/// The kettle on its ring, the mug and the biscuit.
fn tea(t: f64, c: f64) -> Px {
    let mut x = Px::new(SW, SH + 4);
    let on = keys(t, &[(0.1, 0.0), (0.55, 1.0), (7.15, 1.0), (7.75, 0.0)]);
    if on <= 0.0 {
        return x;
    }
    let (dy, hot) = (70.0 * (1.0 - on), t > 0.35 && t < 3.05);
    x.plate(KX, r(189.0 + dy), &[(-22.0, -4.0), (22.0, -4.0), (24.0, 0.0), (-24.0, 0.0)], &tones(0x3A3F50));
    if hot {
        for i in 0..9 {
            let i = i as f64;
            let h = 3.0 + 1.6 * (t * 19.0 + i * 2.1).sin();
            x.oval(KX - 18.0 + i * 4.5, 184.0 + dy - h * 0.5, 1.7, h, 0x3F7BE0);
            x.oval(KX - 18.0 + i * 4.5, 184.6 + dy - h * 0.3, 1.0, h * 0.5, 0xBFE0FF);
        }
    }
    let k = keys(t, &[(POUR - 0.15, 0.0), (POUR + 0.25, 1.0), (4.2, 1.0), (4.6, 0.0)]);
    let a = keys(t, &[(POUR + 0.1, 0.0), (POUR + 0.4, 0.62), (4.05, 0.62), (4.35, 0.0)]);
    // (it rattles as it boils)
    let boil = if hot { keys(t, &[(0.7, 0.0), (1.1, 1.0), (2.8, 1.0), (3.0, 0.0)]) } else { 0.0 };
    let (px, py) = (KX + 27.0 * k + boil * (t * 47.0).sin() * 0.9, KY + dy - 15.0 * k - boil * (t * 39.0).sin().abs());
    x.with(|x| {
        x.shift(r(px), r(py));
        x.turn(a + boil * 0.03 * (t * 43.0).sin());
        x.stamp(&kettle(), 0.0, 0.0);
    });
    let my = 189.0 + dy;
    if t > POUR + 0.35 && t < 4.15 {
        let (from, to) = (keys(t, &[(4.0, 0.0), (4.15, 1.0)]), keys(t, &[(POUR + 0.35, 0.0), (POUR + 0.5, 1.0)]));
        let (sx, sy) = (px + a.cos() * 32.0 + a.sin() * 15.0, py + a.sin() * 32.0 - a.cos() * 15.0);
        let long = my - 22.0 - sy;
        let mut i = r(long * from);
        while i < long * to {
            x.rect(sx + (MX - sx) * (i / 9.0).min(1.0) - 1.5, sy + i, 3.0, 1.0, if i % 4.0 == r(t * 30.0) % 4.0 { 0xE0A878 } else { 0xB4723A });
            i += 1.0;
        }
    }
    // the biscuit goes behind the rim, so it's drawn before the mug
    if t > DUNK - 0.5 && t < 7.6 {
        let bx = keys(t, &[(DUNK - 0.5, 170.0), (DUNK - 0.05, MX), (5.05, MX), (5.6, MX + 1.0)]);
        let by = keys(t, &[(DUNK - 0.5, 140.0), (DUNK - 0.05, 150.0), (DUNK + 0.2, 167.0), (DUNK + 0.42, 167.0), (DUNK + 0.68, 148.0)]);
        if t > PLOP {
            x.show(&piece(true, |low| !low), bx - 13.0, by - 13.0 + dy);
            if t < PLOP + 0.22 {
                x.show(&piece(true, |low| low), bx - 13.0, by - 13.0 + 20.0 * ((t - PLOP) / 0.22).powi(2) + dy);
            }
        } else {
            x.show(&piece(t > DUNK + 0.2, |_| true), bx - 13.0, by - 13.0 + dy);
        }
    }
    x.stamp(&mug(), MX, my);
    x.burst(t, PLOP + 0.2, (MX, my - 25.0), 16, 46.0, &[0xB4723A, 0xE0A878, 0x8A5A2C], 0.7, 110.0, 5.0);
    for i in 0..4 {
        let n = i as f64;
        let u = (c * 0.55 + n / 4.0) % 1.0;
        if t > 3.9 + n * 0.2 {
            for j in 0..3 {
                dith(&mut x, r(MX - 7.0 + n * 5.0 + 2.0 * (u * 7.0 + n).sin()), r(my - 27.0 - u * 16.0 + j as f64), 0xDCE4EE, 0.8 * (1.0 - u));
            }
        }
    }
    // it whistles
    if t > 1.0 && t < 2.9 {
        let u = (t * 2.4) % 1.0;
        for q in [-1.0, 0.0, 1.0] {
            x.line(KX + 37.0 + u * 4.0, KY - 22.0 + q * 5.0 - u * 2.0 + q * u * 3.0, KX + 41.0 + u * 5.0, KY - 24.0 + q * 7.0 - u * 2.0 + q * u * 3.0, 0xFFE08A);
        }
    }
    x
}

// ---- the mist, and what's written in it
type Dots = &'static [(f64, f64)];
/// How wide a letter is, and its strokes, with the line it stands on at nought.
fn letter(c: char) -> (f64, &'static [Dots]) {
    match c {
        'T' => (13.0, &[&[(0.0, -20.0), (13.0, -20.0)], &[(6.5, -20.0), (6.5, 0.0)]]),
        'i' => (5.0, &[&[(0.0, -11.0), (0.0, 0.0)], &[(0.0, -17.0), (0.0, -16.4)]]),
        'm' => (15.0, &[&[(0.0, -11.0), (0.0, 0.0)], &[(0.0, -7.0), (2.0, -11.0), (5.0, -10.0), (5.4, -6.0), (5.4, 0.0)], &[(5.4, -7.0), (7.4, -11.0), (10.4, -10.0), (10.8, -6.0), (10.8, 0.0)]]),
        'e' => (13.0, &[&[(0.0, -6.0), (9.0, -6.0), (8.4, -10.0), (4.6, -12.0), (0.4, -9.0), (0.0, -4.0), (3.6, 0.0), (9.0, -2.0)]]),
        'f' => (10.0, &[&[(8.0, -19.0), (5.0, -21.0), (3.0, -17.0), (3.0, 0.0)], &[(0.0, -11.0), (7.0, -11.0)]]),
        'o' => (13.0, &[&[(5.0, -11.5), (1.0, -10.0), (0.0, -5.0), (2.0, -0.6), (5.0, 0.0), (8.6, -2.0), (9.4, -6.0), (8.0, -10.0), (5.0, -11.5)]]),
        'r' => (9.0, &[&[(0.0, -11.0), (0.0, 0.0)], &[(0.0, -6.0), (2.4, -10.4), (6.4, -11.0)]]),
        'a' => (14.0, &[&[(8.6, -9.0), (5.0, -12.0), (1.0, -9.4), (0.0, -5.0), (2.4, -0.2), (6.0, -1.0), (8.6, -6.0)], &[(8.6, -11.4), (8.6, -2.0), (10.6, 0.0)]]),
        'b' => (13.0, &[&[(0.0, -20.0), (0.0, 0.0)], &[(0.0, -7.0), (4.0, -11.4), (8.6, -9.0), (8.8, -3.0), (4.4, 0.0), (0.0, -2.0)]]),
        'k' => (10.0, &[&[(0.0, -20.0), (0.0, 0.0)], &[(7.0, -11.4), (0.4, -5.0), (8.0, 0.0)]]),
        _ => (8.0, &[]),
    }
}
/// The way the finger goes, point after point: across, down, and whether a stroke starts there.
fn strokes() -> &'static [(f64, f64, bool)] {
    static ALL: OnceLock<Vec<(f64, f64, bool)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let (mut out, mut x) = (vec![], 0.0);
        for (n, ch) in "Time for a break".chars().enumerate() {
            let (wide, l) = letter(ch);
            for p in l {
                let mut first = true;
                let mut add = |a: f64, b: f64| {
                    out.push((24.0 + (x + a) * 2.28, 314.0 + b * 2.28 + 3.0 * (n as f64 * 1.3).sin(), first));
                    first = false;
                };
                let at = |i: i32| p[i.clamp(0, p.len() as i32 - 1) as usize];
                for i in 0..p.len() as i32 - 1 {
                    let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
                    for j in 0..10 {
                        let u = j as f64 / 10.0;
                        // (a smooth curve through all of them)
                        let q = |a: f64, b: f64, c: f64, d: f64| 0.5 * (2.0 * b + (c - a) * u + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u + (3.0 * b - a - 3.0 * c + d) * u * u * u);
                        add(q(a.0, b.0, c.0, d.0), q(a.1, b.1, c.1, d.1));
                    }
                }
                add(p[p.len() - 1].0, p[p.len() - 1].1);
            }
            x += wide;
        }
        out
    })
}
fn written(t: f64) -> f64 {
    cl((t - W0) / (W1 - W0))
}
/// Where the finger is.
fn tip(t: f64) -> (f64, f64, bool) {
    let p = strokes();
    p[((written(t) * p.len() as f64) as usize).min(p.len() - 1)]
}
/// The mist all over the chat, wiped off where somebody was. It goes from the kettle's corner.
fn misted(t: f64, g: &mut G) {
    let k = keys(t, &[(0.85, 0.0), (1.75, 1.0), (6.55, 1.0), (7.35, 0.0)]);
    let Some(mut l) = Pixmap::new(448, 600).filter(|_| k > 0.0) else { return };
    let p = strokes();
    let there = (written(t) * p.len() as f64).ceil() as usize;
    let mut b = PathBuilder::new();
    for (x, y, first) in &p[..there] {
        if *first { b.move_to(*x as f32, *y as f32) } else { b.line_to(*x as f32, *y as f32) }
    }
    let words = b.finish();
    let pen = |w: f32| Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
    let mut wipe = solid((0, 0, 0), 1.0);
    wipe.blend_mode = BlendMode::DestinationOut;
    let mut m = Pen::new(&mut l, 1.0, 0.0, 0.0);
    if t < 6.5 {
        for i in 0..60 {
            let (x, y) = (rnd(i as f64) * 448.0, 130.0 + rnd(i as f64 + 70.0) * 395.0);
            let rad = cl((k * 1.5 - (x - 190.0).hypot(y - 410.0) / 420.0) * 2.2) * 78.0;
            if rad > 0.0 {
                m.oval(x as f32, y as f32, rad as f32, rad as f32, MIST);
            }
        }
    } else {
        m.rect(0.0, 0.0, 448.0, 600.0, MIST);
    }
    if let Some(w) = &words {
        m.pm.stroke_path(w, &wipe, &pen(8.5), Transform::identity(), None);
    }
    // it runs, as wet glass does
    for (i, a) in [(50, 2.2), (150, 2.7), (262, 3.1), (330, 3.0)] {
        if t > a {
            let (x, long) = (p[i.min(p.len() - 1)].0 as f32, (34.0 * (1.0 - (-(t - a) * 0.5).exp())) as f32);
            let run = crate::acts::line(&[(x, 314.0), (x, 316.0 + long)]);
            if let Some(q) = run {
                m.pm.stroke_path(&q, &wipe, &pen(4.0), Transform::identity(), None);
            }
            m.cut = true;
            m.oval(x, 317.0 + long, 3.4, 3.4, 0);
            m.cut = false;
        }
    }
    m.cut = true;
    // (a place to look out of)
    let w = keys(t, &[(2.3, 0.0), (2.9, 1.0)]) as f32;
    if w > 0.0 {
        m.glow(356.0, 440.0, 14.0 + 67.0 * w, 96.0 * w + 0.1, 0, 1.0);
    }
    let gone = keys(t, &[(6.6, 0.0), (7.35, 1.0)]) as f32;
    if gone > 0.0 {
        m.oval(80.0, 560.0, 620.0 * gone, 620.0 * gone, 0);
    }
    // only the chat has any
    for (y, h) in [(0.0, 124.0), (530.0, 70.0)] {
        if let Some(q) = tiny_skia::Rect::from_xywh(0.0, y, 448.0, h) {
            m.pm.fill_rect(q, &wipe, Transform::identity(), None);
        }
    }
    let how = PixmapPaint { opacity: 0.44, quality: FilterQuality::Bilinear, ..Default::default() };
    g.p.pm.draw_pixmap(0, 0, l.as_ref(), &how, g.p.at, None);
    // bright inside the letters, so that they read at once
    let a = keys(t, &[(W0, 0.0), (W0 + 0.1, 1.0), (6.55, 1.0), (6.8, 0.0)]) as f32;
    if let Some(w) = words.filter(|_| a > 0.0) {
        g.p.pm.stroke_path(&w, &solid(rgb(0xF4FAFF), a), &pen(5.0), g.p.at, None);
    }
}

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let p = Spot { x: 352.0, y: 446.0, s: 0.58 };
    let p = path(t, &[(0.5, cx.home), (1.45, p), (6.7, p), (7.6, cx.home)]);
    let w = keys(t, &[(1.45, 0.0), (1.7, 1.0), (2.8, 1.0), (3.1, 0.0)]);
    e.x += w * mix(-13.0, 8.0, (tip(t).0 - 24.0) / 400.0);
    e.y -= 9.0 * w;
    let m = keys(t, &[(3.2, 0.0), (3.5, 1.0), (6.0, 1.0), (6.2, 0.0)]);
    e.x -= 10.0 * m;
    e.y += 5.0 * m + 8.0 * keys(t, &[(PLOP, 0.0), (PLOP + 0.2, 1.0), (5.95, 1.0), (6.2, 0.0)]);
    e.size = 1.0 + 0.1 * keys(t, &[(PLOP - 0.02, 0.0), (PLOP + 0.15, 1.0), (5.5, 0.0)]);
    e.lid = 0.34 * keys(t, &[(5.5, 0.0), (5.75, 1.0), (6.15, 1.0), (6.35, 0.0)]);
    e.blink(t, 3.12);
    e.blink(t, 6.0);
    e.joyful(t, 4.0, 4.4, 5.0);
    e.joyful(t, 6.5, 7.5, 8.0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| wear(x, &cosy(CROCK), cl((t - 1.3) / 0.4).min(1.0 - cl((t - 6.85) / 0.4)))));
    a
}
/// One drops the sugar in and gets the splash; the others sit along the text box with their own mugs, and the first of them has
/// a biscuit that doesn't break.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let many = l.len() as f64 - 1.0;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let w = worn(t, 1.45, 6.9, i);
        if i == 0 {
            let k = keys(t, &[(0.7, 0.0), (1.6, 1.0), (6.75, 1.0), (7.55, 0.0)]);
            q.near(cx, i, k, 193.0, 500.0, 0.32, 0.0, 1);
            q.x += 2.5 * (t * 60.0).sin() * bump(t, PLOP + 0.3, PLOP + 0.55);
            q.look(k * (1.0 - q.e.joy), if t < 4.3 { 250.0 } else { 270.0 }, if t < 3.1 { 420.0 } else if t < 4.2 { 440.0 } else { 480.0 });
            q.e.open *= 1.0 - 0.93 * bump(t, PLOP + 0.28, PLOP + 1.0);
            q.e.joyful(t, 6.0, 6.3, 4.0);
            let e = q.e;
            q.over = Some(Box::new(move |x| {
                don(x, &e, w, |x| x.stamp(&cosy(c), 80.0, 80.0));
                for s in 0..3 {
                    let a = (t - 4.12 - s as f64 * 0.13) / 0.34;
                    if a > 0.0 && a < 1.0 {
                        let (px, y) = (mix(94.0, 152.0, a), 88.0 - 34.0 * (PI * a).sin() * 0.9 - a * 12.0);
                        x.rect(px - 2.0, y - 2.0, 5.0, 5.0, 0xAEB8C8);
                        x.rect(px - 2.0, y - 2.0, 4.0, 4.0, 0xFFFFFF);
                    }
                }
                if t > PLOP + 0.3 && t < 6.3 {
                    let left = 1.0 - cl((t - 5.95) / 0.35);
                    for (dx, dy, s) in [(-14.0, -3.0, 0.0), (9.0, -9.0, 0.1), (19.0, 4.0, 0.05), (1.0, 10.0, 0.15)] {
                        x.oval(80.0 + dx, 78.0 + dy + 8.0 * (t - PLOP - 0.5 - s).max(0.0), 2.2 * left, 2.8 * left, 0xB4723A);
                    }
                }
            }));
            continue;
        }
        let k = keys(t, &[(0.85 + n * 0.1, 0.0), (1.7 + n * 0.1, 1.0), (6.75 + n * 0.06, 1.0), (7.55 + n * 0.06, 0.0)]);
        let px = if many < 1.5 { 224.0 } else { mix(98.0, 344.0, (n - 1.0) / (many - 1.0)) };
        let sip = bump(t, 3.2 + n * 0.17, 4.0 + n * 0.17) + bump(t, 5.9 + n * 0.1, 6.6 + n * 0.1);
        q.near(cx, i, k, px - 14.0, 560.0, 0.34, 0.0, 1);
        q.e.x += k * 8.0 * sip;
        q.e.open *= 1.0 - 0.8 * cl(sip);
        let mut dip = 0.0;
        if i == 1 {
            dip = keys(t, &[(DUNK - 0.4, 0.0), (DUNK - 0.1, 1.0), (DUNK + 0.2, 2.0), (DUNK + 0.45, 2.0), (DUNK + 0.75, 1.0), (5.75, 1.0), (6.0, 0.0)]);
            q.e.x += 8.0 * k * keys(t, &[(DUNK - 0.3, 0.0), (DUNK, 1.0), (5.0, 1.0), (5.2, 0.0)]);
            q.e.joyful(t, 5.35, 6.0, 6.0);
        }
        let (e, now) = (q.e, cx.c);
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| x.stamp(&cosy(c), 80.0, 80.0));
            don_from(x, &EYES, worn(t, 1.75, 6.75, i), 14.0, |x| {
                if dip > 0.0 {
                    let y = keys(dip, &[(0.0, 60.0), (1.0, 70.0), (2.0, 86.0)]);
                    x.disc(114.0, y, 9.0, 0x8A5A2C);
                    x.disc(114.0, y, 8.0, 0xE2B26E);
                    for (a, b) in [(-2.0, -2.0), (2.0, 0.0), (-1.0, 3.0)] {
                        x.dot(114.0 + a, y + b, 0x8A5A2C);
                    }
                }
                small_mug(x, 114.0 - 9.0 * sip, 100.0 - 9.0 * sip, c, now, t > 3.1);
            });
        }));
    }
}
