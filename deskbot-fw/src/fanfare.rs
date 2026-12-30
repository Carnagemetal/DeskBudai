//! What an update sounds like: what goes with the picture while it's on its way in, and once it's done, one for each of the three animations (upgrade.rs), worked out here. The
//! bridge and the Windows Companion compile this file too, so that the picture and the sound always agree.

/// When the egg's light turns into eyes and back again (ms), quicker and quicker.
pub const FLICKER: [i32; 14] = [2608, 2927, 3163, 3358, 3527, 3678, 3815, 3941, 4059, 4170, 4274, 4373, 4468, 4559];
/// The same when it's big (across several screens) or comes up now and then for no reason: never more than three times in a
/// second, for those it would trouble.
pub const GENTLE: [i32; 10] = [2608, 2927, 3180, 3410, 3600, 3790, 3980, 4170, 4360, 4550];
/// When it hatches, and when all the power comes at once (ms).
pub const HATCH: i32 = 4600;
pub const BLAST: i32 = 2300;

/// The sound is worked out for this many samples a second.
const RATE: usize = 16_000;

#[derive(Clone, Copy)]
enum Kind {
    Square,
    Sine,
    Noise,
}
use Kind::*;
/// When it starts (ms), its pitch at each end (Hz), how long it is (ms), how loud, and what it is.
type Part = (i32, f32, f32, i32, f32, Kind);

/// The six notes they all end with.
const fn notes(at: i32) -> [Part; 6] {
    [
        (at, 784.0, 784.0, 80, 0.2, Square),
        (at + 80, 1047.0, 1047.0, 80, 0.2, Square),
        (at + 160, 1319.0, 1319.0, 80, 0.2, Square),
        (at + 240, 1568.0, 1568.0, 150, 0.2, Square),
        (at + 430, 1319.0, 1319.0, 90, 0.2, Square),
        (at + 520, 1568.0, 1568.0, 460, 0.2, Square),
    ]
}
/// Up it jumps.
const LEVEL: [Part; 1] = [(350, 300.0, 1200.0, 300, 0.18, Square)];
/// The egg wobbles and cracks, a hum rises, and it goes.
const EVOLVE: [Part; 10] = [
    (240, 300.0, 520.0, 160, 0.22, Sine),
    (405, 520.0, 300.0, 160, 0.2, Sine),
    (570, 300.0, 520.0, 160, 0.16, Sine),
    (735, 520.0, 300.0, 160, 0.12, Sine),
    (260, 3400.0, 1500.0, 28, 0.45, Noise),
    (330, 2800.0, 1300.0, 30, 0.4, Noise),
    (590, 3100.0, 1400.0, 28, 0.35, Noise),
    (600, 220.0, 880.0, 3900, 0.09, Sine),
    (HATCH, 1400.0, 500.0, 900, 0.28, Noise),
    (HATCH + 20, 2400.0, 1200.0, 120, 0.2, Noise),
];
/// A rumble that grows, a bang, and the blaze.
const POWER: [Part; 5] = [
    (400, 70.0, 520.0, 1950, 0.28, Sine),
    (600, 140.0, 900.0, 1750, 0.07, Square),
    (BLAST, 260.0, 60.0, 1200, 0.32, Noise),
    (BLAST, 190.0, 40.0, 900, 0.24, Sine),
    (BLAST + 900, 130.0, 140.0, 2900, 0.07, Noise),
];

fn parts(style: u8) -> (&'static [Part], &'static [Part; 6]) {
    const N: [[Part; 6]; 3] = [notes(800), notes(HATCH + 900), notes(BLAST + 650)];
    match style {
        2 => (&EVOLVE, &N[1]),
        3 => (&POWER, &N[2]),
        _ => (&LEVEL, &N[0]),
    }
}

/// How long it is, in ms.
#[allow(dead_code)]
pub const fn length(style: u8) -> i32 {
    match style {
        2 => HATCH + 900 + 980,
        3 => BLAST + 900 + 2900,
        _ => 800 + 980,
    }
}
/// How many samples it is, leaving out its first `skip` ms.
#[allow(dead_code)]
pub const fn samples(style: u8, skip: i32) -> usize {
    (length(style) - skip) as usize * RATE / 1000
}
/// All of it, 16 kHz, added to `out` (as long as `samples` says, and silent). `skip`: what the speaker takes to start,
/// so that it's heard as it's seen.
#[allow(dead_code)]
pub fn sound(style: u8, skip: i32, out: &mut [i16]) {
    let (own, notes) = parts(style);
    for p in own.iter().chain(notes) {
        part(p, skip, out);
    }
    if style == 2 {
        for (i, at) in FLICKER.iter().enumerate() {
            let f = if i % 2 == 0 { 440.0 } else { 587.0 };
            part(&(*at, f, f, 60, 0.13, Square), skip, out);
        }
    }
}

