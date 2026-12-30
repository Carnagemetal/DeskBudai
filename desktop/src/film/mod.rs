//! Chat Box Animations of a bigger kind: little films in pixel art that play in the open chat box, with its words in them. One
//! for clearing the chat, after a reply, while it thinks, when a chat is opened, and for each kind of announcement.
//!
//! Any number of Companions can share the box: the one that's spoken to does the story and the others join in. stage.rs: what
//! the films draw on, laid over the real box whatever its size. play.rs: which one plays, how long it waits, and its end. The
//! rest: the films. A new one only has to be in `ALL` and in the app page's list.

use crate::grp::update::pen::C;
use crate::grp::update::theme::{EYES, Notes, Pair};
use crate::grp::update::theme::kit::*;
use stage::G;

mod bits;
pub mod nonet;
mod rec;
pub mod live;
pub mod play;
pub mod stage;
#[cfg(test)]
mod tests;

/// The box as the films were drawn: this big, with the messages from `TOP` to `FOOT`. A square of the pixel art is `CP`, and
/// a whole picture of them `SW` by `SH` (the messages from square 44 to 189). In a group a shelf `GH` tall is above nought.
pub const CW: f64 = 448.0;
pub const CH: f64 = 600.0;
pub const TOP: f64 = 124.0;
pub const FOOT: f64 = 530.0;
pub const CP: f64 = 2.8;
pub const SW: i32 = 160;
pub const SH: i32 = 215;
pub const SHELF: i32 = 36;
pub const PAPER: C = 0x17181D;
pub const PURPLE: C = 0x5438D9;
pub const LILAC: C = 0xB9A3FF;
pub const AMBER: C = 0xFFAE21;

/// So many others take part at most; the rest watch.
pub const MOST: usize = 5;

/// What a film is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum When {
    Clear,
    Reply,
    Think,
    /// a new chat, and an old one that's opened again
    New,
    Old,
    // ---- announcements
    House,
    Urgent,
    Event,
    Timer,
    Reminder,
    Weather,
    Party,
    Allow,
    Briefing,
    Break,
    Offline,
    Done,
    Limit,
    Door,
    Failed,
    Bedtime,
    Battery,
    Checks,
    /// a focus session starting, and one of its stretches of work ending
    Focus,
    FocusDone,
    Deadline,
    NewBot,
    Backup,
    Security,
    Routine,
    Internet,
    /// the internet has gone (its own settings say which one: No Internet, not the lists of these)
    Nonet,
}
impl When {
    /// The words it goes by between the app and the Companion.
    const NEWS: [(&'static str, When); 26] = [("house", When::House), ("urgent", When::Urgent), ("event", When::Event), ("timer", When::Timer), ("reminder", When::Reminder), ("weather", When::Weather), ("party", When::Party), ("allow", When::Allow), ("briefing", When::Briefing), ("break", When::Break), ("offline", When::Offline), ("done", When::Done), ("limit", When::Limit), ("door", When::Door), ("failed", When::Failed), ("bedtime", When::Bedtime), ("battery", When::Battery), ("checks", When::Checks), ("focus", When::Focus), ("focusdone", When::FocusDone), ("deadline", When::Deadline), ("newbot", When::NewBot), ("backup", When::Backup), ("security", When::Security), ("routine", When::Routine), ("internet", When::Internet)];
    pub fn news(name: &str) -> Option<When> {
        Self::NEWS.iter().find(|n| n.0 == name).map(|n| n.1)
    }
    /// What it goes by in the settings (`acts::PARTS`).
    pub fn part(self) -> &'static str {
        match self {
            When::Clear => "clear",
            When::Reply => "reply",
            When::Think => "think",
            When::New => "new",
            When::Old => "old",
            When::Nonet => "nonet",
            n => Self::NEWS.iter().find(|k| k.1 == n).map_or("", |k| k.0),
        }
    }
    pub fn is_news(self) -> bool {
        Self::NEWS.iter().any(|n| n.1 == self)
    }
    /// The old words go for good.
    pub fn clears(self) -> bool {
        matches!(self, When::Clear | When::New)
    }
}

/// Where a pair of eyes is (its middle, in the box's units) and how big.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub s: f64,
}
/// Whose eyes they are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Whose {
    Lead,
    /// one of the others, by its place among them
    Mate(usize),
    /// nobody's: in the scene's own colour
    Extra(C),
}
pub type Art<'a> = Box<dyn Fn(&mut Px) + 'a>;
/// Someone in the scene. `under` and `over` are 160 by 160 squares with the eyes' middle at (80, 80), at the eyes' own size: a
/// face or clothes behind them, a hat in front.
pub struct Actor<'a> {
    pub x: f64,
    pub y: f64,
    pub s: f64,
    pub e: Pair,
    pub who: Whose,
    pub under: Option<Art<'a>>,
    pub over: Option<Art<'a>>,
    /// who's in front: the higher, the nearer (as low down as they are, if nothing is said)
    pub z: Option<f64>,
}
impl<'a> Actor<'a> {
    pub fn at(p: Spot, e: Pair, who: Whose) -> Actor<'a> {
        Actor { x: p.x, y: p.y, s: p.s, e, who, under: None, over: None, z: None }
    }
    /// A thing that's only drawn, with no eyes.
    pub fn prop(p: Spot, under: Art<'a>) -> Actor<'a> {
        Actor { under: Some(under), ..Actor::at(p, Pair { none: true, ..EYES }, Whose::Extra(0)) }
    }
    pub fn put(&mut self, p: Spot) {
        (self.x, self.y, self.s) = (p.x, p.y, p.s);
    }
}

