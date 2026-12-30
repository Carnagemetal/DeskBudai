//! Pictures in Chat, on the Companion's side: added with the + button or pasted, they wait over the field until the
//! question is asked, then go to the bridge ahead of it. Each is made afresh here, on a thread of its own: smaller, upright,
//! and without what a camera writes in it (where it was taken, and with what). Which AI may have one is for the bridge to
//! say (its own src/pics.rs): what it answers is shown beside them.
#![cfg_attr(not(windows), allow(dead_code))]

use crate::bubble::paint;
use crate::gfx::{measure, rounded, words};
use crate::skin::R;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, imageops::FilterType};
use std::collections::VecDeque;
use std::io::Cursor;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use tiny_skia::{FillRule, FilterQuality, Pattern, Pixmap, SpreadMode, Stroke, Transform};

/// With one question.
pub const MOST: usize = 4;
/// Its longest side, once it's made smaller, and the longest one can have been.
const WIDEST: u32 = 1600;
const TOO_WIDE: u32 = 20_000;
/// A file that's bigger isn't read.
const BIGGEST: u64 = 80 * 1024 * 1024;
/// As it's kept to be shown: twice the size it has in the chat.
const SMALL: (u32, u32) = (380, 272);
const OPENS: &str = "That can't be opened as a picture. Save it as a JPG or PNG first";

#[derive(Clone)]
pub struct Pic {
    /// its number, for the bridge
    pub n: u64,
    pub jpg: Arc<Vec<u8>>,
    pub size: (u32, u32),
    small: Arc<Pixmap>,
}
impl PartialEq for Pic {
    fn eq(&self, o: &Pic) -> bool {
        self.n == o.n
    }
}
/// What one may take in memory, opened out.
const MOST_BYTES: u64 = 700 * 1024 * 1024;

