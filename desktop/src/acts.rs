//! The conversation box's own animations: what the eyes get up to after a reply, when the chat is cleared, and
//! when the side bar opens and shuts. Everything here is worked out from the time alone and painted with
//! tiny-skia, so it can be tested and pictured without Windows.
//!
//! Places are in ordinary (100%) pixels of the box as it was drawn up: 400 across, from the box's top left
//! corner. The eyes live in its top right corner and never leave it (only Peekaboo ducks behind the field).

use crate::spring::Eyes;
use serde_json::{Value, json};
use std::f32::consts::{PI, TAU};
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Mask, Paint, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform};

// ------------------------------------------------------------------------------- the settings ---

/// The animations that have a switch of their own. The number is the bit it has in `like` and `dislike`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Peekaboo,
    Plane,
    Hearts,
    Hop,
    Breath,
    Lights,
}
pub const KINDS: [Kind; 6] = [Kind::Peekaboo, Kind::Plane, Kind::Hearts, Kind::Hop, Kind::Breath, Kind::Lights];
impl Kind {
    /// How long it lasts, in seconds.
    pub fn length(self) -> f32 {
        match self {
            Kind::Peekaboo => 6.0,
            Kind::Plane => PLANE_END,
            Kind::Hearts => 4.4,
            Kind::Hop => 5.4,
            Kind::Breath => 6.0,
            Kind::Lights => 4.2,
        }
    }
    /// It plays over the old words as they go.
    pub fn clears(self) -> bool {
        matches!(self, Kind::Hop | Kind::Breath | Kind::Lights)
    }
}

/// The ones there were before the films (film/) go by these names, in `KINDS`' order: the first three are for after a reply, the
/// others clear the chat. Hearts are only for a thank you.
pub const OLDER: [&str; 6] = ["K0", "K1", "K2", "K3", "K4", "K5"];
/// And the ways of opening and shutting: five for the side bar (`Shove::ALL`), the box opening and shutting, the typing bar out and away.
pub const MOVES: [&str; 9] = ["M0", "M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8"];
/// What they're for. Each can be switched off as a whole.
pub const PARTS: [&str; 32] = ["clear", "reply", "think", "new", "old", "house", "urgent", "event", "timer", "reminder", "weather", "party", "allow", "briefing", "break", "offline", "done", "limit", "door", "failed", "bedtime", "battery", "checks", "focus", "focusdone", "deadline", "newbot", "backup", "security", "routine", "internet", "moves"];
/// Those that stay when a task group has Only Project Animations: thinking and replies, what needs an answer or has a time, and
/// what people send.
const TELLING: [&str; 8] = ["reply", "think", "allow", "event", "timer", "reminder", "house", "urgent"];
/// The name as it's kept here, if there is one called that.
pub fn known(id: &str) -> Option<&'static str> {
    OLDER.iter().chain(&MOVES).copied().chain(crate::film::ALL.iter().map(|s| s.id)).find(|k| *k == id)
}
/// All there are for this, films and older ones. `team`: several share the box, and only the films are for more than one.
pub fn pool(part: &str, team: bool) -> Vec<&'static str> {
    let older: &[&'static str] = match part {
        "reply" if !team => &OLDER[..2],
        "clear" if !team => &OLDER[3..],
        _ => &[],
    };
    older.iter().copied().chain(crate::film::ALL.iter().filter(|s| s.when.part() == part).map(|s| s.id)).collect()
}
/// The older one that goes by this.
pub fn older(id: &str) -> Option<Kind> {
    OLDER.iter().position(|k| *k == id).map(|n| KINDS[n])
}

/// What the app's "Chat Box Animations" panel chooses.
#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub on: bool,
    /// the chance, in %, that one plays: after a reply, while it thinks, and when a chat is opened or cleared
    pub chance: u8,
    /// 0 surprise me, 1 take turns, 2 favourites more often
    pub pick: u8,
    pub no_repeat: bool,
    pub skip: bool,
    pub still_full_screen: bool,
    pub follow_windows: bool,
    /// how fast everything moves, percent
    pub speed: u8,
    pub sounds: bool,
    /// the chance, in %, that an announcement comes as a film
    pub news: u8,
    pub likes: Vec<&'static str>,
    pub dislikes: Vec<&'static str>,
    /// the `PARTS` that are switched off
    pub off: Vec<&'static str>,
}
impl Default for Settings {
    fn default() -> Self {
        Self { on: true, chance: 25, pick: 0, no_repeat: true, skip: true, still_full_screen: true, follow_windows: true, speed: 100, sounds: true, news: 100, likes: vec![], dislikes: vec![], off: vec![] }
    }
}
/// The names the settings go by, both on the wire (with "anim_" in front) and in the saved file: numbers and switches, then lists.
pub const KEYS: [&str; 10] = ["on", "chance", "pick", "repeat", "skip", "full", "windows", "speed", "sounds", "news"];
pub const LISTS: [&str; 3] = ["likes", "dislikes", "off"];
impl Settings {
    pub fn set(&mut self, key: &str, v: i64) {
        let yes = v != 0;
        match key {
            "on" => self.on = yes,
            "chance" => self.chance = v.clamp(0, 100) as u8,
            "pick" => self.pick = v.clamp(0, 2) as u8,
            "repeat" => self.no_repeat = yes,
            "skip" => self.skip = yes,
            "full" => self.still_full_screen = yes,
            "windows" => self.follow_windows = yes,
            "speed" => self.speed = v.clamp(50, 200) as u8,
            "sounds" => self.sounds = yes,
            "news" => self.news = v.clamp(0, 100) as u8,
            _ => {}
        }
    }
    /// One of the lists, as a whole. What isn't known is left out.
    pub fn set_list<'a>(&mut self, key: &str, l: impl Iterator<Item = &'a str>) {
        let mut own: Vec<&'static str> = vec![];
        for id in l.take(200) {
            let id = if key == "off" { PARTS.iter().copied().find(|p| *p == id) } else { known(id) };
            own.extend(id.filter(|i| !own.contains(i)));
        }
        match key {
            "likes" => self.likes = own,
            "dislikes" => self.dislikes = own,
            "off" => self.off = own,
            _ => {}
        }
    }
    pub fn from_json(v: &Value) -> Settings {
        let mut s = Settings::default();
        for k in KEYS {
            if let Some(n) = v[k].as_i64().or_else(|| v[k].as_bool().map(i64::from)) {
                s.set(k, n);
            }
        }
        for (k, was) in LISTS.into_iter().zip(["like", "dislike", ""]) {
            if let Some(l) = v[k].as_array() {
                s.set_list(k, l.iter().filter_map(Value::as_str));
            } else if let Some(n) = v[was].as_u64() {
                // (before there were films: a bit for each of the older ones)
                s.set_list(k, OLDER.iter().copied().enumerate().filter(|(i, _)| n >> i & 1 == 1).map(|o| o.1));
            }
        }
        s
    }
    pub fn to_json(&self) -> Value {
        json!({"on": self.on, "chance": self.chance, "pick": self.pick, "repeat": self.no_repeat, "skip": self.skip,
            "full": self.still_full_screen, "windows": self.follow_windows, "speed": self.speed, "sounds": self.sounds, "news": self.news,
            "likes": self.likes, "dislikes": self.dislikes, "off": self.off})
    }
    /// The same with only those that tell you something: the rest of what has happened is there as plain cards.
    pub fn calm(mut self) -> Settings {
        self.off = PARTS.into_iter().filter(|p| self.off.contains(p) || !TELLING.contains(p)).collect();
        self
    }
    /// They're on, and so are the ones for this.
    pub fn plays(&self, part: &str) -> bool {
        self.on && !self.off.contains(&part)
    }
    /// This one may play when its turn comes.
    pub fn wants(&self, id: &str) -> bool {
        !self.dislikes.contains(&id)
    }
}

