//! The firmware's network module, as far as its other files need it: the clock, the shared state
//! and the queue of commands for the bridge.

use crate::model::*;
use alloc::string::String;
use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};
use embassy_sync::channel::Channel;
use std::sync::OnceLock;
use std::time::Instant;

pub use crate::model::{CcState, Link, MsgKind};

pub static SHARED: Mutex<CriticalSectionRawMutex, RefCell<Shared>> = Mutex::new(RefCell::new(Shared::new()));
pub static WANT_STATS: AtomicBool = AtomicBool::new(false);
pub static VOICE_FOLLOWUP: AtomicBool = AtomicBool::new(false);
pub static CMDS: Channel<CriticalSectionRawMutex, Cmd, 32> = Channel::new();
/// The bridge's port, for the "looking for the PC bridge" screen.
pub static PORT: core::sync::atomic::AtomicU16 = core::sync::atomic::AtomicU16::new(8765);

pub enum Cmd {
    Press { id: String, confirm: bool },
    Stats(bool),
    Voice(bool),
    Hush,
    NewChat,
    VoiceCancel,
    Hear(bool),
    /// a voice note for Intercom: 0 it starts, 1 that's all of it, 2 forget it
    Note(u8),
    Raw(String),
}

/// Wireless updates are for the board: the desktop one is updated with the app, so these go nowhere.
#[allow(dead_code)]
pub enum OtaMsg {
    Begin { size: u32, crc: u32, board: Option<String> },
    End,
    Abort,
}
pub struct NoOta;
pub static OTA: NoOta = NoOta;
impl NoOta {
    pub fn try_send(&self, _: OtaMsg) -> Result<(), ()> {
        Ok(())
    }
}

/// Milliseconds since it started.
pub fn ms() -> u64 {
    static T0: OnceLock<Instant> = OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_millis() as u64
}

pub fn mmss(secs: u32) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

pub fn with<R>(f: impl FnOnce(&mut Shared) -> R) -> R {
    SHARED.lock(|s| f(&mut s.borrow_mut()))
}
pub fn change(f: impl FnOnce(&mut Shared)) {
    with(|s| {
        f(s);
        s.ver = s.ver.wrapping_add(1);
    });
}

pub fn send(cmd: Cmd) {
    let _ = CMDS.try_send(cmd);
}

pub struct NetCfg {
    pub ip: [u8; 4],
    pub port: u16,
}
pub fn net_cfg() -> (NetCfg, u32) {
    (NetCfg { ip: [127, 0, 0, 1], port: PORT.load(Relaxed) }, 0)
}

/// Ends a timer whose time is up: shows "Time's up" and returns true (the caller plays the sound).
pub fn timer_check(now: u64) -> bool {
    if !with(|s| s.timer_due(now)) {
        return false;
    }
    change(Shared::time_up);
    true
}

/// The words of the last knock, in a speech bubble: the face wasn't there to do it.
pub fn note_knock(words: String) {
    change(|s| s.put_msg(MsgKind::Note, words));
}

/// A message of its own on the screen ("No microphone found").
pub fn say_error(text: &str) {
    change(|s| s.put_msg(MsgKind::Error, text.into()));
}

/// The time of day, for the conversation ("14:05").
pub fn clock() -> String {
    #[cfg(windows)]
    let (h, m) = {
        // SAFETY: only reads the clock
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        (t.wHour as u64, t.wMinute as u64)
    };
    #[cfg(not(windows))]
    let (h, m) = {
        let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        (s / 3600 % 24, s / 60 % 60)
    };
    format!("{h}:{m:02}")
}
