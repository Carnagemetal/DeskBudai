//! Security posture: a quick self-check of the main protections, shown in Settings and Updates.
//! It runs on boot, answers the "Security Posture" banner, and a background watch warns on the PC
//! if a control slips (for example the network becoming Public, or a second device appearing).

use std::net::IpAddr;
use std::sync::Mutex;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

use serde_json::{Value, json};

use crate::app::{self, hub};

/// The Windows network category of the active connection ("Private"/"Public"/...), as last read.
/// None until the first check, or where it can't be read (not Windows).
static NET: Mutex<Option<String>> = Mutex::new(None);
/// The overall state ("ok"/"warn"/"bad") at the last watch, so a slip can be spotted and told once.
static LAST_OVERALL: Mutex<Option<String>> = Mutex::new(None);

/// What a try at this PC's own network address found.
#[derive(Default)]
struct Reach {
    /// the PC's address on the network; none: not on one, or not tried yet
    ip: Option<IpAddr>,
    /// what answered there, though it's only for this PC
    open: Vec<&'static str>,
}
static REACH: Mutex<Reach> = Mutex::new(Reach { ip: None, open: Vec::new() });

struct Item {
    id: &'static str,
    label: &'static str,
    state: &'static str, // "ok" | "warn" | "bad"
    note: String,
}

fn pins(count: usize, none: &[String], free: &[String]) -> (&'static str, String) {
    if !none.is_empty() {
        ("warn", format!("No PIN yet: {}. DeskBudai asks for one the next time that profile is opened.", none.join(", ")))
    } else if free.is_empty() {
        ("ok", if count == 1 { "Your profile has a PIN, and signing in asks for it." } else { "Every profile has a PIN, and signing in asks for it." }.into())
    } else if count == 1 {
        ("ok", "Your PIN isn't asked for when signing in, so anyone who uses this computer can open your profile and use your bot. You can change that under Profiles.".into())
    } else {
        ("warn", format!("Signing in doesn't ask for a PIN: {}. Anyone who uses this computer can open that profile and use its bot. You can change that under Profiles.", free.join(", ")))
    }
}

fn on_lock(who: &[String], hears: bool) -> (&'static str, String) {
    if who.is_empty() {
        ("ok", "Nobody has this switched on. It's under Profiles, for each one.".into())
    } else if hears {
        ("ok", format!("Switched on for {}, and Windows is telling DeskBudai when it locks.", who.join(", ")))
    } else {
        ("warn", format!("Switched on for {}, but it can't work: DeskBudai isn't being told when Windows locks. It needs the icon by the clock, so switch that on and restart DeskBudai.", who.join(", ")))
    }
}

fn reach_says(r: &Reach, turned_away: u32) -> (&'static str, String) {
    if !r.open.is_empty() {
        return ("bad", format!("Other devices on your network can reach {}, which should only answer this PC. Restart DeskBudai, and check nothing on this PC is forwarding it.", r.open.join(" and ")));
    }
    let Some(ip) = r.ip else {
        return ("warn", "This PC isn't on a network, or its address couldn't be read, so this couldn't be tried.".into());
    };
    if !crate::link::allowed_peer(ip) {
        return ("warn", "This PC has a public internet address, so the bot link relies on its encryption and the Windows firewall alone. Put the PC behind a router if you can.".into());
    }
    let mut t = "Tried just now: the app and Claude Code's status don't answer on your network, only on this PC. The bot link takes home-network devices only, and only encrypted.".to_string();
    if turned_away > 0 {
        t += &format!(" Turned away from outside since the last start: {turned_away}.");
    }
    ("ok", t)
}

