//! Front Page: the morning briefing. A printing press rolls up over the text box, the chat goes into it, and a newspaper spins
//! out with the real words on it. Everyone reads it over its top edge, then it's folded up and thrown away.
//! (What some of the other announcements share is at the end.)

use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::GOLD;
use std::rc::Rc;

const FLY: f64 = 0.85;
const LAND: f64 = 1.5;
const ASK: f64 = 5.0;
const FOLD: f64 = 6.15;
const INK: C = 0x2A251E;
const LEAF: Tones = [0x8E8470, 0xC9BFA6, 0xE6DDC6, 0xF1EBDA, 0xFFFFFF];

pub const SCENE: Scene = Scene {
    id: "A9",
    name: "Front Page",
    when: When::Briefing,
    len: |_| 8.2,
    wait: Some((3.95, 4.7)),
    read: 1.5,
    tidy: false,
    sounds: |_| {
        let mut l = vec![];
        for a in [0.35, 0.5, 0.65, 0.8, 0.95, 1.1] {
            l.extend([(a * 1000.0, 180.0, 120.0, 50.0, 0.14, Hiss), (a * 1000.0 + 60.0, 420.0, 300.0, 30.0, 0.06, Square)]);
        }
        l.push((FLY * 1000.0, 300.0, 1600.0, 600.0, 0.13, Hiss));
        l.extend(thud(LAND));
        l.extend(tune(1.6, &[784.0, 0.0, 784.0, 988.0, 1175.0], 0.09, 90.0, Square));
        l.extend(pop(ASK));
        l.extend([(5350.0, 240.0, 300.0, 160.0, 0.09, Sine), (5560.0, 280.0, 220.0, 160.0, 0.09, Sine), (5780.0, 250.0, 330.0, 200.0, 0.09, Sine)]);
        l.extend([(6200.0, 900.0, 500.0, 120.0, 0.12, Hiss), (6450.0, 900.0, 500.0, 120.0, 0.12, Hiss)]);
        l.extend(whoosh(6.85, true, 350.0));
        l
    },
    sample: || Said::new("Monday", "Dentist At 10:30\nDry Until Four\nTwo Jobs Due Today", &["Read It To Me", "Later"], false),
    paint: |t, cx, l| {
        let d = keys(t, &[(0.1, 92.0), (0.55, 0.0), (7.35, 0.0), (7.85, 92.0)]);
        if d < 92.0 {
            press(&mut l.m, cx.c, d + if t > 0.5 && t < 7.3 { 0.5 + 0.5 * (cx.c * 40.0).sin() } else { 0.0 });
        }
    },
    words: |t, _, g| {
        for i in 0..4 {
            let late = (3 - i) as f64 * 0.07;
            let k = keys(t, &[(0.3 + late, 0.0), (0.95 + late, 1.0), (7.0, 1.0), (7.65, 0.0)]);
            if k < 1.0 {
                // (into the press, flatter and flatter)
                let y = g.place(i).1;
                g.with(|g| {
                    g.alpha(1.25 - k);
                    g.shift(224.0, y + 40.0 + (430.0 - y) * k);
                    g.scale(1.0 - 0.35 * k, 1.0 - 0.75 * k);
                    g.shift(-224.0, -y - 40.0);
                    g.msg(i);
                });
            }
        }
    },
    actor,
    team: Some(team),
    top: Some(top),
    shake: |t| jolt(t, LAND, 3.0, 10.0),
    ..USUAL
};

