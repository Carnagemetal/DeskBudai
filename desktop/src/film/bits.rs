//! What several of the films have: how the others come down from the shelf, look at things and put hats on, and sounds.

use super::*;
use crate::grp::update::Noise::*;

/// What each of the others wears: their own colours, a little deeper.
pub const HATS: [C; 5] = [0x34B377, 0xE58E2A, 0x4C86EA, 0x9468EA, 0xEC6A58];

impl Actor<'_> {
    /// One of the others on its way from its seat (k 0) to a place (1). `way` 0: straight there, or in an arch this high; 1: down
    /// first, then across; 2: across under the names first, then down. Its own looking about stops as it gets there.
    #[allow(clippy::too_many_arguments)]
    pub fn near(&mut self, cx: &Cx, i: usize, k: f64, x: f64, y: f64, s: f64, arc: f64, way: u8) {
        let h = cx.seats[i];
        self.put(cx.go_mate(i, k, x, y, s, if way > 0 { 0.0 } else { arc }));
        match way {
            1 => (self.x, self.y) = (mix(h.x, x, ease((k - 0.3) / 0.7)), mix(h.y, y, ease(k / 0.75))),
            2 => (self.x, self.y) = (mix(h.x, x, ease((k - 0.1) / 0.62)), h.y + 62.0 * ease(k / 0.35) + (y - h.y - 62.0) * ease((k - 0.4) / 0.6)),
            _ => {}
        }
        self.e.x *= 1.0 - k;
        self.e.y *= 1.0 - k;
    }
    /// It looks at this place, this much.
    pub fn look(&mut self, k: f64, x: f64, y: f64) {
        self.e.x += k * 17.0 * ((x - self.x) / 110.0).tanh();
        self.e.y += k * 12.0 * ((y - self.y) / 110.0).tanh();
    }
}
/// Put a hat (or whatever `f` draws) on: it slides down from above, square by square. `w` 0 to 1.
pub fn don(x: &mut Px, e: &Pair, w: f64, f: impl FnOnce(&mut Px)) {
    don_from(x, e, w, -26.0, f);
}
pub fn don_from(x: &mut Px, e: &Pair, w: f64, from: f64, f: impl FnOnce(&mut Px)) {
    if w <= 0.0 {
        return;
    }
    let mut l = Px::new(160, 160);
    f(&mut l);
    l.thin(w);
    x.show(&l, r(e.x / SQ), r(e.y / SQ + from * (1.0 - w)));
}
/// A layer of its own, only this much of it there, square by square.
pub fn thinned(x: &mut Px, k: f64, f: impl FnOnce(&mut Px)) {
    let mut l = Px::new(x.w, x.h);
    f(&mut l);
    l.thin(k);
    x.show(&l, 0.0, 0.0);
}
/// On from `a`, off again from `b`, one after another.
pub fn worn(t: f64, a: f64, b: f64, i: usize) -> f64 {
    let i = i as f64;
    keys(t, &[(a + i * 0.07, 0.0), (a + 0.32 + i * 0.07, 1.0), (b + i * 0.05, 1.0), (b + 0.32 + i * 0.05, 0.0)])
}

// ---- sounds: when (ms), from and to (Hz), how long (ms), how loud
pub fn bing(t: f64) -> Notes {
    bing_at(t, 880.0)
}
pub fn bing_at(t: f64, f: f64) -> Notes {
    vec![(t * 1000.0, f, f, 90.0, 0.16, Sine), (t * 1000.0 + 100.0, f * 1.5, f * 1.5, 220.0, 0.16, Sine)]
}
pub fn whoosh(t: f64, up: bool, ms: f64) -> Notes {
    let (a, b) = if up { (400.0, 1500.0) } else { (1500.0, 400.0) };
    vec![(t * 1000.0, a, b, ms, 0.09, Hiss)]
}
pub fn pop(t: f64) -> Notes {
    vec![(t * 1000.0, 500.0, 1500.0, 60.0, 0.2, Sine)]
}
pub fn thud(t: f64) -> Notes {
    vec![(t * 1000.0, 150.0, 60.0, 120.0, 0.3, Sine), (t * 1000.0, 1200.0, 400.0, 50.0, 0.1, Hiss)]
}
