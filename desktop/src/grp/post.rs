//! Message Animations that joined Companions do together: each draws its own window's part of one big picture, and the one
//! with their box has the card. It tells the rest through the bridge when it begins (`Live` does the same for the games).

use super::{ease, keys, mix, ph, sm};
use crate::acts::bump;
use crate::face::fanfare::POST_JOINED;
use crate::face::post::{BANNER, Eyes, Film, Post, Q, Troupe, envelope, megaphone, on_the_ticker, shout, siren};
use crate::face::postpen::{Art, Pal, Pen, hex};
use crate::json::Json;
use crate::team::Team;
use serde_json::{Value, json};
use std::f32::consts::TAU;
use std::sync::Mutex;

pub const PASS: u8 = 1;
pub const DROP: u8 = 2;
pub const SING: u8 = 3;
pub const HANDS: u8 = 4;
pub const LOUDER: u8 = 5;
pub const BIG: u8 = 6;

/// One window, in the units of the films.
const ONE: f32 = 250.0;
const AMBER: u16 = hex(0xFFAE21);
const LILAC: u16 = hex(0xB9A3FF);
const RED: u16 = hex(0xE2483D);
const CREAM: u16 = hex(0xF7EFD8);
const INK: u16 = hex(0x3A2A4E);
const ROPE: u16 = hex(0xC6CDE6);
/// A banner's letters are no smaller than this.
const LEAST: f32 = 3.2;

/// What the bridge passes on from the one that began it.
#[derive(Clone, PartialEq, Debug)]
pub enum Told {
    Begin { n: u8, lead: String, at: i64, film: Film, secs: f32, words: String },
    /// it was put away; its words have been read; it was hurried on
    Stop,
    Read,
    Hurry,
}
pub static TOLD: Mutex<Vec<Told>> = Mutex::new(Vec::new());
/// A message about it. False: it isn't one.
pub fn read(v: &Json) -> bool {
    if v.str("t") != Some("group_post") {
        return false;
    }
    let told = match v.int("over") {
        Some(1) => Told::Stop,
        Some(2) => Told::Read,
        Some(_) => Told::Hurry,
        None => {
            let n = v.int("n").unwrap_or(0).clamp(0, 6) as u8;
            let film = Film { n: 8 + n, side: 9, speed: v.int("pace").unwrap_or(100).clamp(50, 200) as u8, skip: true, full: v.bool("full") == Some(true), windows: v.bool("windows") == Some(true), ..Default::default() };
            Told::Begin { n, lead: v.str("lead").unwrap_or("").into(), at: v.num("at").unwrap_or(0.0) as i64, film, secs: v.int("secs").unwrap_or(0).clamp(0, 120) as f32, words: v.str("words").unwrap_or("").into() }
        }
    };
    if let Ok(mut l) = TOLD.lock() {
        l.truncate(20);
        l.push(told);
    }
    true
}
/// What the others are to be told, once the one with the card has begun.
pub fn begin(n: u8, f: &Film, at: i64, secs: f32, words: &str) -> Value {
    json!({"at": at, "t": "group", "do": "post", "n": n, "pace": f.speed, "full": f.full, "windows": f.windows, "secs": secs as i64, "words": words})
}
pub fn over(how: &Told) -> Value {
    json!({"t": "group", "do": "post", "over": match how { Told::Read => 2, Told::Hurry => 3, _ => 1 }})
}
/// How long after it's sent the others begin, ms, so that all of them do at once.
pub const SOON: i64 = 180;
/// An urgent one doesn't wait for them.
pub fn wait(n: u8) -> i64 {
    if n == HANDS { 0 } else { SOON }
}
/// Number `n` suits how they're joined, and these words.
pub fn suits(n: u8, cells: &[(i32, i32)], lead: usize, head: &str, text: &str) -> bool {
    part(n, &Cast::new(cells, lead, lead), 0.0, &says(head, text)).is_some()
}
/// When its words are up for the one with the card, ms at the usual speed. None: it doesn't suit.
pub fn words_after(n: u8, cells: &[(i32, i32)], lead: usize, head: &str, text: &str) -> Option<u32> {
    part(n, &Cast::new(cells, lead, lead), 0.0, &says(head, text)).map(|p| (p.up * 1000.0) as u32 + wait(n) as u32)
}

