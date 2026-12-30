//! Starting up and shutting down: what the eyes do as the bot comes on and before it goes off, and as the Windows
//! Companion pours out of the tray and back. Four of them, black and white; the eyes are the face's own, in whatever
//! style is chosen, moved, squashed and turned. face.rs plays them (`Face::enter`), this works out where everything is.
//!
//! Times are in seconds at the usual speed. Places are parts of the screen's side, from where the eyes usually are.
//! The Companion's window has moves of its own (`Show::window`); the bot has no tray, so there the eyes make them.

use super::motion::{N, sqrt, wave};
use super::upgrade::dying;
use super::{H, Row, dream, zed};

pub const KINDS: u8 = 4;
const SLEEPY: u8 = 0;
const RUSH: u8 = 1;
const CHEEKY: u8 = 2;
const SLOT: u8 = 3;

// ------------------------------------------------------------------------------- the settings ---

/// What the app's "Start-Up And Shutdown Animations" panel chooses. The Companion keeps them, and so does the bot.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub on: bool,
    pub start: bool,
    pub stop: bool,
    /// on the bot as well
    pub bot: bool,
    /// the chance, in %, that one plays
    pub chance: u8,
    /// how fast, percent
    pub speed: u8,
    /// 0 surprise me, 1 take turns, 2 favourites more often
    pub pick: u8,
    pub no_repeat: bool,
    pub skip: bool,
    pub still_full_screen: bool,
    pub follow_windows: bool,
    /// a bit for each of the four
    pub like: u8,
    pub dislike: u8,
    /// the one that played last (KINDS: none yet)
    pub last: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self { on: true, start: true, stop: true, bot: true, chance: 100, speed: 100, pick: 0, no_repeat: true, skip: true, still_full_screen: true, follow_windows: true, like: 15, dislike: 0, last: KINDS }
    }
}
/// The names they go by, in messages (with "show_" in front) and in the saved file. `last` isn't a setting to change.
pub const KEYS: [&str; 13] = ["on", "start", "stop", "bot", "chance", "speed", "pick", "repeat", "skip", "full", "windows", "like", "dislike"];
impl Settings {
    pub fn set(&mut self, key: &str, v: i64) {
        let yes = v != 0;
        match key {
            "on" => self.on = yes,
            "start" => self.start = yes,
            "stop" => self.stop = yes,
            "bot" => self.bot = yes,
            "chance" => self.chance = v.clamp(0, 100) as u8,
            "speed" => self.speed = v.clamp(50, 200) as u8,
            "pick" => self.pick = v.clamp(0, 2) as u8,
            "repeat" => self.no_repeat = yes,
            "skip" => self.skip = yes,
            "full" => self.still_full_screen = yes,
            "windows" => self.follow_windows = yes,
            "like" => self.like = v.clamp(0, 15) as u8,
            "dislike" => self.dislike = v.clamp(0, 15) as u8,
            _ => {}
        }
    }
    pub fn get(&self, key: &str) -> i64 {
        match key {
            "on" => self.on as i64,
            "start" => self.start as i64,
            "stop" => self.stop as i64,
            "bot" => self.bot as i64,
            "chance" => self.chance as i64,
            "speed" => self.speed as i64,
            "pick" => self.pick as i64,
            "repeat" => self.no_repeat as i64,
            "skip" => self.skip as i64,
            "full" => self.still_full_screen as i64,
            "windows" => self.follow_windows as i64,
            "like" => self.like as i64,
            "dislike" => self.dislike as i64,
            _ => 0,
        }
    }
    /// Which one plays now, if any: `roll` is any number, a new one each time. It's remembered in `last`.
    pub fn choose(&mut self, opening: bool, roll: u32) -> Option<u8> {
        if !self.on || !(if opening { self.start } else { self.stop }) || roll % 100 >= self.chance as u32 {
            return None;
        }
        let roll = roll / 100;
        let free = |k: u8| self.dislike & 1 << k == 0;
        let many = (0..KINDS).filter(|k| free(*k)).count();
        let ok = |k: u8| free(k) && !(self.no_repeat && many > 1 && k == self.last);
        let got = if self.pick == 1 {
            let from = if self.last < KINDS { self.last + 1 } else { 0 };
            (0..KINDS).map(|i| (from + i) % KINDS).find(|k| ok(*k))?
        } else {
            let weight = |k: u8| if !ok(k) { 0 } else if self.pick == 2 && self.like & 1 << k != 0 { 3 } else { 1 };
            let all: u32 = (0..KINDS).map(weight).sum();
            if all == 0 {
                return None;
            }
            let mut n = roll % all;
            (0..KINDS).find(|k| {
                let w = weight(*k);
                let here = n < w;
                n = n.wrapping_sub(w);
                here
            })?
        };
        self.last = got;
        Some(got)
    }
}

