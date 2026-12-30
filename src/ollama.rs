//! Local AI: Ollama, on this PC. Off until it's switched on under AI and Usage. It can be installed from the app, its models
//! downloaded and removed, one chosen for each job, and it can answer before a cloud AI is asked ("Local First").
//!
//! - Only Ollama on this PC is ever talked to (127.0.0.1), and only models that run here: Ollama's own cloud models are
//!   left out of every list, can't be downloaded from here, and are turned down before a question is sent.
//! - What a local model may do is decided here, not by the model: anything risky needs Allow (`risky`), and no answer means no.
//! - "Local Only" and "Always Ask Me Before the Cloud" are kept in one place, `may_leave`, which every question to a cloud AI
//!   goes through (`Ai::answer`).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use tracing::{info, warn};

use crate::ai::{OnText, Piece};
use crate::app::hub;
use crate::voicecmd::Cmd;
use crate::{Config, aicontrol, voicecmd};

/// Its name among the AIs, in settings and messages.
pub const ID: &str = "ollama";
pub const NAME: &str = "Local AI";

#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct LocalCfg {
    pub(crate) on: bool,
    /// "first" (then the cloud), "ask" (before the cloud) or "only"
    pub(crate) who: String,
    /// say under each answer which AI it's from
    pub(crate) label: bool,
    /// slow or off: the cloud answers after `SLOW`
    pub(crate) slow: bool,
    /// the model for each job ("": the first there is)
    pub(crate) model: String,
    pub(crate) think: String,
    pub(crate) docs_model: String,
    /// it answers with the others in Ask All and Compare Notes
    pub(crate) join: bool,
    pub(crate) docs: bool,
    pub(crate) folders: Vec<String>,
    pub(crate) keep_old: bool,
}
impl Default for LocalCfg {
    fn default() -> Self {
        LocalCfg { on: false, who: "first".into(), label: true, slow: true, model: String::new(), think: String::new(), docs_model: String::new(), join: false, docs: false, folders: vec![], keep_old: true }
    }
}
impl LocalCfg {
    /// Nothing may go to a cloud AI.
    pub(crate) fn only(&self) -> bool {
        self.on && self.who == "only"
    }
}

/// How long a local model may take to start answering before the cloud is asked.
const SLOW: Duration = Duration::from_secs(20);
/// Room for the conversation, in tokens. (Ollama's own usual size can cut a long one short without saying.)
const ROOM: u64 = 8192;

// ------------------------------------------------------------ Ollama itself ---

// A fixed version with its checksum, as with the other downloads. (It keeps itself up to date once it's in.)
const SETUP: &str = "https://github.com/ollama/ollama/releases/download/v0.40.26/OllamaSetup.exe";
const SETUP_SUM: crate::install::Sum = crate::install::Sum::Sha256("c9863bd8abebee1edc956b10513ee80e553e8a9e23c23b3b2ba342e9d4ffcd66");

fn base() -> String {
    crate::install::base("DESKBOT_OLLAMA_BASE", "http://127.0.0.1:11434")
}
/// Never through a proxy, and never sent on to another address: it's on this PC.
fn http() -> reqwest::Client {
    static C: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    C.get_or_init(|| reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).connect_timeout(Duration::from_secs(3)).build().unwrap_or_default()).clone()
}
async fn get(path: &str) -> Result<Value> {
    Ok(http().get(format!("{}{path}", base())).timeout(Duration::from_secs(8)).send().await.map_err(away)?.error_for_status()?.json().await?)
}
async fn post(path: &str, body: &Value, secs: u64) -> Result<Value> {
    let r = http().post(format!("{}{path}", base())).json(body).timeout(Duration::from_secs(secs)).send().await.map_err(away)?;
    let (bad, v) = (!r.status().is_success(), r.json::<Value>().await.unwrap_or(Value::Null));
    if bad {
        bail!("Ollama says: {}", v["error"].as_str().unwrap_or("something went wrong").chars().take(200).collect::<String>());
    }
    Ok(v)
}
fn away(e: reqwest::Error) -> anyhow::Error {
    anyhow!("{}", if e.is_timeout() && !e.is_connect() { "Ollama took too long to answer" } else { "Ollama isn't running" })
}

fn program() -> Option<PathBuf> {
    let usual = std::env::var("LOCALAPPDATA").ok().map(|d| PathBuf::from(d).join("Programs").join("Ollama").join("ollama.exe"));
    usual.filter(|p| p.is_file()).or_else(|| which::which("ollama").ok())
}

/// The one started from here, if there wasn't one running.
static CHILD: Mutex<Option<tokio::process::Child>> = Mutex::new(None);
static STARTING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn alive() -> bool {
    http().get(format!("{}/api/version", base())).timeout(Duration::from_millis(1200)).send().await.is_ok_and(|r| r.status().is_success())
}
/// Have it running. It's only started while Local AI is on.
async fn ensure() -> Result<()> {
    if alive().await {
        return Ok(());
    }
    let _one = STARTING.lock().await;
    if alive().await {
        return Ok(());
    }
    if !hub().cfg().ai.local.on {
        bail!("Local AI is off");
    }
    let Some(exe) = program() else { bail!("Ollama isn't installed") };
    let mut c = tokio::process::Command::new(exe);
    // for this PC only, and with Ollama's own cloud models switched off
    c.arg("serve").env("OLLAMA_HOST", "127.0.0.1:11434").env("OLLAMA_NO_CLOUD", "1").kill_on_drop(true);
    if let Some(d) = models_env() {
        c.env("OLLAMA_MODELS", d);
    }
    c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no window
    let child = c.spawn().context("couldn't start Ollama")?;
    *CHILD.lock().unwrap() = Some(child);
    for _ in 0..60 {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if alive().await {
            info!("Local AI: Ollama is running");
            return Ok(());
        }
    }
    close();
    bail!("Ollama didn't start")
}
/// Stop the one that was started from here. (One the person started is theirs.)
pub fn close() {
    if let Some(mut c) = CHILD.lock().unwrap().take() {
        let _ = c.start_kill();
    }
}

