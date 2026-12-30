//! Typing a question: the words go in a field along the bottom of the desktop DeskBudai, which is
//! there after its face is clicked. The field is part of the bot's picture (skin.rs); this is the
//! small window over it that takes the keyboard, which the bot itself never does, and gives it back
//! when it closes. Enter asks and leaves the field open for the next question; Esc, or a click in
//! another program, closes it (what was typed is kept).

use crate::net;
use std::cell::{Cell, RefCell};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE, VK_RETURN};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

/// The bridge takes this many characters.
const MOST: usize = 1000;
const FIELD: COLORREF = {
    let (r, g, b) = crate::skin::FIELD;
    COLORREF((b as u32) << 16 | (g as u32) << 8 | r as u32)
};
const TEXT: COLORREF = COLORREF(0x00F7_F7F7);
const HINT: COLORREF = COLORREF(0x00A8_9A98);

thread_local! {
    static USUAL: Cell<WNDPROC> = const { Cell::new(None) };
    static BRUSH: Cell<HBRUSH> = const { Cell::new(HBRUSH(std::ptr::null_mut())) };
    static HINT_TEXT: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
    static ASKED: Cell<bool> = const { Cell::new(false) };
    static CLOSED: Cell<Option<bool>> = const { Cell::new(None) };
    static COPY: Cell<bool> = const { Cell::new(false) };
    /// a picture can be pasted here now, and one has been
    static PICS: Cell<bool> = const { Cell::new(false) };
    static PASTED: Cell<bool> = const { Cell::new(false) };
}

extern "system" fn frame_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CTLCOLOREDIT => {
                let dc = HDC(wp.0 as *mut _);
                SetTextColor(dc, TEXT);
                SetBkColor(dc, FIELD);
                LRESULT(BRUSH.with(|b| b.get()).0 as isize)
            }
            // another program was clicked
            WM_ACTIVATE if wp.0 & 0xFFFF == 0 => {
                CLOSED.with(|c| c.set(Some(false)));
                LRESULT(0)
            }
            WM_CLOSE => {
                CLOSED.with(|c| c.set(Some(true)));
                LRESULT(0)
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}

extern "system" fn edit_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_KEYDOWN if wp.0 == VK_RETURN.0 as usize => {
                ASKED.with(|a| a.set(true));
                return LRESULT(0);
            }
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => {
                CLOSED.with(|c| c.set(Some(true)));
                return LRESULT(0);
            }
            // Enter and Esc beep in a one-line box; Ctrl+A selects everything
            WM_CHAR if wp.0 == 13 || wp.0 == 27 => return LRESULT(0),
            WM_CHAR if wp.0 == 1 => {
                SendMessageW(h, 0x00B1, Some(WPARAM(0)), Some(LPARAM(-1))); // EM_SETSEL
                return LRESULT(0);
            }
            // Ctrl+V with a picture copied (WM_PASTE: from the menu)
            WM_CHAR | WM_PASTE if (msg == WM_PASTE || wp.0 == 22) && PICS.with(|p| p.get()) && crate::pics::can_paste() => {
                PASTED.with(|p| p.set(true));
                return LRESULT(0);
            }
            // Ctrl+C with nothing marked in the field is for the words marked in the chat box
            WM_CHAR if wp.0 == 3 => {
                let at = SendMessageW(h, 0x00B0, None, None).0 as u32; // EM_GETSEL
                if at & 0xFFFF == at >> 16 {
                    COPY.with(|c| c.set(true));
                    return LRESULT(0);
                }
            }
            _ => {}
        }
        let r = CallWindowProcW(USUAL.with(|u| u.get()), h, msg, wp, lp);
        if msg == WM_PAINT && GetWindowTextLengthW(h) == 0 {
            // empty: say what it's for
            let dc = GetDC(Some(h));
            let font = HGDIOBJ(SendMessageW(h, WM_GETFONT, None, None).0 as *mut _);
            let old = SelectObject(dc, font);
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, HINT);
            let mut rc = RECT::default();
            let _ = GetClientRect(h, &mut rc);
            rc.left += 2;
            HINT_TEXT.with(|t| DrawTextW(dc, &mut t.borrow_mut(), &mut rc, DT_LEFT | DT_TOP | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX));
            SelectObject(dc, old);
            ReleaseDC(Some(h), dc);
        }
        r
    }
}

