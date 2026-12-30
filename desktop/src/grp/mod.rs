//! What joined Companions do together: games when nothing's going on, how they take someone joining, leaving or being
//! carried about, and what they get up to in the chat box they share. Everything here is worked out from the time alone
//! (and a number that's the same for all of them), so it can be tested and pictured without Windows.
//!
//! idle.rs: the games on the desktop. moves.rs: joining, leaving, dragging. shelf.rs: in the shared chat box. side.rs: its
//! side bar (some of the desktop's games play in the box as well: `Settings::listed`). wipe.rs: at New Chat and Clear. live.rs and boxed.rs: what's going on just now, on the desktop and in the box.
//! Here: the settings, choosing, and how an eye pair's pose becomes the real eyes.

use crate::acts::Eye;
use crate::face::{Mood, Nudge};
use serde_json::{Value, json};

pub mod boxed;
pub mod idle;
pub mod live;
pub mod moves;
pub mod post;
pub mod shelf;
pub mod side;
pub mod update;
pub mod wipe;

// ------------------------------------------------------------------------------- the settings ---

/// The lists in the app's Group Animations page. An animation is a list and its number there, which never changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Idle,
    Moves,
    Chat,
    Side,
    /// while the app is updated, and once it is (update/)
    Updates,
    /// the same ones now and then, without anything about an update
    Big,
    /// how guests are called in for one of those (update/calls/)
    Calls,
}
/// How many lists there are.
pub const LISTS: usize = 7;
pub const PARTS: [(Part, &str); LISTS] = [(Part::Idle, "idle"), (Part::Moves, "moves"), (Part::Chat, "chat"), (Part::Side, "side"), (Part::Updates, "updates"), (Part::Big, "big"), (Part::Calls, "calls")];
pub type Kind = (Part, u8);

/// Those that are built, by part and number: the rest can't be chosen.
pub fn built(k: Kind) -> bool {
    let l: &[u8] = match k.0 {
        Part::Idle => idle::BUILT,
        Part::Moves => moves::BUILT,
        Part::Chat => shelf::BUILT,
        Part::Side => side::BUILT,
        Part::Updates | Part::Big => update::gather::BUILT,
        Part::Calls => update::calls::BUILT,
    };
    l.contains(&k.1)
}

/// How many take part: whoever is there, or whatever suits the animation best.
pub const HERE: u8 = 0;
pub const BEST: u8 = 255;

/// Room for the themed and update animations' own numbers.
const SLOTS: usize = 64;
/// The most that JavaScript, and so the app's page, can hold with every bit right: there may be 53 animations in a list.
const EXACT: i64 = (1 << 53) - 1;

