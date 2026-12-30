//! Keyboard Mode: the bot as a USB keyboard with media keys, for any computer, with no Wi-Fi and no DeskBudai app.
//!
//! The ESP32-S3 has one USB port and two things that can have it: the serial link (the log, setting up and flashing) and
//! the USB controller used here. So it's one or the other, chosen as the bot starts. The choice sits in a register that a
//! restart by software doesn't clear, so `give_back` has to be called before the serial link is wanted again.

use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use embassy_futures::join::join;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::{Duration, Timer, with_timeout};
use embassy_usb::{
    Builder, Handler,
    class::hid::{HidBootProtocol, HidSubclass, device::{Config as HidConfig, HidWriter, State}},
};
use esp_hal::{
    interrupt::Priority,
    peripherals::{FROM_CPU_INTR2, GPIO19, GPIO20, LPWR, USB_FS},
    usb::otg::{
        Usb,
        embassy_usb_device::{Config as DriverConfig, Driver},
    },
};
use esp_rtos::embassy::InterruptExecutor;
use static_cell::StaticCell;

use crate::model::Stroke;

static TO_TYPE: Channel<CriticalSectionRawMutex, Stroke, 4> = Channel::new();
/// a computer has taken it as a keyboard, and isn't asleep
static CONFIGURED: AtomicBool = AtomicBool::new(false);
static ASLEEP: AtomicBool = AtomicBool::new(false);

/// There's a computer to type on.
pub fn ready() -> bool {
    CONFIGURED.load(Relaxed) && !ASLEEP.load(Relaxed)
}
/// Type this. False if there's nothing to type on (or it's still busy with the ones before).
pub fn press(s: Stroke) -> bool {
    ready() && TO_TYPE.try_send(s).is_ok()
}

/// Let the serial link have the port again (as it does after a power cut): from the next start, or straight away at one.
pub fn give_back() {
    LPWR::regs().usb_conf().modify(|_, w| w.sw_hw_usb_phy_sel().clear_bit().sw_usb_phy_sel().clear_bit());
}

/// Take the port. It runs from an interrupt, so a computer gets its answers however long the screen takes to draw.
pub fn start(usb: USB_FS<'static>, dp: GPIO20<'static>, dm: GPIO19<'static>, int: FROM_CPU_INTR2<'static>) {
    static EXECUTOR: StaticCell<InterruptExecutor<2>> = StaticCell::new();
    let spawner = EXECUTOR.init(InterruptExecutor::new(int)).start(Priority::Priority1);
    spawner.spawn(keyboard(Usb::new_fs(usb, dp, dm)).unwrap());
}

const KEYS: u8 = 1;
const MEDIA: u8 = 2;
/// What the reports hold. 1: eight modifiers, a spare byte, six keys, as on any keyboard. 2: one media key.
const REPORTS: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x85, KEYS, // a keyboard
    0x05, 0x07, 0x19, 0xE0, 0x29, 0xE7, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02, // modifiers
    0x75, 0x08, 0x95, 0x01, 0x81, 0x01, // spare
    0x19, 0x00, 0x29, 0xDD, 0x15, 0x00, 0x26, 0xDD, 0x00, 0x75, 0x08, 0x95, 0x06, 0x81, 0x00, // keys
    0xC0, //
    0x05, 0x0C, 0x09, 0x01, 0xA1, 0x01, 0x85, MEDIA, // media keys
    0x19, 0x00, 0x2A, 0xFF, 0x03, 0x15, 0x00, 0x26, 0xFF, 0x03, 0x75, 0x10, 0x95, 0x01, 0x81, 0x00, //
    0xC0,
];

struct Watch;
impl Handler for Watch {
    fn enabled(&mut self, _: bool) {
        CONFIGURED.store(false, Relaxed);
    }
    fn reset(&mut self) {
        CONFIGURED.store(false, Relaxed);
        ASLEEP.store(false, Relaxed);
    }
    fn configured(&mut self, yes: bool) {
        CONFIGURED.store(yes, Relaxed);
    }
    // (also how a pulled-out cable looks when there's a battery)
    fn suspended(&mut self, yes: bool) {
        ASLEEP.store(yes, Relaxed);
    }
}

#[embassy_executor::task]
async fn keyboard(usb: Usb<'static>) {
    let mut out = [0u8; 256];
    let (mut config_d, mut bos_d, mut control) = ([0u8; 128], [0u8; 32], [0u8; 64]);
    let mut state = State::new();
    let mut watch = Watch;
    // Espressif's own number for a keyboard made with one of its chips (TinyUSB's usual one)
    let mut config = embassy_usb::Config::new(0x303A, 0x4004);
    config.manufacturer = Some("DeskBudai");
    config.product = Some("DeskBudai Keyboard");
    config.max_power = 500;
    // (the usual setting marks it as several devices in one, which needs more descriptors)
    config.composite_with_iads = false;
    config.device_class = 0;
    config.device_sub_class = 0;
    config.device_protocol = 0;
    let driver = Driver::new(usb, &mut out, DriverConfig::default());
    let mut b = Builder::new(driver, config, &mut config_d, &mut bos_d, &mut [], &mut control);
    b.handler(&mut watch);
    let mut hid = HidWriter::<_, 9>::new(&mut b, &mut state, HidConfig { report_descriptor: REPORTS, request_handler: None, poll_ms: 10, max_packet_size: 16, hid_subclass: HidSubclass::No, hid_boot_protocol: HidBootProtocol::None, interface_name: None });
    let mut device = b.build();
    let typing = async {
        loop {
            let s = TO_TYPE.receive().await;
            let (report, len, times) = match s {
                Stroke::Keys(mods, k) => ([KEYS, mods, 0, k[0], k[1], k[2], k[3], k[4], k[5]], 9, 1),
                Stroke::Media(code, times) => {
                    let [lo, hi] = code.to_le_bytes();
                    ([MEDIA, lo, hi, 0, 0, 0, 0, 0, 0], 3, times)
                }
            };
            let mut up = [0u8; 9];
            up[0] = report[0];
            for _ in 0..times {
                if !ready() {
                    break;
                }
                // down, then up: the up always follows, or the computer would take it as held
                let _ = with_timeout(Duration::from_millis(300), hid.write(&report[..len])).await;
                Timer::after_millis(20).await;
                let _ = with_timeout(Duration::from_millis(300), hid.write(&up[..len])).await;
                Timer::after_millis(15).await;
            }
        }
    };
    join(device.run(), typing).await;
}
