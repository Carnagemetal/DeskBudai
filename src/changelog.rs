//! CHANGELOG.md: what changed in each version, for the app and for the bot's firmware.
//!
//! Each version is a "## [x.y.z] - date" heading with "### App" and "### Firmware" parts. The
//! update check shows every version between the one here and the newest, and the release build
//! puts a version's part on its GitHub release.

use std::path::PathBuf;

use crate::update::parse_version;

/// One version's entry.
pub struct Entry {
    pub version: String,
    pub date: String,
    pub app: String,
    pub firmware: String,
}

pub fn parse(text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut part = "";
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            // "## [0.3.0] - 2026-12-21"
            let version = h.split(']').next().unwrap_or("").trim_start_matches('[').trim().to_string();
            let date = h.split(" - ").nth(1).unwrap_or("").trim().to_string();
            if parse_version(&version).is_some() {
                out.push(Entry { version, date, app: String::new(), firmware: String::new() });
                part = "";
            }
            continue;
        }
        if let Some(h) = line.strip_prefix("### ") {
            part = if h.to_lowercase().starts_with("firmware") { "fw" } else if h.to_lowercase().starts_with("app") { "app" } else { "" };
            continue;
        }
        let Some(e) = out.last_mut() else { continue };
        let target = match part {
            "fw" => &mut e.firmware,
            "app" => &mut e.app,
            _ => continue,
        };
        if !line.trim().is_empty() || !target.is_empty() {
            target.push_str(line);
            target.push('\n');
        }
    }
    for e in &mut out {
        e.app = e.app.trim().to_string();
        e.firmware = e.firmware.trim().to_string();
    }
    out
}

/// The changes after `from` up to and including `to`, newest first, as text for the app.
/// `part` is "app", "firmware" or "all".
pub fn between(text: &str, from: &str, to: Option<&str>, part: &str) -> String {
    let (Some(lo), hi) = (parse_version(from), to.and_then(parse_version)) else { return String::new() };
    let mut s = String::new();
    for e in parse(text) {
        let Some(v) = parse_version(&e.version) else { continue };
        if v <= lo || hi.is_some_and(|h| v > h) {
            continue;
        }
        let mut body = String::new();
        if part != "firmware" && !e.app.is_empty() {
            body.push_str(&format!("App:\n{}\n", e.app));
        }
        if part != "app" && !e.firmware.is_empty() {
            body.push_str(&format!("Firmware:\n{}\n", e.firmware));
        }
        if !body.is_empty() {
            s.push_str(&format!("{}{}\n{}\n", e.version, if e.date.is_empty() { String::new() } else { format!(" ({})", e.date) }, body));
        }
    }
    s.trim().to_string()
}

/// CHANGELOG.md here: next to the app (the download) or in the project folder (from source).
pub fn local() -> Option<String> {
    let mut places: Vec<PathBuf> = Vec::new();
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
        places.push(d.join("CHANGELOG.md"));
    }
    places.push(crate::app::bridge_dir().join("CHANGELOG.md"));
    places.into_iter().find_map(|p| std::fs::read_to_string(p).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "# Changelog\n\n## [0.3.0] - 2026-12-21\n### App\n- new app thing\n### Firmware\n- new fw thing\n\n## [0.2.0] - 2026-12-20\n### App\n- older app\n### Firmware\n- older fw\n\n## [0.1.0] - 2026-12-19\n### App\n- first\n";
    #[test]
    fn sections() {
        let e = parse(T);
        assert_eq!(e.len(), 3);
        assert_eq!(e[0].firmware, "- new fw thing");
        let b = between(T, "0.1.0", None, "all");
        assert!(b.contains("new app thing") && b.contains("older fw") && !b.contains("first"));
        let f = between(T, "0.2.0", Some("0.3.0"), "firmware");
        assert!(f.contains("new fw thing") && !f.contains("new app thing") && !f.contains("older"));
    }
}