/// Chooses what plays.
pub struct Picker {
    seed: u64,
    /// the last one of each part
    last: Vec<(&'static str, &'static str)>,
}
impl Picker {
    pub fn new(seed: u64) -> Picker {
        Picker { seed: seed | 1, last: vec![] }
    }
    pub fn roll(&mut self, most: u32) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % most.max(1) as u64) as u32
    }
    /// One of these, which are all for `part`: never one that isn't liked at all, nor the one before again.
    pub fn one_of(&mut self, part: &str, from: &[&'static str], s: &Settings) -> Option<&'static str> {
        let part = PARTS.iter().copied().find(|p| *p == part)?;
        if !s.plays(part) {
            return None;
        }
        // (the side bar's ways of opening and of shutting are apart)
        let key = if part == "moves" { *from.first()? } else { part };
        let was = self.last.iter().find(|l| l.0 == key).map(|l| l.1);
        let mut left: Vec<&'static str> = from.iter().copied().filter(|k| s.wants(k)).collect();
        if s.no_repeat && left.len() > 1 {
            left.retain(|k| Some(*k) != was);
        }
        if left.is_empty() {
            return None;
        }
        let got = if s.pick == 1 {
            // the next in order after the last one
            let at = |id: &str| from.iter().position(|k| *k == id);
            let after = was.and_then(at).map_or(0, |n| n + 1);
            *left.iter().find(|k| at(k).is_some_and(|n| n >= after)).unwrap_or(&left[0])
        } else {
            let weight = |k: &&'static str| if s.pick == 2 && s.likes.contains(k) { 3 } else { 1 };
            let mut n = self.roll(left.iter().map(weight).sum());
            *left.iter().find(|k| {
                let w = weight(k);
                if n < w {
                    return true;
                }
                n -= w;
                false
            })?
        };
        self.last.retain(|l| l.0 != key);
        self.last.push((key, got));
        Some(got)
    }
    /// It's time for one of these, if the chance has it.
    pub fn chance(&mut self, part: &str, team: bool, s: &Settings) -> Option<&'static str> {
        (self.roll(100) < s.chance as u32).then(|| self.one_of(part, &pool(part, team), s)).flatten()
    }
    /// A reply has arrived to `asked`. Saying thank you gets hearts; otherwise it's down to the chance.
    pub fn after_reply(&mut self, asked: &str, team: bool, s: &Settings) -> Option<&'static str> {
        if !team && thanks(asked) && s.plays("reply") && s.wants(OLDER[2]) {
            return Some(OLDER[2]);
        }
        self.chance("reply", team, s)
    }
    /// An announcement of this kind has come: does it get a film?
    pub fn news(&mut self, part: &str, s: &Settings) -> Option<&'static str> {
        (self.roll(100) < s.news as u32).then(|| self.one_of(part, &pool(part, true), s)).flatten()
    }
}

/// It says thank you.
pub fn thanks(asked: &str) -> bool {
    let low = asked.to_lowercase();
    low.split(|c: char| !c.is_alphabetic()).any(|w| matches!(w, "thanks" | "thankyou" | "cheers" | "ta")) || low.contains("thank you")
}

// --------------------------------------------------------------------------------- the basics ---

fn cl(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
fn ph(t: f32, a: f32, b: f32) -> f32 {
    cl((t - a) / (b - a))
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
fn out(k: f32) -> f32 {
    1.0 - (1.0 - k) * (1.0 - k)
}
fn smooth(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}
/// Smoothed from 0 to 1 between `a` and `b`, with no jolt at either end.
fn sm(t: f32, a: f32, b: f32) -> f32 {
    let x = ph(t, a, b);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}
pub fn bump(k: f32) -> f32 {
    (PI * cl(k)).sin()
}
fn rnd(i: usize, k: u32) -> f32 {
    let v = (i as f64 * 12.9898 + k as f64 * 78.233).sin() * 43758.5453;
    (v - v.floor()) as f32
}

/// An eye: its middle, its size and its tilt in degrees.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Eye {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
}

/// Where the eyes are when nothing's going on, as drawn up.
pub const REST: [Eye; 2] = [Eye { x: 272.5, y: 50.0, w: 34.0, h: 54.0, rot: 0.0 }, Eye { x: 331.5, y: 50.0, w: 41.0, h: 54.0, rot: 0.0 }];
const MID: f32 = 302.0;

/// The eyes as they are at rest, moved and reshaped: across and down, the gap and size by factors, tilted.
fn moved(rest: &[Eye; 2], dx: f32, dy: f32, gap: f32, sx: f32, sy: f32, rot: f32) -> [Eye; 2] {
    let mid = (rest[0].x + rest[1].x) / 2.0;
    rest.map(|e| Eye { x: mid + (e.x - mid) * gap + dx, y: e.y + dy, w: e.w * sx, h: e.h * sy, rot: e.rot + rot })
}
fn blink(t: f32, at: &[f32]) -> f32 {
    at.iter().fold(1.0f32, |m, b| {
        let d = (t - b).abs();
        if d < 0.11 { m.min(0.1 + d / 0.11 * 0.9) } else { m }
    })
}

/// Painting in the drawn-up places, on the box's real picture.
pub struct Brush<'a> {
    pub pm: &'a mut Pixmap,
    /// drawn-up pixels to real ones
    pub(crate) at: Transform,
}

pub(crate) fn solid(c: (u8, u8, u8), a: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(c.0, c.1, c.2, (cl(a) * 255.0).round() as u8));
    p.anti_alias = true;
    p
}
pub(crate) fn ellipse(x: f32, y: f32, rx: f32, ry: f32) -> Option<tiny_skia::Path> {
    PathBuilder::from_oval(tiny_skia::Rect::from_xywh(x - rx, y - ry, (rx * 2.0).max(0.1), (ry * 2.0).max(0.1))?)
}
pub(crate) fn pill(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    crate::gfx::rounded(x, y, w.max(0.1), h.max(0.1), r.min(w / 2.0).min(h / 2.0).max(0.01))
}
pub(crate) fn line(pts: &[(f32, f32)]) -> Option<tiny_skia::Path> {
    let mut b = PathBuilder::new();
    let (first, rest) = pts.split_first()?;
    b.move_to(first.0, first.1);
    for p in rest {
        b.line_to(p.0, p.1);
    }
    b.finish()
}

impl<'a> Brush<'a> {
    /// `k` is the screen's scale; the drawn-up corner lands `left`, `top` drawn-up pixels into the picture.
    pub fn new(pm: &'a mut Pixmap, k: f32, left: f32, top: f32) -> Brush<'a> {
        Brush { pm, at: Transform::from_row(k, 0.0, 0.0, k, left * k, top * k) }
    }
    pub(crate) fn fill(&mut self, p: Option<tiny_skia::Path>, c: (u8, u8, u8), a: f32, t: Transform) {
        if let Some(p) = p.filter(|_| a > 0.003) {
            self.pm.fill_path(&p, &solid(c, a), FillRule::Winding, self.at.pre_concat(t), None);
        }
    }
    pub(crate) fn stroke(&mut self, p: Option<tiny_skia::Path>, c: (u8, u8, u8), a: f32, w: f32, t: Transform) {
        if let Some(p) = p.filter(|_| a > 0.003 && w > 0.05) {
            let s = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&p, &solid(c, a), &s, self.at.pre_concat(t), None);
        }
    }
    /// The eyes, in the face style's shape and colour. `clip` keeps them between two heights.
    /// A length of white rope: the line, with the twist of its strands marked along it.
    pub(crate) fn rope(&mut self, p: Option<tiny_skia::Path>, a: f32, w: f32) {
        let Some(p) = p.filter(|_| a > 0.003) else { return };
        let mut s = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        self.pm.stroke_path(&p, &solid((240, 241, 246), a), &s, self.at, None);
        (s.width, s.line_cap, s.dash) = (w * 0.34, LineCap::Butt, tiny_skia::StrokeDash::new(vec![2.0, 4.0], 0.0));
        self.pm.stroke_path(&p, &solid((110, 114, 126), a), &s, self.at, None);
    }

    pub fn eyes(&mut self, look: Eyes, eyes: [Eye; 2], clip: Option<(f32, f32)>) {
        let mask = clip.and_then(|(top, bottom)| {
            let mut m = Mask::new(self.pm.width(), self.pm.height())?;
            let r = tiny_skia::Rect::from_ltrb(-200.0, top, 700.0, bottom)?;
            m.fill_path(&PathBuilder::from_rect(r), FillRule::Winding, true, self.at);
            Some(m)
        });
        for e in eyes {
            let t = self.at.pre_concat(Transform::from_rotate_at(e.rot, e.x, e.y));
            let r = e.w.min(e.h) / 2.0 * if look.theme == 1 { 0.45 } else { 1.0 };
            if let Some(p) = pill(e.x - e.w / 2.0, e.y - e.h / 2.0, e.w, e.h, r) {
                self.pm.fill_path(&p, &solid(look.col, 1.0), FillRule::Winding, t, mask.as_ref());
            }
            // a pupil, or a slit
            let hole = match look.theme {
                0 => Some((0.44, 0.4)),
                1 => Some((0.18, 0.68)),
                _ => None,
            };
            if let Some((w, h)) = hole.map(|(w, h)| (e.w * w, e.h * h)) {
                if let Some(p) = pill(e.x - w / 2.0, e.y - h / 2.0, w, h, w.min(h) / 2.0) {
                    self.pm.fill_path(&p, &solid((0, 0, 0), 1.0), FillRule::Winding, t, mask.as_ref());
                }
            }
        }
    }
}

