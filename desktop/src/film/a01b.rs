//! Tin Can Telephone: an announcement to the whole house. Two tree houses, two tins and a bit of string: the leader calls its
//! news into one tin, the words ride along the string, and the answer comes back. The others are in the tree houses too.
//! (What some of the other announcements share is at the end: a crew with a part for each, hats, clouds.)

use super::a04::{idle, swing, tune};
use super::a09::{dith, path, slab};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Sine, Square};
use crate::grp::update::pen::{GOLD, PURE};
use crate::grp::update::theme::gear::gem;
use std::rc::Rc;

/// The button; when each call goes into the tin.
const PRESS: f64 = 5.05;
const CALLS: [f64; 3] = [0.95, 2.35, 3.75];
const WAIT: (f64, f64) = (5.07, 5.11);
const TIN: Tones = [0x5F6474, 0x8E93A8, 0xC6CBDA, 0xE4E7F0, PURE];

pub const SCENE: Scene = Scene {
    id: "A1B",
    name: "Tin Can Telephone",
    when: When::House,
    len: |_| 7.6,
    wait: Some(WAIT),
    read: 1.75,
    tidy: false,
    sounds: |cx| {
        let mut l = vec![];
        for a in CALLS.map(|a| a * 1000.0) {
            l.extend([(a, 330.0, 320.0, 500.0, 0.13, Sine), (a + 10.0, 660.0, 640.0, 220.0, 0.06, Sine)]);
            l.extend((0..8).map(|i| (a + 950.0 + i as f64 * 90.0, 520.0 + (i * 137 % 240) as f64, 480.0, 50.0, 0.07, Square)));
        }
        if cx.pressed.is_some() {
            l.extend(pop(PRESS));
            l.push((PRESS * 1000.0 + 150.0, 440.0, 430.0, 420.0, 0.12, Sine));
            l.extend((0..6).map(|i| (PRESS * 1000.0 + 950.0 + i as f64 * 90.0, 700.0 + (i * 91 % 200) as f64, 640.0, 50.0, 0.07, Square)));
        }
        l.extend(tune(6.1, &[659.0, 784.0, 988.0], 0.08, 110.0, Square));
        l
    },
    sample: || Said::new("ANNOUNCEMENT \u{b7} ALEX", "Film starts in five minutes", &["Coming", "Save Me A Seat"], false),
    paint,
    words: |t, cx, g| {
        let k = on(t);
        g.all_by(|i| (mix(1.0, 0.1, k), 0.0, pulse(0.3 + i as f64 * 0.12, t, cx) * 1.6));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| ask(g, t, (1.45, 5.45), 134.0, cx.press(t, PRESS, PRESS + 0.28))),
    ..USUAL
};
fn on(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.7, 1.0), (6.15, 1.0), (6.8, 0.0)])
}

/// How the string shakes here (0 to 1 along it) as the calls go by, and the answer on its way back.
fn pulse(u: f64, t: f64, cx: &Cx) -> f64 {
    let wave = |v: f64| -7.0 * (-((u - v) / 0.11).powi(2)).exp() * ((u - v) * 26.0).cos();
    let calls: f64 = CALLS.iter().map(|a| t - a).filter(|v| *v > -0.1 && *v < 1.25).map(wave).sum();
    let v = 1.0 - (t - PRESS - 0.2) / 0.8;
    calls + if cx.pressed.is_some() && t > PRESS && v > -0.3 { wave(v) } else { 0.0 }
}
fn string(u: f64, t: f64, cx: &Cx) -> f64 {
    139.0 + 7.0 * (PI * u).sin() + pulse(u, t, cx)
}
/// The first few of these words that the square letters have and that aren't longer than the string can take.
fn short(s: &str) -> String {
    let mut l = String::new();
    for w in s.lines().next().unwrap_or("").split_whitespace() {
        let w: String = w.to_uppercase().chars().filter(|c| c.is_ascii_alphanumeric() || "%+?!'-:".contains(*c)).collect();
        if l.is_empty() {
            l = w.chars().take(9).collect();
        } else if l.len() + 1 + w.len() <= 9 {
            l = format!("{l} {w}");
        } else {
            break;
        }
    }
    l
}
/// The words ride along the string, letter by letter: the news one way, the answer the other.
fn ride(x: &mut Px, t: f64, cx: &Cx) {
    let mut letter = |ch: char, u: f64, c: C| {
        if u > 0.0 && u < 1.0 && ch != ' ' {
            x.words(&ch.to_string(), 45.0 + 70.0 * u, string(u, t, cx) - 13.0, 2.0, c, Some(0x2A1C3C), flat);
        }
    };
    let news = short(&cx.said.text);
    for a in CALLS {
        for (i, ch) in news.chars().enumerate() {
            letter(ch, (t - a - (news.len().min(4) as f64 - 1.0 - i as f64) * 0.09) / 1.05, 0xFFF1B8);
        }
    }
    if let Some(b) = cx.pressed.and_then(|i| cx.said.btn.get(i)) {
        for (i, ch) in short(b).chars().enumerate() {
            letter(ch, 1.0 - (t - PRESS - 0.15 - i as f64 * 0.09) / 0.85, 0x8CF5B4);
        }
    }
}
/// How the tins shake, each time one of these goes in.
fn jig(t: f64, late: f64) -> f64 {
    CALLS.iter().map(|a| swing(t, a + late, 4.0, 38.0)).sum()
}

