//! Which board this firmware is for. Each has one file in boards/ that says what it is: its pins, chips and screen, and
//! how they're started. A firmware is built for one of them, chosen by a feature of the same name in Cargo.toml:
//!
//!   cargo build --release                                              the Waveshare AMOLED 2.16
//!   cargo build --release --no-default-features --features devkitc-s3  a bare ESP32-S3 DevKitC-1 N16R8, no screen
//!
//! To add a board: a file in boards/, a feature in Cargo.toml, two lines here, and its name in `BOARDS` in the bridge's
//! src/boards.rs. The rest of the firmware only uses what's named below, which every board's file has.
//!
//! - `NAME`: what the bridge knows it by. It only sends an update made for the same one.
//! - `PARTS`: what it can have, in the order of `PART_NAMES`.
//! - `SCREEN`: it has one. `TALK_BUTTON`: BOOT is held to talk, in place of the face.
//! - `CODECS`: sound goes through an ES7210 and an ES8311 on I2C. Else the microphone and amplifier are on I2S directly,
//!   and `MIC_GAIN` is how much louder the microphone is made.
//! - `pins!`: its pins, in groups, and last the one a vibration motor may be added to (haptic.rs: it's left alone until
//!   the app says there is one); `wires`, `screen`, `sound`, `buttons` and `light` start what's on them.
//! - `Panel`: what's drawn on (panels/).

#[cfg(all(feature = "waveshare-amoled-216", feature = "devkitc-s3"))]
compile_error!("choose one board: add --no-default-features");
#[cfg(not(any(feature = "waveshare-amoled-216", feature = "devkitc-s3")))]
compile_error!("choose a board: --features waveshare-amoled-216 or devkitc-s3");

#[cfg(feature = "waveshare-amoled-216")]
#[path = "boards/waveshare_amoled_216.rs"]
mod this;
#[cfg(all(feature = "devkitc-s3", not(feature = "waveshare-amoled-216")))]
#[path = "boards/devkitc_s3.rs"]
mod this;
pub use this::*;

use esp_hal::{Blocking, i2c::master::I2c};

pub const PART_NAMES: [&str; 6] = ["screen", "touch", "mic", "speaker", "motion", "power"];
pub const TOUCH: usize = 1;
pub const MIC: usize = 2;
pub const SPEAKER: usize = 3;
pub const MOTION: usize = 4;
pub const POWER: usize = 5;

/// What a board has to do with a part.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// always there
    Fixed,
    /// it's looked for at the start
    Ask,
    /// it may be there, but there's no way to ask it
    Unsure,
    /// this board can't have one
    Never,
}

/// The I2C bus, or on a board with nothing on one, a bus where nobody answers.
pub struct Wires(pub Option<I2c<'static, Blocking>>);
pub struct NoAnswer;
impl Wires {
    pub fn read(&mut self, at: u8, into: &mut [u8]) -> Result<(), NoAnswer> {
        self.0.as_mut().ok_or(NoAnswer)?.read(at, into).map_err(|_| NoAnswer)
    }
    pub fn write(&mut self, at: u8, data: &[u8]) -> Result<(), NoAnswer> {
        self.0.as_mut().ok_or(NoAnswer)?.write(at, data).map_err(|_| NoAnswer)
    }
    pub fn write_read(&mut self, at: u8, data: &[u8], into: &mut [u8]) -> Result<(), NoAnswer> {
        self.0.as_mut().ok_or(NoAnswer)?.write_read(at, data, into).map_err(|_| NoAnswer)
    }
}

/// What the light says, on a board that has one.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glow {
    /// not set up yet, or no Wi-Fi
    NoWifi,
    /// on the Wi-Fi, looking for the PC
    NoPc,
    Ready,
    Listening,
    Thinking,
    Speaking,
    Updating,
}