/// One that's on now: whose, among whom, and since when.
pub struct On {
    lead: bool,
    cells: Vec<crate::group::Cell>,
    since: u64,
    hurried: bool,
    read: bool,
    ending: bool,
}
impl On {
    pub fn new(team: &Team, lead: bool, now: u64) -> On {
        On { lead, cells: team.group().map_or(vec![], |g| g.cells.clone()), since: now, hurried: false, read: false, ending: false }
    }
    /// How it's getting on. Some: the others are to be told that; and false: it's over.
    pub fn tick(&mut self, team: &Team, post: Option<&mut Post>, now: u64) -> (Option<Told>, bool) {
        let Some(p) = post.filter(|p| p.joint()) else {
            return ((self.lead && !self.ending).then_some(Told::Stop), false);
        };
        self.ending = p.ending();
        if !self.lead {
            // (whoever has the card may have gone without a word)
            if team.group().is_none_or(|g| g.cells != self.cells) || now.saturating_sub(self.since) > LONGEST {
                p.read(now);
            }
            return (None, true);
        }
        let say = if p.leaving() && !std::mem::replace(&mut self.read, p.leaving()) {
            Some(Told::Read)
        } else if p.hurried() && !std::mem::replace(&mut self.hurried, true) {
            Some(Told::Hurry)
        } else {
            None
        };
        (say, true)
    }
}
/// (an announcement is up for a minute)
const LONGEST: u64 = 80_000;

/// Who is where, and which of them this is.
#[derive(Clone, Debug, PartialEq)]
pub struct Cast {
    cells: Vec<(f32, f32)>,
    me: usize,
    lead: usize,
}
impl Cast {
    pub fn new(cells: &[(i32, i32)], me: usize, lead: usize) -> Cast {
        Cast { cells: cells.iter().map(|c| (c.0 as f32, c.1 as f32)).collect(), me, lead }
    }
    pub fn of(team: &Team, lead: &str) -> Option<Cast> {
        let g = team.group().filter(|g| g.cells.len() > 1)?;
        let at = |id: &str| g.cells.iter().position(|c| c.0 == id);
        Some(Cast::new(&g.cells.iter().map(|c| (c.1, c.2)).collect::<Vec<_>>(), at(&team.me)?, at(lead)?))
    }
    fn size(&self) -> (f32, f32) {
        self.cells.iter().fold((0.0, 0.0), |a, c| (a.0.max((c.0 + 1.0) * ONE), a.1.max((c.1 + 1.0) * ONE)))
    }
    fn has(&self, c: f32, r: f32) -> bool {
        self.cells.contains(&(c, r))
    }
    /// The way round them all, from the one it begins with to the nearest that hasn't had it yet.
    fn tour(&self) -> Vec<usize> {
        let mut l = vec![self.lead];
        while l.len() < self.cells.len() {
            let at = self.cells[l[l.len() - 1]];
            let far = |i: usize| (self.cells[i].0 - at.0).abs() + 1.1 * (self.cells[i].1 - at.1).abs();
            let Some(next) = (0..self.cells.len()).filter(|i| !l.contains(i)).min_by(|a, b| far(*a).total_cmp(&far(*b))) else { break };
            l.push(next);
        }
        l
    }
    /// The row with the most of them in it (the lower one of two): its number, where it begins and how wide it is.
    fn row(&self) -> (f32, f32, f32) {
        let of = |r: f32| {
            let l = self.cells.iter().filter(|c| c.1 == r).map(|c| c.0);
            (l.clone().count(), l.clone().fold(f32::MAX, f32::min), l.fold(0.0, f32::max))
        };
        let (_, r) = self.cells.iter().map(|c| (of(c.1).0, c.1)).fold((0, 0.0), |a, b| if b.0 > a.0 || b.0 == a.0 && b.1 > a.1 { b } else { a });
        let (_, a, b) = of(r);
        (r, a * ONE, (b - a + 1.0) * ONE)
    }
}
/// The size of the banner's letters, if it can have these words.
fn letters(cast: &Cast, words: &str) -> Option<f32> {
    let n = words.chars().count();
    let p = ((cast.row().2 - 96.0) / (n as f32 * 4.0 - 1.0)).min(9.2);
    (n > 0 && p >= LEAST && on_the_ticker(words)).then_some(p)
}

