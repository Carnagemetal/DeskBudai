//! Allow or Deny on the bot: when Claude Code or Codex asks for permission, its hook (sessions.rs) sends the question here, the
//! bot and the companion show it, and a tap there answers it. Claude Code's own question on the PC still counts: with no
//! answer here, nothing is decided. What is asked is never logged or kept.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::sync::oneshot;
use tracing::info;

use crate::app::hub;

/// How long a question stays on the bot. Claude Code gives its hooks 10 minutes.
pub const WAIT: Duration = Duration::from_secs(110);
/// The longest question the bot shows. A longer one is left to the PC, so that nothing is allowed without being seen.
const MOST: usize = 3000;

struct Ask {
    id: u64,
    session: String,
    tool: String,
    /// only part of it is on the card, so it can't be allowed there
    part: bool,
    answer: oneshot::Sender<Option<bool>>,
    /// a card with its own buttons: their keys, and the one pressed
    keys: Vec<String>,
    picked: std::sync::Arc<Mutex<Option<String>>>,
}

/// the question on the bot now
static NOW: Mutex<Option<Ask>> = Mutex::new(None);
/// one question at a time; the others wait here
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
/// the last question's number. It carries on from the clock after a restart: the bot remembers the numbers it has had, and
/// an old question's words must never stand for a new one
static LAST: Mutex<u64> = Mutex::new(0);

/// Permission questions arriving faster than a person could tap (for instance a local program
/// spamming the hook port) are a flood: past this many in the window, the rest are left for the PC.
static RECENT: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
static FLOOD_TOLD: Mutex<Option<Instant>> = Mutex::new(None);
const FLOOD_WINDOW: Duration = Duration::from_secs(60);
const FLOOD_MAX: usize = 20;

/// True when questions are arriving too fast to be a person tapping. Tells the user once per spell.
fn flooding() -> bool {
    let now = Instant::now();
    let mut r = RECENT.lock().unwrap();
    r.retain(|t| now.duration_since(*t) < FLOOD_WINDOW);
    r.push(now);
    if r.len() <= FLOOD_MAX {
        return false;
    }
    drop(r);
    let mut told = FLOOD_TOLD.lock().unwrap();
    if told.map_or(true, |t| now.duration_since(t) > Duration::from_secs(300)) {
        *told = Some(now);
        crate::extras::tell_quietly(
            "A lot of permission requests are arriving at once, so I'm leaving them for you to answer on the PC. If you didn't start this, check what's running.",
            "wary",
            true,
        );
    }
    true
}

fn next(clock: u64) -> u64 {
    let mut last = LAST.lock().unwrap();
    *last = (*last + 1).max(clock & 0x3fff_ffff);
    *last
}

pub fn state() -> Value {
    json!({"on": hub().cfg().permit.on, "app_alert": hub().cfg().permit.app_alert, "app_access": crate::claude_app::access(), "tools": crate::hooks::state()})
}

/// What to show for a tool, from what it was given: a command as it is, a file's name, or everything it was given. None
/// for questions that need more than yes or no.
pub fn question(tool: &str, input: &Value) -> Option<String> {
    if matches!(tool, "AskUserQuestion" | "ExitPlanMode" | "EnterPlanMode" | "") {
        return None;
    }
    let s = |k: &str| input[k].as_str().filter(|t| !t.trim().is_empty());
    let everything = || input.as_object().is_some_and(|o| !o.is_empty()).then(|| serde_json::to_string_pretty(input).ok());
    // a connected tool can mean anything by "command" or "url", so all it was given is shown
    let t = if tool.starts_with("mcp__") {
        everything().unwrap_or_else(|| Some(tool.to_string()))?
    } else if let Some(c) = s("command") {
        let free = input["dangerouslyDisableSandbox"] == true;
        format!("{c}{}", if free { "\n\nIt runs outside the sandbox." } else { "" })
    } else if let Some(f) = s("file_path").or(s("notebook_path")) {
        let lines = s("content").or(s("new_string")).or(s("new_source")).map(|t| t.lines().count());
        let empty = |k: &str| input[k].as_str().is_some_and(|t| t.trim().is_empty());
        match lines {
            None if empty("content") => format!("{f}\n\nThis leaves the file empty."),
            None if empty("new_string") || empty("new_source") || input["edit_mode"] == "delete" => format!("{f}\n\nThis takes text out. The text itself is on the PC."),
            Some(n) => format!("{f}\n\n{n} line{} of new text. The text itself is on the PC.", if n == 1 { "" } else { "s" }),
            None => f.to_string(),
        }
    } else if let Some(u) = s("url") {
        u.to_string()
    } else {
        everything().unwrap_or_else(|| Some(tool.to_string()))?
    };
    let t = squeeze(&seen(&t.replace("\r\n", "\n")));
    let (mut t, hidden) = hide_keys(&t);
    if hidden > 0 {
        t.push_str(if hidden == 1 { "\n\n[key] stands for something that looks like a password or key." } else { "\n\nEach [key] stands for something that looks like a password or key." });
        t.push_str(" If you don't expect one, answer on the PC, where all of it is shown.");
    }
    (t.chars().count() <= MOST).then_some(t)
}

