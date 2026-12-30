//! OBS Studio, through its own WebSocket server (Tools, WebSocket Server Settings; in OBS 28 and later).

use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use crate::app::hub;

type Ws = tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>;

fn b64(d: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(d)
}
/// The answer to OBS's challenge, as its protocol lays down.
fn proof(password: &str, salt: &str, challenge: &str) -> String {
    let secret = b64(&Sha256::digest(format!("{password}{salt}")));
    b64(&Sha256::digest(format!("{secret}{challenge}")))
}

async fn next(ws: &mut Ws, op: u64) -> Result<Value> {
    let wait = async {
        while let Some(m) = ws.next().await {
            match m? {
                Message::Text(t) => {
                    let v: Value = serde_json::from_str(&t)?;
                    if v["op"] == op {
                        return Ok(v["d"].clone());
                    }
                }
                Message::Close(c) => {
                    let code = c.map(|c| u16::from(c.code)).unwrap_or(0);
                    if code == 4009 {
                        bail!("OBS didn't accept the password: copy it again from Tools, WebSocket Server Settings, Show Connect Info");
                    }
                    bail!("OBS closed the connection ({code})");
                }
                _ => {}
            }
        }
        bail!("OBS closed the connection")
    };
    tokio::time::timeout(Duration::from_secs(5), wait).await.map_err(|_| anyhow!("OBS didn't answer"))?
}

async fn connect() -> Result<Ws> {
    let addr = hub().cfg().obs.addr.clone();
    let off = || anyhow!("can't reach OBS: check it's open, and that its WebSocket server is on (Tools, WebSocket Server Settings)");
    let tcp = tokio::time::timeout(Duration::from_secs(3), tokio::net::TcpStream::connect(&addr)).await.map_err(|_| off())?.map_err(|_| off())?;
    // cap what a server pretending to be OBS can make us buffer (tungstenite's own defaults are 64/16 MiB)
    let wscfg = WebSocketConfig::default().max_message_size(Some(8 << 20)).max_frame_size(Some(4 << 20));
    let (mut ws, _) = tokio_tungstenite::client_async_with_config(format!("ws://{addr}/"), tcp, Some(wscfg)).await.map_err(|e| anyhow!("OBS: {e}"))?;
    let hello = next(&mut ws, 0).await?;
    let mut id = json!({"rpcVersion": 1, "eventSubscriptions": 0});
    if let (Some(c), Some(s)) = (hello["authentication"]["challenge"].as_str(), hello["authentication"]["salt"].as_str()) {
        let pw = hub().key("obs_password").ok_or_else(|| anyhow!("OBS wants its password: add it on the Integrations page"))?;
        id["authentication"] = json!(proof(&pw, s, c));
    }
    ws.send(Message::text(json!({"op": 1, "d": id}).to_string())).await?;
    next(&mut ws, 2).await?;
    Ok(ws)
}

async fn ask(ws: &mut Ws, what: &str, data: Value) -> Result<Value> {
    ws.send(Message::text(json!({"op": 6, "d": {"requestType": what, "requestId": what, "requestData": data}}).to_string())).await?;
    loop {
        let d = next(ws, 7).await?;
        if d["requestId"] != what {
            continue;
        }
        if d["requestStatus"]["result"] == true {
            return Ok(d["responseData"].clone());
        }
        let why = d["requestStatus"]["comment"].as_str().unwrap_or("it didn't work");
        bail!("OBS: {}", why.chars().take(120).collect::<String>());
    }
}

