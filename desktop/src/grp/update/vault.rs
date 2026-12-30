//! Vault Heist: a vault door right across every window. Each of them cracks a number, and the wheel turns for them all. In
//! two rows; two or three of them have a smaller door, and two crack two numbers each.

use super::pen::{Al::*, *};
use super::{At, Beat, PI, Scene, TAU, blink, hill, joyful};
use crate::grp::{cl, ease, keys, mix};
use crate::spring::Eyes;
use tiny_skia::{Pixmap, Transform};

const CRACK: [f32; 4] = [2.95, 4.2, 5.4, 6.6];
const WHEEL: f32 = 6.95;
const OPEN: f32 = 8.0;
const WIDE: f32 = 9.15;
const CHEER: f32 = 9.35;
const OUT: f32 = 11.0;
const R0: f32 = 204.0;
/// The red lines come down at this time: the lower one a little later.
const LASER: f32 = 1.4;
const GREEN: C = 0x6CF0A0;

pub const SCENE: Scene = Scene {
    name: "Vault Heist", cells: super::rows, few: 2, many: 8, best: 4, len: 11.8, win: CHEER,
    gates, rest: CRACK[3] - 0.08, bar: (0.1, 7.3),
    label: "CRACKING", lab: GOLD, col: |_, _| 0x58E08C, num: WHITE,
    script, view, draw, sound,
};
/// When each number is cracked: one each, or two each for two of them.
fn cracks(n: usize) -> Vec<f32> {
    super::turns(&CRACK, if n == 2 { 4 } else { n.max(1) })
}
/// It waits just before each number but the last, which is where it waits for the new version.
fn gates(n: usize) -> Vec<(u8, f32)> {
    let l = cracks(n);
    let (many, last) = (l.len() as f32, l.len() - 1);
    l.into_iter().take(last).enumerate().map(|(j, t)| (((j + 1) as f32 * 100.0 / many).round() as u8, t - 0.08)).collect()
}
fn script(t: f32, n: usize) -> f32 {
    let l = cracks(n);
    let mut q = vec![(1.5, 0.0)];
    for (j, c) in l.iter().enumerate() {
        let k = (j + 1) as f32 / l.len() as f32;
        q.push((*c, k));
        if j + 1 < l.len() {
            q.push((c + 0.25, k + 0.01));
        }
    }
    keys(t, &q)
}
/// Along the numbers as they're cracked, and then the door.
fn view(t: f32, n: usize) -> f32 {
    let door = Plan::door(n).0 / 250.0 - 0.5;
    mix(super::along(t, n.div_ceil(2), 1.0, CRACK[3] - 0.58), door, ease((t - CRACK[3] + 0.58) / (WHEEL - CRACK[3] + 0.58)))
}

/// Whose number it is, and where it stands.
struct Lock {
    who: usize,
    x: f32,
    y: f32,
    /// when it's cracked
    at: f32,
}
/// Where everything is for that many of them.
struct Plan {
    n: usize,
    cells: &'static [(i32, i32)],
    /// the door's middle, and how big it is (1: right across four)
    x: f32,
    y: f32,
    z: f32,
    locks: Vec<Lock>,
}
impl Plan {
    fn door(n: usize) -> (f32, f32, f32) {
        match n {
            0..=2 => (125.0, 250.0, 0.57),
            3 => (250.0, 375.0, 0.57),
            4 | 5 => (250.0, 250.0, 1.0),
            6 | 7 => (375.0, 250.0, 1.0),
            _ => (500.0, 250.0, 1.0),
        }
    }
    fn new(n: usize) -> Plan {
        let cells = super::rows(n);
        let lock = |(j, at): (usize, f32)| {
            if n == 2 {
                return Lock { who: j % 2, x: [13.0, 195.0][j / 2], y: [13.0, 439.0][j % 2], at };
            }
            let (c, r) = cells.get(j).copied().unwrap_or_default();
            // (out of the way of the door, and of what's said at the top)
            let x = match n {
                3 => [13.0, 13.0, 445.0][j],
                4 | 5 => [13.0, 445.0, 695.0, 695.0][c as usize],
                6 | 7 => [13.0, 354.0, 695.0, 945.0][c as usize],
                _ => [13.0, 263.0, 695.0, 945.0][c as usize],
            };
            Lock { who: j, x, y: if r > 0 { 439.0 } else { 13.0 }, at }
        };
        let (x, y, z) = Plan::door(n);
        Plan { n, cells, x, y, z, locks: cracks(n).into_iter().enumerate().map(lock).collect() }
    }
    /// The middle of someone's eyes, and its row.
    fn eyes(&self, i: usize) -> (f32, f32, i32) {
        let (c, r) = self.cells.get(i).copied().unwrap_or_default();
        (c as f32 * 250.0 + 125.0, r as f32 * 250.0 + 107.5, r)
    }
    /// How wide a row of windows is.
    fn wide(&self, row: i32) -> f32 {
        self.cells.iter().filter(|c| c.1 == row).count() as f32 * 250.0
    }
}

