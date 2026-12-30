//! What joined Companions are doing just now in the chat box they share: which animation plays, and what the box draws in
//! place of everyone's own faces while it does. While nothing's going on their own faces are there.

use super::{Kind, Part, Pose, STILL, Settings, Shelf, Smooth, cl, ease, mix, shelf, side, wipe};
use crate::acts::{Brush, Eye, Piece, Toss, old_words};
use crate::spring::Eyes;
use shelf::{How, Reading, Watching};
use tiny_skia::Pixmap;

pub const WATCH: u8 = 0;
pub const CHOSEN: u8 = 1;
pub const APPLAUSE: u8 = 2;
pub const HEAVE: u8 = 3;
/// What there is for New Chat and Clear, and for when it's quiet.
pub const CLEARS: [u8; 4] = [HEAVE, wipe::HOP, wipe::BREATH, wipe::LIGHTS];
/// (The last six are the desktop's: each has its Like and Dislike there, `Settings::listed`.)
pub const QUIET: [u8; 9] = [4, 5, 6, 10, 11, 12, 13, 14, 15];
/// How long everyone's eyes take to go where they're wanted, from wherever they were.
const NEAR: f32 = 0.2;

fn wiped(n: u8) -> bool {
    (wipe::HOP..=wipe::LIGHTS).contains(&n)
}
pub fn fits(k: Kind, s: &Shelf) -> bool {
    match k {
        (Part::Side, n) => side::fits(n, s),
        (_, n) if wiped(n) => wipe::fits(n, s),
        (_, n) => shelf::fits(n, s),
    }
}

struct Run {
    kind: Kind,
    how: How,
    begun: u64,
    pieces: Vec<Piece>,
}
/// What's going on in the box, for one picture.
pub struct Now<'a> {
    pub now: u64,
    /// since the last one, in seconds
    pub dt: f32,
    pub set: &'a Settings,
    /// Windows' setting and a full screen program don't stand in the way
    pub may: bool,
    /// where the typing is up to in the box, and a message has just gone
    pub caret: Option<(f32, f32)>,
    pub sent: bool,
    /// who's working out an answer, and one has just come
    pub thinking: Option<usize>,
    pub landed: bool,
    /// a message is being batted along all of them
    pub batted: Option<crate::batted::Batted>,
}

#[derive(Default)]
pub struct Boxed {
    run: Option<Run>,
    runs: u32,
    /// seconds into it
    t: f32,
    reading: Reading,
    watching: Watching,
    smooth: Vec<Smooth>,
    poses: Option<Vec<Pose>>,
    /// how everyone stands at rest; and their eyes as last drawn
    stand: Option<Shelf>,
    last: Vec<[Eye; 2]>,
    /// the eyes come from there, for so long already
    from: Option<(Vec<[Eye; 2]>, f32)>,
    /// their own faces are to be looked at, for where the eyes are
    fresh: bool,
}
impl Boxed {
    /// Everyone's eyes are drawn here, not their faces.
    pub fn on(&self) -> bool {
        self.poses.is_some() && self.stand.is_some()
    }
    /// Which plays, of those with a beginning and an end.
    pub fn plays(&self) -> Option<Kind> {
        self.run.as_ref().map(|r| r.kind)
    }
    pub fn shoves(&self) -> bool {
        self.plays().is_some_and(|k| k.0 == Part::Side)
    }
    /// `pieces`: the old words, for one that clears them away. The box itself is empty under them already.
    pub fn start(&mut self, kind: Kind, how: How, pieces: Vec<Piece>, now: u64) {
        if self.on() {
            self.from = Some((self.last.clone(), 0.0));
        }
        self.run = Some(Run { kind, how, begun: now, pieces });
        self.runs = self.runs % 1000 + 1;
        self.t = 0.0;
    }
    /// It ends here: the eyes go home from where they are. False: nothing was playing.
    pub fn stop(&mut self) -> bool {
        self.run.take().is_some()
    }

