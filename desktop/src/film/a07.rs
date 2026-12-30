//! Surprise Party: the lights go down, somebody tiptoes to the switch, and the whole chat shouts surprise. A cake rolls in, the
//! candles are blown out, and the news floats off with the balloons. The others hide, jump out, and help to blow.

use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE};
use crate::grp::update::theme;
use std::rc::Rc;

/// The light goes on, the candles go out, and off it all goes.
const LIGHT: f64 = 1.6;
const BLOW: f64 = 4.35;
const OUT: f64 = 6.05;
const BRIGHTS: [C; 6] = [0xFF6B8B, 0xFFC740, 0x40D6BF, 0x94BEFF, 0xB8A1FF, 0xFF9E5C];
const BANNER: &str = "HAPPY BIRTHDAY";

pub const SCENE: Scene = Scene {
    id: "A7",
    name: "Surprise Party",
    when: When::Party,
    len: |_| 7.8,
    wait: Some((5.25, 5.7)),
    read: 2.2,
    tidy: false,
    sounds,
    sample: || Said::new("TODAY", "It's Sam's birthday", &["Send A Message", "Thanks"], false),
    paint,
    words: |t, _, g| {
        let k = keys(t, &[(2.0, 1.0), (2.3, 0.1), (6.5, 0.1), (7.1, 1.0)]);
        g.all_by(|i| (k, 0.0, -15.0 * hill(t, LIGHT + i as f64 * 0.05, LIGHT + 0.4 + i as f64 * 0.05)));
    },
    actor,
    extras: Some(guests),
    team: Some(team),
    mid: Some(|t, _, g| g.dark(0x03040A, keys(t, &[(0.25, 0.0), (0.65, 0.84), (LIGHT - 0.03, 0.84), (LIGHT + 0.1, 0.0)]))),
    top: Some(card),
    shelf: Some(|t, cx, x| {
        if t > OUT {
            balloons(x, t, cx, SHELF as f64);
        }
    }),
    ..USUAL
};

fn off(t: f64) -> f64 {
    keys(t, &[(OUT, 0.0), (OUT + 1.0, 1.0)])
}
fn card(t: f64, cx: &Cx, g: &mut G) {
    let (k, u) = (keys(t, &[(1.85, 0.0), (2.2, 1.0)]), off(t));
    let a = 1.0 - if cx.team { u * 1.9 } else { u * u * 1.05 };
    if a > 0.0 {
        g.alpha(a);
        g.shift(0.0, -330.0 * u);
        g.turn(-0.05 * u);
        g.notice(14.0, 182.0, 420.0, k, cx.press(t, 5.75, 6.02));
    }
}
/// How much taller than usual the card is, with a lot of words: whoever hovers under it goes that much lower.
fn taller(cx: &Cx) -> f64 {
    let lines: usize = cx.said.text.trim().lines().map(|l| crate::bubble::wrap(l.trim(), 17.5, 384.0).len()).sum();
    lines.clamp(1, 3).saturating_sub(1) as f64 * 24.0
}

// ----------------------------------------------------------------------------------- the things ---