// ---- what they wear and hold
fn flat_cap() -> Rc<Pic> {
    pic("a09 cap", 64, 40, (32.0, 40.0), |x| {
        let t = tones(0x8A6A48);
        x.plate(0.0, 0.0, &[(-28.0, -18.0), (-27.0, -27.0), (-16.0, -35.0), (4.0, -38.0), (20.0, -33.0), (28.0, -24.0), (27.0, -17.0)], &t);
        for j in -38..-16 {
            for i in -28..28 {
                let line = (i + 60) % 8 == 0;
                if (line || (j + 60) % 7 == 0) && x.get(i as f64, j as f64).is_some() {
                    x.dot(i as f64, j as f64, if line { 0x6E5236 } else { 0xA8845C });
                }
            }
        }
        x.rect(-2.0, -39.0, 5.0, 2.0, t[1]);
        x.plate(0.0, 0.0, &[(-22.0, -18.0), (24.0, -18.0), (29.0, -13.0), (20.0, -11.0), (-16.0, -12.0)], &tones(0x6E5236));
    })
}
fn specs(x: &mut Px, c: C) {
    for s in [-1.0, 1.0] {
        x.ring_by(80.0 + s * 14.7, 81.0, (11.5, 14.5), c, 2.0);
        for i in 0..4 {
            x.dot(80.0 + s * 14.7 - 7.0 + i as f64, 73.0 - i as f64, 0xFFFFFF);
        }
    }
    x.rect(78.0, 78.0, 4.0, 3.0, c);
}
fn gold_specs(x: &mut Px) {
    for s in [-1.0, 1.0] {
        x.ring_by(80.0 + s * 14.7, 81.0, (11.5, 14.5), 0xE0A92B, 2.0);
        for i in 0..4 {
            x.dot(80.0 + s * 14.7 - 7.0 + i as f64, 74.0 - i as f64, 0xFFF3C4);
        }
    }
    x.rect(78.0, 78.0, 4.0, 2.0, 0xE0A92B);
    for a in [48.0, 107.0] {
        x.rect(a, 76.0, 6.0, 2.0, 0xB8860B);
    }
}
fn visor(x: &mut Px, c: C) {
    let t = tones(c);
    x.rect(57.0, 55.0, 46.0, 5.0, t[1]);
    x.rect(57.0, 55.0, 46.0, 1.0, t[4]);
    x.plate(80.0, 60.0, &[(-23.0, 0.0), (23.0, 0.0), (31.0, 7.0), (14.0, 5.0), (-14.0, 5.0), (-31.0, 7.0)], &t);
}
/// A wheel to turn the press with, `a` round.
fn wheel(x: &mut Px, px: f64, py: f64, a: f64) {
    x.disc(px, py, 13.0, 0x23252D);
    x.disc(px, py, 12.0, 0xB9544A);
    x.disc(px, py, 8.0, 0x23252D);
    for i in 0..4 {
        let (s, c) = (a + i as f64 * TAU / 4.0).sin_cos();
        x.line_by(px, py, px + c * 9.0, py + s * 9.0, 0xE08A7E, 2.0);
    }
    x.disc(px, py, 3.0, 0xF6D0C8);
    x.disc(px + a.cos() * 11.0, py + a.sin() * 11.0, 3.0, GOLD);
}
/// A little paper of one's own, upside down.
fn own_paper(x: &mut Px, c: C) {
    slab(x, 56.0, 94.0, 48.0, 18.0, &LEAF);
    x.rect(80.0, 94.0, 1.0, 18.0, 0xC9BFA6);
    x.rect(60.0, 108.0, 16.0, 2.0, INK);
    x.rect(84.0, 97.0, 15.0, 8.0, c);
    for j in 0..3 {
        let j = j as f64;
        x.rect(59.0, 97.0 + j * 3.0, 18.0, 1.0, 0xA89E88);
        if j < 2.0 {
            x.rect(84.0, 107.0 + j * 2.0, 15.0, 1.0, 0xA89E88);
        }
    }
}

