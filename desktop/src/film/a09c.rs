//! Breakfast Tray: the morning briefing. The messages go in the toaster, and today's menu pops up out of it. The boiled egg on the
//! breakfast table doesn't like the look of the leader's spoon, and has a saucepan on its head by the time that comes down.

use super::a04::idle;
use super::a09::{dith, tune};
use super::a09b::*;
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const ASK: f64 = 4.9;
/// The spoon comes down.
const TAP: f64 = 5.65;
/// Where the egg stands.
const EX: f64 = 127.0;
const STEEL: C = 0xC6CDE6;
const YOLK: C = 0xFFC740;

pub const SCENE: Scene = Scene {
    id: "A9C",
    name: "Breakfast Tray",
    when: When::Briefing,
    len: |_| 8.4,
    wait: Some((4.75, 4.88)),
    read: 1.7,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(250.0, 300.0, 700.0, 300.0, 0.07, Hiss), (650.0, 300.0, 120.0, 90.0, 0.2, Square), (1120.0, 1760.0, 1755.0, 500.0, 0.14, Sine), (1120.0, 300.0, 1500.0, 220.0, 0.14, Hiss)];
        l.extend(thud(1.62));
        l.extend(tune(1.8, &[659.0, 784.0, 988.0], 0.08, 100.0, Square));
        l.extend([(2700.0, 500.0, 700.0, 120.0, 0.07, Sine), (2900.0, 700.0, 500.0, 120.0, 0.07, Sine), (3750.0, 900.0, 300.0, 200.0, 0.09, Sine), (4150.0, 250.0, 700.0, 160.0, 0.12, Square)]);
        l.extend(pop(ASK));
        let tap = TAP * 1000.0;
        l.extend([(tap, 2400.0, 2380.0, 420.0, 0.2, Sine), (tap, 3300.0, 3280.0, 260.0, 0.1, Sine), (tap + 300.0, 700.0, 250.0, 260.0, 0.09, Square)]);
        l.extend(tune(6.05, &[523.0, 659.0, 523.0], 0.08, 90.0, Square));
        l.extend([(6350.0, 1200.0, 300.0, 400.0, 0.09, Hiss), (7150.0, 300.0, 1500.0, 200.0, 0.12, Hiss)]);
        l
    },
    sample: || Said::new("Monday", "Dentist At 10:30\nTwo Jobs, Well Done\nSunshine Until Four", &["Read It To Me", "Later"], false),
    paint: |t, cx, l| {
        let on = keys(t, &[(0.3, 0.0), (0.95, 1.0), (6.6, 1.0), (7.2, 0.0)]);
        if on > 0.0 {
            let mut b = Px::new(SW, SH);
            table(&mut b, t, cx.c);
            // (the wall goes up, and the table down)
            let (up, down) = (r(100.0 * (1.0 - on)), r(56.0 * (1.0 - on)));
            l.b.with(|x| {
                x.only(0.0, 38.0 - up, 160.0, 100.0);
                x.show(&b, 0.0, -up);
            });
            l.b.with(|x| {
                x.only(0.0, 138.0 + down, 160.0, 60.0);
                x.show(&b, 0.0, down);
            });
            chat_rows(&mut l.b);
        }
        let low = sunk(t);
        if low < 30.0 {
            let y = if (1.1..1.75).contains(&t) { mix(222.0, 150.0, (PI * cl((t - 1.12) / 0.63)).sin()) } else { 222.0 };
            if y < 222.0 {
                let mut x = Px::new(SW, SH);
                toast(&mut x, 112.0, y);
                x.clear(0.0, 192.0 + low, 160.0, 40.0);
                l.m.show(&x, 0.0, 0.0);
            }
            toaster(&mut l.m, low, t);
        }
    },
    words: |t, _, g| {
        for i in 0..4 {
            let (late, back) = ((3 - i) as f64 * 0.06, i as f64 * 0.06);
            let k = if t < 1.0 { keys(t, &[(0.25 + late, 0.0), (0.68 + late, 1.0)]) } else { keys(t, &[(7.0 + back, 1.0), (7.5 + back, 0.0)]) };
            if k < 1.0 {
                let y = g.place(i).1;
                g.with(|g| {
                    g.shift(0.0, (560.0 - y) * if t < 1.0 { k * k } else { k });
                    g.msg(i);
                });
            }
        }
    },
    actor,
    team: Some(|t, cx, l| {
        crew(t, cx, l, &Crew {
            on: 1.0,
            off: 6.4,
            trip: 1.05,
            face: [true; 3],
            go: [Go { x: 94.0, y: 478.0, s: 0.34, from: 0.35, back: 6.3 }, Go { x: 206.0, y: 474.0, s: 0.34, from: 0.42, back: 6.2 }],
            does,
            hat: |x, _, c| {
                // a napkin with checks
                shape(x, 80.0, 96.0, &[(-15.0, 0.0), (15.0, 0.0), (20.0, 24.0), (0.0, 30.0), (-20.0, 24.0)], 0xFFFFFF);
                for j in 0..5 {
                    for i in 0..5 {
                        x.rect(66.0 + i as f64 * 6.0 + (j % 2) as f64 * 3.0, 99.0 + j as f64 * 6.0, 3.0, 3.0, c);
                    }
                }
            },
            holds,
        });
    }),
    mid: Some(menu),
    // (they stand behind the toaster)
    over_team: Some(|t, _, g| {
        let low = sunk(t);
        if low < 30.0 {
            let mut x = Px::new(SW, SH);
            toaster(&mut x, low, t);
            g.full(&x);
        }
    }),
    shake: |t| jolt(t, TAP, 2.0, 9.0),
    ..USUAL
};

