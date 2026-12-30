//! Samurai Two: an old film in black and white. The Stand-Off: wind, blossom, two swords, and nobody moves till all of it is in.
//! The Crossing: two face each other from the far ends, any others watch from the grass, and one cut decides it.

use super::kit::*;
use super::super::pen::{C, Pen};
use super::super::{Beat, Noise::*, Scene, row};
use super::{EYES, Film, Notes, Now, Pair, put, show, still};
use std::rc::Rc;

const PAPER: C = 0xF4F4F4;
/// A grey, from 0 (black) to 1 (white).
fn grey(n: f64) -> C {
    r(cl(n) * 255.0) as u32 * 0x010101
}
/// How much of the colour has gone out of the eyes.
fn faded(t: f64, end: f64) -> Option<(C, f64)> {
    Some((PAPER, ease((t - 0.15) / 0.5).min(1.0 - ease((t - end) / 0.5))))
}

/// The wind goes with the story, which nearly stops before the cut. While that waits for the update it goes on by the other
/// clock, always as hard: how hard it blows changes, and must not change what has gone past already.
struct Wind {
    t: f64,
    more: f64,
    hard: f64,
}
impl Wind {
    /// How far something is that goes at `a`, and at `b` more in a full wind.
    fn gone(&self, a: f64, b: f64) -> f64 {
        self.t * (a + b * self.hard) + self.more * (a + b * 0.3)
    }
}