/// Eyes on a place in the whole group's picture.
fn look(e: &mut Eyes, at: (f32, f32), x: f32, y: f32, k: f32) {
    e.look(x - at.0 * ONE, y - at.1 * ONE, k);
}
fn hill(t: f32, a: f32, b: f32) -> f32 {
    bump(ph(t, a, b))
}

/// This one's part in number `n`. None: that one doesn't suit how they're joined, or what's to be said.
pub fn part(n: u8, cast: &Cast, secs: f32, words: &str) -> Option<Troupe> {
    if cast.cells.len() < 2 {
        return None;
    }
    let c = cast.clone();
    Some(match n {
        PASS => pass(c),
        DROP => drop_in(c),
        SING => sing(c, secs),
        HANDS => hands(c),
        LOUDER => louder(c),
        BIG => banner(c, words)?,
        _ => return None,
    })
}
/// It as the face plays it. `lead`: it has the card; `sent`: there's none.
pub fn post(n: u8, f: &Film, troupe: Troupe, sent: bool, at: u64) -> Post {
    Post::together(Film { n: 8 + n, ..*f }, troupe, sent, at)
}
/// The picture is the whole group's: this window's piece of it.
fn mine(pen: &mut Pen, at: (f32, f32)) {
    pen.wipe((at.0 * ONE, at.1 * ONE));
    pen.over_eyes();
}

// ------------------------------------------------------------------------------- sending ---

/// 9. Batted from one to the next, and out of the end.
fn pass(cast: Cast) -> Troupe {
    const FROM: f32 = 1.0;
    let tour = cast.tour();
    // (with a lot of them it's quicker, or the last would wait too long)
    let each = (2.8 / (tour.len() - 1) as f32).min(0.46);
    let (at, last) = (cast.cells[cast.me], tour.len() - 1);
    let turn = tour.iter().position(|i| *i == cast.me).unwrap_or(0);
    let hit = move |i: usize| FROM + i as f32 * each;
    let stops: Vec<(f32, f32)> = tour.iter().map(|i| (cast.cells[*i].0 * ONE + 125.0, cast.cells[*i].1 * ONE + 212.0)).collect();
    let end = cast.cells[tour[last]];
    // (out where nobody is)
    let way = if !cast.has(end.0 + 1.0, end.1) { (1.0, 0.0) } else if !cast.has(end.0 - 1.0, end.1) { (-1.0, 0.0) } else { (0.0, -1.0) };
    let done = hit(last) + 2.2;
    let place = move |t: f32| {
        if t < FROM {
            return (stops[0].0, stops[0].1 + keys(t, &[(0.2, 88.0), (0.75, 0.0)]));
        }
        let i = (((t - FROM) / each) as usize).min(last);
        let u = (t - hit(i)) / each;
        if i < last {
            let (a, b) = (stops[i], stops[i + 1]);
            return (mix(a.0, b.0, u), mix(a.1, b.1, u) - 190.0 * u * (1.0 - u));
        }
        let s = stops[last];
        (s.0 + way.0 * 322.0 * u, s.1 - if way.1 < 0.0 { 430.0 * u } else { 150.0 * u * (1.0 - 0.3 * u) })
    };
    let part = move |t: f32, _: f32, pen: &mut Pen, e: &mut Eyes| {
        mine(pen, at);
        let (p, h, late) = (place(t), hit(turn), turn as f32 * 0.03);
        look(e, at, p.0, p.1, keys(t, &[(0.3 + late, 0.0), (0.75 + late, 1.0), (hit(last) + 0.5, 1.0), (hit(last) + 0.95, 0.0)]));
        e.y += keys(t, &[(h - 0.32, 0.0), (h - 0.13, -12.0), (h, 24.0), (h + 0.34, 0.0)]);
        e.roll = 0.12 * hill(t, h - 0.1, h + 0.36);
        e.h *= 1.0 - 0.12 * hill(t, h - 0.05, h + 0.22);
        e.joy(t, h + 0.42, hit(last) + 1.5 + turn as f32 * 0.06, 5.0);
        if t < hit(last) + 0.9 {
            pen.at(p.0, p.1, if t < FROM { 0.0 } else { 0.22 * ((t - FROM) * TAU / each).sin() }, 1.0, |pen| envelope(pen, 4.1, 0.0, 1.0));
        }
        0.0
    };
    Troupe { part: Box::new(part), up: done, hold: None, over: done, sound: Some((POST_JOINED + u8::from(turn == last), hit(turn))) }
}

