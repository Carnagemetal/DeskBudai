//! Pop-Up Toast: a timer has gone off. A toaster comes up out of the text box, and up pops the announcement, burnt into a huge
//! slice of toast. Once a button is pressed the leader eats it, words and all. The others bring honey, a toast suit and an apron.

use super::a04::{idle, swing, tune};
use super::a04b::{PART, Part, behind, cut, fade, row};
use super::bits::*;
use super::stage::Al;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine, Square};
use std::rc::Rc;

/// Up it comes; the button; the bites.
const POP: f64 = 0.95;
const PRESS: f64 = 4.7;
const BITE: [f64; 5] = [5.15, 5.45, 5.75, 6.05, 6.32];
const WAIT: (f64, f64) = (4.2, 4.6);
/// How big the toast is, in squares.
const TW: i32 = 96;
const TH: i32 = 102;
/// The words' burnt brown, and a paler one.
const BURNT: C = 0x4A2108;
const SINGED: C = 0x8A4A1C;

pub const SCENE: Scene = Scene {
    id: "A4D",
    name: "Pop-Up Toast",
    when: When::Timer,
    len: |_| 8.4,
    wait: Some(WAIT),
    read: 1.8,
    sounds: |_| {
        let mut l = whoosh(0.1, true, 480.0);
        l.push((340.0, 300.0, 160.0, 90.0, 0.18, Square));
        l.extend((0..5).map(|i| (480.0 + i as f64 * 90.0, 1500.0, 1400.0, 20.0, 0.07, Hiss)));
        l.extend([(POP * 1000.0, 1760.0, 1750.0, 800.0, 0.17, Sine), (POP * 1000.0, 200.0, 900.0, 200.0, 0.2, Sine)]);
        l.extend(pop(PRESS));
        for b in BITE {
            l.extend([(b * 1000.0, 900.0, 300.0, 90.0, 0.18, Hiss), (b * 1000.0 + 90.0, 600.0, 250.0, 60.0, 0.1, Hiss)]);
        }
        l.extend(whoosh(6.4, false, 450.0));
        l.extend(tune(6.75, &[784.0, 1047.0], 0.09, 110.0, Sine));
        l
    },
    sample: || Said::new("TIMER", "Your eggs are ready", &["Stop", "5 More Minutes"], false),
    paint,
    words: |t, _, g| {
        let k = keys(t, &[(0.08, 0.0), (0.55, 1.0), (6.6, 1.0), (7.2, 0.0)]);
        fade(g, k, 0.07, |g, _| g.shift(0.0, -10.0 * bump(t, POP, POP + 0.5)));
    },
    actor,
    team: Some(team),
    mid: Some(printed),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(POP + 0.12, 0.0), (POP + 0.35, 1.0), (PRESS + 0.3, 1.0), (PRESS + 0.45, 0.0)]);
        if k > 0.0 {
            g.alpha(k);
            let y = burnt(&cx.said).map_or(LOWEST, |b| b.1);
            row(g, 224.0, (top_edge(t) + y) * CP, 236.0, cx.press(t, PRESS, PRESS + 0.28), t < PRESS);
        }
    }),
    shake: |t| 4.0 * swing(t, POP, 10.0, 38.0).abs(),
    ..USUAL
};

/// How far down the toast's top edge is, and how far everything is sunk below the text box.
fn top_edge(t: f64) -> f64 {
    let up = if t < POP { 0.0 } else { 1.0 - (-(t - POP) * 13.0).exp() * ((t - POP) * 12.0).cos() };
    mix(150.0, 57.0, up) + 1.2 * (t * 2.2).sin() * keys(t, &[(1.6, 0.0), (2.0, 1.0)])
}
fn sunk(t: f64) -> f64 {
    62.0 * (1.0 - keys(t, &[(0.1, 0.0), (0.62, 1.0), (6.4, 1.0), (7.0, 0.0)]))
}
fn lean(t: f64) -> f64 {
    0.05 * swing(t, POP, 4.0, 15.0)
}