/// Knock on this PC's own network address, as another device would, at what should only answer this PC.
pub async fn refresh_reach() {
    let ip = std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| s.connect("8.8.8.8:80").and_then(|()| s.local_addr())) // which address it would use; nothing is sent
        .ok()
        .map(|a| a.ip())
        .filter(|ip| !ip.is_loopback() && !ip.is_unspecified());
    let mut open = Vec::new();
    if let Some(ip) = ip {
        for (port, what) in [(hub().cfg().app.port, "the app page"), (crate::sessions::HOOK_PORT, "Claude Code's status")] {
            if matches!(tokio::time::timeout(Duration::from_millis(500), tokio::net::TcpStream::connect((ip, port))).await, Ok(Ok(_))) {
                open.push(what);
            }
        }
    }
    *REACH.lock().unwrap() = Reach { ip, open };
}

/// Files that should be encrypted and aren't, in every profile, by whose they are.
#[cfg(windows)]
fn plain_secrets() -> Vec<String> {
    let plain = |p: &std::path::Path| p.exists() && !crate::seal::is_sealed(p);
    let mut v = Vec::new();
    for (who, dir) in crate::profiles::folders() {
        if plain(&dir.join("deskbot_keys.json")) {
            v.push(format!("{who}'s API keys"));
        }
        if plain(&dir.join("deskbot_net.json")) {
            v.push(format!("{who}'s Wi-Fi details"));
        }
        if ["deskbot_config.json", "deskbot_config.json.bak"].iter().any(|f| !app::token_file_is_sealed(&dir.join(f))) {
            v.push(format!("{who}'s link token"));
        }
    }
    let root = crate::profiles::root();
    if plain(&root.join("deskbot_profiles.json")) {
        v.push("the PINs".into());
    }
    if crate::profiles::folders().iter().any(|(_, d)| plain(&d.join("deskbot_bots.json"))) {
        v.push("the bots' keys".into());
    }
    if plain(&root.join("deskbot_app.json")) {
        v.push("the app's sign-in key".into());
    }
    if plain(&root.join("deskbot_mcp.json")) {
        v.push("Claude's key to the bot".into());
    }
    v
}