/// Characters that can't be seen, or that change the order of the ones around them, are shown as "?", so nothing is hidden.
pub fn seen(t: &str) -> String {
    let unseen = |c: char| {
        c.is_control() && c != '\n' && c != '\t'
            || matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}'
                | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}'
                | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
    };
    t.chars().map(|c| if unseen(c) { '?' } else { c }).collect()
}

/// A long gap can push the rest of a command out of sight, so it's said in words instead.
fn squeeze(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut gap = String::new();
    let close = |gap: &mut String, out: &mut String| {
        let lines = gap.matches('\n').count();
        // what's in front of the next word on its own line; spaces at the end of a line are nothing to see
        let front = gap.rsplit('\n').next().unwrap_or("");
        let wide: usize = front.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum();
        if lines > 3 {
            out.push_str(&format!("\n[{} empty lines]\n", lines - 1));
        } else {
            out.push_str(&"\n".repeat(lines));
        }
        if wide > if lines == 0 { 24 } else { 40 } {
            out.push_str(&format!(" [{wide} spaces] "));
        } else {
            out.push_str(front);
        }
        gap.clear();
    };
    for c in t.chars() {
        if c.is_whitespace() {
            gap.push(c);
        } else {
            close(&mut gap, &mut out);
            out.push(c);
        }
    }
    close(&mut gap, &mut out);
    out
}

