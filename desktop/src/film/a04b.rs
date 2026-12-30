//! Popcorn: a timer has gone off. The lid rattles on a pan, and then the chat fills with popcorn from the bottom up; the leader
//! wears the lid. Everyone bobs about on top of it, and at the end there's one way to clear it: they eat it all.

use super::a04::{card_tall, idle};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};

/// The button; the eating starts, and ends.
const PRESS: f64 = 4.85;
const EAT: f64 = 5.2;
const EATEN: f64 = 6.75;
const WAIT: (f64, f64) = (4.45, 4.8);
/// How far across the pan is, in squares; how many pieces lie in a row, and how many rows there are.
const PAN: f64 = 60.0;
const ROW: usize = 17;
const ROWS: usize = 12;

pub const SCENE: Scene = Scene {
    id: "A4B",
    name: "Popcorn",
    when: When::Timer,
    len: |_| 8.7,
    wait: Some(WAIT),
    read: 0.85,
    sounds: |_| {
        let mut l: Notes = (0..7).map(|i| (850.0 + i as f64 * 100.0, 1500.0, 900.0, 40.0, 0.1, Hiss)).collect();
        l.extend((0..46).map(|i| {
            let n = i as f64;
            (1450.0 + n * 62.0 + 30.0 * rnd(n), 500.0 + 500.0 * rnd(n), 1500.0, 34.0, 0.12 + 0.06 * rnd(n + 3.0), if i % 3 > 0 { Sine } else { Hiss })
        }));
        l.extend(bing_at(0.75, 988.0));
        l.extend(pop(PRESS));
        l.extend((0..13).map(|i| (EAT * 1000.0 + i as f64 * 115.0, 700.0 + (i % 2) as f64 * 300.0, 300.0, 60.0, 0.12, Hiss)));
        l.push((6950.0, 170.0, 110.0, 300.0, 0.17, Square));
        l
    },
    sample: || Said::new("TIMER", "Popcorn: 3 minutes are up", &["Stop", "5 More Minutes"], false),
    paint,
    words: |t, _, g| {
        let top = surface(t) * CP;
        fade(g, there(t), 0.22, |g, i| {
            let under = cl((CHAT[i].y + 40.0 - top) / 60.0);
            g.shift(if t > 0.9 && t < 4.4 { 1.8 * (t * 40.0 + i as f64).sin() } else { 0.0 }, 0.0);
            g.alpha(1.0 - under);
        });
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| news(t, cx, g, (0.6, PRESS + 0.25), PRESS)),
    ..USUAL
};

fn there(t: f64) -> f64 {
    keys(t, &[(0.12, 0.0), (0.6, 1.0), (6.9, 1.0), (7.5, 0.0)])
}
/// How far down the top of the popcorn is, in squares.
fn surface(t: f64) -> f64 {
    mix(188.0, 97.0, cl((t - 1.6) / 2.75)) + 91.0 * ease((t - EAT - 0.1) / (EATEN - EAT))
}
/// Where the leader is, and how much it's there.
fn lead(t: f64, cx: &Cx) -> (Spot, f64) {
    let k = keys(t, &[(0.25, 0.0), (1.1, 1.0), (7.1, 1.0), (7.95, 0.0)]);
    let y = ((surface(t) - 12.0 + 1.3 * (t * 4.4).sin()) * CP).clamp(290.0, 410.0);
    (cx.go(k, 290.0, mix(380.0, y, keys(t, &[(1.6, 0.0), (2.3, 1.0)])), 0.62, 0.0), k)
}

// ---- the popcorn and the pan

