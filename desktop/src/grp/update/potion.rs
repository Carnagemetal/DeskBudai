//! Potion Brew: a pot in the middle, and everyone else throws things in, from as far as the last window. It fills with the
//! update, then boils over. In a row; two or three of them have four things between them, more have one each.

use super::pen::{Al::*, *};
use super::small::{Small, bay};
use super::{At, Beat, PI, Scene, TAU, blink, hill, joyful};
use crate::grp::{ease, keys, mix};

const FLY: f32 = 0.72;
const BOIL: f32 = 6.45;
const POOF: f32 = 7.35;
/// How much longer it is than it was filmed: long enough that all's still now and then, where it may have to wait. What
/// comes after the last thing's in is timed as it was in the film.
const WAITS: f32 = 2.1;

pub const SCENE: Scene = Scene {
    name: "Potion Brew", cells: super::row, few: 2, many: 8, best: 3, len: 11.4 + WAITS, win: 8.55 + WAITS,
    gates, rest: 6.35 + WAITS, bar: (0.15, 7.9 + WAITS),
    label: "BREWING", lab: VIO, col: |t, n| brew(t, &tosses(n)), num: WHITE,
    script: |t, n| {
        let l = tosses(n);
        l.iter().map(|q| ease((t - q.at - q.fly + 0.02) / 0.62) / l.len() as f32).sum()
    },
    view, draw, sound,
};

/// When each thing is thrown, and which ones it can wait before: with the last one well in, and the next held up ready.
/// From six on there isn't the time to wait before each of them, so they come in twos and threes, about as close as they
/// were filmed. The last is always in by `rest`.
fn times(many: usize) -> (&'static [f32], &'static [usize]) {
    match many {
        0..=3 => (&[1.75, 3.65, 5.55, 7.45], &[0, 1, 2, 3]),
        4 => (&[1.75, 4.54, 7.33], &[0, 1, 2]),
        5 => (&[1.75, 3.61, 5.47, 7.33], &[0, 1, 2, 3]),
        6 => (&[1.75, 2.75, 4.38, 5.39, 7.14], &[0, 2, 4]),
        7 => (&[1.75, 2.42, 4.05, 4.72, 6.47, 7.14], &[0, 2, 4]),
        _ => (&[1.75, 2.19, 3.82, 4.27, 4.71, 6.57, 7.02], &[0, 2, 5]),
    }
}
fn gates(many: usize) -> Vec<(u8, f32)> {
    let (at, stops) = times(many);
    stops.iter().map(|i| (5 + (100.0 * *i as f32 / at.len() as f32).round() as u8, at[*i] - 0.55)).collect()
}
/// Along from the first of them to the pot, and there it stays: what's thrown comes in from outside. Then to the words.
fn view(t: f32, many: usize) -> f32 {
    let pot = (many / 2) as f32;
    keys(t, &[(0.2, 0.0), (1.6, pot), (POOF + WAITS, pot), (POOF + WAITS + 1.0, (many as f32 - 1.0) / 2.0)])
}