// ---------------------------------------------------------------------------------- how it moves ---

/// Where the eyes are and what shape: for each picture, and for the ends of each move.
#[derive(Clone, Copy)]
struct Look {
    x: f32,
    y: f32,
    /// how tall each eye is, and how wide both are, and how big altogether
    h: [f32; 2],
    w: f32,
    k: f32,
    /// 0 to 1: the lids come down to a line, and the line bends up
    smile: f32,
    /// pleading
    tilt: f32,
    /// degrees, clockwise
    turn: f32,
    /// 0 where the face's eyes usually are, 1 the middle of the screen (for looking in from its edges)
    mid: f32,
}
const O: Look = Look { x: 0.0, y: 0.0, h: [1.0; 2], w: 1.0, k: 1.0, smile: 0.0, tilt: 0.0, turn: 0.0, mid: 0.0 };
const fn at(x: f32, y: f32) -> Look {
    Look { x, y, ..O }
}
const fn tall(y: f32, h: f32, w: f32) -> Look {
    Look { y, h: [h; 2], w, ..O }
}
const SHUT: Look = tall(0.0, 0.06, 1.0);

impl Look {
    fn to(&self, b: &Look, k: f32) -> Look {
        let m = |a: f32, b: f32| a + (b - a) * k;
        Look {
            x: m(self.x, b.x),
            y: m(self.y, b.y),
            h: [m(self.h[0], b.h[0]).max(0.0), m(self.h[1], b.h[1]).max(0.0)],
            w: m(self.w, b.w),
            k: m(self.k, b.k),
            smile: m(self.smile, b.smile),
            tilt: m(self.tilt, b.tilt),
            turn: m(self.turn, b.turn),
            mid: m(self.mid, b.mid),
        }
    }
}

/// How long it takes, where it gets to, and whether it goes a little too far and comes back.
type Step = (f32, Look, bool);
const fn go(t: f32, to: Look) -> Step {
    (t, to, false)
}
const fn dash(t: f32, to: Look) -> Step {
    (t, to, true)
}

