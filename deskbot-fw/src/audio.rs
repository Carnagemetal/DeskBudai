//! Microphones and speaker, both on I2S0. Which pins, and which of these it is, is up to the board (board.rs).
//!
//! With sound chips (`board::CODECS`):
//! - Mics: the ES7210 ADC on I2C 0x40.
//! - Speaker: the ES8311 codec on I2C 0x18, and an amplifier with a switch.
//!
//! Without: an INMP441 microphone and a MAX98357A amplifier straight on the I2S wires. They want 32 bits a sample (64 bit
//! clocks a frame) and no MCLK, and the volume is worked out here.
//!
//! The ESP32-S3 is the I2S master at 16 kHz, 16-bit stereo, with a 4.096 MHz MCLK (256 x fs). The
//! transmitter drives the shared bit and word clocks and the receiver follows them (esp-hal's
//! "signal loopback"), so the transmitter always runs, sending silence when there is nothing to play.
//! While the UI holds `RECORDING` on, the two mics are mixed to mono and sent to the network side in
//! ~64 ms chunks of little-endian PCM.
//!
//! The ES7210 and ES8311 register sequences follow Espressif's esp_codec_dev drivers (Apache-2.0).

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicU8, Ordering::Relaxed};

use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use crate::board::{self, Wires};
use crate::face::chimes;
use esp_hal::{
    Blocking,
    gpio::Output,
    i2s::master::{Channels, DataFormat, I2s, TdmConfig, UnitConfig},
    time::Rate,
};
use esp_println::println;

pub const ES7210_ADDR: u8 = 0x40;
pub const ES8311_ADDR: u8 = 0x18;
pub const SAMPLE_RATE: u32 = 16_000;

/// The UI turns this on while you hold the screen to talk (or after "Hey Desk bot").
pub static RECORDING: AtomicBool = AtomicBool::new(false);
/// Listen out for "Hey Desk bot": while nothing else is going on, short bursts of speech are sent
/// to the bridge to be checked. Quiet and background noise never leave the board.
pub static AMBIENT: AtomicBool = AtomicBool::new(false);
/// This recording was started by the wake word, so it ends by itself when you stop talking.
pub static HANDSFREE: AtomicBool = AtomicBool::new(false);
/// Set when a hands-free recording has heard you stop talking (the UI then sends the question).
pub static END_OF_SPEECH: AtomicBool = AtomicBool::new(false);
/// Whether any speech has been heard in the current recording.
pub static SPOKE: AtomicBool = AtomicBool::new(false);
/// Recent loudness 0..=1000, for the listening screen's level meter.
pub static LEVEL: AtomicU16 = AtomicU16::new(0);
/// Mono PCM chunks on their way to the bridge: room for 8 s, so a busy moment (or the 0.7 s burst
/// of pre-roll at the start) never drops any. Only if that fills are chunks dropped.
pub static CHUNKS: Channel<CriticalSectionRawMutex, Vec<u8>, 128> = Channel::new();

/// Speech from the bridge to play: 16 kHz mono 16-bit little-endian PCM (room for 6.4 s). The
/// network side never waits for room here: if it is ever full, speech is dropped instead, so the
/// network side keeps reading messages whatever the speaker is doing.
pub static PLAY: Channel<CriticalSectionRawMutex, Vec<u8>, 64> = Channel::new();
/// The bridge is sending speech (between "say on" and "say off").
pub static SAY_OPEN: AtomicBool = AtomicBool::new(false);
/// The answer is being heard on the PC's speakers: play the speech silently here (the face still
/// talks along and the mics stay muted while it's heard), sound cues as usual.
pub static SPEECH_QUIET: AtomicBool = AtomicBool::new(false);
/// Something is coming out of the speaker (speech or a sound cue).
pub static SPEAKING: AtomicBool = AtomicBool::new(false);
/// Loudness of what the speaker is playing, 0..=1000, for the face.
pub static SPK_LEVEL: AtomicU16 = AtomicU16::new(0);
/// Stop speaking now: drop what is queued and ignore speech until the next "say on".
pub static HUSH: AtomicBool = AtomicBool::new(false);
/// A short sound to play (one of the `CUE_` values), 0 = none.
pub static CUE: AtomicU8 = AtomicU8::new(0);
pub const CUE_LISTEN: u8 = 1;
pub const CUE_SENT: u8 = 2;
pub const CUE_ERROR: u8 = 3;
pub const CUE_HELLO: u8 = 4;
pub const CUE_TICK: u8 = 5;
pub const CUE_BYE: u8 = 6;
/// a timer has finished, or an alarm is going off
pub const CUE_DONE: u8 = 7;
/// listening again for a follow-up question: what's chosen for that, else what's heard when it starts listening
pub const CUE_FOLLOW: u8 = 8;
/// the confetti pops: the clip the bridge sent for it, over any speech
pub const CUE_PARTY: u8 = 9;
/// updated: a fanfare for each of the ways to show it (fanfare.rs), 1 to 3
pub const CUE_UPDATED: [u8; 3] = [10, 13, 14];
/// knocking on the glass: something is coming up, and it's due
pub const CUE_KNOCK: u8 = 11;
pub const CUE_KNOCK_HARD: u8 = 12;
/// an update coming in: this and all the numbers after it are one of the sounds that go with that (fanfare::coming)
pub const CUE_COMING: u8 = 15;
/// something sent, or coming in: this and the numbers after it are its sounds (fanfare::post), and how fast they go (percent)
pub const CUE_POST: u8 = 160;
pub static POST_PACE: AtomicU8 = AtomicU8::new(100);
/// a reminder, or something else to tell you
pub const CUE_NOTICE: u8 = 200;
/// a message or a page has come: always the same
pub const CUE_CHIME: u8 = 201;
/// an urgent message from somebody at home: a knock, whatever is chosen for knocking
pub const CUE_ALERT: u8 = 202;
/// a sound played from the app, to hear what it's like
pub const CUE_TRY: u8 = 203;

/// Where each kind of sound plays, set by the bridge: on the bot, on the PC, or both.
pub const ROUTE_BOT: u8 = 0;
pub const ROUTE_PC: u8 = 1;
/// the listening and follow-up sounds
pub static ROUTE_LISTEN: AtomicU8 = AtomicU8::new(ROUTE_BOT);
/// every other cue (sent, error, hello, tick, bye, timer done)
pub static ROUTE_ALERT: AtomicU8 = AtomicU8::new(ROUTE_BOT);

fn is_listen(c: u8) -> bool {
    c == CUE_LISTEN || c == CUE_FOLLOW
}
fn route_of(c: u8) -> u8 {
    if c == CUE_TRY {
        return ROUTE_BOT;
    }
    if is_listen(c) { ROUTE_LISTEN.load(Relaxed) } else { ROUTE_ALERT.load(Relaxed) }
}

/// Quiet hours, as the bridge sent them. They end by themselves, so a bot whose PC is asleep isn't quiet for good.
/// When they end, in seconds since it started (0: not on); what makes no sound (`MUTE_*`); how loud the rest may be, percent.
static QUIET_UNTIL: AtomicU32 = AtomicU32::new(0);
static QUIET_MUTE: AtomicU8 = AtomicU8::new(0);
static QUIET_VOL: AtomicU8 = AtomicU8::new(100);
/// the little sounds, knocks for an alert, a timer or an alarm; and whether the screen is dimmer too
pub const MUTE_CUES: u8 = 1;
pub const MUTE_KNOCK: u8 = 2;
pub const MUTE_ALARMS: u8 = 4;
pub const QUIET_DIM: u8 = 8;

