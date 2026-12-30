//! Fresh Page: a new chat. A page of a sketchbook slides up over the messages, which turn into ink on it, and it's turned over.
//! The leader takes a pencil and draws a little Companion, which waves and jumps off the page. One of the others turns the page,
//! one paints, and the rest scribble along.
//!
//! At the end: what this, the next four and the other callers at the door share.

use super::t01::{SKIN, cut, field_row, tune, upto};
use super::*;
use super::bits::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::rgb;
use std::sync::OnceLock;

const PAGE: C = 0xF3ECD9;
const INK: C = 0x34324A;
/// Which way the page folds over.
const FOLD: (f64, f64) = (0.6, 0.8);

pub const SCENE: Scene = Scene {
    id: "T17",
    name: "Fresh Page",
    when: When::New,
    len: |_| 8.9,
    sounds: |_| {
        let mut l = vec![(150.0, 700.0, 900.0, 50.0, 0.12, Square), (500.0, 900.0, 300.0, 700.0, 0.06, Hiss), (1950.0, 400.0, 900.0, 300.0, 0.08, Hiss), (2550.0, 300.0, 1500.0, 650.0, 0.16, Hiss)];
        l.extend(doodle().iter().map(|s| (s.from * 1000.0, 2600.0, 2100.0, (s.till - s.from) * 1000.0, 0.05, Hiss)));
        l.extend(tune(5.6, &[784.0, 988.0, 1175.0], 0.09, 110.0, Square));
        l.extend([(6700.0, 400.0, 900.0, 200.0, 0.09, Square), (6950.0, 900.0, 300.0, 700.0, 0.07, Hiss)]);
        l.extend(bing(7.8));
        l
    },
    paint,
    words,
    actor,
    team: Some(team),
    ..USUAL
};

// ------------------------------------------------------------------------------ the doodle ---

/// A line of the drawing, and when the pencil draws it. `leaps`: it's part of the little Companion, not of the ground.
struct Stroke {
    from: f64,
    till: f64,
    line: Vec<(f64, f64)>,
    leaps: bool,
}
/// The lines in the order they're drawn: the box, its eyes, its legs, an arm, and the ground.
fn doodle() -> &'static [Stroke] {
    static ALL: OnceLock<Vec<Stroke>> = OnceLock::new();
    ALL.get_or_init(|| {
        let eye = |x: f64| (0..=20).map(|i| (i as f64 / 20.0 * TAU).sin_cos()).map(|(s, c)| (x + c * 7.0, 216.0 + s * 12.0)).collect();
        let shell = (0..=40).map(|i| {
            let n = i as f64;
            let (s, c) = (n / 40.0 * TAU - 2.3).sin_cos();
            let k = (c.abs().powi(5) + s.abs().powi(5)).powf(-0.2);
            (200.0 + c * 46.0 * k * 0.9 + 1.2 * (n * 1.7).sin(), 222.0 + s * 46.0 * k * 0.9 + 1.2 * (n * 2.3).cos())
        });
        let ground = (0..9).map(|i| (128.0 + i as f64 * 22.0, if i % 2 == 0 { 350.0 } else { 344.0 }));
        let l: [(f64, f64, Vec<(f64, f64)>, bool); 7] = [
            (3.65, 4.3, shell.collect(), true),
            (4.38, 4.55, eye(184.0), true),
            (4.62, 4.79, eye(216.0), true),
            (4.87, 5.0, vec![(178.0, 268.0), (174.0, 284.0), (164.0, 286.0)], true),
            (5.04, 5.17, vec![(222.0, 268.0), (226.0, 284.0), (236.0, 286.0)], true),
            (5.25, 5.4, vec![(154.0, 232.0), (142.0, 242.0), (134.0, 238.0)], true),
            (5.72, 6.05, ground.collect(), false),
        ];
        l.into_iter().map(|(from, till, line, leaps)| Stroke { from, till, line, leaps }).collect()
    })
}
/// The place `k` of the way along a line.
fn along(l: &[(f64, f64)], k: f64) -> (f64, f64) {
    let n = (l.len() - 1) as f64 * cl(k);
    let i = (n as usize).min(l.len() - 2);
    (mix(l[i].0, l[i + 1].0, n - i as f64), mix(l[i].1, l[i + 1].1, n - i as f64))
}
/// Where the pencil's tip is.
fn tip(t: f64) -> (f64, f64) {
    let l = doodle();
    let mut at = l[0].line[0];
    for (i, s) in l.iter().enumerate() {
        if t < s.from {
            return if i == 0 { at } else { along(&[at, s.line[0]], ease((t - l[i - 1].till) / (s.from - l[i - 1].till))) };
        }
        if t <= s.till {
            return along(&s.line, (t - s.from) / (s.till - s.from));
        }
        at = s.line[s.line.len() - 1];
    }
    at
}
/// The same, smoothed: where whoever holds it is.
fn hand_way(t: f64) -> (f64, f64) {
    let (mut x, mut y, mut sum) = (0.0, 0.0, 0.0);
    for i in 0..15 {
        let d = -0.42 + i as f64 * 0.06;
        let (g, p) = ((-(d / 0.24f64).powi(2)).exp(), tip(t + d));
        (x, y, sum) = (x + p.0 * g, y + p.1 * g, sum + g);
    }
    (x / sum, y / sum)
}
/// How far up the little one has jumped.
fn leap(t: f64) -> f64 {
    if t > 6.85 { -560.0 * ease((t - 6.95) / 0.75) + 20.0 * hill(t, 6.7, 6.95) } else { 0.0 }
}

