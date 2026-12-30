//! What the bridge keeps an eye on: PC stats, plan usage, whether you're at the PC, the app in front, calls and Spotify.

use super::*;

// ----------------------------------------------------------------- stats ---

pub(crate) struct Stats {
    pub(crate) sys: sysinfo::System,
    pub(crate) nets: sysinfo::Networks,
    pub(crate) disks: sysinfo::Disks,
    pub(crate) comps: sysinfo::Components,
    pub(crate) last: Instant,
    pub(crate) nvsmi: Option<PathBuf>,
    pub(crate) gpu: Option<(Instant, Value)>,
}

impl Stats {
    pub(crate) fn new() -> Result<Self> {
        let mut sys = sysinfo::System::new()?;
        sys.refresh_cpu_usage();
        Ok(Self {
            sys,
            nets: sysinfo::Networks::new_with_refreshed_list()?,
            disks: sysinfo::Disks::new_with_refreshed_list()?,
            comps: sysinfo::Components::new_with_refreshed_list()?,
            last: Instant::now(),
            nvsmi: which::which("nvidia-smi").ok(),
            gpu: None,
        })
    }

    pub(crate) async fn gpu(&mut self) -> Value {
        let Some(exe) = &self.nvsmi else { return json!({}) };
        if let Some((t, v)) = &self.gpu {
            if t.elapsed() < Duration::from_secs(2) {
                return v.clone();
            }
        }
        let q = Command::new(exe)
            .args(["--query-gpu=utilization.gpu,temperature.gpu,memory.used,memory.total", "--format=csv,noheader,nounits"])
            .kill_on_drop(true)
            .output();
        let v = match time::timeout(Duration::from_secs(3), q).await {
            Ok(Ok(o)) => {
                let s = String::from_utf8_lossy(&o.stdout);
                let n: Vec<f64> = s.lines().next().unwrap_or("").split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if n.len() == 4 && n[3] > 0.0 {
                    json!({"gpu": n[0].round(), "gpu_temp": n[1].round(), "vram": (100.0 * n[2] / n[3]).round()})
                } else {
                    json!({})
                }
            }
            _ => json!({}),
        };
        self.gpu = Some((Instant::now(), v.clone()));
        v
    }

    pub(crate) async fn sample(&mut self) -> Value {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.nets.refresh(true);
        self.disks.refresh(true);
        self.comps.refresh(true);
        let dt = self.last.elapsed().as_secs_f64().max(1e-3);
        self.last = Instant::now();
        let (rx, tx) = self.nets.iter().fold((0u64, 0u64), |a, (_, n)| (a.0 + n.received(), a.1 + n.transmitted()));
        let ram = 100.0 * self.sys.used_memory() as f64 / self.sys.total_memory().max(1) as f64;
        let disk = self
            .disks
            .iter()
            .find(|d| matches!(d.mount_point().to_str(), Some("/") | Some("C:\\")))
            .or_else(|| self.disks.iter().next())
            .map(|d| 100.0 * (1.0 - d.available_space() as f64 / d.total_space().max(1) as f64))
            .unwrap_or(0.0);
        let mut s = json!({
            "t": "stats",
            "cpu": self.sys.global_cpu_usage().round(),
            "ram": ram.round(),
            "disk": disk.round(),
            "down": (rx as f64 / dt / 1024.0).round(),
            "up": (tx as f64 / dt / 1024.0).round(),
        });
        let temp = self.comps.iter().find_map(|c| {
            let l = c.label().to_lowercase();
            (l.contains("cpu") || l.contains("package") || l.contains("tctl") || l.contains("core")).then(|| c.temperature()).flatten()
        });
        if let Some(t) = temp {
            s["cpu_temp"] = json!(t.round());
        }
        if let Value::Object(g) = self.gpu().await {
            for (k, v) in g {
                s[k] = v;
            }
        }
        s
    }
}

