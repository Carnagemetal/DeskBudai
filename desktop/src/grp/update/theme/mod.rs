//! The themed ones: Wild West, Samurai, armour, giants and games, each for one Companion on its own and for four in a row. They
//! are pixel art, 80 squares to a window: a picture behind the eyes (`Film::paint`'s first), the eyes, and one in front of them.
//!
//! kit.rs: what they're drawn with. gear.rs: hats, faces and things several of them have. The rest: the scenes. A new one goes
//! at the end of `GROUP` (with `few: 1` if it's for any number, as all in tale.rs are), as its place is its number. `SOLO` has
//! the first ones' own scenes for one. All the characters are made up for this.

use super::pen::{C, Eye2, Pen, REST};
use super::{At, Beat, Noise, Scene};
use kit::*;

mod armour;
mod blocks;
mod coast;
mod crystals;
mod film;
pub mod gear;
mod hive;
pub mod kit;
mod machine;
mod mech;
mod quest;
mod road;
mod samurai;
mod soldiers;
mod sunset;
pub mod tale;
mod titan;
mod town;
mod longship;
mod wander;
mod west;
mod winter;

/// For one on its own, and the same themes for four, by number.
pub const SOLO: &[Scene] = &[armour::SOLO, titan::SOLO, samurai::SOLO, film::SOLO, west::SOLO, sunset::SOLO, town::SOLO, mech::SOLO, quest::SOLO, soldiers::SOLO, crystals::SOLO, wander::SOLO, coast::SOLO, blocks::SOLO];
pub const GROUP: &[Scene] = &[armour::GROUP, titan::GROUP, samurai::GROUP, film::GROUP, west::GROUP, sunset::GROUP, town::GROUP, mech::GROUP, quest::GROUP, soldiers::GROUP, crystals::GROUP, wander::GROUP, coast::GROUP, blocks::GROUP,
    hive::TRACKER, hive::EGG, hive::AIRLOCK, machine::ARRIVAL, machine::VISION, road::RING,
    road::BRIDGE, road::BEACONS, road::WALK, winter::THRONE, winter::DRAGON, winter::WALL,
    winter::MAP, longship::PROW, longship::FORGE, longship::FEAST, longship::SHIELDS, longship::ROW];
/// Those told by tale.rs, which can fill the chat box as well.
pub const TALES: &[(&Scene, &tale::Tale)] = &[(&hive::TRACKER, &hive::TRACKER_TALE), (&hive::EGG, &hive::EGG_TALE), (&hive::AIRLOCK, &hive::AIRLOCK_TALE), (&machine::ARRIVAL, &machine::ARRIVAL_TALE), (&machine::VISION, &machine::VISION_TALE), (&road::RING, &road::RING_TALE), (&road::BRIDGE, &road::BRIDGE_TALE), (&road::BEACONS, &road::BEACONS_TALE), (&road::WALK, &road::WALK_TALE), (&winter::THRONE, &winter::THRONE_TALE), (&winter::DRAGON, &winter::DRAGON_TALE), (&winter::WALL, &winter::WALL_TALE), (&winter::MAP, &winter::MAP_TALE), (&longship::PROW, &longship::PROW_TALE), (&longship::FORGE, &longship::FORGE_TALE), (&longship::FEAST, &longship::FEAST_TALE), (&longship::SHIELDS, &longship::SHIELDS_TALE), (&longship::ROW, &longship::ROW_TALE)];
/// The one of those that `s` is.
pub fn tale(s: &Scene) -> Option<&'static tale::Tale> {
    TALES.iter().find(|t| t.0.name == s.name).map(|t| t.1)
}

/// A pair of eyes at a moment, from how it rests, in the scene's units (250 to a window).
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub x: f64,
    pub y: f64,
    pub open: f64,
    /// how far the lids are down, 0 to 1
    pub lid: f64,
    pub joy: f64,
    pub size: f64,
    pub w: f64,
    pub h: f64,
    pub roll: f64,
    /// more than a half: screwed up tight, > <
    pub strain: f64,
    /// they aren't there
    pub none: bool,
    /// not their own colour, but this one (and how much of it)
    pub col: Option<(C, f64)>,
}
pub const EYES: Pair = Pair { x: 0.0, y: 0.0, open: 1.0, lid: 0.0, joy: 0.0, size: 1.0, w: 1.0, h: 1.0, roll: 0.0, strain: 0.0, none: false, col: None };
impl Pair {
    pub fn blink(&mut self, t: f64, a: f64) {
        self.open *= 1.0 - 0.94 * bump(t, a, a + 0.23);
    }
    /// It smiles from `a` to `b`, with one small hop.
    pub fn joyful(&mut self, t: f64, a: f64, b: f64, hop: f64) {
        self.joy = self.joy.max(keys(t, &[(a, 0.0), (a + 0.28, 1.0), (b, 1.0), (b + 0.4, 0.0)]));
        self.y -= hop * hill(t, a, a + 0.45);
    }
}

