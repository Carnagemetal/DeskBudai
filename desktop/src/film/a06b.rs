//! Steamed-Up Window: bad weather is coming. The leader draws a windy cloud on the misted window with a finger, while the garden
//! already flies past outside, and then wipes the glass. Someone looks in. The others hold on to umbrellas, scarves and hats.

use super::a01b::*;
use super::a04::idle;
use super::a09::{path, slab};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::PURE;
use crate::grp::update::theme::gear::leaf;
use std::rc::Rc;

const PRESS: f64 = 5.0;
const WAIT: (f64, f64) = (4.5, 4.8);
/// It draws, and it wipes, between these.
const DRAWN: (f64, f64) = (1.35, 2.7);
const WIPED: (f64, f64) = (5.35, 6.0);
/// What flies past outside: what it is, when, for how long, how far down, how much it turns.
const PAST: [(usize, f64, f64, f64, f64); 7] = [(0, 1.0, 1.5, 100.0, 5.0), (1, 1.7, 1.3, 130.0, 4.0), (2, 2.6, 1.25, 112.0, 7.0), (3, 3.35, 1.1, 140.0, 9.0), (DUCK, 4.0, 1.9, 118.0, 0.0), (0, 5.5, 1.2, 132.0, 6.0), (1, 4.7, 1.2, 96.0, 5.0)];
const DUCK: usize = 4;

pub const SCENE: Scene = Scene {
    id: "A6B",
    name: "Steamed-Up Window",
    when: When::Weather,
    len: |_| 8.0,
    wait: Some(WAIT),
    read: 1.45,
    tidy: false,
    sounds: |cx| {
        let mut l = vec![(200.0, 300.0, 500.0, 900.0, 0.06, Hiss)];
        l.extend(PAST.map(|f| (f.1 * 1000.0, 400.0, 1100.0, f.2 * 700.0, 0.06, Hiss)));
        l.extend((0..7).map(|i| (DRAWN.0 * 1000.0 + i as f64 * 190.0, 1700.0, 2300.0, 110.0, 0.05, Sine)));
        l.extend([(4500.0, 340.0, 300.0, 110.0, 0.12, Square), (4650.0, 340.0, 290.0, 140.0, 0.12, Square)]);
        if cx.pressed.is_some() {
            l.extend(pop(PRESS));
        }
        l.extend([(WIPED.0 * 1000.0, 900.0, 1900.0, 600.0, 0.1, Sine), (6150.0, 340.0, 300.0, 110.0, 0.12, Square), (6300.0, 340.0, 290.0, 150.0, 0.12, Square)]);
        l
    },
    sample: || Said::new("WEATHER", "Strong winds from four o\u{2019}clock", &["Got It", "Tell Me At Three"], false),
    paint,
    words: |t, _, g| {
        let k = on(t);
        g.all_by(|i| (1.0 - k, if t < 3.0 { -60.0 * ease((t - 0.15 - i as f64 * 0.05) / 0.5) } else { 0.0 }, 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let ((x, y), a) = (tip(t), cl((t - DRAWN.0 + 0.2) / 0.2).min(1.0 - cl((t - DRAWN.1) / 0.25)));
        if a > 0.0 {
            g.with(|g| {
                g.alpha(a);
                g.px(&glove().px, x * CP - 7.0, y * CP - 5.0 + (1.0 - a) * 14.0, 2.2);
            });
        }
        ask(g, t, (1.15, 5.3), 134.0, cx.press(t, PRESS, PRESS + 0.28));
    }),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.7, 1.0), (6.6, 1.0), (7.2, 0.0)])
}

// ---- the drawing