/// `secs`: how long from now, 0 to end them.
pub fn set_quiet(secs: u32, mute: u8, vol: u8) {
    QUIET_MUTE.store(mute, Relaxed);
    QUIET_VOL.store(vol.min(100), Relaxed);
    QUIET_UNTIL.store(if secs == 0 { 0 } else { up().saturating_add(secs) }, Relaxed);
}
fn up() -> u32 {
    (crate::net::ms() / 1000) as u32
}
pub fn quiet() -> bool {
    up() < QUIET_UNTIL.load(Relaxed)
}
/// The most it may be turned up to now, percent, and whether the screen is to be dim.
pub fn quiet_now() -> (u8, bool) {
    if quiet() { (QUIET_VOL.load(Relaxed), QUIET_MUTE.load(Relaxed) & QUIET_DIM != 0) } else { (100, false) }
}
/// Is this sound held back now?
fn held(c: u8) -> bool {
    let m = match c {
        // (an urgent message, and one tried from the app: the bridge has said they may)
        CUE_ALERT | CUE_TRY => return false,
        CUE_KNOCK | CUE_KNOCK_HARD | CUE_NOTICE => MUTE_KNOCK,
        CUE_DONE => MUTE_ALARMS,
        _ => MUTE_CUES,
    };
    quiet() && QUIET_MUTE.load(Relaxed) & m != 0
}

/// Play a sound cue (replaces one that hasn't started yet). If it's heard on the PC, the bridge is
/// told so it plays it there; here it still plays (silently, if only the PC should be heard) so the
/// mics stay muted while it sounds.
pub fn cue(c: u8) {
    if c == CUE_TICK {
        crate::haptic::tap();
    }
    if !held(c) {
        play_cue(c, "");
    }
}
/// The same for one the bridge asked for: it has seen to the quiet hours already.
pub fn cue_through(c: u8) {
    use crate::haptic;
    match c {
        CUE_DONE => haptic::alert(haptic::ALARM),
        CUE_ERROR | CUE_NOTICE => haptic::alert(haptic::ALERT),
        CUE_CHIME => haptic::alert(haptic::DONE),
        _ => {}
    }
    play_cue(c, if quiet() { ",\"ok\":1" } else { "" });
}
fn play_cue(c: u8, ok: &str) {
    if CUES_ON.load(Relaxed) && how(c) != chimes::NONE {
        CUE.store(c, Relaxed);
        if route_of(c) != ROUTE_BOT {
            crate::net::send(crate::net::Cmd::Raw(alloc::format!("{{\"t\":\"cue\",\"c\":{c}{ok}}}")));
        }
    }
}
/// Something sent, or coming in.
pub fn cue_post(n: u8, pace: u8) {
    if !held(CUE_POST) && crate::face::fanfare::post_ms(n, pace) > 0 {
        POST_PACE.store(pace, Relaxed);
        play_cue(CUE_POST + n, &alloc::format!(",\"p\":{pace}"));
    }
}
/// Play this one on the bot even if the small sounds are switched off: an alert from somebody at home.
pub fn cue_always(c: u8) {
    if CUES_ON.load(Relaxed) {
        cue_through(c)
    } else {
        crate::haptic::alert(crate::haptic::ALERT);
        CUE.store(c, Relaxed)
    }
}
type Clip = Option<alloc::sync::Arc<crate::model::BigVec<i16>>>;

/// What's chosen in the app for each thing there's a choice for (chimes.rs), and which of your own sounds that is.
struct Chosen {
    how: [u8; chimes::SLOTS],
    id: [u32; chimes::SLOTS],
    /// the bridge has said
    said: bool,
    /// your own sounds that are here, by number
    clips: Vec<(u32, Clip)>,
    /// one that's on its way in: its number, its samples so far, and how many there'll be
    coming: Option<(u32, crate::model::BigVec<i16>, usize)>,
    /// one to hear from the app, whatever is chosen, and whether it's still to be played
    try_how: u8,
    try_id: u32,
    try_due: bool,
}
static CHOSEN: embassy_sync::blocking_mutex::Mutex<CriticalSectionRawMutex, core::cell::RefCell<Chosen>> =
    embassy_sync::blocking_mutex::Mutex::new(core::cell::RefCell::new(Chosen {
        how: chimes::AT_FIRST,
        id: [0; chimes::SLOTS],
        said: false,
        clips: Vec::new(),
        coming: None,
        try_how: chimes::USUAL,
        try_id: 0,
        try_due: false,
    }));
/// The longest sound there is: 6 s, and a little.
const LONGEST: usize = SAMPLE_RATE as usize * 13 / 2;

fn chosen<T>(f: impl FnOnce(&mut Chosen) -> T) -> T {
    CHOSEN.lock(|c| f(&mut c.borrow_mut()))
}
/// What's chosen for cue `c`.
fn how(c: u8) -> u8 {
    chimes::slot(c).map_or(chimes::USUAL, |n| chosen(|s| s.how[n]))
}
/// Ask the bridge for these of your own sounds.
fn need(ids: &[u32]) {
    if !ids.is_empty() {
        crate::net::send(crate::net::Cmd::Raw(alloc::format!("{{\"t\":\"sounds_need\",\"ids\":{ids:?}}}")));
    }
}
/// The bridge says what's chosen. Your own sounds that aren't wanted any more go, and those that aren't here are asked for.
/// (`_ms`: how long each is, for the Companion)
pub fn set_sounds(how: [u8; chimes::SLOTS], id: [u32; chimes::SLOTS], _ms: [u32; chimes::SLOTS]) {
    let mut gone: Vec<(u32, Clip)> = Vec::new();
    let ids = chosen(|s| {
        (s.how, s.id, s.said) = (how, id, true);
        let wanted = |i: u32| id.contains(&i);
        let mut n = 0;
        while n < s.clips.len() {
            if wanted(s.clips[n].0) { n += 1 } else { gone.push(s.clips.swap_remove(n)) }
        }
        let mut ids: Vec<u32> = Vec::new();
        for (h, i) in how.iter().zip(id) {
            if *h == chimes::OWN && !ids.contains(&i) && !s.clips.iter().any(|c| c.0 == i) {
                ids.push(i);
            }
        }
        ids
    });
    drop(gone);
    need(&ids);
}
/// Play this now, whatever is chosen: "Play on" in the app. The usual sound is that of `slot`.
pub fn try_sound(how: u8, id: u32, slot: usize) {
    if how == chimes::USUAL {
        const CUES: [u8; chimes::SLOTS] = [CUE_LISTEN, CUE_FOLLOW, CUE_SENT, CUE_ERROR, CUE_HELLO, CUE_DONE, CUE_NOTICE, CUE_KNOCK, CUE_PARTY, CUE_BYE];
        return cue_always(CUES[slot.min(chimes::SLOTS - 1)]);
    }
    let here = chosen(|s| {
        (s.try_how, s.try_id) = (how, id);
        let here = how != chimes::OWN || s.clips.iter().any(|c| c.0 == id);
        s.try_due = !here;
        here
    });
    if here { CUE.store(CUE_TRY, Relaxed) } else { need(&[id]) }
}
/// A piece of one of your own sounds: its number, how many bytes it is altogether, where this piece goes, and the piece
/// (16-bit little-endian samples).
pub fn sound_piece(d: &[u8]) {
    if d.len() < 14 {
        return;
    }
    let n = |i: usize| u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]);
    let (id, all, at, pcm) = (n(0), n(4) as usize / 2, n(8) as usize / 2, &d[12..]);
    if all == 0 || all > LONGEST {
        return;
    }
    let mut coming = chosen(|s| s.coming.take());
    if at == 0 {
        // (the one before goes first, to make room)
        drop(coming.take());
        let mut v = crate::model::BigVec::new_in(crate::model::BigMem);
        if v.try_reserve_exact(all).is_err() {
            println!("speaker: no room for a sound");
            return;
        }
        coming = Some((id, v, all));
    }
    // (a piece that doesn't follow on: the whole of it is given up)
    let Some((_, mut v, _)) = coming.filter(|c| c.0 == id && c.2 == all && c.1.len() == at && at + pcm.len() / 2 <= all) else { return };
    v.extend(pcm.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])));
    if v.len() < all {
        return chosen(|s| s.coming = Some((id, v, all)));
    }
    let clip = alloc::sync::Arc::new(v);
    let play = chosen(|s| {
        s.clips.retain(|c| c.0 != id);
        s.clips.push((id, Some(clip)));
        // (one that was only tried goes when another is)
        let keep = s.id;
        let tried = s.try_id;
        s.clips.retain(|c| c.0 == tried || keep.contains(&c.0));
        s.try_id == id && core::mem::take(&mut s.try_due)
    });
    println!("speaker: a sound of your own received ({} ms)", all as u32 * 1000 / SAMPLE_RATE);
    if play {
        CUE.store(CUE_TRY, Relaxed);
    }
}
/// The bridge has said what's chosen for cue `c`, and it can be played.
pub fn sound_ready(c: u8) -> bool {
    let Some(n) = chimes::slot(c) else { return true };
    chosen(|s| s.said && (s.how[n] != chimes::OWN || s.clips.iter().any(|x| x.0 == s.id[n])))
}
/// The sound chosen for cue `c`, if it's one of its own. None: the usual one (also while a sound of yours isn't here).
fn picked(c: u8) -> Clip {
    let slot = chimes::slot(c);
    let (how, id) = if c == CUE_TRY { chosen(|s| (s.try_how, s.try_id)) } else { slot.map(|n| chosen(|s| (s.how[n], s.id[n])))? };
    match how {
        chimes::OWN => chosen(|s| s.clips.iter().find(|x| x.0 == id).and_then(|x| x.1.clone())),
        chimes::CHEERS..chimes::OWN => PARTY_PCM.lock(|p| p.borrow().get((how - chimes::CHEERS) as usize).cloned().flatten()),
        chimes::MADE..chimes::CHEERS => {
            let slot = slot.unwrap_or(chimes::LISTEN);
            own_clip(chimes::samples(how, slot), |v| chimes::sound(how, slot, v))
        }
        _ => None,
    }
}