fn piece(x: &mut Px, px: f64, y: f64, big: f64) {
    x.disc(px, y, big + 1.0, 0xC98E2A);
    x.disc(px - big * 0.4, y - big * 0.35, big * 0.85, 0xFFF3CF);
    x.disc(px + big * 0.5, y - big * 0.2, big * 0.7, 0xF7E2A0);
    x.disc(px, y + big * 0.35, big * 0.6, 0xFFE9B0);
    x.rect(px - big * 0.6, y - big * 0.7, 2.0, 1.0, 0xFFFFFF);
}
/// All of it: out of the pan in an arch, down to its place, and into the leader's mouth in the end. The two lowest rows are in
/// front of everybody.
fn popcorn(t: f64, cx: &Cx, l: &mut Layers) {
    let mouth = lead(t, cx).0;
    for n in (0..ROW * ROWS).rev() {
        let (row, f) = ((n / ROW) as f64, n as f64);
        let (ox, oy) = ((n % ROW) as f64 * 10.0 + (row % 2.0) * 5.0 - 3.0 + (rnd(f) - 0.5) * 4.0, 186.0 - row * 8.2 + (rnd(f + 300.0) - 0.5) * 3.0);
        let pops = 1.35 + (row + rnd(f + 600.0) * 1.6) / 13.0 * 2.85;
        let goes = EAT + (11.0 - row + rnd(f + 900.0) * 2.0) / 13.0 * (EATEN - EAT - 0.35);
        let (u, v) = ((t - pops) / 0.5, (t - goes) / 0.35);
        if u <= 0.0 || v >= 1.0 {
            continue;
        }
        let (mut px, mut y, mut big) = (ox, oy, 3.6 + rnd(f + 50.0) * 1.5);
        if u < 1.0 {
            px = mix(PAN, ox, u);
            y = (mix(156.0, oy, u) - ((oy - 92.0) * 0.6).max(12.0) * (PI * u).sin()).max(91.0);
            big *= 0.5 + 0.5 * u;
        }
        if v > 0.0 {
            (px, y) = (mix(px, mouth.x / CP, v * v), mix(y, mouth.y / CP + 7.0, v * v));
            big *= 1.0 - 0.6 * v;
        } else if u > 1.0 && t < 4.6 {
            y -= 1.2 * (t * 9.0 + f).sin().max(0.0);
        }
        piece(if n < ROW * 2 && v <= 0.0 { &mut l.f } else { &mut l.m }, px, y, big);
    }
}
fn lid(x: &mut Px, px: f64, y: f64) {
    for j in 0..8 {
        let n = j as f64;
        let w = 30.0 * (1.0 - ((7.6 - n) / 8.0).powi(2)).sqrt();
        x.rect(px - w, y - 8.0 + n, 2.0 * w, 1.0, if j < 2 { 0xFFFFFF } else if j < 5 { 0xC6CBDA } else { 0x8E93A8 });
    }
    x.rect(px - 3.0, y - 12.0, 6.0, 4.0, 0x23262F);
}
/// A red pan on blue flames, standing on `y`.
fn pan(x: &mut Px, y: f64, c: f64) {
    for i in 0..9 {
        let (n, h) = (i as f64, 3.0 + 2.0 * (c * 13.0 + i as f64 * 2.0).sin());
        x.rect(PAN - 18.0 + n * 4.4, y - h, 2.0, h, 0x5AA8FF);
        x.rect(PAN - 18.0 + n * 4.4, y - h * 0.5, 2.0, h * 0.5, 0xCFE6FF);
    }
    x.rect(PAN - 26.0, y, 52.0, 2.0, 0x3B3E49);
    x.plate_by(PAN, y - 4.0, &[(-29.0, -27.0), (29.0, -27.0), (26.0, 0.0), (-26.0, 0.0)], &tones(0xD8403A), 0.15, 0.0);
    x.rect(PAN - 30.0, y - 32.0, 60.0, 3.0, 0xC6CBDA);
    x.rect(PAN - 30.0, y - 32.0, 60.0, 1.0, 0xFFFFFF);
    x.rect(PAN + 29.0, y - 27.0, 24.0, 5.0, 0x23262F);
    x.rect(PAN + 29.0, y - 27.0, 24.0, 1.0, 0x6B7080);
    x.rect(PAN - 22.0, y - 26.0, 3.0, 17.0, 0xFF9A8A);
}
/// A tiled wall and a worktop.
fn kitchen(x: &mut Px) {
    for j in 0..19 {
        for i in 0..20 {
            let (a, b) = (i as f64 * 8.0, 44.0 + j as f64 * 8.0);
            x.rect(a, b, 8.0, 8.0, if (i + j) % 2 > 0 { 0x263A52 } else { 0x1F3046 });
            x.rect(a, b, 7.0, 1.0, 0x31496A);
        }
    }
    x.rect(0.0, 180.0, 160.0, 9.0, 0x8E93A8);
    x.rect(0.0, 180.0, 160.0, 1.0, 0xE8EAF2);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = there(t);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k * 0.95, kitchen);
    let y = 187.0 + 60.0 * (1.0 - keys(t, &[(0.2, 0.0), (0.75, 1.0), (6.75, 1.0), (7.3, 0.0)]));
    let rattle = if t < 1.6 { (t * 34.0).sin().abs() * keys(t, &[(0.9, 0.0), (1.5, 1.0)]) } else { 0.0 };
    pan(&mut l.m, y, cx.c);
    if t < 1.55 {
        lid(&mut l.m, PAN + (t * 41.0).sin() * rattle, y - 32.0 - 3.0 * rattle);
    }
    if t > 0.9 && t < 1.6 {
        for i in 0..4 {
            let (u, side) = ((t * 2.0 + i as f64 / 4.0) % 1.0, if i % 2 > 0 { 1.0 } else { -1.0 });
            l.m.disc(PAN + side * (30.0 + 8.0 * u), y - 36.0 - 9.0 * u, 3.0 * (1.0 - u), 0xD9DEEA);
        }
    }
    popcorn(t, cx, l);
    cut(&mut l.m);
    cut(&mut l.f);
}

