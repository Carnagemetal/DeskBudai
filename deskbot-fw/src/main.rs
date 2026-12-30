//! DeskBudai firmware. Which board it's for, with its pins and chips, is in board.rs.
//!
//! Version 0.2: hardware is proven (screen, touch, I2C scan), so this draws an animated
//! face (see face.rs) that blinks, glances around, follows your finger and falls asleep.
//!
//! Everything printed goes to the USB serial monitor (espflash --monitor).
//! Touch decoding is from memory of the vendor library, which is why the raw bytes are printed too.
#![no_std]
#![no_main]

extern crate alloc;

use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    delay::Delay,
    rng::Rng,
    timer::timg::TimerGroup,
    time::Instant,
};
use esp_println::println;

mod board;
mod face;
mod gfx;
mod haptic;
mod json;
mod model;
mod net;
mod proto;
mod secrets;
mod securelink;
mod ui;
mod ws;
mod audio;
mod settings;
mod taps;
mod ota;
mod usbkeys;

use board::Wires;

esp_bootloader_esp_idf::esp_app_desc!();

// ---- touch chip ----
const TOUCH_ADDR: u8 = 0x5A; // CST92xx family default; the I2C scan will confirm

/// Keyboard Mode counts as having started properly once it's been on this long.
const AWAY_OK_MS: u64 = 5000;
const FRAME_US: u64 = 16_667; // 60 frames a second

/// What the pages and the face are drawn on: every screen shows this, or a part of it.
const W: u16 = 480;
const H: u16 = 480;

// RGB565 colour
const BLACK: u16 = 0x0000;

fn read_touch(i2c: &mut Wires) -> Option<(u16, u16)> {
    let mut b = [0u8; 16];
    i2c.write_read(TOUCH_ADDR, &[0xD0, 0x00], &mut b).ok()?;
    // acknowledge so the chip releases the frame
    let _ = i2c.write(TOUCH_ADDR, &[0xD0, 0x00, 0xAB]);

    if b[6] != 0xAB {
        return None; // not a valid frame
    }
    // b[0] is 0x06 while a finger is down; 0x00 / 0xAB are stale frames after release.
    if (b[0] & 0x0F) != 0x06 {
        return None;
    }
    let points = b[5] & 0x7F;
    if points == 0 {
        return None;
    }
    // Decoding is from memory of the CST92xx vendor driver: check against the raw bytes below.
    let x = ((b[1] as u16) << 4) | ((b[3] as u16) >> 4);
    let y = ((b[2] as u16) << 4) | ((b[3] as u16) & 0x0F);
    Some((x, y))
}

// ---- QMI8658 accelerometer / gyro (register map from the QMI8658 datasheet) ----
const IMU_ADDRS: [u8; 2] = [0x6B, 0x6A];
const IMU_WHO_AM_I: u8 = 0x00; // reads 0x05
const IMU_CTRL1: u8 = 0x02;
const IMU_CTRL2: u8 = 0x03; // accel range and rate
const IMU_CTRL3: u8 = 0x04; // gyro range and rate
const IMU_CTRL7: u8 = 0x08; // enable bits
const IMU_AX_L: u8 = 0x35; // 6 accel bytes (little-endian X, Y, Z) then 6 gyro bytes straight after
const IMU_LSB_PER_G: i64 = 8192; // +-4 g range
const IMU_LSB_PER_DPS: i64 = 64; // +-512 deg/s range

/// Integer square root.
fn isqrt(n: u64) -> u64 {
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Find and start the accelerometer. Returns its I2C address, or None if it isn't there.
fn imu_init(i2c: &mut Wires, delay: &Delay) -> Option<u8> {
    for addr in IMU_ADDRS {
        let mut id = [0u8; 1];
        if i2c.write_read(addr, &[IMU_WHO_AM_I], &mut id).is_ok() {
            println!("IMU candidate at 0x{:02X}, WHO_AM_I = 0x{:02X} (QMI8658 should say 0x05)", addr, id[0]);
            if id[0] != 0x05 && (id[0] == 0x00 || id[0] == 0xFF) {
                continue; // nothing sensible there
            }
            if id[0] != 0x05 {
                println!("  unexpected id, trying it as a QMI8658 anyway");
            }
            let _ = i2c.write(addr, &[IMU_CTRL1, 0x40]); // address auto-increment
            let _ = i2c.write(addr, &[IMU_CTRL2, 0x15]); // accel +-4 g, 250 Hz
            let _ = i2c.write(addr, &[IMU_CTRL3, 0x45]); // gyro +-512 deg/s, 250 Hz
            let _ = i2c.write(addr, &[IMU_CTRL7, 0x03]); // accel and gyro on
            delay.delay_millis(30);
            let mut b = [0u8; 6];
            if i2c.write_read(addr, &[IMU_AX_L], &mut b).is_ok() {
                let v = |i: usize| i16::from_le_bytes([b[i], b[i + 1]]);
                println!("  first accel reading (raw): x {} y {} z {}  (about +-8192 = 1 g)", v(0), v(2), v(4));
            }
            return Some(addr);
        }
    }
    None
}

/// One reading: acceleration in milli-g and turning rate in deg/s, each along the sensor's X, Y, Z.
struct Imu {
    a: (i32, i32, i32),
    g: (i32, i32, i32),
}

fn imu_read(i2c: &mut Wires, addr: u8) -> Option<Imu> {
    let mut b = [0u8; 12];
    i2c.write_read(addr, &[IMU_AX_L], &mut b).ok()?;
    Some(imu_values(&b))
}
fn imu_values(b: &[u8]) -> Imu {
    let v = |i: usize| i16::from_le_bytes([b[i], b[i + 1]]) as i64;
    let mg = |i: usize| (v(i) * 1000 / IMU_LSB_PER_G) as i32;
    let dps = |i: usize| (v(i) / IMU_LSB_PER_DPS) as i32;
    Imu { a: (mg(0), mg(2), mg(4)), g: (dps(6), dps(8), dps(10)) }
}

// A tap is over in a few thousandths of a second, so looking once a frame misses most of them. While taps mean something
// the sensor keeps every reading (about 224 a second with both halves on) and hands them over a frame's worth at a time.
// Registers and the order of things are from SensorLib's QMI8658 driver (MIT) and the QMI8658A datasheet. If it won't, the
// loop looks for itself every few thousandths of a second while it waits for the next frame.
const IMU_CTRL8: u8 = 0x09;
const IMU_CTRL9: u8 = 0x0A; // commands
const IMU_FIFO_CTRL: u8 = 0x14;
const IMU_FIFO_COUNT: u8 = 0x15; // how much is waiting (10 bits, in pairs of bytes), then the state in the top bits
const IMU_FIFO_DATA: u8 = 0x17;
const IMU_STATUSINT: u8 = 0x2D; // bit 7: the command is done
const IMU_CMD_RST_FIFO: u8 = 0x04;
const IMU_CMD_REQ_FIFO: u8 = 0x05;
const IMU_FIFO_STREAM: u8 = 0x02; // the newest 16 readings are kept
const IMU_KEPT: usize = 16 * 12;
const IMU_STEP_US: u32 = 4460;

/// How long a command may take. Other drivers for this chip allow 10 to 1000 ms. The first of these is only for starting
/// and stopping (the screen waits once); the other is for every frame, where a miss is made up in the next.
const IMU_SETUP_MS: u64 = 100;
const IMU_FRAME_MS: u64 = 4;

fn imu_command(i2c: &mut Wires, addr: u8, cmd: u8, wait_ms: u64) -> Option<()> {
    let until = |i2c: &mut Wires, done: bool| {
        let start = Instant::now();
        loop {
            // (the clock is looked at first, so that being interrupted never counts as the chip being late)
            let late = (Instant::now() - start).as_millis() >= wait_ms;
            let mut s = [0u8];
            if i2c.write_read(addr, &[IMU_STATUSINT], &mut s).is_ok() && (s[0] & 0x80 != 0) == done {
                return Some(());
            }
            if late {
                return None;
            }
        }
    };
    i2c.write(addr, &[IMU_CTRL9, cmd]).ok()?;
    let done = until(i2c, true);
    i2c.write(addr, &[IMU_CTRL9, 0x00]).ok()?; // seen
    done?;
    until(i2c, false)
}
/// Start or stop keeping every reading.
fn imu_keep(i2c: &mut Wires, addr: u8, on: bool) -> Option<()> {
    i2c.write(addr, &[IMU_CTRL7, 0x00]).ok()?;
    let ok = (|| {
        i2c.write(addr, &[IMU_CTRL8, 0x80]).ok()?; // commands are answered in STATUSINT, not on a pin
        imu_command(i2c, addr, IMU_CMD_RST_FIFO, IMU_SETUP_MS)?;
        i2c.write(addr, &[IMU_FIFO_CTRL, if on { IMU_FIFO_STREAM } else { 0 }]).ok()
    })();
    // (measuring again, whatever came of that)
    i2c.write(addr, &[IMU_CTRL7, 0x03]).ok()?;
    ok
}
/// The readings kept since last time, oldest first: how many bytes of them (12 for each).
fn imu_kept(i2c: &mut Wires, addr: u8, into: &mut [u8; IMU_KEPT]) -> Option<usize> {
    let mut c = [0u8; 2];
    i2c.write_read(addr, &[IMU_FIFO_COUNT], &mut c).ok()?;
    let n = (2 * ((c[1] as usize & 0x03) << 8 | c[0] as usize)).min(IMU_KEPT) / 12 * 12;
    if n == 0 {
        return Some(0);
    }
    let got = imu_command(i2c, addr, IMU_CMD_REQ_FIFO, IMU_FRAME_MS).and_then(|_| i2c.write_read(addr, &[IMU_FIFO_DATA], &mut into[..n]).ok());
    // back to filling, even if that went wrong: it keeps nothing more until it's told
    i2c.write(addr, &[IMU_FIFO_CTRL, IMU_FIFO_STREAM]).ok()?;
    got.map(|_| n)
}
/// Just the acceleration, in milli-g: for looking between frames when the sensor won't keep its readings.
fn imu_accel(i2c: &mut Wires, addr: u8) -> Option<(i32, i32, i32)> {
    let mut b = [0u8; 12];
    i2c.write_read(addr, &[IMU_AX_L], &mut b[..6]).ok()?;
    Some(imu_values(&b).a)
}
/// How often that is, how many looks fit between two frames (which are twice as far apart on the battery with the screen
/// off), and how many times the sensor is asked to keep its readings, this far apart, before it's left at that.
const LOOK_US: u64 = 4000;
const LOOKS: usize = 8;
const KEEP_TRIES: u8 = 3;
const KEEP_AGAIN_MS: u64 = 5000;

/// How far the total acceleration is from 1 g, in milli-g (0 when sitting still).
fn deviation(x: i32, y: i32, z: i32) -> i32 {
    let (x, y, z) = (x as i64, y as i64, z as i64);
    let mag = isqrt((x * x + y * y + z * z) as u64) as i64;
    (mag - 1000).abs() as i32
}

// How the sensor's axes line up with the screen. The accelerometer reads the push *against*
// gravity, so these signs depend on how the chip is mounted. Test: tip the board so the RIGHT
// edge of the screen goes down. The eyes should swing towards the right edge. If they swing
// left, flip IMU_X_SIGN; if tipping the top edge down swings them the wrong way, flip IMU_Y_SIGN;
// if left/right and up/down are swapped, set IMU_SWAP_XY to true.
const IMU_SWAP_XY: bool = false;
const IMU_X_SIGN: i32 = -1;
const IMU_Y_SIGN: i32 = -1;
// Gyro test: lay the board flat and turn it like a steering wheel; the face should seem to hold still
// in space for a moment (lag behind the turn, then catch up). If it moves the wrong way flip
// GYRO_YAW_SIGN; same for GYRO_PITCH_SIGN when you tip the top edge away from you and back.
const GYRO_YAW_SIGN: i32 = 1;
const GYRO_PITCH_SIGN: i32 = 1;

// ---- the three buttons on the side ----
// They are wired to three different things: BOOT (GPIO0), KEY (GPIO18) and PWR (the AXP2101 power
// chip). The board has no labels, so the log names each one as it is pressed: if the sides are the
// wrong way round, swap these. Only PWR can switch the board back on after a power-down.
const BUTTON_LEFT: Btn = Btn::Boot; // volume down
const BUTTON_MIDDLE: Btn = Btn::Pwr; // tap: new chat; hold 1 s: Studio mode; hold 3 s: power off
/// Held this long and let go (before the 3 s that switch it off), the middle button switches Studio mode.
const STUDIO_MS: u64 = 900;
const BUTTON_RIGHT: Btn = Btn::Key; // volume up

#[derive(Clone, Copy, PartialEq, Debug)]
enum Btn {
    Boot,
    Pwr,
    Key,
}

/// AXP2101 power chip on I2C 0x34. Registers from XPowersLib's AXP2101 driver (MIT): interrupt enable
/// 2 at 0x41 and status 2 at 0x49 (bit 0 PWR released, bit 1 pressed, bit 2 long press, bit 3 short
/// press; a status bit clears by writing 1 to it), and power off: bit 0 of 0x10.
const AXP2101: u8 = 0x34;

fn pmu_init(i2c: &mut Wires) -> bool {
    let mut b = [0u8];
    if i2c.write_read(AXP2101, &[0x41], &mut b).is_err() {
        return false;
    }
    // battery detection on (bit 0 of 0x68, XPowersLib's enableBattDetection)
    let mut d = [0u8];
    if i2c.write_read(AXP2101, &[0x68], &mut d).is_ok() {
        let _ = i2c.write(AXP2101, &[0x68, d[0] | 0x01]);
    }
    i2c.write(AXP2101, &[0x41, b[0] | 0x0F]).is_ok() && i2c.write(AXP2101, &[0x49, 0xFF]).is_ok()
}

/// The battery and USB power, from the power chip (XPowersLib: status 1 at 0x00, bit 3 battery
/// fitted, bit 5 USB power good; status 2 at 0x01, top three bits 001 = charging, bit 3 clear = USB
/// in; charge percent at 0xA4). Returns (battery, usb), or None if the chip didn't answer.
/// Something done to the bot, told apart by the motion sensor.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Move {
    /// lifted after resting a while
    PickedUp,
    /// a short knock on the bot or the desk, then still again
    Knock,
}

