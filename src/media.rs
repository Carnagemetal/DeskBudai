//! What's playing on this PC, whatever plays it: Windows' own list of media (what the volume pop-up shows), and VLC through
//! its built-in web page, because VLC isn't on that list. Titles are never logged.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tracing::warn;

use crate::app::hub;
use crate::tv;

/// The apps known by name: id, name, and what Windows' name for the app has in it.
const KNOWN: [(&str, &str, &[&str]); 15] = [
    ("spotify", "Spotify", &["spotify"]),
    ("browser", "YouTube and Other Websites", &["chrome", "msedge", "firefox", "308046b0af4a39cb", "brave", "opera", "vivaldi"]),
    ("vlc", "VLC", &["vlc", "videolan"]),
    ("jellyfin", "Jellyfin", &["jellyfin"]),
    ("plex", "Plex", &["plex"]),
    ("applemusic", "Apple Music", &["applemusic"]),
    ("tidal", "TIDAL", &["tidal"]),
    ("deezer", "Deezer", &["deezer"]),
    ("amazonmusic", "Amazon Music", &["amazonmusic", "amazon music"]),
    ("mediaplayer", "Windows Media Player", &["zunemusic", "zunevideo"]),
    ("itunes", "iTunes", &["itunes"]),
    ("foobar2000", "foobar2000", &["foobar2000"]),
    ("musicbee", "MusicBee", &["musicbee"]),
    ("aimp", "AIMP", &["aimp"]),
    ("winamp", "Winamp", &["winamp"]),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// Windows' name for the app, or "vlc:" for VLC's web page
    pub app: String,
    pub song: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub pos: u64,
    pub dur: u64,
}

/// The id used in the settings: one of the known ones, or Windows' own name for the app.
pub fn kind(app: &str) -> String {
    if let Some((s, _)) = tv::of(app) {
        return s.id().into();
    }
    let low = app.to_lowercase();
    KNOWN.iter().find(|(_, _, has)| has.iter().any(|h| low.contains(h))).map_or(low, |(id, ..)| id.to_string())
}

fn name(id: &str) -> String {
    match KNOWN.iter().find(|k| k.0 == id) {
        Some(k) => k.1.to_string(),
        // "Some.App_8wekyb3d8bbwe!App" or "player.exe"
        None => id.split(['!', '_']).next().unwrap_or(id).trim_end_matches(".exe").to_string(),
    }
}

/// Which one to show: `want` is "auto" or an app's id, `keep` is what's shown now. The list comes with the one Windows puts
/// first at the front.
pub fn pick<'a>(list: &'a [Track], want: &str, keep: &str) -> Option<&'a Track> {
    let ok = || list.iter().filter(|t| !t.song.is_empty() && (want == "auto" || kind(&t.app) == want));
    ok().find(|t| t.playing && t.app == keep).or_else(|| ok().find(|t| t.playing)).or_else(|| ok().find(|t| t.app == keep)).or_else(|| ok().next())
}

/// what's on the bot now: the app ("spotify:" for Spotify's own service), song and artist
pub static NOW: Mutex<Option<(String, String, String)>> = Mutex::new(None);

pub async fn state() -> Value {
    let c = hub().cfg();
    let seen: Vec<String> = list().await.iter().map(|t| kind(&t.app)).collect();
    let mut apps: Vec<Value> = KNOWN.iter().map(|k| json!({"id": k.0, "name": k.1, "open": seen.iter().any(|s| s == k.0)})).collect();
    // something playing that isn't known by name can be picked too, and one picked before stays in the list
    for id in seen.iter().chain([&c.media.source]) {
        if id != "auto" && !apps.iter().any(|a| a["id"] == json!(id)) {
            apps.push(json!({"id": id, "name": name(id), "open": seen.contains(id)}));
        }
    }
    let now = NOW.lock().unwrap().clone().map(|(app, song, artist)| json!({"app": name(&kind(&app)), "song": song, "artist": artist}));
    json!({"source": c.media.source, "apps": apps, "now": now, "vlc_password": hub().key("vlc_password").is_some(), "tv": tv::state()})
}

/// Calls to Windows that haven't come back yet.
static WAITING: AtomicUsize = AtomicUsize::new(0);

