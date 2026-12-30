//! Faster speech to text: whisper.cpp's own server, started once with its model loaded, so each "Hey Desk
//! bot" check and each question skips starting a program and loading the model. If the server isn't there or fails, the usual one-off check runs instead.
//!
//! The server only listens on this PC (127.0.0.1). The audio it gets is never logged or saved.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use tracing::{info, warn};

/// Two servers at most: one with the small model for the wake word, one with the main model for
/// questions. (With one model for both, the wake word's does everything.)
pub const WAKE: usize = 0;
pub const MAIN: usize = 1;
pub const WAKE_PORT: u16 = 8772;
/// The main model's port goes by the model, so a server left over from before with another model is
/// never mistaken for the right one.
fn port(slot: usize, cmd: &[String]) -> u16 {
    if slot == WAKE {
        return WAKE_PORT;
    }
    let model = server_for(cmd).map(|x| x.1).unwrap_or_default();
    8800 + (model.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 180) as u16
}
/// The servers started here, and their models: one is stopped when its model changes.
static RUNNING: Mutex<[Option<(tokio::process::Child, String)>; 2]> = Mutex::new([None, None]);
const NAMES: [&str; 2] = ["wake word", "questions"];

fn base(slot: usize, cmd: &[String]) -> String {
    std::env::var("DESKBOT_WAKE_SERVER").unwrap_or_else(|_| format!("http://127.0.0.1:{}", port(slot, cmd)))
}

/// The whisper-server program next to the wake command's whisper-cli, and the model it uses.
pub fn server_for(cmd: &[String]) -> Option<(PathBuf, String)> {
    let (server, model) = server_for_name(cmd)?;
    server.exists().then_some((server, model))
}

/// The same, whether the server is there or not: None if the command isn't whisper's.
fn server_for_name(cmd: &[String]) -> Option<(PathBuf, String)> {
    let prog = Path::new(cmd.first()?);
    let name = prog.file_name()?.to_string_lossy().to_lowercase();
    if !name.starts_with("whisper-cli") && !name.starts_with("main") {
        return None;
    }
    let exe = if cfg!(windows) { "whisper-server.exe" } else { "whisper-server" };
    let server = prog.with_file_name(exe);
    let model = cmd.iter().position(|a| a == "-m" || a == "--model").and_then(|i| cmd.get(i + 1))?.clone();
    Some((server, model))
}

/// The small model that finds where the speech is, kept beside whisper's own.
pub const VAD_MODEL: &str = "ggml-silero-v6.2.0.bin";

/// What has whisper skip the silence, so it makes up fewer words and has less to do. Nothing if that model isn't there.
/// For questions only: a wake word burst is too short to cut. (The padding is so that no word loses its start or end.)
pub fn skip_silence(cmd: &[String]) -> Vec<String> {
    let Some((_, model)) = server_for_name(cmd) else { return vec![] };
    let vad = Path::new(&model).with_file_name(VAD_MODEL);
    if !vad.is_file() {
        return vec![];
    }
    vec!["--vad".into(), "-vm".into(), vad.to_string_lossy().into_owned(), "-vp".into(), "200".into()]
}

/// One model does both jobs, on the wake word's server.
pub fn shared(v: &crate::VoiceCfg) -> bool {
    v.wake_word && (v.wake_stt.is_empty() || v.wake_stt == v.stt)
}

/// When the questions' server was last wanted. Its model takes several hundred MB, so it isn't kept for ever.
static WANTED: Mutex<Option<Instant>> = Mutex::new(None);

/// Someone has started to speak: have the questions' model loaded by the time they've finished.
pub fn warm(v: &crate::VoiceCfg) {
    if crate::parakeet::chosen(v) {
        return crate::parakeet::warm();
    }
    if v.stt.is_empty() || shared(v) || server_for(&v.stt).is_none() {
        return;
    }
    *WANTED.lock().unwrap() = Some(Instant::now());
    let cmd = v.stt.clone();
    tokio::spawn(async move {
        if let Err(e) = ensure(MAIN, &cmd).await {
            warn!("questions: {e:#}; whisper starts afresh for each one");
        }
    });
}