/// Asleep, a lid lifts and drops, then it's awake: a small stretch, a look each way, and a slow smile.
const WAKING: [Step; 17] = {
    let up = tall(-0.025, 1.1, 0.96);
    let (l, r) = (Look { k: 0.97, ..at(-0.12, 0.0) }, Look { k: 0.97, ..at(0.12, 0.0) });
    let happy = Look { smile: 1.0, ..O };
    [
        go(0.0, SHUT), go(0.3, tall(0.0, 0.4, 1.0)), go(0.2, tall(0.0, 0.12, 1.0)), go(0.4, O), go(0.2, O), go(0.6, up), go(0.25, up), go(0.4, O),
        go(0.3, l), go(0.45, l), go(0.45, r), go(0.45, r), go(0.3, O), go(0.25, O), go(0.55, happy), go(0.6, happy), go(0.6, O),
    ]
};
/// Flattened, up it springs, darts about, bounces too hard, and stops.
const RUSHING: [Step; 21] = {
    let flat = tall(0.0, 0.3, 1.45);
    let (l, r) = (Look { k: 0.93, w: 1.15, ..at(-0.22, 0.0) }, Look { k: 0.93, w: 1.15, ..at(0.22, 0.0) });
    let (l2, r2) = (Look { k: 0.93, ..at(-0.22, 0.0) }, Look { k: 0.93, ..at(0.22, 0.0) });
    let (ul, dr) = (Look { k: 0.9, ..at(-0.18, -0.16) }, Look { k: 0.95, ..at(0.17, 0.13) });
    [
        go(0.0, flat), go(0.12, flat), dash(0.14, tall(-0.17, 1.3, 0.85)), go(0.1, tall(0.08, 0.65, 1.25)), go(0.1, tall(-0.05, 1.1, 1.0)),
        dash(0.08, l), go(0.13, l2), dash(0.09, r), go(0.13, r2), dash(0.09, ul), go(0.1, ul), dash(0.09, dr), go(0.1, dr),
        go(0.07, at(-0.1, 0.0)), go(0.07, at(0.1, 0.0)), go(0.07, at(-0.06, 0.0)), go(0.1, tall(0.08, 0.6, 1.3)),
        dash(0.14, Look { k: 1.18, ..tall(-0.14, 1.25, 0.9) }), go(0.1, tall(0.05, 0.75, 1.18)), dash(0.16, O), go(0.35, O),
    ]
};
/// "Already?" A double take, both ways for something to do, pleading, and it dives.
const LEAVING: [Step; 14] = {
    let big = Look { k: 1.25, ..tall(-0.05, 1.15, 1.0) };
    let (l, r) = (Look { k: 0.95, ..at(-0.22, 0.0) }, Look { k: 0.95, ..at(0.22, 0.0) });
    let please = Look { k: 1.2, tilt: 0.85, ..O };
    [
        go(0.0, O), go(0.3, O), dash(0.09, big), go(0.3, big), dash(0.09, l), go(0.14, l), dash(0.1, r), go(0.14, r),
        dash(0.08, at(-0.14, -0.1)), dash(0.08, at(0.14, -0.1)), dash(0.1, please), go(0.28, please),
        dash(0.16, tall(-0.2, 1.3, 0.85)), go(0.12, tall(0.2, 0.5, 1.4)),
    ]
};
/// Everything in Can't Wait takes this much longer than it was first drawn, and Cheeky's looks this much less.
const RUSH_BY: f32 = 1.3;
const PEEK_BY: f32 = 0.78;

/// The edges it looks in from: out of sight, looking in, and which way up its eyes are there.
const EDGES: [((f32, f32), (f32, f32), f32); 4] =
    [((-0.85, 0.0), (-0.37, 0.0), 90.0), ((0.85, 0.0), (0.37, 0.0), -90.0), ((0.0, -0.75), (0.0, -0.42), 180.0), ((0.0, 0.75), (0.0, 0.42), 0.0)];
const PEEKS: usize = 3;
const PER_PEEK: usize = 9;

/// Move `i` of looking in from three edges, and then coming to the middle.
fn peek(edges: [u8; PEEKS], i: usize) -> Option<Step> {
    if i == PEEKS * PER_PEEK {
        return Some(dash(0.3, O));
    }
    if i > PEEKS * PER_PEEK {
        return (i == PEEKS * PER_PEEK + 1).then_some(go(0.45, O));
    }
    let (n, i) = (i / PER_PEEK, i % PER_PEEK);
    let (out, inn, turn) = EDGES[edges[n] as usize & 3];
    let there = |x: f32, y: f32| Look { turn, mid: 1.0, ..at(x, y) };
    // which way it glances while it's there
    let (ax, ay) = if out.0 != 0.0 { (0.0, 0.1) } else { (0.1, 0.0) };
    let (hid, mid) = (there(out.0, out.1), there(inn.0, inn.1));
    let (one, two) = (there(inn.0 - ax, inn.1 - ay), there(inn.0 + ax, inn.1 + ay));
    Some(match i {
        0 => go(if n == 0 { 0.0 } else { 0.001 }, hid),
        1 => go(if n == 0 { 0.3 } else { 0.15 }, hid),
        2 => dash(0.35, mid),
        3 => go(0.2, one),
        4 => go(0.25, one),
        5 => go(0.25, two),
        6 => go(0.25, two),
        7 => go(0.18, mid),
        _ => go(0.18, hid),
    })
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}
fn back(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.8 * k * k * k + 1.8 * k * k
}
fn ramp(t: f32, from: f32, takes: f32) -> f32 {
    ((t - from) / takes).clamp(0.0, 1.0)
}