/// Grass from `base` up, `many` blades over `w` squares.
#[allow(clippy::too_many_arguments)]
fn grass(x: &mut Px, w: f64, base: f64, high: f64, wind: &Wind, shade: f64, many: i32, seed: f64) {
    let (c, tip, by) = ([shade, shade + 0.16], grey(shade + 0.38), wind.gone(1.5, 2.2));
    for i in 0..many {
        let n = i as f64;
        let (px, h) = ((n + rnd(n + seed)) * w / many as f64, high * (0.6 + 0.5 * rnd(n + seed + 9.0)));
        let b = (3.0 + 6.0 * wind.hard) * (0.7 + 0.5 * (by - px * 0.045 + rnd(n + seed) * 1.2).sin());
        let mut j = 0.0;
        while j < h {
            let u = j / h;
            x.dot(px + b * u * u, base - j, grey(mix(c[0], c[1], u)));
            j += 1.0;
        }
        if i % 4 == 0 {
            for q in 0..4 {
                let q = q as f64;
                x.rect(px + b + q * 0.8, base - h + q * 0.7, 2.0, 1.0, tip);
            }
        }
    }
}
/// Petal `i` on the wind, over `w` squares; `gone` is how far the wind is.
fn petal(x: &mut Px, i: i32, gone: f64, w: f64) {
    let n = i as f64;
    let cy = 2.6 + rnd(n) * 2.6;
    let u = ((gone + rnd(n + 30.0) * cy) % cy) / cy;
    let px = (rnd(n + 3.0) * (w + 60.0) + u * (60.0 + 70.0 * rnd(n + 8.0))) % (w + 20.0) - 10.0;
    x.rect(px, u * 88.0 - 4.0 + 4.0 * (u * 14.0 + n).sin(), if (u * 34.0 + n).sin() > 0.0 { 2.0 } else { 1.0 }, 1.0, grey(0.8 + 0.2 * rnd(n + 1.0)));
}
/// A cherry tree in blossom that leans to `s`.
fn cherry(x: &mut Px, px: f64, y: f64, s: f64, wind: &Wind) {
    for j in 0..(y + 4.0) as i32 {
        let (o, at) = (3.0 * (j as f64 * 0.11).sin() * s, y + 4.0 - j as f64);
        x.rect(px + o - 2.0, at, if j < 16 { 5.0 } else { 4.0 }, 1.0, grey(0.07));
        x.dot(px + o - 2.0, at, grey(0.2));
    }
    x.line_by(px, y - 34.0, px + s * 26.0, y - 48.0, grey(0.08), 2.0);
    x.line_by(px + 2.0, y - 46.0, px + s * 40.0, y - 56.0, grey(0.08), 2.0);
    x.line_by(px, y - 42.0, px - s * 16.0, y - 54.0, grey(0.08), 2.0);
    let sway = wind.gone(1.3, 0.0);
    for (many, seed, wide, high) in [(46, 0.0, 32.0, 11.0), (210, 70.0, 36.0, 14.0)] {
        for i in 0..many {
            let n = i as f64;
            let ((sin, cos), rad) = ((rnd(n + 3.0 + seed) * TAU).sin_cos(), rnd(n + 44.0 + seed / 70.0 * 90.0).sqrt());
            let (cx, cy) = (px + s * (16.0 + wide * cos * rad), y - 54.0 + high * sin * rad + (sway + n).sin() * 0.6);
            if seed == 0.0 {
                x.disc(cx, cy, 3.0, grey(0.52 + 0.1 * rnd(n)));
                continue;
            }
            let c = grey(0.74 + 0.26 * rnd(n + 8.0));
            x.rect(cx - 1.0, cy, 3.0, 1.0, c);
            x.rect(cx, cy - 1.0, 1.0, 3.0, c);
            if i % 3 == 0 {
                x.dot(cx, cy, grey(0.45));
            }
        }
    }
}
/// A straw hat with its brim at `y`, `k` of its usual size.
fn straw(x: &mut Px, cx: f64, y: f64, k: f64, shade: f64) {
    for j in 0..11 {
        let (w, at) = ((3.0 + j as f64 * 3.9) * k, y - 11.0 + j as f64);
        x.rect(cx - w / 2.0, at, w, 1.0, grey(shade));
        x.rect(cx + w * 0.12, at, w * 0.38, 1.0, grey(shade - 0.22));
        x.rect(cx - w / 2.0, at, (w * 0.14).max(1.0), 1.0, grey(shade + 0.26));
        if j % 3 == 2 {
            let mut i = 0.0;
            while i < w {
                x.dot(cx - w / 2.0 + i, at, grey(shade - 0.34));
                i += 4.0;
            }
        }
    }
    x.rect(cx - 22.0 * k, y, 44.0 * k, 1.0, grey(0.12));
}
/// The same one cut in two: the halves are this far out and down.
#[allow(clippy::too_many_arguments)]
fn cut_straw(x: &mut Px, cx: f64, y: f64, k: f64, shade: f64, out: f64, down: f64) {
    for q in [-1.0, 1.0] {
        x.with(|x| {
            x.only(if q < 0.0 { cx - 40.0 } else { cx }, 0.0, 40.0, 80.0);
            x.shift(r(q * out), r(down));
            straw(x, cx, y, k, shade);
        });
    }
}
fn kimono(x: &mut Px, cx: f64, y: f64, k: f64, tone: f64) {
    let l = [(-9.0, 0.0), (9.0, 0.0), (24.0, 9.0), (31.0, 34.0), (-31.0, 34.0), (-24.0, 9.0)].map(|(a, b)| (a * k, b * k));
    x.plate(r(cx), r(y), &l, &[grey(0.02), grey(tone * 0.4), grey(tone * 0.7), grey(tone), grey(tone + 0.28)]);
    let mut j = 0.0;
    while j < 20.0 * k {
        let w = 8.0 * k - j * 0.42;
        if w > 0.0 {
            x.rect(cx - w, y + j, 1.5, 1.0, grey(0.85));
            x.rect(cx + w - 1.0, y + j, 1.5, 1.0, grey(0.6));
        }
        j += 1.0;
    }
}
/// A sword in its sheath, its hilt towards `dir`; `out`: how much of the blade shows.
fn hilt(x: &mut Px, px: f64, y: f64, dir: f64, out: i32) {
    for i in 0..17 {
        let n = i as f64;
        x.rect(px + dir * n, y - n * 0.55, 2.0, 3.0, if i % 4 < 2 { grey(0.12) } else { grey(0.7) });
    }
    x.rect(px - dir * 2.0, y - 2.0, 3.0, 6.0, grey(0.86));
    for i in 0..14 + out {
        let n = i as f64;
        x.rect(px - dir * (3.0 + n), y + 1.0 + n * 0.55, 2.0, 2.0, if i < out { grey(1.0) } else { grey(0.16) });
    }
}
fn face(x: &mut Px, cx: f64, y: f64, w: f64, h: i32) {
    for j in 0..h {
        let q = w * if j < h - 4 { 1.0 } else { 1.0 - 0.09 * (j - h + 5) as f64 };
        x.rect(cx - q / 2.0, y + j as f64, q, 1.0, grey(if j < 3 { 0.03 } else { 0.09 }));
    }
}
/// The film itself, by the clock that never stops: dust, scratches, a little flicker, and the black above and below.
fn worn(f: &mut Px, w: f64, c: f64, edge: f64) {
    let q = (c * 14.0).floor();
    let mut i = 0.0;
    while i < w / 2.2 {
        let (px, y) = (rnd(q * 13.0 + i) * w, rnd(q * 7.0 + i * 3.0) * 80.0);
        if rnd(i + q) > 0.5 {
            f.rect_a(px, y, 1.0, 1.0, 0xFFFFFF, 0.2);
        } else {
            f.rect_a(px, y, 1.0, 1.0, BLACK, 0.3);
        }
        i += 1.0;
    }
    for i in 0..(w / 80.0) as i32 {
        let n = i as f64;
        if rnd(q * 3.0 + n) > 0.6 {
            let px = r(n * 80.0 + rnd(q + n) * 80.0);
            (0..40).for_each(|j| f.rect_a(px, j as f64 * 2.0, 1.0, 1.0, 0xFFFFFF, 0.14));
        }
    }
    f.rect_a(0.0, 0.0, w, 80.0, BLACK, 0.05 * rnd(q));
    f.rect(0.0, 0.0, w, edge, BLACK);
    f.rect(0.0, 80.0 - edge, w, edge, BLACK);
}
/// The sky, a pale sun, hills and the bare ground.
fn field(x: &mut Px, w: f64, wind: &Wind, sun: f64) {
    let p = pic(&format!("film field {w}"), w as i32, 80, (0.0, 0.0), |x| {
        x.bands(w, 0.0, 58.0, &[0.34, 0.42, 0.5, 0.58, 0.66, 0.74, 0.8].map(grey));
        x.disc(sun, 33.0, 16.0, grey(0.93));
        x.disc(sun, 33.0, 14.5, grey(1.0));
        for px in 0..w as i32 {
            let n = px as f64;
            let h = 6.0 * (n / 31.0 + 1.0).sin() + 4.0 * (n / 13.0).sin() + 11.0;
            x.rect(n, 58.0 - h, 1.0, h, grey(0.5));
        }
        for px in 0..w as i32 {
            let n = px as f64;
            let h = 3.0 * (n / 23.0 + 4.0).sin() + 3.0;
            x.rect(n, 58.0 - h, 1.0, h + 1.0, grey(0.38));
        }
        x.rect(0.0, 58.0, w, 22.0, grey(0.26));
    });
    x.stamp(&p, 0.0, 0.0);
    for i in 0..((w + 90.0) / 113.0).ceil().max(4.0) as i32 {
        let (px, y) = ((i as f64 * 113.0 + wind.gone(5.0, 0.0)) % (w + 90.0) - 70.0, (i % 4) as f64 * 6.0);
        x.rect(px, 10.0 + y, 50.0, 2.0, grey(0.72));
        x.rect(px + 10.0, 8.0 + y, 26.0, 2.0, grey(0.78));
    }
}

// ---- close to: a dark face with a little light on it, the brim over it, a hand on the sword

