//! The Waveshare 2.16's screen: 480 x 480 AMOLED over QSPI (a CO5300).
use esp_hal::{
    Blocking,
    delay::Delay,
    dma::DmaTxBuf,
    dma_rx_buffer, dma_tx_buffer,
    gpio::{Level, Output, OutputConfig},
    peripherals as chip,
    spi::{
        Mode,
        master::{Address, Command, Config as SpiConfig, DataMode, Spi, SpiDma, SpiDmaTransfer},
    },
    time::{Instant, Rate},
};
use esp_println::println;

// ---- panel geometry. If the picture is shifted or clipped, change the offsets. ----
const W: u16 = crate::W;
const H: u16 = crate::H;
const X_OFF: u16 = 0;
const Y_OFF: u16 = 0;

// ---- the screen's bus ----
/// The screen link's clock. The ESP32-S3 can do 80 at most, which HaloWatch (MIT) uses on a sister board with the
/// same screen chip and pins. If the picture has speckles or wrong colours, go back to 40.
const QSPI_MHZ: u32 = 80;
/// The buffer pixels are sent from in the background: one strip of the face or a page.
const STRIP_LEN: usize = 480 * 16 * 2;
// ---- pixel staging buffer for solid fills: 4 rows of 480 RGB565 pixels ----
const FILL_LEN: usize = 480 * 2 * 4;

