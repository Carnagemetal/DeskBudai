//! Fridge Magnets: a reminder is due. The chat turns into a fridge door, and the letters on it sort themselves out into the message.
//! All but one: the leader pops round to put that right. Then the door swings open, on a bottle and a moth.
//!
//! The magnets spell the reminder itself if it's short. If it isn't, they spell its heading, and hold up a note with all of it.

use super::a04::{idle, swing};
use super::a04b::{PART, Part, cut, row};
use super::a04d::{by_letters, squares};
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine};
use crate::grp::update::theme::gear::leaf;

/// The odd letter is put right; the button; the door opens, and shuts.
const TURN: f64 = 3.35;
const PRESS: f64 = 4.95;
const OPEN: f64 = 5.35;
const SHUT: f64 = 6.75;
const WAIT: (f64, f64) = (4.62, 4.88);

pub const SCENE: Scene = Scene {
    id: "A5C",
    name: "Fridge Magnets",
    when: When::Reminder,
    len: |_| 8.6,
    wait: Some(WAIT),
    read: 1.8,
    sounds: |cx| {
        let l = Door::new(&cx.said).letters;
        let mut n = thud(0.58);
        n.extend(l.iter().map(|l| (l.from * 1000.0 + 520.0, 1400.0, 700.0, 45.0, 0.17, Sine)));
        n.extend(l.iter().map(|l| (l.from * 1000.0, 300.0, 500.0, 420.0, 0.03, Hiss)));
        n.extend([(TURN * 1000.0, 400.0, 800.0, 380.0, 0.08, Hiss), (TURN * 1000.0 + 480.0, 1600.0, 900.0, 50.0, 0.18, Sine)]);
        n.extend(bing_at(TURN + 0.6, 784.0));
        n.extend(pop(PRESS));
        n.extend([(OPEN * 1000.0, 180.0, 420.0, 200.0, 0.13, Hiss), (OPEN * 1000.0 + 150.0, 120.0, 118.0, 1300.0, 0.07, Sine)]);
        n.extend((0..8).map(|i| (5900.0 + i as f64 * 90.0, 240.0, 200.0, 40.0, 0.05, Hiss)));
        n.extend(thud(SHUT + 0.1));
        n
    },
    sample: || Said::new("REMINDER", "Buy milk\nBefore the shop shuts at 20:00", &["Done", "Later"], false),
    paint,
    words: |t, _, g| {
        let s = closed(t);
        g.alpha(if t < 1.0 { 1.0 - ease((s - 0.55) / 0.4) } else { 1.0 - there(t) });
        g.shift(if t < 1.0 { -420.0 * s * s } else { 0.0 }, 0.0);
        g.all();
    },
    actor,
    team: Some(team),
    mid: Some(note),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(1.15, 0.0), (1.5, 1.0), (PRESS + 0.25, 1.0), (PRESS + 0.4, 0.0)]);
        if k > 0.0 {
            g.alpha(k);
            let print = crate::chat::fit(&Door::new(&cx.said).print, 14.0, 344.0);
            g.text(&print, 24.0, 156.0, true, 14.0, 0x24433A, Al::Left);
            row(g, 210.0, 392.0, 290.0, cx.press(t, PRESS, PRESS + 0.28), t < PRESS);
        }
    }),
    ..USUAL
};

/// How far the door is shut (in the end it's open a crack at its edge), and how much of the fridge there is.
fn closed(t: f64) -> f64 {
    keys(t, &[(0.12, 0.0), (0.6, 1.0), (OPEN, 1.0), (OPEN + 0.45, 0.09)])
}
fn there(t: f64) -> f64 {
    keys(t, &[(0.1, 0.0), (0.3, 1.0), (SHUT, 1.0), (SHUT + 0.6, 0.0)])
}

// ---- the magnets

