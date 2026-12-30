//! What's playing on your own media server, Jellyfin or Plex, on any TV, phone or browser: for Now Playing (media.rs).
//! Only the server's own address is asked. Titles and keys are never logged.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use reqwest::Method;
use serde_json::{Value, json};

use crate::app::hub;
use crate::media::Track;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Server {
    Jellyfin,
    Plex,
}
use Server::{Jellyfin, Plex};

impl Server {
    pub fn id(self) -> &'static str {
        if self == Jellyfin { "jellyfin" } else { "plex" }
    }
    fn name(self) -> &'static str {
        if self == Jellyfin { "Jellyfin" } else { "Plex" }
    }
    pub fn key(self) -> &'static str {
        if self == Jellyfin { "jellyfin_key" } else { "plex_token" }
    }
    /// its address, and whose viewing to show ("" for everyone's)
    fn cfg(self) -> (String, String) {
        let c = hub().cfg().media.clone();
        if self == Jellyfin { (c.jellyfin_url, c.jellyfin_user) } else { (c.plex_url, c.plex_user) }
    }
    fn ready(self) -> bool {
        !self.cfg().0.is_empty() && hub().key(self.key()).is_some()
    }
}

/// The server and player of a track's app: "jellyfin:<session>" or "plex:<player>".
pub fn of(app: &str) -> Option<(Server, &str)> {
    let (s, id) = app.split_once(':')?;
    [Jellyfin, Plex].into_iter().find(|x| x.id() == s).map(|x| (x, id))
}

async fn call(s: Server, method: Method, path: &str, player: Option<&str>) -> Result<reqwest::Response> {
    let (url, name) = (s.cfg().0, s.name());
    let key = hub().key(s.key()).filter(|_| !url.is_empty()).ok_or_else(|| anyhow!("{name} needs its address and key"))?;
    static HTTP: OnceLock<reqwest::Client> = OnceLock::new();
    // the key goes to this address and nowhere else
    let http = HTTP.get_or_init(|| reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).build().unwrap_or_default());
    let mut r = http.request(method, format!("{url}{path}")).header("Accept", "application/json").timeout(Duration::from_secs(3));
    r = match s {
        Jellyfin => r.header("Authorization", format!("MediaBrowser Token=\"{key}\", Client=\"DeskBudai\", Device=\"DeskBudai\", DeviceId=\"deskbudai\", Version=\"1\"")),
        Plex => r.header("X-Plex-Token", key).header("X-Plex-Client-Identifier", "deskbudai").header("X-Plex-Product", "DeskBudai"),
    };
    if let Some(p) = player {
        r = r.header("X-Plex-Target-Client-Identifier", p);
    }
    let r = r.send().await.map_err(|_| anyhow!("{name} isn't answering at that address"))?;
    match r.status().as_u16() {
        200..=299 => Ok(r),
        401 | 403 => bail!("{name} says that key isn't right"),
        300..=399 => bail!("{name} has moved: use the address your browser ends up at"),
        _ => bail!("{name} couldn't do that"),
    }
}

/// "S2 E5", for an episode
fn episode(season: &Value, number: &Value) -> String {
    match (season.as_u64(), number.as_u64()) {
        (Some(s), Some(e)) => format!("S{s} E{e}"),
        (None, Some(e)) => format!("Episode {e}"),
        _ => String::new(),
    }
}

