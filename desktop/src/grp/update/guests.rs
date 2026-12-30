//! Guests: more windows with eyes in them, that come out of the tray for an animation that takes more Companions than there
//! are, and slip away again as it ends. They're only pictures. The one that draws the bar shows them all, and each is
//! worked out the way a Companion's own part is (live.rs), so nobody has to be told about them. If they're called in (calls/),
//! they and what brings them are all in one picture till they're in their places, and again when they go.

use super::gather::is_guest;
use super::calls::{Ground, Role, Stage, T};
use super::live::{Guest as Way, Home, Told, Upd};
use super::pen::{Pen, REST};
use super::{Who, hill};
use crate::bar::Pic;
use crate::grp::{ease, mix, ph};
use crate::skin::{Shape, Skin};
use std::sync::Arc;
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

/// How big it is as it leaves the tray.
const SMALL: f32 = 0.12;

struct Guest {
    id: String,
    upd: Upd,
    look: crate::spring::Eyes,
    size: u16,
    /// it's just there, with no time to come from the tray (ms by its window's clock)
    pops: Option<u64>,
    mid: Option<(f32, f32)>,
    skin: Option<(Skin, Key)>,
    pic: Option<Pic>,
    drawn: u64,
    /// it's on its way, as this one of them
    way: Option<usize>,
}
type Key = (u16, u32, bool, [bool; 4]);

/// How they're drawn: as the one that shows them is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style {
    pub dpi: u32,
    pub lined: bool,
    pub bright: u8,
}

