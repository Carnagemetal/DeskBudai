//! The app page's web server: its routes, the guard in front of them and the live events.

use super::*;

// -------------------------------------------------------------------- server ---

pub async fn serve(port: u16) {
    let app = Router::new()
        .route("/", get(page))
        .route("/app.css", get(|| async { asset("text/css; charset=utf-8", CSS) }))
        .route("/fresh.css", get(|| async { asset("text/css; charset=utf-8", FRESH) }))
        .route("/fonts/poppins-bold.woff2", get(|| async { font(include_bytes!("../web/fonts/poppins-bold.woff2")) }))
        .route("/fonts/inter-regular.woff2", get(|| async { font(include_bytes!("../web/fonts/inter-regular.woff2")) }))
        .route("/fonts/inter-semibold.woff2", get(|| async { font(include_bytes!("../web/fonts/inter-semibold.woff2")) }))
        .route("/util.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/util.js")) }))
        .route("/app.js", get(|| async { asset("text/javascript; charset=utf-8", JS) }))
        .route("/programs.js", get(|| async { asset("text/javascript; charset=utf-8", PROGRAMS_JS) }))
        .route("/calendar.js", get(|| async { asset("text/javascript; charset=utf-8", CALENDAR_JS) }))
        .route("/notes.js", get(|| async { asset("text/javascript; charset=utf-8", NOTES_JS) }))
        .route("/wizard.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/wizard.js")) }))
        .route("/api/notes", get(|| async { crate::notes::state().map_or_else(|e| bad(format!("{e:#}")), |v| Json(v).into_response()) }).post(post_notes))
        .route("/layout.js", get(|| async { asset("text/javascript; charset=utf-8", LAYOUT_JS) }))
        .route("/local.js", get(|| async { asset("text/javascript; charset=utf-8", LOCAL_JS) }))
        .route("/subtabs.js", get(|| async { asset("text/javascript; charset=utf-8", SUBTABS_JS) }))
        .route("/nfc.js", get(|| async { asset("text/javascript; charset=utf-8", NFC_JS) }))
        .route("/organiser.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/organiser.js")) }))
        .route("/overview.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/overview.js")) }))
        .route("/sound.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/sound.js")) }))
        .route("/connect.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/connect.js")) }))
        .route("/links.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/links.js")) }))
        .route("/intercom.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/intercom.js")) }))
        .route("/api/intercom", get(|| async { Json(crate::intercom::state()) }).post(post_intercom))
        .route("/api/intercom/hear", post(post_intercom_hear))
        .route("/aisetup.js", get(|| async { asset("text/javascript; charset=utf-8", AISETUP_JS) }))
        .route("/pictures.js", get(|| async { asset("text/javascript; charset=utf-8", PICTURES_JS) }))
        .route("/askall.js", get(|| async { asset("text/javascript; charset=utf-8", ASKALL_JS) }))
        .route("/keyboard.js", get(|| async { asset("text/javascript; charset=utf-8", KEYBOARD_JS) }))
        .route("/sounds.js", get(|| async { asset("text/javascript; charset=utf-8", SOUNDS_JS) }))
        .route("/platform.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/platform.js")) }))
        .route("/drag.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/drag.js")) }))
        .route("/downloads.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/downloads.js")) }))
        .route("/taskgroups.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/taskgroups.js")) }))
        .route("/routines.js", get(|| async { asset("text/javascript; charset=utf-8", ROUTINES_JS) }))
        .route("/view.js", get(|| async { asset("text/javascript; charset=utf-8", VIEW_JS) }))
        .route("/icon.svg", get(icon))
        .route("/sign-in", get(crate::login::page))
        .route("/login.js", get(crate::login::script))
        .route("/in.js", get(crate::login::first_script))
        .route("/bots.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/bots.js")) }))
        .route("/profiles.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/profiles.js")) }))
        .route("/api/login", post(crate::login::enter))
        .route("/api/login/who", get(crate::login::who))
        .route("/api/login/as", post(crate::login::enter_as))
        .route("/api/login/bot", post(crate::login::use_bot))
        .route("/api/login/add", post(crate::login::add))
        .route("/api/login/out", post(crate::profiles::post_out))
        .route("/api/companions", get(|| async { Json(crate::companions::state(&hub().cfg())) }).post(post_companions))
        .route("/chatfilms.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/chatfilms.js")) }))
        .route("/groupanim.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/groupanim.js")) }))
        .route("/animations.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/animations.js")) }))
        .route("/api/nonet", get(|| async { Json(crate::nonet::state()) }).post(post_nonet))
        .route("/nonet.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/nonet.js")) }))
        .route("/postanim.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/postanim.js")) }))
        .route("/companions.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/companions.js")) }))
        .route("/api/doors", get(|| async { Json(crate::doors::state()) }).post(post_doors))
        .route("/api/bots", get(|| async { Json(crate::bots::state()) }).post(post_bots))
        .route("/api/profiles", get(crate::profiles::get).post(crate::profiles::post))
        .route("/api/login/ask", post(crate::login::ask))
        .route("/api/login/open", post(crate::login::open))
        .route("/api/state", get(|| async { Json(hub().state()) }))
        .route("/api/events", get(events))
        .route("/api/config", post(post_config))
        .route("/api/comfy", post(|| async { axum::Json(crate::comfy::check().await) }))
        .route("/api/device", post(post_device))
        .route("/api/show", post(post_show))
        .route("/api/idle/play", post(post_idle_play))
        .route("/api/desktop", post(post_desktop))
        .route("/api/say", post(post_say))
        .route("/api/ports", get(get_ports))
        .route("/api/build", post(post_build))
        .route("/api/shortcut", post(post_shortcut))
        .route("/api/autostart", post(post_autostart))
        .route("/api/quit", post(post_quit))
        .route("/api/ai/status", get(get_ai_status))
        .route("/api/usage", get(get_usage))
        .route("/api/usage/clear", post(post_usage_clear))
        .route("/api/usage/check", post(post_usage_check))
        .route("/api/ai/key", post(post_ai_key))
        .route("/api/ai/models", post(post_ai_models))
        .route("/api/ai/signin", post(post_ai_signin))
        .route("/api/ai/hooks", post(post_ai_hooks))
        .route("/api/ai/model", post(post_ai_model))
        .route("/api/ai/test", post(post_ai_test))
        .route("/api/ai/all", post(post_ai_all))
        .route("/api/local", get(get_local).post(post_local))
        .route("/api/setup", get(get_setup))
        .route("/api/setup/forget", post(post_setup_forget))
        .route("/api/update/check", post(post_update_check))
        .route("/api/changelog", get(get_changelog))
        .route("/api/apps", get(get_apps))
        .route("/api/studio", post(post_studio))
        .route("/api/meeting", post(post_meeting))
        .route("/api/focus", post(post_focus))
        .route("/api/quiet", post(post_quiet))
        .route("/api/day/brief", get(|| async { Json(crate::day::briefs()) }).post(post_brief))
        .route("/api/backup", get(|| async { Json(crate::backup::state()) }).post(post_backup))
        .route("/api/backup/file", post(post_backup_file).layer(axum::extract::DefaultBodyLimit::max(crate::backup::MOST)))
        .route("/evenings.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/evenings.js")) }))
        .route("/search.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/search.js")) }))
        .route("/api/keyboard/works", post(crate::keyboard::post_works))
        .route("/api/taps/test", post(post_tap_test))
        .route("/api/nfc", get(get_nfc).post(post_nfc))
        .route("/api/mcp", post(crate::mcp::post))
        .route("/api/taskgroups", get(get_taskgroups).post(post_taskgroups))
        .route("/api/jobs", get(get_jobs).post(post_jobs))
        .route("/api/routines", get(get_routines).post(post_routines))
        .route("/faces.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/faces.js")) }))
        .route("/api/faces", get(get_faces).post(post_faces))
        .route("/api/mcp/on", post(post_mcp_on))
        .route("/api/mcp/set", post(post_mcp_set))
        .route("/may.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/may.js")) }))
        .route("/claudecontrol.js", get(|| async { asset("text/javascript; charset=utf-8", include_str!("../web/claudecontrol.js")) }))
        .route("/api/own-use", get(get_own_use))
        .route("/api/audio-devices", get(get_audio_devices))
        .route("/api/posture", get(get_posture))
        .route("/api/audio-test", post(post_audio_test))
        .route("/api/spotify", get(get_spotify))
        .route("/api/integrations", get(get_integrations))
        .route("/api/integrations/key", post(post_integration_key))
        .route("/api/day/places", post(post_day_places))
        .route("/api/calendar", get(get_calendar).post(post_calendar))
        .route("/api/day/calendar", post(post_day_calendar))
        .route("/api/day/remind", post(post_day_remind))
        .route("/api/party", post(post_party))
        .route("/api/history", get(async || Json(crate::history::list())).post(post_history_clear))
        .route("/api/render/pick", post(post_render_pick))
        .route("/api/discord/connect", post(post_discord_connect))
        .route("/api/discord/disconnect", post(post_discord_disconnect))
        .route("/api/discord/portal", post(post_discord_portal))
        .route("/api/ha/entities", get(get_ha_entities))
        .route("/api/integrations/test", post(post_integration_test))
        .route("/api/spotify/login", post(post_spotify_login))
        .route("/api/spotify/logout", post(post_spotify_logout))
        .route("/api/spotify/callback", get(get_spotify_callback))
        .route("/api/spotify/dashboard", post(post_spotify_dashboard))
        .route("/api/apps/front", get(get_front_app))
        .route("/api/sounds", post(post_sounds))
        .route("/api/sounds/file", post(post_sound_file).layer(axum::extract::DefaultBodyLimit::max(30 * 1024 * 1024)))
        .route("/api/sounds/hear", get(get_sound))
        .route("/api/downloads", get(get_downloads).post(post_downloads))
        .route("/api/voices/catalogue", get(get_voice_catalogue))
        .route("/api/voices/download", post(post_voice_download))
        .route("/api/voices/remove", post(post_voice_remove))
        .route("/api/voices/migrate", post(post_voice_migrate))
        .route("/api/setup/scan", post(post_setup_scan))
        .route("/api/setup/look", get(async || Json(crate::setup::look().await)))
        .route("/api/setup/status", post(post_setup_status))
        .route("/api/build/cancel", post(async || if crate::setup::cancel() { ok() } else { bad("there's no install to stop") }))
        .route("/api/setup/write", post(post_setup_write))
        .layer(middleware::from_fn(guard));
    let mut tries = 0;
    let listener = loop {
        // after a restart the old bridge may still be closing: try for a few seconds
        match tokio::net::TcpListener::bind(("127.0.0.1", port)).await {
            Ok(l) => break l,
            Err(e) if tries < 20 => {
                tries += 1;
                if tries == 1 {
                    warn!("app: port {port} busy ({e}), retrying");
                }
                time::sleep(Duration::from_millis(500)).await;
            }
            Err(e) => {
                warn!("app: can't listen on 127.0.0.1:{port}: {e} (the companion app is off)");
                return;
            }
        }
    };
    info!("companion app on http://127.0.0.1:{port}/");
    if let Err(e) = axum::serve(listener, app).await {
        warn!("app server stopped: {e}");
    }
}

