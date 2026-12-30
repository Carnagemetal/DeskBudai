//! How shapes and text get onto the bot's screen: the strip of rows being drawn, the fonts, and the
//! ring gauge. The pages (ui.rs) draw only through this, so the desktop DeskBudai can put a sharper
//! version of the same things in its place (desktop/src/gfx.rs) and share the pages themselves.

use core::convert::Infallible;

pub use embedded_graphics::{
    geometry::Angle,
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Arc, Circle, Ellipse, Line, PrimitiveStyle, Rectangle, RoundedRectangle, Triangle},
};
use u8g2_fonts::{fonts, types::{FontColor, VerticalPosition}};
pub use u8g2_fonts::{FontRenderer, types::HorizontalAlignment};

use crate::ui::{BG, FAINT, RING_R, RING_T, font_safe};

pub const W: i32 = 480;
pub const H: i32 = 480;
/// Rows drawn and sent at a time.
pub const ROWS: usize = 16;

pub const TITLE: FontRenderer = FontRenderer::new::<fonts::u8g2_font_fub25_tf>();
/// Big figures only: 0-9 and a minus.
pub const BIG: FontRenderer = FontRenderer::new::<fonts::u8g2_font_fub49_tn>();
/// How tall they are.
pub const BIG_TALL: i32 = 49;
pub const LABEL: FontRenderer = FontRenderer::new::<fonts::u8g2_font_fub20_tf>();
pub const BODY: FontRenderer = FontRenderer::new::<fonts::u8g2_font_fur20_tf>();
pub const SMALL: FontRenderer = FontRenderer::new::<fonts::u8g2_font_fur14_tf>();
/// Japanese, bold (kana and about 7,000 kanji, 16 px), drawn in place of the other fonts for Japanese,
/// Chinese and full-width characters, which those fonts don't have.
pub const JP: FontRenderer = FontRenderer::new::<fonts::u8g2_font_b16_b_t_japanese3>();

/// Characters drawn with the Japanese font.
pub fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3000..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF)
}

/// Text in runs of the same font: (is it Japanese?, the run).
pub fn runs(s: &str) -> impl Iterator<Item = (bool, &str)> {
    let mut rest = s;
    core::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let cjk = is_cjk(first);
        let end = rest.char_indices().find(|&(_, c)| is_cjk(c) != cjk).map(|(i, _)| i).unwrap_or(rest.len());
        let (run, r) = rest.split_at(end);
        rest = r;
        Some((cjk, run))
    })
}

/// How a font's text sits, measured on a capital H when drawn centred on y = 0: where its baseline
/// falls, and how big the Japanese font is drawn next to it (num / den: the 16 px Japanese font
/// grows to match bigger text).
pub fn metrics(f: &FontRenderer) -> (i32, i32, i32) {
    let bb = f.get_rendered_dimensions("H", Point::zero(), VerticalPosition::Center).ok().and_then(|d| d.bounding_box);
    let (base, cap) = bb.map(|b| (b.top_left.y + b.size.height as i32, b.size.height as i32)).unwrap_or((5, 11));
    let (num, den) = if cap < 13 { (1, 1) } else { (3, 2) };
    (base, num, den)
}

/// Width of one character in the Japanese font, or None if it doesn't have it.
pub fn jp_width(c: char) -> Option<i32> {
    let mut b = [0u8; 4];
    JP.get_rendered_dimensions(&*c.encode_utf8(&mut b), Point::zero(), VerticalPosition::Baseline).ok().map(|d| d.advance.x)
}

/// Draws into a strip scaled up by num / den around (ox, oy), so a small font can match bigger text.
pub struct Scaled<'s, 'b> {
    t: &'s mut Strip<'b>,
    ox: i32,
    oy: i32,
    num: i32,
    den: i32,
}
impl DrawTarget for Scaled<'_, '_> {
    type Color = Rgb565;
    type Error = Infallible;
    fn draw_iter<I: IntoIterator<Item = Pixel<Rgb565>>>(&mut self, pixels: I) -> Result<(), Infallible> {
        let (n, d) = (self.num, self.den);
        for Pixel(p, c) in pixels {
            let (rx, ry) = (p.x - self.ox, p.y - self.oy);
            let (x0, x1) = ((rx * n).div_euclid(d), ((rx + 1) * n).div_euclid(d));
            let (y0, y1) = ((ry * n).div_euclid(d), ((ry + 1) * n).div_euclid(d));
            for y in y0..y1 {
                for x in x0..x1 {
                    self.t.put(self.ox + x, self.oy + y, c);
                }
            }
        }
        Ok(())
    }
}
impl OriginDimensions for Scaled<'_, '_> {
    fn size(&self) -> Size {
        Size::new(W as u32, H as u32)
    }
}

