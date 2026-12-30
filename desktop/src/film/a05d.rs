//! Message On A Kite: a reminder is due. A windy hill, and the reminder is a banner on the kite's tail. The leader holds on to the
//! string till it's off its feet; then it lets go, and the kite takes the banner away. The others hold its legs, or have kites too.

use super::a04::idle;
use super::a04b::{PART, Part, behind, cut, row};
use super::bits::*;
use super::*;
use crate::acts::solid;
use crate::gfx;
use crate::grp::update::Noise::{Hiss, Sine};
use crate::grp::update::pen::rgb;
use tiny_skia::{Color, Pixmap};

/// It's off its feet; the button; the kite is let go.
const LIFT: f64 = 2.0;
const PRESS: f64 = 4.85;
const FLY: f64 = 5.3;
const WAIT: (f64, f64) = (4.3, 4.75);
/// The banner is this wide, and at least this tall, in the box's units.
const WIDE: f64 = 288.0;
const TALL: f64 = 70.0;

pub const SCENE: Scene = Scene {
    id: "A5D",
    name: "Message On A Kite",
    when: When::Reminder,
    len: |_| 8.2,
    wait: Some(WAIT),
    read: 1.3,
    sounds: |_| {
        let mut l: Notes = [200.0, 1300.0, 2600.0, 3900.0].map(|a| (a, 300.0, 700.0, 1300.0, 0.08, Hiss)).into();
        l.extend([(760.0, 500.0, 1100.0, 300.0, 0.1, Hiss), (LIFT * 1000.0, 300.0, 700.0, 420.0, 0.11, Sine)]);
        l.extend([2900.0, 4000.0].map(|a| (a, 520.0, 420.0, 220.0, 0.06, Sine)));
        l.extend(pop(PRESS));
        l.push((FLY * 1000.0, 400.0, 1700.0, 1100.0, 0.14, Hiss));
        l.extend(super::a04::tune(FLY + 0.2, &[523.0, 659.0, 784.0, 1047.0, 1319.0], 0.09, 150.0, Sine));
        l.extend(pop(6.95));
        l
    },
    sample: || Said::new("REMINDER", "Water the tomatoes", &["Done", "Later"], false),
    paint,
    words: |t, _, g| {
        // (blown away, and back)
        for i in 0..4 {
            let n = i as f64;
            let u = keys(t, &[(0.2 + n * 0.06, 0.0), (0.8 + n * 0.06, 1.0), (6.7 + n * 0.05, 1.0), (7.3 + n * 0.05, 0.0)]);
            if u < 1.0 {
                g.with(|g| {
                    g.alpha(1.0 - u);
                    g.shift(-260.0 * u, 16.0 * u * (u * 7.0 + n).sin());
                    g.turn(-0.1 * u);
                    g.msg(i);
                });
            }
        }
    },
    actor,
    team: Some(team),
    mid: Some(banner),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(1.2, 0.0), (1.5, 1.0), (PRESS + 0.25, 1.0), (PRESS + 0.5, 0.0)]);
        if k > 0.0 {
            g.alpha(k);
            let y = 248.0 + written(g).1 - TALL;
            row(g, 150.0, y, 268.0, cx.press(t, PRESS, PRESS + 0.28), t < PRESS);
        }
    }),
    ..USUAL
};

