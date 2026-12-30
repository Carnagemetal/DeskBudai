//! The AI controlling the bot and the PC from a spoken request ("make the screen dimmer and show me
//! my stats"). The AI is told what it can do; it adds one line per action to its answer, like
//! `[[do: brightness 40]]`. Those lines are taken out of the answer (never shown or spoken) and
//! carried out here: pages, the bot's volume and brightness, the wake word and the face's mood on the
//! bot, and everything the voice commands do on the PC (timers, volume, media, apps, buttons,
//! lights). Buttons that ask for a second tap are never pressed this way.

use serde_json::json;

/// What the AI is told it can do (added to spoken questions when this is on).
pub fn hint(page_titles: &[String]) -> String {
    let pictures = if crate::app::HUB.get().is_some_and(|h| h.cfg().comfy.on) { "; make a picture with ComfyUI on this PC: picture <square|wide|tall> <a description of it>" } else { "" };
    let mut pages = String::from("face, pc stats, bot stats, ai usage, sessions, now playing, my day, server, settings");
    for t in page_titles {
        pages.push_str(", ");
        pages.push_str(t);
    }
    format!(
        " (You can also control the desk bot and this PC, but only when the user asks for it: end your answer with one line per action, like [[do: show bot stats]]. \
Actions: show <page> (pages: {pages}); bot volume <0-100>; brightness <0-100>; wake word on|off; \
mood <happy|love|laugh|wow|wink|curious|sleepy|sad|dizzy|angry|yawn> (the face reacts for a few seconds; one now and then when it fits is fine); \
and PC commands: set a <N> minute timer (called <name>), stop the timer, set the volume to <N>, volume up, volume down, mute, mute my microphone, pause, play, next song, previous song, like this song, shuffle, what's playing, lock the computer, turn the screens off, open <app>, close <app>, press <button>, turn on <device>, turn off <device>, remind me to <what> at <time> (or in <N> minutes, or tomorrow at <time>), start a focus session, focus for <N> minutes, pause focus, resume focus, skip the break, stop the focus session, meeting mode on, meeting mode off, tick off <reminder>, celebrate (confetti and a cheer, for good news), what's my day like, what's my next meeting{pictures}; \
and to open a web page in the user's browser: open <full https address>, using a site's real address, or https://www.google.com/search?q=<words> when you aren't sure of it. \
You can also give a web address in an answer: write it in full (https://...), and the user can click it; it's never read out. \
To save a new Word or text document on the user's Desktop, write [[doc: name.docx]] on a line, then the document's words, then [[/doc]] on its own line (documents/name.docx puts it in their Documents folder). \
DeskBudai itself asks the user for permission when it's needed, so never say you lack permission or can't do something in this list: just add the line, and don't say it's done before they've allowed it. \
Things you really can't do, whatever the settings: type or click inside other apps, send email or messages outside this home, delete their files. Say so plainly and offer what you can do instead. \
After actions, keep the spoken answer short, like \"Done, it's dimmer now.\")"
    )
}

/// Takes the `[[do: ...]]` lines out of an answer: (the answer without them, the actions).
pub fn take(answer: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(answer.len());
    let mut acts = Vec::new();
    let mut rest = answer;
    while let Some(i) = rest.find("[[") {
        let Some(j) = rest[i..].find("]]") else { break };
        let inner = rest[i + 2..i + j].trim();
        let lower = inner.to_ascii_lowercase();
        // a new document: its words run to [[/doc]]
        if let Some(name) = lower.strip_prefix("doc:") {
            let name = inner[inner.len() - name.len()..].trim();
            let body = &rest[i + j + 2..];
            if let Some(end) = body.to_ascii_lowercase().find("[[/doc]]") {
                out.push_str(&rest[..i]);
                if acts.len() < 8 {
                    acts.push(format!("{DOC}{name}\n{}", body[..end].trim_matches(['\n', '\r'])));
                }
                rest = &body[end + "[[/doc]]".len()..];
                continue;
            }
        }
        if let Some(a) = lower.strip_prefix("do:").or_else(|| lower.strip_prefix("do ")) {
            out.push_str(&rest[..i]);
            let a = inner[inner.len() - a.len()..].trim();
            if !a.is_empty() && acts.len() < 8 {
                acts.push(a.to_string());
            }
        } else {
            out.push_str(&rest[..i + j + 2]);
        }
        rest = &rest[i + j + 2..];
    }
    out.push_str(rest);
    // tidy the blank lines the action lines leave behind
    let mut tidy: Vec<&str> = Vec::new();
    for l in out.lines() {
        if l.trim().is_empty() && tidy.last().is_some_and(|p| p.trim().is_empty()) {
            continue;
        }
        tidy.push(l);
    }
    (tidy.join("\n").trim().to_string(), acts)
}

/// How an action that is a new document starts (the AI's one-line actions can't start so).
pub const DOC: &str = "\u{1}doc:";

/// The moods as the bot numbers them (face::Mood).
const MOODS: [&str; 12] = ["neutral", "happy", "wow", "angry", "sad", "sleepy", "love", "laugh", "curious", "wink", "yawn", "dizzy"];

/// A mood by its name, as the bot numbers it.
pub fn mood(name: &str) -> Option<usize> {
    MOODS.iter().position(|m| *m == name)
}