/// Where a list of moves has got to after `t`, and how long the whole list is.
fn walk(t: f32, step: impl Fn(usize) -> Option<Step>) -> (Look, f32) {
    let mut was = O;
    let (mut end, mut got) = (0.0, None);
    let mut i = 0;
    while let Some((takes, to, over)) = step(i) {
        if got.is_none() && t < end + takes {
            let k = (t - end) / takes;
            got = Some(was.to(&to, if over { back(k) } else { smooth(k) }));
        }
        end += takes;
        was = to;
        i += 1;
    }
    (got.unwrap_or(was), end)
}

// Counting sheep, quicker than when it dozes off: the bubble comes, three sheep, it goes, and the eyes are shut.
const SHEEP_IN: f32 = 0.9;
const SHEEP: f32 = 1.15;
const SHEEP_OUT: f32 = 0.55;
const SHEEP_GONE: f32 = SHEEP_IN + 3.0 * SHEEP + SHEEP_OUT;
/// It's on its way into the tray as they shut.
const SLEEPY_OFF: f32 = SHEEP_GONE - SHEEP_OUT + 0.1;
/// Asleep after it has landed, before it wakes.
const ASLEEP: f32 = 1.1;
// the stamp: a glance down, a hop, and a fall
const GLANCE: f32 = 0.8;
const HOP: f32 = 0.26;
const FALL: f32 = 0.22;
const STAMP: f32 = GLANCE + HOP + FALL;
// the reels: turns a second, how long they take to get going, and how far one turn is
const UP_RATE: f32 = 2.5;
const UP_RAMP: f32 = 0.4;
const DOWN_RATE: f32 = 2.6;
const DOWN_RAMP: f32 = 0.3;
const TURN: f32 = 0.78;
const LATE: f32 = 0.16;
const HIT: f32 = 3.0 / DOWN_RATE + DOWN_RAMP / 2.0;
/// How long the tray takes: out, and in.
pub const OUT: f32 = 0.85;
pub const IN: f32 = 0.8;
/// How long it wobbles once it's out.
pub const WOBBLE: f32 = 0.55;

/// A reel going up: it gets going, turns steadily, and clunks: a little past, back, still.
fn reel_up(t: f32, stop: f32) -> f32 {
    let clunk = stop / UP_RATE + UP_RAMP / 2.0;
    if t <= 0.0 {
        0.0
    } else if t < UP_RAMP {
        UP_RATE * t * t / (2.0 * UP_RAMP)
    } else if t < clunk {
        UP_RATE * (t - UP_RAMP / 2.0)
    } else {
        let q = t - clunk;
        stop + UP_RATE / 18.85 * dying(9.0 * q) * wave(3.0 * q)
    }
}
fn reel_down(t: f32) -> f32 {
    if t <= 0.0 { 0.0 } else { DOWN_RATE * if t < DOWN_RAMP { t * t / (2.0 * DOWN_RAMP) } else { t - DOWN_RAMP / 2.0 } }
}

/// What the Companion's window is doing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Window {
    /// in its place, stretched by this much about its foot
    Home(f32, f32),
    /// on its way out of the tray or in: 0 in its place, 1 gone
    Pour(f32),
    /// knocked down into it: how many times its own height it has gone
    Fall(f32),
}

/// How far the window is stretched, so long after it has landed.
pub fn wobble(t: f32, much: (f32, f32), rate: f32) -> Window {
    let j = if (0.0..WOBBLE).contains(&t) { dying(8.0 * t) * wave(rate * t) } else { 0.0 };
    Window::Home(1.0 - much.0 * j, 1.0 + much.1 * j)
}

/// One that's playing.
#[derive(Clone, Copy)]
pub struct Show {
    pub kind: u8,
    pub opening: bool,
    pub at: u64,
    pub speed: u8,
    /// the window has the tray's part of it. Not on the bot: the eyes do it
    pub window: bool,
    /// when it has gone it comes straight back (to see one from the app)
    pub again: bool,
    pub edges: [u8; PEEKS],
}

