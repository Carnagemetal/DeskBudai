//! That's A Wrap: a long job is done. The chat turns into a film set and the clapperboard says what's in the can; then a strip
//! of film runs across and leaves the chat behind it. The others have the camera, the board, the microphone and popcorn.

use super::a09::{buttons, dith, path, slab, tune};
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::GOLD;
use std::rc::Rc;

const SNAP: f64 = 1.75;
const ASK: f64 = 5.35;
const OUT: f64 = 5.75;
const SILVER: C = 0xA9B0C6;

pub const SCENE: Scene = Scene {
    id: "A12",
    name: "That's A Wrap",
    when: When::Done,
    len: |_| 7.6,
    wait: Some((4.3, 5.2)),
    read: 1.5,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(450.0, 90.0, 70.0, 120.0, 0.2, Sine), (450.0, 2400.0, 900.0, 40.0, 0.12, Hiss), (600.0, 90.0, 70.0, 120.0, 0.2, Sine), (600.0, 2400.0, 900.0, 40.0, 0.12, Hiss)];
        l.extend(whoosh(0.8, false, 350.0));
        l.extend([(1500.0, 330.0, 300.0, 180.0, 0.1, Square), (SNAP * 1000.0, 2600.0, 700.0, 60.0, 0.3, Hiss), (SNAP * 1000.0, 900.0, 500.0, 50.0, 0.2, Square)]);
        l.extend(tune(1.95, &[523.0, 659.0, 784.0, 1047.0], 0.1, 110.0, Square));
        l.extend(pop(ASK));
        l.extend((0..10).map(|i| (OUT * 1000.0 + i as f64 * 90.0, 1800.0, 1400.0, 35.0, 0.09, Hiss)));
        l.extend(whoosh(OUT, true, 800.0));
        l
    },
    sample: || Said::new("RENDER", "Holiday Film\n12 MIN 40", &["Open Folder", "Done"], false),
    // (the set is over the words; this is only for what's spare in a very tall box)
    paint: |t, cx, l| {
        if t > 0.85 && t < OUT {
            l.b.show(&set(t, cx.c), 0.0, 0.0);
            l.b.clear(0.0, 189.0, 160.0, 26.0);
        }
    },
    words: |t, _, g| {
        if t < 0.85 {
            let k = keys(t, &[(0.25, 1.0), (0.75, 0.0)]);
            g.all_by(|_| (k, 0.0, 0.0));
        } else if t > OUT {
            for i in 0..4 {
                let (_, y, _, h) = g.place(i);
                left_of_film(t, g, y - 2.0, y + h + 2.0, true, |g| g.msg(i));
            }
        }
    },
    mid: Some(|t, cx, g| {
        if t > 0.15 && t < OUT + 1.3 {
            let mut x = set(t, cx.c);
            if t > OUT {
                x.every(|i, j, c| {
                    if (i as f64 + 0.5) * CP < edge(t, (j as f64 + 0.5) * CP) {
                        *c = [0; 4];
                    }
                });
            }
            g.with(|g| {
                g.only_chat();
                g.px(&x, 0.0, 0.0, CP);
            });
            let down = keys(t, &[(0.75, -420.0), (1.25, 10.0), (1.38, 0.0)]);
            if t > OUT {
                left_of_film(t, g, 124.0, 400.0, false, |g| board(t, cx, g, 186.0));
            } else if t > 0.75 {
                g.with(|g| {
                    if cx.team && t < 1.15 {
                        g.only(-9.0, 110.0, CW + 18.0, 500.0);
                    }
                    board(t, cx, g, 186.0 + down);
                });
            }
        }
        film(t, g, -150.0, 64.0, -300.0, [0x3F7BE0, 0xF08A5C]);
        film(t, g, 150.0, 58.0, 380.0, [0x58A06A, 0x8D6FD6]);
        film(t, g, 0.0, 108.0, 240.0, [0x5CA8D8, 0xE8A2B8]);
    }),
    actor,
    team: Some(team),
    shake: |t| jolt(t, SNAP, 4.0, 11.0),
    ..USUAL
};

