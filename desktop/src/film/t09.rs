//! High Tide: clearing the chat. A stormy sea fills the box and the messages float off on rafts. The leader comes by as a
//! pirate, drops the anchor down the plughole in the text box, and out comes the plug: all of it goes down the drain, the hat
//! last. The others: a look-out in the stern, one in a swimming ring, one in the bath, and umbrellas on the shelf.

use super::t07::{CLOTHES, FULL, OWN, by_depth, faint, middle, glance, place, sit, tall, wearing};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE};
use crate::grp::update::theme::gear;
use std::rc::Rc;

/// When the plug comes out, and when all the water is gone.
const POP: f64 = 5.35;
const OUT: f64 = 7.0;
/// The five rows of waves, the furthest first: how high each is, its colour, and its bright edge.
const LEVEL: [f64; 5] = [62.0, 94.0, 115.0, 147.0, 167.0];
const SEA: [C; 5] = [0x24467E, 0x1F4C8E, 0x1D5AA4, 0x2169B8, 0x2A79C8];
const LIP: [C; 5] = [0x5F86BE, 0x6B9CD4, 0x86B6E8, 0xA6D0F6, 0xD6EEFF];
const WOOD: [C; 5] = [0x4A2C1A, 0x6E4527, 0x8A5A34, 0xB07A48, 0xD8A668];
const CHAIN: C = 0xC9CEDB;
/// Lightning far off: when, and where.
const FLASH: [(f64, f64); 2] = [(1.95, 24.0), (3.65, 140.0)];

pub const SCENE: Scene = Scene {
    id: "T9",
    name: "High Tide",
    when: When::Clear,
    len: |_| 8.7,
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    over_team: Some(drips),
    mid: Some(|t, _, g| on_ship(&sails(), t, g)),
    top: Some(|t, _, g| {
        on_ship(&hull(), t, g);
        water(4, t, g);
    }),
    shake: |t| jolt(t, POP, 4.0, 5.0) + if t > 4.6 && t < POP { 1.4 * ease((t - 4.6) / 0.6) } else { 0.0 },
    shelf: Some(shelf),
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(150.0, 700.0, 900.0, 50.0, 0.12, Square), (2000.0, 130.0, 45.0, 1100.0, 0.26, Sine), (2100.0, 220.0, 90.0, 900.0, 0.16, Hiss), (3700.0, 120.0, 45.0, 900.0, 0.2, Sine), (2700.0, 180.0, 150.0, 170.0, 0.08, Square), (2880.0, 150.0, 185.0, 150.0, 0.07, Square), (4700.0, 160.0, 320.0, 600.0, 0.12, Square), (POP * 1000.0, 180.0, 1300.0, 110.0, 0.3, Sine), (5500.0, 900.0, 200.0, 1500.0, 0.12, Hiss), (7350.0, 300.0, 90.0, 120.0, 0.2, Sine), (7480.0, 240.0, 500.0, 140.0, 0.14, Sine)];
    for i in 0..8 {
        let n = i as f64;
        if i < 5 {
            l.extend([(450.0 + n * 950.0, 240.0, 620.0, 700.0, 0.13, Hiss), (930.0 + n * 950.0, 620.0, 200.0, 700.0, 0.1, Hiss)]);
        }
        if i < 6 {
            l.extend([(3750.0 + n * 130.0, 300.0 + n * 70.0, 700.0 + n * 90.0, 70.0, 0.1, Sine), (4350.0 + n * 70.0, 900.0, 700.0, 30.0, 0.09, Square)]);
        }
        l.push((5500.0 + n * 180.0, 420.0 - n * 30.0, 180.0 - n * 8.0, 150.0, 0.15, Sine));
    }
    l
}

// ----------------------------------------------------------------------------- the water ---