/// For the app: is it there, what's it doing, and its scenes.
pub async fn status() -> Value {
    let cfg = hub().cfg();
    let base = json!({"on": cfg.obs.on, "addr": cfg.obs.addr, "has_password": hub().key("obs_password").is_some(), "connected": false, "scenes": []});
    // not set up: don't go knocking
    if !cfg.obs.on {
        return base;
    }
    let get = async {
        let mut ws = connect().await?;
        let (v, r, s, sc) = (ask(&mut ws, "GetVersion", json!({})).await?, ask(&mut ws, "GetRecordStatus", json!({})).await?, ask(&mut ws, "GetStreamStatus", json!({})).await?, ask(&mut ws, "GetSceneList", json!({})).await?);
        let _ = ws.close(None).await;
        // OBS lists them from the bottom up
        let scenes: Vec<&str> = sc["scenes"].as_array().into_iter().flatten().rev().filter_map(|x| x["sceneName"].as_str()).collect();
        anyhow::Ok(json!({"connected": true, "version": v["obsVersion"], "recording": r["outputActive"], "streaming": s["outputActive"], "scenes": scenes, "scene": sc["currentProgramSceneName"]}))
    };
    let mut out = base;
    match get.await {
        Ok(Value::Object(m)) => m.into_iter().for_each(|(k, v)| out[k] = v),
        Ok(_) => {}
        Err(e) => out["error"] = json!(e.to_string()),
    }
    out
}

/// Run an OBS button. Returns the message for the bot.
pub async fn run(cmd: &str, scene: &str) -> Result<String> {
    let mut ws = connect().await?;
    let on = |v: &Value, yes: &str, no: &str| if v["outputActive"] == true { yes.to_string() } else { no.to_string() };
    let t = match cmd {
        "record" => on(&ask(&mut ws, "ToggleRecord", json!({})).await?, "Recording", "Recording stopped"),
        "record_on" => {
            ask(&mut ws, "StartRecord", json!({})).await?;
            "Recording".into()
        }
        "record_off" => {
            ask(&mut ws, "StopRecord", json!({})).await?;
            "Recording stopped".into()
        }
        "pause" => {
            ask(&mut ws, "ToggleRecordPause", json!({})).await?;
            let s = ask(&mut ws, "GetRecordStatus", json!({})).await?;
            if s["outputPaused"] == true { "Recording paused".into() } else { "Recording again".into() }
        }
        "stream" => on(&ask(&mut ws, "ToggleStream", json!({})).await?, "You're live", "Stream ended"),
        "camera" => on(&ask(&mut ws, "ToggleVirtualCam", json!({})).await?, "Virtual camera on", "Virtual camera off"),
        "replay" => {
            ask(&mut ws, "SaveReplayBuffer", json!({})).await?;
            "Replay saved".into()
        }
        "mic" => {
            let i = ask(&mut ws, "GetSpecialInputs", json!({})).await?;
            let mic = i["mic1"].as_str().ok_or_else(|| anyhow!("OBS has no microphone set (Settings, Audio, Mic/Auxiliary Audio)"))?;
            let m = ask(&mut ws, "ToggleInputMute", json!({"inputName": mic})).await?;
            if m["inputMuted"] == true { "Mic muted in OBS".into() } else { "Mic on in OBS".into() }
        }
        "scene" => {
            if scene.is_empty() {
                bail!("choose a scene for this button");
            }
            ask(&mut ws, "SetCurrentProgramScene", json!({"sceneName": scene})).await?;
            format!("Scene: {scene}")
        }
        "status" => {
            let (r, s) = (ask(&mut ws, "GetRecordStatus", json!({})).await?, ask(&mut ws, "GetStreamStatus", json!({})).await?);
            let mut p = vec![];
            for (v, n) in [(&r, "Recording"), (&s, "Streaming")] {
                if v["outputActive"] == true {
                    p.push(format!("{n} for {}", v["outputTimecode"].as_str().unwrap_or("").split('.').next().unwrap_or("")));
                }
            }
            if p.is_empty() { "OBS is open, not recording or streaming".into() } else { p.join("\n") }
        }
        o => bail!("unknown OBS command {o}"),
    };
    let _ = ws.close(None).await;
    Ok(t)
}

#[cfg(test)]
mod tests {
    #[test]
    fn password_proof() {
        // the worked example in OBS's protocol description
        assert_eq!(super::proof("supersecretpassword", "lM1GncleQOaCu9lT1yeUZhFYnqhsLLP1G5lAGo3ixaI=", "+IxH4CnCiqpX1rM9scsNynZzbOe4KhDeYcTNS3PDaeY="), "1Ct943GAT+6YQUUX47Ia/ncufilbe6+oD6lY+5kaCu4=");
    }
}