pub fn text(t: &mut Strip, f: &FontRenderer, s: &str, x: i32, y: i32, h: HorizontalAlignment, col: Rgb565) {
    let safe;
    let s = if s.chars().all(|c| c <= '\u{ff}') {
        s
    } else {
        safe = font_safe(s);
        safe.as_str()
    };
    if !s.chars().any(is_cjk) {
        let _ = f.render_aligned(s, Point::new(x, y), VerticalPosition::Center, h, FontColor::Transparent(col), t);
        return;
    }
    // mixed text: each run in its own font, one after another from the left edge; Japanese sits on
    // the other font's baseline, scaled to match it
    let w = width(f, s);
    let (base, num, den) = metrics(f);
    let mut cx = match h {
        HorizontalAlignment::Left => x,
        HorizontalAlignment::Center => x - w / 2,
        HorizontalAlignment::Right => x - w,
    };
    for (cjk, run) in runs(s) {
        if !cjk {
            let _ = f.render_aligned(run, Point::new(cx, y), VerticalPosition::Center, HorizontalAlignment::Left, FontColor::Transparent(col), t);
            cx += width(f, run);
            continue;
        }
        for c in run.chars() {
            let mut b = [0u8; 4];
            let ch: &str = c.encode_utf8(&mut b);
            match jp_width(c) {
                Some(cw) => {
                    let mut sc = Scaled { t: &mut *t, ox: cx, oy: y + base, num, den };
                    let _ = JP.render_aligned(ch, Point::new(cx, y + base), VerticalPosition::Baseline, HorizontalAlignment::Left, FontColor::Transparent(col), &mut sc);
                    cx += cw * num / den;
                }
                None => {
                    let _ = f.render_aligned("?", Point::new(cx, y), VerticalPosition::Center, HorizontalAlignment::Left, FontColor::Transparent(col), t);
                    cx += width(f, "?");
                }
            }
        }
    }
}

pub fn width(f: &FontRenderer, s: &str) -> i32 {
    // measured as `text` draws it, with characters the fonts don't have (curly quotes) replaced
    if s.chars().any(|c| c > '\u{ff}') {
        let safe = font_safe(s);
        if safe != s {
            return width(f, &safe);
        }
    }
    if s.chars().any(is_cjk) {
        let (_, num, den) = metrics(f);
        return runs(s).map(|(cjk, run)| if cjk { run.chars().map(|c| jp_width(c).map(|w| w * num / den).unwrap_or_else(|| width(f, "?"))).sum() } else { width(f, run) }).sum();
    }
    match f.get_rendered_dimensions(s, Point::zero(), VerticalPosition::Baseline) {
        Ok(d) => d.advance.x,
        Err(_) => s.len() as i32 * 14,
    }
}

/// Words drawn beforehand, a bit a pixel, `w` by `h` (Message Animations).
pub fn mask(w: i32, h: i32, draw: impl Fn(&mut Strip)) -> crate::face::postpen::Words {
    let mut m = crate::face::postpen::Words::new(w as usize, h as usize, 1);
    let mut buf = alloc::vec![0u8; W as usize * 2 * ROWS];
    for y0 in (0..h).step_by(ROWS) {
        buf.fill(0);
        draw(&mut Strip::new(&mut buf, y0));
        for (i, _) in buf.chunks_exact(2).enumerate().filter(|p| p.1[0] & 0x80 != 0) {
            m.set(i % W as usize, y0 as usize + i / W as usize);
        }
    }
    m
}

/// A 480 x 16 slice of the screen that embedded-graphics can draw into.
pub struct Strip<'a> {
    buf: &'a mut [u8],
    y0: i32,
    /// sideways shift for the page slide
    pub dx: i32,
}

