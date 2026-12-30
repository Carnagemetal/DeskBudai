//! Spotify: sign in with your own Spotify app (PKCE: no secret to keep), then control playback, like
//! songs, shuffle and repeat, and start playlists without Spotify being the window in front.
//!
//! The sign-in tokens are kept in deskbot_keys.json with the API keys, never sent to the app page or
//! the bot. Playback control needs Spotify Premium (Spotify's rule); liking songs doesn't.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

use crate::app::hub;

const SCOPES: &str = "user-read-playback-state user-modify-playback-state user-read-currently-playing user-library-read user-library-modify playlist-read-private user-read-private";

fn accounts() -> String {
    std::env::var("DESKBOT_SPOTIFY_ACCOUNTS").unwrap_or_else(|_| "https://accounts.spotify.com".into())
}
fn api_base() -> String {
    std::env::var("DESKBOT_SPOTIFY_API").unwrap_or_else(|_| "https://api.spotify.com/v1".into())
}

/// Where Spotify sends you back after signing in. It must be added to the Spotify app exactly so.
pub fn redirect_uri() -> String {
    format!("http://127.0.0.1:{}/api/spotify/callback", hub().app_port)
}

fn client_id() -> Option<String> {
    let id = hub().cfg().spotify.client_id.trim().to_string();
    (!id.is_empty()).then_some(id)
}

/// A sign-in that has been started: (state, code verifier, when).
static PENDING: Mutex<Option<(String, String, Instant)>> = Mutex::new(None);
/// The access token and when it runs out.
static ACCESS: Mutex<Option<(String, Instant)>> = Mutex::new(None);

fn random_text(n: usize) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    let mut buf = vec![0u8; n];
    getrandom::fill(&mut buf).expect("no random numbers");
    buf.iter().map(|b| CHARS[*b as usize % CHARS.len()] as char).collect()
}

fn challenge(verifier: &str) -> String {
    use base64::Engine;
    use sha2::Digest;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier.as_bytes()))
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Start signing in: the address to open in the browser.
pub fn login_url() -> Result<String> {
    let id = client_id().ok_or_else(|| anyhow!("paste your Spotify app's Client ID first"))?;
    let state = random_text(24);
    let verifier = random_text(64);
    let url = format!(
        "{}/authorize?response_type=code&client_id={}&scope={}&redirect_uri={}&state={}&code_challenge_method=S256&code_challenge={}",
        accounts(),
        enc(&id),
        enc(SCOPES),
        enc(&redirect_uri()),
        state,
        challenge(&verifier)
    );
    *PENDING.lock().unwrap() = Some((state, verifier, Instant::now()));
    Ok(url)
}

/// Spotify sent you back: swap the code for tokens.
pub async fn finish_login(code: &str, state: &str) -> Result<String> {
    let verifier = {
        let mut p = PENDING.lock().unwrap();
        match p.take() {
            Some((s, v, at)) if s == state && at.elapsed() < Duration::from_secs(600) => v,
            _ => bail!("this sign-in link is old or wasn't started here: press Connect to Spotify again"),
        }
    };
    let id = client_id().ok_or_else(|| anyhow!("no Client ID"))?;
    let resp = crate::httpcap::client()
        .post(format!("{}/api/token", accounts()))
        .form(&[("grant_type", "authorization_code"), ("code", code), ("redirect_uri", &redirect_uri()), ("client_id", &id), ("code_verifier", &verifier)])
        .timeout(Duration::from_secs(20))
        .send()
        .await?;
    let r: Value = crate::httpcap::json(resp, crate::httpcap::CAP_JSON, "Spotify").await?;
    keep_tokens(&r)?;
    let me = get("/me").await.unwrap_or_default();
    Ok(me["display_name"].as_str().or(me["id"].as_str()).unwrap_or("you").to_string())
}