/// How strongly it runs down the drain.
fn drain(t: f64) -> f64 {
    keys(t, &[(POP, 0.0), (POP + 0.7, 1.0), (OUT - 0.2, 1.0), (OUT + 0.1, 0.0)])
}
/// How high row `i` of the waves is here.
fn wave(i: usize, x: f64, t: f64) -> f64 {
    let n = i as f64;
    let d = keys(t, &[(POP + 0.1, 0.0), (OUT + 0.15, 1.0)]);
    let level = mix(mix(194.0 + n * 3.0, LEVEL[i], ease((t - 0.45 - n * 0.07) / 1.45)), 200.0 + n * 2.0, d * d * 0.6 + d * 0.4);
    let a = (1.6 + n * 0.5) * keys(t, &[(0.5, 0.3), (2.0, 1.0), (POP, 1.0), (OUT, 0.4)]);
    let way = if i % 2 > 0 { 1.0 } else { -1.0 };
    level + a * (x / (13.0 + n * 2.4) + t * (2.0 + 0.12 * n) * way + n * 2.0).sin() + a * 0.5 * (x / 6.5 - t * 2.6 + n).sin() + drain(t) * (26.0 + 4.0 * n) * (-((x - 80.0) / (17.0 + n * 3.0)).powi(2)).exp()
}
fn wave_row(x: &mut Px, i: usize, t: f64) {
    for a in 0..160 {
        let (px, y) = (a as f64, wave(i, a as f64, t));
        x.rect(px, y, 1.0, 215.0, SEA[i]);
        x.rect(px, y, 1.0, if i > 2 { 2.0 } else { 1.0 }, LIP[i]);
        if (a + i * 7) % 11 < 5 {
            x.dot(px, y + 4.0 + (a % 3) as f64, blend(SEA[i], LIP[i], 0.45));
        }
        if (a * 3 + i * 5) % 17 < 4 {
            x.dot(px, y + 10.0 + (a % 5) as f64, blend(SEA[i], LIP[i], 0.3));
        }
        if i == 4 {
            for q in 0..3 {
                x.rect(px, y + 13.0 + q as f64 * 8.0, 1.0, 215.0, blend(SEA[4], 0x0E2F66, 0.25 * (q + 1) as f64));
            }
        }
    }
    if drain(t) > 0.0 {
        for q in 0..3 {
            let u = (t * 1.3 + q as f64 / 3.0) % 1.0;
            let w = (1.0 - u) * (26.0 + i as f64 * 5.0);
            for side in [-1.0, 1.0] {
                x.line(80.0 + side * w, wave(i, 80.0 + side * w, t) + 3.0 + u * 4.0, 80.0 + side * w * 0.2, wave(i, 80.0, t) - 2.0, light(LIP[i], 0.3));
            }
        }
    }
}
/// A row of waves over what's there already, in the chat only.
fn water(i: usize, t: f64, g: &mut G) {
    if t > 0.45 && t < OUT + 0.3 {
        let mut l = Px::new(SW, SH);
        wave_row(&mut l, i, t);
        l.clear(0.0, 0.0, 160.0, 44.0);
        l.clear(0.0, 189.0, 160.0, 26.0);
        g.full(&l);
    }
}

// ------------------------------------------------------------------------------ the ship ---

