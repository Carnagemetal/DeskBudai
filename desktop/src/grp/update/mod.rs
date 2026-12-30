//! What several Companions do together while the app is being updated, and once it is: each scene goes right across their
//! windows. An update takes minutes and the Companions close and start again in the middle of it, so a scene comes in two
//! goes. It plays as far as the update has got and waits there, and after the restart it goes on from `rest` to the end.
//!
//! A scene is worked out from the time alone, by every window for itself: each draws its own 250 units of it. pen.rs: how
//! it's drawn. gather.rs: which fits, and where the windows go for it. live.rs: what's going on in this window. The rest: the
//! scenes. Level Up, Evolution and Power Up are the face's own (upgrade.rs in the bot's code), with what goes between the
//! windows added in ours.rs.

use crate::grp::{cl, ease, keys, mix};
use crate::spring::Eyes;
use pen::{C, Eye2, Pen};

mod boss;
pub mod calls;
pub mod gather;
mod gig;
pub mod guests;
pub mod inbox;
pub mod ink;
mod lab;
pub mod live;
mod ours;
pub mod pen;
mod potion;
mod robot;
pub mod small;
mod space;
mod storm;
pub mod theme;
mod vault;

pub const PI: f32 = std::f32::consts::PI;
pub const TAU: f32 = std::f32::consts::TAU;

/// Where each window is when `many` of them play a scene, (column, row), in the order they're cast: all in one row.
pub fn row(many: usize) -> &'static [(i32, i32)] {
    const ALL: [(i32, i32); 8] = [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0), (7, 0)];
    &ALL[..many.min(8)]
}
/// The same in two rows, the top one first and the bottom one full: two are one on top of the other, four are a square.
pub fn rows(many: usize) -> &'static [(i32, i32)] {
    const ALL: [&[(i32, i32)]; 9] = [
        &[],
        &[(0, 0)],
        &[(0, 0), (0, 1)],
        &[(0, 0), (0, 1), (1, 1)],
        &[(0, 0), (1, 0), (0, 1), (1, 1)],
        &[(0, 0), (1, 0), (0, 1), (1, 1), (2, 1)],
        &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)],
        &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (3, 1)],
        &[(0, 0), (1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1), (3, 1)],
    ];
    ALL[many.min(8)]
}
/// The times of a scene for four, shared out over `n` turns: the first and the last stay where they are.
pub fn turns(q: &[f32], n: usize) -> Vec<f32> {
    let last = q.len() - 1;
    (0..n).map(|i| {
        if n == 1 {
            return q[last];
        }
        let u = (i * last) as f32 / (n - 1) as f32;
        let k = (u as usize).min(last.saturating_sub(1));
        mix(q[k], q[(k + 1).min(last)], u - k as f32)
    }).collect()
}
/// Where the chat box's window on a scene is by itself, in columns from the left (0 is the first one's middle): it goes along
/// from `a` to `b` (s).
pub fn along(t: f32, many: usize, a: f32, b: f32) -> f32 {
    (many as f32 - 1.0) * cl((t - a) / (b - a))
}

pub struct Scene {
    pub name: &'static str,
    /// where the windows are for that many: `row` or `rows`
    pub cells: fn(usize) -> &'static [(i32, i32)],
    /// how many it can be played by, and how many it was first drawn for
    pub few: usize,
    pub many: usize,
    pub best: usize,
    /// how long it is as it was filmed (s), and when the six notes come
    pub len: f32,
    pub win: f32,
    /// it waits at this time until this much of the update (per cent) is in
    pub gates: fn(usize) -> Vec<(u8, f32)>,
    /// where it waits for the new version to start, and goes on from
    pub rest: f32,
    /// the bar comes out and goes in at these times
    pub bar: (f32, f32),
    pub label: &'static str,
    pub lab: C,
    pub col: fn(f32, usize) -> C,
    pub num: C,
    /// how full the bar is when it's only being shown
    pub script: fn(f32, usize) -> f32,
    /// who the story is with, for where there's only room for a few of them: the column in the middle
    pub view: fn(f32, usize) -> f32,
    /// one window of it
    pub draw: fn(&mut Pen, &At),
    pub sound: fn(&mut Beat, usize),
}

/// The themed ones, by number.
pub static SCENES: [Scene; 8] = [boss::SCENE, space::SCENE, lab::SCENE, vault::SCENE, potion::SCENE, gig::SCENE, robot::SCENE, storm::SCENE];

