//! Boss Battle: a bug has got in and swallowed one of them. The others take a turn at it each, right across the windows,
//! till their friend is free. For two to eight in a row.

use super::pen::{Al::*, *};
use super::{At, Beat, PI, Scene, TAU, blink, hill, joyful};
use crate::grp::{cl, ease, keys, mix, ph};

const IN: f32 = 0.75;
const END: f32 = 8.0;
/// They all strike at once, and where it waits for the new version.
const FIN: f32 = 7.95;
const REST_AT: f32 = 6.76;

pub const SCENE: Scene = Scene {
    name: "Boss Battle", cells: super::row, few: 2, many: 8, best: 4, len: 11.8, win: 8.75,
    gates, rest: REST_AT, bar: (0.3, 8.7),
    label: "UPDATE", lab: GOLD, col: |_, _| TEAL, num: WHITE,
    script: |t, n| Plan::of(n).hurt(t), view, draw, sound,
};

/// It waits just before a turn, where what the last one did has gone. (From five on the turns come one on top of the other,
/// so there are fewer quiet moments: with six and seven the bow is drawn, and with eight they all go in one breath.)
fn gates(n: usize) -> Vec<(u8, f32)> {
    match n {
        // (the only one fighting has swapped the sword for the staff by then)
        ..=2 => vec![(25, 1.8), (50, 3.52), (75, 4.76)],
        3 | 4 => vec![(25, 1.8), (50, 3.44), (75, 4.76)],
        5 => vec![(20, 1.65), (40, 2.96), (60, 4.01), (80, 5.1)],
        6 => vec![(25, 1.65), (50, 3.63), (75, 5.1)],
        7 => vec![(25, 1.65), (50, 3.42), (75, 5.35)],
        _ => vec![(33, 1.65), (67, 5.35)],
    }
}
/// First the bug, then along with the turns and back to it, and the middle for the words at the end.
fn view(t: f32, n: usize) -> f32 {
    let (g, end) = (Plan::of(n), n as f32 - 1.0);
    let last = g.blows.last().map_or((0.0, 4.3), |b| (b.who as f32, b.go));
    keys(t, &[(1.65, end), (2.15, 0.0), last, (5.1 + g.late, end), (8.3, end), (9.0, end / 2.0)]).clamp(0.0, end.max(0.0))
}

#[derive(Clone, Copy, PartialEq)]
enum Arm {
    Sword,
    Staff,
    Bow,
    Hammer,
    Rang,
    Horn,
    Shield,
}
/// One turn: whose, with what, when it's let go and when it lands.
struct Blow {
    who: usize,
    arm: Arm,
    go: f32,
    hit: f32,
}
/// Who does what and when, for a number of them. The last one is caught and the others fight; the one next to the bug has the
/// shield. With two, the only one fighting has all three weapons, and with three the one with the shield has the sword too.
struct Plan {
    n: usize,
    /// how many fight, and which one of them has the shield
    h: usize,
    sh: usize,
    /// the bug strikes back this much later when there are many turns before it
    late: f32,
    crash: f32,
    block: f32,
    back: f32,
    blows: Vec<Blow>,
    /// how long before its turn each gets ready
    lead: f32,
}
impl Plan {
    fn of(n: usize) -> Plan {
        use Arm::*;
        let n = n.clamp(2, 8);
        let (h, late) = (n - 1, if n > 6 { 0.25 } else { 0.0 });
        let blow = |who, arm, hit: f32| Blow { who, arm, go: hit - if arm == Sword { 0.45 } else { 0.3 }, hit };
        let blows: Vec<Blow> = match n {
            2 => vec![blow(0, Sword, 2.75), blow(0, Staff, 4.25)],
            3 => vec![blow(1, Sword, 2.75), blow(0, Staff, 4.25)],
            4 => vec![blow(0, Sword, 2.75), blow(1, Staff, 4.25)],
            _ => (0..h - 1).map(|i| blow(i, [Sword, Staff, Bow, Hammer, Rang, Horn][i], mix(2.6, 4.65 + late, i as f32 / (h - 2) as f32))).collect(),
        };
        let lead = ((blows[1].hit - blows[0].hit) * 1.1).min(0.5);
        Plan { n, h, sh: h - 1, late, crash: 5.15 + late, block: 5.72 + late, back: 6.25 + late, blows, lead }
    }
    /// When the bug is hit: by each turn, by its own crash, and by all of them.
    fn hits(&self) -> impl Iterator<Item = f32> + '_ {
        self.blows.iter().map(|b| b.hit).chain([self.back, FIN])
    }
    fn many(&self) -> usize {
        self.blows.len() + 2
    }
    fn hurt(&self, t: f32) -> f32 {
        self.hits().map(|h| ease((t - h) / 0.3) / self.many() as f32).sum()
    }
}
/// How far something short that began at `from` is (s). In a real update it may wait a while at the next gate: it hurries, to
/// be gone by then.
fn age(a: &At, n: usize, from: f32) -> f32 {
    let u = a.t - from;
    if !a.real || u <= 0.0 {
        return u;
    }
    if n < 5 {
        return u + (u - 0.2).max(0.0) * 1.6;
    }
    let by = gates(n).iter().map(|g| g.1).find(|g| *g > from).unwrap_or(REST_AT) - from;
    if (0.12..0.95).contains(&by) { u + (u - 0.1).max(0.0) * (0.96 - by) / (by - 0.1) } else { u }
}