fn there(t: f64) -> f64 {
    keys(t, &[(0.12, 0.0), (0.65, 1.0), (6.75, 1.0), (7.4, 0.0)])
}
fn away(t: f64) -> f64 {
    keys(t, &[(FLY, 0.0), (6.9, 1.0)])
}
/// Where the kite is, in squares.
fn kite_at(t: f64) -> (f64, f64) {
    let (i, f) = (keys(t, &[(0.35, 0.0), (1.25, 1.0)]), away(t));
    (mix(190.0, 133.0, i) + 3.0 * (t * 1.7).sin() + 60.0 * f * f, mix(150.0, 72.0, i) + 2.5 * (t * 2.3).sin() - 70.0 * f)
}
/// Where the leader is, how far it hangs askew, how far it's off its feet, and how far on its way home.
struct Hangs {
    at: Spot,
    roll: f64,
    up: f64,
    home: f64,
}
fn lead(t: f64, cx: &Cx) -> Hangs {
    let up = keys(t, &[(LIFT, 0.0), (LIFT + 0.7, 1.0)]);
    let (f, s) = (away(t), (t * 2.6).sin() * up);
    let x = 248.0 + 20.0 * s * (1.0 - f) - 10.0 * keys(t, &[(1.3, 0.0), (1.7, 1.0), (LIFT, 1.0), (LIFT + 0.3, 0.0)]);
    let y = mix(430.0, keys(t, &[(PRESS, 378.0), (FLY, 372.0)]), up) + 7.0 * (t * 3.4).sin() * up * (1.0 - f);
    let (p, h) = (cx.go(keys(t, &[(0.25, 0.0), (1.05, 1.0)]), x, y, 0.62, 0.0), cx.home);
    Hangs { at: Spot { x: mix(p.x, h.x, f), y: mix(p.y, h.y, f), s: mix(p.s, h.s, f) }, roll: 0.16 * s * (1.0 - f), up, home: f }
}

// ---- the hill

