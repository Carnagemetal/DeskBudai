//! Level Up, Evolution and Power Up, right across a group: each window's face does just what it does on its own (it's the
//! bot's own code, upgrade.rs), and what they have between them is added here. Experience goes from one to the next and drops
//! into the bar; they pile into one egg; and they all blaze and flash at once, with lightning between them.

use super::gather::{EVOLUTION, LEVEL_UP, POWER_UP};
use super::pen::{self, Al, Pen, REST, rnd};
use super::{PI, Who, live::Hist};
use crate::engine::{FINE, paint_face, paint_part, rgb565, side_colour, theme_of};
use crate::face::{self, fanfare};
use crate::grp::{cl, ease, keys, mix, ph};
use tiny_skia::{BlendMode, Pixmap, PixmapPaint, Transform};

/// The face's own clock starts here (ms), so that there's time before the beginning.
const BASE: f32 = 60_000.0;
/// It starts this long after the windows are in place (s); the egg waits till they've piled up.
const LEAD: [f32; 3] = [0.5, 1.15, 0.5];
/// How long each takes once the update's done (s), and the last bit of the egg's, going back to their own windows.
const AFTER: [f32; 3] = [7.25, 10.5, 9.0];
const PARTED: f32 = 0.75;
/// A piece takes this long from one window to the next, and to come in from the edge. The last look is this much later in
/// each window.
const HOP: f32 = 0.34;
const FLY: f32 = 0.62;
const LATE: f32 = 0.09;
/// When it's only being shown: how long the update takes (s).
pub const SHOWN: f32 = 7.5;

/// How far an update that's only shown has got.
fn quick() -> Hist {
    const K: [(f32, f32); 9] = [(0.0, 0.0), (0.5, 9.0), (1.0, 24.0), (1.4, 27.0), (2.1, 52.0), (2.6, 58.0), (3.2, 81.0), (3.6, 86.0), (4.1, 100.0)];
    let at = |t: f32| {
        let t = t * 4.1 / 7.0;
        K.windows(2).find(|w| t < w[1].0).map_or(100.0, |w| w[0].1 + (w[1].1 - w[0].1) * (t - w[0].0) / (w[1].0 - w[0].0)) as u8
    };
    let mut h = Hist::default();
    for i in 0..(SHOWN * 60.0) as i32 {
        h.add(i as f32 / 60.0, at(i as f32 / 60.0));
    }
    h
}

