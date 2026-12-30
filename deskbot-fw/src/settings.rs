//! Settings that survive a restart: speaker volume, screen brightness, and the wake word on or off.
//!
//! They live in their own small flash partition, labelled "deskbot" in `partitions.csv`. Each change
//! appends one 16-byte record to the partition's first 4 KB sector; at start-up the last good record
//! wins. Only when all 256 slots are used is the sector erased, so the flash hardly wears. A record
//! carries a checksum, so one cut off by a power loss is skipped.

use esp_bootloader_esp_idf::partitions::{self, DataPartitionSubType, PartitionType};
use esp_hal::flash::{Config, Flash};
use esp_println::println;

use crate::face::shows::Settings as Shows;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// ES8311 DAC volume register value (see audio::SPEAKER_VOLUME)
    pub volume: u8,
    /// screen brightness, 0..=255
    pub brightness: u8,
    /// listen out for "Hey Desk bot"
    pub wake_word: bool,
    /// face style: 0 classic, 1 mecha, 2 flow
    pub theme: u8,
    /// eye colour (RGB565) chosen in the app, or None for the face style's own
    pub eye: Option<u16>,
    /// turn the screen off after this many idle minutes, 0 = never
    pub screen_off: u8,
    /// the little listen / sent / error sounds
    pub cues: bool,
    /// the face reacts to being picked up, knocked and so on
    pub motion: bool,
    /// how readily the microphones take a sound for speech, 0..=100
    pub sens: u8,
    /// which microphone: 0 both, 1 left, 2 right
    pub mic: u8,
    /// the firmware these were last used with: a different one now means it has just been updated. All 0 on a new bot
    pub fw: [u8; 3],
}

impl Default for Settings {
    fn default() -> Self {
        Self { volume: crate::audio::SPEAKER_VOLUME, brightness: 0xD0, wake_word: true, theme: 2, eye: None, screen_off: 0, cues: true, motion: true, sens: 50, mic: 0, fw: [0; 3] }
    }
}

const MAGIC: u8 = 0xD5;
/// a record of how it starts up and shuts down, in the same log
const SHOWS_MAGIC: u8 = 0xD6;
/// and one of Keyboard Mode
const AWAY_MAGIC: u8 = 0xD7;
/// version 1 had only volume, brightness and the wake word, version 2 no motion setting, version 4 had a choice of eye motion (byte 12), and none of them the firmware they were for.
/// Version 6 has which microphone above the wake word's bit, and how sensitive they are above the motion setting's. All still load
const VERSION: u8 = 6;
const REC: u32 = 16;
const SECTOR: u32 = 4096;

pub struct Store {
    flash: Flash<'static, esp_hal::Blocking>,
    /// where the partition starts in flash
    base: u32,
    /// the next free record slot (byte offset in the sector)
    next: u32,
    /// how it starts up and shuts down
    shows: Shows,
    /// Keyboard Mode is on, and how many times in a row it has started in it without getting going
    away: (bool, u8),
    /// how big the partition is
    size: u32,
}

fn crc8(b: &[u8]) -> u8 {
    let mut c: u8 = 0;
    for &x in b {
        c ^= x;
        for _ in 0..8 {
            c = if c & 0x80 != 0 { (c << 1) ^ 0x07 } else { c << 1 };
        }
    }
    c
}

fn encode(s: &Settings) -> [u32; 4] {
    let mut b = [0u8; 16];
    b[0] = MAGIC;
    b[1] = VERSION;
    b[2] = s.volume;
    b[3] = s.brightness;
    b[4] = s.wake_word as u8 | s.mic.min(2) << 1;
    b[5] = s.theme;
    let [lo, hi] = s.eye.unwrap_or(0).to_le_bytes();
    b[6] = lo;
    b[7] = hi;
    b[8] = s.eye.is_some() as u8;
    b[9] = s.screen_off;
    b[10] = s.cues as u8;
    b[11] = s.motion as u8 | s.sens.min(100) << 1;
    b[12..15].copy_from_slice(&s.fw);
    b[15] = crc8(&b[..15]);
    words(&b)
}