/// One moment of a themed scene.
pub struct Now<'a> {
    at: &'a At<'a>,
    /// how far the story is (s): it stops while it waits for the update
    pub t: f64,
    /// a clock that never stops, for wind, water and whatever else moves all the time
    pub c: f64,
    /// how many windows, and how many squares across that is
    pub many: usize,
    pub w: f64,
}
impl Now<'_> {
    /// The old version's number, on whatever gets cut or broken; or `or`, when it's only for fun.
    pub fn old<'b>(&'b self, or: &'b str) -> &'b str {
        if self.at.to.is_empty() { or } else { self.at.from }
    }
    /// The new version's number. Nothing, when it's only for fun: then nothing is written.
    pub fn new(&self) -> &str {
        self.at.to
    }
    /// How far the update is, 0 to 1.
    pub fn k(&self) -> f64 {
        self.at.k as f64
    }
    /// Companion `i`'s eyes, wherever the pen is (its window's corner at nought).
    pub fn eyes(&self, p: &mut Pen, i: usize, e: &Pair) {
        let l = Eye2 { x: e.x as f32, y: e.y as f32, open: e.open as f32, joy: e.joy as f32, size: e.size as f32, w: e.w as f32, h: e.h as f32, roll: e.roll as f32, strain: e.strain as f32, none: e.none, ..REST };
        self.at.eyes_in(p, i, l, e.col.map(|(c, k)| (c, k as f32)));
    }
}

/// What a themed scene is made of.
pub struct Film {
    /// when it starts to go (s)
    pub end: f64,
    pub shake: fn(f64) -> f64,
    /// everyone's eyes
    pub eyes: fn(&Now) -> Vec<Pair>,
    /// behind the eyes, in front of them, the eyes, and where the middle of each pair is, in squares
    pub paint: fn(&Now, &mut Px, &mut Px, &[Pair], &[(f64, f64)]),
    /// over all of it, in the scene's units with nought at the first window's corner
    pub over: Option<fn(&Now, &mut Pen)>,
}
pub fn still(_: f64) -> f64 {
    0.0
}

/// How much of the squares are there.
pub fn there(t: f64, end: f64) -> f64 {
    cl((t - 0.15) / 0.5).min(1.0 - cl((t - end) / 0.5))
}
pub(super) fn show(p: &mut Pen, a: &At, many: usize, f: &Film) {
    let n = Now { at: a, t: a.t as f64, c: a.c as f64, many, w: many as f64 * 80.0 };
    let (mut back, mut front, eyes) = layers(&n, f);
    let k = there(n.t, f.end);
    back.thin(k);
    front.thin(k);
    let by = (f.shake)(n.t);
    let s = (r(by * (n.c * 71.0).sin()) as i32, r(by * (n.c * 59.0 + 1.0).sin()) as i32);
    let left = a.i as i32 * 80;
    if k > 0.0 {
        if s != (0, 0) {
            // (so that there's nothing black at the sides)
            back.onto(p, left, 1, (0, 0));
        }
        back.onto(p, left, 1, s);
    }
    if let Some(e) = eyes.get(a.i) {
        n.eyes(p, a.i, &Pair { x: e.x + s.0 as f64 * SQ, y: e.y + s.1 as f64 * SQ, ..*e });
    }
    if k > 0.0 {
        front.onto(p, left, 1, s);
    }
    if let Some(over) = f.over {
        p.with(|p| {
            p.shift(-250.0 * a.i as f32, 0.0);
            over(&n, p);
        });
    }
}
fn layers(n: &Now, f: &Film) -> (Px, Px, Vec<Pair>) {
    let (mut back, mut front) = (Px::new(n.w as i32, 80), Px::new(n.w as i32, 80));
    let eyes = (f.eyes)(n);
    if there(n.t, f.end) > 0.0 {
        let mid: Vec<(f64, f64)> = eyes.iter().enumerate().map(|(i, e)| (i as f64 * 80.0 + 40.0 + e.x / SQ, (107.5 + e.y) / SQ)).collect();
        (f.paint)(n, &mut back, &mut front, &eyes, &mid);
    }
    (back, front, eyes)
}

