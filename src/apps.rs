//! The PC's apps: the list to pick from for "Open an app" buttons, opening one (or bringing it to the
//! front when it's already open), closing one, and which app is in front (for app-aware pages).

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct AppInfo {
    pub name: String,
    /// what to start: `shell:AppsFolder\<id>` for Start-menu apps
    pub target: String,
    /// the program's file name when it can be told from the app id (to find its window)
    pub exe: String,
    /// a Steam game's folder: whatever runs from in there is the game
    #[serde(skip)]
    pub dir: String,
}

/// The program's file name from a path, lower case: "C:\...\Spotify.exe" -> "spotify.exe".
pub fn exe_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or("").trim_matches('"').to_lowercase()
}

/// Turn the Start menu's list (Name, AppID) into apps. Win32 apps' ids are often a path, which gives
/// the program's name; Store apps' ids aren't.
pub fn from_start_apps(json: &str) -> Vec<AppInfo> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let items = match v {
        serde_json::Value::Array(a) => a,
        o @ serde_json::Value::Object(_) => vec![o],
        _ => vec![],
    };
    let mut out: Vec<AppInfo> = items
        .iter()
        .filter_map(|i| {
            let name = i["Name"].as_str()?.trim().to_string();
            let id = i["AppID"].as_str()?.trim().to_string();
            if name.is_empty() || id.is_empty() {
                return None;
            }
            let exe = if id.to_lowercase().ends_with(".exe") { exe_name(&id) } else { String::new() };
            Some(AppInfo { name, target: format!("shell:AppsFolder\\{id}"), exe, dir: String::new() })
        })
        .collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out.dedup_by(|a, b| a.name == b.name && a.target == b.target);
    out
}

/// The list as last read: asking Windows for it takes a second or more, too long to wait for after "open Spotify".
static KNOWN: Mutex<Option<(Instant, Arc<Vec<AppInfo>>)>> = Mutex::new(None);

/// The list, read now.
pub fn list() -> Result<Vec<AppInfo>> {
    let mut l = read_list()?;
    crate::steam::add(&mut l, crate::steam::games());
    *KNOWN.lock().unwrap() = Some((Instant::now(), Arc::new(l.clone())));
    Ok(l)
}
/// The list as last read, and how long ago that was.
pub fn known() -> Option<(Duration, Arc<Vec<AppInfo>>)> {
    KNOWN.lock().unwrap().as_ref().map(|(t, l)| (t.elapsed(), l.clone()))
}
/// Have a list no more than ten minutes old, without waiting for it.
pub fn warm() {
    static READING: AtomicBool = AtomicBool::new(false);
    if known().is_some_and(|k| k.0 < Duration::from_secs(600)) || READING.swap(true, Relaxed) {
        return;
    }
    tokio::task::spawn_blocking(|| {
        if let Err(e) = list() {
            tracing::debug!("the app list: {e:#}");
        }
        READING.store(false, Relaxed);
    });
}