fn close(x: &mut Px, left: f64, shade: f64) {
    let p = pic(&format!("film close {shade}"), 80, 80, (0.0, 0.0), |x| {
        x.rect(0.0, 0.0, 80.0, 80.0, grey(0.05));
        for j in 0..80 {
            for i in 0..80 {
                let v = 0.17 - 0.0024 * (i as f64 - 26.0).hypot(j as f64 - 30.0);
                if v > 0.03 && bay(i, j) / 16.0 < v * 5.0 {
                    x.dot(i as f64, j as f64, grey(shade));
                }
            }
        }
    });
    x.stamp(&p, left, 0.0);
}
fn brim(f: &mut Px, left: f64, y: f64) {
    let p: Rc<Pic> = pic("film brim", 80, 16, (0.0, 0.0), |x| {
        for j in 0..16 {
            let c = if j % 4 == 3 { 0.3 } else { 0.58 - 0.02 * j as f64 };
            for i in 0..80 {
                if (j as f64) < 13.0 + 2.6 * ((i as f64 - 40.0) / 25.0).cos() {
                    x.dot(i as f64, j as f64, grey(c - 0.0022 * i as f64 - if (i * 3 + j * 5) % 9 == 0 { 0.12 } else { 0.0 }));
                }
            }
        }
    });
    f.stamp(&p, left, y - 16.0);
}
/// Its hand on the hilt; at `out` the thumb has pushed the guard away, and a little of the blade shows.
fn grip(x: &mut Px, left: f64, out: bool, thumb: bool, sleeve: f64) {
    let o = if out { 4.0 } else { 0.0 };
    for i in 0..34 {
        let n = i as f64;
        x.rect(left + 44.0 + n + o, 36.0 - n * 0.35, 1.5, 9.0, if i % 8 < 4 { grey(0.14) } else { grey(0.78) });
    }
    x.rect(left + 40.0 + o, 30.0, 5.0, 20.0, grey(0.88));
    if out {
        x.rect(left + 40.0, 35.0, 4.0, 9.0, grey(1.0));
    }
    x.rect(left, 36.0, 40.0, 10.0, grey(sleeve));
    x.rect(left, 36.0, 40.0, 1.0, grey(0.4));
    x.plate(left + 30.0 + if thumb { 2.0 } else { 0.0 }, 37.0, &[(-20.0, 4.0), (6.0, -3.0), (10.0, 2.0), (8.0, 7.0), (-20.0, 14.0)], &[0.2, 0.45, 0.62, 0.75, 0.95].map(grey));
}

// ---- what's heard

fn howl(a: f64, b: f64) -> Notes {
    let (mut s, mut t) = (vec![], a);
    while t < b {
        s.push((t * 1000.0, 260.0 + 140.0 * (t * 2.0).sin(), 300.0 + 160.0 * (t * 2.0 + 1.0).sin(), 640.0, 0.055 + 0.03 * (t * 1.7).sin(), Hiss));
        t += 0.55;
    }
    s
}
/// Bamboo that knocks on a stone, and a big drum.
fn knock(a: f64) -> Notes {
    vec![(a * 1000.0, 1180.0, 900.0, 60.0, 0.16, Square), (a * 1000.0, 520.0, 420.0, 120.0, 0.15, Sine)]
}
fn drum(a: f64, loud: f64) -> Notes {
    vec![(a * 1000.0, 105.0, 52.0, 420.0, loud, Sine), (a * 1000.0, 400.0, 100.0, 60.0, loud * 0.35, Hiss)]
}
fn ring_out(cut: f64) -> Notes {
    let c = cut * 1000.0;
    vec![(c - 70.0, 3000.0, 5400.0, 130.0, 0.14, Hiss), (c, 2700.0, 4300.0, 460.0, 0.13, Sine), (c + 20.0, 4000.0, 3800.0, 800.0, 0.07, Sine)]
}

// -------------------------------------------------------------------------- the stand-off ---

