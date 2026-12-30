//! The Hive Ship. The Tracker: something crawls along the ceiling from window to window, and everyone just misses it till the
//! lights come on. Do Not Touch The Egg: a poke, a crack, and a new hat for everybody. Out Of The Airlock: she comes down leg by
//! leg, and the last one presses the button.

use super::super::pen::{C, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along};
use super::gear::face;
use super::kit::*;
use super::tale::{Tale, World, cells, show, spread};
use super::{EYES, Now, Pair, put, tune};
use std::rc::Rc;

const INK: C = 0x15181E;
const GLOVE: C = 0x171326;
const CREAM: C = 0xFFF6D0;
const AMBER: C = 0xFFD24A;
const MINT: C = 0x7BFFC4;
/// one for each of eight
const CREW: [C; 8] = [0x5F8A6E, 0x8A8F9E, 0xB5803A, 0x4F74A8, 0x8A6AB8, 0xB8655A, 0x3F9C9C, 0xC478A0];

// ---------------------------------------------------------------- the crew and their things ---

fn helmet(c: C) -> Rc<Pic> {
    pic(&format!("crewh{c}"), 64, 56, (32.0, 32.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-19.0, -6.0), (-19.0, -14.0), (-14.0, -21.0), (-5.0, -25.0), (5.0, -25.0), (14.0, -21.0), (19.0, -14.0), (19.0, -6.0)], &t);
        for (a, b, w, h, c) in [(-4.0, -25.0, 8.0, 16.0, t[1]), (-3.0, -25.0, 6.0, 15.0, t[3]), (-3.0, -25.0, 1.0, 15.0, t[4]), (-20.0, -9.0, 40.0, 3.0, t[1]), (-20.0, -9.0, 40.0, 1.0, t[4])] {
            x.rect(a, b, w, h, c);
        }
        for q in [-1.0, 1.0] {
            x.plate(q * 20.0, 1.0, &[(-3.0, -9.0), (3.0, -9.0), (4.0, -6.0), (4.0, 6.0), (2.0, 9.0), (-2.0, 9.0), (-4.0, 6.0), (-4.0, -6.0)], &t);
            x.rect(q * 20.0 - 1.0, -3.0, 2.0, 7.0, INK);
            x.rect(q * 10.0 - 2.0, -15.0, 4.0, 2.0, t[1]);
        }
    })
}
/// The padded one under it.
fn vest(c: C) -> Rc<Pic> {
    pic(&format!("vest{c}"), 72, 44, (36.0, 2.0), |x| {
        let t = tones(c);
        x.plate(0.0, 0.0, &[(-11.0, 0.0), (11.0, 0.0), (17.0, 4.0), (20.0, 34.0), (-20.0, 34.0), (-17.0, 4.0)], &t);
        for q in [-1.0, 1.0] {
            x.plate(q * 22.0, 3.0, &[(-7.0, 1.0), (-2.0, -2.0), (4.0, 0.0), (8.0, 6.0), (8.0, 14.0), (-7.0, 14.0)].map(|(a, b)| (a * q, b)), &tones(light(c, 0.12)));
        }
        for a in [-13.0, 4.0] {
            x.rect(a, 9.0, 9.0, 7.0, t[1]);
            x.rect(a, 9.0, 9.0, 1.0, t[4]);
        }
        x.rect(-1.0, 1.0, 2.0, 30.0, INK);
        x.rect(-17.0, 20.0, 34.0, 3.0, 0x23262C);
        x.rect(-3.0, 19.0, 6.0, 5.0, 0xC9A24A);
    })
}
fn crewman(x: &mut Px, f: &mut Px, (cx, cy): (f64, f64), hat: C, body: C) {
    f.stamp(&vest(body), cx, cy + 11.0);
    face(x, cx, cy, 32.0);
    f.stamp(&helmet(hat), cx, cy);
}
fn lamp(f: &mut Px, x: f64, y: f64, lit: bool) {
    f.rect(x - 4.0, y - 4.0, 8.0, 8.0, INK);
    f.rect(x - 3.0, y - 3.0, 6.0, 6.0, 0x5E6674);
    f.disc(x, y, 2.0, if lit { 0xFFFBE0 } else { 0x39404C });
    if lit {
        f.spark(x, y, 4.0, 0xFFF6C8);
    }
}
fn arm(f: &mut Px, ax: f64, ay: f64, x: f64, y: f64, c: C) {
    f.line_by(ax, ay, x, y, dark(c, 0.45), 6.0);
    f.line_by(ax, ay, x, y, light(c, 0.08), 4.0);
    f.disc(x, y, 3.0, GLOVE);
}
fn heart(f: &mut Px, x: f64, y: f64, c: C) {
    f.art(&[".aa.aa.", "abaaaaa", "aaaaaaa", ".aaaaa.", "..aaa..", "...a..."], &[('a', c), ('b', PURE)], r(x), r(y), false);
}
/// Three little hearts at a time, going up from round here since `a`.
fn hearts(f: &mut Px, t: f64, a: f64, (x, y): (f64, f64), w: f64, h: f64) {
    if t <= a {
        return;
    }
    for (i, side) in [-w - 3.0, w - 3.0, -w * 0.55].into_iter().enumerate() {
        let q = (t - a) * 0.5 + i as f64 * 0.33;
        let u = q % 1.0;
        if (q >= 1.0 || i == 0) && u < 0.92 {
            heart(f, x + side + 3.0 * (u * 7.0 + i as f64).sin(), y - u * h, if i % 2 == 1 { 0xFF9EB2 } else { 0xFF6B8A });
        }
    }
}

// ---------------------------------------------------------------------------- the ship ---

/// Companion `i`'s own window: nothing goes over its sides, but in the chat box there are none.
fn in_cell(x: &mut Px, f: &mut Px, w: &World, i: usize, paint: impl FnOnce(&mut Px, &mut Px)) {
    let (a, b) = w.cells[i];
    x.with(|x| {
        f.with(|f| {
            if !w.chat {
                x.only(a, b, 80.0, 80.0);
                f.only(a, b, 80.0, 80.0);
            }
            paint(x, f);
        })
    });
}
/// A chat box that's only as wide as for one or two.
fn slim(w: &World) -> bool {
    w.w < 200.0
}
/// How much bigger what fills the chat box is than for three.
fn wider(w: &World) -> f64 {
    (w.w / 240.0).max(1.0)
}
fn levels(w: &World) -> usize {
    if w.two { 2 } else { 1 }
}
/// How wide the upper row is.
fn top_wide(w: &World) -> f64 {
    if w.two { (w.n / 2) as f64 * 80.0 } else { w.w }
}
/// Whoever is in the middle of the lowest row.
fn middle(n: usize) -> usize {
    if n < 5 { n / 2 } else { n / 2 + n.div_ceil(2) / 2 }
}
/// The wall behind them: its colours from the top, then its posts in shade and in light.
fn ship_wall(x: &mut Px, w: &World, bars: [C; 5], post: C, lit: C) {
    let high = w.h / levels(w) as f64;
    for level in 0..levels(w) {
        let y0 = level as f64 * high;
        x.with(|x| {
            x.only(0.0, y0, w.w, high);
            for (j, c) in bars.iter().enumerate() {
                x.rect(0.0, y0 + j as f64 * high / 5.0, w.w, high / 5.0 + 1.0, *c);
            }
            for i in 0..(w.w / 20.0) as i32 + 2 {
                let a = i as f64 * 20.0 - 1.0;
                x.rect(a, y0, 3.0, high - 8.0, post);
                x.rect(a, y0, 1.0, high - 8.0, lit);
            }
            x.rect(0.0, y0 + 4.0, w.w, 3.0, lit);
            x.rect(0.0, y0 + 7.0, w.w, 1.0, post);
        });
    }
}
/// What the upper row stands on.
fn deck(f: &mut Px, w: &World, i: usize, c: C) {
    if !w.two || w.low(i) {
        return;
    }
    let (a, b) = w.cells[i];
    f.rect(a, b + 74.0, 80.0, 6.0, c);
    f.rect(a, b + 74.0, 80.0, 1.0, light(c, 0.45));
    for k in 0..10 {
        f.rect(a + k as f64 * 8.0, b + 77.0, 5.0, 1.0, dark(c, 0.5));
    }
}
fn motes(x: &mut Px, w: &World, c: f64, col: C, many: f64) {
    for i in 0..many.ceil() as i32 {
        let i = i as f64;
        x.dot((rnd(i) * w.w + c * (3.0 + 5.0 * rnd(i + 9.0))) % w.w, (rnd(i + 30.0) * w.h + 4.0 * (c + i).sin() + w.h) % w.h, col);
    }
}
/// A word that drops in letter by letter at `a`, and leaves upwards at `b`.
fn say(f: &mut Px, s: &str, (x, y): (f64, f64), p: f64, (c, edge): (C, C), t: f64, (a, b): (f64, f64)) {
    if t > a && t < b + 0.35 {
        let come = drop_in(t, a, 3.0);
        f.words(s, x, y, p, c, Some(edge), |i| if t < b { come(i) } else { -(y + 30.0) * ease((t - b) / 0.35) });
    }
}
const STAYS: f64 = 99.0;
/// How big the last word is; and under it, if there is one, the new version's number.
fn last_word(f: &mut Px, n: &Now, w: &World, s: &str, (x, y): (f64, f64), p: f64, edge: C, a: f64) {
    say(f, s, (x, y), p, (CREAM, edge), n.t, (a, STAYS));
    if !n.new().is_empty() {
        let small = if w.chat { (p * 0.67).round() } else { 1.0 };
        say(f, n.new(), (x, y + 5.0 * p + p.max(3.0)), small, (PURE, edge), n.t, (a + 0.35, STAYS));
    }
}
/// When something flew up at `a`, the time to draw it by: puffs and crumbs settle while the story waits, and are gone when it
/// goes on. (When it's only being shown, it's the story's own.)
fn settling(n: &Now, waits: &[f64], a: f64) -> f64 {
    if n.at.real && waits.iter().any(|g| *g > a && *g < a + 1.3 && n.t > *g) { a + STAYS } else { n.t + if n.t > a { n.at.held as f64 } else { 0.0 } }
}
/// A plate `s` times as big. A big one is kept, as it takes a while to shade: then it grows by tenths.
fn scaled_plate(x: &mut Px, px: f64, y: f64, l: &[(f64, f64)], s: f64, c: C) {
    let by = |s: f64| l.iter().map(|(a, b)| (a * s, b * s)).collect::<Vec<_>>();
    if s < 5.0 {
        return x.plate(r(px), r(y), &by(s), &tones(c));
    }
    let l = by((s * 10.0).round() / 10.0);
    let far = |k: fn(&(f64, f64)) -> f64| l.iter().map(|p| k(p).abs().ceil()).fold(1.0, f64::max);
    let (wide, high) = (far(|p| p.0), far(|p| p.1));
    x.stamp(&pic(&format!("hive plate {c} {wide} {:?}", l[0]), 2 * wide as i32, 2 * high as i32, (wide, high), |x| x.plate(0.0, 0.0, &l, &tones(c))), px, y);
}
fn waits(gates: Vec<(u8, f32)>, rest: f32) -> Vec<f64> {
    gates.iter().map(|g| g.1 as f64).chain([rest as f64]).collect()
}
/// So much of the update in at each of these times, the same more at each, and all of it at the rest.
fn shared(l: &[f64]) -> Vec<(u8, f32)> {
    l.iter().enumerate().map(|(i, t)| (((i + 1) * 100 / (l.len() + 1)) as u8, *t as f32)).collect()
}
/// How full the bar is when it's only shown: a step after each of those, the last one full at `full`.
fn filling(t: f32, gates: Vec<(u8, f32)>, full: f64) -> f32 {
    let l: Vec<f64> = gates.iter().map(|g| (g.1 as f64 + 0.7).min(full)).chain([full]).collect();
    quarters(t as f64, &l) as f32
}
/// Two or three dark eyes that look out of somewhere.
fn dark_eyes(x: &mut Px, px: f64, y: f64, s: f64, c: C) {
    x.disc(px - 2.0 * s, y, s, c);
    x.disc(px + 2.0 * s, y, s, c);
    x.disc(px, y - 1.6 * s, s * 0.55, c);
}

