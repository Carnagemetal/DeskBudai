//! Cock-A-Doodle News: the morning briefing, live from the farmyard. The newsreader is asleep, so the leader pulls the sun up on
//! a rope. One crow blows the messages away, the headlines slide in, and finally there's an egg.

use super::a04::{idle, swing};
use super::a09::tune;
use super::a09b::*;
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::theme::gear::leaf;
use std::rc::Rc;

const ASK: f64 = 4.95;
const CROW: f64 = 1.3;
const EGG: f64 = 5.75;
/// Where the sun comes up.
const SX: f64 = 98.0;
const ROPE: C = 0xE8D9B0;
const RED: C = 0xC8293A;

pub const SCENE: Scene = Scene {
    id: "A9D",
    name: "Cock-A-Doodle News",
    when: When::Briefing,
    len: |_| 8.6,
    wait: Some((4.6, 4.93)),
    read: 1.6,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(350.0, 200.0, 140.0, 300.0, 0.07, Square)];
        l.extend((0..4).map(f64::from).map(|i| (650.0 + i * 130.0, 300.0 + i * 60.0, 360.0 + i * 60.0, 70.0, 0.09, Square)));
        l.extend([(1300.0, 500.0, 900.0, 110.0, 0.17, Square), (1430.0, 900.0, 900.0, 90.0, 0.17, Square), (1540.0, 900.0, 1300.0, 130.0, 0.17, Square), (1690.0, 1300.0, 700.0, 420.0, 0.17, Square)]);
        l.extend(tune(2.0, &[784.0, 0.0, 784.0, 988.0], 0.08, 90.0, Square));
        l.extend((0..7).map(|i| (2300.0 + i as f64 * 140.0, 500.0 + (i % 3) as f64 * 90.0, 560.0, 60.0, 0.06, Square)));
        l.extend([(3600.0, 180.0, 110.0, 500.0, 0.08, Square), (4250.0, 400.0, 900.0, 120.0, 0.1, Square)]);
        l.extend(pop(ASK));
        l.push((5350.0, 300.0, 700.0, 400.0, 0.1, Square));
        l.extend(pop(EGG));
        l.extend([(EGG * 1000.0 + 300.0, 1100.0, 800.0, 240.0, 0.08, Sine), (6700.0, 600.0, 200.0, 500.0, 0.06, Hiss)]);
        l
    },
    sample: || Said::new("Monday", "Vet At 09:30\nFog, Then Sunshine\nThree Jobs To Do", &["Read It To Me", "Later"], false),
    paint,
    words: |t, _, g| {
        for i in 0..4 {
            let n = i as f64;
            g.with(|g| {
                if t < 2.0 {
                    // the crow blows it away
                    let k = ease((t - CROW - 0.02 - n * 0.03) / 0.5);
                    let y = g.place(i).1 + 30.0;
                    g.alpha((1.1 - k) * keys(t, &[(0.2, 1.0), (0.6, 0.55), (1.25, 0.55), (1.35, 1.0)]));
                    g.shift(140.0 + 430.0 * k, y - (60.0 - n * 30.0) * k + 20.0 * (k * 9.0).sin());
                    g.turn(0.7 * k * if i % 2 > 0 { 1.0 } else { -1.0 });
                    g.shift(-140.0, -y);
                } else {
                    let b = ease((t - 7.05 - n * 0.07) / 0.6);
                    g.alpha(b);
                    g.shift(18.0 * (b * 7.0).sin() * (1.0 - b), -70.0 * (1.0 - b));
                }
                g.msg(i);
            });
        }
    },
    actor,
    team: Some(|t, cx, l| {
        crew(t, cx, l, &Crew {
            on: 0.7,
            off: 6.8,
            trip: 1.05,
            face: [false; 3],
            go: [Go { x: 266.0, y: 300.0, s: 0.34, from: 0.45, back: 6.75 }, Go { x: 34.0, y: 300.0, s: 0.32, from: 0.6, back: 6.65 }],
            does,
            hat: hen,
            holds,
        });
    }),
    mid: Some(headlines),
    shake: |t| 2.6 * keys(t, &[(CROW, 0.0), (CROW + 0.08, 1.0), (CROW + 0.5, 1.0), (CROW + 0.8, 0.0)]),
    ..USUAL
};

