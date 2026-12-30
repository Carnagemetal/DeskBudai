//! The tray icon, drawn by the bridge itself (it used to be a PowerShell script, which took over 100 MB).
//! Left-click opens the app; right-click has the menu.

#[cfg(not(windows))]
pub fn start(_port: u16) {}
#[cfg(not(windows))]
pub fn remove() {}
#[cfg(windows)]
pub use win::{remove, start};

#[cfg(windows)]
mod win {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed};

    use tracing::{info, warn};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{HSTRING, PCWSTR, w};

    const CLICKED: u32 = WM_APP + 1;
    const OPEN: usize = 1;
    const COMPANION: usize = 2;
    const STUDIO: usize = 3;
    const QUIT: usize = 4;
    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    static ICON: AtomicIsize = AtomicIsize::new(0);
    /// Explorer says this to every window when it (re)starts, and the icon has to be put back
    static TASKBAR: AtomicU32 = AtomicU32::new(0);
    static PORT: OnceLock<u16> = OnceLock::new();
    static RUNTIME: OnceLock<tokio::runtime::Handle> = OnceLock::new();

    fn data() -> NOTIFYICONDATAW {
        let mut d = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: HWND(WINDOW.load(Relaxed) as *mut _),
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: CLICKED,
            hIcon: HICON(ICON.load(Relaxed) as *mut _),
            ..Default::default()
        };
        for (to, from) in d.szTip.iter_mut().zip("DeskBudai".encode_utf16()) {
            *to = from;
        }
        d
    }

    /// Take the icon away: Windows would otherwise show it until the mouse passes over.
    pub fn remove() {
        if WINDOW.load(Relaxed) != 0 {
            // SAFETY: a filled-in structure for a window of ours
            let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &data()) };
        }
    }

    pub fn start(port: u16) {
        let _ = (PORT.set(port), RUNTIME.set(tokio::runtime::Handle::current()));
        std::thread::spawn(|| {
            if let Err(e) = run() {
                warn!("tray: {e}");
            }
        });
    }

    fn run() -> windows::core::Result<()> {
        let file = std::env::temp_dir().join("deskbot.ico");
        std::fs::write(&file, crate::icon::ico()).map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
        // SAFETY: ordinary window set-up on this thread; every pointer passed lives for the call
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let app = GetModuleHandleW(None)?;
            let class = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: app.into(), lpszClassName: w!("DeskBudaiTray"), ..Default::default() };
            RegisterClassW(&class);
            TASKBAR.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
            // a real (never shown) window: message-only ones aren't told when Explorer restarts
            let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("DeskBudaiTray"), w!(""), WS_OVERLAPPED, 0, 0, 0, 0, None, None, Some(app.into()), None)?;
            WINDOW.store(h.0 as isize, Relaxed);
            let (cx, cy) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
            let icon = LoadImageW(None, &HSTRING::from(file.as_os_str()), IMAGE_ICON, cx, cy, LR_LOADFROMFILE)?;
            ICON.store(icon.0 as isize, Relaxed);
            // told when Windows is locked, for signing out then
            if let Err(e) = WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION) {
                warn!("tray: can't tell when Windows is locked: {e}");
            } else {
                crate::profiles::HEARS_LOCK.store(true, Relaxed);
            }
            // at sign-in the taskbar may not be there yet
            for _ in 0..30 {
                if Shell_NotifyIconW(NIM_ADD, &data()).as_bool() {
                    info!("tray icon started");
                    break;
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        Ok(())
    }

    fn menu(h: HWND) -> usize {
        // SAFETY: a menu made, shown and destroyed here
        unsafe {
            let Ok(m) = CreatePopupMenu() else { return 0 };
            let tick = |on: bool| if on { MF_CHECKED } else { MF_UNCHECKED };
            let add = |flags, id, text: &str| {
                let _ = AppendMenuW(m, flags, id, &HSTRING::from(text));
            };
            add(MF_STRING, OPEN, "Open DeskBudai");
            add(MF_STRING | tick(crate::app::hub().cfg().desktop.on), COMPANION, "Windows Companion");
            add(MF_STRING | tick(crate::studio::on()), STUDIO, "Studio Mode");
            let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
            add(MF_STRING, QUIT, "Disconnect (Stop DeskBudai)");
            let _ = SetMenuDefaultItem(m, OPEN as u32, 0);
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            // without this the menu doesn't close when you click somewhere else
            let _ = SetForegroundWindow(h);
            let pick = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, p.x, p.y, None, h, None);
            let _ = PostMessageW(Some(h), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(m);
            pick.0 as usize
        }
    }

    fn act(what: usize) {
        let (Some(rt), Some(port)) = (RUNTIME.get(), PORT.get()) else { return };
        let _in = rt.enter();
        match what {
            OPEN => crate::app::open_window(*port),
            COMPANION => {
                let on = !crate::app::hub().cfg().desktop.on;
                if let Err(e) = crate::app::hub().save(&serde_json::json!({"desktop": {"on": on}})) {
                    warn!("tray: {e:#}");
                }
            }
            STUDIO => {
                crate::studio::set(None);
            }
            QUIT => {
                info!("tray: disconnect asked for: stopping the bridge");
                // the Companions close too, as from the app page: left behind they'd stay on the desktop, cut off, and
                // get in the way of the ones the next start opens
                crate::app::hub().close_desks();
                crate::app::leave(0);
            }
            _ => {}
        }
    }

    extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            CLICKED if lp.0 as u32 == WM_LBUTTONUP => act(OPEN),
            CLICKED if lp.0 as u32 == WM_RBUTTONUP => act(menu(h)),
            WM_WTSSESSION_CHANGE if wp.0 as u32 == WTS_SESSION_LOCK => {
                if let Some(rt) = RUNTIME.get() {
                    let _in = rt.enter();
                    crate::profiles::locked();
                }
            }
            m if m != 0 && m == TASKBAR.load(Relaxed) => {
                // SAFETY: a filled-in structure for a window of ours
                let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &data()) };
            }
            // SAFETY: passes on what Windows sent
            _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
        }
        LRESULT(0)
    }
}