// ------------------------------------------------------------------------------- the sounds ---

/// Sounds as they were noted down for the films: when (ms), its pitch at each end (Hz), how long (ms), how loud, what it is.
pub type Notes = Vec<(f64, f64, f64, f64, f64, Noise)>;
pub fn put(b: &mut Beat, l: Notes) {
    for (ms, from, to, long, loud, what) in l {
        b.at((ms / 1000.0) as f32, from as f32, to as f32, long as i32, loud as f32, what);
    }
}
/// A little tune from `a` (s): a note every `step` ms, and nought is a rest.
pub fn tune(a: f64, notes: &[f64], loud: f64, step: f64, what: Noise) -> Notes {
    notes.iter().enumerate().filter(|n| *n.1 > 0.0).map(|(i, n)| (a * 1000.0 + i as f64 * step, *n, *n, step * 0.85, loud, what)).collect()
}
/// Something good was picked up.
pub fn coin(a: f64, loud: f64) -> Notes {
    vec![(a * 1000.0, 1175.0, 1175.0, 70.0, loud, Noise::Square), (a * 1000.0 + 70.0, 1760.0, 1760.0, 220.0, loud, Noise::Square)]
}

#[cfg(test)]
pub mod tests {
    use super::super::tests::crew;
    use super::*;

