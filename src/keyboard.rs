//! Keyboard Mode: away from home the bot can be a USB keyboard by itself, with no Wi-Fi and no DeskBudai app. This works
//! out what each button would type, as the USB codes the bot keeps (`Stroke` in the bot's model.rs reads them). A button
//! with nothing to type is greyed on the bot, and in the app's preview.
//!
//! Left out: anything the PC does, and shortcuts for one program, as only the PC can bring that program to the front.

use crate::*;

#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct KeyboardCfg {
    /// allowed: the bot offers it, and keeps its buttons
    pub(crate) on: bool,
}

/// What this button types, or "" when it needs the PC.
pub(crate) fn typed(a: &Action) -> String {
    match a {
        Action::Key { keys, app, .. } if app.trim().is_empty() => combo(keys).unwrap_or_default(),
        Action::Lock => combo("win+l").unwrap_or_default(),
        // (each press is 2% on Windows)
        Action::Volume { step } if *step != 0 => media(if *step > 0 { 0xE9 } else { 0xEA }, (step.unsigned_abs() / 2).clamp(1, 50)),
        _ => String::new(),
    }
}
fn media(code: u16, times: u32) -> String {
    format!("c{code:04x}x{times}")
}

/// A shortcut as USB codes. None if a key isn't known, or there are more than six at once besides Ctrl, Shift, Alt and Win.
fn combo(combo: &str) -> Option<String> {
    let names: Vec<String> = combo.split('+').map(|k| k.trim().to_lowercase()).collect();
    if let [one] = names.as_slice() {
        let code = match one.as_str() {
            "playpause" => 0xCD,
            "nexttrack" => 0xB5,
            "prevtrack" => 0xB6,
            "mediastop" | "stop" => 0xB7,
            "volumeup" => 0xE9,
            "volumedown" => 0xEA,
            "volumemute" => 0xE2,
            _ => 0,
        };
        if code != 0 {
            return Some(media(code, 1));
        }
    }
    let (mut mods, mut keys) = (0u8, Vec::new());
    for n in &names {
        match n.as_str() {
            "ctrl" | "control" => mods |= 1,
            "shift" => mods |= 2,
            "alt" => mods |= 4,
            "win" | "super" | "cmd" | "meta" => mods |= 8,
            // Shift and =, as on a UK or US keyboard
            "plus" => {
                mods |= 2;
                keys.push(0x2E);
            }
            n => keys.push(key(n)?),
        }
    }
    if keys.is_empty() && mods == 0 || keys.len() > 6 {
        return None;
    }
    // (a modifier by itself, such as Win for the Start menu, is still a press)
    keys.resize(keys.len().max(1), 0);
    Some(keys.iter().fold(format!("k{mods:02x}"), |s, k| s + &format!("{k:02x}")))
}

/// One key's USB code, by where it is on a UK or US keyboard.
fn key(n: &str) -> Option<u8> {
    let b = n.as_bytes();
    Some(match n {
        "enter" | "return" => 0x28,
        "esc" | "escape" => 0x29,
        "backspace" => 0x2A,
        "tab" => 0x2B,
        "space" => 0x2C,
        "minus" | "-" => 0x2D,
        "=" => 0x2E,
        "[" => 0x2F,
        "]" => 0x30,
        ";" => 0x33,
        "'" => 0x34,
        "`" => 0x35,
        "," => 0x36,
        "." => 0x37,
        "/" => 0x38,
        "printscreen" | "prtsc" => 0x46,
        "insert" | "ins" => 0x49,
        "home" => 0x4A,
        "pageup" | "pgup" => 0x4B,
        "delete" | "del" => 0x4C,
        "end" => 0x4D,
        "pagedown" | "pgdn" => 0x4E,
        "right" => 0x4F,
        "left" => 0x50,
        "down" => 0x51,
        "up" => 0x52,
        "num/" => 0x54,
        "num*" => 0x55,
        "numminus" => 0x56,
        "numplus" => 0x57,
        "num0" => 0x62,
        "num." => 0x63,
        _ if b.len() == 1 && b[0].is_ascii_lowercase() => b[0] - b'a' + 0x04,
        "0" => 0x27,
        _ if b.len() == 1 && b[0].is_ascii_digit() => b[0] - b'1' + 0x1E,
        _ if b.len() == 4 && n.starts_with("num") && b[3].is_ascii_digit() => b[3] - b'1' + 0x59,
        _ => match n.strip_prefix('f')?.parse::<u8>().ok()? {
            f @ 1..=12 => 0x3A + f - 1,
            _ => return None,
        },
    })
}