// ------------------------------------------------- A1: it crawls from window to window ---
mod tracker {
    use super::*;
    const LITE: f64 = 7.3;
    const END: f64 = 10.8;
    const REST: f32 = 7.1;
    const NIGHT: C = 0x03050A;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits with the thing between two of them, and at last in the dark, before the lights come on)
    pub const SCENE: Scene = Scene {
        name: "The Tracker", cells, few: 1, many: 8, best: 4, len: 11.6, win: 9.6,
        gates, rest: REST, bar: (0.2, 7.6),
        label: "TRACKING", lab: 0x6BFF9A, col: |_, _| 0x2FA868, num: WHITE,
        script: |t, n| filling(t, gates(n), REST as f64), view, draw: |p, a| show(p, a, &TALE), sound,
    };
    /// When it passes Companion `i`.
    fn turn(i: usize, n: usize) -> f64 {
        spread(i, n, 2.3, 5.7, 0.4)
    }
    fn gates(n: usize) -> Vec<(u8, f32)> {
        if n == 1 {
            return shared(&[2.6, 4.2, 5.9]);
        }
        let m = n.clamp(3, 6);
        shared(&(0..m).map(|k| if k == 0 { 1.93 } else { turn(k, m) - 0.65 }).collect::<Vec<_>>())
    }
    fn view(t: f32, n: usize) -> f32 {
        let k = along(t, n, 2.3, 5.7);
        let top = (n / 2) as f32;
        if n < 5 || k <= top - 1.0 { k } else if k < top { (top - 1.0) * (top - k) } else { k - top }
    }
    /// When the tracker beeps: closer together as it comes nearer.
    fn beeps() -> impl Iterator<Item = f64> {
        std::iter::successors(Some(1.45), |a| Some(a + if *a < 2.5 { 0.56 } else if *a < 4.0 { 0.42 } else if *a < 5.6 { 0.29 } else if *a < 6.8 { 0.18 } else { 0.1 })).take_while(|a| *a < 7.25)
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: super::super::Notes = (0..7).map(|i| (400.0 + i as f64 * 1100.0, 58.0, 52.0, 1000.0, 0.1, Sine)).collect();
        s.extend(beeps().enumerate().map(|(i, a)| (a * 1000.0, 1250.0 + i as f64 * 14.0, 1250.0 + i as f64 * 14.0, 55.0, 0.09, Square)));
        s.push((950.0, 500.0, 900.0, 80.0, 0.1, Hiss));
        let turns: Vec<f64> = if many == 1 { vec![2.4, 3.9, 5.5] } else { (0..many).map(|i| turn(i, many)).collect() };
        for (i, a) in turns.iter().map(|a| a * 1000.0).enumerate() {
            s.extend([(a - 250.0, 900.0, 500.0, 45.0, 0.07, Square), (a - 160.0, 1100.0, 600.0, 45.0, 0.07, Square)]);
            if many > 1 && i + 1 < many {
                s.push((a + 60.0, 500.0, 1500.0, 130.0, 0.12, Hiss));
            }
        }
        s.extend([(6350.0, 400.0, 120.0, 300.0, 0.14, Hiss), (6480.0, 1900.0, 1900.0, 50.0, 0.1, Square), (6800.0, 1900.0, 1900.0, 50.0, 0.1, Square), (7300.0, 2100.0, 2100.0, 60.0, 0.16, Square), (7320.0, 500.0, 1500.0, 170.0, 0.16, Square)]);
        s.extend([(7950.0, 1500.0, 2100.0, 70.0, 0.12, Sine), (8050.0, 1700.0, 2500.0, 90.0, 0.12, Sine), (8300.0, 1500.0, 2300.0, 80.0, 0.12, Sine), (8650.0, 300.0, 600.0, 90.0, 0.12, Sine)]);
        s.extend(tune(8.8, &[523.0, 659.0, 784.0, 0.0, 659.0, 880.0], 0.11, 110.0, Sine));
        put(b, s);
    }
    /// It isn't in a row of windows, but comes nearer at every turn.
    fn free(w: &World) -> bool {
        w.chat || w.n == 1
    }
    /// Where they find it at last, and how big.
    fn found(w: &World) -> (f64, f64, f64) {
        if w.chat {
            return (w.w / 2.0, w.h * 0.36, if slim(w) { 3.4 } else { 4.6 * wider(w) });
        }
        if w.n == 1 {
            return (17.0, 21.0, 1.55);
        }
        let (a, b) = w.cells[w.n - 1];
        (a + 18.0, b + 27.0, 1.9)
    }
    /// Where it is and how big. In a row of windows there's one to each level.
    fn crawl(t: f64, w: &World, level: usize) -> (f64, f64, f64) {
        let (bx, by, big) = found(w);
        if free(w) {
            let (x, y, s) = if w.chat {
                ([w.w + 30.0, w.w * 0.72, w.w * 0.28, w.w * 0.62], [0.24, 0.27, 0.25, 0.33].map(|k| w.h * k), [0.8, 1.1, big * 0.42, big * 0.62])
            } else {
                ([95.0, 64.0, 20.0, 17.0], [8.0, 11.0, 15.0, 16.0], [0.55, 0.75, 1.0, 1.2])
            };
            let go = |a: [f64; 4], to: f64| keys(t, &[(1.1, a[0]), (2.4, a[1]), (2.9, a[1]), (3.9, a[2]), (4.5, a[2]), (5.5, a[3]), (6.4, a[3]), (7.1, to)]);
            return (go(x, bx), go(y, by), go(s, big));
        }
        let mine: Vec<usize> = (0..w.n).filter(|i| w.low(*i) == (level > 0)).collect();
        let (first, last) = (mine[0], mine[mine.len() - 1]);
        let mut path = vec![(turn(first, w.n) - 1.1, -24.0)];
        for i in mine {
            let (u, a) = (turn(i, w.n), w.cells[i].0);
            path.extend([(u, a + 44.0), (u + 0.22, a + 46.0)]);
        }
        let b = w.cells[last].1 + 13.0;
        if last + 1 < w.n {
            path.push((turn(last, w.n) + 0.85, top_wide(w) + 30.0));
            return (keys(t, &path), b, 1.15);
        }
        path.extend([(6.4, bx + 22.0), (7.1, bx)]);
        (keys(t, &path), keys(t, &[(6.4, b), (7.1, by)]), keys(t, &[(6.4, 1.15), (7.1, big)]))
    }
    /// What everyone looks and points at.
    fn look(t: f64, w: &World) -> (f64, f64) {
        if free(w) {
            let p = crawl(t, w, 0);
            return (p.0, p.1);
        }
        let (bx, by, _) = found(w);
        let (mut across, mut down): (Vec<_>, Vec<_>) = w.cells.iter().enumerate().map(|(i, c)| ((turn(i, w.n), c.0 + 44.0), (turn(i, w.n), c.1 + 13.0))).unzip();
        across.extend([(6.4, bx + 22.0), (7.1, bx)]);
        down.extend([(6.4, w.cells[w.n - 1].1 + 13.0), (7.1, by)]);
        (keys(t, &across), keys(t, &down))
    }
    fn eyes(n: &Now, w: &World, i: usize) -> Pair {
        let (t, mut e, on) = (n.t, EYES, on(n.t, END));
        let (last, u, at) = (w.n > 1 && i + 1 == w.n, turn(i, w.n), look(n.t, w));
        let gx = w.cells[i].0 + 40.0;
        e.size = mix(1.0, 0.5, on);
        // (to one side, for the tracker or for the thing itself)
        let side = if i == 0 && (w.n == 1 || !w.chat) { 35.0 } else if last && !w.chat { 34.0 * keys(t, &[(6.0, 0.25), (6.9, 1.0)]) } else { 0.0 };
        let far = if free(w) && t < 7.0 { 8.0 } else if i > 0 && !last { 5.0 } else { 3.0 };
        let near = if w.n > 1 { hill(t, u - 0.75, u + 0.95) } else { 0.0 };
        e.x = on * (side + ease((t - 1.0) / 0.8) * (far + 8.0 * near) * ((at.0 - gx - side / SQ) / 45.0).clamp(-1.0, 1.0));
        e.y = on * (if w.chat { 46.0 } else { 42.0 } + 1.3 * (t * 2.6 + i as f64 * 1.3).sin() + 6.0 * keys(t, &[(6.35, 0.0), (6.7, 1.0), (7.25, 1.0), (7.4, 0.0)]) - 4.0 * near);
        if w.n > 1 {
            e.y += on * 11.0 * hill(t, u + 0.05, u + 0.6);
        }
        let i = i as f64;
        e.y -= on * 15.0 * hill(t, LITE + 0.03 * i, LITE + 0.45 + 0.03 * i);
        let wide = keys(t, &[(6.35, 0.0), (6.5, 1.0), (7.2, 1.0), (7.45, 1.5), (8.2, 0.5), (8.8, 0.0)]);
        e.h = mix(1.0, 1.1, on) * (1.0 + 0.1 * wide);
        e.w = 1.0 + on * 0.09 * wide;
        e.roll = on * (0.03 * (t * 1.7 + i).sin() + 0.05 * near);
        for a in [1.3 + 0.21 * i, u + 1.1, 7.95 + 0.07 * i] {
            e.blink(t, a);
        }
        e.joyful(t, 8.7 + 0.09 * i, END - 0.45, 8.0);
        e.y -= on * 5.0 * hill(t, 9.65 + 0.1 * i, 10.05 + 0.1 * i);
        e
    }
    /// A round shell with ribs and glowing spots, three eyes, feelers and eight jointed legs.
    struct Bug {
        shell: C,
        spot: C,
        shut: bool,
        /// where it looks, in squares
        way: (f64, f64),
    }
    fn bug(x: &mut Px, px: f64, y: f64, s: f64, c: f64, b: &Bug) {
        let (t, leg) = (tones(b.shell), dark(b.shell, 0.45));
        for q in [-1.0, 1.0] {
            for i in 0..4 {
                let i = i as f64;
                let a = (i - 1.5) * 0.5;
                let step = (c * 9.0 + i * 1.7 + q).sin() * s * 0.7;
                let (kx, ky) = (px + q * s * (8.6 + 1.3 * a.cos()), y - s * 2.0 + a * s * 5.0);
                x.line_by(px + q * s * 5.0, y + a * s * 2.0, kx, ky, leg, r(s * 1.3).max(1.0));
                x.line_by(kx, ky, px + q * s * (12.5 - a.abs() * 2.0), y + s * 7.0 + a * s * 3.0 + step * 0.5, leg, r(s).max(1.0));
                x.rect(kx - 0.5 * s, ky - 0.5 * s, (s * 1.2).max(1.0), (s * 1.2).max(1.0), t[3]);
            }
        }
        scaled_plate(x, px, y, &[(-8.0, 1.0), (-7.0, -4.0), (-4.0, -7.0), (0.0, -8.0), (4.0, -7.0), (7.0, -4.0), (8.0, 1.0), (6.0, 5.0), (0.0, 7.0), (-6.0, 5.0)], s, b.shell);
        let dots = (60.0 * (s / 4.6).max(1.0)) as i32;
        for i in 0..3 {
            let (wide, high) = (s * (6.4 - i as f64 * 1.9), s * (8.6 - i as f64 * 2.3));
            for k in 0..=dots {
                let q = PI * (1.0 + k as f64 / dots as f64);
                x.dot(px + q.cos() * wide, y + s * 3.0 + q.sin() * high, t[1]);
            }
        }
        for q in [-1.0, 1.0] {
            x.disc(px + q * s * 4.6, y - s * 2.6, s * 0.95, b.spot);
            if s > 1.0 {
                x.disc(px + q * s * 2.2, y - s * 5.6, s * 0.6, b.spot);
            }
        }
        // the face, at the foot of the shell
        x.oval(px, y + s * 2.6, s * 5.0, s * 3.2, dark(b.shell, 0.62));
        for (a, d, big) in [(-2.4, 1.8, 2.0), (2.4, 1.8, 2.0), (0.0, -0.9, 0.8)] {
            let (ex, ey, big) = (px + a * s, y + d * s, big * s);
            if b.shut {
                x.rect(ex - big, ey, 2.0 * big, 1.0, AMBER);
                continue;
            }
            x.disc(ex, ey, big.max(0.6), AMBER);
            if big > 1.2 {
                x.disc(ex + b.way.0, ey + b.way.1, big * 0.5, 0x1A0E12);
                x.dot(ex - big * 0.5, ey - big * 0.6, PURE);
            }
        }
        for q in [-1.0, 1.0] {
            let tip = y - s * 10.5 + (c * 5.0 + q).sin() * s * 0.5;
            x.line(px + q * s * 2.0, y - s * 6.5, px + q * s * 4.4, tip, leg);
            x.disc(px + q * s * 4.4, tip, (s * 0.8).max(0.8), b.spot);
        }
    }
    /// A ship's passage seen down its length: one frame inside another, pipes along the roof, a grating on the floor.
    fn passage(x: &mut Px, w: f64, cx: f64, cy: f64) {
        for i in 0..6 {
            let n = i as f64;
            let k = 0.66f64.powi(i);
            let q = blend(0x33415C, 0x05070D, n / 5.0 * 0.95);
            let d = dark(q, 0.42);
            let (sw, su, sd) = (w / 2.0 * 1.12 * k, 52.0 * k, 44.0 * k);
            for (m, c) in [(1.0, light(q, 0.2)), (0.97, q), (0.9, d), (0.86, dark(d, 0.3))] {
                frame(x, (cx, cy), (sw * m, su * m, sd * m), c);
            }
            let thick = if i < 2 { 2.0 } else { 1.0 };
            for s in [-1.0, 1.0] {
                for h in [-0.32, 0.1] {
                    x.line_by(cx + s * sw * 0.86, cy + su * h, cx + s * sw * 0.58, cy + su * h * 0.7, blend(q, 0xB5762A, 0.35 * (1.0 - n / 6.0)), thick);
                }
                if i < 4 {
                    x.rect(cx + s * sw * 0.92 - 1.0, cy - su * 0.2, (3.0 * k).max(1.0), (7.0 * k).max(1.0), 0x6E2A2A);
                }
            }
            for g in -5..=5 {
                let g = g as f64;
                x.line(cx + g * sw * 0.13, cy + sd * 0.86, cx + g * sw * 0.085, cy + sd * 0.58, q);
            }
            for p in [-0.25, 0.05, 0.3] {
                x.line_by(cx + p * sw, cy - su * 0.86, cx + p * sw * 0.66, cy - su * 0.57, light(q, 0.08), thick);
            }
        }
    }
    /// Eight-sided: this far to the sides, up and down.
    fn frame(x: &mut Px, (cx, cy): (f64, f64), (side, up, down): (f64, f64, f64), c: C) {
        let mut y = (-up).floor();
        while y < down {
            let mid = y + 0.5;
            let half = if mid < -up * 0.55 { mix(0.72, 1.0, (mid + up) / (up * 0.45)) } else if mid < down * 0.6 { 1.0 } else { mix(1.0, 0.75, (mid - down * 0.6) / (down * 0.4)) } * side;
            if mid > -up && mid < down {
                x.rect(cx - half, cy + y, 2.0 * half, 1.0, c);
            }
            y += 1.0;
        }
    }
    fn vent(x: &mut Px, a: f64, b: f64) {
        x.rect(a, b, 14.0, 9.0, 0x0A0D14);
        for j in 0..4 {
            x.rect(a + 1.0, b + 1.0 + j as f64 * 2.0, 12.0, 1.0, 0x4A5A78);
        }
    }
    /// A cone of light from here, in the pattern: `w` wider to each side for every square along.
    fn beam(x: &mut Px, (px, py): (f64, f64), way: f64, long: f64, w: f64, k: f64) {
        let (sa, ca) = way.sin_cos();
        let m = long * (1.0 + w);
        let first = (r(px - m), r(py - m));
        for l in 0..=(2.0 * m) as i32 {
            let j = -m + l as f64;
            let row = first.1 + l as f64;
            if row < 0.0 || row >= x.h as f64 {
                continue;
            }
            // (which squares of this row are in it: it's as long as four sums, a + b i, are more than nought)
            let (mut lo, mut hi) = ((-m).max(-px - 1.0), m.min(x.w as f64 - px + 1.0));
            let wide = 1.5 + j * sa * w;
            for (a, b) in [(j * sa, ca), (long - j * sa, -ca), (wide - j * ca, ca * w + sa), (wide + j * ca, ca * w - sa)] {
                if b > 0.0 { lo = lo.max(-a / b) } else if b < 0.0 { hi = hi.min(-a / b) } else if a <= 0.0 { hi = f64::MIN }
            }
            for n in (lo + m).ceil() as i32..=(hi + m).floor() as i32 {
                let i = -m + n as f64;
                let (u, v) = (i * ca + j * sa, j * ca - i * sa);
                let at = first.0 + n as f64;
                if (bay(at as i32, row as i32) + 0.5) / 16.0 < (1.0 - u / long * 0.75) * (1.0 - 0.5 * v.abs() / (1.5 + u * w)) * k {
                    x.dot(at, row, 0xC8D8F0);
                }
            }
        }
    }
    fn net(f: &mut Px, x: f64, y: f64, way: f64) {
        let (s, z) = way.sin_cos();
        f.line_by(x, y, x + z * 30.0, y + s * 30.0, 0x9A7040, 2.0);
        let (nx, ny) = (x + z * 37.0, y + s * 37.0);
        for j in -6..=6 {
            for i in -6..=6 {
                if (i % 3 == 0 || j % 3 == 0) && (i as f64).hypot(j as f64) < 7.0 {
                    f.dot(nx + i as f64, ny + j as f64, 0xB8D8E8);
                }
            }
        }
        f.ring_by(nx, ny, (7.0, 7.0), 0xE8EEF6, 2.0);
    }
    /// The tracker, in the first one's hands. The dot comes nearer with the story; its hand goes round all the time.
    fn screen(f: &mut Px, x: f64, y: f64, (cx, cy): (f64, f64), col: C, t: f64, c: f64) {
        const GREEN: C = 0x1E7A50;
        let w = 34.0;
        f.plate(x, y, &[(2.0, 0.0), (w - 2.0, 0.0), (w, 3.0), (w, 38.0), (0.0, 38.0), (0.0, 3.0)], &tones(0x6E7686));
        f.rect(x + 3.0, y + 3.0, w - 6.0, 22.0, 0x06140E);
        let (ox, oy) = (x + w / 2.0, y + 24.0);
        let step = [2.4, 3.6, 4.8, 6.0, 6.8].iter().filter(|a| t > **a).count();
        let u = cl((t - beeps().take_while(|b| *b <= t).last().unwrap_or(0.0)) / 0.5);
        f.with(|f| {
            f.only(x + 3.0, y + 3.0, w - 6.0, 22.0);
            for rad in [6.0, 12.0, 18.0] {
                for i in 0..=40 {
                    let (s, z) = (PI * (1.0 + i as f64 / 40.0)).sin_cos();
                    f.dot(ox + z * rad, oy + s * rad, GREEN);
                }
            }
            f.line(ox, oy, x + 7.0, y + 8.0, GREEN);
            f.line(ox, oy, x + w - 8.0, y + 8.0, GREEN);
            let (s, z) = (-PI / 2.0 + 0.9 * (c * 2.6).sin()).sin_cos();
            f.line(ox, oy, ox + z * 21.0, oy + s * 21.0, 0x5BE39A);
            let d = keys(t, &[(1.3, 19.0), (2.3, 18.0), (2.5, 14.0), (3.5, 13.0), (3.7, 9.0), (4.7, 8.5), (4.9, 5.0), (6.6, 4.5), (6.9, 2.0)]);
            let (dx, dy) = (ox - d * 0.45 * (t * 0.9 + 1.0).sin(), oy - 2.0 - d);
            if t > 1.3 {
                f.disc(dx, dy, 2.8 * (1.0 - 0.35 * u), blend(0xE8FFF0, 0x2FA868, u * 0.7));
                if u < 0.85 {
                    f.ring(dx, dy, 2.0 + u * 7.0, blend(0x6BFF9A, 0x06140E, u));
                }
            }
        });
        for i in 0..4 {
            f.rect(x + 3.0 + i as f64 * 3.0, y + 28.0, 2.0, 3.0, if i < step { 0xFF6B5E } else { 0x3A2226 });
        }
        f.words(["40M", "20M", "8M", "3M", "1M", "HERE"][step], x + 24.0, y + 27.0, 1.0, 0x6BFF9A, None, flat);
        f.rect(x + w - 1.0, y + 13.0, 5.0, 4.0, GLOVE);
        f.rect(x + w - 1.0, y + 19.0, 5.0, 4.0, GLOVE);
        f.line_by(x + w + 4.0, y + 17.0, cx - 14.0, (y + 20.0).max(cy + 22.0), dark(col, 0.4), 4.0);
    }
    fn wall(w: &World) -> Rc<Pic> {
        pic(&format!("tracker {} {} {}", w.n, w.w, w.h), w.w as i32, w.h as i32, (0.0, 0.0), |q| {
            if w.n == 1 && !w.chat {
                return passage(q, 80.0, 38.0, 30.0);
            }
            ship_wall(q, w, [0x0E1420, 0x141B2A, 0x1A2234, 0x1F293D, 0x253047], 0x0A0F19, 0x3A4A66);
            // where they find it, the way goes on
            let (last, (bx, _, _)) = (w.cells[w.n - 1], found(w));
            let (px, py, wide, high) = if w.chat { (w.w / 2.0, w.h * 0.4, w.w * 0.92, 1.5 * w.h / 136.0) } else { (bx + 4.0, last.1 + 30.0, 76.0, 1.0) };
            let mut far = Px::new(r(wide) as i32, 96);
            passage(&mut far, wide, wide / 2.0, 52.0);
            q.with(|q| {
                if !w.chat {
                    q.only(last.0, last.1, 80.0, 80.0);
                }
                // (a hair lower, so that a square half way between two of them is the upper one)
                q.shift(r(px - wide / 2.0), r(py - 52.0 * high) + 1e-6);
                q.scale(1.0, r(96.0 * high) / 96.0);
                q.show(&far, 0.0, 0.0);
            });
            if !w.chat {
                for (i, (a, b)) in w.cells[..w.n - 1].iter().enumerate() {
                    vent(q, a + if i > 0 { 57.0 } else { 46.0 }, b + 12.0);
                }
            }
            for level in 1..=levels(w) {
                q.rect(0.0, level as f64 * (w.h / levels(w) as f64) - 8.0, w.w, 8.0, 0x1A2132);
            }
        })
    }
    /// The lights go out for the last stretch, but for two flickers.
    fn lit_at(t: f64) -> bool {
        !(6.35..=LITE).contains(&t) || (t > 6.48 && t < 6.56) || (t > 6.8 && t < 6.86) || t > 7.22
    }
    fn paint(now: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, n) = (now.t, now.c, w.n);
        let ((bx, by, big), lamps, lit) = (found(w), lit_at(t), t >= LITE);
        let waits = waits(gates(n), REST);
        // (the dark is kept in the wall's picture once it's steady; only while it comes does it go over all of it)
        let shade = if lit { 0.0 } else { (0.3 * ease(t - 0.3)).max(if lamps { 0.0 } else { 0.72 }) };
        let steady = [0.0, 0.3, 0.72].contains(&shade);
        let dim = |c: C| if steady { blend(c, NIGHT, shade) } else { c };
        if steady && shade > 0.0 {
            x.stamp(&pic(&format!("tracker {} {} {} {shade}", n, w.w, w.h), w.w as i32, w.h as i32, (0.0, 0.0), |x| {
                x.stamp(&wall(w), 0.0, 0.0);
                x.rect_a(0.0, 0.0, w.w, w.h, NIGHT, shade);
            }), 0.0, 0.0);
        } else {
            x.stamp(&wall(w), 0.0, 0.0);
        }
        // little lights on the wall, one after another, and somebody in the vents
        if !w.chat {
            for (a, b) in &w.cells {
                for k in (0..3).filter(|k| lamps && ((c * 4.0).floor() as i32 + k + (a / 80.0) as i32) % 5 == 0) {
                    x.rect(a + 12.0 + k as f64 * 5.0, b + 9.0, 2.0, 1.0, dim(0x6BFF9A));
                }
            }
            for (i, (a, b)) in w.cells.iter().enumerate().take(n - 1).skip(1).step_by(2) {
                if t > 1.0 && (c + i as f64 * 0.7) % 2.3 > 0.16 {
                    dark_eyes(x, a + 64.0 + r(1.6 * (c * 1.3 + i as f64).sin()), b + 16.0, 0.8, dim(AMBER));
                }
            }
        }
        motes(x, w, c, dim(0x3A4A66), w.w / 8.0);
        if !steady {
            x.rect_a(0.0, 0.0, w.w, w.h, NIGHT, shade);
        }
        for (i, (a, b)) in w.cells.iter().enumerate() {
            let (u, puff) = (turn(i, n), [0x5A6C8C, 0x3A4862]);
            if w.chat {
                let (at, way) = if i % 2 == 1 { (w.w - 14.0, -18.0) } else { (14.0, 18.0) };
                x.steam(settling(now, &waits, u), u, (at, w.h * 0.5), (way, -14.0), 1.0, 14, puff, i as f64);
            } else if i + 1 < n {
                x.steam(settling(now, &waits, u + 0.1), u + 0.1, (a + if i > 0 { 64.0 } else { 53.0 }, b + 17.0), (8.0, -12.0), 0.9, 12, puff, i as f64);
            }
        }
        let glow = keys(t, &[(LITE, 0.0), (LITE + 0.15, 1.0)]);
        if glow > 0.0 {
            x.glow(bx, by, r(big * 15.0) as i32, 0x8FB0D8, 0.5 * glow);
        }
        let at = look(t, w);
        for (i, &(cx, cy)) in mid.iter().enumerate().filter(|_| lamps) {
            let k = if n == 1 { ease((t - 1.2) / 0.5) } else { ease((t - turn(i, n) + 0.9) / 0.4) * if lit { glow } else { 1.0 } };
            if k <= 0.02 {
                continue;
            }
            let (tx, ty) = (at.0 + if lit { 0.0 } else { 5.0 * (c * 4.0 + i as f64).sin() }, at.1);
            let (way, far) = ((ty - cy + 12.0).atan2(tx - cx), (ty - cy).hypot(tx - cx));
            if w.chat {
                beam(x, (cx, cy - 20.0), way, far * 0.8, 0.16, 0.5 * k);
            } else if n == 1 || i > 0 && i + 1 < n {
                in_cell(x, f, w, i, |x, _| beam(x, (cx + 14.0 * ((tx - cx) / 20.0).clamp(-1.0, 1.0), cy - 14.0), way, far.min(70.0), 0.2, 0.55 * k));
            }
        }
        for level in 0..levels(w) {
            if w.two && level == 0 && t > turn(n / 2 - 1, n) + 0.9 {
                continue;
            }
            let (px, y, s) = crawl(t, w, level);
            let quick = cl((crawl(t + 0.05, w, level).0 - px).abs() / 2.0);
            let hops = |a: f64, l: &[f64]| l.iter().map(|b| hill(t, *b, b + a)).sum::<f64>();
            let hop = if lit { s * (2.2 * hops(0.38, &[LITE + 0.02]) + 3.2 * hops(0.3, &[8.0, 8.36]) + 2.6 * hops(0.3, &[9.6, 9.96, 10.3])) } else { 0.0 };
            let near = if lit { 1.0 } else if !lamps { 0.06 } else if free(w) { 0.25 } else { 0.45 };
            let look = Bug {
                shell: blend(0x1E172C, 0x7A5AC0, near),
                spot: blend(0x1E3A38, MINT, if lit { 1.0 } else { 0.35 }),
                shut: if lit { t > 7.4 && (c + 0.2) % 1.9 < 0.12 } else { (c + 0.3) % 1.7 < 0.1 },
                way: (if lit && !w.chat && n > 1 { 2.0 } else { 0.0 }, if w.chat { 2.0 * wider(w) } else { 0.0 }),
            };
            x.with(|x| {
                if w.two {
                    x.only(0.0, level as f64 * 80.0, if level > 0 { w.w } else { top_wide(w) }, 80.0);
                }
                bug(x, px, y - hop + if lit { 0.0 } else { 1.2 * (c * 13.0).sin() * quick }, s, c, &look);
            });
            if lit {
                hearts(f, t, 8.3, (px, y - s * 4.0), s * 11.0, s * 9.0);
            }
        }
        for (i, &(cx, cy)) in mid.iter().enumerate() {
            let (q, (a, b), u, fi) = (if n == 1 { 0x5F7A5A } else { CREW[i % 8] }, w.cells[i], turn(i, n), i as f64);
            in_cell(x, f, w, i, |x, f| {
                crewman(x, f, (cx, cy), q, dark(q, 0.2));
                lamp(f, cx + 22.0, cy + 12.0, lamps);
                deck(f, w, i, 0x2B3446);
                let up = 1.0 - ease((t - u + 1.1) / 0.45);
                if i == 0 {
                    let k = keys(t, &[(0.85, 0.0), (1.35, 1.0), (8.9, 1.0), (9.35, 0.0)]);
                    if k > 0.0 {
                        screen(f, a + 1.0, r(b + 42.0 + 42.0 * (1.0 - k) - if lit && t < 7.5 { 1.0 } else { 0.0 }), (cx, cy), q, t, c);
                    }
                } else if i + 1 == n && !w.chat {
                    // it strokes its new friend
                    let k = keys(t, &[(7.5, 0.0), (7.85, 1.0)]);
                    let pat = if t > 8.0 { ((t - 8.0) * 9.0).sin() } else { 0.0 };
                    if k > 0.0 {
                        arm(f, cx - 19.0, cy + 19.0, a + 24.0 + 3.0 * pat, b + 57.0 + 30.0 * (1.0 - k) - 2.0 * pat.abs(), q);
                    }
                    say(f, "!", (cx + 22.0, b + 4.0), 2.0, (CREAM, 0x0E1420), t, (LITE + 0.05, 9.3));
                } else if i % 2 == 1 {
                    let swing = keys(t, &[(u - 0.5, 0.0), (u - 0.12, 0.45), (u + 0.12, -1.15), (u + 0.35, -1.0), (u + 0.9, 0.0)]);
                    let idle = if t > 8.7 { 0.16 * ((t - 8.7) * 8.0).sin() * ease(t - 8.7) } else { 0.05 * (c * 3.0).sin() };
                    if up < 1.0 {
                        net(f, cx + 24.0, cy + 22.0 + 44.0 * up, -PI / 2.0 + if w.chat { 0.05 } else { 0.12 } + swing + idle);
                    }
                } else if up < 1.0 {
                    let wave = 2.5 * if t > 8.7 { (t * 9.0 + fi).sin() } else { (c * 3.0 + fi).sin() };
                    arm(f, cx - 20.0, cy + 18.0, cx - 27.0 + wave, cy + 4.0 + 34.0 * up, q);
                    lamp(f, cx - 28.0 + wave, cy - 1.0 + 34.0 * up, lamps);
                }
            });
        }
        let p = if w.chat { if slim(w) { 2.0 } else { r(3.0 * wider(w)) } } else if n < 3 { 1.0 } else { 2.0 };
        if w.chat {
            say(f, "IT IS UP THERE", (w.w / 2.0, 5.0), p, (0x6BFF9A, 0x0E1420), t, (LITE + 0.08, 9.0));
        }
        let at = if w.chat { w.w / 2.0 } else { [44.0, 80.0, 112.0].get(n - 1).copied().unwrap_or(top_wide(w) / 2.0) };
        last_word(f, now, w, "NEW FRIEND", (at, if w.chat { 6.0 } else { 4.0 }), p, 0x141C2E, if w.chat { 9.4 } else { 9.6 });
    }
}
pub use tracker::{SCENE as TRACKER, TALE as TRACKER_TALE};

