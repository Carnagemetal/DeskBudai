//! The speech bubbles beside the desktop DeskBudai: your question in one, its answer in the other,
//! with a tail pointing at whoever said it. They have a window of their own, so the face stays in
//! view while it talks. This works out what they look like and where they go.

use crate::engine::Talk;
use crate::gfx::{measure, rounded, words};
use crate::skin::{R, SHADOW, shade};
use tiny_skia::{FillRule, Mask, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// Which side of the bot the bubbles are on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Above,
    Below,
    Left,
    Right,
}

// all in ordinary (100%) pixels
pub const FONT: f32 = 15.0;
pub const LINE: f32 = 21.0;
const PAD_X: f32 = 15.0;
const PAD_Y: f32 = 11.0;
const TEXT_W: f32 = 300.0;
const ROUND: f32 = 17.0;
const TAIL: f32 = 11.0;
const GAP: f32 = 8.0;
/// The answer is this many lines tall at most; the rest is a turn of the mouse wheel away.
const MOST: usize = 15;
const YOURS: usize = 4;

pub struct Bubble {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
    /// lines of the answer above the first one showing, and how many it can go to
    pub scroll: usize,
    pub most: usize,
    /// links in it, and where they are
    pub links: Vec<(R, String)>,
}

/// The answer without its markdown marks, which mean nothing in a bubble.
pub fn plain(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    for l in t.lines() {
        let l = l.trim_end();
        let s = l.trim_start();
        let (indent, s) = (&l[..l.len() - s.len()], s.trim_start_matches('#').trim_start_matches(|c| c == ' ' && s.starts_with('#')));
        if s.starts_with("```") {
            continue;
        }
        out.push_str(indent);
        match s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")) {
            Some(r) => {
                out.push_str("\u{2022} ");
                out.push_str(&r.replace("**", "").replace('`', ""));
            }
            None => out.push_str(&s.replace("**", "").replace('`', "")),
        }
        out.push('\n');
    }
    out.trim().to_string()
}

fn wide(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF)
}

/// Lines no wider than `max` at font size `size`.
pub fn wrap(t: &str, size: f32, max: f32) -> Vec<String> {
    let mut out = vec![];
    for para in t.split('\n') {
        // pieces a line may break between: words with the space after them, and single characters of
        // the languages written without spaces
        let mut bits: Vec<String> = vec![String::new()];
        for c in para.chars().filter(|c| !c.is_control()) {
            let last = bits.last_mut().unwrap();
            if last.ends_with(' ') && c != ' ' || wide(c) || last.chars().next_back().is_some_and(wide) {
                bits.push(c.to_string());
            } else {
                last.push(c);
            }
        }
        let mut line = String::new();
        let mut at = 0.0;
        for b in bits {
            let w = measure(b.trim_end(), false, size);
            if at + w > max && !line.is_empty() {
                out.push(std::mem::take(&mut line).trim_end().to_string());
                at = 0.0;
            }
            if w <= max {
                at += measure(&b, false, size);
                line.push_str(&b);
                continue;
            }
            // one long word (a web address): cut it where it has to be
            for c in b.chars() {
                let w = measure(c.encode_utf8(&mut [0; 4]), false, size);
                if at + w > max && !line.is_empty() {
                    out.push(std::mem::take(&mut line));
                    at = 0.0;
                }
                at += w;
                line.push(c);
            }
        }
        out.push(line.trim_end().to_string());
    }
    out
}

pub fn paint(r: u8, g: u8, b: u8, a: u8) -> Paint<'static> {
    let mut p = Paint { anti_alias: true, ..Default::default() };
    p.set_color_rgba8(r, g, b, a);
    p
}

/// The lines of a thought bubble: the step it's on, or when opened out, every step so far and what
/// the AI shares of its thinking.
pub fn thoughts(steps: &[String], thought: &str, open: bool, max: f32) -> Vec<String> {
    let last = steps.last().map_or("Thinking", |s| s.as_str());
    if !open {
        return wrap(&format!("{last}..."), FONT, max - 26.0);
    }
    let mut out = vec![];
    for (i, s) in steps.iter().enumerate() {
        let mark = if i + 1 < steps.len() { "\u{2713} " } else { "\u{2022} " };
        out.extend(wrap(&format!("{mark}{s}"), FONT, max));
    }
    if !thought.trim().is_empty() {
        out.push(String::new());
        out.extend(wrap(&plain(thought), FONT, max));
    }
    out
}

