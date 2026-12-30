//! Two Big Levers: Claude Code asks for something in an engine room with two lovely shiny levers. The leader dusts them both, turn
//! and turn about, till the button is pressed: then that one gets a good swing, and it goes off down the pipe, on or back. One of
//! the others polishes the knobs, one oils the cogs, and the rest mind the valves.

use super::a04::idle;
use super::a08::verdict;
use super::a08b::{Job, block, chat_only, dimmed, dressed, follow, gasp, hand, question, question_tall, shape, shut, worn_by};
use super::a09::path;
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{GOLD, PURE};
use std::rc::Rc;

/// The answer, and the lever is down.
const ASK: f64 = 5.0;
const DOWN: f64 = 5.75;
/// Where the levers are, and what they stand on.
const LEVERS: [f64; 2] = [46.0, 114.0];
const FLOOR: f64 = 176.0;
const BRASS: C = 0xC9962E;
const STEEL: C = 0x8A93A8;

pub const SCENE: Scene = Scene {
    id: "A8C",
    name: "Two Big Levers",
    when: When::Allow,
    len: |_| 8.8,
    wait: Some((3.6, 4.95)),
    read: 0.95,
    tidy: false,
    sounds,
    sample: || Said::new("Claude Code asks", "Delete the old build?\nrm -r target/debug", &["Allow", "Deny"], false),
    jolt: Some(|t, cx| if t > DOWN && cx.pressed.is_some() { 3.4 * (-(t - DOWN) * 8.0).exp() } else { 0.0 }),
    words: |t, _, g| dimmed(t, g, (0.3, 0.7, 7.4, 8.0), 0.1),
    paint,
    mid: Some(labels),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| question(g, shut(t, 0.6, 0.95, ASK), shut(t, 0.75, 1.05, ASK), cx.press(t, ASK, ASK + 0.3))),
    ..USUAL
};

fn sounds(cx: &Cx) -> Notes {
    let mut l = vec![(250.0, 90.0, 95.0, 700.0, 0.1, Square)];
    l.extend(bing_at(1.0, 784.0));
    l.extend([2200.0, 3000.0, 3800.0, 4600.0].map(|a| (a, 700.0, 690.0, 40.0, 0.05, Square)));
    if verdict(cx).is_some() {
        l.extend(pop(ASK));
        l.extend([(5450.0, 300.0, 900.0, 120.0, 0.1, Sine), (5750.0, 140.0, 50.0, 240.0, 0.3, Sine), (5750.0, 1200.0, 300.0, 140.0, 0.16, Hiss)]);
        l.extend((0..5).map(f64::from).map(|i| (5900.0 + i * 110.0, 520.0 + i * 90.0, 520.0 + i * 90.0, 70.0, 0.09, Square)));
        l.push((6300.0, 300.0, 1500.0, 600.0, 0.12, Hiss));
        l.extend(bing(6.95));
        l.push((7050.0, 500.0, 240.0, 420.0, 0.06, Hiss));
    }
    l
}

// --------------------------------------------------------------------------------- the engine room ---