fn cone(c: C, c2: C) -> Rc<Pic> {
    pic(&format!("A7cone{c}"), 40, 52, (20.0, 48.0), |x| {
        x.plate(0.0, 0.0, &[(-13.0, -12.0), (0.0, -41.0), (13.0, -12.0), (7.0, -10.0), (-7.0, -10.0)], &tones(c));
        for j in -40..-9 {
            for i in -13..13 {
                let (a, b) = (i as f64, j as f64);
                if (a + b * 0.8 + 90.0) % 9.0 < 3.2 && x.get(a, b).is_some() {
                    x.dot(a, b, if a < -2.0 - (-12.0 - b) * 0.1 { light(c2, 0.35) } else { c2 });
                }
            }
        }
        x.disc(0.0, -41.0, 4.0, c2);
        x.disc(-1.0, -42.0, 2.0, PURE);
    })
}
/// A hat that comes down on to the eyes and appears square by square.
fn hat(x: &mut Px, p: &Pic, k: f64) {
    if k > 0.0 {
        x.stamp(p, 80.0, 80.0 - 16.0 * (1.0 - ease(k)));
        x.thin(k * 1.4);
    }
}
/// Two layers of cake on a trolley. The candles come later.
fn cake() -> Rc<Pic> {
    pic("A7cake", 84, 60, (42.0, 58.0), |x| {
        for q in [-32.0, 32.0] {
            x.rect(q - 1.0, -13.0, 3.0, 8.0, 0x8A8CA6);
            x.rect(q - 1.0, -13.0, 1.0, 8.0, 0xDDDFEC);
            x.disc(q, -3.0, 4.0, 0x23252D);
            x.disc(q, -3.0, 2.0, 0xB9BCD2);
        }
        x.rect(-32.0, -7.0, 64.0, 2.0, 0x8A8CA6);
        x.plate(0.0, 0.0, &[(-40.0, -16.0), (40.0, -16.0), (38.0, -12.0), (-38.0, -12.0)], &[0x3A2A4A, 0x7D7F98, 0xB9BCD2, 0xDDDFEC, PURE]);
        let pink = tones(0xF2A7BE);
        x.plate(0.0, -16.0, &[(-30.0, -12.0), (30.0, -12.0), (30.0, 0.0), (-30.0, 0.0)], &pink);
        x.plate(0.0, -28.0, &[(-20.0, -8.0), (20.0, -8.0), (20.0, 0.0), (-20.0, 0.0)], &pink);
        for (half, y, deep, white) in [(30, -29.0, 2.2, -20), (20, -37.0, 1.8, -12)] {
            for i in -half..half {
                x.rect(i as f64, y, 1.0, 3.0 + r(deep * (i as f64 * 0.42).sin().abs()), if i < white { PURE } else { 0xFFF3E2 });
            }
        }
        x.rect(-30.0, -20.0, 60.0, 2.0, 0x8A4A2C);
        for i in 0..8 {
            x.disc(-25.0 + i as f64 * 7.1, -17.5, 1.6, BRIGHTS[i % 5]);
        }
    })
}
fn balloon(x: &mut Px, px: f64, y: f64, c: C, t: f64) {
    for j in 0..30 {
        let j = j as f64;
        x.dot(px + (j * 0.25 + t * 2.0).sin() * 1.2, y + 13.0 + j, 0x8D8FA8);
    }
    let t = tones(c);
    x.oval(px, y, 10.0, 12.0, t[1]);
    x.oval(px - 0.6, y - 0.8, 9.0, 11.0, c);
    x.oval(px - 3.0, y - 4.0, 4.0, 5.0, t[3]);
    x.oval(px - 4.0, y - 6.0, 1.6, 2.4, t[4]);
    x.rect(px - 2.0, y + 12.0, 4.0, 2.0, t[1]);
}
/// Four of them, up from the field, and off at the end. `down`: how far below the picture's top the box's nought is.
fn balloons(x: &mut Px, t: f64, cx: &Cx, down: f64) {
    if t <= LIGHT {
        return;
    }
    let up = keys(t, &[(OUT, 0.0), (OUT + 1.1, 1.0)]) * if cx.team { 225.0 } else { 190.0 };
    for (i, (px, y, c)) in [(13.0, 122.0, 0), (27.0, 134.0, 4), (134.0, 132.0, 2), (148.0, 120.0, 3)].into_iter().enumerate() {
        let i = i as f64;
        let y = y + keys(t, &[(LIGHT + 0.05 * i, 110.0), (2.6 + 0.1 * i, 0.0)]) - up + 2.0 * (cx.c * 1.6 + i * 2.0).sin() + down;
        if y > -46.0 {
            balloon(x, px + 2.0 * (cx.c * 1.1 + i).sin(), y, BRIGHTS[c], cx.c + i);
        }
    }
}
/// The banner's little flags, a letter on each.
fn bunting(x: &mut Px, c: f64, down: f64) {
    let hang = |x: f64| 4.5 * (x % 80.0 / 80.0 * PI).sin();
    for i in 0..160 {
        x.dot(i as f64, 46.0 + down + hang(i as f64), 0xE8E3D2);
    }
    for (i, ch) in BANNER.char_indices().filter(|c| c.1 != ' ') {
        let px = 6.0 + i as f64 * 11.35;
        let (y, s, col) = (47.0 + down + hang(px), (c * 3.0 + i as f64 * 0.7).sin() * 1.1, BRIGHTS[(i * 2 + usize::from(i > 5)) % 6]);
        for j in 0..14 {
            let n = j as f64;
            let w = if j < 8 { 10.0 } else { 10.0 * (14.0 - n) / 6.0 };
            let a = px + s * n / 12.0;
            x.rect(a - w / 2.0, y + n, w, 1.0, if j < 1 { light(col, 0.55) } else { col });
            if w > 2.0 {
                x.dot(a + w / 2.0 - 1.0, y + n, dark(col, 0.35));
            }
        }
        x.words(&ch.to_string(), px + s * 0.4 + 0.5, y + 2.0, 1.0, 0x1C1430, None, flat);
    }
}
fn popper(x: &mut Px, px: f64, y: f64, way: f64) {
    for i in 0..14 {
        let n = i as f64;
        let w = 2.0 + n * 0.55;
        x.rect(px + way * n, y - n - w / 2.0, 2.0, w, if i % 5 < 2 { GOLD } else { 0xB8324A });
    }
}
/// Paper shot out of a popper, that comes fluttering down.
fn paper(x: &mut Px, t: f64, a: f64, (px, y): (f64, f64), way: f64, seed: f64) {
    for i in 0..70 {
        let n = i as f64;
        let u = t - a - rnd(n + seed) * 0.12;
        if !(0.0..=3.4).contains(&u) {
            continue;
        }
        let (s, c) = (way + (rnd(n + seed + 3.0) - 0.5) * 0.85).sin_cos();
        let far = (70.0 + 130.0 * rnd(n + seed + 7.0)) * (1.0 - (-1.7 * u).exp()) / 1.7;
        let y = y + s * far + 15.0 * u * u;
        if y <= 214.0 {
            let (w, h) = if (u * 11.0 + n).sin() > 0.0 { (2.0, 1.0) } else { (1.0, 2.0) };
            x.rect(px + c * far + 3.0 * (u * 5.0 + n).sin(), y, w, h, BRIGHTS[i % 6]);
        }
    }
}
/// A party horn that rolls out, `k` of the way, to the left or right of a mouth.
fn horn(x: &mut Px, way: f64, k: f64, c: C) {
    let n = 5 + r(33.0 * k) as i32;
    for i in 0..n {
        let a = i as f64;
        let y = 99.0 - a * 0.18 + if k < 0.98 { 0.0 } else { (a * 0.8).sin() };
        x.rect(80.0 + way * (9.0 + a), y - 1.0, 1.0, if i < 5 { 4.0 } else { 6.0 }, if i < 5 { 0xF6F6F8 } else if i % 6 < 3 { c } else { 0xFFF1B8 });
    }
    if k < 0.95 {
        x.disc(80.0 + way * (10.0 + n as f64), 98.0 - n as f64 * 0.18, 3.4 * (1.0 - k) + 1.0, c);
    }
}
/// A present, `o` open, with a flower on a spring in it.
fn gift(x: &mut Px, px: f64, y: f64, o: f64, c: f64) {
    if o > 0.0 {
        let h = 20.0 * o * (1.0 + 0.12 * (c * 13.0).sin());
        for i in 0..h.ceil() as i32 {
            x.rect(px - 3.0 + ((i % 6) - 3).abs() as f64 * 2.0, y - 13.0 - i as f64, 2.0, 1.0, 0xB9BCD2);
        }
        let y = y - 15.0 - h;
        x.spark(px, y, 4.0, GOLD);
        x.disc(px, y, 3.0, GOLD);
        x.rect(px - 2.0, y - 1.0, 1.0, 2.0, 0x3A2800);
        x.rect(px + 1.0, y - 1.0, 1.0, 2.0, 0x3A2800);
    }
    x.plate(px, y, &[(-9.0, -12.0), (9.0, -12.0), (9.0, 0.0), (-9.0, 0.0)], &tones(0x5CA8D8));
    x.rect(px - 1.0, y - 12.0, 3.0, 12.0, 0xFFF1B8);
    x.with(|x| {
        x.shift(px - 10.0, y - 12.0);
        x.turn(-1.5 * o);
        x.plate(0.0, 0.0, &[(0.0, -4.0), (20.0, -4.0), (20.0, 0.0), (0.0, 0.0)], &tones(0x7FC0E8));
        x.rect(9.0, -4.0, 3.0, 4.0, 0xFFF1B8);
        x.rect(6.0, -7.0, 4.0, 3.0, 0xFFF1B8);
        x.rect(11.0, -7.0, 4.0, 3.0, 0xFFF1B8);
    });
}

fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if t > LIGHT {
        bunting(&mut l.m, cx.c, keys(t, &[(LIGHT, -28.0), (LIGHT + 0.4, 0.0), (OUT + 0.1, 0.0), (OUT + 0.6, -28.0)]));
        l.m.clear(0.0, 0.0, 160.0, 44.0);
    }
    balloons(&mut l.m, t, cx, 0.0);
    let low = keys(t, &[(LIGHT - 0.1, 18.0), (LIGHT + 0.02, 0.0), (2.5, 0.0), (2.9, 22.0)]);
    if low < 18.0 {
        popper(&mut l.m, -1.0 - low, 190.0 + low, 1.0);
        popper(&mut l.m, 160.0 + low, 190.0 + low, -1.0);
    }
    paper(&mut l.m, t, LIGHT + 0.04, (8.0, 178.0), -1.05, 1.0);
    paper(&mut l.m, t, LIGHT + 0.1, (152.0, 178.0), -2.09, 300.0);
    let x = keys(t, &[(1.7, 206.0), (2.75, 80.0), (OUT + 0.05, 80.0), (OUT + 1.0, -52.0)]);
    if t > 1.7 && x < 200.0 && x > -50.0 {
        l.f.stamp(&cake(), x, 189.0);
        candles(&mut l.f, t, cx.c, x);
    }
    // the cord of the light
    let c = keys(t, &[(0.45, -60.0), (0.85, 0.0), (1.42, 0.0), (1.56, 8.0), (1.68, 0.0), (1.72, 0.0), (1.98, -60.0)]);
    if c > -46.0 {
        l.f.rect(104.0, 44.0, 1.0, (82.0 + c).ceil() - 44.0, 0xD9D3C0);
        l.f.oval(104.0, 82.0 + c, 2.5, 3.6, 0xF5EFDC);
        l.f.rect(103.0, 80.0 + c, 1.0, 3.0, PURE);
    }
}
fn candles(x: &mut Px, t: f64, c: f64, px: f64) {
    for (i, col) in BRIGHTS.into_iter().take(5).enumerate() {
        let n = i as f64;
        let a = px - 14.0 + n * 7.0;
        x.rect(a - 1.0, 146.0, 2.0, 7.0, col);
        x.rect(a - 1.0, 148.0, 2.0, 1.0, PURE);
        x.rect(a - 1.0, 150.0, 2.0, 1.0, PURE);
        if t > BLOW + n * 0.05 {
            x.steam(t, BLOW + n * 0.05, (a, 144.0), (if i % 2 == 1 { 3.0 } else { -3.0 }, -16.0), 1.0, 5, [0xC9CBDA, 0x8D8FA8], n);
        } else {
            let (lean, s) = (bump(t, BLOW - 0.3, BLOW + 0.35) * 3.0, (c * 13.0 + n * 2.0).sin() * 0.6);
            x.oval(a - 0.5 + s - lean, 143.0, 1.6, 2.4, 0xFF9A2E);
            x.oval(a - 0.5 + s * 0.5 - lean * 0.6, 144.0, 1.0, 1.6, 0xFFF1B8);
        }
    }
}

