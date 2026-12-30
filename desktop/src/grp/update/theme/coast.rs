//! Coast Road: an open-top car seen from behind, and the road ahead. On its own it drives through a new place at every quarter,
//! home for the sunset; a group sets off together, and at every step one takes its own road, till they race for one finish.
//!
//! While it waits for the update the car drives on: the road, and what's beside it, go by `far_on` further than the story has
//! them. Signs and finish lines have their place in the story. So it waits where none is on the road yet.

use super::kit::*;
use super::gear::plain_box;
use super::super::pen::{C, PURE, WHITE};
use super::super::{Beat, Noise::*, Scene, along, row};
use super::wander::{filling, shrunk};
use super::{EYES, Film, Notes, Now, Pair, put, show, still, tune};
use std::rc::Rc;
use std::sync::LazyLock;

/// The horizon.
const HZ: f64 = 32.0;
/// The lights go green.
const GO: f64 = 1.35;
/// How fast it usually goes, in the road's own lengths a second.
const FAST: f64 = 88.0;
const INK: C = 0x23232F;
const SUN: C = 0xFFE08A;
const PLUM: C = 0x3A2A78;
const PAPER: [C; 4] = [0xFF7AB0, 0x4FE0F0, 0xFFD94A, PURE];

#[derive(Clone, Copy, PartialEq)]
enum Far {
    Sea,
    Mesa,
    Peaks,
    City,
    Hills,
    Dunes,
}
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Palm,
    Brolly,
    Cactus,
    Rock,
    Pine,
    Cabin,
    Tower,
    Lamp,
    Mill,
    Tree,
    Cherry,
}
/// Somewhere to drive through: its sky, the ground left and right, the road and its edges (each in two stripes), what stands
/// beside it, and what's on the horizon.
#[derive(Clone, Copy, PartialEq)]
struct Place {
    sky: [C; 5],
    left: [C; 2],
    right: [C; 2],
    road: [C; 2],
    edge: [C; 2],
    by: [Side; 3],
    far: Far,
}
const BEACH: Place = Place {
    sky: [0x2F8FE0, 0x4FA8EA, 0x78C0F0, 0xA6D8F6, 0xD6EEF8], left: [0x2F9AD0, 0x3AA6DA], right: [0xF0D8A0, 0xE6CA8C],
    road: [0x7A7E8E, 0x727686], edge: [0xE8503C, PURE], by: [Side::Palm, Side::Palm, Side::Brolly], far: Far::Sea,
};
const CANYON: Place = Place {
    sky: [0x4A7AC8, 0x7E9ED6, 0xE0B49A, 0xF2C48E, 0xFFDFA8], left: [0xD88A4E, 0xCC7E44], right: [0xD88A4E, 0xCC7E44],
    road: [0x8A7468, 0x806A5E], edge: [0xB8542F, 0xF1DDB0], by: [Side::Cactus, Side::Rock, Side::Rock], far: Far::Mesa,
};
const ALPS: Place = Place {
    sky: [0x5A8AC8, 0x7CA6D8, 0xA4C4E6, 0xCADEF2, 0xEAF4FC], left: [0xEAF2FA, 0xD8E6F4], right: [0xEAF2FA, 0xD8E6F4],
    road: [0x6E7688, 0x666E80], edge: [0x3A6CB5, PURE], by: [Side::Pine, Side::Pine, Side::Cabin], far: Far::Peaks,
};
const CITY: Place = Place {
    sky: [0x120C2E, 0x1C1244, 0x34195E, 0x5C2478, 0xA03A8A], left: [0x1A1436, 0x211A44], right: [0x1A1436, 0x211A44],
    road: [0x2A2648, 0x25213F], edge: [0x4FE0F0, 0xFF5AC0], by: [Side::Tower, Side::Lamp, Side::Tower], far: Far::City,
};
const FIELDS: Place = Place {
    sky: [0x4A9AD8, 0x74B4E4, 0xA6D0EC, 0xF0DCC0, 0xFFE8B8], left: [0x9A6AC8, 0x7FB85A], right: [0x7FB85A, 0xE8B84A],
    road: [0x8E8478, 0x847A6E], edge: [0xF1DDB0, WOOD], by: [Side::Mill, Side::Tree, Side::Tree], far: Far::Hills,
};
const FOREST: Place = Place {
    sky: [0x3A7A8A, 0x5A9A9E, 0x86B8AE, 0xB4D4BE, 0xE0EACA], left: [0x2E6E44, 0x286240], right: [0x2E6E44, 0x286240],
    road: [0x6E7470, 0x666C68], edge: [0x8A5A34, 0xF1E2C4], by: [Side::Pine, Side::Tree, Side::Pine], far: Far::Hills,
};
const DUNES: Place = Place {
    sky: [0xD8703A, 0xE8904A, 0xF4B060, 0xFACC80, 0xFFE8B0], left: [0xE8B868, 0xDEAC5A], right: [0xE8B868, 0xDEAC5A],
    road: [0x9A8468, 0x907A60], edge: [0xC9543A, 0xFFF1C8], by: [Side::Cactus, Side::Rock, Side::Palm], far: Far::Dunes,
};
const BLOSSOM: Place = Place {
    sky: [0x7FA8E0, 0xA0BCE8, 0xC6D0F0, 0xF0D4E8, 0xFFE4EE], left: [0x8AC078, 0x7EB46C], right: [0x8AC078, 0x7EB46C],
    road: [0x8A8494, 0x827C8C], edge: [0xE0609A, PURE], by: [Side::Cherry, Side::Cherry, Side::Lamp], far: Far::Peaks,
};
const HARBOUR: Place = Place {
    sky: [0x4A7A9A, 0x6A98B0, 0x92B6C6, 0xBCD2D8, 0xE4ECE8], left: [0x2F7A9A, 0x3A86A6], right: [0xA89A84, 0x9E907A],
    road: [0x6A6E78, 0x626670], edge: [0x2F5A8A, PURE], by: [Side::Cabin, Side::Lamp, Side::Cabin], far: Far::Sea,
};
const DUSK: Place = Place {
    sky: [PLUM, 0x6E3A8E, 0xB84A7E, 0xF0785A, 0xFFB85A], left: [0x4A4A9A, 0x5656AA], right: [0xD89A6A, 0xCC8C5E],
    road: [0x6A5A78, 0x625270], edge: [0xFFD94A, PURE], by: [Side::Palm; 3], far: Far::Sea,
};
const WOOD: C = 0x7A5230;

/// One place going over into the next.
fn between(a: &Place, b: &Place, k: f64) -> Place {
    if k <= 0.0 {
        return *a;
    }
    if k >= 1.0 {
        return *b;
    }
    let two = |a: [C; 2], b: [C; 2]| [blend(a[0], b[0], k), blend(a[1], b[1], k)];
    let mut sky = a.sky;
    sky.iter_mut().zip(b.sky).for_each(|(a, b)| *a = blend(*a, b, k));
    Place { sky, left: two(a.left, b.left), right: two(a.right, b.right), road: two(a.road, b.road), edge: two(a.edge, b.edge), by: b.by, far: if k < 0.5 { a.far } else { b.far } }
}