const PAPER: (u8, u8, u8) = (22, 23, 29);

// ------------------------------------------------------------------------- the pieces of a chat ---

/// A word or a picture cut out of the conversation, to be knocked about.
pub struct Piece {
    pub pm: Pixmap,
    /// its top left corner in real pixels of the picture it came from
    pub x: f32,
    pub y: f32,
}

/// Cut everything that isn't paper out of the rows `top..bottom` of the box's picture: a band of writing at a
/// time, then split at the spaces. `k` is the screen's scale.
pub fn pieces(pm: &Pixmap, left: u32, right: u32, top: u32, bottom: u32, k: f32) -> Vec<Piece> {
    let (w, data) = (pm.width(), pm.data());
    let (right, bottom) = (right.min(w), bottom.min(pm.height()));
    let ink = |x: u32, y: u32| {
        let c = &data[((y * w + x) * 4) as usize..];
        c[3] > 0 && (c[0] as i32 - PAPER.0 as i32).abs() + (c[1] as i32 - PAPER.1 as i32).abs() + (c[2] as i32 - PAPER.2 as i32).abs() > 12
    };
    let mut out = vec![];
    let mut y = top;
    while y < bottom {
        if !(left..right).any(|x| ink(x, y)) {
            y += 1;
            continue;
        }
        let y0 = y;
        while y < bottom && (left..right).any(|x| ink(x, y)) {
            y += 1;
        }
        let used: Vec<bool> = (left..right).map(|x| (y0..y).any(|y| ink(x, y))).collect();
        let space = (4.0 * k).round() as usize;
        let mut x = 0;
        while x < used.len() && out.len() < 400 {
            if !used[x] {
                x += 1;
                continue;
            }
            let x0 = x;
            let mut end = x + 1;
            while x < used.len() && x < end + space {
                if used[x] {
                    end = x + 1;
                }
                x += 1;
            }
            let (pw, ph) = ((end - x0) as u32, y - y0);
            let Some(mut p) = Pixmap::new(pw, ph) else { continue };
            for row in 0..ph {
                for col in 0..pw {
                    let (sx, sy) = (left + x0 as u32 + col, y0 + row);
                    if ink(sx, sy) {
                        let from = ((sy * w + sx) * 4) as usize;
                        let to = ((row * pw + col) * 4) as usize;
                        p.data_mut()[to..to + 4].copy_from_slice(&data[from..from + 4]);
                    }
                }
            }
            out.push(Piece { pm: p, x: (left + x0 as u32) as f32, y: y0 as f32 });
        }
    }
    out
}

// ---------------------------------------------------------------------------- one playing ---

/// What a frame needs to know.
pub struct Scene {
    pub look: Eyes,
    /// the real eyes at rest, in drawn-up places
    pub rest: [Eye; 2],
    /// the box's size in ordinary pixels
    pub size: (f32, f32),
    /// how many letters have been typed, for Peekaboo to follow
    pub typed: usize,
    /// the messages' area: its top and bottom, in ordinary pixels of the box
    pub body: (f32, f32),
    /// the screen's scale, and how far into the picture the box's corner is, in real pixels
    pub k: f32,
    pub corner: (f32, f32),
}

/// An animation that's playing.
pub struct Run {
    pub kind: Kind,
    /// seconds since it began
    pub t: f32,
    pub pieces: Vec<Piece>,
    plane: Option<Plane>,
}

impl Run {
    pub fn new(kind: Kind, pieces: Vec<Piece>) -> Run {
        Run { kind, t: 0.0, pieces, plane: None }
    }
    pub fn done(&self) -> bool {
        self.t >= self.kind.length()
    }
    /// How far the box is shaken now, in ordinary pixels: only by Hop Down's stamp.
    pub fn jolt(&self) -> (f32, f32) {
        (0.0, if self.kind == Kind::Hop { shaken(self.t + 0.6 - HIT) } else { 0.0 })
    }
    /// Draw this moment over the box's picture `pm` (its eyes not yet on it). `k` is the screen's scale and
    /// `corner` the box's top left in real pixels.
    pub fn paint(&mut self, pm: &mut Pixmap, s: &Scene) {
        let t = self.t;
        // anchored to the right, where the eyes are
        let mut b = Brush::new(pm, s.k, s.corner.0 / s.k + s.size.0 - 400.0, s.corner.1 / s.k);
        // from 400-wide places to the box's own left edge
        let edge = 400.0 - s.size.0;
        match self.kind {
            Kind::Peekaboo => peekaboo(&mut b, s, t),
            Kind::Hearts => hearts(&mut b, s, t),
            Kind::Plane => self.plane.get_or_insert_with(|| Plane::new(s.size.1)).paint(&mut b, s, t),
            Kind::Hop | Kind::Breath | Kind::Lights => cleared(self.kind, &mut b, s, t, edge, &self.pieces),
        }
    }
}

fn peekaboo(b: &mut Brush, s: &Scene, t: f32) {
    let h = s.size.1;
    // behind the field, where the typing is
    let (up, down) = (h - 72.0, h - 10.0);
    let along = (88.0 + s.typed as f32 * 7.6).clamp(150.0, 250.0) + (400.0 - s.size.0);
    let rest_y = (s.rest[0].y + s.rest[1].y) / 2.0;
    let rest_x = (s.rest[0].x + s.rest[1].x) / 2.0;
    let eyes = |x: f32, y: f32, rot: f32| moved(&s.rest, x - rest_x, y - rest_y, 0.9, 0.95, 0.95 * blink(t, &[2.4, 3.9]), rot);
    if t < 0.4 {
        // ducking out of the top
        b.eyes(s.look, eyes(rest_x, mix(rest_y, -60.0, sm(t, 0.0, 0.4)), 0.0), None);
    } else if t < 5.0 {
        let mut y = mix(down, up, sm(t, 0.4, 1.0));
        y -= 12.0 * bump(ph(t, 4.3, 4.8));
        let look = if t > 1.2 && t < 4.2 { ((t - 1.2) * 2.4).sin() * 4.0 } else { 0.0 };
        b.eyes(s.look, eyes(along, y, look), Some((150.0, h - 69.0)));
    } else if t < 5.45 {
        b.eyes(s.look, eyes(along, mix(up, down, sm(t, 5.0, 5.45)), 0.0), Some((150.0, h - 69.0)));
    } else {
        b.eyes(s.look, eyes(rest_x, mix(-60.0, rest_y, sm(t, 5.45, 6.0)), 0.0), None);
    }
}

fn heart(b: &mut Brush, x: f32, y: f32, scale: f32, a: f32, rot: f32) {
    let mut p = PathBuilder::new();
    p.move_to(0.0, 10.0);
    p.cubic_to(-14.0, -2.0, -6.0, -11.0, 0.0, -4.0);
    p.cubic_to(6.0, -11.0, 14.0, -2.0, 0.0, 10.0);
    p.close();
    let t = Transform::from_translate(x, y).pre_concat(Transform::from_rotate(rot)).pre_scale(scale, scale);
    b.fill(p.finish(), (255, 95, 143), a, t);
}

