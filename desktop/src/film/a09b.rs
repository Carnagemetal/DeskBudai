//! The Milk Round: the morning briefing. A milk float hums by at dawn and takes the messages along. It leaves three bottles on
//! the garden wall, and the day is on their labels. A cat drinks the last one.
//! (What some of the other announcements share is at the end.)

use super::a04::{idle, swing};
use super::a09::{buttons, path, tune};
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::GOLD;
use std::rc::Rc;

const ASK: f64 = 4.7;
/// Where the bottles stand, and when each of them is thrown.
const STAND: [f64; 3] = [27.0, 80.0, 133.0];
const THROWN: [f64; 3] = [1.5, 1.22, 0.95];

pub const SCENE: Scene = Scene {
    id: "A9B",
    name: "The Milk Round",
    when: When::Briefing,
    len: |_| 8.4,
    wait: Some((4.62, 4.68)),
    read: 2.0,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(250.0, 110.0, 150.0, 1500.0, 0.09, Square)];
        for a in THROWN.map(|a| a * 1000.0) {
            l.extend([(a, 500.0, 1100.0, 300.0, 0.07, Hiss), (a + 420.0, 2100.0, 2050.0, 90.0, 0.13, Sine), (a + 470.0, 2700.0, 2650.0, 70.0, 0.08, Sine)]);
        }
        l.extend(tune(2.15, &[784.0, 988.0, 1175.0], 0.09, 110.0, Square));
        l.extend(pop(ASK));
        l.extend((0..6).map(f64::from).map(|i| (5350.0 + i * 110.0, 260.0 + i * 40.0, 320.0 + i * 40.0, 60.0, 0.08, Square)));
        l.extend([(6050.0, 420.0, 415.0, 130.0, 0.16, Square), (6220.0, 420.0, 415.0, 230.0, 0.16, Square), (6300.0, 700.0, 900.0, 160.0, 0.09, Sine), (6450.0, 150.0, 100.0, 900.0, 0.08, Square)]);
        l
    },
    sample: || Said::new("Monday", "Dentist 10:30\nRain By Noon\n2 Jobs Due", &["Read It To Me", "Later"], false),
    paint,
    words: |t, _, g| {
        let x = van(t) * CP;
        let back = keys(t, &[(7.15, 0.0), (7.7, 1.0)]);
        for i in 0..4 {
            let late = i as f64 * 0.07;
            let k = keys(t, &[(0.4 + late, 0.0), (1.0 + late, 1.0)]);
            if t < 1.4 {
                // (into the back of the float)
                let y = g.place(i).1;
                g.with(|g| {
                    g.alpha(1.15 - k);
                    g.shift(mix(0.0, x + 90.0, k), mix(0.0, 235.0 - y * 0.1, k));
                    g.scale(1.0 - 0.9 * k, 1.0 - 0.9 * k);
                    g.msg(i);
                });
            }
            g.with(|g| {
                g.alpha(back);
                g.msg(i);
            });
        }
    },
    actor,
    team: Some(|t, cx, l| {
        crew(t, cx, l, &Crew {
            on: 0.6,
            off: 6.6,
            trip: 0.95,
            face: [true, true, false],
            go: [Go { x: 405f64.min((van(t) + 42.0) * CP), y: 214.0, s: 0.32, from: 0.35, back: 6.25 }, Go { x: 300.0, y: 204.0, s: 0.3, from: 1.5, back: 6.35 }],
            does,
            hat: |x, i, c| if i == 1 { nightcap(x, c) } else { cap(x, c) },
            holds,
        });
    }),
    mid: Some(labels),
    ..USUAL
};

/// Where the float is: its cab, in squares.
fn van(t: f64) -> f64 {
    keys(t, &[(0.2, 196.0), (1.95, 28.0), (6.3, 28.0), (7.35, -70.0)])
}
fn driving(t: f64) -> bool {
    !(1.9..=6.3).contains(&t)
}

