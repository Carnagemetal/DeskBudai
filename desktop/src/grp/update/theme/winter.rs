//! The Winter Crown. The Throne Of Plugs: four plugs light a throne of spare parts, and a crown comes down. Baby Dragon: an egg
//! each, and every dragon sneezes something of its own. The Ice Wall: a horn, an army in the dark, and a dragon that answers.
//! The Clockwork Map: everyone winds up a land on a flat brass map, then the sun. All of it is made up for this.

use super::super::pen::{C, GOLD, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along};
use super::gear::{face, robe};
use super::kit::*;
use super::tale::{MID, Tale, World, cells, show};
use super::{EYES, Notes, Now, Pair, put, tune};
use std::rc::Rc;

const PALE_GOLD: C = 0xFFF1B8;
const FIRE: C = 0xF2803A;
const TORCH: C = 0xF2A040;
const POST: C = 0x6B4526;
const POLE: C = 0xA9743F;
const IRON: C = 0x2A2028;
const PLUG: C = 0xE8E2D0;
const CLOTHS: [C; 8] = [0x4A6A3E, 0x5B4FA8, 0xA8642E, 0x2F6484, 0x7E3E8A, 0x9A3F4E, 0x3E7A72, 0x7A6A3A];
/// Cloaks and furs for the cold. (The last two are only seen with seven and eight.)
const COLD_CLOAKS: [C; 6] = [0x2E3440, 0x3A3448, 0x40382E, 0x2C3A48, 0x4A2E36, 0x2E4438];
const FURS: [C; 6] = [0x6E7A6E, 0x8A93A8, 0x9A7650, 0x7088A8, 0xC9B59A, 0xDDE4F2];

// ------------------------------------------------------------------------------- shared bits ---

fn step(t: f64, a: f64, b: f64) -> f64 {
    ease((t - a) / (b - a))
}
/// From 0 to 1, going a little too far first.
fn over(u: f64) -> f64 {
    if u <= 0.0 { 0.0 } else if u >= 1.0 { 1.0 } else { 1.0 + 2.2 * (u - 1.0).powi(3) + 1.2 * (u - 1.0).powi(2) }
}
/// Number `i` of `n`, shared out evenly from `a` to `b`.
fn share(i: usize, n: usize, a: f64, b: f64) -> f64 {
    if n < 2 { a } else { a + (b - a) * i as f64 / (n - 1) as f64 }
}
fn lim(v: f64, most: f64) -> f64 {
    v.clamp(-most, most)
}
/// The eyes at this place in their own window, this big.
fn placed(on: f64, x: f64, y: f64, size: f64) -> Pair {
    Pair { size: mix(1.0, size, on), x: on * (x - 40.0) * SQ, y: on * (y - MID) * SQ, ..EYES }
}
fn look(e: &mut Pair, on: f64, t: f64, (a, b): (f64, f64), x: f64, y: f64) {
    let k = keys(t, &[(a, 0.0), (a + 0.25, 1.0), (b, 1.0), (b + 0.25, 0.0)]);
    e.x += on * x * k;
    e.y += on * y * k;
}
/// Only in Companion `i`'s own window. (The chat box is one picture.)
fn at_home(l: &mut Px, w: &World, i: usize, f: impl FnOnce(&mut Px)) {
    l.with(|l| {
        if !w.chat {
            l.only(w.cells[i].0, w.cells[i].1, 80.0, 80.0);
        }
        f(l);
    });
}
fn faint(x: &mut Px, a: f64, f: impl FnOnce(&mut Px)) {
    if a > 0.0 {
        x.with(|x| {
            x.alpha(a.min(1.0));
            f(x);
        });
    }
}
/// A glow that's kept, `k` as strong.
fn halo(x: &mut Px, (px, py): (f64, f64), rad: f64, c: C, a: f64, k: f64) {
    let rad = r(rad);
    if rad < 2.0 || k <= 0.0 {
        return;
    }
    let side = 2 * rad as i32 + 2;
    let p = pic(&format!("halo {rad} {c} {a}"), side, side, (rad, rad), |x| {
        x.shift(-rad, -rad);
        x.glow(rad, rad, rad as i32, c, a);
    });
    faint(x, k, |x| x.stamp(&p, px, py));
}
/// How wide the windows of the top row are, all together.
fn top_wide(w: &World) -> f64 {
    if w.chat { w.w } else { w.cells.iter().filter(|c| c.1 == 0.0).map(|c| c.0 + 80.0).fold(0.0, f64::max) }
}
/// The closing words, in two lines where they don't fit in one.
fn say(f: &mut Px, w: &World, (all, two): (&str, [&str; 2]), t: f64, a: f64, y: f64, (c, edge): (C, C)) {
    if t < a {
        return;
    }
    let wide = top_wide(w);
    if all.len() as f64 * 8.0 <= wide - 4.0 {
        return f.words(all, wide / 2.0, y, 2.0, c, Some(edge), drop_in(t, a, 4.0));
    }
    for (i, s) in two.iter().enumerate() {
        f.words(s, wide / 2.0, y + i as f64 * 12.0, 2.0, c, Some(edge), drop_in(t, a + i as f64 * 0.2, 4.0));
    }
}
/// The new version's number, a moment after the words.
fn number(n: &Now, f: &mut Px, x: f64, y: f64, p: f64, a: f64) {
    if !n.new().is_empty() {
        f.words(n.new(), x, y, p, PURE, Some(0x1A1020), drop_in(n.t, a + 0.5, 4.0));
    }
}
/// Over somebody's eyes.
fn covers(mid: &[(f64, f64)], x: f64, y: f64, (wide, high): (f64, f64)) -> bool {
    mid.iter().any(|p| (x - p.0).abs() < wide && (y - p.1).abs() < high)
}
/// The column that turn number `turn` (with parts of one) is in.
fn column(many: usize, turn: f32) -> f32 {
    let l = cells(many);
    let at = |i: usize| l.get(i.min(l.len().saturating_sub(1))).map_or(0.0, |c| c.0 as f32);
    let i = turn.max(0.0);
    at(i as usize) + (at(i as usize + 1) - at(i as usize)) * i.fract()
}

/// A line whose thickness needn't be a whole number: what's over is drawn that much fainter, along its right side and its foot.
fn stroke(x: &mut Px, x0: f64, y0: f64, x1: f64, y1: f64, c: C, thick: f64) {
    let (whole, part) = (thick.floor(), thick.fract());
    let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0);
    for i in 0..=n as i32 {
        let k = i as f64 / n;
        let (l, t) = (r(mix(x0, x1, k) - thick / 2.0 + 0.5), r(mix(y0, y1, k) - thick / 2.0 + 0.5));
        x.rect(l, t, whole, whole, c);
        if part > 0.01 {
            x.rect_a(l + whole, t, 1.0, whole, c, part);
            x.rect_a(l, t + whole, whole, 1.0, c, part);
            x.rect_a(l + whole, t + whole, 1.0, 1.0, c, part * part);
        }
    }
}
/// Square stones, `w` by `h`.
fn stones(x: &mut Px, w: f64, h: f64, c: C, seed: f64) {
    let (d, l) = (dark(c, 0.38), light(c, 0.13));
    x.rect(0.0, 0.0, w, h, c);
    for j in 0..(h / 7.0).ceil() as i32 {
        let y = j as f64 * 7.0;
        x.rect(0.0, y, w, 1.0, d);
        for i in 0..((w + 13.0) / 13.0).ceil() as i32 {
            let a = (i * 13 + j % 2 * 6) as f64;
            if a < w {
                x.rect(a, y, 1.0, (h - y).min(7.0), d);
            }
            if rnd((i * 7 + j * 13) as f64 + seed) > 0.6 {
                x.rect(a + 1.0, y + 1.0, (w - a - 1.0).clamp(0.0, 11.0), 1.0, l);
            }
        }
    }
}
fn flame(x: &mut Px, px: f64, y: f64, c: f64, s: f64) {
    let h = (6.0 + 1.5 * (c * 17.0 + px).sin()) * s;
    for j in 0..h.ceil().max(0.0) as i32 {
        let j = j as f64;
        let w = (1.0 - j / h) * 3.0 * s + 0.5;
        x.rect(px - w + (c * 13.0 + j + px).sin() * 0.6, y - j, 2.0 * w, 1.0, if j < h * 0.35 { PALE_GOLD } else if j < h * 0.65 { GOLD } else { FIRE });
    }
}
fn torch(x: &mut Px, px: f64, y: f64, c: f64, s: f64) {
    x.glow(px, y - 3.0, r(15.0 * s) as i32, 0xD98A3A, 0.6);
    x.rect(px - 1.0, y, 2.0, 9.0 * s, POST);
    x.rect(px - 2.0, y - 1.0, 4.0, 2.0, IRON);
    flame(x, px, y - 2.0, c, s);
}
/// A torch in somebody's hand, with this much of it lit.
fn hand_torch(f: &mut Px, (x, y): (f64, f64), (c, lit, size): (f64, f64, f64), wide: f64, sleeve: C) {
    halo(f, (x, y - 13.0), wide, TORCH, 0.6, lit);
    f.rect(x - 1.0, y - 9.0, 3.0, 60.0, POST);
    f.rect(x - 2.0, y - 10.0, 5.0, 3.0, IRON);
    flame(f, x + 0.5, y - 11.0, c, size);
    f.rect(x - 3.0, y + 10.0, 7.0, 6.0, sleeve);
}
/// A cloak with a deep fur collar.
fn cloak(c: C, fur: C) -> Rc<Pic> {
    pic(&format!("cloak {c} {fur}"), 76, 52, (38.0, 8.0), |x| {
        x.plate(0.0, 0.0, &[(-15.0, 1.0), (15.0, 1.0), (25.0, 9.0), (30.0, 42.0), (-30.0, 42.0), (-25.0, 9.0)], &tones(c));
        for q in [-12.0, -5.0, 6.0, 13.0] {
            for j in 14..42 {
                x.dot(q + q * (j - 14) as f64 * 0.018, j as f64, dark(c, 0.5));
            }
        }
        let t = tones(fur);
        for i in -27..=27 {
            let i = i as f64;
            let u = i.abs() / 27.0;
            let (top, foot) = (-3.0 + u * u * 9.0 + if i.abs() < 14.0 { 4.0 } else { 0.0 }, 15.0 - u * u * 2.0 + 3.0 * rnd(i + 3.0));
            let mut j = (top - 1.5 * rnd(i + 50.0)).floor();
            while j < foot {
                let (v, k) = (rnd((i / 2.0).floor() * 7.0 + ((j + i * 0.4) / 3.0).floor() * 31.0), (j - top) / (foot - top));
                x.dot(i, j, if j >= foot - 1.0 { t[0] } else if j < top + 1.0 { t[4] } else if v > 0.68 { t[3] } else if v > 0.3 - 0.2 * k { t[2] } else { t[1] });
                j += 1.0;
            }
        }
        x.disc(0.0, 13.0, 2.6, 0x8A93A8);
        x.disc(0.0, 13.0, 1.6, 0xDDE4F2);
    })
}
/// The fur of a hood, behind a face.
fn fur_hood(x: &mut Px, cx: f64, cy: f64, fur: C) {
    x.oval(cx, cy, 18.0, 20.0, 0x0D0A18);
    let t = tones(fur);
    for a in 0..70 {
        let a = a as f64;
        let ((s, z), out) = ((PI * (a / 69.0)).sin_cos(), 21.0 + 3.0 * rnd(a + 7.0));
        for k in 0..7 {
            let k = k as f64;
            x.rect(cx + z * (out - k), cy + 2.0 - s * (out - k) * 1.02, 2.0, 2.0, if k == 0.0 { t[1] } else if rnd(a + k * 9.0) > 0.5 { t[2] } else { t[3] });
        }
    }
    for q in [-1.0, 1.0] {
        for j in 0..14 {
            let j = j as f64;
            x.rect(cx + q * 19.0 - 3.0 + rnd(j) * 2.0, cy + j, 6.0, 1.0, if rnd(j + q) > 0.5 { t[2] } else { t[1] });
        }
    }
}
/// A mains plug that points along `a`.
fn plug(x: &mut Px, px: f64, y: f64, a: f64, c: C, s: f64) {
    let (dy, dx) = a.sin_cos();
    let (nx, ny) = (-dy, dx);
    stroke(x, px - dx * 7.0 * s, y - dy * 7.0 * s, px, y, dark(c, 0.35), 2.0 * s);
    stroke(x, px, y, px + dx * 4.0 * s, y + dy * 4.0 * s, dark(c, 0.55), 7.0 * s);
    stroke(x, px, y, px + dx * 4.0 * s, y + dy * 4.0 * s, c, 5.0 * s);
    x.line(px - nx * 1.5 * s, y - ny * 1.5 * s, px + dx * 3.0 * s - nx * 1.5 * s, y + dy * 3.0 * s - ny * 1.5 * s, light(c, 0.4));
    for q in [-1.7, 1.7] {
        stroke(x, px + dx * 7.0 * s + nx * q * s, y + dy * 7.0 * s + ny * q * s, px + dx * 10.0 * s + nx * q * s, y + dy * 10.0 * s + ny * q * s, 0xE9D79A, s.max(1.0));
    }
}
/// A piece of an old keyboard.
fn keyboard(x: &mut Px, (px, y): (f64, f64), (w, h): (f64, f64), c: C, seed: f64) {
    x.rect(px - 1.0, y - 1.0, w + 2.0, h + 2.0, 0x0C0D14);
    x.rect(px, y, w, h, dark(c, 0.45));
    x.rect(px, y, w, 1.0, light(c, 0.3));
    let mut j = 1.0;
    while j + 2.0 <= h {
        let mut i = 1.0;
        while i + 2.0 <= w {
            let q = rnd(i * 3.0 + j * 11.0 + seed);
            x.rect(px + i, y + j, 3.0, 3.0, if q > 0.94 { 0xE9685F } else if q > 0.88 { 0x40D6BF } else { c });
            x.rect(px + i, y + j, 3.0, 1.0, light(c, 0.4));
            i += 4.0;
        }
        j += 4.0;
    }
}
fn cap(c: C) -> Rc<Pic> {
    pic(&format!("winter cap {c}"), 44, 24, (22.0, 22.0), |x| {
        x.plate(0.0, 0.0, &[(-17.0, -8.0), (-15.0, -14.0), (-8.0, -18.0), (8.0, -18.0), (15.0, -14.0), (17.0, -8.0)], &tones(c));
        x.rect(-18.0, -10.0, 36.0, 3.0, dark(c, 0.5));
        x.rect(-18.0, -10.0, 36.0, 1.0, light(c, 0.5));
    })
}
/// A sleeve, with a hand at its end.
fn arm(f: &mut Px, x0: f64, y0: f64, x1: f64, y1: f64, c: C) {
    stroke(f, x0, y0, x1, y1, dark(c, 0.6), 7.0);
    stroke(f, x0, y0, x1, y1, c, 5.0);
    f.disc(x1, y1, 3.2, 0x1A1016);
    f.disc(x1 - 0.5, y1 - 0.5, 2.3, 0x8A6A50);
}
/// A little lightning.
fn zap(f: &mut Px, from: (f64, f64), to: (f64, f64), seed: f64, c: C) {
    let mut a = from;
    for k in 1..=5 {
        let k = k as f64;
        let off = |n: f64| if k < 5.0 { (rnd(seed + k + n) - 0.5) * 9.0 } else { 0.0 };
        let b = (mix(from.0, to.0, k / 5.0) + off(0.0), mix(from.1, to.1, k / 5.0) + off(9.0));
        stroke(f, a.0, a.1, b.0, b.1, c, 2.0);
        f.line(a.0, a.1, b.0, b.1, PURE);
        a = b;
    }
}
/// A great horn at somebody's mouth. `blown`: the clock its sound goes out by.
fn horn(f: &mut Px, x: f64, y: f64, blown: Option<f64>) {
    for i in 0..22 {
        let u = i as f64 / 21.0;
        f.disc(x - i as f64 * 0.95, y + 5.0 * (u * 2.6).sin() - u * u * 9.0, 1.0 + u * 4.0, if i % 7 == 5 { 0xB9A06A } else if i % 2 == 1 { 0xF1E6CC } else { 0xDCCDA6 });
    }
    f.disc(x - 21.0, y - 6.0, 4.0, 0x4A3A2A);
    if let Some(c) = blown {
        for k in 0..4 {
            let d = (c * 16.0 + k as f64 * 4.0) % 16.0;
            for a in -5..=5 {
                let a = a as f64;
                f.dot(x - 25.0 - d + a.abs() * 0.5, y - 8.0 + a * (d * 0.12 + 0.5), PURE);
            }
        }
    }
}
/// A tongue of fire from here to there, this wide at each end.
fn blaze(x: &mut Px, (px, py): (f64, f64), (qx, qy): (f64, f64), (w0, w1): (f64, f64), c: f64) {
    let long = (qx - px).hypot(qy - py);
    if long < 1.0 {
        return;
    }
    let (dx, dy) = ((qx - px) / long, (qy - py) / long);
    for (k, col) in [(1.0, 0xC9442E), (0.78, FIRE), (0.5, GOLD), (0.26, 0xFFF6D0)] {
        for i in 0..(long * if k > 0.9 { 1.0 } else { 0.7 + 0.3 * k }).ceil() as i32 {
            let i = i as f64;
            let w = mix(w0, w1, (i / long).powf(0.8)) * k * (1.0 + 0.22 * (i * 0.55 - c * 20.0 + k * 5.0).sin() + 0.14 * (i * 1.3 + k * 9.0).sin());
            x.disc(px + dx * i, py + dy * i + (i * 0.2 + c * 9.0).sin() * w * 0.16, w.max(0.6), col);
        }
    }
    for i in 0..(long * 0.5).ceil() as i32 {
        let (u, n) = (rnd(i as f64 * 3.0), i as f64);
        x.dot(px + dx * long * u + rnd(n) * 6.0, py + dy * long * u + (rnd(n + 8.0) - 0.5) * w1 * 3.1 * u, if i % 2 == 1 { GOLD } else { FIRE });
    }
}
/// A toothed wheel of radius `rad`. `flat`: how far it's seen from the side. `hole`: how much of it isn't there.
#[allow(clippy::too_many_arguments)]
fn cog(x: &mut Px, cx: f64, cy: f64, rad: f64, teeth: i32, rot: f64, c: C, flat: f64, hole: f64) {
    let (t, reach) = (tones(c), rad + 2.0);
    let mut j = -(reach * flat).ceil();
    while j <= reach * flat {
        let mut i = -reach;
        while i <= reach {
            let y = j / flat;
            let d = i.hypot(y);
            if d <= rad + 2.0 && d >= rad * hole {
                let a = y.atan2(i) + rot;
                let tooth = if (a * teeth as f64).cos() > 0.0 { 2.0 } else { 0.0 };
                let gap = d > rad * hole + 1.5 && d < rad * 0.72 && rad > 7.0 && (a * 2.0).cos().abs() > 0.38;
                if d <= rad + tooth && !gap {
                    let lit = i + y < 0.0;
                    x.dot(cx + i, cy + j, if d > rad + tooth - 1.0 { t[if lit { 4 } else { 0 }] } else if d > rad * 0.72 { t[if lit { 3 } else { 2 }] } else { t[1] });
                }
            }
            i += 1.0;
        }
        j += 1.0;
    }
}

// ------------------------------------------------------------------------ the throne of plugs ---