fn room() -> Rc<Pic> {
    pic("A8Croom", 160, 150, (0.0, 0.0), |x| {
        x.rect(0.0, 0.0, 160.0, 150.0, 0x1C3A44);
        for j in (0..150).map(f64::from) {
            for i in (0..160).map(f64::from) {
                if rnd(i * 2.1 + j * 7.7) > 0.97 {
                    x.dot(i, j, 0x234852);
                }
            }
        }
        for i in (0..160).step_by(40).map(f64::from) {
            x.rect(i, 0.0, 1.0, 150.0, 0x122830);
            x.rect(i + 1.0, 0.0, 1.0, 150.0, 0x2E5A66);
            for j in (6..150).step_by(18).map(f64::from) {
                x.disc(i + 4.0, j, 1.2, 0x2E5A66);
                x.disc(i + 37.0, j, 1.2, 0x2E5A66);
            }
        }
        x.rect(0.0, 134.0, 160.0, 16.0, 0x2A2F40);
        for i in (0..160).step_by(8).map(f64::from) {
            shape(x, i, 134.0, &[(0.0, 0.0), (4.0, 0.0), (0.0, 4.0)], 0xE9B63A);
        }
        x.rect(0.0, 138.0, 160.0, 1.0, 0x4A5270);
    })
}
/// A lever, `a` pulled. Gives where its knob is.
fn lever(x: &mut Px, px: f64, a: f64) -> (f64, f64) {
    let (s, c) = (-1.32 + a * 1.5).sin_cos();
    let (kx, ky) = (px + c * 44.0 * 0.55, FLOOR - 14.0 + s * 44.0 * if a > 0.3 { 0.42 } else { 1.0 });
    block(x, px - 20.0, FLOOR - 16.0, 40.0, 18.0, 0x4A5674);
    block(x, px - 15.0, FLOOR - 20.0, 30.0, 5.0, 0x6A7898);
    x.rect(px - 3.0, FLOOR - 19.0, 6.0, 4.0, 0x12141E);
    for q in [-16.0, 14.0] {
        x.disc(px + q, FLOOR - 12.0, 1.5, 0xA3B0CE);
    }
    x.line_by(px, FLOOR - 17.0, kx, ky, 0x3A4058, 6.0);
    x.line_by(px - 1.0, FLOOR - 17.0, kx - 1.0, ky, 0xC6CDE0, 3.0);
    x.disc(kx, ky, 8.0, 0x6E1420);
    x.disc(kx - 0.6, ky - 0.6, 7.0, 0xD8323F);
    x.disc(kx - 2.0, ky - 2.5, 3.0, 0xFF8F8F);
    x.rect(kx - 4.0, ky - 5.0, 2.0, 2.0, PURE);
    (kx, ky)
}
fn dial(x: &mut Px, px: f64, y: f64, v: f64) {
    x.disc(px, y, 9.0, 0x2A3048);
    x.disc(px, y, 8.0, 0xE8ECF6);
    for i in 0..7 {
        let (s, c) = (PI + i as f64 / 6.0 * PI).sin_cos();
        x.dot(px + c * 6.0, y + s * 6.0, 0x4A5674);
    }
    let (s, c) = (v - 1.57).sin_cos();
    x.line(px, y + 1.0, px + c * 6.0, y + 1.0 + s * 6.0, 0xD8323F);
    x.disc(px, y + 1.0, 1.4, 0x2A3048);
}
fn cog(x: &mut Px, px: f64, y: f64, rad: f64, a: f64, c: C) {
    let d = dark(c, 0.3);
    for i in 0..8 {
        let (s, z) = (a + i as f64 / 8.0 * TAU).sin_cos();
        x.disc(px + z * rad, y + s * rad, rad * 0.24, d);
    }
    x.disc(px, y, rad, d);
    x.disc(px - 0.6, y - 0.6, rad - 1.0, c);
    x.disc(px, y, rad * 0.4, 0x12141E);
}
/// The pipes, and what's posted along the top one: on its way, or straight back.
fn pipes(x: &mut Px, t: f64, yes: Option<bool>) {
    for (y, c) in [(100.0, 0xB9763A), (106.0, STEEL)] {
        x.rect(0.0, y, 160.0, 5.0, dark(c, 0.4));
        x.rect(0.0, y, 160.0, 4.0, c);
        x.rect(0.0, y + 1.0, 160.0, 1.0, light(c, 0.5));
        for i in (18..160).step_by(41).map(f64::from) {
            x.rect(i, y - 1.0, 5.0, 7.0, dark(c, 0.25));
            x.rect(i, y - 1.0, 5.0, 1.0, light(c, 0.4));
        }
    }
    let Some(yes) = yes.filter(|_| t > 6.2 && t < 7.0) else { return };
    let u = (t - 6.2) / 0.75;
    let px = if yes { mix(-12.0, 172.0, u) } else { mix(172.0, -12.0, u) };
    x.oval(px, 102.0, 7.0, 4.0, 0xEAF6FF);
    x.rect(px - 4.0, 101.0, 8.0, 2.0, PURPLE);
    for i in 0..6 {
        let n = i as f64 * 4.0;
        x.rect(if yes { px - 10.0 - n } else { px + 9.0 + n }, 100.0 + (i % 3) as f64 * 2.0, 3.0, 1.0, PURE);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let on = keys(t, &[(0.25, 0.0), (0.85, 1.0), (7.45, 1.0), (8.05, 0.0)]);
    if on <= 0.0 {
        return;
    }
    let (c, yes, b) = (cx.c, verdict(cx), &mut l.b);
    // how much it's all running, and how far that turns the cogs
    let run = if yes.is_some() { cl((t - 5.8) / 0.3) } else { 0.0 };
    b.stamp(&room(), 0.0, 42.0);
    pipes(b, t, yes);
    for (i, px) in [14.0, 80.0, 146.0].into_iter().enumerate() {
        let n = i as f64;
        dial(b, px, 122.0, 0.9 * (c * 1.3 + n * 2.0).sin() * (1.0 - run) + run * (1.1 + 0.2 * (c * 20.0 + n).sin()));
    }
    let round = c * 0.4 + if yes.is_some() { spun(t) } else { 0.0 };
    for (px, y, rad, a, col) in [(30.0, 125.0, 7.0, round, BRASS), (130.0, 125.0, 7.0, -round, BRASS), (42.0, 133.0, 5.0, -round * 1.4, STEEL), (118.0, 133.0, 5.0, round * 1.4, STEEL)] {
        cog(b, px, y, rad, a, col);
    }
    for i in (0..9).map(f64::from) {
        let lit = run > 0.0 && t > 5.9 + i * 0.07;
        b.disc(20.0 + i * 15.0, 95.0, 2.4, if !lit { 0x2E5A66 } else if yes == Some(true) { 0x6BFF9A } else { 0xFFC04A });
        if lit {
            b.dot(19.0 + i * 15.0, 94.0, PURE);
        }
    }
    let pull = keys(t, &[(5.42, 0.0), (DOWN, 1.0), (7.3, 1.0)]);
    let own = yes.map(|y| usize::from(!y));
    let knobs = [0, 1].map(|i| lever(b, LEVERS[i], if own == Some(i) { pull } else { 0.0 }));
    for px in LEVERS {
        block(b, px - 19.0, FLOOR - 11.0, 38.0, 12.0, 0xF1E8CC);
    }
    if t > 1.3 && t < ASK {
        let u = (c * 0.9) % 1.0;
        for (px, y) in knobs {
            b.spark(px - 6.0 + u * 8.0, y - 9.0 + u * 3.0, if u < 0.5 { 2.0 } else { 1.0 }, PURE);
        }
    }
    if let Some(i) = own {
        b.burst(t, DOWN, knobs[i], 22, 60.0, &[0xFFE291, PURE, 0xFFB03C], 0.6, 40.0, 0.0);
        l.m.steam(t, 6.7, (LEVERS[i] + 8.0, FLOOR - 24.0), (8.0, -22.0), 0.9, 9, STEAM, 0.0);
    }
    for x in [&mut l.b, &mut l.m] {
        chat_only(x);
        x.thin(on);
    }
}
/// How far the cogs have run on by now, in radians: they get up speed once the lever is down, and run down at the end.
fn spun(t: f64) -> f64 {
    let u = t - 5.8;
    if u <= 0.0 { 0.0 } else if u < 0.3 { u * u / 0.6 * 5.0 } else { (u - 0.15) * 5.0 }
}
/// What the levers are for: the first two buttons.
fn labels(t: f64, cx: &Cx, g: &mut G) {
    g.alpha(keys(t, &[(0.4, 0.0), (0.85, 1.0), (7.45, 1.0), (7.9, 0.0)]));
    for (px, s) in LEVERS.iter().zip(&cx.said.btn) {
        let size = (22.0 * 98.0 / g.wide(s, true, 22.0).max(1.0)).clamp(9.0, 22.0);
        g.text(&crate::chat::fit(s, size as f32 * 1.06, 100.0), px * CP, FLOOR * CP - 7.0 - (22.0 - size) * 0.35, true, size, 0x23252D, Al::Mid);
    }
}

// --------------------------------------------------------------------------------------- everybody ---

/// How far to the left (-1) or right (1) of the middle the leader is with its duster, and how much it's at it. It goes on for as
/// long as nobody has answered, so after that it comes back to the middle from wherever it had got to.
fn dusting(t: f64, cx: &Cx) -> (f64, f64) {
    let at = |c: f64| (((c - 1.7) * 1.9).sin() * 2.2).tanh();
    let long = 0.1 + 0.3 * at(cx.c - (t - ASK)).powi(2);
    (at(cx.c), keys(t, &[(1.6, 0.0), (1.9, 1.0), (ASK, 1.0), (ASK + long, 0.0)]))
}
fn cap(x: &mut Px, c: C) {
    shape(x, 80.0, 66.0, &[(-19.0, 0.0), (-20.0, -10.0), (-12.0, -17.0), (12.0, -17.0), (20.0, -10.0), (19.0, 0.0)], c);
    for i in (-16..18).step_by(5).map(f64::from) {
        x.rect(80.0 + i, 51.0, 1.0, 14.0, light(c, 0.45));
    }
    shape(x, 80.0, 65.0, &[(-19.0, 0.0), (19.0, 0.0), (25.0, 5.0), (-25.0, 5.0)], dark(c, 0.35));
    x.rect(77.0, 56.0, 7.0, 5.0, GOLD);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let rest = Spot { x: 224.0, y: 410.0, s: 0.56 };
    let mut p = match verdict(cx) {
        Some(yes) => {
            let x = LEVERS[usize::from(!yes)] * CP;
            let by = |dx: f64, y: f64| Spot { x: x + dx, y, s: 0.56 };
            path(t, &[(0.3, cx.home), (1.2, rest), (ASK + 0.05, rest), (5.42, by(46.0, 352.0)), (5.78, by(66.0, 432.0)), (6.35, by(66.0, 432.0)), (6.9, by(66.0, 416.0)), (7.35, by(66.0, 416.0)), (8.35, cx.home)])
        }
        None => path(t, &[(0.3, cx.home), (1.2, rest), (7.35, rest), (8.35, cx.home)]),
    };
    let (side, dusts) = dusting(t, cx);
    p.x += 34.0 * side * dusts;
    e.x += 16.0 * side * dusts;
    e.y -= 3.0 * dusts;
    e.size *= 1.0 + 0.05 * dusts;
    e.blink(cx.c, 2.52);
    e.blink(cx.c, 4.17);
    idle(&mut e, t, cx, 4.95, 1.4);
    if verdict(cx).is_some() {
        e.lid = 0.3 * keys(t, &[(5.3, 0.0), (5.45, 1.0), (5.75, 1.0), (5.85, 0.0)]);
        e.joyful(t, 5.95, 6.5, 8.0);
        let wipes = keys(t, &[(6.6, 0.0), (6.9, 1.0), (7.3, 1.0), (7.5, 0.0)]);
        e.x -= 12.0 * wipes;
        e.y += 6.0 * wipes;
        e.joyful(t, 7.6, 8.3, 3.0);
    }
    let (w, c, pulls) = (worn_by(t, 0.95, 7.35, 0), cx.c, verdict(cx).is_some());
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| cap(x, PURPLE));
        if w < 0.8 {
            return;
        }
        if t < ASK + 0.2 || !pulls {
            let (r, o) = (side * dusts, (side * dusts).abs() * 2.0 * (c * 20.0).sin());
            for q in [-1.0, 1.0] {
                let far = (q * r).max(0.0);
                hand(x, 80.0 + q * (34.0 + 8.0 * far), 104.0 - 10.0 * far + o);
            }
        } else if t < 6.4 {
            hand(x, 50.0, 99.0);
            hand(x, 58.0, 102.0);
        } else {
            // it gives the knob a last rub
            let rub = (c * 16.0).sin() * keys(t, &[(6.9, 0.0), (7.0, 1.0), (7.3, 1.0), (7.4, 0.0)]);
            hand(x, 56.0 - 10.0 * keys(t, &[(6.6, 0.0), (6.9, 1.0)]) + 4.0 * rub, 104.0 + rub);
        }
        if c > 1.8 && t < ASK {
            for (px, late) in [(109.0, 0.0), (49.0, 0.5)] {
                x.rect(px, 58.0 + (c * 0.8 + late) % 1.0 * 22.0, 2.0, 3.0, 0x8CD0FF);
            }
        }
    }));
    a
}
fn valve(x: &mut Px, a: f64) {
    x.ring_by(80.0, 100.0, (9.0, 7.0), 0xD8323F, 3.0);
    for j in 0..3 {
        let (s, c) = (a + j as f64 * TAU / 3.0).sin_cos();
        x.line_by(80.0, 100.0, 80.0 + c * 8.0, 100.0 + s * 6.0, 0xD8323F, 2.0);
    }
    hand(x, 68.0, 100.0);
    hand(x, 92.0, 100.0);
}
fn oil_can(x: &mut Px, clock: f64) {
    shape(x, 50.0, 104.0, &[(-9.0, 0.0), (9.0, 0.0), (7.0, -12.0), (-7.0, -12.0)], BRASS);
    x.line_by(43.0, 94.0, 28.0, 82.0, STEEL, 2.0);
    x.rect(27.0, 84.0 + (clock * 1.4) % 1.0 * 22.0, 2.0, 3.0, 0x2A2030);
    hand(x, 60.0, 102.0);
}
fn duster(x: &mut Px, s: f64) {
    x.line_by(96.0, 96.0, 100.0 + s, 108.0, 0xE0A878, 3.0);
    shape(x, 100.0 + s, 106.0, &[(-8.0, 0.0), (8.0, 0.0), (6.0, 9.0), (-7.0, 8.0)], 0xF2E8B0);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let (clock, yes) = (cx.c, verdict(cx));
    let shock = if yes.is_some() { bump(t, 5.7, 6.1) } else { 0.0 };
    for (i, q) in l.iter_mut().enumerate() {
        let c = HATS[i];
        follow(q, i, t, cx, &SCENE);
        let glad = |q: &mut Actor, a: f64, hop: f64| {
            if yes.is_some() {
                q.e.joyful(t, a, 7.0, hop);
            }
        };
        let (job, prop): (_, Art) = match i {
            0 => {
                // from knob to knob, lower if the question is a long one
                let far = keys(t, &[(1.2, 0.0), (1.8, 1.0), (ASK, 1.0), (5.4, 0.0)]);
                let y = 300.0 + (question_tall(cx) - 130.0).max(0.0);
                // (on its way there it goes by the story's time, so that the way is a smooth one)
                let now = if t < 3.0 { t } else { clock };
                let j = Job { x: 224.0 + 96.0 * ((now - 1.2) * 1.25).sin() * far, y, s: 0.32, from: 0.6, back: 7.0, right: false };
                let k = j.go(q, cx, i, t);
                q.e.y += 5.0 * k * (1.0 - q.e.joy);
                gasp(&mut q.e, shock);
                glad(q, 6.2, 5.0);
                let s = if t < ASK { 5.0 * (clock * 15.0).sin() } else { 0.0 };
                (Some(j), Box::new(move |x: &mut Px| duster(x, s)))
            }
            1 => {
                // (out of the leader's way)
                let aside = if yes == Some(false) { 184.0 * keys(t, &[(5.02, 0.0), (5.55, 1.0), (7.0, 1.0), (7.3, 1.0)]) } else { 0.0 };
                let j = Job { x: 408.0 - aside, y: 486.0, s: 0.34, from: 0.7, back: 6.95, right: true };
                let k = j.go(q, cx, i, t);
                q.e.x -= 6.0 * k;
                q.e.y += 3.0 * k * (clock * 4.0).sin();
                glad(q, 6.3, 6.0);
                (Some(j), Box::new(move |x: &mut Px| oil_can(x, clock)))
            }
            _ => {
                gasp(&mut q.e, 0.7 * shock);
                glad(q, 6.2, 6.0);
                let a = clock + i as f64 + if yes.is_some() { fast(t) } else { 0.0 };
                (None, Box::new(move |x: &mut Px| valve(x, a)))
            }
        };
        dressed(q, t, i, (0.75, 7.0), job, false, move |x| cap(x, c), prop);
    }
}
/// How far the valves have been turned on, once it's running.
fn fast(t: f64) -> f64 {
    let u = (t - 5.8).max(0.0);
    if u < 0.33 { 4.5 * u * u } else { 3.0 * (u - 0.165) }
}