/// Tells a knock from being picked up. `dev` is how hard the bot is being moved (milli-g, near 0
/// when still), as used for shaking.
#[derive(Default)]
struct Moves {
    /// the last time it moved at all
    last_move: u64,
    /// a sharp jolt after resting: when, and when it last moved since
    jolt: Option<u64>,
    /// moving steadily after resting: since when
    lift: Option<u64>,
    /// no reaction again straight away
    quiet_until: u64,
}

impl Moves {
    const MOVING: i32 = 120;
    const JOLT: i32 = 650;
    fn feed(&mut self, now: u64, dev: i32) -> Option<Move> {
        let rested = now.saturating_sub(self.last_move);
        let moving = dev >= Self::MOVING;
        let mut out = None;
        if now >= self.quiet_until {
            if let Some(t) = self.jolt {
                // a knock dies away within a quarter of a second; a lift keeps going
                if now.saturating_sub(t) >= 260 {
                    self.jolt = None;
                    out = Some(if now.saturating_sub(self.last_move) >= 120 { Move::Knock } else { Move::PickedUp });
                }
            } else if dev >= Self::JOLT && rested >= 1500 {
                self.jolt = Some(now);
            } else if moving && dev >= 250 && rested >= 3000 && self.lift.is_none() {
                self.lift = Some(now);
            }
            if let Some(t) = self.lift {
                if !moving && now.saturating_sub(self.last_move) > 150 {
                    self.lift = None; // just a nudge
                } else if now.saturating_sub(t) >= 400 && self.jolt.is_none() {
                    self.lift = None;
                    out = Some(Move::PickedUp);
                }
            }
        }
        if moving {
            self.last_move = now;
        }
        if out.is_some() {
            self.jolt = None;
            self.lift = None;
            self.quiet_until = now + 2500;
        }
        out
    }
}

/// The screen's brightness: a bit dimmer on the battery, to make it last, and much dimmer in quiet hours if that's chosen.
fn lit(brightness: u8, on_battery: bool, quiet: bool) -> u8 {
    if quiet {
        (brightness / 4).max(12)
    } else if on_battery { ((brightness as u16 * 7 / 10) as u8).max(16) } else { brightness }
}

fn pmu_battery(i2c: &mut Wires) -> Option<(Option<model::Battery>, bool)> {
    let mut st = [0u8; 2];
    i2c.write_read(AXP2101, &[0x00], &mut st).ok()?;
    let usb = st[0] & 0x20 != 0 && st[1] & 0x08 == 0;
    if st[0] & 0x08 == 0 {
        return Some((None, usb));
    }
    let mut p = [0u8];
    i2c.write_read(AXP2101, &[0xA4], &mut p).ok()?;
    Some((Some(model::Battery { percent: p[0].min(100), charging: st[1] >> 5 == 1 }), usb))
}

/// PWR button edges since the last call: (pressed, released).
fn pmu_key_edges(i2c: &mut Wires) -> (bool, bool) {
    let mut b = [0u8];
    if i2c.write_read(AXP2101, &[0x49], &mut b).is_err() || b[0] & 0x0F == 0 {
        return (false, false);
    }
    let _ = i2c.write(AXP2101, &[0x49, b[0] & 0x0F]);
    let pressed = b[0] & 0x02 != 0;
    let released = b[0] & 0x01 != 0 || b[0] & 0x08 != 0;
    (pressed || b[0] & 0x08 != 0, released)
}

fn pmu_power_off(i2c: &mut Wires) {
    let mut b = [0u8];
    if i2c.write_read(AXP2101, &[0x10], &mut b).is_ok() {
        let _ = i2c.write(AXP2101, &[0x10, b[0] | 0x01]);
    }
}