mod throne {
    use super::*;
    const PLUGGED: [f64; 4] = [2.4, 3.7, 5.0, 6.3];
    const CROWNED: f64 = 7.75;
    const END: f64 = 10.7;
    /// where each plug goes in, from the middle of the throne's foot
    const SOCKETS: [(f64, f64); 4] = [(-22.0, -12.0), (22.0, -14.0), (-20.0, -34.0), (21.0, -36.0)];
    const CABLES: [C; 4] = [0xE9685F, 0x4FC3F7, GOLD, 0x7BE07B];
    const PLUGS: [C; 5] = [PLUG, 0x3E4358, 0x8A93A8, 0xC9BFA6, 0x565E7C];
    const KEYS: [C; 5] = [0xFF6B7E, GOLD, 0x7BE07B, 0x4FC3F7, 0xC79BFF];
    const LAMPS: [C; 3] = [0x6BFF9A, 0xFF6B5E, GOLD];
    const VELVET: C = 0x8E374E;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits each time before a plug is thrown, and at last with one still to come)
    pub const SCENE: Scene = Scene {
        name: "The Throne Of Plugs", cells, few: 1, many: 8, best: 4, len: 11.3, win: 9.1,
        gates: |_| gates(&PLUGGED, 0.55), rest: 5.75, bar: (0.2, 6.7),
        label: "PLUGS", lab: GOLD, col: |_, _| 0x4FB86A, num: WHITE,
        script: |t, _| quarters(t as f64, &PLUGGED) as f32, view, draw: |p, a| show(p, a, &TALE), sound,
    };
    /// Who's on the throne: number two, or whoever is in the middle of a long row in the chat box.
    fn seat(w: &World) -> usize {
        if w.chat && w.n > 4 { (w.n - 1) / 2 } else { usize::from(w.n > 1) }
    }
    /// It goes along the court as each has something to show, and back to the throne for the crown.
    fn view(t: f32, many: usize) -> f32 {
        let k = keys(t as f64, &[(5.5, 0.0), (6.3, 1.0)]) as f32;
        let court = column(many, along(t, many, 1.35, 5.5));
        court + (column(many, 1.0) - court) * k
    }
    /// When courtier number `j` has its turn.
    fn turn(j: usize, n: usize) -> f64 {
        // (with seven, a bit closer together, so that nobody is half way as it waits)
        share(j, n.saturating_sub(1).max(1), 1.35, if n == 7 { 5.26 } else { 5.5 })
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s: Notes = (0..9).map(|i| (700.0 + i as f64 * 760.0, 70.0, 60.0, 700.0, 0.05, Hiss)).collect();
        s.extend([(1850.0, 196.0, 233.0, 700.0, 0.16, Square), (1850.0, 98.0, 116.0, 700.0, 0.16, Sine)]);
        for (i, a) in PLUGGED.iter().enumerate() {
            let ms = a * 1000.0;
            s.extend([(ms - 450.0, 300.0, 900.0, 200.0, 0.12, Hiss), (ms, 1500.0, 300.0, 70.0, 0.28, Hiss), (ms + 30.0, 120.0, 60.0, 160.0, 0.26, Sine)]);
            s.extend(tune(a + 0.1, &[262.0, 330.0, 392.0, 523.0][..=i].iter().map(|f| f * 2f64.powf(i as f64 / 12.0)).collect::<Vec<_>>(), 0.11, 80.0, Square));
            s.extend([(ms + 270.0, 260.0, 520.0, 160.0, 0.12, Sine), (ms + 750.0, 160.0, 70.0, 120.0, 0.22, Sine)]);
        }
        let ms = CROWNED * 1000.0;
        s.extend([(6950.0, 1200.0, 2000.0, 600.0, 0.07, Sine), (ms, 1760.0, 1700.0, 380.0, 0.2, Sine), (ms, 140.0, 55.0, 300.0, 0.3, Sine), (ms + 60.0, 196.0, 247.0, 900.0, 0.12, Square)]);
        s.extend(tune(8.1, &[392.0, 0.0, 523.0, 523.0, 659.0, 0.0, 784.0], 0.13, 85.0, Square));
        put(b, s);
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, st) = (n.t, seat(w));
        let on = on(t, END);
        if i == st {
            // it goes up a step with each plug
            let (lo, hi) = if !w.chat { (57.0, 45.0) } else if w.n > 1 { (50.0, 22.0) } else { (55.0, 38.0) };
            let up = PLUGGED.iter().map(|a| ease((t - a - 0.25) / 0.5)).sum::<f64>() / 4.0;
            let hop: f64 = PLUGGED.iter().map(|a| hill(t, a + 0.25, a + 0.75)).sum();
            let mut e = placed(on, 40.0, mix(lo, hi, up), 0.5);
            e.y -= on * 8.0 * SQ * hop * 0.8;
            for (a, to) in PLUGGED.iter().zip(SOCKETS) {
                look(&mut e, on, t, (a - 0.5, a + 0.1), to.0.signum() * 7.0, -2.0);
                e.h *= (1.0 + 0.14 * hill(t, a + 0.25, a + 0.75)) * (1.0 - 0.2 * bump(t, a + 0.72, a + 1.0)) * (1.0 - 0.15 * bump(t, a + 0.05, a + 0.27));
            }
            look(&mut e, on, t, (6.95, CROWNED - 0.12), 0.0, -7.0);
            e.y += on * 9.0 * bump(t, CROWNED - 0.03, CROWNED + 0.3);
            e.open *= 1.0 - 0.85 * bump(t, CROWNED - 0.05, CROWNED + 0.35);
            e.blink(t, 1.4);
            e.joyful(t, 9.2, END - 0.35, 6.0);
            return e;
        }
        let j = if i < st { i } else { i - 1 };
        let (side, low, a) = (if i < st { 1.0 } else { -1.0 }, w.low(i), turn(j, w.n));
        let mut e = placed(on, 40.0 + if i < st { -3.0 } else { -4.0 }, 50.0, 0.5);
        e.x += on * 5.0 * side;
        for q in PLUGGED {
            look(&mut e, on, t, (q - 0.35, q + 0.35), if low { (w.cells[st].0 - w.cells[i].0) / 80.0 * 5.0 } else { side * 7.0 }, if low { -8.0 } else { -2.0 });
        }
        let k = keys(t, &[(a, 0.0), (a + 0.3, 1.0), (a + 0.9, 1.0), (a + 1.2, 0.0)]);
        e.size *= 1.0 + 0.09 * k;
        e.y -= on * 6.0 * k;
        e.roll += 0.05 * on * (t * 9.0).sin() * hill(t, a, a + 1.1);
        look(&mut e, on, t, (7.0, CROWNED), if low { 0.0 } else { side * 7.0 }, -6.0);
        e.y -= on * 6.0 * bump(t, CROWNED, CROWNED + 0.4);
        // (nobody blinks where it may have to wait)
        e.blink(t, if i < 4 { 1.1 + i as f64 * 0.17 } else { 1.6 + i as f64 * 0.1 });
        e.blink(t, 6.75 + i as f64 * 0.05);
        e.joyful(t, 8.15 + j as f64 * 0.13, END - 0.35, 8.0);
        e
    }
    /// The throne, with its middle at 55 and its foot at 100 (times `s`).
    fn seat_of(s: f64, lit: bool) -> Rc<Pic> {
        let unlit = lit.then(|| seat_of(s, false));
        pic(&format!("throne {s} {lit}"), r(110.0 * s) as i32, r(100.0 * s) as i32, (0.0, 0.0), |x| {
            // (its soft edges are over the dark one's)
            if let Some(p) = unlit {
                x.stamp(&p, 0.0, 0.0);
            }
            let (cx, by, top) = (55.0 * s, 100.0 * s, 54.0 * s);
            let dim = |c: C, by: C, k: f64| if lit { c } else { blend(c, by, k) };
            for k in 0..2 {
                for i in 0..if k == 1 { 9 } else { 12 } {
                    let a = -PI * (0.02 + 0.96 * i as f64 / if k == 1 { 8.0 } else { 11.0 });
                    let far = if k == 1 { 20.0 } else { 27.0 } * s;
                    plug(x, cx + a.cos() * far * 0.92, top + 15.0 * s + a.sin() * far, a, dim(PLUGS[(i + k * 2) % 5], 0x14182A, 0.5), s * if k == 1 { 0.95 } else { 0.85 });
                }
            }
            x.rect(cx - 19.0 * s, top + 10.0 * s, 38.0 * s, 38.0 * s, 0x12131D);
            for (i, c) in [0x5E6686, 0x8A8470, 0x4A5272, 0x767E9C].into_iter().enumerate() {
                let i = i as f64;
                keyboard(x, (cx - 18.0 * s, top + 4.0 * s + i * 10.0 * s), (36.0 * s, 9.0 * s), dim(c, 0x0E1020, 0.5), i * 7.0);
            }
            for q in [-1.0, 1.0] {
                let ax = if q < 0.0 { cx - 30.0 * s } else { cx + 19.0 * s };
                keyboard(x, (ax, by - 19.0 * s), (11.0 * s, 19.0 * s), dim(0x6E7694, 0x0E1020, 0.4), q + 3.0);
                x.rect(ax - 1.0, by - 22.0 * s, 11.0 * s + 2.0, 4.0 * s, if lit { 0xB9A06A } else { 0x6E6248 });
                x.rect(ax - 1.0, by - 22.0 * s, 11.0 * s + 2.0, 1.0, if lit { 0xF1DDB0 } else { 0x94866A });
            }
        })
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, st) = (n.t, n.c, seat(w));
        let (sx, by) = (w.cells[st].0 + 40.0, if !w.chat { w.cells[st].1 + 84.0 } else { w.h - if w.n > 1 { 20.0 } else { 4.0 } });
        let s = if !w.chat { 1.4 } else if w.n > 1 { 3.2 * (w.w / 400.0).clamp(1.0, 1.25) } else { 2.05 };
        let lit = PLUGGED.iter().map(|a| cl((t - a) / 0.35)).sum::<f64>() / 4.0;
        hall(x, w, c, sx, lit);
        x.with(|x| {
            if !w.chat {
                x.only(w.cells[st].0, w.cells[st].1, 80.0, 80.0);
            }
            the_throne(x, t, c, (sx, by), s, lit);
        });
        carpet(x, w, t, sx);
        // everybody's light, brighter with every plug
        let ts = 0.75 + 0.25 * lit + 0.35 * hill(t, PLUGGED[3], PLUGGED[3] + 0.6) + 0.3 * hill(t, CROWNED, CROWNED + 0.7);
        if w.chat {
            for q in [10.0, w.w - 10.0] {
                torch(x, q, w.h * 0.5, c + q, if w.n > 1 { 2.0 } else { 1.6 } * ts);
            }
        } else if w.n == 1 {
            for q in [5.0, 75.0] {
                torch(x, q, 50.0, c + q, 1.2 * ts);
            }
        } else {
            for (i, (a, b)) in w.cells.iter().enumerate() {
                torch(x, a + if i % 2 == 1 { 74.0 } else { 6.0 }, b + 24.0, c + i as f64, 1.1 * ts);
            }
        }
        cables(x, f, w, t, st, (sx, by), s, mid);
        for (i, at) in mid.iter().enumerate() {
            if i == st {
                crowned(x, f, w, i, t, c, *at);
            } else {
                let j = if i < st { i } else { i - 1 };
                at_home(x, w, i, |x| face(x, at.0, at.1, 32.0));
                at_home(f, w, i, |f| courtier(f, j, i, turn(j, w.n), t, c, *at, w.cells[i].1));
            }
        }
        // paper stars over everyone, then the words
        if t > CROWNED {
            for i in 0..(w.w / 5.0).ceil() as i32 {
                let n = i as f64;
                let u = t - CROWNED - rnd(n + 4.0) * 0.9;
                let (px, y) = (rnd(n) * w.w + 4.0 * (t * 3.0 + n).sin(), -4.0 + u * 34.0 * (0.7 + 0.6 * rnd(n + 8.0)) + if w.two && i % 2 == 1 { 80.0 } else { 0.0 });
                if u >= 0.0 && y <= w.h && !covers(mid, px, y, (17.0, 11.0)) {
                    f.rect(px, y, if (t * 8.0 + n).sin() > 0.0 { 2.0 } else { 1.0 }, 1.0, [GOLD, 0xFF6B7E, 0x4FC3F7, PURE][i as usize % 4]);
                }
            }
        }
        if lit > 0.0 {
            for i in 0..(w.w / 8.0).ceil() as i32 {
                f.dot(rnd(i as f64 + 3.0) * w.w, (rnd(i as f64) * w.h - c * 7.0).rem_euclid(w.h), 0xE9A860);
            }
        }
        let y = if w.chat { 6.0 } else if w.n == 1 { 56.0 } else { 65.0 };
        say(f, w, ("LONG MAY IT RUN", ["LONG MAY", "IT RUN"]), t, 9.0, y, (PALE_GOLD, 0x1A1020));
        // (over the crown; in the chat box there's room under the words)
        if w.chat && w.n > 1 {
            number(n, f, w.w / 2.0, 20.0, 2.0, 9.0);
        } else if w.chat {
            number(n, f, w.w / 2.0, 19.0, 1.0, 9.0);
        } else {
            number(n, f, sx, 2.0, 2.0, 9.0);
        }
    }
    /// The wall, its pillars and what hangs between them, darker the fewer plugs are in.
    fn hall(x: &mut Px, w: &World, c: f64, sx: f64, lit: f64) {
        const DARK: C = 0x070914;
        let k = 0.38 * (1.0 - lit);
        // (it's kept as dark as it is between the plugs)
        let still = (lit * 4.0).fract() == 0.0;
        let apart = if w.chat { w.w / (w.n as f64 + 1.0) } else { 80.0 };
        let wall = pic(&format!("hall {} {} {} {}", w.w, w.h, w.n, if still { k } else { 0.0 }), w.w as i32, w.h as i32, (0.0, 0.0), |x| {
            stones(x, w.w, w.h, 0x2C3048, 2.0);
            let mut a = 0.0;
            while a <= w.w {
                x.rect(a - 5.0, 0.0, 10.0, w.h, 0x3B4160);
                x.rect(a - 5.0, 0.0, 2.0, w.h, 0x565E84);
                x.rect(a + 3.0, 0.0, 2.0, w.h, 0x22263A);
                a += apart;
            }
            if still {
                x.rect_a(0.0, 0.0, w.w, w.h, DARK, k);
            }
        });
        x.stamp(&wall, 0.0, 0.0);
        if !still {
            x.rect_a(0.0, 0.0, w.w, w.h, DARK, k);
        }
        let [cloth, edge, gold] = [0x5B2F4E, 0x8A4A74, GOLD].map(|c| blend(c, DARK, k));
        let mut a = apart / 2.0;
        while a < w.w {
            if (a - sx).abs() > 45.0 || w.chat {
                for row in 0..if w.two { 2 } else { 1 } {
                    let (y, h, bend) = (row as f64 * 80.0, if w.chat { r(w.h * 0.45) } else { 24.0 }, if w.chat { 0.05 } else { 0.15 });
                    let sway = |j: f64| 1.6 * (c * 1.7 + a - j * bend).sin() * j / h;
                    for j in 0..h as i32 {
                        let j = j as f64;
                        let d = sway(j);
                        x.rect(a - 7.0 + d, y + j, 14.0, 1.0, cloth);
                        x.dot(a - 7.0 + d, y + j, edge);
                        let m = j - (h / 2.0 - 4.0);
                        if (0.0..8.0).contains(&m) {
                            x.rect(a - 2.0 + d, y + j, 5.0, 1.0, gold);
                            if m == 3.0 || m == 4.0 {
                                x.rect(a - 4.0 + d, y + j, 9.0, 1.0, gold);
                            }
                        }
                    }
                    for i in 0..14 {
                        let i = i as f64;
                        x.rect(a - 7.0 + i + sway(h), y + h, 1.0, 4.0 - (i - 6.5).abs() * 0.6, cloth);
                    }
                }
            }
            a += apart;
        }
    }
    /// It wakes row by row, from its foot.
    fn the_throne(x: &mut Px, t: f64, c: f64, (sx, by): (f64, f64), s: f64, lit: f64) {
        let (top, all) = (by - 46.0 * s, cl((t - PLUGGED[3]) / 0.5));
        halo(x, (sx, top + 14.0 * s), 44.0 * s, 0xF2B04A, 0.6, 0.15 + 0.25 * lit + 0.6 * all * (0.85 + 0.15 * (c * 5.0).sin()));
        let big = 1.0 + 0.035 * hill(t, PLUGGED[3], PLUGGED[3] + 0.5) + 0.03 * hill(t, CROWNED, CROWNED + 0.45);
        let (bw, bh) = (r(110.0 * s), r(100.0 * s));
        for (on, k) in [(false, if all < 1.0 { 1.0 } else { 0.0 }), (true, all)] {
            faint(x, k, |x| {
                x.shift(r(sx - 55.0 * s * big), r(by - bh * big));
                if big > 1.0 {
                    x.scale(r(bw * big) / bw, r(bh * big) / bh);
                }
                x.stamp(&seat_of(s, on), 0.0, 0.0);
            });
        }
        for i in 0..4 {
            let k = cl((t - PLUGGED[3 - i]) / 0.4);
            if k <= 0.0 {
                continue;
            }
            for j in (1..).step_by(4).take_while(|j| *j as f64 + 2.0 <= 9.0 * s) {
                for q in (1..).step_by(4).take_while(|q| *q as f64 + 2.0 <= 36.0 * s) {
                    if rnd((q * 5 + j + i as i32) as f64) > 0.5 && q as f64 / (36.0 * s) < k {
                        x.rect(sx - 18.0 * s + q as f64, top + 4.0 * s + i as f64 * 10.0 * s + j as f64, 3.0, 3.0, KEYS[(q as f64 / 4.0 + j as f64 / 4.0 - c * 3.0).floor().rem_euclid(5.0) as usize]);
                    }
                }
            }
        }
        if all > 0.0 {
            for i in 0..9 {
                x.rect(sx - 15.0 * s + i as f64 * 4.0 * s, top + s + (i % 2) as f64, 2.0, 2.0, if (c * 6.0 + i as f64 * 2.0).sin() > 0.0 { LAMPS[i % 3] } else { 0x24303A });
            }
        }
    }
    /// The steps to the throne; with two rows its carpet comes down through the lower one.
    fn carpet(x: &mut Px, w: &World, t: f64, sx: f64) {
        const STEPS: [C; 5] = [0x4A5070, 0x424866, 0x3A3F5A, 0x33374F, 0x2C3048];
        if w.two {
            let floor = pic(&format!("hall floor {}", w.w), w.w as i32, 82, (0.0, 0.0), |x| {
                for (j, c) in STEPS.into_iter().enumerate() {
                    x.rect(0.0, j as f64 * 7.0, w.w, 8.0, c);
                    x.rect(0.0, j as f64 * 7.0, w.w, 1.0, 0x7A82A8);
                }
                x.rect(0.0, 34.0, w.w, 48.0, 0x262A40);
            });
            x.stamp(&floor, 0.0, 78.0);
            let u = 82.0 * ease((t - 0.7) / 1.1);
            for j in 0..u.ceil() as i32 {
                let (y, half) = (78.0 + j as f64, 16.0 + j as f64 * 0.22);
                x.rect(sx - half, y, 2.0 * half, 1.0, if j % 7 == 0 { 0xC9566B } else { VELVET });
                x.rect(sx - half, y, 2.0, 1.0, GOLD);
                x.rect(sx + half - 2.0, y, 2.0, 1.0, GOLD);
            }
            if u > 0.0 && u < 82.0 {
                x.oval(sx, 78.0 + u, 17.0 + u * 0.22, 4.0, 0x5E2036);
                x.oval(sx, 77.0 + u, 16.0 + u * 0.22, 3.0, 0xC9566B);
            }
        }
        if w.chat && w.n > 1 {
            for j in 0..3 {
                let y = w.h - 22.0 + j as f64 * 8.0;
                x.rect(0.0, y, w.w, 8.0, STEPS[j]);
                x.rect(0.0, y, w.w, 1.0, 0x7A82A8);
                x.rect(sx - 32.0, y, 64.0, 8.0, if j % 2 == 1 { 0x7E2F44 } else { VELVET });
            }
        }
    }
    /// Four of them, each thrown by whoever has it. One on its own throws them all.
    #[allow(clippy::too_many_arguments)]
    fn cables(x: &mut Px, f: &mut Px, w: &World, t: f64, st: usize, (sx, by): (f64, f64), s: f64, mid: &[(f64, f64)]) {
        let court: Vec<usize> = (0..w.n).filter(|i| *i != st).collect();
        for (q, ((a, b), when)) in SOCKETS.into_iter().zip(PLUGGED).enumerate() {
            let (px, y, side, u) = (sx + a * s * 0.98, by + b * s, a.signum(), cl((t - when + 0.5) / 0.5));
            if u <= 0.0 {
                continue;
            }
            let (hx, hy) = if court.is_empty() { (mid[st].0 + side * 24.0, mid[st].1 + 13.0) } else { let m = mid[court[q % court.len()]]; (m.0, m.1 - 6.0) };
            let end = (mix(hx, px, u), mix(hy, y, u) - (20.0 + (px - hx).abs() * 0.12) * (PI * u).sin());
            // (its other end is let go, and slides to the foot of the throne)
            let k = ease((t - when) / 0.6);
            let from = (mix(hx, sx + side * 38.0 * s * 0.98, k), mix(hy + 12.0, by - 1.0, k));
            let low = ((from.0 + end.0) / 2.0, from.1.max(end.1) + 6.0);
            let to = if u < 1.0 && court.is_empty() { &mut *f } else { &mut *x };
            let mut was = from;
            for i in 1..=12 {
                let v = i as f64 / 12.0;
                let on = |a: f64, b: f64, c: f64| (1.0 - v) * (1.0 - v) * a + 2.0 * v * (1.0 - v) * b + v * v * c;
                let now = (on(from.0, low.0, end.0), on(from.1, low.1, end.1));
                stroke(to, was.0, was.1, now.0, now.1, CABLES[q], 1.4);
                was = now;
            }
            plug(to, end.0, end.1, if side > 0.0 { PI } else { 0.0 } - (1.0 - u) * 9.0 * side, PLUG, if w.chat { 1.2 } else { 0.9 });
            if t > when && t < when + 0.5 {
                x.spark(px, y, r(6.0 * (1.0 - (t - when) / 0.5)), PURE);
            }
            f.burst(t, when, (px, y), 22, 40.0, &[PURE, CABLES[q], PALE_GOLD], 0.55, 40.0, q as f64 * 13.0);
        }
    }
    /// The one on the seat: in a traveller's furs till the crown comes down, and then in red.
    fn crowned(x: &mut Px, f: &mut Px, w: &World, i: usize, t: f64, c: f64, (cx, cy): (f64, f64)) {
        let red = cl((t - CROWNED - 0.05) / 0.55);
        let furs = pic("traveller's furs", 76, 96, (38.0, 32.0), |x| {
            fur_hood(x, 0.0, 0.0, 0x8A7460);
            face(x, 0.0, 0.0, 32.0);
        });
        at_home(x, w, i, |x| {
            faint(x, 1.0 - cl((t - CROWNED - 0.1) / 0.4), |x| x.stamp(&furs, cx, cy));
            face(x, cx, cy, 32.0);
        });
        at_home(f, w, i, |f| {
            if red < 1.0 {
                f.stamp(&cloak(0x3A4468, 0x8A7460), cx, cy + 13.0);
            }
            f.grow(&cloak(0x7E2F44, PLUG), cx, cy + 13.0, red, (0.0, 0.0), 38.0, 0xFFE0A0);
            if t <= 6.7 {
                return;
            }
            // the crown comes down on a chain
            let top = if w.chat { 0.0 } else { w.cells[i].1 };
            let down = t < CROWNED;
            let fall = (t - 7.4) / (CROWNED - 7.4);
            let y = if !down { cy - 9.0 } else { mix(top - 8.0, cy - 14.0, step(t, 6.8, 7.4)) + if t > 7.4 { -2.5 * (fall * PI * 0.6).sin() + 7.4 * fall.powi(4) } else { 0.0 } };
            let sway = if down { 2.5 * (t * 5.0).sin() * (1.0 - step(t, 6.9, 7.45)) } else { 0.0 };
            let u = t - CROWNED;
            let shake = if down { 0.0 } else { 1.5 * (u * 22.0).sin() * (-6.0 * u).exp() };
            if u < 0.35 {
                stroke(f, cx + sway * 0.4, top - 1.0, cx + sway, (top - 1.0).max(if down { y } else { cy - 9.0 - u * 300.0 } - 17.0), 0x5B6486, 2.0);
            }
            crown(f, cx + sway, y - shake.abs());
            if !down {
                f.spark(cx - 10.0, cy - 27.0, 1.0 + r(1.0 + (c * 7.0).sin()), PURE);
                f.spark(cx + 13.0, cy - 18.0, 1.0 + r((c * 5.0).sin()), PURE);
            }
        });
        f.burst(t, CROWNED, (cx, cy - 12.0), 38, 48.0, &[GOLD, PURE, PALE_GOLD], 0.9, 30.0, 5.0);
    }
    fn crown(f: &mut Px, cx: f64, y: f64) {
        let shine = light(GOLD, 0.6);
        for i in -15..=15i32 {
            let (n, h) = (i as f64, (12.0 - ((i + 15) % 10 - 5).abs() as f64 * 2.1).max(0.0));
            f.rect(cx + n, y - 5.0 - h, 1.0, 6.0 + h, if i < -6 { light(GOLD, 0.25) } else if i > 7 { dark(GOLD, 0.2) } else { GOLD });
            f.dot(cx + n, y - 5.0 - h, shine);
        }
        f.rect(cx - 16.0, y - 1.0, 32.0, 3.0, dark(GOLD, 0.4));
        f.rect(cx - 16.0, y - 1.0, 32.0, 1.0, shine);
        for q in [-10.0, 0.0, 10.0] {
            f.rect(cx + q - 1.0, y - 20.0, 2.0, 3.0, 0xDDE4F2);
            f.rect(cx + q - 1.0, y - 4.0, 3.0, 2.0, if q != 0.0 { 0x4FC3F7 } else { 0xFF6B7E });
        }
    }
    /// Courtier number `j` (its Companion is `i`): the herald, the plugger-in, the banner, the cushion, the fan, the torch and,
    /// with eight, the drum. What it has comes up from below at `a`, and is busiest then and at the crowning.
    #[allow(clippy::too_many_arguments)]
    fn courtier(f: &mut Px, j: usize, i: usize, a: f64, t: f64, c: f64, (cx, cy): (f64, f64), top: f64) {
        let co = CLOTHS[[0, 3, 5, 7, 1, 2, 6][j % 7]];
        f.stamp(&cloak(co, FURS[if j == 0 { 0 } else { (j + 1) % 4 }]), cx, cy + 13.0);
        if j == 0 {
            f.stamp(&herald_cap(), cx, cy);
        } else {
            f.stamp(&cap(co), cx, cy);
        }
        if t < a {
            return;
        }
        let act = hill(t, a + 0.3, a + 1.6).max(keys(t, &[(CROWNED - 0.1, 0.0), (CROWNED + 0.2, 1.0), (9.2, 1.0), (9.8, 0.45)])).max(0.18 * cl((t - a - 1.0) / 0.5));
        let beat = (c * 7.0 + i as f64).sin();
        f.with(|f| {
            f.shift(0.0, r((1.0 - over(cl((t - a) / 0.5))) * 44.0));
            match j {
                0 => {
                    let blows = t > a + 0.5 && t < a + 1.3 || t > CROWNED && t < 9.1;
                    f.shift(0.0, r(-1.5 * act * beat.abs()));
                    horn(f, cx - 1.0, cy + 14.0, blows.then_some(c));
                    f.rect(cx - 15.0, cy + 17.0, 9.0, 9.0, VELVET);
                    f.rect(cx - 12.0, cy + 19.0, 3.0, 4.0, GOLD);
                }
                1 => {
                    let (hx, hy) = (cx + 27.0 + 3.0 * act * beat, cy - 3.0 - 2.0 * act * beat.abs());
                    arm(f, cx + 17.0, cy + 20.0, hx, hy, co);
                    stroke(f, hx, hy + 1.0, cx + 31.0, cy + 34.0, 0x2B3046, 2.0);
                    plug(f, hx, hy - 7.0, -PI / 2.0, PLUG, 1.15);
                    if t > a + 0.5 && t < a + 1.2 || t > CROWNED || PLUGGED.iter().any(|q| t > *q && t < q + 0.45) {
                        let seed = (c * 13.0).floor();
                        zap(f, (hx, hy - 20.0), (hx - 15.0, cy - 32.0), seed, 0x8FE8FF);
                        zap(f, (hx, hy - 20.0), (hx + 10.0, cy - 32.0), seed + 5.0, 0x8FE8FF);
                    }
                }
                2 => {
                    f.rect(cx + 26.0, top + 3.0, 2.0, 80.0, POLE);
                    f.disc(cx + 27.0, top + 4.0, 2.5, GOLD);
                    let out = step(t, a + 0.35, a + 0.9);
                    // (it flaps faster when there's something to wave for)
                    let flap = |k: f64| c * 4.0 + 3.0 * act * t - k;
                    for k in 1..=(21.0 * out).floor() as i32 {
                        let k = k as f64;
                        let (h, wave) = (if k > 17.0 { 23.0 - (k - 17.0) * 1.2 } else { 23.0 }, flap(k * 0.32).sin());
                        let (px, y) = (cx + 26.0 - k, top + 6.0 + 1.7 * wave * (k / 8.0).min(1.0));
                        f.rect(px, y, 1.0, h, VELVET);
                        f.dot(px, y, GOLD);
                        if wave > 0.6 {
                            f.rect(px, y + 1.0, 1.0, h - 1.0, 0xA8475E);
                        }
                        if k > 20.0 * out {
                            f.rect(px, y, 1.0, h, GOLD);
                        }
                    }
                    if out > 0.9 {
                        plug(f, cx + 16.0, top + 17.0 + 1.7 * flap(3.2).sin(), -PI / 2.0, GOLD, 0.8);
                    }
                    arm(f, cx + 17.0, cy + 20.0, cx + 27.0, cy + 13.0 + act * beat, co);
                }
                3 => {
                    // the big golden key, on its cushion
                    let (px, y, up) = (cx - 1.0, cy + 22.0 - 1.5 * act * beat, 6.0 * act * (c * 4.5).sin().abs());
                    f.plate(px, y, &[(-17.0, 0.0), (-14.0, -3.0), (14.0, -3.0), (17.0, 0.0), (15.0, 6.0), (-15.0, 6.0)], &tones(0xC9566B));
                    for q in [-17.0, 17.0] {
                        f.disc(px + q, y + 1.0, 2.0, GOLD);
                    }
                    f.oval(px, y - 5.0 - up, 8.0, 5.0, 0x5E3E16);
                    f.oval(px, y - 5.0 - up, 7.0, 4.0, 0xFFD97A);
                    f.rect(px, y - 9.0 - up, 1.0, 4.0, 0x5E3E16);
                    f.rect(px - 3.0, y - 8.0 - up, 2.0, 2.0, PURE);
                    for q in 0..10 {
                        let q = q as f64;
                        f.rect(px + 7.0 + q, y - 5.0 - up * (1.0 - q / 10.0) - 3.0 * (q * 0.6).sin(), 1.0, 2.0, 0xE9C878);
                    }
                    if act > 0.5 {
                        f.spark(px + 4.0, y - 8.0 - up, r(1.0 + beat), PURE);
                    }
                }
                4 => {
                    let (open, sway, ax, ay) = (step(t, a + 0.3, a + 0.8), 0.35 * act * beat, cx + 27.0, cy - 8.0);
                    stroke(f, cx + 22.0, cy + 24.0, ax, ay, POLE, 2.0);
                    for q in -4..=4i32 {
                        let (s, z) = (-1.2 + sway + q as f64 * 0.27 * open).sin_cos();
                        for k in 4..22 {
                            let far = k as f64;
                            f.disc(ax + z * far, ay + s * far, if k > 18 { 1.6 } else { 1.2 }, if k > 17 { PURE } else if q % 2 != 0 { 0x7FE0C8 } else { 0x36B59A });
                        }
                    }
                    arm(f, cx + 17.0, cy + 22.0, cx + 24.0, cy + 10.0, co);
                }
                5 => {
                    let (on, up) = (step(t, a + 0.4, a + 0.75), 2.0 * act * beat.abs());
                    halo(f, (cx + 27.0, cy - 12.0 - up), 15.0, TORCH, 0.6, on);
                    f.rect(cx + 26.0, cy - 8.0 - up, 3.0, 40.0, POST);
                    if on > 0.0 {
                        flame(f, cx + 27.0, cy - 10.0 - up, c, 1.8 * on + 0.6 * hill(t, a + 0.4, a + 1.0));
                    }
                    arm(f, cx + 17.0, cy + 22.0, cx + 27.0, cy + 13.0 - up, co);
                }
                _ => {
                    // two sticks in turn on a kettledrum
                    let y = cy + 21.0;
                    f.plate(cx, y, &[(-15.0, 0.0), (15.0, 0.0), (11.0, 13.0), (-11.0, 13.0)], &tones(0xC98A3A));
                    f.oval(cx, y, 16.0, 3.0, 0x5E3E16);
                    f.oval(cx, y, 15.0, 2.0, PLUG);
                    for (side, up) in [(-1.0, beat.max(0.0)), (1.0, (-beat).max(0.0))] {
                        let (hx, hy, tip) = (cx + side * 24.0, y - 3.0 - 7.0 * act * up, y - 2.0 - 13.0 * act * up);
                        stroke(f, hx, hy, cx + side * 9.0, tip, POLE, 2.0);
                        f.disc(cx + side * 9.0, tip, 2.0, PURE);
                        arm(f, cx + side * 19.0, y + 6.0, hx, hy, co);
                        if act > 0.5 && up < 0.15 {
                            f.line(cx + side * 13.0, y - 5.0, cx + side * 17.0, y - 9.0, PALE_GOLD);
                        }
                    }
                }
            }
        });
        if j == 5 {
            f.burst(t, a + 0.4, (cx + 27.0, cy - 12.0), 14, 26.0, &[GOLD, FIRE], 0.5, 20.0, 3.0);
        }
    }
    fn herald_cap() -> Rc<Pic> {
        pic("herald's cap", 60, 44, (30.0, 34.0), |x| {
            x.plate(0.0, 0.0, &[(-17.0, -8.0), (-16.0, -17.0), (-6.0, -24.0), (8.0, -23.0), (20.0, -15.0), (24.0, -7.0), (15.0, -8.0)], &tones(0x6E4A7E));
            x.rect(-18.0, -10.0, 36.0, 4.0, 0x4A2E5A);
            x.rect(-18.0, -10.0, 36.0, 1.0, 0xA886BC);
            x.disc(-10.0, -9.0, 2.0, GOLD);
        })
    }
}
pub use throne::{SCENE as THRONE, TALE as THRONE_TALE};