/// What's heard as the confetti pops: the applause, the chime and the cheer.
static PARTY_PCM: embassy_sync::blocking_mutex::Mutex<CriticalSectionRawMutex, core::cell::RefCell<[Clip; 3]>> =
    embassy_sync::blocking_mutex::Mutex::new(core::cell::RefCell::new([None, None, None]));
/// Which of them it is this time; 3 is none.
pub static PARTY_SOUND: AtomicU8 = AtomicU8::new(0);
/// Keep one of them: which it is, then its samples.
pub fn set_party_clip(d: &[u8]) {
    let Some((&n, bytes)) = d.split_first().filter(|x| *x.0 < 3) else { return };
    // the old one goes first, to make room
    PARTY_PCM.lock(|c| c.borrow_mut()[n as usize] = None);
    let mut v = crate::model::BigVec::new_in(crate::model::BigMem);
    if v.try_reserve_exact(bytes.len() / 2).is_err() {
        println!("speaker: no room for party sound {}", n);
        return;
    }
    v.extend(bytes.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])));
    PARTY_PCM.lock(|c| c.borrow_mut()[n as usize] = Some(alloc::sync::Arc::new(v)));
}

/// A sound of `n` samples worked out here by `make`: the taps of a knock (75 KB in PSRAM for as long as it plays), or the
/// fanfare for an update (up to 200 KB).
fn own_clip(n: usize, make: impl FnOnce(&mut [i16])) -> Clip {
    let mut v = crate::model::BigVec::new_in(crate::model::BigMem);
    if v.try_reserve_exact(n).is_err() {
        println!("speaker: no room for a sound");
        return None;
    }
    v.resize(n, 0);
    make(&mut v);
    Some(alloc::sync::Arc::new(v))
}

/// How long a pause ends a burst of speech sent for the wake-word check.
const WAKE_QUIET_MS: u32 = 320;
pub static CUES_ON: AtomicBool = AtomicBool::new(true);
/// How readily a sound is taken for speech, 0..=100, and which microphone is listened to (0 both, 1 left, 2 right).
pub static SENS: AtomicU8 = AtomicU8::new(50);
pub static MIC: AtomicU8 = AtomicU8::new(0);

/// Speech still arriving after a hush is thrown away until the bridge starts a new answer.
pub static SPEECH_DROP: AtomicBool = AtomicBool::new(false);

/// Stop any speech now.
pub fn hush() {
    HUSH.store(true, Relaxed);
    SPEECH_DROP.store(true, Relaxed);
    SAY_OPEN.store(false, Relaxed);
}

fn w(i2c: &mut Wires, reg: u8, val: u8) -> bool {
    i2c.write(ES7210_ADDR, &[reg, val]).is_ok()
}
fn r(i2c: &mut Wires, reg: u8) -> Option<u8> {
    let mut b = [0u8];
    i2c.write_read(ES7210_ADDR, &[reg], &mut b).ok().map(|_| b[0])
}
fn upd(i2c: &mut Wires, reg: u8, mask: u8, val: u8) -> bool {
    match r(i2c, reg) {
        Some(v) => w(i2c, reg, (v & !mask) | (val & mask)),
        None => false,
    }
}

/// Set up the ES7210 as an I2S slave with mics 1 and 2, 16-bit Philips I2S, about 30 dB of gain.
/// Call once MCLK is running. Returns false if the chip didn't answer.
#[inline(never)]
pub fn es7210_init(i2c: &mut Wires, gain_db: u8) -> bool {
    let mut ok = true;
    // reset, clocks off while configuring, state-machine timing, high-pass filters
    for (reg, val) in [(0x00, 0xFF), (0x00, 0x41), (0x01, 0x3F), (0x09, 0x30), (0x0A, 0x30), (0x23, 0x2A), (0x22, 0x0A), (0x20, 0x0A), (0x21, 0x2A)] {
        ok &= w(i2c, reg, val);
    }
    ok &= upd(i2c, 0x08, 0x01, 0x00); // slave mode: the ESP32-S3 drives the clocks
    // analog power, mic bias 2.87 V for mics 1-2 and 3-4, oversampling, main clock
    for (reg, val) in [(0x40, 0x43), (0x41, 0x70), (0x42, 0x70), (0x07, 0x20), (0x02, 0xC1)] {
        ok &= w(i2c, reg, val);
    }
    ok &= select_mics(i2c, gain_db);
    ok &= w(i2c, 0x12, 0x00); // two mics: plain I2S, not TDM
    // serial port: 16-bit samples, Philips I2S
    if let Some(v) = r(i2c, 0x11) {
        ok &= w(i2c, 0x11, (v & 0x1C) | 0x60);
    } else {
        ok = false;
    }
    // start
    let clocks = r(i2c, 0x01).unwrap_or(0x34);
    for (reg, val) in [(0x01, clocks), (0x06, 0x00), (0x40, 0x43), (0x47, 0x08), (0x48, 0x08), (0x49, 0x08), (0x4A, 0x08)] {
        ok &= w(i2c, reg, val);
    }
    ok &= select_mics(i2c, gain_db);
    for (reg, val) in [(0x40, 0x43), (0x00, 0x71), (0x00, 0x41)] {
        ok &= w(i2c, reg, val);
    }
    ok
}

fn w8(i2c: &mut Wires, reg: u8, val: u8) -> bool {
    i2c.write(ES8311_ADDR, &[reg, val]).is_ok()
}
fn r8(i2c: &mut Wires, reg: u8) -> Option<u8> {
    let mut b = [0u8];
    i2c.write_read(ES8311_ADDR, &[reg], &mut b).ok().map(|_| b[0])
}

