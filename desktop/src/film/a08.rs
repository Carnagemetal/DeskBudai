//! Passport Control: Claude Code asks for something, and a border desk checks its papers. Nothing gets through until the button
//! is pressed: then the stamp comes down, green or amber, and the barrier goes up, or stays shut and there's a biscuit for the way
//! home. One of the others goes over the luggage, one looks after the barrier, and the rest hold up passports of their own.

use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE};
use crate::grp::update::theme;
use std::rc::Rc;

/// The answer, the stamp, the barrier, and the end of it.
const ASK: f64 = 5.0;
const HIT: f64 = 5.42;
const GO: f64 = 6.05;
const OUT: f64 = 7.35;
const GREEN: C = 0x1F8A52;
const RUST: C = 0xB86A0C;
/// The passport in squares, and where it folds.
const WIDE: f64 = 152.0;
const FOLD: f64 = 33.0;

pub const SCENE: Scene = Scene {
    id: "A8",
    name: "Passport Control",
    when: When::Allow,
    len: |_| 8.6,
    wait: Some((3.5, 4.9)),
    read: 1.15,
    tidy: false,
    sounds,
    sample: || Said::new("Claude Code wants to run", "cargo test --release\nin the DeskBudai folder", &["Allow", "Deny"], false),
    jolt: Some(|t, cx| if t > HIT && cx.pressed.is_some() { 5.0 * (-(t - HIT) * 9.0).exp() } else { 0.0 }),
    words: |t, _, g| {
        let k = keys(t, &[(0.35, 1.0), (0.75, 0.0), (7.55, 0.0), (8.1, 1.0)]);
        g.all_by(|_| (k, 0.0, 0.0));
    },
    paint,
    mid: Some(passport),
    actor,
    team: Some(team),
    ..USUAL
};

/// Whether it may, once that's been said.
pub(super) fn verdict(cx: &Cx) -> Option<bool> {
    cx.pressed.map(|b| b == 0)
}

// ---------------------------------------------------------------------------------------- the desk ---