const HALF: [&str; 18] = ["......h.....", "......hh....", ".......hh...", "........kkkk", "..l...kkpppp", "..ll.kpphhpp", "...lkpphpppp", "...lkpeeeppp", "l..kpeerpppp", "ll.kppeeeppp", ".llkpppppppp", "...kpkwkwkwk", "..lkpkkkkkkk", ".llkppwkwkwk", ".l..kppppppp", "l...lkkppppp", "...ll..kkkkk", "..ll...l...."];
const SWORD: [&str; 13] = ["..w..", ".wwv.", ".wwv.", ".wwv.", ".wwv.", ".wwv.", ".wwv.", ".wwv.", ".wwv.", "ggggg", "..b..", "..b..", "..g.."];
const STAFF: [&str; 13] = [".tt.", "ttTt", "tTtt", ".tt.", "gbbg", ".bb.", ".bb.", ".bb.", ".bb.", ".bb.", ".bb.", ".bb.", ".bb."];
const SHIELD: [&str; 12] = ["ssssssssss", "sbbbbggbbs", "sbbbggbbbs", "sbbbggbbbs", "sggggggggs", "sggggggggs", "sbbbggbbbs", "sbbbggbbbs", ".sbbggbbs.", ".sbbggbbs.", "..ssbbss..", "....ss...."];
const BOW: [&str; 9] = ["s..bb.", "s.b..b", "sb....", "sb....", "g.....", "sb....", "sb....", "s.b..b", "s..bb."];
const HAMMER: [&str; 11] = ["kkkkkkk", "khhhhhk", "khhhhhk", "kkkkkkk", "...b...", "...b...", "...b...", "...b...", "...b...", "...b...", "...g..."];
const RANG: [&str; 7] = ["yy.....", "yyy....", ".yyw...", "..yyw..", ".yyw...", "yyy....", "yy....."];
const HORN: [&str; 7] = ["......cc", "....cccw", ".ccccccw", "gccccccw", ".ccccccw", "....cccw", "......cc"];
const STEEL: [(char, C); 4] = [('w', WHITE), ('v', 0xA9B4D0), ('g', GOLD), ('b', 0x8A5A34)];
const MAGIC: [(char, C); 4] = [('t', VIO), ('T', PURE), ('g', GOLD), ('b', 0x8A5A34)];
const GUARD: [(char, C); 3] = [('s', 0xDDE3F2), ('b', 0x3F6FD8), ('g', GOLD)];
const WOOD: [(char, C); 3] = [('b', 0x8A5A34), ('s', STRING), ('g', GOLD)];
const HEAVY: [(char, C); 4] = [('k', 0x6A4A9A), ('h', 0xC6A6FF), ('b', 0x8A5A34), ('g', GOLD)];
const CURVE: [(char, C); 2] = [('y', 0xF2E27A), ('w', 0xB89A3A)];
const BLARE: [(char, C); 3] = [('c', 0x7FD4FF), ('w', 0xE8F8FF), ('g', GOLD)];
const STRING: C = 0xE8E2D0;
const HEART: [&str; 5] = [".r.r.", "rrrrr", "rrrrr", ".rrr.", "..r.."];

fn room(p: &mut Pen, c: usize) {
    p.rect(0.0, 0.0, 250.0, 250.0, 0x171329);
    for j in 0..10 {
        for i in -1..6 {
            let (x, y) = (i as f32 * 50.0 + (j % 2) as f32 * 25.0, j as f32 * 20.0);
            let col = if rnd((c * 70 + j * 9) as f32 + i as f32) > 0.62 { 0x221C3C } else { 0x1C1732 };
            p.rect(x + 1.5, y + 1.5, 47.0, 17.0, col);
        }
    }
    p.rect(85.0, 40.0, 80.0, 5.0, 0x2F2850);
    p.rect(0.0, 185.0, 250.0, 65.0, 0x0D0A18);
    for i in 0..5 {
        p.rect(i as f32 * 50.0 + 1.5, 190.0, 47.0, 57.0, if (i + c) % 2 == 1 { 0x2A2247 } else { 0x241D3E });
    }
    p.rect(0.0, 185.0, 250.0, 3.0, 0x4A3F78);
}
fn torch(p: &mut Pen, x: f32, c: f32) {
    p.glow(x, 82.0, 4.0, 85.0, 0xFFAA3C, 0.3);
    p.rect(x - 4.0, 92.0, 8.0, 28.0, 0x8A5A34);
    p.rect(x - 8.0, 90.0, 16.0, 5.0, 0x5D3B20);
    let f = (c * 9.0).floor();
    for (i, (h, w, col)) in [(26.0, 16.0, 0xF0782E), (18.0, 12.0, GOLD), (10.0, 6.0, 0xFFF3C4)].into_iter().enumerate() {
        let h = h + 4.0 * (3.0 * rnd(f + x + i as f32 * 7.0)).floor();
        p.rect(x - w / 2.0, 90.0 - h * 0.7, w, h * 0.7, col);
        p.rect(x - w / 4.0 + if f % 2.0 == 1.0 { 2.0 } else { -2.0 }, 90.0 - h, w / 2.0, h * 0.4, col);
    }
}
fn weapon(p: &mut Pen, rows: &[&str], pal: &[(char, C)], (x, y): (f32, f32), s: f32, rot: f32, glow: Option<C>) {
    p.with(|p| {
        p.shift(x, y);
        p.turn(rot);
        let (w, h) = (rows[0].len() as f32 * s, rows.len() as f32 * s);
        if let Some(c) = glow {
            p.glow(0.0, h * -0.35, 0.0, h * 0.75, c, 0.55);
        }
        p.art(rows, pal, -w / 2.0, -h * 0.8, s, false);
    });
}

