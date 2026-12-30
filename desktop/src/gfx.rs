//! The bot's shapes and text drawn sharp: the desktop version of deskbot-fw/src/gfx.rs. The pages
//! (ui.rs) ask for the same circles, lines and words in the bot's 480 x 480 points; here they come
//! out as smooth outlines at whatever size the window really is.

use crate::ui::{BG, FAINT, RING_R, RING_T, font_safe};
pub use embedded_graphics::{geometry::Angle, pixelcolor::Rgb565, prelude::*};
use std::{cell::RefCell, collections::HashMap, sync::OnceLock};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapMut, PixmapPaint, Stroke, Transform};
pub use u8g2_fonts::types::HorizontalAlignment;

pub const W: i32 = 480;
pub const H: i32 = 480;
pub const ROWS: usize = 16;

// ------------------------------------------------------------------ the surface ---

/// The picture being drawn, `k` real pixels to one of the bot's.
pub struct Strip<'a> {
    pm: Option<PixmapMut<'a>>,
    k: f32,
    pub dx: i32,
}
impl<'a> Strip<'a> {
    /// The board draws in strips; here the whole page is drawn at once (see `on`).
    pub fn new(_: &'a mut [u8], _: i32) -> Self {
        Strip { pm: None, k: 1.0, dx: 0 }
    }
    pub fn on(pm: PixmapMut<'a>, k: f32) -> Self {
        Strip { pm: Some(pm), k, dx: 0 }
    }
    /// (the whole page is drawn at once: see the bot's)
    pub fn holds(&self, _: i32, _: i32) -> bool {
        true
    }
    fn at(&self) -> Transform {
        Transform::from_scale(self.k, self.k).pre_translate(self.dx as f32, 0.0)
    }
    fn fill(&mut self, p: &Path, c: Rgb565, t: Transform) {
        let t = self.at().pre_concat(t);
        if let Some(pm) = self.pm.as_mut() {
            pm.fill_path(p, &paint(c), FillRule::Winding, t, None);
        }
    }
    fn stroke(&mut self, p: &Path, c: Rgb565, w: f32) {
        let s = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        let t = self.at();
        if let Some(pm) = self.pm.as_mut() {
            pm.stroke_path(p, &paint(c), &s, t, None);
        }
    }
    /// A picture (RGB565, big-endian) with its top left corner at (x, y).
    pub fn art(&mut self, x: i32, y: i32, w: i32, h: i32, px: &[u8]) {
        let Some(mut img) = Pixmap::new(w.max(1) as u32, h.max(1) as u32) else { return };
        for (o, p) in img.data_mut().chunks_exact_mut(4).zip(px.chunks_exact(2)) {
            let (r, g, b) = rgb(u16::from_be_bytes([p[0], p[1]]));
            o.copy_from_slice(&[r, g, b, 255]);
        }
        let t = self.at().pre_translate(x as f32, y as f32);
        let how = PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() };
        if let Some(pm) = self.pm.as_mut() {
            pm.draw_pixmap(0, 0, img.as_ref(), &how, t, None);
        }
    }
}

/// The bot's thin border goes round its screen; here it's the window's own (`Skin::tint`).
pub fn draw_edge(_: &mut [u8], _: i32, _: Option<Rgb565>) {}
/// Words drawn beforehand, a bit a pixel and four times as big, `w` by `h` of the bot's pixels (Message Animations).
pub fn mask(w: i32, h: i32, draw: impl Fn(&mut Strip)) -> crate::face::postpen::Words {
    const K: i32 = 4;
    let mut m = crate::face::postpen::Words::new((w * K) as usize, (h * K) as usize, K as usize);
    if let Some(mut pm) = Pixmap::new((w * K) as u32, (h * K) as u32) {
        draw(&mut Strip::on(pm.as_mut(), K as f32));
        let wide = (w * K) as usize;
        for (i, _) in pm.data().chunks_exact(4).enumerate().filter(|p| p.1[3] > 127) {
            m.set(i % wide, i / wide);
        }
    }
    m
}