/// The mast and the sail, bow to the left. Nought is the middle of the ship, at the water line.
fn sails() -> Rc<Pic> {
    pic("t9 sails", 130, 120, (65.0, 96.0), |x| {
        x.rect(20.0, -88.0, 3.0, 82.0, WOOD[1]);
        x.rect(20.0, -88.0, 1.0, 82.0, WOOD[4]);
        for j in 0..46 {
            let (y, b, red) = (j as f64 - 82.0, 7.0 * (PI * (j as f64 + 0.5) / 46.0).sin(), j % 12 < 4);
            x.rect(-3.0 - b, y, 50.0, 1.0, if red { 0xE8503C } else { 0xF6EFDC });
            x.rect(-3.0 - b, y, 2.0, 1.0, if red { 0xFF9A84 } else { PURE });
            x.rect(42.0 - b, y, 5.0, 1.0, if red { 0xA83224 } else { 0xCFC4A8 });
        }
        x.rect(-9.0, -85.0, 62.0, 3.0, WOOD[2]);
        x.rect(-6.0, -36.0, 58.0, 2.0, WOOD[2]);
        // (the flag)
        x.rect(8.0, -96.0, 13.0, 10.0, 0x1A1C2C);
        x.rect(12.0, -94.0, 5.0, 4.0, 0xF6F4FF);
        x.rect(13.0, -90.0, 3.0, 2.0, 0xF6F4FF);
        x.dot(13.0, -93.0, 0x1A1C2C);
        x.dot(15.0, -93.0, 0x1A1C2C);
        x.line(21.0, -84.0, -50.0, -14.0, 0xB9A06A);
        x.line(21.0, -84.0, 52.0, -20.0, 0xB9A06A);
        x.line_by(-40.0, -14.0, -60.0, -27.0, WOOD[2], 3.0);
    })
}
fn hull() -> Rc<Pic> {
    pic("t9 hull", 130, 60, (65.0, 34.0), |x| {
        x.plate_by(0.0, 0.0, &[(-50.0, -18.0), (-36.0, -12.0), (34.0, -12.0), (40.0, -22.0), (54.0, -24.0), (50.0, 4.0), (40.0, 14.0), (-26.0, 14.0), (-42.0, 2.0)], &WOOD, 0.1, 0.0);
        for j in 0..4 {
            let j = j as f64;
            x.rect(-40.0 + j * 4.0, -6.0 + j * 5.0, 84.0 - j * 8.0, 1.0, WOOD[0]);
        }
        x.plate(0.0, 0.0, &[(-52.0, -21.0), (-36.0, -15.0), (34.0, -15.0), (34.0, -11.0), (-37.0, -11.0), (-51.0, -17.0)], &tones(GOLD));
        x.plate(0.0, 0.0, &[(33.0, -26.0), (56.0, -28.0), (55.0, -23.0), (33.0, -21.0)], &tones(GOLD));
        for i in 0..4 {
            let a = -26.0 + i as f64 * 15.0;
            x.rect(a, -4.0, 8.0, 7.0, WOOD[0]);
            x.rect(a + 1.0, -3.0, 6.0, 5.0, 0x120C10);
        }
        x.rect(42.0, -18.0, 7.0, 7.0, WOOD[0]);
        x.rect(43.0, -17.0, 5.0, 5.0, 0xFFE08A);
    })
}
/// Where the ship is, how it leans and how big it still is.
#[derive(Clone, Copy)]
struct Ship {
    x: f64,
    y: f64,
    lean: f64,
    size: f64,
}
fn ship(t: f64) -> Ship {
    let x = keys(t, &[(1.2, 214.0), (2.35, 120.0), (2.6, 120.0), (4.3, 86.0)]);
    let y = wave(4, x, t.min(POP)).min(198.0) - 9.0;
    let mut s = Ship { x, y, lean: 0.05 * (t * 2.6).sin(), size: 1.0 };
    if t > 4.55 && t < POP {
        s.lean += 0.12 * ease((t - 4.55) / 0.6);
    }
    let k = keys(t, &[(POP + 0.25, 0.0), (OUT - 0.1, 1.0)]);
    if k > 0.0 {
        // round and round, and down
        let (sn, c) = (k * TAU * 1.25).sin_cos();
        s.x = 80.0 + (x - 80.0 + 26.0 * (PI * k).sin()) * c * (1.0 - k) + 34.0 * sn * (1.0 - k);
        s.y = mix(y, 192.0, k);
        s.lean = mix(0.12, 2.4, k * k);
        s.size = mix(1.0, 0.12, k);
    }
    s
}
fn on_ship(p: &Pic, t: f64, g: &mut G) {
    if t <= 1.2 || t >= OUT - 0.05 {
        return;
    }
    let s = ship(t);
    g.with(|g| {
        g.only(-9.0, 0.0, CW + 18.0, FOOT);
        g.shift(s.x * CP, s.y * CP);
        g.turn(s.lean);
        g.scale(s.size, s.size);
        g.pic(p, 0.0, 0.0, CP);
    });
}

// -------------------------------------------------------------------------- the messages ---

