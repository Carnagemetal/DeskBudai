//! Wi-Fi, the TCP/IP stack and the link to the PC bridge.
//!
//! The UI never waits on the network: this side writes what it hears into `SHARED` and takes
//! button presses from `CMDS`. The bridge speaks JSON over a WebSocket (see the bridge README).

use alloc::{
    string::String,
    vec::Vec,
};

use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use embassy_executor::Spawner;
use embassy_futures::select::{Either4, select4};
use embassy_net::{
    IpAddress, IpEndpoint, Runner, Stack, StackResources,
    tcp::TcpSocket,
    udp::{PacketMetadata, UdpSocket},
};
use embassy_sync::{blocking_mutex::Mutex, blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::{Duration, Instant, Timer};
use esp_println::println;
use esp_radio::wifi::{AuthenticationMethodConfig, Config, ConnectionError, DisconnectReason, Interface, Password, Ssid, WifiController, sta::StationConfig};
use sha2::{Digest, Sha256};
use static_cell::StaticCell;

use crate::json::{self, Json};
use crate::securelink::{Handshake, KIND_LEN, Opener, Role, SEED_LEN, Sealer, TAG_LEN};
use crate::settings::NetCfg;
use crate::ws::{self, Mask, find, take_frame};

// ------------------------------------------------------------------ shared state ---

pub use crate::model::*;

pub static SHARED: Mutex<CriticalSectionRawMutex, RefCell<Shared>> = Mutex::new(RefCell::new(Shared::new()));

/// Whether the UI is showing the stats page (so a new bridge session knows to subscribe).
pub static WANT_STATS: AtomicBool = AtomicBool::new(false);

pub fn ms() -> u64 {
    Instant::now().as_millis()
}

/// "25:00", or "1:05:00" for an hour or more.
pub fn mmss(secs: u32) -> String {
    let mut t = String::new();
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    let _ = if h > 0 {
        core::fmt::Write::write_fmt(&mut t, format_args!("{h}:{m:02}:{s:02}"))
    } else {
        core::fmt::Write::write_fmt(&mut t, format_args!("{m}:{s:02}"))
    };
    t
}

/// Update the bot's own stats.
pub fn change_sys(f: impl FnOnce(&mut SysStats)) {
    // no redraw of other pages for this: the stats page redraws every second anyway
    with(|s| f(&mut s.sys));
}

/// The bot's own stats as a message for the app: percentages for the page's rings, and the details.
pub fn sys_json() -> String {
    let y = with(|s| s.sys.clone());
    let pct = |a: u32, b: u32| if b == 0 { 0 } else { (a as u64 * 100 / b as u64) as u32 };
    let up = ms() / 1000;
    let mut t = String::new();
    let _ = core::fmt::Write::write_fmt(
        &mut t,
        format_args!(
            "{{\"t\":\"sys\",\"fps\":{},\"cpu\":{},\"ram_pct\":{},\"psram_pct\":{},\"flash_pct\":{},\"ram_used\":{},\"ram_size\":{},\"psram_used\":{},\"psram_size\":{},\"psram_chip\":{},\"flash_size\":{},\"image_size\":{},\"slot_size\":{},\"slot\":\"{}\",\"uptime\":\"{}h {}m\",\"input_us\":{},\"draw_us\":{},\"send_us\":{},\"parts_us\":{:?}",
            y.fps,
            y.cpu,
            pct(y.ram_used, y.ram_size),
            pct(y.psram_used + y.psram_screens, y.psram_chip),
            pct(y.image_size, y.slot_size),
            y.ram_used,
            y.ram_size,
            y.psram_used,
            y.psram_size,
            y.psram_chip,
            y.flash_size,
            y.image_size,
            y.slot_size,
            y.slot,
            up / 3600,
            up / 60 % 60,
            y.input_us,
            y.draw_us,
            y.send_us,
            y.parts_us
        ),
    );
    if let Some(r) = y.rssi {
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!(",\"rssi\":{r}"));
    }
    if let Some(c) = y.temp_x10 {
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!(",\"temp\":{}", c / 10));
    }
    if let Some((battery, usb)) = y.power {
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!(",\"usb\":{usb}"));
        if let Some(b) = battery {
            let _ = core::fmt::Write::write_fmt(&mut t, format_args!(",\"battery\":{},\"charging\":{}", b.percent, b.charging));
        }
    }
    t.push('}');
    t
}

/// The battery is running low: a message on the bot, and one for the bridge's log.
pub fn battery_low(percent: u8) {
    change(|s| {
        let mut t = String::from("Battery low: ");
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{percent}%. Plug in USB to charge."));
        s.msg = Some((MsgKind::Toast, t));
        s.msg_n = s.msg_n.wrapping_add(1);
    });
    println!("battery: low ({percent}%)");
}

/// Asked to switch off, and it didn't.
pub fn still_on() {
    change(|s| {
        s.msg = Some((MsgKind::Note, String::from("Still on: unplug the USB cable, then switch it off again.")));
        s.msg_n = s.msg_n.wrapping_add(1);
    });
}

/// The words of the last knock, as a card: the face wasn't there to do it.
pub fn note_knock(words: String) {
    change(|s| s.put_msg(MsgKind::Note, words));
}