fn hearts(b: &mut Brush, s: &Scene, t: f32) {
    const SHUT: f32 = 0.3;
    const BURST: f32 = 1.25;
    const END: f32 = 3.9;
    let squeeze = sm(t, SHUT, SHUT + 0.3);
    let wob = if t > SHUT + 0.3 && t < BURST { ((t - SHUT) * 38.0).sin() * (0.5 + (t - SHUT) * 0.7) } else { 0.0 };
    if t < SHUT {
        b.eyes(s.look, s.rest, None);
    } else if t < BURST {
        // squeezed shut into crescents, trembling
        for (i, e) in s.rest.iter().enumerate() {
            let d = if i == 0 { 1.0 } else { -1.0 };
            let (x, y) = (e.x + wob * 3.0 * d, e.y + (t * 47.0 + i as f32 * 2.0).sin() * wob.abs() * 2.0);
            let (rx, ry) = (e.w / 2.0 * (1.0 + 0.22 * squeeze), e.h / 2.0 - 7.0 * squeeze);
            let turn = Transform::from_rotate_at(e.rot * (1.0 - squeeze) + wob * 4.0, x, y);
            b.fill(ellipse(x, y, rx, ry), s.look.col, 1.0, turn);
            // only the eye is cut away, not whatever is under it
            let cut = y + ry * 2.3 - ry * 1.62 * squeeze;
            let mask = ellipse(x, y, rx + 1.0, ry + 1.0).and_then(|p| {
                let mut m = Mask::new(b.pm.width(), b.pm.height())?;
                m.fill_path(&p, FillRule::Winding, true, b.at.pre_concat(turn));
                Some(m)
            });
            if let Some(p) = ellipse(x, cut, rx * 1.2, ry * 1.05) {
                b.pm.fill_path(&p, &solid((0, 0, 0), 1.0), FillRule::Winding, b.at, mask.as_ref());
            }
        }
    }
    let u = t - BURST;
    let love = if t >= BURST { 1.0 - sm(t, END - 0.3, END) } else { 0.0 };
    let (cx, cy) = (MID, 56.0);
    if u > 0.0 && u < 0.45 {
        let k = u / 0.45;
        for n in 0..14 {
            let a = n as f32 / 14.0 * TAU;
            let (r0, r1) = (30.0 + k * 75.0, 30.0 + k * 75.0 + 22.0 * (1.0 - k));
            b.stroke(line(&[(cx + a.cos() * r0, cy + a.sin() * r0), (cx + a.cos() * r1, cy + a.sin() * r1)]), (255, 179, 201), 1.0, 4.0 * (1.0 - k), Transform::identity());
        }
    }
    // rings of them streaming out all round
    for (w, born) in [0.0f32, 0.8, 1.6].into_iter().enumerate() {
        let k = cl((u - born) / 1.3);
        if k > 0.0 && k < 1.0 && BURST + born < END {
            let n = if w > 0 { 9 } else { 12 };
            for m in 0..n {
                let a = (m as f32 + w as f32 * 0.5) / n as f32 * TAU;
                let r = 34.0 + out(k) * if w > 0 { 120.0 } else { 165.0 } * if m % 2 == 1 { 1.0 } else { 0.72 };
                let size = if w > 0 { 0.9 } else { 1.25 } * sm(k, 0.0, 0.15) * (1.0 - 0.3 * k);
                heart(b, cx + a.cos() * r, cy + a.sin() * r, size, 1.0 - sm(k, 0.6, 1.0), a.cos() * 25.0);
            }
        }
    }
    if love > 0.0 {
        // the eyes are hearts, throbbing
        let beat = u.rem_euclid(0.8);
        let throb = love * ((-((beat - 0.1) / 0.063).powi(2)).exp() * 0.22 + (-((beat - 0.32) / 0.063).powi(2)).exp() * 0.13);
        let pop = if u < 0.4 { 1.0 + bump(u / 0.4) * 0.45 * (1.0 - u / 0.4 * 0.3) - if u < 0.12 { (1.0 - u / 0.12) * 0.6 } else { 0.0 } } else { 1.0 };
        for (e, rot) in s.rest.iter().zip([-8.0, 8.0]) {
            heart(b, e.x, e.y, e.w / 41.0 * 3.3 * (pop * love + throb), 1.0, rot);
        }
    } else if t >= END - 0.3 {
        // and they open again
        let open = sm(t, END, END + 0.3).max(0.06);
        b.eyes(s.look, moved(&s.rest, 0.0, 0.0, 1.0, 1.0, open, 0.0), None);
    }
}

// ------------------------------------------------------------------------------ the paper plane ---

const PLANE_SPEED: f32 = 255.0;
const PLANE_GO: f32 = 0.2;
pub const PLANE_END: f32 = 10.0;
const CX: f32 = 302.0;
const CY: f32 = 62.0;

struct Plane {
    /// points along the way and how far along each is
    path: Vec<(f32, f32, f32)>,
    /// when it's gone
    gone: f32,
    /// where each eye has got to, 120 times a second
    looks: [Vec<(f32, f32)>; 2],
}

impl Plane {
    /// `h` is how tall the box is: it sets off from the field at the bottom.
    fn new(h: f32) -> Plane {
        // up out of the field, one wide lazy swirl, then over into a loop round the eyes
        let mut q: Vec<(f32, f32)> = (0..=60).map(|i| (95.0, 492.0 - 62.0 * i as f32 / 60.0)).collect();
        for i in 1..=420 {
            let u = i as f32 / 420.0;
            let a = PI + TAU * u;
            q.push((200.0 + 105.0 * a.cos(), 430.0 - 160.0 * u + 92.0 * a.sin()));
        }
        for i in 1..=200 {
            let a = PI + 0.5 * PI * i as f32 / 200.0;
            q.push((CX + (CX - 95.0) * a.cos(), 270.0 + (270.0 - (CY - 56.0)) * a.sin()));
        }
        // the lower part moves with the field
        let stretch = |y: f32| y + (h - 580.0) * smooth(cl((y - CY) / 430.0));
        let mut path: Vec<(f32, f32, f32)> = vec![];
        let push = |path: &mut Vec<(f32, f32, f32)>, p: (f32, f32)| {
            let far = path.last().map_or(0.0, |l| l.2 + (p.0 - l.0).hypot(p.1 - l.1));
            path.push((p.0, p.1, far));
        };
        for i in 0..q.len() {
            let w = 24.min(i).min(q.len() - 1 - i);
            let (mut x, mut y) = (0.0, 0.0);
            for p in &q[i - w..=i + w] {
                x += p.0;
                y += p.1;
            }
            let n = (2 * w + 1) as f32;
            push(&mut path, (x / n, stretch(y / n)));
        }
        for i in 1..=240 {
            let a = 1.5 * PI + TAU * i as f32 / 240.0;
            push(&mut path, (CX + 80.0 * a.cos(), CY + 56.0 * a.sin()));
        }
        for i in 1..=60 {
            let k = i as f32 / 60.0;
            push(&mut path, (CX + 230.0 * k, CY - 56.0 - 34.0 * k * k));
        }
        let mut p = Plane { gone: 0.0, looks: [vec![], vec![]], path };
        p.gone = PLANE_GO + p.path.last().map_or(0.0, |l| l.2) / PLANE_SPEED + 0.3;
        // the eyes are a soft spring chasing the plane, one a shade behind the other
        for (n, w) in [7.5f32, 6.8].into_iter().enumerate() {
            let (mut x, mut y, mut vx, mut vy) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for i in 0..=(PLANE_END * 120.0) as usize {
                let a = i as f32 / 120.0;
                let goal = if a < PLANE_GO || a > p.gone + 0.55 {
                    (0.0, 0.0)
                } else {
                    let at = p.at(p.far((a + 0.12).min(p.gone)));
                    let (dx, dy) = (at.0 - CX, at.1 - CY);
                    (31.0 * dx / dx.hypot(80.0), 21.0 * dy / dy.hypot(70.0))
                };
                vx += (w * w * (goal.0 - x) - 1.64 * w * vx) / 120.0;
                vy += (w * w * (goal.1 - y) - 1.64 * w * vy) / 120.0;
                x += vx / 120.0;
                y += vy / 120.0;
                p.looks[n].push((x, y));
            }
        }
        p
    }
    fn far(&self, a: f32) -> f32 {
        let u = (a - PLANE_GO).max(0.0);
        let d = if u < 0.6 { PLANE_SPEED * u * u / 1.2 } else { PLANE_SPEED * (u - 0.3) };
        d.min(self.path.last().map_or(0.0, |l| l.2))
    }
    fn at(&self, d: f32) -> (f32, f32) {
        let i = self.path.partition_point(|p| p.2 < d).clamp(1, self.path.len() - 1);
        let (a, b) = (self.path[i - 1], self.path[i]);
        let k = cl((d - a.2) / (b.2 - a.2).max(0.001));
        (mix(a.0, b.0, k), mix(a.1, b.1, k))
    }
    /// The plane itself, wobbling a little across its path.
    fn flying(&self, a: f32) -> (f32, f32) {
        let d = self.far(a);
        let (p, q, o) = (self.at(d), self.at(d + 4.0), self.at((d - 4.0).max(0.0)));
        let (dx, dy) = (q.0 - o.0, q.1 - o.1);
        let n = dx.hypot(dy).max(0.001);
        let w = ((a - PLANE_GO) * 4.2).sin() * 3.0;
        (p.0 - dy / n * w, p.1 + dx / n * w)
    }
    fn paint(&self, b: &mut Brush, s: &Scene, t: f32) {
        if t > 0.5 && t < self.gone {
            // the dotted trail
            let mut was = self.flying((t - 0.9).max(PLANE_GO));
            let mut since = 0.0;
            for j in 1..=90 {
                let p = self.flying((t - 0.9 + j as f32 * 0.01).clamp(PLANE_GO, self.gone));
                since += (p.0 - was.0).hypot(p.1 - was.1);
                if since >= 9.0 {
                    since = 0.0;
                    b.fill(ellipse(p.0, p.1, 1.1, 1.1), (185, 163, 255), 0.55, Transform::identity());
                }
                was = p;
            }
        }
        let i = ((t * 120.0).round() as usize).min(self.looks[0].len() - 1);
        let blink = blink(t, &[self.gone + 1.4]);
        let eyes: [Eye; 2] = std::array::from_fn(|n| {
            let (fx, fy) = self.looks[n][i];
            let side = if n == 0 { -1.0 } else { 1.0 };
            let e = s.rest[n];
            Eye { x: e.x + fx, y: e.y + fy, w: e.w * (1.0 + side * 0.06 * fx / 31.0), h: e.h * blink, rot: e.rot + (self.looks[0][i].0 + self.looks[1][i].0) / 2.0 * 0.42 }
        });
        b.eyes(s.look, eyes, None);
        if t > 0.15 && t < self.gone {
            let (p, q, o) = (self.flying(t), self.flying(t + 0.07), self.flying(t - 0.07));
            let turn = Transform::from_translate(p.0, p.1)
                .pre_concat(Transform::from_rotate((q.1 - o.1).atan2(q.0 - o.0).to_degrees()))
                .pre_scale(sm(t, 0.15, 0.5) * 0.92, sm(t, 0.15, 0.5) * 0.92);
            for (pts, col) in [([(30.0, 0.0), (-28.0, -20.0), (-14.0, 0.0)], (244, 245, 250)), ([(30.0, 0.0), (-14.0, 0.0), (-28.0, 20.0)], (185, 188, 203))] {
                let mut tri = PathBuilder::new();
                tri.move_to(pts[0].0, pts[0].1);
                tri.line_to(pts[1].0, pts[1].1);
                tri.line_to(pts[2].0, pts[2].1);
                tri.close();
                b.fill(tri.finish(), col, 1.0, turn);
            }
        }
    }
}

