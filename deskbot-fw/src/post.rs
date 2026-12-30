//! Message Animations: what the face does when something is sent or comes in through Intercom. Eight of them are here, one
//! after another in the settings' order; the bridge says which one plays. The sending end, the end it arrives at, and the
//! card itself coming up from below, which lifts the eyes out over the top. The Windows Companion compiles this file too;
//! what several of them do together is in its own grp/post.rs, drawn with the same pen.

use super::postpen::{bump, chance, clamp, cos, ease, hex, hill, keys, mix, root, sin, Art, Pal, Pen, Words};
use alloc::string::String;
use core::f32::consts::{PI, TAU};

pub const VIOLET: u16 = hex(0xB9A3FF);
pub const PURPLE: u16 = hex(0x5438D9);
pub const SHELL: u16 = hex(0xF2F0FF);
pub const GOLD: u16 = hex(0xFFC740);
pub const AMBER: u16 = hex(0xFFAE21);
pub const RED: u16 = hex(0xFF4A4A);
pub const WHITE: u16 = 0xFFFF;
pub const CREAM: u16 = hex(0xF5EFDC);
pub const INK: u16 = hex(0x2A2540);
const SKY: u16 = hex(0x94BEFF);
const FOAM: u16 = hex(0xBFE0FF);
/// One square of the films' pixel art: 6 of the bot's pixels.
pub const Q: f32 = 3.125;
/// The middle between the eyes, looking straight ahead.
pub const MID: (f32, f32) = (125.0, 107.5);

/// How many there are, and which: 1 to 8.
pub const FILMS: u8 = 8;
pub const STAMP: u8 = 1;
pub const PIGEON: u8 = 2;
pub const BUBBLE: u8 = 3;
pub const BOTTLE: u8 = 4;
pub const BUTTON: u8 = 5;
pub const CRIER: u8 = 6;
pub const MEGAPHONE: u8 = 7;
pub const ON_AIR: u8 = 8;

/// The times in each one (s, as filmed): the sending is over (with a smile, and without); the end it comes in at starts, the
/// words are up, and it's over.
struct Times {
    sent: f32,
    gone: f32,
    from: f32,
    up: f32,
    over: f32,
}
const TIMES: [Times; 8] = [
    Times { sent: 4.6, gone: 2.9, from: 2.3, up: 3.62, over: 4.05 },
    Times { sent: 4.0, gone: 2.5, from: 2.2, up: 4.12, over: 4.5 },
    Times { sent: 4.6, gone: 3.1, from: 2.3, up: 4.28, over: 4.65 },
    Times { sent: 4.7, gone: 3.6, from: 2.2, up: 4.8, over: 5.0 },
    Times { sent: 2.6, gone: 2.6, from: 1.3, up: 1.63, over: 4.15 },
    Times { sent: 3.8, gone: 3.3, from: 2.35, up: 3.35, over: 7.1 },
    Times { sent: 4.0, gone: 2.85, from: 1.4, up: 2.95, over: 3.0 },
    Times { sent: 4.1, gone: 3.45, from: 2.2, up: 3.7, over: 7.35 },
];
/// Those that show the words themselves stop here until they've been read, and go on from there.
const HOLD: [f32; 2] = [6.05, 6.68];
/// The card comes up, and goes down again.
const RISE: f32 = 0.5;
const SINK: f32 = 0.55;

/// The banner of joined Companions (grp/post.rs in the Companion): their six are 9 to 14 here.
pub const BANNER: u8 = 14;
/// Asks for this one's part in what joined Companions do with this film: its words, and the card's heading. None: it isn't
/// joined, or none of theirs suits.
pub type Ask<'a> = &'a mut dyn FnMut(&Film, &str, &str) -> Option<Post>;
/// What one of a joined group does in an animation they do together, which only the Companion has. For a moment of it: `t` as
/// filmed, and the seconds it has really been.
pub type Part = alloc::boxed::Box<dyn Fn(f32, f32, &mut Pen, &mut Eyes) -> f32 + Send>;
pub struct Troupe {
    pub part: Part,
    /// the words are up; it stays here till they've been read; it's over; all as filmed
    pub up: f32,
    pub hold: Option<f32>,
    pub over: f32,
    /// a sound of its own, and when
    pub sound: Option<(u8, f32)>,
}

/// Which one to play and how, as the bridge has it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Film {
    /// 0: none
    pub n: u8,
    /// 0 it comes in here; 1 it's sent from here, and then the card comes up; 2 it's sent, and then it comes in
    pub side: u8,
    /// percent
    pub speed: u8,
    /// a tap goes straight to the words
    pub skip: bool,
    /// not over a full-screen app; and the way Windows has its own animations (Companion)
    pub full: bool,
    pub windows: bool,
    /// the one for several joined Companions (0: none), and whether there's one for the open chat box
    pub joined: u8,
    pub boxed: bool,
    /// how long what's played with it lasts, in seconds (joined Companions and a voice note)
    pub secs: u8,
}
impl Film {
    /// The bridge's own numbers: which, side, speed, ways (1 a tap skips, 2 not over a full screen, 4 as Windows has it), the
    /// one for joined Companions, and whether there's one for the chat box.
    pub fn read(l: &[i32]) -> Option<Film> {
        let &[n, side, speed, ways, ref more @ ..] = l else { return None };
        let on = |b: i32| ways & b != 0;
        let more = |i: usize| more.get(i).copied().unwrap_or(0);
        Some(Film { n: n.clamp(0, FILMS as i32) as u8, side: side.clamp(0, 2) as u8, speed: speed.clamp(50, 200) as u8, skip: on(1), full: on(2), windows: on(4), joined: more(0).clamp(0, 6) as u8, boxed: more(1) == 1, secs: more(2).clamp(0, 255) as u8 })
    }
    /// It has the words in it, so there's no card.
    pub fn tells(&self) -> bool {
        self.n == CRIER || self.n == ON_AIR || self.n == BANNER
    }
}

