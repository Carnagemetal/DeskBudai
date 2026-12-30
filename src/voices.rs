//! Piper voices: kept together in one "voices" folder next to the config, listed with readable
//! names, and downloaded from the official Piper voice catalogue (rhasspy/piper-voices on Hugging
//! Face) with a progress bar and checksum check.

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;

use crate::app::hub;

/// Where the catalogue and voices come from; tests point it at a stand-in server.
fn base() -> String {
    std::env::var("DESKBOT_VOICES_BASE")
        .ok()
        .filter(|v| crate::install::on_this_pc(v))
        .unwrap_or_else(|| "https://huggingface.co/rhasspy/piper-voices/resolve/main".into())
}

/// The voices folder.
pub fn dir() -> PathBuf {
    let cfg = hub().cfg();
    let p = Path::new(&cfg.voice.voices_dir);
    if p.is_absolute() { p.to_path_buf() } else { crate::profiles::root().join(p) }
}

/// Which argument of the tts command is the voice model.
pub fn model_arg(tts: &[String]) -> Option<usize> {
    tts.iter().position(|a| a == "--model" || a == "-m").map(|i| i + 1).filter(|&i| i < tts.len())
}

/// The model the bot speaks with now.
pub fn current_model(tts: &[String]) -> Option<PathBuf> {
    model_arg(tts).map(|i| PathBuf::from(&tts[i]))
}

/// "en_GB-alan-medium" -> ("en_GB", "alan", "medium").
fn parts(stem: &str) -> (String, String, String) {
    let mut it = stem.splitn(3, '-');
    let lang = it.next().unwrap_or("").to_string();
    let name = it.next().unwrap_or("").to_string();
    let quality = it.next().unwrap_or("").to_string();
    (lang, name, quality)
}

/// "northern_english_male" -> "Northern english male".
fn nice(name: &str) -> String {
    let s = name.replace('_', " ");
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

/// What a voice in the catalogue is called on the Downloads page.
pub fn label(key: &str) -> String {
    let (code, name, quality) = parts(key);
    if name.is_empty() { key.into() } else { format!("{} ({code}, {quality})", nice(&name)) }
}

/// One voice on this PC, with a readable label.
fn describe(path: &Path) -> Value {
    let file = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    let stem = file.trim_end_matches(".onnx").to_string();
    let (code, name, quality) = parts(&stem);
    // the voice's own config has the language spelled out
    let cfg: Value = std::fs::read_to_string(path.with_extension("onnx.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let lang = cfg["language"]["name_english"].as_str().map(String::from).unwrap_or_else(|| code.clone());
    let country = cfg["language"]["country_english"].as_str().unwrap_or("");
    let language = if country.is_empty() { lang } else { format!("{lang} ({country})") };
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    json!({"file": file, "code": code, "language": language, "name": nice(&name), "quality": quality, "size": size,
           "has_config": path.with_extension("onnx.json").exists()})
}

/// The voices on this PC: the voices folder, plus the folder of the voice in use if it is elsewhere.
pub fn installed() -> Vec<Value> {
    let cfg = hub().cfg();
    let mut dirs = vec![dir()];
    if let Some(d) = current_model(&cfg.voice.tts).and_then(|m| m.parent().map(Path::to_path_buf)) {
        if !same_dir(&d, &dirs[0]) {
            dirs.push(d);
        }
    }
    let mut out = Vec::new();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut files: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "onnx")).collect();
        files.sort();
        for f in files {
            let mut v = describe(&f);
            v["path"] = json!(f.to_string_lossy());
            v["in_voices_dir"] = json!(same_dir(&d, &dir()));
            out.push(v);
        }
    }
    out
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// Move a file, also across drives.
fn move_file(from: &Path, to: &Path) -> Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to).with_context(|| format!("copying {}", from.display()))?;
    std::fs::remove_file(from).with_context(|| format!("removing {}", from.display()))?;
    Ok(())
}