// ----------------------------------------------------------------------------- New Chat and Clear ---

/// Where a piece of the old chat has got to: moved by, and turned by.
#[derive(Default)]
pub(crate) struct Toss {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

fn cleared(kind: Kind, b: &mut Brush, s: &Scene, t: f32, edge: f32, pieces: &[Piece]) {
    let pieces = if kind == Kind::Lights && t >= UNSEEN { &[] } else { pieces };
    old_words(b, (edge, 400.0), s.body, kind.length() - t, pieces, |n, x, y| match kind {
        Kind::Hop => falling(n, t + 0.6, y, s.body.1 - 13.0),
        Kind::Breath => blown(n, t + 0.6, x, y, MOUTH),
        _ => Toss::default(),
    });
    match kind {
        Kind::Hop => hop(b, s, t + 0.6),
        Kind::Breath => breath(b, s, t + 0.6),
        _ => lights(b, s, t + 0.55),
    }
}

/// By then Lights Out's old words are gone, in the dark.
pub(crate) const UNSEEN: f32 = 1.6;

/// The old words, each where `to` says it has got to (from its number and its middle), over a clean sheet. The chat as it now
/// is shows again at the end: it's over in `left` seconds. `sides` and `body`: the messages' area.
pub(crate) fn old_words(b: &mut Brush, sides: (f32, f32), (top, bottom): (f32, f32), left: f32, pieces: &[Piece], to: impl Fn(usize, f32, f32) -> Toss) {
    let back = 1.0 - sm(left, 0.0, 0.6);
    let sheet = tiny_skia::Rect::from_ltrb(sides.0 + 1.5, top, sides.1 - 1.5, bottom).map(PathBuilder::from_rect);
    b.fill(sheet.clone(), PAPER, 1.0 - back, Transform::identity());
    if back == 0.0 {
        let (k, at) = (b.at.sx, b.at);
        let mask = sheet.and_then(|r| {
            let mut m = Mask::new(b.pm.width(), b.pm.height())?;
            m.fill_path(&r, FillRule::Winding, false, at);
            Some(m)
        });
        for (n, p) in pieces.iter().enumerate() {
            let (w, h) = (p.pm.width() as f32, p.pm.height() as f32);
            // its middle, in drawn-up places
            let q = to(n, (p.x + w / 2.0 - at.tx) / k, (p.y + h / 2.0 - at.ty) / k);
            let (cx, cy) = (p.x + w / 2.0 + q.x * k, p.y + h / 2.0 + q.y * k);
            if cy - h > at.ty + bottom * k || cx + w < 0.0 {
                continue;
            }
            let at = Transform::from_translate(cx, cy).pre_concat(Transform::from_rotate(q.r)).pre_translate(-w / 2.0, -h / 2.0);
            let paint = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
            b.pm.draw_pixmap(0, 0, p.pm.as_ref(), &paint, at, mask.as_ref());
        }
    }
}

/// When Hop Down's eyes hit the ground, by `hop`'s clock (0.6 s ahead of the run's): the box shakes and the
/// words let go on that very frame.
pub(crate) const HIT: f32 = 1.88;

/// How far down a stamp has the box, that long after it.
pub(crate) fn shaken(d: f32) -> f32 {
    if (0.0..0.36).contains(&d) { (d * 48.0).cos() * 8.0 * (1.0 - d / 0.36).powi(2) } else { 0.0 }
}

/// Like rocks: straight down, a thud and one small bounce, a pile, and then the floor lets them go.
pub(crate) fn falling(n: usize, t: f32, y: f32, floor: f32) -> Toss {
    const G: f32 = 1500.0;
    // knocked loose, all at once: already moving, some harder than others
    let v0 = 90.0 + rnd(n, 1) * 170.0;
    let u = (t - HIT).max(0.0);
    let drop = (floor - rnd(n, 3) * 26.0 - y).max(0.0);
    let fall = ((v0 * v0 + 2.0 * G * drop).sqrt() - v0) / G;
    let spin = (rnd(n, 4) - 0.5) * 70.0;
    let (mut down, mut r) = (0.0, 0.0);
    if u > 0.0 && u < fall {
        (down, r) = (v0 * u + 0.5 * G * u * u, spin * u / fall);
    } else if u > 0.0 {
        let (v, a) = ((v0 + G * fall) * 0.17, u - fall);
        down = drop - (v * a - 0.5 * G * a * a).max(0.0);
        r = spin * (1.0 + 0.4 * sm(a, 0.0, 0.2));
    }
    let away = (t - (4.35 + rnd(n, 2) * 0.25)).max(0.0);
    Toss { x: (rnd(n, 2) - 0.5) * 10.0 * cl(u / 0.4), y: down + 0.5 * G * away * away, r }
}

/// Where the breath comes out.
const MOUTH: (f32, f32) = (307.0, 88.0);

/// Carried off by the wind, out of the far side.
pub(crate) fn blown(n: usize, t: f32, x: f32, y: f32, mouth: (f32, f32)) -> Toss {
    let (vx, vy) = (x - mouth.0, y - mouth.1);
    let d = vx.hypot(vy).max(1.0);
    let (nx, ny) = (vx / d, vy / d);
    let go = 2.45 + d / 640.0 + rnd(n, 1) * 0.12;
    let u = (t - go).max(0.0);
    let a = u * (9.0 + rnd(n, 3) * 4.0) + rnd(n, 6) * 0.3;
    let swirl = (u * 60.0).min(32.0) * (0.5 + rnd(n, 2) * 0.7);
    let push = u * u * 520.0 + u * 130.0;
    let way = if rnd(n, 5) > 0.5 { 1.0 } else { -1.0 };
    Toss { x: nx * push * 0.55 + swirl * a.sin(), y: ny * push * 0.55 + u * u * 560.0 + u * 120.0 - swirl * (1.0 - a.cos()) * 0.8, r: way * u * u * 330.0 }
}

/// A long gather, a hard shove up, and down like a stone.
fn hop(b: &mut Brush, s: &Scene, t: f32) {
    let gather = sm(t, 0.75, 1.35) * (1.0 - cl((t - 1.45) / 0.07));
    let (up, dn) = (cl((t - 1.45) / 0.26), cl((t - 1.71) / 0.17));
    let h = if t < 1.71 { out(up) } else { 1.0 - dn * dn * dn };
    let air = if t > 1.45 && t < HIT { h } else { 0.0 };
    let hit = if t >= HIT { 1.0 - sm(t, HIT + 0.22, HIT + 0.85) } else { 0.0 };
    let stretch = if t > 1.45 && t < 1.6 { 1.0 - (t - 1.45) / 0.15 } else { 0.0 };
    let streak = if t > 1.71 && t < HIT { dn } else { 0.0 };
    let look = sm(t, 2.8, 3.2) * (1.0 - sm(t, 4.0, 4.5));
    let q = ((gather * 2.1 + hit * 2.6 - stretch * 1.2 - streak * 1.4) / 2.6).clamp(-0.7, 1.0);
    let (sq, st) = (q.max(0.0), (-q).max(0.0));
    let grow = 1.0 - 0.06 * air;
    let dy = 19.0 * gather - 20.0 * air + 17.0 * hit + 8.0 * look + 27.0 * grow * 0.4 * sq;
    let mut eyes = moved(&s.rest, 0.0, dy, grow, grow * (1.0 + 0.16 * sq - 0.1 * st), grow * (1.0 - 0.4 * sq + 0.22 * st) * blink(t, &[0.6]), 0.0);
    for (e, r) in eyes.iter_mut().zip([-30.0, -10.0]) {
        e.rot += r * look * (1.0 - 0.5 * sq);
    }
    b.eyes(s.look, eyes, None);
    if t >= HIT && t < HIT + 0.35 {
        thud(b, (t - HIT) / 0.35, 48.0, Transform::from_translate(MID, 86.0));
    }
}
/// The puff at either side of a stamp, `k` of the way through, that far from the middle.
pub(crate) fn thud(b: &mut Brush, k: f32, far: f32, at: Transform) {
    for d in [-1.0, 1.0] {
        let mut p = PathBuilder::new();
        p.move_to(d * far, 0.0);
        p.quad_to(d * (far + 22.0 * k), -4.0, d * (far + 34.0 * k), -12.0 * k);
        b.stroke(p.finish(), (207, 211, 230), 1.0, 4.0 * (1.0 - k), at);
    }
}

/// One line of wind with a curl on the end, as points: from (x0, y) leftwards.
fn curl(x0: f32, y: f32, len: f32, r: f32, up: bool) -> Vec<(f32, f32)> {
    const C: f32 = 0.5523;
    let s = if up { 1.0 } else { -1.0 };
    let mut at = (x0 - len, y);
    let mut pts = vec![(x0, y), at];
    // four quarter turns, each tighter than the last
    let turns: [((f32, f32), (f32, f32), f32); 4] = [((-1.0, 0.0), (0.0, -1.0), r), ((0.0, -1.0), (1.0, 0.0), r), ((1.0, 0.0), (0.0, 1.0), r * 0.78), ((0.0, 1.0), (-1.0, 0.0), r * 0.5)];
    for (from, to, r) in turns {
        let end = (at.0 + (from.0 + to.0) * r, at.1 + (from.1 + to.1) * r * s);
        let c1 = (at.0 + from.0 * r * C, at.1 + from.1 * r * C * s);
        let c2 = (end.0 - to.0 * r * C, end.1 - to.1 * r * C * s);
        for i in 1..=12 {
            let k = i as f32 / 12.0;
            let v = 1.0 - k;
            let bez = |a: f32, b: f32, c: f32, d: f32| v * v * v * a + 3.0 * v * v * k * b + 3.0 * v * k * k * c + k * k * k * d;
            pts.push((bez(at.0, c1.0, c2.0, end.0), bez(at.1, c1.1, c2.1, end.1)));
        }
        at = end;
    }
    pts
}

/// The part of a line from `a` to `b` of its length.
fn part(pts: &[(f32, f32)], a: f32, b: f32) -> Vec<(f32, f32)> {
    let step = |p: &[(f32, f32)]| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1);
    let whole: f32 = pts.windows(2).map(step).sum();
    let (a, b) = (a * whole, b * whole);
    let (mut far, mut out) = (0.0, vec![]);
    for p in pts.windows(2) {
        let n = step(p);
        if far + n >= a && far <= b {
            let at = |d: f32| {
                let k = cl((d - far) / n.max(0.001));
                (mix(p[0].0, p[1].0, k), mix(p[0].1, p[1].1, k))
            };
            if out.is_empty() {
                out.push(at(a));
            }
            out.push(at(b));
        }
        far += n;
    }
    out
}