/// The PC's figures for the app's Home page, which asks every few seconds while it's open.
pub(crate) async fn pc_now() -> Option<Value> {
    static S: tokio::sync::Mutex<Option<Stats>> = tokio::sync::Mutex::const_new(None);
    let mut g = S.lock().await;
    // nobody has looked for a while: start again, so the network's figure is for now and not for hours
    if g.as_ref().is_none_or(|s| s.last.elapsed() > Duration::from_secs(30)) {
        *g = Some(Stats::new().ok()?);
        time::sleep(Duration::from_millis(500)).await;
    }
    Some(g.as_mut()?.sample().await)
}

// ----------------------------------------------------------- plan usage ---
//
// How much of each platform's 5-hour and weekly plan limits is used (kept per platform in usage.rs).
// Sources: Claude Code's status line (runs `deskbot-bridge statusline`, which passes rate_limits
// on; it has no limit of a single model's), the `rate_limit_event` messages in the bridge's own `claude -p` runs, and Codex's events.
// The bot's top bar shows the platform in use.

pub(crate) static USAGE_TX: std::sync::OnceLock<tokio::sync::watch::Sender<u64>> = std::sync::OnceLock::new();

// ------------------------------------------------------------ PC presence ---

/// true while the PC has been left alone (no keyboard or mouse) for the set time
pub(crate) static PRESENCE_TX: std::sync::OnceLock<tokio::sync::watch::Sender<bool>> = std::sync::OnceLock::new();

/// Seconds since the last keyboard or mouse input on this PC (Windows only).
#[cfg(windows)]
pub(crate) fn pc_idle_secs() -> Option<u64> {
    #[repr(C)]
    struct LastInputInfo {
        cb_size: u32,
        dw_time: u32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetLastInputInfo(plii: *mut LastInputInfo) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetTickCount() -> u32;
    }
    let mut li = LastInputInfo { cb_size: std::mem::size_of::<LastInputInfo>() as u32, dw_time: 0 };
    // SAFETY: li is a valid LASTINPUTINFO with cbSize set, as the call requires
    let ok = unsafe { GetLastInputInfo(&mut li) } != 0;
    if !ok {
        return None;
    }
    let now = unsafe { GetTickCount() };
    Some(now.wrapping_sub(li.dw_time) as u64 / 1000)
}
#[cfg(not(windows))]
pub(crate) fn pc_idle_secs() -> Option<u64> {
    // for testing elsewhere: DESKBOT_IDLE_FILE names a file holding the idle seconds
    std::env::var("DESKBOT_IDLE_FILE").ok().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| t.trim().parse().ok())
}

/// Watch the PC: "away" after the set minutes without input, "back" on the next input.
pub(crate) async fn presence_watch() {
    let tx = PRESENCE_TX.get_or_init(|| tokio::sync::watch::channel(false).0);
    loop {
        time::sleep(Duration::from_secs(3)).await;
        let cfg = app::hub().cfg();
        let away = cfg.presence.sleep_with_pc && pc_idle_secs().is_some_and(|s| s >= cfg.presence.away_min.clamp(1, 120) * 60);
        if *tx.borrow() != away {
            info!("PC {}", if away { "left alone: the bot's screen sleeps" } else { "in use again: the bot's screen wakes" });
            let _ = tx.send(away);
        }
    }
}

pub(crate) static FRONT_TX: std::sync::OnceLock<tokio::sync::watch::Sender<String>> = std::sync::OnceLock::new();

/// Watch which app is in front, for app-aware pages and the app's list of recent apps.
pub(crate) async fn front_watch() {
    let tx = FRONT_TX.get_or_init(|| tokio::sync::watch::channel(String::new()).0);
    loop {
        time::sleep(Duration::from_millis(700)).await;
        let Some((exe, title)) = tokio::task::spawn_blocking(apps::foreground).await.ok().flatten() else { continue };
        // the app's own window doesn't count: you're arranging pages, not using an app
        if title.starts_with("DeskBudai") || exe.is_empty() {
            continue;
        }
        app::hub().saw_app(&exe, &title);
        if *tx.borrow() != exe {
            let _ = tx.send(exe);
        }
    }
}