fn decode(w: &[u32]) -> Option<Settings> {
    let mut b = [0u8; 16];
    for (i, x) in w.iter().take(4).enumerate() {
        b[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes());
    }
    if b[0] != MAGIC || !(1..=VERSION).contains(&b[1]) || crc8(&b[..15]) != b[15] {
        return None;
    }
    let d = Settings::default();
    let v2 = b[1] >= 2;
    let v6 = b[1] >= 6;
    // never load a black screen or a deafening speaker, whatever the flash says
    Some(Settings {
        volume: b[2].clamp(crate::audio::VOLUME_MIN, crate::audio::VOLUME_MAX),
        brightness: b[3].max(16),
        wake_word: if v6 { b[4] & 1 != 0 } else { b[4] != 0 },
        theme: if v2 { b[5].min(2) } else { d.theme },
        eye: if v2 && b[8] != 0 { Some(u16::from_le_bytes([b[6], b[7]])) } else { None },
        screen_off: if v2 { b[9] } else { d.screen_off },
        cues: if v2 { b[10] != 0 } else { d.cues },
        motion: if v6 { b[11] & 1 != 0 } else if b[1] >= 3 { b[11] != 0 } else { d.motion },
        sens: if v6 { (b[11] >> 1).min(100) } else { d.sens },
        mic: if v6 { (b[4] >> 1).min(2) } else { d.mic },
        // from before it was kept: something older than this
        fw: if b[1] >= 5 { [b[12], b[13], b[14]] } else { [0, 0, 1] },
    })
}

fn words(b: &[u8; 16]) -> [u32; 4] {
    let mut w = [0u32; 4];
    for (i, c) in b.chunks_exact(4).enumerate() {
        w[i] = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
    }
    w
}
fn encode_shows(s: &Shows) -> [u32; 4] {
    let mut b = [0u8; 16];
    b[0] = SHOWS_MAGIC;
    b[1] = 1;
    b[2] = [s.on, s.start, s.stop, s.bot, s.no_repeat, s.skip, s.still_full_screen, s.follow_windows].iter().enumerate().fold(0, |o, (i, on)| o | (*on as u8) << i);
    (b[3], b[4], b[5], b[6], b[7], b[8]) = (s.chance, s.speed, s.pick, s.like, s.dislike, s.last);
    b[15] = crc8(&b[..15]);
    words(&b)
}
fn encode_away((on, tries): (bool, u8)) -> [u32; 4] {
    let mut b = [0u8; 16];
    (b[0], b[1], b[2], b[3]) = (AWAY_MAGIC, 1, on as u8, tries);
    b[15] = crc8(&b[..15]);
    words(&b)
}
fn decode_away(w: &[u32]) -> Option<(bool, u8)> {
    let mut b = [0u8; 16];
    for (i, x) in w.iter().take(4).enumerate() {
        b[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes());
    }
    (b[0] == AWAY_MAGIC && b[1] == 1 && crc8(&b[..15]) == b[15]).then_some((b[2] == 1, b[3]))
}
fn decode_shows(w: &[u32]) -> Option<Shows> {
    let mut b = [0u8; 16];
    for (i, x) in w.iter().take(4).enumerate() {
        b[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes());
    }
    if b[0] != SHOWS_MAGIC || b[1] != 1 || crc8(&b[..15]) != b[15] {
        return None;
    }
    let on = |i: u8| b[2] & 1 << i != 0;
    Some(Shows {
        on: on(0),
        start: on(1),
        stop: on(2),
        bot: on(3),
        no_repeat: on(4),
        skip: on(5),
        still_full_screen: on(6),
        follow_windows: on(7),
        chance: b[3].min(100),
        speed: b[4].clamp(50, 200),
        pick: b[5].min(2),
        like: b[6] & 15,
        dislike: b[7] & 15,
        last: b[8].min(crate::face::shows::KINDS),
    })
}

