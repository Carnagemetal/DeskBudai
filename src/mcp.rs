//! Claude's own way to the bot: an MCP server (show a message, pull a face, say something, "I've finished").
//!
//! The Claude app and Claude Code start `deskbot-bridge mcp <DeskBudai folder>` and talk to it on its standard input
//! and output; it passes each tool call to the running bridge on this PC (`POST /api/mcp`). Nothing new listens and
//! nothing is reachable from the network. It's off until you switch it on under Integrations, which makes a key in
//! `deskbot_mcp.json` (encrypted for your Windows account). Each call is signed with that key, so the key itself is never
//! sent, and it works only while the profile that switched it on is signed in. Claude can't read anything back from the
//! bot, press anything or change anything: the four tools only show and say.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use axum::{
    Json,
    body::Bytes,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};

use crate::login::{hash, random_hex, same};
use crate::{app, bots, extras, meeting, profiles};

const FILE: &str = "deskbot_mcp.json";
const SIGNED: &str = "x-deskbot-mcp";
const LONGEST: usize = 300;
/// Calls a minute, so a task stuck in a loop can't fill the screen or talk all day.
const A_MINUTE: usize = 20;
const MOODS: [&str; 11] = ["happy", "love", "laugh", "wow", "wink", "curious", "sleepy", "sad", "dizzy", "angry", "yawn"];
/// The protocol versions this has been written against, newest last.
const VERSIONS: [&str; 4] = ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"];

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    key: String,
    /// the profile that switched it on
    who: String,
}

fn saved(folder: &Path) -> Saved {
    crate::seal::load(&folder.join(FILE)).unwrap_or_default()
}

fn minute() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 60).unwrap_or(0)
}

fn sign(key: &str, minute: u64, body: &[u8]) -> String {
    hash(&["deskbot mcp", key, &minute.to_string(), &String::from_utf8_lossy(body)])
}

// ------------------------------------------------------------ the bridge's side ---

/// Used since the bridge started.
static SEEN: AtomicBool = AtomicBool::new(false);
static LATELY: Mutex<VecDeque<Instant>> = Mutex::new(VecDeque::new());

/// The folder the bridge's files are in, in full.
fn home() -> PathBuf {
    let here = std::env::current_dir().unwrap_or_default();
    let root = profiles::root();
    if root.as_os_str().is_empty() { here } else { here.join(root) }
}

/// Switch it on for the profile in use, or off (which throws the key away).
pub fn set(on: bool) -> Result<()> {
    let path = home().join(FILE);
    if !on {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e).context("switching it off"),
            _ => Ok(()),
        };
    }
    let who = profiles::active();
    let old = saved(&home());
    if old.key.len() == 64 && old.who == who {
        return Ok(());
    }
    crate::seal::write(&path, &Saved { key: random_hex(), who })
}

/// This program and its folder, as Claude is told them.
pub fn at() -> (String, String) {
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").to_string()).unwrap_or_default();
    (exe, home().to_string_lossy().into_owned())
}
pub fn is_on() -> bool {
    let s = saved(&home());
    s.key.len() == 64 && s.who == profiles::active()
}
/// For the Claude Control page: whether it's on, and what to give Claude (there's no secret in either).
pub fn state() -> Value {
    let (exe, folder) = at();
    let on = is_on();
    let desktop = json!({"mcpServers": {"deskbudai": {"command": exe, "args": ["mcp", folder]}}});
    json!({
        "on": on,
        "seen": on && SEEN.load(Relaxed),
        "in": crate::mcp_add::state(&(exe.clone(), folder.clone())),
        "claude_code": format!("claude mcp add --scope user deskbudai -- \"{exe}\" mcp \"{folder}\""),
        "claude_app": serde_json::to_string_pretty(&desktop).unwrap_or_default(),
    })
}

fn refuse(why: &str) -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": why}))).into_response()
}

/// The signature is one made with this key, this minute or the one before.
fn signed(headers: &HeaderMap, body: &[u8], key: &str, now: u64) -> bool {
    let Some(got) = headers.get(SIGNED).and_then(|v| v.to_str().ok()) else { return false };
    key.len() == 64 && (same(got, &sign(key, now, body)) || same(got, &sign(key, now.saturating_sub(1), body)))
}