// ---- the kitchen
fn cloth() -> Rc<Pic> {
    pic("a09c cloth", 160, 215, (0.0, 0.0), |x| {
        // wallpaper with little flowers
        sky(x, 44, 150, &[0xF6B98A, 0xFBD3A0, 0xFFE8C0, 0xFFF3DC]);
        for i in (0..160).step_by(16) {
            let px = i as f64;
            x.rect(px, 44.0, 8.0, 100.0, 0xF9DDB4);
            for j in (48..146).step_by(14) {
                let y = (j + if i % 32 > 0 { 7 } else { 0 }) as f64;
                x.disc(px + 4.0, y, 2.0, 0xF2A06A);
                x.dot(px + 4.0, y, 0xFFD94A);
            }
        }
        for j in 51..103 {
            for i in (0..109).chain(153..160) {
                let c = if i % 16 < 8 { 0xF9DDB4 } else { [0xF9C795, 0xFBD3A0, 0xFDDDB0, 0xFFE8C0][((j - 51) / 13) as usize] };
                x.dot(i as f64, j as f64, c);
            }
        }
        window(x);
        // the tablecloth, going away from here
        for j in 150..189 {
            for i in 0..160 {
                let j = j as f64;
                let across = ((i - 80) as f64 / ((j - 120.0) / 12.0) / 2.2 + 99.0).floor() % 2.0 > 0.0;
                let down = (((j - 138.0) / 10.0).ln() * 7.0 + 90.0).floor() % 2.0 > 0.0;
                x.dot(i as f64, j, if across && down { 0xD8434E } else if across || down { 0xF19AA0 } else { 0xFFF6F0 });
            }
        }
        x.rect(0.0, 150.0, 160.0, 1.0, 0xFFFFFF);
    })
}
fn window(x: &mut Px) {
    panel(x, 106.0, 48.0, 50.0, 58.0, 0xFFFFFF);
    let mut out = Px::new(SW, SH);
    sky(&mut out, 51, 103, &[0x7FC4F0, 0xB8E2F6, 0xE9F6E0]);
    x.with(|x| {
        x.only(109.0, 51.0, 44.0, 52.0);
        x.show(&out, 0.0, 0.0);
    });
    x.disc(120.0, 64.0, 7.0, 0xFFE98A);
    x.disc(120.0, 64.0, 5.0, 0xFFF6C8);
    for i in (109..153).map(f64::from) {
        let h = 8.0 + 4.0 * (i * 0.16).sin();
        x.rect(i, 103.0 - h, 1.0, h, 0x6AB06A);
        x.dot(i, 103.0 - h, 0xA8DE8A);
    }
    x.rect(106.0, 48.0, 3.0, 58.0, 0xFFFFFF);
    x.rect(153.0, 48.0, 3.0, 58.0, 0xFFFFFF);
    x.rect(130.0, 51.0, 2.0, 52.0, 0xFFFFFF);
    x.rect(109.0, 76.0, 44.0, 2.0, 0xFFFFFF);
    x.rect(103.0, 104.0, 56.0, 3.0, 0xFFFFFF);
    x.rect(103.0, 106.0, 56.0, 1.0, 0xC9A98A);
    // curtains
    for i in 0..22 {
        let n = i as f64;
        for px in [104.0 + n * 0.45, 159.0 - n * 0.45] {
            x.rect(px, 46.0, 1.0, 56.0 - n * 1.6, if i % 5 < 2 { 0xE2606A } else { 0xF08A8A });
        }
    }
}
fn egg() -> Rc<Pic> {
    pic("a09c egg", 40, 52, (20.0, 48.0), |x| {
        for j in 0..31 {
            let u = j as f64 / 30.0;
            let w = 13.0 * (1.0 - ((u - 0.58) / if u < 0.58 { 0.6 } else { 0.46 }).powi(2)).max(0.0).sqrt();
            for i in (-r(w) as i32..r(w) as i32).map(f64::from) {
                let v = i / w * 0.6 + (u - 0.5) * 0.9;
                x.dot(i, -44.0 + j as f64, if v < -0.45 { 0xFFF3E4 } else if v < 0.35 { 0xF6D3B0 } else if v < 0.62 { 0xDDA984 } else { 0xB57E5E });
            }
        }
    })
}
fn egg_cup() -> Rc<Pic> {
    pic("a09c cup", 36, 28, (18.0, 24.0), |x| {
        shape(x, 0.0, 0.0, &[(-15.0, -18.0), (15.0, -18.0), (11.0, -7.0), (4.0, -4.0), (9.0, 0.0), (-9.0, 0.0), (-4.0, -4.0), (-11.0, -7.0)], 0x3E86DE);
        for i in (-12..12).step_by(6) {
            x.disc(i as f64 + 2.0, -13.0, 1.4, 0xFFFFFF);
        }
        x.rect(-15.0, -19.0, 30.0, 2.0, 0x9CC4F6);
    })
}
fn saucepan() -> Rc<Pic> {
    pic("a09c pan", 60, 24, (20.0, 20.0), |x| {
        x.plate_by(0.0, 0.0, &[(-14.0, 0.0), (-14.0, -10.0), (-11.0, -13.0), (11.0, -13.0), (14.0, -10.0), (14.0, 0.0)], &tones(0x8A93A8), 0.5, 0.25);
        x.rect(-15.0, -1.0, 31.0, 2.0, 0x5E6680);
        x.rect(15.0, -5.0, 16.0, 3.0, 0x3A2A20);
        x.rect(15.0, -5.0, 16.0, 1.0, 0x8A6A50);
    })
}
/// The wall, the table and what's on it.
fn table(b: &mut Px, t: f64, c: f64) {
    b.stamp(&cloth(), 0.0, 0.0);
    // butter, jam and juice: they jump when the menu comes up
    let j = if t > 1.6 && t < 2.0 { ((t - 1.6) * 16.0).sin().abs() * 6.0 * (2.0 - t) } else { 0.0 };
    shape(b, 56.0, 187.0 - j, &[(-17.0, -3.0), (17.0, -3.0), (14.0, 1.0), (-14.0, 1.0)], 0xD9DEEA);
    block(b, 45.0, 175.0 - j, 22.0, 9.0, 0xFFD85A);
    b.rect(45.0, 175.0 - j, 5.0, 9.0, 0xFFEFA8);
    block(b, 90.0, 168.0 - j, 17.0, 19.0, 0xA82A4A);
    b.rect(92.0, 170.0 - j, 3.0, 14.0, 0xE8788A);
    b.rect(89.0, 163.0 - j, 19.0, 6.0, 0xFFFFFF);
    for i in (0..19).step_by(4) {
        b.rect(89.0 + i as f64, 164.0 - j, 2.0, 4.0, 0xD8434E);
    }
    block(b, 6.0, 162.0 - j, 14.0, 25.0, 0xFFA63A);
    b.rect(6.0, 162.0 - j, 14.0, 4.0, 0xE8F2FA);
    b.rect(8.0, 166.0 - j, 2.0, 18.0, 0xFFD98A);
    b.line_by(12.0, 176.0 - j, 19.0, 152.0 - j, 0xFFFFFF, 2.0);
    hero(b, t, c);
    if t > TAP && t < TAP + 0.45 {
        let u = (t - TAP) / 0.45;
        for i in 0..8 {
            let (s, c) = (i as f64 / 8.0 * TAU + 0.2).sin_cos();
            b.line_by(EX + c * (16.0 + 14.0 * u), 140.0 + s * (9.0 + 10.0 * u), EX + c * (19.0 + 16.0 * u), 140.0 + s * (11.0 + 12.0 * u), YOLK, 2.0);
        }
    }
}
/// The egg: it sees the spoon, shakes, ducks, and is back with a saucepan on.
fn hero(b: &mut Px, t: f64, c: f64) {
    const INK: C = 0x2A1A20;
    let fear = keys(t, &[(2.5, 0.0), (2.8, 1.0), (3.7, 1.0), (3.8, 0.0)]);
    let duck = keys(t, &[(3.7, 0.0), (3.85, 1.0), (4.1, 1.0), (4.25, 0.0)]);
    let up = keys(t, &[(1.6, 0.0), (1.9, 1.0)]);
    let x = EX + fear * (t * 46.0).sin() * 1.1;
    let y = 188.0 + 26.0 * duck + 30.0 * (1.0 - up) - 2.5 * bump(t, 4.2, 4.5);
    let mut l = Px::new(SW, SH);
    l.stamp(&egg(), x, y);
    let peep = keys(t, &[(2.2, 0.0), (2.4, 1.0), (6.0, 1.0), (6.2, 0.0)]);
    let (ey, fine) = (y - 27.0 - peep, t > TAP + 0.15);
    // (it blinks while it waits)
    let shut = c - t > 0.5 && t < ASK && (c - t) % 2.9 < 0.16;
    for q in [-5.0, 5.0] {
        if fine {
            l.line(EX + q - 2.0, ey, EX + q, ey - 2.0, INK);
            l.line(EX + q, ey - 2.0, EX + q + 2.0, ey, INK);
        } else if shut {
            l.rect(x + q - 2.0, ey, 4.0, 1.0, INK);
        } else {
            l.oval(x + q, ey, 2.0 + fear * 0.9, 2.6 + fear * 0.6, 0xFFFFFF);
            l.rect(x + q - 1.0 + peep, ey - 1.0 - peep, 2.0, 2.0, INK);
        }
    }
    if fear > 0.3 {
        for i in 0..5 {
            l.dot(x - 3.0 + i as f64 * 1.5, y - 20.0 + (i % 2) as f64, INK);
        }
    } else if fine {
        l.line(EX - 3.0, y - 21.0, EX, y - 19.0, INK);
        l.line(EX, y - 19.0, EX + 3.0, y - 21.0, INK);
    } else {
        l.rect(EX - 1.0, y - 20.0, 3.0, 1.0, INK);
    }
    if fear > 0.0 {
        for i in 0..4 {
            let u = (t * 1.6 + i as f64 / 4.0) % 1.0;
            l.rect(EX + if i % 2 > 0 { 1.0 } else { -1.0 } * (13.0 + u * 7.0), y - 36.0 + u * u * 16.0, 2.0, 3.0, 0x7FC8F8);
        }
    }
    if t > 4.08 {
        l.stamp(&saucepan(), EX + 2.0 * super::a04::swing(t, TAP, 7.0, 60.0), y - 33.0);
    }
    l.clear(0.0, 181.0, 160.0, 60.0);
    b.show(&l, 0.0, 0.0);
    b.stamp(&egg_cup(), EX, 189.0);
}
/// How far down the toaster still is.
fn sunk(t: f64) -> f64 {
    keys(t, &[(0.1, 30.0), (0.45, 0.0), (7.45, 0.0), (7.85, 30.0)])
}
/// It stands in front of the text box, `low` squares lower than it will.
fn toaster(m: &mut Px, low: f64, t: f64) {
    let y = 190.0 + low;
    m.plate_by(80.0, r(y), &[(-78.0, 0.0), (78.0, 0.0), (80.0, 6.0), (80.0, 30.0), (-80.0, 30.0), (-80.0, 6.0)], &tones(0xA9B3C8), 0.5, 0.3);
    m.rect(10.0, y + 2.0, 126.0, 4.0, 0x1B1D27);
    m.rect(10.0, y + 2.0, 126.0, 1.0, 0x5E6680);
    if t > 0.7 && t < 1.2 {
        for i in (10..136).step_by(2) {
            dith(m, i as f64, r(y + 4.0), 0xFF8A3A, 0.8);
        }
    }
    m.rect(4.0, y + 9.0, 152.0, 1.0, 0xE9EEF8);
    for i in 0..7 {
        m.disc(28.0 + i as f64 * 4.0, y + 17.0, 1.0, 0x5E6680);
    }
    let lever = keys(t, &[(0.6, 0.0), (0.75, 9.0), (1.12, 9.0), (1.2, 0.0)]);
    m.rect(146.0, y + 4.0, 3.0, 16.0, 0x3A3F50);
    panel(m, 142.0, y + 4.0 + lever, 11.0, 5.0, 0x23252D);
    m.disc(118.0, y + 16.0, 4.5, 0x23252D);
    let (s, c) = (if t < 1.2 { t * 4.0 } else { 4.8f64 }).sin_cos();
    m.line(118.0, y + 16.0, 118.0 + 3.0 * c, y + 16.0 + 3.0 * s, 0xFFFFFF);
}
fn toast(x: &mut Px, px: f64, y: f64) {
    shape(x, px, y, &[(-12.0, 0.0), (-12.0, -15.0), (-15.0, -19.0), (-12.0, -25.0), (-5.0, -27.0), (5.0, -27.0), (12.0, -25.0), (15.0, -19.0), (12.0, -15.0), (12.0, 0.0)], 0xC98A4B);
    shape(x, px, y, &[(-9.0, -2.0), (-9.0, -15.0), (-12.0, -19.0), (-10.0, -23.0), (10.0, -23.0), (12.0, -19.0), (9.0, -15.0), (9.0, -2.0)], 0xEDC07E);
    for (a, w) in [(-19.0, 14.0), (-15.0, 10.0), (-11.0, 12.0), (-7.0, 8.0)] {
        x.rect(px - 7.0, y + a, w, 1.0, 0x9A5E2C);
    }
}