/// Only requests from this PC's own app window get through.
pub(crate) async fn guard(req: Request, next: Next) -> Response {
    let port = hub().app_port;
    let h = req.headers();
    let host_ok = h.get(header::HOST).and_then(|v| v.to_str().ok()).is_some_and(|v| v == format!("127.0.0.1:{port}") || v == format!("localhost:{port}"));
    let origin_ok = h
        .get(header::ORIGIN)
        .map(|o| o.to_str().ok().is_some_and(|o| o == format!("http://127.0.0.1:{port}") || o == format!("http://localhost:{port}")))
        .unwrap_or(true);
    let site_ok = h.get("sec-fetch-site").map(|v| matches!(v.to_str(), Ok("same-origin") | Ok("none"))).unwrap_or(true);
    let changes = req.method() != Method::GET && req.method() != Method::HEAD;
    let header_ok = !changes || h.get("x-deskbot").is_some_and(|v| v == "1");
    if !(host_ok && origin_ok && header_ok && (site_ok || !changes)) {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    if let Some(r) = crate::login::check(&req) {
        return r;
    }
    next.run(req).await
}

pub(crate) async fn page() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
            (header::CONTENT_SECURITY_POLICY, "default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'self'; frame-ancestors 'none'"),
        ],
        PAGE,
    )
}