// ---- the farm
/// How high the hill is above row 122 here.
fn hill_at(i: f64) -> f64 {
    20.0 + 7.0 * (i * 0.035 + 1.0).sin()
}
fn farm(day: bool) -> Rc<Pic> {
    pic(if day { "a09d day" } else { "a09d night" }, 160, 215, (0.0, 0.0), |x| {
        let n = |c: C| if day { c } else { blend(c, 0x0E1638, 0.62) };
        if day {
            sky(x, 44, 122, &[0x4FA0D8, 0x8CC8E8, 0xFFE2A8, 0xFFC27A]);
            cloud(x, 30.0, 54.0, 0.8, 0xFFFFFF);
            cloud(x, 136.0, 60.0, 0.6, 0xFFF3DC);
        } else {
            sky(x, 44, 122, &[0x101A3E, 0x1C2A58, 0x2F3C70, 0x4A4A7E]);
            for i in 0..40 {
                x.dot(rnd(i as f64) * 160.0, 44.0 + rnd(i as f64 + 50.0) * 46.0, if i % 4 > 0 { 0x8E9AD0 } else { 0xFFFFFF });
            }
        }
        for i in (0..160).map(f64::from) {
            let h = hill_at(i);
            x.rect(i, 122.0 - h, 1.0, h + 72.0, n(0x5C9A5A));
            x.dot(i, 122.0 - h, n(0x9ADE7A));
        }
        // the fence
        for i in (0..160).step_by(13).map(f64::from) {
            block(x, i + 3.0, 104.0, 4.0, 18.0, n(0xF1E6D0));
            shape(x, i + 5.0, 104.0, &[(-2.0, 0.0), (0.0, -3.0), (2.0, 0.0)], n(0xF1E6D0));
        }
        x.rect(0.0, 108.0, 160.0, 2.0, n(0xF1E6D0));
        x.rect(0.0, 115.0, 160.0, 2.0, n(0xD9CDB8));
        // the barn
        block(x, 0.0, 74.0, 30.0, 48.0, n(0xB5423A));
        shape(x, 14.0, 74.0, &[(-18.0, 0.0), (-12.0, -14.0), (0.0, -21.0), (12.0, -14.0), (18.0, 0.0)], n(0x6A2A30));
        for i in (4..30).step_by(6) {
            x.rect(i as f64, 75.0, 1.0, 47.0, n(0x7E2C2A));
        }
        panel(x, 6.0, 94.0, 18.0, 28.0, n(0x7E2C2A));
        x.line_by(7.0, 95.0, 22.0, 121.0, n(0xF1E6D0), 2.0);
        x.line_by(22.0, 95.0, 7.0, 121.0, n(0xF1E6D0), 2.0);
        panel(x, 9.0, 80.0, 10.0, 8.0, if day { 0x4A2A20 } else { 0xFFD86A });
    })
}
fn sun() -> Rc<Pic> {
    pic("a09d sun", 52, 52, (26.0, 26.0), |x| {
        for i in 0..12 {
            let (s, c) = (i as f64 / 12.0 * TAU).sin_cos();
            x.line_by(c * 15.0, s * 15.0, c * 21.0, s * 21.0, 0xFFB03C, 3.0);
        }
        x.disc(0.0, 0.0, 14.0, 0xE08A1E);
        x.disc(-0.5, -0.5, 13.0, 0xFFC740);
        x.disc(-3.0, -4.0, 8.0, 0xFFE48A);
        x.rect(-5.0, -3.0, 2.0, 4.0, 0x7A4A10);
        x.rect(4.0, -3.0, 2.0, 4.0, 0x7A4A10);
        x.line(-4.0, 4.0, 0.0, 6.0, 0x7A4A10);
        x.line(0.0, 6.0, 4.0, 4.0, 0x7A4A10);
    })
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.15, 0.0), (0.65, 1.0), (7.0, 1.0), (7.55, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let day = keys(t, &[(0.8, 0.0), (1.3, 1.0)]);
    l.b.stamp(&farm(false), 0.0, 0.0);
    if day > 0.0 {
        thinned(&mut l.b, day, |x| x.stamp(&farm(true), 0.0, 0.0));
    }
    let y = keys(t, &[(0.55, 136.0), (1.2, 64.0)]) + 1.5 * swing(t, 1.2, 4.0, 18.0) + 3.0 * bump(t, 4.1, 4.4);
    let mut s = Px::new(SW, SH);
    s.glow(SX, y, 30, 0xFFE9A0, 0.6 * day);
    s.stamp(&sun(), SX, y);
    for i in (0..160).map(f64::from) {
        s.clear(i, 122.0 - hill_at(i), 1.0, 99.0);
    }
    l.b.show(&s, 0.0, 0.0);
    // the rope goes from the sun up over a pulley to whoever pulls
    l.b.line(SX, y - 14.0, SX, 48.0, ROPE);
    l.b.line(SX + 6.0, 48.0, 133.0, 96.0, ROPE);
    l.b.disc(SX + 3.0, 48.0, 4.0, 0x5E6680);
    l.b.disc(SX + 3.0, 48.0, 2.0, 0xD9DEEA);
    cock(&mut l.b, 56.0, 122.0, t, cx.c);
    desk(&mut l.b);
    if asleep(t) > 0.6 {
        zzz(&mut l.b, 72.0, 98.0, cx.c, 1.0);
    }
    if t > EGG {
        new_egg(&mut l.b, t - EGG);
    }
    crowing(&mut l.m, t - CROW);
    chat_rows(&mut l.b);
    chat_rows(&mut l.m);
    l.b.thin(on);
    l.m.thin(on);
}
/// Bales of hay with a board on them, and today's papers.
fn desk(x: &mut Px) {
    for i in 0..3 {
        let px = 22.0 + i as f64 * 40.0;
        block(x, px, 120.0, 40.0, 24.0, 0xE2B14A);
        for k in 0..46 {
            let n = k as f64;
            x.rect(px + 1.0 + rnd(n + i as f64 * 9.0) * 36.0, 122.0 + rnd(n + 80.0) * 20.0, 3.0, 1.0, if k % 3 > 0 { 0xB8842A } else { 0xFFDF8A });
        }
        for q in [10.0, 28.0] {
            x.rect(px + q, 120.0, 2.0, 24.0, 0x8A5A2C);
        }
    }
    x.rect(18.0, 117.0, 128.0, 4.0, 0x8A5A34);
    x.rect(18.0, 117.0, 128.0, 1.0, 0xD9A066);
    block(x, 64.0, 108.0, 16.0, 10.0, 0xF7F0DC);
    for q in [111.0, 113.0, 115.0] {
        x.rect(66.0, q, 11.0, 1.0, 0x8E8470);
    }
}
fn new_egg(x: &mut Px, u: f64) {
    let k = (u * 2.2).min(1.0);
    let y = 117.0 - (k * PI).sin().abs() * 12.0 * (1.0 - k * 0.4);
    x.oval(36.0, y - 6.0, 5.4, 7.0, 0xB57E5E);
    x.oval(35.5, y - 6.5, 4.6, 6.2, 0xFFE8D0);
    x.rect(33.0, y - 10.0, 2.0, 2.0, 0xFFFFFF);
    if u < 0.5 {
        for i in 0..7 {
            let (s, c) = (-PI * i as f64 / 6.0).sin_cos();
            x.line(36.0 + c * (9.0 + 16.0 * u), y - 7.0 + s * (9.0 + 16.0 * u), 36.0 + c * (12.0 + 18.0 * u), y - 7.0 + s * (12.0 + 18.0 * u), 0xFFFFFF);
        }
    }
}
/// What a crow does to the air, `u` seconds in: rings, and feathers.
fn crowing(m: &mut Px, u: f64) {
    if u > 0.0 && u < 0.75 {
        for i in 0..4 {
            let rad = (u * 2.2 + i as f64 / 4.0) % 1.0 * 62.0;
            let mut a = -0.75f64;
            while a < 0.35 && rad > 8.0 {
                m.rect(76.0 + a.cos() * rad, 76.0 + a.sin() * rad, 2.0, 2.0, 0xFFE98A);
                a += 0.03;
            }
        }
    }
    if u > 0.05 && u < 1.6 {
        for i in 0..10 {
            let n = i as f64;
            let v = (u - 0.05 - n * 0.03) / 1.4;
            if v > 0.0 && v < 1.0 {
                leaf(m, 40.0 + rnd(n) * 50.0 + 10.0 * (v * 8.0 + n).sin(), 76.0 + v * 50.0 * rnd(n + 3.0) - 14.0 * (v * 3.0).sin(), [0xF7C05C, 0xC8622E, 0xFFFFFF][i % 3]);
            }
        }
    }
}
/// How fast asleep the newsreader is.
fn asleep(t: f64) -> f64 {
    (1.0 - ease((t - 1.02) / 0.2)).max(keys(t, &[(3.35, 0.0), (3.9, 1.0), (4.25, 1.0), (4.35, 0.0)]))
}
fn cock(x: &mut Px, px: f64, y: f64, t: f64, c: f64) {
    let s = asleep(t);
    let crow = keys(t, &[(CROW - 0.12, 0.0), (CROW + 0.05, 1.0), (CROW + 0.62, 1.0), (CROW + 0.85, 0.0)]);
    let push = keys(t, &[(5.35, 0.0), (5.6, 1.0), (EGG, 1.0), (EGG + 0.08, 0.0)]);
    let (hx, hy) = (px + 4.0 * s + 6.0 * crow + (t * 60.0).sin() * push, y - 38.0 + 20.0 * s - 9.0 * crow + 3.0 * push);
    // the tail
    for (a, long, col) in [(2.55, 28, 0x1F6E6A), (2.85, 31, 0x2F9C95), (3.15, 30, 0xE58E2A), (3.45, 26, 0x2F6FC0)] {
        for i in 0..long {
            let n = i as f64;
            let (s, k) = (a + n * 0.03 + 0.06 * (c * 3.0 + a).sin()).sin_cos();
            x.disc(px - 12.0 + k * n, y - 16.0 + s * n - n * 0.35, 3.4 - n * 0.05, if i % 5 == 0 { light(col, 0.35) } else { col });
        }
    }
    shape(x, px, y, &[(-19.0, 2.0), (-19.0, -14.0), (-10.0, -24.0), (8.0, -26.0), (18.0, -14.0), (17.0, 2.0)], 0xC8622E);
    for i in 0..16 {
        x.rect(px - 14.0 + (i * 11 % 28) as f64, y - 18.0 + (i * 7 % 18) as f64, 3.0, 1.0, if i % 2 > 0 { 0xE58E4A } else { 0x8E3E1E });
    }
    for i in 0..15 {
        let u = i as f64 / 14.0;
        x.disc(mix(px + 2.0, hx, u), mix(y - 16.0, hy, u), mix(13.0, 9.0, u), if i % 3 == 0 { 0xFFD27A } else { 0xF2B04A });
    }
    x.disc(hx, hy, 10.0, 0xB8762A);
    x.disc(hx - 0.6, hy - 0.8, 9.0, 0xF7C05C);
    for (a, b, rad) in [(-6.0, -11.0, 4.0), (0.0, -13.0, 5.0), (6.0, -11.0, 4.0)] {
        x.disc(hx + a - 1.0, hy + b, rad, 0x9C1F2C);
        x.disc(hx + a - 1.5, hy + b - 0.6, rad - 1.0, 0xE2384A);
    }
    // the beak: it reads the news out
    let reads = (t > 2.0 && t < 3.3 || t > 4.5 && t < 5.3) && (c * 15.0).sin() > 0.0;
    let o = if crow > 0.3 { 6.0 } else if reads { 3.0 } else { 0.0 };
    shape(x, hx + 8.0, hy - 1.0 - o * 0.5, &[(0.0, -3.0), (11.0, 1.0), (0.0, 3.0)], 0xFFB43A);
    shape(x, hx + 8.0, hy + 3.0 + o * 0.5, &[(0.0, -2.0), (8.0, 0.0), (0.0, 2.0)], 0xD98A1E);
    x.oval(hx + 7.0, hy + 9.0 + o * 0.6, 3.0, 4.0, 0xE2384A);
    if s > 0.5 || crow > 0.4 || push > 0.5 {
        x.rect(hx - 1.0, hy - 3.0, 6.0, 1.0, 0x3A1A10);
        x.dot(hx - 2.0, hy - 4.0, 0x3A1A10);
    } else {
        x.disc(hx + 2.0, hy - 3.0, 4.0, 0xFFFFFF);
        let (a, b) = if t > EGG { (1.0, 1.0) } else { (3.0, 0.0) };
        x.rect(hx + a, hy - 4.0 + b, 3.0, 3.0, 0x1A1016);
    }
    // a bow tie, as it's the news
    shape(x, px + 6.0, y - 6.0, &[(-7.0, -4.0), (0.0, 0.0), (-7.0, 4.0)], PURPLE);
    shape(x, px + 6.0, y - 6.0, &[(0.0, 0.0), (7.0, -4.0), (7.0, 4.0)], PURPLE);
    x.rect(px + 5.0, y - 8.0, 3.0, 4.0, LILAC);
}

