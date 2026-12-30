//! Active sessions: Claude Code and Codex (through their hooks), and the AI apps and sites that are open.

use super::*;

// ----------------------------------------------------------- claude code ---
//
// Claude Code hooks run `deskbot-bridge.exe hook`, which hands the event JSON to the running bridge
// on 127.0.0.1:HOOK_PORT. Codex's are the same, with `hook codex`; hooks.rs adds both. The bridge keeps one line of status per session and pushes it to the device.

pub(crate) const HOOK_PORT: u16 = 8766;
/// Set for the AI programs that DeskBudai runs itself.
pub(crate) const OWN: &str = "DESKBUDAI_OWN";

pub(crate) struct Sess {
    /// "claude" (Claude Code) or "codex"
    pub(crate) from: &'static str,
    pub(crate) name: String,
    pub(crate) state: &'static str, // working | waiting | done | idle
    pub(crate) tool: String,
    pub(crate) msg: String,
    pub(crate) at: Instant,
    /// when it was asked for what it's doing now
    pub(crate) asked: Option<Instant>,
}

pub(crate) struct Code {
    pub(crate) sessions: std::sync::Mutex<std::collections::HashMap<String, Sess>>,
    /// AI chats open in a desktop app or a browser: (platform, where, chat title)
    pub(crate) apps: std::sync::Mutex<Vec<(String, String, String)>>,
    pub(crate) tx: tokio::sync::watch::Sender<Value>,
}

impl Code {
    pub(crate) fn new() -> Self {
        let (tx, _) = tokio::sync::watch::channel(json!({"t": "cc", "sessions": []}));
        Self { sessions: Default::default(), apps: Default::default(), tx }
    }

    pub(crate) fn apply(&self, ev: &Value) {
        let Some(sid) = ev["session_id"].as_str() else { return };
        let event = ev["hook_event_name"].as_str().unwrap_or("");
        let cwd = ev["cwd"].as_str().unwrap_or("");
        let name = cwd.rsplit(['/', '\\']).find(|p| !p.is_empty()).unwrap_or("session").to_string();
        let short = |s: &str| s.chars().take(60).collect::<String>();
        let from = hooks::tool(ev["from"].as_str());
        hooks::heard(from);
        permit::moved_on(sid, event, ev["tool_name"].as_str().unwrap_or(""));
        {
            let mut map = self.sessions.lock().unwrap();
            if event == "SessionEnd" {
                map.remove(sid);
            } else {
                let e = map.entry(sid.to_string()).or_insert_with(|| Sess {
                    from,
                    name: name.clone(),
                    state: "idle",
                    tool: String::new(),
                    msg: String::new(),
                    at: Instant::now(),
                    asked: None,
                });
                if !name.is_empty() {
                    e.name = name;
                }
                let before = (e.state, e.tool.clone(), e.msg.clone());
                match event {
                    "SessionStart" => {
                        e.state = "idle";
                        e.tool.clear();
                        e.msg.clear();
                    }
                    "UserPromptSubmit" => {
                        e.state = "working";
                        e.asked = Some(Instant::now());
                        e.tool.clear();
                        e.msg.clear();
                    }
                    "PreToolUse" => {
                        e.state = "working";
                        e.tool = short(ev["tool_name"].as_str().unwrap_or(""));
                        e.msg.clear();
                    }
                    "PostToolUse" | "PostToolUseFailure" => {
                        if e.state == "waiting" {
                            e.state = "working"; // the permission was answered
                            e.msg.clear();
                        }
                    }
                    "PermissionRequest" => {
                        e.state = "waiting";
                        e.msg = short(&format!("Allow {}?", ev["tool_name"].as_str().unwrap_or("a tool")));
                    }
                    // only a working session can start waiting; "waiting for your input" after a finished
                    // turn is already shown as done
                    "Notification" if e.state == "working" => {
                        e.state = "waiting";
                        e.msg = short(ev["message"].as_str().unwrap_or("Needs you"));
                    }
                    "Stop" | "StopFailure" | "Interrupt" => {
                        if let Some(t) = e.asked.take().filter(|_| event == "Stop") {
                            crate::party::ai(t.elapsed());
                        }
                        e.state = "done";
                        e.tool.clear();
                        e.msg.clear();
                    }
                    _ => return,
                }
                if before != (e.state, e.tool.clone(), e.msg.clone()) {
                    e.at = Instant::now();
                }
            }
        }
        self.publish();
    }

