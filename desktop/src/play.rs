//! The companion being itself when nothing's going on: now and then its eyes follow the mouse pointer for a
//! few seconds, and every few minutes it plays. Only while someone is using the PC, and never while it's
//! being talked to. Works out offsets for the eyes (face::Nudge) and anything extra to draw.

use crate::bubble::paint;
use crate::face::{Mood, Nudge};
use crate::model::Idle;
use std::f32::consts::{PI, TAU};
use tiny_skia::{FillRule, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Game {
    /// a ball bounces past
    Ball,
    /// hides below the edge, peeps, and pops up
    Peek,
    /// hops from eye to eye with a few notes
    Dance,
    /// chases a firefly round and round until it's dizzy
    Firefly,
    /// the eyes swap places and wink
    Swap,
    /// knocks on the side, shaking the window
    Knock,
    /// runs at the side so hard that the window falls over, then heaves it back up
    Topple,
}
pub const GAMES: [Game; 7] = [Game::Ball, Game::Peek, Game::Dance, Game::Firefly, Game::Swap, Game::Knock, Game::Topple];

/// How far the window itself is from where it stands: its middle, in window widths, and turned (radians, clockwise).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Tip {
    pub x: f32,
    pub y: f32,
    pub turn: f32,
}
impl Tip {
    /// Tipped by `turn` on its bottom corner, the right one or the left one.
    fn on_corner(turn: f32) -> Tip {
        let (s, c) = turn.sin_cos();
        let px = if turn >= 0.0 { -0.5 } else { 0.5 };
        let (x, y) = (px * c + 0.5 * s, px * s - 0.5 * c);
        Tip { x: x - px, y: y + 0.5, turn }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Extra {
    Ball { x: f32, y: f32, flat: f32 },
    /// the firefly, with where the end of its trail is, and how bright
    Glow { x: f32, y: f32, tail: (f32, f32), a: f32 },
    Note { x: f32, y: f32, a: f32 },
}

#[derive(Default)]
pub struct Play {
    /// where it's looking, -1..1 each way, eased
    gaze: (f32, f32),
    follow: Option<u64>,
    next_follow: u64,
    game: Option<(Game, u64)>,
    next_game: u64,
    last: usize,
    pub extras: Vec<Extra>,
    /// the window, while it's shaken or tipped over
    pub tip: Option<Tip>,
    /// words are being typed: how far along the field the next letter goes (0..1), and ms since the last one
    pub reading: Option<(f32, u64)>,
    /// room for it to fall over to the left and to the right
    pub space: (bool, bool),
    /// which side it's going for: 1 right, -1 left
    side: f32,
    seen: (i32, i32),
    moved: u64,
    was: u64,
    rng: u32,
    said: usize,
    /// how often it plays, and which games
    idle: Idle,
}

/// 0 before `a`, 1 after `b`, smooth between.
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Up to 1 a little too far and back, like something springy.
fn pop(t: f32) -> f32 {
    if t <= 0.0 { 0.0 } else { 1.0 - (-6.0 * t).exp() * (t * 11.0).cos() }
}

/// When the firefly shoots off.
pub const FLY_OFF: f32 = 4.4;
/// Where the firefly is, in the bot's screen's pixels: in from the side it isn't going to, round and round, faster and
/// faster, and off out of the window. `side`: 1 leaves up to the right, -1 up to the left.
pub fn firefly(t: f32, side: f32) -> (f32, f32) {
    // it goes round as far as brings it to the place it shoots off from
    let whole = 5.0 * TAU + 140f32.to_radians() - 20f32.to_radians();
    let round = |t: f32| {
        let k = (t / FLY_OFF).clamp(0.0, 1.0);
        // slowly at first; the last bit fastest of all
        let a = 20f32.to_radians() + whole * (0.12 * k + 0.88 * k.powf(2.6));
        // drifting in from outside, bobbing
        let r = 1.0 + 0.95 * (1.0 - ramp(t, 0.0, 1.5)) + 0.07 * (t * 5.0).sin() * (1.0 - ramp(t, 1.0, 2.2));
        (a.cos() * r * 196.0, a.sin() * r * 190.0)
    };
    let (x, y) = if t <= FLY_OFF {
        round(t)
    } else {
        // straight on the way it was going, faster still
        let (a, b) = (round(FLY_OFF - 0.004), round(FLY_OFF));
        let d = t - FLY_OFF;
        let go = d + 1.2 * d * d;
        (b.0 + (b.0 - a.0) / 0.004 * go, b.1 + (b.1 - a.1) / 0.004 * go)
    };
    // the sum above goes off to the left
    (240.0 - x * side, 240.0 + y)
}

impl Play {
    fn rand(&mut self, n: u32) -> u64 {
        self.rng = (self.rng | 1).wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.rng >> 8) % n.max(1)) as u64
    }
    /// Something is moving that wants every frame: a game, or reading along.
    pub fn playing(&self) -> bool {
        self.game.is_some() || self.follow.is_some() || self.tip.is_some() || self.reading.is_some()
    }
    pub fn start(&mut self, g: Game, now: u64) {
        (self.game, self.follow, self.said) = (Some((g, now)), None, 0);
        self.side = match (g, self.space) {
            (Game::Topple, (true, false)) => -1.0,
            (Game::Topple, (false, true)) => 1.0,
            _ => if self.rand(2) == 0 { 1.0 } else { -1.0 },
        };
    }
    #[cfg(test)]
    pub fn to_the_left(&self) -> bool {
        self.side < 0.0
    }
    pub fn follow(&mut self, now: u64, ms: u64) {
        self.follow = Some(now + ms);
    }
    /// A switch in the app was changed: do it straight away to show it, or stop.
    pub fn switched(&mut self, follow: Option<bool>, playful: Option<bool>) {
        match follow {
            Some(true) => self.next_follow = 1,
            Some(false) => self.follow = None,
            None => {}
        }
        match playful {
            Some(true) => self.next_game = 1,
            Some(false) => self.game = None,
            None => {}
        }
    }
    /// How often it plays, and which games: as chosen in the app.
    pub fn set_idle(&mut self, idle: Idle, now: u64) {
        if idle != self.idle {
            self.idle = idle;
            self.next_game = self.next_game.min(now + idle.play_every as u64 * 48_000); // (it was waiting for the old time)
        }
    }
    /// One of the games that are on and that there's room for, and not the one it did last if there's another.
    fn pick(&mut self) -> Option<usize> {
        let ok = |i: &usize| self.idle.is_on(Idle::GAMES + *i as u32) && (GAMES[*i] != Game::Topple || self.space != (false, false));
        let mut l: Vec<usize> = (0..GAMES.len()).filter(ok).collect();
        if l.len() > 1 {
            l.retain(|i| *i != self.last);
        }
        let k = self.rand(l.len() as u32) as usize;
        l.get(k).copied()
    }
    pub fn stop(&mut self) {
        (self.game, self.follow) = (None, None);
        self.extras.clear();
    }
    /// One step. `at` is the pointer from the middle of the window, in window widths; `free` that nothing else
    /// is going on, `room` that there's space to play. Gives the eyes' offsets and a mood to put on, for so long.
    pub fn tick(&mut self, now: u64, at: Option<(f32, f32)>, seed: (i32, i32), free: bool, room: bool, on: (bool, bool)) -> (Option<Nudge>, Option<(Mood, u64)>) {
        let dt = now.saturating_sub(self.was).min(100) as f32 / 1000.0;
        self.was = now;
        if seed != self.seen {
            (self.seen, self.moved) = (seed, now);
            self.rng ^= (seed.0 as u32) << 16 ^ seed.1 as u32 ^ now as u32;
        }
        let here = now.saturating_sub(self.moved) < 60_000;
        if self.next_game == 0 {
            self.next_follow = now + 8_000;
            self.next_game = now + 60_000 + self.rand(60_000);
        }
        if !free {
            self.stop();
            // it doesn't start the moment it's left alone again (1 is a switch just turned on: that shows straight away)
            if self.next_game > 1 {
                self.next_game = self.next_game.max(now + 20_000);
            }
            if self.next_follow > 1 {
                self.next_follow = self.next_follow.max(now + 8_000);
            }
        } else if self.game.is_none() && here {
            if on.1 && room && now >= self.next_game {
                if let Some(i) = self.pick() {
                    self.last = i;
                    self.start(GAMES[i], now);
                }
                // 4 to 7 minutes when it's about every 5
                let every = self.idle.play_every;
                self.next_game = now + every as u64 * 48_000 + self.rand(every * 36_000);
            } else if on.0 && self.follow.is_none() && now >= self.next_follow {
                let ms = 4_000 + self.rand(4_000);
                self.follow(now, ms);
                self.next_follow = now + ms + 25_000 + self.rand(25_000);
            }
        }
        if self.follow.is_some_and(|t| now >= t) {
            self.follow = None;
        }
        self.extras.clear();
        let mut n = Nudge { size: [(100, 100); 2], ..Default::default() };
        let mut mood = None;
        let mut want = None;
        let read = self.reading;
        let mut tip = None;
        if let Some((g, t0)) = self.game {
            let t = now.saturating_sub(t0) as f32 / 1000.0 * self.idle.pace as f32 / 100.0;
            let mut moods: Vec<(f32, Mood, u64)> = vec![];
            let end = match g {
                Game::Ball => {
                    // four bounces across, a hop as it passes underneath, then a grin
                    let hop = 0.95;
                    let x = -50.0 + t * 580.0 / (4.0 * hop);
                    let b = (t / hop).fract();
                    let y = 432.0 - 4.0 * b * (1.0 - b) * 300.0;
                    let near = b.min(1.0 - b);
                    let flat = if near < 0.06 { 1.0 - near / 0.06 } else { 0.0 };
                    if x < 540.0 {
                        self.extras.push(Extra::Ball { x, y, flat });
                        want = Some(((x - 240.0) / 200.0, (y - 240.0) / 200.0));
                    }
                    moods.push((4.0, Mood::Laugh, 1200));
                    5.4
                }
                Game::Peek => {
                    let down = ramp(t, 0.0, 0.45) * 380.0;
                    // one eye comes up to look about, goes back, then both jump out
                    let peep = ramp(t, 1.0, 1.4) - ramp(t, 2.3, 2.6);
                    let out = pop(t - 3.1);
                    n.y = [((down - peep * 200.0) * (1.0 - out)) as i32, (down * (1.0 - out)) as i32];
                    let side = ramp(t, 1.45, 1.7) - 2.0 * ramp(t, 1.85, 2.1) + ramp(t, 2.3, 2.6);
                    n.x = [(side * 26.0) as i32, (side * 26.0) as i32];
                    moods.push((3.05, Mood::Wow, 500));
                    moods.push((3.7, Mood::Happy, 1500));
                    want = Some((0.0, 0.0));
                    5.2
                }
                Game::Dance => {
                    let on = ramp(t, 0.0, 0.3) - ramp(t, 4.3, 4.6);
                    let b = t * PI / 0.46;
                    let (l, r) = (b.sin().max(0.0), (-b.sin()).max(0.0));
                    n.y = [(-l * 62.0 * on) as i32, (-r * 62.0 * on) as i32];
                    let sway = (b / 2.0).sin() * 34.0 * on;
                    n.x = [sway as i32, sway as i32];
                    n.tilt = [(b.cos() * 13.0 * on) as i32; 2];
                    let sq = |up: f32| ((100.0 + (0.12 - up * 0.2).max(-0.08) * 100.0 * on) as i32, (100.0 - (0.14 - up * 0.26) * 100.0 * on) as i32);
                    n.size = [sq(l), sq(r)];
                    for i in 0..4 {
                        let k = (t - 0.4 - i as f32 * 0.95) / 1.5;
                        if (0.0..1.0).contains(&k) {
                            let side = if i % 2 == 0 { 78.0 } else { 402.0 };
                            self.extras.push(Extra::Note { x: side + (k * 7.0).sin() * 14.0, y: 190.0 - k * 120.0, a: (k * 6.0).min(1.0) * ((1.0 - k) * 3.0).min(1.0) });
                        }
                    }
                    moods.push((0.0, Mood::Happy, 4300));
                    want = Some((0.0, 0.0));
                    4.8
                }
                Game::Firefly => {
                    let to = firefly(t, self.side);
                    let was = firefly((t - 0.07).max(0.0), self.side);
                    if t < FLY_OFF + 0.6 {
                        let a = 1.0 - ramp(t, FLY_OFF + 0.3, FLY_OFF + 0.6);
                        self.extras.push(Extra::Glow { x: to.0, y: to.1, tail: was, a });
                    }
                    // they notice it and follow it round; when it's off they can't stop, and go on rolling, slower and
                    // slower, as everything starts to spin
                    let d = t - FLY_OFF;
                    let see = ramp(t, 0.25, 1.1) * (1.0 - ramp(d, 0.0, 0.4));
                    want = Some(if d < 0.0 {
                        ((to.0 - 240.0) / 196.0 * see, (to.1 - 240.0) / 190.0 * see)
                    } else {
                        let a = 140f32.to_radians() + 18.0 * 0.6 * (1.0 - (-d / 0.6).exp());
                        let r = 1.0 - ramp(d, 0.15, 1.9);
                        (-a.cos() * r * self.side, a.sin() * r)
                    });
                    n.size = [(100, 100 + (6.0 * see) as i32); 2];
                    moods.push((FLY_OFF + 0.12, Mood::Dizzy, 2300));
                    moods.push((FLY_OFF + 3.4, Mood::Laugh, 900));
                    FLY_OFF + 4.4
                }
                Game::Swap => {
                    n.turn = (1024.0 * (ramp(t, 0.15, 0.95) * 0.5 + ramp(t, 1.25, 1.9) * 0.5)) as i32;
                    if t >= 1.9 {
                        n.turn = 0;
                    }
                    let puff = (ramp(t, 0.15, 0.55) - ramp(t, 0.55, 0.95) + ramp(t, 1.25, 1.55) - ramp(t, 1.55, 1.9)) * 14.0;
                    n.size = [(100 - puff as i32, 100 - puff as i32); 2];
                    moods.push((1.95, Mood::Wink, 900));
                    want = Some((0.0, 0.0));
                    3.1
                }
                Game::Knock => {
                    let s = self.side;
                    // knock knock knock ... knock knock!
                    const HITS: [(f32, f32); 5] = [(0.75, 0.7), (1.13, 0.7), (1.51, 0.8), (2.45, 1.0), (2.8, 1.25)];
                    let near = ramp(t, 0.1, 0.5) - ramp(t, 3.3, 3.7);
                    let (mut out, mut hit) = (0.0f32, 0.0f32);
                    let mut shake = 0.0;
                    for (at, hard) in HITS {
                        let d = t - at;
                        if d > -0.17 && d <= 0.0 {
                            out = out.max(((d + 0.17) / 0.17).powi(2));
                        } else if d > 0.0 {
                            out = out.max(1.0 - ramp(d, 0.03, 0.22));
                            hit = hit.max((-d * 16.0).exp());
                            // the window rattles from side to side, less and less
                            shake += hard * (-d * 8.5).exp() * (d * TAU * 8.0).cos();
                        }
                    }
                    let x = s * near * (24.0 + 54.0 * out);
                    n.x = [x as i32; 2];
                    n.tilt = [(s * near * (8.0 + 10.0 * out)) as i32; 2];
                    n.size = [((100.0 - 16.0 * hit) as i32, (100.0 + 9.0 * hit) as i32); 2];
                    let rock = shake * s;
                    if t > 0.7 && rock.abs() > 0.004 {
                        let r = Tip::on_corner(rock * 0.062);
                        tip = Some(Tip { x: r.x + rock * 0.034, ..r });
                    }
                    // was anyone listening?
                    moods.push((3.25, Mood::Curious, 1100));
                    moods.push((4.4, Mood::Happy, 1100));
                    want = Some((0.0, 0.0));
                    5.6
                }
                Game::Topple => {
                    let s = self.side;
                    let quarter = PI / 2.0;
                    let (hit, land, up, stood) = (1.5, 2.4, 6.15, 7.1);
                    // over to the far side, a wind-up, then a run at this one; it stays against that wall as it
                    // falls and lies there, and slides back as the window comes up again
                    let run = ((t - 1.2) / (hit - 1.2)).clamp(0.0, 1.0).powi(2);
                    let back = ramp(t, up + 0.15, stood);
                    let away = ramp(t, 0.0, 0.7) * (1.0 + 0.07 * (t * 60.0).sin() * ramp(t, 0.75, 0.95));
                    let mut x = -84.0 * away * (1.0 - run) + 79.0 * run;
                    // lying down it picks itself up off the wall, and heaves at the end that has to go down
                    x -= 40.0 * ramp(t, 4.1, 4.5);
                    x *= 1.0 - back;
                    let turn;
                    let mut heave = 0.0f32;
                    let thump = |at: f32| if t > at { (-(t - at) * 11.0).exp() } else { 0.0 };
                    if t < hit {
                        // its weight leans the window over a little
                        turn = -0.045 * ramp(t, 0.2, 0.7) * (1.0 - run);
                    } else if t < land {
                        let k = (t - hit) / (land - hit);
                        turn = quarter * (0.2 * k + 0.8 * k.powi(3));
                    } else if t < up {
                        let d = t - land;
                        let hop = |a: f32, len: f32, high: f32| if d > a && d < a + len { ((d - a) / len * PI).sin() * high } else { 0.0 };
                        let mut lying = quarter - hop(0.0, 0.3, 0.16) - hop(0.3, 0.18, 0.05);
                        // two tries that aren't enough
                        for (at, high) in [(4.75, 0.2), (5.45, 0.42)] {
                            let d = t - at;
                            let push = if d < 0.0 { ramp(d, -0.2, 0.0) } else { 1.0 - ramp(d, 0.22, 0.45) };
                            heave = heave.max(push);
                            lying -= high * (ramp(d, 0.0, 0.24) - ramp(d, 0.26, 0.5));
                        }
                        heave = heave.max(ramp(t, up - 0.2, up));
                        turn = lying;
                    } else if t < stood {
                        // and up it goes: slowly to the top, then down on its base
                        let k = (t - up) / (stood - up);
                        turn = quarter * (1.0 - k * (0.55 + 0.45 * k * k));
                        heave = 1.0 - ramp(k, 0.35, 0.9);
                    } else {
                        let d = t - stood;
                        turn = -0.17 * (-d * 3.6).exp() * (d * TAU * 1.6).sin();
                    }
                    let y = 152.0 * heave;
                    n.x = [(s * x) as i32; 2];
                    n.y = [y as i32; 2];
                    n.tilt = [(s * x * 0.13) as i32; 2];
                    let flat = thump(hit).max(thump(land)) * 20.0;
                    n.size = [((100.0 - flat + 8.0 * heave) as i32, (100.0 + flat * 0.6 - 14.0 * heave) as i32); 2];
                    if t > 0.2 && turn.abs() > 0.002 {
                        tip = Some(Tip::on_corner(turn * s));
                    }
                    moods.push((land + 0.05, Mood::Dizzy, 1150));
                    moods.push((stood + 0.15, Mood::Happy, 1500));
                    want = Some((0.0, 0.0));
                    9.0
                }
            };
            if let Some(m) = moods.get(self.said).filter(|m| t >= m.0) {
                mood = Some((m.1, m.2));
                self.said += 1;
            }
            if t >= end {
                self.game = None;
                self.extras.clear();
            }
        } else if self.follow.is_some() {
            // half a window away is as far as they go
            want = at.map(|(x, y)| {
                let d = (x * x + y * y).sqrt().max(0.001);
                let far = (d / 0.9).min(1.0);
                (x / d * far, y / d * far)
            });
        }
        self.tip = match (tip, self.tip) {
            (None, Some(was)) if self.game.is_none() => {
                // interrupted while it was over: it stands straight up again
                let turn = was.turn * (-dt * 13.0).exp();
                (turn.abs() > 0.01).then(|| Tip::on_corner(turn))
            }
            (t, _) => t,
        };
        if let Some((along, ms)) = read {
            // along the line with the letters, eyes a little lowered, with a small nod for each
            want = Some((along * 1.75 - 1.0, 0.72));
            n.y = [(7.0 * (-(ms as f32) / 80.0).exp()) as i32; 2];
            n.size = [(100, 90); 2];
        }
        let to = want.unwrap_or((0.0, 0.0));
        let k = 1.0 - (-dt / if self.game.is_some() || read.is_some() { 0.05 } else { 0.11 }).exp();
        self.gaze.0 += (to.0.clamp(-1.0, 1.0) - self.gaze.0) * k;
        self.gaze.1 += (to.1.clamp(-1.0, 1.0) - self.gaze.1) * k;
        let (gx, gy) = self.gaze;
        if self.game.is_none() && read.is_none() && gx.abs() + gy.abs() < 0.01 {
            return (None, mood);
        }
        // the eyes slide that way, and the nearer one looks bigger
        for i in 0..2 {
            n.x[i] += (gx * 62.0).round() as i32;
            n.y[i] += (gy * 52.0).round() as i32;
            let s = if i == 0 { -gx } else { gx };
            n.size[i].0 = n.size[i].0 * (100 + (s * 13.0) as i32) / 100;
            n.size[i].1 = n.size[i].1 * (100 + (s * 9.0) as i32) / 100;
            n.tilt[i] += (gx * 7.0) as i32;
        }
        (Some(n), mood)
    }
}