// ---- words in square letters

/// Words as the square letters have them, if they have them all.
pub(super) fn squares(s: &str) -> Option<String> {
    let mut out = String::new();
    for c in s.trim().chars().flat_map(char::to_uppercase) {
        let c = match c {
            'À'..='Å' => 'A',
            'Ç' => 'C',
            'È'..='Ë' => 'E',
            'Ì'..='Ï' => 'I',
            'Ñ' => 'N',
            'Ò'..='Ö' => 'O',
            'Ù'..='Ü' => 'U',
            '\u{2018}' | '\u{2019}' | '"' | '\u{201C}' | '\u{201D}' => '\'',
            '\u{2013}' | '\u{2014}' | '\u{b7}' => '-',
            ',' | ';' => '.',
            '&' => '+',
            c if c.is_whitespace() => ' ',
            c => c,
        };
        if c != ' ' && crate::grp::update::pen::plain(&c.to_string(), 1) != c.to_string() {
            return None;
        }
        out.push(c);
    }
    Some(out)
}
/// Lines of at most `most` letters. A word that's longer than that is cut.
pub(super) fn by_letters(s: &str, most: usize) -> Vec<String> {
    let mut l: Vec<String> = vec![];
    for word in s.split_whitespace() {
        let mut word: Vec<char> = word.chars().collect();
        if let Some(last) = l.last_mut().filter(|l| l.chars().count() + 1 + word.len() <= most) {
            last.push(' ');
            last.extend(word);
            continue;
        }
        while word.len() > most {
            l.push(word.drain(..most).collect());
        }
        l.push(word.into_iter().collect());
    }
    l
}

// ---- the toast