/// Intercom is open and nobody is picked yet (see `Ask::instead`).
pub const NOBODY: &str = "?";

pub struct Ask {
    h: HWND,
    edit: HWND,
    font: HFONT,
    font_for: u32,
    /// where it was last put, and its size
    at: (i32, i32, i32, i32),
    /// the program that had the keyboard before
    front: HWND,
    pub open: bool,
    /// it belongs to the conversation box: another program being clicked doesn't close it
    pub stay: bool,
    veiled: bool,
    over: HWND,
    /// something is being worked out: Esc stops that first, and has just been pressed for it
    pub busy: bool,
    stop: bool,
    typed: i32,
    /// the field is searching the history: Enter doesn't ask, and this is what was being typed before
    searching: Option<String>,
    /// the hint while what is typed is for someone else than the AI
    other: Option<String>,
    /// who that is ("" for the AI), and what was half typed for each of the rest: it never goes to anyone else
    whose: String,
    drafts: std::collections::HashMap<String, String>,
    /// in a group: who the next message goes to, and its AI
    to: Option<(String, String)>,
    /// pictures wait to go with the question, so it can be sent with no words
    pub with: bool,
}

impl Ask {
    /// `bot`: the bot's window, which this one always stays in front of.
    pub fn new(inst: HINSTANCE, bot: HWND) -> anyhow::Result<Ask> {
        unsafe {
            let field = CreateSolidBrush(FIELD);
            BRUSH.with(|b| b.set(field));
            let class = w!("DeskBudaiAsk");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(frame_proc),
                hInstance: inst,
                lpszClassName: class,
                hbrBackground: field,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                anyhow::bail!("can't make the typing box: {:?}", GetLastError());
            }
            let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, class, w!("Ask DeskBudai"), WS_POPUP | WS_CLIPCHILDREN, 0, 0, 100, 30, Some(bot), None, Some(inst), None)?;
            let edit = CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), PCWSTR::null(), WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32), 0, 0, 10, 10, Some(h), None, Some(inst), None)?;
            SendMessageW(edit, 0x00C5, Some(WPARAM(MOST)), None); // EM_LIMITTEXT
            let usual = SetWindowLongPtrW(edit, GWLP_WNDPROC, edit_proc as *const () as isize);
            // SAFETY: that is the box's own window procedure, as Windows gave it
            USUAL.with(|u| u.set(std::mem::transmute::<isize, WNDPROC>(usual)));
            Ok(Ask { h, edit, font: HFONT::default(), font_for: 0, at: (0, 0, 0, 0), front: HWND::default(), open: false, stay: false, veiled: false, over: bot, busy: false, stop: false, typed: 0, searching: None, other: None, whose: String::new(), drafts: Default::default(), to: None, with: false })
        }
    }

    /// Keep it over the field, `(x, y, w, hgt)` on the desktop.
    pub fn follow(&mut self, (x, y, w, hgt): (i32, i32, i32, i32), dpi: u32) {
        let k = |v: i32| v * dpi as i32 / 96;
        if self.at == (x, y, w, hgt) && self.font_for == dpi {
            return;
        }
        unsafe {
            if self.font_for != dpi {
                let f = CreateFontW(-k(16), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI"));
                SendMessageW(self.edit, WM_SETFONT, Some(WPARAM(f.0 as usize)), Some(LPARAM(1)));
                if !self.font.is_invalid() {
                    let _ = DeleteObject(self.font.into());
                }
                (self.font, self.font_for) = (f, dpi);
            }
            let line = k(22).min(hgt);
            let _ = SetWindowPos(self.edit, None, 0, (hgt - line) / 2, w, line, SWP_NOZORDER | SWP_NOACTIVATE);
            let _ = SetWindowPos(self.h, None, x, y, w, hgt, SWP_NOZORDER | SWP_NOACTIVATE);
        }
        self.at = (x, y, w, hgt);
    }

    /// Keep it out of sight, though the keyboard still goes to it.
    pub fn veil(&mut self, on: bool) {
        if on != self.veiled {
            self.veiled = on;
            // SAFETY: Windows owns the region once it's set
            unsafe {
                let nothing = if on { Some(CreateRectRgn(0, 0, 1, 1)) } else { None };
                SetWindowRgn(self.h, nothing, true);
            }
        }
    }
    /// Open it (call follow first) and take the keyboard.
    pub fn show(&mut self) {
        unsafe {
            if !self.open {
                let f = GetForegroundWindow();
                self.front = if f == self.h { HWND::default() } else { f };
            }
            self.hint();
            CLOSED.with(|c| c.set(None));
            ASKED.with(|a| a.set(false));
            self.open = true;
            let _ = ShowWindow(self.h, SW_SHOWNORMAL);
            let _ = SetWindowPos(self.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
            let _ = SetForegroundWindow(self.h);
            let _ = SetFocus(Some(self.edit));
        }
    }

    /// Which window it's over, and always in front of: the bot's own, or the bar under a group.
    pub fn over(&mut self, h: HWND) {
        if self.over != h {
            self.over = h;
            unsafe {
                SetWindowLongPtrW(self.h, GWLP_HWNDPARENT, h.0 as isize);
                let _ = SetWindowPos(self.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    /// Put it away, and if asked to, give the keyboard back to the program that had it.
    pub fn close(&mut self, give_back: bool) {
        self.open = false;
        unsafe {
            let _ = ShowWindow(self.h, SW_HIDE);
            if give_back && !self.front.is_invalid() {
                let _ = SetForegroundWindow(self.front);
            }
        }
    }
    /// How far along the field the next letter goes: 0 at its left end, 1 at its right.
    pub fn caret(&self) -> f32 {
        unsafe {
            let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            if GetGUIThreadInfo(windows::Win32::System::Threading::GetCurrentThreadId(), &mut g).is_err() || g.hwndCaret != self.edit {
                return 0.0;
            }
            (g.rcCaret.left as f32 / self.at.2.max(1) as f32).clamp(0.0, 1.0)
        }
    }
    /// Has anything been typed since the last time this was asked?
    pub fn letters(&self) -> usize {
        self.typed.max(0) as usize
    }
    pub fn typing(&mut self) -> bool {
        let n = if self.open { unsafe { GetWindowTextLengthW(self.edit) } } else { 0 };
        n != std::mem::replace(&mut self.typed, n) && n > 0
    }

    /// Send what's typed, as Enter does. False if there's nothing to send.
    pub fn enter(&self) -> bool {
        let some = self.open && self.searching.is_none() && (self.with || !self.text().trim().is_empty());
        if some {
            ASKED.with(|a| a.set(true));
        }
        some
    }
    /// Copy words to the clipboard.
    pub fn copy(&self, t: &str) -> windows::core::Result<()> {
        use windows::Win32::Foundation::{GlobalFree, HANDLE};
        use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
        use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
        let w: Vec<u16> = t.replace('\n', "\r\n").encode_utf16().chain([0]).collect();
        // (13 is CF_UNICODETEXT. Once Windows has taken the memory it's Windows' to free)
        unsafe {
            OpenClipboard(Some(self.h))?;
            let put = (|| {
                EmptyClipboard()?;
                let m = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2)?;
                let p = GlobalLock(m) as *mut u16;
                if p.is_null() {
                    let _ = GlobalFree(Some(m));
                    return Err(windows::core::Error::from_thread());
                }
                std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len());
                let _ = GlobalUnlock(m);
                SetClipboardData(13, Some(HANDLE(m.0))).map(|_| ()).inspect_err(|_| {
                    let _ = GlobalFree(Some(m));
                })
            })();
            let _ = CloseClipboard();
            put
        }
    }

    pub fn text(&self) -> String {
        let mut b = [0u16; MOST + 1];
        let n = unsafe { GetWindowTextW(self.edit, &mut b) }.max(0) as usize;
        String::from_utf16_lossy(&b[..n])
    }
    /// What's typed is for someone else than the AI (Intercom): what the empty field says then.
    pub fn instead(&mut self, hint: Option<String>, whose: &str) {
        if whose != self.whose {
            let typed = self.searching.take().unwrap_or_else(|| self.text());
            let was = std::mem::replace(&mut self.whose, whose.into());
            let mut next = self.drafts.remove(whose).unwrap_or_default();
            // typed before anyone was picked: it's for whoever is picked now
            if was == NOBODY && !whose.is_empty() && next.is_empty() {
                next = typed;
            } else if !typed.trim().is_empty() {
                self.drafts.insert(was, typed);
            }
            self.put(&next);
            ASKED.with(|a| a.set(false));
            self.hint();
        }
        if hint != self.other {
            self.other = hint;
            self.hint();
        }
    }
    /// Have this in the field, with the caret after it.
    pub fn put(&self, t: &str) {
        let w: Vec<u16> = t.encode_utf16().chain([0]).collect();
        let end = w.len() - 1;
        unsafe {
            let _ = SetWindowTextW(self.edit, PCWSTR(w.as_ptr()));
            SendMessageW(self.edit, 0x00B1, Some(WPARAM(end)), Some(LPARAM(end as isize))); // EM_SETSEL
        }
    }
    /// What the empty field says.
    fn hint(&self) {
        let t = self.hint_text();
        HINT_TEXT.with(|h| *h.borrow_mut() = t.encode_utf16().collect());
        unsafe {
            let _ = InvalidateRect(Some(self.edit), None, true);
        }
    }
    pub fn hint_text(&self) -> String {
        let (bot, ai) = self.to.clone().unwrap_or_else(|| net::with(|s| (s.called().to_string(), s.ai().to_string())));
        if self.searching.is_some() { "Search your chats".to_string() } else if let Some(h) = &self.other { h.to_string() } else if self.stay || self.to.is_some() { format!("Message {bot} ({ai})") } else { format!("Ask {ai}...") }
    }
    /// Who the next message goes to, when that's not simply this Companion.
    pub fn is_for(&mut self, to: Option<(String, String)>) {
        if to != self.to {
            self.to = to;
            self.hint();
        }
    }
    /// Use the field to search, or give it back to asking. Says what's being searched for.
    pub fn search(&mut self, on: bool) -> String {
        if on != self.searching.is_some() {
            let now = self.text();
            let next = if on {
                self.searching = Some(now);
                String::new()
            } else {
                self.searching.take().unwrap_or_default()
            };
            let next: Vec<u16> = next.encode_utf16().chain([0]).collect();
            unsafe {
                let _ = SetWindowTextW(self.edit, PCWSTR(next.as_ptr()));
            }
            self.hint();
        }
        if on { self.text() } else { String::new() }
    }

    /// Esc was pressed to stop what's being worked out.
    pub fn stopped(&mut self) -> bool {
        std::mem::take(&mut self.stop)
    }
    /// Pictures can be pasted now, or not.
    pub fn takes(&self, pics: bool) {
        PICS.with(|p| p.set(pics && self.searching.is_none()));
    }
    /// What was pasted, if it was pictures.
    pub fn pasted(&self) -> Vec<crate::pics::From> {
        if PASTED.with(|p| p.take()) { crate::pics::paste(self.h) } else { vec![] }
    }
    /// Ctrl+C was pressed for the words marked in the chat box.
    pub fn wants_copy(&self) -> bool {
        COPY.with(|c| c.take())
    }
    /// A question that was just asked with Enter; also closes the box when that was asked for.
    pub fn poll(&mut self) -> Option<String> {
        if !self.open {
            return None;
        }
        if let Some(give_back) = CLOSED.with(|c| c.take()).filter(|esc| *esc || !self.stay && !crate::pics::PICKING.load(std::sync::atomic::Ordering::Relaxed)) {
            if give_back && self.busy && self.searching.is_none() {
                self.stop = true;
                return None;
            }
            self.close(give_back);
            return None;
        }
        if !ASKED.with(|a| a.take()) || self.searching.is_some() {
            return None;
        }
        let mut b = [0u16; MOST + 1];
        let n = unsafe { GetWindowTextW(self.edit, &mut b) }.max(0) as usize;
        let t = String::from_utf16_lossy(&b[..n]).trim().to_string();
        if t.is_empty() && !self.with {
            return None;
        }
        unsafe {
            let _ = SetWindowTextW(self.edit, w!(""));
        }
        Some(t)
    }
}
