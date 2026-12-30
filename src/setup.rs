//! What the setup wizard needs beyond the installers: what's plugged in, the Wi-Fi this PC is on,
//! stopping an install, errors in plain English, and answering a bot that has lost this PC.

use std::{
    collections::VecDeque,
    net::{IpAddr, SocketAddr},
    sync::Mutex,
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::task::AbortHandle;

use crate::app::hub;

// ---------------------------------------------------------------- stopping an install ---

static RUNNING: Mutex<Option<(String, AbortHandle)>> = Mutex::new(None);

pub fn hold(what: &str, h: AbortHandle) {
    *RUNNING.lock().unwrap() = Some((what.to_string(), h));
    TAIL.lock().unwrap().clear();
}

/// Stop the install that's running. Only installs: a bot stopped part way through flashing won't start.
pub fn cancel() -> bool {
    match RUNNING.lock().unwrap().as_ref() {
        Some((what, h)) if what.starts_with("install_") => {
            h.abort();
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------- plain errors ---

static TAIL: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// The last lines a job's programs printed, to work out what went wrong.
pub fn saw(line: &str) {
    let mut t = TAIL.lock().unwrap();
    if t.len() >= 60 {
        t.pop_front();
    }
    t.push_back(line.to_ascii_lowercase());
}

/// What went wrong, in words someone can act on. The full text stays in the log.
pub fn plain(what: &str, err: &str) -> String {
    let all = format!("{}\n{}", err.to_ascii_lowercase(), TAIL.lock().unwrap().iter().cloned().collect::<Vec<_>>().join("\n"));
    let has = |a: &[&str]| a.iter().any(|x| all.contains(x));
    if err == crate::parakeet::REFUSED {
        err.into()
    } else if has(&["no space left", "os error 112", "not enough space"]) {
        "This PC's disk is full. Free up about 2 GB, then try again.".into()
    } else if !["install_speech", "install_parakeet", "install_ollama"].contains(&what) && has(&["access is denied", "permission denied", "failed to open serial", "can't open com"]) {
        "Another program is using the bot's USB port. Close it, then try again.".into()
    } else if has(&["link.exe", "linker `link` not found"]) {
        "Windows' C++ build tools are missing. Run install.ps1 again, then try again.".into()
    } else if has(&["could not resolve", "failed to download", "connection reset", "timed out", "network", "can't reach", "stopped downloading", "error sending request"]) {
        "The download didn't get through. Check this PC's internet, then try again.".into()
    } else if has(&["error connecting to device", "failed to connect", "no serial ports"]) {
        "The bot didn't answer over USB. Unplug it, plug it back in, then try again.".into()
    } else {
        "That didn't finish. Show Details has the full log.".into()
    }
}

// ---------------------------------------------------------------- this PC and the bot ---

/// The network this PC is on, from `netsh wlan show interfaces`.
fn current_ssid(text: &str) -> Option<String> {
    text.lines().map(str::trim).find(|l| l.starts_with("SSID")).and_then(|l| l.split_once(':')).map(|(_, n)| n.trim().to_string()).filter(|n| !n.is_empty())
}

/// The networks with a 2.4 GHz radio (channels 1 to 14), from `netsh wlan show networks mode=bssid`.
fn two_ghz(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut name = String::new();
    for l in text.lines().map(str::trim) {
        let Some((key, val)) = l.split_once(':') else { continue };
        let val = val.trim();
        if key.starts_with("SSID") {
            name = val.to_string();
        } else if key.trim() == "Channel" && val.parse::<u32>().is_ok_and(|c| (1..=14).contains(&c)) && !name.is_empty() && !out.contains(&name) {
            out.push(name.clone());
        }
    }
    out
}

async fn netsh(args: &[&str]) -> String {
    if !cfg!(windows) {
        return String::new();
    }
    let o = tokio::process::Command::new("netsh").args(args).stdin(std::process::Stdio::null()).output().await;
    o.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

/// What the Connect Your Bot screen fills in for itself.
pub async fn look() -> Value {
    let usb = tokio::task::spawn_blocking(crate::provision::board_ports).await.unwrap_or_default();
    let here = current_ssid(&netsh(&["wlan", "show", "interfaces"]).await);
    let nets = two_ghz(&netsh(&["wlan", "show", "networks", "mode=bssid"]).await);
    // only offer this PC's network if the bot can use it
    let ssid = here.clone().filter(|s| nets.is_empty() || nets.contains(s));
    json!({"usb": usb, "ssid": ssid, "here": here, "nets": nets, "connected": hub().bot_connected()})
}

// ---------------------------------------------------------------- "where are you?" ---

const ASK: &str = "DBUDAI? ";
const ANSWER: &str = "DBUDAI! ";
/// From 0.9.24 the answer also proves the address it's given for, so another device can't pass it on as its own.
const ASK_AT: &str = "DBUDAI2? ";
const ANSWER_AT: &str = "DBUDAI2! ";

/// The answer to a bot's question: proof that this PC knows its token, without sending the token.
fn proof(token: &str, nonce: &str) -> String {
    let h = Sha256::new().chain_update(token.as_bytes()).chain_update(nonce.as_bytes()).finalize();
    format!("{ANSWER}{}", h.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// The same, for this PC at this address only. (`find_pc` in the bot's net.rs works out the same.)
fn proof_at(token: &str, nonce: &str, ip: std::net::Ipv4Addr) -> String {
    let h = Sha256::new().chain_update(b"deskbot-where 2").chain_update(token.as_bytes()).chain_update(nonce.as_bytes()).chain_update(ip.octets()).finalize();
    format!("{ANSWER_AT}{}", h.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// This PC's address as `to` sees it. (Nothing is sent: it only asks which way it would go.)
async fn own_address(to: SocketAddr) -> Option<std::net::Ipv4Addr> {
    let s = tokio::net::UdpSocket::bind(("0.0.0.0", 0)).await.ok()?;
    s.connect(to).await.ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(v) => Some(v),
        _ => None,
    }
}

pub(crate) fn home(a: IpAddr) -> bool {
    matches!(a, IpAddr::V4(v) if v.is_private() || v.is_loopback())
}

/// A bot whose PC has moved (the router gave it a new address) asks on the home network who has its
/// token. Answered on the bridge's own port, and only to addresses on a home network.
pub async fn answer_bots(host: String, port: u16) {
    let sock = match tokio::net::UdpSocket::bind((host.as_str(), port)).await {
        Ok(s) => s,
        Err(e) => return tracing::warn!("can't listen for a lost bot: {e}"),
    };
    let mut buf = [0u8; 64];
    loop {
        let Ok((n, from)) = sock.recv_from(&mut buf).await else {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            continue;
        };
        reply(&sock, &buf[..n], from).await;
    }
}

async fn reply(sock: &tokio::net::UdpSocket, msg: &[u8], from: SocketAddr) {
    if !home(from.ip()) {
        return;
    }
    let Ok(msg) = std::str::from_utf8(msg) else { return };
    if crate::intercom_net::hear(sock, msg, from).await {
        return;
    }
    let (nonce, at) = match (msg.strip_prefix(ASK_AT), msg.strip_prefix(ASK)) {
        (Some(n), _) => match own_address(from).await {
            Some(ip) => (n, Some(ip)),
            None => return,
        },
        (_, Some(n)) => (n, None), // a bot from before 0.9.24
        _ => return,
    };
    if nonce.len() != 16 || !nonce.bytes().all(|b| b.is_ascii_hexdigit()) {
        return;
    }
    let cfg = hub().cfg();
    for t in crate::bots::keys(&cfg).iter().map(|k| &k.0).filter(|t| t.len() >= 16) {
        let p = match at {
            Some(ip) => proof_at(t, nonce, ip),
            None => proof(t, nonce),
        };
        let _ = sock.send_to(p.as_bytes(), from).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_netsh() {
        assert_eq!(current_ssid("    Name : Wi-Fi\n    SSID                   : Home\n    BSSID : aa").as_deref(), Some("Home"));
        let t = "SSID 1 : Home\n  BSSID 1 : aa\n    Channel : 36\n  BSSID 2 : bb\n    Channel : 6\nSSID 2 : Fast\n  BSSID 1 : cc\n    Channel : 149\n";
        assert_eq!(two_ghz(t), ["Home"]);
    }

    #[test]
    fn errors_are_plain() {
        assert!(plain("flash", "espflash failed: Access is denied").contains("Another program"));
        assert!(plain("install_speech", "error sending request").contains("internet"));
    }

    #[test]
    fn proof_needs_the_token() {
        assert_ne!(proof("a", "0000000000000000"), proof("b", "0000000000000000"));
        let at = |ip: &str| proof_at("a", "0000000000000000", ip.parse().unwrap());
        assert_ne!(at("192.168.1.5"), at("192.168.1.6"));
        assert!(home("192.168.1.5".parse().unwrap()) && !home("8.8.8.8".parse().unwrap()));
    }
}