/// What it's about: an announcement's words and buttons, or the answer that has just come.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Said {
    pub head: String,
    /// the words; what's after a new line is smaller news, and paler
    pub text: String,
    pub btn: Vec<String>,
    pub alert: bool,
}
impl Said {
    pub fn new(head: &str, text: &str, btn: &[&str], alert: bool) -> Said {
        Said { head: head.into(), text: text.into(), btn: btn.iter().map(|b| b.to_string()).collect(), alert }
    }
}

/// What a scene has to know, besides how far it is.
#[derive(Clone, Debug)]
pub struct Cx {
    /// a clock that never stops, for whatever moves all the time (the story waits now and then)
    pub c: f64,
    /// where the one that leads rests, and the others that take part (0 to 5 of them)
    pub home: Spot,
    pub seats: Vec<Spot>,
    /// several share the box; how much taller that makes it
    pub team: bool,
    pub said: Said,
    /// the button that has been pressed (which one, from nought)
    pub pressed: Option<usize>,
}
impl Cx {
    /// How many others.
    pub fn others(&self) -> usize {
        self.seats.len()
    }
    pub fn gh(&self) -> f64 {
        if self.team { 99.0 } else { 0.0 }
    }
    /// The button that's held down between these two moments.
    pub fn press(&self, t: f64, from: f64, to: f64) -> Option<usize> {
        self.pressed.filter(|_| t > from && t < to)
    }
    /// The leader on its way from its corner (k 0) to a place in the chat (1), and how high the way there arches.
    pub fn go(&self, k: f64, x: f64, y: f64, s: f64, arc: f64) -> Spot {
        self.way(self.home, k, x, y, s, arc)
    }
    /// The same for one of the others.
    pub fn go_mate(&self, i: usize, k: f64, x: f64, y: f64, s: f64, arc: f64) -> Spot {
        self.way(self.seats[i], k, x, y, s, arc)
    }
    fn way(&self, h: Spot, k: f64, x: f64, y: f64, s: f64, arc: f64) -> Spot {
        Spot { x: mix(h.x, x, k), y: mix(h.y, y, k) - arc * (PI * cl(k)).sin(), s: mix(h.s, s, k) }
    }
}

