//! A face of the user's own: pixel art, 16, 32 or 48 a side, with a few pictures for each mood.
//!
//! It comes from the bridge as one binary message and stays in memory (PSRAM on the bot) till another comes or it's switched
//! off. No hardware code: the bot, the Windows Companion and the simulator all draw it from here.
//!
//! The message: flags (1: play all the moods once), the length of a Companion's id and the id ("" for the one it's sent to),
//! then the face, or nothing for the built-in eyes:
//!   1, the side (16, 32 or 48), how many colours (2 to 16), each colour (RGB565, big-endian); the first is the background
//!   for each of the seven moods: how many pictures (0 to 8), and how long each is up, in 10 ms (5 to 200)
//!   the pictures in that order, two pixels to a byte, the left one in the high half
//! Anything else is turned away whole.

use alloc::{string::String, vec::Vec};
use core::cell::RefCell;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};

use crate::model::{BigVec, big_vec};

pub const IDLE: u8 = 0;
pub const BLINK: u8 = 1;
pub const LISTENING: u8 = 2;
pub const THINKING: u8 = 3;
pub const TALKING: u8 = 4;
pub const HAPPY: u8 = 5;
pub const SLEEPING: u8 = 6;
const MOODS: usize = 7;
const MOST_FRAMES: usize = 8;
const COLOURS: usize = 16;
/// How long each mood is up when they're all played.
const PLAY_MS: u64 = 1500;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Reel {
    first: u16,
    n: u8,
    ms: u16,
}

#[derive(Clone)]
pub struct PixFace {
    /// a number of its own, so a picture drawn from another face is never taken for this one's
    n: u32,
    size: i32,
    pal: [u16; COLOURS],
    moods: [Reel; MOODS],
    px: BigVec<u8>,
    /// much of the screen is lit: moving it is a lot to send
    pub heavy: bool,
}

/// One picture of it, and where on the screen it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct At {
    n: u32,
    frame: u16,
    pub x: i32,
    pub y: i32,
    pub side: i32,
    /// it has pictures of its own for this mood (or it needs none), so there's no "!", "?" or Zzz to add
    pub given: bool,
}

impl PixFace {
    pub fn read(d: &[u8]) -> Option<PixFace> {
        static N: AtomicU32 = AtomicU32::new(1);
        let (&[ver, size, colours], d) = d.split_first_chunk::<3>()?;
        let k = colours as usize;
        if ver != 1 || !matches!(size, 16 | 32 | 48) || !(2..=COLOURS).contains(&k) || d.len() < k * 2 + MOODS * 2 {
            return None;
        }
        let mut pal = [0u16; COLOURS];
        for (p, c) in pal.iter_mut().zip(d[..k * 2].chunks_exact(2)) {
            *p = u16::from_be_bytes([c[0], c[1]]);
        }
        let (heads, px) = d[k * 2..].split_at(MOODS * 2);
        let mut moods = [Reel::default(); MOODS];
        let mut first = 0;
        for (m, h) in moods.iter_mut().zip(heads.chunks_exact(2)) {
            if h[0] as usize > MOST_FRAMES || !(5..=200).contains(&h[1]) {
                return None;
            }
            *m = Reel { first, n: h[0], ms: h[1] as u16 * 10 };
            first += h[0] as u16;
        }
        let one = size as usize * size as usize / 2;
        if moods[0].n == 0 || px.len() != first as usize * one || px.iter().any(|b| b >> 4 >= colours || b & 15 >= colours) {
            return None;
        }
        let lit = |f: &[u8]| f.iter().map(|b| (b >> 4 != 0) as usize + (b & 15 != 0) as usize).sum::<usize>();
        let heavy = px.chunks_exact(one).any(|f| lit(f) * 3 > one * 2);
        Some(PixFace { n: N.fetch_add(1, Relaxed), size: size as i32, pal, moods, px: big_vec(px), heavy })
    }
    pub fn has(&self, mood: u8) -> bool {
        self.moods[mood as usize].n > 0
    }
    /// The picture for a mood, this long into it. A mouth drawn as one picture opens and closes.
    fn frame(&self, mood: u8, t: u64) -> u16 {
        let m = self.moods[mood as usize];
        let m = if m.n == 0 { self.moods[0] } else { m };
        let turn = t / m.ms as u64;
        if mood == TALKING && m.n == 1 && turn % 2 == 1 {
            return self.moods[0].first;
        }
        m.first + (turn % m.n as u64) as u16
    }
    /// Row `y` of the screen, as runs of one colour. The background isn't drawn.
    #[inline(always)]
    pub fn row(&self, at: &At, y: i32, mut span: impl FnMut(i32, i32, u16)) {
        let n = self.size;
        if at.n != self.n || y < at.y || y >= at.y + at.side {
            return;
        }
        let r = ((y - at.y) * n / at.side).clamp(0, n - 1);
        let half = (n / 2) as usize;
        let from = (at.frame as usize * n as usize + r as usize) * half;
        let Some(row) = self.px.get(from..from + half) else { return };
        let px = |i: i32| (row[i as usize / 2] >> (if i % 2 == 0 { 4 } else { 0 })) & 15;
        let mut a = 0;
        while a < n {
            let c = px(a);
            let mut b = a + 1;
            while b < n && px(b) == c {
                b += 1;
            }
            if c != 0 {
                span(at.x + a * at.side / n, at.x + b * at.side / n, self.pal[c as usize]);
            }
            a = b;
        }
    }
}

