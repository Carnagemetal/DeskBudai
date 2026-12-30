//! Big Gig: a band joins in one by one, at nought, a quarter, a half and three quarters of the update, and the tune builds
//! with it. In a row. The horn has the tune, so it always comes in last; two of them are drums and guitar, with a solo each.

use super::pen::{Al::*, *};
use super::small::{Small, bay};
use super::{At, Beat, PI, Scene, TAU, hill};
use crate::grp::{cl, ease, keys, mix};

/// One beat (s), four to a bar. The last one plays two bars.
const BEAT: f32 = 0.42;
const T0: f32 = 0.9;
const BAR: f32 = 4.0 * BEAT;
const FIN: f32 = T0 + 5.0 * BAR;
const END: f32 = FIN + 3.35;

/// The beat each comes in on, left to right: the last always has the same two bars to itself.
fn beats(many: usize) -> &'static [i32] {
    match many {
        0..=2 => &[0, 4],
        3 => &[0, 6, 12],
        4 => &[0, 4, 8, 12],
        5 => &[0, 3, 6, 9, 12],
        6 => &[0, 2, 5, 7, 10, 12],
        7 => &[0, 2, 4, 6, 8, 10, 12],
        _ => &[0, 2, 4, 5, 7, 9, 10, 12],
    }
}
/// When that beat is (s).
fn on_beat(b: i32) -> f32 {
    T0 + b as f32 / 4.0 * BAR
}
fn joins(many: usize) -> Vec<f32> {
    beats(many).iter().map(|b| on_beat(*b)).collect()
}
/// With two of them each has a solo too, after they've both come in.
const SOLO: [f32; 2] = [T0 + 2.0 * BAR, T0 + 3.0 * BAR];
/// The steps of the bar: someone coming in, or a solo.
fn steps(many: usize) -> &'static [i32] {
    beats(if many == 2 { 4 } else { many })
}
/// They play up to where the next one comes in and wait there, with the last beat just gone. Not where that's only one beat
/// after the one before, who's still in the middle of its jump then.
fn gates(many: usize) -> Vec<(u8, f32)> {
    let l = steps(many);
    let each = 100.0 / l.len() as f32;
    (1..l.len()).filter(|i| l[*i] - l[*i - 1] > 1).map(|i| ((i as f32 * each).round() as u8, on_beat(l[i]) - 0.12)).collect()
}
fn script(t: f32, many: usize) -> f32 {
    let l = steps(many);
    let from = |i: usize| l.get(i).map_or(FIN, |b| on_beat(*b));
    // (each step as far as the next)
    (0..l.len()).map(|i| cl((t - from(i)) / (from(i + 1) - from(i)))).sum::<f32>() / l.len() as f32
}
/// Whoever comes in next, from one to the other, then the words in the middle.
fn view(t: f32, many: usize) -> f32 {
    let at: f32 = joins(many).windows(2).map(|w| cl((t - w[0]) / (w[1] - w[0]))).sum();
    mix(at, (many as f32 - 1.0) / 2.0, ease((t - FIN) / 0.6))
}

pub const SCENE: Scene = Scene {
    name: "Big Gig", cells: super::row, few: 2, many: 8, best: 4, len: END, win: -1.0,
    gates, rest: T0 + 4.0 * BAR - 0.12, bar: (0.1, FIN + 0.75),
    label: "SOUNDCHECK", lab: GOLD, col: |_, _| 0xFF6FA8, num: WHITE,
    script, view, draw, sound,
};

const KICK: [f32; 3] = [0.0, 1.5, 2.0];
const SNARE: [f32; 2] = [1.0, 3.0];
const HAT: [f32; 8] = [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5];
/// The drums' solo.
const FILL: [f32; 9] = [0.5, 1.0, 1.5, 2.5, 2.75, 3.0, 3.25, 3.5, 3.75];
const FOUR: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
const BASS: [(f32, f32); 5] = [(0.0, 1.0), (1.0, 1.0), (1.5, 1.0), (2.5, 1.5), (3.0, 1.5)];
const KEYS: [f32; 3] = [0.0, 1.5, 3.0];
const XYLO: [f32; 5] = [0.0, 0.5, 1.5, 2.0, 3.0];
const BONGO: [f32; 6] = [0.5, 1.25, 1.5, 2.5, 3.25, 3.5];
const CHORDS: [(f32, [f32; 3]); 5] = [(0.0, [0.0; 3]), (65.4, [262.0, 330.0, 392.0]), (55.0, [220.0, 262.0, 330.0]), (87.3, [220.0, 262.0, 349.0]), (98.0, [247.0, 294.0, 392.0])];
const LEAD: [(f32, f32, f32); 12] = [(0.0, 523.0, 0.5), (0.5, 587.0, 0.5), (1.0, 698.0, 1.0), (2.0, 880.0, 1.0), (3.0, 698.0, 0.5), (3.5, 784.0, 0.5), (4.0, 784.0, 0.5), (4.5, 659.0, 0.5), (5.0, 587.0, 1.0), (6.0, 988.0, 0.5), (6.5, 880.0, 0.5), (7.0, 988.0, 1.0)];
/// What's played, left to right, and the light over it. With fewer, those before the horn are left out from the end.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Drums,
    Bass,
    Keys,
    Xylo,
    Song,
    Bongos,
    Decks,
    Horn,
}
const BAND: [(Part, C); 8] = [(Part::Drums, 0x59E0B0), (Part::Bass, WHITE), (Part::Keys, 0x94BEFF), (Part::Xylo, 0xFF9E8C), (Part::Song, 0xC6A6FF), (Part::Bongos, 0xF2E27A), (Part::Decks, 0x7FD4FF), (Part::Horn, 0xF5BC5D)];
fn plays(c: usize, many: usize) -> (Part, C) {
    BAND[if many > 2 && c + 1 >= many { 7 } else { c.min(7) }]
}
const DIM: C = 0x0B0913;
const HALL: C = 0x1A1430;