struct Thing {
    rows: &'static [&'static str],
    pal: &'static [(char, C)],
    brew: C,
}
const THINGS: [Thing; 7] = [
    Thing { rows: &["...aaa...", "...aba...", "...aba...", "aaaabaaaa", "abbbbbbba", "aaaabaaaa", "...aba...", "...aba...", "...aaa..."], pal: &[('a', 0x2A9C8B), ('b', TEAL)], brew: 0x35CDB6 },
    Thing { rows: &["....aa....", ".a.aaaa.a.", ".aaabbaaa.", "..ab..ba..", "aab....baa", "aab....baa", "..ab..ba..", ".aaabbaaa.", ".a.aaaa.a.", "....aa...."], pal: &[('a', 0xC9CEDB), ('b', 0x75798A)], brew: 0x5B8CFF },
    Thing { rows: &[".d......d.", "..d....d..", "..dddddd..", "d.aabbaa.d", ".daabbaad.", "..aabbaa..", "ddacbbcadd", "..aabbaa..", ".dacbbcad.", "d..aaaa..d"], pal: &[('a', 0xE2483D), ('b', 0x7D1F2B), ('c', 0xFFD9C9), ('d', 0x6B6F80)], brew: 0xC05CF0 },
    Thing { rows: &[".....a.....", ".....a.....", "....aba....", "....aba....", "aaaabbbaaaa", ".aabbbbbaa.", "..abbbbba..", "..abbabba..", ".abba.abba.", ".aa.....aa."], pal: &[('a', GOLD), ('b', 0xFFE9A8)], brew: GOLD },
    Thing { rows: &[".aa..aa.", "abbaabba", "abbbbbba", "abbbbbba", ".abbbba.", "..abba..", "...aa..."], pal: &[('a', 0xB5437E), ('b', 0xFF8FB8)], brew: 0xFF6FA8 },
    Thing { rows: &["......aa", "...aaaba", "..abbba.", ".ababba.", ".abbba..", "aabaa...", "ca......", "c......."], pal: &[('a', 0x2F8F4E), ('b', 0x8BE08A), ('c', 0x8A6A3A)], brew: 0x5FCB6B },
    Thing { rows: &["...aaaa...", "..abbaaa..", ".aaaaabba.", "aabbaabbaa", "aabbaaaaaa", "...cccc...", "...cccc...", "..cccccc.."], pal: &[('a', 0xE8662F), ('b', 0xFFF1D8), ('c', 0xE3D2B4)], brew: 0xFF8A3C },
];
/// One thing on its way: which it is, when it's thrown, by whom, from which side of the pot, how long it flies and how high.
struct Toss {
    what: &'static Thing,
    at: f32,
    by: usize,
    side: f32,
    fly: f32,
    up: f32,
}
/// Who throws, nearest the pot first, left and right in turn: the `i`th of them.
fn thrower(i: usize, many: usize) -> usize {
    let (pot, d) = (many / 2, i / 2 + 1);
    // (with an even number there's one more on the left, and it's the last)
    if i % 2 == 0 { pot.saturating_sub(d) } else { pot + d }
}
fn tosses(many: usize) -> Vec<Toss> {
    let (at, pot) = (times(many).0, many / 2);
    let which: &[usize] = match at.len() {
        3 => &[0, 1, 3],
        4 => &[0, 1, 2, 3],
        5 => &[0, 1, 2, 4, 3],
        6 => &[0, 1, 2, 4, 5, 3],
        _ => &[0, 1, 2, 4, 5, 6, 3],
    };
    at.iter().zip(which).enumerate().map(|(i, (at, k))| {
        let by = thrower(i % many.saturating_sub(1).max(1), many);
        let far = by.abs_diff(pot) as f32 - 1.0;
        Toss { what: &THINGS[*k], at: *at, by, side: if by < pot { -1.0 } else { 1.0 }, fly: FLY * (1.0 + 0.16 * far), up: 1.0 + 0.18 * far }
    }).collect()
}
/// The colour of what's in the pot.
fn brew(t: f32, l: &[Toss]) -> C {
    l.iter().fold(0x4C7A5C, |c, q| blend(c, q.what.brew, ease((t - q.at - q.fly) / 0.35)))
}