/// Download Ollama's own installer and run it: it goes in this person's folder, with no administrator rights.
pub async fn install() -> Result<String> {
    if program().is_some() || alive().await {
        return Ok("Ollama was already there".into());
    }
    if !cfg!(windows) {
        bail!("the Ollama installer is for Windows");
    }
    let to = std::env::temp_dir().join("deskbudai-ollama");
    let file = to.join("OllamaSetup.exe");
    crate::install::download(SETUP, &file, "Ollama", SETUP_SUM).await?;
    crate::downloads::line("Installing");
    hub().log("installing Ollama...");
    let mut c = tokio::process::Command::new(&file);
    c.args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]).kill_on_drop(true);
    let r = tokio::time::timeout(Duration::from_secs(900), c.status()).await;
    let _ = tokio::fs::remove_dir_all(&to).await;
    let r = r.context("Ollama's installer took too long")?.context("couldn't run Ollama's installer")?;
    crate::install::refresh_path().await;
    if !r.success() || program().is_none() {
        bail!("Ollama's installer didn't finish");
    }
    hub().event(json!({"k": "local"}));
    Ok("Ollama is installed: download a model next".into())
}

// ------------------------------------------------------------ this PC ---

/// Where Ollama keeps its models, if that has been changed in Windows' settings for this person.
#[cfg(windows)]
fn models_env() -> Option<String> {
    let k = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey("Environment").ok()?;
    k.get_value::<String, _>("OLLAMA_MODELS").ok().filter(|v| !v.trim().is_empty())
}
#[cfg(not(windows))]
fn models_env() -> Option<String> {
    std::env::var("OLLAMA_MODELS").ok()
}
fn models_folder() -> String {
    models_env().unwrap_or_else(|| {
        let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
        PathBuf::from(home).join(".ollama").join("models").to_string_lossy().into_owned()
    })
}
/// Keep new models here from now on. What's there already isn't moved.
fn move_models(to: &str) -> Result<String> {
    let p = std::path::Path::new(to);
    if !p.is_absolute() || !p.is_dir() {
        bail!("choose a folder that's there");
    }
    #[cfg(windows)]
    {
        let (k, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey("Environment")?;
        k.set_value("OLLAMA_MODELS", &to.to_string())?;
    }
    let ours = CHILD.lock().unwrap().is_some();
    close();
    forget();
    Ok(if ours { "New models go there now. The ones you have weren't moved".into() } else { "Saved. Quit Ollama by its icon near the clock and start it again. The models you have weren't moved".into() })
}

/// The graphics card with the most memory: its name and how much (GB).
#[cfg(windows)]
fn card() -> Option<(String, f64)> {
    let class = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE).open_subkey(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}").ok()?;
    let mut l: Vec<(String, f64)> = class
        .enum_keys()
        .flatten()
        .filter_map(|k| {
            let k = class.open_subkey(k).ok()?;
            Some((k.get_value::<String, _>("DriverDesc").ok()?, k.get_value::<u64, _>("HardwareInformation.qwMemorySize").ok()? as f64 / (1u64 << 30) as f64))
        })
        .collect();
    l.sort_by(|a, b| b.1.total_cmp(&a.1));
    l.into_iter().next()
}
#[cfg(not(windows))]
fn card() -> Option<(String, f64)> {
    let v = std::env::var("DESKBOT_TEST_CARD").ok()?;
    let (n, g) = v.split_once('|')?;
    Some((n.into(), g.parse().ok()?))
}
/// What to expect of it. Ollama names the AMD cards it speeds up directly on Windows (docs.ollama.com/gpu, December 2026);
/// others go by Vulkan.
fn card_says(name: &str, gb: f64) -> String {
    let fits = format!("Models up to about {:.0} GB should fit.", (gb * 0.75).floor());
    let n = name.to_uppercase();
    let amd = n.contains("RADEON") || n.contains("AMD");
    let named = ["7900 XT", "7900 GRE", "7800 XT", "7700 XT", "7600", "W7900", "W7800", "W7700", "W7600", "W7500"].iter().any(|c| n.contains(c));
    if amd && !named { format!("{fits} Ollama’s Windows list doesn’t name this card, so it may use Vulkan. Not tried yet.") } else { fits }
}

// ------------------------------------------------------------ models ---

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Model {
    name: String,
    size: u64,
    /// what it can do: "vision", "tools", "thinking"
    can: Vec<String>,
    /// made on this PC from another
    own: bool,
}
type Known = HashMap<String, (Vec<String>, bool)>;
/// The models as last looked, and what each file can do (by its digest, which never changes).
static MODELS: Mutex<Option<(Instant, Vec<Model>)>> = Mutex::new(None);
static CAN: Mutex<Option<Known>> = Mutex::new(None);

fn forget() {
    *MODELS.lock().unwrap() = None;
}
/// A name for a model as Ollama has them, and not one of its cloud ones.
fn name_ok(n: &str) -> bool {
    !n.is_empty() && n.len() <= 120 && n.starts_with(|c: char| c.is_ascii_alphanumeric()) && !n.contains("..") && !n.contains("//") && n.chars().all(|c| c.is_ascii_alphanumeric() || "._:/-".contains(c)) && !cloudy(n)
}
/// Ollama's cloud models are called "…:cloud" or "…-cloud".
fn cloudy(n: &str) -> bool {
    let n = n.to_ascii_lowercase();
    n.ends_with(":cloud") || n.ends_with("-cloud")
}
/// It runs somewhere else, whatever it's called.
fn remote(v: &Value) -> bool {
    ["remote_host", "remote_model"].iter().any(|k| v[*k].as_str().is_some_and(|s| !s.is_empty()))
}