/// How long (s) since one of these was last struck, by someone who joined at `join`: they're beats of a stretch `len` long,
/// and it may come in part of the way through one.
fn since(t: f32, join: f32, hits: &[f32], len: f32) -> f32 {
    if t < join || t >= FIN {
        return 9.0;
    }
    let from = T0 + ((join - T0) / BAR + 0.01).floor() * BAR;
    let (lead, b) = ((join - from) / BEAT - 0.01, (t - from) / BEAT);
    let k = b % len;
    hits.iter().map(|h| k - h).map(|d| if d < 0.0 && b >= len { d + len } else { d }).filter(|d| *d >= 0.0 && (lead < 0.02 || b - d >= lead)).fold(9.0, f32::min) * BEAT
}
/// The same, or since the last chord of all.
fn last(t: f32, join: f32, hits: &[f32]) -> f32 {
    if t >= FIN { t - FIN } else { since(t, join, hits, 4.0) }
}
fn struck(s: f32, d: f32) -> f32 {
    if s > d { 0.0 } else { 1.0 - s / d }
}
fn beam(x: &mut Small, (c, many): (usize, usize), tc: f32, k: f32, col: C) {
    let mid = c as f32 * 80.0 + 40.0;
    let (cx, top) = (mid + (tc * 1.1 + c as f32 * 1.9).sin() * 9.0, mid + if 2 * c < many { -1.0 } else { 1.0 } * if c.min(many - 1 - c.min(many - 1)) % 2 == 1 { 25.0 } else { 18.0 });
    let light = blend(HALL, col, 0.34);
    for j in 3..66 {
        let u = j as f32 / 66.0;
        let (m, w) = (mix(top, cx, u), 3.0 + u * 27.0);
        for i in x.across() {
            let e = 1.0 - (i as f32 - m).abs() / w;
            if e > 0.0 && bay(i, j) < k * (0.18 + 0.5 * e) * (1.0 - 0.45 * u) {
                x.dot(i, j, light);
            }
        }
    }
    x.rect(top - 4.0, 0.0, 9.0, 3.0, 0x4D5164);
    x.rect(top - 3.0, 3.0, 7.0, 2.0, if k > 0.05 { blend(0x4D5164, PURE, 0.8 * k) } else { 0x33364A });
}
fn drums(x: &mut Small, l: f32, t: f32, two: bool) {
    let solo = two && (SOLO[0]..SOLO[1]).contains(&t);
    let (kick, snare): (&[f32], &[f32]) = if solo { (&FOUR, &FILL) } else { (&KICK, &SNARE) };
    let f = if t >= FIN { struck(t - FIN, 0.7) } else { 0.0 };
    let (k, s, h) = (struck(since(t, T0, kick, 4.0), 0.2), struck(since(t, T0, snare, 4.0), 0.2), struck(since(t, T0, &HAT, 4.0), 0.14));
    let go = k.max(f);
    x.line((l + 10.0, 68.0), (l + 13.0, 42.0), 0x75798A, 1.0);
    x.line((l + 69.0, 68.0), (l + 66.0, 42.0), 0x75798A, 1.0);
    let w = (2.0 * h.max(f) * (t * 60.0).sin()).round();
    let (up, down) = (if w > 0.0 { 1.0 } else { 0.0 }, if w < 0.0 { 1.0 } else { 0.0 });
    for (a, y) in [(4.0, 41.0 + up), (13.0, 41.0 - up), (58.0, 41.0 - down), (67.0, 41.0 + down)] {
        x.rect(l + a, y, 9.0, 1.0, GOLD);
    }
    for (a, b) in [(21.0, s), (47.0, h * 0.6)] {
        let d = (b * 1.5).round();
        x.rect(l + a, 47.0 + d, 13.0, 8.0, 0x2A9C8B);
        x.rect(l + a, 46.0 + d, 13.0, 2.0, SHELL);
        x.rect(l + a, 54.0 + d, 13.0, 1.0, 0xC9CEDB);
        x.rect(l + a + 10.0, 49.0 + d, 3.0, 5.0, 0x1F7567);
    }
    x.disc(l + 40.0, 60.0, 11.5 + go * 1.2, 0x2A9C8B);
    x.disc(l + 40.0, 60.0, 9.6 + go * 1.2, SHELL);
    x.disc(l + 40.0, 60.0, 7.0 + go * 1.6, if go > 0.3 { 0xFFE9A8 } else { 0xDCD8EE });
    x.art(&["aa..aa.", "a.a.a.a", "a.a.aa.", "a.a.a.a", "aa..aa."], &[('a', 0x2A9C8B)], l + 36.5, 57.5, false);
    // sticks
    let (a, b) = (1.0 - s.max(f), 1.0 - h.max(f));
    x.line((l + 15.0, 45.0 - a * 2.0), (l + 26.0, 46.0 - a * 7.0), 0xE8C79A, 1.0);
    x.rect(l + 26.0, 45.0 - a * 7.0, 2.0, 2.0, PURE);
    x.line((l + 66.0, 44.0 - b * 2.0), (l + 55.0, 45.0 - b * 6.0), 0xE8C79A, 1.0);
    x.rect(l + 53.0, 44.0 - b * 6.0, 2.0, 2.0, PURE);
}
fn bass(x: &mut Small, l: f32, t: f32, join: f32, two: bool) {
    // (its solo is the horn's tune)
    let v = struck(if two && (SOLO[1]..FIN).contains(&t) { since(t, SOLO[1], &LEAD.map(|b| b.0), 8.0) } else { last(t, join, &BASS.map(|b| b.0)) }, 0.4);
    let y = (v * 1.4).round();
    x.line((l + 34.0, 58.0 + y), (l + 72.0, 40.0 + y), 0x6B4730, 3.0);
    for i in 0..7 {
        x.rect(l + 40.0 + i as f32 * 4.6, 55.0 + y - i as f32 * 2.2, 1.0, 3.0, 0xC9CEDB);
    }
    x.rect(l + 70.0, 36.0 + y, 7.0, 5.0, 0xE8505B);
    for i in 0..3 {
        x.rect(l + 70.0 + i as f32 * 3.0, 35.0 + y, 1.0, 1.0, PURE);
    }
    x.disc(l + 25.0, 61.0 + y, 9.0, 0xA5303F);
    x.disc(l + 13.0, 62.0 + y, 7.0, 0xA5303F);
    x.disc(l + 25.0, 60.0 + y, 8.0, 0xE8505B);
    x.disc(l + 13.0, 61.0 + y, 6.0, 0xE8505B);
    x.rect(l + 13.0, 54.0 + y, 12.0, 12.0, 0xE8505B);
    x.disc(l + 33.0, 55.0 + y, 3.0, 0xE8505B);
    x.rect(l + 15.0, 57.0 + y, 13.0, 6.0, SHELL);
    x.rect(l + 10.0, 58.0 + y, 2.0, 6.0, 0x4D5164);
    for q in 0..3 {
        for i in 0..60 {
            let u = i as f32 / 60.0;
            let shake = v * 1.6 * (u * PI).sin() * (t * 80.0 + q as f32 * 2.0 + u * 9.0).sin();
            x.rect(l + 11.0 + u * 60.0, 58.5 + q as f32 + y - (u - 0.35).max(0.0) * 32.0 + shake, 1.0, 1.0, if q == 1 { 0x8A90A8 } else { PURE });
        }
    }
}
fn keyboard(x: &mut Small, l: f32, t: f32, join: f32) {
    let v = struck(last(t, join, &KEYS), 0.5);
    let bar = (((t - T0) / BAR).max(0.0) as usize).clamp(1, 4);
    x.line((l + 14.0, 79.0), (l + 64.0, 58.0), 0x4D5164, 2.0);
    x.line((l + 64.0, 79.0), (l + 14.0, 58.0), 0x4D5164, 2.0);
    x.rect(l + 5.0, 46.0, 70.0, 15.0, 0x33364A);
    x.rect(l + 5.0, 46.0, 70.0, 1.0, 0x8A90A8);
    x.rect(l + 5.0, 60.0, 70.0, 1.0, 0x1D1F2D);
    for (i, c) in [TEAL, GOLD, VIO, 0xFF9E8C, PURE].into_iter().enumerate() {
        x.rect(l + 8.0 + i as f32 * 4.0, 48.0, 2.0, 1.0, c);
    }
    x.rect(l + 58.0, 48.0, 13.0, 2.0, if v > 0.3 { TEAL } else { 0x2A5D58 });
    let on: &[usize] = if v <= 0.0 { &[] } else if t >= FIN { &[0, 4, 7, 11, 14] } else { [&[3, 7, 10], &[0, 4, 7], &[1, 5, 9], &[2, 6, 10]][bar - 1] };
    for i in 0..16 {
        let (down, a) = (on.contains(&i), l + 8.0 + i as f32 * 4.0);
        x.rect(a, 51.0, 4.0, if down { 9.0 } else { 8.0 }, if down { 0x8FF5E3 } else { SHELL });
        x.rect(a + 3.0, 51.0, 1.0, 8.0, 0x8A90A8);
    }
    for i in (0..15).filter(|i| ![2, 6, 9, 13].contains(i)) {
        x.rect(l + 10.0 + i as f32 * 4.0, 51.0, 2.0, 5.0, 0x1D1F2D);
    }
}
fn horn(x: &mut Small, l: f32, t: f32, join: f32) {
    let b = (t - join) / BEAT;
    let (v, n) = if t >= FIN { (t < FIN + 1.5, 2) } else { LEAD.iter().position(|(a, _, l)| b >= *a && b < a + l * 0.92).map_or((false, 0), |i| (true, i)) };
    let y = if v { -1.0 } else { 0.0 };
    let (g1, g2, g3) = (GOLD, 0xD79A1E, 0xFFE9A8);
    // the pipe and the mouthpiece, then the bell
    x.rect(l + 18.0, 54.0 + y, 50.0, 3.0, g1);
    x.rect(l + 18.0, 56.0 + y, 50.0, 1.0, g2);
    x.rect(l + 68.0, 53.0 + y, 3.0, 5.0, g3);
    for i in 0..13 {
        let (n, h) = (i as f32, 2.0 + ((i as f32 / 12.0).powf(2.2) * 8.0).round());
        x.rect(l + 18.0 - n, 55.0 + y - h, 1.0, 2.0 * h + 1.0, if i > 10 { g3 } else { g1 });
        if i <= 10 {
            x.rect(l + 18.0 - n, 54.0 + y + h, 1.0, 2.0, g2);
        }
    }
    x.rect(l + 30.0, 62.0 + y, 26.0, 3.0, g1);
    x.rect(l + 30.0, 64.0 + y, 26.0, 1.0, g2);
    x.rect(l + 28.0, 57.0 + y, 3.0, 7.0, g1);
    x.rect(l + 55.0, 57.0 + y, 3.0, 7.0, g2);
    for i in 0..3 {
        let down = if v && ((n + i) % 3 != 0 || n % 4 == 1) { 2.0 } else { 0.0 };
        let a = l + 36.0 + i as f32 * 6.0;
        x.rect(a, 47.0 + y + down, 3.0, 14.0 - down, 0xC9CEDB);
        x.rect(a - 1.0, 46.0 + y + down, 5.0, 2.0, g3);
    }
    if v {
        for k in 0..3 {
            let r = 3.0 + k as f32 * 3.0 + (t * 16.0) % 3.0;
            for a in -2..=2 {
                let (s, c) = (a as f32 * 0.33).sin_cos();
                x.rect(l + 4.0 - r * c * 0.8, 55.0 + y + r * s * 1.7, 1.0, 1.0, blend(0xFFE9A8, HALL, k as f32 * 0.3));
            }
        }
    }
}
fn xylo(x: &mut Small, l: f32, t: f32, join: f32) {
    let v = struck(last(t, join, &XYLO), 0.35);
    let n = if t >= FIN { 7 } else { (((t - T0) / BEAT + 0.02) * 2.0).floor() as i32 };
    let one = [0, 2, 4, 6, 3, 5, 1][n.rem_euclid(7) as usize];
    let hit = [one, (one + 2) % 8];
    x.line((l + 14.0, 62.0), (l + 10.0, 79.0), 0x4D5164, 2.0);
    x.line((l + 66.0, 62.0), (l + 70.0, 79.0), 0x4D5164, 2.0);
    x.rect(l + 6.0, 49.0, 68.0, 2.0, 0x6B4730);
    x.rect(l + 10.0, 60.0, 60.0, 2.0, 0x6B4730);
    for (i, c) in [0xE8505B, 0xFF8A3C, GOLD, 0x7BD65A, TEAL, 0x5FB4F0, 0x7C6BFF, 0xE07BE0].into_iter().enumerate() {
        let (at, h, on) = (l + 8.0 + i as f32 * 8.2, 17.0 - i as f32, v > 0.0 && hit.contains(&i));
        let y = 56.0 - h / 2.0;
        let down = if on { 1.0 } else { 0.0 };
        x.rect(at, y + down, 7.0, h, blend(c, PURE, 0.6 * v * down));
        x.rect(at, y + down, 7.0, 1.0, blend(c, PURE, 0.5));
        x.rect(at + 3.0, y + 2.0, 1.0, 1.0, 0x1D1F2D);
    }
    for (i, lean) in hit.into_iter().zip([-9.0, 9.0]) {
        let (at, y) = (l + 11.0 + i as f32 * 8.2, 52.0 - (1.0 - v) * 8.0);
        x.line((at, y), (at + lean, y - 9.0), 0xE8C79A, 1.0);
        x.disc(at, y, 1.8, SHELL);
    }
}
/// The singer's: a microphone between two speakers.
fn song(x: &mut Small, l: f32, t: f32, join: f32) {
    let b = if t >= FIN { 1.0 } else { (((t - T0) / BEAT % 2.0) / 2.0 * PI).sin().max(0.0) };
    x.rect(l + 28.0, 77.0, 24.0, 2.0, 0x4D5164);
    x.rect(l + 39.0, 54.0, 2.0, 24.0, 0x8A90A8);
    x.rect(l + 36.0, 52.0, 8.0, 3.0, 0x4D5164);
    x.disc(l + 40.0, 47.0, 5.5, 0x33364A);
    x.disc(l + 40.0, 46.5, 4.6, 0xC9CEDB);
    for i in 0..16 {
        x.rect(l + 37.0 + (i % 4) as f32 * 2.0, 43.0 + (i / 4) as f32 * 2.0, 1.0, 1.0, 0x75798A);
    }
    x.rect(l + 36.0, 49.0, 9.0, 1.0, 0xE8505B);
    for s in [-1.0, 1.0] {
        let m = l + 40.0 + s * 28.0;
        x.rect(m - 8.0, 54.0, 16.0, 24.0, 0x1D1F2D);
        x.rect(m - 8.0, 54.0, 16.0, 1.0, 0x4D5164);
        x.disc(m, 60.0, 3.0 + b * 0.8, 0x75798A);
        x.disc(m, 60.0, 1.5, 0x33364A);
        x.disc(m, 70.0, 5.0 + b, 0x75798A);
        x.disc(m, 70.0, 2.5, 0x33364A);
        if (join..FIN + 1.5).contains(&t) {
            for k in 0..3 {
                let r = 8.0 + k as f32 * 4.0 + (t * 12.0) % 4.0;
                for a in -2..=2 {
                    let (sn, cs) = (a as f32 * 0.35).sin_cos();
                    x.rect(l + 40.0 + s * r * cs * 0.9, 46.0 + r * sn * 1.2, 1.0, 1.0, blend(PURE, HALL, k as f32 * 0.3 + 0.15));
                }
            }
        }
    }
}
fn bongos(x: &mut Small, l: f32, t: f32, join: f32) {
    let v = struck(last(t, join, &BONGO), 0.2);
    let turn = (((t - T0) / BEAT * 4.0 + 0.1).floor() as i32).rem_euclid(2);
    for (i, (a, c)) in [(13.0, 0xE8662F), (43.0, 0xD79A1E)].into_iter().enumerate() {
        let h = if t >= FIN || turn == i as i32 { v } else { 0.0 };
        let y = 52.0 + (h * 1.5).round();
        for j in 0..22 {
            let q = 24.0 - (j - 10).max(0) as f32 * 0.5;
            x.rect(l + a + (24.0 - q) / 2.0, y + 3.0 + j as f32, q, 1.0, if j % 7 == 5 { SHELL } else if j > 11 { blend(c, 0, 0.25) } else { c });
        }
        x.rect(l + a - 1.0, y, 26.0, 4.0, 0x8A90A8);
        x.rect(l + a, y, 24.0, 2.0, if h > 0.3 { 0xFFE9A8 } else { SHELL });
        for k in 0..3 {
            x.rect(l + a + 3.0 + k as f32 * 8.0, y + 4.0, 2.0, 4.0, 0xC9CEDB);
            if h > 0.2 {
                x.rect(l + a + 4.0 + k as f32 * 8.0, y - 4.0 - (1.0 - h) * 4.0, 1.0, 2.0, 0xFFE9A8);
            }
        }
    }
    x.rect(l + 36.0, 60.0, 8.0, 4.0, 0x4D5164);
    x.rect(l + 8.0, 78.0, 64.0, 2.0, 0x4D5164);
}
fn decks(x: &mut Small, l: f32, t: f32, join: f32) {
    let (go, b) = ((join..FIN + 1.5).contains(&t), (t - T0) / BEAT);
    // round and round, with a scratch at the end of each bar
    let a = if go { t * 4.0 + if b % 4.0 > 2.0 { (t * 26.0).sin() * 0.9 } else { 0.0 } } else { 0.0 };
    x.rect(l + 5.0, 56.0, 70.0, 20.0, 0x33364A);
    x.rect(l + 5.0, 56.0, 70.0, 1.0, 0x8A90A8);
    x.rect(l + 8.0, 76.0, 4.0, 3.0, 0x4D5164);
    x.rect(l + 68.0, 76.0, 4.0, 3.0, 0x4D5164);
    for s in [-1.0, 1.0] {
        let m = l + 40.0 + s * 22.0;
        for j in -6..=6 {
            let w = (1.0 - (j * j) as f32 / 42.0).max(0.0).sqrt() * 12.0;
            x.rect(m - w, 65.0 + j as f32, 2.0 * w, 1.0, if j % 2 != 0 { 0x15151F } else { 0x23232F });
        }
        for j in -2..=2 {
            let q = (j as f32).abs();
            x.rect(m - 4.0 + q, 65.0 + j as f32, 8.0 - 2.0 * q, 1.0, if s < 0.0 { 0xE8505B } else { 0x5FB4F0 });
        }
        let (sn, cs) = (a * s).sin_cos();
        x.rect(m + cs * 9.0, 65.0 + sn * 4.5, 2.0, 1.0, PURE);
        x.rect(m - cs * 9.0, 65.0 - sn * 4.5, 2.0, 1.0, 0x8A90A8);
    }
    for i in 0..3 {
        let h = if go { 1 + (5.0 * rnd(i as f32 + (b * 4.0).floor() * 3.0)) as i32 } else { 1 };
        for j in 0..h {
            x.rect(l + 36.0 + i as f32 * 3.0, 72.0 - j as f32 * 2.0, 2.0, 1.0, if j > 3 { 0xE8505B } else if j > 2 { GOLD } else { TEAL });
        }
    }
    x.rect(l + 37.0 + (2.0 * (b * PI / 2.0).sin()).round(), 58.0, 4.0, 2.0, SHELL);
}