#[esp_rtos::main]
async fn main(spawner: embassy_executor::Spawner) -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    // heap for Wi-Fi, the bridge messages and voice audio: 64 KB of RAM the bootloader is done with,
    // plus 120 KB more. The main stack gets what internal RAM is left (about 54 KB): keep big buffers
    // out of stack frames (the face and UI strips are the largest users).
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 64 * 1024);
    esp_alloc::heap_allocator!(size: 120 * 1024);
    let (wire_pins, screen_pins, sound_pins, button_pins, light_pins, motor_pin) = board::pins!(p);
    let mut motor = haptic::Motor::new(p.LEDC, motor_pin.into());
    // ---- PSRAM (8 MB on both boards) ----
    // The start holds two screen images for smooth page slides. The rest joins the heap as overflow:
    // ordinary allocations try internal RAM first, and the Wi-Fi driver asks for internal RAM where
    // it needs it, so PSRAM is only used once internal RAM is full.
    let mut frame_cache: Option<(&'static mut [u8], &'static mut [u8])> = None;
    let psram_chip: u32;
    {
        let psram = esp_hal::psram::Psram::new(p.PSRAM, Default::default());
        let (start, size) = psram.raw_parts();
        psram_chip = size as u32;
        if !board::SCREEN && size > 0 {
            // SAFETY: as below, and here all of it is heap
            unsafe {
                esp_alloc::HEAP.add_region(esp_alloc::HeapRegion::new(start, size, esp_alloc::MemoryCapability::External.into()));
            }
            println!("PSRAM: {} KB", size / 1024);
        } else if size >= 2 * ui::FRAME_BYTES + 64 * 1024 {
            // SAFETY: this PSRAM range stays mapped for the rest of the program; the two images and
            // the heap region below don't overlap, and nothing else uses PSRAM
            unsafe {
                frame_cache = Some((
                    core::slice::from_raw_parts_mut(start, ui::FRAME_BYTES),
                    core::slice::from_raw_parts_mut(start.add(ui::FRAME_BYTES), ui::FRAME_BYTES),
                ));
                esp_alloc::HEAP.add_region(esp_alloc::HeapRegion::new(
                    start.add(2 * ui::FRAME_BYTES),
                    size - 2 * ui::FRAME_BYTES,
                    esp_alloc::MemoryCapability::External.into(),
                ));
            }
            println!("PSRAM: {} KB (screen images for page slides, the rest as spare heap)", size / 1024);
        } else {
            println!("PSRAM: not found, page slides are drawn directly");
        }
        core::mem::forget(psram);
    }
    // the scheduler must run before Wi-Fi starts
    let timg0 = TimerGroup::new(p.TIMG0);
    esp_rtos::start(timg0.timer0);
    let seed = { let r = Rng::new(); (r.random() as u64) << 32 | r.random() as u64 };
    let delay = Delay::new();
    println!("deskbot-fw bring-up starting");

    // ---- I2C bus (touch, PMU, codecs, IMU, RTC share it) ----
    let mut i2c = board::wires(p.I2C0, wire_pins, &delay);
    let mut lamp = board::light(p.RMT, p.RMT_CH0, p.RMT_CH1, light_pins);

    println!("I2C scan:");
    for addr in 0x08u8..0x78 {
        let mut one = [0u8; 1];
        if i2c.read(addr, &mut one).is_ok() {
            println!("  device at 0x{:02X}", addr);
        }
    }

    // ---- shake sensor ----
    let imu = imu_init(&mut i2c, &delay);
    match imu {
        Some(a) => println!("IMU running at 0x{:02X}: shake the board to make the face dizzy", a),
        None => println!("IMU not found or not a QMI8658: shake detection is off"),
    }

    has_part(board::TOUCH, i2c.read(TOUCH_ADDR, &mut [0u8; 1]).is_ok());
    has_part(board::MOTION, imu.is_some());

    // ---- display ----
    let mut panel = board::screen(p.SPI2, p.DMA_CH0, screen_pins, &delay);
    println!("{}", if board::SCREEN { "display initialised" } else { "no display on this board" });
    // ---- saved settings ----
    let (mut store, mut prefs) = match settings::Store::open(p.FLASH) {
        Some((st, pr)) => (Some(st), pr),
        None => (None, settings::Settings::default()),
    };
    // ---- Keyboard Mode: a USB keyboard with the buttons it has kept, and no Wi-Fi ----
    // It goes back to Full Mode by itself if it has new firmware, has nothing kept, or has started three times without
    // getting going (AWAY_OK_MS), so it can always be reached again.
    let mut away_tries = None;
    let away = match store.as_mut() {
        Some(st) if board::SCREEN && st.away().0 => {
            let (_, tries) = st.away();
            let ok = tries < 3 && prefs.fw == FW && st.kept().is_some_and(|t| net::with(|s| proto::start_away(s, &t)));
            println!("keyboard mode: {}", if ok { "on, so Wi-Fi is off" } else { "can't start, so back to Full Mode" });
            st.save_away((ok, if ok { tries + 1 } else { 0 }), &prefs);
            away_tries = ok.then_some(());
            ok
        }
        Some(st) => {
            if board::SCREEN && st.has_kept() {
                net::change(|s| s.away = net::Away::Allowed);
            }
            false
        }
        None => false,
    };
    if !away {
        usbkeys::give_back();
    }
    // what the bot's stats page shows that doesn't change: storage, and the PSRAM chip
    {
        let storage = store.as_mut().and_then(|st| st.storage());
        let screens = if frame_cache.is_some() { 2 * ui::FRAME_BYTES as u32 } else { 0 };
        net::with(|s| {
            if let Some((flash, slot, slot_size, image)) = storage {
                s.sys.flash_size = flash;
                s.sys.slot = slot;
                s.sys.slot_size = slot_size;
                s.sys.image_size = image;
            }
            s.sys.psram_chip = psram_chip;
            s.sys.psram_screens = screens;
        });
    }
    // the chip's own temperature sensor
    let mut tsens = esp_hal::tsens::TemperatureSensor::new(p.TSENS, Default::default()).ok();
    let mut sys_sent = 0u64;
    panel.cmd(0x51, &[prefs.brightness]);
    // only the changed parts of the face are sent from now on, so the rest of the screen must start black
    panel.fill_rect(0, 0, W, H, BLACK);

    // ---- audio: I2S first (its MCLK clocks the codecs), then the ES7210 mics and the ES8311 speaker, if it has them ----
    match board::sound(p.I2S0, p.DMA_CH1, sound_pins) {
        Some((rx, tx, pa)) => {
            if board::CODECS {
                delay.delay_millis(5);
                if audio::es7210_init(&mut i2c, 37) {
                    has_part(board::MIC, true);
                    println!("mic: ES7210 ready, hold the face for half a second to talk");
                } else {
                    println!("mic: ES7210 did not answer on I2C 0x40, voice is off");
                }
                if tx.is_none() {
                    println!("speaker: off, testing the microphones alone");
                } else if audio::es8311_init(&mut i2c) {
                    has_part(board::SPEAKER, true);
                    println!("speaker: ES8311 ready");
                } else {
                    println!("speaker: ES8311 did not answer on I2C 0x18, no sound");
                }
            }
            audio::set_volume(&mut i2c, prefs.volume);
            spawner.spawn(audio::audio_task(rx, tx, pa).unwrap());
        }
        None => println!("audio: no I2S, voice and sound are off"),
    }

    // ---- buttons ----
    let (boot_btn, key_btn) = board::buttons(button_pins);
    let pmu_ok = pmu_init(&mut i2c);
    has_part(board::POWER, pmu_ok);
    if board::TALK_BUTTON {
        println!("button: hold BOOT to talk, tap it to stop an answer");
    } else {
        println!(
            "buttons: left {:?} = volume down, middle {:?} = new chat (hold 3 s: power off), right {:?} = volume up{}",
            BUTTON_LEFT,
            BUTTON_MIDDLE,
            BUTTON_RIGHT,
            if pmu_ok { "" } else { " (power chip not answering: PWR button off)" }
        );
    }
    let mut volume = prefs.volume;
    // quiet hours: the most it may be turned up to (percent), and a dim screen
    let mut quiet = (100, false);
    // settings are saved a couple of seconds after the last change, not on every step
    let mut prefs_changed: Option<u64> = None;
    let view = |p: &settings::Settings, saved: bool| ui::SettingsView {
        volume: volume_pct(p.volume),
        brightness: (p.brightness as u32 * 100 / 255) as u8,
        wake_word: p.wake_word,
        saved,
    };
    let mut btn_down: [Option<u64>; 3] = [None; 3]; // when each of BOOT, PWR, KEY went down
    let mut btn_repeat = 0u64;
    let mut pwr_poll = 0u64;
    let mut pwr_tap = false; // PWR went down and up between two checks: release it on the next frame
    let mut powering_off = false;
    let mut battery_read = 0u64;
    // running on the battery (fitted, and no USB power): a dimmer screen, only on while it is used, and
    // warnings as it runs low (the lowest level warned about since it was last charged)
    let mut on_batt = false;
    // picked up or knocked: reacts on the face, and wakes the screen on the next frame
    let mut moves = Moves::default();
    // taps on the body: what tells them apart, a reaction waiting to see if there are more, and whether the sensor keeps
    // every reading for it (None: it couldn't)
    let mut taps = taps::Taps::default();
    let mut meter = taps::Meter::default();
    let mut move_due: Option<Move> = None;
    let mut keeping = Some(false);
    let mut kept = [0u8; IMU_KEPT];
    let mut kept_bad: u32 = 0;
    // it couldn't: how often that's been tried, when to try again, and the looks taken between frames (how long after the
    // one before, and what was felt)
    let mut keep_tries: u8 = 0;
    let mut keep_at: u64 = 0;
    let mut looks = [(0u32, (0i32, 0i32, 0i32)); LOOKS];
    let mut looks_n = 0;
    let mut looked = Instant::now();
    let mut was_test = false;
    let mut imu_quiet: u64 = 0;
    let mut motion_wake = false;
    let mut np_was = false;
    let mut marquee_drawn = 0u64;
    let (mut sign_drawn, mut sign_was) = (0u64, None);
    let mut knock_drawn = 0i32;
    let mut mail_drawn: Option<u32> = None;
    // a coding job's banner (which, and how far up) or "No Internet" (0, 0)
    let mut low_drawn: Option<(u32, i32)> = None;
    let mut seen_peek = 0u32;
    let mut seen_mark = 0u32;
    let mut edge_was = false;
    let mut seen_mail = 0u32;
    // when the next sound of an alert is due; 0: none is up
    let mut alert_next = 0u64;
    let mut asked_drawn: Option<(Option<u32>, bool)> = None;
    let mut art_seen = 0u32;
    let mut batt_warned = 101u8;
    let mut bar_drawn = 0u64;

    // ---- Wi-Fi and PC details: from flash (sent by the app), else secrets.rs ----
    {
        let saved = store.as_mut().and_then(|st| st.load_net()).filter(|n| n.is_set());
        let from_flash = saved.is_some();
        let cfg = saved.unwrap_or_else(settings::NetCfg::built_in);
        println!(
            "network settings: {}",
            if from_flash { "from the DeskBudai app" } else if cfg.is_set() { "built in (secrets.rs)" } else { "not set up yet: connect by USB and open the DeskBudai app" }
        );
        net::init_net(cfg, from_flash);
    }
    // the app sends the details over USB as one line of text (see usb_line below)
    let mut usb = if away {
        usbkeys::start(p.USB_FS, p.GPIO20, p.GPIO19, p.FROM_CPU_INTR2);
        None
    } else {
        esp_hal::usb::usb_serial_jtag::UsbSerialJtag::new(p.USB_DEVICE, p.GPIO20, p.GPIO19, Default::default()).ok()
    };
    let mut usb_buf: alloc::vec::Vec<u8> = alloc::vec::Vec::new();

    // ---- network: runs in the background, the face never waits for it ----
    if !away {
        net::start(&spawner, p.WIFI, seed);
    }
    // the buttons to keep for Keyboard Mode: looked at 2 s after they (or whether it's allowed) last changed
    let mut keep_due: Option<u64> = None;
    let mut keep_seen = net::with(|s| (s.away, s.layout_n));

    // ---- face ----
    let t0 = Instant::now();
    let seed = t0.duration_since_epoch().as_micros() as u32;
    let mut face = face::Face::new(seed);
    face.set_theme(theme_of(prefs.theme));
    face.eye_tint = prefs.eye;
    // it comes on in one of its four ways (shows.rs)
    let mut shows = store.as_ref().map(|s| s.shows()).unwrap_or_default();
    let roll = || Rng::new().random() >> 1;
    let show = |kind: u8, opening: bool, now: u64, speed: u8| face::shows::Show::new(kind, opening, now, speed, false, roll());
    if let Some(kind) = shows.choose(true, roll()).filter(|_| shows.bot && board::SCREEN) {
        face.enter(show(kind, true, 0, shows.speed));
    }
    let mut shows_changed = Some(0u64);
    let (mut seen_shows, mut seen_show_play) = (None, 0u32);
    // one asked for from the app, till the face is there to show it
    let mut show_due: Option<(u8, u64)> = None;
    audio::CUES_ON.store(prefs.cues, core::sync::atomic::Ordering::Relaxed);
    audio::SENS.store(prefs.sens, core::sync::atomic::Ordering::Relaxed);
    audio::MIC.store(prefs.mic, core::sync::atomic::Ordering::Relaxed);
    // what the companion app was last told, the screen-off timer, and a wireless update in progress
    let mut reported: Option<(settings::Settings, u8)> = None;
    let mut link_was = net::Link::NoWifi;
    let mut last_activity = 0u64;
    let mut dimmed = false;
    let mut seen_away_n = 0u32;
    let mut seen_show = 0;
    let mut screen_on = true;
    let mut used_at: u64 = 0; // when the bridge was last told of a touch
    let mut swallow_touch = false;
    let mut seen_wake = 0u32;
    let mut seen_mood = 0u32;
    let mut seen_sky = 0u32;
    // new firmware since last time? It says so once it's connected and has the screen to itself
    let mut news_due = prefs.fw != FW && prefs.fw != [0; 3];
    let mut seen_news = 0u32;
    let mut seen_play = 0u32;
    // which version it had, for as long as it's on
    let was = if prefs.fw != FW { prefs.fw } else { [0; 3] };
    if prefs.fw != FW {
        prefs.fw = FW;
        prefs_changed = Some(0);
    }
    let (mut seen_party, mut party_due, mut party_pop) = (0u32, 0u64, 0u64);
    let mut ota_job: Option<ota::Job> = None;
    let mut ota_last = 0u64;
    let mut ota_drawn = 0u64;
    println!("face running: tap, hold and leave it alone to see the moods");
    println!("swipe left or right for PC stats and the bridge's button pages");
    let mut ui = ui::Ui::new();
    ui.tap_stops = true;
    ui.settings = view(&prefs, store.is_some());
    if let Some((a, b)) = frame_cache.take() {
        ui.set_cache(a, b);
    }
    // with no screen nothing covers the face, and there's only the face
    ui.bubbles = !board::SCREEN;
    let mut snap = seen(net::with(|s| s.clone()));
    let mut was_busy = false;
    let mut seen_msg = 0u32;
    let mut cc_was: Option<net::CcState> = None;
    let mut cc_nudge: u64 = 0;

    // the touch chip sometimes skips a report, so keep a finger "down" for a moment after the last one
    let mut last_press: u64 = 0;
    let mut last_pos: Option<(u16, u16)> = None;
    let mut frames: u32 = 0;
    let mut fps_t: u64 = 0;
    let mut max_dev: i32 = 0;
    let mut imu_fail: u32 = 0;
    // start-up status dot at the bottom of the screen, gone after 12 s:
    // red = no accelerometer found, orange = found but the readings never change, green = working
    let mut imu_lo = (i32::MAX, i32::MAX, i32::MAX);
    let mut imu_hi = (i32::MIN, i32::MIN, i32::MIN);
    let mut imu_gyro_seen = false;
    let mut dot_drawn = false;
    let mut dot_cleared = false;
    let mut input_us: u64 = 0; // reading touch and the motion sensor
    let mut face_us: u64 = 0; // drawing the face, sending excluded
    let mut work_us: u64 = 0; // time spent working per log period, the rest is waiting for the next 60 Hz tick
    let mut last_raw = (0i32, 0i32, 0i32);
    let mut touching = false;
    // it says hello once it has connected, in the sound chosen for that; without the PC, after a while in its usual one
    let mut hello_due = true;
    let mut online_at = 0u64;
    loop {
        let frame_start = Instant::now();
        let now = (frame_start - t0).as_millis();
        if let Some(pos) = read_touch(&mut i2c) {
            last_press = now;
            last_pos = Some(pos);
        }
        if board::TALK_BUTTON && boot_btn.is_low() {
            // BOOT stands in for a finger in the middle of the face: held to talk, a tap stops an answer
            last_press = now;
            last_pos = Some((W / 2, H / 2));
        }
        let mut touch = if now.saturating_sub(last_press) < 90 { last_pos } else { None };
        // ---- screen off after a while idle (set in the companion app); a touch wakes it ----
        // It dims 20 s before going off (10 s on the battery). While the PC is left alone (the bridge says), it goes off
        // after 1 minute whatever the setting, and wakes when someone is back at the PC.
        {
            let snap_now = net::with(|s| (s.msg_n, s.busy, s.wake_n, s.cc_top(), s.pc_away, s.pc_away_n, s.show_n));
            let back_at_pc = snap_now.5 != seen_away_n && !snap_now.4;
            seen_away_n = snap_now.5;
            // the app asked for a page: it should be seen
            let asked_for = core::mem::replace(&mut seen_show, snap_now.6) != snap_now.6;
            let active = touch.is_some()
                || btn_down.iter().any(|b| b.is_some())
                || snap_now.1
                || snap_now.2 != seen_wake
                || asked_for
                // (on the battery only when it starts waiting, not for as long as it does)
                || snap_now.3 == Some(net::CcState::Waiting) && (!on_batt || cc_was != snap_now.3)
                || audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed)
                || audio::RECORDING.load(core::sync::atomic::Ordering::Relaxed)
                || ota_job.is_some()
                || ui.in_conversation()
                || snap_now.0 != seen_msg
                || back_at_pc && !on_batt
                || party_due != 0
                || ui.knock_due()
                || ui.asking()
                || ui.alerting()
                || snap.mail.n != core::mem::replace(&mut seen_mail, snap.mail.n) && snap.mail.n != 0 && !(snap.mail.kind.is_empty() && snap.mail.pill.is_empty())
                || snap.peek.as_ref().is_some_and(|p| p.n != core::mem::replace(&mut seen_peek, p.n))
                || snap.mark.as_ref().is_some_and(|m| m.n != 0 && m.n != core::mem::replace(&mut seen_mark, m.n) && !m.quiet)
                || face.knocking()
                || face.show().is_some()
                // the meeting sign and focus ring are there to be seen (not on the battery, or with nobody at the PC)
                || (snap.meeting.is_some() || snap.focus.is_some()) && !on_batt && !snap_now.4
                || core::mem::take(&mut motion_wake);
            seen_wake = snap_now.2;
            // on the battery it's only on while it's being used, whatever the setting
            let off_ms: u64 = if !board::SCREEN {
                0
            } else if on_batt {
                30_000
            } else if snap_now.4 {
                60_000
            } else {
                prefs.screen_off as u64 * 60_000
            };
            if audio::quiet_now() != quiet {
                quiet = audio::quiet_now();
                if alert_next == 0 {
                    audio::set_volume(&mut i2c, volume.min(volume_reg(quiet.0)));
                }
                if screen_on && !dimmed {
                    panel.cmd(0x51, &[lit(prefs.brightness, on_batt, quiet.1)]);
                }
            }
            let dim_ms: u64 = if on_batt { 10_000 } else { 20_000 };
            let idle = now.saturating_sub(last_activity);
            if active {
                last_activity = now;
                if dimmed {
                    dimmed = false;
                    panel.cmd(0x51, &[lit(prefs.brightness, on_batt, quiet.1)]);
                }
                if !screen_on {
                    screen_on = true;
                    face.wake_up(now);
                    panel.cmd(0x51, &[lit(prefs.brightness, on_batt, quiet.1)]);
                    panel.cmd(0x29, &[]);
                    // the touch that woke the screen doesn't also press anything
                    swallow_touch = touch.is_some();
                    println!("screen: on{}", if back_at_pc { " (back at the PC)" } else { "" });
                }
            } else if screen_on && off_ms > 0 && idle > off_ms {
                screen_on = false;
                dimmed = false;
                panel.cmd(0x28, &[]);
                if on_batt {
                    println!("screen: off (saving the battery)");
                } else if snap_now.4 {
                    println!("screen: off (the PC is left alone)");
                } else {
                    println!("screen: off after {} idle minutes", prefs.screen_off);
                }
            } else if screen_on && !dimmed && off_ms > 0 && idle + dim_ms > off_ms {
                dimmed = true;
                panel.cmd(0x51, &[(prefs.brightness / 4).max(12)]);
            }
            if swallow_touch {
                if touch.is_none() {
                    swallow_touch = false;
                }
                touch = None;
            }
        }
        // ---- side buttons ----
        {
            let idx = |b: Btn| match b {
                Btn::Boot => 0,
                Btn::Pwr => 1,
                Btn::Key => 2,
            };
            let names = [Btn::Boot, Btn::Pwr, Btn::Key];
            let mut switch_off = false;
            let mut level = [boot_btn.is_low() && !board::TALK_BUTTON, btn_down[1].is_some(), key_btn.as_ref().is_some_and(|k| k.is_low())];
            if pmu_ok && now.saturating_sub(pwr_poll) >= 30 {
                pwr_poll = now;
                let (pressed, released) = pmu_key_edges(&mut i2c);
                if pressed && released && btn_down[1].is_none() {
                    // a quick tap between two checks: count it as a press now, release next frame
                    level[1] = true;
                    pwr_tap = true;
                } else if pressed && released {
                    level[1] = false; // released, and pressed again too quickly to matter
                } else if pressed {
                    level[1] = true;
                } else if released {
                    level[1] = false;
                }
            }
            if pwr_tap && btn_down[1].is_some() {
                // the tap's release
                level[1] = false;
                pwr_tap = false;
            }
            for (i, &b) in names.iter().enumerate() {
                let role = if b == BUTTON_LEFT { 0 } else if b == BUTTON_MIDDLE { 1 } else { 2 };
                match (btn_down[i], level[i]) {
                    (None, true) => {
                        btn_down[i] = Some(now);
                        println!("button: {:?} pressed ({})", b, ["left: volume down", "middle: new chat / hold 1 s for Studio mode, 3 s for power off", "right: volume up"][role]);
                        if role != 1 {
                            let step: i16 = if role == 0 { -6 } else { 6 };
                            volume = (volume as i16 + step).clamp(audio::VOLUME_MIN as i16, audio::VOLUME_MAX as i16) as u8;
                            audio::set_volume(&mut i2c, volume.min(volume_reg(quiet.0)));
                            prefs.volume = volume;
                            prefs_changed = Some(now);
                            audio::cue(audio::CUE_TICK);
                            btn_repeat = now + 500;
                        }
                    }
                    (Some(t0), true) => {
                        // Keyboard Mode's other way back, in case the screen can't be used
                        if away && b == Btn::Boot && now.saturating_sub(t0) >= 5000 {
                            if let Some(st) = store.as_mut() {
                                motor.stop();
                                change_mode(false, st, &prefs, &mut panel).await;
                            }
                        }
                        if role == 1 && !powering_off && btn_repeat != t0 && (STUDIO_MS..3000).contains(&now.saturating_sub(t0)) {
                            btn_repeat = t0; // once: a tick says it can be let go
                            audio::cue(audio::CUE_TICK);
                        }
                        if role == 1 && !powering_off && now.saturating_sub(t0) >= 3000 {
                            switch_off = true;
                            println!("button: held 3 s, powering off (press PWR to switch back on)");
                        } else if role != 1 && now >= btn_repeat {
                            // held: keep stepping the volume
                            let step: i16 = if role == 0 { -6 } else { 6 };
                            volume = (volume as i16 + step).clamp(audio::VOLUME_MIN as i16, audio::VOLUME_MAX as i16) as u8;
                            audio::set_volume(&mut i2c, volume.min(volume_reg(quiet.0)));
                            prefs.volume = volume;
                            prefs_changed = Some(now);
                            audio::cue(audio::CUE_TICK);
                            btn_repeat = now + 250;
                        }
                    }
                    (Some(t0), false) => {
                        btn_down[i] = None;
                        if role == 1 && !powering_off && !away && now.saturating_sub(t0) < 3000 {
                            if now.saturating_sub(t0) >= STUDIO_MS {
                                println!("button: studio mode");
                                net::send(net::Cmd::Raw(alloc::string::String::from("{\"t\":\"studio\"}")));
                            } else {
                                println!("button: new chat");
                                net::send(net::Cmd::NewChat);
                            }
                        }
                    }
                    (None, false) => {}
                }
            }
            // the same from the app (never halfway through an update; only a power chip can switch it off)
            match net::with(|s| s.power_req.take()) {
                Some(_) if ota_job.is_some() || powering_off => println!("power: not now"),
                Some(true) => {
                    println!("power: restarting, asked from the app");
                    if let Some(st) = store.as_mut().filter(|_| prefs_changed.is_some()) {
                        st.save(&prefs);
                    }
                    if let Some(st) = store.as_mut().filter(|_| shows_changed.is_some()) {
                        st.save_shows(&shows, &prefs);
                    }
                    panel.fill_rect(0, 0, W, H, BLACK);
                    embassy_time::Timer::after_millis(150).await;
                    motor.stop();
                    esp_hal::system::software_reset();
                }
                Some(false) if pmu_ok => {
                    println!("power: switching off, asked from the app");
                    switch_off = true;
                }
                Some(false) => println!("power: this board can't switch itself off"),
                None => {}
            }
            if switch_off {
                powering_off = true;
                audio::cue(audio::CUE_BYE);
                if let Some(st) = store.as_mut().filter(|_| prefs_changed.is_some()) {
                    prefs_changed = None;
                    st.save(&prefs);
                }
                // it goes in one of its four ways too, if the face can be seen
                face.end_show(now);
                if screen_on && shows.bot && ota_job.is_none() {
                    if let Some(kind) = shows.choose(false, roll()) {
                        ui.home();
                        face.enter(show(kind, false, now, shows.speed));
                        if let Some(st) = store.as_mut() {
                            st.save_shows(&shows, &prefs);
                        }
                    }
                }
            }
            if powering_off && btn_down[idx(BUTTON_MIDDLE)].is_none() && face.show().is_none_or(|s| s.over(s.t(now))) {
                // wait for the goodbye sound, blank the screen, then switch off
                embassy_time::Timer::after_millis(450).await;
                for _ in 0..25 {
                    // (one of your own can be 2.5 s long)
                    if !audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed) {
                        break;
                    }
                    embassy_time::Timer::after_millis(100).await;
                }
                panel.fill_rect(0, 0, W, H, BLACK);
                pmu_power_off(&mut i2c);
                embassy_time::Timer::after_millis(2000).await;
                println!("power: still on (the power chip didn't switch off, perhaps USB keeps it on)");
                net::still_on();
                powering_off = false;
                face.end_show(now);
                ui.face_needs_clear = true;
                ui.invalidate();
            }
        }

        // touching the screen while the bot is talking stops it
        if touch.is_some() && !touching && audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed) {
            audio::hush();
            net::send(net::Cmd::Hush);
        }
        // tells the bridge you're at this bot, so alerts can follow you here (not more than every few seconds)
        if touch.is_some() && !touching && (used_at == 0 || now.saturating_sub(used_at) > 5_000) {
            used_at = now;
            net::send(net::Cmd::Raw(alloc::string::String::from("{\"t\":\"used\"}")));
        }
        touching = touch.is_some();
        if let Some(a) = imu {
            let (most, firm) = snap.taps;
            let test_began = snap.taps_test && !was_test;
            was_test = snap.taps_test;
            if test_began && keeping.is_none() {
                (keep_tries, keep_at) = (0, now);
            }
            let again = keeping.is_none() && most > 0 && keep_tries < KEEP_TRIES && now >= keep_at;
            if again || keeping.is_some_and(|k| k != (most > 0)) {
                keeping = imu_keep(&mut i2c, a, most > 0).map(|_| most > 0);
                println!("taps: {}", match keeping { Some(true) => "listening for them", Some(false) => "off", None => "the sensor won't keep its readings, so looking between frames" });
                (taps, kept_bad, looks_n) = (taps::Taps::default(), 0, 0);
                (keep_tries, keep_at) = (keep_tries.saturating_add(1), now + KEEP_AGAIN_MS);
                // its first readings after stopping aren't to be trusted
                imu_quiet = now + 300;
            }
            if test_began {
                // for the app's log: which way it's listening
                net::send(net::Cmd::Raw(alloc::format!("{{\"t\":\"jolt\",\"how\":\"{}\"}}", if keeping == Some(true) { "kept" } else { "looks" })));
            }
            // a finger on the screen or a button, or its own speaker, is felt too
            let touched = now.saturating_sub(last_press) < 90 || btn_down.iter().any(|b| b.is_some()) || audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed) || ota_job.is_some() || powering_off;
            if touched {
                taps.block();
            }
            let mut tapped = None;
            // one reading, looked at for taps, and told to the app while its live test is on
            let mut look = |step: u32, a: (i32, i32, i32)| {
                let n = taps.feed(step, a, most, firm);
                tapped = tapped.or(n);
                if !snap.taps_test {
                    return;
                }
                let line = match meter.feed(step, &taps, n, firm, touched) {
                    Some(taps::Said::Knock(mg)) => alloc::format!("{{\"t\":\"jolt\",\"mg\":{mg}}}"),
                    Some(taps::Said::Over(mg, what)) => alloc::format!("{{\"t\":\"jolt\",\"mg\":{mg},\"end\":\"{what}\"}}"),
                    None => return,
                };
                net::send(net::Cmd::Raw(line));
            };
            let m = if now < imu_quiet {
                None
            } else if keeping == Some(true) {
                let n = imu_kept(&mut i2c, a, &mut kept);
                // nothing for a second: do without
                kept_bad = if n.is_some_and(|n| n > 0) { 0 } else { kept_bad + 1 };
                if kept_bad >= 60 {
                    println!("taps: the sensor has stopped keeping its readings, so looking between frames");
                    let _ = imu_keep(&mut i2c, a, false);
                    keeping = None;
                    looks_n = 0;
                    keep_at = now + KEEP_AGAIN_MS;
                    imu_quiet = now + 300;
                }
                let mut last = None;
                for b in kept[..n.unwrap_or(0)].chunks_exact(12) {
                    let r = imu_values(b);
                    look(IMU_STEP_US, r.a);
                    last = Some(r);
                }
                last
            } else {
                for &(step, a) in &looks[..core::mem::take(&mut looks_n)] {
                    look(step, a);
                }
                let r = imu_read(&mut i2c, a);
                if let Some(r) = r.as_ref().filter(|_| most > 0) {
                    let t = Instant::now();
                    look((t - looked).as_micros().min(1_000_000) as u32, r.a);
                    looked = t;
                }
                if r.is_none() {
                    imu_fail += 1;
                }
                r
            };
            // (what the vibration motor does to the sensor is nobody's doing)
            let buzzing = matches!(haptic::RAN.load(core::sync::atomic::Ordering::Relaxed), at if at != 0 && (now as u32).wrapping_sub(at) < 350);
            let (tapped, m) = (tapped.filter(|_| !buzzing), m.filter(|_| !buzzing));
            if let Some(n) = tapped {
                // (one that woke the screen doesn't turn the page as well: the bridge sees to that)
                println!("motion: {} taps", n);
                net::send(net::Cmd::Raw(alloc::format!("{{\"t\":\"tap\",\"n\":{n},\"woke\":{}}}", !screen_on)));
                motion_wake = true;
                move_due = None;
            }
            if let Some(m) = m {
                let (x, y, z) = m.a;
                let (gx, gy, gz) = m.g;
                // shaking shows up in both sensors: use whichever is bigger
                let spin = isqrt((gx * gx + gy * gy + gz * gz) as u64) as i32;
                let dev = deviation(x, y, z).max(spin * 3);
                max_dev = max_dev.max(dev);
                if prefs.motion {
                    face.motion(now, dev);
                    move_due = moves.feed(now, dev).or(move_due);
                    match move_due.take_if(|_| !taps.waiting()) {
                        Some(Move::PickedUp) => {
                            face.react(face::Mood::Wow, now, 1400);
                            motion_wake = true;
                            println!("motion: picked up");
                        }
                        Some(Move::Knock) => {
                            face.react(face::Mood::Curious, now, 1600);
                            motion_wake = true;
                            println!("motion: knock");
                        }
                        None => {}
                    }
                }
                let (u, v) = if IMU_SWAP_XY { (y, x) } else { (x, y) };
                face.tilt(now, IMU_X_SIGN * u, IMU_Y_SIGN * v);
                // turning about the screen's vertical axis is the chip's Y rate (X rate if the axes are swapped)
                let (yaw, pitch) = if IMU_SWAP_XY { (gx, gy) } else { (gy, gx) };
                face.gyro(now, GYRO_YAW_SIGN * yaw, GYRO_PITCH_SIGN * pitch);
                last_raw = (x, y, z);
                imu_lo = (imu_lo.0.min(x), imu_lo.1.min(y), imu_lo.2.min(z));
                imu_hi = (imu_hi.0.max(x), imu_hi.1.max(y), imu_hi.2.max(z));
                imu_gyro_seen |= gx != 0 || gy != 0 || gz != 0;
            }
        }
        input_us += (Instant::now() - frame_start).as_micros();
        // ---- bridge state, pages and face ----
        if net::with(|s| s.ver) != snap.ver {
            snap = seen(net::with(|s| s.clone()));
        }
        let now_ms = embassy_time::Instant::now().as_millis();
        ui.mic_level = audio::LEVEL.load(core::sync::atomic::Ordering::Relaxed);
        ui.speech_ended = audio::END_OF_SPEECH.swap(false, core::sync::atomic::Ordering::Relaxed);
        ui.spoke = audio::SPOKE.load(core::sync::atomic::Ordering::Relaxed);
        ui.speaking = audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed);
        if board::SCREEN {
            // a coding job's banner
            let (said, tapped) = ui.peek(&snap, &mut face, now_ms, &mut touch);
            if let Some(t) = said {
                net::change(|s| s.put_msg(net::MsgKind::Toast, t));
            }
            if let Some(n) = tapped {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(alloc::format!("{{\"t\":\"peek\",\"n\":{n}}}")));
            }
        }
        // the task group's mark, and what there is to feel about it
        if board::SCREEN && ui.mark(&snap, &mut face, now_ms, touch) {
            let done = snap.mark.as_ref().is_some_and(|m| m.st == model::MarkSt::Done);
            haptic::alert(if done { haptic::DONE } else { haptic::ALERT });
        }
        motor.run(now, &snap.motor, snap.motor_try);
        match ui.update(now_ms, touch, &snap) {
            Some(ui::Act::Press { id, confirm }) => net::send(net::Cmd::Press { id, confirm }),
            Some(ui::Act::Stats(on)) => {
                net::WANT_STATS.store(on, core::sync::atomic::Ordering::Relaxed);
                net::send(net::Cmd::Stats(on));
            }
            Some(ui::Act::Voice(on)) => {
                // start/stop the mic stream first so no audio is lost at either end
                if on {
                    net::VOICE_FOLLOWUP.store(ui.following_up(), core::sync::atomic::Ordering::Relaxed);
                    net::send(net::Cmd::Voice(true));
                    audio::HANDSFREE.store(ui.handsfree(), core::sync::atomic::Ordering::Relaxed);
                    audio::END_OF_SPEECH.store(false, core::sync::atomic::Ordering::Relaxed);
                    audio::RECORDING.store(true, core::sync::atomic::Ordering::Relaxed);
                    audio::cue(if ui.following_up() { audio::CUE_FOLLOW } else { audio::CUE_LISTEN });
                } else {
                    audio::RECORDING.store(false, core::sync::atomic::Ordering::Relaxed);
                    net::send(net::Cmd::Voice(false));
                    audio::cue(audio::CUE_SENT);
                }
                println!("voice: {}", if on { if ui.handsfree() { "listening (Hey Desk bot)" } else { "listening" } } else { "sent" });
            }
            Some(ui::Act::Setting(change)) => {
                match change {
                    ui::SetAct::Volume(d) => {
                        volume = (volume as i16 + 6 * d as i16).clamp(audio::VOLUME_MIN as i16, audio::VOLUME_MAX as i16) as u8;
                        audio::set_volume(&mut i2c, volume.min(volume_reg(quiet.0)));
                        audio::cue(audio::CUE_TICK);
                        prefs.volume = volume;
                    }
                    ui::SetAct::Brightness(d) => {
                        prefs.brightness = (prefs.brightness as i16 + 32 * d as i16).clamp(16, 255) as u8;
                        panel.cmd(0x51, &[lit(prefs.brightness, on_batt, quiet.1)]);
                    }
                    ui::SetAct::WakeWord => prefs.wake_word = !prefs.wake_word,
                }
                prefs_changed = Some(now);
            }
            Some(ui::Act::Keys(s)) => {
                if usbkeys::press(s) {
                    audio::cue(audio::CUE_TICK);
                    net::change(|s| s.confirm = None);
                } else {
                    net::change(|s| {
                        s.msg = Some((net::MsgKind::Error, alloc::string::String::from("No computer found. Plug the bot in with a USB cable, or wake the computer.")));
                        s.msg_n = s.msg_n.wrapping_add(1);
                    });
                }
            }
            Some(ui::Act::Arm(id)) => {
                audio::cue(audio::CUE_TICK);
                net::change(|s| s.confirm = Some((id, net::ms() + 5000)));
            }
            Some(ui::Act::Away(on)) if ota_job.is_none() && !powering_off => {
                if let Some(st) = store.as_mut() {
                    // (the latest buttons, in case they've only just come)
                    let kept = !on || {
                        let text = net::with(|s| if s.link == net::Link::Online { proto::keep(s, st.keep_room()) } else { alloc::string::String::new() });
                        if text.is_empty() { st.has_kept() } else { st.keep(&text) }
                    };
                    if kept {
                        motor.stop();
                        change_mode(on, st, &prefs, &mut panel).await;
                    }
                }
                net::change(|s| {
                    s.msg = Some((net::MsgKind::Error, alloc::string::String::from("That couldn't be saved, so nothing has changed. Try again.")));
                    s.msg_n = s.msg_n.wrapping_add(1);
                });
            }
            Some(ui::Act::Away(_)) => {}
            Some(ui::Act::VoiceCancel) => {
                audio::RECORDING.store(false, core::sync::atomic::Ordering::Relaxed);
                net::send(net::Cmd::VoiceCancel);
                println!("voice: no follow-up");
            }
            Some(ui::Act::Media(cmd)) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(alloc::format!("{{\"t\":\"np_ctl\",\"cmd\":\"{cmd}\"}}")));
            }
            Some(ui::Act::Permit(id, a)) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(alloc::format!("{{\"t\":\"permit\",\"id\":{id},\"a\":\"{a}\"}}")));
            }
            Some(ui::Act::Mail(rec, tapped)) => {
                use core::sync::atomic::Ordering::Relaxed;
                match rec {
                    Some(0) => {
                        net::send(net::Cmd::Note(0));
                        audio::HANDSFREE.store(ui.note_ends(), Relaxed);
                        audio::END_OF_SPEECH.store(false, Relaxed);
                        audio::RECORDING.store(true, Relaxed);
                        audio::cue(audio::CUE_LISTEN);
                    }
                    Some(how) => {
                        audio::RECORDING.store(false, Relaxed);
                        net::send(net::Cmd::Note(how));
                    }
                    None => {}
                }
                if let Some((n, b)) = tapped {
                    if rec != Some(1) {
                        audio::cue(audio::CUE_TICK);
                    }
                    net::send(net::Cmd::Raw(alloc::format!("{{\"t\":\"ic\",\"n\":{n},\"b\":\"{b}\"}}")));
                }
            }
            Some(ui::Act::All(n, what, carry)) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(alloc::format!("{{\"t\":\"all_{}\",\"n\":{n},\"what\":\"{what}\"}}", if carry { "carry" } else { "hear" })));
            }
            Some(ui::Act::Group(id, start)) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(alloc::format!("{{\"t\":\"tgroup\",\"do\":\"{}\",\"id\":\"{id}\"}}", if start { "start" } else { "end" })));
            }
            Some(ui::Act::Move(page, to)) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(net::with(|s| s.moving(&page, &to, net::ms()))));
            }
            Some(ui::Act::Left) => net::send(net::Cmd::Raw("{\"t\":\"left\"}".into())),
            Some(ui::Act::Stop) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw("{\"t\":\"stop\"}".into()));
            }
            Some(ui::Act::Held) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(alloc::string::String::from("{\"t\":\"hold\"}")));
            }
            Some(ui::Act::Heard) => {
                println!("voice: Hey Desk bot, with a question");
                audio::cue(audio::CUE_LISTEN);
            }
            None => {}
        }
        // an alert is louder than the rest, and goes on until it's answered
        if ui.alert_sounds() {
            if alert_next == 0 {
                audio::set_volume(&mut i2c, volume_reg(quiet.0));
            }
            if now >= alert_next {
                alert_next = now + 4000;
                audio::cue_always(audio::CUE_ALERT);
            }
        } else if alert_next != 0 {
            alert_next = 0;
            audio::set_volume(&mut i2c, volume.min(volume_reg(quiet.0)));
        }
        // the face shows what the PC is doing: curious while Claude works, happy when an answer arrives
        if snap.busy != was_busy {
            was_busy = snap.busy;
            face.react(if snap.busy { face::Mood::Curious } else { face::Mood::Neutral }, now, if snap.busy { 120_000 } else { 50 });
        }
        if snap.msg_n != seen_msg {
            seen_msg = snap.msg_n;
            if matches!(snap.msg, Some((net::MsgKind::Error, _))) {
                audio::cue(audio::CUE_ERROR);
            }
            if matches!(snap.msg, Some((net::MsgKind::Reply, _)) | Some((net::MsgKind::Toast | net::MsgKind::Message | net::MsgKind::Step(..), _))) {
                face.react(face::Mood::Happy, now, 2000);
            }
        }
        // how it starts up and shuts down, as chosen in the app
        if snap.shows.is_some() && snap.shows != seen_shows {
            seen_shows = snap.shows;
            if let Some(new) = snap.shows {
                shows = face::shows::Settings { last: shows.last, ..new };
                shows_changed = Some(now);
            }
        }
        if snap.show_play_n != seen_show_play {
            seen_show_play = snap.show_play_n;
            show_due = Some((snap.show_play, now + 3000));
            face.end_show(now);
        }
        if let Some((kind, until)) = show_due.filter(|_| board::SCREEN) {
            if ui.showing_face() && !ui.face_listening() && !ui.face_thinking() && !powering_off {
                face.enter(face::shows::Show { again: true, ..show(kind, false, now, shows.speed) });
                show_due = None;
            } else if now > until {
                show_due = None;
            }
        }
        // (nobody sees it: what was only for fun is over)
        if !screen_on || !ui.showing_face() {
            face.end_treat(now);
        }
        // a touch skips it, and so does anything else that takes the screen
        if face.show().is_some() && (shows.skip && touch.is_some() || !ui.showing_face()) {
            face.end_show(now);
        }
        if snap.party_n != seen_party {
            seen_party = snap.party_n;
            party_due = now.max(1);
        }
        if party_due != 0 {
            // an answer or another page is up: when the face comes back, unless that takes too long
            if ui.showing_face() && !ui.showing_np(&snap) && !ui.face_listening() && !ui.face_thinking() && !face.knocking() && face.show().is_none() {
                if face.party(now) {
                    party_pop = now + face::POP_MS;
                }
                party_due = 0;
            } else if now.saturating_sub(party_due) > 60_000 {
                party_due = 0;
            }
        }
        if snap.play_n != seen_play {
            seen_play = snap.play_n;
            if model::Idle::is_face(snap.play_what as u32) {
                face.set_idle(snap.idle, now);
                face.show_idle(snap.play_what as u32, now);
                last_activity = now;
            }
        }
        if snap.news_n != seen_news {
            seen_news = snap.news_n;
            news_due = true;
        }
        if news_due {
            face.about(&snap.name, if was != [0; 3] { was } else { snap.was });
        }
        if news_due && now > 3000 && (snap.link == net::Link::Online && snap.upgrade != 0 || now > 15_000) && ui.showing_face() && !ui.showing_np(&snap) && !face.knocking() && face.updated(now, FW, snap.upgrade) {
            news_due = false;
            last_activity = now;
            if snap.upgrade_sound {
                audio::cue(audio::CUE_UPDATED[snap.upgrade.clamp(1, 3) as usize - 1]);
            }
        }
        if hello_due {
            if snap.link == net::Link::Online && online_at == 0 {
                online_at = now;
            }
            let alone = if away { 2_000 } else { 15_000 };
            let waited = now > alone || online_at != 0 && now.saturating_sub(online_at) > 5_000;
            if waited || online_at != 0 && audio::sound_ready(audio::CUE_HELLO) {
                hello_due = false;
                audio::cue(audio::CUE_HELLO);
            }
        }
        // a task is due or coming up
        let talking = snap.busy || audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed) || audio::RECORDING.load(core::sync::atomic::Ordering::Relaxed);
        if let Some(rap) = ui.knock(&snap, &mut face, talking, !ui.showing_np(&snap), now) {
            last_activity = now;
            let (ui::Rap::Knock(hard) | ui::Rap::Card(hard)) = rap;
            audio::cue(if hard { audio::CUE_KNOCK_HARD } else { audio::CUE_KNOCK });
            if matches!(rap, ui::Rap::Card(_)) {
                net::note_knock(ui.knock_text());
            }
        }
        if party_pop != 0 && now >= party_pop {
            party_pop = 0;
            if face.partying() {
                audio::PARTY_SOUND.store(snap.party_s, core::sync::atomic::Ordering::Relaxed);
                audio::cue(audio::CUE_PARTY);
            }
        }
        face.set_idle(snap.idle, now);
        if snap.sky_n != seen_sky {
            seen_sky = snap.sky_n;
            face.weather(snap.sky.0, now, snap.sky.1 as u64);
        }
        // a reaction the AI asked for ("[[do: mood love]]")
        if snap.mood_n != seen_mood {
            seen_mood = snap.mood_n;
            use face::Mood as M;
            const MOODS: [face::Mood; 12] = [M::Neutral, M::Happy, M::Wow, M::Angry, M::Sad, M::Sleepy, M::Love, M::Laugh, M::Curious, M::Wink, M::Yawn, M::Dizzy];
            face.react(MOODS[(snap.mood.0 as usize).min(11)], now, snap.mood.1 as u64);
        }
        // Claude Code on the PC: focused while it works, wide-eyed (again every few seconds) when it
        // needs you, happy when it finishes
        let cc = snap.cc_top();
        if cc != cc_was {
            match cc {
                Some(net::CcState::Working) if !snap.busy => face.react(face::Mood::Curious, now, 600_000),
                Some(net::CcState::Waiting) => face.react(face::Mood::Wow, now, 1500),
                Some(net::CcState::Done) if cc_was == Some(net::CcState::Working) || cc_was == Some(net::CcState::Waiting) => {
                    face.react(face::Mood::Happy, now, 3000)
                }
                _ if cc_was == Some(net::CcState::Working) => face.react(face::Mood::Neutral, now, 50),
                _ => {}
            }
            cc_was = cc;
            cc_nudge = now;
        } else if cc == Some(net::CcState::Waiting) && now.saturating_sub(cc_nudge) > 6000 {
            cc_nudge = now;
            face.react(face::Mood::Wow, now, 1200);
        }
        // listen out for "Hey Desk bot" only when the bot is idle: not mid-question, not talking. (While it thinks, only
        // "stop" counts: the bridge sees to that)
        audio::AMBIENT.store(
            ota_job.is_none() && (screen_on || !on_batt) && prefs.wake_word && !snap.studio && !snap.meeting_deaf && snap.wake_enabled && snap.link == net::Link::Online && (ui.thinking() || !ui.in_conversation() && !snap.busy) && !audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed),
            core::sync::atomic::Ordering::Relaxed,
        );
        face.quiet = snap.meeting.is_some() || snap.focus.as_ref().is_some_and(|f| f.part == "Focus");
        face.listening(ui.face_listening(), ui.mic_level);
        face.thinking(ui.face_thinking());
        // ---- companion app: apply its changes, tell it ours ----
        if let Some(r) = net::with(|s| s.set_req.take()) {
            if let Some(v) = r.volume {
                volume = volume_reg(v);
                audio::set_volume(&mut i2c, volume.min(volume_reg(quiet.0)));
                prefs.volume = volume;
            }
            if let Some(b) = r.brightness {
                prefs.brightness = brightness_reg(b);
                panel.cmd(0x51, &[lit(prefs.brightness, on_batt, quiet.1)]);
            }
            if let Some(w) = r.wake_word {
                prefs.wake_word = w;
            }
            if let Some(t) = r.theme {
                prefs.theme = t.min(2);
                face.set_theme(theme_of(prefs.theme));
                ui.face_needs_clear = true;
            }
            if let Some(e) = r.eye {
                prefs.eye = if e < 0 { None } else { Some(rgb565(e as u32)) };
                face.eye_tint = prefs.eye;
                ui.face_needs_clear = true;
            }
            if let Some(m) = r.screen_off {
                prefs.screen_off = m;
            }
            if let Some(m) = r.motion {
                prefs.motion = m;
            }
            if let Some(c) = r.cues {
                prefs.cues = c;
                audio::CUES_ON.store(c, core::sync::atomic::Ordering::Relaxed);
            }
            if let Some(n) = r.sens {
                prefs.sens = n;
                audio::SENS.store(n, core::sync::atomic::Ordering::Relaxed);
            }
            if let Some(n) = r.mic {
                prefs.mic = n;
                audio::MIC.store(n, core::sync::atomic::Ordering::Relaxed);
            }
            prefs_changed = Some(now);
            last_activity = now;
            println!("settings: changed from the app");
        }
        if let Some((_, play, own)) = face::pixface::take() {
            face.set_own(own, play, now);
            ui.face_needs_clear = true;
        }
        face.own.talking = audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed);
        if snap.link == net::Link::Online && (link_was != net::Link::Online || reported != Some((prefs, found_parts()))) {
            if net::CMDS.try_send(net::Cmd::Raw(settings_json(&prefs, store.is_some()))).is_ok() {
                reported = Some((prefs, found_parts()));
            }
        }
        link_was = snap.link;
        // ---- wireless update: one piece per frame, so the screen keeps going ----
        if let Ok(m) = net::OTA.try_receive() {
            ota_last = now;
            match m {
                net::OtaMsg::Begin { size, crc, board } => {
                    let r = match store.as_mut() {
                        // (an app from before it said has only one board's: the check there is all there is)
                        _ if board.as_deref().is_some_and(|b| b != board::NAME) => Err("that firmware is for another kind of board"),
                        Some(st) => ota::begin(st.flash(), size, crc),
                        None => Err("this board needs one USB flash with the new partition table first"),
                    };
                    match r {
                        Ok(j) => {
                            println!("ota: receiving {} bytes", size);
                            ota_job = Some(j);
                            ui.set_ota(Some(0));
                            audio::hush();
                            ota_reply("ready", "");
                        }
                        Err(e) => {
                            println!("ota: can't start: {}", e);
                            ota_reply("error", &alloc::format!(",\"msg\":\"{}\"", e));
                        }
                    }
                }
                net::OtaMsg::Data { off, data } => {
                    let r = match (ota_job.as_mut(), store.as_mut()) {
                        (Some(j), Some(st)) => ota::write(st.flash(), j, off, &data).map(|_| (j.written, j.percent())),
                        _ => Err("no update in progress"),
                    };
                    match r {
                        Ok((w, pct)) => {
                            ui.set_ota(Some(pct));
                            ota_reply("ack", &alloc::format!(",\"off\":{}", w));
                        }
                        Err(e) => {
                            println!("ota: {}", e);
                            ota_job = None;
                            ui.set_ota(None);
                            ota_reply("error", &alloc::format!(",\"msg\":\"{}\"", e));
                        }
                    }
                }
                net::OtaMsg::End => {
                    let r = match (ota_job.take(), store.as_mut()) {
                        (Some(j), Some(st)) => ota::finish(st.flash(), &j),
                        _ => Err("no update in progress"),
                    };
                    match r {
                        Ok(()) => {
                            println!("ota: done, restarting into the new firmware");
                            ota_reply("done", "");
                            ui.set_ota(Some(100));
                            // let the reply go out, and show that it's all there, then restart
                            for _ in 0..11 {
                                let now = (Instant::now() - t0).as_millis();
                                face.coming(now, snap.upgrade, Some(100));
                                face.frame(&mut panel, now, None);
                                embassy_time::Timer::after_millis(70).await;
                            }
                            motor.stop();
                            esp_hal::system::software_reset();
                        }
                        Err(e) => {
                            println!("ota: {}", e);
                            ui.set_ota(None);
                            ota_reply("error", &alloc::format!(",\"msg\":\"{}\"", e));
                        }
                    }
                }
                net::OtaMsg::Abort => {
                    if ota_job.take().is_some() {
                        println!("ota: cancelled by the bridge");
                    }
                    ui.set_ota(None);
                }
            }
        } else if ota_job.is_some() && (now.saturating_sub(ota_last) > 30_000 || snap.link != net::Link::Online) {
            println!("ota: gave up (no data for 30 s, or the bridge went away)");
            ota_job = None;
            ui.set_ota(None);
        }
        // ---- Keyboard Mode: it has got going, or in Full Mode, buttons to keep (or not to) ----
        if now >= AWAY_OK_MS && away_tries.take().is_some() {
            if let Some(st) = store.as_mut() {
                st.save_away((true, 0), &prefs);
            }
        }
        if !away && board::SCREEN {
            let new = (snap.away, snap.layout_n);
            if keep_seen != new {
                keep_seen = new;
                keep_due = Some(now);
            }
            // (writing to flash holds everything up for a moment)
            if keep_due.is_some_and(|t| now.saturating_sub(t) >= 2000) && ota_job.is_none() && face.show().is_none() && !audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed) && !audio::RECORDING.load(core::sync::atomic::Ordering::Relaxed) {
                keep_due = None;
                if let Some(st) = store.as_mut().filter(|_| snap.link == net::Link::Online) {
                    let text = if snap.away == net::Away::Allowed { proto::keep(&snap, st.keep_room()) } else { alloc::string::String::new() };
                    st.keep(&text);
                }
            }
        }
        // settings: show the latest on the settings page, and save 2 s after the last change
        let v = view(&prefs, store.is_some());
        ui.set_settings(v);
        // ---- the app over USB: one line at a time ----
        if let Some(u) = usb.as_mut() {
            let mut b = [0u8; 64];
            if let Ok(n) = u.read_buffered(&mut b) {
                for &c in &b[..n] {
                    if c == b'\n' {
                        if let Ok(line) = core::str::from_utf8(&usb_buf) {
                            usb_line(line.trim(), &prefs);
                        }
                        usb_buf.clear();
                    } else if usb_buf.len() < 1024 {
                        usb_buf.push(c);
                    }
                }
            }
        }
        // ---- Wi-Fi and PC details to save (or forget) ----
        if let Some(save) = net::take_net_save() {
            match store.as_mut() {
                Some(st) => {
                    if save.is_none() {
                        // another PC's from now on: its buttons aren't this one's
                        st.keep("");
                        net::change(|s| s.away = net::Away::Off);
                    }
                    if st.save_net(save.as_ref()) {
                        println!("network settings: {}", if save.is_some() { "saved" } else { "forgotten" });
                        if let Some(n) = save.as_ref().filter(|n| st.load_net().as_ref() == Some(*n)) {
                            net::net_kept(n);
                        }
                    }
                }
                None => println!("network settings: can't be saved (no \"deskbot\" partition: flash once with partitions.csv)"),
            }
        }
        if prefs_changed.is_some_and(|t| now.saturating_sub(t) >= 2000) {
            prefs_changed = None;
            if let Some(st) = store.as_mut() {
                st.save(&prefs);
                println!("settings: saved");
            }
        }
        if shows_changed.is_some_and(|t| now.saturating_sub(t) >= 2000) && face.show().is_none() {
            // (writing to flash holds everything up for a moment)
            shows_changed = None;
            if let Some(st) = store.as_mut() {
                st.save_shows(&shows, &prefs);
            }
        }
        // a Timer button's countdown has finished (the toast also wakes the screen)
        if net::timer_check(net::ms()) {
            let _ = net::CMDS.try_send(net::Cmd::Raw("{\"t\":\"timer_done\"}".into()));
            audio::cue(audio::CUE_DONE);
        }
        // battery: every 5 s
        if pmu_ok && now.saturating_sub(battery_read) >= 5000 {
            battery_read = now;
            if let Some((b, usb)) = pmu_battery(&mut i2c) {
                ui.battery = b;
                ui.usb = usb;
                net::change_sys(|y| y.power = Some((b, usb)));
                let batt = b.is_some() && !usb && !b.is_some_and(|b| b.charging);
                if batt != on_batt {
                    on_batt = batt;
                    face.calm = batt;
                    motion_wake = true; // plugged in or unplugged: someone is here
                    println!("power: {}", if batt { "on the battery: only on while it's used" } else { "on USB" });
                    if screen_on && !dimmed {
                        panel.cmd(0x51, &[lit(prefs.brightness, on_batt, quiet.1)]);
                    }
                }
                match b {
                    Some(b) if on_batt => {
                        // warn once each at 20%, 10% and 5%
                        if let Some(&level) = [5u8, 10, 20].iter().find(|l| b.percent <= **l && **l < batt_warned) {
                            batt_warned = level;
                            net::battery_low(b.percent);
                            audio::cue(audio::CUE_ERROR);
                        }
                    }
                    _ => batt_warned = 101,
                }
            }
        }
        // Message Animations: a card coming in, or something sent
        if let Some(t) = ui.posts(&snap, &mut face, now, |_| board::SCREEN && screen_on, &mut |_, _, _| None, touch.is_some()) {
            net::change(|s| s.put_msg(net::MsgKind::Toast, t));
        }
        if let Some((n, pace)) = face.post_sound() {
            audio::cue_post(n, pace);
        }
        // No Internet: its film, or its end
        ui.internet(&snap, &mut face, now_ms, |_, _| board::SCREEN && screen_on);
        if let Some((n, pace)) = face.net_sound().filter(|_| snap.internet.sound) {
            audio::cue_post(n, pace);
        }
        // Spotify's song in place of the face: drawn like a page, and the face takes over again after
        let np_now = ui.showing_np(&snap) && face.show().is_none();
        if np_now != np_was {
            np_was = np_now;
            if np_now {
                ui.invalidate();
            } else {
                ui.face_needs_clear = true;
            }
        }
        if snap.art_n != art_seen {
            art_seen = snap.art_n;
            ui.invalidate();
        }
        // an update coming in has the screen to itself, whatever was on it. 14 pictures a second: most of the time is the
        // update's
        let ota = ui.ota();
        if ota.is_some() != face.is_coming() {
            panel.fill_rect(0, 0, W, H, BLACK);
            face.screen_cleared();
            face.about(&snap.name, FW);
            (face.top_reserved, face.bottom_reserved) = (0, 0);
            ota_drawn = 0;
            ui.face_needs_clear = true;
            ui.invalidate();
        }
        face.coming(now, snap.upgrade, ota);
        lamp.show(
            if ota.is_some() {
                board::Glow::Updating
            } else if ui.listening() {
                board::Glow::Listening
            } else if ui.in_conversation() || snap.busy {
                board::Glow::Thinking
            } else if audio::SPEAKING.load(core::sync::atomic::Ordering::Relaxed) {
                board::Glow::Speaking
            } else {
                match snap.link {
                    net::Link::NoWifi => board::Glow::NoWifi,
                    net::Link::Online => board::Glow::Ready,
                    _ => board::Glow::NoPc,
                }
            },
            now,
            if ui.listening() { ui.mic_level } else { audio::SPK_LEVEL.load(core::sync::atomic::Ordering::Relaxed) },
        );
        // (about 190 ms of silence is on its way to the speaker already)
        if let Some(n) = face.coming_sound(now, 190).filter(|_| snap.upgrade_sound) {
            audio::cue(audio::CUE_COMING + n);
        }
        if !board::SCREEN {
            // what it's up to still comes and goes (a knock, a celebration): only the drawing is left out
            face.update(now, touch);
        } else if ota.is_some() {
            if now.saturating_sub(ota_drawn) >= 70 {
                ota_drawn = now;
                face.frame(&mut panel, now, None);
            }
        } else if !screen_on {
            // nobody can see it: nothing to draw until it's on again
        } else if ui.showing_face() && !np_now {
            if ui.face_needs_clear {
                ui.face_needs_clear = false;
                (asked_drawn, mail_drawn, low_drawn) = (None, None, None);
                if face.posting().is_some() {
                    face.screen_taken(); // (it draws on all of it anyway)
                } else {
                    panel.fill_rect(0, 0, W, H, BLACK);
                    face.screen_cleared();
                }
                ui.bar_needs_redraw();
                ui.sign_needs_redraw();
            }
            face.room = ui.sign_rows(&snap).is_none() && snap.timer.is_none() && snap.link == net::Link::Online && !ui.mail_pill(&snap);
            if !face.room {
                face.end_treat(now);
            }
            // the status bar sits over the top of the face, except while the face shows "!" or "?"
            // up there (listening / thinking), or is showing off about an update
            let clear_top = !(ui.face_listening() || ui.face_thinking() || face.showing_off() || face.partying());
            // the meeting sign or focus ring takes the bar's place (a timer or a lost link still shows with the ring)
            let sign = if clear_top { ui.sign_rows(&snap) } else { None };
            let bar = clear_top && sign.is_none_or(|_| snap.meeting.is_none() && (snap.timer.is_some() || snap.link != net::Link::Online));
            // the task group's border and pill. The pill takes the bar's place, but not a timer's or a lost link's
            let framed = clear_top && sign.is_none() && !face.knocking();
            let bar = bar && !(framed && ui.mark_pill(&snap, now_ms) && snap.timer.is_none() && snap.link == net::Link::Online);
            let mark = if framed { ui.mark_rows(&snap, now_ms, bar) } else { None };
            let edge = if framed { ui.mark_edge(&snap, now_ms) } else { None };
            ui.set_edge(edge);
            let reserve = sign.or(mark).map_or(0, |s| s.0).max(if bar { ui::BAR_ROWS } else { 0 });
            if face.top_reserved != reserve {
                if reserve < face.top_reserved || !bar {
                    panel.fill_rect(0, 0, W, ui::BAR_ROWS.max(face.top_reserved) as u16, BLACK);
                }
                ui.sign_needs_redraw();
                face.top_reserved = reserve;
                ui.bar_needs_redraw();
                bar_drawn = 0;
            }
            // the song's scrolling line under the face
            let marquee = ui.showing_marquee(&snap, now_ms) && !face.showing_off();
            // the words after a knock
            let words = face.knock_words(now);
            // who has been asked, while several AIs think, and "Tap to Stop"
            let asked = Some((ui.asked_all(&snap), ui.stop_pill())).filter(|a| (a.0.is_some() || a.1) && face.posting().is_none());
            // what Intercom has waiting
            let mail = ui.mail_pill(&snap).then_some(snap.mail.n);
            // a coding job's banner, or that there's no internet
            let low = ui.peeking(&snap, now_ms).map(|up| (snap.peek.as_ref().map_or(1, |p| p.n.max(1)), up)).or(ui.net_label(&snap, &face).then_some((0, 0)));
            let want = if let Some(s) = sign {
                s.1
            } else if asked.is_some() {
                H as i32 - ui.under_face(&snap)
            } else if words.is_some() {
                H as i32 - ui::KNOCK_Y
            } else if mail.is_some() {
                H as i32 - ui::ASKED_Y
            } else if let Some((n, _)) = low {
                H as i32 - if n > 0 { ui::PEEK_Y } else { ui::ASKED_Y }
            } else if marquee {
                (ui::MARQUEE_STRIPS * 16) as i32
            } else {
                mark.map_or(0, |m| m.1)
            };
            // (something else is under the face: it has the border drawn into it)
            let under = asked.is_some() || words.is_some() || mail.is_some() || low.is_some() || marquee;
            if face.bottom_reserved != want {
                let rows = want.max(face.bottom_reserved) as u16;
                panel.fill_rect(0, H - rows, W, rows, BLACK);
                (knock_drawn, asked_drawn, mail_drawn, low_drawn) = (0, None, None, None);
                face.bottom_reserved = want;
                face.screen_cleared();
                ui.sign_needs_redraw();
            }
            // (with neither, the ring's sides have to be wiped too)
            if sign != sign_was || edge.is_some() != edge_was {
                (knock_drawn, asked_drawn, mail_drawn, low_drawn) = (0, None, None, None);
                (sign_was, edge_was) = (sign, edge.is_some());
                panel.fill_rect(0, 0, W, H, BLACK);
                face.screen_cleared();
                ui.bar_needs_redraw();
                ui.sign_needs_redraw();
                (bar_drawn, sign_drawn) = (0, 0);
            }
            let (t, s0) = (Instant::now(), panel.send_us);
            let card = ui.card_picture(now, &face);
            face.frame_with(&mut panel, now, touch, card);
            let marquee = marquee && sign.is_none() && asked.is_none() && mail.is_none() && low.is_none();
            if mail.is_some() && mail != mail_drawn && sign.is_none() && asked.is_none() && words.is_none() {
                ui.render_mail_over_face(&mut panel, &snap);
            }
            mail_drawn = mail;
            if let Some((n, up)) = low.filter(|l| low_drawn != Some(*l) && sign.is_none() && asked.is_none() && words.is_none() && mail.is_none()) {
                if n > 0 {
                    ui.render_peek_over_face(&mut panel, &snap, up);
                } else {
                    ui.render_net_over_face(&mut panel);
                }
            }
            low_drawn = low;
            if marquee && now.saturating_sub(marquee_drawn) >= 50 {
                marquee_drawn = now;
                ui.render_marquee_over_face(&mut panel, &snap, now_ms);
            }
            if asked.is_some() && asked != asked_drawn && sign.is_none() {
                ui.render_asked_over_face(&mut panel, &snap);
            }
            asked_drawn = asked;
            if let Some(up) = words.filter(|up| *up != knock_drawn && sign.is_none() && asked.is_none()) {
                knock_drawn = up;
                ui.render_knock_over_face(&mut panel, up);
            }
            face_us += (Instant::now() - t).as_micros().saturating_sub(panel.send_us - s0);
            // (with the ring up, the two are drawn as one: see below)
            // (eyes that went right to the side have wiped a piece of the border)
            let hit = ui.mark_hit(core::mem::take(&mut face.brushed));
            if mark.is_some() {
                if now.saturating_sub(sign_drawn) >= if hit { 40 } else { ui.mark_gap(&snap, now_ms) } {
                    sign_drawn = now;
                    ui.render_mark_over_face(&mut panel, &snap, now_ms, bar, if under { H as i32 - want } else { H as i32 }, marquee);
                }
            } else if bar && sign.is_none() && now.saturating_sub(bar_drawn) >= 250 {
                bar_drawn = now;
                ui.render_bar_over_face(&mut panel, &snap, now_ms);
            }
            if sign.is_some() && now.saturating_sub(sign_drawn) >= 250 {
                sign_drawn = now;
                ui.render_sign_over_face(&mut panel, &snap, now_ms, bar);
            }
        } else if ui.needs_draw(&snap, now_ms) {
            ui.render(&mut panel, &snap, now_ms);
        }

        if board::SCREEN && !dot_drawn && now >= 2500 && ui.showing_face() && face.show().is_none() {
            dot_drawn = true;
            let colour = match imu {
                None => 0xF800u16, // red
                Some(_) if imu_lo == imu_hi || (imu_hi.0 - imu_lo.0 == 0 && imu_hi.1 - imu_lo.1 == 0 && imu_hi.2 - imu_lo.2 == 0) => 0xFD20, // orange
                Some(_) => 0x07E0, // green
            };
            panel.fill_rect(228, 456, 24, 12, colour);
            println!(
                "IMU status dot: {} (accel range seen x {}..{} y {}..{} z {}..{}, gyro seen: {})",
                if colour == 0xF800 { "red, no sensor" } else if colour == 0x07E0 { "green, working" } else { "orange, readings never change" },
                imu_lo.0, imu_hi.0, imu_lo.1, imu_hi.1, imu_lo.2, imu_hi.2, imu_gyro_seen
            );
        }
        if dot_drawn && !dot_cleared && now >= 12000 && ui.showing_face() && face.show().is_none() {
            dot_cleared = true;
            panel.fill_rect(228, 456, 24, 12, BLACK);
        }

        // keep to 60 frames a second: wait out whatever is left of this frame's 16.7 ms
        let used = (Instant::now() - frame_start).as_micros();
        work_us += used;
        // (half as often on the battery with the screen off: only touches and movement to look out for)
        let frame_us = if on_batt && !screen_on { FRAME_US * 2 } else { FRAME_US };
        if used < frame_us {
            let mut left = frame_us - used;
            // a tap is over sooner than the next frame, so if the sensor doesn't keep its readings, look for one meanwhile
            if let Some(a) = imu.filter(|_| snap.taps.0 > 0 && keeping != Some(true) && now >= imu_quiet) {
                while left > LOOK_US && looks_n < LOOKS {
                    embassy_time::Timer::after_micros(LOOK_US).await;
                    if let Some(felt) = imu_accel(&mut i2c, a) {
                        let t = Instant::now();
                        looks[looks_n] = ((t - looked).as_micros().min(1_000_000) as u32, felt);
                        (looked, looks_n) = (t, looks_n + 1);
                    }
                    left = frame_us.saturating_sub((Instant::now() - frame_start).as_micros());
                }
            }
            embassy_time::Timer::after_micros(left).await;
        } else {
            embassy_futures::yield_now().await;
        }

        frames += 1;
        if now - fps_t >= 2000 {
            let n = frames.max(1) as u64;
            // the bot's stats page: the screen loop, memory and temperature
            {
                let period = (now - fps_t).max(1) * 1000;
                let heap = esp_alloc::HEAP.stats();
                let (mut ru, mut rs, mut pu, mut ps) = (0usize, 0usize, 0usize, 0usize);
                for r in heap.region_stats.iter().flatten() {
                    if r.capabilities.contains(esp_alloc::MemoryCapability::External) {
                        pu += r.used;
                        ps += r.size;
                    } else {
                        ru += r.used;
                        rs += r.size;
                    }
                }
                let temp = tsens.as_mut().and_then(|t| t.get_temperature().to_celsius()).map(|c| (c * 10.0) as i16);
                let fps = (frames as u64 * 1000 / (now - fps_t).max(1)) as u16;
                let cpu = (work_us * 100 / period).min(100) as u8;
                let (iu, du, su) = ((input_us / n) as u32, (face_us / n) as u32, (panel.send_us / n) as u32);
                net::change_sys(|y| {
                    y.fps = fps;
                    y.cpu = cpu;
                    y.input_us = iu;
                    y.draw_us = du;
                    y.send_us = su;
                    y.parts_us = core::array::from_fn(|i| (face::PART_US[i].swap(0, core::sync::atomic::Ordering::Relaxed) as u64 / n) as u32);
                    y.ram_used = ru as u32;
                    y.ram_size = rs as u32;
                    y.psram_used = pu as u32;
                    y.psram_size = ps as u32;
                    y.temp_x10 = temp;
                    y.known = true;
                });
                // the stats don't bump the shared version (no redraw everywhere), so copy them here
                snap.sys = net::with(|s| s.sys.clone());
                // and the same for the app, every 2 s (its live meters)
                if now.saturating_sub(sys_sent) >= 2_000 {
                    sys_sent = now;
                    let _ = net::CMDS.try_send(net::Cmd::Raw(net::sys_json()));
                }
            }
            println!(
                "{} fps | per frame: {} us busy ({} us input, {} us drawing, {} us sending, {} KB) | mood {:?} | shake {} mg, {} failed reads | accel {} {} {}",
                frames as u64 * 1000 / (now - fps_t).max(1),
                work_us / n,
                input_us / n,
                face_us / n,
                panel.send_us / n,
                face.bytes_sent as u64 / n / 1024,
                face.mood,
                max_dev,
                imu_fail,
                last_raw.0,
                last_raw.1,
                last_raw.2
            );
            work_us = 0;
            input_us = 0;
            face_us = 0;
            panel.send_us = 0;
            face.bytes_sent = 0;
            frames = 0;
            max_dev = 0;
            fps_t = now;
        }
    }
}