#[cfg(windows)]
fn read_list() -> Result<Vec<AppInfo>> {
    use std::os::windows::process::CommandExt;
    let o = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-StartApps | Select-Object Name,AppID | ConvertTo-Json -Compress"])
        .creation_flags(0x0800_0000)
        .output()?;
    if !o.status.success() {
        bail!("couldn't list the apps: {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or(""));
    }
    Ok(from_start_apps(&String::from_utf8_lossy(&o.stdout)))
}
#[cfg(not(windows))]
fn read_list() -> Result<Vec<AppInfo>> {
    // for testing elsewhere: a Get-StartApps-style JSON file
    match std::env::var("DESKBOT_TEST_APPS") {
        Ok(p) => Ok(from_start_apps(&std::fs::read_to_string(p)?)),
        Err(_) => bail!("the app list comes from Windows"),
    }
}

/// Open the app; if `exe` is given and one of its windows is open, bring that to the front instead.
/// Returns true when an open window was brought to the front.
pub fn open(target: &str, exe: &str) -> Result<bool> {
    let target = target.trim();
    if target.is_empty() {
        bail!("no app chosen for this button");
    }
    if !exe.is_empty() && win::bring_to_front(&exe.to_lowercase()) {
        return Ok(true);
    }
    // a Steam game that's already running has no program name to look for, only its folder
    if target.starts_with("steam://") {
        if let Some(g) = known().and_then(|k| k.1.iter().find(|a| a.target == target).cloned()) {
            if open_windows().iter().any(|w| belongs(w, &g.name, "", &g.dir) && win::focus(w.hwnd)) {
                return Ok(true);
            }
        }
    }
    if std::env::var_os("DESKBOT_DRYRUN").is_some() {
        tracing::warn!("DRY RUN: would open {target}");
        return Ok(false);
    }
    if target.to_lowercase().starts_with("shell:appsfolder") {
        std::process::Command::new("explorer.exe").arg(target).spawn()?;
    } else {
        open::that(target)?;
    }
    Ok(false)
}

/// A window that's open: the program's whole path, and its title.
#[derive(Clone, Debug)]
pub struct Window {
    pub hwnd: isize,
    pub path: String,
    pub title: String,
}

pub fn open_windows() -> Vec<Window> {
    win::open_windows()
}

/// Whether a window is this app's. A Steam game is what runs from its folder; an app with a known program
/// name is that program; otherwise (most Store apps) the program is named like it, or the title is just its name.
pub fn belongs(w: &Window, name: &str, exe: &str, dir: &str) -> bool {
    let file = exe_name(&w.path);
    // never our own windows, or the desktop itself (closing that asks to shut the PC down)
    if file.starts_with("deskbot") || w.title == "Program Manager" {
        return false;
    }
    if !dir.is_empty() {
        let tidy = |t: &str| t.replace('/', "\\").trim_end_matches('\\').to_lowercase();
        return tidy(&w.path).starts_with(&format!("{}\\", tidy(dir)));
    }
    if w.title.is_empty() {
        return false;
    }
    if !exe.is_empty() {
        return same_program(&file, exe);
    }
    let squash = |t: &str| t.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    !squash(name).is_empty() && (squash(file.trim_end_matches(".exe")) == squash(name) || w.title.trim().eq_ignore_ascii_case(name.trim()))
}

/// How asking an app to close went.
#[derive(Debug, PartialEq)]
pub enum Closed {
    Yes,
    /// it's still there: most likely asking about unsaved work
    Waiting,
    /// Windows wouldn't pass the request on (a program run as administrator)
    Refused,
}

/// Ask these windows to close, as their X buttons do: nothing is forced, so unsaved work is asked about.
pub fn close(windows: &[Window]) -> Closed {
    if std::env::var_os("DESKBOT_DRYRUN").is_some() {
        for w in windows {
            tracing::warn!("DRY RUN: would close {}", exe_name(&w.path));
        }
        return Closed::Yes;
    }
    if windows.iter().filter(|w| win::ask_to_close(w.hwnd)).count() == 0 {
        return Closed::Refused;
    }
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(100));
        if !windows.iter().any(|w| win::showing(w.hwnd)) {
            return Closed::Yes;
        }
    }
    Closed::Waiting
}

/// The app in front: (program file name in lower case, window title).
pub fn foreground() -> Option<(String, String)> {
    win::foreground()
}

/// Every program's open windows, as "program|window title".
pub fn windows_open() -> Vec<String> {
    win::windows_open()
}

/// The window in front now, to go back to it afterwards.
pub fn front_window() -> Option<isize> {
    win::front_window()
}

/// Bring the first open window of any of these programs to the front.
pub fn focus_exe(exes: &[&str]) -> bool {
    exes.iter().any(|e| win::bring_to_front(e))
}

/// Whether a program's file name is the one meant: "spotify.exe" only itself, while "cubase", without the .exe,
/// covers Cubase 13, 14 and so on.
pub fn same_program(exe: &str, want: &str) -> bool {
    let (exe, want) = (exe.trim().to_lowercase(), want.trim().to_lowercase());
    !want.is_empty() && if want.ends_with(".exe") { exe == want } else { exe.starts_with(&want) }
}
/// Bring a program's window to the front, named as for same_program.
pub fn focus_program(want: &str) -> bool {
    win::bring_to_front(want)
}