/// The numbers: the new version's, if there is one, and some more if there are more of them.
fn code(to: &str, n: usize) -> Vec<String> {
    let to = if to.is_empty() { "7392" } else { to };
    let digits = to.chars().filter(char::is_ascii_digit);
    let short = 4usize.saturating_sub(digits.clone().count());
    let mut l: Vec<String> = std::iter::repeat_n('0', short).chain(digits).chain("7395".chars()).map(String::from).collect();
    match n {
        // read across, but the left ones are cracked first
        2 => l.swap(1, 2),
        3 => {
            // each has a whole part of it
            let parts: Vec<&str> = to.split('.').collect();
            if parts.len() == 3 && parts.iter().all(|s| (1..=2).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())) {
                return parts.into_iter().map(String::from).collect();
            }
            let two = l.remove(2);
            l[1] += &two;
        }
        _ => {}
    }
    l
}
/// Lit from the top left.
fn lit(x: f32, y: f32, hi: C, mid: C, lo: C) -> C {
    let v = -(x + y);
    if v > 70.0 { hi } else if v > -90.0 { mid } else { lo }
}
fn far(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}
fn door(x: f32, y: f32) -> Option<C> {
    let d = far(x, y);
    if d > R0 {
        return None;
    }
    let round = |n: f32| ((y.atan2(x) / TAU + 1.0) * n).fract();
    Some(if d > R0 - 4.0 { 0x1A1E2B } else if d > R0 - 30.0 {
        let b = round(24.0);
        if d > R0 - 22.0 && d < R0 - 11.0 && b > 0.32 && b < 0.68 { if b < 0.44 { 0xF0C767 } else { 0xB98A34 } } else { lit(x, y, 0x98A2BC, 0x737D99, 0x525B75) }
    } else if d > R0 - 36.0 { 0x232838 } else if d > 150.0 { lit(x, y, 0x7C869F, 0x626B86, 0x474F68) } else if d > 146.0 { 0x2B3145 } else if d > 98.0 {
        let w = ((round(8.0) + 0.5).fract() - 0.5).abs() * d * TAU / 8.0;
        if w < 9.0 { if w < 4.0 { 0xB9C2D8 } else { 0x8791AC } } else { lit(x, y, 0x566079, 0x464F68, 0x363E54) }
    } else if d > 92.0 { 0x232838 } else if d > 70.0 { lit(x, y, 0xC79A45, 0xA67B30, 0x7A5820) } else { 0x2B3145 })
}
/// From the door's middle, and from the corner for the tiles.
fn wall(x: f32, y: f32, tx: f32, ty: f32) -> Option<C> {
    let m = far(x, y);
    if m < R0 + 3.0 {
        return None;
    }
    if m < R0 + 16.0 {
        return Some(if m < R0 + 6.0 { 0x0E1018 } else { lit(x, y, 0x4B536B, 0x3B4259, 0x2A3044) });
    }
    let (i, j) = (tx % 62.0, ty % 62.0);
    Some(if i < 3.0 || j < 3.0 { 0x0D0F17 } else if i < 9.0 && j < 9.0 && i > 5.0 && j > 5.0 { 0x4A526A } else { 0x1F2434 })
}
fn gold(x: f32, y: f32) -> Option<C> {
    let d = far(x, y);
    if d > R0 - 2.0 {
        return None;
    }
    if d > R0 - 9.0 {
        return Some(0x7A4F10);
    }
    let ray = (y.atan2(x) / TAU * 16.0).rem_euclid(1.0) < 0.5;
    // stacks of bars along the foot
    let top = 118.0 - if (x.abs() - 62.0).abs() < 40.0 { 22.0 } else { 0.0 };
    Some(if y > top {
        let j = ((y - top) / 16.0).floor();
        let (i, m) = ((x + 500.0 + (j % 2.0) * 21.0) % 42.0, (y - top) % 16.0);
        if m < 2.0 || i < 2.0 { 0x8A5B12 } else if m < 6.0 { 0xFFE89A } else if i > 36.0 { 0xC98C22 } else { 0xF2BC3E }
    } else if d < 70.0 { 0xFFF6CF } else if d < 115.0 { if ray { 0xFFE9A0 } else { 0xFFDF82 } } else if d < 160.0 { if ray { 0xFFD667 } else { 0xF7C24A } } else if ray { 0xEDB23C } else { 0xD99A2B })
}
fn wheel(p: &mut Pen, x: f32, y: f32, a: f32, sx: f32, z: f32) {
    let q = |v: f32| (v / 3.0).round() * 3.0;
    p.with(|p| {
        p.shift(x, y);
        p.scale(sx, z);
        for i in 0..5 {
            let (s, c) = (a + i as f32 * TAU / 5.0).sin_cos();
            let (x, y) = (58.0 * c, 58.0 * s);
            p.dots((0.0, 0.0), (x, y), 9.0, 0x5F6883);
            p.dots((0.0, 0.0), (x, y), 3.0, 0xDCE3F2);
            p.rect(q(x) - 8.0, q(y) - 8.0, 16.0, 16.0, 0x8E3A2F);
            p.rect(q(x) - 8.0, q(y) - 8.0, 16.0, 5.0, 0xE0705F);
        }
        p.rect(-18.0, -24.0, 36.0, 48.0, 0x7D879F);
        p.rect(-24.0, -18.0, 48.0, 36.0, 0x7D879F);
        p.rect(-15.0, -18.0, 30.0, 36.0, 0xC4CCDF);
        p.rect(-6.0, -6.0, 12.0, 12.0, 0x3B4259);
    });
}
/// Where each one's torch shines, and how much it's on a number of its own.
fn spot(l: &Plan, i: usize, t: f32, c: f32) -> (f32, f32, f32) {
    let q = |l: &[(f32, f32)]| keys(t, l);
    let ((hx, _, r), u, n, w) = (l.eyes(i), (c - 1.1).max(0.0), i as f32, (i % 4) as f32);
    let sx = if hx < l.x { 1.0 } else if hx > l.x || i % 2 == 1 { -1.0 } else { 1.0 };
    let wide = q(&[(1.1, 0.0), (1.6, 1.0), (CRACK[3] + 0.1, 1.0), (WHEEL + 0.1, 0.0)]);
    // those further out search nearer to themselves
    let off = -sx * ((hx - l.x).abs() - 125.0).max(0.0);
    // round where, how far each way, and how much its own row's half
    let (bx, by, ax, ay, dy) = match (l.n, i) {
        (2, _) => (125.0, 250.0, 0.6, 0.7, 62.0),
        (3, 0) => (125.0, 140.0, 0.6, 0.5, 0.0),
        (3, _) => (250.0, 375.0, 1.0, 0.5, 0.0),
        _ => (l.x + off, 250.0, 1.0, 1.0, 70.0),
    };
    let lx = bx - sx * 105.4 * ax * (u * (0.95 + 0.13 * w) + n).cos();
    let ly = by + 90.0 * ay * (u * (1.15 - 0.1 * w) + n * 2.1).sin() - if r > 0 { -dy } else { dy };
    let (mut mine, mut px, mut py) = (0.0, 33.0, 33.0);
    for k in l.locks.iter().filter(|k| k.who == i) {
        let v = q(&[(k.at - 1.05, 0.0), (k.at - 0.75, 1.0), (k.at + 0.05, 1.0), (k.at + 0.35, 0.0)]);
        if v >= mine {
            (mine, px, py) = (v, k.x + if k.x > 13.0 { 22.0 } else { 20.0 }, k.y + if k.y > 13.0 { 28.0 } else { 20.0 });
        }
    }
    let home = (l.x + off * 0.5, if l.n == 3 && i == 0 { 180.0 } else { l.y });
    (mix(mix(home.0, lx, wide), px, mine), mix(mix(home.1, ly, wide), py, mine), mine)
}
fn pose(l: &Plan, i: usize, t: f32, tc: f32) -> Eye2 {
    let q = |l: &[(f32, f32)]| keys(t, l);
    let mut e = REST;
    let (hx, hy, r) = l.eyes(i);
    let b = LASER + r as f32 * 0.1;
    let duck = q(&[(b + 0.12, 0.0), (b + 0.45, 1.0), (b + 0.92, 1.0), (b + 1.25, 0.0)]);
    let (x, y, mine) = spot(l, i, t, tc);
    let look = q(&[(1.15, 0.0), (1.5, 1.0), (OPEN, 1.0), (OPEN + 0.3, 0.0)]);
    e.x = look * 15.0 * ((x - hx) / 150.0).clamp(-1.0, 1.0);
    e.y = look * (1.0 - duck) * 11.0 * ((y - hy) / 120.0).tanh() + 36.0 * duck;
    e.h = 1.0 - 0.5 * duck;
    e.w = 1.0 + 0.12 * duck;
    e.lid = 0.26 * mine;
    for k in l.locks.iter().filter(|k| k.who == i) {
        e.y -= 9.0 * hill(t, k.at, k.at + 0.35);
    }
    let s = if hx > l.x || (l.n == 2 && i == 1) { -1.0 } else { 1.0 };
    let inn = q(&[(WHEEL - 0.1, 0.0), (WHEEL + 0.15, 1.0), (OPEN - 0.05, 1.0), (OPEN + 0.2, 0.0)]);
    e.x += s * 7.0 * inn * ((t - WHEEL) * 9.0).sin();
    e.roll = s * 0.05 * inn;
    e.h *= 1.0 - 0.55 * q(&[(OPEN + 0.15, 0.0), (OPEN + 0.4, 1.0), (OPEN + 0.75, 1.0), (OPEN + 1.05, 0.0)]);
    e.size = 1.0 + 0.08 * q(&[(OPEN + 0.8, 0.0), (OPEN + 1.1, 1.0), (CHEER, 1.0), (CHEER + 0.25, 0.0)]);
    let late = i as f32 * 0.06;
    joyful(&mut e, t, CHEER + 0.1 + late, OUT - 0.3, 14.0);
    e.y -= 9.0 * hill(t, CHEER + 0.9 + late, CHEER + 1.3 + late);
    if t > 1.2 && t < OPEN {
        let at = [3.5, 1.2, 4.6, 3.9, 2.1, 5.2, 3.1, 1.9][i % 8];
        // (not where it may have to wait: then it's just after)
        let wait = l.locks.iter().map(|k| k.at - 0.08).find(|w| l.n != 4 && *w > at && *w < at + 0.23);
        blink(&mut e, t, wait.unwrap_or(at));
    }
    e
}

