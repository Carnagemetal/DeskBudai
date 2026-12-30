//! Claude Control's one-press set-up (AI and Usage): tells Claude Code and the Claude app where our MCP server is (mcp.rs), or
//! takes it out again. In Claude Code that's done by its own command, `claude mcp add`; in the Claude app by one entry in its
//! settings file, of which a copy is kept as it was. Only the entry called "deskbudai" is ever added, changed or taken out.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

use crate::{hooks, mcp};

const NAME: &str = "deskbudai";
const APP_FILE: &str = "claude_desktop_config.json";

/// When Claude Code and the Claude app last used the bot (seconds since 1970), since the bridge started.
static USED: [AtomicI64; 2] = [AtomicI64::new(0), AtomicI64::new(0)];

/// Which of the two it is, by what it calls itself when it connects.
pub fn whose(client: &str) -> &'static str {
    let c = client.to_lowercase();
    if c.contains("claude-code") || c.contains("claude code") { "code" } else if c.contains("claude") { "app" } else { "" }
}
pub fn used(by: &str) {
    if let Some(i) = ["code", "app"].iter().position(|w| *w == by) {
        USED[i].store(chrono::Utc::now().timestamp(), Relaxed);
    }
}

/// Claude Code's own list of servers, for all of your projects.
fn code_file() -> Option<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR").filter(|v| !v.is_empty()).map(PathBuf::from).or_else(std::env::home_dir).map(|d| d.join(".claude.json"))
}
/// Where the Claude app keeps its settings file. That has moved more than once, and its Edit Config button can open one that it
/// doesn't read, so this is every such folder there is.
fn app_files() -> Vec<PathBuf> {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut l = vec![];
    if let Some(local) = var("LOCALAPPDATA") {
        // (from the Store or the newer installer: its package's name has the maker's in front, or not)
        let theirs = |d: PathBuf| -> Vec<PathBuf> {
            let named = |p: &PathBuf| p.file_name().is_some_and(|n| { let n = n.to_string_lossy(); n.starts_with("Claude_") || n.starts_with("AnthropicPBC.Claude_") });
            std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(named).collect()
        };
        l.extend(theirs(local.join("Claude-Data")));
        l.extend(theirs(local.join("Packages")).into_iter().map(|p| p.join("LocalCache").join("Roaming").join("Claude")));
    }
    l.extend(var("APPDATA").map(|a| a.join("Claude")));
    l.retain(|d| d.is_dir());
    l.sort();
    l.into_iter().map(|d| d.join(APP_FILE)).collect()
}

/// A settings file, read again only when it has changed: Claude Code's can be big.
fn read(f: &PathBuf) -> Value {
    static LAST: Mutex<Vec<(PathBuf, SystemTime, u64, Value)>> = Mutex::new(vec![]);
    let Some((at, len)) = std::fs::metadata(f).ok().and_then(|m| Some((m.modified().ok()?, m.len()))) else { return Value::Null };
    let mut l = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = l.iter().find(|x| x.0 == *f && x.1 == at && x.2 == len) {
        return x.3.clone();
    }
    let v: Value = std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or(Value::Null);
    // (only our own entry is kept in memory: the rest is none of our business)
    let ours = v["mcpServers"][NAME].clone();
    l.retain(|x| x.0 != *f);
    l.push((f.clone(), at, len, ours.clone()));
    ours
}
/// "yes", "no", or "old": it's there, but for a DeskBudai somewhere else.
fn there(entry: &Value, (exe, folder): &(String, String)) -> &'static str {
    match entry {
        Value::Null => "no",
        e if e["command"] == json!(exe) && e["args"] == json!(["mcp", folder]) => "yes",
        _ => "old",
    }
}
/// For the page.
pub fn state(at: &(String, String)) -> Value {
    let when = |i: usize| match USED[i].load(Relaxed) { 0 => Value::Null, t => json!(t) };
    let apps = app_files();
    let found: Vec<&str> = apps.iter().map(|f| there(&read(f), at)).collect();
    let app = if found.contains(&"old") || found.contains(&"yes") && found.contains(&"no") { "old" } else { found.first().copied().unwrap_or("no") };
    json!({
        "code": {"here": which::which("claude").is_ok(), "added": code_file().map_or("no", |f| there(&read(&f), at)), "used": when(0)},
        "app": {"here": !apps.is_empty(), "added": app, "used": when(1)},
    })
}