/// Ends a timer whose time is up: shows "Time's up" and returns true (the caller plays the sound).
pub fn timer_check(now: u64) -> bool {
    if !with(|s| s.timer_due(now)) {
        return false;
    }
    change(Shared::time_up);
    true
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

// ------------------------------------------------------------------ Wi-Fi and the PC ---
//
// Where to connect: from the bot's flash (sent by the app), or secrets.rs in a firmware built
// with them. Changes sent over Wi-Fi are tried first: they are only saved once the bot reaches the
// bridge with them, and the old ones come back after 90 s if it can't.

struct NetState {
    cfg: NetCfg,
    /// goes up on every change, so the Wi-Fi and bridge tasks know to start again
    n: u32,
    /// a change on trial: the details to go back to, and by when it must have worked (ms)
    trial: Option<(NetCfg, u64)>,
    /// waiting for main to save to flash: Some(Some(..)) save, Some(None) forget
    save: Option<Option<NetCfg>>,
    /// the details in use are the ones in the bot's own flash
    kept: bool,
}

static NET: Mutex<CriticalSectionRawMutex, RefCell<NetState>> = Mutex::new(RefCell::new(NetState {
    cfg: NetCfg { ssid: String::new(), pass: String::new(), ip: [0; 4], port: 0, token: String::new() },
    n: 0,
    trial: None,
    save: None,
    kept: false,
}));

fn net<R>(f: impl FnOnce(&mut NetState) -> R) -> R {
    NET.lock(|s| f(&mut s.borrow_mut()))
}

/// The details in use, and their change counter.
pub fn net_cfg() -> (NetCfg, u32) {
    net(|s| (s.cfg.clone(), s.n))
}

fn net_n() -> u32 {
    net(|s| s.n)
}

/// At start-up: the details to use, and whether they came from the bot's own flash.
pub fn init_net(cfg: NetCfg, kept: bool) {
    let set_up = cfg.is_set();
    net(|s| {
        s.cfg = cfg;
        s.kept = kept;
    });
    change(|s| s.net_set_up = set_up);
}

/// New details from the app over USB: used and saved straight away.
pub fn set_net_now(cfg: NetCfg) {
    let set_up = cfg.is_set();
    net(|s| {
        s.cfg = cfg.clone();
        s.n = s.n.wrapping_add(1);
        s.trial = None;
        s.kept = false;
        s.save = Some(Some(cfg));
    });
    change(|s| {
        s.net_set_up = set_up;
        s.last_drop = "new settings from the app";
    });
}

/// New details sent over Wi-Fi: tried, and kept only if the bot reaches the bridge with them.
/// The same PC at a new address: keep it, without leaving Wi-Fi. Not while new details are on trial.
fn moved_pc(was: &NetCfg, ip: [u8; 4]) -> bool {
    net(|s| {
        if s.trial.is_some() || s.cfg.token != was.token || s.cfg.ip != was.ip {
            return false;
        }
        s.cfg.ip = ip;
        s.kept = false; // until it's in the flash and reads back the same (net_kept)
        s.save = Some(Some(s.cfg.clone()));
        true
    })
}

fn set_net_trial(cfg: NetCfg) {
    net(|s| {
        let old = s.trial.take().map(|(o, _)| o).unwrap_or_else(|| s.cfg.clone());
        s.cfg = cfg;
        s.n = s.n.wrapping_add(1);
        s.trial = Some((old, ms() + 90_000));
    });
    change(|s| s.last_drop = "new settings from the app");
}

/// Forget the details (the app's Forget, or a fresh start): the bot waits to be set up again.
pub fn forget_net() {
    net(|s| {
        s.cfg = NetCfg::default();
        s.n = s.n.wrapping_add(1);
        s.trial = None;
        s.kept = false;
        s.save = Some(None);
    });
    change(|s| s.net_set_up = false);
}

/// For main: details waiting to be saved to (or wiped from) flash.
pub fn take_net_save() -> Option<Option<NetCfg>> {
    net(|s| s.save.take())
}

/// From main: these are in the flash now, and read back the same.
pub fn net_kept(cfg: &NetCfg) {
    net(|s| s.kept = s.cfg == *cfg);
}

/// The bridge answered: details that were built in (secrets.rs) go into the bot's own flash, so that
/// the next firmware doesn't need them in it.
fn keep_built_in() {
    net(|s| {
        if !s.kept && s.trial.is_none() && s.save.is_none() {
            s.save = Some(Some(s.cfg.clone()));
        }
    });
}

/// The bridge answered with the details on trial: keep them.
fn trial_worked() -> bool {
    net(|s| match s.trial.take() {
        Some(_) => {
            s.kept = false;
            s.save = Some(Some(s.cfg.clone()));
            true
        }
        None => false,
    })
}

/// Wait until the details change (checked twice a second).
async fn net_changed(n: u32) {
    while net_n() == n {
        Timer::after(Duration::from_millis(500)).await;
    }
}

/// Puts the old details back if the ones on trial haven't reached the bridge in time.
#[embassy_executor::task]
async fn trial_task() {
    loop {
        Timer::after(Duration::from_secs(1)).await;
        let reverted = net(|s| match &s.trial {
            Some((_, by)) if ms() > *by => {
                let (old, _) = s.trial.take().unwrap();
                s.cfg = old;
                s.n = s.n.wrapping_add(1);
                true
            }
            _ => false,
        });
        if reverted {
            println!("network settings: the new ones didn't work within 90 s, back to the old ones");
            change(|s| s.last_drop = "new settings didn't work, went back");
        }
    }
}

/// Details from a "net_set" message (the app over Wi-Fi, or the USB line): anything left out is
/// kept as it is, so the Wi-Fi password never has to be sent again just to change the PC address.
pub fn net_from_json(v: &Json, base: &NetCfg) -> Option<NetCfg> {
    let mut c = base.clone();
    if let Some(x) = v.str("ssid") {
        c.ssid = x.into();
    }
    if let Some(x) = v.str("pass") {
        c.pass = x.into();
    }
    if let Some(x) = v.str("token") {
        c.token = x.into();
    }
    if let Some(p) = v.num("port") {
        c.port = p.clamp(1.0, 65535.0) as u16;
    }
    if let Some(ip) = v.str("ip") {
        let mut parts = ip.split('.').map(|x| x.parse::<u8>());
        let mut a = [0u8; 4];
        for x in a.iter_mut() {
            *x = parts.next()?.ok()?;
        }
        if parts.next().is_some() {
            return None;
        }
        c.ip = a;
    }
    c.valid().then_some(c)
}

pub enum Cmd {
    Press { id: String, confirm: bool },
    Stats(bool),
    /// start (true) or finish (false) a spoken question; the audio itself comes from audio::CHUNKS
    Voice(bool),
    /// stop sending speech (the user tapped to cut it short)
    Hush,
    /// a recording for Intercom: start (0), finish (1), or throw it away (2)
    Note(u8),
    /// start a new conversation with Claude
    NewChat,
    /// stop recording and tell the bridge to throw it away
    VoiceCancel,
    /// start (true) or end (false) a burst of speech for the wake-word check; audio from audio::CHUNKS
    Hear(bool),
    /// a ready-made JSON message from main (settings, wireless update progress)
    Raw(String),
}

/// A wireless update, from the bridge to main (which owns the flash).
pub enum OtaMsg {
    /// a new firmware image of `size` bytes is coming; `crc` is its CRC-32, `board` whose it is
    Begin { size: u32, crc: u32, board: Option<String> },
    /// `data` goes at byte `off` of the image
    Data { off: u32, data: Vec<u8> },
    /// all sent: check it and switch to it
    End,
    /// the bridge gave up
    Abort,
}
pub static OTA: Channel<CriticalSectionRawMutex, OtaMsg, 2> = Channel::new();

pub static CMDS: Channel<CriticalSectionRawMutex, Cmd, 8> = Channel::new();
/// The question being recorded is a follow-up (so the bridge stays quiet if nothing was said).
pub static VOICE_FOLLOWUP: AtomicBool = AtomicBool::new(false);

/// Queue a command for the bridge. Dropped if the queue is full (the user can tap again).
pub fn send(cmd: Cmd) {
    let _ = CMDS.try_send(cmd);
}

// ------------------------------------------------------------------ start-up ---

/// How joining Wi-Fi is going, for the app's setup (over USB).
static WIFI_WHY: AtomicU8 = AtomicU8::new(0);

/// {"wifi":"joining" | "ok" | "password" | "missing","bridge":bool}
pub fn status_json() -> String {
    let wifi = ["joining", "ok", "password", "missing"][WIFI_WHY.load(Ordering::Relaxed).min(3) as usize];
    let bridge = with(|s| s.link == Link::Online);
    alloc::format!("{{\"wifi\":\"{}\",\"bridge\":{},\"board\":\"{}\"}}", wifi, bridge, crate::board::NAME)
}

static RESOURCES: StaticCell<StackResources<5>> = StaticCell::new();

pub fn start(spawner: &Spawner, wifi: esp_hal::peripherals::WIFI<'static>, seed: u64) {
    let controller = match WifiController::new(wifi, Default::default()) {
        Ok(c) => c,
        Err(e) => {
            println!("Wi-Fi failed to start: {:?}", e);
            return;
        }
    };
    let device = Interface::station();
    let (stack, runner) = embassy_net::new(
        device,
        embassy_net::Config::dhcpv4(Default::default()),
        RESOURCES.init(StackResources::new()),
        seed,
    );
    spawner.spawn(trial_task().unwrap());
    spawner.spawn(wifi_task(controller).unwrap());
    spawner.spawn(net_task(runner).unwrap());
    spawner.spawn(bridge_task(stack).unwrap());
}

#[embassy_executor::task]
async fn net_task(mut runner: Runner<'static, Interface>) {
    runner.run().await
}

#[embassy_executor::task]
async fn wifi_task(mut wifi: WifiController<'static>) {
    loop {
        let (cfg, n) = net_cfg();
        if cfg.ssid.is_empty() {
            println!("Wi-Fi: not set up yet: connect the bot by USB and open the DeskBudai app");
            net_changed(n).await;
            continue;
        }
        let (Ok(ssid), Ok(pw)) = (Ssid::try_from(cfg.ssid.as_str()), Password::try_from(cfg.pass.as_str())) else {
            println!("Wi-Fi name or password is too long");
            net_changed(n).await;
            continue;
        };
        let auth = if cfg.pass.is_empty() { AuthenticationMethodConfig::Open } else { AuthenticationMethodConfig::WpaWpa2Personal(pw) };
        let sta = StationConfig::default().with_ssid(ssid).with_authentication(auth);
        if wifi.is_connected() {
            let _ = wifi.disconnect_async().await;
        }
        if let Err(e) = wifi.set_config(&Config::Station(sta)) {
            println!("Wi-Fi config rejected: {:?}", e);
            net_changed(n).await;
            continue;
        }
        WIFI_WHY.store(0, Ordering::Relaxed);
        // stay on this network until the details change
        while net_n() == n {
            println!("Wi-Fi: connecting to {}", cfg.ssid);
            match wifi.connect_async().await {
                Ok(_) => {
                    println!("Wi-Fi: connected");
                    WIFI_WHY.store(1, Ordering::Relaxed);
                    // wait for a drop or new settings, reading the signal strength every 5 s
                    let changed = loop {
                        if let Ok(r) = wifi.rssi() {
                            change_sys(|y| y.rssi = Some(r.clamp(-127, 0) as i8));
                        }
                        match embassy_futures::select::select3(wifi.wait_for_disconnect_async(), net_changed(n), Timer::after(Duration::from_secs(5))).await {
                            embassy_futures::select::Either3::First(_) => break false,
                            embassy_futures::select::Either3::Second(()) => break true,
                            embassy_futures::select::Either3::Third(()) => {
                                if !wifi.is_connected() {
                                    break false;
                                }
                            }
                        }
                    };
                    change_sys(|y| y.rssi = None);
                    WIFI_WHY.store(0, Ordering::Relaxed);
                    if changed {
                        println!("Wi-Fi: new settings, joining again");
                        let _ = wifi.disconnect_async().await;
                    } else {
                        println!("Wi-Fi: disconnected");
                    }
                    change(|s| {
                        s.link = Link::NoWifi;
                        s.ip = None;
                        if !changed {
                            s.wifi_drops = s.wifi_drops.wrapping_add(1);
                            s.last_drop = "Wi-Fi dropped";
                        }
                    });
                }
                Err(e) => {
                    println!("Wi-Fi: connect failed: {:?}", e);
                    if let ConnectionError::Failed(info) = &e {
                        let why = match info.reason {
                            // a wrong password shows up as the key exchange never finishing
                            DisconnectReason::AuthenticationFailed | DisconnectReason::HandshakeTimeout | DisconnectReason::FourWayHandshakeTimeout => 2,
                            DisconnectReason::NoAccessPointFound | DisconnectReason::NoAccessPointFoundWithCompatibleSecurity | DisconnectReason::NoAccessPointFoundInAuthmodeThreshold | DisconnectReason::NoAccessPointFoundInRssiThreshold => 3,
                            _ => 0,
                        };
                        WIFI_WHY.store(why, Ordering::Relaxed);
                    }
                    let _ = embassy_futures::select::select(Timer::after(Duration::from_secs(5)), net_changed(n)).await;
                }
            }
        }
    }
}

// ------------------------------------------------------------------ bridge link ---

#[embassy_executor::task]
async fn bridge_task(stack: Stack<'static>) {
    let mut rx_buf = alloc::vec![0u8; 4096];
    // 16 KB send buffer: voice streams 32 KB/s, and a small buffer stalls on Windows' delayed ACKs
    let mut tx_buf = alloc::vec![0u8; 16 * 1024];
    let mut backoff = 2u64;
    let mut missed = 0u8;
    loop {
        stack.wait_config_up().await;
        if let Some(cfg) = stack.config_v4() {
            let ip = cfg.address.address().octets();
            if with(|s| s.ip) != Some(ip) {
                println!("IP address {}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);
                change(|s| {
                    s.ip = Some(ip);
                    if s.link == Link::NoWifi {
                        s.link = Link::NoBridge;
                    }
                });
            }
        }
        let mut sock = TcpSocket::new(stack, &mut rx_buf, &mut tx_buf);
        sock.set_timeout(Some(Duration::from_secs(40)));
        // TCP keep-alives, so a quiet but healthy link is never taken for a dead one
        sock.set_keep_alive(Some(Duration::from_secs(10)));
        // send small frames straight away instead of waiting for the previous one to be acknowledged
        sock.set_nagle_enabled(false);
        let (cfg, _) = net_cfg();
        if !cfg.is_set() {
            drop(sock);
            Timer::after(Duration::from_secs(1)).await;
            continue;
        }
        let [a, b, c, d] = cfg.ip;
        let ep = IpEndpoint::new(IpAddress::v4(a, b, c, d), cfg.port);
        println!("bridge: connecting to {}.{}.{}.{}:{}", a, b, c, d, cfg.port);
        match sock.connect(ep).await {
            Ok(()) => {
                missed = 0;
                let why = session(&mut sock).await;
                println!("bridge: link closed ({})", why);
                change(|s| {
                    if s.last_drop != "Wi-Fi dropped" || s.link != Link::NoWifi {
                        s.last_drop = why;
                    }
                });
                if why == "bad token" {
                    backoff = 30;
                }
            }
            Err(e) => {
                println!("bridge: can't connect: {:?} (is the bridge running, and the firewall open?)", e);
                change(|s| s.last_drop = "couldn't connect");
                // the router may have given the PC a new address: ask the home network where it went
                missed = missed.saturating_add(1);
                if missed >= 3 {
                    missed = 0;
                    if let Some(ip) = find_pc(stack, &cfg).await {
                        if ip != cfg.ip && moved_pc(&cfg, ip) {
                            println!("bridge: the PC is at {}.{}.{}.{} now", ip[0], ip[1], ip[2], ip[3]);
                        }
                    }
                }
            }
        }
        sock.abort();
        let _ = sock.flush().await;
        drop(sock);
        change(|s| {
            if s.link == Link::Online {
                s.link = Link::NoBridge;
            }
            s.busy = false;
            s.confirm = None;
        });
        Timer::after(Duration::from_secs(backoff)).await;
        backoff = (backoff * 2).min(30);
        if with(|s| s.ip.is_some()) && backoff > 8 {
            // keep retrying reasonably often while Wi-Fi is up
            backoff = 8;
        }
    }
}

/// Ask the home network which PC knows this bot's token. The answer is a hash of the token, a number
/// made up for this question and the PC's own address: the token itself never goes out, an old answer
/// is no use, and neither is one passed on by another device (`proof_at` in the bridge's setup.rs).
async fn find_pc(stack: Stack<'static>, cfg: &NetCfg) -> Option<[u8; 4]> {
    let (mut rx_meta, mut tx_meta) = ([PacketMetadata::EMPTY; 4], [PacketMetadata::EMPTY; 1]);
    let (mut rx, mut tx) = ([0u8; 256], [0u8; 64]);
    let mut sock = UdpSocket::new(stack, &mut rx_meta, &mut rx, &mut tx_meta, &mut tx);
    sock.bind(0).ok()?;
    let rng = esp_hal::rng::Rng::new();
    let nonce = alloc::format!("{:08x}{:08x}", rng.random(), rng.random());
    let all = IpEndpoint::new(IpAddress::v4(255, 255, 255, 255), cfg.port);
    sock.send_to(alloc::format!("DBUDAI2? {}", nonce).as_bytes(), all).await.ok()?;
    let answer = async {
        let mut buf = [0u8; 96];
        loop {
            let Ok((n, from)) = sock.recv_from(&mut buf).await else { return None };
            let Some(given) = core::str::from_utf8(&buf[..n]).ok().and_then(|m| m.strip_prefix("DBUDAI2! ")) else { continue };
            let IpAddress::Ipv4(ip) = from.endpoint.addr;
            let want = Sha256::new().chain_update(b"deskbot-where 2").chain_update(cfg.token.as_bytes()).chain_update(nonce.as_bytes()).chain_update(ip.octets()).finalize();
            let want: String = want.iter().map(|b| alloc::format!("{:02x}", b)).collect();
            if given == want {
                return Some(ip.octets());
            }
        }
    };
    embassy_time::with_timeout(Duration::from_secs(2), answer).await.ok().flatten()
}

/// What the bot sends: masked, as WebSocket clients must, and sealed on an encrypted link.
struct Tx {
    mask: Mask,
    sealer: Option<Sealer>,
}

/// The bot's side of the encrypted handshake (`server_handshake` in the bridge's link.rs is the
/// other): swap public keys, then each side proves it has the token without sending it.
async fn handshake(sock: &mut TcpSocket<'_>, acc: &mut BigVec<u8>, tx: &mut Tx, token: &str) -> Result<Opener, &'static str> {
    // (Wi-Fi is on by now, which is what makes the chip's random numbers truly random)
    let mut seed = [0u8; SEED_LEN];
    esp_hal::rng::Rng::new().read(&mut seed);
    let (hs, hello) = Handshake::start(Role::Client, &seed);
    send_frame(sock, 0x2, &hello, tx).await.map_err(|_| "encrypted link: write failed")?;
    let theirs = answer(sock, acc).await?;
    let mut s = hs.recv_hello_with(theirs.bytes(), token.as_bytes()).map_err(|_| "encrypted link: unexpected answer")?;
    let ours = s.confirm().map_err(|_| "encrypted link: couldn't confirm")?;
    send_frame(sock, 0x2, &ours, tx).await.map_err(|_| "encrypted link: write failed")?;
    let theirs = answer(sock, acc).await?;
    s.recv_confirm(theirs.bytes()).map_err(|_| "encrypted link: the PC's proof was wrong")?;
    let (sealer, opener) = s.split();
    tx.sealer = Some(sealer);
    Ok(opener)
}

/// The bridge's next handshake message.
async fn answer(sock: &mut TcpSocket<'_>, acc: &mut BigVec<u8>) -> Result<ws::Frame, &'static str> {
    let read = async {
        let mut chunk = [0u8; 128];
        loop {
            if let Some(f) = take_frame(acc) {
                return match f.op {
                    0x2 if f.fin => Ok(f),
                    0x8 => Err(if close_code(&f) == 4001 { "bad token" } else { "encrypted link: not known to the bridge" }),
                    _ => Err("encrypted link: unexpected answer"),
                };
            }
            if acc.len() > 1024 {
                return Err("encrypted link: unexpected answer");
            }
            match sock.read(&mut chunk).await {
                Ok(0) | Err(_) => return Err("encrypted link: closed during the handshake"),
                Ok(n) => acc.extend_from_slice(&chunk[..n]),
            }
        }
    };
    embassy_time::with_timeout(Duration::from_secs(5), read).await.unwrap_or(Err("encrypted link: no answer"))
}

fn close_code(f: &ws::Frame) -> u16 {
    if f.data.len() >= 2 { u16::from_be_bytes([f.data[0], f.data[1]]) } else { 0 }
}

/// One WebSocket session with the bridge. Returns why it ended.
///
/// The link is always encrypted. If that can't be done the bot tries again later, and never falls
/// back to a plain link: that would let anyone who can break the handshake be sent the token.
async fn session(sock: &mut TcpSocket<'_>) -> &'static str {
    // ---- HTTP upgrade ----
    let mut req = String::new();
    req.push_str("GET / HTTP/1.1\r\nHost: deskbot\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n");
    req.push_str("Sec-WebSocket-Key: ZGVza2JvdC1rZXktMDAwMQ==\r\nSec-WebSocket-Version: 13\r\n\r\n");
    if write_all(sock, req.as_bytes()).await.is_err() {
        return "write failed";
    }
    // the incoming bytes, in PSRAM: an album-art message makes it grow to about 80 KB
    let mut acc: BigVec<u8> = BigVec::with_capacity_in(4096, BigMem);
    let mut chunk = [0u8; 512];
    loop {
        if let Some(end) = find(&acc, b"\r\n\r\n") {
            let head = core::str::from_utf8(&acc[..end]).unwrap_or("");
            if !head.starts_with("HTTP/1.1 101") {
                return "upgrade refused";
            }
            acc.drain(..end + 4);
            break;
        }
        if acc.len() > 4096 {
            return "bad upgrade reply";
        }
        match sock.read(&mut chunk).await {
            Ok(0) | Err(_) => return "closed during upgrade",
            Ok(n) => acc.extend_from_slice(&chunk[..n]),
        }
    }

    let mut tx = Tx { mask: Mask(0x2545_F491 ^ Instant::now().as_ticks() as u32), sealer: None };
    let (cfg, cfg_n) = net_cfg();

    // ---- encryption ----
    let mut opener = match handshake(sock, &mut acc, &mut tx, &cfg.token).await {
        Ok(o) => o,
        Err(why) => return why,
    };

    // ---- hello ----
    let mut hello = String::from("{\"t\":\"hello\",\"name\":\"deskbot\",\"token\":");
    json::push_str_lit(&mut hello, &cfg.token);
    // why the last link ended, for the bridge's log
    let (drop, drops) = with(|s| (s.last_drop, s.wifi_drops));
    hello.push_str(",\"last_drop\":");
    json::push_str_lit(&mut hello, drop);
    let _ = core::fmt::Write::write_fmt(&mut hello, format_args!(",\"wifi_drops\":{}", drops));
    // this firmware reads typed binary messages (see the binary branch below)
    hello.push_str(",\"bin\":2,\"more\":true,\"all\":true,\"links\":true,\"ic\":true,\"snd\":true");
    if crate::board::SCREEN {
        // and draws a face of the user's own
        hello.push_str(",\"faces\":true,\"post\":true,\"net\":true,\"peek\":true,\"mark\":true");
    }
    // (a vibration motor can be added)
    hello.push_str(",\"motor\":true");
    if net(|s| s.kept && s.trial.is_none()) {
        // the app can clear the ones in its firmware folder
        hello.push_str(",\"own\":true");
    }
    hello.push('}');
    if send_text(sock, &hello, &mut tx).await.is_err() {
        return "write failed";
    }
    let mut authed = false;
    // the bridge sends typed binary messages (it says so in hello_ok)
    let mut typed = false;
    let mut want_stats = false;
    let mut last_rx = Instant::now();
    // when the last keep-alive went out: sent every 10 s whatever else is going on, because the
    // bridge answers it, and a bridge that stays quiet for 45 s is taken to be gone
    let mut last_ping = Instant::now();
    let mut msg: Vec<u8> = Vec::new(); // a message split over several frames

    loop {
        // first deal with whole frames already received
        while let Some(mut f) = take_frame(&mut acc) {
            last_rx = Instant::now();
            // everything but ping, pong and close comes sealed; anything else
            // was put there by someone else
            let (mut op, mut body) = (f.op, 0..f.bytes().len());
            if op < 0x8 {
                op = match (op, f.fin, opener.open_in_place(f.bytes_mut())) {
                    (0x2, true, Ok(0)) => 0x1,
                    (0x2, true, Ok(1)) => 0x2,
                    _ => return "encrypted link: a message wouldn't open",
                };
                body = KIND_LEN..body.end - TAG_LEN;
            }
            match op {
                0x1 | 0x0 => {
                    msg.extend_from_slice(&f.bytes()[body]);
                    if !f.fin {
                        continue;
                    }
                    let text = core::str::from_utf8(&msg).unwrap_or("");
                    if let Some(v) = json::parse(text) {
                        if !authed && v.str("t") == Some("hello_ok") {
                            authed = true;
                            typed = v.int("bin") == Some(2);
                            println!("bridge: online (encrypted)");
                            if trial_worked() {
                                println!("network settings: the new ones work, saved");
                                let _ = send_text(sock, "{\"t\":\"net_ok\"}", &mut tx).await;
                            } else {
                                keep_built_in();
                            }
                        }
                        // new Wi-Fi or PC details from the app: tried at once
                        if authed && v.str("t") == Some("net_set") {
                            match net_from_json(&v, &cfg) {
                                Some(n) => {
                                    println!("network settings: trying new ones from the app");
                                    set_net_trial(n);
                                }
                                None => {
                                    let _ = send_text(sock, "{\"t\":\"net_bad\"}", &mut tx).await;
                                }
                            }
                        }
                        if authed && v.str("t") == Some("net_forget") {
                            println!("network settings: forgotten, waiting to be set up again");
                            forget_net();
                        }
                        crate::proto::handle(&v);
                    } else {
                        println!("bridge: unreadable message ({} bytes)", msg.len());
                    }
                    msg.clear();
                }
                0x2..=0x6 => {
                    // Binary data. Typed messages (one byte saying what it is, then the data) once the
                    // bridge has said it sends them; before that the older form, where the frame's own
                    // type (2 to 6) said what it was. Both kinds: 1 speech, 3 update piece, 6 album art,
                    // 8 a sound for the confetti, 9 a piece of a sound of your own, 10 a face of your own.
                    let all = &f.bytes()[body];
                    let (kind, skip) = match (op, typed) {
                        (0x2, true) => match all.first() {
                            Some(&t) => (t, 1),
                            None => continue,
                        },
                        (0x2, false) => (1, 0),
                        (op, _) => (op, 0),
                    };
                    let d = &all[skip..];
                    match kind {
                        1 => {
                            // speech to play: 16 kHz mono 16-bit PCM. The bridge only sends 0.6 s
                            // ahead, so the 6.4 s queue doesn't fill in practice.
                            if !crate::audio::SPEECH_DROP.load(core::sync::atomic::Ordering::Relaxed) && !d.is_empty() {
                                let pcm = if d.len() == f.data.len() { f.data } else { d.to_vec() };
                                // never wait here: a full queue must not stop the replies that follow
                                let _ = crate::audio::PLAY.try_send(pcm);
                            }
                        }
                        3 => {
                            // a piece of a wireless update: 4-byte offset (little-endian), then the data
                            if authed && d.len() > 4 {
                                let off = u32::from_le_bytes([d[0], d[1], d[2], d[3]]);
                                if OTA.try_send(OtaMsg::Data { off, data: d[4..].to_vec() }).is_err() {
                                    println!("ota: piece dropped (busy)");
                                }
                            }
                        }
                        // a piece of one of your own sounds
                        9 if authed => crate::audio::sound_piece(d),
                        // one of the sounds for the confetti
                        8 if authed => crate::audio::set_party_clip(d),
                        // a face of the user's own (none: the built-in eyes)
                        10 if authed => {
                            if !crate::face::pixface::arrived(d) {
                                println!("face: that one makes no sense, so it's left out");
                            }
                        }
                        6 => {
                            // album art: width and height (u16 little-endian), then RGB565 big-endian pixels
                            if authed && d.len() > 4 {
                                let w = u16::from_le_bytes([d[0], d[1]]);
                                let h = u16::from_le_bytes([d[2], d[3]]);
                                if w > 0 && h > 0 && w <= 260 && h <= 260 && d.len() == 4 + w as usize * h as usize * 2 {
                                    crate::ui::set_art(w, h, crate::model::big_vec(&d[4..]));
                                    change(|s| s.art_n = s.art_n.wrapping_add(1));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                0x8 => {
                    let code = close_code(&f);
                    let _ = send_frame(sock, 0x8, &f.data[..f.data.len().min(2)], &mut tx).await;
                    return if code == 4001 { "bad token" } else if code == 4000 { "protocol error" } else { "bridge closed it" };
                }
                0x9 => {
                    if send_frame(sock, 0xA, &f.data, &mut tx).await.is_err() {
                        return "write failed";
                    }
                }
                _ => {}
            }
        }
        // the biggest message is album art: 188 x 188 pixels, 71 KB
        if acc.len() > 120 * 1024 {
            return "message too big";
        }
        if !authed && last_rx.elapsed() > Duration::from_secs(8) {
            return "no hello_ok";
        }
        if last_rx.elapsed() > Duration::from_secs(45) {
            return "bridge went quiet";
        }
        if net_n() != cfg_n {
            return "new settings from the app";
        }

        if authed && last_ping.elapsed() >= Duration::from_secs(10) {
            last_ping = Instant::now();
            if send_text(sock, "{\"t\":\"ping\"}", &mut tx).await.is_err() {
                return "write failed";
            }
        }

        // then wait for data, a command from the UI, microphone audio, or the keep-alive tick
        let ev = select4(sock.read(&mut chunk), CMDS.receive(), Timer::after(Duration::from_secs(5)), crate::audio::CHUNKS.receive()).await;
        match ev {
            Either4::First(Ok(0)) | Either4::First(Err(_)) => return "connection lost",
            Either4::First(Ok(n)) => acc.extend_from_slice(&chunk[..n]),
            Either4::Second(cmd) => {
                if !authed {
                    continue;
                }
                let mut out = String::new();
                match cmd {
                    Cmd::Press { id, confirm } => {
                        out.push_str("{\"t\":\"press\",\"id\":");
                        json::push_str_lit(&mut out, &id);
                        if confirm {
                            out.push_str(",\"confirm\":true");
                        }
                        out.push('}');
                    }
                    Cmd::Stats(on) => {
                        if on == want_stats {
                            continue;
                        }
                        want_stats = on;
                        out.push_str(if on { "{\"t\":\"sub\",\"stats\":true}" } else { "{\"t\":\"sub\",\"stats\":false}" });
                    }
                    Cmd::Voice(on) => {
                        if !on {
                            // send any audio still queued before saying the question is over
                            while let Ok(pcm) = crate::audio::CHUNKS.try_receive() {
                                if send_frame(sock, 0x2, &pcm, &mut tx).await.is_err() {
                                    return "write failed";
                                }
                            }
                        }
                        out.push_str(if on {
                            if VOICE_FOLLOWUP.load(Ordering::Relaxed) {
                                "{\"t\":\"voice\",\"on\":true,\"rate\":16000,\"followup\":true}"
                            } else {
                                "{\"t\":\"voice\",\"on\":true,\"rate\":16000}"
                            }
                        } else {
                            "{\"t\":\"voice\",\"on\":false}"
                        });
                    }
                    Cmd::Note(what) => {
                        while what != 0 {
                            let Ok(pcm) = crate::audio::CHUNKS.try_receive() else { break };
                            if what == 1 && send_frame(sock, 0x2, &pcm, &mut tx).await.is_err() {
                                return "write failed";
                            }
                        }
                        out.push_str(["{\"t\":\"voice\",\"on\":true,\"rate\":16000,\"note\":true}", "{\"t\":\"voice\",\"on\":false,\"note\":true}", "{\"t\":\"voice\",\"on\":false,\"note\":true,\"cancel\":true}"][what.min(2) as usize]);
                    }
                    Cmd::Hush => out.push_str("{\"t\":\"hush\"}"),
                    Cmd::NewChat => out.push_str("{\"t\":\"new_chat\"}"),
                    Cmd::Raw(m) => out = m,
                    Cmd::VoiceCancel => {
                        while crate::audio::CHUNKS.try_receive().is_ok() {}
                        out.push_str("{\"t\":\"voice\",\"on\":false,\"cancel\":true}");
                    }
                    Cmd::Hear(on) => {
                        if !on {
                            while let Ok(pcm) = crate::audio::CHUNKS.try_receive() {
                                if send_frame(sock, 0x2, &pcm, &mut tx).await.is_err() {
                                    return "write failed";
                                }
                            }
                        }
                        out.push_str(if on { "{\"t\":\"hear\",\"on\":true,\"rate\":16000}" } else { "{\"t\":\"hear\",\"on\":false}" });
                    }
                }
                if send_text(sock, &out, &mut tx).await.is_err() {
                    return "write failed";
                }
            }
            Either4::Third(()) => {} // the keep-alive check at the top of the loop
            Either4::Fourth(pcm) => {
                // microphone audio: 16 kHz mono 16-bit little-endian, as a binary frame
                if authed && send_frame(sock, 0x2, &pcm, &mut tx).await.is_err() {
                    return "write failed";
                }
            }
        }
    }
}

async fn send_text(sock: &mut TcpSocket<'_>, text: &str, tx: &mut Tx) -> Result<(), ()> {
    send_frame(sock, 0x1, text.as_bytes(), tx).await
}

async fn send_frame(sock: &mut TcpSocket<'_>, op: u8, data: &[u8], tx: &mut Tx) -> Result<(), ()> {
    let frame = match tx.sealer.as_mut() {
        // text goes as kind 0, binary as kind 1; ping, pong and close stay as they are
        Some(s) if op < 0x8 => ws::encode(0x2, &s.seal((op != 0x1) as u8, data).map_err(|_| ())?, &mut tx.mask),
        _ => ws::encode(op, data, &mut tx.mask),
    };
    write_all(sock, &frame).await
}

async fn write_all(sock: &mut TcpSocket<'_>, mut data: &[u8]) -> Result<(), ()> {
    while !data.is_empty() {
        match sock.write(data).await {
            Ok(0) | Err(_) => return Err(()),
            Ok(n) => data = &data[n..],
        }
    }
    sock.flush().await.map_err(|_| ())
}