fn draw(p: &mut Pen, a: &At) {
    let (t, tc, c, many) = (a.t, a.c, a.i, a.who.len().clamp(2, 8));
    let two = many == 2;
    let joins = joins(many);
    let (Some(&join), (part, lit)) = (joins.get(c), plays(c, many)) else { return };
    let wide = many as f32 * 80.0;
    let scene = keys(t, &[(0.1, 0.0), (0.6, 1.0), (END - 0.95, 1.0), (END - 0.4, 0.0)]);
    let b = (t - T0) / BEAT;
    let end = t >= FIN;
    let on: Vec<f32> = joins.iter().map(|j| ease((t - j + 0.1) / 0.16)).collect();
    let pulse = if !(T0..=FIN + 1.8).contains(&t) { 0.0 } else { (-(b.rem_euclid(1.0)) * 3.2).exp() };
    let (Some(mut back), Some(mut f)) = (Small::new(c), Small::new(c)) else { return };
    let l = c as f32 * 80.0;
    if scene > 0.0 {
        back.rect(l, 0.0, 80.0, 80.0, blend(DIM, HALL, on[c]));
        // the lights at the back go with the music, and breathe while they wait
        let still = ease((a.held - 0.2) / 0.6);
        for i in 0..10 {
            let (n, u) = ((b * 2.0).floor(), (b * 2.0).rem_euclid(1.0));
            let s = (i + c * 31) as f32;
            let (x, z) = (rnd(n * 17.0 + s), rnd(n * 17.0 + 17.0 + s));
            let wild = (x + (z - x) * ease(u)) * (0.62 + 0.38 * pulse);
            let calm = 0.18 + 0.1 * (tc * 1.6 + s).sin();
            let mut h = on[c] * (5.0 + 27.0 * mix(wild, calm, still));
            if end {
                h *= 1.15 * (1.0 - (t - FIN - 1.3) / 0.6).clamp(0.0, 1.0);
            }
            for j in 0..(h / 3.0).ceil() as i32 {
                back.rect(l + 2.0 + i as f32 * 8.0, 64.0 - j as f32 * 3.0, 6.0, 2.0, blend(HALL, lit, if j > 7 { 0.42 } else { 0.17 + 0.022 * j as f32 }));
            }
        }
        beam(&mut back, (c, many), tc, on[c] * (0.8 + 0.2 * pulse), lit);
        back.rect(l, 66.0, 80.0, 14.0, blend(0x120D1C, 0x33244D, on[c]));
        back.rect(l, 66.0, 80.0, 1.0, blend(0x1D1629, 0x7A5AA8, on[c]));
        match part {
            Part::Drums => drums(&mut f, l, t, two),
            Part::Bass => bass(&mut f, l, t, join, two),
            Part::Keys => keyboard(&mut f, l, t, join),
            Part::Xylo => xylo(&mut f, l, t, join),
            Part::Song => song(&mut f, l, t, join),
            Part::Bongos => bongos(&mut f, l, t, join),
            Part::Decks => decks(&mut f, l, t, join),
            Part::Horn => horn(&mut f, l, t, join),
        }
        f.thin_from(on[c] * 0.8 + 0.2, 5);
        // a burst of light as it joins, or its solo begins
        let u = (t - if two && t >= SOLO[c] { SOLO[c] } else { join }) / 0.55;
        if u > 0.0 && u < 1.0 {
            for i in 0..18 {
                let ((s, z), d) = ((i as f32 / 18.0 * TAU).sin_cos(), 10.0 + 30.0 * (1.0 - (1.0 - u).powi(2)));
                let w = if u < 0.5 { 2.0 } else { 1.0 };
                f.rect(l + 40.0 + z * d, 34.0 + s * d * 0.8, w, w, if i % 2 == 1 { lit } else { PURE });
            }
        }
        // notes float up from whoever's playing
        for i in 0..(7.5 * many as f32).round() as usize {
            let n = i % many;
            let born = joins[n] + 0.3 + (i / many) as f32 * BEAT * 2.0 + n as f32 * 0.1;
            let u = (t - born) / 1.5;
            if u <= 0.0 || u >= 1.0 || born > FIN + 0.2 || a.held > 0.0 {
                continue;
            }
            let x = n as f32 * 80.0 + 40.0 + if i % (2 * many) < many { -1.0 } else { 1.0 } * (31.0 + 3.0 * (u * 7.0 + i as f32).sin());
            let art: &[&str] = if i % 3 > 0 { &["..aa.", "..a.a", "..a..", "aaa..", "aaa.."] } else { &["..aaaa", "..a..a", "..a..a", "..a..a", "aaa.aa", "aaaaaa", ".a..a."] };
            f.art(art, &[('a', blend(HALL, plays(n, many).1, 1.0 - u * u))], x - 3.0, 40.0 - 34.0 * u, false);
        }
        crowd(&mut f, (t, tc, b), &on, joins[1], a.held > 0.0);
        if end {
            for i in 0..(32.5 * many as f32).round() as usize {
                let n = i as f32;
                let u = (t - FIN - 0.25 * rnd(n)) / (1.7 + 0.8 * rnd(n + 3.0));
                let y = -4.0 + 76.0 * u - if i % 3 == 0 { 3.0 } else { 0.0 };
                if u > 0.0 && u < 1.0 && y <= 66.0 {
                    f.rect(wide * rnd(n + 11.0) + 9.0 * (u * 9.0 + n).sin(), y, if (t * 9.0 + n).sin() > 0.0 { 2.0 } else { 1.0 }, 2.0, [TEAL, VIO, GOLD, 0xFF9E8C, PURE][i % 5]);
                }
            }
        }
        back.thin(scene);
        f.thin(scene);
    }
    back.show(p);
    a.eyes(p, c, pose(c, t, &joins));
    f.show(p);
    let out = ease((t - END + 0.95) / 0.35);
    if t > FIN + 0.1 && out < 1.0 {
        p.shift(c as f32 * -250.0, 0.0);
        p.al = 1.0 - out;
        let hop = |i: usize| {
            let v = t - FIN - 0.1 - i as f32 * 0.04;
            if v < 0.0 { -300.0 } else { -34.0 * (1.0 - ease(v / 0.2)) + 7.0 * hill(v, 0.16, 0.44) }
        };
        let mid = many as f32 * 125.0;
        for (word, x, from, col) in [("ENCORE!", mid - 95.0, 0, GOLD), (a.to, mid + 100.0, 7, WHITE)] {
            for (d, c) in [(3.0, DIM), (0.0, col)] {
                p.word_by(word, x + d, 11.0 + d, 6.25, Mid, |_| c, |i| hop(i + from));
            }
        }
        p.al = 1.0;
    }
}
/// Those in front, with their arms up at the end.
fn crowd(f: &mut Small, (t, tc, b): (f32, f32, f32), on: &[f32], second: f32, waits: bool) {
    let (end, many) = (t >= FIN, on.len());
    for i in 0..10 * many {
        let n = i as f32;
        let jump = if waits { 0.4 * (tc * 2.0 + n).sin().abs() } else if t > T0 && t < FIN + 2.1 { (if end { 2.6 } else { 1.4 }) * ((b * 0.5 + rnd(n) * 0.12) * PI).sin().abs() } else { 0.0 };
        let (x, y) = (n * 8.1 + 3.0 + rnd(n) * 3.0, 74.0 + rnd(n + 5.0) * 2.5 - jump * 1.4);
        let arms = if end { ease((t - FIN - 0.05 - rnd(n) * 0.2) / 0.2) * (1.0 - ease((t - FIN - 1.9) / 0.4)) } else if i % 5 == 0 && t > second { 1.0 } else { 0.0 };
        let who = ((x / 80.0) as usize).min(many - 1);
        let (dark, rim) = (blend(0x07050C, 0x0D0918, on[who]), blend(0x120D1C, plays(who, many).1, 0.45 * on[who]));
        if arms > 0.0 {
            let w = (tc * 7.0 + n).sin().round();
            f.line((x - 3.0, y + 3.0), (x - 4.0 + w, y + 3.0 - 8.0 * arms), dark, 2.0);
            f.line((x + 3.0, y + 3.0), (x + 4.0 + w, y + 3.0 - 8.0 * arms), dark, 2.0);
        }
        f.disc(x, y, 3.2, rim);
        f.disc(x, y + 1.0, 3.2, dark);
        f.rect(x - 5.0, y + 4.0, 10.0, 12.0, dark);
    }
}
fn pose(c: usize, t: f32, joins: &[f32]) -> Eye2 {
    let q = |l: &[(f32, f32)]| keys(t, l);
    let mut e = REST;
    let small = q(&[(0.15, 0.0), (0.65, 1.0), (END - 0.75, 1.0), (END - 0.1, 0.0)]);
    let j = joins[c];
    // (it looks away again sooner when there are more of them to watch)
    let long = BAR * (1.0 - 0.09 * joins.len().saturating_sub(4) as f32);
    e.size = 1.0 - 0.27 * small;
    e.y = -14.0 * small;
    let doze = q(&[(0.3, 0.0), (0.8, 1.0), (j - 0.18, 1.0), (j + 0.02, 0.0)]);
    e.lid = 0.42 * doze * if c > 0 { 1.0 } else { 0.3 };
    e.y += 5.0 * doze;
    // it watches whoever has just joined, till its own turn
    for (k, &at) in joins.iter().enumerate() {
        if k != c && t < FIN {
            let w = q(&[(at - 0.05, 0.0), (at + 0.25, 1.0), (at + long * 0.62, 1.0), (at + long * 0.9, 0.0)]);
            e.x += w * if k > c { 13.0 } else { -13.0 } * if t > j && k > c { 0.8 } else { 1.0 };
        }
    }
    if joins.len() == 2 {
        let (mine, till, other) = (SOLO[c], if c == 0 { SOLO[1] } else { FIN }, SOLO[1 - c]);
        // then it's the other's solo it watches
        if t >= SOLO[0] - 0.1 {
            let over = if c == 0 { FIN - 0.05 } else { SOLO[1] };
            e.x = if c == 0 { 13.0 } else { -13.0 } * q(&[(other - 0.05, 0.0), (other + 0.25, 1.0), (over - 0.45 - 0.05 * c as f32, 1.0), (over - 0.15, 0.0)]);
        }
        e.y -= 17.0 * hill(t, mine - 0.05, mine + 0.45);
        e.joy = q(&[(mine + 0.02, 0.0), (mine + 0.25, 1.0), (till - 0.6, 1.0), (till - 0.25, 0.0)]);
    }
    if t > j - 0.3 {
        let beat = (t - T0) / BEAT;
        let go = q(&[(j - 0.1, 0.0), (j + 0.3, 1.0), (FIN - 0.05, 1.0), (FIN + 0.1, 0.0)]);
        e.y += 5.0 * (0.5 - 0.5 * (beat * TAU).cos()) * go;
        e.roll = 0.05 * (beat * PI).sin() * go;
        e.y -= 17.0 * hill(t, j - 0.05, j + 0.45);
        e.joy = e.joy.max(q(&[(j + 0.02, 0.0), (j + 0.22, 1.0), (j + 0.6, 1.0), (j + 0.9, 0.0)]));
        if j + BAR * 1.7 < FIN {
            e.joy = e.joy.max(q(&[(j + BAR, 0.0), (j + BAR + 0.25, 1.0), (j + BAR * 1.45, 1.0), (j + BAR * 1.45 + 0.3, 0.0)]));
        }
    }
    e.y -= 20.0 * hill(t, FIN - 0.05, FIN + 0.55) + 11.0 * hill(t, FIN + 0.62, FIN + 1.05);
    e.joy = e.joy.max(q(&[(FIN - 0.05, 0.0), (FIN + 0.15, 1.0), (END - 0.75, 1.0), (END - 0.35, 0.0)]));
    e
}

