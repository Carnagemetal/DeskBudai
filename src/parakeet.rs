//! Parakeet: a much faster way than whisper of writing down questions. Optional: the app downloads it. It runs as
//! sherpa-onnx's own server, kept loaded while it's being used. Whisper stays, and takes over if this can't.
//!
//! The server can't be told to listen on this PC only, so Windows Firewall is given a rule that blocks it first
//! (it takes an administrator, so Windows asks). Without that rule it isn't started, and Windows never pops up
//! about it. The bridge reaches it either way: a PC talking to itself isn't filtered. It keeps nothing it's sent.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;
use tracing::{info, warn};

use crate::app::hub;
use crate::install::{Sum, base, download};

// Fixed versions, each with its checksum, so what's downloaded is what was checked. To move to a newer one, change both.
const RELEASES: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download";
const PROGRAM: &str = "sherpa-onnx-v2.0.4-win-x64-static-MT-Release-no-tts";
const PROGRAM_SUM: Sum = Sum::Sha256("0bdaeb68b7677c710423493fd821f1a46c57b2b150622a3a2cf0107643c0e180");
const MODEL: &str = "sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8";
const MODEL_SUM: Sum = Sum::Sha256("45894326b0394a80b928be7f80dad937e94275acd0ebbd8de356c95f4d539f9d");
const SERVER: &str = "sherpa-onnx-offline-websocket-server";
const PORT: u16 = 8990;

fn dir() -> PathBuf {
    crate::profiles::root().join("parakeet") // (every profile shares the programs)
}

fn server_path(dir: &Path) -> PathBuf {
    let exe = if cfg!(windows) { format!("{SERVER}.exe") } else { SERVER.to_string() };
    dir.join(PROGRAM).join("bin").join(exe)
}

fn installed_in(dir: &Path) -> bool {
    let model = dir.join(MODEL);
    server_path(dir).is_file()
        && ["encoder.int8.onnx", "encoder.int8.weights", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt"].iter().all(|f| model.join(f).is_file())
}

pub fn installed() -> bool {
    installed_in(&dir())
}

/// Whether questions go to Parakeet: it's there, blocked from the network, and Whisper wasn't picked instead.
pub fn chosen(v: &crate::VoiceCfg) -> bool {
    v.questions_with != "whisper" && installed() && shielded()
}

/// What's said before Windows asks for an administrator.
pub const ASKING: &str = "Windows will ask permission so speech stays on this PC only";
pub const REFUSED: &str = "Windows' permission wasn't given, so Whisper carries on. Nothing was changed.";

/// The page tests' stand-in for the firewall: a list of rules in a file. It isn't there unless a test makes it.
fn stand_in() -> Option<PathBuf> {
    std::env::var_os("DESKBOT_TEST_FIREWALL").map(PathBuf::from).filter(|p| p.is_file())
}

/// The firewall's own list of rules, as Windows keeps it (anyone on the PC may read it, in any language).
fn rules() -> Option<Vec<String>> {
    if let Some(f) = stand_in() {
        return Some(std::fs::read_to_string(f).unwrap_or_default().lines().map(String::from).collect());
    }
    #[cfg(windows)]
    {
        use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};
        let key = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules");
        Some(key.map(|k| k.enum_values().filter_map(|v| v.ok()).filter_map(|(name, _)| k.get_value::<String, _>(name).ok()).collect()).unwrap_or_default())
    }
    #[cfg(not(windows))]
    None
}

/// The parts of a rule that make it count for less than everything that comes in.
const NARROWS: [&str; 19] = ["Profile=", "Protocol=", "LPort=", "RPort=", "LPort2", "RPort2", "LA4=", "RA4=", "LA6=", "RA6=", "IFType=", "IF=",
    "Svc=", "AppPkgId=", "RMauth=", "RUAuth=", "LUAuth=", "Security=", "Security2"];

/// Whether a rule shuts this program off from every network: blocking, on, incoming, and not only for some
/// kinds of network or some ports (the rules Windows makes itself at its own prompt are).
fn blocks(rule: &str, program: &str) -> bool {
    let has = |w: &str| rule.split('|').any(|f| f.eq_ignore_ascii_case(w));
    let narrowed = rule.split('|').any(|f| NARROWS.iter().any(|k| f.starts_with(k)));
    has("Action=Block") && has("Active=TRUE") && has("Dir=In") && !narrowed
        && rule.split('|').filter_map(|f| f.strip_prefix("App=")).any(|a| a.to_lowercase() == program.to_lowercase())
}

fn program() -> PathBuf {
    let p = server_path(&dir());
    std::path::absolute(&p).unwrap_or(p)
}