// ---- the road: `d` is how many squares below the horizon, and so how near; `s` how big things are there

/// How far a bend has the road's middle to the side.
fn aside(d: f64, bend: f64) -> f64 {
    bend * (1.0 - d / 48.0).max(0.0).powi(2) * 30.0
}
fn half(d: f64) -> f64 {
    1.2 + d * 0.86
}
/// How far it has gone at `t`, summed up in steps: 60 a second, as in the film.
fn sum_up(fast: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut l = vec![0.0];
    let mut to = 0.0;
    for i in 1..=960 {
        to += fast(i as f64 / 60.0) / 60.0;
        l.push(to);
    }
    l
}
fn gone(l: &[f64], t: f64) -> f64 {
    let q = (t * 60.0).clamp(0.0, 958.9);
    let i = q as usize;
    mix(l[i], l[i + 1], q - i as f64)
}
/// How much further the road has gone by than the story has it: while it waits, it goes on at its usual speed.
fn far_on(n: &Now) -> f64 {
    (n.c - n.t).max(0.0) * FAST
}
/// Its speed: away from the lights, faster from `boost`, and it brakes at the `goal`.
fn speed(t: f64, boost: f64, goal: f64) -> f64 {
    if t < GO {
        0.0
    } else if t < goal {
        FAST * ((t - GO) / 0.8).min(1.0) + 24.0 * cl((t - boost) / 0.5)
    } else {
        (112.0 * (1.0 - (t - goal) / 1.3)).max(0.0)
    }
}

