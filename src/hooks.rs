//! Claude Code and Codex run a command of ours at each step ("hooks"), which is how the bot knows what they're doing.
//! This adds those hooks to the tool's own settings file, or takes them out, and leaves everything else in it alone.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Map, Value, json};

/// The events each one is asked for.
const CLAUDE: [&str; 9] = ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PostToolUseFailure", "PermissionRequest", "Notification", "Stop", "SessionEnd"];
const CODEX: [&str; 8] = ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PermissionRequest", "Stop", "Interrupt", "SessionEnd"];
/// Seconds a permission question may wait for a tap (permit::WAIT, and a little over).
const PATIENCE: u64 = 150;

/// heard from since the bridge started
static SEEN: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];

/// "claude" unless it says it's Codex: hooks set up by hand before 0.9.0 don't say.
pub fn tool(from: Option<&str>) -> &'static str {
    if from == Some("codex") { "codex" } else { "claude" }
}
/// Its name on the bot.
pub fn name(tool: &str) -> &'static str {
    if tool == "codex" { "Codex" } else { "Claude" }
}
/// The AI platform it belongs to.
pub fn platform(tool: &str) -> &'static str {
    if tool == "codex" { "chatgpt" } else { "claude" }
}

pub fn heard(tool: &str) {
    SEEN[(tool == "codex") as usize].store(true, Relaxed);
}

fn events(tool: &str) -> &'static [&'static str] {
    if tool == "codex" { &CODEX } else { &CLAUDE }
}

/// The settings file its hooks are in.
fn file(tool: &str) -> Option<PathBuf> {
    let (var, dir, name) = if tool == "codex" { ("CODEX_HOME", ".codex", "hooks.json") } else { ("CLAUDE_CONFIG_DIR", ".claude", "settings.json") };
    let home = std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from);
    home.or_else(|| std::env::home_dir().map(|h| h.join(dir))).map(|d| d.join(name))
}

fn moved(v: &Value, tool: &str) -> bool {
    let Ok(now) = command(tool) else { return false };
    v["hooks"].as_object().into_iter().flat_map(|o| o.values()).flat_map(|g| g.as_array().into_iter().flatten()).flat_map(|g| g["hooks"].as_array().into_iter().flatten()).any(|h| elsewhere(h, tool, &now))
}

/// For the Integrations page: what is set up, and what has been heard from.
pub fn state() -> Value {
    let one = |t: &str| {
        let f = file(t);
        let v = f.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| parse(&s).ok()).unwrap_or(Value::Null);
        json!({
            "seen": SEEN[(t == "codex") as usize].load(Relaxed),
            // (one that points at where DeskBudai used to be isn't set up: Set Up points it here)
            "set": events(t).iter().all(|e| has(&v, e, t)) && !moved(&v, t),
            // the tool is on this PC: it has its folder
            "here": f.and_then(|f| f.parent().map(|d| d.is_dir())).unwrap_or(false),
        })
    };
    json!({"claude": one("claude"), "codex": one("codex")})
}

/// A settings file as JSON. An empty one is fine, and so is the mark Notepad can put at the start.
pub fn parse(s: &str) -> Result<Value> {
    let s = s.trim_start_matches('\u{feff}');
    let v: Value = if s.trim().is_empty() { json!({}) } else { serde_json::from_str(s)? };
    if !s.trim().is_empty() && serde_json::from_str::<Once>(s).is_err() {
        bail!("the same setting is in it twice");
    }
    let fine = v.is_object() && (v["hooks"].is_null() || v["hooks"].as_object().is_some_and(|h| h.values().all(Value::is_array)));
    if fine { Ok(v) } else { Err(anyhow!("it isn't laid out as expected")) }
}

