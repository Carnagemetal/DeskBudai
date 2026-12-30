//! Stickies on the desktop: the lists and notes that are switched on for it in the app's Notes tab. This reads them
//! from the bridge's message, works out what each looks like and what's where in it, and where a new one goes. Their
//! windows are in sticky_win.rs.

use crate::bubble::{paint, wrap};
use crate::gfx::{measure, rounded, words};
use crate::json::Json;
use crate::net::mmss;
use crate::skin::R;
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Task {
    pub id: u64,
    pub text: String,
    pub done: bool,
    /// its deadline in words ("Due today 17:00"), and whether that's today or over
    pub due: String,
    pub soon: bool,
    /// its timer: when it ends (unix time), or the seconds left while it's paused
    pub ends: Option<i64>,
    pub left: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub id: u64,
    pub list: bool,
    pub name: String,
    pub colour: String,
    /// only its title shows
    pub small: bool,
    pub body: String,
    pub due: String,
    pub soon: bool,
    pub tasks: Vec<Task>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub dark: bool,
    pub items: Vec<Item>,
}

/// The bridge's message.
pub fn read(v: &Json) -> Board {
    let id = |v: &Json| v.num("id").filter(|n| *n >= 1.0).map(|n| n as u64);
    let text = |v: &Json, k: &str| v.str(k).unwrap_or("").to_string();
    let is = |v: &Json, k: &str| v.bool(k) == Some(true);
    let secs = |v: &Json, k: &str| v.num(k).map(|n| n as i64);
    let task = |t: &Json| Some(Task { id: id(t)?, text: text(t, "text"), done: is(t, "done"), due: text(t, "due"), soon: is(t, "soon"), ends: secs(t, "ends"), left: secs(t, "left") });
    let item = |i: &Json| {
        Some(Item { id: id(i)?, list: is(i, "list"), name: text(i, "name"), colour: text(i, "colour"), small: is(i, "small"), body: text(i, "body"), due: text(i, "due"), soon: is(i, "soon"), tasks: i.arr("tasks").iter().filter_map(task).collect() })
    };
    Board { dark: is(v, "dark"), items: v.arr("items").iter().filter_map(item).collect() }
}

impl Item {
    /// A timer is running on it where it can be seen, so it changes every second.
    pub fn ticking(&self) -> bool {
        !self.small && self.rows().0.iter().any(|t| t.ends.is_some())
    }
    /// The tasks there's room for, and how many more there are. What's done makes way for what isn't.
    fn rows(&self) -> (Vec<&Task>, usize) {
        let mut spare = self.tasks.len().saturating_sub(ROWS);
        let more = spare;
        let mut l: Vec<&Task> = self.tasks.iter().filter(|t| !t.done || { let keep = spare == 0; spare = spare.saturating_sub(1); keep }).collect();
        l.truncate(ROWS);
        (l, more)
    }
}

