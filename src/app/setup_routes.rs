//! The app page's routes for setting up, the listening sound and voices.

use super::*;

// -------------------------------------------------------------------- setup ---

/// A config for a brand new setup: a random token, the default AI, and one page of buttons.
pub fn starter_config() -> Value {
    json!({
        "token": new_token(),
        "host": "0.0.0.0",
        "port": 8765,
        "ai": serde_json::to_value(AiView::from(&crate::AiCfg::default())).unwrap_or(Value::Null),
        "pages": [{
            "title": "Desk",
            "buttons": [
                {"id": "lock", "label": "Lock PC", "icon": "lock", "action": {"type": "lock"}},
                {"id": "snip", "label": "Screenshot", "icon": "snip", "action": {"type": "key", "keys": "win+shift+s"}},
                {"id": "desktop", "label": "Show desktop", "icon": "desk", "action": {"type": "key", "keys": "win+d"}},
                {"id": "new_chat", "label": "New chat", "icon": "new", "action": {"type": "reset_chat"}}
            ]
        }]
    })
}

/// 32 random hex characters.
pub fn new_token() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("random numbers");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub(crate) fn secrets_path() -> PathBuf {
    dirs().1.join("src").join("secrets.rs")
}

/// What secrets.rs holds now (the Wi-Fi password only as "there is one").
#[derive(Default)]
pub(crate) struct Secrets {
    pub(crate) ssid: Option<String>,
    pub(crate) password: Option<String>,
    pub(crate) ip: Option<[u8; 4]>,
    pub(crate) port: Option<u16>,
    pub(crate) token: Option<String>,
}

pub(crate) fn read_secrets() -> Option<Secrets> {
    let text = std::fs::read_to_string(secrets_path()).ok()?;
    let mut s = Secrets::default();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("pub const ") else { continue };
        let Some((name, value)) = rest.split_once('=') else { continue };
        let name = name.split(':').next().unwrap_or("").trim();
        let value = value.trim().trim_end_matches(';').trim();
        match name {
            "WIFI_SSID" => s.ssid = rust_str(value),
            "WIFI_PASSWORD" => s.password = rust_str(value),
            "BRIDGE_TOKEN" => s.token = rust_str(value),
            "BRIDGE_PORT" => s.port = value.parse().ok(),
            "BRIDGE_IP" => {
                let parts: Vec<u8> = value.trim_matches(|c| c == '[' || c == ']').split(',').filter_map(|p| p.trim().parse().ok()).collect();
                if let Ok(ip) = <[u8; 4]>::try_from(parts) {
                    s.ip = Some(ip);
                }
            }
            _ => {}
        }
    }
    Some(s)
}

/// A Rust string literal ("..." with \\ \" \n \t \u{..} escapes) back to its text.
pub(crate) fn rust_str(lit: &str) -> Option<String> {
    let inner = lit.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::new();
    let mut it = inner.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next()? {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '0' => out.push('\0'),
            'u' => {
                let hex: String = it.by_ref().skip_while(|c| *c == '{').take_while(|c| *c != '}').collect();
                out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
            }
            other => out.push(other),
        }
    }
    Some(out)
}

/// This PC's IPv4 addresses on the home network, the likeliest first.
pub(crate) fn pc_addresses() -> Vec<String> {
    let mut v = Vec::new();
    // the address the PC would use to reach the internet (nothing is sent)
    if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(a) = sock.local_addr() {
                v.push(a.ip().to_string());
            }
        }
    }
    #[cfg(windows)]
    if let Ok(o) = std::process::Command::new("ipconfig").output() {
        for line in String::from_utf8_lossy(&o.stdout).lines() {
            if line.contains("IPv4") {
                if let Some(ip) = line.rsplit(':').next().map(|x| x.trim().trim_end_matches("(Preferred)").to_string()) {
                    if ip.parse::<std::net::Ipv4Addr>().is_ok() && !v.contains(&ip) {
                        v.push(ip);
                    }
                }
            }
        }
    }
    v.retain(|ip| !ip.starts_with("127.") && !ip.starts_with("169.254."));
    v
}

/// Which of the tools the guide mentions are installed on this PC.
pub(crate) fn tools() -> Value {
    let has = |t: &str| which::which(t).is_ok();
    // espup puts the ESP32 Rust toolchain in rustup's toolchains folder, named "esp"
    let rustup_home = std::env::var_os("RUSTUP_HOME").map(PathBuf::from).or_else(|| {
        std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(|h| PathBuf::from(h).join(".rustup"))
    });
    let esp = rustup_home.is_some_and(|h| h.join("toolchains").join("esp").exists());
    json!({
        "cargo": has("cargo"), "espup": has("espup"), "esp_toolchain": esp, "espflash": has("espflash"),
        "node": has("node"), "claude": has("claude"), "codex": has("codex"),
        "stt": !hub().cfg().voice.stt.is_empty(), "tts": !hub().cfg().voice.tts.is_empty(),
        "speech": crate::install::speech_status(),
    })
}

