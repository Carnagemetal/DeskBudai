//! Routines: one phrase (or an NFC tag) that does several things, in order. They're set up by voice ("new routine", then
//! one step at a time) or by hand on the app's Routines page, and kept beside each profile's settings
//! (`deskbot_routines.json`). Nothing runs till they've been switched on there, after its warning.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::{info, warn};

use crate::app::hub;
use crate::config::Action;
use crate::{actions, apps, bots, voicecmd};

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Step {
    /// "open", "close", "close_all", "save_all", "desktop", "power", "ha", "button", "bot", "say" or "wait"
    r#do: String,
    /// an app's name, what to say, a button's or Home Assistant entity's id, or "lock", "screens_off", "restart", "shutdown"
    what: String,
    /// the name of the button or entity, for showing
    name: String,
    /// "on" or "off" (Home Assistant), "volume" or "brightness" (the bot)
    how: String,
    /// seconds, or the bot's volume or brightness
    n: u32,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Routine {
    id: String,
    name: String,
    phrases: Vec<String>,
    steps: Vec<Step>,
    /// Run or Cancel on the bot first
    ask: bool,
    on: bool,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Store {
    /// switched on in the app, past its warning
    on: bool,
    list: Vec<Routine>,
}

const MOST_ROUTINES: usize = 50;
const MOST_STEPS: usize = 20;
/// Programs that save the file they have open on Ctrl+S, without asking where. Others are left alone: in a web browser,
/// say, Ctrl+S puts up a window of its own.
const SAVES: &[&str] = &["winword", "excel", "powerpnt", "onenote", "notepad", "notepad++", "code", "devenv", "photoshop", "illustrator", "indesign", "afterfx", "premiere pro", "blender", "audacity", "reaper"];
/// How long setting up by voice waits for the next thing to be said.
const IDLE: Duration = Duration::from_secs(120);

fn file() -> std::path::PathBuf {
    hub().config_path().with_file_name("deskbot_routines.json")
}
static FILE: Mutex<()> = Mutex::new(());
fn store() -> Result<Store> {
    crate::files::load(&file())
}
fn keep<R>(change: impl FnOnce(&mut Store) -> Result<R>) -> Result<R> {
    let _one = FILE.lock().unwrap();
    let mut s = store()?;
    let r = change(&mut s)?;
    crate::files::write(&file(), &serde_json::to_string_pretty(&s)?)?;
    Ok(r)
}

static AI: OnceLock<Arc<crate::ai::Ai>> = OnceLock::new();
pub fn start(claude: Arc<crate::ai::Ai>) {
    let _ = AI.set(claude);
}

// ------------------------------------------------------------ words ---

/// As a phrase is compared: the words alone, in lower case.
pub(crate) fn plain(t: &str) -> String {
    let t: String = t.to_lowercase().chars().filter(|c| !matches!(c, '\'' | '’')).map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    let mut w: Vec<&str> = t.split_whitespace().collect();
    while w.first().is_some_and(|x| ["please", "ok", "okay", "um", "uh", "so"].contains(x)) {
        w.remove(0);
    }
    while w.last().is_some_and(|x| ["please", "thanks"].contains(x)) {
        w.pop();
    }
    w.join(" ")
}

/// The routine this is a phrase of.
fn matching<'a>(list: &'a [Routine], heard: &str) -> Option<&'a Routine> {
    let said = plain(heard);
    let run = said.strip_prefix("run ").or_else(|| said.strip_prefix("do ")).map(|r| r.trim_start_matches("the ").trim_end_matches(" routine"));
    list.iter().filter(|r| r.on).find(|r| r.phrases.iter().any(|p| *p == said || run == Some(p.as_str())))
}