// ---- the menu
fn menu(t: f64, cx: &Cx, g: &mut G) {
    let k = if t < 1.1 { 1.0 } else { keys(t, &[(1.12, 1.0), (1.5, -0.05), (1.68, 0.0), (6.35, 0.0), (6.8, 1.05)]) };
    if k >= 1.0 {
        return;
    }
    g.only(0.0, -99.0, 448.0, 629.0);
    g.shift(150.0, 138.0 + 418.0 * k);
    g.turn(-0.012 + 0.05 * (t * 9.0).sin() * (-(t - 1.5).max(0.0) * 4.0).exp());
    g.shift(-150.0, 0.0);
    g.round(20.0, 0.0, 264.0, 300.0, 8.0, Some(0x8E3A46), None);
    g.round(25.0, 5.0, 254.0, 290.0, 5.0, Some(0xFFF8E6), Some((0xD9A24A, 2.0)));
    g.text("Today's Specials", 152.0, 38.0, true, 23.0, 0x8E2A3A, Al::Mid);
    g.rect(62.0, 50.0, 180.0, 2.0, 0xD9A24A);
    let l = parts(&cx.said);
    let foot = if cx.said.btn.is_empty() { 283.0 } else { 211.0 };
    dishes(g, &l, 63.0, foot);
    row(g, 140.0, 232.0, 228.0, 0x5A4A44, cx.press(t, ASK, ASK + 0.3), k < 0.1);
}
/// The parts of the briefing: up to four are the courses of a meal, more than that is a plain list.
fn dishes(g: &mut G, l: &[&str], top: f64, foot: f64) {
    let names: &[&str] = match l.len() {
        1 => &["Main Course"],
        2 => &["Starter", "Main Course"],
        3 => &["Starter", "Main Course", "On The Side"],
        4 => &["Starter", "Main Course", "On The Side", "For Afters"],
        _ => &[],
    };
    let room = foot - top - 20.0 * names.len() as f64;
    let Some(told) = told(g, l, (236.0, room), (11.0, 20.0), true).filter(|_| !names.is_empty()) else {
        told_some(g, l, (236.0, foot - top), (10.0, 20.0)).draw(g, (34.0, top, 236.0, foot - top), Al::Mid, 0x2A2540);
        return;
    };
    let tall = told.tall() + 20.0 * names.len() as f64;
    let gap = ((foot - top - tall) / (names.len() as f64 - 1.0).max(1.0)).min(9.3);
    let mut y = top + (foot - top - tall - gap * (names.len() as f64 - 1.0)) / 2.0;
    for (name, l) in names.iter().zip(&told.l) {
        g.text(name, 152.0, y + 15.0, true, 13.0, 0xA07A4A, Al::Mid);
        y += 20.0;
        for l in l {
            g.text(l, 152.0, y + told.size * 0.86, true, told.size, 0x2A2540, Al::Mid);
            y += told.step;
        }
        y += gap;
    }
}