/// The "on a call" light: tells the bot while an app is using the PC's microphone.
pub(crate) async fn calls_watch() {
    let mut last: Vec<String> = Vec::new();
    let mut sent_links = [0; 2];
    loop {
        time::sleep(Duration::from_secs(3)).await;
        let cfg = app::hub().cfg();
        let used = if cfg.calls.light || cfg.meeting.auto { tokio::task::spawn_blocking(calls::in_use).await.unwrap_or_default() } else { vec![] };
        crate::meeting::call(!used.is_empty());
        let now = if cfg.calls.light { used } else { vec![] };
        let online = app::hub().bots();
        let links = app::hub().links();
        // (one that's just connected needs telling)
        if now != last || links.iter().zip(&sent_links).any(|(n, was)| *n != 0 && n != was) {
            if now.len() > last.len() && online != 0 {
                info!("calls: microphone in use by {}", now.join(", "));
            }
            app::hub().send_device_json(json!({"t": "call", "on": !now.is_empty(), "app": now.first().cloned().unwrap_or_default()}));
            last = now;
        }
        sent_links = links;
    }
}

pub(crate) static NP_POKE: tokio::sync::Notify = tokio::sync::Notify::const_new();

/// What the now-playing screen shows, wherever it came from.
struct Playing {
    /// the app (media.rs), or "spotify:" for Spotify's own service
    app: String,
    id: String,
    song: String,
    artist: String,
    album: String,
    /// Spotify's address for the cover; the other apps give the picture itself
    art: String,
    playing: bool,
    pos: u64,
    dur: u64,
}

/// What to show now, or Err when Spotify couldn't be asked (leave things as they are).
async fn playing(want: &str, keep: &str) -> Result<Option<Playing>> {
    let list = media::list().await;
    let found = media::pick(&list, want, keep);
    let is_spotify = |t: &media::Track| media::kind(&t.app) == "spotify";
    // Spotify's own service knows more (a bigger cover, other devices), unless another app is playing
    if spotify::signed_in() && (want == "auto" || want == "spotify") && found.is_none_or(|t| is_spotify(t) || !t.playing) {
        match spotify::now().await {
            Ok(n) => {
                let s = |k: &str| n[k].as_str().unwrap_or("").to_string();
                let playing = n["playing"] == true;
                if !s("id").is_empty() && (playing || found.is_none_or(is_spotify)) {
                    let (pos, dur) = (n["pos"].as_u64().unwrap_or(0), n["dur"].as_u64().unwrap_or(0));
                    return Ok(Some(Playing { app: "spotify:".into(), id: s("id"), song: s("song"), artist: s("artists"), album: s("album"), art: s("art"), playing, pos, dur }));
                }
            }
            Err(e) if found.is_none() => return Err(e),
            Err(_) => {}
        }
    }
    Ok(found.cloned().map(|t| Playing { id: format!("{}|{}|{}", t.app, t.song, t.artist), app: t.app, song: t.song, artist: t.artist, album: t.album, art: String::new(), playing: t.playing, pos: t.pos, dur: t.dur }))
}

/// How big the cover is on the bot (ART_S in the firmware's ui.rs).
const COVER: u32 = 188;