mod one {
    use super::*;
    const FULL: f64 = 7.3;
    /// they run, they cross, and only later does one hat fall in two
    const RUN: f64 = 8.15;
    const CUT: f64 = 8.24;
    const SPLIT: f64 = 9.35;
    const END: f64 = 12.2;
    const Q: [f64; 4] = [2.5, 4.1, 5.7, FULL];
    pub const FILM: Film = Film { end: END, shake: still, eyes, paint, over: None };
    pub const SCENE: Scene = Scene {
        name: "Samurai Two", cells: row, few: 1, many: 1, best: 1, len: 12.9, win: 10.45,
        gates: |_| vec![(25, 2.4), (50, 3.9), (75, 5.55)], rest: 7.15, bar: (0.2, 7.55),
        label: "WAITING", lab: 0xC9C9C9, col: |_, _| PAPER, num: PAPER,
        script: |t, _| quarters(t as f64, &Q) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    #[derive(Clone, Copy, PartialEq)]
    enum Shot {
        Wide,
        Own,
        Other,
        Thumb,
    }
    fn shot(t: f64) -> Shot {
        match t {
            t if t < 3.0 => Shot::Wide,
            t if t < 4.5 => Shot::Own,
            t if t < 5.95 => Shot::Other,
            t if t < 7.0 => Shot::Thumb,
            _ => Shot::Wide,
        }
    }
    /// Where the two of them stand: ours, and the other one.
    fn stand(t: f64) -> (f64, f64) {
        let k = cl((t - RUN) / 0.17);
        let q = k * k * (3.0 - 2.0 * k);
        (mix(20.0, 62.0, q), mix(61.0, 19.0, q))
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = howl(0.4, 8.0);
        for a in [2.5, 4.1, 5.7] {
            s.extend(knock(a));
        }
        for (a, loud) in [(3.0, 0.3), (4.5, 0.3), (5.95, 0.3), (7.0, 0.36)] {
            s.extend(drum(a, loud));
        }
        s.extend(ring_out(CUT));
        s.extend([(3700.0, 900.0, 700.0, 40.0, 0.05, Sine), (6350.0, 2300.0, 1500.0, 40.0, 0.2, Hiss), (6350.0, 900.0, 500.0, 60.0, 0.14, Sine), (RUN * 1000.0, 300.0, 1600.0, 110.0, 0.24, Hiss)]);
        s.extend([(SPLIT * 1000.0, 1300.0, 400.0, 160.0, 0.2, Hiss), (SPLIT * 1000.0 + 60.0, 300.0, 120.0, 300.0, 0.16, Sine), (9950.0, 1900.0, 1200.0, 35.0, 0.2, Hiss), (9970.0, 700.0, 300.0, 70.0, 0.18, Sine)]);
        put(b, s);
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.col = faded(t, END);
        match shot(t) {
            Shot::Own => {
                e.size = 1.12;
                e.y = on * 20.0;
                e.x = 6.0 * (n.c * 0.9).sin();
                e.open = mix(0.62, 0.24, ease((t - 3.5) / 0.5)) * if t > 3.95 && t < 4.1 { 0.5 } else { 1.0 };
            }
            Shot::Other | Shot::Thumb => e.none = true,
            Shot::Wide => {
                e.size = mix(1.0, 0.46, on);
                e.x = on * (stand(t).0 - 40.0) * SQ;
                e.y = on * 20.0;
                e.open = if t < 1.0 {
                    1.0
                } else if t < RUN {
                    mix(1.0, 0.55, ease((t - 1.2) / 0.4))
                } else if t < SPLIT + 0.2 {
                    0.1
                } else {
                    mix(0.1, 1.0, ease((t - SPLIT - 0.4) / 0.15))
                };
                if t > SPLIT + 0.35 && t < 10.3 {
                    e.x -= on * 5.0 * keys(t, &[(SPLIT + 0.35, 0.0), (SPLIT + 0.5, 1.0), (10.1, 1.0), (10.3, 0.0)]);
                }
                if t > RUN && t < CUT + 0.1 {
                    e.w = 1.5;
                }
            }
        }
        e.joyful(t, 10.7, END - 0.35, 4.0);
        vec![e]
    }
    fn wide(n: &Now, x: &mut Px, f: &mut Px, wind: &Wind) {
        let t = n.t;
        field(x, 80.0, wind, 41.0);
        cherry(x, 4.0, 60.0, 1.0, wind);
        grass(x, 80.0, 68.0, 13.0, wind, 0.16, 46, 3.0);
        let (own, other) = stand(t);
        if t < SPLIT + 0.55 {
            // the other one: a dark shape with two square glints
            let k = (t - SPLIT) / 0.55;
            kimono(x, other, 52.0, 0.62, 0.2);
            x.rect(other - 7.0, 42.0, 14.0, 11.0, grey(0.06));
            if k <= 0.0 {
                straw(x, other, 42.0, 0.62, 0.3);
                if t < RUN || t > CUT + 0.1 {
                    for q in [-4.0, 2.0] {
                        x.rect(other + q, 46.0, 2.0, if t < RUN && (n.c * 2.1).sin() > -0.95 { 2.0 } else { 1.0 }, grey(1.0));
                    }
                }
            } else {
                cut_straw(x, other, 42.0, 0.62, 0.3, 12.0 * k, 26.0 * k * k);
                x.rect(other - 5.0, 45.0, 3.0, 3.0, grey(1.0));
                x.rect(other + 2.0, 45.0, 3.0, 3.0, grey(1.0));
            }
            if t < RUN {
                hilt(x, other - 7.0, 60.0, -1.0, 0);
            } else if k <= 0.0 {
                x.line(other - 8.0, 58.0, other - 24.0, 50.0, grey(1.0));
            }
        } else {
            // and then only blossom
            for i in 0..40 {
                let m = i as f64;
                let u = (t - SPLIT - 0.55) * (0.8 + 0.8 * rnd(m));
                if u < 1.5 {
                    petal(f, i + 100, 0.0, 1.0);
                    f.rect(other + (rnd(m + 3.0) - 0.5) * 22.0 + u * 40.0 * rnd(m + 6.0), 52.0 + (rnd(m + 8.0) - 0.5) * 24.0 - 20.0 * u + 9.0 * u * u, 2.0, 1.0, grey(0.8 + 0.2 * rnd(m)));
                }
            }
        }
        face(x, own, 33.0, 33.0, 17);
        kimono(f, own, 51.5, 0.66, 0.34);
        straw(f, own, 34.5, 0.66, 0.7);
        if t < RUN {
            hilt(f, own + 6.0, 61.0, 1.0, if t > 7.05 { 3 } else { 0 });
        } else if t < 9.95 {
            f.line(own + 9.0, 58.0, own + 26.0, 49.0, grey(1.0));
        } else {
            hilt(f, own + 6.0, 61.0, -1.0, 0);
        }
        grass(f, 80.0, 81.0, 15.0, wind, 0.05, 30, 50.0);
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], _: &[(f64, f64)]) {
        let (t, shot) = (n.t, shot(n.t));
        let wind = Wind {
            t: if t < 7.55 { t } else if t < CUT { 7.55 + (t - 7.55) * 0.08 } else { 7.6 + (t - CUT) * 0.55 },
            more: n.c - t,
            hard: if t < 7.0 { 0.35 + 0.3 * (t * 0.9).sin() } else if t < RUN { 0.05 } else { 0.18 },
        };
        match shot {
            Shot::Wide => wide(n, x, f, &wind),
            Shot::Own => {
                close(x, 0.0, 0.17);
                brim(f, 0.0, 20.0);
                (4..7).for_each(|i| petal(f, i, n.c * 1.05, 80.0));
                if t > 3.3 && t < 4.4 {
                    // a drop of sweat
                    f.rect(69.0, (30.0 + (t - 3.2) * 22.0).min(66.0), 1.0, 3.0, grey(0.9));
                }
            }
            Shot::Other => {
                close(x, 0.0, 0.12);
                brim(f, 0.0, 24.0);
                let h = if t > 5.2 { 2.0 } else if t > 4.9 && t < 5.0 { 1.0 } else { 5.0 };
                for px in [17.0, 49.0] {
                    x.rect(px, 40.0 - h / 2.0, 15.0, h + 2.0, grey(1.0));
                    x.rect(px + if t > 5.2 { 5.0 } else { 3.0 }, 40.0 - h / 2.0, 4.0, h + 2.0, grey(0.05));
                }
                (14..17).for_each(|i| petal(f, i, n.c * 1.05, 80.0));
            }
            Shot::Thumb => {
                x.stamp(&pic("film sleeve", 80, 80, (0.0, 0.0), |x| {
                    x.rect(0.0, 0.0, 80.0, 80.0, grey(0.08));
                    x.plate(40.0, 46.0, &[(-60.0, -34.0), (10.0, -46.0), (60.0, -20.0), (60.0, 50.0), (-60.0, 50.0)], &[0.03, 0.09, 0.15, 0.22, 0.3].map(grey));
                }), 0.0, 0.0);
                grip(x, 0.0, t > 6.35, t > 6.3, 0.05);
                x.rect(if t > 6.35 { 48.0 } else { 44.0 }, 30.0, 1.0, 20.0, grey(0.5));
                if t > 6.35 {
                    f.spark(42.0, 33.0, 1.0 + r(4.0 * (1.0 - cl((t - 6.35) / 0.3))), grey(1.0));
                }
            }
        }
        for i in 0..if shot == Shot::Wide { 22 } else { 4 } {
            petal(if i % 3 != 0 { &mut *x } else { &mut *f }, i, wind.gone(0.55, 1.0), 80.0);
        }
        // the cut: black, one white line, and then it's quiet
        if t > CUT - 0.05 && t < CUT + 0.03 {
            f.rect(0.0, 0.0, 80.0, 80.0, BLACK);
        }
        let u = (t - CUT) / 0.45;
        if u > 0.0 && u < 1.0 {
            if u < 0.18 {
                f.rect(0.0, 0.0, 80.0, 80.0, 0xFFFFFF);
            }
            for px in 0..80 {
                let px = px as f64;
                let w = 6.0 * (1.0 - u).powi(2) * (PI * px / 80.0).sin();
                f.rect(px, 58.0 - px * 0.42 - w / 2.0, 1.0, w.max(1.0), if u < 0.18 { BLACK } else { 0xFFFFFF });
            }
        }
        // one petal comes down between them, and it's in two as well
        if t > 8.75 && t < SPLIT + 1.2 {
            let v = t - 8.75;
            let y = 12.0 + v * 26.0;
            if v < 1.0 {
                f.rect(40.0 + 3.0 * (v * 6.0).sin(), y, 2.0, 1.0, grey(1.0));
            } else {
                f.dot(40.0 - (v - 1.0) * 14.0, y, grey(1.0));
                f.dot(42.0 + (v - 1.0) * 14.0, y + 1.0, grey(1.0));
            }
        }
        worn(f, 80.0, n.c, 5.0);
        if t > 10.55 {
            f.words("ONE CUT", 40.0, 60.0, 1.0, grey(1.0), Some(BLACK), drop_in(t, 10.55, 3.0));
            if t > 10.9 {
                f.words(n.new(), 40.0, 67.0, 2.0, grey(1.0), Some(BLACK), flat);
            }
        }
    }
}