fn too_many(at: &mut VecDeque<Instant>, now: Instant) -> bool {
    while at.front().is_some_and(|t| now.duration_since(*t) >= Duration::from_secs(60)) {
        at.pop_front();
    }
    if at.len() >= A_MINUTE {
        return true;
    }
    at.push_back(now);
    false
}

/// `POST /api/mcp`: one tool call, from the `mcp` program.
pub async fn post(headers: HeaderMap, body: Bytes) -> Response {
    let s = saved(&home());
    if body.len() > 8 * 1024 || !signed(&headers, &body, &s.key, minute()) {
        return refuse("DeskBudai didn't accept that: check it's switched on under AI and Usage, Claude Control");
    }
    if profiles::signed_in().as_deref() != Some(s.who.as_str()) {
        return refuse("the person who switched this on isn't signed in to DeskBudai");
    }
    if too_many(&mut LATELY.lock().unwrap_or_else(|e| e.into_inner()), Instant::now()) {
        return refuse("that's too many in a minute: wait a little");
    }
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    SEEN.store(true, Relaxed);
    crate::mcp_add::used(v["from"].as_str().unwrap_or(""));
    let tool = v["tool"].as_str().unwrap_or("");
    // (which tool, never what was said)
    tracing::info!("Claude used the bot: {}", TOOL_NAMES.iter().find(|t| **t == tool).unwrap_or(&"something unknown"));
    match call(tool, &v["args"]) {
        Ok(t) => Json(json!({"text": t})).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))).into_response(),
    }
}

/// Words fit for a small screen: no control characters, not too long.
fn words(v: &Value) -> Result<String> {
    let t: String = v.as_str().unwrap_or("").chars().filter(|c| *c == '\n' || !c.is_control()).collect();
    let t = t.trim();
    if t.is_empty() {
        return Err(anyhow!("there are no words to show"));
    }
    Ok(if t.chars().count() > LONGEST { t.chars().take(LONGEST - 1).chain(['…']).collect() } else { t.to_string() })
}

/// The bots meant: all (empty), or the one with that room or nickname.
fn meant(v: &Value) -> Result<Vec<String>> {
    let Some(want) = v.as_str().map(str::trim).filter(|w| !w.is_empty()) else { return Ok(vec![]) };
    let cfg = app::hub().cfg();
    let found: Vec<String> = bots::all()
        .into_iter()
        .filter(|b| !b.blocked && (b.room.eq_ignore_ascii_case(want) || bots::name_of(&b.id, &cfg).eq_ignore_ascii_case(want)))
        .map(|b| b.id)
        .collect();
    if found.is_empty() { Err(anyhow!("there's no bot with that room or nickname")) } else { Ok(found) }
}

/// Something on the screen. A "note" rather than a "reply": it never starts the bot listening.
fn show(on: &[String], text: &str) {
    let long = text.contains('\n') || text.chars().count() > 60;
    extras::to(on, json!({"t": if long { "note" } else { "toast" }, "text": text}));
}

fn face(on: &[String], mood: &str) {
    if let Some(m) = crate::aicontrol::mood(mood) {
        extras::to(on, json!({"t": "mood", "mood": m, "ms": 4000}));
    }
}

fn call(tool: &str, args: &Value) -> Result<String> {
    let on = meant(&args["bot"])?;
    let hub = app::hub();
    if !hub.bot_connected() && !hub.desk_here() {
        return Err(anyhow!("no bot or Companion is connected"));
    }
    let held = "Kept back: a meeting or focus session is on. It shows when that's over.";
    // (nothing heard while you're recording, either)
    let silent = meeting::hushed() || crate::studio::on();
    let speak = |text: &str| if silent { false } else { hub.say_on(&on, text) };
    Ok(match tool {
        "show_message" => {
            let t = words(&args["text"])?;
            if meeting::hold_claude(&on, &t) {
                return Ok(held.into());
            }
            show(&on, &t);
            "Shown.".into()
        }
        "show_face" => {
            let m = args["mood"].as_str().unwrap_or("");
            if !MOODS.contains(&m) {
                return Err(anyhow!("mood is one of: {}", MOODS.join(", ")));
            }
            if meeting::hushed() {
                return Ok("Not shown: a meeting or focus session is on.".into());
            }
            face(&on, m);
            "Done.".into()
        }
        "say" => {
            let t = words(&args["text"])?;
            if meeting::hold_claude(&on, &t) {
                return Ok(held.into());
            }
            if !speak(&t) {
                show(&on, &t);
                return Ok("Shown, not spoken: there's no voice or speaker to use just now.".into());
            }
            "Saying it.".into()
        }
        "task_finished" => {
            let worked = args["ok"].as_bool().unwrap_or(true);
            let t = words(&args["summary"])?;
            let line = format!("{}: {t}", if worked { "Claude has finished" } else { "Claude hit a problem" });
            if meeting::hold_claude(&on, &line) {
                return Ok(held.into());
            }
            show(&on, &line);
            face(&on, if worked { "happy" } else { "sad" });
            if !silent {
                extras::to(&on, json!({"t": "beep", "kind": if worked { "done" } else { "error" }}));
            }
            if args["speak"].as_bool().unwrap_or(false) && !speak(&line) {
                return Ok("Shown, not spoken: there's no voice or speaker to use just now.".into());
            }
            "Told them.".into()
        }
        _ => return Err(anyhow!("there's no such tool")),
    })
}