/// A breath in, then the wind comes out of them and fans down across the page.
fn breath(b: &mut Brush, s: &Scene, t: f32) {
    let fill = sm(t, 1.0, 2.2) * (1.0 - sm(t, 2.35, 2.55));
    let blow = sm(t, 2.35, 2.55) * (1.0 - sm(t, 5.0, 5.5));
    let jitter = if blow > 0.5 { (t * 50.0).sin() * 1.2 } else { 0.0 };
    let grow = 1.0 + 0.16 * fill - 0.08 * blow;
    let open = (1.0 - 0.42 * blow) * blink(t, &[0.6]);
    let mut eyes = moved(&s.rest, 4.0 * fill - 4.0 * blow + jitter, -5.0 * fill + 9.0 * blow, grow, grow * (1.0 + 0.22 * (blow * 0.6 - fill * 0.2)), grow * open * (1.0 - 0.25 * (blow * 0.6 - fill * 0.2)), 0.0);
    for (e, r) in eyes.iter_mut().zip([-34.0 * blow, -22.0 * blow]) {
        e.rot += r;
    }
    b.eyes(s.look, eyes, None);
    for g in GUSTS {
        wind(b, t, MOUTH, g);
    }
}
/// The gusts: which way each blows (degrees down from the left), when it starts, how big and how solid it is.
pub(crate) const GUSTS: [(f32, f32, f32, f32); 4] = [(66.0, 2.45, 1.0, 1.0), (52.0, 2.85, 0.75, 0.85), (80.0, 3.05, 0.85, 0.9), (62.0, 3.5, 0.75, 0.7)];
/// One of them, on its way from `mouth`.
pub(crate) fn wind(b: &mut Brush, t: f32, mouth: (f32, f32), (deg, start, size, solid): (f32, f32, f32, f32)) {
    let k = (t - start) / 2.1;
    if k <= 0.0 || k >= 1.0 {
        return;
    }
    let lines = [(curl(-22.0, -22.0, 62.0, 21.0, true), 0.0), (curl(-48.0, -4.0, 96.0, 12.0, true), 0.07), (curl(-18.0, 18.0, 58.0, 24.0, false), 0.12), (curl(-70.0, 36.0, 62.0, 11.0, false), 0.2)];
    let dashes = [(0.0, -22.0, 10.0), (-6.0, -4.0, 22.0), (4.0, 18.0, 12.0), (-28.0, 36.0, 14.0), (-12.0, 36.0, 6.0)];
    let g = (0.45 + 0.75 * sm(k, 0.0, 0.7)) * size;
    let d = 10.0 + k * k * 260.0 + k * 300.0;
    let turn = Transform::from_translate(mouth.0 - deg.to_radians().cos() * d * g * 0.95, mouth.1 + deg.to_radians().sin() * d * g * 0.95)
        .pre_concat(Transform::from_rotate(-deg * 0.8))
        .pre_scale(g, g);
    let (a, w) = (solid * (1.0 - sm(k, 0.95, 1.0)), 4.2 / g.max(0.6));
    for (pts, lag) in &lines {
        let inn = sm(k, lag * 0.4, lag * 0.4 + 0.3);
        let outk = sm(k, 0.82 + lag * 0.2, 1.04);
        if inn - outk >= 0.01 {
            b.stroke(line(&part(pts, outk, inn)), (228, 238, 255), a, w, turn);
        }
    }
    for (i, (x, y, len)) in dashes.iter().enumerate() {
        let x = x - (t * 90.0 + i as f32 * 17.0) % 26.0;
        b.stroke(line(&[(x, *y), (x - len, *y)]), (228, 238, 255), a * sm(k, 0.05, 0.25) * (1.0 - sm(k, 0.5, 0.8)), w, turn);
    }
}

/// The little button under the eyes: `here` is how much of it shows, `down` how far it's pressed.
const BUTTON: (f32, f32) = (268.0, 96.0);
fn button(b: &mut Brush, here: f32, down: f32, off: bool, at: Transform) {
    b.fill(ellipse(0.0, 3.5, 14.0, 2.2), (0, 0, 0), 0.5 * here, at);
    b.fill(pill(-13.0, -3.0, 26.0, 6.0, 3.0), (207, 202, 189), here, at);
    b.fill(pill(-6.5, -8.0 + 3.0 * down, 13.0, 6.0 - 2.5 * down, 2.6), if off { (201, 196, 182) } else { (251, 247, 234) }, here, at);
    b.fill(ellipse(9.0, 0.0, 1.3, 1.3), if off { (107, 103, 94) } else { (255, 176, 32) }, here, at);
}