/// The strong room, and its door on the way open.
fn behind(p: &mut Pen, a: &At, l: &Plan) {
    let t = a.t;
    let (vx, vy, z) = (l.x, l.y, l.z);
    let (rv, edge, all) = (R0 * z, vx - R0 * z, l.wide(1));
    let ang = 1.95 * ease((t - OPEN) / (WIDE - OPEN));
    let sx = ang.cos();
    p.sheet(all / 2.0, 250.0, all, 500.0, 3.0, |x, y| {
        let (x, y) = (x + all / 2.0, y + 250.0);
        wall((x - vx) / z, (y - vy) / z, x, y)
    });
    if ang > 0.0 {
        p.sheet(vx, vy, 420.0 * z, 420.0 * z, 3.0, |x, y| gold(x / z, y / z));
        p.glow(vx, vy, 0.0, 205.0 * z, 0xFFF3C0, 0.5 + 0.2 * (t * 3.0).sin());
        p.with(|p| {
            p.al *= 0.75 * (1.0 - ease((t - OPEN - 0.2) / 0.7));
            p.oval(vx, vy, rv, rv, 0x05060A);
        });
        if t > OPEN + 0.55 {
            p.with(|p| {
                p.al *= ease((t - OPEN - 0.55) / 0.35);
                let what = if a.to.is_empty() { "JACKPOT" } else { a.to };
                let (s, y) = if z < 1.0 { (5.5, vy + if l.n == 3 { 20.0 } else { -15.0 }) } else { (9.0, vy - 24.0) };
                p.word(what, vx + s / 3.0, y + s / 3.0, s, 0x8A5B12, Mid);
                p.word_by(what, vx, y, s, Mid, |_| 0x5B2FC9, |i| -10.0 * hill(t, CHEER + i as f32 * 0.06, CHEER + 0.45 + i as f32 * 0.06));
            });
        }
    }
    // more bars, waiting on the floor out at the sides
    for i in (0..l.n).filter(|_| l.n > 4) {
        let (hx, _, r) = l.eyes(i);
        if r == 0 || (hx - vx).abs() < 240.0 || p.unseen(hx - 60.0, 458.0, 120.0, 42.0) {
            continue;
        }
        for j in 0..3 {
            for i in 0..4 - j {
                let (x, y) = (hx + if hx > vx { 8.0 } else { -8.0 } - 52.0 + i as f32 * 26.0 + j as f32 * 13.0, 486.0 - j as f32 * 14.0);
                p.rect(x, y, 25.0, 14.0, 0x8A5B12);
                p.rect(x + 2.0, y + 2.0, 21.0, 10.0, 0xF2BC3E);
                p.rect(x + 2.0, y + 2.0, 21.0, 3.0, 0xFFE89A);
            }
        }
    }
    // the door, on its hinge at the left
    let (thick, wide) = (22.0 * z * ang.min(PI / 2.0).sin(), rv * 2.0 * sx);
    let mut j = 0.0;
    while ang > 0.0 && j < thick {
        p.oval(edge + wide / 2.0 + j, vy, wide.abs() / 2.0 + 0.5, rv - 2.0, if j > thick - 6.0 { 0x8A94AE } else { 0x30364A });
        j += 3.0;
    }
    let x = edge + if t > OPEN - 0.12 && t < OPEN + 0.1 { 1.5 * (t * 90.0).sin() } else { 0.0 };
    p.with(|p| {
        p.shift(x, 0.0);
        p.scale(sx, 1.0);
        p.sheet(rv, vy, 420.0 * z, 420.0 * z, 3.0, |x, y| door(x / z, y / z));
    });
    if sx > 0.08 {
        let spin = if t < WHEEL { 0.0 } else { TAU * 1.4 * ease((t - WHEEL) / 0.95) } + 0.1 * (cl((t - WHEEL + 0.25) / 0.25) * PI).sin();
        wheel(p, x + rv * sx, vy, spin, sx * z, z);
    }
    if ang > 0.0 && sx > 0.0 {
        p.with(|p| {
            p.al *= 0.5 * ease((t - OPEN) / 0.7);
            p.oval(edge + wide / 2.0, vy, wide / 2.0, rv, 0x05060A);
        });
    }
    let w = if z < 1.0 { 14.7 } else { 21.0 };
    for y in [vy - 100.0 * z, vy + 70.0 * z] {
        p.rect(edge - w, y, w, 33.0, 0x8791AC);
        p.rect(edge - w, y, w, 6.0, 0xC4CCDF);
        p.rect(edge - w, y + 27.0, w, 6.0, 0x4A526A);
    }
}

