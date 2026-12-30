//! The microphone, and the timing of what the bot says.
//!
//! The bridge plays the desktop bot's sounds on the PC, so nothing is played here: the speech it
//! sends only moves the face along and keeps the microphone muted while the bot talks. The
//! microphone is opened only while it's needed (held to talk, waiting for a follow-up, or
//! listening out for the wake word if that's switched on) and closed again a few seconds later.
//! Speech detection and timings are the board's (deskbot-fw/src/audio.rs).

use crate::face::chimes;
use crate::denoise::{self, Clean, Resample};
use crate::net::{self, Cmd};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, AtomicU32, AtomicU64, Ordering::Relaxed};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub static RECORDING: AtomicBool = AtomicBool::new(false);
pub static AMBIENT: AtomicBool = AtomicBool::new(false);
pub static HANDSFREE: AtomicBool = AtomicBool::new(false);
pub static END_OF_SPEECH: AtomicBool = AtomicBool::new(false);
pub static SPOKE: AtomicBool = AtomicBool::new(false);
pub static LEVEL: AtomicU16 = AtomicU16::new(0);
pub static CHUNKS: Channel<CriticalSectionRawMutex, Vec<u8>, 256> = Channel::new();
pub static PLAY: Channel<CriticalSectionRawMutex, Vec<u8>, 64> = Channel::new();
pub static SAY_OPEN: AtomicBool = AtomicBool::new(false);
pub static SPEECH_QUIET: AtomicBool = AtomicBool::new(false);
pub static SPEECH_DROP: AtomicBool = AtomicBool::new(false);
pub static SPEAKING: AtomicBool = AtomicBool::new(false);
pub static CUES_ON: AtomicBool = AtomicBool::new(true);
/// How readily a sound is taken for speech, 0 to 100.
pub static SENS: AtomicU8 = AtomicU8::new(50);
static HUSH: AtomicBool = AtomicBool::new(false);
/// The window wants the microphone on (see Engine::wants_mic).
pub static WANT_MIC: AtomicBool = AtomicBool::new(false);
/// The board's microphone is the one listening: this PC's stays off.
pub static USE_BOT: AtomicBool = AtomicBool::new(false);
/// The PC microphone to use ("" = Windows' usual one), and the ones there are.
pub static MIC: Mutex<String> = Mutex::new(String::new());
pub static MICS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Noise cancelling on this PC's microphone, and how much of it (0 to 100).
pub static NOISE_ON: AtomicBool = AtomicBool::new(false);
pub static NOISE_STRENGTH: AtomicU8 = AtomicU8::new(100);
pub const TEST_IDLE: u8 = 0;
pub const TEST_RECORDING: u8 = 1;
pub const TEST_READY: u8 = 2;
pub const TEST_PLAYING: u8 = 3;
/// Where the microphone test is.
pub static TEST: AtomicU8 = AtomicU8::new(TEST_IDLE);
/// What was asked of it: 1 record, 2 play it cleaned, 3 play it as heard.
pub static TEST_ASK: AtomicU8 = AtomicU8::new(0);
const TEST_SECS: u32 = 5;
/// The test recording, mono as the microphone gave it, and its rate. Only ever in memory.
static TEST_CLIP: Mutex<(Vec<f32>, u32)> = Mutex::new((Vec::new(), 0));
/// The microphone stays muted until then (net::ms), while a sound of the bot's own plays.
static MUTE_UNTIL: AtomicU64 = AtomicU64::new(0);

