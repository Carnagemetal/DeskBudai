//! Firework Night: two rockets go up over the rooftops and take their time to spell HAPPY BIRTHDAY. More of them burst round it,
//! and then the letters come down as embers. The others light the fuses, cover their ears and wave sparklers.

use super::a04::{card_tall, idle};
use super::a09::{dith, path, slab, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

const PRESS: f64 = 5.15;
const STAY: (f64, f64) = (4.84, 4.9);
const COLS: [C; 5] = [0xFF8FA3, 0xFFD166, 0x7FE0C8, 0x9CC4FF, 0xC9B3FF];
/// The two that spell: lit, burst, and where from and to (in squares).
const SPELL: [(f64, f64, f64, f64, f64); 2] = [(0.55, 1.15, 46.0, 80.0, 102.0), (0.8, 1.4, 112.0, 80.0, 126.0)];
/// The ones that only burst: when, how long the way up takes, where, their colour.
const BURST: [(f64, f64, f64, f64, C); 6] = [(2.7, 0.7, 22.0, 104.0, 0xFFD166), (3.5, 0.7, 140.0, 100.0, 0x7FE0C8), (4.3, 0.7, 14.0, 136.0, 0xFF8FA3), (5.35, 0.4, 80.0, 86.0, 0xC9B3FF), (5.6, 0.6, 40.0, 104.0, 0x9CC4FF), (5.85, 0.6, 122.0, 108.0, 0xFFD166)];
/// While it waits, the first three go up again this often.
const AGAIN: f64 = 3.3;
const EMBERS: [C; 2] = [0x8E93A8, 0x5F6474];

pub const SCENE: Scene = Scene {
    id: "A7C",
    name: "Firework Night",
    when: When::Party,
    len: |_| 7.9,
    wait: Some(STAY),
    read: 1.8,
    tidy: false,
    sounds: |_| {
        let mut l: Notes = SPELL.iter().flat_map(|r| [(r.0 * 1000.0, 500.0, 1900.0, (r.1 - r.0) * 1000.0, 0.08, Sine), (r.1 * 1000.0, 190.0, 70.0, 300.0, 0.2, Sine), (r.1 * 1000.0 + 90.0, 3000.0, 1800.0, 700.0, 0.05, Hiss)]).collect();
        l.extend(BURST.iter().flat_map(|e| [((e.0 - 0.5) * 1000.0, 500.0, 1500.0, 450.0, 0.04, Sine), (e.0 * 1000.0, 170.0, 70.0, 260.0, 0.12, Sine), (e.0 * 1000.0 + 80.0, 2800.0, 1700.0, 500.0, 0.03, Hiss)]));
        l.extend(tune(1.9, &[659.0, 784.0, 988.0, 1319.0], 0.08, 120.0, Square));
        l.extend(pop(PRESS));
        l
    },
    sample: || Said::new("TODAY", "It's Sam's birthday", &["Send A Message", "Thanks"], false),
    paint,
    words: |t, _, g| g.all_by(|_| (1.0 - on(t), 0.0, 0.0)),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| see(t, cx, g, (1.5, 5.4), (STAY.1, PRESS))),
    ..USUAL
};

// ------------------------------------------------- what several of these announcements share ---

