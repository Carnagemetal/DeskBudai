//! Doing things on the PC: keys, volume, clipboard, screens, Teams, buttons and voice commands.

use super::*;

// --------------------------------------------------------------- actions ---

#[cfg(feature = "pc-input")]
pub(crate) fn hotkey(combo: &str) -> Result<()> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let keys = combo
        .split('+')
        .map(|k| {
            let k = k.trim().to_lowercase();
            Ok(match k.as_str() {
                "ctrl" | "control" => Key::Control,
                "shift" => Key::Shift,
                "alt" => Key::Alt,
                "win" | "super" | "cmd" | "meta" => Key::Meta,
                "enter" | "return" => Key::Return,
                "esc" | "escape" => Key::Escape,
                "tab" => Key::Tab,
                "space" => Key::Space,
                "playpause" => Key::MediaPlayPause,
                "nexttrack" => Key::MediaNextTrack,
                "prevtrack" => Key::MediaPrevTrack,
                "volumeup" => Key::VolumeUp,
                "volumedown" => Key::VolumeDown,
                "volumemute" => Key::VolumeMute,
                #[cfg(not(target_os = "macos"))]
                "mediastop" | "stop" => Key::MediaStop,
                "left" => Key::LeftArrow,
                "right" => Key::RightArrow,
                "up" => Key::UpArrow,
                "down" => Key::DownArrow,
                "home" => Key::Home,
                "end" => Key::End,
                "pageup" | "pgup" => Key::PageUp,
                "pagedown" | "pgdn" => Key::PageDown,
                "delete" | "del" => Key::Delete,
                "backspace" => Key::Backspace,
                #[cfg(not(target_os = "macos"))]
                "insert" | "ins" => Key::Insert,
                "plus" => Key::Unicode('+'),
                "minus" => Key::Unicode('-'),
                // the number pad: "num5", "num*"...
                "num0" => Key::Numpad0,
                "num1" => Key::Numpad1,
                "num2" => Key::Numpad2,
                "num3" => Key::Numpad3,
                "num4" => Key::Numpad4,
                "num5" => Key::Numpad5,
                "num6" => Key::Numpad6,
                "num7" => Key::Numpad7,
                "num8" => Key::Numpad8,
                "num9" => Key::Numpad9,
                "num*" => Key::Multiply,
                "num/" => Key::Divide,
                "numplus" => Key::Add,
                "numminus" => Key::Subtract,
                "num." => Key::Decimal,
                #[cfg(not(target_os = "macos"))]
                "printscreen" | "prtsc" => Key::PrintScr,
                "f1" => Key::F1,
                "f2" => Key::F2,
                "f3" => Key::F3,
                "f4" => Key::F4,
                "f5" => Key::F5,
                "f6" => Key::F6,
                "f7" => Key::F7,
                "f8" => Key::F8,
                "f9" => Key::F9,
                "f10" => Key::F10,
                "f11" => Key::F11,
                "f12" => Key::F12,
                s if s.chars().count() == 1 => Key::Unicode(s.chars().next().unwrap()),
                s => bail!("unknown key {s:?}"),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut e = Enigo::new(&Settings::default()).map_err(|e| anyhow!("keyboard unavailable: {e}"))?;
    for k in &keys {
        e.key(*k, Direction::Press).map_err(|e| anyhow!("{e}"))?;
    }
    for k in keys.iter().rev() {
        e.key(*k, Direction::Release).map_err(|e| anyhow!("{e}"))?;
    }
    Ok(())
}
#[cfg(not(feature = "pc-input"))]
pub(crate) fn hotkey(_: &str) -> Result<()> {
    bail!("built without the pc-input feature")
}

#[cfg(feature = "pc-input")]
pub(crate) fn clipboard() -> Result<String> {
    let t = arboard::Clipboard::new()?.get_text().map_err(|e| match e {
        arboard::Error::ContentNotAvailable => anyhow!("nothing copied: copy some text first"),
        e => anyhow!("couldn't read the clipboard: {e}"),
    })?;
    Ok(t.chars().take(4000).collect())
}
#[cfg(not(feature = "pc-input"))]
pub(crate) fn clipboard() -> Result<String> {
    bail!("built without the pc-input feature")
}

#[cfg(feature = "pc-input")]
pub(crate) fn set_clipboard(text: &str) -> Result<()> {
    arboard::Clipboard::new()?.set_text(text.to_string())?;
    Ok(())
}
#[cfg(not(feature = "pc-input"))]
pub(crate) fn set_clipboard(_: &str) -> Result<()> {
    bail!("built without the pc-input feature")
}

/// Turn the default microphone off or on, for every app. Returns true when it is now off.
#[cfg(windows)]
pub(crate) fn mic_toggle() -> Result<bool> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eConsole};
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let mic = devices.GetDefaultAudioEndpoint(eCapture, eConsole)?;
        let vol: IAudioEndpointVolume = mic.Activate(CLSCTX_ALL, None)?;
        let off = !vol.GetMute()?.as_bool();
        vol.SetMute(off, std::ptr::null())?;
        Ok(off)
    }
}
#[cfg(not(windows))]
pub(crate) fn mic_toggle() -> Result<bool> {
    bail!("the microphone button works on Windows")
}

/// Ask Windows to turn the monitors off; moving the mouse or a key wakes them.
#[cfg(windows)]
pub(crate) fn screens_off() -> Result<()> {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    }
    const HWND_BROADCAST: isize = 0xFFFF;
    const WM_SYSCOMMAND: u32 = 0x0112;
    const SC_MONITORPOWER: usize = 0xF170;
    // SAFETY: a broadcast system command with plain numbers, as documented for SC_MONITORPOWER
    let ok = unsafe { PostMessageW(HWND_BROADCAST, WM_SYSCOMMAND, SC_MONITORPOWER, 2) } != 0;
    if !ok {
        bail!("Windows didn't take the request");
    }
    Ok(())
}
#[cfg(not(windows))]
pub(crate) fn screens_off() -> Result<()> {
    bail!("turning the screens off works on Windows")
}