pub const CUE_LISTEN: u8 = 1;
pub const CUE_SENT: u8 = 2;
pub const CUE_ERROR: u8 = 3;
pub const CUE_HELLO: u8 = 4;
pub const CUE_TICK: u8 = 5;
pub const CUE_BYE: u8 = 6;
pub const CUE_DONE: u8 = 7;
pub const CUE_FOLLOW: u8 = 8;
pub const CUE_PARTY: u8 = 9;
pub const CUE_UPDATED: [u8; 3] = [10, 13, 14];
pub const CUE_KNOCK: u8 = 11;
pub const CUE_KNOCK_HARD: u8 = 12;
/// an update coming in: this and the numbers after it are its sounds (fanfare::coming)
pub const CUE_COMING: u8 = 15;
/// something sent, or coming in: this and the numbers after it (fanfare::post)
pub const CUE_POST: u8 = 160;
// (what these are: the bot's audio.rs)
pub const CUE_NOTICE: u8 = 200;
pub const CUE_CHIME: u8 = 201;
pub const CUE_ALERT: u8 = 202;
pub static ROUTE_LISTEN: AtomicU8 = AtomicU8::new(1);
pub static ROUTE_ALERT: AtomicU8 = AtomicU8::new(1);
/// What's chosen for each thing there's a choice for (chimes.rs), and how long those sounds are (ms), to mute the
/// microphone for them. The bridge plays them.
static HOW: [AtomicU8; chimes::SLOTS] = {
    let (mut all, mut n) = ([const { AtomicU8::new(chimes::USUAL) }; chimes::SLOTS], 0);
    while n < chimes::SLOTS {
        all[n] = AtomicU8::new(chimes::AT_FIRST[n]);
        n += 1;
    }
    all
};
static HOW_MS: [AtomicU32; chimes::SLOTS] = [const { AtomicU32::new(0) }; chimes::SLOTS];
/// The choices have come: it says hello, if there's a sound for that.
pub static CHOSEN: AtomicBool = AtomicBool::new(false);
pub fn set_sounds(how: [u8; chimes::SLOTS], _id: [u32; chimes::SLOTS], ms: [u32; chimes::SLOTS]) {
    for n in 0..chimes::SLOTS {
        HOW[n].store(how[n], Relaxed);
        HOW_MS[n].store(ms[n], Relaxed);
    }
    CHOSEN.store(true, Relaxed);
}
/// (the bridge plays it on this PC itself)
pub fn try_sound(_how: u8, _id: u32, _slot: usize) {}
/// how long each of the sounds for the confetti is
pub static PARTY_LEN: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];
pub static PARTY_SOUND: AtomicU8 = AtomicU8::new(0);

/// Play a sound cue: the bridge does it, through the PC's speakers.
/// Quiet hours are the bridge's to keep here: what isn't to be heard, it doesn't play.
pub const MUTE_CUES: u8 = 1;
pub const MUTE_KNOCK: u8 = 2;
pub const MUTE_ALARMS: u8 = 4;
pub const QUIET_DIM: u8 = 8;
pub fn set_quiet(_: u32, _: u8, _: u8) {}
/// One the bridge asked for: it has seen to the quiet hours already.
pub fn cue_through(c: u8) {
    play_cue(c, ",\"ok\":1");
}
pub fn cue(c: u8) {
    play_cue(c, "");
}
/// Something sent, or coming in, at this speed (percent).
pub fn cue_post(n: u8, pace: u8) {
    let ms = crate::face::fanfare::post_ms(n, pace);
    if ms > 0 && CUES_ON.load(Relaxed) {
        net::send(Cmd::Raw(format!("{{\"t\":\"cue\",\"c\":{},\"p\":{pace}}}", CUE_POST + n)));
        mute(ms as u64 + 250);
    }
}
fn play_cue(c: u8, ok: &str) {
    if !CUES_ON.load(Relaxed) {
        return;
    }
    if USE_BOT.load(Relaxed) && matches!(c, CUE_LISTEN | CUE_FOLLOW) {
        return; // the board makes that sound itself when it starts listening
    }
    // (a follow-up has the sound for listening, until it has one of its own)
    let what = |c: u8| chimes::slot(c).map(|n| (n, HOW[n].load(Relaxed)));
    let (slot, how) = match what(c) {
        Some((chimes::FOLLOW, chimes::USUAL)) => what(CUE_LISTEN),
        w => w,
    }
    .map_or((None, chimes::USUAL), |(n, h)| (Some(n), h));
    if how == chimes::NONE {
        return;
    }
    net::send(Cmd::Raw(format!("{{\"t\":\"cue\",\"c\":{c}{ok}}}")));
    let len = match c {
        _ if how != chimes::USUAL => slot.map_or(0, |n| HOW_MS[n].load(Relaxed)),
        CUE_LISTEN | CUE_FOLLOW => 110,
        CUE_SENT => 170,
        CUE_HELLO | CUE_CHIME => 300,
        CUE_BYE => 380,
        CUE_PARTY => PARTY_LEN.get(PARTY_SOUND.load(Relaxed) as usize).map_or(0, |n| n.load(Relaxed)),
        10 | 13 | 14 => crate::face::fanfare::length(CUE_UPDATED.iter().position(|u| *u == c).unwrap_or(0) as u8 + 1) as u32,
        CUE_KNOCK => 2900,
        CUE_KNOCK_HARD => 2300,
        CUE_DONE | CUE_NOTICE => 1500,
        CUE_ALERT => 2900,
        CUE_COMING..CUE_POST => crate::face::fanfare::coming_ms(c - CUE_COMING) as u32,
        CUE_ERROR => 330,
        _ => 45,
    };
    if len > 0 {
        mute(len as u64 + 250); // and the moment the PC's speakers take to start and die away
    }
}