// ---- the set
fn chair() -> Rc<Pic> {
    pic("a12 chair", 60, 62, (30.0, 60.0), |x| {
        let w = tones(0xA5663A);
        for q in [-1.0, 1.0] {
            for i in 0..30 {
                let n = i as f64;
                x.rect(q * (20.0 - n * 1.33) - 1.0, -n * 0.9, 3.0, 2.0, if i % 2 == 1 { w[2] } else { w[1] });
            }
            x.rect(q * 21.0 - 1.0, -54.0, 3.0, 32.0, w[2]);
            x.rect(q * 21.0 - 1.0, -54.0, 1.0, 32.0, w[4]);
            x.plate(q * 21.0, -40.0, &[(-4.0, 0.0), (5.0, 0.0), (5.0, 3.0), (-4.0, 3.0)], &w);
        }
        x.plate(0.0, -54.0, &[(-21.0, 0.0), (21.0, 0.0), (21.0, 14.0), (-21.0, 14.0)], &tones(0x2B3A66));
        x.plate(0.0, -27.0, &[(-21.0, 0.0), (21.0, 0.0), (21.0, 4.0), (-21.0, 4.0)], &tones(0x2B3A66));
    })
}
fn camera() -> Rc<Pic> {
    pic("a12 camera", 72, 84, (34.0, 82.0), |x| {
        for a in [-18.0, 18.0, 2.0] {
            x.line_by(0.0, -36.0, a, -1.0, 0x1B1D27, 3.0);
            x.line(-1.0, -36.0, a - 1.0, -1.0, 0x6A7188);
        }
        let t = tones(0x4A5068);
        slab(x, -16.0, -56.0, 29.0, 18.0, &t);
        x.rect(-13.0, -52.0, 12.0, 2.0, t[4]);
        x.disc(-7.0, -45.0, 3.0, 0x23252D);
        x.disc(-7.0, -45.0, 1.4, GOLD);
        x.plate(0.0, 0.0, &[(13.0, -53.0), (20.0, -53.0), (27.0, -57.0), (27.0, -37.0), (20.0, -41.0), (13.0, -41.0)], &tones(0x2B2F3E));
        x.rect(27.0, -55.0, 2.0, 16.0, 0x94BEFF);
        x.rect(-19.0, -50.0, 4.0, 5.0, 0x23252D);
    })
}
fn reel(x: &mut Px, px: f64, y: f64, rad: f64, a: f64) {
    x.disc(px, y, rad, 0x14161F);
    x.disc(px, y, rad - 1.0, 0x7B8098);
    x.disc(px - 1.0, y - 1.0, rad - 3.0, SILVER);
    for i in 0..4 {
        let (s, c) = (a + i as f64 * TAU / 4.0).sin_cos();
        x.disc(px + c * rad * 0.52, y + s * rad * 0.52, rad * 0.23, 0x23252D);
    }
    x.disc(px, y, 1.5, 0x23252D);
}
fn lamp() -> Rc<Pic> {
    pic("a12 lamp", 36, 30, (18.0, 6.0), |x| {
        x.plate(0.0, 0.0, &[(-7.0, 0.0), (7.0, 0.0), (11.0, 15.0), (-11.0, 15.0)], &tones(0x3A3F50));
        for i in (-8..8).step_by(3) {
            x.rect(i as f64, 5.0, 1.0, 6.0, 0x14161F);
        }
        x.rect(-10.0, 15.0, 20.0, 3.0, 0xFFF1B8);
        for q in [-1.0, 1.0] {
            x.plate(q * 11.0, 14.0, &[(0.0, 0.0), (q * 5.0, 7.0), (q * 4.0, 8.0), (0.0, 3.0)], &tones(0x23252D));
        }
    })
}
fn beam(x: &mut Px, from: (f64, f64), to: (f64, f64), a: f64) {
    let mut y = r(from.1);
    while y < to.1 {
        let k = (y - from.1) / (to.1 - from.1);
        let (m, w) = (mix(from.0, to.0, k), mix(8.0, 38.0, k));
        let mut i = r(m - w);
        while i < m + w {
            dith(x, i, y, 0xFFE9B0, a * (1.0 - 0.55 * k) * (1.0 - (i - m).abs() / w * 0.55));
            i += 1.0;
        }
        y += 1.0;
    }
}
/// The dark behind it, and the curtains at its sides.
fn curtains() -> Rc<Pic> {
    pic("a12 curtains", SW, SH, (0.0, 0.0), |x| {
        x.rect(0.0, 44.0, 160.0, 145.0, 0x12101C);
        for i in 0..160 {
            for j in 44..168 {
                let (i, j) = (i as f64, j as f64);
                dith(x, i, j, 0x251C3A, 0.55 - (i - 80.0).abs() / 190.0 - (168.0 - j) / 420.0);
            }
        }
        for i in 0..14 {
            for a in [i, 159 - i] {
                x.rect(a as f64, 44.0, 1.0, 126.0, if i % 5 < 2 { 0x7A2233 } else if i % 5 < 4 { 0x5A1828 } else { 0xB8324A });
            }
        }
    })
}
fn set(t: f64, c: f64) -> Px {
    let mut b = Px::new(SW, SH);
    let on = keys(t, &[(0.15, 0.0), (0.8, 1.0)]);
    if on <= 0.0 {
        return b;
    }
    let y = 60.0 * (1.0 - on);
    b.stamp(&curtains(), 0.0, 0.0);
    b.thin(on);
    for j in 0..24 {
        b.rect(0.0, 167.0 + y + j as f64, 160.0, 1.0, if j < 1 { 0xC98A4B } else if j % 7 == 6 { 0x4A2C18 } else { 0x7A4A2A });
    }
    for j in 0..4 {
        for i in 0..5 {
            b.rect(((i * 37 + j * 17) % 160) as f64, 168.0 + j as f64 * 7.0 + y, 1.0, 6.0, 0x4A2C18);
        }
    }
    // two lamps swing in and come on
    let swing = [keys(t, &[(0.5, 0.9), (1.0, 0.0)]), keys(t, &[(0.65, -0.9), (1.15, 0.0)])];
    let lit = [keys(t, &[(0.45, 0.0), (0.7, 1.0)]), keys(t, &[(0.6, 0.0), (0.85, 1.0)])];
    for (i, (x, to, away)) in [(26.0, 112.0, 10.0), (134.0, 48.0, 150.0)].into_iter().enumerate() {
        beam(&mut b, (x, 62.0), (mix(to, away, swing[i].abs()), 176.0 + y), 0.25 * lit[i]);
    }
    b.oval(80.0, 177.0 + y, 62.0, 6.0, 0xA06A3C);
    b.stamp(&camera(), 30.0, 188.0 + y);
    reel(&mut b, 20.0, 124.0 + y, 9.0, c * 3.0);
    reel(&mut b, 38.0, 125.0 + y, 8.0, c * 3.0);
    b.rect(46.0, 128.0 + y, 2.0, 2.0, if (c * 1.5) % 1.0 < 0.5 { 0xFF4A4A } else { 0x5A1422 });
    b.stamp(&chair(), 126.0, 190.0 + y);
    b.rect(0.0, 44.0, 160.0, 2.0, 0x23252D);
    for i in (0..160).step_by(8) {
        let i = i as f64;
        b.line(i, 46.0, i + 4.0, 50.0, 0x4A5068);
        b.line(i + 4.0, 50.0, i + 8.0, 46.0, 0x4A5068);
    }
    b.rect(0.0, 50.0, 160.0, 1.0, 0x6A7188);
    let high = keys(t, &[(0.2, -26.0), (0.6, 0.0)]);
    for (x, s, a) in [(26.0, swing[0], -0.32), (134.0, swing[1], 0.32)] {
        b.with(|b| {
            b.shift(x, 51.0 + high);
            b.turn(s * 0.6 + a);
            b.stamp(&lamp(), 0.0, 0.0);
        });
    }
    b.clear(0.0, 0.0, 160.0, 44.0);
    b
}

