//! Keeps the bridge running in the background.
//!
//! Starting `deskbot-bridge` starts a small keeper process. The keeper lets go of the console
//! window (so closing that window doesn't stop anything), runs the real bridge as a hidden
//! child, and starts it again if it ever stops unexpectedly. The bridge only stops for good
//! when it's asked to: the app's Disconnect button or the tray icon's menu.
//!
//! Exit codes from the bridge: 0 = asked to stop, `RESTART` = rebuilt, start the new one,
//! anything else = it crashed, so start it again (giving up after 5 crashes in 2 minutes).
//!
//! `--console` keeps everything in the console window, for watching the log while testing.
//! Either way the log is also written to `deskbot_bridge.log` next to the config.

use std::{
    ffi::OsString,
    fs::{File, OpenOptions},
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
    time::{Duration, Instant},
};

#[cfg(windows)]
use std::process::Stdio;
use tracing::{error, info, warn};
use tracing_subscriber::{filter::LevelFilter, layer::SubscriberExt, util::SubscriberInitExt};

/// The bridge exits with this after rebuilding itself: the keeper then starts the new build.
pub const RESTART: i32 = 75;
/// Set on the bridge the keeper starts, so it knows it is the bridge and not another keeper.
pub const WORKER_ENV: &str = "DESKBOT_WORKER";
const CRASH_LIMIT: usize = 5;
const CRASH_WINDOW: Duration = Duration::from_secs(120);
const LOG_MAX: u64 = 2 * 1024 * 1024;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn FreeConsole() -> i32;
}

/// True in the bridge itself, false in the keeper.
pub fn is_worker() -> bool {
    std::env::var_os(WORKER_ENV).is_some()
}

fn log_path(config: &Path) -> PathBuf {
    config.with_file_name("deskbot_bridge.log")
}

/// Log to the console (if there is one) and to deskbot_bridge.log. The keeper starts a fresh
/// file when the old one has grown past 2 MB, keeping one older file.
pub fn init_logging(config: &Path, rotate: bool) {
    let path = log_path(config);
    if rotate && std::fs::metadata(&path).is_ok_and(|m| m.len() > LOG_MAX) {
        let _ = std::fs::rename(&path, path.with_file_name("deskbot_bridge.old.log"));
    }
    let file: Option<File> = OpenOptions::new().create(true).append(true).open(&path).ok();
    let console = tracing_subscriber::fmt::layer().with_target(false);
    let reg = tracing_subscriber::registry().with(LevelFilter::INFO).with(console);
    match file {
        Some(f) => reg.with(tracing_subscriber::fmt::layer().with_target(false).with_ansi(false).with_writer(Mutex::new(f))).init(),
        None => reg.init(),
    }
}

fn app_port(config: &Path) -> u16 {
    std::fs::read_to_string(config)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["app"]["port"].as_u64())
        .unwrap_or(8767) as u16
}

fn app_up(port: u16) -> bool {
    std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(300)).is_ok()
}

/// Run as the keeper: start the bridge and keep it running. Never returns.
pub fn run(config: &Path, console: bool) -> ! {
    let _ = console; // only used on Windows
    let port = app_port(config);
    if app_up(port) {
        info!("keeper: the bridge is already running, opening the app");
        crate::app::open_window(port);
        std::process::exit(0);
    }
    #[cfg(windows)]
    {
        if !console {
            // from here on, closing the window this was started from doesn't stop the bridge
            unsafe {
                FreeConsole();
            }
        }
    }
    // remember the path now: a rebuild renames the running program aside
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            error!("keeper: can't find its own program: {e}");
            std::process::exit(1);
        }
    };
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut crashes: Vec<Instant> = Vec::new();
    loop {
        let mut cmd = Command::new(&exe);
        cmd.args(&args).env(WORKER_ENV, "1");
        #[cfg(windows)]
        {
            if !console {
                // a console with no window: the bridge and the tools it runs stay out of sight
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(CREATE_NO_WINDOW);
                // the keeper has let go of its console, so its own handles may no longer be valid to pass on
                cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            }
        }
        let status = match cmd.status() {
            Ok(s) => s,
            Err(e) => {
                error!("keeper: can't start the bridge: {e}");
                std::process::exit(1);
            }
        };
        match status.code() {
            Some(0) => {
                info!("keeper: the bridge was stopped on purpose");
                std::process::exit(0);
            }
            Some(RESTART) => {
                // start a fresh keeper from the new build, so nothing keeps running the old one
                info!("keeper: starting the new build");
                let mut next = Command::new(&exe);
                next.args(&args).env_remove(WORKER_ENV);
                #[cfg(windows)]
                {
                    if !console {
                        use std::os::windows::process::CommandExt;
                        next.creation_flags(CREATE_NO_WINDOW);
                        next.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                    }
                }
                match next.spawn() {
                    Ok(_) => std::process::exit(0),
                    Err(e) => warn!("keeper: can't start the new build ({e}), restarting here"),
                }
            }
            code => {
                crashes.retain(|t| t.elapsed() < CRASH_WINDOW);
                crashes.push(Instant::now());
                let how = code.map_or("it was killed".to_string(), |c| format!("exit code {c}"));
                if crashes.len() >= CRASH_LIMIT {
                    error!("keeper: the bridge stopped {CRASH_LIMIT} times in 2 minutes ({how}); giving up. See the lines above for why.");
                    std::process::exit(1);
                }
                warn!("keeper: the bridge stopped unexpectedly ({how}), starting it again");
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    }
}