fn grass(x: f64) -> f64 {
    172.0 - 9.0 * ((x + 12.0) / 184.0 * PI).sin()
}
fn hill_and_sky(x: &mut Px, t: f64) {
    x.bands(160.0, 44.0, 189.0, &[0x1F5FA8, 0x2A6FB8, 0x3A82C8, 0x4C94D4, 0x64A6DE]);
    for i in 0..7 {
        let n = i as f64;
        let px = 230.0 - (n * 41.0 + t * (16.0 + (i % 3) as f64 * 9.0)) % 280.0;
        let (y, s) = (58.0 + ((i * 29) % 84) as f64, 0.8 + 0.4 * (i % 3) as f64);
        for (a, b, rad) in [(-10.0, 2.0, 6.0), (-2.0, -2.0, 9.0), (8.0, 1.0, 7.0), (15.0, 3.0, 4.0)] {
            x.oval(px + a * s, y + b * s, rad * s, rad * s * 0.75, 0xA9CBE8);
        }
        x.rect(px - 14.0 * s, y + 5.0 * s, 32.0 * s, 2.0, 0x8FB8DC);
    }
    for i in 0..160 {
        let n = i as f64;
        let (far, y) = (160.0 - 7.0 * (n * 0.04 + 1.2).sin(), grass(n));
        x.rect(n, far, 1.0, 189.0 - far, 0x7FC08A);
        x.rect(n, y, 1.0, 189.0 - y, 0x4FA45A);
        x.rect(n, y, 1.0, 2.0, 0x8FDB8A);
        if (i * 7) % 5 < 2 {
            x.rect(n, y + 6.0 + ((i * 13) % 11) as f64, 2.0, 1.0, 0x3E8A4C);
        }
    }
    for i in 0..42 {
        let px = rnd(i as f64) * 160.0;
        let (y, bent) = (grass(px) - 1.0 + rnd(i as f64 + 50.0) * 13.0, 2.0 + 1.4 * (t * 7.0 + px * 0.1).sin());
        x.line(px, y, px - bent, y - 4.0, 0x6CC26C);
        if i % 4 == 0 {
            x.disc(px - bent, y - 5.0, 1.6, [0xFFD23F, 0xF4F5FA, 0xFF8AC0][i % 3]);
        }
    }
}
/// Streaks of wind, this strong.
fn gusts(x: &mut Px, t: f64, hard: f64) {
    for i in 0..9 {
        let n = i as f64;
        let far = t * (0.7 + 0.3 * rnd(n)) + rnd(n + 20.0);
        let (px, y) = (180.0 - 210.0 * (far % 1.0), 94.0 + rnd(n + far.floor() * 7.0) * 76.0);
        if hard <= rnd(n + 60.0) {
            continue;
        }
        let long = 16.0 + 12.0 * rnd(n + 5.0);
        for q in (0..28).map(f64::from).take_while(|q| *q < long) {
            x.dot(px + q, y + 1.5 * (q * 0.3 + n).sin(), if q < 4.0 || q > long - 4.0 { 0xCFE6F7 } else { 0xFFFFFF });
        }
    }
}
/// A kite with a face, in two colours: how far it's turned, and how big.
fn kite(x: &mut Px, px: f64, y: f64, turn: f64, big: f64, c: [C; 2]) {
    let mut l = Px::new(60, 64);
    l.plate(30.0, 30.0, &[(0.0, -24.0), (17.0, -5.0), (0.0, 25.0), (-17.0, -5.0)], &tones(c[0]));
    for j in -24..26 {
        let b = j as f64 + 0.5;
        let half = 17.0 * if b < -5.0 { (b + 24.0) / 19.0 } else { (25.0 - b) / 30.0 };
        for i in (-17..18).filter(|i| (*i as f64 + 0.5).abs() < half && (*i < 0) != (j < -5)) {
            l.dot((30 + i) as f64, (30 + j) as f64, if (i - j) % 7 == 0 { light(c[1], 0.4) } else { c[1] });
        }
    }
    l.line(30.0, 6.0, 30.0, 54.0, 0x7A4A24);
    l.line(14.0, 25.0, 46.0, 25.0, 0x7A4A24);
    l.rect(23.0, 20.0, 3.0, 4.0, 0x23262F);
    l.rect(35.0, 20.0, 3.0, 4.0, 0x23262F);
    l.rect(27.0, 33.0, 7.0, 1.0, 0x23262F);
    x.with(|x| {
        x.shift(r(px), r(y));
        x.turn(turn);
        x.scale(big, big);
        x.show(&l, -30.0, -30.0);
    });
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = there(t);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k, |x| hill_and_sky(x, cx.c));
    gusts(&mut l.m, cx.c, k * if t > PRESS { 1.0 } else { 0.7 });
    if t > 0.33 && t < 7.0 {
        let ((px, y), h) = (kite_at(t), lead(t, cx));
        if t > 0.8 && h.home < 0.95 {
            let (hx, hy, sag) = (h.at.x / CP, h.at.y / CP - 13.0, 10.0 * (1.0 - h.up) * (1.0 - h.home));
            for i in 0..=60 {
                let u = i as f64 / 60.0;
                l.m.dot(mix(px, hx, u), mix(y + 20.0, hy, u) + sag * (PI * u).sin(), 0xFFFFFF);
            }
        }
        kite(&mut l.m, px, y, 0.35 + 0.12 * (t * 2.6).sin() + 0.4 * away(t), 1.0, [0xE2483D, 0xFFC740]);
    }
    for i in (0..8).filter(|_| k > 0.5) {
        let n = i as f64;
        let u = (cx.c * 0.45 + rnd(n)) % 1.0;
        l.f.rect(170.0 - 190.0 * u, 140.0 + rnd(n + 9.0) * 40.0 - 20.0 * (u * 6.0 + n).sin(), 3.0, 2.0, if i % 2 > 0 { 0xE8923A } else { 0x8FCB5A });
    }
    cut(&mut l.m);
    cut(&mut l.f);
}

// ---- the banner