fn mute(ms: u64) {
    MUTE_UNTIL.fetch_max(net::ms() + ms, Relaxed);
}

/// Stop any speech now.
pub fn hush() {
    HUSH.store(true, Relaxed);
    SPEECH_DROP.store(true, Relaxed);
    SAY_OPEN.store(false, Relaxed);
}

const RATE: u32 = 16_000;
const WAKE_QUIET_MS: u32 = 320;
/// How much audio is dealt with at a time: 32 ms, as on the board.
pub const BLOCK: usize = 512;

/// Any rate and channel count to 16 kHz mono: each output sample is the average of the input that
/// falls in it, which also keeps out what's too high for 16 kHz.
pub struct Down {
    step: f64,
    pos: f64,
    sum: f32,
    n: u32,
    last: f32,
}
impl Down {
    pub fn new(rate: u32) -> Down {
        Down { step: RATE as f64 / rate.max(1) as f64, pos: 0.0, sum: 0.0, n: 0, last: 0.0 }
    }
    pub fn push(&mut self, v: f32, out: &mut Vec<i16>) {
        self.sum += v;
        self.n += 1;
        self.pos += self.step;
        while self.pos >= 1.0 {
            self.pos -= 1.0;
            if self.n > 0 {
                self.last = self.sum / self.n as f32;
                (self.sum, self.n) = (0.0, 0);
            }
            out.push((self.last * 32767.0).clamp(-32768.0, 32767.0) as i16);
        }
    }
}