// ------------------------------------------------------------- A3: everybody pokes an egg ---
mod egg {
    use super::*;
    const END: f64 = 11.4;
    const REST: f32 = 6.08;
    const CRUMBS: [C; 3] = [0xE6FFB0, 0x4C8C52, 0x86C46A];
    const PALE: C = 0xF4FFC8;
    const DEEP: C = 0x0F1E22;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits before a poke or a crack, and at last while the first egg rattles, about to open)
    pub const SCENE: Scene = Scene {
        name: "Do Not Touch The Egg", cells, few: 1, many: 8, best: 4, len: 12.1, win: 10.35,
        gates, rest: REST, bar: (0.2, 6.6),
        label: "HATCHING", lab: 0xC8FF8A, col: |_, _| 0x4C8C52, num: WHITE,
        script: |t, n| filling(t, gates(n), REST as f64), view: |_, n| cells(n)[middle(n)].0 as f32, draw: |p, a| show(p, a, &TALE), sound,
    };
    fn gates(n: usize) -> Vec<(u8, f32)> {
        shared(if n == 1 { &[1.75, 2.75, 5.12] } else { &[1.86, 2.95, 3.95, 5.05] })
    }
    /// What becomes of Companion `i` and its egg.
    struct Plan {
        /// 0: the one in the middle, whose hat is the first. 1: its egg opens soon after, and something looks out. 2: it opens with the
        /// others. 3: it goes on knocking till the end.
        kind: usize,
        /// when it opens, when what's in it jumps, and when that lands
        open: f64,
        jump: f64,
        land: f64,
        pokes: Vec<f64>,
        cracks: [f64; 2],
    }
    fn plan(i: usize, n: usize) -> Plan {
        let mid = middle(n);
        let kind = if i == mid { 0 } else { 1 + ((i + 16 - mid) % 8 + 29) % 3 };
        let first = spread(i, n, 2.0, 4.6, 0.4);
        // (one after another, and no later for eight than for six)
        let later = 0.07 * i as f64 * (5.0 / (n as f64 - 1.0).max(1.0)).min(1.0);
        let open = match kind {
            0 if n == 1 => 6.6,
            0 => 6.2,
            1 => 7.0,
            2 => 8.55 + later,
            _ => 8.8 + later,
        };
        let jump = match kind {
            0 => open + 0.75,
            1 => 8.65 + later,
            _ => open + 0.5,
        };
        let pokes = if n == 1 {
            vec![2.0, 3.0, 3.25, 5.3]
        } else {
            let (till, step) = if kind == 3 { (8.45, 0.95) } else { (open - 1.1, 1.35) };
            std::iter::successors(Some(first), |a| Some(a + step)).take_while(|a| *a < till).collect()
        };
        let cracks = if kind == 2 { [first + 0.9, (first + 1.7).max(5.6)] } else { [open - 1.5, open - 0.75] };
        Plan { kind, open, jump, land: jump + 0.55, pokes, cracks }
    }
    fn sound(b: &mut Beat, many: usize) {
        let mut s: super::super::Notes = (0..7).map(|i| (300.0 + i as f64 * 1300.0, 70.0, 62.0, 1200.0, 0.09, Sine)).collect();
        for i in 0..many {
            let p = plan(i, many);
            // a poke, and what's inside knocks back
            for (j, a) in p.pokes.iter().map(|a| a * 1000.0).enumerate().filter(|(j, _)| *j == 0 || many == 1 || p.kind == 3) {
                s.push((a, 420.0, 300.0, 60.0, if j == 0 { 0.16 } else { 0.12 }, Square));
                if j == 0 || many == 1 && j != 1 {
                    s.push((a + 500.0, 230.0, 170.0, 80.0, 0.2, Sine));
                }
            }
            let [open, jump, land, c1, c2] = [p.open, p.jump, p.land, p.cracks[0], p.cracks[1]].map(|a| a * 1000.0);
            if p.kind == 0 {
                s.extend([(c1, 1900.0, 700.0, 90.0, 0.18, Hiss), (c2, 2100.0, 500.0, 160.0, 0.22, Hiss), (open, 2200.0, 300.0, 320.0, 0.3, Hiss), (open, 250.0, 900.0, 260.0, 0.18, Sine)]);
                s.extend([(jump, 300.0, 1300.0, 420.0, 0.18, Sine), (jump + 50.0, 1200.0, 1600.0, 90.0, 0.1, Sine), (land, 700.0, 90.0, 260.0, 0.3, Hiss), (land, 180.0, 70.0, 220.0, 0.26, Sine)]);
                s.extend([(land + 500.0, 1200.0, 1600.0, 90.0, 0.12, Sine), (land + 600.0, 1500.0, 2000.0, 140.0, 0.12, Sine)]);
            } else {
                s.extend([(open, 2200.0, 400.0, 180.0, 0.16, Hiss), (jump, 300.0, 1300.0, 300.0, 0.1, Sine), (land, 600.0, 90.0, 180.0, 0.17, Hiss)]);
            }
        }
        s.extend(tune(9.85, &[392.0, 523.0, 659.0], 0.1, 110.0, Sine));
        put(b, s);
    }
    fn eyes(now: &Now, w: &World, i: usize) -> Pair {
        let (t, n, mut e, on) = (now.t, w.n, EYES, on(now.t, END));
        let (p, mid) = (plan(i, n), middle(n));
        let hat = plan(mid, n).land;
        let home = ease((t - p.jump) / (p.land - p.jump));
        e.size = mix(1.0, 0.5, on);
        let (mut x, mut y, mut roll) = (if w.chat { -40.0 } else { -46.0 }, [40.0, 42.0, 44.0, 38.0][p.kind], [0.08, 0.06, 0.1, 0.16][p.kind]);
        // (one on its own puts its ear to the egg)
        let listen = if n == 1 { keys(t, &[(4.0, 0.0), (4.35, 1.0), (4.95, 1.0), (5.05, 0.0)]) } else { 0.0 };
        x += 9.0 * listen;
        y += 9.0 * listen;
        roll += 0.1 * listen;
        for a in &p.pokes {
            x += 4.0 * hill(t, a - 0.18, a + 0.2) - 3.0 * hill(t, a - 0.55, a - 0.1);
            y -= 6.0 * hill(t, a + 0.5, a + 0.85);
        }
        x -= 9.0 * keys(t, &[(p.open - 0.02, 0.0), (p.open + 0.2, 1.0), (p.open + 0.5, 0.4)]);
        y -= 9.0 * hill(t, p.open, p.open + 0.45);
        if i != mid {
            // everybody looks when the first hat lands
            let way = if w.cells[mid].0 > w.cells[i].0 { 1.0 } else if w.cells[mid].0 < w.cells[i].0 { -1.0 } else { 0.0 };
            x += 7.0 * way * keys(t, &[(hat - 0.35, 0.0), (hat - 0.05, 1.0), (hat + 0.45, 1.0), (hat + 0.75, 0.0)]);
            y -= 7.0 * hill(t, hat, hat + 0.4);
        }
        let (land, fi) = (p.land, i as f64);
        e.x = on * mix(x, if w.chat { 0.0 } else { -16.0 }, home);
        e.y = on * (mix(y, 64.0, home) + 9.0 * keys(t, &[(land, 0.0), (land + 0.1, 1.0), (land + 0.35, -0.4), (land + 0.6, 0.0)]) + 1.2 * (t * 2.5 + fi).sin());
        e.roll = on * mix(roll, 0.0, home) + on * 0.04 * (t * 4.0 + fi).sin() * ease((t - land - 0.6) / 0.4);
        let wide = keys(t, &[(p.open - 0.1, 0.0), (p.open + 0.1, 1.0), (land, 1.0), (land + 0.7, 0.2), (land + 1.2, 0.0)]);
        e.h = mix(1.0, if p.kind == 3 { 1.0 } else { 1.14 }, on * (1.0 - home * 0.6)) * (1.0 + 0.12 * wide);
        e.w = 1.0 + on * 0.08 * wide;
        if p.kind == 3 {
            // (half shut, bored; it looks up where the story may have to wait)
            let up = gates(n).iter().map(|g| hill(t, g.1 as f64 - 0.2, g.1 as f64 + 0.2)).fold(hill(t, REST as f64 - 0.12, REST as f64 + 0.12), f64::max);
            e.open = mix(1.0, 0.45, on * keys(t, &[(2.0, 0.0), (2.6, 1.0), (p.open - 0.05, 1.0), (p.open + 0.1, 0.0)]) * (1.0 - up));
        }
        e.open *= (1.0 - 0.88 * listen) * (1.0 - 0.92 * bump(t, land - 0.05, land + 0.25));
        e.blink(t, 1.3 + 0.17 * fi);
        e.blink(t, hat + 1.0 + 0.05 * fi);
        e.joyful(t, (land + 0.65).max(if n == 1 { 8.9 } else { 0.0 }), END - 0.4, 6.0);
        e.y -= on * 5.0 * (hill(t, 10.45 + 0.08 * fi, 10.8 + 0.08 * fi) + hill(t, 10.85 + 0.08 * fi, 11.2 + 0.08 * fi));
        e
    }
    fn whole() -> Rc<Pic> {
        pic("egg", 60, 56, (30.0, 50.0), |x| {
            let t = [0x15301F, 0x2B5A3A, 0x4C8C52, 0x86C46A, 0xE6FFB0];
            x.plate_by(0.0, 0.0, &[(-9.0, 0.0), (-15.0, -8.0), (-17.0, -18.0), (-14.0, -29.0), (-7.0, -37.0), (0.0, -40.0), (7.0, -37.0), (14.0, -29.0), (17.0, -18.0), (15.0, -8.0), (9.0, 0.0)], &t, 0.5, 0.25);
            for (a, b, big) in [(-8.0, -24.0, 2.5), (7.0, -28.0, 2.0), (9.0, -14.0, 3.0), (-6.0, -9.0, 2.4), (1.0, -19.0, 2.0)] {
                x.disc(a, b, big, t[1]);
                x.disc(a - 0.5, b - 0.5, big * 0.55, 0xC8FF8A);
            }
        })
    }
    /// The lid of an open one, or what's under it, with a jagged edge between them.
    fn half(lid: bool) -> Rc<Pic> {
        pic(&format!("egg half {lid}"), 60, 64, (30.0, 50.0), |x| {
            x.show(&whole().px, -30.0, -50.0);
            for i in -30i32..30 {
                let edge = -24.0 + [0.0, 1.0, 2.0, 3.0, 2.0, 1.0][i.rem_euclid(6) as usize];
                if lid {
                    x.clear(i as f64, edge, 1.0, 60.0);
                } else {
                    x.clear(i as f64, -50.0, 1.0, 50.0 + edge);
                    if i.abs() < 16 {
                        x.dot(i as f64, edge, CRUMBS[0]);
                    }
                }
            }
        })
    }
    /// A soft lump, holding on with six arms.
    fn slimy(f: &mut Px, x: f64, y: f64) {
        const LIME: C = 0x8FE36B;
        let t = tones(LIME);
        for q in [-1.0, 1.0] {
            for i in 0..3 {
                let n = i as f64;
                let (ex, ey) = (x + q * (13.0 + n * 4.0), y + 7.0 + n * 4.0 + if i == 2 { 1.0 } else { 0.0 });
                let hand = ex - q * if i == 0 { 2.0 } else { 0.0 };
                f.line_by(x + q * 8.0, y + 1.0 + n, ex, y + 1.0 + n * 2.0, t[1], 3.0);
                f.line_by(ex, y + 1.0 + n * 2.0, hand, ey, t[1], 3.0);
                f.line(x + q * 8.0, y + n, ex, y + n * 2.0, LIME);
                f.disc(hand, ey, 2.0, t[3]);
            }
        }
        f.plate_by(x, y, &[(-13.0, 5.0), (-14.0, -2.0), (-10.0, -9.0), (-4.0, -12.0), (4.0, -12.0), (10.0, -9.0), (14.0, -2.0), (13.0, 5.0), (7.0, 7.0), (-7.0, 7.0)], &t, 0.5, 0.2);
        for q in [-5.0, 5.0] {
            f.disc(x + q, y - 3.0, 3.4, PURE);
            f.disc(x + q, y - 2.0, 1.8, 0x1A2A16);
            f.dot(x + q - 1.0, y - 4.0, PURE);
            f.disc(x + q * 2.0, y + 2.0, 1.6, 0xFF9EB2);
        }
        f.rect(x - 2.0, y + 3.0, 4.0, 1.0, 0x1A2A16);
        f.dot(x - 3.0, y + 2.0, 0x1A2A16);
        f.dot(x + 2.0, y + 2.0, 0x1A2A16);
        for (a, h) in [(-10.0, 5.0), (11.0, 4.0)] {
            f.rect(x + a, y + 6.0, 1.0, h, 0xD6FFB8);
        }
    }
    fn cave(w: &World) -> Rc<Pic> {
        pic(&format!("egg cave {} {} {}", w.n, w.w, w.h), w.w as i32, w.h as i32, (0.0, 0.0), |x| {
            let h = w.h / levels(w) as f64;
            for level in 0..levels(w) {
                let y0 = level as f64 * h;
                for (i, c) in [0x0B141A, 0x0F1E22, 0x13292A, 0x183632, 0x1E443A, 0x255242].into_iter().enumerate() {
                    x.rect(0.0, y0 + i as f64 * h / 6.0, w.w, h / 6.0 + 1.0, c);
                }
                for i in 0..(w.w / 13.0).ceil() as i32 {
                    for j in 0..(h * 0.78).ceil() as i32 {
                        let (fi, fj) = (i as f64, j as f64);
                        let wide = 2.0 + 1.6 * (fj * 0.5 + fi).sin();
                        let left = fi * 13.0 + 2.0 + 4.0 * (fj * 0.07 + fi * 2.0).sin() - wide;
                        x.rect(left, y0 + fj, 2.0 * wide, 1.0, if i % 2 == 1 { 0x13262A } else { 0x1A3334 });
                        x.dot(left, y0 + fj, 0x2F5A50);
                    }
                }
                x.rect(0.0, y0 + 7.0, w.w, 3.0, 0x3F5560);
                x.rect(0.0, y0 + 7.0, w.w, 1.0, 0x6F8A94);
            }
        })
    }
    /// Another picture, `z` times as big (and kept like that), with its corner here.
    fn blown_up(x: &mut Px, what: &str, p: &Pic, at: (f64, f64), z: f64) {
        let big = pic(&format!("egg big {what} {z}"), p.px.w * z as i32, p.px.h * z as i32, (0.0, 0.0), |x| {
            x.scale(z, z);
            x.show(&p.px, 0.0, 0.0);
        });
        x.stamp(&big, at.0, at.1);
    }
    /// The big one, which hangs over everybody in the chat box.
    fn hanging(now: &Now, w: &World, x: &mut Px, f: &mut Px) {
        const OPENS: f64 = 9.5;
        let (t, c) = (now.t, now.c);
        let (z, foot) = if slim(w) { (2.0, 84.0) } else { (r(3.0 * wider(w)), r(122.0 * wider(w))) };
        let px = w.w / 2.0 + 3.0 * z * 0.5 * (c * 1.1).sin() + if t > 9.0 && t < OPENS { z * (t * 40.0).sin() * 0.7 } else { 0.0 };
        x.glow(px, foot - 20.0 * z, r(26.0 * z + z * (c * 2.0).sin()) as i32, 0xB8FF7A, 0.7);
        for i in -3..=3 {
            let i = i as f64;
            x.line_by(w.w / 2.0 + i * 7.0 * z, 8.0, px + i * 3.0 * z, foot - 36.0 * z, 0x2F5A50, 3.0);
        }
        let corner = (px - 30.0 * z, foot - 50.0 * z);
        if t <= OPENS {
            blown_up(x, "whole", &whole(), corner, z);
            let big = keys(t, &[(2.6, 0.0), (2.9, 1.0)]);
            if big > 0.1 && (c + 0.4) % 2.2 >= 0.13 {
                dark_eyes(x, px + z * 3.0 * keys(t, &[(3.2, 0.0), (3.6, -1.0), (5.0, -1.0), (5.5, 1.0), (7.0, 1.0), (7.5, 0.0)]), foot - 17.0 * z, z * 2.0 * big, PALE);
            }
        } else {
            let open = keys(t, &[(OPENS, 0.0), (OPENS + 0.3, 1.0)]);
            let bob = if t > OPENS + 0.3 { z * 1.2 * ((t - OPENS) * 8.0).sin() } else { 0.0 };
            let friend = pic("egg slimy", 80, 60, (40.0, 30.0), |q| slimy(q, 0.0, 0.0));
            blown_up(x, "friend", &friend, (px - 40.0 * z, foot - (38.0 + if slim(w) { 16.0 } else { 20.0 } * open) * z + bob), z);
            blown_up(x, "foot", &half(false), corner, z);
            blown_up(x, "lid", &half(true), (corner.0, corner.1 - r(open * 32.0 * z + bob)), z);
        }
        f.burst(t, OPENS, (px, foot - 26.0 * z), 26, 60.0 * wider(w), &CRUMBS, 0.8, 80.0, 0.0);
        let (y, p, a) = if slim(w) { (12.0, 2.0, 8.15) } else { (14.0, r(3.0 * wider(w)), 7.75) };
        say(f, "WHO IS NEXT?", (w.w / 2.0, y), p, (CRUMBS[0], DEEP), t, (a, 9.2));
    }
    fn paint(now: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (c, n) = (now.c, w.n);
        let waits = waits(gates(n), REST);
        x.stamp(&cave(w), 0.0, 0.0);
        // slime: it stretches and drips
        let high = w.h / levels(w) as f64;
        for level in 0..levels(w) {
            for i in 0..(w.w / 14.0).ceil() as i32 {
                let (i, l) = (i as f64, level as f64);
                let long = 4.0 + rnd(i + l * 9.0) * 9.0 + 1.6 * (c * 1.7 + i).sin();
                let (at, top, u) = (6.0 + i * 14.0, l * high + 10.0, (c * 0.42 + rnd(i + l * 5.0 + 3.0)) % 1.0);
                x.rect(at, top, 2.0, long, 0x5FAF7A);
                if u > 0.35 {
                    x.rect(at, top + long + ((u - 0.35) / 0.65).powi(2) * (high - 22.0), 1.0, 2.0, 0x8FE0A0);
                }
            }
        }
        motes(x, w, c, 0x5FAF7A, w.w / 11.0);
        if w.chat {
            hanging(now, w, x, f);
        }
        for (i, &at) in mid.iter().enumerate() {
            in_cell(x, f, w, i, |x, f| one(now, w, x, f, i, at, &waits));
        }
        for level in 1..=levels(w) {
            for i in 0..(w.w / 9.0).ceil() as i32 {
                let i = i as f64;
                f.glow(i * 9.0 + 4.0 + r(3.0 * (c + i).sin()), level as f64 * high - 2.0 + r(1.5 * (c * 1.3 + i * 2.0).sin()), 8, 0x9FE0B0, 0.3);
            }
        }
        let p = if w.chat { if slim(w) { 2.0 } else { r(3.0 * wider(w)) } } else if n == 1 { 1.0 } else { 2.0 };
        let y = if !w.chat { 3.0 } else if slim(w) { 1.0 } else { r(140.0 * wider(w)) };
        last_word(f, now, w, if n == 1 { "NEW HAT" } else { "NEW HATS" }, (top_wide(w) / 2.0, y), p, DEEP, 10.25);
    }
    /// Companion `i` with its egg.
    fn one(now: &Now, w: &World, x: &mut Px, f: &mut Px, i: usize, (cx, cy): (f64, f64), waits: &[f64]) {
        let (t, c, n, fi) = (now.t, now.c, w.n, i as f64);
        let (p, q, (a, b)) = (plan(i, n), if n == 1 { 0xD08A3A } else { CREW[i % 8] }, w.cells[i]);
        let Plan { kind, open, jump, land, cracks: [c1, c2], .. } = p;
        // (in the chat box there's no room beside them: the empty egg goes down)
        let sinks = w.chat && n > 1;
        let ex = a + 58.0 + if sinks { 0.0 } else { 15.0 * keys(t, &[(jump, 0.0), (jump + 0.35, 1.0)]) };
        let ey = b + if w.two && !w.low(i) { 75.0 } else { 79.0 } + keys(t, &[(jump - 0.2, 0.0), (jump, 2.0), (jump + 0.12, 0.0)]) + if sinks { 50.0 * ease((t - jump - 0.1) / 0.5) } else { 0.0 };
        let wobble = |s: f64, v: f64| if t > s { v * (-5.0 * (t - s)).exp() * ((t - s) * 24.0).sin() } else { 0.0 };
        let rattle = if t > open - 0.6 && t < open { 2.6 * (c * 42.0).sin() * (1.0 - (open - t) / 0.6) } else { 0.0 };
        let sway = wobble(c1, 3.0) + wobble(c2, 4.0) + rattle + p.pokes.iter().map(|a| wobble(*a, 3.5) + wobble(a + 0.45, 2.6)).sum::<f64>();
        if !sinks || t < jump + 0.4 {
            let rad = if kind == 3 { 22.0 } else { 32.0 } * (1.0 + 0.06 * (c * 3.0 + fi).sin());
            x.glow(ex, ey - 20.0, r(rad) as i32, 0xB8FF7A, if w.chat && n == 1 { 0.4 } else { 0.6 } * if t < open { mix(0.6, 1.0, 0.5 + 0.5 * (c * 2.6 + fi).sin()) } else { 1.0 });
        }
        if t < open {
            let lean = |j: f64| r(sway * (1.0 - j / 50.0));
            for j in 0..56 {
                let (j, top) = (j as f64, r(ey) - 50.0);
                f.with(|f| {
                    f.only(a - 80.0, top + j, 240.0, 1.0);
                    f.show(&whole().px, r(ex) - 30.0 + lean(j), top);
                });
            }
            let mut crack = |since: f64, l: &[(f64, f64)]| {
                let m = ((l.len() - 1) as f64 * cl((t - since) / 0.18)).ceil() as usize;
                for (col, thick) in [(0x15301F, 2.0), (PALE, 1.0)] {
                    for s in l.windows(2).take(m) {
                        f.line_by(ex + s[0].0 + lean(s[0].1 + 50.0), ey + s[0].1, ex + s[1].0 + lean(s[1].1 + 50.0), ey + s[1].1, col, thick);
                    }
                }
            };
            crack(c1, &[(-13.0, -24.0), (-9.0, -21.0), (-6.0, -25.0), (-2.0, -22.0)]);
            crack(c2, &[(-2.0, -22.0), (1.0, -26.0), (5.0, -21.0), (8.0, -25.0), (13.0, -22.0)]);
            crack(c2 + 0.05, &[(1.0, -26.0), (3.0, -32.0), (0.0, -36.0)]);
            f.burst(settling(now, waits, c1), c1, (ex - 6.0, ey - 24.0), 8, 26.0, &CRUMBS[..2], 0.5, 70.0, 0.0);
            f.burst(settling(now, waits, c2), c2, (ex + 4.0, ey - 24.0), 10, 30.0, &CRUMBS[..2], 0.5, 70.0, 0.0);
        } else {
            if t < jump {
                f.with(|f| {
                    f.only(ex - 16.0, b - 20.0, 32.0, ey - b + 3.0);
                    let up = 20.0 * keys(t, &[(open + 0.12, 0.0), (open + 0.4, 1.0)]);
                    slimy(f, r(ex), r(ey - 8.0 - up + if kind == 1 { 1.2 * (c * 5.0).sin() } else { 0.0 } + 8.0 * keys(t, &[(jump - 0.22, 0.0), (jump - 0.04, 1.0)])));
                });
            }
            f.stamp(&half(false), ex, ey);
            let u = t - open;
            if u < 1.1 {
                // the lid goes, over and over
                f.with(|f| {
                    f.shift(r(ex + 34.0 * u), r(ey - 72.0 * u + 80.0 * u * u) - 32.0);
                    f.turn(((u * 9.0).floor() % 4.0) * PI / 2.0);
                    f.show(&half(true).px, -30.0, -18.0);
                });
            }
            f.burst(t, open, (ex, ey - 26.0), 18, 44.0, &CRUMBS, 0.8, 90.0, fi);
        }
        for a in &p.pokes {
            if t > *a && t < a + 0.24 {
                for (dx, dy) in [(-6.0, -33.0), (-10.0, -28.0), (-1.0, -41.0)] {
                    f.rect(ex - 10.0 + dx, ey + dy + 8.0 - (t - a) * 12.0, 2.0, 2.0, PURE);
                }
            }
            if t > a + 0.45 && t < a + 0.7 {
                f.ring(ex - 9.0, ey - 16.0, 2.0 + (t - a - 0.45) * 26.0, CRUMBS[0]);
            }
        }
        crewman(x, f, (cx, cy), q, dark(q, 0.25));
        lamp(f, cx - 22.0, cy + 12.0, true);
        let first = p.pokes.first().copied().unwrap_or(open);
        let reach = keys(t, &[(first - 1.0, 0.0), (first - 0.5, 1.0), (open - 0.15, 1.0), (open + 0.08, 0.0)]);
        if reach > 0.02 {
            let push: f64 = p.pokes.iter().map(|p| 5.0 * hill(t, p - 0.18, p + 0.18) - 6.0 * hill(t, p - 0.6, p - 0.12)).sum();
            arm(f, cx + 17.0, cy + 20.0, mix(cx + 16.0, ex - 15.0 + push, reach), mix(b + 90.0, ey - if kind == 3 { 22.0 } else { 14.0 } + (c * 3.0).sin(), reach), q);
        }
        if t >= land {
            let y = cy - 21.0 + if t < land + 0.12 { 3.0 } else { 0.0 } - if t > land + 0.7 { 1.5 * ((t - land - 0.7) * 5.0).sin().abs() } else { 0.0 };
            slimy(f, r(cx), r(y));
            f.burst(t, land, (cx, cy - 14.0), 16, 40.0, &[0xC8FF8A, 0x8FE36B], 0.6, 80.0, fi);
        } else if t >= jump {
            let u = (t - jump) / (land - jump);
            let (px, y) = (mix(ex, cx, ease(u) * 0.5 + u * 0.5), mix(ey - 24.0, cy - 21.0, u) - 30.0 * (PI * u).sin());
            for e in 1..5 {
                let e = e as f64;
                f.rect(px + (4.0 - e) * 3.0, y + 6.0 + e * 4.0, 2.0, 2.0, 0xC8FF8A);
            }
            slimy(f, r(px), r(y));
        }
        if kind < 2 {
            let (at, from, till) = if kind == 0 { ((cx + 27.0, b + 8.0), land + 0.2, land + 1.1) } else { ((cx + 22.0, b + 12.0), open + 0.3, 8.4) };
            say(f, if kind == 0 && t < land + 0.75 { "?" } else { "!" }, at, 2.0, (CRUMBS[0], DEEP), t, (from, till));
        }
        hearts(f, t, (land + 0.55).max(7.9), (cx, cy - 24.0), 28.0, 24.0);
        deck(f, w, i, 0x24443C);
    }
}
pub use egg::{SCENE as EGG, TALE as EGG_TALE};