// --------------------------------------------------------------------------- the crossing ---

/// Two to eight of them: the first and the last fight, and everyone between them watches.
mod four {
    use super::*;
    const FULL: f64 = 7.4;
    const RUN: f64 = 8.3;
    const CUT: f64 = 8.42;
    const SPLIT: f64 = 9.6;
    /// they duck into the grass, and come up again at their own ends
    const HOME: f64 = 11.35;
    const END: f64 = 12.3;
    const Q: [f64; 4] = [2.5, 4.1, 5.8, FULL];
    /// Where the cherry trees stand and which way they lean, for each number of windows.
    const TREES: [&[(f64, f64)]; 7] = [
        &[(3.0, 1.0), (157.0, -1.0)],
        &[(62.0, -1.0), (178.0, 1.0)],
        &[(96.0, -1.0), (226.0, 1.0)],
        &[(96.0, -1.0), (306.0, 1.0)],
        &[(96.0, -1.0), (386.0, 1.0)],
        &[(96.0, -1.0), (236.0, -1.0), (326.0, 1.0), (466.0, 1.0)],
        &[(96.0, -1.0), (256.0, -1.0), (386.0, 1.0), (546.0, 1.0)],
    ];
    pub const FILM: Film = Film { end: END, shake: still, eyes: |n| vec![Pair { none: true, ..EYES }; n.many], paint, over: Some(over) };
    pub const SCENE: Scene = Scene {
        name: "Samurai Two", cells: row, few: 2, many: 8, best: 4, len: 13.0, win: 10.55,
        gates: |_| vec![(25, 2.4), (50, 3.95), (75, 5.55)], rest: 7.25, bar: (0.2, 7.65),
        label: "WAITING", lab: 0xC9C9C9, col: |_, _| PAPER, num: PAPER,
        script: |t, _| quarters(t as f64, &Q) as f32, view, draw: |p, a| show(p, a, a.who.len(), &FILM), sound,
    };
    /// With one of the two at first; then in the middle, where the hand and the foot are, they run past each other and the post
    /// falls.
    fn view(t: f32, many: usize) -> f32 {
        keys(t as f64, &[(4.3, 0.0), (4.9, (many as f64 - 1.0) / 2.0)]) as f32
    }
    /// The outer windows go close to, then the two in the middle.
    fn outer(t: f64) -> bool {
        (3.0..4.55).contains(&t)
    }
    fn middle(t: f64) -> bool {
        (4.75..6.4).contains(&t)
    }
    /// Which windows show a hand on its sword and a foot in the dust. With three it's the same one, first the one and then the
    /// other; with two there's no room for a foot: the second one's eyes are there.
    fn hand(t: f64, many: usize) -> Option<usize> {
        (middle(t) && (many != 3 || t < 5.6)).then_some(if many == 3 { 1 } else { (many - 1) / 2 - usize::from(many > 4 && many % 2 == 1) })
    }
    fn foot(t: f64, many: usize) -> Option<usize> {
        (middle(t) && many > 2 && (many != 3 || t >= 5.6)).then_some(if many == 3 { 1 } else { many / 2 + usize::from(many % 2 == 1) })
    }
    fn second(t: f64, many: usize) -> bool {
        middle(t) && many == 2
    }
    /// Companion `i` isn't out in the field just now: its window is close to something.
    fn shut(t: f64, i: usize, many: usize) -> bool {
        outer(t) && (i == 0 || i == many - 1) || hand(t, many) == Some(i) || foot(t, many) == Some(i) || second(t, many)
    }
    /// Where one that watches stands: with an odd number the middle one is beside the post, not behind it.
    fn place(i: usize, many: usize) -> f64 {
        i as f64 * 80.0 + 40.0 + if many % 2 == 1 && i == many / 2 { 19.0 } else { 0.0 }
    }
    fn dip(t: f64) -> f64 {
        46.0 * if t < HOME + 0.35 { ease((t - HOME) / 0.33) } else { 1.0 - ease((t - HOME - 0.37) / 0.38) }
    }
    /// Where the two of them stand.
    fn stand(t: f64, w: f64) -> (f64, f64) {
        if t > HOME + 0.35 {
            return (40.0, w - 40.0);
        }
        let k = cl((t - RUN) / 0.24);
        let q = k * k * (3.0 - 2.0 * k);
        (mix(36.0, w - 36.0, q), mix(w - 36.0, 36.0, q))
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s = howl(0.4, 8.2);
        for a in [2.5, 4.1, 5.8] {
            s.extend(knock(a));
        }
        for (a, loud) in [(3.0, 0.3), (4.75, 0.3), (6.4, 0.3), (7.4, 0.38)] {
            s.extend(drum(a, loud));
        }
        s.extend(ring_out(CUT));
        s.extend([(5250.0, 2300.0, 1500.0, 40.0, 0.2, Hiss), (5250.0, 900.0, 500.0, 60.0, 0.14, Sine), (5700.0, 500.0, 250.0, 260.0, 0.10, Hiss), (RUN * 1000.0, 300.0, 1700.0, 160.0, 0.26, Hiss)]);
        s.extend([(SPLIT * 1000.0, 1300.0, 400.0, 160.0, 0.2, Hiss), (SPLIT * 1000.0 + 60.0, 260.0, 90.0, 420.0, 0.2, Sine), (SPLIT * 1000.0 + 480.0, 140.0, 60.0, 250.0, 0.24, Sine)]);
        s.extend([(10050.0, 1900.0, 1200.0, 35.0, 0.2, Hiss), (10070.0, 700.0, 300.0, 70.0, 0.18, Sine), (HOME * 1000.0, 400.0, 900.0, 300.0, 0.12, Hiss)]);
        put(b, s);
    }
    /// The post between them, with the old number on it: as it stands when there are four of them.
    fn post(x: &mut Px, word: &str) {
        x.rect(157.0, 42.0, 6.0, 28.0, grey(0.12));
        x.rect(157.0, 42.0, 1.0, 28.0, grey(0.4));
        x.rect(143.0, 38.0, 34.0, 13.0, grey(0.1));
        x.rect(144.0, 39.0, 32.0, 11.0, grey(0.86));
        x.words(word, 160.0, 42.0, 1.0, grey(0.05), None, flat);
    }
    /// A foot that slides back in the dust.
    fn slide(x: &mut Px, f: &mut Px, t: f64, left: f64) {
        let by = 8.0 * ease((t - 5.65) / 0.3);
        x.with(|x| {
            x.only(left, 0.0, 80.0, 80.0);
            x.rect(left, 58.0, 80.0, 22.0, grey(0.34));
            for i in 0..20 {
                x.rect(left + rnd(i as f64) * 80.0, 59.0 + rnd(i as f64 + 4.0) * 18.0, 4.0, 1.0, grey(0.24));
            }
            x.plate(left + 44.0 - by, 20.0, &[(-14.0, -20.0), (16.0, -20.0), (22.0, 24.0), (-22.0, 24.0)], &[0.03, 0.1, 0.17, 0.24, 0.4].map(grey));
            x.rect(left + 18.0 - by, 54.0, 34.0, 4.0, grey(0.62));
            x.rect(left + 20.0 - by, 46.0, 22.0, 8.0, grey(0.92));
            x.rect(left + 27.0 - by, 46.0, 2.0, 9.0, grey(0.2));
        });
        if t > 5.65 {
            f.steam(t, 5.65, (left + 24.0 - by, 60.0), (-22.0, -3.0), 0.8, 12, [grey(0.75), grey(0.55)], 3.0);
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], _: &[(f64, f64)]) {
        let (t, w, many) = (n.t, n.w, n.many);
        let wind = Wind {
            t: if t < 7.7 { t } else if t < CUT { 7.7 + (t - 7.7) * 0.08 } else { 7.75 + (t - CUT) * 0.55 },
            more: n.c - t,
            hard: if t < 7.0 { 0.38 + 0.3 * (t * 0.9).sin() } else if t < RUN { 0.04 } else { 0.18 },
        };
        field(x, w, &wind, w / 2.0);
        for (px, s) in TREES[many - 2] {
            cherry(x, *px, 60.0, *s, &wind);
        }
        grass(x, w, 67.0, 12.0, &wind, 0.18, r(w * 150.0 / 320.0) as i32, 3.0);
        let (since, word) = (t - SPLIT, n.old("DUEL"));
        x.with(|x| {
            x.shift(w / 2.0 - if many % 2 == 1 { 21.0 } else { 0.0 } - 160.0, 0.0);
            if since <= 0.0 {
                return post(x, word);
            }
            let (a, b) = ((120.0, 60.0), (200.0, 28.0));
            x.with(|x| {
                x.only_side(a, b, false);
                post(x, word);
            });
            if since < 1.2 {
                x.with(|x| {
                    x.shift(r(-13.0 * since), r(8.0 * since + 48.0 * since * since));
                    x.only_side(a, b, true);
                    post(x, word);
                });
            }
        });
        for i in 0..r(w * 46.0 / 320.0) as i32 {
            petal(if i % 3 != 0 { &mut *x } else { &mut *f }, i, wind.gone(0.55, 1.0), w);
        }
        if outer(t) {
            for left in [0.0, w - 80.0] {
                close(x, left, 0.16);
                f.rect(left - 1.0, 0.0, 2.0, 80.0, BLACK);
            }
        }
        if second(t, many) {
            close(x, 80.0, 0.16);
            f.rect(79.0, 0.0, 2.0, 80.0, BLACK);
        }
        let (hand, foot) = (hand(t, many).map(|i| i as f64 * 80.0), foot(t, many).map(|i| i as f64 * 80.0));
        if let Some(left) = hand {
            close(x, left, 0.1);
            x.with(|x| {
                x.only(left, 0.0, 80.0, 80.0);
                grip(x, left, t > 5.25, t > 5.2, 0.02);
            });
            if t > 5.25 {
                f.spark(left + 42.0, 33.0, 1.0 + r(4.0 * (1.0 - cl((t - 5.25) / 0.3))), grey(1.0));
            }
        }
        if let Some(left) = foot {
            close(x, left, 0.1);
            slide(x, f, t, left);
        }
        grass(f, w, 82.0, 13.0, &wind, 0.05, many as i32 * 26, 50.0);
        if let Some(left) = foot.or(second(t, many).then_some(80.0)) {
            f.clear(left, 60.0, 80.0, 20.0);
        }
        if outer(t) {
            f.clear(0.0, 60.0, 80.0, 20.0);
            f.clear(w - 80.0, 60.0, 80.0, 20.0);
        }
        if t > CUT - 0.05 && t < CUT + 0.03 {
            f.rect(0.0, 0.0, w, 80.0, BLACK);
        }
        worn(f, w, n.c, 4.0);
    }

