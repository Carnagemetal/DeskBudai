//! Castle Gate: Claude Code asks for something, and a goose with a letter waits at the drawbridge. Nobody touches the winch until
//! the button is pressed: then the bridge comes down, or it stays up and the goose goes home with a biscuit. One of the others
//! stands on the wall, one rows about in the moat, and the rest have trumpets.
//!
//! At the end: what this one, Two Big Levers, Order In Court and three for the evening have in common.

use super::a04::{card_tall, idle};
use super::a08::{biscuit, verdict};
use super::a09::path;
use super::bits::*;
use super::stage::Al;
use super::t06::cut_at;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::PURE;
use std::rc::Rc;

/// The answer.
const ASK: f64 = 5.0;
/// Where the gate is, and the ground.
const GATE: f64 = 100.0;
const GROUND: f64 = 178.0;

pub const SCENE: Scene = Scene {
    id: "A8B",
    name: "Castle Gate",
    when: When::Allow,
    len: |_| 8.9,
    wait: Some((3.6, 4.95)),
    read: 1.0,
    tidy: false,
    sounds,
    sample: || Said::new("Claude Code asks the castle", "npm test\nin the DeskBudai folder", &["Allow", "Deny"], false),
    // (as the bridge lands)
    jolt: Some(|t, cx| if t > 6.05 && verdict(cx) == Some(true) { 3.4 * (-(t - 6.05) * 8.0).exp() } else { 0.0 }),
    words: |t, _, g| dimmed(t, g, (0.3, 0.7, 7.4, 8.0), 0.1),
    paint,
    actor,
    team: Some(team),
    top: Some(letter),
    ..USUAL
};

fn sounds(cx: &Cx) -> Notes {
    let mut l = tune(0.35, &[392.0, 523.0, 659.0], 0.12, 130.0, Square);
    l.extend([(950.0, 320.0, 260.0, 120.0, 0.12, Square), (1120.0, 330.0, 260.0, 150.0, 0.12, Square)]);
    l.extend(bing_at(1.0, 784.0));
    let honk = |t: f64, loud: f64| (t, 330.0, 260.0, 150.0, loud, Square);
    match verdict(cx) {
        Some(true) => {
            l.extend(pop(ASK));
            l.push((5300.0, 900.0, 880.0, 60.0, 0.1, Square));
            l.extend((0..5).map(|i| (5450.0 + i as f64 * 110.0, 240.0, 200.0, 60.0, 0.13, Square)));
            l.extend([(6050.0, 120.0, 45.0, 320.0, 0.3, Sine), (6050.0, 900.0, 200.0, 240.0, 0.18, Hiss)]);
            l.extend(tune(6.2, &[523.0, 659.0, 784.0], 0.1, 110.0, Square));
            l.push(honk(7000.0, 0.1));
        }
        Some(false) => {
            l.extend(pop(ASK));
            l.extend([(5450.0, 240.0, 190.0, 240.0, 0.1, Square), (5550.0, 400.0, 900.0, 420.0, 0.08, Sine)]);
            l.extend(pop(6.1));
            l.push(honk(6350.0, 0.12));
            l.extend(tune(6.6, &[523.0, 440.0, 523.0, 587.0], 0.1, 120.0, Square));
            l.push(honk(7000.0, 0.07));
        }
        None => {}
    }
    l
}

// -------------------------------------------------------------------------------------- the castle ---