/// The cloud, its rain and the wind, point after point; `true` where the finger comes down again.
fn strokes() -> Vec<(f64, f64, bool)> {
    let mut l = vec![];
    let mut add = |n: usize, f: &dyn Fn(f64) -> (f64, f64)| {
        for i in 0..=n {
            let p = f(i as f64 / n as f64);
            l.push((p.0, p.1, i == 0));
        }
    };
    add(16, &|u| (42.0 + (PI + u * PI).cos() * 9.0, 112.0 + (PI + u * PI).sin() * 10.0));
    add(20, &|u| (60.0 + (PI * 1.05 + u * PI * 0.98).cos() * 12.0, 107.0 + (PI * 1.05 + u * PI * 0.98).sin() * 13.0));
    add(18, &|u| (33.0 + u * 42.0, 113.0 + (u * 9.0).sin()));
    for q in [0.0, 12.0, 24.0] {
        add(6, &|u| (42.0 + q - u * 4.0, 119.0 + u * 10.0));
    }
    for q in [0.0, 1.0, 2.0] {
        let long = 26.0 + q * 5.0;
        add(26, &|u| {
            if u < 0.6 {
                return (90.0 + u / 0.6 * long, 106.0 + q * 11.0);
            }
            let a = PI / 2.0 - (u - 0.6) / 0.4 * 4.3;
            (90.0 + long + a.cos() * 4.5, 101.5 + q * 11.0 + a.sin() * 4.5)
        });
    }
    l
}
fn drawn(t: f64) -> f64 {
    cl((t - DRAWN.0) / (DRAWN.1 - DRAWN.0))
}
/// Where the finger is, in squares.
fn tip(t: f64) -> (f64, f64) {
    let l = strokes();
    let p = l[((drawn(t) * l.len() as f64) as usize).min(l.len() - 1)];
    (p.0, p.1)
}
fn glove() -> Rc<Pic> {
    pic("a6b-glove", 20, 30, (3.0, 2.0), |x| x.plate(0.0, 0.0, &[(-2.0, 0.0), (1.0, -2.0), (4.0, 1.0), (7.0, 10.0), (14.0, 12.0), (15.0, 19.0), (12.0, 26.0), (4.0, 25.0), (1.0, 16.0)], &[0xA87410, 0xD09520, 0xF0B23A, 0xFFD98A, 0xFFF2C0]))
}
fn wiped(t: f64) -> f64 {
    keys(t, &[(WIPED.0, 10.0), (WIPED.1, 152.0)])
}
/// The mist on the inside, with what has been drawn, the drips from it, and what has been wiped.
fn mist(t: f64) -> Px {
    let mut m = Px::new(160, 215);
    m.rect(18.0, 52.0, 124.0, 110.0, 0xB4C6CA);
    for j in 52..162 {
        for i in 18..142 {
            if (bay(i, j) + 0.5) / 16.0 < 0.55 * (i as f64 * 0.05 + j as f64 * 0.09).sin().abs() {
                m.dot(i as f64, j as f64, 0xC9D8DA);
            }
        }
    }
    let mut dab = |x: f64, y: f64, rad: f64| {
        for j in [-1.0f64, 0.0, 1.0] {
            let w = (rad * rad - j * j).max(0.0).sqrt();
            if w > 0.4 {
                m.clear(r(x - w), r(y) + j, r(2.0 * w).max(1.0), 1.0);
            }
        }
    };
    let l = strokes();
    let n = drawn(t) * l.len() as f64;
    for (_, q) in l.windows(2).enumerate().filter(|(i, q)| ((i + 1) as f64) < n && !q[1].2) {
        let m = (q[1].0 - q[0].0).hypot(q[1].1 - q[0].1).ceil().max(1.0);
        for s in 0..=m as i32 {
            dab(mix(q[0].0, q[1].0, s as f64 / m), mix(q[0].1, q[1].1, s as f64 / m), 1.7);
        }
    }
    for i in 0..7 {
        let (a, q) = (2.4 + i as f64 * 0.3, l[(i * 37 + 20) % l.len()]);
        if t > a {
            let long = 22.0 * (1.0 - (-(t - a) * 0.6).exp());
            for j in 0..r(long) as i32 {
                dab(r(q.0) + 0.5, r(q.1) + j as f64, 0.5);
            }
            dab(q.0, q.1 + long, 1.3);
        }
    }
    if t > WIPED.0 {
        m.clear(0.0, 44.0, wiped(t), 130.0);
    }
    m
}