/// Every model on this PC.
async fn models(fresh: bool) -> Result<Vec<Model>> {
    if let Some((at, l)) = MODELS.lock().unwrap().as_ref().filter(|_| !fresh) {
        if at.elapsed() < Duration::from_secs(60) {
            return Ok(l.clone());
        }
    }
    let v = get("/api/tags").await?;
    let mut out = vec![];
    for m in v["models"].as_array().into_iter().flatten().take(200) {
        let name = m["name"].as_str().unwrap_or("");
        if !name_ok(name) || remote(m) {
            continue;
        }
        let digest = m["digest"].as_str().unwrap_or(name).to_string();
        let known = CAN.lock().unwrap().get_or_insert_default().get(&digest).cloned();
        let (can, far) = match known {
            Some(k) => k,
            None => {
                let Ok(s) = post("/api/show", &json!({"model": name}), 8).await else { continue };
                let can = s["capabilities"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(String::from)).collect::<Vec<_>>();
                let k = (can, remote(&s));
                CAN.lock().unwrap().get_or_insert_default().insert(digest, k.clone());
                k
            }
        };
        // (some only turn words into numbers)
        if far || !can.is_empty() && !can.iter().any(|c| c == "completion") {
            continue;
        }
        out.push(Model { name: name.into(), size: m["size"].as_u64().unwrap_or(0), can, own: m["details"]["parent_model"].as_str().is_some_and(|p| !p.is_empty()) });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    *MODELS.lock().unwrap() = Some((Instant::now(), out.clone()));
    HERE.store(!out.is_empty(), Relaxed);
    Ok(out)
}
/// There was a model to ask, as last looked.
static HERE: AtomicBool = AtomicBool::new(false);

/// What a question is for: each has its own model.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Job {
    Everyday,
    Think,
    Docs,
}
fn pick(l: &LocalCfg, job: Job, all: &[Model]) -> Option<Model> {
    let find = |n: &str| all.iter().find(|m| m.name == n);
    let want = match job {
        Job::Everyday => &l.model,
        Job::Think => &l.think,
        Job::Docs => &l.docs_model,
    };
    let thinks = |m: &&Model| m.can.iter().any(|c| c == "thinking");
    find(want).or_else(|| if job == Job::Think { find(&l.model).filter(thinks).or(all.iter().find(thinks)) } else { None }).or(find(&l.model)).or(all.first()).cloned()
}

/// It can look at pictures.
fn sees(m: &Model) -> bool {
    m.can.iter().any(|c| c == "vision")
}
/// The model that looks at pictures: the one for this job, the everyday one, or the one that was chosen for it.
fn eyes(cfg: &Config, job: Job, all: &[Model]) -> Option<Model> {
    let l = &cfg.ai.local;
    let own = || all.iter().find(|m| m.name == cfg.pictures.model).cloned();
    pick(l, job, all).filter(sees).or_else(|| pick(l, Job::Everyday, all).filter(sees)).or_else(|| own().filter(sees))
}
/// The everyday model, and the one that looks at pictures if there is one.
pub(crate) async fn seer(cfg: &Config) -> (String, Option<String>) {
    let all = models(false).await.unwrap_or_default();
    (pick(&cfg.ai.local, Job::Everyday, &all).map_or(NAME.into(), |m| m.name), eyes(cfg, Job::Everyday, &all).map(|m| m.name))
}
/// Every model that can look at pictures, the smallest first: that's the quickest.
pub(crate) async fn seers() -> Vec<String> {
    let mut l: Vec<Model> = models(false).await.unwrap_or_default().into_iter().filter(sees).collect();
    l.sort_by_key(|m| m.size);
    l.into_iter().map(|m| m.name).collect()
}
/// For the app's page, as last looked: the models here that can see pictures, and those that can't.
pub(crate) fn sight() -> (Vec<String>, Vec<String>) {
    let l = MODELS.lock().unwrap();
    let (a, b): (Vec<&Model>, Vec<&Model>) = l.as_ref().map_or(&[][..], |x| &x.1).iter().partition(|m| sees(m));
    let names = |l: Vec<&Model>| l.iter().map(|m| m.name.clone()).collect();
    (names(a), names(b))
}

/// It can answer: on, and with a model (as last looked).
pub(crate) fn ready(cfg: &Config) -> bool {
    cfg.ai.local.on && HERE.load(Relaxed)
}
/// ... and with the others, in Ask All.
pub(crate) fn joins(cfg: &Config) -> bool {
    ready(cfg) && (cfg.ai.local.join || cfg.ai.local.only())
}

struct Pull {
    /// which it is on the Downloads page
    id: u64,
    model: String,
    pct: u8,
    line: String,
    stop: tokio::task::AbortHandle,
}
static PULL: Mutex<Option<Pull>> = Mutex::new(None);
/// How the last download ended, for the page.
static PULLED: Mutex<Option<(String, bool)>> = Mutex::new(None);