/// A wall of big stones.
fn stone(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    let (d, l) = (dark(c, 0.32), light(c, 0.2));
    x.rect(px, y, w, h, c);
    for j in (0..h as i32).step_by(7) {
        let b = j as f64;
        x.rect(px, y + b, w, 1.0, d);
        for i in (0..w as i32 + 12).step_by(12) {
            let a = (i + (j / 7 % 2) * 6) as f64;
            if a >= w {
                continue;
            }
            x.rect(px + a, y + b, 1.0, (h - b).min(7.0), d);
            if rnd((i + j * 3) as f64 + px) > 0.5 {
                x.rect(px + a + 1.0, y + b + 1.0, (w - a - 1.0).min(10.0), 1.0, l);
            }
            if rnd((i * 3 + j) as f64) > 0.8 {
                x.rect(px + a + 1.0, y + b + 1.0, (w - a - 1.0).min(11.0), (h - b - 1.0).min(6.0), dark(c, 0.14));
            }
        }
    }
}
/// The front of it, with the way in.
fn castle() -> Rc<Pic> {
    pic("A8Bcastle", 74, 60, (0.0, 0.0), |x| {
        stone(x, 0.0, 10.0, 74.0, 50.0, 0x8088A4);
        stone(x, 0.0, 8.0, 74.0, 4.0, 0x929AB6);
        x.oval(22.0, 38.0, 16.0, 17.0, 0x3A3F58);
        x.rect(6.0, 38.0, 32.0, 22.0, 0x3A3F58);
        x.oval(22.0, 38.0, 13.0, 14.0, 0x12131E);
        x.rect(9.0, 38.0, 26.0, 22.0, 0x12131E);
        // a slit to look out of
        for j in 0..9 {
            let top = j < 2;
            x.rect(if top { 53.0 } else { 52.0 }, 26.0 + j as f64, if top { 2.0 } else { 4.0 }, 1.0, 0x1A1C2C);
        }
    })
}
fn helmet(x: &mut Px, c: C) {
    shape(x, 80.0, 68.0, &[(-20.0, 0.0), (-19.0, -11.0), (-11.0, -19.0), (0.0, -21.0), (11.0, -19.0), (19.0, -11.0), (20.0, 0.0)], 0xA3ABC2);
    shape(x, 80.0, 66.0, &[(-24.0, 0.0), (24.0, 0.0), (24.0, 4.0), (-24.0, 4.0)], 0x7E87A2);
    x.rect(78.0, 47.0, 4.0, 24.0, 0xC9CFE0);
    x.rect(78.0, 47.0, 1.0, 24.0, PURE);
    for i in 0..16 {
        let a = i as f64 / 15.0;
        x.disc(80.0 - 12.0 * a * a * 1.4, 45.0 - 9.0 * (a * 2.6).sin(), 4.4 - 2.0 * a, if i % 2 == 1 { c } else { light(c, 0.3) });
    }
}
/// The goose with its bag and its red hat, `c` a clock.
fn goose(x: &mut Px, px: f64, y: f64, c: f64, walks: bool) {
    for q in 0..2 {
        let a = if walks { (c * 11.0 + q as f64 * PI).sin() * 3.0 } else { 0.0 };
        let leg = px - 2.0 + q as f64 * 4.0;
        x.line(leg, y - 6.0, leg + a, y - 1.0, 0xE8842A);
        x.rect(leg - 1.0 + a, y - 1.0, 4.0, 1.0, 0xE8842A);
    }
    let y = y - bob(c, walks);
    x.oval(px - 1.0, y - 11.0, 9.0, 6.4, 0xB9C1D6);
    x.oval(px - 1.6, y - 11.6, 8.2, 5.6, PURE);
    shape(x, px - 9.0, y - 15.0, &[(0.0, 0.0), (-5.0, -4.0), (2.0, -1.0)], PURE);
    x.line_by(px - 6.0, y - 12.0, px + 2.0, y - 9.0, 0xC9D2E6, 2.0);
    let n = px + if walks { 0.0 } else { nod(c) };
    x.line_by(px + 6.0, y - 14.0, n + 8.0, y - 25.0, PURE, 4.0);
    x.disc(n + 9.0, y - 27.0, 4.0, PURE);
    x.rect(n + 12.0, y - 28.0, 5.0, 2.0, 0xF2A03A);
    x.rect(n + 12.0, y - 26.0, 4.0, 1.0, 0xC9702A);
    x.rect(n + 9.0, y - 28.0, 2.0, 2.0, 0x1A1420);
    shape(x, n + 8.0, y - 30.0, &[(-5.0, 0.0), (-3.0, -5.0), (3.0, -5.0), (5.0, 0.0)], 0xB8324A);
    x.line_by(n + 5.0, y - 33.0, n - 2.0, y - 38.0, 0xF5D36A, 2.0);
    shape(x, px - 7.0, y - 10.0, &[(0.0, 0.0), (8.0, 0.0), (8.0, 6.0), (0.0, 6.0)], 0x8A5A30);
    x.line(px - 5.0, y - 10.0, px + 5.0, y - 17.0, 0x6E4422);
}
fn nod(c: f64) -> f64 {
    1.3 * (c * 3.2).sin()
}
fn bob(c: f64, walks: bool) -> f64 {
    if walks { (c * 11.0).sin().abs() * 2.0 } else { (c * 3.2).sin().abs() }
}

