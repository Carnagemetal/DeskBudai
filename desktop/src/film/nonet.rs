//! No Internet in the chat box: the same five films as on the bot (deskbot-fw's nonet.rs paints them), over the messages. The
//! leader goes in and is put into the picture; the others watch from where they are. It goes round and round while it waits, and
//! is let go when the internet is back.

use super::*;
use crate::face::nonet::{boxed, Look};
use crate::grp::update::Noise::{Hiss, Sine, Square};

/// How long it can wait at a stretch (the picture goes on by the clock), and how long the way home takes.
const ROOM: f64 = 0.3;
const HOME: f64 = 0.6;
/// A square of the films is two of the box's; so many of those at the top have no room.
const CUT: i32 = 15;
const UP: i32 = 44 - CUT;
/// The clock of one that only shows it being put right starts this far before nought.
pub const BACK: f64 = -1000.0;

const fn film<const N: usize>(id: &'static str, name: &'static str, turns: f64) -> Scene {
    Scene {
        id,
        name,
        when: When::Nonet,
        len: |_| turn::<N>().1 + boxed::rest(N) as f64 + HOME,
        wait: Some((turns, turns + ROOM)),
        read: 1.0,
        tidy: false,
        sounds: sounds::<N>,
        sample: || Said::new("NO INTERNET", "What's online can't be reached for now", &[], false),
        paint: paint::<N>,
        words: |t, cx, g| {
            let a = 1.0 - there::<N>(t, cx);
            g.all_by(|_| (a, 0.0, 0.0));
        },
        actor: actor::<N>,
        top: Some(|t, cx, g| {
            let k = keys(t, &[(0.6, 0.0), (0.9, 1.0), (3.8, 1.0), (4.1, 0.0)]);
            let y = 524.0 - g.notice_tall();
            g.notice(32.0, y, 384.0, k, cx.press(t, 0.0, 0.0));
        }),
        ..USUAL
    }
}
pub const D1: Scene = film::<0>("D1", "Desert Island", 4.6);
pub const D2: Scene = film::<1>("D2", "The Lighthouse", 4.9);
pub const D3: Scene = film::<2>("D3", "Deep Dive", 4.9);
pub const D4: Scene = film::<3>("D4", "The Jungle", 4.25);
pub const D5: Scene = film::<4>("D5", "The Arcade", 4.38);

/// Where it waits.
fn turn<const N: usize>() -> (f64, f64) {
    let a = boxed::turns(N) as f64;
    (a, a + ROOM)
}
fn sounds<const N: usize>(_: &Cx) -> Notes {
    use crate::face::fanfare::{NET, post_parts};
    let from = turn::<N>().1 * 1000.0;
    [0u8, 1].into_iter().flat_map(|part| post_parts(NET + 2 * N as u8 + part).map(move |p| (p.0 as f64 + part as f64 * from, p.1 as f64, p.2 as f64, p.3 as f64, p.4 as f64, [Square, Sine, Hiss][p.5 as usize]))).collect()
}
/// When it began to be put right, if it has, and whether that's all there is of it.
fn begun<const N: usize>(t: f64, cx: &Cx) -> Option<(f64, Option<f64>)> {
    let e = t - turn::<N>().1;
    (e > 0.0).then(|| (e, Some(cx.c - e).filter(|c| *c >= 0.0)))
}
fn there<const N: usize>(t: f64, cx: &Cx) -> f64 {
    let end = turn::<N>().1 + boxed::rest(N) as f64;
    let from = begun::<N>(t, cx).filter(|b| b.1.is_none()).map_or(t, |b| b.0);
    cl((from - 0.05) / 0.45) * (1.0 - cl((t - end) / 0.45))
}
fn moment<const N: usize>(t: f64, cx: &Cx) -> (Vec<u32>, Look, (i32, i32)) {
    let a = turn::<N>().0;
    match begun::<N>(t, cx) {
        Some((e, from)) => boxed::moment(N, 0.0, Some(((e as f32).min(boxed::rest(N)), from.map(|c| c as f32)))),
        None => boxed::moment(N, if t < a { t } else { cx.c.max(a) } as f32, None),
    }
}
fn paint<const N: usize>(t: f64, cx: &Cx, l: &mut Layers) {
    let k = there::<N>(t, cx);
    if k <= 0.0 {
        return;
    }
    let (d, _, (sx, sy)) = moment::<N>(t, cx);
    let side = crate::face::nonet::SIDE;
    let mut s = Px::new(SW, SH);
    for y in CUT / 2..side {
        for x in 0..side {
            let c = d[((y - sy).clamp(0, side - 1) * side + (x - sx).clamp(0, side - 1)) as usize];
            s.rect((x * 2) as f64, (y * 2 + UP) as f64, 2.0, 2.0, c);
        }
    }
    s.clear(0.0, 0.0, SW as f64, 44.0);
    l.b.alpha(k);
    l.b.show(&s, 0.0, 0.0);
    l.b.alpha(1.0);
}
fn actor<'a, const N: usize>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (h, end) = (cx.home, turn::<N>().1 + boxed::rest(N) as f64);
    let (_, l, shake) = moment::<N>(t, cx);
    let from = begun::<N>(t, cx).filter(|b| b.1.is_none()).map_or(t, |b| b.0);
    let k = ease(from / 0.5) * (1.0 - ease((t - end) / HOME));
    // (two squares of the box to one of the film's; a pair of eyes at its own size has them 46 from its middle, 39 tall)
    let q = 2.0 * CP;
    let s = l.gap as f64 * q / 46.0;
    let film = Spot { x: (l.x as f64 + shake.0 as f64) * q, y: (l.y as f64 + shake.1 as f64) * q + UP as f64 * CP, s };
    let mut e = EYES;
    (e.x, e.y) = (l.lx as f64 * q / s * k, l.ly as f64 * q / s * k);
    e.open = mix(1.0, l.open as f64, k);
    e.w = mix(1.0, l.w as f64 / 2.0 * q / (26.0 * s), k);
    e.h = mix(1.0, l.h as f64 / 2.0 * q / (39.0 * s), k);
    e.joy = l.happy as f64 * k;
    Actor::at(Spot { x: mix(h.x, film.x, k), y: mix(h.y, film.y, k), s: mix(h.s, film.s, k) }, e, Whose::Lead)
}
