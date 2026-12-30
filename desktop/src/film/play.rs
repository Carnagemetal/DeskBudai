//! How far a film is: it runs, waits as long as it has to where it can, and goes on.

use super::*;

/// One that plays.
#[derive(Clone, Debug)]
pub struct Run {
    pub n: usize,
    pub t: f64,
    /// a clock that doesn't wait
    pub c: f64,
    pub cx: Cx,
    speed: f64,
    /// it may leave where it waits
    go: bool,
    /// at the waiting place's end, how long it has been going to and fro
    rock: Option<f64>,
    /// how long the words have been there to read
    pub seen: f64,
    /// over, or skipped: how much is left of fading out into what's really there
    out: Option<f64>,
}
/// How long fading out takes (s).
const FADE: f64 = 0.18;
impl Run {
    pub fn new(n: usize, speed: f64, cx: Cx) -> Run {
        Run { n, t: 0.0, c: 0.0, cx, speed: speed.clamp(0.25, 4.0), go: false, rock: None, seen: 0.0, out: None }
    }
    pub fn scene(&self) -> &'static Scene {
        &ALL[self.n]
    }
    /// What it waited for is there: the answer, or a button.
    pub fn release(&mut self) {
        self.go = true;
    }
    /// Only its end, from where it would wait: `clock` is what its own clock says by then.
    pub fn end_only(&mut self, clock: f64) {
        (self.t, self.c, self.go) = (self.scene().wait.map_or(0.0, |w| w.1), clock, true);
        self.cx.c = clock;
    }
    pub fn released(&self) -> bool {
        self.go
    }
    pub fn press(&mut self, i: usize) {
        self.cx.pressed.get_or_insert(i);
        self.go = true;
    }
    pub fn skip(&mut self) {
        self.out.get_or_insert(FADE);
    }
    pub fn skipped(&self) -> bool {
        self.out.is_some()
    }
    /// It can be seen this much.
    pub fn there(&self) -> f32 {
        self.out.map_or(1.0, |o| (o / FADE).clamp(0.0, 1.0) as f32)
    }
    /// It has got to where it waits.
    pub fn waits(&self) -> bool {
        self.rock.is_some()
    }
    /// This much later (s). True once it's over.
    pub fn step(&mut self, dt: f64) -> bool {
        let dt = dt.clamp(0.0, 0.1);
        if let Some(o) = &mut self.out {
            *o -= dt;
            return *o <= 0.0;
        }
        let s = self.scene();
        self.c += dt * self.speed;
        self.cx.c = self.c;
        if self.t >= s.read {
            self.seen += dt;
        }
        let len = (s.len)(&self.cx);
        let Some((a, b)) = s.wait else {
            self.t += dt * self.speed;
            return self.end(len);
        };
        if let Some(w) = &mut self.rock {
            // to and fro, at rest at both ends, and never far; it leaves from wherever it is
            if self.go {
                self.rock = None;
            } else {
                *w += dt * self.speed;
                let half = (b - a).max(0.3);
                let u = (*w / half) % 2.0;
                self.t = mix(b, a, ease(if u < 1.0 { u } else { 2.0 - u }));
                return false;
            }
        }
        // (an answer that comes early hurries the way there along)
        let fast = if self.go && s.when == When::Think && self.t < a { 2.0 } else { 1.0 };
        self.t += dt * self.speed * fast;
        if self.t >= b && !self.go && self.t - dt * self.speed * fast <= b {
            self.t = b;
            self.rock = Some(0.0);
        }
        self.end(len)
    }
    /// At the end everyone is home again: it only has to give way.
    fn end(&mut self, len: f64) -> bool {
        if self.t >= len {
            self.t = len;
            self.out.get_or_insert(FADE);
        }
        false
    }
}
