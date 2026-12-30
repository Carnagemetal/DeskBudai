//! The little sounds that can be chosen for what happens (Sound, Little Sounds), worked out here, and which sound cue is
//! which of the things you can choose one for. The bridge and the Windows Companion compile this file too, so that all
//! of them agree.

/// The things there's a choice for, in the order of the app's list. (The bridge's names for them: sounds.rs.)
pub const SLOTS: usize = 10;
pub const LISTEN: usize = 0;
#[allow(dead_code)]
pub const FOLLOW: usize = 1;
#[allow(dead_code)]
pub const HELLO: usize = 4;
pub const TIMERS: usize = 5;
#[allow(dead_code)]
pub const PARTY: usize = 8;
#[allow(dead_code)]
pub const BYE: usize = 9;

/// Which of them sound cue `c` is (the `CUE_` values in audio.rs). None: it always sounds the same.
#[allow(dead_code)]
pub const fn slot(c: u8) -> Option<usize> {
    Some(match c {
        1 => LISTEN,
        8 => FOLLOW,
        2 => 2,
        3 => 3,
        4 => HELLO,
        7 => TIMERS,
        200 => 6,
        11 | 12 => 7,
        9 => PARTY,
        6 => BYE,
        _ => return None,
    })
}

// What's chosen for one of them.
/// what it always was
pub const USUAL: u8 = 0;
pub const NONE: u8 = 1;
/// before the bridge has said: the usual ones, and nothing for a question that's been sent
#[allow(dead_code)]
pub const AT_FIRST: [u8; SLOTS] = [USUAL, USUAL, NONE, USUAL, USUAL, USUAL, USUAL, USUAL, USUAL, USUAL];
/// one of the sounds below: this and the numbers after it
#[allow(dead_code)]
pub const MADE: u8 = 2;
pub const BEEP: u8 = 2;
pub const CHIME: u8 = 3;
pub const BELL: u8 = 4;
pub const MARIMBA: u8 = 5;
pub const BUBBLE: u8 = 6;
/// one of the sounds that go with the confetti (three of them)
pub const CHEERS: u8 = 10;
/// one of your own, sent by the bridge
pub const OWN: u8 = 20;

/// The sound is worked out for this many samples a second.
const RATE: usize = 16_000;

/// A note that rings: when it's struck (ms), its pitch (Hz), how long it takes to die away to about a third (ms), when it
/// stops (ms after it's struck), and how loud.
type Note = (i32, f32, f32, i32, f32);
const BELLS: [Note; 5] = [
    (0, 659.3, 420.0, 1500, 7000.0),
    (0, 1318.5, 260.0, 1200, 3000.0),
    (0, 1819.0, 150.0, 800, 1700.0),
    (0, 2700.0, 90.0, 500, 900.0),
    (0, 3560.0, 45.0, 300, 500.0),
];
const CHIMES: [Note; 2] = [(0, 1047.0, 31.0, 110, 7000.0), (110, 1568.0, 91.0, 320, 7000.0)];
const BARS: [Note; 9] = [
    (0, 523.3, 120.0, 520, 8500.0),
    (0, 2093.0, 38.0, 240, 2200.0),
    (0, 4810.0, 12.0, 90, 700.0),
    (130, 659.3, 120.0, 520, 8500.0),
    (130, 2637.0, 36.0, 240, 2000.0),
    (130, 5900.0, 11.0, 90, 600.0),
    (260, 784.0, 150.0, 640, 8500.0),
    (260, 3136.0, 34.0, 240, 1800.0),
    (260, 6900.0, 10.0, 90, 500.0),
];

