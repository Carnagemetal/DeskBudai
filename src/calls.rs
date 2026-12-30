//! "On a call": which apps are using the PC's microphone right now, read from Windows' own record of
//! microphone use (the same one behind the microphone icon in the taskbar). Works for Teams, Discord,
//! Zoom and anything else, with nothing to set up. Microphone audio is never touched.

/// A readable name from Windows' key for an app: "C:#Users#me#AppData#Local#Discord#app-1.0#Discord.exe"
/// -> "Discord", "MSTeams_8wekyb3d8bbwe" -> "Teams".
pub fn app_name(key: &str) -> String {
    let last = key.rsplit('#').next().unwrap_or(key);
    let base = last.trim_end_matches(".exe").trim_end_matches(".EXE");
    let base = base.split('_').next().unwrap_or(base);
    let lower = base.to_lowercase();
    let known = [
        ("msteams", "Teams"),
        ("ms-teams", "Teams"),
        ("teams", "Teams"),
        ("discord", "Discord"),
        ("zoom", "Zoom"),
        ("slack", "Slack"),
        ("skype", "Skype"),
        ("webex", "Webex"),
        ("ciscocollabhost", "Webex"),
        ("msedge", "a browser"),
        ("chrome", "a browser"),
        ("firefox", "a browser"),
        ("obs64", "OBS"),
    ];
    for (k, v) in known {
        if lower == k || lower.ends_with(&format!(".{k}")) {
            return v.to_string();
        }
    }
    base.to_string()
}

/// Apps using the microphone now (by name, each once).
#[cfg(windows)]
pub fn in_use() -> Vec<String> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let mut out: Vec<String> = Vec::new();
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(mic) = root.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone") else {
        return out;
    };
    let me = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default();
    let mut check = |parent: &RegKey, name: &str| {
        // the desktop DeskBudai listening to you isn't a call
        if !me.is_empty() && name.to_lowercase().rsplit('#').next() == Some(me.as_str()) {
            return;
        }
        if let Ok(k) = parent.open_subkey(name) {
            let start: u64 = k.get_value("LastUsedTimeStart").unwrap_or(0);
            let stop: u64 = k.get_value("LastUsedTimeStop").unwrap_or(1);
            if start != 0 && stop == 0 {
                let n = app_name(name);
                if !out.contains(&n) {
                    out.push(n);
                }
            }
        }
    };
    for name in mic.enum_keys().flatten() {
        if name == "NonPackaged" {
            if let Ok(np) = mic.open_subkey("NonPackaged") {
                for n in np.enum_keys().flatten() {
                    check(&np, &n);
                }
            }
        } else {
            check(&mic, &name);
        }
    }
    out
}

/// For testing elsewhere: DESKBOT_TEST_MIC names a file listing the keys of apps using the mic.
#[cfg(not(windows))]
pub fn in_use() -> Vec<String> {
    let Ok(p) = std::env::var("DESKBOT_TEST_MIC") else { return vec![] };
    let mut out: Vec<String> = Vec::new();
    for l in std::fs::read_to_string(p).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()) {
        let n = app_name(l.trim());
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::app_name;
    #[test]
    fn names() {
        assert_eq!(app_name("C:#Users#me#AppData#Local#Discord#app-1.0.9#Discord.exe"), "Discord");
        assert_eq!(app_name("MSTeams_8wekyb3d8bbwe"), "Teams");
        assert_eq!(app_name("C:#Program Files#Zoom#bin#Zoom.exe"), "Zoom");
        assert_eq!(app_name("C:#Tools#Recorder.exe"), "Recorder");
    }
}
