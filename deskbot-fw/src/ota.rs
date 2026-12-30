//! Wireless firmware updates. The bridge sends a new firmware image in pieces; it is written into
//! the program slot that isn't running (ota_0 or ota_1 in `partitions.csv`), read back and checked
//! against the bridge's CRC-32, and only then does the board switch to it and restart. If anything
//! goes wrong the running firmware is untouched, so the worst case is "try again" or a USB flash.

use esp_bootloader_esp_idf::{
    ota_updater::OtaUpdater,
    partitions::{self, AppPartitionSubType, PartitionType},
};
use esp_hal::flash::Flash;

type Fl = Flash<'static, esp_hal::Blocking>;

const SECTOR: u32 = 4096;

pub struct Job {
    /// where the target slot starts in flash, and its size
    base: u32,
    cap: u32,
    slot: AppPartitionSubType,
    /// the whole image, its CRC-32, and how much has arrived
    pub size: u32,
    crc: u32,
    pub written: u32,
    erased_to: u32,
}

impl Job {
    pub fn percent(&self) -> u8 {
        (self.written as u64 * 100 / self.size.max(1) as u64).min(100) as u8
    }
}

/// Get ready for an image of `size` bytes: find the slot that isn't running.
#[inline(never)]
pub fn begin(flash: &mut Fl, size: u32, crc: u32) -> Result<Job, &'static str> {
    if size < 1024 {
        return Err("the image is too small");
    }
    let mut table = [0u8; partitions::PARTITION_TABLE_MAX_LEN];
    let pt = partitions::read_partition_table(flash, &mut table).map_err(|_| "can't read the partition table")?;
    let booted = pt.booted_partition().ok().flatten().map(|p| p.partition_type());
    let slot = if booted == Some(PartitionType::App(AppPartitionSubType::Ota0)) { AppPartitionSubType::Ota1 } else { AppPartitionSubType::Ota0 };
    let part = pt
        .find_partition(PartitionType::App(slot))
        .ok()
        .flatten()
        .ok_or("no spare program slot: flash once over USB with partitions.csv")?;
    if booted == Some(PartitionType::App(slot)) {
        return Err("can't find which slot is running");
    }
    if size > part.len() {
        return Err("the image is bigger than the program slot");
    }
    Ok(Job { base: part.offset(), cap: part.len(), slot, size, crc, written: 0, erased_to: 0 })
}

/// Write the next piece. Pieces must arrive in order.
#[inline(never)]
pub fn write(flash: &mut Fl, job: &mut Job, off: u32, data: &[u8]) -> Result<(), &'static str> {
    if off != job.written {
        return Err("a piece arrived out of order");
    }
    let end = off + data.len() as u32;
    if data.is_empty() || data.len() > 4096 || end > job.size || end > job.cap {
        return Err("a piece is the wrong size");
    }
    // pieces are whole words, except perhaps the last, which is padded with blank flash
    if off % 4 != 0 || (data.len() % 4 != 0 && end != job.size) {
        return Err("a piece isn't word-aligned");
    }
    // erase ahead of the write, one sector at a time (each is about 50 ms)
    while job.erased_to < end {
        // SAFETY: the target is the slot that isn't running, inside its partition
        unsafe { flash.erase(job.base + job.erased_to, job.base + job.erased_to + SECTOR) }.map_err(|_| "erase failed")?;
        job.erased_to += SECTOR;
    }
    // flash writes need their data in internal RAM: copy into a buffer on this stack
    let mut words = [u32::MAX; 1024];
    let n = data.len().div_ceil(4);
    for (i, c) in data.chunks(4).enumerate() {
        let mut b = [0xFFu8; 4];
        b[..c.len()].copy_from_slice(c);
        words[i] = u32::from_le_bytes(b);
    }
    // SAFETY: as above
    unsafe { flash.write(job.base + off, &words[..n]) }.map_err(|_| "write failed")?;
    job.written = end;
    Ok(())
}

/// Check the whole image and make it the one that starts next time.
#[inline(never)]
pub fn finish(flash: &mut Fl, job: &Job) -> Result<(), &'static str> {
    if job.written != job.size {
        return Err("the image didn't arrive complete");
    }
    // read it all back: that checks what is actually in the flash
    let mut words = [0u32; 1024];
    let mut crc = Crc32::new();
    let mut at = 0u32;
    while at < job.size {
        let n = (job.size - at).min(4096);
        let w = (n as usize).div_ceil(4);
        flash.read(job.base + at, &mut words[..w]).map_err(|_| "read-back failed")?;
        let mut bytes = [0u8; 4096];
        for (i, x) in words[..w].iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes());
        }
        if at == 0 && bytes[0] != 0xE9 {
            return Err("that isn't an ESP32 firmware image");
        }
        crc.update(&bytes[..n as usize]);
        at += n;
    }
    if crc.finish() != job.crc {
        return Err("the image is damaged (checksum mismatch)");
    }
    select_slot(flash, job.slot)
}

/// Make `slot` the program the bootloader starts next.
///
/// The "which slot" record (the otadata partition) holds two numbered entries. On a board that was
/// first flashed with the old partition table, that space still holds bytes of the old program, which
/// the library rightly can't read: then the record is reset first. The new entry numbers are always
/// 1 (ota_0) or 1 then 2 (ota_1) after a reset, never 0, which some bootloaders treat differently.
#[inline(never)]
fn select_slot(flash: &mut Fl, slot: AppPartitionSubType) -> Result<(), &'static str> {
    let mut table = [0u8; partitions::PARTITION_TABLE_MAX_LEN];
    let mut upd = OtaUpdater::new(flash, &mut table).map_err(|_| "no OTA data partition")?;
    let mut ota = upd.ota_data().map_err(|_| "no OTA data partition")?;
    let current = match ota.current_app_partition() {
        Ok(c) => c,
        Err(_) => {
            esp_println::println!("ota: the slot record was unreadable (left over from the old layout), resetting it");
            ota.set_current_app_partition(AppPartitionSubType::Factory).map_err(|_| "couldn't reset the slot record")?;
            AppPartitionSubType::Factory
        }
    };
    if current == AppPartitionSubType::Factory {
        // a blank record: point it at ota_0 first, so ota_1 gets entry number 2 rather than 0
        ota.set_current_app_partition(AppPartitionSubType::Ota0).map_err(|_| "couldn't write the slot record")?;
    }
    ota.set_current_app_partition(slot).map_err(|_| "couldn't write the slot record")?;
    if ota.current_app_partition().ok() != Some(slot) {
        return Err("the slot record didn't take");
    }
    Ok(())
}

pub fn crc32(b: &[u8]) -> u32 {
    let mut c = Crc32::new();
    c.update(b);
    c.finish()
}
/// CRC-32 (IEEE, as in zip and the bridge's crc32fast).
pub struct Crc32(u32);

const TABLE: [u32; 256] = {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
};

impl Crc32 {
    pub fn new() -> Self {
        Crc32(0xFFFF_FFFF)
    }
    pub fn update(&mut self, b: &[u8]) {
        for &x in b {
            self.0 = TABLE[((self.0 ^ x as u32) & 0xFF) as usize] ^ (self.0 >> 8);
        }
    }
    pub fn finish(&self) -> u32 {
        !self.0
    }
}