/// What's playing, on the bot: the song as a line under the face, and the now-playing screen with its cover, in place of
/// the face or on its own page.
pub(crate) async fn playing_watch() {
    use std::hash::{Hash, Hasher};
    // what was last sent: mode, song id, playing, where in the song, when
    let mut np_sent: Option<(&'static str, String, bool, u64, Instant)> = None;
    // the cover the bots have (0: none)
    let mut art_sent: Option<u64> = None;
    let mut paused_since: Option<Instant> = None;
    let mut was = [0; 2];
    let mut keep = String::new();
    loop {
        let cfg = app::hub().cfg();
        // the now-playing screen in place of the face; else a scrolling line under the face, all the
        // time or when the song changes
        // the Now playing page (in the page order) needs the song too
        let page = [&cfg.layout, &cfg.desktop.layout].into_iter().chain(cfg.bot_pages.values().filter(|o| o.own_pages).map(|o| &o.layout)).flatten().any(|l| l.order.iter().any(|o| o == "music"));
        let mode: &'static str = if cfg.spotify.now_playing {
            "face"
        } else if cfg.spotify.marquee_always || cfg.spotify.show_song {
            "marquee"
        } else if page {
            "page"
        } else {
            ""
        };
        // the cover for the now-playing screen, in place of the face or on its page
        let with_art = cfg.spotify.now_playing || page;
        // quicker while the song is on screen, so pausing and skipping show up soon
        let wait = if with_art || cfg.spotify.marquee_always { Duration::from_secs(3) } else { Duration::from_secs(6) };
        tokio::select! {
            _ = time::sleep(wait) => {}
            _ = NP_POKE.notified() => time::sleep(Duration::from_millis(500)).await,
        }
        let online = app::hub().bots();
        let links = app::hub().links();
        if links != was {
            was = links;
            np_sent = None; // a bot that has just connected needs everything again
            art_sent = None;
        }
        let found = if online == 0 || mode.is_empty() {
            None
        } else {
            match playing(&cfg.media.source, &keep).await {
                Ok(p) => p,
                Err(_) => continue,
            }
        };
        // the face comes back when nothing plays, or after a few minutes paused
        paused_since = if found.as_ref().is_some_and(|p| p.playing) { None } else { paused_since.or(Some(Instant::now())) };
        let Some(p) = found.filter(|_| paused_since.is_none_or(|t| t.elapsed() <= Duration::from_secs(180))) else {
            *media::NOW.lock().unwrap() = None;
            if np_sent.take().is_some() {
                app::hub().send_device_json(json!({"t": "np", "on": false}));
            }
            continue;
        };
        keep = p.app.clone();
        *media::NOW.lock().unwrap() = Some((p.app.clone(), p.song.clone(), p.artist.clone()));
        let mut art = None;
        if with_art {
            // told apart by Spotify's address or by the picture itself (it can come a moment after the title)
            let bytes = if p.app == "spotify:" { None } else { media::cover(&p.app).await };
            let mut h = std::hash::DefaultHasher::new();
            (&p.art, &bytes).hash(&mut h);
            let is = if p.art.is_empty() && bytes.is_none() { 0 } else { h.finish() };
            if art_sent != Some(is) {
                art_sent = Some(is);
                let frame = match bytes {
                    _ if is == 0 => None,
                    Some(b) => Some(spotify::picture_frame(b, COVER).await),
                    None => Some(spotify::art_frame(&p.art, COVER).await),
                };
                match frame {
                    Some(Ok(f)) => {
                        app::hub().send_cover(app::bin_msg(6, f));
                        art = Some(true);
                    }
                    Some(Err(_)) => {
                        warn!("now playing: the cover couldn't be read");
                        art = Some(false);
                    }
                    None => art = Some(false),
                }
            }
        }
        // someone moved along in the song
        let jumped = |pos: u64, at: Instant| p.playing && p.dur > 0 && p.pos.abs_diff(pos + at.elapsed().as_millis() as u64) > 4000;
        let changed = np_sent.as_ref().is_none_or(|(m, i, pl, pos, at)| *m != mode || *i != p.id || *pl != p.playing || jumped(*pos, *at) || at.elapsed() > Duration::from_secs(20));
        if changed || art.is_some() {
            let mut v = json!({
                "t": "np", "on": true, "mode": mode, "face": cfg.spotify.now_playing, "always": cfg.spotify.marquee_always,
                "song": p.song, "artist": p.artist, "album": p.album,
                "playing": p.playing, "pos": p.pos, "dur": p.dur,
            });
            if art == Some(false) {
                v["art"] = json!(false);
            }
            app::hub().send_device_json(v);
            np_sent = Some((mode, p.id, p.playing, p.pos, Instant::now()));
        }
    }
}