/// Whether the server can be started without Windows asking anything (always so where there's no such firewall).
pub fn shielded() -> bool {
    let program = program().to_string_lossy().into_owned();
    rules().is_none_or(|r| r.iter().any(|r| blocks(r, &program)))
}

/// Block it in Windows Firewall, with Windows asking for an administrator. Fine to call when it's done already.
pub async fn shield() -> Result<String> {
    let done = "Speech stays on this PC only";
    if shielded() {
        return Ok(done.into());
    }
    hub().log(ASKING);
    crate::downloads::line(ASKING);
    tokio::time::sleep(Duration::from_millis(1500)).await; // (long enough to be read)
    add_rule(&program()).await?;
    hub().event(serde_json::json!({"k": "state"}));
    if !shielded() {
        bail!("{REFUSED}");
    }
    Ok(done.into())
}

async fn add_rule(program: &Path) -> Result<()> {
    if let Some(f) = stand_in() {
        // (a test says no by leaving a file beside it)
        if !f.with_extension("no").exists() {
            let mut all = std::fs::read_to_string(&f)?;
            all.push_str(&format!("v2.31|Action=Block|Active=TRUE|Dir=In|App={}|Name=test|\n", program.display()));
            std::fs::write(&f, all)?;
        }
        return Ok(());
    }
    // the program's path goes in by the environment, so nothing in it is ever read as part of the script
    // netsh is the part that gets an administrator's rights, so both come from the folder Windows itself names
    let system = system_folder();
    let script = "$q=[char]34; $a='advfirewall firewall add rule name='+$q+'DeskBudai speech (this PC only)'+$q+' dir=in action=block profile=any enable=yes program='+$q+$env:DESKBUDAI_PROGRAM+$q; \
                  try { $p=Start-Process -FilePath $env:DESKBUDAI_NETSH -ArgumentList $a -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop; exit $p.ExitCode } catch { exit 3 }";
    let mut c = tokio::process::Command::new(if cfg!(windows) { system.join(r"WindowsPowerShell\v1.0\powershell.exe") } else { "powershell".into() });
    c.args(["-NoProfile", "-NonInteractive", "-Command", script]).env("DESKBUDAI_PROGRAM", program).env("DESKBUDAI_NETSH", system.join("netsh.exe")).stdin(std::process::Stdio::null());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no window
    if !c.output().await.context("couldn't ask Windows")?.status.success() {
        bail!("{REFUSED}");
    }
    Ok(())
}

/// Windows' own System32, asked of Windows: not whatever the environment says it is.
fn system_folder() -> PathBuf {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let mut buf = [0u16; 260];
        // SAFETY: the buffer is ours, and Windows is told how long it is
        let n = unsafe { windows::Win32::System::SystemInformation::GetSystemDirectoryW(Some(&mut buf)) } as usize;
        if n > 0 && n < buf.len() {
            return std::ffi::OsString::from_wide(&buf[..n]).into();
        }
    }
    r"C:\Windows\System32".into()
}