// ---- the clapperboard
fn slate() -> Rc<Pic> {
    pic("a12 slate", 134, 72, (0.0, 0.0), |x| {
        slab(x, 0.0, 0.0, 134.0, 72.0, &[0x0B0C12, 0x1F222D, 0x262A37, 0x303545, 0x7B8098]);
        for (a, b, w, h) in [(4.0, 17.0, 126.0, 1.0), (4.0, 34.0, 126.0, 1.0), (4.0, 49.0, 126.0, 1.0), (76.0, 35.0, 1.0, 14.0)] {
            x.rect(a, b, w, h, 0xE8E3D2);
        }
        for (a, b) in [(2.0, 2.0), (131.0, 2.0), (2.0, 69.0), (131.0, 69.0)] {
            x.dot(a, b, SILVER);
        }
    })
}
/// One of the two striped sticks at the top of it.
fn stick(upper: bool) -> Rc<Pic> {
    pic(if upper { "a12 stick 1" } else { "a12 stick 0" }, 134, 12, (0.0, 0.0), |x| {
        for j in 0..12 {
            for i in 0..134 {
                let pale = (i + if upper { j } else { 12 - j } + 200) % 22 < 11;
                x.dot(i as f64, j as f64, match (pale, j < 1) {
                    (true, true) => 0xFFFFFF,
                    (true, _) => 0xF2EEE2,
                    (_, true) => 0x4A5068,
                    _ => 0x14161F,
                });
            }
        }
        x.rect(0.0, 11.0, 134.0, 1.0, 0x05060A);
    })
}
/// The biggest these words can be in this much room.
fn big(g: &G, s: &str, from: f64, least: f64, room: f64) -> f64 {
    let w = g.wide(s, true, from);
    if w > room { (from * room / w).max(least) } else { from }
}
/// Words chalked on as big as they can be, and cut off if they're still too wide.
fn chalk(g: &mut G, s: &str, x: f64, y: f64, (from, least): (f64, f64), room: f64) {
    let size = big(g, s, from, least, room);
    let s = if g.wide(s, true, size) > room + 1.0 { crate::chat::fit(s, size as f32 * 1.08, room as f32) } else { s.into() };
    g.text(&s, x, y, true, size, 0xF6F3E8, Al::Left);
}
/// The whole board with its corner here, the words chalked on it.
fn board(t: f64, cx: &Cx, g: &mut G, y: f64) {
    let (x, said) = (36.0, &cx.said);
    g.px(&slate().px, x, y, CP);
    g.px(&stick(false).px, x, y - 28.0, CP);
    g.with(|g| {
        g.shift(x + 6.0, y - 28.0);
        g.turn(keys(t, &[(1.15, -0.05), (1.5, -0.25), (SNAP - 0.1, -0.28), (SNAP, 0.0)]));
        g.px(&stick(true).px, -6.0, -31.0, CP);
    });
    for j in -6..=6 {
        // (the hinge, line by line)
        let w = (36.0 - (j * j) as f64).sqrt();
        g.rect(x + 9.0 - w, y - 28.0 + j as f64, 2.0 * w, 1.0, SILVER);
    }
    chalk(g, &said.head.to_uppercase(), x + 16.0, y + 33.0, (24.0, 13.0), 218.0);
    g.text("SCENE 1  TAKE 1", x + 358.0, y + 31.0, true, 13.0, SILVER, Al::Right);
    let (first, second) = said.text.split_once('\n').unwrap_or((&said.text, ""));
    title(g, first.trim(), x + 16.0, y);
    chalk(g, second.replace('\n', " ").trim(), x + 16.0, y + 126.0, (25.0, 13.0), 190.0);
    if t > SNAP {
        g.word("DONE", x + 290.0, y + 106.0, 5.4, 0x6BFF9A, Al::Mid);
    } else {
        g.text("ROLLING", x + 290.0, y + 125.0, true, 18.0, if (t * 1.5) % 1.0 < 0.5 { 0xFF8A8A } else { 0xA85A5A }, Al::Mid);
    }
    buttons(g, x + 16.0, y + 152.0, 343.0, 0x3E4150, cx.press(t, ASK, ASK + 0.3), t > 1.3 && t < OUT);
}
/// What it was: in one line as big as it can be, or in two or three.
fn title(g: &mut G, s: &str, x: f64, y: f64) {
    let size = big(g, s, 31.0, 0.0, 343.0);
    if size >= 20.0 {
        g.text(s, x, y + 83.0, true, size, 0xFFE08A, Al::Left);
        return;
    }
    let two = g.lines(s, 17.0, 343.0, 9);
    let (size, l) = if two.len() < 3 { (17.0, two) } else { (13.0, g.lines(s, 13.0, 343.0, 3)) };
    let step = size * 1.16;
    let from = y + 73.0 + size * 0.35 - (l.len() as f64 - 1.0) / 2.0 * step;
    for (i, (l, _)) in l.iter().enumerate() {
        g.text(l, x, from + i as f64 * step, true, size, 0xFFE08A, Al::Left);
    }
}

