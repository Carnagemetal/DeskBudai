//! A small vibration motor somebody has added to the bot (docs/BOARDS.md): a buzz for an alert, a tick for a tap. There's no
//! way to tell whether one is there, so its pin isn't touched until the app says that there is.
//!
//! The motor's own module switches it: the pin only says when, and how hard (1 kHz, more or less of the time).
use alloc::boxed::Box;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use esp_hal::{
    gpio::{AnyPin, DriveMode},
    ledc::{
        LSGlobalClkSource, Ledc, LowSpeed,
        channel::{self, Channel, ChannelIFace},
        timer::{self, LSClockSource, TimerIFace},
    },
    peripherals::LEDC,
    time::Rate,
};

/// What it's to do next: one of these, 0 for nothing. A tap never takes the place of an alert.
static NEXT: AtomicU8 = AtomicU8::new(0);
pub const TAP: u8 = 1;
pub const DONE: u8 = 2;
pub const ALERT: u8 = 3;
pub const ALARM: u8 = 4;
/// What it may be used for (from the app).
static ALERTS: AtomicBool = AtomicBool::new(false);
static TAPS: AtomicBool = AtomicBool::new(false);

/// On and off in turn, in ms, starting with on.
fn beats(what: u8) -> &'static [u16] {
    match what {
        TAP => &[28],
        DONE => &[140],
        ALERT => &[130, 90, 130],
        ALARM => &[220, 120, 220, 120, 220],
        _ => &[],
    }
}

pub fn alert(what: u8) {
    if ALERTS.load(Relaxed) {
        NEXT.fetch_max(what, Relaxed);
    }
}
pub fn tap() {
    if TAPS.load(Relaxed) {
        NEXT.fetch_max(TAP, Relaxed);
    }
}
/// Test It: whatever it's used for.
pub fn try_it() {
    NEXT.fetch_max(ALERT, Relaxed);
}

/// How hard the motor is to run now, for main.rs (0 to 100): kept here so that it can be worked out without one.
struct Player {
    what: u8,
    since: u32,
}
impl Player {
    fn level(&mut self, now: u32, power: u8) -> u8 {
        let next = NEXT.swap(0, Relaxed);
        // (the sound for the same thing often comes a moment later: once is enough)
        if next > self.what {
            (self.what, self.since) = (next, now);
        }
        let mut t = now.wrapping_sub(self.since);
        for (i, ms) in beats(self.what).iter().enumerate() {
            if t < *ms as u32 {
                return if i % 2 == 0 { power } else { 0 };
            }
            t -= *ms as u32;
        }
        // (and a rest after it, before the same again)
        if self.what > TAP && t < 400 {
            return 0;
        }
        self.what = 0;
        0
    }
}

pub struct Motor {
    parts: Option<(LEDC<'static>, AnyPin<'static>)>,
    out: Option<Channel<'static, LowSpeed>>,
    play: Player,
    level: u8,
    tried: u32,
}
/// It's running, so the sensor's shaking isn't somebody's.
pub static RAN: AtomicU32 = AtomicU32::new(0);

impl Motor {
    pub fn new(ledc: LEDC<'static>, pin: AnyPin<'static>) -> Self {
        Motor { parts: Some((ledc, pin)), out: None, play: Player { what: 0, since: 0 }, level: 0, tried: 0 }
    }
    /// The app has said that there is one: only now is its pin made an output.
    fn start(&mut self) -> Option<()> {
        let (ledc, pin) = self.parts.take()?;
        let mut l = Ledc::new(ledc);
        l.set_global_slow_clock(LSGlobalClkSource::APBClk);
        let mut t = l.timer::<LowSpeed>(timer::Number::Timer0);
        t.configure(timer::config::Config { duty: timer::config::Duty::Duty8Bit, clock_source: LSClockSource::APBClk, frequency: Rate::from_khz(1) }).ok()?;
        // (both are for as long as the bot is on)
        let t: &'static _ = Box::leak(Box::new(t));
        let mut c = l.channel(channel::Number::Channel0, pin);
        c.configure(channel::config::Config { timer: t, duty_pct: 0, drive_mode: DriveMode::PushPull }).ok()?;
        self.out = Some(c);
        Some(())
    }
    /// Still, before the bot restarts: left running, it could carry on until the bot is back.
    pub fn stop(&mut self) {
        NEXT.store(0, Relaxed);
        (self.play.what, self.level) = (0, 0);
        if let Some(c) = &self.out {
            let _ = c.set_duty(0);
        }
    }
    /// Once for each frame.
    pub fn run(&mut self, now: u64, m: &crate::model::Motor, tries: u32) {
        ALERTS.store(m.on && m.alerts, Relaxed);
        TAPS.store(m.on && m.taps, Relaxed);
        if m.on && self.out.is_none() && self.parts.is_some() {
            esp_println::println!("motor: {}", if self.start().is_some() { "on" } else { "couldn't be started" });
        }
        if core::mem::replace(&mut self.tried, tries) != tries && m.on {
            try_it();
        }
        let Some(c) = &self.out else { return };
        let level = self.play.level(now as u32, m.power);
        let level = if m.on { level } else { 0 };
        if level != 0 {
            RAN.store((now as u32).max(1), Relaxed);
        }
        if level != self.level {
            self.level = level;
            let _ = c.set_duty(level);
        }
    }
}
