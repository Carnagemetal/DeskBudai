//! The Big Gig: the lights go down, a stage comes up out of the text field, and the answer gets sung, word by word, with a
//! ball that hops along. The others play drums, bass and keys, and any more sing along under lights of their own.

use super::stage::Al;
use super::t12::{BRIGHT, CLOTHES, GS, middle, wearing};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE, WHITE};
use crate::grp::update::theme;
use crate::grp::update::theme::gear::{face, robe};
use std::rc::Rc;

/// The stage comes up, the first beat of the song and how long a beat is, the last chord, the bow, and the end of it.
const UP: f64 = 0.5;
const SONG: f64 = 2.45;
const BEAT: f64 = 0.46;
const BEATS: usize = 7;
const LAST: f64 = SONG + BEATS as f64 * BEAT + 0.25;
const BOW: f64 = 7.0;
const OUT: f64 = 7.75;
const LAMPS: [C; 5] = [0xFF6FB0, 0x7FD4FF, 0xFFD94A, 0x8AF0A0, 0xC79BFF];
const STEEL: C = 0x8A8FA3;

pub const SCENE: Scene = Scene {
    id: "T15",
    name: "The Big Gig",
    when: When::Reply,
    len: |_| 9.2,
    sounds,
    shake: |t| if t > LAST { 2.2 * (-6.0 * (t - LAST)).exp() } else { 0.0 },
    shelf: Some(shelf),
    words: |t, _, g| {
        let k = 1.0 - dim(t);
        if k > 0.0 {
            g.alpha(k);
            g.all();
        }
    },
    paint,
    mid: Some(board),
    actor,
    team: Some(team),
    over_team: Some(notes),
    ..USUAL
};

/// How far down the stage still is, how far up the board, and how dark it is.
fn stage(t: f64) -> f64 {
    keys(t, &[(UP, 130.0), (1.5, 0.0), (OUT, 0.0), (OUT + 0.7, 130.0)])
}
fn dim(t: f64) -> f64 {
    keys(t, &[(0.35, 0.0), (1.1, 1.0), (OUT + 0.1, 1.0), (OUT + 0.7, 0.0)])
}
/// 1 on the beat, and quickly down again.
fn beat(t: f64) -> f64 {
    (1.0 - ((t - SONG + 4.0 * BEAT) / BEAT % 1.0) * 2.2).max(0.0)
}
/// The band plays: from the four beats before the song to its last chord.
fn plays(t: f64) -> bool {
    t > SONG - 4.0 * BEAT && t < LAST
}
fn sway(t: f64) -> f64 {
    ((t - SONG) * PI / BEAT).sin()
}

// --------------------------------------------------------------------- hair, glasses and instruments ---