/// The board's listening logic: hum filter, level meter, the 0.7 s kept from before listening
/// started, when a hands-free question is over, and bursts of speech for the wake-word check.
pub struct Ears {
    z1: f32,
    z2: f32,
    ring: std::collections::VecDeque<u8>,
    chunk: Vec<u8>,
    was_on: bool,
    was_rec: bool,
    hearing: bool,
    peak: u32,
    floor: f32,
    loud_ms: u32,
    quiet_ms: u32,
    burst_ms: u32,
    rec_ms: u32,
    rec_quiet: u32,
    rec_spoke: bool,
}
impl Ears {
    const PRE: usize = 22_400;
    pub fn new() -> Ears {
        Ears { z1: 0.0, z2: 0.0, ring: Default::default(), chunk: vec![], was_on: false, was_rec: false, hearing: false, peak: 0, floor: 30.0, loud_ms: 0, quiet_ms: 0, burst_ms: 0, rec_ms: 0, rec_quiet: 0, rec_spoke: false }
    }
    /// The microphone was closed: nothing from before counts any more.
    pub fn reset(&mut self) {
        self.ring.clear();
        self.peak = 0;
        LEVEL.store(0, Relaxed);
        if self.hearing {
            self.hearing = false;
            net::send(Cmd::Hear(false));
        }
    }
    pub fn block(&mut self, pcm: &[i16], muted: bool) {
        const B: [f32; 3] = [0.945_976_86, -1.891_953_7, 0.945_976_86];
        const A: [f32; 2] = [-1.889_033_1, 0.894_874_34];
        let recording = RECORDING.load(Relaxed);
        if recording && self.hearing {
            // the wake word started a question: the burst is over
            self.hearing = false;
            net::send(Cmd::Hear(false));
        }
        let on = recording || self.hearing;
        if on != self.was_on {
            self.flush();
            self.was_on = on;
            if on {
                let pre: Vec<u8> = self.ring.drain(..).collect();
                for p in pre.chunks(2048) {
                    let _ = CHUNKS.try_send(p.to_vec());
                }
            }
        }
        let mut peak = 0u32;
        for &x in pcm {
            let x = x as f32;
            let y = B[0] * x + self.z1;
            self.z1 = B[1] * x - A[0] * y + self.z2;
            self.z2 = B[2] * x - A[1] * y;
            let m = if muted { 0 } else { y.clamp(-32768.0, 32767.0) as i16 };
            peak = peak.max(m.unsigned_abs() as u32);
            if on {
                self.chunk.extend_from_slice(&m.to_le_bytes());
            } else {
                self.ring.extend(m.to_le_bytes());
            }
        }
        while self.ring.len() > Self::PRE {
            self.ring.pop_front();
        }
        let lvl = (peak * 1000 / 12_000).min(1000);
        self.peak = if lvl > self.peak { lvl } else { self.peak * 7 / 8 };
        LEVEL.store(self.peak as u16, Relaxed);
        let ms = (pcm.len() as u32 * 1000 / RATE).max(1);
        if !muted {
            let l = lvl as f32;
            self.floor += (l - self.floor) * if l < self.floor { 0.3 } else { 0.002 };
        }
        let loud = !muted && lvl as f32 > (self.floor * 3.0 + 50.0) * crate::model::gate(SENS.load(Relaxed));
        // a hands-free question ends when you stop talking (or after 15 s, or 6 s of saying nothing)
        if recording && !self.was_rec {
            (self.rec_ms, self.rec_quiet, self.rec_spoke) = (0, 0, false);
            SPOKE.store(false, Relaxed);
        }
        self.was_rec = recording;
        if recording && HANDSFREE.load(Relaxed) {
            self.rec_ms += ms;
            self.rec_quiet = if loud { 0 } else { self.rec_quiet + ms };
            self.rec_spoke |= loud && self.rec_ms > 250;
            SPOKE.store(self.rec_spoke, Relaxed);
            if (self.rec_spoke && self.rec_quiet >= 900) || self.rec_ms >= 15_000 || (!self.rec_spoke && self.rec_ms >= 6000) {
                END_OF_SPEECH.store(true, Relaxed);
            }
        }
        // listening out for the wake word: from 120 ms of speech until 0.32 s of quiet, or 4 s
        if !recording && AMBIENT.load(Relaxed) {
            if !self.hearing {
                self.loud_ms = if loud { self.loud_ms + ms } else { 0 };
                if self.loud_ms >= 120 {
                    self.hearing = true;
                    (self.quiet_ms, self.burst_ms, self.loud_ms) = (0, 0, 0);
                    net::send(Cmd::Hear(true));
                }
            } else {
                self.burst_ms += ms;
                self.quiet_ms = if loud { 0 } else { self.quiet_ms + ms };
                if self.quiet_ms >= WAKE_QUIET_MS || self.burst_ms >= 4000 {
                    self.hearing = false;
                    self.flush();
                    net::send(Cmd::Hear(false));
                }
            }
        } else if self.hearing && !recording {
            self.hearing = false;
            net::send(Cmd::Hear(false));
        }
        if on && self.chunk.len() >= 2048 {
            self.flush();
        }
    }
    fn flush(&mut self) {
        if !self.chunk.is_empty() {
            let _ = CHUNKS.try_send(std::mem::take(&mut self.chunk));
        }
    }
}

