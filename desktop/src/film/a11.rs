//! Who Pulled The Plug?: something has dropped off the Wi-Fi. The chat goes dark, and the leader follows the loose cable to its
//! other end by the light of a torch on its head. The others come with a torch or light candles. Then the plug goes in.
//!
//! That it's back is only said if the words have a part for it, after an empty line.

use super::a09::{path, tune, wear};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use crate::grp::update::pen::rgb;
use std::rc::Rc;
use tiny_skia::{Color, FillRule, GradientStop, Paint, PathBuilder, Point, RadialGradient, SpreadMode, Transform};

const JOIN: f64 = 4.95;
const LOOK: f64 = 3.55;
const OUT: f64 = 7.95;
/// Where the one that's gone stands, in squares, and its colour.
const BOT: (f64, f64) = (126.0, 160.0);
const MINT: C = 0x7FE0A8;
const WARM: C = 0xFFECAA;
const LOOSE: [C; 3] = [0xFFF1B8, 0xFFC740, 0x94BEFF];

pub const SCENE: Scene = Scene {
    id: "A11",
    name: "Who Pulled The Plug?",
    when: When::Offline,
    len: |_| 9.0,
    wait: Some((3.0, 3.5)),
    read: 0.45,
    tidy: false,
    sounds: |_| {
        let mut l = vec![(200.0, 420.0, 60.0, 600.0, 0.16, Sine)];
        l.extend(bing_at(0.35, 440.0));
        l.extend([(700.0, 2600.0, 900.0, 60.0, 0.1, Hiss), (1000.0, 1500.0, 1500.0, 25.0, 0.1, Hiss), (1450.0, 2600.0, 900.0, 70.0, 0.08, Hiss), (2300.0, 2600.0, 900.0, 70.0, 0.08, Hiss), (3150.0, 2600.0, 900.0, 70.0, 0.08, Hiss)]);
        l.extend(pop(LOOK));
        l.push((4400.0, 300.0, 420.0, 350.0, 0.07, Sine));
        l.extend(thud(JOIN));
        l.push((JOIN * 1000.0 + 40.0, 110.0, 440.0, 700.0, 0.14, Sine));
        l.extend(tune(5.35, &[523.0, 784.0, 1047.0], 0.12, 120.0, Square));
        l.push((7850.0, 500.0, 1500.0, 60.0, 0.18, Sine));
        l.extend(whoosh(OUT, true, 500.0));
        l
    },
    sample: || Said::new("BOT OFFLINE", "Kitchen bot has lost its Wi-Fi\n\nKitchen bot is back", &["Look", "Dismiss"], true),
    paint,
    words: |t, cx, g| {
        let after = if parts(&cx.said).1.is_empty() { 0.75 } else { 0.3 };
        g.all_by(|i| {
            let low = if i < 2 { after } else { 0.75 };
            let u = t - JOIN - 0.1 - i as f64 * 0.09;
            (keys(t, &[(0.4, 1.0), (0.7, 0.75), (JOIN + 0.2, 0.75), (JOIN + 0.5, low), (OUT + 0.2, low), (OUT + 0.6, 1.0)]), if u > 0.0 { 4.0 * (-u * 5.0).exp() * (u * 26.0).sin() } else { 0.0 }, 0.0)
        });
    },
    mid: Some(night),
    actor,
    extras: Some(|t, _| {
        let mut e = EYES;
        e.open = keys(t, &[(JOIN + 0.3, 0.06), (JOIN + 0.65, 1.0)]);
        e.joyful(t, 5.8, OUT, 8.0);
        e.blink(t, 5.6);
        if t < JOIN + 0.3 {
            e.y += 8.0;
        }
        if low(t) < 69.0 { vec![Actor::at(Spot { x: BOT.0 * CP, y: (158.0 + low(t)) * CP, s: 0.36 }, e, Whose::Extra(MINT))] } else { vec![] }
    }),
    team: Some(team),
    top: Some(|t, cx, g| {
        let (gone, back) = parts(&cx.said);
        g.card(&gone, 14.0, 134.0, 420.0, keys(t, &[(0.18, 0.0), (0.42, 1.0), (JOIN - 0.35, 1.0), (JOIN - 0.05, 0.0)]), cx.press(t, LOOK, LOOK + 0.28), t < JOIN - 0.3);
        if !back.is_empty() {
            let back = Said::new("BACK ONLINE", back, &["Done"], false);
            g.card(&back, 14.0, 134.0, 420.0, keys(t, &[(JOIN + 0.2, 0.0), (JOIN + 0.5, 1.0), (OUT + 0.05, 1.0), (OUT + 0.35, 0.0)]), cx.press(t, 7.75, 8.0), false);
        }
    }),
    shake: |t| jolt(t, JOIN, 3.0, 10.0),
    shelf: Some(|t, _, x| rings(x, t, 36.0, BLACK)),
    ..USUAL
};
/// What's said at first, and what's said once it's back (what comes after an empty line, if there is one).
fn parts(said: &Said) -> (Said, &str) {
    let (gone, back) = said.text.split_once("\n\n").unwrap_or((&said.text, ""));
    (Said { text: gone.into(), ..said.clone() }, back.trim())
}