/// Something at the road.
enum What {
    /// beside it: what, which side (-1 or 1), how far out, and a number that makes it look different from the next
    Beside(Side, f64, f64, f64),
    /// over it, with a word on it
    Arch(&'static str, C),
    /// an arrow over it, to the left (-1) or right
    Arrow(f64, C),
    /// a van, in the left or right lane
    Van(f64, C),
}
/// What stands beside the road between here and the horizon, with how far away it is. `here`: how far the car has gone. `at`:
/// which place it is, that far on from here.
fn beside(l: &mut Vec<(f64, What)>, here: f64, seed: f64, at: impl Fn(f64) -> &'static Place) {
    let first = ((here - 20.0) / 13.0).floor().max(0.0) as i64;
    for i in first..first + 9 {
        let n = i as f64;
        let z = 20.0 + n * 13.0 - here;
        l.push((z, What::Beside(at(z).by[(i % 3) as usize], if i % 2 == 1 { 1.0 } else { -1.0 }, rnd(n + 7.0), n + seed)));
    }
}
/// How the road is just now.
struct Drive<'a> {
    place: &'a Place,
    /// how far the car has gone, how hard the road bends, and how far to the side the car is
    here: f64,
    bend: f64,
    lane: f64,
    /// how far round the horizon has gone
    pan: f64,
    c: f64,
}
/// Sky, ground and road in the window whose left edge is at `left`.
fn road(x: &mut Px, left: f64, o: &Drive, mut things: Vec<(f64, What)>, sun: impl Fn(&mut Px)) {
    let w = o.place;
    x.with(|x| {
        x.only(left, 0.0, 80.0, 80.0);
        x.shift(left, 0.0);
        x.bands(80.0, 0.0, HZ, &w.sky);
        sun(x);
        horizon(x, w.far, o.pan, w.sky[4]);
        for y in HZ as i32..80 {
            let y = y as f64;
            let d = y - HZ + 0.6;
            let z = 300.0 / d + o.here;
            let (wide, narrow) = ((z / 9.0).floor().rem_euclid(2.0) as usize, (z / 4.5).floor().rem_euclid(2.0) as usize);
            let (mid, h) = (40.0 + aside(d, o.bend) - o.lane * d * 0.02, half(d));
            x.rect(0.0, y, 80.0, 1.0, w.right[wide]);
            x.rect(0.0, y, r(mid).max(0.0), 1.0, w.left[wide]);
            if w.far == Far::Sea {
                x.rect(mid - h - 6.0 - d * 0.25, y, 6.0 + d * 0.25, 1.0, w.right[wide]);
                x.rect(mid - h - 7.0 - d * 0.25, y, 1.4, 1.0, PURE);
            }
            let e = 1.0 + d * 0.07;
            x.rect(mid - h - e, y, 2.0 * (h + e), 1.0, w.edge[narrow]);
            x.rect(mid - h, y, 2.0 * h, 1.0, w.road[wide]);
            if narrow == 1 {
                let w = 0.4 + d * 0.024;
                for q in [-0.34, 0.34] {
                    x.rect(mid + q * h - w / 2.0, y, w.max(1.0), 1.0, WHITE);
                }
            }
        }
        things.retain(|q| q.0 > 6.2 && q.0 < 95.0);
        things.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (z, what) in &things {
            let d = 300.0 / z;
            let (s, mid, y) = (d / 48.0, 40.0 + aside(d, o.bend) - o.lane * d * 0.02, HZ + d);
            match what {
                What::Beside(k, side, out, seed) => stand(x, *k, mid + side * (half(d) + (5.0 + 12.0 * out) * s + 2.0), y, s * 1.25, o.c, *side, *seed),
                What::Arch(s, c) => arch(x, mid, y, d, s, *c),
                What::Arrow(to, c) => arrow(x, mid, y, d, *to, *c),
                What::Van(side, c) => van(x, mid + side * half(d) * 0.42, y, s, *c),
            }
        }
    });
}
/// What's far away, over all of a window. `pan`: how far round it has gone.
fn horizon(x: &mut Px, far: Far, pan: f64, sky: C) {
    if far == Far::Sea {
        x.rect(0.0, HZ - 2.0, 80.0, 3.0, blend(0x2F7AC0, sky, 0.25));
        for i in 0..8 {
            x.rect(rnd(i as f64) * 80.0, HZ - 1.0, 4.0, 1.0, PURE);
        }
        return;
    }
    for i in 0..80 {
        let (px, u) = (i as f64, i as f64 + pan);
        let block = (u / 6.0).floor();
        let (a, c) = match far {
            Far::Mesa => (5.0 + if (u / 9.0).sin() > 0.1 { 9.0 } else { 0.0 } + if (u / 9.0).sin() > 0.3 { 2.0 } else { 0.0 }, 0xB8643A),
            Far::Peaks => (6.0 + (u.rem_euclid(26.0) - 13.0).abs() * 1.1, 0x7E94BC),
            Far::City => (6.0 + (rnd(block + 70.0) * 17.0).floor(), if rnd(block) > 0.5 { 0x241848 } else { 0x2E1E5A }),
            Far::Dunes => (5.0 + 5.0 * (u / 22.0).sin().abs() + 2.0 * (u / 9.0).sin(), 0xD89A4E),
            _ => (6.0 + 4.0 * (u / 12.0).sin() + 3.0 * (u / 5.0).sin(), 0x6E9E5E),
        };
        if a <= 0.0 {
            continue;
        }
        x.rect(px, HZ - a, 1.0, a + 1.0, c);
        if far == Far::Peaks && a > 13.0 {
            x.rect(px, HZ - a, 1.0, a - 12.0, PURE);
        }
        if far == Far::Mesa && a > 10.0 {
            x.rect(px, HZ - a, 1.0, 1.0, 0xF0B080);
        }
        let u = u.floor();
        if far == Far::City && u.rem_euclid(2.0) == 0.0 {
            let mut q = 2.0;
            while q < a - 1.0 {
                if rnd(u * 3.0 + q) > 0.55 {
                    // (each keeps its own colour; in the film they flicker)
                    x.dot(px, HZ - q - 1.0, if rnd(q + u) > 0.5 { 0xFFD94A } else { 0x4FE0F0 });
                }
                q += 3.0;
            }
        }
    }
}
/// Something beside the road, `s` of its size, with its foot at (`px`, `y`).
#[allow(clippy::too_many_arguments)]
fn stand(x: &mut Px, k: Side, px: f64, y: f64, s: f64, c: f64, side: f64, seed: f64) {
    let mut b = |a: f64, up: f64, w: f64, h: f64, c: C| x.rect(px + a * s, y + up * s, (w * s).max(1.0), (h * s).max(1.0), c);
    let l = |n: i32| (0..n).map(|j| (j, j as f64));
    match k {
        Side::Palm => {
            for (j, n) in l(9) {
                b(-1.5 - side * (n / 9.0 * 1.5).sin() * 4.0, -4.0 * (n + 1.0), 3.4, 4.4, if j % 2 == 1 { 0xA9743F } else { 0x8A5A34 });
            }
            for (_, i) in l(6) {
                let (sin, cos) = (-2.9 + i * 0.52).sin_cos();
                for (j, n) in l(8) {
                    b(side * -4.0 + cos * n * 2.1 - 2.0, -37.0 + sin * n * 1.4 + n * n * 0.24, 4.4, 2.6, if j % 3 != 0 { 0x1F8A4A } else { 0x4FC46A });
                }
            }
        }
        Side::Brolly => {
            b(-0.7, -14.0, 1.5, 14.0, 0xF1DDB0);
            for (j, n) in l(6) {
                b(-3.0 - n * 1.4, -20.0 + n, 6.0 + n * 2.8, 1.4, if j % 2 == 1 { PURE } else { 0xE8503C });
            }
            b(4.0, -3.0, 9.0, 3.0, 0x4FC3F7);
        }
        Side::Cactus => {
            b(-2.0, -20.0, 4.4, 20.0, 0x3E8A4E);
            b(-7.0, -13.0, 3.0, 7.0, 0x3E8A4E);
            b(-7.0, -7.0, 6.0, 2.6, 0x3E8A4E);
            b(4.0, -16.0, 3.0, 8.0, 0x2F6E3E);
            b(2.0, -9.0, 4.0, 2.6, 0x2F6E3E);
        }
        Side::Rock => {
            for (j, n) in l(10) {
                b(-4.0 - n * 0.8, -14.0 + n * 1.5, 8.0 + n * 1.6, 1.8, if j % 3 == 1 { 0x8E4A2E } else { 0xB8643A });
            }
            b(-4.0, -14.0, 8.0, 1.4, 0xF0B080);
        }
        Side::Pine => {
            b(-1.0, -5.0, 2.4, 5.0, 0x6E4A2A);
            for (j, n) in l(16) {
                let w = (j % 6) as f64 * 1.1 + n * 0.36 + 1.0;
                b(-w, -29.0 + n * 1.6, 2.0 * w, 1.8, if j % 6 < 2 { PURE } else { 0x2E6E5A });
            }
        }
        Side::Cabin => {
            b(-10.0, -10.0, 20.0, 10.0, 0x8A5A34);
            for (_, n) in l(8) {
                b(-3.0 - n * 1.3, -18.0 + n, 6.0 + n * 2.6, 1.4, PURE);
            }
            b(-3.0, -6.0, 5.0, 6.0, 0xFFD98A);
        }
        Side::Tower => {
            let (h, neon) = (40.0 + rnd(seed) * 22.0, if rnd(seed + 1.0) > 0.5 { 0x4FE0F0 } else { 0xFF5AC0 });
            b(-10.0, -h, 20.0, h, 0x1C1440);
            b(-10.0, -h, 1.4, h, neon);
            b(8.6, -h, 1.4, h, neon);
            b(-10.0, -h, 20.0, 1.5, 0xFFD94A);
            for j in (5..).step_by(6).map(f64::from).take_while(|j| *j < h - 4.0) {
                for i in [-7.0, -2.0, 3.0] {
                    if rnd(j + i * 3.0 + seed) > 0.4 {
                        b(i, -h + j, 3.0, 3.0, if rnd(j * 3.0 + i + seed) > 0.5 { 0xFFD94A } else { 0xFF8AD8 });
                    }
                }
            }
        }
        Side::Lamp => {
            b(-0.8, -30.0, 1.8, 30.0, 0x8A93C0);
            b(-0.8 + if side < 0.0 { 0.0 } else { -8.0 }, -30.0, 9.0, 1.6, 0x8A93C0);
            b(if side < 0.0 { 6.0 } else { -10.0 }, -29.0, 4.4, 2.6, 0xFFF1B8);
        }
        Side::Mill => {
            for (_, n) in l(18) {
                b(-4.0 - n * 0.2, -26.0 + n * 1.5, 8.0 + n * 0.4, 1.8, 0xF1E2C4);
            }
            b(-5.0, -29.0, 10.0, 4.0, 0xC9566B);
            for (_, i) in l(4) {
                let (sin, cos) = (c * 2.0 + i * TAU / 4.0).sin_cos();
                for (_, n) in l(13).skip(2) {
                    b(cos * n - 1.0, -25.0 + sin * n - 1.0, 2.2, 2.2, 0x8A5A34);
                }
            }
        }
        Side::Tree => {
            b(-1.2, -9.0, 2.8, 9.0, WOOD);
            x.disc(px, y - 15.0 * s, 8.0 * s, 0xE08A3A);
            x.disc(px - 2.0 * s, y - 17.0 * s, 5.0 * s, 0xF2B45A);
        }
        Side::Cherry => {
            b(-1.2, -9.0, 2.8, 9.0, 0x6E4A4A);
            x.disc(px, y - 15.0 * s, 8.0 * s, 0xF090B8);
            x.disc(px - 2.0 * s, y - 17.0 * s, 5.0 * s, 0xFFC4DC);
        }
    }
}
/// Two posts and a board over the road: how high it is there, and half as wide as it is.
fn posts(x: &mut Px, mid: f64, y: f64, d: f64, board: f64, c: C) -> (f64, f64) {
    let s = d / 48.0;
    let (h, high) = (half(d) + 4.0 * s, 40.0 * s);
    for q in [-1.0, 1.0] {
        x.rect(mid + q * h - 1.5 * s, y - high, (3.0 * s).max(1.0), high, 0xD8DCE8);
    }
    x.rect(mid - h - 1.5 * s, y - high - 1.0, 2.0 * h + 3.0 * s, (board * s).max(2.0), c);
    (y - high, h)
}
fn arch(x: &mut Px, mid: f64, y: f64, d: f64, word: &str, c: C) {
    let s = d / 48.0;
    let (top, h) = posts(x, mid, y, d, 10.0, c);
    for i in 0..14 {
        x.rect(mid - h + i as f64 * h / 7.0, top + 9.0 * s, h / 7.0, (3.0 * s).max(1.0), if i % 2 == 1 { PURE } else { 0x1A1A2A });
    }
    if s > 0.42 {
        x.words(word, mid, top + if s > 0.7 { 2.0 } else { 0.0 }, 1.0, PURE, None, flat);
    }
}
fn arrow(x: &mut Px, mid: f64, y: f64, d: f64, to: f64, c: C) {
    let s = d / 48.0;
    let (top, _) = posts(x, mid, y, d, 13.0, c);
    if s > 0.2 {
        let mut j = 0.0;
        while j < 7.0 * s + 1.0 {
            for a in [-10.0, 0.0, 10.0] {
                x.rect(mid + a * s + to * (3.5 * s - (j - 3.5 * s).abs()), top + 3.0 * s + j, (3.0 * s).max(1.0), 1.0, PURE);
            }
            j += 1.0;
        }
    }
}
fn van(x: &mut Px, px: f64, y: f64, s: f64, c: C) {
    let mut b = |a: f64, up: f64, w: f64, h: f64, c: C, k: f64| x.rect_a(px + a * s, y + up * s, (w * s).max(1.0), (h * s).max(1.0), c, k);
    b(-11.0, -1.0, 22.0, 2.0, 0x141428, 0.5);
    b(-10.0, -3.0, 5.0, 4.0, 0x1A1A26, 1.0);
    b(5.0, -3.0, 5.0, 4.0, 0x1A1A26, 1.0);
    b(-11.0, -20.0, 22.0, 18.0, c, 1.0);
    b(-11.0, -20.0, 22.0, 1.4, light(c, 0.5), 1.0);
    b(-8.0, -17.0, 16.0, 7.0, 0x20283A, 1.0);
    for q in [-1.0, 1.0] {
        b(q * 3.4 - 1.6, -15.5, 3.2, 4.0, PURE, 1.0);
        b(q * 3.4 - 0.7, -14.5, 1.5, 2.0, 0x1A1016, 1.0);
        b(q * 9.0 - 1.4, -7.0, 2.8, 2.4, 0xFF5A4A, 1.0);
    }
    b(-4.0, -6.0, 8.0, 2.6, 0xF1DDB0, 1.0);
}

