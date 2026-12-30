//! ESP32-S3-DevKitC-1 with the N16R8 module (16 MB of flash, 8 MB of PSRAM), and on wires of its own an INMP441
//! microphone and a MAX98357A amplifier with a 4 or 8 ohm speaker. No screen: hold BOOT to talk, and the board's
//! coloured light says what it's doing. Wiring: docs/BOARDS.md.
//!
//! Taken on this board, so not for anything else: 0, 3, 45 and 46 (read as it starts), 19 and 20 (USB), 26 to 37 (flash
//! and PSRAM), 38 and 48 (the light), 43 and 44 (the other USB socket). Kept free for a screen (ILI9341, resistive
//! touch): 8 reset, 9 D/C, 10 CS, 11 MOSI, 12 SCK, 13 MISO, 14 touch CS, 21 touch interrupt, 47 backlight. A vibration motor's module, if one is added,
//! has 16.
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    peripherals as chip,
};

use super::{Part, Wires};
use crate::audio;

#[path = "../panels/none.rs"]
mod panel;
pub use panel::Panel;
#[path = "../panels/ws2812.rs"]
mod lamp;
pub use lamp::Light;

pub const NAME: &str = "devkitc-s3-n16r8";
/// The amplifier has no way to say it's there.
pub const PARTS: [Part; 6] = [Part::Never, Part::Never, Part::Ask, Part::Unsure, Part::Never, Part::Never];
pub const SCREEN: bool = false;
pub const TALK_BUTTON: bool = true;
pub const CODECS: bool = false;
/// The INMP441 gives -26 dBFS for a loud 94 dB, so talking across a desk is very quiet: 30 dB more.
pub const MIC_GAIN: f32 = 32.0;

pub struct WirePins;
pub struct ScreenPins;
pub struct SoundPins {
    /// word select: WS on the microphone, LRC on the amplifier
    pub ws: chip::GPIO4<'static>,
    /// bit clock: SCK on the microphone, BCLK on the amplifier
    pub bclk: chip::GPIO5<'static>,
    /// SD on the microphone
    pub mic: chip::GPIO6<'static>,
    /// DIN on the amplifier
    pub speaker: chip::GPIO7<'static>,
    /// SD on the amplifier: low is off, high plays the left channel (both are the same here)
    pub amp: chip::GPIO15<'static>,
}
pub struct ButtonPins {
    pub boot: chip::GPIO0<'static>,
}
/// The light is on 48 on version 1.0 of the board and on 38 on version 1.1: both are driven.
pub struct LightPins {
    pub v10: chip::GPIO48<'static>,
    pub v11: chip::GPIO38<'static>,
}

macro_rules! pins {
    ($p:ident) => {
        (
            board::WirePins,
            board::ScreenPins,
            board::SoundPins { ws: $p.GPIO4, bclk: $p.GPIO5, mic: $p.GPIO6, speaker: $p.GPIO7, amp: $p.GPIO15 },
            board::ButtonPins { boot: $p.GPIO0 },
            board::LightPins { v10: $p.GPIO48, v11: $p.GPIO38 },
            $p.GPIO16,
        )
    };
}
pub(crate) use pins;

pub fn wires(_: chip::I2C0<'static>, _: WirePins, _: &Delay) -> Wires {
    Wires(None)
}
pub fn screen(_: chip::SPI2<'static>, _: chip::DMA_CH0<'static>, _: ScreenPins, _: &Delay) -> Panel {
    Panel { send_us: 0 }
}
pub fn sound(i2s: chip::I2S0<'static>, dma: chip::DMA_CH1<'static>, p: SoundPins) -> Option<(audio::Rx, Option<audio::Tx>, Option<Output<'static>>)> {
    // the microphone lets go of its line between samples, and with none there nothing drives it: pulled down, that's
    // silence and not noise
    let mic = Input::new(p.mic, InputConfig::default().with_pull(Pull::Down));
    let (rx, tx) = audio::i2s_direct(i2s, dma, p.bclk, p.ws, mic.peripheral_input(), p.speaker)?;
    core::mem::forget(mic);
    Some((rx, Some(tx), Some(Output::new(p.amp, Level::Low, OutputConfig::default()))))
}
pub fn buttons(p: ButtonPins) -> (Input<'static>, Option<Input<'static>>) {
    (Input::new(p.boot, InputConfig::default().with_pull(Pull::Up)), None)
}
pub fn light(rmt: chip::RMT<'static>, a: chip::RMT_CH0<'static>, b: chip::RMT_CH1<'static>, p: LightPins) -> Light {
    Light::start(rmt, a, b, p.v10, p.v11)
}