/// 13. From a whisper to a shout.
fn louder(cast: Cast) -> Troupe {
    let tour = cast.tour();
    let n = tour.len();
    let each = (2.2 / (n - 1) as f32).min(0.55);
    let hit = move |i: usize| 1.0 + i as f32 * each;
    let size = move |i: usize| if n == 2 { [0.8, 1.75][i] } else { keys(i as f32 / (n - 1) as f32, &[(0.0, 0.62), (0.33, 0.95), (0.67, 1.3), (1.0, 1.75)]) };
    let (at, end) = (cast.cells[cast.me], cast.cells[tour[n - 1]]);
    let i = tour.iter().position(|i| *i == cast.me).unwrap_or(0);
    let places: Vec<(f32, f32)> = tour.iter().map(|i| cast.cells[*i]).collect();
    let loud = i as f32 * 3.0 / (n - 1) as f32;
    let (last, h_end) = (i == n - 1, hit(n - 1));
    let part = move |t: f32, _: f32, pen: &mut Pen, e: &mut Eyes| {
        mine(pen, at);
        let (a, d, late) = (hit(i), if last { 0.95 } else { 0.42 }, i as f32 * 0.05);
        let sh = keys(t, &[(a - 0.06, 0.0), (a + 0.05, 1.0), (a + d - 0.15, 1.0), (a + d + 0.15, 0.0)]);
        let br = keys(t, &[(a - 0.38, 0.0), (a - 0.1, 1.0), (a, 0.0)]);
        let im = if i > 0 { keys(t, &[(a - 0.42, 0.0), (a - 0.3, 1.0), (a - 0.18, 0.0)]) } else { 0.0 };
        let up = keys(t, &[(0.1 + late, 0.0), (0.55 + late, 1.0), (a + d, 1.0), (a + d + 0.5, 0.0)]);
        e.y += -(6.0 + loud * 4.0) * up - 8.0 * br * (1.0 + loud * 0.3);
        e.size = 1.0 - 0.05 * up + (0.03 + 0.025 * loud) * br;
        e.h = 1.0 - (0.18 + 0.09 * loud) * sh;
        e.x += -5.0 * br + 5.0 * sh + 9.0 * im;
        e.roll = 0.05 * im;
        let shake = if last { 1.6 * (t * 47.0).sin() * sh } else { 0.0 };
        e.x += shake;
        if t > h_end && !last {
            look(e, at, end.0 * ONE + 125.0, end.1 * ONE + 150.0, keys(t, &[(h_end + 0.02, 0.0), (h_end + 0.3, 1.0), (h_end + 1.35, 1.0), (h_end + 1.75, 0.0)]));
        }
        e.joy(t, h_end + 1.05 + i as f32 * 0.04, h_end + 2.05, 5.0);
        let y = mix(320.0, 212.0 - size(i) * 9.0, up);
        if y < 315.0 {
            let x = at.0 * ONE + 92.0 - if last { 6.0 } else { 0.0 } + shake;
            pen.at(x, at.1 * ONE + y, -0.08 * sh, size(i) * (1.0 + 0.06 * sh), |pen| megaphone(pen, Q));
        }
        for (i, c) in places.iter().enumerate() {
            shout(pen, c.0 * ONE + 100.0 + size(i) * 24.0, c.1 * ONE + 205.0, t - hit(i), 1.0, -0.05, 2 + (i * 3 / (n - 1)) as i32, LILAC, 60.0 + loud_far(i, n));
        }
        0.0
    };
    let done = h_end + 2.6;
    Troupe { part: Box::new(part), up: done, hold: None, over: done, sound: Some((POST_JOINED + 2 + (loud + 0.5) as u8, hit(i))) }
}
fn loud_far(i: usize, n: usize) -> f32 {
    i as f32 * 96.0 / (n - 1) as f32
}