// ---- the leader

/// A dark place in the popcorn behind somebody's eyes, `w` of it there.
fn hollow(x: &mut Px, w: f64, e: &Pair) {
    if w > 0.0 {
        let (a, b) = (80.0 + e.x / SQ, 81.0 + e.y / SQ);
        thinned(x, w, |x| {
            x.oval(a, b, 34.0, 18.0, 0x5A3E1E);
            x.oval(a, b, 32.0, 16.0, 0x2A1C10);
        });
    }
}
fn hollow_there(t: f64) -> f64 {
    keys(t, &[(2.2, 0.0), (2.6, 1.0), (6.2, 1.0), (6.6, 0.0)])
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let (p, k) = lead(t, cx);
    let munch = keys(t, &[(EAT, 0.0), (EAT + 0.2, 1.0), (EATEN - 0.1, 1.0), (EATEN + 0.05, 0.0)]);
    let fat = keys(t, &[(EAT + 0.2, 0.0), (EATEN, 1.0), (6.98, 1.0), (7.12, 0.0)]);
    e.open = (1.0 - 0.5 * munch * (t * 13.0).sin().abs()) * (1.0 - 0.55 * bump(t, 6.9, 7.15));
    (e.w, e.h) = (1.0 + 0.24 * fat, 1.0 + 0.05 * fat);
    e.x = k * keys(t, &[(0.9, 0.0), (1.15, -13.0), (1.6, -13.0), (1.9, 0.0), (2.4, -9.0), (3.0, 8.0), (3.6, -8.0), (4.2, 0.0)]);
    e.y = k * keys(t, &[(0.9, 0.0), (1.15, 8.0), (1.55, 8.0), (1.75, -8.0), (2.3, -8.0), (2.6, 0.0)]);
    e.size = 1.0 + 0.12 * bump(t, 1.5, 2.1);
    e.blink(t, 2.75);
    e.joyful(t, 3.7, 4.7, 4.0);
    e.joyful(t, 7.15, 7.95, 0.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| hollow(x, hollow_there(t), &e)));
    a.over = Some(Box::new(move |x| lid_hat(x, t, p, &e)));
    a
}
/// The lid comes flying off the pan and onto its head, and is tossed away before the meal. And crumbs, at the end.
fn lid_hat(x: &mut Px, t: f64, p: Spot, e: &Pair) {
    let (dx, dy) = (r(e.x / SQ), r(e.y / SQ));
    let (u, off) = (cl((t - 1.55) / 0.95), cl((t - EAT) / 0.6));
    if t > 1.55 && off <= 0.0 {
        let (fx, fy) = ((PAN * CP - p.x) / p.s / SQ, (153.0 * CP - p.y) / p.s / SQ);
        x.with(|x| {
            x.shift(80.0 + mix(fx, 0.0, u) + dx, 80.0 + mix(fy, -15.0, u) - 40.0 * (PI * u).sin() * (1.0 - u * 0.3) + dy);
            x.turn((1.0 - u) * TAU);
            lid(x, 0.0, 0.0);
        });
    } else if off > 0.0 {
        toss(x, off, 60.0, dx, |x| lid(x, 80.0, 65.0));
    }
    if t > 6.9 && t < 7.6 {
        let v = (t - 6.9) / 0.7;
        for i in 0..4 {
            let n = i as f64;
            x.disc(80.0 - 8.0 * n * v - 6.0, 98.0 + 9.0 * v - 6.0 * v * v * n, (3.5 - n * 0.4) * (1.0 - v), if i % 2 > 0 { 0xFFF3CF } else { 0xF7E2A0 });
        }
    }
}

