//! The window: a see-through, borderless one that stays on top and never takes the keyboard away
//! from the program you're working in (so a Copy or Paste button still acts on that program).

use crate::ask::Ask;
use crate::bar::{self, On, Pic};
use crate::bubble::{self, Side};
use crate::chat::{self, Chat, Zone, SIDE_W, View};
use crate::engine::{Engine, Talk};
use crate::prefs::{Prefs, SIZES};
use crate::face::shows::Window;
use crate::genie;
use crate::play::Tip;
use crate::pull::Pull;
use crate::skin::{Hit, Shape, Skin};
use crate::sticky_win::Stickies;
use crate::{Opts, audio, link, net, pics};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::atomic::Ordering::Relaxed;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, SetCapture, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

enum Ev {
    Down(i32, i32),
    Up,
    Move(i32, i32),
    Menu,
    Dpi(u32),
    Screens,
    Close,
    /// the bubbles: the mouse is over them, the wheel turned, clicked
    Read,
    Wheel(i32),
    Put(i32, i32),
    /// clicked while it was shaking or falling over
    Catch,
    /// the bar under a group: clicked, and the mouse over it. The button on a join
    Bar(i32, i32),
    BarMove(i32, i32),
    Unclip,
}

thread_local! {
    static EVS: RefCell<VecDeque<Ev>> = const { RefCell::new(VecDeque::new()) };
    static CURSOR: Cell<HCURSOR> = const { Cell::new(HCURSOR(std::ptr::null_mut())) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let push = |e| EVS.with(|q| q.borrow_mut().push_back(e));
    let (x, y) = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32);
    match msg {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => push(Ev::Down(x, y)),
        WM_LBUTTONUP => push(Ev::Up),
        WM_MOUSEMOVE => push(Ev::Move(x, y)),
        WM_RBUTTONUP => push(Ev::Menu),
        WM_MOUSEWHEEL => push(Ev::Wheel((wp.0 >> 16) as u16 as i16 as i32)),
        WM_DPICHANGED => push(Ev::Dpi((wp.0 & 0xFFFF) as u32)),
        WM_DISPLAYCHANGE => push(Ev::Screens),
        // (Windows asked to shut down, and then didn't: nothing is to close)
        WM_ENDSESSION if wp.0 == 0 => {}
        WM_CLOSE | WM_ENDSESSION => {
            link::why(if msg == WM_CLOSE { "its window was told to close" } else { "Windows is shutting down" });
            push(Ev::Close)
        }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            let c = CURSOR.with(|c| c.get());
            if !c.is_invalid() {
                unsafe { SetCursor(Some(c)) };
                return LRESULT(1);
            }
            return unsafe { DefWindowProcW(h, msg, wp, lp) };
        }
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

/// The speech bubbles' window.
extern "system" fn bubble_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let push = |e| EVS.with(|q| q.borrow_mut().push_back(e));
    match msg {
        WM_MOUSEMOVE => push(Ev::Read),
        WM_MOUSEWHEEL => push(Ev::Wheel((wp.0 >> 16) as u16 as i16 as i32)),
        WM_LBUTTONUP => push(Ev::Put((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

/// The window that stands in for the real one while it's shaken or falls over.
extern "system" fn stage_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => EVS.with(|q| q.borrow_mut().push_back(Ev::Catch)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

/// The small windows round a group: 1 is the bar under it, 2 the button on a join (3, the dashed outline, lets clicks through).
extern "system" fn extra_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let push = |e| EVS.with(|q| q.borrow_mut().push_back(e));
    let (x, y) = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32);
    let bar = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) } == 1;
    match msg {
        WM_LBUTTONDOWN => push(if bar { Ev::Bar(x, y) } else { Ev::Unclip }),
        WM_LBUTTONUP if bar => push(Ev::Up),
        WM_MOUSEMOVE if bar => push(Ev::BarMove(x, y)),
        WM_RBUTTONUP if bar => push(Ev::Menu),
        WM_SETCURSOR if bar => {
            unsafe { SetCursor(Some(CURSOR.with(|c| c.get()))) };
            return LRESULT(1);
        }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}
/// One of those windows.
struct Extra {
    h: HWND,
    sheet: Option<Sheet>,
    on: bool,
}
impl Extra {
    unsafe fn new(inst: HINSTANCE, what: isize) -> windows::core::Result<Extra> {
        let see_through = if what == 3 { WS_EX_TRANSPARENT } else { WINDOW_EX_STYLE(0) };
        unsafe {
            let h = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | see_through, w!("DeskBudaiExtra"), w!("DeskBudai"), WS_POPUP, 0, 0, 10, 10, None, None, Some(inst), None)?;
            SetWindowLongPtrW(h, GWLP_USERDATA, what);
            Ok(Extra { h, sheet: None, on: false })
        }
    }
    /// Show this picture at this place. `under`: just behind that window, else in front of the rest.
    fn show(&mut self, p: &Pic, (x, y): (i32, i32), under: Option<HWND>, top: bool) -> anyhow::Result<()> {
        if !self.sheet.as_ref().is_some_and(|s| (s.w, s.h) == (p.w, p.h)) {
            self.sheet = Some(Sheet::new(p.w, p.h)?);
        }
        if let Some(s) = &self.sheet {
            s.show_at(self.h, &p.px, Some(POINT { x, y }));
        }
        if !self.on {
            self.on = true;
            unsafe {
                let _ = SetWindowPos(self.h, Some(under.unwrap_or(if top { HWND_TOPMOST } else { HWND_NOTOPMOST })), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
            }
        }
        Ok(())
    }
    fn go(&self, x: i32, y: i32) {
        unsafe {
            let _ = SetWindowPos(self.h, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
    fn hide(&mut self) {
        if std::mem::take(&mut self.on) {
            self.sheet = None;
            unsafe {
                let _ = ShowWindow(self.h, SW_HIDE);
            }
        }
    }
}
/// The bar along the bottom of a group.
struct BarAt {
    win: Extra,
    /// how far out it is, from 0 to 1
    out: f32,
    /// what it was last drawn for, and where
    drawn: Option<(bar::Bar, f32, String, u8)>,
    at: (i32, i32),
    /// where the group was left, and since when it hasn't been moved by anything else
    left: i32,
    still: u64,
    /// the bridge was told that it's out
    told: bool,
}
/// A join that's pointed at.
struct Seam {
    /// the one that goes when it's clicked, and which way from the join
    id: String,
    towards: usize,
    at: (i32, i32),
    since: u64,
}
/// One that's held near a place beside others.
#[derive(Clone, PartialEq)]
struct Near {
    /// who it joins, and the column and row it gets
    id: String,
    cell: (i32, i32),
    /// those it would touch, and on which of their sides (added up: 1 left, 2 top, 4 right, 8 bottom)
    lit: Vec<(String, i32)>,
    /// where it lands on the desktop, and how wide it is there
    land: Option<((i32, i32), i32)>,
}

/// While it's shaken or tipped over, its picture is shown here, turned. The real window stays where it is
/// with nothing in it, so that it's always back in its place afterwards.
struct Stage {
    h: HWND,
    sheet: Option<Sheet>,
    px: Vec<u32>,
    on: bool,
}
impl Stage {
    fn show(&mut self, px: &[u32], (w, h, margin): (usize, usize, usize), home: RECT, tip: Tip, top: bool) -> anyhow::Result<()> {
        // big enough for it at any angle
        let side = ((w.max(h) as f32 * 1.42) as usize + 4) & !1;
        if !self.sheet.as_ref().is_some_and(|s| s.w == side) {
            self.sheet = Some(Sheet::new(side, side)?);
        }
        let Some(sheet) = &self.sheet else { return Ok(()) };
        let wide = (w - 2 * margin) as f32;
        let x = (home.left + home.right) as f32 / 2.0 + tip.x * wide - side as f32 / 2.0;
        let y = (home.top + home.bottom) as f32 / 2.0 + tip.y * wide - side as f32 / 2.0;
        // whole pixels move the window, the rest is in the picture
        crate::skin::turned(px, w, h, tip.turn, (x - x.floor(), y - y.floor()), side, &mut self.px);
        sheet.show_at(self.h, &self.px, Some(POINT { x: x.floor() as i32, y: y.floor() as i32 }));
        self.come(top);
        Ok(())
    }
    /// On its way into the tray, or out of it.
    fn pour(&mut self, g: &Genie) -> anyhow::Result<()> {
        self.tray(g, if g.p > 0.0 { Window::Pour(g.p) } else { crate::face::shows::wobble(g.landed.map_or(0.0, |t| g.was.saturating_sub(t) as f32 / 1000.0), (0.035, 0.035), 2.6) })?;
        Ok(())
    }
    /// The same, doing what a show says. True once it has gone.
    fn tray(&mut self, g: &Genie, does: Window) -> anyhow::Result<bool> {
        let (x, y, w, h) = g.path.area();
        if !self.sheet.as_ref().is_some_and(|s| (s.w, s.h) == (w, h)) {
            self.sheet = Some(Sheet::new(w, h)?);
        }
        let gone = g.path.show(&g.px, g.w, g.h, does, &mut self.px);
        if let Some(s) = &self.sheet {
            s.show_at(self.h, &self.px, Some(POINT { x, y }));
        }
        self.come(true); // over the taskbar
        Ok(gone)
    }
    /// Between the small one and the box, at time `now`. `real`: what it's turning into, as it looks now. Returns whether
    /// it's there.
    fn spring(&mut self, s: &Spring, now: u64, real: Option<(&[u32], usize, usize)>, top: bool) -> anyhow::Result<bool> {
        use crate::spring::{BAR_DOWN, LID, blend, draw, eyes};
        let t = s.t(now);
        let whole = s.length();
        if let Some((p, from)) = &s.pour {
            let (x, y, w, h) = p.canvas();
            if !self.sheet.as_ref().is_some_and(|s| (s.w, s.h) == (w, h)) {
                self.sheet = Some(Sheet::new(w, h)?);
            }
            p.draw(t, s.mv.opening(), &s.words, s.wide, (w, h), &mut self.px);
            // at the very end it becomes the real thing: only the black part, as another may be joined on
            let n = (((t - whole + LID) / LID).clamp(0.0, 1.0) * 256.0) as u32;
            if let Some((px, rw, rh)) = real.filter(|_| n > 0) {
                let (at, m) = if s.mv.opening() { ((p.box_.x, p.box_.y), (crate::skin::SHADOW * s.k).round() as usize) } else { (p.home(), s.small_margin(rw)) };
                let (ox, oy) = ((at.0 * s.k).round() as i32 - x, (at.1 * s.k).round() as i32 - y);
                let mut full = self.px.clone();
                for i in 0..rh.saturating_sub(2 * m) {
                    let (y, wide) = (oy + i as i32, rw.saturating_sub(2 * m));
                    if y >= 0 && (y as usize) < h && ox >= 0 && ox as usize + wide <= w {
                        full[y as usize * w + ox as usize..][..wide].copy_from_slice(&px[(i + m) * rw + m..][..wide]);
                    }
                }
                blend(&mut self.px, &full, n);
            }
            if let Some(sheet) = &self.sheet {
                sheet.show_at(self.h, &self.px, Some(POINT { x: from.x + x, y: from.y + y }));
            }
            self.come(top);
            return Ok(t >= whole);
        }
        let p = s.mv.pose(&s.sizes, t.min(whole));
        // room for the biggest it gets
        let m = (crate::skin::SHADOW * s.k).round();
        let w = ((s.sizes.box_.0.max(s.sizes.small * 1.07) + 2.0) * s.k + 2.0 * m) as usize;
        let h = ((s.sizes.box_.1.max(s.sizes.small + s.sizes.bar) + 46.0) * s.k + 2.0 * m) as usize;
        if !self.sheet.as_ref().is_some_and(|s| (s.w, s.h) == (w, h)) {
            self.sheet = Some(Sheet::new(w, h)?);
        }
        let grown = ((p.h - s.sizes.small) / (s.sizes.box_.1 - s.sizes.small).max(1.0)).clamp(0.0, 1.0);
        let along = |a: i32, b: i32| (a as f32 + (b - a) as f32 * grown).round() as i32;
        let corner = if s.mv.bar(t) {
            POINT { x: s.ends.0.x, y: s.ends.0.y + ((p.h - s.sizes.small) * s.k).round() as i32 }
        } else {
            POINT { x: along(s.ends.0.x, s.ends.1.x), y: along(s.ends.0.y, s.ends.1.y) }
        };
        let at = (w as f32 - m, h as f32 - m);
        let first = (t < LID * 0.8).then(|| (&s.first, (1.0 - t / (LID * 0.8)).max(0.06)));
        // (the eyes' blinks are timed to the part that's playing)
        let looked = match s.mv {
            Move::OpenFromBar if t < BAR_DOWN => eyes(&p, t, whole, s.from, None),
            Move::OpenFromBar => eyes(&p, t - BAR_DOWN, whole - BAR_DOWN, None, s.to),
            _ => eyes(&p, t, whole, s.from, s.to),
        };
        draw(&p, s.eyes, looked, first, s.field, &s.words, s.wide, s.k, (w, h), at, &mut self.px);
        // while the eyes are closing it becomes the real thing
        let n = (((t - whole + LID) / LID).clamp(0.0, 1.0) * 256.0) as u32;
        if let Some((px, rw, rh)) = real.filter(|r| n > 0 && r.1 <= w && r.2 <= h) {
            let mut full = vec![0u32; w * h];
            // its margin can differ: the corner of the window itself is what lines up
            let edge = if s.mv.opening() { m as usize } else { s.small_margin(rw) };
            let (x, y) = ((w - m as usize + edge).min(w) as i32 - rw as i32, (h - m as usize + edge).min(h) as i32 - rh as i32);
            for (i, row) in px.chunks_exact(rw).enumerate() {
                let y = y + i as i32;
                if y >= 0 && x >= 0 && (y as usize) < h {
                    full[y as usize * w + x as usize..][..rw].copy_from_slice(row);
                }
            }
            blend(&mut self.px, &full, n);
        }
        if let Some(sheet) = &self.sheet {
            sheet.show_at(self.h, &self.px, Some(POINT { x: corner.x - at.0 as i32, y: corner.y - at.1 as i32 }));
        }
        self.come(top);
        Ok(t >= whole)
    }
    /// The firefly over the desktop: `home` is the small window's body, `side` how big the bot's screen is in it.
    fn glow(&mut self, extras: &[crate::play::Extra], home: RECT, side: usize, top: bool) -> anyhow::Result<()> {
        let (w, h) = ((home.right - home.left) as usize, (home.bottom - home.top) as usize);
        // room for it to come in and go off
        let room = (side as f32 * 1.1) as usize;
        let (w, h) = (w + 2 * room, h + 2 * room);
        if !self.sheet.as_ref().is_some_and(|s| (s.w, s.h) == (w, h)) {
            self.sheet = Some(Sheet::new(w, h)?);
        }
        let Some(mut pm) = tiny_skia::Pixmap::new(w as u32, h as u32) else { return Ok(()) };
        let at = ((w - side) as f32 / 2.0, (h - side) as f32 / 2.0);
        crate::play::draw_at(extras, &mut pm, side as f32 / 480.0, at);
        self.px.clear();
        self.px.extend(pm.data().chunks_exact(4).map(|c| (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32));
        if let Some(s) = &self.sheet {
            s.show_at(self.h, &self.px, Some(POINT { x: home.left - room as i32, y: home.top - room as i32 }));
        }
        self.come(top);
        Ok(())
    }
    /// Confetti out of the top of the window, whose body is `home`, `ms` after it popped; `k` pixels to one of the bot's.
    fn confetti(&mut self, ms: u64, home: RECT, k: f32, top: bool) -> anyhow::Result<()> {
        let (w, h, at) = crate::play::paper_room(((home.right - home.left) as f32, (home.bottom - home.top) as f32), k);
        if !self.sheet.as_ref().is_some_and(|s| (s.w, s.h) == (w, h)) {
            self.sheet = Some(Sheet::new(w, h)?);
        }
        let Some(mut pm) = tiny_skia::Pixmap::new(w as u32, h as u32) else { return Ok(()) };
        crate::play::paper(ms, &mut pm, k, at);
        self.px.clear();
        self.px.extend(pm.data().chunks_exact(4).map(|c| (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32));
        if let Some(s) = &self.sheet {
            s.show_at(self.h, &self.px, Some(POINT { x: (home.left + home.right) / 2 - at.0 as i32, y: home.top - at.1 as i32 }));
        }
        self.come(top);
        Ok(())
    }
    fn come(&mut self, top: bool) {
        if !self.on {
            self.on = true;
            unsafe {
                let _ = SetWindowPos(self.h, Some(if top { HWND_TOPMOST } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
            }
        }
    }
    fn hide(&mut self) {
        self.on = false;
        self.sheet = None;
        unsafe {
            let _ = ShowWindow(self.h, SW_HIDE);
        }
    }
}

/// The small one on its way to being the conversation box, or back.
/// Which way it's moving.
#[derive(Clone, Copy, PartialEq)]
enum Move {
    Open,
    /// opening while the typing bar is out: they push that away first
    OpenFromBar,
    Shut,
    BarUp,
    BarDown,
}
impl Move {
    fn opening(self) -> bool {
        matches!(self, Move::Open | Move::OpenFromBar)
    }
    /// The part of it that's the little bar's, and so hangs from the small one's top.
    fn bar(self, t: f32) -> bool {
        matches!(self, Move::BarUp | Move::BarDown) || self == Move::OpenFromBar && t < crate::spring::BAR_DOWN
    }
    fn length(self) -> f32 {
        use crate::spring::{BAR_DOWN, BAR_UP, OPEN, SHUT};
        match self {
            Move::Open => OPEN,
            Move::OpenFromBar => BAR_DOWN + OPEN,
            Move::Shut => SHUT,
            Move::BarUp => BAR_UP,
            Move::BarDown => BAR_DOWN,
        }
    }
    /// When typing can be seen again.
    fn ready(self) -> f32 {
        match self {
            Move::Open => crate::spring::READY,
            Move::OpenFromBar => crate::spring::BAR_DOWN + crate::spring::READY,
            _ => self.length(),
        }
    }
    fn pose(self, s: &crate::spring::Sizes, t: f32) -> crate::spring::Pose {
        use crate::spring::BAR_DOWN;
        match self {
            Move::Open => s.open(t),
            Move::OpenFromBar if t < BAR_DOWN => s.bar_shut(t),
            Move::OpenFromBar => s.open(t - BAR_DOWN),
            Move::Shut => s.shut(t),
            Move::BarUp => s.bar_open(t),
            Move::BarDown => s.bar_shut(t),
        }
    }
}

impl Spring {
    /// How long it all takes, and when typing can be seen again.
    fn length(&self) -> f32 {
        if self.pour.is_some() { crate::pour::Pour::length(self.mv.opening()) } else { self.mv.length() }
    }
    fn ready_at(&self) -> f32 {
        if self.pour.is_none() { self.mv.ready() } else if self.mv.opening() { crate::pour::READY } else { self.length() }
    }
    /// Seconds into the move.
    fn t(&self, now: u64) -> f32 {
        now.saturating_sub(self.begun) as f32 / 1000.0 * self.speed
    }
    /// It's turning into the real thing now: until then nobody sees that, and it needn't be drawn.
    fn blends(&self, now: u64) -> bool {
        self.t(now) > self.length() - crate::spring::LID
    }
}

struct Spring {
    sizes: crate::spring::Sizes,
    mv: Move,
    /// the typing bar, from the small one's top left in real pixels
    field: Option<crate::skin::R>,
    begun: u64,
    /// how fast it plays
    speed: f32,
    /// the box's picture without its eyes, and how wide it is
    words: Vec<u32>,
    wide: usize,
    /// the bottom right corners of the small one and of the box, on the desktop
    ends: (POINT, POINT),
    k: f32,
    eyes: crate::spring::Eyes,
    /// the real face at the start, where its eyes are, and where the next one's will be
    first: crate::spring::First,
    from: Option<[crate::spring::Eye; 2]>,
    to: Option<[crate::spring::Eye; 2]>,
    /// typing can start
    ready: bool,
    /// the real eyes are blinking along, about to take over
    settled: bool,
    /// a whole group does it instead, all of them together: that, and where the group's top left corner is
    pour: Option<(crate::pour::Pour, POINT)>,
}

/// The window going into the tray or coming out of it.
struct Genie {
    path: genie::Path,
    /// how far in it is: 0 in its place, 1 gone, and which of the two it's on its way to
    p: f32,
    goal: f32,
    was: u64,
    /// out since then, and still wobbling
    landed: Option<u64>,
    /// the face is starting up or shutting down, and says what the window does
    show: bool,
    /// the window's picture
    px: Vec<u32>,
    w: usize,
    h: usize,
}

impl Spring {
    /// The room round the small window's picture `w` pixels wide.
    fn small_margin(&self, w: usize) -> usize {
        w.saturating_sub((self.sizes.small * self.k).round() as usize) / 2
    }
}

/// Windows' own "animation effects" setting.
fn animations() -> bool {
    let mut on = windows::core::BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    }
    on.as_bool()
}

/// The manners: whether the box's animations may move now.
fn may_move(a: &crate::acts::Settings) -> bool {
    manners(a.follow_windows, a.still_full_screen)
}
fn manners(follow_windows: bool, still_full_screen: bool) -> bool {
    let full_screen = || {
        use windows::Win32::UI::Shell::{QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
        unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| [QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE].contains(&s))
    };
    (!follow_windows || animations()) && !(still_full_screen && full_screen())
}
/// A number that's different every time it's started.
fn dice() -> u32 {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    (n.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33) as u32
}
/// Which way to start up or shut down, if any.
fn choose_show(e: &mut Engine, opening: bool) -> Option<u8> {
    if e.calm() {
        return None;
    }
    let s = &mut e.prefs.show;
    if manners(s.follow_windows, s.still_full_screen) { s.choose(opening, dice()) } else { None }
}
/// One that shuts it down, asked for and perhaps playing: which, since when, whether it comes straight back, and
/// whether it has begun.
struct Bye {
    kind: u8,
    asked: u64,
    again: bool,
    begun: bool,
}

/// The speech bubbles as they are on the screen.
struct Bubbles {
    h: HWND,
    sheet: Option<Sheet>,
    /// what they were last drawn for
    drawn: Option<(Talk, Side, i32, usize, u64, u32)>,
    at: (i32, i32),
    scroll: usize,
    most: usize,
    links: Vec<(crate::skin::R, String)>,
}
impl Bubbles {
    fn hide(&mut self) {
        if self.drawn.take().is_some() {
            self.scroll = 0;
            unsafe {
                let _ = ShowWindow(self.h, SW_HIDE);
            }
        }
    }
    /// Show what's being said beside the bot, whose window (without its shadow) is `bot`.
    fn show(&mut self, t: Option<Talk>, bot: RECT, area: RECT, dpi: u32, now: u64) -> anyhow::Result<()> {
        let Some(t) = t else {
            self.hide();
            return Ok(());
        };
        let k = dpi as f32 / 96.0;
        let r = |r: RECT| (r.left, r.top, r.right, r.bottom);
        let (x, y, side, tail) = bubble::place(&t, k, r(bot), r(area));
        if self.drawn.as_ref().is_some_and(|d| d.0.you != t.you) {
            self.scroll = 0; // another question
        }
        let beat = if t.text.is_none() { now / 350 } else { 0 };
        let want = (t, side, tail.round() as i32, self.scroll, beat, dpi);
        let first = self.drawn.is_none();
        if self.drawn.as_ref() != Some(&want) {
            let b = bubble::draw(&want.0, k, side, tail, self.scroll, beat);
            (self.scroll, self.most) = (b.scroll, b.most);
            if !self.sheet.as_ref().is_some_and(|s| (s.w, s.h) == (b.w, b.h)) {
                self.sheet = Some(Sheet::new(b.w, b.h)?);
            }
            if first || self.at != (x, y) {
                self.go(x, y);
            }
            if let Some(s) = &self.sheet {
                s.show(self.h, &b.px);
            }
            self.links = b.links;
            self.drawn = Some((want.0, side, want.2, b.scroll, beat, dpi));
        } else if self.at != (x, y) {
            self.go(x, y);
        }
        if first {
            unsafe {
                // over everything, but without taking the keyboard
                let _ = SetWindowPos(self.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
            }
        }
        Ok(())
    }
    fn go(&mut self, x: i32, y: i32) {
        self.at = (x, y);
        unsafe {
            let _ = SetWindowPos(self.h, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}

/// The picture handed to Windows: a bitmap of the window's size.
pub(crate) struct Sheet {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    w: usize,
    h: usize,
}
impl Sheet {
    pub(crate) fn new(w: usize, h: usize) -> anyhow::Result<Sheet> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bmp = match CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(b) if !bits.is_null() => b,
                r => {
                    let _ = DeleteDC(dc);
                    anyhow::bail!("no picture for the window: {:?}", r.err());
                }
            };
            let old = SelectObject(dc, bmp.into());
            Ok(Sheet { dc, bmp, old, bits: bits as *mut u32, w, h })
        }
    }
    fn show(&self, h: HWND, px: &[u32]) {
        self.show_at(h, px, None);
    }
    /// Show it and move the window in one go.
    pub(crate) fn show_at(&self, h: HWND, px: &[u32], at: Option<POINT>) {
        debug_assert_eq!(px.len(), self.w * self.h);
        unsafe {
            // SAFETY: the bitmap is w x h 32-bit pixels, and nothing else uses it
            std::ptr::copy_nonoverlapping(px.as_ptr(), self.bits, px.len().min(self.w * self.h));
            let size = SIZE { cx: self.w as i32, cy: self.h as i32 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(h, None, at.as_ref().map(|p| p as *const POINT), Some(&size), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
        }
    }
}
impl Drop for Sheet {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

struct Shell {
    h: HWND,
    /// it's off showing something with the others: where it belongs. And whether that has been covering its face
    away: Option<crate::grp::update::live::Home>,
    /// where it last said its window is (Linked Screens)
    told_x: Option<i32>,
    whole: bool,
    dpi: u32,
    skin: Skin,
    sheet: Sheet,
    /// the border is held: where the mouse was on the window, and whether it has moved yet
    drag: Option<(i32, i32, bool)>,
    /// how fast it's being dragged (px per ms, smoothed), and where it was
    v: (f32, f32),
    was: (i32, i32, u64),
    touch: Option<(u16, u16)>,
    /// the mouse went down on the face: when and where. Let go soon and close by, it's a click
    click: Option<(u64, u16, u16)>,
    redraw: bool,
    /// the field for typing is showing, and how far up it had to move to make room for it
    typing: bool,
    lift: i32,
    /// with the line and shadow round it
    lined: bool,
    /// the conversation box, while it's open in place of the small one
    chat: Option<Chat>,
    /// the side bar is tucking in before the box shuts
    closing: bool,
    /// how far it was pushed right to make room for the side bar, and when that last slid
    shift: i32,
    slid: u64,
    /// one of several AIs' answers has just been copied: its button says so for a moment
    copied: Option<(usize, u8, u64)>,
    /// Windows' own window for choosing pictures is up
    picking: bool,
    /// the field is out of sight, taking what's typed into Search Past Jobs
    finding: bool,
    /// when the side bar and history were last brought up to date
    data_at: u64,
    /// what was last drawn of it
    px: Vec<u32>,
    /// the box's own animations: which plays, and since when
    picker: crate::acts::Picker,
    /// the films in the chat box, and whether the manners allow them (asked for at)
    films: crate::film::live::Films,
    film_may: Option<(bool, u64)>,
    act_at: u64,
    shove_at: u64,
    /// how far the window is jolted by them
    shook: (i32, i32),
    /// the question being waited on, and one whose answer hasn't had its turn yet
    waiting: Option<(u64, Option<String>)>,
    due: Option<String>,
    /// an edge or a corner is held: where the mouse was, the size it had, and which (see chat::Zone::Edge). And when that
    /// was last clicked
    grip: Option<(i32, i32, (u16, u16), u8)>,
    edge_at: u64,
    /// its text is held, to scroll: where the mouse was last
    pull: Option<i32>,
    /// when the typing field was last opened by a click: a second click soon after opens the box
    clicked: u64,
    /// springing into the box or out of it
    spring: Option<Spring>,
    /// joined to others, or about to be: which sides, and which one's lit
    shape: Shape,
    /// put away while the group's shared box is open
    under: bool,
    /// where its next place is while it's held near another Companion, and the dashed outline there
    near: Option<Near>,
    land: Extra,
    /// the bar under a group, for typing to them
    bar: BarAt,
    /// the button on a join, that join, and one that has just been taken apart: where that was, and when
    clip: Extra,
    seam: Option<Seam>,
    broken: Option<((i32, i32), u64)>,
    /// a face that's joined to others is pressed: a swipe, or are they all to be moved?
    press: Option<crate::pull::Press>,
    /// where the mouse was let go: the face is shown that before the finger is gone, however quick it was
    let_go: Option<(u16, u16)>,
    /// sliding off on its own: from where, to where, and since when
    glide: Option<((i32, i32), (i32, i32), u64)>,
    /// let go beside another: how far it was from its place, and when. It slides in
    snapped: Option<(f32, f32, u64)>,
    falls: bool,
    placed: bool,
    /// from the box's bottom right corner to the small one's, while a group has its box open
    home: (i32, i32),
    /// one of the cards in the shared box is held: which, and where the mouse was
    card: Option<(usize, i32, i32)>,
    /// since when it's been held, and once it's talked to: whether its chat was up already
    card_at: u64,
    held: Option<bool>,
    /// the bridge was told that the shared box is open
    told_open: bool,
    /// what was typed goes to someone on Intercom as an alert
    alert: bool,
    /// joined Companions: what one says over its window, and what's outside their windows in a game
    pill: Extra,
    air: Extra,
    /// where they all were, to see if this one is to drop down
    cells: Vec<crate::group::Cell>,
    /// what a group does together may move now, and when that was last looked at
    may: bool,
    may_at: u64,
    /// when to look again where the tray is
    tray_at: u64,
    /// the guests' windows
    guests: Vec<(String, Extra)>,
    /// who worked out an answer last, when they next do something of their own accord in a quiet box, and one of the two that
    /// last as long as something else does, shown from the app: since when
    thought: Option<usize>,
    quiet_at: u64,
    /// when its chat box was last used, where the mouse was then (on the screen), and what was new to read (Engine::news)
    used_at: u64,
    mouse: (i32, i32),
    news: (usize, (u32, u32)),
    pretend: Option<u64>,
    /// You're On, shown from the app: who looks picked meanwhile, and till when. Only the picture changes: the next message
    /// still goes to the one that really is picked.
    guise: Option<(String, u64)>,
}

/// Another Companion's window, if it's on the desktop and is as big as it is when it's only a face: its black part's top
/// left corner, and how wide that is.
fn sibling(id: &str, size: u16, edge: bool) -> Option<(HWND, (i32, i32), i32)> {
    let t = wide(&crate::team::title(id));
    unsafe {
        let h = FindWindowW(w!("DeskBudaiDesktop"), PCWSTR(t.as_ptr())).ok()?;
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).ok()?;
        let (side, m) = crate::skin::measures(size, GetDpiForWindow(h).max(72), edge);
        (IsWindowVisible(h).as_bool() && r.right - r.left == side + 2 * m && r.bottom - r.top == side + 2 * m).then_some((h, (r.left + m, r.top + m), side))
    }
}
/// How long one takes to slide into its place, in ms.
const SLIDE: u64 = 220;
/// And how long to drop down to where another one was: its eyes know.
const FALL: f32 = 570.0;

pub(crate) fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

impl Shell {
    fn rect(&self) -> RECT {
        let mut r = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.h, &mut r);
        }
        r
    }
    /// The window without the shadow's room.
    fn body(&self) -> RECT {
        let (r, m) = (self.rect(), self.margin());
        RECT { left: r.left + m, top: r.top + m, right: r.right - m, bottom: r.bottom - m }
    }
    fn margin(&self) -> i32 {
        if self.chat.is_some() { (crate::skin::SHADOW * self.dpi as f32 / 96.0).round() as i32 } else { self.skin.margin as i32 }
    }
    fn new_skin(&self, size: u16, typing: bool) -> Skin {
        Skin::shaped(size, self.dpi, typing, self.lined, self.shape)
    }
    /// The size of the box, as it's been made: the same for one or for a group, however they're joined.
    fn box_size(&self, e: &Engine) -> (u16, u16) {
        e.prefs.chat
    }
    /// A chat box for whoever is here.
    fn new_box(&self, e: &Engine) -> Chat {
        let mut c = Chat::new(self.box_size(e));
        if e.team.hosting().is_some() {
            c.team = e.team.cards();
            c.mine = c.team.iter().position(|m| m.0.id == e.team.me).unwrap_or(0);
        }
        c
    }
    /// The black parts of the whole group together, when this one (as a face) has its place in it.
    fn group_rect(&self, e: &Engine) -> Option<RECT> {
        let (g, (x, y)) = (e.team.group()?, e.team.cell(&e.team.me)?);
        let b = self.body();
        let side = b.right - b.left;
        let (left, top) = (b.left - x * side, b.top - y * side);
        let far = |f: fn(&crate::group::Cell) -> i32| g.cells.iter().map(f).max().unwrap_or(0) + 1;
        Some(RECT { left, top, right: left + far(|c| c.1) * side, bottom: top + far(|c| c.2) * side })
    }
    /// The one the others go with has moved: they come along.
    fn bring_others(&self, e: &Engine) {
        if e.team.hosting().is_none() || self.chat.is_some() || self.spring.is_some() {
            return;
        }
        self.place_others(e);
    }
    /// Every other one of the group goes to its place beside this one. Always a place, never a step: a window that hasn't
    /// taken the last move yet would lose it, and they'd come apart.
    fn place_others(&self, e: &Engine) {
        let (Some(g), Some((x, y))) = (e.team.group(), e.team.cell(&e.team.me)) else { return };
        let r = self.rect();
        let side = r.right - r.left - 2 * self.margin();
        for c in g.cells.iter().filter(|c| c.0 != e.team.me) {
            if let Some((h, ..)) = sibling(&c.0, e.size(), e.edge()) {
                unsafe {
                    let _ = SetWindowPos(h, None, r.left + (c.1 - x) * side, r.top + (c.2 - y) * side, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
                }
            }
        }
    }
    /// One that's joined to others is dragged: they all move, itself too.
    fn move_group(&self, e: &Engine, x: i32, y: i32) {
        self.move_to(x, y);
        self.place_others(e);
    }
    /// The one the others go with has to have its middle on a screen: if it was dragged off by another of them, they all
    /// come back.
    fn group_on_screen(&self, e: &Engine) {
        let Some((h, at, side)) = e.team.guest().and_then(|g| sibling(&g.host, e.size(), e.edge())) else { return };
        unsafe {
            if !MonitorFromPoint(POINT { x: at.0 + side / 2, y: at.1 + side / 2 }, MONITOR_DEFAULTTONULL).is_invalid() {
                return;
            }
            let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi);
            let a = mi.rcWork;
            let to = (at.0.min(a.right - side).max(a.left), at.1.min(a.bottom - side).max(a.top));
            let r = self.rect();
            self.move_group(e, r.left + to.0 - at.0, r.top + to.1 - at.1);
        }
    }
    /// It's wanted here and now: home at once from whatever they were showing together. The others are told, and follow.
    fn upd_home(&mut self, e: &mut Engine) -> anyhow::Result<()> {
        if let Some(h) = e.upd.stop() {
            (e.upd_mid, self.away, self.shape) = (None, None, Shape::default());
            if self.chat.is_none() {
                self.resize(e.size())?;
                self.move_to(h.at.0 - self.margin(), h.at.1 - self.margin());
            }
            e.prefs.pos = Some(h.at);
        }
        Ok(())
    }
    /// Joined to one that others go with: it keeps to its place beside that.
    fn keep_place(&mut self, e: &Engine, now: u64) {
        let was = std::mem::replace(&mut self.cells, e.team.group().map_or(vec![], |g| g.cells.clone()));
        // (they're being knocked about: it's put back when that's over)
        // (another of them has the whole group on the mouse: that one puts everyone in place, and going after the box's
        // one, which may not have got there yet, would pull against it)
        // (either button: they're the other way round for a left-handed mouse)
        let hauled = e.grp.hauled() && [VK_LBUTTON, VK_RBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0);
        if hauled || e.grp.shaking() || self.shook != (0, 0) || e.upd.left_out(now) {
            return;
        }
        let Some(g) = e.team.guest().filter(|_| self.drag.is_none() && self.chat.is_none() && self.spring.is_none()) else {
            self.snapped = self.snapped.filter(|_| e.team.group().is_none());
            self.placed = self.placed && e.team.guest().is_some();
            return;
        };
        let (Some(me), Some(it)) = (e.team.cell(&e.team.me), e.team.cell(&g.host)) else { return };
        let Some((_, at, side)) = sibling(&g.host, e.size(), e.edge()) else { return };
        let m = self.margin();
        let to = (at.0 + (me.0 - it.0) * side - m, at.1 + (me.1 - it.1) * side - m);
        let r = self.rect();
        // the first time, from where it was let go; with a small bump at the end
        let mut falls = self.falls;
        if !std::mem::replace(&mut self.placed, true) {
            self.snapped.get_or_insert((0.0, 0.0, 0));
            falls = false;
        } else if was != self.cells && crate::group::drops(&was, &self.cells, &e.team.me) && !crate::group::drops(&was, &self.cells, &g.host) && e.grp.allows((crate::grp::Part::Moves, 10), self.may) {
            // the one it stood on has gone: down it comes
            self.snapped = Some((0.0, 0.0, 0));
            falls = true;
        }
        self.falls = falls;
        let off = match &mut self.snapped {
            Some((x, y, t)) => {
                if *t == 0 {
                    (*x, *y, *t) = ((r.left - to.0) as f32, (r.top - to.1) as f32, now);
                }
                let n = now.saturating_sub(*t) as f32 / if falls { FALL * 100.0 / e.grp.set.speed as f32 } else { SLIDE as f32 };
                let left = if n >= 1.0 || !animations() { 0.0 } else if falls { 1.0 - n * n } else { (1.0 - n).powi(2) - 0.10 * (n * std::f32::consts::PI).sin() * n };
                let off = ((*x * left).round() as i32, (*y * left).round() as i32);
                if left == 0.0 {
                    self.snapped = None;
                }
                off
            }
            None => (0, 0),
        };
        if (r.left, r.top) != (to.0 + off.0, to.1 + off.1) {
            self.move_to(to.0 + off.0, to.1 + off.1);
        }
    }
    /// Being dragged about: is there a place beside another one here? All the sides that would meet light up, and there's a
    /// dashed outline where it would go.
    fn look_near(&mut self, e: &Engine) -> anyhow::Result<()> {
        // (a group is dragged as one, and joins nobody)
        let held = self.drag.is_some_and(|d| d.2) && self.chat.is_none() && !self.typing && e.team.group().is_none() && e.team.several();
        let mut found = None;
        let mut touch = [false; 4];
        if held {
            let b = self.body();
            let l: Vec<_> = e.team.others().into_iter().filter_map(|cells| {
                let lead = e.team.groups.iter().find(|g| g.cells == cells).map_or(&cells[0].0, |g| &g.host);
                let m = e.team.get(lead)?;
                let c = cells.iter().find(|c| c.0 == *lead)?;
                let (_, at, side) = sibling(lead, m.size, m.edge)?;
                Some(((at.0 - c.1 * side, at.1 - c.2 * side), side, cells))
            }).collect();
            found = crate::group::snap((b.left, b.top, b.right - b.left), &l, crate::group::NEAR * self.dpi as f32 / 96.0).map(|(n, p)| {
                let (at, side, cells) = &l[n];
                touch = crate::group::touches(cells, p);
                let beside = [(-1, 0), (0, -1), (1, 0), (0, 1)].map(|d| cells.iter().find(|c| (c.1, c.2) == (p.0 + d.0, p.1 + d.1)));
                // (its left side meets the other's right one, and so on)
                let lit = beside.iter().enumerate().filter_map(|(s, c)| Some((c.as_ref()?.0.clone(), 1 << ((s + 2) % 4)))).collect();
                Near { id: cells[0].0.clone(), cell: p, lit, land: Some(((at.0 + p.0 * side, at.1 + p.1 * side), *side)) }
            });
            // or into a group whose shared box is open: it goes on the end
            if found.is_none() {
                let mid = POINT { x: (b.left + b.right) / 2, y: (b.top + b.bottom) / 2 };
                found = e.team.groups.iter().filter(|g| g.open).find_map(|g| {
                    let t = wide(&crate::team::title(&g.host));
                    let mut r = RECT::default();
                    unsafe { GetWindowRect(FindWindowW(w!("DeskBudaiDesktop"), PCWSTR(t.as_ptr())).ok()?, &mut r).ok()? };
                    let inside = mid.x > r.left && mid.x < r.right && mid.y > r.top && mid.y < r.bottom;
                    let low = crate::group::floor(&g.cells);
                    let last = g.cells.iter().filter(|c| c.2 == low).max_by_key(|c| c.1).filter(|_| inside)?;
                    touch[0] = true;
                    Some(Near { id: last.0.clone(), cell: (last.1 + 1, low), lit: vec![(last.0.clone(), 4)], land: None })
                });
            }
        }
        if found != self.near {
            let tell = |id: &str, side: i32| net::send(net::Cmd::Raw(serde_json::json!({"t": "group", "do": "near", "id": id, "side": side}).to_string()));
            let lit = |n: &Option<Near>| n.as_ref().map_or(vec![], |n| n.lit.clone());
            let (was, now) = (lit(&self.near), lit(&found));
            was.iter().filter(|w| now.iter().all(|n| n.0 != w.0)).for_each(|w| tell(&w.0, 0));
            now.iter().filter(|n| !was.contains(n)).for_each(|n| tell(&n.0, n.1));
            let land = |n: &Option<Near>| n.as_ref().and_then(|n| n.land);
            if land(&found) != land(&self.near) {
                self.land.hide();
                if let Some((at, side)) = land(&found) {
                    self.land.show(&bar::landing(side, self.dpi as f32 / 96.0), at, Some(self.h), true)?;
                    // (the one that's held is in front of it, and of the rest)
                    unsafe {
                        let _ = SetWindowPos(self.h, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    }
                }
            }
            self.near = found;
        }
        let near = link::NEAR.load(Relaxed);
        let glow = if self.near.is_some() { touch } else { std::array::from_fn(|n| near & 1 << n != 0) };
        self.shape = Shape { joins: e.team.joins(), glow, picked: e.team.group().is_some_and(|g| g.bar && g.to == e.team.me) };
        Ok(())
    }
    /// The join the mouse is on, if it's one of this one's: to its right or under it (the others are looked after by the one
    /// on their other side). The button's shown there after a moment.
    fn look_joins(&mut self, e: &Engine, now: u64, able: bool) -> anyhow::Result<()> {
        let k = self.dpi as f32 / 96.0;
        let r = |v: f32| (v * k).round() as i32;
        let half = r(bar::LINK) / 2;
        let (cx, cy) = cursor_pos();
        let b = self.body();
        let found = e.team.group().filter(|_| able && self.chat.is_none() && self.spring.is_none() && self.drag.is_none() && self.touch.is_none()).and_then(|g| {
            let me = e.team.cell(&e.team.me)?;
            let mut l = vec![];
            for (dx, dy) in [(1, 0), (0, 1)] {
                let Some(it) = g.cells.iter().find(|c| (c.1, c.2) == (me.0 + dx, me.1 + dy)) else { continue };
                let mid = if dx > 0 { (b.right, (b.top + b.bottom) / 2) } else { ((b.left + b.right) / 2, b.bottom) };
                let on = if dx > 0 { (cx - mid.0).abs() <= r(12.0) && cy > b.top && cy < b.bottom } else { (cy - mid.1).abs() <= r(12.0) && cx > b.left && cx < b.right };
                // (the button stays while the mouse is on it)
                let button = self.seam.as_ref().is_some_and(|s| s.at == mid) && (cx - mid.0).abs() <= half && (cy - mid.1).abs() <= half;
                if on || button {
                    // the one that has the box stays, else the one that's nearer to it
                    let far = |c: (i32, i32)| e.team.cell(&g.host).map_or(0, |h| (c.0 - h.0).abs() * 2 + (c.1 - h.1).abs());
                    let mine = it.0 == g.host || e.team.me != g.host && far(me) > far((it.1, it.2));
                    let side = if dx > 0 { 2 } else { 3 };
                    l.push((if mine { e.team.me.clone() } else { it.0.clone() }, if mine { side - 2 } else { side }, mid, sibling(&it.0, e.size(), e.edge())?.0));
                }
            }
            let (id, towards, at, other) = l.into_iter().next()?;
            // not when another program's window is over it
            let seen = unsafe { WindowFromPoint(POINT { x: cx, y: cy }) };
            [self.h, other, self.clip.h].contains(&seen).then_some((id, towards, at))
        });
        match found {
            Some((id, towards, at)) if self.seam.as_ref().is_none_or(|s| (&s.id, s.at) != (&id, at)) => self.seam = Some(Seam { id, towards, at, since: now }),
            Some(_) => {}
            None => self.seam = None,
        }
        self.broken = self.broken.filter(|b| now.saturating_sub(b.1) < 700);
        if let Some((at, t)) = self.broken {
            let left = 1.0 - (now.saturating_sub(t) as f32 - 450.0).max(0.0) / 250.0;
            self.clip.show(&bar::link(k, true, left), (at.0 - half, at.1 - half), None, e.prefs.on_top)?;
        } else if let Some(s) = self.seam.as_ref().filter(|s| now.saturating_sub(s.since) > 120) {
            let seen = (now.saturating_sub(s.since) - 120) as f32 / 120.0;
            if !self.clip.on || seen < 1.2 {
                self.clip.show(&bar::link(k, false, seen), (s.at.0 - half, s.at.1 - half), None, e.prefs.on_top)?;
            }
        } else {
            self.clip.hide();
        }
        Ok(())
    }
    /// The button on a join was clicked: they spring apart.
    fn unclip(&mut self, e: &Engine, now: u64) {
        let Some(s) = self.seam.take() else { return };
        self.take_out(&s.id, s.towards, e);
        let far = 24 * self.dpi as i32 / 96;
        let d = [(-far, 0), (0, -far), (far, 0), (0, far)][s.towards.min(3)];
        self.broken = Some(((s.at.0 + d.0, s.at.1 + d.1), now));
        self.clip.hide(); // (drawn afresh)
    }
    /// One goes off on its own, this way from the rest.
    fn take_out(&self, id: &str, towards: usize, e: &Engine) {
        let mut m = serde_json::json!({"t": "group", "do": "leave", "id": id});
        if let Some(g) = e.team.group().filter(|_| self.chat.is_none()) {
            let (b, a) = (self.body(), self.work_area());
            let at = if g.host == e.team.me { Some((b.left, b.top)) } else { sibling(&g.host, e.size(), e.edge()).map(|s| s.1) };
            let to = at.and_then(|at| crate::group::apart(&g.cells, id, &g.host, at, b.right - b.left, towards, 48 * self.dpi as i32 / 96, (a.left, a.top, a.right, a.bottom)));
            if let Some((x, y)) = to {
                (m["x"], m["y"]) = (x.into(), y.into());
            }
        }
        net::send(net::Cmd::Raw(m.to_string()));
    }
    /// Sliding to its own place, with a small spring at the end.
    fn glide(&mut self, now: u64) {
        let Some((from, to, t)) = self.glide.filter(|_| self.drag.is_none() && self.chat.is_none()) else {
            self.glide = None;
            return;
        };
        let n = if animations() { (now.saturating_sub(t) as f32 / 300.0).min(1.0) } else { 1.0 };
        let p = 1.0 + 2.4 * (n - 1.0).powi(3) + 1.4 * (n - 1.0).powi(2);
        let at = |a: i32, b: i32| a + ((b - a) as f32 * p).round() as i32;
        self.move_to(at(from.0, to.0), at(from.1, to.1));
        if n >= 1.0 {
            self.glide = None;
            self.keep_on_screen(false);
        }
    }

    // ---- the bar under a group
    fn bar_now(&self, g: &RECT, e: &Engine) -> bar::Bar {
        bar::Bar { wide: g.right - g.left, k: self.dpi as f32 / 96.0, margin: self.skin.margin as i32, pics: e.tray.clone() }
    }
    /// Have it out, with the keyboard.
    fn ask_bar(&mut self, ask: &mut Ask, e: &Engine) {
        if self.chat.is_some() || self.spring.is_some() {
            return ask.show();
        }
        let Some(g) = self.group_rect(e) else { return };
        let b = self.bar_now(&g, e);
        let (x, y, w, h) = b.text_box();
        ask.follow((g.left - b.margin + x, g.bottom + y, w, h), self.dpi);
        ask.veil(self.bar.out < 1.0);
        ask.show();
    }
    /// It slides out while something can be typed in it, and back. They all move up if there's no room for it below.
    fn text_bar(&mut self, ask: &mut Ask, e: &Engine, dt: u64, now: u64, able: bool) -> anyhow::Result<()> {
        let there = able && e.team.hosting().is_some() && self.chat.is_none() && self.spring.is_none();
        let want = there && ask.open && !self.typing;
        if !there && (self.bar.out > 0.0 || self.bar.win.on) {
            self.no_bar(e);
        }
        let step = if animations() { dt.min(40) as f32 / bar::SLIDE } else { 1.0 };
        let was = self.bar.out;
        self.bar.out = if want { (was + step).min(1.0) } else { (was - step).max(0.0) };
        let on = want || self.bar.out > 0.0;
        if on != self.bar.told {
            self.bar.told = on;
            net::send(net::Cmd::Raw(format!("{{\"t\":\"group\",\"do\":\"bar\",\"on\":{on}}}")));
        }
        if !on {
            if was > 0.0 {
                self.no_bar(e);
            }
            return Ok(());
        }
        let k = 1.0 - (1.0 - self.bar.out).powi(3);
        let Some(g) = self.group_rect(e) else { return Ok(()) };
        let b = self.bar_now(&g, e);
        // (dragged by another one of them: that's its place now)
        if self.bar.left != g.top {
            if was > 0.0 {
                self.lift = 0;
            }
            self.bar.still = if was > 0.0 { now } else { 0 };
        }
        let mut up = 0;
        if self.drag.is_none() && now.saturating_sub(self.bar.still) > 300 {
            let a = self.work_area();
            let need = (g.bottom + self.lift + b.tall() - a.bottom).min(g.top + self.lift - a.top).max(0);
            up = (need as f32 * k).round() as i32 - self.lift;
            if up != 0 {
                let r = self.rect();
                self.move_to(r.left, r.top - up);
                self.lift += up;
                self.bring_others(e);
            }
        }
        self.bar.left = g.top - up;
        let at = (g.left - b.margin, g.bottom - up);
        let state = if e.state() == "Listening" { 1 } else if e.can_stop() { 2 } else { 0 };
        let look = (b.clone(), k, if ask.letters() > 0 { String::new() } else { ask.hint_text() }, state);
        if self.bar.drawn.as_ref() != Some(&look) || !self.bar.win.on {
            self.bar.win.show(&b.draw(k, &look.2, state), at, None, e.prefs.on_top)?;
            ask.over(self.bar.win.h);
            self.bar.drawn = Some(look);
        } else if self.bar.at != at {
            self.bar.win.go(at.0, at.1);
        }
        self.bar.at = at;
        let (x, y, w, h) = b.text_box();
        ask.follow((at.0 + x, at.1 + y, w, h), self.dpi);
        ask.veil(self.bar.out < 1.0);
        Ok(())
    }
    /// It's gone at once, and they're back where they were.
    fn no_bar(&mut self, e: &Engine) {
        self.bar.win.hide();
        (self.bar.out, self.bar.drawn) = (0.0, None);
        let up = std::mem::take(&mut self.lift);
        if up != 0 && self.chat.is_none() {
            let r = self.rect();
            self.move_to(r.left, r.top + up);
            self.bring_others(e);
        }
    }
    /// Go off on its own, to the side of the group.
    fn leave(&self, e: &Engine) {
        let right = e.team.group().and_then(|g| Some(e.team.cell(&e.team.me)?.0 >= e.team.cell(&g.host)?.0)).unwrap_or(true);
        self.take_out(&e.team.me, if right { 2 } else { 0 }, e);
    }
    /// The next message goes to this one of the group, whose bar and box another has: it brings out the bar, or with
    /// `whole` the box.
    fn ask_host(&self, e: &Engine, whole: bool) {
        // (it was clicked, so it may say who gets the keyboard)
        if let Some((h, ..)) = e.team.guest().and_then(|g| sibling(&g.host, e.size(), e.edge())) {
            let mut id = 0;
            unsafe {
                GetWindowThreadProcessId(h, Some(&mut id));
                let _ = AllowSetForegroundWindow(id);
            }
        }
        net::send(net::Cmd::Raw(format!("{{\"t\":\"group\",\"do\":\"pick\",\"{}\":true}}", if whole { "open" } else { "bar" })));
    }
    /// Swap the small one for the conversation box, or back: the bottom right corner stays put.
    fn set_chat(&mut self, open: bool, e: &mut Engine, ask: &mut Ask, stage: &mut Stage) -> anyhow::Result<()> {
        if open {
            self.upd_home(e)?;
        }
        if open {
            self.closing = false;
        }
        if open == self.chat.is_some() {
            return Ok(());
        }
        // the side bar tucks in first, then it springs shut
        let seen = animations() && !e.hidden && unsafe { IsWindowVisible(self.h) }.as_bool();
        if !open && self.chat.as_ref().is_some_and(|c| c.slide > 0.0) {
            if seen {
                self.closing = true;
                return Ok(());
            }
            self.slide_to(0.0, e)?;
        }
        self.closing = false;
        if !open {
            ask.search(false);
            if let Some(c) = &mut self.chat {
                (c.act, c.shove, c.film, c.news) = (None, None, None, None);
                c.grp.stop();
            }
            self.films.shut(e);
        }
        // it springs from one to the other, unless it's out of sight
        // (Only Project Animations leaves this one be, joined or not: it's the box opening, not something for show)
        let liked = e.team.hosting().is_some() || !e.prefs.anim.off.contains(&"moves") && e.anim().wants(crate::acts::MOVES[if open { 5 } else { 6 }]);
        let spring = liked && animations() && !e.hidden && unsafe { IsWindowVisible(self.h) }.as_bool();
        self.no_bar(e);
        let from_bar = open && spring && self.typing && e.anim().on;
        let (extra, field) = Shell::bar_shape(&self.skin);
        if open {
            self.set_typing(false, e.size())?;
        }
        self.jolt_to((0, 0));
        let was = self.body();
        let group = self.group_rect(e).filter(|_| open && e.team.hosting().is_some());
        let extra = if from_bar { extra } else { 0 };
        let small = self.skin.w - 2 * self.skin.margin;
        let mut words = if spring && !open { self.words(e) } else { None };
        // the face as it is, and where its corner and its eyes are
        let face = e.screen.pm.clone();
        let found = crate::spring::find(&face);
        let inner = ((self.skin.w - self.skin.side) as f32 / 2.0 - self.skin.margin as f32, (self.skin.h - self.skin.side) as f32 / 2.0 - self.skin.margin as f32);
        let k = self.dpi as f32 / 96.0;
        let here = |c: &Option<Chat>, m: usize| match c {
            Some(c) => (c.face_from(self.dpi), { let (w, h) = c.window(self.dpi); let e = 2.0 * (crate::skin::SHADOW * k); (w as f32 - e, h as f32 - e) }),
            None => (inner, (m as f32, m as f32)),
        };
        let (at, mut size) = here(&self.chat, small);
        size.1 += extra as f32; // it starts with the typing bar showing
        let from = found.map(|f| crate::spring::place(f, at, size, k));
        let first = crate::spring::First {
            mid: found.map_or(face.height() as f32 / 2.0, |f| (f[0].y + f[1].y) / 2.0),
            at: (size.0 - at.0 - face.width() as f32, size.1 - at.1 - face.height() as f32),
            pm: face,
        };
        // a task group's box opens on its jobs
        if open && let Some(t) = e.team.at_task() {
            e.jobs.ui.tab = true;
            if e.jobs.state.groups.iter().any(|g| g.id == t.id) {
                e.jobs.ui.group.clone_from(&t.id);
            }
        }
        let new = open.then(|| self.new_box(e));
        let old = std::mem::replace(&mut self.chat, new);
        let (at, size) = here(&self.chat, small);
        let side = self.chat.as_ref().map_or(self.skin.side, |c| c.side(self.dpi));
        let to = if spring { e.eyes_at_rest(side, open).map(|f| crate::spring::place(f, at, size, k)) } else { None };
        if spring && open {
            words = self.words(e);
        }
        e.chat = open;
        self.drag = None;
        self.touch = None;
        self.waiting = None;
        self.due = None;
        let (w, h) = if let Some(c) = &self.chat { c.window(self.dpi) } else { (self.skin.w, self.skin.h) };
        self.sheet = Sheet::new(w, h)?;
        let (w, h, m) = (w as i32, h as i32, self.margin());
        let a = self.work_area();
        let x = (was.right + m - w).min(a.right + m - w).max(a.left - m);
        let y = (was.bottom + m - h).min(a.bottom + m - h).max(a.top - m);
        // a group's box comes out of all of them, and goes back to where this one's face was
        let (x, y) = if let Some(g) = group {
            let ((bx, by), _) = crate::group::box_at((g.left, g.top, g.right, g.bottom), (w - 2 * m, h - 2 * m), (a.left, a.top, a.right, a.bottom));
            self.home = (was.right - (bx + w - 2 * m), was.bottom - (by + h - 2 * m));
            (bx - m, by - m)
        } else if open {
            self.home = (0, 0);
            (x, y)
        } else {
            // all of them have to fit on the screen (those too that a task group joined to it while its box was open)
            let (dx, dy) = std::mem::take(&mut self.home);
            let side = w - 2 * m;
            let (cell, all) = match (e.team.group(), e.team.cell(&e.team.me)) {
                (Some(g), Some(c)) => (c, (g.cells.iter().map(|c| c.1).max().unwrap_or(0) + 1, g.cells.iter().map(|c| c.2).max().unwrap_or(0) + 1)),
                _ => ((0, 0), (1, 1)),
            };
            let (x, y) = crate::group::home((was.right + dx - side, was.bottom + dy - side), cell, all, side, (a.left, a.top, a.right, a.bottom));
            (x - m, y - m)
        };
        self.spring = None;
        // a joined group does it all together. (`old`: the box it was)
        let k = self.dpi as f32 / 96.0;
        let boxed = self.chat.as_ref().or(old.as_ref());
        let pour = boxed.filter(|c| words.is_some() && c.team.len() > 1).and_then(|c| {
            let (sx, sy) = if open { (was.left, was.top) } else { (x + m, y + m) };
            let (bx, by) = if open { (x + m, y + m) } else { (was.left, was.top) };
            let (col, row) = e.team.cell(&e.team.me)?;
            let from = POINT { x: sx - col * small as i32, y: sy - row * small as i32 };
            Some((e.pour(c, k, (bx - from.x, by - from.y), small, self.skin.side, found.filter(|_| open))?, from))
        });
        if let Some((words, wide)) = words {
            let (here, there) = (POINT { x: was.right, y: was.bottom }, POINT { x: x + w - m, y: y + h - m });
            let edge = 2 * (crate::skin::SHADOW * k).round() as usize;
            let size = ((wide - edge) as f32 / k, (words.len() / wide - edge) as f32 / k);
            let s = Spring {
                sizes: crate::spring::Sizes { small: small as f32 / k, box_: size, bar: extra as f32 / k },
                mv: if from_bar { Move::OpenFromBar } else if open { Move::Open } else { Move::Shut },
                field: field.filter(|_| from_bar),
                begun: net::ms(),
                speed: if pour.is_some() { e.grp.set.speed } else { e.anim().speed } as f32 / 100.0,
                words,
                wide,
                ends: if open { (here, there) } else { (there, here) },
                k,
                eyes: e.eyes(),
                first,
                from,
                to,
                ready: false,
                settled: false,
                pour,
            };
            // its picture is up before the real window is emptied, so nothing blinks
            stage.spring(&s, s.begun, None, e.prefs.on_top)?;
            self.empty();
            self.spring = Some(s);
        }
        unsafe {
            let _ = SetWindowPos(self.h, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        }
        if self.spring.is_some() {
            self.empty();
        }
        ask.stay = open;
        if open {
            ask.over(self.h);
            // already typing: the keyboard stays where it is
            self.place_field(ask);
            // while the box springs open the field isn't seen, but what's typed already goes in
            ask.veil(self.spring.is_some());
            ask.show();
        } else {
            if ask.open {
                ask.close(true);
            }
            ask.veil(false);
        }
        self.redraw = true;
        Ok(())
    }
    /// Get the box ready to draw its own eyes: where the real ones rest, and where they are now.
    fn ready_eyes(&mut self, e: &Engine) {
        let side = self.chat.as_ref().map_or(1, |c| c.side(self.dpi));
        let Some(c) = &mut self.chat else { return };
        c.look = e.eyes();
        c.rest_px = e.eyes_at_rest(side, true);
        c.from_px = crate::spring::find(&e.screen.pm).filter(|_| e.screen.pm.width() as usize == side);
    }
    /// Play one of the box's animations, if the manners allow it now. `pieces` are the old words.
    fn play(&mut self, kind: Option<crate::acts::Kind>, pieces: Vec<crate::acts::Piece>, e: &Engine) {
        let Some(kind) = kind.filter(|_| may_move(&e.anim()) && self.spring.is_none()) else { return };
        // (a group has its own: play_together)
        if self.chat.as_ref().is_none_or(|c| !c.team.is_empty() || c.view != View::Chat || c.shove.is_some()) || !self.no_film() {
            return;
        }
        self.ready_eyes(e);
        if let Some(c) = &mut self.chat {
            c.act = Some(crate::acts::Run::new(kind, pieces));
            self.act_at = net::ms();
            self.redraw = true;
        }
    }
    /// There's no film in the box, or it was on its way out and is gone now.
    fn no_film(&mut self) -> bool {
        let Some(c) = &mut self.chat else { return true };
        c.film.take_if(|f| f.run.skipped());
        c.film.is_none()
    }
    /// Stop it where it is: the real eyes blink back.
    fn hush(&mut self, e: &mut Engine) {
        if let Some(c) = &mut self.chat {
            self.films.skip(c, net::ms());
            self.redraw |= c.film.is_some();
        }
        if e.batted.is_some_and(|b| b.skip) {
            (e.batted, self.redraw) = (None, true);
        }
        if self.chat.as_mut().and_then(|c| c.act.take()).is_some() {
            e.settle(false);
            self.redraw = true;
        }
        // (their eyes find their own way home)
        if self.chat.as_mut().is_some_and(|c| !c.grp.shoves() && c.grp.stop()) {
            self.pretend = None;
            self.redraw = true;
        }
    }
    /// Using it skips what's playing: that's a setting, and a group's is another one.
    fn skips(&self, e: &Engine) -> bool {
        // (one that waits for an answer can always be made a card)
        if self.chat.as_ref().is_some_and(|c| c.film.as_ref().is_some_and(|f| f.holds())) {
            return true;
        }
        if self.chat.as_ref().is_some_and(|c| !c.team.is_empty() && c.film.is_none()) { e.grp.set.skip } else { e.anim().skip }
    }
    /// What a group does together in its box, if there's room for it now. `asked`: from the app, so what's set there doesn't
    /// matter. False: it can't.
    fn play_together(&mut self, kind: crate::grp::Kind, how: crate::grp::shelf::How, pieces: Vec<crate::acts::Piece>, asked: bool, e: &Engine) -> bool {
        let may = (asked || e.grp.allows(kind, self.may)) && self.no_film();
        let Some(c) = self.chat.as_mut().filter(|c| may && self.spring.is_none() && c.held.drag.is_none() && !c.grp.shoves()) else { return false };
        c.rests = e.stands();
        if !c.stand().is_some_and(|s| crate::grp::boxed::fits(kind, &s)) {
            return false;
        }
        c.grp.start(kind, how, pieces, net::ms());
        self.redraw = true;
        true
    }
    /// One of these, whichever is its turn of those there's room for.
    fn one_together(&mut self, part: crate::grp::Part, from: &[u8], e: &mut Engine) -> Option<crate::grp::Kind> {
        let c = self.chat.as_mut().filter(|_| self.may && !e.calm())?;
        c.rests = e.stands();
        let s = c.stand()?;
        let l: Vec<u8> = from.iter().copied().filter(|n| crate::grp::boxed::fits((part, *n), &s)).collect();
        e.grp.picker.one_of(part, &l, &e.grp.set).map(|n| (part, n))
    }
    /// New Chat or Clear: the old words are knocked away.
    fn wipe(&mut self, new: bool, e: &mut Engine) {
        self.hush(e);
        let pieces = self.chat.as_ref().filter(|_| !e.log.is_empty()).map(|c| c.pieces()).unwrap_or_default();
        // (the same words as messages, for a film)
        let cut = self.chat.as_ref().filter(|c| !e.log.is_empty() && c.view == View::Chat && c.only.is_none()).map(|c| c.cut(false, true, false));
        if new {
            self.view(View::Chat);
            e.new_chat();
        } else {
            e.clear_chat();
        }
        let team = self.chat.as_ref().is_some_and(|c| !c.team.is_empty());
        let free = may_move(&e.anim()) && self.spring.is_none() && self.chat.as_ref().is_some_and(|c| c.shove.is_none() && !c.grp.shoves() && c.came.is_none());
        let id = self.picker.chance(if new { "new" } else { "clear" }, team, &e.anim()).filter(|_| free && !pieces.is_empty());
        // (a group has ways of its own too, and every one gets its turn as often)
        let ours = if team && !pieces.is_empty() { self.one_together(crate::grp::Part::Chat, &crate::grp::boxed::CLEARS, e) } else { None };
        if let Some(kind) = ours.filter(|_| id.is_none() || self.picker.roll((crate::grp::boxed::CLEARS.len() + crate::acts::pool(if new { "new" } else { "clear" }, true).len()) as u32) < crate::grp::boxed::CLEARS.len() as u32) {
            self.play_together(kind, Default::default(), pieces, false, e);
            return;
        }
        match id.map(|id| (id, crate::acts::older(id))) {
            Some((_, Some(kind))) => self.play(Some(kind), pieces, e),
            Some((id, None)) => {
                if let Some((c, cut)) = self.chat.as_mut().zip(cut) {
                    self.redraw |= self.films.wiped(c, e, id, cut);
                }
            }
            None => {}
        }
    }
    /// A reply has come: one for that, if it's time for one.
    fn after(&mut self, asked: &str, team: bool, e: &mut Engine) {
        let Some(id) = self.picker.after_reply(asked, team, &e.anim()) else { return };
        if let Some(kind) = crate::acts::older(id) {
            return self.play(Some(kind), vec![], e);
        }
        let may = may_move(&e.anim()) && self.spring.is_none() && !e.inbox.on() && self.drag.is_none();
        if let Some(c) = self.chat.as_mut().filter(|_| may) {
            self.redraw |= self.films.replied(c, e, id);
        }
    }
    /// The films: what's on goes on by one picture, and what comes next begins.
    fn film(&mut self, e: &mut Engine, dt: u64, now: u64, free: bool, letters: usize) {
        let may = self.film_may(e, now);
        let busy = self.spring.is_some() || self.closing || self.drag.is_some() || self.grip.is_some() || self.card.is_some() || e.batted.is_some() || e.inbox.on() || e.upd.on() || e.hidden;
        let Some(c) = &mut self.chat else {
            // (nobody can see them: they're not for later)
            link::NEWS.lock().unwrap().clear();
            return;
        };
        let r = crate::film::live::Room { now, dt: dt.min(100) as f64 / 1000.0, may, free: free && !busy, typing: letters > 0 };
        self.redraw |= self.films.step(c, e, &mut self.picker, r);
        // (the real eyes look straight ahead behind it, so that they can take over at any moment)
        e.hold |= c.film.is_some();
    }
    /// The manners for it; asked for only now and then.
    fn film_may(&mut self, e: &Engine, now: u64) -> bool {
        if self.film_may.is_none_or(|m| now.saturating_sub(m.1) > 500) {
            self.film_may = Some((may_move(&e.anim()), now));
        }
        self.film_may.is_some_and(|m| m.0)
    }
    /// Somebody's thanked, or a job has gone well: the rest clap. And with nothing going on for a while they do something of
    /// their own accord.
    fn clap(&mut self, e: &mut Engine, now: u64) {
        use crate::grp::{Part, boxed, shelf::How};
        let thanked = self.due.take().is_some_and(|q| crate::acts::thanks(&q));
        let well_done = std::mem::take(&mut e.well_done);
        if e.inbox.on() || self.chat.as_ref().is_some_and(|c| c.film.is_some()) {
            self.quiet_at = 0;
            return;
        }
        let Some(c) = self.chat.as_ref().filter(|c| c.grp.plays().is_none()) else { return };
        if thanked || well_done {
            let by = e.log.last().and_then(|x| x.who.as_ref()).filter(|_| thanked);
            let who = by.and_then(|w| c.team.iter().position(|m| m.0.id == *w)).or(c.team.iter().position(|m| m.1)).unwrap_or(0);
            self.play_together((Part::Chat, boxed::APPLAUSE), How { who, ..Default::default() }, vec![], false, e);
            return;
        }
        let every = e.grp.set.every as u64 * 60_000;
        if c.typed > 0 || c.grp.on() || c.view != View::Chat || self.quiet_at == 0 || self.drag.is_some() || self.grip.is_some() || self.card.is_some() {
            self.quiet_at = now + every * (70 + e.grp.picker.roll(60) as u64) / 100;
        } else if now >= self.quiet_at {
            self.quiet_at = 0;
            if let Some(kind) = self.one_together(Part::Chat, &boxed::QUIET, e) {
                self.play_together(kind, How { seed: dice(), ..Default::default() }, vec![], false, e);
            }
        }
    }
    /// What the group does in its box goes on by one picture.
    fn look_together(&mut self, e: &mut Engine, ask: &Ask, now: u64, dt: u64, sent: bool) {
        if now.saturating_sub(self.may_at) > 500 || self.may_at == 0 {
            (self.may_at, self.may) = (now, manners(e.grp.set.follow_windows, e.grp.set.still_full_screen));
        }
        let Some(c) = self.chat.as_mut().filter(|c| !c.team.is_empty() && self.spring.is_none()) else {
            (self.thought, self.quiet_at, self.pretend, self.guise, e.hold) = (None, 0, None, None, false);
            return;
        };
        c.rests = e.stands();
        self.guise = self.guise.take().filter(|g| !sent && now < g.1 + 1000);
        // (All Eyes On It, shown from the app: as if the one that's picked were asked something)
        let pretended = self.pretend.is_some();
        self.pretend = self.pretend.filter(|t| now.saturating_sub(*t) < 3500);
        let thinking = e.thinker().or(self.pretend.and(c.team.iter().position(|m| m.1)));
        let landed = self.thought.is_some() && thinking.is_none() && e.log.last().is_none_or(|x| !x.problem);
        self.thought = thinking;
        if c.film.is_some() {
            (e.hold, self.redraw) = (true, true);
            return;
        }
        let was = c.grp.on();
        let caret = (ask.open && ask.letters() > 0 && !e.wants_mic()).then(|| c.typing_at(ask.caret()));
        let mut set = e.grp.set.clone();
        if pretended {
            (set.on, set.parts) = (true, set.parts | 4);
            set.dislike[2] &= !1;
        }
        c.play_on(&crate::grp::boxed::Now { now, dt: dt.min(100) as f32 / 1000.0, set: &set, may: self.may, caret, sent, thinking, landed, batted: e.batted });
        // (their own faces look straight ahead behind it, so that they can take over at any moment)
        e.hold = c.grp.on();
        self.redraw |= was || c.grp.on();
    }
    /// What they show together, in the box: the shelf is the stage for it. Using the box, or something new to read in it, ends
    /// it at once.
    fn on_stage(&mut self, e: &mut Engine, ask: &Ask, now: u64) {
        let quiet = e.state() == "Ready" && (!ask.open || ask.letters() == 0) && self.drag.is_none() && self.grip.is_none() && self.card.is_none() && !e.hidden && !self.closing;
        let open = self.chat.as_ref().filter(|c| quiet && c.view == View::Chat && c.batted.is_none() && c.film.is_none() && self.spring.is_none());
        // (one Companion's own box can only have a big one)
        let on = open.is_some_and(|c| !c.team.is_empty() || e.inbox.big() || c.act.is_none() && c.shove.is_none());
        let clear = open.is_some_and(|c| c.may_be_filled());
        // (the text field is a window of its own, so the mouse is looked for here rather than waited for)
        let (at, b) = (cursor_pos(), self.body());
        let moved = at != std::mem::replace(&mut self.mouse, at) && (b.left..b.right).contains(&at.0) && (b.top..b.bottom).contains(&at.1);
        let news = e.news();
        let new = news != std::mem::replace(&mut self.news, news);
        if !on || !clear || moved || new || self.used_at == 0 {
            self.used_at = now;
        }
        e.around.alone = e.grp.set.big_box_now(now.saturating_sub(self.used_at));
        e.around.boxed = on && open.is_some_and(|c| c.grp.plays().is_none());
        if e.inbox.on() && (!on && e.inbox.stop() || self.used_at == now && e.inbox.make_way()) {
            e.upd.off = true;
        }
        let Some(c) = &mut self.chat else { return };
        let was = c.stage.is_some() || c.whole.is_some();
        (c.stage, c.whole) = (None, None);
        if e.inbox.big() {
            let (room, top) = c.whole_room(self.dpi);
            c.whole = e.inbox.picture_big(room, top, &c.whole_eyes(&e.team.me, self.dpi), now).cloned();
        } else if e.inbox.on() {
            let (w, h) = c.stage_room(self.dpi);
            c.stage = e.inbox.picture(w, h, now);
        }
        self.redraw |= was || c.stage.is_some() || c.whole.is_some();
    }
    /// Shown from the app: get to where it's done, then do it. False: not there yet.
    fn show_together(&mut self, kind: crate::grp::Kind, e: &mut Engine, ask: &mut Ask, stage: &mut Stage, now: u64) -> anyhow::Result<bool> {
        use crate::grp::{Part, boxed, shelf::How, side};
        if matches!(kind.0, Part::Idle | Part::Moves) {
            if self.chat.is_some() {
                self.set_chat(false, e, ask, stage)?;
            } else if ask.open {
                ask.close(true);
            } else if e.around.free && self.bar.out == 0.0 && e.team.hosting().is_some_and(|g| !g.open) {
                let team = e.team.clone();
                e.grp.start(kind, &team, None);
                return Ok(true);
            } else {
                e.stay();
            }
            return Ok(false);
        }
        let Some(c) = &self.chat else {
            self.set_chat(true, e, ask, stage)?;
            return Ok(false);
        };
        if c.grp.shoves() {
            return Ok(false);
        }
        let (many, picked) = (c.team.len().max(1), e.team.picked().and_then(|p| c.team.iter().position(|m| m.0.id == p.id)).unwrap_or(0));
        let ids: Vec<String> = c.team.iter().map(|m| m.0.id.clone()).collect();
        self.hush(e);
        if kind.0 == Part::Side {
            let opens = side::opens(kind.1);
            self.slide_to(if opens { 0.0 } else { SIDE_W }, e)?;
            e.prefs.side_bar = opens;
            self.play_together(kind, How::default(), vec![], true, e);
            return Ok(true);
        }
        self.view(View::Chat);
        if kind.1 == boxed::WATCH {
            self.pretend = Some(now);
            return Ok(true);
        }
        if kind.1 == boxed::CHOSEN {
            // (somebody else looks picked, and then that one again)
            if ids.len() > 1 {
                self.guise = Some((ids[(picked + 1) % many].clone(), now + 2600));
            }
            return Ok(true);
        }
        let pieces = self.chat.as_ref().filter(|_| boxed::CLEARS.contains(&kind.1)).map(|c| c.pieces()).unwrap_or_default();
        self.play_together(kind, How { seed: dice(), who: picked, ..How::default() }, pieces, true, e);
        Ok(true)
    }
    /// How things are round this one, for what a group does on the desktop. `clear`: only its face is showing.
    fn look_round(&mut self, e: &mut Engine, clear: bool, now: u64) {
        let b = self.body();
        let side = (b.right - b.left).max(1) as f32;
        let mid = ((b.left + b.right) as f32 / 2.0, (b.top + b.bottom) as f32 / 2.0);
        let dragged = self.drag.is_some_and(|d| d.2) && self.chat.is_none();
        let grouped = e.team.group().is_some();
        let held = dragged && !grouped && e.team.several();
        let way = |id: &str| {
            let m = e.team.get(id)?;
            let g = e.team.groups.iter().find(|g| g.cells.iter().any(|c| c.0 == id)).and_then(|g| e.team.get(&g.host)).unwrap_or(m);
            let (_, at, s) = sibling(id, g.size, g.edge)?;
            Some(((at.0 as f32 + s as f32 / 2.0 - mid.0) / side, (at.1 as f32 + s as f32 / 2.0 - mid.1) / side))
        };
        let other = if held {
            let near = self.near.as_ref().and_then(|n| n.lit.first()).map(|l| l.0.clone());
            match near.as_ref().and_then(|n| way(n)) {
                Some(w) => near.map(|n| (n, w, true)),
                None => e.team.list.iter().filter(|m| m.id != e.team.me).filter_map(|m| Some((m.id.clone(), way(&m.id)?, false))).min_by(|a, b| a.1.0.hypot(a.1.1).total_cmp(&b.1.0.hypot(b.1.1))),
            }
        } else {
            e.grp.carried().filter(|c| c.0 != e.team.me).and_then(|(id, by)| {
                let ours = by == e.team.me || !by.is_empty() && e.team.cell(by).is_some();
                Some((id.to_string(), way(id)?, ours))
            })
        };
        let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        let at = ((b.left - self.shook.0) as f32 * 480.0 / side, (b.top - self.shook.1) as f32 * 480.0 / side);
        let (here, a) = (if self.chat.is_some() { None } else { Some(crate::grp::update::live::Home { at: (b.left - self.shook.0, b.top - self.shook.1 + self.lift), side: b.right - b.left }) }, self.work_area());
        e.spot = crate::engine::Spot { tray: if now >= self.tray_at { self.tray_at = now + 3000; self.tray() } else { e.spot.tray }, here: here.unwrap_or(e.spot.here), dpi: self.dpi, area: (a.left, a.top, a.right, a.bottom), shown: clear && !e.hidden };
        let clear = clear && self.drag.is_none();
        e.around = crate::grp::live::Around { now, clock, may: self.may, clear, at, held, hauling: dragged && grouped, other, ..std::mem::take(&mut e.around) };
    }
    /// The guests that are here for what they're playing, each in a window of its own while it's there.
    fn guests(&mut self, l: Vec<(&str, Option<&Pic>, (i32, i32))>, able: bool, top: bool) {
        for (_, x) in self.guests.extract_if(.., |g| !able || !l.iter().any(|n| n.0 == g.0)) {
            // SAFETY: made below by this thread, and closed only here
            unsafe {
                let _ = DestroyWindow(x.h);
            }
        }
        for (id, pic, at) in l.into_iter().filter(|_| able) {
            let Some(pic) = pic else { continue };
            let i = match self.guests.iter().position(|g| g.0 == id) {
                Some(i) => i,
                None => {
                    let inst = HINSTANCE(unsafe { GetWindowLongPtrW(self.h, GWLP_HINSTANCE) } as *mut _);
                    // SAFETY: made and used by this thread only
                    let Ok(x) = (unsafe { Extra::new(inst, 3) }) else { continue }; // (it's only missing)
                    self.guests.push((id.into(), x));
                    self.guests.len() - 1
                }
            };
            let _ = self.guests[i].1.show(pic, at, None, top);
        }
    }
    /// What's outside their windows: the pill over one that says something, and the bubble they keep in the air.
    fn over_them(&mut self, e: &mut Engine, able: bool) -> anyhow::Result<()> {
        let k = self.dpi as f32 / 96.0;
        let b = self.body();
        let named = e.named.as_ref().map(|n| (n.0.clone(), n.1.saturating_sub(e.around.now)));
        if named.as_ref().is_some_and(|n| n.1 == 0) {
            e.named = None;
        }
        match e.grp.pill.as_ref().filter(|p| able && p.1 > 0.01) {
            _ if able && named.as_ref().is_some_and(|n| n.1 > 0) => {
                // (a task group has just started: its name, over the first of them)
                let (t, left) = named.unwrap();
                let p = bar::name(&t, k, (left as f32 / 300.0).min(1.0));
                let g = self.group_rect(e).unwrap_or(b);
                self.pill.show(&p, (g.left, g.top - p.h as i32 - (8.0 * k) as i32), None, e.prefs.on_top)?;
            }
            Some((t, a, up)) => {
                let p = bar::pill(t, k, *a);
                let at = ((b.left + b.right - p.w as i32) / 2, b.top - p.h as i32 - ((2.0 + 8.0 * up) * k) as i32);
                self.pill.show(&p, at, None, e.prefs.on_top)?;
            }
            None => self.pill.hide(),
        }
        let top = e.prefs.on_top;
        let now = e.around.now;
        e.guests.tick(crate::grp::update::guests::Style { dpi: self.dpi, lined: self.lined, bright: e.prefs.brightness }, now);
        // guests on their way are in one picture with what brings them: it's there before their windows go, and goes after
        // they're there
        let dim = |pm| bar::pic(&crate::skin::dimmed(pm, e.prefs.brightness));
        // (once a film or a game fills the screen, what's left of it isn't shown: they're in their places, or gone, after that)
        if let Some((pm, at)) = e.guests.air().filter(|_| able && self.may) {
            if e.guests.fresh(now) || !self.air.on {
                let _ = self.air.show(&bar::pic(pm), *at, None, top); // (it's only missing)
            }
            self.guests(e.guests.windows(now), able, top);
            return Ok(());
        }
        self.guests(e.guests.windows(now), able, top);
        // the bar under them all while they show an update
        if let Some((pm, at)) = Some(b.right - b.left).filter(|_| able && e.upd.on()).and_then(|s| e.upd.bar(&e.team.me, s as usize, now)) {
            return self.air.show(&dim(pm), at, None, top);
        }
        let g = self.group_rect(e).filter(|_| able && e.grp.outside(&e.team));
        let side = (b.right - b.left) as f32;
        let room = (side * 0.6).round();
        match g.and_then(|g| Some((g, e.grp.draw_outside(&e.team, side, room)?))) {
            Some((g, pm)) => self.air.show(&bar::pic(&pm), (g.left - room as i32, g.top - room as i32), None, e.prefs.on_top)?,
            None => self.air.hide(),
        }
        Ok(())
    }
    /// Shake or knock the window as far as what's playing says, or set it back.
    fn jolt(&mut self, e: &Engine, now: u64) {
        let v = match &self.chat {
            _ if self.drag.is_some() => {
                self.shook = (0, 0); // it's where the mouse has it
                return;
            }
            Some(c) if self.spring.is_none() && !c.team.is_empty() => c.grp.knock(),
            Some(c) if self.spring.is_none() => c.shove.map(|(how, t)| how.knock(t)).or_else(|| c.act.as_ref().map(|a| a.jolt())).unwrap_or_default(),
            // a game of the group's, on the desktop
            None if self.spring.is_none() && self.glide.is_none() => {
                let (v, wide) = (e.grp.shake(), (self.skin.w - 2 * self.skin.margin) as f32);
                // (and a job that needs somebody)
                let nudge = if animations() { e.nudged(now) * self.dpi as f32 / 96.0 } else { 0.0 };
                return self.jolt_to(((v.0 * wide + nudge).round() as i32, (v.1 * wide).round() as i32));
            }
            _ => (0.0, 0.0),
        };
        let k = self.dpi as f32 / 96.0;
        self.jolt_to(((v.0 * k).round() as i32, (v.1 * k).round() as i32));
    }
    fn jolt_to(&mut self, v: (i32, i32)) {
        if v != self.shook {
            let r = self.rect();
            self.move_to(r.left + v.0 - self.shook.0, r.top + v.1 - self.shook.1);
            self.shook = v;
        }
    }
    /// The side bar, a frame at a time: shoved open and shut by the eyes, or just sliding.
    fn side_bar(&mut self, goal: f32, dt: u64, now: u64, e: &mut Engine) -> anyhow::Result<()> {
        let Some((at, button)) = self.chat.as_ref().map(|c| (c.slide, c.stomp_on())) else { return Ok(()) };
        if let Some((how, _)) = self.chat.as_ref().and_then(|c| c.shove) {
            let t = now.saturating_sub(self.shove_at) as f32 / 1000.0 * e.anim().speed as f32 / 100.0;
            let shoved = how.at(t, &crate::acts::REST, button);
            let done = t >= how.length();
            if let Some(c) = &mut self.chat {
                c.shove = (!done).then_some((how, t));
            }
            let end = if how.opens() { SIDE_W } else { 0.0 };
            // (one that has moved has been drawn already)
            let still = !self.slide_to(if done { end } else { (shoved.out * SIDE_W).round() }, e)?;
            self.redraw |= still;
            if done {
                e.settle(false);
            }
        } else if let Some((out, ..)) = self.chat.as_ref().and_then(|c| c.grp.shoved()) {
            let still = !self.slide_to((out * SIDE_W).round(), e)?;
            self.redraw |= still;
        } else if at != goal {
            let a = e.anim();
            let film = self.chat.as_ref().is_some_and(|c| c.film.is_some());
            let whole = if goal > at { at == 0.0 } else { at == SIDE_W };
            let l: Vec<u8> = crate::grp::side::BUILT.iter().copied().filter(|n| crate::grp::side::opens(*n) == (goal > at)).collect();
            let how = if a.on && !film && may_move(&a) && whole && self.spring.is_none() && self.chat.as_ref().is_some_and(|c| c.team.is_empty()) { crate::acts::Shove::pick(goal > at, &mut self.picker, &a) } else { None };
            if self.chat.as_ref().is_some_and(|c| whole && !film && !c.team.is_empty()) && self.one_together(crate::grp::Part::Side, &l, e).is_some_and(|kind| {
                self.hush(e);
                self.play_together(kind, Default::default(), vec![], false, e)
            }) {
                // (it moves from the next picture on)
            } else if let Some(how) = how {
                self.hush(e);
                self.ready_eyes(e);
                if let Some(c) = &mut self.chat {
                    c.shove = Some((how, 0.0));
                }
                self.shove_at = now;
                self.redraw = true;
            } else {
                let step = if animations() { SIDE_W * dt.min(40) as f32 / 160.0 } else { SIDE_W };
                self.slide_to(if goal > at { (at + step).min(goal) } else { (at - step).max(goal) }, e)?;
            }
        }
        Ok(())
    }
    /// The little bar pops out or is pushed away, with the eyes doing it. Call it just after `set_typing`.
    fn bar_spring(&mut self, up: bool, extra: i32, field: Option<crate::skin::R>, e: &Engine, stage: &mut Stage, ask: &mut Ask) -> anyhow::Result<()> {
        let id = crate::acts::MOVES[if up { 7 } else { 8 }];
        if self.chat.is_some() || e.hidden || !may_move(&e.anim()) || !e.anim().plays("moves") || !e.anim().wants(id) || !unsafe { IsWindowVisible(self.h) }.as_bool() {
            return Ok(());
        }
        let k = self.dpi as f32 / 96.0;
        let small = self.skin.w - 2 * self.skin.margin;
        let face = e.screen.pm.clone();
        let found = crate::spring::find(&face);
        let inner = ((self.skin.w - self.skin.side) as f32 / 2.0 - self.skin.margin as f32, ((small - self.skin.side) as f32) / 2.0);
        let plain = (small as f32, small as f32);
        let tall = (small as f32, small as f32 + extra as f32);
        let (start, end) = if up { (plain, tall) } else { (tall, plain) };
        let from = found.map(|f| crate::spring::place(f, inner, start, k));
        let to = e.eyes_at_rest(self.skin.side, false).map(|f| crate::spring::place(f, inner, end, k));
        let first = crate::spring::First {
            mid: found.map_or(face.height() as f32 / 2.0, |f| (f[0].y + f[1].y) / 2.0),
            at: (start.0 - inner.0 - face.width() as f32, start.1 - inner.1 - face.height() as f32),
            pm: face,
        };
        let body = self.body();
        let here = POINT { x: body.right, y: body.bottom - if up { extra } else { 0 } };
        let mv = if up { Move::BarUp } else { Move::BarDown };
        let s = Spring {
            sizes: crate::spring::Sizes { small: small as f32 / k, box_: (small as f32 / k, small as f32 / k), bar: extra as f32 / k },
            mv,
            field,
            begun: net::ms(),
            speed: e.anim().speed as f32 / 100.0,
            words: vec![0],
            wide: 1,
            ends: (here, here),
            k,
            eyes: e.eyes(),
            first,
            from,
            to,
            ready: false,
            settled: false,
            pour: None,
        };
        stage.spring(&s, s.begun, None, e.prefs.on_top)?;
        self.empty();
        self.spring = Some(s);
        ask.veil(up);
        Ok(())
    }
    /// The typing bar's extra height and its field, from the small one's top left.
    fn bar_shape(skin: &Skin) -> (i32, Option<crate::skin::R>) {
        let m = skin.margin as f32;
        ((skin.body.h - skin.body.w).round() as i32, skin.field.map(|f| crate::skin::R { x: f.x - m, y: f.y - m, ..f }))
    }
    /// One of the group's cards, or its row in the side bar, was clicked: the next message goes to that one, and its chat shows.
    fn pick(&mut self, n: usize, again: bool, e: &mut Engine, ask: &mut Ask) {
        if let Some(id) = self.chat.as_ref().and_then(|c| c.team.get(n)).map(|m| m.0.id.clone()) {
            self.guise = None;
            e.pick(&id, again && self.chat.as_ref().is_some_and(|c| c.view == View::Chat));
            self.view(View::Chat);
            if let Some(c) = &mut self.chat {
                c.to_end();
            }
            ask.show();
        }
    }
    /// Copy the words that are marked.
    fn copy_marked(&mut self, ask: &Ask) {
        if let Some(t) = self.chat.as_ref().and_then(|c| c.marked()) {
            match ask.copy(&t) {
                Ok(()) => {
                    if let Some(c) = &mut self.chat {
                        c.held.marked = None;
                    }
                    self.redraw = true;
                }
                Err(e) => eprintln!("the clipboard is busy: {e}"),
            }
        }
    }
    /// Something pressed in the coding jobs: the side bar's, or on a job's page.
    fn job_tap(&mut self, t: crate::jobs::Tap, e: &mut Engine, ask: &mut Ask) {
        use crate::jobs::Tap;
        self.redraw = true;
        // (rows are looked up in what was drawn)
        let Some(drawn) = self.chat.as_ref().map(|c| (c.jobs.clone(), c.job_group().map(|g| g.id.clone()), c.view)) else { return };
        let (jobs, on_here, view) = drawn;
        let job = jobs.ui.job.clone();
        let group = jobs.ui.group.clone();
        // anything else that's pressed puts the list away, and ends a search
        if !matches!(t, Tap::Menu(_)) {
            e.jobs.ui.menu = None;
        }
        if t != Tap::Search && e.jobs.ui.finding {
            e.end_search();
            ask.search(false);
        }
        match t {
            Tap::Menu(p) => {
                e.jobs.ui.menu = if jobs.ui.menu == Some(p) { None } else { Some(p) };
                if e.jobs.models.is_empty() {
                    e.jobs_send(serde_json::json!({"op": "models"}));
                }
            }
            Tap::MenuShut => {}
            Tap::Choose(n) => {
                // (what's chosen is looked up in the list that was drawn)
                if let Some((key, v)) = jobs.chosen(n) {
                    let mut m = serde_json::json!({"op": "choose", "job": job});
                    m[key] = v.into();
                    e.jobs_send(m);
                }
            }
            Tap::Search => {
                e.jobs.ui.finding = true;
                ask.show();
            }
            Tap::Found(n) => {
                if let Some(h) = jobs.found.as_ref().and_then(|f| f.hits.get(n)) {
                    e.open_job(&h.job);
                    self.view(View::Job);
                    if let Some(c) = self.chat.as_mut() {
                        c.to_end();
                    }
                }
            }
            Tap::Chats => e.jobs.ui.tab = false,
            Tap::Tab => e.jobs.ui.tab = true,
            Tap::Groups => e.jobs.ui.group.clear(),
            Tap::Group(n) => {
                if let Some(g) = jobs.state.groups.get(n) {
                    e.jobs.ui.group = g.id.clone();
                    (e.jobs.ui.queued, e.jobs.ui.done) = (false, false);
                }
            }
            Tap::Job(n) => {
                if let Some(j) = jobs.group().and_then(|g| g.jobs.get(n)) {
                    e.open_job(&j.id);
                    self.view(View::Job);
                }
            }
            Tap::Open(n) => {
                if let Some((_, j)) = jobs.needs().get(n) {
                    e.open_job(&j.id);
                    e.jobs.ui.tab = true;
                    self.view(View::Job);
                    if let Some(c) = self.chat.as_mut() {
                        c.to_end();
                    }
                }
            }
            Tap::Queued => e.jobs.ui.queued ^= true,
            Tap::Done => e.jobs.ui.done ^= true,
            Tap::Notes => self.view(View::Notes),
            Tap::GroupChat => {
                e.jobs.ui.doing = false;
                self.view(View::Chat);
            }
            Tap::NewJob => {
                e.jobs.ui.own = None;
                self.view(View::JobNew);
                ask.show();
            }
            Tap::NewGroup | Tap::App => e.open_tasks(),
            Tap::Folder => e.jobs_send(serde_json::json!({"op": "folder", "group": group})),
            Tap::Next => e.jobs_send(serde_json::json!({"op": "next", "group": group})),
            Tap::Go => e.jobs_send(serde_json::json!({"op": "go", "job": job})),
            Tap::Cancel => e.jobs_send(serde_json::json!({"op": "cancel", "job": job})),
            Tap::Stop => e.jobs_send(serde_json::json!({"op": "stop", "job": job})),
            Tap::Answer(n, a) => {
                if a == 1 || !e.job_question_is_new() {
                    let a = ["allow", "deny", "all"][a.min(2) as usize];
                    e.jobs_send(serde_json::json!({"op": "answer", "job": job, "n": n, "answer": a}));
                }
            }
            Tap::Undo | Tap::UndoAnyway => {
                e.jobs.since = None;
                e.jobs.changes = None;
                e.jobs_send(serde_json::json!({"op": "undo", "job": job, "force": t == Tap::UndoAnyway}));
            }
            Tap::Changes => e.jobs_send(serde_json::json!({"op": "changes", "job": job})),
            Tap::Remove => {
                // (a job that changed files takes its Undo with it: that's asked twice)
                if jobs.open().is_some_and(|o| o.undo) && jobs.ui.sure != job {
                    e.jobs.ui.sure = job;
                } else {
                    e.jobs_send(serde_json::json!({"op": "remove", "job": job}));
                    self.view(View::Chat);
                }
            }
            Tap::First => e.jobs_send(serde_json::json!({"op": "first", "job": job})),
            Tap::Own(on) => {
                if view == View::Job {
                    e.jobs_send(serde_json::json!({"op": "own", "job": job, "on": on}));
                } else {
                    e.jobs.ui.own = Some(on);
                }
            }
            Tap::Doing(on) => {
                e.jobs.ui.doing = on && on_here.is_some();
                ask.show();
            }
            Tap::Send => {
                ask.enter();
                ask.show();
            }
        }
    }
    /// Show the chat, the list of them or one of them.
    fn view(&mut self, v: View) {
        if let Some(c) = &mut self.chat {
            c.show(v);
            self.redraw = true;
        }
    }
    /// Show this much of the side bar. The box itself stays where it is, unless there's no room to the left. True: that has
    /// moved it, and it's drawn.
    fn slide_to(&mut self, v: f32, e: &Engine) -> anyhow::Result<bool> {
        let r = self.rect();
        let Some(c) = &mut self.chat else { return Ok(false) };
        if c.slide == v {
            return Ok(false);
        }
        let was = c.window(self.dpi).0 as i32;
        c.slide = v;
        let (w, h) = c.window(self.dpi);
        self.sheet = Sheet::new(w, h)?;
        let left = self.work_area().left - self.margin();
        // where it would be if it hadn't been pushed right to fit
        let at = r.right - self.shift - w as i32;
        let x = at.max(left.min(r.right - self.shift - was));
        self.shift = x - at;
        self.paint_box(e, POINT { x, y: r.top });
        self.redraw = false;
        Ok(true)
    }
    /// Moved, resized and painted in one go: on its own, a move shows the old picture out of place.
    fn paint_box(&mut self, e: &Engine, at: POINT) {
        if let Some(c) = &mut self.chat {
            let ai = net::with(|s| s.ai().to_string());
            (c.now, c.only, c.before) = (e.chat_now(), e.only.clone(), e.before.clone());
            c.draw(&e.log, &e.screen.pm, e.state(), &ai, net::ms() / 350, self.dpi, &mut self.px);
        }
        self.sheet.show_at(self.h, &self.px, Some(at));
        self.redraw = true;
    }
    /// The size changed (an edge was dragged, or the screen's scale did). `edges`: those that move, as chat::Zone::Edge has
    /// them; the others stay put.
    fn size_chat(&mut self, size: (u16, u16), edges: u8, e: &Engine) -> anyhow::Result<()> {
        let r = self.rect();
        let Some(c) = &mut self.chat else { return Ok(()) };
        c.size = size;
        let (w, h) = c.window(self.dpi);
        self.sheet = Sheet::new(w, h)?;
        if edges & 5 != 0 {
            self.shift = 0; // it stays where it's put
        }
        let at = POINT { x: if edges & 1 != 0 { r.right - w as i32 } else { r.left }, y: if edges & 2 != 0 { r.bottom - h as i32 } else { r.top } };
        // (a group's faces go back to where they'd be from its corner)
        if self.home != (0, 0) {
            self.home = (self.home.0 + r.right - at.x - w as i32, self.home.1 + r.bottom - at.y - h as i32);
        }
        self.paint_box(e, at);
        Ok(())
    }
    /// The box's picture without its eyes, and how wide it is.
    fn words(&mut self, e: &Engine) -> Option<(Vec<u32>, usize)> {
        let c = self.chat.as_mut()?;
        let n = c.side(self.dpi) as u32;
        let mut black = tiny_skia::Pixmap::new(n, n)?;
        black.fill(tiny_skia::Color::BLACK);
        let ai = net::with(|s| s.ai().to_string());
        (c.now, c.cleared, c.name) = (e.chat_now(), e.just_cleared(), net::with(|s| s.called().to_string()));
        c.ask = (link::ALL_SET.lock().unwrap().clone(), e.armed);
        c.tray = e.tray.clone();
        c.linked(e);
        (c.only, c.before) = (e.only.clone(), e.before.clone());
        let px = c.without_eyes(&e.log, &black, e.state(), &ai, net::ms() / 350, self.dpi);
        Some((px, c.window(self.dpi).0))
    }
    /// Keep the words being typed over the box's field.
    fn place_field(&self, ask: &mut Ask) {
        if let Some(c) = &self.chat {
            let r = self.rect();
            let (x, y, w, h) = c.text_box(self.dpi);
            ask.follow((r.left + x, r.top + y, w, h), self.dpi);
        }
    }
    fn move_to(&self, x: i32, y: i32) {
        unsafe {
            let _ = SetWindowPos(self.h, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
    fn work_area(&self) -> RECT {
        unsafe {
            let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST), &mut mi);
            mi.rcWork
        }
    }
    /// The window's picture as it is now, with its size.
    fn picture(&mut self, e: &Engine) -> (Vec<u32>, usize, usize) {
        if let Some(c) = &self.chat {
            let (w, h) = c.window(self.dpi);
            return (if self.px.len() == w * h { self.px.clone() } else { vec![0; w * h] }, w, h);
        }
        self.skin.tint = e.tint;
        let px = self.skin.compose(&e.screen.pm, e.prefs.brightness).to_vec();
        (px, self.skin.w, self.skin.h)
    }
    /// Start for the tray (`goal` 1) or out of it (0), or turn round if it's on its way already.
    fn genie(&mut self, was: Option<Genie>, goal: f32, now: u64, e: &Engine) -> Genie {
        let (px, w, h) = self.picture(e);
        let r = self.rect();
        let path = genie::Path::new((r.left as f32, r.top as f32, w as f32, h as f32), self.tray(), self.dpi as f32 / 96.0);
        Genie { path, p: was.map_or(1.0 - goal, |g| g.p), goal, was: now, landed: None, show: false, px, w, h }
    }
    /// Where the tray's icons are on the window's own screen.
    fn tray(&self) -> (f32, f32) {
        let k = self.dpi as f32 / 96.0;
        unsafe {
            let here = MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST);
            let place = |h: HWND| {
                let mut r = RECT::default();
                (GetWindowRect(h, &mut r).is_ok() && r.right > r.left && r.bottom > r.top && MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) == here).then_some(r)
            };
            if let Ok(bar) = FindWindowW(w!("Shell_TrayWnd"), None) {
                if let Some(r) = FindWindowExW(Some(bar), None, w!("TrayNotifyWnd"), None).ok().and_then(place) {
                    // the icons are at its near end, before the clock
                    return ((r.left as f32 + 22.0 * k).min(r.right as f32), (r.top + r.bottom) as f32 / 2.0);
                }
            }
            // another screen has a taskbar with only a clock, or none
            let mut h = HWND::default();
            while let Ok(n) = FindWindowExW(None, Some(h).filter(|h| !h.is_invalid()), w!("Shell_SecondaryTrayWnd"), None) {
                if let Some(r) = place(n) {
                    return (r.right as f32 - 70.0 * k, (r.top + r.bottom) as f32 / 2.0);
                }
                h = n;
            }
            let a = self.work_area();
            (a.right as f32 - 90.0 * k, a.bottom as f32 - 2.0)
        }
    }
    /// Nothing in the real window, while its picture is shown by the other one.
    fn empty(&self) {
        self.sheet.show(self.h, &vec![0; self.sheet.w * self.sheet.h]);
    }
    /// Its middle must be on a screen; if not (a monitor was unplugged, or it was dragged off the
    /// edge), it comes back to the nearest one. `corner`: go to the bottom right, where it starts.
    fn keep_on_screen(&self, corner: bool) {
        let r = self.rect();
        let c = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
        let seen = unsafe { !MonitorFromPoint(c, MONITOR_DEFAULTTONULL).is_invalid() };
        if seen && !corner {
            return;
        }
        let a = self.work_area();
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if corner {
            let m = 16 - self.margin();
            self.move_to(a.right - w - m, a.bottom - h - m);
        } else {
            self.move_to(r.left.clamp(a.left, (a.right - w).max(a.left)), r.top.clamp(a.top, (a.bottom - h).max(a.top)));
        }
    }
    /// Draw at a new size, keeping its middle where it was.
    fn resize(&mut self, size: u16) -> anyhow::Result<()> {
        let r = self.rect();
        let skin = self.new_skin(size, self.typing);
        let sheet = Sheet::new(skin.w, skin.h)?;
        let (w, h) = (skin.w as i32, skin.h as i32);
        let (x, y) = ((r.left + r.right - w) / 2, (r.top + r.bottom - h) / 2);
        if let Some((gx, gy, _)) = &mut self.drag {
            *gx = *gx * w / (r.right - r.left).max(1);
            *gy = *gy * h / (r.bottom - r.top).max(1);
        }
        (self.skin, self.sheet) = (skin, sheet);
        unsafe {
            let _ = SetWindowPos(self.h, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        }
        self.redraw = true;
        Ok(())
    }
    /// Show or put away the field along the bottom. The rest stays where it is, unless there's no
    /// room below: then it all moves up, and back down again after.
    fn set_typing(&mut self, on: bool, size: u16) -> anyhow::Result<()> {
        if on == self.typing {
            return Ok(());
        }
        let r = self.rect();
        let skin = self.new_skin(size, on);
        let sheet = Sheet::new(skin.w, skin.h)?;
        let h = skin.h as i32;
        let y = if on {
            let m = self.skin.margin as i32; // its shadow may go off the screen
            let y = r.top.min(self.work_area().bottom + m - h);
            // only when that's what puts it off the bottom: it may have been left partly off on purpose
            self.lift = if r.bottom - m <= self.work_area().bottom { r.top - y } else { 0 };
            r.top - self.lift
        } else {
            r.top + std::mem::take(&mut self.lift)
        };
        (self.skin, self.sheet, self.typing) = (skin, sheet, on);
        unsafe {
            let _ = SetWindowPos(self.h, None, r.left, y, self.skin.w as i32, h, SWP_NOZORDER | SWP_NOACTIVATE);
        }
        self.redraw = true;
        Ok(())
    }
    /// Where the typed words go, on the desktop.
    fn text_box(&self) -> Option<(i32, i32, i32, i32)> {
        let r = self.rect();
        self.skin.text_box().map(|(x, y, w, h)| (r.left + x, r.top + y, w, h))
    }
    /// Open the field and take the keyboard.
    fn type_here(&mut self, ask: &mut Ask, e: &mut Engine, stage: &mut Stage) -> anyhow::Result<()> {
        self.upd_home(e)?;
        if e.team.hosting().is_some() {
            self.ask_bar(ask, e);
            return Ok(());
        }
        ask.over(self.h);
        let fresh = !self.typing;
        self.set_typing(true, e.size())?;
        if let Some(b) = self.text_box() {
            ask.follow(b, self.dpi);
        }
        ask.show();
        if fresh {
            let (extra, field) = Shell::bar_shape(&self.skin);
            self.bar_spring(true, extra, field, e, stage, ask)?;
        }
        Ok(())
    }
    /// Clicked twice: into the chat box, from the face or from the little bar.
    fn open_box(&mut self, e: &mut Engine, ask: &mut Ask, stage: &mut Stage) -> anyhow::Result<()> {
        // the bar was only on its way out: that was the first click, so it opens straight from the face
        if self.spring.as_ref().is_some_and(|s| s.mv == Move::BarUp) {
            self.spring = None;
            self.set_typing(false, e.size())?;
        }
        self.clicked = 0;
        self.set_chat(true, e, ask, stage)
    }
    fn on_top(&self, on: bool) {
        unsafe {
            let _ = SetWindowPos(self.h, Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
    fn set_cursor(&self, hit: Hit) {
        let id = match hit {
            Hit::Border => IDC_SIZEALL,
            Hit::Field | Hit::Words => IDC_IBEAM,
            Hit::Link | Hit::Stop => IDC_HAND,
            Hit::Edge(1 | 4) => IDC_SIZEWE,
            Hit::Edge(2 | 8) => IDC_SIZENS,
            Hit::Edge(3 | 12) => IDC_SIZENWSE,
            Hit::Edge(_) => IDC_SIZENESW,
            _ => IDC_ARROW,
        };
        unsafe {
            if let Ok(c) = LoadCursorW(None, id) {
                CURSOR.with(|x| x.set(c));
            }
        }
    }
}

const M_CHAT: usize = 1;
const M_TOP: usize = 2;
const M_WAKE: usize = 3;
const M_APP: usize = 4;
const M_HIDE: usize = 5;
const M_ASK: usize = 6;
const M_TUCK: usize = 7;
const M_BOX: usize = 8;
const M_CLEAR: usize = 9;
const M_LEAVE: usize = 10;
const M_SIZE: usize = 11;
const M_SAVE: usize = 40;
const M_END: usize = 41;
const M_CLOSE: usize = 42;
const M_SHUT: usize = 43;
/// (the last: there's one for each task group)
const M_TASK: usize = 100;

/// The right-click menu. Windows runs it, so the face waits while it's open.
fn menu(h: HWND, p: &Prefs, chat: bool, t: &crate::team::Team) -> usize {
    unsafe {
        let (Ok(m), Ok(sizes)) = (CreatePopupMenu(), CreatePopupMenu()) else { return 0 };
        let tick = |on: bool| if on { MF_STRING | MF_CHECKED } else { MF_STRING };
        let add = |m: HMENU, f: MENU_ITEM_FLAGS, id: usize, t: &str| {
            let t = wide(t);
            let _ = AppendMenuW(m, f, id, PCWSTR(t.as_ptr()));
        };
        for (i, (n, name)) in SIZES.iter().enumerate() {
            add(sizes, tick(*n == p.size), M_SIZE + i, name);
        }
        let phrase = net::with(|s| s.wake_phrase.clone());
        let phrase = if phrase.is_empty() { "Hey Desk bot".into() } else { phrase.replace('&', "&&") };
        add(m, MF_STRING, M_BOX, if chat { "Back to the Small One" } else { "Open the Conversation" });
        let guest = t.guest().is_some();
        if !chat {
            add(m, MF_STRING, M_ASK, "Type a Question");
        }
        if !guest {
            add(m, MF_STRING, M_CHAT, "New Chat");
        }
        if chat {
            add(m, MF_STRING, M_CLEAR, "Clear the Chat");
        }
        if t.group().is_some() {
            add(m, MF_STRING, M_LEAVE, "Leave the Group");
        }
        let (save, tasks) = (t.group().is_some() && t.task.is_none(), (!t.tasks.is_empty()).then(|| CreatePopupMenu().ok()).flatten());
        if save || tasks.is_some() {
            add(m, MF_SEPARATOR, 0, "");
        }
        if save {
            add(m, MF_STRING, M_SAVE, "Save as Task Group\u{2026}");
        }
        if let Some(l) = tasks {
            for (i, g) in t.tasks.iter().enumerate() {
                add(l, if g.on { MF_STRING | MF_CHECKED | MF_GRAYED } else { MF_STRING }, M_TASK + i, &g.name.replace('&', "&&"));
            }
            add(m, MF_POPUP, l.0 as usize, "Start a Task Group");
        }
        if let Some(g) = &t.task {
            add(m, MF_STRING, M_END, &format!("End {}", g.name.replace('&', "&&")));
        }
        add(m, MF_SEPARATOR, 0, "");
        add(m, MF_POPUP, sizes.0 as usize, "Size");
        add(m, tick(p.on_top), M_TOP, "Always on top");
        if p.mic != "bot" {
            add(m, tick(p.wake), M_WAKE, &format!("Listen for \"{phrase}\""));
        }
        let tuck = t.guest().and_then(|g| t.get(&g.host)).map_or(p.tuck, |m| m.tuck);
        add(m, tick(tuck), M_TUCK, &format!("Hide until I say \"{phrase}\""));
        add(m, MF_SEPARATOR, 0, "");
        add(m, MF_STRING, M_APP, "Open the DeskBudai App");
        add(m, MF_STRING, M_HIDE, "Minimise to the Tray");
        // switched off until it's switched on again in the app (`list` is empty when there's only the one)
        add(m, MF_SEPARATOR, 0, "");
        if let Some(me) = t.get(&t.me).filter(|_| t.several()) {
            add(m, MF_STRING, M_CLOSE, &format!("Close {}", me.name.replace('&', "&&")));
            add(m, MF_STRING, M_SHUT, "Shut Down All Companions");
        } else {
            add(m, MF_STRING, M_SHUT, "Shut Down the Companion");
        }
        // a menu only closes on a click elsewhere if its window is in front, so step in front for a
        // moment and give the place back afterwards
        let front = GetForegroundWindow();
        let _ = SetForegroundWindow(h);
        let (x, y) = cursor_pos();
        let picked = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, x, y, None, h, None);
        let _ = DestroyMenu(m);
        if !front.is_invalid() && front != h {
            let _ = SetForegroundWindow(front);
        }
        picked.0 as usize
    }
}

fn tell_app(p: &Prefs) {
    let mut m = p.to_json();
    m["t"] = "desk_state".into();
    m["mics"] = audio::MICS.lock().map(|l| l.clone()).unwrap_or_default().into();
    m["mic_test"] = audio::TEST.load(Relaxed).into();
    net::send(net::Cmd::Raw(m.to_string()));
}

pub fn run(o: Opts) -> anyhow::Result<()> {
    let prefs = Prefs::load(&o.state);
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = w!("DeskBudaiDesktop");
        let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, lpszClassName: class, ..Default::default() };
        if RegisterClassW(&wc) == 0 {
            anyhow::bail!("can't make the window: {:?}", GetLastError());
        }
        let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | if prefs.on_top { WS_EX_TOPMOST } else { WINDOW_EX_STYLE(0) };
        let bc = w!("DeskBudaiBubble");
        let wb = WNDCLASSW { lpfnWndProc: Some(bubble_proc), hInstance: inst, lpszClassName: bc, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() };
        if RegisterClassW(&wb) == 0 {
            anyhow::bail!("can't make the speech bubbles: {:?}", GetLastError());
        }
        // (they were showing the update together: it's back where it was for that, and goes home later)
        let seat = o.seat.filter(|_| prefs.pos.is_some());
        let (x, y) = seat.map(|s| s.0).or(prefs.pos).unwrap_or((0, 0));
        let size = seat.map_or(prefs.size, |s| s.2);
        let title = wide(&crate::team::title(&o.id));
        let h = CreateWindowExW(ex, class, PCWSTR(title.as_ptr()), WS_POPUP, x, y, 100, 100, None, None, Some(inst), None)?;
        let dpi = GetDpiForWindow(h).max(72);
        let skin = Skin::new(size, dpi, false, prefs.edge);
        let sheet = Sheet::new(skin.w, skin.h)?;
        let bh = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST, bc, w!("DeskBudai says"), WS_POPUP, 0, 0, 10, 10, None, None, Some(inst), None)?;
        let mut bub = Bubbles { h: bh, sheet: None, drawn: None, at: (0, 0), scroll: 0, most: 0, links: vec![] };
        let sc = w!("DeskBudaiStage");
        let ws = WNDCLASSW { lpfnWndProc: Some(stage_proc), hInstance: inst, lpszClassName: sc, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() };
        if RegisterClassW(&ws) == 0 {
            anyhow::bail!("can't make the second window: {:?}", GetLastError());
        }
        let st = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, sc, w!("DeskBudai plays"), WS_POPUP, 0, 0, 10, 10, None, None, Some(inst), None)?;
        let xc = w!("DeskBudaiExtra");
        let wx = WNDCLASSW { lpfnWndProc: Some(extra_proc), hInstance: inst, lpszClassName: xc, hCursor: LoadCursorW(None, IDC_HAND)?, ..Default::default() };
        if RegisterClassW(&wx) == 0 {
            anyhow::bail!("can't make the group's bar: {:?}", GetLastError());
        }
        let extra = [Extra::new(inst, 1)?, Extra::new(inst, 2)?, Extra::new(inst, 3)?, Extra::new(inst, 3)?, Extra::new(inst, 3)?];
        let extra_h: Vec<HWND> = extra.iter().map(|x| x.h).collect();
        let [bar_win, clip, land, pill, air] = extra;
        let mut stage = Stage { h: st, sheet: None, px: vec![], on: false };
        // it's remembered by the corner of the black part, whether or not there's a shadow round it
        let (x, y) = (x - skin.margin as i32, y - skin.margin as i32);
        let _ = SetWindowPos(h, None, x, y, skin.w as i32, skin.h as i32, SWP_NOZORDER | SWP_NOACTIVATE);
        let mut sh = Shell { h, dpi, skin, sheet, drag: None, v: (0.0, 0.0), was: (0, 0, 0), touch: None, click: None, redraw: true, typing: false, lift: 0, lined: prefs.edge, chat: None, closing: false, shift: 0, slid: 0, copied: None, picking: false, finding: false, data_at: 0, px: vec![], picker: crate::acts::Picker::new(net::ms()), films: Default::default(), film_may: None, act_at: 0, shove_at: 0, shook: (0, 0), waiting: None, due: None, grip: None, edge_at: 0, pull: None, clicked: 0, spring: None, shape: Shape::default(), under: false, near: None, land, bar: BarAt { win: bar_win, out: 0.0, drawn: None, at: (0, 0), left: 0, still: 0, told: false }, clip, seam: None, broken: None, press: None, let_go: None, glide: None, snapped: None, falls: false, placed: false, home: (0, 0), card: None, card_at: 0, held: None, told_open: false, alert: false, pill, air, cells: vec![], may: true, may_at: 0, tray_at: 0, guests: vec![], thought: None, quiet_at: 0, used_at: 0, mouse: (0, 0), news: Default::default(), pretend: None, guise: None, away: None, whole: false, told_x: None };
        sh.keep_on_screen(prefs.pos.is_none());
        // a new one starts beside those that are out already
        if prefs.pos.is_none() && o.nth > 0 {
            let (r, a) = (sh.rect(), sh.work_area());
            let step = r.right - r.left - 2 * sh.margin() + 12 * dpi as i32 / 96;
            let row = ((a.right - a.left) / step).max(1);
            let n = o.nth as i32;
            sh.move_to(r.left - n % row * step, (r.top - n / row * step).max(a.top));
        }
        sh.set_cursor(Hit::Out);
        link::start(o.port, o.token, o.id);
        audio::start();
        let mut ask = Ask::new(inst, h)?;
        let mut notes = Stickies::new(inst)?;
        let home = prefs.pos.map(|at| crate::grp::update::live::Home { at, side: crate::skin::measures(prefs.size, dpi, prefs.edge).0 });
        let mut e = Engine::new(prefs);
        e.manners = manners;
        if let (Some((at, side, size)), Some(home)) = (seat, home) {
            e.upd = crate::grp::update::live::Upd::waits(at, (size, side), home, net::ms());
        }
        e.chats = crate::chats::Store::load(o.chats);
        e.group_chats = o.group_chats;
        timeBeginPeriod(1);
        let r = main_loop(&mut sh, &mut e, &mut ask, &mut bub, &mut stage, &mut notes, &o.state);
        timeEndPeriod(1);
        if let Some(h) = e.upd.home() {
            e.prefs.pos = Some(h.at); // (it's not where it belongs just now)
        } else if sh.chat.is_none() {
            let p = sh.body();
            e.prefs.pos = Some((p.left, p.top + sh.lift));
        }
        e.prefs.save(&o.state);
        e.chats.save();
        let _ = DestroyWindow(st);
        for h in extra_h {
            let _ = DestroyWindow(h);
        }
        let _ = DestroyWindow(bh);
        let _ = DestroyWindow(h);
        r
    }
}

fn main_loop(sh: &mut Shell, e: &mut Engine, ask: &mut Ask, bub: &mut Bubbles, stage: &mut Stage, notes: &mut Stickies, state: &std::path::Path) -> anyhow::Result<()> {
    let mut saved = e.prefs.clone();
    let mut changed: Option<u64> = None;
    let mut shown = false;
    let mut online = false;
    let mut mics: Vec<String> = vec![];
    let mut test_was = 0u8;
    let mut last_chat = None;
    let mut play_next: Option<crate::acts::Kind> = None;
    // an opening or shutting asked for from the app (link::Req::move_play), until it can start
    let mut preview: Option<u8> = None;
    // the same for one of a group's
    let mut showing: Option<(crate::grp::Kind, u64)> = None;
    let mut genie: Option<Genie> = None;
    // told to close: it goes into the tray first
    let mut leaving = false;
    let mut bye: Option<Bye> = None;
    // the size, line and outline its window was made for
    let mut looked = (e.size(), e.edge(), Shape::default());
    loop {
        let begun = std::time::Instant::now();
        unsafe {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT {
                    return Ok(());
                }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        let now = net::ms();
        while let Some(ev) = EVS.with(|q| q.borrow_mut().pop_front()) {
            // on their way home again, or with skipping switched off: this one is home at once, and the click is for it
            if matches!(ev, Ev::Down(..)) && e.upd.on() && !e.upd.aside() && (e.upd.leaving(now) || e.upd.shown() && !e.grp.set.skip) {
                sh.upd_home(e)?;
            }
            match ev {
                // starting up or shutting down: a click is only to skip it
                Ev::Down(..) if e.face.show().is_some() => {
                    if e.prefs.show.skip {
                        e.face.end_show(now);
                    }
                }
                // they're showing something together: a click sends them all home
                Ev::Down(..) if e.upd.on() && !e.upd.aside() => {
                    e.upd.off = true;
                }
                Ev::Down(x, y) => {
                    sh.used_at = 0;
                    unsafe { SetCapture(sh.h) };
                    if e.inbox.stop() {
                        e.upd.off = true;
                    }
                    // (a film's own buttons don't skip it)
                    if let Some(c) = sh.chat.as_mut() {
                        if let Zone::FilmTap(i) = c.hit(x, y) {
                            sh.films.press(i, c, e);
                            sh.redraw = true;
                            continue;
                        }
                    }
                    // a click skips whatever's playing; in a film that's all it does, as nothing is where it was
                    let film = sh.chat.as_ref().is_some_and(|c| c.hit(x, y) == Zone::Film);
                    if sh.skips(e) {
                        sh.hush(e);
                    }
                    if film {
                        continue;
                    }
                    if let Some(z) = sh.chat.as_ref().map(|c| c.hit(x, y)) {
                        // (a click anywhere else shuts the list of screens)
                        if let Some(c) = sh.chat.as_mut().filter(|_| z != Zone::SendTo) {
                            c.menu = false;
                        }
                        if let Some(c) = sh.chat.as_mut().filter(|_| z != Zone::Tasks) {
                            c.tasks.2 = false;
                        }
                        // (and the one under Ask Another; what's marked is let go of)
                        let another = sh.chat.as_mut().and_then(|c| {
                            if z != Zone::CopyMarked {
                                c.held.marked = None;
                            }
                            c.held.another.take()
                        });
                        sh.redraw = true;
                        match z {
                            Zone::Header => {
                                sh.shift = 0; // it stays where it's put
                                sh.drag = Some((x, y, false));
                                let r = sh.rect();
                                (sh.was, sh.v) = ((r.left, r.top, now), (0.0, 0.0));
                            }
                            // like holding the face
                            // in Intercom, holding the microphone records a voice note
                            Zone::Mic if sh.chat.as_ref().is_some_and(|c| c.view.intercom()) => {
                                if sh.chat.as_ref().is_some_and(|c| matches!(c.view, View::Person | View::Picks)) {
                                    e.note();
                                } else {
                                    e.pass("Pick someone first".into());
                                }
                            }
                            Zone::Intercom => sh.view(if sh.chat.as_ref().is_some_and(|c| c.view.intercom()) { View::Chat } else { View::People }),
                            Zone::People => sh.view(View::People),
                            Zone::Announce | Zone::Person(_) => {
                                let id = if let Zone::Person(i) = z { sh.chat.as_ref().and_then(|c| c.mail.people.get(i)).map(|p| p.id.clone()) } else { Some("all".into()) };
                                if let Some(id) = id {
                                    crate::mail::open(&id);
                                    sh.view(View::Person);
                                    ask.show();
                                }
                            }
                            Zone::Picks => sh.view(View::Picks),
                            Zone::Tick(i) => {
                                if let Some(t) = sh.chat.as_ref().and_then(|c| c.mail.send.as_ref()?.ticks.get(i)) {
                                    crate::mail::tell("tick", &t.k, "");
                                }
                            }
                            Zone::Alert => {
                                sh.alert = ask.enter();
                                if !sh.alert {
                                    e.pass("Type the message first".into());
                                    ask.show();
                                }
                            }
                            Zone::PlayNote(i) => {
                                if let Some(m) = sh.chat.as_ref().and_then(|c| c.mail.msgs.get(i)) {
                                    crate::mail::tell("play", &m.id, "");
                                }
                            }
                            Zone::MailTap(i) => {
                                let m = e.letter();
                                if let Some((b, _)) = m.btn.get(i) {
                                    e.answer_mail(m.n, b);
                                }
                            }
                            Zone::MailShut => e.answer_mail(e.letter().n, ""),
                            Zone::NewsTap(i) => {
                                if let Some(c) = sh.chat.as_mut() {
                                    sh.films.press_card(Some(i), c);
                                }
                            }
                            Zone::NewsShut => {
                                if let Some(c) = sh.chat.as_mut() {
                                    sh.films.press_card(None, c);
                                }
                            }
                            Zone::FilmTap(_) | Zone::Film => {}
                            Zone::Jobs(t) => sh.job_tap(t, e, ask),
                            Zone::Stop => e.stop(),
                            // (it may have been meant for the film that was over it a moment ago)
                            Zone::Allow(true) if sh.films.just_skipped(net::ms()) => {}
                            Zone::Allow(yes) => e.allow(yes),
                            Zone::Pick(i) => e.choose_card(i),
                            Zone::Made(id, what) => e.made(id, what),
                            Zone::Speak => e.speak_all(),
                            Zone::Hush => e.hush(),
                            Zone::Again(i) => e.ask_again(i),
                            Zone::Edit(i) => {
                                if let Some(q) = e.question(i) {
                                    e.tray.list = e.pics_of(i);
                                    ask.put(&q);
                                    ask.show();
                                }
                            }
                            Zone::Another(i) => {
                                if let Some(c) = sh.chat.as_mut().filter(|_| another != Some(i)) {
                                    c.held.another = Some(i);
                                }
                            }
                            Zone::AskThem(n) => {
                                let id = sh.chat.as_ref().and_then(|c| c.now.others.get(n)).map(|o| o.0.clone());
                                if let Some((i, id)) = another.zip(id) {
                                    e.ask_another(i, &id);
                                }
                            }
                            Zone::CopyMarked => sh.copy_marked(ask),
                            Zone::Face | Zone::Mic => (sh.touch, e.held_here) = (Some((240, 260)), false),
                            Zone::Member(n) => {
                                let (cx, cy) = cursor_pos();
                                (sh.card, sh.card_at, sh.held) = (Some((n, cx, cy)), now, None);
                            }
                            Zone::Field => {
                                if e.jobs.ui.finding {
                                    e.end_search();
                                    ask.search(false);
                                }
                                ask.show()
                            }
                            Zone::Plus => pics::pick(sh.h),
                            Zone::PicOff(i) => e.drop_pic(i),
                            // (with the list of chats open the field is for searching)
                            Zone::SendPics => {
                                if !ask.enter() {
                                    ask.show();
                                    ask.enter();
                                }
                            }
                            Zone::Eyes(local) => {
                                e.look_by(!local);
                                ask.show();
                            }
                            Zone::New => sh.wipe(true, e),
                            Zone::Side => e.prefs.side_bar = !e.prefs.side_bar,
                            Zone::ThisChat | Zone::Back => {
                                e.everyone();
                                sh.view(View::Chat);
                            }
                            Zone::Whose(n) => sh.pick(n, false, e, ask),
                            Zone::Open(id) => {
                                sh.view(View::One(id));
                                if let Some(c) = sh.chat.as_ref() {
                                    sh.films.opened(c, e, &mut sh.picker, id, View::One(id), now);
                                }
                            }
                            Zone::History => sh.view(View::List),
                            Zone::Carry(id) => {
                                e.carry_on(id);
                                sh.view(View::Chat);
                                if let Some(c) = sh.chat.as_ref() {
                                    sh.films.opened(c, e, &mut sh.picker, id, View::Chat, now);
                                }
                            }
                            // twice, so that one stray click doesn't lose a chat
                            Zone::Delete(id) => {
                                if sh.chat.as_ref().is_some_and(|c| c.sure == Some(id)) {
                                    e.delete_chat(id);
                                    sh.view(View::List);
                                } else if let Some(c) = sh.chat.as_mut() {
                                    c.sure = Some(id);
                                }
                                sh.redraw = true;
                            }
                            Zone::Clear => sh.wipe(false, e),
                            Zone::Undo => e.undo_clear(),
                            Zone::Close => sh.set_chat(false, e, ask, stage)?,
                            Zone::Steps(i) => e.unfold(i),
                            // Ask All AIs: with something typed it's asked at once, else the next question is
                            Zone::AskAll => {
                                if ask.enter() {
                                    e.arm(true);
                                } else {
                                    e.arm(!e.armed);
                                    ask.show();
                                }
                            }
                            Zone::Compare => e.compare(),
                            Zone::SendTo => {
                                if let Some(c) = sh.chat.as_mut() {
                                    c.menu = !c.menu;
                                }
                            }
                            Zone::Send(i) => e.send_chat(i),
                            Zone::Tasks => {
                                if let Some(c) = sh.chat.as_mut() {
                                    c.tasks.2 = !c.tasks.2;
                                }
                            }
                            Zone::Task(i) => e.task(i),
                            Zone::EndTask => e.task_do("end"),
                            Zone::EditTasks => e.task_do("edit"),
                            Zone::KeepIt => {
                                e.keep_page();
                                sh.set_chat(false, e, ask, stage)?;
                            }
                            Zone::SendBack => e.send_back(),
                            Zone::Hear(i, n) => e.hear_one(i, n, false),
                            Zone::CarryOn(i, n) => e.hear_one(i, n, true),
                            Zone::Each(i) => e.show_each(i),
                            Zone::Copy(i, n) => {
                                if let Some((_, t)) = e.log.get(i).and_then(|e| e.answer(n)) {
                                    match ask.copy(&t) {
                                        Ok(()) => (sh.copied, sh.redraw) = (Some((i, n, now)), true),
                                        Err(e) => eprintln!("the clipboard is busy: {e}"),
                                    }
                                }
                            }
                            // on words, it marks them; beside them, it scrolls
                            Zone::Body => match sh.chat.as_mut().filter(|c| c.on_words(x, y)) {
                                Some(c) => (c.held.marked, c.held.marking) = (c.spot(x, y).map(|s| (s, s)), true),
                                None => sh.pull = Some(y),
                            },
                            Zone::Link(i) => {
                                if let Some(u) = sh.chat.as_ref().and_then(|c| c.link(i)) {
                                    crate::links::open(u);
                                }
                            }
                            // clicked twice, it's the usual size again
                            Zone::Edge(n) if now.saturating_sub(sh.edge_at) < 450 => {
                                (e.prefs.chat, sh.edge_at) = (Prefs::default().chat, 0);
                                sh.size_chat(sh.box_size(e), n, e)?;
                            }
                            Zone::Edge(n) => {
                                let (cx, cy) = cursor_pos();
                                (sh.grip, sh.edge_at) = (Some((cx, cy, e.prefs.chat, n)), now);
                            }
                            Zone::Out => {}
                        }
                        continue;
                    }
                    match sh.skin.hit(x, y) {
                        // clicked twice: the field that the first click opened becomes the whole box
                        Hit::Screen(..) if now.saturating_sub(sh.clicked) < 450 => {
                            if e.team.guest().is_some() {
                                sh.clicked = 0;
                                sh.ask_host(e, true);
                            } else {
                                sh.open_box(e, ask, stage)?;
                            }
                        }
                        Hit::Screen(a, b) => {
                            sh.touch = Some((a, b));
                            sh.click = e.click_to_type().then_some((now, a, b));
                            sh.press = e.team.group().filter(|_| e.only_a_face()).map(|_| crate::pull::Press::new(now, (a, b)));
                            e.held_here = true;
                        }
                        Hit::Border => {
                            sh.drag = Some((x, y, false));
                            let r = sh.rect();
                            (sh.was, sh.v) = ((r.left, r.top, now), (0.0, 0.0));
                        }
                        Hit::Field => sh.type_here(ask, e, stage)?,
                        Hit::Stop => e.stop(),
                        _ => {}
                    }
                }
                Ev::Move(x, y) => {
                    if let Some(c) = sh.chat.as_mut() {
                        if let Some(from) = sh.pull.filter(|f| *f != y) {
                            c.scroll((y - from) as f32);
                            sh.pull = Some(y);
                        }
                        if c.held.marking {
                            if let (Some(m), Some(s)) = (c.held.marked, c.spot(x, y)) {
                                c.held.marked = Some((m.0, s));
                            }
                        }
                        let hit = match c.hit(x, y) {
                            Zone::Edge(n) => Hit::Edge(n),
                            Zone::Body if c.on_words(x, y) => Hit::Words,
                            Zone::Header => Hit::Border,
                            Zone::Field => Hit::Field,
                            Zone::Link(_) => Hit::Link,
                            _ => Hit::Out,
                        };
                        if sh.drag.is_none() && sh.grip.is_none() {
                            sh.set_cursor(hit);
                        }
                        continue;
                    }
                    // in a group, a face that's dragged takes them all along, unless it's swiped to turn its page
                    if let Some(mut p) = sh.press.take().filter(|_| sh.touch.is_some() && e.team.group().is_some() && e.only_a_face()) {
                        let at = sh.skin.on_screen(x, y);
                        match p.go(now, at, e.has_pages()) {
                            Pull::Wait => sh.press = Some(p),
                            // the face has the finger from here on, as it has on one that's alone
                            Pull::Swipe => (sh.click, sh.touch) = (None, Some(at)),
                            Pull::Move => {
                                let r = sh.rect();
                                (sh.click, sh.touch) = (None, None);
                                sh.drag = Some((x, y, false));
                                (sh.was, sh.v) = ((r.left, r.top, now), (0.0, 0.0));
                            }
                        }
                    } else if sh.touch.is_some() {
                        sh.touch = Some(sh.skin.on_screen(x, y));
                    } else if sh.drag.is_none() {
                        sh.set_cursor(sh.skin.hit(x, y));
                    }
                }
                Ev::Up => {
                    unsafe {
                        let _ = ReleaseCapture();
                    }
                    sh.pull = None;
                    if e.note_done(true) {
                        crate::mail::tell("note", &crate::mail::NOW.lock().unwrap().open, "");
                    }
                    // words were marked, or only clicked on
                    if let Some(c) = sh.chat.as_mut().filter(|c| c.held.marking) {
                        c.held.marking = false;
                        c.held.marked = c.held.marked.filter(|m| m.0 != m.1);
                    }
                    // one of the group was dragged along: that's its place now
                    if sh.chat.as_ref().is_some_and(|c| c.held.drag.is_some()) {
                        sh.card = None;
                        if let Some(ids) = sh.chat.as_mut().and_then(|c| c.drop_card()) {
                            e.put_order(ids);
                        }
                    }
                    // or it was clicked: the next message goes to that one
                    if let Some((n, ..)) = sh.card.take() {
                        match sh.held.take() {
                            None => sh.pick(n, true, e, ask),
                            // (a slow click: a second one shows everyone's chat again)
                            Some(true) if e.state() != "Listening" => e.everyone(),
                            Some(_) => {}
                        }
                    }
                    if sh.grip.take().is_some() {
                        changed = Some(now);
                    }
                    let last = sh.touch.take();
                    (sh.press, sh.let_go) = (None, last);
                    if let (Some((t, a, b)), Some((x, y))) = (sh.click.take(), last) {
                        if now.saturating_sub(t) < 350 && a.abs_diff(x) + b.abs_diff(y) < 24 {
                            if e.team.guest().is_some() {
                                sh.ask_host(e, false);
                            } else {
                                // (in a group, what's typed is for this one now)
                                e.pick_me();
                                sh.type_here(ask, e, stage)?;
                            }
                            sh.clicked = now;
                        }
                    }
                    if sh.drag.take().is_some_and(|d| d.2) {
                        e.moved(now, 0.0, 0.0, false);
                        if e.team.guest().is_some() {
                            sh.group_on_screen(e);
                        } else {
                            sh.keep_on_screen(false);
                        }
                        // let go beside another one: they join
                        if let Some(Near { id, cell: (col, row), .. }) = sh.near.clone() {
                            sh.snapped = Some((0.0, 0.0, 0));
                            net::send(net::Cmd::Raw(serde_json::json!({"t": "group", "do": "join", "to": id, "col": col, "row": row}).to_string()));
                        }
                        sh.bring_others(e);
                    }
                }
                Ev::Menu => {
                    if sh.touch.is_some() || sh.drag.is_some() {
                        continue;
                    }
                    match menu(sh.h, &e.prefs, sh.chat.is_some(), &e.team) {
                        M_BOX if e.team.guest().is_some() => sh.ask_host(e, true),
                        M_ASK if e.team.guest().is_some() => sh.ask_host(e, false),
                        M_LEAVE => sh.leave(e),
                        M_SAVE => e.task_do("save"),
                        M_END => e.task_do("end"),
                        i if i >= M_TASK => e.task(i - M_TASK),
                        M_BOX => sh.set_chat(sh.chat.is_none(), e, ask, stage)?,
                        M_ASK => {
                            sh.type_here(ask, e, stage)?;
                        }
                        M_CHAT => {
                            sh.view(View::Chat);
                            e.new_chat();
                        }
                        M_CLEAR => sh.wipe(false, e),
                        M_TOP => e.prefs.on_top = !e.prefs.on_top,
                        M_WAKE => e.prefs.wake = !e.prefs.wake,
                        // (those that are joined hide together)
                        M_TUCK if e.team.group().is_some() => {
                            let was = e.team.guest().and_then(|g| e.team.get(&g.host)).map_or(e.prefs.tuck, |m| m.tuck);
                            net::send(net::Cmd::Raw(format!("{{\"t\":\"group\",\"do\":\"tuck\",\"on\":{}}}", !was)));
                        }
                        M_TUCK => e.apply(&link::Req { tuck: Some(!e.prefs.tuck), ..Default::default() }),
                        M_APP => net::send(net::Cmd::Raw("{\"t\":\"desk_open\"}".into())),
                        M_HIDE => net::send(net::Cmd::Raw("{\"t\":\"desk_hide\"}".into())),
                        M_CLOSE => net::send(net::Cmd::Raw("{\"t\":\"desk_hide\"}".into())),
                        M_SHUT => net::send(net::Cmd::Raw("{\"t\":\"desk_shut\"}".into())),
                        i if (M_SIZE..M_SIZE + SIZES.len()).contains(&i) => e.prefs.size = SIZES[i - M_SIZE].0,
                        _ => {}
                    }
                }
                Ev::Dpi(d) => {
                    sh.dpi = d.max(72);
                    if sh.chat.is_some() {
                        // the small one is made ready for when it's back
                        sh.skin = sh.new_skin(e.size(), false);
                        sh.size_chat(sh.box_size(e), 0, e)?;
                    } else {
                        sh.resize(e.size())?;
                    }
                }
                Ev::Screens => sh.keep_on_screen(false),
                Ev::Read => e.reading(),
                Ev::Wheel(d) if sh.chat.is_some() => {
                    sh.used_at = 0;
                    // (there's nothing to scroll in a film)
                    if sh.chat.as_ref().is_some_and(|c| c.film.is_some()) {
                        if sh.skips(e) {
                            sh.hush(e);
                        }
                        continue;
                    }
                    sh.redraw = true;
                    if let Some(c) = sh.chat.as_mut() {
                        c.scroll(d as f32 * 0.6 * sh.dpi as f32 / 96.0);
                    }
                }
                Ev::Wheel(d) => {
                    e.reading();
                    let n = (d.abs() / 40).max(1) as usize; // three lines a notch
                    bub.scroll = if d > 0 { bub.scroll.saturating_sub(n) } else { (bub.scroll + n).min(bub.most) };
                }
                Ev::Put(x, y) => match bub.links.iter().find(|l| l.0.dist(0.0, x as f32, y as f32) <= 0.0) {
                    Some((_, url)) => crate::links::open(url),
                    None => e.click_talk(),
                },
                Ev::Catch => {
                    // the second click of a double one, while the little bar is still popping out
                    if sh.spring.as_ref().is_some_and(|s| matches!(s.mv, Move::BarUp)) && now.saturating_sub(sh.clicked) < 450 {
                        sh.open_box(e, ask, stage)?;
                        continue;
                    }
                    // clicked while it was still closing: it finishes there and then, and the click counts
                    if let Some(s) = sh.spring.take_if(|s| matches!(s.mv, Move::BarDown | Move::Shut)) {
                        if !s.settled {
                            e.settle(s.mv == Move::Shut);
                        }
                        sh.redraw = true;
                        if e.click_to_type() {
                            sh.type_here(ask, e, stage)?;
                            sh.clicked = now;
                        }
                        continue;
                    }
                    if e.face.show().is_some() {
                        if !e.prefs.show.skip {
                            continue;
                        }
                        e.face.end_show(now);
                    }
                    e.play.stop();
                    if let Some(g) = &mut genie {
                        g.show = false;
                        g.landed = Some(0);
                        g.p = g.goal;
                    }
                }
                Ev::Bar(x, y) => match sh.bar.drawn.as_ref().map_or(On::Out, |d| d.0.hit(x, y)) {
                    On::Field => ask.show(),
                    On::Plus => pics::pick(sh.bar.win.h),
                    On::Off(i) => e.drop_pic(i),
                    On::Send => _ = ask.enter(),
                    On::Mic if e.can_stop() => e.stop(),
                    // like holding the face
                    On::Mic => {
                        unsafe { SetCapture(sh.bar.win.h) };
                        (sh.touch, e.held_here) = (Some((240, 260)), false);
                    }
                    On::Edge => {
                        unsafe { SetCapture(sh.bar.win.h) };
                        let ((cx, cy), r) = (cursor_pos(), sh.rect());
                        sh.drag = Some((cx - r.left, cy - r.top, false));
                        (sh.was, sh.v) = ((r.left, r.top, now), (0.0, 0.0));
                    }
                    On::Out => {}
                },
                Ev::BarMove(x, y) => sh.set_cursor(match sh.bar.drawn.as_ref().map_or(On::Out, |d| d.0.hit(x, y)) {
                    On::Field => Hit::Field,
                    On::Mic | On::Plus | On::Off(_) | On::Send => Hit::Link,
                    On::Edge => Hit::Border,
                    On::Out => Hit::Out,
                }),
                Ev::Unclip => sh.unclip(e, now),
                Ev::Close => return Ok(()),
            }
        }
        // an edge of the box is held: it grows and shrinks with the mouse, and the other side stays put
        if let Some((gx, gy, was, n)) = sh.grip {
            let (cx, cy) = cursor_pos();
            let to = |v: u16, d: i32, less: bool, more: bool, lo: u16, hi: i32| (v as i32 + (if more { d } else if less { -d } else { 0 }) * 96 / sh.dpi as i32).clamp(lo as i32, hi) as u16;
            let size = (to(was.0, cx - gx, n & 1 != 0, n & 4 != 0, chat::LEAST.0, 1000), to(was.1, cy - gy, n & 2 != 0, n & 8 != 0, chat::LEAST.1, 1600));
            if size != e.prefs.chat {
                e.prefs.chat = size;
                sh.size_chat(sh.box_size(e), n, e)?;
            }
        }
        // marking words past the top or the bottom scrolls on
        let (r, (cx, cy), k) = (sh.rect(), cursor_pos(), sh.dpi as f32 / 96.0);
        let at = (cx - r.left, cy - r.top);
        if let Some(c) = sh.chat.as_mut() {
            if c.held.marking {
                let (top, low) = c.paper(sh.dpi);
                let past = if (at.1 as f32) < top { top - at.1 as f32 } else if at.1 as f32 > low { low - at.1 as f32 } else { 0.0 };
                if past != 0.0 {
                    c.scroll((past * 0.2).clamp(-14.0 * k, 14.0 * k));
                    if let (Some(m), Some(s)) = (c.held.marked, c.spot(at.0, at.1)) {
                        c.held.marked = Some((m.0, s));
                    }
                }
            }
            // what the speaker button does is said while the mouse is on it
            c.held.tip = c.hit(at.0, at.1) == Zone::Speak && unsafe { WindowFromPoint(POINT { x: cx, y: cy }) } == sh.h;
        }
        // held by the border: follow the mouse, and let the face feel it
        if let Some((gx, gy, moving)) = sh.drag {
            let (cx, cy) = cursor_pos();
            let (x, y) = (cx - gx, cy - gy);
            let r = sh.rect();
            if !moving && (x - r.left).abs() + (y - r.top).abs() >= 4 {
                sh.drag = Some((gx, gy, true));
                sh.lift = 0; // it stays where it's put
                e.picked_up(now);
            }
            if sh.drag.is_some_and(|d| d.2) {
                if (x, y) != (r.left, r.top) {
                    if e.team.guest().is_some() && sh.chat.is_none() {
                        sh.move_group(e, x, y); // they go together
                    } else {
                        sh.move_to(x, y);
                        sh.bring_others(e);
                    }
                }
                let dt = now.saturating_sub(sh.was.2);
                if dt >= 12 {
                    let (vx, vy) = ((x - sh.was.0) as f32 / dt as f32, (y - sh.was.1) as f32 / dt as f32);
                    let turned = |a: f32, b: f32| a * b < 0.0 && (a - b).abs() > 1.2;
                    let jerk = turned(vx, sh.v.0) || turned(vy, sh.v.1);
                    let mix = |a: f32, b: f32| if a * b < 0.0 { b } else { a + (b - a) * 0.5 };
                    sh.v = (mix(sh.v.0, vx), mix(sh.v.1, vy));
                    sh.was = (x, y, now);
                    e.moved(now, sh.v.0, sh.v.1, jerk);
                }
            }
        } else {
            e.moved(now, 0.0, 0.0, false);
        }
        // one of the group is dragged along the top of the shared box, or right out of it: then it's on its own again, where
        // the mouse is
        if let Some((n, x, y)) = sh.card {
            let ((cx, cy), b) = (cursor_pos(), sh.body());
            // held still, it's talked to, as the eyes are with only one Companion
            let still = (cx - x).abs() + (cy - y).abs() < 8;
            let id = sh.chat.as_ref().and_then(|c| c.team.get(n)).map(|m| m.0.id.clone());
            let along = sh.chat.as_ref().is_some_and(|c| c.held.drag.is_some());
            if !still && sh.held.is_none() || along {
                if let Some(c) = sh.chat.as_mut() {
                    c.drag_card(n, (cx - x, cy - y));
                }
            }
            if let Some(id) = id.filter(|_| still && !along && sh.held.is_none() && now.saturating_sub(sh.card_at) >= 200) {
                sh.held = Some(e.only.as_deref() == Some(id.as_str()));
                sh.guise = None;
                e.pick(&id, false);
                sh.view(View::Chat);
                (sh.touch, e.held_here) = (Some((240, 260)), false);
            }
            // (once it's listening, moving the mouse does nothing)
            let out = e.state() != "Listening" && (cx < b.left || cx > b.right || cy < b.top || cy > b.bottom);
            let m = sh.chat.as_ref().and_then(|c| c.team.get(n)).map(|m| m.0.clone());
            if let Some(m) = m.filter(|m| out && (cx - x).abs() + (cy - y).abs() > 30 && m.id != e.team.me) {
                (sh.card, sh.touch) = (None, None);
                if let Some(c) = sh.chat.as_mut() {
                    c.held.drag = None;
                }
                let half = crate::skin::measures(m.size, sh.dpi, m.edge).0 / 2;
                net::send(net::Cmd::Raw(serde_json::json!({"t": "group", "do": "leave", "id": m.id, "x": cx - half, "y": cy - half}).to_string()));
            }
        }
        if let Some(r) = link::REQ.lock().unwrap().take() {
            e.apply(&r);
            if r.reset_place {
                sh.upd_home(e)?;
                sh.keep_on_screen(true);
            }
            if e.team.guest().is_some() && r.chat {
                sh.ask_host(e, true);
            } else if r.chat || r.anim_play.is_some_and(|id| !crate::acts::MOVES.contains(&id)) {
                sh.set_chat(true, e, ask, stage)?;
                // (what came is in the chat, not in Intercom)
                if r.chat && !e.wants_mic() && sh.chat.as_ref().is_some_and(|c| c.view.intercom()) {
                    sh.view(View::Chat);
                }
            }
            if let Some(id) = r.anim_play {
                if let Some(kind) = crate::acts::older(id) {
                    play_next = Some(kind);
                } else if let Some(n) = crate::acts::MOVES.iter().position(|m| *m == id) {
                    preview = Some(n as u8);
                } else {
                    sh.films.show(id, now);
                    sh.view(View::Chat);
                }
            }
            preview = r.move_play.or(preview);
            if r.quit && !leaving {
                if e.hidden || !shown || sh.under {
                    return Ok(());
                }
                // (one being looked at from the app has had its time)
                e.face.end_show(now);
                bye = choose_show(e, false).map(|kind| Bye { kind, asked: now, again: false, begun: false });
                if bye.is_none() && !animations() {
                    return Ok(());
                }
                leaving = true;
                sh.upd_home(e)?;
                notes.clear();
            }
            if let Some(kind) = r.show_play.filter(|_| !leaving && bye.is_none() && shown) {
                e.face.end_show(now);
                bye = Some(Bye { kind, asked: now, again: true, begun: false });
            }
        }
        // (told to close, it does that first: the bridge may have gone already)
        if link::GONE.load(Relaxed) && !leaving {
            return Ok(());
        }
        // ---- shutting down in style: the small one first, then the eyes, then the tray
        if let Some(b) = &mut bye {
            let ready = sh.spring.is_none() && genie.is_none();
            if b.begun {
                match e.face.show() {
                    None if genie.is_none() => bye = None,
                    Some(s) if genie.is_none() && !s.opening && s.window(s.t(now)) != Window::Home(1.0, 1.0) => {
                        let mut g = sh.genie(None, 1.0, now, e);
                        g.show = true;
                        stage.pour(&g)?;
                        sh.empty();
                        genie = Some(g);
                    }
                    _ => {}
                }
            } else if now.saturating_sub(b.asked) > 4000 {
                bye = None;
            } else if sh.chat.is_some() {
                if ready && !sh.closing {
                    sh.set_chat(false, e, ask, stage)?;
                }
            } else if ask.open {
                ask.close(true);
            } else if ready && !sh.typing && !e.hidden {
                sh.drag = None;
                sh.touch = None;
                b.begun = e.enter(b.kind, false, b.again, now, dice());
                if !b.begun {
                    bye = None;
                }
            }
        }
        if leaving && bye.is_none() && !animations() && genie.is_none() {
            return Ok(());
        }
        // Intercom: open at someone, and nobody's messages are on show once the view has gone
        if let Some(id) = crate::mail::GO.lock().unwrap().take() {
            sh.set_chat(true, e, ask, stage)?;
            crate::mail::open(&id);
            sh.view(View::Person);
        }
        // (choosing who hears an announcement is part of making it)
        let picks = sh.chat.as_ref().is_some_and(|c| c.view == View::Picks);
        let person = picks || sh.chat.as_ref().is_some_and(|c| c.view == View::Person);
        if !person {
            e.note_done(false);
            if !crate::mail::NOW.lock().unwrap().open.is_empty() {
                crate::mail::open("");
            }
        }
        let jobbing = sh.chat.as_ref().is_some_and(|c| c.jobs_page().is_some() || c.view == View::Chat && e.jobs.ui.doing && c.job_group().is_some());
        if !jobbing {
            ask.instead(sh.chat.as_ref().filter(|c| c.view.intercom()).map(|c| if picks { "Pick who hears it\u{2026}".into() } else if person && c.mail.open == "all" { c.mail.hint() } else if person { "Type a message\u{2026}".into() } else { "Pick someone\u{2026}".into() }), &if person { crate::mail::NOW.lock().unwrap().open.clone() } else if sh.chat.as_ref().is_some_and(|c| c.view.intercom()) { crate::ask::NOBODY.into() } else { String::new() });
        }
        // a job's words are kept to itself: they never go to the AI, nor the other way round
        let job_field = sh.chat.as_ref().and_then(|c| match c.view {
            View::Job => Some(("Say something about this job\u{2026}", format!("job {}", e.jobs.ui.job))),
            View::JobNew => Some(("What\u{2019}s the job?", "job new".to_string())),
            View::Notes => Some(("Change the notes in the app", crate::ask::NOBODY.to_string())),
            View::Chat if e.jobs.ui.doing && c.job_group().is_some() => Some(("What\u{2019}s the job?", "job new".to_string())),
            _ => None,
        });
        if let Some((hint, whose)) = &job_field {
            ask.instead(Some(hint.to_string()), whose);
        }
        let alert = std::mem::take(&mut sh.alert);
        ask.busy = e.can_stop() && !sh.chat.as_ref().is_some_and(|c| c.view.intercom());
        // pictures: pasted, or chosen in Windows' own window. One on its own has no room for them, so its box opens
        let talks = !sh.chat.as_ref().is_some_and(|c| c.view.intercom());
        // (a job takes pictures too, but not where only its notes are)
        e.job_words = jobbing;
        let takes = talks && sh.chat.as_ref().is_none_or(|c| c.view != View::Notes);
        ask.takes(e.tray.on && takes);
        ask.with = !e.tray.list.is_empty() && takes;
        e.typed_so_far = if ask.with && ask.open && !e.jobs.ui.finding { ask.text() } else { String::new() };
        pics::add(ask.pasted());
        if e.tray.some() && sh.chat.is_none() && sh.spring.is_none() && e.team.hosting().is_none() {
            sh.set_chat(true, e, ask, stage)?;
        }
        if std::mem::replace(&mut sh.picking, pics::PICKING.load(Relaxed)) && !sh.picking && (sh.chat.is_some() || ask.open) {
            ask.show(); // (the keyboard comes back from it)
        }
        let typed = ask.poll();
        if ask.stopped() {
            e.stop();
        }
        if ask.wants_copy() {
            sh.copy_marked(ask);
        }
        let typed = if sh.chat.as_ref().is_some_and(|c| c.view.intercom()) {
            if let Some(q) = typed {
                if person {
                    crate::mail::tell(if alert { "alert" } else { "send" }, &crate::mail::NOW.lock().unwrap().open, &q);
                    if picks {
                        sh.view(View::Person);
                    }
                } else {
                    ask.put(&q);
                    e.pass("Pick someone first".into());
                }
            }
            None
        } else {
            typed
        };
        let mut sent = false;
        // a job's words go to the job, not to the AI
        let typed = match typed {
            Some(q) if jobbing => {
                let at = sh.chat.as_ref().map(|c| (c.view, c.job_group().map(|g| g.id.clone())));
                match at {
                    Some((View::Job, _)) => e.job_typed(false, "", &q),
                    Some((View::JobNew, _)) => e.job_typed(true, &e.jobs.ui.group.clone(), &q),
                    Some((View::Chat, Some(g))) => e.job_typed(true, &g, &q),
                    _ => ask.put(&q),
                }
                if let Some(c) = sh.chat.as_mut() {
                    c.to_end();
                }
                None
            }
            q => q,
        };
        if let Some(q) = typed {
            // typed under an old chat: that one is carried on
            if let Some(View::One(id)) = sh.chat.as_ref().map(|c| c.view) {
                e.carry_on(id);
                sh.view(View::Chat);
            }
            if ask.with && e.unseen() {
                // it can't see them: that's settled in the box first
                ask.put(&q);
                if sh.chat.is_none() {
                    sh.set_chat(true, e, ask, stage)?;
                }
                e.pass("Choose who looks at it first".into());
                continue;
            }
            e.ask(now, &q);
            sent = true;
            if let Some(c) = sh.chat.as_mut() {
                c.to_end();
            }
        }
        if let Some(id) = e.hear_jobs() {
            e.open_job(&id);
            sh.view(View::Job);
            sh.redraw = true;
        }
        // Search Past Jobs: the field takes the keys, out of sight, and the words show in the side bar's box
        let finding = e.jobs.ui.finding && ask.open && e.prefs.side_bar && !sh.closing && e.jobs.ui.tab && sh.chat.as_ref().is_some_and(|c| c.view != View::List && !c.jobs.state.groups.is_empty());
        if finding {
            let q = ask.search(true);
            if q != e.jobs.ui.query {
                e.search_jobs(q);
                sh.redraw = true;
            }
            ask.veil(true);
            sh.finding = true;
        } else if std::mem::take(&mut sh.finding) || e.jobs.ui.finding {
            e.end_search();
            ask.search(false);
            ask.veil(sh.spring.is_some());
            sh.redraw = true;
        }
        // the side bar slides out or in; the history and the side bar are kept up to date
        let ms = std::mem::replace(&mut sh.slid, now);
        if sh.chat.as_ref().is_some_and(|c| c.view != View::Chat || c.slide > 0.0 || e.prefs.side_bar) && (sh.redraw || now >= sh.data_at + 200) {
            sh.data_at = now;
            let query = if finding { String::new() } else { ask.search(sh.chat.as_ref().is_some_and(|c| c.view == View::List)) };
            let ai = net::with(|s| s.ai().to_string());
            e.look_around(sh.chat.as_ref().is_some_and(|c| matches!(c.view, View::List | View::One(_))));
            let data = sh.chat.as_ref().map(|c| e.chat_data(c.view, &query, &ai));
            if let (Some(c), Some(d)) = (sh.chat.as_mut(), data) {
                if c.data != d {
                    c.data = d;
                    sh.redraw = true;
                }
            }
        }
        sh.look_together(e, ask, now, now.saturating_sub(ms), sent);
        if sh.chat.is_some() {
            if !finding && sh.chat.as_ref().is_some_and(|c| c.view != View::List) {
                ask.search(false);
            }
            if sh.spring.is_none() && genie.is_none() {
                let goal = if e.prefs.side_bar && !sh.closing { SIDE_W } else { 0.0 };
                sh.side_bar(goal, now.saturating_sub(ms), now, e)?;
                if sh.closing && sh.chat.as_ref().is_some_and(|c| c.slide == 0.0 && c.shove.is_none() && !c.grp.shoves()) {
                    sh.set_chat(false, e, ask, stage)?;
                }
            }
        }
        if ask.typing() {
            e.typing();
            // typing skips what's playing, except the peek that watches it
            let typing = ask.letters() > 0;
            let some = |c: &Chat| c.act.as_ref().is_some_and(|a| a.kind != crate::acts::Kind::Peekaboo) || c.grp.plays().is_some_and(|k| k != (crate::grp::Part::Chat, crate::grp::boxed::CHOSEN)) || typing && c.film.as_ref().is_some_and(|f| !f.is_try());
            if sh.skips(e) && sh.chat.as_ref().is_some_and(some) {
                sh.hush(e);
            }
        }
        e.caret = ask.caret();
        if sh.chat.is_some() {
            if ask.open {
                sh.place_field(ask);
            } else if sh.closing {
            } else {
                sh.set_chat(false, e, ask, stage)?; // Esc
            }
        } else if e.team.hosting().is_some() {
            // (a group has one bar for them all, in place of its own)
            if sh.typing {
                sh.set_typing(false, e.size())?;
            }
        } else if sh.typing != ask.open {
            let before = Shell::bar_shape(&sh.skin);
            sh.set_typing(ask.open, e.size())?;
            let (extra, field) = if ask.open { Shell::bar_shape(&sh.skin) } else { before };
            sh.bar_spring(ask.open, extra, field, e, stage, ask)?;
        }
        // ---- shown from the app: get to where it starts from, then play it
        // (a group has none of the side bar's moves: it only slides)
        if preview.is_some_and(|n| n < 5) && sh.chat.as_ref().is_some_and(|c| !c.team.is_empty()) {
            e.prefs.side_bar = crate::acts::Shove::ALL[preview.unwrap_or(0) as usize].opens();
            preview = None;
        }
        if let Some(n) = preview.filter(|_| sh.spring.is_none() && genie.is_none() && !sh.closing && !leaving && !e.hidden) {
            let boxed = sh.chat.is_some();
            match n {
                0..=4 if !boxed => sh.set_chat(true, e, ask, stage)?,
                0..=4 => {
                    if sh.chat.as_ref().is_some_and(|c| c.shove.is_none() && c.act.is_none()) && {
                        sh.hush(e);
                        sh.no_film()
                    } {
                        let how = crate::acts::Shove::ALL[n as usize];
                        sh.hush(e);
                        sh.ready_eyes(e);
                        sh.slide_to(if how.opens() { 0.0 } else { SIDE_W }, e)?;
                        e.prefs.side_bar = how.opens();
                        if let Some(c) = &mut sh.chat {
                            c.shove = Some((how, 0.0));
                        }
                        sh.shove_at = now;
                        preview = None;
                    }
                }
                // the box opening or shutting: it has to be the other way first
                5 | 6 => {
                    sh.set_chat(!boxed, e, ask, stage)?;
                    if boxed != (n == 5) {
                        preview = None;
                    }
                }
                _ if boxed => sh.set_chat(false, e, ask, stage)?,
                _ => {
                    if ask.open == (n == 8) {
                        preview = None;
                    }
                    if ask.open {
                        ask.close(true);
                    } else {
                        sh.type_here(ask, e, stage)?;
                    }
                }
            }
        }
        // the same for what a group does: on the desktop, or in the box it shares
        if let Some(kind) = e.grp.show.take() {
            showing = Some((kind, now));
        }
        if let Some((kind, _)) = showing.filter(|_| sh.spring.is_none() && genie.is_none() && !sh.closing && !leaving) {
            if sh.show_together(kind, e, ask, stage, now)? || now.saturating_sub(showing.map_or(0, |s| s.1)) > 6000 || e.team.hosting().is_none() {
                showing = None;
            }
        }
        // ---- the box's own animations
        if sh.chat.is_some() && sh.spring.is_none() {
            if let Some(x) = e.log.last() {
                let key = (x.began, x.you.clone());
                if x.text.is_none() {
                    sh.waiting = Some(key);
                } else if sh.waiting.as_ref() == Some(&key) {
                    sh.waiting = None;
                    sh.due = (!x.problem).then(|| key.1.unwrap_or_default());
                }
            }
            let ready = e.state() == "Ready";
            if let Some(kind) = play_next.take() {
                sh.hush(e);
                let pieces = sh.chat.as_ref().filter(|_| kind.clears()).map(|c| c.pieces()).unwrap_or_default();
                sh.play(Some(kind), pieces, e);
            } else if sh.chat.as_ref().is_some_and(|c| sh.films.answers(c)) {
                sh.due = None; // (it was waited for with a film)
            } else if sh.chat.as_ref().is_some_and(|c| !c.team.is_empty()) {
                // (thanks get applause in a group)
                if let Some(asked) = sh.due.take_if(|q| ready && !crate::acts::thanks(q)) {
                    sh.after(&asked, true, e);
                }
                if ready {
                    sh.clap(e, now);
                }
            } else if ready && sh.chat.as_ref().is_some_and(|c| c.act.is_none() && c.shove.is_none() && c.film.is_none()) {
                if let Some(asked) = sh.due.take() {
                    sh.after(&asked, false, e);
                }
            }
        }
        let letters = ask.letters();
        let mut over = false;
        if let Some(c) = sh.chat.as_mut() {
            c.typed = letters;
            sh.redraw |= c.batted.is_some() || e.batted.is_some();
            if let Some(a) = &mut c.act {
                a.t = now.saturating_sub(sh.act_at) as f32 / 1000.0 * e.anim().speed as f32 / 100.0;
                // something new to show (a question, an answer on its way): the real eyes are wanted
                over = a.done() || e.state() != "Ready";
                sh.redraw = true;
            }
            over |= e.state() != "Ready" && c.grp.plays().is_some_and(|k| k != (crate::grp::Part::Chat, crate::grp::boxed::CHOSEN));
        }
        if over {
            sh.hush(e);
        }
        sh.film(e, now.saturating_sub(ms), now, genie.is_none() && !leaving && shown, letters);
        sh.on_stage(e, ask, now);
        sh.jolt(e, now);
        if ask.open && sh.chat.is_none() {
            if let Some(b) = sh.text_box() {
                ask.follow(b, sh.dpi);
            }
        }
        if ask.open || sh.drag.is_some() {
            e.stay(); // it's being used
        }
        audio::NOISE_ON.store(e.prefs.noise, Relaxed);
        audio::NOISE_STRENGTH.store(e.prefs.noise_strength, Relaxed);
        if let Ok(mut m) = audio::MIC.lock() {
            let want = if e.prefs.mic == "bot" { "" } else { &e.prefs.mic };
            if *m != want {
                *m = want.into();
            }
        }
        e.set_side(sh.chat.as_ref().map_or(sh.skin.side, |c| c.side(sh.dpi)));
        let (b, (cx, cy)) = (sh.body(), cursor_pos());
        let wide = (b.right - b.left).max(1) as f32;
        e.pointer = Some((((cx as f32 - (b.left + b.right) as f32 / 2.0) / wide, (cy as f32 - (b.top + b.bottom) as f32 / 2.0) / wide), (cx, cy)));
        // which way there's room to fall over
        let a = sh.work_area();
        e.play.space = (b.left - (b.right - b.left) >= a.left, b.right + (b.right - b.left) <= a.right);
        let let_go = sh.let_go.take();
        let clear = shown && !sh.under && genie.is_none() && sh.spring.is_none() && !sh.typing && !ask.open && sh.chat.is_none() && sh.glide.is_none() && bye.is_none() && !leaving;
        sh.look_round(e, clear, now);
        e.tick(now, sh.touch.or(let_go));
        // (its window is wanted for something else: it's that one's from here on)
        if e.upd.on() && (sh.drag.is_some() || sh.chat.is_some() || sh.typing || ask.open || sh.spring.is_some()) {
            e.upd.stop();
            e.upd_mid = None;
            if sh.drag.is_some() {
                sh.away = None;
            }
        }
        let away = e.upd.on();
        // ---- the other Companions: beside which it is, and whose box is open
        let (host, guest) = (e.team.hosting().is_some(), e.team.guest().map(|g| g.open));
        if guest.is_some() && !leaving {
            // the one shared box takes the place of its own
            if ask.open {
                ask.close(true);
            }
            if sh.chat.is_some() && sh.spring.is_none() && !sh.closing {
                sh.set_chat(false, e, ask, stage)?;
            }
        }
        // another one of them was clicked: the bar comes out, with what's typed for that one. (Neither that nor what's said
        // aloud ever opens the box: that takes a second click, or asking for it)
        if link::BAR.swap(false, Relaxed) && host && !leaving && !e.hidden {
            sh.ask_bar(ask, e);
        }
        ask.is_for(e.team.hosting().and(e.team.picked()).map(|m| (m.name.clone(), m.label.clone())));
        if let Some(c) = &sh.chat {
            let mut cards = if host { e.team.cards() } else { vec![] };
            if let Some((id, _)) = sh.guise.as_ref().filter(|g| now < g.1 && cards.iter().any(|m| m.0.id == g.0)) {
                cards.iter_mut().for_each(|m| m.1 = m.0.id == *id);
            }
            if c.team != cards {
                let many = c.team.len() != cards.len();
                let mine = cards.iter().position(|m| m.0.id == e.team.me).unwrap_or(0);
                // another one of them has been picked
                let on = |l: &[(crate::team::Member, bool)]| l.iter().position(|m| m.1);
                let same = c.team.len() == cards.len() && c.team.iter().zip(&cards).all(|(a, b)| a.0.id == b.0.id);
                let picked = on(&c.team).zip(on(&cards)).filter(|(a, b)| same && a != b);
                if let Some(c) = &mut sh.chat {
                    (c.team, c.mine) = (cards, mine);
                    // (someone came or went while one was being dragged)
                    if many {
                        c.held.drag = None;
                    }
                    // (with nobody left to move the side bar, it finds its own way)
                    if c.team.is_empty() {
                        c.alone_again();
                    }
                }
                if many {
                    sh.card = None;
                    sh.hush(e);
                }
                if let Some((from, to)) = picked {
                    // (while the old words are on their way out that's enough)
                    if !sh.chat.as_ref().and_then(|c| c.grp.plays()).is_some_and(|k| crate::grp::boxed::CLEARS.contains(&k.1) || k.0 == crate::grp::Part::Side) {
                        sh.hush(e);
                        sh.play_together((crate::grp::Part::Chat, crate::grp::boxed::CHOSEN), crate::grp::shelf::How { from, to, ..Default::default() }, vec![], sh.guise.is_some(), e);
                    }
                }
                sh.redraw = true;
            }
        }
        if sh.chat.as_ref().is_some_and(|c| !c.team.is_empty()) {
            if let Some(c) = &mut sh.chat {
                sh.redraw |= c.ease(now.saturating_sub(ms));
                sh.redraw |= e.draw_mates(&c.sides(sh.dpi), &mut c.faces);
            }
        }
        // (the others are back under the picture just before that goes)
        let going = sh.spring.as_ref().is_some_and(|s| s.pour.is_none() || s.mv.opening() || s.t(now) < s.length() - 0.2);
        let open = host && (sh.chat.is_some() || going);
        if open != sh.told_open {
            sh.told_open = open;
            net::send(net::Cmd::Raw(format!("{{\"t\":\"group\",\"do\":\"open\",\"on\":{open}}}")));
        }
        let under = guest == Some(true) && sh.chat.is_none() && sh.spring.is_none() && genie.is_none() && !leaving && shown;
        if under != sh.under {
            sh.under = under;
            sh.redraw = true;
            unsafe {
                let _ = ShowWindow(sh.h, if under || e.hidden { SW_HIDE } else { SW_SHOWNOACTIVATE });
            }
        }
        let able = shown && !e.hidden && !sh.under && genie.is_none() && !leaving;
        sh.look_near(e)?;
        if let Some(joins) = e.upd.joins(now) {
            sh.shape = Shape { joins, ..Default::default() };
        }
        sh.look_joins(e, now, able && !away)?;
        sh.text_bar(ask, e, now.saturating_sub(ms), now, able && !away)?;
        sh.over_them(e, able && sh.chat.is_none() && sh.spring.is_none())?;
        sh.glide(now);
        // Stop, on one that's thinking and pointed at
        let over = able && sh.chat.is_none() && sh.spring.is_none() && e.thinks() && unsafe { WindowFromPoint(POINT { x: cx, y: cy }) } == sh.h;
        if sh.skin.stop != over {
            (sh.skin.stop, sh.redraw) = (over, true);
        }
        let look = (e.size(), e.edge(), sh.shape);
        if look != looked && (!sh.typing || !e.team.several()) && sh.spring.is_none() {
            let sized = look.0 != looked.0;
            looked = look;
            sh.lined = look.1;
            if sh.chat.is_none() {
                sh.resize(look.0)?;
                if sized && e.team.guest().is_none() {
                    sh.keep_on_screen(false);
                }
            } else {
                sh.skin = sh.new_skin(look.0, false);
            }
        }
        if e.team.guest().is_none() && !away {
            if let Some((x, y)) = link::GO.lock().unwrap().take() {
                let (m, r) = (sh.margin(), sh.rect());
                sh.glide = Some(((r.left, r.top), (x - m, y - m), now));
            }
        }
        if let Some((x, y)) = e.upd_mid {
            let r = sh.rect();
            let to = ((x - (r.right - r.left) as f32 / 2.0).round() as i32, (y - (r.bottom - r.top) as f32 / 2.0).round() as i32);
            if to != (r.left, r.top) {
                sh.move_to(to.0, to.1);
            }
            sh.away = e.upd.home();
        } else if let Some(h) = sh.away.take() {
            // back, to the very spot
            sh.move_to(h.at.0 - sh.margin(), h.at.1 - sh.margin());
            sh.redraw = true;
            if e.team.guest().is_none() {
                sh.keep_on_screen(false);
            }
        }
        if !away {
            sh.keep_place(e, now);
        }
        // out of sight until it's called, if that's what's wanted; then in front of everything
        let out = bye.is_none() && (!e.wants_show() || leaving);
        if out && sh.spring.take().is_some() {
            ask.veil(false);
            sh.redraw = true;
        }
        if out != e.hidden {
            if shown && !sh.under && animations() {
                e.play.stop();
                e.face.end_show(now);
                let g = sh.genie(genie.take(), if out { 1.0 } else { 0.0 }, now, e);
                stage.pour(&g)?;
                sh.empty();
                genie = Some(g);
            }
            e.hidden = out;
            unsafe {
                if out {
                    let _ = ShowWindow(sh.h, SW_HIDE);
                } else if shown && !sh.under {
                    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
                    let _ = SetWindowPos(sh.h, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
                    if !e.prefs.on_top {
                        let _ = SetWindowPos(sh.h, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags);
                    }
                }
            }
            sh.redraw = true;
        }
        // (one that others go with speaks for them all, from beside the one that answers)
        let mute = e.team.guest().is_some_and(|g| g.open || !e.own_trouble());
        let talk = if e.hidden || mute || bye.is_some() || sh.chat.is_some() || genie.is_some() || sh.spring.is_some() { None } else { e.talk() };
        let by = e.speaker().filter(|_| talk.is_some()).and_then(|id| sibling(&id, e.size(), e.edge()));
        let mut by = by.map_or(sh.body(), |(_, at, side)| RECT { left: at.0, top: at.1, right: at.0 + side, bottom: at.1 + side });
        // (beside the whole group, and clear of the bar under it)
        if let Some(g) = sh.group_rect(e).filter(|_| host && talk.is_some()) {
            by.top = g.top;
            by.bottom = g.bottom + sh.bar.drawn.as_ref().map_or(0, |d| d.0.tall());
        }
        bub.show(talk, by, sh.work_area(), sh.dpi, now)?;
        audio::WANT_MIC.store(e.wants_mic(), Relaxed);
        // act on changed settings, wherever they were changed, and remember them
        let r = sh.body();
        if sh.drag.is_none() && !sh.typing && sh.chat.is_none() && sh.lift == 0 && sh.glide.is_none() && sh.shook == (0, 0) && !away {
            e.prefs.pos = Some((r.left, r.top));
        }
        if !leaving {
            notes.tick(&mut e.prefs, (r.left, r.top, r.right, r.bottom), sh.dpi);
        }
        let up = net::with(|s| s.link == net::Link::Online);
        // where its window is, across the desktop: Linked Screens puts the Companions in that order
        sh.told_x = sh.told_x.filter(|_| up);
        if let Some((x, _)) = e.prefs.pos.filter(|_| up && sh.drag.is_none()) {
            let x = x + (r.right - r.left) / 2;
            if sh.told_x != Some(x) {
                sh.told_x = Some(x);
                net::send(net::Cmd::Raw(format!("{{\"t\":\"at\",\"x\":{x}}}")));
            }
        }
        let n = audio::MICS.lock().map(|l| l.clone()).unwrap_or_default();
        if n != mics {
            mics = n;
            if up {
                tell_app(&e.prefs); // a microphone was plugged in or taken out
            }
        }
        let t = audio::TEST.load(Relaxed);
        if t != test_was {
            test_was = t;
            if up {
                tell_app(&e.prefs); // the microphone test has moved on
            }
        }
        if e.prefs != saved || up != online {
            if e.prefs.on_top != saved.on_top {
                sh.on_top(e.prefs.on_top);
            }
            if up {
                tell_app(&e.prefs);
            }
            (saved, online) = (e.prefs.clone(), up);
            changed = Some(now);
        }
        if changed.is_some_and(|t| now.saturating_sub(t) > 1500) {
            changed = None;
            e.prefs.save(state);
        }
        // shaken or falling over: the picture goes to the other window. In before the real one is emptied, and out
        // after it's filled again, so that it never blinks
        // (knocking on the glass, it jumps with each tap)
        let jolt = || e.face.jolt(now).filter(|_| animations()).map(|(y, turn)| crate::play::Tip { x: 0.0, y, turn });
        let tip = e.play.tip.or_else(jolt).filter(|_| shown && genie.is_none() && sh.spring.is_none() && !e.hidden && sh.chat.is_none() && !sh.typing && sh.drag.is_none() && e.team.group().is_none());
        let was_on = stage.on;
        // the firefly flies about over the real window, which stays as it is
        let glow = shown && !sh.under && genie.is_none() && sh.spring.is_none() && !e.hidden && sh.chat.is_none() && e.play.extras.iter().any(|x| matches!(x, crate::play::Extra::Glow { .. }));
        if glow {
            stage.glow(&e.play.extras, sh.body(), sh.skin.side, e.prefs.on_top)?;
        }
        // confetti goes up out of the window and comes down over it
        let popped = e.party.map(|t| now.saturating_sub(t)).filter(|t| *t > crate::face::POP_MS && !glow && tip.is_none() && shown && !sh.under && genie.is_none() && sh.spring.is_none() && !e.hidden && animations());
        if let Some(t) = popped {
            let k = if sh.chat.is_some() { 0.7 * sh.dpi as f32 / 96.0 } else { sh.skin.side as f32 / 480.0 };
            stage.confetti(t - crate::face::POP_MS, sh.body(), k, e.prefs.on_top)?;
        }
        let glow = glow || popped.is_some();
        if let Some(t) = tip {
            let home = sh.rect();
            let size = (sh.skin.w, sh.skin.h, sh.skin.margin);
            sh.skin.tint = e.tint;
            let px = sh.skin.compose(&e.screen.pm, e.prefs.brightness);
            stage.show(px, size, home, t, e.prefs.on_top)?;
            if !was_on {
                sh.sheet.show(sh.h, &vec![0; sh.skin.w * sh.skin.h]);
            }
        } else if was_on && !glow && genie.is_none() && sh.spring.is_none() {
            sh.redraw = true;
        }
        if sh.copied.is_some_and(|c| now.saturating_sub(c.2) > 1500) {
            (sh.copied, sh.redraw) = (None, true);
        }
        if let Some(c) = sh.chat.as_mut() {
            c.copied = sh.copied.map(|c| (c.0, c.1));
        }
        // what they show together goes right across the window
        let whole = !e.hidden && sh.chat.is_none() && e.upd.covers(now);
        sh.redraw |= whole || std::mem::replace(&mut sh.whole, whole);
        // the conversation can change without the eyes moving
        let now_chat = sh.chat.is_some().then(|| (e.log.clone(), e.state(), now / 350, (e.chat_now(), sh.chat.as_ref().map(|c| c.held.clone()), net::with(|s| s.called().to_string())), e.just_cleared(), link::ALL_SET.lock().unwrap().clone(), (e.armed, e.only.clone(), e.tray.clone()), (crate::mail::NOW.lock().unwrap().clone(), e.letter().n, e.passing.clone(), (e.team.task.clone(), e.team.tasks.clone(), sh.chat.as_ref().is_some_and(|c| c.tasks.2)))));
        let news = now_chat != last_chat;
        if !e.hidden && (e.screen.dirty || sh.redraw || news || sh.pull.is_some()) {
            (e.screen.dirty, sh.redraw) = (false, false);
            last_chat = now_chat;
            if sh.chat.is_some() && sh.spring.as_ref().is_some_and(|s| !s.blends(now)) {
                // (springing open: it's drawn when it starts to show)
                sh.redraw = true;
            } else if let Some(c) = sh.chat.as_mut() {
                let ai = net::with(|s| s.ai().to_string());
                (c.now, c.cleared, c.name) = (e.chat_now(), e.just_cleared(), net::with(|s| s.called().to_string()));
                c.ask = (link::ALL_SET.lock().unwrap().clone(), e.armed);
        c.tray = e.tray.clone();
                c.linked(e);
                (c.only, c.before) = (e.only.clone(), e.before.clone());
                c.draw(&e.log, &e.screen.pm, e.state(), &ai, now / 350, sh.dpi, &mut sh.px);
                if genie.is_none() && sh.spring.is_none() && (shown || !animations()) {
                    sh.sheet.show(sh.h, &sh.px);
                }
            } else if (stage.on && (tip.is_some() || genie.is_some() || sh.spring.is_some())) || (!shown && animations()) {
                // the real one is empty meanwhile
            } else {
                let side = (sh.skin.w - 2 * sh.skin.margin).max(1);
                sh.skin.tint = e.tint;
                let px = match e.upd.picture(side, &e.screen.pm, now).filter(|_| whole) {
                    Some(all) => sh.skin.compose_whole(all, e.prefs.brightness),
                    None => sh.skin.compose(&e.screen.pm, e.prefs.brightness),
                };
                sh.sheet.show(sh.h, px);
            }
            if was_on && !glow && tip.is_none() && genie.is_none() && sh.spring.is_none() {
                stage.hide();
            }
            if !shown {
                shown = true;
                let kind = choose_show(e, true).filter(|_| sh.chat.is_none() && !away);
                if kind.is_some_and(|k| e.enter(k, true, false, now, dice())) {
                    sh.empty();
                    let mut g = sh.genie(None, 0.0, now, e);
                    g.show = true;
                    stage.pour(&g)?;
                    genie = Some(g);
                } else if animations() {
                    // the first time, it comes out of the tray
                    sh.empty();
                    let g = sh.genie(None, 0.0, now, e);
                    stage.pour(&g)?;
                    genie = Some(g);
                }
                unsafe {
                    let _ = ShowWindow(sh.h, SW_SHOWNOACTIVATE);
                }
            }
        }
        // springing open or shut, a frame at a time
        if let Some(mut s) = sh.spring.take() {
            if !s.ready && s.t(now) >= s.ready_at() {
                s.ready = true;
                ask.veil(false);
            }
            let whole = s.length();
            // something to show already (a question asked, a page): skip to the last blink
            if s.mv.opening() && s.pour.is_none() && s.ready && !s.settled && e.state() != "Ready" {
                s.begun = s.begun.min(now.saturating_sub(((whole - crate::spring::LID) * 1000.0 / s.speed) as u64));
            }
            // (with a group they have their blink unseen: the drawn ones end open, just where these rest)
            let lead = if s.pour.is_some() { 0.4 * s.speed } else { crate::spring::LID };
            if !s.settled && s.t(now) >= whole - lead {
                s.settled = true;
                e.settle(s.mv == Move::Shut && s.pour.is_none());
            }
            // (the real one only shows at the very end)
            let real = s.blends(now).then(|| sh.picture(e));
            if !stage.spring(&s, now, real.as_ref().map(|(px, w, h)| (&px[..], *w, *h)), e.prefs.on_top)? {
                sh.spring = Some(s);
            } else {
                sh.redraw = true; // the real one takes over with the next frame
            }
        }
        // into the tray or out of it, a frame at a time
        let mut there = false;
        if let Some(g) = &mut genie {
            if !e.hidden {
                (g.px, g.w, g.h) = sh.picture(e); // it's awake on the way out
            }
            let show = e.face.show().copied().filter(|_| g.show);
            if let Some(s) = show {
                let (t, does) = (s.t(now), s.window(s.t(now)));
                let gone = stage.tray(g, does)?;
                g.was = now;
                // (how far it has got, for if it's cut short)
                g.p = match does {
                    Window::Home(..) => 0.0,
                    Window::Pour(p) => p,
                    Window::Fall(_) => 0.3,
                };
                there = s.landed(t);
                if gone && !s.opening {
                    if s.again && !leaving {
                        g.goal = 0.0;
                        if !e.enter(s.kind, true, false, now, dice()) {
                            e.face.end_show(now);
                        }
                    } else {
                        there = true;
                    }
                }
            } else {
                if std::mem::take(&mut g.show) {
                    g.goal = if leaving { 1.0 } else { 0.0 };
                }
                let dt = now.saturating_sub(g.was).min(40) as f32 * e.prefs.show.speed as f32 / 100_000.0 / if g.goal > 0.5 { crate::face::shows::IN } else { crate::face::shows::OUT };
                g.was = now;
                g.p = if g.goal > g.p { (g.p + dt).min(g.goal) } else { (g.p - dt).max(g.goal) };
                if g.p == 0.0 && g.goal == 0.0 {
                    g.landed.get_or_insert(now);
                }
                stage.pour(g)?;
                there = g.p == g.goal && g.landed.is_none_or(|t| now.saturating_sub(t) as f32 >= crate::face::shows::WOBBLE * 1000.0);
            }
        }
        if there {
            genie = None;
            sh.redraw = true; // the real one again, if it's out
            if leaving {
                return Ok(());
            }
        }
        if stage.on && tip.is_none() && genie.is_none() && sh.spring.is_none() && e.hidden {
            stage.hide();
        }
        // 60 frames a second while something is happening, 30 for a face that's only looking about, and hardly
        // anything while it's tucked away. The mouse wakes it at once.
        let busy = genie.is_some() || e.face.show().is_some() || stage.on || sh.drag.is_some() || sh.typing || sh.bar.out > 0.0 || sh.glide.is_some() || sh.snapped.is_some() || sh.pill.on || e.grp.moving() || e.upd.moving(now) || !e.guests.is_empty() || sh.clip.on || sh.touch.is_some() || sh.chat.is_some() || e.play.playing() || e.state() != "Ready";
        let pace = if sh.under && sh.drag.is_none() { 60 } else if busy { 16u32 } else if e.hidden { 60 } else if e.studio() { 66 } else { 33 };
        let left = pace.saturating_sub(begun.elapsed().as_millis() as u32);
        if left > 0 {
            unsafe {
                MsgWaitForMultipleObjectsEx(None, left, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
        }
    }
}