pub const ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200"><rect x="10" y="10" width="180" height="180" rx="50" fill="#4b2fd6"/><rect x="45.5" y="61" width="37" height="74" rx="18.5" fill="#fff" transform="rotate(12 64 98)"/><rect x="117.5" y="61" width="37" height="74" rx="18.5" fill="#fff" transform="rotate(8.4 136 98)"/></svg>"##;

/// One of the page's own files (never cached, so a rebuilt bridge's page is always the one used).
pub(crate) fn font(body: &'static [u8]) -> Response {
    ([(header::CONTENT_TYPE, "font/woff2"), (header::CACHE_CONTROL, "max-age=86400")], body).into_response()
}

pub(crate) fn asset(kind: &'static str, body: &'static str) -> Response {
    ([(header::CONTENT_TYPE, kind), (header::CACHE_CONTROL, "no-store")], body).into_response()
}

pub(crate) async fn icon() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "image/svg+xml")], ICON_SVG)
}

pub(crate) async fn events() -> impl IntoResponse {
    let rx = hub().events.subscribe();
    // signing out ends it
    let round = crate::login::ROUND.load(std::sync::atomic::Ordering::Relaxed);
    let stream = BroadcastStream::new(rx).take_while(move |_| crate::login::ROUND.load(std::sync::atomic::Ordering::Relaxed) == round).filter_map(|m| m.ok()).map(|m| Ok::<_, std::convert::Infallible>(Event::default().data(m)));
    Sse::new(stream).keep_alive(axum::response::sse::KeepAlive::default())
}

