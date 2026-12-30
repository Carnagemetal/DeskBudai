//! One WS2812 light, sent its colour by the RMT peripheral. The same goes to two pins, as the light isn't on the same one
//! on every version of the board.
use esp_hal::{
    Blocking,
    gpio::Level,
    peripherals as chip,
    rmt::{PulseCode, Rmt, RmtConfig, TxChannel, TxConfig},
    time::Rate,
};

use crate::board::Glow;

pub struct Light {
    out: Option<[TxChannel<'static, Blocking>; 2]>,
    shown: Option<[u8; 3]>,
}

impl Light {
    pub fn start(rmt: chip::RMT<'static>, a: chip::RMT_CH0<'static>, b: chip::RMT_CH1<'static>, first: chip::GPIO48<'static>, second: chip::GPIO38<'static>) -> Light {
        static RMT: static_cell::StaticCell<Rmt<'static, Blocking>> = static_cell::StaticCell::new();
        // 0.1 us a tick
        let cfg = TxConfig::default().with_tick_rate(Rate::from_mhz(10));
        let out = Rmt::new(rmt, RmtConfig::default()).ok().and_then(|r| {
            let r: &'static Rmt<'static, Blocking> = RMT.init(r);
            Some([r.tx_channel(a, cfg).ok()?.with_pin(first), r.tx_channel(b, cfg).ok()?.with_pin(second)])
        });
        if out.is_none() {
            esp_println::println!("light: couldn't be started");
        }
        Light { out, shown: None }
    }

    /// `level` is how loud it is (0..=1000), for listening and speaking.
    pub fn show(&mut self, g: Glow, now: u64, level: u16) {
        // a slow breath, 0..=100 and back every two seconds
        let t = (now % 2000) as i32;
        let breath = if t < 1000 { t / 10 } else { (2000 - t) / 10 };
        let loud = 25 + level.min(1000) as i32 * 75 / 1000;
        // (it's a very bright little light: 60 of 255 at the most)
        let ((r, g, b), much) = match g {
            Glow::NoWifi => ((60, 0, 0), 10 + breath * 6 / 10),
            Glow::NoPc => ((60, 26, 0), 10 + breath * 6 / 10),
            Glow::Ready => ((0, 0, 0), 0),
            Glow::Listening => ((0, 20, 60), loud),
            Glow::Thinking => ((36, 0, 60), 10 + breath * 9 / 10),
            Glow::Speaking => ((0, 60, 12), loud),
            Glow::Updating => ((40, 40, 40), 10 + breath * 6 / 10),
        };
        let c = [r, g, b].map(|v| (v * much / 100) as u8);
        if self.shown == Some(c) {
            return;
        }
        self.shown = Some(c);
        // green, red, blue, highest bit first. A 0 is 0.3 us high and 0.9 low, a 1 is 0.9 and 0.3
        let bits = (c[1] as u32) << 16 | (c[0] as u32) << 8 | c[2] as u32;
        let codes: [PulseCode; 24] = core::array::from_fn(|i| {
            let (high, low) = if bits >> (23 - i) & 1 == 1 { (9, 3) } else { (3, 9) };
            PulseCode::new(Level::High, high, Level::Low, low)
        });
        for ch in self.out.iter_mut().flatten() {
            let _ = ch.transmit(&codes);
        }
    }
}