/// Themed scene number `n` as this many of them play it: after `SCENES` come the ones in theme/, which are different for one
/// on its own and for a group.
pub fn scene(n: u8, many: usize) -> Option<&'static Scene> {
    let n = n as usize;
    match n.checked_sub(SCENES.len()) {
        None => SCENES.get(n),
        Some(n) => [theme::SOLO, theme::GROUP].iter().filter_map(|l| l.get(n)).find(|s| (s.few..=s.many).contains(&many)),
    }
}
/// How many it was first drawn for, as a group.
pub fn best(n: u8) -> Option<usize> {
    let n = n as usize;
    SCENES.get(n).or_else(|| theme::GROUP.get(n.checked_sub(SCENES.len())?)).map(|s| s.best)
}
/// How many there are, and what one is called.
pub const fn many() -> usize {
    SCENES.len() + theme::GROUP.len()
}
pub fn called(n: u8) -> Option<&'static str> {
    let n = n as usize;
    SCENES.get(n).or_else(|| theme::GROUP.get(n.checked_sub(SCENES.len())?)).map(|s| s.name)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Who {
    pub look: Eyes,
    pub name: String,
}

/// One moment, in one window.
pub struct At<'a> {
    /// how far the story is (s), and a clock that never stops, for whatever moves all the time
    pub t: f32,
    pub c: f32,
    /// how much of the update is in, 0 to 1
    pub k: f32,
    /// how long it has been waiting at a gate (s)
    pub held: f32,
    /// it's a real one (which may wait), and not only being shown
    pub real: bool,
    /// everyone, in the order they're cast, and which one's window this is
    pub who: &'a [Who],
    pub i: usize,
    /// the old version, and the new one (nothing: it's only for fun)
    pub from: &'a str,
    pub to: &'a str,
}
impl At<'_> {
    /// Someone's eyes, wherever the pen is. While nothing goes on they blink now and then.
    pub fn eyes(&self, p: &mut Pen, i: usize, e: Eye2) {
        self.eyes_in(p, i, e, None);
    }
    /// The same, with this much of another colour in them.
    pub fn eyes_in(&self, p: &mut Pen, i: usize, mut e: Eye2, col: Option<(C, f32)>) {
        if self.held > 0.4 {
            let every = 3.7 + i as f32 * 0.6;
            let u = (self.c + i as f32 * 1.3) % every;
            e.open *= 1.0 - 0.94 * hill(u, 0.0, 0.26) * ease((self.held - 0.4) / 0.4);
        }
        if let Some(w) = self.who.get(i) {
            let look = col.map_or(w.look, |(c, k)| Eyes { col: pen::rgb(pen::blend(pen::hex(w.look.col), c, k)), ..w.look });
            p.eyes(&look, &e);
        }
    }
    pub fn hue(&self, i: usize) -> C {
        self.who.get(i).map_or(pen::WHITE, |w| pen::hex(w.look.col))
    }
    /// What it's called, in the letters the scenes have.
    pub fn called(&self, i: usize, most: usize) -> String {
        self.who.get(i).map_or(String::new(), |w| pen::plain(&w.name, most))
    }
    pub fn name(&self, p: &mut Pen, i: usize, x: f32, y: f32, px: f32) {
        p.word(&self.called(i, 16), x, y, px, self.hue(i), pen::Al::Mid);
    }
}

/// A smooth bump: 0 at `a` and `b`, 1 half way.
pub fn hill(t: f32, a: f32, b: f32) -> f32 {
    if t <= a || t >= b { 0.0 } else { (PI * (t - a) / (b - a)).sin().powi(2) }
}
pub fn blink(e: &mut Eye2, t: f32, a: f32) {
    if t > a && t < a + 0.23 {
        e.open *= 1.0 - 0.94 * (PI * ease((t - a) / 0.23)).sin();
    }
}
/// It smiles from `a` to `b`, with one small hop.
pub fn joyful(e: &mut Eye2, t: f32, a: f32, b: f32, hop: f32) {
    e.joy = e.joy.max(keys(t, &[(a, 0.0), (a + 0.28, 1.0), (b, 1.0), (b + 0.4, 0.0)]));
    e.y -= hop * hill(t, a, a + 0.45);
}