pub(crate) fn download(model: String) -> Result<()> {
    if !name_ok(&model) {
        bail!("{}", if cloudy(&model) { "that one runs in Ollama's cloud, not on this PC" } else { "that isn't a model's name" });
    }
    let mut now = PULL.lock().unwrap();
    if now.is_some() {
        bail!("one model is downloading already");
    }
    *PULLED.lock().unwrap() = None;
    let m = model.clone();
    let id = crate::downloads::begin(&format!("model:{model}"));
    let task = tokio::spawn(async move {
        let r = crate::downloads::within(id, pull(&m)).await;
        crate::downloads::end(id, r.as_ref().map(|_| ()).map_err(|e| format!("{e:#}")));
        let ok = r.is_ok();
        forget();
        if ok {
            let _ = models(true).await;
        }
        *PULLED.lock().unwrap() = Some((r.map_or_else(|e| format!("{m}: {e:#}"), |_| format!("{m} is ready")), ok));
        *PULL.lock().unwrap() = None;
        changed();
    });
    crate::downloads::stops(id, task.abort_handle());
    *now = Some(Pull { id, model, pct: 0, line: "Starting".into(), stop: task.abort_handle() });
    Ok(())
}
/// Stop the model that's downloading.
pub(crate) fn stop_download() {
    if let Some(p) = PULL.lock().unwrap().take() {
        p.stop.abort();
        crate::downloads::end(p.id, Err("stopped".into()));
        *PULLED.lock().unwrap() = Some((format!("{} stopped. What has come is kept, so it can carry on", p.model), true));
    }
    changed();
}
async fn pull(model: &str) -> Result<()> {
    ensure().await?;
    let mut r = http().post(format!("{}/api/pull", base())).json(&json!({"model": model, "stream": true})).send().await.map_err(away)?;
    if !r.status().is_success() {
        bail!("Ollama turned that down ({})", r.status().as_u16());
    }
    let (mut lines, mut parts, mut done) = (Lines::default(), HashMap::<String, (u64, u64)>::new(), false);
    let mut told = Instant::now();
    while let Some(c) = tokio::time::timeout(Duration::from_secs(120), r.chunk()).await.context("the download has stopped")?.context("the download stopped part way")? {
        for v in lines.add(&c)? {
            if let Some(e) = v["error"].as_str() {
                bail!("{}", if e.contains("not exist") || e.contains("not found") { "there's no model by that name".into() } else { e.chars().take(200).collect::<String>() });
            }
            let s = v["status"].as_str().unwrap_or("");
            done |= s == "success";
            if let (Some(d), Some(all)) = (v["digest"].as_str(), v["total"].as_u64()) {
                parts.insert(d.into(), (v["completed"].as_u64().unwrap_or(0), all));
            }
            let (got, all) = parts.values().fold((0, 0), |a, p| (a.0 + p.0, a.1 + p.1));
            if s.starts_with("pulling") {
                crate::downloads::got(got, all);
            } else if !done && all > 0 {
                crate::downloads::line("Checking");
            }
            let pct = if all > 0 { (got * 100 / all).min(100) as u8 } else { 0 };
            if let Some(p) = PULL.lock().unwrap().as_mut() {
                (p.pct, p.line) = (pct, if s.starts_with("pulling") { "Downloading".into() } else { "Finishing".into() });
            }
            if told.elapsed() > Duration::from_millis(700) {
                told = Instant::now();
                hub().event(json!({"k": "pull", "model": model, "pct": pct}));
            }
        }
    }
    if !done {
        bail!("the download stopped part way");
    }
    Ok(())
}
/// Ollama answers in lines of JSON, which arrive in pieces of any size.
#[derive(Default)]
struct Lines(Vec<u8>);
impl Lines {
    fn add(&mut self, c: &[u8]) -> Result<Vec<Value>> {
        self.0.extend_from_slice(c);
        if self.0.len() > 4_000_000 {
            bail!("Ollama's answer makes no sense");
        }
        let mut out = vec![];
        while let Some(i) = self.0.iter().position(|b| *b == b'\n') {
            let l: Vec<u8> = self.0.drain(..=i).collect();
            if let Ok(v) = serde_json::from_slice(&l) {
                out.push(v);
            }
        }
        Ok(out)
    }
}

// ------------------------------------------------------------ settings ---

/// A change from the app, into the settings as they're saved.
pub fn save(raw: &mut Value, v: &Value) -> Result<()> {
    if !raw["ai"].is_object() {
        raw["ai"] = json!({});
    }
    if !raw["ai"]["local"].is_object() {
        raw["ai"]["local"] = json!({});
    }
    let to = &mut raw["ai"]["local"];
    for k in ["on", "label", "slow", "join", "docs", "keep_old"] {
        if let Some(b) = v[k].as_bool() {
            to[k] = json!(b);
        }
    }
    if let Some(w) = v["who"].as_str() {
        if !["first", "ask", "only"].contains(&w) {
            bail!("unknown choice for who answers");
        }
        to["who"] = json!(w);
    }
    for k in ["model", "think", "docs_model"] {
        if let Some(m) = v[k].as_str() {
            if !m.is_empty() && !name_ok(m) {
                bail!("that isn't a local model");
            }
            to[k] = json!(m);
        }
    }
    if let Some(l) = v["folders"].as_array() {
        let l: Vec<&str> = l.iter().filter_map(|x| x.as_str()).take(12).collect();
        for f in &l {
            crate::docs::folder_ok(f)?;
        }
        to["folders"] = json!(l);
    }
    Ok(())
}
/// It's on or off, or its models changed: everything that shows it.
fn changed() {
    let cfg = hub().cfg();
    crate::usage::show_local(cfg.ai.local.on);
    crate::askall::tell_desk();
    hub().event(json!({"k": "local"}));
    hub().event(json!({"k": "state"}));
}
/// At start, and when it's switched on: start Ollama and see what's there.
pub fn wake() {
    let on = hub().cfg().ai.local.on;
    crate::usage::show_local(on);
    if !on {
        close();
        return;
    }
    tokio::spawn(async {
        if program().is_none() && !alive().await {
            return changed();
        }
        if let Err(e) = async { ensure().await?; models(true).await }.await {
            warn!("Local AI: {e:#}");
        }
        changed();
    });
}

/// The Local AI page.
pub async fn state(fresh: bool) -> Value {
    let cfg = hub().cfg();
    let l = &cfg.ai.local;
    let running = alive().await;
    let all = if running { models(fresh).await.unwrap_or_default() } else { vec![] };
    let jobs: Vec<String> = [Job::Everyday, Job::Think, Job::Docs].iter().map(|j| pick(l, *j, &all).map(|m| m.name).unwrap_or_default()).collect();
    let card = tokio::task::spawn_blocking(card).await.ok().flatten();
    let pull = PULL.lock().unwrap().as_ref().map(|p| json!({"model": p.model, "pct": p.pct, "line": p.line}));
    let ended = PULLED.lock().unwrap().as_ref().map(|p| json!({"msg": p.0, "ok": p.1}));
    let cloud = crate::ai::display_name(&cloud_of(&cfg));
    json!({
        "on": l.on, "who": l.who, "label": l.label, "slow": l.slow, "join": l.join, "docs": l.docs, "folders": l.folders, "keep_old": l.keep_old,
        "installed": running || program().is_some(), "running": running, "cloud": cloud,
        "models": all.iter().map(|m| json!({"name": m.name, "size": m.size, "can": m.can, "own": m.own})).collect::<Vec<_>>(),
        "jobs": {"model": jobs[0], "think": jobs[1], "docs_model": jobs[2]},
        "card": card.map(|(n, gb)| json!({"name": n, "gb": gb.round(), "says": card_says(&n, gb)})),
        "folder": models_folder(), "pull": pull, "ended": ended, "waiting": crate::docs::waiting(),
    })
}