/// What each letter looks like, six squares by ten.
const SHAPES: [(char, &str); 26] = [
    ('A', ".####./######/##..##/##..##/##..##/######/######/##..##/##..##/##..##"),
    ('B', "#####./######/##..##/##..##/#####./#####./##..##/##..##/######/#####."),
    ('C', ".####./######/##..##/##..../##..../##..../##..../##..##/######/.####."),
    ('D', "#####./######/##..##/##..##/##..##/##..##/##..##/##..##/######/#####."),
    ('E', "######/######/##..../##..../#####./#####./##..../##..../######/######"),
    ('F', "######/######/##..../##..../#####./#####./##..../##..../##..../##...."),
    ('G', ".####./######/##..../##..../##.###/##.###/##..##/##..##/######/.####."),
    ('H', "##..##/##..##/##..##/##..##/######/######/##..##/##..##/##..##/##..##"),
    ('I', "######/######/..##../..##../..##../..##../..##../..##../######/######"),
    ('J', "....##/....##/....##/....##/....##/....##/##..##/##..##/######/.####."),
    ('K', "##..##/##..##/##.##./####../###.../###.../####../##.##./##..##/##..##"),
    ('L', "##..../##..../##..../##..../##..../##..../##..../##..../######/######"),
    ('M', "#....#/##..##/######/######/######/##..##/##..##/##..##/##..##/##..##"),
    ('N', "##..##/###.##/###.##/######/######/##.###/##.###/##..##/##..##/##..##"),
    ('O', ".####./######/##..##/##..##/##..##/##..##/##..##/##..##/######/.####."),
    ('P', "#####./######/##..##/##..##/######/#####./##..../##..../##..../##...."),
    ('Q', ".####./######/##..##/##..##/##..##/##..##/##.###/######/.#####/....##"),
    ('R', "#####./######/##..##/##..##/######/#####./####../##.##./##..##/##..##"),
    ('S', ".#####/######/##..../##..../#####./.#####/....##/....##/######/#####."),
    ('T', "######/######/..##../..##../..##../..##../..##../..##../..##../..##.."),
    ('U', "##..##/##..##/##..##/##..##/##..##/##..##/##..##/##..##/######/.####."),
    ('V', "##..##/##..##/##..##/##..##/##..##/##..##/##..##/.####./.####./..##.."),
    ('W', "##..##/##..##/##..##/##..##/##..##/######/######/######/##..##/#....#"),
    ('X', "##..##/##..##/.####./.####./..##../..##../.####./.####./##..##/##..##"),
    ('Y', "##..##/##..##/##..##/##..##/######/.####./..##../..##../..##../..##.."),
    ('Z', "######/######/....##/...##./..###./.###../.##.../##..../######/######"),
];
/// Which of its squares a letter has. What isn't above is one of the square letters, twice as big.
fn shape(c: char) -> [[bool; 6]; 10] {
    let mut out = [[false; 6]; 10];
    if let Some((_, rows)) = SHAPES.iter().find(|s| s.0 == c) {
        for (to, row) in out.iter_mut().zip(rows.split('/')) {
            for (to, c) in to.iter_mut().zip(row.chars()) {
                *to = c == '#';
            }
        }
        return out;
    }
    let mut l = Px::new(3, 5);
    l.words(&c.to_string(), 1.5, 0.0, 1.0, 0xFFFFFF, None, flat);
    for (j, row) in out.iter_mut().enumerate() {
        for (i, to) in row.iter_mut().enumerate() {
            *to = l.get((i / 2) as f64, (j / 2) as f64).is_some();
        }
    }
    out
}
#[derive(Clone, Copy)]
struct Magnet {
    c: char,
    /// its corner, when it's in its place; where it was before; and when it sets off
    x: f64,
    y: f64,
    was: (f64, f64),
    from: f64,
    col: C,
}
/// What's on the door.
struct Door {
    letters: Vec<Magnet>,
    /// how big a square of theirs is
    big: f64,
    /// the line that's printed over them
    print: String,
    /// the reminder is on a note, not in magnets
    note: bool,
}
impl Door {
    fn new(said: &Said) -> Door {
        let (first, rest) = said.text.trim().split_once('\n').unwrap_or((said.text.trim(), ""));
        // (as big as they fit: at most so many letters to a line, so many lines)
        let fits = |s: &str| {
            let s = squares(s).filter(|s| !s.is_empty())?;
            [(3.0, 5, 2), (2.0, 8, 3)].into_iter().find_map(|(big, most, lines)| {
                let l = by_letters(&s, most);
                (l.len() <= lines && s.split(' ').all(|w| w.chars().count() <= most)).then_some((big, l))
            })
        };
        let head = said.head.to_uppercase();
        let (big, lines, print, note) = match fits(first) {
            Some((big, l)) if rest.is_empty() => (big, l, head, false),
            Some((big, l)) => (big, l, format!("{head}: {}", rest.replace('\n', " ").to_uppercase()), false),
            None => {
                let whole = squares(&said.head).filter(|h| !h.is_empty() && h.chars().count() <= 8);
                let print = if whole.is_some() { String::new() } else { head };
                (2.0, vec![whole.unwrap_or_else(|| "NOTE".into())], print, true)
            }
        };
        let (wide, tall, mid, top) = if big > 2.0 { (24.0, 36.0, 80.0, 68.0) } else { (15.0, 24.0, 74.0, if note { 60.0 } else { 62.0 }) };
        const COLS: [C; 7] = [0xE2483D, 0x2F8FE0, 0xF0A81E, 0x28A768, 0x8A5AE0, 0xE0508E, 0xE8761E];
        const WAS: [(f64, f64); 7] = [(22.0, 120.0), (132.0, 150.0), (92.0, 96.0), (118.0, 70.0), (14.0, 64.0), (60.0, 152.0), (70.0, 60.0)];
        let mut letters = vec![];
        for (j, l) in lines.iter().enumerate() {
            let left = mid - (l.chars().count() as f64 * wide - (wide - 6.0 * big)) / 2.0;
            for (i, c) in l.chars().enumerate().filter(|c| c.1 != ' ') {
                let n = letters.len();
                let was = WAS.get(n).copied().unwrap_or((14.0 + 118.0 * rnd(n as f64), 60.0 + 92.0 * rnd(n as f64 + 40.0)));
                letters.push(Magnet { c, x: left + i as f64 * wide, y: top + j as f64 * tall, was, from: 0.0, col: COLS[n % 7] });
            }
        }
        let step = (0.54 / (letters.len().max(2) - 1) as f64).min(0.09);
        for (i, l) in letters.iter_mut().enumerate() {
            l.from = 0.75 + i as f64 * step;
        }
        Door { letters, big, print, note }
    }
    /// The one that's wrong.
    fn odd(&self) -> Option<&Magnet> {
        self.letters.last()
    }
    /// They need all of the door's width, so nobody sits beside them.
    fn wide(&self) -> bool {
        self.big < 3.0
    }
}
/// One of them with its corner here: turned, and seen from the side (`flip` from -1, its back, to 1).
fn magnet(x: &mut Px, l: &Magnet, big: f64, (px, y): (f64, f64), turn: f64, flip: f64) {
    let (f, t) = (shape(l.c), tones(l.col));
    let has = |i: i32, j: i32| (0..6).contains(&i) && (0..10).contains(&j) && f[j as usize][i as usize];
    let all: Vec<(i32, i32)> = (0..60).map(|n| (n % 6, n / 6)).filter(|n| has(n.0, n.1)).collect();
    let mut p = Px::new(16 + 6 * big as i32, 12 + 10 * big as i32);
    let mut layer = |dx: f64, dy: f64, c: C, a: f64| {
        for (i, j) in &all {
            p.rect_a(8.0 + *i as f64 * big + dx, 5.0 + *j as f64 * big + dy, big, big, c, a);
        }
    };
    layer(2.0, 3.0, 0, 0.333);
    for (a, b) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0)] {
        layer(a, b, t[0], 1.0);
    }
    layer(0.0, 0.0, t[2], 1.0);
    for (i, j) in all {
        let (a, b) = (8.0 + i as f64 * big, 5.0 + j as f64 * big);
        if !has(i, j - 1) {
            p.rect(a, b, big, 1.0, t[4]);
        }
        if !has(i - 1, j) {
            p.rect(a, b, 1.0, big, t[3]);
        }
        if !has(i, j + 1) {
            p.rect(a, b + big - 1.0, big, 1.0, t[1]);
        }
        if !has(i + 1, j) {
            p.rect(a + big - 1.0, b, 1.0, big, t[1]);
        }
    }
    x.with(|x| {
        x.shift(r(px + 3.0 * big), r(y + 5.0 * big));
        x.turn(turn);
        x.scale(flip, 1.0);
        x.show(&p, -8.0 - 3.0 * big, -5.0 - 5.0 * big);
    });
}
/// All of them where they are now. The last one is back to front, or if nobody could tell, upside down or askew.
fn magnets(x: &mut Px, t: f64, cx: &Cx, d: &Door) {
    let knock = if cx.pressed.is_some() { 2.0 * swing(t, PRESS + 0.05, 2.5, 22.0) } else { 0.0 };
    for (i, l) in d.letters.iter().enumerate() {
        let (n, side, k) = (i as f64, if i % 2 > 0 { 1.0 } else { -1.0 }, keys(t, &[(l.from, 0.0), (l.from + 0.6, 1.0)]));
        let px = mix(l.was.0, l.x, k) + if t < l.from { 2.0 * (t * 9.0 + n).sin() } else { 0.0 } + knock * side + 14.0 * (PI * k).sin() * side;
        let (mut turn, mut flip) = ((1.0 - k) * (rnd(n + 4.0) - 0.5) * 4.0 + 0.05 * side, 1.0);
        if i + 1 == d.letters.len() {
            let wrong = keys(t, &[(TURN, 1.0), (TURN + 0.5, 0.0)]);
            turn -= 0.08 * wrong;
            match l.c {
                'H' | 'I' | 'O' | 'X' | '0' | '8' | '+' | '-' | ':' => turn -= 0.6 * wrong,
                'A' | 'M' | 'T' | 'U' | 'V' | 'W' | 'Y' | '1' | '!' | '.' | '\'' => turn += PI * wrong,
                _ => {
                    flip = -(PI * (1.0 - wrong)).cos();
                    if flip.abs() < 0.05 {
                        flip = 0.05;
                    }
                }
            }
        }
        magnet(x, l, d.big, (px, mix(l.was.1, l.y, k)), turn, flip);
    }
}

