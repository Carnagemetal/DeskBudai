//! The app page's AI routes.

use super::*;

// ---------------------------------------------------------------------- AI ---

/// The AI settings as the app sees them (no keys).
#[derive(serde::Serialize)]
pub(crate) struct AiView {
    pub(crate) platform: String,
    pub(crate) claude: crate::PlatCfg,
    pub(crate) chatgpt: crate::PlatCfg,
    pub(crate) gemini: crate::PlatCfg,
    pub(crate) grok: crate::PlatCfg,
}
impl From<&crate::AiCfg> for AiView {
    fn from(a: &crate::AiCfg) -> Self {
        Self { platform: a.platform.clone(), claude: a.claude.clone(), chatgpt: a.chatgpt.clone(), gemini: a.gemini.clone(), grok: a.grok.clone() }
    }
}

pub(crate) fn ai_state(cfg: &Config, hub: &Hub) -> Value {
    let mut v = serde_json::to_value(AiView::from(&cfg.ai)).unwrap_or(Value::Null);
    v["keep_ready"] = json!(cfg.ai.keep_ready);
    let l = &cfg.ai.local;
    v["local"] = json!({"on": l.on, "who": l.who, "join": l.join, "model": l.model, "ready": crate::ollama::ready(cfg)});
    let mut info = serde_json::Map::new();
    for (p, name) in crate::ai::PLATFORMS {
        let mut efforts = serde_json::Map::new();
        for w in crate::ai::ways(p) {
            efforts.insert(w.to_string(), json!(crate::ai::efforts(p, w)));
        }
        let key_id = crate::ai::key_name(p);
        info.insert(
            p.into(),
            json!({"name": name, "ways": crate::ai::ways(p), "efforts": efforts, "key": hub.key_hint(key_id),
                   "tested": crate::usage::tested(p, &crate::ai::via(cfg, p)),
                   "env_key": p == "claude" && std::env::var("ANTHROPIC_API_KEY").is_ok()}),
        );
    }
    v["info"] = Value::Object(info);
    v
}

/// Whether each platform's command is installed and signed in (this runs the tools, so it is asked
/// for separately and not with every state refresh).
pub(crate) async fn get_ai_status() -> Response {
    Json(crate::askall::check().await).into_response()
}