fn cap(c: C) -> Rc<Pic> {
    pic(&format!("A8cap{c}"), 64, 40, (32.0, 40.0), |x| {
        x.plate(0.0, 0.0, &[(-29.0, -27.0), (-21.0, -35.0), (0.0, -39.0), (21.0, -35.0), (29.0, -27.0), (21.0, -18.0), (-21.0, -18.0)], &tones(c));
        x.rect(-21.0, -21.0, 42.0, 5.0, 0x121A38);
        x.rect(-21.0, -17.0, 42.0, 1.0, GOLD);
        x.plate(0.0, 0.0, &[(-21.0, -16.0), (21.0, -16.0), (16.0, -11.0), (7.0, -9.0), (-7.0, -9.0), (-16.0, -11.0)], &[0x05060C, 0x0C0F1C, 0x151A2C, 0x2A3150, 0x8FA0D8]);
        x.disc(0.0, -27.0, 5.0, 0x8A5F0C);
        x.disc(0.0, -27.0, 4.0, GOLD);
        x.rect(-2.0, -29.0, 1.0, 3.0, 0x3A2800);
        x.rect(1.0, -29.0, 1.0, 3.0, 0x3A2800);
    })
}
/// Behind the glass: a dark room with stamps on a shelf and a clock.
fn booth() -> Rc<Pic> {
    pic("A8booth", 160, 100, (0.0, 0.0), |x| {
        x.rect(48.0, 4.0, 64.0, 46.0, 0x141A30);
        for j in 4..50 {
            for i in 48..112 {
                if (bay(i, j) + 0.5) / 16.0 < 0.75 - (i as f64 - 80.0).hypot((j as f64 - 14.0) * 1.2) / 52.0 {
                    x.dot(i as f64, j as f64, 0x232D52);
                }
            }
        }
        x.rect(51.0, 12.0, 13.0, 1.0, 0x6B4A2C);
        for i in 0..4 {
            x.rect(52.0 + i as f64 * 3.0, 13.0, 1.0, 3.0, 0xC9921A);
            x.disc(52.5 + i as f64 * 3.0, 17.0, 1.0, 0xF0BE45);
        }
        x.disc(102.0, 16.0, 6.0, 0x6B4A2C);
        x.disc(102.0, 16.0, 5.0, 0xF5EFDC);
        for (a, b, w, h, c) in [(102.0, 12.0, 1.0, 4.0, 0x222222), (102.0, 16.0, 3.0, 1.0, 0x222222), (52.0, 30.0, 10.0, 8.0, 0xF1DDB0), (53.0, 31.0, 8.0, 1.0, 0xC0563F), (53.0, 33.0, 6.0, 1.0, 0x8A7A5A), (53.0, 35.0, 7.0, 1.0, 0x8A7A5A)] {
            x.rect(a, b, w, h, c);
        }
    })
}
fn desk() -> Rc<Pic> {
    pic("A8desk", 160, 102, (0.0, 0.0), |x| {
        let (wood, green) = (tones(0xA5663A), tones(0x3F6E63));
        x.rect(0.0, 71.0, 160.0, 31.0, 0x2C2F3C);
        for j in 71..102 {
            for i in 0..160 {
                if (bay(i, j) + 0.5) / 16.0 < 0.55 - (j - 71) as f64 / 60.0 {
                    x.dot(i as f64, j as f64, 0x4A4E60);
                }
            }
        }
        x.rect(0.0, 71.0, 160.0, 1.0, 0x7B8098);
        for i in 0..8 {
            x.rect(i as f64 * 22.0 + 2.0, 95.0, 12.0, 3.0, 0xE8E3D2);
        }
        let slab = |x: &mut Px, a: f64, b: f64, w: f64, h: f64, t: &Tones| x.plate(a, b, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)], t);
        slab(x, 24.0, 0.0, 112.0, 7.0, &tones(0x24305C));
        x.words("PASSPORTS", 80.5, 1.0, 1.0, 0xFFE9A6, None, flat);
        slab(x, 24.0, 7.0, 25.0, 42.0, &green);
        slab(x, 111.0, 7.0, 25.0, 42.0, &green);
        x.rect(48.0, 7.0, 64.0, 2.0, wood[0]);
        x.rect(47.0, 7.0, 2.0, 42.0, wood[4]);
        x.rect(111.0, 7.0, 2.0, 42.0, wood[1]);
        // two posters, of far away places
        for (a, sky) in [(29.0, 0x94BEFF), (116.0, 0xFFC98A)] {
            x.rect(a, 13.0, 15.0, 20.0, 0x183029);
            x.rect(a + 1.0, 14.0, 13.0, 18.0, sky);
            if a < 50.0 {
                x.oval(a + 7.0, 28.0, 6.0, 5.0, 0x58A06A);
                x.disc(a + 10.0, 18.0, 2.0, PURE);
            } else {
                x.plate(a + 7.0, 31.0, &[(-6.0, 0.0), (0.0, -10.0), (6.0, 0.0)], &tones(0x8D6FD6));
                x.disc(a + 3.0, 18.0, 2.0, 0xFF6B4A);
            }
            x.rect(a + 1.0, 32.0, 13.0, 1.0, 0x0D1A16);
        }
        slab(x, 18.0, 48.0, 124.0, 5.0, &wood);
        slab(x, 24.0, 53.0, 112.0, 32.0, &tones(0x8A5230));
        for i in 0..4 {
            let a = i as f64 * 27.0;
            x.rect(29.0 + a, 58.0, 21.0, 21.0, wood[0]);
            slab(x, 30.0 + a, 59.0, 20.0, 19.0, &tones(0x7A4628));
        }
        for i in 0..14 {
            for j in 0..3 {
                x.rect(24.0 + (i * 8 + j) as f64, 82.0, 4.0, 3.0, GOLD);
            }
        }
        x.rect(52.0, 46.0, 16.0, 2.0, 0xF5EFDC);
        x.rect(54.0, 45.0, 16.0, 2.0, PURE);
        x.oval(105.0, 46.0, 3.0, 2.0, 0x8A5F0C);
        x.oval(105.0, 45.0, 2.4, 1.6, GOLD);
    })
}
/// The big rubber stamp, with this colour of ink under it.
fn stamp(ink: C) -> Rc<Pic> {
    pic(&format!("A8stamp{ink}"), 70, 70, (35.0, 68.0), |x| {
        let wood = tones(0xA5663A);
        x.plate(0.0, 0.0, &[(-30.0, -9.0), (30.0, -9.0), (30.0, 0.0), (-30.0, 0.0)], &tones(0x23252D));
        x.rect(-29.0, -2.0, 58.0, 2.0, ink);
        x.plate_by(0.0, 0.0, &[(-26.0, -20.0), (26.0, -20.0), (30.0, -9.0), (-30.0, -9.0)], &tones(0xB4723A), 0.5, 0.25);
        x.plate(0.0, 0.0, &[(-7.0, -44.0), (7.0, -44.0), (10.0, -20.0), (-10.0, -20.0)], &wood);
        x.oval(0.0, -52.0, 14.0, 12.0, wood[1]);
        x.oval(-1.0, -53.0, 13.0, 11.0, 0xB4723A);
        x.oval(-5.0, -57.0, 5.0, 4.0, 0xE0A878);
        x.oval(-6.0, -59.0, 2.0, 1.4, 0xFBE3C6);
    })
}
/// Who wants to get through: a little screen on legs, with a prompt that blinks.
fn traveller(x: &mut Px, px: f64, y: f64, c: f64, walk: bool) {
    let l = if walk { (c * 14.0).sin() * 2.0 } else { 0.0 };
    x.rect(px - 4.0 + l, y - 4.0, 3.0, 4.0, 0x23252D);
    x.rect(px + 2.0 - l, y - 4.0, 3.0, 4.0, 0x23252D);
    let y = r(y - 4.0 - l.abs() * 0.5);
    x.plate(r(px), y, &[(-9.0, -14.0), (8.0, -14.0), (9.0, -13.0), (9.0, -1.0), (8.0, 0.0), (-9.0, 0.0), (-10.0, -1.0), (-10.0, -13.0)], &[0x05060A, 0x14161F, 0x1D2030, 0x30344A, 0x7B86B8]);
    x.line(px - 6.0, y - 11.0, px - 3.0, y - 8.0, 0x6BFF9A);
    x.line(px - 3.0, y - 8.0, px - 6.0, y - 5.0, 0x6BFF9A);
    if (c * 1.6) % 1.0 < 0.6 {
        x.rect(px - 1.0, y - 5.0, 5.0, 1.0, 0x6BFF9A);
    }
}
fn suitcase(x: &mut Px, px: f64, y: f64) {
    x.rect(px - 2.0, y - 10.0, 5.0, 1.0, 0x5A3416);
    x.rect(px - 2.0, y - 9.0, 1.0, 2.0, 0x5A3416);
    x.rect(px + 2.0, y - 9.0, 1.0, 2.0, 0x5A3416);
    x.plate(r(px), r(y), &[(-6.0, -8.0), (6.0, -8.0), (6.0, 0.0), (-6.0, 0.0)], &tones(0xB4723A));
    x.rect(px - 3.0, y - 8.0, 1.0, 8.0, 0xF1DDB0);
    x.rect(px + 2.0, y - 8.0, 1.0, 8.0, 0xF1DDB0);
}
/// A round biscuit with four crumbs of chocolate.
pub(super) fn biscuit(x: &mut Px, px: f64, y: f64) {
    x.disc(px, y, 4.6, 0x7A4A20);
    x.disc(px - 0.4, y - 0.5, 3.8, 0xDDA65C);
    for (a, b) in [(-2.0, -1.0), (1.0, -2.0), (0.0, 1.0), (2.0, 1.0)] {
        x.dot(px + a, y + b, 0x7A4A20);
    }
}
/// The barrier, `a` up (in radians), with its lamp.
fn barrier(x: &mut Px, a: f64, down: f64, lamp: C) {
    let (px, y) = (146.0, 195.0 + down);
    let (s, c) = a.sin_cos();
    for i in 0..84 {
        let n = i as f64;
        let col = if (i / 9) % 2 == 1 { 0xF6F6F8 } else { 0xD8323F };
        x.disc(px - c * n, y - 7.0 - s * n, 1.7, dark(col, 0.25));
        x.disc(px - c * n - 0.4, y - 7.0 - s * n - 0.6, 1.2, col);
    }
    x.plate(px, r(y), &[(-4.0, -13.0), (4.0, -13.0), (5.0, 10.0), (-5.0, 10.0)], &tones(0x5A6078));
    x.disc(px, y - 7.0, 3.0, GOLD);
    x.rect(px - 2.0, y - 16.0, 4.0, 3.0, lamp);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let down = keys(t, &[(0.2, 102.0), (0.85, 0.0), (OUT + 0.15, 0.0), (OUT + 0.8, 104.0)]);
    if down >= 102.0 {
        return;
    }
    l.m.stamp(&booth(), 0.0, 116.0 + down);
    // (in front of the leader; but the others stand in front of the desk)
    let f = if cx.team { &mut l.m } else { &mut l.f };
    f.stamp(&desk(), 0.0, 116.0 + down);
    let up = match verdict(cx) {
        Some(true) => keys(t, &[(GO, 0.0), (GO + 0.45, 1.42), (GO + 0.58, 1.34)]),
        // (it only waves)
        Some(false) => 0.13 * (hill(t, GO, GO + 0.45) + hill(t, GO + 0.45, GO + 0.9)),
        None => 0.0,
    };
    barrier(f, up, down, if verdict(cx) == Some(false) && t > HIT { GOLD } else if up > 0.2 { 0x6BFF9A } else { 0xFF4A4A });
    let x = keys(t, &[(0.75, -24.0), (1.5, 32.0)]) + match verdict(cx) {
        Some(true) => keys(t, &[(GO + 0.4, 0.0), (7.5, 158.0)]),
        // back where it came from
        Some(false) => keys(t, &[(GO + 0.7, 0.0), (7.55, -62.0)]),
        None => 0.0,
    };
    let walks = t > 0.75 && t < 1.4 || verdict(cx).is_some() && t > GO + 0.45 && t < 7.5;
    traveller(f, x, 211.0 + down, cx.c, walks);
    suitcase(f, x - 15.0, 211.0 + down);
    if verdict(cx) == Some(false) && t > GO - 0.1 {
        let u = cl((t - GO + 0.1) / 0.55);
        let hop = if walks { (cx.c * 14.0).sin().abs() } else { 0.0 };
        biscuit(f, mix(50.0, x - 1.0, u), mix(160.0, 188.0 - hop, u) - 12.0 * (PI * u).sin() + down);
    }
    if let Some(yes) = verdict(cx).filter(|_| t > ASK + 0.05 && t < HIT + 0.6) {
        let y = keys(t, &[(ASK + 0.05, -6.0), (HIT - 0.13, 62.0), (HIT, 103.0), (HIT + 0.2, 103.0), (HIT + 0.6, -6.0)]);
        l.f.stamp(&stamp(if yes { 0x2F9E63 } else { 0xD98A1E }), 121.0, y);
    }
}