/// Close the questions' server when nobody has asked anything for a while. (Also one left from an earlier run.)
pub async fn rest(v: &crate::VoiceCfg, after: Duration) {
    static CHECKED: Mutex<Option<Instant>> = Mutex::new(None);
    if v.stt.is_empty() || shared(v) || WANTED.lock().unwrap().is_some_and(|t| t.elapsed() < after) {
        return;
    }
    let ours = RUNNING.lock().unwrap()[MAIN].is_some();
    // looking for a leftover one is only worth doing now and then
    if !ours && CHECKED.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_secs(600)) {
        return;
    }
    *CHECKED.lock().unwrap() = Some(Instant::now());
    if ours || alive(MAIN, &v.stt).await {
        let at = port(MAIN, &v.stt);
        let _ = tokio::task::spawn_blocking(move || close(Some(at))).await;
        RUNNING.lock().unwrap()[MAIN] = None;
        info!("questions: whisper is resting until the next one");
    }
}

/// Close whisper servers: the one on this port, or all of ours. They outlive the bridge, so ones started by an
/// earlier run are found by their command line.
pub fn close(port: Option<u16>) {
    if std::env::var("DESKBOT_WAKE_SERVER").is_ok() {
        return;
    }
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, UpdateKind};
    let Ok(mut sys) = sysinfo::System::new() else { return };
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always).without_tasks());
    for p in sys.processes().values() {
        if !p.name().to_string_lossy().to_lowercase().starts_with("whisper-server") {
            continue;
        }
        let cmd: Vec<String> = p.cmd().iter().map(|a| a.to_string_lossy().into_owned()).collect();
        let at = cmd.iter().position(|a| a == "--port").and_then(|i| cmd.get(i + 1)).and_then(|n| n.parse::<u16>().ok());
        if at.is_some_and(|n| port.map_or((8771..8980).contains(&n), |want| want == n)) {
            p.kill();
        }
    }
    if port == Some(WAKE_PORT) {
        RUNNING.lock().unwrap()[WAKE] = None;
    }
}

/// When the server last failed, so it isn't retried on every check.
static BROKEN: [Mutex<Option<Instant>>; 2] = [Mutex::new(None), Mutex::new(None)];
static STARTING: [tokio::sync::Mutex<()>; 2] = [tokio::sync::Mutex::const_new(()), tokio::sync::Mutex::const_new(())];

async fn alive(slot: usize, cmd: &[String]) -> bool {
    reqwest::Client::new().get(base(slot, cmd)).timeout(Duration::from_millis(400)).send().await.is_ok()
}

/// Start the server if it isn't running (one already running from before is used as it is).
pub async fn ensure(slot: usize, cmd: &[String]) -> Result<()> {
    if std::env::var("DESKBOT_WAKE_SERVER").is_ok() || alive(slot, cmd).await {
        return Ok(());
    }
    if BROKEN[slot].lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_secs(600)) {
        bail!("the wake server failed recently");
    }
    let _one = STARTING[slot].lock().await;
    if alive(slot, cmd).await {
        return Ok(());
    }
    let (server, model) = server_for(cmd).ok_or_else(|| anyhow!("no whisper-server next to whisper-cli"))?;
    let threads = std::thread::available_parallelism().map(|n| n.get().clamp(2, if slot == WAKE { 4 } else { 8 })).unwrap_or(4).to_string();
    let mut c = tokio::process::Command::new(&server);
    c.args(["-m", &model, "--host", "127.0.0.1", "--port", &port(slot, cmd).to_string(), "-t", &threads]);
    if slot == WAKE {
        // a burst is 5 s at most: half the usual 30 s window, one try and no second guesses take less than half the
        // work, and heard the wake word more often (48 of 48 test clips, 43 before)
        c.args(["-ac", "768", "-nf", "-bo", "1"]);
    } else {
        c.args(skip_silence(cmd));
    }
    c
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000 | 0x4000); // no window, and other programs go first
    if let Some((mut old, was)) = RUNNING.lock().unwrap()[slot].take_if(|(_, m)| *m != model) {
        info!("{}: the model changed from {was}", NAMES[slot]);
        let _ = old.start_kill();
    }
    match c.spawn() {
        Ok(child) => RUNNING.lock().unwrap()[slot] = Some((child, model.clone())),
        Err(e) => {
            *BROKEN[slot].lock().unwrap() = Some(Instant::now());
            bail!("couldn't start {}: {e}", server.display());
        }
    }
    // loading the small wake model takes a moment
    for _ in 0..60 {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if alive(slot, cmd).await {
            info!("{}: whisper is loaded and waiting", NAMES[slot]);
            return Ok(());
        }
    }
    *BROKEN[slot].lock().unwrap() = Some(Instant::now());
    bail!("the whisper server didn't start");
}

