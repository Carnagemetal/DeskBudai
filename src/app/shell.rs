//! The app's window, tray icon and shortcuts.

use super::*;

// ------------------------------------------------------------ window, tray, shortcut ---

pub fn url(port: u16) -> String {
    format!("http://127.0.0.1:{port}/")
}

/// Open the app in its own Edge window (or the default browser elsewhere).
pub fn open_window(port: u16) {
    open_at(port, "");
}
/// The same, at a place in it ("#may": What Bots May Do).
pub fn open_at(port: u16, at: &str) {
    let u = crate::login::address(&url(port)) + at;
    #[cfg(windows)]
    {
        let r = std::process::Command::new("cmd").args(["/C", "start", "", "msedge", &format!("--app={u}"), "--window-size=1180,800"]).spawn();
        if r.is_ok() {
            return;
        }
    }
    let _ = open::that(&u);
}

/// Stop the bridge: the tray icon goes, and so do the speech programs unless it's about to start again.
pub fn leave(code: i32) -> ! {
    crate::tray::remove();
    if code == 0 {
        crate::wakesrv::close(None);
        crate::parakeet::close();
        crate::ollama::close();
    }
    std::process::exit(code)
}

/// The icon file for the shortcuts. Windows remembers a picture by its file's name, so each look has its own.
pub(crate) const ICON: &str = "deskbudai-violet.ico";

/// Shortcuts made before the logo changed still show the old icon: give them the new one, once.
pub async fn refresh_shortcuts() {
    if !cfg!(windows) {
        return;
    }
    let Ok(dir) = std::env::current_dir() else { return };
    let icon = dir.join(ICON);
    if icon.exists() || std::fs::write(&icon, crate::icon::ico()).is_err() {
        return;
    }
    let q = |p: &Path| format!("'{}'", p.to_string_lossy().replace('\'', "''"));
    let old = dir.join("deskbot.ico");
    // only the ones that use DeskBudai's own old icon
    let ps = format!(
        "$w=New-Object -ComObject WScript.Shell; foreach ($d in 'Desktop','Startup') {{ $f=Join-Path ([Environment]::GetFolderPath($d)) 'DeskBudai.lnk'; \
         if (Test-Path $f) {{ $s=$w.CreateShortcut($f); if ($s.IconLocation -like ({} + '*')) {{ $s.IconLocation={}; $s.Save() }} }} }}; \
         & ie4uinit.exe -show",
        q(&old),
        q(&icon)
    );
    let mut c = Command::new("powershell");
    c.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    match c.status().await {
        Ok(s) if s.success() => info!("the shortcuts have the new icon"),
        r => warn!("couldn't give the shortcuts the new icon: {r:?}"),
    }
}

/// A "DeskBudai" shortcut on the desktop that opens the app (starting the bridge if needed).
pub(crate) async fn make_shortcut() -> Result<String> {
    if !cfg!(windows) {
        bail!("shortcuts are made on Windows only");
    }
    let exe = std::env::current_exe()?;
    let dir = std::env::current_dir()?;
    let icon = dir.join(ICON);
    std::fs::write(&icon, crate::icon::ico()).context("writing the icon")?;
    // the paths go in as PowerShell single-quoted strings ('' escapes a quote)
    let q = |p: &Path| format!("'{}'", p.to_string_lossy().replace('\'', "''"));
    let ps = format!(
        "$d=[Environment]::GetFolderPath('Desktop'); $s=(New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $d 'DeskBudai.lnk')); \
         $s.TargetPath={}; $s.Arguments='open'; $s.WorkingDirectory={}; $s.IconLocation={}; $s.WindowStyle=7; \
         $s.Description='DeskBudai companion app'; $s.Save(); \
         $o=Join-Path $d 'Deskbot.lnk'; if (Test-Path $o) {{ $t=(New-Object -ComObject WScript.Shell).CreateShortcut($o).TargetPath; if ($t -eq {}) {{ Remove-Item $o }} }}; \
         Write-Output (Join-Path $d 'DeskBudai.lnk')",
        q(&exe),
        q(&dir),
        q(&icon),
        q(&exe)
    );
    let o = Command::new("powershell").args(["-NoProfile", "-Command", &ps]).stdin(Stdio::null()).output().await?;
    if !o.status.success() {
        bail!("PowerShell: {}", String::from_utf8_lossy(&o.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// The shortcut in Windows' own Startup folder that starts DeskBudai when you sign in.
pub(crate) fn startup_link() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(r"Microsoft\Windows\Start Menu\Programs\Startup\DeskBudai.lnk"))
}

/// How DeskBudai starts with Windows: "off", "background" (just the tray icon) or "window". The
/// shortcut itself is what counts, so deleting it by hand shows as off.
pub(crate) fn autostart() -> &'static str {
    if !startup_link().is_some_and(|p| p.exists()) {
        return "off";
    }
    if hub().raw.lock().unwrap()["app"]["autostart"] == "window" { "window" } else { "background" }
}

pub(crate) async fn set_autostart(mode: &str) -> Result<()> {
    if !["off", "background", "window"].contains(&mode) {
        bail!("unknown choice");
    }
    if !cfg!(windows) {
        bail!("starting with Windows works on Windows only");
    }
    let link = startup_link().ok_or_else(|| anyhow!("can't find Windows' Startup folder"))?;
    if mode == "off" {
        match std::fs::remove_file(&link) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e).context("removing the start-up shortcut"),
            _ => {}
        }
    } else {
        let dir = std::env::current_dir()?;
        let icon = dir.join(ICON);
        std::fs::write(&icon, crate::icon::ico()).context("writing the icon")?;
        let q = |p: &Path| format!("'{}'", p.to_string_lossy().replace('\'', "''"));
        let ps = format!(
            "$ErrorActionPreference='Stop'; $s=(New-Object -ComObject WScript.Shell).CreateShortcut({}); $s.TargetPath={}; $s.Arguments='{}'; \
             $s.WorkingDirectory={}; $s.IconLocation={}; $s.WindowStyle=7; $s.Description='Starts DeskBudai with Windows'; $s.Save()",
            q(&link),
            q(&std::env::current_exe()?),
            if mode == "window" { "open" } else { "" },
            q(&dir),
            q(&icon)
        );
        let o = Command::new("powershell").args(["-NoProfile", "-Command", &ps]).stdin(Stdio::null()).output().await?;
        if !o.status.success() {
            bail!("PowerShell: {}", String::from_utf8_lossy(&o.stderr).trim());
        }
    }
    let _saving = hub().saving();
    let mut raw = hub().raw.lock().unwrap().clone();
    raw["app"]["autostart"] = json!(mode);
    hub().write_raw(raw)?;
    crate::profiles::say_autostart(mode);
    hub().event(json!({"k": "state"}));
    Ok(())
}

/// `deskbot-bridge open`: open the app window, starting the bridge first if it isn't running.
pub fn run_open(port: u16) -> ! {
    let up = || std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(300)).is_ok();
    if !up() {
        let exe = std::env::current_exe().expect("own path");
        let mut cmd = std::process::Command::new(exe);
        cmd.current_dir(std::env::current_dir().unwrap_or_else(|_| ".".into()));
        #[cfg(windows)]
        {
            // starts the keeper with no window: nothing to close by mistake
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        if let Err(e) = cmd.spawn() {
            eprintln!("can't start the bridge: {e}");
            std::process::exit(1);
        }
        for _ in 0..40 {
            if up() {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }
    open_window(port);
    std::process::exit(0);
}
