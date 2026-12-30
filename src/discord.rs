//! Discord: mute, deafen and leave voice through the Discord desktop app's local RPC, using your own
//! Discord application (Client ID and Client Secret from the Discord Developer Portal).
//!
//! The first time, Discord shows a window asking you to allow DeskBudai; after that the sign-in is
//! kept in deskbot_keys.json with the API keys. Each command opens the local connection, signs in,
//! does the one thing and closes it again, so a restarted Discord is never a problem.

use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::app::hub;

const SCOPES: [&str; 3] = ["rpc", "rpc.voice.read", "rpc.voice.write"];
/// Must also be listed under OAuth2 > Redirects in the Discord application.
pub const REDIRECT: &str = "http://127.0.0.1";

fn api() -> String {
    std::env::var("DESKBOT_DISCORD_API").unwrap_or_else(|_| "https://discord.com/api".into())
}

fn client_id() -> Result<String> {
    let id = hub().cfg().discord.client_id.trim().to_string();
    if id.is_empty() {
        bail!("add your Discord application's Client ID on the Integrations page");
    }
    Ok(id)
}

trait Pipe: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send {}
impl<T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send> Pipe for T {}

/// Discord's local connection: a named pipe on Windows, a socket elsewhere (for testing).
async fn open_pipe() -> Result<Box<dyn Pipe>> {
    for n in 0..10 {
        #[cfg(windows)]
        {
            let name = format!(r"\\?\pipe\discord-ipc-{n}");
            if let Ok(p) = tokio::net::windows::named_pipe::ClientOptions::new().open(&name) {
                return Ok(Box::new(p));
            }
        }
        #[cfg(unix)]
        {
            let dir = std::env::var("DESKBOT_DISCORD_IPC_DIR")
                .or_else(|_| std::env::var("XDG_RUNTIME_DIR"))
                .or_else(|_| std::env::var("TMPDIR"))
                .unwrap_or_else(|_| "/tmp".into());
            if let Ok(s) = tokio::net::UnixStream::connect(format!("{dir}/discord-ipc-{n}")).await {
                return Ok(Box::new(s));
            }
        }
    }
    bail!("Discord isn't running (or it's the browser version): open the Discord app")
}

struct Conn {
    p: Box<dyn Pipe>,
    nonce: u64,
}

impl Conn {
    async fn send(&mut self, op: u32, v: &Value) -> Result<()> {
        let body = serde_json::to_vec(v)?;
        let mut frame = Vec::with_capacity(8 + body.len());
        frame.extend_from_slice(&op.to_le_bytes());
        frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
        frame.extend_from_slice(&body);
        self.p.write_all(&frame).await?;
        Ok(())
    }
    async fn recv(&mut self) -> Result<(u32, Value)> {
        let mut head = [0u8; 8];
        self.p.read_exact(&mut head).await.context("Discord closed the connection")?;
        let op = u32::from_le_bytes(head[..4].try_into()?);
        let len = u32::from_le_bytes(head[4..].try_into()?) as usize;
        if len > 1 << 20 {
            bail!("Discord sent something too big");
        }
        let mut body = vec![0u8; len];
        self.p.read_exact(&mut body).await?;
        Ok((op, serde_json::from_slice(&body).unwrap_or(Value::Null)))
    }
    /// One command and its answer (events in between are skipped).
    async fn cmd(&mut self, cmd: &str, args: Value, wait: Duration) -> Result<Value> {
        self.nonce += 1;
        let nonce = self.nonce.to_string();
        self.send(1, &json!({"cmd": cmd, "args": args, "nonce": nonce})).await?;
        let deadline = tokio::time::Instant::now() + wait;
        loop {
            let (op, v) = tokio::time::timeout_at(deadline, self.recv()).await.map_err(|_| anyhow!("Discord didn't answer"))??;
            if op == 2 {
                bail!("Discord closed the connection: {}", v["message"].as_str().unwrap_or(""));
            }
            if v["nonce"].as_str() == Some(nonce.as_str()) {
                if v["evt"] == "ERROR" {
                    let msg = v["data"]["message"].as_str().unwrap_or("error");
                    bail!("Discord: {msg}");
                }
                return Ok(v["data"].clone());
            }
        }
    }
}

async fn connect() -> Result<Conn> {
    let id = client_id()?;
    let mut c = Conn { p: open_pipe().await?, nonce: 0 };
    c.send(0, &json!({"v": 1, "client_id": id})).await?;
    let (op, v) = tokio::time::timeout(Duration::from_secs(5), c.recv()).await.map_err(|_| anyhow!("Discord didn't answer"))??;
    if op == 2 || v["evt"] != "READY" {
        bail!("Discord refused the connection: {}", v["message"].as_str().unwrap_or("check the Client ID"));
    }
    Ok(c)
}