/// When it's pressed: off, and on again.
pub(crate) const SWITCHED: (f32, f32) = (1.62, 3.22);
/// The dark over the whole box, and the button that brings it, `at` that place.
pub(crate) fn switch(b: &mut Brush, t: f32, sides: (f32, f32), tall: f32, at: Transform) {
    let (off_at, on_at) = SWITCHED;
    let off = t >= off_at && t < on_at;
    // a flicker as the light comes back
    let flick = if t >= on_at && t < on_at + 0.55 { [0.0, 0.75, 0.1, 0.8, 0.0, 0.0][(((t - on_at) * 10.0) as usize).min(5)] } else { 0.0 };
    let dark = if off { 1.0 } else { flick };
    let veil = tiny_skia::Rect::from_ltrb(sides.0 + 1.5, 1.5, sides.1 - 1.5, tall - 1.5).map(PathBuilder::from_rect);
    b.fill(veil, (0, 0, 0), dark, Transform::identity());
    let down = (sm(t, off_at - 0.04, off_at) * (1.0 - sm(t, off_at + 0.3, off_at + 0.45))).max(sm(t, on_at - 0.04, on_at) * (1.0 - sm(t, on_at + 0.3, on_at + 0.45)));
    let here = sm(t, 0.55, 1.05) * (1.0 - sm(t, 3.95, 4.55)) * if off { 0.7 } else { 1.0 };
    button(b, here, down, off, at);
}

/// A switch on the floor beside them: a hop across and a stamp, once for off and once for on.
fn lights(b: &mut Brush, s: &Scene, t: f32) {
    let jump = |t0: f32| {
        let (k, home) = (cl((t - t0) / 0.42), cl((t - t0 - 0.62) / 0.45));
        [sm(t, t0, t0 + 0.42) * (1.0 - sm(t, t0 + 0.62, t0 + 1.07)), bump(k) + bump(home) * 0.7, bump((t - t0 - 0.4) / 0.3), bump((t - t0 + 0.25) / 0.27)]
    };
    let (a, z) = (jump(1.2), jump(2.8));
    let [go, air, land, crouch] = std::array::from_fn(|i| a[i] + z[i]);
    switch(b, t, (400.0 - s.size.0, 400.0), s.size.1, Transform::from_translate(BUTTON.0, BUTTON.1));
    let squash = land * 1.6 + crouch * 0.9;
    let rock = if t >= 2.0 && t < 2.6 { ((t - 2.0) / 0.6 * TAU).sin() * 12.0 } else { 0.0 };
    // their middle comes down on the button
    let mut eyes = moved(&s.rest, -34.0 * go, -20.0 * air + 20.0 * go + 3.0 * land + 4.0 * crouch, 1.0 - 0.29 * go, 1.0 + 0.22 * squash * 0.6, (1.0 - 0.25 * squash * 0.6) * blink(t, &[0.6]), 0.0);
    for e in &mut eyes {
        e.rot += rock;
    }
    b.eyes(s.look, eyes, None);
}

// ------------------------------------------------------------------------------- the side bar ---

/// The lasso's moments, in seconds: thrown, landed, the sharp tug (at once), all done.
const LASSO: (f32, f32, f32, f32) = (1.15, 1.55, 1.55, 2.5);
/// From when the side bar is held fast.
pub const ROPED: f32 = LASSO.2;
/// Where the hand is, from between their eyes: just over their heads.
const HAND: (f32, f32) = (-4.0, -36.0);

/// The ways of getting the side bar open and shut.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shove {
    /// a shoulder barge to open
    Barge,
    /// a jump down onto the side bar's own button to open
    Stomp,
    /// a barge at the right-hand wall to shut
    Slam,
    /// rope it and give one big tug
    Lasso,
    Magnet,
}

/// When the stomp lands on the button.
const STOMP: f32 = 0.84;

/// How the side bar is at a moment: how far out (0 to 1), and the eyes. Nothing trembles or bounces.
pub struct Shoved {
    pub out: f32,
    pub eyes: [Eye; 2],
}