/// Keys and passwords in a command don't go to the bot: "[key]" is shown in their place, and how many were. Never the name of
/// a program, which could be made to look like a key: what is run is always shown.
fn hide_keys(t: &str) -> (String, usize) {
    const STARTS: [&str; 13] = ["sk-", "ghp_", "gho_", "ghs_", "ghu_", "github_pat_", "glpat-", "xoxb-", "xoxp-", "AKIA", "AIza", "hf_", "eyJ"];
    const STARTS_ONE: [char; 8] = ['\n', ';', '|', '&', '(', ')', '{', '`'];
    const WRAPPERS: [&str; 26] = ["nice", "if", "then", "else", "elif", "while", "until", "!", "bash", "sh", "zsh", "pwsh", "powershell", "cmd", "timeout", "builtin", "sudo", "env", "exec", "nohup", "time", "command", "start", "call", "xargs", "do"];
    const NAMES: [&str; 7] = ["password", "passwd", "secret", "token", "api_key", "apikey", "api-key"];
    let edge = |c: char| c.is_whitespace() || "\"'`=:;,()[]{}<>|&@/?".contains(c);
    let mut out = String::with_capacity(t.len());
    let mut named = false; // the word before was "token=", "password:" or "Bearer "
    let mut tight = false; // it was "token=", so a space ends it: what follows is another word of the command
    let mut runs = true; // a program's name can come here: at the start, and after ; | & ( { ` or a new line
    let mut before = false; // this is the value in "NAME=value program"
    let mut set = None; // just after PowerShell's "$name=": is it a name for a key?
    let mut hidden = 0;
    for piece in t.split_inclusive(edge) {
        let word = piece.trim_end_matches(edge);
        let end = &piece[word.len()..];
        if word.is_empty() {
            out.push_str(piece);
            // $token="..." is text after all, up to a $( or ` in it
            if let Some(key) = set.take().filter(|_| piece.contains(['"', '\''])) {
                (named, tight, runs, before) = (key, false, false, false);
                continue;
            }
            let starts = piece.contains(STARTS_ONE);
            runs |= starts || before && piece.contains(char::is_whitespace);
            before &= !runs;
            if starts || tight && piece.contains(char::is_whitespace) {
                named = false;
            }
            continue;
        }
        if !runs && (word.len() >= 12 && STARTS.iter().any(|s| word.starts_with(s)) || named && word.len() >= 6) {
            out.push_str("[key]");
            hidden += 1;
        } else {
            out.push_str(word);
        }
        out.push_str(end);
        let low = word.to_ascii_lowercase();
        let runs_was = runs;
        named = low == "bearer" || NAMES.iter().any(|n| low.ends_with(n)) && (end.starts_with(['=', ':']) || low.starts_with('-'));
        named &= !end.contains(STARTS_ONE);
        // in PowerShell what follows "$token=" is run, not kept as text
        let whole = out[..out.len() - end.len()].rsplit(char::is_whitespace).next().unwrap_or("");
        let variable = end.starts_with('=') && whole.contains(['$', '%']);
        set = variable.then_some(named);
        named &= !variable;
        tight = end.starts_with('=');
        // "NAME=value program": the program comes after the value. A path is all one name.
        let space = end.contains(char::is_whitespace);
        let text_value = tight && !whole.contains(['$', '%']);
        runs = end.contains(STARTS_ONE) || space && before || runs && !text_value && (!space || WRAPPERS.contains(&low.as_str()) || low.starts_with('-'));
        before = runs_was && text_value || before && !space;
    }
    (out, hidden)
}

/// Puts `card` on the bots for up to `left` and waits for the tap. None: no answer in time. Call it holding `TURN`.
async fn on_card(session: &str, tool: &str, card: Value, left: Duration) -> Option<Option<bool>> {
    card_up(session, tool, card, left, Default::default()).await
}
async fn on_card_picked(card: Value, left: Duration, picked: std::sync::Arc<Mutex<Option<String>>>) -> Option<Option<bool>> {
    card_up("", "", card, left, picked).await
}
async fn card_up(session: &str, tool: &str, mut card: Value, left: Duration, picked: std::sync::Arc<Mutex<Option<String>>>) -> Option<Option<bool>> {
    let id = next(crate::usage::now().max(0) as u64);
    let (tx, rx) = oneshot::channel();
    let keys: Vec<String> = card["choices"].as_array().into_iter().flatten().filter_map(|c| c[1].as_str().map(String::from)).collect();
    *NOW.lock().unwrap() = Some(Ask { id, session: session.into(), tool: tool.into(), part: card["part"] == true, answer: tx, keys, picked });
    // whatever happens (an answer, no answer, or Claude Code hanging up), it leaves the bot
    struct Clear(u64);
    impl Drop for Clear {
        fn drop(&mut self) {
            NOW.lock().unwrap().take_if(|a| a.id == self.0);
            hub().send_permit(json!({"t": "permit", "on": false, "id": self.0}));
        }
    }
    let _clear = Clear(id);
    card["t"] = "permit".into();
    card["on"] = true.into();
    card["id"] = id.into();
    card["secs"] = left.as_secs().into();
    hub().send_permit(card);
    hub().send_permit(json!({"t": "beep", "kind": "done"}));
    tokio::time::timeout(left, rx).await.ok()?.ok()
}