// ---- the car, and who's in it

fn car(f: &mut Px, px: f64, y: f64, col: C, lean: f64, c: f64, brakes: bool) {
    let (d, l) = (dark(col, 0.38), light(col, 0.45));
    let mut b = |a: f64, up: f64, w: f64, h: f64, c: C, k: f64| f.rect_a(px + a - lean * up * 0.12, y + up, w, h, c, k);
    b(-19.0, 0.0, 38.0, 2.0, 0x141428, 0.45);
    for q in [-1.0, 1.0] {
        b(q * 14.0 - 4.0, -7.0, 8.0, 8.0, 0x15151F, 1.0);
        b(q * 14.0 - 3.0, if (c * 30.0) % 2.0 > 1.0 { -1.0 } else { -4.0 }, 6.0, 1.0, 0x4A4A5A, 1.0);
    }
    for j in 0..11 {
        let n = j as f64;
        let w = if j < 3 { 16.0 + n } else { 19.5 - (n - 3.0) * 0.1 };
        b(-w, -15.0 + n, 2.0 * w, 1.0, if j == 0 || j == 4 { l } else if j < 9 { col } else { d }, 1.0);
    }
    for q in [-1.0, 1.0] {
        b(q * 13.0 - 5.0, -10.0, 10.0, 3.0, if brakes { 0xFF3A2A } else { 0xA8281E }, 1.0);
        b(q * 13.0 - 5.0, -10.0, 10.0, 1.0, if brakes { 0xFFB0A0 } else { 0xE8503C }, 1.0);
    }
    b(-6.0, -10.0, 12.0, 4.0, 0xF1F5DC, 1.0);
    b(-6.0, -4.0, 12.0, 2.0, INK, 1.0);
    for q in [-1.0, 1.0] {
        b(q * 9.0 - 1.5, -4.0, 3.0, 2.0, 0xB9C0D2, 1.0);
    }
    b(-13.0, -20.0, 2.0, 6.0, INK, 1.0);
    b(11.0, -20.0, 2.0, 6.0, INK, 1.0);
    b(-13.0, -21.0, 26.0, 1.0, 0xDCE4F2, 1.0);
}
/// A cap, with driving glasses pushed up on it.
fn cap(c: C, peak: C) -> Rc<Pic> {
    pic(&format!("coast-cap{c}-{peak}"), 60, 52, (30.0, 30.0), |x| {
        x.plate(0.0, 0.0, &[(-17.0, -7.0), (-17.0, -14.0), (-11.0, -21.0), (0.0, -23.0), (11.0, -21.0), (17.0, -14.0), (17.0, -7.0)], &tones(c));
        x.plate(0.0, 0.0, &[(-20.0, -9.0), (20.0, -9.0), (23.0, -5.0), (-23.0, -5.0)], &tones(peak));
        x.rect(-1.0, -25.0, 3.0, 2.0, peak);
        x.rect(-17.0, -15.0, 34.0, 2.0, INK);
        for q in [-1.0, 1.0] {
            x.rect(q * 8.0 - 6.0, -17.0, 12.0, 7.0, INK);
            x.rect(q * 8.0 - 5.0, -16.0, 10.0, 5.0, 0x4FE0F0);
            x.rect(q * 8.0 - 4.0, -16.0, 3.0, 2.0, PURE);
        }
    })
}
/// Who drives. `wind`: how far the scarf flies.
fn driver(x: &mut Px, at: (f64, f64), coat: C, scarf: C, c: f64, wind: f64) {
    let mut own = Px::new(120, 90);
    own.with(|x| {
        x.shift(66.0, 44.0);
        for i in 0..20 {
            let u = i as f64 / 20.0;
            x.rect(-13.0 - u * 34.0 * wind, 12.0 + 4.0 * (u * 7.0 - c * 20.0).sin() * u, 2.4, 4.0 - 1.5 * u, if i % 5 < 2 { light(scarf, 0.45) } else { scarf });
        }
        x.rect(-13.0, 14.0, 26.0, 14.0, coat);
        x.rect(-16.0, -9.0, 32.0, 21.0, 0x171326);
        x.rect(-14.0, 12.0, 28.0, 1.0, 0x171326);
        x.stamp(&cap(0xF6F6F8, coat), 0.0, 0.0);
        x.rect(-12.0, 12.0, 24.0, 4.0, scarf);
    });
    shrunk(x, &own, at, (66.0, 44.0), 0.62);
}
/// The lights it starts at.
fn lights(f: &mut Px, left: f64, t: f64) {
    if t > 0.45 && t < GO + 0.4 {
        plain_box(f, left + 31.0, 6.0, 18.0, 8.0);
        for j in 0..3 {
            let j = j as f64;
            f.disc(left + 35.0 + j * 5.0, 10.0, 1.8, if t > GO { 0x5CE07A } else if t > 0.6 + j * 0.25 { 0xFF5A4A } else { 0x3A3A4A });
        }
    }
}
/// Air rushing past: streak `j` of `many`.
fn streak(c: f64, j: i32, many: f64, by: f64) -> (f64, f64, f64) {
    let (j, u) = (j as f64, (c * 3.0 + j as f64 / many + by) % 1.0);
    let (s, z) = (j * 1.3 + 0.4).sin_cos();
    (40.0 + z * (18.0 + u * 50.0), 40.0 + s.abs() * (6.0 + u * 40.0), 1.0 + 3.0 * u)
}
/// Dust from both back wheels: as it sets off, as it brakes (`puffs` of it each time), and in a hard bend.
#[allow(clippy::too_many_arguments)]
fn dust(f: &mut Px, n: &Now, mid: f64, goal: f64, puffs: (i32, i32), (spread, seed): (f64, f64), px: f64, hard: bool) {
    let t = n.t;
    for q in [-15.0, 15.0] {
        if t > GO && t < GO + 0.7 {
            f.steam(t, GO, (mid + q, 76.0), (q * 0.8, -7.0), 0.6, puffs.0, [PURE, 0xD8DCE8], q + 20.0 + seed);
        }
        if t > goal + 0.45 {
            f.steam(t, goal + 0.45, (mid + q, 76.0), (q * spread, -8.0), 1.0, puffs.1, [PURE, 0xF0D0C0], q + 20.0 + seed);
        }
        if hard {
            f.disc(px + q + rnd((n.c * 30.0).floor() + q + 20.0) * 4.0, 76.0, 1.8, PURE);
        }
    }
}
fn stars(x: &mut Px) {
    x.disc(62.0, 9.0, 5.0, 0xFFE1F2);
    for j in 0..20 {
        x.dot(rnd(j as f64) * 80.0, rnd(j as f64 + 30.0) * 20.0, PURE);
    }
}
fn paper(f: &mut Px, t: f64, goal: f64, many: usize, w: f64, fast: f64) {
    if t <= goal + 0.1 {
        return;
    }
    for j in 0..many {
        let n = j as f64;
        if t - goal > rnd(n) * 0.8 {
            f.rect(rnd(n + 3.0) * w + 3.0 * (t * 3.0 + n).sin(), ((t - goal) * fast + rnd(n)) % 1.0 * 80.0, 2.0, 1.0, PAPER[j % 4]);
        }
    }
}