// ------------------------------------------------------------------ companion app ---

/// Which parts answered (a bit each, in the order of `board::PART_NAMES`).
static PARTS: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);
fn has_part(i: usize, there: bool) {
    if there {
        PARTS.fetch_or(1 << i, core::sync::atomic::Ordering::Relaxed);
    }
}
fn found_parts() -> u8 {
    PARTS.load(core::sync::atomic::Ordering::Relaxed)
}
/// The app shows what this bot can and can't do: true or false for a part that was looked for, "maybe" for one that can't
/// be asked, and "none" for one this board never has.
fn parts_json() -> alloc::string::String {
    let mut out = alloc::string::String::new();
    for (i, n) in board::PART_NAMES.iter().enumerate() {
        let is = match board::PARTS[i] {
            board::Part::Fixed => "true",
            board::Part::Ask if found_parts() & (1 << i) != 0 => "true",
            board::Part::Ask => "false",
            board::Part::Unsure => "\"maybe\"",
            board::Part::Never => "\"none\"",
        };
        out.push_str(&alloc::format!("{}\"{}\":{}", if i == 0 { "{" } else { "," }, n, is));
    }
    out.push('}');
    out
}
/// What the pages go by. With no screen: nothing that needs one, so that a press of the talk button can never land on
/// something nobody can see, least of all Allow.
fn seen(mut s: model::Shared) -> model::Shared {
    if !board::SCREEN {
        (s.permit, s.np) = (None, None);
        s.mail = Default::default();
        s.pages.clear();
        s.layout.clear();
        s.start.clear();
        s.show.clear();
        s.auto.clear();
    }
    s
}
/// This firmware's version, as three numbers.
const FW: [u8; 3] = {
    let b = env!("CARGO_PKG_VERSION").as_bytes();
    let (mut v, mut n, mut i) = ([0u8; 3], 0, 0);
    while i < b.len() && n < 3 {
        if b[i] == b'.' {
            n += 1;
        } else {
            v[n] = v[n] * 10 + (b[i] - b'0');
        }
        i += 1;
    }
    v
};
fn theme_of(n: u8) -> face::Theme {
    match n {
        0 => face::Theme::Classic,
        1 => face::Theme::Mecha,
        _ => face::Theme::Flow,
    }
}