// ------------------------------------------------------------------------------- baby dragon ---

mod dragon {
    use super::*;
    const END: f64 = 11.1;
    const CRACKS: [f64; 3] = [1.35, 2.3, 3.25];
    const HATCH: f64 = 4.15;
    /// all of them at once, and for how long; and how long a little sneeze is
    const BIG: f64 = 8.85;
    const BIG_LONG: f64 = 0.95;
    const LITTLE_LONG: f64 = 0.55;
    /// each dragon's own colour, its light side and its wings
    const SCALES: [[C; 3]; 8] = [[0x36B59A, 0x8FF0D0, 0xE9685F], [0x7A62C8, 0xC6B2FF, GOLD], [0xD98A3A, 0xFFD08A, 0x4FB0C8], [0x4A86D8, 0xA8D0FF, 0xFF9E8C], [0xC9566B, 0xFFA8B0, 0x6FE6FF], [0x6E9A3A, 0xC2E67A, 0xC79BFF], [0xB8B2C8, PURE, 0xE9685F], [0x2F6A7E, 0x7FD8E8, GOLD]];
    const CLOAKS: [C; 8] = [0x3E5A6E, 0x5B4A7E, 0x7A4A2E, 0x3E5A8A, 0x7E3A4E, 0x4E6A3A, 0x55586E, 0x2E5A66];
    const SOUNDS: [&str; 8] = ["HOT", "BRR", "POP", "ZAP", "AAH", "PUFF", "BLOOM", "DING"];
    const CAP: [(f64, f64); 8] = [(-5.0, 1.0), (-4.0, -3.0), (0.0, -5.0), (4.0, -3.0), (6.0, 1.0), (3.0, 0.0), (1.0, 2.0), (-2.0, 0.0)];
    const DRAGON: [&str; 17] = ["............h.h.....", "...........oooo.....", "..........oggggoo...", ".o.......oggyegggo..", ".oo......oggyegggno.", ".owo.....oglgggrrro.", ".owwo.....oggbbooo..", ".owwwo...oggbo......", ".owwwwo.ogggbo......", "..owwwwogggbbo......", "...owwwggggbbo......", "....ooggggbbbo......", "o....oggggbbo.......", "oo..oggggbbgo.......", "ogooggggoobgo.......", ".ogggggo..oggo......", "..ooooo...oooo......"];
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits before each crack and the hatching, and at last with the first of them about to sneeze)
    pub const SCENE: Scene = Scene {
        name: "Baby Dragon", cells, few: 1, many: 8, best: 4, len: 11.7, win: 10.0,
        gates: |_| vec![(25, 2.2), (50, 3.15), (75, 4.05)], rest: 6.2, bar: (0.2, 7.0),
        label: "EGGS", lab: 0x8FF0D0, col: |_, _| 0x36B59A, num: WHITE,
        script: |t, _| quarters(t as f64, &[CRACKS[1], CRACKS[2], HATCH, 6.4]) as f32, view, draw: |p, a| show(p, a, &TALE), sound,
    };
    /// How much later than the first one Companion `i`'s egg is.
    fn late(i: usize, n: usize) -> f64 {
        share(i, n, 0.0, 0.95)
    }
    fn hatch(i: usize, n: usize) -> f64 {
        HATCH + late(i, n)
    }
    /// The dragon hops up to its Companion's shoulder.
    fn hop(i: usize, n: usize) -> f64 {
        hatch(i, n) + 0.6
    }
    fn sneeze(i: usize, n: usize) -> f64 {
        if n < 2 { 6.6 } else { 6.25 + i as f64 * (1.5 / (n - 1) as f64) }
    }
    /// Along the eggs as they hatch, back, and along again with the sneezes.
    fn view(t: f32, many: usize) -> f32 {
        let last = many as f32 - 1.0;
        let back = keys(t as f64, &[(5.3, 1.0), (6.1, 0.0)]) as f32;
        column(many, if t < 6.1 { along(t, many, 4.15, 5.1) * back } else { along(t, many, 6.25, 7.75).min(last) })
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: Notes = (0..8).map(|i| (600.0 + i as f64 * 800.0, 300.0, 240.0, 760.0, 0.03, Hiss)).collect();
        // (more of them, each a little softer)
        let soft = (4.0 / many as f64).clamp(0.6, 1.25);
        for i in 0..many {
            let n = i as f64;
            for (j, a) in CRACKS.into_iter().chain([HATCH]).enumerate() {
                let ms = (a + late(i, many)) * 1000.0;
                s.extend([(ms - 320.0, 170.0 + n * 25.0, 140.0, 50.0, 0.12 * soft, Sine), (ms - 160.0, 180.0 + n * 25.0, 140.0, 50.0, 0.12 * soft, Sine), (ms, 2400.0 - n * 200.0, 700.0, 50.0, if j > 2 { 0.24 } else { 0.15 } * soft, Hiss)]);
            }
            let ms = hatch(i, many) * 1000.0;
            s.extend([(ms + 180.0, 900.0 + n * 90.0, 1500.0 + n * 90.0, 110.0, 0.12 * soft, Sine), (ms + 600.0, 400.0, 900.0, 300.0, 0.08 * soft, Sine), (ms + 1080.0, 220.0, 150.0, 90.0, 0.12 * soft, Sine)]);
            let ms = sneeze(i, many) * 1000.0;
            s.push((ms - 300.0, 600.0 + n * 80.0, 1100.0 + n * 80.0, 230.0, 0.1 * soft, Sine));
            s.extend(match i {
                0 => vec![(ms, 900.0, 250.0, 450.0, 0.26, Hiss)],
                1 => vec![(ms, 2600.0, 3400.0, 400.0, 0.1, Sine)],
                2 => vec![(ms, 400.0, 1300.0, 120.0, 0.18, Sine), (ms + 160.0, 500.0, 1500.0, 110.0, 0.16, Sine), (ms + 320.0, 600.0, 1700.0, 110.0, 0.14, Sine)],
                3 => vec![(ms, 1800.0, 200.0, 260.0, 0.12, Square)],
                4 => vec![(ms, 700.0, 1050.0, 240.0, 0.13, Sine), (ms + 180.0, 880.0, 1320.0, 240.0, 0.11, Sine)],
                5 => vec![(ms, 260.0, 120.0, 380.0, 0.2, Hiss)],
                6 => vec![(ms, 500.0, 900.0, 160.0, 0.13, Sine), (ms + 140.0, 750.0, 1200.0, 200.0, 0.11, Sine)],
                _ => vec![(ms, 2093.0, 2093.0, 300.0, 0.11, Sine), (ms + 120.0, 2637.0, 2637.0, 300.0, 0.09, Sine)],
            });
        }
        let ms = BIG * 1000.0;
        s.extend([(ms - 520.0, 500.0, 800.0, 180.0, 0.12, Sine), (ms - 300.0, 700.0, 1400.0, 260.0, 0.15, Sine), (ms, 1400.0, 300.0, 120.0, 0.34, Hiss), (ms, 500.0, 160.0, 900.0, 0.34, Hiss), (ms, 110.0, 60.0, 850.0, 0.24, Sine), (ms + 80.0, 2600.0, 3400.0, 700.0, 0.07, Sine)]);
        put(b, s);
    }
    /// Where the Companion's eyes go in its own window.
    fn home(w: &World) -> (f64, f64) {
        if w.chat { (40.0, 46.0) } else { (24.0, 44.0) }
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, many, k) = (n.t, w.n, i % 8);
        let (on, h, own) = (on(t, END), hatch(i, many), sneeze(i, many));
        let mut e = placed(on, home(w).0, home(w).1, 0.52);
        for q in CRACKS {
            let a = q + late(i, many);
            look(&mut e, on, t, (a - 0.6, a - 0.05), 5.0, 3.0);
            let j = keys(t, &[(a - 0.02, 0.0), (a + 0.1, 1.0), (a + 0.3, 1.0), (a + 0.55, 0.0)]);
            e.x -= on * 5.0 * j;
            e.y -= on * 5.0 * j;
            e.size *= 1.0 + 0.07 * j;
        }
        look(&mut e, on, t, (h - 0.4, h - 0.05), 5.0, 3.0);
        let wow = keys(t, &[(h, 0.0), (h + 0.16, 1.0), (h + 0.5, 1.0), (h + 0.8, 0.0)]);
        e.x -= on * 6.0 * wow;
        e.y -= on * 8.0 * wow;
        e.size *= 1.0 + 0.12 * wow;
        look(&mut e, on, t, (h + 1.0, own - 0.1), 4.0, 2.0);
        e.y += on * 5.0 * bump(t, h + 1.05, h + 1.4);
        for (a, long, z) in [(own, LITTLE_LONG, 0.7), (BIG, BIG_LONG, 1.0)] {
            e.open *= 1.0 - 0.35 * keys(t, &[(a - 0.4, 0.0), (a - 0.15, 1.0), (a, 1.0), (a + 0.05, 0.0)]);
            let back = keys(t, &[(a, 0.0), (a + 0.14, 1.0), (a + long, 1.0), (a + long + 0.3, 0.0)]);
            e.x -= on * 7.0 * back * z;
            if (k == 0 || k == 3) && t > a && t < a + long + 0.05 {
                e.strain = 1.0;
            } else if k % 2 == 1 {
                e.joy = e.joy.max(on * back);
            } else {
                e.size *= 1.0 + 0.1 * back;
            }
        }
        for j in (0..many).filter(|j| *j != i && w.low(*j) == w.low(i)) {
            let a = sneeze(j, many);
            if (a - own).abs() > 0.5 {
                look(&mut e, on, t, (a, a + 0.2), if j > i { 5.0 } else { -5.0 }, -3.0);
            }
        }
        e.blink(t, 1.0 + i as f64 * 0.07);
        e.blink(t, 8.1 + i as f64 * 0.03);
        e.joyful(t, 10.05 + i as f64 * 0.07, END - 0.35, 6.0);
        e
    }
    /// How far the egg leans: more with every crack.
    fn lean(t: f64, c: f64, i: usize, n: usize) -> f64 {
        let l = late(i, n);
        let q: f64 = CRACKS.into_iter().chain([HATCH]).enumerate().map(|(j, a)| {
            let a = a + l;
            ((t - a) * 32.0).sin() * (0.13 + 0.055 * j as f64) * hill(t, a - 0.5, a + 0.45)
        }).sum::<f64>() + 0.05 * (c * 7.0 + i as f64).sin() * hill(t, 0.8, 4.1 + l);
        if q < 0.0 { q * 0.45 } else { q }
    }
    fn egg(k: usize) -> Rc<Pic> {
        pic(&format!("dragon's egg {k}"), 30, 40, (15.0, 20.0), |x| {
            let [g, l, _] = SCALES[k];
            for j in -17..=13i32 {
                let jj = (j * j) as f64;
                let w = 11.5 * (1.0 - jj / if j < 0 { 289.0 } else { 180.0 }).max(0.0).sqrt();
                for i in -(r(w) as i32)..w.ceil() as i32 {
                    let (scale, v) = ((i + j.div_euclid(4).rem_euclid(2) * 3 + 60) % 6, (i as f64 + w) / (2.0 * w + 0.1));
                    let c = if v < 0.3 { l } else if v < 0.7 { g } else { blend(g, 0x0A0A1A, 0.38) };
                    let edge = (j + 40) % 4 == 0 && scale > 1 || scale == 0 && (j + 40) % 4 < 2;
                    x.dot(i as f64, j as f64, if edge { blend(c, 0x0E1E2E, 0.42) } else { c });
                }
            }
        })
    }
    /// What's left of the shell on the cushion.
    fn half_shell(k: usize) -> Rc<Pic> {
        pic(&format!("half a shell {k}"), 34, 24, (17.0, 12.0), |x| {
            let [g, l, _] = SCALES[k];
            for j in 0..9 {
                let j = j as f64;
                let w = 9.5 * (1.0 - j * j / 90.0).sqrt();
                for q in -(r(w) as i32)..w.ceil() as i32 {
                    let n = q as f64;
                    if j >= 2.4 * (((q + 40) % 6) as f64 / 2.0 - 1.5).abs() {
                        x.dot(n, j - 9.0, if n < -w * 0.4 { l } else if n < w * 0.4 { g } else { dark(g, 0.35) });
                    }
                }
            }
        })
    }
    /// The windows in the wall, with the night in them.
    fn panes(w: &World) -> Vec<[f64; 4]> {
        if !w.chat {
            w.cells.iter().map(|(a, b)| [a + 48.0, b + 4.0, 26.0, 25.0]).collect()
        } else if w.n > 4 {
            // (a long row is in a tall room)
            [0.2, 0.5, 0.8].map(|k| [r(w.w * k) - 45.0, r(w.h * 0.16), 90.0, r(w.h * 0.24)]).to_vec()
        } else if w.n > 1 {
            vec![[w.w / 2.0 - 35.0, 12.0, 70.0, 64.0]]
        } else {
            vec![[w.w / 2.0 - 52.0, 12.0, 44.0, 42.0]]
        }
    }
    fn shelf(x: &mut Px, px: f64, y: f64) {
        for (a, h, c) in [(2.0, 9.0, 0x7E2F44), (6.0, 11.0, 0x3E6A8A), (10.0, 8.0, 0xB5762A), (14.0, 10.0, 0x4A7A5A), (18.0, 7.0, 0x5B4FA8), (24.0, 9.0, 0x7E2F44)] {
            x.rect(px + a, y - h, 4.0, h, c);
            x.rect(px + a, y - h, 1.0, h, light(c, 0.35));
        }
        x.rect(px, y, 32.0, 2.0, 0x7A5A3C);
        x.rect(px, y + 2.0, 32.0, 1.0, 0x2A1C12);
    }
    fn desk(x: &mut Px, px: f64, y: f64, wide: f64) {
        let p = pic(&format!("dragon's desk {y} {wide}"), wide as i32, 14, (0.0, 0.0), |x| {
            x.rect(0.0, 0.0, wide, 14.0, 0x6B4630);
            x.rect(0.0, 0.0, wide, 2.0, POLE);
            for i in 0..(wide / 6.0).ceil() as i32 {
                x.rect(rnd(i as f64 + y) * wide, 4.0 + rnd(i as f64 + 9.0) * 9.0, 9.0, 1.0, 0x573721);
            }
        });
        x.stamp(&p, px, y);
    }
    fn room(x: &mut Px, w: &World, c: f64) {
        let panes = panes(w);
        let wall = pic(&format!("dragon's room {} {} {}", w.w, w.h, w.n), w.w as i32, w.h as i32, (0.0, 0.0), |x| {
            stones(x, w.w, w.h, 0x3C3E56, 5.0);
            for [px, y, wide, h] in &panes {
                x.rect(px - 2.0, y - 2.0, wide + 4.0, h + 4.0, 0x171B2C);
                for j in 0..*h as i32 {
                    x.rect(*px, y + j as f64, *wide, 1.0, blend(0x141C40, 0x4A5490, j as f64 / h));
                }
                x.disc(px + wide * 0.72, y + h * 0.28, h * 0.17, 0xF4F8FF);
                x.disc(px + wide * 0.65, y + h * 0.24, h * 0.14, 0x1E2850);
            }
            if !w.chat {
                for (a, b) in w.cells.iter().step_by(2) {
                    shelf(x, a + 1.0, b + 17.0);
                }
            } else if w.n > 4 {
                for (k, y) in [(0.02, 0.62), (0.3, 0.55), (0.6, 0.6), (0.92, 0.52)] {
                    shelf(x, r(w.w * k), r(w.h * y));
                }
            } else if w.n > 1 {
                shelf(x, 10.0, 62.0);
                shelf(x, w.w - 42.0, 40.0);
            } else {
                shelf(x, 8.0, 78.0);
            }
        });
        x.stamp(&wall, 0.0, 0.0);
        for (m, [px, y, wide, h]) in panes.iter().enumerate() {
            for i in 0..(wide * h / 40.0).ceil() as i32 {
                let n = i as f64;
                x.dot(px + (rnd(n + m as f64) * wide + 2.0 * (c + n).sin()).rem_euclid(*wide) * 0.98, y + (rnd(n + 50.0) * h + c * 6.0 * (0.6 + rnd(n + 3.0))) % h, PURE);
            }
            x.rect(px + wide / 2.0 - 0.5, *y, 1.0, *h, 0x171B2C);
            x.rect(*px, y + h / 2.0, *wide, 1.0, 0x171B2C);
            x.rect(px - 4.0, y + h, wide + 8.0, 3.0, 0x6E7694);
            x.rect(px - 4.0, y + h - 1.0, wide + 8.0, 2.0, 0xDDE8F8);
        }
        if !w.chat {
            for (i, (a, b)) in w.cells.iter().enumerate().filter(|c| c.0 % 2 == 1) {
                let d = 1.6 * (c * 1.6 + i as f64).sin();
                x.line(a + 8.0, *b, a + 8.0 + d * 0.7, b + 9.0, IRON);
                halo(x, (a + 8.0 + d, b + 12.0), 14.0, GOLD, 0.4, 0.85 + 0.15 * (c * 9.0 + i as f64).sin());
                x.disc(a + 8.0 + d, b + 12.0, 4.0, 0x5E3E16);
                x.disc(a + 8.0 + d, b + 12.0, 3.0, 0xFFD97A);
            }
        }
    }
    /// One sneeze of kind `k`, `d` after it began: from here, this wide and high, for so long; `z`: how much of a sneeze it is.
    #[allow(clippy::too_many_arguments)]
    fn blow(f: &mut Px, k: usize, (px, y): (f64, f64), (wide, high): (f64, f64), d: f64, long: f64, c: f64, seed: f64, z: f64) {
        if d < 0.0 || d > long + 0.7 {
            return;
        }
        let tall = high > 60.0;
        if k == 0 {
            let a = step(d, 0.0, 0.16) * (1.0 - step(d, long - 0.12, long + 0.08)) * z;
            if a > 0.03 {
                blaze(f, (px, y), (px + wide * a, y - high * a), (1.6, if tall { (high * 0.17).min(17.0) } else { (high * 0.33).max(9.0) } * a), c);
            }
            if d > long {
                f.steam(d, long, (px + 1.0, y - 1.0), (6.0, -12.0), 0.8, 6, [0xC9CEDA, 0x8A8F9E], 3.0);
            }
            return;
        }
        if k == 3 {
            if d < long {
                let s = (d * 13.0).floor();
                for i in 0..4 {
                    let n = i as f64;
                    zap(f, (px, y), (px + wide * (0.6 + 0.13 * n) * z, y - high * (1.05 - 0.25 * n) * z), n * 5.0 + seed + s * 7.0, if (i + s as i32) % 2 == 1 { 0xFFE08A } else { 0x8FE8FF });
                }
            }
            return;
        }
        let ran = |q: f64| rnd(q + seed * 17.0);
        let many: f64 = if k == 5 || k == 2 { 24.0 } else { 62.0 } * if tall { 1.7 } else { 1.0 } * if long > 0.7 { 1.0 } else { 0.6 };
        for i in 0..many.ceil() as i32 {
            let n = i as f64;
            let u = (d - ran(n + 300.0) * (long - 0.1)) / 0.62;
            if u <= 0.03 || u >= 1.0 {
                continue;
            }
            let wide_by = 34.0 * u * if tall { 1.0 } else { 0.4 };
            let a = px + u * wide * z + (ran(n * 7.0) - 0.5) * wide_by + 2.0 * (c * 5.0 + n).sin() * u;
            let b = y - high * z * (u * 1.15 - 0.15 * u * u) + (ran(n * 5.0 + 3.0) - 0.5) * wide_by;
            match k {
                1 => {
                    let big = u > 0.35 && i % 3 == 0;
                    f.spark(a, b, if big { 3.0 } else { 1.0 }, 0xDDF3FF);
                    if big {
                        for (p, q) in [(-2.0, -2.0), (2.0, 2.0), (2.0, -2.0), (-2.0, 2.0)] {
                            f.dot(a + p, b + q, PURE);
                        }
                    }
                }
                2 if u > 0.93 => f.spark(a, b, 4.0, PURE),
                2 => {
                    let q = 2.0 + u * 4.5;
                    f.disc(a, b, q, 0x4FB0C8);
                    f.disc(a, b, q - 1.0, 0x9FE4F4);
                    f.disc(a - q * 0.35, b - q * 0.35, q * 0.3, PURE);
                }
                4 => {
                    let h = [0xFF6B7E, 0xFFA8B0, PURE][i as usize % 3];
                    for (p, q, l, m) in [(-2.0, -2.0, 2.0, 2.0), (1.0, -2.0, 2.0, 2.0), (-2.0, 0.0, 5.0, 1.0), (-1.0, 1.0, 3.0, 1.0), (0.0, 2.0, 1.0, 1.0)] {
                        f.rect(a + p, b + q, l, m, h);
                    }
                }
                5 => {
                    let q = 2.0 + u * 6.0;
                    f.ring_by(a, b, (q, q * 0.7), 0x6E7A8E, 3.0);
                    f.ring_by(a, b, (q, q * 0.7), 0xDDE4F2, 1.6);
                }
                6 if i % 2 == 0 => {
                    // a flower: four petals round a yellow middle
                    let c = [0xFF9EC8, 0xC79BFF, PURE][(i / 2) as usize % 3];
                    let big = if u > 0.3 { 2.0 } else { 1.0 };
                    for (p, q) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        f.rect(a + p * big + (1.0 - big) / 2.0, b + q * big + (1.0 - big) / 2.0, big, big, c);
                    }
                    f.rect(a + (1.0 - big) / 2.0, b + (1.0 - big) / 2.0, big, big, GOLD);
                }
                6 => f.dot(a, b, 0x8FE0A0),
                _ => f.spark(a, b, 1.0 + (i % 3) as f64, if i % 2 == 1 { GOLD } else { 0xFF9E8C }),
            }
        }
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, many) = (n.t, n.c, w.n);
        room(x, w, c);
        for (i, (cx, cy)) in mid.iter().copied().enumerate() {
            let (k, (a, b), h) = (i % 8, w.cells[i], hatch(i, many));
            let (table, egg_x) = (b + 66.0, a + if w.chat { 70.0 } else { 54.0 });
            let cracked = CRACKS.iter().map(|q| q + late(i, many)).chain([h]).filter(|q| t > *q).count() as f64;
            at_home(x, w, i, |x| {
                if t <= h {
                    halo(x, (egg_x, table - 14.0), 24.0, GOLD, 0.55, 0.3 + 0.17 * cracked + 0.12 * (c * 6.0 + i as f64).sin());
                }
                halo(x, (cx + 30.0, cy - 6.0), 24.0, if k == 0 { FIRE } else { SCALES[k][1] }, 0.45, cl((t - h) / 0.2) * (0.75 + 0.25 * (c * 4.0 + i as f64).sin()));
                let own = sneeze(i, many);
                let fire = (hill(t, own, own + LITTLE_LONG + 0.3) * 0.7).max(keys(t, &[(BIG, 0.0), (BIG + 0.15, 1.0), (BIG + BIG_LONG, 1.0), (BIG + BIG_LONG + 0.8, 0.0)]));
                if k == 0 && fire > 0.02 && !w.chat {
                    faint(x, 0.22 * fire, |x| x.rect(a, b, 80.0, 80.0, FIRE));
                }
                face(x, cx, cy, 32.0);
                x.stamp(&cloak(CLOAKS[k], 0xA68E76), cx, cy + 13.0);
            });
            if !w.chat {
                desk(x, a, table, 80.0);
            }
            at_home(f, w, i, |f| {
                let hat = if i % 2 == 1 { cap(CLOAKS[k]) } else { fur_cap() };
                f.stamp(&hat, cx, cy);
                f.rect(egg_x - 13.0, table - 1.0, 26.0, 3.0, 0xC9566B);
                f.rect(egg_x - 13.0, table - 1.0, 26.0, 1.0, 0xFF9E9E);
                f.rect(egg_x - 15.0, table + 2.0, 30.0, 2.0, 0x7E2F44);
                if t > h {
                    hatched(f, w, i, t, c, (cx, cy), (egg_x, table));
                } else {
                    egg_whole(x, f, i, many, t, c, (egg_x, table));
                }
            });
        }
        let foot = w.h - 14.0;
        if w.chat {
            desk(x, 0.0, foot - 4.0, w.w);
            x.rect(0.0, foot, w.w, 20.0, 0x6B4630);
        }
        say(f, w, ("BLESS YOU", ["BLESS", "YOU"]), t, 9.95, 4.0, (PALE_GOLD, 0x1A1020));
        number(n, f, top_wide(w) / 2.0, if w.chat { 18.0 } else { 68.0 }, 2.0, 9.95);
    }
    fn fur_cap() -> Rc<Pic> {
        pic("dragon keeper's fur cap", 60, 40, (30.0, 30.0), |x| {
            x.plate(0.0, 0.0, &[(-18.0, -6.0), (-18.0, -14.0), (-11.0, -22.0), (0.0, -25.0), (11.0, -22.0), (18.0, -14.0), (18.0, -6.0), (14.0, -10.0), (-14.0, -10.0)], &tones(0x5E7A8E));
            for i in -19..19 {
                let i = i as f64;
                x.rect(i, -12.0 + i.abs() * 0.12, 1.0, 3.0 + 2.0 * rnd(i + 4.0), if rnd(i) > 0.5 { 0xC9B59A } else { 0xA68E76 });
            }
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn egg_whole(x: &mut Px, f: &mut Px, i: usize, many: usize, t: f64, c: f64, (ex, table): (f64, f64)) {
        const LINE: [(f64, f64); 7] = [(-12.0, -5.0), (-7.0, -1.0), (-4.0, -6.0), (0.0, 0.0), (3.0, -5.0), (7.0, -1.0), (11.0, -5.0)];
        let (q, p, ey, [g, l, _]) = (lean(t, c, i, many), egg(i % 8), table - 13.0, SCALES[i % 8]);
        // (it leans: each row of it a bit further than the one below)
        for j in -20..20 {
            let j = j as f64;
            f.with(|f| {
                let (px, y) = (r(ex + (13.0 - j) * q), r(ey + j - 6.0 * q.abs()));
                f.only(px - 15.0, y, 30.0, 1.0);
                f.stamp(&p, px, y - j);
            });
        }
        let at = |(a, b): (f64, f64)| (ex + a + (12.0 - b) * q, ey + b - 6.0 * q.abs());
        let mut crack = |a: (f64, f64), b: (f64, f64), thick: f64| {
            let (a, b) = (at(a), at(b));
            stroke(f, a.0, a.1, b.0, b.1, 0x5A3010, thick + 1.2);
            stroke(f, a.0, a.1, b.0, b.1, 0xFFF6D0, thick);
        };
        let o = late(i, many);
        if t > CRACKS[0] + o {
            crack(LINE[2], LINE[3], 1.2);
            crack(LINE[3], LINE[4], 1.2);
        }
        if t > CRACKS[1] + o {
            crack(LINE[1], LINE[2], 1.2);
            crack(LINE[4], LINE[5], 1.2);
            crack(LINE[3], (-2.0, 7.0), 1.0);
        }
        if t > CRACKS[2] + o {
            crack(LINE[0], LINE[1], 1.2);
            crack(LINE[5], LINE[6], 1.2);
            crack(LINE[4], (5.0, -12.0), 1.0);
            crack(LINE[2], (-6.0, -11.0), 1.0);
            for m in 0..9 {
                let ((s, z), far) = ((-PI * (0.1 + 0.8 * m as f64 / 8.0)).sin_cos(), 2.0 * (c * 8.0).sin());
                x.line(ex + z * 18.0, ey - 3.0 + s * 20.0, ex + z * (22.0 + far), ey - 3.0 + s * (25.0 + far), PALE_GOLD);
            }
        }
        for (m, a) in CRACKS.iter().enumerate() {
            f.burst(t, a + o, (ex, ey - 4.0), 14, 30.0, &[l, 0xFFF6D0, g], 0.5, 70.0, (m * 9 + i) as f64);
        }
    }
    /// Out of its egg: up onto its Companion, in with its breath, and out with it.
    #[allow(clippy::too_many_arguments)]
    fn hatched(f: &mut Px, w: &World, i: usize, t: f64, c: f64, (cx, cy): (f64, f64), (ex, table): (f64, f64)) {
        let (k, many, (a, b), (left, up)) = (i % 8, w.n, w.cells[i], home(w));
        let ([g, l, wing], (hx, hy), own, h) = (SCALES[k], (a + left, b + up), sneeze(i, many), hatch(i, many));
        let sneezes = [(own, LITTLE_LONG, 0.72), (BIG, BIG_LONG, 1.0)];
        let (rise, j) = (over(cl((t - h - 0.08) / 0.4)), step(t, hop(i, many), hop(i, many) + 0.5));
        let breath: f64 = sneezes.iter().map(|(s, d, _)| keys(t, &[(s - 0.75, 0.0), (s - 0.55, 0.4), (s - 0.45, 0.32), (s - 0.3, 0.8), (s - 0.24, 0.72), (s - 0.04, 1.3), (s + 0.04, -1.0), (s + d, -1.0), (s + d + 0.3, 0.0)])).sum();
        let blowing = sneezes.iter().any(|(s, d, _)| t > *s && t < s + d);
        let dance = 3.0 * ((t - 10.0) * 7.0).sin().abs() * keys(t, &[(9.95, 0.0), (10.2, 1.0), (10.8, 1.0), (11.0, 0.0)]);
        let sits = (mix(cx, hx, 0.3) + 15.0, mix(cy, hy, 0.3) - 9.0 + 0.9 * (c * 3.0 + i as f64).sin() - dance);
        let dx = mix(ex - 9.0, sits.0, j) + 6.0 * (PI * j).sin() - 2.6 * breath + if blowing { 0.7 * (c * 60.0).sin() } else { 0.0 };
        let dy = mix(mix(table + 2.0, table - 23.0, rise), sits.1, j) - 11.0 * (PI * j).sin() - 1.4 * breath;
        let mouth = (dx + 22.0, dy + 8.0);
        let far = if !w.chat { (a + 82.0 - hx - 37.0, hy - 1.0 - b - 4.0) } else if many > 1 { ((w.w - hx - 53.0).min(30.0), [128.0, 96.0, 112.0, 120.0, 90.0, 100.0, 110.0, 100.0][k] * if many > 4 { 1.6 } else { 1.0 }) } else { (46.0, 96.0) };
        for (s, d, z) in sneezes {
            blow(f, k, mouth, far, t - s, d, c, i as f64 + 1.0, z);
        }
        let own_dark = blend(g, 0x0A0A1A, 0.7);
        let hat = tones(g);
        let since = t - own;
        f.with(|f| {
            // (till it hops, what's below the rim of the shell isn't seen)
            if j < 0.3 {
                f.only(0.0, 0.0, w.w, table - 5.0);
            }
            let colours = [('o', own_dark), ('n', own_dark), ('g', g), ('l', l), ('w', wing), ('b', 0xF1E3A8), ('y', PURE), ('e', 0x141020), ('h', 0xF1DDB0), ('r', 0xC9303F)];
            for (row, line) in DRAGON.iter().enumerate() {
                for (q, ch) in line.chars().enumerate() {
                    if let Some(c) = colours.iter().find(|c| c.0 == ch) {
                        let (px, y) = (r(dx + q as f64 * 1.25), r(dy + row as f64 * 1.25));
                        f.rect(px, y, r(dx + (q + 1) as f64 * 1.25) - px, r(dy + (row + 1) as f64 * 1.25) - y, c.1);
                    }
                }
            }
            if j > 0.0 && j < 1.0 {
                for q in 0..7 {
                    let q = q as f64;
                    f.line(dx + 6.0, dy + 12.0, dx - 3.0 - q * 0.6, dy + 12.0 - (8.0 - q * 2.0) * (c * 42.0).sin(), wing);
                }
            }
            if since < 0.0 {
                f.plate(dx + 14.0, dy + 0.5, &CAP, &hat);
            }
        });
        // (the bit of shell it wore flies off with the first sneeze)
        if (0.0..0.8).contains(&since) {
            f.plate(hx + 27.0 - 16.0 * since, hy - 10.0 - 44.0 * since + 80.0 * since * since, &CAP, &hat);
        }
        if breath > 0.3 && !blowing {
            for q in 0..5 {
                let q = q as f64;
                let v = 1.0 - (c * 2.4 + q / 5.0) % 1.0;
                f.dot(mouth.0 + v * (7.0 + q), mouth.1 - v * (8.0 - q * 3.0), 0xDDE8F8);
            }
        }
        if breath > 0.6 && !blowing {
            f.words(if t > 8.0 { "AAH" } else { "AH" }, (w.w - 8.0).min(mouth.0 + 6.0), mouth.1 - 16.0, 1.0, PURE, Some(0x1A2030), flat);
        }
        f.stamp(&half_shell(k), ex, table);
        let v = t - h;
        if v < 0.09 {
            f.disc(ex, table - 16.0, 13.0, 0xFFF6D0);
        }
        for q in 0..7 {
            let q = q as f64;
            let ((s, z), fast) = ((-PI * (0.05 + 0.9 * rnd(q + i as f64))).sin_cos(), 30.0 + 24.0 * rnd(q + 5.0));
            let (px, y) = (ex + z * fast * v, table - 16.0 + s * fast * v + 80.0 * v * v);
            if v < 0.8 && y < table + 4.0 {
                f.plate(px, y, &[(0.0, 0.0), (5.0, 1.0), (3.0, 4.0), (1.0, 3.0)], &hat);
            }
        }
        f.burst(t, h, (ex, table - 16.0), 24, 44.0, &[PURE, PALE_GOLD, l], 0.6, 30.0, 3.0 + i as f64);
        faint(f, (v - 0.5) * 4.0, |f| {
            for q in 0..4 {
                let q = q as f64;
                f.plate(hx - 20.0 + rnd(q + (i * 5) as f64) * 34.0, table + 2.0 + rnd(q) * 5.0, &[(0.0, 0.0), (4.0, 1.0), (3.0, 3.0), (1.0, 3.0)], &hat);
            }
        });
        if w.chat {
            for (s, ..) in sneezes.iter().filter(|s| t > s.0 && t < s.0 + s.1 + 0.35) {
                f.words(SOUNDS[k], hx - if many > 1 { 8.0 } else { 12.0 }, hy - 38.0, 2.0, l, Some(0x1A1020), drop_in(t, *s, 4.0));
            }
        }
    }
}
pub use dragon::{SCENE as DRAGON, TALE as DRAGON_TALE};

// ------------------------------------------------------------------------------ the ice wall ---

mod wall {
    use super::*;
    const END: f64 = 11.4;
    /// the horn, twice; the eyes in the dark come on in three waves
    const HORNS: [f64; 2] = [1.15, 6.25];
    const WAVES: [f64; 3] = [3.1, 4.2, 5.3];
    /// the dragon: it comes, it's there, it breathes from here to there, and it's away
    const COMES: f64 = 7.1;
    const HERE: f64 = 8.0;
    const FIRED: f64 = 8.05;
    const BURNT: f64 = 9.55;
    const AWAY: f64 = 10.75;
    const REST: f64 = 5.72;
    const ICE_EYES: C = 0x6FE6FF;
    const DAWN: [C; 6] = [0x2E4A86, 0x4E6AA0, 0x8A7AA8, 0xD08A8A, 0xF2A878, 0xFFD690];
    const NIGHT: [C; 6] = [0x080C1E, 0x0E1530, 0x152046, 0x20305E, 0x3A4270, 0x5E4A68];
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits when the horn is quiet again, before each wave, and at last before the horn is blown for the dragon)
    pub const SCENE: Scene = Scene {
        name: "The Ice Wall", cells, few: 1, many: 8, best: 4, len: 12.0, win: 10.5,
        gates: waits, rest: REST as f32, bar: (0.2, 6.75),
        label: "WATCH", lab: ICE_EYES, col: |_, _| 0x4F9CC8, num: WHITE,
        script: |t, _| quarters(t as f64, &[2.1, WAVES[0], WAVES[1], WAVES[2], HORNS[1]]) as f32, view, draw: |p, a| show(p, a, &TALE), sound,
    };
    #[derive(Clone, Copy, PartialEq)]
    enum Job { Torch, Horn, Snow, Spy, Lift, Pick, Kettle }
    fn job(i: usize, n: usize) -> Job {
        match i {
            6 => Job::Pick,
            7 => Job::Kettle,
            _ => [Job::Torch, Job::Horn, Job::Snow, Job::Spy, Job::Lift][(i + usize::from(n < 2)) % 5],
        }
    }
    /// Who blows the horn.
    fn blower(n: usize) -> usize {
        usize::from(n > 1)
    }
    fn turn(i: usize, n: usize) -> f64 {
        if n < 2 { 3.4 } else { share(i, n, 2.9, 5.2) }
    }
    /// When Companion `i` throws a snowball. (None is in the air while it waits for the new version.)
    fn throws(i: usize, n: usize) -> [f64; 4] {
        let a = turn(i, n);
        let mut l = [a + 0.35, a + 1.05, FIRED + 0.55, 10.5];
        for k in 0..2 {
            if l[k] < REST && l[k] + 0.6 > REST {
                l[k] = REST + 0.05;
            }
            if k > 0 {
                l[k] = l[k].max(l[k - 1] + 0.7);
            }
        }
        l
    }
    fn waits(n: usize) -> Vec<(u8, f32)> {
        // (nor at any other time)
        let calm = |mut t: f64| {
            for q in throws(2, n).iter().rev().filter(|_| n > 2) {
                if t > q - 0.04 && t < q + 0.61 {
                    t = q - 0.04;
                }
            }
            t as f32
        };
        vec![(20, 2.01), (40, 3.05), (60, calm(WAVES[1] - 0.05)), (80, calm(WAVES[2] - 0.05))]
    }
    /// The one with the horn, then along the wall, and the horn again; then the dragon goes across.
    fn view(t: f32, many: usize) -> f32 {
        let blow = column(many, blower(many) as f32);
        let k = keys(t as f64, &[(2.0, 0.0), (2.8, 1.0), (5.3, 1.0), (6.1, 0.0)]) as f32;
        let last = cells(many).iter().map(|c| c.0).max().unwrap_or(0) as f32;
        if t < 6.1 { blow + (column(many, along(t, many, 2.9, 5.2)) - blow) * k } else { blow * (1.0 - ((t - 6.9) / 0.6).clamp(0.0, 1.0)) + last * ((t - 8.0) / 1.5).clamp(0.0, 1.0) }
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: Notes = (0..12).map(|i| (500.0 + i as f64 * 900.0, 420.0, 300.0, 880.0, 0.035, Hiss)).collect();
        for a in HORNS.map(|a| a * 1000.0) {
            s.extend([(a, 140.0, 165.0, 850.0, 0.3, Sine), (a, 140.0, 165.0, 850.0, 0.1, Square), (a + 60.0, 210.0, 247.0, 790.0, 0.12, Sine)]);
        }
        s.extend((0..9).map(|i| (2000.0 + i as f64 * 120.0, 240.0, 160.0, 50.0, 0.14, Square)));
        s.push((3100.0, 200.0, 70.0, 200.0, 0.3, Sine));
        for (i, a) in WAVES.iter().enumerate() {
            let ms = a * 1000.0;
            s.extend([(ms, 1400.0, 1300.0, 220.0, 0.1, Sine), (ms + 120.0, 1650.0, 1560.0, 260.0, 0.09, Sine)]);
            s.extend((0..4).map(|k| (ms + 260.0 + k as f64 * 210.0, 75.0, 50.0, 110.0, 0.12 + 0.04 * i as f64, Sine)));
        }
        for i in 0..many {
            let a = turn(i, many) * 1000.0;
            match job(i, many) {
                Job::Torch => s.push((a + 150.0, 300.0, 900.0, 160.0, 0.12, Hiss)),
                Job::Horn if many < 2 => s.push((3150.0, 300.0, 900.0, 160.0, 0.12, Hiss)),
                Job::Horn => {}
                Job::Snow => {
                    for q in throws(i, many) {
                        s.extend([(q * 1000.0, 700.0, 300.0, 160.0, 0.11, Hiss), (q * 1000.0 + 600.0, 900.0, 250.0, 120.0, 0.1, Hiss)]);
                    }
                }
                Job::Spy => s.push((a, 1500.0, 2100.0, 140.0, 0.08, Sine)),
                Job::Lift => s.extend((0..6).map(|k| (a + k as f64 * 230.0, 520.0, 440.0, 40.0, 0.07, Square))),
                Job::Pick => s.extend((0..3).map(|k| (a + 200.0 + k as f64 * 330.0, 1900.0, 900.0, 60.0, 0.1, Square))),
                Job::Kettle => s.push((a + 200.0, 1200.0, 1700.0, 500.0, 0.05, Sine)),
            }
        }
        let ms = COMES * 1000.0;
        s.extend([(ms + 100.0, 260.0, 520.0, 350.0, 0.18, Square), (ms + 450.0, 520.0, 180.0, 420.0, 0.2, Square)]);
        s.extend((0..8).map(|i| (ms + i as f64 * 400.0, 200.0, 90.0, 200.0, 0.18, Hiss)));
        let ms = FIRED * 1000.0;
        s.extend([(ms, 700.0, 240.0, 800.0, 0.34, Hiss), (ms + 700.0, 600.0, 160.0, 950.0, 0.34, Hiss), (ms, 90.0, 55.0, 1500.0, 0.24, Sine), (9800.0, 2000.0, 900.0, 900.0, 0.05, Hiss)]);
        s.extend(tune(9.85, &[330.0, 392.0, 440.0, 523.0, 0.0, 659.0], 0.12, 100.0, Square));
        put(b, s);
    }
    /// What's where in this picture: how big the dragon is, where the land begins and the wall's top is, where the dragon stays
    /// and where its fire goes.
    struct Land {
        big: f64,
        w: f64,
        sky: f64,
        top: f64,
        stays: (f64, f64),
        hits: (f64, f64),
    }
    fn land(w: &World) -> Land {
        let more = w.n > 1;
        if w.chat {
            // (a long row's sky is higher, so its dragon is bigger)
            let sky = w.h - if more { 96.0 } else { 66.0 };
            let big = if w.n > 4 { 3.0 } else if more { 2.0 } else { 1.0 };
            Land { big, w: w.w, sky, top: w.h - 28.0, stays: if more { (50.0 * big, 33.0 * big) } else { (62.0, 44.0) }, hits: (w.w + 6.0, sky + 16.0) }
        } else {
            Land { big: 1.0, w: w.w, sky: 26.0, top: 72.0, stays: if more { (42.0, 15.0) } else { (26.0, 13.0) }, hits: (w.w + 6.0, if more { 17.0 } else { 34.0 }) }
        }
    }
    fn dragon_x(g: &Land, t: f64) -> f64 {
        let (at, s) = (g.stays.0, g.big);
        if t < HERE {
            return mix(-56.0 * s, at, (cl((t - COMES) / (HERE - COMES)) * PI / 2.0).sin());
        }
        at - 3.0 * s * hill(t, FIRED - 0.3, FIRED + 0.2) + 4.0 * s * ((t - HERE) * 2.2).sin() * cl((t - HERE) * 3.0) * (1.0 - step(t, BURNT - 0.2, BURNT)) + (g.w + 90.0 * s - at) * cl((t - BURNT) / (AWAY - BURNT)).powf(1.7)
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, many, job, low, a) = (n.t, w.n, job(i, w.n), w.low(i), turn(i, w.n));
        let (on, x0) = (on(t, END), w.cells[i].0 + 40.0);
        let mut e = placed(on, 40.0, if w.chat { 52.0 } else { 54.0 } - if low { 0.0 } else { 6.0 * (1.0 - step(t, 2.0, 3.1)) }, 0.5);
        if job != Job::Horn && !low {
            e.x += on * if many < 2 { 0.0 } else if i > 0 { -9.0 } else { 7.0 };
            e.y -= on * 5.0;
        }
        for h in HORNS {
            if job == Job::Horn {
                if t > h && t < h + 0.85 {
                    e.strain = 1.0;
                }
                e.open *= 1.0 - 0.8 * bump(t, h + 0.8, h + 1.1);
                e.y += on * 5.0 * hill(t, h - 0.4, h);
            } else {
                let d = (w.cells[blower(many)].0 + 40.0 - x0) / 80.0;
                look(&mut e, on, t, (h - 0.05, h + 0.75), lim(d, 1.0) * 9.0, if low { -9.0 } else { -1.0 });
            }
        }
        look(&mut e, on, t, (2.05, 2.95), 0.0, -6.0);
        if many < 2 {
            look(&mut e, on, t, (3.0, 3.6), -7.0, 0.0);
            look(&mut e, on, t, (4.35, 4.8), 8.0, 0.0);
        }
        e.y += on * 6.0 * bump(t, 3.08, 3.45);
        for (j, q) in WAVES.iter().enumerate().filter(|_| !low) {
            let k = keys(t, &[(q + 0.02, 0.0), (q + 0.2, 1.0), (q + 0.5, 1.0), (q + 0.8, 0.0)]);
            e.size *= 1.0 + 0.05 * (j + 1) as f64 * k;
            e.y -= on * 4.0 * k;
        }
        let k = keys(t, &[(a, 0.0), (a + 0.25, 1.0), (a + 0.9, 1.0), (a + 1.2, 0.0)]);
        if job != Job::Horn {
            e.x += on * k * if job == Job::Torch { -8.0 } else { 8.0 };
            e.y -= on * 3.0 * k;
        }
        if job == Job::Lift {
            e.x += on * 2.0 * (t * 9.0).sin() * k;
        }
        let k = keys(t, &[(COMES, 0.0), (COMES + 0.35, 1.0), (AWAY - 0.4, 1.0), (AWAY + 0.1, 0.0)]);
        let g = land(w);
        e.y -= on * k * if low { 9.0 } else { 6.0 };
        e.x += on * k * 11.0 * lim((dragon_x(&g, t) - x0) / (70.0 * g.big), 1.0);
        if job == Job::Horn && many != 1 {
            e.x -= on * k * 2.0;
        }
        let hot = keys(t, &[(FIRED, 0.0), (FIRED + 0.25, 1.0), (BURNT, 1.0), (BURNT + 0.3, 0.0)]);
        if job == Job::Horn && t > FIRED + 0.1 && t < BURNT {
            e.strain = 1.0;
        } else if job == Job::Spy {
            e.joy = e.joy.max(on * hot);
        } else {
            e.size *= 1.0 + 0.1 * hot;
        }
        e.blink(t, 1.0 + i as f64 * 0.04);
        e.blink(t, 6.0 + i as f64 * 0.05);
        e.blink(t, 9.85 + i as f64 * 0.05);
        e.joyful(t, 10.4 + i as f64 * 0.07, END - 0.35, 6.0);
        e
    }
    /// Ice from the top left corner here, this wide and high.
    fn ice(x: &mut Px, y0: f64, w: f64, h: f64) {
        for i in 0..w as i32 {
            let px = i as f64;
            let v = rnd((px / 9.0).floor() * 5.0 + 1.0) * 0.6 + 0.25 * (px * 0.02).sin();
            for j in 0..h as i32 {
                let k = j as f64 / h;
                let b = v + (bay(i, y0 as i32 + j) / 16.0 - 0.5) * 0.35 + k * 0.35;
                x.dot(px, y0 + j as f64, if b < 0.15 { 0xBFE6F8 } else if b < 0.42 { 0x86BEE2 } else if b < 0.7 { 0x5A94C4 } else { 0x3C6CA0 });
            }
        }
        for i in 0..(w / 10.0).ceil() as i32 {
            let n = i as f64;
            let (mut px, mut y) = (rnd(n) * w, y0 + rnd(n + 9.0) * h * 0.6);
            for k in 0..4 {
                let k = k as f64;
                let (qx, qy) = (px + (rnd(n * 4.0 + k) - 0.5) * 12.0, y + 4.0 + rnd(n + k) * 7.0);
                x.line(px, y, qx, qy, if i % 3 != 0 { 0x2F5C90 } else { 0xDDF3FF });
                (px, y) = (qx, qy);
            }
        }
    }
    fn block() -> Rc<Pic> {
        pic("block of ice", 20, 14, (0.0, 0.0), |x| {
            x.plate(0.0, 0.0, &[(0.0, 0.0), (13.0, 0.0), (13.0, 10.0), (0.0, 10.0)], &[0x3C6CA0, 0x5A94C4, 0x86BEE2, 0xBFE6F8, 0xF4FBFF]);
            x.rect(0.0, 0.0, 13.0, 2.0, PURE);
        })
    }
    /// The big dragon from the side. `flap`: its wings, 1 up and -1 down. `wag`: the clock of its tail.
    fn big_dragon(x: &mut Px, flap: f64, wag: f64) {
        const RED: Tones = [0x14080E, 0x4A1626, 0x8E2A38, 0xC24A48, 0xFF9E7E];
        const SKIN: Tones = [0x14080E, 0x5A2A20, 0xA8522E, 0xD8823E, 0xFFC98A];
        let wing = |l: &[(f64, f64)]| l.iter().map(|(a, b)| (*a, b * flap - (1.0 - flap.abs()) * 2.0)).collect::<Vec<_>>();
        x.plate(-4.0, 0.0, &wing(&[(-6.0, -2.0), (-20.0, -20.0), (-40.0, -18.0), (-34.0, -11.0), (-42.0, -5.0), (-30.0, -3.0), (-30.0, 3.0), (-18.0, 2.0), (-10.0, 6.0)]), &SKIN);
        for i in 0..34 {
            let (n, u) = (i as f64, i as f64 / 33.0);
            let y = 6.0 * (u * 4.5 + wag).sin() * u * 1.4;
            x.disc(-12.0 - n * 1.5, 3.0 + y, 4.6 * (1.0 - u) + 0.7, RED[2]);
            x.dot(-12.0 - n * 1.5, y - 4.0 * (1.0 - u), RED[4]);
        }
        x.oval(-3.0, 3.0, 13.0, 7.5, RED[0]);
        x.oval(-3.0, 3.0, 12.0, 6.5, RED[2]);
        x.oval(-5.0, 1.0, 9.0, 4.0, RED[3]);
        x.oval(0.0, 7.0, 8.0, 2.4, 0xE9B87A);
        for i in 0..13 {
            let n = i as f64;
            x.disc(7.0 + n, 1.0 + 0.25 * n - 3.0 * (n / 12.0 * 3.1).sin(), 4.5 - n * 0.12, RED[if i < 9 { 2 } else { 3 }]);
        }
        x.plate(22.0, 2.0, &[(-5.0, -6.0), (4.0, -6.0), (14.0, -1.0), (14.0, 2.0), (2.0, 1.0), (-5.0, 4.0)], &RED);
        x.plate(22.0, 6.0, &[(-3.0, 0.0), (2.0, 0.0), (10.0, 5.0), (8.0, 7.0), (-2.0, 4.0)], &RED);
        x.line_by(18.0, -4.0, 11.0, -9.0, 0xF1DDB0, 2.0);
        x.line(21.0, -4.0, 16.0, -10.0, 0xF1DDB0);
        x.rect(24.0, -2.0, 3.0, 2.0, PALE_GOLD);
        x.rect(26.0, -2.0, 1.0, 2.0, 0x14080E);
        x.plate(0.0, 0.0, &wing(&[(-8.0, 0.0), (-12.0, -14.0), (-2.0, -26.0), (14.0, -25.0), (10.0, -18.0), (20.0, -14.0), (10.0, -9.0), (8.0, 0.0)]), &SKIN);
    }
    /// The dragon and its fire just now.
    struct Beast {
        at: (f64, f64),
        mouth: (f64, f64),
        /// how far the fire has got, how far its tail end has, where it burns and how hot
        far: f64,
        gone: f64,
        edge: f64,
        fire: f64,
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, wide) = (n.t, n.c, w.w);
        let (g, up, dawn, high) = (land(w), step(t, 2.0, 3.1), step(t, 9.7, 10.9), if w.chat { w.h } else { 80.0 });
        let away = cl((t - BURNT) / (AWAY - BURNT));
        let at = (dragon_x(&g, t), g.stays.1 + 2.5 * g.big * (t * 3.0).sin() - 14.0 * g.big * away * away);
        let mouth = (at.0 + 34.0 * g.big, at.1 + 7.0 * g.big);
        let (far, gone) = (step(t, FIRED, FIRED + 0.55), step(t, BURNT - 0.15, BURNT + 0.25));
        let d = Beast { at, mouth, far, gone, edge: if t < FIRED { -99.0 } else { mix(mouth.0, g.hits.0 + 10.0, far) }, fire: if t > FIRED { far * (1.0 - gone) } else { 0.0 } };
        x.with(|x| {
            x.only(0.0, 0.0, wide, high);
            country(x, w, &g, c, dawn);
            army(x, w, &g, &d, t, c);
            fiery(x, w, &g, &d, t, c);
            // the wall goes past as they ride up
            if up < 1.0 || w.chat {
                let front = pic(&format!("ice wall {wide}"), wide as i32, 100, (0.0, 0.0), |x| {
                    ice(x, 2.0, wide, 98.0);
                    for i in 0..wide as i32 {
                        x.rect(i as f64, 2.0 + 1.4 * (i as f64 * 0.2).sin(), 1.0, 2.0, 0xF4FBFF);
                    }
                });
                x.stamp(&front, 0.0, if w.chat { mix(g.sky - 8.0, w.h - 14.0, up) } else { mix(5.0, 73.0, up) });
            }
            if up < 1.0 {
                let ropes: Vec<f64> = if w.chat { vec![5.0, wide / 2.0, wide - 5.0] } else { (0..(wide / 80.0) as i32).flat_map(|i| [5.0, 74.0].map(|q| i as f64 * 80.0 + q)).collect() };
                for a in ropes {
                    for j in 0..high as i32 {
                        x.dot(a, j as f64, if (j + r(up * 130.0) as i32) % 4 < 2 { 0xA98A5A } else { 0x6B4E36 });
                    }
                }
            }
        });
        if w.two {
            tunnels(x, w, &d, t, c);
        }
        for (i, at) in mid.iter().enumerate() {
            watcher(x, f, w, i, t, c, *at, up);
        }
        if w.chat {
            let y = w.h - r(mix(0.0, 13.0, up));
            for m in 0..(wide / 20.0).ceil() as i32 {
                f.stamp(&block(), m as f64 * 20.0 + 3.0, y);
            }
            f.rect(0.0, y + 6.0, wide, 12.0, 0xA8D4EE);
            f.rect(0.0, y + 6.0, wide, 1.0, 0xF4FBFF);
            if up < 1.0 {
                let y = w.h - 5.0 + r(8.0 * step(t, 2.9, 3.15));
                f.rect(0.0, y, wide, 5.0, 0x6B4E36);
                f.rect(0.0, y, wide, 1.0, POLE);
            }
        }
        // snow, but not in the fire nor over their eyes
        for i in 0..(wide / 4.0).ceil() as i32 {
            let n = i as f64;
            let (px, y) = ((rnd(n) * wide - c * 12.0 * (0.5 + rnd(n + 2.0))).rem_euclid(wide), (rnd(n + 9.0) * high + c * 18.0 * (0.6 + rnd(n + 5.0)) - up * 50.0).rem_euclid(high));
            let melted = t > FIRED && px > mouth.0 && far > 0.0 && dawn < 1.0;
            if !melted && dawn <= rnd(n + 3.0) && !covers(mid, px, y, (18.0, 13.0)) {
                f.rect(px, y, if i % 5 == 0 { 2.0 } else { 1.0 }, 1.0, PURE);
            }
        }
        if t > FIRED && t < 10.6 {
            for i in 0..(wide / 5.0).ceil() as i32 {
                let n = i as f64;
                let (px, y) = (rnd(n) * wide, g.sky + 20.0 - (t * 24.0 + rnd(n + 9.0) * 70.0) % (g.sky + 18.0));
                if !(px < mouth.0 && t < BURNT || px > d.edge || rnd(n + 7.0) > 1.0 - (t - BURNT) || covers(mid, px, y, (18.0, 13.0))) {
                    f.dot(px, y, if i % 2 == 1 { GOLD } else { 0xFF9E5E });
                }
            }
        }
        say(f, w, ("WARMER NOW", ["WARMER", "NOW"]), t, 10.4, 4.0, (0xFFF6D0, 0x3A2440));
        number(n, f, top_wide(w) / 2.0, if !w.chat { 68.0 } else if w.n > 1 { 18.0 } else { 19.0 }, 2.0, 10.4);
    }
    /// The sky, the hills and the snowy plain, by night and as the sun comes up.
    fn country(x: &mut Px, w: &World, g: &Land, c: f64, dawn: f64) {
        let (wide, sky) = (w.w, g.sky);
        x.bands(wide, 0.0, sky + 8.0, &std::array::from_fn::<C, 6, _>(|i| blend(NIGHT[i], DAWN[i], dawn)));
        if dawn < 0.7 {
            for i in 0..(wide / 6.0).ceil() as i32 {
                let n = i as f64;
                if (c * 2.0 + n * 3.0).sin() > -0.8 {
                    x.dot(rnd(n) * wide, rnd(n + 30.0) * sky * 0.7, 0xDDE4F2);
                }
            }
        }
        if dawn > 0.0 {
            let (px, y) = (wide * if w.n == 1 { 0.7 } else { 0.62 }, sky + 10.0 - if w.chat { 34.0 } else { 20.0 } * dawn);
            halo(x, (px, y), if w.chat { 44.0 } else { 26.0 }, PALE_GOLD, 0.6, dawn);
            x.disc(px, y, if w.chat { 13.0 } else { 8.0 }, PALE_GOLD);
        }
        let (hill, snow) = (blend(0x33426A, 0x7A6A96, dawn), blend(0x8FB0DC, 0xFFE0D0, dawn));
        for i in 0..wide as i32 {
            let px = i as f64;
            let h = (6.0 * (px * 0.025 + 1.0).sin().abs() + 3.0 * (px * 0.07).sin().abs()) * if w.chat { 1.6 } else { 1.0 };
            x.rect(px, sky + 2.0 - h, 1.0, h + 1.0, hill);
            x.dot(px, sky + 2.0 - h, snow);
        }
        for j in 0..((g.top - sky + 18.0) / 3.0).ceil() as i32 {
            let n = j as f64;
            x.rect(0.0, sky + n * 3.0, wide, 3.0, blend(0x101A32, blend(0xDCC8D0, 0x9DB6DA, n * 3.0 / (g.top - sky)), dawn));
            if dawn > 0.3 {
                for q in 0..(wide / 40.0).ceil() as i32 {
                    x.rect(rnd(q as f64 + n * 9.0) * wide, sky + n * 3.0 + 1.0, 5.0, 1.0, 0xEAF0FA);
                }
            }
        }
        for i in 0..(wide / 7.0).ceil() as i32 {
            let n = i as f64;
            if rnd(n + 6.0) < dawn {
                let (px, y) = (rnd(n) * wide, sky + 5.0 + rnd(n + 12.0) * (g.top - sky - 6.0));
                x.rect(px, y, 1.0, 3.0, 0x5DAF5F);
                x.rect(px - 1.0, y - 1.0, 3.0, 2.0, [PURE, 0xFF9E8C, 0xFFD36A, 0xC79BFF][i as usize % 4]);
            }
        }
    }
    /// Rows of them in the dark, whose eyes come on in three waves. The fire sweeps them away.
    fn army(x: &mut Px, w: &World, g: &Land, d: &Beast, t: f64, c: f64) {
        let sink = step(t, BURNT, BURNT + 0.7);
        if sink >= 1.0 {
            return;
        }
        for row in 0..if w.chat { 9 } else { 7 } {
            let q = row as f64;
            let s = 0.6 + q * 0.2;
            let (y0, apart, body, head, big) = (g.sky + 3.0 + q * q * 0.8 + q * 2.2, 5.8 * s + 3.2, blend(0x22345C, 0x0C1428, q / 9.0), blend(0x2C4270, 0x101A34, q / 9.0), if s > 1.2 { 2.0 } else { 1.0 });
            for i in 0..(g.w / apart).ceil() as i32 {
                let n = i as f64;
                let (px, m) = (n * apart + rnd(n + q * 50.0) * 3.0, rnd(n * 7.0 + q * 31.0));
                let a = WAVES[if m < 0.25 { 0 } else if m < 0.6 { 1 } else { 2 }] + m * 0.25 + px / g.w * 0.35;
                let k = cl((t - a) / 0.25);
                if t > FIRED && px < d.edge && px > d.mouth.0 - 4.0 || d.gone > 0.0 && px > d.mouth.0 - 4.0 {
                    continue;
                }
                let y = y0 + (1.0 - ease((t - a + 0.35) / 0.35)) * 5.0 * s + sink * 14.0 * s - if k > 0.0 { 0.9 * s * (c * 4.0 + m * 9.0).sin().abs() } else { 0.0 };
                x.rect(px - 1.6 * s, y, 3.2 * s, 5.0 * s, body);
                x.disc(px, y - s, 1.7 * s, head);
                if k > 0.0 && (c * 2.0 + m * 40.0).sin() < 0.97 {
                    x.rect(px - 1.0 - big * 0.5, y - 1.5 * s, big, 1.0, ICE_EYES);
                    x.rect(px + 1.0, y - 1.5 * s, big, 1.0, ICE_EYES);
                }
            }
        }
    }
    fn fiery(x: &mut Px, w: &World, g: &Land, d: &Beast, t: f64, c: f64) {
        let ((mx, my), (hx, hy), s) = (d.mouth, g.hits, g.big);
        if d.fire > 0.0 {
            halo(x, ((mx + hx.min(g.w)) / 2.0, (my + hy) / 2.0), if w.chat { 44.0 } else { 30.0 }, FIRE, 0.5, d.fire * (0.85 + 0.15 * (c * 17.0).sin()));
        }
        if t > FIRED {
            let mut px = g.stays.0 + 34.0 * s + 4.0;
            while px < g.w {
                let k = cl((d.edge - px) / 14.0) * cl(1.0 - (t - BURNT - 0.1) / 0.9);
                if k > 0.05 {
                    let y = g.sky + 10.0 + rnd(px) * 12.0;
                    x.oval(px, y, 5.0 * k, 2.0, 0xC9442E);
                    flame(x, px, y, c + px, (1.2 + rnd(px)) * k);
                }
                px += 9.0;
            }
        }
        if t > BURNT {
            for i in 0..(g.w / 14.0).ceil() as i32 {
                let n = i as f64;
                x.steam(t, BURNT + rnd(n) * 0.7, (rnd(n + 3.0) * g.w, g.sky + 18.0 + rnd(n + 2.0) * 8.0), (5.0, -16.0), 1.1, 4, [0xC9D6E8, 0x8FA3C4], n);
            }
        }
        if d.fire > 0.0 {
            let thick = if !w.chat { if w.n > 1 { 9.0 } else { 10.0 } } else if w.n > 1 { 10.0 * s } else { 16.0 };
            let (to, from) = ((mix(mx, hx, d.far), mix(my, hy, d.far)), (mix(mx, hx, d.gone), mix(my, hy, d.gone)));
            if to.0 - from.0 > 3.0 {
                blaze(x, from, to, (2.0 * s + thick * d.gone * 0.6, mix(2.0 * s, thick, d.far) * (1.0 - d.gone * 0.7)), c);
            }
        }
        if t > COMES && t < AWAY {
            let mut own = Px::new(150, 90);
            own.shift(72.0, 44.0);
            big_dragon(&mut own, (c * 8.5).cos(), -c * 5.0);
            x.with(|x| {
                x.shift(r(d.at.0 - 72.0 * s), r(d.at.1 - 44.0 * s));
                if s > 1.0 {
                    x.scale(s, s);
                }
                x.show(&own, 0.0, 0.0);
            });
        }
    }
    /// The lower row is inside the ice. The firelight and the dragon's shadow go across it, so it's seen from there too.
    fn tunnels(x: &mut Px, w: &World, d: &Beast, t: f64, c: f64) {
        let wide = w.w;
        let front = pic(&format!("ice tunnels {wide}"), wide as i32, 80, (0.0, 0.0), |x| {
            x.shift(0.0, -80.0);
            ice(x, 80.0, wide, 80.0);
            x.rect(0.0, 80.0, wide, 2.0, 0xF4FBFF);
            for i in 0..(wide / 9.0).ceil() as i32 {
                let px = 4.0 + i as f64 * 9.0;
                x.line_by(px, 80.0, px, 84.0 + rnd(i as f64) * 9.0, 0xDDF3FF, 2.0);
            }
            x.rect(0.0, 152.0, wide, 8.0, 0x6B4E36);
            x.rect(0.0, 152.0, wide, 1.0, POLE);
        });
        x.stamp(&front, 0.0, 80.0);
        if d.fire > 0.0 {
            faint(x, 0.2 * d.fire * (0.8 + 0.2 * (c * 19.0).sin()), |x| x.rect(0.0, 80.0, wide.min(d.edge), 72.0, FIRE));
            let mut px = d.mouth.0 - 20.0;
            while px < wide.min(d.edge) + 20.0 {
                halo(x, (px, 86.0), 30.0, 0xFFC078, 0.7, d.fire * (0.8 + 0.2 * (c * 15.0 + px).sin()));
                px += 44.0;
            }
        }
        if t > COMES && t < AWAY {
            let flap = (c * 8.5).cos();
            let shade = |px: f64, y: f64| {
                let (a, b) = ((px - d.at.0) / 1.25, (y - 108.0 - d.at.1 * 0.3) / 1.25);
                let tail = a < -10.0 && a > -62.0 && (b - 5.0 * (a * 0.09 + c * 4.0).sin()).abs() < 4.5 * (1.0 + a / 64.0) + 1.0;
                let wing = a > -16.0 && a < 14.0 && b * flap < 2.0 && b.abs() < 24.0 * flap.abs() * (1.0 - (a + 1.0).abs() / 17.0) + 2.0;
                (a / 15.0).hypot(b / 8.0) < 1.0 || ((a - 19.0) / 14.0).hypot((b + 1.0) / 4.5) < 1.0 || tail || wing
            };
            for y in 82..150 {
                for px in r(d.at.0 - 80.0).max(0.0) as i32..wide.min(d.at.0 + 45.0).ceil() as i32 {
                    if (px + y) % 2 == 0 && shade(px as f64, y as f64) {
                        x.dot(px as f64, y as f64, 0x173058);
                    }
                }
            }
        }
        // drips
        for i in 0..(wide / 18.0).ceil() as i32 {
            let n = i as f64;
            let v = (c * 0.55 + rnd(n)) % 1.0;
            x.rect(4.0 + (rnd(n + 5.0) * wide / 9.0).floor() * 9.0, 88.0 + v * v * 62.0, 1.0, 2.0, 0xF4FBFF);
        }
        // and the timbers between one and the next
        for k in 1..(wide / 80.0) as i32 {
            let a = k as f64 * 80.0;
            for y in (80..160).step_by(5) {
                x.rect(a - 6.0, y as f64, 12.0, 1.0, 0x6B4E36);
            }
            x.rect(a - 6.0, 80.0, 1.0, 80.0, 0x3A2A22);
            x.rect(a + 5.0, 80.0, 1.0, 80.0, 0x3A2A22);
        }
    }
    /// Companion `i` in its furs, with what it has to do.
    #[allow(clippy::too_many_arguments)]
    fn watcher(x: &mut Px, f: &mut Px, w: &World, i: usize, t: f64, c: f64, (cx, cy): (f64, f64), risen: f64) {
        let (many, low, a, (left, top)) = (w.n, w.low(i), turn(i, w.n), w.cells[i]);
        let (hx, hy) = (left + 40.0, top + 54.0);
        let (cloth, fur) = if i < 6 { (COLD_CLOAKS[i % 4], FURS[i % 4]) } else { (COLD_CLOAKS[4 + i % 2], FURS[4 + i % 2]) };
        let sleeve = light(cloth, 0.12);
        at_home(x, w, i, |x| {
            if low {
                x.oval(hx, hy + 2.0, 31.0, 30.0, 0x2F5C90);
                x.oval(hx, hy + 2.0, 29.0, 28.0, 0x16233E);
            }
            fur_hood(x, cx, cy, fur);
            face(x, cx, cy, 32.0);
        });
        // (all of them wave at the end; and what they have comes up from below at the start)
        let cheer = keys(t, &[(10.3, 0.0), (10.6, 1.0), (END - 0.2, 1.0), (END, 0.0)]);
        let (wave, up) = ((c * 8.0 + i as f64).sin(), over(cl((t - 0.5) / 0.4)));
        at_home(f, w, i, |f| {
            f.stamp(&cloak(cloth, fur), cx, cy + 13.0);
            match job(i, many) {
                Job::Horn => {
                    if many == 1 {
                        // (alone, it has a torch as well)
                        let h = over(cl((t - 2.75) / 0.45)) * (1.0 - step(t, 5.4, 5.8));
                        if h > 0.02 {
                            let (px, y, lit) = (cx - 26.0 + r(3.0 * ((t - 3.0) * 2.4).sin()), cy + 44.0 * (1.0 - h) - 2.0 * wave.abs(), step(t, 3.15, 3.45));
                            hand_torch(f, (px, y), (c, 0.3 + 0.7 * lit, 0.6 + 1.2 * lit + 0.7 * hill(t, 3.15, 3.8)), 16.0, sleeve);
                            f.burst(t, 3.15, (px, y - 14.0), 14, 26.0, &[GOLD, FIRE], 0.5, 10.0, i as f64);
                        }
                    }
                    let h = keys(t, &[(0.6, 0.0), (1.05, 1.0), (2.05, 1.0), (2.4, 0.0)]).max(keys(t, &[(5.75, 0.0), (6.15, 1.0), (11.0, 1.0)]));
                    if h > 0.02 {
                        let blows = HORNS.iter().any(|a| t > *a && t < a + 0.85) || t > 8.3 && t < 9.4 || t > 10.4;
                        f.with(|f| {
                            f.shift(0.0, r(28.0 * (1.0 - h) - 1.5 * cheer * wave.abs()));
                            horn(f, cx - 3.0, cy + 13.0, blows.then_some(c));
                        });
                    }
                }
                Job::Torch => {
                    let (px, lit) = (cx - 25.0 + r(1.5 * cheer * wave), step(t, a + 0.15, a + 0.45));
                    let y = r(cy - 6.0 * hill(t, a, a + 0.9) - 2.0 * cheer * wave.abs() + 30.0 * (1.0 - up));
                    hand_torch(f, (px, y), (c + i as f64, 0.25 + 0.75 * lit, 0.6 + 1.2 * lit + 0.7 * hill(t, a + 0.15, a + 0.8)), 14.0 + 4.0 * hill(t, a + 0.15, a + 1.0), sleeve);
                    f.burst(t, a + 0.2, (px, y - 14.0), 14, 26.0, &[GOLD, FIRE], 0.5, 10.0, i as f64);
                }
                Job::Snow => {
                    let l = throws(i, many);
                    let ready = l.iter().map(|q| keys(t, &[(q - 0.3, 0.0), (q - 0.05, 1.0), (q + 0.04, 1.0), (q + 0.05, 0.0)])).fold(0.0, f64::max);
                    let thrown = l.iter().filter(|q| t > **q).map(|q| (-7.0 * (t - q)).exp()).fold(0.0, f64::max);
                    // (the next ball is rolled when the last one has gone)
                    let ball = if t < a { cl((t - 0.7) / 0.4) } else { l.iter().filter(|q| t > **q).map(|q| cl((t - q - 0.35) / 0.3)).fold(1.0, f64::min) };
                    let (px, y) = (cx + 28.0 + 4.0 * ready - 8.0 * thrown, cy - 2.0 + 5.0 * ready - 9.0 * thrown + r(1.2 * cheer * wave));
                    arm(f, cx + 18.0, cy + 19.0, px, y, sleeve);
                    if ball > 0.1 {
                        f.disc(px, y - 6.0 * ball, 5.5 * ball, 0xA8C4DC);
                        f.disc(px - 0.5, y - 6.0 * ball - 0.5, 4.5 * ball, 0xF4FBFF);
                    }
                    for (j, q) in l.iter().enumerate() {
                        let u = (t - q) / 0.6;
                        let (tx, ty) = (hx + [-14.0, 18.0, 4.0, 24.0][j], if low { top - 12.0 } else if w.chat { land(w).sky + 8.0 } else { top + 30.0 });
                        if u > 0.0 && u < 1.0 {
                            f.disc(mix(cx + 20.0, tx, u), mix(cy - 12.0, ty, u) - if low { 4.0 } else { 16.0 } * (PI * u).sin(), mix(5.0, if low { 4.0 } else { 1.6 }, u), 0xF4FBFF);
                        } else if !low {
                            f.burst(t, q + 0.6, (tx, ty), 12, 22.0, &[PURE, 0xCFEFFF], 0.45, 30.0, j as f64);
                        }
                    }
                    for q in 0..3 {
                        f.disc(hx - 30.0 + q as f64 * 6.0, hy + 16.0 - (q % 2) as f64 * 3.0, 4.0, if q % 2 == 1 { PURE } else { 0xDDE8F8 });
                    }
                }
                Job::Spy => {
                    let long = 6.0 + 14.0 * over(cl((t - a + 0.1) / 0.45));
                    let aim = step(t, COMES, COMES + 0.4);
                    let an = -0.71 + 0.18 * (c * 2.2).sin() * cl((t - a - 0.4) / 0.5) * (1.0 - aim) - 0.2 * aim * (1.0 - step(t, AWAY - 0.5, AWAY));
                    let (x0, y0) = (cx + 15.0, cy + 18.0 + 18.0 * (1.0 - up));
                    let (x1, y1) = (x0 + an.cos() * long, y0 + an.sin() * long);
                    f.line_by(x0, y0, x1, y1, 0x5E3E16, 7.0);
                    f.line_by(x0, y0, x1, y1, 0xC99A4A, 5.0);
                    f.line_by(x0, y0, x0 + an.cos() * long * 0.5, y0 + an.sin() * long * 0.5, 0xE9C878, 5.0);
                    f.disc(x1 + 1.0, y1 - 1.0, 4.0, 0x5E3E16);
                    f.disc(x1 + 1.0, y1 - 1.0, 2.6, 0x9FE4F4);
                    let glint = (c * 3.0 + 1.0).sin() - 0.6;
                    if glint > 0.0 {
                        f.spark(x1 + 2.0, y1 - 2.0, r(1.0 + 6.0 * glint), PURE);
                    }
                    f.rect(cx + 18.0, y0 - 2.0, 7.0, 6.0, sleeve);
                }
                Job::Lift => {
                    let go = if t < 2.0 { 0.4 * t } else { 0.8 + (t - 2.0) * 1.1 + 4.0 * step(t, a, a + 1.6) + 3.0 * step(t, COMES, COMES + 2.0) };
                    let (an, gx, gy) = (-0.7 + go * 3.0, cx + 25.0, cy + 12.0);
                    let hand = (gx + an.cos() * 8.5, gy + an.sin() * 8.5);
                    for j in 0..(gy - 6.0 - top).ceil().max(0.0) as i32 {
                        f.dot(gx, top + j as f64, if (top as i32 + j + r(go * 14.0) as i32) % 4 < 2 { 0xC9B58A } else { 0x7E6A48 });
                    }
                    let k = cl((t - a - 0.1) / 1.7);
                    if k > 0.0 && k < 1.0 {
                        // a tub of snowballs, for whoever is above
                        let (px, y) = (gx - 5.0 + (c * 4.0).sin(), mix(gy - 6.0, top - 16.0, ease(k)));
                        f.rect(px, y, 11.0, 8.0, 0x7A5230);
                        f.rect(px, y, 11.0, 1.0, 0xC99A4A);
                        f.rect(px, y + 4.0, 11.0, 1.0, 0x573721);
                        for q in 0..3 {
                            f.disc(px + 2.0 + q as f64 * 3.5, y - 1.0, 2.0, 0xF4FBFF);
                        }
                        f.line(px, y, gx, y - 7.0, 0xC9B58A);
                        f.line(px + 10.0, y, gx, y - 7.0, 0xC9B58A);
                    }
                    cog(f, gx, gy, 8.0, 9, 0.6 + go * 3.0, POLE, 1.0, 0.3);
                    f.line_by(gx, gy, hand.0, hand.1, 0x3A2A22, 2.0);
                    arm(f, cx + 13.0, cy + 22.0, hand.0, hand.1, sleeve);
                }
                Job::Pick => {
                    // it digs the tunnel on: up slowly, down hard, and hardest in its own turn
                    let act = 0.45 + 0.55 * hill(t, a, a + 1.3).max(cheer);
                    let v = (c * 1.5) % 1.0;
                    let raised = act * if v < 0.7 { ease(v / 0.7) } else { 1.0 - ((v - 0.7) / 0.12).min(1.0) };
                    let (s, z) = (0.25 - 1.5 * raised).sin_cos();
                    let (px, y) = (cx + 21.0, cy + 11.0 + 26.0 * (1.0 - up));
                    let head = (px + z * 16.0, y - 5.0 + s * 16.0);
                    f.line_by(px - z * 3.0, y - 5.0 - s * 3.0, head.0, head.1, POLE, 2.0);
                    for q in -6..=6 {
                        let q = q as f64;
                        let bend = q * q * 0.09;
                        f.rect(head.0 - s * q - z * bend - 1.0, head.1 + z * q - s * bend - 1.0, 2.0, 2.0, if q < 0.0 { 0xDDE4F2 } else { 0x8A93A8 });
                    }
                    arm(f, cx + 13.0, cy + 23.0, px + z * 4.0, y - 5.0 + s * 4.0, sleeve);
                    let since = (v - 0.82).rem_euclid(1.0) / 1.5;
                    f.burst(since, 0.0, (cx + 33.0, y + 2.0), 9, 26.0 * act, &[PURE, 0xBFE6F8, 0x86BEE2], 0.45, 60.0, (c * 1.5 - 0.82).floor());
                }
                Job::Kettle => {
                    // something hot for the others, over a little fire
                    let (px, y) = (cx + 25.0, hy + 10.0 + 30.0 * (1.0 - up));
                    let lifted = r(3.0 * hill(t, a, a + 1.2) + 2.0 * cheer * wave.abs());
                    flame(f, px, y + 14.0, c, 0.9);
                    f.oval(px, y - lifted, 9.0, 7.0, 0x1A1C28);
                    f.oval(px, y - lifted, 8.0, 6.0, 0x8A5A3A);
                    f.oval(px - 3.0, y - 2.0 - lifted, 4.0, 2.0, 0xD8924E);
                    f.rect(px - 5.0, y - 7.0 - lifted, 10.0, 2.0, 0x5E3E16);
                    f.rect(px - 1.0, y - 9.0 - lifted, 3.0, 2.0, GOLD);
                    f.line_by(px + 7.0, y - lifted, px + 11.0, y - 5.0 - lifted, 0x8A5A3A, 3.0);
                    for q in 0..3 {
                        let v = (c * 0.7 + q as f64 / 3.0) % 1.0;
                        f.disc(px + 11.0 + 2.0 * (c * 3.0 + q as f64 * 2.0).sin(), y - 8.0 - lifted - v * 20.0, (1.0 + 2.5 * v) * (1.0 - v * 0.5), if q % 2 == 0 { STEAM[0] } else { STEAM[1] });
                    }
                }
            }
            if !low && !w.chat {
                let y = top + r(mix(82.0, 71.0, risen));
                for m in 0..4 {
                    f.stamp(&block(), left + m as f64 * 20.0 + 2.0, y);
                }
                f.rect(left, y + 6.0, 80.0, 12.0, 0xA8D4EE);
                f.rect(left, y + 6.0, 80.0, 1.0, 0xF4FBFF);
                if risen < 1.0 {
                    let y = top + 76.0 + r(8.0 * step(t, 2.9, 3.15));
                    f.rect(left, y, 80.0, 4.0, 0x6B4E36);
                    f.rect(left, y, 80.0, 1.0, POLE);
                }
            }
        });
    }
}
pub use wall::{SCENE as WALL, TALE as WALL_TALE};