    /// The pair of eyes `i` with its middle at this square, `s` of its usual size.
    fn look(n: &Now, p: &mut Pen, i: usize, (x, y): (f64, f64), s: f64, e: Pair) {
        p.with(|p| {
            p.shift((x * SQ - 125.0 * s) as f32, (y * SQ - 107.5 * s) as f32);
            p.scale(s as f32, s as f32);
            n.eyes(p, i, &Pair { col: faded(n.t, END), ..e });
        });
    }
    /// One of the two who fight, under its eyes (`x`) and over them (`h`). `d`: which way it faces.
    fn fighter(x: &mut Px, h: &mut Px, t: f64, at: f64, d: f64, other: bool) {
        let down = r(dip(t));
        x.with(|x| {
            x.shift(0.0, down);
            face(x, at, 36.0, 36.0, 19);
            kimono(x, at, 54.0, 0.72, if other { 0.2 } else { 0.36 });
            if t < RUN {
                hilt(x, at + d * 7.0, 63.0, d, if t > 7.1 { 3 } else { 0 });
            } else if t < 10.05 {
                x.line_by(at + d * 10.0, 60.0, at + d * 30.0, 50.0, grey(1.0), 1.4);
            } else {
                hilt(x, at + d * 7.0, 63.0, -d, 0);
            }
        });
        h.with(|h| {
            h.shift(0.0, down);
            if !other || t <= SPLIT {
                straw(h, at, 37.0, 0.74, if other { 0.42 } else { 0.72 });
            } else if t < SPLIT + 0.6 {
                let k = (t - SPLIT) / 0.6;
                cut_straw(h, at, 37.0, 0.74, 0.42, 14.0 * k, 30.0 * k * k - 8.0 * (PI * k).sin());
            }
        });
        if t > RUN && t < CUT + 0.02 {
            for i in 0..7 {
                x.rect(at - d * (20.0 + rnd(i as f64) * 50.0), 42.0 + i as f64 * 4.0, 40.0, 1.0, grey(1.0));
            }
        }
    }
    /// Everyone's robes, then their eyes, then their hats: the two who fight go from window to window.
    fn over(n: &Now, p: &mut Pen) {
        let (t, w, many) = (n.t, n.w, n.many);
        let (on, there, two) = (on(t, END), super::super::there(t, END), stand(t, w));
        let two = [(0, two.0, 1.0), (many - 1, two.1, -1.0)];
        let (mut under, mut hats) = (Px::new(w as i32, 80), Px::new(w as i32, 80));
        for x in [&mut under, &mut hats] {
            // (this window shows no more than its own part)
            x.only(n.at.i as f64 * 80.0, 0.0, 80.0, 80.0);
        }
        if there > 0.0 {
            for (i, at, d) in two {
                if !shut(t, i, many) {
                    fighter(&mut under, &mut hats, t, at, if t > HOME { -d } else { d }, i > 0);
                }
            }
            for i in 1..many - 1 {
                if !shut(t, i, many) {
                    let at = place(i, many);
                    face(&mut under, at, 45.0, 34.0, 18);
                    kimono(&mut under, at, 63.0, 0.6, 0.28);
                    let (mut sway, mut up) = (0.0, 0.0);
                    if t > RUN && t < 9.2 {
                        // what a wind they make
                        (sway, up) = (6.0 * ((t - RUN) * 9.0).sin() * (-2.0 * (t - RUN)).exp(), 26.0 * hill(t, RUN + 0.05, RUN + 0.7));
                    }
                    straw(&mut hats, at + sway, 46.0 - up, 0.7, 0.55);
                }
            }
            if outer(t) {
                brim(&mut hats, 0.0, 22.0);
                brim(&mut hats, w - 80.0, 22.0);
            }
            if second(t, many) {
                brim(&mut hats, 80.0, 24.0);
            }
            under.clear(0.0, 76.0, w, 4.0);
            under.thin(there);
            under.onto(p, 0, many as i32, (0, 0));
        }
        eyes(n, p, on, two);
        if there > 0.0 {
            if t > 10.65 {
                hats.words("ONE CUT", w / 2.0, 8.0, 2.0, grey(1.0), Some(BLACK), drop_in(t, 10.65, 4.0));
                if t > 11.0 {
                    hats.words(n.new(), w / 2.0, 62.0, 2.0, grey(1.0), Some(BLACK), flat);
                }
            }
            hats.clear(0.0, 76.0, w, 4.0);
            hats.thin(there);
            hats.onto(p, 0, many as i32, (0, 0));
        }
        // one line right across, and then nothing moves
        let u = (t - CUT) / 0.5;
        if u > 0.0 && u < 1.0 {
            let (back, c) = if u < 0.16 { (true, BLACK) } else { (false, 0xFFFFFF) };
            let mut line = Px::new(w as i32, 80);
            if back {
                line.rect(0.0, 0.0, w, 80.0, 0xFFFFFF);
            }
            for px in 0..w as i32 {
                let px = px as f64;
                let thick = 9.0 * (1.0 - u).powi(2) * (PI * px / w).sin();
                line.rect(px, 71.0 - px * 0.17 * 320.0 / w - thick / 2.0, 1.0, thick.max(1.0), c);
            }
            line.onto(p, 0, many as i32, (0, 0));
        }
    }
    fn eyes(n: &Now, p: &mut Pen, on: f64, two: [(usize, f64, f64); 2]) {
        const HIGH: f64 = 107.5 / SQ;
        let (t, many) = (n.t, n.many);
        let open = if t < 1.0 {
            1.0
        } else if t < RUN {
            mix(1.0, 0.5, ease((t - 1.2) / 0.4))
        } else if t < SPLIT + 0.2 {
            0.1
        } else {
            mix(0.1, 1.0, ease((t - SPLIT - 0.45) / 0.15))
        };
        let joy = keys(t, &[(10.8, 0.0), (11.05, 1.0), (11.25, 1.0), (11.5, 0.0)]);
        for (i, at, d) in two {
            let own = i as f64 * 80.0 + 40.0;
            if hand(t, many) == Some(i) {
                continue;
            }
            if shut(t, i, many) {
                let open = if outer(t) {
                    mix(0.6, 0.22, ease((t - 3.5) / 0.5)) * if t > 4.05 && t < 4.2 { 0.5 } else { 1.0 }
                } else {
                    mix(0.34, 0.2, ease((t - 5.3) / 0.2))
                };
                p.with(|p| {
                    p.only(i as f32 * 250.0, 0.0, 250.0, 250.0);
                    look(n, p, i, (own + d * 2.0 * (n.c * 0.9).sin(), 43.0), 1.1, Pair { open, ..EYES });
                });
                continue;
            }
            // (the one whose hat it was)
            let open = if i > 0 && t > SPLIT + 0.4 && t < 10.7 { 1.12 } else { open };
            let w = if t > RUN && t < CUT + 0.02 { 1.5 } else { 1.0 };
            look(n, p, i, (mix(own, at, on), mix(HIGH, 45.0, on) + dip(t)), mix(1.0, 0.52, on), Pair { open, joy, w, ..EYES });
        }
        for i in (1..many - 1).filter(|i| !shut(t, *i, many)) {
            let (m, d) = (i as f64, if i * 2 < many { 1.0 } else { -1.0 });
            // the ones who watch look from one to the other, then both ways at once as they cross, and at the hat
            let to = if t < RUN {
                let u = n.c * 0.62 + m * 0.5;
                let way = if u.floor() % 2.0 == 0.0 { -1.0 } else { 1.0 };
                way * ((u % 1.0) * 7.0).min(1.0) * ((1.0 - u % 1.0) * 7.0).min(1.0)
            } else if t < CUT + 0.35 {
                d * mix(-1.0, 1.0, cl((t - RUN) / 0.2))
            } else {
                0.0
            };
            let hat = d * 0.8 * keys(t, &[(SPLIT - 0.1, 0.0), (SPLIT + 0.15, 1.0), (10.5, 1.0), (10.7, 0.0)]);
            let open = if t > CUT && t < SPLIT { 1.1 } else { 1.0 } * (1.0 - 0.94 * bump(t, 1.5 + m * 0.5, 1.75 + m * 0.5));
            let y = 54.0 + 5.0 * hill(t, RUN, RUN + 0.6);
            look(n, p, i, (mix(m * 80.0 + 40.0, place(i, many), on) + on * (to * 5.0 + hat * 4.0), mix(HIGH, y, on)), mix(1.0, 0.5, on), Pair { open, joy, ..EYES });
        }
    }
}
pub const SOLO: Scene = one::SCENE;
pub const GROUP: Scene = four::SCENE;

#[cfg(test)]
#[test]
fn theme_film() {
    super::tests::same_as_film("film", &one::FILM, &four::FILM);
    super::tests::sounds_like_film("film", [&SOLO, &GROUP]);
}