/// Ask Windows something, for a few seconds at most: a media app that has stopped answering can keep
/// it waiting for good, and Now Playing with it. None if there was no answer; while several are still
/// waiting, no more are asked.
async fn ask<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            WAITING.fetch_sub(1, Relaxed);
        }
    }
    if WAITING.load(Relaxed) >= 8 {
        return None;
    }
    WAITING.fetch_add(1, Relaxed);
    let done = Done;
    let job = tokio::task::spawn_blocking(move || {
        let _done = done;
        f()
    });
    match tokio::time::timeout(Duration::from_secs(5), job).await {
        Ok(r) => r.ok(),
        Err(_) => {
            warn!("now playing: no answer from Windows about {what}");
            None
        }
    }
}

/// Everything that's playing or paused.
pub async fn list() -> Vec<Track> {
    let (w, v, tvs) = tokio::join!(ask("what's playing", sys::list), vlc(), tv::list());
    let mut l = w.unwrap_or_default();
    // with a VLC plugin for Windows' list, VLC would be there twice
    if let Some(v) = v {
        l.retain(|t| kind(&t.app) != "vlc");
        l.push(v);
    }
    l.extend(tvs);
    l
}

/// The cover as a picture file, or None when there isn't one.
pub async fn cover(app: &str) -> Option<Vec<u8>> {
    if app == "vlc:" {
        let r = vlc_get("/art").await.ok()?;
        return crate::httpcap::bytes(r, crate::httpcap::CAP_IMG, "VLC").await.ok().filter(|b| !b.is_empty());
    }
    if tv::of(app).is_some() {
        return tv::cover(app).await;
    }
    let app = app.to_string();
    ask("the cover", move || sys::cover(&app)).await.flatten()
}

/// "prev", "next" or "playpause" for one app.
pub async fn control(app: &str, cmd: &str) -> Result<()> {
    if app == "vlc:" {
        let c = match cmd {
            "prev" => "pl_previous",
            "next" => "pl_next",
            _ => "pl_pause",
        };
        vlc_get(&format!("/requests/status.json?command={c}")).await?;
        return Ok(());
    }
    if tv::of(app).is_some() {
        return tv::control(app, cmd).await;
    }
    let (app, cmd) = (app.to_string(), cmd.to_string());
    ask("a button", move || sys::control(&app, &cmd)).await.unwrap_or_else(|| Err(anyhow!("the app didn't answer")))
}

// ---------------------------------------------------------------- VLC ---

async fn vlc_get(path: &str) -> Result<reqwest::Response> {
    let pw = hub().key("vlc_password").ok_or_else(|| anyhow!("VLC wants its password: add it on the Integrations page"))?;
    let base = std::env::var("DESKBOT_VLC").unwrap_or_else(|_| "http://127.0.0.1:8080".into());
    static HTTP: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    let http = HTTP.get_or_init(|| reqwest::Client::builder().no_proxy().build().unwrap_or_default());
    let r = http.get(format!("{base}{path}")).basic_auth("", Some(pw)).timeout(Duration::from_millis(1500)).send().await.map_err(|_| anyhow!("VLC isn't answering: open VLC, with its Web interface turned on"))?;
    if r.status().as_u16() == 401 {
        bail!("VLC says that password isn't right");
    }
    r.error_for_status().map_err(|_| anyhow!("VLC couldn't do that"))
}

async fn vlc() -> Option<Track> {
    hub().key("vlc_password")?;
    let r = vlc_get("/requests/status.json").await.ok()?;
    let v: Value = crate::httpcap::json(r, crate::httpcap::CAP_JSON, "VLC").await.ok()?;
    vlc_track(&v)
}

/// For the test button on the page.
pub async fn vlc_test() -> Result<String> {
    let r = vlc_get("/requests/status.json").await?;
    let v: Value = crate::httpcap::json(r, crate::httpcap::CAP_JSON, "VLC").await.context("that wasn't VLC answering")?;
    Ok(match vlc_track(&v) {
        Some(t) => format!("Connected. VLC has {}", t.song),
        None => "Connected. Nothing is playing in VLC".into(),
    })
}

