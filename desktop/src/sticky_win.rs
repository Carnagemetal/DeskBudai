//! The stickies' windows (what's in them is sticky.rs): one for each, see-through and borderless like the companion's own.
//! They lie among the other windows, not on top of them, and never take the keyboard. All on the window's own thread.

use crate::link;
use crate::net::{self, Cmd};
use crate::prefs::Prefs;
use crate::sticky::{self, Area, Board, Hit, Item, Picture};
use crate::win::{Sheet, cursor_pos};
use std::cell::RefCell;
use std::collections::VecDeque;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, HMONITOR, MONITORINFO, MonitorFromPoint, MonitorFromWindow};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("DeskBudaiSticky");

enum Ev {
    Down(i32, i32),
    Up(i32, i32),
    Move,
    /// the mouse was taken by something else
    Lost,
    Dpi(u32),
    /// a monitor came or went
    Screens,
}
thread_local! {
    /// What has happened, and to which window. One that has been closed meanwhile is simply not found.
    static EVS: RefCell<VecDeque<(isize, Ev)>> = const { RefCell::new(VecDeque::new()) };
}

/// The part of a screen that windows can use.
fn work_area(m: HMONITOR) -> Area {
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(m, &mut mi);
    }
    (mi.rcWork.left, mi.rcWork.top, mi.rcWork.right, mi.rcWork.bottom)
}
extern "system" fn sticky_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let push = |e| EVS.with(|q| q.borrow_mut().push_back((h.0 as isize, e)));
    let (x, y) = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32);
    match msg {
        // held from the press itself, so letting go outside it is always heard
        WM_LBUTTONDOWN => {
            push(Ev::Down(x, y));
            unsafe { SetCapture(h) };
        }
        WM_LBUTTONUP => {
            push(Ev::Up(x, y));
            let _ = unsafe { ReleaseCapture() };
        }
        WM_MOUSEMOVE => push(Ev::Move),
        WM_CAPTURECHANGED => push(Ev::Lost),
        WM_DPICHANGED => push(Ev::Dpi((wp.0 & 0xFFFF) as u32)),
        WM_DISPLAYCHANGE => push(Ev::Screens),
        WM_CLOSE => {} // only its own × closes it
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

/// The mouse button is down on one.
struct Press {
    hit: Hit,
    /// from its corner to the mouse, and where the mouse was
    grab: (i32, i32),
    from: (i32, i32),
    moved: bool,
}

struct Note {
    h: HWND,
    item: Item,
    /// what's where in it (its pixels are Windows' once they're shown)
    pic: Picture,
    /// its top left corner on the desktop, without its shadow
    at: (i32, i32),
    dpi: u32,
    /// the second its timers were last drawn for
    sec: i64,
    press: Option<Press>,
}
impl Drop for Note {
    fn drop(&mut self) {
        // SAFETY: made in `open` by this thread, and closed only here
        unsafe {
            let _ = DestroyWindow(self.h);
        }
    }
}

fn unix() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

impl Note {
    /// A window for it at `at`, not showing yet.
    fn open(inst: HINSTANCE, item: Item, dark: bool, at: (i32, i32)) -> anyhow::Result<Note> {
        // (its name on the window would be read by anything that lists windows)
        let h = unsafe { CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, CLASS, w!("DeskBudai sticky"), WS_POPUP, at.0, at.1, 10, 10, None, None, Some(inst), None)? };
        let dpi = unsafe { GetDpiForWindow(h) }.max(72);
        let sec = unix();
        let pic = sticky::draw(&item, dark, dpi as f32 / 96.0, sec);
        Ok(Note { h, item, pic, at, dpi, sec, press: None })
    }
    fn draw(&mut self, dark: bool) {
        self.sec = unix();
        self.pic = sticky::draw(&self.item, dark, self.dpi as f32 / 96.0, self.sec);
        self.show();
    }
    /// Hand its picture to Windows, which keeps it from then on.
    fn show(&mut self) {
        let m = self.pic.margin as i32;
        let px = std::mem::take(&mut self.pic.px);
        match Sheet::new(self.pic.w, self.pic.h) {
            Ok(s) => s.show_at(self.h, &px, Some(POINT { x: self.at.0 - m, y: self.at.1 - m })),
            Err(e) => eprintln!("a sticky can't be drawn: {e:#}"),
        }
    }
    fn go(&mut self, at: (i32, i32)) {
        if at != self.at {
            self.at = at;
            let m = self.pic.margin as i32;
            unsafe {
                let _ = SetWindowPos(self.h, None, at.0 - m, at.1 - m, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
    }
    /// The part of its screen (the nearest one, if it's on none) that windows can use.
    fn screen(&self) -> Area {
        work_area(unsafe { MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST) })
    }
    /// Where it can be seen, if it belongs at `at`.
    fn home(&self, at: (i32, i32)) -> (i32, i32) {
        sticky::home(at, self.pic.size(), self.screen(), self.dpi as f32 / 96.0)
    }
    /// In front of the other windows, but not staying there; or behind them all.
    fn place(&self, front: bool) {
        let to = |after| unsafe {
            let _ = SetWindowPos(self.h, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        };
        if front {
            // Windows doesn't let one that isn't being worked in go straight to the front
            to(HWND_TOPMOST);
            to(HWND_NOTOPMOST);
        } else {
            to(HWND_BOTTOM);
        }
    }
    fn area(&self) -> Area {
        let (w, h) = self.pic.size();
        (self.at.0, self.at.1, self.at.0 + w, self.at.1 + h)
    }
}

pub struct Stickies {
    inst: HINSTANCE,
    notes: Vec<Note>,
    dark: bool,
    /// the first ones have been shown
    begun: bool,
}
impl Stickies {
    pub fn new(inst: HINSTANCE) -> anyhow::Result<Stickies> {
        unsafe {
            let c = WNDCLASSW { lpfnWndProc: Some(sticky_proc), hInstance: inst, lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() };
            if RegisterClassW(&c) == 0 {
                anyhow::bail!("can't make the stickies: {:?}", GetLastError());
            }
        }
        Ok(Stickies { inst, notes: vec![], dark: false, begun: false })
    }
    /// Close them all: it's going.
    pub fn clear(&mut self) {
        self.notes.clear();
    }

    /// Once a frame: what the bridge sent, what the mouse did, and the timers. `bot` is the companion's own window. Nothing is
    /// drawn unless something has changed.
    pub fn tick(&mut self, prefs: &mut Prefs, bot: Area, dpi: u32) {
        let news = link::STICKIES.lock().unwrap().take();
        if let Some(b) = news {
            self.set(b, prefs, bot, dpi);
        }
        while let Some((h, ev)) = EVS.with(|q| q.borrow_mut().pop_front()) {
            let dark = self.dark;
            if let Some(n) = self.notes.iter_mut().find(|n| n.h.0 as isize == h) {
                happened(n, ev, dark, prefs);
            }
        }
        if self.notes.iter().any(|n| n.item.ticking()) {
            let now = unix();
            for n in self.notes.iter_mut().filter(|n| n.sec != now && n.item.ticking()) {
                n.draw(self.dark);
            }
        }
    }

    fn set(&mut self, b: Board, prefs: &mut Prefs, bot: Area, dpi: u32) {
        let look = b.dark != self.dark;
        self.dark = b.dark;
        self.notes.retain(|n| b.items.iter().any(|i| i.id == n.item.id));
        for i in b.items {
            if let Some(n) = self.notes.iter_mut().find(|n| n.item.id == i.id) {
                if n.item != i || look {
                    n.item = i;
                    n.draw(b.dark);
                }
                continue;
            }
            // one without a place goes near the companion first, to see how big it is there
            let (id, saved) = (i.id, prefs.sticky(i.id));
            let mut n = match Note::open(self.inst, i, b.dark, saved.unwrap_or((bot.0, bot.1))) {
                Ok(n) => n,
                Err(e) => {
                    eprintln!("can't show a sticky: {e:#}");
                    continue;
                }
            };
            n.at = match saved {
                Some(at) => n.home(at),
                None => {
                    let taken: Vec<Area> = [bot].into_iter().chain(self.notes.iter().map(Note::area)).collect();
                    let at = sticky::fresh(n.pic.size(), &taken, n.screen(), dpi as f32 / 96.0);
                    prefs.put_sticky(id, at);
                    at
                }
            };
            n.show();
            // those from before lie under whatever is open; one that's just been asked for is seen
            n.place(self.begun);
            self.notes.push(n);
        }
        self.begun = true;
    }
}

fn happened(n: &mut Note, ev: Ev, dark: bool, prefs: &mut Prefs) {
    match ev {
        Ev::Down(x, y) => {
            let Some(hit) = n.pic.hit(x, y) else { return };
            let from = cursor_pos();
            n.press = Some(Press { hit, grab: (from.0 - n.at.0, from.1 - n.at.1), from, moved: false });
            n.place(true);
        }
        Ev::Move => {
            let (x, y) = cursor_pos();
            let Some(p) = n.press.as_mut().filter(|p| p.hit == Hit::Body) else { return };
            p.moved |= (x - p.from.0).abs() + (y - p.from.1).abs() >= 4;
            if p.moved {
                let to = (x - p.grab.0, y - p.grab.1);
                n.go(to);
            }
        }
        Ev::Up(x, y) => {
            let Some(p) = n.press.take() else { return };
            if p.moved {
                put_down(n, prefs);
            } else if n.pic.hit(x, y) == Some(p.hit) {
                click(n.item.id, p.hit);
            }
        }
        Ev::Lost => {
            if n.press.take().is_some_and(|p| p.moved) {
                put_down(n, prefs);
            }
        }
        Ev::Dpi(d) => {
            let d = d.max(72);
            if let Some(p) = &mut n.press {
                // held at the same spot of it, now that it's another size
                p.grab = (p.grab.0 * d as i32 / n.dpi as i32, p.grab.1 * d as i32 / n.dpi as i32);
            }
            n.dpi = d;
            n.draw(dark);
        }
        Ev::Screens => {
            // back where it belongs, if that screen is there again
            let saved = prefs.sticky(n.item.id).unwrap_or(n.at);
            // (judged by the screen that place is on, not the one it was moved to meanwhile)
            let k = n.dpi as f32 / 96.0;
            let grip = POINT { x: saved.0 + (45.0 * k) as i32, y: saved.1 + (10.0 * k) as i32 };
            let area = work_area(unsafe { MonitorFromPoint(grip, MONITOR_DEFAULTTONEAREST) });
            n.go(sticky::home(saved, n.pic.size(), area, k));
        }
    }
}

/// It was dragged here, so here it stays (unless it can't be reached here).
fn put_down(n: &mut Note, prefs: &mut Prefs) {
    let at = n.home(n.at);
    n.go(at);
    prefs.put_sticky(n.item.id, at);
}

/// The bridge makes the change and sends the stickies again: until then nothing looks different, so a click that didn't
/// arrive is never shown as done.
fn click(id: u64, hit: Hit) {
    let Some(m) = sticky::message(id, hit) else { return };
    let up = net::with(|s| s.link == net::Link::Online);
    if !up || net::CMDS.try_send(Cmd::Raw(m)).is_err() {
        net::say_error("The bridge isn't answering, so that wasn't saved. Try again in a moment.");
    }
}