/// Put a question on the bot and wait for the tap. None: nobody answered, or it's to be answered on the PC.
pub async fn ask(from: &str, name: &str, session: &str, tool: &str, text: &str) -> Option<bool> {
    if !hub().cfg().permit.on || !hub().anyone_permits() {
        return None;
    }
    if flooding() {
        return None;
    }
    let came = Instant::now();
    let _turn = TURN.lock().await;
    // it may have waited for others: only the time it has left counts, and it may have been switched off since
    let left = WAIT.saturating_sub(came.elapsed());
    if left < Duration::from_secs(5) || !hub().cfg().permit.on {
        return None;
    }
    let r = on_card(session, tool, json!({"ai": crate::hooks::name(from), "who": seen(name), "tool": seen(tool), "text": seen(text)}), left).await?;
    if let Some(yes) = r {
        info!("{}: {} on the bot", crate::hooks::name(from), if yes { "allowed" } else { "denied" });
    }
    r
}

/// Run or Cancel for a routine of your own, on the same card as Claude Code's questions (it needn't be switched on).
pub async fn ask_run(name: &str, steps: &str) -> Option<bool> {
    if !hub().anyone_permits() {
        return None;
    }
    let came = Instant::now();
    let _turn = TURN.lock().await;
    let left = WAIT.saturating_sub(came.elapsed()).min(Duration::from_secs(60));
    on_card("", "", json!({"run": true, "ai": "Routine", "who": "", "tool": seen(name), "text": seen(steps)}), left).await?
}

/// How long something an AI wants to do waits for Allow or Deny.
pub const WAIT_AI: Duration = Duration::from_secs(30);

/// Allow or Deny for something an AI (`ai` is its name) wants to do, or before a question goes to a cloud AI, on the same card
/// (it needn't be switched on). None: nobody answered in time, or there's nobody to ask, which is a no.
pub async fn ask_ai(ai: &str, title: &str, text: &str) -> Option<bool> {
    ask_ai_for(ai, title, text, false, WAIT_AI).await
}
/// The same, for `left`. `part`: the card holds only part of it, so it can be denied there but not allowed.
pub async fn ask_ai_for(ai: &str, title: &str, text: &str, part: bool, left: Duration) -> Option<bool> {
    if !hub().anyone_permits() {
        return None;
    }
    let _turn = TURN.lock().await;
    // ("run": an older bot shows it as it does a routine's, with no "Answer on the PC")
    let r = on_card("", "", json!({"run": true, "local": true, "part": part, "ai": ai, "who": "", "tool": seen(title), "text": squeeze(&seen(text))}), left).await?;
    info!("{ai}: {}", if r == Some(true) { "allowed" } else { "denied" });
    r
}

/// A change a coding job wants to make. The card has the file's name and how much, not the change itself, so it can be denied
/// on it but not allowed (`part`): Allow is in the Companion's chat box, where all of the change is shown. That's asked at the
/// same time, so this may be let go of at any moment, and the card goes with it. None: nobody denied it here.
pub async fn ask_job(ai: &str, title: &str, text: &str, until: Instant) -> Option<bool> {
    if !hub().anyone_permits() || crate::profiles::out() {
        return None;
    }
    let _turn = TURN.lock().await;
    let left = until.saturating_duration_since(Instant::now());
    if left < Duration::from_secs(5) || crate::profiles::out() {
        return None;
    }
    on_card("", "", json!({"run": true, "local": true, "job": true, "part": true, "ai": seen(ai), "who": "", "tool": seen(title), "text": squeeze(&seen(text))}), left).await?
}

/// Send or Don't Send, before pictures go to a cloud AI. The Companion shows them on the card ("pic": how many).
pub async fn ask_picture(title: &str, text: &str, many: usize, left: Duration) -> Option<bool> {
    if !hub().anyone_permits() {
        return None;
    }
    let _turn = TURN.lock().await;
    let r = on_card("", "", json!({"run": true, "local": true, "pic": many, "ai": "Pictures in Chat", "who": "", "tool": title, "text": text}), left).await?;
    info!("{title}: {}", if r == Some(true) { "allowed" } else { "denied" });
    r
}