// ----------------------------------------------------- A6: out of the door, and hold tight ---
mod airlock {
    use super::*;
    const PRESS: f64 = 6.75;
    const OPEN: f64 = 7.0;
    const OUT: f64 = 9.1;
    const SHUT: f64 = 9.5;
    const END: f64 = 11.4;
    const REST: f32 = 6.65;
    /// when each pair of her feet comes down
    const LAND: [f64; 6] = [4.3, 3.1, 3.75, 3.35, 2.65, 2.45];
    const RED: C = 0xFF3A3A;
    const RAIL: C = 0xE9B93B;
    const SHELL: C = 0x5A3A8C;
    pub const TALE: Tale = Tale { end: END, eyes, paint };
    // (it waits between her feet, and at last with a hand over the button)
    pub const SCENE: Scene = Scene {
        name: "Out Of The Airlock", cells, few: 1, many: 8, best: 4, len: 12.1, win: 10.3,
        gates, rest: REST, bar: (0.2, 7.2),
        label: "AIRLOCK", lab: 0xFF8A7A, col: |_, _| 0xE0403A, num: WHITE,
        script: |t, n| filling(t, gates(n), REST as f64), view: |_, n| ((n.min(3) as f32 - 1.0) / 2.0).max(0.0) + if n == 4 || n > 6 { 0.5 } else { 0.0 }, draw: |p, a| show(p, a, &TALE), sound,
    };
    fn gates(_: usize) -> Vec<(u8, f32)> {
        shared(&[2.1, 2.76, 4.63, 5.42])
    }
    fn sound(b: &mut Beat, _: usize) {
        let mut s: super::super::Notes = (0..6).map(|i| (300.0 + i as f64 * 1200.0, 60.0, 54.0, 1100.0, 0.1, Sine)).collect();
        s.extend([1200.0, 1500.0, 1720.0].map(|a| (a, 1800.0, 900.0, 40.0, 0.1, Hiss)));
        for a in LAND.map(|a| a * 1000.0) {
            s.extend([(a, 300.0, 70.0, 200.0, 0.2, Hiss), (a, 110.0, 45.0, 240.0, 0.24, Sine)]);
        }
        s.extend([(4300.0, 400.0, 180.0, 800.0, 0.13, Hiss), (5900.0, 220.0, 90.0, 650.0, 0.18, Square), (5900.0, 900.0, 300.0, 650.0, 0.2, Hiss), (PRESS * 1000.0, 1400.0, 900.0, 60.0, 0.2, Square)]);
        for i in 0..8 {
            let a = PRESS * 1000.0 + 100.0 + i as f64 * 360.0;
            s.extend([(a, 740.0, 740.0, 150.0, 0.08, Square), (a + 180.0, 587.0, 587.0, 150.0, 0.08, Square)]);
        }
        s.push((OPEN * 1000.0, 200.0, 1500.0, 350.0, 0.3, Hiss));
        s.extend((0..10).map(|i| (OPEN * 1000.0 + 300.0 + i as f64 * 240.0, 1500.0, 1100.0, 280.0, 0.17, Hiss)).take_while(|a| a.0 < SHUT * 1000.0));
        s.extend([(8650.0, 700.0, 1500.0, 600.0, 0.1, Square), (SHUT * 1000.0, 1200.0, 250.0, 400.0, 0.2, Hiss), (SHUT * 1000.0 + 450.0, 400.0, 70.0, 260.0, 0.28, Hiss), (SHUT * 1000.0 + 450.0, 120.0, 50.0, 260.0, 0.26, Sine)]);
        put(b, s);
    }
    /// The way out: its middle, how far it reaches to the side and up, and how big she is.
    struct Hatch {
        x: f64,
        y: f64,
        rx: f64,
        ry: f64,
        s: f64,
    }
    fn hatch(w: &World) -> Hatch {
        let (x, y, rx, ry, s) = if w.chat {
            (w.w / 2.0, w.h * if slim(w) { 0.33 } else { 0.35 }, w.w * 0.33, w.h * 0.29, if slim(w) { 1.75 } else { 2.6 * wider(w) })
        } else if w.two {
            (if w.n == 5 { 80.0 } else { 160.0 }, 88.0, 64.0, 58.0, 1.55)
        } else if w.n == 1 {
            (52.0, 25.0, 27.0, 23.0, 0.8)
        } else {
            ((w.n - 1) as f64 * 80.0, 31.0, 34.0, 28.0, 1.0)
        };
        Hatch { x, y, rx, ry, s }
    }
    /// How far the doors are open; and how hard everything is pulled that way.
    fn wind(t: f64) -> f64 {
        keys(t, &[(OPEN, 0.0), (OPEN + 0.35, 1.0), (SHUT, 1.0), (SHUT + 0.45, 0.0)])
    }
    /// When Companion `i` ducks and holds on.
    fn duck(i: usize, n: usize) -> f64 {
        spread(i, n, 2.5, 4.9, 0.4)
    }
    fn eyes(now: &Now, w: &World, i: usize) -> Pair {
        let (t, n, mut e, on, pull) = (now.t, w.n, EYES, on(now.t, END), wind(now.t));
        let (last, u, fi) = (i + 1 == n && (n > 1 || w.chat), duck(i, n), i as f64);
        let side = hatch(w).x - w.cells[i].0 - 40.0;
        let d = if side > 0.0 { 1.0 } else if side < 0.0 { -1.0 } else { 0.0 };
        e.size = mix(1.0, 0.5, on);
        let mut x = if n > 1 { keys(t, &[(2.2, 0.0), (3.0, 1.0)]) * 8.0 * d } else if w.chat { 0.0 } else { -26.0 };
        let mut y = 50.0;
        if last {
            x = mix(x, if w.chat { -8.0 } else { -14.0 }, keys(t, &[(PRESS - 0.6, 0.0), (PRESS - 0.2, 1.0), (SHUT + 0.5, 1.0), (SHUT + 1.0, 0.0)]));
            x += 8.0 * bump(t, PRESS - 0.15, PRESS + 0.35);
        }
        x += 5.0 * (t * 1.5 + fi * 2.0).sin() * (1.0 - ease((t - 2.0) / 0.6)) * ease((t - 0.7) / 0.4);
        if n == 1 && !w.chat {
            x += 6.0 * keys(t, &[(2.4, 0.0), (2.7, 1.0), (5.8, 1.0), (6.4, 0.0)]);
        }
        y += 9.0 * keys(t, &[(u, 0.0), (u + 0.35, 0.6), (5.5, 0.7), (5.85, 1.2), (6.5, 1.0), (OPEN, 0.0)]) - 13.0 * hill(t, u - 0.05, u + 0.35);
        y -= 3.0 * LAND.iter().map(|a| hill(t, a + 0.02 * fi, a + 0.25 + 0.02 * fi)).sum::<f64>();
        y -= 5.0 * keys(t, &[(1.9, 0.0), (2.2, 1.0), (u, 1.0), (u + 0.3, 0.0)]);
        x += pull * (if last { 2.0 } else { 5.0 } * d + 1.6 * (t * 23.0 + fi * 2.0).sin());
        y += pull * 1.6 * (t * 19.0 + fi).sin() + 1.1 * (t * 2.4 + fi).sin();
        (e.x, e.y) = (on * x, on * y);
        e.roll = on * (0.1 * d * pull.max(0.25 * ease(t - 2.0)) + 0.03 * (t * 2.0 + fi).sin());
        let wide = keys(t, &[(2.2, 0.0), (2.5, 1.0), (6.6, 1.2), (7.1, 0.0)]);
        e.h = 1.0 + on * 0.12 * wide;
        e.w = 1.0 + on * 0.08 * wide;
        e.open *= 1.0 - 0.88 * keys(t, &[(5.88, 0.0), (6.0, 1.0), (6.4, 1.0), (6.55, 0.0)]);
        if last {
            e.joy = keys(t, &[(7.4, 0.0), (7.75, 1.0), (8.9, 1.0), (9.2, 0.0)]);
        } else {
            // the others screw theirs up tight in the wind
            let (a, b) = (OPEN + 0.4, SHUT + 0.25);
            e.open *= 1.0 - 0.95 * (hill(t, a - 0.12, a + 0.12) + hill(t, b - 0.12, b + 0.12));
            if t >= a && t < b {
                e.strain = 1.0;
                e.h = mix(0.15, 1.0, ease((t - a) / 0.14).min(ease((b - t) / 0.14)));
            }
        }
        for a in [1.25 + 0.17 * fi, u + 0.7, 10.0 + 0.06 * fi] {
            e.blink(t, a);
        }
        e.joyful(t, 10.2 + 0.08 * fi, END - 0.35, 8.0);
        e
    }
    /// How she is just now.
    struct Queen {
        x: f64,
        y: f64,
        s: f64,
        /// 0: she stands. 1: she's swept off her feet
        swept: f64,
        jaw: f64,
        /// how low her feet are when they're down
        floor: f64,
    }
    fn queen(p: &mut Px, z: &Queen, t: f64, c: f64) {
        let Queen { x, y, s, swept, jaw, floor } = *z;
        let (tone, leg) = (tones(SHELL), 0x2E1C4C);
        for q in [-1.0, 1.0] {
            for (i, land) in LAND.iter().enumerate() {
                let i = i as f64;
                let fall = cl((t - land - if q > 0.0 { 0.07 } else { 0.0 } + 0.32) / 0.32).powi(2);
                if fall <= 0.0 {
                    continue;
                }
                let (kx, ky) = (x + q * s * (13.0 + i * 4.2), y - s * (9.0 - i * 2.2) + (c * 3.0 + i).sin() * s * 0.6);
                let flap = (c * 17.0 + i * 1.9 + q).sin() * s * 2.4 * swept;
                let (fx, fy) = (kx + q * s * 4.0 + flap, mix(mix(-30.0, floor, fall), y + s * (4.0 + i * 2.0) + flap, swept));
                let (hx, hy) = (x + q * s * 8.0, y + s * (i - 2.0));
                p.line_by(hx, hy, kx, ky, leg, r(s * 1.7).max(1.0));
                p.line(hx, hy - 1.0, kx, ky - 1.0, tone[3]);
                p.line_by(kx, ky, fx, fy, leg, r(s * 1.3).max(2.0));
                p.line(kx - 1.0, ky, fx - 1.0, fy, tone[1]);
                p.disc(kx, ky, s * 1.3, tone[2]);
                p.disc(kx - 1.0, ky - 1.0, s * 0.5, tone[4]);
                if s > 1.4 {
                    p.disc(fx, fy, s * 0.9, tone[2]);
                }
            }
        }
        for i in (0..4).rev() {
            let n = i as f64;
            let l = [(-14.0, 2.0), (-12.0, -4.0), (-6.0, -7.5), (0.0, -8.5), (6.0, -7.5), (12.0, -4.0), (14.0, 2.0), (9.0, 7.0), (-9.0, 7.0)].map(|(a, b)| (a * (1.0 - n * 0.11), b * (1.0 - n * 0.08)));
            scaled_plate(p, x, y - n * s * 2.2, &l, s, blend(SHELL, if i % 2 == 1 { 0xC05A9A } else { BLACK }, 0.22));
        }
        for q in [-1.0, 1.0] {
            for i in 0..3 {
                let i = i as f64;
                p.disc(x + q * s * (10.5 - i * 1.4), y - s * (1.0 + i * 3.0), s * 0.9, MINT);
            }
        }
        p.oval(x, y + s * 3.0, s * 9.0, s * 5.0, 0x1C1030);
        for (a, b, big) in [(-4.6, 2.0, 2.6), (4.6, 2.0, 2.6), (-1.4, 0.2, 1.2), (1.4, 0.2, 1.2), (-7.6, 4.0, 1.0), (7.6, 4.0, 1.0)] {
            p.disc(x + a * s, y + b * s, big * s, AMBER);
            p.disc(x + a * s + swept * s * 0.6, y + (b + 0.5 * (1.0 - swept)) * s, big * s * mix(0.45, 0.25, swept), 0x1A0E12);
            p.rect(x + (a - big * 0.4) * s, y + (b - big * 0.5) * s, (s * 0.6).max(1.0), (s * 0.6).max(1.0), PURE);
        }
        if jaw > 0.05 {
            p.oval(x, y + s * 6.4, s * (1.0 + 1.6 * jaw), s * (0.4 + 1.7 * jaw), 0x7A2A4A);
        }
        for q in [-1.0, 1.0] {
            let open = s * 1.8 * jaw;
            p.line_by(x + q * s * 3.0, y + s * 6.0, x + q * (s * 4.4 + open), y + s * 9.5, tone[3], r(s * 1.4).max(1.0));
            p.line_by(x + q * (s * 4.4 + open), y + s * 9.5, x + q * (s * 1.2 + open), y + s * 11.0, tone[4], r(s).max(1.0));
        }
        // her crown
        for (a, h) in [(-7.0, 5.0), (-3.5, 7.0), (0.0, 8.0), (3.5, 7.0), (7.0, 5.0)] {
            let top = y - s * (14.0 + h * 0.45);
            p.line_by(x + a * s * 0.8, y - s * 14.0, x + a * s * 1.2, top, tone[3], r(s * 0.8).max(1.0));
            p.disc(x + a * s * 1.2, top, s * 0.9, 0xFF7AB0);
        }
    }
    fn crate_(x: &mut Px, px: f64, y: f64, s: f64, c: C) {
        let t = tones(c);
        x.plate(px, y, &[(0.0, 0.0), (s, 0.0), (s, s), (0.0, s)], &t);
        x.rect(px + 3.0, y + 3.0, s - 6.0, 1.0, t[1]);
        x.rect(px + 3.0, y + s - 4.0, s - 6.0, 1.0, t[4]);
        x.rect(px + 3.0, y + 3.0, 1.0, s - 6.0, t[1]);
        x.rect(px + s - 4.0, y + 3.0, 1.0, s - 6.0, t[4]);
        for (a, b) in [(1.0, 1.0), (s - 3.0, 1.0), (1.0, s - 3.0), (s - 3.0, s - 3.0)] {
            x.rect(px + a, y + b, 2.0, 2.0, 0x1C1F26);
        }
        x.line_by(px + 5.0, y + 5.0, px + s - 6.0, y + s - 6.0, t[1], 2.0);
        x.line_by(px + s - 6.0, y + 5.0, px + 5.0, y + s - 6.0, t[1], 2.0);
    }
    /// The two doors, `k` open, with half a porthole in each.
    fn doors(x: &mut Px, z: &Hatch, k: f64) {
        let port = z.ry * 0.5;
        let mut j = 1.0 - z.ry.floor();
        while j < z.ry {
            let half = (z.rx - 1.0) * (1.0 - j * j / z.ry / z.ry).max(0.0).sqrt();
            let glass = if j.abs() < port { (port * port - j * j).sqrt() } else { 0.0 };
            let edge = k * z.rx + glass;
            let y = z.y + j;
            if half > edge {
                let c = if j.abs() % 9.0 == 4.0 { 0x35445E } else if j < -z.ry * 0.55 { 0x6A7E9E } else if j < z.ry * 0.3 { 0x566A8A } else { 0x46587A };
                let trim = if glass > 0.0 { 0xC4932C } else if (j + 80.0).rem_euclid(8.0) < 4.0 { RAIL } else { 0x1C1F26 };
                x.rect(z.x - half, y, half - edge, 1.0, c);
                x.rect(z.x + edge, y, half - edge, 1.0, c);
                x.rect(z.x - edge - 2.0, y, 2.0, 1.0, trim);
                x.rect(z.x + edge, y, 2.0, 1.0, trim);
                x.dot(z.x - half, y, 0x2A3448);
                x.dot(z.x + half - 1.0, y, 0x2A3448);
            }
            j += 1.0;
        }
    }
    fn paint(now: &Now, w: &World, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, n) = (now.t, now.c, w.n);
        let (z, pull, waits) = (hatch(w), wind(t), waits(gates(n), REST));
        let flash = t > PRESS && t < SHUT + 0.5 && (t - PRESS) % 0.44 < 0.24;
        x.stamp(&pic(&format!("airlock {} {} {}", w.n, w.w, w.h), w.w as i32, w.h as i32, (0.0, 0.0), |q| ship_wall(q, w, [0x1E2838, 0x263248, 0x2E3C56, 0x364763, 0x3E516F], 0x1A2232, 0x56688A)), 0.0, 0.0);
        motes(x, w, c, 0x6A7C9C, w.w / 12.0);
        // ---- she comes down, is swept off her feet, and goes out
        let one_row = !w.chat && !w.two;
        let s = z.s * if !one_row { 1.2 } else if n == 1 { 1.5 } else { 1.8 };
        let out = z.y + if w.two { 7.0 } else if w.chat { 4.0 * z.s } else { -1.0 };
        let stands = if !one_row { z.y - 4.0 } else if n == 1 { 20.0 } else { 19.0 };
        let size = keys(t, &[(OPEN + 0.1, s), (7.8, z.s), (8.7, z.s), (OUT, z.s * 0.62), (OUT + 0.8, z.s * 0.36), (11.4, z.s * 0.33)]);
        let y = keys(t, &[(3.5, -16.0 * s - 8.0), (4.9, stands), (5.7, stands + 2.0), (5.95, stands + 3.0 + s * 2.0), (6.5, stands + 2.0), (OPEN, stands), (7.8, out), (8.7, out), (OUT + 0.4, z.y)]);
        let swept = keys(t, &[(OPEN + 0.1, 0.0), (OPEN + 0.6, 0.8), (OUT + 0.4, 0.8), (10.3, 0.45)]);
        let floor = if w.two { 150.0 } else if w.chat { w.h * 0.86 } else { 70.0 };
        let her = Queen {
            x: z.x + keys(t, &[(3.5, 0.0), (4.9, 0.0), (5.4, 3.0 * s), (5.85, 0.0)]) + if t < OUT { 1.1 * (c * 31.0).sin() * swept } else { 1.5 * (c * 1.8).sin() },
            y: y + if t > OUT { 1.5 * (c * 2.2).sin() } else { 0.0 },
            s: size,
            swept,
            jaw: keys(t, &[(5.85, 0.0), (6.0, 1.0), (6.45, 1.0), (6.7, 0.15), (OPEN + 0.1, 0.2), (OPEN + 0.4, 1.0), (OUT, 1.0), (OUT + 0.6, 0.0)]),
            floor: mix(floor, y + 16.0 * size, swept / 0.8),
        };
        // ---- the ring, and what's outside
        for (more, c) in [(4.0, 0x1C1F26), (3.0, 0x8A9CBA), (1.0, 0xC4932C), (-1.0, 0x04050C)] {
            x.oval(z.x, z.y, z.rx + more, z.ry + more, c);
        }
        for i in (0..(z.rx * 2.0).ceil() as i32).filter(|i| ((c * 3.0).floor() as i32 + i) % 11 != 0) {
            let far = rnd(i as f64 + 50.0).sqrt() * 0.93;
            let ((sa, ca), big) = ((rnd(i as f64) * TAU).sin_cos(), if i % 9 == 0 { 2.0 } else { 1.0 });
            x.rect(z.x + ca * z.rx * far, z.y + sa * z.ry * far, big, big, if i % 4 == 0 { 0x9FC8FF } else { PURE });
        }
        x.disc(z.x + z.rx * 0.55, z.y - z.ry * 0.5, z.rx * 0.16, 0xE6B8F4);
        if t >= OUT {
            // (outside: only what's in the opening is seen)
            let (rx, ry) = (z.rx - 1.0, z.ry - 1.0);
            let (left, top) = ((z.x - rx).floor(), (z.y - ry).floor());
            let mut sky = Px::new((2.0 * rx).ceil() as i32 + 1, (2.0 * ry).ceil() as i32 + 1);
            queen(&mut sky, &Queen { x: her.x - left, y: her.y - top, floor: her.floor - top, ..her }, t, c);
            for j in 0..sky.h {
                let v = (top + j as f64 + 0.5 - z.y) / ry;
                let (half, wide) = (rx * (1.0 - v * v).max(0.0).sqrt(), sky.w as f64);
                let l = r(z.x - half) - left;
                let right = r(z.x + half) - left;
                sky.clear(0.0, j as f64, l, 1.0);
                sky.clear(right, j as f64, wide - right, 1.0);
            }
            x.show(&sky, left, top);
        }
        if pull < 0.995 {
            doors(x, &z, keys(t, &[(OPEN - 0.05, 0.0), (OPEN + 0.4, 1.0), (SHUT, 1.0), (SHUT + 0.45, 0.0)]));
        }
        // ---- dust when a foot comes down
        for (i, a) in LAND.iter().enumerate() {
            let (now_t, n) = (settling(now, &waits, *a), i as f64);
            let u = now_t - a;
            if u > 0.0 && u < 0.8 {
                for j in 0..(w.w / 16.0).ceil() as i32 {
                    let j = j as f64;
                    x.dot(rnd(n * 9.0 + j) * w.w, 8.0 + u * u * 90.0 * (0.6 + rnd(j)), 0x8A9CBA);
                }
            }
            for q in [-1.0, 1.0] {
                x.steam(now_t, *a, (z.x + q * s * (17.0 + n * 4.2), floor), (q * 8.0, -5.0), 0.6, 6, [0x7A8CAC, 0x56688A], n);
            }
        }
        if pull > 0.02 {
            // the air rushes out
            for i in 0..(14.0 * w.w / 40.0).ceil() as i32 {
                let n = i as f64;
                if rnd(n + 5.0) >= pull {
                    continue;
                }
                let x0 = if rnd(n + 80.0) < z.x / w.w { -10.0 } else { w.w + 10.0 };
                let (u, y0) = ((c * 1.7 + rnd(n)) % 1.0, rnd(n + 30.0) * w.h);
                let (head, tail) = (u * u, (u - 0.1).max(0.0).powi(2));
                x.line(mix(x0, z.x, tail), mix(y0, z.y, tail), mix(x0, z.x, head), mix(y0, z.y, head), if i % 3 > 0 { 0x8FA3C4 } else { 0xDCE8F4 });
            }
        }
        if t > 2.0 && t < OUT {
            if t > 4.0 && t < 8.0 {
                x.glow(z.x, y + 4.0, r(s * 20.0) as i32, 0x8A5AC0, 0.32);
            }
            queen(x, &her, t, c);
        }
        // ---- all that's loose goes out of the door
        let big = if w.chat { 14.0 * wider(w) } else { 11.0 };
        for (a, c, y0, left) in [(7.35, 0xA05A4A, 0.15, true), (7.7, 0x4F7FA0, 0.55, z.x > w.w * 0.8), (8.1, 0x7A8A4A, 0.75, true), (8.45, 0xA05A4A, 0.35, true)] {
            let u = t - a;
            if u > 0.0 && u < 1.0 {
                let q = u * u;
                crate_(x, r(mix(if left { -14.0 } else { w.w + 4.0 }, z.x, q)), r(mix(y0 * w.h, z.y, q) - 8.0 * (u * 9.0).sin()), r((big * (1.0 - 0.7 * q)).max(3.0)), c);
            }
        }
        // ---- the alarm's lamps
        let lamps: Vec<(f64, f64)> = if w.chat { vec![(4.0, 2.0), (w.w - 16.0, 2.0)] } else if n == 1 { vec![] } else { w.cells.iter().map(|(a, b)| (a + 3.0, b + 2.0)).collect() };
        for (a, b) in lamps {
            x.rect(a, b, 12.0, 5.0, if flash { RED } else { 0x5A2028 });
            if flash && (w.chat || (a - 3.0 - z.x).hypot(b - 2.0 - z.y) > 40.0) {
                x.glow(a + 6.0, b + 3.0, if w.chat { 22 } else { 20 }, RED, 0.4);
            }
        }
        for (i, &at) in mid.iter().enumerate() {
            in_cell(x, f, w, i, |x, f| one(now, w, x, f, i, at));
        }
        let p = if w.chat { if slim(w) { 2.0 } else { r(3.0 * wider(w)) } } else if n < 3 { 1.0 } else { 2.0 };
        if w.chat || n > 1 {
            say(f, "WHOOSH", (if w.chat { w.w / 2.0 } else if n == 2 { 26.0 } else { 44.0 }, 3.0), p, (PURE, 0x1C2636), t, (OPEN + 0.25, SHUT));
        }
        let at = if w.chat { w.w / 2.0 } else { [33.0, 40.0].get(n - 1).copied().unwrap_or(top_wide(w) / 2.0) };
        last_word(f, now, w, "ALL CLEAR", (at, 3.0), p, 0x1C2636, 10.25);
    }
    /// Companion `i`, holding the rail. The last one has the button.
    fn one(now: &Now, w: &World, x: &mut Px, f: &mut Px, i: usize, (cx, cy): (f64, f64)) {
        let (t, c, n, fi, z, pull) = (now.t, now.c, w.n, i as f64, hatch(w), wind(now.t));
        let ((a, b), q, last, u) = (w.cells[i], if n == 1 { CREW[0] } else { CREW[i % 8] }, i + 1 == n, duck(i, n));
        let d = if z.x < cx { -1.0 } else { 1.0 };
        f.stamp(&vest(dark(q, 0.2)), cx, cy + 11.0);
        let rail = b + if w.two && !w.low(i) { 71.0 } else { 74.0 };
        // (in the chat box it goes on to both sides)
        let from = if w.chat && i == 0 { 0.0 } else { a };
        let long = if w.chat && last { w.w } else { a + 80.0 } - from;
        f.rect(from, rail - 1.0, long, 3.0, RAIL);
        f.rect(from, rail - 1.0, long, 1.0, 0xFFE9A0);
        f.rect(from, rail + 2.0, long, 1.0, 0x7A5A1A);
        for k in [4.0, 74.0] {
            f.rect(a + k, rail - 2.0, 3.0, 8.0, 0xB0862A);
        }
        deck(f, w, i, 0x2B3446);
        face(x, cx, cy, 32.0);
        f.stamp(&helmet(q), cx, cy);
        // a ribbon on every helmet: it hangs, then it flies
        for k in 0..14 {
            let n = k as f64;
            let flap = if pull > 0.02 { c * 18.0 } else { 0.0 };
            let px = cx + d * (20.0 + n * mix(0.22, 1.0, pull) + (1.0 - pull) * 1.2 * (c * 2.2 + n * 0.3).sin()) - if d < 0.0 { 1.0 } else { 0.0 };
            f.rect(px, cy - 13.0 + mix(n * 1.15, 0.0, pull) + r((n * 0.7 + fi - flap).sin() * 1.8 * pull), mix(3.0, 2.0, pull), 3.0, if k % 5 < 3 { 0xFF7A5E } else { 0xFFE2B0 });
        }
        let sleeve = dark(q, 0.35);
        let hold = keys(t, &[(u, 0.0), (u + 0.25, 1.0), (10.0, 1.0), (10.35, 0.0)]);
        let reach = if last { keys(t, &[(PRESS - 0.55, 0.0), (PRESS - 0.02, 1.0), (SHUT + 0.5, 1.0), (SHUT + 0.9, 0.0)]) } else { 0.0 };
        for k in [-1.0, 1.0] {
            let hold = if k > 0.0 && last { hold * (1.0 - cl(reach * 3.0)) } else { hold };
            if hold > 0.02 {
                let y = mix(b + 92.0, rail, hold);
                f.line_by(cx + k * 19.0, cy + 16.0, cx + k * 13.0, y - 2.0, sleeve, 5.0);
                f.disc(cx + k * 13.0, y, 3.2, GLOVE);
            }
            let wave = ease((t - 10.2) / 0.3);
            if k == d && wave > 0.02 {
                arm(f, cx + k * 19.0, cy + 17.0, cx + k * (25.0 + 3.0 * (t * 11.0 + fi).sin()), mix(b + 92.0, cy + 2.0, wave), q);
            }
        }
        if !last {
            return;
        }
        let (bx, by) = (a + if w.chat { 70.0 } else { 73.0 }, b + if n == 1 { 48.0 } else if w.chat { 20.0 } else { 14.0 });
        let down = t > PRESS && t < PRESS + 0.4;
        f.rect(bx - 6.0, by - 6.0, 12.0, 12.0, INK);
        f.rect(bx - 6.0, by - 6.0, 12.0, 1.0, 0x8A9CBA);
        f.disc(bx, by + if down { 1.0 } else { 0.0 }, if down { 3.0 } else { 4.0 }, if t > 5.9 && t < PRESS && (c * 7.0).floor() % 2.0 == 1.0 { 0xFF8A7A } else { 0xE0403A });
        if t > PRESS && t < PRESS + 0.35 {
            f.ring(bx, by, 5.0 + (t - PRESS) * 24.0, 0xFFB0A0);
        }
        if reach > 0.02 {
            let (px, y) = (mix(cx + 16.0, bx - 1.0, reach), mix(b + 88.0, by + 4.0, reach));
            f.line_by(cx + 19.0, cy + 15.0, px, y, sleeve, 6.0);
            f.line_by(cx + 19.0, cy + 15.0, px, y, light(q, 0.1), 4.0);
            f.disc(px, y - 1.0, 3.0, GLOVE);
        }
    }
}
pub use airlock::{SCENE as AIRLOCK, TALE as AIRLOCK_TALE};

#[cfg(test)]
mod tests {
    use super::super::tale::tests::{no_flicker, same_as_film, sound_and_whole};
    use super::*;
    #[test]
    fn tale_hive_tracker() {
        same_as_film("A1", &TRACKER_TALE);
        sound_and_whole(&TRACKER, &TRACKER_TALE);
        no_flicker(TRACKER.name, &TRACKER_TALE, TRACKER.len);
    }
    #[test]
    fn tale_hive_egg() {
        same_as_film("A3", &EGG_TALE);
        sound_and_whole(&EGG, &EGG_TALE);
        no_flicker(EGG.name, &EGG_TALE, EGG.len);
    }
    #[test]
    fn tale_hive_airlock() {
        same_as_film("A6", &AIRLOCK_TALE);
        sound_and_whole(&AIRLOCK, &AIRLOCK_TALE);
        no_flicker(AIRLOCK.name, &AIRLOCK_TALE, AIRLOCK.len);
    }
}