/// Where a raft has got to: how far across and down, how it's turned, how big, and how much of it there is under its message.
struct Raft {
    x: f64,
    y: f64,
    turn: f64,
    size: f64,
    there: f64,
}
fn raft(i: usize, t: f64) -> Raft {
    let foot = (CHAT[i].y + CHAT[i].h) / CP;
    let there = ease((t - [1.75, 1.45, 1.2, 0.95][i]) / 0.6);
    let lift = if there > 0.0 { wave(i, 60.0, t.min(POP)) } else { 0.0 };
    let mut q = Raft { x: 0.0, y: there * (lift - foot + 2.0) * CP, turn: there * 0.045 * (t * (1.7 + 0.2 * i as f64) + i as f64 * 1.8).sin(), size: 1.0, there };
    match i {
        0 => {
            let k = ease((t - 2.5) / 2.3);
            q.x = -470.0 * k;
            q.turn -= 0.07 * k;
        }
        1 => {
            let k = ease((t - 3.3) / 1.5);
            q.x += 20.0 * k;
            q.y += 190.0 * k * k;
            q.turn += 0.34 * k;
        }
        2 => {
            let k = ease((t - 2.9) / 2.2);
            q.x = 480.0 * k;
            q.turn += 0.06 * k;
        }
        _ => {
            q.x -= 14.0 * there * keys(t, &[(3.0, 0.0), (4.0, 1.0)]);
            let k = ease((t - POP - 0.05) / 1.25);
            if k > 0.0 {
                q.size = mix(1.0, 0.08, k);
                q.x += 34.0 * k + 80.0 * (k * TAU * 0.9).sin() * (1.0 - k);
                q.y += (FOOT - CHAT[3].y - 40.0) * k;
                q.turn += k * 5.5;
            }
        }
    }
    q
}
fn words(t: f64, _: &Cx, g: &mut G) {
    for i in 0..4 {
        water(i, t, g);
        let q = raft(i, t);
        if !g.has(i) || t > OUT - 0.4 || q.x.abs() > 460.0 || i == 1 && t > 5.1 {
            continue;
        }
        let (y, h) = (CHAT[i].y, CHAT[i].h);
        g.with(|g| {
            g.shift(q.x, q.y);
            g.about(176.0, y + h / 2.0, q.turn, q.size);
            planks(g, i, q.there);
            g.msg(i);
        });
        if i == 1 && t > 3.7 && t < 5.2 {
            let mut l = Px::new(SW, SH);
            for a in 0..18 {
                let n = a as f64;
                let u = (t - 3.7 - n * 0.06) / 0.6;
                if u > 0.0 && u < 1.0 {
                    l.ring(30.0 + rnd(n) * 80.0, 102.0 - u * 18.0 + rnd(n + 4.0) * 6.0, 1.0 + 2.4 * u, 0xD6EEFF);
                }
            }
            g.full(&l);
        }
    }
    g.empty(ease((t - OUT - 0.7) / 0.5));
}
/// Two planks tied together, and something dark on them to read the words on: as wide as the message needs.
fn planks(g: &mut G, i: usize, there: f64) {
    let wide = (g.reach(i) - 6.0).clamp(318.0, 416.0);
    let foot = CHAT[i].y + CHAT[i].h;
    g.with(|g| {
        g.alpha(there * 1.5);
        for j in [0.0, 1.0] {
            g.rect(16.0 + j * 6.0, foot - 5.0 + j * 6.0, wide - j * 12.0, 6.2, if j > 0.0 { WOOD[1] } else { WOOD[3] });
        }
        g.rect(16.0, foot - 5.0, wide, 2.0, WOOD[4]);
        for x in [44.0, 148.0, wide - 56.0] {
            g.rect(x, foot - 7.0, 14.0, 15.0, 0xE8DDBE);
            g.rect(x, foot - 1.0, 14.0, 2.0, 0xB9A98A);
        }
        g.alpha(0.82);
        g.round(8.0, CHAT[i].y - 6.0, wide + 20.0, CHAT[i].h + 3.0, 6.0, Some(0x121626), None);
    });
}

// ------------------------------------------------------------------------------ the rest ---

