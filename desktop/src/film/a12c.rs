//! Gallery Night: a long job is done. The velvet comes off, everyone claps, and the finished picture hangs on the wall with the
//! words under it. It's a little crooked: the leader puts it straight, too far the other way, and in the end it drops a little and
//! hangs right. Two of the messages are pictures on the same wall.

use super::a09::{buttons, path, slab, tune};
use super::a12b::{FACE, Place, SKIN, beam, dark_face, dress, dressed, gasp, hand, peek, see, sky, trip, with_face};
use super::bits::*;
use super::stage::Al;
use super::t06::{blink_waiting, chat_only};
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const PRESS: f64 = 5.35;
/// The velvet is pulled off; the picture drops.
const PULL: f64 = 1.4;
const FALL: f64 = 6.0;
const FRAME: C = 0xD9A24A;
const SHINE: C = 0xFFE29A;
const BLACK_CLOTH: C = 0x23252F;
const PAPER_COL: C = 0xF7F0DC;
const RED: C = 0xE2384A;

pub const SCENE: Scene = Scene {
    id: "A12C",
    name: "Gallery Night",
    when: When::Done,
    len: |_| 9.2,
    wait: Some((5.23, 5.24)),
    read: 1.9,
    sounds: |_| {
        let clap = |at: f64, n: i32, step: f64| (0..n).map(move |i| (at + i as f64 * step, 1900.0 - (i % 3) as f64 * 300.0, 900.0, 35.0, 0.09, Hiss));
        let mut l = vec![(500.0, 300.0, 500.0, 400.0, 0.06, Hiss), (PULL * 1000.0, 400.0, 1500.0, 400.0, 0.13, Hiss)];
        l.extend(tune(0.6, &[392.0, 494.0, 587.0], 0.08, 140.0, Sine));
        l.extend(clap(1780.0, 12, 62.0));
        l.extend(tune(1.8, &[784.0, 988.0, 1175.0, 1568.0], 0.08, 100.0, Square));
        l.extend([(2620.0, 500.0, 300.0, 120.0, 0.12, Square), (3580.0, 300.0, 500.0, 200.0, 0.09, Square)]);
        l.extend(pop(PRESS));
        l.extend([(FALL * 1000.0, 500.0, 200.0, 130.0, 0.1, Square), (FALL * 1000.0 + 180.0, 160.0, 60.0, 160.0, 0.28, Sine)]);
        l.extend(clap(FALL * 1000.0 + 330.0, 16, 58.0));
        l
    },
    sample: || Said::new("RENDER", "Holiday Film\nRender finished in 12 minutes", &["Open Folder", "Done"], false),
    paint,
    words,
    actor,
    team: Some(team),
    mid: Some(picture),
    shake: |t| jolt(t, FALL + 0.17, 2.4, 9.0),
    ..USUAL
};

/// How crooked it hangs.
fn tilt(t: f64) -> f64 {
    let swings = if t > 2.75 && t < 3.55 { 0.014 * (-(t - 2.75) * 5.0).exp() * ((t - 2.75) * 22.0).sin() } else { 0.0 };
    swings + keys(t, &[(2.55, 0.0), (2.75, 0.055), (3.55, 0.055), (3.8, -0.045), (FALL - 0.05, -0.045), (FALL + 0.18, 0.0)])
}
/// Everyone claps when the velvet is off, and when it hangs straight.
fn claps(t: f64, end: f64) -> bool {
    t > 1.75 && t < 2.6 || t > FALL + 0.2 && t < end
}