/// What this window has to know to draw its part.
pub struct Ours {
    n: u8,
    i: usize,
    cells: Vec<(i32, i32)>,
    who: Vec<Who>,
    /// the new version, or nothing if it's only for fun: then there's no bar, nor anything else about an update
    to: String,
    versions: [[u8; 3]; 2],
    /// the percentages of one that's only shown
    shown: Option<Hist>,
    face: Option<Box<face::Face>>,
    /// it's coming in, or done
    done: bool,
    pct: u8,
    big: Option<Pixmap>,
}
impl Ours {
    /// `lead`: whose eyes the one big face has.
    pub fn new(n: u8, i: usize, cells: Vec<(i32, i32)>, who: Vec<Who>, own: Option<face::pixface::PixFace>, lead: usize, versions: [[u8; 3]; 2], real: bool) -> Ours {
        let mut f = Box::new(face::Face::new(if n != LEVEL_UP { 17 } else { i as u32 * 7919 + 17 }));
        let look = who.get(if n == EVOLUTION { lead } else { i }).map(|w| w.look);
        if let Some(l) = look {
            f.upright = l.upright;
            f.set_theme(theme_of(l.theme));
            f.eye_tint = Some(rgb565(pen::hex(l.col)));
        }
        f.paper = false;
        f.set_own(own, false, 0);
        f.share(true);
        // (it only looks about once it's all over)
        f.settle(BASE as u64 - 2500, false);
        f.look = Some((0, 0));
        f.about("The Team", versions[0]);
        let to = if versions[1] == [0; 3] { String::new() } else { versions[1].map(|v| v.to_string()).join(".") };
        f.plain(to.is_empty());
        Ours { n, i, cells, who, to, versions, shown: (!real).then(quick), face: Some(f), done: false, pct: 0, big: None }
    }
    /// How long a piece takes from one window to the next: in a long row they're quicker about it.
    fn hop(&self) -> f32 {
        if self.cells.len() > 4 { 0.24 } else { HOP }
    }
    fn lead(&self) -> f32 {
        LEAD[self.n.min(2) as usize]
    }
    /// How far it has got, this long (s) after they were in place. One that's only shown has its own idea of that.
    fn hist<'a>(&'a self, h: &'a Hist) -> (&'a Hist, f32) {
        match &self.shown {
            Some(s) => (s, self.lead()),
            None => (h, 0.0),
        }
    }
    fn late(&self, step: f32) -> f32 {
        if self.n == LEVEL_UP { self.i as f32 * step } else { 0.0 }
    }
    /// The pieces of experience: when the first window catches each, from the start of the update in that window, and its note.
    pub fn pieces(&self, h: &Hist, till: f32) -> Vec<(f32, u8)> {
        const EVERY: f32 = 0.385;
        let (h, from) = self.hist(h);
        let mut l: Vec<(f32, u8)> = vec![];
        let begin = if from > 0.0 { 0.0 } else { self.lead() };
        let note = |p: u8| (p as usize * fanfare::PIECES as usize / 101) as u8;
        for (t, p) in &h.0 {
            let n = note(*p);
            let mut at = (t - begin).max(0.0);
            if let Some(last) = l.last_mut() {
                if n <= last.1 {
                    continue;
                }
                // (more had come in before that one set off: it's that one)
                if at <= last.0 - FLY {
                    last.1 = n;
                    continue;
                }
                at = at.max(last.0 - FLY + EVERY);
            }
            if at > till {
                break;
            }
            l.push((at + FLY, n));
        }
        l
    }
    /// One that's only shown: when they all look pleased about it, from when they were in place (s).
    pub fn done_at(&self) -> f32 {
        match self.n {
            LEVEL_UP => self.lead() + self.pieces(&Hist::default(), 99.0).last().map_or(0.0, |p| p.0) + (self.cells.len() - 1) as f32 * self.hop() + 0.95,
            _ => self.lead() + SHOWN + 0.5,
        }
    }
    /// How long that takes.
    pub fn after(&self) -> f32 {
        AFTER[self.n.min(2) as usize] + if self.n == LEVEL_UP { (self.cells.len() - 1) as f32 * LATE } else { 0.0 }
    }
    /// How far the bar is out, and how full.
    pub fn bar(&self, t: f32, h: &Hist, fin: Option<f32>) -> (f32, f32) {
        if fin.is_some() || self.to.is_empty() {
            return (0.0, 1.0);
        }
        let from = if self.n == EVOLUTION { 0.5 } else { 0.1 };
        let mut out = ease(ph(t, from, from + 0.45));
        let (hist, at) = self.hist(h);
        let mut k = hist.smooth(t - at);
        if self.shown.is_some() {
            let end = if self.n == LEVEL_UP { self.done_at() - 0.4 } else { self.lead() + 7.55 };
            out *= 1.0 - ease(ph(t, end, end + 0.4));
            if self.n == LEVEL_UP {
                k = self.landed(t);
            }
        }
        (out, k)
    }
    /// The part of the pieces that has dropped into the bar.
    fn landed(&self, t: f32) -> f32 {
        let l = self.pieces(&Hist::default(), 99.0);
        let last = (self.cells.len() - 1) as f32 * self.hop();
        l.iter().map(|p| ease(ph(t - self.lead() - p.0 - last - 0.3, 0.0, 0.2))).sum::<f32>() / l.len().max(1) as f32
    }
    pub fn label(&self) -> (&'static str, pen::C, pen::C, pen::C) {
        match self.n {
            EVOLUTION => ("EVOLVING", pen::GREY, pen::VIO, pen::VIO),
            POWER_UP => ("POWERING UP", pen::GREY, pen::GOLD, pen::VIO),
            _ => ("XP", pen::GOLD, pen::TEAL, pen::WHITE),
        }
    }

    /// This window's picture `t` seconds after they were all in place, or `fin` seconds into being pleased.
    pub fn paint(&mut self, pm: &mut Pixmap, t: f32, h: &Hist, fin: Option<f32>) {
        let Some(mut f) = self.face.take() else { return };
        let side = pm.width() as usize;
        let k = side as f32 / 250.0;
        // ---- the face has its own clock
        let (t0, late) = (self.lead(), self.late(self.hop()));
        let begin = if self.shown.is_some() { 0.0 } else { t0 };
        let own = t - t0 - late;
        let (hist, from) = self.hist(h);
        let pct = hist.at(own + if from > 0.0 { 0.0 } else { begin });
        let since = fin.map(|u| u - self.late(LATE));
        let now = match since {
            Some(u) => BASE * 10.0 + u * 1000.0,
            None => BASE + own * 1000.0,
        }
        .max(0.0) as u64;
        let style = self.n + 1;
        let mut dark = false;
        match since {
            Some(u) if u >= 0.0 => {
                if !self.done {
                    self.done = true;
                    f.coming(now, style, None);
                    f.settle(now - 1000, false);
                    f.updated(now, self.versions[1], style);
                }
            }
            // (the egg stays as it was: that's how it goes on; and so does the power, with no update about)
            Some(_) => dark = self.n == LEVEL_UP || self.n == POWER_UP && !self.to.is_empty(),
            None if own >= 0.0 => {
                self.pct = self.pct.max(pct);
                f.coming(now, style, Some(self.pct));
            }
            None => {}
        }
        f.stay_awake(now);
        // the egg is in several windows, and the power builds up in all of them as one: they all draw the same moments
        let now = if self.n != LEVEL_UP { now / 25 * 25 } else { now };
        let still = f.still::<FINE>(now, None);
        if dark {
            pm.fill(tiny_skia::Color::BLACK);
        } else if self.n == EVOLUTION {
            self.egg(pm, &mut f, &still, t, since, side);
        } else {
            paint_face(&f, &still, pm);
        }
        self.face = Some(f);
        // ---- and what's between them
        let c = self.cells[self.i];
        let p = &mut Pen::new(pm, k, -c.0 as f32 * side as f32, -c.1 as f32 * side as f32);
        match (self.n, fin) {
            (LEVEL_UP, None) => self.experience(p, t, h),
            (LEVEL_UP, Some(u)) => {
                self.say(p, if self.to.is_empty() { "LEVEL UP!" } else { "LEVELLED UP" }, 9.0, 158.0, pen::VIO, (u - 0.8, u - 4.4));
                self.say(p, &self.to, 6.0, 211.0, pen::WHITE, (u - 1.4, u - 4.6));
            }
            (POWER_UP, None) => self.leaps(p, t, h),
            (POWER_UP, Some(u)) => {
                self.say(p, if self.to.is_empty() { "MAX POWER!" } else { "IT'S OVER" }, 10.0, 156.0, pen::VIO, (u - 2.9, u - 6.6));
                self.say(p, &self.to, 6.0, 214.0, pen::WHITE, (u - 3.4, u - 6.8));
            }
            _ => {}
        }
    }
    fn mid(&self, w: usize) -> (f32, f32) {
        self.cells.get(w).map_or((0.0, 0.0), |c| (c.0 as f32 * 250.0 + 125.0, c.1 as f32 * 250.0 + 136.0))
    }
    /// Words over the lower row: each letter comes down after the one before, and drops away again. `t`: since the first came,
    /// and since the first went.
    fn say(&self, p: &mut Pen, s: &str, px: f32, y: f32, col: pen::C, t: (f32, f32)) {
        if t.0 <= 0.0 {
            return;
        }
        let low = self.cells.iter().map(|c| c.1).max().unwrap_or(0);
        let on: Vec<i32> = self.cells.iter().filter(|c| c.1 == low).map(|c| c.0).collect();
        let wide = on.len() as f32 * 250.0;
        // (in a long row they're seen from further away)
        let px = if on.len() > 5 { px * 1.2 } else { px };
        let size = px.min((wide - 24.0) / pen::wide(s, 1.0));
        let y = low as f32 * 250.0 + y + (px - size) * 3.0 - if on.len() > 5 { px * 0.6 } else { 0.0 };
        let wave = |i: usize| {
            let (u, d) = (t.0 - i as f32 * 0.055, t.1 - i as f32 * 0.028);
            if u <= 0.0 {
                return 900.0;
            }
            (1.0 - cl(u / 0.26)).powi(2) * 90.0 - if u < 0.42 { (PI * cl((u - 0.15) / 0.27)).sin() * 10.0 } else { 0.0 } + if d > 0.0 { d * d * 900.0 } else { 0.0 }
        };
        let e = size * 0.42;
        for (x, dy) in [(-e, 0.0), (e, 0.0), (0.0, -e), (0.0, e)] {
            p.word_by(s, wide / 2.0 + x, y + dy, size, Al::Mid, |_| 0x0D0805, wave);
        }
        p.word_by(s, wide / 2.0, y, size, Al::Mid, |_| col, wave);
    }

    // ---- level up: every piece goes along the whole of the group, and into the bar

    /// Where the piece is that the first window caught at `at`. True: it's on its way into the bar, so it gets smaller.
    fn spot(&self, i: usize, at: f32, t: f32, full: f32) -> Option<(f32, f32, f32)> {
        let u = t - self.lead() - at;
        let first = self.mid(0);
        if u < -FLY {
            return None;
        }
        if u < 0.0 {
            let s = 1.0 + u / FLY;
            let y = first.1 - 136.0 + (180.0 + 260.0 * rnd(i as f32 + 0.5)) * 0.52;
            return Some((first.0 - 140.0 * (1.0 - s), mix(y, first.1, s) - (s * PI).sin() * 36.0, 1.0));
        }
        let (w, last) = ((u / self.hop()) as usize, self.cells.len() - 1);
        if w < last {
            let (s, a, b) = (u / self.hop() - w as f32, self.mid(w), self.mid(w + 1));
            return Some((mix(a.0, b.0, s), mix(a.1, b.1, s) - (s * PI).sin() * 58.0, 1.0));
        }
        let (s, a) = ((u - last as f32 * self.hop()) / 0.36, self.mid(last));
        let wide = (self.cells.iter().map(|c| c.0).max().unwrap_or(0) + 1) as f32 * 250.0;
        (s <= 1.0).then(|| (mix(a.0, 48.0 + (wide - 114.0) * full, s), a.1 - (s * PI).sin() * 30.0 * (1.0 - s) + 142.0 * s * s, 1.0 - 0.4 * s))
    }
    /// All of them that are about, in the group's own units: the ones on their way into the bar are drawn below the windows too.
    pub fn flying(&self, p: &mut Pen, t: f32, h: &Hist) {
        if self.n != LEVEL_UP || self.shown.is_some() && t > self.done_at() - 0.3 {
            return;
        }
        let last = (self.cells.len() - 1) as f32 * self.hop();
        for (i, (at, _)) in self.pieces(h, t).iter().enumerate() {
            let full = if self.shown.is_some() { self.landed(self.lead() + at + last + 0.36) } else { self.bar(t, h, None).1 };
            if let Some((x, y, s)) = self.spot(i, *at, t, full).filter(|s| s.0 > 2.0) {
                p.plus(x, y, 5.0 * s, if i % 3 == 0 { pen::GOLD } else { pen::TEAL });
            }
        }
    }
    fn experience(&self, p: &mut Pen, t: f32, h: &Hist) {
        for (at, _) in self.pieces(h, t).iter().step_by(3) {
            let d = t - self.lead() - at - self.i as f32 * self.hop();
            if d > 0.0 && d < 0.6 {
                let m = self.mid(self.i);
                p.with(|p| {
                    p.al = 1.0 - d / 0.6;
                    p.word("+10", m.0 - 51.0, m.1 - 32.0 - d * 38.0, 2.6, pen::GOLD, Al::Left);
                });
            }
        }
        self.flying(p, t, h);
    }
    /// The notes: number `i` is due at that time (s after they're in place).
    pub fn note(&self, h: &Hist, i: usize, t: f32) -> Option<(f32, u8)> {
        self.pieces(h, t + 1.0).get(i).map(|p| (p.0 + self.lead(), p.1))
    }

    /// When the egg rocks, or the power bursts (s after they were in place), as far as it has got: the steps are upgrade.rs's.
    pub fn steps(&self, h: &Hist) -> Vec<f32> {
        let l: &[u8] = if self.n == POWER_UP { &[25, 50, 75, 98] } else { &[25, 40, 55, 66, 81, 86, 94] };
        let (h, from) = self.hist(h);
        l.iter().map_while(|p| h.reached(*p)).map(|t| (t + from).max(self.lead())).collect()
    }

    // ---- power up: they all glow and flash as one, harder and harder, and at every quarter it leaps between them

    /// When each quarter was reached (s after they were in place).
    pub fn quarters(&self, h: &Hist) -> Vec<f32> {
        self.steps(h)
    }
    /// How much light there is over all of them. Between the quarters it comes in small pulses, never more than two and a
    /// half a second.
    fn glow(&self, t: f32, h: &Hist) -> f32 {
        let big = self.quarters(h);
        let mut v: f32 = 0.0;
        let mut pulse = |at: f32, k: f32| {
            let u = t - at;
            if (0.0..0.45).contains(&u) {
                v = v.max((0.1 + 0.16 * k) * (1.0 - u / 0.45).powf(1.6));
            }
        };
        if self.shown.is_some() {
            let (mut at, mut gap) = (1.2, 0.95f32);
            let end = big.get(3).copied().unwrap_or(99.0) - 0.1;
            while at < end && at <= t {
                pulse(at, cl((at - 1.0) / 6.0));
                at += gap;
                gap = (gap * 0.9).max(0.42);
            }
        } else if t > 1.2 {
            // (a real one can take minutes: slowly, and no quicker)
            pulse(1.2 + ((t - 1.2) / 1.9).floor() * 1.9, h.smooth(t));
        }
        for (i, at) in big.iter().enumerate() {
            let u = t - at;
            if (0.0..0.7).contains(&u) {
                v = v.max((0.42 + 0.12 * i as f32) * (1.0 - u / 0.7).powf(1.7));
            }
        }
        v
    }
    fn leaps(&self, p: &mut Pen, t: f32, h: &Hist) {
        let v = self.glow(t, h);
        if v > 0.01 {
            let c = self.cells[self.i];
            p.light((c.0 as f32 * 250.0, c.1 as f32 * 250.0), 250.0, v);
        }
        for (q, at) in self.quarters(h).iter().enumerate() {
            let u = t - at;
            if !(0.0..0.62).contains(&u) {
                continue;
            }
            for w in 1..self.cells.len() {
                let (a, b) = (self.cells[w - 1], self.cells[w]);
                let ((x0, y0), (x1, y1)) = (self.mid(w - 1), self.mid(w));
                let d = ((b.0 - a.0).signum() as f32, (b.1 - a.1).signum() as f32);
                for m in 0..=q.min(1) {
                    let seed = (w * 50 + m * 7 + q * 31) as f32 + (u / 0.11).floor() * 13.0;
                    let m = m as f32;
                    bolt(p, (x0 + d.0 * 61.0, y0 - 36.0 + d.1 * 70.0 + m * 34.0), (x1 - d.0 * 61.0, y1 - 24.0 - d.1 * 70.0 + m * 30.0), seed, (1.0 - u / 0.62).powf(0.6));
                }
                p.with(|p| {
                    p.al = 1.0 - u / 0.62;
                    let (x, y) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0 - 21.0);
                    for i in 0..12 {
                        let s = (i + w * 20 + q) as f32;
                        p.rect(x + (rnd(s) - 0.5) * 520.0 * u, y + (rnd(s + 9.0) - 0.5) * 400.0 * u, 4.0, 4.0, if i % 2 == 1 { pen::GOLD } else { pen::PURE });
                    }
                });
            }
        }
    }

    // ---- evolution: one egg between all of them