// ---- what's heard

fn engine(s: &mut Notes, a: f64, b: f64) {
    let mut t = a;
    while t < b {
        let f = 82.0 + 46.0 * (((t - a) * 0.55) % 1.0) + 18.0 * cl((t - a) / 6.0);
        s.push((t * 1000.0, f, f * 1.04, 175.0, 0.045, Square));
        t += 0.16;
    }
}
/// The song on the radio.
fn song(s: &mut Notes, a: f64, many: usize) {
    const HIGH: [f64; 32] = [659.0, 0.0, 587.0, 659.0, 784.0, 0.0, 659.0, 0.0, 587.0, 523.0, 587.0, 0.0, 494.0, 0.0, 523.0, 587.0, 659.0, 0.0, 587.0, 659.0, 880.0, 0.0, 784.0, 0.0, 659.0, 587.0, 523.0, 0.0, 587.0, 0.0, 0.0, 0.0];
    const LOW: [f64; 16] = [131.0, 131.0, 196.0, 131.0, 147.0, 147.0, 220.0, 147.0, 175.0, 175.0, 262.0, 175.0, 196.0, 196.0, 147.0, 196.0];
    for i in 0..many {
        let (at, h, l) = (a * 1000.0 + i as f64 * 125.0, HIGH[i % 32], LOW[i / 2 % 16]);
        if h > 0.0 {
            s.push((at, h, h, if HIGH[(i + 1) % 32] > 0.0 { 110.0 } else { 220.0 }, 0.085, Square));
        }
        if i % 2 == 0 {
            s.push((at, l, l, 200.0, 0.12, Sine));
        }
        if i % 4 == 2 {
            s.push((at, 2400.0, 1500.0, 50.0, 0.07, Hiss));
        }
    }
}
/// The lights, the song, the engine, a few notes at each quarter, and the brakes.
fn drive_sounds(q: &[f64], goal: f64, many: usize, off: f64, brakes: f64) -> Notes {
    let mut s: Notes = [600.0, 850.0, 1100.0].map(|a| (a, 440.0, 440.0, 120.0, 0.16, Square)).into();
    s.extend([(GO * 1000.0, 880.0, 880.0, 360.0, 0.18, Square), (GO * 1000.0, 1700.0, 500.0, 420.0, off, Hiss)]);
    song(&mut s, 1.6, many);
    engine(&mut s, GO, goal + 0.5);
    for (i, a) in q.iter().enumerate() {
        s.extend(tune(*a, &[784.0, 988.0, 1175.0].map(|f| f * 2f64.powf(i as f64 / 12.0)), 0.10, 65.0, Square));
    }
    let b = (goal + 0.5) * 1000.0;
    s.extend([(b, 1600.0, 500.0, 640.0, brakes, Hiss), (b, 900.0, 420.0, 560.0, 0.05, Square)]);
    s
}

// --------------------------------------------------------------------------- a Sunday drive ---

