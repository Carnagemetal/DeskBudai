//! Departures Board: a station board clatters down and spells the words out, flap by flap. Once a button is pressed the little
//! train takes it away. The others are the driver, a passenger, one behind a newspaper, and those who wave.

use super::a02::{swing, toss};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{Al, PURE, plain};
use crate::grp::update::theme::tune;

const PRESS: f64 = 4.75;
const DROP: f64 = 5.85;
const LEAVE: f64 = 6.12;
/// The top of the rails.
const RAIL: f64 = 194.0;

pub const SCENE: Scene = Scene {
    id: "A3",
    name: "Departures Board",
    when: When::Event,
    len: |_| 7.9,
    wait: Some((3.76, 4.6)),
    read: 1.55,
    tidy: false,
    sounds,
    sample: || Said::new("PLATFORM: YOUR DESK", "15:00 Team Call\nIn 5 Minutes", &["Join", "Snooze"], false),
    paint,
    words: |t, _, g| {
        let k = keys(t, &[(0.38, 0.0), (0.85, 1.0), (6.2, 1.0), (7.0, 0.0)]);
        g.all_by(|_| (mix(1.0, 0.12, k), 0.0, 150.0 * k));
    },
    actor,
    team: Some(team),
    mid: Some(other_letters),
    top: Some(buttons),
    shake: |t| 3.0 * swing(t, 0.78, 9.0, 30.0).abs() + 3.0 * swing(t, DROP + 0.13, 9.0, 30.0).abs(),
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let mut l = whoosh(0.3, false, 380.0);
    l.extend(thud(0.78));
    l.extend((0..16).map(|i| (660.0 + i as f64 * 50.0, 2200.0 - (i % 4) as f64 * 260.0, 900.0, 28.0, 0.1, Hiss)));
    l.extend(tune(1.6, &[784.0, 659.0, 988.0], 0.12, 170.0, Sine));
    l.extend((0..7).map(|i| (2000.0 + (i * 150 + i * i * 8) as f64, 420.0, 180.0, 90.0, 0.07, Hiss)));
    l.extend(pop(PRESS));
    l.extend([(4900.0, 2300.0, 2350.0, 130.0, 0.11, Square), (5060.0, 2300.0, 2420.0, 330.0, 0.11, Square)]);
    l.extend((0..6).map(|i| (4970.0 + i as f64 * 45.0, 2100.0, 900.0, 28.0, 0.09, Hiss)));
    l.extend(thud(DROP + 0.13));
    l.extend([(6150.0, 520.0, 510.0, 180.0, 0.12, Square), (6370.0, 520.0, 500.0, 360.0, 0.12, Square)]);
    l.extend((0..7).map(|i| (6300.0 + i as f64 * 110.0, 460.0, 180.0, 80.0, 0.08, Hiss)));
    l
}

// -------------------------------------------------------------------------- the words on it ---