// ----------------------------------------------------------------------- the clockwork map ---

mod map {
    use super::*;
    const END: f64 = 10.7;
    const SUN: f64 = 6.55;
    /// the brass bird comes and is gone
    const BIRD: (f64, f64) = (7.3, 9.3);
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits with the next crank half turned, and at last before all of them wind up the sun)
    pub const SCENE: Scene = Scene {
        name: "The Clockwork Map", cells, few: 1, many: 8, best: 4, len: 11.3, win: 9.6,
        gates: |n| gates(&steps(n), 0.07), rest: 6.18, bar: (0.2, 7.05),
        label: "LANDS", lab: 0xFFD97A, col: |_, _| 0xC99A4A, num: WHITE,
        script: |t, n| quarters(t as f64, &steps(n)) as f32, view: |t, n| column(n, along(t, n, 1.9, 5.35)), draw: |p, a| show(p, a, &TALE), sound,
    };
    #[derive(Clone, Copy, PartialEq)]
    enum Thing { Nothing, Pines, Castle, Keep, Domes, Pyramid, Palm, Light, Ship, Volcano, Mushrooms, Mill }
    use Thing::*;
    /// The three things of a land come up in this order: the one in the middle first.
    const ORDER: [usize; 3] = [1, 0, 2];
    const LANDS: [[Thing; 3]; 8] = [[Pines, Mill, Pines], [Keep, Castle, Keep], [Pyramid, Domes, Palm], [Light, Ship, Nothing], [Volcano, Volcano, Volcano], [Mushrooms, Mushrooms, Mushrooms], [Mill, Keep, Pines], [Palm, Light, Pyramid]];
    const GROUND: [C; 8] = [0x6E9A5A, 0x9CB8D0, 0xD8A24E, 0x4F8FB0, 0x7A4A4A, 0x8A6AA8, 0x5E9A8A, 0xC98A9A];
    /// Alone it has a whole little world, and two have two lands each.
    fn things(i: usize, n: usize) -> ([Thing; 3], C) {
        match (n, i) {
            (1, _) => ([Pines, Castle, Palm], GROUND[0]),
            (2, 0) => ([Pines, Castle, Volcano], GROUND[0]),
            (2, _) => ([Pyramid, Domes, Light], GROUND[2]),
            _ => (LANDS[i % 8], GROUND[i % 8]),
        }
    }
    fn turn(i: usize, n: usize) -> f64 {
        match n {
            1 => 1.95,
            2 => [1.9, 3.95][i.min(1)],
            _ => share(i, n, 1.9, 5.35),
        }
    }
    /// When thing `q` of Companion `i`'s land comes up.
    fn rises(i: usize, q: usize, n: usize) -> f64 {
        let nth = ORDER.iter().position(|o| *o == q).unwrap_or(0) as f64;
        match n {
            1 => 1.95 + q as f64 * 1.45,
            2 => turn(i, n) + nth * 0.6,
            // (the last land is quicker, and so are seven and eight: all of it is up before it waits for the sun)
            _ => turn(i, n) + nth * if i + 1 == n { 0.15 } else if n > 6 { 0.16 } else { 0.24 },
        }
    }
    /// What the bar goes up by: every land (or every thing, where there are few), and the sun.
    fn steps(n: usize) -> Vec<f64> {
        let mut l: Vec<f64> = match n {
            1 => (0..3).map(|q| rises(0, q, 1)).collect(),
            2 => (0..2).flat_map(|i| ORDER.map(|q| rises(i, q, 2))).collect(),
            _ => (0..n).map(|i| turn(i, n)).collect(),
        };
        l.push(SUN);
        l
    }
    /// How often Companion `i`'s crank has gone round.
    fn wound(t: f64, i: usize, n: usize) -> f64 {
        let own = match n {
            1 => (0..3).map(|q| step(t, rises(0, q, 1) - 0.75, rises(0, q, 1) + 0.25)).sum::<f64>() * 1.1,
            2 => (0..3).map(|q| step(t, rises(i, q, 2) - 0.65, rises(i, q, 2) + 0.2)).sum(),
            _ => step(t, turn(i, n) - 0.75, turn(i, n) + 0.6) * 2.0,
        };
        own + (t - SUN + 0.3).max(0.0) * 0.55 * step(t, SUN - 0.3, SUN + 0.6)
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: Notes = (0..20).flat_map(|i| {
            let ms = 800.0 + i as f64 * 500.0;
            [(ms, 1900.0, 1700.0, 25.0, 0.05, Square), (ms + 250.0, 1500.0, 1400.0, 25.0, 0.04, Square)]
        }).collect();
        let l = steps(many);
        let turns = &l[..l.len() - 1];
        for (i, a) in turns.iter().enumerate() {
            let (ms, up) = (a * 1000.0, [0.0, 2.0, 4.0, 7.0, 9.0, 11.0, 12.0, 14.0][i % 8]);
            // (fewer clicks where the next one comes sooner)
            let clicks = if turns.len() > 4 { 4 } else { 8 };
            s.extend((0..clicks).map(|k| (ms - k as f64 * 88.0 - 134.0, 500.0 + (clicks - 1 - k) as f64 * 25.0, 420.0, 35.0, 0.14, Square)));
            s.extend([(ms, 150.0, 70.0, 220.0, 0.26, Sine), (ms, 220.0, 420.0, 600.0, 0.07, Hiss)]);
            s.extend(tune(a + 0.12, &[523.0, 659.0, 784.0].map(|f| f * 2f64.powf(up / 12.0)), 0.12, 90.0, Square));
        }
        s.push((SUN * 1000.0, 130.0, 260.0, 850.0, 0.16, Sine));
        s.extend((0..8).map(|i| (BIRD.0 * 1000.0 + 100.0 + i as f64 * 230.0, 900.0, 600.0, 60.0, 0.07, Hiss)));
        for (i, ms) in [7600.0, 8100.0, 8700.0].into_iter().enumerate() {
            let up = i as f64 * 200.0;
            s.extend([(ms, 1568.0 + up, 2093.0 + up, 90.0, 0.09, Sine), (ms + 100.0, 2093.0, 1700.0, 80.0, 0.08, Sine)]);
        }
        put(b, s);
    }
    fn bird_x(t: f64, wide: f64) -> f64 {
        mix(-30.0, wide + 34.0, (t - BIRD.0) / (BIRD.1 - BIRD.0))
    }
    /// Where the sun is, over windows.
    fn sun_x(w: &World) -> f64 {
        if w.n == 1 { 66.0 } else if w.n == 7 { top_wide(w) - 80.0 } else { w.w - 80.0 }
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, many, x0) = (n.t, w.n, w.cells[i].0 + 40.0);
        let on = on(t, END);
        let mut e = placed(on, 40.0, 57.0, 0.48);
        let (tall, side) = (i % 2 == 0 && many > 1, if i % 2 == 1 { -1.0 } else { 1.0 });
        if !tall {
            e.y -= on * 5.0 * step(t, SUN, SUN + 0.5);
        }
        let turned = (wound(t, i, many) * TAU).sin();
        for q in (0..3).filter(|q| many < 3 || *q == 1) {
            let a = rises(i, q, many);
            look(&mut e, on, t, (a - 0.75, a - 0.1), side * 7.0, 3.0);
            let k = keys(t, &[(a, 0.0), (a + 0.2, 1.0), (a + 0.6, 1.0), (a + 0.85, 0.0)]);
            e.size *= 1.0 + 0.1 * k;
            e.y -= on * 8.0 * k;
            e.x += on * (k * if many > 2 { 0.0 } else { (q as f64 - 1.0) * 6.0 } + 1.6 * turned * hill(t, a - 0.75, a + 0.3));
        }
        for j in (0..many).filter(|j| *j != i) {
            let a = turn(j, many);
            if (a - turn(i, many)).abs() > 0.6 {
                let y = match (w.low(j), w.low(i)) {
                    (false, true) => -6.0,
                    (true, false) => 4.0,
                    _ => -2.0,
                };
                look(&mut e, on, t, (a - 0.1, a + 0.2), lim((w.cells[j].0 + 40.0 - x0) / 80.0, 1.0) * 7.0, y);
            }
        }
        let sun = if w.n == 7 && !w.chat { sun_x(w) } else { w.w - 80.0 };
        look(&mut e, on, t, (SUN - 0.05, SUN + 0.4), lim((sun - x0) / 60.0, 1.0) * 6.0, -7.0);
        let k = keys(t, &[(BIRD.0 + 0.1, 0.0), (BIRD.0 + 0.4, 1.0), (BIRD.1 - 0.4, 1.0), (BIRD.1 - 0.05, 0.0)]);
        e.x += on * k * 10.0 * lim((bird_x(t, w.w) - x0) / 60.0, 1.0);
        e.y -= on * 6.0 * k;
        e.blink(t, 1.05 + i as f64 * 0.05);
        e.blink(t, 6.2 + i as f64 * 0.05);
        e.blink(t, 9.35 + i as f64 * 0.03);
        if tall {
            e.joyful(t, 8.1 + i as f64 * 0.05, END - 0.35, 6.0);
        } else {
            e.joyful(t, 9.6 + i as f64 * 0.07, END - 0.35, 7.0);
        }
        e
    }

    // ---- the lands

    /// How far a land's edge goes in and out.
    fn coast(y: i32, i: usize, half: f64) -> f64 {
        half + 2.4 * ((y as f64 + 19.0) * 0.22 + i as f64 * 2.0).sin()
    }
    fn ground(c: C, i: usize, half: f64) -> Rc<Pic> {
        pic(&format!("land {c} {i} {half}"), 2 * half as i32 + 8, 50, (half + 4.0, 0.0), |x| {
            for y in 0..49 {
                let w = coast(y, i, half);
                for px in r(-w) as i32..w.ceil() as i32 {
                    let q = bay(px, y) / 16.0;
                    x.dot(px as f64, y as f64, if q > 0.8 { light(c, 0.25) } else if q < 0.15 { dark(c, 0.35) } else { c });
                }
                x.dot(-w, y as f64, light(c, 0.5));
                x.dot(w, y as f64, dark(c, 0.35));
            }
        })
    }
    /// The same, as it's drawn on the flat map: a compass, hills and water.
    fn etched(i: usize, half: f64) -> Rc<Pic> {
        const INK: C = 0x6E4A1A;
        pic(&format!("etched land {i} {half}"), 2 * half as i32 + 8, 50, (half + 4.0, 0.0), |x| {
            for y in 0..49 {
                let w = coast(y, i, half);
                x.dot(-w, y as f64, INK);
                x.dot(w, y as f64, INK);
                x.dot(-w + 1.0, y as f64, 0xF1DDB0);
            }
            x.ring_by(0.0, 12.0, (11.0, 5.5), 0x5E3E16, 1.0);
            x.ring_by(0.0, 12.0, (9.0, 4.5), 0xE9C878, 1.0);
            for q in 0..8 {
                let ((s, z), far) = ((q as f64 / 8.0 * TAU).sin_cos(), 11.0 * if q % 2 == 1 { 0.5 } else { 0.95 });
                x.line(0.0, 12.0, z * far, 12.0 + s * far * 0.5, if q % 2 == 1 { 0x8A5E24 } else { PALE_GOLD });
            }
            for side in [-1.0, 1.0] {
                for q in 0..3 {
                    let (px, y) = (side * (half * 0.45 + q as f64 * 6.0), 8.0 + (q % 2) as f64 * 7.0);
                    x.line(px - 3.0, y + 4.0, px, y, INK);
                    x.line(px, y, px + 3.0, y + 4.0, INK);
                }
            }
            for j in 0..2 {
                let mut q = 6.0 - half;
                while q < half - 6.0 {
                    x.dot(q, 27.0 + j as f64 * 6.0 + 1.6 * (q * 0.4 + j as f64).sin(), INK);
                    q += 2.0;
                }
            }
        })
    }
    /// A piece of the map on its rod, this high.
    fn lift(x: &mut Px, px: f64, y: f64, h: f64, rad: f64, c: C) {
        x.rect(px - 2.0, y - h, 4.0, h, dark(c, 0.45));
        x.rect(px - 2.0, y - h, 1.0, h, light(c, 0.4));
        for j in (0..h.ceil() as i32).step_by(3) {
            x.rect(px - 2.0, y - j as f64, 4.0, 1.0, 0x3A2410);
        }
        cog(x, px, y, rad, 9, 0.3, GOLD, 0.42, 0.2);
        for k in 0..3 {
            x.oval(px, y - h + k as f64, rad, rad * 0.38, if k > 0 { dark(c, 0.45) } else { light(c, 0.3) });
        }
        x.oval(px, y - h, rad - 1.0, rad * 0.33, c);
    }
    fn tower(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C, roof: C) {
        let t = tones(c);
        x.rect(px - w / 2.0 - 1.0, y - h, w + 2.0, h, t[0]);
        x.rect(px - w / 2.0, y - h, w, h, t[2]);
        x.rect(px - w / 2.0, y - h, w * 0.3, h, t[3]);
        x.rect(px + w * 0.2, y - h, w * 0.3, h, t[1]);
        for j in (4..).step_by(7).take_while(|j| (*j as f64) < h - 3.0) {
            x.rect(px - 1.0, y - h + j as f64, 2.0, 3.0, PALE_GOLD);
        }
        for j in 0..(w * 1.1).ceil() as i32 {
            let n = j as f64;
            x.rect(px - n * 0.5 - 0.5, y - h - w * 1.1 + n, n + 1.5, 1.0, if j % 3 == 2 { dark(roof, 0.3) } else { roof });
        }
    }
    fn pine(x: &mut Px, px: f64, y: f64, h: f64, c: C, snowy: bool) {
        for j in 0..h.ceil() as i32 {
            let (n, m) = (j as f64, j % 5);
            let w = (m as f64 + 1.5) * 0.5 + n * 0.27;
            x.rect(px - w, y - h + n, 2.0 * w, 1.0, if m == 4 { dark(c, 0.35) } else { c });
            if snowy && m < 2 {
                x.rect(px - w, y - h + n, w * 1.5, 1.0, 0xEAF4FF);
            }
        }
        x.rect(px - 1.0, y, 2.0, 3.0, 0x3A2A22);
    }
    /// One of the things, standing here, `k` of its size. `c`: the clock that sails, sails of mills, smoke and leaves go by.
    fn stand(x: &mut Px, what: Thing, px: f64, y: f64, k: f64, c: f64) {
        const WALLS: C = 0xC6D6E8;
        const SLATE: C = 0x4F78B8;
        match what {
            Nothing => {}
            Pines => {
                pine(x, px - 6.0, y, 17.0 * k, 0x3E7A46, false);
                pine(x, px + 1.0, y + 2.0, 22.0 * k, 0x2F6A3E, false);
                pine(x, px + 8.0, y + 1.0, 14.0 * k, 0x4E8E50, false);
            }
            Castle => {
                for (a, w, h) in [(-13.0, 8.0, 14.0), (13.0, 8.0, 16.0), (0.0, 11.0, 15.0)] {
                    tower(x, px + a * k, y + 1.0, w * k, h * k, WALLS, SLATE);
                }
            }
            Keep => {
                tower(x, px, y + 1.0, 9.0 * k, 20.0 * k, WALLS, SLATE);
                pine(x, px + 9.0 * k, y + 2.0, 10.0 * k, 0x6E94B0, true);
            }
            Domes => {
                for (a, rad, h) in [(-12.0, 5.0, 8.0), (12.0, 5.0, 10.0), (0.0, 8.0, 9.0)] {
                    let (q, b, rad) = (px + a * k, y - h * k, rad * k);
                    // (its pointed roof is behind the dome)
                    tower(x, q, y + 1.0, rad * 1.7, h * k, 0xF1D9A0, 0xF1D9A0);
                    x.disc(q, b, rad, 0xC9566B);
                    x.disc(q - 1.0, b - 1.0, rad * 0.5, 0xF08A8A);
                    x.rect(q, b - rad - 3.0, 1.0, 3.0, GOLD);
                }
            }
            Pyramid => {
                let h = 16.0 * k;
                for j in 0..h.ceil() as i32 {
                    let n = j as f64;
                    x.rect(px - n * 0.7, y - h + n, n * 0.7 + 1.0, 1.0, 0xFFE3A0);
                    x.rect(px + 1.0, y - h + n, n * 0.7, 1.0, if j % 4 == 3 { 0x8A5A24 } else { 0xB87E3A });
                }
            }
            Palm => {
                x.rect(px, y - 15.0 * k, 2.0 * k, 16.0 * k, 0x8A5A34);
                for (a, b) in [(-7.0, -12.0), (-5.0, -18.0), (1.0, -20.0), (8.0, -18.0), (9.0, -12.0)] {
                    x.line_by(px + 1.0, y - 15.0 * k, px + a * k + 1.3 * (c * 2.2 + a).sin(), y + b * k, 0x4E9A56, 2.0);
                }
                x.oval(px - 6.0, y, 3.0 * k, 1.4 * k, 0x4FB0C8);
            }
            Light => {
                tower(x, px, y + 1.0, 7.0 * k, 20.0 * k, 0xF1E6CC, 0xC9463F);
                x.glow(px, y - 20.0 * k, 11, PALE_GOLD, 0.7);
                x.line(px, y - 18.0 * k, px + 20.0 * k * (c * 1.3 + 2.9).cos(), y - 24.0 * k, PALE_GOLD);
            }
            Ship => {
                let (px, y) = (px + 2.0 * (c * 0.9).sin(), y + 1.3 * (c * 2.6).sin());
                let by = |l: [(f64, f64); 4]| l.map(|(a, b)| (a * k, b * k));
                x.rect(px - 1.0, y - 24.0 * k, 2.0, 24.0 * k, POST);
                x.plate(px, y, &by([(-17.0, -4.0), (18.0, -6.0), (12.0, 5.0), (-12.0, 5.0)]), &tones(0xA8642E));
                x.plate(px, y - 29.0 * k, &by([(2.0, 6.0), (15.0, 9.0), (14.0, 21.0), (2.0, 22.0)]), &tones(0xF1E6CC));
                x.plate(px, y - 29.0 * k, &by([(-2.0, 8.0), (-13.0, 11.0), (-12.0, 21.0), (-2.0, 22.0)]), &tones(0xE4D3B0));
            }
            Volcano => {
                let h = 21.0 * k;
                for j in 0..h.ceil() as i32 {
                    let n = j as f64;
                    let w = 4.0 * k + n * 0.62;
                    x.rect(px - w, y - h + n, 2.0 * w, 1.0, 0x5A3A44);
                    x.rect(px - w, y - h + n, w * 0.7, 1.0, 0x7E5560);
                    if n < h * 0.75 {
                        x.rect(px - 1.0 + 1.5 * (n * 0.7).sin(), y - h + n, 2.0, 1.0, 0xFF8A3A);
                    }
                }
                x.oval(px, y - h, 4.0 * k, 1.5, GOLD);
                flame(x, px, y - h, 2.0 + c, 1.2 * k);
                for i in 0..4 {
                    let q = (i as f64 + c * 1.6) % 4.0;
                    x.disc(px + 3.0 + q * 3.0 * k, y - h - 5.0 * k - q * 3.0 * k, (1.2 + q * 0.9) * if q > 3.0 { 4.0 - q + 0.3 } else { 1.0 }, 0x8A7480);
                }
            }
            Mushrooms => {
                for (a, h, rad, c) in [(0.0, 13.0, 8.0, 0xC9566B), (-10.0, 7.0, 5.0, 0x7FE0C8), (9.0, 8.0, 5.0, GOLD)] {
                    let (q, b, rad) = (px + a * k, y - h * k, rad * k);
                    x.rect(q - 1.5 * k, b, 3.0 * k, h * k, 0xF1E6CC);
                    for j in 0..(rad * 0.8).ceil() as i32 {
                        let n = j as f64;
                        let w = rad * (1.0 - (1.0 - n / (rad * 0.8)).powi(2)).sqrt();
                        x.rect(q - w, b - rad * 0.8 + n + 1.0, 2.0 * w, 1.0, if j < 2 { light(c, 0.4) } else { c });
                    }
                    x.rect(q - 2.0, b - rad * 0.4, 2.0, 2.0, PURE);
                    x.dot(q + 2.0, b - rad * 0.25, PURE);
                }
            }
            Mill => {
                tower(x, px, y + 1.0, 9.0 * k, 16.0 * k, 0xE8D8B0, 0x8A5A34);
                for i in 0..4 {
                    let (s, z) = (i as f64 * TAU / 4.0 + 0.5 + c * 1.5).sin_cos();
                    stroke(x, px, y - 15.0 * k, px + z * 12.0 * k, y - 15.0 * k + s * 12.0 * k, 0xF4F0E0, 2.4);
                }
                x.disc(px, y - 15.0 * k, 1.6, GOLD);
            }
        }
    }
    fn bird(x: &mut Px, px: f64, y: f64, s: f64, c: f64) {
        let w = (c * 12.0).sin();
        let by = |l: &[(f64, f64)]| l.iter().map(|(a, b)| (a * s, b * s)).collect::<Vec<_>>();
        x.plate(px - 1.0, y, &by(&[(0.0, 0.0), (-9.0, -1.0 - 7.0 * w), (-13.0, -1.0 - 8.0 * w), (-6.0, 3.0 - 2.0 * w), (1.0, 3.0)]), &tones(0xC99A4A));
        x.plate(px - 1.0, y, &by(&[(2.0, 0.0), (7.0, -1.0 - 7.0 * w), (4.0, -3.0 - 9.0 * w), (-2.0, -1.0)]), &tones(0xA87834));
        x.oval(px, y + s, 5.5 * s, 3.4 * s, 0x5E3E16);
        x.oval(px, y + s, 4.6 * s, 2.6 * s, 0xE9C878);
        x.disc(px + 6.0 * s, y - s, 2.8 * s, 0xFFD97A);
        x.rect(px + 8.0 * s, y - s, 4.0 * s, s, 0x8A5E24);
        x.rect(px + 6.0 * s, y - 2.0 * s, s, s, 0x1A1016);
        cog(x, px - s, y + s, 2.0 * s, 6, c * 5.0, 0xA87834, 1.0, 0.2);
    }

    // ---- all of it

    /// Where the map's far edge is, for a window with its top here.
    fn edge(w: &World, top: f64) -> f64 {
        if w.chat { w.h - 54.0 } else { top + 30.0 }
    }
    fn paint(n: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, many) = (n.t, n.c, w.n);
        let down = r(12.0 * (1.0 - step(t, 0.3, 1.3)));
        let rot = (0..many).map(|i| wound(t, i, many)).sum::<f64>() / many as f64 * if many < 3 { 1.0 } else { 1.4 } * 2.2;
        for row in 0..if w.two { 2 } else { 1 } {
            workshop(x, w, row, t, rot, down);
        }
        let flying = t > BIRD.0 && t < BIRD.1;
        if flying && w.chat {
            bird(x, bird_x(t, w.w), w.h * 0.16 + 5.0 * (t * 2.6).sin(), if many > 1 { 3.0 } else { 2.0 }, c);
        }
        for i in 0..many {
            x.with(|x| {
                if !w.chat {
                    x.only(w.cells[i].0, w.cells[i].1, 80.0, 80.0);
                } else if many > 1 {
                    x.only(w.cells[i].0, 0.0, 80.0, w.h);
                }
                country(x, w, i, t, c, down);
            });
        }
        if flying && !w.chat {
            bird(x, bird_x(t, w.w), 11.0 + 3.0 * (t * 2.6).sin(), 1.0, c);
        }
        for (i, (cx, cy)) in mid.iter().copied().enumerate() {
            let (a, b) = w.cells[i];
            for q in (0..3).filter(|q| many < 3 || *q == 1) {
                let apart = if many > 2 { 0.0 } else { (q as f64 - 1.0) * if w.chat && many == 1 { 50.0 } else { 27.0 } };
                f.burst(t, rises(i, q, many), (a + 40.0 + apart, edge(w, b) + 6.0), if many > 2 { 24 } else { 16 }, 44.0, &[GOLD, PALE_GOLD, things(i, many).1], 0.6, 50.0, (i * 17 + q) as f64);
            }
            at_home(x, w, i, |x| face(x, cx, cy, 31.0));
            at_home(f, w, i, |f| winder(f, (a, b), (cx, cy), i, t, wound(t, i, many), rot));
        }
        say(f, w, ("ALL WOUND UP", ["ALL", "WOUND UP"]), t, 9.5, 4.0, (0xFFF6D0, 0x3A2440));
        // (small where there's only a little room over its cap)
        let (y, p) = if many > 1 { (17.0, 2.0) } else { (28.0, 1.0) };
        number(n, f, top_wide(w) / 2.0, y, p, 9.5);
    }
    /// The dark workshop with its wheels, till the sun comes up in it; and the brass table the map is on.
    fn workshop(x: &mut Px, w: &World, row: i32, t: f64, rot: f64, down: f64) {
        const DARK: [C; 5] = [0x120C1C, 0x1A1226, 0x241830, 0x2E2038, 0x33243C];
        const DAY: [C; 5] = [0x2A3A6A, 0x5A5A90, 0xA0708E, 0xE09478, 0xFFD08A];
        let (wide, top, many) = (w.w, row as f64 * 80.0, w.n);
        let (hz, day) = (edge(w, top), step(t, SUN - 0.2, SUN + 1.1));
        x.with(|x| {
            x.only(0.0, top, wide, if w.chat { w.h } else { 80.0 });
            let h = (hz - top) / 5.0;
            for i in 0..5 {
                let (y, c) = (top + i as f64 * h, blend(DARK[i], DAY[i], day));
                x.rect(0.0, y, wide, h + 1.0 + down, c);
                if i > 0 {
                    for a in (i as i32 % 2..wide as i32 + 1).step_by(2) {
                        x.dot(a as f64, y - 1.0, c);
                    }
                }
            }
            let big = if !w.chat { 1.0 } else if many > 1 { 3.0 } else { 1.8 };
            for i in 0..(wide / (38.0 * big) + 1.0).ceil() as i32 {
                let (n, odd) = (i as f64, i % 2 == 1);
                let rad = r(if w.chat { 9.0 + (i % 3) as f64 * 4.0 } else { 8.0 + (i % 3) as f64 * 3.0 } * if big > 1.0 { big * 0.8 } else { 1.0 });
                cog(x, 12.0 + n * 41.0 * big, hz - if !w.chat { 24.0 } else { hz * if odd { 0.62 } else { 0.86 } }, rad, 9 + i % 4, n + if odd { -rot } else { rot }, blend(0x4A3428, 0x7A4A3E, day), 1.0, 0.3);
            }
            let up = over(cl((t - SUN) / 0.9));
            let spin = 0.3 + (t - SUN) * 0.5;
            if up > 0.0 && w.chat {
                let rad = if many > 1 { 34.0 } else { 20.0 };
                let (px, y) = (wide * if many > 1 { 0.5 } else { 0.72 }, mix(hz + rad, hz * if many > 1 { 0.36 } else { 0.3 }, up));
                halo(x, (px, y), rad * 2.0, PALE_GOLD, 0.6, up);
                cog(x, px, y, rad, 14, spin, 0xFFD97A, 1.0, 0.25);
                if y + rad < hz {
                    x.line_by(px, y + rad, px, hz, 0x8A5E24, 3.0);
                }
            } else if up > 0.0 && row == 0 && many != 5 {
                // (with five there's no window where it would be)
                let (px, y) = (sun_x(w), mix(hz + 10.0, top + 8.0, up));
                halo(x, (px, y), 18.0, PALE_GOLD, 0.6, up);
                cog(x, px, y, 7.0, 11, spin, 0xFFD97A, 1.0, 0.25);
            }
            let h = if w.chat { 60.0 } else { 52.0 };
            let table = pic(&format!("brass table {wide} {h}"), wide as i32, h as i32, (0.0, 0.0), |x| {
                for j in 0..h as i32 {
                    for i in 0..wide as i32 {
                        let v = (j as f64 / 50.0).min(1.0) + (bay(i, j) / 16.0 - 0.5) * 0.3 - if ((i + j * 2) % 67) as f64 / 67.0 < 0.12 { 0.35 } else { 0.0 };
                        x.dot(i as f64, j as f64, if v < 0.1 { 0xE9C878 } else if v < 0.45 { 0xC99A4A } else if v < 0.8 { 0xA87834 } else { 0x7E5624 });
                    }
                }
                x.rect(0.0, 0.0, wide, 1.0, PALE_GOLD);
                x.rect(0.0, 1.0, wide, 1.0, 0x5E3E16);
            });
            x.stamp(&table, 0.0, hz + down);
        });
    }
    /// Companion `i`'s land: flat on the map, and then its things come up out of it.
    fn country(x: &mut Px, w: &World, i: usize, t: f64, c: f64, down: f64) {
        let (many, (a, b)) = (w.n, w.cells[i]);
        let (hz, (what, co), alone) = (edge(w, b), things(i, many), w.chat && many == 1);
        let (half, mid) = (if alone { 68.0 } else { 34.0 }, a + 40.0);
        let first = (0..3).map(|q| rises(i, q, many)).fold(f64::MAX, f64::min);
        if t < first + 0.9 {
            x.stamp(&etched(i, half), mid, hz + 3.0 + down);
        }
        x.grow(&ground(co, i, half), mid, hz + 3.0, cl((t - first + 0.05) / 0.8), (0.0, 12.0), half * 1.35, PALE_GOLD);
        // how high each goes, and where it is
        let high = if !w.chat { [14.0, 5.0, 14.0] } else if many > 1 { [52.0, 86.0, 34.0] } else { [14.0, 34.0, 22.0] };
        let size = if w.chat { if many > 1 { 1.45 } else { 1.7 } } else if many == 1 { 0.95 } else { 1.0 };
        let across = if !w.chat { [-27.0, 0.0, 27.0] } else if many > 1 { [-24.0, 0.0, 25.0] } else { [-50.0, 0.0, 50.0] };
        let near = if w.chat { [14.0, 8.0, 16.0] } else { [18.0, 4.0, 18.0] };
        for q in ORDER {
            let (o, when) = (what[q], rises(i, q, many));
            let (u, px, y) = (over(cl((t - when) / 0.6)), mid + across[q], hz + near[q]);
            if o == Nothing || u <= 0.06 {
                continue;
            }
            if o == Ship {
                if w.chat {
                    lift(x, px, y + 6.0, ((high[1] - 6.0) * u).max(1.0), 17.0, 0x4F8FB0);
                    stand(x, Ship, px, y - high[1] * u + 4.0, 1.1, c);
                } else {
                    x.with(|x| {
                        x.only(a, b, 80.0, 34.0);
                        stand(x, Ship, px - 4.0, hz - 1.0 + (1.0 - u) * 28.0, 1.0, c);
                    });
                }
                continue;
            }
            let wide = if q == 1 { if alone { 26.0 } else { 18.0 } } else if alone { 18.0 } else { 12.0 };
            let own = if q == 1 { 1.0 } else if o == Volcano && many != 2 { 0.6 } else if o == Mushrooms { 0.7 } else { 1.0 };
            let k = size * own * (ease(cl((t - when - 0.08) / 0.6)) + 0.12 * hill(t, when + 0.45, when + 0.95)).max(0.08);
            let h = (high[q] * u).max(1.0);
            lift(x, px, y, h, wide * (0.4 + 0.6 * u).min(1.0), co);
            stand(x, o, px, y - h, k * if q != 1 && !w.chat && o != Pines { 0.95 } else { 1.0 }, c);
        }
        // the sea in front of the ship
        let sea = cl((t - first) / 0.7);
        if i % 8 == 3 && sea > 0.0 {
            for k in 0..4 {
                let row = k as f64;
                for q in 0..(72.0 * sea).ceil() as i32 {
                    let q = q as f64;
                    let p = (a + 4.0 + q) * 0.35 + row * 1.7 + if k % 2 == 1 { -c } else { c } * 2.4;
                    let y = hz + 3.0 + row * 4.0 + 1.8 * p.sin();
                    x.rect(a + 4.0 + q, y, 1.0, 4.0, [0xBFE6F8, 0x6FB8DA, 0x4F9CC8, 0x3A80AE][k]);
                    if p.sin() < -0.82 {
                        x.dot(a + 4.0 + q, y, PURE);
                    }
                }
            }
        }
        // it snows on the castle
        if (many == 1 || what[1] == Castle) && t > rises(i, 1, many) + 0.6 {
            let (top, fall) = if !w.chat { (b + 2.0, 32.0) } else { (hz - if many > 1 { 130.0 } else { 90.0 }, 60.0) };
            for q in 0..14 {
                let q = q as f64;
                x.dot(mid + (rnd(q + 3.0) - 0.5) * 46.0 + 2.0 * (c * 2.0 + q).sin(), top + (c * 0.35 + rnd(q)) % 1.0 * fall, PURE);
            }
        }
        for q in [0, 2] {
            x.steam(t, rises(i, q, many) + 0.02, (mid + across[q], hz + 16.0), (if q > 0 { 9.0 } else { -9.0 }, -6.0), 0.7, 6, [PLUG, 0xB9A98A], (i + q) as f64);
        }
    }
    /// Companion `i` with a wheel on its cap and a hand on its crank.
    fn winder(f: &mut Px, (left, top): (f64, f64), (cx, cy): (f64, f64), i: usize, t: f64, turned: f64, rot: f64) {
        let (co, side, n) = (CLOTHS[i * 3 % 8], if i % 2 == 1 { -1.0 } else { 1.0 }, i as f64);
        let (kx, ky) = (left + 40.0 + side * 29.0, top + 64.0 + r(30.0 * (1.0 - over(cl((t - 0.55) / 0.45)))));
        let (s, z) = (-1.2 + n * 1.1 + side * turned * TAU).sin_cos();
        let hand = (kx + z * 8.0, ky + s * 8.0);
        let held = step(t, 0.95, 1.3);
        f.stamp(&robe(dark(co, 0.1), 1.0), cx, cy + 11.0);
        f.stamp(&cap(co), cx, cy);
        cog(f, cx, cy - 12.0, 4.0, 8, n + rot * 1.5, GOLD, 1.0, 0.35);
        cog(f, kx, ky, 8.0, 10, n * 0.3 + side * turned * TAU, 0xE9B84A, 1.0, 0.3);
        f.line_by(kx, ky, hand.0, hand.1, 0x3A2410, 3.0);
        arm(f, cx + side * 15.0, cy + 20.0, mix(cx + side * 24.0, hand.0, held), mix(cy + 34.0, hand.1, held), co);
    }
}
pub use map::{SCENE as MAP, TALE as MAP_TALE};

#[cfg(test)]
mod tests {
    use super::super::tale::tests::{no_flicker, same_as_film, sound_and_whole};
    use super::*;
    #[test]
    fn tale_winter_throne() {
        same_as_film("W1", &THRONE_TALE);
        sound_and_whole(&THRONE, &THRONE_TALE);
        no_flicker(THRONE.name, &THRONE_TALE, THRONE.len);
    }
    #[test]
    fn tale_winter_dragon() {
        same_as_film("W2", &DRAGON_TALE);
        sound_and_whole(&DRAGON, &DRAGON_TALE);
        no_flicker(DRAGON.name, &DRAGON_TALE, DRAGON.len);
    }
    #[test]
    fn tale_winter_wall() {
        same_as_film("W5", &WALL_TALE);
        sound_and_whole(&WALL, &WALL_TALE);
        no_flicker(WALL.name, &WALL_TALE, WALL.len);
    }
    #[test]
    fn tale_winter_map() {
        same_as_film("W6", &MAP_TALE);
        sound_and_whole(&MAP, &MAP_TALE);
        no_flicker(MAP.name, &MAP_TALE, MAP.len);
    }
}