    /// One picture's worth. `stand` is how they are at rest.
    pub fn tick(&mut self, stand: Shelf, n: &Now) {
        let speed = n.set.speed as f32 / 100.0;
        let many = stand.rest.len();
        if self.smooth.len() != many {
            // someone came or went
            self.smooth = (0..many).map(|_| Smooth::default()).collect();
            (self.run, self.poses, self.from) = (None, None, None);
            (self.reading, self.watching) = Default::default();
        }
        if let Some(r) = &self.run {
            self.t = n.now.saturating_sub(r.begun) as f32 / 1000.0 * speed;
            if self.t >= length(r.kind, &stand) {
                self.run = None;
            }
        }
        // these two go on underneath, so that they're right when it's their turn again
        let read = self.reading.tick(n.dt, n.caret.filter(|_| n.may), n.sent && n.may, &stand);
        let watch = n.may && n.set.allows((Part::Chat, WATCH));
        let watched = self.watching.tick(n.dt, n.thinking.filter(|_| watch), n.landed && watch, &stand);
        let (what, l) = match (&self.run, read, watched) {
            (Some(Run { kind: (Part::Side, k), .. }), ..) => (10 + self.runs, Some(side::at(*k, self.t, &stand).poses)),
            (Some(Run { kind: (_, k), .. }), ..) if wiped(*k) => (10 + self.runs, Some(wipe::poses(*k, self.t, &stand))),
            (Some(Run { kind: (_, k), how, .. }), ..) => (10 + self.runs, Some(shelf::at(*k, self.t, &stand, how))),
            _ if n.batted.is_some_and(|b| b.shared()) => (3, n.batted.map(|b| b.poses(&stand))),
            (_, Some(l), _) => (1, Some(l)),
            (_, _, Some(l)) => (2, Some(l)),
            _ => (0, None),
        };
        let was = self.on();
        let l: Vec<Option<Pose>> = self.smooth.iter_mut().enumerate().map(|(i, s)| s.step(n.now, what, l.as_ref().and_then(|l| l.get(i).copied()))).collect();
        self.poses = l.iter().any(Option::is_some).then(|| l.into_iter().map(|p| p.unwrap_or(STILL)).collect());
        self.fresh |= !was && self.on_with(&stand);
        self.from = self.from.take().map(|(e, t)| (e, t + n.dt)).filter(|f| f.1 < NEAR && f.0.len() == many);
        self.stand = Some(stand);
    }
    fn on_with(&self, s: &Shelf) -> bool {
        self.poses.is_some() && !s.rest.is_empty()
    }
    /// How far the window is knocked, in ordinary pixels.
    pub fn knock(&self) -> (f32, f32) {
        match (&self.run, &self.stand) {
            (Some(Run { kind: (Part::Side, n), .. }), Some(s)) => side::at(*n, self.t, s).knock,
            (Some(Run { kind: (_, n), .. }), _) if wiped(*n) => wipe::jolt(*n, self.t),
            _ => (0.0, 0.0),
        }
    }
    /// The side bar while it's shoved: how far out it is, how far its button is pressed, and what's on it faded.
    pub fn shoved(&self) -> Option<(f32, f32, f32)> {
        let (Some(Run { kind: (Part::Side, n), .. }), Some(s)) = (&self.run, &self.stand) else { return None };
        let m = side::at(*n, self.t, s);
        Some((m.out, m.press * side::DOWN, m.fade))
    }
    /// One takes over from another as the one that's picked: from whom, to whom, how big each of them is meanwhile, and how
    /// far the line under them has got.
    pub fn choosing(&self) -> Option<(usize, usize, (f32, f32, f32))> {
        let (Some(Run { kind: (Part::Chat, CHOSEN), how, .. }), Some(s)) = (&self.run, &self.stand) else { return None };
        Some((how.from, how.to, shelf::picked(self.t, s, how)))
    }
    /// How far each pair is from where it rests.
    pub fn off(&self, i: usize) -> (f32, f32) {
        self.poses.as_ref().and_then(|l| l.get(i)).map_or((0.0, 0.0), |p| (p.x, p.y))
    }