// ---- the fridge

fn door(x: &mut Px, tomato: bool) {
    x.bands(160.0, 44.0, 189.0, &[0xE3F1EC, 0xDCEDE7, 0xD4E8E1, 0xCBE2DA]);
    x.rect(0.0, 44.0, 160.0, 1.0, 0xFFFFFF);
    for i in (1..34).step_by(2) {
        x.rect(rnd(i as f64) * 150.0 + 4.0, 50.0 + rnd(i as f64 + 30.0) * 134.0, 3.0, 1.0, 0xD9EAE4);
    }
    x.rect(149.0, 92.0, 7.0, 58.0, 0x7F9A92);
    x.rect(148.0, 90.0, 7.0, 58.0, 0xC6CBDA);
    x.rect(148.0, 90.0, 2.0, 58.0, 0xFFFFFF);
    x.rect(153.0, 90.0, 2.0, 58.0, 0x8E93A8);
    // ---- a drawing of the sun, and a tomato
    x.plate(28.0, 166.0, &[(-14.0, -14.0), (14.0, -14.0), (14.0, 14.0), (-14.0, 14.0)], &[0xB4B7C6, 0xE8E6DC, 0xF5F3EA, 0xFFFFFF, 0xFFFFFF]);
    x.disc(28.0, 164.0, 8.0, 0xFFD23F);
    for i in 0..8 {
        let (s, c) = (i as f64 * 0.785).sin_cos();
        x.line(28.0 + c * 9.0, 164.0 + s * 9.0, 28.0 + c * 11.0, 164.0 + s * 11.0, 0xFFB52E);
    }
    for (a, b, w, h) in [(25.0, 162.0, 2.0, 2.0), (30.0, 162.0, 2.0, 2.0), (25.0, 166.0, 6.0, 1.0)] {
        x.rect(a, b, w, h, 0x8A5A10);
    }
    x.disc(28.0, 151.0, 3.0, 0xE2483D);
    if !tomato {
        return;
    }
    x.plate(138.0, 64.0, &[(-9.0, 2.0), (-4.0, -8.0), (6.0, -9.0), (10.0, 1.0), (4.0, 9.0), (-5.0, 9.0)], &tones(0xE2483D));
    x.rect(137.0, 51.0, 2.0, 6.0, 0x5F3818);
    leaf(x, 139.0, 54.0, 0x4FA84A);
}
fn inside(x: &mut Px) {
    x.bands(160.0, 44.0, 189.0, &[0xF7FBFF, 0xEAF4FC, 0xDCEAF6, 0xCFE0EF]);
    x.rect(0.0, 44.0, 5.0, 145.0, 0xB4C6D6);
    x.rect(155.0, 44.0, 5.0, 145.0, 0xB4C6D6);
    for y in [92.0, 136.0] {
        x.rect(5.0, y, 150.0, 2.0, 0x8FB4CE);
        x.rect(5.0, y + 2.0, 150.0, 1.0, 0xFFFFFF);
    }
    x.rect(5.0, 164.0, 150.0, 25.0, 0xBFD6E6);
    x.rect(8.0, 167.0, 144.0, 19.0, 0xD8E8F4);
    x.rect(70.0, 174.0, 20.0, 3.0, 0x8FB4CE);
    x.glow(80.0, 48.0, 40, 0xFFF6C8, 0.8);
    x.rect(68.0, 46.0, 24.0, 4.0, 0xFFF1B8);
    // ---- one bottle and a bit of cheese
    x.plate(80.0, 135.0, &[(-5.0, -31.0), (5.0, -31.0), (5.0, -25.0), (9.0, -18.0), (9.0, 0.0), (-9.0, 0.0), (-9.0, -18.0), (-5.0, -25.0)], &[0x7FA4BE, 0xC4DAE8, 0xE4F0F8, 0xFFFFFF, 0xFFFFFF]);
    x.rect(75.0, 102.0, 10.0, 3.0, 0x4C86EA);
    x.rect(73.0, 133.0, 14.0, 1.0, 0xFFFFFF);
    x.words("MILK", 80.0, 122.0, 1.0, 0x4C86EA, None, flat);
    x.plate(128.0, 91.0, &[(-9.0, -7.0), (7.0, -9.0), (9.0, 0.0), (-9.0, 0.0)], &tones(0xF2C63A));
    x.rect(124.0, 85.0, 2.0, 2.0, 0xC98E14);
    x.rect(131.0, 87.0, 2.0, 2.0, 0xC98E14);
}
fn moth(x: &mut Px, px: f64, y: f64, t: f64) {
    let w = 5.0 * (t * 22.0).sin().abs() + 1.0;
    for s in [-1.0, 1.0] {
        x.plate(px, y, &[(0.0, -1.0), (s * w, -6.0), (s * (w + 1.0), 1.0), (0.0, 3.0)], &tones(0xC9B28A));
    }
    x.rect(px - 1.0, y - 3.0, 2.0, 7.0, 0x6E5638);
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (a, s) = (there(t), closed(t));
    if a <= 0.0 {
        return;
    }
    if t > OPEN - 0.05 {
        let mut x = Px::new(SW, SH);
        inside(&mut x);
        let u = t - OPEN - 0.35;
        let y = 104.0 - 24.0 * u + 5.0 * (u * 11.0).sin();
        if u > 0.0 && y > 50.0 {
            moth(&mut x, 80.0 + 34.0 * (u * 2.3).sin() + 16.0 * (u * 7.0).sin(), y, t);
        }
        cut(&mut x);
        l.m.with(|m| {
            m.alpha(a);
            m.show(&x, 0.0, 0.0);
        });
    }
    let mut x = Px::new(SW, SH);
    let d = Door::new(&cx.said);
    // (big words need the tomato's place)
    door(&mut x, !d.wide());
    magnets(&mut x, t, cx, &d);
    cut(&mut x);
    let w = (160.0 * s).max(3.0);
    l.m.with(|m| {
        m.alpha(if t > OPEN { a } else { 1.0 });
        m.with(|m| {
            m.scale(w / 160.0, 1.0);
            m.show(&x, 0.0, 0.0);
        });
        if s < 0.98 {
            m.rect(w, 44.0, 4.0, 145.0, 0x8E93A8);
            m.rect(w, 44.0, 1.0, 145.0, 0xFFFFFF);
        }
    });
}
/// The note, for a reminder that's too long for the magnets.
fn note(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(1.15, 0.0), (1.5, 1.0), (PRESS + 0.25, 1.0), (PRESS + 0.4, 0.0)]);
    if k <= 0.0 || !Door::new(&cx.said).note {
        return;
    }
    let (x, y, w, h) = (34.0, 236.0, 366.0, 142.0);
    g.alpha(k);
    g.rect(x + 4.0, y + 5.0, w, h, 0x9DBBB0);
    g.rect(x, y, w, h, 0xFFF8E2);
    g.rect(x, y, w, 2.0, 0xFFFFFF);
    let text = |g: &G, size: f64| g.lines(&cx.said.text, size, w - 32.0, 9);
    let size = [22.0, 19.0, 16.5, 14.0].into_iter().find(|s| text(g, *s).len() as f64 * s * 1.24 <= h - 24.0).unwrap_or(12.0);
    let l = text(g, size);
    let top = y + (h - l.len() as f64 * size * 1.24) / 2.0 + 3.0;
    for (i, (s, bold)) in l.iter().enumerate() {
        g.text(s, x + w / 2.0, top + size * 0.92 + i as f64 * size * 1.24, true, size, if *bold { 0x24433A } else { 0x587468 }, Al::Mid);
    }
    for (a, c) in [(x + 14.0, 0x2F8FE0), (x + w - 14.0, 0xE2483D)] {
        g.oval(a + 1.0, y + 6.0, 9.0, 9.0, 0x7F9A92);
        g.oval(a, y + 4.0, 9.0, 9.0, dark(c, 0.4));
        g.oval(a, y + 3.0, 8.0, 8.0, c);
        g.oval(a - 2.5, y, 2.5, 2.5, light(c, 0.6));
    }
}

