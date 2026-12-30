//! Knocking on the glass: when each tap lands, and what it sounds like. The bridge and the Windows Companion compile
//! this file too, so that the eyes, the window and the sound always agree.

/// One tap: ms since it began, which eye (-1 left, 1 right, 0 both) and how hard.
pub struct Tap {
    pub at: i32,
    pub side: i32,
    pub hard: f32,
}
const fn tap(at: i32, side: i32, hard: f32) -> Tap {
    Tap { at, side, hard }
}
/// Something is coming up: both eyes tap twice, softly, and then twice more.
const GENTLE: [Tap; 4] = [tap(900, 0, 0.7), tap(1160, 0, 0.7), tap(2250, 0, 0.8), tap(2510, 0, 0.8)];
/// It's due: quicker, by turns, then both together.
const HARD: [Tap; 7] = [tap(300, -1, 0.9), tap(470, 1, 0.9), tap(640, -1, 0.95), tap(810, 1, 0.95), tap(1500, 0, 1.0), tap(1720, 0, 1.0), tap(1940, 0, 1.25)];

pub const fn taps(hard: bool) -> &'static [Tap] {
    if hard { &HARD } else { &GENTLE }
}
/// When the eyes go up to make room, and when the words are there (ms).
pub const fn words(hard: bool) -> (i32, i32) {
    if hard { (2400, 2700) } else { (3000, 3250) }
}
/// How long the words stay.
pub const READ_MS: i32 = 8000;
/// How long the rings on the glass last after a tap.
pub const RING_MS: i32 = 550;

/// How near the glass an eye is at `t`: 0 at home, below 0 pulled back, about 1 pressed against it. It pulls back, snaps
/// forward and lets go.
pub fn near(hard: bool, right: bool, t: i32) -> f32 {
    let mut z = 0.0;
    for p in taps(hard).iter().filter(|p| p.side == 0 || (p.side > 0) == right) {
        let d = t - p.at;
        if (-120..0).contains(&d) {
            // a quarter of a sine, nearly
            let q = (d + 120) as f32 / 120.0;
            z = -0.35 * q * (1.57 - 0.57 * q * q) + (p.hard + 0.35) * ((d + 30) as f32 / 30.0).max(0.0);
        } else if (0..150).contains(&d) {
            z = p.hard * (1.0 - d as f32 / 150.0);
        }
    }
    z
}

/// The sound is worked out for this many samples a second.
const RATE: usize = 16_000;
/// How long one tap rings.
const RING: usize = RATE * 32 / 100;
/// The parts of a knuckle on a pane, each a note dying away: how each sample follows from the two before it, and the
/// first two.
const PARTS: [(f32, f32, f32, f32); 6] = [
    (1.481015, -0.995261, 0.445604, 0.481590),   // 1870 Hz
    (0.675531, -0.994266, -0.317857, -0.364920), // 3120 Hz
    (-0.525771, -0.992528, 0.202124, -0.194515), // 4680 Hz
    (-1.586688, -0.990050, -0.129614, 0.134608), // 6350 Hz
    (1.864468, -0.993149, 0.214180, 0.378116),   // 920 Hz
    (1.976532, -0.991288, 0.0, 0.096725),        // 310 Hz
];

/// How many samples the whole knock is, leaving out its first `skip` ms.
#[allow(dead_code)]
pub fn samples(hard: bool, skip: i32) -> usize {
    let last = taps(hard).last().map_or(0, |p| p.at);
    (last - skip).max(0) as usize * RATE / 1000 + RING
}
/// The whole knock, 16 kHz, added to `out` (as long as `samples` says, and silent). `skip`: what the speaker takes to
/// start, so that it's heard as the eye lands.
#[allow(dead_code)]
pub fn sound(hard: bool, skip: i32, out: &mut [i16]) {
    let mut part = PARTS;
    let (mut noise, mut hiss) = (0x2545_F491u32, 1.1f32);
    for n in 0..RING {
        let mut v = 0.0;
        for p in part.iter_mut() {
            v += p.2;
            (p.2, p.3) = (p.3, p.0 * p.3 + p.1 * p.2);
        }
        noise ^= noise << 13;
        noise ^= noise >> 17;
        noise ^= noise << 5;
        v += (noise as i32 as f32 / 2_147_483_648.0) * hiss;
        hiss *= 0.974_091_5;
        // (5 samples to get going, so it doesn't click)
        v *= 10_000.0 * (n as f32 / 5.0).min(1.0);
        for p in taps(hard) {
            let at = (p.at - skip).max(0) as usize * RATE / 1000 + n;
            if let Some(o) = out.get_mut(at) {
                *o = (*o as i32 + (v * p.hard) as i32).clamp(-32_000, 32_000) as i16;
            }
        }
    }
}
