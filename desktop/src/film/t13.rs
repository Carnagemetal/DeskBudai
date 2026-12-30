//! Vault Heist: down a rope and between the laser beams, into the vault. Every message goes in the swag sack; the alarm goes, and
//! it's up the rope again, with one coin left behind. The others drive the van, keep a lookout and hold the rope.

use super::t06::{CLOTHES, SKIN, chat_only, cut_at, dress, fits, hat_drop, lane, paw, upto, wipe};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE};
use crate::grp::update::theme::gear::gem;
use crate::grp::update::theme::tune;
use std::rc::Rc;

/// The vault's door; when each message is grabbed, the sack is tied, the alarm goes, it freezes, and it goes up.
const DOOR: (f64, f64) = (129.0, 156.0);
const GRAB: [f64; 4] = [4.85, 5.2, 5.55, 5.9];
const TIE: f64 = 6.35;
const ALARM: f64 = 6.55;
const FREEZE: f64 = 7.05;
const UP: f64 = 7.5;
const GLOVE: C = 0xE8E4DC;
const SUIT: C = 0x2B3048;

pub const SCENE: Scene = Scene {
    id: "T13",
    name: "Vault Heist",
    when: When::Clear,
    len: |_| 9.7,
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    mid: Some(van),
    over_team: Some(rope_over),
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let mut l = tune(1.0, &[147.0, 0.0, 175.0, 0.0, 147.0, 0.0, 196.0, 185.0], 0.08, 210.0, Sine);
    l.push((1000.0, 900.0, 500.0, 300.0, 0.06, Hiss));
    l.extend([1.8, 2.5, 3.1].map(|a| (a * 1000.0, 300.0, 700.0, 140.0, 0.06, Hiss)));
    l.extend((0..9).map(|i| (3900.0 + i as f64 * 70.0, 1900.0 + (i % 2) as f64 * 300.0, 1500.0, 25.0, 0.13, Hiss)));
    l.extend([(4500.0, 500.0, 260.0, 120.0, 0.2, Square), (4560.0, 90.0, 60.0, 700.0, 0.22, Sine)]);
    for (i, a) in GRAB.iter().enumerate() {
        l.extend([(a * 1000.0, 400.0, 1300.0, 330.0, 0.09, Hiss), ((a + 0.42) * 1000.0, 170.0 + i as f64 * 20.0, 80.0, 130.0, 0.24, Sine)]);
    }
    l.extend((0..3).map(|i| (ALARM * 1000.0 + i as f64 * 400.0, 880.0, 660.0, 330.0, 0.12, Square)));
    l.extend([(UP * 1000.0, 300.0, 1700.0, 420.0, 0.14, Hiss), (8040.0, 2093.0, 2080.0, 300.0, 0.14, Sine), (8380.0, 2637.0, 2620.0, 240.0, 0.1, Sine)]);
    l.extend((0..9).map(|i| (8600.0 + i as f64 * 80.0, 2400.0, 2500.0, 35.0, 0.04, Sine)));
    l
}
/// Where the sack stands, in the box's units.
fn sack_at(cx: &Cx) -> (f64, f64) {
    (if cx.team { 190.0 } else { 176.0 }, 470.0)
}
fn words(t: f64, cx: &Cx, g: &mut G) {
    let sack = sack_at(cx);
    for i in 0..4 {
        let a = GRAB[3 - i];
        let q = cl((t - a) / 0.45);
        if q >= 1.0 {
            continue;
        }
        let y = CHAT[i].y + 26.0;
        let shakes = if t > a - 0.18 && t < a { ((t - a) * 70.0).sin() * 2.0 } else { 0.0 };
        let k = ease(q);
        g.with(|g| {
            g.shift(shakes + (sack.0 - 150.0) * k, (sack.1 - y) * k - (34.0 + 18.0 * i as f64) * (PI * q).sin());
            g.about(150.0, y, q * if i % 2 > 0 { 3.5 } else { -3.5 } * q, mix(1.0, 0.05, q * q));
            g.msg(i);
        });
    }
    g.empty(keys(t, &[(8.35, 0.0), (8.9, 1.0)]));
}

// ------------------------------------------------------------------------------ the things ---