    pub(crate) fn publish(&self) {
        let platform = app::hub().cfg().ai.platform.clone();
        let mut map = self.sessions.lock().unwrap();
        // forget sessions nobody has touched for an hour (closed terminals send no SessionEnd)
        map.retain(|_, s| s.at.elapsed() < Duration::from_secs(3600));
        let mut list: Vec<&Sess> = map.values().collect();
        let rank = |s: &str| match s {
            "waiting" => 0,
            "working" => 1,
            "done" => 2,
            _ => 3,
        };
        list.sort_by_key(|s| (rank(s.state), s.at.elapsed()));
        let mut v: Vec<Value> = list
            .iter()
            .take(4)
            .map(|s| json!({"name": if hooks::platform(s.from) == platform { s.name.clone() } else { format!("{}: {}", hooks::name(s.from), s.name) }, "state": s.state, "tool": s.tool, "msg": s.msg, "age": s.at.elapsed().as_secs()}))
            .collect();
        drop(map);
        // then the platform in use's chats open in its desktop app or a browser, in the rows left over
        for (p, place, title) in self.apps.lock().unwrap().iter() {
            if v.len() >= 4 {
                break;
            }
            if *p == platform {
                v.push(json!({"name": title, "state": "idle", "tool": "", "msg": place, "age": 0}));
            }
        }
        self.tx.send_replace(json!({"t": "cc", "sessions": v, "ai": ai::display_name(&platform)}));
    }
}

// -------------------------------------------- Claude app and claude.ai ---
//
// Claude chats outside Claude Code send no hooks, so the bridge looks at window titles instead: the
// Claude desktop app's window, and browser windows whose title says Claude (claude.ai). Only each
// program's main window is seen, and in a browser only the tab on show in it.

/// From one "process|window title" line: the platform, the place and chat title of an AI chat
/// (Claude, ChatGPT, Codex or Grok), if it is one.
pub(crate) fn ai_window(line: &str) -> Option<(String, String, String)> {
    let (proc_name, title) = line.split_once('|')?;
    let proc_name = proc_name.trim().to_lowercase();
    // Edge puts an invisible zero-width space in its name, and adds "and 3 more pages" for tab groups
    let title: String = title.trim().chars().filter(|c| *c != '\u{200b}').collect();
    if title.is_empty() {
        return None;
    }
    let parts: Vec<&str> = title
        .split(" - ")
        .flat_map(|p| p.split(" \u{2014} "))
        .flat_map(|p| p.split(" | "))
        .map(str::trim)
        .collect();
    let is = |p: &str, name: &str| p.split(" and ").next().unwrap_or(p).trim().eq_ignore_ascii_case(name);
    // the chat title is whatever comes before the app's own name
    let chat_before = |name: &str, empty: &str| {
        let at = parts.iter().position(|p| is(p, name)).unwrap_or(parts.len());
        let c = parts[..at].join(" - ");
        if c.is_empty() { empty.to_string() } else { c }
    };
    // desktop apps, by process name
    let apps: [(&str, &str, &str, &str); 5] =
        [("gemini", "gemini", "Gemini app", "Gemini"), ("claude", "claude", "Claude app", "Claude"), ("chatgpt", "chatgpt", "ChatGPT app", "ChatGPT"), ("codex", "chatgpt", "Codex app", "Codex"), ("grok", "grok", "Grok app", "Grok")];
    for (procn, platform, place, name) in apps {
        if proc_name == procn {
            return Some((platform.into(), place.into(), chat_before(name, "Open")));
        }
    }
    const BROWSERS: [&str; 8] = ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen"];
    if !BROWSERS.contains(&proc_name.as_str()) {
        return None;
    }
    // browser tabs: the site's name is one of the title's parts
    let sites: [(&str, &str, &str); 6] = [("Google Gemini", "gemini", "gemini.google.com"), ("Gemini", "gemini", "gemini.google.com"), ("Claude", "claude", "claude.ai"), ("ChatGPT", "chatgpt", "chatgpt.com"), ("Codex", "chatgpt", "Codex web"), ("Grok", "grok", "grok.com")];
    for (name, platform, place) in sites {
        if parts.iter().any(|p| is(p, name)) {
            return Some((platform.into(), place.into(), chat_before(name, "New chat")));
        }
    }
    None
}