impl Shove {
    pub const ALL: [Shove; 5] = [Shove::Barge, Shove::Stomp, Shove::Slam, Shove::Lasso, Shove::Magnet];
    pub fn length(self) -> f32 {
        [1.65, 1.7, 1.35, LASSO.3, 1.45][self as usize]
    }
    /// The one knock of a barge or a stomp, in ordinary pixels: over and back, once.
    pub fn knock(self, t: f32) -> (f32, f32) {
        let (hit, way) = match self {
            Shove::Barge => (1.0, -9.0),
            Shove::Slam => (0.62, 9.0),
            Shove::Stomp => return (0.0, (PI * ph(t, STOMP, STOMP + 0.18)).sin() * 8.0),
            _ => return (0.0, 0.0),
        };
        ((PI * ph(t, hit, hit + 0.18)).sin() * way, 0.0)
    }
    pub fn opens(self) -> bool {
        matches!(self, Shove::Barge | Shove::Stomp)
    }
    /// None: whoever uses it wants none of them, and it just slides.
    pub fn pick(open: bool, p: &mut Picker, s: &Settings) -> Option<Shove> {
        let l = if open { &MOVES[..2] } else { &MOVES[2..5] };
        let got = p.one_of("moves", l, s)?;
        MOVES.iter().position(|m| *m == got).map(|n| Shove::ALL[n])
    }
    /// `button` is the middle of the top edge of the side bar's button, in drawn-up places.
    pub fn at(self, t: f32, rest: &[Eye; 2], button: (f32, f32)) -> Shoved {
        // the eyes: across (rightwards), down, width, height and gap as factors of their own
        #[derive(Clone, Copy)]
        struct P(f32, f32, f32, f32, f32);
        let go = |a: P, b: P, k: f32| P(mix(a.0, b.0, k), mix(a.1, b.1, k), mix(a.2, b.2, k), mix(a.3, b.3, k), mix(a.4, b.4, k));
        // as drawn up: from the right, from the floor, size and gap in pixels
        let at = |x: f32, y: f32, w: f32, h: f32, gap: f32| P(94.0 - x, 526.0 - y, w / 37.0, h / 58.0, gap / 31.5);
        let home = P(0.0, 0.0, 1.0, 1.0, 1.0);
        let (out_, e) = match self {
            Shove::Barge => {
                // they draw right back, hold it, then charge
                let (wind, hit) = (at(58.0, 523.0, 50.0, 48.0, 33.0), at(122.0, 526.0, 23.0, 68.0, 22.0));
                let e = if t < 0.6 {
                    go(home, wind, smooth(ph(t, 0.0, 0.6)))
                } else if t < 0.85 {
                    wind
                } else if t < 1.0 {
                    go(wind, hit, ph(t, 0.85, 1.0).powi(2))
                } else {
                    go(hit, home, smooth(ph(t, 1.08, 1.65)))
                };
                (out(ph(t, 1.0, 1.45)), e)
            }
            Shove::Stomp => {
                // small enough to stand on it, their feet a little way into its top edge
                const SMALL: f32 = 0.58;
                const OFF: f32 = 0.44;
                let tall = rest[0].h.max(rest[1].h);
                let on = |w: f32, h: f32| P(button.0 - (rest[0].x + rest[1].x) / 2.0, button.1 + 5.0 - tall * SMALL * h / 2.0 - rest[0].y, SMALL * w, SMALL * h, 0.6);
                let (low, land, flat) = (at(94.0, 513.0, 46.0, 36.0, 31.5), on(0.88, 1.2), on(1.25, 0.6));
                let e = if t < OFF {
                    go(home, low, smooth(ph(t, 0.0, OFF)))
                } else if t < STOMP {
                    // off the ground, over and down, faster all the way
                    let k = ph(t, OFF, STOMP);
                    let mut e = go(low, land, k);
                    e.1 = low.1 - 220.0 * k + (land.1 - low.1 + 220.0) * k * k;
                    e.3 = mix(low.3, land.3, out(ph(k, 0.0, 0.3)));
                    e
                } else if t < 1.08 {
                    go(land, flat, ph(t, STOMP, STOMP + 0.04))
                } else {
                    // and a jump back up
                    let k = ph(t, 1.08, 1.7);
                    let mut e = go(flat, home, smooth(k));
                    e.1 = mix(flat.1, home.1, out(k));
                    e
                };
                (out(ph(t, STOMP, 1.3)), e)
            }
            Shove::Slam => {
                let (wind, wall) = (at(116.0, 526.0, 44.0, 52.0, 31.5), at(54.0, 526.0, 22.0, 70.0, 22.0));
                let e = if t < 0.45 {
                    go(home, wind, smooth(ph(t, 0.0, 0.45)))
                } else if t < 0.62 {
                    go(wind, wall, ph(t, 0.45, 0.62).powi(2))
                } else {
                    go(wall, home, smooth(ph(t, 0.75, 1.35)))
                };
                (1.0 - ph(t, 0.62, 0.8).powi(2), e)
            }
            Shove::Lasso => {
                // they stay where they are: the rope does it all. One sharp tug and it's shut.
                (1.0 - ph(t, LASSO.2 + 0.07, LASSO.2 + 0.22).powi(2), home)
            }
            Shove::Magnet => {
                let k = ph(t, 0.42, 0.95).powi(2);
                let show = smooth(ph(t, 0.05, 0.25)) * (1.0 - smooth(ph(t, 1.1, 1.35)));
                (1.0 - k, go(home, at(84.0, 526.0, 40.0, 54.0, 31.5), show))
            }
        };
        Shoved { out: out_.clamp(0.0, 1.0), eyes: moved(rest, e.0, e.1, e.4, e.2, e.3, 0.0) }
    }
    /// The rope or the magnet, over the box; `side` is how far the side bar is out, in ordinary pixels, and `catch`
    /// is the middle of what the lasso is thrown at, where it is now.
    pub fn art(self, b: &mut Brush, t: f32, eyes: &[Eye; 2], catch: (f32, f32)) {
        let id = Transform::identity();
        match self {
            Shove::Lasso => lasso(b, t, eyes, catch),
            Shove::Magnet => {
                const WHITE: (u8, u8, u8) = (240, 241, 246);
                let show = smooth(ph(t, 0.05, 0.25)) * (1.0 - smooth(ph(t, 1.1, 1.35)));
                if show <= 0.0 {
                    return;
                }
                // level with the middle of their eyes
                let (mx, my) = (248.0, (eyes[0].y + eyes[1].y) / 2.0);
                let field = (t > 0.2 && t < 1.0).then_some(t);
                let at = Transform::from_translate(mx, my).pre_scale(show * 0.62, show * 0.62);
                // a horseshoe, its poles towards the side bar
                let mut p = PathBuilder::new();
                p.move_to(-13.0, -15.0);
                p.line_to(2.0, -15.0);
                p.cubic_to(10.3, -15.0, 17.0, -8.3, 17.0, 0.0);
                p.cubic_to(17.0, 8.3, 10.3, 15.0, 2.0, 15.0);
                p.line_to(-13.0, 15.0);
                b.stroke(p.finish(), WHITE, 1.0, 14.0, at);
                for y in [-22.0, 8.0] {
                    b.fill(pill(-24.0, y, 12.0, 14.0, 1.5), (128, 132, 146), 1.0, at);
                }
                if let Some(f) = field {
                    for j in 0..3 {
                        let k = 1.0 - (f * 1.6 + j as f32 / 3.0) % 1.0;
                        let r = 8.0 + k * 22.0;
                        for d in [-1.0f32, 1.0] {
                            let mut p = PathBuilder::new();
                            p.move_to(mx - 18.0, my + d * 9.0);
                            p.cubic_to(mx - 18.0 - r * 0.7, my + d * (9.0 + r * 0.55), mx - 18.0 - r * 1.1, my + d * r * 0.3, mx - 18.0 - r, my);
                            b.stroke(p.finish(), WHITE, (1.0 - k) * 0.7 * show, 1.8, id);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// A real throw: a wide loop swung flat overhead, the hand circling with it, sent out with the rope paying out in waves
/// behind, dropped round what it's after, and snatched tight. All in white rope.
fn lasso(b: &mut Brush, t: f32, eyes: &[Eye; 2], catch: (f32, f32)) {
    let (thrown, landed, tug) = (LASSO.0, LASSO.1, LASSO.2);
    // once it's home the loop is flicked off and whipped back in
    let reel = smooth(ph(t, tug + 0.42, tug + 0.85));
    let gone = 1.0 - ph(reel, 0.7, 1.0);
    if t <= 0.05 || gone <= 0.0 {
        return;
    }
    let id = Transform::identity();
    let mid = ((eyes[0].x + eyes[1].x) / 2.0, (eyes[0].y + eyes[1].y) / 2.0);
    // the swing: two turns a second, going leftwards (towards what it's after) as it's let go
    let swing = |t: f32| PI / 2.0 + 0.5 + TAU * 2.0 * (t - thrown);
    let held = |t: f32| (mid.0 + HAND.0 + swing(t).cos() * 11.0, mid.1 + HAND.1 + swing(t).sin() * 3.0);
    // the loop while swung: it trails the hand round, tipping and opening as it goes
    let whirl = |t: f32| {
        let (a, grow) = (swing(t) - 0.5, 0.2 + 0.8 * smooth(ph(t, 0.05, 0.55)));
        let h = held(t);
        ((h.0 + a.cos() * 54.0 * grow, h.1 + a.sin() * 5.0 * grow + 3.0), 72.0 * grow, (13.0 + 3.5 * a.sin()) * grow, 0.11 * a.cos())
    };
    let hand = if t < thrown { held(t) } else { (mid.0 + HAND.0 - 16.0 * out(ph(t, thrown, thrown + 0.15)) + 34.0 * out(ph(t, tug, tug + 0.1)), mid.1 + HAND.1 + 6.0) };
    let ((cx, cy), rx, ry, tilt, square) = if t < thrown {
        let (c, rx, ry, tilt) = whirl(t);
        (c, rx, ry, tilt, 2.0)
    } else {
        let (from, rx0, ry0, tilt0) = whirl(thrown);
        // fast away, slowing as it gets there
        let k = out(ph(t, thrown, landed));
        let cinch = out(ph(t, tug, tug + 0.06));
        let open = (PI * k).sin();
        let c = (mix(from.0, catch.0, k), mix(from.1, catch.1, k) - open * 5.0);
        (c, mix(mix(rx0, 42.0, k) + open * 8.0, 33.0, cinch), mix(mix(ry0, 19.0, k) + open * 6.0, 13.5, cinch), mix(tilt0, -0.2 * open, k), mix(2.0, 3.2, cinch))
    };
    let (cx, cy) = (mix(cx, hand.0, reel), mix(cy, hand.1, reel) + (PI * reel).sin() * 30.0);
    let (rx, ry, square) = (mix(rx, 8.0, reel), mix(ry, 6.0, reel), mix(square, 2.0, reel));
    // soft rope while it swings: the loop is never a perfect oval, but it has settled by the time it gets there
    let soft = 0.07 * (1.0 - smooth(ph(t, thrown, landed - 0.08))) * smooth(ph(t, 0.1, 0.4));
    let point = |a: f32| {
        let pow = |v: f32| v.signum() * v.abs().powf(2.0 / square);
        let swell = 1.0 + soft * (2.0 * a - t * 17.0).sin();
        let (x, y) = (rx * swell * pow(a.cos()), ry * swell * pow(a.sin()));
        (cx + x * tilt.cos() - y * tilt.sin(), cy + x * tilt.sin() + y * tilt.cos())
    };
    // the knot the rope runs through, on the side nearest the hand
    let near = ((hand.1 - cy) / ry.max(1.0)).atan2((hand.0 - cx) / rx.max(1.0));
    let knot = point(near);
    let ring: Vec<(f32, f32)> = (0..=80).map(|i| point(near + i as f32 / 80.0 * TAU)).collect();
    b.rope(line(&ring), gone, 4.0);
    // back to the hand: hanging, running out in a wave behind the throw, and dead straight and still the moment it lands
    let flying = ph(t, thrown, landed);
    let taut = smooth(ph(t, tug - 0.04, tug + 0.02)) * (1.0 - smooth(ph(t, tug + 0.42, tug + 0.5)));
    let sag = mix(if t < thrown { 5.0 } else { 5.0 * (1.0 - flying) + 22.0 * (PI * flying).sin() }, 0.0, taut);
    let wave = 12.0 * smooth(ph(t, thrown, thrown + 0.1)) * (1.0 - smooth(ph(t, thrown + 0.2, landed))) * (1.0 - taut);
    let (dx, dy) = (knot.0 - hand.0, knot.1 - hand.1);
    let len = dx.hypot(dy).max(1.0);
    let lead: Vec<(f32, f32)> = (0..=40).map(|i| {
        let s = i as f32 / 40.0;
        let off = (PI * s).sin() * wave * (TAU * (1.6 * s - 4.0 * t)).sin();
        (hand.0 + dx * s - dy / len * off, hand.1 + dy * s + dx / len * off + sag * 4.0 * s * (1.0 - s))
    }).collect();
    b.rope(line(&lead), gone, 4.0);
    b.fill(ellipse(knot.0, knot.1, 5.0, 5.0), (240, 241, 246), gone, id);
    // the rest of it, coiled, held beside them
    let coil = (mid.0 - 76.0, mid.1 + 8.0);
    let mut p = PathBuilder::new();
    p.move_to(hand.0, hand.1);
    p.quad_to(coil.0 - 2.0, hand.1 + 2.0, coil.0, coil.1 - 13.0);
    b.rope(p.finish(), gone, 3.0);
    for (dx, rx, ry) in [(-2.5f32, 9.0, 13.0), (0.0, 10.0, 12.0), (2.5, 9.0, 13.0)] {
        b.stroke(ellipse(coil.0 + dx, coil.1, rx, ry), (240, 241, 246), gone, 2.0, id);
    }
}