/// A knitted cap with a bobble.
fn cap(c: C) -> Rc<Pic> {
    pic(&format!("t13cap{c}"), 50, 30, (25.0, 22.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-17.0, -5.0), (-16.0, -13.0), (-9.0, -19.0), (0.0, -21.0), (9.0, -19.0), (16.0, -13.0), (17.0, -5.0)], &t);
        for i in (-15..16).step_by(3).map(f64::from) {
            let h = (1.0 - i * i / 300.0).max(0.0).sqrt();
            x.rect(i, -6.0 - 11.0 * h, 1.0, 9.0 * h, t[1]);
        }
        x.plate(0.0, 0.0, &[(-19.0, -8.0), (19.0, -8.0), (19.0, -3.0), (-19.0, -3.0)], &t);
        for i in (-17..18).step_by(3) {
            x.rect(i as f64, -7.0, 1.0, 3.0, t[1]);
        }
        x.disc(0.0, -21.0, 2.6, t[3]);
    })
}
/// A burglar's mask, tied at the sides.
fn mask(x: &mut Px, c: C) {
    x.oval(80.0, 79.0, 21.0, 11.0, light(c, 0.3));
    x.oval(80.0, 80.0, 20.0, 10.4, c);
    x.rect(78.0, 68.0, 4.0, 4.0, 0x0D0F18);
    for q in [-1.0, 1.0] {
        x.line_by(80.0 + q * 19.0, 79.0, 80.0 + q * 24.0, 76.0, c, 3.0);
        x.oval(80.0 + q * 11.0, 80.0, 7.5, 9.0, 0x07080E);
    }
}
fn jersey(c: C) -> Rc<Pic> {
    pic(&format!("t13jersey{c}"), 64, 50, (32.0, 2.0), |x| {
        x.plate(0.0, 0.0, &[(-9.0, 0.0), (9.0, 0.0), (17.0, 6.0), (19.0, 30.0), (15.0, 44.0), (-15.0, 44.0), (-19.0, 30.0), (-17.0, 6.0)], &tones(GLOVE));
        for j in (0..44).filter(|j| j % 8 < 4) {
            for i in -20..20 {
                let (a, b) = (i as f64, j as f64);
                if x.get(a, b).is_some() {
                    x.dot(a, b, if i > 8 { dark(c, 0.35) } else if i < -14 { light(c, 0.2) } else { c });
                }
            }
        }
    })
}
/// A coin on its edge, `a` turned round.
fn coin(x: &mut Px, a: f64, b: f64, rad: f64, turned: f64) {
    let c = turned.cos();
    let w = (rad * c.abs()).max(0.7);
    x.oval(a + if c > 0.0 { 1.0 } else { -1.0 }, b, 1.0, rad, 0x8A6420);
    for j in upto(-rad, rad + 0.5) {
        let q = w * (1.0 - j * j / rad / rad).max(0.0).sqrt();
        x.rect(a - q, b + j, (2.0 * q).max(1.0), 1.0, if j < -rad * 0.3 { 0xFFF1B8 } else if j > rad * 0.5 { 0xC8932E } else { GOLD });
    }
    if w > rad * 0.5 {
        x.rect(a - 0.5, b - rad * 0.5, 1.0, rad, 0xA87A20);
    }
}
/// The swag sack, `k` full, open or tied.
fn sack(x: &mut Px, a: f64, b: f64, k: f64, tied: bool) {
    let (w, h, t) = (15.0 + 13.0 * k, 13.0 + 15.0 * k, tones(0xA8855A));
    x.oval(a, b + 1.0, w * 0.9, 2.0, 0x0A0C16);
    for j in upto(0.0, h) {
        let v = j / h;
        let q = w * if tied { 0.35 + 0.65 * ((v * 1.25 + 0.12).min(1.0) * PI * 0.62).sin() } else { 0.72 + 0.28 * (v * PI * 0.7).sin() };
        for i in upto(-q, q) {
            let u = (i + q) / (2.0 * q) + v * 0.35 + (bay(r(i) as i32, j as i32) / 16.0 - 0.5) * 0.2;
            x.dot(a + i, b - h + j, if i.abs() > q - 1.2 || j > h - 2.0 { t[0] } else if u < 0.35 { t[3] } else if u < 0.85 { t[2] } else { t[1] });
        }
    }
    if tied {
        x.rect(a - 4.0, b - h - 3.0, 8.0, 4.0, t[2]);
        x.rect(a - 6.0, b - h - 6.0, 12.0, 4.0, t[3]);
        x.rect(a - 5.0, b - h, 10.0, 2.0, 0x5E3B21);
    } else {
        x.oval(a, b - h, w * 0.74, 3.0, t[1]);
        x.oval(a, b - h, w * 0.6, 2.0, 0x1A1210);
    }
    gem(x, a, b - h * 0.45, 3.0 + 2.0 * k, 0x7BE0C8, 0.0);
}
/// The round door: `open` 0 to 1, and how far its wheel has turned.
fn vault(x: &mut Px, open: f64, wheel: f64) {
    let (dx, dy) = DOOR;
    let (frame, steel) = (tones(0x6E7890), tones(0x8E99B4));
    x.disc(dx, dy, 31.0, 0x0A0C16);
    x.disc(dx, dy, 30.0, frame[1]);
    x.disc(dx - 1.0, dy - 1.0, 28.5, frame[2]);
    for i in 0..16 {
        let (s, c) = (i as f64 / 16.0 * TAU).sin_cos();
        x.disc(dx + c * 26.5, dy + s * 26.5, 1.4, frame[4]);
    }
    x.disc(dx, dy, 24.0, 0x0A0C16);
    if open > 0.0 {
        // shelves of gold
        x.disc(dx, dy, 23.0, 0x2A1E12);
        x.glow(dx, dy, 23, GOLD, 0.9 * open);
        for j in (0..4).map(f64::from) {
            x.rect(dx - 18.0 + j * 0.5, dy - 10.0 + j * 8.0, 36.0 - j, 1.0, 0x8A6420);
            for i in (0..7).map(f64::from).filter(|i| (i * 5.0 - 15.0).hypot(j * 8.0 - 12.0) < 19.0) {
                x.rect(dx - 17.0 + i * 5.0, dy - 14.0 + j * 8.0, 4.0, 4.0, 0xC8932E);
                x.rect(dx - 17.0 + i * 5.0, dy - 14.0 + j * 8.0, 4.0, 1.0, 0xFFF1B8);
            }
        }
    }
    let (c, cx) = (1.0 - open * 0.94, dx + open * 24.0);
    if c > 0.06 {
        for i in -23..=23 {
            let fi = i as f64;
            let h = (529.0 - fi * fi).sqrt();
            for j in upto(-h, h + 1e-9) {
                let (d, v) = (fi.hypot(j), (fi + j) / 23.0 * 0.5 + 0.5 + (bay(i, r(j) as i32) / 16.0 - 0.5) * 0.18);
                x.dot(cx + fi * c, dy + j, if d > 21.5 { steel[0] } else if d > 19.0 { steel[4] } else if d > 13.0 && d < 14.5 { steel[1] } else if v < 0.35 { steel[3] } else if v < 0.8 { steel[2] } else { steel[1] });
            }
        }
        for i in 0..8 {
            let (s, z) = (i as f64 / 8.0 * TAU + 0.2).sin_cos();
            x.disc(cx + z * 17.0 * c, dy + s * 17.0, 1.3, 0x3A4258);
        }
        for i in 0..3 {
            let (s, z) = (wheel + i as f64 * TAU / 3.0).sin_cos();
            for q in [1.0, -1.0] {
                x.line_by(cx, dy, cx + q * z * 11.0 * c, dy + q * s * 11.0, if i > 0 { 0xC8932E } else { 0xFFE08A }, 2.0);
            }
            x.disc(cx + z * 11.0 * c, dy + s * 11.0, 2.0, 0xFFE08A);
        }
        x.disc(cx, dy, 4.0, 0xC8932E);
        x.disc(cx - 0.5, dy - 0.5, 2.6, 0xFFE9A6);
    }
    if open > 0.4 {
        x.rect(cx - 1.0, dy - 22.0, 5.0, 44.0, steel[1]);
        x.rect(cx - 1.0, dy - 22.0, 1.0, 44.0, steel[4]);
        for q in [-14.0, 0.0, 14.0] {
            x.rect(cx - 4.0, dy + q - 2.0, 3.0, 4.0, 0xC8932E);
        }
    }
}