/// Sent, and coming in (post.rs): for each of the eight, what's heard at the end it's sent from, and at the other. (What the
/// app has of its own, a chime as the words come up and an alarm for an urgent one, is still there.)
const WINGS: [Part; 6] = [(0, 500.0, 250.0, 90, 0.07, Noise), (323, 500.0, 250.0, 90, 0.07, Noise), (645, 500.0, 250.0, 90, 0.07, Noise), (968, 500.0, 250.0, 90, 0.07, Noise), (1290, 500.0, 250.0, 90, 0.07, Noise), (1613, 500.0, 250.0, 90, 0.06, Noise)];
const fn at(p: Part, by: i32) -> Part {
    (p.0 + by, p.1, p.2, p.3, p.4, p.5)
}
const fn pop(at: i32) -> Part {
    (at, 500.0, 1500.0, 60, 0.2, Sine)
}
const fn whoosh(at: i32, up: bool, ms: i32) -> Part {
    if up { (at, 400.0, 1500.0, ms, 0.09, Noise) } else { (at, 1500.0, 400.0, ms, 0.09, Noise) }
}
const fn beep(at: i32, f: f32, ms: i32) -> Part {
    (at, f, f, ms, 0.13, Square)
}
const POSTS: [&[Part]; 36] = [
    &[whoosh(350, true, 300), (1320, 150.0, 60.0, 120, 0.3, Sine), (1320, 1200.0, 400.0, 50, 0.1, Noise), whoosh(1950, true, 380)],
    &[whoosh(250, false, 350), pop(750)],
    &[whoosh(200, true, 300), at(WINGS[0], 450), at(WINGS[1], 450), at(WINGS[2], 450), at(WINGS[3], 450), at(WINGS[4], 450)],
    &[at(WINGS[0], 100), at(WINGS[1], 100), at(WINGS[2], 100), at(WINGS[3], 100), at(WINGS[4], 100), at(WINGS[5], 100), pop(1100)],
    &[(200, 330.0, 350.0, 140, 0.12, Sine), (380, 440.0, 420.0, 140, 0.12, Sine), (560, 370.0, 400.0, 140, 0.12, Sine), (740, 520.0, 500.0, 140, 0.12, Sine), (900, 250.0, 700.0, 650, 0.09, Sine)],
    &[pop(1320)],
    &[(100, 300.0, 500.0, 700, 0.05, Noise), pop(1350), (1500, 700.0, 250.0, 260, 0.12, Noise)],
    &[(100, 300.0, 500.0, 700, 0.05, Noise), pop(1950)],
    &[whoosh(150, true, 250), (1180, 150.0, 60.0, 120, 0.3, Sine), (1180, 1200.0, 400.0, 50, 0.1, Noise)],
    &[],
    &[pop(620), (1000, 1568.0, 1568.0, 200, 0.13, Sine), (1000, 2349.0, 2349.0, 140, 0.07, Sine), (1220, 1568.0, 1568.0, 200, 0.13, Sine), (1220, 2349.0, 2349.0, 140, 0.07, Sine), (1440, 1568.0, 1568.0, 200, 0.13, Sine), (1440, 2349.0, 2349.0, 140, 0.07, Sine), (1660, 1568.0, 1568.0, 200, 0.13, Sine), (1660, 2349.0, 2349.0, 140, 0.07, Sine)],
    &[pop(300), whoosh(500, false, 400)],
    &[whoosh(200, true, 250), (700, 300.0, 900.0, 420, 0.07, Noise), (1200, 392.0, 392.0, 110, 0.22, Square), (1340, 392.0, 392.0, 110, 0.22, Square), (1480, 392.0, 392.0, 110, 0.22, Square), (1720, 523.0, 523.0, 420, 0.22, Square)],
    &[(150, 900.0, 300.0, 500, 0.09, Noise)],
    &[pop(550)],
    &[beep(100, 784.0, 80), beep(220, 880.0, 80), beep(340, 784.0, 80), beep(460, 880.0, 80), beep(580, 784.0, 80), beep(700, 880.0, 80), beep(820, 1047.0, 380)],
    // batted out of the open chat box, and in
    &[whoosh(450, true, 350), (1100, 420.0, 640.0, 80, 0.22, Sine), whoosh(1120, true, 300)],
    &[(470, 420.0, 640.0, 80, 0.22, Sine), whoosh(500, false, 300)],
    // joined ones: a letter that's batted along, and out of the end
    &[(0, 420.0, 640.0, 80, 0.22, Sine)],
    &[(0, 480.0, 730.0, 80, 0.22, Sine), whoosh(20, true, 420)],
    // each shouts louder than the one before
    &[(0, 330.0, 330.0, 150, 0.08, Square), (20, 300.0, 900.0, 160, 0.02, Noise)],
    &[(0, 350.0, 350.0, 210, 0.14, Square), (20, 500.0, 900.0, 250, 0.05, Noise)],
    &[(0, 370.0, 370.0, 270, 0.2, Square), (20, 700.0, 900.0, 340, 0.08, Noise)],
    &[(0, 390.0, 390.0, 330, 0.26, Square), (20, 900.0, 900.0, 430, 0.11, Noise)],
    // a plane that drops something, and one with a banner
    &[(100, 90.0, 130.0, 1500, 0.16, Square), (1600, 130.0, 80.0, 700, 0.08, Square), pop(1020), whoosh(1150, false, 700), pop(2950)],
    &[(200, 90.0, 140.0, 1700, 0.15, Square), (1900, 140.0, 80.0, 800, 0.08, Square)],
    // ---- the internet has gone, and it's back (nonet.rs)
    // Desert Island, it goes
    &[(0, 660.0, 660.0, 70, 0.029, Square), (250, 880.0, 880.0, 70, 0.029, Square), (500, 740.0, 740.0, 70, 0.029, Square), (750, 988.0, 988.0, 70, 0.029, Square), (1550, 900.0, 300.0, 450, 0.120, Sine), (2000, 220.0, 520.0, 140, 0.147, Square), (2600, 1500.0, 100.0, 220, 0.126, Square), (2600, 4000.0, 1000.0, 250, 0.120, Noise), (3000, 330.0, 310.0, 200, 0.050, Square), (3220, 277.0, 262.0, 350, 0.050, Square), (3900, 200.0, 300.0, 100, 0.160, Sine), (4000, 300.0, 700.0, 1600, 0.024, Noise)],
    // Desert Island, it comes back
    &[(400, 90.0, 140.0, 900, 0.084, Square), (1300, 130.0, 90.0, 700, 0.063, Square), (1200, 600.0, 900.0, 80, 0.063, Square), (2150, 300.0, 100.0, 160, 0.147, Square), (2750, 523.0, 523.0, 90, 0.084, Square), (2850, 659.0, 659.0, 90, 0.084, Square), (2950, 784.0, 784.0, 90, 0.084, Square), (3050, 1047.0, 1047.0, 300, 0.084, Square)],
    // The Lighthouse, it goes
    &[(0, 2000.0, 2000.0, 1100, 0.028, Noise), (1100, 2100.0, 2100.0, 1100, 0.028, Noise), (2200, 2200.0, 2200.0, 1100, 0.028, Noise), (3300, 1800.0, 1600.0, 1100, 0.020, Noise), (4400, 1400.0, 900.0, 900, 0.010, Noise), (1200, 300.0, 60.0, 600, 0.080, Noise), (2200, 4000.0, 200.0, 800, 0.220, Noise), (2200, 200.0, 40.0, 600, 0.126, Square), (3400, 900.0, 1100.0, 60, 0.050, Square), (4000, 2500.0, 4000.0, 120, 0.048, Noise), (4800, 98.0, 96.0, 700, 0.084, Square)],
    // The Lighthouse, it comes back
    &[(650, 1200.0, 1200.0, 50, 0.084, Square), (900, 1400.0, 1400.0, 50, 0.084, Square), (1100, 523.0, 1047.0, 250, 0.092, Square), (2100, 147.0, 147.0, 300, 0.126, Square), (2500, 147.0, 147.0, 600, 0.126, Square), (2500, 220.0, 220.0, 600, 0.084, Square)],
    // Deep Dive, it goes
    &[(200, 300.0, 600.0, 120, 0.080, Sine), (700, 400.0, 800.0, 120, 0.080, Sine), (1300, 70.0, 70.0, 250, 0.126, Square), (1600, 74.0, 74.0, 220, 0.147, Square), (1850, 78.0, 78.0, 190, 0.168, Square), (2060, 82.0, 82.0, 160, 0.189, Square), (2400, 700.0, 80.0, 220, 0.168, Square), (2400, 3000.0, 400.0, 350, 0.140, Noise), (2900, 500.0, 1400.0, 300, 0.096, Sine), (4050, 1200.0, 1200.0, 60, 0.063, Square), (4600, 400.0, 520.0, 500, 0.072, Sine)],
    // Deep Dive, it comes back
    &[(250, 1500.0, 1500.0, 30, 0.084, Square), (450, 1700.0, 1700.0, 30, 0.084, Square), (650, 1500.0, 1500.0, 30, 0.084, Square), (850, 1700.0, 1700.0, 30, 0.084, Square), (1050, 1500.0, 1500.0, 30, 0.084, Square), (2000, 1300.0, 400.0, 100, 0.147, Square), (2100, 523.0, 1047.0, 300, 0.084, Square), (2700, 659.0, 659.0, 90, 0.084, Square), (2810, 988.0, 988.0, 250, 0.084, Square)],
    // The Jungle, it goes
    &[(900, 300.0, 900.0, 500, 0.120, Sine), (1450, 900.0, 400.0, 500, 0.120, Sine), (1900, 700.0, 1200.0, 90, 0.105, Square), (2020, 800.0, 1400.0, 90, 0.105, Square), (2150, 900.0, 200.0, 150, 0.147, Square), (2150, 3000.0, 800.0, 200, 0.080, Noise), (2500, 800.0, 1300.0, 100, 0.092, Square), (2650, 900.0, 1500.0, 100, 0.092, Square), (2800, 700.0, 1100.0, 140, 0.092, Square), (3600, 1500.0, 3000.0, 300, 0.048, Noise)],
    // The Jungle, it comes back
    &[(250, 200.0, 260.0, 200, 0.096, Sine), (300, 660.0, 990.0, 200, 0.120, Sine), (1250, 900.0, 500.0, 300, 0.076, Square), (2050, 800.0, 1200.0, 90, 0.084, Square), (2550, 1800.0, 1800.0, 40, 0.126, Square), (2630, 523.0, 523.0, 90, 0.092, Square), (2730, 659.0, 659.0, 90, 0.092, Square), (2830, 784.0, 784.0, 90, 0.092, Square), (2930, 1047.0, 1047.0, 240, 0.092, Square), (3400, 500.0, 250.0, 100, 0.060, Noise), (3800, 500.0, 250.0, 100, 0.060, Noise)],
    // The Arcade, it goes
    &[(100, 520.0, 520.0, 60, 0.063, Square), (550, 660.0, 660.0, 60, 0.063, Square), (1000, 520.0, 520.0, 60, 0.063, Square), (1450, 660.0, 660.0, 60, 0.063, Square), (1950, 180.0, 160.0, 200, 0.126, Square), (2300, 1200.0, 100.0, 150, 0.126, Square), (2400, 3000.0, 3000.0, 120, 0.080, Noise), (2700, 180.0, 160.0, 200, 0.126, Square), (2900, 2000.0, 200.0, 150, 0.126, Square), (3000, 1000.0, 4000.0, 150, 0.080, Noise), (3450, 880.0, 55.0, 500, 0.147, Square)],
    // The Arcade, it comes back
    &[(600, 1800.0, 1800.0, 40, 0.126, Square), (700, 110.0, 1760.0, 400, 0.105, Square), (1200, 523.0, 523.0, 90, 0.092, Square), (1300, 659.0, 659.0, 90, 0.092, Square), (1400, 784.0, 784.0, 90, 0.092, Square), (1500, 1047.0, 1047.0, 90, 0.092, Square), (1600, 784.0, 784.0, 90, 0.092, Square), (1700, 1047.0, 1047.0, 350, 0.101, Square), (2200, 1500.0, 500.0, 150, 0.040, Noise), (2550, 1500.0, 500.0, 150, 0.040, Noise)],
];
/// The first of a joined group's: a bat, the last one's, four shouts, the plane, the banner.
#[allow(dead_code)]
pub const POST_JOINED: u8 = 18;
#[allow(dead_code)]
pub const POST_OUT: u8 = 16;
#[allow(dead_code)]
pub const POST_IN: u8 = 17;
#[allow(dead_code)]
/// The internet going (nonet.rs): this for the first, two for each: going, and coming back.
#[allow(dead_code)]
pub const NET: u8 = 26;
#[allow(dead_code)]
pub const POST: u8 = POSTS.len() as u8;
/// How long one of them is, in ms, at this speed (percent). 0: it has none.
#[allow(dead_code)]
pub fn post_ms(n: u8, pace: u8) -> i32 {
    POSTS.get(n as usize).map_or(0, |l| l.iter().map(|p| p.0 + p.3).max().unwrap_or(0)) * 100 / pace.clamp(50, 200) as i32
}
#[allow(dead_code)]
pub fn post_samples(n: u8, pace: u8, skip: i32) -> usize {
    (post_ms(n, pace) - skip).max(0) as usize * RATE / 1000
}
/// What sound `n` is made of: when it starts, its pitch at each end, how long, how loud, and what it is (0 square, 1 sine,
/// 2 noise).
#[allow(dead_code)]
pub fn post_parts(n: u8) -> impl Iterator<Item = (i32, f32, f32, i32, f32, u8)> {
    POSTS.get(n as usize).copied().unwrap_or(&[]).iter().map(|p| (p.0, p.1, p.2, p.3, p.4, p.5 as u8))
}
/// Sound `n` of them. (`out` is as long as `post_samples` says, and silent.)
#[allow(dead_code)]
pub fn post(n: u8, pace: u8, skip: i32, out: &mut [i16]) {
    let to = |ms: i32| ms * 100 / pace.clamp(50, 200) as i32;
    for p in POSTS.get(n as usize).copied().unwrap_or(&[]) {
        part(&(to(p.0), p.1, p.2, to(p.3), p.4, p.5), skip, out);
    }
}

