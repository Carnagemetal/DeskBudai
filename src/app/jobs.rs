//! Build and update jobs, and the ready-made firmware download.

use super::*;

// ---------------------------------------------------------------- build jobs ---

pub(crate) async fn post_build(Json(v): Json<Value>) -> Response {
    let what = v["what"].as_str().unwrap_or("").to_string();
    match start_job(&what) {
        Ok(waiting) => Json(json!({"ok": true, "waiting": waiting})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Start one of the app's jobs (a build, an update, an install), with its progress in the log. An install asked for while another
/// is going waits for its turn: true.
pub(crate) fn start_job(what: &str) -> Result<bool> {
    let what = what.to_string();
    let install = what.strip_prefix("install_").map(String::from);
    if !["bridge", "flash", "ota", "fw", "update", "addbot", "speech_firewall"].contains(&what.as_str()) && !install.as_deref().is_some_and(|w| w == "speech" || w == "parakeet" || w == "ollama" || crate::install::tool_steps(w).is_some()) {
        bail!("unknown build");
    }
    {
        let mut j = hub().job.lock().unwrap();
        if let Some(running) = j.as_ref() {
            // (not behind a build or an update: those end by starting the bridge again)
            if install.is_some() && running.starts_with("install_") && *running != what {
                drop(j);
                crate::downloads::wait(&what);
                return Ok(true);
            }
            bail!("{running} is already running");
        }
        *j = Some(what.clone());
    }
    hub().event(json!({"k": "job", "name": what, "state": "running"}));
    let bot = matches!(what.as_str(), "flash" | "fw" | "ota" | "addbot");
    if bot {
        crate::progress::bot();
    }
    tokio::spawn(async move {
        let name = what.clone();
        // (an update from source is built here, not downloaded)
        let dl = (install.is_some() || what == "update" && crate::update::downloads()).then(|| crate::downloads::begin(&what));
        let work = async move {
        match what.as_str() {
            "bridge" => {
                // then the bot gets its new firmware too, if there is any
                crate::update::mark_pending();
                let r = build_bridge().await;
                if r.is_err() {
                    crate::update::unmark_pending();
                }
                r
            }
            "flash" => {
                let port = hub().cfg().app.serial_port.clone();
                build_flash(port).await
            }
            "fw" => update_fw().await,
            "ota" => crate::bots::update_asked().await,
            "addbot" => crate::bots::set_up().await,
            "update" => crate::update::install().await,
            "install_speech" => crate::install::speech().await,
            "install_parakeet" => crate::parakeet::install().await,
            "speech_firewall" => crate::parakeet::shield().await,
            "install_ollama" => crate::ollama::install().await,
            w => install_tool(w.trim_start_matches("install_")).await,
        }
        };
        let task = tokio::spawn(async move {
            match dl {
                Some(id) => crate::downloads::within(id, work).await,
                None => work.await,
            }
        });
        if let Some(id) = dl.filter(|_| install.is_some()) {
            crate::downloads::stops(id, task.abort_handle());
        }
        crate::setup::hold(&name, task.abort_handle());
        let what = name;
        let r = task.await.unwrap_or_else(|e| Err(anyhow!(if e.is_cancelled() { "stopped" } else { "it stopped unexpectedly" })));
        *hub().job.lock().unwrap() = None;
        if let Some(id) = dl {
            crate::downloads::end(id, r.as_ref().map(|_| ()).map_err(|e| {
                let msg = format!("{e:#}");
                if msg == "stopped" { msg } else { crate::setup::plain(&what, &msg) }
            }));
        }
        let ok = r.is_ok();
        let said = crate::history::job(&what, ok);
        crate::history::note(said.clone(), ok);
        match r {
            Ok(msg) => {
                hub().log(format!("✔ {msg}"));
                hub().event(json!({"k": "job", "name": what, "state": "ok", "msg": msg, "said": said}));
            }
            Err(e) => {
                let msg = format!("{e:#}");
                hub().log(format!("✘ {msg}"));
                let plain = if msg == "stopped" { "Stopped. Nothing else was changed.".to_string() } else { crate::setup::plain(&what, &msg) };
                if msg != "stopped" {
                    crate::news::extra(crate::news::News::new("failed", "THAT DIDN'T WORK", format!("{said}\n{plain}")).alert());
                }
                hub().event(json!({"k": "job", "name": what, "state": "failed", "msg": msg, "plain": plain, "said": said}));
            }
        }
        // (after building the app, there's still starting it again)
        if bot || !ok {
            crate::progress::ended(ok);
        }
        crate::downloads::next();
    });
    Ok(false)
}

/// The firmware the bot should be on: the source's version, or the ready-made one's.
pub(crate) fn fw_target() -> Option<String> {
    if has_source() { fw_version(&dirs().1) } else { bundle().map(|b| b.2) }
}

/// The firmware version the bot reported, if it is connected.
pub(crate) fn bot_version() -> Option<String> {
    hub().settings()["version"].as_str().map(String::from)
}

/// Which run of the bridge this is: an open window reloads when it changes, so after any
/// restart or update it always shows the new app.
pub(crate) fn boot_id() -> &'static str {
    static ID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ID.get_or_init(|| format!("{}-{}", std::process::id(), crate::usage::now()))
}

/// Install one of the wizard's tools, then pick up the new PATH.
pub(crate) async fn install_tool(what: &str) -> Result<String> {
    let (name, steps) = crate::install::tool_steps(what).ok_or_else(|| anyhow::anyhow!("unknown tool"))?;
    let (dir, _) = dirs();
    crate::downloads::parts(steps.len());
    for (prog, args) in steps {
        crate::downloads::part("");
        crate::downloads::line("Installing");
        crate::install::refresh_path().await;
        run(prog, &args, &dir).await?;
    }
    crate::install::refresh_path().await;
    hub().event(json!({"k": "state"}));
    Ok(format!("{name} installed"))
}

/// Run a program, sending its output to the app window line by line.
/// For the updater: run a program with its output in the app's log.
pub(crate) async fn run_logged(program: &str, args: &[&str], dir: &Path) -> Result<()> {
    run(program, args, dir).await
}

/// For the updater: rebuild and restart the bridge.
pub(crate) async fn build_bridge_job() -> Result<String> {
    build_bridge().await
}

/// The bridge's project folder.
pub(crate) fn bridge_dir() -> PathBuf {
    dirs().0
}

pub(crate) async fn run(program: &str, args: &[&str], dir: &Path) -> Result<()> {
    hub().log(format!("> {program} {}", args.join(" ")));
    // find it on PATH ourselves, so .cmd programs such as npm work on Windows too
    let mut cmd = Command::new(which::which(program).unwrap_or_else(|_| program.into()));
    clean_rust_env(&mut cmd);
    let mut child = cmd
        .args(args)
        .current_dir(dir)
        // nobody can see a question from git, so it fails instead of waiting for an answer
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("can't start {program} (is it installed and on PATH?)"))?;
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let a = tokio::spawn(async move {
        let mut l = BufReader::new(out).lines();
        while let Ok(Some(line)) = l.next_line().await {
            crate::setup::saw(&line);
            hub().log(line);
        }
    });
    let b = tokio::spawn(async move {
        let mut l = BufReader::new(err).lines();
        while let Ok(Some(line)) = l.next_line().await {
            crate::setup::saw(&line);
            hub().log(line);
        }
    });
    let status = child.wait().await?;
    let _ = a.await;
    let _ = b.await;
    if !status.success() {
        bail!("{program} failed ({status})");
    }
    Ok(())
}

/// When the bridge itself was started with `cargo run`, cargo and rustup leave settings behind
/// (which Rust toolchain, which rustc, the bridge's package details, and on Windows the toolchain's
/// folder at the front of PATH). Passed on, they would make the firmware build use the normal Rust
/// toolchain instead of the ESP32 one named in its rust-toolchain.toml. Start each build clean.
pub(crate) fn clean_rust_env(cmd: &mut Command) {
    for (k, _) in std::env::vars_os() {
        let k = k.to_string_lossy().into_owned();
        let drop = matches!(k.as_str(), "RUSTUP_TOOLCHAIN" | "RUSTC" | "RUSTDOC" | "RUSTC_WRAPPER" | "RUSTC_WORKSPACE_WRAPPER" | "CARGO" | "CARGO_ENCODED_RUSTFLAGS")
            || (k.starts_with("CARGO_") && !matches!(k.as_str(), "CARGO_HOME" | "CARGO_HTTP_PROXY" | "CARGO_HTTP_CAINFO" | "CARGO_NET_GIT_FETCH_WITH_CLI"));
        if drop {
            cmd.env_remove(&k);
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        let keep: Vec<PathBuf> = std::env::split_paths(&path)
            .filter(|p| {
                // drop a toolchain's own folder (it holds rustc and cargo), but keep everything else
                // there, such as the ESP32 linker in toolchains/esp/xtensa-esp-elf/bin
                let s = p.to_string_lossy().replace('\\', "/").to_lowercase();
                let in_toolchains = s.contains("rustup/toolchains/");
                let has_rustc = p.join("rustc.exe").exists() || p.join("rustc").exists();
                !(in_toolchains && has_rustc)
            })
            .collect();
        if let Ok(p) = std::env::join_paths(keep) {
            cmd.env("PATH", p);
        }
    }
}

pub(crate) fn dirs() -> (PathBuf, PathBuf) {
    let cfg = hub().cfg();
    let here = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let bridge = here.join(&cfg.app.bridge_dir);
    let fw = bridge.join(&cfg.app.fw_dir);
    (bridge, fw)
}

pub(crate) const EXE: &str = if cfg!(windows) { "deskbot-bridge.exe" } else { "deskbot-bridge" };

/// Build the bridge, then start the new one and stop this one.
pub(crate) async fn build_bridge() -> Result<String> {
    let (dir, _) = dirs();
    let built = dir.join("target").join("release").join(EXE);
    let me = std::env::current_exe()?;
    // Windows won't let the build replace a program that is running, but it can be renamed
    // a new version shows on the Windows Companion while it's being built, going by how long the last one took
    let (usual, to) = (crate::progress::app_secs(), fw_version(&dir).unwrap_or_else(|| env!("CARGO_PKG_VERSION").into()));
    crate::progress::build(&to, usual, "Building the app");
    let coming = (to != env!("CARGO_PKG_VERSION")).then(|| crate::desk::Coming::new(&to, usual));
    let begun = std::time::Instant::now();
    let running_built = std::fs::canonicalize(&me).ok() == std::fs::canonicalize(&built).ok();
    let old = crate::files::spare(&built);
    if running_built {
        std::fs::rename(&built, &old).context("moving the running bridge aside")?;
        // a copy in its place: if the PC is switched off during the build, there's still an app to start
        let _ = std::fs::copy(&old, &built);
    }
    if let Err(e) = run("cargo", &["build", "--release"], &dir).await {
        if running_built {
            // (this replaces the copy)
            let _ = std::fs::rename(&old, &built);
        }
        return Err(e);
    }
    if let Some(c) = coming {
        crate::progress::app_took(begun.elapsed().as_secs());
        c.done();
    }
    crate::progress::restart(&to, "Starting the new version");
    hub().log("starting the new bridge...");
    if crate::keeper::is_worker() {
        // the keeper starts the new build as soon as this one stops
        tokio::spawn(async {
            // let the app window see the result first
            time::sleep(Duration::from_millis(600)).await;
            info!("handing over to the new bridge");
            leave(crate::keeper::RESTART);
        });
        return Ok("bridge rebuilt, restarting (this window reconnects by itself)".into());
    }
    let mut cmd = std::process::Command::new(&built);
    cmd.args(std::env::args().skip(1)).current_dir(std::env::current_dir()?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        cmd.creation_flags(CREATE_NEW_CONSOLE);
    }
    cmd.spawn().context("starting the new bridge")?;
    tokio::spawn(async {
        // let the app window see the result first
        time::sleep(Duration::from_millis(600)).await;
        info!("handing over to the new bridge");
        crate::tray::remove();
        std::process::exit(0);
    });
    Ok("bridge rebuilt, restarting (this window reconnects by itself)".into())
}

/// The version in a project's Cargo.toml: the firmware's is what the bot will report after an update.
pub(crate) fn fw_version(fw: &Path) -> Option<String> {
    let text = std::fs::read_to_string(fw.join("Cargo.toml")).ok()?;
    let pkg = text.split("[package]").nth(1)?;
    let line = pkg.lines().find(|l| l.trim_start().starts_with("version"))?;
    Some(line.split('"').nth(1)?.to_string())
}

pub(crate) fn fw_elf(fw: &Path) -> PathBuf {
    fw.join("target").join("xtensa-esp32s3-none-elf").join("release").join("deskbot-fw")
}

/// Build the firmware for this board. (It lands in the same place for every board, so it's always built before it's used.)
pub(crate) async fn build_fw(fw: &Path, board: &Kind) -> Result<()> {
    if !fw.join("Cargo.toml").exists() {
        bail!("no firmware at {} (set app.fw_dir in the config)", fw.display());
    }
    crate::progress::building();
    run("cargo", &["build", "--release", "--no-default-features", "--features", board.feature], fw).await
}

/// Build the firmware and flash it over USB.
// ---- the ready-made download: firmware/ next to the app holds the firmware, built by GitHub ----

/// The folder the app runs from.
pub(crate) fn exe_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_else(|| ".".into())
}

/// The ready-made firmware that came with the app, if this is the download: the full image for a
/// USB flash, the app image for wireless updates, and its version.
pub fn bundle() -> Option<(PathBuf, PathBuf, String)> {
    bundle_for(crate::boards::usual())
}
pub(crate) fn bundle_for(board: &Kind) -> Option<(PathBuf, PathBuf, String)> {
    let d = exe_dir().join("firmware");
    let full = d.join(format!("{}-full.bin", board.file));
    let app = d.join(format!("{}-app.bin", board.file));
    let ver = std::fs::read_to_string(d.join("version.txt")).ok()?.trim().to_string();
    (full.exists() && app.exists()).then_some((full, app, ver))
}

/// The firmware source is here (building from source), rather than only the ready-made firmware.
pub fn has_source() -> bool {
    dirs().1.join("Cargo.toml").exists()
}

/// espflash: the copy that came with the app, else the one on PATH.
pub(crate) fn espflash() -> String {
    let local = exe_dir().join(if cfg!(windows) { "espflash.exe" } else { "espflash" });
    if local.exists() { local.to_string_lossy().into_owned() } else { "espflash".into() }
}

pub(crate) async fn build_flash(port: String) -> Result<String> {
    // the details that go over the cable are the first bot's, key and all: another room's bot would turn into it
    if crate::bots::several() && hub().here(crate::bots::MAIN) {
        bail!("with several bots, the first one is only flashed over USB while it isn't connected: use Update Bot, which goes over Wi-Fi, or Add a Bot for a new one");
    }
    flash_with(port, saved_net(), None, None).await.map(|r| match r {
        (_, Some(m)) => m,
        (m, None) => m,
    })
}
/// The same for a new bot, with these details; they have to reach it.
pub(crate) async fn flash_new(port: String, rec: crate::provision::NetRec, board: &'static Kind, sure: Option<String>) -> Result<()> {
    match flash_with(port, rec, Some(board), sure).await? {
        (_, None) => Ok(()),
        (_, Some(m)) => Err(anyhow!("{m}")),
    }
}
/// Flash the bot on this port and give it these details. `chosen` and `sure`: see `boards::on_cable`; with none chosen it's
/// the first bot. Returns what to say, or (second) that the details didn't go over.
pub(crate) async fn flash_with(port: String, rec: crate::provision::NetRec, chosen: Option<&'static Kind>, sure: Option<String>) -> Result<(String, Option<String>)> {
    let (_, fw) = dirs();
    if port.is_empty() {
        bail!("pick the bot's USB port first");
    }
    // one that answers says what board it is: never the firmware for another
    let p = port.clone();
    let (says, status) = tokio::task::spawn_blocking(move || {
        let says = crate::provision::hello_usb(&p);
        let status = says.is_some().then(|| crate::provision::status_usb(&p));
        (says, status)
    })
    .await?;
    // (one that's connected is another room's: the first one isn't, or it would go over Wi-Fi)
    if chosen.is_some() || crate::bots::several() {
        match status {
            Some(Ok(s)) if s["bridge"] == true => bail!("the bot on the cable is one you use already: unplug it, and plug in the one to set up"),
            Some(Err(_)) => bail!("the bot on the cable didn't say whether it's in use already: unplug it, plug it back in and try again"),
            _ => {}
        }
    }
    let known = crate::bots::board_of(crate::bots::MAIN);
    let board = crate::boards::on_cable(says.as_ref(), chosen, sure.as_deref(), known).map_err(|it| match chosen {
        Some(c) => {
            crate::bots::says_its(&it);
            anyhow!("you chose {}, but the bot on the cable says it's {it}. Nothing was changed: choose which it is under Bots", c.name)
        }
        None => anyhow!("there's no firmware here for the bot on the cable ({it}): unplug it, plug it back in and try again"),
    })?;
    if has_source() {
        build_fw(&fw, board).await?;
        let elf = fw_elf(&fw);
        made_for(&std::fs::read(&elf).context("reading the firmware")?, board)?;
        crate::progress::flashing();
        // espflash.toml in the firmware folder supplies the partition table. Clearing the "which slot"
        // record (otadata) makes the bot start what was just flashed, even after a wireless update
        // switched it to the other slot.
        run(&espflash(), &["flash", "--port", &port, "--erase-parts", "otadata", &elf.to_string_lossy()], &fw).await?;
    } else {
        let (full, _, ver) = bundle_for(board).ok_or_else(|| anyhow!("no firmware for this board here: download DeskBudai again, or get the source to build it"))?;
        made_for(&std::fs::read(&full).context("reading the firmware")?, board)?;
        hub().log(format!("flashing the ready-made firmware {ver}"));
        crate::progress::flashing();
        // the full image: bootloader, partition table, a blank "which slot" record and the app
        run(&espflash(), &["write-bin", "--port", &port, "0x0", &full.to_string_lossy()], &exe_dir()).await?;
        // make sure it starts the new firmware straight away
        if run(&espflash(), &["reset", "--port", &port], &exe_dir()).await.is_err() {
            hub().log("(couldn't restart the bot from here: press its reset button, or unplug it and plug it back in)");
        }
    }
    // then give it the Wi-Fi and PC details over the same cable
    if rec.ssid.is_empty() {
        return Ok((String::new(), Some("firmware flashed over USB. Now fill in Connection settings on Settings and updates and press Save and send: it goes to the bot over USB".into())));
    }
    hub().log("sending the Wi-Fi and PC details over USB...");
    time::sleep(Duration::from_secs(3)).await;
    let r = tokio::task::spawn_blocking(move || crate::provision::send_usb(&port, &rec)).await?;
    Ok(match r {
        Ok(m) => (format!("firmware flashed over USB, and {m}"), None),
        Err(e) => (String::new(), Some(format!("firmware flashed over USB, but the Wi-Fi details didn't go over ({e:#}): press Save and send on Settings and updates to try again"))),
    })
}

/// Never another board's firmware, however it came to be here.
pub(crate) fn made_for(image: &[u8], board: &Kind) -> Result<()> {
    if !crate::boards::is_in(image, board) {
        bail!("this firmware isn't for {}: nothing was sent", board.name);
    }
    Ok(())
}

/// The bot's USB port, if it's plugged into this PC. A port someone picked by hand is taken at its
/// word; any other has to answer as a DeskBudai, so another project's board is never flashed.
pub(crate) async fn usb_bot() -> Option<String> {
    let picked = hub().cfg().app.serial_port.clone();
    tokio::task::spawn_blocking(move || {
        let ports = crate::provision::board_ports();
        if ports.contains(&picked) {
            return Some(picked);
        }
        ports.into_iter().find(|p| crate::provision::is_bot(p))
    })
    .await
    .ok()?
}

/// Update the bot's firmware the best way there is: over the USB cable if it's plugged in (quicker, and
/// it works whatever state the Wi-Fi is in), else over Wi-Fi.
pub(crate) async fn update_fw() -> Result<String> {
    // with several bots, the cable can't say which one it's on: they're updated over Wi-Fi, one at a time
    if crate::bots::several() {
        if !crate::bots::behind().is_empty() {
            return crate::bots::update_all().await;
        }
        if hub().bot_connected() {
            bail!("the bots that are connected are up to date. One that's away gets its update when it's back");
        }
        bail!("no bot is connected. For the first one, plug it in and use Build and Flash over USB; for another, block it and set it up again over USB");
    }
    let can_ota = || hub().bot_connected() && hub().settings()["ota"] == json!(true);
    hub().log("looking for the bot on a USB cable...");
    match usb_bot().await {
        Some(port) => {
            hub().log(format!("found it on {port}: updating over USB"));
            match build_flash(port).await {
                Ok(m) => return Ok(m),
                Err(e) if can_ota() => hub().log(format!("USB didn't work ({e:#}): trying Wi-Fi instead")),
                Err(e) => return Err(e),
            }
        }
        None if can_ota() => hub().log("it isn't on a USB cable: updating over Wi-Fi"),
        None => bail!("can't reach the bot: plug it into this PC with a USB-C cable, or get it connected over Wi-Fi, then try again"),
    }
    build_ota().await
}

/// Build the firmware and send it to the bot over Wi-Fi.
pub(crate) async fn build_ota() -> Result<String> {
    let Some(id) = hub().lead_id() else { bail!("the bot isn't connected") };
    if hub().settings()["ota"] != json!(true) {
        bail!("the bot's firmware can't take wireless updates yet: flash it over USB once");
    }
    let board = crate::bots::said_board(&id).await?;
    let (want, image) = fw_image(board).await?;
    let v = ota_to(&id, board, &want, &image).await?;
    Ok(format!("wireless update done: the bot is running firmware {v}"))
}

/// This board's firmware for a wireless update, built if it's to be, and its version.
pub(crate) async fn fw_image(board: &Kind) -> Result<(Option<String>, Vec<u8>)> {
    // (for the tests, which have no toolchain)
    if let Some(p) = std::env::var_os("DESKBOT_TEST_FW") {
        return Ok((fw_target(), std::fs::read(p)?));
    }
    let (_, fw) = dirs();
    Ok(if has_source() {
        let want = fw_version(&fw);
        build_fw(&fw, board).await?;
        let bin = fw.join("target").join("deskbot-fw.bin");
        run(&espflash(), &["save-image", "--chip", "esp32s3", &fw_elf(&fw).to_string_lossy(), &bin.to_string_lossy()], &fw).await?;
        (want, std::fs::read(&bin).context("reading the firmware image")?)
    } else {
        let (_, app, ver) = bundle_for(board).ok_or_else(|| anyhow!("no firmware for this board here: download DeskBudai again"))?;
        hub().log(format!("sending the ready-made firmware {ver}"));
        (Some(ver), std::fs::read(&app).context("reading the firmware image")?)
    })
}

/// Send this firmware to this bot, and wait for it to be back on it. Returns the version it says it's on.
pub(crate) async fn ota_to(id: &str, board: &Kind, want: &Option<String>, image: &[u8]) -> Result<String> {
    let now = || hub().board(id).and_then(|b| Some((b["link"].as_u64()?, b["settings"]["version"].as_str().map(String::from))));
    let Some((link, before)) = now() else { bail!("the bot isn't connected") };
    if !hub().board(id).is_some_and(|b| crate::boards::of(&b["settings"]) == Some(board)) {
        bail!("this bot is a different kind of board from the one this firmware is for");
    }
    made_for(image, board)?;
    let before = before.unwrap_or_default();
    send_ota(id, board, image).await?;
    hub().log("sent: waiting for the bot to restart");
    crate::progress::waiting();
    // the bot restarts, reconnects and reports its version: check it is the new one
    for _ in 0..90 {
        time::sleep(Duration::from_secs(1)).await;
        if let Some((_, Some(v))) = now().filter(|(l, _)| *l != link) {
            return match want {
                Some(w) if *w != v => Err(anyhow!("the bot restarted on firmware {v}, not {w}: the update didn't take (it was {before} before). Try Build and flash over USB")),
                _ => {
                    crate::desk::bot_updated(&v, &before);
                    Ok(v)
                }
            };
        }
    }
    Err(anyhow!("the update was sent, but the bot hasn't reconnected after 90 s: check its screen"))
}

/// The wireless update itself: begin, the image in 4 KB pieces (each acknowledged), end.
pub(crate) async fn send_ota(id: &str, board: &Kind, image: &[u8]) -> Result<()> {
    let (tx, mut rx) = mpsc::unbounded_channel();
    *hub().ota.lock().unwrap() = Some((id.into(), tx));
    let r = ota_inner(id, board, image, &mut rx).await;
    *hub().ota.lock().unwrap() = None;
    if r.is_err() {
        hub().send_to(id, json!({"t": "ota_abort"}));
    }
    hub().event(json!({"k": "ota", "pct": null}));
    r
}

/// The bot's next reply during an update.
pub(crate) async fn wait(rx: &mut mpsc::UnboundedReceiver<Value>, secs: u64) -> Result<Value> {
    match time::timeout(Duration::from_secs(secs), rx.recv()).await {
        Ok(Some(v)) if v["state"] == "error" => Err(anyhow!("the bot said: {}", v["msg"].as_str().unwrap_or("error"))),
        Ok(Some(v)) => Ok(v),
        Ok(None) => Err(anyhow!("update channel closed")),
        Err(_) => Err(anyhow!("the bot stopped answering")),
    }
}

pub(crate) async fn ota_inner(id: &str, board: &Kind, image: &[u8], rx: &mut mpsc::UnboundedReceiver<Value>) -> Result<()> {
    let crc = crc32fast::hash(image);
    hub().log(format!("sending {} KB to the bot", image.len() / 1024));
    if !hub().send_to(id, json!({"t": "ota_begin", "size": image.len(), "crc": crc, "board": board.id})) {
        bail!("the bot isn't connected");
    }
    hub().log("asking the bot to get ready");
    let r = wait(rx, 15).await.map_err(|e| anyhow!("{e} before the update started (no reply to the start message: is the bot running firmware from this session?)"))?;
    if r["state"] != "ready" {
        bail!("unexpected reply from the bot: {r}");
    }
    let mut off = 0usize;
    let mut last_pct = u64::MAX;
    while off < image.len() {
        let end = (off + 4096).min(image.len());
        let mut data = Vec::with_capacity(4 + end - off);
        data.extend_from_slice(&(off as u32).to_le_bytes());
        data.extend_from_slice(&image[off..end]);
        // kind 3: an update piece, never mistaken for speech audio
        if !hub().send_piece(id, bin_msg(3, data)) {
            bail!("the bot disconnected");
        }
        let r = wait(rx, 15).await.map_err(|e| anyhow!("{e} after {} of {} KB", off / 1024, image.len() / 1024))?;
        if r["state"] != "ack" || r["off"].as_u64() != Some(end as u64) {
            bail!("unexpected reply from the bot: {r}");
        }
        off = end;
        let pct = (off * 100 / image.len()) as u64;
        if pct != last_pct {
            if off == end && (pct / 25 != last_pct / 25 || last_pct == u64::MAX) {
                hub().log(format!("{pct}% sent"));
            }
            last_pct = pct;
            hub().event(json!({"k": "ota", "pct": pct, "bot": id}));
            crate::progress::sending(pct);
        }
    }
    hub().log("all sent, the bot is checking it");
    hub().send_to(id, json!({"t": "ota_end"}));
    let r = wait(rx, 30).await.map_err(|e| anyhow!("{e} while checking the image"))?;
    if r["state"] != "done" {
        bail!("unexpected reply from the bot: {r}");
    }
    Ok(())
}
