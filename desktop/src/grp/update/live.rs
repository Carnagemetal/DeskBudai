//! What this window is doing for an update they show together: going to its place, playing its part as far as the update has
//! got, waiting there while the app closes and starts again, playing the end, and going home. The bridge says what and when,
//! with moments they all share (ms since 1970); from there each window works everything out for itself.

use super::calls::{EARLY, Ground, Ring, Role, Stage, T};
use super::gather::{self, EVOLUTION, LEVEL_UP, OWN, POWER_UP, Seat};
use super::ours::Ours;
use super::pen::Pen;
use super::{At, SCENES, Scene, Who, hill, scene};
use crate::grp::{Pose, STILL, cl, ease, keys, mix, ph};
use crate::json::Json;
use std::sync::{Arc, Mutex};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

/// How far the update had got, and when (s after they were all in place). Only the steps are kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hist(pub Vec<(f32, u8)>);
impl Hist {
    pub fn add(&mut self, t: f32, pct: u8) {
        let pct = pct.min(100);
        match self.0.last() {
            Some(l) if pct <= l.1 => {}
            Some(l) => self.0.push((t.max(l.0), pct)),
            None => self.0.push((t, pct)),
        }
    }
    pub fn at(&self, t: f32) -> u8 {
        self.0.iter().take_while(|h| h.0 <= t).last().map_or(0, |h| h.1)
    }
    /// The same going up smoothly, from 0 to 1.
    pub fn smooth(&self, t: f32) -> f32 {
        let n = self.0.iter().take_while(|h| h.0 <= t).count();
        let Some(l) = n.checked_sub(1).map(|n| self.0[n]) else { return 0.0 };
        let was = if n > 1 { self.0[n - 2].1 } else { 0 };
        mix(was as f32, l.1 as f32, ease((t - l.0) / 0.8)) / 100.0
    }
    pub fn reached(&self, pct: u8) -> Option<f32> {
        self.0.iter().find(|h| h.1 >= pct).map(|h| h.0)
    }
}