/// What the Group Animations page chooses: the same for every group, so the bridge keeps it.
#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub on: bool,
    /// how fast everything moves, percent (each is worked out at the speed it was filmed)
    pub speed: u8,
    /// about how many minutes between the games on the desktop
    pub every: u8,
    /// The themed and update animations (update/) have a panel of their own, for one Companion as for a group: whether they
    /// play at all, in the shared chat box too, about how many minutes there are between those just for fun, and the rest
    /// as for the games. What happens for an update, and just for fun, are two of the `parts`.
    pub big_on: bool,
    pub big_box: bool,
    pub big_every: u8,
    pub big_speed: u8,
    pub big_pick: u8,
    pub big_sound: bool,
    /// how many take part: whoever is there, the number that suits it best, or that many; and for each its own number, if it
    /// has one
    pub take: u8,
    pub take_each: [u8; SLOTS],
    /// a bit for each of their sections (`update::gather::section`) that's switched off
    pub off: u32,
    /// in the chat box: 0 small, on the shelf; 1 over all the messages once the box has been left alone for this many
    /// minutes; 2 always so. (Only the ones in update/theme/tale.rs can be big.)
    pub box_size: u8,
    pub box_idle: u8,
    /// 0 surprise me, 1 take turns, 2 favourites more often
    pub pick: u8,
    pub no_repeat: bool,
    pub skip: bool,
    pub still_full_screen: bool,
    pub follow_windows: bool,
    /// for an update, and the big ones: the windows may go into the shape one needs, and back after it
    pub move_windows: bool,
    /// a bit for each part that's on
    pub parts: u8,
    /// for each part, a bit for each animation. (Those for an update and just for fun are the same ones: they're in the first)
    pub like: [u64; LISTS],
    pub dislike: [u64; LISTS],
}
impl Default for Settings {
    fn default() -> Self {
        Self { on: true, speed: 100, every: 5, big_on: true, big_box: true, big_every: 20, big_speed: 100, big_pick: 0, big_sound: false, take: BEST, take_each: [0; SLOTS], off: 0, box_size: 1, box_idle: 5, pick: 0, no_repeat: true, skip: true, still_full_screen: true, follow_windows: true, move_windows: true, parts: (1 << LISTS) - 1, like: [0; LISTS], dislike: [0; LISTS] }
    }
}
impl Settings {
    /// Anything that isn't there, or isn't right, keeps its usual value.
    pub fn from_json(v: &Value) -> Settings {
        let mut s = Settings::default();
        s.change(v);
        // (it was saved before there were these lists: they start out switched on)
        if v["parts"].is_i64() && v.get("dislike_calls").is_none() {
            s.parts |= 1 << Part::Calls as u8;
        }
        if v["parts"].is_i64() && v.get("dislike_updates").is_none() {
            s.parts |= 1 << Part::Updates as u8 | 1 << Part::Big as u8;
        }
        s
    }
    pub fn change(&mut self, v: &Value) {
        let n = |k: &str, lo: i64, hi: i64| v[k].as_i64().map(|n| n.clamp(lo, hi));
        for (k, to) in [("on", &mut self.on), ("repeat", &mut self.no_repeat), ("skip", &mut self.skip), ("full", &mut self.still_full_screen), ("windows", &mut self.follow_windows), ("move", &mut self.move_windows), ("big_sound", &mut self.big_sound), ("big_on", &mut self.big_on), ("big_box", &mut self.big_box)] {
            *to = v[k].as_bool().unwrap_or(*to);
        }
        for (k, lo, hi, to) in [("speed", 50, 200, &mut self.speed), ("every", 1, 30, &mut self.every), ("big_every", 5, 120, &mut self.big_every), ("big_speed", 50, 200, &mut self.big_speed), ("big_pick", 0, 2, &mut self.big_pick), ("box_size", 0, 2, &mut self.box_size), ("box_idle", 1, 60, &mut self.box_idle), ("pick", 0, 2, &mut self.pick), ("parts", 0, (1 << LISTS) - 1, &mut self.parts)] {
            *to = n(k, lo, hi).map_or(*to, |n| n as u8);
        }
        self.off = n("off", 0, u32::MAX as i64).map_or(self.off, |n| n as u32);
        let several = |v: &Value| v.as_i64().filter(|n| (0..=8).contains(n) || *n == BEST as i64).map(|n| n as u8);
        self.take = several(&v["take"]).unwrap_or(self.take);
        match v.get("take_each") {
            Some(Value::Object(l)) => {
                for (k, n) in l {
                    if let (Some(to), Some(n)) = (k.parse::<usize>().ok().and_then(|k| self.take_each.get_mut(k)), several(n)) {
                        *to = n.min(8);
                    }
                }
            }
            Some(Value::Null) => self.take_each = [0; SLOTS],
            _ => {}
        }
        for (i, (_, name)) in PARTS.iter().enumerate() {
            for (k, to) in [("like", &mut self.like[i]), ("dislike", &mut self.dislike[i])] {
                *to = v[format!("{k}_{name}")].as_i64().map_or(*to, |n| n.clamp(0, EXACT) as u64);
            }
        }
    }
    pub fn to_json(&self) -> Value {
        let mut v = json!({"on": self.on, "speed": self.speed, "every": self.every, "big_on": self.big_on, "big_box": self.big_box, "big_every": self.big_every, "big_speed": self.big_speed, "big_pick": self.big_pick, "big_sound": self.big_sound, "take": self.take, "off": self.off, "box_size": self.box_size, "box_idle": self.box_idle, "pick": self.pick, "repeat": self.no_repeat, "skip": self.skip,
            "full": self.still_full_screen, "windows": self.follow_windows, "move": self.move_windows, "parts": self.parts});
        for (i, (_, name)) in PARTS.iter().enumerate() {
            v[format!("like_{name}")] = json!(self.like[i]);
            v[format!("dislike_{name}")] = json!(self.dislike[i]);
        }
        v["take_each"] = self.take_each.iter().enumerate().filter(|t| *t.1 > 0).map(|(k, n)| (k.to_string(), json!(n))).collect::<serde_json::Map<_, _>>().into();
        v
    }
    /// It may play, as far as what's chosen goes.
    pub fn allows(&self, k: Kind) -> bool {
        let ((own, n), part) = (Settings::listed(k), |p: Part| self.parts >> p as u8 & 1 == 1);
        if matches!(k.0, Part::Updates | Part::Big) {
            return self.big_on && part(k.0) && built(k) && self.dislike[own as usize] >> n & 1 == 0 && self.off >> update::gather::section(n) & 1 == 0;
        }
        if k.0 == Part::Calls {
            return part(k.0) && built(k) && self.dislike[own as usize] >> n & 1 == 0;
        }
        self.on && part(k.0) && part(own) && self.dislike[own as usize] >> n & 1 == 0 && built(k)
    }
    /// Where its Like and Dislike are. A desktop game that plays in the chat box too has one of each, in its own list; and so
    /// has one that plays for an update and just for fun.
    pub fn listed(k: Kind) -> Kind {
        match k.0 {
            Part::Chat => shelf::borrowed(k.1).unwrap_or(k),
            Part::Big => (Part::Updates, k.1),
            _ => k,
        }
    }
    /// How many are wanted for that one of the themed and update animations: `HERE`, `BEST` or a number.
    pub fn wants(&self, n: u8) -> u8 {
        self.take_each.get(n as usize).copied().filter(|n| *n > 0).unwrap_or(self.take)
    }
    /// In the chat box, those that can be are to be big now. `alone`: how long nobody has used the box (ms).
    pub fn big_box_now(&self, alone: u64) -> bool {
        // (the mouse has only just gone, say to press Play)
        alone > match self.box_size {
            0 => return false,
            1 => self.box_idle as u64 * 60_000,
            _ => 3000,
        }
    }
    fn likes(&self, k: Kind) -> bool {
        let (own, n) = Settings::listed(k);
        self.like[own as usize] >> n & 1 == 1
    }
}