/// Check one burst of speech with the server. `wav` is a whole WAV file.
pub async fn transcribe(slot: usize, cmd: &[String], wav: Vec<u8>, prompt: &str) -> Result<String> {
    if slot == MAIN {
        *WANTED.lock().unwrap() = Some(Instant::now());
    }
    ensure(slot, cmd).await?;
    let mut form = reqwest::multipart::Form::new()
        .part("file", reqwest::multipart::Part::bytes(wav).file_name("wake.wav").mime_str("audio/wav")?)
        .text("response_format", "json")
        .text("temperature", "0.0")
        .text("prompt", prompt.to_string());
    // the language the command asks for, if it does
    if let Some(l) = cmd.iter().position(|a| a == "-l" || a == "--language").and_then(|i| cmd.get(i + 1)) {
        form = form.text("language", l.clone());
    }
    let r = reqwest::Client::new().post(format!("{}/inference", base(slot, cmd))).multipart(form).timeout(Duration::from_secs(15)).send().await;
    match r {
        Ok(r) if r.status().is_success() => {
            let v: serde_json::Value = r.json().await?;
            Ok(v["text"].as_str().unwrap_or("").trim().to_string())
        }
        Ok(r) => {
            *BROKEN[slot].lock().unwrap() = Some(Instant::now());
            warn!("{}: whisper server said {}; doing it the usual way for a while", NAMES[slot], r.status());
            bail!("server error")
        }
        Err(e) => {
            *BROKEN[slot].lock().unwrap() = Some(Instant::now());
            warn!("{}: whisper server didn't answer ({e}); doing it the usual way for a while", NAMES[slot]);
            bail!("server error")
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_server() {
        let dir = std::env::temp_dir().join("deskbot_wakesrv_test");
        let _ = std::fs::create_dir_all(&dir);
        let exe = if cfg!(windows) { "whisper-server.exe" } else { "whisper-server" };
        std::fs::write(dir.join(exe), b"").unwrap();
        let cli = dir.join("whisper-cli").to_string_lossy().into_owned();
        // silence is skipped only once its model is beside whisper's, and only for whisper
        let own: Vec<String> = [cli.clone(), "-m".into(), dir.join("m.bin").to_string_lossy().into_owned()].into();
        let _ = std::fs::remove_file(dir.join(super::VAD_MODEL));
        assert!(super::skip_silence(&own).is_empty());
        std::fs::write(dir.join(super::VAD_MODEL), b"").unwrap();
        assert_eq!(super::skip_silence(&own)[0], "--vad");
        assert!(super::skip_silence(&["other".to_string(), "-m".into(), own[2].clone()]).is_empty());
        let cmd: Vec<String> = [cli.as_str(), "-m", "models/tiny.bin", "-nt", "-f", "{wav}"].iter().map(|s| s.to_string()).collect();
        let (s, m) = super::server_for(&cmd).unwrap();
        assert!(s.ends_with(exe));
        assert_eq!(m, "models/tiny.bin");
        assert!(super::server_for(&["piper".to_string()]).is_none());
    }
}