// ---- the headlines
/// The panel along the bottom: the name of the programme, the headlines, and the buttons one under another on the right. With a
/// lot of news it's a little taller.
fn headlines(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(1.15, 0.0), (1.6, 1.0), (6.5, 1.0), (6.95, 0.0)]);
    if k <= 0.0 {
        return;
    }
    let btn = &cx.said.btn;
    let wide = btn.iter().map(|s| g.wide(s, true, 14.0) + 30.0).fold(0.0, f64::max);
    let small = (136.0 / wide.max(1.0)).min(1.0).min(if btn.len() > 2 { 0.84 } else { 1.0 });
    // (the widest of them keeps clear of the panel's edge)
    let left = 296f64.min(432.0 - wide * small);
    let room = if btn.is_empty() { 384.0 } else { left - 52.0 };
    let l = parts(&cx.said);
    let size = |g: &G, h: f64| told(g, &l, (room, h), (10.0, 20.0), true).map_or(0.0, |t| t.size);
    let more = if size(g, 88.0) < 14.0 { 44.0 } else { 0.0 };
    g.only_chat();
    g.shift(0.0, 150.0 * (1.0 - k));
    let y = 396.0 - more;
    g.round(8.0, y, 432.0, 130.0 + more, 10.0, Some(0xF7F3E8), Some((0x23305C, 2.0)));
    g.round(8.0, y, 432.0, 30.0, 10.0, Some(RED), None);
    g.rect(8.0, y + 12.0, 432.0, 18.0, RED);
    g.text("Cock-A-Doodle News", 22.0, y + 21.0, true, 17.0, 0xFFFFFF, Al::Left);
    g.round(358.0, y + 6.0, 70.0, 18.0, 9.0, Some(0xFFFFFF), None);
    g.rect(368.0, y + 12.0, 6.0, 6.0, if (cx.c * 1.2) % 1.0 < 0.6 { RED } else { 0xE8A0A8 });
    g.text("Live", 382.0, y + 19.5, true, 12.5, RED, Al::Left);
    news(g, &l, (44.0, y + 36.0, room, 88.0 + more));
    let down = cx.press(t, ASK, ASK + 0.3);
    let top = 434.0 - if btn.len() > 2 { 5.0 } else { 0.0 };
    for (i, s) in btn.iter().enumerate() {
        let w = g.wide(s, true, 14.0) + 30.0;
        g.with(|g| {
            g.shift(left, top + i as f64 * if btn.len() > 2 { 31.0 } else { 44.0 });
            g.scale(small, small);
            g.round(0.0, 0.0, w, 34.0, 17.0, Some(if down == Some(i) { 0x7D63FF } else if i > 0 { 0x4A4D60 } else { PURPLE }), None);
            g.text(s, 15.0, 22.0, true, 14.0, 0xFFFFFF, Al::Left);
            if k > 0.9 {
                g.tap(i, 0.0, 0.0, w, 34.0);
            }
        });
    }
}
/// The parts of the briefing under each other, each with a spot of its own colour.
fn news(g: &mut G, l: &[&str], (x, y, w, h): (f64, f64, f64, f64)) {
    let told = told_some(g, l, (w, h), (10.0, 20.0));
    let n = told.l.len() as f64;
    let gap = ((h - told.tall()) / n).clamp(0.0, 29.0 - 20.0 * 25.0 / 22.0);
    let mut y = y + (h - told.tall() - gap * (n - 1.0)) / 2.0;
    let spot = told.size * 0.3;
    for (i, l) in told.l.iter().enumerate() {
        g.oval(x - 16.0, y + told.size * 0.59, spot, spot, [RED, 0xE59A1E, 0x2F8A5A][i % 3]);
        for l in l {
            g.text(l, x, y + told.size * 0.94, true, told.size, 0x23253A, Al::Left);
            y += told.step;
        }
        y += gap;
    }
}