/// The reminder as it's written on it: each line, how big, how far down it stands, its colour; and how tall that makes the banner.
fn written(g: &G) -> (Vec<(String, f64, f64, C)>, f64) {
    let text = &g.cx.said.text;
    let (size, l) = [(25.0, 1), (19.0, 2), (15.0, 4), (12.5, 6)].into_iter().map(|(s, most)| (s, most, g.lines(text, s, 262.0, 9))).find(|l| l.2.len() <= l.1).map_or_else(|| (12.5, g.lines(text, 12.5, 262.0, 6)), |l| (l.0, l.2));
    let head = crate::chat::fit(&g.cx.said.head.to_uppercase(), 12.5, 250.0);
    let mut out = vec![(head, 12.5, 24.0, 0xB8324A)];
    let mut y = 24.0 + size * 1.08;
    for (s, first) in l {
        out.push((s, size, y, if first { 0x2A2108 } else { 0x6A5A30 }));
        y += size * 1.25;
    }
    (out, (y - size * 1.25 + 19.0).max(TALL))
}
/// It hangs behind the kite and waves in the wind, with its words on it.
fn banner(t: f64, cx: &Cx, g: &mut G) {
    let (open, f) = (keys(t, &[(0.75, 0.0), (1.2, 1.0)]), away(t));
    if open <= 0.0 || t > 6.9 {
        return;
    }
    let ((px, py), (lines, tall)) = (kite_at(t), written(g));
    let (right, top) = (px * CP - 46.0, py * CP - 28.0);
    // ---- as it is when it's flat, in real pixels, so that the letters are sharp
    let (kx, ky) = (g.p.at.sx.max(0.1) as f64, g.p.at.sy.max(0.1) as f64);
    let (w, h) = ((WIDE * kx).ceil().max(1.0) as u32, (tall * ky).ceil().max(1.0) as u32);
    let Some(mut pm) = Pixmap::new(w, h) else { return };
    let fill = |pm: &mut Pixmap, y: f64, w: f64, h: f64, c: C| {
        if let Some(q) = tiny_skia::Rect::from_xywh(0.0, (y * ky) as f32, (w * kx) as f32, (h * ky) as f32) {
            pm.fill_rect(q, &solid(rgb(c), 1.0), tiny_skia::Transform::identity(), None);
        }
    };
    pm.fill(Color::from_rgba8(0xFF, 0xF6, 0xDC, 255));
    fill(&mut pm, 0.0, WIDE + 1.0, 5.0, 0xE2483D);
    fill(&mut pm, tall - 5.0, WIDE + 1.0, 6.0, 0xE2483D);
    fill(&mut pm, 0.0, 3.0, tall + 1.0, 0xE8D9B0);
    for (s, size, y, c) in &lines {
        let x = (WIDE - g.wide(s, true, *size)) / 2.0;
        gfx::words(&mut pm.as_mut(), s, true, (size * kx) as f32, (x * kx) as f32, (y * ky) as f32, &solid(rgb(*c), 1.0));
    }
    // ---- waving: each upright strip a little higher or lower, and lighter or darker
    let amp = 3.0 + 16.0 * (1.0 - open) + 20.0 * f;
    let long = (WIDE * open * kx).round().max(1.0) as i32;
    let strips: Vec<(f64, f64)> = (0..long).map(|i| {
        let d = (long - i) as f64 / kx / WIDE;
        let (s, c) = (d * 7.0 - cx.c * 5.0).sin_cos();
        (amp + amp * s * (0.35 + 0.65 * d) + f * 40.0 * d, if c > 0.0 { 0.12 * c * amp / 3.0 } else { 0.1 * c })
    }).collect();
    let mut out = Px::new(long, ((tall + 2.0 * amp + 40.0 * f) * ky).ceil() as i32);
    let from = pm.data();
    out.every(|i, j, o| {
        let (down, shade) = strips[i as usize];
        let (a, b) = (w as i32 - long + i, j - (down * ky).round() as i32);
        if a >= 0 && b >= 0 && b < h as i32 {
            let n = ((b * w as i32 + a) * 4) as usize;
            let (to, k) = if shade > 0.0 { ([120.0, 80.0, 20.0], shade.min(1.0)) } else { ([255.0; 3], -shade) };
            *o = [0, 1, 2, 3].map(|q| if q < 3 { mix(from[n + q] as f64, to[q], k) as u8 } else { 255 });
        }
    });
    g.only_chat();
    g.with(|g| {
        g.shift(right - WIDE * open, top - amp);
        g.scale(1.0 / kx, 1.0 / ky);
        g.px(&out, 0.0, 0.0, 1.0);
    });
    g.line(&[(right, top + 2.0), (px * CP - 2.0, py * CP + 8.0), (right, top + tall - 2.0)], 0x7A4A24, 2.5);
}