/// The lowest that the buttons can be on the toast.
const LOWEST: f64 = 73.0;
/// A line that's burnt in: its words, how far down, how many squares to each of theirs, and its colour.
type Line = (String, f64, f64, C);
/// All of them, and where the buttons are under them. None if the square letters won't do.
fn burnt(said: &Said) -> Option<(Vec<Line>, f64)> {
    let head: String = squares(&said.head)?.chars().take(17).collect();
    let (first, rest) = said.text.trim().split_once('\n').unwrap_or((said.text.trim(), ""));
    let (first, rest) = (squares(first)?, squares(&rest.replace('\n', " "))?);
    let foot = if said.btn.is_empty() { 88.0 } else { LOWEST - 4.0 };
    for (big, letters, step) in [(2.0f64, 11, 15.0f64), (1.0, 19, 8.0), (1.0, 19, 7.0)] {
        let mut l = vec![(head.clone(), 13.0, 1.0, 0xA5602A)];
        let mut y = 24.0;
        for s in by_letters(&first, letters) {
            l.push((s, y, big, BURNT));
            y += step;
        }
        for s in by_letters(&rest, 19) {
            l.push((s, y, 1.0, SINGED));
            y += step.min(8.0);
        }
        if y - 2.0 <= foot + if big > 1.0 { 3.0 } else { 0.0 } {
            return Some((l, (y + if big > 1.0 { 0.0 } else { 3.0 }).clamp(58.0, LOWEST)));
        }
    }
    None
}
/// It has these squares, when it's `w` by `h`.
fn bread(i: i32, j: i32, w: i32, h: i32) -> bool {
    let (half, y) = (w as f64 / 2.0, j as f64);
    let x = (i as f64 - half + 0.5).abs();
    if i < 0 || i >= w || j < 0 || j >= h {
        return false;
    }
    if j < 14 {
        let c = half - 15.0;
        return if x <= c { y >= if x > c - 9.0 { 0.0 } else if x < 8.0 { 3.0 } else { 1.0 } } else { (x - c + 1.0).hypot(y - 13.0) <= 15.0 };
    }
    x <= if j < 20 { half - (y - 14.0) * 0.7 } else { half - 4.0 }
}
fn toast(said: &Said) -> Rc<Pic> {
    let words = burnt(said).map(|b| b.0).unwrap_or_default();
    pic(&format!("a4dtoast{words:?}"), TW, TH, (0.0, 0.0), |x| {
        for j in 0..TH {
            for i in (0..TW).filter(|i| bread(*i, j, TW, TH)) {
                let crust = (1..6).find(|q| [(i - q, j), (i + q, j), (i, j - q)].iter().any(|p| !bread(p.0, p.1, TW, TH))).unwrap_or(9);
                let n = rnd((i * 3 + j * 131) as f64);
                let c = match crust {
                    1 => 0x5F3010,
                    2 | 3 => 0x8F5220,
                    4 | 5 => 0xB87434,
                    _ if n > 0.93 => 0xD9A050,
                    _ if n < 0.06 => 0xFFE3A0,
                    _ => if bay(i, j) / 16.0 < 0.55 - j as f64 * 0.004 { 0xF7CE82 } else { 0xEFBE6C },
                };
                x.dot(i as f64, j as f64, c);
            }
        }
        for (s, y, big, c) in &words {
            if *big > 1.0 {
                x.words(s, 49.0, y + 1.0, *big, 0xC98A44, None, flat);
            }
            x.words(s, 48.0, *y, *big, *c, None, flat);
        }
    })
}
/// Take a round piece out.
fn gone(x: &mut Px, px: f64, y: f64, rad: f64) {
    let mut j = -rad;
    while j <= rad {
        let w = (rad * rad - j * j).max(0.0).sqrt();
        x.clear(px - w, y + j, 2.0 * w, 1.0);
        j += 1.0;
    }
}
/// What's left of it.
fn eaten(x: &mut Px, t: f64) {
    const AT: [(f64, f64); 13] = [(86.0, 8.0), (60.0, 6.0), (84.0, 40.0), (30.0, 10.0), (56.0, 44.0), (10.0, 16.0), (24.0, 48.0), (78.0, 72.0), (44.0, 78.0), (8.0, 60.0), (12.0, 88.0), (90.0, 96.0), (62.0, 98.0)];
    for (b, l) in BITE.iter().zip([&AT[..3], &AT[3..6], &AT[6..8], &AT[8..11], &AT[11..]]) {
        for (px, y) in l.iter().filter(|_| t >= *b) {
            for i in 0..6 {
                let (s, c) = (i as f64 / 6.0 * TAU).sin_cos();
                gone(x, px + c * 14.0, y + s * 14.0, 8.0);
            }
            gone(x, *px, *y, 17.0);
        }
    }
}
/// Words that the square letters don't have, or too many of them: in the app's own letters, till the first bite.
fn printed(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(PRESS + 0.2, 1.0), (BITE[0], 0.0)]);
    if t < POP || k <= 0.0 || burnt(&cx.said).is_some() {
        return;
    }
    let (room, foot) = (232.0, if cx.said.btn.is_empty() { 88.0 } else { LOWEST } * CP - 6.0);
    let lines = |g: &G, size: f64| g.lines(&cx.said.text, size, room, 9);
    let size = [24.0, 20.0, 17.0, 14.5, 12.5].into_iter().find(|s| 58.0 + lines(g, *s).len() as f64 * s * 1.2 <= foot).unwrap_or(11.0);
    g.only(-9.0, TOP, CW + 18.0, 148.0 * CP - TOP);
    g.alpha(k);
    g.shift(224.0, (r(top_edge(t)) + 50.0) * CP);
    g.turn(lean(t));
    g.shift(0.0, -50.0 * CP);
    let head = crate::chat::fit(&cx.said.head.to_uppercase(), 13.0, 200.0);
    g.text(&head, 0.0, 50.0, true, 13.0, 0xA5602A, Al::Mid);
    for (i, (s, bold)) in lines(g, size).iter().enumerate() {
        g.text(s, 0.0, 58.0 + size + i as f64 * size * 1.2, true, size, if *bold { BURNT } else { SINGED }, Al::Mid);
    }
}

// ---- the toaster and the wall