// ---- what there is
fn street() -> Rc<Pic> {
    pic("a09b street", 160, 215, (0.0, 0.0), |x| {
        sky(x, 44, 84, &[0x38508A, 0x7A74A8, 0xC48BA4, 0xF2AE90, 0xFFD9A0]);
        x.glow(112.0, 80.0, 40, 0xFFF1B8, 0.8);
        for n in 0..5 {
            house(x, n);
        }
        // the road
        x.rect(0.0, 92.0, 160.0, 3.0, 0xC9C0C8);
        x.rect(0.0, 94.0, 160.0, 1.0, 0x8A8294);
        x.rect(0.0, 95.0, 160.0, 16.0, 0x5A5868);
        for i in (0..160).step_by(20) {
            x.rect(i as f64, 100.0, 10.0, 1.0, 0xD9D3C0);
        }
        for i in (0..90).map(f64::from) {
            x.dot(rnd(i) * 160.0, 96.0 + rnd(i + 9.0) * 13.0, 0x6E6C7C);
        }
        // the hedge, with roses in it
        x.rect(0.0, 109.0, 160.0, 44.0, 0x2A5A3E);
        for i in 0..620 {
            let n = i as f64;
            x.rect(rnd(n) * 160.0, 107.0 + rnd(n + 700.0) * 44.0, 2.0, 1.0, [0x1E4630, 0x3A7A4C, 0x4F9A5A, 0x2A5A3E][i % 4]);
        }
        for i in (0..22).map(f64::from) {
            x.oval(i * 7.6, 109.0 + 2.0 * rnd(i), 4.5, 3.0, 0x3A7A4C);
        }
        for i in (0..14).map(f64::from) {
            let (px, y) = (rnd(i + 3.0) * 156.0, 112.0 + rnd(i + 33.0) * 32.0);
            x.disc(px, y, 1.6, 0xF2A7BE);
            x.dot(px, y, 0xFFFFFF);
        }
        // the wall
        x.rect(0.0, 153.0, 160.0, 36.0, 0xA85A48);
        for j in 0..6 {
            for i in -1..12 {
                let (i, j, odd) = (i as f64, j as f64, (j % 2) as f64);
                panel(x, i * 15.0 + odd * 7.0, 154.0 + j * 6.0, 14.0, 5.0, blend(0xB5614E, 0x7E3E38, rnd(i * 5.0 + j) * 0.7));
            }
        }
        x.rect(0.0, 150.0, 160.0, 4.0, 0xD9CDB8);
        x.rect(0.0, 150.0, 160.0, 1.0, 0xFFF6E0);
        x.rect(0.0, 153.0, 160.0, 1.0, 0x7E7060);
        for i in (20..160).step_by(32) {
            x.rect(i as f64, 150.0, 1.0, 4.0, 0xA89C88);
        }
    })
}
fn house(x: &mut Px, n: usize) {
    let px = n as f64 * 34.0 - 6.0;
    block(x, px, 64.0, 34.0, 30.0, [0xB5614E, 0xC98A5A, 0x8E6A8A, 0xB5614E, 0x6F8A8E][n]);
    shape(x, px, 64.0, &[(-1.0, 0.0), (4.0, -9.0), (30.0, -9.0), (35.0, 0.0)], 0x4A4560);
    panel(x, px + 24.0, 48.0, 6.0, 9.0, 0x8E4A40);
    x.rect(px + 25.0, 46.0, 4.0, 2.0, 0xD98A6A);
    for q in [5, 20] {
        let wx = px + q as f64;
        panel(x, wx - 1.0, 68.0, 10.0, 10.0, 0xF1E6D0);
        x.rect(wx, 69.0, 8.0, 8.0, if (n * 2 + q) % 3 > 0 { 0x4B5A86 } else { 0xFFDF8A });
        x.rect(wx + 4.0, 69.0, 1.0, 8.0, 0xF1E6D0);
        x.rect(wx, 73.0, 8.0, 1.0, 0xF1E6D0);
    }
    panel(x, px + 13.0, 80.0, 9.0, 14.0, [0x2F6E72, 0x7A2233, 0xC9921A, 0x3E5AA8, 0x2F6E3A][n]);
}
/// The float. Its cab faces left, with its middle at nought; the crates are on the right.
fn float() -> Rc<Pic> {
    pic("a09b float", 104, 60, (30.0, 52.0), |x| {
        x.rect(16.0, -34.0, 54.0, 3.0, 0x2F6FC0);
        for i in (0..54).step_by(3) {
            x.rect(16.0 + i as f64, -34.0, 3.0, 5.0, if i % 6 == 0 { 0xFFFFFF } else { 0x3E86DE });
        }
        x.rect(16.0, -35.0, 54.0, 1.0, 0x9CC4F6);
        for q in [17.0, 68.0] {
            x.rect(q, -30.0, 2.0, 20.0, 0xC6CDE6);
        }
        for i in 0..3 {
            let i = i as f64 * 16.0;
            panel(x, 20.0 + i, -17.0, 15.0, 7.0, 0xD9A066);
            for j in 0..4 {
                x.rect(22.0 + i + j as f64 * 3.0, -21.0, 2.0, 5.0, 0xFFFFFF);
                x.rect(22.0 + i + j as f64 * 3.0, -22.0, 2.0, 1.0, if j % 2 > 0 { 0xE2483D } else { 0xC6CDE6 });
            }
        }
        block(x, 14.0, -11.0, 57.0, 8.0, 0xF2F5FA);
        x.rect(14.0, -5.0, 57.0, 2.0, 0x3E86DE);
        shape(x, 0.0, 0.0, &[(-17.0, -17.0), (14.0, -17.0), (14.0, -3.0), (-21.0, -3.0), (-21.0, -11.0)], 0xF2F5FA);
        x.rect(-20.0, -6.0, 34.0, 2.0, 0x3E86DE);
        x.rect(-19.0, -34.0, 2.0, 18.0, 0xC6CDE6);
        x.rect(-18.0, -33.0, 1.0, 16.0, 0xFFFFFF);
        panel(x, 12.0, -28.0, 4.0, 12.0, 0x2F6FC0);
        x.disc(-19.0, -10.0, 2.4, GOLD);
        x.dot(-20.0, -11.0, 0xFFFFFF);
        x.rect(-23.0, -4.0, 95.0, 3.0, 0x4A5068);
        x.words("MILK", -3.0, -14.0, 1.0, 0x2F6FC0, None, flat);
    })
}
fn bottle() -> Rc<Pic> {
    pic("a09b bottle", 48, 58, (24.0, 56.0), |x| {
        let l = [(-6.0, -55.0), (6.0, -55.0), (7.0, -50.0), (7.0, -46.0), (18.0, -38.0), (20.0, -34.0), (20.0, -3.0), (17.0, 0.0), (-17.0, 0.0), (-20.0, -3.0), (-20.0, -34.0), (-18.0, -38.0), (-7.0, -46.0), (-7.0, -50.0)];
        shape(x, 0.0, 0.0, &l, 0xE9EEF8);
        x.rect(-6.0, -55.0, 12.0, 4.0, 0xE2483D);
        x.rect(-5.0, -55.0, 4.0, 2.0, 0xFF9A8A);
        x.rect(-17.0, -37.0, 2.0, 5.0, 0xFFFFFF);
    })
}
fn cat() -> Rc<Pic> {
    pic("a09b cat", 44, 40, (22.0, 30.0), |x| {
        for q in [-1.0, 1.0] {
            shape(x, q * 9.0, -17.0, &[(-5.0, 4.0), (q * 3.0, -8.0), (5.0, 4.0)], 0x4A4458);
        }
        shape(x, 0.0, 0.0, &[(-15.0, -12.0), (-10.0, -18.0), (10.0, -18.0), (15.0, -12.0), (15.0, 0.0), (9.0, 7.0), (-9.0, 7.0), (-15.0, 0.0)], 0x4A4458);
        for q in [-1.0, 1.0] {
            shape(x, q * 8.0, 0.0, &[(-4.0, 0.0), (4.0, 0.0), (5.0, 6.0), (-5.0, 6.0)], 0x6A6280);
        }
        x.rect(-2.0, -2.0, 4.0, 2.0, 0xF2A7BE);
        for q in [-1.0, 1.0] {
            for j in [0.0, 3.0] {
                x.line(q * 8.0, -1.0 + j, q * 17.0, -2.0 + j * 1.5, 0xC6BED6);
            }
        }
    })
}

fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.1, 0.0), (0.7, 1.0), (7.1, 1.0), (7.7, 0.0)]);
    if on <= 0.0 {
        return;
    }
    l.b.stamp(&street(), 0.0, 0.0);
    let x = van(t);
    l.b.stamp(&float(), x, 106.0 - if driving(t) { (t * 17.0).sin().abs() * 0.9 } else { 0.0 });
    let (s, c) = (x * 0.2).sin_cos();
    for q in [-12.0, 24.0, 56.0] {
        l.b.disc(x + q, 104.0, 5.0, 0x1B1D27);
        l.b.disc(x + q, 104.0, 3.0, 0xC6CDE6);
        l.b.line(x + q, 104.0, x + q + 3.0 * c, 104.0 + 3.0 * s, 0x4A5068);
    }
    // it hoots at the cat
    if t > 5.95 && t < 6.5 {
        for i in 0..3 {
            let rad = 4.0 + i as f64 * 5.0 + (t - 5.95) * 3.0 % 1.0 * 4.0;
            l.b.ring(x - 20.0, 95.0, rad, 0xFFE08A);
        }
    }
    let up = keys(t, &[(4.95, 0.0), (5.3, 1.0), (6.35, 1.0), (6.65, 0.0)]);
    if up > 0.0 {
        behind_wall(&mut l.b, t, 101.0 + 26.0 * (1.0 - up));
    }
    bottles(&mut l.m, t, x, up);
    chat_rows(&mut l.b);
    chat_rows(&mut l.m);
    l.b.thin(on);
    l.m.thin(on);
}
/// The cat, looking over the hedge. It's caught at 6.05.
fn behind_wall(b: &mut Px, t: f64, y: f64) {
    let mut l = Px::new(SW, SH);
    l.stamp(&cat(), 133.0, y);
    let caught = t > 6.05;
    for q in [126.0, 140.0] {
        if caught {
            l.rect(q - 3.0, y - 9.0, 6.0, 6.0, 0xFFE98A);
            l.rect(q - 1.0, y - 8.0, 2.0, 4.0, 0x1A1016);
        } else {
            l.rect(q - 3.0, y - 6.0, 6.0, 1.0, 0x1A1016);
            l.dot(q - 3.0, y - 7.0, 0x1A1016);
        }
    }
    if caught {
        // (milk all round its mouth)
        l.rect(127.0, y + 1.0, 12.0, 2.0, 0xFFFFFF);
        l.rect(126.0, y, 2.0, 2.0, 0xFFFFFF);
        l.rect(138.0, y, 2.0, 2.0, 0xFFFFFF);
    }
    l.clear(0.0, 109.0, 160.0, 99.0);
    b.show(&l, 0.0, 0.0);
}
fn bottles(m: &mut Px, t: f64, x: f64, cat: f64) {
    let gone = keys(t, &[(5.35, 0.0), (6.1, 1.0)]);
    for (i, (to, a)) in STAND.into_iter().zip(THROWN).enumerate() {
        if t < a {
            continue;
        }
        let u = keys(t, &[(a, 0.0), (a + 0.42, 1.0)]);
        let y = mix(92.0, 150.0, u) - 26.0 * (PI * u).sin();
        let px = mix(x + 44.0, to, u) + 2.0 * swing(t, a + 0.42, 9.0, 40.0);
        m.with(|m| {
            m.shift(r(px), r(y));
            m.scale(mix(0.35, 1.0, u), mix(0.35, 1.0, u));
            m.show(&bottle().px, -24.0, -56.0);
            // (what the cat has had out of the last one)
            let mut y = -48.0;
            while i == 2 && gone > 0.0 && y < -48.0 + 44.0 * gone {
                let half = if y < -46.0 { 4.0 } else if y < -38.0 { 4.0 + (y + 46.0) * 1.4 } else { 17.0 };
                for q in (-17..17).map(f64::from).filter(|q| q.abs() <= half) {
                    m.dot(q, y, if q < -14.0 { 0xC8DDEA } else { 0x8FA9BC });
                }
                y += 1.0;
            }
        });
        if i == 2 && cat > 0.5 && t < 6.15 {
            m.line_by(131.0, 106.0, 133.0, 118f64.min(96.0 + 30.0 * cat), 0xFF6B8B, 2.0);
        }
    }
    if t > 1.9 && t < 2.6 {
        for q in STAND {
            m.spark(q + 16.0, 102.0, r(2.0 * bump(t, 1.9, 2.6)), 0xFFFFFF);
        }
    }
}

