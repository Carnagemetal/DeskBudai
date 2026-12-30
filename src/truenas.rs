//! TrueNAS: pool health and space, drive temperatures, and its alerts, over its own WebSocket interface (TrueNAS 25.04
//! and later). It only ever reads.
//!
//! The connection is always encrypted: TrueNAS cancels a key that's sent without. Its certificate is usually one it
//! made itself, so the first one seen is remembered, and a different one later is refused until you say it's right.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio_rustls::rustls::{
    self, ClientConfig, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, ring, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tracing::{info, warn};

use crate::app::hub;
use crate::extras::{board, row, tell};

type Ws = tokio_tungstenite::WebSocketStream<tokio_rustls::client::TlsStream<tokio::net::TcpStream>>;

/// Accepts the certificate with this fingerprint only, or the first one there is when none is known.
#[derive(Debug)]
struct Pin {
    want: String,
    got: Mutex<String>,
    with: Arc<CryptoProvider>,
}
impl ServerCertVerifier for Pin {
    fn verify_server_cert(&self, cert: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        let print = Sha256::digest(cert.as_ref()).iter().map(|b| format!("{b:02x}")).collect::<String>();
        let ok = self.want.is_empty() || self.want == print;
        *self.got.lock().unwrap() = print;
        if ok { Ok(ServerCertVerified::assertion()) } else { Err(rustls::Error::General("a different certificate".into())) }
    }
    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(m, c, d, &self.with.signature_verification_algorithms)
    }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(m, c, d, &self.with.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.with.signature_verification_algorithms.supported_schemes()
    }
}

/// "https://nas.local/ui" → ("nas.local", 443)
fn host_port(addr: &str) -> Option<(String, u16)> {
    let a = addr.trim();
    let a = a.split_once("://").map_or(a, |x| x.1).split('/').next()?;
    let (h, p) = match a.rsplit_once(':') {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (a, 443),
    };
    (!h.is_empty() && h.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c))).then(|| (h.to_string(), p))
}

async fn ask(ws: &mut Ws, id: &mut u64, method: &str, params: Value) -> Result<Value> {
    *id += 1;
    ws.send(Message::text(json!({"jsonrpc": "2.0", "id": *id, "method": method, "params": params}).to_string())).await?;
    let wait = async {
        while let Some(m) = ws.next().await {
            if let Message::Text(t) = m? {
                let v: Value = serde_json::from_str(&t)?;
                if v["id"] == *id {
                    if v["error"].is_object() {
                        let why = v["error"]["data"]["reason"].as_str().or(v["error"]["message"].as_str()).unwrap_or("refused");
                        bail!("{}", why.chars().take(140).collect::<String>());
                    }
                    return Ok(v["result"].clone());
                }
            }
        }
        bail!("the server closed the connection")
    };
    tokio::time::timeout(Duration::from_secs(20), wait).await.map_err(|_| anyhow!("the server didn't answer"))?
}

async fn connect(id: &mut u64) -> Result<Ws> {
    let cfg = hub().cfg().truenas.clone();
    let key = hub().key("truenas_key").ok_or_else(|| anyhow!("add an API key"))?;
    let (host, port) = host_port(&cfg.addr).ok_or_else(|| anyhow!("add the server's address, like 192.168.1.50"))?;
    let tcp = tokio::time::timeout(Duration::from_secs(5), tokio::net::TcpStream::connect((host.as_str(), port)))
        .await
        .ok()
        .and_then(|r| r.ok())
        .ok_or_else(|| anyhow!("can't reach {host}: is it on, and on this network?"))?;
    #[allow(deprecated)] // the newer one needs a C toolchain on Windows
    let with = Arc::new(ring::default_provider());
    let pin = Arc::new(Pin { want: cfg.cert.clone(), got: Mutex::new(String::new()), with: with.clone() });
    let tls = ClientConfig::builder_with_provider(with).with_safe_default_protocol_versions()?.dangerous().with_custom_certificate_verifier(pin.clone()).with_no_client_auth();
    let name = ServerName::try_from(host.clone()).context("that address doesn't look right")?;
    let s = match tokio::time::timeout(Duration::from_secs(8), tokio_rustls::TlsConnector::from(Arc::new(tls)).connect(name, tcp)).await {
        Ok(Ok(s)) => s,
        _ if !cfg.cert.is_empty() && *pin.got.lock().unwrap() != cfg.cert && !pin.got.lock().unwrap().is_empty() => {
            bail!("CERT: this server's certificate has changed. If you renewed it or reinstalled TrueNAS, press Trust New Certificate; if not, check that the address is right")
        }
        _ => bail!("the server didn't answer securely: use the port of its https page"),
    };
    // cap what a server pretending to be TrueNAS can make us buffer (tungstenite's own defaults are 64/16 MiB)
    let wscfg = WebSocketConfig::default().max_message_size(Some(8 << 20)).max_frame_size(Some(4 << 20));
    let (mut ws, _) = tokio_tungstenite::client_async_with_config(format!("wss://{host}:{port}/api/current"), s, Some(wscfg)).await.map_err(|_| anyhow!("this needs TrueNAS 25.04 or later"))?;
    let mut ok = ask(&mut ws, id, "auth.login_with_api_key", json!([key])).await;
    if !matches!(ok, Ok(Value::Bool(true))) && !cfg.user.is_empty() {
        // newer versions want the user name the key belongs to
        ok = ask(&mut ws, id, "auth.login_ex", json!([{"mechanism": "API_KEY_PLAIN", "username": cfg.user, "api_key": key}])).await.map(|r| json!(r["response_type"] == "SUCCESS"));
    }
    match ok {
        Ok(Value::Bool(true)) => {}
        _ => bail!("the server didn't accept the API key{}", if cfg.user.is_empty() { ": check it, and add the user name it belongs to" } else { "" }),
    }
    if cfg.cert.is_empty() {
        let print = pin.got.lock().unwrap().clone();
        info!("truenas: remembering the server's certificate");
        let _ = hub().save(&json!({"truenas": {"cert": print}}));
    }
    Ok(ws)
}