/// The scenery, this solid, only where the messages are.
pub(super) fn scenery(b: &mut Px, k: f64, f: impl FnOnce(&mut Px)) {
    if k <= 0.0 {
        return;
    }
    let mut l = Px::new(SW, SH);
    f(&mut l);
    b.with(|b| {
        b.only(0.0, 44.0, 160.0, 145.0);
        b.alpha(k);
        b.show(&l, 0.0, 0.0);
    });
}
/// Nothing over the header, nor over the field.
pub(super) fn trim(l: &mut Layers) {
    for x in [&mut l.b, &mut l.m] {
        x.clear(0.0, 0.0, 160.0, 44.0);
        x.clear(0.0, 189.0, 160.0, 26.0);
    }
}
/// The announcement's card, from when to when. The button is down from when the wait is over (`on`) till a moment after `press`.
pub(super) fn see(t: f64, cx: &Cx, g: &mut G, (a, b): (f64, f64), (on, press): (f64, f64)) {
    g.notice(14.0, 134.0, 420.0, keys(t, &[(a, 0.0), (a + 0.3, 1.0), (b, 1.0), (b + 0.3, 0.0)]), cx.press(t, on, press + 0.28));
}
/// How many squares lower things under the card have to be, when it's so tall that it gets to this row.
pub(super) fn lower(cx: &Cx, row: f64) -> f64 {
    ((134.0 + card_tall(cx, 420.0) + 8.0) / CP - row).max(0.0)
}
/// One of the others' way from its seat and back.
#[derive(Clone, Copy)]
pub(super) struct Trip {
    /// when it leaves, and when it goes back
    pub a: f64,
    pub b: f64,
    /// how long that takes, there and back
    pub long: (f64, f64),
    /// how it goes there and back (`Actor::near`)
    pub way: (u8, u8),
}
impl Trip {
    pub(super) const fn new(a: f64, b: f64, there: u8) -> Trip {
        Trip { a, b, long: (0.85, 0.9), way: (there, 2) }
    }
    /// It's on its way to this place, or there, or on its way back. Gives how far there it is, and how much of its clothes.
    pub(super) fn go(self, q: &mut Actor, cx: &Cx, t: f64, i: usize, (x, y, s): (f64, f64, f64)) -> (f64, f64) {
        let k = keys(t, &[(self.a, 0.0), (self.a + self.long.0, 1.0), (self.b, 1.0), (self.b + self.long.1, 0.0)]);
        q.near(cx, i, k, x, y, s, 12.0, if t < (self.a + self.b) / 2.0 { self.way.0 } else { self.way.1 });
        (k, worn(t, self.a - 0.1, self.b - 0.25, 0))
    }
}
/// It looks there, unless it's laughing.
pub(super) fn watch(q: &mut Actor, k: f64, (x, y): (f64, f64)) {
    q.look(k * (1.0 - q.e.joy), x, y);
}
/// A hat, and something else in front of it. `w`: this much of them.
pub(super) fn dress<'a>(q: &mut Actor<'a>, w: f64, hat: Option<Rc<Pic>>, it: impl Fn(&mut Px) + 'a) {
    let e = q.e;
    q.over = Some(Box::new(move |x| {
        if let Some(h) = &hat {
            don(x, &e, w, |x| x.stamp(h, 80.0, 80.0));
        }
        if w >= 0.03 {
            thinned(x, w, &it);
        }
    }));
}
/// They all still blink while it waits, till `end`.
pub(super) fn awake(l: &mut [Actor], t: f64, cx: &Cx, end: f64) {
    for (i, q) in l.iter_mut().enumerate() {
        idle(&mut q.e, t, cx, end, 0.7 + i as f64 * 0.53);
    }
}
/// A woolly hat with a bobble.
pub(super) fn bobble(c: C) -> Rc<Pic> {
    pic(&format!("a7c bobble{c}"), 84, 70, (42.0, 54.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-22.0, -14.0), (-22.0, -24.0), (-14.0, -33.0), (0.0, -36.0), (14.0, -33.0), (22.0, -24.0), (22.0, -14.0)], &t);
        for i in -22..22 {
            for j in -34..-18 {
                if (j + 40) % 8 < 2 && (i + j + 80) % 4 < 2 && x.get(i as f64, j as f64).is_some() {
                    x.dot(i as f64, j as f64, 0xF6F6F8);
                }
            }
        }
        x.plate(0.0, 0.0, &[(-24.0, -19.0), (24.0, -19.0), (24.0, -12.0), (-24.0, -12.0)], &tones(light(c, 0.3)));
        for i in 0..12 {
            x.rect(-22.0 + i as f64 * 4.0, -18.0, 1.0, 5.0, t[1]);
        }
        x.disc(0.0, -39.0, 6.0, 0xC9CBDA);
        x.disc(-1.0, -40.0, 5.0, 0xFFFFFF);
    })
}
/// Stars, some of them big, that twinkle: so many, down to this row.
pub(super) fn stars(x: &mut Px, c: f64, many: i32, foot: f64) {
    for i in 0..many {
        let n = i as f64;
        let (px, y) = (r(3.0 + rnd(n) * 153.0), r(47.0 + rnd(n + 60.0) * (foot - 47.0)));
        let q = (c * (1.5 + rnd(n + 3.0) * 2.0) + n).sin();
        if i % 8 == 0 {
            x.spark(px, y, if q > 0.2 { 2.0 } else { 1.0 }, 0xFFF6D0);
        } else {
            x.dot(px, y, if q > -0.3 { 0xE8EAFF } else { blend(0xE8EAFF, 0x202040, 0.5) });
        }
    }
}