fn vlc_track(v: &Value) -> Option<Track> {
    let state = v["state"].as_str()?;
    if state == "stopped" {
        return None;
    }
    let m = &v["information"]["category"]["meta"];
    let s = |k: &str| m[k].as_str().unwrap_or("").to_string();
    let song = if m["title"].is_string() { s("title") } else { s("filename") };
    Some(Track {
        app: "vlc:".into(),
        song,
        artist: s("artist"),
        album: s("album"),
        playing: state == "playing",
        pos: v["time"].as_u64().unwrap_or(0) * 1000,
        dur: v["length"].as_u64().unwrap_or(0) * 1000,
    })
}

// ------------------------------------------------------------ Windows ---

#[cfg(windows)]
mod sys {
    use super::*;
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };
    use windows::Storage::Streams::DataReader;

    /// Waits for Windows to finish `op`, but not for ever.
    macro_rules! wait {
        ($op:expr) => {{
            let op = $op;
            let until = std::time::Instant::now() + Duration::from_secs(4);
            loop {
                // (0 is "started")
                if op.Status()?.0 != 0 {
                    break op.GetResults();
                }
                if std::time::Instant::now() > until {
                    let _ = op.Cancel();
                    break Err(windows::core::Error::new(windows::Win32::Foundation::E_ABORT, "no answer"));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }};
    }

    /// Windows' list of players, asked for once and kept. Each one asked for stays in memory (here and in Windows' own
    /// media service) however it's let go of, and this is looked at every few seconds.
    static MANAGER: std::sync::Mutex<Option<Manager>> = std::sync::Mutex::new(None);
    fn manager() -> windows::core::Result<Manager> {
        // (held while it's asked for, so two at once don't get one each)
        let mut kept = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = &*kept {
            return Ok(m.clone());
        }
        let m = wait!(Manager::RequestAsync()?)?;
        *kept = Some(m.clone());
        Ok(m)
    }

    fn sessions() -> windows::core::Result<Vec<Session>> {
        let r = from(&manager()?);
        if r.is_err() {
            // (Windows' media service has started again: a new one is asked for next time)
            *MANAGER.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        r
    }
    fn from(m: &Manager) -> windows::core::Result<Vec<Session>> {
        let mut l: Vec<Session> = m.GetSessions()?.into_iter().collect();
        // the one Windows' own controls would work comes first
        if let Some(first) = m.GetCurrentSession().ok().and_then(|s| s.SourceAppUserModelId().ok()) {
            l.sort_by_key(|s| s.SourceAppUserModelId().ok().as_ref() != Some(&first));
        }
        Ok(l)
    }

    fn track(s: &Session) -> windows::core::Result<Track> {
        let p = wait!(s.TryGetMediaPropertiesAsync()?)?;
        let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
        // times are in 100 ns; the position is from when the app last said, so the time since is added
        let (mut pos, mut dur) = (0i64, 0i64);
        if let Ok(t) = s.GetTimelineProperties() {
            let start = t.StartTime().map_or(0, |x| x.Duration);
            dur = t.EndTime().map_or(0, |x| x.Duration) - start;
            pos = t.Position().map_or(0, |x| x.Duration) - start;
            if playing && dur > 0 {
                // Windows counts from 1601
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| (d.as_nanos() / 100) as i64) + 116_444_736_000_000_000;
                pos += t.LastUpdatedTime().map_or(0, |x| (now - x.UniversalTime).max(0));
            }
        }
        let ms = |x: i64| x.max(0) as u64 / 10_000;
        Ok(Track {
            app: s.SourceAppUserModelId()?.to_string(),
            song: p.Title()?.to_string(),
            artist: p.Artist()?.to_string(),
            album: p.AlbumTitle()?.to_string(),
            playing,
            pos: ms(pos.min(dur)),
            dur: ms(dur),
        })
    }

    pub fn list() -> Vec<Track> {
        sessions().unwrap_or_default().iter().filter_map(|s| track(s).ok()).collect()
    }

    fn find(app: &str) -> Option<Session> {
        sessions().ok()?.into_iter().find(|s| s.SourceAppUserModelId().is_ok_and(|a| a.to_string() == app))
    }

    fn picture(s: &Session) -> windows::core::Result<Option<Vec<u8>>> {
        let s = wait!(wait!(s.TryGetMediaPropertiesAsync()?)?.Thumbnail()?.OpenReadAsync()?)?;
        let n = s.Size()?;
        if n == 0 || n > 10_000_000 {
            return Ok(None);
        }
        let r = DataReader::CreateDataReader(&s)?;
        wait!(r.LoadAsync(n as u32)?)?;
        let mut b = vec![0u8; r.UnconsumedBufferLength()? as usize];
        r.ReadBytes(&mut b)?;
        Ok(Some(b))
    }

    pub fn cover(app: &str) -> Option<Vec<u8>> {
        picture(&find(app)?).ok().flatten()
    }

    pub fn control(app: &str, cmd: &str) -> Result<()> {
        let s = find(app).ok_or_else(|| anyhow!("that app has closed"))?;
        let done = match cmd {
            "prev" => wait!(s.TrySkipPreviousAsync()?)?,
            "next" => wait!(s.TrySkipNextAsync()?)?,
            _ => wait!(s.TryTogglePlayPauseAsync()?)?,
        };
        if !done { bail!("the app wouldn't do that") } else { Ok(()) }
    }
}

/// Elsewhere, for tests: DESKBOT_MEDIA_FILE names a JSON list of what's playing ("cover": a picture's path), and the
/// buttons pressed are added to that file's name with .log.
#[cfg(not(windows))]
mod sys {
    use super::*;

    fn read() -> Vec<Value> {
        std::env::var("DESKBOT_MEDIA_FILE").ok().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    pub fn list() -> Vec<Track> {
        let s = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
        let n = |v: &Value, k: &str| v[k].as_u64().unwrap_or(0);
        read().iter().map(|v| Track { app: s(v, "app"), song: s(v, "song"), artist: s(v, "artist"), album: s(v, "album"), playing: v["playing"] == true, pos: n(v, "pos"), dur: n(v, "dur") }).collect()
    }
    pub fn cover(app: &str) -> Option<Vec<u8>> {
        std::fs::read(read().iter().find(|v| v["app"] == app)?["cover"].as_str()?).ok()
    }
    pub fn control(app: &str, cmd: &str) -> Result<()> {
        use std::io::Write;
        let f = std::env::var("DESKBOT_MEDIA_FILE")?;
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(f + ".log")?, "{app} {cmd}")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(app: &str, song: &str, playing: bool) -> Track {
        Track { app: app.into(), song: song.into(), playing, ..Track::default() }
    }
    #[test]
    fn which_app() {
        for (app, id) in [("Spotify.exe", "spotify"), ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "spotify"), ("MSEdge", "browser"), ("308046B0AF4A39CB", "browser"),
            ("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App", "applemusic"), ("com.squirrel.TIDAL.TIDAL", "tidal"), ("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", "mediaplayer"), ("vlc:", "vlc"), ("Odd.Player_1!App", "odd.player_1!app")] {
            assert_eq!(kind(app), id);
        }
        assert_eq!((name("tidal").as_str(), name("odd.player_1!app").as_str(), name("mpv.exe").as_str()), ("TIDAL", "odd.player", "mpv"));
    }
    #[test]
    fn which_one() {
        let l = [t("Chrome", "Paused video", false), t("Spotify.exe", "Song", true), t("vlc:", "Film", true)];
        let app = |want: &str, keep: &str| pick(&l, want, keep).map(|t| t.app.as_str());
        assert_eq!(app("auto", ""), Some("Spotify.exe")); // playing beats paused
        assert_eq!(app("auto", "vlc:"), Some("vlc:")); // stays with the one shown while it plays
        assert_eq!(app("browser", "Spotify.exe"), Some("Chrome")); // only the chosen app
        assert_eq!(app("tidal", ""), None);
        assert_eq!(pick(&[t("Chrome", "", true)], "auto", ""), None); // nothing to show
    }
    #[test]
    fn from_vlc() {
        let v = json!({"state": "paused", "time": 61, "length": 200, "information": {"category": {"meta": {"filename": "a.mkv"}}}});
        assert_eq!(vlc_track(&v), Some(Track { app: "vlc:".into(), song: "a.mkv".into(), pos: 61_000, dur: 200_000, ..Track::default() }));
        assert_eq!(vlc_track(&json!({"state": "stopped"})), None);
    }
}