/// For the app's page: whether it's allowed, and the bot's buttons that work in it (a folder does if anything in it does).
pub(crate) fn state(cfg: &Config) -> Value {
    fn walk(list: &[Button], out: &mut Vec<String>) -> bool {
        let mut any = false;
        for b in list.iter().take(6) {
            let works = match &b.action.kind {
                Action::Folder { buttons } => walk(buttons, out),
                a => !typed(a).is_empty(),
            };
            if works {
                out.push(b.id.clone());
            }
            any |= works;
        }
        any
    }
    let mut works = Vec::new();
    for p in &cfg.pages {
        walk(&p.buttons, &mut works);
    }
    json!({"on": cfg.keyboard.on, "works": works})
}

/// The pages for one bot: with what the buttons type if Keyboard Mode is allowed. Not for a bot that mayn't change the PC:
/// plugged into it, it could then do so after all.
pub(crate) fn pages_for(cfg: &Config, id: &str) -> Value {
    told(cfg, cfg.keyboard.on && crate::bots::live(id).is_some_and(|b| b.pc))
}
/// "pages": all of them. "away": whether Keyboard Mode is allowed. "kept": the page order to keep for it, as the usual one
/// ("layout") is Full Mode's. Firmware from before "kept" keeps the usual one.
fn told(cfg: &Config, on: bool) -> Value {
    let pages: Vec<_> = cfg.pages.iter().map(|p| json!({"title": p.title, "buttons": crate::public_buttons(&p.buttons, 0, on)})).collect();
    json!({"pages": pages, "away": on, "kept": if on { crate::app::layout_in(cfg, true) } else { Value::Null }})
}

