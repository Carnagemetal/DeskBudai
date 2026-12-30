//! Tailscale: whether this PC is on your tailnet, which of your devices are online, and buttons to connect,
//! disconnect and copy this PC's address. It asks the Tailscale program already on the PC, which keeps its own
//! sign-in. DeskBudai opens nothing to the network, and device names and addresses aren't logged.

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

fn program() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("DESKBOT_TAILSCALE") {
        return Some(p.into());
    }
    let usual = std::env::var_os("ProgramFiles").map(|d| PathBuf::from(d).join("Tailscale").join("tailscale.exe")).filter(|p| p.exists());
    usual.or_else(|| which::which("tailscale").ok())
}

async fn ask(args: &[&str], wait: u64) -> Result<std::process::Output> {
    let exe = program().ok_or_else(|| anyhow!("Tailscale isn't installed on this PC"))?;
    let mut c = tokio::process::Command::new(exe);
    c.args(args).stdin(std::process::Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    tokio::time::timeout(Duration::from_secs(wait), c.output()).await.map_err(|_| anyhow!("Tailscale didn't answer: open it from the taskbar and check it's signed in"))?.context("couldn't run Tailscale")
}

async fn raw() -> Result<Value> {
    // it answers in the same form (and with an error code) when it's switched off
    let o = ask(&["status", "--json"], 6).await?;
    serde_json::from_slice(&o.stdout).map_err(|_| anyhow!("Tailscale isn't running: open it from the Start menu"))
}

/// A device as people know it: its name on the tailnet, or its own.
fn name_of(d: &Value) -> String {
    let dns = d["DNSName"].as_str().unwrap_or("").split('.').next().unwrap_or("");
    if dns.is_empty() { d["HostName"].as_str().unwrap_or("").to_string() } else { dns.to_string() }
}

fn ip4(d: &Value) -> String {
    let all = d["TailscaleIPs"].as_array().into_iter().flatten().filter_map(|i| i.as_str());
    all.clone().find(|i| i.contains('.')).or(all.clone().next()).unwrap_or("").to_string()
}

/// What the app shows, from Tailscale's own status.
fn tidy(v: &Value) -> Value {
    let state = v["BackendState"].as_str().unwrap_or("");
    let up = state == "Running";
    let mut peers: Vec<Value> = v["Peer"]
        .as_object()
        .into_iter()
        .flat_map(|m| m.values())
        .map(|d| json!({"name": name_of(d), "os": d["OS"].as_str().unwrap_or(""), "ip": ip4(d), "online": up && d["Online"] == true}))
        .filter(|d| d["name"] != "")
        .collect();
    peers.sort_by_key(|d| (d["online"] != true, d["name"].as_str().unwrap_or("").to_lowercase()));
    json!({"installed": true, "state": state, "connected": up, "name": name_of(&v["Self"]), "ip": if up { ip4(&v["Self"]) } else { String::new() }, "peers": peers})
}

pub async fn status() -> Value {
    if program().is_none() {
        return json!({"installed": false, "connected": false, "peers": []});
    }
    match raw().await {
        Ok(v) => tidy(&v),
        Err(e) => json!({"installed": true, "connected": false, "peers": [], "error": e.to_string()}),
    }
}

/// Run a Tailscale button. Returns the message for the bot.
pub async fn run(cmd: &str, device: &str) -> Result<String> {
    if !["status", "device", "connect", "disconnect", "toggle", "copy_ip"].contains(&cmd) {
        bail!("unknown Tailscale command {cmd}");
    }
    let s = tidy(&raw().await?);
    let up = s["connected"] == true;
    let want = match cmd {
        "connect" => Some(true),
        "disconnect" => Some(false),
        "toggle" => Some(!up),
        _ => None,
    };
    if let Some(on) = want {
        if on == up {
            return Ok(if on { "Tailscale is already connected" } else { "Tailscale is already off" }.into());
        }
        if s["state"] == "NeedsLogin" {
            bail!("sign in to Tailscale first, from its icon in the taskbar");
        }
        // "up" on its own keeps every setting as it was
        let o = ask(&[if on { "up" } else { "down" }], 20).await?;
        if !o.status.success() {
            bail!("Tailscale: {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("it didn't work").chars().take(120).collect::<String>());
        }
        return Ok(if on { "Tailscale connected" } else { "Tailscale disconnected" }.into());
    }
    if !up {
        bail!("Tailscale is off on this PC");
    }
    let none = vec![];
    let peers = s["peers"].as_array().unwrap_or(&none);
    Ok(match cmd {
        "device" => {
            let d = peers.iter().find(|d| d["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(device.trim())));
            let d = d.ok_or_else(|| anyhow!("{}", if device.is_empty() { "choose a device for this button" } else { "that device isn't on your tailnet" }))?;
            format!("{} is {}", d["name"].as_str().unwrap_or(""), if d["online"] == true { "online" } else { "offline" })
        }
        "copy_ip" => {
            let ip = s["ip"].as_str().unwrap_or("").to_string();
            let c = ip.clone();
            tokio::task::spawn_blocking(move || crate::set_clipboard(&c)).await??;
            format!("Copied {ip}")
        }
        _ => {
            let on: Vec<&str> = peers.iter().filter(|d| d["online"] == true).filter_map(|d| d["name"].as_str()).collect();
            let mut t = format!("Tailscale is on. {} of {} other devices online", on.len(), peers.len());
            for n in on.iter().take(6) {
                t.push_str(&format!("\n- {n}"));
            }
            t
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_is_tidied() {
        let v = json!({"BackendState": "Running",
            "Self": {"HostName": "DESKTOP-1", "DNSName": "study-pc.tail1.ts.net.", "TailscaleIPs": ["fd7a::1", "100.64.0.1"]},
            "Peer": {"a": {"HostName": "zed", "DNSName": "", "OS": "linux", "TailscaleIPs": ["100.64.0.3"], "Online": true},
                     "b": {"HostName": "x", "DNSName": "alpha.tail1.ts.net.", "OS": "iOS", "TailscaleIPs": ["100.64.0.2"], "Online": false}}});
        let t = tidy(&v);
        assert_eq!((t["name"].as_str(), t["ip"].as_str()), (Some("study-pc"), Some("100.64.0.1")));
        assert_eq!((t["peers"][0]["name"].as_str(), t["peers"][1]["name"].as_str()), (Some("zed"), Some("alpha")));
        // switched off: nothing is online, whatever it last knew
        let mut off = v.clone();
        off["BackendState"] = json!("Stopped");
        assert!(tidy(&off)["peers"].as_array().unwrap().iter().all(|p| p["online"] == false));
        assert_eq!(tidy(&json!({"BackendState": "NoState", "Peer": null}))["connected"], false);
    }
}