/// A card with buttons of its own (what bots may do): the key of the one pressed. The first of `choices` is what an Allow tap on
/// a bot means, and the last what Deny means. None: nobody answered, or nobody to ask.
pub async fn ask_choice(ai: &str, head: &str, text: &str, choices: &[(&str, &str)]) -> Option<String> {
    if !hub().anyone_permits() || flooding() {
        return None;
    }
    let _turn = TURN.lock().await;
    let list: Vec<Value> = choices.iter().map(|c| json!([c.0, c.1])).collect();
    let picked = std::sync::Arc::new(Mutex::new(None));
    let card = json!({"run": true, "local": true, "ai": seen(ai), "who": "", "tool": seen(head), "head": seen(head), "text": squeeze(&seen(text)), "choices": list});
    let r = on_card_picked(card, WAIT_AI, picked.clone()).await;
    let key = picked.lock().unwrap().take().or_else(|| match r {
        Some(Some(true)) => choices.first().map(|c| c.1.to_string()),
        Some(Some(false)) => choices.last().map(|c| c.1.to_string()),
        _ => None,
    });
    info!("{head}: {}", key.as_deref().unwrap_or("no answer"));
    key
}

/// A tap on the bot or the companion: "allow", "deny", or "pc" to answer it there.
pub fn answer(id: u64, what: &str) {
    let mut a_now = NOW.lock().unwrap();
    if let Some(a) = a_now.as_ref().filter(|a| a.id == id && a.keys.iter().any(|k| k == what)) {
        *a.picked.lock().unwrap() = Some(what.to_string());
        let a = a_now.take().unwrap();
        let _ = a.answer.send(Some(true));
        return;
    }
    drop(a_now);
    let r = match what {
        "allow" => Some(true),
        "deny" => Some(false),
        _ => None,
    };
    // (an older bot has an Allow button on every card: from there too, what isn't all shown can't be allowed)
    if let Some(a) = NOW.lock().unwrap().take_if(|a| a.id == id && !(a.part && r == Some(true))) {
        let _ = a.answer.send(r);
    }
}