/// The bubbles' size before they're drawn, to work out where they'd go.
struct Plan {
    you: Vec<String>,
    text: Vec<String>,
    links: Vec<crate::links::Link>,
    shown: usize,
    you_w: f32,
    ans_w: f32,
    w: f32,
    h: f32,
}
fn plan(t: &Talk) -> Plan {
    let widest = |l: &[String]| l.iter().map(|l| measure(l, false, FONT)).fold(0.0, f32::max);
    let mut you = t.you.as_deref().map(|y| wrap(y.trim(), FONT, TEXT_W)).unwrap_or_default();
    if you.len() > YOURS {
        you.truncate(YOURS);
        you[YOURS - 1].push_str("...");
    }
    let mut links = vec![];
    let text = match &t.text {
        Some(a) => {
            let (a, l) = crate::links::find(&plain(a));
            links = l;
            wrap(&a, FONT, TEXT_W)
        }
        None => thoughts(&t.steps, &t.thought, t.open, TEXT_W),
    };
    let shown = text.len().min(MOST).max(1);
    let you_w = widest(&you) + 2.0 * PAD_X;
    let ans_w = widest(&text).max(34.0) + 2.0 * PAD_X + if t.text.is_none() { 26.0 } else { 0.0 };
    let you_h = if you.is_empty() { 0.0 } else { you.len() as f32 * LINE + 2.0 * PAD_Y + GAP };
    // your bubble stands a little to the right of the answer's left edge
    let w = ans_w.max(you_w + if you.is_empty() { 0.0 } else { 28.0 });
    Plan { shown, you_w, ans_w, w, h: you_h + shown as f32 * LINE + 2.0 * PAD_Y, you, text, links }
}

/// The bubbles' window size (real pixels), for a tail on the given side.
fn window(p: &Plan, side: Side, k: f32) -> (f32, f32) {
    let flat = matches!(side, Side::Left | Side::Right);
    (((p.w + 2.0 * SHADOW + if flat { TAIL } else { 0.0 }) * k).ceil(), ((p.h + 2.0 * SHADOW + if flat { 0.0 } else { TAIL }) * k).ceil())
}

/// Where the bubbles go: (x, y, side, how far along that side the tail is, in real pixels). `bot` is
/// the bot without its shadow and `area` the part of the screen to stay in: (left, top, right, bottom).
pub fn place(t: &Talk, k: f32, bot: (i32, i32, i32, i32), area: (i32, i32, i32, i32)) -> (i32, i32, Side, f32) {
    let p = plan(t);
    let gap = 9.0 * k;
    let pad = SHADOW * k; // its shadow may lie over the bot or off the screen
    let room = |s: Side| {
        let (w, h) = window(&p, s, k);
        match s {
            Side::Above => (bot.1 - area.1) as f32 >= h - 2.0 * pad + gap,
            Side::Below => (area.3 - bot.3) as f32 >= h - 2.0 * pad + gap,
            Side::Left => (bot.0 - area.0) as f32 >= w - 2.0 * pad + gap,
            Side::Right => (area.2 - bot.2) as f32 >= w - 2.0 * pad + gap,
        }
    };
    let side = [Side::Above, Side::Left, Side::Right, Side::Below].into_iter().find(|s| room(*s)).unwrap_or(Side::Above);
    let (w, h) = window(&p, side, k);
    let (cx, cy) = ((bot.0 + bot.2) as f32 / 2.0, (bot.1 + bot.3) as f32 / 2.0);
    let fit = |v: f32, lo: i32, hi: i32, len: f32| v.min(hi as f32 + pad - len).max(lo as f32 - pad);
    let (x, y) = match side {
        Side::Above => (fit(cx - w / 2.0, area.0, area.2, w), bot.1 as f32 - gap - h + pad),
        Side::Below => (fit(cx - w / 2.0, area.0, area.2, w), bot.3 as f32 + gap - pad),
        Side::Left => (bot.0 as f32 - gap - w + pad, fit(cy - h / 2.0, area.1, area.3, h)),
        Side::Right => (bot.2 as f32 + gap - pad, fit(cy - h / 2.0, area.1, area.3, h)),
    };
    let y = if side == Side::Above { y.max(area.1 as f32 - pad) } else { y };
    let tail = if matches!(side, Side::Above | Side::Below) { cx - x } else { cy - y };
    (x.round() as i32, y.round() as i32, side, tail)
}

