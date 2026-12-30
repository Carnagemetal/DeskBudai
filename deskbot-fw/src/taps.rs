//! Double and triple taps on the bot's body, told from the motion sensor's readings: short, sharp jolts with stillness
//! before, between and after them. One jolt is a knock (main.rs has that), more than are asked for is typing or
//! hammering, and movement that goes on is being carried or shaken: none of those count. The bridge says how many taps
//! mean something and how firm they have to be, and does what was chosen for them (taps.rs there).
//!
//! No hardware in here, so the Companion's tests can run it.

/// How firm a tap has to be, in milli-g: light, normal, firm.
const FIRM: [i32; 3] = [400, 800, 1500];
/// All in microseconds. Still for this long before the first tap.
const BEFORE: u32 = 400_000;
/// A tap may ring for this long; the next can't come sooner.
const RING: u32 = 110_000;
/// Still for at least this long between two taps.
const BETWEEN: u32 = 25_000;
/// The next tap comes within this.
const NEXT: u32 = 400_000;
/// Still for this long after the last tap there can be.
const AFTER: u32 = 250_000;
/// A tap reaches its full strength within this.
const RISE: u32 = 15_000;
/// Anything rougher than stillness for longer than this isn't tapping.
const ROUGH: u32 = 40_000;
/// Still for this long after something else before listening again.
const SETTLE: u32 = 500_000;
/// It may have been nudged this much (milli-g along any side), not picked up.
const TIPPED: i32 = 200;

#[derive(Default)]
pub struct Taps {
    /// the steady pull of gravity along each side, in 1/16 milli-g
    base: Option<[i32; 3]>,
    /// how that was before the first tap
    was: [i32; 3],
    count: u8,
    /// since the last tap began
    since: u32,
    /// still for this long, up to now or up to when it last stopped being still
    calm: u32,
    /// not still for this long (0 = still)
    rough: u32,
    /// something else is going on: wait for it to settle
    spoiled: bool,
    /// how hard the last reading was, in milli-g
    jolt: i32,
}

impl Taps {
    /// One reading, `step` microseconds after the last: acceleration along each side in milli-g. `most` is how many taps
    /// mean something (2 or 3), `firm` 1 to 3. Some(2) or Some(3) once it's sure.
    pub fn feed(&mut self, step: u32, a: (i32, i32, i32), most: u8, firm: u8) -> Option<u8> {
        let a = [a.0 * 16, a.1 * 16, a.2 * 16];
        let base = self.base.get_or_insert(a);
        let mut jolt = 0;
        for (b, a) in base.iter_mut().zip(a) {
            jolt = jolt.max((a - *b).abs() / 16);
            // follows being tipped, but a jolt hardly moves it
            *b += ((a - *b) / 16).clamp(-20 * 16, 20 * 16);
        }
        let base = *base;
        self.jolt = jolt;
        let least = FIRM[(firm.clamp(1, 3) - 1) as usize];
        self.since = self.since.saturating_add(step);
        if jolt < least / 3 {
            self.calm = if self.rough > 0 { step } else { self.calm.saturating_add(step) };
            self.rough = 0;
        } else {
            self.rough = self.rough.saturating_add(step);
        }
        if self.spoiled {
            if self.rough == 0 && self.calm >= SETTLE {
                (self.spoiled, self.count) = (false, 0);
            }
            return None;
        }
        let hit = jolt >= least;
        // (when readings are far apart, the first one that isn't still can be later than that)
        let rise = RISE.max(step);
        if self.count == 0 {
            if hit && self.calm >= BEFORE && self.rough <= rise {
                (self.count, self.since, self.was) = (1, 0, base);
            } else if hit {
                self.spoiled = true;
            }
            return None;
        }
        if self.since < RING {
            return None;
        }
        if hit {
            if self.count >= most || self.calm < BETWEEN || self.rough > rise {
                self.spoiled = true;
            } else {
                self.count += 1;
                self.since = 0;
            }
            return None;
        }
        if self.rough > ROUGH {
            self.spoiled = true;
            return None;
        }
        if self.rough > 0 || self.since < if self.count >= most { AFTER } else { NEXT } {
            return None;
        }
        let n = core::mem::take(&mut self.count);
        let tipped = base.iter().zip(self.was).any(|(b, w)| (b - w).abs() > TIPPED * 16);
        (n >= 2 && !tipped).then_some(n)
    }
    /// The screen or a button is being touched, or the bot is making the noise itself: what's felt isn't tapping.
    pub fn block(&mut self) {
        (self.spoiled, self.calm) = (true, 0);
    }
    /// There has been a tap, and there may be more to come.
    pub fn waiting(&self) -> bool {
        self.count > 0 && !self.spoiled
    }
}