// -------------------------------------------------------------------------------- the page ---

/// How far down the page's top edge is, coming up; then that of the plain chat that comes up over it; and how far it's turned.
fn page_top(t: f64) -> f64 {
    keys(t, &[(0.5, 532.0), (1.25, 120.0)])
}
fn chat_top(t: f64) -> f64 {
    keys(t, &[(7.0, 532.0), (7.75, 120.0)])
}
fn folded(t: f64) -> f64 {
    keys(t, &[(1.95, 0.0), (2.2, 20.0), (2.55, 16.0), (3.35, 236.0)])
}
fn page() -> std::rc::Rc<Pic> {
    pic("t17 page", 160, 150, (0.0, 0.0), |x| {
        x.rect(0.0, 0.0, 160.0, 150.0, PAGE);
        for j in 0..150 {
            for i in 0..160 {
                let (a, b) = (i as f64, j as f64);
                if rnd(a * 3.1 + b * 17.7) > 0.93 {
                    x.dot(a, b, if rnd(a + b * 9.0) > 0.5 { 0xE6DCC2 } else { 0xFBF7EB });
                }
            }
        }
        for j in (10..150).step_by(9) {
            for i in (5..160).step_by(9) {
                x.dot(i as f64, j as f64, 0xCFC6AE);
            }
        }
    })
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let (top, off, p) = (page_top(t) / CP, chat_top(t) / CP, folded(t));
    if top >= 189.0 || t > 7.8 {
        return;
    }
    l.b.stamp(&page(), 0.0, 42.0);
    l.b.clear(0.0, 0.0, 160.0, top);
    if off < 189.0 {
        l.b.clear(0.0, off, 160.0, 190.0);
    }
    for i in 0..160 {
        let (x, w) = (i as f64, r(1.6 * (i as f64 * 0.35 + t * 6.0).sin()));
        if top > 44.5 {
            l.b.rect(x, top + w - 2.0, 1.0, 3.0, if i % 3 > 0 { 0xFFFFFF } else { 0xD9CFB4 });
        }
        if off < 189.0 {
            l.b.rect(x, off + w - 2.0, 1.0, 3.0, if i % 3 > 0 { PURPLE } else { 0x8F74FF });
        }
    }
    if p > 0.5 && p < 230.0 {
        turning(l, p);
    }
    let rings = if t < 7.3 { ease((t - 1.1) / 0.3) } else { 1.0 - ease((t - 7.5) / 0.25) };
    for i in (6..160).step_by(10).filter(|_| rings > 0.0) {
        l.m.rect(i as f64 - 1.0, 44.0, 4.0, 2.0, 0x8A8268);
        for j in upto(7.0 * rings) {
            l.m.rect(i as f64, 38.0 + j, 2.0, 1.0, if j < 2.0 { 0x8A90A6 } else if j < 5.0 { 0xF2F5FA } else { 0x6B7088 });
        }
    }
    // (crumbs of the pencil)
    if t > 3.6 && t < 6.05 {
        let q = tip(t);
        for i in 0..5 {
            let v = (t * 3.0 + i as f64 / 5.0) % 1.0;
            l.m.dot(q.0 / CP + (rnd(i as f64) - 0.5) * 8.0, q.1 / CP + v * 7.0, 0x8A8474);
        }
    }
    l.b.clear(0.0, 0.0, 160.0, 44.0);
    l.b.clear(0.0, 189.0, 160.0, 30.0);
    l.m.clear(0.0, 0.0, 160.0, 38.0);
    l.m.clear(0.0, 189.0, 160.0, 30.0);
}
/// The page as it folds over from the bottom right corner, `p` of it: what's past the fold shows its back.
fn turning(l: &mut Layers, p: f64) {
    for j in 44..189 {
        for i in 0..160 {
            let (x, y) = (i as f64, j as f64);
            let s = (160.0 - x) * FOLD.0 + (189.0 - y) * FOLD.1;
            if s < p {
                // (its shadow on the next one)
                if s > p - 9.0 && (bay(i, j) + 0.5) / 16.0 < (s - p + 9.0) / 11.0 {
                    l.b.dot(x, y, 0xB9AE92);
                }
                continue;
            }
            if s > 2.0 * p + 5.0 {
                continue;
            }
            let v = s - p;
            let (a, b) = (x + 2.0 * v * FOLD.0, y + 2.0 * v * FOLD.1);
            if a >= 160.0 || b >= 189.0 {
                if a < 166.0 && b < 195.0 && (i + j) % 2 > 0 {
                    l.m.dot(x, y, 0x6D654F);
                }
                continue;
            }
            let q = v / p.max(30.0) * 3.0 + (bay(i, j) / 16.0 - 0.5) * 0.5;
            l.m.dot(x, y, if v < 1.5 { 0xFFFDF6 } else if q < 0.35 { 0xC9BD9F } else if q < 0.9 { 0xDDD2B8 } else if q < 2.2 { 0xEDE5D0 } else { 0xE2D8BF });
        }
    }
}
/// What `draw` draws on plain `back`, in ink on the page: only where `on` says so (across and down, in the box's units), and
/// `strong` times as dark, but for what's fainter than `faint`.
fn inked(g: &mut G, back: C, (faint, strong): (f64, f64), on: impl Fn(f64, f64) -> bool, draw: impl FnOnce(&mut G)) {
    let was = g.p.pm.clone();
    let w = was.width() as usize;
    g.with(|g| {
        g.rect(-9.0, TOP - 4.0, CW + 18.0, FOOT - TOP + 8.0, back);
        draw(g);
    });
    let (at, cut) = (g.p.at, g.p.clip);
    let (own, ink) = (rgb(back), rgb(INK));
    let (own, ink) = ([own.0, own.1, own.2], [ink.0, ink.1, ink.2]);
    let data = g.p.pm.data_mut();
    for y in cut[1].max(0)..cut[3].min(was.height() as i32) {
        for x in cut[0].max(0)..cut[2].min(w as i32) {
            let i = (y as usize * w + x as usize) * 4;
            let there = on(((x as f32 + 0.5 - at.tx) / at.sx) as f64, ((y as f32 + 0.5 - at.ty) / at.sy) as f64);
            let light: [u8; 3] = std::array::from_fn(|n| data[i + n].saturating_sub(own[n]));
            let (most, least) = (light[0].max(light[1]).max(light[2]), light[0].min(light[1]).min(light[2]));
            // (what's dark grey is hardly there, and what has a colour is purple)
            let k = if there { cl((most as f64 - faint) * strong / 255.0) } else { 0.0 };
            let ink = if most - least > 70 { [0x54, 0x38, 0xD9] } else { ink };
            for n in 0..3 {
                data[i + n] = mix(was.data()[i + n] as f64, ink[n] as f64, k).round() as u8;
            }
        }
    }
}
fn words(t: f64, cx: &Cx, g: &mut G) {
    let (top, p, off) = (page_top(t), folded(t), chat_top(t));
    if top > TOP {
        g.with(|g| {
            g.only(-9.0, TOP, CW + 18.0, top - TOP);
            g.all();
        });
    }
    if p < 230.0 && top < FOOT {
        inked(g, BLACK, (32.0, 1.25), |x, y| y > top && (CW - x) * FOLD.0 + (FOOT - y) * FOLD.1 > p * CP, |g| g.all());
    }
    if t > 5.6 && off > TOP {
        let far = mix(150.0, 300.0, (t - 5.6) / 0.5);
        inked(g, PAPER, (0.0, 2.2), |x, y| x < far && y < off, |g| g.empty(1.0));
    }
    if t > 3.6 {
        g.with(|g| {
            g.only(-9.0, TOP, CW + 18.0, (off - TOP).max(0.0));
            drawing(t, cx, g);
        });
    }
    if off < FOOT {
        ask(g, 1.0, off);
    }
}
/// The little Companion and the ground, as far as they're drawn. It blinks, waves and hops, and jumps off the page.
fn drawing(t: f64, cx: &Cx, g: &mut G) {
    let wave = if t > 5.6 { 0.5 * (t * 13.0).sin() * keys(t, &[(5.55, 0.0), (5.75, 1.0), (7.4, 1.0)]) } else { 0.0 };
    let open = if t > 5.55 { 1.0 - 0.9 * (bump(t, 5.6, 5.8) + bump(t, 6.3, 6.5)) } else { 1.0 };
    let up = leap(t) - 9.0 * hill(t, 5.55, 5.85);
    for (i, s) in doodle().iter().enumerate() {
        let k = (t - s.from) / (s.till - s.from);
        if k <= 0.0 {
            continue;
        }
        let n = s.line.len() - 1;
        let mut l = s.line[..=((n as f64 * k) as usize).min(n)].to_vec();
        if k < 1.0 {
            l.push(along(&s.line, k));
        }
        g.with(|g| {
            if s.leaps {
                g.shift(0.0, up);
            }
            let eye = i == 1 || i == 2;
            if eye {
                g.shift(0.0, 216.0 * (1.0 - open));
                g.scale(1.0, open);
            }
            // (painted in by the one with the paints)
            let paint = keys(t, &[(5.0, 0.0), (5.35, 1.0)]);
            if i == 0 && cx.others() > 1 && paint > 0.0 {
                g.with(|g| {
                    g.alpha(0.75 * paint);
                    g.poly(&s.line, 0xF2B45E);
                });
            }
            if eye && k >= 1.0 {
                g.poly(&l, INK);
            }
            g.line(&l, INK, 2.6);
        });
    }
    let arm = keys(t, &[(5.38, 0.0), (5.52, 1.0)]);
    if arm > 0.0 {
        g.with(|g| {
            g.shift(246.0, 232.0 + up);
            g.turn(-0.7 * arm + wave);
            g.line(&[(0.0, 0.0), (26.0, 0.0)], INK, 2.6);
        });
    }
}