/// The flaps of the board: three rows of large ones, or six of small ones when there's more to say.
struct Flaps {
    rows: Vec<(Vec<char>, C)>,
    cols: usize,
    /// how wide and tall a flap is, how far from one row to the next, and where the first one is on the board
    w: f64,
    h: f64,
    pitch: f64,
    left: f64,
    small: bool,
}
/// Words in lines of at most `cols` letters. A word that's too long for one is broken.
fn wrap(text: &str, cols: usize) -> Vec<String> {
    let mut l = vec![String::new()];
    for word in text.split_whitespace() {
        let word: Vec<char> = word.chars().collect();
        for (n, part) in word.chunks(cols).enumerate() {
            let last = l.last_mut().unwrap();
            let long = last.chars().count();
            if long == 0 {
                last.extend(part);
            } else if n == 0 && long + 1 + part.len() <= cols {
                last.push(' ');
                last.extend(part);
            } else {
                l.push(part.iter().collect());
            }
        }
    }
    l.retain(|s| !s.is_empty());
    l
}
/// The announcement on the flaps: its words first, its heading in the last row.
fn flaps(said: &Said) -> Flaps {
    const COLS: [C; 3] = [0xFFC740, 0xF4F5FA, 0x8FE3D2];
    let lines = |cols: usize| -> Vec<(String, C)> {
        said.text.trim().lines().enumerate().flat_map(|(n, s)| wrap(&s.to_uppercase(), cols).into_iter().map(move |s| (s, COLS[n.min(1)]))).collect()
    };
    let head = said.head.trim().to_uppercase();
    let (big, whole) = (lines(19), said.text.split_whitespace().chain(said.head.split_whitespace()).all(|w| w.chars().count() <= 19));
    let small = !whole || big.len() + usize::from(!head.is_empty()) > 3 || head.chars().count() > 19;
    let (many, cols) = if small { (6, 30) } else { (3, 19) };
    let mut l = if small { lines(cols) } else { big };
    let room = many - usize::from(!head.is_empty());
    if l.len() > room {
        // (what's smaller news, often the time, keeps two rows)
        let first = l.iter().filter(|l| l.1 == COLS[0]).count();
        let mut later = l.split_off(first);
        later.truncate(if first > 0 { 2 } else { room });
        l.truncate(room - later.len());
        if let Some((last, _)) = l.last_mut().filter(|_| first > room - later.len()) {
            *last = last.chars().take(cols - 3).collect::<String>().trim_end().to_string() + "...";
        }
        l.extend(later);
    }
    // (in the middle of what's left above the heading)
    let above = (room - l.len()) / 2;
    let mut rows = vec![(String::new(), COLS[0]); above];
    rows.extend(l);
    rows.resize(room, (String::new(), COLS[1]));
    if !head.is_empty() {
        rows.push((head.chars().take(cols).collect(), COLS[2]));
    }
    let rows = rows.into_iter().map(|(s, c)| (middle(&s, cols), c)).collect();
    if small { Flaps { rows, cols, w: 5.0, h: 8.0, pitch: 8.2, left: 5.0, small } } else { Flaps { rows, cols, w: 8.0, h: 14.0, pitch: 16.5, left: 4.0, small } }
}
/// These letters in the middle of a row.
fn middle(s: &str, cols: usize) -> Vec<char> {
    let long = s.chars().count();
    let left = cols.saturating_sub(long) / 2;
    std::iter::repeat_n(' ', left).chain(s.chars()).chain(std::iter::repeat(' ')).take(cols).collect()
}
impl Flaps {
    /// What a flap turns from and to at `t`, and how far it has turned.
    fn turns(&self, t: f64, row: usize, i: usize, to: char, last: char) -> (char, char, f64) {
        let (r, n) = (row as f64 * 3.0 / self.rows.len() as f64, i as f64 * 19.0 / self.cols as f64);
        let run = |from: f64, end: f64, a: char, b: char| {
            const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPRSTUVWY0123456789";
            let (many, q) = (((end - from) / 0.075).ceil(), ((t - from) / 0.075).floor());
            let at = |j: f64| if j < 0.0 { a } else if j >= many - 1.0 { b } else { LETTERS[(rnd(r * 31.0 + n * 7.0 + j * 3.0 + from) * LETTERS.len() as f64) as usize] as char };
            (at(q - 1.0), at(q), if q >= many { 1.0 } else { (t - from) / 0.075 - q })
        };
        if t < PRESS + 0.2 { run(0.62, 0.85 + r * 0.1 + n * 0.026, ' ', to) } else { run(PRESS + 0.2 + n * 0.012, PRESS + 0.42 + n * 0.02 + r * 0.03, to, last) }
    }
    /// Every flap at `t`: where it is on the board, its colour and how it turns.
    fn each(&self, t: f64, mut f: impl FnMut(f64, f64, C, (char, char, f64))) {
        // (all aboard, in the first row or the middle of the small ones)
        let (farewell, own) = (middle("ALL ABOARD", self.cols), if self.small { 2 } else { 0 });
        for (j, (row, c)) in self.rows.iter().enumerate() {
            for (i, to) in row.iter().enumerate() {
                f(self.left + i as f64 * self.w, 4.0 + j as f64 * self.pitch, *c, self.turns(t, j, i, *to, if j == own { farewell[i] } else { ' ' }));
            }
        }
    }
    /// One flap with its letter.
    fn card(&self, letter: char, c: C) -> Px {
        const M: [&str; 10] = ["#....#", "##..##", "######", "######", "#.##.#", "##..##", "##..##", "##..##", "##..##", "##..##"];
        const N: [&str; 10] = ["##..##", "###.##", "###.##", "######", "######", "##.###", "##.###", "##..##", "##..##", "##..##"];
        const W: [&str; 10] = ["##..##", "##..##", "##..##", "##..##", "##..##", "##..##", "######", "######", "######", "##..##"];
        let (w, h, half) = (self.w, self.h, self.h / 2.0);
        let mut x = Px::new(w as i32, h as i32);
        x.rect(0.0, 0.0, w, h, 0x0B0C10);
        x.rect(1.0, 0.0, w - 1.0, half, 0x2D313D);
        x.rect(1.0, half, w - 1.0, half, 0x232630);
        x.rect(1.0, 0.0, w - 1.0, 1.0, 0x424758);
        match letter {
            'M' if !self.small => x.art(&M, &[('#', c)], 1.0, 2.0, false),
            'N' if !self.small => x.art(&N, &[('#', c)], 1.0, 2.0, false),
            'W' if !self.small => x.art(&W, &[('#', c)], 1.0, 2.0, false),
            _ if self.small => x.words(letter.encode_utf8(&mut [0; 4]), 2.5, 2.0, 1.0, c, None, flat),
            _ => x.words(letter.encode_utf8(&mut [0; 4]), 4.0, 2.0, 2.0, c, None, flat),
        }
        x
    }
    /// A flap on its way from one letter to the next, `u` of the way.
    fn draw(&self, x: &mut Px, a: f64, b: f64, c: C, (old, new, u): (char, char, f64)) {
        let (a, b, half) = (r(a), r(b), self.h / 2.0);
        let part = |card: &Px, lower: bool| {
            let mut l = Px::new(self.w as i32, half as i32);
            l.show(card, 0.0, if lower { -half } else { 0.0 });
            l
        };
        let next = self.card(new, c);
        if old == new || u >= 1.0 {
            x.show(&next, a, b);
            if !self.small {
                x.rect(a + 1.0, b + half, self.w - 1.0, 1.0, 0x0B0C10);
            }
            return;
        }
        let last = self.card(old, c);
        x.show(&part(&next, false), a, b);
        x.show(&part(&last, true), a, b + half);
        let tall = r(half * (1.0 - 2.0 * u).abs()).max(1.0);
        x.with(|x| {
            x.shift(a, if u < 0.5 { b + half - tall } else { b + half });
            x.scale(1.0, tall / half);
            x.show(&if u < 0.5 { part(&last, false) } else { part(&next, true) }, 0.0, 0.0);
        });
        x.rect(a + 1.0, b + half, self.w - 1.0, 1.0, 0x6B7080);
    }
}
/// Where the board is: how far to the right, and its top.
fn board_at(t: f64) -> (f64, f64) {
    let y = if t < DROP - 0.02 {
        45.0 + keys(t, &[(0.34, -62.0), (0.8, 0.0)]) - 3.0 * swing(t, 0.78, 7.0, 22.0).max(0.0)
    } else {
        mix(45.0, RAIL - 64.0, cl((t - DROP + 0.02) / 0.16).powi(2)) - 3.0 * swing(t, DROP + 0.14, 9.0, 26.0).max(0.0)
    };
    (if t > LEAVE { train_at(t) - 97.0 } else { 0.0 }, y)
}
fn board(x: &mut Px, y: f64, t: f64, l: &Flaps) {
    x.plate_by(0.0, r(y), &[(1.0, 0.0), (159.0, 0.0), (159.0, 55.0), (1.0, 55.0)], &tones(0x4A5268), 0.2, 0.0);
    x.rect(3.0, y + 3.0, 154.0, 50.0, 0x0B0C10);
    l.each(t, |a, b, c, how| l.draw(x, a, y + b, c, how));
    for q in [2.0, 156.0] {
        for j in [2.0, 51.0] {
            x.dot(q, y + j, 0xE8EAF2);
        }
    }
}
/// Letters that the square ones don't have (commas, accents, other alphabets) are written on their flaps.
fn other_letters(t: f64, cx: &Cx, g: &mut G) {
    let ((off, y), l) = (board_at(t), flaps(&cx.said));
    if t < 0.62 || off > 170.0 {
        return;
    }
    let missing = |c: char| c != ' ' && plain(c.encode_utf8(&mut [0; 4]), 1) == "BUDDY";
    g.with(|g| {
        g.only_chat();
        l.each(t, |a, b, c, (old, new, u)| {
            if missing(new) && (old == new || u >= 1.0) {
                let size = if l.small { 15.0 } else { 27.0 };
                let foot = r(y + b) + if l.small { 6.0 } else { 12.0 };
                g.text(new.encode_utf8(&mut [0; 4]), (r(off) + a + l.w / 2.0 + 0.5) * CP, foot * CP, true, size, c, Al::Mid);
            }
        });
    });
}
/// The buttons, on a little sign of their own under the board.
fn buttons(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(1.15, 0.0), (1.45, 1.0), (PRESS + 0.3, 1.0), (PRESS + 0.55, 0.0)]);
    let l = &cx.said.btn;
    if k <= 0.0 || l.is_empty() {
        return;
    }
    let (wide, y) = (g.buttons_wide(l), 283.0 - 10.0 * (1.0 - k));
    let sign = wide + 50.0;
    g.with(|g| {
        g.alpha(k);
        let small = (420.0 / sign).min(1.0);
        g.shift(224.0, y);
        g.scale(small, small);
        let hook = (sign / 2.0 - 16.0).min(74.0);
        for q in [-hook, hook] {
            g.line(&[(q, -5.0), (q, 6.0)], 0x8E93A8, 2.0);
        }
        g.round(-sign / 2.0, 0.0, sign, 42.0, 12.0, Some(0x282A36), Some((0x565B6C, 1.5)));
        g.buttons(l, -wide / 2.0, 5.0, cx.press(t, PRESS, PRESS + 0.25), k > 0.6);
    });
}