/// Speech from the bridge, used up at the speed it's heard.
struct Talk {
    cur: Vec<u8>,
    pos: usize,
    due: f64,
}
impl Talk {
    /// `secs` have passed: is the bot still talking, and was there sound in that time?
    fn pass(&mut self, secs: f64) -> (bool, bool) {
        self.due = (self.due + secs * RATE as f64).min(RATE as f64); // a second at most after a stall
        let mut sound = false;
        while self.due >= 1.0 {
            if self.pos + 1 >= self.cur.len() {
                match PLAY.try_receive() {
                    Ok(c) => (self.cur, self.pos) = (c, 0),
                    Err(_) => {
                        self.cur.clear();
                        self.pos = 0;
                        self.due = 0.0;
                        break;
                    }
                }
                continue;
            }
            sound |= i16::from_le_bytes([self.cur[self.pos], self.cur[self.pos + 1]]).unsigned_abs() > 300;
            self.pos += 2;
            self.due -= 1.0;
        }
        (self.pos + 1 < self.cur.len() || !PLAY.is_empty(), sound)
    }
}

struct Mic {
    _stream: cpal::Stream,
    buf: Arc<Mutex<Vec<i16>>>,
    broken: Arc<AtomicBool>,
}

fn open_mic() -> anyhow::Result<Mic> {
    use anyhow::{Context, anyhow};
    let host = cpal::default_host();
    let want = MIC.lock().map(|m| m.clone()).unwrap_or_default();
    // the chosen one; if it isn't plugged in, the usual one
    let chosen = if want.is_empty() { None } else { host.input_devices().ok().and_then(|mut l| l.find(|d| d.name().is_ok_and(|n| n == want))) };
    let dev = chosen.or_else(|| host.default_input_device()).ok_or_else(|| anyhow!("no microphone"))?;
    let cfg = dev.default_input_config().context("the microphone's format")?;
    let ch = cfg.channels().max(1) as usize;
    let buf: Arc<Mutex<Vec<i16>>> = Default::default();
    let broken = Arc::new(AtomicBool::new(false));
    macro_rules! stream {
        ($t:ty, $conv:expr) => {{
            let (out, bad) = (buf.clone(), broken.clone());
            let rate = cfg.sample_rate().0;
            let (mut down, mut down48, mut clean) = (Down::new(rate), Down::new(denoise::RATE), Clean::new(rate));
            dev.build_input_stream(
                &cfg.config(),
                move |d: &[$t], _: &cpal::InputCallbackInfo| {
                    if let Ok(mut o) = out.lock() {
                        let cancel = NOISE_ON.load(Relaxed);
                        let strength = NOISE_STRENGTH.load(Relaxed) as f32 / 100.0;
                        for f in d.chunks_exact(ch) {
                            let v = f.iter().map(|&s| $conv(s)).sum::<f32>() / ch as f32;
                            if TEST.load(Relaxed) == TEST_RECORDING {
                                keep_for_test(v, rate);
                            }
                            if cancel {
                                clean.push(v, strength, &mut |s| down48.push(s, &mut o));
                            } else {
                                down.push(v, &mut o);
                            }
                        }
                        // nobody's taking it (a stall): keep the last two seconds
                        let n = o.len();
                        if n > 32_000 {
                            o.drain(..n - 32_000);
                        }
                    }
                },
                move |_| bad.store(true, Relaxed),
                None,
            )?
        }};
    }
    let s = match cfg.sample_format() {
        cpal::SampleFormat::F32 => stream!(f32, |v: f32| v),
        cpal::SampleFormat::I16 => stream!(i16, |v: i16| v as f32 / 32768.0),
        cpal::SampleFormat::U16 => stream!(u16, |v: u16| (v as f32 - 32768.0) / 32768.0),
        cpal::SampleFormat::I32 => stream!(i32, |v: i32| (v as f64 / 2_147_483_648.0) as f32),
        f => return Err(anyhow!("the microphone's sample format {f:?} isn't supported")),
    };
    s.play()?;
    Ok(Mic { _stream: s, buf, broken })
}