/// The sounds while an update comes in, by number. First, the pieces of experience going in, each a note (a semitone)
/// higher than the one before. Then the egg rocking and cracking, harder each time (7), and stirring; the power's pulse,
/// one for each per cent; and its bursts (4).
pub const PIECES: u8 = 30;
pub const ROCK: u8 = PIECES;
pub const STIR: u8 = ROCK + 7;
pub const PULSE: u8 = STIR + 1;
pub const BURST: u8 = PULSE + 101;
#[allow(dead_code)]
pub const COMING: u8 = BURST + 4;

/// How long one of them is, in ms.
#[allow(dead_code)]
pub const fn coming_ms(n: u8) -> i32 {
    match n {
        0..ROCK => 150,
        ROCK..STIR => 640,
        STIR => 320,
        // quicker and quicker
        PULSE..BURST => 900 - 5 * (n - PULSE) as i32,
        _ => 800,
    }
}
#[allow(dead_code)]
pub const fn coming_samples(n: u8) -> usize {
    coming_ms(n) as usize * RATE / 1000
}
/// Sound `n` of them. (`out` is as long as `coming_samples` says, and silent.)
#[allow(dead_code)]
pub fn coming(n: u8, out: &mut [i16]) {
    let mut add = |at, from, to, ms, loud, kind| part(&(at, from, to, ms, loud, kind), 0, out);
    match n {
        0..ROCK => {
            // two quick notes, a fourth apart, from middle C up; softer as they go up, since high notes sound louder
            let f = (0..n).fold(261.63, |f, _| f * 1.059_463_1);
            let loud = 0.15 - 0.09 * n as f32 / PIECES as f32;
            add(0, f, f, 45, loud, Square);
            add(45, f * 1.335, f * 1.335, 105, loud, Square);
        }
        ROCK..STIR => {
            let k = (n - ROCK) as f32 / 6.0;
            // it rocks one way and the other, less each time...
            for i in 0..4 {
                let (a, b) = if i % 2 == 0 { (300.0, 520.0) } else { (520.0, 300.0) };
                add(i * 150, a, b, 145, (0.2 + 0.1 * k) * [1.0, 0.7, 0.45, 0.25][i as usize], Sine);
            }
            // ...and the shell goes, in more places as it gets worse
            for i in 0..3 + (n - ROCK) as i32 / 2 {
                let at = [15, 60, 85, 170, 215, 330][i as usize];
                add(at, 3400.0 - 300.0 * i as f32, 1500.0, 28, 0.3 + 0.2 * k, Noise);
                add(at, 1900.0 - 200.0 * i as f32, 700.0, 14, 0.1 + 0.06 * k, Square);
            }
        }
        STIR => {
            add(0, 300.0, 430.0, 150, 0.12, Sine);
            add(150, 430.0, 300.0, 160, 0.08, Sine);
        }
        PULSE..BURST => {
            // a hum that swells, higher and fuller as the power grows
            let k = (n - PULSE) as f32 / 100.0;
            let (f, ms) = (150.0 + 430.0 * k * k + 120.0 * k, coming_ms(n));
            add(0, f, f * 1.3, ms, 0.12 + 0.16 * k, Sine);
            add(0, f * 0.5, f * 0.65, ms, 0.02 + 0.08 * k, Square);
            add(ms / 8, 500.0 + 900.0 * k, 300.0, ms * 3 / 4, 0.03 + 0.15 * k * k, Noise);
        }
        _ => {
            let k = (n - BURST).min(3) as f32 / 3.0;
            add(0, 1500.0 + 900.0 * k, 160.0, 780, 0.18 + 0.12 * k, Noise);
            add(0, 330.0, 70.0, 520, 0.2 + 0.08 * k, Sine);
            // stones coming down
            for i in 0..2 + (n - BURST).min(3) as i32 {
                add(230 + i * 95, 900.0 - 90.0 * i as f32, 300.0, 60, 0.16 + 0.08 * k, Noise);
            }
        }
    }
}

