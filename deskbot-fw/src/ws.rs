//! WebSocket framing (RFC 6455), client side. Pure functions, so they can be tested off the device.

use alloc::vec::Vec;

use crate::model::{BigMem, BigVec};

/// Frames bigger than this (album art, sound clips) are kept in PSRAM (`big`), so they don't take
/// the internal RAM that Wi-Fi needs.
const BIG: usize = 16 * 1024;

pub struct Frame {
    pub fin: bool,
    pub op: u8,
    /// the payload of an ordinary frame (empty for a big one)
    pub data: Vec<u8>,
    /// the payload of a big frame, in PSRAM
    pub big: Option<BigVec<u8>>,
}

impl Frame {
    /// The payload, wherever it is kept.
    pub fn bytes(&self) -> &[u8] {
        self.big.as_deref().unwrap_or(&self.data)
    }
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        self.big.as_deref_mut().unwrap_or(&mut self.data)
    }
}

/// Take one complete frame off the front of `acc`, if there is one.
pub fn take_frame(acc: &mut BigVec<u8>) -> Option<Frame> {
    if acc.len() < 2 {
        return None;
    }
    let fin = acc[0] & 0x80 != 0;
    let op = acc[0] & 0x0F;
    let masked = acc[1] & 0x80 != 0;
    let mut len = (acc[1] & 0x7F) as usize;
    let mut i = 2;
    if len == 126 {
        if acc.len() < 4 {
            return None;
        }
        len = u16::from_be_bytes([acc[2], acc[3]]) as usize;
        i = 4;
    } else if len == 127 {
        if acc.len() < 10 {
            return None;
        }
        let l = u64::from_be_bytes(acc[2..10].try_into().ok()?);
        len = l.min(usize::MAX as u64 / 2) as usize;
        i = 10;
    }
    let mk = if masked {
        if acc.len() < i + 4 {
            return None;
        }
        let m = [acc[i], acc[i + 1], acc[i + 2], acc[i + 3]];
        i += 4;
        Some(m)
    } else {
        None
    };
    if acc.len() < i + len {
        return None;
    }
    let unmask = |d: &mut [u8]| {
        if let Some(m) = mk {
            for (k, b) in d.iter_mut().enumerate() {
                *b ^= m[k & 3];
            }
        }
    };
    let f = if len > BIG {
        let mut big = BigVec::with_capacity_in(len, BigMem);
        big.extend_from_slice(&acc[i..i + len]);
        unmask(&mut big);
        Frame { fin, op, data: Vec::new(), big: Some(big) }
    } else {
        let mut data: Vec<u8> = acc[i..i + len].to_vec();
        unmask(&mut data);
        Frame { fin, op, data, big: None }
    };
    acc.drain(..i + len);
    Some(f)
}

/// Clients must mask what they send; any changing value will do.
pub struct Mask(pub u32);
impl Mask {
    pub fn next(&mut self) -> [u8; 4] {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x.to_be_bytes()
    }
}

/// One client frame (always masked, as the protocol requires).
pub fn encode(op: u8, data: &[u8], mask: &mut Mask) -> Vec<u8> {
    let mut f: Vec<u8> = Vec::with_capacity(data.len() + 14);
    f.push(0x80 | op);
    if data.len() < 126 {
        f.push(0x80 | data.len() as u8);
    } else if data.len() <= 0xFFFF {
        f.push(0x80 | 126);
        f.extend_from_slice(&(data.len() as u16).to_be_bytes());
    } else {
        f.push(0x80 | 127);
        f.extend_from_slice(&(data.len() as u64).to_be_bytes());
    }
    let m = mask.next();
    f.extend_from_slice(&m);
    f.extend(data.iter().enumerate().map(|(k, b)| b ^ m[k & 3]));
    f
}

pub fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