/// Reads anything, but not the same name twice in one group: only one of the two would be kept.
struct Once;
impl<'de> serde::Deserialize<'de> for Once {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Once)
    }
}
impl<'de> serde::de::Visitor<'de> for Once {
    type Value = Once;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("settings")
    }
    fn visit_bool<E>(self, _: bool) -> Result<Once, E> {
        Ok(Once)
    }
    fn visit_i64<E>(self, _: i64) -> Result<Once, E> {
        Ok(Once)
    }
    fn visit_u64<E>(self, _: u64) -> Result<Once, E> {
        Ok(Once)
    }
    fn visit_f64<E>(self, _: f64) -> Result<Once, E> {
        Ok(Once)
    }
    fn visit_str<E>(self, _: &str) -> Result<Once, E> {
        Ok(Once)
    }
    fn visit_unit<E>(self) -> Result<Once, E> {
        Ok(Once)
    }
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<Once, A::Error> {
        while a.next_element::<Once>()?.is_some() {}
        Ok(Once)
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut a: A) -> Result<Once, A::Error> {
        let mut names = std::collections::HashSet::new();
        while let Some((k, _)) = a.next_entry::<String, Once>()? {
            if !names.insert(k) {
                return Err(serde::de::Error::custom("twice"));
            }
        }
        Ok(Once)
    }
}

/// Put right the slips that come from editing by hand, a comma missing or one too many, and nothing else. Gives the text
/// as it should be and what was wrong, or None if that isn't all that's wrong with it.
fn mend(text: &str) -> Option<(String, String)> {
    let mut s = text.trim_start_matches('\u{feff}').to_string();
    let mut wrong = vec![];
    for _ in 0..5 {
        let e = match serde_json::from_str::<Value>(&s) {
            Ok(_) => return (!wrong.is_empty() && parse(&s).is_ok()).then(|| (s, wrong.join(", and "))),
            Err(e) => e,
        };
        // where it stopped: a line, and a byte in it, both counted from 1
        let start = s.split_inclusive('\n').take(e.line().checked_sub(1)?).map(str::len).sum::<usize>();
        let at = start + e.column().checked_sub(1)?;
        let before = s.get(..at)?.trim_end().len();
        let line = |to: usize| s[..to].matches('\n').count() + 1;
        let said = e.to_string();
        // (only at the end of a line: in the middle of one it may be a quote mark inside the words)
        if said.starts_with("expected `,` or") && s[at..].starts_with(['"', '{', '[']) && s[before..at].contains('\n') {
            wrong.push(format!("a comma is missing at the end of line {}", line(before)));
            s.insert(before, ',');
        } else if said.starts_with("trailing comma") && s[..before].ends_with(',') {
            wrong.push(format!("there's a comma too many at the end of line {}", line(before)));
            s.remove(before - 1);
        } else {
            return None;
        }
    }
    None
}