// ---- the leader

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, h) = (EYES, lead(t, cx));
    e.roll = h.roll;
    e.size = 1.0 + 0.13 * h.up * (1.0 - h.home);
    e.x = keys(t, &[(1.2, 0.0), (1.4, 9.0), (LIFT - 0.1, 9.0), (LIFT + 0.1, 0.0)]);
    e.y = -7.0 * keys(t, &[(1.2, 0.0), (1.4, 1.0), (LIFT - 0.1, 1.0), (LIFT + 0.1, 0.0)]) + 9.0 * keys(t, &[(2.7, 0.0), (2.9, 1.0), (3.5, 1.0), (3.7, 0.0)]);
    e.lid = 0.34 * keys(t, &[(1.35, 0.0), (1.5, 1.0), (LIFT - 0.05, 1.0), (LIFT + 0.05, 0.0)]);
    e.blink(t, 3.6);
    e.joyful(t, FLY + 0.15, 7.4, 0.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(h.at, e, Whose::Lead);
    // (its hands on the string's handle)
    a.held(keys(t, &[(0.85, 0.0), (1.1, 1.0), (6.5, 1.0), (6.8, 0.0)]), |x| {
        for s in [-1.0, 1.0] {
            x.line_by(80.0 + s * 18.0, 58.0, 80.0 + s * 4.0, 38.0, LILAC, 3.0);
        }
        x.rect(70.0, 35.0, 20.0, 4.0, 0xC98A4B);
        x.rect(70.0, 35.0, 20.0, 1.0, 0xFFE0B0);
        for s in [-1.0, 1.0] {
            x.disc(80.0 + s * 5.0, 37.0, 3.0, 0xF4F5FA);
        }
    });
    a
}

// ---- the others