fn items() -> Vec<Item> {
    let cfg = hub().cfg();
    let mut v = Vec::new();

    // 1. The link token
    let tok = cfg.token.len();
    v.push(Item {
        id: "token",
        label: "Bot link token",
        state: if tok >= 32 { "ok" } else if tok >= 16 { "warn" } else { "bad" },
        note: if tok >= 32 {
            "A strong secret guards the link; nothing without it can drive the bot.".into()
        } else if tok == 0 {
            "Windows can't open the saved link token, so the bot can't connect. Sign in to Windows as you usually do and restart DeskBudai. If this PC or account is new, make a new token under Setup and Connection, with the bot on a USB cable.".into()
        } else {
            "The token is short. Make a new one under Setup and Connection.".into()
        },
    });

    // 2. Saved secrets encrypted at rest (Windows DPAPI), everybody's
    #[cfg(windows)]
    {
        let plain = plain_secrets();
        let token = hub().token_is_sealed();
        let built_in = app::has_plain_secrets();
        let ok = plain.is_empty() && token && !built_in;
        v.push(Item {
            id: "secrets",
            label: "Saved secrets encrypted",
            state: if ok { "ok" } else { "warn" },
            note: if ok {
                "Every profile's API keys, Wi-Fi password and link token, the PINs and the app's sign-in key are saved encrypted by Windows, for your account on this PC only.".into()
            } else if built_in {
                "The bot's firmware folder still has your Wi-Fi password in plain text (secrets.rs). It clears itself once the bot has version 0.9.24 and has reconnected.".into()
            } else if !token {
                "The link token is still in plain text in the settings file. The bridge log says why.".into()
            } else {
                format!("Not encrypted: {}. Signing in to that profile once should do it; if not, the bridge log says why.", plain.join(", "))
            },
        });
    }

    // ...and who can get at which profile
    v.push(match crate::profiles::guarded() {
        Ok(g) => {
            let (state, note) = pins(g.count, &g.none, &g.free);
            Item { id: "pins", label: "Profiles and PINs", state, note }
        }
        Err(_) => Item { id: "pins", label: "Profiles and PINs", state: "warn", note: "The profiles couldn't be read. The bridge log says why.".into() },
    });
    if let Ok(g) = crate::profiles::guarded() {
        let (state, note) = on_lock(&g.lock, crate::profiles::HEARS_LOCK.load(Relaxed));
        v.push(Item { id: "lock", label: "Sign out when the PC locks", state, note });
    }

    // 3. Allow or Deny
    v.push(Item {
        id: "permit",
        label: "Allow or Deny on the bot",
        state: if cfg.permit.on { "ok" } else { "warn" },
        note: if cfg.permit.on {
            "Claude Code and Codex ask before acting, and you approve on the bot.".into()
        } else {
            "Allow or Deny is off, so the bot won't ask before Claude Code acts.".into()
        },
    });

    // 4. What other devices can reach, as last tried
    let (state, note) = reach_says(&REACH.lock().unwrap(), crate::link::TURNED_AWAY.load(Relaxed));
    v.push(Item { id: "reach", label: "Closed to other devices", state, note });

    // ...and what goes over it can't be read or changed on the way
    let (state, note): (&'static str, &str) = if !hub().bot_connected() {
        ("warn", "The bot isn't connected, so its link can't be checked.")
    } else if hub().all_sealed() {
        ("ok", "Everything between the bot and this PC is encrypted.")
    } else {
        ("warn", "The bot's firmware is from before encryption, so others on your network could read its link. Update the bot.")
    };
    v.push(Item { id: "sealed", label: "Bot link encrypted", state, note: note.into() });

    let (state, note) = crate::bots::posture();
    v.push(Item { id: "bots", label: "Each bot has its own key", state, note });

    // 5. The AI is fenced in
    let codex = cfg.ai.platform == "chatgpt";
    v.push(Item {
        id: "ai",
        label: "AI kept fenced in",
        state: if codex { "warn" } else { "ok" },
        note: if codex {
            "ChatGPT (Codex) can read files on the PC while answering — on Windows its read-only sandbox can't be fenced to one folder. Consider Claude, or ChatGPT with an API key.".into()
        } else {
            "The AI answers with no tools, so it can't open files on this PC. A screenshot is sent inside the question.".into()
        },
    });

    // 6. The Windows firewall profile. For a PC the bot connects to, "Public" is the stricter
    //    profile (it blocks more unsolicited incoming traffic), so either Public or Private is
    //    fine here — what guards the link is the home-network limit, the token and encryption.
    {
        let cat = NET.lock().unwrap().clone();
        let (state, note): (&'static str, String) = match cat.as_deref() {
            Some("Public") => (
                "ok",
                "Windows treats this network as Public — the stricter profile, blocking unsolicited incoming connections.".into(),
            ),
            Some("Private") | Some("DomainAuthenticated") => {
                ("ok", "Windows treats this network as trusted (Private).".into())
            }
            Some(other) => ("ok", format!("Windows network profile: {other}.")),
            None => ("warn", "Couldn't read the Windows network profile.".into()),
        };
        v.push(Item { id: "network", label: "Windows firewall profile", state, note });
    }

    // 7. The app and the bot are on the same, current version
    let app_v = env!("CARGO_PKG_VERSION");
    let (state, note): (&'static str, String) = if !hub().bot_connected() {
        ("warn", "The bot isn't connected, so its firmware can't be checked.".into())
    } else if app::bot_version().as_deref() == Some(app_v) {
        ("ok", format!("The app and the bot are both on {app_v}."))
    } else {
        (
            "warn",
            format!("The app is on {app_v}; the bot is on {}. Update the bot.", app::bot_version().as_deref().unwrap_or("?")),
        )
    };
    v.push(Item { id: "versions", label: "App and bot up to date", state, note });

    // 8. Only DeskBudai's own releases are installed
    let signed = crate::sign::ready();
    v.push(Item {
        id: "signed",
        label: "Updates checked before installing",
        state: if signed { "ok" } else { "warn" },
        note: if signed {
            "An update from GitHub is only installed if it's signed with DeskBudai's release key.".into()
        } else {
            "This copy has no working release key, so an update from GitHub is only checked against GitHub's own checksum.".into()
        },
    });

    v
}

