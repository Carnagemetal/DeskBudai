//! Sky Banner: an announcement to the whole house. A little plane tows the news over the rooftops, with the leader in it, loops
//! the loop and drops it home. The others watch from a chimney, a rooftop and a balloon.

use super::a01b::*;
use super::a04::{card_tall, idle, tune};
use super::a09::slab;
use super::bits::*;
use super::*;
use crate::grp::update::Noise::Square;
use crate::grp::update::pen::PURE;
use std::rc::Rc;

const PRESS: f64 = 4.8;
const WAIT: (f64, f64) = (4.45, 4.75);
/// The way of the plane, in squares: so far to the left, then half a loop this big round here, then back to the right.
const STRAIGHT: f64 = 156.0;
const LOOP: f64 = 22.0;
const TURN: f64 = 34.0;
/// So many letters are in the box while it hangs there.
const MOST: usize = 11;
/// The card's top, under the banner.
const CARD: f64 = 214.0;

pub const SCENE: Scene = Scene {
    id: "A1C",
    name: "Sky Banner",
    when: When::House,
    len: |_| 7.8,
    wait: Some(WAIT),
    read: 1.6,
    tidy: false,
    sounds: |cx| {
        let engine = |i: i32| i as f64;
        let mut l: Notes = (0..14).map(|i| (250.0 + engine(i) * 100.0, 110.0 + (i % 2 * 14) as f64, 120.0, 95.0, 0.09, Square)).collect();
        l.extend(bing(1.6));
        l.extend((0..8).map(|i| (1900.0 + engine(i) * 400.0, 96.0 + (i % 2 * 8) as f64, 100.0, 380.0, 0.03, Square)));
        if cx.pressed.is_some() {
            l.extend(pop(PRESS));
        }
        l.extend((0..16).map(engine).map(|i| (5150.0 + i * 100.0, 120.0 + 70.0 * (i * 0.4).sin(), 110.0 + 70.0 * (i * 0.4 + 0.4).sin(), 95.0, 0.09, Square)));
        l.extend(whoosh(5.5, true, 500.0));
        l.extend(tune(6.7, &[784.0, 988.0, 1175.0], 0.09, 110.0, Square));
        l
    },
    sample: || Said::new("ANNOUNCEMENT \u{b7} ALEX", "Lunch is up", &["On My Way", "Save Me Some"], false),
    paint,
    words: |t, _, g| {
        let k = on(t);
        g.all_by(|i| (1.0 - k, -14.0 * bump(t, 0.7 + i as f64 * 0.08, 1.5 + i as f64 * 0.08), 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        // (what the plane tows isn't said twice)
        let mut said = cx.said.clone();
        if towed(&said.text).is_some() {
            said.text.clear();
        }
        let k = keys(t, &[(1.3, 0.0), (1.6, 1.0), (5.05, 1.0), (5.35, 0.0)]);
        g.card(&said, 14.0, CARD, 420.0, k, cx.press(t, PRESS, PRESS + 0.28), true);
    }),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.65, 1.0), (6.35, 1.0), (7.0, 0.0)])
}
/// The announcement in the banner's own letters, if it's short enough for them.
fn towed(s: &str) -> Option<String> {
    let s = s.trim().to_uppercase().replace('\u{2019}', "'");
    let ok = !s.is_empty() && s.chars().count() <= MOST && s.chars().all(|c| c.is_ascii_alphanumeric() || " %+?!'-.:".contains(c));
    ok.then_some(s)
}

// ---- the plane