pub(crate) fn bad(e: impl std::fmt::Display) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))).into_response()
}

pub(crate) fn ok() -> Response {
    Json(json!({"ok": true})).into_response()
}

pub(crate) async fn post_config(Json(v): Json<Value>) -> Response {
    match hub().save(&v) {
        Ok(()) => {
            crate::history::saved(&v);
            if v.get("name").is_some() {
                let m = json!({"t": "name", "name": hub().cfg().bot_name()});
                hub().send_to(crate::bots::MAIN, m.clone());
                if crate::companions::several() { crate::companions::names_and_ais() } else { hub().send_desk(m); }
            }
            if v.get("day").is_some() {
                crate::day::poke();
                if v["day"]["face"] == true {
                    crate::day::play_sky(true);
                }
            }
            if v.get("truenas").is_some() {
                crate::truenas::poke();
            }
            if v.get("quiet").is_some() {
                crate::quiet::poke();
            }
            // (switched while it's on: the sign, the wake word and what's waiting go by it at once)
            if v.get("meeting").is_some() || v.get("focus").is_some() {
                crate::meeting::settle();
            }
            ok()
        }
        Err(e) => bad(format!("{e:#}")),
    }
}

/// The bots of this profile (bots.rs).
pub(crate) async fn post_companions(Json(v): Json<Value>) -> Response {
    match crate::companions::act(&v).await {
        Ok(s) => Json(s).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
/// No Internet: `change` the settings, or `play` one of the films (from 1).
pub(crate) async fn post_nonet(Json(v): Json<Value>) -> Response {
    match if v["play"].is_null() { crate::nonet::change(&v["change"]) } else { crate::nonet::try_out(v["play"].as_u64().unwrap_or(0)) } {
        Ok(()) => Json(crate::nonet::state()).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
pub(crate) async fn post_intercom(Json(v): Json<Value>) -> Response {
    match crate::intercom::act(&v).await {
        Ok(s) => Json(s).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
/// Hold to Speak in the Intercom tab: 16-bit sound at 16 kHz, and the words come back.
pub(crate) async fn post_intercom_hear(sound: axum::body::Bytes) -> Response {
    match crate::intercom::hear(&sound).await {
        Ok(t) => Json(json!({"text": t})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}
pub(crate) async fn post_bots(Json(v): Json<Value>) -> Response {
    match crate::bots::act(&v).await {
        Ok(s) => {
            crate::links::tell(); // a bot that was renamed, removed or blocked
            Json(s).into_response()
        }
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Devices that were turned away, Disconnect Everything, and Stop listening (doors.rs).
pub(crate) async fn post_doors(Json(v): Json<Value>) -> Response {
    match crate::doors::act(&v) {
        Ok(s) => Json(s).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Settings for the bot itself (volume, brightness, face...): passed straight on; the bot checks
/// the values, saves them and reports back.
pub(crate) async fn post_device(Json(v): Json<Value>) -> Response {
    // one bot's own; without saying which, the first one's (and the companion's)
    let one = v["bot"].as_str().is_some();
    if !set_device(&v) {
        return bad(if one { "that bot isn't connected" } else { "the bot isn't connected" });
    }
    if !one {
        crate::history::note("Settings saved: The Bot", true);
    }
    ok()
}

/// Send the bot's settings on (also for an NFC tag). False: it isn't connected.
pub(crate) fn set_device(v: &Value) -> bool {
    let mut m = serde_json::Map::new();
    m.insert("t".into(), json!("set"));
    for k in ["volume", "brightness", "theme", "eye", "screen_off", "sens", "mic"] {
        if let Some(n) = v.get(k).and_then(|x| x.as_f64()).filter(|n| n.is_finite()) {
            m.insert(k.into(), json!(n.round() as i64));
        }
    }
    for k in ["wake_word", "cues", "motion"] {
        if let Some(b) = v.get(k).and_then(|x| x.as_bool()) {
            m.insert(k.into(), json!(b));
        }
    }
    // one bot's own; without saying which, the first one's (and the companion's). The look is shared by all of them
    if let Some(id) = v["bot"].as_str() {
        return m.len() >= 2 && hub().send_to(id, Value::Object(m));
    }
    let look: serde_json::Map<_, _> = m.iter().filter(|(k, _)| matches!(k.as_str(), "t" | "theme" | "eye")).map(|(k, v)| (k.clone(), v.clone())).collect();
    let first = hub().lead_id();
    if look.len() > 1 {
        for id in crate::bots::ids().into_iter().filter(|id| Some(id) != first.as_ref()) {
            hub().send_to(&id, Value::Object(look.clone()));
        }
    }
    let m = Value::Object(m);
    let board = first.is_some_and(|id| hub().send_to(&id, m.clone()));
    for_desk(&m, board).is_some_and(|d| hub().send_desk(d)) || board
}

/// The Windows Companion: {"on": true/false} or {"toggle": true} shows or hides it; the rest are its
/// own settings, changed while it's showing.
pub(crate) async fn post_desktop(Json(v): Json<Value>) -> Response {
    let on = v["on"].as_bool().or((v["toggle"] == true).then(|| !hub().cfg().desktop.on));
    if let Some(on) = on {
        // (one of several, or all of them)
        let one = v["id"].as_str().filter(|i| crate::companions::known(i));
        return match one.map_or_else(|| hub().save(&json!({"desktop": {"on": on}})), |id| crate::companions::show(id, on)) {
            Ok(()) => ok(),
            Err(e) => bad(format!("{e:#}")),
        };
    }
    let mut m = json!({"t": "desk_set"});
    for (k, lo, hi) in [("size", 160, 720), ("volume", 0, 100), ("brightness", 10, 100), ("theme", 0, 2), ("eye", -1, 0xFF_FFFF), ("anim_chance", 0, 100), ("anim_pick", 0, 2), ("anim_news", 0, 100), ("anim_speed", 50, 200), ("move_play", 0, 8), ("show_chance", 0, 100), ("show_speed", 50, 200), ("show_pick", 0, 2), ("show_like", 0, 15), ("show_dislike", 0, 15), ("show_play", 0, 3), ("noise_strength", 0, 100), ("sens", 0, 100), ("mic_test", 1, 3)] {
        if let Some(n) = v[k].as_i64() {
            m[k] = json!(n.clamp(lo, hi));
        }
    }
    for k in ["on_top", "wake", "reset_place", "cues", "motion", "follow", "own_look", "tuck", "edge", "follow_pointer", "playful", "pop", "chat", "anim_on", "anim_sounds", "anim_repeat", "anim_skip", "anim_full", "anim_windows", "show_on", "show_start", "show_stop", "show_bot", "show_repeat", "show_skip", "show_full", "show_windows", "noise", "upright"] {
        if let Some(b) = v[k].as_bool() {
            m[k] = json!(b);
        }
    }
    crate::news::settings(&v, &mut m);
    if let Some(n) = v["mic"].as_str() {
        m["mic"] = json!(n.chars().take(200).collect::<String>());
    }
    // seeing how it shuts down and starts up again: on the bot too, if it does that
    if let Some(n) = m["show_play"].as_i64().filter(|_| hub().desk_settings()["show"]["bot"] != false) {
        if let Some(id) = hub().lead_id() {
            hub().send_to(&id, json!({"t": "show", "page": "face"}));
            hub().send_to(&id, json!({"t": "show_play", "n": n}));
        }
    }
    let Some(id) = v["id"].as_str().filter(|i| crate::companions::known(i)).map(String::from).or_else(|| hub().lead_desk()) else { return bad("show the Windows Companion first") };
    let eye = m["eye"].as_i64().map(|e| e as i32);
    let upright = m["upright"].as_bool();
    // (those that are joined hide together)
    if m["tuck"].is_boolean() {
        crate::companions::from_desk(&id, &json!({"do": "tuck", "on": m["tuck"]}));
    }
    let sent = hub().send_desk_to(&id, m);
    if sent && v["own_look"] == false {
        // back to looking like the board
        crate::companions::look_changed(&id, None, None);
        if let Some(look) = hub().board_look() {
            hub().send_desk_to(&id, look);
        }
    } else if sent && (eye.is_some() || upright.is_some()) {
        crate::companions::look_changed(&id, eye, upright);
    }
    if sent { ok() } else { bad("show the Windows Companion first") }
}

/// Show one idle animation now, on the bot and the Windows Companion.
pub(crate) async fn post_idle_play(Json(v): Json<Value>) -> Response {
    let Some(n) = v["n"].as_u64().filter(|n| *n < 32) else { return bad("which animation?") };
    // the face first, so it can be seen
    hub().send_device_json(json!({"t": "show", "page": "face"}));
    if hub().send_device_json(json!({"t": "idle_play", "n": n})) { ok() } else { bad("neither the bot nor the Windows Companion is connected") }
}

pub(crate) async fn post_show(Json(v): Json<Value>) -> Response {
    let page = v["page"].as_str().unwrap_or("face");
    let m = json!({"t": "show", "page": page});
    if v["desk"] == true {
        return if hub().send_desk(m) { ok() } else { bad("show the Windows Companion first") };
    }
    if let Some(id) = v["bot"].as_str() {
        return if hub().send_to(id, m) { ok() } else { bad("the bot isn't connected") };
    }
    // a button page by its number is the bot's; the companion may have others, and so may a bot with its own
    let cfg = hub().cfg();
    if page.starts_with('p') && crate::bots::ids().iter().any(|id| cfg.own_pages(id).is_some()) {
        let mut sent = cfg.desk_pages().is_none() && hub().send_desk(m.clone());
        for id in crate::bots::ids().iter().filter(|id| cfg.own_pages(id).is_none()) {
            sent |= hub().send_to(id, m.clone());
        }
        return if sent { ok() } else { bad("the bot isn't connected") };
    }
    let own = page.starts_with('p') && hub().cfg().desk_pages().is_some();
    if if own { hub().send_boards(&m) } else { hub().send_device_json(m) } { ok() } else { bad("the bot isn't connected") }
}

pub(crate) async fn post_say(Json(v): Json<Value>) -> Response {
    let text: String = v["text"].as_str().unwrap_or("Hello, I'm DeskBudai.").chars().take(1500).collect();
    let cfg = hub().cfg();
    if cfg.voice.tts.is_empty() {
        return bad("no speech program (tts) in the config");
    }
    // on one of them, in its own voice and out of its own speaker: how it sounds
    if let Some(id) = v["on"].as_str() {
        let (way, its) = if crate::companions::is(id) {
            let volume = hub().desk_settings_of(id)["volume"].as_u64().unwrap_or(100).min(100) as u8;
            (hub().desk_way(id), crate::desk::cfg_for(cfg, volume, id))
        } else {
            let mut c = (*crate::bots::cfg_for(id, cfg)).clone();
            c.voice.output = "bot".into();
            (hub().way_to(id), Arc::new(c))
        };
        if !crate::quiet::heard(id, "ask") {
            return bad("it's quiet hours, and answers are held too");
        }
        let Some(tx) = way else { return bad("that one isn't connected") };
        tokio::spawn(crate::speak(its, tx, text));
        return ok();
    }
    if hub().say_via(&[], &text, "ask") { ok() } else { bad("the bot isn't connected") }
}

pub(crate) async fn get_ports() -> Response {
    match Command::new(espflash()).arg("list-ports").stdin(Stdio::null()).output().await {
        Ok(o) => {
            let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            let ports: Vec<String> = text
                .lines()
                .filter_map(|l| l.split_whitespace().find(|w| w.starts_with("COM") || w.starts_with("/dev/")))
                .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '/').to_string())
                .collect();
            Json(json!({"ports": ports, "text": text})).into_response()
        }
        Err(e) => bad(format!("can't run espflash: {e}")),
    }
}

/// Start with Windows: {"mode": "off" | "background" | "window"}.
pub(crate) async fn post_autostart(Json(v): Json<Value>) -> Response {
    match set_autostart(v["mode"].as_str().unwrap_or("")).await {
        Ok(()) => Json(json!({"ok": true, "mode": autostart()})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

pub(crate) async fn post_shortcut() -> Response {
    match make_shortcut().await {
        Ok(p) => Json(json!({"ok": true, "path": p})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// The start-up and shutdown settings in what the companion says, without which one it played last.
pub(crate) fn shows_of(state: &Value) -> Option<Value> {
    let mut show = state["show"].as_object()?.clone();
    show.remove("last");
    Some(Value::Object(show))
}

pub(crate) async fn post_quit() -> Response {
    // (the companion goes in its own time)
    hub().send_desks(json!({"t": "desk_set", "quit": true}));
    info!("app: disconnect asked for: stopping the bridge");
    tokio::spawn(async {
        time::sleep(Duration::from_millis(300)).await;
        leave(0);
    });
    ok()
}