/// What a screen has of it: the face, and where it is in its moods.
#[derive(Default)]
pub struct Own {
    pub face: Option<PixFace>,
    /// an answer is being said
    pub talking: bool,
    mood: u8,
    since: u64,
    play: Option<u64>,
    /// where it was put last, and when
    was: Option<(i32, i32, u64)>,
}

impl Own {
    pub fn set(&mut self, face: Option<PixFace>, play: bool, now: u64) {
        *self = Own { play: (play && face.is_some()).then_some(now), face, talking: self.talking, since: now, ..Default::default() };
    }
    /// Which mood is on when they're all being played, and how far into it.
    fn playing(&mut self, now: u64) -> Option<(u8, u64)> {
        let (f, t) = (self.face.as_ref()?, now.saturating_sub(self.play?));
        let on = (0..MOODS as u8).filter(|m| f.has(*m)).nth((t / PLAY_MS) as usize);
        if on.is_none() {
            self.play = None;
        }
        Some((on?, t % PLAY_MS))
    }
    /// The picture for now. `want`: the mood; `blink`: how far into a blink; `(x, y)`: how far it has moved from the middle
    /// of the room it has, which is `room`: (the middle across, the middle down, the side).
    pub fn at(&mut self, now: u64, want: u8, blink: Option<u64>, (x, y): (i32, i32), room: (i32, i32, i32), press: f32) -> Option<At> {
        let play = self.playing(now);
        let f = self.face.as_ref()?;
        if want != self.mood {
            (self.mood, self.since) = (want, now);
        }
        let (mood, t) = play.unwrap_or(match blink {
            Some(t) if want == IDLE && f.has(BLINK) => (BLINK, t),
            _ => (want, now.saturating_sub(self.since)),
        });
        // (one that fills the screen moves in fewer, bigger steps)
        let (x, y) = match self.was {
            Some((x, y, at)) if f.heavy && now.saturating_sub(at) < 50 => (x, y),
            _ if f.heavy => (x & !1, y & !1),
            _ => (x, y),
        };
        if self.was.is_none_or(|w| (w.0, w.1) != (x, y)) {
            self.was = Some((x, y, now));
        }
        // each of its pixels the same size, unless it's on its way to the glass
        let side = room.2 / f.size * f.size;
        let side = if press == 1.0 { side } else { (side as f32 * press) as i32 };
        Some(At { n: f.n, frame: f.frame(mood, t), x: room.0 + x - side / 2, y: room.1 + y - side / 2, side, given: play.is_some() || f.has(mood) || !matches!(mood, LISTENING | THINKING | SLEEPING) })
    }
}

/// One that has come in: whose, whether to play its moods, and the face (None: the built-in eyes).
pub type Come = (String, bool, Option<PixFace>);
static IN: Mutex<CriticalSectionRawMutex, RefCell<Vec<Come>>> = Mutex::new(RefCell::new(Vec::new()));