/// A now-playing button on the bot: for the app it shows (Spotify's own controls when connected, as they work whatever
/// device is playing), else the media keys.
pub(crate) async fn np_control(cmd: &str) -> Result<()> {
    let cmd = match cmd {
        "prev" => "prev",
        "next" => "next",
        _ => "playpause",
    };
    let app = media::NOW.lock().unwrap().as_ref().map(|n| n.0.clone());
    let done = match app.as_deref() {
        Some("spotify:") => spotify::run(cmd, "").await.is_ok(),
        // (on a TV the media keys would work something else, on this PC)
        Some(a) if tv::of(a).is_some() => {
            if let Err(e) = media::control(a, cmd).await {
                crate::extras::tell_quietly(&format!("{e:#}"), "", true);
            }
            true
        }
        Some(a) => media::control(a, cmd).await.is_ok(),
        None => false,
    };
    if !done {
        let key = match cmd {
            "prev" => "prevtrack",
            "next" => "nexttrack",
            _ => "playpause",
        };
        tokio::task::spawn_blocking(move || hotkey(key)).await??;
    }
    NP_POKE.notify_one();
    Ok(())
}

/// The page ("p2") that goes with a program, or "" when none does.
pub(crate) fn page_for_app(cfg: &Config, exe: &str) -> String {
    cfg.pages
        .iter()
        .position(|p| p.in_full() && p.apps.iter().any(|a| apps::same_program(exe, a)))
        .map(|i| format!("p{i}"))
        .unwrap_or_default()
}

pub(crate) fn unix_now() -> i64 {
    usage::now()
}

/// Usage figures from one platform's tool, kept for that platform.
pub(crate) fn usage_from(platform: &str, window: &str, pct: f64, resets_at: i64) {
    usage::set_window(platform, window, pct, resets_at);
}

/// Something in the usage changed: the bot's top bar gets fresh figures.
pub(crate) fn usage_changed() {
    if let Some(tx) = USAGE_TX.get() {
        tx.send_modify(|n| *n += 1);
    }
}

/// The AI platform changed: the bot shows that platform's usage, the sessions page shows its
/// sessions, and the bot shows its name.
pub(crate) fn ai_changed() {
    usage_changed();
    if let Some(code) = CODE.get() {
        code.publish();
    }
}

pub(crate) static CODE: std::sync::OnceLock<Arc<Code>> = std::sync::OnceLock::new();

/// Keep the plan usage of the platform in use fresh while the bot is connected: when the newest
/// figure is older than the set interval, ask the plan a tiny question (its reply carries the limits).
pub(crate) async fn live_usage() {
    let mut last_try = 0i64;
    let mut plan_checked: (String, i64) = (String::new(), 0);
    loop {
        time::sleep(Duration::from_secs(30)).await;
        let cfg = app::hub().cfg();
        let p = cfg.ai.platform.clone();
        // which plan the sign-in is on: asked of the tool (free, no question to the AI) when the
        // platform changes and every few hours
        if ai::via(&cfg, &p) != "api" && (plan_checked.0 != p || unix_now() - plan_checked.1 > 6 * 3600) {
            plan_checked = (p.clone(), unix_now());
            let _ = ai::cli_status(&p).await;
        }
        if studio::on() || !cfg.usage.live || ai::via(&cfg, &p) == "api" || cfg.claude.backend == "echo" || app::hub().bots() == 0 {
            continue;
        }
        let every = cfg.usage.every_min.clamp(2, 240) as i64 * 60;
        let now = unix_now();
        let newest = usage::newest(&p).unwrap_or(0);
        // also wait after a failed try, so a broken sign-in isn't retried every 30 s
        if now - newest < every || now - last_try < every {
            continue;
        }
        last_try = now;
        if let Err(e) = ai::Ai::new().probe(&p).await {
            warn!("live usage: couldn't check {p}: {e:#}");
        }
    }
}