fn tb(b: f64) -> String {
    if b >= 1e12 { format!("{:.1} TB", b / 1e12) } else { format!("{:.0} GB", b / 1e9) }
}

/// What the app and the bot show, from the server's answers.
fn tidy(info: &Value, pools: &Value, sets: &Value, temps: &Value, alerts: &Value) -> Value {
    let pools: Vec<Value> = pools
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            let (mut size, mut used) = (p["size"].as_f64().unwrap_or(0.0), p["allocated"].as_f64().unwrap_or(0.0));
            // a pool counts its parity as space; its top dataset gives what you can really use
            if let Some(d) = sets.as_array().into_iter().flatten().find(|d| d["id"] == p["name"]) {
                if let (Some(u), Some(a)) = (d["used"]["parsed"].as_f64(), d["available"]["parsed"].as_f64()) {
                    (size, used) = (u + a, u);
                }
            }
            let scan = &p["scan"];
            let busy = (scan["state"] == "SCANNING").then(|| format!("{} {:.0}%", if scan["function"] == "RESILVER" { "Rebuild" } else { "Check" }, scan["percentage"].as_f64().unwrap_or(0.0)));
            json!({"name": p["name"], "ok": p["healthy"] == true && p["status"] == "ONLINE", "status": p["status"], "used": if size > 0.0 { (100.0 * used / size).round() } else { 0.0 },
                "free": tb((size - used).max(0.0)), "size": tb(size), "busy": busy})
        })
        .collect();
    let t: Vec<(String, f64)> = temps.as_object().into_iter().flatten().filter_map(|(k, v)| v.as_f64().or(v["temperature"].as_f64()).map(|t| (k.clone(), t))).collect();
    let hot = t.iter().max_by(|a, b| a.1.total_cmp(&b.1)).cloned();
    let alerts: Vec<Value> = alerts
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["dismissed"] != true && !["INFO", "NOTICE"].contains(&a["level"].as_str().unwrap_or("")))
        .map(|a| {
            // some have links and markup in them
            let mut text = String::new();
            let mut tag = false;
            for c in a["formatted"].as_str().or(a["text"].as_str()).unwrap_or("").chars() {
                match c {
                    '<' => tag = true,
                    '>' => tag = false,
                    c if !tag => text.push(c),
                    _ => {}
                }
            }
            json!({"id": a["uuid"], "level": a["level"], "text": text.split_whitespace().collect::<Vec<_>>().join(" ")})
        })
        .collect();
    json!({"connected": true, "name": info["hostname"], "version": info["version"], "up": info["uptime_seconds"], "pools": pools, "drives": t.len(),
        "hot": hot.as_ref().map(|h| h.1), "hot_drive": hot.map(|h| h.0), "alerts": alerts})
}