// ---- the press
fn roller(x: &mut Px, px: f64, py: f64, rad: f64, a: f64, c: C) {
    let t = tones(c);
    x.disc(px, py, rad, t[0]);
    x.disc(px, py, rad - 1.0, t[1]);
    x.disc(px - 0.6, py - 0.8, rad - 2.0, c);
    x.disc(px - rad * 0.2, py - rad * 0.25, rad * 0.62, t[3]);
    x.disc(px, py, rad * 0.42, t[1]);
    for i in 0..6 {
        let (s, c) = (a + i as f64 / 6.0 * TAU).sin_cos();
        x.disc(px + c * rad * 0.72, py + s * rad * 0.72, (rad * 0.09).max(1.0), t[0]);
    }
    x.disc(px, py, rad * 0.2, t[4]);
    x.spark(px, py, 1.0, t[0]);
}
fn machine() -> Rc<Pic> {
    pic("a09 press", 160, 72, (0.0, 0.0), |x| {
        let green = tones(0x2F6E72);
        slab(x, 4.0, 12.0, 152.0, 46.0, &green);
        slab(x, 4.0, 8.0, 40.0, 8.0, &tones(0x3C868A));
        slab(x, 116.0, 8.0, 40.0, 8.0, &tones(0x3C868A));
        for i in 0..10 {
            let i = i as f64 * 15.6;
            x.disc(10.0 + i, 54.0, 1.5, green[0]);
            x.dot(9.0 + i, 53.0, green[4]);
        }
        x.rect(10.0, 20.0, 140.0, 30.0, 0x0D2224);
        for i in 10..150 {
            for j in 20..50 {
                dith(x, i as f64, j as f64, 0x183A3D, 0.5 - (j - 20) as f64 / 70.0);
            }
        }
        slab(x, 126.0, 24.0, 20.0, 9.0, &tones(0xF5EFDC));
        slab(x, 12.0, 24.0, 16.0, 12.0, &tones(0x23252D));
        x.disc(20.0, 30.0, 4.0, 0xF5EFDC);
        x.line(20.0, 30.0, 22.0, 27.0, 0xD8323F);
        slab(x, 0.0, 58.0, 160.0, 4.0, &tones(0x9AA3B8));
        slab(x, 0.0, 62.0, 160.0, 10.0, &tones(0x3A3F50));
    })
}
/// The whole press at work, `d` squares lower than it stands.
fn press(x: &mut Px, c: f64, d: f64) {
    let (y, a) = (126.0 + d, c * 7.0);
    x.stamp(&machine(), 0.0, y);
    let web = [(0.0, 28.0), (34.0, 19.0), (58.0, 47.0), (80.0, 16.0), (102.0, 47.0), (127.0, 20.0), (160.0, 40.0)];
    for w in web.windows(2) {
        for j in 0..3 {
            let q = y + j as f64;
            x.line(w[0].0, w[0].1 + q, w[1].0, w[1].1 + q, if j < 2 { 0xF1EBDA } else { 0xC9BFA6 });
        }
    }
    for (px, py, rad, way, c) in [(34.0, 31.0, 12.0, 1.0, 0x8A93AA), (58.0, 34.0, 13.0, -1.0, 0xB9544A), (80.0, 29.0, 13.0, 1.0, 0x8A93AA), (102.0, 34.0, 13.0, -1.0, 0xB9544A), (127.0, 31.0, 12.0, 1.0, 0x8A93AA)] {
        roller(x, px, y + py, rad, a * way, c);
    }
    for i in 0..9 {
        let n = i as f64;
        x.disc(9.0 + n * 18.0, y + 67.0, 3.0, 0x6A7188);
        x.dot(9.0 + n * 18.0 + (a + n).cos() * 2.0 - 0.5, y + 67.0 + (a + n).sin() * 2.0 - 0.5, 0xFFFFFF);
    }
    // papers on the belt
    for i in 0..6 {
        let px = (c * 46.0 + i as f64 * 32.0) % 192.0 - 20.0;
        slab(x, r(px), r(y + 53.0), 18.0, 5.0, &LEAF);
        x.rect(px + 3.0, y + 55.0, 9.0, 1.0, 0x4A4438);
    }
    x.rect(140.0, y + 3.0, 4.0, 5.0, if (c * 9.0).sin() > 0.0 { GOLD } else { 0x8A5F0C });
}