/// What the Local AI page asks for.
pub async fn page(v: &Value) -> Result<Value> {
    let name = || v["model"].as_str().unwrap_or("").trim().to_string();
    let mut said = String::new();
    match v["op"].as_str().unwrap_or("") {
        "set" => {
            let was = hub().cfg().ai.local.clone();
            let mut set = v["set"].clone();
            // the first time documents are switched on, they have a folder of their own
            if set["docs"] == true && was.folders.is_empty() && set["folders"].is_null() {
                set["folders"] = json!([crate::docs::first_folder()?]);
            }
            hub().save(&json!({"ai": {"local": set}}))?;
            let now = hub().cfg().ai.local.clone();
            if was.on != now.on {
                info!("app: Local AI {}", if now.on { "on" } else { "off" });
                crate::history::note(format!("Local AI switched {}", if now.on { "on" } else { "off" }), true);
                wake();
            }
            changed();
        }
        "get" => download(name())?,
        "stop" => stop_download(),
        "remove" => {
            let n = name();
            if !name_ok(&n) {
                bail!("that isn't a model's name");
            }
            let r = http().delete(format!("{}/api/delete", base())).json(&json!({"model": n})).timeout(Duration::from_secs(20)).send().await.map_err(away)?;
            if !r.status().is_success() {
                bail!("Ollama couldn't remove that one");
            }
            forget();
            said = format!("{n} removed");
            models(true).await?;
            changed();
        }
        "test" => said = test(&name()).await?,
        "start" => {
            ensure().await?;
            models(true).await?;
            changed();
        }
        "look" => {
            forget();
            crate::install::refresh_path().await;
        }
        // chosen in Windows' own window
        "folder" => {
            if let Some(f) = tokio::task::spawn_blocking(|| crate::render::pick_folder("Choose where Ollama keeps its models")).await?? {
                said = move_models(&f)?;
            }
        }
        "add" => {
            if let Some(f) = tokio::task::spawn_blocking(|| crate::render::pick_folder("Choose a folder the local AI may work in")).await?? {
                let mut l = hub().cfg().ai.local.folders.clone();
                if !l.contains(&f) {
                    l.push(f);
                }
                hub().save(&json!({"ai": {"local": {"folders": l}}}))?;
            }
        }
        // Try It, on the Documents box
        "doc" => {
            let q: String = v["text"].as_str().unwrap_or("").trim().chars().take(1000).collect();
            let d = crate::docs::heard(&q).context("name one of your documents, such as “add a budget line to my holiday plan”")?;
            said = crate::docs::run(d, None).await?;
        }
        "answer" => crate::docs::answer(v["id"].as_u64().unwrap_or(0), v["what"].as_str().unwrap_or("")),
        _ => bail!("unknown request"),
    }
    let mut s = state(false).await;
    s["said"] = json!(said);
    Ok(s)
}

/// Is it answering, how fast, and on what?
async fn test(name: &str) -> Result<String> {
    ensure().await?;
    let m = models(true).await?.into_iter().find(|m| m.name == name).context("that model isn't on this PC")?;
    let t0 = Instant::now();
    chat(&m, &[(true, "Say hello in five words.".into())], "You are a friendly desk assistant.", false, vec![], None, Duration::from_secs(180), None).await?;
    let on = get("/api/ps").await.ok().and_then(|v| {
        let r = v["models"].as_array()?.iter().find(|x| x["name"] == name)?.clone();
        let (all, fast) = (r["size"].as_u64()?, r["size_vram"].as_u64().unwrap_or(0));
        Some(if fast == 0 { ", on the processor (slower)" } else if fast < all { ", partly on the graphics card" } else { ", on the graphics card" })
    });
    Ok(format!("{name} answered in {:.1} s{}", t0.elapsed().as_secs_f32(), on.unwrap_or("")))
}

// ------------------------------------------------------------ asking it ---