impl Show {
    pub fn new(kind: u8, opening: bool, now: u64, speed: u8, window: bool, roll: u32) -> Show {
        // three of the four edges, in any order
        let mut edges = [0u8, 1, 2, 3];
        let mut n = roll;
        for i in 0..PEEKS {
            edges.swap(i, i + n as usize % (4 - i));
            n /= 4;
        }
        Show { kind: kind.min(KINDS - 1), opening, at: now, speed: speed.clamp(50, 200), window, again: false, edges: [edges[0], edges[1], edges[2]] }
    }
    pub fn t(&self, now: u64) -> f32 {
        now.saturating_sub(self.at) as f32 * self.speed as f32 / 100_000.0
    }
    /// How long it takes to come out of the tray.
    fn pours(&self) -> f32 {
        match self.kind {
            RUSH => 0.55,
            SLOT => 1.0,
            _ => OUT,
        }
    }
    fn moves(&self, t: f32) -> (Look, f32) {
        match (self.kind, self.opening) {
            (SLEEPY, true) => walk(t, |i| WAKING.get(i).copied()),
            (RUSH, true) => {
                let (l, end) = walk(t / RUSH_BY, |i| RUSHING.get(i).copied());
                (l, end * RUSH_BY)
            }
            (RUSH, false) => {
                let (l, end) = walk(t / RUSH_BY, |i| LEAVING.get(i).copied());
                (l, end * RUSH_BY)
            }
            _ => {
                let (l, end) = walk(t / PEEK_BY, |i| peek(self.edges, i));
                (l, end * PEEK_BY)
            }
        }
    }
    /// When the window starts to go.
    fn leaves(&self) -> f32 {
        match self.kind {
            SLEEPY => SLEEPY_OFF,
            RUSH => self.moves(0.0).1,
            CHEEKY => STAMP,
            _ => HIT + LATE,
        }
    }
    /// It's out of the tray, and has stopped wobbling.
    #[allow(dead_code)]
    pub fn landed(&self, t: f32) -> bool {
        self.opening && t >= self.pours() + WOBBLE
    }
    /// Its last moment. (A window knocked down has further to go the higher up it is: win.rs knows when it's gone.)
    pub fn over(&self, t: f32) -> bool {
        t >= if self.opening {
            match self.kind {
                SLEEPY => OUT + ASLEEP + self.moves(0.0).1 + 0.2,
                SLOT => 3.0 / UP_RATE + UP_RAMP / 2.0 + 0.6,
                _ => self.pours() + self.moves(0.0).1,
            }
        } else {
            self.leaves() + if self.kind == SLEEPY { IN } else if self.window && self.kind >= CHEEKY { 6.0 } else { 0.5 }
        }
    }
    /// The window's part.
    pub fn window(&self, t: f32) -> Window {
        if self.opening {
            let p = self.pours();
            if t < p {
                return Window::Pour(1.0 - t / p);
            }
            let (much, rate) = [((0.04, 0.05), 2.6), ((0.08, 0.08), 2.6), ((0.035, 0.035), 2.6), ((0.03, 0.04), 2.2)][self.kind as usize & 3];
            return wobble(t - p, much, rate);
        }
        let t = t - self.leaves();
        if t <= 0.0 {
            return Window::Home(1.0, 1.0);
        }
        match self.kind {
            SLEEPY => Window::Pour((t / IN).min(1.0)),
            RUSH => Window::Pour((t / 0.5).min(1.0)),
            // the floor goes with its feet, already moving, and speeding up
            CHEEKY => Window::Fall(2.77 * t + 5.8 * t * t),
            _ => Window::Fall(DOWN_RATE * TURN * t),
        }
    }
    /// On the bot, how far down the eyes are for what the window would do, as a part of the screen.
    fn sunk(&self, t: f32) -> f32 {
        if self.window {
            return 0.0;
        }
        match self.window(t) {
            Window::Pour(_) if self.opening && matches!(self.kind, CHEEKY | SLOT) => 0.0,
            Window::Pour(p) if self.opening => 0.85 * smooth(p),
            Window::Pour(p) => 0.85 * p * p,
            Window::Fall(d) => d,
            _ => 0.0,
        }
    }