/// Hair swept back at the sides, with one big wave rolling over the front.
fn quiff(c: C) -> Rc<Pic> {
    pic(&format!("T15quiff{c}"), 84, 72, (42.0, 50.0), |x| {
        let t = tones(c);
        for q in [-1.0, 1.0] {
            x.plate(q * 17.0, -14.0, &[(-3.0, 0.0), (3.0, 0.0), (2.0, 13.0), (0.0, 16.0), (-2.0, 13.0)], &t);
        }
        x.plate(0.0, 0.0, &[(-19.0, -8.0), (-20.0, -16.0), (-15.0, -23.0), (14.0, -23.0), (20.0, -16.0), (19.0, -8.0), (14.0, -13.0), (-14.0, -13.0)], &t);
        let wave = [(-15.0, -14.0), (-19.0, -24.0), (-17.0, -35.0), (-8.0, -43.0), (6.0, -46.0), (19.0, -42.0), (26.0, -33.0), (25.0, -24.0), (18.0, -19.0), (11.0, -21.0), (8.0, -27.0), (12.0, -31.0), (9.0, -34.0), (2.0, -31.0), (1.0, -23.0), (8.0, -14.0)];
        x.plate_by(0.0, 0.0, &wave.map(|(a, b): (f64, f64)| (a, if b < -14.0 { -14.0 + (b + 14.0) * 0.76 } else { b })), &t, 0.35, 0.0);
        for n in 0..4 {
            let (rad, c) = (24.0 - n as f64 * 4.6, if n == 0 { t[4] } else if n % 2 == 1 { t[1] } else { t[3] });
            for i in 0..=34 {
                let (s, z) = (PI * (1.02 + i as f64 / 34.0 * 0.86)).sin_cos();
                x.dot(3.0 + z * rad * 0.98, -20.0 + s * rad * 0.7, c);
            }
        }
        x.disc(14.0, -22.0, 2.8, t[1]);
        x.disc(13.0, -23.0, 1.6, t[0]);
    })
}
/// Dark glasses that the eyes can be seen through.
fn shades(x: &mut Px, px: f64, y: f64, c: C) {
    let ink = 0x0A0812;
    for q in [-10.0, 10.0] {
        let cx = px + q;
        for j in -7..=7 {
            let n = j as f64;
            let w = if j < -3 { 11.0 } else { 11.0 - (n + 3.0) * 0.45 };
            x.rect_a(cx - w + 1.0, y + n, 2.0 * w - 1.0, 1.0, blend(0x1A1430, c, 0.25 + n * 0.02), 0.36);
        }
        x.rect(cx - 11.0, y - 8.0, 22.0, 2.0, ink);
        x.rect(cx - 11.0, y - 8.0, 1.0, 9.0, ink);
        x.rect(cx + 10.0, y - 8.0, 1.0, 9.0, ink);
        x.rect(cx - 8.0, y + 7.0, 16.0, 1.0, ink);
        for j in 0..5 {
            x.rect(cx - 7.0 + j as f64, y - 1.0 - j as f64, 2.0, 1.0, PURE);
        }
    }
    x.rect(px - 3.0, y - 7.0, 6.0, 2.0, ink);
}
fn amp(x: &mut Px, (px, y, w, h): (f64, f64, f64, f64), p: f64) {
    x.plate(px, y, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)], &tones(0x3A3650));
    x.rect(px + 2.0, y + 2.0, w - 4.0, 5.0, 0xB9A06A);
    for i in 0..5 {
        x.dot(px + 4.0 + i as f64 * 3.0, y + 4.0, 0x2A2030);
    }
    for j in 0..((h - 9.0) / 16.0) as i32 {
        let (cx, cy) = (px + w / 2.0, y + 16.0 + j as f64 * 16.0);
        x.disc(cx, cy, 8.6, 0x15121F);
        x.ring(cx, cy, 7.6, 0x5A5474);
        x.disc(cx, cy, 5.0 + p, 0x2A2540);
        x.disc(cx, cy, 2.6 + p * 0.6, 0x8A84A8);
    }
}
fn drums(x: &mut Px, px: f64, y: f64, b: f64) {
    let t = tones(0xC8324E);
    for q in [-1.0, 1.0] {
        let hit = if q > 0.0 { b } else { 0.0 };
        x.line(px + q * 21.0, y, px + q * 21.0, y - 27.0, STEEL);
        x.oval(px + q * 21.0, y - 27.0 - hit, 8.0, 1.8, 0x8A6420);
        x.oval(px + q * 21.0, y - 28.0 - hit, 7.6, 1.3, 0xFFD94A);
    }
    for q in [-1.0, 1.0] {
        x.plate(px + q * 9.0, y - 26.0, &[(-8.0, 0.0), (8.0, 0.0), (7.0, 9.0), (-7.0, 9.0)], &t);
        x.oval(px + q * 9.0, y - 26.0, 8.0, 2.0, WHITE);
    }
    for (rad, c) in [(13.5, 0x4A0A1C), (12.6, t[2]), (10.6 + b * 0.8, 0xF2EEDF), (10.0, 0xFFFBEF)] {
        x.disc(px, y - 9.0, rad, c);
    }
    for q in [-3.4, 3.4] {
        x.oval(px + q, y - 9.0, 1.9, 3.0, 0x2A2540);
    }
    x.plate(px - 19.0, y - 13.0, &[(-6.0, 0.0), (6.0, 0.0), (6.0, 9.0), (-6.0, 9.0)], &t);
    x.oval(px - 19.0, y - 13.0, 6.0, 1.5, WHITE);
    for q in [-1.0, 1.0] {
        x.line(px + q * 11.0, y - 2.0, px + q * 15.0, y, STEEL);
    }
}
fn guitar(x: &mut Px, px: f64, y: f64, t: f64) {
    let b = (t * TAU / BEAT / 2.0).sin() * 2.0;
    x.line_by(px - 4.0, y + 26.0, px + 26.0, y + 8.0 + b, 0x6E4A2A, 4.0);
    x.line(px - 4.0, y + 25.0, px + 26.0, y + 7.0 + b, 0xD8A668);
    x.rect(px + 25.0, y + 3.0 + b, 6.0, 7.0, 0x2A2030);
    x.plate(px - 9.0, y + 28.0, &[(-12.0, -7.0), (-4.0, -9.0), (2.0, -5.0), (9.0, -10.0), (10.0, -2.0), (5.0, 3.0), (9.0, 9.0), (-2.0, 10.0), (-10.0, 8.0)], &tones(0xD8313A));
    x.rect(px - 12.0, y + 26.0, 6.0, 4.0, 0x1A1420);
}
/// A keyboard, some of its keys down while it plays, with a pair of hands.
fn organ(x: &mut Px, px: f64, y: f64, t: f64, c: C) {
    x.rect(px - 28.0, y, 56.0, 9.0, 0x23203A);
    x.rect(px - 28.0, y, 56.0, 2.0, 0x8E7ABE);
    let now = ((t - SONG) / BEAT * 2.0).floor() as i32;
    for j in 0..13 {
        let n = j as f64;
        let down = plays(t) && (j * 5 + now) % 6 == 0;
        x.rect(px - 26.0 + n * 4.0, y + 3.0, 3.0, 5.0, if down { 0xFFD94A } else { 0xF6F4FF });
        if j % 3 > 0 {
            x.rect(px - 27.0 + n * 4.0, y + 3.0, 2.0, 3.0, 0x15121F);
        }
    }
    for (q, late) in [(-1.0, BEAT / 2.0), (1.0, 0.0)] {
        let d = if plays(t) { beat(t + late) * 3.0 } else { 0.0 };
        x.rect(px + q * 12.0 - 3.0, y - 3.0 + d, 7.0, 4.0, c);
    }
}
fn microphone(x: &mut Px, px: f64, y: f64, lean: f64) {
    x.line_by(px + lean, y + 21.0, px, y, 0xC9CEDB, 2.0);
    x.rect(px + lean - 8.0, y + 21.0, 17.0, 2.0, STEEL);
    x.disc(px, y - 2.0, 4.4, 0x5A6078);
    x.disc(px - 1.0, y - 3.0, 3.2, 0xC9CEDB);
    x.rect(px - 4.0, y + 1.0, 8.0, 2.0, 0x2A2540);
}