// ------------------------------------------------------------------------------- the train ---

fn train_at(t: f64) -> f64 {
    keys(t, &[(1.9, -190.0), (3.1, 30.0), (PRESS + 0.15, 30.0), (DROP - 0.05, 97.0), (LEAVE, 97.0), (LEAVE + 0.95, 340.0)])
}
fn wheel(x: &mut Px, a: f64, b: f64, rad: f64, turned: f64) {
    x.disc(a, b, rad, 0x15171D);
    x.disc(a, b, rad - 1.0, 0xB8324A);
    if rad > 3.0 {
        x.disc(a, b, rad - 2.0, 0x2A2D37);
        for q in [0.0, 1.57] {
            let (s, c) = (turned + q).sin_cos();
            let v = rad - 2.0;
            x.line(a - c * v, b - s * v, a + c * v, b + s * v, 0xE06A7C);
        }
    }
    x.rect(a - 1.0, b - 1.0, 2.0, 2.0, 0xFFC740);
}
fn engine(x: &mut Px, a: f64, turned: f64, clock: f64, smoke: f64) {
    let b = RAIL;
    for i in 0..11 {
        let n = i as f64;
        let u = (clock * 0.9 + n / 11.0) % 1.0;
        x.disc(a + 9.0 - u * (6.0 + 26.0 * smoke) + 3.0 * (n * 4.0 + clock).sin(), b - 31.0 - u * 22.0, (2.0 + 6.0 * u) * smoke * (1.0 - u * u * u), if i % 2 > 0 { 0xD9DEEA } else { 0xA9B1C4 });
    }
    let g = tones(0x2E8B7A);
    x.plate(a, b, &[(-27.0, -23.0), (-10.0, -23.0), (-10.0, -6.0), (-27.0, -6.0)], &g);
    x.rect(a - 23.0, b - 20.0, 9.0, 8.0, 0x0E1116);
    x.rect(a - 23.0, b - 20.0, 9.0, 7.0, 0xFFE2A0);
    x.rect(a - 19.0, b - 20.0, 1.0, 8.0, 0x1D5A50);
    x.plate(a, b, &[(-30.0, -27.0), (-8.0, -27.0), (-7.0, -24.0), (-31.0, -24.0)], &tones(0xB8324A));
    x.plate_by(a, b, &[(-10.0, -18.0), (13.0, -18.0), (16.0, -16.0), (16.0, -8.0), (13.0, -6.0), (-10.0, -6.0)], &g, 0.05, 0.0);
    for q in [-4.0, 4.0] {
        x.rect(a + q, b - 18.0, 2.0, 12.0, 0xFFC740);
    }
    x.rect(a + 14.0, b - 17.0, 2.0, 11.0, 0x1B1D25);
    x.plate(a, b, &[(6.0, -31.0), (13.0, -31.0), (12.0, -18.0), (7.0, -18.0)], &tones(0x3B3E49));
    x.rect(a + 4.0, b - 32.0, 11.0, 3.0, 0xFFC740);
    x.rect(a + 4.0, b - 32.0, 11.0, 1.0, 0xFFF1B8);
    x.disc(a - 1.0, b - 19.0, 3.6, 0xD99A1C);
    x.disc(a - 2.0, b - 20.0, 2.0, 0xFFE39A);
    x.disc(a + 17.0, b - 13.0, 3.0, 0x6B5210);
    x.disc(a + 17.0, b - 13.0, 2.0, 0xFFF6D0);
    x.rect(a - 29.0, b - 7.0, 46.0, 3.0, 0x23252D);
    x.plate(0.0, 0.0, &[(a + 14.0, b - 6.0), (a + 18.0, b - 6.0), (a + 24.0, b), (a + 12.0, b)], &[0xB8324A; 5]);
    x.line(a + 18.0, b - 5.0, a + 22.0, b - 1.0, 0xFF9AA8);
    for (q, rad) in [(-21.0, 5.0), (-8.0, 5.0), (4.0, 4.0), (12.0, 4.0)] {
        wheel(x, a + q, b - rad, rad, turned);
    }
    let (dx, dy) = (turned.cos() * 3.0, turned.sin() * 2.0);
    x.line(a - 21.0 + dx, b - 5.0 + dy, a - 8.0 + dx, b - 5.0 + dy, 0xD9DEEA);
    x.line(a - 8.0 + dx, b - 5.0 + dy, a + 6.0, b - 6.0, 0xD9DEEA);
}
/// The long flat truck behind it.
fn truck(x: &mut Px, a: f64, turned: f64) {
    x.rect(a - 4.0, RAIL - 6.0, 160.0, 2.0, 0x23252D);
    x.plate(a, RAIL, &[(0.0, -9.0), (152.0, -9.0), (152.0, -5.0), (0.0, -5.0)], &tones(0xA5683A));
    for i in (8..152).step_by(12) {
        x.rect(a + i as f64, RAIL - 8.0, 1.0, 2.0, 0x5F3818);
    }
    for q in [10.0, 24.0, 76.0, 128.0, 142.0] {
        wheel(x, a + q, RAIL - 3.0, 3.0, turned);
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let (m, (off, y), x) = (&mut l.m, board_at(t), train_at(t));
    let rails = keys(t, &[(1.3, 0.0), (1.9, 1.0), (7.0, 1.0), (7.4, 0.0)]);
    if rails > 0.0 {
        let w = 160.0 * rails;
        for i in (0..160).step_by(7).map(f64::from).filter(|i| *i < w) {
            m.rect(i, RAIL + 1.0, 4.0, 2.0, 0x5F3818);
        }
        m.rect(0.0, RAIL, w, 1.0, 0xC6CBDA);
    }
    if t > 0.34 && t < DROP {
        // what it hangs on
        for j in (40..160).step_by(3).filter(|j| (*j as f64) < y) {
            for q in [14.0, 144.0] {
                m.rect(q, j as f64, 2.0, 2.0, if j % 2 > 0 { 0x8E93A8 } else { 0x565B6C });
            }
        }
    }
    if x > -188.0 && x < 330.0 {
        truck(m, x - 93.0, x * 0.2);
        engine(m, x + 97.0, x * 0.2, cx.c, keys(t, &[(1.9, 1.0), (3.1, 0.35), (PRESS, 0.35), (PRESS + 0.4, 1.0)]));
    }
    if t > 0.34 && off < 170.0 {
        let mut b = Px::new(SW, SH);
        board(&mut b, y, t, &flaps(&cx.said));
        m.show(&b, off, 0.0);
    }
    let u = (t - DROP - 0.12) / 0.5;
    if u > 0.0 && u < 1.0 {
        for i in 0..12 {
            let n = i as f64;
            m.disc(80.0 + (n / 11.0 - 0.5) * 140.0 * (0.3 + u), RAIL - 7.0 - rnd(n + 3.0) * 7.0 * u, (2.6 + rnd(n)) * (1.0 - u), if i % 2 > 0 { 0x8E93A8 } else { 0xC9CBDA });
        }
    }
    m.clear(0.0, 0.0, 160.0, 44.0);
}

// --------------------------------------------------------------------------------- the crew ---

/// A railway cap, standing on `y`.
fn cap(x: &mut Px, y: f64, c: C) {
    x.plate(80.0, y, &[(-23.0, -15.0), (-14.0, -20.0), (14.0, -20.0), (23.0, -15.0), (18.0, -6.0), (-18.0, -6.0)], &tones(c));
    x.rect(62.0, y - 7.0, 36.0, 6.0, 0xB8324A);
    x.rect(62.0, y - 7.0, 36.0, 1.0, 0xF07A8C);
    x.rect(62.0, y - 2.0, 36.0, 1.0, 0x6E1626);
    x.disc(80.0, y - 9.0, 4.0, 0xA87410);
    x.disc(80.0, y - 9.0, 3.0, 0xFFC740);
    x.rect(79.0, y - 11.0, 2.0, 4.0, 0xFFF6D0);
    x.plate(80.0, y, &[(-20.0, -1.0), (20.0, -1.0), (15.0, 4.0), (-15.0, 4.0)], &[0x08090C, 0x15171D, 0x23262F, 0x3B3F4C, 0x8D93A6]);
}
fn whistle(x: &mut Px, a: f64, y: f64, t: f64, blows: f64) {
    x.rect(a - 5.0, y - 3.0, 13.0, 5.0, 0xC6CBDA);
    x.rect(a - 5.0, y - 3.0, 13.0, 1.0, PURE);
    x.disc(a - 5.0, y + 1.0, 4.5, 0x9DA3B5);
    x.disc(a - 6.0, y, 3.0, 0xE8EAF2);
    x.disc(a - 5.0 + (t * 30.0).cos() * blows, y + 1.0, 1.4, 0xB8324A);
    if blows > 0.05 {
        for i in [-1.0, 0.0, 1.0] {
            x.line(a + 11.0, y - 1.0, a + 11.0 + 8.0 * blows, y - 1.0 + i * 5.0 * blows, 0xFFF1B8);
        }
    }
}
/// The green flag, `k` of its size.
fn flag(x: &mut Px, a: f64, t: f64, k: f64) {
    let ((s, c), long) = ((-1.15 + 0.5 * (t * 7.0).sin()).sin_cos(), 30.0 * k);
    x.line_by(a, 104.0, a + c * long, 104.0 + s * long, 0xC98A4B, 2.0);
    for i in (0..20).filter(|i| (*i as f64) < 20.0 * k) {
        let wave = 1.8 * (t * 12.0 - i as f64 * 0.4).sin();
        for j in (0..14).filter(|j| (*j as f64) < 14.0 * k) {
            let far = long - 15.0 + j as f64;
            x.dot(a + c * far + i as f64, 104.0 + s * far + wave, if j % 7 == 0 { 0x8FF0B8 } else if i % 5 == 0 { 0x23935A } else { 0x35C97A });
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.12, 0.0), (0.8, 1.0), (6.35, 1.0), (7.2, 0.0)]);
    let mut p = cx.go(k, 224.0, 412.0, 0.8, 0.0);
    p.x -= 62.0 * bump(t, 5.45, 7.1);
    let blows = bump(t, PRESS + 0.1, PRESS + 0.65);
    let waves = keys(t, &[(PRESS + 0.05, 0.0), (PRESS + 0.3, 1.0), (6.15, 1.0), (6.4, 0.0)]);
    let gone = cl((t - 6.2) / 0.65);
    e.open = 1.0 - 0.55 * blows;
    e.blink(t, 2.5);
    e.x = keys(t, &[(1.3, 0.0), (2.1, -12.0), (3.1, 10.0), (3.5, 0.0), (6.1, 0.0), (6.6, 14.0), (7.1, 0.0)]);
    e.y = keys(t, &[(0.8, 0.0), (1.05, -7.0), (1.5, -7.0), (1.8, 0.0)]);
    e.joyful(t, 3.3, 4.6, 5.0);
    e.joyful(t, 6.2, 7.1, 6.0);
    let mut a = Actor::at(p, e, Whose::Lead);
    let on = ease((t - 0.45) / 0.3);
    if on <= 0.0 || gone >= 1.0 {
        return a;
    }
    a.over = Some(Box::new(move |x| {
        let (dx, dy) = (e.x / SQ, e.y / SQ);
        let mut hat = Px::new(160, 160);
        cap(&mut hat, 67.0 - 24.0 * (1.0 - on), 0x2F4C9C);
        hat.thin(on);
        if gone > 0.0 {
            toss(x, &hat, 57.0, gone, dx);
        } else {
            x.show(&hat, dx, dy);
        }
        if t > 1.0 && t < 6.3 {
            whistle(x, 80.0 + dx, 99.0 + dy - if blows > 0.1 { 2.0 } else { 0.0 }, t, blows);
        }
        if waves > 0.0 {
            flag(x, 116.0 + dx, t, waves);
        }
    }));
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let clock = cx.c;
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let w = worn(t, [0.75, 0.4, 0.45, 1.2, 1.3][i], [6.3, 5.45, 5.35, 6.7, 6.7][i], i);
        let (hat, holds): (Art, Art) = match i {
            // the driver: up on the cab, then running along the truck to stay with us
            0 => {
                let k = keys(t, &[(0.7, 0.0), (1.4, 1.0), (6.3, 1.0), (7.15, 0.0)]);
                let far = ((train_at(t) + 79.0) * CP).max(305.0);
                let x = if far < 380.0 { far } else { 380.0 + 24.0 * ((far - 380.0) / 24.0).tanh() };
                let runs = keys(t, &[(5.0, 0.0), (5.2, 1.0), (5.75, 1.0), (5.9, 0.0)]);
                let y = keys(t, &[(2.3, 482.0), (2.75, 452.0), (5.0, 452.0), (5.45, 498.0), (DROP, 498.0), (DROP + 0.26, 344.0)]);
                q.near(cx, i, k, x, y - 5.0 * runs * (t * 15.0).sin().abs(), 0.36, 20.0, 2);
                q.look(k, if t < 2.8 { x - 150.0 } else if t < 5.0 { 430.0 } else { x - 90.0 }, y + 10.0);
                let hat = move |x: &mut Px| {
                    cap(x, 68.0, c);
                    for d in [71.0, 89.0] {
                        x.disc(d, 54.0, 5.0, 0x15171D);
                        x.disc(d, 54.0, 3.4, 0x8FC0F2);
                        x.rect(d - 2.0, 52.0, 2.0, 1.0, PURE);
                    }
                };
                (Box::new(hat), Box::new(|x| x.plate(80.0, 96.0, &[(-14.0, 0.0), (14.0, 0.0), (4.0, 7.0), (-4.0, 7.0)], &tones(0xB8324A))))
            }
            // a passenger with a case and a watch
            1 => {
                let k = keys(t, &[(0.4, 0.0), (1.1, 1.0), (5.4, 1.0), (6.2, 0.0)]);
                let hop = 7.0 * ((t - PRESS) * 9.0).sin().abs() * keys(t, &[(PRESS, 0.0), (PRESS + 0.2, 1.0), (5.3, 1.0), (5.5, 0.0)]);
                let late = keys(t, &[(2.2, 0.0), (2.4, 1.0), (3.0, 1.0), (3.2, 0.0), (3.9, 0.0), (4.1, 1.0), (4.5, 1.0), (4.7, 0.0)]);
                q.near(cx, i, k, 66.0, 398.0 - hop, 0.42, 14.0, 0);
                q.e.y += k * mix(-9.0, 11.0, late);
                q.e.x += k * mix(10.0, -9.0, late);
                (Box::new(move |x| trilby(x, c)), Box::new(move |x| case_and_watch(x, clock)))
            }
            // one behind a newspaper, who peeps over it
            2 => {
                let k = keys(t, &[(0.45, 0.0), (1.15, 1.0), (5.3, 1.0), (6.1, 0.0)]);
                let peeps = keys(t, &[(2.5, 0.0), (2.75, 1.0), (3.3, 1.0), (3.5, 0.0), (4.8, 0.0), (4.95, 1.0)]);
                q.near(cx, i, k, 390.0, 352.0, 0.4, 14.0, 0);
                q.e.y += k * mix(9.0, -7.0, peeps);
                q.e.x += k * mix(6.0 * (clock * 3.0).sin(), -6.0, peeps);
                (Box::new(move |x| flat_cap(x, c)), Box::new(move |x| newspaper(x, 87.0 + peeps * 7.0, c)))
            }
            // the rest wave their handkerchiefs
            _ => {
                let waves = keys(t, &[(4.95, 0.0), (5.2, 1.0), (6.6, 1.0), (6.8, 0.0)]);
                q.e.y -= 3.0 * waves * (t * 7.0 + n).sin().abs();
                (Box::new(move |x| cap(x, 68.0, c)), Box::new(move |x| handkerchief(x, t, n, waves)))
            }
        };
        let e = q.e;
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| hat(x));
            if w > 0.05 {
                thinned(x, w, |x| holds(x));
            }
        }));
    }
}
fn trilby(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 68.0, &[(-14.0, -1.0), (-14.0, -11.0), (-8.0, -16.0), (8.0, -16.0), (14.0, -11.0), (14.0, -1.0)], &t);
    x.rect(66.0, 63.0, 28.0, 4.0, t[0]);
    x.plate(80.0, 68.0, &[(-23.0, -2.0), (23.0, -2.0), (20.0, 2.0), (-20.0, 2.0)], &t);
}
fn case_and_watch(x: &mut Px, clock: f64) {
    x.plate(109.0, 110.0, &[(-15.0, -9.0), (15.0, -9.0), (15.0, 11.0), (-15.0, 11.0)], &tones(0x9A5B2C));
    x.rect(103.0, 97.0, 12.0, 2.0, 0x5F3818);
    x.rect(103.0, 97.0, 2.0, 5.0, 0x5F3818);
    x.rect(113.0, 97.0, 2.0, 5.0, 0x5F3818);
    x.rect(100.0, 101.0, 2.0, 20.0, 0xE9B63A);
    x.rect(117.0, 101.0, 2.0, 20.0, 0xE9B63A);
    x.rect(104.0, 107.0, 8.0, 6.0, 0xF4F5FA);
    for (rad, c) in [(8.0, 0x8A5A10), (7.0, 0xF0C04A), (5.0, 0xF5EFDC)] {
        x.disc(52.0, 105.0, rad, c);
    }
    x.line(52.0, 105.0, 52.0, 101.0, 0x23252C);
    x.line(52.0, 105.0, 52.0 + 4.0 * (clock * 6.0).sin(), 105.0 - 4.0 * (clock * 6.0).cos(), 0xB8324A);
    x.line(52.0, 96.0, 58.0, 88.0, 0xD9A32A);
}
fn flat_cap(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate_by(80.0, 68.0, &[(-19.0, 1.0), (-18.0, -8.0), (-9.0, -14.0), (9.0, -14.0), (18.0, -8.0), (19.0, 1.0)], &t, 0.2, 0.0);
    x.plate(80.0, 68.0, &[(-24.0, -1.0), (6.0, -1.0), (6.0, 3.0), (-20.0, 3.0)], &t);
    x.rect(79.0, 52.0, 3.0, 2.0, t[4]);
}
fn newspaper(x: &mut Px, y: f64, c: C) {
    x.plate(80.0, y, &[(-29.0, 2.0), (0.0, 0.0), (0.0, 33.0), (-29.0, 31.0)], &[0x8E93A8, 0xC9CBDA, 0xE8E6DC, 0xF5F3EA, PURE]);
    x.plate(80.0, y, &[(0.0, 0.0), (29.0, 2.0), (29.0, 31.0), (0.0, 33.0)], &[0x7A7F92, 0xB4B7C6, 0xD6D4CA, 0xE8E6DC, 0xF5F3EA]);
    x.words("NEWS", 65.0, y + 6.0, 1.0, 0x23252C, None, flat);
    for j in (0..5).map(f64::from) {
        x.rect(55.0, y + 14.0 + j * 3.0, 21.0, 1.0, 0x8E93A8);
        x.rect(85.0, y + 7.0 + j * 5.0, 20.0, 1.0, 0x8E93A8);
    }
    x.rect(87.0, y + 13.0, 16.0, 8.0, c);
}
fn handkerchief(x: &mut Px, t: f64, late: f64, k: f64) {
    if k <= 0.0 {
        return;
    }
    let (s, c) = (-1.3 + 0.5 * (t * 8.0 + late).sin()).sin_cos();
    let (a, b) = (106.0 + c * 10.0, 84.0 + s * 14.0);
    x.line_by(105.0, 92.0, a, b, 0xC98A4B, 2.0);
    for n in (0..12).map(f64::from).filter(|n| *n < 12.0 * k) {
        x.rect(a + n, b - 5.0 + 2.0 * (t * 13.0 - n * 0.5).sin(), 1.0, 9.0, if n % 5.0 == 4.0 { 0xC9CBDA } else { PURE });
    }
}