    /// Everything in the picture at `t`, with the face's own eyes looking like `own` (from the middle of the screen).
    /// (Into the one there is already: the bot's stack is small.)
    pub fn picture(&self, t: f32, own: &[[(f32, f32); N]; 2], pic: &mut Picture) {
        (pic.reel, pic.dream, pic.zs) = ([Reel::STILL; 2], None, None);
        let mut look = O;
        let eyes = [Own::of(&own[0]), Own::of(&own[1])];
        let sunk = self.sunk(t);
        // how far each eye has gone down with its own weight, landing on its own foot
        let mut sink = [0.0f32; 2];
        match (self.kind, self.opening) {
            (SLEEPY, true) => {
                let awake = t - OUT - ASLEEP;
                look = self.moves(awake.max(0.0)).0;
                if awake < 0.0 {
                    pic.zs = Some((t * 1000.0) as i32);
                }
            }
            (SLEEPY, false) => {
                let size = (t / SHEEP_IN).min((SHEEP_GONE - t) / SHEEP_OUT).clamp(0.0, 1.0) * 450.0;
                let along = (t - SHEEP_IN).clamp(0.0, 3.0 * SHEEP - 0.001);
                let n = (along / SHEEP) as i32;
                // its lids get heavier with each one
                let h = 1.0 - 0.33 * ramp(t, 0.0, 0.495) - 0.19 * ramp(t, SHEEP_IN + SHEEP, 0.285) - 0.19 * ramp(t, SHEEP_IN + 2.0 * SHEEP, 0.285) - 0.23 * ramp(t, SHEEP_GONE - SHEEP_OUT, 0.345);
                look = tall(52.0 / 480.0 * size.min(200.0) / 200.0, h, 1.0);
                if size >= 1.0 {
                    pic.dream = Some((size as i32, ((along - n as f32 * SHEEP) * 1024.0 / SHEEP) as i32, n + 1));
                }
            }
            (RUSH, true) | (CHEEKY, true) => look = self.moves((t - self.pours()).max(0.0)).0,
            (RUSH, false) => look = self.moves(t).0,
            (CHEEKY, false) => {
                // where they are with their feet on the floor
                let floor = |h: f32| (H as f32 / 2.0 - (eyes[0].y + eyes[1].y) / 2.0 - eyes[0].h.max(eyes[1].h) * h) / H as f32;
                look = if t < GLANCE {
                    walk(t, |i| [go(0.3, O), go(0.25, at(0.0, 0.05)), go(0.25, at(0.0, 0.05))].get(i).copied()).0
                } else if t < GLANCE + HOP {
                    let u = 1.0 - (t - GLANCE) / HOP;
                    let k = 1.0 - u * u;
                    tall(0.05 - 0.21 * k, 1.0 + 0.1 * k, 1.0 - 0.05 * k)
                } else if t < STAMP {
                    let u = (t - GLANCE - HOP) / FALL;
                    let u = u * u;
                    let h = 1.1 + 0.15 * u;
                    tall(-0.16 + (floor(h) + 0.16) * u, h, 0.95 - 0.07 * u)
                } else {
                    let q = 1.0 - ((t - STAMP) / 0.09).min(1.0);
                    let k = 1.0 - q * q;
                    let h = 1.25 - 0.75 * k;
                    tall(floor(h), h, 0.88 + 0.5 * k)
                };
            }
            (_, true) => {
                for (e, r) in pic.reel.iter_mut().enumerate() {
                    let f = |t| -reel_up(t, 2.0 + e as f32);
                    *r = Reel { turns: f(t), smear: (f(t) - f(t - 0.01)).abs() * TURN * H as f32 / 2.0, first: if self.window { i32::MIN } else { 1 } };
                }
            }
            (_, false) => {
                for (e, r) in pic.reel.iter_mut().enumerate() {
                    let t = t - LATE * e as f32;
                    let q = t - HIT;
                    if q < 0.0 {
                        *r = Reel { turns: reel_down(t), smear: (reel_down(t) - reel_down(t - 0.01)) * TURN * H as f32 / 2.0, first: i32::MIN };
                    } else {
                        // it lands on the foot of its own place, and squashes there
                        let h = 1.0 - 0.26 * if q < 0.1 { wave(q * 2.5) } else { 1.0 };
                        look.h[e] = h;
                        sink[e] = eyes[e].h * (1.0 - h);
                    }
                }
            }
        }
        // ---- the outlines ----
        let (s, c) = (wave(look.turn / 360.0), wave(look.turn / 360.0 + 0.25));
        let home = (eyes[0].y + eyes[1].y) / 2.0;
        let y0 = home + (-3.4 - home) * look.mid + (look.y + sunk) * H as f32;
        let x0 = look.x * H as f32;
        for (e, pts) in pic.pts.iter_mut().enumerate() {
            let o = &eyes[e];
            o.shape(&look, e, &own[e], pts);
            let (dx, dy) = (o.x * look.k, (o.y - home) * look.k + sink[e]);
            for p in pts.iter_mut() {
                let (x, y) = (p.0 + dx, p.1 + dy);
                *p = (x0 + x * c - y * s + 240.0, y0 + x * s + y * c + 240.0);
            }
            let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
            pic.tall[e] = (lo, hi);
        }
        // white, whatever colour the eyes are; that comes back at the end
        pic.own = if self.opening {
            let end = match self.kind {
                SLEEPY => OUT + ASLEEP + self.moves(0.0).1 + 0.2,
                SLOT => 3.0 / UP_RATE + UP_RAMP / 2.0 + 0.6,
                _ => self.pours() + self.moves(0.0).1,
            };
            1.0 - ((end - t) / 0.35).clamp(0.0, 1.0)
        } else {
            1.0 - (t / 0.25).clamp(0.0, 1.0)
        };
    }
}