/// How far up the bridge is: it falls, and rattles.
fn bridge_up(t: f64) -> f64 {
    let u = (t - 5.45) / 0.6;
    if u <= 0.0 {
        1.0
    } else if u < 1.0 {
        1.0 - u * u
    } else {
        0.05 * ((t - 6.05) * 13.0).sin().abs() * (-(t - 6.05) * 6.0).exp()
    }
}
fn land(x: &mut Px, c: f64) {
    x.bands(160.0, 44.0, 176.0, &[0x24305E, 0x33447A, 0x4E5F98, 0x7C82B4, 0xB99CB8, 0xE8BFA6]);
    x.disc(40.0, 138.0, 13.0, 0xFFE9B0);
    for i in 0..5 {
        let n = i as f64;
        // (they come round again from behind the left edge)
        let (a, y) = ((n * 43.0 + c * 2.0 + 32.0) % 232.0 - 52.0, 104.0 + n * 9.0);
        x.rect(a, y, 30.0, 2.0, 0xC9B4CE);
        x.rect(a + 6.0, y - 2.0, 16.0, 2.0, 0xD9C8DA);
    }
    for i in 0..160 {
        let a = i as f64;
        let h = 14.0 + 6.0 * (a * 0.05).sin() + 4.0 * (a * 0.13 + 1.0).sin();
        x.rect(a, 168.0 - h, 1.0, 60.0, 0x5A6A92);
        x.rect(a, 176.0 - h * 0.6, 1.0, 60.0, 0x3E5A5E);
        if i % 5 == 0 {
            x.rect(a, 173.0 - h * 0.6 - 3.0 * rnd(a), 2.0, 5.0, 0x345054);
        }
    }
    // the bank, and the moat
    x.rect(0.0, GROUND, 30.0, 12.0, 0x5A8A4A);
    x.rect(0.0, GROUND, 30.0, 2.0, 0x8AC06A);
    x.rect(0.0, GROUND + 4.0, 30.0, 8.0, 0x6A4E3A);
    for i in 30..GATE as i32 {
        let a = i as f64;
        let w = GROUND + 4.0 + 1.2 * (a * 0.3 + c * 3.0).sin();
        x.rect(a, w, 1.0, 14.0, 0x2F6CA8);
        x.rect(a, w, 1.0, 1.0, 0xA8DCF5);
        if (i as i64 + r(c * 5.0) as i64) % 9 == 0 {
            x.rect(a, GROUND + 8.0, 4.0, 1.0, 0x5AA0D8);
        }
    }
    // a rubber duck in it
    let (a, y) = (62.0 + 12.0 * (c * 0.7).sin(), GROUND + 3.0 + (c * 3.0).sin());
    x.oval(a, y, 5.0, 3.0, 0xD99A1A);
    x.oval(a, y - 0.6, 4.6, 2.6, 0xFFD54A);
    x.disc(a + 3.0, y - 4.0, 2.6, 0xFFD54A);
    x.rect(a + 5.0, y - 4.0, 3.0, 1.0, 0xF07A2A);
    x.dot(a + 3.0, y - 5.0, 0x1A1016);
}
fn portcullis(x: &mut Px, up: f64) {
    for i in 0..5 {
        for j in (0..28).map(f64::from).take_while(|j| *j < 28.0 - up) {
            let y = GROUND - j - up;
            if y > GROUND - 34.0 {
                x.rect(GATE - 3.0 + i as f64 * 5.4, y, 2.0, 1.0, 0x5E6680);
            }
        }
    }
    for j in [4.0, 11.0, 18.0, 25.0] {
        if GROUND - j - up > GROUND - 32.0 {
            x.rect(GATE - 4.0, GROUND - j - up, 25.0, 1.0, 0x5E6680);
        }
    }
}
/// The bridge, `a` up, and its chain.
fn bridge(x: &mut Px, a: f64) {
    let (s, c) = (a * 1.5).sin_cos();
    let (fx, fy) = (GATE - 6.0, GROUND);
    let (ex, ey) = (fx - c * 60.0, fy - s * 60.0);
    for i in 0..60 {
        let u = i as f64 / 60.0;
        let (px, y) = (mix(fx, ex, u), mix(fy, ey, u));
        x.rect(px - 1.0, y - 1.0, 3.0, 4.0, if i % 6 > 0 { 0x9A6A3E } else { 0x5F3C1E });
        x.rect(px - 1.0, y - 1.0, 2.0, 1.0, 0xC9945E);
    }
    for i in 0..40 {
        let u = i as f64 / 40.0;
        x.dot(mix(GATE - 8.0, mix(fx, ex, 0.85), u), mix(GROUND - 46.0, mix(fy, ey, 0.85), u) + 4.0 * (u * PI).sin() * (1.0 - a), if i % 2 == 1 { 0xC9CFE0 } else { 0x5E6680 });
    }
}
/// The goose comes along the bank and waits. Then it walks in, or gets a biscuit from the wall and takes it home.
fn visitor(t: f64, cx: &Cx, l: &mut Layers) {
    let (c, yes) = (cx.c, verdict(cx));
    let x = keys(t, &[(0.7, -22.0), (1.45, 17.0)]) + match yes {
        Some(true) => keys(t, &[(6.2, 0.0), (7.3, GATE - 5.0)]),
        Some(false) => keys(t, &[(6.75, 0.0), (7.6, -49.0)]),
        None => 0.0,
    };
    let walks = t > 0.7 && t < 1.45 || match yes {
        Some(true) => t > 6.2 && t < 7.3,
        Some(false) => t > 6.75 && t < 7.6,
        None => false,
    };
    let fed = yes == Some(false) && t > 5.55;
    let falls = cl((t - 5.55) / 0.55);
    let mut own = Px::new(SW, SH);
    own.with(|g| {
        if fed && t > 6.68 {
            g.shift(2.0 * r(x), 0.0);
            g.scale(-1.0, 1.0);
        }
        goose(g, x, GROUND - if x > 28.0 { 1.0 } else { 0.0 }, c, walks);
        if fed && falls >= 1.0 {
            biscuit(g, x + 17.0 + if walks { 0.0 } else { nod(c) }, GROUND - 26.0 - bob(c, walks));
        }
    });
    if x > GATE - 6.0 {
        // (it's inside)
        own.clear(GATE + 20.0, 0.0, 60.0, 215.0);
    }
    l.b.show(&own, 0.0, 0.0);
    if fed && falls < 1.0 {
        biscuit(&mut l.m, mix(118.0, x + 17.0, falls), mix(128.0, GROUND - 27.0, falls) - 26.0 * (PI * falls).sin());
    }
    if yes.is_some() && t > 6.35 && t < 6.75 {
        l.m.words("HONK", r(x) + 4.0, GROUND - 54.0, 2.0, 0xFFF1B8, Some(OUTLINE), flat);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.25, 0.0), (0.85, 1.0), (7.45, 1.0), (8.05, 0.0)]);
    if on <= 0.0 {
        return;
    }
    land(&mut l.b, cx.c);
    l.b.stamp(&castle(), GATE - 14.0, GROUND - 50.0);
    for q in [-2.0, 56.0] {
        l.b.line(GATE + q, GROUND - 44.0, GATE + q, GROUND - 70.0, 0x5A4636);
    }
    let up = match verdict(cx) {
        Some(true) => bridge_up(t),
        // (they give it a little tug)
        Some(false) => 1.0 - 0.07 * bump(t, 5.4, 6.0),
        None => 1.0,
    };
    portcullis(&mut l.b, 22.0 * (1.0 - up));
    bridge(&mut l.m, up);
    if verdict(cx) == Some(true) && t > 6.05 && t < 6.7 {
        let u = (t - 6.05) / 0.6;
        for i in (0..16).map(f64::from) {
            l.m.disc(40.0 + (rnd(i) - 0.5) * (20.0 + 40.0 * u), GROUND - 8.0 * u * rnd(i + 4.0), 2.6 * (1.0 - u), 0xD9CDB8);
        }
    }
    visitor(t, cx, l);
    // the top of the wall, in front of whoever stands up there
    for i in 0..5 {
        let a = GATE - 14.0 + i as f64 * 16.0;
        stone(&mut l.f, a, GROUND - 47.0, 10.0, 9.0, 0x929AB6);
        l.f.rect(a, GROUND - 47.0, 10.0, 1.0, 0xD9DEF0);
    }
    l.f.rect(GATE - 14.0, GROUND - 40.0, 74.0, 3.0, 0xA6AEC8);
    l.f.rect(GATE - 14.0, GROUND - 37.0, 74.0, 1.0, 0x5E6680);
    for x in [&mut l.b, &mut l.m, &mut l.f] {
        chat_only(x);
        x.thin(on);
    }
}