    /// Against the films' own drawings: `ORACLE=folder` has the squares behind and in front of the eyes at some moments, as
    /// tools/theme-oracle/ wrote them. `ONLY=quest` for scenes whose file is called something like that. Prints how many
    /// squares differ, and fails for more than `MOST` in a hundred (2).
    pub fn same_as_film(file: &str, solo: &Film, group: &Film) {
        let Ok(dir) = std::env::var("ORACLE") else { return };
        let most: f64 = std::env::var("MOST").ok().and_then(|m| m.parse().ok()).unwrap_or(2.0);
        let mut bad = vec![];
        let mut all = vec![("solo".to_string(), 1, solo), ("group".into(), 4, group)];
        // (`NB=6` made these)
        all.extend((2..=8).map(|n| (format!("group{n}"), n, group)).filter(|x| std::path::Path::new(&format!("{dir}/{file}-{}.json", x.0)).exists()));
        for (which, many, f) in all {
            let base = format!("{dir}/{file}-{which}");
            let list = std::fs::read_to_string(format!("{base}.json")).unwrap_or_else(|e| panic!("{base}.json: {e}"));
            let list: serde_json::Value = serde_json::from_str(&list).unwrap();
            let who = crew(many, 2);
            for m in list.as_array().unwrap() {
                let t = m["t"].as_f64().unwrap();
                let a = At { t: t as f32, c: t as f32, k: m["k"].as_f64().unwrap() as f32, held: 0.0, real: false, who: &who, i: 0, from: "0.10.1", to: "0.10.2" };
                let n = Now { at: &a, t, c: t, many, w: many as f64 * 80.0 };
                let (mut back, mut front, eyes) = layers(&n, f);
                back.thin(there(t, f.end));
                front.thin(there(t, f.end));
                for (what, px) in [("b", &back), ("f", &front)] {
                    let film = std::fs::read(format!("{base}-{t}-{what}.rgba")).unwrap();
                    let mut off = 0;
                    for (a, b) in px.raw().iter().zip(film.chunks_exact(4)) {
                        // (the film's aren't faded by how solid they are)
                        let own: Vec<i32> = (0..4).map(|i| if i < 3 && a[3] > 0 { a[i] as i32 * 255 / a[3] as i32 } else { a[i] as i32 }).collect();
                        off += usize::from((0..4).any(|i| (own[i] - b[i] as i32).abs() > if a[3] < 255 { 40 } else { 5 }));
                    }
                    let pc = off as f64 * 100.0 / px.raw().len() as f64;
                    if pc > 0.0 {
                        println!("{file} {which} {t} {what}: {pc:.2}% differ");
                    }
                    // (the solo beetle's white flashes when it's hit are slower than in the film)
                    let flash = file == "crystals" && many == 1 && what == "b" && [(2.5, 2.76), (4.1, 4.36), (7.9, 8.81)].iter().any(|x| t > x.0 && t < x.1);
                    if pc > if flash { 12.0 } else { most } {
                        bad.push(format!("{which} at {t} {what}: {pc:.2}%"));
                        let side = std::fs::File::create(format!("{base}-{t}-{what}-mine.rgba")).unwrap();
                        std::io::Write::write_all(&mut &side, &px.raw().concat()).unwrap();
                    }
                }
                for (i, e) in eyes.iter().enumerate() {
                    let l = &m["eyes"][i];
                    let none = l["none"].as_f64().unwrap_or(0.0) > 0.0;
                    let far = [("x", e.x), ("y", e.y), ("open", e.open), ("joy", e.joy), ("size", e.size), ("w", e.w), ("h", e.h), ("roll", e.roll), ("strain", e.strain)].iter().any(|(k, v)| (l[*k].as_f64().unwrap_or(0.0) - v).abs() > 0.02);
                    // (with eight, Alert Titan's Companions go down a moment later than drawn, so that none waits half way)
                    if (none != e.none || !none && far) && !(file == "titan" && many == 8) {
                        bad.push(format!("{which} at {t}: eyes {i} are {e:?}, not {l}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{file}: {}", bad.join("\n"));
    }
    /// The same for what's heard.
    pub fn sounds_like_film(file: &str, scenes: [&Scene; 2]) {
        let Ok(dir) = std::env::var("ORACLE") else { return };
        let mut all = vec![("solo".to_string(), 1, scenes[0]), ("group".into(), 4, scenes[1])];
        all.extend((2..=8).map(|n| (format!("group{n}"), n, scenes[1])).filter(|x| std::path::Path::new(&format!("{dir}/{file}-{}.json", x.0)).exists()));
        for (which, many, s) in all {
            let l: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/{file}-{which}-sound.json")).unwrap()).unwrap();
            let mut film: Vec<[f64; 6]> = l.as_array().unwrap().iter().map(|e| {
                let n = |i: usize| e[i].as_f64().unwrap();
                // (Block Jump's little tune at the end and its coins are others here: the film's were too like a known game's)
                let other = |f: f64| {
                    let l: &[(f64, f64)] = match n(3).round() {
                        89.0 => &[(523.0, 392.0), (392.0, 494.0), (330.0, 587.0), (440.0, 523.0), (494.0, 784.0)],
                        70.0 => &[(988.0, 1175.0)],
                        220.0 => &[(1319.0, 1760.0)],
                        _ => &[],
                    };
                    l.iter().find(|x| file == "blocks" && x.0 == f).map_or(f, |x| x.1)
                };
                [n(0), other(n(1)), other(n(2)), n(3), n(4), match e[5].as_str().unwrap() { "sq" => 0.0, "sin" => 1.0, _ => 2.0 }]
            }).collect();
            let mut own: Vec<[f64; 6]> = s.beats(many).all.iter().map(|b| [b.0 as f64 * 1000.0, b.1 as f64, b.2 as f64, b.3 as f64, b.4 as f64, b.5 as u8 as f64]).collect();
            let by = |a: &[f64; 6], b: &[f64; 6]| (a[0].round(), a[1].round(), a[2].round(), a[5]).partial_cmp(&(b[0].round(), b[1].round(), b[2].round(), b[5])).unwrap();
            // (with seven or eight, Block Jump's bug lands a little sooner than in the film, so that it's down before it may wait)
            for e in film.iter_mut().filter(|e| file == "blocks" && many > 6 && [45.0, 80.0].contains(&e[2])) {
                e[0] = own.iter().find(|o| o[2] == e[2] && (0.0..80.0).contains(&(e[0] - o[0]))).map_or(e[0], |o| o[0]);
            }
            film.sort_by(by);
            own.sort_by(by);
            assert_eq!(film.len(), own.len(), "{file} {which}: how many sounds");
            for (a, b) in film.iter().zip(&own) {
                assert!((0..6).all(|i| (a[i] - b[i]).abs() < [2.0, 2.0, 2.0, 1.5, 0.006, 0.1][i]), "{file} {which}: {a:?} in the film, {b:?} here");
            }
        }
    }
}