fn keep_tokens(r: &Value) -> Result<()> {
    let access = r["access_token"].as_str().ok_or_else(|| anyhow!("Spotify said: {}", r["error_description"].as_str().or(r["error"].as_str()).unwrap_or("no token")))?;
    let secs = r["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60);
    *ACCESS.lock().unwrap() = Some((access.to_string(), Instant::now() + Duration::from_secs(secs)));
    if let Some(refresh) = r["refresh_token"].as_str() {
        hub().set_key("spotify_refresh", refresh)?;
    }
    Ok(())
}

pub fn signed_in() -> bool {
    hub().key("spotify_refresh").is_some()
}

pub fn sign_out() -> Result<()> {
    *ACCESS.lock().unwrap() = None;
    hub().set_key("spotify_refresh", "")
}

async fn token() -> Result<String> {
    if let Some((t, until)) = ACCESS.lock().unwrap().as_ref()
        && Instant::now() < *until
    {
        return Ok(t.clone());
    }
    let refresh = hub().key("spotify_refresh").ok_or_else(|| anyhow!("Spotify isn't connected: connect it on the Integrations page"))?;
    let id = client_id().ok_or_else(|| anyhow!("no Spotify Client ID on the Integrations page"))?;
    let resp = crate::httpcap::client()
        .post(format!("{}/api/token", accounts()))
        .form(&[("grant_type", "refresh_token"), ("refresh_token", refresh.as_str()), ("client_id", id.as_str())])
        .timeout(Duration::from_secs(10))
        .send()
        .await?;
    let r: Value = crate::httpcap::json(resp, crate::httpcap::CAP_JSON, "Spotify").await?;
    if r["error"] == "invalid_grant" {
        let _ = sign_out();
        bail!("Spotify signed you out: connect it again on the Integrations page");
    }
    keep_tokens(&r)?;
    Ok(ACCESS.lock().unwrap().as_ref().map(|x| x.0.clone()).unwrap_or_default())
}

/// A Spotify error in plain words.
fn explain(status: reqwest::StatusCode, body: &str) -> anyhow::Error {
    let v: Value = serde_json::from_str(body).unwrap_or_default();
    let reason = v["error"]["reason"].as_str().unwrap_or("");
    let msg = v["error"]["message"].as_str().or(v["error"].as_str()).unwrap_or("");
    match (status.as_u16(), reason) {
        (_, "PREMIUM_REQUIRED") => anyhow!("Spotify only lets Premium accounts control playback"),
        (404, _) | (_, "NO_ACTIVE_DEVICE") => anyhow!("nothing is playing on Spotify: start it on a device first"),
        (401, _) => anyhow!("Spotify needs you to connect again (Integrations page)"),
        (403, _) => anyhow!("Spotify said no: {}", if msg.is_empty() { "this app isn't allowed that" } else { msg }),
        (429, _) => anyhow!("Spotify says slow down: try again in a moment"),
        _ => anyhow!("Spotify: {} {}", status.as_u16(), msg),
    }
}

async fn call(method: reqwest::Method, path: &str, body: Option<Value>) -> Result<Value> {
    let t = token().await?;
    let mut req = crate::httpcap::client().request(method, format!("{}{path}", api_base())).bearer_auth(t).timeout(Duration::from_secs(10));
    req = match body {
        Some(b) => req.json(&b),
        None => req.header(reqwest::header::CONTENT_LENGTH, "0"),
    };
    let r = req.send().await.context("couldn't reach Spotify")?;
    let status = r.status();
    let text = crate::httpcap::text(r, crate::httpcap::CAP_JSON, "Spotify").await.unwrap_or_default();
    if !status.is_success() {
        return Err(explain(status, &text));
    }
    Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
}
async fn get(path: &str) -> Result<Value> {
    call(reqwest::Method::GET, path, None).await
}

/// What's playing: (song, artists, track id, playing?, shuffle, repeat, volume).
pub async fn now() -> Result<Value> {
    let p = get("/me/player").await?;
    if p.is_null() {
        return Ok(Value::Null);
    }
    let item = &p["item"];
    let artists = item["artists"].as_array().map(|a| a.iter().filter_map(|x| x["name"].as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    // the album art about 300 pixels across (Spotify lists the sizes biggest first)
    let art = item["album"]["images"]
        .as_array()
        .and_then(|imgs| imgs.iter().find(|i| i["width"].as_u64().is_some_and(|w| w <= 320)).or(imgs.last()))
        .and_then(|i| i["url"].as_str())
        .unwrap_or("");
    Ok(json!({
        "song": item["name"], "artists": artists, "id": item["id"], "playing": p["is_playing"],
        "shuffle": p["shuffle_state"], "repeat": p["repeat_state"], "volume": p["device"]["volume_percent"],
        "device": p["device"]["name"], "album": item["album"]["name"], "art": art,
        "pos": p["progress_ms"], "dur": item["duration_ms"],
    }))
}

/// Album art for the bot: downloaded, cut square, scaled to `size` and turned into the screen's
/// pixel format (RGB565, big-endian), after 4 bytes of width and height.
pub async fn art_frame(url: &str, size: u32) -> Result<Vec<u8>> {
    let resp = crate::httpcap::client().get(url).timeout(Duration::from_secs(10)).send().await?;
    let bytes = crate::httpcap::bytes(resp, crate::httpcap::CAP_IMG, "Spotify").await?;
    picture_frame(bytes, size).await
}

/// The same from a picture file's bytes.
pub async fn picture_frame(bytes: Vec<u8>, size: u32) -> Result<Vec<u8>> {
    tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
        let img = image::load_from_memory(&bytes).context("the cover isn't a picture I can read")?.to_rgb8();
        let (w, h) = img.dimensions();
        let side = w.min(h);
        let sq = image::imageops::crop_imm(&img, (w - side) / 2, (h - side) / 2, side, side).to_image();
        let small = image::imageops::resize(&sq, size, size, image::imageops::FilterType::Triangle);
        let mut out = Vec::with_capacity(4 + (size * size * 2) as usize);
        out.extend_from_slice(&(size as u16).to_le_bytes());
        out.extend_from_slice(&(size as u16).to_le_bytes());
        for p in small.pixels() {
            let [r, g, b] = p.0;
            let v: u16 = ((r as u16 >> 3) << 11) | ((g as u16 >> 2) << 5) | (b as u16 >> 3);
            out.extend_from_slice(&v.to_be_bytes());
        }
        Ok(out)
    })
    .await?
}

/// The id out of a Spotify link or URI: "https://open.spotify.com/playlist/37i9...?si=x" -> ("playlist", "37i9...").
pub fn parse_uri(s: &str) -> Option<(String, String)> {
    let s = s.trim();
    if let Some(rest) = s.strip_prefix("spotify:") {
        let mut it = rest.split(':');
        return Some((it.next()?.to_string(), it.next()?.to_string()));
    }
    let rest = s.strip_prefix("https://open.spotify.com/")?;
    let mut it = rest.split('?').next()?.split('/').filter(|p| !p.is_empty() && !p.starts_with("intl-"));
    Some((it.next()?.to_string(), it.next()?.to_string()))
}

/// Run a Spotify button. Returns the message for the bot.
pub async fn run(cmd: &str, uri: &str) -> Result<String> {
    use reqwest::Method as M;
    Ok(match cmd {
        "pause" => {
            call(M::PUT, "/me/player/pause", None).await?;
            "Paused".into()
        }
        "play_on" => {
            call(M::PUT, "/me/player/play", None).await?;
            "Playing".into()
        }
        "playpause" => {
            let n = now().await?;
            if n["playing"].as_bool().unwrap_or(false) {
                call(M::PUT, "/me/player/pause", None).await?;
                "Paused".into()
            } else {
                call(M::PUT, "/me/player/play", None).await?;
                "Playing".into()
            }
        }
        "next" => {
            call(M::POST, "/me/player/next", None).await?;
            String::new()
        }
        "prev" => {
            call(M::POST, "/me/player/previous", None).await?;
            String::new()
        }
        "like" => {
            let n = now().await?;
            let id = n["id"].as_str().ok_or_else(|| anyhow!("nothing is playing on Spotify"))?.to_string();
            // Spotify's library endpoints since 2026 take URIs; the older /me/tracks ones are kept as a
            // fallback for accounts that still have them
            let uri = enc(&format!("spotify:track:{id}"));
            let saved = match get(&format!("/me/library/contains?uris={uri}")).await {
                Ok(v) => Some(v),
                Err(_) => None,
            };
            let new_api = saved.is_some();
            let saved = match saved {
                Some(v) => v,
                None => get(&format!("/me/tracks/contains?ids={id}")).await?,
            };
            let liked = saved.as_array().and_then(|a| a.first()).and_then(Value::as_bool).unwrap_or(false);
            let song = n["song"].as_str().unwrap_or("the song").to_string();
            let path = if new_api { format!("/me/library?uris={uri}") } else { format!("/me/tracks?ids={id}") };
            if liked {
                call(M::DELETE, &path, None).await?;
                format!("Removed from Liked Songs: {song}")
            } else {
                call(M::PUT, &path, None).await?;
                format!("Liked: {song}")
            }
        }
        "shuffle" => {
            let on = !now().await?["shuffle"].as_bool().unwrap_or(false);
            call(M::PUT, &format!("/me/player/shuffle?state={on}"), None).await?;
            if on { "Shuffle on".into() } else { "Shuffle off".into() }
        }
        "repeat" => {
            let next = match now().await?["repeat"].as_str().unwrap_or("off") {
                "off" => "context",
                "context" => "track",
                _ => "off",
            };
            call(M::PUT, &format!("/me/player/repeat?state={next}"), None).await?;
            match next {
                "context" => "Repeat on".into(),
                "track" => "Repeat this song".into(),
                _ => "Repeat off".into(),
            }
        }
        "vol_up" | "vol_down" => {
            let v = now().await?["volume"].as_i64().ok_or_else(|| anyhow!("this Spotify device has no volume control"))?;
            let to = (v + if cmd == "vol_up" { 10 } else { -10 }).clamp(0, 100);
            call(M::PUT, &format!("/me/player/volume?volume_percent={to}"), None).await?;
            format!("Spotify volume {to}%")
        }
        "now" => {
            let n = now().await?;
            if n.is_null() || n["song"].is_null() {
                "Nothing is playing on Spotify".into()
            } else {
                format!("{} - {}", n["song"].as_str().unwrap_or(""), n["artists"].as_str().unwrap_or(""))
            }
        }
        "play" => {
            let (kind, id) = parse_uri(uri).ok_or_else(|| anyhow!("paste a Spotify link (playlist, album, artist or song) for this button"))?;
            let body = if kind == "track" { json!({"uris": [format!("spotify:track:{id}")]}) } else { json!({"context_uri": format!("spotify:{kind}:{id}")}) };
            call(M::PUT, "/me/player/play", Some(body)).await?;
            "Playing".into()
        }
        other => bail!("unknown Spotify command {other}"),
    })
}

/// For the Integrations page: whether it's set up, and what's playing.
pub async fn status() -> Value {
    let has_id = client_id().is_some();
    if !has_id || !signed_in() {
        return json!({"client_id": has_id, "connected": false, "redirect": redirect_uri()});
    }
    let me = get("/me").await;
    let now = now().await.ok();
    match me {
        Ok(me) => json!({
            "client_id": true, "connected": true, "redirect": redirect_uri(),
            "name": me["display_name"].as_str().or(me["id"].as_str()),
            // Spotify stopped telling apps like this one the account type in 2026, so it's only known
            // when Spotify still says it ("premium" covers Duo and Family too)
            "premium": me["product"].as_str().map(|p| p == "premium"), "now": now,
        }),
        Err(e) => json!({"client_id": true, "connected": signed_in(), "redirect": redirect_uri(), "error": e.to_string()}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uris() {
        assert_eq!(parse_uri("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=abc"), Some(("playlist".into(), "37i9dQZF1DXcBWIGoYBM5M".into())));
        assert_eq!(parse_uri("https://open.spotify.com/intl-de/album/1A2B"), Some(("album".into(), "1A2B".into())));
        assert_eq!(parse_uri("spotify:track:6rqhFgbbKwnb9MLmUQDhG6"), Some(("track".into(), "6rqhFgbbKwnb9MLmUQDhG6".into())));
        assert_eq!(parse_uri("hello"), None);
        // RFC 7636 appendix B
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }
}