fn rows(s: &Value) -> Vec<Value> {
    let none = vec![];
    let mut r: Vec<Value> = s["pools"]
        .as_array()
        .unwrap_or(&none)
        .iter()
        .take(3)
        .map(|p| {
            let used = p["used"].as_f64().unwrap_or(0.0) as u8;
            let ok = p["ok"] == true;
            let v = p["busy"].as_str().map(String::from).unwrap_or_else(|| if ok { "Healthy".into() } else {
                let s = p["status"].as_str().filter(|s| !s.is_empty()).unwrap_or("Check it").to_lowercase();
                // the server's own words: a first letter that is more than one byte must not split it
                let mut c = s.chars();
                c.next().map_or(s.clone(), |f| f.to_uppercase().collect::<String>() + c.as_str())
            });
            row(p["name"].as_str().unwrap_or(""), &v, &format!("{} free", p["free"].as_str().unwrap_or("")), Some(used), if !ok { 3 } else if used >= 85 { 2 } else { 1 })
        })
        .collect();
    if let Some(t) = s["hot"].as_f64() {
        r.push(row("Drives", &format!("Hottest {t:.0} °C"), &format!("{} drives", s["drives"]), None, if t >= 55.0 { 3 } else if t >= 48.0 { 2 } else { 0 }));
    }
    let a = s["alerts"].as_array().unwrap_or(&none);
    r.push(match a.first() {
        Some(x) => row("Alerts", x["text"].as_str().unwrap_or(""), &if a.len() > 1 { format!("+{} more", a.len() - 1) } else { String::new() }, None, if x["level"] == "WARNING" { 2 } else { 3 }),
        None => row("Alerts", "None", "", None, 0),
    });
    r
}

static STATE: Mutex<Option<Value>> = Mutex::new(None);
static POKE: tokio::sync::Notify = tokio::sync::Notify::const_new();

pub fn status() -> Value {
    let c = hub().cfg();
    let mut v = STATE.lock().unwrap().clone().unwrap_or_else(|| json!({"connected": false, "pools": [], "alerts": []}));
    v["addr"] = json!(c.truenas.addr);
    v["user"] = json!(c.truenas.user);
    v["has_key"] = json!(hub().key("truenas_key").is_some());
    v
}

/// The settings changed, or someone wants to know now.
pub fn poke() {
    POKE.notify_one();
}

/// Run a TrueNAS button.
pub async fn run(cmd: &str) -> Result<String> {
    let c = hub().cfg();
    if cmd == "open" {
        let (h, p) = host_port(&c.truenas.addr).ok_or_else(|| anyhow!("set TrueNAS up on the Integrations page"))?;
        open::that(format!("https://{h}:{p}/"))?;
        return Ok(String::new());
    }
    let s = STATE.lock().unwrap().clone().ok_or_else(|| anyhow!("set TrueNAS up on the Integrations page"))?;
    if s["connected"] != true {
        bail!("{}", s["error"].as_str().unwrap_or("can't reach the server"));
    }
    let line = |r: Value| format!("{}: {}{}", r["n"].as_str().unwrap_or(""), r["v"].as_str().unwrap_or(""), r["s"].as_str().filter(|x| !x.is_empty()).map(|x| format!(", {x}")).unwrap_or_default());
    Ok(rows(&s).into_iter().map(line).collect::<Vec<_>>().join("\n"))
}