fn keep_for_test(v: f32, rate: u32) {
    if let Ok(mut c) = TEST_CLIP.lock() {
        c.1 = rate;
        c.0.push(v);
        if c.0.len() >= (rate * TEST_SECS) as usize {
            TEST.store(TEST_READY, Relaxed);
        }
    }
}

/// The test recording at 48 kHz, cleaned as it's set now, or as it was heard.
fn test_sound(cleaned: bool) -> Vec<f32> {
    let Ok(c) = TEST_CLIP.lock() else { return vec![] };
    let mut out = Vec::with_capacity((denoise::RATE * TEST_SECS) as usize);
    if cleaned {
        let strength = NOISE_STRENGTH.load(Relaxed) as f32 / 100.0;
        let mut clean = Clean::new(c.1);
        c.0.iter().for_each(|&v| clean.push(v, strength, &mut |s| out.push(s)));
    } else {
        let mut up = Resample::new(c.1, denoise::RATE);
        c.0.iter().for_each(|&v| up.push(v, |s| out.push(s)));
    }
    out
}

/// Play through Windows' usual speakers, and wait until it's done.
fn play_test(sound: Vec<f32>) -> anyhow::Result<()> {
    use anyhow::{Context, anyhow};
    let dev = cpal::default_host().default_output_device().ok_or_else(|| anyhow!("no speakers"))?;
    let cfg = dev.default_output_config().context("the speakers' format")?;
    let ch = cfg.channels().max(1) as usize;
    let mut pcm = Vec::new();
    let mut to = Resample::new(denoise::RATE, cfg.sample_rate().0);
    sound.iter().for_each(|&v| to.push(v, |s| pcm.push(s)));
    let ms = pcm.len() as u64 * 1000 / cfg.sample_rate().0.max(1) as u64;
    mute(ms + 500); // so it doesn't listen to itself
    macro_rules! stream {
        ($t:ty, $conv:expr) => {{
            let mut at = 0;
            dev.build_output_stream(
                &cfg.config(),
                move |d: &mut [$t], _: &cpal::OutputCallbackInfo| {
                    for f in d.chunks_mut(ch) {
                        let v: f32 = pcm.get(at).copied().unwrap_or(0.0);
                        at += 1;
                        f.fill($conv(v));
                    }
                },
                |_| {},
                None,
            )?
        }};
    }
    let s = match cfg.sample_format() {
        cpal::SampleFormat::F32 => stream!(f32, |v: f32| v),
        cpal::SampleFormat::I16 => stream!(i16, |v: f32| (v * 32767.0) as i16),
        cpal::SampleFormat::U16 => stream!(u16, |v: f32| (v * 32767.0 + 32768.0) as u16),
        cpal::SampleFormat::I32 => stream!(i32, |v: f32| (v as f64 * 2_147_483_647.0) as i32),
        f => return Err(anyhow!("the speakers' sample format {f:?} isn't supported")),
    };
    s.play()?;
    std::thread::sleep(Duration::from_millis(ms + 200));
    Ok(())
}

/// Do what the app asked of the microphone test.
fn run_test(recording_since: &mut Instant) {
    match TEST_ASK.swap(0, Relaxed) {
        1 if TEST.load(Relaxed) != TEST_PLAYING => {
            if let Ok(mut c) = TEST_CLIP.lock() {
                c.0.clear();
            }
            *recording_since = Instant::now();
            TEST.store(TEST_RECORDING, Relaxed);
        }
        a @ (2 | 3) if TEST.load(Relaxed) == TEST_READY => {
            TEST.store(TEST_PLAYING, Relaxed);
            let _ = std::thread::Builder::new().name("mic test".into()).spawn(move || {
                if let Err(e) = play_test(test_sound(a == 2)) {
                    eprintln!("microphone test: {e:#}");
                    net::say_error("Couldn't play the microphone test through this PC's speakers.");
                }
                TEST.store(TEST_READY, Relaxed);
            });
        }
        _ => {}
    }
    // no sound is arriving: give up rather than record for ever
    if TEST.load(Relaxed) == TEST_RECORDING && recording_since.elapsed() > Duration::from_secs(TEST_SECS as u64 * 2) {
        TEST.store(TEST_IDLE, Relaxed);
    }
}