/// Speaker volume as the ES8311 DAC register: 0x00 = -95.5 dB, 0xBF = 0 dB, 0xFF = +32 dB (0.5 dB steps).
pub const SPEAKER_VOLUME: u8 = 0xB4; // -5.5 dB: the amplifier is loud on a small speaker
/// Quietest and loudest settings the volume buttons can reach (-32 dB and +6 dB).
pub const VOLUME_MIN: u8 = 0x7F;
pub const VOLUME_MAX: u8 = 0xCB;

/// How loud samples go to an amplifier with no volume of its own, of 32768.
static GAIN: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(32768);

/// Change the speaker volume (the ES8311 DAC volume register, see SPEAKER_VOLUME).
pub fn set_volume(i2c: &mut Wires, v: u8) -> bool {
    if !board::CODECS {
        // no chip to turn down: every sample is, half a dB a step as there, with the loudest at full
        let db = (v.clamp(VOLUME_MIN, VOLUME_MAX) as f32 - VOLUME_MAX as f32) / 2.0;
        GAIN.store((libm::powf(10.0, db / 20.0) * 32768.0) as u32, Relaxed);
        return true;
    }
    w8(i2c, 0x32, v.clamp(VOLUME_MIN, VOLUME_MAX))
}

/// Set up the ES8311 for playback only: I2S slave, 16-bit Philips I2S, 16 kHz from a 4.096 MHz MCLK.
/// This is esp_codec_dev's open, set_fs and enable sequence for that case. Call once MCLK is running.
/// Returns false if the chip didn't answer.
#[inline(never)]
pub fn es8311_init(i2c: &mut Wires) -> bool {
    let mut ok = true;
    let upd = |i2c: &mut Wires, reg: u8, f: &dyn Fn(u8) -> u8| match r8(i2c, reg) {
        Some(v) => w8(i2c, reg, f(v)),
        None => false,
    };
    // ---- open ----
    if r8(i2c, 0x0D) != Some(0xFA) {
        ok &= w8(i2c, 0x0D, 0xFA);
    }
    // better I2C noise immunity; written twice because the first write sometimes fails
    let _ = w8(i2c, 0x44, 0x08);
    ok &= w8(i2c, 0x44, 0x08);
    for (reg, val) in [(0x01, 0x30), (0x02, 0x00), (0x03, 0x10), (0x16, 0x24), (0x04, 0x10), (0x05, 0x00), (0x0B, 0x00), (0x0C, 0x00), (0x10, 0x1F), (0x11, 0x7F), (0x00, 0x80)] {
        ok &= w8(i2c, reg, val);
    }
    ok &= upd(i2c, 0x00, &|v| v & 0xBF); // slave: the ESP32-S3 drives the clocks
    ok &= w8(i2c, 0x01, 0x3F); // internal clock from the MCLK pin, not inverted
    ok &= upd(i2c, 0x06, &|v| v & !0x20); // bit clock not inverted
    for (reg, val) in [(0x13, 0x10), (0x1B, 0x0A), (0x1C, 0x6A), (0x44, 0x08)] {
        ok &= w8(i2c, reg, val);
    }
    // ---- format: 16-bit, Philips I2S ----
    ok &= upd(i2c, 0x09, &|v| (v | 0x0C) & 0xFC);
    ok &= upd(i2c, 0x0A, &|v| (v | 0x0C) & 0xFC);
    // ---- clocks for 16 kHz from 4.096 MHz: pre_div 1, mult 1, adc/dac div 1, fs_mode 0,
    // lrck 0x00ff, bclk_div 4, adc_osr 0x10, dac_osr 0x20 (esp_codec_dev's coeff_div row) ----
    ok &= upd(i2c, 0x02, &|v| v & 0x07);
    ok &= w8(i2c, 0x05, 0x00);
    ok &= upd(i2c, 0x03, &|v| (v & 0x80) | 0x10);
    ok &= upd(i2c, 0x04, &|v| (v & 0x80) | 0x20);
    ok &= upd(i2c, 0x07, &|v| v & 0xC0);
    ok &= w8(i2c, 0x08, 0xFF);
    ok &= upd(i2c, 0x06, &|v| (v & 0xE0) | 0x03);
    // ---- start (DAC) ----
    ok &= w8(i2c, 0x00, 0x80);
    ok &= w8(i2c, 0x01, 0x3F);
    ok &= upd(i2c, 0x09, &|v| v & 0xBF);
    ok &= upd(i2c, 0x0A, &|v| v & 0xBF);
    for (reg, val) in [(0x17, 0xBF), (0x0E, 0x02), (0x12, 0x00), (0x14, 0x1A)] {
        ok &= w8(i2c, reg, val);
    }
    ok &= upd(i2c, 0x14, &|v| v & !0x40); // analogue mic, not a digital one
    for (reg, val) in [(0x0D, 0x01), (0x15, 0x40), (0x37, 0x08), (0x45, 0x00)] {
        ok &= w8(i2c, reg, val);
    }
    ok &= upd(i2c, 0x31, &|v| v & 0x9F); // unmute
    ok &= w8(i2c, 0x32, SPEAKER_VOLUME);
    ok
}

/// Power and route mics 1 and 2, mics 3 and 4 off. Gain in dB: 0 to 30 in 3 dB steps, then 33,
/// 34.5, 36 and 37.5 (pass 37 or more for the maximum).
fn select_mics(i2c: &mut Wires, gain_db: u8) -> bool {
    let gain = match gain_db {
        0..=32 => gain_db / 3,
        33 => 11,
        34 | 35 => 12,
        36 => 13,
        _ => 14,
    } & 0x0F;
    let mut ok = true;
    for reg in 0x43..=0x46 {
        ok &= upd(i2c, reg, 0x10, 0x00);
    }
    ok &= w(i2c, 0x4B, 0xFF);
    ok &= w(i2c, 0x4C, 0xFF);
    ok &= upd(i2c, 0x01, 0x0B, 0x00); // clocks for ADC 1-2 on
    ok &= w(i2c, 0x4B, 0x00); // mic 1-2 bias, ADC and PGA on
    for reg in [0x43, 0x44] {
        ok &= upd(i2c, reg, 0x10, 0x10);
        ok &= upd(i2c, reg, 0x0F, gain);
    }
    ok
}

/// Build I2S0 with both halves: the transmitter (speaker) drives the shared clocks and the receiver
/// (mics) follows them. MCLK starts as soon as this runs, so the codecs can be set up after it.
///
/// Blocking mode on purpose: the async switch (`into_async`) was miscompiled in one build and crashed
/// at start-up, so the audio task polls the DMA buffers on a timer instead. Kept out of line for the
/// same reason.
#[inline(never)]
#[allow(dead_code, clippy::too_many_arguments)]
pub fn i2s_duplex(
    i2s0: esp_hal::peripherals::I2S0<'static>,
    dma: esp_hal::peripherals::DMA_CH1<'static>,
    mclk: esp_hal::peripherals::GPIO42<'static>,
    bclk: esp_hal::peripherals::GPIO9<'static>,
    ws: esp_hal::peripherals::GPIO45<'static>,
    din: esp_hal::peripherals::GPIO10<'static>,
    dout: esp_hal::peripherals::GPIO8<'static>,
) -> Option<(Rx, Tx)> {
    let cfg = TdmConfig::new_tdm_philips()
        .with_sample_rate(Rate::from_hz(SAMPLE_RATE))
        .with_data_format(DataFormat::Data16Channel16)
        .with_channels(Channels::STEREO)
        .with_signal_loopback(true);
    let i2s = match I2s::new(i2s0, dma, cfg) {
        Ok(i) => i,
        Err(e) => {
            println!("I2S setup failed: {:?}", e);
            return None;
        }
    };
    let i2s = i2s.with_mclk(mclk);
    let tx = i2s.i2s_tx.with_bclk(bclk).with_ws(ws).with_dout(dout).build();
    let rx = i2s.i2s_rx.with_din(din).build();
    Some((rx, tx))
}