/// How long one of them is, in ms.
const fn length(how: u8) -> i32 {
    match how {
        BEEP => 110,
        CHIME => 430,
        BELL => 1500,
        MARIMBA => 900,
        BUBBLE => 290,
        _ => 0,
    }
}
/// A timer or an alarm has to be noticed: it's heard three times, this far apart (ms).
const fn apart(how: u8) -> i32 {
    match how {
        BEEP => 260,
        BUBBLE => 520,
        BELL => 1000,
        _ => 950,
    }
}
const fn times(slot: usize) -> i32 {
    if slot == TIMERS { 3 } else { 1 }
}
/// How long the made sound `how` is for this one of them, in ms.
pub const fn ms(how: u8, slot: usize) -> i32 {
    match length(how) {
        0 => 0,
        n => apart(how) * (times(slot) - 1) + n,
    }
}
pub const fn samples(how: u8, slot: usize) -> usize {
    ms(how, slot) as usize * RATE / 1000
}
/// All of it, 16 kHz, added to `out` (as long as `samples` says, and silent).
pub fn sound(how: u8, slot: usize, out: &mut [i16]) {
    for i in 0..times(slot) {
        let Some(out) = out.get_mut((i * apart(how)) as usize * RATE / 1000..) else { return };
        match how {
            // (as good as not dying away)
            BEEP => ring(&(0, 1175.0, 1.0e6, 110, 7000.0), out),
            CHIME => CHIMES.iter().for_each(|n| ring(n, out)),
            BELL => BELLS.iter().for_each(|n| ring(n, out)),
            MARIMBA => BARS.iter().for_each(|n| ring(n, out)),
            BUBBLE => {
                bubble(0, 380.0, 1150.0, 95, out);
                bubble(150, 560.0, 1700.0, 120, out);
            }
            _ => {}
        }
    }
}

fn add(o: &mut i16, v: f32) {
    *o = (*o as i32 + v as i32).clamp(-32_000, 32_000) as i16;
}
/// Each sample of a note follows from the two before it, so there's a sine to work out only once.
fn ring(&(at, f, long, stop, loud): &Note, out: &mut [i16]) {
    let (from, n) = (at as usize * RATE / 1000, stop as usize * RATE / 1000);
    let Some(out) = out.get_mut(from..) else { return };
    let turn = f / RATE as f32;
    let k = 1.0 - 1000.0 / (long * RATE as f32);
    let (a, b) = (2.0 * k * sine(turn + 0.25), -k * k);
    let (mut y0, mut y1) = (0.0f32, loud * k * sine(turn));
    for (i, o) in out.iter_mut().take(n).enumerate() {
        // (4 ms to come and go, so it doesn't click)
        let edge = (i.min(n - i) as f32 / 64.0).min(1.0);
        add(o, y0 * edge);
        (y0, y1) = (y1, a * y1 + b * y0);
    }
}
/// A drop of water: a note that slides up as it fades.
fn bubble(at: i32, from: f32, to: f32, ms: i32, out: &mut [i16]) {
    let (start, n) = (at as usize * RATE / 1000, ms as usize * RATE / 1000);
    let Some(out) = out.get_mut(start..) else { return };
    let mut turn = 0.0f32;
    for (i, o) in out.iter_mut().take(n).enumerate() {
        let x = i as f32 / n as f32;
        turn += (from + (to - from) * x * x) / RATE as f32;
        if turn >= 1.0 {
            turn -= 1.0;
        }
        let edge = (i.min(n - i) as f32 / 96.0).min(1.0);
        add(o, sine(turn) * edge * (1.0 - 0.7 * x) * 9500.0);
    }
}
/// The sine of part of a turn (0 to 1.25).
fn sine(turn: f32) -> f32 {
    let t = if turn > 1.0 { turn - 1.0 } else { turn };
    // the nearest quarter that's level, then the series from there
    let t = if t > 0.75 { t - 1.0 } else if t > 0.25 { 0.5 - t } else { t };
    let x = t * core::f32::consts::TAU;
    let q = x * x;
    x * (1.0 - q / 6.0 * (1.0 - q / 20.0 * (1.0 - q / 42.0 * (1.0 - q / 72.0 * (1.0 - q / 110.0)))))
}