/// Move the voice files (.onnx and .onnx.json) from the folder of the voice in use into the voices
/// folder, and point the speech command at the new place. Piper itself stays where it is.
pub fn migrate() -> Result<(usize, Vec<String>)> {
    let cfg = hub().cfg();
    let to = dir();
    std::fs::create_dir_all(&to).context("making the voices folder")?;
    let model = current_model(&cfg.voice.tts).ok_or_else(|| anyhow!("no --model in the speech command"))?;
    let from = model.parent().map(Path::to_path_buf).ok_or_else(|| anyhow!("the voice has no folder"))?;
    if same_dir(&from, &to) {
        return Ok((0, cfg.voice.tts.clone()));
    }
    let mut moved = 0;
    for e in std::fs::read_dir(&from).context("reading the old voice folder")?.filter_map(|e| e.ok()) {
        let p = e.path();
        let name = p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        if !(name.ends_with(".onnx") || name.ends_with(".onnx.json")) {
            continue;
        }
        let dest = to.join(&name);
        if dest.exists() {
            continue; // already there
        }
        move_file(&p, &dest)?;
        moved += 1;
    }
    let mut tts = cfg.voice.tts.clone();
    if let Some(i) = model_arg(&tts) {
        let name = model.file_name().ok_or_else(|| anyhow!("bad model path"))?;
        tts[i] = to.join(name).to_string_lossy().into_owned();
    }
    Ok((moved, tts))
}

/// The speech command with another voice (a file name from the list).
pub fn with_voice(tts: &[String], file: &str) -> Result<Vec<String>> {
    let v = installed().into_iter().find(|v| v["file"] == file).ok_or_else(|| anyhow!("that voice isn't installed"))?;
    let i = model_arg(tts).ok_or_else(|| anyhow!("no --model in the speech command: set up speech first (see Setup)"))?;
    let mut out = tts.to_vec();
    out[i] = v["path"].as_str().unwrap_or_default().to_string();
    Ok(out)
}

/// The same, looked up quickly (it's asked often): None if the file isn't in the voices folder, or beside the voice in use.
pub fn swapped(tts: &[String], file: &str) -> Option<Vec<String>> {
    if file.contains(['/', '\\']) {
        return None;
    }
    let i = model_arg(tts)?;
    let beside = Path::new(&tts[i]).parent().map(|p| p.join(file));
    let at = std::iter::once(dir().join(file)).chain(beside).find(|p| p.is_file())?;
    let mut out = tts.to_vec();
    out[i] = at.to_string_lossy().into_owned();
    Some(out)
}

/// The voice for a language ("fr", "es", ...): the one chosen in the app, else the first installed
/// voice for it. None if there isn't one.
pub fn for_language(lang: &str, chosen: &std::collections::HashMap<String, String>) -> Option<String> {
    let all = installed();
    let matches = |v: &Value| v["code"].as_str().is_some_and(|c| c.split('_').next().is_some_and(|l| l.eq_ignore_ascii_case(lang)));
    if let Some(file) = chosen.get(lang) {
        if let Some(v) = all.iter().find(|v| v["file"] == file.as_str() && matches(v)) {
            return v["path"].as_str().map(String::from);
        }
    }
    all.iter().find(|v| matches(v)).and_then(|v| v["path"].as_str().map(String::from))
}