/// The microphones Windows has, by name.
fn list_mics() {
    let l: Vec<String> = cpal::default_host().input_devices().map(|l| l.filter_map(|d| d.name().ok()).collect()).unwrap_or_default();
    if let Ok(mut m) = MICS.lock() {
        *m = l;
    }
}

/// Run the microphone and the speech timing for as long as the program runs.
pub fn start() {
    let _ = std::thread::Builder::new().name("audio".into()).spawn(|| {
        let mut ears = Ears::new();
        let mut talk = Talk { cur: vec![], pos: 0, due: 0.0 };
        let mut mic: Option<Mic> = None;
        let mut pending: Vec<i16> = vec![];
        let mut last = Instant::now();
        let mut wanted = Instant::now();
        let mut retry = Instant::now();
        let mut told = false;
        let mut using = String::new();
        let mut listed = Instant::now();
        let mut test_since = Instant::now();
        list_mics();
        loop {
            std::thread::sleep(Duration::from_millis(10));
            let secs = last.elapsed().as_secs_f64();
            last = Instant::now();
            if HUSH.swap(false, Relaxed) {
                while PLAY.try_receive().is_ok() {}
                talk.cur.clear();
                talk.pos = 0;
            }
            let (busy, sound) = talk.pass(secs);
            SPEAKING.store(busy || SAY_OPEN.load(Relaxed), Relaxed);
            if sound {
                mute(350);
            }
            if listed.elapsed() > Duration::from_secs(30) {
                listed = Instant::now();
                list_mics();
            }
            if let Ok(m) = MIC.lock() {
                if *m != using {
                    using = m.clone();
                    mic = None; // another one was picked: open that instead
                    pending.clear();
                    retry = Instant::now();
                }
            }
            run_test(&mut test_since);
            if WANT_MIC.load(Relaxed) || TEST.load(Relaxed) == TEST_RECORDING {
                wanted = Instant::now();
                if mic.is_none() && retry <= Instant::now() {
                    match open_mic() {
                        Ok(m) => {
                            mic = Some(m);
                            told = false;
                        }
                        Err(e) => {
                            eprintln!("microphone: {e:#}");
                            retry = Instant::now() + Duration::from_secs(5);
                            if !told {
                                told = true;
                                net::say_error("Can't use this PC's microphone. Check one is connected, and that Windows' microphone privacy setting lets desktop apps use it.");
                            }
                        }
                    }
                }
            } else {
                told = false; // say it again the next time it's asked for
            }
            let done = wanted.elapsed() > Duration::from_secs(3) || mic.as_ref().is_some_and(|m| m.broken.load(Relaxed));
            if mic.is_some() && done {
                mic = None;
                pending.clear();
                ears.reset();
            }
            if let Some(m) = &mic {
                if let Ok(mut b) = m.buf.lock() {
                    pending.append(&mut b);
                }
                let mut at = 0;
                while pending.len() - at >= BLOCK {
                    ears.block(&pending[at..at + BLOCK], net::ms() < MUTE_UNTIL.load(Relaxed));
                    at += BLOCK;
                }
                pending.drain(..at);
            } else if RECORDING.load(Relaxed) && HANDSFREE.load(Relaxed) && !USE_BOT.load(Relaxed) {
                // no microphone: a hands-free question would otherwise never end
                END_OF_SPEECH.store(true, Relaxed);
            }
        }
    });
}
