//! The setup wizard's installers. Each one only fetches or runs a fixed, official thing:
//!
//! - speech: whisper.cpp (speech to text) from its GitHub releases, two Whisper models from its
//!   Hugging Face page, Piper (the bot's voice) from its GitHub release, and one Piper voice. Then
//!   the voice commands in the config are set, if they aren't working already.
//! - tools: the ESP32 Rust toolchain (espup), espflash, Node.js (winget), Claude Code and Codex (npm).
//!
//! Nothing is downloaded or run that is already there. Progress goes to the app's log.

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;

use crate::app::hub;

// Fixed versions, each with its checksum, so what's downloaded is what was checked. To move to a newer one, change both.
const WHISPER_ZIP: &str = "https://github.com/ggml-org/whisper.cpp/releases/download/v1.9.2/whisper-bin-x64.zip";
const WHISPER_SUM: Sum = Sum::Sha256("49dcc16de826f20bd53d44f947a1ae49dfa81f86cad67a64d80820cb192d674a");
const PIPER_ZIP: &str = "https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_windows_amd64.zip";
const PIPER_SUM: Sum = Sum::Sha256("f3c58906402b24f3a96d92145f58acba6d86c9b5db896d207f78dc80811efcea");
const STT_MODEL: &str = "ggml-small.en.bin";
const WAKE_MODEL: &str = "ggml-tiny.en.bin";
// from whisper.cpp's own list, models/README.md
const STT_SUM: Sum = Sum::Sha1("db8a495a91d927739e50b3fc1cc4c6b8f6c2d022");
const WAKE_SUM: Sum = Sum::Sha1("c78c86eb1a8faa21b369bcd33207cc90d64ae9df");
const VAD_SUM: Sum = Sum::Sha256("2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987");
pub const DEFAULT_VOICE: &str = "en_GB-northern_english_male-medium";

/// A download address; tests point these at a stand-in server.
pub(crate) fn base(var: &str, default: &str) -> String {
    std::env::var(var).ok().filter(|v| on_this_pc(v)).unwrap_or_else(|| default.to_string())
}
/// An address on this PC itself, for the tests' stand-ins. ("http://127.0.0.1:80@somewhere.else/" isn't one.)
pub(crate) fn on_this_pc(url: &str) -> bool {
    url.starts_with("http://127.0.0.1:") && reqwest::Url::parse(url).is_ok_and(|u| u.host_str() == Some("127.0.0.1") && u.username().is_empty() && u.password().is_none())
}

fn here() -> PathBuf {
    crate::profiles::root() // (every profile shares the programs)
}

fn exe(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.to_string() }
}

/// Where a file is, looking through a folder and its subfolders.
fn find(dir: &Path, name: &str) -> Option<PathBuf> {
    let rd = std::fs::read_dir(dir).ok()?;
    let mut subs = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            subs.push(p);
        } else if p.file_name().is_some_and(|f| f.eq_ignore_ascii_case(name)) {
            return Some(p);
        }
    }
    subs.into_iter().find_map(|s| find(&s, name))
}

/// A path as the config holds it: relative to the bridge folder when it's inside it.
fn rel(p: &Path) -> String {
    p.strip_prefix(here()).unwrap_or(p).to_string_lossy().into_owned()
}

/// Does a voice command point at a program and model that exist?
fn command_works(cmd: &[String]) -> bool {
    let Some(prog) = cmd.first() else { return false };
    let path = |s: &str| {
        let p = Path::new(s);
        if p.is_absolute() { p.to_path_buf() } else { here().join(p) }
    };
    let model_ok = cmd.iter().position(|a| a == "-m" || a == "--model").and_then(|i| cmd.get(i + 1)).is_none_or(|m| path(m).exists());
    (path(prog).exists() || which::which(prog).is_ok()) && model_ok
}

/// What the speech step has already (for the wizard's ticks).
pub fn speech_status() -> Value {
    let cfg = hub().cfg();
    json!({
        "stt": command_works(&cfg.voice.stt),
        "wake_stt": cfg.voice.wake_stt.is_empty() || command_works(&cfg.voice.wake_stt),
        "tts": command_works(&cfg.voice.tts),
        "voices": crate::voices::installed().len(),
    })
}