/// The four messages as the films have them: how far down each is, and how tall. What's really in the box is moved there first
/// (unless `Scene::tidy` is off).
pub struct Msg {
    pub y: f64,
    pub h: f64,
}
pub const CHAT: [Msg; 4] = [Msg { y: 134.0, h: 50.0 }, Msg { y: 190.0, h: 80.0 }, Msg { y: 280.0, h: 50.0 }, Msg { y: 336.0, h: 80.0 }];

/// The three pictures of a moment: behind the words, over them (and over the header and the field) but under the eyes, and in
/// front of everything.
pub struct Layers {
    pub b: Px,
    pub m: Px,
    pub f: Px,
}
type Draw = fn(f64, &Cx, &mut G);
pub struct Scene {
    /// what it was called when it was drawn, and what it's called now
    pub id: &'static str,
    pub name: &'static str,
    pub when: When,
    pub len: fn(&Cx) -> f64,
    /// where it can wait as long as it has to: it goes to and fro between these two moments. For an answer that isn't there
    /// yet, or a button nobody has pressed
    pub wait: Option<(f64, f64)>,
    /// from when the words can be read
    pub read: f64,
    /// the words in the box go to their places in `CHAT` first, and back at the end
    pub tidy: bool,
    /// `words` may go up over the header too (behind its writing), not only where the messages are
    pub free: bool,
    pub sounds: fn(&Cx) -> Notes,
    /// what's in it when it's only being shown
    pub sample: fn() -> Said,
    pub paint: fn(f64, &Cx, &mut Layers),
    pub words: Draw,
    pub actor: for<'a> fn(f64, &'a Cx) -> Actor<'a>,
    /// more eyes that belong to the scene
    pub extras: Option<for<'a> fn(f64, &'a Cx) -> Vec<Actor<'a>>>,
    /// the others, as they sit there: they're dressed, moved, and so on
    pub team: Option<for<'a> fn(f64, &'a Cx, &mut Vec<Actor<'a>>)>,
    /// over the words but under the eyes; over the others; over everything but `Layers::f`
    pub mid: Option<Draw>,
    pub over_team: Option<Draw>,
    pub top: Option<Draw>,
    /// how much of the header's words and the field is seen
    pub hud: fn(f64) -> f64,
    pub shake: fn(f64) -> f64,
    /// the same, for what only shakes if a button was pressed
    pub jolt: Option<fn(f64, &Cx) -> f64>,
    /// behind and in front of the shelf, 160 by 36 squares
    pub shelf: Option<fn(f64, &Cx, &mut Px)>,
    pub shelf_front: Option<fn(f64, &Cx, &mut Px)>,
}
/// What most of them are like.
pub const USUAL: Scene = Scene {
    id: "",
    name: "",
    when: When::Clear,
    len: |_| 8.0,
    wait: None,
    read: 0.0,
    tidy: true,
    free: false,
    sounds: |_| vec![],
    sample: || Said::new("", "Yes. A bright one, away from draughts.", &[], false),
    paint: |_, _, _| {},
    words: |_, _, g| g.all(),
    actor: |_, cx| Actor::at(cx.home, EYES, Whose::Lead),
    extras: None,
    team: None,
    mid: None,
    over_team: None,
    top: None,
    hud: |_| 1.0,
    shake: |_| 0.0,
    jolt: None,
    shelf: None,
    shelf_front: None,
};

mod t01;
mod t02;
mod t03;
mod t04;
mod t05;
mod t06;
mod t07;
mod t08;
mod t09;
mod t10;
mod t11;
mod t12;
mod t13;
mod t14;
mod t15;
mod t16;
mod t17;
mod t18;
mod t19;
mod t20;
mod t21;
mod a01;
mod a01b;
mod a01c;
mod a01d;
mod a02;
mod a02b;
mod a02c;
mod a02d;
mod a03;
mod a03b;
mod a03c;
mod a03d;
mod a04;
mod a04b;
mod a04c;
mod a04d;
mod a05;
mod a05b;
mod a05c;
mod a05d;
mod a06;
mod a06b;
mod a06c;
mod a06d;
mod a07;
mod a07b;
mod a07c;
mod a07d;
mod a08;
mod a08b;
mod a08c;
mod a08d;
mod a09;
mod a09b;
mod a09c;
mod a09d;
mod a10;
mod a10b;
mod a10c;
mod a10d;
mod a11;
mod a11b;
mod a11c;
mod a11d;
mod a12;
mod a12b;
mod a12c;
mod a12d;
mod a13;
mod a13b;
mod a13c;
mod a13d;
mod a14;
mod a14b;
mod a14c;
mod a14d;
mod a15;
mod a15b;
mod a15c;
mod a15d;
mod a16;
mod a16b;
mod a16c;
mod a16d;