// ---- outside

fn garden() -> Rc<Pic> {
    pic("a6b-garden", 126, 112, (0.0, 0.0), |x| {
        x.bands(126.0, 0.0, 112.0, &[0x2F3F4A, 0x3A4D56, 0x486068, 0x5A747A, 0x6F8A8C]);
        for i in 0..126 {
            let h = 18.0 + 5.0 * (i as f64 * 0.07).sin();
            x.rect(i as f64, 112.0 - h, 1.0, h, 0x2F4A3A);
        }
    })
}
/// An umbrella, a spotted shirt, a gnome, a dustbin lid, a duck.
fn thing(kind: usize) -> Rc<Pic> {
    pic(&format!("a6b-thing{kind}"), 30, 30, (15.0, 15.0), |x| match kind {
        0 => {
            for i in -12..=12 {
                x.rect(i as f64, -3.0, 1.0, 9.0 * (1.0 - (i as f64 / 12.5).powi(2)).sqrt(), if (i + 12) / 5 % 2 == 1 { 0xF2B8C6 } else { 0xD8323F });
            }
            x.line(0.0, -2.0, 0.0, -13.0, 0xC9BFA6);
        }
        1 => {
            x.plate(0.0, 0.0, &[(-9.0, -7.0), (9.0, -7.0), (11.0, 9.0), (2.0, 9.0), (0.0, 0.0), (-2.0, 9.0), (-11.0, 9.0)], &tones(0xF6F6F8));
            for (a, b) in [(-6.0, -3.0), (2.0, -4.0), (7.0, 3.0), (-7.0, 5.0)] {
                x.disc(a, b, 1.6, 0xD8323F);
            }
        }
        2 => {
            x.plate(0.0, 0.0, &[(-6.0, -3.0), (0.0, -14.0), (6.0, -3.0)], &tones(0xD8323F));
            x.disc(0.0, -1.0, 4.0, 0xF2C6A0);
            x.plate(0.0, 0.0, &[(-5.0, 1.0), (5.0, 1.0), (0.0, 8.0)], &tones(0xF6F6F8));
            slab(x, -6.0, 6.0, 12.0, 6.0, &tones(0x4C86D8));
        }
        3 => {
            x.oval(0.0, 0.0, 11.0, 5.0, 0x3B3E49);
            x.oval(0.0, -1.0, 10.0, 4.0, 0x8E93A8);
            x.rect(-3.0, -5.0, 6.0, 2.0, 0x3B3E49);
        }
        _ => {
            x.oval(-2.0, 2.0, 9.0, 6.0, 0xF6F6F8);
            x.disc(7.0, -5.0, 5.0, 0xF6F6F8);
            x.plate(12.0, -5.0, &[(-1.0, -2.0), (4.0, 0.0), (-1.0, 2.0)], &tones(0xF08A2A));
            x.rect(7.0, -7.0, 2.0, 2.0, 0x15171D);
            x.plate(-3.0, 0.0, &[(-6.0, -1.0), (4.0, -1.0), (-1.0, 5.0)], &tones(0xC9CBDA));
        }
    })
}
fn outside(s: &mut Px, c: f64) {
    s.stamp(&garden(), 17.0, 52.0);
    let w = (c * 3.0).sin() * 0.12 + 0.35;
    for (x, h) in [(34.0, 30.0), (118.0, 38.0)] {
        for j in 0..h as i32 {
            let j = j as f64;
            s.rect(x + w * j * j * 0.03, 162.0 - j, 3.0, 1.0, 0x2A2420);
        }
        for i in 0..9 {
            let n = i as f64;
            s.disc(x + w * h * h * 0.03 + 6.0 + (rnd(n) - 0.3) * 24.0 + 2.0 * (c * 6.0 + n).sin(), 162.0 - h + (rnd(n + 9.0) - 0.5) * 16.0, 6.0, if i % 2 == 1 { 0x2C4A38 } else { 0x3A5E46 });
        }
    }
    for i in 0..46 {
        let u = (c * 2.1 + rnd(i as f64)) % 1.0;
        let (x, y) = (rnd(i as f64 + 40.0) * 170.0 - 10.0 + u * 46.0, 50.0 + u * 120.0);
        s.line(x, y, x + 3.0, y + 7.0, 0xA9C4CC);
    }
    for i in 0..12 {
        let u = (c * 1.1 + rnd(i as f64 + 70.0)) % 1.0;
        leaf(s, u * 170.0 - 10.0, 70.0 + rnd(i as f64 + 80.0) * 80.0 + 8.0 * (u * 9.0 + i as f64).sin(), if i % 2 == 1 { 0xC98A2A } else { 0x8A9A3A });
    }
    // (while the story waits, it all comes round again)
    let now = if c < 6.9 { c } else { (c - 6.9) % 6.0 + 0.9 };
    for (kind, a, long, y, turns) in PAST {
        let u = (now - a) / long;
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let k = if kind == DUCK { ease((u - 0.36) / 0.12) } else { 0.0 };
        turned(s, &thing(kind), -15.0 + 190.0 * u, y + mix(14.0 * (u * 5.0).sin(), 4.0 * (c * 9.0).sin(), k), u * turns + k * 0.1 * (c * 12.0).sin(), (1.0, 1.0));
    }
}
/// The one who looks in at the end.
fn visitor(s: &mut Px, c: f64) {
    let (x, y) = (61.0, 126.0 + 2.0 * (c * 2.0).sin());
    s.oval(x, y + 10.0, 17.0, 13.0, 0xC9CBDA);
    s.oval(x - 1.0, y + 9.0, 16.0, 12.0, 0xF6F6F8);
    s.disc(x, y - 6.0, 13.0, 0xC9CBDA);
    s.disc(x - 1.0, y - 7.0, 12.0, PURE);
    let b = if c % 1.6 < 0.12 { 1.0 } else { 4.0 };
    for q in [-5.0, 5.0] {
        s.rect(x + q - 1.0, y - 10.0 + (4.0 - b) / 2.0, 3.0, b, 0x15171D);
    }
    s.oval(x, y - 2.0, 8.0, 4.0, 0xC96A1A);
    s.oval(x, y - 3.0, 7.0, 3.0, 0xF6A23A);
    s.rect(x - 6.0, y - 2.0, 12.0, 1.0, 0x8A4410);
}