/// A screenshot of the whole desktop (every monitor), scaled to at most 1600 px wide, as PNG.
/// PowerShell is made DPI-aware first, or scaled displays come out cropped.
#[cfg(windows)]
pub(crate) async fn screenshot() -> Result<PathBuf> {
    let dir = std::env::temp_dir().join("deskbot-shot");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("deskbudai_screen_{}.png", std::process::id()));
    let ps = format!(
        "Add-Type -MemberDefinition '[DllImport(\"user32.dll\")] public static extern bool SetProcessDPIAware();' -Name Dpi -Namespace DeskBudai; \
         [DeskBudai.Dpi]::SetProcessDPIAware() | Out-Null; \
         Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
         $b=[System.Windows.Forms.SystemInformation]::VirtualScreen; \
         $full=New-Object System.Drawing.Bitmap $b.Width,$b.Height; \
         $g=[System.Drawing.Graphics]::FromImage($full); $g.CopyFromScreen($b.Left,$b.Top,0,0,$full.Size); \
         $s=[Math]::Min(1.0,1600.0/$b.Width); $w=[int]($b.Width*$s); $h=[int]($b.Height*$s); \
         $small=New-Object System.Drawing.Bitmap $w,$h; $g2=[System.Drawing.Graphics]::FromImage($small); \
         $g2.InterpolationMode='HighQualityBicubic'; $g2.DrawImage($full,0,0,$w,$h); \
         $small.Save('{}',[System.Drawing.Imaging.ImageFormat]::Png)",
        path.to_string_lossy().replace('\'', "''")
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", &ps]).stdin(std::process::Stdio::null()).kill_on_drop(true);
    cmd.creation_flags(0x0800_0000);
    let o = time::timeout(Duration::from_secs(20), cmd.output()).await.context("the screenshot took too long")??;
    if !o.status.success() || !path.exists() {
        bail!("couldn't take a screenshot: {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or(""));
    }
    Ok(path)
}
#[cfg(not(windows))]
pub(crate) async fn screenshot() -> Result<PathBuf> {
    // for testing elsewhere: a picture named by DESKBOT_TEST_SCREEN
    match std::env::var("DESKBOT_TEST_SCREEN") {
        Ok(p) => Ok(PathBuf::from(p)),
        Err(_) => bail!("screenshots work on Windows"),
    }
}

/// The next AI platform that is set up (signed-in tool installed, or a key saved), after the one
/// in use.
pub(crate) fn next_ai_platform(cfg: &Config) -> Option<String> {
    let order = ai::PLATFORMS.map(|p| p.0);
    let at = order.iter().position(|p| *p == cfg.ai.platform).unwrap_or(0);
    (1..order.len()).map(|k| order[(at + k) % order.len()]).find(|p| ai::set_up(cfg, p)).map(String::from)
}

/// Press a program's own keys: it comes to the front first (and stays there), so they go to the right window.
fn hotkey_in(app: &str, keys: &str) -> Result<()> {
    if std::env::var_os("DESKBOT_DRYRUN").is_some() {
        warn!("DRY RUN: would press {keys} in {app}");
        return Ok(());
    }
    let there = apps::foreground().is_some_and(|(exe, _)| app.split(',').any(|a| apps::same_program(&exe, a)));
    if !there {
        if !app.split(',').any(apps::focus_program) {
            bail!("it isn't open");
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    hotkey(keys)
}

pub(crate) fn spawn(program: &str, args: &[&str]) -> Result<()> {
    std::process::Command::new(program).args(args).spawn().with_context(|| format!("cannot run {program}"))?;
    Ok(())
}

/// A Teams meeting control: bring Teams to the front, press its shortcut, and go back to the window you
/// were using. (Teams' own remote-control API was retired by Microsoft in June 2026.)
pub(crate) fn teams(cmd: &str) -> Result<String> {
    let (keys, done) = match cmd {
        "mute" => ("ctrl+shift+m", "Teams: mute switched"),
        "camera" => ("ctrl+shift+o", "Teams: camera switched"),
        "hand" => ("ctrl+shift+k", "Teams: hand raised or lowered"),
        "share" => ("ctrl+shift+e", "Teams: sharing"),
        "leave" => ("ctrl+shift+h", "Left the Teams call"),
        "accept" => ("ctrl+shift+s", "Teams: answered"),
        "accept_video" => ("ctrl+shift+a", "Teams: answered with video"),
        "decline" => ("ctrl+shift+d", "Teams: declined"),
        "blur" => ("ctrl+shift+p", "Teams: background blur switched"),
        other => bail!("unknown Teams command {other}"),
    };
    if std::env::var_os("DESKBOT_DRYRUN").is_some() {
        warn!("DRY RUN: would press {keys} in Teams");
        return Ok(done.into());
    }
    let back = apps::front_window();
    if !apps::focus_exe(&["ms-teams.exe", "teams.exe"]) {
        bail!("Teams isn't open");
    }
    std::thread::sleep(Duration::from_millis(250));
    let r = hotkey(keys);
    std::thread::sleep(Duration::from_millis(150));
    if let Some(w) = back {
        apps::restore_window(w);
    }
    r?;
    Ok(done.into())
}

/// Set the default speaker volume to `pct` percent (and unmute).
#[cfg(windows)]
pub(crate) fn volume_set(pct: i32) -> Result<i32> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let speaker = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let vol: IAudioEndpointVolume = speaker.Activate(CLSCTX_ALL, None)?;
        let pct = pct.clamp(0, 100);
        vol.SetMasterVolumeLevelScalar(pct as f32 / 100.0, std::ptr::null())?;
        vol.SetMute(false, std::ptr::null())?;
        Ok(pct)
    }
}
#[cfg(not(windows))]
pub(crate) fn volume_set(_pct: i32) -> Result<i32> {
    bail!("setting the volume works on Windows")
}

/// Change the default speaker volume by `step` percent. Returns the new level.
#[cfg(windows)]
pub(crate) fn volume(step: i32) -> Result<i32> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    unsafe {
        // fine to call more than once per thread; an "already initialised" result is not an error here
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let speaker = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let vol: IAudioEndpointVolume = speaker.Activate(CLSCTX_ALL, None)?;
        let now = vol.GetMasterVolumeLevelScalar()?;
        let new = (now + step as f32 / 100.0).clamp(0.0, 1.0);
        vol.SetMasterVolumeLevelScalar(new, std::ptr::null())?;
        if step > 0 {
            vol.SetMute(false, std::ptr::null())?;
        }
        Ok((new * 100.0).round() as i32)
    }
}
#[cfg(not(windows))]
pub(crate) fn volume(step: i32) -> Result<i32> {
    // elsewhere fall back to the media keys, one press per ~2 %
    for _ in 0..(step.abs() / 2).max(1) {
        hotkey(if step > 0 { "volumeup" } else { "volumedown" })?;
    }
    Ok(-1)
}

pub(crate) fn lock() -> Result<()> {
    if cfg!(windows) {
        spawn("rundll32.exe", &["user32.dll,LockWorkStation"])
    } else if cfg!(target_os = "macos") {
        spawn("pmset", &["displaysleepnow"])
    } else {
        spawn("loginctl", &["lock-session"])
    }
}

/// Windows gets a 5 s delay so you can abort with `shutdown /a`.
pub(crate) fn power(restart: bool) -> Result<()> {
    if std::env::var_os("DESKBOT_DRYRUN").is_some() {
        warn!("DRY RUN: would {}", if restart { "restart" } else { "shutdown" });
        return Ok(());
    }
    if cfg!(windows) {
        spawn("shutdown", &[if restart { "/r" } else { "/s" }, "/t", "5"])
    } else if cfg!(target_os = "macos") {
        let verb = if restart { "restart" } else { "shut down" };
        spawn("osascript", &["-e", &format!("tell application \"System Events\" to {verb}")])
    } else {
        spawn("systemctl", &[if restart { "reboot" } else { "poweroff" }])
    }
}