// ---- the night
fn on(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.7, 1.0), (6.6, 1.0), (7.3, 0.0)])
}
fn ground(i: i32) -> f64 {
    176.0 + 1.5 * (i as f64 * 0.1).sin()
}
fn town() -> Rc<Pic> {
    pic("a7c town", SW, SH, (0.0, 0.0), |x| {
        for i in 0..160 {
            let n = i as f64;
            let h = 30.0 + 8.0 * (n * 0.045 + 1.0).sin() + 3.0 * (n * 0.13).sin();
            x.rect(n, 189.0 - h, 1.0, h, 0x171A38);
        }
        for i in 0..12 {
            let n = i as f64;
            let (px, h) = (n * 14.0 + rnd(n) * 5.0, 12.0 + rnd(n + 4.0) * 12.0);
            let y = 172.0 - 6.0 * (px * 0.045 + 1.0).sin();
            x.rect(px, y - h, 10.0, h + 20.0, 0x0F1128);
            x.plate(r(px), r(y - h), &[(-1.0, 0.0), (5.0, -6.0), (11.0, 0.0)], &[0x0A0C1E, 0x0F1128, 0x14173A, 0x14173A, 0x1C2048]);
            if i % 2 == 1 {
                x.rect(px + 3.0, y - h + 4.0, 3.0, 3.0, 0xFFD98A);
            }
        }
        for i in 0..160 {
            x.rect(i as f64, ground(i), 1.0, 14.0, 0x0B1A1C);
        }
    })
}
/// The letters' squares and which letter each belongs to.
fn letters(s: &str, y: f64) -> Vec<(f64, f64, usize)> {
    let wide = s.len() as f64 * 4.0 - 1.0;
    let mut x = Px::new(wide as i32, 5);
    x.words(s, wide / 2.0, 0.0, 1.0, 0xFFFFFF, None, flat);
    let cells = (0..s.len()).flat_map(|i| (0..5).flat_map(move |j| (0..3).map(move |k| (i, j, i * 4 + k))));
    cells.filter(|q| x.get(q.2 as f64, q.1 as f64).is_some()).map(|(i, j, k)| (80.0 + (k as f64 - wide / 2.0) * 4.0, y + j as f64 * 4.0, i)).collect()
}
/// One word: its sparks fly to their places, twinkle there, and rain down at the end.
fn spell(x: &mut Px, (t, c): (f64, f64), at: f64, l: &[(f64, f64, usize)], (cx, cy): (f64, f64), o: usize) {
    let u = t - at;
    if u < 0.0 {
        return;
    }
    let (e, f) = (1.0 - (-u * 4.6).exp(), (t - 5.35).max(0.0));
    for (n, (tx, ty, i)) in l.iter().enumerate() {
        let m = n as f64;
        let k = rnd(m + o as f64);
        if k < (f - 0.2) * 1.3 {
            continue;
        }
        let (s, z) = (rnd(m + o as f64 + 30.0) * TAU).sin_cos();
        let q = (PI * cl(u / 0.9)).sin() * 13.0 * k;
        let px = mix(cx, *tx, e) + z * q + f * f * 10.0 * (k - 0.5);
        let y = mix(cy, *ty, e) + s * q + f * f * (26.0 + 20.0 * k);
        let own = COLS[(i + o) % 5];
        let col = if (c * 3.0 + m * 1.7 + k * 9.0).sin() > 0.75 { 0xFFF9E6 } else if f > 0.4 { blend(own, 0xB4543A, f - 0.4) } else { own };
        if u > 0.7 && f < 0.05 {
            x.rect(px, y, 4.0, 4.0, blend(col, 0x1B204D, 0.35));
        }
        x.rect(px, y, 3.0, 3.0, col);
        if u < 0.8 && n % 2 == 1 {
            x.dot(mix(cx, px, 0.8), mix(cy, y, 0.8), own);
        }
    }
}
fn flower(x: &mut Px, u: f64, px: f64, y: f64, c: C) {
    if !(0.0..=1.0).contains(&u) {
        return;
    }
    let e = 1.0 - (-u * 5.0).exp();
    for i in 0..34 {
        let n = i as f64;
        if rnd(n) < (u - 0.35) * 1.6 {
            continue;
        }
        let rad = if i % 2 == 1 { 20.0 } else { 12.0 } * e;
        let (s, z) = (n / 34.0 * TAU * 2.03).sin_cos();
        let (a, b, big) = (px + z * rad, y + s * rad + 16.0 * u * u, if u < 0.4 { 2.0 } else { 1.0 });
        x.rect(a, b, big, big, if i % 2 == 1 { c } else { 0xFFF3D0 });
        x.dot(a - z * 3.0, b - s * 3.0, blend(c, 0x10142E, 0.5));
    }
    x.glow(px, y, r(24.0 * e + 1.0) as i32, c, 0.28 * (1.0 - u));
}
/// A rocket on its way up, `u` of it done, with its tail.
fn climb(x: &mut Px, c: f64, u: f64, from: f64, to: (f64, f64)) {
    if !(0.0..=1.0).contains(&u) {
        return;
    }
    let e = 1.0 - (1.0 - u).powi(2);
    let (px, y) = (mix(from, to.0, e), mix(180.0, to.1, e));
    x.rect(px - 1.0, y - 3.0, 3.0, 5.0, 0xFFF3D0);
    for i in 1..14 {
        let n = i as f64;
        if rnd(n + r(c * 20.0)) > 0.35 {
            x.dot(mix(from, px, 1.0 - n * 0.03) + (rnd(n) - 0.5) * 3.0, y + n * 2.2, if i < 5 { 0xFFD166 } else { 0xD8703A });
        }
    }
}
/// The tube a rocket stands in, and the rocket.
fn tube(x: &mut Px, t: f64, lit: f64, px: f64, down: f64) {
    slab(x, px - 3.0, 175.0 + down, 7.0, 13.0, &[0x1C4A3A, 0x2F7A5A, 0x46A078, 0x7FD0A8, 0xCFF5E0]);
    x.rect(px - 1.0, 170.0 + down, 3.0, 6.0, 0x46A078);
    if t < lit {
        slab(x, px - 2.0, 155.0 + down, 5.0, 12.0, &tones(0xD8323F));
        x.plate(px, r(155.0 + down), &[(-3.0, 0.0), (0.0, -6.0), (4.0, 0.0)], &tones(0xFFC740));
        x.rect(px, 167.0 + down, 1.0, 8.0, 0xC9BFA6);
    } else {
        for i in 0..2 {
            x.steam(t, lit + i as f64 * 0.2, (px, 168.0), (4.0, -14.0), 0.9, 6, EMBERS, i as f64);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = on(t);
    scenery(&mut l.b, k, |x| {
        x.bands(160.0, 44.0, 189.0, &[0x080B22, 0x0D1130, 0x13183F, 0x1B204D, 0x26295A, 0x343264]);
        stars(x, cx.c, 36, 150.0);
        x.stamp(&town(), 0.0, 0.0);
    });
    if k >= 0.4 {
        let (x, low) = (&mut l.m, lower(cx, 91.0));
        for q in SPELL {
            tube(x, t, q.0, q.2, (1.0 - ease((k - 0.4) / 0.6)) * 30.0);
            climb(x, cx.c, (t - q.0) / (q.1 - q.0), q.2, (q.3, q.4 + low));
        }
        spell(x, (t, cx.c), SPELL[0].1, &letters("HAPPY", 92.0 + low), (80.0, 102.0 + low), 0);
        spell(x, (t, cx.c), SPELL[1].1, &letters("BIRTHDAY", 117.0 + low), (80.0, 126.0 + low), 2);
        let mut go = |now: f64, (a, d, px, y, c): (f64, f64, f64, f64, C)| {
            climb(x, cx.c, (now - a + d) / d, if px < 80.0 { px + 12.0 } else { px - 12.0 }, (px, y));
            flower(x, (now - a) / 1.5, px, y, c);
        };
        // (the first ones have a time of their own: they go up again and again while it waits, and those in the air fly on)
        for q in &BURST[..3] {
            let turn = ((cx.c - q.0 + q.1) / AGAIN).floor().max(0.0);
            let since = cx.c - turn * AGAIN;
            if turn < 1.0 || since - q.0 + q.1 > t - STAY.1 {
                go(since, *q);
            }
        }
        BURST[3..].iter().for_each(|q| go(t, *q));
        // the glow of it all on the ground
        let glow = keys(t, &[(1.15, 0.0), (1.6, 1.0), (5.4, 1.0), (6.2, 0.0)]);
        (0..160).for_each(|i| dith(x, i as f64, ground(i).round(), 0xC98AA8, 0.6 * glow));
    }
    trim(l);
}

// ---- who's there
/// A sparkler's sparks round here: how many, how far, and how big.
fn sparks(x: &mut Px, c: f64, (px, y): (f64, f64), many: i32, far: f64, big: f64, cols: [C; 2]) {
    let now = r(c);
    for i in 0..many {
        let n = i as f64;
        let ((s, z), rad) = ((rnd(n + now) * TAU).sin_cos(), 3.0 + rnd(n * 3.0 + now) * far);
        x.rect(px + z * rad, y + s * rad, big, big, cols[i as usize % 2]);
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let there = Spot { x: 372.0, y: 452.0, s: 0.54 };
    let p = path(t, &[(0.3, cx.home), (1.15, there), (6.2, there), (7.3, cx.home)]);
    let u = keys(t, &[(1.0, 0.0), (1.2, 1.0), (2.0, 1.0), (2.3, 0.5), (5.0, 0.5), (5.3, 1.0), (6.0, 1.0), (6.2, 0.0)]);
    e.y -= 9.0 * u;
    e.x -= 10.0 * u;
    e.size = 1.0 + 0.1 * keys(t, &[(1.2, 0.0), (1.4, 1.0), (2.0, 1.0), (2.3, 0.0)]);
    e.blink(t, 2.6);
    e.joyful(t, 2.8, 3.8, 6.0);
    e.blink(t, 4.6);
    e.joyful(t, 5.5, 7.2, 7.0);
    idle(&mut e, t, cx, STAY.1, 1.6);
    let (w, c) = (worn(t, 0.75, 6.35, 0), cx.c);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(Box::new(move |x| {
        don(x, &e, w, |x| {
            x.stamp(&bobble(0x7A4FE0), 80.0, 80.0);
            if keys(t, &[(2.2, 0.0), (2.4, 1.0), (5.9, 1.0), (6.1, 0.0)]) <= 0.0 {
                return;
            }
            // it writes an eight in the air with a sparkler
            let at = |c: f64| (36.0 + 7.0 * (c * 3.2).cos(), 86.0 + 11.0 * (c * 6.4).sin());
            let q = at(c);
            x.line_by(52.0, 118.0, q.0, q.1, 0x8E93A8, 2.0);
            for i in 1..16 {
                let q = at(c - i as f64 * 0.035);
                x.rect(q.0, q.1, 2.0, 2.0, blend(0xFFD166, 0x5A3A4A, i as f64 / 16.0));
            }
            sparks(x, c * 14.0, q, 14, 9.0, 1.0, [0xFFF3D0; 2]);
            x.disc(q.0, q.1, 2.6, 0xFFF9E6);
        });
    }));
    a
}
/// One lights the fuses, one covers its ears, the rest have sparklers.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let up = (224.0, 300.0);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c, now) = (i as f64, HATS[i], cx.c);
        match i {
            0 => {
                let (k, w) = Trip { long: (0.6, 0.9), ..Trip::new(0.05, 6.4, 1) }.go(q, cx, t, i, (72.0, 478.0, 0.4));
                watch(q, k, up);
                let u = keys(t, &[(0.35, 0.0), (0.55, 1.0), (0.85, 1.0), (1.1, 0.0)]);
                dress(q, w, Some(bobble(c)), move |x| {
                    let (px, y) = (127.0 + u * 4.0, 89.0 - u * 10.0);
                    x.line_by(108.0, 112.0, px - 1.0, y + 3.0, 0x8A5A2C, 3.0);
                    x.disc(px, y, 3.0, 0xFFC740);
                    x.glow(r(px), r(y), 9, 0xFF9A2E, 0.6);
                });
            }
            1 => {
                let (k, w) = Trip::new(0.4, 6.45, 2).go(q, cx, t, i, (210.0, 494.0, 0.36));
                let bang: f64 = [1.15, 1.4].into_iter().chain(BURST.iter().map(|e| e.0)).map(|a| bump(t, a - 0.05, a + 0.4)).sum();
                q.e.open *= 1.0 - 0.85 * cl(bang) * k;
                q.e.y -= 8.0 * k * (1.0 - q.e.joy);
                dress(q, w, None, move |x| ear_muffs(x, c));
            }
            2 => {
                let (k, w) = Trip::new(0.55, 6.5, 2).go(q, cx, t, i, (294.0, 490.0, 0.36));
                watch(q, k, up);
                dress(q, w, Some(bobble(c)), move |x| {
                    let (s, z) = (-PI / 2.0 + 0.7 * (now * 4.0).sin()).sin_cos();
                    let p = (108.0 + z * 30.0, 108.0 + s * 30.0);
                    x.line_by(108.0, 108.0, p.0, p.1, 0x8E93A8, 2.0);
                    sparks(x, now * 14.0, p, 16, 10.0, 2.0, [tones(c)[3], 0xFFF3D0]);
                    x.disc(p.0, p.1, 3.0, 0xFFF9E6);
                });
            }
            _ => dress(q, worn(t, 0.5, 6.15, i), Some(bobble(c)), move |x| {
                for s in [-1.0, 1.0] {
                    let p = (80.0 + s * 34.0, 88.0 + 6.0 * (now * 4.0 + n + s).sin());
                    x.line_by(80.0 + s * 30.0, 116.0, p.0, p.1, 0x8E93A8, 2.0);
                    sparks(x, now * 13.0 + s, p, 10, 8.0, 2.0, [tones(c)[3], 0xFFF3D0]);
                    x.disc(p.0, p.1, 2.4, 0xFFF9E6);
                }
            }),
        }
    }
    awake(l, t, cx, STAY.1);
}
fn ear_muffs(x: &mut Px, c: C) {
    let t = tones(c);
    for i in 0..105 {
        let (s, z) = (PI + i as f64 * 0.03).sin_cos();
        x.rect(80.0 + z * 30.0 - 1.0, 80.0 + s * 26.0 - 1.0, 3.0, 3.0, 0x3B3E49);
    }
    for q in [-1.0, 1.0] {
        x.oval(80.0 + q * 30.0, 82.0, 10.0, 12.0, t[1]);
        x.oval(79.0 + q * 30.0, 81.0, 9.0, 11.0, c);
        x.oval(77.0 + q * 30.0, 77.0, 4.0, 5.0, t[3]);
    }
}