impl Store {
    /// Find the settings partition and read the saved settings. None if the partition is missing
    /// (an older partition table: flash once with the new `partitions.csv`).
    pub fn open(flash: esp_hal::peripherals::FLASH<'static>) -> Option<(Store, Settings)> {
        let mut flash = Flash::new(flash, Config::default()).ok()?;
        let mut table = [0u8; partitions::PARTITION_TABLE_MAX_LEN];
        let (base, size) = {
            let pt = partitions::read_partition_table(&mut flash, &mut table).ok()?;
            let entry = pt.iter().find(|p| {
                p.label_as_str() == "deskbot" && matches!(p.partition_type(), PartitionType::Data(DataPartitionSubType::Undefined))
            });
            match entry {
                Some(e) if e.len() >= SECTOR => (e.offset(), e.len()),
                _ => {
                    println!("settings: no \"deskbot\" partition, so settings won't be remembered (flash with partitions.csv)");
                    return None;
                }
            }
        };
        // read the whole log sector: the last good record wins, the first blank slot is next
        let mut settings = Settings::default();
        let mut shows = Shows::default();
        let mut away = (false, 0);
        let mut next = SECTOR;
        let mut buf = [0u32; 64]; // 16 records at a time
        let mut off = 0;
        'scan: while off < SECTOR {
            if flash.read(base + off, &mut buf).is_err() {
                return None;
            }
            for (i, rec) in buf.chunks_exact(4).enumerate() {
                let at = off + i as u32 * REC;
                if rec.iter().all(|w| *w == u32::MAX) {
                    next = at;
                    break 'scan;
                }
                if let Some(s) = decode(rec) {
                    settings = s;
                } else if let Some(s) = decode_shows(rec) {
                    shows = s;
                } else if let Some(a) = decode_away(rec) {
                    away = a;
                }
            }
            off += buf.len() as u32 * 4;
        }
        println!("settings: loaded (volume {:#x}, brightness {}, wake word {})", settings.volume, settings.brightness, settings.wake_word);
        Some((Store { flash, base, next, shows, away, size }, settings))
    }

    /// Storage for the bot's stats page: the flash chip's size, the program slot running (its name
    /// and size), and how big the firmware in it is (read from the image's own header).
    pub fn storage(&mut self) -> Option<(u32, &'static str, u32, u32)> {
        use esp_bootloader_esp_idf::partitions::AppPartitionSubType;
        let flash_size = self.flash.capacity() as u32;
        let mut table = [0u8; partitions::PARTITION_TABLE_MAX_LEN];
        let (slot, base, size) = {
            let pt = partitions::read_partition_table(&mut self.flash, &mut table).ok()?;
            let p = pt.booted_partition().ok().flatten()?;
            let name = match p.partition_type() {
                PartitionType::App(AppPartitionSubType::Ota0) => "ota_0",
                PartitionType::App(AppPartitionSubType::Ota1) => "ota_1",
                _ => "factory",
            };
            (name, p.offset(), p.len())
        };
        // The image: a 24-byte header (magic 0xE9, then the number of segments), then each segment
        // as 8 bytes (load address, length) and its data; then padding, a checksum byte and, if the
        // header says so, a 32-byte hash.
        let mut head = [0u32; 6];
        self.flash.read(base, &mut head).ok()?;
        let b0 = head[0].to_le_bytes();
        if b0[0] != 0xE9 {
            return Some((flash_size, slot, size, 0));
        }
        let segments = b0[1] as u32;
        let hash = (head[5] >> 24) & 0xFF == 1;
        let mut at = 24u32;
        for _ in 0..segments.min(16) {
            let mut seg = [0u32; 2];
            self.flash.read(base + at, &mut seg).ok()?;
            at += 8 + seg[1];
            if at > size {
                return Some((flash_size, slot, size, 0));
            }
        }
        let image = (at + 1).next_multiple_of(16) + if hash { 32 } else { 0 };
        Some((flash_size, slot, size, image))
    }

    /// The flash itself, for wireless updates.
    pub fn flash(&mut self) -> &mut Flash<'static, esp_hal::Blocking> {
        &mut self.flash
    }

    /// Save the settings (one 16-byte record; the sector is erased first when it is full).
    pub fn save(&mut self, s: &Settings) {
        if self.next + REC > SECTOR {
            if !self.start_again() {
                return;
            }
            self.add(&encode_shows(&self.shows));
            if self.away.0 {
                self.add(&encode_away(self.away));
            }
        }
        self.add(&encode(s));
    }
    /// Whether it's in Keyboard Mode, and how many starts in a row haven't got going.
    pub fn away(&self) -> (bool, u8) {
        self.away
    }
    /// Save that. `s`: as for save_shows. Returns whether it worked.
    pub fn save_away(&mut self, away: (bool, u8), s: &Settings) -> bool {
        self.away = away;
        if self.next + REC > SECTOR {
            self.save(s); // (saves it too, if it's on)
        }
        let at = self.next;
        self.add(&encode_away(away));
        let mut w = [0u32; 4];
        self.next > at && self.flash.read(self.base + at, &mut w).is_ok() && decode_away(&w) == Some(away)
    }
    /// How it starts up and shuts down, as last saved.
    pub fn shows(&self) -> Shows {
        self.shows
    }
    /// Save that, if it's different. `s`: the other settings, which have to be saved again when the sector is full.
    pub fn save_shows(&mut self, shows: &Shows, s: &Settings) {
        if self.shows == *shows {
            return;
        }
        self.shows = *shows;
        if self.next + REC > SECTOR {
            // (which saves both)
            self.save(s);
        } else {
            self.add(&encode_shows(shows));
        }
    }
    fn start_again(&mut self) -> bool {
        // SAFETY: the "deskbot" data partition is never mapped for code or read-only data
        if unsafe { self.flash.erase(self.base, self.base + SECTOR) }.is_err() {
            println!("settings: erase failed");
            return false;
        }
        self.next = 0;
        true
    }
    fn add(&mut self, words: &[u32; 4]) {
        // SAFETY: as above
        if unsafe { self.flash.write(self.base + self.next, words) }.is_err() {
            println!("settings: save failed");
            return;
        }
        self.next += REC;
    }
}