/// An eye of the face's own: its middle, half its width and height, and how it leans (across for each one down).
struct Own {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    lean: f32,
}
impl Own {
    fn of(pts: &[(f32, f32); N]) -> Own {
        let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in pts {
            b = (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1));
        }
        let (x, y, w, h) = ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0, (b.2 - b.0) / 2.0, (b.3 - b.1) / 2.0);
        // the shear that fits it best
        let (xy, yy) = pts.iter().fold((0.0, 0.01), |a, p| (a.0 + (p.0 - x) * (p.1 - y), a.1 + (p.1 - y) * (p.1 - y)));
        Own { x, y, w, h, lean: xy / yy }
    }
    /// Its outline as `l` has it, about its own middle. Open it's its own shape, squashed; nearly shut it's a bar with
    /// round ends; smiling, that bar bends.
    fn shape(&self, l: &Look, e: usize, own: &[(f32, f32); N], out: &mut [(f32, f32); N]) {
        let tall = l.h[e];
        let full = self.h * 2.0 * l.k;
        let sm = l.smile.clamp(0.0, 1.0);
        let (mut w, mut h) = (self.w * l.k * l.w, (self.h * l.k * tall).max(self.h * 0.096));
        if sm <= 0.0 {
            w *= 1.0 + 0.28 * (0.6 - tall).max(0.0);
        }
        // (never so wide that they'd touch)
        w = w.min(self.x.abs() * l.k * 0.92);
        // squashed, it doesn't lean any more
        let upright = self.lean * (1.0 - smooth((tall - 0.6) / 0.35));
        // the lids come down to a line
        let q = (sm * 2.0).min(1.0);
        w += (full * 0.34 - w) * q;
        h = (h * (1.0 - q) + full * 0.07 * q).max(if sm > 0.0 { full * 0.07 } else { 0.0 });
        let bend = (sm * 2.0 - 1.0).max(0.0) * full * 0.2;
        // how much of a bar it is
        let bar = smooth((0.8 - h / (self.h * l.k)) / 0.4);
        let r = w.min(h);
        let (long, thick) = (w - r, h - r);
        for (i, (o, p)) in out.iter_mut().zip(own).enumerate() {
            let (mut x, mut y) = ((p.0 - self.x - (p.1 - self.y) * upright) * w / self.w, (p.1 - self.y) * h / self.h);
            if bar > 0.0 {
                // round it from the right: down round the end, back along the foot, round the other end, along the top
                let u = i as f32 / (N / 2) as f32;
                let (side, u) = if u < 1.0 { (1.0, u) } else { (-1.0, u - 1.0) };
                // 0 at one end's tip to 1 at the other's; the ends take a quarter of it each
                let (along, turn) = if u < 0.25 { (1.0, u) } else if u < 0.75 { (1.0 - (u - 0.25) * 4.0, 0.25) } else { (-1.0, u - 0.5) };
                let (cx, sy) = (wave(turn + 0.25), wave(turn));
                let s = along * side;
                // the line it's drawn along, which way that goes there, and the way across it
                let slope = if long > 0.0 { 2.0 * bend * s / long } else { 0.0 };
                let k = 1.0 / sqrt(1.0 + slope * slope);
                let (tx, ty) = (k, slope * k);
                let (a, b) = (cx * side * r, sy * side * r);
                let (bx, by) = (s * long + a * tx - b * ty, bend * (s * s - 0.65) + side * thick * sy + a * ty + b * tx);
                (x, y) = (x + (bx - x) * bar, y + (by - y) * bar);
            }
            if l.tilt > 0.02 {
                // a lid that slants down to the outside
                let side = if e == 0 { -1.0 } else { 1.0 };
                let out = (side * x / (w * 1.2)).clamp(-1.0, 1.0) * 0.5 + 0.5;
                y = y.max(-h + 2.0 * h * 0.45 * l.tilt * out);
            }
            *o = (x, y);
        }
    }
}