pub(crate) async fn get_setup() -> Response {
    let cfg = hub().cfg();
    let rec = saved_net();
    let exists = !rec.ssid.is_empty();
    Json(json!({
        "secrets_exists": exists,
        "secrets_path": secrets_path().to_string_lossy(),
        "ssid": if exists { Some(rec.ssid.clone()) } else { None },
        "has_password": !rec.password.is_empty(),
        "ip": if rec.ip != [0; 4] { Some(rec.ip_text()) } else { None },
        "port_in_secrets": rec.port,
        "token_matches": rec.token == cfg.token,
        "token_previous": !cfg.token_previous.is_empty(),
        "token_hint": format!("…{}", cfg.token.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect::<String>()),
        "bridge_port": cfg.port,
        "pc_addresses": pc_addresses(),
        "tools": tools(),
    }))
    .into_response()
}

/// Ask the bot on a USB port how its Wi-Fi is getting on.
pub(crate) async fn post_setup_status(Json(v): Json<Value>) -> Response {
    let port = v["port"].as_str().unwrap_or("").to_string();
    if !crate::provision::board_ports().contains(&port) {
        return bad("the bot isn't on that port");
    }
    match tokio::task::spawn_blocking(move || crate::provision::status_usb(&port)).await {
        Ok(Ok(s)) => Json(s).into_response(),
        Ok(Err(e)) => bad(format!("{e:#}")),
        Err(e) => bad(e.to_string()),
    }
}

/// Nearby Wi-Fi networks, from this PC's Wi-Fi adapter (if it has one).
pub(crate) async fn post_setup_scan() -> Response {
    if !cfg!(windows) {
        return bad("scanning works on Windows only: type the network name");
    }
    let out = Command::new("netsh").args(["wlan", "show", "networks"]).stdin(Stdio::null()).output().await;
    match out {
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout).to_string();
            let mut nets: Vec<String> = text
                .lines()
                .filter_map(|l| {
                    let l = l.trim();
                    // "SSID 1 : MyNetwork"
                    if l.starts_with("SSID") && !l.starts_with("BSSID") { l.split_once(':').map(|(_, n)| n.trim().to_string()) } else { None }
                })
                .filter(|n| !n.is_empty())
                .collect();
            nets.dedup();
            if nets.is_empty() {
                bad("no networks found: this PC may have no Wi-Fi adapter (it is on Ethernet), so type the network name")
            } else {
                Json(json!({"networks": nets})).into_response()
            }
        }
        Err(e) => bad(format!("can't scan: {e}")),
    }
}