// ------------------------------------------------------------------------------------ the passport ---

fn pages() -> Rc<Pic> {
    pic("A8pages", 152, 68, (0.0, 0.0), |x| {
        x.plate(0.0, 0.0, &[(2.0, 0.0), (150.0, 0.0), (152.0, 2.0), (152.0, 66.0), (150.0, 68.0), (2.0, 68.0), (0.0, 66.0), (0.0, 2.0)], &tones(0x7A2233));
        for (y, h) in [(3, 30), (34, 31)] {
            x.rect(3.0, y as f64, 146.0, h as f64, 0xF4EAD2);
            for j in y..y + h {
                for i in 3..149 {
                    let (a, b) = (i as f64, j as f64);
                    if (a * 0.16 + (b * 0.3).sin() * 1.8).sin() + (b * 0.55 + a * 0.05).sin() > 1.35 {
                        x.dot(a, b, 0xEAD9C6);
                    }
                }
            }
            x.rect(3.0, y as f64, 146.0, 1.0, PURE);
        }
        x.rect(3.0, 32.0, 146.0, 1.0, 0xCDB892);
        x.rect(3.0, 33.0, 146.0, 1.0, 0xA88F68);
        x.rect(3.0, 34.0, 146.0, 1.0, 0xD9C7A2);
        // the photo
        x.rect(7.0, 7.0, 24.0, 24.0, 0x8A7A5A);
        x.rect(8.0, 8.0, 22.0, 22.0, 0xBFD6E8);
        x.with(|x| {
            x.only(8.0, 8.0, 22.0, 22.0);
            traveller(x, 19.0, 30.0, 0.1, false);
        });
    })
}
/// It comes up from the desk, opens, and in the end goes after whoever it belongs to.
fn passport(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(0.6, 0.0), (1.05, 1.0)]);
    let open = keys(t, &[(0.8, 0.06), (1.15, 1.0), (6.75, 1.0), (7.05, 0.04)]);
    let off = keys(t, &[(6.9, 0.0), (7.45, 1.0)]);
    if k <= 0.0 || off >= 1.0 {
        return;
    }
    let fold = FOLD * CP;
    let away = match verdict(cx) {
        Some(true) => 470.0,
        Some(false) => -470.0,
        None => 0.0,
    };
    if away == 0.0 {
        g.alpha(1.0 - off);
    }
    g.shift(224.0 + away * off, mix(420.0, 225.0, k));
    g.scale(mix(0.25, 1.0, k), mix(0.25, 1.0, k));
    g.shift(-210.0, -90.0);
    g.with(|g| {
        g.only(-4.0, fold, WIDE * CP + 14.0, 110.0);
        g.pic(&pages(), 0.0, 0.0, CP);
        answer(t, cx, g);
    });
    g.with(|g| {
        g.shift(0.0, fold);
        g.scale(1.0, open);
        g.shift(0.0, -fold);
        g.only(-4.0, -4.0, WIDE * CP + 14.0, fold + 4.0);
        g.pic(&pages(), 0.0, 0.0, CP);
        request(cx, g);
    });
}
/// The page with the photo: who asks, for what, and what it says under that.
fn request(cx: &Cx, g: &mut G) {
    let said = &cx.said;
    let head = crate::chat::fit(&said.head.to_uppercase(), 13.8, 312.0);
    g.text(&head, 100.0, 28.0, true, 13.0, 0x7A2233, Al::Left);
    let (what, more) = said.text.trim().split_once('\n').unwrap_or((said.text.trim(), ""));
    // (a very long one needs all the room: better that than cut short)
    let more = if g.lines(what, 10.5, 290.0, 99).len() > 3 { String::new() } else { more.split_whitespace().collect::<Vec<_>>().join(" ") };
    // (as big as it can be, with as much of it as there's room for)
    let ways: &[(f64, usize, f64)] = if more.is_empty() { &[(19.0, 1, 30.0), (15.0, 2, 42.0), (12.5, 3, 50.0), (10.5, 4, 54.0)] } else { &[(19.0, 1, 30.0), (14.0, 2, 38.0), (10.5, 3, 39.0)] };
    let fits = |w: &&(f64, usize, f64)| g.lines(what, w.0, 290.0, 99).len() <= w.1;
    let (size, most, tall) = *ways.iter().find(fits).unwrap_or(&ways[ways.len() - 1]);
    let lines = g.lines(what, size, 290.0, most);
    g.round(98.0, 36.0, 314.0, tall, 6.0, Some(0x1B1D27), None);
    let step = size * 1.17;
    let first = 36.0 + tall / 2.0 - (lines.len() as f64 - 1.0) * step / 2.0 + size * 0.342;
    for (i, (l, _)) in lines.iter().enumerate() {
        g.text(l, 109.0, first + i as f64 * step, true, size, 0x8CF5B4, Al::Left);
    }
    if !more.is_empty() {
        let small = [14.0, 12.0, 11.0].into_iter().find(|s| (tall < 31.0 || *s < 13.0) && g.wide(&more, true, *s) < 312.0).unwrap_or(11.0);
        let l = crate::chat::fit(&more, small as f32 * 1.06, 312.0);
        g.text(&l, 100.0, if tall > 30.0 { 86.0 } else { 84.0 }, true, small, 0x3A3226, Al::Left);
    }
}
/// The other page: the buttons, and room for the stamp.
fn answer(t: f64, cx: &Cx, g: &mut G) {
    let l = &cx.said.btn;
    let rows = buttons(t, cx, g);
    if rows < 2 {
        g.text(&small_print(cx), 21.0, 171.0, false, 11.5, 0x8A7A5A, Al::Left);
    }
    if l.is_empty() {
        return;
    }
    dashes(g, 238.0, 106.0, 166.0, 62.0);
    match verdict(cx).filter(|_| t > HIT) {
        None => {
            g.text("YOUR ANSWER HERE", 321.0, 141.0, true, 12.0, 0xA8916A, Al::Mid);
        }
        Some(yes) => {
            let (c, word, y, size) = if yes { (GREEN, "ALLOWED", -12.5, 5.0) } else { (RUST, "NOT TODAY", -10.0, 4.0) };
            g.shift(321.0, 137.0);
            g.turn(-0.09);
            g.round(-81.0, -25.0, 162.0, 50.0, 5.0, None, Some((c, 4.0)));
            g.round(-75.0, -19.0, 150.0, 38.0, 3.0, None, Some((c, 1.5)));
            g.word(word, 0.0, y, size, c, Al::Mid);
        }
    }
}
/// One under the other if they don't fit next to each other. Gives how many rows that is.
fn buttons(t: f64, cx: &Cx, g: &mut G) -> usize {
    const ROOM: f64 = 210.0;
    let l = &cx.said.btn;
    let wide = |g: &G, s: &str, size: f64| g.wide(s, true, size) + 30.0;
    let one = l.iter().map(|s| wide(g, s, 14.0) + 9.0).sum::<f64>() - 9.0 <= ROOM;
    let (size, tall, step) = if one { (14.0, 34.0, 0.0) } else if l.len() < 3 { (13.0, 32.0, 38.0) } else { (12.0, 23.0, 26.0) };
    let (mut x, mut y) = (20.0, if one { 107.0 } else { 101.0 });
    let down = cx.press(t, ASK, ASK + 0.3);
    for (i, s) in l.iter().enumerate() {
        let s = crate::chat::fit(s, size as f32 * 1.06, ROOM as f32 - 30.0);
        let w = wide(g, &s, size);
        g.round(x, y, w, tall, tall / 2.0, Some(if down == Some(i) { 0x7D63FF } else if i > 0 { 0x3E4150 } else { PURPLE }), None);
        g.text(&s, x + 15.0, y + tall / 2.0 + size * 0.357, true, size, PURE, Al::Left);
        g.tap(i, x, y, w, tall);
        if one {
            x += w + 9.0;
        } else {
            y += step;
        }
    }
    if one { 1 } else { l.len() }
}
/// The line for machines at the foot of a passport: the first words of it, and signs to fill it up.
fn small_print(cx: &Cx) -> String {
    let two = |s: &str| {
        let l: Vec<String> = s.split_whitespace().map(|w| w.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase()).filter(|w| !w.is_empty()).take(2).collect();
        l.join("<")
    };
    let s = format!("P<<{}<<{}", two(&cx.said.head), two(&cx.said.text));
    format!("{s:<<32}").chars().take(32).collect()
}
fn dashes(g: &mut G, x: f64, y: f64, w: f64, h: f64) {
    let c = 0xB9A27C;
    for i in 0..((w - 8.0) / 10.0) as i32 {
        let a = x + 6.0 + i as f64 * 10.0;
        g.rect(a, y - 0.75, 5.0, 1.5, c);
        g.rect(a, y + h - 0.75, 5.0, 1.5, c);
    }
    for i in 0..((h - 8.0) / 10.0) as i32 + 1 {
        let a = y + 5.0 + i as f64 * 10.0;
        g.rect(x - 0.75, a, 1.5, 5.0, c);
        g.rect(x + w - 0.75, a, 1.5, 5.0, c);
    }
}