/// An eye on a reel: how many turns it has made (down is more), how far it smears either way (px), and the first of its
/// pictures there is.
#[derive(Clone, Copy)]
struct Reel {
    turns: f32,
    smear: f32,
    first: i32,
}

impl Reel {
    const STILL: Reel = Reel { turns: 0.0, smear: 0.0, first: i32::MIN };
}

/// One picture, ready to be drawn a row at a time.
pub struct Picture {
    /// both outlines, on the 480x480 screen
    pub pts: [[(f32, f32); N]; 2],
    tall: [(f32, f32); 2],
    reel: [Reel; 2],
    dream: Option<(i32, i32, i32)>,
    zs: Option<i32>,
    /// how much the eyes are the colour they usually are
    pub own: f32,
}
impl Picture {
    pub const fn new() -> Picture {
        Picture { pts: [[(0.0, 0.0); N]; 2], tall: [(0.0, 0.0); 2], reel: [Reel::STILL; 2], dream: None, zs: None, own: 1.0 }
    }
    /// For row `y` of the screen drawn `k` times as big, which rows of eye `e`'s outline to draw there, and how brightly
    /// (percent), dimmest first.
    #[inline(always)]
    pub fn rows(&self, e: usize, y: i32, k: i32, mut draw: impl FnMut(i32, i32)) {
        let r = &self.reel[e];
        let (lo, hi) = self.tall[e];
        let (mid, half) = ((lo + hi) / 2.0, (hi - lo) / 2.0);
        if r.turns == 0.0 && r.first == i32::MIN {
            if (y as f32) >= (lo - 1.0) * k as f32 && (y as f32) <= (hi + 1.0) * k as f32 {
                draw(y, 100);
            }
            return;
        }
        let place = TURN * H as f32;
        // the two or three of it that can be on the screen
        let near = (-r.turns + if r.turns > 0.0 { -0.5 } else { 0.5 }) as i32;
        for n in (near - 1..=near + 1).filter(|n| *n >= r.first) {
            let from_mid = y as f32 / k as f32 - mid - (n as f32 + r.turns) * place;
            if from_mid.abs() > half + r.smear + 1.0 {
                continue;
            }
            // moving fast, its top and foot are a blur
            for (by, bright) in [(1.0, 33), (0.33, 66), (-0.5, 100)] {
                if r.smear < 1.0 && bright < 100 {
                    continue;
                }
                let tall = half + if r.smear < 1.0 { 0.0 } else { r.smear * by };
                let v = mid + from_mid * half / tall.max(1.0);
                if v >= lo - 1.0 && v <= hi + 1.0 && from_mid.abs() <= tall + 1.0 {
                    draw((v * k as f32 + 0.5) as i32, bright);
                }
            }
        }
    }
    /// The Zs and the dream, over the eyes.
    pub fn over<R: Row + ?Sized>(&self, row: &mut R, y: i32, k: i32, grey: u16) {
        if let Some(ms) = self.zs {
            for i in 0..3 {
                let u = (ms + i * 1000) % 3000 / 30;
                if u < 90 {
                    // (in fine steps, so they float)
                    let f = (ms + i * 1000) % 3000 * k;
                    zed(row, y, 304 * k + f * 110 / 3000, 190 * k - f * 108 / 3000, (13 * k) + f * 24 / 3000, 5 * k, grey);
                }
            }
        }
        if let Some(d) = self.dream {
            dream(row, y, k, d, grey);
        }
    }
}