fn hat(x: &mut Small, cx: f32, y: f32, main: C, band: C, tilt: f32) {
    for j in 0..23 {
        let n = j as f32;
        let w = 2.0 + n * 0.62;
        let lean = (tilt * (1.0 - n / 23.0).powi(2) * 9.0).round();
        let (left, wide, y) = ((cx - w / 2.0 + lean).round(), w.round().max(2.0), y - 23.0 + n);
        let dark = (wide * 0.28).round().max(1.0);
        x.rect(left, y, wide, 1.0, main);
        x.rect(left + wide - dark, y, dark, 1.0, blend(main, 0, 0.3));
        if j > 17 {
            x.rect(left, y, wide, 1.0, band);
        }
    }
    x.rect(cx - 2.0, y - 6.0, 4.0, 4.0, 0xFFE9A8);
    x.rect(cx - 1.0, y - 5.0, 2.0, 2.0, band);
    x.rect(cx - 17.0, y, 34.0, 2.0, main);
    x.rect(cx - 14.0, y + 2.0, 28.0, 1.0, blend(main, 0, 0.35));
    for (a, b) in [(-3.0, -13.0), (3.0, -9.0), (0.0, -17.0)] {
        x.rect(cx + a + tilt * 3.0, y + b, 1.0, 1.0, 0xFFE9A8);
    }
}
/// The pot's mouth and how deep it is.
const GY: f32 = 44.0;
const GH: i32 = 27;
/// Half how wide it is, `j` rows below its mouth.
fn half(j: f32) -> f32 {
    let u = (j + 0.5) / GH as f32;
    25.0 * (1.0 - ((u - 0.4).abs() / 0.72).powf(2.6)).max(0.0).sqrt()
}
fn cauldron(x: &mut Small, gx: f32, col: C, (t, tc): (f32, f32), p: f32, lift: f32) {
    let (dark, light) = (blend(col, 0, 0.35), blend(col, PURE, 0.45));
    let boil = ease((t - WAITS - BOIL) / (POOF - 0.1 - BOIL));
    let (y0, mid) = (GY + lift, gx + if boil > 0.0 { ((t * 46.0).sin() * 1.4 * boil).round() } else { 0.0 });
    let gh = GH as f32;
    for i in -19..19 {
        let n = i as f32;
        let h = (4.0 + 3.0 * (tc * 9.0 + n * 1.7).sin() + 2.4 * (tc * 14.0 + n * 0.8).sin()) * (0.75 + 0.5 * p) * (1.0 - n.abs() / 26.0);
        let mut j = 0.0;
        while j < h {
            x.rect(gx + n, 76.0 + lift - j, 1.0, 1.0, if j < h * 0.35 { 0xFFE08A } else if j < h * 0.7 { 0xFF9A3C } else { 0xD9482B });
            j += 1.0;
        }
    }
    for i in -3..=3 {
        x.rect(gx + i as f32 * 6.0 - 3.0, 76.0 + lift, 6.0, 2.0, if i % 2 != 0 { 0x5A3A26 } else { 0x472C1C });
    }
    for j in 0..GH {
        let w = half(j as f32).round();
        x.rect(mid - w, y0 + j as f32, 2.0 * w, 1.0, 0x171426);
    }
    let level = gh - 2.0 - p * (gh - 5.0) - 1.5;
    for j in 0..GH - 1 {
        let (y, w) = (j as f32, half(j as f32).round() as i32 - 2);
        for i in -w..w.max(-w) {
            let n = i as f32;
            let top = level + (tc * 4.0 + n * 0.35).sin() * 0.9 + (tc * 2.6 - n * 0.21).sin() * 0.7;
            if y >= top {
                x.rect(mid + n, y0 + y, 1.0, 1.0, if y - top < 1.4 { light } else if j > GH - 7 || n > w as f32 * 0.55 { dark } else { col });
            }
        }
    }
    for i in 0..9 {
        let n = i as f32;
        let u = (tc * (0.55 + 0.3 * rnd(n)) + rnd(n + 20.0)).fract();
        let deep = gh - 4.0 - level;
        let y = gh - 4.0 - u * deep;
        if deep >= 4.0 && y > level + 1.5 {
            x.ring(mid + (rnd(n + 5.0) - 0.5) * 1.7 * (half(y) - 5.0), y0 + y, 1.0 + (i % 3) as f32 * 0.6, light);
        }
    }
    // iron: rim, ribs, feet, and a shine down the glass
    for j in 0..GH {
        let (y, w) = (y0 + j as f32, half(j as f32).round());
        x.rect(mid - w - 1.0, y, 2.0, 1.0, 0x4D5164);
        x.rect(mid + w - 1.0, y, 2.0, 1.0, 0x33364A);
    }
    x.rect(mid - 15.0, y0 + gh - 1.0, 30.0, 2.0, 0x33364A);
    x.rect(mid - 15.0, y0 + gh, 4.0, 4.0, 0x4D5164);
    x.rect(mid + 11.0, y0 + gh, 4.0, 4.0, 0x33364A);
    for j in 6..16 {
        x.rect(mid - half(j as f32).round() + 3.0, y0 + j as f32, 1.0, 1.0, blend(col, PURE, 0.66));
    }
    x.rect(mid - 25.0, y0 - 3.0, 50.0, 4.0, 0x4D5164);
    x.rect(mid - 25.0, y0 - 3.0, 50.0, 1.0, 0x8A90A8);
    x.rect(mid - 27.0, y0 - 2.0, 2.0, 2.0, 0x4D5164);
    x.rect(mid + 25.0, y0 - 2.0, 2.0, 2.0, 0x33364A);
    // over the edge
    let foam = ease((t - WAITS - BOIL) / (POOF - BOIL));
    if foam > 0.0 {
        for i in -8..=8 {
            let n = i as f32;
            x.disc(mid + n * 3.0, y0 - 4.0 - foam * (5.0 - n.abs() * 0.35) - 1.2 * (t * 11.0 + n * 2.0).sin(), 2.2 + foam * 1.6, if i % 2 != 0 { col } else { light });
        }
        for (a, l, d) in [(-21.0, 17.0, 0.0), (-11.0, 11.0, 0.15), (-2.0, 20.0, 0.05), (8.0, 13.0, 0.2), (19.0, 19.0, 0.1)] {
            let q = ease((foam - d) / (1.0 - d)) * l;
            x.rect(mid + a, y0 - 3.0, 4.0, q + 2.0, col);
            x.disc(mid + a + 1.5, y0 - 1.0 + q, 2.3, light);
        }
    }
}
fn wall(x: &mut Small, wide: f32) {
    x.rect(0.0, 0.0, wide, 80.0, 0x15112A);
    for r in 0..10 {
        for c in x.across().start / 16 - 1..x.across().end / 16 + 1 {
            let k = rnd((r * 31 + c * 7) as f32);
            x.rect(c as f32 * 16.0 + (r % 2) as f32 * 8.0, r as f32 * 7.0, 15.0, 6.0, if k < 0.18 { 0x241D45 } else if k < 0.6 { 0x1D1838 } else { 0x191532 });
        }
    }
    x.rect(0.0, 67.0, wide, 13.0, 0x2B1D2E);
    for i in 0..(wide / 12.0) as i32 {
        x.rect(i as f32 * 12.0 + (i % 2) as f32 * 3.0, 67.0, 1.0, 13.0, 0x1D1320);
    }
    x.rect(0.0, 67.0, wide, 1.0, 0x4A3247);
}
fn shelf(x: &mut Small, left: f32, y: f32, seed: f32) {
    x.rect(left, y, 26.0, 2.0, 0x6B4730);
    x.rect(left, y + 2.0, 26.0, 1.0, 0x3E281C);
    for (i, c) in [TEAL, 0xFF9E8C, VIO, GOLD].into_iter().enumerate() {
        let (h, q) = (4.0 + (rnd(seed + i as f32) * 3.0).floor(), left + 2.0 + i as f32 * 6.0);
        x.rect(q, y - h, 4.0, h, 0x3C4060);
        x.rect(q, y - h + 2.0, 4.0, h - 2.0, c);
        x.rect(q + 1.0, y - h - 2.0, 2.0, 2.0, 0x8A90A8);
        x.rect(q, y - h + 2.0, 1.0, 1.0, PURE);
    }
}
fn candle(x: &mut Small, at: f32, y: f32, c: f32) {
    x.rect(at - 1.0, y, 3.0, 6.0, 0xEFE6D2);
    x.rect(at - 3.0, y + 6.0, 7.0, 1.0, 0x8A6A3A);
    let f = if (c * 13.0 + at).sin() > 0.2 { 1.0 } else { 0.0 };
    x.rect(at, y - 4.0 - f, 1.0, 3.0 + f, 0xFFE08A);
    x.rect(at - 1.0, y - 2.0, 3.0, 1.0, 0xFF9A3C);
}
/// What hangs on the wall further out: a moon window, herbs, a spell book, an owl, a broom.
fn nook(x: &mut Small, l: f32, which: usize, c: f32) {
    match which {
        0 => {
            x.disc(l + 13.0, 16.0, 12.0, 0x4A3247);
            x.disc(l + 13.0, 16.0, 10.0, 0x0D1330);
            x.disc(l + 15.0, 14.0, 5.0, 0xFFE9A8);
            x.disc(l + 18.0, 12.0, 4.4, 0x0D1330);
            x.rect(l + 13.0, 6.0, 1.0, 21.0, 0x4A3247);
            x.rect(l + 3.0, 16.0, 21.0, 1.0, 0x4A3247);
            for (i, (a, b)) in [(6.0, 11.0), (8.0, 21.0), (19.0, 22.0)].into_iter().enumerate() {
                if (c * 2.0 + i as f32 * 2.0).sin() > -0.5 {
                    x.rect(l + a, b, 1.0, 1.0, PURE);
                }
            }
        }
        1 => {
            x.rect(l, 4.0, 28.0, 1.0, 0x6B4730);
            for (i, col) in [0x5FA86B, 0xB07CC6, 0x8FBF5A, 0xD98A5A].into_iter().enumerate() {
                let (q, sway) = (l + 3.0 + i as f32 * 7.0, ((c * 1.3 + i as f32).sin() * 0.7).round());
                x.rect(q, 5.0, 1.0, 5.0, 0x8A6A3A);
                for j in 0..8 {
                    let odd = (j % 2) as f32;
                    x.rect(q - 1.5 + if j > 3 { sway } else { 0.0 } - odd, 9.0 + j as f32, 3.0 + odd, 1.0, if j % 3 == 2 { blend(col, 0, 0.3) } else { col });
                }
            }
        }
        2 => {
            x.rect(l + 2.0, 20.0, 24.0, 2.0, 0x6B4730);
            x.rect(l + 3.0, 9.0, 11.0, 11.0, 0xEFE6D2);
            x.rect(l + 14.0, 9.0, 11.0, 11.0, 0xE0D4B8);
            x.rect(l + 13.0, 8.0, 2.0, 12.0, 0x7C4DDB);
            x.rect(l + 2.0, 19.0, 24.0, 1.0, 0x7C4DDB);
            for i in 0..4 {
                let (y, odd) = (11.0 + i as f32 * 2.0, (i % 2) as f32);
                x.rect(l + 5.0, y, 7.0 - odd * 2.0, 1.0, 0x8A7A9A);
                x.rect(l + 16.0, y, 4.0 + odd * 3.0, 1.0, 0x8A7A9A);
            }
        }
        3 => {
            x.rect(l + 2.0, 23.0, 22.0, 2.0, 0x6B4730);
            x.disc(l + 13.0, 15.0, 7.0, 0x7A5A42);
            x.disc(l + 13.0, 18.0, 4.5, 0xC9A27A);
            let (shut, look) = ((c * 0.4).fract() < 0.06, ((c * 0.8).sin() * 0.8).round());
            for s in [-1.0, 1.0] {
                x.disc(l + 13.0 + s * 3.0, 11.0, 2.6, 0xFFE9A8);
                x.rect(l + 13.0 + s * 3.0 + look, if shut { 11.0 } else { 10.0 }, 1.0, if shut { 1.0 } else { 2.0 }, 0x1A1016);
                x.rect(l + 13.0 + s * 6.0 - if s > 0.0 { 0.0 } else { 1.0 }, 6.0, 2.0, 3.0, 0x7A5A42);
            }
            x.rect(l + 13.0, 13.0, 1.0, 2.0, 0xFF9A3C);
            for s in [-1.0, 1.0] {
                x.rect(l + 13.0 + s * 2.0, 22.0, 2.0, 1.0, 0xFF9A3C);
            }
        }
        _ => {
            for i in 0..22 {
                x.rect(l + 4.0 + i as f32 * 0.8, 26.0 - i as f32, 2.0, 1.0, 0x8A6A3A);
            }
            for i in 0..8 {
                let n = i as f32;
                x.rect(l - 1.0 + n * 0.4, 25.0 + n * 0.8, 7.0 - n * 0.3, 1.0, if i % 2 == 1 { 0xD9A441 } else { 0xB8862E });
            }
            x.rect(l + 3.0, 24.0, 4.0, 2.0, 0xA5303F);
        }
    }
}