impl std::fmt::Debug for Pic {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "a picture ({} x {})", self.size.0, self.size.1)
    }
}
impl Pic {
    /// Any picture file, made into one to send. The words of an error are for the person.
    pub fn new(file: &[u8]) -> Result<Pic, String> {
        let mut r = ImageReader::new(Cursor::new(file)).with_guessed_format().map_err(|_| OPENS)?;
        let mut most = image::Limits::default();
        (most.max_image_width, most.max_image_height, most.max_alloc) = (Some(TOO_WIDE), Some(TOO_WIDE), Some(MOST_BYTES));
        r.limits(most);
        let mut d = r.into_decoder().map_err(|e| if matches!(e, image::ImageError::Limits(_)) { "That picture is too big" } else { OPENS })?;
        // (its own limits don't count what the whole picture takes, only how wide it is)
        if d.total_bytes() > MOST_BYTES {
            return Err("That picture is too big".into());
        }
        let up = d.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
        let mut im = DynamicImage::from_decoder(d).map_err(|e| if matches!(e, image::ImageError::Limits(_)) { "That picture is too big" } else { OPENS })?;
        if im.width().max(im.height()) > WIDEST {
            im = im.resize(WIDEST, WIDEST, FilterType::Triangle);
        }
        im.apply_orientation(up);
        Pic::of(&flat(im)).ok_or_else(|| OPENS.into())
    }
    fn of(im: &image::RgbImage) -> Option<Pic> {
        static N: AtomicU64 = AtomicU64::new(1);
        // (only what's in the picture goes in: nothing that came with it is copied)
        let mut jpg = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 88).encode_image(im).ok()?;
        let s = image::DynamicImage::ImageRgb8(im.clone()).resize_to_fill(SMALL.0, SMALL.1, FilterType::Triangle).to_rgba8();
        let mut small = Pixmap::new(SMALL.0, SMALL.1)?;
        small.data_mut().copy_from_slice(s.as_raw()); // (nothing in it is see-through)
        Some(Pic { n: N.fetch_add(1, Relaxed), jpg: Arc::new(jpg), size: im.dimensions(), small: Arc::new(small) })
    }
    /// A small copy, for the chat history.
    pub fn to_keep(&self) -> Option<Vec<u8>> {
        let im = image::load_from_memory_with_format(&self.jpg, ImageFormat::Jpeg).ok()?;
        let im = if im.width().max(im.height()) > 800 { im.resize(800, 800, FilterType::Triangle) } else { im };
        let mut out = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 82).encode_image(&im.to_rgb8()).ok()?;
        Some(out)
    }
    /// What the bridge is told, in pieces that fit in one message each.
    fn pieces(&self) -> Vec<String> {
        const PIECE: usize = 39_000; // (whole threes, so that the pieces' letters fit together)
        let of = self.jpg.len().div_ceil(PIECE);
        self.jpg.chunks(PIECE).enumerate().map(|(i, c)| format!("{{\"t\":\"pic\",\"n\":{},\"i\":{i},\"of\":{of},\"d\":\"{}\"}}", self.n, base64(c))).collect()
    }
}
/// Without anything see-through: that's white, as on paper.
fn flat(im: DynamicImage) -> image::RgbImage {
    if !im.color().has_alpha() {
        return im.to_rgb8();
    }
    let im = im.to_rgba8();
    // (some programs leave how solid it is at nothing at all)
    let solid = im.pixels().all(|p| p.0[3] == 0);
    let mut out = image::RgbImage::new(im.width(), im.height());
    for (o, p) in out.pixels_mut().zip(im.pixels()) {
        let a = if solid { 255 } else { p.0[3] as u32 };
        o.0 = [0, 1, 2].map(|i| ((p.0[i] as u32 * a + 255 * (255 - a)) / 255) as u8);
    }
    out
}
fn base64(b: &[u8]) -> String {
    const L: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let v = (c[0] as u32) << 16 | (c.get(1).copied().unwrap_or(0) as u32) << 8 | c.get(2).copied().unwrap_or(0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { L[(v >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

/// A picture as it's on the clipboard, with the start that a file of one has. None if it isn't whole.
pub fn from_clipboard(dib: &[u8]) -> Option<Vec<u8>> {
    let u = |at: usize| dib.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let (head, bits, how, used) = (u(0)?, u(12)? >> 16, u(16)?, u(32)?);
    if !(40..=1024).contains(&head) || dib.len() <= head as usize {
        return None;
    }
    // after the head: which bits are which colour (in the short head only), then the colours it's made with
    let masks = if head == 40 { match how { 3 => 12, 6 => 16, _ => 0 } } else { 0 };
    let colours = if used > 0 { used.min(256) } else if bits <= 8 { 1 << bits } else { 0 };
    let from = 14 + head + masks + colours * 4;
    let mut f = b"BM".to_vec();
    f.extend((14 + dib.len() as u32).to_le_bytes());
    f.extend([0; 4]);
    f.extend(from.to_le_bytes());
    f.extend_from_slice(dib);
    Some(f)
}

// ------------------------------------------------------------ getting them ready ---

/// Pictures that are ready, or why one isn't; and how many are being made.
static READY: Mutex<Vec<Result<Pic, String>>> = Mutex::new(vec![]);
static MAKING: AtomicU64 = AtomicU64::new(0);

pub enum From {
    Bytes(Vec<u8>),
    File(std::path::PathBuf),
}
/// Make these ready, on a thread of its own.
pub fn add(l: Vec<From>) {
    if l.is_empty() {
        return;
    }
    MAKING.fetch_add(1, Relaxed);
    let made = std::thread::Builder::new().name("pictures".into()).spawn(move || {
        struct Done;
        impl Drop for Done {
            fn drop(&mut self) {
                MAKING.fetch_sub(1, Relaxed);
            }
        }
        let _done = Done;
        for f in l.into_iter().take(MOST + 1) {
            let r = match f {
                From::Bytes(b) => Pic::new(&b),
                From::File(p) => match std::fs::metadata(&p) {
                    Ok(m) if m.len() > BIGGEST => Err("That picture is too big".into()),
                    Ok(m) if m.is_file() => std::fs::read(&p).map_err(|_| OPENS.to_string()).and_then(|b| Pic::new(&b)),
                    _ => Err(OPENS.into()),
                },
            };
            READY.lock().unwrap().push(r);
        }
    });
    if made.is_err() {
        MAKING.fetch_sub(1, Relaxed);
    }
}
pub fn ready() -> Vec<Result<Pic, String>> {
    std::mem::take(&mut READY.lock().unwrap())
}
pub fn making() -> bool {
    MAKING.load(Relaxed) > 0
}

/// Pieces on their way to the bridge. They have a line of their own: the one for everything else is short, and a full one
/// drops what comes next.
static OUT: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
pub fn send(l: &[Pic]) {
    OUT.lock().unwrap().extend(l.iter().flat_map(|p| p.pieces()));
}
pub fn next_piece() -> Option<String> {
    OUT.lock().unwrap().pop_front()
}

// ------------------------------------------------------------ who gets them ---

/// Who the question would go to now, as the bridge says.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Who {
    /// the cloud AIs, in words
    pub names: String,
    pub local: bool,
    /// left out: they can't see pictures
    pub out: Vec<String>,
    /// the local model that would answer and can't see them, one here that can, and who else could be asked
    pub blind: Option<String>,
    pub eyes: Option<String>,
    pub ask: Option<String>,
}
pub static WHO: Mutex<Option<Who>> = Mutex::new(None);
/// One that was asked couldn't see the pictures, and was left out.
pub static LEFT: Mutex<Vec<String>> = Mutex::new(vec![]);
/// The question on the card that's up is about sending pictures: its number.
pub static ASKS: AtomicU64 = AtomicU64::new(0);

/// A message from the bridge that's about them. The card itself goes on to be read as any other.
pub fn read(v: &crate::json::Json) -> bool {
    let s = |k: &str| v.str(k).filter(|t| !t.is_empty()).map(String::from);
    match v.str("t") {
        Some("pic_who") => {
            let out = v.arr("out").iter().filter_map(|i| i.as_str()).map(String::from).collect();
            *WHO.lock().unwrap() = Some(Who { names: s("names").unwrap_or_default(), local: v.bool("local") == Some(true), out, blind: s("blind"), eyes: s("eyes"), ask: s("ask") });
        }
        Some("pic_out") => LEFT.lock().unwrap().extend(s("name")),
        Some("permit") => {
            if v.bool("on") == Some(true) {
                ASKS.store(if v.int("pic").is_some() { v.num("id").unwrap_or(0.0) as u64 } else { 0 }, Relaxed);
            }
            return false;
        }
        _ => return false,
    }
    true
}

/// What waits over the field.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Tray {
    /// pictures can be added at all
    pub on: bool,
    pub list: Vec<Pic>,
    /// more are being made ready
    pub making: bool,
    pub who: Option<Who>,
    /// they're for a coding job, which only Claude does
    pub job: bool,
}
impl Tray {
    pub fn some(&self) -> bool {
        !self.list.is_empty() || self.making
    }
    pub fn blind(&self) -> Option<&Who> {
        self.who.as_ref().filter(|w| w.blind.is_some() && !self.list.is_empty())
    }
    /// Where they go, in a line and a smaller one under it.
    fn says(&self) -> Option<(bool, String, String)> {
        if self.job && !self.list.is_empty() {
            return Some((true, "Goes With the Job to Claude".into(), "Cloud. It leaves your PC.".into()));
        }
        let w = self.who.as_ref().filter(|_| !self.list.is_empty())?;
        let cloud = !w.names.is_empty();
        let to = if cloud && w.local { format!("Goes to {} and Local AI", w.names) } else if cloud { format!("Goes to {}", w.names) } else { "Goes to This PC Only".into() };
        let more = if !w.out.is_empty() { format!("{} can\u{2019}t see pictures.", w.out.join(", ")) } else if cloud { "Cloud. It leaves your PC.".into() } else { "Local AI. Nothing leaves.".into() };
        Some((cloud, to, more))
    }
}

// ------------------------------------------------------------ drawing them ---

/// One of them, filling `r`.
pub fn draw(pm: &mut Pixmap, p: &Pic, r: R, round: f32, k: f32) {
    let Some(path) = rounded(r.x, r.y, r.w, r.h, round) else { return };
    let s = &p.small;
    let z = (r.w / s.width() as f32).max(r.h / s.height() as f32);
    let (x, y) = (r.x + (r.w - s.width() as f32 * z) / 2.0, r.y + (r.h - s.height() as f32 * z) / 2.0);
    let how = Pattern::new((**s).as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, 1.0, Transform::from_scale(z, z).post_translate(x, y));
    pm.fill_path(&path, &tiny_skia::Paint { shader: how, anti_alias: true, ..Default::default() }, FillRule::Winding, Transform::identity(), None);
    pm.stroke_path(&path, &paint(91, 93, 110, 255), &Stroke { width: 1.2 * k, ..Default::default() }, Transform::identity(), None);
}
fn cross(pm: &mut Pixmap, (cx, cy): (f32, f32), k: f32) {
    let id = Transform::identity();
    if let Some(c) = tiny_skia::PathBuilder::from_circle(cx, cy, 9.5 * k) {
        pm.fill_path(&c, &paint(244, 243, 250, 255), FillRule::Winding, id, None);
    }
    let mut b = tiny_skia::PathBuilder::new();
    let s = 3.4 * k;
    b.move_to(cx - s, cy - s);
    b.line_to(cx + s, cy + s);
    b.move_to(cx + s, cy - s);
    b.line_to(cx - s, cy + s);
    if let Some(p) = b.finish() {
        pm.stroke_path(&p, &paint(29, 27, 38, 255), &Stroke { width: 1.8 * k, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, id, None);
    }
}
/// A cloud, or this PC.
fn place(pm: &mut Pixmap, cloud: bool, (x, y): (f32, f32), k: f32) {
    let (id, line) = (Transform::identity(), Stroke { width: 1.5 * k, line_cap: tiny_skia::LineCap::Round, ..Default::default() });
    let white = paint(255, 255, 255, 255);
    let mut b = tiny_skia::PathBuilder::new();
    let at = |a: f32, c: f32| (x + a * k, y + c * k);
    if cloud {
        let to = |b: &mut tiny_skia::PathBuilder, c: [f32; 6]| {
            let ((a, d), (e, f), (g, h)) = (at(c[0], c[1]), at(c[2], c[3]), at(c[4], c[5]));
            b.cubic_to(a, d, e, f, g, h);
        };
        let s = at(4.5, 11.0);
        b.move_to(s.0, s.1);
        let s = at(11.7, 11.0);
        b.line_to(s.0, s.1);
        to(&mut b, [15.8, 11.0, 16.0, 4.8, 12.0, 4.6]);
        to(&mut b, [11.4, 0.4, 5.2, -0.4, 3.9, 5.0]);
        to(&mut b, [0.2, 5.4, 0.4, 11.0, 4.5, 11.0]);
        b.close();
    } else {
        if let Some(p) = rounded(x + k, y + k, 13.0 * k, 8.0 * k, 1.5 * k) {
            pm.stroke_path(&p, &white, &line, id, None);
        }
        let (s, e) = (at(5.0, 12.0), at(10.0, 12.0));
        b.move_to(s.0, s.1);
        b.line_to(e.0, e.1);
    }
    if let Some(p) = b.finish() {
        pm.stroke_path(&p, &white, &line, id, None);
    }
}
/// Where each of those that wait is in `r`, and what's left beside them.
fn places(t: &Tray, r: R, k: f32) -> (Vec<R>, f32) {
    let n = t.list.len() + t.making as usize;
    // (with many they're smaller, so that there's room for the words)
    let side = if n > 2 { r.h.min(44.0 * k) } else { r.h };
    let step = side + 11.0 * k;
    ((0..n).map(|i| R { x: r.x + i as f32 * step, y: r.y + (r.h - side) / 2.0, w: side, h: side }).collect(), r.x + n as f32 * step)
}
/// The cross on each, for a click.
pub fn crosses(t: &Tray, r: R, k: f32) -> Vec<R> {
    let l = places(t, r, k).0;
    l.into_iter().take(t.list.len()).map(|b| R { x: b.x + b.w - 14.0 * k, y: b.y - 9.0 * k, w: 24.0 * k, h: 24.0 * k }).collect()
}
/// The ones that wait, in `r`, and where they go beside them.
pub fn strip(pm: &mut Pixmap, t: &Tray, r: R, k: f32) {
    let (l, x) = places(t, r, k);
    for (i, b) in l.into_iter().enumerate() {
        let side = b.w;
        match t.list.get(i) {
            Some(p) => {
                draw(pm, p, b, side * 0.19, k);
                cross(pm, (b.x + b.w - 2.0 * k, b.y + 3.0 * k), k);
            }
            None => {
                if let Some(p) = rounded(b.x, b.y, b.w, b.h, side * 0.19) {
                    pm.fill_path(&p, &paint(38, 40, 50, 255), FillRule::Winding, Transform::identity(), None);
                }
                for d in 0..3 {
                    if let Some(p) = tiny_skia::PathBuilder::from_circle(b.x + b.w / 2.0 + (d as f32 - 1.0) * 8.0 * k, b.y + b.h / 2.0, 2.0 * k) {
                        pm.fill_path(&p, &paint(150, 154, 168, 255), FillRule::Winding, Transform::identity(), None);
                    }
                }
            }
        }
    }
    if let Some((cloud, to, more)) = t.says() {
        let (s, room) = (13.0 * k, r.x + r.w - x);
        let mid = r.y + r.h / 2.0;
        place(pm, cloud, (x, mid - 14.0 * k), k);
        words(&mut pm.as_mut(), &crate::chat::shorten(&to, s, room - 22.0 * k), true, s, x + 21.0 * k, mid - 4.0 * k, &paint(255, 255, 255, 255));
        let more = if measure(&more, false, 12.5 * k) > room && cloud && more.starts_with("Cloud") { "It leaves your PC.".to_string() } else { more };
        words(&mut pm.as_mut(), &crate::chat::fit(&more, 12.5 * k, room), false, 12.5 * k, x, mid + 13.0 * k, &paint(195, 197, 211, 255));
    }
}
/// The + button.
pub fn plus(pm: &mut Pixmap, b: R, k: f32) {
    let id = Transform::identity();
    if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
        pm.fill_path(&p, &paint(38, 40, 50, 255), FillRule::Winding, id, None);
    }
    let (cx, cy, s) = (b.x + b.w / 2.0, b.y + b.h / 2.0, 6.0 * k);
    let mut l = tiny_skia::PathBuilder::new();
    l.move_to(cx - s, cy);
    l.line_to(cx + s, cy);
    l.move_to(cx, cy - s);
    l.line_to(cx, cy + s);
    if let Some(p) = l.finish() {
        pm.stroke_path(&p, &paint(244, 245, 250, 255), &Stroke { width: 2.0 * k, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, id, None);
    }
}
/// An arrow up, for sending, on the microphone's place.
pub fn arrow_up(pm: &mut Pixmap, (cx, cy): (f32, f32), k: f32) {
    let mut l = tiny_skia::PathBuilder::new();
    l.move_to(cx, cy + 6.5 * k);
    l.line_to(cx, cy - 6.0 * k);
    l.move_to(cx - 5.2 * k, cy - 1.2 * k);
    l.line_to(cx, cy - 6.4 * k);
    l.line_to(cx + 5.2 * k, cy - 1.2 * k);
    if let Some(p) = l.finish() {
        pm.stroke_path(&p, &paint(255, 255, 255, 255), &Stroke { width: 2.1 * k, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() }, Transform::identity(), None);
    }
}

// ------------------------------------------------------------ from Windows ---

/// Is there a picture on the clipboard, and no words? (A table copied from a spreadsheet is both: that's for its words.)
#[cfg(windows)]
pub fn can_paste() -> bool {
    use windows::Win32::System::DataExchange::IsClipboardFormatAvailable;
    // SAFETY: only asks. (13 is words, 8 and 17 pictures, 15 files)
    unsafe {
        let has = |f: u32| IsClipboardFormatAvailable(f).is_ok();
        !has(13) && (has(8) || has(17) || has(15) || has(png()))
    }
}
#[cfg(windows)]
fn png() -> u32 {
    // SAFETY: a name's number, the same for every program
    unsafe { windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::w!("PNG")) }
}
/// What's on it.
#[cfg(windows)]
pub fn paste(h: windows::Win32::Foundation::HWND) -> Vec<From> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
    // SAFETY: what's read is copied out while the clipboard is open, and no more of it than Windows says there is
    unsafe {
        if OpenClipboard(Some(h)).is_err() {
            return vec![];
        }
        let bytes = |f: u32| -> Option<Vec<u8>> {
            let m = HGLOBAL(GetClipboardData(f).ok()?.0);
            let n = GlobalSize(m);
            if n == 0 || n > 700 * 1024 * 1024 {
                return None;
            }
            let p = GlobalLock(m) as *const u8;
            if p.is_null() {
                return None;
            }
            let b = std::slice::from_raw_parts(p, n).to_vec();
            let _ = GlobalUnlock(m);
            Some(b)
        };
        let l = if let Some(b) = bytes(png()) {
            vec![From::Bytes(b)]
        } else if let Ok(d) = GetClipboardData(15) {
            let d = HDROP(d.0);
            let n = DragQueryFileW(d, u32::MAX, None);
            (0..n.min(MOST as u32 + 1)).map(|i| {
                let mut b = vec![0u16; DragQueryFileW(d, i, None) as usize + 1];
                let n = DragQueryFileW(d, i, Some(&mut b)) as usize;
                From::File(std::path::PathBuf::from(<std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&b[..n])))
            }).collect()
        } else {
            [17, 8].into_iter().find_map(|f| from_clipboard(&bytes(f)?)).map(From::Bytes).into_iter().collect()
        };
        let _ = CloseClipboard();
        l
    }
}

/// The picker is open.
pub static PICKING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Windows' own window for choosing pictures, over `h`. Those that are chosen come in as they're ready.
#[cfg(windows)]
pub fn pick(h: windows::Win32::Foundation::HWND) {
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
    use windows::core::{HSTRING, w};
    if PICKING.swap(true, Relaxed) {
        return;
    }
    let over = h.0 as isize;
    let went = std::thread::Builder::new().name("picker".into()).spawn(move || {
        // SAFETY: the usual COM calls, on a thread of its own; each path is copied before it's freed
        let got = unsafe {
            let begun = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let l = (|| -> windows::core::Result<Vec<From>> {
                let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
                d.SetOptions(d.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)?;
                d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("Pictures"), pszSpec: w!("*.jpg;*.jpeg;*.jfif;*.png;*.webp;*.gif;*.bmp") }])?;
                d.SetTitle(&HSTRING::from("Choose Pictures"))?;
                if d.Show(Some(windows::Win32::Foundation::HWND(over as *mut _))).is_err() {
                    return Ok(vec![]);
                }
                let all = d.GetResults()?;
                (0..all.GetCount()?.min(MOST as u32 + 1)).map(|i| {
                    let p = all.GetItemAt(i)?.GetDisplayName(SIGDN_FILESYSPATH)?;
                    let s = p.to_hstring().to_os_string();
                    CoTaskMemFree(Some(p.0 as *const _));
                    Ok(From::File(s.into()))
                }).collect()
            })();
            if begun {
                CoUninitialize();
            }
            l
        };
        match got {
            Ok(l) => add(l),
            Err(_) => READY.lock().unwrap().push(Err("The window for choosing pictures didn't open".into())),
        }
        PICKING.store(false, Relaxed);
    });
    if went.is_err() {
        PICKING.store(false, Relaxed);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A made-up photo of a plant, in the style of the approved design.
    pub(crate) fn plant(w: u32, h: u32) -> DynamicImage {
        let mut im = image::RgbImage::new(w, h);
        let (fw, fh) = (w as f32, h as f32);
        let leaf = [(0.30, 0.22, 0.12, 0.07, [95, 160, 74]), (0.60, 0.20, 0.12, 0.07, [95, 160, 74]), (0.22, 0.48, 0.11, 0.06, [227, 194, 60]), (0.66, 0.49, 0.11, 0.06, [227, 194, 60])];
        for (x, y, p) in im.enumerate_pixels_mut() {
            let (x, y) = (x as f32 / fw, y as f32 / fh);
            p.0 = if y > 0.76 { [185, 138, 94] } else if (0.68..0.94).contains(&x) && y < 0.55 { [244, 251, 255] } else { [207, 227, 234] };
            if (x - 0.44).abs() < 0.012 && (0.25..0.62).contains(&y) {
                p.0 = [77, 122, 58];
            }
            if let Some(l) = leaf.iter().find(|l| ((x - l.0) / l.2).powi(2) + ((y - l.1) / l.3).powi(2) < 1.0) {
                p.0 = l.4;
            }
            if (0.58..0.85).contains(&y) && (x - 0.44).abs() < 0.14 - (y - 0.58) * 0.14 {
                p.0 = if y < 0.65 { [218, 115, 80] } else { [201, 97, 63] };
            }
        }
        DynamicImage::ImageRgb8(im)
    }
    pub(crate) fn file(im: &DynamicImage, f: ImageFormat) -> Vec<u8> {
        let mut b = vec![];
        im.write_to(&mut Cursor::new(&mut b), f).unwrap();
        b
    }

    /// A small file that opens out to more than there may be room for.
    #[test]
    fn not_too_much_memory() {
        let mut f = file(&plant(8, 8), ImageFormat::Png);
        // (only its header is read before it's turned down: 20,000 by 20,000, 16 bits a colour, see-through)
        f[16..26].copy_from_slice(&[0, 0, 0x4E, 0x20, 0, 0, 0x4E, 0x20, 16, 6]);
        let mut c = !0u32;
        for b in &f[12..29] {
            c ^= *b as u32;
            for _ in 0..8 { c = if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; }
        }
        f[29..33].copy_from_slice(&(!c).to_be_bytes());
        assert_eq!(Pic::new(&f).unwrap_err(), "That picture is too big");
    }
    #[test]
    fn made_smaller() {
        let p = Pic::new(&file(&plant(3200, 2400), ImageFormat::Png)).unwrap();
        assert_eq!(p.size, (1600, 1200));
        assert_eq!(&p.jpg[..3], &[0xFF, 0xD8, 0xFF]);
        assert!(p.jpg.len() < 700_000);
        // one that's small stays as it is
        for f in [ImageFormat::Jpeg, ImageFormat::Gif, ImageFormat::Bmp, ImageFormat::WebP] {
            assert_eq!(Pic::new(&file(&plant(90, 60), f)).unwrap().size, (90, 60), "{f:?}");
        }
        assert!(Pic::new(b"not a picture").is_err());
        assert!(Pic::new(&[]).is_err());
    }
    /// A photo from a phone lies on its side, with a note to turn it, and where it was taken.
    #[test]
    fn turned_and_nothing_else_kept() {
        let jpg = file(&plant(80, 40), ImageFormat::Jpeg);
        // Orientation 6 (a quarter turn), and a camera's name
        let mut tiff = b"MM\0*\0\0\0\x08\0\x02\x01\x0f\0\x02\0\0\0\x0b\0\0\0\x26\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0".to_vec();
        tiff.extend(b"SecretCam1\0");
        let mut exif = b"Exif\0\0".to_vec();
        exif.extend(tiff);
        let mut b = jpg[..2].to_vec();
        b.extend([0xFF, 0xE1]);
        b.extend((exif.len() as u16 + 2).to_be_bytes());
        b.extend(&exif);
        b.extend(&jpg[2..]);
        let p = Pic::new(&b).unwrap();
        assert_eq!(p.size, (40, 80), "it's upright");
        let has = |w: &[u8]| p.jpg.windows(w.len()).any(|x| x == w);
        assert!(!has(b"Exif") && !has(b"SecretCam"), "nothing of the camera's is in it");
    }
    #[test]
    fn see_through_is_white() {
        let mut im = image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 0, 0, 0]));
        assert_eq!(flat(im.clone().into()).get_pixel(0, 0).0, [200, 0, 0], "nothing said how solid it is");
        im.put_pixel(1, 1, image::Rgba([200, 0, 0, 255]));
        let f = flat(im.into());
        assert_eq!((f.get_pixel(0, 0).0, f.get_pixel(1, 1).0), ([255; 3], [200, 0, 0]));
    }
    #[test]
    fn off_the_clipboard() {
        let bmp = file(&plant(30, 20), ImageFormat::Bmp);
        assert_eq!(Pic::new(&from_clipboard(&bmp[14..]).unwrap()).unwrap().size, (30, 20));
        assert!(from_clipboard(&bmp[14..40]).is_none());
        assert!(from_clipboard(&[]).is_none());
        // (a head that says it has more than there is)
        assert!(from_clipboard(&[0xFF; 60]).is_none());
    }
    #[test]
    fn in_pieces() {
        assert_eq!((base64(b"M"), base64(b"Ma"), base64(b"Man"), base64(b"Many")), ("TQ==".into(), "TWE=".into(), "TWFu".into(), "TWFueQ==".into()));
        let p = Pic::new(&file(&plant(1600, 1200), ImageFormat::Png)).unwrap();
        let l = p.pieces();
        assert!(!l.is_empty() && l.iter().all(|m| m.len() < 60_000 && serde_json::from_str::<serde_json::Value>(m).is_ok()));
    }
    #[test]
    fn kept_smaller() {
        let p = Pic::new(&file(&plant(1600, 1200), ImageFormat::Png)).unwrap();
        assert_eq!(Pic::new(&p.to_keep().unwrap()).unwrap().size, (800, 600));
    }
}