/// The screen's 16-bit colours as full ones.
pub fn rgb(v: u16) -> (u8, u8, u8) {
    let (r, g, b) = (v >> 11, (v >> 5) & 63, v & 31);
    ((r << 3 | r >> 2) as u8, (g << 2 | g >> 4) as u8, (b << 3 | b >> 2) as u8)
}
fn paint(c: Rgb565) -> Paint<'static> {
    let (r, g, b) = rgb(c.into_storage());
    let mut p = Paint { anti_alias: true, ..Default::default() };
    p.set_color_rgba8(r, g, b, 255);
    p
}

// ------------------------------------------------------------------ shapes ---
// The names and calls of the embedded-graphics shapes the pages use.

#[derive(Clone, Copy)]
pub struct PrimitiveStyle {
    fill: Option<Rgb565>,
    stroke: Option<(Rgb565, u32)>,
}
impl PrimitiveStyle {
    pub fn with_fill(c: Rgb565) -> Self {
        PrimitiveStyle { fill: Some(c), stroke: None }
    }
    pub fn with_stroke(c: Rgb565, w: u32) -> Self {
        PrimitiveStyle { fill: None, stroke: Some((c, w)) }
    }
}

/// A shape ready to draw.
pub struct Styled {
    path: Option<Path>,
    style: PrimitiveStyle,
    /// filled triangles are drawn with softened corners, about as big as the board draws them
    soft: bool,
}
impl Styled {
    pub fn draw(&self, t: &mut Strip) -> Result<(), core::convert::Infallible> {
        if let Some(p) = &self.path {
            if let Some(c) = self.style.fill {
                t.fill(p, c, Transform::identity());
                if self.soft {
                    t.stroke(p, c, 1.0);
                }
            }
            if let Some((c, w)) = self.style.stroke {
                t.stroke(p, c, w as f32);
            }
        }
        Ok(())
    }
}
fn build(f: impl FnOnce(&mut PathBuilder)) -> Option<Path> {
    let mut b = PathBuilder::new();
    f(&mut b);
    b.finish()
}
/// The middle of a pixel.
fn mid(p: Point) -> (f32, f32) {
    (p.x as f32 + 0.5, p.y as f32 + 0.5)
}

