//! The pages and buttons: putting a saved layout in order and checking a new one.

use super::*;


/// The page order and the pages, as the bot and the companion are told them.
pub(crate) fn page_messages(cfg: &Config) -> [Value; 2] {
    let l = layout_in(cfg, false);
    [json!({"t": "layout", "order": l["order"], "start": l["start"]}), json!({"t": "pages", "pages": crate::public_pages(cfg)})]
}

/// The page order for the bot: {"order": [...], "start": "..."}; the default when none is set.
pub fn layout_json(cfg: &Config) -> Value {
    match &cfg.layout {
        Some(l) => {
            let mut order = l.order.clone();
            if !l.usage_known && !order.iter().any(|o| o == "usage") {
                // a layout from before the Usage page: show it after the PC stats
                let at = order.iter().position(|o| o == "stats").map_or(0, |i| i + 1);
                order.insert(at, "usage".into());
            }
            if !l.system_known && !order.iter().any(|o| o == "system") {
                // a layout from before the bot's own stats page: show it straight after the PC stats
                let at = order.iter().position(|o| o == "stats").map_or(0, |i| i + 1);
                order.insert(at, "system".into());
            }
            tasks_page(&mut order, l.tasks_known);
            json!({"order": order, "start": if l.start == "groups" && !crate::taskgroups::any() { "face" } else { &l.start }})
        }
        None => {
            let mut order = vec!["stats".to_string(), "system".to_string(), "usage".to_string(), "code".to_string()];
            order.extend((0..cfg.pages.len()).map(|i| format!("p{i}")));
            order.push("settings".into());
            tasks_page(&mut order, false);
            json!({"order": order, "start": "face"})
        }
    }
}
/// The Task Groups page is there once there's a group: before the settings, until you've put it somewhere (or taken it off).
fn tasks_page(order: &mut Vec<String>, known: bool) {
    if !crate::taskgroups::any() {
        order.retain(|o| o != "groups");
    } else if !known && !order.iter().any(|o| o == "groups") {
        let at = order.iter().position(|o| o == "settings").unwrap_or(order.len());
        order.insert(at, "groups".into());
    }
}

/// The page order as it is in one mode. A page that's only for the other one is left out of the order, and nothing else: every
/// page keeps its number, so whatever goes by it (the idle screen, a program's page, linked screens) still means the same one.
pub(crate) fn layout_in(cfg: &Config, keyboard: bool) -> Value {
    let hidden = |id: &str| id.strip_prefix('p').and_then(|n| n.parse::<usize>().ok()).and_then(|n| cfg.pages.get(n)).is_some_and(|p| if keyboard { !p.in_keyboard() } else { !p.in_full() });
    let mut l = layout_json(cfg);
    if let Some(order) = l["order"].as_array_mut() {
        order.retain(|id| !hidden(id.as_str().unwrap_or("")));
        // (the bot takes an empty order as "show everything")
        if order.is_empty() {
            order.push("settings".into());
        }
    }
    if hidden(l["start"].as_str().unwrap_or("")) {
        l["start"] = "face".into();
    }
    l
}

/// A change to pages and buttons that belong to one screen alone: the Companion's (`at` "desktop"), or a bot's ("bot_pages"
/// and its `id`). They start as a copy of the ones all bots share.
pub(crate) fn own_pages(raw: &mut Value, at: &str, id: Option<&str>, d: &Value, shared: Value) -> Result<()> {
    let known = |mut l: Value| {
        l["usage_known"] = json!(true);
        l["system_known"] = json!(true);
        l["tasks_known"] = json!(crate::taskgroups::any());
        l
    };
    let all = raw.get("pages").cloned().unwrap_or(json!([]));
    let own = match id {
        Some(id) => &mut raw[at][id],
        None => &mut raw[at],
    };
    if let Some(b) = d["own_pages"].as_bool() {
        own["own_pages"] = json!(b);
        if b && !own["pages"].is_array() {
            own["pages"] = all;
            own["layout"] = known(shared);
        }
    }
    if let Some(p) = d.get("pages") {
        check_pages(p)?;
        own["pages"] = p.clone();
    }
    if d.get("pages").is_some() || d.get("layout").is_some() {
        let n = own["pages"].as_array().map_or(0, |a| a.len());
        let l = d.get("layout").cloned().unwrap_or_else(|| own["layout"].clone());
        if !l.is_null() {
            own["layout"] = known(check_layout(&l, n)?);
        }
    }
    Ok(())
}