/// Chooses which plays.
#[derive(Default)]
pub struct Picker {
    seed: u64,
    last: [Option<u8>; LISTS],
}
impl Picker {
    pub fn new(seed: u64) -> Picker {
        Picker { seed: seed | 1, ..Default::default() }
    }
    pub fn roll(&mut self, most: u32) -> u32 {
        self.seed |= 1;
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % most.max(1) as u64) as u32
    }
    /// One of these (their numbers in that part), if any is allowed.
    pub fn one_of(&mut self, part: Part, from: &[u8], s: &Settings) -> Option<u8> {
        let i = part as usize;
        let mut l: Vec<u8> = from.iter().copied().filter(|n| s.allows((part, *n))).collect();
        l.sort_unstable();
        if s.no_repeat && l.len() > 1 {
            l.retain(|n| Some(*n) != self.last[i]);
        }
        let how = if matches!(part, Part::Updates | Part::Big | Part::Calls) { s.big_pick } else { s.pick };
        let got = match how {
            // (the next in order after the last one)
            1 => *l.iter().find(|n| self.last[i].is_none_or(|a| **n > a)).or(l.first())?,
            p => {
                let likes: Vec<u8> = l.iter().flat_map(|n| std::iter::repeat_n(*n, if p == 2 && s.likes((part, *n)) { 3 } else { 1 })).collect();
                *likes.get(self.roll(likes.len() as u32) as usize)?
            }
        };
        self.last[i] = Some(got);
        Some(got)
    }
}

// --------------------------------------------------------------------------------- the sums ---