fn wallpaper(x: &mut Px) {
    x.bands(160.0, 44.0, 189.0, &[0x2C5A66, 0x31636F, 0x366C78, 0x3B7581]);
    for j in 0..10 {
        for i in 0..9 {
            let (a, b) = ((i * 20 + (j % 2) * 10 - 2) as f64, 50.0 + j as f64 * 15.0);
            x.oval(a, b, 4.0, 5.0, 0x417D88);
            x.oval(a, b + 1.0, 2.6, 3.0, 0x5B9AA4);
            x.disc(a, b + 1.0, 1.2, 0xC99A4A);
        }
    }
}
fn toaster(x: &mut Px, t: f64) {
    let y = 189.0 + sunk(t);
    let down = keys(t, &[(0.3, 0.0), (0.5, 1.0), (POP - 0.02, 1.0), (POP + 0.06, 0.0)]);
    let a = 80.0 + 2.0 * swing(t, POP, 9.0, 40.0);
    if t < POP {
        for q in [-30.0, -10.0, 10.0, 30.0] {
            x.glow(a + q, y - 41.0, 12, 0xFF8A3A, 0.8 * down);
        }
    }
    x.plate_by(a, y, &[(-56.0, -30.0), (-52.0, -39.0), (-44.0, -43.0), (44.0, -43.0), (52.0, -39.0), (56.0, -30.0), (56.0, -6.0), (-56.0, -6.0)], &[0x3B3E49, 0x7A8096, 0xB4BACB, 0xDDE2EE, 0xFFFFFF], 0.12, 0.0);
    x.rect(a - 47.0, y - 43.0, 94.0, 4.0, 0x15171D);
    x.rect(a - 47.0, y - 40.0, 94.0, 1.0, if t < POP { 0xFF8A3A } else { 0x565B6C });
    for i in 0..5 {
        x.rect(a - 44.0 + i as f64 * 2.0, y - 32.0 + i as f64, 3.0, 16.0, 0xF4F7FC);
    }
    x.rect(a - 54.0, y - 6.0, 108.0, 4.0, 0x3B3E49);
    for q in [-44.0, 38.0] {
        x.rect(a + q, y - 3.0, 7.0, 3.0, 0x15171D);
    }
    // (its lever, and two knobs)
    x.rect(a + 56.0, y - 34.0, 3.0, 24.0, 0x3B3E49);
    x.rect(a + 54.0, y - 33.0 + 16.0 * down, 9.0, 6.0, 0xD8403A);
    x.rect(a + 54.0, y - 33.0 + 16.0 * down, 9.0, 1.0, 0xFF9A8A);
    for q in [-1.0, 1.0] {
        x.disc(a + q * 15.0, y - 19.0, 5.0, 0x565B6C);
        x.disc(a + q * 15.0, y - 19.0, 4.0, 0xE8EAF2);
        x.line(a + q * 15.0, y - 19.0, a + q * 17.0, y - 22.0, 0xD8403A);
    }
    for i in 0..7 {
        x.rect(a - 6.0 + i as f64 * 2.0, y - 12.0 - if i % 6 == 0 { 1.0 } else { 0.0 }, 2.0, 1.0, 0x565B6C);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = keys(t, &[(0.08, 0.0), (0.55, 1.0), (6.6, 1.0), (7.2, 0.0)]);
    if k <= 0.0 {
        return;
    }
    behind(&mut l.b, k * 0.95, wallpaper);
    if t > POP - 0.05 && t < BITE[4] + 0.4 {
        let mut slice = Px::new(TW, TH);
        slice.stamp(&toast(&cx.said), 0.0, 0.0);
        eaten(&mut slice, t);
        l.m.with(|x| {
            x.only(0.0, 0.0, 160.0, 148.0 + sunk(t));
            x.shift(80.0, r(top_edge(t) + if t > 6.0 { sunk(t) } else { 0.0 }) + 50.0);
            x.turn(lean(t));
            x.show(&slice, -48.0, -50.0);
        });
    }
    toaster(&mut l.m, t);
    if t > POP && t < PRESS {
        for i in 0..6 {
            let u = ((cx.c - POP) * 0.7 + i as f64 / 6.0) % 1.0;
            let x = if i % 2 > 0 { 20.0 + 4.0 * (u * 7.0).sin() } else { 141.0 + 4.0 * (u * 7.0 + 2.0).sin() };
            l.m.disc(x, 140.0 - 50.0 * u, 2.6 * (PI * u).sin(), 0xD9E6EA);
        }
    }
    l.f.burst(t, POP, (80.0, 146.0), 26, 60.0, &[0x8F5220, 0xF7CE82, 0xFF8A3A], 0.6, 70.0, 4.0);
    for (n, (b, at)) in BITE.iter().zip([(128.0, 76.0), (96.0, 84.0), (70.0, 96.0), (50.0, 110.0), (80.0, 130.0)]).enumerate() {
        l.f.burst(t, *b, at, 22, 40.0, &[0x8F5220, 0xF7CE82, 0xD9A050], 0.7, 90.0, n as f64 * 30.0);
    }
    l.f.clear(0.0, 0.0, 160.0, 44.0);
    cut(&mut l.m);
}

// ---- the leader

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.1, 0.0), (0.75, 1.0), (6.75, 1.0), (7.6, 0.0)]);
    let flung = keys(t, &[(POP, 0.0), (POP + 0.4, 1.0)]);
    let eats = keys(t, &[(PRESS + 0.1, 0.0), (PRESS + 0.4, 1.0)]);
    let bite: f64 = BITE.iter().map(|a| bump(t, a - 0.14, a + 0.14)).sum();
    let x = mix(224.0, 404.0, keys(t, &[(1.35, 0.0), (2.0, 1.0)]));
    let y = mix(mix(334.0, 150.0, flung), 300.0, keys(t, &[(1.45, 0.0), (2.05, 1.0)]));
    let x = mix(x, keys(t, &[(5.1, 372.0), (5.45, 280.0), (5.75, 340.0), (6.05, 180.0), (6.32, 230.0)]), eats);
    let y = mix(y, keys(t, &[(5.1, 196.0), (5.45, 214.0), (5.75, 300.0), (6.05, 300.0), (6.32, 360.0)]), eats);
    let s = mix(0.66, 0.56, keys(t, &[(1.4, 0.0), (1.9, 1.0), (PRESS, 1.0), (PRESS + 0.4, 0.0)]));
    e.open = (1.0 - 0.6 * bite) * (1.0 - 0.6 * bump(t, POP - 0.02, POP + 0.3));
    e.size = 1.0 + 0.1 * bump(t, POP, POP + 0.7) + 0.09 * bite;
    e.y = 9.0 * keys(t, &[(0.6, 0.0), (0.75, 1.0), (POP, 1.0), (POP + 0.08, 0.0)]);
    e.x = -13.0 * keys(t, &[(2.0, 0.0), (2.2, 1.0), (PRESS, 1.0), (PRESS + 0.2, 0.0)]);
    e.roll = 0.1 * swing(t, POP, 3.0, 10.0);
    e.blink(t, 3.0);
    e.joyful(t, 3.3, 4.4, 5.0);
    e.joyful(t, 6.5, 7.6, 6.0);
    idle(&mut e, t, cx, WAIT.1, 1.4);
    Actor::at(cx.go(k, x, y, s, 0.0), e, Whose::Lead)
}