// ---- the day, on the labels
const LABEL: (f64, f64) = (106.0, 82.0);
/// `more`: how much taller it is than usual.
fn label(g: &mut G, x: f64, w: f64, more: f64, title: &str) {
    g.round(x, 329.0 - more, w, LABEL.1 + more, 5.0, Some(0xF7F0DC), Some((0xB9AD90, 1.5)));
    g.text(&crate::chat::fit(title, 12.5, w as f32 - 16.0), x + w / 2.0, 348.0 - more, true, 12.5, 0x7A6A90, Al::Mid);
}
/// One part on each bottle if they're short enough; if not, one long label goes round all three.
fn labels(t: f64, cx: &Cx, g: &mut G) {
    let on = keys(t, &[(7.05, 1.0), (7.3, 0.0)]);
    let l = parts(&cx.said);
    let each: Option<Vec<Told>> = (l.len() <= 3).then(|| l.iter().map(|p| told(g, &[p], (96.0, 54.0), (14.0, 22.0), false)).collect::<Option<_>>()).flatten();
    let there = |i: usize| ease((t - THROWN[i] - 0.34) / 0.18) * on;
    match each {
        Some(each) => {
            let (first, titles): (usize, &[&str]) = match l.len() {
                1 => (1, &[&cx.said.head]),
                2 => (0, &["First Up", "And Finally"]),
                _ => (0, &["First Up", "Then", "And Finally"]),
            };
            for (n, (told, title)) in each.iter().zip(titles).enumerate() {
                let x = STAND[first + n] * CP - 53.0;
                g.with(|g| {
                    g.alpha(there(first + n));
                    label(g, x, LABEL.0, 0.0, title);
                    told.draw(g, (x + 5.0, 353.0, 96.0, 54.0), Al::Mid, 0x2A2540);
                });
            }
        }
        None => g.with(|g| {
            g.alpha(there(0));
            let (x, w) = (STAND[0] * CP - 53.0, (STAND[2] - STAND[0]) * CP + 106.0);
            // (a lot of news goes further up the bottles)
            let more = if told(g, &l, (w - 20.0, 56.0), (15.0, 24.0), true).is_some() { 0.0 } else { 54.0 };
            label(g, x, w, more, &cx.said.head);
            columns(g, &l, (x + 10.0, 352.0 - more, w - 20.0, 56.0 + more), (10.0, 24.0), 0x2A2540);
        }),
    }
    let k = ease((t - 1.7) / 0.25).min(on);
    if k > 0.0 {
        g.with(|g| {
            g.alpha(k);
            row(g, 215.0, 458.0, 400.0, 0x33303F, cx.press(t, ASK, ASK + 0.3), k > 0.9);
        });
    }
}