/// The whole posture as JSON for the Settings and Updates banner.
pub fn snapshot() -> Value {
    let items = items();
    let bad = items.iter().filter(|i| i.state == "bad").count();
    let warn = items.iter().filter(|i| i.state == "warn").count();
    let overall = if bad > 0 { "bad" } else if warn > 0 { "warn" } else { "ok" };
    json!({
        "overall": overall,
        "bad": bad,
        "warn": warn,
        "at": crate::usage::now(),
        "items": items.iter().map(|i| json!({"id": i.id, "label": i.label, "state": i.state, "note": i.note})).collect::<Vec<_>>(),
    })
}

/// Read the Windows network category (Private/Public) and cache it. A no-op off Windows.
pub async fn refresh_network() {
    #[cfg(windows)]
    {
        let cat = tokio::task::spawn_blocking(|| {
            use std::os::windows::process::CommandExt;
            use std::process::Command;
            let o = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    "(Get-NetConnectionProfile | Sort-Object -Property IPv4Connectivity -Descending | Select-Object -First 1).NetworkCategory",
                ])
                .creation_flags(0x0800_0000) // no console window
                .output()
                .ok()?;
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            (!s.is_empty()).then_some(s)
        })
        .await
        .ok()
        .flatten();
        if let Some(c) = cat {
            *NET.lock().unwrap() = Some(c);
        }
    }
}

/// Run the check on boot, then every few minutes, and warn on the PC if a control has slipped.
pub async fn boot_and_watch() {
    hub().seal_old_secrets();
    hub().seal_token();
    refresh_network().await;
    refresh_reach().await;
    announce(true);
    loop {
        tokio::time::sleep(Duration::from_secs(300)).await;
        refresh_network().await;
        refresh_reach().await;
        announce(false);
    }
}

fn announce(boot: bool) {
    let snap = snapshot();
    let overall = snap["overall"].as_str().unwrap_or("ok").to_string();
    let was = {
        let mut l = LAST_OVERALL.lock().unwrap();
        let prev = l.clone();
        *l = Some(overall.clone());
        prev
    };
    if boot {
        tracing::info!("security posture: {overall} ({} to fix, {} to look at)", snap["bad"], snap["warn"]);
    }
    // tell only when something newly needs fixing, not on every pass
    if overall == "bad" && was.as_deref() != Some("bad") {
        let note = snap["items"]
            .as_array()
            .and_then(|a| a.iter().find(|i| i["state"] == "bad"))
            .and_then(|i| i["note"].as_str())
            .unwrap_or("A security control needs attention.");
        crate::extras::tell(&format!("Security check: {note}"), "wary", true);
        crate::news::tell(&[], crate::news::News::new("security", "SECURITY CHECK", format!("One thing needs fixing\n{note}")).alert());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn says_what_is_open() {
        let who = ["Sam".to_string()];
        assert_eq!((pins(1, &who, &[]).0, pins(1, &[], &who).0, pins(2, &[], &who).0, pins(2, &[], &[]).0), ("warn", "ok", "warn", "ok"));
        assert!(pins(2, &[], &who).1.contains("Sam"));
        assert_eq!((on_lock(&[], false).0, on_lock(&who, false).0, on_lock(&who, true).0), ("ok", "warn", "ok"));
        let at = |ip: &str, open: &[&'static str]| Reach { ip: ip.parse().ok(), open: open.to_vec() };
        assert_eq!(reach_says(&at("192.168.1.5", &[]), 0).0, "ok");
        assert!(reach_says(&at("192.168.1.5", &[]), 3).1.ends_with("start: 3."));
        assert_eq!(reach_says(&at("81.2.69.142", &[]), 0).0, "warn");
        assert_eq!(reach_says(&at("", &[]), 0).0, "warn");
        assert_eq!(reach_says(&at("192.168.1.5", &["the app page"]), 0).0, "bad");
        assert!(crate::sign::ready(), "the built-in release key is damaged");
    }
}
