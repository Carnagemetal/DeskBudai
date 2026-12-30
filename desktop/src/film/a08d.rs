//! Order In Court: Claude Code asks for something, and there it is in the dock, knees knocking. The gavel stays down until the
//! button is pressed. Allowed: it jumps for joy. Not today: it's sent off with a cup of tea. The gavel loses its head either way.
//! One of the others takes it all down, one has the book, and the rest hold up papers.

use super::a04::idle;
use super::a08::verdict;
use super::a08b::{Job, block, chat_only, dimmed, dressed, gasp, hand, mug, question, question_tall, shape, shut, tune, worn_by};
use super::a09::path;
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE};
use std::rc::Rc;

/// The answer, and the two blows.
const ASK: f64 = 5.0;
const HITS: [f64; 2] = [5.55, 6.0];
/// When the head of the gavel gets to the scales, and the tea to whoever it's for.
const DING: f64 = 6.48;
const TEA: f64 = 6.35;
/// The top of the bench.
const BENCH: f64 = 150.0;
const PAPER_OLD: C = 0xF1EBDA;
const INK: C = 0x4A4438;
const LAMP: C = 0x6BFF9A;

pub const SCENE: Scene = Scene {
    id: "A8D",
    name: "Order In Court",
    when: When::Allow,
    len: |_| 9.0,
    wait: Some((3.6, 4.95)),
    read: 0.95,
    tidy: false,
    sounds,
    sample: || Said::new("Claude Code v. your files", "May it change src/web/app.js?", &["Allow", "Deny"], false),
    jolt: Some(|t, cx| HITS.iter().filter(|a| t > **a && cx.pressed.is_some()).map(|a| 3.0 * (-(t - a) * 9.0).exp()).sum()),
    words: |t, _, g| dimmed(t, g, (0.3, 0.7, 7.5, 8.1), 0.1),
    paint,
    actor,
    team: Some(team),
    top: Some(|t, cx, g| question(g, shut(t, 0.6, 0.95, ASK), shut(t, 0.75, 1.05, ASK), cx.press(t, ASK, ASK + 0.3))),
    ..USUAL
};

fn sounds(cx: &Cx) -> Notes {
    let mut l = vec![(300.0, 110.0, 115.0, 600.0, 0.08, Sine)];
    l.extend(bing_at(1.0, 784.0));
    l.extend((0..6).map(|i| (1900.0 + i as f64 * 520.0, 900.0, 880.0, 30.0, 0.05, Square)));
    if verdict(cx).is_some() {
        l.extend(pop(ASK));
        l.extend(HITS.iter().flat_map(|a| [(a * 1000.0, 260.0, 90.0, 160.0, 0.3, Sine), (a * 1000.0, 1800.0, 500.0, 70.0, 0.2, Hiss)]));
        l.extend([(6080.0, 900.0, 1700.0, 380.0, 0.08, Sine), (6480.0, 1568.0, 1560.0, 700.0, 0.14, Sine)]);
        l.extend(tune(6.2, &[659.0, 784.0, 988.0, 1319.0], 0.1, 100.0, Square));
    }
    l
}

// --------------------------------------------------------------------------------------- the court ---