// ------------------------------------------------------------------------------- everybody ---

fn beret(x: &mut Px, c: C) {
    let t = tones(c);
    x.oval(77.0, 62.0, 21.0, 9.0, t[0]);
    x.oval(77.0, 61.0, 20.0, 8.4, t[1]);
    x.oval(75.0, 60.0, 18.0, 7.0, c);
    x.oval(70.0, 57.0, 10.0, 3.4, t[3]);
    x.rect(64.0, 54.0, 6.0, 1.0, t[4]);
    x.rect(76.0, 50.0, 2.0, 4.0, t[1]);
    x.rect(64.0, 67.0, 32.0, 2.0, t[0]);
}
/// A pencil with its tip here, pointing down to the left.
fn pencil(x: &mut Px, px: f64, y: f64, c: C, s: f64) {
    for i in 0..30 {
        let n = i as f64;
        let (a, b) = (px + n * 0.8 * s, y - n * 0.72);
        if i < 4 {
            x.rect(a, b, 1.0 + n / 2.0, 1.0 + n / 2.0, if i < 2 { INK } else { 0xF1D3A0 });
        } else {
            x.rect(a - 1.0, b - 1.0, 4.0, 4.0, if i > 26 { 0xF08CA0 } else if i > 23 { 0xC6CDE0 } else { c });
            x.rect(a - 1.0, b - 1.0, 1.0, 2.0, if i > 23 { 0xFFFFFF } else { light(c, 0.5) });
        }
    }
}
fn paints(x: &mut Px, dab: f64) {
    x.oval(54.0, 106.0, 17.0, 10.0, 0x5A3A20);
    x.oval(54.0, 105.0, 16.0, 9.0, 0xC98A4B);
    for (c, a, b) in [(0xE84A4A, 44.0, 101.0), (0xF2B45E, 54.0, 99.0), (0x4C86EA, 63.0, 103.0), (0x5CC07A, 46.0, 108.0), (0xFFFFFF, 57.0, 109.0)] {
        x.oval(a, b, 3.0, 2.0, c);
    }
    x.line_by(92.0, 106.0, 106.0, 92.0 - 14.0 * dab, 0x7A4E28, 3.0);
    x.disc(107.0, 90.0 - 14.0 * dab, 3.0, 0xF2B45E);
    hand(x, 93.0, 106.0, SKIN);
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, at) = (EYES, hand_way(t));
    let k = keys(t, &[(0.55, 0.0), (1.45, 1.0), (7.05, 1.0), (8.1, 0.0)]);
    let draws = keys(t, &[(2.75, 0.0), (3.6, 1.0), (6.15, 1.0), (6.6, 0.0)]);
    let pull = keys(t, &[(1.95, 0.0), (2.2, 1.0), (2.55, 0.6), (2.95, 3.2), (3.3, 3.2), (3.6, 0.0)]);
    let done = keys(t, &[(6.15, 0.0), (6.6, 1.0)]);
    let x = mix(mix(392.0, at.0 + 88.0, draws) - 14.0 * pull, keys(t, &[(6.0, 392.0), (6.6, 352.0)]), done);
    let y = mix(mix(440.0, at.1 + 64.0, draws) - 12.0 * pull, 390.0, done);
    see(&mut e, (x, y), at, draws * 0.7);
    if t > 5.5 {
        see(&mut e, (x, y), (200.0, 230.0), keys(t, &[(6.1, 0.0), (6.4, 1.0), (7.0, 1.0), (7.2, 0.0)]));
    }
    gasp(&mut e, bump(t, 6.2, 6.6));
    e.lid = 0.25 * keys(t, &[(1.9, 0.0), (2.0, 1.0), (3.2, 1.0), (3.3, 0.0)]) + 0.18 * draws;
    e.blink(t, 1.7);
    e.joyful(t, 6.6, 8.0, 8.0);
    let w = clad(t, 1.0, 7.1, 0);
    let mut a = Actor::at(cx.go(k, x, y, 0.6, 0.0), e, Whose::Lead);
    a.under = Some(Box::new(move |x| shade(x, &e, w, DUSKY)));
    a.over = Some(Box::new(move |p| {
        don(p, &e, w, |x| beret(x, 0xD8434E));
        if t > 1.95 && t < 2.9 {
            hand(p, 58.0, 104.0, SKIN);
            hand(p, 66.0, 110.0, SKIN);
        }
        let has = clad(t, 3.3, 6.3, 0);
        if has > 0.0 {
            thinned(p, has, |p| {
                let q = tip(t);
                let (a, b) = ((q.0 - x) / (SQ * 0.6) + 80.0, (q.1 - y) / (SQ * 0.6) + 80.0);
                pencil(p, a, b, 0xF5B53A, 1.0);
                hand(p, a + 11.0, b - 8.0, SKIN);
            });
        }
    }));
    a
}
/// One turns the page with the leader, one has the paints, and the rest scribble on the shelf.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let out = match i {
            0 => Some(Out { x: keys(t, &[(2.45, 352.0), (3.3, 40.0)]), y: keys(t, &[(2.45, 484.0), (3.3, 170.0)]), s: 0.36, from: 0.95, till: 6.5, long: 1.25, right: true }),
            1 => Some(Out { x: 78.0, y: 430.0, s: 0.42, from: 3.3, till: 6.4, long: 1.25, right: true }),
            _ => None,
        };
        let k = out.map_or(0.0, |o| o.send(q, cx, i, t));
        match i {
            0 => {
                if t > 2.0 && t < 2.6 {
                    q.e.roll += 0.07 * (t * 30.0).sin();
                }
                q.e.joyful(t, 3.3, 4.0, 6.0);
            }
            1 => {
                see(&mut q.e, (q.x, q.y), (200.0, 230.0), k);
                q.e.joyful(t, 5.5, 6.4, 8.0);
            }
            _ => {
                q.e.y += 2.0 * (t * 20.0 + n).sin() * keys(t, &[(2.6, 0.0), (2.8, 1.0), (3.3, 1.0), (3.4, 0.0)]);
                q.e.joyful(t, 5.6, 6.8, 6.0);
            }
        }
        let look = Clad { on: 0.8, off: 6.9, face: Some(DUSKY) };
        look.wear(q, i, t, out, move |x| beret(x, c), move |x| match i {
            0 => {
                if t < 3.3 {
                    hand(x, 62.0, 100.0, SKIN);
                    hand(x, 98.0, 100.0, SKIN);
                }
            }
            1 => paints(x, keys(t, &[(4.9, 0.0), (5.05, 1.0), (5.3, 0.2), (5.45, 1.0), (5.7, 0.0)])),
            _ => {
                pencil(x, 92.0, 108.0 + 2.4 * (t * 9.0 + n * 2.0).sin(), c, 0.55);
                for j in (0..3).map(f64::from).filter(|_| t > 3.5 && t < 6.0) {
                    x.rect(90.0 + j * 3.0, 104.0 + (t * 1.3 + j / 3.0) % 1.0 * 10.0, 2.0, 1.0, 0xF1D3A0);
                }
            }
        });
    }
}