/// The picture confetti needs round a window this big: how wide and tall, and where in it the window's top middle is.
pub fn paper_room(window: (f32, f32), k: f32) -> (usize, usize, (f32, f32)) {
    let (side, up) = (340.0 * k, 400.0 * k);
    ((2.0 * side) as usize, (up + (window.1 + 130.0 * k).min(430.0 * k)) as usize, (side, up))
}
/// Confetti `ms` after it popped at `at` in the picture.
pub fn paper(ms: u64, pm: &mut Pixmap, k: f32, at: (f32, f32)) {
    for p in (0..crate::face::CONFETTI).filter_map(|i| crate::face::confetti(i, ms)) {
        let mut b = PathBuilder::new();
        for (i, c) in p.at.iter().enumerate() {
            let (x, y) = (at.0 + c.0 * k, at.1 + (c.1 + 6.0) * k);
            if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        }
        b.close();
        if let Some(path) = b.finish() {
            let c = crate::face::PARTY_COLOURS[p.col as usize];
            pm.fill_path(&path, &paint(c.0, c.1, c.2, 255), FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// Draw what it's playing with over the face.
pub fn draw(extras: &[Extra], pm: &mut Pixmap) {
    let k = pm.width() as f32 / 480.0;
    draw_at(extras, pm, k, (0.0, 0.0));
}
/// The same with the screen's corner at `at` in the picture, `k` pixels to one of the bot's.
pub fn draw_at(extras: &[Extra], pm: &mut Pixmap, k: f32, at: (f32, f32)) {
    let id = Transform::from_translate(at.0, at.1);
    let dot = |pm: &mut Pixmap, x: f32, y: f32, rx: f32, ry: f32, c: (u8, u8, u8, u8)| {
        if let Some(p) = tiny_skia::Rect::from_ltrb((x - rx) * k, (y - ry) * k, (x + rx) * k, (y + ry) * k).and_then(PathBuilder::from_oval) {
            pm.fill_path(&p, &paint(c.0, c.1, c.2, c.3), FillRule::Winding, id, None);
        }
    };
    for e in extras {
        match *e {
            Extra::Ball { x, y, flat } => {
                let (rx, ry) = (27.0 * (1.0 + 0.22 * flat), 27.0 * (1.0 - 0.25 * flat));
                dot(pm, x, y + 27.0 - ry, rx, ry, (124, 98, 255, 255));
                dot(pm, x - 9.0, y - 9.0, 7.0, 6.0, (214, 204, 255, 255));
            }
            Extra::Glow { x, y, tail, a } => {
                // a streak behind it when it's quick
                for i in (1..=26).rev() {
                    let q = i as f32 / 26.0;
                    let r = 9.0 * (1.0 - q * 0.8);
                    dot(pm, x + (tail.0 - x) * q, y + (tail.1 - y) * q, r, r, (255, 206, 92, (60.0 * (1.0 - q) * a) as u8));
                }
                for (r, n) in [(26.0, 26.0), (19.0, 44.0), (13.0, 90.0)] {
                    dot(pm, x, y, r, r, (255, 206, 92, (n * a) as u8));
                }
                dot(pm, x, y, 7.5, 7.5, (255, 240, 190, (255.0 * a) as u8));
            }
            Extra::Note { x, y, a } => {
                let c = (170, 146, 255, (a * 255.0) as u8);
                dot(pm, x, y, 11.0, 8.5, c);
                let mut b = PathBuilder::new();
                b.move_to((x + 9.5) * k, y * k);
                b.line_to((x + 9.5) * k, (y - 38.0) * k);
                b.quad_to((x + 14.0) * k, (y - 26.0) * k, (x + 25.0) * k, (y - 22.0) * k);
                if let Some(p) = b.finish() {
                    let s = Stroke { width: 4.0 * k, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
                    pm.stroke_path(&p, &paint(c.0, c.1, c.2, c.3), &s, id, None);
                }
            }
        }
    }
}