/// A tree with a house in it. `s` is the side its ladder is on.
fn tree(s: f64) -> Rc<Pic> {
    pic(&format!("a1b-tree{s}"), 92, 118, (46.0, 114.0), |x| {
        x.plate(0.0, 0.0, &[(-15.0, 0.0), (-8.0, -12.0), (-7.0, -44.0), (7.0, -44.0), (8.0, -12.0), (16.0, 0.0)], &tones(0x7A4A2C));
        for i in 0..9 {
            x.rect(-5.0 + (i * 5 % 11) as f64, -6.0 - i as f64 * 4.0, 1.0, 4.0, 0x4A2C18);
        }
        const LUMPS: [(f64, f64, f64); 7] = [(-24.0, -76.0, 14.0), (-12.0, -90.0, 15.0), (6.0, -95.0, 15.0), (22.0, -82.0, 15.0), (30.0, -68.0, 11.0), (-32.0, -64.0, 10.0), (0.0, -78.0, 17.0)];
        for (c, d, o) in [(0x1F4A34, 1.0, 1.0), (0x2F6E46, 0.0, 0.0), (0x469458, -3.0, -3.0), (0x74BD6C, -8.0, -6.0)] {
            for (a, b, rad) in LUMPS {
                x.disc(a + if o < 0.0 { -1.5 } else { 0.0 }, b + o, (rad + d).max(2.0), c);
            }
        }
        for i in 0..40 {
            let (a, b) = ((rnd(i as f64) - 0.5) * 64.0, -62.0 - rnd(i as f64 + 50.0) * 36.0);
            if x.get(a, b).is_some() {
                x.rect(a, b, 2.0, 1.0, if i % 2 == 1 { 0x1F4A34 } else { 0x9AD487 });
            }
        }
        // ---- the house: boards, a roof, a window to look out of, a floor
        slab(x, -21.0, -62.0, 42.0, 30.0, &tones(0xB07A44));
        for j in 0..5 {
            x.rect(-20.0, -57.0 + j as f64 * 6.0, 40.0, 1.0, 0x7D5029);
        }
        for i in 0..9 {
            x.dot(-18.0 + (i * 13 % 36) as f64, -60.0 + (i * 6 % 27) as f64, 0x5E3A1A);
        }
        x.plate(0.0, 0.0, &[(-27.0, -60.0), (-20.0, -72.0), (20.0, -72.0), (27.0, -60.0)], &tones(0xC2504A));
        for i in 0..8 {
            x.rect(-22.0 + i as f64 * 6.0, -69.0, 1.0, 9.0, 0x8A2F30);
        }
        for (a, b, w, h, c) in [(-17.0, -59.0, 34.0, 23.0, 0x6D4422), (-15.0, -57.0, 30.0, 19.0, 0x171029), (-15.0, -57.0, 30.0, 1.0, 0x0B0816), (-24.0, -33.0, 48.0, 4.0, 0x8A5A2C), (-24.0, -33.0, 48.0, 1.0, 0xD9A266)] {
            x.rect(a, b, w, h, c);
        }
        // ---- a ladder and a lamp
        for j in 0..7 {
            x.rect(s * 18.0 - 4.0, -27.0 + j as f64 * 4.0, 9.0, 1.0, 0xD9A266);
        }
        x.rect(s * 18.0 - 5.0, -30.0, 1.0, 30.0, 0x8A5A2C);
        x.rect(s * 18.0 + 5.0, -30.0, 1.0, 30.0, 0x8A5A2C);
        x.rect(-s * 14.0 - 3.0, -29.0, 6.0, 8.0, 0xC9921A);
        x.rect(-s * 14.0 - 2.0, -28.0, 4.0, 6.0, 0xFFE39A);
    })
}
/// A tin at an end of the string, on this side of the post.
fn tin(x: &mut Px, px: f64, y: f64, right: bool) {
    let left = if right { px } else { px - 9.0 };
    slab(x, left, y - 6.0, 9.0, 13.0, &TIN);
    for i in [2.0, 5.0, 8.0] {
        x.rect(left + i, y - 5.0, 1.0, 11.0, 0x8E93A8);
    }
    x.rect(left + 2.0, y - 3.0, 5.0, 7.0, 0xD8504A);
    x.rect(left + 3.0, y - 1.0, 3.0, 2.0, 0xFFE39A);
}
/// A tin held to an ear.
fn ear_tin(x: &mut Px, side: f64) {
    let at = 80.0 + side * 31.0;
    slab(x, at - 5.0, 72.0, 11.0, 16.0, &TIN);
    for i in 0..3 {
        x.rect(at - 4.0, 75.0 + i as f64 * 4.0, 9.0, 1.0, 0x8E93A8);
    }
    x.rect(at - 3.0, 77.0, 7.0, 6.0, 0xD8504A);
}

fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (k, c) = (on(t), cx.c);
    if k <= 0.0 {
        return;
    }
    behind(l, k, |s| {
        s.bands(160.0, 44.0, 189.0, &[0x2C2A62, 0x463A78, 0x6F4C88, 0xA4628C, 0xD98383, 0xF3AB80, 0xFBD08C]);
        stars(s, c, 16, 80.0);
        s.disc(82.0, 150.0, 17.0, 0xFFE6A6);
        s.disc(82.0, 150.0, 15.0, 0xFFF4CF);
        for i in 0..4 {
            cloud(s, (i as f64 * 52.0 + c * 3.0) % 200.0 - 20.0, 96.0 + if i % 2 == 1 { 17.0 } else { 0.0 }, 0.8, 0xC77D95);
        }
        for i in 0..160 {
            let i = i as f64;
            let h = 20.0 + 7.0 * (i * 0.05 + 1.0).sin() + 3.0 * (i * 0.17).sin();
            s.rect(i, 189.0 - h, 1.0, h, 0x5B4672);
        }
    });
    let (y, x) = ((1.0 - k) * 110.0, &mut l.m);
    if y < 100.0 {
        for i in 0..160 {
            let n = i as f64;
            let h = 9.0 + 2.0 * (n * 0.09).sin();
            x.rect(n, 189.0 - h + y, 1.0, h + 1.0, 0x2F6E46);
            x.rect(n, 189.0 - h + y, 1.0, 2.0, 0x74BD6C);
            if i % 5 == 0 {
                x.rect(n, 187.0 - h + y, 1.0, 2.0, 0x469458);
            }
        }
        for i in 0..7 {
            slab(x, 48.0 + i as f64 * 10.0, r(168.0 + y), 6.0, 15.0, &tones(0xC9B89A));
        }
        x.rect(46.0, 172.0 + y, 70.0, 2.0, 0xA08C6C);
        x.stamp(&tree(1.0), 24.0, 188.0 + y);
        x.stamp(&tree(-1.0), 136.0, 188.0 + y);
        if k > 0.6 {
            for i in 0..=70 {
                let at = string(i as f64 / 70.0, t, cx) + y;
                x.rect(45.0 + i as f64, at, 1.0, 2.0, 0xF5EFDC);
                x.dot(45.0 + i as f64, at + 2.0, 0x5E4A5A);
            }
        }
        tin(x, 37.0, r(133.0 + y + 2.0 * jig(t, 0.0)) + 6.0, true);
        tin(x, 123.0, r(133.0 + y + 2.0 * jig(t, 1.05)) + 6.0, false);
        if y < 1.0 {
            ride(x, t, cx);
        }
        for i in 0..9 {
            let n = i as f64;
            if (c * 2.0 + n * 1.7).sin() > 0.0 {
                x.dot(50.0 + n * 7.0 + 3.0 * (c + n).sin(), 160.0 + 6.0 * (c * 1.3 + n * 2.0).sin() + y, 0xE9FF9A);
            }
        }
    }
    cut(&mut l.b);
    cut(&mut l.m);
}

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, c) = (EYES, cx.c);
    let p = path(t, &[(0.3, cx.home), (1.2, spot(381.0, 393.0, 0.46)), (6.0, spot(381.0, 393.0, 0.46)), (7.1, cx.home)]);
    let w = worn(t, 0.75, 6.15, 0);
    e.x -= 9.0 * CALLS.iter().map(|a| bump(t, a + 0.35, a + 1.25)).sum::<f64>();
    let l = keys(t, &[(1.3, 0.0), (1.6, 1.0), (2.0, 1.0), (2.2, 0.0)]);
    e.roll -= 0.12 * l;
    e.lid = 0.24 * l;
    e.blink(t, 2.6);
    e.joyful(t, 2.95, 3.6, 7.0);
    // (it calls the answer back)
    if cx.pressed.is_some() {
        let s = keys(t, &[(PRESS + 0.1, 0.0), (PRESS + 0.2, 1.0), (PRESS + 0.75, 1.0), (PRESS + 0.9, 0.0)]);
        e.open *= 1.0 - 0.3 * s * (0.5 + 0.5 * (t * 24.0).sin());
        e.x -= 8.0 * s;
    }
    e.joyful(t, 6.05, 7.0, 7.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| don(x, &e, w, |x| propeller(x, PURPLE, c))));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let c = cx.c;
    crew(t, cx, WAIT.1, l, vec![
        // ---- at the leader's end: it calls
        Role::out(0.35, 5.95, spot(67.0, 393.0, 0.4)).down().hat(move |x, col| propeller(x, col, c)).look(250.0, 390.0).act(move |q, k, _| {
            let s: f64 = CALLS.iter().map(|a| keys(t, &[(a - 0.15, 0.0), (*a, 1.0), (a + 0.7, 1.0), (a + 0.85, 0.0)])).sum();
            q.e.open *= 1.0 - 0.3 * s * k * (0.5 + 0.5 * (t * 22.0).sin());
            q.e.x += 6.0 * k * s;
            q.e.joyful(t, 6.0, 6.2, 6.0);
        }),
        // ---- on the ground, in a box: it listens in
        Role::out(0.55, 5.9, spot(224.0, 474.0, 0.38)).hat(move |x, col| propeller(x, col, c + 1.0)).look(224.0, 390.0).back(|x, _, _| {
            slab(x, 46.0, 56.0, 68.0, 60.0, &tones(0xB07A44));
            slab(x, 51.0, 61.0, 58.0, 42.0, &[0x120C1A, 0x171029, 0x1C1433, 0x1C1433, 0x0B0816]);
            x.rect(50.0, 106.0, 60.0, 1.0, 0x7D5029);
        }).hold(|x, _, _| {
            ear_tin(x, -1.0);
            x.line(49.0, 72.0, 72.0, 38.0, 0xF5EFDC);
            x.disc(72.0, 38.0, 2.0, 0xF5EFDC);
        }).act(move |q, k, _| {
            let h: f64 = CALLS.iter().map(|a| hill(t, a + 0.3, a + 0.9)).sum();
            q.e.y -= 9.0 * h * k;
            q.e.size = 1.0 + 0.1 * h * k;
        }),
        // ---- the rest: tins of their own, on the shelf
        Role::shelf(0.8, 6.0).hat(move |x, col| propeller(x, col, c + 2.0)).hold(move |x, _, i| {
            let (s, j) = (if i % 2 == 1 { 1.0 } else { -1.0 }, 2.0 * jig(t, 1.1));
            ear_tin(x, s);
            for n in 0..18 {
                let n = n as f64;
                x.dot(80.0 + s * (36.0 + n), 82.0 + j * (n * 0.5).sin(), 0xF5EFDC);
            }
        }).act(|q, k, i| q.e.roll += if i % 2 == 1 { 0.12 } else { -0.12 } * k),
    ]);
}