/// The app that best fits a spoken name, and how well: your own "Open an app" buttons first, then the PC's apps.
fn find_app(name: &str, list: &[apps::AppInfo]) -> Option<(u32, String, String, String)> {
    let mut best: Option<(u32, String, String, String)> = None;
    fn walk(list: &[Button], name: &str, best: &mut Option<(u32, String, String, String)>) {
        for b in list {
            match &b.action.kind {
                Action::App { target, exe, name: app_name } => {
                    let m = voicecmd::name_match(name, &b.label).max(voicecmd::name_match(name, app_name));
                    if m > 0 && best.as_ref().is_none_or(|x| m > x.0) {
                        *best = Some((m + 1, target.clone(), exe.clone(), if app_name.is_empty() { b.label.clone() } else { app_name.clone() }));
                    }
                }
                Action::Folder { buttons } => walk(buttons, name, best),
                _ => {}
            }
        }
    }
    for p in app::hub().cfg().every_page() {
        walk(&p.buttons, name, &mut best);
    }
    if best.as_ref().is_none_or(|b| b.0 < 60) {
        for a in list {
            let m = voicecmd::name_match(name, &a.name);
            if m > 0 && best.as_ref().is_none_or(|x| m > x.0) {
                best = Some((m, a.target.clone(), a.exe.clone(), a.name.clone()));
            }
        }
    }
    best
}
/// The app meant is beyond doubt, so there's nothing more to wait for: its whole name, or words of one name only
/// ("chrome" for "Google Chrome"). `only`: nothing else may match at all, for what's harder to take back than opening.
pub(crate) fn sure_app(name: &str, only: bool) -> bool {
    let known = apps::known();
    let list = known.as_ref().map_or(&[][..], |k| k.1.as_slice());
    // (never a game by "open" and its exact name: "open Portal" may be going to be "Portal 2")
    if !only && find_app(name, list).is_some_and(|b| b.0 >= 100 && !b.1.starts_with("steam://")) {
        return true;
    }
    one_only(name, close_choices(name, list).iter().map(|c| (c.0, c.1.as_str())))
}
/// The same for "play": one game only.
pub(crate) fn sure_game(name: &str) -> bool {
    let known = apps::known();
    let games = known.as_ref().map_or(&[][..], |k| k.1.as_slice()).iter().filter(|a| !a.dir.is_empty());
    one_only(name, games.map(|a| (voicecmd::name_match(name, &a.name), a.name.as_str())).filter(|x| x.0 >= 60))
}
/// Every match is the same app, and what was said is its whole name or whole words of it (not "spot").
fn one_only<'a>(said: &str, mut matches: impl Iterator<Item = (u32, &'a str)>) -> bool {
    let Some((score, name)) = matches.next() else { return false };
    let name = name.to_lowercase();
    let whole = said.len() >= 4 && said.split(' ').all(|w| name.split_whitespace().any(|n| n == w));
    (score >= 100 || whole) && matches.all(|m| m.1.to_lowercase() == name)
}

/// The Steam game that fits a spoken name well enough to start it (whole words of it: "play rock" isn't Rocket League).
fn find_game<'a>(name: &str, list: &'a [apps::AppInfo]) -> Option<&'a apps::AppInfo> {
    list.iter().filter(|a| !a.dir.is_empty()).map(|a| (voicecmd::name_match(name, &a.name), a)).filter(|x| x.0 >= 80 && voicecmd::whole_words(name, &x.1.name)).rev().max_by_key(|x| x.0).map(|x| x.1)
}

/// Everything a spoken name may mean, best first, as (how well, name, program, game folder).
fn close_choices(name: &str, list: &[apps::AppInfo]) -> Vec<(u32, String, String, String)> {
    let mut out = vec![];
    fn walk(buttons: &[Button], name: &str, list: &[apps::AppInfo], out: &mut Vec<(u32, String, String, String)>) {
        for b in buttons {
            match &b.action.kind {
                Action::App { target, exe, name: app_name } => {
                    let m = voicecmd::name_match(name, &b.label).max(voicecmd::name_match(name, app_name));
                    let called = if app_name.is_empty() { &b.label } else { app_name };
                    let dir = list.iter().find(|a| a.target == *target).map(|a| a.dir.clone()).unwrap_or_default();
                    out.push((if m > 0 { m + 1 } else { 0 }, called.clone(), exe.clone(), dir));
                }
                Action::Folder { buttons } => walk(buttons, name, list, out),
                _ => {}
            }
        }
    }
    for p in app::hub().cfg().every_page() {
        walk(&p.buttons, name, list, &mut out);
    }
    out.extend(list.iter().map(|a| (voicecmd::name_match(name, &a.name), a.name.clone(), a.exe.clone(), a.dir.clone())));
    // closing needs a better match than opening does
    out.retain(|c| c.0 >= 60);
    out.sort_by_key(|c| std::cmp::Reverse(c.0));
    // said by its whole name, it's that one or none: "close Word" never closes WordPad because Word isn't open
    if out.first().is_some_and(|c| c.0 >= 100) {
        out.retain(|c| c.0 >= 100);
    }
    out
}

tokio::task_local! {
    /// this was asked of a bot, so what it may do is checked (a button or a routine of your own is not)
    static ASKED: ();
}
/// Run something a bot was asked for, or that an AI wants: opening and closing apps go by What Bots May Do.
pub(crate) async fn asked<F: std::future::Future>(f: F) -> F::Output {
    ASKED.scope((), f).await
}
/// None: go ahead. Else what to say instead.
async fn app_gate(doing: &str, text: &str, undone: &str) -> Option<String> {
    ASKED.try_with(|_| ()).ok()?;
    let g = crate::may::gate(crate::may::What::Apps, doing, text).await;
    (g != crate::may::Gate::Yes).then(|| g.said(undone))
}

/// "Close Spotify": the best match that has a window open is asked to close.
async fn close_app(said: &str) -> Result<Option<String>> {
    let mut list = apps::known();
    if list.as_ref().is_none_or(|k| k.0 > Duration::from_secs(30) && close_choices(said, &k.1).is_empty()) {
        if let Ok(Ok(_)) = tokio::task::spawn_blocking(apps::list).await {
            list = apps::known();
        }
    }
    let choices = close_choices(said, list.as_ref().map_or(&[], |k| k.1.as_slice()));
    let windows = tokio::task::spawn_blocking(apps::open_windows).await?;
    let theirs = |name: &str, exe: &str, dir: &str| windows.iter().filter(|w| apps::belongs(w, name, exe, dir)).cloned().collect::<Vec<_>>();
    // (a program that isn't in the Start menu can still be closed by its own name)
    let found = choices.iter().map(|c| (c.1.clone(), theirs(&c.1, &c.2, &c.3))).chain([(said.to_string(), theirs(said, "", ""))]).find(|f| !f.1.is_empty());
    let Some((name, open)) = found else {
        return Ok(choices.first().map(|c| format!("{} isn't open", c.1)));
    };
    if let Some(no) = app_gate("Close an App", &format!("Close {name}."), "close it").await {
        return Ok(Some(no));
    }
    let n = name.clone();
    Ok(Some(match tokio::task::spawn_blocking(move || apps::close(&open)).await? {
        apps::Closed::Yes => format!("Closed {n}"),
        apps::Closed::Waiting => format!("{n} hasn't closed yet. It may be asking you something."),
        apps::Closed::Refused => bail!("Windows wouldn't let me close {n}"),
    }))
}