// ---- the strips of film that run across
fn edge(t: f64, y: f64) -> f64 {
    curve(t, 0.0, y)
}
/// Where a strip's middle is, this far down.
fn curve(t: f64, off: f64, y: f64) -> f64 {
    keys(t, &[(OUT, -300.0), (OUT + 1.3, 760.0)]) + off + 46.0 * (y / 105.0 + t * 5.0 + off * 0.02).sin() - y * 0.12
}
/// Draw this only on one side of the middle strip, from `y` to `to`. (It's in bands: the strip is over their steps.)
fn left_of_film(t: f64, g: &mut G, y: f64, to: f64, left: bool, f: impl Fn(&mut G)) {
    let mut a = y;
    while a < to {
        let b = (a + 24.0).min(to);
        let x = edge(t, (a + b) / 2.0);
        if if left { x > -9.0 } else { x < CW + 9.0 } {
            g.with(|g| {
                if left { g.only(-20.0, a, x + 20.0, b - a) } else { g.only(x, a, CW + 40.0 - x, b - a) }
                f(g);
            });
        }
        a = b;
    }
}
fn film(t: f64, g: &mut G, off: f64, w: f64, speed: f64, cols: [C; 2]) {
    let x0 = curve(t, off, 0.0) - 46.0 * (t * 5.0 + off * 0.02).sin();
    if t <= OUT || !(-140.0..=690.0).contains(&x0) {
        return;
    }
    let up = if g.cx.team { -150.0 } else { -40.0 };
    let mut y = up;
    while y < 640.0 {
        g.rect(curve(t, off, y) - w / 2.0, y, w, 4.4, 0x0C0D13);
        y += 4.0;
    }
    // (what runs along it goes round every so often)
    let on = |step: f64| (t * speed) % step;
    let mut n = (up / 16.0).floor();
    while n * 16.0 < 640.0 {
        let y = n * 16.0 + 2.0 + on(16.0);
        let q = curve(t, off, y);
        g.rect(q - w / 2.0 + 4.0, y, 6.0, 8.0, 0xD9D3C0);
        g.rect(q + w / 2.0 - 10.0, y, 6.0, 8.0, 0xD9D3C0);
        n += 1.0;
    }
    for n in (if g.cx.team { -3 } else { -1 })..8 {
        let y = n as f64 * 88.0 + on(88.0);
        let wide = w - 28.0;
        g.with(|g| {
            g.shift(curve(t, off, y + 36.0), y + 36.0);
            g.turn((curve(t, off, y + 12.0) - curve(t, off, y + 60.0)).atan2(48.0));
            g.rect(-wide / 2.0, -36.0, wide, 72.0, cols[(n + 8) as usize % 2]);
            if wide > 50.0 {
                frame(g, wide, (n + 8) % 3);
            }
        });
    }
}
/// One picture of the film: a sun, or somebody looking out of it.
fn frame(g: &mut G, wide: f64, what: i32) {
    g.rect(-wide / 2.0, 18.0, wide, 18.0, 0xC98A4B);
    if what == 0 {
        g.oval(8.0, -8.0, 14.0, 14.0, 0xFFE08A);
        return;
    }
    g.round(-22.0, -18.0, 44.0, 32.0, 6.0, Some(0), None);
    for s in [-1.0, 1.0] {
        g.oval(s * 8.0, -2.0, 4.0, if what == 1 { 7.0 } else { 2.0 }, 0xFFFFFF);
    }
}