// -------------------------------------------------------------------------------- the sounds ---

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Noise {
    Square,
    Sine,
    Hiss,
}
/// What's heard and when, in the app's own three kinds of sound.
#[derive(Default)]
pub struct Beat {
    /// when (s), its pitch at each end (Hz), how long (ms), how loud, what it is
    pub all: Vec<(f32, f32, f32, i32, f32, Noise)>,
}
impl Beat {
    pub fn at(&mut self, t: f32, from: f32, to: f32, ms: i32, loud: f32, what: Noise) {
        self.all.push((t, from, to, ms, loud, what));
    }
    /// The six notes every update ends with.
    fn notes(&mut self, t: f32) {
        for (f, ms, at) in [(784.0, 80, 0.0), (1047.0, 80, 0.08), (1319.0, 80, 0.16), (1568.0, 150, 0.24), (1319.0, 90, 0.43), (1568.0, 460, 0.52)] {
            self.at(t + at, f, f, ms, 0.2, Noise::Square);
        }
    }
}
impl Scene {
    /// Everything that's heard in it, with that many.
    pub fn beats(&self, many: usize) -> Beat {
        let mut b = Beat::default();
        (self.sound)(&mut b, many);
        if self.win >= 0.0 {
            b.notes(self.win);
        }
        b
    }
    /// When stretch `n` of it begins (s): at the start, at each gate, and where it waits for the new version.
    fn begins(&self, n: u8, many: usize) -> f32 {
        let gates = (self.gates)(many);
        match (n as usize).checked_sub(1) {
            None => 0.0,
            Some(i) => gates.get(i).map_or(if i > gates.len() { self.len } else { self.rest }, |g| g.1),
        }
    }
    /// One window of it, onto a picture of that window.
    pub fn paint(&self, pm: &mut tiny_skia::Pixmap, a: &At) {
        pm.fill(tiny_skia::Color::BLACK);
        let k = pm.width() as f32 / 250.0;
        (self.draw)(&mut Pen::new(pm, k, 0.0, 0.0), a);
    }
    /// How far out the bar is.
    pub fn bar_out(&self, t: f32) -> f32 {
        keys(t, &[(self.bar.0, 0.0), (self.bar.0 + 0.45, 1.0), (self.bar.1, 1.0), (self.bar.1 + 0.4, 0.0)])
    }
}

/// All of a scene at once, for one that's only being shown.
pub const WHOLE: u8 = 99;
/// What's heard in a stretch of themed scene `n` with that many, 16 kHz. `speed`: how fast it plays (1 as it was filmed).
pub fn sound(n: u8, stretch: u8, many: usize, speed: f32) -> Vec<i16> {
    let Some(s) = scene(n, many) else { return vec![] };
    let (from, to) = if stretch == WHOLE { (0.0, s.len) } else { (s.begins(stretch, many), s.begins(stretch.saturating_add(1), many)) };
    let l: Vec<_> = s.beats(many).all.into_iter().filter(|b| b.0 >= from && b.0 < to).collect();
    played(l.into_iter(), from, speed)
}
/// These sounds as they're played, from `from` (s) on.
fn played(l: impl Iterator<Item = (f32, f32, f32, i32, f32, Noise)>, from: f32, speed: f32) -> Vec<i16> {
    let ms = |t: f32| ((t - from) * 1000.0 / speed).round() as i32;
    let l: Vec<_> = l.filter(|b| b.0 >= from).collect();
    let long = l.iter().map(|b| ms(b.0) + b.3).max().unwrap_or(0).max(0) as usize;
    let mut out = vec![0; long * 16];
    for (t, a, b, len, loud, what) in l {
        crate::face::fanfare::other(ms(t), a, b, len, loud, what as u8, &mut out);
    }
    out
}

// ------------------------------------------------------------------------------------ the bar ---