/// All of them. They go by `Scene::id`, in what's saved too, so one can be taken out or put in anywhere. The app page has the same
/// list (`FILMS` in chatfilms.js).
pub const ALL: &[Scene] = &[
    t01::SCENE, t02::SCENE, t03::SCENE, t04::SCENE, t05::SCENE, t06::SCENE, t07::SCENE, t08::SCENE, t09::SCENE, t10::SCENE, t11::SCENE,
    t12::SCENE, t13::SCENE, t14::SCENE, t15::SCENE, t16::SCENE, t17::SCENE, t18::SCENE, t19::SCENE, t20::SCENE, t21::SCENE,
    a01::SCENE, a01b::SCENE, a01c::SCENE, a01d::SCENE,
    a02::SCENE, a02b::SCENE, a02c::SCENE, a02d::SCENE,
    a03::SCENE, a03b::SCENE, a03c::SCENE, a03d::SCENE,
    a04::SCENE, a04b::SCENE, a04c::SCENE, a04d::SCENE,
    a05::SCENE, a05b::SCENE, a05c::SCENE, a05d::SCENE,
    a06::SCENE, a06b::SCENE, a06c::SCENE, a06d::SCENE,
    a07::SCENE, a07b::SCENE, a07c::SCENE, a07d::SCENE,
    a08::SCENE, a08b::SCENE, a08c::SCENE, a08d::SCENE,
    a09::SCENE, a09b::SCENE, a09c::SCENE, a09d::SCENE,
    a10::SCENE, a10b::SCENE, a10c::SCENE, a10d::SCENE,
    a11::SCENE, a11b::SCENE, a11c::SCENE, a11d::SCENE,
    a12::SCENE, a12b::SCENE, a12c::SCENE, a12d::SCENE,
    a13::SCENE, a13b::SCENE, a13c::SCENE, a13d::SCENE,
    a14::SCENE, a14b::SCENE, a14c::SCENE, a14d::SCENE,
    a15::SCENE, a15b::SCENE, a15c::SCENE, a15d::SCENE,
    a16::SCENE, a16b::SCENE, a16c::SCENE, a16d::SCENE,
    rec::N1, rec::N1B, rec::N1C, rec::N1D,
    rec::N2, rec::N2B, rec::N2C, rec::N2D,
    rec::N3, rec::N3B, rec::N3C, rec::N3D,
    rec::N4, rec::N4B, rec::N4C, rec::N4D,
    rec::N5, rec::N5B, rec::N5C, rec::N5D,
    rec::N6, rec::N6B, rec::N6C, rec::N6D,
    rec::N7, rec::N7B, rec::N7C, rec::N7D,
    rec::N8, rec::N8B, rec::N8C, rec::N8D,
    rec::N9, rec::N9B, rec::N9C, rec::N9D,
    rec::N10, rec::N10B, rec::N10C, rec::N10D,
    nonet::D1, nonet::D2, nonet::D3, nonet::D4, nonet::D5,
];

// ------------------------------------------------------------------------ the others, at rest ---

