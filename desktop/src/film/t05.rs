//! Treasure Room: after an answer the chat turns into a dark dungeon. The leader walks down with a lantern, and under the last
//! message there's a chest with a glowing stone in it. One of the others has the map, one a crowbar, and the rest hold candles.

use super::t01::{OUT, SKIN, WEAR, chat_only, cut, field_row, fits, hat_drop, lane, paw, sit, steps, tune, upto};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::GOLD;
use crate::grp::update::theme::gear::{feather, gem, hood, robe};
use std::rc::Rc;

/// The chest is opened, the stone rises out of it, and its light washes the dungeon away.
const LID: f64 = 4.0;
const GEM: f64 = 4.75;
const WASH: f64 = 5.9;
/// The chest's middle, and the floor.
const CHEST: f64 = 60.0;
const FLOOR: f64 = 186.0;

pub const SCENE: Scene = Scene { id: "T5", name: "Treasure Room", when: When::Reply, len: |_| 8.9, sounds, paint, actor, team: Some(team), shake: |t| jolt(t, LID + 0.6, 1.4, 8.0), ..USUAL };

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![(500.0, 300.0, 90.0, 700.0, 0.14, Hiss), (4600.0, 600.0, 1500.0, 900.0, 0.08, Sine), (WASH * 1000.0, 700.0, 2400.0, 900.0, 0.08, Hiss)];
    l.extend(tune(1.1, &[294.0, 0.0, 440.0, 0.0, 392.0, 349.0, 330.0, 0.0, 294.0], 0.06, 200.0, Sine));
    l.extend([1600.0, 1900.0, 2200.0, 2600.0, 2900.0, 3200.0].map(|a| (a, 180.0, 110.0, 60.0, 0.1, Hiss)));
    l.extend(upto(7.0).map(|i| (LID * 1000.0 + i * 95.0, 180.0 + i * 22.0, 210.0 + i * 24.0, 85.0, 0.09, Square)));
    l.extend(tune(GEM + 0.45, &[392.0, 440.0, 494.0, 523.0, 0.0, 659.0, 784.0, 1047.0], 0.12, 110.0, Square));
    l
}
/// Where the leader is, and how far on its way there.
fn walk(t: f64, cx: &Cx) -> (Spot, f64) {
    let (from, to) = if cx.team { (384.0, 378.0) } else { (380.0, 356.0) };
    let k = keys(t, &[(0.4, 0.0), (1.35, 1.0), (7.35, 1.0), (8.2, 0.0)]);
    (cx.go(k, keys(t, &[(2.6, from), (3.35, to)]), keys(t, &[(1.5, 196.0), (2.35, 306.0), (2.5, 306.0), (3.3, 424.0)]), OUT, 0.0), k)
}