/// How one of them is: one who fights, or the last one, that was swallowed.
fn pose(g: &Plan, t: f32, c: usize) -> Eye2 {
    let q = |l: &[(f32, f32)]| keys(t, l);
    let on = q(&[(0.25, 0.0), (0.8, 1.0), (10.7, 1.0), (11.25, 0.0)]);
    let last = q(&[(6.85, 0.0), (7.5, 1.0), (7.85, 1.0), (8.1, 0.0)]);
    // (many of them: one after the other, but no longer about it)
    let step = c as f32 * (3.0 / (g.n - 1) as f32).min(1.0);
    let mut e = REST;
    e.size = 1.0 - 0.2 * on;
    e.y = 17.0 * on;
    if c >= g.h {
        e.none = t > IN + 0.35 && t < 8.3;
        e.open = if t < 2.0 { 1.0 - 0.93 * ease((t - IN) / 0.3) } else { 0.07 + 0.93 * q(&[(8.45, 0.0), (8.8, 1.0)]) };
        e.w = if t < 2.0 { 1.0 } else { ease((t - 8.25) / 0.2) };
        e.x = if t < 2.0 && t > 0.45 { 5.0 * (t * 50.0).sin().signum() * hill(t, 0.45, 1.15) } else { 0.0 };
        if t > 8.0 {
            e.x -= 15.0 * q(&[(8.85, 0.0), (9.05, 1.0), (9.15, 1.0), (9.3, 0.0)]);
        }
        joyful(&mut e, t, 9.2, 10.7, 20.0);
        return e;
    }
    e.x = -13.0 * on;
    let (mut go, mut lunge) = (0f32, 0f32);
    for b in g.blows.iter().filter(|b| b.who == c) {
        go = go.max(q(&[(b.go - g.lead, 0.0), (b.go - g.lead * 0.4, 1.0), (b.go + 0.02, 1.0), (b.go + 0.14, 0.0)]));
        lunge = lunge.max(q(&[(b.go - 0.02, 0.0), (b.go + 0.12, 1.0), (b.go + 0.3, 1.0), (b.go + 0.7, 0.0)]));
    }
    let block = g.block;
    if c == g.sh {
        lunge = lunge.max(q(&[(block - 0.35, 0.0), (block - 0.12, 1.0), (block + 0.35, 1.0), (block + 0.75, 0.0)]));
    }
    e.x += -15.0 * go + 20.0 * lunge;
    e.w *= 1.0 - 0.05 * go;
    e.h *= 1.0 - 0.12 * go;
    e.roll = -0.05 * go + 0.06 * lunge;
    // everyone ducks from the crash; the shield takes it
    let near = if c == g.sh { block } else { block - 0.1 - 0.04 * c as f32 / (g.h as f32 - 2.0).max(1.0) };
    let hurt = q(&[(near - 0.32, 0.0), (near - 0.12, 1.0), (near + 0.22, 1.0), (near + 0.5, 0.0)]);
    if c != g.sh {
        e.h *= 1.0 - 0.45 * hurt;
        e.y += 8.0 * hurt;
        e.x -= 9.0 * hurt;
    } else {
        e.x -= 13.0 * hill(t, block, block + 0.36);
    }
    e.lid = 0.24 * q(&[(1.5, 0.0), (1.8, 1.0), (8.0, 1.0), (8.35, 0.0)]) * if c != g.sh { 1.0 - hurt } else { 1.0 };
    e.x -= 14.0 * last * q(&[(7.45, 1.0), (7.6, 0.0)]);
    e.x += 18.0 * q(&[(7.5, 0.0), (7.62, 1.0), (7.95, 1.0), (8.3, 0.0)]);
    e.y -= 5.0 * last;
    e.size += 0.05 * q(&[(1.0, 0.0), (1.25, 1.0), (1.45, 1.0), (1.8, 0.0)]);
    if t < 0.7 {
        blink(&mut e, t, 0.3 + step * 0.05);
    }
    let j = 8.75 + step * 0.07;
    joyful(&mut e, t, j, 10.7, 18.0);
    e.y -= 11.0 * hill(t, j + 0.55, j + 1.0);
    e
}

fn bug(p: &mut Pen, g: &Plan, t: f32, tc: f32) {
    if !(IN..=9.3).contains(&t) {
        return;
    }
    let q = |l: &[(f32, f32)]| keys(t, l);
    let rage = q(&[(1.3, 0.0), (4.7, 0.35), (5.0, 1.0), (8.0, 1.0)]);
    let (cx, cy, s0) = (125.0, 116.0, 8.0);
    let grow = 1.0 + 0.1 * rage;
    let hit = g.hits().filter(|h| t > *h).map(|h| (-(t - h) * 7.0).exp()).fold(0.0, f32::max);
    let (die, step, pop) = (t > END, (tc * 10.0).floor(), ease((t - IN - 0.1) / 0.45));
    let to = |l: &[(f32, f32)]| keys(t - g.late, l);
    let near = to(&[(4.85, 0.0), (5.1, 1.0), (5.2, 1.0), (5.4, 0.0)]);
    let sx = if hit > 0.04 { (t * 75.0).sin() * 9.0 * hit } else { 0.0 } + 9.0 * near - 16.0 * to(&[(5.12, 0.0), (5.22, 1.0), (5.3, 1.0), (5.6, 0.0)]);
    let sy = 3.0 * (tc * 3.2).sin();
    let white = g.hits().any(|h| t > h && t < h + 0.09);
    let col = |c: char| if white { PURE } else {
        match c {
            'h' => 0x5BE7C4,
            'k' => blend(0x4B1F66, 0x5E1024, rage),
            'p' => blend(0x9B3FC4, 0xE0344A, rage),
            'l' => blend(0x6B2F8C, 0x8F1F33, rage),
            'e' => 0xFFF1A8,
            'r' => 0x17060C,
            _ => PURE,
        }
    };
    p.save();
    if !die {
        p.rect_a(cx - 80.0 * pop, 188.0, 160.0 * pop, 8.0, 0, 0.45);
    }
    p.shift(cx + sx, cy + sy);
    p.scale(grow, grow);
    let leg = (tc * 6.0).sin().round();
    let on = p.al;
    for (j, r) in HALF.iter().enumerate() {
        let jf = j as f32;
        let torn = !die && (rnd(step * 31.0 + jf) > 0.93 - 0.05 * rage || t < 1.4 && rnd(step * 17.0 + jf) > 0.55);
        let tear = if torn { (rnd(step + jf * 3.0) - 0.5) * 34.0 * if t < 1.4 { 1.6 } else { 1.0 } } else { 0.0 };
        for i in 0..24usize {
            let mut c = r.as_bytes()[if i < 12 { i } else { 23 - i }] as char;
            let n = (j * 24 + i) as f32;
            if c == '.' || rnd(n) > pop * 1.02 {
                continue;
            }
            let (mut x, mut y, mut s) = ((i as f32 - 12.0) * s0 + tear, (jf - 9.0) * s0, s0);
            if c == 'l' && j > 13 {
                x += leg * if i < 12 { 2.0 } else { -2.0 };
            }
            // cross eyes: the brow comes down as it gets angrier
            if c == 'e' && rage > 0.6 && j == 7 && !(if i < 12 { i < 8 } else { i > 15 }) {
                c = 'k';
            }
            p.al = on;
            if die {
                let u = t - END - 0.05 - 0.55 * rnd(n + 9.0) * (1.0 - jf / 26.0);
                if u > 0.0 {
                    let (a, v) = (rnd((i * 7 + j) as f32) * 6.28, 60.0 + 110.0 * rnd((i + j * 5) as f32));
                    x += a.cos() * v * u;
                    y += -80.0 * u * rnd((i * 3 + j) as f32) + 330.0 * u * u + a.sin() * 30.0 * u;
                    let l = 1.0 - u / 0.95;
                    if l <= 0.0 {
                        continue;
                    }
                    s = s0 * (0.35 + 0.65 * l);
                    p.al = on * (l * 2.0).min(1.0);
                }
            }
            if tear != 0.0 && !white {
                p.rect(x + if tear > 0.0 { -6.0 } else { 6.0 }, y, s, s, if i % 2 == 1 { TEAL } else { 0xFF4F9A });
            }
            p.rect(x, y, s, s, col(c));
            if c == 'p' && !white && (i * 5 + j * 3) % 11 == 0 {
                p.rect_a(x, y, s, s, PURE, 0.22);
            }
        }
    }
    p.back();
    // loose bits of it, all round
    if !die {
        for i in 0..7 {
            let n = step + i as f32 * 13.0;
            p.with(|p| {
                p.al *= pop * 0.9;
                p.px(20.0 + 210.0 * rnd(n), 40.0 + 140.0 * rnd(n + 3.0), 1.6 + rnd(n + 1.0), [TEAL, 0xFF4F9A, PURE][i % 3]);
            });
        }
    }
}