/// How far the story is `el` seconds after it began: it goes on at its own speed, and waits at each gate till that much of
/// the update is in; at `rest` it waits for the new version. With it, how long it has been waiting.
pub fn story(el: f32, gates: &[(u8, f32)], rest: f32, h: &Hist) -> (f32, f32) {
    let (mut t0, mut e0) = (0.0, 0.0);
    for (pct, at) in gates {
        let there = e0 + (at - t0);
        if el < there {
            break;
        }
        match h.reached(*pct) {
            Some(open) if open <= el => (t0, e0) = (*at, there.max(open)),
            _ => return (*at, el - there),
        }
    }
    let t = t0 + (el - e0).max(0.0);
    if t > rest { (rest, t - rest) } else { (t, 0.0) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Go {
    /// which: 0 to 2 are the face's own, then the themed ones
    pub n: u8,
    /// a real update, and not one that's only being shown
    pub real: bool,
    /// the new version has started: only the end is left to play
    pub fin: bool,
    pub seats: Vec<Seat>,
    pub size: u16,
    /// how wide a window is there, in real pixels
    pub side: i32,
    pub way: u8,
    /// when they set off, and when it begins
    pub start: i64,
    pub at: i64,
    pub from: String,
    /// (nothing: it's only for fun, with no bar, and nothing in it about an update)
    pub to: String,
    /// the one that draws the bar and makes the sounds
    pub host: String,
    /// how fast it plays: 1 as it was filmed
    pub speed: f32,
    /// those that stand by and watch: where, and the size and width of their windows
    pub aside: Vec<(String, (i32, i32))>,
    pub little: (u16, i32),
    /// it's played in the chat box they share, by the one that has it (inbox.rs)
    pub boxed: bool,
    /// the guests are called in first, and sent home after it (calls/): how, and when that begins
    pub call: Option<(Ring, i64)>,
    /// nobody comes out of the tray: it calls Companions that are on the desktop already, and they make their own way
    pub real_ones: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    /// say where you are
    Ask,
    Go(Go),
    Pct(u8, i64),
    /// it's over, or it's called off
    Home(i64),
}
pub static TOLD: Mutex<Vec<Told>> = Mutex::new(Vec::new());

/// A message about this. False: it isn't one.
pub fn read(v: &Json) -> bool {
    if v.str("t") != Some("group_update") {
        return false;
    }
    if let (Some(t), Ok(mut l)) = (told(v), TOLD.lock()) {
        if l.len() > 600 {
            l.clear();
        }
        l.push(t);
    }
    true
}
/// What a message says to a Companion, for the bridge's tests.
#[doc(hidden)]
pub fn understood(t: &str) -> Option<Told> {
    told(&crate::json::parse(t)?)
}
fn told(v: &Json) -> Option<Told> {
    let s = |v: &Json, k: &str| v.str(k).unwrap_or("").to_string();
    let when = |k: &str| v.num(k).unwrap_or(0.0) as i64;
    let far = |v: &Json, k: &str| v.int(k).filter(|n| n.abs() < 100_000);
    Some(match v.str("do")? {
        "ask" => Told::Ask,
        "pct" => Told::Pct(v.int("p")?.clamp(0, 100) as u8, when("at")),
        "home" => Told::Home(when("at")),
        "go" => {
            let seats: Vec<Seat> = v.arr("seats").iter().filter_map(|c| Some(Seat { id: s(c, "id"), at: (far(c, "x")?, far(c, "y")?), cell: (c.int("c")?.clamp(0, 9), c.int("r")?.clamp(0, 1)) })).collect();
            let n = v.int("n").and_then(|n| u8::try_from(n).ok()).filter(|n| gather::BUILT.contains(n))?;
            if !(1..=8).contains(&seats.len()) || !gather::suits(n, seats.len()) {
                return None;
            }
            let aside = v.arr("aside").iter().take(16).filter_map(|c| Some((s(c, "id"), (far(c, "x")?, far(c, "y")?)))).collect();
            let little = (v.int("little").unwrap_or(0).clamp(100, 720) as u16, v.int("little_side").unwrap_or(0).clamp(60, 3000));
            let guests = seats.iter().filter(|s| gather::is_guest(&s.id)).count();
            let call = v.get("call").filter(|_| guests > 0 && guests < seats.len()).and_then(|c| {
                let n = c.int("n").and_then(|n| u8::try_from(n).ok()).filter(|n| super::calls::BUILT.contains(n))?;
                Some((Ring { n, other: c.bool("other") == Some(true), only: c.bool("only") == Some(true) }, c.num("at")? as i64))
            });
            Told::Go(Go { call, real_ones: v.bool("real_ones") == Some(true), speed: v.int("speed").unwrap_or(100).clamp(50, 200) as f32 / 100.0, aside, little, boxed: v.bool("box") == Some(true), n, real: v.bool("real") == Some(true), fin: v.bool("fin") == Some(true), seats, size: v.int("size")?.clamp(160, 720) as u16, side: v.int("side")?.clamp(100, 3000), way: v.int("way").unwrap_or(0).clamp(0, 9) as u8, start: when("start"), at: when("at"), from: s(v, "from"), to: s(v, "to").chars().take(12).collect(), host: s(v, "host") })
        }
        _ => return None,
    })
}
/// "0.10.2" as three numbers.
fn version(t: &str) -> [u8; 3] {
    let mut l = t.split('.').map(|p| p.parse().unwrap_or(0));
    std::array::from_fn(|_| l.next().unwrap_or(0))
}

/// How long the windows take to get there and back (ms, at the usual speed), and how long one picture takes to turn into the
/// other (s).
pub const GOES: f32 = 1450.0;
const TURN: f32 = 0.32;
/// How long they're only pleased for, when guests are called in just to show how (s).
pub const ONLY: f32 = 1.5;
/// With nothing heard for this long, it goes home by itself: the bridge says how far it is every second.
const LOST: u64 = 40_000;

/// How long one is (s) once they're in place, or with `fin` only the end of it.
pub fn lasts(n: u8, many: usize, fin: bool) -> f32 {
    match n.checked_sub(OWN).and_then(|n| scene(n, many)) {
        Some(s) if fin => s.len - s.rest,
        Some(s) => s.len,
        None => {
            let o = Ours::new(n, 0, vec![(0, 0); many.max(1)], vec![], None, 0, [[0; 3]; 2], false);
            o.after() + if fin { 0.0 } else { o.done_at() }
        }
    }
}

/// What's to be heard now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    /// one of the app's own cues: a piece coming in, or being pleased (its style)
    Coming(u8),
    Done(u8),
    /// a stretch of a themed one: from this gate to the next
    Part(u8, u8),
    /// the guests being called, or sent home again
    Call(bool),
}

enum What {
    Ours(Ours),
    Theme(&'static Scene, Vec<Who>),
    /// it only watches: how long that is (s), and when they're all pleased
    Watch(f32, f32),
}
struct Play {
    go: Go,
    me: usize,
    /// its own place there: the window's corner, and its size and width
    at_seat: (i32, i32),
    size: u16,
    side: i32,
    look: Option<crate::spring::Eyes>,
    what: What,
    hist: Hist,
    /// `start` and `at` by this window's own clock
    start: u64,
    at: u64,
    /// when it's to go home
    home: Option<u64>,
    /// the sounds that have been
    heard: usize,
    shook: bool,
    /// the guests are called in: how that goes, when it begins, and how long it takes them to go again (ms)
    stage: Option<Arc<Stage>>,
    rings: u64,
    wait: u64,
    /// it was called off while they were on their way
    cut: Option<u64>,
    rang: [bool; 2],
}
/// Where it belongs: its window's corner, and the size it's set to there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Home {
    pub at: (i32, i32),
    pub side: i32,
}

#[derive(Clone, Copy)]
struct Sat {
    at: (i32, i32),
    size: u16,
    side: i32,
    since: u64,
}

#[derive(Default)]
pub struct Upd {
    play: Option<Play>,
    home: Option<Home>,
    /// after the app has started again, it opens at its place, and waits there
    sat: Option<Sat>,
    /// where its middle was when it set off
    from: (f32, f32),
    /// how much of it can be seen, when the window is used for something else meanwhile
    seen: f32,
    was: u64,
    told: u64,
    pub sounds: Vec<Sound>,
    pub speed: f32,
    /// someone clicked, typed or dragged: the bridge is told, for all of them
    pub off: bool,
    pm: Option<Pixmap>,
    painted: u64,
    /// the rest of its group are off doing it without this one: it stays where it is till then
    alone: u64,
    /// how far it is from where it belongs to its place, 0 to 1
    pub there: f32,
    /// what's round the windows, for the guests to come from
    pub ground: Ground,
}
/// A guest while it's called in, or sent home.
pub enum Guest {
    /// it has a window like any other
    Here,
    /// it's on its way: how far the call is, and how solid it all is
    Comes(Arc<Stage>, usize, T, f32),
    Gone,
}

/// Everyone in it. A guest gets the first colour nobody else has.
fn cast(seats: &[Seat], who: &dyn Fn(&str) -> Who) -> Vec<Who> {
    const COLS: [(u8, u8, u8); 9] = [(0xF7, 0xBE, 0x5C), (0x92, 0xBB, 0xFF), (0x7E, 0xE2, 0xA8), (0xFF, 0x9B, 0x8C), (0xC3, 0xA6, 0xFF), (0xF2, 0xE2, 0x7A), (0x7F, 0xD3, 0xFF), (0xF6, 0xF6, 0xF8), (0xFF, 0xA8, 0xD8)];
    let mut l: Vec<Option<Who>> = seats.iter().map(|s| (!gather::is_guest(&s.id)).then(|| who(&s.id))).collect();
    let far = |a: (u8, u8, u8), b: (u8, u8, u8)| a.0.abs_diff(b.0) as u32 + a.1.abs_diff(b.1) as u32 + a.2.abs_diff(b.2) as u32;
    for (i, s) in seats.iter().enumerate() {
        let Some(n) = gather::guest_no(&s.id) else { continue };
        let col = COLS.iter().copied().find(|c| l.iter().flatten().all(|w| far(w.look.col, *c) > 60)).unwrap_or(COLS[n % COLS.len()]);
        let of = l.iter().flatten().next().map_or(crate::spring::Eyes { theme: 2, col, upright: false }, |w| w.look);
        l[i] = Some(Who { look: crate::spring::Eyes { col, ..of }, name: format!("Guest {n}") });
    }
    l.into_iter().flatten().collect()
}
impl Upd {
    /// It opens where it was when the app closed; `home` is where it belongs.
    pub fn waits(at: (i32, i32), (size, side): (u16, i32), home: Home, now: u64) -> Upd {
        Upd { home: Some(home), sat: Some(Sat { at, size, side, since: now }), told: now, speed: 1.0, ..Default::default() }
    }
    /// Its window isn't where it belongs, or is about to go: whatever else moves it about has to wait.
    pub fn on(&self) -> bool {
        self.play.is_some() || self.sat.is_some()
    }
    pub fn home(&self) -> Option<Home> {
        self.home.filter(|_| self.on())
    }
    /// It goes home to somewhere else than where it came from.
    pub fn belongs(&mut self, home: Home) {
        self.home = Some(home);
    }
    /// Its own eyes, in what it's playing.
    pub fn look(&self) -> Option<crate::spring::Eyes> {
        self.play.as_ref()?.look
    }
    /// It's going home, or about to.
    pub fn leaving(&self, now: u64) -> bool {
        self.play.as_ref().is_some_and(|p| p.home.is_some_and(|h| now >= h))
    }
    /// The one it's joined to is doing it, and there was no part for this one.
    pub fn left_out(&self, now: u64) -> bool {
        now < self.alone
    }
    /// How big it is meanwhile.
    pub fn size(&self) -> Option<u16> {
        let Some(p) = &self.play else { return self.sat.map(|s| s.size) };
        if let (What::Watch(..), Some(h)) = (&p.what, self.home) {
            // (smaller and smaller on its way to the side)
            let s = p.size as f32 * mix(h.side as f32 / p.side.max(1) as f32, 1.0, ease(self.there));
            return Some((s / 4.0).round() as u16 * 4);
        }
        // (on the way home it's as big as it was there till it has arrived)
        Some(p.size)
    }
    /// The window is showing something else meanwhile.
    pub fn aside(&self) -> bool {
        self.play.is_some() && self.seen <= 0.0
    }
    /// It has nothing to do with an update.
    pub fn for_fun(&self) -> bool {
        self.play.as_ref().is_some_and(|p| p.go.to.is_empty())
    }
    /// It's playing just for show, so a click is enough to end it.
    pub fn shown(&self) -> bool {
        self.play.as_ref().is_some_and(|p| !p.go.real || p.go.fin)
    }
    /// Somebody has a use for one of them: that's the end of it. It gives back where this one belongs.
    pub fn stop(&mut self) -> Option<Home> {
        let h = self.home();
        if self.on() {
            self.off = true;
            (self.play, self.sat, self.home, self.pm) = (None, None, None, None);
            super::theme::kit::forget();
        }
        h
    }
    /// Every picture counts: 60 a second. Or it's waiting for the update, which has better things to do with the processor.
    pub fn moving(&self, now: u64) -> bool {
        self.play.as_ref().is_some_and(|p| !p.go.real || p.go.fin || p.home.is_some() || now < p.at + 500)
    }

    /// Take in what has been said. `here`: the window's corner and width now; `clock`: ms since 1970. True: it's asked where it is.
    pub fn hear(&mut self, told: Vec<Told>, me: &str, who: &dyn Fn(&str) -> Who, own: &dyn Fn(&str) -> Option<crate::face::pixface::PixFace>, here: Home, now: u64, clock: i64) -> bool {
        let local = |t: i64| now.saturating_add_signed((t - clock).clamp(-600_000, 600_000));
        let mut ask = false;
        for t in told {
            self.told = now;
            let goes = (GOES / self.speed.clamp(0.5, 2.0)) as u64 + 800;
            match t {
                Told::Ask => ask = true,
                Told::Pct(p, at) => {
                    if now < self.alone {
                        self.alone = now + LOST + goes;
                    }
                    if let Some(x) = self.play.as_mut().filter(|x| x.go.real && !x.go.fin) {
                        // (a moment later than it was said, so that it has reached all of them)
                        let t = (local(at) as f64 - x.at as f64) as f32 / 1000.0 * x.go.speed;
                        x.hist.add(t.max(0.0), p);
                    }
                }
                Told::Home(at) => {
                    self.alone = self.alone.min(local(at) + goes);
                    if let Some(p) = self.play.as_mut() {
                        // (on its way there: it gets there first)
                        let (at, was) = (local(at).max(now).max(p.sets()), p.home.unwrap_or(u64::MAX));
                        if at < was {
                            // (then nobody waits for the guests to be sent home)
                            (p.home, p.wait) = (Some(at), 0);
                            if now < p.at && p.stage.is_some() {
                                p.cut = Some(now);
                            }
                        } else if p.wait > 0 && p.cut.is_none() && at + 300 < was + p.wait {
                            // (the guests are on their way home: that's cut short, for everyone)
                            (p.wait, p.cut) = (at + 300 - was, Some(at));
                        }
                    } else if self.sat.is_some() {
                        // (it never got to play: it only goes home)
                        self.go_home(me, now);
                    }
                }
                Told::Go(g) => {
                    let seat = g.seats.iter().position(|s| s.id == me);
                    let stands = g.aside.iter().position(|a| a.0 == me);
                    let Some(i) = seat.or(stands) else {
                        let long = if g.real && !g.fin { LOST } else { (lasts(g.n, g.seats.len(), g.fin) * 1000.0 / g.speed) as u64 };
                        self.alone = local(g.at) + long + goes;
                        continue;
                    };
                    self.alone = 0;
                    if !self.on() {
                        self.home = Some(here);
                    }
                    self.sat = None;
                    self.from = (here.at.0 as f32 + here.side as f32 / 2.0, here.at.1 as f32 + here.side as f32 / 2.0);
                    let cast = cast(&g.seats, who);
                    let look = seat.and_then(|i| cast.get(i)).map(|w| w.look);
                    let cells: Vec<(i32, i32)> = g.seats.iter().map(|s| s.cell).collect();
                    let lead = g.seats.iter().position(|s| s.id == g.host).unwrap_or(0);
                    let stage = g.call.and_then(|c| Stage::new(c.0, &g.seats, g.side, self.ground, cast.iter().map(|w| super::pen::hex(w.look.col)).collect())).filter(|_| seat.is_some());
                    let what = match g.n.checked_sub(OWN) {
                        _ if g.call.is_some_and(|c| c.0.only) => What::Watch(ONLY, -1.0),
                        _ if seat.is_none() => {
                            let (long, end) = (lasts(g.n, cast.len(), g.fin), lasts(g.n, cast.len(), true));
                            What::Watch(long, long - end * 0.75)
                        }
                        None => {
                            let face = own(if g.n == EVOLUTION { &g.host } else { me });
                            What::Ours(Ours::new(g.n, i, cells, cast, face, lead, [version(&g.from), version(&g.to)], g.real))
                        }
                        Some(n) => What::Theme(scene(n, cast.len()).unwrap_or(&SCENES[0]), cast),
                    };
                    let (at_seat, size, side) = if seat.is_some() { (g.seats[i].at, g.size, g.side) } else { (g.aside[i].1, g.little.0, g.little.1) };
                    let mut p = Play { at_seat, size, side, look, start: local(g.start), at: local(g.at), me: i, what, hist: Hist::default(), home: None, heard: 0, shook: false, rings: g.call.map_or(0, |c| local(c.1)), stage: stage.map(Arc::new), wait: 0, cut: None, rang: [false; 2], go: g };
                    if p.go.fin || !p.go.real {
                        p.home = Some(p.at + (p.length() * 1000.0 / p.go.speed) as u64);
                        p.wait = p.stage.as_ref().map_or(0, |s| ((s.goes() + EARLY) * 1000.0 / p.go.speed) as u64);
                    }
                    (self.play, self.seen, self.was) = (Some(p), 1.0, now);
                }
            }
        }
        ask
    }
    fn go_home(&mut self, me: &str, now: u64) {
        let Some(s) = self.sat.take() else { return };
        let seat = Seat { id: me.into(), at: s.at, cell: (0, 0) };
        let go = Go { real_ones: false, n: LEVEL_UP, real: false, fin: true, seats: vec![seat], size: s.size, side: s.side, way: 0, start: 0, at: 0, from: String::new(), to: String::new(), host: String::new(), speed: 1.0, aside: vec![], little: (0, 0), boxed: false, call: None };
        // (nothing's playing: it starts out as good as over)
        self.play = Some(Play { at_seat: s.at, size: s.size, side: s.side, look: None, me: 0, what: What::Theme(&SCENES[0], vec![]), hist: Hist::default(), start: 0, at: 0, home: Some(now.saturating_sub((TURN * 1000.0) as u64)), heard: usize::MAX, shook: true, stage: None, rings: 0, wait: 0, cut: None, rang: [true; 2], go });
        self.seen = 0.0;
    }

    /// A picture's worth later. `used`: the window has something else to show. None: it's back home, or was never away.
    /// Else where the middle of the window is.
    pub fn tick(&mut self, me: &str, used: bool, now: u64) -> Option<(f32, f32)> {
        if let Some(s) = self.sat {
            if self.off || now.saturating_sub(s.since) > LOST {
                self.go_home(me, now);
            } else {
                return Some((s.at.0 as f32 + s.side as f32 / 2.0, s.at.1 as f32 + s.side as f32 / 2.0));
            }
        }
        let dt = now.saturating_sub(self.was) as f32 / 1000.0;
        self.was = now;
        self.seen = cl(self.seen + if used { -dt } else { dt } / TURN);
        let quiet = now.saturating_sub(self.told) > LOST;
        let goes = GOES / self.speed.clamp(0.5, 2.0);
        let home = self.home?;
        let p = self.play.as_mut()?;
        if quiet && p.go.real && !p.go.fin && p.home.is_none() {
            p.home = Some(now);
            self.off = true;
        }
        // ---- the sounds
        if p.go.host == me {
            self.sounds.extend(p.sounds(now));
        }
        // ---- where it is
        let to = p.seat_mid();
        let own = (home.at.0 as f32 + home.side as f32 / 2.0, home.at.1 as f32 + home.side as f32 / 2.0);
        let many = p.go.seats.len().max(p.me + 1);
        if let Some(h) = p.home.filter(|h| now >= *h) {
            let k = (now as f32 - (h + p.wait) as f32) / goes - TURN * 1000.0 / goes;
            if k >= 1.0 {
                (self.play, self.pm) = (None, None);
                super::theme::kit::forget();
                self.there = 0.0;
                return None;
            }
            self.there = 1.0 - cl(k);
            // (each goes back the way it came)
            return Some(gather::way(p.go.way, p.me, many, own, to, 1.0 - cl(k)));
        }
        let long = p.sets().saturating_sub(p.start).max(1) as f32 - 350.0;
        let k = if now <= p.start { 0.0 } else { (now - p.start) as f32 / long.max(1.0) };
        self.there = cl(k);
        Some(gather::way(p.go.way, p.me, many, self.from, to, cl(k)))
    }

    /// The eyes on the way: they look where they're going, lag behind a little, blink as they arrive, and are glad to be home.
    pub fn pose(&self, now: u64) -> Option<Pose> {
        let p = self.play.as_ref()?;
        let (to, own) = (p.seat_mid(), self.home.map(|h| (h.at.0 as f32 + h.side as f32 / 2.0, h.at.1 as f32 + h.side as f32 / 2.0))?);
        let goes = GOES / self.speed.clamp(0.5, 2.0) / 1000.0;
        if let (Some(s), Some((t, k))) = (&p.stage, p.call(now)) {
            return Some(STILL.mix(&s.pose(s.role(p.me), t), k * self.seen));
        }
        let (t, a, b) = match p.home.filter(|h| now >= *h) {
            Some(h) => ((now as f32 - (h + p.wait) as f32) / 1000.0 - TURN, to, own),
            None if now >= p.sets() && now < p.at => return Some(STILL),
            None if now < p.at => (now as f32 / 1000.0 - p.start as f32 / 1000.0, self.from, to),
            None => {
                let What::Watch(_, glad) = p.what else { return Some(STILL) };
                // it watches the others, and cheers with them at the end
                let half = p.go.side as f32 / 2.0;
                let n = p.go.seats.len().max(1) as f32;
                let mid = p.go.seats.iter().fold((0.0, 0.0), |m, s| (m.0 + (s.at.0 as f32 + half) / n, m.1 + (s.at.1 as f32 + half) / n));
                let d = (mid.0 - to.0, mid.1 - to.1);
                let far = d.0.hypot(d.1).max(1.0);
                let t = p.el(now);
                let glad = if p.go.real && !p.go.fin { 0.0 } else { ease((t - glad) / 0.4) };
                let on = ease(t / 0.4);
                // (now and then it looks along to somebody else)
                let along = (t * 0.7 + p.me as f32).sin() * 0.25;
                let hop = glad * (super::PI * (t * 2.2 + p.me as f32 * 0.3).fract()).sin();
                return Some(Pose { look: (on * (d.0 / far * 0.8 + along * d.1.abs() / far), on * (d.1 / far * 0.7 + along * d.0.abs() / far)), y: -30.0 * hop, happy: glad, ..STILL });
            }
        };
        let d = (b.0 - a.0, b.1 - a.1);
        let far = d.0.hypot(d.1);
        if far < 3.0 {
            return Some(STILL);
        }
        let look = keys(t, &[(-0.3, 0.0), (0.05, 1.0), (goes * 0.55, 1.0), (goes * 0.85, 0.0)]) * cl(far / 60.0);
        let lag = -hill(t, 0.0, goes * 0.8) * 18.0;
        let shut = hill(t, goes * 0.86, goes * 0.86 + 0.24);
        Some(Pose { look: (d.0 / far * look * 0.8, d.1 / far * look * 0.7), x: d.0 / far * lag, y: d.1 / far * lag, open: [1.0 - 0.9 * shut; 2], ..STILL })
    }

    /// In the chat box: it has turned back into the shelf.
    pub fn gone(&self, now: u64) -> bool {
        self.play.as_ref().is_none_or(|p| p.home.is_some_and(|h| now > h + (TURN * 1000.0) as u64))
    }
    /// In the chat box: this very moment of a themed one, for `draw` to put all of it in one picture. None: it isn't on.
    pub fn moment<R>(&self, now: u64, draw: impl FnOnce(&'static Scene, &At) -> R) -> Option<R> {
        let p = self.play.as_ref().filter(|p| now >= p.at && p.home.is_none_or(|h| now < h))?;
        let What::Theme(s, who) = &p.what else { return None };
        let (t, held) = p.time(now);
        Some(draw(s, &At { t, c: p.el(now), k: p.bar(now).1, held, real: p.go.real, who, i: p.me, from: &p.go.from, to: &p.go.to }))
    }
    /// How far the story is and how long it is altogether (s, as it was filmed), and how solid it is.
    pub fn where_it_is(&self, now: u64) -> Option<(f32, f32, f32)> {
        let p = self.play.as_ref()?;
        let whole = lasts(p.go.n, p.go.seats.len(), false);
        let t = match &p.what {
            What::Theme(..) => p.time(now).0,
            _ if p.go.fin => whole - p.length() + p.el(now),
            // (till it's in, it's as far as the update is)
            _ if p.go.real => p.hist.smooth(p.el(now)) * (whole - lasts(p.go.n, p.go.seats.len(), true)),
            _ => p.el(now),
        };
        Some((t, whole, p.solid(now)))
    }
    /// The bar as it is now: how far out, how full, and its words and colours.
    #[allow(clippy::type_complexity)]
    pub fn bar_now(&self, now: u64) -> Option<(f32, f32, &'static str, super::pen::C, super::pen::C, super::pen::C)> {
        let p = self.play.as_ref()?;
        let ((out, k), (label, lab, col, num)) = (p.bar(now), match &p.what {
            What::Ours(o) => o.label(),
            What::Theme(s, _) => (s.label, s.lab, (s.col)(p.time(now).0, p.go.seats.len()), s.num),
            What::Watch(..) => return None,
        });
        Some((out, k, label, lab, col, num))
    }
    /// The sides another is up against, once they're all there: left, top, right, and the bar below.
    pub fn joins(&self, now: u64) -> Option<[bool; 4]> {
        if !self.on() {
            return None;
        }
        if let Some(p) = self.play.as_ref().filter(|p| p.stage.is_some() && now >= p.sets() && (now + 40 < p.at.saturating_sub(350) || p.call(now).is_some_and(|c| c.0.o > 0.0))) {
            // (the guests aren't there yet, or have gone: it's up against those that are)
            let me = &p.go.seats[p.me];
            let guest = gather::is_guest(&me.id);
            return Some([(-1, 0), (0, -1), (1, 0), (0, 1)].map(|(dx, dy)| !guest && p.go.seats.iter().any(|s| s.cell == (me.cell.0 + dx, me.cell.1 + dy) && !gather::is_guest(&s.id))));
        }
        let Some(p) = self.play.as_ref().filter(|p| now + 40 >= p.at.saturating_sub(350) && p.home.is_none_or(|h| now < h + (TURN * 1000.0) as u64)) else { return Some([false; 4]) };
        if p.watches() {
            return Some([false; 4]);
        }
        let c = p.go.seats[p.me].cell;
        let there = |dx: i32, dy: i32| p.go.seats.iter().any(|s| s.cell == (c.0 + dx, c.1 + dy));
        let low = p.go.seats.iter().all(|s| s.cell.1 <= c.1);
        Some([there(-1, 0), there(0, -1), there(1, 0), there(0, 1) || low && p.bar(now).0 > 0.0])
    }
    /// There's a picture of it to show in place of the face.
    pub fn covers(&self, now: u64) -> bool {
        self.seen > 0.0 && self.play.as_ref().is_some_and(|p| p.solid(now) > 0.0 || p.call(now).is_some())
    }
    /// Nothing can be seen of the face behind it.
    pub fn hides(&self, now: u64) -> bool {
        self.seen >= 1.0 && self.play.as_ref().is_some_and(|p| p.solid(now) >= 1.0)
    }
    /// The whole of the black part of the window, `side` pixels wide, with the face (`screen`, with a border round it) under it
    /// while one turns into the other. It gives the last one again if it's too soon for a new one.
    pub fn picture(&mut self, side: usize, screen: &Pixmap, now: u64) -> Option<&Pixmap> {
        let slow = !self.moving(now);
        let p = self.play.as_mut()?;
        let fits = self.pm.as_ref().is_some_and(|m| m.width() as usize == side);
        // (while it waits, and the PC is busy: fewer pictures)
        let pause = if slow { if p.waiting(now) { 60 } else { 30 } } else { 0 };
        if fits && now.saturating_sub(self.painted) < pause {
            return self.pm.as_ref();
        }
        self.painted = now;
        if !fits {
            self.pm = Some(Pixmap::new(side as u32, side as u32)?);
        }
        let pm = self.pm.as_mut()?;
        let solid = p.solid(now) * self.seen;
        if solid > 0.0 {
            p.paint(pm, now);
        }
        if solid < 1.0 {
            let mut under = Pixmap::new(side as u32, side as u32)?;
            under.fill(tiny_skia::Color::BLACK);
            let edge = (side as i32 - screen.width() as i32) / 2;
            let call = p.stage.as_ref().zip(p.call(now)).map(|(s, (t, k))| (s, t, k * self.seen, &p.go.seats[p.me]));
            if let Some((s, t, k, seat)) = call {
                s.window(&mut under, seat, t, false, k);
            }
            // (only its eyes, over what's drawn there)
            let how = PixmapPaint { blend_mode: if call.is_some() { tiny_skia::BlendMode::Lighten } else { Default::default() }, ..Default::default() };
            under.draw_pixmap(edge, edge, screen.as_ref(), &how, Transform::identity(), None);
            if let Some((s, t, k, seat)) = call {
                s.window(&mut under, seat, t, true, k);
            }
            if solid > 0.0 {
                under.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint { opacity: ease(solid), ..Default::default() }, Transform::identity(), None);
            }
            *pm = under;
        }
        self.pm.as_ref()
    }
    /// Where it is, if it's a guest that's called in.
    pub fn guest(&self, now: u64) -> Guest {
        let Some((p, s)) = self.play.as_ref().and_then(|p| Some((p, p.stage.as_ref()?))) else { return Guest::Here };
        let Role::Guest(i) = s.role(p.me) else { return Guest::Here };
        match p.call(now) {
            Some((t, k)) => Guest::Comes(s.clone(), i, t, k),
            None if p.cut.is_some() || p.wait > 0 && p.home.is_some_and(|h| now >= h) => Guest::Gone,
            // (it hasn't been called yet, but nothing's to be seen of it)
            None if now < p.rings => Guest::Comes(s.clone(), i, T::coming(0.0), 0.0),
            None => Guest::Here,
        }
    }
    /// For the one that draws it: the bar under them all, with what's dropping into it, and where its top left corner is.
    pub fn bar(&self, me: &str, side: usize, now: u64) -> Option<(Pixmap, (i32, i32))> {
        let p = self.play.as_ref().filter(|p| p.go.host == me)?;
        let (out, k) = p.bar(now);
        if out <= 0.0 {
            return None;
        }
        let low = p.go.seats.iter().map(|s| s.cell.1).max()?;
        let many = p.go.seats.iter().map(|s| s.cell.0).max()? as usize + 1;
        let my = p.go.seats[p.me].clone();
        let q = side as f32 / 250.0;
        let mut pm = Pixmap::new((many * side) as u32, (super::bar_tall(many) * q).ceil() as u32)?;
        let (_, _, label, lab, col, num) = self.bar_now(now)?;
        let mut pen = Pen::new(&mut pm, q, 0.0, 0.0);
        super::bar(&mut pen, many, out, k, label, lab, col, num);
        if let (What::Ours(o), false) = (&p.what, p.go.fin) {
            pen.shift(0.0, -(low as f32 + 1.0) * 250.0);
            o.flying(&mut pen, p.el(now), &p.hist);
        }
        let s = side as i32;
        Some((pm, (my.at.0 - my.cell.0 * s, my.at.1 + (low + 1 - my.cell.1) * s)))
    }
}
impl Play {
    /// When they're all in their places, except for guests that have to be called.
    fn sets(&self) -> u64 {
        if self.stage.is_some() { self.rings } else { self.at }
    }
    /// How far the call is, while they come or go, and how solid what's drawn for it is.
    fn call(&self, now: u64) -> Option<(T, f32)> {
        self.stage.as_ref().filter(|_| now >= self.rings)?;
        let since = |t: u64| (now - t) as f32 / 1000.0 * self.go.speed;
        // (called off: it fades)
        let left = self.cut.map_or(1.0, |c| 1.0 - now.saturating_sub(c).min(300) as f32 / 300.0);
        match self.home.filter(|h| now >= *h) {
            _ if now < self.at => Some((T::coming(since(self.rings)), left)).filter(|c| c.1 > 0.0),
            Some(h) if self.wait > 0 && now < h + self.wait => Some((T::going(since(h) - EARLY), left)),
            _ => None,
        }
    }
    /// It has no part in it.
    fn watches(&self) -> bool {
        matches!(self.what, What::Watch(..)) && self.go.call.is_none_or(|c| !c.0.only || self.stage.is_none())
    }
    fn seat_mid(&self) -> (f32, f32) {
        let half = self.side as f32 / 2.0;
        (self.at_seat.0 as f32 + half, self.at_seat.1 as f32 + half)
    }
    /// Seconds since they were all in place (or since the new version was there), as it was filmed.
    fn el(&self, now: u64) -> f32 {
        (now as f64 - self.at as f64) as f32 / 1000.0 * self.go.speed
    }
    /// How long it is, when it doesn't have to wait.
    fn length(&self) -> f32 {
        match (&self.what, self.go.fin) {
            (What::Ours(o), true) => o.after(),
            (What::Ours(o), false) => o.done_at() + o.after(),
            (What::Theme(s, _), true) => s.len - s.rest,
            (What::Theme(s, _), false) => s.len,
            (What::Watch(long, _), _) => *long,
        }
    }
    /// A themed one's time, and how long it has been waiting.
    fn time(&self, now: u64) -> (f32, f32) {
        let el = self.el(now).max(0.0);
        match &self.what {
            What::Theme(s, _) if self.go.fin => (s.rest + el, 0.0),
            What::Theme(s, _) if self.go.real => story(el, &(s.gates)(self.go.seats.len()), s.rest, &self.hist),
            _ => (el, 0.0),
        }
    }
    fn waiting(&self, now: u64) -> bool {
        self.time(now).1 > 0.5
    }
    /// How solid it is: it comes up over the face, and gives way to it again.
    fn solid(&self, now: u64) -> f32 {
        if let What::Watch(..) = self.what {
            return 0.0;
        }
        ph(self.el(now), 0.0, TURN).min(self.home.map_or(1.0, |h| 1.0 - ph(now as f32 - h as f32, 0.0, TURN * 1000.0)))
    }
    fn bar(&self, now: u64) -> (f32, f32) {
        let el = self.el(now);
        if el < 0.0 {
            return (0.0, 0.0);
        }
        // (called off: it goes in as they part)
        let over = self.home.map_or(1.0, |h| 1.0 - ph(now as f32 - h as f32, 0.0, TURN * 1000.0));
        let (out, k) = match &self.what {
            What::Watch(..) => (0.0, 0.0),
            What::Ours(o) => o.bar(el, &self.hist, self.go.fin.then_some(el)),
            What::Theme(s, _) => {
                let t = self.time(now).0;
                // (after the new version has started it comes back out, full)
                let out = s.bar_out(t).min(if self.go.fin { ease(el / 0.45) } else { 1.0 });
                (out, if self.go.fin { 1.0 } else if self.go.real { self.hist.smooth(el) } else { (s.script)(t, self.go.seats.len()) })
            }
        };
        (if self.go.to.is_empty() { 0.0 } else { out * over }, k)
    }
    fn paint(&mut self, pm: &mut Pixmap, now: u64) {
        let el = self.el(now).max(0.0);
        let (t, held) = self.time(now);
        let k = self.bar(now).1;
        match &mut self.what {
            What::Watch(..) => {}
            What::Ours(o) => {
                let fin = if self.go.fin { Some(el) } else { (!self.go.real).then(|| el - o.done_at()).filter(|u| *u >= -0.3) };
                o.paint(pm, el, &self.hist, fin);
            }
            What::Theme(s, who) => s.paint(pm, &At { t, c: el, k, held, real: self.go.real, who, i: self.me, from: &self.go.from, to: &self.go.to }),
        }
    }
    /// What's to be heard now, each once.
    fn sounds(&mut self, now: u64) -> Vec<Sound> {
        let el = self.el(now);
        let mut l = vec![];
        if let Some((t, _)) = self.call(now).filter(|_| self.cut.is_none()) {
            let out = t.o > -50.0;
            if !std::mem::replace(&mut self.rang[out as usize], true) {
                l.push(Sound::Call(out));
            }
        }
        // (over, or called off)
        if el < 0.0 || self.heard == usize::MAX || self.home.is_some_and(|h| now >= h) {
            return l;
        }
        match &self.what {
            What::Watch(..) => {}
            What::Theme(s, _) => {
                let n = self.go.n - OWN;
                let gates = (s.gates)(self.go.seats.len());
                let last = gates.len() as u8 + 1;
                if self.go.fin || !self.go.real {
                    if self.heard == 0 {
                        self.heard = 1;
                        l.push(Sound::Part(n, if self.go.fin { last } else { super::WHOLE }));
                    }
                } else {
                    // (the stretch it's on now, once it's through the gate before that)
                    let (t, held) = self.time(now);
                    let on = gates.iter().filter(|g| t > g.1 || t == g.1 && held == 0.0).count();
                    if held == 0.0 && on >= self.heard {
                        self.heard = on + 1;
                        l.push(Sound::Part(n, on as u8));
                    }
                }
            }
            What::Ours(o) => {
                let done = if self.go.fin { Some(0.0) } else { (!self.go.real).then(|| o.done_at()) };
                if done.is_some_and(|d| el >= d - 0.05) {
                    if !std::mem::replace(&mut self.shook, true) {
                        l.push(Sound::Done(self.go.n + 1));
                    }
                } else if self.go.n == LEVEL_UP {
                    if let Some((_, note)) = o.note(&self.hist, self.heard, el).filter(|x| x.0 <= el + 0.1) {
                        self.heard += 1;
                        l.push(Sound::Coming(note));
                    }
                } else {
                    use crate::face::fanfare::{BURST, ROCK};
                    let steps = o.steps(&self.hist);
                    // (if several come at once, they make one sound)
                    let on = steps.iter().filter(|t| **t <= el).count();
                    if on > self.heard {
                        self.heard = on;
                        l.push(Sound::Coming(if self.go.n == POWER_UP { BURST } else { ROCK } + on as u8 - 1));
                    }
                }
            }
        }
        l
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grp::update::gather::{BUILT, Here, Plan, name};
    use crate::grp::update::guests::{Guests, Style};
    use crate::grp::update::tests::crew;

    const CLOCK: i64 = 1_798_000_000_000;
    /// Some windows on one desktop, each with a clock of its own, told the same things a moment apart.
    struct Desk {
        on: Vec<Upd>,
        homes: Vec<Home>,
        who: Vec<Who>,
        /// where each one's middle is, and what's in it
        at: Vec<(f32, f32)>,
        now: u64,
        post: Vec<(u64, usize, Told)>,
        used: Vec<bool>,
        heard: Vec<(u64, Sound)>,
        guests: Guests,
        ground: Ground,
    }
    const HOW: Style = Style { dpi: 96, lined: true, bright: 100 };
    const GROUND: Ground = Ground { tray: (1700.0, 1060.0), area: (0, 0, 1920, 1040) };
    fn id(i: usize) -> String {
        format!("desk{i}")
    }
    fn guests(p: &Plan) -> usize {
        p.seats.iter().filter(|s| gather::is_guest(&s.id)).count()
    }
    /// A face at that moment, the way these pictures draw one.
    fn rests(p: Option<Pose>) -> crate::grp::update::pen::Eye2 {
        let p = p.unwrap_or(STILL);
        crate::grp::update::pen::Eye2 { x: (p.x + p.look.0 * 60.0) * 0.52, y: (p.y + p.look.1 * 50.0) * 0.52, open: p.open[0], joy: p.happy, size: p.size, roll: p.tilt.to_radians(), ..crate::grp::update::pen::REST }
    }
    /// Some that are there, and guests that join on to them.
    fn called(here: usize, many: usize, at: (i32, i32), side: i32, n: u8) -> (Desk, Plan) {
        let d = Desk::new(&(0..here as i32).map(|i| (at.0 + i * side, at.1)).collect::<Vec<_>>(), side);
        let p = gather::join_on(n, &d.here(200), &(0..here as i32).map(|i| (i, 0)).collect::<Vec<_>>(), 0, many, false).unwrap();
        (d, p)
    }
    impl Desk {
        fn new(at: &[(i32, i32)], side: i32) -> Desk {
            let homes: Vec<Home> = at.iter().map(|a| Home { at: *a, side }).collect();
            let mid = |h: &Home| (h.at.0 as f32 + side as f32 / 2.0, h.at.1 as f32 + side as f32 / 2.0);
            Desk { on: at.iter().map(|_| Upd { speed: 1.0, ..Default::default() }).collect(), at: homes.iter().map(mid).collect(), homes, who: crew(at.len(), 2), now: 0, post: vec![], used: vec![false; at.len()], heard: vec![], guests: Guests::default(), ground: GROUND }
        }
        fn here(&self, size: u16) -> Vec<Here> {
            self.homes.iter().enumerate().map(|(i, h)| Here { id: id(i), at: h.at, side: h.side, size, dpi: 96, area: (0, 0, 1920, 1040), free: true, may: true, boxed: false }).collect()
        }
        fn say(&mut self, t: Told) {
            for i in 0..self.on.len() {
                self.post.push((self.now + 5 + 11 * i as u64, i, t.clone()));
            }
        }
        fn go(&self, n: u8, p: &Plan, real: bool, fin: bool) -> Told {
            let start = CLOCK + self.now as i64 + 200;
            let at = start + if p.moves && !fin { GOES as i64 + 350 } else { 100 };
            Told::Go(Go { real_ones: false, n, real, fin, seats: p.seats.clone(), size: p.size, side: p.side, way: p.way, start, at, from: "0.10.1".into(), to: "0.10.2".into(), host: id(0), speed: 1.0, aside: p.aside.clone(), little: p.little, boxed: p.boxed.is_some(), call: None })
        }
        /// The same with its guests called in.
        fn ring(&self, n: u8, p: &Plan, ring: Ring) -> Told {
            let Told::Go(mut g) = self.go(n, p, false, false) else { unreachable!() };
            let at = g.start + if p.moves { GOES as i64 + 350 } else { 100 };
            (g.call, g.at) = (Some((ring, at)), at + (super::super::calls::lasts(ring, guests(p)).0 * 1000.0) as i64);
            Told::Go(g)
        }
        fn step(&mut self) {
            self.now += 16;
            for i in 0..self.on.len() {
                let own = 5000 + i as u64 * 7777;
                let mut mail = vec![];
                let now = self.now;
                self.post.retain(|p| if p.0 <= now && p.1 == i { mail.push(p.2.clone()); false } else { true });
                let side = self.homes[i].side;
                let here = Home { at: ((self.at[i].0 - side as f32 / 2.0).round() as i32, (self.at[i].1 - side as f32 / 2.0).round() as i32), side };
                let who = self.who.clone();
                self.on[i].ground = self.ground;
                if i == 0 {
                    self.guests.hear(&mail, &id(0), &|n| who[n[4..].parse::<usize>().unwrap()].clone(), self.ground, 1.0, self.now + own, CLOCK + self.now as i64);
                }
                self.on[i].hear(mail, &id(i), &|n| who[n[4..].parse::<usize>().unwrap()].clone(), &|_| None, here, self.now + own, CLOCK + self.now as i64);
                let h = self.homes[i];
                self.at[i] = self.on[i].tick(&id(i), self.used[i], self.now + own).unwrap_or((h.at.0 as f32 + side as f32 / 2.0, h.at.1 as f32 + side as f32 / 2.0));
                let s = std::mem::take(&mut self.on[i].sounds);
                self.heard.extend(s.into_iter().map(|s| (now, s)));
            }
        }
        fn run(&mut self, secs: f32) {
            (0..(secs * 62.5) as u32).for_each(|_| self.step());
        }
        /// The whole of it, as it is on the desktop.
        fn picture(&mut self, area: (i32, i32, i32, i32), size: usize) -> Pixmap {
            let mut pm = Pixmap::new((area.2 - area.0) as u32, (area.3 - area.1) as u32).unwrap();
            pm.fill(tiny_skia::Color::from_rgba8(60, 70, 90, 255));
            for i in 0..self.on.len() {
                let now = self.now + 5000 + i as u64 * 7777;
                let mut face = Pixmap::new(size as u32, size as u32).unwrap();
                face.fill(tiny_skia::Color::BLACK);
                Pen::new(&mut face, size as f32 / 250.0, 0.0, 0.0).eyes(&self.who[i].look, &rests(self.on[i].pose(now)));
                let win = if self.on[i].covers(now) { self.on[i].picture(size, &face, now).unwrap().clone() } else { face };
                let at = ((self.at[i].0 - size as f32 / 2.0).round() as i32 - area.0, (self.at[i].1 - size as f32 / 2.0).round() as i32 - area.1);
                // (those that stand by are smaller)
                let k = self.on[i].size().map_or(1.0, |s| s as f32 / self.on[i].play.as_ref().map_or(200, |p| p.go.size) as f32);
                let edge = size as f32 * (1.0 - k) / 2.0;
                pm.draw_pixmap(0, 0, win.as_ref(), &Default::default(), Transform::from_row(k, 0.0, 0.0, k, at.0 as f32 + edge, at.1 as f32 + edge), None);
                if let Some((b, p)) = self.on[i].bar(&id(i), size, now) {
                    pm.draw_pixmap(p.0 - area.0, p.1 - area.1, b.as_ref(), &Default::default(), Default::default(), None);
                }
            }
            self.guests.tick(HOW, self.now + 5000);
            if let Some((g, at)) = self.guests.air() {
                pm.draw_pixmap(at.0 - area.0, at.1 - area.1, g.as_ref(), &Default::default(), Default::default(), None);
            }
            for (_, pic, at) in self.guests.windows(self.now + 5000) {
                let Some(pic) = pic else { continue };
                let mut g = Pixmap::new(pic.w as u32, pic.h as u32).unwrap();
                g.data_mut().chunks_exact_mut(4).zip(&pic.px).for_each(|(o, c)| o.copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8]));
                pm.draw_pixmap(at.0 - area.0, at.1 - area.1, g.as_ref(), &Default::default(), Default::default(), None);
            }
            pm
        }
    }

    impl Desk {
        /// Where each window's corner is.
        fn corners(&self) -> Vec<(i32, i32)> {
            self.at.iter().zip(&self.homes).map(|(a, h)| ((a.0 - h.side as f32 / 2.0).round() as i32, (a.1 - h.side as f32 / 2.0).round() as i32)).collect()
        }
        fn all_home(&self) -> bool {
            self.on.iter().all(|o| !o.on()) && self.corners() == self.homes.iter().map(|h| h.at).collect::<Vec<_>>()
        }
        fn all_there(&self, p: &Plan) -> bool {
            let at = self.corners();
            p.seats.iter().all(|s| (0..at.len()).any(|i| id(i) == s.id && at[i] == s.at))
        }
        fn pct(&mut self, p: u8) {
            self.say(Told::Pct(p, CLOCK + self.now as i64 + 200));
        }
        fn call_off(&mut self) {
            self.say(Told::Home(CLOCK + self.now as i64 + 80));
        }
    }
    const APART: [(i32, i32); 4] = [(60, 90), (900, 40), (1500, 600), (300, 700)];
    fn apart(n: u8, many: usize) -> (Desk, Plan) {
        let d = Desk::new(&APART[..many], crate::skin::measures(200, 96, true).0);
        let p = gather::gather(n, &d.here(200), 0).unwrap();
        (d, p)
    }
    /// The numbers of them it's tried with: the fewest it takes, and one on its own if it can be played so.
    fn all() -> Vec<(u8, usize)> {
        BUILT.iter().flat_map(|n| [few(*n)].into_iter().chain(gather::suits(*n, 1).then_some(1)).map(move |m| (*n, m))).collect()
    }
    fn few(n: u8) -> usize {
        (2..=4).find(|m| gather::suits(n, *m)).unwrap()
    }

    /// Films of them, 30 pictures a second, as raw pictures one after the other: `UPDFILM=folder`, and `UPDONE`, `UPDWHO` and
    /// `UPDPLAIN` as for the pictures. They come from all over the desktop, and go home again. What's heard of a themed one goes
    /// beside it (16 kHz, with the silence before it).
    #[test]
    fn upd_films() {
        use std::io::Write;
        let Ok(dir) = std::env::var("UPDFILM") else { return };
        let get = |k: &str| std::env::var(k).ok();
        for n in BUILT.iter().copied().filter(|n| get("UPDONE").is_none_or(|o| o == n.to_string())) {
            let many = get("UPDWHO").and_then(|w| w.parse().ok()).unwrap_or(4);
            let size = if many > 4 { 160 } else { 200 };
            let side = crate::skin::measures(size, 96, true).0;
            let (wide, high) = if many == 1 { (side + 40, side + 80) } else if many > 4 { (1600, 720) } else { (1280, 720) };
            let from = if many == 1 { vec![(20, 20)] } else { [(40, 60), (560, 20), (980, 330), (260, 450), (720, 480), (1330, 60), (1380, 500), (300, 180)][..many].to_vec() };
            let mut d = Desk::new(&from, side);
            let p = gather::gather(n, &d.here(size).into_iter().map(|h| Here { area: (0, 0, wide, high), ..h }).collect::<Vec<_>>(), 0).unwrap();
            let mut go = d.go(n, &p, false, false);
            if let (Told::Go(g), true) = (&mut go, get("UPDPLAIN").is_some()) {
                (g.from, g.to) = Default::default();
            }
            d.say(go);
            let mut out = std::io::BufWriter::new(std::fs::File::create(format!("{dir}/{n}-{many}-{wide}x{high}.film")).unwrap());
            let mut heard = false;
            for i in 0..((lasts(n, many, false) + 5.0) * 62.5) as u32 {
                d.step();
                if !heard && let Some(Sound::Part(k, part)) = d.heard.first().map(|h| h.1) {
                    heard = true;
                    let mut pcm = vec![0u8; i as usize * 256 * 2];
                    pcm.extend(crate::grp::update::sound(k, part, many, 1.0).iter().flat_map(|s| s.to_le_bytes()));
                    std::fs::write(format!("{dir}/{n}-{many}.pcm"), pcm).unwrap();
                }
                if i % 2 == 0 {
                    out.write_all(d.picture((0, 0, wide, high), side as usize).data()).unwrap();
                }
            }
        }
    }
    /// Shown only for fun or on the page: they go there, play it once with each sound once, and go home by themselves.
    #[test]
    fn upd_shown_and_home() {
        for (n, many) in all() {
            for plain in [false, true] {
                let (mut d, p) = apart(n, many);
                let mut go = d.go(n, &p, false, false);
                if let (Told::Go(g), true) = (&mut go, plain) {
                    (g.from, g.to) = Default::default();
                }
                d.say(go);
                d.run(2.6);
                assert!(d.all_there(&p) && d.on.iter().all(|o| o.on() && o.shown()), "{n}");
                let mut bar = false;
                for _ in 0..(lasts(n, many, false) * 62.5) as u32 {
                    d.step();
                    bar |= d.on[0].bar(&id(0), 24, d.now + 5000).is_some();
                    assert!(d.on.iter().skip(1).all(|o| o.bar(&id(1), 24, d.now + 5000 + 7777).is_none()), "only one of them draws it");
                }
                assert_eq!(bar, !plain, "{n}");
                d.run(3.5);
                assert!(d.all_home(), "{n}");
                // (what's only for fun says what could be heard, too: it's for the settings whether it is)
                if n >= OWN {
                    assert_eq!(d.heard.iter().map(|h| h.1).collect::<Vec<_>>(), [Sound::Part(n - OWN, crate::grp::update::WHOLE)]);
                } else {
                    assert_eq!(d.heard.iter().filter(|h| h.1 == Sound::Done(n + 1)).count(), 1, "{n}");
                }
            }
        }
    }
    /// A real one: slowly, or with all of it at once. They stay till the app closes; each stretch is heard once and in turn.
    #[test]
    fn upd_real() {
        for (n, many) in all() {
            for secs in [3, 45] {
                let (mut d, p) = apart(n, many);
                d.say(d.go(n, &p, true, false));
                for s in 0..secs {
                    d.run(1.0);
                    d.pct((s * 100 / secs) as u8);
                }
                d.pct(100);
                d.run(25.0);
                assert!(d.all_there(&p) && d.on.iter().all(|o| !o.shown()), "{n}: it waits for the new version");
                let l: Vec<Sound> = d.heard.iter().map(|h| h.1).collect();
                assert!(!l.is_empty() && !l.iter().any(|s| matches!(s, Sound::Done(_))), "{n} {l:?}");
                if n >= OWN {
                    let parts: Vec<u8> = l.iter().map(|s| if let Sound::Part(_, p) = s { *p } else { panic!() }).collect();
                    assert_eq!(parts, (0..=(scene(n - OWN, many).unwrap().gates)(many).len() as u8).collect::<Vec<_>>(), "{n}");
                }
            }
        }
    }
    /// It couldn't be built, or somebody clicked, at any moment: they all go home, and nothing more is heard.
    #[test]
    fn upd_called_off() {
        for (n, when) in [(0, 0.1), (3, 0.9), (1, 2.0), (4, 6.0), (10, 14.0)] {
            let (mut d, p) = apart(n, 4);
            d.say(d.go(n, &p, true, false));
            d.run(when);
            d.pct(40);
            d.run(0.3);
            d.call_off();
            d.run(0.2);
            let (heard, on_the_way) = (d.heard.len(), when < 1.8);
            d.run(4.5);
            assert!(d.all_home(), "{n} after {when} s");
            assert!(d.heard.len() == heard || on_the_way, "{n}");
        }
        // the one that was clicked is home at once, and says so
        let (mut d, p) = apart(3, 4);
        d.say(d.go(3, &p, true, false));
        d.run(3.0);
        assert_eq!(d.on[2].stop(), Some(d.homes[2]));
        assert!(d.on[2].off && !d.on[2].on());
        assert_eq!(d.on[2].stop(), None);
        // while something else is in the window, only that is seen
        d.used[1] = true;
        d.run(0.5);
        assert!(d.on[1].aside() && !d.on[1].covers(d.now + 5000 + 7777) && !d.on[0].aside());
    }
    /// The bridge has gone without a word: they don't wait for ever.
    #[test]
    fn upd_bridge_lost() {
        let (mut d, p) = apart(8, 4);
        d.say(d.go(8, &p, true, false));
        d.run(5.0);
        d.pct(20);
        d.run(38.0);
        assert!(d.all_there(&p) && d.on.iter().all(|o| !o.off));
        d.run(8.0);
        assert!(d.all_home() && d.on.iter().all(|o| o.off), "and the bridge is told, so that it can show it another way");
    }
    /// There are five in the group and four in it: the fifth stays put, till the others are back.
    #[test]
    fn upd_left_out() {
        let of = |o: &Upd, d: &Desk| o.left_out(d.now + 5000);
        for real in [true, false] {
            let (mut d, p) = apart(3, 4);
            let mut fifth = Upd { speed: 1.0, ..Default::default() };
            let say = |o: &mut Upd, d: &Desk, t: Told| { o.hear(vec![t], "desk9", &|_| d.who[0].clone(), &|_| None, d.homes[0], d.now + 5000, CLOCK + d.now as i64); };
            let go = d.go(3, &p, real, false);
            say(&mut fifth, &d, go.clone());
            d.say(go);
            for s in 0..if real { 60 } else { 13 } {
                d.run(1.0);
                assert!(of(&fifth, &d) && !fifth.on(), "{s}");
                if real {
                    let t = Told::Pct(s + 1, CLOCK + d.now as i64 + 200);
                    say(&mut fifth, &d, t);
                    d.pct(s + 1);
                }
            }
            if real {
                say(&mut fifth, &d, Told::Home(CLOCK + d.now as i64 + 80));
                d.call_off();
            }
            while !d.all_home() {
                assert!(of(&fifth, &d));
                d.run(0.1);
            }
            d.run(1.5);
            assert!(!of(&fifth, &d));
        }
    }
    /// Two with two guests, and five of which three take part: what the settings say, from start to end. `UPDTAKE=folder`
    /// saves pictures.
    #[test]
    fn upd_guests_and_those_who_watch() {
        let side = crate::skin::measures(200, 96, true).0;
        let dir = std::env::var("UPDTAKE").ok();
        for (here, many) in [(2, 4), (1, 4), (5, 3), (8, 2)] {
            let mut d = Desk::new(&(0..here).map(|i| (60 + i * side, 400)).collect::<Vec<_>>(), side);
            let l = d.here(200);
            let p = if many > here {
                gather::join_on(3, &l, &(0..here).map(|i| (i, 0)).collect::<Vec<_>>(), 0, many as usize, true).unwrap()
            } else {
                let mut p = gather::gather(3, &l[..many as usize], 0).unwrap();
                assert!(gather::stand_by(&mut p, &l[0], &(many..here).map(|i| id(i as usize)).collect::<Vec<_>>()));
                p
            };
            let guests = (many - here).max(0) as usize;
            assert_eq!((p.seats.len(), p.seats.iter().filter(|s| gather::is_guest(&s.id)).count(), p.aside.len()), (many as usize, guests, (here - many).max(0) as usize));
            d.say(d.go(3, &p, false, false));
            let (mut most, mut small) = (0, 999);
            let mut sheets = vec![];
            for i in 0..=((lasts(3, many as usize, false) + 6.0) * 62.5) as u32 {
                d.step();
                if i % 4 == 0 {
                    d.guests.tick(HOW, d.now + 5000);
                    most = most.max(d.guests.windows(d.now + 5000).len());
                }
                small = small.min(d.on.iter().filter_map(|o| o.size()).min().unwrap_or(999));
                if dir.is_some() && [40, 70, 130, 400, 760, 900, 950, 990].contains(&i) {
                    sheets.push(d.picture((0, 200, 1920, 1080), side as usize));
                }
            }
            assert_eq!(most, guests);
            assert!((small < 200) == (here > many), "{small}");
            assert!(d.all_home() && d.guests.is_empty(), "everyone is back, and the guests are gone");
            if let Some(dir) = &dir {
                let mut sheet = Pixmap::new(1920, 440 * 4).unwrap();
                for (i, s) in sheets.iter().enumerate() {
                    sheet.draw_pixmap(0, 0, s.as_ref(), &Default::default(), Transform::from_row(0.5, 0.0, 0.0, 0.5, (i % 2) as f32 * 960.0, (i / 2) as f32 * 440.0), None);
                }
                std::fs::write(format!("{dir}/take-{here}-{many}-{}x{}.rgba", sheet.width(), sheet.height()), sheet.data()).unwrap();
            }
        }
    }
    /// Every call, for one to seven guests on either side: they come, they're all in their places when it begins, and they're
    /// all gone after it. Called off on the way, they're gone at once.
    #[test]
    fn upd_calls() {
        let side = crate::skin::measures(200, 96, true).0;
        for (here, many) in [(1, 2), (1, 8), (2, 4), (2, 3), (4, 7), (7, 8)] {
            for (n, right) in (0..10u8).flat_map(|n| [(n, true), (n, false)]) {
                let x = if right { 40 } else { 1920 - 40 - here as i32 * side };
                let ring = Ring { n, other: right, only: n % 2 == 0 };
                let (mut d, mut p) = called(here, many, (x, 500), side, LEVEL_UP);
                p.moves = false;
                let Told::Go(g) = d.ring(LEVEL_UP, &p, ring) else { unreachable!() };
                let s = Stage::new(ring, &g.seats, side, GROUND, vec![]).unwrap();
                for i in 0..many - here {
                    let (a, b) = (s.spot(i, T::coming(s.comes())).unwrap(), s.spot(i, T::going(-EARLY)).unwrap());
                    for (a, b) in [(a.x, b.x), (a.y, b.y), (a.size, 1.0), (a.lean, 0.0), (b.lean, 0.0)] {
                        assert!((a - b).abs() < 0.6, "{n} {i} of {}: {a} {b}", many - here);
                    }
                    // (no leaps on the way)
                    for (from, to, way) in [(0.0, s.comes(), T::coming as fn(f32) -> T), (-EARLY, s.goes(), T::going)] {
                        let l: Vec<_> = (0..((to - from) * 60.0) as i32).map(|k| s.spot(i, way(from + k as f32 / 60.0))).collect();
                        for w in l.windows(2) {
                            if let [Some(a), Some(b)] = w {
                                assert!((a.x - b.x).hypot(a.y - b.y) < 170.0 && (a.size - b.size).abs() < 0.12 && (a.lean - b.lean).abs() < 0.12, "{n} {i} of {}: {a:?} {b:?}", many - here);
                            }
                        }
                    }
                    assert!(s.spot(i, T::coming(0.2)).is_none() && s.spot(i, T::going(s.goes())).is_none(), "{n} {i}");
                }
                if many - here > 2 && n != 3 {
                    continue; // (the rest of it is the same for all of them)
                }
                d.say(Told::Go(g.clone()));
                d.run(0.5 + s.comes() / 2.0);
                d.guests.tick(HOW, d.now + 5000);
                assert!(d.guests.air().is_some() && d.guests.windows(d.now + 5000).is_empty());
                assert!(d.on[0].covers(d.now + 5000) && d.on[0].pose(d.now + 5000).is_some());
                d.run(s.comes() / 2.0 + 0.3);
                d.guests.tick(HOW, d.now + 5000);
                assert!(d.guests.air().is_none() && d.guests.windows(d.now + 5000).len() == many - here, "{n}");
                d.run(if ring.only { ONLY } else { lasts(LEVEL_UP, many, false) } + s.goes() + 3.0);
                d.guests.tick(HOW, d.now + 5000);
                assert!(d.all_home() && d.guests.is_empty() && d.guests.air().is_none(), "{n}");
                let calls: Vec<_> = d.heard.iter().filter_map(|h| if let Sound::Call(o) = h.1 { Some(o) } else { None }).collect();
                assert_eq!(calls, [false, true]);
                // called off half way
                let (mut d, _) = called(here, many, (x, 500), side, LEVEL_UP);
                d.say(Told::Go(g));
                d.run(3.0);
                d.call_off();
                d.run(0.9);
                d.guests.tick(HOW, d.now + 5000);
                assert!(d.guests.is_empty() && d.guests.air().is_none(), "{n}");
                d.run(2.5);
                assert!(d.all_home() && d.heard.len() == 1, "{n}");
                // and on the way home
                let (mut d, p) = called(here, many, (x, 500), side, LEVEL_UP);
                let go = d.ring(LEVEL_UP, &p, Ring { only: true, ..ring });
                let Told::Go(g) = &go else { unreachable!() };
                let home = (g.at - CLOCK) as f32 / 1000.0 + ONLY + EARLY;
                d.say(go);
                d.run(home + 0.6);
                d.guests.tick(HOW, d.now + 5000);
                assert!(d.guests.air().is_some(), "{n}");
                d.call_off();
                d.run(0.6);
                d.guests.tick(HOW, d.now + 5000);
                assert!(d.guests.is_empty() && d.guests.air().is_none(), "{n}");
                d.run(2.5);
                assert!(d.all_home(), "{n}");
            }
        }
    }
    /// Pictures of the calls as they were filmed, 1280 x 720: `CALLS=folder`, `CALLONE=its number`, `CALLWHO=here:many`,
    /// `CALLAT=seconds,...` (from 6.5 on, it's the way home), `CALLOTHER=1`, `CALLBIG=n` a layout, `CALLLEFT=1`.
    #[test]
    fn upd_call_shots() {
        let Ok(dir) = std::env::var("CALLS") else { return };
        let get = |k: &str| std::env::var(k).ok();
        let who = get("CALLWHO").unwrap_or("2:4".into());
        let (here, many) = who.split_once(':').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap();
        let (side, left) = (if many > 4 { 124 } else { 230 }, get("CALLLEFT").is_some());
        for n in (0..10u8).filter(|n| get("CALLONE").is_none_or(|o| o == n.to_string())) {
            let ring = Ring { n, other: get("CALLOTHER").is_some(), only: true };
            let times: Vec<f32> = get("CALLAT").unwrap_or("1.2,2,2.6,3.2,3.8,4.4,7,7.6,8.2".into()).split(',').map(|t| t.parse().unwrap()).collect();
            let mut sheet = Pixmap::new(1280 * 3 / 2, 360 * times.len().div_ceil(3) as u32).unwrap();
            let ground = Ground { tray: (if left { 118.0 } else { 1162.0 }, 642.0), area: (0, 0, 1280, 621) };
            let (mut d, mut p) = called(here, many, (if left { 1100 - here as i32 * side } else { 180 }, 246), side, get("CALLBIG").map_or(LEVEL_UP, |n| n.parse().unwrap()));
            (d.ground, p.moves, p.size) = (ground, false, if side == 230 { 211 } else { 114 });
            let go = d.ring(LEVEL_UP, &p, ring);
            let Told::Go(g) = &go else { unreachable!() };
            let (begin, home) = ((g.call.unwrap().1 - CLOCK) as f32 / 1000.0, (g.at - CLOCK) as f32 / 1000.0 + ONLY + EARLY);
            d.say(go);
            for (i, t) in times.iter().enumerate() {
                let to = if *t < 6.2 { begin + t } else { home + t - 6.5 };
                while (d.now as f32) < to * 1000.0 {
                    d.step();
                }
                let pm = d.picture((0, 0, 1280, 720), side as usize);
                let at = Transform::from_row(0.5, 0.0, 0.0, 0.5, (i % 3) as f32 * 640.0, (i / 3) as f32 * 360.0);
                sheet.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, at, None);
            }
            std::fs::write(format!("{dir}/call-{n}{}-{here}-{many}-{}x{}.rgba", if ring.other { "b" } else { "" }, sheet.width(), sheet.height()), sheet.data()).unwrap();
        }
    }
    /// How long a call's pictures take, and how big they are: SPEED=1
    #[test]
    fn upd_call_speed() {
        if std::env::var("SPEED").is_err() {
            return;
        }
        for (here, many, side) in [(1, 3, 218), (2, 8, 124)] {
            for n in 0..10u8 {
                let (mut d, p) = called(here, many, (300, 500), side, LEVEL_UP);
                let go = d.ring(LEVEL_UP, &p, Ring { n, other: true, only: true });
                d.say(go);
                let (mut ms, mut big) = (vec![], 0);
                while d.now < 13_000 {
                    d.run(0.1);
                    let t = std::time::Instant::now();
                    d.guests.tick(HOW, d.now + 5000);
                    let took = t.elapsed().as_secs_f32() * 1000.0;
                    if let Some((a, _)) = d.guests.air() {
                        ms.push(took);
                        big = big.max(a.width() * a.height() / 1000);
                    }
                }
                ms.sort_by(f32::total_cmp);
                println!("{here}:{many} call {n}: usually {:.1} ms, at most {:.1}, up to {big} thousand pixels", ms[ms.len() / 2], ms[ms.len() - 1]);
            }
        }
    }
    /// The app has closed and started again: each opens where it was, waits, plays the end with the others and goes home;
    /// or if that never comes, goes home without it.
    #[test]
    fn upd_after_the_restart() {
        for (n, many) in all() {
            for comes in [true, false] {
                let (mut d, p) = apart(n, many);
                for i in 0..d.on.len() {
                    let s = p.seats.iter().find(|s| s.id == id(i)).unwrap();
                    d.on[i] = Upd::waits(s.at, (p.size, p.side), d.homes[i], 5000 + i as u64 * 7777);
                }
                d.run(4.0);
                assert!(d.all_there(&p) && d.on.iter().all(|o| !o.covers(u64::MAX / 2)));
                if comes {
                    d.say(d.go(n, &p, true, true));
                    d.run(1.0);
                    assert!(d.all_there(&p), "{n}");
                    d.run(lasts(n, many, true) + 3.5);
                    assert_eq!(d.heard.len(), 1, "{n} {:?}", d.heard);
                } else {
                    d.run(41.0);
                    assert!(d.heard.is_empty());
                }
                assert!(d.all_home(), "{n} {comes}");
            }
        }
    }

    /// Pictures of each as it's played: `UPDSHOTS=folder`, `UPDONE=its number`, `UPDAT=seconds,...`, `UPDFROM=x:y,...` where
    /// they start (else in place already), `UPDREAL=1` as in an update of a minute, `UPDPLAIN=1` as when there's no update.
    #[test]
    fn upd_play_shots() {
        let Ok(dir) = std::env::var("UPDSHOTS") else { return };
        let get = |k: &str| std::env::var(k).ok();
        for n in BUILT.iter().copied().filter(|n| get("UPDONE").is_none_or(|o| o == n.to_string())) {
            let many = get("UPDWHO").and_then(|w| w.parse().ok()).unwrap_or(4);
            if !gather::suits(n, many) {
                continue;
            }
            let side = crate::skin::measures(200, 96, true).0;
            let from: Vec<(i32, i32)> = get("UPDFROM").map(|l| l.split(',').map(|p| { let (x, y) = p.split_once(':').unwrap(); (x.parse().unwrap(), y.parse().unwrap()) }).collect()).unwrap_or_else(|| (0..many as i32).map(|i| (400 + i * side, 400)).collect());
            let mut d = Desk::new(&from, side);
            let mut p = gather::gather(n, &d.here(200), 0).unwrap();
            if get("UPDFROM").is_none() {
                // (in place already)
                d.homes = (0..many).map(|i| Home { at: p.seats.iter().find(|s| s.id == id(i)).unwrap().at, side }).collect();
                p = gather::gather(n, &d.here(200), 0).unwrap();
            }
            let real = get("UPDREAL").is_some();
            let mut go = d.go(n, &p, real, false);
            if let (Told::Go(g), Some(_)) = (&mut go, get("UPDPLAIN")) {
                (g.from, g.to) = Default::default();
            }
            d.say(go);
            let times: Vec<f32> = get("UPDAT").map(|l| l.split(',').map(|t| t.parse().unwrap()).collect()).unwrap_or_else(|| (0..12).map(|i| 0.5 + i as f32 * 1.5).collect());
            let all = p.seats.iter().map(|s| s.at).chain(d.homes.iter().map(|h| h.at));
            let (mut l, mut t, mut r, mut b) = (9999, 9999, 0, 0);
            for a in all {
                (l, t, r, b) = (l.min(a.0), t.min(a.1), r.max(a.0 + side), b.max(a.1 + side + 60));
            }
            let mut sheets = vec![];
            for i in 0..=(times.last().unwrap() * 62.5) as u32 {
                let was = d.now as f32 / 1000.0;
                d.step();
                if real && i % 62 == 0 {
                    d.say(Told::Pct((i as f32 / 62.0 * 100.0 / 60.0) as u8, CLOCK + d.now as i64 + 200));
                }
                if times.iter().any(|t| *t > was && *t <= d.now as f32 / 1000.0) {
                    sheets.push(d.picture((l - 4, t - 4, r + 4, b), side as usize));
                } else if i % 2 == 0 {
                    // (their faces go on in between)
                    for (i, o) in d.on.iter_mut().enumerate() {
                        let now = d.now + 5000 + i as u64 * 7777;
                        if o.covers(now) {
                            o.picture(24, &Pixmap::new(20, 20).unwrap(), now);
                        }
                    }
                }
            }
            let (w, h) = (sheets[0].width(), sheets[0].height());
            let across = if w > h { 2 } else { 4 };
            let rows = sheets.len().div_ceil(across) as u32;
            let mut sheet = Pixmap::new(w * across as u32, h * rows).unwrap();
            for (i, s) in sheets.iter().enumerate() {
                sheet.draw_pixmap((i % across) as i32 * w as i32, (i / across) as i32 * h as i32, s.as_ref(), &Default::default(), Default::default(), None);
            }
            std::fs::write(format!("{dir}/{n}-{many}-{}x{}.rgba", sheet.width(), sheet.height()), sheet.data()).unwrap();
            let _ = name(n);
        }
    }
}