/// Where the eyes are, in units from where they rest, and what size.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Eyes {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub size: f32,
    pub roll: f32,
    pub glad: bool,
}
pub const REST: Eyes = Eyes { x: 0.0, y: 0.0, w: 1.0, h: 1.0, size: 1.0, roll: 0.0, glad: false };
impl Eyes {
    pub fn look(&mut self, x: f32, y: f32, k: f32) {
        // (near enough the hyperbolic tangent)
        let soft = |v: f32| {
            let v = v.clamp(-3.0, 3.0);
            v * (27.0 + v * v) / (27.0 + 9.0 * v * v)
        };
        self.x += 22.0 * soft((x - 125.0) / 125.0) * k;
        self.y += 17.0 * soft((y - 107.0) / 125.0) * k;
    }
    /// A smile from a to b, with a small hop.
    pub fn joy(&mut self, t: f32, a: f32, b: f32, hop: f32) {
        self.glad |= t > a && t < b;
        self.y -= hop * hill(t, a, a + 0.45);
    }
    pub fn blink(&mut self, t: f32, a: f32) {
        self.h *= 1.0 - 0.94 * bump(t, a, a + 0.23);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Send,
    In,
    /// only the card, coming up
    Rise,
    /// it's going down again, and the eyes come back
    Sink,
    /// its part of one that joined ones do together
    Together,
}
/// One that's playing.
pub struct Post {
    film: Film,
    stage: Stage,
    /// when this part of it began, and how far in
    at: u64,
    from: f32,
    /// the words have been read: it went on from there then
    left: Option<u64>,
    /// this many ms into this part of it; and as filmed (s)
    pub t: f32,
    pub pen: Pen,
    pub eyes: Eyes,
    /// how far up the card is, 0 to 1
    pub lift: f32,
    /// what's announced and who by, in letters there are
    text: String,
    who: String,
    troupe: Option<Troupe>,
}
impl Post {
    /// Its part of what joined Companions do together, from `at` on. `sent`: no card comes with it here.
    #[allow(dead_code)]
    pub fn together(film: Film, troupe: Troupe, sent: bool, at: u64) -> Post {
        let mut p = Post::new(film, sent, at);
        (p.stage, p.from, p.troupe) = (Stage::Together, 0.0, Some(troupe));
        p
    }
    pub fn new(film: Film, sent: bool, now: u64) -> Post {
        let stage = if sent || film.side > 0 { Stage::Send } else { Stage::In };
        let mut p = Post { film, stage, at: now, from: 0.0, left: None, t: 0.0, pen: Pen::default(), eyes: REST, lift: 0.0, text: String::new(), who: String::new(), troupe: None };
        if sent {
            p.film.side = 9;
        }
        p.enter(stage, now);
        p
    }
    /// The card that's up goes down.
    pub fn sink(now: u64) -> Post {
        let mut p = Post::new(Film { speed: 100, n: 1, ..Film::default() }, false, now);
        (p.stage, p.from, p.lift) = (Stage::Sink, 0.0, 1.0);
        p
    }
    /// What's announced, and by whom, for the ones that show it themselves. `words`: the same in the bot's own letters.
    pub fn words(&mut self, text: &str, who: &str, words: Words) {
        let plain = |s: &str, most: usize| s.chars().map(|c| if c == '\u{2019}' { '\'' } else { c }).filter(|c| c.is_ascii() && (*c == ' ' || super::drawn(c.to_ascii_uppercase() as u8))).take(most).collect::<String>();
        let mut who = plain(who, 18);
        // (as it's written on that one)
        who = match (self.film.n == ON_AIR, who.is_empty()) {
            (true, false) => alloc::format!("FROM {who}"),
            (false, false) if who.len() <= 12 => alloc::format!("ANNOUNCEMENT - {who}"),
            (false, _) => "ANNOUNCEMENT".into(),
            _ => who,
        };
        (self.text, self.who, self.pen.words) = (plain(text, 200), who, words);
    }
    fn times(&self) -> &'static Times {
        &TIMES[(self.film.n.clamp(1, FILMS) - 1) as usize]
    }
    fn enter(&mut self, stage: Stage, now: u64) {
        (self.stage, self.at, self.left) = (stage, now, None);
        self.from = if stage == Stage::In { self.times().from } else { 0.0 };
    }
    fn speed(&self) -> f32 {
        // (an urgent one's words are never late)
        if self.film.n == BUTTON && self.stage == Stage::In { 1.0 } else { self.film.speed.clamp(50, 200) as f32 / 100.0 }
    }
    fn clock(&self, now: u64) -> f32 {
        let s = |since: u64| now.saturating_sub(since) as f32 / 1000.0 * self.speed();
        let t = self.from + s(self.at);
        let Some(hold) = self.hold() else { return t };
        self.left.map_or(t.min(hold), |l| hold + s(l))
    }
    /// Where it waits till its words have been read.
    fn hold(&self) -> Option<f32> {
        match self.stage {
            Stage::In if self.film.tells() => Some(HOLD[usize::from(self.film.n == ON_AIR)]),
            Stage::Together => self.troupe.as_ref().and_then(|t| t.hold),
            _ => None,
        }
    }
    /// The words can be read (and the buttons used).
    pub fn up(&self) -> bool {
        match self.stage {
            Stage::Send => false,
            Stage::In => self.t >= self.times().up,
            Stage::Rise => self.t >= RISE * 0.8,
            Stage::Sink => true,
            Stage::Together => self.troupe.as_ref().is_some_and(|p| self.t >= p.up),
        }
    }
    /// It's still being sent, or it's only a card going down: there are no words on the face.
    pub fn sending(&self) -> bool {
        self.stage == Stage::Send
    }
    pub fn sinking(&self) -> bool {
        self.stage == Stage::Sink
    }
    /// What happens here is only that it's sent: no card belongs to it.
    pub fn only_sends(&self) -> bool {
        self.film.side == 9
    }
    pub fn film(&self) -> &Film {
        &self.film
    }
    /// A tap: straight to the words, or if it's being sent, on with it. True: it did something.
    pub fn hurry(&mut self, now: u64) -> bool {
        if !self.film.skip || self.up() {
            return false;
        }
        match self.stage {
            Stage::Send => self.from = 99.0,
            Stage::Together => (self.at, self.from) = (now, self.troupe.as_ref().map_or(99.0, |p| if self.film.side == 9 && p.hold.is_none() { 99.0 } else { p.up })),
            _ => (self.at, self.from) = (now, if self.stage == Stage::Rise { RISE } else { self.times().up }),
        }
        true
    }
    /// What it said has been read: the scroll rolls up, or the news is over.
    pub fn read(&mut self, now: u64) {
        if let Some(hold) = self.hold().filter(|_| self.left.is_none()) {
            (self.left, self.from) = (Some(now), hold);
        }
    }
    /// It was hurried on; and its words have been read.
    #[allow(dead_code)]
    pub fn hurried(&self) -> bool {
        self.from > 0.0 && self.left.is_none()
    }
    #[allow(dead_code)]
    pub fn leaving(&self) -> bool {
        self.left.is_some()
    }
    /// It has come to its end by itself, or nearly.
    #[allow(dead_code)]
    pub fn ending(&self) -> bool {
        self.troupe.as_ref().is_some_and(|p| self.t > p.over - 0.4)
    }
    /// One that several do together.
    #[allow(dead_code)]
    pub fn joint(&self) -> bool {
        self.stage == Stage::Together
    }
    /// A sound of its own that has come due.
    pub fn own_sound(&mut self) -> Option<u8> {
        let t = self.t;
        self.troupe.as_mut()?.sound.take_if(|s| t >= s.1).map(|s| s.0)
    }
    /// Its sound and when it's due (ms from its start), if this is where that is.
    pub fn sound(&self) -> Option<u8> {
        match self.stage {
            Stage::Send => Some((self.film.n - 1) * 2),
            Stage::In => Some((self.film.n - 1) * 2 + 1),
            _ => None,
        }
    }
    pub fn pace(&self) -> u8 {
        self.film.speed
    }
    fn end(&self) -> f32 {
        match self.stage {
            Stage::Send if self.film.side == 9 => self.times().sent,
            Stage::Send => self.times().gone,
            Stage::In => self.times().over,
            Stage::Rise => RISE,
            Stage::Sink => SINK + 0.6,
            Stage::Together => self.troupe.as_ref().map_or(0.0, |p| p.over),
        }
    }
    /// It's over now, with nothing to come after it.
    pub fn over(&self, now: u64) -> bool {
        self.clock(now) >= self.end() && !(self.stage == Stage::Send && matches!(self.film.side, 1 | 2))
    }
    /// Work out the picture for now. False: it's over. True and a new part of it: `Some(true)`.
    /// `drift`: how far the eyes are from where they rest anyway (units), for what's worn on them.
    pub fn step(&mut self, now: u64, drift: (f32, f32)) -> Option<bool> {
        let mut new = false;
        self.t = self.clock(now);
        if self.t >= self.end() {
            match (self.stage, self.film.side) {
                (Stage::Send, 1) => self.enter(Stage::Rise, now),
                (Stage::Send, 2) => self.enter(Stage::In, now),
                _ => return None,
            }
            new = true;
            self.t = self.clock(now);
        }
        let (t, mut e) = (self.t, REST);
        let mut pen = core::mem::take(&mut self.pen);
        pen.wipe((0.0, 0.0));
        self.lift = 0.0;
        match self.stage {
            Stage::Send => {
                send(self.film.n, t, self.film.side == 9, drift, &mut pen, &mut e);
            }
            Stage::In => {
                let hold = self.t >= HOLD[usize::from(self.film.n == ON_AIR)] && self.left.is_none();
                // (the time that goes on while the words wait)
                let going = now.saturating_sub(self.at) as f32 / 1000.0;
                self.lift = arrive(self.film.n, t, (hold, going), drift, (&self.text, &self.who), &mut pen, &mut e);
            }
            Stage::Together => {
                let going = now.saturating_sub(self.at) as f32 / 1000.0;
                self.lift = self.troupe.as_ref().map_or(0.0, |p| (p.part)(t, going, &mut pen, &mut e));
            }
            Stage::Rise => self.lift = ease(t / RISE),
            Stage::Sink => {
                self.lift = 1.0 - ease(t / SINK);
                e.joy(t, 0.25, SINK + 0.4, 7.0);
            }
        }
        e.y -= 205.0 * self.lift;
        (self.pen, self.eyes) = (pen, e);
        Some(new)
    }
}