// ------------------------------------------------------------------------------- getting ---

const PLANE: &Art = &[".....rrrrrrrrrrr....", "......g......g......", "dd....g..kk..g......", "drd...g.kwwk.g......", "drrrrrrrrrrrrrrr....", ".drrrrwwrrrrrrrrrk..", "..ddrrrrrrrrrrrr....", ".....rrrrrrrrrrr....", ".......k...k........", "......kk..kk........"];
const PLANE_PAL: Pal = &[(b'r', RED), (b'd', hex(0x9C2A26)), (b'w', hex(0xF2F0FF)), (b'k', hex(0x23252D)), (b'g', hex(0x9999AD))];
fn plane(pen: &mut Pen, t: f32) {
    let p = Q;
    pen.art(PLANE, PLANE_PAL, -10.0 * p, -5.0 * p, p);
    let up = (t * 22.0) as i32 % 2 == 1;
    pen.rect(8.3 * p, if up { -4.0 * p } else { -1.5 * p }, p, if up { 9.0 * p } else { 4.0 * p }, if up { ROPE } else { hex(0x6A6E86) });
}
fn line(pen: &mut Pen, a: (f32, f32), b: (f32, f32), w: f32) {
    let (x, y) = (b.0 - a.0, b.1 - a.1);
    let k = w / 2.0 / (x * x + y * y).sqrt().max(0.01);
    let (x, y) = (-y * k, x * k);
    pen.quad([(a.0 + x, a.1 + y), (b.0 + x, b.1 + y), (b.0 - x, b.1 - y), (a.0 - x, a.1 - y)], ROPE);
}
fn chute(pen: &mut Pen) {
    let (p, w) = (Q, 11.0f32);
    for j in 0..6 {
        let s = ((1.0 - ((5 - j) as f32 / 6.0).powi(2)).sqrt() * w) as i32;
        let mut i = -s;
        while i <= s {
            // (squares of a colour are one)
            let stripe = |i: i32| ((i + 11) as f32 / 4.4) as i32 % 2;
            let from = i;
            while i <= s && stripe(i) == stripe(from) {
                i += 1;
            }
            pen.rect(from as f32 * p - p / 2.0, (j - 20) as f32 * p, (i - from) as f32 * p, p, if stripe(from) == 1 { hex(0xF2F0FF) } else { RED });
        }
    }
    for s in [-1.0, -0.35, 0.35, 1.0] {
        line(pen, (s * w * p * 0.95, -14.0 * p), (s * 6.0 * p, -5.0 * p), 1.5);
    }
}