/// Carry out a spoken command. Ok(Some(text)) when it was done (the text is shown and said);
/// Ok(None) when it turned out not to be one (no such app or button): then the AI gets the question.
pub(crate) async fn run_voice_cmd(c: voicecmd::Cmd, claude: &Claude) -> Result<Option<String>> {
    use voicecmd::Cmd as C;
    // what the bot it was asked on may do is decided here, whoever asks: a person, or the AI
    // ("play some jazz" is for the AI: only a game that's there counts, whatever the bot may do)
    if let voicecmd::Cmd::PlayGame(name) = &c {
        if apps::known().is_none_or(|k| find_game(name, &k.1).is_none()) {
            apps::warm();
            return Ok(None);
        }
    }
    bots::check_cmd(&c)?;
    let key = |k: &'static str| async move { tokio::task::spawn_blocking(move || hotkey(k)).await? };
    let need_spotify = || if spotify::signed_in() { Ok(()) } else { Err(anyhow!("connect Spotify on the Integrations page for that")) };
    let done = |t: &str| Ok(Some(t.to_string()));
    match c {
        C::Timer(secs, label) => {
            app::hub().send_for(&bots::ringing(&bots::for_timer()), json!({"t": "timer", "secs": secs, "label": label, "replace": true}));
            let mut t = String::from("Timer set for ");
            let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
            let mut parts = vec![];
            if h > 0 {
                parts.push(format!("{h} hour{}", if h == 1 { "" } else { "s" }));
            }
            if m > 0 {
                parts.push(format!("{m} minute{}", if m == 1 { "" } else { "s" }));
            }
            if s > 0 {
                parts.push(format!("{s} second{}", if s == 1 { "" } else { "s" }));
            }
            t.push_str(&parts.join(" and "));
            if !label.is_empty() {
                t.push_str(&format!(": {label}"));
            }
            done(&t)
        }
        C::StopTimer => {
            app::hub().send_for(&bots::ringing(&bots::for_timer()), json!({"t": "timer", "secs": 0, "stop": true}));
            done("Timer stopped")
        }
        C::VolumeStep(step) => {
            let v = tokio::task::spawn_blocking(move || volume(step)).await??;
            done(&format!("Volume {v}%"))
        }
        C::VolumeSet(pct) => {
            let v = tokio::task::spawn_blocking(move || volume_set(pct)).await??;
            done(&format!("Volume {v}%"))
        }
        C::Mute => {
            key("volumemute").await?;
            done("Done")
        }
        C::MicMute => {
            let off = tokio::task::spawn_blocking(mic_toggle).await??;
            done(if off { "Microphone off" } else { "Microphone on" })
        }
        C::Pause | C::Play => {
            key("playpause").await?;
            done(if c == C::Pause { "Paused" } else { "OK" })
        }
        C::Next => {
            key("nexttrack").await?;
            done("Next")
        }
        C::Prev => {
            key("prevtrack").await?;
            done("Previous")
        }
        C::SpotifyLike => {
            need_spotify()?;
            Ok(Some(spotify::run("like", "").await?))
        }
        C::SpotifyShuffle => {
            need_spotify()?;
            Ok(Some(spotify::run("shuffle", "").await?))
        }
        C::NowPlaying => {
            let c = app::hub().cfg();
            // what the bot shows; else whatever plays on this PC, then Spotify on another device
            let shown = media::NOW.lock().unwrap().clone();
            if let Some((_, song, artist)) = shown.or(media::pick(&media::list().await, &c.media.source, "").map(|t| (t.app.clone(), t.song.clone(), t.artist.clone()))) {
                return Ok(Some(if artist.is_empty() { song } else { format!("{song} - {artist}") }));
            }
            if !spotify::signed_in() {
                return Ok(None);
            }
            Ok(Some(spotify::run("now", "").await?))
        }
        C::Lock => {
            run_action(&Action::Lock, claude).await?;
            done("Locked")
        }
        C::ScreensOff => {
            run_action(&Action::ScreensOff, claude).await?;
            done("Screens off")
        }
        C::Studio(want) => return done(studio::set(want)),
        C::Focus(want) => done(&focus::set(Some(want))),
        C::FocusFor(mins) => done(&focus::set_for(mins)),
        C::FocusDo(what) => done(&match what {
            "pause" => focus::pause(Some(true)),
            "resume" => focus::pause(Some(false)),
            "skip" => focus::skip(),
            _ => focus::how_long(),
        }),
        C::Meeting(want) => return done(crate::meeting::set(Some(want))),
        C::Quiet(mins) => done(&crate::quiet::now_for(mins)?),
        C::QuietStop => done(&crate::quiet::stop()?),
        C::Day(what) => {
            let c = app::hub().cfg();
            // not set up: the AI can have a go
            let ready = match what {
                "next" => !day::calendars().is_empty(),
                "weather" => !c.day.place.is_empty(),
                _ => true,
            };
            if !ready { Ok(None) } else { Ok(Some(day::run(what)?)) }
        }
        C::Remind(text, at) => done(&day::remind(&text, at, bots::usual("remind"))),
        C::Done(what) => {
            // not one of the reminders: the AI can have a go
            let w = what.to_lowercase();
            Ok(day::finish(|r| r.text.to_lowercase().contains(&w)).map(|t| format!("Done: {t}")))
        }
        C::Celebrate => {
            party::after_now();
            Ok(Some(String::from("Let's celebrate!")))
        }
        C::Server => {
            if app::hub().cfg().truenas.addr.is_empty() { Ok(None) } else { Ok(Some(truenas::run("status").await?)) }
        }
        C::Obs(cmd, name) => {
            if !app::hub().cfg().obs.on {
                return Ok(None);
            }
            let mut scene = String::new();
            if cmd == "scene" {
                let s = obs::status().await;
                if let Some(e) = s["error"].as_str() {
                    bail!("{e}");
                }
                let best = s["scenes"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(|x| (voicecmd::name_match(&name, x), x)).filter(|x| x.0 >= 40).max_by_key(|x| x.0);
                match best {
                    Some((_, x)) => scene = x.to_string(),
                    None => bail!("OBS has no scene called {name}"),
                }
            }
            Ok(Some(obs::run(cmd, &scene).await?))
        }
        C::NewChat => {
            claude.reset().await;
            done("New chat")
        }
        C::NextAi => Ok(Some(run_action(&Action::NextAi, claude).await?.1)),
        C::UseAi(p) => {
            bots::use_ai(&bots::asker().unwrap_or_else(|| bots::DESK.into()), p)?;
            done(&format!("Now using {}", ai::display_name(p)))
        }
        C::Picture(what, shape) => {
            if !crate::app::hub().cfg().comfy.on {
                return Ok(None);
            }
            Ok(Some(crate::comfy::picture(&what, shape, None).await?))
        }
        C::Open(name) => {
            let known = apps::known();
            let mut best = find_app(&name, known.as_ref().map_or(&[], |k| k.1.as_slice()));
            // not one that's known: it may be new, or the list hasn't been read yet
            if best.as_ref().is_none_or(|b| b.0 < 60) && known.is_none_or(|k| k.0 > Duration::from_secs(30)) {
                if let Ok(Ok(list)) = tokio::task::spawn_blocking(apps::list).await {
                    best = find_app(&name, &list);
                }
            }
            match best.filter(|b| b.0 >= 40) {
                Some((_, target, exe, app_name)) => {
                    if let Some(no) = app_gate("Open an App", &format!("Open {app_name}."), "open it").await {
                        return Ok(Some(no));
                    }
                    let shown = tokio::task::spawn_blocking(move || apps::open(&target, &exe)).await??;
                    done(&format!("{} {app_name}", if shown { "Switched to" } else { "Opening" }))
                }
                None => Ok(None),
            }
        }
        C::Close(name) => close_app(&name).await,
        C::PlayGame(name) => {
            let Some(g) = apps::known().and_then(|k| find_game(&name, &k.1).cloned()) else { return Ok(None) };
            let (name, target) = (g.name, g.target);
            if let Some(no) = app_gate("Open a Game", &format!("Open {name}."), "open it").await {
                return Ok(Some(no));
            }
            let shown = tokio::task::spawn_blocking(move || apps::open(&target, "")).await??;
            done(&format!("{} {name}", if shown { "Switched to" } else { "Opening" }))
        }
        C::Switch(on, name) => {
            if app::hub().cfg().home_assistant.url.trim().is_empty() {
                return Ok(None);
            }
            let list = ha::entities().await.unwrap_or_default();
            let best = list
                .as_array()
                .into_iter()
                .flatten()
                .filter(|e| !e["id"].as_str().unwrap_or("").starts_with("sensor."))
                .map(|e| (voicecmd::name_match(&name, e["name"].as_str().unwrap_or("")), e["id"].as_str().unwrap_or("").to_string()))
                .filter(|(m, _)| *m >= 60)
                .max_by_key(|(m, _)| *m);
            match best {
                Some((_, id)) => Ok(Some(ha::run(if on { "on" } else { "off" }, &id).await?)),
                None => Ok(None),
            }
        }
        C::Press(label) => {
            let cfg = app::hub().cfg();
            let mut best: Option<(u32, Button)> = None;
            fn walk(list: &[Button], label: &str, best: &mut Option<(u32, Button)>) {
                for b in list {
                    if let Action::Folder { buttons } = &b.action.kind {
                        walk(buttons, label, best);
                        continue;
                    }
                    let m = voicecmd::name_match(label, &b.label);
                    if m > 0 && best.as_ref().is_none_or(|x| m > x.0) {
                        *best = Some((m, b.clone()));
                    }
                }
            }
            for p in cfg.every_page() {
                walk(&p.buttons, &label, &mut best);
            }
            let Some((_, b)) = best.filter(|b| b.0 >= 60) else { return Ok(None) };
            // buttons that ask for a second tap (restart, shut down, screenshots) are never pressed by voice
            if b.action.needs_confirm() {
                return done(&format!("Tap {} on the bot for that one: it asks for a second tap.", b.label));
            }
            let (_, text) = run_action(&b.action.kind, claude).await?;
            Ok(Some(if text.is_empty() { format!("Pressed {}", b.label) } else { text }))
        }
    }
}

/// Was this for the PC alone (notes, lists, reminders, the calendar, Intercom)? Then it and its answer aren't for an AI, not
/// even as part of an old chat that's carried on.
pub(crate) fn stays_here(asked: &str) -> bool {
    use voicecmd::Cmd as C;
    let whole = askall::parse(asked);
    let q = whole.as_ref().map_or(asked, |w| w.1.as_str());
    crate::intercom::heard(q).is_some()
        || crate::local::parse(q, chrono::Local::now()).is_some_and(|a| a.private())
        || matches!(voicecmd::parse(crate::local::reword(q).as_deref().unwrap_or(q)), Some(C::Remind(..) | C::Done(_) | C::Day(_)))
}

/// A spoken question: a command done on the PC, or the AI's answer. Returns the answer to show and say.
pub(crate) async fn voice_answer(cfg: &Config, claude: &Claude, heard: &str, on: ai::OnText<'_>) -> Result<String> {
    // "ask all, ..." or "ask Gemini, ...": who, and the question itself
    let (who, whole) = (askall::parse(heard).filter(|w| cfg.ask.on || w.0 != askall::Who::All), heard);
    let heard = who.as_ref().map_or(heard, |w| w.1.as_str());
    // with pictures it's for an AI, whatever it says; and while there are some in the conversation no AI controls anything
    let shown = crate::pics::here();
    let new = !shown.pics.is_empty();
    let looking = claude.looking().await;
    let hands_off = claude.hands_off().await;
    if cfg.voice.commands && !new {
        // a task group is started or ended by its name
        if let Some((start, id)) = crate::taskgroups::heard(heard) {
            let t = if start { crate::taskgroups::begin(&id).await? } else { crate::taskgroups::finish(&id).await? };
            crate::taskgroups::word(&id, bots::asker().as_deref(), &t);
            return Ok(t);
        }
        // a routine of your own comes before anything built in
        if let Some(r) = crate::routines::heard(whole).await {
            let (t, shown) = r?;
            if let (true, Some(on)) = (shown, on) {
                on(ai::Piece::Quiet);
            }
            return Ok(t);
        }
    }
    // a coding job: how it's going, or stop it (and nothing else by voice). Never sent on to the AI
    if let Some(t) = crate::codejobs::heard(heard).filter(|_| !new && who.is_none()) {
        crate::local::moved_on();
        return Ok(t);
    }
    // Intercom: never sent on to the AI, whatever is switched off
    if let Some(s) = crate::intercom::heard(heard).filter(|_| !new) {
        let (t, passing) = crate::intercom::said(s).await?;
        // ("undo that" is about this now, not the note before it)
        crate::local::moved_on();
        if let (true, Some(on)) = (passing, on) {
            on(ai::Piece::Quiet);
        }
        return Ok(t);
    }
    if let Some(d) = crate::docs::opened(heard).filter(|_| who.is_none() && !new) {
        on.iter().for_each(|on| on(ai::Piece::Ask(&[ollama::ID.to_string()])));
        return crate::docs::run(d, on).await;
    }
    // (notes, lists, reminders, alarms and your day are kept here even with Voice Commands off)
    if !new && (cfg.voice.commands || stays_here(heard) || matches!(crate::local::parse(heard, chrono::Local::now()), Some(crate::local::Ask::Alarm(..)))) {
        // notes, lists, alarms, the time, sums: answered here, and never sent to an AI
        if let Some(a) = crate::local::parse(heard, chrono::Local::now()) {
            if let Some(t) = crate::local::run(a).await? {
                return Ok(t);
            }
        }
        // (other ways of asking for a reminder)
        let reworded = crate::local::reword(heard);
        let as_command = reworded.as_deref().unwrap_or(heard);
        // Linked Screens: "move this to the kitchen", "bring it here"
        if let Some(a) = crate::links::heard(heard) {
            let t = crate::links::ask(a)?;
            if let Some(on) = on {
                on(ai::Piece::Quiet);
            }
            return Ok(t);
        }
        // (a command is a command, whoever it was meant for: it's never sent to several AIs)
        // for one bot, by its room or name
        if let Some((id, what)) = crate::aim::heard(as_command) {
            info!("voice: command {what:?} for {id}");
            let quiet = cfg.voice.quiet_controls && what.is_control();
            let t = crate::aim::run(&id, what, claude).await?;
            if let (true, Some(on)) = (quiet, on) {
                on(ai::Piece::Quiet);
            }
            return Ok(t);
        }
        if let Some(c) = voicecmd::parse(as_command) {
            match &c {
                // (what you're reminded of stays out of the log)
                voicecmd::Cmd::Remind(..) => info!("voice: command Remind"),
                voicecmd::Cmd::Done(_) => info!("voice: command Done"),
                c => info!("voice: command {c:?}"),
            }
            let t0 = std::time::Instant::now();
            // opening something shows for itself; volume and media too, if that's how they're wanted
            use voicecmd::Cmd as C;
            let quiet = matches!(c, C::Open(_) | C::PlayGame(_))
                || cfg.voice.quiet_controls && matches!(c, C::VolumeStep(_) | C::VolumeSet(_) | C::Mute | C::MicMute | C::Pause | C::Play | C::Next | C::Prev | C::SpotifyLike | C::SpotifyShuffle);
            if let voicecmd::Cmd::Picture(what, shape) = &c {
                if cfg.comfy.on {
                    return crate::comfy::picture(what, shape, on).await;
                }
            }
            if let Some(t) = asked(run_voice_cmd(c, claude)).await? {
                info!("voice: command done in {} ms", t0.elapsed().as_millis());
                if let (true, Some(on)) = (quiet, on) {
                    on(ai::Piece::Quiet);
                }
                return Ok(t);
            }
        }
    }
    // a document in one of the folders the local AI may work in
    if !new && matches!(who, None | Some((askall::Who::One(ollama::ID), _))) {
        if let Some(d) = crate::docs::heard(heard) {
            on.iter().for_each(|on| on(ai::Piece::Ask(&[ollama::ID.to_string()])));
            return crate::docs::run(d, on).await;
        }
    }
    let list = askall::answers(cfg, who.as_ref().map(|w| &w.0))?;
    let titles: Vec<String> = cfg.pages.iter().filter(|p| p.in_full()).map(|p| p.title.clone()).collect();
    let (mut hints, mut control) = (String::new(), String::new());
    if !(cfg.voice.spoken_hint.is_empty() || cfg.voice.tts.is_empty() || cfg.voice.speak == "off") {
        hints.push_str(&cfg.voice.spoken_hint);
        hints.push_str(&lang_hint(cfg));
    }
    if cfg.voice.ai_control && !hands_off {
        control = aicontrol::hint(&titles);
    }
    // the local AI: because it was asked for, or first, before the cloud
    let must = list == [ollama::ID] && !shown.cloud;
    // (a group's question goes to each one's own AI, but nobody has said yes to a cloud one by that)
    let said_so = who.is_some() || cfg.ask.now || shown.cloud;
    let named = said_so || cfg.ask.each;
    let first = cfg.ai.local.on && !named && list == [cfg.ai.platform.as_str()];
    let mut list = list;
    if shown.cloud && !cfg.ai.local.only() {
        list = vec![ollama::cloud_of(cfg)];
    }
    // whether the local AI can look at pictures; one that can't never passes new ones on by itself
    let mut sees = true;
    if looking && list.iter().any(|p| p == ollama::ID) | first {
        let (usual, eyes) = ollama::seer(cfg).await;
        sees = eyes.is_some();
        if !sees && new && (must || first && ollama::ready(cfg)) {
            bail!("{}", crate::pics::blind(&usual));
        }
        if !sees && list.len() > 1 {
            list.retain(|p| p != ollama::ID);
            on.iter().for_each(|on| on(ai::Piece::All(json!({"t": "pic_out", "name": usual}))));
        }
    }
    if must || first && sees {
        let all = hints.clone() + &control;
        if let Some(answer) = ollama::first(cfg, claude, heard, &all, must || new && ollama::ready(cfg), on).await? {
            let (text, acts) = aicontrol::take(&answer);
            let acts = if cfg.voice.ai_control && !hands_off && !claude.hands_off().await { acts } else { vec![] };
            let (acts, left) = ollama::allowed(ollama::NAME, acts, true).await;
            let (said, must) = do_actions(acts, &titles, claude, on).await;
            return Ok(and_also(ollama::with_what_was_left(text, said, left), must));
        }
    }
    if first {
        if ollama::ready(cfg) {
            // it's passed on to the main Companion's AI
            list = vec![ollama::cloud_of(cfg)];
        }
    }
    if let Some(on) = on {
        on(ai::Piece::Ask(&list));
    }
    if list.len() > 1 || list != [cfg.ai.platform.as_str()] && !first {
        // (pictures are asked about once, for all of them)
        let (mut asked, mut seen) = (false, vec![]);
        let talk = claude.which_talk();
        if looking {
            let see = claude.would_see(&list).await;
            asked = crate::pics::may_go(&see).await?;
            // (another chat may have come here while it was asked, with pictures of its own)
            let same = |a: &[(String, crate::pics::Pics)], b: &[(String, crate::pics::Pics)]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.1.len() == b.1.len() && a.1.iter().zip(&b.1).all(|(a, b)| std::sync::Arc::ptr_eq(a, b)));
            if !same(&see, &claude.would_see(&list).await) {
                bail!("the chat changed while you were being asked, so nothing was sent: ask again");
            }
            // (one that gets no picture wasn't named)
            asked &= see.iter().all(|t| t.0 == ollama::ID || !t.1.is_empty());
            seen = see;
        }
        // (asked for by name, or carrying on with one: that's a yes. Several that are only ticked: asked about once)
        if !said_so && !asked && list.len() > 1 {
            let names: Vec<&str> = list.iter().filter(|p| *p != ollama::ID).map(|p| ai::display_name(p)).collect();
            ollama::may_leave(cfg, &names.join(", "), heard, claude.earlier(&list).await).await?;
        }
        if claude.which_talk() != talk {
            bail!("the chat changed while you were being asked, so nothing was sent: ask again");
        }
        let tell = |m: serde_json::Value| on.iter().for_each(|on| on(ai::Piece::All(m.clone())));
        let say = |t: String| on.iter().for_each(|on| on(ai::Piece::Say(t.clone())));
        let run = askall::run(cfg, claude, heard, &list, (&hints, &control), false, &tell, &say);
        let r = ollama::let_go(crate::pics::let_go(seen, run)).await?;
        // only the AI that goes first can have anything done, and only when they aren't comparing notes
        let hands_off = hands_off || claude.hands_off().await;
        if let Some(first) = r.first.filter(|_| cfg.voice.ai_control && !hands_off) {
            let (acts, left) = ollama::allowed(ai::display_name(&list[0]), aicontrol::take(&first).1, list[0] == ollama::ID).await;
            let (said, must) = do_actions(acts, &titles, claude, on).await;
            for t in said {
                info!("voice: done for the AI that goes first: {t}");
            }
            if left {
                return Ok(and_also(ollama::with_what_was_left(r.text, vec![], true), must));
            }
            return Ok(and_also(r.text, must));
        }
        return Ok(r.text);
    }
    let hints = hints + &control;
    let q = if hints.is_empty() { heard.to_string() } else { format!("{heard}\n\n{}", hints.trim_start()) };
    let ask = claude.ask_as(&list[0], &q, on);
    let answer = if said_so { ollama::let_go(ask).await? } else { ask.await? };
    if let (Some(on), true) = (on, cfg.ai.local.on && cfg.ai.local.label) {
        on(ai::Piece::By(format!("{} \u{b7} cloud", ai::display_name(&list[0]))));
    }
    if !cfg.voice.ai_control {
        return Ok(answer);
    }
    if hands_off || claude.hands_off().await {
        return Ok(aicontrol::take(&answer).0);
    }
    // actions the AI added: done here (what's risky only with Allow, as for the local AI), and taken out of what's shown and said
    let (text, acts) = aicontrol::take(&answer);
    let (acts, left) = ollama::allowed(ai::display_name(&list[0]), acts, list[0] == ollama::ID).await;
    let (said, must) = do_actions(acts, &titles, claude, on).await;
    Ok(and_also(ollama::with_what_was_left(text, said, left), must))
}