/// A step as it's said, while setting up. Home Assistant entities and buttons are still only names here.
fn parse_step(heard: &str) -> Option<Step> {
    use voicecmd::Cmd as C;
    let s = plain(heard);
    let s = ["then ", "and then ", "next ", "and ", "after that "].iter().fold(s.as_str(), |s, p| s.strip_prefix(p).unwrap_or(s));
    let step = |d: &str, what: &str| Some(Step { r#do: d.into(), what: what.into(), ..Step::default() });
    let has = |x: &str| s.split(' ').any(|w| w == x);
    match s {
        "save everything" | "save all" | "save my work" | "save all my work" | "save all files" => return step("save_all", ""),
        "close all" | "close all apps" | "close all the apps" | "close everything" | "close all windows" | "close all my apps" => return step("close_all", ""),
        "show desktop" | "show the desktop" | "minimise everything" | "minimize everything" | "minimise all" | "minimize all" | "show my desktop" => return step("desktop", ""),
        _ => {}
    }
    if ["shut down", "shutdown", "power off", "turn off the pc", "turn off the computer", "switch off the pc", "switch off the computer"].iter().any(|p| s.starts_with(p)) {
        return step("power", "shutdown");
    }
    if s.starts_with("restart") || s.starts_with("reboot") {
        return step("power", "restart");
    }
    for p in ["wait ", "pause for "] {
        if let Some(r) = s.strip_prefix(p) {
            let (n, unit) = r.split_once(' ').unwrap_or((r, "seconds"));
            let n: u32 = n.parse().ok().or_else(|| ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"].iter().position(|w| *w == n).map(|i| i as u32 + 1))?;
            return unit.starts_with("second").then(|| Step { r#do: "wait".into(), n: n.clamp(1, 60), ..Step::default() });
        }
    }
    if let Some(r) = s.strip_prefix("say ") {
        return step("say", r);
    }
    if has("bot") && (has("volume") || has("brightness")) {
        let how = if has("volume") { "volume" } else { "brightness" };
        let n: u32 = s.split(' ').find_map(|w| w.parse().ok())?;
        return Some(Step { r#do: "bot".into(), how: how.into(), n: n.min(100), ..Step::default() });
    }
    // "film scene", "run the film scene"
    if let Some(r) = s.strip_suffix(" scene") {
        let r = ["run ", "start ", "set ", "the "].iter().fold(r, |r, p| r.strip_prefix(p).unwrap_or(r));
        return (!r.is_empty()).then(|| Step { r#do: "ha".into(), name: format!("{r} scene"), how: "on".into(), ..Step::default() });
    }
    match voicecmd::parse(s)? {
        C::Lock => step("power", "lock"),
        C::ScreensOff => step("power", "screens_off"),
        C::Open(a) | C::PlayGame(a) => step("open", &a),
        C::Close(a) => step("close", &a),
        C::Switch(on, name) => Some(Step { r#do: "ha".into(), name, how: if on { "on" } else { "off" }.into(), ..Step::default() }),
        C::Press(label) => Some(Step { r#do: "button".into(), name: label, ..Step::default() }),
        _ => None,
    }
}

/// Fill in which entity or button a spoken name means.
async fn resolve(mut s: Step) -> Result<Step> {
    match s.r#do.as_str() {
        "ha" if s.what.is_empty() => {
            if hub().cfg().home_assistant.url.trim().is_empty() {
                bail!("connect Home Assistant on the Integrations page first");
            }
            let list = crate::ha::entities().await?;
            let scene = s.name.ends_with(" scene");
            let want = s.name.trim_end_matches(" scene").to_string();
            let (m, e) = list
                .as_array()
                .into_iter()
                .flatten()
                .filter(|e| !e["id"].as_str().unwrap_or("").contains("sensor.") && (!scene || e["id"].as_str().unwrap_or("").starts_with("scene.")))
                .map(|e| (voicecmd::name_match(&want, e["name"].as_str().unwrap_or("")), e))
                .max_by_key(|x| x.0)
                .ok_or_else(|| anyhow!("Home Assistant has nothing like that"))?;
            if m < 60 {
                bail!("Home Assistant has nothing called {want}");
            }
            s.what = e["id"].as_str().unwrap_or("").into();
            s.name = e["name"].as_str().unwrap_or("").into();
        }
        "button" if s.what.is_empty() => {
            let (id, label) = crate::nfc::buttons()
                .into_iter()
                .map(|b| (voicecmd::name_match(&s.name, &b.1), b))
                .filter(|x| x.0 >= 60)
                .max_by_key(|x| x.0)
                .map(|x| x.1)
                .ok_or_else(|| anyhow!("there's no button called {}", s.name))?;
            (s.what, s.name) = (id, label);
        }
        _ => {}
    }
    Ok(s)
}

fn title(t: &str) -> String {
    t.split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// (what a step does, a note under it)
fn label(s: &Step) -> (String, String) {
    let t = |a: &str, b: &str| (a.to_string(), b.to_string());
    match s.r#do.as_str() {
        "open" => (format!("Open {}", title(&s.what)), "Opens the app".into()),
        "close" => (format!("Close {}", title(&s.what)), "Asks it to close, never forces".into()),
        "close_all" => t("Close All Apps", "Asks each to close, never forces"),
        "save_all" => t("Save Where Possible", "Presses Ctrl+S in Office, editors and the like. Not every app can be saved this way"),
        "desktop" => t("Show Desktop", "Minimises what is left"),
        "power" => match s.what.as_str() {
            "shutdown" => t("Shut Down This PC", "Apps with unsaved work may ask first"),
            "restart" => t("Restart This PC", "Apps with unsaved work may ask first"),
            "lock" => t("Lock This PC", ""),
            _ => t("Screens Off", ""),
        },
        "ha" => (format!("Home Assistant: {}", s.name), if s.what.starts_with("scene.") { "Scene".into() } else { format!("Switch {}", s.how) }),
        "button" => (format!("Press {}", s.name), "One of your buttons".into()),
        "bot" => (format!("Bot {} {}%", title(&s.how), s.n), String::new()),
        "say" => (format!("Say “{}”", s.what), "On the bot".into()),
        "wait" => (format!("Wait {} Seconds", s.n), String::new()),
        _ => t("Unknown Step", ""),
    }
}

/// The routines in a saved file, for the Restore card: each one's name, and what it does. A button or something at home also
/// by its id, as the name beside it is only what the file says.
pub fn told(file: &Value) -> Vec<(String, String)> {
    let step = |s: &Step| match s.r#do.as_str() {
        "button" => format!("{} ({})", label(s).0, s.what),
        "ha" => format!("{} ({} {})", label(s).0, s.what, s.how),
        _ => label(s).0,
    };
    let one = |v: &Value| match serde_json::from_value::<Routine>(v.clone()) {
        Ok(r) => (r.name, r.steps.iter().map(step).collect::<Vec<_>>().join(", then ")),
        Err(_) => (v["name"].as_str().unwrap_or("").to_string(), "What it does can't be read".into()),
    };
    file["list"].as_array().into_iter().flatten().map(one).filter(|r| !r.1.is_empty()).collect()
}

fn needs_power(r: &Routine) -> bool {
    powers(&r.steps)
}
/// Whether one set up by voice asks before it runs: always if it switches the PC off or restarts it (what was heard may be
/// wrong), else as the one it replaces did.
fn asks(before: Option<&Routine>, steps: &[Step]) -> bool {
    powers(steps) || before.is_some_and(|r| r.ask)
}
fn powers(steps: &[Step]) -> bool {
    steps.iter().any(|s| s.r#do == "power" && matches!(s.what.as_str(), "shutdown" | "restart"))
}

// ------------------------------------------------------------ running ---

static RUNNING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Clone, Copy, PartialEq)]
pub enum From {
    Voice,
    Tag,
    /// a Task Group that starts with it
    Group,
    /// Test, pressed in the app
    App,
}

/// Start a routine. It goes on by itself (it may wait for Run or Cancel on the bot, whose answer comes down the
/// connection the request came up, so nothing here may hold that up).
fn launch(r: Routine, from: From) -> Result<()> {
    bots::check_pc()?;
    let Ok(one) = RUNNING.try_lock() else { bail!("a routine is already running") };
    let who = bots::asker();
    let ask = from != From::App && (r.ask || matches!(from, From::Tag | From::Group) && needs_power(&r));
    let work = async move {
        let _one = one;
        if ask {
            let what = r.steps.iter().map(|s| label(s).0).collect::<Vec<_>>().join(", then ");
            match crate::permit::ask_run(&r.name, &what).await {
                Some(true) => {}
                Some(false) => return say_toast(&format!("{} cancelled", r.name), None),
                None => return crate::extras::tell(&format!("{} didn't run: it asks first, and nobody pressed Run on the bot.", r.name), "sad", true),
            }
        }
        info!("routine: running \"{}\" ({} steps)", r.name, r.steps.len());
        let of = r.steps.len();
        for (i, s) in r.steps.iter().enumerate() {
            let what = label(s).0;
            say_toast(&format!("{}\n{} of {of}: {what}", r.name, i + 1), Some((i + 1, of)));
            if let Err(e) = step(s).await {
                warn!("routine \"{}\" step {}: {e:#}", r.name, i + 1);
                let why = e.to_string().chars().take(120).collect::<String>();
                return crate::extras::tell(&format!("{} stopped at step {}: {why}", r.name, i + 1), "sad", true);
            }
        }
        say_toast(&format!("{} done", r.name), None);
        crate::news::tell(&[], crate::news::News::new("routine", "ROUTINE", format!("{}\nAll {of} step{} done", r.name, if of == 1 { "" } else { "s" })));
    };
    match who {
        Some(a) => tokio::spawn(async move { bots::asked_on(&a, work).await }),
        None => tokio::spawn(work),
    };
    Ok(())
}

fn say_toast(text: &str, at: Option<(usize, usize)>) {
    let mut m = json!({"t": "toast", "text": text});
    if let Some((n, of)) = at {
        m["step"] = json!(n);
        m["of"] = json!(of);
    }
    hub().send_asked(m);
}

fn dry(what: &str) -> bool {
    let dry = std::env::var_os("DESKBOT_DRYRUN").is_some();
    if dry {
        warn!("DRY RUN: would {what}");
    }
    dry
}

/// The open windows that are someone's apps: not ours, and not the desktop or the task bar.
fn app_windows() -> Vec<apps::Window> {
    apps::open_windows().into_iter().filter(|w| !w.title.is_empty() && w.title != "Program Manager" && !apps::exe_name(&w.path).to_lowercase().starts_with("deskbot")).collect()
}

async fn keys(combo: &'static str) -> Result<()> {
    if dry(&format!("press {combo}")) {
        return Ok(());
    }
    tokio::task::spawn_blocking(move || actions::hotkey(combo)).await?
}

async fn step(s: &Step) -> Result<()> {
    let claude = AI.get().ok_or_else(|| anyhow!("not ready yet"))?;
    let cmd = |c: voicecmd::Cmd, missing: String| async move {
        match actions::run_voice_cmd(c, claude).await? {
            Some(_) => anyhow::Ok(()),
            None => Err(anyhow!(missing)),
        }
    };
    match s.r#do.as_str() {
        "open" => cmd(voicecmd::Cmd::Open(s.what.clone()), format!("there's no app called {}", s.what)).await?,
        "close" => cmd(voicecmd::Cmd::Close(s.what.clone()), format!("there's no app called {}", s.what)).await?,
        "close_all" => {
            bots::check_pc()?;
            let closed = tokio::task::spawn_blocking(|| apps::close(&app_windows())).await?;
            if matches!(closed, apps::Closed::Refused) {
                bail!("Windows wouldn't let me close one of them");
            }
        }
        "save_all" => {
            let mut done: Vec<String> = vec![];
            for w in app_windows() {
                let exe = apps::exe_name(&w.path).to_lowercase();
                let name = exe.trim_end_matches(".exe").to_string();
                if !SAVES.iter().any(|p| name == *p || name.starts_with(&format!("adobe {p}"))) || done.contains(&exe) {
                    continue;
                }
                done.push(exe.clone());
                if dry(&format!("save in {exe}")) {
                    continue;
                }
                // only once it's really in front, so the keys can't go somewhere else
                if apps::focus_program(&exe) {
                    tokio::time::sleep(Duration::from_millis(300)).await;
                    if apps::foreground().is_some_and(|f| apps::same_program(&f.0, &exe)) {
                        keys("ctrl+s").await?;
                        tokio::time::sleep(Duration::from_millis(600)).await;
                    }
                }
            }
        }
        "desktop" => keys("win+m").await?,
        "power" => {
            let a = match s.what.as_str() {
                "shutdown" => Action::Shutdown,
                "restart" => Action::Restart,
                "lock" => Action::Lock,
                _ => Action::ScreensOff,
            };
            actions::run_action(&a, claude).await?;
        }
        "ha" => {
            bots::check_pc()?;
            crate::ha::run(&s.how, &s.what).await?;
        }
        "button" => {
            actions::run_action(&crate::nfc::button(&s.what).map_err(|_| anyhow!("the button {} has gone, or has to be pressed on its own page", s.name))?, claude).await?;
        }
        "bot" => {
            let mut v = json!({});
            v[s.how.as_str()] = json!(s.n);
            if let Some(a) = bots::asker().filter(|a| !crate::companions::is(a)) {
                v["bot"] = json!(a);
            }
            if !crate::app::set_device(&v) {
                bail!("the bot isn't connected");
            }
        }
        "say" => {
            let on: Vec<String> = bots::asker().filter(|a| !crate::companions::is(a)).into_iter().collect();
            if !hub().say_via(&on, &s.what, "ask") {
                say_toast(&s.what, None);
            }
            tokio::time::sleep(Duration::from_millis(400 + 60 * s.what.len() as u64)).await;
        }
        "wait" => tokio::time::sleep(Duration::from_secs(s.n.clamp(1, 60).into())).await,
        _ => bail!("that step isn't one I know"),
    }
    Ok(())
}

/// A routine put down as an NFC tag.
pub fn run_tag(id: &str) -> Result<()> {
    let s = store()?;
    let r = s.list.iter().find(|r| r.id == id).filter(|r| s.on && r.on).ok_or_else(|| anyhow!("that tag's routine has gone, or is switched off"))?;
    launch(r.clone(), From::Tag)
}

/// One that a Task Group starts with.
pub fn run_group(id: &str) -> Result<()> {
    let s = store()?;
    let r = s.list.iter().find(|r| r.id == id).filter(|r| s.on && r.on).ok_or_else(|| anyhow!("it has gone, or is switched off"))?;
    launch(r.clone(), From::Group)
}
pub fn switched_on() -> bool {
    store().is_ok_and(|s| s.on)
}
/// The routine that runs on one of these.
pub fn says(phrases: &[String]) -> Option<String> {
    store().ok()?.list.into_iter().find(|r| r.phrases.iter().any(|p| phrases.contains(p))).map(|r| r.name)
}

/// (id, name) of every routine, for the NFC page.
pub fn names() -> Vec<(String, String)> {
    store().unwrap_or_default().list.into_iter().map(|r| (r.id, r.name)).collect()
}

// ------------------------------------------------------------ setting up by voice ---

#[derive(Clone)]
struct Said {
    asked: String,
    said: String,
    added: String,
}

struct Setup {
    name: String,
    steps: Vec<Step>,
    log: Vec<Said>,
    asked: String,
    listening: bool,
    at: Instant,
}

static SETUP: Mutex<Option<Setup>> = Mutex::new(None);

fn live(s: &mut Option<Setup>) -> Option<&mut Setup> {
    if let Some(x) = s.as_mut().filter(|x| x.listening && x.at.elapsed() > IDLE) {
        x.listening = false;
    }
    s.as_mut()
}

/// Is the next thing heard part of setting one up? (Then nothing may act on it early.)
pub fn setting_up() -> bool {
    live(&mut SETUP.lock().unwrap()).is_some_and(|s| s.listening)
}

const FIRST: &str = "What should I call it?";

fn begin(name: &str, steps: Vec<Step>) -> String {
    let asked = if name.is_empty() { FIRST.to_string() } else if steps.is_empty() { "What's the first step?".into() } else { "Next step?".into() };
    *SETUP.lock().unwrap() = Some(Setup { name: name.into(), steps, log: vec![], asked: asked.clone(), listening: true, at: Instant::now() });
    asked
}

/// Save what's being set up, as a new routine or over the one of the same name.
fn finish() -> Result<Routine> {
    let (name, steps) = {
        let mut g = SETUP.lock().unwrap();
        let s = g.as_mut().ok_or_else(|| anyhow!("nothing is being set up"))?;
        if s.name.is_empty() || s.steps.is_empty() {
            bail!("a routine needs a name and at least one step");
        }
        (s.name.clone(), s.steps.clone())
    };
    let before = store()?.list.into_iter().find(|r| plain(&r.name) == plain(&name));
    let ask = asks(before.as_ref(), &steps);
    let r = Routine {
        id: before.as_ref().map_or_else(new_id, |r| r.id.clone()),
        phrases: before.map_or_else(|| vec![plain(&name)], |r| r.phrases),
        name,
        steps,
        ask,
        on: true,
    };
    let r = put(r)?;
    *SETUP.lock().unwrap() = None;
    Ok(r)
}

/// Something said while setting up, or asking to. None: it's nothing to do with routines.
async fn setup_heard(heard: &str) -> Option<String> {
    let said = plain(heard);
    let starting = ["new routine", "set up a routine", "set up a new routine", "make a routine", "make a new routine", "create a routine", "create a new routine", "add a routine", "teach you a routine"].contains(&said.as_str());
    if starting {
        if bots::check_pc().is_err() {
            return Some("This bot isn't allowed to change things on the PC, so it can't set up routines.".into());
        }
        if !store().is_ok_and(|s| s.on) {
            return Some("Switch Routines on first, on the Routines page of the app.".into());
        }
        return Some(begin("", vec![]));
    }
    if !setting_up() || bots::check_pc().is_err() {
        return None;
    }
    let (named, count) = {
        let mut g = SETUP.lock().unwrap();
        let s = live(&mut g)?;
        s.at = Instant::now();
        (!s.name.is_empty(), s.steps.len())
    };
    let note = |added: String, reply: &str| {
        if let Some(s) = SETUP.lock().unwrap().as_mut() {
            s.log.push(Said { asked: std::mem::replace(&mut s.asked, reply.into()), said: heard.trim().trim_end_matches('.').into(), added });
        }
        reply.to_string()
    };
    if ["cancel", "cancel that", "stop", "never mind", "nevermind", "forget it", "stop listening"].contains(&said.as_str()) {
        *SETUP.lock().unwrap() = None;
        return Some("Cancelled. Nothing was saved.".into());
    }
    if !named {
        if said.is_empty() || said.split(' ').count() > 6 {
            return Some(note(String::new(), "Give it a short name, like Close All."));
        }
        let name = title(said.trim_start_matches("call it "));
        if let Some(s) = SETUP.lock().unwrap().as_mut() {
            s.name = name;
        }
        return Some(note("Name".into(), "What's the first step?"));
    }
    if ["thats it", "that is it", "done", "im done", "finished", "thats all", "save it", "save the routine"].contains(&said.as_str()) {
        return Some(match finish() {
            Ok(r) => format!("Saved {}. Say {} to run it.", r.name, r.phrases.first().map_or("its name", String::as_str)),
            Err(e) => note(String::new(), &format!("{e}.")),
        });
    }
    if ["remove the last one", "remove the last step", "undo", "undo that", "scrap that", "delete the last one"].contains(&said.as_str()) {
        if let Some(s) = SETUP.lock().unwrap().as_mut() {
            s.steps.pop();
        }
        return Some(note("Removed a step".into(), "Removed. Next?"));
    }
    if count >= MOST_STEPS {
        return Some(note(String::new(), "That's as many steps as one routine can have. Say that's it."));
    }
    let added = match parse_step(heard) {
        Some(s) => resolve(s).await,
        None => Err(anyhow!("I can't do that as a step")),
    };
    Some(match added {
        Ok(step) => {
            let mut n = 0;
            if let Some(s) = SETUP.lock().unwrap().as_mut() {
                s.steps.push(step);
                n = s.steps.len();
            }
            note(format!("Step {n}"), if n == 1 { "Got it. Next, or say that's it." } else { "Got it. Next?" })
        }
        Err(e) => note("Nothing".into(), &format!("{e}. Try something else, or say that's it.")),
    })
}

/// Something that was said: a routine's phrase, or part of setting one up. Returns the reply, and whether it should be
/// shown and not said (running one speaks for itself).
pub async fn heard(text: &str) -> Option<Result<(String, bool)>> {
    if let Some(t) = setup_heard(text).await {
        return Some(Ok((t, false)));
    }
    let s = store().ok().filter(|s| s.on)?;
    let r = matching(&s.list, text)?.clone();
    let (name, ask) = (r.name.clone(), r.ask);
    Some(launch(r, From::Voice).map(|()| (if ask { format!("{name}: press Run on the bot") } else { format!("Running {name}") }, true)))
}

// ------------------------------------------------------------ the app ---

fn new_id() -> String {
    let mut b = [0u8; 6];
    let _ = getrandom::fill(&mut b);
    format!("r_{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>())
}

/// A step from the app or a voice setup, checked.
fn clean(s: &Step) -> Result<Step> {
    let text = |t: &str, most: usize| t.trim().chars().filter(|c| !c.is_control()).take(most).collect::<String>();
    let mut x = Step { r#do: s.r#do.clone(), what: text(&s.what, 200), name: text(&s.name, 80), how: s.how.clone(), n: s.n };
    match x.r#do.as_str() {
        "open" | "close" if !x.what.is_empty() => {}
        "say" if !x.what.is_empty() => {}
        "close_all" | "save_all" | "desktop" => {}
        "power" if ["lock", "screens_off", "restart", "shutdown"].contains(&x.what.as_str()) => {}
        "ha" if x.what.contains('.') && ["on", "off", "toggle"].contains(&x.how.as_str()) => {}
        "button" if !x.what.is_empty() => {}
        "bot" if ["volume", "brightness"].contains(&x.how.as_str()) => x.n = x.n.min(100),
        "wait" => x.n = x.n.clamp(1, 60),
        _ => bail!("a step isn't filled in"),
    }
    Ok(x)
}

/// Add it, or put it where the one with its id is. Each phrase belongs to one routine.
fn put(mut r: Routine) -> Result<Routine> {
    r.name = r.name.trim().chars().filter(|c| !c.is_control()).take(40).collect();
    if r.name.is_empty() {
        bail!("give the routine a name");
    }
    let mut phrases: Vec<String> = vec![];
    for p in r.phrases.iter().map(|p| plain(p)).filter(|p| !p.is_empty() && p.len() <= 60) {
        if !phrases.contains(&p) && phrases.len() < 5 {
            phrases.push(p);
        }
    }
    if phrases.is_empty() {
        bail!("add something to say that runs it");
    }
    for p in &phrases {
        crate::taskgroups::not_said(p)?;
    }
    r.phrases = phrases;
    if r.steps.is_empty() || r.steps.len() > MOST_STEPS {
        bail!("add between 1 and {MOST_STEPS} steps");
    }
    r.steps = r.steps.iter().map(clean).collect::<Result<_>>()?;
    keep(|s| {
        if let Some(o) = s.list.iter().find(|o| o.id != r.id && o.phrases.iter().any(|p| r.phrases.contains(p))) {
            bail!("{} already runs on that phrase", o.name);
        }
        match s.list.iter().position(|o| o.id == r.id) {
            Some(at) => s.list[at] = r.clone(),
            None if s.list.len() < MOST_ROUTINES => s.list.push(r.clone()),
            None => bail!("that's as many routines as can be kept"),
        }
        Ok(())
    })?;
    Ok(r)
}

fn labelled(steps: &[Step]) -> Vec<Value> {
    steps.iter().map(|s| {
        let (t, note) = label(s);
        let mut v = json!(s);
        v["label"] = json!(t);
        v["note"] = json!(note);
        v
    }).collect()
}

pub fn state() -> Result<Value> {
    let s = store()?;
    let setup = live(&mut SETUP.lock().unwrap()).map(|x| {
        json!({"name": x.name, "listening": x.listening, "steps": labelled(&x.steps),
            "log": x.log.iter().map(|l| json!({"asked": l.asked, "said": l.said, "added": l.added})).collect::<Vec<_>>()})
    });
    let list: Vec<Value> = s.list.iter().map(|r| json!({"id": r.id, "name": r.name, "phrases": r.phrases, "steps": labelled(&r.steps), "ask": r.ask, "on": r.on, "power": needs_power(r)})).collect();
    Ok(json!({"on": s.on, "list": list, "setup": setup}))
}

/// Are there any that run? (for Basic's "still on" note)
pub fn in_use() -> bool {
    store().is_ok_and(|s| s.on && s.list.iter().any(|r| r.on))
}

/// What the page's step choosers offer.
pub async fn choices() -> Value {
    let ha = if hub().cfg().home_assistant.url.trim().is_empty() { json!([]) } else { crate::ha::entities().await.unwrap_or_else(|_| json!([])) };
    let ha: Vec<Value> = ha.as_array().into_iter().flatten().filter(|e| !e["id"].as_str().unwrap_or("").contains("sensor.")).cloned().collect();
    apps::warm();
    let apps: Vec<String> = apps::known().map(|k| k.1.iter().map(|a| a.name.clone()).collect()).unwrap_or_default();
    json!({"ha": ha, "apps": apps, "buttons": crate::nfc::buttons().into_iter().map(|(id, label)| json!({"id": id, "label": label})).collect::<Vec<_>>()})
}

/// Have something listen, for the page's Start Listening.
fn listen() -> Result<()> {
    let m = json!({"t": "wake", "listen": true, "now": true});
    if hub().send_to(bots::MAIN, m.clone()) || hub().send_desk(m) {
        return Ok(());
    }
    bail!("connect the bot or the Companion to set one up by voice")
}

/// Everything the app's page can ask for.
pub fn post(v: &Value) -> Result<Value> {
    let id = v["id"].as_str().unwrap_or("");
    let mut saved = None;
    match v["op"].as_str().unwrap_or("") {
        "on" => keep(|s| {
            s.on = v["on"] != false;
            Ok(())
        })?,
        "save" => {
            let mut r: Routine = serde_json::from_value(v["routine"].clone())?;
            if r.id.is_empty() {
                r.id = new_id();
                r.on = true;
            }
            saved = Some(put(r)?.id);
            *SETUP.lock().unwrap() = None;
        }
        "forget" => {
            keep(|s| {
                s.list.retain(|r| r.id != id);
                Ok(())
            })?;
            crate::nfc::give_routine("", id)?;
        }
        "toggle" => keep(|s| {
            s.list.iter_mut().filter(|r| r.id == id).for_each(|r| r.on = v["on"] == true);
            Ok(())
        })?,
        "run" => {
            let s = store()?;
            let r = s.list.iter().find(|r| r.id == id).filter(|_| s.on).ok_or_else(|| anyhow!("switch Routines on first"))?;
            launch(r.clone(), From::App)?;
        }
        "tag" => crate::nfc::give_routine(v["uid"].as_str().unwrap_or(""), id)?,
        // setting up by voice, from the page
        "listen" => {
            if !store()?.on {
                bail!("switch Routines on first");
            }
            listen()?;
            let mut g = SETUP.lock().unwrap();
            match g.as_mut() {
                Some(s) => (s.listening, s.at) = (true, Instant::now()),
                None => {
                    drop(g);
                    begin("", vec![]);
                }
            }
        }
        "stop" => {
            if let Some(s) = SETUP.lock().unwrap().as_mut() {
                s.listening = false;
            }
            hub().send_device_json(json!({"t": "stop_listening"}));
        }
        "finish" => saved = Some(finish()?.id),
        "cancel" => *SETUP.lock().unwrap() = None,
        // change the steps of what's being set up
        "edit" => {
            let steps: Vec<Step> = serde_json::from_value(v["steps"].clone())?;
            if let Some(s) = SETUP.lock().unwrap().as_mut() {
                s.steps = steps.iter().take(MOST_STEPS).map(clean).collect::<Result<_>>()?;
            }
        }
        _ => bail!("unknown request"),
    }
    let mut out = state()?;
    out["saved"] = json!(saved);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(t: &str) -> (String, String, String) {
        parse_step(t).map(|s| (s.r#do, if s.what.is_empty() { s.name } else { s.what }, s.how)).unwrap_or_default()
    }

    #[test]
    fn steps_as_said() {
        let s = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(said("Save everything."), s("save_all", "", ""));
        assert_eq!(said("Close all apps"), s("close_all", "", ""));
        assert_eq!(said("then show the desktop"), s("desktop", "", ""));
        assert_eq!(said("shut down the PC"), s("power", "shutdown", ""));
        assert_eq!(said("Lock the PC"), s("power", "lock", ""));
        assert_eq!(said("Open Spotify"), s("open", "spotify", ""));
        assert_eq!(said("turn off the desk lamp"), s("ha", "desk lamp", "off"));
        assert_eq!(said("run the film scene"), s("ha", "film scene", "on"));
        assert_eq!(said("say good morning"), s("say", "good morning", ""));
        assert_eq!(said("bot volume 20%"), s("bot", "", "volume"));
        assert_eq!(parse_step("wait ten seconds").unwrap().n, 10);
        assert_eq!(said("what's the weather"), s("", "", ""));
    }

    #[test]
    fn switching_off_always_asks() {
        let steps = |t: &str| vec![parse_step(t).unwrap()];
        let old = |ask| Routine { ask, ..Routine::default() };
        assert!(asks(Some(&old(false)), &steps("shut down the PC")) && asks(Some(&old(false)), &steps("restart")) && asks(None, &steps("shut down")));
        assert!(!asks(Some(&old(false)), &steps("lock the PC")) && !asks(None, &steps("open Spotify")) && asks(Some(&old(true)), &steps("open Spotify")));
    }

    #[test]
    fn phrases() {
        let r = |name: &str, on| Routine { name: name.into(), phrases: vec![plain(name)], on, ..Routine::default() };
        let list = [r("Power Down", true), r("Close All", false)];
        for t in ["Power down.", "please power down", "run power down", "do the power down routine"] {
            assert_eq!(matching(&list, t).map(|r| r.name.as_str()), Some("Power Down"), "{t}");
        }
        assert!(matching(&list, "power").is_none() && matching(&list, "close all").is_none() && matching(&list, "don't power down").is_none());
    }
}