/// A small arrow: pointing down when what it's for is folded up, up when it's open.
pub fn arrow(pm: &mut Pixmap, x: f32, y: f32, k: f32, open: bool) {
    let mut b = PathBuilder::new();
    let d = if open { -2.5 } else { 2.5 } * k;
    b.move_to(x - 5.0 * k, y - d);
    b.line_to(x, y + d);
    b.line_to(x + 5.0 * k, y - d);
    if let Some(p) = b.finish() {
        let s = Stroke { width: 1.8 * k, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
        pm.stroke_path(&p, &paint(150, 154, 168, 255), &s, Transform::identity(), None);
    }
}

/// Draw them. `tail` is where along the side the tail is; `beat` moves the dots while it thinks.
pub fn draw(t: &Talk, k: f32, side: Side, tail: f32, scroll: usize, beat: u64) -> Bubble {
    let p = plan(t);
    let (w, h) = window(&p, side, k);
    let empty = Bubble { w: 1, h: 1, px: vec![0], scroll: 0, most: 0, links: vec![] };
    let mut links = vec![];
    let Some(mut pm) = Pixmap::new(w as u32, h as u32) else { return empty };
    let most = p.text.len().saturating_sub(MOST);
    let scroll = scroll.min(most);
    let m = SHADOW * k;
    let (x0, y0) = (m + if side == Side::Right { TAIL * k } else { 0.0 }, m + if side == Side::Below { TAIL * k } else { 0.0 });
    // yours first, then the answer nearer the bot: the way a conversation reads
    let you_h = if p.you.is_empty() { 0.0 } else { (p.you.len() as f32 * LINE + 2.0 * PAD_Y) * k };
    let ans_h = (p.shown as f32 * LINE + 2.0 * PAD_Y) * k;
    let you = R { x: x0 + (p.w - p.you_w) * k, y: y0, w: p.you_w * k, h: you_h };
    let ans = R { x: x0, y: y0 + if you_h > 0.0 { you_h + GAP * k } else { 0.0 }, w: p.ans_w * k, h: ans_h };
    // the answer starts from the side the tail is on, so the tail always meets it
    let ans = R { x: if side == Side::Left { x0 + (p.w - p.ans_w) * k } else if matches!(side, Side::Above | Side::Below) { (tail - ans.w / 2.0).clamp(x0, x0 + (p.w - p.ans_w) * k) } else { x0 }, ..ans };
    let r = ROUND * k;
    let shapes: Vec<R> = [you, ans].into_iter().filter(|s| s.h > 0.0).collect();

    // a soft shadow under both
    let (pw, data) = (w as usize, pm.data_mut());
    for (i, px) in data.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % pw) as f32 + 0.5, (i / pw) as f32 + 0.5);
        let a = shapes.iter().map(|s| shade(|x, y| s.dist(r, x, y), x, y, k)).fold(0.0, f32::max);
        px[3] = (a * 255.0) as u8;
    }
    let id = Transform::identity();
    let line = Stroke { width: 1.0 * k, ..Default::default() };
    let edge = if t.problem { paint(214, 92, 74, 255) } else { paint(104, 108, 117, 255) };
    let body = paint(24, 26, 33, 255);
    let inset = 0.5 * k;
    let shape = |s: &R| rounded(s.x + inset, s.y + inset, s.w - 2.0 * inset, s.h - 2.0 * inset, r);

    if you_h > 0.0 {
        if let Some(b) = shape(&you) {
            pm.fill_path(&b, &paint(84, 58, 217, 255), FillRule::Winding, id, None);
        }
    }
    // the answer: a bubble and its tail with one line round the two
    let tail_path = {
        let mut b = PathBuilder::new();
        let half = 9.0 * k;
        let along = |v: f32, a: f32, len: f32| v.clamp(a + r + half * 0.4, (a + len - r - half * 0.4).max(a + r + half * 0.4));
        // sunk in a little, so there's no seam
        let s = 2.0 * k;
        match side {
            Side::Above | Side::Below => {
                let x = along(tail, ans.x, ans.w);
                let (y, d) = if side == Side::Above { (ans.y + ans.h - inset, 1.0) } else { (ans.y + inset, -1.0) };
                b.move_to(x - half, y - s * d);
                b.line_to(x - half, y);
                b.line_to(x - 1.5 * k, y + (TAIL - 2.0) * k * d);
                b.quad_to(x, y + TAIL * k * d, x + 1.5 * k, y + (TAIL - 2.0) * k * d);
                b.line_to(x + half, y);
                b.line_to(x + half, y - s * d);
            }
            Side::Left | Side::Right => {
                let y = along(tail, ans.y, ans.h);
                let (x, d) = if side == Side::Left { (ans.x + ans.w - inset, 1.0) } else { (ans.x + inset, -1.0) };
                b.move_to(x - s * d, y - half);
                b.line_to(x, y - half);
                b.line_to(x + (TAIL - 2.0) * k * d, y - 1.5 * k);
                b.quad_to(x + TAIL * k * d, y, x + (TAIL - 2.0) * k * d, y + 1.5 * k);
                b.line_to(x, y + half);
                b.line_to(x - s * d, y + half);
            }
        }
        b.close();
        b.finish()
    };
    if t.text.is_none() {
        // a thought: two or three little bubbles drift up from the bot instead of a tail
        let (cx, cy, dx, dy): (f32, f32, f32, f32) = match side {
            Side::Above => (tail.clamp(ans.x + r, ans.x + ans.w - r), ans.y + ans.h, 0.0, 1.0),
            Side::Below => (tail.clamp(ans.x + r, ans.x + ans.w - r), ans.y, 0.0, -1.0),
            Side::Left => (ans.x + ans.w, tail.clamp(ans.y + r, (ans.y + ans.h - r).max(ans.y + r)), 1.0, 0.0),
            Side::Right => (ans.x, tail.clamp(ans.y + r, (ans.y + ans.h - r).max(ans.y + r)), -1.0, 0.0),
        };
        for (i, (d, s)) in [(6.0, 5.2), (14.5, 3.2)].into_iter().enumerate() {
            let s = s + if beat % 3 == i as u64 { 0.7 } else { 0.0 };
            if let Some(c) = PathBuilder::from_circle(cx + (dx * d + dy.abs() * 5.0 * i as f32) * k, cy + (dy * d + dx.abs() * 5.0 * i as f32) * k, s * k) {
                pm.fill_path(&c, &body, FillRule::Winding, id, None);
                pm.stroke_path(&c, &edge, &line, id, None);
            }
        }
        if let Some(b) = shape(&ans) {
            pm.fill_path(&b, &body, FillRule::Winding, id, None);
            pm.stroke_path(&b, &edge, &line, id, None);
        }
    } else if let (Some(b), Some(tp)) = (shape(&ans), tail_path) {
        pm.fill_path(&b, &body, FillRule::Winding, id, None);
        pm.stroke_path(&b, &edge, &line, id, None);
        pm.stroke_path(&tp, &edge, &Stroke { width: 2.0 * k, ..Default::default() }, id, None);
        pm.fill_path(&tp, &body, FillRule::Winding, id, None);
        // the bubble again without its edge, over the tail's root
        if let Some(b) = rounded(ans.x + 1.0 * k, ans.y + 1.0 * k, ans.w - 2.0 * k, ans.h - 2.0 * k, r - 1.0 * k) {
            pm.fill_path(&b, &body, FillRule::Winding, id, None);
        }
    }

    let base = (LINE + FONT * 0.72) / 2.0 * k;
    for (i, l) in p.you.iter().enumerate() {
        words(&mut pm.as_mut(), l, false, FONT * k, you.x + PAD_X * k, you.y + (PAD_Y + i as f32 * LINE) * k + base, &paint(255, 255, 255, 255));
    }
    if t.text.is_none() {
        // an arrow says there's more to see; the bubbles of thought take turns
        arrow(&mut pm, ans.x + ans.w - PAD_X * k - 4.0 * k, ans.y + (PAD_Y + LINE / 2.0) * k, k, t.open);
    }
    for (i, l) in p.text.iter().skip(scroll).take(p.shown).enumerate() {
        let ink = if t.text.is_none() { paint(196, 199, 212, 255) } else { paint(244, 245, 250, 255) };
        links.extend(crate::links::line(&mut pm, l, &p.links, (ans.x + PAD_X * k, ans.y + (PAD_Y + i as f32 * LINE) * k + base), k, &ink, LINE * k));
    }
    if most > 0 {
        // how far down it is
        let (th, n) = (ans.h - 24.0 * k, p.text.len() as f32);
        let (bh, by) = (th * MOST as f32 / n, th * scroll as f32 / n);
        if let Some(b) = rounded(ans.x + ans.w - 8.0 * k, ans.y + 12.0 * k + by, 3.0 * k, bh, 1.5 * k) {
            pm.fill_path(&b, &paint(130, 134, 146, 255), FillRule::Winding, id, None::<&Mask>);
        }
    }
    let px = pm.data().chunks_exact(4).map(|c| (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).collect();
    Bubble { w: w as usize, h: h as usize, px, scroll, most, links }
}