/// Why a button does nothing in Keyboard Mode, in a few words, or "" when it works. `a` is its action as the app's page has
/// it, which for a ready-made folder means buttons with no ids yet.
fn why_not(a: &Value) -> String {
    if a["type"] == "folder" {
        let works = a["buttons"].as_array().is_some_and(|l| l.iter().take(6).any(|b| why_not(&b["action"]).is_empty()));
        return if works { String::new() } else { "Nothing in it works".into() };
    }
    let Ok(kind) = serde_json::from_value::<Action>(a.clone()) else { return "Needs your PC".into() };
    if !typed(&kind).is_empty() {
        return String::new();
    }
    match kind {
        Action::Key { app, .. } if !app.trim().is_empty() => {
            let app = app.trim().to_lowercase();
            let name = [("ms-teams", "Teams"), ("teams", "Teams"), ("zoom", "Zoom"), ("spotify", "Spotify"), ("code", "VS Code"), ("winword", "Word"), ("excel", "Excel"), ("powerpnt", "PowerPoint"), ("outlook", "Outlook"), ("photoshop", "Photoshop")];
            return format!("Only for {}", name.iter().find(|(a, _)| app.starts_with(a)).map_or("one program", |x| x.1));
        }
        Action::Key { keys, .. } if keys.trim().is_empty() => "No shortcut yet",
        Action::Key { .. } => "Not on a USB keyboard",
        Action::Teams { .. } => "Only for Teams",
        Action::HomeAssistant { .. } => "Needs Home Assistant",
        Action::Spotify { .. } => "Needs Spotify",
        Action::Discord { .. } => "Needs Discord",
        Action::Obs { .. } => "Needs OBS Studio",
        Action::Timer { .. } | Action::Focus | Action::TaskGroup { .. } | Action::Day { .. } | Action::Studio | Action::Celebrate { .. } => "Needs the app",
        Action::Claude { .. } | Action::AiClip { .. } | Action::ScreenAsk { .. } | Action::NextAi | Action::ResetChat => "Needs your AI",
        _ => "Needs your PC",
    }
    .into()
}
/// The app's page asks about many actions at once (every ready-made button, and those on the pages), so the rule is only here.
pub(crate) async fn post_works(axum::Json(v): axum::Json<Value>) -> axum::Json<Value> {
    axum::Json(json!(v["actions"].as_array().into_iter().flatten().map(why_not).collect::<Vec<_>>()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cfg(v: Value) -> Config {
        serde_json::from_value(v).unwrap()
    }
    fn three(order: Value, start: &str) -> Config {
        let b = |id: &str| json!([{"id": id, "label": "Copy", "action": {"type": "key", "keys": "ctrl+c"}}]);
        cfg(json!({"token": "x", "pages": [
            {"title": "Presenting", "buttons": b("a"), "show_in": "keyboard"}, {"title": "Work", "buttons": b("b")}, {"title": "Home", "buttons": b("c"), "show_in": "full"}, {"title": "Media", "buttons": b("d"), "show_in": "both"}
        ], "layout": {"order": order, "start": start, "usage_known": true, "system_known": true}}))
    }
    #[test]
    fn pages_follow_the_mode() {
        let c = three(json!(["stats", "p2", "p0", "p1", "p3", "settings"]), "p0");
        let full = crate::app::layout_in(&c, false);
        assert_eq!(full, json!({"order": ["stats", "p2", "p1", "p3", "settings"], "start": "face"}));
        let t = told(&c, true);
        assert_eq!(t["kept"], json!({"order": ["stats", "p0", "p1", "p3", "settings"], "start": "p0"}));
        // every page is still sent, in its place, so no number moves
        assert_eq!(t["pages"].as_array().unwrap().iter().map(|p| p["title"].as_str().unwrap()).collect::<Vec<_>>(), ["Presenting", "Work", "Home", "Media"]);
        assert_eq!((&t["away"], &t["pages"][0]["buttons"][0]["keys"]), (&json!(true), &json!("k0106")));
        // not allowed: nothing to keep, and no keys
        let t = told(&c, false);
        assert_eq!((&t["away"], &t["kept"], &t["pages"][0]["buttons"][0]["keys"]), (&json!(false), &Value::Null, &Value::Null));
        // the app's page still has all of them, and the start page that was chosen
        assert_eq!(crate::app::layout_json(&c), json!({"order": ["stats", "p2", "p0", "p1", "p3", "settings"], "start": "p0"}));
        // a page for Full Mode as the start page
        assert_eq!(crate::app::layout_in(&three(json!(["p2", "settings"]), "p2"), true), json!({"order": ["settings"], "start": "face"}));
        // never empty: the bot would show every page
        assert_eq!(crate::app::layout_in(&three(json!(["p0"]), "face"), false)["order"], json!(["settings"]));
        // the Companion goes by Full Mode's, and so does a program's page
        assert_eq!(crate::app::page_messages(&c.for_desk())[0]["order"], full["order"]);
    }
    #[test]
    fn a_programs_page_and_a_bots_own() {
        let mut c = three(json!(["p0", "p1"]), "face");
        for i in [0, 3] {
            c.pages[i].apps = vec!["powerpnt.exe".into()];
        }
        assert_eq!(crate::page_for_app(&c, "powerpnt.exe"), "p3");
        // one with pages of its own goes by those
        let own = cfg(json!({"token": "x", "pages": [{"title": "A", "buttons": []}], "bot_pages": {"k": {"own_pages": true, "pages": [{"title": "B", "buttons": [], "show_in": "keyboard"}, {"title": "C", "buttons": []}]}}})).for_bot("k");
        assert_eq!(crate::app::layout_in(&own, false)["order"], json!(["stats", "system", "usage", "code", "p1", "settings"]));
        assert_eq!(told(&own, true)["kept"]["order"], json!(["stats", "system", "usage", "code", "p0", "p1", "settings"]));
    }
    #[test]
    fn settings_from_before_show_in_both() {
        let old = cfg(json!({"token": "x", "pages": [{"title": "Media", "buttons": []}, {"title": "Odd", "buttons": [], "show_in": "something newer"}]}));
        assert!(old.pages.iter().all(|p| p.in_full() && p.in_keyboard()));
        for k in [false, true] {
            assert_eq!(crate::app::layout_in(&old, k), crate::app::layout_json(&old));
        }
        let ok = |m: Value| crate::app::check_pages(&json!([{"title": "A", "buttons": [], "show_in": m}])).is_ok();
        assert!(["both", "full", "keyboard"].iter().all(|m| ok(json!(m))) && !ok(json!("desk")) && !ok(json!(1)));
        assert!(crate::app::check_pages(&json!([{"title": "A", "buttons": []}])).is_ok());
    }
    #[test]
    fn why_a_button_does_nothing() {
        for (a, is) in [
            (json!({"type": "key", "keys": "ctrl+c"}), ""),
            (json!({"type": "lock"}), ""),
            (json!({"type": "key", "keys": "ctrl+shift+m", "app": "ms-teams"}), "Only for Teams"),
            (json!({"type": "key", "keys": "f5", "app": "cubase"}), "Only for one program"),
            (json!({"type": "key", "keys": "f13"}), "Not on a USB keyboard"),
            (json!({"type": "key", "keys": ""}), "No shortcut yet"),
            (json!({"type": "home_assistant", "entity": "light.desk"}), "Needs Home Assistant"),
            (json!({"type": "timer", "minutes": 25}), "Needs the app"),
            (json!({"type": "mic_mute"}), "Needs your PC"),
            (json!({"type": "nonsense"}), "Needs your PC"),
            (json!({"type": "folder", "buttons": [{"label": "x", "action": {"type": "mic_mute"}}, {"label": "y", "action": {"type": "lock"}}]}), ""),
            (json!({"type": "folder", "buttons": []}), "Nothing in it works"),
        ] {
            assert_eq!(why_not(&a), is, "{a}");
        }
    }
    #[test]
    fn what_buttons_type() {
        let k = |keys: &str, app: &str| typed(&Action::Key { keys: keys.into(), toast: String::new(), app: app.into() });
        for (keys, is) in [
            ("ctrl+c", "k0106"),
            ("Ctrl + Shift + Esc", "k0329"),
            ("win+shift+s", "k0a16"),
            ("win", "k0800"),
            ("alt+f4", "k043d"),
            ("f12", "k0045"),
            ("ctrl+0", "k0127"),
            ("ctrl+1", "k011e"),
            ("num5", "k005d"),
            ("num1", "k0059"),
            ("num9", "k0061"),
            ("ctrl+plus", "k032e"),
            ("playpause", "c00cdx1"),
            ("volumemute", "c00e2x1"),
        ] {
            assert_eq!(k(keys, ""), is, "{keys}");
        }
        // not known, more than six, a media key held with others, a program's own
        for keys in ["ctrl+é", "f13", "a+b+c+d+e+f+g", "ctrl+playpause", "", "ctrl+#"] {
            assert_eq!(k(keys, ""), "", "{keys}");
        }
        assert_eq!(k("ctrl+shift+m", "ms-teams"), "");
        assert_eq!(typed(&Action::Lock), "k080f");
        assert_eq!((typed(&Action::Volume { step: 10 }), typed(&Action::Volume { step: -1 }), typed(&Action::Volume { step: 0 })), ("c00e9x5".into(), "c00eax1".into(), String::new()));
        assert!([Action::MicMute, Action::Restart, Action::Shutdown, Action::ResetChat, Action::Spotify { cmd: "next".into(), uri: String::new() }].iter().all(|a| typed(a).is_empty()));
    }
}