// ---- the room

/// The wall, the window's frame (open where the glass is) and the curtains.
fn room() -> Rc<Pic> {
    pic("a6b-room", 160, 145, (0.0, 0.0), |x| {
        x.rect(0.0, 0.0, 160.0, 145.0, 0x5B3F52);
        for i in 0..16 {
            for j in 0..13 {
                let (a, b) = (i as f64 * 10.0 + if j % 2 == 1 { 5.0 } else { 0.0 } + 2.0, j as f64 * 12.0);
                x.rect(a, b + 3.0, 2.0, 2.0, 0x7A5468);
                x.rect(a, b + 6.0, 1.0, 3.0, 0x6B4A5E);
            }
        }
        let wood = tones(0xEDE6D6);
        slab(x, 12.0, 2.0, 136.0, 122.0, &wood);
        x.clear(18.0, 8.0, 60.0, 110.0);
        x.clear(82.0, 8.0, 60.0, 110.0);
        x.rect(18.0, 60.0, 124.0, 4.0, 0xEDE6D6);
        x.rect(18.0, 60.0, 124.0, 1.0, PURE);
        x.rect(18.0, 63.0, 124.0, 1.0, 0xA79F88);
        slab(x, 6.0, 122.0, 148.0, 9.0, &wood);
        x.rect(6.0, 131.0, 148.0, 2.0, 0x3F2A3A);
        x.rect(0.0, 133.0, 160.0, 12.0, 0x4A3244);
        for right in [false, true] {
            for j in 0..112 {
                let n = j as f64;
                let b = if j < 70 { 16.0 - 7.0 * (n / 70.0 * PI * 0.5).sin() } else { 9.0 + 5.0 * ((n - 70.0) / 42.0) };
                for i in (0..17).map(f64::from).filter(|i| *i < b) {
                    let f = (i * 1.1 + n * 0.02).sin();
                    x.dot(if right { 159.0 - i } else { i }, n, if f > 0.4 { 0xD86A5A } else if f < -0.5 { 0x8A3434 } else { 0xB84A44 });
                }
            }
            x.rect(if right { 146.0 } else { 0.0 }, 69.0, 14.0, 4.0, 0xFFC740);
        }
        x.rect(0.0, 0.0, 160.0, 4.0, 0x7A4A2C);
        x.rect(0.0, 0.0, 160.0, 1.0, 0xD9A266);
    })
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, c) = (on(t), cx.c);
    if k <= 0.0 {
        return;
    }
    behind(l, k, |s| {
        outside(s, c);
        if t > WIPED.0 - 0.1 {
            visitor(s, c);
        }
        s.alpha(0.78 * keys(t, &[(0.5, 0.0), (1.15, 1.0)]));
        s.show(&mist(t), 0.0, 0.0);
        s.alpha(1.0);
        s.stamp(&room(), 0.0, 44.0);
    });
    // ---- the wiper
    if t > WIPED.0 - 0.35 && t < WIPED.1 + 0.35 {
        let px = wiped(t);
        thinned(&mut l.m, cl((t - WIPED.0 + 0.35) / 0.25).min(1.0 - cl((t - WIPED.1) / 0.3)), |x| {
            for (d, w, c) in [(-2.0, 5.0, 0x23252C), (-2.0, 2.0, 0x8E93A8), (3.0, 1.0, 0xD8504A)] {
                x.rect(px + d, 88.0, w, 76.0, c);
            }
            x.line_by(px, 126.0, px + 16.0, 140.0, 0x8A5A2C, 4.0);
        });
        for i in 0..6 {
            l.m.rect(px - 3.0 - (i % 3 * 2) as f64, 158.0 + (t * 40.0 + i as f64 * 9.0) % 26.0, 1.0, 3.0, 0xCFE6EE);
        }
    }
    // ---- a plant on the sill
    if k > 0.95 {
        slab(&mut l.m, 20.0, 158.0, 16.0, 13.0, &tones(0xC2643C));
        l.m.rect(18.0, 156.0, 20.0, 4.0, 0xD98050);
        for i in 0..7 {
            leaf(&mut l.m, 18.0 + i as f64 * 3.0, 154.0 - (i % 3) as f64 * 5.0, if i % 2 == 1 { 0x469458 } else { 0x74BD6C });
        }
    }
    cut(&mut l.b);
    cut(&mut l.m);
}