fn mark(p: &mut Pen, s: &str, u: f32, x: f32, y: f32, col: C) {
    if !(0.0..=0.95).contains(&u) {
        return;
    }
    let k = cl(u / 0.16);
    p.with(|p| {
        p.al = 1.0 - ease((u - 0.6) / 0.35);
        p.big(s, x, y - 26.0 * (1.0 - (1.0 - k).powi(3)) - 10.0 * u, 4.0 + 4.0 * ease(k), col, Mid);
    });
}
fn disc(p: &mut Pen, x: f32, y: f32, r: f32) {
    p.disc_a(x, y, r * 1.5, VIO, 4.0, 0.28);
    p.disc(x, y, r, VIO, 4.0);
    p.disc(x, y, r * 0.55, PURE, 4.0);
}

/// The weapons go with the eyes of whoever has them. Where two share a pair of hands they change over, and `up` is how much
/// of this one is there.
fn weapons(p: &mut Pen, a: &At, g: &Plan, last: f32) {
    let (t, tc) = (a.t, a.c);
    let q = |l: &[(f32, f32)]| keys(t, l);
    let show = q(&[(1.2, 0.0), (1.55, 1.0), (8.55, 1.0), (8.95, 0.0)]);
    if show <= 0.0 {
        return;
    }
    // (a real update waits a while just when they change back: it's done a little sooner then)
    let soon = if a.real { 0.25 } else { 0.0 };
    let (down, again) = (6.45 - soon, 6.7 - soon);
    let up = |arm: Arm| match arm {
        _ if g.n > 3 => 1.0,
        Arm::Staff if g.n == 3 => 1.0,
        Arm::Sword if g.n == 2 => 1.0 - q(&[(3.05, 0.0), (3.3, 1.0), (again, 1.0), (again + 0.25, 0.0)]),
        Arm::Sword => 1.0 - q(&[(4.7, 0.0), (4.95, 1.0), (again, 1.0), (again + 0.25, 0.0)]),
        Arm::Staff => q(&[(3.3, 0.0), (3.55, 1.0), (4.75, 1.0), (4.95, 0.0), (again, 0.0), (again + 0.25, 1.0)]),
        _ => q(&[(4.95, 0.0), (5.15, 1.0), (down, 1.0), (down + 0.25, 0.0)]),
    };
    let on = p.al;
    for (who, arm, go) in g.blows.iter().map(|b| (b.who, b.arm, b.go)).chain([(g.sh, Arm::Shield, 0.0)]) {
        let there = up(arm);
        // (they reach into the next window, and no further)
        if there <= 0.01 || !(who..=who + 1).contains(&a.i) || g.n < 4 && who != a.i {
            continue;
        }
        let e = pose(g, t, who);
        let (left, bob, lift) = (who as f32 * 250.0, 2.5 * (tc * 3.0 + who as f32).sin(), 60.0 * (1.0 - show));
        let at = |x: f32, y: f32| (left + x + e.x + 13.0, y + e.y - 17.0 + bob + lift + 70.0 * (1.0 - there));
        p.al = on * show * there;
        // one swing of it, and one more all together
        let spin = |r: f32| q(&[(go - 0.4, r), (go - 0.1, r - 0.9), (go - 0.02, r - 0.9), (go + 0.12, r + 1.35), (go + 0.35, r + 1.35), (go + 0.75, r), (6.95, r), (7.4, r - 0.9), (7.5, r - 0.9), (7.64, r + 1.25), (7.95, r + 1.25), (8.3, r)]);
        let ready = q(&[(go - 0.4, 0.0), (go - 0.05, 1.0), (go + 0.03, 1.0), (go + 0.1, 0.0)]);
        let lit = |c: C| (last > 0.05).then_some(c);
        match arm {
            Arm::Sword => {
                let sw = if g.n < 5 { q(&[(1.9, 0.15), (2.2, -0.75), (2.28, -0.75), (2.42, 1.5), (2.65, 1.5), (3.05, 0.15), (6.95, 0.15), (7.4, -0.75), (7.5, -0.75), (7.64, 1.4), (7.95, 1.4), (8.3, 0.15)]) } else { spin(0.15) };
                weapon(p, &SWORD, &STEEL, at(205.0, 165.0), 4.6, sw, (t > 6.9 && t < 8.0).then_some(0x7FE0A8));
            }
            Arm::Staff => {
                let o = go - 3.95;
                let charge = keys(t - o, &[(3.55, 0.0), (3.9, 1.0), (3.98, 1.0), (4.05, 0.0)]).max(last);
                let st = 0.12 + 0.3 * keys(t - o, &[(3.95, 0.0), (4.05, 1.0), (4.25, 1.0), (4.6, 0.0)]) - 0.12 * charge;
                // (at the end the only one fighting has one in each hand)
                let (x, y) = at(if g.n == 2 && t > 5.5 { 49.0 } else { 209.0 }, 168.0);
                weapon(p, &STAFF, &MAGIC, (x, y - 10.0 * charge), 5.0, st, (charge > 0.05).then_some(VIO));
            }
            Arm::Bow => {
                let ((x, y), pull) = (at(203.0, 150.0), 14.0 * ready.max(last));
                weapon(p, &BOW, &WOOD, (x, y + 22.0), 6.0, 0.0, lit(a.hue(who)));
                if !(go..=go + 0.45).contains(&t) {
                    p.rect(x - 20.0 - pull, y - 2.0, 38.0 + pull * 0.4, 4.0, STRING);
                    p.rect(x - 24.0 - pull, y - 5.0, 8.0, 10.0, a.hue(who));
                    p.rect(x + 16.0 - pull * 0.6, y - 5.0, 6.0, 10.0, GOLD);
                }
            }
            Arm::Hammer => weapon(p, &HAMMER, &HEAVY, at(203.0, 170.0), 5.4, spin(0.1), lit(a.hue(who))),
            Arm::Rang => {
                if !(go..=go + 0.62).contains(&t) {
                    let rot = if t < go { -1.2 * ready } else if t > 6.9 && t < 7.6 { last * TAU * 2.0 * (t - 6.9) } else { 0.0 };
                    weapon(p, &RANG, &CURVE, at(205.0, 158.0 - 8.0 * ready), 6.0, rot, lit(a.hue(who)));
                }
            }
            Arm::Horn => weapon(p, &HORN, &BLARE, at(203.0, 150.0 - 8.0 * ready), 5.6 * (1.0 + 0.15 * ready), -0.25 - 0.25 * ready, lit(a.hue(who))),
            Arm::Shield => {
                let up = keys(t - g.late, &[(5.1, 0.0), (5.35, 1.0), (6.2, 1.0), (6.6, 0.0)]);
                let lit = t > g.block && t < g.block + 0.6 || last > 0.05;
                weapon(p, &SHIELD, &GUARD, (left + 212.0 + e.x * 0.6 + 10.0 + 6.0 * up, at(0.0, 172.0).1 - 12.0 * up), 5.0 + 0.9 * up, 0.0, lit.then_some(0x94BEFF));
            }
        }
    }
    p.al = on;
}