// ---- the leader

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let d = Door::new(&cx.said);
    // (beside the letter that's wrong)
    let (bx, by) = d.odd().map_or((398.0, 334.0), |l| (((l.x + 6.0 * d.big) * CP + 48.0).min(410.0), (l.y + 5.0 * d.big) * CP + 0.8));
    let near = keys(t, &[(2.75, 0.0), (TURN - 0.02, 1.0), (4.05, 1.0), (4.6, 0.0)]);
    let k = keys(t, &[(0.45, 0.0), (1.25, 1.0), (SHUT + 0.15, 1.0), (SHUT + 1.05, 0.0)]);
    let x = mix(mix(248.0, bx, near), 224.0, keys(t, &[(5.4, 0.0), (5.9, 1.0)]));
    let y = mix(mix(468.0, by, near), keys(t, &[(5.4, 468.0), (5.9, 420.0)]), 1.0 - near);
    let mut p = cx.go(k, x, y, mix(0.64, 0.5, near), 0.0);
    let push = keys(t, &[(TURN, 0.0), (TURN + 0.25, 1.0), (TURN + 0.5, 0.0)]);
    p.x -= 9.0 * push;
    e.roll = -0.2 * keys(t, &[(1.75, 0.0), (2.0, 1.0), (2.6, 1.0), (2.8, 0.0)]);
    e.lid = 0.36 * keys(t, &[(2.1, 0.0), (2.3, 1.0), (2.75, 1.0), (2.9, 0.0)]) + 0.3 * push;
    e.y = -10.0 * keys(t, &[(1.2, 0.0), (1.4, 1.0), (2.6, 1.0), (2.8, 0.0)]) - 6.0 * keys(t, &[(5.5, 0.0), (5.7, 1.0), (6.1, 1.0), (6.4, 0.0)]);
    e.x = 9.0 * keys(t, &[(1.9, 0.0), (2.1, 1.0), (2.6, 1.0), (2.8, 0.0)]) - 11.0 * keys(t, &[(3.2, 0.0), (3.35, 1.0), (3.9, 1.0), (4.05, 0.0)]);
    e.blink(t, 1.6);
    e.blink(t, 5.95);
    e.size = 1.0 + 0.1 * bump(t, 5.6, 6.0);
    e.joyful(t, TURN + 0.6, 4.9, 4.0);
    e.joyful(t, 6.9, 7.9, 0.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under(keys(t, &[(0.55, 0.0), (0.8, 1.0), (SHUT, 1.0), (SHUT + 0.4, 0.0)]), move |x| {
        let (a, b) = (80.0 + e.x / SQ, 80.0 + e.y / SQ);
        x.oval(a, b + 1.0, 41.0, 26.0, 0x2A1A78);
        x.oval(a, b, 39.0, 24.0, PURPLE);
        x.oval(a - 1.0, b - 1.0, 37.0, 22.0, 0x8D75F5);
        x.oval(a, b, 36.0, 21.0, GLASS);
    });
    a
}