impl<'a> Strip<'a> {
    pub fn new(buf: &'a mut [u8], y0: i32) -> Self {
        Strip { buf, y0, dx: 0 }
    }

    /// Any of these rows (up to `y1`) are in this strip: a shape that isn't needn't be worked out.
    pub fn holds(&self, y0: i32, y1: i32) -> bool {
        y1 > self.y0 && y0 < self.y0 + ROWS as i32
    }

    /// A picture (RGB565, as the screen takes it) with its top left corner at (x, y): the rows this
    /// strip holds are copied straight in.
    pub fn art(&mut self, x: i32, y0: i32, w: i32, h: i32, px: &[u8]) {
        let x0 = x + self.dx;
        for y in y0.max(self.y0)..(y0 + h).min(self.y0 + ROWS as i32) {
            let src = ((y - y0) * w * 2) as usize;
            let xa = x0.max(0);
            let xb = (x0 + w).min(W);
            if xa >= xb {
                continue;
            }
            let dst = (y - self.y0) as usize * W as usize * 2 + xa as usize * 2;
            let from = src + ((xa - x0) * 2) as usize;
            let n = ((xb - xa) * 2) as usize;
            self.buf[dst..dst + n].copy_from_slice(&px[from..from + n]);
        }
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Rgb565) {
        let x = x + self.dx;
        let yy = y - self.y0;
        if (0..W).contains(&x) && (0..ROWS as i32).contains(&yy) {
            let v = c.into_storage();
            let i = (yy as usize * W as usize + x as usize) * 2;
            self.buf[i] = (v >> 8) as u8;
            self.buf[i + 1] = v as u8;
        }
    }
}

impl DrawTarget for Strip<'_> {
    type Color = Rgb565;
    type Error = Infallible;
    fn draw_iter<I: IntoIterator<Item = Pixel<Rgb565>>>(&mut self, pixels: I) -> Result<(), Infallible> {
        for Pixel(p, c) in pixels {
            self.put(p.x, p.y, c);
        }
        Ok(())
    }
    fn fill_solid(&mut self, area: &Rectangle, c: Rgb565) -> Result<(), Infallible> {
        let ya = area.top_left.y.max(self.y0);
        let yb = (area.top_left.y + area.size.height as i32).min(self.y0 + ROWS as i32);
        let xa = (area.top_left.x + self.dx).max(0);
        let xb = (area.top_left.x + self.dx + area.size.width as i32).min(W);
        let v = c.into_storage().to_be_bytes();
        for y in ya..yb {
            let row = (y - self.y0) as usize * W as usize * 2;
            for x in xa..xb {
                let i = row + x as usize * 2;
                self.buf[i] = v[0];
                self.buf[i + 1] = v[1];
            }
        }
        Ok(())
    }
}

impl OriginDimensions for Strip<'_> {
    fn size(&self) -> Size {
        Size::new(W as u32, H as u32)
    }
}

