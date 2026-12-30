//! The films that are kept as recordings: N1 to N10 and their other three, forty in all. Their drawings are JavaScript
//! (tools/film-record/source), and `tools/film-record/record.js` plays each one for 1 to 6 sharing the box and writes down every
//! square that changes and where everyone's eyes are, so they play just as they were approved. The words and the card are the
//! real ones. To change a drawing: change it there and record that one again. To drop one: take out its line below, its line in
//! `ALL` and in chatfilms.js, and its file.
//!
//! In a file (brotli): frames a second, how many, how long (s); the colours; the runs of pictures (each frame is what differs
//! from the one before it); then for each number sharing, which runs are the three layers and everybody's clothes, and where
//! everybody is at each frame; then the sounds.

use std::cell::RefCell;
use std::io::Read;
use std::rc::Rc;

use super::*;
use crate::grp::update::Noise;

/// The card goes then, and the eyes are going home.
const OUT: f64 = 5.45;
/// Numbers in a file for one pair of eyes at one frame.
const EYE: usize = 14;

struct Go {
    team: usize,
    streams: Vec<usize>,
    many: usize,
    acts: Vec<f32>,
}
struct Film {
    fps: f64,
    frames: usize,
    colours: Vec<[u8; 4]>,
    /// each run of pictures: its bytes, and where each frame of it begins
    runs: Vec<(Vec<u8>, Vec<usize>)>,
    goes: Vec<Go>,
    sounds: Notes,
}

struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn u16(&mut self) -> Option<usize> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
    }
    fn u32(&mut self) -> Option<usize> {
        self.take(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }
    fn f32(&mut self) -> Option<f32> {
        self.take(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

fn read(file: &[u8]) -> Option<Film> {
    let mut all = vec![];
    brotli_decompressor::Decompressor::new(file, 4096).read_to_end(&mut all).ok()?;
    let mut b = Bytes(&all);
    let (fps, frames, _len) = (b.u16()? as f64, b.u16()?, b.f32()?);
    let colours = (0..b.u16()?)
        .map(|_| {
            let c = b.take(4)?;
            let faint = |v: u8| ((v as u32 * c[3] as u32 + 127) / 255) as u8;
            Some([faint(c[0]), faint(c[1]), faint(c[2]), c[3]])
        })
        .collect::<Option<Vec<_>>>()?;
    let runs = (0..b.u16()?)
        .map(|_| {
            let n = b.u32()?;
            let data = b.take(n)?.to_vec();
            let (mut at, mut starts) = (Bytes(&data), Vec::with_capacity(frames));
            for _ in 0..frames {
                starts.push(data.len() - at.0.len());
                for _ in 0..at.u16()? {
                    at.u16()?;
                    let n = at.u16()?;
                    at.take(n * 2)?;
                }
            }
            Some((data, starts))
        })
        .collect::<Option<Vec<_>>>()?;
    let goes = (0..b.u16()?)
        .map(|_| {
            let team = b.u16()?;
            let streams = (0..b.u16()?).map(|_| b.u16()).collect::<Option<Vec<_>>>()?;
            let many = b.u16()?;
            let acts = (0..frames * many * EYE).map(|_| b.f32()).collect::<Option<Vec<_>>>()?;
            Some(Go { team, streams, many, acts })
        })
        .collect::<Option<Vec<_>>>()?;
    let sounds = (0..b.u16()?)
        .map(|_| {
            let [t, from, to, long, loud] = [b.f32()?, b.f32()?, b.f32()?, b.f32()?, b.f32()?].map(f64::from);
            let what = [Noise::Square, Noise::Sine, Noise::Hiss].get(b.u16()?).copied()?;
            Some((t, from, to, long, loud, what))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Film { fps, frames, colours, runs, goes, sounds })
}

/// The picture of one run as it has got to: which frame, and the colour of every square.
struct Cursor {
    run: usize,
    frame: usize,
    at: Vec<u16>,
}
/// The one that's being shown, unpacked, and how far each of its runs has got.
struct Open {
    of: usize,
    film: Rc<Film>,
    cursors: Vec<Cursor>,
}
thread_local! {
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
}

fn open<T>(file: &'static [u8], f: impl FnOnce(&Film, &mut Vec<Cursor>) -> T) -> Option<T> {
    OPEN.with_borrow_mut(|o| {
        let of = file.as_ptr() as usize;
        if o.as_ref().is_none_or(|o| o.of != of) {
            *o = read(file).map(|film| Open { of, film: Rc::new(film), cursors: vec![] });
        }
        o.as_mut().map(|o| f(&o.film.clone(), &mut o.cursors))
    })
}

/// Draw frame `frame` of this run on `to`.
fn picture(film: &Film, cursors: &mut Vec<Cursor>, run: usize, frame: usize, to: &mut Px) {
    let Some((data, starts)) = film.runs.get(run) else { return };
    let size = (to.w * to.h) as usize;
    let i = cursors.iter().position(|c| c.run == run && c.at.len() == size).unwrap_or_else(|| {
        cursors.push(Cursor { run, frame: usize::MAX, at: vec![0; size] });
        cursors.len() - 1
    });
    let c = &mut cursors[i];
    if c.frame != usize::MAX && c.frame > frame {
        c.frame = usize::MAX;
        c.at.fill(0);
    }
    let from = if c.frame == usize::MAX { 0 } else { c.frame + 1 };
    for f in from..=frame.min(film.frames - 1) {
        let mut b = Bytes(&data[starts[f]..]);
        for _ in 0..b.u16().unwrap_or(0) {
            let (Some(start), Some(n)) = (b.u16(), b.u16()) else { break };
            let Some(l) = b.take(n * 2) else { break };
            for (k, v) in l.chunks_exact(2).enumerate() {
                if let Some(s) = c.at.get_mut(start + k) {
                    *s = u16::from_le_bytes([v[0], v[1]]);
                }
            }
        }
    }
    c.frame = frame;
    for (i, &v) in c.at.iter().enumerate() {
        if v != 0 {
            to.set(i, film.colours.get(v as usize).copied().unwrap_or_default());
        }
    }
}

/// How many share the box, as recorded: none, or 2 to 6.
fn sharing(cx: &Cx) -> usize {
    if cx.team && cx.others() > 0 { (cx.others() + 1).min(MOST + 1) } else { 0 }
}
fn go_of<'a>(film: &'a Film, cx: &Cx) -> Option<&'a Go> {
    film.goes.iter().find(|g| g.team == sharing(cx))
}
fn frame_at(film: &Film, t: f64) -> usize {
    ((t * film.fps + 0.5) as usize).min(film.frames - 1)
}

/// Where a pair was drawn to rest (the films' own box), for `who` (0: the one that leads).
fn drawn_home(team: usize, who: usize) -> Spot {
    if team == 0 {
        return Spot { x: 362.0, y: 62.0, s: 0.5 };
    }
    let seat = if who == 0 { team - 1 } else { who - 1 };
    Spot { x: 20.0 + 408.0 * (seat as f64 + 0.5) / team as f64, y: 1.0, s: if who == 0 { 0.4 } else { 0.32 } }
}
/// Pair `who` at `t`: where it is and how its eyes are. At and near its seat it's put where the real box has that seat.
fn pose(file: &'static [u8], t: f64, cx: &Cx, who: usize) -> Option<(Spot, Pair)> {
    open(file, |film, _| {
        let go = go_of(film, cx)?;
        if who >= go.many {
            return None;
        }
        let at = (t * film.fps).clamp(0.0, (film.frames - 1) as f64);
        let (a, k) = (at as usize, at.fract());
        let b = (a + 1).min(film.frames - 1);
        let v: [f64; EYE] = std::array::from_fn(|n| mix(go.acts[(a * go.many + who) * EYE + n] as f64, go.acts[(b * go.many + who) * EYE + n] as f64, k));
        let mut p = Spot { x: v[0], y: v[1], s: v[2] };
        let drawn = drawn_home(go.team, who);
        let real = if who == 0 { cx.home } else { cx.seats[who - 1] };
        let near = 1.0 - cl((p.x - drawn.x).hypot(p.y - drawn.y) / 60.0);
        p = Spot { x: p.x + (real.x - drawn.x) * near, y: p.y + (real.y - drawn.y) * near, s: p.s + (real.s - drawn.s) * near };
        // (a drawing may have them looking somewhere before it begins: they start at rest)
        let going = ease(t / 0.3);
        let e = Pair { x: v[3] * going, y: v[4] * going, open: v[5], lid: v[6], joy: v[7], size: v[8], w: v[9], h: v[10], roll: v[11], strain: v[12], none: v[13] > 0.5, ..EYES };
        Some((p, e))
    })
    .flatten()
}

/// What `who` has on at `t`. (Unpacked only when it's drawn: where the others are is asked for several moments at once.)
fn clothes(file: &'static [u8], t: f64, cx: &Cx, who: usize) -> Art<'static> {
    let sharing = sharing(cx);
    Box::new(move |x| {
        let mut l = Px::new(160, 160);
        open(file, |film, cursors| {
            let run = *film.goes.iter().find(|g| g.team == sharing)?.streams.get(3 + who)?;
            picture(film, cursors, run, frame_at(film, t), &mut l);
            Some(())
        });
        x.show(&l, 0.0, 0.0);
    })
}

fn paint(file: &'static [u8], t: f64, cx: &Cx, l: &mut Layers) {
    open(file, |film, cursors| {
        let Some(go) = go_of(film, cx) else { return };
        for (i, to) in [&mut l.b, &mut l.m, &mut l.f].into_iter().enumerate() {
            picture(film, cursors, go.streams[i], frame_at(film, t), to);
        }
    });
}

fn words(t: f64, _: &Cx, g: &mut G) {
    let k = keys(t, &[(0.2, 0.0), (0.65, 1.0), (OUT + 0.2, 1.0), (OUT + 0.65, 0.0)]);
    g.all_by(|_| (mix(1.0, 0.1, k), 0.0, 0.0));
}

fn card(t: f64, cx: &Cx, g: &mut G) {
    let k = keys(t, &[(0.55, 0.0), (0.9, 1.0), (OUT, 1.0), (OUT + 0.35, 0.0)]);
    g.notice(14.0, 134.0, 420.0, k, cx.press(t, 5.2, 5.5));
}

fn actor<'a>(file: &'static [u8], t: f64, cx: &'a Cx) -> Actor<'a> {
    let (p, e) = pose(file, t, cx, 0).unwrap_or((cx.home, EYES));
    let mut a = Actor::at(p, e, Whose::Lead);
    a.over = Some(clothes(file, t, cx, 0));
    a
}

fn team<'a>(file: &'static [u8], t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, q) in l.iter_mut().enumerate() {
        if let Some((p, e)) = pose(file, t, cx, i + 1) {
            q.put(p);
            q.e = e;
            q.over = Some(clothes(file, t, cx, i + 1));
        }
    }
}

/// The drawing's own sounds; the ones that have none get a swish as it starts and a chime as the card opens.
fn sounds(file: &'static [u8]) -> Notes {
    let own = open(file, |film, _| film.sounds.clone()).unwrap_or_default();
    if !own.is_empty() {
        return own;
    }
    let mut l = super::bits::whoosh(0.2, false, 300.0);
    l.extend(super::bits::bing(0.9));
    l
}

macro_rules! recorded {
    ($($id:ident, $name:literal, $when:ident, $head:literal, $text:literal, $alert:literal;)*) => {$(
        pub const $id: Scene = {
            const FILE: &[u8] = include_bytes!(concat!("rec/", stringify!($id), ".bin"));
            Scene {
                id: stringify!($id),
                name: $name,
                when: When::$when,
                len: |_| 7.0,
                wait: Some((4.6, 5.2)),
                read: 1.0,
                tidy: false,
                sounds: |_| sounds(FILE),
                sample: || Said::new($head, $text, &[], $alert),
                paint: |t, cx, l| paint(FILE, t, cx, l),
                words,
                actor: |t, cx| actor(FILE, t, cx),
                team: Some(|t, cx, l| team(FILE, t, cx, l)),
                top: Some(card),
                ..USUAL
            }
        };
    )*};
}

recorded! {
    N1, "Pedal Power", Battery, "BATTERY LOW \u{b7} KITCHEN BOT", "10% left\nPlug it in soon", true;
    N1B, "Space Breakdown", Battery, "BATTERY LOW \u{b7} GARAGE BOT", "8% left\nPlug it in soon", true;
    N1C, "One Heart Left", Battery, "BATTERY LOW \u{b7} HALLWAY BOT", "9% left\nPlug it in soon", true;
    N1D, "Potato Power", Battery, "BATTERY LOW \u{b7} KITCHEN BOT", "7% left\nPlug it in soon", true;
    N2, "Strike", Checks, "PULL REQUEST", "All checks passed\nReady for you to merge", false;
    N2B, "The Dragon Approves", Checks, "PULL REQUEST", "All checks passed\nReady for you to merge", false;
    N2C, "Perfect Steps", Checks, "PULL REQUEST", "All checks passed\nReady for you to merge", false;
    N2D, "Signals Green", Checks, "PULL REQUEST", "All checks passed\nReady for you to merge", false;
    N3, "Library Hush", Focus, "FOCUS TIME", "25 minutes, starting now", false;
    N3B, "Slow Motion", Focus, "FOCUS TIME", "25 minutes, starting now", false;
    N3C, "Cushion Cannons", Focus, "FOCUS TIME", "25 minutes, starting now", false;
    N3D, "Noise Off", Focus, "FOCUS TIME", "25 minutes, starting now", false;
    N4, "Ring The Bell", FocusDone, "FOCUS TIME OVER", "Nice work\nTake 5 minutes", false;
    N4B, "Extra Ball", FocusDone, "FOCUS TIME OVER", "Nice work\nTake 5 minutes", false;
    N4C, "Thawed Out", FocusDone, "FOCUS TIME OVER", "Nice work\nTake 5 minutes", false;
    N4D, "Gold Star", FocusDone, "FOCUS TIME OVER", "Nice work\nTake 5 minutes", false;
    N5, "Running Sand", Deadline, "DUE TODAY", "Send the tax return\nBy 17:00", true;
    N5B, "Let Sleeping Dragons Lie", Deadline, "DUE TODAY", "Send the tax return\nBy 17:00", true;
    N5C, "Last Page Standing", Deadline, "DUE TODAY", "Send the tax return\nBy 17:00", true;
    N5D, "Cut The Red Tape", Deadline, "DUE TODAY", "Send the tax return\nBy 17:00", true;
    N6, "Special Delivery", NewBot, "NEW ARRIVAL", "Say hello to Juno", false;
    N6B, "What A Big Shadow", NewBot, "NEW ARRIVAL", "Say hello to Juno", false;
    N6C, "New Character Unlocked", NewBot, "NEW ARRIVAL", "Say hello to Juno", false;
    N6D, "New Neighbour", NewBot, "NEW ARRIVAL", "Say hello to Juno", false;
    N7, "Photo Booth", Backup, "BACKUP", "Backup saved", false;
    N7B, "A Beat Behind", Backup, "BACKUP", "Backup saved", false;
    N7C, "Blow The Dust Off", Backup, "BACKUP", "Backup saved", false;
    N7D, "Stores For The Winter", Backup, "BACKUP", "Backup saved", false;
    N8, "Raise The Drawbridge", Security, "SECURITY CHECK", "One thing needs fixing", true;
    N8B, "One Loose Scale", Security, "SECURITY CHECK", "One thing needs fixing", true;
    N8C, "Down The Middle", Security, "SECURITY CHECK", "One thing needs fixing", true;
    N8D, "Under The Mat", Security, "SECURITY CHECK", "One thing needs fixing", true;
    N9, "Domino Run", Routine, "ROUTINE", "All steps done", false;
    N9B, "Three Boards", Routine, "ROUTINE", "All steps done", false;
    N9C, "Full Combo", Routine, "ROUTINE", "All steps done", false;
    N9D, "Echo Valley", Routine, "ROUTINE", "All steps done", false;
    N10, "Gone Fishing", Internet, "BACK ONLINE", "Caught it\nThe internet is back", false;
    N10B, "Give It A Wallop", Internet, "BACK ONLINE", "The internet is back", false;
    N10C, "One More Coin", Internet, "BACK ONLINE", "The internet is back", false;
    N10D, "The Web Is Down", Internet, "BACK ONLINE", "The internet is back", false;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::film::tests::cx;

    #[test]
    fn every_recording_reads_and_has_every_number_sharing() {
        for s in ALL.iter().filter(|s| s.id.starts_with('N')) {
            for team in [0, 2, 3, 4, 5, 6] {
                let c = cx(team, s, 3.0, 0);
                let mut l = Layers { b: Px::new(SW, SH), m: Px::new(SW, SH), f: Px::new(SW, SH) };
                for t in [0.0, 3.0, 5.0, 4.6, 7.0] {
                    (s.paint)(t, &c, &mut l);
                }
                let mut others = mates(3.0, &c, s);
                assert_eq!(others.len(), c.others(), "{} with {team}", s.id);
                for a in others.drain(..).chain([(s.actor)(3.0, &c)]) {
                    let over = a.over.unwrap_or_else(|| panic!("{} with {team}: nothing on", s.id));
                    over(&mut Px::new(160, 160));
                }
            }
        }
    }
}