/// What a download has to add up to.
#[derive(Clone, Copy)]
pub(crate) enum Sum {
    Sha256(&'static str),
    Sha1(&'static str),
}

/// Does the file add up? The tests' stand-in downloads aren't the real ones, so theirs are let through.
fn adds_up(file: &Path, sum: Sum, url: &str) -> Result<bool> {
    use sha2::Digest;
    if on_this_pc(url) {
        return Ok(true);
    }
    fn of<D: Digest + std::io::Write>(file: &Path) -> Result<String> {
        let mut h = D::new();
        std::io::copy(&mut std::fs::File::open(file)?, &mut h)?;
        Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }
    Ok(match sum {
        Sum::Sha256(want) => of::<sha2::Sha256>(file)? == want,
        Sum::Sha1(want) => of::<sha1::Sha1>(file)? == want,
    })
}

pub(crate) async fn download(url: &str, dest: &Path, what: &str, sum: Sum) -> Result<()> {
    if let Some(d) = dest.parent() {
        tokio::fs::create_dir_all(d).await?;
    }
    let tmp = dest.with_extension("part");
    let _part = crate::files::Passing(tmp.clone()); // (nothing half finished is left, however it ends)
    hub().log(format!("downloading {what}..."));
    // no time limit on the whole download, but a silent one is given up on
    let mut r = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(60))
        .build()?
        .get(url)
        .header("User-Agent", "deskbot-bridge")
        .send()
        .await
        .with_context(|| format!("can't reach the download for {what}"))?;
    if !r.status().is_success() {
        bail!("downloading {what}: {}", r.status());
    }
    let total = r.content_length().unwrap_or(0);
    let mut f = tokio::fs::File::create(&tmp).await.with_context(|| format!("saving {what}"))?;
    let (mut done, mut last, mut shown) = (0u64, Instant::now(), 0u64);
    while let Some(chunk) = r.chunk().await.with_context(|| format!("downloading {what}"))? {
        f.write_all(&chunk).await?;
        done += chunk.len() as u64;
        crate::downloads::got(done, total);
        if total > 0 && last.elapsed() > Duration::from_secs(2) {
            let pct = done * 100 / total;
            if pct >= shown + 10 {
                hub().log(format!("  {what}: {pct}% of {} MB", total / 1_000_000));
                shown = pct;
            }
            last = Instant::now();
        }
    }
    f.flush().await?;
    drop(f);
    if total > 0 && done != total {
        let _ = tokio::fs::remove_file(&tmp).await;
        bail!("{what} stopped downloading part way: try again");
    }
    crate::downloads::past("Checking").await;
    let (t, u) = (tmp.clone(), url.to_string());
    if !tokio::task::spawn_blocking(move || adds_up(&t, sum, &u)).await?? {
        let _ = tokio::fs::remove_file(&tmp).await;
        bail!("the download of {what} isn't the file DeskBudai expects, so it was deleted. Try again; if it keeps happening, look for a DeskBudai update");
    }
    tokio::fs::rename(&tmp, dest).await.with_context(|| format!("saving {what}"))?;
    Ok(())
}

/// Unpack a zip into a folder. If everything in it sits in one top folder, that folder is left
/// out when `strip_top` is set. Paths that would land outside the folder are refused.
/// Unpack a whole zip (for updates).
pub fn unzip_to(zip: &Path, to: &Path) -> Result<()> {
    unzip(zip, to, false)
}

fn unzip(zip: &Path, to: &Path, strip_top: bool) -> Result<()> {
    let f = std::fs::File::open(zip)?;
    let mut a = zip::ZipArchive::new(f).context("the download isn't a zip file")?;
    let names: Vec<PathBuf> = (0..a.len()).filter_map(|i| a.by_index(i).ok().and_then(|e| e.enclosed_name())).collect();
    let top = names.first().and_then(|p| p.components().next()).map(|c| c.as_os_str().to_owned());
    // strip only when every entry is inside the same top folder
    let strip = strip_top
        && names.iter().any(|p| p.components().count() > 1)
        && top.as_ref().is_some_and(|t| names.iter().all(|p| p.components().next().map(|c| c.as_os_str()) == Some(t.as_os_str())));
    for i in 0..a.len() {
        let mut e = a.by_index(i)?;
        let Some(name) = e.enclosed_name() else { bail!("the zip has an unsafe file name") };
        let name = if strip { name.components().skip(1).collect::<PathBuf>() } else { name };
        if name.as_os_str().is_empty() {
            continue;
        }
        let out = to.join(&name);
        if e.is_dir() {
            std::fs::create_dir_all(&out)?;
            continue;
        }
        if let Some(d) = out.parent() {
            std::fs::create_dir_all(d)?;
        }
        let mut w = std::fs::File::create(&out).with_context(|| format!("writing {}", out.display()))?;
        std::io::copy(&mut e, &mut w)?;
    }
    Ok(())
}

/// Install speech: whisper.cpp and its models, Piper and a voice, then set the voice commands.
pub async fn speech() -> Result<String> {
    if !cfg!(windows) && std::env::var("DESKBOT_WHISPER_URL").is_err() {
        bail!("the speech installer downloads Windows programs: on this system install whisper.cpp and Piper yourself");
    }
    let root = here();
    let wdir = root.join("whisper");
    let mut done = Vec::new();
    let (have_cli, have_piper) = (find(&wdir, &exe("whisper-cli")).is_some(), find(&root.join("piper"), &exe("piper")).is_some());
    let missing = [!have_cli, !wdir.join(STT_MODEL).exists(), !wdir.join(WAKE_MODEL).exists(), !wdir.join(crate::wakesrv::VAD_MODEL).exists(), !have_piper, crate::voices::installed().is_empty()];
    crate::downloads::parts(missing.iter().filter(|m| **m).count());

    // speech to text
    let cli = match find(&wdir, &exe("whisper-cli")) {
        Some(p) => p,
        None => {
            let url = base("DESKBOT_WHISPER_URL", WHISPER_ZIP);
            let zip = wdir.join("whisper-bin-x64.zip");
            crate::downloads::part("whisper.cpp");
            download(&url, &zip, "whisper.cpp", WHISPER_SUM).await?;
            crate::downloads::line("Unpacking");
            unzip(&zip, &wdir, true)?;
            let _ = std::fs::remove_file(&zip);
            done.push("whisper.cpp");
            find(&wdir, &exe("whisper-cli")).ok_or_else(|| anyhow!("whisper.cpp unpacked, but there's no whisper-cli in it"))?
        }
    };
    let hf = base("DESKBOT_HF_BASE", "https://huggingface.co");
    for (model, what, sum) in [(STT_MODEL, "the speech model (about 480 MB)", STT_SUM), (WAKE_MODEL, "the wake word model (about 75 MB)", WAKE_SUM)] {
        let dest = wdir.join(model);
        if !dest.exists() {
            crate::downloads::part(if model == STT_MODEL { "the model" } else { "the wake word model" });
            download(&format!("{hf}/ggerganov/whisper.cpp/resolve/main/{model}"), &dest, what, sum).await?;
            done.push(if model == STT_MODEL { "speech model" } else { "wake word model" });
        }
    }

    // (questions work without it, so a download that fails doesn't stop the rest)
    let vad = wdir.join(crate::wakesrv::VAD_MODEL);
    if !vad.exists() {
        crate::downloads::part("silence skipping");
        let url = format!("{hf}/ggml-org/whisper-vad/resolve/main/{}", crate::wakesrv::VAD_MODEL);
        match download(&url, &vad, "the silence skipping model (about 1 MB)", VAD_SUM).await {
            Ok(()) => done.push("silence skipping"),
            Err(e) => hub().log(format!("silence skipping wasn't installed: {e:#}")),
        }
    }

    // the bot's voice
    let piper = match find(&root.join("piper"), &exe("piper")) {
        Some(p) => p,
        None => {
            let url = base("DESKBOT_PIPER_URL", PIPER_ZIP);
            let zip = root.join("piper_windows_amd64.zip");
            crate::downloads::part("Piper");
            download(&url, &zip, "Piper", PIPER_SUM).await?;
            crate::downloads::line("Unpacking");
            // the zip holds a "piper" folder
            unzip(&zip, &root, false)?;
            let _ = std::fs::remove_file(&zip);
            done.push("Piper");
            find(&root.join("piper"), &exe("piper")).ok_or_else(|| anyhow!("Piper unpacked, but there's no piper program in it"))?
        }
    };
    if crate::voices::installed().is_empty() {
        crate::downloads::part("a voice");
        hub().log(format!("downloading the voice {DEFAULT_VOICE}..."));
        crate::voices::download(DEFAULT_VOICE).await?;
        done.push("a voice");
    }

    // point the config at them, keeping anything that already works
    let cfg = hub().cfg();
    let _saving = hub().saving();
    let mut raw = hub().raw.lock().unwrap().clone();
    let mut changed = Vec::new();
    if !command_works(&cfg.voice.stt) {
        raw["voice"]["stt"] = json!([rel(&cli), "-m", rel(&wdir.join(STT_MODEL)), "-nt", "-np", "-f", "{wav}"]);
        changed.push("speech to text");
    }
    if !command_works(&cfg.voice.wake_stt) {
        raw["voice"]["wake_stt"] = json!([rel(&cli), "-m", rel(&wdir.join(WAKE_MODEL)), "-nt", "-np", "-ac", "256", "-f", "{wav}"]);
        changed.push("wake word");
    }
    if !command_works(&cfg.voice.tts) {
        let voice = crate::voices::installed()
            .into_iter()
            .find(|v| v["file"].as_str().is_some_and(|f| f.starts_with(DEFAULT_VOICE)))
            .or_else(|| crate::voices::installed().into_iter().next())
            .and_then(|v| v["path"].as_str().map(String::from))
            .ok_or_else(|| anyhow!("no voice installed"))?;
        raw["voice"]["tts"] = json!([rel(&piper), "--model", rel(Path::new(&voice)), "--output_file", "{wav}"]);
        changed.push("voice");
    }
    if !changed.is_empty() {
        hub().write_raw(raw)?;
        hub().event(json!({"k": "state"}));
    }
    Ok(match (done.is_empty(), changed.is_empty()) {
        (true, true) => "speech was already set up".into(),
        _ => format!(
            "speech is set up{}{}",
            if done.is_empty() { String::new() } else { format!(": installed {}", done.join(", ")) },
            if changed.is_empty() { String::new() } else { format!("; set the {} command{}", changed.join(", "), if changed.len() > 1 { "s" } else { "" }) }
        ),
    })
}

/// The tools the wizard can install, each a fixed list of commands.
pub fn tool_steps(what: &str) -> Option<(&'static str, Vec<(&'static str, Vec<&'static str>)>)> {
    let winget = |id: &'static str| ("winget", vec!["install", "-e", "--id", id, "--accept-source-agreements", "--accept-package-agreements"]);
    Some(match what {
        "esp" => ("the ESP32 toolchain", vec![("cargo", vec!["install", "espup", "--locked"]), ("espup", vec!["install"])]),
        "espflash" => ("espflash", vec![("cargo", vec!["install", "espflash", "--locked"])]),
        "node" => ("Node.js", vec![winget("OpenJS.NodeJS.LTS")]),
        "claude" => ("Claude Code", vec![("npm", vec!["install", "-g", "@anthropic-ai/claude-code"])]),
        "codex" => ("Codex", vec![("npm", vec!["install", "-g", "@openai/codex"])]),
        _ => return None,
    })
}

/// After installing, pick up the new PATH from Windows so the new commands can be found
/// without restarting the bridge.
pub async fn refresh_path() {
    #[cfg(windows)]
    {
        let o = tokio::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "[Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User')"])
            .stdin(std::process::Stdio::null())
            .output()
            .await;
        if let Ok(o) = o {
            let fresh = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if o.status.success() && !fresh.is_empty() {
                // keep anything this process added, then the fresh entries
                let mut parts: Vec<String> = std::env::var("PATH").unwrap_or_default().split(';').map(String::from).collect();
                for p in fresh.split(';') {
                    if !p.is_empty() && !parts.iter().any(|x| x.eq_ignore_ascii_case(p)) {
                        parts.push(p.to_string());
                    }
                }
                // Windows keeps the environment behind a lock, so this is safe with other threads
                unsafe { std::env::set_var("PATH", parts.join(";")) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_stand_in_is_only_on_this_pc() {
        assert!(super::on_this_pc("http://127.0.0.1:8123") && super::on_this_pc("http://127.0.0.1:8123/v1/x.exe"));
        for u in ["http://127.0.0.1:80@example.com/x.exe", "http://127.0.0.1:pw@example.com/", "https://127.0.0.1:1/", "http://127.0.0.1.example.com:1/", "http://example.com/"] {
            assert!(!super::on_this_pc(u), "{u}");
        }
    }
}