pub fn cl(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
pub fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
/// How far `t` is from `a` to `b`, 0 to 1.
pub fn ph(t: f32, a: f32, b: f32) -> f32 {
    cl((t - a) / (b - a))
}
/// From 0 to 1 with no jolt at either end.
pub fn ease(k: f32) -> f32 {
    let k = cl(k);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}
pub fn sm(t: f32, a: f32, b: f32) -> f32 {
    ease(ph(t, a, b))
}
/// A value that goes from key to key (time, value), at rest at each.
pub fn keys(t: f32, l: &[(f32, f32)]) -> f32 {
    let Some(first) = l.first() else { return 0.0 };
    if t <= first.0 {
        return first.1;
    }
    l.windows(2).find(|w| t <= w[1].0).map_or(l[l.len() - 1].1, |w| mix(w[0].1, w[1].1, sm(t, w[0].0, w[1].0)))
}
/// A number from 0 to 1 that's the same for all of them.
pub fn rnd(seed: u32, n: u32) -> f32 {
    let mut x = seed ^ n.wrapping_mul(0x9E37_79B9);
    x = (x ^ x >> 16).wrapping_mul(0x45D9_F3B);
    x = (x ^ x >> 16).wrapping_mul(0x45D9_F3B);
    ((x ^ x >> 16) & 0xFF_FFFF) as f32 / 0x100_0000 as f32
}

// ---------------------------------------------------------------------------------- the eyes ---

/// How a pair of eyes is at a moment, from how it rests. Lengths are in the units of where it's drawn: on the desktop its
/// window is 480 across, in the chat box they're the box's ordinary pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    /// the pair moved, across and down
    pub x: f32,
    pub y: f32,
    /// looking that way: -1 to 1 each way. They slide over, and the eye that leads is a little bigger
    pub look: (f32, f32),
    /// the left and the right one: 1 open, 0 shut
    pub open: [f32; 2],
    /// an upper lid come down over each: 0 none, 1 all the way
    pub lid: [f32; 2],
    /// the underside rises into a smile, 0 to 1
    pub happy: f32,
    /// sizes, as factors: all of it, each eye's width and height, and the gap between them
    pub size: f32,
    pub wide: f32,
    pub tall: f32,
    pub gap: f32,
    /// how much of their usual lean each eye keeps: 1 all, 0 upright
    pub lean: f32,
    /// the pair tilted, in degrees, and how far they've gone round each other, in turns
    pub tilt: f32,
    pub turn: f32,
    /// a mood of the app's own to put on (on the desktop), when none of the above says it
    pub mood: Option<Mood>,
}
pub const STILL: Pose = Pose { x: 0.0, y: 0.0, look: (0.0, 0.0), open: [1.0; 2], lid: [0.0; 2], happy: 0.0, size: 1.0, wide: 1.0, tall: 1.0, gap: 1.0, lean: 1.0, tilt: 0.0, turn: 0.0, mood: None };
impl Default for Pose {
    fn default() -> Self {
        STILL
    }
}
impl Pose {
    pub fn mix(&self, to: &Pose, k: f32) -> Pose {
        let m = |a: f32, b: f32| mix(a, b, k);
        Pose {
            x: m(self.x, to.x), y: m(self.y, to.y), look: (m(self.look.0, to.look.0), m(self.look.1, to.look.1)),
            open: [m(self.open[0], to.open[0]), m(self.open[1], to.open[1])], lid: [m(self.lid[0], to.lid[0]), m(self.lid[1], to.lid[1])],
            happy: m(self.happy, to.happy), size: m(self.size, to.size), wide: m(self.wide, to.wide), tall: m(self.tall, to.tall), gap: m(self.gap, to.gap),
            lean: m(self.lean, to.lean), tilt: m(self.tilt, to.tilt), turn: m(self.turn, to.turn), mood: to.mood,
        }
    }
    /// It's as good as at rest.
    pub fn resting(&self) -> bool {
        let far = |a: f32, b: f32| (a - b).abs() > 0.02;
        let turned = (self.turn - self.turn.round()).abs() > 0.003;
        !(turned || self.mood.is_some() || self.x.abs().max(self.y.abs()) > 0.5 || far(self.tilt / 10.0, 0.0)
            || [self.look.0, self.look.1, self.happy, self.lid[0], self.lid[1]].iter().any(|v| far(*v, 0.0))
            || [self.open[0], self.open[1], self.size, self.wide, self.tall, self.gap, self.lean].iter().any(|v| far(*v, 1.0)))
    }
    /// For the real face in its own window, which draws them in its own style: a smile and a yawn are its moods.
    pub fn nudge(&self) -> (Nudge, Option<Mood>) {
        let mut n = Nudge { size: [(100, 100); 2], ..Default::default() };
        let r = |v: f32| v.round() as i32;
        for i in 0..2 {
            let s = if i == 0 { -1.0 } else { 1.0 };
            let lead = s * self.look.0;
            let k = self.size * (1.0 + 0.1 * lead);
            // (a lid is told by how tall what's left of the eye is, and it hangs lower)
            let tall = self.tall * self.open[i] * (1.0 - 0.6 * self.lid[i]);
            // the face spaces them itself: about 92 between their middles
            n.x[i] = r(self.x + self.look.0 * 62.0 + s * 46.0 * (self.gap * self.size - 1.0));
            n.y[i] = r(self.y + self.look.1 * 52.0 + 22.0 * self.lid[i]);
            n.size[i] = (r(100.0 * k * self.wide).max(4), r(100.0 * k * tall).max(6));
            n.tilt[i] = r(self.tilt + self.look.0 * 5.0);
        }
        n.turn = r(self.turn * 1024.0).rem_euclid(1024);
        (n, self.mood.or((self.happy > 0.45).then_some(Mood::Happy)))
    }
    /// In the chat box: the eyes as they rest there, moved and reshaped. (The smile and the lids are drawn by Brush::face.)
    pub fn eyes(&self, rest: &[Eye; 2]) -> [Eye; 2] {
        let mid = ((rest[0].x + rest[1].x) / 2.0, (rest[0].y + rest[1].y) / 2.0);
        let (s, c) = (self.tilt.to_radians() + self.turn * std::f32::consts::TAU).sin_cos();
        // (going round each other they stay upright)
        std::array::from_fn(|i| {
            let e = rest[i];
            let lead = (if i == 0 { -1.0 } else { 1.0 }) * self.look.0;
            let (dx, dy) = ((e.x - mid.0) * self.gap * self.size, (e.y - mid.1) * self.size);
            let k = self.size * (1.0 + 0.09 * lead);
            // a look is as far as a fifth of an eye pair's width
            let far = (rest[1].x - rest[0].x).abs();
            Eye {
                x: mid.0 + self.x + self.look.0 * far * 0.27 + dx * c - dy * s,
                y: mid.1 + self.y + self.look.1 * far * 0.19 + dx * s + dy * c,
                w: e.w * k * self.wide,
                h: (e.h * k * self.tall * self.open[i]).max(e.w * 0.12),
                rot: e.rot * self.lean + self.tilt,
            }
        })
    }
}