// ---- everybody
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (h, x) = (cx.home, van(t) * CP);
    let rattle = if driving(t) { (t * 17.0).sin().abs() * 2.0 } else { 0.0 };
    let k = keys(t, &[(0.3, 0.0), (1.15, 1.0)]);
    let (down, across) = (keys(t, &[(6.6, 0.0), (7.85, 1.0)]), keys(t, &[(6.45, 0.0), (7.45, 1.0)]));
    let p = Spot {
        x: if t > 6.3 { mix(78.0, h.x, across) } else { mix(h.x, 400f64.min(x - 2.0), k) },
        y: mix(mix(h.y, 228.0 - rattle, k), h.y, down),
        s: mix(mix(h.s, 0.4, k), h.s, down),
    };
    let mut e = EYES;
    e.x -= 9.0 * keys(t, &[(1.0, 0.0), (1.2, 1.0), (1.8, 1.0), (2.1, 0.0)]);
    see(&mut e, p, (240.0, 380.0), keys(t, &[(2.1, 0.0), (2.4, 1.0), (4.4, 1.0), (4.6, 0.0)]) * 0.8);
    see(&mut e, p, (370.0, 270.0), keys(t, &[(5.35, 0.0), (5.55, 1.0), (6.45, 1.0), (6.7, 0.0)]));
    gasp(&mut e, keys(t, &[(5.55, 0.0), (5.7, 1.0), (6.0, 1.0), (6.2, 0.0)]));
    e.blink(t, 2.5);
    e.blink(t, 4.1);
    idle(&mut e, t, cx, 4.68, 1.2);
    e.joyful(t, 2.9, 3.7, 4.0);
    e.joyful(t, 7.3, 7.9, 4.0);
    let w = dressed(t, 0.75, 6.55, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| dark_face(x, &e, w, SHADE)));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| {
            shape(x, 80.0, 62.0, &[(-22.0, 0.0), (-24.0, -10.0), (-14.0, -15.0), (14.0, -15.0), (24.0, -10.0), (22.0, 0.0)], 0xF2F5FA);
            x.rect(57.0, 59.0, 46.0, 4.0, 0x2F6FC0);
            x.rect(57.0, 59.0, 46.0, 1.0, 0x7FB0F0);
            x.disc(80.0, 55.0, 3.0, GOLD);
            shape(x, 80.0, 63.0, &[(-22.0, 0.0), (14.0, 0.0), (10.0, 4.0), (-28.0, 4.0)], 0x23252D);
        });
    }));
    a
}
/// The first throws the bottles from the back of the float, the second has only just got up, and the rest have a glass of milk.
fn does(q: &mut Actor, i: usize, k: f64, t: f64, _: f64) {
    let p = Spot { x: q.x, y: q.y, s: q.s };
    match i {
        0 => {
            see(&mut q.e, p, (p.x + 100.0, 400.0), k * keys(t, &[(0.9, 0.0), (1.1, 1.0), (2.0, 1.0), (2.2, 0.0)]));
            see(&mut q.e, p, (370.0, 270.0), k * keys(t, &[(5.3, 0.0), (5.6, 1.0), (6.2, 1.0), (6.3, 0.0)]));
            q.e.y -= 8.0 * k * THROWN.iter().map(|b| bump(t, b - 0.15, b + 0.15)).sum::<f64>();
            q.e.joyful(t, 2.2, 3.0, 5.0);
        }
        1 => {
            q.e.open *= keys(t, &[(1.9, 0.35), (3.2, 0.35), (3.6, 1.0)]);
            q.e.joyful(t, 3.7, 4.6, 4.0);
            see(&mut q.e, p, (370.0, 280.0), k * keys(t, &[(5.2, 0.0), (5.4, 1.0), (6.2, 1.0), (6.4, 0.0)]));
        }
        _ => {
            let late = i as f64 * 0.2;
            q.e.joyful(t, 3.4 + late, 4.4 + late, 4.0);
        }
    }
}
fn cap(x: &mut Px, c: C) {
    shape(x, 80.0, 62.0, &[(-19.0, 0.0), (-17.0, -9.0), (17.0, -9.0), (19.0, 0.0)], 0xF2F5FA);
    x.rect(60.0, 60.0, 40.0, 3.0, c);
    shape(x, 80.0, 64.0, &[(-15.0, 0.0), (15.0, 0.0), (12.0, 3.0), (-12.0, 3.0)], 0x23252D);
}
fn nightcap(x: &mut Px, c: C) {
    for i in 0..20 {
        let n = i as f64;
        x.oval(80.0 + n * 1.7, 62.0 - 15.0 * (n / 19.0 * 2.4).sin() + n * 0.7, 13.0 - n * 0.5, 8.0 - n * 0.25, if i / 3 % 2 > 0 { 0xFFFFFF } else { c });
    }
    x.disc(115.0, 72.0, 5.0, 0xFFFFFF);
    block(x, 60.0, 62.0, 41.0, 6.0, 0xFFFFFF);
}
fn holds(x: &mut Px, h: &Hold) {
    match h.i {
        0 => {}
        1 => {
            // on the garden gate
            block(x, 46.0, 98.0, 68.0, 9.0, 0xF1E6D0);
            for q in [52.0, 106.0] {
                hand(x, q, 98.0, SKIN);
            }
        }
        _ => {
            let drunk = 15.0 * cl((h.t - 2.4 - h.i as f64 * 0.2) / 2.2);
            x.rect(103.0, 84.0, 13.0, 22.0, 0xDCE8F4);
            x.rect(104.0, 87.0 + drunk, 11.0, 18.0 - drunk, 0xFFFFFF);
            x.rect(103.0, 84.0, 1.0, 22.0, 0xFFFFFF);
            x.line_by(110.0, 98.0, 113.0, 76.0, h.col, 2.0);
            hand(x, 102.0, 98.0, SKIN);
            if h.t > 3.0 {
                x.rect(74.0, 98.0, 12.0, 2.0, 0xFFFFFF);
            }
        }
    }
}