/// A striped cap with a propeller.
fn propeller_cap(x: &mut Px, clock: f64, c: C) {
    let t = tones(c);
    for i in 0..20 {
        let n = i as f64;
        let h = (400.0 - (n * 2.0 - 20.0).powi(2)).sqrt() * 0.7;
        x.rect(60.0 + n * 2.0, 66.0 - h, 2.0, h + 2.0, if i % 4 < 2 { t[2] } else { 0xF4F5FA });
    }
    x.line_by(80.0, 52.0, 80.0, 46.0, 0x23262F, 2.0);
    let w = (12.0 * (clock * 16.0).cos()).abs();
    x.rect(80.0 - w, 44.0, w * 2.0 + 1.0, 3.0, t[3]);
}
/// The sails of a paper windmill, this long from its middle.
fn sails(x: &mut Px, (px, y): (f64, f64), turn: f64, from: i32, far: i32, c: C) {
    for q in 0..4 {
        let (s, z) = (turn + q as f64 * 1.571).sin_cos();
        for n in from..far {
            let rad = n as f64;
            for w in (0..far).map(f64::from).take_while(|w| *w < rad * 0.55) {
                x.dot(px + z * rad - s * w, y + s * rad + z * w, if q % 2 > 0 { c } else { 0xFFE39A });
            }
        }
    }
}
/// A long scarf in the wind, and a windmill on a stick.
fn scarf(x: &mut Px, clock: f64, c: C) {
    let col = |i: i32| if i % 9 < 4 { c } else { 0xF4F5FA };
    for i in 0..46 {
        let n = i as f64;
        x.rect(56.0 - n, 103.0 + 4.0 * (n * 0.2 + clock * 12.0).sin() * (n / 20.0), 1.0, 9.0, col(i));
    }
    for i in 0..48 {
        let n = i as f64;
        x.rect(56.0 + n, 102.0 + 3.0 * (n / 47.0 * PI).sin(), 1.0, 9.0, col(i));
    }
    x.line_by(112.0, 130.0, 114.0, 94.0, 0xC98A4B, 2.0);
    sails(x, (114.0, 90.0), clock * 11.0, 2, 16, c);
    x.disc(114.0, 90.0, 2.0, 0x23262F);
}
fn ear_hat(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 67.0, &[(-20.0, 1.0), (-19.0, -9.0), (-9.0, -16.0), (9.0, -16.0), (19.0, -9.0), (20.0, 1.0)], &t);
    for s in [-20.0, 20.0] {
        x.plate(80.0 + s, 68.0, &[(-4.0, -3.0), (4.0, -3.0), (3.0, 14.0), (-3.0, 14.0)], &t);
    }
}
/// A small kite that does figures of eight.
fn small_kite(x: &mut Px, t: f64, c: C) {
    let a = t * 3.4;
    let (px, y) = (36.0 + 16.0 * a.cos(), 48.0 + 12.0 * (a * 2.0).sin());
    x.line(66.0, 106.0, px, y + 8.0, 0xFFFFFF);
    kite(x, px, y, a.sin() * 1.2, 0.55, [c, 0xF4F5FA]);
    for i in 1..6 {
        let n = i as f64;
        x.rect(px + 3.0 * (t * 9.0 + n).sin() + n * 2.0, y + 13.0 + n * 3.0, 3.0, 2.0, if i % 2 > 0 { c } else { 0xFFE39A });
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    let h = lead(t.min(FLY), cx);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c, up) = (i as f64, HATS[i], h.up);
        let part = match i {
            // (this one has got hold of the leader, and goes up too)
            0 => {
                let a = t.min(FLY);
                let x = mix(334.0, h.at.x + 16.0 * (a * 2.6 - 0.7).sin() * up, up);
                let y = 16.0 * keys(t, &[(FLY, 0.0), (5.9, 1.0)]) + mix(462.0, h.at.y + 74.0 + 4.0 * (a * 3.4 - 0.6).sin() * up, up);
                Part { a: 0.75, b: 5.95, at: Some((x, y, 0.4)), look: Some((230.0, 300.0)), ..PART }
            }
            1 => Part { a: 0.9, b: 5.7, at: Some((70.0 + 7.0 * (t * 1.9).sin(), 456.0, 0.42)), way: (1, 2), look: Some((240.0, 330.0)), ..PART },
            2 => Part { a: 1.0, b: 5.6, at: Some((404.0, 466.0, 0.4)), look: Some((300.0 + 40.0 * (t * 3.4).cos(), 360.0)), ..PART },
            _ => Part { a: 0.9, b: 6.3, ..PART },
        };
        let (k, on) = part.join(q, t, cx, i);
        if i == 0 {
            q.e.roll = 0.22 * k * up * (t * 2.6 - 0.8).sin();
            q.e.size = 1.0 + 0.1 * k * up;
        } else if i > 2 {
            q.e.x -= k * 5.0;
            q.e.y -= k * 2.0 * (t * 3.0 + n).sin();
        }
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        match i {
            0 => {
                q.hat(on, move |x| propeller_cap(x, clock, c));
                q.held(on, move |x| {
                    for s in [-1.0, 1.0].into_iter().filter(|_| up > 0.3) {
                        x.line_by(80.0 + s * 14.0, 62.0, 80.0 + s * 7.0, 30.0, c, 3.0);
                    }
                });
            }
            1 => q.held(on, move |x| scarf(x, clock, c)),
            2 => {
                q.hat(on, move |x| ear_hat(x, c));
                q.held(on, move |x| small_kite(x, t, c));
            }
            _ => q.held(on, move |x| {
                sails(x, (80.0, 102.0), clock * (9.0 + n), 1, 11, c);
                x.disc(80.0, 102.0, 1.6, 0x23262F);
            }),
        }
    }
}