/// Where it is once it has flown so far, and which way it's going.
fn way(s: f64) -> (f64, f64) {
    if s < STRAIGHT {
        return (190.0 - s, 64.0);
    }
    let a = (s - STRAIGHT) / LOOP;
    if a < PI {
        return (TURN - LOOP * a.sin(), 64.0 + LOOP - LOOP * a.cos());
    }
    let d = s - STRAIGHT - PI * LOOP;
    (TURN + d, 64.0 + 2.0 * LOOP - 14.0 * ease(d / 120.0))
}
fn heading(s: f64) -> f64 {
    let (a, b) = (way(s - 0.6), way(s + 0.6));
    (b.1 - a.1).atan2(b.0 - a.0)
}
fn flown(t: f64) -> f64 {
    keys(t, &[(0.25, 0.0), (1.5, STRAIGHT), (5.15, STRAIGHT), (7.05, STRAIGHT + PI * LOOP + 240.0)])
}
/// It bobs up and down while it hangs there. (By the clock only once the story really waits: the others look at where the leader
/// was a moment ago.)
fn bob(t: f64, c: f64) -> f64 {
    let late = c - t;
    1.8 * ((t + late * ease((late - 0.4) / 0.6)) * 2.6).sin() * keys(t, &[(1.2, 0.0), (1.6, 1.0), (5.0, 1.0), (5.3, 0.0)])
}
struct Plane {
    x: f64,
    y: f64,
    turn: f64,
    /// 1, or -1 once it has rolled over after the loop
    up: f64,
}
fn plane(t: f64, c: f64) -> Plane {
    let s = flown(t);
    let (x, y) = way(s);
    Plane { x, y: y + bob(t, c), turn: heading(s), up: keys(s, &[(STRAIGHT + 54.0, 1.0), (STRAIGHT + 100.0, -1.0)]) }
}
fn plane_pic() -> Rc<Pic> {
    pic("a1c-plane", 66, 44, (32.0, 22.0), |x| {
        let (yellow, green) = (tones(0xF0B23A), tones(0x2E8C86));
        x.plate(0.0, 0.0, &[(20.0, -4.0), (28.0, -15.0), (32.0, -15.0), (30.0, 2.0), (20.0, 3.0)], &green);
        x.plate(0.0, 0.0, &[(-22.0, -6.0), (-14.0, -9.0), (14.0, -7.0), (31.0, -2.0), (30.0, 3.0), (12.0, 8.0), (-14.0, 9.0), (-22.0, 6.0)], &yellow);
        x.rect(-14.0, 1.0, 42.0, 2.0, 0xF6F6F8);
        x.plate(0.0, 0.0, &[(-15.0, 4.0), (12.0, 4.0), (8.0, 9.0), (-18.0, 9.0)], &green);
        x.rect(-15.0, 4.0, 26.0, 1.0, 0x9FE6D4);
        x.plate(0.0, 0.0, &[(-26.0, -5.0), (-22.0, -6.0), (-22.0, 6.0), (-26.0, 5.0)], &[0x3B3E49, 0x6B7080, 0x9DA3B5, 0xC6CBDA, PURE]);
        x.oval(-27.0, 0.0, 2.4, 3.0, 0xD8323F);
        for q in [-12.0, 4.0] {
            x.rect(q, 10.0, 2.0, 5.0, 0x3B3E49);
        }
        for q in [-11.0, 5.0] {
            x.disc(q, 17.0, 4.0, 0x15171D);
            x.disc(q, 17.0, 1.6, 0xC6CBDA);
        }
    })
}
/// The banner behind it, which goes where the plane went, in waves.
fn banner(x: &mut Px, t: f64, c: f64, words: &str) {
    let (s0, up) = (flown(t), bob(t, c));
    let at = |d: f64, j: f64| {
        let s = s0 - d;
        let ((px, y), (sin, cos)) = (way(s), heading(s).sin_cos());
        let w = (1.5 + 0.012 * d) * (d * 0.13 - c * 6.0).sin();
        (px + sin * (j + w), y + up * (1.0 - d / 160.0).max(0.0) - cos * (j + w))
    };
    for d in 0..4 {
        for j in [-1.0, 1.0] {
            let (px, y) = at(28.0 + d as f64, j * d as f64 * 1.8);
            x.dot(px, y, 0xF5EFDC);
        }
    }
    let many = words.chars().count() as i32;
    let n = many * 8 + 5;
    let mut ink = Px::new(n, 19);
    ink.words(words, many as f64 * 4.0 + 3.0, 4.0, 2.0, 0x2A2540, None, flat);
    let big = if s0 > STRAIGHT + 4.0 { 2.0 } else { 1.0 };
    for i in 0..n {
        for j in -9..=9i32 {
            // (a notch in its end)
            if i > n - 4 && (j.abs() as f64) < (i - n + 4) as f64 * 2.4 {
                continue;
            }
            let (px, y) = at(32.0 + i as f64, j as f64);
            if !(-3.0..=163.0).contains(&px) {
                continue;
            }
            let c = match j.abs() {
                8.. => 0xD8323F,
                7 => 0xF5EFDC,
                _ => ink.get(i as f64, j as f64 + 9.0).unwrap_or(if (i as f64 * 0.13 - c * 6.0).sin() < -0.8 { 0xE6DDC6 } else { 0xFFFBEC }),
            };
            x.rect(px, y, big, big, c);
        }
    }
}