// ------------------------------------------------------------------ what's in them ---

const ENV: Pal = &[(b'e', hex(0x8E86B8)), (b's', SHELL), (b'f', hex(0xA79FCE)), (b'g', hex(0xC9C2E8)), (b'd', hex(0xD9D3F2)), (b'p', PURPLE), (b'w', WHITE)];
/// An envelope about (0, 0), 20 by 13 squares of `p`. `open`: its flap is up this far; `seal`: the stamp on it, 0 to 1.
pub fn envelope(pen: &mut Pen, p: f32, open: f32, seal: f32) {
    // (in half squares: the stamp is half a square off)
    let flap = if open > 0.02 { (8.0 * open + 0.5) as i32 } else { 0 };
    let s = if seal > 0.0 { ((5.0 * seal + 0.5) as i32 | 1).max(1) } else { 0 };
    pen.made((40, 44), ENV, -10.0 * p, -15.5 * p, p / 2.0, |u, v| {
        let (i, j) = (u as i32 / 2, v as i32 / 2 - 9);
        if j < 0 {
            let n = -1 - j;
            let side = ((n as f32 * 1.15 / open.max(0.4)).min(9.0) + 0.5) as i32;
            return if n >= flap || i < side || i >= 20 - side { b'.' } else if n == flap - 1 { b'e' } else { b'd' };
        }
        let (a, b) = (u as i32 - 15, v as i32 - 26);
        if s > 0 && (5 - s..5 + s).contains(&a) && (5 - s..5 + s).contains(&b) {
            let line = s == 5 && (3..7).contains(&b) && ((2..4).contains(&a) || (6..8).contains(&a));
            return if line { b'w' } else { b'p' };
        }
        if i == 0 || i == 19 || j == 0 || j == 12 {
            return b'e';
        }
        let n = i.min(19 - i) - 1;
        if (0..9).contains(&n) {
            if open < 0.5 && j == 1 + n * 3 / 4 {
                return b'f';
            }
            if open >= 0.5 && j == 11 - n * 3 / 5 {
                return b'g';
            }
        }
        b's'
    });
}
const PIG: Pal = &[(b'o', hex(0x4A4D66)), (b'b', hex(0x9AA3C7)), (b'l', hex(0xC6CDE6)), (b'e', hex(0x15151D)), (b'y', hex(0xFFB43A)), (b'g', hex(0x58C9A0)), (b'v', hex(0x8D6FD6))];
const BODY: &Art = &["..............oooo..", ".............obbbbo.", ".............obbebyy", ".............ogvgbo.", "oo........oooobbbbo.", "obooooooooobbbbbbbo.", ".obbbbbbbbbbbbbbbbo.", "..oobbbbbbbbbbbbbo..", "....oollllllllooo...", "......oooooooo......", ".........y..y......."];
const WING_UP: &Art = &["....oo......", "....obo.....", "....obbo....", ".....obbo...", ".....olbbo..", "......olbbo.", "......olbbbo", ".......obbbo"];
const WING_DOWN: &Art = &[".obbbbbo", ".olbbbo.", ".olbbo..", "olbbo...", "olbo....", "obo.....", "oo......"];
const WING_MID: &Art = &["ooooooooo...", ".olbbbbbbo..", "..olllbbbo..", "....oooooo.."];
/// A pigeon flying to the right about (0, 0), with or without the letter.
fn pigeon(pen: &mut Pen, t: f32, letter: bool) {
    let (p, beat) = (Q, t * 3.1);
    let f = beat - (beat as i32) as f32;
    pen.at(0.0, -4.0 * p * cos(f * TAU) * 0.35, 0.0, 1.0, |pen| {
        if letter {
            pen.at(p, 9.0 * p, 0.0, 1.0, |pen| envelope(pen, p * 0.62, 0.0, 1.0));
        }
        pen.art(BODY, PIG, -10.0 * p, -6.0 * p, p);
        if f < 0.34 {
            pen.art(WING_UP, PIG, -8.0 * p, -9.0 * p, p);
        } else if !(0.5..=0.84).contains(&f) {
            pen.art(WING_MID, PIG, -9.0 * p, -3.0 * p, p);
        } else {
            pen.art(WING_DOWN, PIG, -5.0 * p, -p, p);
        }
    });
}
/// One that comes loose at `a` and rocks down.
fn feather(pen: &mut Pen, t: f32, a: f32, x: f32, y: f32) {
    let k = (t - a) / 1.5;
    if k > 0.0 && k < 1.0 {
        pen.faint(1.0 - ((k - 0.7) / 0.3).max(0.0), |pen| {
            pen.at(x + 16.0 * sin(k * 9.0), y + 70.0 * k, 0.7 * cos(k * 9.0), 1.0, |pen| {
                pen.rect(-8.0, -2.0, 16.0, 4.0, hex(0xC6CDE6));
                pen.rect(-4.0, -4.0, 9.0, 2.0, hex(0x9AA3C7));
            });
        });
    }
}
const NOTE: [f32; 7] = [3.0, 6.0, 8.0, 11.0, 8.0, 5.0, 3.0];
fn bubble(pen: &mut Pen, r: f32, bars: f32, t: f32) {
    let w = 0.04 * sin(t * 5.0);
    let (rx, ry) = (r * (1.0 + w), r * (1.0 - w));
    pen.faint(0.16, |pen| pen.oval(0.0, 0.0, rx, ry, 0.0, SKY));
    pen.oval(0.0, 0.0, rx, ry, 2.6, SKY);
    pen.oval(-r * 0.45, -r * 0.5, r * 0.15, r * 0.12, 0.0, hex(0xDDE6FF));
    if bars > 0.0 {
        for (i, b) in NOTE.iter().enumerate() {
            let (h, w) = (b * r / 16.0 * bars, r * 0.11);
            pen.round((i as f32 - 3.0) * r * 0.2 - w / 2.0, -h, w, h * 2.0, w / 2.0, 0.0, VIOLET);
        }
    }
}
const GLASS: Pal = &[(b'o', hex(0x2F6F63)), (b'g', hex(0x5CCBB0)), (b'l', hex(0xA8F0DE)), (b'n', SHELL), (b'v', PURPLE), (b'c', hex(0xC98A4B)), (b'd', hex(0x8A5A2C))];
const BOTTLES: [&Art; 2] = [
    &["..oooooooooo........", ".olllllllllgo.......", "ollgggggggggggooooo.", "olgggggggggggggggggo", "oggggggggggggggggggo", "ogggggggggggggooooo.", ".oggggggggggo.......", "..oooooooooo........"],
    &["..oooooooooo........", ".olllllllllgo.......", "ollnnnnnnnnnggooooo.", "olgnvnvvnvnvgggggggo", "oggnvnvvnvnvgggggggo", "oggnnnnnnnnnggooooo.", ".oggggggggggo.......", "..oooooooooo........"],
];
const CORK: &Art = &["cccccccccccccddddd"];
/// A bottle on its side about (0, 0). `out`: the cork flies off; `full`: the note is in it.
fn bottle(pen: &mut Pen, out: f32, full: bool) {
    let p = Q;
    pen.art(BOTTLES[usize::from(full)], GLASS, -10.0 * p, -4.0 * p, p);
    if out < 1.0 {
        pen.faint(1.0 - ease((out - 0.6) / 0.4), |pen| {
            pen.at_xy(8.6 * p + 40.0 * out, -30.0 * sin(PI * (out * 0.9).min(1.0)), out * 5.0, (1.0, 1.0), |pen| {
                pen.at_xy(0.0, -1.5 * p, 0.0, (2.2 * p / 18.0, 3.0 * p), |pen| pen.art(CORK, GLASS, 0.0, 0.0, 1.0));
            });
        });
    }
}
fn sea_y(t: f32, x: f32, h: f32) -> f32 {
    250.0 - h + 5.0 * sin(x / 26.0 + t * 2.4)
}
/// The sea along the bottom, this high; what's in front of what floats on it, or behind.
fn sea(pen: &mut Pen, t: f32, h: f32, front: bool) {
    if h <= 0.0 {
        return;
    }
    let p = Q * 2.0;
    let (deep, edge) = if front { (hex(0x2B56B8), hex(0x5B93F0)) } else { (hex(0x3F7BE0), FOAM) };
    for i in 0..41 {
        let x = i as f32 * p;
        let y = sea_y(t, x, h) + if front { 9.0 } else { 0.0 };
        let y = ((y / Q + 0.5) as i32) as f32 * Q;
        pen.rect(x, y, p, 260.0, deep);
        if !front || i % 3 == 0 {
            pen.rect(x, y, p, Q, edge);
        }
    }
}
/// The big red button, about the middle of its plinth's top.
fn button(pen: &mut Pen, down: f32) {
    let p = Q;
    for i in 0..16 {
        for j in 0..7 {
            let col = if j == 0 { hex(0x565A70) } else if (i + j) % 4 < 2 { GOLD } else { hex(0x23252D) };
            pen.rect((i - 8) as f32 * 2.0 * p, (j + 1) as f32 * 2.0 * p, 2.0 * p, 2.0 * p, col);
        }
    }
    pen.rect(-12.0 * p, 0.0, 24.0 * p, 2.0 * p, hex(0x15151D));
    let h = (8.0 - 6.0 * down) * p;
    pen.rect(-10.0 * p, -h, 20.0 * p, h, hex(0xA81F2C));
    pen.rect(-9.0 * p, -h - 2.0 * p, 18.0 * p, 2.0 * p, RED);
    pen.rect(-10.0 * p, -h - p, 20.0 * p, 2.0 * p, RED);
    pen.rect(-7.0 * p, -h - 1.5 * p, 8.0 * p, p, hex(0xFFA59E));
}
/// A siren lamp hanging from (0, 0): which way it shines, and how bright its light is.
pub fn siren(pen: &mut Pen, a: f32, on: f32) {
    let (p, c) = (Q, cos(a));
    if on > 0.0 {
        pen.faint(on * 0.30, |pen| {
            let w = 60.0 * (1.0 - c.abs());
            for s in [1.0, -1.0] {
                let x = s * c * 260.0;
                pen.quad([(0.0, 5.0 * p), (x, 5.0 * p - w - 46.0), (x, 5.0 * p + w + 110.0), (0.0, 5.0 * p)], AMBER);
            }
        });
    }
    pen.rect(-7.0 * p, 0.0, 14.0 * p, 3.0 * p, hex(0x565A70));
    pen.rect(-6.0 * p, 3.0 * p, 12.0 * p, 7.0 * p, hex(0xD8791A));
    pen.rect(-5.0 * p, 10.0 * p, 10.0 * p, p, hex(0xD8791A));
    pen.rect(-5.0 * p, 3.0 * p, 10.0 * p, 7.0 * p, AMBER);
    pen.rect((c * 3.2 - 1.6) * p, 4.0 * p, 3.2 * p, 5.0 * p, hex(0xFFF3D0));
}
const HAT: &Art = &["....................ww..", "..................wwws..", "..........kkkk...wwsw...", "........kkrrrrkkwwsw....", ".k.....krrrrrrrrwsw...k.", "krk..kkrrrrrrrrrsrkk.krk", "krrkkrrrrrrrrrrrrrrrkrrk", "yrrrrrrrrrrrrrrrrrrrrrry", ".yyrrrrrrrrrrrrrrrrrryy.", "...yyyrrrrrrrrrrrryyy...", "......yyyyrrrryyyy......", "..........yyyy.........."];
const HAT_PAL: Pal = &[(b'k', hex(0x7A2233)), (b'r', hex(0xB8324A)), (b'y', GOLD), (b'w', SHELL), (b's', hex(0xC6CDE6))];
const BELL: &Art = &["....hh....", "....hh....", "....hh....", "...gggg...", "..glgggd..", "..glgggd..", "..glgggd..", ".gglggggd.", "gglggggggd", "dddddddddd", "....kk...."];
const BELL_PAL: Pal = &[(b'h', hex(0x8A5A2C)), (b'g', GOLD), (b'l', hex(0xFFE9A6)), (b'd', hex(0xB8860B)), (b'k', hex(0x5A4210))];
const HORN: &Art = &["...............pp", "............pppwp", ".........pppwwwwp", "......pppwwwwwwwp", "gggpppwwwwwwwwwwp", "gggpwwwwwwwwwwwwp", "gggpwwwwwwwwwwwwp", "gggpppwwwwwwwwwwp", "......pppwwwwwwwp", "....kk...pppwwwwp", "....kk......pppwp", "....kk.........pp"];
const HORN_PAL: Pal = &[(b'w', SHELL), (b'p', PURPLE), (b'g', hex(0x9999AD)), (b'k', hex(0x23252D))];
/// A megaphone about its handle, mouth to the right.
pub fn megaphone(pen: &mut Pen, p: f32) {
    pen.art(HORN, HORN_PAL, -8.0 * p, -6.0 * p, p);
}
const MIC: &Art = &["..gggg..", ".gwgwgg.", ".ggwgwg.", ".gwgwgg.", ".ggwgwg.", ".gggggg.", "k.gggg.k", "k......k", ".kkkkkk.", "...kk...", "...kk...", "...kk...", "...kk...", ".kkkkkk."];
const MIC_PAL: Pal = &[(b'g', hex(0x9999AD)), (b'w', hex(0xD9DBE8)), (b'k', hex(0x565A70))];