/// What flies at the bug (which is at `bx`) when it's someone's turn.
fn flies(p: &mut Pen, a: &At, b: &Blow, bx: f32) {
    let t = a.t;
    let x0 = b.who as f32 * 250.0;
    let path = |u: f32, x0: f32, x1: f32, y0: f32, top: f32| (mix(x0, x1, u), mix(y0, 118.0, u) - top * (PI * u).sin());
    let from = b.go + if b.arm == Arm::Sword { 0.06 } else { 0.05 };
    let u = (t - from) / (b.hit - from);
    let on = u > 0.0 && u < 1.0;
    match b.arm {
        Arm::Sword if on => {
            for i in (0..4).rev() {
                let v = u - i as f32 * 0.05;
                if v > 0.0 {
                    let (x, y) = path(v, x0 + 235.0, bx - 15.0, 120.0, ((bx - x0) * 0.07).min(52.0));
                    p.al = if i > 0 { 0.16 } else { 1.0 };
                    for j in -8..=8 {
                        let (j, s) = (j as f32, 3.6);
                        let (w, bx) = ((5.0 * (1.0 - (j / 9.0).powi(2))).round(), (-j * j * 0.32).round());
                        p.rect(x + (bx - w) * s, y + j * s, w * s, s, 0x7FE0A8);
                        p.rect(x + (bx - 1.5) * s, y + j * s, 1.5 * s, s, PURE);
                    }
                }
            }
        }
        Arm::Staff => {
            let (ox, tt) = (x0 + 220.0, t - b.go + 3.95);
            if tt > 3.6 && tt < 4.0 {
                let k = (tt - 3.6) / 0.4;
                disc(p, ox, 72.0, 6.0 + 10.0 * k);
                for i in 0..8 {
                    let i = i as f32;
                    let (a, r) = (i * 0.785 + tt * 5.0, 46.0 * (1.0 - (k * 1.6 + i / 8.0) % 1.0));
                    p.px(ox + a.cos() * r, 72.0 + a.sin() * r, 1.0, if i % 2.0 == 1.0 { PURE } else { VIO });
                }
            }
            if on {
                for i in 1..9 {
                    let v = u - i as f32 * 0.045;
                    if v > 0.0 {
                        let (x, y) = path(v, ox, bx - 10.0, 72.0, 24.0);
                        p.px(x, y + (rnd(i as f32) - 0.5) * 18.0, 1.5, if i % 2 == 1 { VIO } else { PURE });
                    }
                }
                let (x, y) = path(u, ox, bx - 10.0, 72.0, 24.0);
                disc(p, x, y, 17.0);
            }
        }
        Arm::Bow if on => {
            for i in (0..7).rev() {
                let v = u - i as f32 * 0.03;
                if v < 0.0 {
                    continue;
                }
                let (x, y) = path(v, x0 + 230.0, bx - 10.0, 135.0, 16.0);
                p.al = if i > 0 { 0.35 * (1.0 - i as f32 / 7.0) } else { 1.0 };
                p.rect(x - 46.0, y - 3.0, 46.0, 6.0, if i > 0 { a.hue(b.who) } else { STRING });
                if i == 0 {
                    p.rect(x, y - 7.0, 8.0, 14.0, GOLD);
                    p.rect(x + 8.0, y - 3.0, 6.0, 6.0, GOLD);
                    p.rect(x - 54.0, y - 8.0, 12.0, 16.0, a.hue(b.who));
                }
            }
        }
        // the ground jumps, all the way there
        Arm::Hammer if u > 0.0 && u < 1.25 => {
            let head = mix(x0 + 225.0, bx - 20.0, u.min(1.0));
            for i in 0..16 {
                let (x, q) = (head - i as f32 * 13.0, 1.0 - i as f32 / 16.0);
                if x < x0 + 215.0 {
                    break;
                }
                let h = (16.0 + 34.0 * rnd(i as f32 + (t * 24.0).floor())) * q * cl((1.25 - u) * 4.0);
                p.al = q;
                p.rect(x, 186.0 - h, 9.0, h, if i % 3 > 0 { a.hue(b.who) } else { PURE });
                p.rect(x, 184.0, 11.0, 5.0, 0x6A4A9A);
            }
        }
        // there and back
        Arm::Rang if t > b.go && t < b.go + 0.62 => {
            let v = (t - b.go) / 0.62;
            let out = v < 0.48;
            let m = if out { v / 0.48 } else { 1.0 - (v - 0.48) / 0.52 };
            for i in (0..6).rev() {
                let n = i as f32;
                let m = cl(m - 0.035 * if out { n } else { -n });
                let (x, y) = (mix(x0 + 225.0, bx - 15.0, m), mix(135.0, 118.0, m) + if out { -46.0 } else { 34.0 } * (PI * m).sin());
                p.al = if i > 0 { 0.3 * (1.0 - n / 6.0) } else { 1.0 };
                weapon(p, &RANG, &CURVE, (x, y + 18.0), 6.0, t * 26.0 - n * 0.5, None);
            }
        }
        Arm::Horn => {
            for i in 0..4 {
                let v = u - i as f32 * 0.13;
                if v > 0.0 && v < 1.0 {
                    let (x, r) = (mix(x0 + 225.0, bx - 20.0, v), 16.0 + 34.0 * v);
                    p.al = 1.0 - 0.6 * v;
                    for n in -7..=7 {
                        let w = n as f32 * 0.14;
                        p.px(x - r + w.cos() * r * 1.3, mix(125.0, 118.0, v) + w.sin() * r * 1.3, 1.5, if n % 2 != 0 { PURE } else { a.hue(b.who) });
                    }
                }
            }
        }
        _ => {}
    }
    p.al = 1.0;
}