/// It leaves this one to a cloud AI, or it couldn't start in time.
#[derive(Debug)]
pub struct PassOn(pub &'static str);
impl std::fmt::Display for PassOn {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for PassOn {}

tokio::task_local! {
    /// how this question is put to it: which job, and whether it may pass it on
    static HOW: (Job, bool);
    /// the person has said that this may go to a cloud AI
    static MAY_LEAVE: ();
}

const PASS: &str = "[[cloud]]";
/// What it's told as well, when it may pass a question on.
const MAY_PASS: &str = "You run on this PC, with no internet. If a question needs today's facts (news, prices, scores, anything recent), or is too hard to answer well, or you aren't sure of the facts, reply with exactly [[cloud]] and nothing else: a bigger AI answers it instead. Answer everyday requests and short questions yourself.";

/// Answer as "ollama" in `Ai::answer`: the conversation so far, and what it's told.
pub(crate) async fn answer(cfg: &Config, h: &[(bool, String)], imgs: &[std::sync::Arc<crate::pics::Pic>], on: OnText<'_>) -> Result<String> {
    let l = &cfg.ai.local;
    if !l.on {
        bail!("Local AI is off: switch it on under AI and Usage");
    }
    let (job, pass) = HOW.try_with(|h| *h).unwrap_or((Job::Everyday, false));
    let wait = if pass && l.slow { SLOW } else { Duration::from_secs(cfg.claude.timeout_s.max(60)) };
    let t0 = Instant::now();
    let start = async {
        ensure().await?;
        let all = models(false).await?;
        let usual = pick(l, job, &all).context("there's no model yet: download one under Local AI")?;
        anyhow::Ok(if imgs.is_empty() { (usual, false) } else { eyes(cfg, job, &all).map_or((usual, false), |m| (m, true)) })
    };
    let (m, looks) = match tokio::time::timeout(wait, start).await {
        Ok(m) => m?,
        Err(_) => return Err(PassOn("it didn't start in time").into()),
    };
    // (only a follow-up question goes without the pictures from earlier: it's about the words that were said)
    if !looks && imgs.iter().any(|p| p.is_screen()) || !looks && !crate::pics::here().pics.is_empty() {
        bail!("{}", crate::pics::blind(&m.name));
    }
    let mut h = h.to_vec();
    if let (true, Some(last)) = (looks, h.last_mut()) {
        last.1 = format!("{}\n\n{}", crate::pics::note(imgs), last.1);
    }
    let img = if looks { imgs.iter().map(|p| p.base64()).collect() } else { vec![] };
    let mut system = crate::ai::told(cfg, ID, &m.name);
    if pass {
        system = format!("{system} {MAY_PASS}");
    }
    let left = wait.saturating_sub(t0.elapsed()).max(Duration::from_secs(1));
    chat(&m, &h, &system, job == Job::Think, img, None, left, on.map(|on| (on, pass))).await
}

/// Ask this model. `first`: how long it may take to begin. `on`: who hears it as it's written, and whether it may pass it on.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn chat(m: &Model, h: &[(bool, String)], system: &str, think: bool, imgs: Vec<String>, form: Option<(Value, u64)>, first: Duration, on: Option<(&(dyn Fn(Piece) + Send + Sync), bool)>) -> Result<String> {
    let mut msgs = vec![json!({"role": "system", "content": system})];
    msgs.extend(h.iter().map(|(u, t)| json!({"role": if *u { "user" } else { "assistant" }, "content": t})));
    if let (false, Some(last)) = (imgs.is_empty(), msgs.last_mut()) {
        last["images"] = json!(imgs);
    }
    let room = form.as_ref().map_or(ROOM, |f| f.1);
    let mut body = json!({"model": m.name, "messages": msgs, "stream": true, "keep_alive": "10m", "options": {"num_ctx": room}});
    if m.can.iter().any(|c| c == "thinking") {
        body["think"] = json!(think);
    }
    if let Some((f, _)) = form.filter(|f| !f.0.is_null()) {
        body["format"] = f;
    }
    let pass = on.is_some_and(|o| o.1);
    let slow = || -> anyhow::Error { if pass { PassOn("it was slow to start").into() } else { anyhow!("the local model took too long to answer") } };
    let by = Instant::now() + first;
    let mut r = match tokio::time::timeout(first, http().post(format!("{}/api/chat", base())).json(&body).send()).await {
        Ok(r) => r.map_err(away)?,
        Err(_) => return Err(slow()),
    };
    if !r.status().is_success() {
        let v = r.json::<Value>().await.unwrap_or(Value::Null);
        bail!("the local model couldn't answer: {}", v["error"].as_str().unwrap_or("no reason given").chars().take(160).collect::<String>());
    }
    let (mut lines, mut text, mut told, mut begun, mut thought, mut done) = (Lines::default(), String::new(), 0, false, false, false);
    while !done {
        let wait = if begun { Duration::from_secs(60) } else { by.saturating_duration_since(Instant::now()) };
        let c = match tokio::time::timeout(wait, r.chunk()).await {
            Ok(c) => c.map_err(|_| anyhow!("the local model stopped part way"))?,
            Err(_) if !begun => return Err(slow()),
            Err(_) => bail!("the local model stopped part way"),
        };
        let Some(c) = c else { break };
        for v in lines.add(&c)? {
            if let Some(e) = v["error"].as_str() {
                bail!("the local model stopped: {}", e.chars().take(160).collect::<String>());
            }
            let more = |k: &str| v["message"][k].as_str().filter(|t| !t.is_empty());
            if let Some(t) = more("thinking") {
                begun = true;
                if let Some((on, _)) = on {
                    if !std::mem::replace(&mut thought, true) {
                        on(Piece::Thinking);
                    }
                    on(Piece::Thought(t));
                }
            }
            if let Some(t) = more("content") {
                begun = true;
                text.push_str(t);
                if text.len() > 400_000 {
                    bail!("the local model went on for too long");
                }
                let so_far = text.trim_start();
                if pass && told == 0 && so_far.starts_with(PASS) {
                    return Err(PassOn("it left this one to a bigger AI").into());
                }
                // (nothing shows until it's clear that it isn't passing it on)
                if let (Some((on, _)), false) = (on, pass && told == 0 && PASS.starts_with(so_far)) {
                    on(Piece::Text(&text[told..]));
                    told = text.len();
                }
            }
            if v["done"] == true {
                done = true;
                crate::usage::add_ask(ID);
                crate::usage::add_tokens(ID, v["prompt_eval_count"].as_u64().unwrap_or(0), v["eval_count"].as_u64().unwrap_or(0));
            }
        }
    }
    if !done {
        bail!("the local model stopped part way");
    }
    let text = text.replace(PASS, "").trim().to_string();
    if text.is_empty() {
        return Err(if pass { PassOn("it had no answer").into() } else { anyhow!("the local model had no answer") });
    }
    Ok(text)
}

/// The model for this job, with Ollama running.
pub(crate) async fn model_for(job: Job) -> Result<Model> {
    ensure().await?;
    pick(&hub().cfg().ai.local, job, &models(false).await?).context("there's no model yet: download one under Local AI")
}
impl Model {
    pub(crate) fn called(&self) -> &str {
        &self.name
    }
}

/// Someone is talking: have the everyday model loaded by the time they've finished.
pub(crate) async fn warm(cfg: &Config) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if !ready(cfg) || LAST.lock().unwrap().replace(Instant::now()).is_some_and(|t| t.elapsed() < Duration::from_secs(60)) {
        return;
    }
    if let Ok(m) = model_for(Job::Everyday).await {
        // (a question with no words only loads it)
        let _ = post("/api/chat", &json!({"model": m.name, "messages": [], "keep_alive": "10m", "options": {"num_ctx": ROOM}}), 60).await;
    }
}

// ------------------------------------------------------------ who answers ---