/// Claude Code's own command, `claude mcp …`. What it said, if it didn't work.
async fn claude(args: &[&str]) -> Result<()> {
    let exe = which::which("claude").map_err(|_| anyhow!("Claude Code isn't on this PC, or DeskBudai can't find it"))?;
    let mut c = tokio::process::Command::new(exe);
    c.arg("mcp").args(args).env(crate::sessions::OWN, "1").current_dir(std::env::temp_dir()).stdin(std::process::Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no console window
    let out = tokio::time::timeout(Duration::from_secs(40), c.output()).await.map_err(|_| anyhow!("Claude Code didn't answer in time"))?.context("starting Claude Code")?;
    if out.status.success() {
        return Ok(());
    }
    let said = [out.stderr, out.stdout].iter().map(|o| String::from_utf8_lossy(o).trim().to_string()).find(|t| !t.is_empty()).unwrap_or_default();
    bail!("Claude Code said no: {}", said.lines().next().unwrap_or("nothing more").chars().take(200).collect::<String>())
}

async fn code(on: bool, at: &(String, String)) -> Result<()> {
    let now = || code_file().map_or("no", |f| there(&read(&f), at));
    let old = match (now(), on) {
        ("yes", true) | ("no", false) => return Ok(()),
        ("no", true) => false,
        _ => {
            claude(&["remove", NAME, "--scope", "user"]).await?;
            true
        }
    };
    if on {
        // (the old one had to go first: if the new one then can't be added, that is said)
        claude(&["add", "--scope", "user", NAME, "--", &at.0, "mcp", &at.1]).await.map_err(|e| if old { anyhow!("{e:#}. The old entry was taken out first, so Claude Code has none now: try again, or use I'll Do It Myself") } else { e })?;
    }
    if now() != if on { "yes" } else { "no" } {
        bail!("Claude Code said that worked, but its list doesn't show it. Try I'll Do It Myself");
    }
    Ok(())
}

/// Our entry in or out of the Claude app's settings.
fn change(v: &mut Value, at: Option<&(String, String)>) -> Result<bool> {
    if !v.is_object() || !(v["mcpServers"].is_null() || v["mcpServers"].is_object()) {
        bail!("the Claude app's settings file isn't laid out as expected, so nothing was changed");
    }
    let was = v.clone();
    if let Some((exe, folder)) = at {
        if v["mcpServers"].is_null() {
            v["mcpServers"] = json!({});
        }
        v["mcpServers"][NAME] = json!({"command": exe, "args": ["mcp", folder]});
    } else if let Some(l) = v.get_mut("mcpServers").and_then(Value::as_object_mut) {
        l.remove(NAME);
    }
    Ok(*v != was)
}
fn app(at: Option<&(String, String)>) -> Result<()> {
    let files = app_files();
    if files.is_empty() && at.is_some() {
        bail!("the Claude app isn't on this PC, or hasn't been opened yet. Open it once, then try again");
    }
    // (all of them are read before any is written)
    let mut to_write = vec![];
    for f in files {
        let old = match std::fs::read_to_string(&f) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => bail!("couldn't read {}: {e}", f.display()),
        };
        let mut v = hooks::parse(&old).with_context(|| format!("the Claude app's settings file has a mistake in it, so nothing was changed. The file is {}", f.display()))?;
        if change(&mut v, at)? {
            to_write.push((f, v));
        }
    }
    for (f, v) in to_write {
        hooks::put(&f, &v)?;
    }
    // (taken out: the copy from the last change goes too, since the file can hold other tools' keys. The first copy, from
    // before DeskBudai touched it, stays, and the page says where)
    if at.is_none() {
        for f in app_files() {
            let _ = std::fs::remove_file(hooks::last_copy(&f));
        }
    }
    tracing::info!("Claude Control {} the Claude app", if at.is_some() { "added to" } else { "taken out of" });
    Ok(())
}