/// 10. A plane goes over and drops it, by parachute, to the one with their box.
fn drop_in(cast: Cast) -> Troupe {
    let (at, lead, wide) = (cast.cells[cast.me], cast.cells[cast.lead], cast.size().0);
    let (has, late) = (cast.me == cast.lead, cast.me as f32);
    let (mid, floor) = (lead.0 * ONE + 125.0, lead.1 * ONE + 212.0);
    let plane_x = move |t: f32| mix(-60.0, wide + 140.0, (t - 0.15) / 2.3);
    // let go when it's a little past: then it's as filmed
    let let_go = 0.15 + 2.3 * (mid + 134.0) / (wide + 200.0);
    let by = let_go - 1.0;
    let part = move |t: f32, _: f32, pen: &mut Pen, e: &mut Eyes| {
        mine(pen, at);
        let s = t - by;
        let (px, py) = (plane_x(t), 42.0 + 7.0 * (t * 3.0).sin());
        let ds = ph(s, 1.0, 2.95);
        let x = mix(plane_x(let_go), mid, ease(ds * 1.1)) + 15.0 * (ds * 9.0).sin() * (1.0 - ds);
        let y = mix(66.0, floor, 0.35 * ds * ds + 0.65 * ds);
        let (open, fold) = (keys(s, &[(1.15, 0.0), (1.5, 1.0)]), 1.0 - sm(s, 2.93, 3.12));
        let lift = if has { sm(s, 3.12, 3.62) } else { 0.0 };
        let on_it = sm(s, 1.0, 1.35);
        look(e, at, mix(px, x, on_it), mix(py, y, on_it), keys(t, &[(0.2, 0.0), (0.5, 1.0), (by + 2.9, 1.0), (by + 3.2, 0.0)]));
        e.blink(s, 1.9 + late * 0.07);
        if !has {
            look(e, at, mid, lead.1 * ONE + 125.0, keys(s, &[(3.1, 0.0), (3.45, 1.0), (4.5, 1.0), (4.9, 0.0)]));
            e.joy(s, 4.7 + late * 0.06, 5.6, 5.0);
        }
        if s > 1.0 && s < 4.0 {
            pen.at(x, y + 100.0 * sm(s, 3.12, 3.62), 0.14 * (ds * 9.0).cos() * (1.0 - ds), 1.0, |pen| {
                if fold > 0.02 && open > 0.02 {
                    pen.faint(fold, |pen| pen.at_xy(0.0, -30.0 * (1.0 - open), 0.0, (open, open * mix(0.45, 1.0, fold)), chute));
                }
                envelope(pen, Q, sm(s, 2.98, 3.15), 1.0);
            });
        }
        if t < 2.6 {
            pen.at(px, py, 0.05 * (t * 3.0).sin(), 1.15, |pen| plane(pen, t));
        }
        lift
    };
    Troupe { part: Box::new(part), up: by + 3.5, hold: None, over: by + if has { 3.65 } else { 6.1 }, sound: has.then_some((POST_JOINED + 6, 0.0)) }
}

/// 11. A voice note is played: its sound goes along them all, and they nod to it. The card comes back when it's over.
fn sing(cast: Cast, secs: f32) -> Troupe {
    let (at, lead) = (cast.cells[cast.me], cast.cells[cast.lead]);
    let (has, i) = (cast.me == cast.lead, cast.tour().iter().position(|i| *i == cast.me).unwrap_or(0) as f32);
    let end = (secs + 0.6).max(1.9);
    let (row, wide) = (at.1 * ONE, cast.size().0);
    let part = move |t: f32, _: f32, pen: &mut Pen, e: &mut Eyes| {
        mine(pen, at);
        let on = keys(t, &[(0.3, 0.0), (0.85, 1.0), (end - 0.4, 1.0), (end + 0.1, 0.0)]);
        let beat = (t - 0.55) * TAU / 0.96;
        if !has {
            look(e, at, lead.0 * ONE + 125.0, lead.1 * ONE + 130.0, keys(t, &[(0.0, 0.0), (0.15, 1.0), (0.5, 0.0), (end + 0.3, 0.0), (end + 0.7, 1.0), (end + 1.6, 0.0)]));
        }
        e.y += (-14.0 - 6.0 * (beat / 2.0 + i * 0.5).sin().abs()) * on;
        e.roll += 0.075 * (beat / 2.0 + i * 0.5).sin() * on;
        e.size *= 1.0 - 0.08 * on;
        e.joy(t, 1.7 + i * 0.25, end - 0.1, 0.0);
        if on > 0.01 {
            let mut x = 18.0;
            while x < wide - 12.0 {
                let n = x / 12.3;
                let tall = (6.0 + 44.0 * (0.35 + 0.65 * (t * 3.1 - n * 0.11).sin().abs()) * (0.5 + 0.5 * (t * 11.0 - n * 0.62).sin()) * (0.55 + 0.45 * (n * 2.3 + t * 2.0).sin())) * on;
                let heard = (t - 0.55) / (end - 0.55).max(0.5) > x / wide;
                pen.round(x - 3.4, row + 190.0 - tall / 2.0, 6.8, tall, 3.4, 0.0, if heard { LILAC } else { hex(0x4B437A) });
                x += 12.3;
            }
        }
        if has { (1.0 - sm(t, 0.0, 0.55)).max(sm(t, end + 0.15, end + 0.65)) } else { 0.0 }
    };
    Troupe { part: Box::new(part), up: end + 0.55, hold: None, over: end + if has { 0.7 } else { 1.7 }, sound: None }
}