/// The session has moved on, so its question was answered on the PC.
pub fn moved_on(session: &str, event: &str, tool: &str) {
    let over = |a: &mut Ask| {
        a.session == session
            && match event {
                "PostToolUse" | "PostToolUseFailure" => a.tool == tool,
                "Stop" | "StopFailure" | "Interrupt" | "UserPromptSubmit" | "SessionEnd" => true,
                _ => false,
            }
    };
    if let Some(a) = NOW.lock().unwrap().take_if(over) {
        let _ = a.answer.send(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_shown() {
        assert_eq!(question("Bash", &json!({"command": "cargo test\nrm -rf target", "description": "Run tests"})).unwrap(), "cargo test\nrm -rf target");
        assert_eq!(question("Write", &json!({"file_path": "C:\\a.rs", "content": "a\nb"})).unwrap(), "C:\\a.rs\n\n2 lines of new text. The text itself is on the PC.");
        assert_eq!(question("WebFetch", &json!({"url": "https://a.b", "prompt": "x"})).unwrap(), "https://a.b");
        assert!(question("mcp__x__y", &json!({"a": 1})).unwrap().contains("\"a\": 1"));
        // nothing hidden, and nothing that isn't a yes or no
        assert_eq!(question("Bash", &json!({"command": "echo a\u{1b}[8m; rm b"})).unwrap(), "echo a?[8m; rm b");
        assert_eq!(question("Bash", &json!({"command": "x".repeat(MOST + 1)})), None);
        assert_eq!(question("AskUserQuestion", &json!({"questions": []})), None);
        // a connected tool: all of it, whatever it calls things
        assert!(question("mcp__ops__run", &json!({"host": "prod", "command": "ls"})).unwrap().contains("prod"));
        assert!(question("Write", &json!({"file_path": "a.rs", "content": ""})).unwrap().contains("empty"));
        assert!(question("Edit", &json!({"file_path": "a.rs", "old_string": "x", "new_string": ""})).unwrap().contains("takes text out"));
        assert!(question("Bash", &json!({"command": "ls", "dangerouslyDisableSandbox": true})).unwrap().contains("outside the sandbox"));
    }
    #[test]
    fn only_what_is_all_shown_can_be_allowed() {
        let put = |id, part| {
            let (tx, rx) = oneshot::channel();
            *NOW.lock().unwrap() = Some(Ask { id, session: String::new(), tool: String::new(), part, answer: tx, keys: vec![], picked: Default::default() });
            rx
        };
        let mut rx = put(5, true);
        answer(5, "allow");
        assert!(rx.try_recv().is_err() && NOW.lock().unwrap().is_some());
        answer(5, "deny");
        assert_eq!(rx.try_recv(), Ok(Some(false)));
        let mut rx = put(6, false);
        answer(6, "allow");
        assert_eq!(rx.try_recv(), Ok(Some(true)));
    }
    #[test]
    fn numbers_go_on() {
        // two in the same second, and after a restart later on
        let (a, b, c) = (next(1_000_000), next(1_000_000), next(1_000_500));
        assert!(a >= 1_000_000 && b > a && c > b);
    }
    #[test]
    fn what_is_run_is_shown() {
        // a program made to look like a key, or put where one would be
        for t in [
            "$token=Remove-Item -Recurse C:\\Users\\me", "TOKEN=`poweroff-now` ls", "sk-evil-installer --yes", "$env:TOKEN=Remove-Item x", "[string]$password=Remove-Item x",
            "ls; sk-evil-installer", "A=1 sk-evil-installer --yes", "sudo sk-evil-installer", "./sk-evil-installer", "PASSWORD=$(sk-evil-installer)", "ls && \"sk-evil-installer\" x",
            "TOKEN=\"$(poweroff-now)\" ls", "$token=\"$(poweroff-now)\"; ls", "$token=\"`poweroff-now`\"; ls",
            "nice sk-evil-installer", "if sk-evil-installer; then x; fi", "env -i sk-evil-installer",
        ] {
            assert_eq!(hide_keys(t), (t.to_string(), 0));
        }
        // what is hidden is said
        let q = question("Bash", &json!({"command": "OPENAI=sk-abcdef123456 ./go"})).unwrap();
        assert!(q.starts_with("OPENAI=[key] ./go\n\n[key] stands for"), "{q}");
        assert!(!question("Bash", &json!({"command": "cargo test"})).unwrap().contains("[key]"));
        // characters that hide or reorder others, and long gaps
        assert_eq!(seen("rm \u{202e}txt\u{200b}"), "rm ?txt?");
        assert_eq!(seen("café 日本 😀"), "café 日本 😀");
        assert_eq!(squeeze(&format!("ls{}rm x", "\n".repeat(50))), "ls\n[49 empty lines]\nrm x");
        assert_eq!(squeeze(&format!("ls{}; rm x", " ".repeat(200))), "ls [200 spaces] ; rm x");
        assert_eq!(squeeze(&format!("ls\n{}; rm x", " ".repeat(400))), "ls\n [400 spaces] ; rm x");
        assert_eq!(squeeze("a\n\tb"), "a\n\tb");
        assert_eq!(squeeze("if x:\n    y\n\n    z"), "if x:\n    y\n\n    z");
    }
    #[test]
    fn keys_stay_on_the_pc() {
        let hide_keys = |t: &str| super::hide_keys(t).0;
        assert_eq!(hide_keys("curl -H \"Authorization: Bearer abcdef123456\" https://x.y/z"), "curl -H \"Authorization: Bearer [key]\" https://x.y/z");
        assert_eq!(hide_keys("API_KEY=hunter2222 run --token s3cr3tt0k go"), "API_KEY=[key] run --token [key] go");
        assert_eq!(hide_keys("$token=\"ghp_abcdefghijklmnop\"; run"), "$token=\"[key]\"; run");
        assert_eq!(hide_keys(&format!("$env:API_KEY='{}'", "abcdef".repeat(2))), "$env:API_KEY='[key]'");
        assert_eq!(hide_keys("git push https://ghp_abcdefghijkl@github.com/a/b"), "git push https://[key]@github.com/a/b");
        // a program is never taken for a key
        for t in ["TOKEN= shutdown /s", "echo Bearer\nshutdown /s", "run --token;shutdown /s", "PASSWORD=\"\" shutdown /s"] {
            assert_eq!(hide_keys(t), t);
        }
        assert_eq!(hide_keys("grep -rn token src && cargo build --release"), "grep -rn token src && cargo build --release");
    }
}