pub(crate) fn check_pages(p: &Value) -> Result<()> {
    let pages = p.as_array().ok_or_else(|| anyhow!("pages must be a list"))?;
    if pages.len() > 12 {
        bail!("at most 12 button pages");
    }
    let mut ids = std::collections::HashSet::new();
    for pg in pages {
        let title = pg["title"].as_str().unwrap_or("");
        if title.trim().is_empty() || title.chars().count() > 24 {
            bail!("each page needs a title of up to 24 characters");
        }
        let buttons = pg["buttons"].as_array().ok_or_else(|| anyhow!("page \"{title}\" has no button list"))?;
        if buttons.len() > 6 {
            bail!("page \"{title}\" has more than 6 buttons (the screen shows 6)");
        }
        check_buttons(buttons, &mut ids, 0)?;
        if pg.get("show_in").is_some_and(|m| !["both", "full", "keyboard"].contains(&m.as_str().unwrap_or(""))) {
            bail!("page \"{title}\" can show in both modes, only Full Mode or only Keyboard Mode");
        }
        if let Some(a) = pg.get("apps").filter(|a| !a.is_null()) {
            let a = a.as_array().ok_or_else(|| anyhow!("a page's apps must be a list"))?;
            if a.len() > 12 || a.iter().any(|x| x.as_str().is_none_or(|x| x.trim().is_empty() || x.len() > 80)) {
                bail!("page \"{title}\": up to 12 apps, each a program name like spotify.exe");
            }
        }
    }
    Ok(())
}

/// A page's buttons, and those in its folders: a folder shows Back and up to 5 buttons, and folders
/// go 3 deep at most.
pub(crate) fn check_buttons(buttons: &[Value], ids: &mut std::collections::HashSet<String>, depth: usize) -> Result<()> {
    for b in buttons {
        let id = b["id"].as_str().unwrap_or("");
        let label = b["label"].as_str().unwrap_or("");
        if id.is_empty() || id.len() > 32 || !ids.insert(id.to_string()) {
            bail!("every button needs its own id");
        }
        if label.trim().is_empty() || label.chars().count() > 40 {
            bail!("each button needs a label of up to 40 characters");
        }
        if b["action"]["type"] == "folder" {
            if depth >= 3 {
                bail!("folder \"{label}\": folders go 3 deep at most");
            }
            let inner = b["action"]["buttons"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            if inner.len() > 5 {
                bail!("folder \"{label}\" has more than 5 buttons (the bot shows Back and 5)");
            }
            check_buttons(inner, ids, depth + 1)?;
        }
    }
    Ok(())
}

/// Keep only page names the bot knows; the face isn't in the list (it is always first).
pub(crate) fn check_layout(l: &Value, pages: usize) -> Result<Value> {
    let valid = |id: &str| match id {
        "stats" | "system" | "usage" | "music" | "code" | "day" | "nas" | "weather" | "notes" | "groups" | "settings" => true,
        p => p.strip_prefix('p').and_then(|n| n.parse::<usize>().ok()).is_some_and(|n| n < pages),
    };
    let mut order: Vec<String> = Vec::new();
    for id in l["order"].as_array().ok_or_else(|| anyhow!("layout needs an order"))? {
        let id = id.as_str().unwrap_or("");
        if valid(id) && !order.iter().any(|o| o == id) {
            order.push(id.to_string());
        }
    }
    if !order.iter().any(|o| o == "settings") {
        order.push("settings".into());
    }
    let start = l["start"].as_str().unwrap_or("face");
    let start = if start == "face" || order.iter().any(|o| o == start) { start } else { "face" };
    Ok(json!({"order": order, "start": start}))
}