/// What a click does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Close,
    /// down to its title, or back
    Small(bool),
    /// this task, done or not
    Tick(u64, bool),
    /// anywhere else on it: what it's dragged by
    Body,
}
/// A click as a message for the bridge, which makes the change and sends them all again.
pub fn message(item: u64, h: Hit) -> Option<String> {
    let what = match h {
        Hit::Close => r#""do":"close""#.to_string(),
        Hit::Small(on) => format!(r#""do":"small","on":{on}"#),
        Hit::Tick(t, on) => format!(r#""do":"tick","task":{t},"done":{on}"#),
        Hit::Body => return None,
    };
    Some(format!(r#"{{"t":"desk_note","id":{item},{what}}}"#))
}

// ------------------------------------------------------------------ the picture ---
// All in ordinary (100%) pixels, as in the mock-up.

/// How many tasks it shows, and lines of a note or of one task.
pub const ROWS: usize = 10;
pub const LINES: usize = 12;
const TASK_LINES: usize = 3;
const WIDE: f32 = 320.0;
const NARROW: f32 = 250.0;
const PAD: f32 = 16.0;
const ROUND: f32 = 16.0;
const TITLE: f32 = 16.5;
const FONT: f32 = 15.0;
const LINE: f32 = 21.0;
const BOX: f32 = 24.0;
const PILL: f32 = 19.0;
/// The room for the shadow round it.
const SHADOW: f32 = 30.0;
/// Where its words begin, beside the boxes.
const TEXT_X: f32 = PAD + BOX + 10.0;

pub struct Picture {
    pub w: usize,
    pub h: usize,
    /// the shadow's room on each side: the sticky itself is inside it
    pub margin: usize,
    /// premultiplied BGRA
    pub px: Vec<u32>,
    hits: Vec<(R, Hit)>,
    body: R,
    round: f32,
}
impl Picture {
    pub fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        if self.body.dist(self.round, x, y) > 0.0 {
            return None; // its shadow
        }
        Some(self.hits.iter().find(|(r, _)| r.dist(0.0, x, y) <= 0.0).map_or(Hit::Body, |h| h.1))
    }
    /// The sticky without its shadow.
    pub fn size(&self) -> (i32, i32) {
        ((self.w - 2 * self.margin) as i32, (self.h - 2 * self.margin) as i32)
    }
}

type Rgb = (u8, u8, u8);
struct Look {
    card: Rgb,
    ink: Rgb,
    title: Rgb,
    /// a ticked box and how far the list is
    on: Rgb,
    tick: Rgb,
    timer: Rgb,
    due: Rgb,
}
fn look(colour: &str, dark: bool) -> Look {
    const INK: Rgb = (28, 26, 36);
    // the app's six (fresh.css), and brighter ones for the names on black
    let (c, bright) = match colour {
        "p" => ((207, 194, 255), (185, 163, 255)),
        "g" => ((181, 236, 208), (127, 224, 174)),
        "r" => ((255, 196, 211), (255, 157, 182)),
        "b" => ((191, 224, 255), (140, 200, 255)),
        "o" => ((255, 208, 166), (255, 181, 107)),
        _ => ((255, 224, 138), (255, 211, 92)),
    };
    if dark {
        Look { card: (24, 25, 30), ink: (244, 245, 250), title: bright, on: bright, tick: INK, timer: (106, 81, 224), due: (194, 58, 94) }
    } else {
        Look { card: c, ink: INK, title: INK, on: INK, tick: c, timer: INK, due: (138, 31, 60) }
    }
}

/// `t` cut to `max` wide, with dots if it was longer.
fn fit(t: &str, bold: bool, size: f32, max: f32) -> String {
    if measure(t, bold, size) <= max {
        return t.into();
    }
    let mut s: String = t.into();
    while s.pop().is_some() && measure(&s, bold, size) + measure("\u{2026}", bold, size) > max {}
    s.trim_end().to_string() + "\u{2026}"
}
/// At most `n` lines, with dots at the end if there was more.
fn some_lines(t: &str, max: f32, n: usize) -> Vec<String> {
    let mut l = wrap(t, FONT, max);
    if l.len() > n {
        l.truncate(n);
        l[n - 1] = fit(&format!("{}\u{2026}", l[n - 1]), false, FONT, max);
    }
    l
}

/// One thing to draw, in ordinary pixels from the sticky's own corner.
enum Bit {
    /// (words, size, bold, middle of the line, faded, struck through)
    Words { x: f32, y: f32, t: String, size: f32, bold: bool, c: Rgb, a: u8, struck: bool },
    Box { y: f32, on: bool },
    Pill { x: f32, y: f32, w: f32, t: String, c: Rgb, a: u8, ink: Rgb },
    /// how much of the list is done
    Bar { y: f32, done: f32 },
}

/// Where everything goes: (width, height, what's in it, what can be clicked).
fn lay(i: &Item, k: &Look, now: i64) -> (f32, f32, Vec<Bit>, Vec<(R, Hit)>) {
    let (rows, more) = i.rows();
    let timer = |t: &Task| t.ends.map(|e| (e - now).max(0)).or(t.left).map(|s| (s, t.ends.is_none()));
    let dated = !i.due.is_empty() || i.tasks.iter().any(|t| !t.due.is_empty() || t.ends.is_some() || t.left.is_some());
    // a short list or note is narrower. Made small it keeps its width, so its buttons stay where they were
    let long = if i.list { rows.iter().any(|t| measure(&t.text, false, FONT) > NARROW - TEXT_X - PAD) } else { i.body.lines().any(|l| measure(l, false, FONT) > NARROW - 2.0 * PAD) };
    let w = if dated || long || measure(&i.name, true, TITLE) > NARROW - 2.0 * PAD - 44.0 { WIDE } else { NARROW };
    let mut hits = vec![(R { x: w - 34.0, y: 8.0, w: 26.0, h: 28.0 }, Hit::Close), (R { x: w - 58.0, y: 8.0, w: 24.0, h: 28.0 }, Hit::Small(!i.small))];
    let name = if i.name.trim().is_empty() { "Untitled" } else { &i.name };
    let mut bits = vec![Bit::Words { x: PAD, y: 22.5, t: fit(name, true, TITLE, w - PAD - 64.0), size: TITLE, bold: true, c: k.title, a: 255, struck: false }];
    if i.small {
        return (w, 45.0, bits, hits);
    }
    let pill = |x: f32, y: f32, t: &str, c: Rgb, a: u8, ink: Rgb| Bit::Pill { x, y, w: measure(t, true, 11.5) + 16.0, t: t.into(), c, a, ink };
    let due = |x: f32, y: f32, t: &str, soon: bool| if soon { pill(x, y, t, k.due, 255, (255, 255, 255)) } else { pill(x, y, t, k.ink, 26, k.ink) };
    let mut y = 43.0;
    if !i.due.is_empty() {
        bits.push(due(PAD, 36.0, &i.due, i.soon));
        y = 65.0;
    }
    let faint = |y: f32, t: String| Bit::Words { x: PAD, y, t, size: FONT, bold: false, c: k.ink, a: 150, struck: false };
    if !i.list {
        let top = y - 6.0; // words sit closer to the title than a box does
        let l = some_lines(i.body.trim(), w - 2.0 * PAD, LINES);
        if i.body.trim().is_empty() {
            bits.push(faint(top + LINE / 2.0, "Nothing here yet".into()));
        }
        for (n, t) in l.iter().enumerate() {
            bits.push(Bit::Words { x: PAD, y: top + (n as f32 + 0.5) * LINE, t: t.clone(), size: FONT, bold: false, c: k.ink, a: 255, struck: false });
        }
        return (w, top + l.len().max(1) as f32 * LINE + 16.0, bits, hits);
    }
    if rows.is_empty() {
        bits.push(faint(y + 5.0, "Nothing here yet".into()));
        return (w, y + 5.0 + LINE / 2.0 + 16.0, bits, hits);
    }
    for t in &rows {
        bits.push(Bit::Box { y, on: t.done });
        // a little more than the box itself
        hits.push((R { x: PAD - 5.0, y: y - 5.0, w: BOX + 10.0, h: BOX + 10.0 }, Hit::Tick(t.id, !t.done)));
        let l = some_lines(&t.text, w - TEXT_X - PAD, TASK_LINES);
        for (n, s) in l.iter().enumerate() {
            bits.push(Bit::Words { x: TEXT_X, y: y + 10.0 + n as f32 * LINE, t: s.clone(), size: FONT, bold: false, c: k.ink, a: if t.done { 140 } else { 255 }, struck: t.done });
        }
        let mut end = y + (BOX).max(20.5 + (l.len() - 1) as f32 * LINE);
        // (ticked off, it has neither)
        let timer = timer(t).filter(|_| !t.done).map(|(s, paused)| format!("{} {}", if paused { "Paused" } else { "Timer" }, mmss(s as u32)));
        if !t.due.is_empty() || timer.is_some() {
            let top = end - 1.0;
            let mut x = TEXT_X;
            if !t.due.is_empty() {
                bits.push(due(x, top, &t.due, t.soon));
                x += measure(&t.due, true, 11.5) + 16.0 + 6.0;
            }
            end = top + PILL;
            if let Some(s) = timer {
                let wide = measure(&s, true, 11.5) + 16.0;
                let next = x + wide > w - PAD; // no room beside the deadline
                bits.push(pill(if next { TEXT_X } else { x }, if next { end + 4.0 } else { top }, &s, k.timer, 255, (255, 255, 255)));
                end += if next { PILL + 4.0 } else { 0.0 };
            }
        }
        y = end + 10.0;
    }
    if more > 0 {
        bits.push(Bit::Words { x: TEXT_X, y: y + 8.0, t: format!("and {more} more"), size: FONT, bold: false, c: k.ink, a: 150, struck: false });
        y += 26.0;
    }
    if !dated {
        return (w, y + 8.0, bits, hits);
    }
    y += 6.0;
    bits.push(Bit::Bar { y, done: i.tasks.iter().filter(|t| t.done).count() as f32 / i.tasks.len() as f32 });
    (w, y + 6.0 + 16.0, bits, hits)
}

/// Draw one, `k` real pixels to an ordinary one. `now` is the unix time, for its timers.
pub fn draw(i: &Item, dark: bool, k: f32, now: i64) -> Picture {
    let c = look(&i.colour, dark);
    let (w, h, bits, hits) = lay(i, &c, now);
    let margin = (SHADOW * k).round() as usize;
    let m = margin as f32;
    let body = R { x: m, y: m, w: (w * k).round(), h: (h * k).round() };
    let (pw, ph) = (body.w as usize + 2 * margin, body.h as usize + 2 * margin);
    let round = ROUND * k;
    let hits = hits.into_iter().map(|(r, h)| (R { x: m + r.x * k, y: m + r.y * k, w: r.w * k, h: r.h * k }, h)).collect();
    let mut out = Picture { w: pw, h: ph, margin, px: vec![0; pw * ph], hits, body, round };
    let Some(mut pm) = Pixmap::new(pw as u32, ph as u32) else { return out };
    // the shadow, darkest below
    let (reach, drop) = (26.0 * k, 8.0 * k);
    for (n, px) in pm.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((n % pw) as f32 + 0.5, (n / pw) as f32 + 0.5);
        if body.dist(round, x, y) > -1.0 {
            let d = (1.0 - (body.dist(round, x, y - drop) + 4.0 * k).max(0.0) / reach).clamp(0.0, 1.0);
            px[3] = (0.32 * d * d * 255.0) as u8;
        }
    }
    let id = Transform::identity();
    let ink = |c: Rgb, a: u8| paint(c.0, c.1, c.2, a);
    let fill = |pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, p: &Paint| {
        if let Some(b) = rounded(x, y, w, h, r) {
            pm.fill_path(&b, p, FillRule::Winding, id, None);
        }
    };
    let line = |pm: &mut Pixmap, pts: &[(f32, f32)], wide: f32, p: &Paint| {
        let mut b = PathBuilder::new();
        for (n, (x, y)) in pts.iter().enumerate() {
            let (x, y) = (m + x * k, m + y * k);
            if n == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        }
        if let Some(b) = b.finish() {
            pm.stroke_path(&b, p, &Stroke { width: wide * k, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, id, None);
        }
    };
    fill(&mut pm, body.x, body.y, body.w, body.h, round, &ink(c.card, 255));
    if dark {
        // a fine line, as round the companion
        if let Some(b) = rounded(body.x + 0.5 * k, body.y + 0.5 * k, body.w - k, body.h - k, round - 0.5 * k) {
            pm.stroke_path(&b, &paint(65, 66, 70, 255), &Stroke { width: k, ..Default::default() }, id, None);
        }
    }
    // small (or back to full size), and close
    let grey = ink(c.ink, 165);
    line(&mut pm, &[(w - 45.0, 22.5), (w - 38.5, 22.5)], 1.4, &grey);
    if i.small {
        line(&mut pm, &[(w - 41.75, 19.25), (w - 41.75, 25.75)], 1.4, &grey);
    }
    line(&mut pm, &[(w - 25.0, 19.5), (w - 19.0, 25.5)], 1.4, &grey);
    line(&mut pm, &[(w - 19.0, 19.5), (w - 25.0, 25.5)], 1.4, &grey);
    // letters sit this far below the middle of their line: half as tall as a capital
    let base = |size: f32| size * 0.364;
    for b in bits {
        match b {
            Bit::Words { x, y, t, size, bold, c: col, a, struck } => {
                let p = ink(col, a);
                words(&mut pm.as_mut(), &t, bold, size * k, m + x * k, m + (y + base(size)) * k, &p);
                if struck {
                    fill(&mut pm, m + x * k, m + (y + 0.4) * k, measure(&t, bold, size) * k, 1.2 * k, 0.0, &p);
                }
            }
            Bit::Box { y, on: true } => {
                fill(&mut pm, m + PAD * k, m + y * k, BOX * k, BOX * k, 7.0 * k, &ink(c.on, 255));
                line(&mut pm, &[(PAD + 8.0, y + 12.4), (PAD + 11.0, y + 15.2), (PAD + 16.2, y + 9.4)], 1.7, &ink(c.tick, 255));
            }
            Bit::Box { y, on: false } => {
                if let Some(b) = rounded(m + (PAD + 1.0) * k, m + (y + 1.0) * k, (BOX - 2.0) * k, (BOX - 2.0) * k, 6.0 * k) {
                    pm.stroke_path(&b, &ink(c.ink, if dark { 143 } else { 160 }), &Stroke { width: 2.0 * k, ..Default::default() }, id, None);
                }
            }
            Bit::Pill { x, y, w, t, c, a, ink: i } => {
                fill(&mut pm, m + x * k, m + y * k, w * k, PILL * k, PILL / 2.0 * k, &ink(c, a));
                words(&mut pm.as_mut(), &t, true, 11.5 * k, m + (x + 8.0) * k, m + (y + PILL / 2.0 + base(11.5)) * k, &ink(i, 255));
            }
            Bit::Bar { y, done } => {
                let all = w - 2.0 * PAD;
                fill(&mut pm, m + PAD * k, m + y * k, all * k, 6.0 * k, 3.0 * k, &ink(c.ink, 34));
                if done > 0.0 {
                    fill(&mut pm, m + PAD * k, m + y * k, (all * done).max(6.0) * k, 6.0 * k, 3.0 * k, &ink(c.on, 255));
                }
            }
        }
    }
    out.px = pm.data().chunks_exact(4).map(|c| (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).collect();
    out
}

// ------------------------------------------------------------------ places ---

/// (left, top, right, bottom), on the desktop.
pub type Area = (i32, i32, i32, i32);

/// Where one that belongs at `at` is shown: there, unless its title can't be reached any more (its screen has gone, or it
/// was dragged too far off the edge). `area` is the nearest screen's, `k` its scale.
pub fn home(at: (i32, i32), (w, h): (i32, i32), a: Area, k: f32) -> (i32, i32) {
    let hold = (90.0 * k) as i32;
    if at.0 >= a.0 - w + hold && at.0 <= a.2 - hold && at.1 >= a.1 && at.1 <= a.3 - (36.0 * k) as i32 {
        return at;
    }
    (at.0.min(a.2 - w).max(a.0), at.1.min(a.3 - h).max(a.1))
}

/// A place for a new one: down the right of the screen, then further left, clear of the others and of the companion (all of
/// them in `taken`). With no room left they overlap, each a little further on, but never over the companion, `taken[0]`.
pub fn fresh((w, h): (i32, i32), taken: &[Area], a: Area, k: f32) -> (i32, i32) {
    let px = |n: f32| (n * k).round().max(1.0) as i32;
    let (edge, gap, step) = (px(24.0), px(14.0), px(20.0) as usize);
    let clear = |x: i32, y: i32, l: &[Area]| l.iter().all(|t| x + w + gap <= t.0 || x >= t.2 + gap || y + h + gap <= t.1 || y >= t.3 + gap);
    let (left, top, right, bottom) = (a.0 + edge, a.1 + edge, (a.2 - edge - w).max(a.0), (a.3 - edge - h).max(a.1 + 1));
    let across = || (left.min(right)..=right).rev().step_by(step);
    for x in across() {
        if let Some(y) = (top.min(bottom)..=bottom).step_by(step).find(|y| clear(x, *y, taken)) {
            return (x, y);
        }
    }
    let n = taken.len() as i32;
    let bot = &taken[..taken.len().min(1)];
    let (x, y) = (left + n * px(28.0) % (right - left).max(1), top + n * px(28.0) % (bottom - top).max(1));
    if clear(x, y, bot) { (x, y) } else { (left.min(right), top.min(bottom)) }
}