    /// All of it, over the box's picture without anybody's eyes. `faces`: where the eyes are in everyone's own face now, in the
    /// box's ordinary pixels (only asked for as it begins). `lit`: how far each has grown to being the one that's picked. One
    /// with a face of its own (`own`) isn't drawn here.
    pub fn paint(&mut self, b: &mut Brush, looks: &[Eyes], lit: &[f32], own: &[bool], faces: impl Fn(usize) -> Option<[Eye; 2]>) {
        let (Some(s), Some(poses)) = (&self.stand, &self.poses) else { return };
        if std::mem::take(&mut self.fresh) {
            self.from = Some((s.rest.iter().enumerate().map(|(i, e)| faces(i).unwrap_or(*e)).collect(), 0.0));
        }
        let rest: Vec<[Eye; 2]> = match &self.from {
            Some((from, t)) => {
                let k = ease(t / NEAR);
                s.rest.iter().zip(from).map(|(to, a)| std::array::from_fn(|i| {
                    let (a, b) = (a[i], to[i]);
                    Eye { x: mix(a.x, b.x, k), y: mix(a.y, b.y, k), w: mix(a.w, b.w, k), h: mix(a.h, b.h, k), rot: mix(a.rot, b.rot, k) }
                })).collect()
            }
            None => s.rest.clone(),
        };
        let bright = |i: usize| 0.8 + 0.2 * cl(lit.get(i).copied().unwrap_or(0.0));
        let is_own = |i: usize| own.get(i) == Some(&true);
        self.last = poses.iter().zip(&rest).map(|(p, e)| p.eyes(e)).collect();
        let last = &self.last;
        let pair = |b: &mut Brush, i: usize| if let (Some(l), false) = (looks.get(i), is_own(i)) {
            shelf::pair(b, *l, last[i], &poses[i], bright(i));
        };
        let everyone = |b: &mut Brush| (0..poses.len()).for_each(|i| pair(b, i));
        match &self.run {
            Some(Run { kind: (Part::Side, n), .. }) => {
                step_back(b, &side::Clear::new(*n, self.t, s));
                side::under(*n, b, self.t, s);
                everyone(b);
                side::art(*n, b, self.t, s);
            }
            Some(Run { kind: (_, n), pieces, .. }) if wiped(*n) => {
                // (nobody sees black eyes on black)
                let looks: Vec<Eyes> = looks.iter().enumerate().map(|(i, l)| if is_own(i) { Eyes { col: (0, 0, 0), ..*l } } else { *l }).collect();
                let s = Shelf { rest, row: s.row, picked: s.picked, size: s.size, body: s.body, button: s.button };
                wipe::paint(*n, b, self.t, &s, pieces, &looks);
            }
            Some(Run { kind: (_, HEAVE), how, pieces, .. }) => {
                let up = shelf::lift(self.t, s);
                old_words(b, (0.0, s.size.0), s.body, shelf::length(HEAVE, s) - self.t, pieces, |_, _, _| Toss { y: -up, ..Default::default() });
                // each is only seen between two heights: down behind its own name, up from under the box's edge
                for i in 0..poses.len() {
                    let (top, low) = shelf::seen(i, self.t, s);
                    kept(b, (top, low), &last[i], |b| pair(b, i));
                }
                shelf::art(HEAVE, b, self.t, s, how, looks);
            }
            Some(Run { kind: (_, shelf::DUCKS), .. }) => {
                // (down behind their own names)
                for i in 0..poses.len() {
                    kept(b, shelf::above(i, s), &last[i], |b| pair(b, i));
                }
            }
            Some(Run { kind: (_, n), how, .. }) => {
                everyone(b);
                shelf::art(*n, b, self.t, s, how, looks);
            }
            None => {
                self.watching.art(b, s, looks);
                everyone(b);
            }
        }
    }
}
/// How long one takes, in seconds.
pub fn length(k: Kind, s: &Shelf) -> f32 {
    match k {
        (Part::Side, n) => side::length(n, s),
        (_, n) if wiped(n) => wipe::length(n, s),
        (_, n) => shelf::length(n, s),
    }
}
/// Draw a pair of eyes, but keep only what's between these two heights.
fn kept(b: &mut Brush, (top, low): (f32, f32), eyes: &[Eye; 2], draw: impl FnOnce(&mut Brush)) {
    let (w, tall) = (b.pm.width() as usize * 4, b.pm.height() as f32);
    let row = |y: f32| (b.at.ty + y * b.at.sy).round().clamp(0.0, tall) as usize * w;
    let (top, low) = (row(top), row(low).max(row(top)));
    // (only the rows they can reach)
    let far = |e: &Eye| (e.w + e.h) * 1.5 + 20.0;
    let first = row(eyes.iter().map(|e| e.y - far(e)).fold(f32::MAX, f32::min));
    let last = row(eyes.iter().map(|e| e.y + far(e)).fold(f32::MIN, f32::max)).max(first);
    let was: Vec<u8> = b.pm.data()[first..last].to_vec();
    draw(b);
    let now = b.pm.data_mut();
    for l in [first..top.clamp(first, last), low.clamp(first, last)..last] {
        now[l.clone()].copy_from_slice(&was[l.start - first..l.end - first]);
    }
}
/// Words and buttons fade where somebody's eyes go over them. (All that's behind them is black.)
fn step_back(b: &mut Brush, c: &side::Clear) {
    const CELL: f32 = 2.0;
    let (l, t, r, low) = c.reach();
    let (at, k) = (b.at, b.at.sx);
    let (w, h) = (b.pm.width() as i32, b.pm.height() as i32);
    let step = (CELL * k).round().max(1.0) as i32;
    let x = ((at.tx + l * k) as i32).max(0)..((at.tx + r * k) as i32).min(w);
    let y = ((at.ty + t * k) as i32).max(0)..((at.ty + low * k) as i32).min(h);
    let d = b.pm.data_mut();
    for y0 in y.step_by(step as usize) {
        for x0 in x.clone().step_by(step as usize) {
            let (x1, y1) = ((x0 + step).min(w), (y0 + step).min(h));
            let any = (y0..y1).any(|y| d[((y * w + x0) * 4) as usize..((y * w + x1) * 4) as usize].chunks_exact(4).any(|c| c[0] | c[1] | c[2] > 0));
            if !any {
                continue;
            }
            let place = |v: i32, o: f32| (v as f32 - o) / k;
            let seen = c.of((place(x0, at.tx), place(y0, at.ty), place(x1, at.tx), place(y1, at.ty)));
            if seen < 0.995 {
                for y in y0..y1 {
                    for c in d[((y * w + x0) * 4) as usize..((y * w + x1) * 4) as usize].chunks_exact_mut(4) {
                        for v in &mut c[..3] {
                            *v = (*v as f32 * seen) as u8;
                        }
                    }
                }
            }
        }
    }
}
/// The eyes as they are in a picture of somebody's face, whose top left corner is at (`x`, `y`) in the box: `k` of its pixels
/// to one of the box's.
pub fn found(look: Eyes, face: &Pixmap, (x, y): (f32, f32), k: f32) -> Option<[Eye; 2]> {
    let e = crate::spring::find(face)?;
    Some(shelf::leaning(look, e.map(|e| Eye { x: x + e.x / k, y: y + e.y / k, w: e.w / k, h: e.h / k, rot: 0.0 })))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Each quiet one, as the box plays and draws it: it ends by itself, and whoever ducks down isn't seen over a name.
    #[test]
    fn grp_boxed_quiet() {
        let stand = |n: usize| {
            let row = if n > 5 { n.div_ceil(2) } else { n };
            let rest = (0..n).map(|i| {
                let (x, y) = (18.0 + ((i % row) as f32 + 0.5) * 364.0 / row as f32, 91.0 + (i / row) as f32 * 84.0);
                [-1.0, 1.0].map(|s| Eye { x: x + s * 11.5, y, w: 15.5, h: 21.0, rot: 0.0 })
            }).collect();
            Shelf { rest, row, picked: 0, size: (400.0, 578.0), body: (284.0, 472.0), button: (38.0, 523.0) }
        };
        let set = Settings::default();
        for n in [2, 3, 8] {
            let looks = vec![Eyes { theme: 2, col: (255, 255, 255), upright: false }; n];
            for k in QUIET {
                let (mut b, kind) = (Boxed::default(), (Part::Chat, k));
                assert!(fits(kind, &stand(n)) && set.allows(kind));
                b.start(kind, How { seed: 9, ..How::default() }, vec![], 1000);
                let mut now = 1000;
                while b.plays().is_some() || b.on() {
                    now += 40;
                    assert!(now < 18_000, "{k} for {n} doesn't end");
                    b.tick(stand(n), &Now { now, dt: 0.04, set: &set, may: true, caret: None, sent: false, thinking: None, landed: false, batted: None });
                    let mut pm = Pixmap::new(400, 240).unwrap();
                    b.paint(&mut Brush::new(&mut pm, 1.0, 0.0, 0.0), &looks, &[], &[], |_| None);
                    if k == shelf::DUCKS && b.plays().is_some() {
                        let names = pm.data()[113 * 1600..126 * 1600].iter().all(|v| *v == 0);
                        assert!(names, "{n}: eyes over the names at {now}");
                    }
                }
            }
        }
    }
}