pub struct Circle(Point, u32);
impl Circle {
    pub fn with_center(c: Point, d: u32) -> Self {
        Circle(c, d)
    }
    pub fn into_styled(self, style: PrimitiveStyle) -> Styled {
        let (x, y) = mid(self.0);
        Styled { path: PathBuilder::from_circle(x, y, self.1 as f32 / 2.0), style, soft: false }
    }
}
pub struct Ellipse(Point, Size);
impl Ellipse {
    pub fn with_center(c: Point, s: Size) -> Self {
        Ellipse(c, s)
    }
    pub fn into_styled(self, style: PrimitiveStyle) -> Styled {
        let (x, y) = mid(self.0);
        let (w, h) = (self.1.width as f32, self.1.height as f32);
        Styled { path: tiny_skia::Rect::from_xywh(x - w / 2.0, y - h / 2.0, w, h).and_then(PathBuilder::from_oval), style, soft: false }
    }
}
#[derive(Clone, Copy)]
pub struct Rectangle {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
impl Rectangle {
    pub fn new(p: Point, s: Size) -> Self {
        Rectangle { x: p.x as f32, y: p.y as f32, w: s.width as f32, h: s.height as f32 }
    }
    pub fn with_center(c: Point, s: Size) -> Self {
        let (x, y) = mid(c);
        Rectangle { x: x - s.width as f32 / 2.0, y: y - s.height as f32 / 2.0, w: s.width as f32, h: s.height as f32 }
    }
    pub fn into_styled(self, style: PrimitiveStyle) -> Styled {
        Styled { path: tiny_skia::Rect::from_xywh(self.x, self.y, self.w, self.h).map(PathBuilder::from_rect), style, soft: false }
    }
}
pub struct RoundedRectangle(Rectangle, f32);
impl RoundedRectangle {
    pub fn with_equal_corners(r: Rectangle, c: Size) -> Self {
        RoundedRectangle(r, c.width as f32)
    }
    pub fn into_styled(self, style: PrimitiveStyle) -> Styled {
        let r = self.0;
        Styled { path: rounded(r.x, r.y, r.w, r.h, self.1), style, soft: false }
    }
}
/// A rectangle with round corners.
pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let c = r * 0.4477; // how far a corner's handles stand off it
    let (x1, y1) = (x + w, y + h);
    build(|b| {
        b.move_to(x + r, y);
        b.line_to(x1 - r, y);
        b.cubic_to(x1 - c, y, x1, y + c, x1, y + r);
        b.line_to(x1, y1 - r);
        b.cubic_to(x1, y1 - c, x1 - c, y1, x1 - r, y1);
        b.line_to(x + r, y1);
        b.cubic_to(x + c, y1, x, y1 - c, x, y1 - r);
        b.line_to(x, y + r);
        b.cubic_to(x, y + c, x + c, y, x + r, y);
        b.close();
    })
}
pub struct Line(Point, Point);
impl Line {
    pub fn new(a: Point, b: Point) -> Self {
        Line(a, b)
    }
    pub fn into_styled(self, style: PrimitiveStyle) -> Styled {
        let (a, b) = (mid(self.0), mid(self.1));
        Styled { path: build(|p| { p.move_to(a.0, a.1); p.line_to(b.0, b.1); }), style, soft: false }
    }
}
pub struct Triangle([Point; 3]);
impl Triangle {
    pub fn new(a: Point, b: Point, c: Point) -> Self {
        Triangle([a, b, c])
    }
    pub fn into_styled(self, style: PrimitiveStyle) -> Styled {
        let [a, b, c] = self.0.map(mid);
        Styled { path: build(|p| { p.move_to(a.0, a.1); p.line_to(b.0, b.1); p.line_to(c.0, c.1); p.close(); }), style, soft: true }
    }
}
pub struct Arc(Point, u32, Angle, Angle);
impl Arc {
    pub fn with_center(c: Point, d: u32, start: Angle, sweep: Angle) -> Self {
        Arc(c, d, start, sweep)
    }
    pub fn into_styled(self, style: PrimitiveStyle) -> Styled {
        let (x, y) = mid(self.0);
        Styled { path: arc(x, y, self.1 as f32 / 2.0, self.2.to_degrees(), self.3.to_degrees()), style, soft: false }
    }
}
/// Part of a circle, clockwise from `start` degrees (0 = three o'clock).
fn arc(x: f32, y: f32, r: f32, start: f32, sweep: f32) -> Option<Path> {
    let n = (sweep.abs() / 2.0).ceil().max(1.0) as i32;
    build(|p| {
        for i in 0..=n {
            let (s, c) = (start + sweep * i as f32 / n as f32).to_radians().sin_cos();
            if i == 0 { p.move_to(x + r * c, y + r * s) } else { p.line_to(x + r * c, y + r * s) }
        }
    })
}