fn draw(p: &mut Pen, a: &At) {
    let (t, tc) = (a.t, a.c);
    let q = |l: &[(f32, f32)]| keys(t, l);
    let on = q(&[(0.35, 0.0), (1.0, 1.0), (OUT, 1.0), (OUT + 0.5, 0.0)]);
    let night = q(&[(0.7, 0.0), (1.2, 1.0), (OPEN + 0.1, 1.0), (OPEN + 0.75, 0.0)]);
    let beam = night * q(&[(1.15, 0.0), (1.3, 1.0), (OPEN, 1.0), (OPEN + 0.3, 0.0)]);
    let l = Plan::new(a.who.len());
    let Some((col, row)) = l.cells.get(a.i).copied() else { return };
    let (ox, oy) = (col as f32 * 250.0, row as f32 * 250.0);
    p.save();
    p.shift(-ox, -oy);
    p.al = on;
    if on > 0.0 {
        behind(p, a, &l);
    }
    if night > 0.001 && on > 0.0 {
        // it's dark, but for the torches
        if let Some(mut dark) = Pixmap::new(p.pm.width(), p.pm.height()) {
            dark.fill(tiny_skia::Color::from_rgba8(3, 4, 9, 214));
            let mut d = Pen::new(&mut dark, 1.0, 0.0, 0.0);
            d.at = p.at;
            d.cut = true;
            for i in (0..l.n).filter(|_| beam > 0.0) {
                let ((hx, hy, _), (x, y, _), e) = (l.eyes(i), spot(&l, i, t, tc), pose(&l, i, t, tc));
                let (ex, ey) = (hx + e.x, hy + e.y);
                let (s, c) = (y - ey).atan2(x - ex).sin_cos();
                let r = 52.0 + 95.0 * q(&[(WHEEL - 0.25, 0.0), (WHEEL + 0.1, 1.0)]);
                d.glow(x, y, r * 0.55, r, 0, 0.93 * beam);
                d.poly_a(&[(ex - 10.0 * s, ey + 10.0 * c), (x - r * 0.8 * s, y + r * 0.8 * c), (x + r * 0.8 * s, y - r * 0.8 * c), (ex + 10.0 * s, ey - 10.0 * c)], 0, 0.3 * beam);
            }
            let how = tiny_skia::PixmapPaint { opacity: cl(night * on), ..Default::default() };
            p.pm.draw_pixmap(0, 0, dark.as_ref(), &how, Transform::identity(), None);
        }
        for i in 0..l.n {
            let (x, y, _) = spot(&l, i, t, tc);
            p.glow(x, y, 0.0, 56.0, 0xFFE9A8, 0.3 * beam * if t < WHEEL { 1.0 } else { 0.35 });
        }
    }
    p.back();
    // against the gold, the eyes have a dark edge
    let e = pose(&l, a.i, t, tc);
    let ink = q(&[(OPEN + 0.1, 0.0), (OPEN + 0.5, 1.0), (OUT, 1.0), (OUT + 0.4, 0.0)]);
    if let Some(w) = a.who.get(a.i).filter(|_| ink > 0.0) {
        p.al = ink;
        for (x, y) in [(-5.0, 0.0), (5.0, 0.0), (0.0, -5.0), (0.0, 5.0), (-3.5, -3.5), (3.5, -3.5), (-3.5, 3.5), (3.5, 3.5)] {
            p.eyes(&Eyes { col: rgb(0x1B1206), ..w.look }, &Eye2 { x: e.x + x, y: e.y + y, ..e });
        }
        p.al = 1.0;
    }
    a.eyes(p, a.i, e);
    // ---- over all of them
    p.shift(-ox, -oy);
    p.al = on;
    // the numbers, at the top and along the foot
    let code = code(a.to, l.n);
    for (i, (lock, s)) in l.locks.iter().zip(&code).enumerate() {
        let (x, y) = (lock.x, lock.y);
        if p.unseen(x - 30.0, y - 30.0, 102.0, 108.0) {
            continue;
        }
        let got = t >= lock.at;
        let busy = t > lock.at - 1.1 && !got;
        p.rect(x, y, 42.0, 48.0, 0x0A0C12);
        p.rect(x + 3.0, y + 3.0, 36.0, 42.0, if got { 0x164A2C } else { 0x2A2F40 });
        p.rect(x + 6.0, y + 6.0, 30.0, 36.0, if got { 0x0E2E1C } else { 0x12151F });
        let (any, two) = (rnd((tc * 16.0).floor() + i as f32 * 40.0), s.len() > 1);
        let any = if two { 10 + (any * 90.0) as u8 } else { (any * 10.0) as u8 };
        let s = if got { s.clone() } else if busy { any.to_string() } else { "-".repeat(s.len()) };
        p.word(&s, x + 21.0, y + if two { 14.0 } else { 9.0 }, if two { 4.0 } else { 6.0 }, if got { GREEN } else if busy { GOLD } else { 0x666E87 }, Mid);
        if got {
            p.glow(x + 21.0, y + 24.0, 0.0, 50.0, GREEN, (-(t - lock.at) * 4.0).exp());
        }
    }
    // the red lines come down, and everyone ducks
    for r in 0..2 {
        let b = LASER + r as f32 * 0.1;
        let y = q(&[(b, -10.0), (b + 0.55, 92.0), (b + 0.85, 92.0), (b + 1.35, -10.0)]);
        if t < b - 0.05 || t > b + 1.4 || y < -6.0 {
            continue;
        }
        let (y, wide) = (r as f32 * 250.0 + y, l.wide(r));
        p.rect_a(0.0, y - 4.0, wide, 9.0, 0xFF323C, 0.22);
        p.rect(0.0, y - 1.5, wide, 3.0, 0xFF4B55);
        let mut x = (t * 60.0) % 24.0;
        while x < wide {
            p.rect(x, y - 1.5, 6.0, 3.0, 0xFFD0D0);
            x += 24.0;
        }
        p.rect(0.0, y - 7.0, 9.0, 14.0, 0x8791AC);
        p.rect(wide - 9.0, y - 7.0, 9.0, 14.0, 0x8791AC);
    }
    if t > CHEER - 0.1 {
        // in one, over each other, or either side of the number in the middle: (what, where, how big, letters before it)
        let say: &[(&str, f32, f32, f32, usize)] = match l.n {
            2 => &[("ACCESS", 125.0, 14.0, 4.0, 0), ("GRANTED", 125.0, 40.0, 4.0, 6)],
            3 => &[("ACCESS", 152.0, 15.0, 5.0, 0), ("GRANTED", 152.0, 46.0, 5.0, 6)],
            6 | 7 => &[("ACCESS", 204.5, 17.0, 6.0, 0), ("GRANTED", 545.5, 17.0, 6.0, 7)],
            8 => &[("ACCESS GRANTED", 500.0, 17.0, 6.0, 0)],
            _ => &[("ACCESS GRANTED", 250.0, 17.0, 6.0, 0)],
        };
        for ((s, x, y, size, before), (d, c)) in say.iter().flat_map(|s| [(s, (2.5, 0x0B2B18)), (s, (0.0, GREEN))]) {
            let d = d * size / 6.0;
            p.word_by(s, x + d, y + d, *size, Mid, |_| c, |i| -7.0 * hill(t, CHEER + (i + before) as f32 * 0.03, CHEER + 0.4 + (i + before) as f32 * 0.03) - 60.0 * (1.0 - ease((t - CHEER + 0.1) / 0.25)));
        }
    }
    if t > OPEN + 0.3 {
        for i in 0..40 {
            let n = i as f32;
            let u = ((t - OPEN - 0.3) * (0.28 + 0.25 * rnd(n)) + rnd(n + 60.0) * 0.4).fract();
            let ((s, c), d) = ((rnd(n + 5.0) * TAU).sin_cos(), (60.0 + 240.0 * u) * l.z);
            p.al = on * (PI * u).sin() * ease((t - OPEN - 0.3) / 0.4);
            p.px(l.x + c * d, l.y + s * d - 20.0 * u, 1.2, if i % 3 > 0 { 0xFFF3C0 } else { GOLD });
        }
    }
    p.al = 1.0;
}