// ------------------------------------------------------------- Wi-Fi and the PC ---
//
// The Wi-Fi name and password, the PC's address and the token are kept in the partition's second
// 4 KB sector, so one ready-made firmware works for everyone: the DeskBudai app sends them over
// USB (or over Wi-Fi to change them later). A firmware built with them in secrets.rs still works:
// those are used until the app has sent its own.

/// Where the bot connects, and with what.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct NetCfg {
    pub ssid: alloc::string::String,
    pub pass: alloc::string::String,
    pub ip: [u8; 4],
    pub port: u16,
    pub token: alloc::string::String,
}

impl NetCfg {
    /// Everything needed to connect is there.
    pub fn is_set(&self) -> bool {
        !self.ssid.is_empty() && !self.token.is_empty() && self.ip != [0; 4] && self.port != 0
    }

    /// What secrets.rs holds (empty in the ready-made firmware).
    pub fn built_in() -> NetCfg {
        NetCfg {
            ssid: crate::secrets::WIFI_SSID.into(),
            pass: crate::secrets::WIFI_PASSWORD.into(),
            ip: crate::secrets::BRIDGE_IP,
            port: crate::secrets::BRIDGE_PORT,
            token: crate::secrets::BRIDGE_TOKEN.into(),
        }
    }

    /// Checks a new set before it is used or saved: the lengths Wi-Fi and the bridge allow.
    pub fn valid(&self) -> bool {
        (1..=32).contains(&self.ssid.len())
            && (self.pass.is_empty() || (8..=63).contains(&self.pass.len()))
            && (16..=128).contains(&self.token.len())
            && self.ip != [0; 4]
            && self.port != 0
    }
}

const NET_AT: u32 = SECTOR;
const NET_MAGIC: [u8; 4] = *b"DBN1";
const NET_MAX: usize = 256;

fn net_encode(n: &NetCfg) -> Option<[u32; NET_MAX / 4]> {
    let mut b = [0xFFu8; NET_MAX];
    let mut at = 0;
    let mut put = |x: &[u8], at: &mut usize| -> Option<()> {
        if *at + x.len() > NET_MAX - 1 {
            return None;
        }
        b[*at..*at + x.len()].copy_from_slice(x);
        *at += x.len();
        Some(())
    };
    put(&NET_MAGIC, &mut at)?;
    put(&n.ip, &mut at)?;
    put(&n.port.to_le_bytes(), &mut at)?;
    for s in [&n.ssid, &n.pass, &n.token] {
        if s.len() > 200 {
            return None;
        }
        put(&[s.len() as u8], &mut at)?;
        put(s.as_bytes(), &mut at)?;
    }
    let c = crc8(&b[..at]);
    b[at] = c;
    let mut w = [0u32; NET_MAX / 4];
    for (i, c) in b.chunks_exact(4).enumerate() {
        w[i] = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
    }
    Some(w)
}

fn net_decode(w: &[u32]) -> Option<NetCfg> {
    let mut b = [0u8; NET_MAX];
    for (i, x) in w.iter().take(NET_MAX / 4).enumerate() {
        b[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes());
    }
    if b[..4] != NET_MAGIC {
        return None;
    }
    let ip = [b[4], b[5], b[6], b[7]];
    let port = u16::from_le_bytes([b[8], b[9]]);
    let mut at = 10;
    let mut strs: [alloc::string::String; 3] = Default::default();
    for s in strs.iter_mut() {
        let len = *b.get(at)? as usize;
        let bytes = b.get(at + 1..at + 1 + len)?;
        *s = core::str::from_utf8(bytes).ok()?.into();
        at += 1 + len;
    }
    if crc8(&b[..at]) != *b.get(at)? {
        return None;
    }
    let [ssid, pass, token] = strs;
    Some(NetCfg { ssid, pass, ip, port, token })
}