// ------------------------------------------------------------ what several of these share ---

/// The dark behind somebody's eyes when they're out in a bright place.
pub(super) const DUSKY: C = 0x171326;

/// On from `a`, off again from `b`, one after another.
pub(super) fn clad(t: f64, a: f64, b: f64, i: usize) -> f64 {
    let i = i as f64;
    keys(t, &[(a + i * 0.06, 0.0), (a + 0.34 + i * 0.06, 1.0), (b + i * 0.05, 1.0), (b + 0.34 + i * 0.05, 0.0)])
}
/// A dark round face behind the eyes, `w` of it there.
pub(super) fn shade(x: &mut Px, e: &Pair, w: f64, c: C) {
    don_from(x, e, w, 0.0, |x| {
        x.oval(80.0, 80.0, 26.0, 16.0, c);
        x.oval(80.0, 77.0, 26.0, 14.0, c);
    });
}
pub(super) fn hand(x: &mut Px, px: f64, y: f64, c: C) {
    x.rect(px - 2.0, y - 2.0, 5.0, 5.0, c);
    x.rect(px - 2.0, y - 2.0, 5.0, 1.0, light(c, 0.45));
    x.rect(px + 2.0, y - 1.0, 1.0, 4.0, dark(c, 0.3));
}
/// Somebody at `from` looks at `to`, this much.
pub(super) fn see(e: &mut Pair, from: (f64, f64), to: (f64, f64), k: f64) {
    e.x += k * 19.0 * ((to.0 - from.0) / 120.0).tanh();
    e.y += k * 13.0 * ((to.1 - from.1) / 120.0).tanh();
}
/// Wide-eyed.
pub(super) fn gasp(e: &mut Pair, k: f64) {
    e.size *= 1.0 + 0.14 * k;
    e.y -= 5.0 * k;
}
/// A plate of one colour, with its nought on a whole square.
pub(super) fn plate(x: &mut Px, px: f64, y: f64, l: &[(f64, f64)], c: C) {
    x.plate(r(px), r(y), l, &tones(c));
}
pub(super) fn block(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C) {
    plate(x, px, y, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)], c);
}
/// Boards, `n` squares deep, with their grain.
pub(super) fn wood(x: &mut Px, px: f64, y: f64, w: f64, h: f64, c: C, n: f64) {
    let (d, l) = (dark(c, 0.28), light(c, 0.14));
    x.rect(px, y, w, h, c);
    for j in upto(h / n).map(|j| j * n) {
        x.rect(px, y + j, w, 1.0, d);
        x.rect(px, y + j + 1.0, w, 1.0, l);
        for i in upto(w / 14.0) {
            let (a, long) = (rnd(i * 7.0 + j * 3.0 + px) * w, 6.0 + rnd(i + j) * 16.0);
            x.rect(px + a, y + j + 3.0 + r(rnd(i * 3.0 + j) * (n - 5.0)), long.min(w - a), 1.0, if rnd(i + j * 5.0) > 0.5 { d } else { l });
        }
        x.rect(px + rnd(j + 5.0) * w, y + j, 1.0, n, d);
    }
}