// ---- the town

fn town() -> Rc<Pic> {
    pic("a1c-town", 160, 60, (0.0, 0.0), |x| {
        const WALLS: [C; 6] = [0x7A4A6A, 0x48608F, 0x8D5A4A, 0x4F7A78, 0x7A5A8D, 0x8D7A4A];
        for (i, (px, w, h)) in [(0.0, 28.0, 24.0), (24.0, 24.0, 34.0), (48.0, 32.0, 22.0), (80.0, 22.0, 38.0), (102.0, 34.0, 26.0), (134.0, 28.0, 33.0)].into_iter().enumerate() {
            slab(x, px, 68.0 - h, w, h, &tones(WALLS[i]));
            x.plate(px, 60.0 - h, &[(-2.0, 10.0), (w / 2.0 - 4.0, -3.0), (w / 2.0 + 4.0, -3.0), (w + 2.0, 10.0)], &tones(blend(WALLS[i], 0xC2504A, 0.65)));
            let mut q = 0.0;
            while q < w - 2.0 {
                x.rect(px + q + 1.0, 66.0 - h, 2.0, 1.0, 0x4A2030);
                q += 4.0;
            }
            for row in (0..3).filter(|row| 20.0 + *row as f64 * 11.0 < h + 2.0) {
                for q in 0..2 {
                    let (a, b) = (px + 5.0 + q as f64 * (w - 16.0), 74.0 - h + row as f64 * 11.0);
                    x.rect(a - 1.0, b - 1.0, 8.0, 8.0, 0x2A2030);
                    x.rect(a, b, 6.0, 6.0, if (i + row + q) % 3 != 0 { 0xFFE39A } else { 0x7A90B8 });
                    x.rect(a + 3.0, b, 1.0, 6.0, 0x2A2030);
                }
            }
            slab(x, px + w - 9.0, 51.0 - h, 6.0, 13.0, &tones(0x9A5A4A));
            x.rect(px + w - 10.0, 50.0 - h, 8.0, 2.0, 0x5A3030);
        }
    })
}
fn sky(x: &mut Px, c: f64) {
    x.bands(160.0, 44.0, 189.0, &[0x2A5F9E, 0x3370B0, 0x3F82C0, 0x4E94CC, 0x62A6D6, 0x7AB6DE]);
    x.disc(134.0, 120.0, 13.0, 0xFFE08A);
    x.disc(134.0, 120.0, 11.0, 0xFFF3C4);
    for (i, (y, s)) in [(128.0, 1.1), (60.0, 0.8), (112.0, 0.7), (50.0, 1.0), (122.0, 0.9), (142.0, 0.8)].into_iter().enumerate() {
        cloud(x, (i as f64 * 41.0 + c * (4 + i % 3 * 2) as f64) % 210.0 - 25.0, y, s, 0xDCEAF4);
    }
    for i in 0..4 {
        let n = i as f64;
        let (px, y, w) = ((n * 13.0 + c * 9.0) % 90.0 + 20.0, 134.0 + n * 3.0 + 2.0 * (c * 2.0 + n).sin(), if (c * 9.0 + n).sin() > 0.0 { 1.0 } else { -1.0 });
        x.rect(px - 2.0, y - w, 2.0, 1.0, 0x3A4A68);
        x.dot(px, y, 0x3A4A68);
        x.rect(px + 1.0, y - w, 2.0, 1.0, 0x3A4A68);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, c) = (on(t), cx.c);
    if k <= 0.0 {
        return;
    }
    behind(l, k, |x| sky(x, c));
    let x = &mut l.m;
    x.stamp(&town(), 0.0, 129.0 + (1.0 - k) * 64.0);
    if k > 0.9 {
        for (px, y) in [(21.0, 102.0), (43.0, 92.0), (127.0, 98.0)] {
            for i in 0..4 {
                let u = (c * 0.4 + i as f64 / 4.0) % 1.0;
                x.disc(px + 5.0 * u * u + 2.0 * (u * 6.0 + px).sin() - 20.0 * bump(t, 5.7, 6.6) * u, y + 20.0 - u * 16.0, 1.0 + 2.4 * u, blend(0xC9CBDA, 0x4E94CC, u));
            }
        }
    }
    banner(x, t, c, &towed(&cx.said.text).unwrap_or_else(|| "LISTEN UP".into()));
    let p = plane(t, c);
    turned(x, &plane_pic(), p.x, p.y, p.turn - PI, (1.0, if p.up.abs() < 0.12 { 0.12 } else { p.up }));
    let ((sin, cos), blade) = (p.turn.sin_cos(), (c * 60.0).cos() * 8.0);
    let (a, b) = (p.x + cos * 28.0, p.y + sin * 28.0);
    for s in [-1.0, 1.0] {
        x.line(a, b, a - sin * blade * s, b + cos * blade * s, 0xE4E7F0);
    }
    cut(&mut l.b);
    l.m.clear(0.0, 189.0, 160.0, 26.0);
}

