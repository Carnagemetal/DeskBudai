//! What a drag on a face that's joined to others is for: a swipe, which turns its page as it does on one that's alone, or
//! taking the whole group somewhere else. Its first bit of movement says which. (The border always moves them.)

/// How far it goes before that's settled, in the bot's own points (its screen is 480 across): too little to see it wait.
const FAR: f32 = 20.0;
/// Held still for longer than this first, it's to be moved; and so it is if it takes longer than this over that first bit.
const HELD: u64 = 260;
const SLOW: u64 = 150;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pull {
    /// too early to say
    Wait,
    Swipe,
    Move,
}

/// A press on the face: when and where, and since when it moves.
#[derive(Clone, Copy)]
pub struct Press {
    at: u64,
    from: (u16, u16),
    moving: Option<u64>,
}
impl Press {
    pub fn new(at: u64, from: (u16, u16)) -> Press {
        Press { at, from, moving: None }
    }
    /// The mouse is at `to` now. `pages`: there's something to swipe to.
    pub fn go(&mut self, now: u64, to: (u16, u16), pages: bool) -> Pull {
        let (dx, dy) = (to.0 as f32 - self.from.0 as f32, to.1 as f32 - self.from.1 as f32);
        let far = dx.hypot(dy);
        if far < 4.0 {
            return Pull::Wait;
        }
        let since = *self.moving.get_or_insert(now);
        if far < FAR {
            return Pull::Wait;
        }
        let sideways = dx.abs() > 1.5 * dy.abs();
        if pages && sideways && since.saturating_sub(self.at) <= HELD && now.saturating_sub(since) <= SLOW { Pull::Swipe } else { Pull::Move }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Pressed at (240, 240), a rest, then so many points a second each way: what it turns out to be.
    fn drag(rest: u64, vx: f32, vy: f32) -> Pull {
        let mut p = Press::new(1000, (240, 240));
        for t in (0..3000).step_by(8) {
            let at = |v: f32| (240.0 + v * t as f32 / 1000.0).clamp(0.0, 479.0) as u16;
            match p.go(1000 + rest + t, (at(vx), at(vy)), true) {
                Pull::Wait => {}
                x => return x,
            }
        }
        Pull::Wait
    }
    #[test]
    fn swipes_and_moves() {
        // across half the face in a second, half a second, or a flick; straight or a bit askew; both ways
        for v in [240.0, 480.0, 1500.0, 5000.0] {
            for way in [-1.0, 1.0] {
                assert_eq!(drag(30, way * v, 0.0), Pull::Swipe, "{v}");
                assert_eq!(drag(200, way * v, v * 0.4), Pull::Swipe, "{v}, askew");
                assert_eq!(drag(30, v * 0.3, way * v), Pull::Move, "{v}, up or down");
                assert_eq!(drag(400, way * v, 0.0), Pull::Move, "{v}, held first");
            }
        }
        assert_eq!(drag(30, 60.0, 0.0), Pull::Move, "slowly");
        assert_eq!(drag(30, 400.0, 400.0), Pull::Move, "from corner to corner");
        assert_eq!(drag(30, 0.0, 0.0), Pull::Wait, "a click, or a hold to talk");
        assert_eq!(Press::new(0, (240, 240)).go(20, (400, 240), false), Pull::Move, "no other page");
    }
}