fn on(t: f64) -> f64 {
    keys(t, &[(0.45, 0.0), (1.3, 1.0), (OUT - 0.5, 1.0), (OUT + 0.4, 0.0)])
}
fn shelf(t: f64, _: &Cx, x: &mut Px) {
    let on = on(t);
    if on <= 0.0 {
        return;
    }
    x.rect(0.0, 0.0, 160.0, 36.0, 0x080B18);
    for (a, at) in FLASH {
        let u = (t - a) / 0.6;
        if u > 0.0 && u < 1.0 {
            x.glow(at, 36.0, r(30.0 * (1.0 - u)) as i32, 0x33406A, 0.5 * (1.0 - u));
        }
    }
    for i in 0..16 {
        let u = (t * 1.6 + rnd(i as f64)) % 1.0;
        let px = 170.0 * rnd(i as f64 + 300.0) - u * 22.0;
        x.line(px, u * 40.0 - 4.0, px - 1.0, u * 40.0, 0x2E3E60);
    }
    x.thin(on);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if on(t) > 0.0 {
        storm(&mut l.b, t);
        l.b.clear(0.0, 189.0, 160.0, 26.0);
        l.b.thin(on(t));
    }
    if t > 4.2 && t < 8.1 {
        l.f.with(|f| {
            f.alpha(ease((t - 4.2) / 0.3).min(1.0 - ease((t - 7.75) / 0.3)));
            plughole(f, t);
        });
    }
    if t > 4.3 && t < POP + 0.02 {
        anchor(&mut l.f, t);
    }
    if t > POP && t < POP + 0.8 {
        // the plug flies off
        let u = (t - POP) / 0.8;
        let (x, y, turn) = (80.0 + 74.0 * u, 186.0 - 84.0 * (PI * (u * 0.86).min(1.0)).sin(), (u * 9.0).cos().abs());
        l.f.oval(x, y, 7.0, 5.0 * turn + 1.5, 0x8E1E26);
        l.f.oval(x, y - 1.0, 6.4, 4.0 * turn + 1.0, 0xD8313A);
    }
    l.f.burst(t, POP, (80.0, 184.0), 34, 80.0, &[0xD6EEFF, 0x86B6E8, PURE], 0.8, 90.0, 5.0);
    if t > 6.75 && t < 7.5 {
        // last of all, the hat
        let u = (t - 6.75) / 0.75;
        let x = mix(cx.home.x / CP, 80.0, 1.0 - (1.0 - u).powf(2.6));
        pirate_hat(&mut l.f, x + 4.0 * (u * 9.0).sin(), mix(16.0, 190.0, u * u) - 8.0 * (PI * (u * 2.0).min(1.0)).sin(), mix(1.0, 0.55, u));
    }
    l.f.burst(t, 7.5, (80.0, 190.0), 16, 46.0, &[0xD6EEFF, 0x86B6E8], 0.5, 70.0, 8.0);
}
/// The night, clouds, lightning and rain.
fn storm(b: &mut Px, t: f64) {
    let far = mix(100.0, 190.0, keys(t, &[(POP + 0.2, 0.0), (OUT - 0.1, 1.0)]));
    b.bands(160.0, 0.0, far, &[0x080B18, 0x0B1022, 0x0F162D, 0x141E3A, 0x1A2849, 0x223459, 0x2C4269, 0x3A5478]);
    b.rect(0.0, r(far), 160.0, 189.0 - r(far), 0x14264A);
    for i in 0..8 {
        let (n, near) = (i as f64, i % 2 > 0);
        let (x, y) = ((n * 43.0 + t * 8.0) % 230.0 - 36.0, 45.0 + (i % 3) as f64 * 5.0);
        for (a, c, rad) in [(0.0, 0.0, 9.0), (12.0, -3.0, 11.0), (25.0, 0.0, 9.0)] {
            b.oval(x + a, y + c, rad, rad * 0.55, if near { 0x2B3150 } else { 0x242A46 });
        }
        for (a, c, rad) in [(0.0, -1.0, 8.0), (12.0, -4.0, 10.0)] {
            b.oval(x + a - 1.0, y + c - 1.0, rad * 0.8, rad * 0.36, if near { 0x3C4468 } else { 0x343B5E });
        }
    }
    for (q, (a, x0)) in FLASH.into_iter().enumerate() {
        let u = t - a;
        if !(0.0..=0.6).contains(&u) {
            continue;
        }
        let k = 1.0 - u / 0.6;
        b.glow(x0, 60.0, r(44.0 * k) as i32, 0xAFC4FF, 0.5 * k);
        if u < 0.34 {
            let mut x = x0;
            for i in 0..5 {
                let to = x + (rnd((i + q * 9) as f64) - 0.5) * 13.0;
                b.line_by(x, 50.0 + i as f64 * 5.0, to, 55.0 + i as f64 * 5.0, 0xFFF9DC, if i < 3 { 2.0 } else { 1.0 });
                x = to;
            }
        }
    }
    for i in 0..60 {
        let u = (t * 1.6 + rnd(i as f64)) % 1.0;
        let x = 170.0 * rnd(i as f64 + 300.0) - u * 22.0;
        b.line(x, 44.0 + u * 150.0, x - 1.0, 48.0 + u * 150.0, 0x4A618C);
    }
}
/// The plughole at the top of the text box, with its plug in, or the water running down.
fn plughole(f: &mut Px, t: f64) {
    f.oval(80.0, 193.0, 11.0, 3.4, 0x9AA3BC);
    f.oval(80.0, 193.0, 9.4, 2.6, if t > POP { 0x05060C } else { 0x5A6078 });
    if t < POP {
        f.oval(80.0, 192.0 - 2.0 * keys(t, &[(4.7, 0.0), (POP, 1.0)]), 7.5, 2.6, 0xD8313A);
        f.ring(80.0, 188.0, 2.4, CHAIN);
    } else if t < OUT + 0.35 {
        for i in 0..14 {
            let n = i as f64 / 14.0;
            let ((s, c), rad) = ((n * TAU + t * 9.0).sin_cos(), 9.0 * (1.0 - (t * 1.7 + n) % 1.0));
            f.dot(80.0 + c * rad, 193.0 + s * rad * 0.3, 0xA6D0F6);
        }
    }
}
/// The chain from the ship to the plug.
fn anchor(f: &mut Px, t: f64) {
    let q = ship(t);
    let (x, top) = (q.x - 30.0, q.y - 4.0);
    let foot = mix(top, 186.0, ease((t - 4.3) / 0.35));
    let many = ((foot - top) / 3.0).max(1.0);
    let mut i = 0;
    while (i as f64) < many {
        let n = i as f64;
        let (w, h) = if i % 2 > 0 { (1.0, 2.0) } else { (2.0, 3.0) };
        f.rect(mix(x, 80.0, n / many) + if t > 4.7 { 0.0 } else { (n + t * 9.0).sin() }, top + n * 3.0, w, h, CHAIN);
        i += 1;
    }
    if foot <= 184.0 {
        f.ring(80.0, foot, 3.0, CHAIN);
    }
}
/// A pirate's hat, `s` squares to each of its own, with its brim's middle here.
fn pirate_hat(p: &mut Px, x: f64, y: f64, s: f64) {
    const ROWS: [&str; 13] = ["........hhhhhhhh........", "......hhdddddddddd......", ".....hdddwwwwwwdddd.....", "....hdddwwwwwwwwdddd....", "...hddddwkkwwkkwddddd...", "..yhddddwkkwwkkwdddddy..", ".yydddddwwwkkwwwdddddyy.", "yydddwdddwkwwkwdddwdddyy", "yyyddwwwddddddddwwwddyyy", ".yyyydddwwwwwwwwdddyyyy.", "..yyyywwwddddddwwwyyyy..", "....yyyyyyyyyyyyyyyy....", "........yyyyyyyy........"];
    for (j, row) in ROWS.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            let c = match ch {
                b'd' => 0x2B2E48,
                b'h' => 0x5A6088,
                b'k' => 0x23253A,
                b'w' => 0xF6F4FF,
                b'y' => GOLD,
                _ => continue,
            };
            let (a, b) = (r(x + (i as f64 - 12.0) * s), r(y + (j as f64 - 13.0) * s));
            p.rect(a, b, r(x + (i as f64 - 11.0) * s) - a, r(y + (j as f64 - 12.0) * s) - b, c);
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, k, q) = (EYES, keys(t, &[(1.75, 0.0), (2.55, 1.0), (POP + 0.28, 1.0), (POP + 1.2, 0.0)]), ship(t.min(POP + 0.28)));
    e.size = mix(1.0, 0.6, k);
    e.roll += q.lean * k * 0.6;
    glance(&mut e, 0.0, 120.0, 0.7 * keys(t, &[(2.6, 0.0), (3.0, 1.0), (4.2, 1.0), (4.5, 0.0)]));
    if t > 4.4 && t < POP {
        e.y += 5.0;
    }
    e.w *= 1.0 - 0.12 * keys(t, &[(4.7, 0.0), (5.0, 1.0), (POP - 0.05, 1.0), (POP, 0.0)]);
    e.open *= 1.0 - 0.45 * keys(t, &[(4.65, 0.0), (4.95, 1.0), (POP - 0.05, 1.0), (POP + 0.02, 0.0)]);
    e.size *= 1.0 + 0.16 * keys(t, &[(POP, 0.0), (POP + 0.1, 1.0), (POP + 0.7, 1.0), (POP + 1.0, 0.0)]);
    e.blink(t, 3.2);
    e.blink(t, 6.5);
    glance(&mut e, 30.0, 220.0, 0.9 * keys(t, &[(6.8, 0.0), (7.0, 1.0), (7.55, 1.0), (7.8, 0.0)]));
    e.blink(t, 7.6);
    let mut a = Actor::at(cx.go(k, q.x * CP, (q.y - 27.0) * CP, FULL, 26.0), e, Whose::Lead);
    a.under = Some(Box::new(move |p| faint(p, cl((k - 0.55) / 0.35), |p| gear::face(p, 80.0, 80.0, 33.0))));
    if (2.35..=6.75).contains(&t) {
        let (x, _) = middle(&e);
        let y = mix(44.0, 75.0, keys(t, &[(2.35, 0.0), (2.65, 1.0)]));
        let late = t > POP;
        a.over = Some(Box::new(move |p| pirate_hat(p, x, r(y) - if late { r(6.0 * (1.0 - k)) } else { 0.0 }, mix(1.6, 1.78, if late { 1.0 - k } else { 0.0 }))));
    }
    a
}