/// The answer, and then what must be said whatever it said: what was saved or made, or that it wasn't.
fn and_also(mut text: String, must: Vec<String>) -> String {
    for m in must {
        text = if text.is_empty() || text == "Done." { m } else { format!("{text}\n\n{m}") };
    }
    text
}

/// Do what the AI added to its answer; what there is to say about it.
/// Every action of one kind, a line each: one Allow covers them all, so the card names them all.
fn card_lines(acts: &[String], titles: &[String], what: crate::may::What) -> String {
    let of_it = |a: &&String| !a.starts_with(aicontrol::DOC) && !a.starts_with("picture ") && gated(a, titles).is_some_and(|g| g.0 == what);
    acts.iter().filter(of_it).map(|a| crate::may::cap(a)).collect::<Vec<_>>().join("\n")
}
async fn do_actions(acts: Vec<String>, titles: &[String], claude: &Claude, on: ai::OnText<'_>) -> (Vec<String>, Vec<String>) {
    let (mut said, mut must) = (Vec::new(), Vec::new());
    // (asked once for each kind, however many of it there are)
    let mut gates: Vec<(crate::may::What, bool)> = vec![];
    for a in acts.iter().cloned() {
        // (a new document: its words stay out of the log)
        if let Some(d) = a.strip_prefix(aicontrol::DOC) {
            info!("voice: the AI wants to save a document");
            let (name, text) = d.split_once('\n').unwrap_or((d, ""));
            must.push(crate::may::new_document(name, text).await.unwrap_or_else(|e| format!("{e:#}")));
            continue;
        }
        info!("voice: the AI asked for \"{a}\"");
        if let Some(rest) = a.strip_prefix("picture ") {
            let (shape, what) = rest.split_once(' ').filter(|x| ["square", "wide", "tall"].contains(&x.0)).unwrap_or(("", rest));
            must.push(crate::comfy::picture(what, shape, on).await.unwrap_or_else(|e| format!("{e:#}")));
            continue;
        }
        if let Some((what, doing)) = gated(&a, titles) {
            let ok = match gates.iter().find(|g| g.0 == what) {
                Some(g) => g.1,
                None => {
                    let g = crate::may::gate(what, doing, &card_lines(&acts, titles, what)).await;
                    let ok = g == crate::may::Gate::Yes;
                    if !ok {
                        must.push(g.said("do that"));
                    }
                    gates.push((what, ok));
                    ok
                }
            };
            if !ok {
                continue;
            }
        }
        if let Some(on) = on {
            on(ai::Piece::Step(format!("Doing: {a}")));
        }
        if let Some(url) = a.strip_prefix("open ").or_else(|| a.strip_prefix("Open ")).and_then(aicontrol::web_address) {
            if let Err(e) = bots::check_pc() {
                said.push(format!("{e:#}"));
            } else if let Err(e) = open::that(url) {
                said.push(format!("I couldn't open that page: {e}"));
            }
            continue;
        }
        match aicontrol::bot_message(&a, titles) {
            Some(Ok(m)) => {
                // a mood waits a moment, so the face's own "answer arrived" smile doesn't cover it
                if m["t"] == "mood" {
                    let who = bots::asker().unwrap_or_else(|| bots::DESK.into());
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(700)).await;
                        bots::asked_on(&who, async { app::hub().send_asked(m) }).await;
                    });
                } else if let Some(title) = m["page"].as_str().filter(|_| m["t"] == "show").and_then(|p| p.strip_prefix('p')).and_then(|n| n.parse::<usize>().ok()).and_then(|n| titles.get(n)) {
                    if !app::hub().show_titled(title) {
                        said.push("The bot isn't connected.".to_string());
                    }
                } else if !(if m["t"] == "timer" { app::hub().send_for(&bots::ringing(&bots::for_timer()), m) } else { app::hub().send_asked(m) }) {
                    said.push("The bot isn't connected.".to_string());
                }
            }
            Some(Err(e)) => warn!("voice: AI action \"{a}\": {e}"),
            None => match voicecmd::parse(&a) {
                Some(c) => match asked(run_voice_cmd(c, claude)).await {
                    Ok(Some(t)) => said.push(t),
                    Ok(None) => {}
                    Err(e) => said.push(format!("{e:#}")),
                },
                None => warn!("voice: AI action \"{a}\" isn't one I know"),
            },
        }
    }
    (said, must)
}