/// How tall the bar is, for a group this many windows wide, in units of 250 to a window.
pub fn bar_tall(many: usize) -> f32 {
    if many < 2 { 70.0 } else { 50.0 }
}
/// The bar that slides out from under the lowest row, as wide as that is. The pen's nought is that row's bottom left corner.
/// `out`: how far out it is; `k`: how full.
#[allow(clippy::too_many_arguments)]
pub fn bar(p: &mut Pen, many: usize, out: f32, k: f32, label: &str, lab: C, col: C, num: C) {
    if out <= 0.001 || many == 0 {
        return;
    }
    let (w, h, thin) = (many as f32 * 250.0, bar_tall(many), many < 2);
    p.save();
    p.only(0.0, 0.0, w, h);
    p.shift(0.0, -(1.0 - out) * (h + 4.0));
    // (its lower corners are round, like a window's)
    p.lump(0.0, -30.0, w, h + 30.0, 24.0, 0);
    p.lump_line(0.0, -30.0, w, h + 30.0, 24.0, pen::LINE, 1.5);
    let q = 3.0;
    let mid = if thin { 46.0 } else { h / 2.0 };
    let words = if thin { 12.0 } else { mid - 7.5 };
    let (x0, x1) = (20.0, w - 20.0);
    p.word(label, x0, words, q, lab, pen::Al::Left);
    p.word(&format!("{}%", (k * 100.0).round() as i32), x1, words, q, num, pen::Al::Right);
    let (a, b) = if thin { (x0, x1) } else { (x0 + pen::wide(label, q) + 14.0, x1 - 15.0 * q - 14.0) };
    let top = mid - 10.0;
    p.rect(a + q, top, b - a - 2.0 * q, q, pen::WHITE);
    p.rect(a + q, top + 20.0 - q, b - a - 2.0 * q, q, pen::WHITE);
    p.rect(a, top + q, q, 20.0 - 2.0 * q, pen::WHITE);
    p.rect(b - q, top + q, q, 20.0 - 2.0 * q, pen::WHITE);
    let full = b - a - 4.0 * q;
    p.rect(a + 2.0 * q, top + 2.0 * q, full.min((full * k.clamp(0.0, 1.0) / 4.0).round() * 4.0), 20.0 - 4.0 * q, col);
    p.back();
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use tiny_skia::Pixmap;

    pub fn crew(n: usize, theme: u8) -> Vec<Who> {
        let l = [("Pip", 0xF5BC5D), ("Sprout", 0x7FE0A8), ("DeskBudai \u{2605}", 0xF6F6F8), ("Coco", 0xFF9E8C), ("Luna", 0xC6A6FF), ("Juno", 0x94BEFF), ("Sunny", 0xF2E27A), ("Misty", 0x7FD4FF)];
        l.iter().take(n).map(|(name, c)| Who { look: Eyes { theme, col: pen::rgb(*c), upright: false }, name: (*name).into() }).collect()
    }
    /// Raw pictures to look at (RGBA): `UPDSHOTS=folder`, for one scene `UPDONE=its number`, at `UPDAT=1.5,3`.
    #[test]
    fn update_shots() {
        let Ok(dir) = std::env::var("UPDSHOTS") else { return };
        let get = |k: &str| std::env::var(k).ok();
        let side: usize = get("UPDSIDE").and_then(|s| s.parse().ok()).unwrap_or(250);
        let theme = get("UPDTHEME").and_then(|s| s.parse().ok()).unwrap_or(2);
        for (n, s) in SCENES.iter().enumerate().filter(|(n, _)| get("UPDONE").is_none_or(|o| o == n.to_string())) {
            let who = crew(get("UPDWHO").and_then(|s| s.parse().ok()).unwrap_or(s.best), theme);
            let times: Vec<f32> = get("UPDAT").map(|l| l.split(',').map(|t| t.parse().unwrap()).collect()).unwrap_or_else(|| (0..8).map(|i| 0.6 + i as f32 * (s.len - 0.9) / 7.0).collect());
            let cells = (s.cells)(who.len());
            let (cols, rows) = (cells.iter().map(|c| c.0).max().unwrap() as usize + 1, cells.iter().map(|c| c.1).max().unwrap() as usize + 1);
            let foot = (bar_tall(cols) * side as f32 / 250.0) as usize + 8;
            let (w, h) = (cols * side, (rows * side + foot) * times.len());
            let mut sheet = Pixmap::new(w as u32, h as u32).unwrap();
            sheet.fill(tiny_skia::Color::from_rgba8(60, 70, 90, 255));
            for (m, t) in times.iter().enumerate() {
                let top = m * (rows * side + foot);
                let k = (s.script)(*t, who.len());
                for (i, c) in cells.iter().enumerate() {
                    let mut pm = Pixmap::new(side as u32, side as u32).unwrap();
                    s.paint(&mut pm, &At { t: *t, c: *t, k, held: 0.0, real: false, who: &who, i, from: "0.10.1", to: "0.10.2" });
                    sheet.draw_pixmap(c.0 * side as i32, top as i32 + c.1 * side as i32, pm.as_ref(), &Default::default(), Default::default(), None);
                }
                bar(&mut Pen::new(&mut sheet, side as f32 / 250.0, 0.0, (top + rows * side) as f32), cols, s.bar_out(*t), k, s.label, s.lab, (s.col)(*t, who.len()), s.num);
            }
            std::fs::write(format!("{dir}/{n}-{}-{w}x{h}.rgba", who.len()), sheet.data()).unwrap();
        }
    }
}