pub fn mix(a: Rgb565, b: Rgb565, k: f32) -> Rgb565 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k + 0.5) as u8;
    Rgb565::new(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// A 270-degree ring with a gap at the bottom, filled clockwise to `v` (0..1), with round ends.
pub fn ring_gauge(t: &mut Strip, cx: i32, cy: i32, v: f32, col: Rgb565, _: impl Fn(i32, i32) -> bool) {
    let (x, y) = (cx as f32, cy as f32);
    for (sweep, c) in [(270.0, FAINT), (270.0 * v, col)] {
        if sweep > 0.0 {
            if let Some(p) = arc(x, y, RING_R as f32, 135.0, sweep) {
                t.stroke(&p, c, RING_T);
            }
        }
    }
    let _ = BG;
}

// ------------------------------------------------------------------ text ---

/// One of the bot's text styles: how tall its capitals are, its weight, and where the baseline sits
/// below the point it's centred on (all as the board's own fonts have them).
pub struct FontRenderer {
    cap: f32,
    bold: bool,
    base: f32,
}
pub const TITLE: FontRenderer = FontRenderer { cap: 25.0, bold: true, base: 9.0 };
pub const BIG: FontRenderer = FontRenderer { cap: 58.0, bold: true, base: 29.0 };
pub const BIG_TALL: i32 = 58;
pub const LABEL: FontRenderer = FontRenderer { cap: 20.0, bold: true, base: 8.0 };
pub const BODY: FontRenderer = FontRenderer { cap: 20.0, bold: false, base: 8.0 };
pub const SMALL: FontRenderer = FontRenderer { cap: 14.0, bold: false, base: 5.0 };

struct Face {
    face: ttf_parser::Face<'static>,
    /// one of its units as a share of the font size
    em: f32,
}
fn face(data: &'static [u8], i: u32) -> Option<Face> {
    let face = ttf_parser::Face::parse(data, i).ok()?;
    let em = 1.0 / face.units_per_em() as f32;
    Some(Face { face, em })
}
/// Inter, which comes with it.
fn own(bold: bool) -> &'static Face {
    static F: OnceLock<[Face; 2]> = OnceLock::new();
    &F.get_or_init(|| {
        [&include_bytes!("../fonts/Inter-Regular.ttf")[..], &include_bytes!("../fonts/Inter-SemiBold.ttf")[..]].map(|d| face(d, 0).expect("the built-in font"))
    })[bold as usize]
}
/// This PC's own fonts, for what Inter doesn't have (Japanese, Chinese, Korean, symbols...). Each is
/// opened the first time something needs it, and stays open. They're big (some 10 to 20 MB), so they're mapped rather than
/// read: only the parts that are used take up memory, and every Companion shares them.
fn system(n: usize) -> Option<&'static Face> {
    const N: usize = 9;
    const FILES: [(&str, u32); N] = [
        ("C:\\Windows\\Fonts\\segoeui.ttf", 0),
        ("C:\\Windows\\Fonts\\YuGothB.ttc", 0),
        ("C:\\Windows\\Fonts\\meiryo.ttc", 0),
        ("C:\\Windows\\Fonts\\msgothic.ttc", 0),
        ("C:\\Windows\\Fonts\\msyh.ttc", 0),
        ("C:\\Windows\\Fonts\\malgun.ttf", 0),
        ("C:\\Windows\\Fonts\\seguisym.ttf", 0),
        ("/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc", 0),
        ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 0),
    ];
    static F: [OnceLock<Option<Face>>; N] = [const { OnceLock::new() }; N];
    let (path, i) = *FILES.get(n)?;
    F[n].get_or_init(|| open(path).and_then(|d| face(d, i))).as_ref().or_else(|| system(n + 1))
}

fn open(path: &str) -> Option<&'static [u8]> {
    let f = std::fs::File::open(path).ok()?;
    // SAFETY: Windows' own fonts aren't written to while they're in use, and this is never unmapped
    let m = unsafe { memmap2::Mmap::map(&f) }.ok()?;
    Some(&Box::leak(Box::new(m))[..])
}