// ------------------------------------------------- what several of the announcements share ---

pub(super) const SKIN: C = 0xE0A878;
pub(super) const SHADE: C = 0x171326;

/// A shape of these corners in one colour, lit from the top left.
pub(super) fn shape(x: &mut Px, px: f64, y: f64, l: &[(f64, f64)], c: C) {
    x.plate(r(px), r(y), l, &tones(c));
}
/// A box like that.
pub(super) fn block(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    shape(x, px, y, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)], c);
}
/// A flat one with only its edges lit.
pub(super) fn panel(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    let t = tones(c);
    x.rect(px, y, w, h, c);
    x.rect(px, y, w, 1.0, t[4]);
    x.rect(px, y, 1.0, h, t[3]);
    x.rect(px, y + h - 1.0, w, 1.0, t[0]);
    x.rect(px + w - 1.0, y, 1.0, h, t[1]);
}
/// Boards, each `deep`.
pub(super) fn wood(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C, deep: usize) {
    let (d, l) = (dark(c, 0.28), light(c, 0.14));
    x.rect(px, y, w, h, c);
    for j in (0..h as usize).step_by(deep).map(|j| j as f64) {
        x.rect(px, y + j, w, 1.0, d);
        x.rect(px, y + j + 1.0, w, 1.0, l);
        for i in (0..(w / 14.0).ceil() as usize).map(|i| i as f64) {
            let a = rnd(i * 7.0 + j * 3.0 + px) * w;
            x.rect(px + a, y + j + 3.0 + r(rnd(i * 3.0 + j) * (deep as f64 - 5.0)), (6.0 + rnd(i + j) * 16.0).min(w - a), 1.0, if rnd(i + j * 5.0) > 0.5 { d } else { l });
        }
        x.rect(px + rnd(j + 5.0) * w, y + j, 1.0, deep as f64, d);
    }
}
/// A sky from row to row, each colour going over into the next in the pattern.
pub(super) fn sky(x: &mut Px, top: i32, foot: i32, l: &[C]) {
    for j in top..foot {
        let v = (j - top) as f64 / (foot - top) as f64 * (l.len() - 1) as f64;
        for i in 0..SW {
            let more = usize::from((bay(i, j) + 0.5) / 16.0 < v.fract());
            x.dot(i as f64, j as f64, l[(v as usize + more).min(l.len() - 1)]);
        }
    }
}
pub(super) fn cloud(x: &mut Px, px: f64, y: f64, s: f64, c: C) {
    let d = blend(c, 0x5A6A9A, 0.28);
    for (a, b, rad) in [(-9.0, 1.0, 5.0), (-3.0, -2.0, 7.0), (5.0, -1.0, 6.0), (11.0, 2.0, 4.0)] {
        x.oval(px + a * s, y + b * s + 1.0, rad * s, rad * s * 0.75, d);
        x.oval(px + a * s, y + b * s - 0.5, rad * s - 1.0, rad * s * 0.7, c);
    }
}
/// Somebody's asleep here.
pub(super) fn zzz(x: &mut Px, px: f64, y: f64, c: f64, a: f64) {
    for i in 0..3 {
        let u = (c * 0.5 + i as f64 / 3.0) % 1.0;
        x.alpha(a * (1.0 - u * 0.8));
        x.words("Z", px + u * 13.0 + 2.0 * (u * 7.0).sin(), y - u * 22.0, if u < 0.35 { 1.0 } else { 2.0 }, 0xFFFFFF, Some(0x1B2440), flat);
    }
    x.alpha(1.0);
}
pub(super) fn hand(x: &mut Px, px: f64, y: f64, c: C) {
    x.rect(px - 2.0, y - 2.0, 5.0, 5.0, c);
    x.rect(px - 2.0, y - 2.0, 5.0, 1.0, light(c, 0.45));
    x.rect(px + 2.0, y - 1.0, 1.0, 4.0, dark(c, 0.3));
}
/// A dark face behind the eyes, `w` of it.
pub(super) fn dark_face(x: &mut Px, e: &Pair, w: f64, c: C) {
    don_from(x, e, w, 0.0, |x| {
        x.oval(80.0, 80.0, 26.0, 16.0, c);
        x.oval(80.0, 77.0, 26.0, 14.0, c);
    });
}
/// Nothing over the header or the field.
pub(super) fn chat_rows(x: &mut Px) {
    x.clear(0.0, 0.0, 160.0, 44.0);
    x.clear(0.0, 189.0, 160.0, 30.0);
}
/// Eyes at `p` look at this place, this much.
pub(super) fn see(e: &mut Pair, p: Spot, (x, y): (f64, f64), k: f64) {
    e.x += k * 19.0 * ((x - p.x) / 120.0).tanh();
    e.y += k * 13.0 * ((y - p.y) / 120.0).tanh();
}
pub(super) fn gasp(e: &mut Pair, k: f64) {
    e.size *= 1.0 + 0.14 * k;
    e.y -= 5.0 * k;
}
/// Clothes: on from `a`, off again from `b`, one of them after another.
pub(super) fn dressed(t: f64, a: f64, b: f64, i: usize) -> f64 {
    let i = i as f64;
    keys(t, &[(a + i * 0.06, 0.0), (a + 0.34 + i * 0.06, 1.0), (b + i * 0.05, 1.0), (b + 0.34 + i * 0.05, 0.0)])
}
/// How far open the announcement's card is when its button is pressed at `ask`.
pub(super) fn shown(t: f64, ask: f64) -> f64 {
    keys(t, &[(0.55, 0.0), (0.9, 1.0), (ask + 0.36, 1.0), (ask + 0.66, 0.0)])
}