/// What to tell the bot for an action on the bot itself, or None for a PC command.
/// A web address the AI or a click asks to be opened: only an ordinary one, of a site on the internet.
pub fn web_address(t: &str) -> Option<&str> {
    let t = t.trim().trim_matches(['<', '>', '"', '`']);
    let rest = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next()?;
    let name = host.split(':').next()?;
    let ok = t.len() <= 2000
        && !t.chars().any(|c| c.is_whitespace() || c.is_control() || "\"'<>\\^`{}|".contains(c))
        && !host.contains('@')
        && name.contains('.')
        && !name.starts_with('.')
        && !name.ends_with('.')
        && name.chars().any(|c| c.is_alphabetic()) // not a bare number: that's something on your own network
        && !name.ends_with(".local")
        && !name.ends_with(".localhost")
        && name != "localhost"
        && !name.ends_with(".internal")
        // read as a browser reads it: 0xc0.0xa8.1.1 and 192.168.257 are numbers too
        && reqwest::Url::parse(t).ok().and_then(|u| u.host_str().map(|h| !h.starts_with('[') && h.parse::<std::net::Ipv4Addr>().is_err())) == Some(true);
    ok.then_some(t)
}

pub fn bot_message(action: &str, page_titles: &[String]) -> Option<Result<serde_json::Value, String>> {
    let a = action.trim().trim_end_matches('.').to_ascii_lowercase();
    let num = |s: &str| s.trim().trim_end_matches('%').parse::<f64>().ok().map(|n| n.clamp(0.0, 100.0).round() as u8);
    if let Some(p) = a.strip_prefix("show ").or_else(|| a.strip_prefix("go to ")) {
        let p = p.trim().trim_start_matches("the ").trim_end_matches(" page").trim();
        let id = match p {
            "face" | "the face" => Some("face".to_string()),
            "pc stats" | "stats" | "pc" => Some("stats".into()),
            "bot stats" | "system" | "system stats" | "deskbudai" => Some("system".into()),
            "ai usage" | "usage" => Some("usage".into()),
            "sessions" | "active sessions" => Some("code".into()),
            "now playing" | "music" | "spotify" => Some("music".into()),
            "my day" | "day" | "calendar" => Some("day".into()),
            "weather" | "forecast" => Some("weather".into()),
            "notes" | "my notes" | "to do list" => Some("notes".into()),
            "server" | "nas" | "truenas" => Some("nas".into()),
            "settings" => Some("settings".into()),
            _ => page_titles.iter().position(|t| t.eq_ignore_ascii_case(p)).map(|i| format!("p{i}")),
        };
        return Some(id.map(|id| json!({"t": "show", "page": id})).ok_or(format!("there's no page called {p}")));
    }
    if let Some(n) = a.strip_prefix("bot volume ") {
        return Some(num(n).map(|v| json!({"t": "set", "volume": v})).ok_or("bot volume needs a number".into()));
    }
    if let Some(n) = a.strip_prefix("brightness ").or_else(|| a.strip_prefix("bot brightness ")) {
        return Some(num(n).map(|v| json!({"t": "set", "brightness": v.max(5)})).ok_or("brightness needs a number".into()));
    }
    if let Some(on) = a.strip_prefix("wake word ") {
        return Some(match on.trim() {
            "on" => Ok(json!({"t": "set", "wake_word": true})),
            "off" => Ok(json!({"t": "set", "wake_word": false})),
            _ => Err("wake word on or off".into()),
        });
    }
    if let Some(m) = a.strip_prefix("mood ") {
        return Some(MOODS.iter().position(|x| *x == m.trim()).map(|i| json!({"t": "mood", "mood": i, "ms": 3500})).ok_or(format!("no mood called {m}")));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_addresses() {
        for ok in ["https://www.bbc.co.uk/weather", "http://example.com", "https://www.google.com/search?q=walks+in+wales&hl=en"] {
            assert_eq!(web_address(ok), Some(ok));
        }
        for no in [
            "file:///C:/x.exe", "calc.exe", "javascript:alert(1)", "https://localhost/x", "http://192.168.1.1/", "https://a b.com", "https://me@evil.com",
            "https://x.com/\" & calc", "ms-settings:privacy", "https://",
            // a name that would resolve to this PC on many systems, same as plain "localhost"
            "https://app.localhost/x", "https://bridge.internal/x", "https://foo.localhost:8767/api/quit",
            // numbers in other clothes
            "http://0xc0.0xa8.1.1/", "http://0x7f.1/", "http://192.168.0x101/", "http://\u{ff11}92.168.1.1/",
        ] {
            assert_eq!(web_address(no), None, "{no}");
        }
    }
    #[test]
    fn takes_actions() {
        let (t, a) = take("Done, it's dimmer now.\n\n[[do: brightness 40]]\n[[do: show bot stats]]");
        assert_eq!(t, "Done, it's dimmer now.");
        assert_eq!(a, vec!["brightness 40", "show bot stats"]);
        let (t, a) = take("No actions [[here]] at all.");
        assert_eq!((t.as_str(), a.len()), ("No actions [[here]] at all.", 0));
        let titles = vec!["Media".to_string(), "Work".to_string()];
        assert_eq!(bot_message("show work", &titles).unwrap().unwrap(), json!({"t": "show", "page": "p1"}));
        assert_eq!(bot_message("Show the bot stats page.", &titles).unwrap().unwrap(), json!({"t": "show", "page": "system"}));
        assert_eq!(bot_message("brightness 40%", &titles).unwrap().unwrap(), json!({"t": "set", "brightness": 40}));
        assert_eq!(bot_message("mood love", &titles).unwrap().unwrap(), json!({"t": "mood", "mood": 6, "ms": 3500}));
        assert!(bot_message("show nowhere", &titles).unwrap().is_err());
        assert!(bot_message("set a 10 minute timer", &titles).is_none());
    }
}