// -------------------------------------------------------------------------------------- the letter ---

/// It unrolls from its middle. As tall as it has to be for what it says.
fn letter(t: f64, cx: &Cx, g: &mut G) {
    let k = shut(t, 0.65, 1.0, ASK);
    if k <= 0.0 {
        return;
    }
    // as big as the words can be, with what's less important after them if there's room, or else under them
    let (what, more) = cx.said.text.trim().split_once('\n').unwrap_or((cx.said.text.trim(), ""));
    let more = more.split_whitespace().collect::<Vec<_>>().join(" ");
    let first = g.wide(what, true, 18.0);
    let beside = first + 28.0 + g.wide(&more, false, 14.0) <= 350.0;
    let all = if more.is_empty() || beside { what.to_string() } else { format!("{what}\n{more}") };
    let ways = [(18.0, 1, 34.0), (14.0, 2, 42.0), (11.5, 3, 48.0)];
    let (size, most, tall) = *ways.iter().find(|w| g.lines(&all, w.0, 336.0, 99).len() <= w.1).unwrap_or(&ways[2]);
    let lines = g.lines(&all, size, 336.0, most);
    let low = tall - 34.0;
    let full = 134.0 + low;
    let h = full * k;
    let y = 136.0 + (full - h) / 2.0;
    g.only(0.0, y - 14.0, CW, h + 28.0);
    g.round(26.0, y, 396.0, h, 2.0, Some(0xF1E2BC), Some((0x8A6A3A, 1.4)));
    g.with(|g| {
        g.only(26.0, y, 396.0, h);
        let head = crate::chat::fit(&cx.said.head.to_uppercase(), 13.2, 350.0);
        g.text(&head, 46.0, 164.0, true, 12.5, 0x7A2233, Al::Left);
        g.round(44.0, 174.0, 360.0, tall, 5.0, Some(0x2A2433), None);
        let step = size * 1.2;
        let top = 174.0 + tall / 2.0 - (lines.len() as f64 - 1.0) * step / 2.0 + size * 0.335;
        for (i, (l, bold)) in lines.iter().enumerate() {
            g.text(l, 56.0, top + i as f64 * step, *bold, size, if *bold { 0xB8F0C8 } else { 0xC9C2D9 }, Al::Left);
        }
        if beside {
            g.text(&more, (56.0 + first + 14.0).max(150.0), 196.0, false, 14.0, 0xC9C2D9, Al::Left);
        }
        even_buttons(g, 46.0, 220.0 + low, 300.0, cx.press(t, ASK, ASK + 0.3), k > 0.95);
        seal(g, 376.0, 238.0 + low);
    });
    for q in [y - 8.0, y + h - 4.0] {
        g.round(16.0, q, 416.0, 12.0, 6.0, Some(0xC99A5A), Some((0x6E4A22, 1.3)));
        g.round(10.0, q + 1.5, 10.0, 9.0, 4.0, Some(0x8A5A2A), None);
        g.round(428.0, q + 1.5, 10.0, 9.0, 4.0, Some(0x8A5A2A), None);
    }
}
/// Red wax with a pair of eyes in it.
fn seal(g: &mut G, x: f64, y: f64) {
    let l: Vec<_> = (0..20).map(|i| {
        let a = i as f64 / 20.0 * TAU;
        let q = 17.0 + 1.8 * (a * 7.0).sin();
        (x + a.cos() * q, y + a.sin() * q)
    }).collect();
    g.poly(&l, 0x8E1F30);
    g.oval(x - 1.0, y - 1.0, 12.0, 12.0, 0xC8384C);
    for q in [-1.0, 1.0] {
        g.oval(x + q * 4.5 - 1.0, y - 1.0, 2.6, 4.6, 0xF1E2BC);
    }
}