// ---- the others

fn honey_hat(x: &mut Px) {
    x.plate(80.0, 68.0, &[(-16.0, 0.0), (-16.0, -14.0), (16.0, -14.0), (16.0, 0.0)], &tones(0xFFE07A));
    x.rect(60.0, 66.0, 40.0, 4.0, 0xF4F5FA);
    x.rect(60.0, 69.0, 40.0, 1.0, 0x9DA3B5);
}
/// A knife with a lump of butter, spreading.
fn knife(x: &mut Px, c: f64, col: C) {
    let s = 5.0 * (c * 6.0).sin();
    x.line_by(76.0, 116.0, 96.0, 110.0 + s, col, 5.0);
    for i in 0..40 {
        let w = if i > 32 { 2.0 } else { 4.0 };
        x.rect(96.0 + i as f64 * 0.9, 110.0 + s - i as f64 * 0.35 - w / 2.0, 2.0, w * 2.0, if i % 9 == 0 { 0xFFFFFF } else { 0xC6CBDA });
    }
    x.disc(122.0, 97.0 + s, 5.0, 0xFFE07A);
    x.disc(120.0, 95.0 + s, 2.0, 0xFFF6C8);
}
/// Somebody who's a slice of toast.
fn toast_suit(x: &mut Px) {
    for j in 0..74 {
        for i in (0..70).filter(|i| bread(*i, j, 70, 74)) {
            let edge = j > 69 || [(i - 4, j), (i + 4, j), (i, j - 4)].iter().any(|p| !bread(p.0, p.1, 70, 74));
            x.dot((45 + i) as f64, (42 + j) as f64, if edge { 0x8F5220 } else { 0x5A3418 });
        }
    }
}
/// An egg shell on its head.
fn shell(x: &mut Px) {
    for j in 0..20 {
        let n = j as f64;
        let w = 19.0 * (1.0 - ((19.0 - n) / 21.0).powi(2)).sqrt();
        x.rect(80.0 - w, 46.0 + n, 2.0 * w, 1.0, if j < 6 { 0xFFF8EC } else { 0xF0DCC0 });
    }
    for i in -18i32..19 {
        x.rect(80.0 + i as f64, 66.0, 1.0, if i % 6 < 3 { 4.0 } else { 2.0 }, 0xF0DCC0);
    }
}
fn egg_cup(x: &mut Px, c: C) {
    x.plate(80.0, 94.0, &[(-25.0, 0.0), (25.0, 0.0), (17.0, 16.0), (7.0, 21.0), (14.0, 27.0), (-14.0, 27.0), (-7.0, 21.0), (-17.0, 16.0)], &tones(c));
    x.rect(57.0, 97.0, 46.0, 2.0, 0xF4F5FA);
}
fn jam(x: &mut Px, c: C) {
    x.plate(80.0, 95.0, &[(-9.0, 0.0), (9.0, 0.0), (9.0, 17.0), (-9.0, 17.0)], &tones(c));
    x.rect(70.0, 92.0, 20.0, 4.0, 0xF4F5FA);
    x.rect(73.0, 101.0, 14.0, 6.0, 0xF5EFDC);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let part = match i {
            0 => Part { a: 1.45, b: 6.5, at: Some((40.0, keys(t, &[(PRESS, 262.0), (5.2, 330.0)]), 0.36)), way: (1, 2), look: Some((200.0, 340.0)), ..PART },
            1 => {
                let hops = 16.0 * (t * 3.2).sin().abs() * keys(t, &[(1.6, 0.0), (1.8, 1.0), (5.0, 1.0), (5.2, 0.0)]);
                Part { a: 0.55, b: 6.35, at: Some((409.0, 470.0 - hops, 0.36)), look: Some((224.0, 300.0)), ..PART }
            }
            2 => Part { a: 1.05, b: 6.75, at: Some((40.0, 476.0, 0.36)), look: Some((224.0, 300.0)), ..PART },
            _ => Part { a: 0.9, b: 6.7, ..PART },
        };
        let (k, on) = part.join(q, t, cx, i);
        if i > 2 {
            q.e.open *= 1.0 - 0.5 * k * BITE.iter().map(|b| bump(t, *b, b + 0.25)).sum::<f64>();
        }
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        match i {
            0 => {
                q.hat(on, honey_hat);
                q.held(on, move |x| knife(x, clock, c));
            }
            1 => q.under(on, toast_suit),
            2 => {
                q.hat(on, shell);
                q.held(on, move |x| egg_cup(x, c));
            }
            _ => q.held(on, move |x| jam(x, c)),
        }
    }
}
