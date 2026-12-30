//! Last Biscuit: a limit is nearly used up. There's one biscuit left in the jar, and the whole kitchen looks at it. Three hands
//! creep out, and the leader's too; everyone freezes. Then a plate of home-made ones comes up from the text box, enough for all.

use super::a09::{path, slab, tune};
use super::a12b::{Place, SKIN, beam, block, card_open, dress, dressed, gasp, hand, peek, see, sky, speck, trip, wood};
use super::bits::*;
use super::t06::{blink_waiting, chat_only};
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const PRESS: f64 = 4.95;
/// The jar's middle and where the table top is, in squares.
const JAR: f64 = 82.0;
const TABLE: f64 = 166.0;
const PAPER_LABEL: C = 0xF7F0DC;
const PUPIL: C = 0x1A1016;
const DARK: C = 0x0C0D14;

pub const SCENE: Scene = Scene {
    id: "A13C",
    name: "Last Biscuit",
    when: When::Limit,
    len: |_| 8.8,
    wait: Some((4.88, 4.89)),
    read: 0.9,
    tidy: false,
    sounds: |_| {
        let mut l = bing_at(0.7, 440.0);
        l.extend([1300.0, 1800.0, 2300.0, 2800.0, 4400.0, 4700.0].map(|a| (a, 180.0, 170.0, 60.0, 0.1, Square)));
        l.extend([(2500.0, 120.0, 100.0, 500.0, 0.05, Hiss), (3100.0, 1400.0, 500.0, 120.0, 0.14, Square)]);
        l.extend(tune(3.5, &[988.0, 880.0, 988.0, 1175.0], 0.06, 150.0, Sine));
        l.extend(pop(PRESS));
        l.extend(whoosh(5.25, true, 350.0));
        l.extend(thud(5.65));
        l.extend(tune(5.8, &[523.0, 659.0, 784.0, 1047.0], 0.11, 100.0, Square));
        l.extend((0..5).map(f64::from).map(|i| (6150.0 + i * 110.0, 1300.0 - i * 60.0, 500.0, 60.0, 0.1, Hiss)));
        l
    },
    sample: || Said::new("CLAUDE LIMIT", "Down to the last 10%. Resets at 17:00", &["Use Local AI", "OK"], false),
    paint,
    words: |t, _, g| {
        let a = keys(t, &[(0.25, 1.0), (0.7, 0.04), (7.2, 0.04), (7.75, 1.0)]);
        g.all_by(|_| (a, 0.0, 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        g.notice(14.0, 134.0, 420.0, card_open(t, 0.55, 0.9, PRESS), cx.press(t, PRESS, PRESS + 0.3));
    }),
    ..USUAL
};

/// 1: everyone looks at the jar; 0: at the one that moved.
fn at_jar(t: f64) -> f64 {
    keys(t, &[(1.0, 0.0), (1.25, 1.0), (3.1, 1.0), (3.25, 0.0), (4.35, 0.0), (4.55, 1.0)])
}

// ---- the kitchen at night
fn kitchen() -> Rc<Pic> {
    pic("a13c kitchen", SW, SH, (0.0, 0.0), |x| {
        sky(x, 44, 168, &[0x14202E, 0x1A2C3E, 0x20384C]);
        for i in (0..160).step_by(9) {
            x.rect(i as f64, 44.0, 1.0, 122.0, 0x182838);
        }
        // somebody's portrait, whose eyes move
        let gold = tones(0xB8862E);
        slab(x, 8.0, 96.0, 30.0, 34.0, &gold);
        x.rect(11.0, 99.0, 24.0, 28.0, 0x2A1A2A);
        x.oval(23.0, 130.0, 12.0, 9.0, 0x4A2A4A);
        slab(x, 8.0, 127.0, 30.0, 4.0, &gold);
        x.oval(23.0, 113.0, 8.0, 9.0, 0xE0B090);
        x.oval(23.0, 105.0, 9.0, 5.0, 0xC9C0D0);
        x.disc(23.0, 99.0, 4.0, 0xC9C0D0);
        x.rect(22.0, 117.0, 3.0, 2.0, 0xB86A5A);
        // a fridge with a note on it
        slab(x, 132.0, 92.0, 28.0, 76.0, &tones(0x5A7A8A));
        x.rect(132.0, 120.0, 28.0, 2.0, 0x2A3E4A);
        x.rect(135.0, 108.0, 2.0, 9.0, 0xC6CDE6);
        x.rect(135.0, 126.0, 2.0, 14.0, 0xC6CDE6);
        slab(x, 142.0, 99.0, 11.0, 9.0, &tones(0xF2D86A));
        x.rect(144.0, 102.0, 7.0, 1.0, 0x8A6A20);
        x.rect(144.0, 104.0, 5.0, 1.0, 0x8A6A20);
        // a clock
        slab(x, 108.0, 93.0, 18.0, 18.0, &tones(0x7A5A8A));
        x.disc(117.0, 102.0, 7.4, 0xF1E6D0);
        x.line(117.0, 102.0, 117.0, 97.0, 0x2A2540);
        x.line(117.0, 102.0, 120.0, 104.0, 0x2A2540);
        // a mouse hole
        for i in 0..12 {
            let i = i as f64;
            let h = r(11.0 * (1.0 - ((i - 5.5) / 6.0).powi(2)).sqrt());
            x.rect(103.0 + i, TABLE - 18.0 - h, 1.0, 18.0 + h, 0x0A1018);
        }
        wood(x, 0.0, TABLE, 160.0, 24.0, 0x8A5434, 8.0);
        x.rect(0.0, TABLE, 160.0, 2.0, 0xD9A066);
        x.rect(0.0, TABLE + 2.0, 160.0, 1.0, 0x5A3420);
    })
}
fn biscuit(x: &mut Px, px: f64, y: f64, rad: f64, c: C, seed: f64) {
    x.disc(px, y, rad, dark(c, 0.35));
    x.disc(px - 0.5, y - 0.5, rad - 1.0, c);
    x.disc(px - 1.5, y - 1.5, rad * 0.66, light(c, 0.18));
    for i in 0..7 {
        let i = i as f64;
        let ((s, z), q) = ((i * 2.4 + seed).sin_cos(), 1.0 + i * rad * 0.1);
        x.disc(px + z * q, y + s * q, 1.1, 0x4A2A1A);
    }
}
const BISCUIT: C = 0xD09A54;
/// All the eyes in the kitchen: in the portrait, the hole, the clock, and two in the dark on the fridge.
fn onlookers(b: &mut Px, t: f64) {
    let k = at_jar(t);
    let (lx, ly) = (mix(34.0, JAR, k), mix(132.0, 146.0, k));
    for (x, y, apart, rad, c, far) in [(23.0, 111.0, 3.5, 2.6, 0xFFFFFF, 1.2), (109.0, TABLE - 9.0, 2.6, 2.2, 0xFFE98A, 1.0), (117.0, 102.0, 3.0, 2.4, 0xFFFFFF, 1.1), (146.0, 86.0, 4.0, 3.0, 0x9AF0A0, 1.3)] {
        for q in [-apart, apart] {
            b.disc(x + q, y, rad, c);
            let (s, z) = (ly - y).atan2(lx - x - q).sin_cos();
            b.rect(x + q + z * far - 1.0, y + s * far - 1.0, 2.0, 2.0, if c == 0x9AF0A0 { 0x0A1018 } else { PUPIL });
            if x == 23.0 {
                b.rect(x + q - 2.0, 107.0, 5.0, 1.0, 0x8A6A7A);
            }
        }
    }
}
fn jar(x: &mut Px) {
    for j in 0..40 {
        x.rect(JAR - 15.0, TABLE - 1.0 - j as f64, 31.0, 1.0, 0x3F6478);
    }
    biscuit(x, JAR + 1.0, TABLE - 9.0, 8.0, BISCUIT, 0.0);
    for j in 0..40 {
        for i in -17i32..18 {
            let (px, y) = (JAR + i as f64, TABLE - 1.0 - j as f64);
            if i.abs() > 15 || j > 38 {
                x.dot(px, y, 0xBFE4F0);
            } else if i < -9 && i > -13 && j > 6 && j < 34 {
                x.dot(px, y, 0xFFFFFF);
            } else {
                speck(x, px, y, 0xBFE4F0, 0.1);
            }
        }
    }
    let lid = tones(0xC8503E);
    slab(x, JAR - 19.0, TABLE - 45.0, 38.0, 6.0, &lid);
    slab(x, JAR - 5.0, TABLE - 50.0, 10.0, 5.0, &lid);
    block(x, JAR - 13.0, TABLE - 36.0, 27.0, 11.0, PAPER_LABEL);
    x.words("1 LEFT", JAR, TABLE - 33.0, 1.0, 0x8E2A3A, None, flat);
}
/// The hands that creep out, freeze, and go home again: a cat's, a tentacle, and a robot's. The robot's comes from the left.
fn cat_paw(x: &mut Px, px: f64, y: f64) {
    for i in 0..60 {
        x.rect(px + i as f64, y - 5.0 + r((i as f64 * 0.12).sin() * 2.0), 1.0, 10.0, if i % 9 < 4 { 0x7A7488 } else { 0x625C70 });
    }
    x.oval(px, y, 7.0, 6.0, 0xEDE8F2);
    for q in [-3.0, 0.0, 3.0] {
        x.line(px - 4.0, y + q, px - 7.0, y + q * 1.3, 0xB8AECA);
    }
}
fn tentacle(x: &mut Px, px: f64, y: f64) {
    for i in 0..60 {
        let n = i as f64;
        let (h, wave) = (7.0 - n * 0.02, (n * 0.2 + px * 0.1).sin() * 2.0);
        x.rect(px + n, y - h + wave, 1.0, 2.0 * h, if i % 2 == 1 { 0x9A4A8A } else { 0xB85AA4 });
        if i % 6 == 2 {
            x.disc(px + n, y + 4.0 + wave, 1.6, 0xF2B0D8);
        }
    }
    x.oval(px, y - 1.0, 6.0, 5.0, 0xB85AA4);
}
fn robot_hand(x: &mut Px, px: f64, y: f64) {
    for i in 0..8 {
        let (a, up) = (px - 6.0 - i as f64 * 8.0, if i % 2 == 1 { 5.0 } else { -5.0 });
        x.line_by(a, y - up, a - 8.0, y + up, 0xA9B0C6, 2.0);
        x.line_by(a, y + up, a - 8.0, y - up, 0x7A8298, 2.0);
    }
    x.plate(r(px), r(y), &[(-5.0, -7.0), (4.0, -7.0), (7.0, -3.0), (7.0, 3.0), (4.0, 7.0), (-5.0, 7.0)], &tones(0xFFFFFF));
    for q in [-4.0, 0.0, 4.0] {
        x.rect(px + 3.0, y + q - 1.0, 6.0, 2.0, 0xD8DCE8);
    }
}
fn hands(m: &mut Px, t: f64, now: f64) {
    let creep = |a: f64, b: f64| keys(t, &[(a, 0.0), (a + 1.3, 0.55), (3.0, 0.55), (3.12, 0.62), (4.2, 0.62), (b, 0.0)]);
    cat_paw(m, r(mix(172.0, 118.0, creep(1.5, 4.7))), r(TABLE - 14.0 + (now * 3.0).sin()));
    tentacle(m, mix(176.0, 122.0, creep(1.9, 4.8)), TABLE - 30.0);
    robot_hand(m, mix(-14.0, 20.0, creep(1.7, 4.6)), TABLE - 4.0);
}
/// A plate of home-made ones. They go one by one.
fn home_made(m: &mut Px, t: f64) {
    let k = keys(t, &[(5.2, 0.0), (5.65, 1.0), (6.75, 1.0), (7.15, 0.0)]);
    if k <= 0.0 {
        return;
    }
    let (x, y) = (112.0, mix(230.0, 184.0, k) - 14.0 * (PI * k).sin());
    let mut l = Px::new(SW, SH);
    l.oval(x, y, 34.0, 5.0, 0x8A93A8);
    l.oval(x, y - 1.0, 33.0, 4.0, 0xF2F5FA);
    l.oval(x, y - 1.0, 24.0, 2.6, 0xD9DEEA);
    for (i, (a, b, rad)) in [(-19.0, -6.0, 8.5), (0.0, -7.0, 9.5), (19.0, -6.0, 8.0), (-10.0, -15.0, 8.5), (10.0, -15.0, 9.0), (0.0, -23.0, 8.0)].into_iter().enumerate() {
        if t < 6.15 + (5 - i) as f64 * 0.11 {
            biscuit(&mut l, x + a + (i % 2) as f64, y + b, rad, [0xE0A85A, 0xC98A44, 0xD9A05A][i % 3], i as f64 * 2.0);
        }
    }
    // a little flag stuck in them
    l.plate(x + 27.0, r(y - 20.0), &[(-26.0, -9.0), (18.0, -9.0), (18.0, 2.0), (-26.0, 2.0)], &tones(PAPER_LABEL));
    l.words("HOME MADE", x + 23.0, y - 26.0, 1.0, 0x8E2A3A, None, flat);
    l.line(x + 23.0, y - 18.0, x + 20.0, y - 4.0, 0xC98A4B);
    l.clear(0.0, 192.0, 160.0, 40.0);
    m.show(&l, 0.0, 0.0);
    if t > 6.1 && t < 7.0 {
        for i in (0..5).map(f64::from) {
            m.burst(t, 6.15 + i * 0.11, (x - 10.0 + i * 5.0, y - 18.0), 6, 24.0, &[0xE0A85A, 0x8A5A2C], 0.5, 90.0, i * 7.0);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.15, 0.0), (0.7, 1.0), (7.05, 1.0), (7.6, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let (b, m) = (&mut l.b, &mut l.m);
    b.stamp(&kitchen(), 0.0, 0.0);
    beam(b, (JAR, 44.0, 8.0), (JAR, TABLE, 40.0 + 26.0 * keys(t, &[(5.65, 0.0), (5.95, 1.0)])), 0xFFE9B0, 0.26);
    onlookers(b, t);
    jar(b);
    hands(m, t, cx.c);
    home_made(m, t);
    for x in [b, m] {
        chat_only(x);
        x.thin(on);
    }
}

// ---- who's there
/// A burglar's woolly hat.
fn woolly_hat(x: &mut Px, c: C) {
    x.plate(80.0, 66.0, &[(-22.0, 1.0), (-20.0, -13.0), (-11.0, -20.0), (11.0, -20.0), (20.0, -13.0), (22.0, 1.0)], &tones(0x2A2C3A));
    x.rect(57.0, 62.0, 46.0, 6.0, c);
    x.rect(57.0, 62.0, 46.0, 1.0, light(c, 0.4));
    x.disc(80.0, 45.0, 4.0, c);
}
fn eye_mask(x: &mut Px) {
    x.oval(80.0, 80.0, 27.0, 17.0, DARK);
    x.rect(52.0, 74.0, 56.0, 11.0, DARK);
    x.line_by(107.0, 78.0, 118.0, 72.0, DARK, 3.0);
    x.line_by(107.0, 82.0, 117.0, 86.0, DARK, 3.0);
}
/// A note and a half to whistle.
fn whistle(x: &mut Px, t: f64) {
    x.disc(80.0, 103.0, 2.4, 0xFFFFFF);
    for i in 0..2 {
        let u = (t * 1.4 + i as f64 / 2.0) % 1.0;
        let (px, y) = (94.0 + u * 16.0, 100.0 - u * 20.0);
        x.rect(px, y, 2.0, 9.0, LILAC);
        x.rect(px - 3.0, y + 8.0, 4.0, 3.0, LILAC);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let creeps = keys(t, &[(1.9, 0.0), (3.0, 24.0), (3.15, 24.0), (3.7, 0.0)]);
    let at = Spot { x: 88.0, y: 384.0, s: 0.54 };
    let mut p = path(t, &[(0.35, cx.home), (1.15, at), (6.6, at), (8.0, cx.home)]);
    p.x += creeps;
    see(&mut e, p, 230.0, 440.0, keys(t, &[(1.1, 0.0), (1.35, 1.0), (3.05, 1.0), (3.2, 0.0)]) + keys(t, &[(4.3, 0.0), (4.5, 1.0), (5.2, 1.0), (5.4, 0.0)]));
    e.lid = 0.24 * keys(t, &[(1.4, 0.0), (1.6, 1.0), (3.0, 1.0), (3.1, 0.0)]);
    gasp(&mut e, bump(t, 3.05, 3.6));
    // (caught: it looks the other way and whistles)
    let innocent = keys(t, &[(3.45, 0.0), (3.6, 1.0), (4.15, 1.0), (4.3, 0.0)]);
    e.y -= 11.0 * innocent;
    e.x -= 10.0 * innocent + 4.0 * innocent * (t * 6.0).sin();
    see(&mut e, p, 310.0, 470.0, keys(t, &[(5.3, 0.0), (5.5, 1.0), (5.9, 1.0), (6.1, 0.0)]));
    e.blink(t, 2.2);
    blink_waiting(&mut e, t, cx, 4.89);
    e.joyful(t, 5.8, 7.8, 6.0);
    e.y += 3.0 * keys(t, &[(6.25, 0.0), (6.35, 1.0), (6.65, 1.0), (6.75, 0.0)]) * (t * 24.0).sin();
    let (w, reach) = (dressed(t, 0.95, 6.75, 0), dressed(t, 1.8, 3.1, 0));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| don_from(x, &e, w, 0.0, eye_mask)));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| woolly_hat(x, PURPLE));
        if reach > 0.0 {
            thinned(x, reach, |x| {
                x.line_by(100.0, 110.0, 112.0 + creeps * 0.8, 106.0, 0x2A2C3A, 5.0);
                hand(x, 114.0 + creeps * 0.8, 106.0, 0xFFFFFF);
            });
        }
        if innocent > 0.2 {
            whistle(x, t);
        }
        if t > 6.15 && t < 6.8 {
            biscuit(x, 112.0, 104.0, 11.0, 0xE0A85A, 3.0);
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    const ON: (f64, f64) = (0.7, 6.75);
    let k_jar = at_jar(t);
    let (lx, ly) = (mix(96.0, 230.0, k_jar), mix(380.0, 440.0, k_jar));
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let w = dressed(t, ON.0, ON.1, i);
        let sly = |a: f64| 0.24 * keys(t, &[(a, 0.0), (a + 0.2, 1.0), (3.0, 1.0), (3.1, 0.0)]);
        let (held, holds): (f64, Art) = match i {
            0 => {
                // (it has a grabber on a stick)
                let (k, held) = trip(q, cx, i, t, &Place { x: 312.0, y: 392.0, s: 0.34, go: 0.45, back: 6.7 }, ON);
                peek(q, lx, ly, k);
                q.x -= 16.0 * k * keys(t, &[(2.0, 0.0), (3.0, 1.0), (3.1, 1.0), (3.5, 0.0)]);
                q.e.lid = q.e.lid.max(k * sly(1.4));
                q.e.joyful(t, 5.8, 6.6, 5.0);
                let u = if t < 5.0 { keys(t, &[(1.8, 0.0), (3.0, 14.0), (3.2, 0.0)]) } else { 0.0 };
                (held, Box::new(move |x| {
                    x.line_by(54.0, 104.0, 40.0 - u, 84.0, 0xC6CDE6, 2.0);
                    for i in 0..9 {
                        let (s, z) = (i as f64 / 8.0 * PI).sin_cos();
                        x.disc(36.0 - u + z * 5.0, 82.0 + s * 5.0, 1.0, 0xC6CDE6);
                    }
                    hand(x, 56.0, 104.0, SKIN);
                    if t > 6.2 {
                        biscuit(x, 112.0, 104.0, 9.0, BISCUIT, 0.0);
                    }
                }))
            }
            1 => {
                // (and this one has brought its milk)
                let (k, held) = trip(q, cx, i, t, &Place { x: 404.0, y: 404.0, s: 0.32, go: 0.6, back: 6.4 }, ON);
                peek(q, lx, ly, k);
                q.e.lid = q.e.lid.max(k * sly(1.6));
                q.e.joyful(t, 5.8, 6.6, 5.0);
                (held, Box::new(move |x| {
                    if t > 6.2 {
                        return biscuit(x, 106.0, 104.0, 9.0, BISCUIT, 0.0);
                    }
                    slab(x, 100.0, 94.0, 13.0, 18.0, &tones(0xDCE8F4));
                    x.rect(101.0, 98.0, 11.0, 13.0, 0xFFFFFF);
                    hand(x, 99.0, 104.0, SKIN);
                }))
            }
            _ => {
                peek(q, lx, 420.0, 0.9 * dressed(t, 1.0, 5.7, 0));
                q.e.lid = q.e.lid.max(0.24 * dressed(t, 1.4, 2.8, 0));
                q.e.joyful(t, 5.8, 6.7, 6.0);
                (w, Box::new(move |x| {
                    if t > 6.2 + i as f64 * 0.05 {
                        return biscuit(x, 112.0, 104.0, 10.0, BISCUIT, 0.0);
                    }
                    // a magnifying glass
                    x.line_by(108.0, 118.0, 112.0, 92.0, 0xC98A4B, 2.0);
                    for i in 0..10 {
                        let (s, z) = (i as f64 / 9.0 * TAU).sin_cos();
                        x.rect(112.0 + z * 7.0, 84.0 + s * 7.0, 2.0, 2.0, 0xC6CDE6);
                    }
                    hand(x, 108.0, 112.0, SKIN);
                }))
            }
        };
        dress(q, w, held, false, move |x| woolly_hat(x, c), holds);
    }
}