// --------------------------------------------------------------------------------- the others ---

/// Something floating here goes down the drain with the rest: where it is, and how big still.
fn sink(x: f64, y: f64, t: f64) -> (f64, f64, f64) {
    let u = keys(t, &[(POP + 0.05, 0.0), (OUT - 0.1, 1.0)]);
    (mix(x, 80.0, u) + (x - 80.0) * 0.25 * (u * TAU * 1.1).sin(), mix(y, 190.0, u * u) - 6.0 * (PI * u).sin(), mix(1.0, 0.12, u))
}
fn afloat(x: f64, t: f64) -> f64 {
    wave(4, x, t.min(POP)).min(200.0)
}
fn kerchief(c: C) -> Rc<Pic> {
    pic(&format!("t9 kerchief {c}"), 60, 50, (30.0, 30.0), |x| {
        x.plate(0.0, 0.0, &[(-18.0, -7.0), (-17.0, -15.0), (-9.0, -21.0), (9.0, -21.0), (17.0, -15.0), (18.0, -7.0)], &tones(c));
        for (a, b) in [(-11.0, -12.0), (-3.0, -17.0), (4.0, -11.0), (11.0, -15.0)] {
            x.rect(a, b, 2.0, 2.0, PURE);
        }
        x.plate(20.0, -8.0, &[(0.0, 0.0), (7.0, -4.0), (8.0, 2.0), (3.0, 3.0), (6.0, 9.0), (1.0, 7.0)], &tones(c));
    })
}
fn telescope(p: &mut Px, x: f64, y: f64) {
    p.rect(x - 20.0, y - 3.0, 12.0, 7.0, 0x8A6420);
    p.rect(x - 20.0, y - 3.0, 12.0, 2.0, 0xFFE08A);
    p.rect(x - 31.0, y - 2.0, 12.0, 5.0, 0xD9A441);
    p.rect(x - 33.0, y - 3.0, 3.0, 7.0, 0x8A6420);
}
fn swimming_ring(x: &mut Px, c: C) {
    for i in 0..60 {
        let (s, z) = (i as f64 / 60.0 * TAU).sin_cos();
        x.disc(80.0 + z * 18.0, 97.0 + s * 6.0, 4.4, if (i as f64 / 7.5) as i32 % 2 > 0 { c } else { 0xF6F4FF });
    }
    for i in 0..60 {
        let (s, z) = (i as f64 / 60.0 * TAU).sin_cos();
        x.rect(80.0 + z * 18.0 - 1.0, 94.0 + s * 6.0, 2.0, 1.0, PURE);
    }
}
/// A diving mask with a snorkel.
fn mask(p: &mut Px, x: f64, y: f64, c: C) {
    for v in [-1.0, 1.0] {
        p.ring_by(x + v * 14.5, y, (12.5, 14.0), 0x1C2A3A, 2.0);
        p.ring_by(x + v * 14.5, y - 1.0, (12.5, 14.0), c, 1.0);
    }
    p.rect(x + 26.0, y - 34.0, 4.0, 38.0, c);
    p.rect(x + 26.0, y - 34.0, 1.0, 38.0, PURE);
    p.rect(x + 26.0, y - 34.0, 4.0, 6.0, 0xE8503C);
}
fn bathtub(x: &mut Px) {
    x.plate(80.0, 92.0, &[(-24.0, -8.0), (24.0, -8.0), (19.0, 10.0), (-19.0, 10.0)], &tones(0xE1E8F4));
    x.rect(54.0, 82.0, 52.0, 4.0, PURE);
    x.rect(54.0, 85.0, 52.0, 1.0, 0xA9B4D0);
    for j in 0..7 {
        let odd = j % 2 > 0;
        x.disc(60.0 + j as f64 * 6.6, if odd { 80.0 } else { 82.0 }, 4.0, if odd { PURE } else { 0xDCEBFA });
    }
    for v in [-14.0, 14.0] {
        x.disc(80.0 + v, 103.0, 3.0, GOLD);
    }
}
fn umbrella(x: &mut Px, y: f64, c: C) {
    x.rect(79.0, y, 2.0, 42.0, 0x6E7690);
    for j in 0..20 {
        let (rad, y) = (38.0 * (1.0 - ((19 - j) as f64 / 20.0).powi(2)).sqrt(), y - 8.0 + j as f64);
        x.rect(80.0 - rad, y, 2.0 * rad, 1.0, c);
        for v in [-0.36, 0.36] {
            x.rect(80.0 + v * rad - rad * 0.13, y, rad * 0.26, 1.0, 0xF2F5FA);
        }
    }
    x.rect(79.0, y - 12.0, 2.0, 5.0, 0x6E7690);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    // (what they sit in is in front of them)
    let mut props: Vec<(usize, Actor<'a>)> = vec![];
    let drift = |x: f64, y: f64, s: f64, up: f64, size: f64| Spot { x: x * CP, y: (y - up * s) * CP, s: size * s };
    for (i, q) in l.iter_mut().enumerate() {
        let c = CLOTHES[i];
        match i {
            0 => {
                let s = ship(t.min(POP + 0.45));
                let w = keys(t, &[(2.5, 0.0), (2.8, 1.0), (POP + 1.0, 1.0), (POP + 1.35, 0.0)]);
                let k = keys(t, &[(2.65, 0.0), (3.5, 1.0), (POP + 0.5, 1.0), (POP + 1.45, 0.0)]);
                place(q, cx, i, w, k, (s.x + 37.0, s.y - 32.0), 0.5, 10.0);
                q.e.roll += s.lean * k * 0.6;
                let look = keys(t, &[(3.5, 0.0), (3.8, 1.0), (POP - 0.1, 1.0), (POP + 0.1, 0.0)]);
                wearing(q, w, move |p, x, y| {
                    p.stamp(&gear::robe(c, 1.0), x, y + 8.0);
                    gear::face(p, x, y, 33.0);
                }, move |p, x, y, u| {
                    p.stamp(&kerchief(c), x, y - u);
                    faint(p, look, |p| telescope(p, x, y));
                });
            }
            1 => {
                let x = 17.0 + 2.0 * (t * 1.1).sin() - keys(t, &[(1.3, 40.0), (2.3, 0.0)]);
                let a = keys(t, &[(1.7, 0.0), (2.5, 1.0), (POP + 0.08, 1.0), (POP + 0.95, 0.0)]);
                if t > 1.3 && t < OUT - 0.1 {
                    let (rx, ry, rs) = sink(x, afloat(x, t) - 3.0, t);
                    let mut ring = Actor::prop(drift(rx, ry - 2.0, rs, 13.0, 0.8), Box::new(|p| swimming_ring(p, OWN[1])));
                    ring.z = Some(9998.0);
                    props.push((i, ring));
                }
                place(q, cx, i, 0.0, a, (x, afloat(x, t) - 18.0), 0.62, 10.0);
                q.e.roll += 0.08 * (t * 1.8).sin() * a;
                q.z = Some(9999.0);
                let (w, (x, y)) = (keys(t, &[(2.0, 0.0), (2.3, 1.0), (POP + 0.5, 1.0), (POP + 0.85, 0.0)]), middle(&q.e));
                q.over = Some(Box::new(move |p| faint(p, w, |p| mask(p, x, y, OWN[1]))));
            }
            2 => {
                let x = 148.0 + 2.0 * (t * 1.3 + 1.0).sin() + keys(t, &[(3.3, 40.0), (4.2, 0.0)]);
                let a = keys(t, &[(3.7, 0.0), (4.55, 1.0), (POP + 0.62, 1.0), (POP + 1.55, 0.0)]);
                let w = keys(t, &[(3.7, 0.0), (4.0, 1.0), (POP + 1.05, 1.0), (POP + 1.45, 0.0)]);
                place(q, cx, i, w, a, (x, afloat(x, t) - 15.0), 0.5, 40.0);
                q.x = (q.x + 54.0 * (PI * a).sin()).min(418.0);
                wearing(q, w, |p, x, y| gear::face(p, x, y, 33.0), |p, x, y, u| {
                    // (foam on its head)
                    for (a, b, rad) in [(-12.0, -14.0, 6.0), (-3.0, -19.0, 8.0), (8.0, -17.0, 7.0), (14.0, -11.0, 5.0)] {
                        p.disc(x + a, y + b - u, rad, 0xC2D8EE);
                        p.disc(x + a - 1.0, y + b - 1.0 - u, rad - 1.4, PURE);
                    }
                });
                q.z = Some(9999.0);
                if t > 3.3 && t < OUT - 0.1 {
                    let (rx, ry, rs) = sink(x, afloat(x, t), t);
                    let mut tub = Actor::prop(drift(rx, ry, rs, 9.0, 0.7), Box::new(bathtub));
                    tub.z = Some(99999.0);
                    props.push((i + 1, tub));
                }
            }
            _ => {
                let late = i as f64 * 0.1;
                let w = keys(t, &[(1.4 + late, 0.0), (1.8 + late, 1.0), (OUT - 0.5, 1.0), (OUT - 0.1, 0.0)]);
                sit(q, cx, i, 0.0);
                q.under = Some(Box::new(move |p| faint(p, w, |p| umbrella(p, 30.0 + r(10.0 * (1.0 - w)), OWN[i]))));
            }
        }
    }
    for (at, p) in props.into_iter().rev() {
        l.insert(at.min(l.len()), p);
    }
    by_depth(l);
}
/// Rain on the umbrellas.
fn drips(t: f64, cx: &Cx, g: &mut G) {
    if t <= 1.8 || t >= OUT - 0.4 {
        return;
    }
    tall(g, |f| {
        for i in 3..cx.others() {
            for j in 0..6 {
                let (u, off) = ((t * 2.2 + rnd((i * 7 + j) as f64)) % 1.0, (rnd((j + i) as f64) - 0.5) * 24.0);
                if u < 0.35 {
                    f.dot(cx.seats[i].x / CP + off + off * u * 0.5, -19.0 - 6.0 * (u / 0.35 * PI).sin(), 0xA6D0F6);
                }
            }
        }
    });
}
