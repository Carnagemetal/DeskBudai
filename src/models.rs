//! Which Claude models a sign-in can use. Claude Code knows, and says so when it starts, so the list is right for the plan
//! and stays right when new models come out. What it says about price isn't for plans, so only the names are kept, and
//! whether a model is charged for on top of the plan.

use super::*;
use std::process::Stdio;
use std::sync::Mutex;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::ChildStdout;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub(crate) struct Model {
    /// what Claude Code calls it; empty for its own choice
    id: String,
    name: String,
    about: String,
    /// charged for on top of the plan
    extra: bool,
}
/// The list, and whether it came from Claude Code itself.
#[derive(Serialize, Clone, Debug)]
pub(crate) struct List {
    pub(crate) models: Vec<Model>,
    plan: String,
    checked: bool,
}

static LAST: Mutex<Option<(Instant, List)>> = Mutex::new(None);
const KEEP: Duration = Duration::from_secs(600);

/// Their usual names, without starting Claude Code to ask it.
pub(crate) fn names() -> List {
    let plan = plan_name(&app::hub().cfg(), "claude");
    List { models: usual(&plan), plan, checked: false }
}
/// The models for the Claude sign-in on this PC. Asked for again every 10 minutes at most, unless `again`.
pub(crate) async fn claude(again: bool) -> List {
    // (another plan, another list)
    let now = plan_name(&app::hub().cfg(), "claude");
    if let Some((_, l)) = LAST.lock().unwrap().as_ref().filter(|(t, l)| !again && t.elapsed() < KEEP && l.plan == now) {
        return l.clone();
    }
    let said = time::timeout(Duration::from_secs(25), ask()).await.ok().and_then(Result::ok);
    if let Some(p) = said.as_ref().and_then(|v| v["account"]["subscriptionType"].as_str()).and_then(usage::plan_label) {
        usage::set_plan("claude", &p);
    }
    let plan = plan_name(&app::hub().cfg(), "claude");
    let models = said.as_ref().map(|v| read(&v["models"], &plan)).unwrap_or_default();
    if models.is_empty() {
        return List { models: usual(&plan), plan, checked: false };
    }
    let l = List { models, plan, checked: true };
    *LAST.lock().unwrap() = Some((Instant::now(), l.clone()));
    l
}

/// Fable isn't part of Pro: there it's paid for with usage credits, and Claude Code doesn't ask first when a program uses it.
fn extra(id: &str, about: &str, plan: &str) -> bool {
    let t = about.to_lowercase();
    t.contains("credits") || t.contains("extra usage") || id.contains("fable") && plan == "Pro"
}

/// When Claude Code can't say: the names it always takes. (The Free plan hasn't got Claude Code.)
fn usual(plan: &str) -> Vec<Model> {
    if plan == "Free" {
        return vec![];
    }
    [("", "Default", "Claude Code's own choice"), ("opus", "Opus", "For complex work and everyday tasks"), ("sonnet", "Sonnet", "Most efficient for simpler tasks"), ("haiku", "Haiku", "Fastest for quick answers"), ("fable", "Fable", "For your toughest challenges")]
        .map(|(id, name, about)| Model { id: id.into(), name: name.into(), about: about.into(), extra: extra(id, about, plan) })
        .into()
}

/// Its list: {"value": "opus", "displayName": "Opus", "description": "Opus 5.6 · For complex work · $4/$20 per Mtok"}.
fn read(v: &Value, plan: &str) -> Vec<Model> {
    let one = |m: &Value| {
        let id = m["value"].as_str().filter(|i| !i.is_empty() && i.len() <= 80)?;
        let said = m["description"].as_str().unwrap_or("");
        let mut parts = said.split('·').map(str::trim).filter(|p| !p.is_empty() && !p.contains('$'));
        let short = |s: &str| s.chars().take(80).collect::<String>();
        let first = parts.next().unwrap_or("");
        if id == "default" {
            let now = first.split("currently ").nth(1).map(|t| t.trim_end_matches(')'));
            return Some(Model { id: String::new(), name: now.map_or("Default".into(), |n| short(&format!("Default ({n})"))), about: "Claude Code's own choice".into(), extra: false });
        }
        let shown = m["displayName"].as_str().unwrap_or(id);
        // "Opus 5.6" if that's how it starts, else just "Opus"
        let name = if first.to_lowercase().starts_with(&shown.to_lowercase()) { first } else { shown };
        Some(Model { id: id.into(), name: short(name), about: short(parts.next().unwrap_or("")), extra: extra(id, said, plan) })
    };
    v.as_array().into_iter().flatten().filter_map(one).take(30).collect()
}