fn sound(b: &mut Beat, n: usize) {
    use super::Noise::*;
    let bass = [98.0, 0.0, 98.0, 117.0, 0.0, 98.0, 87.0, 0.0, 98.0, 0.0, 131.0, 117.0, 0.0, 98.0, 73.0, 82.0];
    for i in 0..31 {
        let (f, t) = (bass[i % 16], 1.2 + i as f32 * 0.18);
        if f > 0.0 {
            b.at(t, f * 1.02, f, 150, 0.2, Sine);
            b.at(t, f * 2.0, f * 2.0, 60, 0.05, Square);
        }
    }
    for r in 0..2 {
        let t = LASER + r as f32 * 0.1;
        b.at(t, 900.0, 520.0, 550, 0.05, Square);
        b.at(t + 0.85, 520.0, 900.0, 500, 0.05, Square);
    }
    // (more of them are a little quieter)
    let q = if n > 4 { 0.8 } else { 1.0 };
    for (i, c) in cracks(n).into_iter().enumerate() {
        for j in 0..10 {
            let t = c - 1.05 + j as f32 * 0.1;
            b.at(t, 2400.0 + 60.0 * j as f32, 1700.0, 16, 0.16, Hiss);
            b.at(t, 1250.0 + i as f32 * 90.0, 1250.0 + i as f32 * 90.0, 12, 0.05, Square);
        }
        let f = 784.0 * [1.0, 1.122, 1.26, 1.498, 1.587, 1.682, 1.888, 2.0][i % 8];
        b.at(c, 300.0, 130.0, 70, 0.3 * q, Sine);
        b.at(c, f, f, 70, 0.13 * q, Square);
        b.at(c + 0.07, f * 1.335, f * 1.335, 150, 0.13 * q, Square);
    }
    for j in 0..11 {
        let n = j as f32;
        let t = WHEEL + 0.06 + 0.88 * (n / 10.0 + 0.06 * (n / 10.0 * TAU).sin());
        b.at(t, 900.0 - 20.0 * n, 400.0, 35, 0.24, Hiss);
        b.at(t, 190.0 + 6.0 * n, 120.0, 45, 0.16, Square);
    }
    b.at(OPEN - 0.12, 170.0, 55.0, 260, 0.4, Sine);
    b.at(OPEN - 0.12, 1100.0, 200.0, 160, 0.28, Hiss);
    b.at(OPEN + 0.08, 95.0, 170.0, 1000, 0.13, Square);
    b.at(OPEN + 0.08, 320.0, 700.0, 1000, 0.1, Hiss);
    for (i, f) in [523.0, 659.0, 784.0, 1047.0, 1319.0, 1568.0].into_iter().enumerate() {
        b.at(OPEN + 0.35 + i as f32 * 0.11, f, f * 1.01, 500, 0.1, Sine);
    }
}