/// Every few seconds, list the AI chats open on this PC (Windows only).
pub(crate) async fn app_watcher(code: Arc<Code>) {
    if !cfg!(windows) {
        return;
    }
    let mut last: Vec<(String, String, String)> = Vec::new();
    loop {
        // asked of Windows directly: starting PowerShell for this every few seconds was most of what the app cost
        let mut found: Vec<(String, String, String)> = crate::apps::windows_open().iter().filter_map(|l| ai_window(l)).collect();
        found.sort();
        found.dedup();
        if found != last {
            last = found.clone();
            *code.apps.lock().unwrap() = found;
            code.publish();
        }
        time::sleep(Duration::from_secs(4)).await;
    }
}

/// Listen for hook events from `deskbot-bridge hook` on this PC only.
pub(crate) async fn hook_listener(code: Arc<Code>) {
    let listener = match TcpListener::bind(("127.0.0.1", HOOK_PORT)).await {
        Ok(l) => l,
        Err(e) => {
            warn!("Claude Code status off: can't listen on 127.0.0.1:{HOOK_PORT}: {e}");
            return;
        }
    };
    info!("Claude Code hooks: listening on 127.0.0.1:{HOOK_PORT}");
    loop {
        let Ok((mut s, _)) = listener.accept().await else { continue };
        let code = code.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};
            let (r, mut w) = s.split();
            let mut r = tokio::io::BufReader::new(r.take(256 * 1024));
            let mut buf = Vec::new();
            // one line; a question's hook stays on for the answer
            let read = time::timeout(Duration::from_secs(2), r.read_until(b'\n', &mut buf)).await;
            if let (Ok(Ok(_)), Ok(v)) = (read, serde_json::from_slice::<Value>(&buf)) {
                if let Some(token) = v["job"].as_str() {
                    // a coding job's next step: only a yes is a yes
                    let a = crate::codejobs::may(token, &v).map_or_else(|e| format!("no {e:#}"), |glob| glob.map_or("yes".into(), |g| format!("yes {g}")));
                    let _ = w.write_all(a.as_bytes()).await;
                } else if let Some(rl) = v.get("usage") {
                    // from `deskbot-bridge statusline`
                    for window in ["five_hour", "seven_day"] {
                        if let Some(p) = rl[window]["used_percentage"].as_f64() {
                            usage_from("claude", window, p, rl[window]["resets_at"].as_i64().unwrap_or(0));
                        }
                    }
                } else {
                    code.apply(&v);
                    if let (Some(text), Some(sid), Some(tool)) = (v["ask"].as_str(), v["session_id"].as_str(), v["tool_name"].as_str()) {
                        let name = v["cwd"].as_str().unwrap_or("").rsplit(['/', '\\']).find(|p| !p.is_empty()).unwrap_or("").to_string();
                        let answer = tokio::select! {
                            a = time::timeout(permit::WAIT, permit::ask(hooks::tool(v["from"].as_str()), &name, sid, tool, text)) => a.ok().flatten(),
                            // Claude Code stopped the hook: it was answered on the PC
                            _ = r.read_u8() => None,
                        };
                        if let Some(yes) = answer {
                            let _ = w.write_all(if yes { b"allow" } else { b"deny" }).await;
                        }
                    }
                }
            }
        });
    }
}