mod one {
    use super::*;
    const Q: [f64; 4] = [2.9, 4.4, 5.9, 7.3];
    const GOAL: f64 = 8.35;
    const END: f64 = 12.3;
    const WAY: [&Place; 5] = [&BEACH, &CANYON, &ALPS, &CITY, &DUSK];
    /// The vans it overtakes: when, in which lane they are, and their colours.
    const VANS: [(f64, f64, C); 3] = [(3.7, 1.0, 0xF0A83A), (5.15, -1.0, 0x5B8FE0), (6.6, 1.0, 0x5CD65C)];
    static GONE: LazyLock<Vec<f64>> = LazyLock::new(|| sum_up(|t| speed(t, Q[3], GOAL)));
    pub const FILM: Film = Film { end: END, shake: still, eyes, paint, over: None };
    // (it waits on the open road: at first with nothing ahead, then beside each van, before the next arch can be seen)
    pub const SCENE: Scene = Scene {
        name: "Coast Road", cells: row, few: 1, many: 1, best: 1, len: 13.0, win: 10.9,
        gates: |_| vec![(25, 2.1), (50, 3.6), (75, 5.05)], rest: 6.5, bar: (0.2, 7.55),
        label: "DRIVE", lab: 0x4FE0F0, col: |_, _| 0xFF7AB0, num: WHITE,
        script: |t, _| filling(t as f64, &Q, 1.2) as f32, view: |_, _| 0.0, draw: |p, a| show(p, a, 1, &FILM), sound,
    };
    fn sound(b: &mut Beat, _: usize) {
        let mut s = drive_sounds(&Q, GOAL, 56, 0.18, 0.17);
        for (a, ..) in VANS {
            s.extend([(a * 1000.0 - 160.0, 300.0, 900.0, 160.0, 0.10, Hiss), (a * 1000.0, 900.0, 250.0, 220.0, 0.14, Hiss)]);
        }
        s.extend(tune(9.4, &[523.0, 659.0, 784.0, 1047.0, 0.0, 784.0, 1047.0], 0.13, 110.0, Square));
        put(b, s);
    }
    fn bend(n: &Now) -> f64 {
        if n.t < GO { 0.0 } else { 1.35 * ((n.c - GO) * 1.55).sin() * keys(n.t, &[(GO, 0.0), (GO + 0.6, 1.0), (7.2, 1.0), (8.0, 0.0)]) }
    }
    /// How far to the side the car is: out round each van.
    fn lane(t: f64) -> f64 {
        VANS.iter().map(|(a, d, _)| -15.0 * d * keys(t, &[(a - 0.55, 0.0), (a - 0.12, 1.0), (a + 0.1, 1.0), (a + 0.55, 0.0)])).sum()
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, mut e) = (n.t, EYES);
        let on = on(t, END);
        e.size = small(t, END, 0.2);
        e.x = on * (lane(t) * 0.55 * SQ + bend(n) * 5.0);
        e.y = on * (47.0 * SQ - 107.5 + if t > GO && t < GOAL + 1.0 { 1.1 * (n.c * 31.0).sin() } else { 0.0 } + 4.0 * bump(t, GO, GO + 0.35));
        if t > GO + 0.5 && t < 8.2 {
            e.open *= 0.86;
        }
        for (a, d, _) in VANS {
            e.x += on * d * 4.0 * keys(t, &[(a - 0.6, 0.0), (a - 0.4, 1.0), (a, 1.0), (a + 0.2, 0.0)]);
        }
        for a in [1.0, 4.0, 9.6] {
            e.blink(t, a);
        }
        e.joyful(t, 7.5, 8.2, 0.0);
        e.joyful(t, 10.95, END - 0.35, 7.0);
        vec![e]
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, on) = (n.t, n.c, far_on(n));
        let (gone, bend, lane_now) = (gone(&GONE, t), bend(n), lane(t));
        // where one place ends and the next begins, from here
        let ends = Q.map(|q| super::gone(&GONE, q) + 7.0 - gone);
        let i = Q.iter().filter(|q| t > **q).count();
        let place = if i > 0 { between(WAY[i - 1], WAY[i], ease((t - Q[i - 1]) / 0.45)) } else { BEACH };
        let mut things = vec![];
        beside(&mut things, gone + on, 0.0, |z| WAY[ends.iter().filter(|e| z > **e).count()]);
        for (z, col) in ends.into_iter().zip([0xE8503C, 0x3A6CB5, 0xC9308A]).filter(|e| e.0 < 76.0) {
            things.push((z, What::Arch("CHECK", col)));
        }
        things.push((super::gone(&GONE, GOAL) + 7.0 - gone, What::Arch("GOAL", 0xE8503C)));
        for (a, d, col) in VANS {
            if t > a - 1.5 {
                things.push((7.0 + (a - t) * 58.0, What::Van(d, col)));
            }
        }
        road(x, 0.0, &Drive { place: &place, here: gone + on, bend, lane: lane_now, pan: bend * 6.0 + c * 1.5, c }, things, |x| match i {
            4 => {
                x.disc(40.0, HZ - 9.0 + 3.0 * ease((t - 9.0) / 2.0), 13.0, SUN);
                for j in 0..3 {
                    x.rect(26.0, HZ - 8.0 + j as f64 * 3.0, 28.0, 1.0, 0xF0785A);
                }
            }
            3 => stars(x),
            _ => x.disc(62.0, 9.0, 4.5, 0xFFF6D0),
        });
        if t > GO + 1.0 && t < GOAL {
            for j in 0..5 {
                let (px, y, w) = streak(c, j, 5.0, 0.0);
                f.rect_a(px, y, w, 1.0, PURE, 0.5);
            }
        }
        let lean = bend * 1.1 + (lane(t + 0.05) - lane(t - 0.05)) * 0.5;
        let y = 75.0 + if t > GO && t < GOAL + 1.0 { 0.5 * (c * 37.0).sin() } else { 0.0 };
        let side = 40.0 + lane_now * 0.55;
        driver(x, mid[0], 0xE8503C, 0x4FC3F7, c, cl(speed(t, Q[3], GOAL) / FAST) * 0.9 + 0.1);
        car(f, side + bend * 1.4, y, 0x18B0A8, lean, c, t < GO || t > GOAL + 0.35);
        dust(f, n, 40.0, GOAL, (8, 10), (1.3, 0.0), side, bend.abs() > 1.15 && t < 7.2);
        lights(f, 0.0, t);
        paper(f, t, GOAL, 34, 80.0, 0.45);
        if t > 10.9 {
            f.words("WHAT A DRIVE", 40.0, 4.0, 1.0, 0xFFF6D0, Some(PLUM), drop_in(t, 10.9, 3.0));
            if t > 11.3 {
                f.words(n.new(), 40.0, 12.0, 2.0, PURE, Some(PLUM), flat);
            }
        }
    }
}

// ------------------------------------------------------------------------ everyone's way home ---