// ---- the room
fn bricks(x: &mut Px, w: f64, top: f64, high: f64, c: C) {
    let (d, l) = (dark(c, 0.38), light(c, 0.13));
    x.rect(0.0, top, w, high, c);
    for j in upto(high / 8.0) {
        let y = top + j * 8.0;
        x.rect(0.0, y, w, 1.0, d);
        for i in upto(w / 16.0 + 1.0) {
            let a = i * 16.0 + j % 2.0 * 8.0;
            if a < w {
                x.rect(a, y, 1.0, 8.0, d);
            }
            if rnd(i * 7.0 + j * 13.0) > 0.55 {
                x.rect(a + 1.0 - 16.0 * f64::from(a >= w), y + 1.0, 13.0, 1.0, l);
            }
            if rnd(i * 11.0 + j * 5.0) > 0.82 {
                x.rect(a + 1.0, y + 1.0, 15.0, 7.0, dark(c, 0.16));
            }
        }
    }
}
fn flame(j: f64, h: f64) -> C {
    if j < h * 0.35 {
        0xFFF1B8
    } else if j < h * 0.65 {
        GOLD
    } else {
        0xF2803A
    }
}
fn torch(x: &mut Px, px: f64, py: f64, t: f64) {
    x.rect(px - 1.0, py, 3.0, 9.0, 0x6B4526);
    x.rect(px - 3.0, py + 1.0, 7.0, 2.0, 0x3A2A22);
    x.rect(px - 2.0, py - 1.0, 5.0, 3.0, 0x8A6A3A);
    let h = 9.0 + 2.5 * (t * 17.0 + px).sin();
    for j in upto(h) {
        let w = (1.0 - j / h) * 4.0 + 0.5;
        x.rect(px - w + 0.5 + (t * 13.0 + j).sin() * 0.6, py - 2.0 - j, 2.0 * w, 1.0, flame(j, h));
    }
}
fn chest_front() -> Rc<Pic> {
    pic("t5box", 60, 30, (30.0, 28.0), |x| {
        x.plate(0.0, 0.0, &[(-24.0, -17.0), (24.0, -17.0), (22.0, 0.0), (-22.0, 0.0)], &tones(0x8A5230));
        for j in upto(3.0) {
            x.rect(-22.0, -13.0 + j * 5.0, 44.0, 1.0, 0x4A2A18);
        }
        for q in [-19.0, 14.0] {
            x.plate(q, -17.0, &[(0.0, 0.0), (5.0, 0.0), (5.0, 17.0), (0.0, 17.0)], &tones(0xC8932E));
        }
        x.rect(-24.0, -18.0, 48.0, 3.0, 0xE8B84A);
        x.rect(-24.0, -18.0, 48.0, 1.0, 0xFFE9A6);
        x.plate(-5.0, -19.0, &[(0.0, 0.0), (10.0, 0.0), (10.0, 9.0), (5.0, 12.0), (0.0, 9.0)], &tones(0xC8932E));
        x.rect(-1.0, -15.0, 2.0, 3.0, 0x1A1016);
        x.rect(-0.5, -13.0, 1.0, 3.0, 0x1A1016);
    })
}
/// The chest, `o` open: 0 shut, 1 with its lid thrown back.
fn chest(x: &mut Px, px: f64, py: f64, o: f64) {
    let (h, foot, back) = (mix(12.0, 17.0, o), py - 18.0 - o * 4.0, o > 0.35);
    for j in upto(h) {
        let v = j / h;
        let w = 24.0 - (1.0 - v) * (1.0 - v) * (if o < 0.5 { 5.0 } else { 4.0 });
        let y = foot - h + j;
        let wood = if back {
            blend(0x4A2A18, 0xC87A3A, v * 0.7)
        } else if v < 0.15 {
            0xD88A54
        } else if v < 0.6 {
            0xA8663C
        } else {
            0x7A4628
        };
        let band = if back {
            0x8A6420
        } else if v < 0.2 {
            0xFFE9A6
        } else {
            0xC8932E
        };
        x.rect(px - w, y, 2.0 * w, 1.0, wood);
        x.rect(px - 19.0, y, 5.0, 1.0, band);
        x.rect(px + 14.0, y, 5.0, 1.0, band);
    }
    if back {
        x.rect(px - 24.0, foot - h, 48.0, 1.0, 0xE8B84A);
        x.rect(px - 24.0, foot - 1.0, 48.0, 1.0, 0xE8B84A);
    }
    if o > 0.1 {
        x.rect(px - 22.0, foot, 44.0, 4.0 * o + 2.0, 0xFFF6D0);
        for i in upto(14.0) {
            x.disc(px - 19.0 + i * 2.9, py - 18.0 - 2.5 * o * (1.0 + 0.6 * (i * 2.1).sin()), 2.0, if i % 3.0 != 0.0 { GOLD } else { 0xFFE9A6 });
        }
    }
    x.stamp(&chest_front(), px, py);
}
fn lantern(x: &mut Px, px: f64, py: f64, t: f64) {
    x.ring_by(px, py - 3.0, (3.0, 3.0), 0xC8932E, 1.0);
    x.rect(px - 4.0, py, 9.0, 2.0, 0xE8B84A);
    x.rect(px - 4.0, py + 2.0, 9.0, 10.0, 0x6A4A1A);
    x.rect(px - 3.0, py + 2.0, 7.0, 9.0, 0xFFD36A);
    x.rect(px - 1.5, py + 4.0 + (t * 15.0).sin(), 4.0, 6.0, 0xFFF6D0);
    x.rect(px - 4.0, py + 2.0, 1.0, 10.0, 0xE8B84A);
    x.rect(px + 4.0, py + 2.0, 1.0, 10.0, 0xC8932E);
    x.rect(px - 5.0, py + 12.0, 11.0, 2.0, 0xE8B84A);
}
fn arm(x: &mut Px, from: (f64, f64), to: (f64, f64)) {
    x.line_by(from.0, from.1, to.0, to.1, 0x2E2658, 6.0);
    x.line_by(from.0, from.1 - 1.0, to.0, to.1 - 1.0, 0x5B4FA8, 4.0);
    x.disc(to.0, to.1, 3.0, SKIN);
}
/// The walls, pillars, floor, ivy and torches; `open`: how far the chest is, as light streams out of it.
fn room(b: &mut Px, t: f64, open: f64) {
    bricks(b, 160.0, 44.0, 124.0, 0x3E4664);
    for x0 in [84.0, 152.0] {
        b.rect(x0 - 6.0, 44.0, 12.0, 130.0, 0x4E5878);
        b.rect(x0 - 6.0, 44.0, 1.0, 130.0, 0x7A86AC);
        b.rect(x0 + 5.0, 44.0, 1.0, 130.0, 0x262C44);
        for j in upto(9.0) {
            b.rect(x0 - 6.0, 58.0 + j * 14.0, 12.0, 1.0, 0x262C44);
        }
    }
    b.rect(0.0, 167.0, 160.0, 22.0, 0x4A4658);
    b.rect(0.0, 167.0, 160.0, 1.0, 0x7A7690);
    for j in upto(3.0) {
        b.rect(0.0, 173.0 + j * 7.0, 160.0, 1.0, 0x2E2C3E);
        for i in upto(9.0) {
            b.rect(i * 20.0 + j % 2.0 * 10.0, 167.0 + j * 7.0 - 1.0, 1.0, 7.0, 0x2E2C3E);
        }
    }
    for i in upto(14.0) {
        b.rect(rnd(i) * 156.0, 170.0 + rnd(i + 30.0) * 17.0, 4.0, 1.0, 0x66627A);
    }
    for i in upto(5.0) {
        for j in upto(16.0 + rnd(i) * 20.0) {
            let px = 128.0 + i * 7.0 + 2.0 * (j * 0.4 + i).sin();
            b.dot(px, 44.0 + j, 0x2F6A4A);
            if j % 4.0 == 0.0 {
                b.rect(px - 1.0, 44.0 + j, 3.0, 2.0, 0x4FA06A);
            }
        }
    }

    torch(b, 100.0, 150.0, t);
    torch(b, 16.0, 150.0, t + 3.0);
    if open <= 0.3 {
        return;
    }
    let far = 150.0 * ease((t - LID - 0.3) / 0.6);
    for i in upto(13.0) {
        let (s, c) = (-PI / 2.0 + (i - 6.0) * 0.24 + 0.03 * (t * 2.0 + i).sin()).sin_cos();
        for d in steps(14.0, far, 1.0) {
            let w = d * 0.05;
            for e in steps(-w, w + 1e-9, 1.0) {
                let (x, y) = (r(CHEST + c * d - s * e), r(FLOOR - 16.0 + s * d + c * e));
                if (bay(x as i32, y as i32) + 0.5) / 16.0 < (1.0 - d / 150.0) * (1.0 - e.abs() / (w + 1.0)) * 0.8 {
                    b.dot(x, y, if d < 50.0 { 0xC8963E } else { 0x8A7258 });
                }
            }
        }
    }
}
/// The dark over the messages, this deep, with a hole round every light: its place, how far it reaches, how bright it is.
fn night(m: &mut Px, a: f64, lights: &[(f64, f64, f64, f64)]) {
    if a <= 0.0 {
        return;
    }
    m.every(|i, j, c| {
        if !(44..189).contains(&j) {
            return;
        }
        let mut v = 0.0f64;
        for (x, y, far, bright) in lights {
            let d = (i as f64 - x).hypot(j as f64 - y) / far;
            if d < 1.0 {
                v = v.max(((1.0 - d) * 2.1).min(1.0) * bright);
            }
        }
        let k = ((cl(1.0 - v) * 7.0 + bay(i, j - 44) / 16.0).floor() / 7.0).min(1.0) * a;
        *c = [6.0, 5.0, 16.0, 255.0].map(|v| (v * k).round() as u8);
    });
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if !(0.35..=7.6).contains(&t) {
        return;
    }
    let (p, k) = walk(t, cx);
    let (x, y) = (p.x / CP, p.y / CP);
    let open = keys(t, &[(LID, 0.0), (LID + 0.35, 0.35), (LID + 0.45, 0.35), (LID + 0.65, 1.0)]);
    room(&mut l.b, t, open);
    l.b.thin(keys(t, &[(0.35, 0.0), (1.1, 1.0), (WASH, 1.0), (6.7, 0.0)]));
    chest(&mut l.b, CHEST, FLOOR + keys(t, &[(6.7, 0.0), (7.3, 56.0)]) + keys(t, &[(0.35, 50.0), (0.9, 0.0)]), open);
    let lamp = (x - 29.0, y + 12.0);
    if t < 7.0 {
        let flicker = 1.0 + 0.03 * (t * 13.0).sin() + 0.02 * (t * 31.0).sin();
        let mut lights = vec![(lamp.0, lamp.1, 84.0 * flicker * k, 1.0), (100.0, 144.0, 20.0 * flicker, 0.7), (16.0, 144.0, 20.0 * flicker, 0.7)];
        lights.push((
            CHEST,
            FLOOR - 20.0,
            keys(t, &[(LID + 0.05, 0.0), (LID + 0.35, 34.0), (LID + 0.45, 34.0), (LID + 0.75, 92.0), (GEM, 92.0), (GEM + 0.7, 120.0), (WASH - 0.1, 130.0), (6.6, 330.0)]),
            1.0,
        ));
        lights.push((123.0, 115.0, keys(t, &[(GEM, 0.0), (GEM + 0.6, 60.0), (WASH, 70.0), (6.6, 300.0)]), 1.0));
        if cx.others() > 0 {
            lights.push((24.0, 172.0, keys(t, &[(1.5, 0.0), (2.3, 32.0)]), 0.95));
        }
        if cx.others() > 1 {
            lights.push((90.0, 176.0, keys(t, &[(1.9, 0.0), (2.7, 26.0)]), 0.9));
        }
        night(&mut l.m, 0.96 * keys(t, &[(0.35, 0.0), (1.1, 1.0), (WASH - 0.1, 1.0), (6.6, 0.0)]), &lights);
    }
    sparkle(&mut l.m, t, lamp);
    chat_only(l);
    if t > GEM && t < 7.5 {
        stone(&mut l.f, t, x, y);
    }
}
/// Glints on the chest, dust, a moth that likes the lantern, and gold flying out.
fn sparkle(m: &mut Px, t: f64, lamp: (f64, f64)) {
    if t > 2.6 && t < LID {
        for i in upto(3.0) {
            if (t * 5.0 + i * 2.0).sin() > 0.7 {
                m.spark(CHEST - 14.0 + i * 14.0, FLOOR - 22.0 + i * 5.0, 1.0, 0xFFF6D0);
            }
        }
    }
    m.steam(t, LID + 0.05, (CHEST - 20.0, FLOOR - 20.0), (-14.0, -8.0), 0.8, 9, [0xB8A88A, 0x7A6E5E], 2.0);
    m.steam(t, LID + 0.05, (CHEST + 20.0, FLOOR - 20.0), (14.0, -8.0), 0.8, 9, [0xB8A88A, 0x7A6E5E], 5.0);
    if t > 1.0 && t < 6.6 {
        let (mx, my) = (lamp.0 + 15.0 * (t * 4.0).cos(), lamp.1 + 4.0 + 8.0 * (t * 6.8).sin());
        let w = if (t * 40.0).sin() > 0.0 { 1.0 } else { 0.0 };
        m.rect(mx - 2.0, my - w, 2.0, 2.0, 0xFFF6D0);
        m.rect(mx + 1.0, my - w, 2.0, 2.0, 0xFFF6D0);
        m.rect(mx, my, 1.0, 2.0, 0xB8A88A);
    }
    if t > LID + 0.5 && t < 7.0 {
        for i in upto(26.0) {
            let u = (t * 0.55 + rnd(i)) % 1.0;
            if t - LID - 0.5 - u / 0.55 * 0.3 > 0.0 {
                m.dot(CHEST + (rnd(i + 7.0) - 0.5) * 44.0 + 6.0 * (t * 2.0 + i).sin(), FLOOR - 20.0 - u * 90.0, if i % 3.0 != 0.0 { 0xFFE9A6 } else { 0xFFFFFF });
            }
        }
        m.burst(t, LID + 0.62, (CHEST, FLOOR - 20.0), 40, 90.0, &[GOLD, 0xFFF1B8, 0xFFFFFF], 1.0, 50.0, 4.0);
        for i in upto(7.0) {
            let u = (t - LID - 0.62 - i * 0.03) / 0.8;
            if u > 0.0 && u < 1.0 {
                m.disc(CHEST + (i - 3.0) * 13.0 * u * 1.6, FLOOR - 20.0 - 40.0 * u + 64.0 * u * u, 2.0, if i % 2.0 != 0.0 { GOLD } else { 0xFFE9A6 });
            }
        }
    }
}
/// The stone flies from the chest to over the leader's hand (whose eyes are here), shines, and bursts into light.
fn stone(f: &mut Px, t: f64, x: f64, y: f64) {
    let k = ease((t - GEM) / 0.65);
    let (gx, gy) = (mix(CHEST, x + 4.0, k), mix(FLOOR - 22.0, y - 35.0, k) - 10.0 * (PI * k).sin());
    let shine = keys(t, &[(GEM + 0.5, 0.0), (GEM + 0.8, 1.0), (6.9, 1.0), (7.2, 0.0)]);
    if shine > 0.0 {
        for i in upto(10.0) {
            let (s, c) = (i / 10.0 * TAU + t * 0.8).sin_cos();
            let far = 13.0 + 5.0 * shine + 2.0 * (t * 6.0 + i).sin();
            f.line(gx + c * 13.0, gy + s * 13.0, gx + c * far, gy + s * far, if i % 2.0 != 0.0 { 0xFFF1B8 } else { 0xD9BBFF });
        }
    }
    let left = 1.0 - ease((t - 7.0) / 0.35);
    if left > 0.0 {
        gem(f, gx, gy, r(10.0 * left), 0xA97BFF, t);
    }
    f.burst(t, 7.1, (gx, gy), 30, 60.0, &[0xD9BBFF, 0xFFFFFF, 0xFFF1B8], 0.6, 10.0, 8.0);
}