/// The same for a microphone and an amplifier with no sound chips: 32 bits a sample on the wires. What's played is still
/// 16 bits in memory; what's heard is all 32.
#[inline(never)]
#[allow(dead_code)]
pub fn i2s_direct(
    i2s0: esp_hal::peripherals::I2S0<'static>,
    dma: esp_hal::peripherals::DMA_CH1<'static>,
    bclk: impl esp_hal::gpio::interconnect::PeripheralOutput<'static>,
    ws: impl esp_hal::gpio::interconnect::PeripheralOutput<'static>,
    din: impl esp_hal::gpio::interconnect::PeripheralInput<'static>,
    dout: impl esp_hal::gpio::interconnect::PeripheralOutput<'static>,
) -> Option<(Rx, Tx)> {
    let unit = |f| UnitConfig::new_tdm_philips().with_sample_rate(Rate::from_hz(SAMPLE_RATE)).with_channels(Channels::STEREO).with_data_format(f);
    let cfg = TdmConfig::new_tdm_philips()
        .with_tx_config(unit(DataFormat::Data32Channel16))
        .with_rx_config(unit(DataFormat::Data32Channel32))
        .with_signal_loopback(true);
    let i2s = match I2s::new(i2s0, dma, cfg) {
        Ok(i) => i,
        Err(e) => {
            println!("I2S setup failed: {:?}", e);
            return None;
        }
    };
    let tx = i2s.i2s_tx.with_bclk(bclk).with_ws(ws).with_dout(dout).build();
    let rx = i2s.i2s_rx.with_din(din).build();
    Some((rx, tx))
}

/// Which of its two places in a frame the microphone talks in (its L/R pin decides), and whether there's one at all. A real
/// one is never quite silent, so nearly every sample differs from the one before; with none, they're all 0.
struct Finder {
    last: [i32; 2],
    moved: [u32; 2],
    n: u32,
    /// after this much of it: the first quarter of a second is silence as it starts
    skip: u32,
    slot: Option<usize>,
}
impl Finder {
    const LOOK: u32 = SAMPLE_RATE / 4;
    fn new() -> Self {
        Finder { last: [0; 2], moved: [0; 2], n: 0, skip: SAMPLE_RATE / 2, slot: None }
    }
    /// One frame's sample, as loud as one from the ES7210. Until it's found: silence.
    fn sample(&mut self, f: &[u8]) -> f32 {
        let v = [i32::from_le_bytes([f[0], f[1], f[2], f[3]]), i32::from_le_bytes([f[4], f[5], f[6], f[7]])];
        if let Some(s) = self.slot {
            return v[s] as f32 / 65536.0 * board::MIC_GAIN;
        }
        if self.skip > 0 {
            self.skip -= 1;
            return 0.0;
        }
        for i in 0..2 {
            self.moved[i] += (v[i] != self.last[i]) as u32;
        }
        self.last = v;
        self.n += 1;
        if self.n == Self::LOOK {
            let best = (self.moved[1] > self.moved[0]) as usize;
            if self.moved[best] > Self::LOOK / 2 {
                self.slot = Some(best);
                crate::has_part(board::MIC, true);
                println!("mic: found, in the {} place. Hold BOOT to talk", ["left", "right"][best]);
            }
            (self.n, self.moved) = (0, [0; 2]);
        }
        0.0
    }
}

/// Test mode: the receiver alone as the clock master, as before the speaker was added.
#[inline(never)]
#[allow(dead_code)]
pub fn i2s_rx_only(
    i2s0: esp_hal::peripherals::I2S0<'static>,
    dma: esp_hal::peripherals::DMA_CH1<'static>,
    mclk: esp_hal::peripherals::GPIO42<'static>,
    bclk: esp_hal::peripherals::GPIO9<'static>,
    ws: esp_hal::peripherals::GPIO45<'static>,
    din: esp_hal::peripherals::GPIO10<'static>,
) -> Option<Rx> {
    let cfg = TdmConfig::new_tdm_philips()
        .with_sample_rate(Rate::from_hz(SAMPLE_RATE))
        .with_data_format(DataFormat::Data16Channel16)
        .with_channels(Channels::STEREO);
    let i2s = I2s::new(i2s0, dma, cfg).ok()?.with_mclk(mclk);
    core::mem::forget(i2s.i2s_tx);
    Some(i2s.i2s_rx.with_bclk(bclk).with_ws(ws).with_din(din).build())
}

pub type Rx = esp_hal::i2s::master::I2sRx<'static, Blocking>;
pub type Tx = esp_hal::i2s::master::I2sTx<'static, Blocking>;
type Buf = esp_hal::dma::DmaRxStreamBuf;
type TxBuf = esp_hal::dma::DmaTxStreamBuf;
type TxTransfer = esp_hal::i2s::master::I2sTxDmaTransfer<'static, Blocking, TxBuf>;

fn start_tx(parts: &mut Option<(Tx, TxBuf)>) -> Option<TxTransfer> {
    let (tx, buf) = parts.take()?;
    match tx.write(buf) {
        Ok(t) => Some(t),
        Err((e, tx, buf)) => {
            println!("speaker: can't start I2S: {:?}", e);
            *parts = Some((tx, buf));
            None
        }
    }
}

/// A sound cue: notes of (frequency in Hz, length in ms); 0 Hz is a rest.
fn cue_notes(c: u8) -> &'static [(u16, u16)] {
    match c {
        CUE_LISTEN => &[(1175, 110)],
        CUE_SENT => &[(990, 60), (0, 20), (740, 90)],
        CUE_ERROR => &[(440, 120), (0, 30), (330, 180)],
        CUE_HELLO | CUE_CHIME => &[(660, 70), (0, 20), (880, 70), (0, 20), (1320, 120)],
        CUE_TICK => &[(990, 45)],
        CUE_BYE => &[(1320, 90), (0, 20), (880, 90), (0, 20), (660, 160)],
        CUE_PARTY => &[(784, 100), (1047, 100), (1319, 110), (1568, 480)],
        10 | 13 | 14 => &[(0, 610), (784, 80), (1047, 80), (1319, 80), (1568, 150), (0, 40), (1319, 90), (1568, 460)],
        CUE_DONE | CUE_NOTICE => &[(1319, 120), (0, 60), (1319, 120), (0, 60), (1319, 120), (0, 260), (1319, 120), (0, 60), (1319, 120), (0, 60), (1760, 300)],
        _ => &[],
    }
}

/// Everything that can come out of the speaker, one sample at a time.
struct Player {
    /// speech: the chunk being played and how far into it
    cur: Vec<u8>,
    pos: usize,
    /// cue: which notes, which note, samples into it, and the oscillator phase
    notes: &'static [(u16, u16)],
    note: usize,
    n: u32,
    phase: f32,
    /// the chime's notes ring and fade instead of stopping flat
    ring: bool,
    /// a clip being played (a sound chosen in the app), and how far into it
    clip: Option<alloc::sync::Arc<crate::model::BigVec<i16>>>,
    clip_pos: usize,
    /// a clip on top of everything else, which carries on under it
    over: Option<alloc::sync::Arc<crate::model::BigVec<i16>>>,
    over_pos: usize,
    /// when the speaker last played something (for switching the amplifier off)
    idle_samples: u32,
    peak: u32,
    /// for the log after each spoken answer: samples played, and times the speech ran out early
    said: u32,
    starved: u32,
    was_starved: bool,
    /// the last sample came from the speech stream (not a cue or clip)
    speech: bool,
    /// the last sample came from a cue or clip, and which cue started it
    from_cue: bool,
    cue_of: u8,
}