fn sound(b: &mut Beat, many: usize) {
    use super::Noise::*;
    let joins = joins(many);
    // it's playing by then
    let plays = |who: Part, t: f32| joins.iter().enumerate().any(|(c, j)| plays(c, many).0 == who && t >= j - 0.01);
    let at = |bar: usize, x: f32| T0 + bar as f32 * BAR + x * BEAT;
    for i in 0..4 {
        let t = T0 - (4 - i) as f32 * BEAT * 0.5;
        b.at((t - 0.02).max(0.0), 2600.0, 2400.0, 40, 0.1, Hiss);
        b.at(t.max(0.0), 1900.0, 1800.0, 30, 0.06, Square);
    }
    for r in 0..5 {
        for k in KICK {
            b.at(at(r, k), 150.0, 46.0, 170, 0.3, Sine);
            b.at(at(r, k), 900.0, 200.0, 20, 0.08, Hiss);
        }
        for k in SNARE {
            b.at(at(r, k), 3000.0, 1300.0, 130, 0.2, Hiss);
            b.at(at(r, k), 240.0, 170.0, 70, 0.12, Sine);
        }
        for (i, k) in HAT.into_iter().enumerate() {
            let odd = i % 2 == 1;
            b.at(at(r, k), 7500.0, 7000.0, if odd { 55 } else { 32 }, if odd { 0.07 } else { 0.1 }, Hiss);
        }
        let (low, chord) = CHORDS[r];
        if r > 0 {
            for (k, m) in BASS.into_iter().filter(|q| plays(Part::Bass, at(r, q.0))) {
                let f = low * m;
                b.at(at(r, k), f, f, (BEAT * if k == 1.0 { 400.0 } else { 560.0 }) as i32, 0.1, Square);
                b.at(at(r, k), f * 2.0, f * 2.0, (BEAT * 500.0) as i32, 0.1, Sine);
            }
        }
        if r > 0 {
            for (i, k) in KEYS.into_iter().enumerate().filter(|q| plays(Part::Keys, at(r, q.1))) {
                for f in chord {
                    b.at(at(r, k), f * 2.0, f * 2.0, (BEAT * if i == 1 { 1000.0 } else { 640.0 }) as i32, 0.055, Sine);
                    b.at(at(r, k), f, f, (BEAT * if i == 1 { 900.0 } else { 560.0 }) as i32, 0.026, Square);
                }
            }
        }
    }
    for r in 0..5 {
        let chord = CHORDS[r.max(1)].1;
        for (i, k) in XYLO.into_iter().enumerate().filter(|q| plays(Part::Xylo, at(r, q.1))) {
            let f = chord[i % 3] * 4.0;
            b.at(at(r, k), f, f, 150, 0.06, Sine);
            b.at(at(r, k), f * 3.0, f * 3.0, 30, 0.02, Sine);
        }
        for (k, f) in [(0.0, chord[2]), (2.0, chord[1])].into_iter().filter(|q| plays(Part::Song, at(r, q.0))) {
            b.at(at(r, k), f * 2.0, f * 2.02, (BEAT * 1750.0) as i32, 0.06, Sine);
        }
        for (i, k) in BONGO.into_iter().enumerate().filter(|q| plays(Part::Bongos, at(r, q.1))) {
            let (from, to) = if i % 2 == 1 { (330.0, 250.0) } else { (240.0, 180.0) };
            b.at(at(r, k), from, to, 80, 0.12, Sine);
        }
        for (i, k) in [2.5, 3.0, 3.25].into_iter().enumerate().filter(|q| plays(Part::Decks, at(r, q.1))) {
            b.at(at(r, k), 900.0 + 500.0 * i as f32, 2200.0 - 600.0 * i as f32, 90, 0.07, Hiss);
        }
    }
    if many == 2 {
        for (i, k) in [0.5, 1.5, 2.5, 2.75, 3.25, 3.5, 3.75].into_iter().enumerate() {
            let n = i as f32;
            b.at(at(2, k), 2600.0, 1200.0, 90, 0.13, Hiss);
            b.at(at(2, k), 260.0 - 22.0 * n, 150.0 - 10.0 * n, 110, 0.16, Sine);
        }
    }
    for i in 0..4 {
        b.at(at(4, 3.0) + i as f32 * BEAT * 0.25, 3000.0, 1400.0, 80, 0.12 + 0.03 * i as f32, Hiss);
    }
    for (k, f, l) in LEAD {
        b.at(at(3, k), f, f, (l * BEAT * 930.0) as i32, 0.1, Square);
        b.at(at(3, k), f * 2.0, f * 2.0, (l * BEAT * 800.0) as i32, 0.045, Sine);
    }
    b.at(FIN, 150.0, 42.0, 420, 0.3, Sine);
    b.at(FIN, 8000.0, 2600.0, 1500, 0.2, Hiss);
    b.at(FIN, 65.4, 65.4, 1500, 0.1, Square);
    b.at(FIN, 130.8, 130.8, 1500, 0.1, Sine);
    for (i, f) in [523.0, 659.0, 784.0, 1047.0].into_iter().enumerate() {
        b.at(FIN, f, f, 1500, if i == 3 { 0.09 } else { 0.05 }, if i == 3 { Square } else { Sine });
        b.at(FIN, f / 2.0, f / 2.0, 1300, 0.022, Square);
    }
    for i in 0..26 {
        let n = i as f32;
        b.at(FIN + 0.26 + n * 0.062 + 0.03 * rnd(n), 1500.0 + 900.0 * rnd(n + 3.0), 1100.0, 90, 0.05 + 0.035 * (n / 26.0 * PI).sin(), Hiss);
    }
}