/// `deskbot-bridge hook`: run by Claude Code (and `hook codex` by Codex) for each hook event. Passes the event to the running
/// bridge and always exits 0, so it can never block Claude Code. It's quick, except that a permission question waits a
/// while for a tap on the bot; with no tap it says nothing, and Claude Code's own question decides.
pub(crate) fn run_hook(from: Option<&str>) -> ! {
    use std::io::{Read, Write};
    // a question asked through DeskBudai isn't one of your own sessions
    if std::env::var_os(OWN).is_some() {
        std::process::exit(0);
    }
    let mut input = Vec::new();
    let _ = std::io::stdin().take(1024 * 1024).read_to_end(&mut input);
    if let Ok(v) = serde_json::from_slice::<Value>(&input) {
        // pass on only what the status needs (no prompts or transcripts, and what a tool was given only for a question)
        let ask = if v["hook_event_name"] == "PermissionRequest" { permit::question(v["tool_name"].as_str().unwrap_or(""), &v["tool_input"]) } else { None };
        let small = json!({
            "session_id": v["session_id"], "hook_event_name": v["hook_event_name"], "cwd": v["cwd"],
            "tool_name": v["tool_name"], "message": v["message"], "ask": ask, "from": hooks::tool(from),
        });
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], HOOK_PORT));
        if let Ok(mut s) = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(300)) {
            let _ = s.set_write_timeout(Some(std::time::Duration::from_millis(500)));
            let sent = s.write_all(format!("{small}\n").as_bytes()).is_ok();
            if sent && ask.is_some() {
                let _ = s.set_read_timeout(Some(permit::WAIT + Duration::from_secs(5)));
                let mut a = String::new();
                let _ = s.take(16).read_to_string(&mut a);
                if a == "allow" || a == "deny" {
                    println!("{}", json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": a}}}));
                }
            }
        }
    }
    std::process::exit(0)
}

/// `deskbot-bridge jobhook`: Claude Code runs it before each step of a coding job, and goes no further unless the bridge says
/// yes. Whatever goes wrong is a no: 2 is the only way out that Claude Code takes for one.
pub(crate) fn run_job_hook() -> ! {
    use std::io::{Read, Write};
    let ask = || -> Result<String> {
        let token = std::env::var(crate::codejobs::TOKEN)?;
        let mut input = Vec::new();
        std::io::stdin().take(16 * 1024 * 1024).read_to_end(&mut input)?;
        let v: Value = serde_json::from_slice(&input)?;
        // (where it wants to go, not what it wants to write there: that's looked at when the change is asked about)
        let i = &v["tool_input"];
        let small = json!({"job": token, "tool": v["tool_name"], "id": v["tool_use_id"], "agent": v["agent_id"], "input": {"file_path": i["file_path"], "path": i["path"], "glob": i["glob"], "pattern": if v["tool_name"] == "Glob" { &i["pattern"] } else { &Value::Null }}});
        let mut s = std::net::TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], HOOK_PORT)), Duration::from_secs(3))?;
        s.set_write_timeout(Some(Duration::from_secs(3)))?;
        s.set_read_timeout(Some(Duration::from_secs(8)))?;
        s.write_all(format!("{small}\n").as_bytes())?;
        let mut a = String::new();
        s.take(64 * 1024).read_to_string(&mut a)?;
        // a search goes on without the names that are left alone: Claude Code takes the changed step from what's printed here
        if v["tool_name"] == "Grep" {
            let Some(glob) = a.strip_prefix("yes ").filter(|g| !g.is_empty() && i.is_object()) else { return Ok(if a == "yes" { "no it wasn\u{2019}t said what to leave out".into() } else { a }) };
            let mut input = i.clone();
            input["glob"] = glob.into();
            println!("{}", json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "updatedInput": input}}));
            return Ok("yes".into());
        }
        Ok(a)
    };
    match ask() {
        Ok(a) if a == "yes" => std::process::exit(0),
        Ok(a) => eprintln!("DeskBudai refused this: {}", a.strip_prefix("no ").unwrap_or("it gave no answer")),
        Err(_) => eprintln!("DeskBudai refused this: its check couldn't be made"),
    }
    std::process::exit(2)
}