// ---- those who watch

fn flag(x: &mut Px, px: f64, y: f64, a: f64, c: C) {
    let (ex, ey) = (px + a.cos() * 22.0, y + a.sin() * 22.0);
    x.line_by(px, y, ex, ey, 0x8A5A2C, 2.0);
    for i in 0..14 {
        for j in 0..11 {
            let n = i as f64;
            x.dot(ex + if px < 80.0 { -n } else { n }, ey + j as f64 + 1.5 * (n * 0.5).sin(), if i + j < 12 { c } else { 0xF6F6F8 });
        }
    }
}
/// A round brush on a stick, that goes up and down.
fn brush(x: &mut Px, y: f64) {
    x.line_by(112.0, 110.0, 112.0, 62.0 + y, 0x6E4A2A, 2.0);
    for i in 0..14 {
        let (s, c) = (i as f64 / 14.0 * TAU).sin_cos();
        x.line(112.0, 56.0 + y, 112.0 + c * 13.0, 56.0 + y + s * 11.0, 0x23252C);
    }
    x.disc(112.0, 56.0 + y, 4.0, 0x3B3E49);
}
/// A striped balloon with a basket.
fn balloon(x: &mut Px, c: C) {
    let tone = tones(c);
    for j in -30..33 {
        let j = j as f64;
        let w = if j < 8.0 { 30.0 * (1.0 - (j / 31.0).powi(2)).max(0.0).sqrt() } else { 30.0 - (j - 8.0) * 0.95 };
        let mut i = -r(w);
        while i < w {
            let light = ((i / w + 1.0) * 3.5).floor() as i32 % 2 != 0;
            x.dot(80.0 + i, 31.0 + j, match light {
                true if i < -w * 0.4 => PURE,
                true if i > w * 0.6 => 0xC9BFA6,
                true => 0xF5EFDC,
                _ if i < -w * 0.5 => tone[3],
                _ if i > w * 0.5 => tone[1],
                _ => c,
            });
            i += 1.0;
        }
    }
    for s in [-1.0, 1.0] {
        x.line(80.0 + s * 7.0, 63.0, 80.0 + s * 22.0, 98.0, 0x6E4A2A);
    }
    slab(x, 56.0, 98.0, 48.0, 16.0, &tones(0xB07A44));
    for i in 0..12 {
        x.rect(56.0 + i as f64 * 4.0, 100.0 + if i % 2 == 1 { 4.0 } else { 0.0 }, 3.0, 1.0, 0x7D5029);
    }
}
fn field_glasses(x: &mut Px) {
    for s in [-1.0, 1.0] {
        slab(x, 80.0 + s * 15.0 - 9.0, 72.0, 18.0, 17.0, &tones(0x3B3E49));
        x.disc(80.0 + s * 15.0, 80.0, 6.5, 0x8CC4F2);
        x.rect(80.0 + s * 15.0 - 4.0, 76.0, 3.0, 2.0, PURE);
    }
    x.rect(76.0, 77.0, 8.0, 5.0, 0x23252C);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    let p = plane(t, c);
    let (x, y) = (p.x * CP, p.y * CP);
    // (the balloon keeps below the card, however many lines that has)
    let clear = if towed(&cx.said.text).is_some() { 372.0 } else { 372f64.max(CARD + card_tall(cx, 420.0) + 52.0) };
    crew(t, cx, WAIT.1, l, vec![
        // ---- up a chimney, with a brush; it ducks when the plane comes back
        Role::out(0.5, 6.2, spot(62.0, 430.0, 0.36)).down().hat(woolly).look(x, y).hold(move |x, _, _| brush(x, 6.0 * (c * 9.0).sin())).back(|x, _, _| {
            slab(x, 50.0, 58.0, 60.0, 60.0, &tones(0x8A5040));
            slab(x, 54.0, 62.0, 52.0, 50.0, &[0x120C14, 0x1A121C, 0x1F1622, 0x1F1622, 0x0C080E]);
        }).act(move |q, k, _| {
            let d = bump(t, 5.75, 6.15);
            q.y += 26.0 * d * k;
            q.e.h *= 1.0 - 0.4 * d;
        }),
        // ---- on a roof, with two flags
        Role::out(0.65, 6.25, spot(300.0, 446.0, 0.36)).hat(pilot).look(x, y).hold(move |x, col, _| {
            let s = 0.5 * (c * 5.0).sin();
            flag(x, 52.0, 104.0, s - 2.4, col);
            flag(x, 108.0, 104.0, -0.74 - s, col);
        }).act(move |q, k, _| q.y += 16.0 * bump(t, 5.95, 6.35) * k),
        // ---- in a balloon
        Role::out(0.7, 6.3, spot(384.0 - 10.0 * (c * 0.7).sin(), clear + 5.0 * (c * 1.7).sin(), 0.34)).takes(1.0).look(x, y).hold(|x, c, _| balloon(x, c)).back(|x, _, _| slab(x, 55.0, 66.0, 50.0, 36.0, &[0x1A121C, 0x2A1C22, 0x332229, 0x332229, 0x120C14])),
        Role::shelf(0.8, 6.3).hat(pilot).hold(|x, _, _| field_glasses(x)),
    ]);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, c) = (EYES, cx.c);
    let p = plane(t, c);
    let k = keys(t, &[(0.45, 0.0), (1.3, 1.0), (5.95, 1.0), (7.05, 0.0)]);
    e.x -= 9.0 * keys(t, &[(1.0, 0.0), (1.3, 1.0), (5.5, 1.0), (5.8, -1.0), (6.2, -1.0), (6.5, 0.0)]);
    e.blink(t, 2.7);
    e.joyful(t, 3.2, 4.0, 6.0);
    e.size = 1.0 + 0.14 * bump(t, 5.2, 5.75);
    e.joyful(t, 5.8, 7.1, 6.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let (w, up) = (worn(t, 0.75, 6.35, 0), p.up);
    let mut a = Actor::at(cx.go(k, p.x * CP + 6.0, p.y * CP - 15.0, 0.42, 0.0), e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| {
            pilot(x, 0x8A5A34);
            // a scarf in the wind
            for i in 0..24 {
                let n = i as f64;
                x.rect(if up < 0.0 { 70.0 - n } else { 90.0 + n }, 104.0 + 2.5 * (n * 0.5 - c * 12.0).sin(), 1.0, 6.0, if i % 6 < 3 { 0xD8323F } else { 0xF5EFDC });
            }
        });
    }));
    a
}
