//! The later themes: one telling for any number of Companions, and one for the whole messages' area of an open chat box. Up to
//! four stand in a row; five and more are in two, and what's big goes over both. In the chat box they're along the foot of
//! one tall picture. A scene asks its `World` how many there are and where, and never counts on more.
//!
//! hive.rs, machine.rs, road.rs, winter.rs, longship.rs: the scenes. All of them, and everyone in them, are made up for this.

use super::super::pen::Pen;
use super::super::{At, row, rows};
use super::kit::*;
use super::{Now, Pair, there};

/// How far down a window the middle of its eyes is, in squares.
pub const MID: f64 = 107.5 / SQ;

/// Where a scene is played: how big it is in squares, and the top left corner of everyone's own 80 by 80.
pub struct World {
    pub n: usize,
    pub w: f64,
    pub h: f64,
    pub cells: Vec<(f64, f64)>,
    /// the tall one, in the chat box
    pub chat: bool,
    /// there are two rows of windows
    pub two: bool,
}
impl World {
    /// Their windows side by side.
    pub fn windows(n: usize) -> World {
        let l = cells(n);
        let side = |k: fn(&(i32, i32)) -> i32| 80.0 * (l.iter().map(k).max().unwrap_or(0) + 1) as f64;
        World { n, w: side(|c| c.0), h: side(|c| c.1), cells: l.iter().map(|c| (c.0 as f64 * 80.0, c.1 as f64 * 80.0)).collect(), chat: false, two: n > 4 }
    }
    /// The chat box's messages' area, this much higher than it's wide.
    pub fn chat(n: usize, tall: f64) -> World {
        let wide = n as f64 * 80.0;
        let w = wide.max(150.0);
        let h = r(w * tall).max(120.0);
        World { n, w, h, cells: (0..n).map(|i| ((w - wide) / 2.0 + i as f64 * 80.0, h - 84.0)).collect(), chat: true, two: false }
    }
    /// It's in the lower one of two rows.
    pub fn low(&self, i: usize) -> bool {
        self.two && self.cells[i].1 > 0.0
    }
}
/// How they stand for these.
pub fn cells(n: usize) -> &'static [(i32, i32)] {
    if n < 5 { row(n) } else { rows(n) }
}

pub struct Tale {
    /// when it starts to go (s)
    pub end: f64,
    /// Companion `i`'s eyes: as they rest at the very start, and from half a second after `end`
    pub eyes: fn(&Now, &World, usize) -> Pair,
    /// behind the eyes, in front of them, the eyes, and where the middle of each pair is, in squares
    pub paint: fn(&Now, &World, &mut Px, &mut Px, &[Pair], &[(f64, f64)]),
}