/// The message for the device: the platform in use, its model and effort, and percent used and
/// seconds until reset for each known window, with the reset as a local date and time. A window
/// whose reset time has passed is shown as 0% (it starts again empty).
pub(crate) fn usage_msg() -> Value {
    let now = unix_now();
    let cfg = app::hub().cfg();
    let platform = cfg.ai.platform.clone();
    let pc = cfg.ai.get(&platform);
    let api = ai::via(&cfg, &platform) == "api";
    let mut v = json!({
        "t": "usage",
        "plat": ai::display_name(&platform),
        "model": if pc.model.is_empty() { "default model".to_string() } else { pc.model.clone() },
        "effort": pc.effort,
        "via": if api { "api" } else { "plan" },
        "plan": if api { String::new() } else { plan_name(&cfg, &platform) },
    });
    // a free ChatGPT account has one limit, for the month. The bot has only two bars, for 5 hours and the week, so this goes
    // beside the plan's name (which has room for 16 letters)
    if let (false, Some((pct, reset))) = (api, usage::window(&platform, "month")) {
        let pct = if reset > 0 && reset <= now { 0.0 } else { pct };
        v["plan"] = json!(format!("{} {pct:.0}%/month", v["plan"].as_str().unwrap_or("")).trim());
    }
    for (key, window) in [("h5", "five_hour"), ("wk", "seven_day")] {
        if let Some((pct, reset)) = usage::window(&platform, window) {
            let left = (reset - now).max(0);
            v[key] = json!(if reset > 0 && left == 0 { 0 } else { pct.round() as i64 });
            v[format!("{key}_reset")] = json!(left);
            if reset > now {
                v[format!("{key}_at")] = json!(local_when(reset));
            }
        }
    }
    let r = usage::report();
    v["tok_h5"] = json!(r[&platform]["tokens"]["five_hour"]["in"].as_u64().unwrap_or(0) + r[&platform]["tokens"]["five_hour"]["out"].as_u64().unwrap_or(0));
    v["tok_wk"] = json!(r[&platform]["tokens"]["week"]["in"].as_u64().unwrap_or(0) + r[&platform]["tokens"]["week"]["out"].as_u64().unwrap_or(0));
    v
}

/// The plan to show: the one set on the Usage page, or else the one the sign-in tool reported (nothing if that can't be right).
pub(crate) fn plan_name(cfg: &Config, platform: &str) -> String {
    match cfg.usage.plans.get(platform).map(String::as_str) {
        Some(p) if !p.is_empty() && p != "auto" => p.to_string(),
        _ => usage::plan(platform).unwrap_or_default(),
    }
}

/// A reset time in this PC's time zone, short enough for the bot: "Today 20:22",
/// "Tomorrow 09:00" or "Sat 26 Dec 09:29".
pub(crate) fn local_when(unix: i64) -> String {
    use chrono::{Local, TimeZone};
    let Some(t) = Local.timestamp_opt(unix, 0).single() else { return String::new() };
    let today = Local::now().date_naive();
    let day = t.date_naive();
    if day == today {
        t.format("Today %H:%M").to_string()
    } else if Some(day) == today.succ_opt() {
        t.format("Tomorrow %H:%M").to_string()
    } else {
        t.format("%a %-d %b %H:%M").to_string()
    }
}

/// `deskbot-bridge statusline`: Claude Code's status line. Passes the plan usage to the running bridge
/// and prints a short line for the terminal.
pub(crate) fn run_statusline() -> ! {
    use std::io::{Read, Write};
    let mut input = Vec::new();
    let _ = std::io::stdin().take(1024 * 1024).read_to_end(&mut input);
    let v: Value = serde_json::from_slice(&input).unwrap_or(Value::Null);
    let rl = &v["rate_limits"];
    let mut parts = Vec::new();
    for (label, window) in [("5h", "five_hour"), ("week", "seven_day")] {
        if let Some(p) = rl[window]["used_percentage"].as_f64() {
            parts.push(format!("{label} {p:.0}%"));
        }
    }
    if !rl.is_null() {
        let msg = json!({"usage": rl});
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], HOOK_PORT));
        if let Ok(mut s) = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(200)) {
            let _ = s.set_write_timeout(Some(std::time::Duration::from_millis(300)));
            let _ = s.write_all(msg.to_string().as_bytes());
        }
    }
    let model = v["model"]["display_name"].as_str().unwrap_or("Claude");
    if parts.is_empty() {
        println!("{model}");
    } else {
        println!("{model} | {}", parts.join(" | "));
    }
    std::process::exit(0)
}