/// Rings of sound from (x, y), to one side, `tip` up or down from it.
#[allow(clippy::too_many_arguments)]
pub fn shout(pen: &mut Pen, x: f32, y: f32, t: f32, side: f32, tip: f32, n: i32, col: u16, far: f32) {
    for i in 0..n {
        let k = (t - i as f32 * 0.13) / 0.55;
        if k > 0.0 && k < 1.0 {
            pen.faint(1.0 - k * k, |pen| pen.arc(x, y, 14.0 + far * ease(k) * 0.9, 5.0, side, tip, col));
        }
    }
}
/// A burst of squares.
#[allow(clippy::too_many_arguments)]
pub fn puff(pen: &mut Pen, x: f32, y: f32, t: f32, cols: &[u16], n: u32, far: f32, d: f32) {
    let k = t / d;
    if k <= 0.0 || k >= 1.0 {
        return;
    }
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU + chance(i) * 0.5;
        let r = far * ease((k * 1.1).min(1.0)) * (0.6 + 0.4 * chance(i + 9));
        pen.faint(1.0 - k * k, |pen| pen.dot(x + cos(a) * r, y + sin(a) * r * 0.85, 1.4, cols[i as usize % cols.len()]));
    }
}
/// Bars of a voice, always moving.
const WAVE: [f32; 13] = [20.0, 34.0, 58.0, 82.0, 46.0, 28.0, 52.0, 74.0, 40.0, 22.0, 32.0, 56.0, 78.0];