/// A place in the chat for one of the others: when it sets off, when it goes back, and how long either takes. `right`: round by
/// the right-hand side, not straight down.
#[derive(Clone, Copy)]
pub(super) struct Out {
    pub x: f64,
    pub y: f64,
    pub s: f64,
    pub from: f64,
    pub till: f64,
    pub long: f64,
    pub right: bool,
}
impl Out {
    /// Puts it where it is on its way. Gives how far that is, 0 to 1.
    pub fn send(&self, q: &mut Actor, cx: &Cx, i: usize, t: f64) -> f64 {
        let k = keys(t, &[(self.from, 0.0), (self.from + self.long, 1.0), (self.till, 1.0), (self.till + self.long, 0.0)]);
        let h = cx.seats[i];
        if self.right {
            let way = |p: f64, u: f64, v: f64, z: f64| (1.0 - k).powi(3) * p + 3.0 * (1.0 - k).powi(2) * k * u + 3.0 * (1.0 - k) * k * k * v + k.powi(3) * z;
            (q.x, q.y) = (way(h.x, mix(h.x, 430.0, 0.6), 490.0, self.x), way(h.y, 120.0, 410.0, self.y));
        } else {
            (q.x, q.y) = (mix(h.x, self.x, ease((k - 0.05) / 0.7)), h.y + 60.0 * ease(k / 0.35) + (self.y - h.y - 60.0) * ease((k - 0.35) / 0.65));
        }
        q.s = mix(h.s, self.s, k);
        q.e.x *= 1.0 - k;
        q.e.y *= 1.0 - k;
        k
    }
}
/// How the others are dressed: when their clothes come on and go, and the dark behind their eyes, if there's any.
#[derive(Clone, Copy)]
pub(super) struct Clad {
    pub on: f64,
    pub off: f64,
    pub face: Option<C>,
}
impl Clad {
    /// Puts on a hat, and gives them `has` to hold. Nobody out in the chat reaches down over the text box.
    pub fn wear<'a>(&self, q: &mut Actor<'a>, i: usize, t: f64, out: Option<Out>, hat: impl Fn(&mut Px) + 'a, has: impl Fn(&mut Px) + 'a) {
        let w = clad(t, self.on, self.off, i);
        let w2 = out.map_or(w, |o| clad(t, self.on.max(o.from + 0.75), self.off.min(o.till - 0.2), 0));
        let (e, row) = (q.e, out.map(|_| field_row(q.y, q.s)));
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, &hat);
            if w2 > 0.0 {
                thinned(x, w2, &has);
            }
            if let Some(row) = row {
                cut(x, row);
            }
        }));
        if let Some(c) = self.face {
            q.under = Some(Box::new(move |x| shade(x, &e, if row.is_some() { w2 } else { w }, c)));
        }
    }
}
/// What an empty chat says, this much of it, over whatever is still there: only its letters, and only from `top` down.
pub(super) fn ask(g: &mut G, a: f64, top: f64) {
    if a <= 0.0 {
        return;
    }
    let was = g.p.pm.clone();
    g.empty(1.0);
    let (at, cut, w, paper) = (g.p.at, g.p.clip, was.width() as usize, rgb(PAPER));
    let paper = [paper.0, paper.1, paper.2];
    let data = g.p.pm.data_mut();
    for y in cut[1].max(0)..cut[3].min(was.height() as i32) {
        let seen = f64::from((y as f32 + 0.5 - at.ty) / at.sy) >= top;
        for i in (cut[0].max(0) as usize..(cut[2].max(0) as usize).min(w)).map(|x| (y as usize * w + x) * 4) {
            for n in 0..3 {
                let more = if seen { data[i + n].saturating_sub(paper[n]) as f64 * a.min(1.0) } else { 0.0 };
                data[i + n] = (was.data()[i + n] as f64 + more).min(255.0) as u8;
            }
        }
    }
}