/// The dark inside a hood, which is this far above its place.
fn hood_face(x: &mut Px, hy: f64) {
    if hy > -60.0 {
        x.rect(63.0, 71.0 + hy, 34.0, 22.0, 0x171326);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (p, k) = walk(t, cx);
    let mut e = EYES;
    e.x += keys(t, &[(1.2, 0.0), (1.45, -8.0), (4.6, -8.0), (4.9, 0.0)]);
    e.y += keys(t, &[(2.4, 0.0), (3.2, 6.0), (4.5, 6.0), (4.9, -3.0), (5.4, -3.0), (5.6, 0.0)]);
    e.open = 1.0 + 0.1 * bump(t, LID + 0.5, LID + 1.0);
    if t > LID && t < LID + 0.5 {
        e.open *= 0.75;
    }
    e.blink(t, 2.0);
    e.blink(t, 3.6);
    e.joyful(t, 5.35, 6.95, 6.0);

    e.size *= mix(1.0, 0.56, k);
    let hy = keys(t, &[(0.7, -95.0), (1.15, 0.0), (7.05, 0.0), (7.4, -110.0)]);
    let by = keys(t, &[(0.85, 50.0), (1.3, 0.0), (7.05, 0.0), (7.4, 70.0)]);
    let row = field_row(p.y, p.s);
    let there = (0.7..=7.5).contains(&t);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        if there && by < 60.0 {
            x.stamp(&robe(0x3E3A6E, 0.84), 80.0, 91.0 + by);
            cut(x, row);
        }
        if there {
            hood_face(x, hy);
        }
    }));
    a.over = Some(Box::new(move |x| {
        if !there {
            return;
        }
        if by < 60.0 {
            let up = keys(t, &[(GEM + 0.1, 0.0), (GEM + 0.65, 1.0), (6.95, 1.0), (7.15, 0.0)]);
            let y = 94.0 + by + 10.0 * up;
            arm(x, (68.0, 101.0 + by), (53.0, y - 4.0));
            lantern(x, 51.0 + 1.2 * (t * 3.2).sin(), y, t);
            if up > 0.0 {
                arm(x, (96.0, 102.0 + by), (mix(96.0, 87.0, up), mix(102.0, 52.0, up)));
            }
            cut(x, row);
        }
        if hy > -100.0 {
            x.stamp(&hood(0x5B4FA8), 80.0, 80.0 + hy);
        }
        if hy > -60.0 {
            feather(x, 82.0, 69.0 + hy, 0xFF9E5E, t);
        }
    }));
    a
}