/// Put a window back in front.
pub fn restore_window(w: isize) {
    win::focus(w);
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;

    type Hwnd = isize;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetForegroundWindow() -> Hwnd;
        fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
        fn GetWindowTextW(hwnd: Hwnd, buf: *mut u16, len: i32) -> i32;
        fn EnumWindows(cb: extern "system" fn(Hwnd, isize) -> i32, lparam: isize) -> i32;
        fn IsWindowVisible(hwnd: Hwnd) -> i32;
        fn IsIconic(hwnd: Hwnd) -> i32;
        fn GetWindow(hwnd: Hwnd, cmd: u32) -> Hwnd;
        fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: Hwnd) -> i32;
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
        fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize);
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn QueryFullProcessImageNameW(h: *mut c_void, flags: u32, buf: *mut u16, len: *mut u32) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const GW_OWNER: u32 = 4;
    const SW_RESTORE: i32 = 9;

    fn exe_of(hwnd: Hwnd) -> Option<String> {
        path_of(hwnd).map(|p| super::exe_name(&p))
    }
    fn path_of(hwnd: Hwnd) -> Option<String> {
        // SAFETY: plain Win32 calls with buffers we own; the handle is closed before returning
        unsafe {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 {
                return None;
            }
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0;
            CloseHandle(h);
            ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
        }
    }
    fn title_of(hwnd: Hwnd) -> String {
        let mut buf = [0u16; 512];
        // SAFETY: the buffer is ours and its length is passed
        let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    pub fn foreground() -> Option<(String, String)> {
        // SAFETY: no arguments
        let h = unsafe { GetForegroundWindow() };
        if h == 0 {
            return None;
        }
        Some((exe_of(h)?, title_of(h)))
    }

    struct Find {
        exe: String,
        found: Hwnd,
    }
    extern "system" fn each(hwnd: Hwnd, lp: isize) -> i32 {
        // SAFETY: lp is the &mut Find passed to EnumWindows below, alive for the whole call
        let f = unsafe { &mut *(lp as *mut Find) };
        // SAFETY: plain queries on a window handle Windows gave us
        let main = unsafe { IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER) == 0 };
        if main && !title_of(hwnd).is_empty() && exe_of(hwnd).is_some_and(|e| super::same_program(&e, &f.exe)) {
            f.found = hwnd;
            return 0;
        }
        1
    }

    pub fn bring_to_front(exe: &str) -> bool {
        let mut f = Find { exe: exe.to_string(), found: 0 };
        // SAFETY: the callback only reads windows and writes into `f`, which outlives the call
        unsafe { EnumWindows(each, &mut f as *mut Find as isize) };
        f.found != 0 && focus(f.found)
    }

    extern "system" fn note(hwnd: Hwnd, lp: isize) -> i32 {
        // SAFETY: lp is the &mut Vec passed to EnumWindows below, alive for the whole call; the rest are plain queries
        let (list, main) = unsafe { (&mut *(lp as *mut Vec<String>), IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER) == 0) };
        if main {
            let title = title_of(hwnd);
            if !title.is_empty() {
                if let Some(exe) = exe_of(hwnd) {
                    list.push(format!("{}|{title}", exe.trim_end_matches(".exe")));
                }
            }
        }
        1
    }
    pub fn windows_open() -> Vec<String> {
        let mut list: Vec<String> = vec![];
        // SAFETY: the callback only reads windows and writes into `list`, which outlives the call
        unsafe { EnumWindows(note, &mut list as *mut Vec<String> as isize) };
        list
    }

    extern "system" fn list_one(hwnd: Hwnd, lp: isize) -> i32 {
        // SAFETY: lp is the &mut Vec passed to EnumWindows below, alive for the whole call; the rest are plain queries
        let (list, main) = unsafe { (&mut *(lp as *mut Vec<super::Window>), IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER) == 0) };
        if main {
            if let Some(path) = path_of(hwnd) {
                list.push(super::Window { hwnd, path, title: title_of(hwnd) });
            }
        }
        1
    }
    pub fn open_windows() -> Vec<super::Window> {
        let mut list: Vec<super::Window> = vec![];
        // SAFETY: the callback only reads windows and writes into `list`, which outlives the call
        unsafe { EnumWindows(list_one, &mut list as *mut Vec<super::Window> as isize) };
        list
    }
    pub fn ask_to_close(h: Hwnd) -> bool {
        const WM_CLOSE: u32 = 0x0010;
        // SAFETY: a posted message with no pointers; a stale handle just fails
        unsafe { PostMessageW(h, WM_CLOSE, 0, 0) != 0 }
    }
    /// Still on screen (a program that goes to the tray hides its window instead).
    pub fn showing(h: Hwnd) -> bool {
        // SAFETY: a plain query; false for a window that's gone
        unsafe { IsWindowVisible(h) != 0 }
    }

    pub fn front_window() -> Option<isize> {
        // SAFETY: no arguments
        let h = unsafe { GetForegroundWindow() };
        (h != 0).then_some(h)
    }

    pub fn focus(h: Hwnd) -> bool {
        // SAFETY: plain calls on a window handle; a stale handle just fails
        unsafe {
            if IsIconic(h) != 0 {
                ShowWindow(h, SW_RESTORE);
            }
            // Windows only lets the app that last had input change the window in front; a tap of
            // Alt counts as input, which is the usual way round that
            const VK_MENU: u8 = 0x12;
            const KEYUP: u32 = 0x0002;
            keybd_event(VK_MENU, 0, 0, 0);
            keybd_event(VK_MENU, 0, KEYUP, 0);
            SetForegroundWindow(h) != 0
        }
    }
}