// ---- everybody
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let at = |t: f64, y: f64| (t, 356.0, y, 0.54);
    let p = trip(t, cx, 0.45, &[at(1.3, 212.0), at(TAP - 0.35, 212.0), at(TAP - 0.1, 202.0), at(TAP + 0.05, 216.0), at(TAP + 0.4, 210.0), at(6.5, 210.0)], 7.6);
    let mut e = EYES;
    see(&mut e, p, (170.0, 300.0), keys(t, &[(1.4, 0.0), (1.6, 1.0), (2.1, 1.0), (2.3, 0.0)]) * 0.7);
    see(&mut e, p, (356.0, 440.0), keys(t, &[(2.3, 0.0), (2.5, 1.0), (5.6, 1.0), (5.7, 0.0)]));
    gasp(&mut e, bump(t, 4.1, 4.75));
    e.blink(t, 1.9);
    e.blink(t, 3.4);
    idle(&mut e, t, cx, 4.88, 1.6);
    if t > TAP && t < TAP + 0.42 {
        e.strain = 1.0;
    }
    e.joyful(t, 6.15, 6.7, 4.0);
    // (it hums right through the spoon)
    e.x += 9.0 * super::a04::swing(t, TAP, 5.0, 44.0);
    let w = dressed(t, 1.15, 6.5, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        don(x, &e, w, |x| {
            // a dressing gown
            shape(x, 80.0, 96.0, &[(-12.0, 0.0), (12.0, 0.0), (24.0, 9.0), (28.0, 34.0), (-28.0, 34.0), (-24.0, 9.0)], 0x7A5AC0);
            shape(x, 80.0, 96.0, &[(-9.0, 0.0), (9.0, 0.0), (0.0, 20.0)], 0xF2E6FF);
            for q in [-10.0, 10.0] {
                x.line_by(80.0 + q, 96.0, 80.0, 118.0, 0xC6A6FF, 3.0);
            }
        });
        dark_face(x, &e, w, SHADE);
    }));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| {
            // and curlers
            for (a, b) in [(-21.0, -13.0), (-13.0, -21.0), (0.0, -25.0), (13.0, -21.0), (21.0, -13.0)] {
                shape(x, 80.0 + a, 80.0 + b, &[(-6.0, -5.0), (6.0, -5.0), (6.0, 5.0), (-6.0, 5.0)], 0xF2A0C0);
                for q in [-3.0, 0.0, 3.0] {
                    x.rect(80.0 + a + q, 75.0 + b, 1.0, 10.0, 0xB8507A);
                }
                x.rect(73.0 + a, 79.0 + b, 14.0, 1.0, 0xFFFFFF);
            }
            x.rect(57.0, 68.0, 46.0, 3.0, 0x7E4A2A);
        });
        let s = dressed(t, 2.15, 6.4, 0);
        if s > 0.0 {
            thinned(x, s, |x| spoon(x, t));
        }
    }));
    a
}
/// The spoon: it's bent once it has met the saucepan.
fn spoon(x: &mut Px, t: f64) {
    let swung = keys(t, &[(TAP - 0.4, 0.0), (TAP - 0.12, -0.5), (TAP, 0.62), (TAP + 0.3, 0.35)]);
    let bent = t > TAP;
    x.with(|x| {
        x.shift(110.0, 92.0);
        x.turn(0.5 + swung * 1.1);
        for i in 0..30 {
            let n = i as f64;
            let c = if bent && i > 15 { (n - 15.0) * 0.55 } else { 0.0 };
            x.rect(-1.0 + c, n - 4.0, 3.0, 1.0, STEEL);
            x.dot(-1.0 + c, n - 4.0, 0xFFFFFF);
        }
        let c = if bent { 8.0 } else { 0.0 };
        x.oval(c, 31.0, 6.0, 8.0, 0x8A93A8);
        x.oval(c - 0.6, 30.4, 5.0, 7.0, 0xD9DEEA);
        x.oval(c - 1.5, 28.0, 2.0, 3.0, 0xFFFFFF);
    });
    hand(x, 110.0, 92.0, SKIN);
}
/// Two have breakfast behind the toaster, the rest wait with a knife and fork. All of them jump when the spoon comes down.
fn does(q: &mut Actor, i: usize, k: f64, t: f64, _: f64) {
    let p = Spot { x: q.x, y: q.y, s: q.s };
    let jump = bump(t, TAP, TAP + 0.6);
    if i < 2 {
        see(&mut q.e, p, (355.0, 440.0), k * keys(t, &[(2.4, 0.0), (2.7, 1.0), (6.0, 1.0), (6.2, 0.0)]));
        if i == 1 {
            q.e.open *= 1.0 - 0.5 * keys(t, &[(3.0, 0.0), (3.1, 1.0), (3.3, 1.0), (3.4, 0.0)]);
        }
    } else {
        q.e.y -= 3.0 * (t * 5.0 + i as f64).sin().abs() * dressed(t, 1.9, 3.4, 0);
    }
    gasp(&mut q.e, jump);
    q.e.joyful(t, 6.0, if i < 2 { 6.5 } else { 6.6 }, 5.0);
}
fn holds(x: &mut Px, h: &Hold) {
    let t = h.t;
    match h.i {
        0 => {
            let s = if t > 2.0 && t < 5.0 { 3.0 * (t * 4.0).sin() } else { 0.0 };
            block(x, 46.0, 92.0 + s, 15.0, 17.0, 0xFFA63A);
            x.rect(46.0, 92.0 + s, 15.0, 3.0, 0xE8F2FA);
            hand(x, 60.0, 102.0 + s, SKIN);
        }
        1 => {
            toast(x, 108.0, 112.0);
            if t > 3.2 {
                // (a bite out of it, and jam all over)
                for (a, b) in [(96.0, 87.0), (99.0, 90.0), (94.0, 93.0)] {
                    x.disc(a, b, 4.0, BLACK);
                }
                x.clear(92.0, 84.0, 9.0, 12.0);
                x.rect(72.0, 100.0, 9.0, 3.0, 0xC8324A);
            }
            hand(x, 100.0, 108.0, SKIN);
        }
        i => {
            let s = 5.0 * (t * 10.0 + i as f64).sin() * dressed(t, 1.9, 3.4, 0);
            for (px, y) in [(49.0, 98.0 - s), (111.0, 98.0 + s)] {
                x.rect(px - 1.0, y - 12.0, 3.0, 24.0, STEEL);
                x.rect(px - 1.0, y - 12.0, 1.0, 24.0, 0xFFFFFF);
                if px < 80.0 {
                    for a in [-3.0, 0.0, 3.0] {
                        x.rect(px - 1.0 + a, y - 22.0, 2.0, 9.0, STEEL);
                    }
                    x.rect(px - 4.0, y - 14.0, 9.0, 3.0, STEEL);
                } else {
                    shape(x, px, y - 12.0, &[(-2.0, 0.0), (-2.0, -13.0), (3.0, -9.0), (3.0, 0.0)], STEEL);
                }
                hand(x, px, y + 4.0, SKIN);
            }
        }
    }
}