impl Store {
    /// The Wi-Fi and PC details the app sent, if it has.
    pub fn load_net(&mut self) -> Option<NetCfg> {
        let mut w = [0u32; NET_MAX / 4];
        self.flash.read(self.base + NET_AT, &mut w).ok()?;
        net_decode(&w)
    }

    /// Save new details (or forget them, with None). Returns whether it worked.
    pub fn save_net(&mut self, n: Option<&NetCfg>) -> bool {
        // SAFETY: the "deskbot" data partition is never mapped for code or read-only data
        unsafe {
            if self.flash.erase(self.base + NET_AT, self.base + NET_AT + SECTOR).is_err() {
                println!("network settings: erase failed");
                return false;
            }
            if let Some(n) = n {
                let Some(w) = net_encode(n) else {
                    println!("network settings: too long to save");
                    return false;
                };
                if self.flash.write(self.base + NET_AT, &w).is_err() {
                    println!("network settings: save failed");
                    return false;
                }
            }
        }
        true
    }
}

// ------------------------------------------------------------- Keyboard Mode's pages ---
//
// The pages and buttons for Keyboard Mode, when there's no PC to send them: the rest of the partition, from its third
// sector. A header (what it is, how long the text is, its CRC-32, a spare word), then the text (proto::keep). The header
// goes last, so one cut off by a power loss doesn't count.

const KEEP_AT: u32 = 2 * SECTOR;
const KEEP_MAGIC: u32 = u32::from_le_bytes(*b"DBK1");
const KEEP_HEAD: u32 = 16;

impl Store {
    /// The most text that can be kept.
    pub fn keep_room(&self) -> usize {
        self.size.saturating_sub(KEEP_AT + KEEP_HEAD) as usize
    }
    fn keep_head(&mut self) -> Option<(u32, u32)> {
        if self.keep_room() == 0 {
            return None;
        }
        let mut h = [0u32; 4];
        self.flash.read(self.base + KEEP_AT, &mut h).ok()?;
        (h[0] == KEEP_MAGIC && h[1] > 0 && h[1] as usize <= self.keep_room()).then_some((h[1], h[2]))
    }
    /// There are some, so Keyboard Mode was allowed when it last heard from the app.
    pub fn has_kept(&mut self) -> bool {
        self.keep_head().is_some()
    }
    pub fn kept(&mut self) -> Option<alloc::string::String> {
        let (len, crc) = self.keep_head()?;
        let mut w = alloc::vec![0u32; len.div_ceil(4) as usize];
        self.flash.read(self.base + KEEP_AT + KEEP_HEAD, &mut w).ok()?;
        let mut b: alloc::vec::Vec<u8> = w.iter().flat_map(|x| x.to_le_bytes()).collect();
        b.truncate(len as usize);
        if crate::ota::crc32(&b) != crc {
            return None;
        }
        alloc::string::String::from_utf8(b).ok()
    }
    /// Keep these ("" keeps none). Only written if they're different. Returns whether they're there now.
    pub fn keep(&mut self, text: &str) -> bool {
        let (len, crc) = (text.len() as u32, crate::ota::crc32(text.as_bytes()));
        let had = self.keep_head();
        if text.is_empty() && had.is_none() || had == Some((len, crc)) && self.kept().as_deref() == Some(text) {
            return true;
        }
        if self.keep_room() < text.len() {
            return false;
        }
        let at = self.base + KEEP_AT;
        let w: alloc::vec::Vec<u32> = text.as_bytes().chunks(4).map(|c| c.iter().enumerate().fold(0u32, |o, (i, b)| o | (*b as u32) << (i * 8))).collect();
        // SAFETY: the "deskbot" data partition is never mapped for code or read-only data, and this stays inside it (keep_room)
        let done = unsafe {
            self.flash.erase(at, at + (KEEP_HEAD + len).next_multiple_of(SECTOR)).is_ok()
                && (text.is_empty() || self.flash.write(at + KEEP_HEAD, &w).is_ok() && self.flash.write(at, &[KEEP_MAGIC, len, crc, u32::MAX]).is_ok())
        };
        if !done {
            println!("keyboard mode: the buttons couldn't be saved");
        }
        done && (text.is_empty() || self.kept().as_deref() == Some(text))
    }
}