/// One of the others in its seat: it watches the leader, is pleased when that is, and blinks in its own time.
pub fn mate<'a>(i: usize, t: f64, cx: &'a Cx, s: &Scene) -> Actor<'a> {
    let n = cx.others();
    let a = (s.actor)((t - 0.07 * (n - i) as f64).max(0.0), cx);
    let (h, seat) = (cx.home, cx.seats[i]);
    let far = cl(((a.x - h.x).hypot(a.y - h.y) - 4.0) / 60.0);
    let mut e = EYES;
    e.x += 20.0 * ((a.x - seat.x) / 160.0).tanh() * far;
    e.y += 20.0 * ((a.y - seat.y) / 160.0).tanh() * far;
    e.joy = a.e.joy * 0.999;
    e.y -= e.joy * 3.0;
    e.blink(t, 1.1 + i as f64 * 0.43);
    e.blink(t, 4.6 + i as f64 * 0.31);
    Actor::at(seat, e, Whose::Mate(i))
}
/// All the others at `t`. In an announcement their long trips are eased out over a wider stretch of time, so that nobody shoots
/// across the box; small moves are left alone.
pub fn mates<'a>(t: f64, cx: &'a Cx, s: &Scene) -> Vec<Actor<'a>> {
    let at = |u: f64| {
        let mut l: Vec<Actor<'a>> = (0..cx.others()).map(|i| mate(i, u, cx, s)).collect();
        if let Some(f) = s.team {
            f(u, cx, &mut l);
        }
        l
    };
    let mut l = at(t);
    if !s.when.is_news() || s.team.is_none() {
        return l;
    }
    const W: [f64; 9] = [-0.24, -0.18, -0.12, -0.06, 0.0, 0.06, 0.12, 0.18, 0.24];
    let len = (s.len)(cx);
    let near: Vec<Vec<(Whose, Spot)>> = W.iter().map(|d| at((t + d).clamp(0.0, len)).iter().map(|a| (a.who, Spot { x: a.x, y: a.y, s: a.s })).collect()).collect();
    for a in l.iter_mut().filter(|a| matches!(a.who, Whose::Mate(_))) {
        let own = Spot { x: a.x, y: a.y, s: a.s };
        let p: Vec<Spot> = near.iter().map(|l| l.iter().find(|b| b.0 == a.who).map_or(own, |b| b.1)).collect();
        let w = ease(((p[8].x - p[0].x).hypot(p[8].y - p[0].y) - 50.0) / 110.0);
        if w <= 0.0 {
            continue;
        }
        let (mut sum, mut m) = (0.0, Spot { x: 0.0, y: 0.0, s: 0.0 });
        for (b, d) in p.iter().zip(W) {
            let g = (-(d / 0.15f64).powi(2)).exp();
            sum += g;
            (m.x, m.y, m.s) = (m.x + b.x * g, m.y + b.y * g, m.s + b.s * g);
        }
        (a.x, a.y, a.s) = (mix(a.x, m.x / sum, w), mix(a.y, m.y / sum, w), mix(a.s, m.s / sum, w));
    }
    l
}

/// The one called this.
pub fn find(id: &str) -> Option<&'static Scene> {
    ALL.iter().find(|s| s.id == id)
}

/// What's heard in a film from `from` to `to` (s), 16 kHz, played this fast, with so many others and this button pressed.
pub fn sound(id: &str, others: Option<usize>, (from, to): (f64, f64), speed: f64, pressed: Option<usize>) -> Vec<i16> {
    let Some(s) = find(id) else { return vec![] };
    let seat = Spot { x: 362.0, y: 0.0, s: 0.4 };
    let cx = Cx { c: 0.0, home: seat, seats: vec![seat; others.unwrap_or(0).min(MOST)], team: others.is_some(), said: (s.sample)(), pressed };
    let ms = |t: f64| ((t - from * 1000.0) / speed.max(0.1)).round() as i32;
    let l: Vec<_> = (s.sounds)(&cx).into_iter().filter(|b| b.0 >= from * 1000.0 && b.0 < to * 1000.0).collect();
    let long = l.iter().map(|b| ms(b.0) + b.3 as i32).max().unwrap_or(0).clamp(0, 60_000) as usize;
    let mut out = vec![0; long * 16];
    for (t, a, b, len, loud, what) in l {
        crate::face::fanfare::other(ms(t), a as f32, b as f32, len as i32, loud as f32, what as u8, &mut out);
    }
    out
}