/// The hat goes on, and off again.
fn hat(t: f32, on: f32, off: f32) -> f32 {
    keys(t, &[(on, -70.0), (on + 0.42, 0.0), (off, 0.0), (off + 0.45, -70.0)])
}
fn wear_hat(pen: &mut Pen, e: &Eyes, drift: (f32, f32), up: f32, size: f32) {
    pen.at(MID.0 + e.x + drift.0, MID.1 + e.y + drift.1 - 36.0 * e.size - 5.0 + up * 2.0, e.roll, size, |pen| {
        let p = Q * 1.35;
        pen.art(HAT, HAT_PAL, -12.0 * p, -10.5 * p, p);
    });
}
/// Where the pigeon is on its way over: down to the middle, and up again.
fn swoop(t: f32, a: f32) -> (f32, f32) {
    let u = (t - a) / 1.9;
    let s = sin(PI * clamp(u));
    (mix(-50.0, 310.0, u), 62.0 + 132.0 * s * root(s.max(0.0)))
}

// ------------------------------------------------------------------ the end that sends ---

/// `glad`: it smiles about it afterwards (there's nothing else to come here).
fn send(n: u8, t: f32, glad: bool, drift: (f32, f32), pen: &mut Pen, e: &mut Eyes) {
    match n {
        STAMP => {
            let y0 = keys(t, &[(0.25, 330.0), (0.85, 203.0)]);
            let go = keys(t, &[(1.8, 0.0), (2.35, 1.0)]);
            let wind = bump(t, 1.62, 2.1);
            e.y += keys(t, &[(0.85, 0.0), (1.12, -20.0), (1.33, 58.0), (1.42, 58.0), (1.8, 0.0)]);
            let sq = bump(t, 1.28, 1.6);
            (e.h, e.w) = (1.0 - 0.2 * sq, 1.0 + 0.12 * sq);
            e.look(125.0, 215.0, keys(t, &[(0.3, 0.0), (0.6, 1.0), (0.85, 1.0), (1.1, 0.0)]));
            e.look(250.0, 170.0, keys(t, &[(1.75, 0.0), (2.0, 1.0), (2.5, 1.0), (2.9, 0.0)]));
            if glad {
                e.joy(t, 2.75, 4.2, 8.0);
            }
            let seal = if t > 1.32 { clamp((t - 1.31) / 0.06) } else { 0.0 };
            pen.at(125.0 + 230.0 * go, y0 - 12.0 * go + 5.0 * sq, -0.05 * wind + 0.12 * go, 1.0, |pen| envelope(pen, 4.4, 0.0, seal));
        }
        PIGEON => {
            let ((px, py), got) = (swoop(t, 0.35), t > 1.3);
            let ey = keys(t, &[(0.1, 300.0), (0.6, 216.0)]);
            e.look(px, py, keys(t, &[(0.3, 0.0), (0.62, 1.0), (2.0, 1.0), (2.45, 0.0)]));
            let duck = hill(t, 0.85, 1.75);
            e.y -= 26.0 * duck;
            e.size = 1.0 - 0.14 * duck;
            if glad {
                e.joy(t, 2.4, 3.6, 8.0);
            }
            pen.over_eyes();
            if !got {
                pen.at(125.0, ey, 0.0, 1.0, |pen| envelope(pen, Q * 0.95, 0.0, 1.0));
            }
            if t > 0.3 && t < 2.35 {
                pen.at(px, py, -0.10 * cos(PI * clamp((t - 0.35) / 1.9)), 1.0, |pen| pigeon(pen, t, got));
            }
            feather(pen, t, 1.35, 150.0, 120.0);
        }
        BUBBLE => {
            let gather = keys(t, &[(0.75, 0.0), (1.25, 1.0)]);
            let r = keys(t, &[(0.85, 3.0), (1.65, 31.0)]);
            let u = ease((t - 1.75) / 1.35);
            let (x, y) = (mix(125.0, 330.0, u), mix(200.0, 150.0, u) + 7.0 * sin(t * 4.0) * u);
            let breath = keys(t, &[(0.6, 0.0), (0.85, 1.0), (1.0, 0.0)]);
            let blow = keys(t, &[(0.9, 0.0), (1.1, 1.0), (1.6, 1.0), (1.8, 0.0)]);
            e.size = 1.0 + 0.07 * breath - 0.05 * blow;
            e.h = 1.0 - 0.3 * blow;
            e.y += -8.0 * breath + 4.0 * blow;
            e.look(125.0, 230.0, keys(t, &[(0.75, 0.0), (1.0, 1.0), (1.7, 1.0), (1.9, 0.0)]));
            e.look(x, y, keys(t, &[(1.7, 0.0), (1.95, 1.0), (2.7, 1.0), (3.1, 0.0)]));
            if glad {
                e.joy(t, 3.1, 4.2, 6.0);
            }
            pen.over_eyes();
            if t < 1.3 {
                let live = keys(t, &[(0.0, 0.0), (0.2, 1.0), (0.75, 1.0), (1.2, 0.0)]);
                for (i, b) in WAVE.iter().enumerate() {
                    let i = i as f32;
                    let h = (4.0 + b * 0.32 * (0.55 + 0.45 * sin(t * 13.0 + i * 1.7))) * live;
                    if h > 1.0 {
                        pen.round(mix(125.0 + (i - 6.0) * 9.4, 125.0, gather) - 2.4, mix(202.0, 200.0, gather) - h / 2.0, 4.8, h, 2.4, 0.0, VIOLET);
                    }
                }
                if t > 0.1 && t < 0.8 {
                    pen.faint(live, |pen| pen.oval(125.0, 232.0, 4.0, 4.0, 0.0, RED));
                }
            }
            if t > 0.85 && u < 1.0 {
                pen.at(x, y, 0.0, 1.0, |pen| bubble(pen, r, clamp((r - 8.0) / 20.0), t));
            }
        }
        BOTTLE => {
            let h = keys(t, &[(0.55, -20.0), (1.3, 46.0), (2.9, 46.0), (3.6, -20.0)]);
            let down = keys(t, &[(1.45, 0.0), (1.8, 1.0)]);
            let u = ease((t - 1.7) / 1.35);
            let x = mix(125.0, 325.0, u);
            let y = mix(190.0, sea_y(t, x, h) - 4.0, down);
            let cork = 1.0 - clamp((t - 1.12) / 0.3);
            e.look(x, y, keys(t, &[(0.5, 0.0), (0.8, 1.0), (2.6, 1.0), (3.0, 0.0)]));
            let k = keys(t, &[(0.1, 0.0), (0.7, 1.0), (2.9, 1.0), (3.5, 0.0)]);
            e.y += -16.0 * k + keys(t, &[(1.15, 0.0), (1.28, -6.0), (1.4, 13.0), (1.7, 0.0)]);
            e.size = 1.0 - 0.12 * k;
            if glad {
                e.joy(t, 3.1, 4.3, 6.0);
            }
            pen.over_eyes();
            sea(pen, t, h, false);
            if u < 1.0 {
                pen.faint(keys(t, &[(0.4, 0.0), (0.75, 1.0)]), |pen| {
                    pen.at(x, y, -0.06 + down * 0.10 * sin(t * 2.4 + 1.0) + 0.02, 1.1, |pen| bottle(pen, cork, t > 0.95));
                });
                if t < 1.02 {
                    let live = keys(t, &[(0.0, 0.0), (0.25, 1.0)]);
                    for (i, b) in [4.0, 7.0, 10.0, 13.0, 10.0, 7.0, 4.0].iter().enumerate() {
                        let i = i as f32;
                        let s = ease((t - 0.45 - i * 0.03) / 0.4);
                        let (bx, by) = (mix(125.0 + (i - 3.0) * 13.0, x - 10.0 + (i - 3.0) * 5.0, s), mix(200.0, y, s));
                        let q = b * mix(1.3 * (0.6 + 0.4 * sin(t * 13.0 + i * 1.7)), 0.5, s);
                        pen.faint(live, |pen| pen.round(bx - 2.2, by - q, 4.4, 2.0 * q, 2.2, 0.0, VIOLET));
                    }
                }
            }
            sea(pen, t, h, true);
            puff(pen, 125.0, 205.0, t - 1.68, &[FOAM, WHITE], 7, 30.0, 0.5);
        }
        BUTTON => {
            let py = keys(t, &[(0.1, 300.0), (0.6, 196.0), (2.0, 196.0), (2.6, 300.0)]);
            let down = if t < 1.05 { 0.0 } else { keys(t, &[(1.08, 0.0), (1.17, 1.0), (1.4, 1.0), (1.75, 0.0)]) };
            e.look(125.0, 230.0, keys(t, &[(0.2, 0.0), (0.5, 1.0), (0.7, 1.0), (0.9, 0.0)]));
            e.y += keys(t, &[(0.62, 0.0), (0.95, -24.0), (1.17, 37.0), (1.35, 37.0), (1.8, 0.0)]);
            let sq = bump(t, 1.12, 1.5);
            (e.w, e.h) = (1.0 + 0.14 * sq, 1.0 - 0.22 * sq);
            pen.at(125.0, py + 4.0 * sq, 0.0, 1.0, |pen| button(pen, down));
            pen.over_eyes();
            let k = (t - 1.17) / 0.6;
            if k > 0.0 && k < 1.0 {
                pen.faint(1.0 - k, |pen| pen.oval(125.0, py - 14.0, 62.0 + 130.0 * ease(k), 30.0 + 80.0 * ease(k), 6.0 * (1.0 - k) + 1.0, RED));
            }
        }
        CRIER => {
            let by = keys(t, &[(0.45, 310.0), (0.95, 176.0), (2.0, 176.0), (2.5, 310.0)]);
            let ring = keys(t, &[(0.95, 0.0), (1.05, 1.0), (1.75, 1.0), (1.95, 0.0)]);
            let swing = sin((t - 0.95) * TAU / 0.44) * ring;
            let k = keys(t, &[(0.2, 0.0), (0.6, 1.0), (3.2, 1.0), (3.7, 0.0)]);
            e.y += 9.0 * k;
            e.size = 1.0 - 0.1 * k;
            e.roll = 0.05 * swing;
            e.look(125.0, 215.0, keys(t, &[(0.4, 0.0), (0.65, 1.0), (0.8, 1.0), (1.0, 0.0)]));
            if glad {
                e.joy(t, 1.95, 3.0, 6.0);
            }
            pen.over_eyes();
            wear_hat(pen, e, drift, hat(t, 0.2, if glad { 3.2 } else { 2.8 }), 0.95);
            if by < 300.0 {
                pen.at(125.0, by - 12.0, 0.42 * swing, 1.25, |pen| pen.art(BELL, BELL_PAL, -5.0 * Q * 0.85, 0.0, Q * 0.85));
            }
            shout(pen, 150.0, 195.0, t - 1.0, 1.0, 0.0, 4, GOLD, 75.0);
            shout(pen, 100.0, 195.0, t - 1.0, -1.0, 0.0, 4, GOLD, 75.0);
        }
        MEGAPHONE => {
            let mx = keys(t, &[(0.15, -90.0), (0.65, 78.0), (2.35, 78.0), (2.8, -90.0)]);
            let breath = keys(t, &[(0.65, 0.0), (1.1, 1.0), (1.2, 0.0)]);
            let sh = keys(t, &[(1.12, 0.0), (1.25, 1.0), (2.0, 1.0), (2.25, 0.0)]);
            let shake = 1.6 * sin(t * 46.0) * sh;
            e.size = 1.0 + 0.1 * breath - 0.03 * sh;
            e.y += -14.0 * breath - 17.0 * keys(t, &[(0.2, 0.0), (0.65, 1.0), (2.35, 1.0), (2.8, 0.0)]);
            e.h = 1.0 - 0.42 * sh;
            e.x += -9.0 * breath + 6.0 * sh;
            e.roll = 0.04 * breath;
            e.look(60.0, 215.0, keys(t, &[(0.15, 0.0), (0.4, 1.0), (0.55, 1.0), (0.75, 0.0)]));
            if glad {
                e.joy(t, 2.4, 3.6, 7.0);
            }
            pen.over_eyes();
            if mx > -85.0 {
                pen.at(mx + shake, 194.0, -0.10 * sh - 0.06 * breath, 1.15 + 0.07 * sh, |pen| megaphone(pen, Q * 1.05));
            }
            shout(pen, 118.0, 186.0, t - 1.18, 1.0, -0.12, 5, VIOLET, 150.0);
        }
        _ => {
            let sign = keys(t, &[(0.1, -40.0), (0.55, 22.0), (2.9, 22.0), (3.4, -40.0)]);
            let my = keys(t, &[(0.2, 300.0), (0.75, 186.0), (2.9, 186.0), (3.45, 300.0)]);
            let on = t > 0.62 && t < 2.75;
            let talk = keys(t, &[(0.95, 0.0), (1.1, 1.0), (2.3, 1.0), (2.5, 0.0)]);
            let m = keys(t, &[(0.1, 0.0), (0.6, 1.0), (2.9, 1.0), (3.45, 0.0)]);
            e.y += 5.0 * m;
            e.size = 1.0 - 0.14 * m;
            e.h *= 1.0 - 0.10 * talk * (0.5 + 0.5 * sin(t * 15.0));
            e.look(125.0, 205.0, 0.6 * talk);
            e.blink(t, 0.8);
            if glad {
                e.joy(t, 2.6, 3.7, 6.0);
            }
            pen.over_eyes();
            pen.at(125.0, sign, 0.0, 1.0, |pen| {
                let (face, edge, words) = if on { (hex(0xD81F35), hex(0xFF8A8A), WHITE) } else { (hex(0x2A1218), hex(0x5A2A32), hex(0x7A4048)) };
                pen.round(-45.25, -15.25, 90.5, 30.5, 7.2, 0.0, edge);
                pen.round(-42.75, -12.75, 85.5, 25.5, 4.8, 0.0, face);
                pen.word_mid("ON AIR", 0.0, -6.5, 2.6, words);
            });
            pen.art(MIC, MIC_PAL, 125.0 - 5.0 * Q, my, Q * 1.25);
        }
    }
}