/// The language the bot speaks in, from its voice's name ("en" if that doesn't say).
pub fn own_language(tts: &[String]) -> String {
    current_model(tts)
        .and_then(|m| m.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .and_then(|s| s.split(['_', '-']).next().map(|l| l.to_lowercase()))
        .filter(|l| l.len() == 2)
        .unwrap_or_else(|| "en".into())
}

/// The languages with a voice installed, other than the one the bot speaks in ("fr", "es", ...).
pub fn other_languages(tts: &[String]) -> Vec<String> {
    let main = own_language(tts);
    let mut out: Vec<String> = installed()
        .iter()
        .filter_map(|v| v["code"].as_str().and_then(|c| c.split('_').next()).map(|l| l.to_lowercase()))
        .filter(|l| l.len() == 2 && *l != main)
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Delete a voice from the voices folder (never the one in use).
pub fn remove(file: &str) -> Result<()> {
    if file.contains(['/', '\\']) || !file.ends_with(".onnx") {
        bail!("bad voice name");
    }
    let cfg = hub().cfg();
    let p = dir().join(file);
    if current_model(&cfg.voice.tts).is_some_and(|m| m.file_name().is_some_and(|f| f.to_string_lossy() == file)) {
        bail!("that's the voice in use: pick another first");
    }
    std::fs::remove_file(&p).context("deleting the voice")?;
    let _ = std::fs::remove_file(p.with_extension("onnx.json"));
    Ok(())
}

static CATALOGUE: Mutex<Option<(Instant, Value)>> = Mutex::new(None);

/// The official voice catalogue (kept for an hour).
async fn catalogue_raw() -> Result<Value> {
    if let Some((at, v)) = CATALOGUE.lock().unwrap().as_ref() {
        if at.elapsed() < Duration::from_secs(3600) {
            return Ok(v.clone());
        }
    }
    let r = crate::httpcap::client().get(format!("{}/voices.json", base())).timeout(Duration::from_secs(30)).send().await.context("can't reach the voice catalogue")?;
    if !r.status().is_success() {
        bail!("the voice catalogue answered {}", r.status());
    }
    let v: Value = r.json().await.context("the voice catalogue isn't readable")?;
    *CATALOGUE.lock().unwrap() = Some((Instant::now(), v.clone()));
    Ok(v)
}

/// Every voice in the catalogue, sorted by language, marked if already here.
pub async fn catalogue() -> Result<Vec<Value>> {
    let raw = catalogue_raw().await?;
    let have: Vec<String> = installed().iter().filter_map(|v| v["file"].as_str().map(String::from)).collect();
    let mut out = Vec::new();
    for (key, e) in raw.as_object().ok_or_else(|| anyhow!("unexpected catalogue"))? {
        let lang = e["language"]["name_english"].as_str().unwrap_or("");
        let country = e["language"]["country_english"].as_str().unwrap_or("");
        let size: u64 = e["files"].as_object().map(|f| f.iter().filter(|(p, _)| p.ends_with(".onnx")).filter_map(|(_, x)| x["size_bytes"].as_u64()).sum()).unwrap_or(0);
        out.push(json!({
            "key": key,
            "language": if country.is_empty() { lang.to_string() } else { format!("{lang} ({country})") },
            "code": e["language"]["code"],
            "name": nice(e["name"].as_str().unwrap_or("")),
            "quality": e["quality"],
            "speakers": e["num_speakers"],
            "size": size,
            "installed": have.contains(&format!("{key}.onnx")),
        }));
    }
    out.sort_by(|a, b| (a["language"].as_str(), a["name"].as_str(), a["quality"].as_str()).cmp(&(b["language"].as_str(), b["name"].as_str(), b["quality"].as_str())));
    Ok(out)
}

pub fn key_ok(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
}

/// Download one voice into the voices folder, checking each file against the catalogue's MD5.
pub async fn download(key: &str) -> Result<()> {
    if !key_ok(key) {
        bail!("bad voice name");
    }
    let raw = catalogue_raw().await?;
    let entry = raw.get(key).ok_or_else(|| anyhow!("that voice isn't in the catalogue"))?;
    let files = entry["files"].as_object().ok_or_else(|| anyhow!("the catalogue lists no files for it"))?;
    let to = dir();
    tokio::fs::create_dir_all(&to).await.context("making the voices folder")?;
    let total: u64 = files.iter().filter(|(p, _)| p.ends_with(".onnx") || p.ends_with(".onnx.json")).filter_map(|(_, x)| x["size_bytes"].as_u64()).sum::<u64>().max(1);
    let mut done = 0u64;
    let http = reqwest::Client::builder().connect_timeout(Duration::from_secs(20)).read_timeout(Duration::from_secs(60)).build()?;
    // the config first (small), then the model
    let mut wanted: Vec<(&String, &Value)> = files.iter().filter(|(p, _)| p.ends_with(".onnx.json") || p.ends_with(".onnx")).collect();
    wanted.sort_by_key(|(p, _)| !p.ends_with(".json"));
    for (path, meta) in wanted {
        if path.contains("..") {
            bail!("bad file in the catalogue");
        }
        let name = if path.ends_with(".json") { format!("{key}.onnx.json") } else { format!("{key}.onnx") };
        let dest = to.join(&name);
        let tmp = to.join(format!("{name}.part"));
        let _part = crate::files::Passing(tmp.clone());
        let mut r = http.get(format!("{}/{}", base(), path)).send().await.with_context(|| format!("downloading {name}"))?;
        if !r.status().is_success() {
            bail!("downloading {name}: {}", r.status());
        }
        let mut f = tokio::fs::File::create(&tmp).await.context("saving the voice")?;
        let mut md5 = md5::Context::new();
        let mut last = Instant::now();
        while let Some(chunk) = r.chunk().await.with_context(|| format!("downloading {name}"))? {
            md5.consume(&chunk);
            f.write_all(&chunk).await?;
            done += chunk.len() as u64;
            crate::downloads::got(done, total);
            if last.elapsed() > Duration::from_millis(250) {
                last = Instant::now();
                hub().voice_event(key, (done * 100 / total).min(99));
            }
        }
        f.flush().await?;
        drop(f);
        if let Some(want) = meta["md5_digest"].as_str() {
            if format!("{:x}", md5.compute()) != want {
                let _ = tokio::fs::remove_file(&tmp).await;
                bail!("{name} arrived damaged (checksum mismatch): try again");
            }
        }
        tokio::fs::rename(&tmp, &dest).await.context("saving the voice")?;
    }
    hub().voice_event(key, 100);
    crate::history::note("Voice downloaded", true);
    Ok(())
}