// ---- the paper: 404 by 326, folded across at 162
const CREASE: f64 = 162.0;
/// The upper or the lower half of a picture of it: the rows from `from` on.
fn half(p: &Pic, from: i32, rows: i32) -> Px {
    let mut x = Px::new(p.px.w, rows);
    x.show(&p.px, 0.0, -from as f64);
    x
}
fn sheet() -> Rc<Pic> {
    pic("a09 paper", 146, 118, (0.0, 0.0), |x| {
        x.rect(2.0, 2.0, 144.0, 116.0, 0x8E8470);
        x.rect(1.0, 1.0, 144.0, 116.0, 0xC9BFA6);
        x.rect(0.0, 0.0, 144.0, 116.0, 0xF1EBDA);
        for j in 0..116 {
            for i in 0..144 {
                let (i, j) = (i as f64, j as f64);
                dith(x, i, j, 0xE6DDC6, 0.1 + 0.5 * (j - 58.0).abs() / 116.0 * (i / 144.0));
            }
        }
        x.rect(0.0, 57.0, 144.0, 1.0, 0xDCD2B8);
    })
}
fn sun() -> Rc<Pic> {
    pic("a09 sun", 50, 36, (0.0, 0.0), |x| {
        x.rect(0.0, 0.0, 50.0, 36.0, INK);
        x.rect(1.0, 1.0, 48.0, 34.0, 0xF4E3B4);
        for i in 0..12 {
            let (s, c) = (i as f64 / 12.0 * TAU + 0.13).sin_cos();
            x.line_by(25.0 + c * 12.0, 16.0 + s * 11.0, 25.0 + c * 17.0, 16.0 + s * 15.0, 0xD98A1E, 2.0);
        }
        x.disc(25.0, 16.0, 9.5, 0xD98A1E);
        x.disc(24.5, 15.5, 8.5, 0xF5B53A);
        x.disc(22.0, 13.0, 3.0, 0xFFE9A6);
        x.rect(21.0, 14.0, 2.0, 4.0, INK);
        x.rect(27.0, 14.0, 2.0, 4.0, INK);
        x.line(22.0, 20.0, 25.0, 21.0, INK);
        x.line(25.0, 21.0, 28.0, 20.0, INK);
        for i in 1..49 {
            let h = 5.0 + 2.5 * (i as f64 * 0.17).sin();
            x.rect(i as f64, 35.0 - h, 1.0, h, if i % 3 > 0 { 0x7C9A5A } else { 0x5E7C42 });
        }
    })
}
/// One part of the briefing on the paper: its lines, where the first stands, and how far down the next is.
struct Piece {
    l: Vec<String>,
    x: f64,
    y: f64,
    size: f64,
    step: f64,
    /// grey lines under it, as there's room
    grey: bool,
}
impl Piece {
    fn bold(&self) -> bool {
        self.size > 16.0
    }
}
/// A part in lines this wide.
fn wrapped(g: &G, s: &str, size: f64, room: f64) -> Vec<String> {
    if g.wide(s, size > 16.0, size) <= room {
        return vec![s.into()];
    }
    crate::bubble::wrap(s, if size > 16.0 { size * 1.06 } else { size } as f32, room as f32).into_iter().filter(|l| !l.trim().is_empty()).map(|l| if g.wide(&l, size > 16.0, size) > room { crate::chat::fit(&l, size as f32, room as f32) } else { l }).collect()
}
/// Where all of it goes: the first part is the headline, right across; the others are under it, beside the sun, as big as they
/// can be. A lot of them have the sun's place too.
fn laid_out(g: &G, said: &Said) -> (Vec<Piece>, bool) {
    let parts: Vec<&str> = said.text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let Some((first, rest)) = parts.split_first() else { return (vec![], true) };
    let foot = if said.btn.is_empty() { 300.0 } else { 246.0 };
    let one = (18..=34).rev().map(f64::from).find(|s| g.wide(first, true, *s) <= 376.0);
    let (size, mut l) = one.map_or_else(|| (20.0, wrapped(g, first, 20.0, 376.0)), |s| (s, vec![first.to_string()]));
    // (on its own it has the paper to itself)
    let most = if rest.is_empty() { 5 } else { 2 };
    cut_to(&mut l, most);
    let step = size * 1.18;
    let top = 100.0 + (l.len() as f64 - 1.0) * step + size;
    let mut out = vec![Piece { l, x: 14.0, y: 80.0 + size, size, step, grey: false }];
    if rest.is_empty() {
        return (out, top < 140.0);
    }
    // (best each on one line)
    let tries = (18..=23).rev().map(|s| (s, true, true)).chain((13..=23).rev().map(|s| (s, true, false))).chain((10..=20).rev().map(|s| (s, false, false)));
    let mut last = vec![];
    for (size, sun, single) in tries {
        let size = f64::from(size);
        let (x, room, step) = (if sun { 170.0 } else { 14.0 }, if sun { 224.0 } else { 376.0 }, size * 1.18);
        let l: Vec<Vec<String>> = rest.iter().map(|p| wrapped(g, p, size, room)).collect();
        if single && l.iter().any(|l| l.len() > 1) {
            continue;
        }
        let tall = l.iter().map(|l| l.len() as f64 * step).sum::<f64>();
        let gap = ((foot - top - tall) / rest.len() as f64).min(56.0 - step);
        let least = 0.22 * size;
        let fits = gap >= least;
        if !fits && (size > 10.0 || sun) {
            continue;
        }
        let gap = gap.max(least);
        let mut y = top + size + 1.0;
        for l in l {
            let deep = l.len() as f64 * step;
            if y + deep - step > foot - 4.0 {
                // (no more room: the rest is only read out)
                break;
            }
            last.push(Piece { l, x, y, size, step, grey: gap > 24.0 });
            y += deep + gap;
        }
        out.append(&mut last);
        return (out, sun);
    }
    (out, false)
}
fn cut_to(l: &mut Vec<String>, most: usize) {
    if l.len() > most {
        l.truncate(most);
        if let Some(l) = l.last_mut() {
            *l = format!("{}\u{2026}", l.trim_end().trim_end_matches(['.', ',']));
        }
    }
}
/// Half of the front page, with this much of it read. `live`: its buttons can be pressed.
fn page(g: &mut G, upper: bool, read: f64, down: Option<usize>, live: bool) {
    let said = &g.cx.said;
    let here = |y: f64| (y < CREASE) == upper;
    g.px(&if upper { half(&sheet(), 0, 58) } else { half(&sheet(), 58, 60) }, 0.0, if upper { 0.0 } else { 58.0 * CP }, CP);
    if upper {
        g.word("THE DAILY BUD", 202.0, 12.0, 6.4, INK, Al::Mid);
        g.rect(12.0, 52.0, 380.0, 2.5, INK);
        g.text(&crate::chat::fit(&said.head, 13.5, 130.0), 14.0, 68.0, true, 13.0, INK, Al::Left);
        g.text("Morning Edition", 202.0, 68.0, false, 13.0, 0x5A5244, Al::Mid);
        g.text("Free, To You", 390.0, 68.0, false, 13.0, 0x5A5244, Al::Right);
        g.rect(12.0, 75.0, 380.0, 1.2, INK);
    }
    let (pieces, has_sun) = laid_out(g, said);
    // a marker pen goes over what's read out
    for (i, p) in pieces.iter().enumerate() {
        let k = cl(read * pieces.len() as f64 - i as f64);
        for (j, l) in p.l.iter().enumerate() {
            let y = p.y + j as f64 * p.step;
            if k > 0.0 && here(y - 4.0) {
                let w = if i == 0 { 376.0 } else { g.wide(l, p.bold(), p.size) + 8.0 };
                g.rect(p.x - 2.0, y - p.size * 0.86, w * k, p.size * 1.08, 0xFFD86B);
            }
        }
    }
    if has_sun {
        let s = sun();
        if upper { g.px(&half(&s, 0, 11), 14.0, 132.0, CP) } else { g.px(&half(&s, 11, 25), 14.0, 132.0 + 11.0 * CP, CP) }
    }
    for (i, p) in pieces.iter().enumerate() {
        for (j, l) in p.l.iter().enumerate() {
            let y = p.y + j as f64 * p.step;
            if here(y - 4.0) {
                g.text(l, p.x, y, p.bold(), p.size, INK, Al::Left);
            }
        }
        let y = p.y + (p.l.len() - 1) as f64 * p.step;
        if p.grey {
            g.with(|g| {
                g.alpha(0.55);
                for (dy, w) in [(9.0, 210.0), (17.0, 150.0 + 30.0 * (i % 2) as f64)] {
                    if here(y + dy) {
                        g.rect(p.x, y + dy, w, 3.0, 0x8D8470);
                    }
                }
            });
        }
    }
    if !upper {
        if !said.btn.is_empty() {
            g.rect(12.0, 246.0, 380.0, 1.2, INK);
            buttons(g, 14.0, 260.0, 320.0, 0x4A4438, down, live);
        }
        g.text("Page 1", 388.0, 281.0f64.max(if said.btn.is_empty() { 312.0 } else { 0.0 }), false, 12.0, 0x5A5244, Al::Right);
    }
}
fn top(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(FLY, 0.0), (LAND, 1.0)]);
    let off = ease((t - 6.85) / 0.5);
    if k <= 0.0 || off >= 1.0 {
        return;
    }
    let s = mix(0.08, 1.0, k) * (1.0 - 0.3 * off);
    g.shift(mix(300.0, 224.0, k) - 430.0 * off, mix(470.0, 346.0, k) - 60.0 * (PI * cl((t - FLY) / (LAND - FLY))).sin() - 120.0 * off);
    g.turn(mix(-TAU * 2.0, -0.012, k) - 4.0 * off);
    g.scale(s * keys(t, &[(FOLD + 0.32, 1.0), (FOLD + 0.6, 0.5)]), s);
    let down = cx.press(t, ASK, ASK + 0.3);
    let read = cl((t - 5.2) / 0.9);
    // the bottom half folds up over the top one, then it folds side to side
    let u = if t < FOLD { 0.0 } else { ease((t - FOLD) / 0.3) };
    g.shift(-202.0, -163.0 + 81.0 * ease(u));
    page(g, true, read, None, false);
    g.shift(0.0, CREASE);
    g.scale(1.0, (PI * u).cos());
    if u < 0.5 {
        g.shift(0.0, -CREASE);
        page(g, false, read, down, t < FOLD && k > 0.9);
    } else {
        g.rect(0.0, 0.0, 403.0, CREASE, 0xE2D9C2);
        for i in 0..4 {
            for j in 0..11 {
                g.rect(16.0 + i as f64 * 96.0, 16.0 + j as f64 * 12.0, if j % 5 == 4 { 50.0 } else { 82.0 }, 4.0, 0xA89E88);
            }
        }
    }
}