/// A letter: its outline (in font sizes, y down) and how far it moves the next one along.
#[derive(Clone)]
struct Glyph {
    path: Option<std::rc::Rc<Path>>,
    adv: f32,
}
struct Outline<'a>(&'a mut PathBuilder, f32);
impl ttf_parser::OutlineBuilder for Outline<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x * self.1, -y * self.1)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x * self.1, -y * self.1)
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to(a * self.1, -b * self.1, x * self.1, -y * self.1)
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.cubic_to(a * self.1, -b * self.1, c * self.1, -d * self.1, x * self.1, -y * self.1)
    }
    fn close(&mut self) {
        self.0.close()
    }
}
fn glyph(bold: bool, c: char) -> Option<Glyph> {
    thread_local!(static G: RefCell<HashMap<(bool, char), Option<Glyph>>> = RefCell::default());
    G.with(|g| {
        g.borrow_mut()
            .entry((bold, c))
            .or_insert_with(|| {
                let find = |f: &'static Face| f.face.glyph_index(c).map(|i| (f, i));
                let (f, id) = find(own(bold)).or_else(|| {
                    let mut n = 0;
                    loop {
                        let f = system(n)?;
                        if let Some(x) = find(f) {
                            break Some(x);
                        }
                        n += 1;
                    }
                })?;
                let mut b = PathBuilder::new();
                let _ = f.face.outline_glyph(id, &mut Outline(&mut b, f.em));
                Some(Glyph { path: b.finish().map(std::rc::Rc::new), adv: f.face.glyph_hor_advance(id).unwrap_or(0) as f32 * f.em })
            })
            .clone()
    })
}
/// Characters to keep as they are beyond the usual Latin ones: here, all that some font can draw.
pub fn is_cjk(c: char) -> bool {
    glyph(false, c).is_some()
}
fn known(bold: bool, c: char) -> Glyph {
    glyph(bold, c).or_else(|| glyph(bold, '?')).unwrap_or(Glyph { path: None, adv: 0.5 })
}
/// Capitals are this much of Inter's font size.
const CAP: f32 = 1490.0 / 2048.0;

/// How wide `s` is at font size `size`.
pub fn measure(s: &str, bold: bool, size: f32) -> f32 {
    s.chars().map(|c| known(bold, c).adv).sum::<f32>() * size
}
/// One letter as an outline in font sizes, y down, and how far on the next one is.
pub fn letter(bold: bool, c: char) -> (Option<std::rc::Rc<Path>>, f32) {
    let g = known(bold, c);
    (g.path, g.adv)
}
/// A star for the Main Companion, with its middle at (x, y).
pub fn star(pm: &mut PixmapMut, x: f32, y: f32, r: f32, p: &Paint) {
    let path = build(|b| {
        for i in 0..10 {
            let (sn, cs) = (i as f32 * std::f32::consts::PI / 5.0).sin_cos();
            let r = if i % 2 == 0 { r } else { r * 0.42 };
            let (x, y) = (x + sn * r, y - cs * r);
            if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        }
        b.close();
    });
    if let Some(path) = path {
        pm.fill_path(&path, p, FillRule::Winding, Transform::identity(), None);
    }
}
/// Draw `s` with its baseline starting at (x, y), in real pixels.
pub fn words(pm: &mut PixmapMut, s: &str, bold: bool, size: f32, mut x: f32, y: f32, p: &Paint) {
    for c in s.chars() {
        let g = known(bold, c);
        if let Some(path) = &g.path {
            pm.fill_path(path, p, FillRule::Winding, Transform::from_row(size, 0.0, 0.0, size, x, y), None);
        }
        x += g.adv * size;
    }
}
pub fn text(t: &mut Strip, f: &FontRenderer, s: &str, x: i32, y: i32, h: HorizontalAlignment, col: Rgb565) {
    let s = font_safe(s);
    let size = f.cap / CAP;
    let w = measure(&s, f.bold, size);
    let mut x = x as f32 - match h {
        HorizontalAlignment::Left => 0.0,
        HorizontalAlignment::Center => w / 2.0,
        HorizontalAlignment::Right => w,
    };
    for c in s.chars() {
        let g = known(f.bold, c);
        if let Some(p) = &g.path {
            t.fill(p, col, Transform::from_row(size, 0.0, 0.0, size, x, y as f32 + f.base));
        }
        x += g.adv * size;
    }
}
pub fn width(f: &FontRenderer, s: &str) -> i32 {
    measure(&font_safe(s), f.bold, f.cap / CAP).ceil() as i32
}