/// Starts the server as Claude would, and shows a message on the bot through it.
async fn test(at: &(String, String)) -> Result<String> {
    let mut c = tokio::process::Command::new(std::env::current_exe()?);
    c.args(["mcp", &at.1]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    let mut p = c.spawn().context("starting it")?;
    let (mut to, from) = (p.stdin.take().context("no way in")?, p.stdout.take().context("no way out")?);
    let calls = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"clientInfo": {"name": "a test"}}}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "show_message", "arguments": {"text": "Claude can reach me"}}}),
    ];
    let ask = async {
        let mut lines = tokio::io::BufReader::new(from).lines();
        let mut last = Value::Null;
        for m in calls {
            to.write_all(format!("{m}\n").as_bytes()).await?;
            last = serde_json::from_str(&lines.next_line().await?.context("it stopped")?)?;
        }
        anyhow::Ok(last)
    };
    let r = tokio::time::timeout(Duration::from_secs(20), ask).await.map_err(|_| anyhow!("it didn't answer"))??;
    let text = r["result"]["content"][0]["text"].as_str().unwrap_or("it gave no answer").to_string();
    if r["result"]["isError"] == false { Ok(text) } else { bail!("{text}") }
}

/// A press on the page: `op` is "add", "remove" or "test", and `who` "code", "app" or "both".
pub async fn press(op: &str, who: &str) -> Result<Value> {
    // (one at a time: both change the same files)
    static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _turn = TURN.lock().await;
    let at = mcp::at();
    match (op, who) {
        ("add", "code" | "app") if !mcp::is_on() => bail!("switch on Let Claude Use the Bot first"),
        ("add", "code") => code(true, &at).await?,
        ("add", "app") => app(Some(&at))?,
        ("remove", "code") => code(false, &at).await?,
        ("remove", "app") => app(None)?,
        ("remove", "both") => {
            // (the key goes first, whatever becomes of the rest: without it neither can do anything)
            mcp::set(false)?;
            let (a, b) = (code(false, &at).await, app(None));
            a.and(b)?;
        }
        ("test", _) => return Ok(json!({"said": test(&at).await?})),
        _ => bail!("unknown change"),
    }
    Ok(json!({"ok": true}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_our_entry() {
        let at = ("C:\\a b\\deskbot-bridge.exe".to_string(), "C:\\a b".to_string());
        let theirs = json!({"theme": "dark", "mcpServers": {"files": {"command": "npx"}}});
        let mut v = theirs.clone();
        assert!(change(&mut v, Some(&at)).unwrap());
        assert_eq!((there(&v["mcpServers"][NAME], &at), &v["mcpServers"]["files"]), ("yes", &theirs["mcpServers"]["files"]));
        assert!(!change(&mut v, Some(&at)).unwrap(), "a second time changes nothing");
        assert_eq!(there(&v["mcpServers"][NAME], &("D:\\x.exe".into(), "C:\\a b".into())), "old");
        assert!(change(&mut v, None).unwrap());
        assert_eq!(v, theirs);
        let mut none = json!({});
        assert!(!change(&mut none, None).unwrap() && none == json!({}));
        assert!(change(&mut json!({"mcpServers": []}), Some(&at)).is_err() && change(&mut json!([]), None).is_err());
    }
    #[test]
    fn who_it_is() {
        assert_eq!((whose("claude-code"), whose("claude-ai"), whose("a test"), whose("")), ("code", "app", "", ""));
    }
}