// ---- the others
/// The map, which comes down once the chest is open.
fn treasure_map(x: &mut Px, t: f64, low: f64) {
    let y = 101.0 + low + 20.0 * keys(t, &[(LID + 0.5, 0.0), (LID + 0.75, 1.0)]);
    x.plate(80.0, r(y), &[(-18.0, 1.0), (-6.0, -1.0), (6.0, 1.0), (18.0, -1.0), (18.0, 17.0), (6.0, 19.0), (-6.0, 17.0), (-18.0, 19.0)], &[0x6E4E26, 0xB58E52, 0xE2C68E, 0xF1DDB0, 0xFFF6DA]);
    for q in upto(7.0) {
        x.rect(67.0 + q * 3.0, y + 11.0 - 3.0 * (q * 0.9).sin(), 2.0, 1.0, 0x8A3A2A);
    }
    x.line(87.0, y + 4.0, 92.0, y + 9.0, 0xC9342F);
    x.line(92.0, y + 4.0, 87.0, y + 9.0, 0xC9342F);
    paw(x, 62.0, y + 9.0, SKIN);
    paw(x, 98.0, y + 9.0, SKIN);
}
/// The crowbar at work, then thrown up in the air; after that there's a coin to play with.
fn crowbar(x: &mut Px, t: f64, low: f64) {
    let y = 100.0 + low;
    if t < LID + 0.45 {
        x.line_by(74.0, y + 2.0, 40.0, 86.0 + low, 0x2A2F40, 4.0);
        x.line(74.0, y + 1.0, 41.0, 85.0 + low, 0xA6B0C8);
        paw(x, 72.0, y + 1.0, SKIN);
        paw(x, 64.0, y - 3.0, SKIN);
        return;
    }
    let u = (t - LID - 0.45) / 0.7;
    if u < 1.0 {
        let (s, c) = (u * 11.0).sin_cos();
        let (px, py) = (60.0 - 6.0 * u, 92.0 - 46.0 * (u * PI).sin() + 34.0 * u);
        x.line_by(px - c * 14.0, py - s * 14.0, px + c * 14.0, py + s * 14.0, 0xA6B0C8, 3.0);
        return;
    }
    paw(x, 68.0, y + 2.0, SKIN);
    paw(x, 92.0, y + 2.0, SKIN);
    if t < 6.6 {
        let up = 8.0 * (t * 6.0).sin().abs() * keys(t, &[(5.3, 0.0), (5.5, 1.0)]);
        x.disc(92.0, y - 3.0 - up, 3.0, GOLD);
        x.rect(91.0, y - 5.0 - up, 1.0, 3.0, 0xFFF1B8);
    }
}
/// A candle, `lit` this much.
fn candle(x: &mut Px, i: f64, t: f64, y: f64, lit: f64) {
    x.rect(77.0, y, 7.0, 12.0, 0xF1E8D0);
    x.rect(77.0, y, 2.0, 12.0, 0xFFFFFF);
    x.rect(73.0, y + 11.0, 15.0, 3.0, 0xC8932E);
    x.rect(73.0, y + 11.0, 15.0, 1.0, 0xFFE9A6);
    x.rect(80.0, y - 2.0, 1.0, 2.0, 0x3A2A22);
    if lit > 0.05 {
        for j in upto(8.0 * lit) {
            let w = (1.0 - j / 8.0) * 2.6 + 0.4;
            x.rect(80.5 - w + (t * 13.0 + j + i).sin() * 0.6, y - 2.0 - j, 2.0 * w, 1.0, flame(j, 8.0));
        }
    } else if t > 6.2 {
        for j in upto(3.0) {
            x.rect(80.0 + 2.0 * (t * 6.0 + j * 2.0).sin(), y - 4.0 - j * 4.0 - (t - 6.2) * 5.0, 2.0, 2.0, 0x8A8FA6);
        }
    }
    paw(x, 81.0, y + 8.0, SKIN);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    const PLUMES: [C; 5] = [0xFFC740, 0xFF9E5E, 0x7FE0A8, 0xFF6B7E, 0x9FE0FF];
    let wow = t > LID + 0.45 && t < LID + 1.0;
    for (n, q) in l.iter_mut().enumerate() {
        let (i, c, down) = (n as f64, WEAR[n], n < 2);
        let k = if down { keys(t, &[(0.75 + 0.3 * i, 0.0), (1.95 + 0.3 * i, 1.0), (7.55 + 0.12 * i, 1.0), (8.55 + 0.12 * i, 0.0)]) } else { 0.0 };
        let hy = hat_drop(t, 0.55, 7.1, 0.08 * i);
        let dressed = keys(t, &[(0.55, 0.0), (1.0, 1.0), (7.2, 1.0), (7.7, 0.0)]);
        // (a robe, once it's down there)
        let low = 64.0 * (1.0 - ease((k - 0.93) / 0.07));
        sit(q, dressed, if down { 0.5 } else { fits(cx, 43.0, 0.5) }, 0.58);
        if n == 0 {
            lane(q, cx.seats[0], k, 46.0, 472.0, 440.0);
            q.e.y += 9.0 * keys(t, &[(1.9, 0.0), (2.1, 1.0), (LID + 0.4, 1.0), (LID + 0.6, 0.0)]);
            if wow {
                q.e.open = 1.12;
            }
        } else if n == 1 {
            let back = keys(t, &[(LID + 0.42, 0.0), (LID + 0.62, 1.0)]);
            lane(q, cx.seats[1], k, 250.0 + 8.0 * back, 476.0, 440.0);
            // (it pulls hard, and gets a fright)
            q.e.x -= 6.0;
            if t > 3.1 && t < LID + 0.45 {
                q.x += (t * 19.0).sin() * 2.5;
            }
            q.y -= 26.0 * hill(t, LID + 0.42, LID + 0.9);
            if t > 3.1 && t < LID + 0.42 {
                q.e.open *= 0.55;
            }
            if t > LID + 0.42 && t < LID + 1.0 {
                q.e.open = 1.12;
            }
        }
        let row = if down { field_row(q.y, q.s) } else { 160.0 };
        q.under = Some(Box::new(move |x| {
            if down && low < 58.0 {
                x.stamp(&robe(dark(c, 0.35), 0.84), 80.0, 91.0 + low);
                cut(x, row);
            }
            hood_face(x, hy);
        }));
        q.over = Some(Box::new(move |x| {
            if hy > -108.0 {
                x.stamp(&hood(c), 80.0, 80.0 + hy);
            }
            if hy > -60.0 {
                feather(x, 82.0, 69.0 + hy, PLUMES[n], t + i);
            }
            if down && low < 50.0 {
                if n == 0 {
                    treasure_map(x, t, low)
                } else {
                    crowbar(x, t, low)
                }
                cut(x, row);
            } else if !down && dressed > 0.3 {
                candle(x, i, t, 100.0 + 22.0 * (1.0 - dressed), keys(t, &[(1.0 + 0.16 * i, 0.0), (1.2 + 0.16 * i, 1.0), (6.2 + 0.1 * i, 1.0), (6.3 + 0.1 * i, 0.0)]));
            }
        }));
    }
}