// ------------------------------------------------------------------------------- the story ---

/// How far it is from home (0 to 1), and where.
fn thief(t: f64, cx: &Cx) -> (f64, Spot) {
    let h = cx.home;
    let (x, y, k) = if t >= UP {
        (keys(t, &[(UP, 268.0), (UP + 0.42, 388.0), (UP + 0.95, h.x)]), keys(t, &[(UP, 446.0), (UP + 1.05, h.y)]), keys(t, &[(UP + 0.3, 1.0), (UP + 1.0, 0.0)]))
    } else {
        (
            keys(t, &[(0.35, h.x), (1.0, 392.0), (1.35, 396.0), (1.85, 352.0), (2.0, 352.0), (2.5, 398.0), (2.65, 398.0), (3.15, 346.0), (3.3, 346.0), (3.75, 286.0), (4.7, 286.0), (5.0, 268.0)]),
            keys(t, &[(0.35, h.y), (1.35, 176.0), (1.45, 176.0), (2.0, 238.0), (2.05, 238.0), (2.65, 302.0), (2.7, 302.0), (3.25, 388.0), (3.3, 388.0), (3.85, 446.0)]),
            keys(t, &[(0.35, 0.0), (1.2, 1.0)]),
        )
    };
    (k, Spot { x, y, s: mix(h.s, 0.76, k) })
}
/// The room: a tall window with the moon in it, columns, a polished floor. `red`: the alarm.
fn room(b: &mut Px, red: f64) {
    b.bands(160.0, 44.0, 172.0, &[0x0B0F20, 0x0E1428, 0x121930, 0x161F3A, 0x1A2544, 0x1E2B4E].map(|c| blend(c, 0x5A1626, 0.55 * red)));
    b.rect(104.0, 48.0, 50.0, 58.0, 0x070A16);
    b.rect(107.0, 51.0, 44.0, 52.0, 0x22345E);
    b.disc(140.0, 66.0, 8.0, 0xE8EEFF);
    b.disc(143.0, 64.0, 7.0, 0x22345E);
    for i in (0..9).map(f64::from) {
        b.dot(108.0 + rnd(i) * 40.0, 52.0 + rnd(i + 5.0) * 34.0, 0xA8B8E0);
    }
    for (x, w, h) in [(107.0, 9.0, 16.0), (118.0, 7.0, 24.0), (127.0, 10.0, 12.0), (139.0, 12.0, 20.0)] {
        b.rect(x, 103.0 - h, w, h, 0x121A34);
        for j in upto(0.0, h / 5.0).filter(|j| rnd(x + j) > 0.4) {
            b.rect(x + 2.0 + (j % 2.0) * 3.0, 105.0 - h + j * 5.0, 2.0, 2.0, 0xFFD98A);
        }
    }
    b.rect(128.0, 51.0, 2.0, 52.0, 0x070A16);
    b.rect(107.0, 76.0, 44.0, 2.0, 0x070A16);
    for x in [2.0, 92.0] {
        b.rect(x, 44.0, 9.0, 128.0, 0x182038);
        b.rect(x, 44.0, 2.0, 128.0, 0x2A365C);
        b.rect(x + 7.0, 44.0, 2.0, 128.0, 0x0C1122);
        b.rect(x - 2.0, 168.0, 13.0, 5.0, 0x24304E);
    }
    for j in 0..60 {
        for i in (0..34).filter(|i| (i + j) % 2 == 0) {
            b.dot(30.0 + i as f64 + j as f64 * 0.9, 112.0 + j as f64, 0x22305A);
        }
    }
    b.rect(0.0, 172.0, 160.0, 18.0, 0x141A2E);
    b.rect(0.0, 172.0, 160.0, 1.0, 0x3A4870);
    for j in 0..3 {
        for i in (0..12).filter(|i| (i + j) % 2 > 0) {
            b.rect(i as f64 * 14.0 - j as f64 * 3.0, 173.0 + j as f64 * 6.0, 14.0, 6.0, 0x1C2540);
        }
    }
}
/// The hatch in the bar above, and the rope down from it.
fn hatch(l: &mut Layers, t: f64, p: Spot) {
    let k = keys(t, &[(0.45, 0.0), (0.8, 1.0), (8.2, 1.0), (8.5, 0.0)]);
    if k <= 0.0 {
        return;
    }
    l.b.rect(140.0 - 12.0 * k, 44.0, 24.0 * k, 3.0, 0);
    let m = &mut l.m;
    m.rect(140.0 - 13.0 * k, 42.0, 26.0 * k, 2.0, 0x59607A);
    m.rect(140.0 - 13.0 * k, 42.0, 26.0 * k, 1.0, 0xA6B0D0);
    let (px, py) = (p.x / CP, p.y / CP);
    let foot = if t < 0.8 { 0.0 } else if t < 3.4 { py - 6.0 } else if t < UP { mix(py, 112.0, ease((t - 3.3) / 0.5)) } else { mix(112.0, 46.0, ease((t - 8.0) / 0.35)) };
    let x = if t < 3.3 { px } else if t < UP { 140.0 + 3.0 * ((t - 3.3) * 4.0).sin() * (3.3 - t).exp() } else if px > 120.0 { px } else { 140.0 };
    let tight = t < 3.3 || t > UP + 0.3;
    if foot > 46.0 {
        for j in upto(0.0, foot - 44.0) {
            let v = j / (foot - 44.0);
            m.rect(mix(140.0, if tight { x } else { mix(140.0, x, v) }, v), 44.0 + j, 2.0, 1.0, if j % 4.0 < 2.0 { 0xE9C27E } else { 0xA87A3E });
        }
    }
}
/// The laser beams across the room, this much of them.
fn beams(m: &mut Px, t: f64, k: f64) {
    for (n, (x0, y0, x1, y1)) in [(0.0, 66.0, 160.0, 66.0), (0.0, 98.0, 160.0, 97.0), (0.0, 119.0, 160.0, 118.0), (96.0, 44.0, 160.0, 96.0), (160.0, 84.0, 92.0, 140.0)].into_iter().enumerate() {
        let off = 2.5 * (t * 1.3 + (n + 1) as f64 * 2.0).sin() * if n < 3 { 0.4 } else { 1.0 };
        for i in 0..=160 {
            let u = i as f64 / 160.0;
            let (x, y) = (mix(x0, x1, u), mix(y0, y1, u) + off);
            if !(45.0..=188.0).contains(&y) || k < 1.0 && u > k * 1.02 {
                continue;
            }
            m.rect_a(x, y - 1.0, 1.0, 3.0, 0xFF3C46, 0.28);
            m.dot(x, y, if i % 22 == r(t * 40.0) as i32 % 22 { PURE } else { 0xFF5060 });
        }
        for (x, y) in [(x0, y0), (x1, y1)] {
            if y > 46.0 {
                let x = (x - 1.0f64).clamp(0.0, 157.0);
                m.rect(x, y + off - 2.0, 3.0, 5.0, 0x59607A);
                m.rect(x, y + off - 1.0, 2.0, 2.0, 0xFF8A90);
            }
        }
    }
}
/// The watchman's torch, from the left.
fn torch(b: &mut Px, t: f64) {
    let k = keys(t, &[(6.7, 0.0), (6.85, 1.0), (7.75, 1.0), (8.05, 0.0)]);
    if k <= 0.0 {
        return;
    }
    let (s, c) = keys(t, &[(6.7, -0.62), (7.12, 0.05), (7.5, 0.05), (7.8, -0.75)]).sin_cos();
    for far in (3..150).map(f64::from) {
        let w = 3.0 + far * 0.17;
        for e in upto(-w, w + 1e-9) {
            let (x, y) = (r(c * far - s * e - 6.0), r(160.0 + s * far + c * e));
            if (bay(x as i32, y as i32) + 0.5) / 16.0 < (0.62 - far / 330.0) * k * (1.0 - 0.5 * e.abs() / w) {
                b.dot(x, y, 0xFFF0B0);
            }
        }
    }
}
/// The coin that's left: it falls out of the hatch, bounces, and spins in the middle.
fn last_coin(f: &mut Px, t: f64) {
    let u = t - 7.62;
    if u < 0.0 || t >= 9.45 {
        return;
    }
    let y = if u < 0.42 {
        mix(70.0, 181.0, (u / 0.42).powi(2))
    } else if u < 0.76 {
        181.0 - 22.0 * (PI * ((u - 0.42) / 0.34).min(1.0)).sin().abs()
    } else if u < 1.0 {
        181.0 - 8.0 * (PI * (u - 0.76) / 0.24).sin()
    } else {
        181.0
    };
    let x = mix(136.0, 80.0, ease(u / 1.2));
    let k = if t < 9.2 { 1.0 } else { 1.0 - ease((t - 9.2) / 0.22) };
    if k > 0.05 {
        coin(f, x, y, r(7.0 * k).max(1.0), t * 11.0);
    }
    if t > 9.2 {
        f.spark(x, y, r(5.0 * (PI * cl((t - 9.2) / 0.25)).sin()), PURE);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if !(0.3..=9.6).contains(&t) {
        return;
    }
    let on = keys(t, &[(0.3, 0.0), (1.15, 1.0), (7.75, 1.0), (8.55, 0.0)]);
    let alarm = keys(t, &[(ALARM, 0.0), (ALARM + 0.15, 1.0), (7.9, 1.0), (8.3, 0.0)]);
    let red = alarm * (0.5 - 0.5 * ((t - ALARM) * TAU * 1.35).cos());
    let b = &mut l.b;
    if on > 0.0 {
        room(b, red);
        let wheel = keys(t, &[(3.85, 0.0), (4.05, 2.2), (4.12, 2.2), (4.3, 0.6), (4.36, 0.6), (4.55, 5.0)]);
        let open = ease((t - 4.55) / 0.35);
        vault(b, open, wheel);
        if open > 0.0 {
            b.glow(DOOR.0 - 30.0, 176.0, r(26.0 * open) as i32, 0xC8932E, 0.5 * open);
        }
        for x in [14.0, 146.0] {
            b.rect(x - 4.0, 45.0, 9.0, 3.0, 0x59607A);
            b.disc(x, 50.0, 4.0, blend(0x4A1620, 0xFF5A4A, if alarm > 0.0 { red.max(0.3) } else { 0.0 }));
            if alarm > 0.0 {
                b.disc(x - 1.0, 49.0, 1.6, blend(0x8A2A30, 0xFFE0D0, red));
            }
        }
        wipe(b, on);
    }
    hatch(l, t, thief(t, cx).1);
    let lasers = keys(t, &[(1.05, 0.0), (1.35, 1.0), (4.5, 1.0), (4.7, 0.0)]);
    if lasers > 0.0 {
        beams(&mut l.m, t, lasers);
    }
    // the sack: carried up on its own, or thrown into the van
    let (x, team) = (sack_at(cx).0 / CP, cx.team);
    if t > 3.7 && t < if team { 9.0 } else { UP } {
        let away = if team { ease((t - ALARM - 0.15) / 0.4) } else { 0.0 };
        if away < 1.0 {
            let full: f64 = GRAB.iter().map(|a| ease((t - a - 0.4) / 0.15) / 4.0).sum();
            let bulge: f64 = GRAB.iter().filter(|a| t > **a + 0.42).map(|a| (-8.0 * (t - a - 0.42)).exp()).sum();
            let y = 186.0 + keys(t, &[(3.7, 34.0), (4.2, 0.0)]) - if team { 18.0 * (PI * away).sin() + 3.0 * away } else { 0.0 };
            sack(&mut l.m, x - 26.0 * away, y, full * if team { 0.4 } else { 1.0 } * (1.0 - 0.35 * away) + 0.12 * bulge, t > TIE);
        }
    }
    for (i, a) in GRAB.iter().enumerate() {
        l.m.burst(t, a + 0.42, (x, 160.0), 12, 40.0, &[PURE, LILAC, GOLD], 0.45, 40.0, i as f64 * 9.0);
    }
    torch(&mut l.b, t);
    last_coin(&mut l.f, t);
    chat_only(&mut l.b);
    l.f.clear(0.0, 0.0, 160.0, 44.0);
    l.m.clear(0.0, 0.0, 160.0, 42.0);
    l.m.clear(0.0, 189.0, 160.0, 30.0);
    if t < 7.6 {
        l.f.clear(0.0, 189.0, 160.0, 30.0);
    }
}

// --------------------------------------------------------------------------------- the crew ---

/// The thief's arms: up the rope hand over hand, or both paws somewhere.
enum Arms {
    Rope,
    At((f64, f64), (f64, f64)),
}
fn arms(t: f64) -> Arms {
    if !(3.4..=UP).contains(&t) {
        return Arms::Rope;
    }
    if t < 4.7 {
        let j = if t > 3.85 && t < 4.55 { 2.0 * (t * 22.0).sin() } else { 0.0 };
        return Arms::At((103.0, 103.0 - j), (108.0, 96.0 + j));
    }
    if t < TIE {
        let j: f64 = GRAB.iter().map(|a| hill(t, a - 0.05, a + 0.45)).sum();
        return Arms::At((50.0, 104.0 - 26.0 * j), (110.0, 104.0 - 20.0 * j));
    }
    if t > FREEZE - 0.1 { Arms::At((50.0, 92.0), (110.0, 92.0)) } else { Arms::At((54.0, 106.0), (106.0, 106.0)) }
}
fn draw_arms(x: &mut Px, how: Arms) {
    let l: [&[(f64, f64)]; 2] = [&[(97.0, 104.0), (106.0, 86.0), (101.0, 66.0), (86.0, 52.0)], &[(63.0, 104.0), (54.0, 86.0), (59.0, 68.0), (75.0, 57.0)]];
    match how {
        Arms::Rope => {
            for (l, p) in l.iter().zip([(84.0, 51.0), (78.0, 57.0)]) {
                for w in l.windows(2) {
                    x.line_by(w[0].0, w[0].1, w[1].0, w[1].1, SUIT, 5.0);
                }
                paw(x, p.0, p.1, GLOVE);
            }
        }
        Arms::At(a, b) => {
            for (from, to) in [(95.0, b), (65.0, a)] {
                x.line_by(from, 104.0, to.0, to.1, SUIT, 5.0);
                paw(x, to.0, to.1, GLOVE);
            }
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let ((k, p), mut e) = (thief(t, cx), EYES);
    e.size *= mix(1.0, 0.64, k);
    e.open = mix(1.0, 0.62, keys(t, &[(1.3, 0.0), (1.6, 1.0), (4.5, 1.0), (4.65, 0.0)]));
    e.x += keys(t, &[(1.3, 0.0), (1.5, -7.0), (2.0, -7.0), (2.4, 6.0), (2.65, 6.0), (3.1, -6.0), (3.3, -6.0), (3.7, 8.0), (4.75, 8.0), (4.9, -8.0), (6.3, -8.0), (6.45, 0.0), (6.65, -9.0), (6.9, -9.0), (7.05, 0.0)]);
    e.y += 4.0 * keys(t, &[(1.3, 0.0), (1.5, 1.0), (3.2, 1.0), (3.5, 0.0)]);
    if t > 4.55 && t < 4.8 {
        e.open = 1.1;
    }
    e.y -= 5.0 * GRAB.iter().map(|a| hill(t, *a, a + 0.42)).sum::<f64>();
    if t > FREEZE - 0.05 && t < UP {
        e.open = 1.14;
    }
    e.blink(t, 3.0);
    e.joyful(t, 5.95, 6.5, 0.0);
    e.joyful(t, 8.75, 9.3, 4.0);
    e.roll += 0.6 * keys(t, &[(1.35, 0.0), (1.7, 0.16), (2.1, 0.16), (2.4, -0.16), (2.7, -0.16), (3.0, 0.14), (3.4, 0.14), (3.7, 0.0)]);
    let mut a = Actor::at(p, e, Whose::Lead);
    if t <= 0.4 || t >= 8.7 || p.y <= TOP - 50.0 {
        return a;
    }
    // (only what's below the names is dressed: it comes through the hatch)
    let cut = move |x: &mut Px| {
        x.clear(0.0, 0.0, 160.0, r(80.0 + (TOP - p.y) / (SQ * p.s)).max(0.0));
        cut_at(x, p, FOOT);
    };
    let carries = !cx.team && t > UP;
    a.under = Some(Box::new(move |x| {
        if carries {
            sack(x, 103.0, 126.0, 1.0, true);
        }
        x.stamp(&jersey(SUIT), 80.0, 93.0);
        for q in [-1.0, 1.0] {
            x.rect(76.0 + q * 8.0, 134.0, 8.0, 14.0, 0x20263C);
        }
        mask(x, SUIT);
        cut(x);
    }));
    a.over = Some(Box::new(move |x| {
        x.stamp(&cap(0x3A425E), 80.0, 75.0);
        draw_arms(x, arms(t));
        cut(x);
    }));
    a
}
/// The van that waits outside.
fn van(t: f64, cx: &Cx, g: &mut G) {
    if !cx.team || !(0.9..=8.6).contains(&t) {
        return;
    }
    let x = keys(t, &[(1.0, -170.0), (1.75, 0.0), (7.15, 0.0), (7.95, -230.0)]);
    let shakes = if t > 7.15 { (t * 30.0).sin() } else { 0.0 };
    let p = pic("t13van", 76, 52, (0.0, 0.0), |x| {
        x.plate_by(0.0, 8.0, &[(20.0, 0.0), (70.0, 0.0), (74.0, 4.0), (74.0, 34.0), (2.0, 34.0), (2.0, 20.0), (10.0, 16.0)], &tones(0x8A5A34), 0.5, 0.35);
        x.rect(2.0, 34.0, 72.0, 2.0, 0xE8C890);
        x.plate(0.0, 8.0, &[(12.0, 16.0), (21.0, 3.0), (38.0, 3.0), (38.0, 16.0)], &[0x0A0C16, 0x141B2C, 0x1C2640, 0x1C2640, 0x3A4C78]);
        x.rect(39.0, 10.0, 1.0, 30.0, 0x4A2E18);
        x.rect(44.0, 14.0, 26.0, 10.0, 0xF1DDB0);
        x.words("PIES", 57.0, 16.5, 1.0, 0x8A3A2A, None, flat);
        x.rect(1.0, 28.0, 4.0, 4.0, 0xFFE9A6);
        for q in [17.0, 59.0] {
            x.disc(q, 42.0, 7.0, 0x0A0C16);
            x.disc(q, 42.0, 4.5, 0x5C6076);
            x.disc(q, 42.0, 2.0, 0xC6CDE0);
        }
        x.rect(41.0, 27.0, 6.0, 1.0, 0xE8ECF6);
    });
    g.with(|g| {
        g.only_chat();
        g.pic(&p, 14.0 + x, 440.0 + shakes, 1.75);
        if t > 6.6 && t < 8.0 {
            g.alpha(0.25);
            g.poly(&[(16.0 + x, 490.0), (x - 90.0, 470.0), (x - 90.0, 528.0), (16.0 + x, 498.0)], 0xFFE9A6);
        }
    });
}
/// How hard those on the shelf pull the rope.
fn pulls(t: f64) -> f64 {
    keys(t, &[(1.0, 0.0), (1.5, 1.0), (3.3, 1.0), (3.6, 0.15), (UP - 0.1, 0.15), (UP + 0.1, 1.0), (8.2, 1.0), (8.4, 0.0)])
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, a) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, CLOTHES[i]);
        let k = if i == 0 { keys(t, &[(0.9, 0.0), (2.0, 1.0), (7.0, 1.0), (8.0, 0.0)]) } else { 0.0 };
        let hat = hat_drop(t, 0.55, if i == 0 { 8.05 } else { 8.1 }, 0.08 * n);
        let on = keys(t, &[(0.55, 0.0), (1.0, 1.0), (8.05, 1.0), (8.55, 0.0)]);
        let size = fits(cx, 42.0, 0.46);
        dress(a, on, if i == 0 { mix(size, 0.32, k) } else { size }, 0.6);
        let (mut looks, mut panic, seat) = (0.0, 0.0, cx.seats[i]);
        match i {
            // at the wheel
            0 => {
                if t > 6.9 && k < 1.0 {
                    (a.x, a.y) = (mix(seat.x, 63.0, k), mix(seat.y, 461.0, k));
                } else {
                    lane(a, seat, k, 63.0, 461.0, 560.0);
                }
                if k > 0.95 {
                    a.e.y += 1.5 * (t * 30.0).sin();
                }
                if t > 2.0 && t < 6.4 {
                    a.e.x -= 5.0 * (t * 1.7).sin();
                }
            }
            // the lookout
            1 => {
                looks = (t * 1.5).sin() * 11.0 * keys(t, &[(1.3, 0.0), (1.6, 1.0), (6.3, 1.0), (6.5, 0.0)]);
                panic = keys(t, &[(ALARM, 0.0), (ALARM + 0.15, 1.0), (7.6, 1.0), (7.8, 0.0)]);
                a.e.x += looks;
                a.y -= 9.0 * panic * ((t - ALARM) * 7.5).sin().abs();
                a.e.open = mix(a.e.open, 1.12, panic);
            }
            // those on the rope
            _ => {
                let (load, tug) = (pulls(t), (t * if t > UP { 13.0 } else { 7.0 } + n * 0.5).sin());
                a.x += load * (3.0 + 3.0 * tug);
                a.e.roll = 0.1 * load * tug;
                a.e.open *= 1.0 - 0.35 * load;
            }
        }
        a.under = Some(Box::new(move |x| {
            let v = cl(on * 1.2);
            if v > 0.0 {
                x.with(|x| {
                    x.shift(80.0, 80.0);
                    x.scale(1.0, v);
                    x.shift(-80.0, -80.0);
                    mask(x, blend(c, 0x10131F, 0.45));
                });
            }
        }));
        a.over = Some(Box::new(move |x| {
            let knit = blend(c, 0x1A2038, 0.25);
            if hat > -108.0 {
                x.stamp(&cap(knit), 80.0, 75.0 + hat);
            }
            if i == 1 && on > 0.5 {
                let u = keys(t, &[(1.3, 0.0), (1.6, 1.0), (6.3, 1.0), (6.5, 0.0)]);
                if u > 0.0 && panic < 0.1 {
                    binoculars(x, 80.0 + looks / SQ, 104.0 - 6.0 * u);
                }
                if panic > 0.1 {
                    for q in [-1.0, 1.0] {
                        let w = 80.0 + q * (25.0 + 3.0 * (t * 17.0 + q).sin());
                        x.line_by(80.0 + q * 17.0, 100.0, w, 82.0, knit, 4.0);
                        paw(x, w, 80.0, SKIN);
                    }
                }
            }
            if i > 1 && on > 0.6 {
                for q in [-1.0, 1.0] {
                    paw(x, 86.0 + q * 7.0, 113.0 + q, SKIN);
                }
            }
        }));
    }
}
fn binoculars(x: &mut Px, a: f64, b: f64) {
    for q in [-1.0, 1.0] {
        x.rect(a + q * 6.0 - 4.0, b - 1.0, 9.0, 9.0, 0x23283A);
        x.rect(a + q * 6.0 - 4.0, b - 1.0, 9.0, 1.0, 0x6E7890);
        x.oval(a + q * 6.0, b + 8.0, 4.6, 2.4, 0xC8932E);
        x.oval(a + q * 6.0, b + 8.0, 3.4, 1.6, 0x8FD9FF);
    }
    x.rect(a - 3.0, b + 1.0, 6.0, 3.0, 0x4A5268);
    paw(x, a - 12.0, b + 3.0, SKIN);
    paw(x, a + 11.0, b + 3.0, SKIN);
}
/// The rope from those who hold it, over a wheel, to the hatch.
fn rope_over(t: f64, cx: &Cx, g: &mut G) {
    if cx.others() < 3 || !(1.0..=8.4).contains(&t) {
        return;
    }
    let (load, x0, x1, y0) = (pulls(t), cx.seats[2].x + 4.0, 392.0, 48.0);
    let n = r((x1 - x0) / CP);
    let col = |j: f64| if j % 4.0 < 2.0 { 0xE9C27E } else { 0xA87A3E };
    if n > 4.0 {
        for j in upto(-6.0, n + 1.0) {
            g.rect(mix(x0, x1, j / n), y0 + 10.0 * (PI * cl(j / n)).sin() * (1.0 - 0.8 * load), 3.0, 4.0, col(j + 60.0));
        }
    }
    g.oval(x1, y0 + 3.0, 8.0, 8.0, 0x59607A);
    g.oval(x1 - 1.0, y0 + 2.0, 3.6, 3.6, 0xA6B0D0);
    for j in upto(0.0, (120.0 - y0) / CP) {
        g.rect(x1 - 1.0, y0 + 8.0 + j * CP, 4.0, 3.0, col(j));
    }
}