/// Eyes that go along the lines while it's read out.
fn along(t: f64) -> f64 {
    if t > 5.2 && t < 6.1 { 11.0 * ((t - 5.2) * TAU / 0.45).sin() * ((t - 5.2) * 5.0).min(1.0) * ((6.1 - t) * 5.0).min(1.0) } else { 0.0 }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let p = Spot { x: 224.0, y: 166.0, s: 0.56 };
    let p = path(t, &[(0.45, cx.home), (1.35, p), (6.95, p), (7.75, cx.home)]);
    e.y += keys(t, &[(1.7, 0.0), (2.0, 6.0), (2.7, 6.0), (2.95, 0.0), (3.6, 0.0), (3.9, 6.0), (4.7, 6.0), (4.95, 0.0)]);
    e.x += if t > 1.9 && t < 2.8 { 7.0 * ((t - 1.9) / 0.9 * TAU).sin() } else { 0.0 } + along(t);
    e.blink(t, 3.05);
    e.blink(t, 4.98);
    e.joyful(t, 3.1, 3.5, 5.0);
    e.joyful(t, 6.8, 7.6, 8.0);
    let k = cl((t - 1.05) / 0.35).min(1.0 - cl((t - 7.0) / 0.35));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        if k > 0.0 {
            gold_specs(x);
            wear(x, &flat_cap(), k);
        }
    }));
    a
}
/// Two turn the wheels of the press, then everyone reads over the top edge with the leader; the fifth has a paper of its own,
/// upside down.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let Some(last) = l.len().min(4).checked_sub(1) else { return };
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let turns = i == 0 || i == last;
        let w = worn(t, if turns { 0.62 } else { 1.45 }, 6.85, if turns { 0 } else { i });
        if i > 3 {
            q.e.y += 6.0 * keys(t, &[(2.0, 0.0), (2.3, 1.0), (6.6, 1.0), (6.9, 0.0)]) * (1.0 - q.e.joy);
            q.e.x += along(t);
            let e = q.e;
            q.over = Some(Box::new(move |x| {
                don(x, &e, w, |x| {
                    visor(x, c);
                    specs(x, light(c, 0.25));
                });
                don_from(x, &EYES, worn(t, 1.8, 6.8, 0), 14.0, |x| own_paper(x, c));
            }));
            continue;
        }
        let seats: [&[f64]; 4] = [&[138.0], &[138.0, 310.0], &[56.0, 138.0, 310.0], &[56.0, 138.0, 310.0, 392.0]];
        let (px, side) = (seats[last][i], if i > 0 { 392.0 } else { 56.0 });
        let a = if turns { keys(t, &[(0.3 + n * 0.05, 0.0), (0.9 + n * 0.05, 1.0)]) } else { keys(t, &[(1.25 + n * 0.08, 0.0), (2.0 + n * 0.08, 1.0)]) };
        let b = if turns { keys(t, &[(1.5, 0.0), (2.05, 1.0)]) } else { 1.0 };
        let o = keys(t, &[(6.95 + n * 0.05, 1.0), (7.7 + n * 0.05, 0.0)]);
        q.near(cx, i, a * o, mix(if turns { side } else { px }, px, b), mix(if turns { 338.0 } else { 169.0 }, 169.0, b), 0.41, 0.0, if o < 1.0 { 0 } else if turns { 1 } else { 2 });
        let k = a * b * o;
        q.e.y += k * (1.0 - q.e.joy) * keys(t, &[(2.1, 0.0), (2.3 + n * 0.05, 7.0), (3.0, 7.0), (3.2, 0.0), (3.7, 0.0), (3.9, 7.0), (4.8, 7.0), (5.0, 3.0)]);
        q.e.x += along(t) * k;
        if i == last {
            q.e.x += 9.0 * k * bump(t, 3.5, 4.6);
        }
        if b < 1.0 {
            q.e.y += 9.0 * a * (1.0 - b) + 4.0 * (t * 16.0).sin() * a * (1.0 - b);
            q.e.x += if i > 0 { -6.0 } else { 6.0 } * a * (1.0 - b);
        }
        q.e.y += k * 8.0 * bump(t, 6.75, 7.1);
        let e = q.e;
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| {
                visor(x, c);
                if t > 1.3 {
                    specs(x, light(c, 0.25));
                }
            });
            if turns {
                don_from(x, &EYES, worn(t, 0.72, 1.45, 0), 16.0, |x| wheel(x, if i > 0 { 56.0 } else { 104.0 }, 113.0, if i > 0 { -1.0 } else { 1.0 } * t * 8.0));
            }
        }));
    }
}