async fn token_request(form: &[(&str, &str)]) -> Result<Value> {
    let r = crate::httpcap::client().post(format!("{}/oauth2/token", api())).form(form).timeout(Duration::from_secs(15)).send().await?;
    let v: Value = r.json().await?;
    if v["access_token"].is_null() {
        bail!("Discord said: {}", v["error_description"].as_str().or(v["error"].as_str()).unwrap_or("no token"));
    }
    Ok(v)
}

fn keep(v: &Value) -> Result<String> {
    if let Some(r) = v["refresh_token"].as_str() {
        hub().set_key("discord_refresh", r)?;
    }
    Ok(v["access_token"].as_str().unwrap_or("").to_string())
}

/// Ask Discord to allow DeskBudai (Discord shows its own window for that), then keep the sign-in.
pub async fn connect_account() -> Result<String> {
    let id = client_id()?;
    let secret = hub().key("discord_secret").ok_or_else(|| anyhow!("add your Discord application's Client Secret first"))?;
    let mut c = connect().await?;
    let code = c.cmd("AUTHORIZE", json!({"client_id": id, "scopes": SCOPES}), Duration::from_secs(120)).await?;
    let code = code["code"].as_str().ok_or_else(|| anyhow!("Discord didn't allow it"))?.to_string();
    let t = token_request(&[("client_id", &id), ("client_secret", &secret), ("grant_type", "authorization_code"), ("code", &code), ("redirect_uri", REDIRECT)]).await?;
    let access = keep(&t)?;
    let me = c.cmd("AUTHENTICATE", json!({"access_token": access}), Duration::from_secs(10)).await?;
    Ok(me["user"]["global_name"].as_str().or(me["user"]["username"].as_str()).unwrap_or("you").to_string())
}

pub fn connected() -> bool {
    hub().key("discord_refresh").is_some()
}

pub fn disconnect() -> Result<()> {
    hub().set_key("discord_refresh", "")
}

/// A connection that's signed in, ready for commands.
async fn signed_in() -> Result<Conn> {
    let id = client_id()?;
    let secret = hub().key("discord_secret").ok_or_else(|| anyhow!("add your Discord Client Secret on the Integrations page"))?;
    let refresh = hub().key("discord_refresh").ok_or_else(|| anyhow!("connect Discord on the Integrations page first"))?;
    let t = match token_request(&[("client_id", &id), ("client_secret", &secret), ("grant_type", "refresh_token"), ("refresh_token", &refresh)]).await {
        Ok(t) => t,
        Err(e) => {
            if e.to_string().contains("invalid_grant") {
                let _ = disconnect();
                bail!("Discord signed DeskBudai out: connect it again on the Integrations page");
            }
            return Err(e);
        }
    };
    let access = keep(&t)?;
    let mut c = connect().await?;
    c.cmd("AUTHENTICATE", json!({"access_token": access}), Duration::from_secs(10)).await?;
    Ok(c)
}

/// Run a Discord button: mute, deafen, leave. Returns the message for the bot.
pub async fn run(cmd: &str) -> Result<String> {
    let mut c = signed_in().await?;
    let w = Duration::from_secs(8);
    Ok(match cmd {
        "mute" | "deafen" => {
            let key = if cmd == "mute" { "mute" } else { "deaf" };
            let now = c.cmd("GET_VOICE_SETTINGS", json!({}), w).await?;
            let on = !now[key].as_bool().unwrap_or(false);
            c.cmd("SET_VOICE_SETTINGS", json!({key: on}), w).await?;
            match (cmd, on) {
                ("mute", true) => "Discord: muted".into(),
                ("mute", false) => "Discord: unmuted".into(),
                (_, true) => "Discord: deafened".into(),
                _ => "Discord: undeafened".into(),
            }
        }
        "leave" => {
            c.cmd("SELECT_VOICE_CHANNEL", json!({"channel_id": Value::Null}), w).await?;
            "Left the voice channel".into()
        }
        other => bail!("unknown Discord command {other}"),
    })
}

/// For the Integrations page.
pub fn status() -> Value {
    let cfg = hub().cfg();
    json!({
        "client_id": cfg.discord.client_id,
        "has_secret": hub().key("discord_secret").is_some(),
        "connected": connected(),
        "redirect": REDIRECT,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn frame_layout() {
        // opcode then length, both little-endian, then the JSON
        let body = br#"{"v":1}"#;
        let mut f = Vec::new();
        f.extend_from_slice(&0u32.to_le_bytes());
        f.extend_from_slice(&(body.len() as u32).to_le_bytes());
        f.extend_from_slice(body);
        assert_eq!(&f[..8], &[0, 0, 0, 0, 7, 0, 0, 0]);
    }
}