// ----------------------------------------------------------------------------------- the picture ---

/// A light from a lamp at (x0, y0) down to the stage.
fn beam(x: &mut Px, x0: f64, x1: f64, y0: f64, c: C, a: f64) {
    for y in r(y0).max(0.0) as i32..152 {
        let u = (y as f64 - y0) / (152.0 - y0);
        let (mid, w) = (mix(x0, x1, u), 2.0 + 15.0 * u);
        let mut i = -w;
        while i < w {
            let px = r(mid + i);
            if (bay(px as i32, y) + 0.5) / 16.0 < a * (1.0 - (i / w).abs() * 0.6) {
                x.dot(px, y as f64, c);
            }
            i += 1.0;
        }
    }
}
fn hall(x: &mut Px, t: f64, lit: f64) {
    x.bands(160.0, 0.0, 189.0, &[0x08060F, 0x0C0918, 0x120D24, 0x191230, 0x22173E, 0x2C1C4A]);
    for i in 0..9 {
        for y in 60..150 {
            x.rect(i as f64 * 18.0 + 5.0 + 3.0 * (y as f64 / 18.0 + i as f64).sin(), y as f64, 8.0, 1.0, if i % 2 == 1 { 0x2A1840 } else { 0x241538 });
        }
    }
    // the rig, and the lights swinging
    let y = 44.0 - keys(t, &[(0.9, 30.0), (1.5, 0.0), (OUT, 0.0), (OUT + 0.4, 30.0)]);
    let iron = 0x5A5474;
    x.rect(0.0, y + 1.0, 160.0, 2.0, iron);
    x.rect(0.0, y + 5.0, 160.0, 1.0, iron);
    for i in 0..20 {
        let a = i as f64 * 8.0;
        x.line(a, y + 5.0, a + 4.0, y + 2.0, iron);
    }
    for (i, c) in LAMPS.into_iter().enumerate() {
        let n = i as f64;
        let px = 14.0 + n * 33.0;
        if lit > 0.0 {
            let to = 80.0 + (t * 1.5 + n * 1.9).sin() * 62.0;
            beam(x, px, mix(px, to, 0.75), y + 11.0, c, 0.42 * lit * if t > LAST { 1.0 } else { 0.8 });
        }
        x.rect(px - 4.0, y + 4.0, 8.0, 6.0, 0x3A3650);
        x.rect(px - 3.0, y + 9.0, 6.0, 2.0, if lit > 0.3 { PURE } else { iron });
    }
}
/// A wall of amplifiers, the drums on their riser, the floor, and a front with bulbs.
fn boards(x: &mut Px, t: f64, team: bool, b: f64, lit: f64) {
    amp(x, (3.0, 110.0, 24.0, 40.0), b);
    amp(x, (133.0, 110.0, 24.0, 40.0), b);
    amp(x, (5.0, 88.0, 20.0, 24.0), b);
    if !team {
        amp(x, (135.0, 88.0, 20.0, 24.0), b);
    }
    x.rect(95.0, 146.0, 46.0, 6.0, 0x4A3A6A);
    x.rect(95.0, 146.0, 46.0, 1.0, 0x8E7ABE);
    drums(x, 118.0, 146.0, b);
    if !team && t > SONG - 4.0 * BEAT && t < LAST + 0.1 {
        for (q, k) in [(-1.0, beat(t + BEAT / 2.0)), (1.0, b)] {
            let h = k * 7.0;
            x.line(118.0 + q * 20.0, 106.0 + h * 0.2, 118.0 + q * 10.0, 112.0 + h, 0xF1DDB0);
        }
    }
    for y in 150..168 {
        x.rect(0.0, y as f64, 160.0, 1.0, blend(0x7A5230, 0x4A2E22, (y - 150) as f64 / 18.0));
    }
    x.rect(0.0, 150.0, 160.0, 1.0, 0xC99A62);
    for i in 0..9 {
        let q = i as f64 - 4.0;
        x.line(80.0 + q * 17.0, 151.0, 80.0 + q * 25.0, 167.0, 0x5A3A28);
    }
    x.with(|x| {
        x.alpha(0.45);
        x.oval(80.0, 158.0, 24.0, 4.0, 0x0A0614);
    });
    x.oval(80.0, 157.0, 22.0, 4.0, blend(0x7A5230, 0xFFE3A0, 0.4 * lit));
    x.rect(0.0, 168.0, 160.0, 3.0, 0x2A2030);
    x.rect(0.0, 171.0, 160.0, 20.0, 0x6A1830);
    for i in 0..32 {
        x.rect(i as f64 * 5.0 + 1.0, 171.0, 2.0, 20.0, 0x8E2442);
    }
    for i in 0..16 {
        let on = (i + (t * 6.0) as i32) % 3 == 0 || t > LAST && t < BOW;
        x.disc(5.0 + i as f64 * 10.0, 169.5, 1.6, if on { 0xFFF1B8 } else { 0xA87814 });
    }
}
/// The hands of the crowd along the text field, some with a telephone in them.
fn crowd(x: &mut Px, t: f64, b: f64) {
    let low = keys(t, &[(1.2, 40.0), (2.0, 0.0), (OUT - 0.2, 0.0), (OUT + 0.3, 40.0)]);
    let up = if t > LAST && t < BOW + 0.5 { 5.0 } else { 0.0 };
    for i in 0..19 {
        let n = i as f64;
        let px = n * 9.0 - 1.0 + 3.0 * rnd(n);
        let to = px + (t * TAU / BEAT / 2.0 + n * 0.25).sin() * 3.4;
        let y = 176.0 - rnd(n + 9.0) * 7.0 - up - b * 2.0 + low;
        let c = [0x0F0B1A, 0x171028, 0x1E1534][i % 3];
        x.line_by(px, 192.0 + low, to, y + 4.0, c, 5.0);
        x.disc(to, y + 2.0, 3.6, c);
        if i % 6 == 2 {
            x.rect(to - 2.0, y - 5.0, 5.0, 7.0, 0x2A2540);
            x.rect(to - 1.0, y - 4.0, 3.0, 5.0, 0x9FD8FF);
        } else {
            for q in 0..4 {
                x.rect(to - 3.0 + q as f64 * 2.0, y - 3.0 - f64::from(q == 1 || q == 2), 1.0, 4.0, c);
            }
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let d = dim(t);
    if d <= 0.0 {
        return;
    }
    let b = if plays(t) { beat(t) } else { 0.0 };
    let lit = keys(t, &[(1.3, 0.0), (1.8, 1.0), (OUT - 0.1, 1.0), (OUT + 0.2, 0.0)]);
    hall(&mut l.b, t, lit);
    l.b.with(|x| {
        x.shift(0.0, r(stage(t)));
        boards(x, t, cx.team, b, lit);
    });
    crowd(&mut l.m, t, b);
    if t > LAST && t < OUT + 0.6 {
        // fountains of sparks, then paper
        for x in [34.0, 126.0] {
            for i in (0..34).filter(|_| t < LAST + 1.1) {
                let n = i as f64;
                let u = ((t - LAST) * 1.5 + rnd(n)) % 1.0;
                l.b.rect(x + (rnd(n + 7.0) - 0.5) * 26.0 * u, 150.0 - 54.0 * (u * 2.1).sin() * (0.6 + 0.5 * rnd(n + 3.0)), 1.0, 2.0, if i % 3 > 0 { 0xFFD94A } else { PURE });
            }
        }
        for i in 0..70 {
            let n = i as f64;
            let u = (t - LAST - 0.4 * rnd(n)) / (2.1 + rnd(n + 2.0));
            if u > 0.0 && u < 1.0 {
                l.f.rect(rnd(n + 20.0) * 160.0 + 6.0 * (t * 4.0 + n).sin(), 44.0 + u * 150.0, if (i + (t * 9.0) as usize) % 3 > 0 { 2.0 } else { 1.0 }, 2.0, LAMPS[i % 5]);
            }
        }
    }
    for x in [&mut l.b, &mut l.m, &mut l.f] {
        x.clear(0.0, 189.0, 160.0, 26.0);
    }
    l.b.thin(d);
}
/// The dark goes on behind the names, with a light over each backing singer.
fn shelf(t: f64, cx: &Cx, x: &mut Px) {
    let d = dim(t);
    if d <= 0.0 {
        return;
    }
    x.rect(0.0, 0.0, 160.0, 36.0, 0x08060F);
    for (i, s) in cx.seats.iter().enumerate().skip(3) {
        let (px, late) = (s.x / CP, i as f64 * 0.15);
        let on = keys(t, &[(1.6 + late, 0.0), (1.9 + late, 1.0), (OUT, 1.0), (OUT + 0.4, 0.0)]);
        if on <= 0.0 {
            continue;
        }
        for j in 0..36 {
            let w = 3.0 + j as f64 * 0.33;
            let mut a = -w;
            while a < w {
                if (bay(r(px + a) as i32, j) + 0.5) / 16.0 < 0.34 * on {
                    x.dot(px + a, j as f64, LAMPS[i % 5]);
                }
                a += 1.0;
            }
        }
        x.rect(px - 3.0, 0.0, 6.0, 3.0, STEEL);
    }
    x.thin(d);
}

// ------------------------------------------------------------------------------------- the words ---

/// The answer on the board: each word, where its middle is, and how big they all are. A long answer gets smaller letters and
/// more lines; what still doesn't fit is left off.
fn lyrics(g: &G) -> (Vec<(String, f64, f64)>, f64) {
    const ROOM: f64 = 342.0;
    let text = crate::bubble::plain(&g.cx.said.text);
    let all: Vec<String> = text.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).take(40).map(String::from).collect();
    for (size, step, most) in [(27.0, 33.0, 2), (20.0, 25.0, 3), (15.5, 19.0, 4)] {
        let last = most == 4;
        let mut words = all.clone();
        loop {
            if last {
                words.iter_mut().for_each(|w| *w = crate::chat::fit(w, size as f32, ROOM as f32 * 0.9));
            }
            let wide: Vec<f64> = words.iter().map(|w| g.wide(w, true, size)).collect();
            let gap = size / 3.0;
            let lines = |room: f64| {
                let (mut l, mut x): (Vec<usize>, f64) = (vec![0], -gap);
                for (i, w) in wide.iter().enumerate() {
                    if x + gap + w > room && x > 0.0 {
                        l.push(i);
                        x = -gap;
                    }
                    x += gap + w;
                }
                l
            };
            let many = lines(ROOM).len();
            if many <= most && wide.iter().all(|w| *w <= ROOM) {
                // (as even as they can be with that many lines)
                let widest = wide.iter().copied().fold(0.0, f64::max);
                let room = (0..).map(|i| widest + i as f64 * 6.0).find(|q| *q >= ROOM || lines(*q).len() == many).unwrap_or(ROOM).min(ROOM);
                let from = lines(room);
                let mut out = vec![];
                for (j, a) in from.iter().enumerate() {
                    let b = from.get(j + 1).copied().unwrap_or(words.len());
                    let all = wide[*a..b].iter().sum::<f64>() + gap * (b - a).saturating_sub(1) as f64;
                    let mut x = 224.0 - all / 2.0;
                    let y = 196.5 + (j as f64 - (from.len() - 1) as f64 / 2.0) * step - (27.0 - size) * 0.36;
                    for i in *a..b {
                        out.push((words[i].clone(), x + wide[i] / 2.0, y));
                        x += wide[i] + gap;
                    }
                }
                return (out, size);
            }
            if !last {
                break;
            }
            words.pop();
            if let Some(w) = words.last_mut() {
                *w = format!("{}\u{2026}", w.trim_end_matches(['\u{2026}', '.', ',']));
            }
        }
    }
    (vec![], 27.0)
}
/// The lit board that comes down with the words on it, and the ball.
fn board(t: f64, _: &Cx, g: &mut G) {
    if !(1.0..=OUT + 0.5).contains(&t) {
        return;
    }
    g.only(0.0, TOP, CW, FOOT - TOP);
    g.shift(0.0, keys(t, &[(1.0, -60.0), (1.75, 0.0), (OUT - 0.1, 0.0), (OUT + 0.5, -60.0)]) * CP - 6.0);
    for x in [70.0, 378.0] {
        g.rect(x, 100.0, 3.0, 42.0, STEEL);
    }
    g.rect(34.0, 136.0, 380.0, 98.0, 0x3A2A10);
    g.rect(37.0, 139.0, 374.0, 92.0, 0xD9A441);
    g.rect(43.0, 145.0, 362.0, 80.0, 0x120C20);
    for i in 0..32 {
        for q in 0..2 {
            let on = (i + q + (t * 7.0) as i32) % 3 == 0;
            g.rect(39.0 + i as f64 * 11.8, if q == 1 { 227.0 } else { 139.5 }, 5.0, 4.0, if on { 0xFFF6D0 } else { 0x8A6420 });
        }
    }
    g.with(|g| {
        g.alpha(0.035);
        for i in 0..14 {
            g.rect(43.0, 148.0 + i as f64 * 5.6, 362.0, 1.0, PURE);
        }
    });
    let (l, size) = lyrics(g);
    // (more words than beats: several to a beat)
    let beats = l.len().min(BEATS);
    for (i, (w, x, y)) in l.iter().enumerate() {
        let a = SONG + (i * beats) as f64 / l.len() as f64 * BEAT;
        let k = ease((t - a + 0.04) / 0.14);
        g.with(|g| {
            g.shift(*x, *y);
            let s = 1.0 + 0.16 * (size / 27.0).powi(2) * hill(t, a - 0.05, a + 0.3);
            g.scale(s, s);
            if k > 0.1 {
                g.with(|g| {
                    g.alpha(0.11 * k);
                    for (dx, dy) in [(-3.0, 0.0), (3.0, 0.0), (0.0, -3.0), (0.0, 3.0), (-1.5, -1.5), (1.5, 1.5), (-1.5, 1.5), (1.5, -1.5)] {
                        g.text(w, dx, dy, true, size, 0xFFB03C, Al::Mid);
                    }
                });
            }
            g.text(w, 0.0, 0.0, true, size, blend(0x6E6590, 0xFFE79A, k), Al::Mid);
        });
    }
    if beats > 0 && t > SONG - 0.5 && t < LAST {
        let u = (t - SONG) / BEAT;
        let i = u.floor().clamp(-1.0, beats as f64 - 1.0);
        let v = cl(u - i);
        let at = |b: usize| {
            let q = &l[(b * l.len()).div_ceil(beats).min(l.len() - 1)];
            (q.1, q.2)
        };
        let first = at(0);
        let (a, z) = if i < 0.0 { ((first.0 - 40.0, first.1), first) } else { (at(i as usize), at((i as usize + 1).min(beats - 1))) };
        let hop = if i as i64 == beats as i64 - 1 { 0.0 } else { 20.0 * (PI * v).sin() };
        let small = (size / 27.0).max(0.6);
        let (x, y) = (mix(a.0, z.0, v), mix(a.1, z.1, v) - 23.0 + (27.0 - size) * 0.5 - hop);
        for (rad, c, d) in [(7.0, 0x8E1E3A, 0.0), (5.6, 0xFF4F7E, 0.0), (2.0, 0xFFD0DC, 2.0)].map(|(r, c, d)| (r * small, c, d * small)) {
            g.oval(x - d, y - d, rad, rad, c);
        }
    }
}
/// Notes that float up from the backing singers.
fn notes(t: f64, cx: &Cx, g: &mut G) {
    if cx.others() < 4 {
        return;
    }
    let mut x = Px::new(SW, SH + SHELF);
    x.shift(0.0, SHELF as f64);
    for (i, s) in cx.seats.iter().enumerate().skip(3) {
        for j in 0..4 {
            let a = SONG + (j * 2 + i % 2) as f64 * BEAT;
            let u = t - a;
            if u <= 0.0 || u >= 1.0 || a >= LAST {
                continue;
            }
            let (px, y, c) = (s.x / CP + 8.0 + 5.0 * (u * 6.0 + j as f64).sin(), -6.0 - 22.0 * u, LAMPS[(i + j) % 5]);
            x.alpha(1.0 - u * u);
            x.oval(px, y, 2.0, 1.6, c);
            x.rect(px + 1.0, y - 7.0, 1.0, 7.0, c);
            x.rect(px + 1.0, y - 7.0, 4.0, 1.0, c);
        }
    }
    g.full(&x);
}

// ------------------------------------------------------------------------------------- everybody ---

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(1.0, 0.0), (1.85, 1.0), (OUT - 0.1, 1.0), (OUT + 0.8, 0.0)]);
    let w = keys(t, &[(1.7, 0.0), (2.1, 1.0), (OUT - 0.35, 1.0), (OUT - 0.05, 0.0)]);
    e.size = mix(1.0, 0.6, w);
    if t > SONG - 0.1 && t < LAST {
        e.x += k * 7.0 * sway(t);
        e.roll += 0.05 * sway(t);
        e.y -= k * 5.0 * beat(t);
    }
    e.y -= 18.0 * hill(t, LAST - 0.05, LAST + 0.5);
    let bow = keys(t, &[(BOW - 0.15, 0.0), (BOW + 0.2, 1.0), (BOW + 0.4, 1.0), (BOW + 0.65, 0.0)]);
    e.y += 30.0 * bow;
    e.open *= 1.0 - 0.85 * bow;
    e.blink(t, 2.2);
    e.joyful(t, LAST, BOW - 0.3, 0.0);
    let mut a = Actor::at(cx.go(k, 224.0, 124.0 * CP, mix(cx.home.s, GS, w), 0.0), e, Whose::Lead);
    if w > 0.0 {
        let (x, y) = middle(&e);
        a.under = Some(Box::new(move |p| {
            p.alpha(w);
            p.stamp(&robe(0xE9E4F5, 1.0), x, y + 8.0);
            for i in 0..16 {
                let n = i as f64;
                p.dot(x - 17.0 + rnd(n) * 34.0, y + 19.0 + rnd(n + 5.0) * 20.0, if (t * 8.0 + n * 2.0).sin() > 0.3 { GOLD } else { PURE });
            }
            face(p, x, y, 34.0);
        }));
        a.over = Some(Box::new(move |p| {
            p.alpha(w);
            let u = r(16.0 * (1.0 - w));
            p.stamp(&quiff(0x3A3F7E), x, y + 2.0 - u);
            shades(p, x, y - u, 0x8E6BFF);
            microphone(p, 82.0, 103.0, keys(t, &[(2.0, 5.0), (2.4, -5.0)]) + 2.0 * (t * 3.0).sin());
        }));
    }
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, mut q) in std::mem::take(l).into_iter().enumerate() {
        let (n, c) = (i as f64, CLOTHES[i]);
        let (a, z) = (1.25 + n * 0.12, [0.4, 0.0, -0.45, 0.0, 0.0][i]);
        let w = keys(t, &[(a + 0.5, 0.0), (a + 0.85, 1.0), (OUT - 0.2 + z, 1.0), (OUT + 0.1 + z, 0.0)]);
        let k = if i < 3 { keys(t, &[(a, 0.0), (a + 0.85, 1.0), (OUT + z, 1.0), (OUT + 0.85 + z, 0.0)]) } else { 0.0 };
        if plays(t) {
            q.e.y -= 5.0 * beat(t + if i % 2 == 1 { BEAT / 2.0 } else { 0.0 }) * w;
        }
        q.e.y -= 14.0 * hill(t, LAST, LAST + 0.5);
        let bow = keys(t, &[(BOW - 0.1 + n * 0.03, 0.0), (BOW + 0.25, 1.0), (BOW + 0.42, 1.0), (BOW + 0.68, 0.0)]);
        q.e.y += 16.0 * bow;
        q.e.open *= 1.0 - 0.8 * bow;
        let head = move |p: &mut Px, x: f64, y: f64, u: f64| {
            p.stamp(&quiff(c), x, y + 2.0 - u);
            shades(p, x, y - u, BRIGHT[i]);
        };
        let clothes = move |p: &mut Px, x: f64, y: f64| {
            p.stamp(&robe(c, 1.0), x, y + 8.0);
            face(p, x, y, 34.0);
        };
        match i {
            0 => {
                q.place(cx, i, w, k, (118.0, 104.0), 0.5, -24.0);
                wearing(&mut q, w, clothes, move |p, x, y, u| {
                    head(p, x, y, u);
                    for (v, late) in [(-1.0, BEAT / 2.0), (1.0, 0.0)] {
                        let d = if plays(t) { beat(t + late) } else { 0.0 };
                        p.line_by(x + v * 24.0, y + 12.0, x + v * (13.0 + 4.0 * (1.0 - d)), y + 14.0 + d * 12.0, 0xF1DDB0, 2.0);
                    }
                });
                l.push(q);
                l.push(Actor::prop(Spot { x: 118.0 * CP, y: 104.0 * CP, s: GS }, Box::new(move |p| {
                    if k > 0.6 {
                        p.only(40.0, 95.0, 80.0, 60.0);
                        drums(p, 80.0, 122.0 + r(stage(t)), if plays(t) { beat(t) } else { 0.0 });
                    }
                })));
                continue;
            }
            1 => {
                q.place(cx, i, w, k, (38.0, 120.0), 0.52, 0.0);
                wearing(&mut q, w, clothes, move |p, x, y, u| {
                    head(p, x, y, u);
                    guitar(p, x, y, t);
                });
            }
            2 => {
                q.place(cx, i, w, k, (143.0, 92.0), 0.44, 0.0);
                wearing(&mut q, w, clothes, move |p, x, y, u| {
                    head(p, x, y, u);
                    organ(p, x, y + 24.0, t, c);
                });
            }
            _ => {
                q.stay(cx, i, w);
                if plays(t) {
                    q.e.x += w * 8.0 * sway(t);
                }
                wearing(&mut q, w, |p, x, y| face(p, x, y, 34.0), move |p, x, y, u| {
                    head(p, x, y, u);
                    p.line_by(x + 4.0, y + 17.0, x + 12.0, y + 30.0, 0x5A6078, 3.0);
                    p.disc(x + 3.0, y + 15.0, 4.0, 0xC9CEDB);
                });
            }
        }
        l.push(q);
    }
}

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(400.0, 300.0, 90.0, 500.0, 0.1, Hiss), (600.0, 110.0, 220.0, 900.0, 0.08, Square)];
    l.extend((1..=4).map(|i| ((SONG - i as f64 * BEAT) * 1000.0, 2000.0, 1800.0, 40.0, 0.13, Hiss)));
    for (i, (n, low)) in [(523.0, 131.0), (659.0, 131.0), (784.0, 175.0), (698.0, 175.0), (659.0, 196.0), (587.0, 196.0), (784.0, 131.0)].into_iter().enumerate() {
        let a = (SONG + i as f64 * BEAT) * 1000.0;
        let half = a + BEAT * 500.0;
        l.extend([(a, n, n, 370.0, 0.13, Square), (a, low, low, 210.0, 0.13, Sine), (half, low * 2.0, low * 2.0, 180.0, 0.09, Sine), (a, 150.0, 50.0, 120.0, 0.24, Sine), (half, 1700.0, 700.0, 80.0, 0.13, Hiss)]);
    }
    let a = LAST * 1000.0;
    l.extend([(a, 131.0, 131.0, 900.0, 0.18, Sine), (a, 523.0, 523.0, 900.0, 0.12, Square), (a, 659.0, 659.0, 900.0, 0.1, Square), (a, 1047.0, 1047.0, 900.0, 0.1, Square), (a, 3000.0, 900.0, 900.0, 0.18, Hiss), (a + 250.0, 900.0, 1300.0, 1600.0, 0.12, Hiss)]);
    l.extend(theme::tune(8.45, &[784.0, 1047.0], 0.08, 110.0, Sine));
    l
}