/// A thin line round the screen's edge, straight into a strip of the picture: the middle of it is 3.5 pixels in, 2.5 wide.
pub fn draw_edge(buf: &mut [u8], y0: i32, col: Option<Rgb565>) {
    let Some(col) = col else { return };
    const IN: f32 = 3.5;
    const R: f32 = 72.0;
    const HALF: f32 = 1.25;
    // (its corners' middles are this far in from the screen's sides)
    const C: f32 = IN + R;
    let (cr, cg, cb) = (col.r() as u32, col.g() as u32, col.b() as u32);
    for (r, row) in buf.chunks_exact_mut(W as usize * 2).enumerate() {
        let y = y0 + r as i32;
        // the four quarters are the same, so only the top left one is worked out
        let up = y.min(H - 1 - y) as f32 + 0.5;
        let mut dot = |x: usize, k: f32| {
            if k <= 0.02 {
                return;
            }
            let k = (k.min(1.0) * 32.0) as u32;
            let v = ((cr * k / 32) << 11 | (cg * k / 32) << 5 | cb * k / 32) as u16;
            for x in [x, W as usize - 1 - x] {
                row[x * 2..x * 2 + 2].copy_from_slice(&v.to_be_bytes());
            }
        };
        if up >= C {
            (1..6).for_each(|x| dot(x, HALF + 0.5 - (x as f32 + 0.5 - IN).abs()));
            continue;
        }
        let dy = C - up;
        // (rows that the line isn't in at all: above it there's nothing, and further down only a few pixels of it)
        let far = (R + HALF + 1.0) * (R + HALF + 1.0) - dy * dy;
        if far <= 0.0 {
            continue;
        }
        let near = (R - HALF - 1.0) * (R - HALF - 1.0) - dy * dy;
        let from = (C - libm::sqrtf(far)).max(0.0) as usize;
        let to = if near > 0.0 { (C - libm::sqrtf(near)) as usize + 1 } else { C as usize };
        for x in from..=to.min(C as usize) {
            let dx = (C - (x as f32 + 0.5)).max(0.0);
            dot(x, HALF + 0.5 - (libm::sqrtf(dx * dx + dy * dy) - R).abs());
        }
        // straight across between the corners
        let k = HALF + 0.5 - (dy - R).abs();
        if k > 0.0 {
            (C as usize + 1..W as usize / 2).for_each(|x| dot(x, k));
        }
    }
}

pub fn mix(a: Rgb565, b: Rgb565, k: f32) -> Rgb565 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k + 0.5) as u8;
    Rgb565::new(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// A 270-degree ring with a gap at the bottom, filled clockwise to `v` (0..1), with smooth edges
/// and round ends. Drawn pixel by pixel over black.
pub fn ring_gauge(t: &mut Strip, cx: i32, cy: i32, v: f32, col: Rgb565, vis: impl Fn(i32, i32) -> bool) {
    const START: f32 = 135.0; // degrees, clockwise from 3 o'clock: bottom left
    const SWEEP: f32 = 270.0;
    let r = RING_R as f32;
    let half = RING_T / 2.0;
    let end = |deg: f32| {
        let a = deg.to_radians();
        (cx as f32 + r * libm::cosf(a), cy as f32 + r * libm::sinf(a))
    };
    let p0 = end(START);
    let p1 = end(START + SWEEP);
    let pv = end(START + SWEEP * v);
    // signed distance to an arc from START to START + span (degrees), with round caps
    let sdf = |px: f32, py: f32, d: f32, u: f32, span: f32, pe: (f32, f32)| {
        if u <= span {
            libm::fabsf(d - r) - half
        } else {
            let a = libm::sqrtf((px - p0.0) * (px - p0.0) + (py - p0.1) * (py - p0.1));
            let b = libm::sqrtf((px - pe.0) * (px - pe.0) + (py - pe.1) * (py - pe.1));
            a.min(b) - half
        }
    };
    let lo = (cy - RING_R - RING_T as i32).max(t.y0);
    let hi = (cy + RING_R + RING_T as i32).min(t.y0 + ROWS as i32 - 1);
    if lo > hi || !vis(lo, hi + 1) {
        return;
    }
    let inner2 = (r - half - 1.5) * (r - half - 1.5);
    let outer2 = (r + half + 1.5) * (r + half + 1.5);
    for y in lo..=hi {
        for x in (cx - RING_R - RING_T as i32)..=(cx + RING_R + RING_T as i32) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let (dx, dy) = (px - cx as f32, py - cy as f32);
            let d2 = dx * dx + dy * dy;
            if d2 < inner2 || d2 > outer2 {
                continue; // not on the ring: skip the costly maths
            }
            let d = libm::sqrtf(d2);
            let mut u = libm::atan2f(dy, dx).to_degrees() - START;
            while u < 0.0 {
                u += 360.0;
            }
            let track = (0.5 - sdf(px, py, d, u, SWEEP, p1)).clamp(0.0, 1.0);
            if track <= 0.0 {
                continue;
            }
            let mut c = mix(BG, FAINT, track);
            if v > 0.0 {
                let fill = (0.5 - sdf(px, py, d, u, SWEEP * v, pv)).clamp(0.0, 1.0);
                if fill > 0.0 {
                    c = mix(c, col, fill);
                }
            }
            t.put(x, y, c);
        }
    }
}