// ----------------------------------------------- the program Claude runs ---

const TOOL_NAMES: [&str; 4] = ["show_message", "show_face", "say", "task_finished"];

fn tools() -> Value {
    let bot = json!({"type": "string", "description": "Room or nickname of one bot. Leave out for all of them."});
    let text = |d: &str| json!({"type": "string", "maxLength": LONGEST, "description": d});
    let tool = |name: &str, title: &str, description: &str, props: Value, need: &str| {
        json!({"name": name, "title": title, "description": description, "inputSchema": {"type": "object", "properties": props, "required": [need], "additionalProperties": false}})
    };
    json!([
        tool("show_message", "Show a Message", "Show a short message on the user's desk bot screen.", json!({"text": text("What to show."), "bot": bot}), "text"),
        tool("show_face", "Pull a Face", "Make the desk bot's face react for a few seconds.", json!({"mood": {"type": "string", "enum": MOODS}, "bot": bot}), "mood"),
        tool("say", "Say Something", "Speak a sentence or two aloud through the desk bot.", json!({"text": text("What to say."), "bot": bot}), "text"),
        tool(
            "task_finished",
            "Say a Task Is Done",
            "Tell the user a long task has finished (or failed): a message, a face and a sound, and spoken too if asked.",
            json!({"summary": text("One short line on what was done."), "ok": {"type": "boolean", "description": "False if it failed."}, "speak": {"type": "boolean", "description": "Also say it aloud."}, "bot": bot}),
            "summary",
        ),
    ])
}

/// What to answer a line with, short of running a tool.
enum Next {
    Nothing,
    Say(Value),
    Call { id: Value, tool: String, args: Value },
}

fn answer(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}
fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn read(line: &str) -> Next {
    let Ok(v) = serde_json::from_str::<Value>(line) else { return Next::Say(error(&Value::Null, -32700, "not JSON")) };
    let id = v["id"].clone();
    let Some(method) = v["method"].as_str() else { return Next::Nothing };
    // (no id: a notice, which gets no answer)
    if id.is_null() {
        return Next::Nothing;
    }
    let p = &v["params"];
    Next::Say(match method {
        "initialize" => {
            let asked = p["protocolVersion"].as_str().unwrap_or("");
            let version = if VERSIONS.contains(&asked) { asked } else { VERSIONS[VERSIONS.len() - 1] };
            answer(&id, json!({
                "protocolVersion": version,
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "deskbudai", "version": env!("CARGO_PKG_VERSION")},
                "instructions": "The user's desk bot. Use task_finished when a long task you were given ends. Keep words short, and don't send passwords, keys or private details: others in the room can see and hear it.",
            }))
        }
        "ping" => answer(&id, json!({})),
        "tools/list" => answer(&id, json!({"tools": tools()})),
        "tools/call" => match p["name"].as_str().filter(|n| TOOL_NAMES.contains(n)) {
            Some(n) => return Next::Call { id, tool: n.into(), args: p["arguments"].clone() },
            None => error(&id, -32602, "there's no such tool"),
        },
        _ => error(&id, -32601, "not something this server does"),
    })
}