/// "Think hard about…": the model for harder things.
fn think_hard(q: &str) -> bool {
    let q = q.to_lowercase();
    ["think hard", "think carefully", "think it through", "think deeply", "think about it carefully", "take your time"].iter().any(|w| q.contains(w))
}
/// It plainly needs the internet, so a local model isn't asked first.
fn needs_live(q: &str) -> bool {
    let q = format!(" {} ", q.to_lowercase().replace(|c: char| !c.is_alphanumeric(), " "));
    [" news ", " latest ", " headlines ", " share price ", " stock price ", " search the web ", " search online ", " look it up ", " look up ", " final score ", " who won "].iter().any(|w| q.contains(w))
}

/// Which cloud AI is asked when the local one passes something on: the main Companion's.
pub(crate) fn cloud_of(cfg: &Config) -> String {
    let mut c = cfg.clone();
    crate::companions::cfg_for(crate::bots::DESK, &mut c);
    if c.ai.platform == ID { cfg.ai.platform.clone() } else { c.ai.platform }
}

/// The local model's answer. None: it's for the cloud AI. `must`: it was asked by name, or there's no other to ask.
pub(crate) async fn first(cfg: &Config, claude: &crate::Claude, heard: &str, hints: &str, must: bool, on: OnText<'_>) -> Result<Option<String>> {
    let l = &cfg.ai.local;
    if !must && (!ready(cfg) || needs_live(heard)) {
        return Ok(None);
    }
    let job = if think_hard(heard) { Job::Think } else { Job::Everyday };
    let spoken = AtomicBool::new(false);
    let watch = |p: Piece| {
        if let Piece::Text(_) = &p {
            spoken.store(true, Relaxed);
        }
        if let Some(on) = on {
            on(p);
        }
    };
    if let Some(on) = on {
        on(Piece::Ask(&[ID.to_string()]));
    }
    let q = if hints.is_empty() { heard.to_string() } else { format!("{heard}\n\n{}", hints.trim_start()) };
    match HOW.scope((job, !must), claude.ask_as(ID, &q, Some(&watch))).await {
        Ok(a) => {
            if let Some(on) = on.filter(|_| l.label) {
                let all = models(false).await.unwrap_or_default();
                let looked = if claude.looking().await { eyes(cfg, job, &all) } else { None };
                let m = looked.or_else(|| pick(l, job, &all)).map(|m| m.name).unwrap_or_default();
                on(Piece::By(format!("{m} \u{b7} on this PC")));
            }
            Ok(Some(a))
        }
        Err(e) if must || spoken.load(Relaxed) => Err(e),
        // (without the switch for it, one that's slow or off says so)
        Err(e) if e.downcast_ref::<PassOn>().is_none() && !l.slow => Err(e),
        Err(e) => {
            info!("Local AI: {e:#}, so the cloud is asked");
            Ok(None)
        }
    }
}

/// May this go to a cloud AI? In Local Only never; and when the person wants to be asked, only once they've said so.
/// `earlier`: what was said before goes with it.
pub(crate) async fn may_leave(cfg: &Config, names: &str, q: &str, earlier: bool) -> Result<()> {
    let l = &cfg.ai.local;
    if l.only() {
        bail!("Local Only is on, so nothing goes to {names}. Change it under AI and Usage, Local AI");
    }
    if !l.on || l.who != "ask" || MAY_LEAVE.try_with(|_| ()).is_ok() {
        return Ok(());
    }
    let q = crate::actions::as_asked(q, &cfg.voice.spoken_hint);
    if crate::permit::ask_ai(NAME, &format!("Ask {names}"), &leaving(&q, earlier)).await != Some(true) {
        bail!("Not sent to {names}");
    }
    Ok(())
}
/// What the card says goes.
fn leaving(q: &str, earlier: bool) -> String {
    let short: String = q.chars().take(600).collect();
    let more = if short.len() < q.len() { "\u{2026}" } else { "" };
    format!("{}:\n{short}{more}", if earlier { "This leaves your PC, and your earlier conversation goes with it" } else { "This leaves your PC" })
}
/// The person has said yes, or named the AI themselves: what's asked in here isn't asked about again.
pub(crate) async fn let_go<F: std::future::Future>(f: F) -> F::Output {
    MAY_LEAVE.scope((), f).await
}