/// The shared chat box, as its animations need it. In ordinary pixels from the box's own top left corner (the side bar is to
/// the left of that, so below nought). Draw with `Brush::new(pm, k, corner.0 / k, corner.1 / k)`, which has the same places.
pub struct Shelf {
    /// everyone's eyes at rest, in the order they stand in (left to right, then the second row if there is one)
    pub rest: Vec<[Eye; 2]>,
    /// how many there are in a row
    pub row: usize,
    /// the one the next message goes to
    pub picked: usize,
    pub size: (f32, f32),
    /// the messages' area: its top and bottom
    pub body: (f32, f32),
    /// the side bar's button (its middle and its top edge)
    pub button: (f32, f32),
}
impl Shelf {
    /// The middle of a pair at rest.
    pub fn mid(&self, i: usize) -> (f32, f32) {
        self.rest.get(i).map_or((0.0, 0.0), |e| ((e[0].x + e[1].x) / 2.0, (e[0].y + e[1].y) / 2.0))
    }
}

/// Whatever takes over, and whenever, the eyes go there smoothly: what was left between the two fades away.
#[derive(Default)]
pub struct Smooth {
    from: Option<(Pose, u64)>,
    pub now: Option<Pose>,
    was: u32,
}
const BLEND: f32 = 260.0;
impl Smooth {
    /// `what` is a number for what's playing: when it changes, it's eased over. None: nothing is. Gives None once it's at rest.
    pub fn step(&mut self, now: u64, what: u32, to: Option<Pose>) -> Option<Pose> {
        if what != self.was {
            self.was = what;
            self.from = self.now.map(|p| (p, now)).or(Some((STILL, now)));
        }
        let goal = to.unwrap_or(STILL);
        let p = match self.from {
            Some((from, t)) => {
                let k = now.saturating_sub(t) as f32 / BLEND;
                if k >= 1.0 {
                    self.from = None;
                }
                from.mix(&goal, ease(k))
            }
            None => goal,
        };
        self.now = (to.is_some() || self.from.is_some()).then_some(p);
        self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_kept() {
        let s = Settings::from_json(&json!({"speed": 900, "every": 0, "like_side": 6, "dislike_idle": -4, "on": "x", "parts": 3, "dislike_updates": 0, "dislike_calls": 0}));
        assert_eq!((s.speed, s.every, s.like[3], s.dislike[0], s.on, s.parts), (200, 1, 6, 0, true, 3));
        assert_eq!(Settings::from_json(&s.to_json()), s);
        assert!(!s.allows((Part::Side, 1)), "that part is off");
    }
    /// A game that's in the box and on the desktop goes by its own list, in both.
    #[test]
    fn one_like_for_both() {
        for n in 10..=15 {
            let (k, own) = ((Part::Chat, n), Settings::listed((Part::Chat, n)));
            assert!(own.0 != Part::Chat && Settings::default().allows(k));
            let mut s = Settings::default();
            s.dislike[own.0 as usize] = 1 << own.1;
            assert!(!s.allows(k) && !s.allows(own));
            for part in [own.0, Part::Chat] {
                let s = Settings { parts: s.parts & !(1 << part as u8), ..Settings::default() };
                assert!(!s.allows(k));
            }
            let mut s = Settings { pick: 2, no_repeat: false, ..Settings::default() };
            s.like[own.0 as usize] = 1 << own.1;
            let mut p = Picker::new(7);
            let many = (0..400).filter(|_| p.one_of(Part::Chat, &boxed::QUIET, &s) == Some(n)).count();
            assert!((70..150).contains(&many), "{n}: {many}"); // (3 in 11)
        }
    }
    /// Those for an update and just for fun: one list for both, with numbers, sections and switches of their own.
    #[test]
    fn the_big_ones() {
        let mut s = Settings::default();
        assert_eq!((s.wants(9), s.take), (BEST, BEST));
        s.change(&json!({"take": 4, "take_each": {"9": 8, "3": 77, "x": 2, "99": 3, "42": 6}, "dislike_updates": 1u64 << 7 | 1 << 40, "off": 2 | 1 << 7, "big_speed": 10, "on": false}));
        assert_eq!((s.wants(9), s.wants(3), s.wants(0), s.wants(42), s.big_speed), (8, 4, 4, 6, 50));
        assert_eq!(Settings::from_json(&s.to_json()), s);
        for part in [Part::Updates, Part::Big] {
            // (Potion Brew is disliked, and the Wild West is switched off)
            assert!(!s.allows((part, 40)) && !s.allows((part, 31)) && s.allows((part, 41)) && s.allows((part, 25)));
            assert!(s.allows((part, 9)) && !s.allows((part, 7)) && !s.allows((part, 15)) && s.allows((part, 11)));
        }
        s.change(&json!({"take_each": {"9": 0}}));
        assert_eq!(s.wants(9), 4);
        s.change(&json!({"take_each": {"9": 5}, "take": HERE, "parts": 1 << Part::Updates as u8}));
        assert!(s.allows((Part::Updates, 9)) && !s.allows((Part::Big, 9)));
        s.change(&json!({"take_each": null, "big_on": false}));
        assert!(s.wants(9) == HERE && !s.allows((Part::Updates, 9)));
    }
    #[test]
    fn big_in_the_chat_box() {
        let mut s = Settings::default();
        let min = 60_000;
        assert!(!s.big_box_now(4 * min) && s.big_box_now(5 * min + 1), "when it's idle, after five minutes");
        s.change(&json!({"box_idle": 15}));
        assert!(!s.big_box_now(6 * min) && s.big_box_now(16 * min) && Settings::from_json(&s.to_json()) == s);
        s.change(&json!({"box_size": 0}));
        assert!(!s.big_box_now(99 * min));
        s.change(&json!({"box_size": 2}));
        assert!(!s.big_box_now(500) && s.big_box_now(4000));
    }
    #[test]
    fn eased_over() {
        let (mut s, far) = (Smooth::default(), Pose { x: 100.0, ..STILL });
        assert_eq!(s.step(0, 0, None), None);
        let mut was = 0.0;
        for i in 0..200u64 {
            // it's cut off half way
            let to = (i < 60).then_some(far);
            let p = s.step(1000 + i * 16, u32::from(i < 60), to).map_or(0.0, |p| p.x);
            assert!((p - was as f32).abs() < 13.0, "a jump at {i}: {was} to {p}");
            was = p;
        }
        assert_eq!(was, 0.0);
    }
}