// ---- the two ends, and who had them
fn plug_top() -> Rc<Pic> {
    pic("a11 plug", 22, 30, (11.0, 3.0), |x| {
        x.rect(-2.0, -3.0, 4.0, 5.0, 0x23252D);
        x.plate(0.0, 0.0, &[(-6.0, 1.0), (6.0, 1.0), (9.0, 6.0), (9.0, 17.0), (-9.0, 17.0), (-9.0, 6.0)], &tones(0xE8E3D2));
        x.rect(-5.0, 8.0, 10.0, 1.0, 0xA79F88);
        x.rect(-5.0, 11.0, 10.0, 1.0, 0xA79F88);
        for q in [-6.0, 4.0] {
            x.rect(q, 17.0, 3.0, 7.0, 0xD9A52B);
            x.rect(q, 17.0, 1.0, 7.0, 0xFFE9A6);
        }
    })
}
fn socket() -> Rc<Pic> {
    pic("a11 socket", 26, 26, (13.0, 6.0), |x| {
        x.plate(0.0, 0.0, &[(-10.0, 0.0), (10.0, 0.0), (10.0, 11.0), (6.0, 16.0), (-6.0, 16.0), (-10.0, 11.0)], &tones(0x40907F));
        x.rect(-9.0, 0.0, 18.0, 2.0, 0x9FE6D4);
        x.rect(-6.0, 0.0, 3.0, 3.0, 0x07100E);
        x.rect(4.0, 0.0, 3.0, 3.0, 0x07100E);
        x.rect(-2.0, 15.0, 4.0, 4.0, 0x23252D);
    })
}
fn small_bot() -> Rc<Pic> {
    pic("a11 bot", 56, 58, (28.0, 29.0), |x| {
        x.plate(0.0, 0.0, &[(-17.0, 20.0), (17.0, 20.0), (21.0, 28.0), (-21.0, 28.0)], &tones(0x3A3F50));
        x.plate(0.0, 0.0, &[(-20.0, -24.0), (20.0, -24.0), (25.0, -19.0), (25.0, 16.0), (20.0, 21.0), (-20.0, 21.0), (-25.0, 16.0), (-25.0, -19.0)], &tones(0x4A4F63));
        x.plate(0.0, 0.0, &[(-17.0, -20.0), (17.0, -20.0), (21.0, -16.0), (21.0, 13.0), (17.0, 17.0), (-17.0, 17.0), (-21.0, 13.0), (-21.0, -16.0)], &[0, 0, 0, 0, 0x1A1C24]);
    })
}
/// A torch on a band round the head.
fn torch(c: C) -> Rc<Pic> {
    pic(&format!("a11 torch{c}"), 64, 30, (32.0, 30.0), |x| {
        for i in -26..27 {
            let y = -17.0 - 6.0 * (1.0 - (i as f64 / 27.0).powi(2)).sqrt();
            x.rect(i as f64, y, 1.0, 4.0, if i % 6 < 2 { c } else { 0x3A3F50 });
            x.dot(i as f64, y, 0x8A93AA);
        }
        for (dx, dy, rad, c) in [(0.0, -21.0, 7.5, 0x14161F), (0.0, -21.0, 6.5, 0x8A93AA), (0.0, -21.0, 5.0, 0xC9A64A), (-1.0, -22.0, 3.6, 0xFFF1B8), (-1.4, -22.6, 1.8, 0xFFFFFF)] {
            x.disc(dx, dy, rad, c);
        }
    })
}
/// A cable from the first of these to the last, bent towards the other two.
fn cable(x: &mut Px, l: [(f64, f64); 4], c: C) {
    for (w, c, dx) in [(3.0, dark(c, 0.35), 0.0), (1.0, light(c, 0.35), 1.0)] {
        let mut o = l[0];
        for i in 0..=46 {
            let u = i as f64 / 46.0;
            let v = 1.0 - u;
            let at = |k: fn((f64, f64)) -> f64| v * v * v * k(l[0]) + 3.0 * v * v * u * k(l[1]) + 3.0 * v * u * u * k(l[2]) + u * u * u * k(l[3]);
            let q = (at(|p| p.0), at(|p| p.1));
            x.line_by(o.0 - dx, o.1, q.0 - dx, q.1, c, w);
            o = q;
        }
    }
}
/// Where the loose end hangs (it swings), in squares, and where the other one is.
fn plug(t: f64, c: f64) -> (f64, f64) {
    let s = keys(t, &[(0.5, 1.0), (4.0, 0.4), (4.4, 0.0)]);
    (keys(t, &[(0.35, 34.0), (0.7, 46.0), (4.1, 46.0), (4.75, 58.0)]) + 7.0 * s * (c * 2.3).sin(), keys(t, &[(0.35, 20.0), (0.75, 108.0), (0.95, 101.0), (1.1, 104.0), (4.1, 104.0), (JOIN - 0.25, 118.0), (JOIN - 0.12, 112.0), (JOIN, 123.0), (OUT, 123.0), (OUT + 0.55, -40.0)]))
}
fn sock(t: f64) -> (f64, f64) {
    (keys(t, &[(0.3, -20.0), (0.8, 34.0), (4.1, 34.0), (4.75, 58.0)]), keys(t, &[(4.1, 170.0), (JOIN - 0.25, 148.0), (JOIN - 0.12, 152.0), (JOIN, 142.0), (OUT, 142.0), (OUT + 0.45, 230.0)]))
}
/// How far down the one that's gone still is, or is again.
fn low(t: f64) -> f64 {
    keys(t, &[(0.3, 70.0), (0.85, 0.0), (OUT, 0.0), (OUT + 0.55, 74.0)])
}
fn rings(x: &mut Px, t: f64, down: f64, paper: C) {
    for i in 0..3 {
        let u = (t - JOIN - i as f64 * 0.14) / 0.95;
        if u > 0.0 && u < 1.0 {
            x.ring_by(58.0, 142.0 + down, (10.0 + 150.0 * u, 10.0 + 150.0 * u), blend(0x6BFFD0, paper, u), 2.0);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let d = low(t);
    if d < 70.0 {
        let (p, s, m) = (plug(t, cx.c), sock(t), &mut l.m);
        cable(m, [(BOT.0, 188.0 + d), (96.0, 196.0 + d), (s.0 - 30.0, 196.0 + d), (s.0, s.1 + 19.0 + if t < 2.0 { d } else { 0.0 })], 0x40907F);
        m.stamp(&small_bot(), BOT.0, BOT.1 + d);
        m.stamp(&socket(), s.0, s.1 + if t < 2.0 { d } else { 0.0 });
        cable(m, [(30.0, 40.0), (24.0, 70.0), (p.0 - 8.0, p.1 - 40.0), (p.0, p.1 - 2.0)], 0xC9BFA6);
        m.stamp(&plug_top(), p.0, p.1);
        signal(m, t, BOT.0, 125.0 + d);
        // sparks from the loose end, small and few; while it waits there are some now and then
        for a in [0.7, 1.45, 2.3] {
            let p = plug(a, a);
            l.f.burst(t, a, (p.0, p.1 + 25.0), 14, 42.0, &LOOSE, 0.55, 90.0, r(a * 10.0));
        }
        if t > 2.9 && t < 3.9 {
            let ago = (cx.c - 3.15).rem_euclid(1.7);
            let p = plug(3.15, cx.c - ago);
            l.f.burst(ago, 0.0, (p.0, p.1 + 25.0), 14, 42.0, &LOOSE, 0.55, 90.0, 32.0);
        }
        l.f.burst(t, JOIN, (58.0, 142.0), 30, 70.0, &[0xFFF1B8, 0x40D6BF, 0xFFC740], 0.7, 40.0, 9.0);
    }
    l.m.clear(0.0, 0.0, 160.0, 44.0);
    rings(&mut l.b, t, 0.0, PAPER);
}
/// The Wi-Fi sign over it: crossed out, then one wave after another is back.
fn signal(x: &mut Px, t: f64, px: f64, y: f64) {
    let off = t < JOIN;
    for q in 0..3 {
        let on = !off && t > JOIN + 0.35 + q as f64 * 0.16;
        let rad = q as f64 * 4.0 + 3.0;
        for i in -7..=7 {
            let (s, c) = (-PI / 2.0 + i as f64 * 0.11).sin_cos();
            x.rect(px + c * rad, y + s * rad, 2.0, 2.0, if on { 0x6BFF9A } else if off { 0x6A3A42 } else { 0x3A3F50 });
        }
    }
    x.disc(px, y, 1.6, if t > JOIN + 0.35 { 0x6BFF9A } else { 0x6A3A42 });
    if off {
        for i in -5..=5 {
            let i = i as f64;
            x.rect(px + i, y - 6.0 + i, 2.0, 1.0, 0xFF4A4A);
            x.rect(px + i, y - 6.0 - i, 2.0, 1.0, 0xFF4A4A);
        }
    }
}

// ---- the dark, and what lights it up
/// Light from here that way: `w` to each side (in radians), `far`, and gone from `hold` of that on.
struct Beam {
    at: (f64, f64),
    way: f64,
    w: f64,
    far: f64,
    hold: f64,
    a: f64,
}
impl Beam {
    /// How much of the dark it takes away here.
    fn here(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.at.0, y - self.at.1);
        let d = dx.hypot(dy);
        if d >= self.far {
            return 0.0;
        }
        let off = (dy.atan2(dx) - self.way + PI).rem_euclid(TAU) - PI;
        let edge = cl((self.w - off.abs()) * d + 0.5);
        let u = cl((d - 2.0) / (self.far - 2.0));
        self.a * edge * (1.0 - cl((u - self.hold) / (1.0 - self.hold)))
    }
}
/// The warm light in the air, in the box's units: how strong in the middle and at `hold`.
fn haze(g: &mut G, (x, y): (f64, f64), way: f64, far: f64, a: [f64; 2], hold: f64) {
    let mut b = PathBuilder::new();
    b.move_to(x as f32, y as f32);
    for i in -8..=8 {
        let (s, c) = (way + 0.42 * i as f64 / 8.0).sin_cos();
        b.line_to((x + far * c) as f32, (y + far * s) as f32);
    }
    b.close();
    let (r, gr, bl) = rgb(WARM);
    let tone = |a: f64| Color::from_rgba8(r, gr, bl, (cl(a) * 255.0) as u8);
    let stops = vec![GradientStop::new(0.0, tone(a[0])), GradientStop::new(hold as f32, tone(a[1])), GradientStop::new(1.0, tone(0.0))];
    let mid = Point::from_xy(x as f32, y as f32);
    if let (Some(p), Some(shader)) = (b.finish(), RadialGradient::new(mid, mid, far as f32, stops, SpreadMode::Pad, Transform::identity())) {
        let at = g.p.at;
        g.p.pm.fill_path(&p, &Paint { shader, ..Paint::default() }, FillRule::Winding, at, None);
    }
}
fn night(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(0.2, 0.0), (0.38, 0.5), (0.5, 0.28), (0.8, 0.86)]);
    let back = keys(t, &[(JOIN, 0.0), (JOIN + 0.9, 1.0)]);
    if k <= 0.0 || back >= 1.0 {
        return;
    }
    let (a, q, b, s) = (hunt(t, cx), aim(t), helper(t, cx), sock(t));
    let on = keys(t, &[(1.0, 0.0), (1.15, 1.0)]);
    let also = if cx.team { keys(t, &[(1.75, 0.0), (2.0, 1.0)]) } else { 0.0 };
    let lamp = (a.x, a.y - 65.0 * a.s);
    let (way, far) = ((q.1 - lamp.1).atan2(q.0 - lamp.0), (q.0 - lamp.0).hypot(q.1 - lamp.1));
    let two = (b.0, b.1 - 24.0);
    let way2 = (s.1 + 6.0 - two.1 / CP).atan2(s.0 - two.0 / CP);
    let mut l = vec![];
    if on > 0.0 {
        l.extend([(0.52, 0.3), (0.4, 0.4), (0.3, 0.55)].map(|(w, a)| Beam { at: (lamp.0 / CP, lamp.1 / CP), way, w, far: far / CP + 30.0, hold: 0.7, a: a * on }));
    }
    if also > 0.0 {
        l.extend([(0.6, 0.35), (0.42, 0.6)].map(|(w, a)| Beam { at: (two.0 / CP, two.1 / CP), way: way2, w, far: 46.0, hold: 0.6, a: a * also }));
    }
    // candles
    let glows: Vec<_> = (1..cx.others()).map(|i| {
        let n = i as f64;
        (if i == 1 { (415.0 / CP, 336.0 / CP) } else { ((cx.seats[i].x + 30.0) / CP, 2.0) }, 24.0 + 1.5 * (cx.c * 13.0 + n).sin(), 0.75 * keys(t, &[(1.3 + n * 0.12, 0.0), (1.5 + n * 0.12, 1.0)]))
    }).filter(|c| c.2 > 0.0).collect();
    let up = if cx.team { SHELF } else { 0 };
    let mut x = Px::new(SW, SH + up);
    x.every(|i, j, c| {
        let (px, y) = (i as f64 + 0.5, (j - up) as f64 + 0.5);
        let mut a = k;
        for b in &l {
            a *= 1.0 - b.here(px, y);
        }
        for ((gx, gy), rad, o) in &glows {
            a *= 1.0 - o * (1.0 - cl(((px - gx).hypot(y - gy) - 1.0) / (rad - 1.0)));
        }
        if back > 0.0 {
            let (rad, d) = (230.0 * back, (px - 58.0).hypot(y - 142.0));
            let from = (rad - 26.0).max(0.0);
            a *= cl((d - from) / (rad + 8.0 - from));
        }
        *c = [r(4.0 * a) as u8, r(5.0 * a) as u8, r(12.0 * a) as u8, r(255.0 * a) as u8];
    });
    let left = 1.0 - back * 2.0;
    if also > 0.0 && left > 0.0 {
        haze(g, two, way2, 125.0, [0.4 * also * left, 0.14 * also * left], 0.7);
    }
    if on > 0.0 && left > 0.0 {
        haze(g, lamp, way, far + 84.0, [0.42 * on * left, 0.13 * on * left], 0.75);
    }
    g.full(&x);
}

