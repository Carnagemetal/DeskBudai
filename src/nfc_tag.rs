//! The NFC reader itself: a PN532 on a USB serial port (a PCR532, or a bare board on a serial adapter), and what's
//! written on a tag. Only NTAG and Ultralight tags are written, and only their own user memory: never the lock or
//! settings pages, which can't be undone.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};

/// What a reader can do, so that the tests can stand in for one.
pub trait Reader {
    /// The tag on it: its number and kind (SAK), or nothing.
    fn target(&mut self) -> Result<Option<(Vec<u8>, u8)>>;
    /// Four pages from this one, 16 bytes.
    fn read(&mut self, page: u8) -> Result<[u8; 16]>;
    fn write(&mut self, page: u8, data: [u8; 4]) -> Result<()>;
}

pub struct Pn532<P: Read + Write> {
    port: P,
}

fn frame(body: &[u8]) -> Vec<u8> {
    let len = body.len() as u8 + 1;
    let sum = body.iter().fold(0xD4u8, |s, b| s.wrapping_add(*b));
    let mut f = vec![0, 0, 0xFF, len, len.wrapping_neg(), 0xD4];
    f.extend_from_slice(body);
    f.extend([sum.wrapping_neg(), 0]);
    f
}

impl<P: Read + Write> Pn532<P> {
    /// Wake it and see that it's a PN532.
    pub fn new(port: P) -> Result<Self> {
        let mut r = Self { port };
        // (on a serial link it sleeps until it's had a few edges)
        r.port.write_all(&[0x55, 0x55, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])?;
        r.command(&[0x14, 0x01, 0x14, 0x01])?;
        if r.command(&[0x02])?.first() != Some(&0x32) {
            bail!("that isn't a PN532");
        }
        // look for a tag once and say so, instead of waiting for one for ever
        r.command(&[0x32, 0x05, 0xFF, 0x01, 0x01])?;
        Ok(r)
    }
    fn bytes(&mut self, n: usize, until: Instant) -> Result<Vec<u8>> {
        let (mut v, mut at) = (vec![0; n], 0);
        while at < n {
            if Instant::now() > until {
                bail!("the reader didn't answer");
            }
            match self.port.read(&mut v[at..]) {
                Ok(got) => at += got,
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(v)
    }
    /// The next frame's contents (empty for an acknowledgement).
    fn next(&mut self, until: Instant) -> Result<Vec<u8>> {
        let (mut a, mut b) = (0xAA, 0xAA);
        loop {
            let c = self.bytes(1, until)?[0];
            if (a, b, c) == (0, 0, 0xFF) {
                break;
            }
            (a, b) = (b, c);
        }
        let h = self.bytes(2, until)?;
        if h == [0, 0xFF] {
            self.bytes(1, until)?;
            return Ok(vec![]);
        }
        if h[0].wrapping_add(h[1]) != 0 {
            bail!("the reader's answer was garbled");
        }
        let d = self.bytes(h[0] as usize + 2, until)?;
        if d[..h[0] as usize + 1].iter().fold(0u8, |s, x| s.wrapping_add(*x)) != 0 {
            bail!("the reader's answer was garbled");
        }
        Ok(d[..h[0] as usize].to_vec())
    }
    fn command(&mut self, body: &[u8]) -> Result<Vec<u8>> {
        self.port.write_all(&frame(body))?;
        self.port.flush()?;
        let until = Instant::now() + Duration::from_millis(1200);
        if !self.next(until)?.is_empty() {
            bail!("the reader didn't take the command");
        }
        let r = self.next(until)?;
        if r.len() < 2 || r[0] != 0xD5 || r[1] != body[0] + 1 {
            bail!("the reader refused that");
        }
        Ok(r[2..].to_vec())
    }
    fn exchange(&mut self, cmd: &[u8]) -> Result<Vec<u8>> {
        let r = self.command(&[&[0x40, 0x01][..], cmd].concat())?;
        match r.split_first() {
            Some((0, data)) => Ok(data.to_vec()),
            _ => bail!("the tag didn't answer: hold it still on the reader"),
        }
    }
}

impl<P: Read + Write> Reader for Pn532<P> {
    fn target(&mut self) -> Result<Option<(Vec<u8>, u8)>> {
        let r = self.command(&[0x4A, 0x01, 0x00])?;
        // count, number, two bytes of ATQA, SAK, length, the tag's number
        let n = r.get(5).copied().unwrap_or(0) as usize;
        Ok((r.first() == Some(&1) && (4..=10).contains(&n) && r.len() >= 6 + n).then(|| (r[6..6 + n].to_vec(), r[4])))
    }
    fn read(&mut self, page: u8) -> Result<[u8; 16]> {
        self.exchange(&[0x30, page])?.get(..16).and_then(|d| d.try_into().ok()).ok_or_else(|| anyhow!("the tag didn't answer"))
    }
    fn write(&mut self, page: u8, d: [u8; 4]) -> Result<()> {
        self.exchange(&[0xA2, page, d[0], d[1], d[2], d[3]]).map(|_| ())
    }
}

/// What's known about the tag on the reader.
#[derive(Clone, Default)]
pub struct Tag {
    pub uid: String,
    pub kind: &'static str,
    /// room for writing, in bytes (0: it can't be written)
    pub size: usize,
    pub locked: bool,
    /// what's written on it: ("link" or "text" or "other", the words)
    pub holds: Option<(&'static str, String)>,
}

impl Tag {
    pub fn json(&self) -> Value {
        json!({"uid": self.uid, "kind": self.kind, "size": self.size, "writable": self.size > 0 && !self.locked, "locked": self.locked,
            "holds": self.holds.as_ref().map(|(k, v)| json!({"kind": k, "value": v}))})
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02X}")).collect()
}

/// The user memory, from page 4, as far as `size` or the end of what's written.
fn memory(r: &mut dyn Reader, size: usize) -> Result<Vec<u8>> {
    let mut m = Vec::new();
    while m.len() < size {
        m.extend(r.read(4 + (m.len() / 4) as u8)?);
        if find(&m).is_some_and(|(at, msg)| msg.is_some() || m.get(at) == Some(&0xFE)) {
            break;
        }
    }
    m.truncate(size);
    Ok(m)
}

/// Where the message's block starts (or where one should go), and the message, if all of it is here.
fn find(m: &[u8]) -> Option<(usize, Option<&[u8]>)> {
    let mut at = 0;
    while at < m.len() {
        match m[at] {
            0 => at += 1,
            0xFE => return Some((at, None)),
            t => {
                let (len, head) = match *m.get(at + 1)? {
                    0xFF => (u16::from_be_bytes([*m.get(at + 2)?, *m.get(at + 3)?]) as usize, 4),
                    n => (n as usize, 2),
                };
                if t == 3 {
                    return Some((at, m.get(at + head..at + head + len)));
                }
                at += head + len;
            }
        }
    }
    None
}

const STARTS: [&str; 5] = ["", "http://www.", "https://www.", "http://", "https://"];

/// The first record of a message, in words.
fn words(msg: &[u8]) -> Option<(&'static str, String)> {
    if msg.is_empty() {
        return None;
    }
    let other = Some(("other", "Something DeskBudai can't show".to_string()));
    // a short record of a well known kind, with a one-letter type
    let (flags, tl) = (msg[0], *msg.get(1)? as usize);
    if flags & 0x1F != 0x11 || tl != 1 {
        return other;
    }
    let len = *msg.get(2)? as usize;
    let p = msg.get(4..4 + len)?;
    match (msg.get(3)?, p.split_first()) {
        (b'U', Some((c, rest))) => Some(("link", format!("{}{}", STARTS.get(*c as usize).copied().unwrap_or(""), String::from_utf8_lossy(rest)))),
        (b'T', Some((s, rest))) if s & 0x80 == 0 => Some(("text", String::from_utf8_lossy(rest.get((s & 0x3F) as usize..)?).into_owned())),
        _ => other,
    }
}

/// A message with a web link or some text in it.
pub fn message(kind: &str, value: &str) -> Result<Vec<u8>> {
    let (kind, payload) = match kind {
        "link" => {
            let (code, rest) = [2, 4, 1, 3].iter().find_map(|&i| value.strip_prefix(STARTS[i]).map(|r| (i as u8, r))).ok_or_else(|| anyhow!("a link has to start with https:// or http://"))?;
            if rest.is_empty() || value.chars().any(|c| c.is_whitespace() || c.is_control()) {
                bail!("that doesn't look like a web link");
            }
            (b'U', [&[code][..], rest.as_bytes()].concat())
        }
        "text" if !value.is_empty() => (b'T', [&[2, b'e', b'n'][..], value.as_bytes()].concat()),
        _ => bail!("there's nothing to write"),
    };
    if payload.len() > 255 {
        bail!("that's too long for a tag: keep it under 250 letters");
    }
    Ok([&[0xD1, 1, payload.len() as u8, kind][..], &payload].concat())
}

/// Everything about the tag that's there.
pub fn look(r: &mut dyn Reader, uid: &[u8], sak: u8) -> Result<Tag> {
    let mut t = Tag { uid: hex(uid), kind: "Tag", ..Tag::default() };
    if sak != 0 {
        t.kind = if matches!(sak, 0x08 | 0x18) { "MIFARE Classic" } else { "Card" };
        return Ok(t);
    }
    // pages 2 and 3: the lock bytes, and what the tag says about its memory
    let head = r.read(2)?;
    let (lock, cc) = (&head[2..4], &head[4..8]);
    if cc[0] != 0xE1 {
        return Ok(t);
    }
    t.kind = match cc[2] {
        0x12 => "NTAG213",
        0x3E => "NTAG215",
        0x6D => "NTAG216",
        _ => "Tag",
    };
    // (no further than one page number can say)
    t.size = (cc[2] as usize * 8).min(888);
    t.locked = cc[3] & 0x0F != 0 || lock != [0, 0];
    let m = memory(r, t.size)?;
    t.holds = find(&m).and_then(|(_, msg)| msg).and_then(words);
    Ok(t)
}

/// Write a message to the tag that's there, keeping anything the maker put ahead of it, and read it back.
pub fn write(r: &mut dyn Reader, tag: &Tag, msg: &[u8]) -> Result<()> {
    if tag.size == 0 || tag.locked {
        bail!("this tag can't be written");
    }
    let old = memory(r, tag.size)?;
    let start = find(&old).map_or(0, |f| f.0);
    let mut new = old.get(..start).unwrap_or_default().to_vec();
    new.extend([3, msg.len().min(254) as u8]);
    if msg.len() > 254 {
        let n = (msg.len() as u16).to_be_bytes();
        *new.last_mut().unwrap() = 0xFF;
        new.extend(n);
    }
    new.extend_from_slice(msg);
    new.push(0xFE);
    if new.len() > tag.size {
        bail!("that's too long for this tag");
    }
    new.resize(new.len().div_ceil(4) * 4, 0);
    let first = start / 4;
    // the message reads as empty until all of it is there
    let mut empty = new[..start].to_vec();
    empty.extend([3, 0, 0xFE]);
    empty.resize(empty.len().div_ceil(4) * 4, 0);
    let page = |r: &mut dyn Reader, i: usize, from: &[u8]| r.write(4 + i as u8, from[i * 4..i * 4 + 4].try_into().unwrap());
    for i in first..empty.len() / 4 {
        page(r, i, &empty)?;
    }
    for i in empty.len() / 4..new.len() / 4 {
        page(r, i, &new)?;
    }
    for i in first..empty.len() / 4 {
        page(r, i, &new)?;
    }
    let back = memory(r, tag.size)?;
    if find(&back).and_then(|f| f.1) != Some(msg) {
        bail!("it didn't write properly: leave the tag on the reader and try again");
    }
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A tag in memory, standing in for a reader with one on it.
    pub struct Fake(pub Vec<u8>);
    impl Reader for Fake {
        fn target(&mut self) -> Result<Option<(Vec<u8>, u8)>> {
            Ok(Some((vec![4, 1, 2, 3], 0)))
        }
        fn read(&mut self, page: u8) -> Result<[u8; 16]> {
            Ok(std::array::from_fn(|i| self.0.get(page as usize * 4 + i).copied().unwrap_or(0)))
        }
        fn write(&mut self, page: u8, d: [u8; 4]) -> Result<()> {
            assert!(page >= 4 && (page as usize) < 4 + 144 / 4, "only the user memory: page {page}");
            self.0[page as usize * 4..][..4].copy_from_slice(&d);
            Ok(())
        }
    }
    /// An NTAG213 as it comes: a lock control block, then an empty message.
    fn new_tag() -> Fake {
        let mut m = vec![0; 180];
        m[12..16].copy_from_slice(&[0xE1, 0x10, 0x12, 0]);
        m[16..24].copy_from_slice(&[1, 3, 0xA0, 0x0C, 0x34, 3, 0, 0xFE]);
        Fake(m)
    }

    #[test]
    fn blank_then_written() {
        let mut f = new_tag();
        let t = look(&mut f, &[4, 1, 2, 3], 0).unwrap();
        assert_eq!((t.kind, t.size, t.locked, t.holds.clone(), t.uid.as_str()), ("NTAG213", 144, false, None, "04010203"));
        for (kind, value) in [("link", "https://example.com/a"), ("text", "Kitchen"), ("link", "http://www.example.com")] {
            write(&mut f, &t, &message(kind, value).unwrap()).unwrap();
            assert_eq!(look(&mut f, &[4, 1, 2, 3], 0).unwrap().holds, Some((kind, value.to_string())));
            assert_eq!(f.0[16..21], [1, 3, 0xA0, 0x0C, 0x34], "the maker's block stays");
        }
        assert!(write(&mut f, &t, &message("text", &"x".repeat(200)).unwrap()).is_err(), "too long");
    }
    #[test]
    fn what_is_refused() {
        for (kind, value) in [("link", "javascript:alert(1)"), ("link", "https://"), ("link", "https://a b"), ("text", ""), ("app", "x")] {
            assert!(message(kind, value).is_err(), "{kind} {value}");
        }
        let mut f = new_tag();
        f.0[15] = 0x0F;
        let t = look(&mut f, &[4], 0).unwrap();
        assert!(t.locked && write(&mut f, &t, &message("text", "a").unwrap()).is_err());
        assert_eq!(look(&mut f, &[4], 8).unwrap().size, 0, "a MIFARE Classic is only known by its number");
    }

    /// A stream that answers like a PN532.
    struct Wire(Vec<u8>, std::collections::VecDeque<u8>);
    impl Write for Wire {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            if b.starts_with(&[0, 0, 0xFF]) {
                let body = &b[6..b.len() - 2];
                let answer: Vec<u8> = match body[0] {
                    0x02 => vec![0x32, 1, 6, 7],
                    0x4A => [vec![1, 1, 0, 0x44, 0, 7], vec![4, 0xA2, 0x19, 0x7F, 0x2A, 0x11, 0x80]].concat(),
                    _ => vec![],
                };
                self.1.extend([0, 0, 0xFF, 0, 0xFF, 0]);
                let mut f = frame(&[&[body[0] + 1][..], &answer].concat());
                f[5] = 0xD5;
                let n = f.len();
                f[n - 2] = f[n - 2].wrapping_sub(1);
                self.1.extend(f);
                self.0.push(body[0]);
            }
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl Read for Wire {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            let n = b.len().min(self.1.len());
            b[..n].iter_mut().for_each(|x| *x = self.1.pop_front().unwrap());
            Ok(n)
        }
    }
    #[test]
    fn talks_to_a_pn532() {
        assert_eq!(frame(&[0x02]), [0, 0, 0xFF, 2, 0xFE, 0xD4, 2, 0x2A, 0], "GetFirmwareVersion, as in the maker's manual");
        let mut r = Pn532::new(Wire(vec![], Default::default())).unwrap();
        assert_eq!(r.target().unwrap(), Some((vec![4, 0xA2, 0x19, 0x7F, 0x2A, 0x11, 0x80], 0)));
        assert_eq!(r.port.0, [0x14, 0x02, 0x32, 0x4A]);
    }
}