pub async fn watch() {
    let mut ws: Option<Ws> = None;
    let mut id = 0u64;
    // alerts already told of, and pools known to be unwell
    let mut told: Option<HashSet<String>> = None;
    let mut last_err = String::new();
    loop {
        let c = hub().cfg();
        if c.truenas.addr.is_empty() || hub().key("truenas_key").is_none() {
            ws = None;
            *STATE.lock().unwrap() = None;
            POKE.notified().await;
            continue;
        }
        let had = ws.is_some();
        let look = async {
            if ws.is_none() {
                ws = Some(connect(&mut id).await?);
            }
            let w = ws.as_mut().unwrap();
            let info = ask(w, &mut id, "system.info", json!([])).await?;
            let pools = ask(w, &mut id, "pool.query", json!([])).await?;
            let names: Vec<&Value> = pools.as_array().into_iter().flatten().map(|p| &p["name"]).collect();
            let sets = ask(w, &mut id, "pool.dataset.query", json!([[["id", "in", names]], {"extra": {"retrieve_children": false}}])).await.unwrap_or(Value::Null);
            // these are extras: a key without the right to them still gives the rest
            let temps = ask(w, &mut id, "disk.temperatures", json!([])).await.unwrap_or(Value::Null);
            let alerts = ask(w, &mut id, "alert.list", json!([])).await.unwrap_or(Value::Null);
            anyhow::Ok(tidy(&info, &pools, &sets, &temps, &alerts))
        };
        let wait = match look.await {
            Ok(s) => {
                if !last_err.is_empty() || STATE.lock().unwrap().is_none() {
                    info!("truenas: connected");
                    last_err.clear();
                }
                board("nas", s["name"].as_str().unwrap_or("Server"), rows(&s));
                let none = vec![];
                let mut now: HashSet<String> = HashSet::new();
                let mut news = vec![];
                for p in s["pools"].as_array().unwrap_or(&none).iter().filter(|p| p["ok"] != true) {
                    let k = format!("pool {} {}", p["name"], p["status"]);
                    news.push((k, format!("TrueNAS: pool {} is {}", p["name"].as_str().unwrap_or(""), p["status"].as_str().unwrap_or("unwell").to_lowercase())));
                }
                for a in s["alerts"].as_array().unwrap_or(&none) {
                    news.push((a["id"].as_str().unwrap_or("").to_string(), format!("TrueNAS: {}", a["text"].as_str().unwrap_or(""))));
                }
                let mut pool_told = false;
                for (k, text) in news {
                    // what was wrong before DeskBudai looked is on the page; only pools are worth a fuss straight away
                    let new = told.as_ref().map_or(k.starts_with("pool "), |t| !t.contains(&k));
                    // TrueNAS raises an alert of its own for a pool: once is enough
                    if new && !(pool_told && text.to_lowercase().contains("pool")) {
                        pool_told |= k.starts_with("pool ");
                        tell(&text, "sad", true);
                    }
                    now.insert(k);
                }
                told = Some(now);
                *STATE.lock().unwrap() = Some(s);
                if crate::studio::on() { 300 } else { 60 }
            }
            // the line was dropped since last time: a new one, straight away
            Err(_) if had => {
                ws = None;
                continue;
            }
            Err(e) => {
                ws = None;
                let e = e.to_string();
                if e != last_err {
                    warn!("truenas: {e}");
                }
                board("nas", "Server", vec![row("TrueNAS", "Can't reach it", "", None, 2)]);
                *STATE.lock().unwrap() = Some(json!({"connected": false, "error": e.trim_start_matches("CERT: "), "cert": e.starts_with("CERT: "), "pools": [], "alerts": []}));
                last_err = e;
                60
            }
        };
        hub().event(json!({"k": "integrations"}));
        let done = tokio::time::sleep(Duration::from_secs(wait));
        tokio::pin!(done);
        loop {
            // reading in the meantime answers the server's "still there?"
            let quiet = async {
                match ws.as_mut() {
                    Some(w) => matches!(w.next().await, Some(Ok(_))),
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                _ = &mut done => break,
                _ = POKE.notified() => {
                    ws = None;
                    break;
                }
                ok = quiet => if !ok {
                    ws = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        assert_eq!(host_port("https://nas.local/ui/"), Some(("nas.local".into(), 443)));
        assert_eq!(host_port("192.168.1.50:8443"), Some(("192.168.1.50".into(), 8443)));
        assert_eq!(host_port(" "), None);
        assert_eq!(host_port("a b"), None);
    }
    #[test]
    fn server_page() {
        let s = tidy(
            &json!({"hostname": "nas", "version": "25.10.1"}),
            &json!([{"name": "tank", "status": "ONLINE", "healthy": true, "size": 16e12, "allocated": 9.92e12, "scan": {"state": "FINISHED"}},
                    {"name": "old", "status": "DEGRADED", "healthy": false, "size": 4e12, "allocated": 1e12, "scan": {"state": "SCANNING", "function": "RESILVER", "percentage": 41.7}}]),
            &json!([{"id": "old", "used": {"parsed": 5e11}, "available": {"parsed": 1.5e12}}]),
            &json!({"sda": 38, "sdb": 41, "sdc": null}),
            &json!([{"uuid": "1", "level": "INFO", "formatted": "hello"}, {"uuid": "2", "level": "CRITICAL", "dismissed": false, "formatted": "Disk <b>sdc</b> failed"}]),
        );
        let r = rows(&s);
        assert_eq!((r[0]["v"].as_str(), r[0]["p"].as_u64(), r[0]["s"].as_str()), (Some("Healthy"), Some(62), Some("6.1 TB free")));
        assert_eq!((r[1]["v"].as_str(), r[1]["c"].as_u64()), (Some("Rebuild 42%"), Some(3)));
        assert_eq!((r[1]["p"].as_u64(), r[1]["s"].as_str()), (Some(25), Some("1.5 TB free")), "what's usable, without the parity");
        assert_eq!((r[2]["v"].as_str(), r[3]["v"].as_str()), (Some("Hottest 41 °C"), Some("Disk sdc failed")));
    }
    #[test]
    fn odd_status_does_not_panic() {
        // a pool status whose first letter is more than one byte (a hostile or just non-English server)
        for status in ["échec", "\u{1f480} dead", "онлайн", ""] {
            let s = tidy(
                &json!({"hostname": "nas"}),
                &json!([{"name": "p", "status": status, "healthy": false, "size": 1e12, "allocated": 0}]),
                &json!([]),
                &json!({}),
                &json!([]),
            );
            let r = rows(&s);
            assert!(r[0]["v"].as_str().is_some());
        }
    }
}