// ------------------------------------------------- what several of the announcements share ---

/// From place to place, at rest at each.
pub fn path(t: f64, l: &[(f64, Spot)]) -> Spot {
    let k = |f: fn(&Spot) -> f64| keys(t, &l.iter().map(|p| (p.0, f(&p.1))).collect::<Vec<_>>());
    Spot { x: k(|p| p.x), y: k(|p| p.y), s: k(|p| p.s) }
}
/// A hat that comes down onto the eyes, square by square. `k` 0 to 1.
pub fn wear(x: &mut Px, hat: &Pic, k: f64) {
    if k > 0.0 {
        x.stamp(hat, 80.0, 80.0 - 16.0 * (1.0 - ease(k)));
        x.thin(k * 1.4);
    }
}
/// One square, if the pattern has it at this strength.
pub fn dith(x: &mut Px, px: f64, y: f64, c: C, a: f64) {
    if (bay(px as i32, y as i32) + 0.5) / 16.0 < a {
        x.dot(px, y, c);
    }
}
/// A box, lit from the top left.
pub fn slab(x: &mut Px, px: f64, y: f64, w: f64, h: f64, t: &Tones) {
    x.plate(px, y, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)], t);
}
/// Notes one after another, `step` ms each (nought: a rest).
pub fn tune(at: f64, l: &[f64], loud: f64, step: f64, what: crate::grp::update::Noise) -> Notes {
    l.iter().enumerate().filter(|n| *n.1 > 0.0).map(|(i, n)| (at * 1000.0 + i as f64 * step, *n, *n, step * 0.85, loud, what)).collect()
}
/// The announcement's buttons as part of the scenery, no wider than `room`; all but the first are this colour.
pub fn buttons(g: &mut G, x: f64, y: f64, room: f64, c: C, down: Option<usize>, live: bool) {
    let l = &g.cx.said.btn;
    let wide = l.iter().map(|s| g.wide(s, true, 14.0) + 39.0).sum::<f64>() - 9.0;
    let k = (room / wide).min(1.0);
    g.with(|g| {
        g.shift(x, y + 17.0 * (1.0 - k));
        g.scale(k, k);
        let mut x = 0.0;
        for (i, s) in l.iter().enumerate() {
            let w = g.wide(s, true, 14.0) + 30.0;
            g.round(x, 0.0, w, 34.0, 17.0, Some(if down == Some(i) { 0x7D63FF } else if i > 0 { c } else { PURPLE }), None);
            g.text(s, x + 15.0, 22.0, true, 14.0, 0xFFFFFF, Al::Left);
            if live {
                g.tap(i, x, 0.0, w, 34.0);
            }
            x += w + 9.0;
        }
    });
}