/// The two pictures and everyone's eyes. `only`: the squares that are wanted (left, top, across, down).
fn layers(n: &Now, w: &World, f: &Tale, solid: f64, only: Option<(f64, f64, f64, f64)>) -> (Px, Px, Vec<Pair>) {
    let (mut back, mut front) = (Px::new(w.w as i32, w.h as i32), Px::new(w.w as i32, w.h as i32));
    if let Some(o) = only {
        back.only(o.0, o.1, o.2, o.3);
        front.only(o.0, o.1, o.2, o.3);
    }
    let eyes: Vec<Pair> = (0..w.n).map(|i| (f.eyes)(n, w, i)).collect();
    if solid > 0.0 {
        let mid: Vec<(f64, f64)> = eyes.iter().zip(&w.cells).map(|(e, c)| (c.0 + 40.0 + e.x / SQ, c.1 + MID + e.y / SQ)).collect();
        (f.paint)(n, w, &mut back, &mut front, &eyes, &mid);
        back.thin(solid);
        front.thin(solid);
    }
    (back, front, eyes)
}
fn now<'a>(a: &'a At<'a>, w: &World) -> Now<'a> {
    Now { at: a, t: a.t as f64, c: a.c as f64, many: w.n, w: w.w }
}
/// One window of it.
pub fn show(p: &mut Pen, a: &At, f: &Tale) {
    let w = World::windows(a.who.len());
    let n = now(a, &w);
    let Some(cell) = w.cells.get(a.i).copied() else { return };
    let k = there(n.t, f.end);
    let (back, front, eyes) = layers(&n, &w, f, k, Some((cell.0, cell.1, 80.0, 80.0)));
    let at = (cell.0 as i32, cell.1 as i32);
    if k > 0.0 {
        back.window(p, at);
    }
    n.eyes(p, a.i, &eyes[a.i]);
    if k > 0.0 {
        front.window(p, at);
    }
}
/// All of it at once over the chat box's messages: `wide` by `high` real pixels from the pen's nought. (`a.i` doesn't count.)
/// `from`: where everyone's eyes are while there's nothing of it, as the middle and how big (1 is 250 pixels to a window).
pub fn in_chat(p: &mut Pen, a: &At, f: &Tale, (wide, high): (f32, f32), from: &[((f32, f32), f32)]) {
    let w = World::chat(a.who.len(), (high / wide) as f64);
    let n = now(a, &w);
    let k = cl((n.t - 0.5) / 0.5).min(1.0 - cl((n.t - f.end) / 0.5));
    let (back, front, eyes) = layers(&n, &w, f, k, None);
    if k > 0.0 {
        back.fill(p, (wide, high));
    }
    // (they come down out of the shelf, and go up again)
    let down = keys(n.t, &[(0.05, 0.0), (0.65, 1.0), (f.end + 0.1, 1.0), (f.end + 0.6, 0.0)]) as f32;
    let one = wide / w.w as f32;
    for (i, e) in eyes.iter().enumerate() {
        let to = (((w.cells[i].0 + 40.0) as f32) * one, (w.cells[i].1 + MID) as f32 * one);
        let size = 80.0 * one / 250.0;
        let ((x, y), s) = from.get(i).copied().unwrap_or((to, size));
        let m = |a: f32, b: f32| a + (b - a) * down;
        p.with(|p| {
            p.shift(m(x, to.0), m(y, to.1));
            let s = m(s, size);
            p.scale(s, s);
            p.shift(-125.0, -107.5);
            n.eyes(p, i, e);
        });
    }
    if k > 0.0 {
        front.fill(p, (wide, high));
    }
}

/// Where the turns of `n` begin when they're shared out evenly from `a` to `b` (s); one on its own is at `alone` of the way.
pub fn spread(i: usize, n: usize, a: f64, b: f64, alone: f64) -> f64 {
    if n > 1 { mix(a, b, i as f64 / (n - 1) as f64) } else { mix(a, b, alone) }
}

#[cfg(test)]
pub mod tests {
    use super::super::super::Noise;
    use super::super::super::tests::crew;
    use super::*;