fn rgb565(rgb: u32) -> u16 {
    let (r, g, b) = ((rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF);
    (((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)) as u16
}

fn rgb888(c: u16) -> u32 {
    let (r, g, b) = ((c >> 11) as u32 & 31, (c >> 5) as u32 & 63, c as u32 & 31);
    ((r * 255 / 31) << 16) | ((g * 255 / 63) << 8) | (b * 255 / 31)
}

fn volume_pct(v: u8) -> u8 {
    ((v.clamp(audio::VOLUME_MIN, audio::VOLUME_MAX) - audio::VOLUME_MIN) as u32 * 100 / (audio::VOLUME_MAX - audio::VOLUME_MIN) as u32) as u8
}

fn volume_reg(pct: u8) -> u8 {
    audio::VOLUME_MIN + ((pct.min(100) as u32 * (audio::VOLUME_MAX - audio::VOLUME_MIN) as u32 + 50) / 100) as u8
}

fn brightness_reg(pct: u8) -> u8 {
    ((pct.min(100) as u32 * 255 + 50) / 100).max(16) as u8
}

/// Restart in Keyboard Mode, or back in Full Mode. Only comes back if that couldn't be saved.
async fn change_mode(away: bool, st: &mut settings::Store, prefs: &settings::Settings, panel: &mut board::Panel) {
    println!("keyboard mode: {}, restarting", if away { "on" } else { "off" });
    st.save(prefs);
    if !st.save_away((away, 0), prefs) {
        return;
    }
    panel.fill_rect(0, 0, W, H, BLACK);
    embassy_time::Timer::after_millis(150).await;
    usbkeys::give_back();
    esp_hal::system::software_reset();
}

/// The settings as the companion app sees them.
/// A line from the DeskBudai app over USB. The app opens the bot's USB port and sends:
///   DESKBUDAI HELLO          -> DESKBUDAI OK {"version":..,"set_up":..,"ssid":..}
///   DESKBUDAI SET {json}     -> DESKBUDAI OK saved, or DESKBUDAI ERR <why>
///   DESKBUDAI FORGET         -> DESKBUDAI OK forgotten
/// The replies go out on the same port, so they share it with the log; the app looks for lines
/// starting "DESKBUDAI ". The password and token are never printed.
fn usb_line(line: &str, _prefs: &settings::Settings) {
    let Some(rest) = line.strip_prefix("DESKBUDAI ") else { return };
    let (cmd, arg) = rest.split_once(' ').unwrap_or((rest, ""));
    match cmd {
        "HELLO" => {
            let (cfg, _) = net::net_cfg();
            let mut out = alloc::string::String::from("{\"version\":\"");
            out.push_str(env!("CARGO_PKG_VERSION"));
            out.push_str("\",\"board\":\"");
            out.push_str(board::NAME);
            out.push_str("\",\"set_up\":");
            out.push_str(if cfg.is_set() { "true" } else { "false" });
            out.push_str(",\"ssid\":");
            json::push_str_lit(&mut out, &cfg.ssid);
            out.push('}');
            println!("DESKBUDAI OK {}", out);
        }
        "SET" => {
            let (cur, _) = net::net_cfg();
            match json::parse(arg).and_then(|v| net::net_from_json(&v, &cur)) {
                Some(n) => {
                    net::set_net_now(n);
                    println!("DESKBUDAI OK saved");
                }
                None => println!("DESKBUDAI ERR those details aren't complete or are too long"),
            }
        }
        "STATUS" => println!("DESKBUDAI OK {}", net::status_json()),
        "FORGET" => {
            net::forget_net();
            println!("DESKBUDAI OK forgotten");
        }
        _ => println!("DESKBUDAI ERR unknown command"),
    }
}

/// The chip's own address (its MAC), which no other has: A4:CF:12:7D:10:C8.
struct Uid;
impl core::fmt::Display for Uid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for (i, b) in esp_hal::efuse::base_mac_address().as_bytes().iter().enumerate() {
            write!(f, "{}{b:02X}", if i > 0 { ":" } else { "" })?;
        }
        Ok(())
    }
}