// ---- the room
fn room() -> Rc<Pic> {
    pic("a12c room", SW, SH, (0.0, 0.0), |x| {
        sky(x, 44, 156, &[0x2E1626, 0x42203A, 0x54284A, 0x5E2E52]);
        for j in (50..150).step_by(11) {
            for i in 0..16 {
                let px = (i * 11 + if (j / 11) % 2 == 1 { 5 } else { 0 }) as f64;
                x.rect(px, j as f64, 1.0, 3.0, 0x6E3A60);
                x.rect(px - 1.0, j as f64 + 1.0, 3.0, 1.0, 0x6E3A60);
            }
        }
        x.rect(0.0, 44.0, 160.0, 3.0, FRAME);
        x.rect(0.0, 47.0, 160.0, 1.0, 0x7A4A10);
        slab(x, 0.0, 150.0, 160.0, 7.0, &tones(0xEADBC0));
        sky(x, 157, 190, &[0x8A4A34, 0xA8623E, 0x7A3E2C]);
        for i in -3..14 {
            let i = i as f64 - 5.0;
            x.line(80.0 + i * 13.0, 157.0, 80.0 + i * 26.0, 189.0, 0x6A3424);
        }
    })
}
/// The cloth over the picture: `k` 0 it hangs there, 1 it's on the floor.
fn velvet(m: &mut Px, t: f64, k: f64) {
    let (y, w) = (46.0 + 150.0 * k * k, 1.0 - 0.35 * k);
    for i in 0..110 {
        let i = i as f64;
        let fold = (i * 0.42 + t * if k > 0.0 { 9.0 } else { 0.9 }).sin() * 0.5 + (i * 0.17 + 2.0).sin() * 0.5;
        let h = 100.0 - 26.0 * k + 3.0 * fold;
        let x = 60.0 + (i - 55.0) * w;
        let c = if fold > 0.45 { 0x9A5CD6 } else if fold > 0.0 { 0x7A3EBC } else if fold > -0.45 { 0x5E2A9A } else { 0x431C74 };
        let mut j = 0.0;
        while j < h {
            let wave = 4.0 * (i * 0.11 + j * 0.05 + t * 9.0).sin() * (k * 6.0).min(1.0);
            m.rect(x, y + j + wave, 1.0, 2.0, if j < 3.0 || j > h - 4.0 { 0xE9B63A } else { c });
            j += 1.0;
        }
    }
}
/// The picture itself: a boat at sunset, and a palm.
fn sunset() -> Rc<Pic> {
    pic("a12c sunset", 98, 46, (0.0, 0.0), |x| {
        sky(x, 0, 28, &[0x3E4AA0, 0xA8568E, 0xF08A6A, 0xFFC87A]);
        x.disc(66.0, 24.0, 8.0, 0xFFE98A);
        x.disc(66.0, 24.0, 6.5, 0xFFF6C8);
        sky(x, 28, 46, &[0xC86A7A, 0x5A4A9A, 0x2F3A7A]);
        for i in 0..14 {
            let i = i as f64;
            x.rect(60.0 + rnd(i) * 12.0 - i * 0.2, 29.0 + i, 4.0 + i * 0.6, 1.0, 0xFFD98A);
        }
        x.plate(28.0, 34.0, &[(-13.0, -2.0), (13.0, -2.0), (9.0, 4.0), (-9.0, 4.0)], &tones(0x2A1830));
        x.plate(28.0, 32.0, &[(0.0, -24.0), (13.0, -2.0), (0.0, -2.0)], &tones(0xF2F5FA));
        x.plate(27.0, 32.0, &[(0.0, -20.0), (-9.0, -2.0), (0.0, -2.0)], &tones(0xF7A6C0));
        x.plate(98.0, 46.0, &[(-34.0, 0.0), (-22.0, -9.0), (-8.0, -14.0), (0.0, -15.0), (0.0, 0.0)], &tones(0x23183A));
        x.line_by(88.0, 34.0, 84.0, 14.0, 0x23183A, 2.0);
        for a in [-2.8f64, -2.2, -1.0, -0.3, 0.2] {
            x.line_by(84.0, 14.0, 84.0 + a.cos() * 9.0, 16.0 + a.sin() * 6.0, 0x23183A, 2.0);
        }
    })
}
/// Somebody in the crowd, from behind. `hat`: a top hat, a bun, a beret, or none.
fn visitor(x: &mut Px, t: f64, now: f64, i: usize, (px, y): (f64, f64), c: C, hat: u8) {
    let lean = if t > 4.2 && t < FALL { tilt(t) * -90.0 } else { 0.0 };
    let head = px + lean * 0.6;
    x.disc(head, y, 8.0, c);
    x.plate(r(px), r(y + 6.0), &[(-9.0, 0.0), (9.0, 0.0), (15.0, 8.0), (15.0, 30.0), (-15.0, 30.0), (-15.0, 8.0)], &tones(c));
    match hat {
        1 => {
            x.rect(head - 9.0, y - 6.0, 18.0, 2.0, c);
            x.rect(head - 6.0, y - 17.0, 12.0, 12.0, c);
            x.rect(head - 6.0, y - 9.0, 12.0, 2.0, light(c, 0.25));
        }
        2 => {
            x.disc(head, y - 10.0, 5.0, c);
            x.rect(head - 1.0, y - 16.0, 3.0, 3.0, 0xFFC740);
        }
        3 => {
            x.oval(head - 1.0, y - 6.0, 11.0, 4.0, c);
            x.line_by(head + 6.0, y - 9.0, head + 13.0, y - 18.0, 0xE2607A, 2.0);
        }
        _ => {}
    }
    x.disc(head - 3.0, y - 3.0, 2.0, light(c, 0.16));
    if claps(t, 7.1) {
        let a = (now * 15.0 + i as f64).sin().abs();
        for s in [-1.0, 1.0] {
            x.oval(px + 13.0 + s * (1.0 + 3.0 * a), y - 8.0, 2.6, 3.4, 0xF0C49A);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.15, 0.0), (0.7, 1.0), (7.2, 1.0), (7.8, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let (b, m) = (&mut l.b, &mut l.m);
    b.stamp(&room(), 0.0, 0.0);
    for (x, y, w) in [(58.0, 150.0, 56.0), (134.0, 84.0, 22.0)] {
        beam(b, (x, 46.0, 5.0), (x, y, w), 0xFFE9B0, 0.3);
        b.plate(x, 44.0, &[(-5.0, 0.0), (5.0, 0.0), (4.0, 6.0), (-4.0, 6.0)], &tones(0x3A3F50));
    }
    let k = cl((t - PULL) / 0.62);
    if k < 1.0 {
        velvet(m, t, k);
        if k <= 0.0 {
            // (the cord goes tight)
            m.line(112.0, 60.0, 126.0, if t > 1.0 { 74.0 } else { 112.0 }, 0xE9B63A);
            m.oval(60.0, 146.0, 3.0, 4.0, 0xE9B63A);
        }
    }
    // the crowd along the bottom, with a gap for each of the others that comes down
    let low = 34.0 * (1.0 - keys(t, &[(0.45, 0.0), (1.0, 1.0), (7.0, 1.0), (7.5, 0.0)]));
    for (i, (x, c, hat)) in [(12.0, 0x1B1226, 3), (41.0, 0x241830, 1), (70.0, 0x1B1226, 2), (100.0, 0x241830, 0), (129.0, 0x1B1226, 1), (152.0, 0x241830, 3)].into_iter().enumerate() {
        if i == 1 && cx.others() > 0 || i == 3 && cx.others() > 1 {
            continue;
        }
        visitor(m, t, cx.c, i, (x, 177.0 + (i % 2) as f64 * 3.0 + low + 1.2 * (cx.c * 2.0 + i as f64).sin()), c, hat);
    }
    for x in [b, m] {
        chat_only(x);
        x.thin(on);
    }
}
/// The questions fade; the answers become two small pictures on the wall.
fn words(t: f64, _: &Cx, g: &mut G) {
    for i in 0..4 {
        let n = i as f64;
        let k = keys(t, &[(0.2 + n * 0.05, 0.0), (0.9 + n * 0.05, 1.0), (7.4, 1.0), (8.1, 0.0)]);
        if i % 2 == 0 {
            g.with(|g| {
                g.alpha(1.0 - k * 2.0);
                g.msg(i);
            });
            continue;
        }
        if !g.has(i) {
            continue;
        }
        let (x, y) = (326.0, if i == 1 { 150.0 } else { 210.0 });
        g.with(|g| {
            g.alpha(cl(k * 3.0 - 2.0) * if t > 7.4 { k } else { 1.0 });
            g.round(x - 9.0, y - 8.0, 114.0, 44.0, 2.0, Some(FRAME), Some((SHINE, 1.5)));
            g.round(x - 4.0, y - 3.0, 104.0, 34.0, 1.0, Some(0x1B1D27), None);
        });
        g.with(|g| {
            let small = (100.0 / g.reach(i).max(1.0)).min(0.3);
            let (from, s) = (g.place(i).1, mix(1.0, small, k));
            g.shift(mix(0.0, x - 1.0, k), mix(from, y + 2.0, k));
            g.scale(s, s);
            g.shift(0.0, -from);
            g.msg(i);
        });
    }
}

// ---- the picture on the wall, with the words under it
/// These words in lines as big as fits a place this wide and tall, how big that is, and if all of them are there.
fn fitted(g: &G, s: &str, sizes: &[f64], (room, tall): (f64, f64)) -> (f64, Vec<String>, bool) {
    let least = sizes.last().copied().unwrap_or(11.0);
    for size in sizes {
        let most = (tall / (size * 1.14)).floor().max(1.0) as usize;
        if g.wide(s, true, *size) <= room {
            return (*size, vec![s.to_string()], true);
        }
        // (one more than there may be, to see if that's needed)
        let l = g.lines(s, *size, room, most + 1);
        if l.len() <= most {
            return (*size, l.into_iter().map(|l| l.0).collect(), true);
        }
    }
    (least, g.lines(s, least, room, (tall / (least * 1.14)).floor().max(1.0) as usize).into_iter().map(|l| l.0).collect(), false)
}
fn picture(t: f64, cx: &Cx, g: &mut G) {
    let on = ease((t - 1.05) / 0.2).min(1.0 - ease((t - 7.15) / 0.45));
    if t < PULL - 0.1 || on <= 0.0 {
        return;
    }
    let k = cl((t - PULL) / 0.62);
    if k < 1.0 {
        // (what the velvet has left free)
        g.only(0.0, 120.0, CW, ((48.0 + 150.0 * k * k) * CP - 120.0).max(0.0));
    }
    g.alpha(on);
    g.shift(168.0, 134.0 + keys(t, &[(FALL, 0.0), (FALL + 0.18, 14.0)]));
    g.turn(tilt(t));
    g.shift(-168.0, 0.0);
    g.round(18.0, 3.0, 300.0, 270.0, 3.0, Some(0x8A5A10), None);
    g.round(18.0, 0.0, 300.0, 270.0, 3.0, Some(FRAME), Some((SHINE, 2.0)));
    g.round(26.0, 8.0, 284.0, 254.0, 2.0, Some(0x8A5A10), None);
    g.round(30.0, 12.0, 276.0, 246.0, 1.0, Some(PAPER_COL), None);
    g.px(&sunset().px, 31.0, 13.0, CP);
    for (x, y) in [(18.0, 0.0), (302.0, 0.0), (18.0, 254.0), (302.0, 254.0)] {
        g.round(x, y, 16.0, 16.0, 3.0, Some(SHINE), Some((0x8A5A10, 1.0)));
    }
    label(g, t, cx);
}
fn label(g: &mut G, t: f64, cx: &Cx) {
    let said = &cx.said;
    let (first, more) = said.text.trim().split_once('\n').unwrap_or((said.text.trim(), ""));
    let more = more.replace('\n', " ");
    let mut deep = if said.btn.is_empty() { 104.0 } else { 60.0 };
    let (small, m, _) = if more.is_empty() { (0.0, vec![], true) } else { fitted(g, more.trim(), &[14.5, 13.0, 11.5], (256.0, 14.0)) };
    let under = if m.is_empty() { 0.0 } else { small + 8.0 };
    const SIZES: [f64; 8] = [25.0, 22.0, 19.0, 17.0, 15.5, 14.0, 12.5, 11.5];
    let (mut size, mut l, whole) = fitted(g, first.trim(), &SIZES, (256.0, deep - under));
    let mut top = 147.0;
    if !whole {
        // (a lot of words: they have the lower part of the picture's place too)
        (top, deep) = (top - 46.0, deep + 46.0);
        g.rect(31.0, 96.0, 274.0, 50.0, PAPER_COL);
        (size, l, _) = fitted(g, first.trim(), &SIZES, (256.0, deep - under));
    }
    let step = size * 1.14;
    // (in the middle of its place)
    let mut y = top + (deep - l.len() as f64 * step - under) / 2.0 + size * 0.82;
    for l in &l {
        g.text(l, 168.0, y, true, size, 0x2A2540, Al::Mid);
        y += step;
    }
    for l in &m {
        g.text(l, 168.0, y - step + small + 8.5, true, small, 0x6A5A80, Al::Mid);
    }
    let wide = said.btn.iter().map(|s| g.wide(s, true, 14.0) + 39.0).sum::<f64>() - 9.0;
    buttons(g, if wide > 236.0 { 40.0 } else { 64.0 }, 210.0, 256.0, 0x5A5266, cx.press(t, PRESS, PRESS + 0.3), t > 2.0 && t < FALL);
    // what it's about is on a little brass plate on the frame
    let head = crate::chat::fit(&said.head.to_uppercase(), 11.0, 220.0);
    if !head.is_empty() {
        let w = g.wide(&head, true, 11.0) + 20.0;
        g.round(168.0 - w / 2.0, 255.0, w, 17.0, 2.0, Some(SHINE), Some((0x8A5A10, 1.0)));
        g.text(&head, 168.0, 267.5, true, 11.0, if said.alert { 0xA8202E } else { 0x4A2F08 }, Al::Mid);
    }
}

// ---- who's there
fn top_hat(x: &mut Px, c: C) {
    let t = tones(BLACK_CLOTH);
    x.plate_by(80.0, 66.0, &[(-15.0, -1.0), (-16.0, -27.0), (16.0, -27.0), (15.0, -1.0)], &t, 0.5, 0.2);
    x.rect(65.0, 58.0, 31.0, 5.0, c);
    x.plate(80.0, 67.0, &[(-25.0, -3.0), (25.0, -3.0), (22.0, 1.0), (-22.0, 1.0)], &t);
}
fn evening_dress(x: &mut Px) {
    x.plate(80.0, 96.0, &[(-13.0, 0.0), (13.0, 0.0), (24.0, 9.0), (27.0, 40.0), (-27.0, 40.0), (-24.0, 9.0)], &tones(BLACK_CLOTH));
    x.plate(80.0, 96.0, &[(-7.0, 0.0), (7.0, 0.0), (0.0, 22.0)], &tones(0xF1EEF8));
    x.plate(80.0, 98.0, &[(-8.0, -4.0), (0.0, 0.0), (-8.0, 5.0)], &tones(RED));
    x.plate(80.0, 98.0, &[(0.0, 0.0), (8.0, -4.0), (8.0, 5.0)], &tones(RED));
}
/// A glass of something with bubbles.
fn glass(x: &mut Px, t: f64, now: f64) {
    x.plate(112.0, 102.0, &[(-9.0, -13.0), (9.0, -13.0), (6.0, 0.0), (-6.0, 0.0)], &tones(0xDCE8F4));
    x.rect(105.0, 94.0, 14.0, 7.0, 0xFFE08A);
    x.rect(111.0, 102.0, 3.0, 10.0, 0xC6CDE6);
    x.rect(107.0, 112.0, 11.0, 2.0, 0xFFFFFF);
    hand(x, 111.0, 107.0, SKIN);
    if t > 1.6 {
        for i in 0..3 {
            x.dot(107.0 + i as f64 * 4.0, 92.0 - (now * 14.0 + i as f64 * 5.0) % 10.0, 0xFFFFFF);
        }
    }
}
/// A judge's card, held up.
fn ten(x: &mut Px, up: bool, c: C) {
    let y = if up { 84.0 } else { 100.0 };
    slab(x, 104.0, y - 12.0, 20.0, 15.0, &tones(0xF7F0DC));
    x.words("10", 114.0, y - 8.0, 2.0, c, None, flat);
    x.rect(113.0, y + 3.0, 3.0, 14.0, 0xC98A4B);
    hand(x, 113.0, y + 10.0, SKIN);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let nudge = keys(t, &[(3.2, 0.0), (3.5, 1.0), (3.8, 1.0), (4.1, 0.0)]);
    let at = Spot { x: 372.0, y: 366.0, s: 0.54 };
    let mut p = path(t, &[(0.35, cx.home), (1.1, at), (6.9, at), (8.1, cx.home)]);
    p.x -= 26.0 * nudge;
    p.y += 10.0 * bump(t, PULL - 0.15, PULL + 0.5) - 8.0 * nudge;
    see(&mut e, p, 180.0, 270.0, keys(t, &[(1.3, 0.0), (1.6, 1.0), (5.3, 1.0), (5.5, 0.0)]));
    e.lid = 0.22 * keys(t, &[(2.85, 0.0), (3.0, 1.0), (3.4, 1.0), (3.5, 0.0)]);
    e.roll = 0.28 * keys(t, &[(4.2, 0.0), (4.55, 1.0), (5.8, 1.0), (5.95, 0.0)]);
    e.joyful(t, 1.75, 2.5, 6.0);
    gasp(&mut e, keys(t, &[(FALL, 0.0), (FALL + 0.12, 1.1), (FALL + 0.35, 1.1), (FALL + 0.5, 0.0)]));
    e.joyful(t, FALL + 0.55, 7.2, 6.0);
    e.joyful(t, 8.0, 8.6, 3.0);
    e.blink(t, 5.0);
    blink_waiting(&mut e, t, cx, 5.24);
    let w = dressed(t, 0.75, 7.0, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        don(x, &e, w, evening_dress);
        dark_face(x, &e, w, FACE);
    }));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| top_hat(x, RED));
        if w > 0.6 && e.joy < 0.4 {
            // one eyeglass
            x.ring_by(94.7 + e.x / SQ, 80.0 + e.y / SQ, (11.5, 13.5), SHINE, 2.0);
        }
        if dressed(t, 1.0, 2.0, 0) + dressed(t, 3.1, 4.0, 0) > 0.0 {
            hand(x, 52.0 - 6.0 * nudge, 100.0 - 14.0 * nudge, 0xFFFFFF);
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    const ON: (f64, f64) = (0.8, 7.0);
    let now = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let w = dressed(t, ON.0, ON.1, i);
        // (they all lean over with the picture)
        let lean = |a: f64| keys(t, &[(a, 0.0), (a + 0.3, 1.0), (FALL, 1.0), (FALL + 0.3, 0.0)]);
        let (held, holds): (f64, Art) = match i {
            0 => {
                let (k, held) = trip(q, cx, i, t, &Place { x: 115.0, y: 496.0, s: 0.36, go: 0.5, back: 7.05 }, ON);
                peek(q, 170.0, 260.0, k);
                q.e.roll = 0.32 * lean(4.2) * k;
                if claps(t, 6.9) {
                    q.e.y -= 4.0 * (t * 15.0).sin().abs();
                }
                q.e.joyful(t, 1.8, 2.5, 5.0);
                q.e.joyful(t, FALL + 0.25, 7.0, 5.0);
                let apart = if claps(t, 99.0) { 8.0 * (t * 15.0).sin().abs() } else { 8.0 };
                (held, Box::new(move |x| {
                    for s in [-1.0, 1.0] {
                        hand(x, 80.0 + s * (4.0 + apart), 112.0, SKIN);
                    }
                    x.rect(72.0, 99.0, 16.0, 4.0, c);
                }))
            }
            1 => {
                let (k, held) = trip(q, cx, i, t, &Place { x: 280.0, y: 496.0, s: 0.36, go: 0.6, back: 7.0 }, ON);
                peek(q, 170.0, 260.0, k);
                q.e.roll = 0.32 * lean(4.3) * k;
                if t < 4.0 {
                    q.e.lid = q.e.lid.max(0.25 * k * keys(t, &[(2.8, 0.0), (3.0, 1.0), (3.7, 1.0), (3.9, 0.0)]));
                }
                gasp(&mut q.e, bump(t, PULL + 0.1, 2.3));
                q.e.joyful(t, FALL + 0.25, 7.0, 5.0);
                (held, Box::new(move |x| glass(x, t, now)))
            }
            _ => {
                q.e.roll = 0.3 * lean(4.25 + i as f64 * 0.05);
                q.e.joyful(t, 1.9, 2.6, 5.0);
                q.e.joyful(t, FALL + 0.25, 7.0, 5.0);
                (w, Box::new(move |x| ten(x, claps(t, 99.0), c)))
            }
        };
        with_face(q, held);
        dress(q, w, held, i < 2, move |x| top_hat(x, c), holds);
    }
}