/// A message from the bridge, as whose it is and what's in it.
fn read(d: &[u8]) -> Option<Come> {
    let (&[flags, n], d) = d.split_first_chunk::<2>()?;
    let (id, d) = d.split_at_checked(n as usize).filter(|_| n <= 32)?;
    let id = String::from(core::str::from_utf8(id).ok()?);
    Some((id, flags & 1 != 0, if d.is_empty() { None } else { Some(PixFace::read(d)?) }))
}
/// It has come in. False if it makes no sense: whatever was on stays.
pub fn arrived(d: &[u8]) -> bool {
    let Some(come) = read(d) else { return false };
    // (whatever it replaces is let go outside the lock)
    let _old = IN.lock(|l| {
        let mut l = l.borrow_mut();
        let old = l.iter().position(|o| o.0 == come.0).map(|i| l.remove(i));
        if l.len() < 12 {
            l.push(come);
        }
        old
    });
    true
}
/// The next one that came in.
pub fn take() -> Option<Come> {
    IN.lock(|l| {
        let mut l = l.borrow_mut();
        if l.is_empty() { None } else { Some(l.remove(0)) }
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A face with idle, and `more` pictures of talking; every pixel of picture k is colour k + 1.
    pub fn face(size: u8, more: u8) -> Vec<u8> {
        let mut v = alloc::vec![1, size, 16];
        for c in 0..16u16 {
            v.extend((c * 0x0841).to_be_bytes());
        }
        for m in 0..7 {
            v.extend([if m == 0 { 1 } else if m == TALKING { more } else { 0 }, 10]);
        }
        for k in 0..1 + more {
            v.extend(core::iter::repeat_n((k + 1) * 17, size as usize * size as usize / 2));
        }
        v
    }
    #[test]
    fn only_sound_ones_are_taken() {
        let good = face(16, 2);
        assert!(PixFace::read(&good).is_some_and(|f| f.has(IDLE) && f.has(TALKING) && !f.has(HAPPY) && f.heavy));
        for n in 0..good.len() {
            assert!(PixFace::read(&good[..n]).is_none(), "cut at {n}");
        }
        let with = |i: usize, b: u8| {
            let mut v = good.clone();
            v[i] = b;
            PixFace::read(&v).is_some()
        };
        assert!(!with(0, 2) && !with(1, 17) && !with(1, 32) && !with(2, 0) && !with(2, 1) && !with(2, 17) && !with(2, 255));
        // no idle, too many pictures, too fast, a colour there isn't
        assert!(!with(35, 0) && !with(35, 9) && !with(36, 0) && !with(36, 201));
        let mut few = good.clone();
        few[2] = 2;
        few.drain(7..35);
        assert!(PixFace::read(&few).is_none(), "colour 3 of 2");
        let mut long = good;
        long.push(0);
        assert!(PixFace::read(&long).is_none());
        // the biggest there can be, against the most a bot takes in one message (net.rs)
        assert!(3 + 32 + 14 + 48 * 48 / 2 * 7 * 8 + 34 < 120 * 1024);
    }
    #[test]
    fn it_covers_its_square_without_gaps() {
        for (size, side) in [(16, 432), (32, 416), (48, 432), (48, 431), (16, 97)] {
            let f = PixFace::read(&face(size, 0)).unwrap();
            let at = At { n: f.n, frame: 0, x: -7, y: 5, side, given: true };
            for y in -1..=side + 5 {
                let mut l = Vec::new();
                f.row(&at, y, |a, b, c| l.push((a, b, c)));
                assert_eq!(l, if (5..side + 5).contains(&y) { alloc::vec![(-7, side - 7, 0x0841)] } else { alloc::vec![] });
            }
        }
    }
    #[test]
    fn moods() {
        let room = (240, 264, 432);
        let mut o = Own::default();
        assert!(o.at(0, IDLE, None, (0, 0), room, 1.0).is_none());
        o.set(PixFace::read(&face(16, 1)), false, 0);
        let mut at = |now, m| o.at(now, m, None, (0, 0), room, 1.0).unwrap();
        assert_eq!((at(0, IDLE).frame, at(0, IDLE).side, at(0, IDLE).x), (0, 432, 24));
        assert_eq!([1000, 1100, 1200].map(|t| at(t, TALKING).frame), [1, 0, 1], "one picture of a mouth flaps");
        assert!(at(1300, HAPPY).given && at(1300, HAPPY).frame == 0);
        assert!(!at(1400, LISTENING).given && !at(1500, SLEEPING).given, "it's told apart another way");
        // all of them, only the ones it has
        o.set(PixFace::read(&face(16, 2)), true, 5000);
        let mut f = |now| o.at(now, SLEEPING, None, (0, 0), room, 1.0).unwrap();
        assert_eq!([5000, 6500, 6600].map(|t| f(t).frame), [0, 1, 2]);
        assert!(!f(8001).given, "then back to what it was");
    }
    #[test]
    fn messages() {
        for bad in [&[][..], &[0], &[0, 5, b'a'], &[0, 1, 0xFF], &[0, 0, 1, 2], &[0, 33]] {
            assert!(read(bad).is_none());
        }
        let msg = |f: u8, id: &str, d: &[u8]| read(&[&[f, id.len() as u8], id.as_bytes(), d].concat()).unwrap();
        let c = msg(1, "", &face(32, 0));
        assert!(c.0.is_empty() && c.1 && c.2.is_some_and(|f| f.size == 32));
        let c = msg(0, "desk2", &[]);
        assert!(c.0 == "desk2" && !c.1 && c.2.is_none());
    }
}