fn egg(&mut self, pm: &mut Pixmap, f: &mut face::Face, still: &face::Still, t: f32, fin: Option<f32>, side: usize) {
        let c = self.cells[self.i];
        // how far they've come together
        let k = match fin {
            Some(u) => 1.0 - ease((u - (AFTER[1] - PARTED)) / 0.85),
            None => ease((t - 0.2) / 0.85),
        };
        let at = (c.0 as usize * side, c.1 as usize * side);
        if k >= 1.0 {
            self.nest(pm, f, still, t, fin, side);
            return;
        }
        pm.fill(tiny_skia::Color::BLACK);
        // everyone's own eyes, growing as they slide to the middle, till they're one
        let ((x, y), big) = self.shell();
        let (x, y) = (x - big / 2.0, y - big / 2.0);
        let (px, s) = (side as f32 / 250.0, mix(1.0, big / 250.0, k));
        for (i, w) in self.who.iter().enumerate() {
            let Some(cell) = self.cells.get(i) else { continue };
            let hop = (PI * k).sin() * 26.0 * if cell.1 == 0 { -0.4 } else { 1.0 };
            let p = &mut Pen::new(pm, px, -(at.0 as f32), -(at.1 as f32));
            p.shift(mix(cell.0 as f32 * 250.0, x, k), mix(cell.1 as f32 * 250.0, y, k) - hop);
            p.scale(s, s);
            p.eyes(&w.look, &REST);
        }
        // the one face they turn into comes up under the last of that
        let on = ph(k, 0.86, 1.0);
        if on > 0.0 {
            let mut big = self.big.take().filter(|b| b.width() == pm.width()).unwrap_or_else(|| pm.clone());
            self.nest(&mut big, f, still, t, fin, side);
            let how = PixmapPaint { opacity: on, blend_mode: BlendMode::SourceOver, ..Default::default() };
            pm.draw_pixmap(0, 0, big.as_ref(), &how, Transform::identity(), None);
            self.big = Some(big);
        }
    }
    /// The middle of the one big face, and how wide it is: over as many of the windows as it can be.
    fn shell(&self) -> ((f32, f32), f32) {
        let cols = self.cells.iter().map(|c| c.0).max().unwrap_or(0) as f32 + 1.0;
        match self.cells.len() {
            1 => ((125.0, 125.0), 250.0),
            2 => ((125.0, 236.0), 410.0),
            3 => ((125.0, 258.0), 410.0),
            4 => ((250.0, 250.0), 500.0),
            // (over the two that are above each other)
            5 => ((250.0, 226.0), 630.0),
            _ => ((cols * 125.0, 226.0), 630.0),
        }
    }
    /// This window's part of the one big face. Four of them are just as big as it is. With any other number what's round it
    /// goes on to the edges, the words go where there's room for them, and everyone's light runs into the egg.
    fn nest(&self, pm: &mut Pixmap, f: &mut face::Face, still: &face::Still, t: f32, fin: Option<f32>, side: usize) {
        let (c, many) = (self.cells[self.i], self.cells.len());
        let px = side as f32 / 250.0;
        let ((x, y), big) = self.shell();
        let from = |v: f32, cell: i32| (cell as f32 * side as f32 - v * px).round() as i32;
        let (left, top) = (x - big / 2.0, y - big / 2.0);
        let whole = (big * px).round() as usize;
        if many == 4 || many == 1 {
            paint_part(f, still, pm, whole, (from(0.0, c.0), from(0.0, c.1)));
            return;
        }
        f.wordless(true);
        paint_part(f, still, pm, whole, (from(left, c.0), from(top, c.1)));
        let wide = (self.cells.iter().map(|c| c.0).max().unwrap_or(0) + 1) as f32 * 250.0;
        let round = side_colour(f, still);
        let (lit, col) = (round.iter().map(|v| *v as u32).sum::<u32>() > 200, pen::hex((round[0], round[1], round[2])));
        let p = &mut Pen::new(pm, px, -c.0 as f32 * side as f32, -c.1 as f32 * side as f32);
        for (x0, y0, x1, y1) in [(0.0, 0.0, left, 500.0), (left + big, 0.0, wide, 500.0), (left, 0.0, left + big, top), (left, top + big, left + big, 500.0)] {
            if x1 > x0 && y1 > y0 {
                p.rect(x0, y0, x1 - x0, y1 - y0, col);
            }
        }
        // (nothing stops short at its sides)
        let step = if many < 4 { 2.5 } else { 5.0 };
        for i in (0..22).filter(|_| !lit) {
            let (a, d) = (1.0 - (i as f32 + 0.5) / 22.0, i as f32 * step);
            if left > 1.0 {
                p.rect_a(left + d, top, step, big, col, a);
            }
            if left + big < wide - 1.0 {
                p.rect_a(left + big - d - step, top, step, big, col, a);
            }
            if many < 4 {
                p.rect_a(left, top + d, big, step, col, a);
                p.rect_a(left, top + big - d - step, big, step, col, a);
            }
        }
        // where the words go: the middle of the top, and how wide
        let words = match many { 2 => (125.0, 394.0, 244.0), 3 => (375.0, 332.0, 244.0), _ => (x, 374.0, 440.0) };
        let boxed = f.words_at();
        let said = |x: f32, y: f32| boxed.is_some() && y > words.1 - 12.0 && y < words.1 + words.2 * 0.25 && (x - words.0).abs() < words.2 / 2.0 + 10.0;
        let go = match fin {
            Some(u) => 1.0 - ease((u - 1.2) / 0.6),
            None => ease((t - LEAD[1] - 0.9) / 0.6),
        };
        if go > 0.0 && !lit {
            for (i, cell) in self.cells.iter().enumerate() {
                for j in 0..5 {
                    let v = t * 0.42 + j as f32 / 5.0 + i as f32 * 0.13;
                    let (u, n) = (v.fract(), (v.floor() % 512.0) * 7.0 + (j + i * 11) as f32);
                    let k = u * u;
                    let (px, py) = (mix(cell.0 as f32 * 250.0 + 30.0 + 190.0 * rnd(n), x, k), mix(cell.1 as f32 * 250.0 + 30.0 + 190.0 * rnd(n + 5.0), y, k));
                    if ((px - x) / (big * 0.21)).hypot((py - y) / (big * 0.27)) > 1.0 && !said(px, py) {
                        p.al = go * (u * 5.0).min(1.0) * (1.0 - k * 0.4);
                        p.plus(px, py, 3.2, [pen::TEAL, pen::VIO, pen::GOLD][n as usize % 3]);
                    }
                }
            }
        }
        // the arrows go up in every window
        let up = fin.map_or(0.0, |u| keys(u, &[(5.6, 0.0), (6.1, 1.0), (9.0, 1.0), (9.4, 0.0)]));
        if up > 0.0 && wide > big {
            for i in 0..many * 3 {
                let v = t * 0.35 + rnd(i as f32 + 3.0);
                let u = v.fract();
                let (ax, ay) = (20.0 + (wide - 40.0) * rnd(i as f32 * 3.0 + v.floor() % 512.0), 520.0 - 540.0 * u);
                if (ax - x).abs() < big / 2.0 - 6.0 {
                    continue;
                }
                p.al = up * 0.9 * (PI * u).sin();
                for r in 0..3 {
                    for j in -3i32..=3 {
                        p.rect(ax + j as f32 * 3.9, ay + j.abs() as f32 * 3.9 + r as f32 * 9.0, 4.0, 4.0, 0x2A9C8B);
                    }
                }
            }
        }
        p.al = 1.0;
        f.wordless(false);
        if let Some(b) = boxed {
            // the box of words out of the same face, as big as fits there
            let s = words.2 / (b.2 - b.0);
            let (bx, by) = (words.0 - words.2 / 2.0, words.1 + (b.1 - 360.0) * s);
            let (w, h) = ((words.2 * px).round() as u32, ((b.3 - b.1) * s * px).round() as u32);
            let at = (-from(bx, c.0), -from(by, c.1));
            // (only by those that have some of it)
            if at.0 < side as i32 && at.1 < side as i32 && at.0 + w as i32 > 0 && at.1 + h as i32 > 0 {
                if let Some(mut words) = Pixmap::new(w, h) {
                    paint_part(f, still, &mut words, (480.0 * s * px).round() as usize, ((b.0 * s * px).round() as i32, (b.1 * s * px).round() as i32));
                    pm.draw_pixmap(at.0, at.1, words.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                }
            }
        }
    }
}
/// Lightning from one place to another, in the app's own squares.
fn bolt(p: &mut Pen, a: (f32, f32), b: (f32, f32), seed: f32, al: f32) {
    let mut l = vec![a];
    for i in 1..=9 {
        let k = i as f32 / 9.0;
        let off = if i < 9 { 1.0 } else { 0.0 };
        l.push((mix(a.0, b.0, k) + if (b.1 - a.1).abs() > 100.0 { (rnd(seed + i as f32 + 0.3) - 0.5) * 58.0 * off } else { 0.0 }, mix(a.1, b.1, k) + (rnd(seed + i as f32) - 0.5) * 58.0 * off));
    }
    let q = |v: f32| (v / 3.0).round() * 3.0;
    p.with(|p| {
        p.al *= al;
        for (col, big, n) in [(0x785F28, 12.0, 6), (pen::PURE, 5.0, 8)] {
            for w in l.windows(2) {
                for j in 0..n {
                    let k = j as f32 / n as f32;
                    let d = (big - 6.0) / 2.0;
                    p.rect(q(mix(w[0].0, w[1].0, k)) - d, q(mix(w[0].1, w[1].1, k)) - d, big, big, col);
                }
            }
        }
    });
}