fn settings_json(p: &settings::Settings, saved: bool) -> alloc::string::String {
    let eye = p.eye.map(|c| rgb888(c) as i64).unwrap_or(-1);
    alloc::format!(
        "{{\"t\":\"settings\",\"volume\":{},\"brightness\":{},\"wake_word\":{},\"theme\":{},\"eye\":{},\"screen_off\":{},\"cues\":{},\"motion\":{},\"sens\":{},\"mic\":{},\"version\":\"{}\",\"board\":\"{}\",\"uid\":\"{}\",\"parts\":{},\"saved\":{},\"ota\":{}}}",
        volume_pct(p.volume),
        (p.brightness as u32 * 100 / 255) as u8,
        p.wake_word,
        p.theme,
        eye,
        p.screen_off,
        p.cues,
        p.motion,
        p.sens,
        // (-1: this board has only the one)
        if board::CODECS { p.mic as i8 } else { -1 },
        env!("CARGO_PKG_VERSION"),
        board::NAME,
        Uid,
        parts_json(),
        saved,
        saved
    )
}

fn ota_reply(state: &str, extra: &str) {
    let _ = net::CMDS.try_send(net::Cmd::Raw(alloc::format!("{{\"t\":\"ota\",\"state\":\"{}\"{}}}", state, extra)));
}