/// Whose the limits are that some models have to themselves: Claude Code's own usage figures have their names ("Fable").
/// (Its makers call that request experimental, so nothing depends on it.)
fn limit_names(v: &Value) -> Vec<String> {
    v["rate_limits"]["model_scoped"].as_array().into_iter().flatten().filter_map(|m| m["display_name"].as_str()).map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect()
}

/// Start Claude Code just far enough for it to say what it has. Nothing is asked of a model, so it uses nothing.
async fn ask() -> Result<Value> {
    let dir = std::env::temp_dir().join("deskbot-claude");
    let _ = std::fs::create_dir_all(&dir);
    let mut cmd = Command::new(which::which("claude")?);
    cmd.env(sessions::OWN, "1").env_remove("ANTHROPIC_API_KEY").current_dir(dir);
    cmd.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--tools", "", "--strict-mcp-config", "--setting-sources", "", "--no-session-persistence"]);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // no console window
    let mut child = cmd.spawn()?;
    let mut stdin = child.stdin.take().context("stdin")?;
    stdin.write_all(b"{\"type\":\"control_request\",\"request_id\":\"models\",\"request\":{\"subtype\":\"initialize\"}}\n").await?;
    stdin.flush().await?;
    let mut lines = BufReader::new(child.stdout.take().context("stdout")?).lines();
    let said = reply(&mut lines).await?;
    if usage::unnamed("claude") {
        stdin.write_all(b"{\"type\":\"control_request\",\"request_id\":\"limits\",\"request\":{\"subtype\":\"get_usage\",\"skip_behaviors\":true}}\n").await?;
        stdin.flush().await?;
        if let Ok(Ok(v)) = time::timeout(Duration::from_secs(6), reply(&mut lines)).await {
            usage::name_scope("claude", &limit_names(&v));
        }
    }
    Ok(said)
}
/// Its next answer to something asked of the program itself.
async fn reply(lines: &mut Lines<BufReader<ChildStdout>>) -> Result<Value> {
    while let Some(l) = lines.next_line().await? {
        let Ok(v) = serde_json::from_str::<Value>(&l) else { continue };
        if v["type"] == "control_response" {
            return Ok(v["response"]["response"].clone());
        }
    }
    bail!("it didn't say")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whose_limits() {
        assert_eq!(limit_names(&json!({"rate_limits": {"model_scoped": [{"display_name": "Fable", "utilization": 2, "resets_at": null}, {"display_name": ""}]}})), ["Fable"]);
        assert!(limit_names(&json!({"rate_limits": null})).is_empty() && limit_names(&Value::Null).is_empty());
    }
    #[test]
    fn what_it_says() {
        let v = json!([
            {"value": "default", "displayName": "Default (recommended)", "description": "Use the default model (currently Opus 5.6) · $4/$20 per Mtok"},
            {"value": "opus", "displayName": "Opus", "description": "Opus 5.6 · For complex work and everyday tasks · $4/$20 per Mtok"},
            {"value": "fable", "displayName": "Fable", "description": "Fable 5.2 · For your toughest challenges"},
            {"value": "new", "displayName": "New One", "description": "Something else · Requires usage credits"},
            {"nothing": 1},
        ]);
        let l = read(&v, "Pro");
        let names: Vec<_> = l.iter().map(|m| (m.id.as_str(), m.name.as_str(), m.extra)).collect();
        assert_eq!(names, [("", "Default (Opus 5.6)", false), ("opus", "Opus 5.6", false), ("fable", "Fable 5.2", true), ("new", "New One", true)]);
        assert_eq!(l[1].about, "For complex work and everyday tasks");
        assert!(!read(&v, "Max 20x")[2].extra, "it's part of Max");
        assert!(usual("Free").is_empty() && usual("Pro").len() == 5 && read(&json!(null), "Pro").is_empty());
    }
}