// -------------------------------------------------- what some of the other announcements share ---

pub(super) fn spot(x: f64, y: f64, s: f64) -> Spot {
    Spot { x, y, s }
}
type Worn<'a> = Rc<dyn Fn(&mut Px, C) + 'a>;
type Held<'a> = Rc<dyn Fn(&mut Px, C, usize) + 'a>;
type Act<'a> = Box<dyn Fn(&mut Actor<'a>, f64, usize) + 'a>;
/// A part for one of the others: when it leaves its seat and goes back, where to, what it wears and has with it.
pub(super) struct Role<'a> {
    from: f64,
    to: f64,
    /// None: it stays on the shelf
    at: Option<Spot>,
    way: u8,
    takes: f64,
    look: Option<(f64, f64)>,
    hat: Option<Worn<'a>>,
    hold: Option<Held<'a>>,
    back: Option<Held<'a>>,
    act: Option<Act<'a>>,
}
impl<'a> Role<'a> {
    pub(super) fn shelf(from: f64, to: f64) -> Role<'a> {
        Role { from, to, at: None, way: 2, takes: 0.85, look: None, hat: None, hold: None, back: None, act: None }
    }
    pub(super) fn out(from: f64, to: f64, at: Spot) -> Role<'a> {
        Role { at: Some(at), ..Role::shelf(from, to) }
    }
    /// It goes down first and then across, not under the names first.
    pub(super) fn down(self) -> Role<'a> {
        Role { way: 1, ..self }
    }
    pub(super) fn takes(self, takes: f64) -> Role<'a> {
        Role { takes, ..self }
    }
    pub(super) fn look(self, x: f64, y: f64) -> Role<'a> {
        Role { look: Some((x, y)), ..self }
    }
    pub(super) fn hat(self, f: impl Fn(&mut Px, C) + 'a) -> Role<'a> {
        Role { hat: Some(Rc::new(f)), ..self }
    }
    /// What it has in front of it, and behind it: its colour, and which of the others it is.
    pub(super) fn hold(self, f: impl Fn(&mut Px, C, usize) + 'a) -> Role<'a> {
        Role { hold: Some(Rc::new(f)), ..self }
    }
    pub(super) fn back(self, f: impl Fn(&mut Px, C, usize) + 'a) -> Role<'a> {
        Role { back: Some(Rc::new(f)), ..self }
    }
    /// What it does besides, as far as it's there (0 to 1).
    pub(super) fn act(self, f: impl Fn(&mut Actor<'a>, f64, usize) + 'a) -> Role<'a> {
        Role { act: Some(Box::new(f)), ..self }
    }
}
/// Give each of the others its part, the last one to all who are left. `end`: where the story waits till.
pub(super) fn crew<'a>(t: f64, cx: &'a Cx, end: f64, l: &mut [Actor<'a>], roles: Vec<Role<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let p = &roles[i.min(roles.len() - 1)];
        let (c, w) = (HATS[i], worn(t, p.from - 0.1, p.to - 0.25, if p.at.is_some() { 0 } else { i }));
        // (nobody's eyes stay shut because the story waits in the middle of a blink)
        q.e.open = mix(q.e.open, 1.0, waiting(t, cx, end));
        idle(&mut q.e, t, cx, end, 0.7 + i as f64 * 0.5);
        let mut k = w;
        if let Some(s) = p.at {
            k = keys(t, &[(p.from, 0.0), (p.from + p.takes, 1.0), (p.to, 1.0), (p.to + 0.9, 0.0)]);
            q.near(cx, i, k, s.x, s.y, s.s, 0.0, if t < (p.from + p.to) / 2.0 { p.way } else { 2 });
            if let Some((x, y)) = p.look {
                q.look(k * (1.0 - q.e.joy), x, y);
            }
        }
        if let Some(f) = &p.act {
            f(q, k, i);
        }
        let e = q.e;
        if w < 0.03 {
            continue;
        }
        if let Some(f) = p.back.clone() {
            q.under = Some(Box::new(move |x| thinned(x, w, |x| f(x, c, i))));
        }
        let (hat, hold) = (p.hat.clone(), p.hold.clone());
        q.over = Some(Box::new(move |x| {
            if let Some(f) = &hat {
                don(x, &e, w, |x| f(x, c));
            }
            if let Some(f) = &hold {
                thinned(x, w, |x| f(x, c, i));
            }
        }));
    }
}
/// How long the story has been waiting for a button, 0 to 1, and back to 0 as it goes on from `end`.
pub(super) fn waiting(t: f64, cx: &Cx, end: f64) -> f64 {
    ease((cx.c - t) / 0.5) * (1.0 - ease((t - end) / 0.25))
}
/// The announcement's card while `t` is between these two.
pub(super) fn ask(g: &mut G, t: f64, (from, to): (f64, f64), y: f64, down: Option<usize>) {
    g.notice(14.0, y, 420.0, keys(t, &[(from, 0.0), (from + 0.3, 1.0), (to, 1.0), (to + 0.3, 0.0)]), down);
}
/// The scenery behind the words, this solid.
pub(super) fn behind(l: &mut Layers, k: f64, draw: impl FnOnce(&mut Px)) {
    let mut s = Px::new(SW, SH);
    draw(&mut s);
    l.b.with(|b| {
        b.only(0.0, 44.0, 160.0, 145.0);
        b.alpha(cl(k));
        b.show(&s, 0.0, 0.0);
    });
}
/// Nothing over the header and the text field.
pub(super) fn cut(x: &mut Px) {
    x.clear(0.0, 0.0, 160.0, 44.0);
    x.clear(0.0, 189.0, 160.0, 26.0);
}
/// A kept picture, turned about its own nought and this big across and down.
pub(super) fn turned(x: &mut Px, p: &Pic, px: f64, y: f64, a: f64, (w, h): (f64, f64)) {
    x.with(|x| {
        x.shift(r(px), r(y));
        if a != 0.0 {
            x.turn(a);
        }
        x.scale(w, h);
        x.show(&p.px, -p.at.0, -p.at.1);
    });
}
/// So many stars down to `foot`, twinkling.
pub(super) fn stars(x: &mut Px, t: f64, many: i32, foot: f64) {
    for i in 0..many {
        let n = i as f64;
        let (px, y, q) = (r(3.0 + rnd(n) * 153.0), r(47.0 + rnd(n + 60.0) * (foot - 47.0)), (t * (1.5 + rnd(n + 3.0) * 2.0) + n).sin());
        if i % 8 == 0 {
            x.spark(px, y, if q > 0.2 { 2.0 } else { 1.0 }, 0xFFF6D0);
        } else {
            x.dot(px, y, if q > -0.3 { 0xE8EAFF } else { blend(0xE8EAFF, 0x202040, 0.5) });
        }
    }
}
/// A round little cloud, this big.
pub(super) fn cloud(x: &mut Px, px: f64, y: f64, s: f64, c: C) {
    for (k, o) in [(tones(c)[1], 1.0), (c, 0.0), (light(c, 0.35), -2.0)] {
        for (a, b, rad) in [(-9.0, 1.0, 5.0), (-2.0, -3.0, 7.0), (7.0, -1.0, 6.0), (13.0, 2.0, 4.0)] {
            let lit = o < 0.0;
            x.oval(px + a * s, y + b * s + o, (rad - if lit { 2.0 } else { 0.0 }) * s, (rad - if lit { 2.4 } else { 0.0 }) * s * 0.85, k);
        }
    }
}

// ---- hats, about the middle of the eyes at (80, 80); each is made once for every colour

fn hat(x: &mut Px, name: &str, c: C, draw: impl FnOnce(&mut Px, &Tones)) {
    let p = pic(&format!("a1b-{name}{c}"), 84, 70, (42.0, 54.0), |x| draw(x, &tones(c)));
    x.stamp(&p, 80.0, 80.0);
}
const DOME: [(f64, f64); 7] = [(-24.0, -13.0), (-23.0, -22.0), (-14.0, -31.0), (0.0, -34.0), (14.0, -31.0), (23.0, -22.0), (24.0, -13.0)];
/// A cap in three colours with a propeller that turns.
pub(super) fn propeller(x: &mut Px, c: C, t: f64) {
    hat(x, "prop", c, |x, tone| {
        x.plate(0.0, 0.0, &DOME, tone);
        for i in -24..24 {
            for j in -34..-14 {
                let (a, b) = (i as f64, j as f64);
                let s = ((a / (1.0 + (b + 14.0) / 34.0 * 0.55) + 26.0) / 11.0).floor() as i32;
                if s % 2 != 0 && x.get(a, b).is_some() {
                    x.dot(a, b, if i < -10 { light(GOLD, 0.3) } else if i > 12 { dark(GOLD, 0.2) } else { GOLD });
                }
            }
        }
        x.plate(0.0, 0.0, &[(-22.0, -16.0), (22.0, -16.0), (29.0, -11.0), (20.0, -9.0), (-20.0, -9.0), (-29.0, -11.0)], tone);
    });
    x.rect(79.0, 38.0, 3.0, 8.0, 0x6B7080);
    let w = (17.0 * (t * 13.0).cos()).abs();
    x.rect(80.0 - w, 36.0, w * 2.0 + 1.0, 3.0, GOLD);
    x.rect(79.0, 35.0, 3.0, 4.0, 0xD8323F);
}
/// A pilot's cap, with ear flaps and goggles on top.
pub(super) fn pilot(x: &mut Px, c: C) {
    hat(x, "pilot", c, |x, tone| {
        x.plate(0.0, 0.0, &DOME, tone);
        for q in [-1.0, 1.0] {
            x.plate(q * 25.0, 0.0, &[(-4.0, -14.0), (4.0, -14.0), (4.0, 6.0), (0.0, 11.0), (-4.0, 6.0)], tone);
            for (rx, ry, c) in [(8.0, 6.5, 0x2B2E38), (6.4, 5.0, 0xC9921A), (5.4, 4.0, 0x8CC4F2)] {
                x.oval(q * 9.0, -22.0, rx, ry, c);
            }
            x.rect(q * 9.0 - 3.0, -24.0, 3.0, 1.0, PURE);
        }
    });
}
/// A ranger's hat with a flat brim.
pub(super) fn ranger(x: &mut Px, c: C) {
    hat(x, "ranger", c, |x, tone| {
        x.plate(0.0, 0.0, &[(-15.0, -15.0), (-14.0, -28.0), (-8.0, -35.0), (-3.0, -31.0), (3.0, -31.0), (8.0, -35.0), (14.0, -28.0), (15.0, -15.0)], tone);
        x.rect(-15.0, -20.0, 30.0, 4.0, tone[0]);
        x.disc(0.0, -19.0, 2.5, GOLD);
        x.plate(0.0, 0.0, &[(-34.0, -17.0), (-26.0, -16.0), (26.0, -16.0), (34.0, -17.0), (26.0, -11.0), (-26.0, -11.0)], tone);
    });
}
/// A rain hat, longer at the back.
pub(super) fn rain_hat(x: &mut Px, c: C) {
    hat(x, "rain", c, |x, tone| {
        x.plate_by(0.0, 0.0, &[(-20.0, -14.0), (-19.0, -24.0), (-11.0, -32.0), (0.0, -34.0), (11.0, -32.0), (19.0, -24.0), (20.0, -14.0)], tone, 0.5, 0.3);
        for q in [-11.0f64, 0.0, 11.0] {
            x.rect(q, -31.0 + q.abs() * 0.4, 1.0, 16.0, tone[1]);
        }
        x.plate(0.0, 0.0, &[(-24.0, -17.0), (24.0, -17.0), (33.0, -7.0), (28.0, -6.0), (16.0, -12.0), (-16.0, -12.0), (-28.0, -6.0), (-33.0, -7.0)], tone);
    });
}
/// A paper crown with gems.
pub(super) fn crown(x: &mut Px, c: C) {
    hat(x, "crown", c, |x, tone| {
        x.plate(0.0, 0.0, &[(-22.0, -13.0), (-24.0, -30.0), (-15.0, -22.0), (-9.0, -34.0), (-2.0, -23.0), (4.0, -35.0), (10.0, -23.0), (17.0, -32.0), (19.0, -22.0), (25.0, -29.0), (22.0, -13.0)], tone);
        x.rect(-21.0, -16.0, 42.0, 1.0, tone[4]);
        for q in [-12.0, 0.0, 12.0] {
            gem(x, q, -19.0, 2.0, 0xFFE08A, 0.0);
        }
    });
}
/// A woolly hat with a bobble.
pub(super) fn woolly(x: &mut Px, c: C) {
    hat(x, "woolly", c, |x, tone| {
        x.plate(0.0, 0.0, &[(-22.0, -14.0), (-22.0, -24.0), (-14.0, -33.0), (0.0, -36.0), (14.0, -33.0), (22.0, -24.0), (22.0, -14.0)], tone);
        for i in -22..22 {
            for j in -34..-18 {
                if (j + 40) % 8 < 2 && (i + j + 80) % 4 < 2 && x.get(i as f64, j as f64).is_some() {
                    x.dot(i as f64, j as f64, 0xF6F6F8);
                }
            }
        }
        x.plate(0.0, 0.0, &[(-24.0, -19.0), (24.0, -19.0), (24.0, -12.0), (-24.0, -12.0)], &tones(light(c, 0.3)));
        for i in 0..12 {
            x.rect(-22.0 + i as f64 * 4.0, -18.0, 1.0, 5.0, tone[1]);
        }
        x.disc(0.0, -39.0, 6.0, 0xC9CBDA);
        x.disc(-1.0, -40.0, 5.0, PURE);
    });
}
/// A big leaf, worn as a hat.
pub(super) fn leaf_hat(x: &mut Px, c: C) {
    hat(x, "leaf", c, |x, tone| {
        x.plate(0.0, 0.0, &[(-32.0, -13.0), (-27.0, -23.0), (-13.0, -31.0), (2.0, -33.0), (18.0, -29.0), (29.0, -20.0), (33.0, -12.0), (24.0, -14.0), (17.0, -11.0), (8.0, -15.0), (-2.0, -12.0), (-12.0, -15.0), (-21.0, -11.0)], tone);
        x.line(-28.0, -16.0, 26.0, -19.0, tone[3]);
        for q in [-18.0, -8.0, 3.0, 14.0] {
            x.line(q, -17.0, q + 5.0, -28.0, tone[1]);
        }
        x.line_by(1.0, -32.0, 5.0, -40.0, tone[1], 2.0);
    });
}
/// Headphones with a microphone.
pub(super) fn headphones(x: &mut Px, c: C) {
    let mut a = PI;
    while a <= TAU {
        x.rect(79.0 + a.cos() * 29.0, 79.0 + a.sin() * 24.0, 3.0, 3.0, 0x3B3E49);
        a += 0.03;
    }
    for q in [-1.0, 1.0] {
        x.oval(80.0 + q * 29.0, 82.0, 6.0, 9.0, 0x15171D);
        x.oval(80.0 + q * 29.0, 82.0, 5.0, 8.0, c);
        x.oval(79.0 + q * 29.0, 79.0, 2.0, 3.0, light(c, 0.5));
    }
    x.line_by(54.0, 90.0, 64.0, 101.0, 0x3B3E49, 2.0);
    x.disc(66.0, 101.0, 3.0, 0x15171D);
}
/// A whole box in the pattern of squares, this strong.
pub(super) fn dith_box(x: &mut Px, (px, y): (i32, i32), (w, h): (i32, i32), c: C, a: f64) {
    for j in y..y + h {
        for i in px..px + w {
            dith(x, i as f64, j as f64, c, a);
        }
    }
}