// ---- who's there
fn beret() -> Rc<Pic> {
    pic("a12 beret", 68, 40, (34.0, 40.0), |x| {
        x.plate(0.0, 0.0, &[(-29.0, -19.0), (-32.0, -26.0), (-25.0, -33.0), (-6.0, -37.0), (13.0, -34.0), (25.0, -26.0), (25.0, -18.0), (14.0, -14.0), (-18.0, -14.0)], &tones(0xB8324A));
        x.rect(-20.0, -16.0, 40.0, 3.0, 0x5A1422);
        x.rect(-4.0, -39.0, 2.0, 4.0, 0x7A2233);
    })
}
/// A megaphone, and its noise when it's shouted into (`sh`).
fn megaphone(x: &mut Px, t: f64, sh: f64, up: f64) {
    let (px, y) = (54.0 - 2.0 * sh, 96.0 + 10.0 * (1.0 - up));
    for i in 0..25 {
        let n = i as f64;
        let h = 6.0 + n * 0.95;
        x.rect(px - n, y - h / 2.0 - n * 0.35, 1.0, h, if i > 21 { 0xB8324A } else if i % 16 < 2 { 0xF6F6F8 } else { 0xE8E3D2 });
        x.rect(px - n, y + h / 2.0 - n * 0.35 - 2.0, 1.0, 2.0, 0xA79F88);
    }
    x.rect(px, y - 3.0, 4.0, 6.0, 0x4A5068);
    x.rect(px - 6.0, y + 3.0, 3.0, 6.0, 0x4A5068);
    if sh > 0.4 {
        let u = (t * 3.0) % 1.0;
        for q in [-1.0, 0.0, 1.0] {
            x.line_by(px - 29.0 - u * 4.0, y - 9.0 + q * 10.0, px - 35.0 - u * 5.0, y - 10.0 + q * 14.0, GOLD, 2.0);
        }
    }
}
fn cap(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 80.0, &[(-22.0, -17.0), (-20.0, -27.0), (-10.0, -34.0), (8.0, -34.0), (19.0, -28.0), (22.0, -17.0)], &t);
    x.plate(80.0, 80.0, &[(14.0, -20.0), (31.0, -17.0), (31.0, -14.0), (14.0, -15.0)], &tones(dark(c, 0.25)));
    x.rect(58.0, 62.0, 45.0, 3.0, t[1]);
    x.rect(79.0, 45.0, 3.0, 2.0, t[4]);
}
fn headphones(x: &mut Px, c: C) {
    for i in -29..30 {
        let y = 69.0 - 14.0 * (1.0 - (i as f64 / 30.0).powi(2)).sqrt();
        x.rect(80.0 + i as f64, y, 1.0, 4.0, 0x3A3F50);
        x.dot(80.0 + i as f64, y, SILVER);
    }
    for s in [-1.0, 1.0] {
        x.plate(80.0 + s * 31.0, 80.0, &[(-5.0, -12.0), (5.0, -12.0), (5.0, 8.0), (-5.0, 8.0)], &tones(c));
        x.rect(80.0 + s * 26.0 - 1.0, 69.0, 3.0, 18.0, 0x23252D);
    }
}
/// The microphone on its pole.
fn microphone(x: &mut Px, now: f64) {
    let s = (now * 2.0).sin();
    x.line_by(126.0, 104.0, 121.0, 46.0 + s, 0x14161F, 4.0);
    x.line_by(125.0, 104.0, 120.0, 46.0 + s, SILVER, 2.0);
    for a in 0..20 {
        let h = if !(3..=16).contains(&a) { 3.0 } else { 4.5 };
        x.rect(108.0 + a as f64, 42.0 + s - h, 1.0, h * 2.0, if a % 2 == 1 { 0x6A7188 } else { 0x8D95AB });
    }
    x.rect(109.0, 39.0 + s, 15.0, 1.0, 0xC9CEDE);
}
fn popcorn(x: &mut Px, px: f64, y: f64, now: f64, flies: bool, c: C) {
    for (a, b) in [(-7.0, -15.0), (-2.0, -17.0), (4.0, -16.0), (8.0, -14.0), (1.0, -14.0), (-5.0, -13.0)] {
        x.disc(px + a, y + b, 2.4, 0xE6CF8A);
        x.disc(px + a, y + b - 1.0, 1.8, 0xFFF6D8);
    }
    x.plate(px, y, &[(-10.0, -13.0), (10.0, -13.0), (7.0, 2.0), (-7.0, 2.0)], &[0x8E8470, 0xE8E3D2, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF]);
    for i in (-8..9).step_by(5) {
        x.rect(px + i as f64, y - 12.0, 2.0, 13.0, c);
    }
    for i in 0..2 {
        let u = (now * 0.9 + i as f64 * 0.5) % 1.0;
        if flies {
            x.disc(px + if i > 0 { -7.0 } else { 7.0 } * u - (px - 80.0) * 0.5 * u, y - 17.0 - 34.0 * u + 34.0 * u * u, 1.8, 0xFFF6D8);
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let p = Spot { x: 352.0, y: 442.0, s: 0.5 };
    let p = path(t, &[(0.35, cx.home), (1.15, p), (OUT + 0.05, p), (OUT + 1.1, cx.home)]);
    let sh = keys(t, &[(1.35, 0.0), (1.55, 1.0), (1.9, 1.0), (2.2, 0.0)]);
    e.x -= 6.0 * sh;
    e.h = 1.0 - 0.2 * sh;
    e.y += 9.0 * bump(t, SNAP - 0.03, SNAP + 0.25) - 5.0 * sh;
    e.blink(t, 3.0);
    let away = keys(t, &[(2.3, 0.0), (2.6, 1.0), (3.4, 1.0), (3.7, 0.0)]);
    e.x -= 9.0 * away;
    e.y -= 7.0 * away;
    e.joyful(t, 3.8, 5.2, 7.0);
    e.joyful(t, 6.0, 6.9, 8.0);
    let k = cl((t - 1.0) / 0.35).min(1.0 - cl((t - 6.45) / 0.35));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        if k <= 0.0 {
            return;
        }
        x.stamp(&beret(), 80.0, 80.0 - 14.0 * (1.0 - ease(k)));
        let up = cl((t - 1.1) / 0.3).min(1.0 - cl((t - 5.5) / 0.3));
        if up > 0.0 {
            megaphone(x, t, sh, up);
        }
        x.thin(k * 1.4);
    }));
    a
}
/// One works the camera, one holds up the board and shuts it, one has the microphone on a pole, and the rest have popcorn on
/// the shelf.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let now = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let w = worn(t, 0.95, 6.2, i);
        let start = bump(t, SNAP - 0.03, SNAP + 0.3);
        if i > 2 {
            q.e.y += 6.0 * start;
            q.over = Some(Box::new(move |x| don_from(x, &EYES, worn(t, 1.0, 6.3, i), 14.0, |x| {
                let late = n * 0.3;
                popcorn(x, 111.0, 99.0, now + late, t + late > 2.4 && t + late < 5.6, c);
            })));
            continue;
        }
        let k = keys(t, &[(0.45 + n * 0.12, 0.0), (1.25 + n * 0.12, 1.0), (OUT + 0.1 + n * 0.06, 1.0), (OUT + 0.95 + n * 0.06, 0.0)]);
        let (px, y, s) = [(34.0, 470.0, 0.4), (186.0, 436.0, 0.4), (234.0, 502.0, 0.38)][i];
        q.near(cx, i, k, px, y, s, 0.0, 1);
        q.e.y += 9.0 * start;
        let sad = k * (1.0 - q.e.joy);
        match i {
            0 => (q.e.x, q.e.y) = (q.e.x + 12.0 * sad, q.e.y - 5.0 * sad),
            1 => {
                q.e.y -= 8.0 * sad;
                q.y += 7.0 * keys(t, &[(SNAP - 0.35, 0.0), (SNAP - 0.12, 1.0), (SNAP, -1.0), (SNAP + 0.3, 0.0)]);
            }
            _ => (q.e.x, q.e.y) = (q.e.x + 10.0 * sad, q.e.y - 7.0 * sad),
        }
        let e = q.e;
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| if i == 2 { headphones(x, c) } else { cap(x, c) });
            don_from(x, &EYES, w, if i == 1 { 8.0 } else { 10.0 }, |x| match i {
                0 => {
                    // the handle it turns
                    let (s, z) = (now * 7.0).sin_cos();
                    x.disc(112.0, 99.0, 7.0, 0x23252D);
                    x.disc(112.0, 99.0, 5.5, 0x7B8098);
                    x.line_by(112.0, 99.0, 112.0 + z * 10.0, 99.0 + s * 10.0, 0xC9CEDE, 2.0);
                    x.disc(112.0 + z * 10.0, 99.0 + s * 10.0, 3.0, GOLD);
                }
                1 => {
                    for s in [-1.0, 1.0] {
                        x.plate(80.0 + s * 36.0, 58.0, &[(-4.0, 0.0), (4.0, 0.0), (5.0, 9.0), (-5.0, 9.0)], &[0x8D86A0, 0xC6BED6, 0xF2EEF8, 0xFFFFFF, 0xFFFFFF]);
                        x.rect(80.0 + s * 36.0 - 5.0, 66.0, 10.0, 4.0, c);
                    }
                }
                _ => microphone(x, now),
            });
        }));
    }
}