/// The clock that never stops, for the leader's own moves. The others look at where the leader was a moment ago, so only a wait
/// that's longer than that counts.
pub(super) fn going_on(t: f64, c: f64) -> f64 {
    t + (c - t - 0.5).max(0.0)
}

/// Where one of the others goes, when it sets off, and when it goes back.
pub(super) struct Go {
    pub x: f64,
    pub y: f64,
    pub s: f64,
    pub from: f64,
    pub back: f64,
}
/// What one of them holds: how far the scene is, the clock that never stops, who it is, and its colour.
pub(super) struct Hold {
    pub t: f64,
    pub c: f64,
    pub i: usize,
    pub col: C,
}
/// The others: the first two have a part in the chat, the rest stay on the shelf.
pub(super) struct Crew {
    /// when the clothes go on and off, and how long a trip takes
    pub on: f64,
    pub off: f64,
    pub trip: f64,
    /// whether there's a dark face behind the eyes: the first, the second, the rest
    pub face: [bool; 3],
    pub go: [Go; 2],
    /// what each does: who, how far it is on its way (1: there), the time and the clock
    pub does: fn(&mut Actor, usize, f64, f64, f64),
    pub hat: fn(&mut Px, usize, C),
    pub holds: fn(&mut Px, &Hold),
}
pub(super) fn crew<'a>(t: f64, cx: &'a Cx, l: &mut [Actor<'a>], o: &Crew) {
    let c = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let worn = dressed(t, o.on, o.off, i);
        let mut held = worn;
        let mut k = 0.0;
        if let Some(g) = o.go.get(i) {
            // (down out of the shelf first, then across, then the rest of the way)
            let h = cx.seats[i];
            k = keys(t, &[(g.from, 0.0), (g.from + o.trip, 1.0), (g.back, 1.0), (g.back + o.trip, 0.0)]);
            q.put(Spot { x: mix(h.x, g.x, ease((k - 0.05) / 0.7)), y: h.y + 60.0 * ease(k / 0.35) + (g.y - h.y - 60.0) * ease((k - 0.35) / 0.65), s: mix(h.s, g.s, k) });
            q.e.x *= 1.0 - k;
            q.e.y *= 1.0 - k;
            held = dressed(t, o.on.max(g.from + 0.75), o.off.min(g.back - 0.2), 0);
        }
        (o.does)(q, i, k, t, c);
        let (e, col, hat, holds) = (q.e, HATS[i], o.hat, o.holds);
        q.over = Some(Box::new(move |x| {
            don(x, &e, worn, |x| hat(x, i, col));
            if held > 0.0 {
                thinned(x, held, |x| holds(x, &Hold { t, c, i, col }));
            }
        }));
        if o.face[i.min(2)] {
            q.under = Some(Box::new(move |x| dark_face(x, &e, held, SHADE)));
        }
    }
}