/// The least worth showing in the app's live test.
const SOFT: i32 = 150;
/// Knocks this close together are told as one lot. (Longer than `NEXT`, so what they came to is known by then.)
const LOT: u32 = 500_000;

/// What the live test in the app is told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Said {
    /// a knock, this hard (milli-g)
    Knock(i32),
    /// that lot is over: the hardest of them, and what they came to
    Over(i32, &'static str),
}
/// For the live test: how hard every knock is, and why it was or wasn't a tap.
#[derive(Default)]
pub struct Meter {
    /// the hardest so far in the knock that's going on, and since when
    knock: Option<(i32, u32)>,
    /// the hardest in this lot (0: there isn't one), how many were firm enough, and still since
    most: i32,
    hits: u8,
    still: u32,
    felt: u8,
    touched: bool,
}
impl Meter {
    /// After every `Taps::feed`, with what that said. `touched`: the screen or a button is, or it's making a noise.
    pub fn feed(&mut self, step: u32, taps: &Taps, tapped: Option<u8>, firm: u8, touched: bool) -> Option<Said> {
        let jolt = taps.jolt;
        self.still = if jolt >= SOFT { 0 } else { self.still.saturating_add(step) };
        if let Some((most, since)) = &mut self.knock {
            *most = (*most).max(jolt);
            *since += step;
            if *since >= RING {
                let most = *most;
                self.knock = None;
                self.most = self.most.max(most);
                self.hits = self.hits.saturating_add((most >= FIRM[(firm.clamp(1, 3) - 1) as usize]) as u8);
                return Some(Said::Knock(most));
            }
        } else if jolt >= SOFT {
            self.knock = Some((jolt, 0));
        }
        if self.knock.is_none() && self.most == 0 {
            return None;
        }
        self.felt = tapped.unwrap_or(self.felt);
        self.touched |= touched;
        if self.knock.is_some() || self.still < LOT {
            return None;
        }
        let lot = core::mem::take(self);
        let what = match (lot.felt, lot.hits) {
            (2, _) => "double",
            (3, _) => "triple",
            _ if lot.touched => "touch",
            (_, 0) => "soft",
            (_, 1) => "one",
            (_, 2 | 3) => "rough",
            _ => "many",
        };
        Some(Said::Over(lot.most, what))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const STEP: u32 = 4460; // as the sensor sends them
    /// Runs readings through: jolts at these times (ms) of this strength (milli-g), on a bot lying on its back.
    fn run(jolts: &[(u32, i32)], most: u8, firm: u8, more: impl Fn(u32) -> (i32, i32, i32)) -> Vec<u8> {
        let mut t = Taps::default();
        (0..700u32)
            .filter_map(|i| {
                let ms = i * STEP / 1000;
                // each rings for a few hundredths of a second, one way and then the other
                let ring: i32 = jolts.iter().filter(|j| ms >= j.0 && ms < j.0 + 60).map(|j| (j.1 >> ((ms - j.0) / 8)) * if (ms - j.0) / 4 % 2 == 0 { 1 } else { -1 }).sum();
                let noise = (i as i32 * 7919 % 21) - 10;
                let m = more(ms);
                t.feed(STEP, (noise + m.0, ring / 3 + m.1, 1000 + ring + m.2), most, firm)
            })
            .collect()
    }
    fn still(_: u32) -> (i32, i32, i32) {
        (0, 0, 0)
    }
    #[test]
    fn taps_are_counted() {
        for gap in [150, 220, 300, 380] {
            assert_eq!(run(&[(1000, 2000), (1000 + gap, 1600)], 3, 2, still), [2], "{gap}");
            assert_eq!(run(&[(1000, 2000), (1000 + gap, 1600)], 2, 2, still), [2], "{gap}");
            assert_eq!(run(&[(1000, 1500), (1000 + gap, 2600), (1000 + 2 * gap, 1700)], 3, 2, still), [3], "{gap}");
        }
        assert_eq!(run(&[(800, 2000), (1000, 2000), (2000, 2000), (2200, 2000)], 2, 2, still), [2, 2], "twice over");
    }
    /// When the sensor doesn't keep its readings: a look every 4 ms while waiting for the next frame, and none while drawing
    /// (for `busy` ms of each 17). It rings like a bot on a desk, dying away.
    #[test]
    fn taps_are_counted_between_frames() {
        let run = |jolts: &[u32], busy: u32, firm: u8| {
            let (mut t, mut last, mut out) = (Taps::default(), 0u32, vec![]);
            for ms in 1..3000u32 {
                let at = ms % 17;
                if at != 0 && (at < busy || (at - busy) % 4 != 0) {
                    continue;
                }
                let ring: f32 = jolts.iter().filter(|j| ms >= **j).map(|j| (ms - j) as f32).map(|x| 2200.0 * (-x / 14.0).exp() * (x * 0.25).cos()).sum();
                out.extend(t.feed((ms - last) * 1000, (0, ring as i32 / 4, 1000 + ring as i32), 3, firm));
                last = ms;
            }
            out
        };
        for busy in [2, 8, 17] {
            // (at 60 looks a second and no more, some are bound to be missed)
            let felt = (0..17).filter(|d| run(&[1000 + d, 1220 + d], busy, 1) == [2]).count();
            assert!(felt >= if busy == 17 { 9 } else { 16 }, "{busy}: {felt} of 17");
            assert!((0..17).all(|d| run(&[1000 + d], busy, 1).is_empty()), "one knock");
        }
    }
    #[test]
    fn other_jolts_are_not_taps() {
        assert!(run(&[(1000, 3000)], 3, 2, still).is_empty(), "one knock");
        assert!(run(&[(1000, 2000), (1700, 2000)], 3, 2, still).is_empty(), "too far apart");
        assert!(run(&[(1000, 2000), (1200, 2000), (1400, 2000)], 2, 2, still).is_empty(), "three, when only two mean something");
        let typing: Vec<_> = (0..12).map(|i| (700 + i * 170, 1500)).collect();
        assert!(run(&typing, 3, 2, still).is_empty(), "typing");
        // the desk passes on less of a knock than a finger on the bot does
        assert!(run(&[(1000, 500), (1200, 500)], 3, 2, still).is_empty(), "a double knock on the desk");
        assert_eq!(run(&[(1000, 500), (1200, 500)], 3, 1, still), [2], "unless light taps count");
        assert!(run(&[(1000, 1200), (1200, 1200)], 3, 3, still).is_empty() && run(&[(1000, 2500), (1200, 2500)], 3, 3, still) == [2], "firm");
    }
    #[test]
    fn being_moved_is_not_tapping() {
        // shaken: to and fro, five times a second
        let shaken = |ms: u32| if ms < 900 { (0, 0, 0) } else { (((ms % 200) as i32 - 100) * 20, 0, 0) };
        assert!(run(&[], 3, 2, shaken).is_empty() && run(&[(1000, 2500), (1200, 2500)], 3, 2, shaken).is_empty());
        // picked up with two bumps, and held at another angle
        let lifted = |ms: u32| if ms < 1000 { (0, 0, 0) } else { let k = ((ms - 1000) as i32).min(500); (k, 0, -k / 2) };
        assert!(run(&[(1000, 2000), (1200, 2000)], 3, 2, lifted).is_empty());
    }
    #[test]
    fn the_live_test_says_why() {
        let said = |jolts: &[(u32, i32)], touched: bool| {
            let (mut t, mut m, mut out) = (Taps::default(), Meter::default(), vec![]);
            for i in 0..700u32 {
                let ms = i * STEP / 1000;
                let on = jolts.iter().find(|j| ms >= j.0 && ms < j.0 + 12).map_or(0, |j| j.1);
                if touched && ms > 1005 && ms < 1100 {
                    t.block();
                }
                let n = t.feed(STEP, (0, 0, 1000 + on), 3, 2);
                out.extend(m.feed(STEP, &t, n, 2, touched && ms > 1005 && ms < 1100));
            }
            out
        };
        let over = |jolts: &[(u32, i32)]| match said(jolts, false).pop() {
            Some(Said::Over(_, w)) => w,
            o => panic!("{o:?}"),
        };
        let two = said(&[(1000, 2000), (1200, 1200)], false);
        assert!(matches!(two[..], [Said::Knock(a), Said::Knock(b), Said::Over(c, "double")] if a == 2000 && (1100..=1250).contains(&b) && c == a), "{two:?}");
        assert_eq!(over(&[(1000, 2000), (1200, 2000), (1400, 2000)]), "triple");
        assert_eq!((over(&[(1000, 500)]), over(&[(1000, 2000)]), over(&[(1000, 2000), (1200, 500)])), ("soft", "one", "one"));
        assert_eq!(over(&[(1000, 2000), (1470, 2000)]), "rough", "too far apart");
        assert_eq!(over(&[(1000, 2000), (1200, 2000), (1400, 2000), (1600, 2000), (1800, 2000)]), "many");
        assert!(matches!(said(&[(1000, 2000), (1200, 2000)], true).last(), Some(Said::Over(_, "touch"))));
        assert!(said(&[], false).is_empty() && said(&[(1000, 100)], false).is_empty(), "nothing worth saying");
    }
    #[test]
    fn touching_the_screen_is_not_tapping() {
        let mut t = Taps::default();
        let mut feed = |z, block| {
            if block {
                t.block();
            }
            t.feed(STEP, (0, 0, z), 3, 2)
        };
        for i in 0..600 {
            let hit = i == 200 || i == 250;
            // the screen says so a little after it's felt
            assert_eq!(feed(if hit { 3000 } else { 1000 }, i == 205 || i == 255), None);
        }
    }
}