/// Hand one call to the running bridge.
async fn pass(folder: &Path, tool: &str, args: &Value, from: &str) -> Result<String> {
    let s = saved(folder);
    if s.key.len() != 64 {
        return Err(anyhow!("this is switched off: switch it on in DeskBudai, under AI and Usage, Claude Control"));
    }
    let port = std::fs::read_to_string(folder.join("deskbot_config.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["app"]["port"].as_u64())
        .unwrap_or(8767) as u16;
    let body = serde_json::to_vec(&json!({"tool": tool, "args": args, "from": from}))?;
    let client = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(20)).redirect(reqwest::redirect::Policy::none()).build()?;
    let r = client
        .post(format!("http://127.0.0.1:{port}/api/mcp"))
        .header("x-deskbot", "1")
        .header(SIGNED, sign(&s.key, minute(), &body))
        .body(body)
        .send()
        .await
        .map_err(|_| anyhow!("DeskBudai isn't running"))?;
    let v: Value = r.json().await.context("DeskBudai gave no answer")?;
    match v["text"].as_str() {
        Some(t) => Ok(t.into()),
        None => Err(anyhow!("{}", v["error"].as_str().unwrap_or("DeskBudai gave no answer"))),
    }
}

/// `deskbot-bridge mcp <folder>`: one JSON message a line, in and out, until the input closes.
pub async fn run(folder: Option<String>) -> Result<()> {
    let folder = PathBuf::from(folder.unwrap_or_else(|| ".".into()));
    let mut input = tokio::io::BufReader::new(tokio::io::stdin());
    let mut out = tokio::io::stdout();
    // which Claude this is, for the page's "last used"
    let mut from = "";
    loop {
        let mut line = Vec::new();
        // (no message of ours is anywhere near this long)
        if (&mut input).take(64 * 1024).read_until(b'\n', &mut line).await? == 0 {
            return Ok(());
        }
        let line = String::from_utf8_lossy(&line);
        if line.trim().is_empty() {
            continue;
        }
        if let Some(n) = serde_json::from_str::<Value>(&line).ok().as_ref().and_then(|v| v["params"]["clientInfo"]["name"].as_str()) {
            from = crate::mcp_add::whose(n);
        }
        let reply = match read(line.trim()) {
            Next::Nothing => continue,
            Next::Say(v) => v,
            Next::Call { id, tool, args } => {
                let (text, failed) = match pass(&folder, &tool, &args, from).await {
                    Ok(t) => (t, false),
                    Err(e) => (format!("{e:#}"), true),
                };
                answer(&id, json!({"content": [{"type": "text", "text": text}], "isError": failed}))
            }
        };
        out.write_all(format!("{reply}\n").as_bytes()).await?;
        out.flush().await?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_the_protocol() {
        let Next::Say(v) = read(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#) else { panic!() };
        assert_eq!(v["result"]["protocolVersion"], "2025-03-26");
        let Next::Say(v) = read(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#) else { panic!() };
        assert_eq!(v["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect::<Vec<_>>(), TOOL_NAMES);
        assert!(matches!(read(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#), Next::Nothing));
        assert!(matches!(read(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"say","arguments":{"text":"hi"}}}"#), Next::Call { .. }));
        let Next::Say(v) = read(r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"delete"}}"#) else { panic!() };
        assert_eq!(v["error"]["code"], -32602);
    }

    #[test]
    fn only_a_fresh_signature_with_the_key() {
        let key = "a".repeat(64);
        let mut h = HeaderMap::new();
        assert!(!signed(&h, b"{}", &key, 100));
        h.insert(SIGNED, sign(&key, 100, b"{}").parse().unwrap());
        assert!(signed(&h, b"{}", &key, 100) && signed(&h, b"{}", &key, 101));
        assert!(!signed(&h, b"{}", &key, 102), "old");
        assert!(!signed(&h, b"{ }", &key, 100), "another message");
        assert!(!signed(&h, b"{}", &"b".repeat(64), 100), "another key");
        h.insert(SIGNED, sign("", 100, b"{}").parse().unwrap());
        assert!(!signed(&h, b"{}", "", 100), "switched off");
    }

    #[test]
    fn not_too_often_and_not_too_long() {
        let (mut at, t) = (VecDeque::new(), Instant::now());
        assert!((0..A_MINUTE).all(|_| !too_many(&mut at, t)));
        assert!(too_many(&mut at, t));
        assert!(!too_many(&mut at, t + Duration::from_secs(61)));
        assert_eq!(words(&json!("a\u{7}b")).unwrap(), "ab");
        assert_eq!(words(&json!("x".repeat(999))).unwrap().chars().count(), LONGEST);
        assert!(words(&json!("  ")).is_err());
    }
}