// ---- who's there
/// The leader's way along the cable, and what it points its torch at.
fn hunt(t: f64, cx: &Cx) -> Spot {
    let p = |x, y, s| Spot { x, y, s };
    path(t, &[(0.95, cx.home), (1.9, p(330.0, 330.0, 0.6)), (2.15, p(330.0, 330.0, 0.6)), (2.95, p(236.0, 322.0, 0.6)), (3.6, p(236.0, 322.0, 0.6)), (4.25, p(226.0, 452.0, 0.6)), (4.35, p(226.0, 452.0, 0.6)), (4.8, p(244.0, 392.0, 0.6)), (5.35, p(244.0, 392.0, 0.6)), (5.95, p(216.0, 476.0, 0.56)), (OUT, p(216.0, 476.0, 0.56)), (OUT + 0.85, cx.home)])
}
fn aim(t: f64) -> (f64, f64) {
    (keys(t, &[(0.9, 330.0), (1.9, 300.0), (2.1, 300.0), (2.9, 130.0), (3.6, 130.0), (4.2, 96.0), (4.4, 96.0), (4.8, 160.0)]), keys(t, &[(0.9, 240.0), (1.9, 470.0), (2.1, 470.0), (2.9, 320.0), (3.6, 320.0), (4.2, 490.0), (4.4, 490.0), (4.8, 390.0)]))
}
/// The one that brings the other end up.
fn helper(t: f64, cx: &Cx) -> (f64, f64) {
    (keys(t, &[(1.0, cx.home.x), (1.9, 42.0), (4.1, 42.0), (4.75, 102.0), (5.5, 102.0)]), keys(t, &[(1.0, 1.0), (1.9, 478.0), (4.1, 478.0), (4.75, 424.0), (5.5, 424.0)]))
}
fn candle(x: &mut Px, px: f64, y: f64, c: f64, on: f64) {
    x.rect(px - 6.0, y, 13.0, 2.0, 0xC9921A);
    x.rect(px - 5.0, y, 8.0, 1.0, 0xFFE08A);
    x.rect(px - 2.0, y - 13.0, 5.0, 13.0, 0xC9BFA6);
    x.rect(px - 2.0, y - 13.0, 3.0, 13.0, 0xF5EFDC);
    x.rect(px, y - 15.0, 1.0, 2.0, 0x23252D);
    if on > 0.0 {
        let s = (c * 15.0 + px).sin() * 0.6;
        x.oval(px + 0.5 + s * 0.4, y - 18.0, 2.6 * on, 4.2 * on, 0xFF9A2E);
        x.oval(px + 0.5, y - 17.0, 1.4 * on, 2.4 * on, 0xFFF1B8);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, p, q) = (EYES, hunt(t, cx), aim(t));
    let w = keys(t, &[(1.2, 0.0), (1.6, 1.0), (JOIN, 1.0), (5.2, 0.0)]);
    e.x += w * 12.0 * ((q.0 - p.x) / 90.0).tanh();
    e.y += w * 8.0 * ((q.1 - p.y) / 90.0).tanh();
    e.size = 1.0 + 0.1 * keys(t, &[(0.3, 0.0), (0.5, 1.0), (0.9, 0.0)]);
    if t > 0.3 && t < 1.0 {
        e.x += 6.0 * ((t - 0.3) / 0.7 * TAU).sin();
    }
    e.h = 1.0 - 0.4 * keys(t, &[(4.45, 0.0), (4.7, 1.0), (JOIN, 1.0), (JOIN + 0.2, 0.0)]);
    e.blink(t, 2.1);
    e.x += 11.0 * keys(t, &[(5.7, 0.0), (6.0, 1.0), (7.6, 1.0), (7.8, 0.0)]);
    e.joyful(t, 5.15, 5.55, 9.0);
    e.joyful(t, 6.3, OUT - 0.2, 8.0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| wear(x, &torch(0xD8323F), cl((t - 0.75) / 0.3).min(1.0 - cl((t - 5.2) / 0.4)))));
    a
}
/// One has a torch too, finds the other end and brings it up to be joined; one keeps the sleeping one company with a candle;
/// the rest light candles on the shelf, and blow them out when the light is back.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        if i == 0 {
            let k = keys(t, &[(1.0, 0.0), (1.9, 1.0), (OUT - 0.05, 1.0), (OUT + 0.8, 0.0)]);
            let (px, y) = if t < 1.9 { (42.0, 478.0) } else { helper(t, cx) };
            q.near(cx, i, k, px, y, 0.36, 0.0, 1);
            let s = sock(t);
            q.look(k * (1.0 - q.e.joy) * keys(t, &[(5.6, 1.0), (5.9, 0.0)]), s.0 * CP, s.1 * CP + 10.0);
            q.e.h *= 1.0 - 0.4 * keys(t, &[(4.45, 0.0), (4.7, 1.0), (JOIN, 1.0), (JOIN + 0.2, 0.0)]);
            let e = q.e;
            q.over = Some(Box::new(move |x| don(x, &e, worn(t, 0.85, 5.25, 0), |x| x.stamp(&torch(c), 80.0, 80.0))));
            continue;
        }
        if i == 1 {
            let k = keys(t, &[(0.95, 0.0), (1.85, 1.0), (OUT, 1.0), (OUT + 0.85, 0.0)]);
            q.near(cx, i, k, 415.0, 286.0, 0.32, 0.0, 2);
            if t < JOIN + 0.4 {
                q.look(k, 372.0, 440.0);
                q.e.lid = q.e.lid.max(0.22 * keys(t, &[(2.2, 0.0), (2.5, 1.0), (JOIN, 1.0), (JOIN + 0.2, 0.0)]));
            } else {
                q.e.y += k * 8.0 * (1.0 - q.e.joy);
            }
        }
        let puff = keys(t, &[(5.45 + n * 0.08, 0.0), (5.6 + n * 0.08, 1.0), (5.8 + n * 0.08, 0.0)]);
        let on = keys(t, &[(1.3 + n * 0.12, 0.0), (1.5 + n * 0.12, 1.0), (5.62 + n * 0.08, 1.0), (5.7 + n * 0.08, 0.0)]);
        if puff > 0.0 {
            q.e.joy *= 1.0 - puff;
            q.e.h *= 1.0 - 0.4 * puff;
            q.e.x += 10.0 * puff;
            q.e.y += 6.0 * puff;
        }
        let now = cx.c + n;
        q.over = Some(Box::new(move |x| {
            let (px, y) = if i == 1 { (82.0, 120.0) } else { (113.0, 100.0) };
            don_from(x, &EYES, worn(t, 1.05, 6.5, i), 12.0, |x| {
                candle(x, px, y, now, on);
                let a = 5.66 + n * 0.08;
                if t > a && t < a + 0.8 {
                    x.steam(t, a, (px, y - 17.0), (4.0, -16.0), 0.6, 5, [0xC9CBDA, 0x8D8FA8], n);
                }
            });
        }));
    }
}