#[derive(Default)]
pub struct Guests {
    all: Vec<Guest>,
    ground: Ground,
    /// while they come or go: the picture they're all in, where its corner is, and when it was drawn
    air: Option<(Pixmap, (i32, i32))>,
    drawn: u64,
}
impl Guests {
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    /// What this window has been told: if it's the one that shows them, they are too. `tray`: where they come from.
    pub fn hear(&mut self, told: &[Told], me: &str, who: &dyn Fn(&str) -> Who, ground: Ground, speed: f32, now: u64, clock: i64) {
        self.ground = ground;
        let tray = ground.tray;
        for t in told {
            if let Told::Go(g) = t {
                // (whatever was on before makes way)
                self.all.clear();
                if g.host != me || g.real_ones {
                    continue;
                }
                let quick = g.at - g.start < 700;
                for s in g.seats.iter().filter(|s| is_guest(&s.id)) {
                    let mut upd = Upd::default();
                    (upd.speed, upd.ground) = (speed, ground);
                    let from = if quick { Home { at: s.at, side: g.side } } else { at_tray(tray, g.side) };
                    upd.hear(vec![t.clone()], &s.id, who, &|_| None, from, now, clock);
                    if quick {
                        upd.belongs(at_tray(tray, g.side));
                    }
                    let look = upd.look().unwrap_or(who(me).look);
                    self.all.push(Guest { id: s.id.clone(), upd, look, size: g.size, pops: quick.then_some(now), mid: None, skin: None, pic: None, drawn: 0, way: None });
                }
                continue;
            }
            for g in &mut self.all {
                g.upd.hear(vec![t.clone()], &g.id, who, &|_| None, Home::default(), now, clock);
            }
        }
    }
    /// They're gone at once.
    pub fn clear(&mut self) {
        (self.all, self.air) = (vec![], None);
    }
    /// The picture they're all in while they come or go, and where its corner is on the screen.
    pub fn air(&self) -> Option<&(Pixmap, (i32, i32))> {
        self.air.as_ref()
    }
    /// That picture is a new one.
    pub fn fresh(&self, now: u64) -> bool {
        self.drawn == now
    }
    /// Those that are on their way, and what brings them.
    fn on_the_way(&mut self, how: Style, now: u64) {
        let mut call: Option<(Arc<Stage>, T, f32)> = None;
        self.all.retain_mut(|g| {
            let way = g.upd.guest(now);
            g.way = match &way {
                Way::Comes(s, i, t, k) => {
                    call = Some((s.clone(), *t, *k));
                    Some(*i)
                }
                _ => None,
            };
            !matches!(way, Way::Gone)
        });
        let Some((s, t, k)) = call else {
            self.air = None;
            return;
        };
        // (a big one takes its time: then half as often)
        let every = if self.air.as_ref().is_some_and(|a| a.0.width() * a.0.height() > 1_500_000) { 30 } else { 14 };
        if self.air.is_some() && now.saturating_sub(self.drawn) < every {
            return;
        }
        self.drawn = now;
        let mut pics: Vec<Option<Pixmap>> = Vec::new();
        pics.resize_with(self.all.len(), || None);
        std::thread::scope(|scope| {
            let l: Vec<_> = self.all.iter_mut().filter_map(|g| Some((g.way?, g))).filter(|(i, _)| s.spot(*i, t).is_some()).map(|(i, g)| {
                let s = &s;
                (i, scope.spawn(move || g.window(how, now, Some((s, i, t))).map(|(px, w, h)| pixmap(px, w, h))))
            }).collect();
            for (i, p) in l {
                if let Some(to) = pics.get_mut(i) {
                    *to = p.join().ok().flatten().flatten();
                }
            }
        });
        self.air = s.air(&pics, t, k, self.ground.area);
    }
    /// A picture's worth later. (With many of them half as often, and each on a processor of its own.)
    pub fn tick(&mut self, how: Style, now: u64) {
        for g in &mut self.all {
            g.mid = g.upd.tick(&g.id, false, now);
        }
        self.all.retain(|g| g.mid.is_some());
        self.on_the_way(how, now);
        let every = if self.all.len() > 2 { 30 } else { 14 };
        std::thread::scope(|s| {
            for g in self.all.iter_mut().filter(|g| g.way.is_none()).filter(|g| now.saturating_sub(g.drawn) >= every || now < g.drawn || g.pic.is_none() || g.travels()) {
                s.spawn(move || g.draw(how, now));
            }
        });
    }
    /// Which of them have a window just now, and each one's picture and its corner, if that's a new one.
    pub fn windows(&self, now: u64) -> Vec<(&str, Option<&Pic>, (i32, i32))> {
        self.all.iter().filter(|g| g.way.is_none()).map(|g| {
            let (m, p) = (g.mid.unwrap_or_default(), g.pic.as_ref());
            let (w, h) = p.map_or((0.0, 0.0), |p| (p.w as f32, p.h as f32));
            (g.id.as_str(), p.filter(|_| g.drawn == now), ((m.0 - w / 2.0).round() as i32, (m.1 - h / 2.0).round() as i32))
        }).collect()
    }
}
fn at_tray(t: (f32, f32), side: i32) -> Home {
    Home { at: (t.0 as i32 - side / 2, t.1 as i32 - side / 2), side }
}
impl Guest {
    fn travels(&self) -> bool {
        self.upd.there < 1.0
    }
    /// Its window as it is now: the pixels, and how wide and high that is.
    fn window(&mut self, how: Style, now: u64, call: Option<(&Stage, usize, T)>) -> Option<(&[u32], usize, usize)> {
        let key = (self.size, how.dpi, how.lined, self.upd.joins(now).unwrap_or_default());
        if self.skin.as_ref().is_none_or(|s| s.1 != key) {
            self.skin = Some((Skin::shaped(key.0, key.1, false, key.2, Shape { joins: key.3, ..Default::default() }), key));
        }
        let (skin, _) = self.skin.as_mut()?;
        // (a call's things go right to the edges, like the shows)
        let (w, h, wide) = (skin.w, skin.h, skin.w - 2 * skin.margin);
        let full = if call.is_some() { wide } else { skin.side };
        let mut face = Pixmap::new(full as u32, full as u32)?;
        face.fill(tiny_skia::Color::BLACK);
        // its own eyes: they look where it's going, and blink now and then
        let mut e = REST;
        if let Some((s, i, t)) = call {
            e = s.eyes(Role::Guest(i), t);
            s.guest(&mut face, i, t, false);
        } else if let Some(p) = self.upd.pose(now) {
            (e.x, e.y, e.open) = ((p.x + p.look.0 * 60.0) * 0.52, (p.y + p.look.1 * 50.0) * 0.52, p.open[0]);
        }
        let own = self.id.bytes().last().unwrap_or(0) as u64;
        e.open *= 1.0 - 0.94 * hill(((now + own * 830) % 4300) as f32 / 1000.0, 0.0, 0.24);
        let edge = ((full - skin.side) / 2) as f32;
        Pen::new(&mut face, skin.side as f32 / 250.0, edge, edge).eyes(&self.look, &e);
        if let Some((s, i, t)) = call {
            s.guest(&mut face, i, t, true);
        }
        let px = match (call.is_none() && self.upd.covers(now)).then(|| self.upd.picture(wide, &face, now)).flatten() {
            Some(all) => skin.compose_whole(all, how.bright),
            None if call.is_some() => skin.compose_whole(&face, how.bright),
            None => skin.compose(&face, how.bright),
        };
        Some((px, w, h))
    }
    fn draw(&mut self, how: Style, now: u64) {
        self.drawn = now;
        // smaller, the nearer it is to the tray
        let (size, seen) = match self.pops {
            Some(t) if now < t + 300 => (mix(0.8, 1.0, ease((now - t) as f32 / 300.0)), ph((now - t) as f32, 0.0, 200.0)),
            _ => (mix(SMALL, 1.0, ease(self.upd.there)), ph(self.upd.there, 0.0, 0.12)),
        };
        self.pic = self.window(how, now, None).and_then(|(px, w, h)| if size >= 1.0 && seen >= 1.0 { Some(Pic { px: px.to_vec(), w, h }) } else { shrunk(px, w, h, size, seen) });
    }
}
/// A picture (premultiplied, as Windows wants it) at `k` of its size and `seen` of the way solid.
fn shrunk(px: &[u32], w: usize, h: usize, k: f32, seen: f32) -> Option<Pic> {
    let from = pixmap(px, w, h)?;
    let (sw, sh) = (((w as f32 * k).ceil() as u32).max(1), ((h as f32 * k).ceil() as u32).max(1));
    let mut to = Pixmap::new(sw, sh)?;
    let how = PixmapPaint { opacity: seen, quality: FilterQuality::Bilinear, ..Default::default() };
    to.draw_pixmap(0, 0, from.as_ref(), &how, Transform::from_scale(k, k), None);
    Some(crate::bar::pic(&to))
}
fn pixmap(px: &[u32], w: usize, h: usize) -> Option<Pixmap> {
    let mut from = Pixmap::new(w as u32, h as u32)?;
    for (o, c) in from.data_mut().chunks_exact_mut(4).zip(px) {
        o.copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8]);
    }
    Some(from)
}