fn draw(p: &mut Pen, a: &At) {
    let (t, tc, k, c) = (a.t, a.c, a.k, a.i);
    // as filmed, once everything's in
    let s = t - WAITS;
    let late = |l: &[(f32, f32)]| keys(s, l);
    let scene = if t < 3.0 { ease((t - 0.2) / 0.6) } else { late(&[(10.35, 1.0), (10.95, 0.0)]) };
    let after = s > POOF + 0.5;
    let many = a.who.len();
    let (wide, pot) = (many as f32 * 80.0, many / 2);
    let gx = pot as f32 * 80.0 + 40.0;
    // how much wider it is than for three
    let more = (many as f32 / 3.0).max(1.0);
    let puffs = (46.0 * many as f32 / 3.0).round() as usize;
    let l = tosses(many);
    let (Some(mut b), Some(mut f)) = (Small::new(c), Small::new(c)) else { return };
    let col = brew(t, &l);
    if scene > 0.0 && !after {
        wall(&mut b, wide);
        for i in 0..many.saturating_sub(1) {
            let h = thrower(i, many);
            let left = h as f32 * 80.0 + if h < pot { 4.0 } else { 50.0 };
            match i {
                0 => shelf(&mut b, left, 18.0, 1.0),
                1 => shelf(&mut b, left, 18.0, 5.0),
                _ => nook(&mut b, left, i - 2, tc),
            }
        }
        candle(&mut b, gx - 32.0, 24.0, tc);
        candle(&mut b, gx + 32.0, 24.0, tc);
        // the glow of the brew on the wall
        let far = blend(0x1D1838, col, 0.42);
        for j in 0..67 {
            for i in b.across().filter(|i| (gx as i32 - 50..gx as i32 + 50).contains(i)) {
                let (x, y) = ((i as f32 - gx) / 1.25, j as f32 - 46.0);
                let d = (x * x + y * y).sqrt() / (24.0 + 20.0 * k);
                if d < 1.0 && bay(i, j) < (1.0 - d) * (0.25 + 0.5 * k) {
                    b.dot(i, j, far);
                }
            }
        }
        cauldron(&mut b, gx, col, (t, tc), k, (40.0 * (1.0 - ease((t - 0.3) / 0.6))).round());
        // bubbles set off from the pot and wander into the other windows, more and more of them
        if s < POOF + 0.45 && t > 2.4 {
            for i in 0..(52.0 * more).round() as i32 {
                let n = i as f32;
                let life = 2.5 + rnd(n) * 1.2;
                let u = ((tc + n * 0.41) / (life * 1.6)).fract() * 1.6;
                if u >= 1.0 || rnd(n + 40.0) > 0.25 + k {
                    continue;
                }
                let side = if i % 2 == 1 { 1.0 } else { -1.0 };
                let room = if side < 0.0 { gx } else { wide - gx } - 26.0;
                let x = gx + side * (6.0 + (18.0 + room * rnd(n + 8.0)) * (1.0 - (1.0 - u).powf(1.8)));
                let y = GY - 5.0 - 34.0 * (u * 1.5).sin() * (0.45 + 0.6 * rnd(n + 2.0)) + 2.0 * (tc * 3.0 + n).sin() + 18.0 * u * rnd(n + 7.0);
                let r = 1.4 + (i % 4) as f32 * 0.7;
                b.ring(x, y, (r + 0.4) * ease((t - 2.4) / 0.5).max(0.3), blend(col, PURE, 0.35));
                if r > 2.0 {
                    b.rect(x - 1.0, y - 1.0, 1.0, 1.0, PURE);
                }
            }
        }
    } else if scene > 0.0 {
        b.rect(0.0, 0.0, wide, 80.0, 0x120E26);
        for j in 0..80 {
            for i in b.across() {
                let w = (j as f32 - 26.0) / 60.0 + 0.10 * (i as f32 * 0.05 + t).sin() + 0.05 * (i as f32 * 0.11 - t * 1.4).sin();
                if bay(i, j) < w {
                    b.dot(i, j, if j > 58 { 0x3B2A78 } else { 0x281D55 });
                }
            }
        }
        for i in 0..puffs {
            let n = i as f32;
            let v = t * (0.32 + 0.25 * rnd(n)) + rnd(n + 9.0);
            let z = (3.0 * (PI * v.fract()).sin()).round();
            if z > 0.0 {
                b.spark(rnd(n + 30.0 + v.floor() * 7.0) * (wide - 2.0), 4.0 + rnd(n + 70.0 + v.floor() * 5.0) * 48.0, z - 1.0, [GOLD, TEAL, VIO, PURE][i % 4]);
            }
        }
    }
    let crew: Vec<Eye2> = (0..many).map(|c| pose(c, t, many, &l)).collect();
    if scene > 0.0 {
        // hats: on their heads from the start; after the poof all of them have one, in gold
        for (n, e) in crew.iter().enumerate() {
            let (rank, side) = (rank(n, many), away(n, pot));
            let y = if !after {
                if n == pot {
                    continue;
                }
                mix(-6.0, (107.5 + e.y - 39.0 * e.size) / 3.125 + 1.0, ease((t - 0.45) / 0.45))
            } else {
                (107.5 + e.y - 39.0 * e.size * (1.0 - 0.62 * e.joy)) / 3.125 - 1.0
            };
            let main = if after { [0x7C4DDB, 0xD79A1E, 0x2A9C8B, 0xC2467A, 0x3E7BD6, 0xC9592E, 0x5C8F3A, 0x8A4BC0][rank % 8] } else { [0x3E7BD6, 0, 0xB5437E, 0x3F8F4E, 0x7C4DDB, 0xC9592E, 0x2A9C8B, 0xA5303F][rank % 8] };
            let tilt = if after { if n == pot { 0.5 } else { side * 0.8 } } else { -side * 0.9 + side * 0.15 * (tc * 2.2).sin() };
            hat(&mut f, n as f32 * 80.0 + 40.0 + e.x / 3.125, y.round(), main, if after { 0xFFE9A8 } else { GOLD }, tilt);
        }
        if !after {
            // (when it's busier the splashes are quicker, so that none hangs in the air while it waits)
            let splash = if many > 5 { 0.34 } else { 0.6 };
            for (i, q) in l.iter().enumerate() {
                throw(&mut f, gx, q, (i, splash), (t, tc), &crew);
            }
        }
        // poof
        let cloud = |i: usize| {
            let n = i as f32;
            let x = 6.0 + n / (puffs as f32 - 1.0) * (wide - 12.0);
            let far = (x - gx).abs() / (gx.max(wide - gx) - 2.0);
            let r = (20.0 + rnd(n + 9.0) * 6.0) * ease((s - POOF - far * 0.33 - rnd(n) * 0.05) / 0.3) * (1.0 - ease((s - 7.98 - rnd(n + 60.0) * 0.35 - 0.12 * far) / 0.55));
            (x, 8.0 + ((i * 37) % 46) as f32 / 45.0 * 64.0 - 9.0 * ease((s - POOF - far * 0.33) / 1.3), r)
        };
        for (n, (dx, dy, tint)) in [(0.0, 2.0, 0x8F7BD0), (0.0, 0.0, 0xCDBEF5), (-2.0, -3.0, 0xF2ECFF)].into_iter().enumerate() {
            for i in 0..puffs {
                let (x, y, r) = cloud(i);
                if r > 1.0 && (x - c as f32 * 80.0 - 40.0).abs() < 75.0 {
                    f.disc(x + dx, y + dy, r - n as f32 * 2.6, tint);
                }
            }
        }
        if s > POOF && s < POOF + 1.5 {
            for i in 0..20 * many {
                let n = i as f32;
                let u = (s - POOF) / (0.8 + 0.6 * rnd(n));
                if u < 1.0 {
                    let ((sn, cs), d) = ((rnd(n + 4.0) * TAU).sin_cos(), 130.0 * more * (1.0 - (1.0 - u).powi(2)) * rnd(n + 8.0));
                    f.spark(gx + cs * d, 36.0 + sn * d * 0.42 + 12.0 * u * u, if u < 0.6 { 1.0 } else { 0.0 }, [GOLD, TEAL, PURE, VIO][i % 4]);
                }
            }
        }
        b.thin(scene);
        f.thin(scene);
    }
    b.show(p);
    a.eyes(p, c, crew[c]);
    f.show(p);
    // ---- the words
    let out = ease((s - 10.3) / 0.4);
    if s > 8.55 && out < 1.0 {
        p.shift(c as f32 * -250.0, 0.0);
        p.al = 1.0 - out;
        let hop = |i: usize| {
            let v = s - 8.55 - i as f32 * 0.035;
            if v < 0.0 { 400.0 } else { 26.0 * (1.0 - ease(v / 0.22)) - 8.0 * hill(v, 0.16, 0.5) }
        };
        let mid = many as f32 * 125.0;
        for (word, y, from, col) in [("SPELL COMPLETE", 166.0, 0, GOLD), (a.to, 206.0, 9, WHITE)] {
            for (d, c) in [(3.0, 0x1A1036), (0.0, col)] {
                p.word_by(word, mid + d, y + d, 6.25, Mid, |_| c, |i| hop(i + from));
            }
        }
        p.al = 1.0;
    }
}
/// Which side of the pot it's on.
fn away(c: usize, pot: usize) -> f32 {
    if c == pot { 0.0 } else if c < pot { -1.0 } else { 1.0 }
}
/// Its hats and when it moves go by this: the pot's own is 1, the others in the order they throw.
fn rank(c: usize, many: usize) -> usize {
    match (0..many).position(|i| thrower(i, many) == c) {
        _ if c == many / 2 => 1,
        None | Some(0) => 0,
        Some(i) => i + 1,
    }
}
fn pose(c: usize, t: f32, many: usize, l: &[Toss]) -> Eye2 {
    let (side, rank) = (away(c, many / 2), rank(c, many) as f32);
    let s = t - WAITS;
    let mut e = REST;
    let small = if t < 3.0 { ease((t - 0.25) / 0.55) } else { keys(s, &[(POOF + 0.2, 1.0), (POOF + 0.5, 0.0)]) };
    let fright = keys(s, &[(BOIL + 0.1, 0.0), (BOIL + 0.4, 1.0), (POOF, 1.0), (POOF + 0.2, 0.0)]);
    if side == 0.0 {
        e.size = 1.0 - 0.3 * small;
        e.y = -47.0 * small;
        for q in l {
            e.x += q.side * 13.0 * hill(t, q.at - 0.25, q.at + q.fly);
            e.y += 6.0 * hill(t, q.at + q.fly - 0.1, q.at + q.fly + 0.5);
        }
        e.size *= 1.0 + 0.16 * fright;
        e.y -= 3.0 * fright;
        e.x += 1.6 * fright * (t * 38.0).sin();
    } else {
        e.size = 1.0 - 0.2 * small;
        e.y = 24.0 * small;
        let (mut wind, mut flick) = (0.0, 0.0);
        for q in l {
            let (a, land) = (q.at, q.at + q.fly);
            if q.by == c {
                wind += keys(t, &[(a - 0.5, 0.0), (a - 0.16, 1.0), (a - 0.04, 1.0), (a + 0.1, 0.0)]);
                flick += hill(t, a - 0.08, a + 0.42);
                e.joy = e.joy.max(keys(t, &[(land - 0.02, 0.0), (land + 0.15, 1.0), (land + 0.35, 1.0), (land + 0.7, 0.0)]));
            } else {
                // (a smaller hop for each when there's more to hop for)
                e.y -= 5.0 * (4.0 / l.len() as f32).min(1.0) * hill(t, a + 0.1, land + 0.3);
            }
        }
        e.x = -side * 10.0 * small + side * 15.0 * wind - side * 17.0 * flick;
        e.roll = side * 0.06 * wind - side * 0.07 * flick;
        e.y += 4.0 * wind - 7.0 * flick;
        e.x += side * 16.0 * fright;
        e.size *= 1.0 + 0.12 * fright;
    }
    if t < 1.5 {
        // (all of them open again by the first wait)
        blink(&mut e, t, 0.85 + rank % 3.0 * 0.07);
    }
    joyful(&mut e, s, 8.45 + rank * 0.09, 10.5, 16.0);
    e.y -= 2.0 * keys(s, &[(8.0, 0.0), (8.4, 1.0), (10.4, 1.0), (10.9, 0.0)]);
    e
}
fn throw(f: &mut Small, gx: f32, q: &Toss, (i, splash): (usize, f32), (t, tc): (f32, f32), crew: &[Eye2]) {
    let (from, s, w) = (q.at, q.side, q.what);
    let Some(e) = crew.get(q.by) else { return };
    let u = (t - from) / q.fly;
    let hw = w.rows[0].len() as f32 / 2.0;
    let x0 = q.by as f32 * 80.0 + 40.0 - s * 17.0 + e.x / 3.125;
    let (y0, bob) = (68.0, (tc * 4.0 + i as f32).sin());
    if t > from - 0.95 && u < 0.0 {
        let x = x0 + s * 4.0 * keys(t, &[(from - 0.5, 0.0), (from - 0.16, 1.0)]);
        f.art(w.rows, w.pal, x - hw, mix(84.0, y0 - 9.0, ease((t - from + 0.95) / 0.35)) + bob, s > 0.0);
    } else if (0.0..1.0).contains(&u) {
        for k in 1..6 {
            let v = u - k as f32 * 0.05;
            if v > 0.0 {
                let z = if k < 3 { 2.0 } else { 1.0 };
                f.rect(mix(x0 + s * 4.0, gx + s * 4.0, v), mix(y0, GY - 2.0, v) - 126.0 * q.up * v * (1.0 - v), z, z, blend(w.brew, PURE, 0.4));
            }
        }
        f.art(w.rows, w.pal, mix(x0 + s * 4.0, gx + s * 4.0, u) - hw, mix(y0 - 9.0, GY - 7.0, u) - 126.0 * q.up * u * (1.0 - u), s > 0.0);
    }
    let v = (t - from - q.fly) / splash;
    if v > 0.0 && v < 1.0 {
        for k in 0..13 {
            let ((sn, cs), d) = ((-PI * (0.12 + 0.76 * k as f32 / 12.0)).sin_cos(), (9.0 + 11.0 * rnd((k + i * 9) as f32)) * v);
            let z = if k % 3 > 0 { 1.0 } else { 2.0 };
            f.rect(gx + cs * d * 1.5, GY - 4.0 + sn * d * 1.5 + 26.0 * v * v, z, z, if k % 2 == 1 { w.brew } else { blend(w.brew, PURE, 0.5) });
        }
    }
}
fn sound(b: &mut Beat, many: usize) {
    use super::Noise::*;
    b.at(0.35, 180.0, 420.0, 350, 0.12, Sine);
    let l = tosses(many);
    // (a little quieter when there are more of them)
    let v = if l.len() > 4 { 0.85 } else { 1.0 };
    for (i, q) in l.iter().enumerate() {
        let (n, a) = (i as f32, q.at);
        let c = a + q.fly;
        b.at(a - 0.04, 300.0 + 40.0 * n, 1100.0 + 80.0 * n, (q.fly * 640.0) as i32, 0.09 * v, Sine);
        b.at(a, 900.0, 2600.0, 160, 0.07 * v, Hiss);
        b.at(c, 700.0, 160.0, 170, 0.3 * v, Sine);
        b.at(c, 2600.0, 700.0, 150, 0.2 * v, Hiss);
        b.at(c + 0.13, 260.0 + 60.0 * n, 520.0 + 90.0 * n, 140, 0.18, Sine);
        b.at(c + 0.26, 330.0 + 70.0 * n, 700.0 + 90.0 * n, 120, 0.13, Sine);
        for (k, s) in [0.0, 4.0, 7.0].into_iter().enumerate() {
            let f = 392.0 * 2f32.powf((n * 2.0 + s) / 12.0);
            b.at(c + 0.08 + k as f32 * 0.07, f, f, 90, 0.1, Square);
        }
    }
    for i in 0..34 {
        let n = i as f32;
        let t = 1.2 + n * 0.155 + 0.06 * rnd(n);
        let f = 230.0 + 230.0 * rnd(n + 4.0) + t * 50.0;
        b.at(t, f, f * 1.8, 70, 0.045 + 0.01 * t, Sine);
    }
    let (boil, poof) = (BOIL + WAITS, POOF + WAITS);
    b.at(boil, 110.0, 520.0, 900, 0.2, Sine);
    b.at(boil, 300.0, 2200.0, 900, 0.14, Hiss);
    for i in 0..13 {
        let f = 280.0 + 45.0 * i as f32;
        b.at(boil + i as f32 * 0.066, f, f * 1.9, 70, 0.15, Sine);
    }
    b.at(poof, 1800.0, 150.0, 760, 0.36, Hiss);
    b.at(poof, 300.0, 55.0, 520, 0.28, Sine);
    b.at(poof + 0.04, 3600.0, 900.0, 420, 0.12, Hiss);
    for (i, f) in [1047.0, 1319.0, 1568.0, 2093.0, 2637.0].into_iter().enumerate() {
        b.at(poof + 0.52 + i as f32 * 0.075, f, f, 160, 0.08, Sine);
    }
}