// ---- who's there

fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    let (x, y) = tip(t);
    crew(t, cx, WAIT.1, l, vec![
        // ---- it hangs on an umbrella
        Role::out(0.6, 6.35, spot(130.0, 508.0 + 2.0 * (c * 3.0).sin(), 0.36)).takes(1.0).hat(rain_hat).hold(|x, col, _| {
            for i in -26..=26 {
                let h = 17.0 * (1.0 - (i as f64 / 27.0).powi(2)).sqrt();
                x.rect(122.0 + i as f64, 44.0 - h * 0.3, 1.0, h, if (i + 27) / 9 % 2 == 1 { 0xF6F6F8 } else { col });
            }
            x.line_by(122.0, 48.0, 116.0, 92.0, 0x3B3E49, 2.0);
            x.line_by(116.0, 92.0, 111.0, 94.0, 0x3B3E49, 2.0);
        }).act(move |q, k, _| {
            q.e.y -= 9.0 * k;
            q.e.x += 8.0 * k;
            q.e.roll += 0.05 * k * (c * 3.0).sin();
        }),
        // ---- in a scarf, it watches the finger
        Role::out(0.7, 6.4, spot(318.0, 496.0, 0.36)).hat(rain_hat).look(x * CP, y * CP).hold(|x, col, _| {
            let tone = tones(col);
            x.plate(80.0, 98.0, &[(-30.0, 2.0), (0.0, -3.0), (30.0, 2.0), (26.0, 12.0), (0.0, 8.0), (-26.0, 12.0)], &tone);
            for i in 0..3 {
                x.rect(60.0 + i as f64 * 3.0, 108.0, 2.0, 18.0 - i as f64 * 3.0, tone[i]);
            }
        }),
        // ---- behind the curtain
        Role::out(0.8, 6.4, spot(50.0, 404.0, 0.32)).hat(rain_hat).look(200.0, 360.0 + 40.0 * (c * 2.0).sin()).act(move |q, _, _| q.e.x += 8.0 * keys(t, &[(3.2, 0.0), (3.4, 1.0), (4.3, 1.0), (4.5, 0.0)])),
        Role::shelf(0.9, 6.4).hat(rain_hat).hold(|x, col, _| {
            x.plate(80.0, 98.0, &[(-28.0, 0.0), (28.0, 0.0), (28.0, 9.0), (-28.0, 9.0)], &tones(col));
            for j in 0..5 {
                x.rect(98.0, 107.0 + j as f64 * 3.0, 8.0, 2.0, if j % 2 == 1 { 0xF6F6F8 } else { col });
            }
        }),
    ]);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let (from, to) = (WIPED.0, WIPED.1);
    let p = path(t, &[(0.35, cx.home), (1.15, spot(176.0, 440.0, 0.56)), (2.75, spot(350.0, 424.0, 0.56)), (from - 0.3, spot(350.0, 424.0, 0.56)), (from + 0.05, spot(128.0, 440.0, 0.52)), (to + 0.05, spot(350.0, 440.0, 0.52)), (6.5, spot(350.0, 430.0, 0.54)), (7.5, cx.home)]);
    let draws = keys(t, &[(DRAWN.0 - 0.2, 0.0), (DRAWN.0, 1.0), (DRAWN.1, 1.0), (DRAWN.1 + 0.4, 0.0)]);
    e.x += 14.0 * draws * ((tip(t).0 * CP - p.x) / 120.0).tanh();
    e.y -= 8.0 * draws;
    // ---- it watches what flies past, and isn't surprised by the duck. The visitor does surprise it
    e.x -= 14.0 * keys(t, &[(3.35, 0.0), (3.5, 1.0), (4.0, 1.0), (4.15, 0.0)]) * ((t - 3.35) * 3.6).cos();
    e.blink(t, 2.95);
    let bored = keys(t, &[(4.15, 0.0), (4.35, 1.0), (4.85, 1.0), (5.0, 0.0)]);
    e.lid = 0.3 * bored;
    e.x -= 8.0 * bored;
    e.y -= 3.0 * bored;
    let oh = keys(t, &[(6.02, 0.0), (6.12, 1.0), (6.4, 1.0), (6.55, 0.0)]);
    e.size = 1.0 + 0.17 * oh;
    e.x -= 12.0 * oh;
    e.joyful(t, 6.6, 7.5, 7.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let w = worn(t, 0.75, 6.65, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| rain_hat(x, 0xF0B23A))));
    a
}