// ---- the others

/// A striped tub of popcorn.
fn tub(x: &mut Px, y: f64, h: f64, c: C) {
    x.plate_by(80.0, y, &[(-16.0, 0.0), (16.0, 0.0), (12.0, h), (-12.0, h)], &[0x8E93A8, 0xC9CBDA, 0xF4F5FA, 0xFFFFFF, 0xFFFFFF], 0.1, 0.0);
    for i in 0..4 {
        for j in 1..h as i32 - 1 {
            let w = 16.0 - j as f64 * 4.0 / h;
            x.rect(80.0 - w + (i as f64 * 2.0 + 0.5) * w * 2.0 / 8.0, y + j as f64, w * 2.0 / 8.0, 1.0, c);
        }
    }
    for i in 0..6 {
        piece(x, 67.0 + i as f64 * 5.2, y - 1.0 - (i % 2) as f64 * 3.0, 3.0);
    }
}
/// Cardboard glasses with a red side and a blue one.
fn film_specs(x: &mut Px) {
    const CARD: C = 0xF4F5FA;
    x.rect(50.0, 66.0, 60.0, 3.0, CARD);
    for s in [-1.0, 1.0] {
        let a = 80.0 + s * 15.0;
        x.rect(a - 13.0, 68.0, 26.0, 3.0, CARD);
        x.rect(a - 13.0, 89.0, 26.0, 3.0, CARD);
        x.rect(a - 13.0, 68.0, 3.0, 24.0, CARD);
        x.rect(a + 10.0, 68.0, 3.0, 24.0, CARD);
        for j in 71..89 {
            for i in (0..20).filter(|i| (i + j) % 2 > 0) {
                x.dot(a - 10.0 + i as f64, j as f64, if s < 0.0 { 0xFF4A4A } else { 0x4AA8FF });
            }
        }
    }
}
fn usher_hat(x: &mut Px, c: C) {
    x.plate(80.0, 67.0, &[(-20.0, 1.0), (-12.0, -11.0), (12.0, -11.0), (20.0, 1.0)], &tones(c));
    x.rect(59.0, 65.0, 42.0, 4.0, 0xF4F5FA);
}
/// A salt cellar, shaken while it still pops.
fn salt(x: &mut Px, t: f64, c: C) {
    let y = 96.0 - 8.0 * (t * 10.0).sin().max(0.0) * keys(t, &[(1.6, 0.0), (1.8, 1.0), (4.6, 1.0), (4.8, 0.0)]);
    x.plate(40.0, y, &[(-7.0, -10.0), (7.0, -10.0), (9.0, 8.0), (-9.0, 8.0)], &tones(0xE8EAF2));
    x.rect(34.0, y + 7.0, 13.0, 5.0, 0x8E93A8);
    x.words("SALT", 40.0, y - 3.0, 1.0, c, None, flat);
    if t > 1.6 && t < 4.7 {
        for i in 0..9 {
            let n = i as f64;
            x.dot(34.0 + rnd(n) * 13.0, y + 13.0 + 26.0 * ((t * 2.0 + n / 9.0) % 1.0), 0xFFFFFF);
        }
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let swims = |low: f64, late: f64| (surface(t) - low + 1.5 * (t * 5.0 + late).sin()) * CP;
    let w = hollow_there(t);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let part = match i {
            0 => Part { a: 0.8, b: 6.55, at: Some((62.0, swims(9.0, 0.0).clamp(294.0, 446.0), 0.38)), look: Some((170.0, 420.0)), ..PART },
            1 => Part { a: 0.95, b: 6.65, at: Some((146.0, swims(9.0, 2.0).min(keys(t, &[(1.5, 372.0), (2.2, 446.0)])).max(292.0), 0.38)), look: Some((170.0, 430.0)), ..PART },
            2 => Part { a: 1.05, b: 6.75, at: Some((404.0, swims(9.0, 4.0).clamp(294.0, 440.0), 0.38)), look: Some((300.0, 470.0)), ..PART },
            _ => Part { a: 1.0, b: 6.8, ..PART },
        };
        let (k, on) = part.join(q, t, cx, i);
        // (munching)
        let u = k * keys(t, &[(EAT, 0.0), (EAT + 0.2, 1.0), (6.4, 1.0), (6.6, 0.0)]) * (t * 12.0 + n).sin().abs();
        q.e.open *= 1.0 - 0.4 * u;
        q.e.y += 5.0 * u;
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        let e = q.e;
        q.under(on, move |x| hollow(x, w, &e));
        match i {
            0 => {
                q.hat(on, move |x| tub(x, 47.0, 19.0, c));
                q.held(on, move |x| tub(x, 101.0, 22.0, c));
            }
            1 => q.hat(on, film_specs),
            2 => {
                q.hat(on, move |x| usher_hat(x, c));
                q.held(on, move |x| salt(x, t, c));
            }
            _ => q.hat(on, move |x| tub(x, 49.0, 18.0, c)),
        }
    }
}