// ---- everybody
/// How hard the rope is pulled, and where in a pull that is.
fn pull(t: f64) -> (f64, f64) {
    let k = keys(t, &[(0.55, 0.0), (0.65, 1.0), (1.2, 1.0), (1.35, 0.0)]);
    (k, k * ((t - 0.55) * TAU / 0.22).sin())
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (k, tug) = pull(t);
    let mut p = trip(t, cx, 0.12, &[(0.75, 374.0, 268.0, 0.52), (6.6, 374.0, 268.0, 0.52)], 7.75);
    p.y += 6.0 * k + 5.0 * tug + 10.0 * bump(t, 4.12, 4.4);
    let mut e = EYES;
    if k > 0.6 && tug > 0.1 {
        e.open *= 0.5;
    }
    see(&mut e, p, (275.0, 190.0), keys(t, &[(0.6, 0.0), (0.75, 1.0), (1.2, 1.0), (1.3, 0.0)]));
    gasp(&mut e, bump(t, CROW, 2.0));
    see(&mut e, p, (160.0, 250.0), keys(t, &[(2.0, 0.0), (2.3, 1.0), (5.7, 1.0), (5.8, 0.0)]));
    e.lid = 0.3 * keys(t, &[(3.6, 0.0), (3.8, 1.0), (4.1, 1.0), (4.2, 0.0)]);
    see(&mut e, p, (110.0, 310.0), keys(t, &[(EGG + 0.05, 0.0), (EGG + 0.25, 1.0), (6.5, 1.0), (6.7, 0.0)]));
    gasp(&mut e, keys(t, &[(EGG + 0.1, 0.0), (EGG + 0.25, 1.1), (6.2, 1.1), (6.4, 0.0)]));
    e.blink(t, 2.8);
    e.blink(t, 6.25);
    idle(&mut e, t, cx, 4.93, 1.4);
    e.joyful(t, 7.3, 8.0, 4.0);
    let w = dressed(t, 0.45, 6.75, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| dark_face(x, &e, w, 0x141A30)));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, headset);
        let h = dressed(t, 0.5, 6.7, 0);
        if h > 0.0 {
            thinned(x, h, |x| {
                let y = 106.0 - 1.2 * (6.0 * k + 5.0 * tug);
                x.line_by(81.0, y - 14.0, 74.0, 24.0, ROPE, 2.0);
                x.line_by(81.0, y, 88.0, 140.0, ROPE, 2.0);
                hand(x, 79.0, y - 10.0, 0xFFFFFF);
                hand(x, 82.0, y + 2.0, 0xFFFFFF);
            });
        }
    }));
    a
}
/// Headphones with a microphone, and a jacket.
fn headset(x: &mut Px) {
    for i in (-27..28).map(f64::from) {
        let y = 66.0 - 15.0 * (1.0 - (i / 28.0).powi(2)).sqrt();
        x.rect(80.0 + i, y, 1.0, 4.0, 0x3A3F50);
        x.dot(80.0 + i, y, 0xC6CDE6);
    }
    for q in [51.0, 109.0] {
        shape(x, q, 80.0, &[(-5.0, -11.0), (5.0, -11.0), (5.0, 9.0), (-5.0, 9.0)], PURPLE);
    }
    x.line_by(107.0, 88.0, 94.0, 101.0, 0xC6CDE6, 2.0);
    x.disc(92.0, 101.0, 3.0, 0x23252D);
    shape(x, 80.0, 104.0, &[(-14.0, 0.0), (14.0, 0.0), (22.0, 28.0), (-22.0, 28.0)], 0x2F3C70);
    x.rect(79.0, 104.0, 2.0, 28.0, 0x1B2450);
}
/// All the others are hens. They jump at the crow, and look when there's an egg.
fn does(q: &mut Actor, i: usize, k: f64, t: f64, _: f64) {
    let p = Spot { x: q.x, y: q.y, s: q.s };
    let late = i as f64 * 0.12;
    gasp(&mut q.e, bump(t, CROW - 0.05, 2.0));
    q.e.y -= 7.0 * bump(t, 2.2 + late, 2.5 + late);
    see(&mut q.e, p, (120.0, 300.0), keys(t, &[(EGG, 0.0), (EGG + 0.2, 1.0), (6.4, 1.0), (6.5, 0.0)]) * 0.8);
    gasp(&mut q.e, bump(t, EGG + 0.1, 6.5));
    q.e.joyful(t, 6.55, 7.2, 5.0);
    if i == 0 && t > 3.7 && t < 4.3 {
        // (the newsreader's eyes are shut again)
        see(&mut q.e, p, (170.0, 260.0), k * keys(t, &[(3.7, 0.0), (3.85, 1.0), (4.3, 1.0), (4.45, 0.0)]));
    }
}
fn hen(x: &mut Px, _: usize, c: C) {
    for (a, b, rad) in [(-9.0, 0.0, 6.0), (0.0, -4.0, 7.0), (9.0, 0.0, 6.0)] {
        x.disc(80.0 + a, 60.0 + b, rad, 0x9C1F2C);
        x.disc(79.0 + a, 59.0 + b, rad - 1.5, 0xF04A5A);
    }
    shape(x, 80.0, 93.0, &[(-6.0, -3.0), (6.0, -3.0), (0.0, 8.0)], 0xFFB43A);
    for q in [-1.0, 1.0] {
        shape(x, 80.0 + q * 31.0, 82.0, &[(-4.0, -8.0), (4.0, -8.0), (q * 8.0, 9.0), (-2.0, 9.0)], c);
    }
}
/// The first has the script, the second a microphone on a pole.
fn holds(x: &mut Px, h: &Hold) {
    match h.i {
        0 => {
            shape(x, 80.0, 100.0, &[(-12.0, 0.0), (12.0, 0.0), (18.0, 16.0), (-18.0, 16.0)], h.col);
            block(x, 100.0, 98.0, 16.0, 15.0, 0xF7F0DC);
            for y in [101.0, 104.0, 107.0] {
                x.rect(102.0, y, 11.0, 1.0, 0x8E8470);
            }
        }
        1 => {
            shape(x, 80.0, 100.0, &[(-12.0, 0.0), (12.0, 0.0), (18.0, 18.0), (-18.0, 18.0)], h.col);
            x.line_by(58.0, 112.0, 132.0, 56.0, 0x5E6680, 3.0);
            x.oval(134.0, 55.0, 8.0, 6.0, 0x8A93A8);
            x.oval(133.0, 54.0, 6.0, 4.0, 0xC6CDE6);
            hand(x, 60.0, 110.0, SKIN);
        }
        _ => {}
    }
}