mod ways {
    use super::*;
    /// all of them are on one road again
    const JOIN: f64 = 7.75;
    const GOAL: f64 = 9.0;
    const END: f64 = 12.6;
    /// Everyone's own way: where to, what it's called, the colour of its sign; the car's colour and the scarf's.
    const OWN: [(&Place, &str, C); 8] = [
        (&CANYON, "CANYON", 0xB8542F), (&ALPS, "MOUNTAINS", 0x3A6CB5), (&CITY, "CITY", 0xC9308A), (&FIELDS, "FARMLAND", 0x7A9A3A),
        (&FOREST, "FOREST", 0x2E6E4A), (&DUNES, "DESERT", 0xC98A2E), (&BLOSSOM, "BLOSSOM", 0xD0609A), (&HARBOUR, "HARBOUR", 0x2F7AA8),
    ];
    const CARS: [(C, C); 8] = [
        (0xF0A83A, 0xE8503C), (0xE8503C, 0x4FC3F7), (0x8A5AE0, 0xFFD94A), (0x2F7AE0, 0xFF9E8C),
        (0x3FA05A, 0xF0A83A), (0xE0609A, PURE), (0x20A8A0, 0xF0A83A), (0x8A93A8, 0xE8503C),
    ];
    /// When they turn off, one after another; two of them do it twice each.
    struct Turns {
        q: Vec<f64>,
        /// How long before each it waits: the next sign can't be seen yet, and the last one who left is quite on its own way.
        /// With many the turns come quickly, and it's half way between two.
        lead: f64,
        /// from one turn to the next wait: by then all of the new place's name is there
        after: f64,
    }
    static TURNS: LazyLock<Vec<Turns>> = LazyLock::new(|| (2..=8).map(|many| {
        let q = turns(&[2.8, 4.2, 5.6, 7.0], if many == 2 { 4 } else { many });
        let gap = q[1] - q[0];
        let lead = (gap / 2.0).min(0.7);
        Turns { q, lead, after: gap - lead }
    }).collect());
    fn plan(many: usize) -> &'static Turns {
        &TURNS[many.clamp(2, 8) - 2]
    }
    impl Turns {
        /// Companion `i`'s own, by number.
        fn of(&self, i: usize, many: usize) -> impl DoubleEndedIterator<Item = usize> + use<> {
            (i..self.q.len()).step_by(many)
        }
    }
    /// How long before the last turn it waits for the new version: with eight, the last but one has only just left.
    const LAST: f64 = 0.3;
    static GONE: LazyLock<Vec<f64>> = LazyLock::new(|| sum_up(|t| speed(t, JOIN, GOAL)));
    pub const FILM: Film = Film { end: END, shake: still, eyes, paint, over: None };
    // (it waits before the next one's sign can be seen, and for the new version before the last one's)
    pub const SCENE: Scene = Scene {
        name: "Coast Road", cells: row, few: 2, many: 8, best: 4, len: 13.3, win: 11.25,
        gates: |n| gates(&plan(n).q, plan(n).lead), rest: 7.0 - LAST as f32, bar: (0.2, 7.25),
        label: "DRIVE", lab: 0x4FE0F0, col: |_, _| 0xFF7AB0, num: WHITE,
        script: |t, n| filling(t as f64, &plan(n).q, 1.1) as f32, view, draw: |p, a| show(p, a, a.who.len(), &FILM), sound,
    };
    /// From the first to the last; two take turns, so it's with one and then the other.
    fn view(t: f32, many: usize) -> f32 {
        if many > 2 {
            return along(t, many, 1.0, 5.8);
        }
        let q = &plan(many).q;
        keys(t as f64, &[(q[0] + 0.5, 0.0), (q[1] - 0.3, 1.0), (q[1] + 0.5, 1.0), (q[2] - 0.3, 0.0), (q[2] + 0.5, 0.0), (q[3] - 0.3, 1.0)]) as f32
    }
    fn sound(b: &mut Beat, many: usize) {
        let q = &plan(many).q;
        let mut s = drive_sounds(q, GOAL, 61, 0.2, 0.18);
        s.extend(q.iter().map(|a| ((a - 0.45) * 1000.0, 1500.0, 700.0, 500.0, 0.10, Hiss)));
        s.push((JOIN * 1000.0, 300.0, 1500.0, 500.0, 0.14, Hiss));
        s.extend(tune(9.9, &[523.0, 659.0, 784.0, 1047.0, 0.0, 784.0, 1047.0], 0.13, 110.0, Square));
        put(b, s);
    }
    /// Which way window `i`'s road goes off.
    fn off(i: usize, many: usize) -> f64 {
        if i * 2 < many { -1.0 } else { 1.0 }
    }
    fn bend(n: &Now, i: usize) -> f64 {
        let (t, o, m) = (n.t, plan(n.many), i as f64);
        let q = o.q[i];
        let own = if t > q { m * 1.3 * ease((t - q - 0.4) / 0.8) } else { 0.0 };
        let usual = if t < GO { 0.0 } else { 0.95 * ((n.c - GO) * 1.5 + own).sin() };
        usual * keys(t, &[(GO, 0.0), (GO + 0.6, 1.0), (JOIN - 0.2, 1.0), (JOIN + 0.5, 0.0)])
            + off(i, n.many) * o.of(i, n.many).map(|j| 1.5 * bump(t, o.q[j] - 0.55, o.q[j] + 0.45)).sum::<f64>()
    }
    /// How far ahead in the race.
    fn ahead(t: f64, i: usize) -> f64 {
        if t > JOIN && t < GOAL + 0.3 { 5.0 * ((t - JOIN) * 4.2 + i as f64 * 1.6).sin() * keys(t, &[(JOIN, 0.0), (JOIN + 0.3, 1.0), (GOAL - 0.25, 1.0), (GOAL, 0.0)]) } else { 0.0 }
    }
    fn eyes(n: &Now) -> Vec<Pair> {
        let (t, o) = (n.t, plan(n.many));
        let on = on(t, END);
        // (a quicker look when the turns come quickly)
        let z = ((o.q[1] - o.q[0]) / 0.75).min(1.0);
        (0..n.many).map(|i| {
            let (mut e, m) = (EYES, i as f64);
            e.size = small(t, END, 0.2);
            e.x = on * bend(n, i) * 7.0;
            e.y = on * ((47.0 - ahead(t, i)) * SQ - 107.5 + if t > GO && t < GOAL + 1.0 { 1.1 * (n.c * 31.0 + m).sin() } else { 0.0 } + 4.0 * bump(t, GO, GO + 0.35));
            // a look at whoever leaves, and at the others in the race
            if let Some((j, q)) = o.q.iter().enumerate().find(|q| t < q.1 + 0.3).map(|(j, q)| (j % n.many, q)).filter(|q| q.0 != i && t > GO + 0.4) {
                e.x += on * 6.0 * if j > i { 1.0 } else { -1.0 } * keys(t, &[(q - 0.35 * z, 0.0), (q - 0.15 * z, 1.0), (q + 0.1 * z, 1.0), (q + 0.3 * z, 0.0)]);
            }
            if t > JOIN && t < GOAL {
                e.x -= on * off(i, n.many) * if i == 0 || i == n.many - 1 { 6.0 } else { 4.0 } * keys(t, &[(JOIN + 0.2, 0.0), (JOIN + 0.4, 1.0), (GOAL - 0.4, 1.0), (GOAL - 0.2, 0.0)]);
            }
            if t > GO + 0.5 && t < GOAL {
                e.open *= 0.86;
            }
            e.blink(t, 0.95 + m * 0.04);
            e.blink(t, 9.95 + m * 0.12);
            for j in o.of(i, n.many) {
                e.joyful(t, o.q[j] + 0.35, o.q[j] + 0.75, 0.0);
            }
            e.joyful(t, 11.3 + m * 0.06, END - 0.3, 7.0);
            e
        }).collect()
    }
    /// One finish over all the roads, `z` away.
    fn finish(x: &mut Px, many: usize, z: f64) {
        if !(6.2..95.0).contains(&z) {
            return;
        }
        let w = many as f64 * 80.0;
        let s = 300.0 / z / 48.0;
        let y = HZ + 300.0 / z - 40.0 * s;
        x.rect(0.0, y - 1.0, w, (12.0 * s).max(2.0), 0xE8503C);
        let q = r(4.0 * s).max(1.0);
        for j in 0..2 {
            for i in 0..(w / q).ceil() as i32 {
                x.rect(i as f64 * q, y + 12.0 * s + j as f64 * q, q, q, if (i + j) % 2 == 1 { PURE } else { 0x1A1A2A });
            }
        }
        for i in 0..=many {
            x.rect(i as f64 * 80.0 - 2.0 * s, y, 4.0 * s, 40.0 * s, 0xD8DCE8);
        }
        if s > 0.5 {
            for i in 0..many {
                x.words("FINISH", i as f64 * 80.0 + 40.0, y + 2.0, if s > 0.85 { 2.0 } else { 1.0 }, PURE, None, flat);
            }
        }
    }
    fn paint(n: &Now, x: &mut Px, f: &mut Px, _: &[Pair], mid: &[(f64, f64)]) {
        let (t, c, on) = (n.t, n.c, far_on(n));
        let o = plan(n.many);
        let (gone, dusk) = (gone(&GONE, t), ease((t - JOIN) / 0.6));
        let home = super::gone(&GONE, JOIN) + 7.0 - gone;
        for i in 0..n.many {
            let (left, bend) = (i as f64 * 80.0, bend(n, i));
            // where it is: at the beach till it turns off for the first time
            let (mut own, mut place, mut since) = (&BEACH, BEACH, None);
            for j in o.of(i, n.many).filter(|j| t > o.q[*j]) {
                place = between(own, OWN[j].0, ease((t - o.q[j]) / 0.45));
                (own, since) = (OWN[j].0, Some(o.q[j]));
            }
            let place = between(&place, &DUSK, dusk);
            let fork = |j: usize| super::gone(&GONE, o.q[j]) + 7.0 - gone;
            let mut things = vec![];
            beside(&mut things, gone + on, i as f64 * 11.0, |z| if z >= home { &DUSK } else { o.of(i, n.many).rfind(|j| z >= fork(*j)).map_or(&BEACH, |j| OWN[j].0) });
            for j in o.of(i, n.many) {
                // (just out of sight where it waits)
                let lead = if j == o.q.len() - 1 { LAST } else { o.lead };
                if fork(j) < lead * FAST + 6.4 {
                    things.push((fork(j), What::Arrow(off(i, n.many), OWN[j].2)));
                }
            }
            road(x, left, &Drive { place: &place, here: gone + on, bend, lane: 0.0, pan: bend * 6.0 + c * 1.5 + left, c }, things, |x| {
                if dusk > 0.3 {
                    x.disc(n.w / 2.0 - left, HZ - 6.0 + 4.0 * ease((t - 9.6) / 2.0), 24.0, SUN);
                    for j in 0..5 {
                        x.rect(n.w / 2.0 - 30.0 - left, HZ - 16.0 + j as f64 * 4.0, 60.0, 1.0, 0xF0785A);
                    }
                } else if own.far == Far::City && since.is_some_and(|q| t > q + 0.2) {
                    stars(x);
                } else if i == n.many - 1 || t > o.q[i] + 0.2 {
                    x.disc(62.0, 8.0, 4.0, 0xFFF6D0);
                }
            });
        }
        finish(x, n.many, super::gone(&GONE, GOAL) + 7.0 - gone);
        if t > GOAL && t < GOAL + 0.08 {
            x.rect_a(0.0, 0.0, n.w, 80.0, PURE, 0.6);
        }
        for (i, (at, (col, scarf))) in mid.iter().zip(CARS).enumerate() {
            let (m, bend, left) = (i as f64, bend(n, i), i as f64 * 80.0);
            if t > GO + 1.0 && t < GOAL {
                for j in 0..4 {
                    let (px, y, w) = streak(c, j, 4.0, m * 0.2);
                    if px > 0.0 && px < 78.0 {
                        f.rect_a(left + px, y, w, 1.0, PURE, 0.5);
                    }
                }
            }
            x.with(|x| {
                x.only(left, 0.0, 80.0, 80.0);
                driver(x, *at, col, scarf, c + m, cl(speed(t, JOIN, GOAL) / FAST) * 0.9 + 0.1);
            });
            f.with(|f| {
                f.only(left, 0.0, 80.0, 80.0);
                let y = 75.0 - ahead(t, i) + if t > GO && t < GOAL + 1.0 { 0.5 * (c * 37.0 + m).sin() } else { 0.0 };
                car(f, left + 40.0 + bend * 2.0, y, col, bend * 1.2, c, t < GO || t > GOAL + 0.35);
                dust(f, n, left + 40.0, GOAL, (7, 8), (1.2, m), left + 40.0, bend.abs() > 1.15 && t < JOIN);
                lights(f, left, t);
                for j in o.of(i, n.many) {
                    let q = o.q[j];
                    if t > q && t < (q + 1.1).min(JOIN) {
                        // (the letters are all there before it waits again)
                        f.words(OWN[j].1, left + 40.0, 5.0, 1.0, PURE, Some(INK), drop_in(q + (t - q) * (0.6 / o.after).max(1.0), q, 3.0));
                    }
                }
            });
        }
        paper(f, t, GOAL, 25 * n.many, n.w, 0.42);
        if t > 11.1 {
            // (smaller letters over two windows)
            let (big, low) = if n.many < 3 { (1.0, 12.0) } else { (2.0, 18.0) };
            f.words("ALL HOME FOR SUNSET", n.w / 2.0, 4.0, big, 0xFFF6D0, Some(PLUM), drop_in(t, 11.1, 4.0));
            if t > 11.8 {
                f.words(n.new(), n.w / 2.0, low, 2.0, PURE, Some(PLUM), flat);
            }
        }
    }
}
pub const SOLO: Scene = one::SCENE;
pub const GROUP: Scene = ways::SCENE;

#[cfg(test)]
#[test]
fn theme_coast() {
    super::tests::same_as_film("coast", &one::FILM, &ways::FILM);
    super::tests::sounds_like_film("coast", [&SOLO, &GROUP]);
}