// ------------------------------------------------------------------ the end it comes in at ---

/// Says how far up the card is. `hold`: it's waiting for its words to be read; `going`: seconds since it began.
fn arrive(n: u8, t: f32, (hold, going): (bool, f32), drift: (f32, f32), (text, who): (&str, &str), pen: &mut Pen, e: &mut Eyes) -> f32 {
    let rise = |a: f32, d: f32| ease((t - a) / d);
    match n {
        STAMP => {
            let k = rise(3.12, 0.5);
            let bx = keys(t, &[(2.45, -60.0), (3.02, 125.0)]);
            let open = keys(t, &[(2.95, 0.0), (3.2, 1.0)]);
            e.look(10.0, 190.0, keys(t, &[(2.3, 0.0), (2.55, 1.0), (2.62, 1.0), (2.95, 0.0)]));
            e.look(125.0, 235.0, keys(t, &[(2.62, 0.0), (2.95, 1.0), (3.1, 1.0), (3.45, 0.0)]));
            pen.over_eyes();
            if t < 4.0 {
                pen.at(bx, 203.0 + 110.0 * k, 0.1 * (1.0 - clamp((t - 2.45) / 0.5)), 1.0, |pen| envelope(pen, 4.4, open, 1.0));
            }
            k
        }
        PIGEON => {
            let u = (t - 2.25) / 1.7;
            let (qx, qy) = (mix(-50.0, 300.0, u), 50.0 + 16.0 * sin(u * 3.0));
            let (dropped, k) = (t > 2.98, rise(3.62, 0.5));
            let fall = if dropped { ((t - 2.98) / 0.42).min(1.0) } else { 0.0 };
            let fall = fall * fall;
            let hop = if t > 3.4 && t < 3.62 { 9.0 * sin(PI * clamp((t - 3.4) / 0.22)).abs() } else { 0.0 };
            e.look(qx, qy, keys(t, &[(2.2, 0.0), (2.5, 1.0), (2.95, 1.0), (3.2, 0.0)]));
            e.look(125.0, 240.0, keys(t, &[(2.98, 0.0), (3.28, 1.0), (3.55, 1.0), (3.9, 0.0)]));
            let low = keys(t, &[(2.3, 0.0), (2.65, 1.0), (3.35, 1.0), (3.65, 0.0)]);
            e.y += 20.0 * low;
            e.size = 1.0 - 0.12 * low;
            pen.over_eyes();
            if dropped && t < 4.4 {
                pen.at(mix(103.0, 125.0, fall), mix(qy + 28.0, 212.0, fall) - hop + 100.0 * k, 0.25 * sin(PI * fall), 1.0, |pen| envelope(pen, Q * mix(0.62, 1.05, fall), keys(t, &[(3.5, 0.0), (3.7, 1.0)]), 1.0));
            }
            if t > 2.2 && t < 4.0 {
                pen.at(qx, qy, 0.0, 1.0, |pen| pigeon(pen, t, !dropped));
            }
            feather(pen, t, 3.0, 120.0, 60.0);
            k
        }
        BUBBLE => {
            const POP: f32 = 3.62;
            let v = ease((t - 2.35) / 1.2);
            let (bx, by) = (mix(-45.0, 125.0, v), 205.0 - 26.0 * sin(PI * v) + 4.0 * sin(t * 4.0) * (1.0 - v));
            let k = rise(3.78, 0.5);
            e.look(bx, by, keys(t, &[(2.4, 0.0), (2.75, 1.0), (3.3, 1.0), (3.7, 0.0)]));
            e.y += keys(t, &[(3.3, 0.0), (3.47, -13.0), (3.62, 30.0), (3.85, 0.0)]);
            e.blink(t, 2.95);
            pen.over_eyes();
            if t < POP {
                pen.at(bx, by, 0.0, 1.0, |pen| bubble(pen, 31.0, 1.0, t));
            } else if k < 0.75 {
                pen.faint(1.0 - k * 4.0 / 3.0, |pen| {
                    puff(pen, 125.0, 205.0, t - POP, &[SKY, WHITE, VIOLET], 14, 64.0, 0.6);
                    let s = ease((t - POP) / 0.3);
                    for (i, h) in NOTE.iter().enumerate() {
                        let (w, h) = (mix(3.4, 4.8, s), mix(h * 3.9, h * 4.4, s));
                        pen.round(125.0 + (i as f32 - 3.0) * mix(6.2, 11.0, s) - w / 2.0, 205.0 - h / 2.0, w, h, w / 2.0, 0.0, VIOLET);
                    }
                });
            }
            k
        }
        BOTTLE => {
            let h = keys(t, &[(2.2, -20.0), (2.9, 44.0), (4.35, 44.0), (4.95, -20.0)]);
            let bx = mix(-50.0, 125.0, ease((t - 2.55) / 1.35));
            let by = sea_y(t, bx, h) - 5.0;
            let k = rise(4.3, 0.5);
            let low = keys(t, &[(2.3, 0.0), (2.9, 1.0), (4.0, 1.0), (4.3, 0.0)]);
            e.y -= 14.0 * low;
            e.size = 1.0 - 0.12 * low;
            e.look(bx, by + 20.0, keys(t, &[(2.5, 0.0), (2.9, 1.0), (3.9, 1.0), (4.25, 0.0)]));
            e.blink(t, 3.45);
            // (the card comes up in front of the sea)
            sea(pen, t, h, false);
            if t > 2.4 && k < 0.9 {
                pen.at(bx, by, 0.10 * sin(t * 2.4 + 1.0), 1.1, |pen| bottle(pen, if t < 4.12 { 0.0 } else { clamp((t - 4.12) / 0.5) }, t < 4.3));
            }
            sea(pen, t, h, true);
            pen.over_eyes();
            k
        }
        BUTTON => {
            let s = keys(t, &[(1.36, -62.0), (1.8, 0.0), (3.6, 0.0), (4.1, -62.0)]);
            e.size = 1.0 + 0.08 * bump(t, 1.3, 1.7);
            pen.over_eyes();
            if s > -60.0 {
                pen.at(125.0, s, 0.0, 1.05, |pen| siren(pen, t * 6.6, keys(t, &[(1.6, 0.0), (1.8, 1.0), (3.5, 1.0), (3.7, 0.0)])));
            }
            rise(1.36, 0.27)
        }
        MEGAPHONE => {
            let im = keys(t, &[(1.5, 0.0), (1.72, 1.0), (2.15, 1.0), (2.6, 0.0)]);
            e.x += 22.0 * im + 1.4 * sin(t * 40.0) * im;
            e.roll = 0.13 * im;
            (e.h, e.w) = (1.0 - 0.3 * im, 1.0 - 0.05 * im);
            e.size = 1.0 + 0.05 * bump(t, 1.4, 1.8);
            let k = rise(2.45, 0.5);
            // (the rings go behind the card)
            shout(pen, -20.0, 150.0, t - 1.45, 1.0, -0.1, 5, VIOLET, 250.0);
            pen.over_eyes();
            k
        }
        CRIER => {
            let off = keys(t, &[(6.1, 1.0), (6.55, 0.0)]);
            let m = keys(t, &[(2.35, 0.0), (2.95, 1.0), (6.45, 1.0), (7.05, 0.0)]);
            // the scroll: as long as its words need
            let tall = 40.0 + pen.words.h as f32 / pen.words.scale.max(1) as f32 / super::postpen::U;
            let h = keys(t, &[(2.8, 0.0), (3.35, tall)]) * off;
            e.y -= 20.0 * m;
            e.size = 1.0 - 0.34 * m;
            e.look(125.0, 235.0, keys(t, &[(2.85, 0.0), (3.2, 1.0), (3.9, 1.0), (4.2, 0.0)]));
            e.blink(t, 4.6);
            if !hold {
                e.joy(t, 5.2, 6.0, 3.0);
            }
            pen.over_eyes();
            wear_hat(pen, e, drift, hat(t, 2.35, 6.5), 0.72);
            if h > 2.0 {
                const Y: f32 = 142.0;
                const LEFT: f32 = 18.0;
                const WIDE: f32 = 214.0;
                pen.faint(h / 6.0, |pen| {
                    pen.rect(LEFT + 6.0, Y, WIDE - 12.0, h, CREAM);
                    pen.rect(LEFT + 6.0, Y, WIDE - 12.0, 5.0, hex(0xE2D8B4));
                    pen.inside(LEFT + 6.0, Y + 4.0, WIDE - 12.0, (h - 7.0).max(0.0), |pen| {
                        pen.word_mid(who, 125.0, Y + 15.0, 1.6, hex(0x7A2233));
                        pen.given(125.0, Y + 30.0, INK);
                    });
                    for y in [Y - 6.0, Y + h - 3.0] {
                        pen.round(LEFT - 0.75, y - 0.75, WIDE + 1.5, 11.5, 2.6, 0.0, hex(0x8A6A35));
                        pen.round(LEFT + 0.75, y + 0.75, WIDE - 1.5, 8.5, 1.4, 0.0, hex(0xC9A86A));
                        pen.rect(LEFT - 5.0, y + 1.0, 6.0, 8.0, hex(0x8A5A2C));
                        pen.rect(LEFT + WIDE - 1.0, y + 1.0, 6.0, 8.0, hex(0x8A5A2C));
                    }
                });
            }
            0.0
        }
        _ => {
            let d = keys(t, &[(2.2, 0.0), (2.8, 1.0), (6.7, 1.0), (7.3, 0.0)]);
            e.y -= 11.0 * d;
            e.size = 1.0 - 0.2 * d;
            e.h *= 1.0 - 0.07 * keys(t, &[(3.0, 0.0), (3.1, 1.0), (5.4, 1.0), (5.6, 0.0)]) * (0.5 + 0.5 * sin(t * 14.0));
            e.blink(t, 5.7);
            e.y += keys(t, &[(2.95, 0.0), (3.1, 4.0), (3.3, 0.0)]);
            if !hold {
                e.joy(t, 6.0, 6.7, 3.0);
            }
            pen.over_eyes();
            if d > 0.0 {
                news(pen, t, d, going, text, who);
            }
            0.0
        }
    }
}
/// The news: a banner with the words going by, LIVE in the corner, and a suit and tie.
fn news(pen: &mut Pen, t: f32, d: f32, going: f32, text: &str, who: &str) {
    let o = (1.0 - d) * 110.0;
    let red = hex(0xD81F35);
    pen.rect(0.0, 176.0 + o, 250.0, 80.0, hex(0x1A2A66));
    pen.rect(0.0, 176.0 + o, 250.0, 4.0, hex(0x5B93F0));
    pen.rect(0.0, 186.0 + o, 250.0, 34.0, SHELL);
    pen.rect(0.0, 220.0 + o, 250.0, 40.0, hex(0x101A44));
    const P: f32 = 2.95;
    pen.inside(66.0, 180.0 + o, 184.0, 45.0, |pen| {
        let wide = Pen::wide(text, P);
        let x = if wide <= 170.0 {
            keys(t, &[(2.9, 250.0), (3.7, 75.0)])
        } else {
            // it goes by again and again
            let far = (going - 0.7).max(0.0) * 62.0;
            let round = wide + 210.0;
            250.0 - (far - (far / round) as i32 as f32 * round)
        };
        pen.word(text, x, 195.5 + o, P, INK);
    });
    pen.rect(0.0, 186.0 + o, 66.0, 34.0, red);
    pen.word_mid("NEWS", 35.0, 196.5 + o, 3.0, WHITE);
    if !who.is_empty() {
        pen.word_mid(who, 125.0, 228.0 + o, 2.4, FOAM);
    }
    pen.faint(d, |pen| {
        pen.round(30.0, 22.0, 44.0, 17.0, 3.0, 0.0, red);
        pen.word_mid("LIVE", 52.0, 25.5, 2.0, WHITE);
        if going - (going as i32) as f32 <= 0.5 {
            pen.rect(80.0, 27.0, 6.0, 6.0, red);
        }
    });
    pen.at(125.0, 176.0 + o, 0.0, 1.0, |pen| {
        let q = Q;
        for r in 0..9 {
            let f = r as f32;
            let w = 7.0 + f * 1.55 + if r > 2 { 3.0 } else { 0.0 };
            pen.rect(-w * q, (f - 9.0) * q, 2.0 * w * q, q, hex(0x27357F));
            let w = 4.6 - f * 0.5;
            pen.rect(-w * q, (f - 9.0) * q, 2.0 * w * q, q, SHELL);
        }
        pen.rect(-1.5 * q, -9.0 * q, 3.0 * q, 2.0 * q, hex(0x9C1626));
        pen.rect(-q, -7.0 * q, 2.0 * q, 2.0 * q, hex(0xE2483D));
        pen.rect(-1.5 * q, -5.0 * q, 3.0 * q, 5.0 * q, hex(0xE2483D));
    });
}

/// (for the tests: every moment of one, at either end)
#[allow(dead_code)]
pub fn lengths(n: u8) -> (f32, f32) {
    let t = &TIMES[(n - 1) as usize];
    (t.sent, t.over - t.from)
}
/// All of these words are in the letters the news is in.
#[allow(dead_code)]
pub fn on_the_ticker(s: &str) -> bool {
    s.chars().all(|c| c == ' ' || c.is_ascii() && super::letter(c.to_ascii_uppercase() as u8) != [0; 5])
}
/// How long (ms) after it comes in the words are up, as filmed.
#[allow(dead_code)]
pub fn words_after(n: u8) -> u32 {
    TIMES.get(n.wrapping_sub(1) as usize).map_or(0, |t| ((t.up - t.from) * 1000.0) as u32)
}
/// How long (ms) sending it takes, before the card can come up.
#[allow(dead_code)]
pub fn sending_for(n: u8) -> u32 {
    TIMES.get(n.wrapping_sub(1) as usize).map_or(0, |t| (t.gone * 1000.0) as u32)
}