/// Try It, under Ask All AIs: one question to all of them, outside the bot's conversation. How it's going comes as events.
pub(crate) async fn post_ai_all(Json(v): Json<Value>) -> Response {
    let q: String = v["text"].as_str().unwrap_or("").trim().chars().take(1000).collect();
    if q.is_empty() {
        return bad("type a question first");
    }
    let cfg = hub().cfg();
    let list = crate::askall::included(&cfg);
    if !cfg.ask.on || list.len() < 2 {
        return bad("switch Ask All AIs on, with two or more connected AIs");
    }
    let tell = |m: Value| hub().event(json!({"k": "all", "m": m}));
    match crate::ollama::let_go(crate::askall::run(&cfg, &crate::ai::Ai::new(), &q, &list, ("", ""), true, &tell, &|_| {})).await {
        Ok(r) => Json(json!({"ok": true, "all": r.all})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// The Local AI page, and what's pressed on it (see ollama.rs).
pub(crate) async fn get_local() -> Response {
    Json(crate::ollama::state(true).await).into_response()
}
pub(crate) async fn post_local(Json(v): Json<Value>) -> Response {
    match crate::ollama::page(&v).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// The Usage page: each platform's figures, how it is connected, and which one is in use.
pub(crate) async fn get_usage() -> Response {
    let cfg = hub().cfg();
    let mut r = crate::usage::report();
    r["selected"] = json!(cfg.ai.platform);
    r["live"] = json!({"on": cfg.usage.live, "every_min": cfg.usage.every_min});
    r["gemini"]["day"]["limit"] = json!(cfg.usage.gemini_daily);
    if r[crate::usage::LOCAL].is_object() {
        r[crate::usage::LOCAL]["name"] = json!("Local AI (Ollama)");
        r[crate::usage::LOCAL]["via"] = json!("local");
        r[crate::usage::LOCAL]["ready"] = json!(true);
    }
    for p in crate::usage::PLATFORMS {
        let pc = cfg.ai.get(p);
        let via = crate::ai::via(&cfg, p);
        let ready = crate::ai::set_up(&cfg, p);
        r[p]["via"] = json!(via);
        r[p]["ready"] = json!(ready);
        r[p]["name"] = json!(crate::ai::display_name(p));
        r[p]["model"] = json!(pc.model);
        r[p]["plan"] = json!(if via == "api" { String::new() } else { crate::plan_name(&cfg, p) });
        r[p]["plan_set"] = json!(cfg.usage.plans.get(p).cloned().unwrap_or_else(|| "auto".into()));
    }
    Json(r).into_response()
}

/// "Check now" on the Usage page: ask the plan a tiny question for fresh limits.
pub(crate) async fn post_usage_check(Json(v): Json<Value>) -> Response {
    let p = v["platform"].as_str().unwrap_or("");
    if !crate::usage::PLATFORMS.contains(&p) {
        return bad("unknown platform");
    }
    match crate::ai::Ai::new().probe(p).await {
        Ok(()) => ok(),
        Err(e) => bad(format!("{e:#}")),
    }
}

pub(crate) async fn post_usage_clear(Json(v): Json<Value>) -> Response {
    let p = v["platform"].as_str().unwrap_or("");
    if !crate::usage::known(p) {
        return bad("unknown platform");
    }
    crate::usage::clear(p);
    ok()
}

pub(crate) async fn post_ai_key(Json(v): Json<Value>) -> Response {
    let platform = v["platform"].as_str().unwrap_or("");
    if !crate::ai::PLATFORMS.iter().any(|(k, _)| *k == platform) {
        return bad("unknown platform");
    }
    let key = v["key"].as_str().unwrap_or("").trim().to_string();
    if key.len() > 400 || key.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return bad("that doesn't look like an API key");
    }
    // another company's key, by how it starts: nothing is kept or sent anywhere unless they say so
    if let Some(p) = crate::ai::key_of(&key).filter(|p| *p != platform && v["anyway"] != true) {
        let (is, not) = (crate::ai::display_name(p), crate::ai::display_name(platform));
        return (StatusCode::BAD_REQUEST, Json(json!({"error": format!("This looks like a {is} key, not a {not} one. Nothing has been saved."), "looks": p}))).into_response();
    }
    match hub().set_key(crate::ai::key_name(platform), &key) {
        Ok(()) => {
            crate::usage::set_tested(platform, None);
            info!("app: {} API key {}", crate::ai::display_name(platform), if key.is_empty() { "removed" } else { "saved" });
            crate::askall::tell_desk();
            crate::history::note(format!("{} key {}", crate::ai::display_name(platform), if key.is_empty() { "removed" } else { "saved" }), true);
            hub().event(json!({"k": "state"}));
            if key.is_empty() {
                return ok();
            }
            // it can't answer without a model. The key is saved, whatever comes of this
            match crate::ai::choose_model(platform).await {
                Ok(m) => Json(json!({"ok": true, "model": m})).into_response(),
                Err(e) => Json(json!({"ok": true, "model": "", "why": format!("{e:#}")})).into_response(),
            }
        }
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Its key is saved but it has no model: choose one to start with.
pub(crate) async fn post_ai_model(Json(v): Json<Value>) -> Response {
    let platform = v["platform"].as_str().unwrap_or("");
    if !crate::ai::PLATFORMS.iter().any(|(k, _)| *k == platform) {
        return bad("unknown platform");
    }
    match crate::ai::choose_model(platform).await {
        Ok(m) => Json(json!({"ok": true, "model": m})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

pub(crate) async fn post_ai_models(Json(v): Json<Value>) -> Response {
    let platform = v["platform"].as_str().unwrap_or("claude");
    let via = v["via"].as_str().unwrap_or("cli");
    if platform == "claude" && via == "cli" {
        return Json(json!(crate::models::claude(v["again"] == true).await)).into_response();
    }
    match crate::ai::Ai::new().models(platform, via).await {
        Ok(m) => Json(json!({"models": m})).into_response(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Add DeskBudai to Claude Code's or Codex's own hooks, or take it out again.
pub(crate) async fn post_ai_hooks(Json(v): Json<Value>) -> Response {
    match crate::hooks::set(v["tool"].as_str().unwrap_or(""), v["on"].as_bool().unwrap_or(true), v["mend"] == true) {
        Ok(()) => {
            hub().event(json!({"k": "state"}));
            ok()
        }
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Claude Control's buttons: into Claude Code or the Claude app, out again, and a test.
pub(crate) async fn post_mcp_set(Json(v): Json<Value>) -> Response {
    let r = crate::mcp_add::press(v["op"].as_str().unwrap_or(""), v["who"].as_str().unwrap_or("")).await;
    hub().event(json!({"k": "state"}));
    r.map_or_else(|e| bad(format!("{e:#}")), |v| Json(v).into_response())
}

/// Claude's own way to the bot, on or off.
pub(crate) async fn post_mcp_on(Json(v): Json<Value>) -> Response {
    match crate::mcp::set(v["on"] == true) {
        Ok(()) => {
            hub().event(json!({"k": "state"}));
            ok()
        }
        Err(e) => bad(format!("{e:#}")),
    }
}

pub(crate) async fn post_ai_signin(Json(v): Json<Value>) -> Response {
    match crate::ai::sign_in(v["platform"].as_str().unwrap_or("claude")) {
        Ok(()) => ok(),
        Err(e) => bad(format!("{e:#}")),
    }
}

/// Ask an AI (the one in use, if it isn't said which) a tiny question, outside the bot's conversation.
pub(crate) async fn post_ai_test(Json(v): Json<Value>) -> Response {
    let usual = hub().cfg().ai.platform.clone();
    let platform = v["platform"].as_str().unwrap_or(&usual);
    if !crate::ai::PLATFORMS.iter().any(|(k, _)| *k == platform) {
        return bad("unknown platform");
    }
    let r = crate::ai::test(platform).await;
    hub().event(json!({"k": "state"})); // (the cards say when it was last tested)
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => {
            let (title, what) = crate::ai::trouble(platform, &crate::ai::via(&hub().cfg(), platform), &format!("{e:#}"));
            (StatusCode::BAD_REQUEST, Json(json!({"error": format!("{e:#}"), "title": title, "what": what}))).into_response()
        }
    }
}