/// Ten pixels.
const WIDE: f32 = 10.0 / 1.92;
/// 12. An urgent one: the words are up at once, and the light goes round everybody's windows.
fn hands(cast: Cast) -> Troupe {
    let (at, lead, size) = (cast.cells[cast.me], cast.cells[cast.lead], cast.size());
    let has = cast.me == cast.lead;
    let far = (at.0 - lead.0).abs() + (at.1 - lead.1).abs();
    let mid = lead.0 * ONE + 125.0;
    let reach = size.0.max(500.0) * 0.8;
    let full = cast.cells.len() as f32 * ONE * ONE >= size.0 * size.1;
    let part = move |t: f32, _: f32, pen: &mut Pen, e: &mut Eyes| {
        mine(pen, at);
        let turn = (t - 0.6) * 3.4;
        let on = keys(t, &[(0.55, 0.0), (0.8, 1.0), (3.1, 1.0), (3.4, 0.0)]);
        if !has {
            let st = 0.33 + far * 0.05;
            look(e, at, mid, lead.1 * ONE + 110.0, keys(t, &[(st, 0.0), (st + 0.28, 1.0), (4.0, 1.0), (4.4, 0.0)]));
            e.size = 1.0 + 0.09 * keys(t, &[(st, 0.0), (st + 0.2, 1.0), (1.8, 1.0), (2.4, 0.0)]);
            e.y -= 10.0 * crate::face::postpen::hill(t, st, st + 0.45);
            e.blink(t, 2.7 + far * 0.09);
        }
        if on > 0.0 {
            let much = on * 0.5 * (0.35 + 0.65 * turn.cos().abs());
            for f in [1.0, -1.0] {
                let x = mid + f * turn.cos() * reach;
                // (in strips that are whole pixels, so there are no lines between them)
                let x = (x * 1.92).round() / 1.92;
                for i in -24..24 {
                    let k = 1.0 - (i as f32 + 0.5).abs() / 24.5;
                    pen.faint(much * k, |pen| pen.rect(x + i as f32 * WIDE, at.1 * ONE, WIDE, ONE, AMBER));
                }
            }
        }
        let s = keys(t, &[(0.35, -62.0), (0.75, 0.0), (3.3, 0.0), (3.8, -62.0)]);
        if s > -60.0 {
            pen.at(mid, lead.1 * ONE + s, 0.0, 1.05, |pen| siren(pen, turn, 0.0));
        }
        let r = if t > 0.4 && t < 3.4 { 0.5 - 0.5 * ((t - 0.4) * TAU).cos() } else { 0.0 };
        if r > 0.02 {
            pen.faint(r, |pen| {
                if full {
                    return pen.round(4.0, 4.0, size.0 - 8.0, size.1 - 8.0, 21.0, 6.0, AMBER);
                }
                let (x, y) = (at.0 * ONE, at.1 * ONE);
                let free = |c: f32, r: f32| if cast.has(at.0 + c, at.1 + r) { 0.0 } else { 7.0 };
                let (up, down, left, right) = (free(0.0, -1.0), free(0.0, 1.0), free(-1.0, 0.0), free(1.0, 0.0));
                for (on, x, y, w, h) in [(up, x, y + 1.0, ONE, 6.0), (down, x, y + ONE - 7.0, ONE, 6.0), (left, x + 1.0, y + up, 6.0, ONE - up - down), (right, x + ONE - 7.0, y + up, 6.0, ONE - up - down)] {
                    if on > 0.0 {
                        pen.rect(x, y, w, h, AMBER);
                    }
                }
            });
        }
        if has { sm(t, 0.0, 0.27) } else { 0.0 }
    };
    Troupe { part: Box::new(part), up: 0.22, hold: None, over: if has { 3.9 } else { 4.6 }, sound: None }
}