// ------------------------------------------------------------------------------------- everybody ---

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let h = cx.home;
    let way = [(0.45, h), (1.25, Spot { x: 352.0, y: 214.0, s: 0.6 }), (1.72, Spot { x: 352.0, y: 214.0, s: 0.6 }), (2.75, Spot { x: 224.0, y: 373.0, s: 0.7 }), (OUT + 0.05, Spot { x: 224.0, y: 373.0, s: 0.7 }), (OUT + 1.15, h)];
    let at = |f: fn(&Spot) -> f64| keys(t, &way.map(|w| (w.0, f(&w.1))));
    let p = Spot { x: at(|p| p.x), y: at(|p| p.y), s: at(|p| p.s) };
    // on tiptoe, and a look about
    if t > 0.5 && t < 1.25 {
        e.y -= 9.0 * ((t - 0.5) * TAU / 0.38).sin().abs();
    }
    e.x += keys(t, &[(0.2, 0.0), (0.4, -7.0), (0.55, -7.0), (0.8, 5.0), (1.2, 0.0)]);
    e.y += keys(t, &[(1.42, 0.0), (1.56, 16.0), (1.72, 0.0)]);
    e.joyful(t, LIGHT + 0.1, 3.6, 14.0);
    let blow = keys(t, &[(3.85, 0.0), (4.15, 1.0), (BLOW, 1.0), (4.7, 0.0)]);
    e.size = 1.0 + 0.1 * keys(t, &[(3.75, 0.0), (4.1, 1.0), (4.25, 0.0)]);
    if t > 4.15 {
        e.h = 1.0 - 0.45 * blow;
    }
    e.y += 8.0 * blow * if t > 4.15 { 1.0 } else { 0.2 };
    if t > BLOW {
        e.h = mix(0.55, 1.0, ease((t - BLOW) / 0.35));
    }
    e.joyful(t, 4.8, 6.9, 10.0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| hat(x, &cone(PURPLE, GOLD), cl((t - LIGHT + 0.05) / 0.3) * (1.0 - cl((t - 6.5) / 0.4)))));
    a
}
/// When it's alone, two friends turn up all the same.
fn guests<'a>(t: f64, cx: &'a Cx) -> Vec<Actor<'a>> {
    if cx.team {
        return vec![];
    }
    [(0xF5BC5D, -1.0, 0.0), (0x94BEFF, 1.0, 0.2)].into_iter().enumerate().map(|(i, (c, side, late))| {
        let mut e = EYES;
        let k = keys(t, &[(0.55 + late, 0.0), (1.25 + late, 1.0), (OUT + 0.1 + late, 1.0), (OUT + 0.8 + late, 0.0)]);
        let x = mix(-50.0, 46.0, k);
        e.joyful(t, LIGHT, OUT + 0.8, 16.0);
        e.blink(t, 1.32);
        if t < LIGHT {
            e.x -= 9.0 * side;
        }
        if t < 1.3 + late && k > 0.0 && k < 1.0 {
            e.y -= 10.0 * ((t - 0.55 - late) * TAU / 0.36).sin().abs();
        }
        let mut a = Actor::at(Spot { x: if side < 0.0 { x } else { CW - x }, y: 492.0, s: 0.4 }, e, Whose::Extra(c));
        let (c, c2) = if i == 0 { (BRIGHTS[2], BRIGHTS[1]) } else { (BRIGHTS[0], BRIGHTS[3]) };
        a.over = Some(Box::new(move |x| hat(x, &cone(c, c2), cl((t - LIGHT + 0.05) / 0.25))));
        a
    }).collect()
}
/// Two hide by the text field and jump out: one blows a party horn, one has a present with a spring in it. The next two hover
/// either side of the cake and help to blow; any more cheer from the shelf.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let more = taller(cx);
    for (i, q) in l.iter_mut().enumerate() {
        let n = i as f64;
        let w = keys(t, &[(LIGHT - 0.02, 0.0), (LIGHT + 0.22, 1.0), (6.35, 1.0), (6.7, 0.0)]);
        let cols = [(2, 0), (1, 2), (3, 1), (4, 5), (0, 3)][i];
        match i {
            0 | 1 => {
                let k = keys(t, &[(0.55 + n * 0.2, 0.0), (1.3 + n * 0.2, 1.0), (OUT + 0.15 + n * 0.1, 1.0), (OUT + 0.95 + n * 0.1, 0.0)]);
                q.near(cx, i, k, [48.0, 400.0][i], 486.0, 0.46, 0.0, 1);
                if t < LIGHT {
                    q.y -= 36.0 * ((t - 0.55) * TAU / 0.4).sin().abs() * k * (1.0 - k);
                    q.e.x += [9.0, -9.0][i] * k;
                    q.e.blink(t, 1.36);
                }
                q.e.joyful(t, LIGHT, [2.5, 3.1][i], 16.0);
                if i == 1 {
                    q.e.joyful(t, 3.55, 5.9, 12.0);
                } else {
                    q.e.joyful(t, 4.75, 5.9, 10.0);
                }
            }
            2 | 3 => {
                let a = [1.8, 2.25][i - 2];
                let k = keys(t, &[(a, 0.0), ([2.6, 3.0][i - 2], 1.0), (OUT + 0.1, 1.0), (OUT + 0.9, 0.0)]);
                q.near(cx, i, k, [138.0, 312.0][i - 2], 336.0 + more + 4.0 * (cx.c * 2.2 + n).sin() * k, 0.32, 0.0, 2);
                q.look(k * (1.0 - q.e.joy), 224.0, 430.0);
                q.e.h *= 1.0 - 0.45 * keys(t, &[(BLOW - 0.12, 0.0), (BLOW, 1.0), (4.7, 0.0)]);
            }
            _ => q.e.joyful(t, LIGHT + 0.1, 3.4, 16.0),
        }
        let late = 0.1 * n;
        let h = match i {
            0 => keys(t, &[(2.75, 0.0), (2.95, 1.0), (3.2, 0.95), (3.35, 0.1), (3.5, 1.0), (3.8, 1.0), (3.95, 0.0)]),
            1 => 0.0,
            _ => keys(t, &[(2.95 + late, 0.0), (3.1 + late, 1.0), (3.4 + late, 1.0), (3.55 + late, 0.0), (5.0 + late, 0.0), (5.15 + late, 1.0), (5.4 + late, 1.0), (5.55 + late, 0.0)]),
        };
        if h > 0.4 {
            q.e.h *= 1.0 - 0.2 * h;
        }
        let (e, c) = (q.e, cx.c);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| x.stamp(&cone(BRIGHTS[cols.0], BRIGHTS[cols.1]), 80.0, 80.0));
            if i == 1 {
                don_from(x, &EYES, worn(t, 2.15, 5.95, 0), 20.0, |x| gift(x, 44.0, 112.0, keys(t, &[(3.25, 0.0), (3.45, 1.15), (3.6, 1.0)]), c));
            } else {
                don_from(x, &e, worn(t, 2.3, 5.75, i), 8.0, |x| horn(x, side, h, HATS[i]));
            }
        }));
    }
}

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(250.0, 300.0, 90.0, 350.0, 0.12, Sine), (1560.0, 2200.0, 900.0, 50.0, 0.2, Hiss), (1660.0, 900.0, 3000.0, 500.0, 0.12, Hiss), (4200.0, 1600.0, 500.0, 420.0, 0.12, Hiss), (4650.0, 1568.0, 2093.0, 350.0, 0.1, Sine)];
    l.extend([700.0, 950.0, 1200.0].map(|a| (a, 900.0, 700.0, 40.0, 0.06, Hiss)));
    for more in [pop(1.66), pop(1.74), theme::tune(1.8, &[523.0, 659.0, 784.0, 1047.0], 0.12, 95.0, Square), bing(2.1), whoosh(6.05, true, 600.0)] {
        l.extend(more);
    }
    l
}
