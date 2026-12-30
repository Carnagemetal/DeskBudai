//! Waveshare ESP32-S3-Touch-AMOLED-2.16: a 480 x 480 AMOLED with touch, two microphones, a speaker, a motion sensor, a
//! power chip and three buttons. ESP32-S3 with 16 MB of flash and 8 MB of PSRAM. Pins from Waveshare's wiki.
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    i2c::master::{Config as I2cConfig, I2c},
    peripherals as chip,
    time::Rate,
};

use super::{Glow, Part, Wires};
use crate::audio;

#[path = "../panels/co5300.rs"]
mod panel;
pub use panel::Panel;

pub const NAME: &str = "waveshare-s3-amoled-2.16";
pub const PARTS: [Part; 6] = [Part::Fixed, Part::Ask, Part::Ask, Part::Ask, Part::Ask, Part::Ask];
pub const SCREEN: bool = true;
pub const TALK_BUTTON: bool = false;
pub const CODECS: bool = true;
pub const MIC_GAIN: f32 = 1.0; // the ES7210 has its own

/// Touch chip, motion sensor, power chip and both sound chips; the touch chip's reset and interrupt.
pub struct WirePins {
    pub sda: chip::GPIO15<'static>,
    pub scl: chip::GPIO14<'static>,
    pub touch_reset: chip::GPIO40<'static>,
    pub touch_int: chip::GPIO11<'static>,
}
pub struct ScreenPins {
    pub sck: chip::GPIO38<'static>,
    pub cs: chip::GPIO12<'static>,
    pub d0: chip::GPIO4<'static>,
    pub d1: chip::GPIO5<'static>,
    pub d2: chip::GPIO6<'static>,
    pub d3: chip::GPIO7<'static>,
    pub reset: chip::GPIO39<'static>,
}
pub struct SoundPins {
    pub mclk: chip::GPIO42<'static>,
    pub bclk: chip::GPIO9<'static>,
    pub ws: chip::GPIO45<'static>,
    pub mic: chip::GPIO10<'static>,
    pub speaker: chip::GPIO8<'static>,
    pub amp: chip::GPIO46<'static>,
}
pub struct ButtonPins {
    pub boot: chip::GPIO0<'static>,
    pub key: chip::GPIO18<'static>,
}
/// It has no light of its own.
pub struct LightPins;

macro_rules! pins {
    ($p:ident) => {
        (
            board::WirePins { sda: $p.GPIO15, scl: $p.GPIO14, touch_reset: $p.GPIO40, touch_int: $p.GPIO11 },
            board::ScreenPins { sck: $p.GPIO38, cs: $p.GPIO12, d0: $p.GPIO4, d1: $p.GPIO5, d2: $p.GPIO6, d3: $p.GPIO7, reset: $p.GPIO39 },
            board::SoundPins { mclk: $p.GPIO42, bclk: $p.GPIO9, ws: $p.GPIO45, mic: $p.GPIO10, speaker: $p.GPIO8, amp: $p.GPIO46 },
            board::ButtonPins { boot: $p.GPIO0, key: $p.GPIO18 },
            board::LightPins,
            // (the other end of the UART it starts up on, which nothing here uses: untried, see docs/BOARDS.md)
            $p.GPIO44,
        )
    };
}
pub(crate) use pins;

pub fn wires(i2c: chip::I2C0<'static>, p: WirePins, delay: &Delay) -> Wires {
    let bus = I2c::new(i2c, I2cConfig::default().with_frequency(Rate::from_khz(400))).unwrap().with_sda(p.sda).with_scl(p.scl);
    // reset the touch chip before anything is asked of it
    let mut reset = Output::new(p.touch_reset, Level::Low, OutputConfig::default());
    delay.delay_millis(10);
    reset.set_high();
    delay.delay_millis(100);
    core::mem::forget(reset);
    core::mem::forget(Input::new(p.touch_int, InputConfig::default().with_pull(Pull::Up)));
    Wires(Some(bus))
}

pub fn screen(spi: chip::SPI2<'static>, dma: chip::DMA_CH0<'static>, p: ScreenPins, delay: &Delay) -> Panel {
    Panel::start(spi, dma, p, delay)
}

/// Set to true to test the microphones the way they were set up before the speaker was added
/// (the speaker is off in this mode). For comparing speech recognition.
const MIC_ONLY_TEST: bool = false;

/// The I2S link to both sound chips (its MCLK clocks them, so it's started before they're set up), and the switch of the
/// speaker's amplifier: off until there is something to play.
pub fn sound(i2s: chip::I2S0<'static>, dma: chip::DMA_CH1<'static>, p: SoundPins) -> Option<(audio::Rx, Option<audio::Tx>, Option<Output<'static>>)> {
    if MIC_ONLY_TEST {
        return audio::i2s_rx_only(i2s, dma, p.mclk, p.bclk, p.ws, p.mic).map(|rx| (rx, None, None));
    }
    let (rx, tx) = audio::i2s_duplex(i2s, dma, p.mclk, p.bclk, p.ws, p.mic, p.speaker)?;
    Some((rx, Some(tx), Some(Output::new(p.amp, Level::Low, OutputConfig::default()))))
}

/// BOOT and KEY. (PWR is on the power chip.)
pub fn buttons(p: ButtonPins) -> (Input<'static>, Option<Input<'static>>) {
    let up = || InputConfig::default().with_pull(Pull::Up);
    (Input::new(p.boot, up()), Some(Input::new(p.key, up())))
}

pub struct Light;
impl Light {
    pub fn show(&mut self, _: Glow, _: u64, _: u16) {}
}
pub fn light(_: chip::RMT<'static>, _: chip::RMT_CH0<'static>, _: chip::RMT_CH1<'static>, _: LightPins) -> Light {
    Light
}