/// Each player's track and where its cover is.
fn jellyfin(v: &Value, who: &str) -> Vec<(Track, String)> {
    let ms = |v: &Value| v.as_i64().unwrap_or(0).max(0) as u64 / 10_000;
    v.as_array().into_iter().flatten().filter(|s| s["NowPlayingItem"].is_object() && (who.is_empty() || s["UserName"] == who)).filter_map(|s| {
        let (i, p) = (&s["NowPlayingItem"], &s["PlayState"]);
        let t = |k: &str| i[k].as_str().unwrap_or("").to_string();
        let (id, item) = (s["Id"].as_str()?, i["Id"].as_str()?);
        if !plain(id) || !plain(item) {
            return None;
        }
        let show = t("SeriesName");
        let (artist, album) = if show.is_empty() {
            (i["Artists"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default(), t("Album"))
        } else {
            (show, episode(&i["ParentIndexNumber"], &i["IndexNumber"]))
        };
        let track = Track { app: format!("jellyfin:{id}"), song: t("Name"), artist, album, playing: p["IsPaused"] != true, pos: ms(&p["PositionTicks"]), dur: ms(&i["RunTimeTicks"]) };
        Some((track, format!("/Items/{item}/Images/Primary?maxWidth=400")))
    }).collect()
}

fn plex(v: &Value, who: &str) -> Vec<(Track, String)> {
    v["MediaContainer"]["Metadata"].as_array().into_iter().flatten().filter(|m| who.is_empty() || m["User"]["title"] == who).filter_map(|m| {
        let t = |k: &str| m[k].as_str().unwrap_or("").to_string();
        let id = m["Player"]["machineIdentifier"].as_str().filter(|i| plain(i))?;
        let (artist, album) = match m["type"].as_str() {
            Some("episode") => (t("grandparentTitle"), episode(&m["parentIndex"], &m["index"])),
            Some("track") => (if m["originalTitle"].is_string() { t("originalTitle") } else { t("grandparentTitle") }, t("parentTitle")),
            _ => (String::new(), m["year"].as_u64().map(|y| y.to_string()).unwrap_or_default()),
        };
        let n = |k: &str| m[k].as_u64().unwrap_or(0);
        let track = Track { app: format!("plex:{id}"), song: t("title"), artist, album, playing: m["Player"]["state"] != "paused", pos: n("viewOffset"), dur: n("duration") };
        // only ever a path on the server itself
        let cover = [t("thumb"), t("parentThumb"), t("grandparentThumb")].into_iter().find(|p| p.starts_with('/') && !p.starts_with("//")).unwrap_or_default();
        Some((track, cover))
    }).collect()
}

/// An id that's safe in an address or a header.
fn plain(id: &str) -> bool {
    !id.is_empty() && id.len() <= 100 && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// where each track's cover is
static COVERS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
/// what each player last said (song and place in it), and when: servers only hear from a player every ten seconds or so
static HEARD: Mutex<Option<HashMap<String, (String, u64, Instant)>>> = Mutex::new(None);
/// a server that didn't answer is left alone for half a minute
static DOWN: Mutex<[Option<Instant>; 2]> = Mutex::new([None; 2]);

async fn ask(s: Server) -> Result<Vec<(Track, String)>> {
    let path = if s == Jellyfin { "/Sessions?activeWithinSeconds=60" } else { "/status/sessions" };
    let r = call(s, Method::GET, path, None).await?;
    let v: Value = crate::httpcap::json(r, crate::httpcap::CAP_JSON, s.name()).await.with_context(|| format!("that wasn't {} answering", s.name()))?;
    let who = s.cfg().1;
    Ok(if s == Jellyfin { jellyfin(&v, &who) } else { plex(&v, &who) })
}

async fn tracks(s: Server) -> Vec<(Track, String)> {
    let n = s as usize;
    if !s.ready() || DOWN.lock().unwrap()[n].is_some_and(|t| t.elapsed() < Duration::from_secs(30)) {
        return vec![];
    }
    let r = ask(s).await;
    DOWN.lock().unwrap()[n] = r.is_err().then(Instant::now);
    r.unwrap_or_default()
}

/// A server's address or key has changed: ask it again straight away.
pub fn poke() {
    *DOWN.lock().unwrap() = [None; 2];
}

/// What's playing or paused on both.
pub async fn list() -> Vec<Track> {
    let (mut l, p) = tokio::join!(tracks(Jellyfin), tracks(Plex));
    l.extend(p);
    let (mut covers, mut heard) = (HashMap::new(), HashMap::new());
    let mut old = HEARD.lock().unwrap();
    let old = old.get_or_insert_with(HashMap::new);
    let l: Vec<Track> = l.into_iter().map(|(mut t, cover)| {
        covers.insert(t.app.clone(), cover);
        // the time since it last said where it was is added on
        let said = match old.get(&t.app) {
            Some(o) if t.playing && o.0 == t.song && o.1 == t.pos => o.clone(),
            _ => (t.song.clone(), t.pos, Instant::now()),
        };
        if t.playing {
            t.pos += said.2.elapsed().as_millis() as u64;
            if t.dur > 0 {
                t.pos = t.pos.min(t.dur);
            }
        }
        heard.insert(t.app.clone(), said);
        t
    }).collect();
    *old = heard;
    *COVERS.lock().unwrap() = Some(covers);
    l
}

pub async fn cover(app: &str) -> Option<Vec<u8>> {
    let (s, _) = of(app)?;
    let path = COVERS.lock().unwrap().as_ref()?.get(app).filter(|p| !p.is_empty())?.clone();
    // the last one is kept, so it isn't fetched again every few seconds
    static LAST: Mutex<Option<(String, Vec<u8>)>> = Mutex::new(None);
    let at = format!("{app} {path}");
    if let Some(l) = LAST.lock().unwrap().as_ref().filter(|l| l.0 == at) {
        return Some(l.1.clone());
    }
    let r = call(s, Method::GET, &path, None).await.ok()?;
    let b = crate::httpcap::bytes(r, crate::httpcap::CAP_IMG, s.name()).await.ok()?;
    if b.is_empty() || b.len() > 10_000_000 {
        return None;
    }
    *LAST.lock().unwrap() = Some((at, b.clone()));
    Some(b)
}

pub async fn control(app: &str, cmd: &str) -> Result<()> {
    let (s, id) = of(app).ok_or_else(|| anyhow!("no such player"))?;
    match s {
        Jellyfin => {
            let c = match cmd {
                "prev" => "PreviousTrack",
                "next" => "NextTrack",
                _ => "PlayPause",
            };
            call(s, Method::POST, &format!("/Sessions/{id}/Playing/{c}"), None).await?;
        }
        Plex => {
            // Plex has no "the other way", so what it's doing now decides
            let playing = ask(s).await?.iter().any(|(t, _)| t.app == app && t.playing);
            let c = match cmd {
                "prev" => "skipPrevious",
                "next" => "skipNext",
                _ if playing => "pause",
                _ => "play",
            };
            static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            call(s, Method::GET, &format!("/player/playback/{c}?commandID={n}"), Some(id)).await.map_err(|_| anyhow!("this Plex player doesn't take buttons from other apps"))?;
        }
    }
    Ok(())
}

/// For the page: the addresses, whether each key is saved, and nothing secret.
pub fn state() -> Value {
    let one = |s: Server| {
        let (url, user) = s.cfg();
        json!({"url": url, "user": user, "key": hub().key(s.key()).is_some(), "down": DOWN.lock().unwrap()[s as usize].is_some()})
    };
    json!({"jellyfin": one(Jellyfin), "plex": one(Plex)})
}

/// The test button: whether it answers, and the names to choose from.
pub async fn test(id: &str) -> Result<Value> {
    let s = if id == "plex" { Plex } else { Jellyfin };
    let l = ask(s).await?;
    let v: Value = match call(s, Method::GET, if s == Jellyfin { "/Users" } else { "/accounts" }, None).await {
        Ok(r) => crate::httpcap::json(r, crate::httpcap::CAP_JSON, s.name()).await.unwrap_or_default(),
        Err(_) => Value::Null, // (only for the list of names)
    };
    let (list, k) = if s == Jellyfin { (&v, "Name") } else { (&v["MediaContainer"]["Account"], "name") };
    let users: Vec<&str> = list.as_array().into_iter().flatten().filter_map(|u| u[k].as_str()).filter(|n| !n.is_empty()).collect();
    poke();
    crate::watch::NP_POKE.notify_one();
    let text = match l.len() {
        0 => "Connected. Nothing is playing right now.".to_string(),
        n => format!("Connected. {n} playing now."),
    };
    Ok(json!({"text": text, "users": users}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn from_jellyfin() {
        let v = json!([
            {"Id": "a1", "UserName": "Robin"},
            {"Id": "b2", "UserName": "Robin", "PlayState": {"PositionTicks": 600_000_000u64, "IsPaused": true},
             "NowPlayingItem": {"Id": "i9", "Name": "Pilot", "SeriesName": "A Show", "ParentIndexNumber": 1, "IndexNumber": 3, "RunTimeTicks": 12_000_000_000u64}},
            {"Id": "c3", "UserName": "Sam", "PlayState": {}, "NowPlayingItem": {"Id": "i8", "Name": "Song", "Artists": ["A", "B"], "Album": "LP"}},
            {"Id": "../x", "UserName": "Robin", "NowPlayingItem": {"Id": "i7", "Name": "Odd"}},
        ]);
        let all = jellyfin(&v, "");
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].0, Track { app: "jellyfin:b2".into(), song: "Pilot".into(), artist: "A Show".into(), album: "S1 E3".into(), playing: false, pos: 60_000, dur: 1_200_000 });
        assert_eq!((all[1].0.artist.as_str(), all[1].0.playing), ("A, B", true));
        assert_eq!(jellyfin(&v, "Sam").len(), 1);
    }
    #[test]
    fn from_plex() {
        let v = json!({"MediaContainer": {"Metadata": [
            {"type": "movie", "title": "Film", "year": 1999, "thumb": "/library/metadata/5/thumb/1", "duration": 5000, "viewOffset": 100, "User": {"title": "Robin"}, "Player": {"machineIdentifier": "tv-1", "state": "playing"}},
            {"type": "track", "title": "Song", "grandparentTitle": "Band", "parentTitle": "LP", "thumb": "http://elsewhere/x", "User": {"title": "Sam"}, "Player": {"machineIdentifier": "ph", "state": "paused"}},
        ]}});
        let all = plex(&v, "");
        assert_eq!(all[0], (Track { app: "plex:tv-1".into(), song: "Film".into(), album: "1999".into(), playing: true, pos: 100, dur: 5000, ..Track::default() }, "/library/metadata/5/thumb/1".into()));
        assert_eq!((all[1].0.artist.as_str(), all[1].0.playing, all[1].1.as_str()), ("Band", false, ""));
        assert_eq!(plex(&v, "Robin").len(), 1);
        assert_eq!(plex(&json!({"MediaContainer": {"size": 0}}), "").len(), 0);
    }
}