// --------------------------------------------------------------------------------------- everybody ---

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.35, 0.0), (1.2, 1.0), (OUT, 1.0), (OUT + 0.95, 0.0)]);
    // a long look over the papers, and another
    let up = keys(t, &[(1.35, 0.0), (1.65, 1.0), (2.35, 1.0), (2.6, 0.0), (3.1, 0.0), (3.4, 1.0), (4.0, 1.0), (4.25, 0.0)]);
    e.y -= 9.0 * up;
    e.x += up * 6.0 * ((t - 1.6) * 4.2).sin();
    e.lid = 0.28 * keys(t, &[(2.5, 0.0), (2.75, 1.0), (3.05, 1.0), (3.3, 0.0), (4.2, 0.0), (4.45, 1.0), (ASK, 1.0), (ASK + 0.2, 0.0)]);
    e.blink(t, 2.78);
    e.blink(t, 4.55);
    e.roll = 0.06 * keys(t, &[(4.2, 0.0), (4.5, 1.0), (ASK, 1.0), (ASK + 0.2, 0.0)]);
    if verdict(cx).is_some() {
        e.y += 10.0 * bump(t, HIT - 0.06, HIT + 0.25);
        e.joyful(t, 5.9, 7.3, 7.0);
    }
    let mut a = Actor::at(cx.go(k, 224.0, 424.0, 0.58, 0.0), e, Whose::Lead);
    let team = cx.team;
    a.over = Some(Box::new(move |x| {
        let c = cap(0x2C3E78);
        if team {
            let k = cl((t - 1.05) / 0.35).min(1.0 - cl((t - OUT + 0.2) / 0.35));
            if k > 0.0 {
                x.stamp(&c, 80.0, 80.0 - 16.0 * (1.0 - ease(k)));
                x.thin(k * 1.4);
            }
        } else if t > 0.95 && t < OUT + 0.15 {
            // (it was under the counter)
            x.stamp(&c, 80.0, 80.0 + keys(t, &[(0.95, 56.0), (1.3, 0.0), (OUT - 0.15, 0.0), (OUT + 0.15, 60.0)]));
        }
    }));
    a
}
fn magnifier(x: &mut Px, px: f64, y: f64) {
    x.line_by(px + 6.0, y - 6.0, px + 16.0, y - 18.0, 0x3A2A20, 4.0);
    x.line_by(px + 6.0, y - 7.0, px + 15.0, y - 18.0, 0xA5663A, 2.0);
    x.ring_by(px, y, (9.5, 9.5), 0x5F430A, 3.0);
    x.ring(px, y, 9.5, 0xF0BE45);
    for i in 0..12 {
        let (s, c) = (3.4 + i as f64 * 0.1).sin_cos();
        x.dot(px + c * 6.0, y + s * 6.0, 0xDDF1FF);
    }
}
/// A whistle, blown or not.
fn whistle(x: &mut Px, blown: bool, c: f64) {
    x.rect(73.0, 96.0, 12.0, 5.0, 0x8A5F0C);
    x.rect(73.0, 96.0, 12.0, 4.0, 0xF0BE45);
    x.rect(73.0, 96.0, 7.0, 1.0, 0xFFF3C4);
    x.disc(71.0, 100.0, 4.0, 0xC9921A);
    x.disc(71.0, 100.0, 1.4, 0x3A2800);
    if blown {
        for j in [-1.0, 0.0, 1.0] {
            x.line(65.0, 100.0 + j * 4.0, 58.0 - 2.0 * (c * 40.0).sin(), 100.0 + j * 8.0, 0xFFE9A6);
        }
    }
}
/// A passport of one's own, open, with a tick in it, or a clock (another day), or nothing yet.
fn booklet(x: &mut Px, c: C, mark: Option<bool>) {
    let paper = [0xCDB892, 0xE4D6B8, 0xF4EAD2, 0xF8F0DC, PURE];
    x.shift(0.0, -5.0);
    let cover = tones(c);
    x.plate(80.0, 97.0, &[(-17.0, -1.0), (0.0, 1.0), (0.0, 15.0), (-17.0, 13.0)], &cover);
    x.plate(80.0, 97.0, &[(0.0, 1.0), (17.0, -1.0), (17.0, 13.0), (0.0, 15.0)], &cover);
    x.plate(80.0, 98.0, &[(-15.0, -1.0), (-1.0, 1.0), (-1.0, 12.0), (-15.0, 10.0)], &paper);
    x.plate(80.0, 98.0, &[(1.0, 1.0), (15.0, -1.0), (15.0, 10.0), (1.0, 12.0)], &paper);
    x.rect(68.0, 100.0, 6.0, 6.0, 0xBFD6E8);
    x.rect(69.0, 102.0, 1.0, 3.0, BLACK);
    x.rect(72.0, 102.0, 1.0, 3.0, BLACK);
    match mark {
        Some(true) => {
            x.line_by(85.0, 104.0, 87.0, 106.0, GREEN, 2.0);
            x.line_by(87.0, 106.0, 92.0, 100.0, GREEN, 2.0);
        }
        Some(false) => {
            x.ring(88.0, 103.0, 4.0, RUST);
            x.line(88.0, 103.0, 88.0, 101.0, RUST);
            x.line(88.0, 103.0, 90.0, 103.0, RUST);
        }
        None => (0..3).for_each(|j| x.rect(84.0, 101.0 + j as f64 * 3.0, 9.0, 1.0, 0xCDB892)),
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let shock = if cx.pressed.is_some() { bump(t, HIT - 0.04, HIT + 0.3) } else { 0.0 };
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        match i {
            0 => {
                let w = worn(t, 1.05, 6.95, 0);
                let k = keys(t, &[(0.4, 0.0), (1.12, 1.0), (7.1, 1.0), (7.85, 0.0)]);
                let a = keys(t, &[(1.7, 0.0), (2.2, 1.0), (2.9, 0.2), (3.6, 1.0), (4.4, 0.0), (4.9, 0.6), (GO, 0.6), (GO + 0.4, 1.0)]);
                q.near(cx, i, k, 66.0, 498.0, 0.4, 0.0, 1);
                q.e.x += k * mix(-9.0, 5.0, a);
                q.e.y += k * 8.0 * (1.0 - q.e.joy) + 6.0 * shock;
                let e = q.e;
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| x.stamp(&cap(c), 80.0, 80.0));
                    don_from(x, &EYES, w, 20.0, |x| magnifier(x, mix(50.0, 76.0, a) + (clock * 3.0).sin(), 132.0 - 3.0 * (clock * 2.3).sin()));
                }));
            }
            1 => {
                let w = worn(t, 1.05, 6.5, 0);
                let k = keys(t, &[(0.5, 0.0), (1.25, 1.0), (6.75, 1.0), (7.45, 0.0)]);
                let round = keys(t, &[(3.0, 0.0), (3.25, 1.0), (3.9, 1.0), (4.15, 0.0)]);
                q.near(cx, i, k, 354.0, 494.0, 0.36, 0.0, 2);
                if t < GO {
                    q.e.y -= k * 8.0 * (1.0 - round);
                }
                q.e.x -= k * round * 12.0;
                q.e.y += k * round * 7.0;
                if let Some(yes) = verdict(cx) {
                    let up = hill(t, GO - 0.02, GO + 0.62);
                    q.e.y += if yes { 22.0 } else { 9.0 } * up;
                    q.e.h *= 1.0 - if yes { 0.35 } else { 0.12 } * up;
                }
                let blown = cx.pressed.is_some() && keys(t, &[(GO - 0.2, 0.0), (GO - 0.05, 1.0), (GO + 0.5, 1.0), (GO + 0.6, 0.0)]) > 0.5;
                let e = q.e;
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| x.stamp(&cap(c), 80.0, 80.0));
                    don_from(x, &e, w, 8.0, |x| whistle(x, blown, clock));
                }));
            }
            _ => {
                q.e.y += 8.0 * shock;
                let (e, w, held) = (q.e, worn(t, 1.05, 7.2, i), worn(t, 1.3, 7.2, i));
                let mark = verdict(cx).filter(|_| t > HIT + 0.05 + i as f64 * 0.06);
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| x.stamp(&cap(c), 80.0, 80.0));
                    don_from(x, &EYES, held, 14.0, |x| booklet(x, c, mark));
                }));
            }
        }
    }
}

fn sounds(cx: &Cx) -> Notes {
    let mut l = whoosh(0.2, true, 500.0);
    l.push((850.0, 140.0, 70.0, 130.0, 0.2, Sine));
    l.extend(bing_at(1.0, 784.0));
    l.extend([2300.0, 2480.0, 4150.0, 4330.0].map(|a| (a, 500.0, 480.0, 40.0, 0.08, Hiss)));
    if let Some(yes) = verdict(cx) {
        l.extend(pop(ASK));
        l.extend(thud(HIT));
        l.push((HIT * 1000.0, 90.0, 45.0, 260.0, 0.3, Sine));
        if yes {
            l.push((6050.0, 300.0, 620.0, 450.0, 0.09, Square));
            l.extend(theme::tune(6.3, &[659.0, 784.0, 988.0], 0.09, 120.0, Square));
        } else {
            l.extend(pop(GO + 0.4));
            l.extend(theme::tune(6.5, &[587.0, 494.0, 587.0, 659.0], 0.09, 130.0, Square));
        }
    }
    l.extend(whoosh(OUT, false, 500.0));
    l
}