/// Is this one of ours? The program may be named in full or by its short name (DESKBO~1.EXE).
fn ours(h: &Value, tool: &str) -> bool {
    let c = h["command"].as_str().unwrap_or("").to_lowercase();
    let args = h["args"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")).unwrap_or_default();
    let all = format!("{} {args}", c.replace('"', "")).trim_end().to_string();
    let end = if tool == "codex" { " hook codex" } else { " hook" };
    all.contains("deskbo") && all.ends_with(end)
}

fn has(v: &Value, event: &str, tool: &str) -> bool {
    v["hooks"][event].as_array().into_iter().flatten().any(|g| g["hooks"].as_array().into_iter().flatten().any(|h| ours(h, tool)))
}

/// One of ours that runs a program somewhere else: the folder DeskBudai is in has moved since.
fn elsewhere(h: &Value, tool: &str, command: &str) -> bool {
    ours(h, tool) && !command.is_empty() && h["args"].is_null() && h["command"].as_str().is_some_and(|c| !c.replace('"', "").eq_ignore_ascii_case(command))
}

/// Ours in for each event that hasn't got it, or out of all of them. Everything else stays.
fn change(v: &mut Value, tool: &str, command: &str, on: bool) {
    if on {
        for groups in v["hooks"].as_object_mut().into_iter().flat_map(|o| o.values_mut()) {
            for g in groups.as_array_mut().into_iter().flatten() {
                for h in g["hooks"].as_array_mut().into_iter().flatten().filter(|h| elsewhere(h, tool, command)) {
                    h["command"] = json!(command);
                }
            }
        }
        let missing: Vec<&str> = events(tool).iter().copied().filter(|e| !has(v, e, tool)).collect();
        for e in missing {
            if v["hooks"].is_null() {
                v["hooks"] = json!({});
            }
            if v["hooks"][e].is_null() {
                v["hooks"][e] = json!([]);
            }
            let mut h = json!({"type": "command", "command": command});
            if e == "PermissionRequest" {
                h["timeout"] = json!(PATIENCE);
            }
            if let Some(a) = v["hooks"][e].as_array_mut() {
                a.push(json!({"hooks": [h]}));
            }
        }
        return;
    }
    let Some(all) = v["hooks"].as_object_mut() else { return };
    let mut kept = Map::new();
    for (e, groups) in std::mem::take(all) {
        let was = groups.as_array().cloned().unwrap_or_default();
        let mut left = vec![];
        for mut g in was {
            let mut took = false;
            if let Some(hs) = g["hooks"].as_array_mut() {
                let n = hs.len();
                hs.retain(|h| !ours(h, tool));
                took = hs.len() < n;
            }
            if !(took && g["hooks"].as_array().is_some_and(Vec::is_empty)) {
                left.push(g);
            }
        }
        if !left.is_empty() {
            kept.insert(e, json!(left));
        }
    }
    *all = kept;
}

/// The check that Claude Code runs before each step of a coding job (`run_job_hook`).
pub fn job_command() -> Result<String> {
    Ok(format!("{} jobhook", program()?.replace('\\', "/")))
}
fn command(tool: &str) -> Result<String> {
    let path = program()?;
    Ok(if tool == "codex" { format!("{path} hook codex") } else { format!("{} hook", path.replace('\\', "/")) })
}
/// This program, as a command can name it. Claude Code may run it in Git Bash or PowerShell, and Codex in cmd: with no spaces and no
/// quotes it's the same in all of them, so a folder with a space in its name goes in by its short name.
fn program() -> Result<String> {
    let exe = std::env::current_exe()?.to_string_lossy().into_owned();
    let exe = exe.trim_start_matches(r"\\?\");
    let plain = |p: &str| p.chars().all(|c| c.is_alphanumeric() || r"\/:._-~".contains(c));
    let mut path = exe.to_string();
    if !plain(&path) {
        path = short(exe).filter(|p| plain(p)).ok_or_else(|| anyhow!("the folder DeskBudai is in has a space or a symbol in its name, and Windows has no short name for it. Move it to a folder without one, such as C:\\DeskBudai"))?;
    }
    Ok(path)
}

#[cfg(windows)]
fn short(p: &str) -> Option<String> {
    use windows::{Win32::Storage::FileSystem::GetShortPathNameW, core::HSTRING};
    let mut buf = vec![0u16; 1024];
    // the buffer's length goes with it, and a longer answer than that is refused below
    let n = unsafe { GetShortPathNameW(&HSTRING::from(p), Some(&mut buf)) } as usize;
    (n > 0 && n < buf.len()).then(|| String::from_utf16_lossy(&buf[..n]))
}
#[cfg(not(windows))]
fn short(_: &str) -> Option<String> {
    None
}

/// Add our hooks to a tool's settings, or take them out. A copy of the file as it was is kept beside it.
/// If the file has a slip in it that can be put right, the error ends with "[mend]", and `fix` puts it right.
pub fn set(tool: &str, on: bool, fix: bool) -> Result<()> {
    if !["claude", "codex"].contains(&tool) {
        bail!("unknown tool");
    }
    let file = file(tool).context("your user folder can't be found")?;
    let shown = file.display();
    let old = match std::fs::read_to_string(&file) {
        Ok(s) => Some(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => bail!("couldn't read {shown}: {e}"),
    };
    let mended = old.as_deref().filter(|s| parse(s).is_err()).and_then(mend);
    let whose = if tool == "codex" { "Codex" } else { "Claude Code" };
    let (mut v, mended) = match (parse(old.as_deref().unwrap_or("")), mended) {
        (Ok(v), _) => (v, false),
        (Err(_), Some((s, _))) if fix => (parse(&s)?, true),
        (Err(_), Some((_, wrong))) => bail!("{whose}'s own settings file has a mistake in it, so {whose} can't read it properly either: {wrong}. Nothing has been changed. The file is {shown} [mend]"),
        (Err(e), None) => bail!("{whose}'s own settings file has a mistake in it, so nothing was changed: {e}. Open {shown} in Notepad to put it right, or ask {whose} to, then press Set Up again."),
    };
    let before = v.clone();
    change(&mut v, tool, &if on { command(tool)? } else { String::new() }, on);
    if v == before && !mended {
        return Ok(());
    }
    put(&file, &v)?;
    tracing::info!("{} hooks {}", name(tool), if on { "added" } else { "taken out" });
    Ok(())
}
/// The copy of a settings file from before the last change to it.
pub fn last_copy(file: &std::path::Path) -> std::path::PathBuf {
    file.with_extension("json.before-last-change")
}
/// Write another program's settings file, keeping a copy beside it of what was there.
pub fn put(file: &std::path::Path, v: &Value) -> Result<()> {
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d)?;
    }
    if file.exists() {
        // the first copy, from before DeskBudai touched it, is never replaced
        let first = file.with_extension("json.before-deskbudai");
        let to = if first.exists() { last_copy(file) } else { first };
        std::fs::copy(file, to).context("keeping a copy of the settings")?;
    }
    let tmp = file.with_extension("json.deskbudai-tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(v)? + "\n")?;
    std::fs::rename(&tmp, file).with_context(|| format!("saving {}", file.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn in_and_out_again() {
        let theirs = json!({"model": "opus", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": "say done"}]}]}});
        let mut v = theirs.clone();
        change(&mut v, "claude", "C:/Users/ROBINS~1/DESKBO~1.EXE hook", true);
        assert!(CLAUDE.iter().all(|e| has(&v, e, "claude")));
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2);
        assert_eq!(v["hooks"]["PermissionRequest"][0]["hooks"][0]["timeout"], 150);
        // a second time adds nothing, and Codex's aren't Claude's
        let once = v.clone();
        change(&mut v, "claude", "C:/Users/ROBINS~1/DESKBO~1.EXE hook", true);
        assert_eq!(v, once);
        // the folder has moved: ours follow it, and only ours
        change(&mut v, "claude", "D:/DeskBudai/deskbot-bridge.exe hook", true);
        assert_eq!(v["hooks"]["PermissionRequest"][0]["hooks"][0]["command"], "D:/DeskBudai/deskbot-bridge.exe hook");
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["command"], "say done");
        assert!(!has(&v, "Stop", "codex"));
        change(&mut v, "claude", "", false);
        assert_eq!(v, theirs);
    }
    #[test]
    fn set_up_by_hand() {
        assert!(ours(&json!({"command": "\"C:\\a b\\deskbot-bridge.exe\" hook"}), "claude"));
        assert!(ours(&json!({"command": "C:\\deskbot-bridge.exe", "args": ["hook"]}), "claude"));
        assert!(!ours(&json!({"command": "C:\\deskbot-bridge.exe statusline"}), "claude"));
        assert!(!ours(&json!({"command": "C:\\deskbot-bridge.exe hook codex"}), "claude"));
    }
    #[test]
    fn odd_files_are_left_alone() {
        assert!(parse("").is_ok() && parse("\u{feff}{}").is_ok());
        // a comma missing or too many can be put right; anything else can't
        let bad = "{\n  \"model\": \"opus\"\n\"a\": [1, 2,],\n  \"b\": {\"c\": \"\u{e9}\"}\n  \n}\n";
        let (good, wrong) = mend(bad).unwrap();
        assert_eq!(parse(&good).unwrap(), json!({"model": "opus", "a": [1, 2], "b": {"c": "\u{e9}"}}));
        assert!(wrong.contains("missing at the end of line 2") && wrong.contains("too many at the end of line 3"), "{wrong}");
        assert!(mend("{\n\"a\": 1\n{\"b\": 2}\n}").is_none() && mend("{ // comment\n}").is_none() && mend("{\"a\": 1").is_none() && mend("{}").is_none());
        assert!(parse(r#"{"hooks": {}, "hooks": {}}"#).is_err() && parse(r#"{"a": {"x": 1.5}, "b": [{"x": null}, {"x": true}]}"#).is_ok());
        assert!(mend("{\"a\": 1\n\"a\": 2}").is_none(), "one of them would be lost");
        assert!(parse("{ // comment\n}").is_err() && parse("[]").is_err() && parse("{\"hooks\": {\"Stop\": 1}}").is_err());
    }
}
