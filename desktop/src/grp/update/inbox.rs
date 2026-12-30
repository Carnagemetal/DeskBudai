//! The same animations in the chat box that joined Companions share: its shelf becomes the stage, with the update's bar under
//! it. Up to four windows go across; of a longer row four are seen, and the view goes along to whoever has a turn, with the
//! whole row to begin and to end with. Only the one that has the box knows about it: nobody's window goes anywhere.
//!
//! Those in theme/tale.rs can be big instead: one tall picture over all the messages, while nobody's using the box. A lone
//! Companion's own box can have those, too.

use super::gather::OWN;
use super::live::{Home, Told, Upd};
use super::pen::Pen;
use super::theme::{kit, tale};
use super::{Who, along, bar_tall, scene, theme};
use crate::face::pixface::PixFace;
use crate::grp::{cl, ease, mix};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

/// How many are seen at once, and the first and last moments when all of them are (s, and how long it takes to change).
const SEEN: f32 = 4.0;
const WHOLE: f32 = 1.2;
const ZOOM: f32 = 0.9;
/// A window's side while it's worked out: any will do.
const SIDE: i32 = 250;

struct One {
    id: String,
    upd: Upd,
    cell: (i32, i32),
}
#[derive(Default)]
pub struct InBox {
    all: Vec<One>,
    host: usize,
    me: String,
    n: u8,
    /// where the view is, in windows from the left: it goes along smoothly
    x: Option<f32>,
    was: u64,
    on: bool,
    /// over all the messages; its last picture, when that was begun and how long it took (ms)
    big: Option<&'static tale::Tale>,
    drawn: Option<(Pixmap, u64, u64)>,
    /// it can't be shown after all: the bridge is to be told
    pub off: bool,
}
impl InBox {
    pub fn on(&self) -> bool {
        self.on
    }
    /// It's over at once: the box is wanted. True: something was playing.
    pub fn stop(&mut self) -> bool {
        if self.on {
            kit::forget();
        }
        (self.big, self.drawn) = (None, None);
        self.all.clear();
        std::mem::take(&mut self.on)
    }
    pub fn big(&self) -> bool {
        self.big.is_some() && self.on
    }
    /// Somebody's back at the box: a big one is over at once, or goes on small if it's an update that's coming in. True: it's
    /// over.
    pub fn make_way(&mut self) -> bool {
        if !self.big() {
            return false;
        }
        if self.for_fun() {
            return self.stop();
        }
        (self.big, self.drawn, self.x) = (None, None, None);
        false
    }
    /// It has nothing to do with an update.
    pub fn for_fun(&self) -> bool {
        self.all.get(self.host).is_some_and(|o| o.upd.for_fun())
    }
    /// `alone`: nobody has used the box for so long that it may be filled. `shelf`: several share it, so there's room for a
    /// small one.
    #[allow(clippy::too_many_arguments)]
    pub fn hear(&mut self, told: &[Told], (alone, shelf): (bool, bool), me: &str, who: &dyn Fn(&str) -> Who, own: &dyn Fn(&str) -> Option<PixFace>, now: u64, clock: i64) {
        for t in told {
            if let Told::Go(g) = t {
                self.stop();
                if !g.boxed || g.host != me {
                    continue;
                }
                self.all = g.seats.iter().map(|s| {
                    let mut upd = Upd::default();
                    upd.speed = 1.0;
                    upd.hear(vec![t.clone()], &s.id, who, own, Home { at: s.at, side: g.side }, now, clock);
                    One { id: s.id.clone(), upd, cell: s.cell }
                }).collect();
                self.host = g.seats.iter().position(|s| s.id == me).unwrap_or(0);
                (self.me, self.n, self.x, self.on) = (me.into(), g.n, None, true);
                self.big = g.n.checked_sub(OWN).filter(|_| alone).and_then(|n| theme::tale(scene(n, g.seats.len())?));
                if self.big.is_none() && !shelf {
                    // (one Companion's box has no shelf for a small one, and somebody has just come back to it)
                    self.off = self.stop();
                }
                continue;
            }
            for o in &mut self.all {
                o.upd.hear(vec![t.clone()], "", who, own, Home::default(), now, clock);
            }
        }
    }
    /// A picture's worth later. It gives the sounds that are to be heard now.
    pub fn tick(&mut self, now: u64) -> Vec<super::live::Sound> {
        if !self.on {
            return vec![];
        }
        // (nobody has anywhere to go, so it's over as it gives way to the shelf)
        let me = self.me.clone();
        for (i, o) in self.all.iter_mut().enumerate() {
            o.upd.tick(if i == self.host { &me } else { "" }, false, now);
        }
        let Some(o) = self.all.get_mut(self.host).filter(|o| o.upd.on() && !o.upd.gone(now)) else {
            self.stop();
            return vec![];
        };
        std::mem::take(&mut o.upd.sounds)
    }
    /// A big one, for all of the box down to the field: `w` by `h` real pixels, the messages from `top` down. Where there's
    /// nothing of it, it can be seen through. `eyes`: where each one's eyes are on the shelf, by its id, and how big a window
    /// is there, in 250ths.
    pub fn picture_big(&mut self, (w, h): (usize, usize), top: usize, eyes: &[(String, (f32, f32), f32)], now: u64) -> Option<&Pixmap> {
        let f = self.big.filter(|_| self.on)?;
        let host = &self.all.get(self.host)?.upd;
        // (a big box is a lot to draw: never more than half of the time)
        let fits = |d: &(Pixmap, u64, u64)| (d.0.width() as usize, d.0.height() as usize) == (w, h);
        if !self.drawn.as_ref().is_some_and(|d| fits(d) && now >= d.1 && now - d.1 < (d.2 * 2).min(250)) {
            let (mut pm, begun) = (Pixmap::new(w as u32, h as u32)?, std::time::Instant::now());
            let (wide, high) = (w as f32, h.saturating_sub(top) as f32);
            // (with an update its bar is under the picture, as wide as two windows at least and four at most)
            let many = self.all.len().clamp(2, 4);
            let one = wide / many as f32 / 250.0;
            let foot = if host.for_fun() { 0.0 } else { (bar_tall(many) * one).ceil() };
            let bar = host.bar_now(now).filter(|b| b.0 > 0.0);
            let from: Vec<((f32, f32), f32)> = self.all.iter().enumerate().map(|(i, o)| {
                // (a guest comes up from below)
                let here = eyes.iter().find(|e| o.id == e.0);
                here.map_or((((i as f32 + 0.5) * wide / self.all.len() as f32, high + 60.0), 0.2), |e| ((e.1.0, e.1.1 - top as f32), e.2))
            }).collect();
            host.moment(now, |s, a| {
                let mut p = Pen::new(&mut pm, 1.0, 0.0, top as f32);
                if foot > 0.0 {
                    let out = s.bar_out(a.t);
                    p.rect_a(0.0, high - foot, wide, foot, 0, out);
                }
                tale::in_chat(&mut p, a, f, (wide, high - foot), &from);
            })?;
            if let Some((out, k, label, lab, col, num)) = bar {
                let mut p = Pen::new(&mut pm, one, 0.0, h as f32 - foot);
                super::bar(&mut p, many, out, k, label, lab, col, num);
            }
            self.drawn = Some((pm, now, begun.elapsed().as_millis() as u64));
        }
        self.drawn.as_ref().map(|d| &d.0)
    }
    /// The stage, `w` by `h` real pixels, and how far it has taken over from the shelf.
    pub fn picture(&mut self, w: usize, h: usize, now: u64) -> Option<(Pixmap, f32)> {
        let many = self.all.len();
        let host = self.all.get(self.host).filter(|_| self.on)?;
        let (t, long, solid) = host.upd.where_it_is(now)?;
        let bar = host.upd.bar_now(now);
        let cols = self.all.iter().map(|o| o.cell.0).max()? + 1;
        let rows = self.all.iter().map(|o| o.cell.1).max()? + 1;
        // ---- how many are seen, and which
        let near = ease((t - WHOLE) / ZOOM).min(1.0 - ease((t - (long - WHOLE - ZOOM)) / ZOOM));
        let seen = if cols as f32 > SEEN { mix(cols as f32, SEEN, near) } else { cols as f32 };
        let goal = match self.n.checked_sub(OWN).and_then(|n| scene(n, many)) {
            Some(s) => (s.view)(t, many),
            None => along(t, cols as usize, 1.5, (long - 2.5).max(2.0)),
        };
        let dt = now.saturating_sub(self.was).min(100) as f32 / 1000.0;
        self.was = now;
        let x = self.x.map_or(goal, |x| x + (goal - x) * (1.0 - (-dt * 5.0).exp()));
        self.x = Some(x);
        // ---- as big as there's room for, bar and all
        let shown = (cols as f32).min(SEEN);
        let foot = bar_tall(shown as usize) / 250.0;
        let (w0, h0) = (w as f32, h as f32);
        let full = (w0 / shown).min(h0 / (rows as f32 + foot));
        let side = full * shown / seen;
        let px = (side.ceil() as usize).max(8);
        let left = (x + 0.5 - seen / 2.0).clamp(0.0, cols as f32 - seen);
        let top = ((h0 - full * (rows as f32 + foot)) / 2.0).floor();
        let x0 = (w0 - full * shown) / 2.0;
        // (a long row is lower while all of it is seen, so that it stays on the bar)
        let drop = (full - side) * rows as f32;
        let mut pm = Pixmap::new(w as u32, h as u32)?;
        pm.fill(tiny_skia::Color::BLACK);
        let mut under = Pixmap::new(px as u32, px as u32)?;
        under.fill(tiny_skia::Color::BLACK);
        for o in &mut self.all {
            let at = (x0 + (o.cell.0 as f32 - left) * side, top + drop + o.cell.1 as f32 * side);
            // (what can't be seen isn't drawn, but it knows how far it is)
            if at.0 + side < 0.5 || at.0 > w0 - 0.5 {
                continue;
            }
            if let Some(p) = o.upd.picture(px, &under, now) {
                pm.draw_pixmap(at.0.round() as i32, at.1.round() as i32, p.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
        }
        // what's past the sides of the stage stays black
        if let Some((out, k, label, lab, col, num)) = bar.filter(|b| b.0 > 0.0) {
            let mut p = Pen::new(&mut pm, full / 250.0, x0, top + rows as f32 * full);
            super::bar(&mut p, shown as usize, out, k, label, lab, col, num);
        }
        Some((pm, cl(solid)))
    }
}

/// Lay it over the shelf, in the window's own pixels (`w` across): its corner is at `at`, and only where the box is solid.
pub fn lay(out: &mut [u32], w: usize, pm: &Pixmap, at: (usize, usize), seen: f32) {
    let a = (seen * 256.0) as u32;
    let across = pm.width() as usize;
    for (y, row) in pm.data().chunks_exact(across * 4).enumerate() {
        let from = (at.1 + y) * w + at.0;
        let Some(line) = out.get_mut(from..from + across.min(w.saturating_sub(at.0))) else { return };
        for (o, c) in line.iter_mut().zip(row.chunks_exact(4)).filter(|(o, _)| **o >> 24 == 255) {
            let mix = |sh: u32, c: u8| (((*o >> sh & 255) * (256 - a) + c as u32 * a) >> 8) << sh;
            *o = 0xFF00_0000 | mix(16, c[0]) | mix(8, c[1]) | mix(0, c[2]);
        }
    }
}
/// The same for a big one, which can be seen through in places.
pub fn lay_over(out: &mut [u32], w: usize, pm: &Pixmap, at: (usize, usize)) {
    let across = pm.width() as usize;
    for (y, row) in pm.data().chunks_exact(across * 4).enumerate() {
        let from = (at.1 + y) * w + at.0;
        let Some(line) = out.get_mut(from..from + across.min(w.saturating_sub(at.0))) else { return };
        for (o, c) in line.iter_mut().zip(row.chunks_exact(4)).filter(|(o, c)| **o >> 24 == 255 && c[3] > 0) {
            let left = 255 - c[3] as u32;
            let mix = |sh: u32, c: u8| (c as u32 + ((*o >> sh & 255) * left + 127) / 255).min(255) << sh;
            *o = 0xFF00_0000 | mix(16, c[0]) | mix(8, c[1]) | mix(0, c[2]);
        }
    }
}
/// How the bridge has them stand for it: everyone in their place, `SIDE` wide.
pub fn seat(cell: (i32, i32)) -> ((i32, i32), i32) {
    ((cell.0 * SIDE, cell.1 * SIDE), SIDE)
}