/// Which of What Bots May Do an action comes under. Opening and closing apps are asked where the app is found.
fn gated(a: &str, titles: &[String]) -> Option<(crate::may::What, &'static str)> {
    use crate::may::What as W;
    if a.to_ascii_lowercase().strip_prefix("open ").is_some_and(|u| aicontrol::web_address(u).is_some()) {
        return Some((W::Web, "Open a Web Page"));
    }
    if let Some(m) = aicontrol::bot_message(a, titles) {
        // (its face is its own)
        return m.ok().filter(|m| m["t"] != "mood").map(|_| (W::Bot, "Change the Bot"));
    }
    use voicecmd::Cmd as C;
    match voicecmd::parse(a)? {
        C::Timer(..) | C::StopTimer => Some((W::Bot, "Change the Bot")),
        C::Open(_) | C::Close(_) | C::PlayGame(_) | C::Picture(..) | C::NowPlaying | C::Day(_) | C::Server => None,
        _ => Some((W::Pc, "Control This PC")),
    }
}

/// Returns (kind, text) where kind is "toast" or "reply".
pub(crate) async fn run_action(a: &Action, claude: &Claude) -> Result<(&'static str, String)> {
    bots::check_action(a)?;
    Ok(match a {
        Action::Key { keys, toast, app } => {
            let (keys, app) = (keys.clone(), app.clone());
            tokio::task::spawn_blocking(move || if app.is_empty() { hotkey(&keys) } else { hotkey_in(&app, &keys) }).await??;
            ("toast", toast.clone())
        }
        Action::Launch { target, toast } => {
            let mut t = target.trim().to_string();
            if t.contains("{clipboard}") {
                let clip = tokio::task::spawn_blocking(clipboard).await??;
                let enc: String = clip.trim().bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                t = t.replace("{clipboard}", &enc);
            }
            // a Spotify web link opens in the Spotify app instead of the browser
            if let Some(rest) = t.strip_prefix("https://open.spotify.com/") {
                let path = rest.split('?').next().unwrap_or("").trim_end_matches('/');
                let mut parts = path.split('/').filter(|p| !p.is_empty() && !p.starts_with("intl-"));
                if let (Some(kind), Some(id)) = (parts.next(), parts.next()) {
                    t = format!("spotify:{kind}:{id}");
                }
            }
            open::that(&t)?;
            ("toast", toast.clone().unwrap_or_else(|| "Opened".into()))
        }
        Action::Lock => {
            lock()?;
            ("toast", "Locked".into())
        }
        Action::Volume { step } => {
            let step = (*step).clamp(-100, 100);
            let level = tokio::task::spawn_blocking(move || volume(step)).await??;
            if level >= 0 {
                info!("volume {level}%");
            }
            // no pop-up on the device, so the button can be tapped again straight away
            ("toast", String::new())
        }
        Action::Shell { argv, toast } => {
            let (prog, args) = argv.split_first().context("empty argv")?;
            std::process::Command::new(prog).args(args).spawn()?;
            ("toast", toast.clone().unwrap_or_else(|| "Done".into()))
        }
        Action::Claude { prompt } => {
            let p = if prompt.contains("{clipboard}") {
                prompt.replace("{clipboard}", &tokio::task::spawn_blocking(clipboard).await??)
            } else {
                prompt.clone()
            };
            ("reply", claude.ask(&p).await?)
        }
        Action::AiClip { prompt } => {
            let clip = tokio::task::spawn_blocking(clipboard).await??;
            if clip.trim().is_empty() {
                bail!("copy some text first");
            }
            let p = if prompt.contains("{clipboard}") { prompt.replace("{clipboard}", &clip) } else { format!("{prompt}\n\n{clip}") };
            let p = format!("{p}\n\nReply with only the result, nothing before or after it.");
            let answer = claude.ask_once(&p).await?;
            let a2 = answer.clone();
            tokio::task::spawn_blocking(move || set_clipboard(&a2)).await??;
            let preview: String = answer.chars().take(60).collect();
            ("toast", format!("Copied: {preview}{}", if answer.chars().count() > 60 { "…" } else { "" }))
        }
        Action::ScreenAsk { prompt } => {
            let shot = screenshot().await?;
            let _gone = std::env::var("DESKBOT_TEST_SCREEN").is_err().then(|| crate::files::Passing(shot.clone()));
            let r = claude.ask_image(if prompt.trim().is_empty() { "What's on my screen? Be brief." } else { prompt }, &shot).await;
            ("reply", r?)
        }
        Action::MicMute => {
            let off = tokio::task::spawn_blocking(mic_toggle).await??;
            ("toast", if off { "Microphone off".into() } else { "Microphone on".into() })
        }
        Action::Studio => ("toast", studio::set(None).into()),
        Action::ScreensOff => {
            // a moment first, so the tap itself isn't the input that wakes them
            time::sleep(Duration::from_millis(400)).await;
            tokio::task::spawn_blocking(screens_off).await??;
            ("toast", String::new())
        }
        Action::Timer { minutes, label } => {
            let secs = (minutes * 60.0).round().clamp(1.0, 24.0 * 3600.0) as u64;
            app::hub().send_for(&bots::ringing(&bots::for_timer()), json!({"t": "timer", "secs": secs, "label": label.chars().take(24).collect::<String>()}));
            ("toast", String::new())
        }
        Action::Folder { .. } => ("toast", String::new()),
        Action::Spotify { cmd, uri } => ("toast", spotify::run(cmd, uri).await?),
        Action::Discord { cmd } => ("toast", discord::run(cmd).await?),
        Action::Teams { cmd } => {
            let cmd = cmd.clone();
            ("toast", tokio::task::spawn_blocking(move || teams(&cmd)).await??)
        }
        Action::HomeAssistant { cmd, entity } => ("toast", ha::run(cmd, entity).await?),
        Action::Github { cmd } => {
            let t = github::run(cmd).await?;
            (if t.contains('\n') { "reply" } else { "toast" }, t)
        }
        Action::Tailscale { cmd, device } => {
            let t = tailscale::run(cmd, device).await?;
            (if t.contains('\n') { "reply" } else { "toast" }, t)
        }
        Action::Day { cmd } => {
            let t = day::run(cmd)?;
            (if t.contains('\n') || t.chars().count() > 60 { "reply" } else { "toast" }, t)
        }
        Action::Focus => ("toast", focus::set(None)),
        Action::TaskGroup { id } => {
            let t = crate::taskgroups::toggle(id).await?;
            crate::taskgroups::word(id, bots::asker().as_deref(), &t);
            ("toast", t)
        }
        Action::Celebrate { sound } => {
            // the button has been seen to press first
            let s = if sound.is_empty() { "applause".to_string() } else { sound.clone() };
            tokio::spawn(async move {
                time::sleep(Duration::from_millis(500)).await;
                party::go(&s);
            });
            ("toast", String::new())
        }
        Action::Obs { cmd, scene } => {
            let t = obs::run(cmd, scene).await?;
            (if t.contains('\n') { "reply" } else { "toast" }, t)
        }
        Action::Truenas { cmd } => {
            let t = truenas::run(cmd).await?;
            (if t.contains('\n') { "reply" } else { "toast" }, t)
        }
        Action::App { target, exe, name } => {
            let (target, exe, name) = (target.clone(), exe.clone(), name.clone());
            let shown = tokio::task::spawn_blocking(move || apps::open(&target, &exe)).await??;
            let name = if name.is_empty() { "the app".to_string() } else { name };
            ("toast", if shown { format!("Switched to {name}") } else { format!("Opening {name}") })
        }
        Action::NextAi => {
            let cfg = bots::cfg_here();
            let next = next_ai_platform(&cfg).ok_or_else(|| anyhow!("no other AI is set up: add one on the AI and usage page"))?;
            bots::use_ai(&bots::asker().unwrap_or_else(|| bots::DESK.into()), &next)?;
            ("toast", format!("Now using {}", ai::display_name(&next)))
        }
        Action::ResetChat => {
            claude.reset().await;
            ("toast", "Chat cleared".into())
        }
        Action::Restart => {
            power(true)?;
            ("toast", "Restarting…".into())
        }
        Action::Shutdown => {
            power(false)?;
            ("toast", "Shutting down…".into())
        }
    })
}
/// A question as it was put, without the hints that went to the AI with it (`answer` adds them).
pub fn as_asked(q: &str, spoken: &str) -> String {
    let control = crate::aicontrol::hint(&[]);
    let starts = [spoken.trim_start(), control.trim_start().get(..24).unwrap_or("")];
    let end = starts.iter().filter(|s| !s.is_empty()).filter_map(|s| q.find(&format!("\n\n{s}"))).min().unwrap_or(q.len());
    q[..end].to_string()
}

#[cfg(test)]
mod card_tests {
    #[test]
    fn a_card_names_everything_it_allows() {
        let acts: Vec<String> = ["volume up", "brightness 40", "press focus", "close word", "turn on the heater"].map(String::from).to_vec();
        assert_eq!(super::card_lines(&acts, &[], crate::may::What::Pc), "Volume up\nPress focus\nTurn on the heater");
    }
}