/// Save the Wi-Fi and PC details and send them to the bot (with a new token if asked).
pub(crate) async fn post_setup_write(Json(v): Json<Value>) -> Response {
    match setup_save(&v).await {
        Ok(msg) => Json(json!({"ok": true, "msg": msg})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// The details as they were last saved here: deskbot_net.json, else secrets.rs.
pub(crate) fn saved_net() -> crate::provision::NetRec {
    if let Some(r) = crate::provision::load() {
        return r;
    }
    let s = read_secrets().unwrap_or_default();
    crate::provision::NetRec {
        ssid: s.ssid.unwrap_or_default(),
        password: s.password.unwrap_or_default(),
        ip: s.ip.unwrap_or([0; 4]),
        port: s.port.unwrap_or(hub().cfg().port),
        token: s.token.unwrap_or_default(),
    }
}

/// Save the Wi-Fi and PC details, and get them to the bot: over Wi-Fi if it is connected, else
/// over USB if it is plugged in.
pub(crate) async fn setup_save(v: &Value) -> Result<String> {
    let old = saved_net();
    let ssid = v["ssid"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from).or(Some(old.ssid.clone()).filter(|s| !s.is_empty())).ok_or_else(|| anyhow!("enter the Wi-Fi network name"))?;
    if ssid.len() > 32 {
        bail!("Wi-Fi network names are at most 32 bytes");
    }
    // blank keeps the saved password, so it never has to come back to the window
    let typed = v["password"].as_str().filter(|p| !p.is_empty()).map(String::from);
    let password = match &typed {
        Some(p) => p.clone(),
        None if !old.password.is_empty() || !old.ssid.is_empty() => old.password.clone(),
        None => bail!("enter the Wi-Fi password"),
    };
    if !password.is_empty() && !(8..=63).contains(&password.len()) {
        bail!("Wi-Fi passwords are 8 to 63 characters");
    }
    let ip: std::net::Ipv4Addr = v["ip"].as_str().unwrap_or("").trim().parse().map_err(|_| anyhow!("enter this PC's address, like 192.168.1.50"))?;
    let cfg = hub().cfg();
    let mut token = cfg.token.clone();
    let mut notes: Vec<String> = Vec::new();
    if v["new_token"].as_bool() == Some(true) {
        // the bot may keep connecting with the old token until it has the new one
        let _saving = hub().saving();
        let mut raw = hub().raw.lock().unwrap().clone();
        let mut prev = cfg.token_previous.clone();
        if !prev.contains(&cfg.token) {
            prev.push(cfg.token.clone());
        }
        prev.retain(|t| !t.is_empty());
        let keep = prev.len().saturating_sub(2);
        prev.drain(..keep);
        token = new_token();
        raw["token"] = json!(crate::seal::word(&token)?);
        raw["token_previous"] = json!(prev.iter().map(|t| crate::seal::word(t)).collect::<Result<Vec<_>>>()?);
        hub().write_raw(raw)?;
        notes.push("made a new token".into());
        // the companion holds the token it was started with: closed here, it's started again with the new one
        hub().send_desks(json!({"t": "desk_set", "quit": true}));
    }
    let rec = crate::provision::NetRec { ssid, password, ip: ip.octets(), port: cfg.port, token };
    crate::provision::save(&rec)?;
    let changed = rec != old;
    blank_secrets(false)?;
    // now the bot
    let msg = if hub().bot_connected() {
        if changed {
            // the password only goes when it changed (or the network did)
            let with_pw = typed.is_some() || rec.ssid != old.ssid;
            for id in crate::bots::ids().into_iter().filter(|id| hub().here(id)) {
                let Some(token) = crate::bots::token_of(&id, &rec.token) else { continue };
                let mut m = crate::provision::NetRec { token, ..rec.clone() }.json(with_pw);
                m["t"] = json!("net_set");
                hub().send_plain(&id, m);
            }
            "sent to the bot over Wi-Fi: it switches now, and goes back to the old details by itself if the new ones don't work".to_string()
        } else {
            "the bot already has these".to_string()
        }
    } else {
        let port = cfg.app.serial_port.clone();
        let r = rec.clone();
        match tokio::task::spawn_blocking(move || crate::provision::send_usb(&port, &r)).await? {
            Ok(m) => m,
            Err(e) => format!("saved here. To give them to the bot, plug it in by USB and press Save and send again ({e:#})"),
        }
    };
    let msg = if notes.is_empty() { msg } else { format!("{} ({})", msg, notes.join(", ")) };
    info!("app: Wi-Fi and PC details saved: {msg}");
    hub().event(json!({"k": "state"}));
    Ok(msg)
}

/// A firmware built from source needs a secrets.rs to compile, but nothing in it: the bot keeps its details in its own flash.
/// Makes a blank one if there's none. `known`: also blanks one an older version filled in with the Wi-Fi password and the
/// token, now that the bot has said it keeps its own copy and the details are saved here, encrypted.
pub(crate) fn blank_secrets(known: bool) -> Result<()> {
    const BLANK: &str = "//! Blank on purpose: the DeskBudai app gives the bot its Wi-Fi and PC details over USB or Wi-Fi.\n\n\
        pub const WIFI_SSID: &str = \"\";\n\
        pub const WIFI_PASSWORD: &str = \"\";\n\
        pub const BRIDGE_IP: [u8; 4] = [0, 0, 0, 0];\n\
        pub const BRIDGE_PORT: u16 = 8765;\n\
        pub const BRIDGE_TOKEN: &str = \"\";\n";
    let path = secrets_path();
    if !path.parent().is_some_and(|p| p.exists()) || path.exists() && !(known && has_plain_secrets()) {
        return Ok(());
    }
    if path.exists() && !crate::provision::load().is_some_and(|r| !r.ssid.is_empty()) {
        let rec = saved_net();
        crate::provision::save(&rec)?;
        if crate::provision::load().as_ref() != Some(&rec) {
            bail!("the details couldn't be saved here first");
        }
    }
    let tmp = path.with_extension("rs.tmp");
    std::fs::write(&tmp, BLANK).context("writing secrets.rs")?;
    std::fs::rename(&tmp, &path).context("saving secrets.rs")
}

/// Is there still a Wi-Fi password or a token in secrets.rs?
pub fn has_plain_secrets() -> bool {
    let full = |t: Option<String>| t.is_some_and(|t| !t.is_empty());
    read_secrets().is_some_and(|s| full(s.password) || full(s.token))
}

/// The bot said it keeps its Wi-Fi and PC details in its own flash.
pub fn bot_keeps_its_own() {
    if has_plain_secrets() {
        match blank_secrets(true) {
            Ok(()) => info!("the bot keeps its own Wi-Fi details, so they're cleared from secrets.rs"),
            Err(e) => warn!("couldn't clear secrets.rs: {e:#}"),
        }
    }
}

pub(crate) fn token_sealed(raw: &Value) -> bool {
    let ok = |v: &Value| v.as_str().is_none_or(crate::seal::word_is_sealed);
    ok(&raw["token"]) && raw["token_previous"].as_array().is_none_or(|l| l.iter().all(ok))
}

/// Whether a settings file has its link token encrypted. A missing one has nothing to hide.
#[cfg(windows)]
pub fn token_file_is_sealed(path: &std::path::Path) -> bool {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).is_none_or(|v| token_sealed(&v))
}

/// What changed between two versions (CHANGELOG.md here), for the firmware or the app.
pub(crate) async fn get_changelog(axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>) -> Response {
    let text = crate::changelog::local().unwrap_or_default();
    let from = q.get("from").map(String::as_str).unwrap_or("0.0.0");
    let part = q.get("part").map(String::as_str).unwrap_or("all");
    Json(json!({"notes": crate::changelog::between(&text, from, q.get("to").map(String::as_str), part)})).into_response()
}

/// Everything the Integrations page shows (no secrets: only whether each one is saved).
pub(crate) async fn get_integrations() -> Response {
    let mut sp = crate::spotify::status().await;
    sp["show_song"] = json!(hub().cfg().spotify.show_song);
    sp["now_playing"] = json!(hub().cfg().spotify.now_playing);
    sp["marquee_always"] = json!(hub().cfg().spotify.marquee_always);
    let (ha, gh, ts, obs) = tokio::join!(crate::ha::status(), crate::github::status(), crate::tailscale::status(), crate::obs::status());
    let calls = tokio::task::spawn_blocking(crate::calls::in_use).await.unwrap_or_default();
    Json(json!({
        "spotify": sp,
        "discord": crate::discord::status(),
        "home_assistant": ha,
        "github": gh,
        "tailscale": ts,
        "calls": {"light": hub().cfg().calls.light, "now": calls},
        "media": crate::media::state().await,
        "day": crate::day::state(),
        "truenas": crate::truenas::status(),
        "obs": obs,
        "render": crate::render::state(),
    }))
    .into_response()
}

/// Save (or clear, with "") one of the integrations' secrets. Only these names are accepted.
pub(crate) async fn post_integration_key(Json(v): Json<Value>) -> Response {
    let id = v["id"].as_str().unwrap_or("");
    if !["discord_secret", "ha_token", "github_token", "obs_password", "truenas_key", "vlc_password", "jellyfin_key", "plex_token"].contains(&id) {
        return bad("unknown key");
    }
    let value = v["value"].as_str().unwrap_or("").trim();
    if value.len() > 1000 || value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return bad("that doesn't look like a key: paste just the key itself");
    }
    if id == "discord_secret" {
        // a new secret means a new sign-in
        let _ = crate::discord::disconnect();
    }
    match hub().set_key(id, value) {
        Ok(()) => {
            match id {
                "truenas_key" => crate::truenas::poke(),
                "jellyfin_key" | "plex_token" => crate::tv::poke(),
                _ => {}
            }
            Json(json!({"ok": true})).into_response()
        }
        Err(e) => bad(e),
    }
}

/// Places by name, for the weather.
pub(crate) async fn post_day_places(Json(v): Json<Value>) -> Response {
    let name: String = v["name"].as_str().unwrap_or("").trim().chars().take(80).collect();
    if name.chars().count() < 2 {
        return bad("type the name of a town");
    }
    match crate::day::places(&name).await {
        Ok(p) => Json(json!({"places": p})).into_response(),
        Err(e) => bad(e),
    }
}
/// Add a reminder ("at" as 2026-12-22T17:30, or nothing for any time), or take one off by its "id".
/// Everything between two dates, for the Calendar tab.
pub(crate) async fn get_calendar(axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>) -> Response {
    let d = |k: &str| q.get(k).and_then(|t| t.parse::<chrono::NaiveDate>().ok());
    let (Some(a), Some(b)) = (d("from"), d("to")) else { return bad("which days?") };
    match crate::agenda::month(a, b).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => bad(e),
    }
}
/// Save an event or alarm of your own, or take one off (or only one of its days).
pub(crate) async fn post_calendar(Json(v): Json<Value>) -> Response {
    if let Some(id) = v["remove"].as_u64() {
        crate::agenda::remove(id, v["day"].as_str().and_then(|t| t.parse().ok()));
        return ok();
    }
    match crate::agenda::save(&v) {
        Ok(text) => Json(json!({"text": text})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
/// A change to your lists and notes, by its "op". Answers with all of them.
pub(crate) async fn post_notes(Json(v): Json<Value>) -> Response {
    match crate::notes::act(&v) {
        Ok(v) => Json(v).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
/// Add a calendar by its link, take one off, or celebrate everything in it.
pub(crate) async fn post_day_calendar(Json(v): Json<Value>) -> Response {
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let r = match v["id"].as_u64() {
        Some(id) => crate::day::change_calendar(id, v["party"].as_bool()).map(|_| String::new()),
        None => crate::day::add_calendar(&t("kind"), &t("name"), &t("url")).await,
    };
    match r {
        Ok(text) => Json(json!({"text": text})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
pub(crate) async fn post_day_remind(Json(v): Json<Value>) -> Response {
    use chrono::TimeZone;
    if let Some(id) = v["done"].as_u64() {
        return match crate::day::finish(|r| r.id == id) {
            Some(t) => Json(json!({"text": format!("Done: {t}")})).into_response(),
            None => bad("that one has gone already"),
        };
    }
    if let Some(id) = v["put"].as_u64() {
        crate::day::put_on(id, crate::bots::tidy(&v["bots"]));
        return ok();
    }
    if let Some(id) = v["forget"].as_u64() {
        crate::day::forget(id);
        return ok();
    }
    let text = v["text"].as_str().unwrap_or("").trim();
    if text.is_empty() {
        return bad("say what to remind you of");
    }
    let at = v["at"].as_str().filter(|a| !a.is_empty());
    let when = at.and_then(|a| chrono::NaiveDateTime::parse_from_str(a, "%Y-%m-%dT%H:%M").ok()).and_then(|t| chrono::Local.from_local_datetime(&t).earliest()).map(|t| t.timestamp());
    if at.is_some() && when.is_none_or(|w| w <= crate::usage::now()) {
        return bad("that time has gone");
    }
    let bots = if v["bots"].is_array() { crate::bots::tidy(&v["bots"]) } else { crate::bots::usual("remind") };
    Json(json!({"text": crate::day::remind(text, when, bots)})).into_response()
}
/// Empty the list of what the app has done lately.
pub(crate) async fn post_history_clear() -> Response {
    crate::history::clear();
    ok()
}
/// Try the confetti, with this sound; or the bot's thank-you for an update.
pub(crate) async fn post_party(Json(v): Json<Value>) -> Response {
    let mut party = hub().cfg().party.clone();
    if let Some(u) = v["upgrade"].as_str() {
        party.upgrade = u.into(); // (just chosen, and perhaps not saved yet)
    }
    let sent = if v["updated"] == true {
        // (a random one is another one each time here)
        if !crate::UPGRADES.contains(&party.upgrade.as_str()) {
            let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() ^ d.as_secs() as u32);
            party.upgrade = crate::UPGRADES[crate::config::random_upgrade(n)].into();
        }
        // the version before this one, from the changelog
        let from = include_str!("../../CHANGELOG.md").lines().filter_map(|l| l.strip_prefix("## [")?.split(']').next()).nth(1).unwrap_or("");
        hub().send_device_json(json!({"t": "updated", "from": from, "upgrade": party.upgrade_style()}))
    } else { crate::party::go(v["sound"].as_str().unwrap_or("applause")) };
    if sent { ok() } else { bad("Connect the bot or show the Windows Companion first.") }
}

/// Choose a folder to watch for finished renders, in Windows' own window.
pub(crate) async fn post_render_pick() -> Response {
    match tokio::task::spawn_blocking(|| crate::render::pick_folder("Choose the folder you export to")).await {
        Ok(Ok(Some(p))) => {
            let mut l = hub().cfg().render.folders.clone();
            if !l.contains(&p) {
                l.push(p);
            }
            match hub().save(&json!({"render": {"folders": l}})) {
                Ok(()) => ok(),
                Err(e) => bad(e),
            }
        }
        Ok(Ok(None)) => ok(),
        Ok(Err(e)) => bad(e),
        Err(e) => bad(e),
    }
}

pub(crate) async fn post_discord_connect() -> Response {
    match crate::discord::connect_account().await {
        Ok(name) => {
            info!("discord: connected as {name}");
            Json(json!({"ok": true, "name": name})).into_response()
        }
        Err(e) => bad(e),
    }
}
pub(crate) async fn post_discord_disconnect() -> Response {
    match crate::discord::disconnect() {
        Ok(()) => Json(json!({"ok": true})).into_response(),
        Err(e) => bad(e),
    }
}
pub(crate) async fn post_discord_portal() -> Response {
    let _ = open::that("https://discord.com/developers/applications");
    Json(json!({"ok": true})).into_response()
}
pub(crate) async fn get_ha_entities() -> Response {
    match crate::ha::entities().await {
        Ok(v) => Json(json!({"entities": v})).into_response(),
        Err(e) => bad(e),
    }
}

/// Try one integration's button from the app ("Test" next to it), and say what came back.
pub(crate) async fn post_integration_test(Json(v): Json<Value>) -> Response {
    let cmd = v["cmd"].as_str().unwrap_or("");
    if let Some(id @ ("jellyfin" | "plex")) = v["app"].as_str() {
        return match crate::tv::test(id).await {
            Ok(t) => Json(t).into_response(),
            Err(e) => bad(e),
        };
    }
    let r = match v["app"].as_str().unwrap_or("") {
        "github" => crate::github::run(cmd).await,
        "tailscale" => crate::tailscale::run(cmd, "").await,
        "home_assistant" => crate::ha::run(if cmd.is_empty() { "show" } else { cmd }, v["entity"].as_str().unwrap_or("")).await,
        "discord" => crate::discord::run(cmd).await,
        "spotify" => crate::spotify::run(cmd, "").await,
        "obs" => crate::obs::run(cmd, v["scene"].as_str().unwrap_or("")).await,
        "vlc" => crate::media::vlc_test().await,
        "truenas" => crate::truenas::run(cmd).await,
        "day" => crate::day::run(cmd),
        "focus" => Ok(crate::focus::set(None)),
        _ => Err(anyhow!("unknown integration")),
    };
    match r {
        Ok(t) => Json(json!({"text": t})).into_response(),
        Err(e) => bad(e),
    }
}

pub(crate) async fn get_spotify() -> Response {
    let mut v = crate::spotify::status().await;
    v["show_song"] = json!(hub().cfg().spotify.show_song);
    v["now_playing"] = json!(hub().cfg().spotify.now_playing);
    v["marquee_always"] = json!(hub().cfg().spotify.marquee_always);
    Json(v).into_response()
}
pub(crate) async fn post_spotify_login() -> Response {
    match crate::spotify::login_url() {
        Ok(url) => {
            // the default browser, where you're likely signed in to Spotify already
            let opened = open::that(&url).is_ok();
            Json(json!({"url": url, "opened": opened})).into_response()
        }
        Err(e) => bad(e),
    }
}
/// Open Spotify's developer dashboard in the default browser.
pub(crate) async fn post_spotify_dashboard() -> Response {
    let _ = open::that("https://developer.spotify.com/dashboard");
    Json(json!({"ok": true})).into_response()
}
pub(crate) async fn post_spotify_logout() -> Response {
    match crate::spotify::sign_out() {
        Ok(()) => Json(json!({"ok": true})).into_response(),
        Err(e) => bad(e),
    }
}
/// Spotify sends the browser back here after you agree (or don't).
pub(crate) async fn get_spotify_callback(axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>) -> Response {
    let page = |title: &str, body: &str| {
        let esc = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        (
            [(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")],
            format!(
                "<!doctype html><meta charset=utf-8><title>DeskBudai and Spotify</title><body style=\"font:16px system-ui;max-width:520px;margin:80px auto;padding:0 20px\"><h1 style=\"font-size:22px\">{}</h1><p>{}</p><p>You can close this tab.</p>",
                esc(title),
                esc(body)
            ),
        )
            .into_response()
    };
    if let Some(e) = q.get("error") {
        return page("Spotify wasn't connected", &format!("Spotify said: {e}. Try Connect to Spotify again in the app."));
    }
    let (Some(code), Some(state)) = (q.get("code"), q.get("state")) else {
        return page("Spotify wasn't connected", "The link was missing its code. Try Connect to Spotify again in the app.");
    };
    match crate::spotify::finish_login(code, state).await {
        Ok(name) => {
            hub().event(json!({"kind": "spotify"}));
            info!("spotify: connected as {name}");
            page("Spotify is connected", &format!("Signed in as {name}. Your Spotify buttons now work without Spotify being in front."))
        }
        Err(e) => page("Spotify wasn't connected", &e.to_string()),
    }
}

pub(crate) async fn post_meeting(Json(v): Json<Value>) -> Response {
    crate::meeting::set(v["on"].as_bool());
    Json(crate::meeting::state()).into_response()
}

/// Quiet right now: for so many minutes, until morning, or not any more.
pub(crate) async fn post_quiet(Json(v): Json<Value>) -> Response {
    let r = match v["do"].as_str().unwrap_or("") {
        "for" => crate::quiet::now_for(Some(v["mins"].as_u64().unwrap_or(60).min(1440) as u32)),
        "morning" => crate::quiet::now_for(None),
        "stop" => crate::quiet::stop(),
        _ => return bad("that isn't something quiet hours do"),
    };
    match r {
        Ok(t) => Json(json!({"text": t, "quiet": crate::quiet::state()})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
/// Hear the Morning Briefing on this bot or the Companion.
pub(crate) async fn post_brief(Json(v): Json<Value>) -> Response {
    match crate::day::hear_brief(v["on"].as_str().unwrap_or("")) {
        Ok(()) => ok(),
        Err(e) => bad(format!("{e:#}")),
    }
}
pub(crate) async fn post_backup(Json(v): Json<Value>) -> Response {
    match crate::backup::act(&v).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
/// A backup file chosen in the browser.
pub(crate) async fn post_backup_file(file: axum::body::Bytes) -> Response {
    match crate::backup::chosen(file.to_vec()) {
        Ok(v) => Json(v).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

pub(crate) async fn post_focus(Json(v): Json<Value>) -> Response {
    match v["do"].as_str().unwrap_or("") {
        "start" => crate::focus::set(Some(true)),
        "stop" => crate::focus::set(Some(false)),
        "pause" => crate::focus::pause(None),
        "skip" => crate::focus::skip(),
        _ => String::new(),
    };
    Json(crate::focus::state()).into_response()
}

pub(crate) async fn get_taskgroups() -> Response {
    crate::taskgroups::state().map_or_else(|e| bad(format!("{e:#}")), |v| Json(v).into_response())
}
pub(crate) async fn post_taskgroups(Json(v): Json<Value>) -> Response {
    crate::taskgroups::post(&v).await.map_or_else(|e| bad(format!("{e:#}")), |v| Json(v).into_response())
}

/// Coding jobs: all of them in short, or one (`?job=`) with what was said, or what it changed (`&changes`).
pub(crate) async fn get_jobs(axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>) -> Response {
    let r = match q.get("job") {
        Some(j) if q.contains_key("changes") => crate::codejobs::changes(j),
        Some(j) => crate::codejobs::one(j),
        None => crate::codejobs::state(),
    };
    r.map_or_else(|e| bad(format!("{e:#}")), |v| Json(v).into_response())
}
pub(crate) async fn post_jobs(Json(v): Json<Value>) -> Response {
    crate::codejobs::post(&v).await.map_or_else(|e| bad(format!("{e:#}")), |v| Json(v).into_response())
}

pub(crate) async fn get_routines(axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>) -> Response {
    if q.contains_key("choices") {
        return Json(crate::routines::choices().await).into_response();
    }
    match crate::routines::state() {
        Ok(v) => Json(v).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("{e:#}")).into_response(),
    }
}
pub(crate) async fn post_routines(Json(v): Json<Value>) -> Response {
    match crate::routines::post(&v) {
        Ok(v) => Json(v).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("{e:#}")).into_response(),
    }
}

pub(crate) async fn get_faces() -> Response {
    crate::faces::state().map_or_else(|e| bad(format!("{e:#}")), |v| Json(v).into_response())
}
pub(crate) async fn post_faces(Json(v): Json<Value>) -> Response {
    crate::faces::post(&v).map_or_else(|e| bad(format!("{e:#}")), |v| Json(v).into_response())
}

pub(crate) async fn get_nfc() -> Response {
    nfc_reply(json!({})).await
}
pub(crate) async fn post_nfc(Json(v): Json<Value>) -> Response {
    nfc_reply(v).await
}
/// (on a thread of its own: writing a tag takes a moment)
pub(crate) async fn nfc_reply(v: Value) -> Response {
    let asked = tokio::task::spawn_blocking(move || if v["op"].is_null() { crate::nfc::state() } else { crate::nfc::post(&v) });
    match asked.await.map_err(anyhow::Error::from).and_then(|r| r) {
        Ok(j) => Json(j).into_response(),
        Err(e) => bad(&e.to_string()),
    }
}

/// The live tap test, on or off.
pub(crate) async fn post_tap_test(Json(v): Json<Value>) -> Response {
    let on = v["on"] == true;
    if on && !hub().bot_here() {
        return bad("the bot isn't connected");
    }
    crate::taps::test(on);
    ok()
}

pub(crate) async fn post_studio(Json(v): Json<Value>) -> Response {
    crate::studio::set(v["on"].as_bool());
    ok()
}

/// The processor and memory DeskBudai uses on this PC.
pub(crate) async fn get_own_use(axum::extract::RawQuery(q): axum::extract::RawQuery) -> Response {
    // Home wants the whole PC's figures too: graphics, disk, network and temperatures
    let pc = if q.as_deref() == Some("pc=1") { crate::watch::pc_now().await } else { None };
    match tokio::task::spawn_blocking(crate::watch::own_use).await {
        Ok(Ok(mut v)) => {
            if let Some(p) = pc {
                v["pc"] = p;
            }
            Json(v).into_response()
        }
        Ok(Err(e)) => bad(format!("{e:#}")),
        Err(e) => bad(e.to_string()),
    }
}

pub(crate) async fn get_audio_devices() -> Response {
    match tokio::task::spawn_blocking(crate::pcaudio::devices).await {
        Ok(list) => Json(json!({"devices": list})).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

/// The security posture for the Settings and Updates banner: re-reads the network type, then reports.
pub(crate) async fn get_posture() -> Response {
    tokio::join!(crate::posture::refresh_network(), crate::posture::refresh_reach());
    Json(crate::posture::snapshot()).into_response()
}

/// Say a test sentence on the PC's speakers with the current voice and device.
pub(crate) async fn post_audio_test() -> Response {
    let cfg = hub().cfg();
    if cfg.voice.tts.is_empty() {
        return (StatusCode::BAD_REQUEST, "set up speech first").into_response();
    }
    match crate::synthesize(&cfg.voice, "This is how I sound on your computer.").await {
        Ok(pcm) => {
            crate::pcaudio::play(pcm, &cfg.voice.pc_device, cfg.voice.pc_volume);
            Json(json!({"ok": true})).into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, format!("{e:#}")).into_response(),
    }
}

/// The PC's apps, for "Open an app" buttons and app-aware pages (kept for a minute).
pub(crate) async fn get_apps() -> Response {
    static CACHE: std::sync::Mutex<Option<(std::time::Instant, Vec<crate::apps::AppInfo>)>> = std::sync::Mutex::new(None);
    if let Some((at, list)) = CACHE.lock().unwrap().as_ref()
        && at.elapsed() < std::time::Duration::from_secs(60)
    {
        return Json(json!({"apps": list})).into_response();
    }
    match tokio::task::spawn_blocking(crate::apps::list).await {
        Ok(Ok(list)) => {
            *CACHE.lock().unwrap() = Some((std::time::Instant::now(), list.clone()));
            Json(json!({"apps": list})).into_response()
        }
        Ok(Err(e)) => bad(e),
        Err(e) => bad(e),
    }
}

/// The app in front just now (for "use the app in front" on a page), ignoring this app's window.
pub(crate) async fn get_front_app() -> Response {
    // the programs with a window open, once each
    let mut open: Vec<(String, String)> = Vec::new();
    for w in tokio::task::spawn_blocking(crate::apps::windows_open).await.unwrap_or_default() {
        let Some((exe, title)) = w.split_once('|') else { continue };
        let ours = exe.starts_with("deskbot") || title.starts_with("DeskBudai") || ["explorer", "textinputhost", "applicationframehost"].contains(&exe);
        if !ours && !open.iter().any(|(e, _)| e == exe) {
            open.push((exe.to_string(), title.to_string()));
        }
    }
    open.sort();
    Json(json!({"recent": hub().recent_apps(), "open": open.iter().map(|(e, t)| json!({"exe": e, "title": t.chars().take(80).collect::<String>()})).collect::<Vec<_>>()})).into_response()
}

/// "Check for updates" on the Build and update page.
pub(crate) async fn post_update_check() -> Response {
    match crate::update::check().await {
        Ok(v) => {
            *hub().update.lock().unwrap() = Some(v.clone());
            Json(v).into_response()
        }
        Err(e) => bad(format!("{e:#}")),
    }
}

/// "Forget Wi-Fi" on the Setup page: one bot (`on` is its id; none given: the first) or "all" of them drop their details and
/// wait to be set up again. One that isn't connected can't be told, and the answer says so.
pub(crate) async fn post_setup_forget(Json(v): Json<Value>) -> Response {
    let on = if v["on"].is_null() { Some(crate::bots::MAIN) } else { v["on"].as_str() };
    let list = match on {
        Some("all") => crate::bots::all(),
        Some(id) => crate::bots::live(id).into_iter().collect(),
        None => vec![],
    };
    if list.is_empty() {
        return bad("that bot isn't here any more");
    }
    let (cfg, several) = (hub().cfg(), crate::bots::several());
    let (mut told, mut missed) = (vec![], vec![]);
    for b in &list {
        let name = crate::bots::name_of(&b.id, &cfg);
        let name = if several && !b.room.is_empty() && b.room != name { format!("{name} ({})", b.room) } else { name };
        if hub().send_to(&b.id, json!({"t": "net_forget"})) { told.push(name) } else { missed.push(name) }
    }
    let away = match missed.len() {
        0 => String::new(),
        n => format!("{} {} connected, so couldn't be told.", missed.join(", "), if n == 1 { "isn't" } else { "aren't" }),
    };
    if told.is_empty() {
        return bad(format!("{away} It's sent over Wi-Fi: connect first."));
    }
    info!("setup: {} asked to forget the Wi-Fi", told.len());
    let msg = format!("{} {} forgotten the Wi-Fi. Plug in by USB to set up again. {away}", told.join(", "), if told.len() == 1 { "has" } else { "have" });
    Json(json!({"ok": true, "msg": msg.trim_end(), "told": told, "missed": missed})).into_response()
}

// --------------------------------------------------------------- notification sounds ---

pub(crate) async fn post_sounds(Json(v): Json<Value>) -> Response {
    match crate::sounds::act(&v).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// A sound file from the app (the raw bytes; its name in the query, for the file type), to choose a part of.
pub(crate) async fn post_sound_file(axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>, body: axum::body::Bytes) -> Response {
    let name = q.get("name").cloned().unwrap_or_default();
    match tokio::task::spawn_blocking(move || crate::sounds::open_file(body.to_vec(), &name)).await {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => bad(format!("{e:#}")),
        Err(e) => bad(e),
    }
}

/// A sound as a WAV file, to hear it in the app.
pub(crate) async fn get_sound(axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>) -> Response {
    match crate::sounds::hear(&q) {
        Ok(b) => ([(header::CONTENT_TYPE, "audio/wav"), (header::CACHE_CONTROL, "no-store")], b).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

// --------------------------------------------------------------------- voices ---

pub(crate) async fn get_voice_catalogue() -> Response {
    match crate::voices::catalogue().await {
        Ok(v) => Json(json!({"voices": v})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Start downloading a voice; progress comes as "voice" events.
pub(crate) async fn post_voice_download(Json(v): Json<Value>) -> Response {
    match start_voice(v["key"].as_str().unwrap_or("")) {
        Ok(()) => ok(),
        Err(e) => bad(format!("{e:#}")),
    }
}
pub(crate) fn start_voice(key: &str) -> Result<()> {
    let (key, what) = (key.to_string(), format!("voice:{key}"));
    if !crate::voices::key_ok(&key) {
        bail!("bad voice name");
    }
    let Some(id) = crate::downloads::begin_once(&what) else { bail!("that voice is downloading already") };
    let k = key.clone();
    let task = tokio::spawn(crate::downloads::within(id, async move { crate::voices::download(&k).await }));
    crate::downloads::stops(id, task.abort_handle());
    tokio::spawn(async move {
        let r = task.await.unwrap_or_else(|e| Err(anyhow!(if e.is_cancelled() { "stopped" } else { "it stopped unexpectedly" })));
        crate::downloads::end(id, r.as_ref().map(|_| ()).map_err(|e| format!("{e:#}")));
        match r {
            Ok(()) => {
                info!("voice {key} downloaded");
                hub().event(json!({"k": "state"}));
            }
            Err(e) => {
                warn!("voice {key}: {e:#}");
                hub().event(json!({"k": "voice", "key": key, "error": format!("{e:#}")}));
            }
        }
    });
    Ok(())
}

pub(crate) async fn get_downloads() -> Response {
    Json(crate::downloads::state()).into_response()
}
/// A button on the Downloads page.
pub(crate) async fn post_downloads(Json(v): Json<Value>) -> Response {
    match crate::downloads::act(&v) {
        Ok(s) => Json(s).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

pub(crate) async fn post_voice_remove(Json(v): Json<Value>) -> Response {
    match crate::voices::remove(v["file"].as_str().unwrap_or("")) {
        Ok(()) => {
            hub().event(json!({"k": "state"}));
            ok()
        }
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Move the voices into the voices folder and point the speech command there.
pub(crate) async fn post_voice_migrate() -> Response {
    let r = crate::voices::migrate().and_then(|(n, tts)| {
        let _saving = hub().saving();
        let mut raw = hub().raw.lock().unwrap().clone();
        if !raw["voice"].is_object() {
            raw["voice"] = json!({});
        }
        raw["voice"]["tts"] = json!(tts);
        hub().write_raw(raw)?;
        Ok(n)
    });
    match r {
        Ok(n) => {
            info!("moved {n} voice files into {}", crate::voices::dir().display());
            hub().event(json!({"k": "state"}));
            Json(json!({"ok": true, "moved": n})).into_response()
        }
        Err(e) => bad(format!("{e:#}")),
    }
}