// ------------------------------------------------- what several of the announcements share ---

/// One of the others' part in it: when it leaves its seat and when it goes back, how long each takes, where it goes (without
/// that it stays on the shelf), its way there and back as in `Actor::near`, and what it looks at.
#[derive(Clone, Copy)]
pub(super) struct Part {
    pub a: f64,
    pub b: f64,
    pub out: f64,
    pub home: f64,
    pub at: Option<(f64, f64, f64)>,
    pub way: (u8, u8),
    pub look: Option<(f64, f64)>,
}
pub(super) const PART: Part = Part { a: 0.0, b: 0.0, out: 0.85, home: 0.9, at: None, way: (2, 2), look: None };
impl Part {
    /// Move it there. Gives how much it's there, and how much of what it wears is on.
    pub(super) fn join(&self, q: &mut Actor, t: f64, cx: &Cx, i: usize) -> (f64, f64) {
        let on = worn(t, self.a - 0.1, self.b - 0.25, if self.at.is_some() { 0 } else { i });
        let Some((x, y, s)) = self.at else { return (on, on) };
        let k = keys(t, &[(self.a, 0.0), (self.a + self.out, 1.0), (self.b, 1.0), (self.b + self.home, 0.0)]);
        q.near(cx, i, k, x, y, s, 0.0, if t < (self.a + self.b) / 2.0 { self.way.0 } else { self.way.1 });
        if let Some((x, y)) = self.look {
            q.look(k * (1.0 - q.e.joy), x, y);
        }
        (k, on)
    }
}
impl<'a> Actor<'a> {
    /// Draw this in front of them too.
    fn also(&mut self, f: impl Fn(&mut Px) + 'a) {
        let was = self.over.take();
        self.over = Some(Box::new(move |x| {
            if let Some(w) = &was {
                w(x);
            }
            f(x);
        }));
    }
    /// A hat, `w` of it on. It goes where the eyes go, so it comes after whatever moves them.
    pub(super) fn hat(&mut self, w: f64, f: impl Fn(&mut Px) + 'a) {
        let e = self.e;
        self.also(move |x| don(x, &e, w, &f));
    }
    /// Something it holds, or has in front of it.
    pub(super) fn held(&mut self, w: f64, f: impl Fn(&mut Px) + 'a) {
        if w >= 0.03 {
            self.also(move |x| thinned(x, w, &f));
        }
    }
    /// Something behind its eyes.
    pub(super) fn under(&mut self, w: f64, f: impl Fn(&mut Px) + 'a) {
        if w >= 0.03 {
            self.under = Some(Box::new(move |x| thinned(x, w, &f)));
        }
    }
}
/// The messages, faded to `least` when `k` is 1; `f` moves each.
pub(super) fn fade(g: &mut G, k: f64, least: f64, f: impl Fn(&mut G, usize)) {
    let a = mix(1.0, least, k);
    for i in (0..4).filter(|_| a >= 0.01) {
        g.with(|g| {
            g.alpha(a);
            f(g, i);
            g.msg(i);
        });
    }
}
/// The scenery behind the messages, this solid.
pub(super) fn behind(x: &mut Px, k: f64, f: impl FnOnce(&mut Px)) {
    if k <= 0.0 {
        return;
    }
    let mut l = Px::new(SW, SH);
    f(&mut l);
    x.with(|x| {
        x.only(0.0, 44.0, 160.0, 145.0);
        x.alpha(k);
        x.show(&l, 0.0, 0.0);
    });
}
/// Nothing over the header or the field.
pub(super) fn cut(x: &mut Px) {
    x.clear(0.0, 0.0, 160.0, 44.0);
    x.clear(0.0, 189.0, 160.0, 26.0);
}
/// What was on a head at `y` is thrown off to the right, spinning: `u` of the way, `dx` from the middle.
pub(super) fn toss(x: &mut Px, u: f64, y: f64, dx: f64, f: impl FnOnce(&mut Px)) {
    if u >= 1.0 {
        return;
    }
    let mut l = Px::new(160, 160);
    f(&mut l);
    x.with(|x| {
        x.shift(80.0 + dx + 105.0 * u, y - 70.0 * u * (1.0 - u) * 1.6 + 34.0 * u * u);
        x.turn(2.6 * u);
        x.show(&l, -80.0, -y);
    });
}
/// A white card with a word on it, held up.
pub(super) fn sign(x: &mut Px, px: f64, y: f64, s: &str, c: C) {
    let w = (s.chars().count() as f64 * 4.0 - 1.0) * 2.0 + 6.0;
    x.rect(px - w / 2.0, y, w, 16.0, 0x5F6474);
    x.rect(px - w / 2.0, y - 1.0, w, 16.0, 0xF5F3EA);
    x.words(s, px, y + 2.0, 2.0, c, None, flat);
}
/// The announcement's card at the top of the chat, from `a` to `b`; a long one is a little smaller, so that nobody is under it.
pub(super) fn news(t: f64, cx: &Cx, g: &mut G, (a, b): (f64, f64), press: f64) {
    let k = keys(t, &[(a, 0.0), (a + 0.3, 1.0), (b, 1.0), (b + 0.3, 0.0)]);
    let s = [1.0, 0.9, 0.82].into_iter().find(|s| s * card_tall(cx, 420.0 / s) <= 131.0).unwrap_or(0.76);
    g.shift(14.0, 134.0);
    g.scale(s, s);
    g.notice(0.0, 0.0, 420.0 / s, k, cx.press(t, press, press + 0.28));
}
/// The announcement's buttons with their middle at `x`, no wider than `room`.
pub(super) fn row(g: &mut G, x: f64, y: f64, room: f64, down: Option<usize>, live: bool) {
    let l = &g.cx.said.btn;
    if l.is_empty() {
        return;
    }
    let w = g.buttons_wide(l);
    let k = (room / w).min(1.0);
    g.with(|g| {
        g.shift(x, y + 16.0 * (1.0 - k));
        g.scale(k, k);
        g.buttons(l, -w / 2.0, 0.0, down, live);
    });
}