// ---- the words of a briefing, part by part
pub(super) fn parts(said: &Said) -> Vec<&str> {
    said.text.lines().map(str::trim).filter(|l| !l.is_empty()).collect()
}
/// Several parts in lines, all in letters of one size.
pub(super) struct Told {
    pub size: f64,
    pub step: f64,
    pub l: Vec<Vec<String>>,
}
impl Told {
    /// How tall it is with nothing between the parts.
    pub fn tall(&self) -> f64 {
        self.l.iter().map(Vec::len).sum::<usize>() as f64 * self.step
    }
    /// Shared out over this box: left, top, wide, tall.
    pub fn draw(&self, g: &mut G, (x, y, w, h): (f64, f64, f64, f64), al: Al, c: C) {
        let gap = ((h - self.tall()) / self.l.len() as f64).clamp(0.0, self.size * 0.6);
        let mut y = y + (h - self.tall() - gap * (self.l.len() as f64 - 1.0)) / 2.0;
        for l in &self.l {
            for l in l {
                g.text(l, if al == Al::Mid { x + w / 2.0 } else { x }, y + self.size * 0.9, true, self.size, c, al);
                y += self.step;
            }
            y += gap;
        }
    }
}
/// These parts as big as they can be in a box this wide and tall, with letters from `least` to `most`: with `lone` best each on
/// one line. None: there's no room for all of it.
pub(super) fn told(g: &G, parts: &[&str], (w, h): (f64, f64), (least, most): (f64, f64), lone: bool) -> Option<Told> {
    let sizes = |from: f64| (0..=(most - from).max(0.0) as i32).map(move |i| most - f64::from(i));
    let step = |size: f64| size * 25.0 / 22.0;
    if lone {
        let from = least.max(most * 0.6);
        let one = sizes(from).find(|s| parts.len() as f64 * step(*s) <= h && parts.iter().all(|p| g.wide(p, true, *s) <= w));
        if let Some(size) = one {
            return Some(Told { size, step: step(size), l: parts.iter().map(|p| vec![p.to_string()]).collect() });
        }
    }
    sizes(least).find_map(|size| {
        if parts.iter().flat_map(|p| p.split_whitespace()).any(|q| g.wide(q, true, size) > w) {
            return None;
        }
        let t = Told { size, step: step(size), l: parts.iter().map(|p| lines(g, p, size, w)).collect() };
        (t.tall() <= h).then_some(t)
    })
}
fn lines(g: &G, s: &str, size: f64, w: f64) -> Vec<String> {
    let l = crate::bubble::wrap(s, size as f32 * 1.06, w as f32).into_iter().filter(|l| !l.trim().is_empty());
    l.map(|l| if g.wide(&l, true, size) > w { crate::chat::fit(&l, size as f32 * 1.06, w as f32) } else { l }).collect()
}
/// As `told`, but it always gives something: what there's no room for is left out, and only read aloud.
pub(super) fn told_some(g: &G, parts: &[&str], (w, h): (f64, f64), (least, most): (f64, f64)) -> Told {
    told(g, parts, (w, h), (least, most), true).unwrap_or_else(|| {
        let mut t = Told { size: least, step: least * 25.0 / 22.0, l: vec![] };
        let mut room = (h / t.step).floor().max(1.0) as usize;
        for p in parts {
            let mut l = lines(g, p, least, w);
            if l.len() > room {
                l.truncate(room);
                if let Some(l) = l.last_mut() {
                    *l = format!("{}\u{2026}", l.trim_end().trim_end_matches(['.', ',']));
                }
            }
            room -= l.len();
            t.l.push(l);
            if room == 0 {
                break;
            }
        }
        t
    })
}
/// All of it in this box, in one column or in two, whichever makes it bigger.
pub(super) fn columns(g: &mut G, parts: &[&str], (x, y, w, h): (f64, f64, f64, f64), sizes: (f64, f64), c: C) {
    let one = told_some(g, parts, (w, h), sizes);
    if parts.len() > 3 {
        let (a, b) = parts.split_at(parts.len().div_ceil(2));
        let half = (w - 16.0) / 2.0;
        let (a, b) = (told_some(g, a, (half, h), sizes), told_some(g, b, (half, h), sizes));
        if a.size.min(b.size) > one.size || one.l.len() < parts.len() {
            a.draw(g, (x, y, half, h), Al::Left, c);
            b.draw(g, (x + half + 16.0, y, half, h), Al::Left, c);
            return;
        }
    }
    one.draw(g, (x, y, w, h), Al::Mid, c);
}
/// The announcement's buttons in a row with its middle here, no wider than `room`; all but the first are this colour.
pub(super) fn row(g: &mut G, mid: f64, y: f64, room: f64, c: C, down: Option<usize>, live: bool) {
    let wide = g.cx.said.btn.iter().map(|s| g.wide(s, true, 14.0) + 39.0).sum::<f64>() - 9.0;
    buttons(g, mid - wide.min(room) / 2.0, y, room, c, down, live);
}
/// From home to these places and back home.
pub(super) fn trip(t: f64, cx: &Cx, from: f64, l: &[(f64, f64, f64, f64)], home: f64) -> Spot {
    let l = l.iter().map(|p| (p.0, Spot { x: p.1, y: p.2, s: p.3 }));
    path(t, &[(from, cx.home)].into_iter().chain(l).chain([(home, cx.home)]).collect::<Vec<_>>())
}