#[cfg(not(windows))]
mod win {
    /// for testing elsewhere: DESKBOT_TEST_FG names a file holding "program.exe|window title"
    pub fn foreground() -> Option<(String, String)> {
        let t = std::fs::read_to_string(std::env::var("DESKBOT_TEST_FG").ok()?).ok()?;
        let (e, w) = t.trim().split_once('|').unwrap_or((t.trim(), ""));
        Some((super::exe_name(e), w.to_string()))
    }
    pub fn bring_to_front(_exe: &str) -> bool {
        false
    }
    pub fn windows_open() -> Vec<String> {
        vec![]
    }
    /// for testing elsewhere: DESKBOT_TEST_WINDOWS names a file of "path|window title" lines
    pub fn open_windows() -> Vec<super::Window> {
        let t = std::env::var("DESKBOT_TEST_WINDOWS").ok().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        t.lines().filter_map(|l| l.split_once('|')).map(|(p, w)| super::Window { hwnd: 0, path: p.into(), title: w.into() }).collect()
    }
    pub fn ask_to_close(_h: isize) -> bool {
        false
    }
    pub fn showing(_h: isize) -> bool {
        false
    }
    pub fn front_window() -> Option<isize> {
        None
    }
    pub fn focus(_h: isize) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whose_window() {
        let w = |path: &str, title: &str| Window { hwnd: 0, path: path.into(), title: title.into() };
        assert!(belongs(&w(r"C:\A\Spotify.exe", "A song"), "Spotify", "", ""));
        assert!(belongs(&w(r"C:\W\ApplicationFrameHost.exe", "Calculator"), "Calculator", "", ""));
        assert!(!belongs(&w(r"C:\A\chrome.exe", "Calculator - Google Chrome"), "Calculator", "", ""));
        assert!(belongs(&w(r"C:\A\notepad++.exe", "x"), "Notepad++", "notepad++.exe", ""));
        let dir = r"D:\Lib\steamapps\common\Portal 2";
        assert!(belongs(&w(r"d:\lib\steamapps\common\portal 2\bin\portal2.exe", ""), "Portal 2", "", dir));
        assert!(!belongs(&w(r"D:\Lib\steamapps\common\Portal 2 Beta\p.exe", "x"), "Portal 2", "", dir));
        assert!(!belongs(&w(r"C:\Windows\explorer.exe", "Program Manager"), "Explorer", "", ""));
        assert!(!belongs(&w(r"C:\D\deskbot-bridge.exe", "DeskBudai"), "DeskBudai", "", ""));
    }
    #[test]
    fn start_apps() {
        let j = r#"[{"Name":"Spotify","AppID":"SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"},
                    {"Name":"Notepad++","AppID":"{6D809377-6AF0-444B-8957-A3773F02200E}\\Notepad++\\notepad++.exe"},
                    {"Name":"Calculator","AppID":"Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"}]"#;
        let a = from_start_apps(j);
        assert_eq!(a.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Calculator", "Notepad++", "Spotify"]);
        assert_eq!(a[1].exe, "notepad++.exe");
        assert!(a[2].target.starts_with("shell:AppsFolder\\SpotifyAB"));
        assert_eq!(a[2].exe, "");
        // one app comes as an object, not a list
        assert_eq!(from_start_apps(r#"{"Name":"X","AppID":"x.exe"}"#).len(), 1);
    }
}