fn draw(p: &mut Pen, a: &At) {
    let (t, tc) = (a.t, a.c);
    let q = |l: &[(f32, f32)]| keys(t, l);
    let on = q(&[(0.25, 0.0), (0.8, 1.0), (10.7, 1.0), (11.25, 0.0)]);
    let last = q(&[(6.85, 0.0), (7.5, 1.0), (7.85, 1.0), (8.1, 0.0)]);
    let g = &Plan::of(a.who.len());
    let (n, sx) = (g.n, g.sh as f32 * 250.0);
    // the middle of the bug, and how wide they all are
    let (bx, all) = (g.h as f32 * 250.0 + 125.0, n as f32 * 250.0);
    p.with(|p| {
        p.al = on;
        room(p, a.i);
    });
    a.eyes(p, a.i, pose(g, t, a.i));
    if a.i == g.h {
        p.with(|p| {
            p.al = on;
            bug(p, g, t, tc);
        });
    }
    // ---- over all of them
    p.shift(a.i as f32 * -250.0, 0.0);
    // (a torch between each two, not by the bug; the ones behind the words at the end go out for them)
    let away = 1.0 - q(&[(8.6, 0.0), (8.85, 1.0), (10.5, 1.0), (10.7, 0.0)]);
    for i in 1..n.max(3) - 1 {
        let x = if n == 2 { 26.0 } else { i as f32 * 250.0 };
        p.al = on * if n > 2 && (x - all / 2.0).abs() < 200.0 { away } else { 1.0 };
        torch(p, x, tc);
    }
    p.al = 1.0;
    weapons(p, a, g, last);
    p.al = 1.0;
    // ---- what flies
    for b in &g.blows {
        flies(p, a, b, bx);
    }
    // the crash: a wall of broken pixels one way, then back again
    let wall = |p: &mut Pen, x: f32, k: f32| {
        let s = (t * 24.0).floor();
        p.al = 0.9;
        for i in 0..30 {
            let i = i as f32;
            let w = 10.0 + 34.0 * rnd(i * 3.0 + s);
            p.rect(x - w / 2.0 + 14.0 * (i * 0.6 + t * 9.0).sin(), 60.0 + 4.2 * i, w, 4.4, [0xFF4F9A, TEAL, 0xFFE04A, 0xE0344A][(4.0 * rnd(i + s)) as usize % 4]);
        }
        p.al = 0.6;
        for i in 0..14 {
            let i = i as f32;
            p.px(x + k * (20.0 + 70.0 * rnd(i + s)), 60.0 + 125.0 * rnd(i * 5.0 + s), 1.5, 0xFF4F9A);
        }
        p.al = 1.0;
    };
    if t > g.crash && t < g.block {
        wall(p, mix(bx - 55.0, sx + 242.0, ease((t - g.crash) / (g.block - g.crash))), 1.0);
    }
    if t > g.block + 0.06 && t < g.back {
        wall(p, mix(sx + 245.0, bx - 10.0, ease((t - g.block - 0.06) / (g.back - g.block - 0.06))), -1.0);
    }
    if t > g.block && t < g.block + 0.5 {
        let u = (t - g.block) / 0.5;
        p.al = 1.0 - u;
        for i in 0..16 {
            let (a, r) = (i as f32 * 0.393, 20.0 + 70.0 * u);
            p.px(sx + 244.0 + a.cos() * r, 125.0 + a.sin() * r, 1.8, if i % 2 == 1 { PURE } else { 0x94BEFF });
        }
        p.al = 1.0;
    }
    // all at once: they meet in the air. (Each one's colour, where it starts, and which line it is from the middle.)
    if t > 7.0 && t < 8.12 {
        let beams: Vec<(C, f32, f32)> = if n == 2 {
            vec![(0x7FE0A8, 215.0, -1.0), (VIO, 60.0, 0.0), (0x94BEFF, 212.0, 1.0)]
        } else {
            (0..g.h).map(|i| {
                let arm = g.blows.iter().find(|b| b.who == i).map_or(Arm::Shield, |b| b.arm);
                let (c, x) = match arm {
                    Arm::Sword => (0x7FE0A8, 215.0),
                    Arm::Staff => (VIO, 220.0),
                    Arm::Shield => (0x94BEFF, 212.0),
                    _ => (a.hue(i), 215.0),
                };
                (c, i as f32 * 250.0 + x, i as f32 - (g.h as f32 - 1.0) / 2.0)
            }).collect()
        };
        if t < 7.6 {
            let k = (t - 7.0) / 0.6;
            for (c, x, _) in &beams {
                for j in 0..7 {
                    let j = j as f32;
                    let (a, r) = (j * 0.9 + t * 6.0, 40.0 * (1.0 - (k * 2.0 + j / 7.0) % 1.0));
                    p.px(x + a.cos() * r, 95.0 + a.sin() * r, 1.1, *c);
                }
            }
        }
        if t > 7.6 {
            let head = mix(if n == 2 { 60.0 } else { 215.0 }, bx, ph(t, 7.6, FIN));
            let apart = if g.h > 4 { 36.0 / g.h as f32 } else { 9.0 };
            p.al = 1.0 - ease((t - 8.0) / 0.12);
            // (only as much of it as there is in this window)
            let (left, right) = (a.i as f32 * 250.0 - 10.0, a.i as f32 * 250.0 + 255.0);
            for (c, x0, s) in &beams {
                let mut x = x0 + ((left - x0) / 5.0).floor().max(0.0) * 5.0;
                while x < head.min(right) {
                    let y = mix(95.0, 118.0, cl((x - x0) / 130.0)) + s * apart + 3.0 * (x * 0.08 - t * 40.0 + s).sin();
                    let y = (y / 5.0).round() * 5.0;
                    p.rect(x, y - 5.0, 5.0, 11.0, *c);
                    p.rect(x, y - 2.0, 5.0, 4.0, PURE);
                    x += 5.0;
                }
            }
            p.disc(head, 118.0, 20.0, PURE, 5.0);
        }
        p.al = 1.0;
    }
    let end = g.many() - 1;
    for (i, h) in g.hits().enumerate() {
        let u = if n < 5 || i == end { t - h } else { age(a, n, h) } / 0.45;
        if u > 0.0 && u < 1.0 {
            p.al = 1.0 - u;
            for k in 0..18 {
                let (a, r) = (k as f32 * 0.349 + i as f32, (30.0 + 80.0 * rnd((k + i * 20) as f32)) * (1.0 - (1.0 - u).powi(2)));
                p.px(bx + a.cos() * r, 118.0 + a.sin() * r * 0.9, 2.0, [GOLD, PURE, 0xFF9E8C][k % 3]);
            }
            p.al = 1.0;
        }
    }
    let part = format!("-{}", (100.0 / g.many() as f32).round());
    for (i, h) in g.hits().enumerate() {
        if i == end {
            mark(p, "-9999", t - h, bx, 96.0, RED);
        } else {
            // (many come so close together that they take a side each)
            let side = if n > 5 && i < g.blows.len() { if i % 2 == 1 { 62.0 } else { -62.0 } } else { 0.0 };
            mark(p, &part, age(a, n, h), bx + side, 96.0, GOLD);
        }
    }
    mark(p, "BLOCK!", if n < 5 { t - g.block } else { age(a, n, g.block) }, sx + 125.0, if n < 4 { 94.0 } else { 74.0 }, 0x94BEFF);
    if n > 5 {
        // (too quick for a line each in the box of words)
        for b in &g.blows {
            let s = match b.arm {
                Arm::Sword => "SLASH!",
                Arm::Staff => "PATCH!",
                Arm::Bow => "TWANG!",
                Arm::Hammer => "STAMP!",
                Arm::Rang => "WHOOSH!",
                _ => "TOOT!",
            };
            mark(p, s, age(a, n, b.go), b.who as f32 * 250.0 + 125.0, 66.0, if b.arm == Arm::Staff { VIO } else { a.hue(b.who) });
        }
    }
    // ---- names, and the bug's own bar
    p.al = on;
    for i in 0..g.h {
        let x = i as f32 * 250.0 + 125.0;
        a.name(p, i, x, 206.0, 3.0);
        for k in 0..3 {
            p.art(&HEART, &[('r', 0xFF5B6B)], x - 28.0 + k as f32 * 21.0, 227.0, 2.6, false);
        }
    }
    let bn = q(&[(1.3, 0.0), (1.6, 1.0), (8.0, 1.0), (8.35, 0.0)]);
    p.al = bn;
    p.word("BUG", bx, 206.0, 3.0, 0xFF9E8C, Mid);
    // (it's hurt by each of their turns, whatever the update is up to in between)
    let hurt = g.hurt(t);
    p.rect(bx - 63.0, 226.0, 126.0, 13.0, WHITE);
    p.rect(bx - 61.0, 228.0, 122.0, 9.0, 0);
    p.rect(bx - 60.0, 229.0, (120.0 * (1.0 - hurt) / 4.0).round() * 4.0, 7.0, if hurt > 0.7 { RED } else if hurt > 0.4 { GOLD } else { 0x4BE08A });
    p.al = on * (1.0 - bn);
    if !(1.3..=8.3).contains(&t) {
        a.name(p, g.h, bx, 206.0, 3.0);
    }
    p.al = 1.0;
    // ---- the box of words
    // (where the windows are small its letters are larger)
    let big = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.13, 1.327, 1.4][n];
    for (line, from, to) in says(g) {
        if t < from || t > to {
            continue;
        }
        let s = line.told(a, g);
        let w = wide(&s, 4.0) + 44.0;
        let (k, x) = (ease((t - from) / 0.12).min(1.0 - ease((t - to + 0.1) / 0.1)), -w / 2.0);
        // (from five on a real update may wait at the bug's line: all of it is there by then)
        let quick = if a.real && n > 4 && line == Line::Crash { 0.014 } else { 0.022 };
        p.with(|p| {
            p.shift((g.h as f32 * 125.0).max(250.0), -60.0 * (1.0 - k));
            p.scale(big, big);
            p.rect(x + 5.0, 8.0, w - 10.0, 42.0, VIO);
            p.rect(x, 13.0, w, 32.0, VIO);
            p.rect(x + 5.0, 13.0, w - 10.0, 32.0, DUSK);
            p.rect(x + 9.0, 16.0, w - 18.0, 26.0, SHELL);
            let told: String = s.chars().take(((t - from) / quick) as usize).collect();
            p.word(&told, x + 22.0, 19.0, 4.0, DUSK, Left);
        });
    }
    if t > 8.75 && t < 10.95 {
        for (s, y, px, c, f) in [("BUG DEFEATED", if n > 5 { 10.0 } else { 16.0 }, if n > 5 { 9.0 } else { 8.0 }, VIO, 0.0), (a.to, if n > 5 { 61.0 } else { 60.0 }, if n > 5 { 6.0 } else { 5.0 }, WHITE, 12.0)] {
            let w = wide(s, px);
            for (i, ch) in s.chars().enumerate() {
                let u = t - 8.75 - (f + i as f32) * 0.045;
                if u < 0.0 {
                    continue;
                }
                let hop = (1.0 - cl(u / 0.26)).powi(2) * -90.0 - 9.0 * hill(u, 0.2, 0.5);
                p.al = 1.0 - ease((t - 10.45) / 0.35);
                p.big(ch.encode_utf8(&mut [0; 4]), all / 2.0 - w / 2.0 + i as f32 * 4.0 * px, y + hop, px, c, Left);
            }
        }
        for i in 0..(11.5 * n as f32).round() as usize {
            let n = i as f32;
            let u = (t - 8.75) * (0.45 + 0.4 * rnd(n)) - 0.15 * rnd(n + 8.0);
            if u > 0.0 && u < 1.0 {
                p.al = 1.0 - u;
                p.px(all * rnd(n + 21.0), 40.0 + 190.0 * u + 16.0 * (u * 8.0 + n).sin(), 1.6, [TEAL, VIO, GOLD, PURE][i % 4]);
            }
        }
        p.al = 1.0;
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Line {
    In,
    Turn(usize),
    /// too many turns to tell of each
    Turns,
    Crash,
    Back,
    All,
}
/// What the box says, and from when to when.
fn says(g: &Plan) -> Vec<(Line, f32, f32)> {
    let late = g.late;
    let mut l = vec![(Line::In, 1.15, 2.05)];
    match g.n {
        ..=4 => l.extend([(Line::Turn(0), 2.1, 3.45), (Line::Turn(1), 3.5, 4.75)]),
        5 => l.extend([(Line::Turn(0), 2.1, 2.95), (Line::Turn(1), 2.98, 4.0), (Line::Turn(2), 4.03, 4.78)]),
        _ => l.push((Line::Turns, 2.08, 2.88)),
    }
    l.extend([(Line::Crash, 4.8 + late, 5.6 + late), (Line::Back, 5.62 + late, 6.75 + late * 0.6), (Line::All, 6.8 + late * 0.6, 7.95)]);
    l
}
impl Line {
    fn told(self, a: &At, g: &Plan) -> String {
        let who = |i: usize| a.called(i, 10);
        match self {
            Line::In => "A BUG GOT IN!".into(),
            Line::Turn(i) => g.blows.get(i).map_or(String::new(), |b| who(b.who) + match b.arm {
                Arm::Sword if g.n > 4 => " SWINGS!",
                Arm::Sword => " SWINGS THE SWORD!",
                Arm::Staff => " CASTS PATCH!",
                _ => " SHOOTS!",
            }),
            Line::Turns => "EVERYONE TAKES A TURN!".into(),
            Line::Crash => "THE BUG USES CRASH!".into(),
            Line::Back => format!("{} SENDS IT BACK!", who(g.sh)),
            Line::All if g.n == 2 => "NOW EVERYTHING AT ONCE!".into(),
            Line::All => "NOW ALL TOGETHER!".into(),
        }
    }
}

fn sound(b: &mut Beat, n: usize) {
    use super::Noise::*;
    let g = Plan::of(n);
    for i in 0..7 {
        let n = i as f32;
        b.at(0.75 + n * 0.07, 200.0 + 900.0 * rnd(n), 90.0 + 500.0 * rnd(n + 5.0), 60, 0.16, if i % 2 == 1 { Square } else { Hiss });
    }
    b.at(1.35, 150.0, 55.0, 650, 0.26, Square);
    b.at(1.35, 700.0, 200.0, 600, 0.2, Hiss);
    for (_, from, _) in says(&g) {
        for i in 0..3 {
            b.at(from + 0.05 + i as f32 * 0.06, 880.0, 880.0, 28, 0.07, Square);
        }
    }
    for w in &g.blows {
        let go = w.go;
        match w.arm {
            Arm::Sword => {
                b.at(go + 0.05, 500.0, 1700.0, 170, 0.16, Hiss);
                b.at(go + 0.15, 900.0, 2200.0, 240, 0.12, Sine);
            }
            Arm::Staff => {
                for i in 0..4 {
                    let f = 523.0 * 2f32.powf(i as f32 / 4.0);
                    b.at(go - 0.35 + i as f32 * 0.09, f, f, 110, 0.1, Square);
                }
                b.at(go + 0.03, 600.0, 1600.0, 260, 0.16, Sine);
            }
            Arm::Bow => {
                b.at(go - 0.2, 180.0, 420.0, 160, 0.1, Square);
                b.at(go, 1900.0, 700.0, 200, 0.18, Hiss);
            }
            Arm::Hammer => {
                b.at(go, 150.0, 45.0, 260, 0.3, Sine);
                b.at(go, 500.0, 90.0, 240, 0.2, Hiss);
            }
            Arm::Rang => {
                for i in 0..4 {
                    b.at(go + i as f32 * 0.08, 900.0 + 120.0 * i as f32, 500.0, 70, 0.12, Hiss);
                }
            }
            _ => {
                b.at(go - 0.05, 392.0, 392.0, 110, 0.12, Square);
                b.at(go + 0.07, 587.0, 587.0, 200, 0.12, Square);
            }
        }
    }
    b.at(4.85 + g.late, 110.0, 220.0, 420, 0.22, Square);
    b.at(g.crash, 1500.0, 250.0, 520, 0.2, Hiss);
    b.at(g.crash, 420.0, 120.0, 500, 0.16, Square);
    b.at(g.block, 1800.0, 900.0, 130, 0.24, Square);
    b.at(g.block, 2600.0, 1300.0, 90, 0.2, Hiss);
    b.at(g.block + 0.08, 500.0, 1500.0, 380, 0.16, Sine);
    b.at(6.85, 200.0, 900.0, 800, 0.16, Sine);
    b.at(6.85, 100.0, 450.0, 800, 0.1, Square);
    b.at(7.6, 700.0, 2400.0, 340, 0.2, Hiss);
    // (more of them: each a little quieter)
    let quiet = if n > 4 { 0.85 } else { 1.0 };
    for (i, h) in g.hits().enumerate() {
        b.at(h, 1300.0 + 300.0 * i.min(3) as f32, 150.0, 280, 0.26 * quiet, Hiss);
        b.at(h, 260.0, 70.0, 230, 0.24 * quiet, Square);
    }
    b.at(7.97, 330.0, 45.0, 900, 0.28, Sine);
    for i in 0..6 {
        b.at(8.15 + i as f32 * 0.1, 900.0 - 110.0 * i as f32, 300.0, 60, 0.16, Hiss);
    }
}