fn court() -> Rc<Pic> {
    pic("A8Dcourt", 160, 150, (0.0, 0.0), |x| {
        panelling(x);
        for i in (4..160).step_by(26).map(f64::from) {
            block(x, i, 46.0, 22.0, 60.0, 0x5E3428);
            block(x, i + 3.0, 50.0, 16.0, 24.0, 0x70402E);
            block(x, i + 3.0, 78.0, 16.0, 24.0, 0x70402E);
        }
        x.rect(0.0, 40.0, 160.0, 4.0, 0x8A5636);
        x.rect(0.0, 40.0, 160.0, 1.0, 0xC98A54);
        for a in [24.0, 128.0] {
            shape(x, a, 46.0, &[(0.0, 0.0), (10.0, 0.0), (10.0, 40.0), (5.0, 34.0), (0.0, 40.0)], 0x2F5A8A);
            x.rect(a + 4.0, 56.0, 3.0, 8.0, GOLD);
        }
    })
}
/// The plain wall behind it, with a little grain at the top.
fn panelling(x: &mut Px) {
    const WALL: C = 0x4E2A20;
    let (d, l) = (dark(WALL, 0.28), light(WALL, 0.14));
    x.rect(0.0, 0.0, 160.0, 150.0, WALL);
    x.rect(0.0, 0.0, 160.0, 1.0, d);
    x.rect(0.0, 1.0, 160.0, 1.0, l);
    for i in (0..12).map(f64::from) {
        let (a, b) = (rnd(i * 7.0) * 160.0, 6.0 + rnd(i) * 16.0);
        x.rect(a, 3.0 + r(rnd(i * 3.0) * 145.0), b.min(159.0 - a), 1.0, if rnd(i) > 0.5 { d } else { l });
    }
    x.rect(rnd(5.0) * 160.0, 0.0, 1.0, 150.0, d);
}
/// What wants to be let through: a little screen on two legs, `h` off the floor.
fn request(x: &mut Px, px: f64, foot: f64, c: f64, h: f64, happy: bool) {
    let y = foot - h;
    for q in [-1.0, 1.0] {
        x.line_by(px + q * 5.0, y - 7.0, px + q * 5.0 + if h > 1.0 { q * 2.0 } else { 0.0 }, y - 1.0, 0x8A93A8, 2.0);
        x.rect(px + q * 5.0 - if q > 0.0 { 2.0 } else { 3.0 }, y - 1.0, 5.0, 2.0, 0xC6CDE0);
    }
    block(x, px - 13.0, y - 30.0, 26.0, 23.0, 0xC6CDE0);
    x.rect(px - 11.0, y - 28.0, 22.0, 18.0, 0x12201A);
    if happy {
        for q in [-5.0, 3.0] {
            x.rect(px + q, y - 20.0, 3.0, 1.0, LAMP);
            x.dot(px + q - 1.0, y - 19.0, LAMP);
            x.dot(px + q + 3.0, y - 19.0, LAMP);
        }
        x.rect(px - 3.0, y - 15.0, 6.0, 1.0, LAMP);
    } else {
        let looks = (c * 2.0).sin();
        x.rect(px - 6.0 + looks, y - 22.0, 2.0, 4.0, LAMP);
        x.rect(px + 4.0 + looks, y - 22.0, 2.0, 4.0, LAMP);
        for i in 0..5 {
            x.rect(px - 5.0 + i as f64 * 2.0, y - 15.0 + (i % 2) as f64, 2.0, 1.0, LAMP);
        }
    }
    let w = if happy { 6.0 * (c * 16.0).sin() } else { 0.0 };
    let arms = if happy { (28.0 + w, 28.0 - w) } else { (14.0, 14.0) };
    x.line_by(px - 13.0, y - 20.0, px - 19.0, y - arms.0, 0x8A93A8, 2.0);
    x.line_by(px + 12.0, y - 20.0, px + 18.0, y - arms.1, 0x8A93A8, 2.0);
}
fn cup(x: &mut Px, px: f64, y: f64, c: f64) {
    shape(x, px - 4.0, y - 7.0, &[(0.0, 0.0), (9.0, 0.0), (9.0, 7.0), (0.0, 7.0)], 0xE8ECF6);
    x.ring(px + 6.0, y - 4.0, 2.6, 0xC6CDE0);
    x.rect(px - 4.0, y - 4.0, 9.0, 1.0, 0x5B8CE8);
    x.rect(px - 3.0, y - 7.0, 7.0, 1.0, 0x8A5A30);
    for i in (0..3).map(f64::from) {
        x.rect(px - 2.0 + i * 2.0 + (c * 4.0 + i).sin(), y - 10.0 - (c * 7.0 + i * 3.0) % 6.0, 1.0, 2.0, 0xEAF6FF);
    }
}
/// The dock, with the request in it till it may go.
fn dock(t: f64, cx: &Cx, l: &mut Layers) {
    let yes = verdict(cx);
    let leaves = keys(t, &[(6.5, 0.0), (7.5, 1.0)]);
    let (x, hop, happy) = match yes {
        Some(true) => (mix(24.0, -26.0, leaves), if t > 5.7 { ((t - 5.7) * 9.0).sin().abs() * 9.0 * (1.0 - leaves * 0.4) } else { 0.0 }, t > HITS[0] + 0.05),
        Some(false) => (mix(24.0, -38.0, leaves), if t > TEA + 0.05 { ((t - TEA - 0.05) * 9.0).sin().abs() * 4.0 } else { 0.0 }, t > TEA),
        None => (24.0, 0.0, false),
    };
    let knees = if t > 1.2 && (yes.is_none() || t < ASK + 0.5) { 0.7 * (cx.c * 38.0).sin() } else { 0.0 };
    request(&mut l.b, x + knees, 178.0, cx.c, hop, happy);
    if yes == Some(false) && t > 5.95 {
        let u = cl((t - 5.95) / (TEA - 5.95));
        cup(&mut l.m, mix(64.0, x + 20.0, u), mix(BENCH - 1.0, 157.0 - hop, u) - 16.0 * (PI * u).sin(), cx.c);
    }
    for i in (0..6).map(f64::from) {
        block(&mut l.m, 4.0 + i * 8.0, 162.0, 3.0, 16.0, 0xA8713A);
    }
    block(&mut l.m, 1.0, 158.0, 48.0, 5.0, 0xC98A54);
    block(&mut l.m, 1.0, 177.0, 48.0, 12.0, 0x7A4A2E);
}
/// Dead level, till the head of the gavel lands in them.
fn scales(t: f64, cx: &Cx, x: &mut Px) {
    const X: f64 = 136.0;
    let u = t - DING + 0.03;
    let k = if verdict(cx).is_some() && u > 0.0 { 0.35 * (-u * 2.0).exp() * (u * 9.0).cos() } else { 0.05 * (cx.c * 1.7).sin() };
    block(x, X - 10.0, 184.0, 20.0, 5.0, 0xC9962E);
    x.rect(X - 1.0, 144.0, 3.0, 40.0, 0xE9B63A);
    x.rect(X - 1.0, 144.0, 1.0, 40.0, 0xFFF1B8);
    x.disc(X, 143.0, 3.0, 0xE9B63A);
    x.line_by(X - 17.0, 148.0 + 17.0 * k, X + 17.0, 148.0 - 17.0 * k, 0xE9B63A, 2.0);
    for s in [-1.0, 1.0] {
        let (a, y) = (X + s * 17.0, 148.0 - s * 17.0 * k);
        x.line(a, y, a - 6.0, y + 15.0, 0xFFE291);
        x.line(a, y, a + 6.0, y + 15.0, 0xFFE291);
        x.oval(a, y + 16.0, 8.0, 3.0, 0xB8860B);
        x.rect(a - 8.0, y + 15.0, 16.0, 1.0, 0xFFF1B8);
    }
}
fn bench(x: &mut Px) {
    block(x, 54.0, BENCH, 54.0, 6.0, 0xB87A48);
    block(x, 57.0, BENCH + 6.0, 48.0, 33.0, 0x7A4A2E);
    block(x, 62.0, BENCH + 11.0, 38.0, 23.0, 0x8A5636);
    for q in [-5.0, 5.0] {
        x.oval(81.0 + q, BENCH + 22.0, 3.0, 5.0, 0xE9D9B0);
    }
    x.oval(99.0, BENCH - 1.0, 8.0, 2.4, 0x5A3420);
}
/// The two blows, and the head of the gavel on its way from the second one to the scales.
fn blows(t: f64, x: &mut Px) {
    for a in HITS.iter().filter(|a| t > HITS[0] && t < **a + 0.3) {
        for i in 0..7 {
            let (s, c) = (PI + i as f64 / 6.0 * PI).sin_cos();
            let rad = 10.0 + 40.0 * (t - a);
            x.rect(99.0 + c * rad, BENCH - 3.0 + s * rad * 0.6, 2.0, 2.0, 0xFFF1B8);
        }
    }
    if t > HITS[1] + 0.03 {
        let u = cl((t - HITS[1] - 0.03) / 0.42);
        let late = (t - DING).max(0.0);
        let y = mix(BENCH - 6.0, 140.0, u) - 26.0 * (PI * u).sin() + 180.0 * late * late;
        if y < 186.0 {
            x.with(|x| {
                x.shift(r(mix(99.0, 136.0, u) + 14.0 * late), r(y));
                x.turn(t * 12.0);
                shape(x, -10.0, -5.0, &[(0.0, 0.0), (21.0, 0.0), (21.0, 11.0), (0.0, 11.0)], 0x7A4A26);
                x.rect(-7.0, -5.0, 2.0, 11.0, GOLD);
                x.rect(7.0, -5.0, 2.0, 11.0, GOLD);
            });
        }
    }
    if t > 6.45 && t < 6.75 {
        for i in 0..8 {
            let (s, c) = (i as f64 / 8.0 * TAU).sin_cos();
            let rad = 6.0 + 36.0 * (t - 6.45);
            x.rect(136.0 + c * rad, 142.0 + s * rad, 2.0, 2.0, 0xFFF1B8);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.25, 0.0), (0.85, 1.0), (7.55, 1.0), (8.15, 0.0)]);
    if on <= 0.0 {
        return;
    }
    l.b.stamp(&court(), 0.0, 42.0);
    dock(t, cx, l);
    scales(t, cx, &mut l.m);
    bench(&mut l.f);
    if let Some(yes) = verdict(cx) {
        blows(t, &mut l.f);
        if t > HITS[0] && t < 7.3 {
            let (word, y, size, c) = if yes { ("ALLOWED", 76.0, if t - HITS[0] < 0.08 { 5.0 } else { 4.0 }, 0xFFF1B8) } else { ("NOT TODAY", 79.0, 3.0, 0xFFD27A) };
            l.m.words(word, 80.0, y, size, c, Some(0x4A1420), drop_in(t, HITS[0], 9.0));
        }
    }
    for x in [&mut l.b, &mut l.m, &mut l.f] {
        chat_only(x);
        x.thin(on);
    }
}