/// What an AI (local or cloud) wants done that needs Allow: a heading and what's in it, or None. Only what's known to be harmless
/// goes without.
pub(crate) fn risky(acts: &[String]) -> Option<(String, String)> {
    let l: Vec<&String> = acts.iter().filter(|a| needs_ok(a)).collect();
    let closes: Vec<String> = l.iter().filter_map(|a| if let Some(Cmd::Close(n)) = voicecmd::parse(a) { Some(cap(&n)) } else { None }).collect();
    match l.len() {
        0 => None,
        n if closes.len() == n => Some((format!("Close {n} App{}", if n == 1 { "" } else { "s" }), closes.join(", "))),
        1 => Some(("Do This".into(), cap(l[0]))),
        n => Some((format!("Do {n} Things"), l.iter().map(|a| cap(a)).collect::<Vec<_>>().join("\n"))),
    }
}
/// What `ai` may do of what it wants: everything harmless, and the rest only with Allow. And whether something was left out.
pub(crate) async fn allowed(ai: &str, acts: Vec<String>, local: bool) -> (Vec<String>, bool) {
    let may = crate::bots::cfg_here().may.clone();
    // what will be asked about anyway, by What Bots May Do, isn't asked twice (the local AI's risky ones always are)
    let asked_later = |a: &String| match voicecmd::parse(a) {
        Some(Cmd::Close(_)) => may.apps != "always" || !local,
        Some(Cmd::Press(_) | Cmd::Switch(..)) => !local && may.pc != "always",
        _ => false,
    };
    let now: Vec<String> = acts.iter().filter(|a| !asked_later(a)).cloned().collect();
    let Some((title, text)) = risky(&now) else { return (acts, false) };
    if crate::permit::ask_ai(ai, &title, &text).await == Some(true) {
        return (acts, false);
    }
    (acts.into_iter().filter(|a| !needs_ok(a) || asked_later(a)).collect(), true)
}
#[cfg(test)]
fn harmless(mut acts: Vec<String>) -> Vec<String> {
    acts.retain(|a| !needs_ok(a));
    acts
}
/// The answer, with what there is to say about what was done, and whether some of it wasn't allowed.
pub(crate) fn with_what_was_left(text: String, mut said: Vec<String>, left: bool) -> String {
    if left {
        said.push("You didn\u{2019}t allow the rest, so it wasn\u{2019}t done".into());
    }
    match (text.is_empty(), said.is_empty()) {
        (true, true) => "Done.".into(),
        (true, false) => said.join(". "),
        (false, _) if left => format!("{text}\n\nNot done: you didn\u{2019}t allow it."),
        _ => text,
    }
}
fn cap(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
pub(crate) fn needs_ok(a: &str) -> bool {
    if aicontrol::bot_message(a, &[]).is_some() || a.to_ascii_lowercase().strip_prefix("open ").is_some_and(|u| aicontrol::web_address(u).is_some()) {
        return false;
    }
    use Cmd as C;
    match voicecmd::parse(a) {
        None => false, // (not one that's known: nothing is done)
        Some(c) => !matches!(
            c,
            C::Timer(..) | C::StopTimer | C::VolumeStep(_) | C::VolumeSet(_) | C::Mute | C::MicMute | C::Pause | C::Play | C::Next | C::Prev | C::Lock | C::ScreensOff | C::Open(_) | C::PlayGame(_)
                | C::SpotifyLike | C::SpotifyShuffle | C::NowPlaying | C::Focus(_) | C::FocusFor(_) | C::FocusDo(_) | C::Meeting(_) | C::Day(_) | C::Remind(..) | C::Done(_) | C::Celebrate | C::Server
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn m(name: &str, can: &[&str]) -> Model {
        Model { name: name.into(), size: 1, can: can.iter().map(|c| c.to_string()).collect(), own: false }
    }

    #[test]
    fn only_local_models() {
        for n in ["qwen3.5:9b", "deepseek-r1:14b", "hf.co/someone/Model-GGUF:Q4_K_M", "my-desk-model"] {
            assert!(name_ok(n), "{n}");
        }
        for n in ["", "gpt-oss:120b-cloud", "qwen3.5:Cloud", "a b", "../x", "-x", "x\"y", "http://evil"] {
            assert!(!name_ok(n), "{n}");
        }
        assert!(remote(&json!({"name": "x", "remote_host": "https://ollama.com"})) && !remote(&json!({"name": "x"})));
        let mut raw = json!({});
        assert!(save(&mut raw, &json!({"model": "kimi:cloud"})).is_err() && save(&mut raw, &json!({"who": "cloud"})).is_err());
        save(&mut raw, &json!({"on": true, "who": "only", "model": "qwen3.5:9b"})).unwrap();
        assert_eq!(raw["ai"]["local"], json!({"on": true, "who": "only", "model": "qwen3.5:9b"}));
    }
    #[test]
    fn a_model_for_each_job() {
        let all = [m("a", &["completion"]), m("b", &["completion", "thinking"])];
        let mut l = LocalCfg { model: "a".into(), ..Default::default() };
        let of = |l: &LocalCfg, j| pick(l, j, &all).unwrap().name;
        assert_eq!((of(&l, Job::Everyday), of(&l, Job::Think), of(&l, Job::Docs)), ("a".into(), "b".into(), "a".into()));
        l.model = "gone".into();
        assert_eq!(of(&l, Job::Everyday), "a");
        assert!(pick(&l, Job::Docs, &[]).is_none());
    }
    #[test]
    fn risky_things_need_a_yes() {
        let l = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(risky(&l(&["close word", "close spotify", "volume up"])), Some(("Close 2 Apps".into(), "Word, Spotify".into())));
        assert_eq!(risky(&l(&["show bot stats", "brightness 40", "set a 10 minute timer", "open spotify", "lock the computer"])), None);
        for a in ["turn off the heater", "press focus", "turn on the desk lamp"] {
            assert!(needs_ok(a), "{a}");
        }
        assert_eq!(risky(&l(&["turn off the heater", "close word"])).unwrap().0, "Do 2 Things");
    }
    #[test]
    fn without_a_yes_only_the_harmless_is_done() {
        let l = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(harmless(l(&["show bot stats", "close word", "volume up", "turn off the heater"])), l(&["show bot stats", "volume up"]));
        assert_eq!(with_what_was_left("Right away.".into(), vec![], true), "Right away.\n\nNot done: you didn\u{2019}t allow it.");
        assert_eq!(with_what_was_left(String::new(), vec![], false), "Done.");
        assert!(with_what_was_left(String::new(), vec!["Volume 40".into()], true).starts_with("Volume 40. You didn"));
    }
    #[test]
    fn the_card_says_what_leaves() {
        assert_eq!(leaving("How tall is it?", false), "This leaves your PC:\nHow tall is it?");
        let t = leaving(&"x".repeat(700), true);
        assert!(t.starts_with("This leaves your PC, and your earlier conversation goes with it:\nxxx") && t.ends_with("x\u{2026}"));
    }
    #[test]
    fn where_a_question_goes() {
        assert!(needs_live("What's the latest news?") && needs_live("Who won the match") && !needs_live("What's a newsagent?"));
        assert!(think_hard("Think hard: which is better?") && !think_hard("What do you think?"));
    }
    #[test]
    fn lines_in_any_pieces() {
        let mut l = Lines::default();
        assert!(l.add(b"{\"a\":").unwrap().is_empty());
        assert_eq!(l.add(b"1}\nrubbish\n{\"b\":2}\n{").unwrap(), [json!({"a": 1}), json!({"b": 2})]);
    }
    #[test]
    fn what_the_card_can_do() {
        assert!(card_says("AMD Radeon RX 9070 XT", 16.0).contains("about 12 GB") && card_says("AMD Radeon RX 9070 XT", 16.0).contains("Vulkan"));
        assert!(!card_says("AMD Radeon RX 7900 XTX", 24.0).contains("Vulkan") && !card_says("NVIDIA GeForce RTX 4070", 12.0).contains("Vulkan"));
    }
}