/// 14. A plane tows the words in, across the longest row of them. They stay till they've been read.
fn banner(cast: Cast, words: &str) -> Option<Troupe> {
    const READ: f32 = 5.0;
    let p = letters(&cast, words)?;
    let (at, late, words) = (cast.cells[cast.me], cast.me as f32, words.to_string());
    let (r, x0, across) = cast.row();
    let (wide, under) = (across - 56.0, r * ONE);
    let here = at.1 == r;
    let part = move |t: f32, going: f32, pen: &mut Pen, e: &mut Eyes| {
        mine(pen, at);
        let left = x0 + mix(across + 30.0, 24.0, sm(t, 0.2, 2.4));
        let px = left - 66.0 - (t - 1.9).max(0.0).powi(2) * 520.0;
        let down = keys(t, &[(6.15, 0.0), (6.8, 130.0)]);
        let y = |x: f32| under + 158.0 + down + 5.0 * (x / 70.0 + going * 3.2).sin() * (1.0 - 0.55 * sm(t, 2.3, 3.2));
        if here {
            let m = keys(t, &[(0.2, 0.0), (0.9, 1.0), (6.2, 1.0), (6.9, 0.0)]);
            e.y -= 24.0 * m;
            e.size = 1.0 - 0.16 * m;
        }
        look(e, at, px, under + 175.0, keys(t, &[(0.3, 0.0), (0.7, 1.0), (2.0, 1.0), (2.5, 0.0)]));
        // along the words, and again now and then for as long as they're up
        let again = if going > 9.0 && t < READ + 0.05 { (going - 9.0) % 7.0 + 2.7 } else { t };
        let reading = keys(again, &[(2.7, 0.0), (3.0, 1.0), (4.6, 1.0), (4.98, 0.0)]);
        look(e, at, x0 + mix(80.0, across - 80.0, ph(again, 2.8, 4.6)), under + 185.0, reading * 0.8);
        e.blink(again, 2.55 + late * 0.06);
        e.joy(t, READ + 0.02 + late * 0.07, 6.1, 6.0);
        // ---- the cloth, in strips so that it waves
        let (h, st, right) = (62.0, 4.0, left + wide);
        let (from, to) = (left.max(at.0 * ONE - st), right.min((at.0 + 1.0) * ONE));
        let mut x = left + ((from - left) / st).floor() * st;
        while x < to {
            let (y, w) = (y(x), st.min(right - x));
            pen.rect(x, y, w, h, CREAM);
            pen.rect(x, y, w, 5.0, RED);
            pen.rect(x, y + h - 5.0, w, 5.0, RED);
            x += st;
        }
        if down < 125.0 {
            let y = y(right);
            pen.quad([(right, y), (right + 22.0, y), (right + 8.0, y + 31.0), (right, y + 31.0)], CREAM);
            pen.quad([(right, y + 31.0), (right + 8.0, y + 31.0), (right + 22.0, y + 62.0), (right, y + 62.0)], CREAM);
        }
        let start = left + wide / 2.0 - (words.chars().count() as f32 * 4.0 - 1.0) * p / 2.0;
        for (i, c) in words.chars().enumerate() {
            let x = start + i as f32 * 4.0 * p;
            let y = y(x) + (h - 5.0 * p) / 2.0;
            if c == ':' {
                // (the scoreboard's letters have none)
                pen.rect(x + p, y + p, p, p, INK);
                pen.rect(x + p, y + 3.0 * p, p, p, INK);
            } else {
                pen.word(c.encode_utf8(&mut [0; 4]), x, y, p, INK);
            }
        }
        if px > x0 - 100.0 {
            if t < 1.95 {
                line(pen, (left, y(left) + 4.0), (px + 28.0, under + 182.0), 2.0);
                line(pen, (px + 28.0, under + 182.0), (left, y(left) + 58.0), 2.0);
            }
            pen.at_xy(px, under + 180.0, 0.0, (-1.35, 1.35), |pen| plane(pen, t));
        }
        0.0
    };
    Some(Troupe { part: Box::new(part), up: 2.3, hold: Some(READ), over: 6.95, sound: (cast.me == cast.lead).then_some((POST_JOINED + 7, 0.0)) })
}
const _: () = assert!(BANNER == 8 + BIG);

/// What the banner says: who it's from, and the words.
pub fn says(head: &str, text: &str) -> String {
    let who = head.rsplit('\u{b7}').next().unwrap_or("").trim();
    format!("{who}: {text}").replace('\u{2019}', "'").to_uppercase()
}