// --------------------------------------------------------------------------------------- everybody ---

/// On the wall, looking from the goose to the letter and back.
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let up = if cx.team { Spot { x: 312.0, y: 360.0, s: 0.5 } } else { Spot { x: 356.0, y: 356.0, s: 0.5 } };
    let p = path(t, &[(0.3, cx.home), (1.0, up), (7.3, up), (8.3, cx.home)]);
    let looks = keys(t, &[(1.6, 0.0), (1.9, 1.0), (ASK, 1.0), (ASK + 0.2, 0.0)]);
    let to = (cx.c * 1.5).sin();
    see(&mut e, p, if to > 0.0 { (60.0, 470.0) } else { (220.0, 200.0) }, looks * cl(to.abs() * 3.0));
    e.lid = 0.22 * keys(t, &[(1.5, 0.0), (1.8, 1.0), (ASK, 1.0), (ASK + 0.2, 0.0)]);
    if verdict(cx).is_some() {
        e.y += 8.0 * hill(t, ASK + 0.15, ASK + 0.45);
        see(&mut e, p, (120.0, 480.0), keys(t, &[(5.5, 0.0), (5.8, 1.0), (6.9, 1.0), (7.1, 0.0)]));
        e.joyful(t, 6.6, 8.2, 6.0);
    }
    e.blink(cx.c, 2.7);
    e.blink(cx.c, 4.1);
    idle(&mut e, t, cx, 4.95, 1.4);
    let w = worn_by(t, 0.95, 7.1, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    let team = cx.team;
    a.under = Some(Box::new(move |x| {
        mug(x, &e, w);
        if w > 0.5 && !team {
            thinned(x, worn_by(t, 1.2, 7.0, 0), |x| {
                x.line_by(116.0, 140.0, 116.0, 44.0, 0x8A5A30, 2.0);
                shape(x, 116.0, 46.0, &[(-1.0, -12.0), (2.0, -12.0), (2.0, 0.0), (12.0, -3.0), (12.0, 12.0), (2.0, 8.0), (-1.0, 8.0)], 0xC6CDE0);
            });
        }
    }));
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| helmet(x, 0x7D63FF))));
    a
}
fn boat(x: &mut Px) {
    shape(x, 80.0, 98.0, &[(-34.0, -6.0), (34.0, -6.0), (26.0, 10.0), (-26.0, 10.0)], 0x8A5A30);
    x.rect(46.0, 92.0, 68.0, 2.0, 0xC9945E);
    x.line_by(104.0, 96.0, 122.0, 66.0, 0xC9945E, 2.0);
    x.line(122.0, 66.0, 124.0, 108.0, 0xE8ECF6);
    hand(x, 104.0, 95.0);
}
/// A trumpet with a cloth in one's own colour, `a` raised.
fn trumpet(x: &mut Px, c: C, a: f64, clock: f64) {
    let y = 104.0 - 14.0 * a;
    x.line_by(96.0, 96.0, 112.0, y, 0xC9962E, 3.0);
    shape(x, 112.0, y, &[(-2.0, -2.0), (8.0, -7.0), (8.0, 7.0), (-2.0, 2.0)], 0xE9B63A);
    for j in (0..7).map(f64::from) {
        x.rect(98.0 + j * 1.6, 99.0 - j * 1.2 * a, 1.0, 7.0, c);
    }
    if a > 0.8 {
        for j in (0..2).map(f64::from) {
            x.rect(106.0 + j * 5.0, y - 14.0 - 3.0 * (clock * 9.0 + j).sin(), 2.0, 2.0, 0xFFF1B8);
        }
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let (clock, yes) = (cx.c, verdict(cx));
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let glad = |q: &mut Actor, a: f64, hop: f64| {
            if yes.is_some() {
                q.e.joyful(t, a, if i > 1 { 7.1 } else { 7.0 }, hop);
            }
        };
        let (job, prop): (_, Art) = match i {
            0 => {
                let j = Job { x: 412.0, y: 362.0, s: 0.34, from: 0.6, back: 7.05, right: false };
                j.go(q, cx, i, t);
                // on the winch
                let w = if yes == Some(true) { keys(t, &[(5.4, 0.0), (5.5, 1.0), (6.0, 1.0), (6.1, 0.0)]) } else { 0.0 };
                q.e.y += 6.0 * (clock * 22.0).sin() * w;
                q.e.lid = q.e.lid.max(0.3 * w);
                glad(q, 6.2, 6.0);
                (Some(j), Box::new(|_: &mut Px| {}))
            }
            1 => {
                let j = Job { x: 178.0, y: 484.0, s: 0.34, from: 0.75, back: 7.0, right: true };
                let k = j.go(q, cx, i, t);
                q.y += 2.5 * (clock * 2.4).sin() * k;
                q.e.x += k * 8.0 * (clock * 1.1).sin();
                match yes {
                    Some(true) => gasp(&mut q.e, bump(t, 5.95, 6.4)),
                    _ => glad(q, 6.1, 5.0),
                }
                (Some(j), Box::new(boat))
            }
            _ => {
                glad(q, 6.1, 6.0);
                let blows = keys(t, &[(0.9, 0.0), (1.1, 1.0), (1.5, 1.0), (1.7, 0.2)]) + if yes.is_some() { 0.8 * keys(t, &[(6.0, 0.0), (6.2, 1.0)]) } else { 0.0 };
                (None, Box::new(move |x: &mut Px| trumpet(x, c, blows, clock)))
            }
        };
        dressed(q, t, i, (0.8, 7.0), job, true, move |x| helmet(x, c), prop);
    }
}