// --------------------------------------------------------------------------------------- everybody ---

/// The judge's: long, and curled all over.
fn wig(x: &mut Px) {
    const CURLS: [(f64, f64, f64); 11] = [(-14.0, -18.0, 8.0), (-4.0, -22.0, 9.0), (7.0, -22.0, 9.0), (16.0, -17.0, 8.0), (-24.0, -9.0, 7.0), (25.0, -9.0, 7.0), (-30.0, 2.0, 7.0), (31.0, 2.0, 7.0), (-31.0, 13.0, 7.0), (32.0, 13.0, 7.0), (-29.0, 24.0, 6.0)];
    let l = || CURLS.iter().copied().chain([(30.0, 24.0, 6.0)]).map(|(a, b, q)| (80.0 + a, 80.0 + b, q));
    for (a, b, q) in l() {
        x.disc(a, b, q + 1.0, 0x8A8296);
    }
    for (a, b, q) in l() {
        x.disc(a, b, q, 0xEDE8F2);
        x.disc(a - 1.0, b - 1.0, q * 0.5, PURE);
        x.ring(a, b, q * 0.62, 0xC9C2D6);
    }
}
/// A short one, a little in one's own colour.
fn small_wig(x: &mut Px, c: C) {
    for (a, b, q) in [(-14.0, -14.0, 6.0), (-5.0, -18.0, 7.0), (6.0, -18.0, 7.0), (15.0, -14.0, 6.0), (-22.0, -7.0, 5.0), (23.0, -7.0, 5.0), (-26.0, 2.0, 4.0), (27.0, 2.0, 4.0)] {
        x.disc(80.0 + a, 80.0 + b, q + 1.0, 0x8A8296);
        x.disc(80.0 + a, 80.0 + b, q, blend(0xEDE8F2, c, 0.22));
        x.disc(79.0 + a, 79.0 + b, q * 0.5, PURE);
    }
}
/// The gavel, held at the end of its handle and turned by `a`. Its head may be off.
fn gavel(x: &mut Px, px: f64, y: f64, a: f64, head: bool) {
    x.with(|x| {
        x.shift(r(px), r(y));
        x.turn(a);
        shape(x, -1.0, 0.0, &[(0.0, 0.0), (4.0, 0.0), (4.0, 26.0), (0.0, 26.0)], 0xA8713A);
        if head {
            shape(x, -10.0, -9.0, &[(0.0, 0.0), (22.0, 0.0), (22.0, 11.0), (0.0, 11.0)], 0x7A4A26);
            x.rect(-7.0, -9.0, 2.0, 11.0, GOLD);
            x.rect(7.0, -9.0, 2.0, 11.0, GOLD);
        }
    });
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let seat = Spot { x: 224.0, y: 366.0, s: 0.54 };
    let p = path(t, &[(0.3, cx.home), (1.1, seat), (7.4, seat), (8.45, cx.home)]);
    // from the dock to the question and back
    let s = ((cx.c - 1.6) * 1.5).sin();
    let k = keys(t, &[(1.6, 0.0), (1.9, 1.0), (ASK, 1.0), (ASK + 0.2, 0.0)]);
    let to = if s < 0.0 { (-13.0, 7.0) } else { (4.0, -8.0) };
    e.x += to.0 * k * cl(s.abs() * 3.0);
    e.y += to.1 * k * cl(s.abs() * 3.0);
    e.lid = 0.26 * k;
    e.blink(cx.c, 2.7);
    e.blink(cx.c, 4.3);
    idle(&mut e, t, cx, 4.95, 1.4);
    let ruled = verdict(cx).is_some();
    if ruled {
        for a in HITS {
            e.y += 11.0 * bump(t, a - 0.04, a + 0.22);
        }
        gasp(&mut e, keys(t, &[(6.08, 0.0), (6.2, 1.0), (6.5, 1.0), (6.7, 0.0)]));
        e.x += 12.0 * keys(t, &[(6.08, 0.0), (6.25, 1.0), (6.7, 1.0), (6.9, 0.0)]);
        e.joyful(t, 6.95, 8.3, 6.0);
    }
    let w = worn_by(t, 0.9, 7.15, 0);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        don_from(x, &EYES, w, 20.0, |x| shape(x, 80.0, 94.0, &[(-13.0, 0.0), (13.0, 0.0), (30.0, 16.0), (34.0, 60.0), (-34.0, 60.0), (-30.0, 16.0)], 0xA8243A));
        mug(x, &e, w);
    }));
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, wig);
        if w <= 0.5 {
            return;
        }
        shape(x, 80.0, 99.0, &[(-3.0, 0.0), (3.0, 0.0), (7.0, 13.0), (1.0, 13.0), (0.0, 6.0), (-1.0, 13.0), (-7.0, 13.0)], PURE);
        let h: f64 = if ruled { HITS.iter().map(|a| keys(t, &[(a - 0.3, 0.0), (a - 0.12, 1.0), (*a, -0.16), (a + 0.2, 0.0)])).sum() } else { 0.0 };
        thinned(x, w, |x| {
            let up = 20.0 * h.max(0.0);
            gavel(x, 112.0 + 8.0 * h, 96.0 - up, 0.95 - 1.25 * h, !ruled || t < HITS[1]);
            hand(x, 98.0 + 8.0 * h, 112.0 - up);
        });
    }));
    a
}
/// It all gets written down, on a machine with paper in it.
fn typewriter(x: &mut Px, c: f64, types: bool) {
    let k = f64::from(types);
    block(x, 56.0, 98.0, 48.0, 14.0, 0x3A4058);
    block(x, 62.0, 88.0, 36.0, 11.0, PAPER_OLD);
    x.rect(66.0, 91.0, 14.0 + 8.0 * ((c * 0.8) % 1.0), 1.0, INK);
    x.rect(66.0, 94.0, 20.0, 1.0, INK);
    for i in 0..8 {
        let down = types && (c * 12.0) as i64 % 8 == i;
        x.rect(60.0 + i as f64 * 5.0, 104.0 + f64::from(down), 3.0, 3.0, 0xE8ECF6);
    }
    hand(x, 64.0 + 4.0 * (c * 22.0).sin() * k, 102.0);
    hand(x, 96.0 + 4.0 * (c * 19.0).cos() * k, 102.0);
}
fn law_book(x: &mut Px) {
    shape(x, 80.0, 96.0, &[(-10.0, 0.0), (10.0, 0.0), (18.0, 24.0), (-18.0, 24.0)], 0x2B2438);
    shape(x, 80.0, 96.0, &[(-4.0, 0.0), (4.0, 0.0), (2.0, 8.0), (-2.0, 8.0)], PURE);
    block(x, 64.0, 104.0, 32.0, 14.0, 0x8E1F30);
    x.rect(68.0, 108.0, 24.0, 1.0, 0xFFE291);
    x.rect(68.0, 111.0, 18.0, 1.0, 0xFFE291);
    hand(x, 64.0, 111.0);
    hand(x, 97.0, 111.0);
}
/// A paper, `a` held up.
fn sheet(x: &mut Px, a: f64) {
    let y = 98.0 - 4.0 * a;
    block(x, 64.0, y, 32.0, 13.0, PAPER_OLD);
    x.rect(68.0, y + 4.0, 20.0, 1.0, INK);
    x.rect(68.0, y + 7.0, 14.0, 1.0, INK);
    hand(x, 63.0, y + 5.0);
    hand(x, 98.0, y + 5.0);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let (clock, ruled) = (cx.c, verdict(cx).is_some());
    // (what they do about the answer)
    let after = |v: f64| if ruled { v } else { 0.0 };
    // (below the question, however long that is)
    let low = (question_tall(cx) - 130.0).max(0.0);
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        let glad = |q: &mut Actor, a: f64, b: f64, hop: f64| {
            if ruled {
                q.e.joyful(t, a, b, hop);
            }
        };
        let (job, prop): (_, Art) = match i {
            0 => {
                let j = Job { x: 62.0, y: 364.0 + low, s: 0.32, from: 0.55, back: 7.15, right: false };
                let k = j.go(q, cx, i, t);
                q.e.y += k * 6.0 * (1.0 - q.e.joy);
                q.e.x += k * 5.0 * (clock * 5.0).sin();
                glad(q, 6.1, 7.0, 6.0);
                let types = t < ASK;
                (Some(j), Box::new(move |x: &mut Px| typewriter(x, clock, types)))
            }
            1 => {
                let j = Job { x: 402.0, y: 360.0 + low, s: 0.32, from: 0.65, back: 7.1, right: false };
                j.go(q, cx, i, t);
                gasp(&mut q.e, after(bump(t, 6.4, 6.8)));
                glad(q, 6.8, 7.1, 5.0);
                (Some(j), Box::new(law_book))
            }
            _ => {
                q.e.x += 3.0 * (clock * 1.7).sin();
                gasp(&mut q.e, after(0.7 * HITS.iter().map(|a| bump(t, *a, a + 0.3)).sum::<f64>()));
                glad(q, 6.2, 7.0, 6.0);
                let a = after(cl((t - 6.2) * 4.0));
                (None, Box::new(move |x: &mut Px| sheet(x, a)))
            }
        };
        dressed(q, t, i, (0.75, 7.1), job, false, move |x| small_wig(x, c), prop);
    }
}