/// Something that isn't one of those above, added to `out` (16 kHz): when it starts (ms), its pitch at each end (Hz), how
/// long it is (ms), how loud, and whether it's a square wave (0), a sine (1) or noise (2).
#[allow(dead_code)]
pub fn other(at: i32, from: f32, to: f32, ms: i32, loud: f32, kind: u8, out: &mut [i16]) {
    part(&(at, from, to, ms, loud, [Square, Sine, Noise][kind.min(2) as usize]), 0, out);
}

fn part(&(at, from, to, ms, loud, kind): &Part, skip: i32, out: &mut [i16]) {
    let start = (at - skip).max(0) as usize * RATE / 1000;
    let n = ms as usize * RATE / 1000;
    let Some(out) = out.get_mut(start..) else { return };
    let long = n as f32;
    let (mut turn, mut step, mut soft, mut gain, mut low) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut noise = 0x2545_F491u32;
    for (i, o) in out.iter_mut().take(n).enumerate() {
        let x = i as f32 / long;
        if i % 64 == 0 {
            // from one pitch to the other by equal steps up the keyboard: between the straight way and its mirror image
            let f = root((from + (to - from) * x) * (from * to / (to + (from - to) * x)));
            step = f / RATE as f32;
            // (noise is only let through below its pitch)
            soft = 2.0 / (RATE as f32 / (2.0 * f) + 1.0);
            gain = 0.6 * root((2.0 - soft) / soft);
        }
        turn += step;
        if turn >= 1.0 {
            turn -= 1.0;
        }
        let v = match kind {
            Square => if turn < 0.5 { 0.45 } else { -0.45 },
            Sine => {
                let (t, s) = if turn < 0.5 { (turn, 16.0) } else { (turn - 0.5, -16.0) };
                let p = t * (0.5 - t);
                s * p * (0.775 + 3.6 * p)
            }
            Noise => {
                noise ^= noise << 13;
                noise ^= noise >> 17;
                noise ^= noise << 5;
                low += soft * (noise as i32 as f32 / 2_147_483_648.0 - low);
                low * gain
            }
        };
        // (4 ms to come and go, so it doesn't click)
        let edge = (i.min(n - i) as f32 / 64.0).min(1.0);
        *o = (*o as i32 + (v * edge * loud * (1.0 - 0.6 * x) * 50_000.0) as i32).clamp(-32_000, 32_000) as i16;
    }
}
fn root(x: f32) -> f32 {
    let y = f32::from_bits((x.to_bits() >> 1) + 0x1FBD_1DF5);
    let y = 0.5 * (y + x / y);
    0.5 * (y + x / y)
}