/// The screen's bus. A strip goes out by itself while the next one is drawn, so whatever uses the bus next first waits
/// for it to finish (`Panel::ready`).
enum Bus<'d> {
    Idle(SpiDma<'static, Blocking>, DmaTxBuf),
    Sending(SpiDmaTransfer<'d, Blocking, DmaTxBuf>),
    /// only for a moment, while the bus is handed from one state to the other
    Moving,
}

pub struct Panel {
    bus: Bus<'static>,
    /// microseconds the screen loop spent on sending pixels, waiting included, since the log line last printed
    pub send_us: u64,
}

impl Panel {
    pub fn start(spi: chip::SPI2<'static>, dma: chip::DMA_CH0<'static>, p: super::ScreenPins, delay: &Delay) -> Panel {
        let dma_rx = dma_rx_buffer!(64).unwrap(); // nothing is ever read from the screen
        let dma_tx = dma_tx_buffer!(FILL_LEN).unwrap(); // commands and plain fills
        let strip = dma_tx_buffer!(STRIP_LEN).unwrap(); // pixels, sent while the next strip is drawn
        let spi = Spi::new(spi, SpiConfig::default().with_frequency(Rate::from_mhz(QSPI_MHZ)).with_mode(Mode::_0))
            .unwrap()
            .with_sck(p.sck)
            .with_cs(p.cs)
            .with_sio0(p.d0)
            .with_sio1(p.d1)
            .with_sio2(p.d2)
            .with_sio3(p.d3)
            .with_dma(dma)
            .with_buffers(dma_rx, dma_tx);
        let mut reset = Output::new(p.reset, Level::High, OutputConfig::default());
        let mut panel = Panel { bus: Bus::Idle(spi, strip), send_us: 0 };
        panel.init(&mut reset, delay);
        core::mem::forget(reset);
        panel
    }

    /// Wait for the strip being sent, if there is one, and take the bus and its buffer. Put them back in `self.bus`.
    fn ready(&mut self) -> (SpiDma<'static, Blocking>, DmaTxBuf) {
        match core::mem::replace(&mut self.bus, Bus::Moving) {
            Bus::Idle(spi, buf) => (spi, buf),
            Bus::Sending(t) => t.wait(),
            Bus::Moving => unreachable!(),
        }
    }

    /// Raw QSPI write: `opcode` and the 24-bit `addr` go out on one line, data on `mode`. Returns once it's sent.
    /// `data` is FILL_LEN bytes at most.
    fn write_raw(&mut self, mode: DataMode, opcode: u8, addr: u32, data: &[u8]) {
        let (mut spi, buf) = self.ready();
        let r = spi.half_duplex_write(
            mode,
            Command::_8Bit(opcode as u16, DataMode::Single),
            Address::_24Bit(addr, DataMode::Single),
            0,
            data,
        );
        self.bus = Bus::Idle(spi, buf);
        if let Err(e) = r {
            println!("QSPI write failed (opcode {:02X}): {:?}", opcode, e);
        }
    }

    /// Start sending pixels (STRIP_LEN bytes at most) and return without waiting. They're copied first, so `data` can
    /// be drawn on again straight away.
    fn send_pixels(&mut self, addr: u32, data: &[u8]) {
        self.send_rows(addr, data, data.len(), data.len(), 1);
    }

    /// The same for `rows` rows of `len` bytes, each starting `stride` after the last: they go straight from the bigger
    /// picture they're part of into the buffer they're sent from.
    fn send_rows(&mut self, addr: u32, data: &[u8], len: usize, stride: usize, rows: usize) {
        let (spi, mut buf) = self.ready();
        for (to, from) in buf.as_mut_slice().chunks_exact_mut(len).zip(data.chunks(stride)).take(rows) {
            to.copy_from_slice(&from[..len]);
        }
        buf.set_length(len * rows);
        let r = spi.half_duplex_write_buffer(
            DataMode::Quad,
            Command::_8Bit(0x32, DataMode::Single),
            Address::_24Bit(addr, DataMode::Single),
            0,
            len * rows,
            buf,
        );
        self.bus = match r {
            Ok(t) => Bus::Sending(t),
            Err((e, spi, buf)) => {
                println!("QSPI pixels failed: {:?}", e);
                Bus::Idle(spi, buf)
            }
        };
    }

    /// A display command with parameters: opcode 0x02, command byte in the middle of the address.
    pub fn cmd(&mut self, cmd: u8, params: &[u8]) {
        self.write_raw(DataMode::Single, 0x02, (cmd as u32) << 8, params);
    }

    fn set_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) {
        let (x0, x1) = (x0 + X_OFF, x1 + X_OFF);
        let (y0, y1) = (y0 + Y_OFF, y1 + Y_OFF);
        self.cmd(0x2A, &[(x0 >> 8) as u8, x0 as u8, (x1 >> 8) as u8, x1 as u8]);
        self.cmd(0x2B, &[(y0 >> 8) as u8, y0 as u8, (y1 >> 8) as u8, y1 as u8]);
    }

    fn init(&mut self, reset: &mut Output<'_>, delay: &Delay) {
        reset.set_low();
        delay.delay_millis(10);
        reset.set_high();
        delay.delay_millis(120);

        self.cmd(0x11, &[]); // sleep out
        delay.delay_millis(120);
        self.cmd(0xFE, &[0x00]);
        self.cmd(0xC4, &[0x80]);
        self.cmd(0x3A, &[0x55]); // RGB565
        self.cmd(0x53, &[0x20]);
        self.cmd(0x63, &[0xFF]);
        self.cmd(0x29, &[]); // display on
        delay.delay_millis(20);
        self.cmd(0x51, &[0xD0]); // brightness
        self.cmd(0x35, &[0x00]); // tearing effect on
    }

    /// Fill a rectangle with one colour. x, y, w, h should be even (the chip needs that).
    pub fn fill_rect(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) {
        if w == 0 || h == 0 || x + w > W || y + h > H {
            return;
        }
        self.set_window(x, y, x + w - 1, y + h - 1);

        let total = w as usize * h as usize * 2;
        let mut stage = [0u8; FILL_LEN];
        for px in stage[..core::cmp::min(FILL_LEN, total)].chunks_exact_mut(2) {
            px[0] = (color >> 8) as u8;
            px[1] = color as u8;
        }

        let mut sent = 0;
        let mut first = true;
        while sent < total {
            let n = core::cmp::min(FILL_LEN, total - sent);
            // 0x2C starts the RAM write, 0x3C continues it
            let addr = if first { 0x002C00 } else { 0x003C00 };
            self.write_raw(DataMode::Quad, 0x32, addr, &stage[..n]);
            sent += n;
            first = false;
        }
    }
}

impl crate::face::Canvas for Panel {
    /// Send a block of RGB565 pixels (big-endian bytes) to the window at (x, y). The last strip of it is still on its
    /// way when this returns.
    fn blit(&mut self, x: u16, y: u16, w: u16, h: u16, data: &[u8]) {
        let started = Instant::now();
        self.set_window(x, y, x + w - 1, y + h - 1);
        let mut first = true;
        for chunk in data.chunks(STRIP_LEN) {
            // 0x2C starts the RAM write, 0x3C continues it
            let addr = if first { 0x002C00 } else { 0x003C00 };
            self.send_pixels(addr, chunk);
            first = false;
        }
        self.send_us += (Instant::now() - started).as_micros();
    }
    /// Part of a strip (no bigger than STRIP_LEN).
    fn blit_part(&mut self, x: u16, y: u16, w: u16, h: u16, data: &[u8], stride: usize) {
        let started = Instant::now();
        self.set_window(x, y, x + w - 1, y + h - 1);
        self.send_rows(0x002C00, data, w as usize * 2, stride, h as usize);
        self.send_us += (Instant::now() - started).as_micros();
    }
}