    fn at<'a>(t: f64, who: &'a [super::super::super::Who]) -> At<'a> {
        At { t: t as f32, c: t as f32, k: 0.0, held: 0.0, real: false, who, i: 0, from: "0.10.1", to: "" }
    }
    /// Against the films' own drawings, for 1 to 6 windows and the chat box with 1 and 3: `ORACLE=folder`, as
    /// tools/theme-oracle/any.js wrote it. Prints how many squares differ, and fails for more than `MOST` in a hundred (3).
    pub fn same_as_film(id: &str, f: &Tale) {
        let Ok(dir) = std::env::var("ORACLE") else { return };
        let most: f64 = std::env::var("MOST").ok().and_then(|m| m.parse().ok()).unwrap_or(3.0);
        let mut bad = vec![];
        for (which, many, chat) in (1..=6).map(|n| (n.to_string(), n, false)).chain([1, 3].map(|n| (format!("c{n}"), n, true))) {
            let base = format!("{dir}/{id}-{which}");
            let list: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{base}.json")).unwrap_or_else(|e| panic!("{base}.json: {e}"))).unwrap();
            let (who, w) = (crew(many, 2), if chat { World::chat(many, 406.0 / 448.0) } else { World::windows(many) });
            for m in list.as_array().unwrap() {
                let t = m["t"].as_f64().unwrap();
                let (a, solid) = (at(t, &who), m["on"].as_f64().unwrap());
                let (back, front, eyes) = layers(&now(&a, &w), &w, f, solid, None);
                for (what, px) in [("b", &back), ("f", &front)] {
                    let film = std::fs::read(format!("{base}-{t}-{what}.rgba")).unwrap();
                    assert_eq!(film.len(), px.raw().len() * 4, "{base}: another size");
                    let mut off = 0;
                    for (a, b) in px.raw().iter().zip(film.chunks_exact(4)) {
                        let own: Vec<i32> = (0..4).map(|i| if i < 3 && a[3] > 0 { a[i] as i32 * 255 / a[3] as i32 } else { a[i] as i32 }).collect();
                        off += usize::from((0..4).any(|i| (own[i] - b[i] as i32).abs() > if a[3] < 255 { 40 } else { 5 }));
                    }
                    let pc = off as f64 * 100.0 / px.raw().len() as f64;
                    if pc > 0.5 {
                        println!("{id} {which} {t} {what}: {pc:.2}% differ");
                    }
                    if pc > most {
                        bad.push(format!("{which} at {t} {what}: {pc:.2}%"));
                        std::fs::write(format!("{base}-{t}-{what}-mine.rgba"), px.raw().concat()).unwrap();
                    }
                }
                for (i, e) in eyes.iter().enumerate() {
                    let l = &m["eyes"][i];
                    let none = l["none"].as_f64().unwrap_or(0.0) > 0.0 || l["none"].as_bool() == Some(true);
                    let far = [("x", e.x), ("y", e.y), ("open", e.open), ("joy", e.joy), ("size", e.size), ("w", e.w), ("h", e.h), ("roll", e.roll), ("strain", e.strain)].iter().any(|(k, v)| (l[*k].as_f64().unwrap_or(0.0) - v).abs() > 0.03);
                    if none != e.none || !none && far {
                        bad.push(format!("{which} at {t}: eyes {i} are {e:?}, not {l}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{id}: {}", bad.join("\n"));
    }
    /// With 1 to 8 windows and 1 to 8 in the chat box: the eyes are at rest to begin and to end with, never jump, stay where
    /// they can be seen, and drawing it never goes wrong; and while it waits for an update nobody's eyes are shut or away.
    pub fn sound_and_whole(s: &super::super::super::Scene, f: &Tale) {
        assert!((0.55..3.0).contains(&(s.len as f64 - f.end)), "{}: it ends {} and is {} long", s.name, f.end, s.len);
        for many in 1..=8 {
            let who = crew(many, 2);
            for w in [World::windows(many), World::chat(many, 0.9)] {
                let mut was: Option<Vec<Pair>> = None;
                for j in 0..=(s.len * 60.0) as usize {
                    let t = j as f64 / 60.0;
                    let a = at(t, &who);
                    let n = now(&a, &w);
                    let eyes: Vec<Pair> = (0..many).map(|i| (f.eyes)(&n, &w, i)).collect();
                    let what = |i: usize| format!("{} with {many}{}, {i}'s eyes at {t:.2}: {:?}", s.name, if w.chat { " in the chat box" } else { "" }, eyes[i]);
                    for (i, e) in eyes.iter().enumerate() {
                        assert!([e.x, e.y, e.open, e.size, e.roll, e.joy].iter().all(|v| v.is_finite()), "{}", what(i));
                        if j == 0 || t >= f.end + 0.5 {
                            assert!(!e.none && [e.x, e.y, e.joy, e.roll, e.strain].iter().all(|v| v.abs() < 0.02) && [e.size, e.open, e.w, e.h].iter().all(|v| (v - 1.0).abs() < 0.02), "not at rest: {}", what(i));
                        }
                        if let Some(l) = was.as_ref().map(|w| &w[i]).filter(|l| !l.none && !e.none) {
                            assert!((e.x - l.x).hypot(e.y - l.y) < 5.5 * SQ, "a jump: {}, from {l:?}", what(i));
                        }
                    }
                    if j % 45 == 20 {
                        layers(&n, &w, f, 1.0, None);
                    }
                    was = Some(eyes);
                }
            }
            // ---- how it goes with an update
            let gates = (s.gates)(many);
            assert!(!gates.is_empty() && gates.windows(2).all(|g| g[0].0 < g[1].0 && g[0].1 < g[1].1) && gates.iter().all(|g| g.0 <= 100 && g.1 > 0.9 && g.1 < s.rest), "{} with {many}: {gates:?}, rest {}", s.name, s.rest);
            assert!((s.rest as f64) < f.end && s.bar.0 < gates[0].1 && s.bar.1 > s.rest && s.bar.1 + 0.4 < s.len, "{}: the bar", s.name);
            let k: Vec<f32> = (0..=(s.len * 20.0) as usize).map(|j| (s.script)(j as f32 / 20.0, many)).collect();
            assert!(k.windows(2).all(|k| k[0] <= k[1] + 1e-4) && k[0] < 0.01 && (s.script)(s.bar.1, many) > 0.99, "{} with {many}: how full the bar is", s.name);
            for g in gates.iter().map(|g| g.1).chain([s.rest]) {
                let a = at(g as f64, &who);
                let w = World::windows(many);
                for i in 0..many {
                    let e = (f.eyes)(&now(&a, &w), &w, i);
                    assert!(!e.none && e.open > 0.55 && e.strain <= 0.5, "{} with {many} waits at {g} with {i} like this: {e:?}", s.name);
                }
            }
            // ---- what's heard
            let b = s.beats(many).all;
            assert!(!b.is_empty() && b.iter().all(|b| b.0 >= 0.0 && b.0 < s.len && b.1 > 20.0 && b.2 > 20.0 && (10..2500).contains(&b.3) && b.4 > 0.0 && b.4 <= 0.45), "{} with {many}: {:?}", s.name, b.iter().find(|b| b.0 >= s.len || b.4 > 0.45 || b.3 >= 2500 || b.1 <= 20.0 || b.2 <= 20.0));
            let _ = Noise::Hiss;
        }
    }
    /// The whole windows turn white (or nearly) no oftener than every half a second, and three times at most.
    pub fn no_flicker(name: &str, f: &Tale, len: f32) {
        for w in [World::windows(1), World::windows(4), World::windows(6), World::chat(3, 0.9)] {
            let who = crew(w.n, 2);
            let light = |t: f64| {
                let a = at(t, &who);
                let (b, _, _) = layers(&now(&a, &w), &w, f, 1.0, None);
                b.raw().iter().map(|c| (c[0] as f64 * 0.3 + c[1] as f64 * 0.59 + c[2] as f64 * 0.11) / 255.0).sum::<f64>() / b.raw().len() as f64
            };
            let l: Vec<f64> = (0..(len * 30.0) as usize).map(|j| light(j as f64 / 30.0)).collect();
            // (a step up of a fifth of all there is within a tenth of a second)
            let mut ups: Vec<usize> = vec![];
            for j in 3..l.len() {
                if l[j] - l[j - 3] > 0.2 && ups.last().is_none_or(|u| j - u > 3) {
                    ups.push(j);
                }
            }
            assert!(ups.len() <= 3 && ups.windows(2).all(|u| u[1] - u[0] >= 15), "{name} with {} (chat {}): it flashes at {:?}", w.n, w.chat, ups.iter().map(|u| *u as f64 / 30.0).collect::<Vec<_>>());
        }
    }
    /// Raw pictures to look at (RGBA): `TALESHOTS=folder`, `TALE=part of its name`, `TALEN=5` or `c3`, `TALEAT=1.5,3`, `TALETO=0.10.2`
    /// for how it looks during an update. One under another, 250 pixels to a window.
    #[test]
    fn tale_shots() {
        let Ok(dir) = std::env::var("TALESHOTS") else { return };
        let get = |k: &str| std::env::var(k).unwrap_or_default();
        let (which, to) = (get("TALEN"), get("TALETO"));
        let (chat, many) = (which.starts_with('c'), which.trim_start_matches('c').parse().unwrap_or(4));
        for (s, f) in super::super::TALES.iter().filter(|s| s.0.name.contains(&get("TALE"))) {
            let who = crew(many, 2);
            let times: Vec<f32> = match get("TALEAT") {
                l if l.is_empty() => (0..12).map(|i| s.len * i as f32 / 11.0).collect(),
                l => l.split(',').map(|t| t.parse().unwrap()).collect(),
            };
            let w = if chat { World::chat(many, 406.0 / 448.0) } else { World::windows(many) };
            let one = if chat { 448.0 / w.w } else { 250.0 / 80.0 };
            let (wide, high) = ((w.w * one).round() as u32, (w.h * one).round() as u32);
            let foot = if to.is_empty() || chat { 6 } else { 76 };
            let mut sheet = tiny_skia::Pixmap::new(wide, (high + foot) * times.len() as u32).unwrap();
            sheet.fill(tiny_skia::Color::from_rgba8(60, 70, 90, 255));
            for (m, t) in times.iter().enumerate() {
                let top = (high + foot) as i32 * m as i32;
                let k = (s.script)(*t, many);
                let a = |i: usize| At { t: *t, c: *t, k, held: 0.0, real: false, who: &who, i, from: "0.10.1", to: &to };
                if chat {
                    let mut pm = tiny_skia::Pixmap::new(wide, high).unwrap();
                    pm.fill(tiny_skia::Color::from_rgba8(23, 24, 29, 255));
                    in_chat(&mut Pen::new(&mut pm, 1.0, 0.0, 0.0), &a(0), f, (wide as f32, high as f32), &[]);
                    sheet.draw_pixmap(0, top, pm.as_ref(), &Default::default(), Default::default(), None);
                } else {
                    for (i, c) in w.cells.iter().enumerate() {
                        let mut pm = tiny_skia::Pixmap::new(250, 250).unwrap();
                        s.paint(&mut pm, &a(i));
                        sheet.draw_pixmap((c.0 * one) as i32, top + (c.1 * one) as i32, pm.as_ref(), &Default::default(), Default::default(), None);
                    }
                    if !to.is_empty() {
                        let cols = (w.w / 80.0) as usize;
                        super::super::super::bar(&mut Pen::new(&mut sheet, 1.0, 0.0, (top + high as i32) as f32), cols, s.bar_out(*t), k, s.label, s.lab, (s.col)(*t, many), s.num);
                    }
                }
            }
            std::fs::write(format!("{dir}/{}-{which}-{}x{}.rgba", s.name, sheet.width(), sheet.height()), sheet.data()).unwrap();
        }
    }
    /// How long a picture takes, at its worst (`TALESPEED=1`; only means something in a release build).
    #[test]
    fn tale_speed() {
        if std::env::var("TALESPEED").is_err() {
            return;
        }
        for (s, f) in super::super::TALES.iter() {
            let mut l = vec![];
            for (n, chat) in [(1, false), (4, false), (8, false), (3, true), (8, true)] {
                let who = crew(n, 2);
                let (w, h) = if chat { (660, 610) } else { (420, 420) };
                let mut pm = tiny_skia::Pixmap::new(w, h).unwrap();
                let (mut all, mut worst) = (0, 0);
                for j in 0..60 {
                    let mut a = at(s.len as f64 * j as f64 / 60.0, &who);
                    a.i = n / 2;
                    let t = std::time::Instant::now();
                    if chat { in_chat(&mut Pen::new(&mut pm, 1.0, 0.0, 0.0), &a, f, (w as f32, h as f32), &[]) } else { s.paint(&mut pm, &a) }
                    let t = t.elapsed().as_micros();
                    (all, worst) = (all + t, worst.max(t));
                }
                l.push(format!("{}{n} {:.1}/{:.1}", if chat { "c" } else { "" }, all as f64 / 60_000.0, worst as f64 / 1000.0));
            }
            println!("{}: {} ms", s.name, l.join(", "));
        }
    }
}