// ---- the others: magnets too

const GLASS: C = 0x1B2A33;
fn round_magnet(x: &mut Px, c: C) {
    x.oval(80.0, 80.0, 40.0, 26.0, dark(c, 0.4));
    x.oval(80.0, 80.0, 38.0, 24.0, c);
    x.oval(80.0, 80.0, 37.0, 22.0, GLASS);
}
/// The two ends it sticks to things with.
fn poles(x: &mut Px, c: C) {
    x.disc(117.0, 70.0, 5.0, c);
    x.disc(117.0, 92.0, 5.0, c);
}
fn banana(x: &mut Px) {
    for i in 0..=60 {
        let u = i as f64 / 60.0;
        let s = (u * PI).sin();
        x.disc(34.0 + 92.0 * u, 92.0 + 24.0 * s, 2.0 + 7.0 * s, 0xA8780E);
        x.disc(34.0 + 92.0 * u, 91.0 + 24.0 * s, (2.0 + 7.0 * s) * 0.85, 0xFFD93D);
    }
    x.rect(31.0, 88.0, 5.0, 6.0, 0x5F4508);
    x.rect(124.0, 88.0, 5.0, 6.0, 0x5F4508);
}
fn horseshoe(x: &mut Px, c: C) {
    let mut a = 0.0f64;
    while a < PI {
        x.disc(80.0 + a.cos() * 9.0, 99.0 + a.sin() * 9.0, 3.0, c);
        a += 0.03;
    }
    for s in [-9.0, 9.0] {
        x.rect(77.0 + s, 90.0, 6.0, 9.0, c);
        x.rect(77.0 + s, 90.0, 6.0, 4.0, 0xE8EAF2);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let wide = Door::new(&cx.said).wide();
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let up = 10.0 * (t * 3.6).sin();
        // (under the magnets, if those need all the room)
        let part = match i {
            0 => Part { a: 0.4, out: 0.75, b: 5.3, at: Some((keys(t, &[(1.15, 52.0), (1.65, 78.0)]), if wide { 438.0 } else { 234.0 }, 0.36)), way: (1, 2), look: Some((160.0, 240.0)), ..PART },
            1 => Part { a: 0.6, b: 5.1, at: Some((396.0 + 8.0 * (t * 1.8).sin(), if wide { 446.0 } else { 258.0 } + up, 0.36)), look: Some((260.0, 300.0)), ..PART },
            2 => {
                let x = keys(t, &[(1.3, 30.0), (1.75, 52.0)]);
                Part { a: 0.5, b: 5.8, at: Some(if wide { (x + 92.0, 486.0, 0.34) } else { (x, 338.0, 0.34) }), way: (1, 2), look: Some((160.0, 340.0)), ..PART }
            }
            _ => Part { a: 0.8, b: 6.4, ..PART },
        };
        let (k, on) = part.join(q, t, cx, i);
        match i {
            0 | 2 => q.e.lid = q.e.lid.max(0.3 * k * keys(t, &[(1.2, 0.0), (1.35, 1.0), (1.75, 1.0), (1.9, 0.0)])),
            1 => q.e.roll = 0.12 * k * (t * 1.8).sin(),
            _ => q.e.roll = 0.1 * k * (t * 2.4 + n).sin() * keys(t, &[(1.8, 0.0), (2.0, 1.0), (3.3, 1.0), (3.5, 0.0)]),
        }
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        if i < 3 {
            q.under(on, move |x| round_magnet(x, c));
        }
        match i {
            0 | 2 => q.held(on, move |x| poles(x, c)),
            1 => q.held(on, banana),
            _ => q.held(on, move |x| horseshoe(x, c)),
        }
    }
}