// ----------------------------------------------------- what several of the announcements share ---

/// What goes round square words, so that they can be read on anything.
pub(super) const OUTLINE: C = 0x140D24;

/// Something that one of the others does in the chat: where, how big, when it sets off and when it goes back. `right`: round by
/// the right-hand side, for places low down.
#[derive(Clone, Copy)]
pub(super) struct Job {
    pub x: f64,
    pub y: f64,
    pub s: f64,
    pub from: f64,
    pub back: f64,
    pub right: bool,
}
impl Job {
    /// On its way there or back, or there. Gives how far it is (0 to 1).
    pub fn go(&self, q: &mut Actor, cx: &Cx, i: usize, t: f64) -> f64 {
        const LONG: f64 = 1.05;
        let k = keys(t, &[(self.from, 0.0), (self.from + LONG, 1.0), (self.back, 1.0), (self.back + LONG, 0.0)]);
        let h = cx.seats[i];
        if self.right {
            let bend = |p: f64, u: f64, v: f64, z: f64| (1.0 - k).powi(3) * p + 3.0 * (1.0 - k).powi(2) * k * u + 3.0 * (1.0 - k) * k * k * v + k.powi(3) * z;
            q.x = bend(h.x, mix(h.x, 430.0, 0.6), 490.0, self.x);
            q.y = bend(h.y, 120.0, 410.0, self.y);
        } else {
            q.x = mix(h.x, self.x, ease((k - 0.05) / 0.7));
            q.y = h.y + 60.0 * ease(k / 0.35) + (self.y - h.y - 60.0) * ease((k - 0.35) / 0.65);
        }
        q.s = mix(h.s, self.s, k);
        q.e.x *= 1.0 - k;
        q.e.y *= 1.0 - k;
        k
    }
}
/// One of the others watches the leader a moment late, also when that moves by the clock that never stops.
pub(super) fn follow(q: &mut Actor, i: usize, t: f64, cx: &Cx, s: &Scene) {
    let late = Cx { c: cx.c - 0.07 * (cx.others() - i) as f64, ..cx.clone() };
    q.e = mate(i, t, &late, s).e;
}
/// On from `a`, off again from `b`, one after another.
pub(super) fn worn_by(t: f64, a: f64, b: f64, i: usize) -> f64 {
    let i = i as f64;
    keys(t, &[(a + i * 0.06, 0.0), (a + 0.34 + i * 0.06, 1.0), (b + i * 0.05, 1.0), (b + 0.34 + i * 0.05, 0.0)])
}
/// One of the others, dressed from `on` to `off`: a hat, a dark face behind the eyes if it needs one (`face`), and what it holds,
/// which with a job in the chat it only has while it's there.
#[allow(clippy::too_many_arguments)]
pub(super) fn dressed<'a>(q: &mut Actor<'a>, t: f64, i: usize, (on, off): (f64, f64), job: Option<Job>, face: bool, hat: impl Fn(&mut Px) + 'a, prop: impl Fn(&mut Px) + 'a) {
    let w = worn_by(t, on, off, i);
    let held = job.map_or(w, |j| worn_by(t, on.max(j.from + 0.75), off.min(j.back - 0.2), 0));
    let (e, at) = (q.e, Spot { x: q.x, y: q.y, s: q.s });
    q.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| hat(x));
        if held > 0.0 {
            thinned(x, held, |x| prop(x));
        }
        if job.is_some() {
            cut_at(x, at, FOOT);
        }
    }));
    if face {
        q.under = Some(Box::new(move |x| mug(x, &e, held)));
    }
}
/// A dark face behind the eyes.
pub(super) fn mug(x: &mut Px, e: &Pair, w: f64) {
    mug_in(x, e, w, 0x171326);
}
pub(super) fn mug_in(x: &mut Px, e: &Pair, w: f64, c: C) {
    don_from(x, e, w, 0.0, |x| {
        x.oval(80.0, 80.0, 26.0, 16.0, c);
        x.oval(80.0, 77.0, 26.0, 14.0, c);
    });
}
pub(super) fn hand(x: &mut Px, px: f64, y: f64) {
    const SKIN: C = 0xE0A878;
    x.rect(px - 2.0, y - 2.0, 5.0, 5.0, SKIN);
    x.rect(px - 2.0, y - 2.0, 5.0, 1.0, light(SKIN, 0.45));
    x.rect(px + 2.0, y - 1.0, 1.0, 4.0, dark(SKIN, 0.3));
}
/// Eyes that are at `p` look at this place, this much.
pub(super) fn see(e: &mut Pair, p: Spot, (x, y): (f64, f64), k: f64) {
    e.x += k * 19.0 * ((x - p.x) / 120.0).tanh();
    e.y += k * 13.0 * ((y - p.y) / 120.0).tanh();
}
pub(super) fn gasp(e: &mut Pair, k: f64) {
    e.size *= 1.0 + 0.14 * k;
    e.y -= 5.0 * k;
}
/// A shaded shape in shades of one colour.
pub(super) fn shape(x: &mut Px, px: f64, y: f64, l: &[(f64, f64)], c: C) {
    x.plate(r(px), r(y), l, &tones(c));
}
/// A plain box with a bright and a dark edge.
pub(super) fn block(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    let t = tones(c);
    x.rect(px, y, w, h, c);
    x.rect(px, y, w, 1.0, t[4]);
    x.rect(px, y, 1.0, h, t[3]);
    x.rect(px, y + h - 1.0, w, 1.0, t[0]);
    x.rect(px + w - 1.0, y, 1.0, h, t[1]);
}
pub(super) fn chat_only(x: &mut Px) {
    x.clear(0.0, 0.0, 160.0, 44.0);
    x.clear(0.0, 189.0, 160.0, 30.0);
}
pub(super) fn tune(at: f64, l: &[f64], loud: f64, step: f64, what: crate::grp::update::Noise) -> Notes {
    super::a09::tune(at, l, loud, step, what)
}
/// Open from `a` to `b`, and shut again just after the answer.
pub(super) fn shut(t: f64, a: f64, b: f64, ask: f64) -> f64 {
    keys(t, &[(a, 0.0), (b, 1.0), (ask + 0.36, 1.0), (ask + 0.66, 0.0)])
}
/// The messages, fainter while the scene is on.
pub(super) fn dimmed(t: f64, g: &mut G, (a, b, c, d): (f64, f64, f64, f64), low: f64) {
    let k = keys(t, &[(a, 1.0), (b, low), (c, low), (d, 1.0)]);
    g.all_by(|_| (k, 0.0, 0.0));
}
/// The announcement's buttons, all of the same colour, so that nothing speaks for one of them. No wider than `room`.
pub(super) fn even_buttons(g: &mut G, x: f64, y: f64, room: f64, down: Option<usize>, live: bool) {
    let l = &g.cx.said.btn;
    let wide = l.iter().map(|s| g.wide(s, true, 14.0) + 42.0).sum::<f64>() - 10.0;
    let k = (room / wide).min(1.0);
    g.with(|g| {
        g.shift(x, y + 17.0 * (1.0 - k));
        g.scale(k, k);
        let mut x = 0.0;
        for (i, s) in l.iter().enumerate() {
            let w = g.wide(s, true, 14.0) + 32.0;
            g.round(x, 0.0, w, 34.0, 17.0, Some(if down == Some(i) { 0x7D63FF } else { 0x474B60 }), None);
            g.text(s, x + 16.0, 22.0, true, 14.0, 0xFFFFFF, Al::Left);
            if live {
                g.tap(i, x, 0.0, w, 34.0);
            }
            x += w + 10.0;
        }
    });
}
/// How tall `question` is.
pub(super) fn question_tall(cx: &Cx) -> f64 {
    card_tall(cx, 420.0)
}
/// An announcement's card at the top of the chat, with those buttons. `k` is how far open it is, `kb` how much of the buttons
/// is there.
pub(super) fn question(g: &mut G, k: f64, kb: f64, down: Option<usize>) {
    let (x, y, w, cx) = (14.0, 134.0, 420.0, g.cx);
    if k <= 0.0 {
        return;
    }
    let h = question_tall(cx);
    g.with(|g| {
        g.shift(x + w / 2.0, y + h / 2.0);
        g.scale(mix(0.12, 1.0, k), mix(0.28, 1.0, k));
        g.shift(-x - w / 2.0, -y - h / 2.0);
        g.alpha(k * 3.0);
        let (edge, ink) = if cx.said.alert { (AMBER, AMBER) } else { (0x543AD9, LILAC) };
        g.round(x, y, w, h, 16.0, Some(0x282A36), Some((edge, 1.6)));
        g.alpha(k * 2.0 - 1.0);
        let head = crate::chat::fit(&cx.said.head.to_uppercase(), 12.5, (w - 40.0) as f32);
        g.text(&head, x + 16.0, y + 25.0, true, 12.5, ink, Al::Left);
        // (smaller if there's a lot of it: nobody should say yes to something they can't see)
        let ways = [(16.5, 3, 24.0), (13.5, 4, 18.0), (11.5, 5, 14.6)];
        let (size, most, step) = *ways.iter().find(|q| g.lines(&cx.said.text, q.0, w - 36.0, 99).len() <= q.1).unwrap_or(&ways[2]);
        for (i, (l, bold)) in g.lines(&cx.said.text, size, w - 36.0, most).iter().enumerate() {
            g.text(l, x + 16.0, y + 34.0 + size * 0.97 + i as f64 * step, *bold, size, if *bold { 0xF4F5FA } else { 0xC9CBDA }, Al::Left);
        }
    });
    g.with(|g| {
        g.alpha(kb);
        even_buttons(g, x + 16.0, y + h - 44.0, w - 32.0, down, kb > 0.9);
    });
}