/// Unpack what's wanted from a download into a folder of its own, and move it into place only when all of it is out.
async fn fetch(name: &str, url: String, sum: Sum, what: &str, only: &[String]) -> Result<()> {
    let to = dir();
    let archive = to.join(format!("{name}.tar.bz2"));
    crate::downloads::part(if name == PROGRAM { "the program" } else { "the model" });
    download(&url, &archive, what, sum).await?;
    crate::downloads::line("Unpacking");
    let half = to.join("unpacking");
    let _ = tokio::fs::remove_dir_all(&half).await;
    tokio::fs::create_dir_all(&half).await?;
    hub().log(format!("unpacking {what}..."));
    // Windows' own tar, not whatever else on the PC is called that
    let tar = if cfg!(windows) { format!("{}\\System32\\tar.exe", std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())) } else { "tar".into() };
    let mut c = tokio::process::Command::new(tar);
    c.arg("-xjf").arg(&archive).arg("-C").arg(&half).args(only).kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no window
    let out = c.output().await.context("couldn't run tar to unpack it")?;
    if !out.status.success() {
        bail!("unpacking {what}: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    let _ = tokio::fs::remove_dir_all(to.join(name)).await;
    tokio::fs::rename(half.join(name), to.join(name)).await.with_context(|| format!("unpacking {what}"))?;
    let _ = tokio::fs::remove_dir_all(&half).await;
    let _ = tokio::fs::remove_file(&archive).await;
    Ok(())
}

/// Download the program and the model.
pub async fn install() -> Result<String> {
    if !cfg!(windows) && std::env::var("DESKBOT_PARAKEET_URL").is_err() {
        bail!("the Parakeet installer downloads Windows programs");
    }
    if installed() {
        shield().await?;
        return Ok("Parakeet was already there".into());
    }
    // asked first, while whoever pressed Download is still there, and before anything is fetched
    shield().await?;
    let from = base("DESKBOT_PARAKEET_URL", RELEASES);
    close();
    let program = server_path(&dir()).is_file();
    crate::downloads::parts(if program { 1 } else { 2 });
    if !program {
        // (only the server: the rest of the package is over a gigabyte)
        let only = format!("{PROGRAM}/bin/{}", server_path(&dir()).file_name().unwrap_or_default().to_string_lossy());
        fetch(PROGRAM, format!("{from}/v2.0.4/{PROGRAM}.tar.bz2"), PROGRAM_SUM, "Parakeet's program", &[only]).await?;
    }
    fetch(MODEL, format!("{from}/asr-models/{MODEL}.tar.bz2"), MODEL_SUM, "Parakeet (about 500 MB)", &[]).await?;
    if !installed() {
        bail!("Parakeet unpacked, but something is missing from it");
    }
    *BROKEN.lock().unwrap() = None;
    hub().event(serde_json::json!({"k": "state"}));
    Ok("Parakeet is ready: questions now go to it".into())
}

/// When it last failed, so each question isn't held up by trying again.
static BROKEN: Mutex<Option<Instant>> = Mutex::new(None);
static WANTED: Mutex<Option<Instant>> = Mutex::new(None);
static CHILD: Mutex<Option<tokio::process::Child>> = Mutex::new(None);
static STARTING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn alive() -> bool {
    matches!(tokio::time::timeout(Duration::from_millis(400), tokio::net::TcpStream::connect(("127.0.0.1", PORT))).await, Ok(Ok(_)))
}

async fn ensure() -> Result<()> {
    if !shielded() {
        bail!("Parakeet isn't blocked from the network yet");
    }
    if alive().await {
        return Ok(());
    }
    let _one = STARTING.lock().await;
    if alive().await {
        return Ok(());
    }
    if BROKEN.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_secs(600)) {
        bail!("Parakeet failed recently");
    }
    let dir = dir();
    let model = dir.join(MODEL);
    let file = |flag: &str, name: &str| {
        let mut a = std::ffi::OsString::from(flag);
        a.push(model.join(name));
        a
    };
    let threads = std::thread::available_parallelism().map(|n| n.get().clamp(2, 8)).unwrap_or(4);
    let mut c = tokio::process::Command::new(server_path(&dir));
    c.arg(format!("--port={PORT}"))
        .arg(file("--encoder=", "encoder.int8.onnx"))
        .arg(file("--decoder=", "decoder.int8.onnx"))
        .arg(file("--joiner=", "joiner.int8.onnx"))
        .arg(file("--tokens=", "tokens.txt"))
        .arg("--model-type=nemo_transducer")
        .arg(format!("--num-threads={threads}"))
        // it would otherwise add to a log.txt wherever it's started
        .arg(if cfg!(windows) { "--log-file=NUL" } else { "--log-file=/dev/null" })
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000 | 0x4000); // no window, and other programs go first
    let child = c.spawn().inspect_err(|_| *BROKEN.lock().unwrap() = Some(Instant::now())).context("couldn't start Parakeet")?;
    *CHILD.lock().unwrap() = Some(child);
    for _ in 0..80 {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if alive().await {
            info!("questions: Parakeet is loaded and waiting");
            return Ok(());
        }
    }
    *BROKEN.lock().unwrap() = Some(Instant::now());
    close();
    bail!("Parakeet didn't start")
}

/// Someone has started to speak: have it loaded by the time they've finished.
pub fn warm() {
    *WANTED.lock().unwrap() = Some(Instant::now());
    tokio::spawn(async {
        if let Err(e) = ensure().await {
            warn!("questions: {e:#}; whisper does them meanwhile");
        }
    });
}

/// Close it when nobody has asked anything for a while: the model takes a lot of memory. And at once if it isn't
/// blocked from the network (the rule taken away, or one left running by an older version).
pub async fn rest(after: Duration) {
    let idle = WANTED.lock().unwrap().is_none_or(|t| t.elapsed() >= after);
    if !(CHILD.lock().unwrap().is_some() || alive().await) || !idle && shielded() {
        return;
    }
    let _ = tokio::task::spawn_blocking(close).await;
    info!("questions: Parakeet is closed until the next one");
}

