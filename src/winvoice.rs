//! Windows' own speech voices (the ones language packs add, like a Japanese voice with the Japanese
//! language pack), for languages with no Piper voice on this PC. They're reached through Windows
//! PowerShell 5.1, which can use Windows' speech API. Other systems have none.

use anyhow::{Result, anyhow, bail};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The voices' languages ("ja", "zh", ...), refreshed in the background every 10 minutes.
static LANGS: Mutex<Option<(Instant, Vec<String>)>> = Mutex::new(None);

/// PowerShell that loads Windows' speech API (WinRT).
const PRELUDE: &str = r#"$ErrorActionPreference = 'Stop'
[Console]::InputEncoding = [Text.Encoding]::UTF8
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Media.SpeechSynthesis.SpeechSynthesizer, Windows.Media.SpeechSynthesis, ContentType = WindowsRuntime]
"#;

/// Languages that have a Windows voice ("ja", ...). Empty until the first check has finished.
pub fn languages() -> Vec<String> {
    let stale = LANGS.lock().unwrap().as_ref().is_none_or(|(at, _)| at.elapsed() > Duration::from_secs(600));
    if stale && cfg!(windows) {
        // mark it as checked now so only one check runs at a time
        {
            let mut g = LANGS.lock().unwrap();
            let old = g.as_ref().map(|(_, l)| l.clone()).unwrap_or_default();
            *g = Some((Instant::now(), old));
        }
        tokio::spawn(async {
            match list().await {
                Ok(l) => *LANGS.lock().unwrap() = Some((Instant::now(), l)),
                Err(e) => tracing::warn!("Windows voices: {e:#}"),
            }
        });
    }
    LANGS.lock().unwrap().as_ref().map(|(_, l)| l.clone()).unwrap_or_default()
}

/// Whether Windows has a voice for `lang`.
pub fn has(lang: &str) -> bool {
    languages().iter().any(|l| l.eq_ignore_ascii_case(lang))
}

async fn powershell(script: &str, input: Option<&str>) -> Result<String> {
    use tokio::io::AsyncWriteExt;
    let mut cmd = tokio::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // no console window
    let mut child = cmd.spawn()?;
    let mut stdin = child.stdin.take().ok_or_else(|| anyhow!("no stdin"))?;
    // the script, then (after a marker line) the text to speak
    let mut all = script.to_string();
    if let Some(t) = input {
        all = all.replace("__TEXT_B64__", &base64::Engine::encode(&base64::engine::general_purpose::STANDARD, t.as_bytes()));
    }
    stdin.write_all(all.as_bytes()).await?;
    drop(stdin);
    let out = tokio::time::timeout(Duration::from_secs(30), child.wait_with_output()).await??;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).lines().find(|l| !l.trim().is_empty()).unwrap_or("PowerShell failed"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

async fn list() -> Result<Vec<String>> {
    let script = format!("{PRELUDE}[Windows.Media.SpeechSynthesis.SpeechSynthesizer]::AllVoices | ForEach-Object {{ $_.Language }}\n");
    let out = powershell(&script, None).await?;
    let mut v: Vec<String> = out.lines().filter_map(|l| l.trim().split('-').next().map(|s| s.to_lowercase())).filter(|l| l.len() == 2).collect();
    v.sort();
    v.dedup();
    Ok(v)
}

/// Speak `text` with Windows' voice for `lang`, at `rate` (1.0 normal, under 1 slower). Returns WAV bytes.
pub async fn speak(lang: &str, text: &str, rate: f32) -> Result<Vec<u8>> {
    if !lang.chars().all(|c| c.is_ascii_alphabetic()) || lang.len() > 3 {
        bail!("bad language code");
    }
    let tmp = std::env::temp_dir().join(format!("deskbot_win_{}_{}.wav", std::process::id(), rand_n()));
    let _gone = crate::files::Passing(tmp.clone());
    let script = format!(
        "{PRELUDE}$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {{ $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' }})[0]
$s = New-Object Windows.Media.SpeechSynthesis.SpeechSynthesizer
$v = [Windows.Media.SpeechSynthesis.SpeechSynthesizer]::AllVoices | Where-Object {{ $_.Language -like '{lang}-*' }} | Select-Object -First 1
if (-not $v) {{ throw 'no Windows voice for {lang}' }}
$s.Voice = $v
try {{ $s.Options.SpeakingRate = {rate} }} catch {{}}
$text = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('__TEXT_B64__'))
$op = $s.SynthesizeTextToStreamAsync($text)
$task = $asTask.MakeGenericMethod([Windows.Media.SpeechSynthesis.SpeechSynthesisStream]).Invoke($null, @($op))
$null = $task.Wait(-1)
$rs = [System.IO.WindowsRuntimeStreamExtensions]::AsStreamForRead($task.Result)
$fs = [IO.File]::Create('{path}')
$rs.CopyTo($fs); $fs.Close()
",
        rate = rate.clamp(0.5, 2.0),
        path = tmp.to_string_lossy().replace('\'', "''"),
    );
    powershell(&script, Some(text)).await?;
    Ok(tokio::fs::read(&tmp).await?)
}

fn rand_n() -> u32 {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