impl Player {
    /// The next sample of the clip on top, if there is one.
    fn next_over(&mut self) -> i16 {
        let v = self.over.as_ref().and_then(|c| c.get(self.over_pos).copied());
        match v {
            Some(_) => self.over_pos += 1,
            None => self.over = None,
        }
        v.unwrap_or(0)
    }
    fn next(&mut self) -> i16 {
        self.speech = false;
        self.from_cue = self.note < self.notes.len() || self.clip.is_some();
        // a cue plays over the top of anything else
        if self.note < self.notes.len() {
            let (f, ms) = self.notes[self.note];
            let len = ms as u32 * SAMPLE_RATE / 1000;
            let s = if f == 0 {
                0.0
            } else {
                // 4 ms fades at each end so notes don't click
                let fade = 64.0;
                let mut k = (self.n as f32 / fade).min((len - self.n) as f32 / fade).min(1.0);
                if self.ring {
                    // a bell: quick start, then dying away over the note
                    k *= libm::expf(-3.5 * self.n as f32 / len as f32);
                }
                self.phase += f as f32 / SAMPLE_RATE as f32;
                if self.phase >= 1.0 {
                    self.phase -= 1.0;
                }
                libm::sinf(self.phase * core::f32::consts::TAU) * 7000.0 * k
            };
            self.n += 1;
            if self.n >= len {
                self.n = 0;
                self.note += 1;
            }
            return s as i16;
        }
        if let Some(c) = &self.clip {
            if self.clip_pos < c.len() {
                let v = c[self.clip_pos];
                self.clip_pos += 1;
                return v;
            }
            self.clip = None;
        }
        if self.pos + 1 >= self.cur.len() {
            match PLAY.try_receive() {
                Ok(c) => {
                    self.cur = c;
                    self.pos = 0;
                }
                Err(_) => {
                    self.cur.clear();
                    self.pos = 0;
                    // the bridge is still sending this answer, but nothing has arrived in time
                    if SAY_OPEN.load(Relaxed) && !self.was_starved {
                        self.starved += 1;
                        self.was_starved = true;
                    }
                    return 0;
                }
            }
            if self.cur.len() < 2 {
                return 0;
            }
        }
        let v = i16::from_le_bytes([self.cur[self.pos], self.cur[self.pos + 1]]);
        self.pos += 2;
        self.said += 1;
        self.was_starved = false;
        self.speech = true;
        v
    }

    fn busy(&self) -> bool {
        self.note < self.notes.len() || self.clip.is_some() || self.over.is_some() || self.pos + 1 < self.cur.len() || !PLAY.is_empty()
    }
}

fn start(parts: &mut Option<(Rx, Buf)>) -> Option<esp_hal::i2s::master::I2sRxDmaTransfer<'static, Blocking, Buf>> {
    let (rx, buf) = parts.take()?;
    match rx.read(buf) {
        Ok(t) => Some(t),
        Err((e, rx, buf)) => {
            println!("mic: can't start I2S: {:?}", e);
            *parts = Some((rx, buf));
            None
        }
    }
}