/// Stop it, including one left from an earlier run.
pub fn close() {
    if let Some(mut c) = CHILD.lock().unwrap().take() {
        let _ = c.start_kill();
    }
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, UpdateKind};
    let Ok(mut sys) = sysinfo::System::new() else { return };
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always).without_tasks());
    let port = format!("--port={PORT}");
    for p in sys.processes().values() {
        // (Linux cuts long process names, so the command is what's looked at)
        let cmd = p.cmd();
        if cmd.first().is_some_and(|a| a.to_string_lossy().contains(SERVER)) && cmd.iter().any(|a| a.to_string_lossy() == port) {
            p.kill();
        }
    }
}

/// The words in some 16-bit mono sound. The caller goes to Whisper if this fails.
pub async fn transcribe(pcm: &[u8], rate: u32) -> Result<String> {
    *WANTED.lock().unwrap() = Some(Instant::now());
    ensure().await?;
    let heard = tokio::time::timeout(Duration::from_secs(15), ask(&format!("ws://127.0.0.1:{PORT}"), pcm, rate)).await.unwrap_or_else(|_| Err(anyhow!("no answer in time")));
    if heard.is_err() {
        *BROKEN.lock().unwrap() = Some(Instant::now());
        close();
    }
    heard
}

/// The server's way of being asked: the rate, the number of bytes, then the samples as floats; it answers in JSON.
async fn ask(url: &str, pcm: &[u8], rate: u32) -> Result<String> {
    let (mut ws, _) = tokio_tungstenite::connect_async(url).await?;
    let bytes = (pcm.len() / 2 * 4) as i32;
    let mut message = Vec::with_capacity(8 + bytes as usize);
    message.extend_from_slice(&(rate as i32).to_le_bytes());
    message.extend_from_slice(&bytes.to_le_bytes());
    for s in pcm.chunks_exact(2) {
        message.extend_from_slice(&(i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0).to_le_bytes());
    }
    ws.send(Message::Binary(message.into())).await?;
    let text = loop {
        match ws.next().await {
            Some(Ok(Message::Text(t))) => break t,
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
            Some(Ok(_)) | None => bail!("Parakeet hung up"),
            Some(Err(e)) => return Err(e.into()),
        }
    };
    let _ = ws.send(Message::Text("Done".into())).await;
    let v: serde_json::Value = serde_json::from_str(&text).context("Parakeet's answer")?;
    Ok(v["text"].as_str().context("no text in Parakeet's answer")?.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn asks_the_server_its_way() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", l.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let mut ws = tokio_tungstenite::accept_async(l.accept().await.unwrap().0).await.unwrap();
            let m = ws.next().await.unwrap().unwrap().into_data();
            assert_eq!(&m[..8], [16000i32.to_le_bytes(), 8i32.to_le_bytes()].concat());
            assert_eq!(&m[8..], [0.5f32.to_le_bytes(), (-1.0f32).to_le_bytes()].concat());
            ws.send(Message::Text(r#"{"lang":"en","text":" Open Steam. "}"#.into())).await.unwrap();
            assert_eq!(ws.next().await.unwrap().unwrap().to_text().unwrap(), "Done");
        });
        let pcm = [16384i16.to_le_bytes(), (-32768i16).to_le_bytes()].concat();
        assert_eq!(ask(&url, &pcm, 16000).await.unwrap(), "Open Steam.");
        server.await.unwrap();
    }

    #[test]
    fn only_a_rule_for_every_network_counts() {
        let p = r"C:\Users\A B\parakeet\bin\server.exe";
        let ours = format!("v2.31|Action=Block|Active=TRUE|Dir=In|App={}|Name=DeskBudai speech (this PC only)|", p.to_lowercase());
        assert!(blocks(&ours, p));
        for (was, now) in [("Action=Block", "Action=Allow"), ("Active=TRUE", "Active=FALSE"), ("Dir=In", "Dir=Out"), ("Dir=In", "Dir=In|Profile=Public"), ("Dir=In", "Dir=In|Protocol=6"), ("Dir=In", "Dir=In|LA6=fe80::1"), ("Dir=In", "Dir=In|IFType=Lan"), ("Dir=In", "Dir=In|Svc=x"), ("server.exe", "other.exe")] {
            assert!(!blocks(&ours.replace(was, now), p), "{now}");
        }
    }

    #[test]
    fn only_a_whole_download_counts() {
        let d = std::env::temp_dir().join("deskbot_parakeet_test");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(server_path(&d).parent().unwrap()).unwrap();
        std::fs::create_dir_all(d.join(MODEL)).unwrap();
        std::fs::write(server_path(&d), b"").unwrap();
        for f in ["encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt"] {
            std::fs::write(d.join(MODEL).join(f), b"").unwrap();
        }
        assert!(!installed_in(&d));
        std::fs::write(d.join(MODEL).join("encoder.int8.weights"), b"").unwrap();
        assert!(installed_in(&d));
    }
}