// ------------------------------------------------ what DeskBudai itself uses ---

/// The program's plain name, and what it's for, for everything DeskBudai runs.
fn part_of(name: &str, desktop: bool) -> &'static str {
    let n = name.to_lowercase();
    let n = n.trim_end_matches(".exe");
    if n.starts_with("deskbot-bridge") {
        if desktop { "Windows Companion" } else { "The app, in the background" }
    } else if n.starts_with("whisper") || n == "main" {
        "Understanding speech"
    } else if n.starts_with("piper") {
        "Speaking"
    } else if ["claude", "codex", "grok", "node"].contains(&n) {
        "The AI program"
    } else {
        "Tray icon and small helpers"
    }
}

/// Processor (percent of the whole PC, since the last look) and memory for each part of DeskBudai. Only worked out
/// when the app asks, so it costs nothing the rest of the time.
pub(crate) fn own_use() -> Result<Value> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, UpdateKind};
    static SYS: std::sync::Mutex<Option<(sysinfo::System, Instant)>> = std::sync::Mutex::new(None);
    let mut g = SYS.lock().unwrap();
    let what = ProcessRefreshKind::nothing().with_cpu().with_memory().with_cmd(UpdateKind::OnlyIfNotSet).without_tasks();
    if g.is_none() {
        *g = Some((sysinfo::System::new()?, Instant::now() - Duration::from_secs(60)));
    }
    let (sys, last) = g.as_mut().unwrap();
    if last.elapsed() > Duration::from_secs(20) {
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, what);
        sys.refresh_cpu_usage();
        std::thread::sleep(Duration::from_millis(1000));
    }
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, what);
    sys.refresh_memory();
    sys.refresh_cpu_usage();
    *last = Instant::now();
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f32;
    let me = sysinfo::get_current_pid().map_err(|e| anyhow!("{e}"))?;
    let keeper = sys.process(me).and_then(|p| p.parent()).filter(|p| sys.process(*p).is_some_and(|p| p.name().to_string_lossy().starts_with("deskbot-bridge")));
    // everything started from here, however far down
    let ours = |mut pid: sysinfo::Pid| {
        for _ in 0..12 {
            if pid == me || Some(pid) == keeper {
                return true;
            }
            match sys.process(pid).and_then(|p| p.parent()) {
                Some(p) => pid = p,
                None => return false,
            }
        }
        false
    };
    let mut parts: std::collections::BTreeMap<&str, (f32, u64)> = Default::default();
    for (pid, p) in sys.processes() {
        let name = p.name().to_string_lossy().to_string();
        if ours(*pid) || name.to_lowercase().starts_with("whisper-server") {
            let desktop = p.cmd().iter().any(|a| a == "desktop");
            let e = parts.entry(part_of(&name, desktop)).or_default();
            e.0 += p.cpu_usage() / cores;
            e.1 += p.memory();
        }
    }
    let (cpu, mem) = parts.values().fold((0.0, 0), |a, p| (a.0 + p.0, a.1 + p.1));
    let r1 = |x: f32| (x * 10.0).round() / 10.0;
    Ok(json!({
        "cores": cores, "total": sys.total_memory(), "pc_cpu": r1(sys.global_cpu_usage()), "pc_mem": sys.used_memory(), "cpu": r1(cpu), "mem": mem,
        "parts": parts.iter().map(|(n, (c, m))| json!({"name": n, "cpu": r1(*c), "mem": m})).collect::<Vec<_>>(),
    }))
}