/// Run the speaker and the mics forever. Plays speech and cues, sends mono mic chunks while
/// `RECORDING` is on, and keeps `LEVEL` up to date.
#[embassy_executor::task]
pub async fn audio_task(rx: Rx, tx: Option<Tx>, mut pa: Option<Output<'static>>) {
    // ---- speaker: started first, because its clocks also run the mics ----
    // 16 KB = a quarter of a second of stereo audio; only about TX_AHEAD of it is kept filled, so sounds
    // start quickly but a busy moment elsewhere doesn't starve the speaker. (Every KB of static buffer
    // here comes out of the main stack, which is only about 50 KB.)
    const TX_SIZE: usize = 16 * 1024;
    const TX_AHEAD: usize = 12 * 1024; // ~190 ms
    // 1 KB blocks, the same size as each top-up below: the DMA only plays a block once it is
    // completely full, so with bigger blocks a half-filled one could leave it with nothing to play.
    let tx_buffer = esp_hal::dma_tx_stream_buffer!(TX_SIZE, 1024);
    // no transmitter: the mic-only test mode, where the receiver makes its own clocks as it used to
    let mut tx_parts = tx.map(|tx| (tx, tx_buffer));
    let mut tx_transfer = start_tx(&mut tx_parts);
    let mut player = Player {
        cur: Vec::new(),
        pos: 0,
        notes: &[],
        note: 0,
        n: 0,
        phase: 0.0,
        ring: false,
        clip: None,
        clip_pos: 0,
        over: None,
        over_pos: 0,
        idle_samples: u32::MAX,
        peak: 0,
        said: 0,
        starved: 0,
        was_starved: false,
        speech: false,
        from_cue: false,
        cue_of: 0,
    };
    // One bit per 1 KB block sent to the speaker (newest in bit 0): set if it had sound in it. Used to
    // silence the mics while the speaker is actually making sound, which is ~TX_AHEAD after sending.
    let mut loud_blocks: u64 = 0;
    let mut answer_open = false;
    let mut slowest_top_up_ms = 0u64;
    let mut last_top_up = embassy_time::Instant::now();
    let mut pa_on = false;
    let mut out = [0u8; 1024];
    let mut spk_shown = 0u32;
    // for spotting a stopped output: free space right after the last top-up, and when the DMA last
    // took audio (free space grew)
    let mut tx_free_after_push = usize::MAX;
    let mut tx_last_taken = embassy_time::Instant::now();
    let mut tx_restarts = 0u32;

    // 32 KB = half a second of audio, so a busy moment elsewhere (Wi-Fi start-up, a long redraw)
    // doesn't fill it. If it ever does fill, the DMA stops and the transfer is restarted below.
    // (a quarter without sound chips, whose frames are twice as big)
    let buffer = esp_hal::dma_rx_stream_buffer!(32 * 1024, 4092);
    let mut parts = Some((rx, buffer));
    let mut restarts = 0u32;
    let mut transfer = match start(&mut parts) {
        Some(t) => t,
        None => return,
    };
    println!("audio: speaker and mics running at {} Hz", SAMPLE_RATE);
    /// bytes a frame: two samples of 16 bits, or of 32 without sound chips
    const FRAME: usize = if board::CODECS { 4 } else { 8 };
    let mut finder = Finder::new();
    let mut raw = [0u8; 2048]; // 512 stereo frames = 32 ms (or half that)
    // bytes left over from the last read that don't make a whole frame yet; dropping them
    // would shift every later sample by a byte and turn speech into loud pops
    let mut have = 0usize;
    // The last 0.7 s of audio is always kept, and sent first when listening starts, so words spoken
    // during the half-second hold (before "Listening" appears) are not lost.
    const PRE: usize = 22_400; // bytes of 16 kHz mono = 0.7 s
    let mut ring = alloc::vec![0u8; PRE];
    let (mut ring_pos, mut ring_full) = (0usize, false);
    // 200 Hz high-pass (2nd-order Butterworth at 16 kHz): removes mains hum and the low buzz from the
    // board's electronics while keeping speech. Transposed direct form II, state in z1/z2.
    const B: [f32; 3] = [0.945_976_86, -1.891_953_7, 0.945_976_86];
    const A: [f32; 2] = [-1.889_033_1, 0.894_874_34];
    let (mut z1, mut z2) = (0f32, 0f32);
    let mut chunk: Vec<u8> = Vec::with_capacity(2048);
    let mut was_on = false;
    let mut peak_shown = 0u32;
    // chunks the network side couldn't take during this recording (reported once it ends)
    let mut dropped = 0u32;
    let mut stop_seen = false;
    let mut last_data = embassy_time::Instant::now();
    // voice activity: background level, and how long it has been loud / quiet
    let mut floor = 30f32;
    let (mut loud_ms, mut quiet_ms, mut burst_ms) = (0u32, 0u32, 0u32);
    let mut hearing = false; // sending a burst of speech for the wake-word check
    let (mut rec_ms, mut rec_quiet, mut rec_spoke, mut was_rec) = (0u32, 0u32, false, false);
    loop {
        // ---- speaker: keep about TX_AHEAD bytes queued ----
        if HUSH.swap(false, Relaxed) {
            while PLAY.try_receive().is_ok() {}
            player.cur.clear();
            player.pos = 0;
            // (an alarm of your own can be 6 s long)
            if !is_listen(player.cue_of) {
                player.clip = None;
            }
        }
        let mut c = CUE.swap(0, Relaxed);
        if c == CUE_FOLLOW && how(c) == chimes::USUAL {
            c = CUE_LISTEN;
        }
        // something else than usual is chosen for it (but a celebration without a sound stays without)
        if let Some(clip) = Some(c).filter(|c| *c != 0 && (*c != CUE_PARTY || PARTY_SOUND.load(Relaxed) < 3)).and_then(picked) {
            if matches!(c, CUE_PARTY | CUE_KNOCK | CUE_KNOCK_HARD) {
                (player.over, player.over_pos) = (Some(clip), 0);
            } else {
                (player.notes, player.note, player.n, player.ring) = (&[], 0, 0, false);
                (player.clip, player.clip_pos, player.cue_of) = (Some(clip), 0, c);
            }
            c = 0;
        }
        if c == CUE_PARTY {
            let n = PARTY_SOUND.load(Relaxed) as usize;
            (player.over, player.over_pos) = (PARTY_PCM.lock(|p| p.borrow().get(n).cloned().flatten()), 0);
            // without the clip (it never came, or there was no room for it), a chime of the bot's own
            if player.over.is_some() || n > 2 {
                c = 0;
            }
        }
        if matches!(c, CUE_KNOCK | CUE_KNOCK_HARD | CUE_ALERT) {
            // about 190 ms of silence is on its way out already: leave that much off the start
            use crate::face::knock;
            let hard = c == CUE_KNOCK_HARD;
            (player.over, player.over_pos) = (own_clip(knock::samples(hard, 190), |v| knock::sound(hard, 190, v)), 0);
            if player.over.is_none() {
                player.notes = &[(1870, 40), (0, 120), (1870, 40)]; // no room for it
                (player.note, player.n, player.cue_of) = (0, 0, c);
            }
            c = 0;
        }
        if let Some(i) = CUE_UPDATED.iter().position(|u| *u == c) {
            use crate::face::fanfare;
            let style = i as u8 + 1;
            (player.over, player.over_pos) = (own_clip(fanfare::samples(style, 190), |v| fanfare::sound(style, 190, v)), 0);
            // (without room for it, plain notes: cue_notes)
            if player.over.is_some() {
                c = 0;
            }
        }
        if (CUE_POST..CUE_POST + crate::face::fanfare::POST).contains(&c) {
            use crate::face::fanfare;
            let (n, pace) = (c - CUE_POST, POST_PACE.load(Relaxed));
            (player.over, player.over_pos) = (own_clip(fanfare::post_samples(n, pace, 190), |v| fanfare::post(n, pace, 190, v)), 0);
            c = 0;
        }
        if (CUE_COMING..CUE_COMING + crate::face::fanfare::COMING).contains(&c) {
            use crate::face::fanfare;
            (player.over, player.over_pos) = (own_clip(fanfare::coming_samples(c - CUE_COMING), |v| fanfare::coming(c - CUE_COMING, v)), 0);
            c = 0;
        }
        if c != 0 {
            player.cue_of = c;
            player.notes = cue_notes(c);
            player.note = 0;
            player.n = 0;
            player.clip = None;
            player.ring = c == CUE_PARTY;
        }
        // The "done/idle" flag can be set while the stream is running normally, so judge by whether
        // the DMA is still taking audio: if nothing has been taken for 300 ms it has really stopped
        // (a long stall elsewhere let it run dry), so restart it, which also restarts the mic clocks.
        let mut free = TX_SIZE;
        if tx_transfer.is_none() {
            // no speaker (mic-only test): throw speech away so the queue never fills
            while PLAY.try_receive().is_ok() {}
        }
        if let Some(t) = tx_transfer.as_mut() {
            let free_now = t.available_bytes();
            if free_now > tx_free_after_push {
                tx_last_taken = embassy_time::Instant::now();
            }
            if tx_last_taken.elapsed().as_millis() > 300 {
                tx_restarts += 1;
                println!("speaker: output stalled, restarting it ({} so far)", tx_restarts);
                tx_last_taken = embassy_time::Instant::now();
                if let Some(t) = tx_transfer.take() {
                    tx_parts = Some(t.stop());
                }
                tx_transfer = start_tx(&mut tx_parts);
            }
        }
        if let Some(t) = tx_transfer.as_mut() {
            free = t.available_bytes();
        }
        while let Some(t) = tx_transfer.as_mut().filter(|_| TX_SIZE - free < TX_AHEAD && free >= out.len()) {
            let quiet = SPEECH_QUIET.load(Relaxed);
            let cue_quiet = route_of(player.cue_of) == ROUTE_PC;
            let over_quiet = route_of(CUE_PARTY) == ROUTE_PC;
            let mut audible = 0u32;
            for f in out.chunks_exact_mut(4) {
                let mut v = player.next();
                // the face and the mic muting follow the speech either way
                player.peak = player.peak.max(v.unsigned_abs() as u32);
                if (quiet && player.speech) || (cue_quiet && player.from_cue) {
                    v = 0;
                }
                if player.over.is_some() {
                    let o = player.next_over();
                    player.peak = player.peak.max(o.unsigned_abs() as u32);
                    if !over_quiet {
                        // softer under words
                        let o = if player.speech { o as i32 / 3 } else { o as i32 };
                        v = (v as i32 + o).clamp(-32_000, 32_000) as i16;
                    }
                }
                audible = audible.max(v.unsigned_abs() as u32);
                if !board::CODECS {
                    v = (v as i32 * GAIN.load(Relaxed) as i32 >> 15) as i16;
                }
                let b = v.to_le_bytes();
                f[0] = b[0];
                f[1] = b[1];
                f[2] = b[0];
                f[3] = b[1];
            }
            t.push(&out);
            free = t.available_bytes();
            loud_blocks = (loud_blocks << 1) | (player.peak > 300) as u64;
            // the amplifier only comes on for sound this speaker actually makes
            if (player.busy() && !(quiet && player.speech) && !(cue_quiet && player.from_cue) && !(over_quiet && player.over.is_some())) || audible > 0 {
                player.idle_samples = 0;
            } else {
                player.idle_samples = player.idle_samples.saturating_add((out.len() / 4) as u32);
            }
            let lvl = (player.peak * 1000 / 10_000).min(1000);
            spk_shown = if lvl > spk_shown { lvl } else { spk_shown * 7 / 8 };
            player.peak = 0;
        }
        tx_free_after_push = free;
        // how long since the last time this loop ran (the speaker has about 125 ms in hand)
        let gap = last_top_up.elapsed().as_millis();
        last_top_up = embassy_time::Instant::now();
        // after each spoken answer, one log line saying whether it played smoothly
        let open = SAY_OPEN.load(Relaxed) || player.busy();
        if open {
            slowest_top_up_ms = slowest_top_up_ms.max(gap);
        }
        if answer_open && !open && player.said > 0 {
            println!(
                "speaker: answer played, {:.1} s; speech ran out early {} times; slowest top-up {} ms; {} output restarts",
                player.said as f32 / SAMPLE_RATE as f32,
                player.starved,
                slowest_top_up_ms,
                tx_restarts
            );
            player.said = 0;
            player.starved = 0;
            slowest_top_up_ms = 0;
        }
        answer_open = open;
        // Is the speaker making sound right now? The block being heard is the one sent `queued` blocks
        // ago; mute the mics from one block before it to ~100 ms after it, so the bot doesn't hear itself.
        let queued = ((TX_SIZE - free) / out.len()) as u32;
        let window = (loud_blocks >> queued.saturating_sub(1).min(63)) & 0x7F;
        let mic_muted = window != 0;
        SPK_LEVEL.store(spk_shown as u16, Relaxed);
        // the amplifier hisses a little, so it is only on while there is something to hear
        // (switched on as sound is queued, ~190 ms before it is heard, and off after 0.5 s of quiet)
        let active = player.idle_samples < SAMPLE_RATE / 2;
        if active != pa_on {
            pa_on = active;
            if let Some(pa) = pa.as_mut() {
                if active {
                    pa.set_high();
                } else {
                    pa.set_low();
                }
            }
        }
        SPEAKING.store(player.busy() || SAY_OPEN.load(Relaxed), Relaxed);

        // the 32 KB DMA ring holds half a second of audio, so checking every 10 ms never loses any
        let got = transfer.pop(&mut raw[have..]);
        if got > 0 {
            last_data = embassy_time::Instant::now();
        }
        let total = have + got;
        let n = total & !(FRAME - 1); // whole frames only; the rest waits for the next read
        if n == 0 {
            have = total;
            // The "done" flag also fires on every end-of-block marker, which the stream buffer skips over,
            // so only restart when no audio at all has arrived for 200 ms (a real stall).
            if last_data.elapsed().as_millis() > 200 {
                last_data = embassy_time::Instant::now();
                // the buffer overflowed and the DMA stopped: take it back and start again
                have = 0; // a fresh transfer starts on a frame boundary
                let (rx, buf) = transfer.stop();
                parts = Some((rx, buf));
                restarts += 1;
                if !stop_seen || restarts % 50 == 0 {
                    stop_seen = true;
                    println!("mic: buffer overflowed, restarted the receiver ({} so far)", restarts);
                }
                transfer = match start(&mut parts) {
                    Some(t) => t,
                    None => return,
                };
                continue;
            }
            embassy_time::Timer::after_millis(10).await;
            continue;
        }
        let recording = RECORDING.load(Relaxed);
        if recording && hearing {
            // the wake word started a question: the burst is over
            hearing = false;
            crate::net::send(crate::net::Cmd::Hear(false));
        }
        let on = recording || hearing;
        if on != was_on {
            if was_on && !chunk.is_empty() {
                // the finger just lifted: send the last partial chunk too
                match CHUNKS.try_send(core::mem::replace(&mut chunk, Vec::with_capacity(2048))) {
                    Ok(()) => {}
                    Err(_) => dropped += 1,
                }
            }
            if was_on && dropped > 0 {
                println!("mic: {} audio chunks were dropped (network too slow)", dropped);
            }
            dropped = 0;
            was_on = on;
            chunk.clear();
            if on {
                // send the pre-roll, oldest first
                let (old, new) = if ring_full { (&ring[ring_pos..], &ring[..ring_pos]) } else { (&ring[..0], &ring[..ring_pos]) };
                let mut pre: Vec<u8> = Vec::with_capacity(old.len() + new.len());
                pre.extend_from_slice(old);
                pre.extend_from_slice(new);
                for part in pre.chunks(2048) {
                    match CHUNKS.try_send(part.to_vec()) {
                        Ok(()) => {}
                        Err(_) => dropped += 1,
                    }
                }
                ring_pos = 0;
                ring_full = false;
            }
        }
        let mut peak = 0u32;
        let frames = n;
        let mic = MIC.load(Relaxed);
        for f in raw[..frames].chunks_exact(FRAME) {
            let x = if board::CODECS {
                let l = i16::from_le_bytes([f[0], f[1]]) as i32;
                let rr = i16::from_le_bytes([f[2], f[3]]) as i32;
                match mic {
                    1 => l as f32,
                    2 => rr as f32,
                    _ => (l + rr) as f32 * 0.5,
                }
            } else {
                finder.sample(f)
            };
            let y = B[0] * x + z1;
            z1 = B[1] * x - A[0] * y + z2;
            z2 = B[2] * x - A[1] * y;
            let m = if mic_muted { 0 } else { y.clamp(-32768.0, 32767.0) as i16 };
            peak = peak.max(m.unsigned_abs() as u32);
            if !on {
                let b = m.to_le_bytes();
                ring[ring_pos] = b[0];
                ring[ring_pos + 1] = b[1];
                ring_pos += 2;
                if ring_pos >= PRE {
                    ring_pos = 0;
                    ring_full = true;
                }
            }
            if on {
                chunk.extend_from_slice(&m.to_le_bytes());
            }
        }
        // keep the partial frame for next time
        raw.copy_within(n..total, 0);
        have = total - n;
        // a level meter that rises fast and falls slowly
        let lvl = (peak * 1000 / 12_000).min(1000);
        peak_shown = if lvl > peak_shown { lvl } else { peak_shown * 7 / 8 };
        LEVEL.store(peak_shown as u16, Relaxed);

        // ---- is someone speaking? ----
        let block_ms = ((n / FRAME) as u32 * 1000 / SAMPLE_RATE).max(1);
        if !mic_muted {
            // background level: follows quiet moments quickly and loud ones very slowly
            let l = lvl as f32;
            floor = if l < floor { floor + (l - floor) * 0.3 } else { floor + (l - floor) * 0.002 };
        }
        let loud = !mic_muted && lvl as f32 > (floor * 3.0 + 50.0) * crate::model::gate(SENS.load(Relaxed));
        // a hands-free question ends when you stop talking (or after 15 s, or 6 s of saying nothing)
        if recording && !was_rec {
            (rec_ms, rec_quiet, rec_spoke) = (0, 0, false);
            SPOKE.store(false, Relaxed);
        }
        was_rec = recording;
        if recording && HANDSFREE.load(Relaxed) {
            rec_ms += block_ms;
            rec_quiet = if loud { 0 } else { rec_quiet + block_ms };
            rec_spoke |= loud && rec_ms > 250;
            SPOKE.store(rec_spoke, Relaxed);
            if (rec_spoke && rec_quiet >= 900) || rec_ms >= 15_000 || (!rec_spoke && rec_ms >= 6000) {
                END_OF_SPEECH.store(true, Relaxed);
            }
        }
        // listening out for the wake word: a burst starts after 120 ms of speech and ends after
        // 0.32 s of quiet (or 4 s): long enough for the gap between "Hey" and "Desk bot", short
        // enough that listening starts soon after. The 0.7 s before it is sent too, as for a question
        if !recording && AMBIENT.load(Relaxed) {
            if !hearing {
                loud_ms = if loud { loud_ms + block_ms } else { 0 };
                if loud_ms >= 120 {
                    hearing = true;
                    (quiet_ms, burst_ms, loud_ms) = (0, 0, 0);
                    crate::net::send(crate::net::Cmd::Hear(true));
                }
            } else {
                burst_ms += block_ms;
                quiet_ms = if loud { 0 } else { quiet_ms + block_ms };
                if quiet_ms >= WAKE_QUIET_MS || burst_ms >= 4000 {
                    hearing = false;
                    if !chunk.is_empty() {
                        let _ = CHUNKS.try_send(core::mem::replace(&mut chunk, Vec::with_capacity(2048)));
                    }
                    crate::net::send(crate::net::Cmd::Hear(false));
                }
            }
        } else if hearing && !recording {
            // listening out was switched off mid-burst
            hearing = false;
            crate::net::send(crate::net::Cmd::Hear(false));
        }
        if on && chunk.len() >= 2048 {
            let full = core::mem::replace(&mut chunk, Vec::with_capacity(2048));
            match CHUNKS.try_send(full) {
                Ok(()) => {}
                Err(_) => dropped += 1,
            }
        }
    }
}
