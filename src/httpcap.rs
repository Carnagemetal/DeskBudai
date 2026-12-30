//! A bounded read of an HTTP reply body.
//!
//! Every integration (Spotify, Jellyfin, Plex, Home Assistant, VLC, ...) talks to a server somewhere
//! on the home network. A hostile device pretending to be one of those servers could answer with a
//! reply of any size; reading it whole would use that much of the bridge's memory. These helpers read
//! the body a chunk at a time and give up the moment it would pass a cap, so a giant reply can't
//! exhaust memory. For a normal, small reply the bytes come back exactly as before.

use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Result, bail};

/// The one client for services on the internet, so that a secure connection is used again instead of
/// being set up for every request. Each request still sets its own time limit. A connection left idle
/// is dropped early, as one can die while the PC sleeps.
pub fn client() -> reqwest::Client {
    static C: OnceLock<reqwest::Client> = OnceLock::new();
    C.get_or_init(|| reqwest::Client::builder().pool_idle_timeout(Duration::from_secs(20)).tcp_keepalive(Duration::from_secs(15)).build().unwrap_or_default()).clone()
}

/// Cap for JSON and text replies: 8 MiB.
pub const CAP_JSON: usize = 8 << 20;
/// Cap for artwork and other picture bytes: 16 MiB.
pub const CAP_IMG: usize = 16 << 20;

/// Gathers body chunks, failing the moment the total would pass `cap`.
struct Capped {
    out: Vec<u8>,
    cap: usize,
}
impl Capped {
    fn new(cap: usize) -> Self {
        Self { out: Vec::new(), cap }
    }
    /// Add one chunk, or bail if it would take the body over the cap. Nothing partial is kept.
    fn add(&mut self, chunk: &[u8], name: &str) -> Result<()> {
        if self.out.len() + chunk.len() > self.cap {
            bail!("the reply from {name} was too big");
        }
        self.out.extend_from_slice(chunk);
        Ok(())
    }
}

/// Read a reply body chunk by chunk, up to `cap` bytes. The Content-Length, if the server gives one,
/// is only an early hint: a hostile server can omit or understate it, so the real guard is on the
/// bytes actually read.
pub async fn bytes(mut resp: reqwest::Response, cap: usize, name: &str) -> Result<Vec<u8>> {
    if resp.content_length().is_some_and(|len| len > cap as u64) {
        bail!("the reply from {name} was too big");
    }
    let mut body = Capped::new(cap);
    while let Some(chunk) = resp.chunk().await? {
        body.add(&chunk, name)?;
    }
    Ok(body.out)
}

/// Read a capped body and parse it as JSON.
pub async fn json<T: serde::de::DeserializeOwned>(resp: reqwest::Response, cap: usize, name: &str) -> Result<T> {
    let b = bytes(resp, cap, name).await?;
    Ok(serde_json::from_slice(&b)?)
}

/// Read a capped body as text (lossy UTF-8, as reqwest's own `text()` does for a UTF-8 body).
pub async fn text(resp: reqwest::Response, cap: usize, name: &str) -> Result<String> {
    let b = bytes(resp, cap, name).await?;
    Ok(String::from_utf8_lossy(&b).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_cap_round_trips() {
        let mut body = Capped::new(1000);
        body.add(b"hello ", "Test").unwrap();
        body.add(b"world", "Test").unwrap();
        assert_eq!(body.out, b"hello world");
    }

    #[test]
    fn over_cap_errors_across_chunks() {
        let mut body = Capped::new(8);
        // the first chunk fits
        body.add(&[0u8; 5], "Jellyfin").unwrap();
        // the chunk that would pass the cap is refused, and nothing partial is kept
        let e = body.add(&[0u8; 4], "Jellyfin").unwrap_err();
        assert!(e.to_string().contains("the reply from Jellyfin was too big"));
        assert_eq!(body.out.len(), 5);
    }

    #[test]
    fn exactly_cap_is_allowed() {
        let mut body = Capped::new(4);
        body.add(&[1u8; 4], "VLC").unwrap();
        // one byte more is not
        assert!(body.add(&[1u8; 1], "VLC").is_err());
    }
}
