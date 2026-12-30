//! Notification Sounds: which sound is heard for what, on each bot and Companion, and the sounds of your own. Kept beside the
//! settings: the choices and names in `deskbot_sounds.json`, the sounds as WAV files in `deskbot_sounds/`.
//!
//! Each device is told what's chosen (`sounds`). A bot plays its sounds itself: it asks for those of your own it hasn't got
//! (`sounds_need`), and they go in pieces. For a Companion, and what's heard on the PC, the sound is played here.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

use crate::{Config, app::hub, bots, chimes, companions, cue, pcaudio, read_wav, resample, speech};

/// What there's a choice for, in the order of `chimes::slot`.
pub const EVENTS: [&str; chimes::SLOTS] = ["listening", "followup", "sent", "wrong", "hello", "timers", "notices", "knock", "party", "goodbye"];
/// What can be chosen besides your own ("own:" and its id), and what a device calls it. The last three are for celebrations.
const MADE: [(&str, u8); 10] = [
    ("usual", chimes::USUAL),
    ("none", chimes::NONE),
    ("beep", chimes::BEEP),
    ("chime", chimes::CHIME),
    ("bell", chimes::BELL),
    ("marimba", chimes::MARIMBA),
    ("bubble", chimes::BUBBLE),
    ("applause", chimes::CHEERS),
    ("success", chimes::CHEERS + 1),
    ("cheer", chimes::CHEERS + 2),
];
/// The longest there is (ms): for timers and alarms, and for everything else.
pub const LONG: u64 = 6000;
pub const SHORT: u64 = cue::MAX_MS as u64;
/// How much of a file can be chosen from (ms), how many sounds there can be, and how long a name.
const FILE: usize = 30_000;
const MOST: usize = 40;
const NAME: usize = 30;
/// A sound goes to a bot in pieces of this many bytes.
const PIECE: usize = 16 * 1024;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct Own {
    id: String,
    name: String,
    ms: u64,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
struct Saved {
    own: Vec<Own>,
    /// what's chosen for every device, and for one alone (which goes first)
    all: BTreeMap<String, String>,
    each: BTreeMap<String, BTreeMap<String, String>>,
    /// what was chosen before 0.10.0 has been brought over
    moved: bool,
}
impl Saved {
    /// What device `me` plays for this.
    fn choice(&self, me: &str, event: &str) -> String {
        let c = self.each.get(me).and_then(|e| e.get(event)).or_else(|| self.all.get(event));
        match c.map(String::as_str) {
            // (one that's been deleted)
            Some(s) if s.strip_prefix("own:").is_none_or(|id| self.own.iter().any(|o| o.id == id)) => s.to_string(),
            _ => at_first(me, event).into(),
        }
    }
}
/// What it is until it's changed: as it was before there was a choice. (Nothing was heard for a question sent, and a
/// Companion never said hello or goodbye.)
fn at_first(me: &str, event: &str) -> &'static str {
    match event {
        "sent" => "none",
        "hello" | "goodbye" if companions::is(me) => "none",
        _ => "usual",
    }
}

static SAVED: Mutex<Option<crate::files::Kept<Saved>>> = Mutex::new(None);
/// The devices whose program knows about this.
static CAN: Mutex<Option<HashSet<String>>> = Mutex::new(None);
/// Your sounds as they've been read, by id, and the one being tried from the app.
static READ: Mutex<Option<HashMap<String, Arc<Clip>>>> = Mutex::new(None);
static TRIED: Mutex<Option<Arc<Clip>>> = Mutex::new(None);
/// The file or words being made into a sound: its number, and up to `FILE` of it.
static DRAFT: Mutex<Option<(u64, Arc<Vec<i16>>)>> = Mutex::new(None);

/// 16 kHz samples, and their number for the bots.
struct Clip {
    n: u32,
    pcm: Vec<i16>,
}
impl Clip {
    fn new(pcm: Vec<i16>) -> Arc<Clip> {
        // (FNV-1a: the same sound has the same number, so a bot that has it needn't be sent it again)
        let n = pcm.iter().fold(0x811C_9DC5u32, |h, s| (h ^ *s as u16 as u32).wrapping_mul(0x0100_0193));
        Arc::new(Clip { n: (n & 0x7FFF_FFFF).max(1), pcm })
    }
}

fn path() -> PathBuf {
    hub().config_path().with_file_name("deskbot_sounds.json")
}
/// The folder your sounds are in, beside the settings in `dir`.
pub const FOLDER: &str = "deskbot_sounds";
fn file(id: &str) -> PathBuf {
    // (an id is letters and digits; a list from a backup could say anything, and this never leaves the folder)
    let id: String = id.chars().filter(char::is_ascii_alphanumeric).collect();
    hub().config_path().with_file_name(FOLDER).join(format!("{id}.wav"))
}

fn with<R>(f: impl FnOnce(&mut Saved) -> R) -> R {
    let mut g = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    let join = |s: &mut Saved, mine: Saved| {
        for o in mine.own {
            if !s.own.iter().any(|x| x.id == o.id) {
                s.own.push(o);
            }
        }
    };
    crate::files::kept(&mut g, &path(), join, |s| {
        if !s.moved {
            bring_over(s, &hub().cfg());
            s.moved = true;
        }
        f(s)
    })
}

/// The listening and follow-up sounds as they were chosen before 0.10.0.
fn bring_over(s: &mut Saved, cfg: &Config) {
    let v = &cfg.voice;
    let mut take = |kind: &str, id: &str, name: String| {
        let there = || -> Result<Own> {
            let wav = std::fs::read(cue::path(kind))?;
            let (rate, pcm) = read_wav(&wav)?;
            if let Some(d) = file(id).parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(file(id), &wav)?;
            Ok(Own { id: id.into(), name, ms: pcm.len() as u64 * 1000 / rate.max(1) as u64 })
        };
        let o = there().ok()?;
        s.own.retain(|x| x.id != o.id);
        s.own.push(o);
        Some(format!("own:{id}"))
    };
    let said = |t: &str| format!("\u{201c}{}\u{201d}", t.trim().chars().take(NAME - 2).collect::<String>());
    let of_file = take("file", "listening", "My listening sound".into());
    let spoken = if v.listen_text.trim().is_empty() { None } else { take("speech", "spoken", said(&v.listen_text)) };
    let follow = if v.followup_text.trim().is_empty() { None } else { take("followup", "followup", said(&v.followup_text)) };
    let listen = match v.listen_sound.as_str() {
        "chime" | "none" => Some(v.listen_sound.clone()),
        "file" => of_file,
        "speech" => spoken,
        _ => None,
    };
    for (event, sound) in [("listening", listen), ("followup", follow)] {
        if let Some(x) = sound {
            s.all.entry(event.into()).or_insert(x);
        }
    }
}

// ------------------------------------------------------------ the sounds themselves ---

fn own(id: &str) -> Option<Arc<Clip>> {
    let mut g = READ.lock().unwrap_or_else(|e| e.into_inner());
    let g = g.get_or_insert_default();
    if let Some(c) = g.get(id) {
        return Some(c.clone());
    }
    let (rate, pcm) = std::fs::read(file(id)).ok().and_then(|b| read_wav(&b).ok())?;
    let c = Clip::new(resample(&pcm, rate, 16_000));
    g.insert(id.into(), c.clone());
    Some(c)
}
/// What a device is told about a choice: what it is, the number of the sound if it's your own, and how long it is (ms).
fn told(sound: &str, slot: usize) -> (u8, u32, u32) {
    if let Some(id) = sound.strip_prefix("own:") {
        return own(id).map_or((chimes::USUAL, 0, 0), |c| (chimes::OWN, c.n, c.pcm.len() as u32 / 16));
    }
    let how = MADE.iter().find(|m| m.0 == sound).map_or(chimes::USUAL, |m| m.1);
    let ms = if how >= chimes::CHEERS { cheer(sound).map_or(0, |c| (c.1.len() as u64 * 1000 / c.0.max(1) as u64) as u32) } else { chimes::ms(how, slot) as u32 };
    (how, 0, ms)
}
fn cheer(sound: &str) -> Option<crate::cheer::Clip> {
    Some(crate::cheer::clip(match sound {
        "applause" => "applause",
        "success" => "chime",
        "cheer" => "cheer",
        _ => return None,
    }))
}
/// The sound `sound` for this event, to play on the PC or in the app: its rate and samples. None: the usual one.
fn pcm(sound: &str, slot: usize) -> Option<(u32, Vec<i16>)> {
    if let Some(c) = cheer(sound) {
        return Some((*c).clone());
    }
    if let Some(id) = sound.strip_prefix("own:") {
        return own(id).map(|c| (16_000, c.pcm.clone()));
    }
    match MADE.iter().find(|m| m.0 == sound)?.1 {
        chimes::USUAL => None,
        how => {
            let mut v = vec![0; chimes::samples(how, slot)];
            chimes::sound(how, slot, &mut v);
            Some((16_000, v))
        }
    }
}
/// The one it always was.
fn usual(slot: usize) -> (u32, Vec<i16>) {
    let c = [1, 1, 2, 3, 4, 7, 7, 11, 9, 6][slot];
    match c {
        9 => (*crate::cheer::clip("applause")).clone(),
        c => (16_000, speech::usual_cue(c)),
    }
}

/// What's played on the PC when device `me` plays cue `c`. None: the usual sound. Some, and empty: nothing.
pub fn on_pc(me: &str, c: u64) -> Option<(u32, Vec<i16>)> {
    let slot = chimes::slot(u8::try_from(c).ok()?)?;
    let sound = with(|s| match (slot, s.choice(me, EVENTS[slot])) {
        // (follow-ups have the sound for listening, until they have one of their own)
        (chimes::FOLLOW, x) if x == "usual" => s.choice(me, EVENTS[chimes::LISTEN]),
        (_, x) => x,
    });
    pcm(&sound, slot)
}

// ------------------------------------------------------------ telling the devices ---

fn message(me: &str) -> Value {
    let l: Vec<(u8, u32, u32)> = with(|s| EVENTS.map(|e| s.choice(me, e))).iter().enumerate().map(|(n, c)| told(c, n)).collect();
    json!({"t": "sounds", "how": l.iter().map(|x| x.0).collect::<Vec<_>>(), "id": l.iter().map(|x| x.1).collect::<Vec<_>>(), "ms": l.iter().map(|x| x.2).collect::<Vec<_>>()})
}
/// The same for a bot that hasn't got its new firmware: the listening and follow-up sounds, as it knew them (each clip in
/// a frame of its own type, 4 and 5).
fn as_before(me: &str, phrase: &str) -> Vec<Message> {
    let (listen, follow) = with(|s| (s.choice(me, EVENTS[chimes::LISTEN]), s.choice(me, EVENTS[chimes::FOLLOW])));
    let bytes = |sound: &str, slot: usize| -> Vec<u8> { pcm(sound, slot).map(|(rate, v)| resample(&v, rate, 16_000)).unwrap_or_default().iter().flat_map(|s| s.to_le_bytes()).collect() };
    let mode = match listen.as_str() {
        "usual" | "beep" => "beep",
        "chime" | "none" => listen.as_str(),
        _ => "custom",
    };
    let mut v = vec![Message::text(json!({"t": "cue", "sound": mode, "phrase": phrase}).to_string())];
    if mode == "custom" {
        v.push(crate::app::bin_msg(4, bytes(&listen, chimes::LISTEN)));
    }
    v.push(crate::app::bin_msg(5, bytes(&follow, chimes::FOLLOW)));
    v
}
fn can(me: &str) -> bool {
    CAN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().contains(me)
}
fn way(me: &str) -> Option<mpsc::UnboundedSender<Message>> {
    if companions::is(me) { hub().desk_way(me) } else { hub().way_to(me) }
}
fn tell(me: &str, out: &mpsc::UnboundedSender<Message>) {
    let cfg = bots::cfg_for(me, hub().cfg()); // (it may have a wake word of its own)
    let l = if can(me) {
        vec![Message::text(json!({"t": "cue", "phrase": cfg.voice.wake_phrase}).to_string()), Message::text(message(me).to_string())]
    } else {
        as_before(me, &cfg.voice.wake_phrase)
    };
    for m in l {
        let _ = out.send(m);
    }
}
/// A device has connected; `new`: its program knows about this.
pub fn arrived(me: &str, new: bool, out: &mpsc::UnboundedSender<Message>) {
    {
        let mut g = CAN.lock().unwrap_or_else(|e| e.into_inner());
        let g = g.get_or_insert_default();
        if new { g.insert(me.into()) } else { g.remove(me) };
    }
    tell(me, out);
}
/// The wake word or a choice has changed.
pub fn tell_all() {
    for me in bots::ids().into_iter().chain(hub().desk_ids()) {
        tell_one(&me);
    }
}
pub fn tell_one(me: &str) {
    if let Some(out) = way(me) {
        tell(me, &out);
    }
}
/// A bot hasn't got these of your sounds. It only gets what's chosen for it, or is being tried.
pub fn needed(me: &str, ids: &Value, out: &mpsc::UnboundedSender<Message>) {
    let want: Vec<u32> = ids.as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|n| u32::try_from(n).ok()).take(chimes::SLOTS).collect();
    let chosen = with(|s| EVENTS.map(|e| s.choice(me, e)));
    let mut l: Vec<Arc<Clip>> = chosen.iter().filter_map(|c| own(c.strip_prefix("own:")?)).collect();
    l.extend(TRIED.lock().unwrap_or_else(|e| e.into_inner()).clone());
    for n in want {
        if let Some(c) = l.iter().find(|c| c.n == n) {
            pieces(c).into_iter().for_each(|m| drop(out.send(m)));
        }
    }
}
/// Its number, how many bytes it is, where this piece goes, and the piece.
fn pieces(c: &Clip) -> Vec<Message> {
    let bytes: Vec<u8> = c.pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
    let head = |at: usize| [c.n, bytes.len() as u32, at as u32].map(u32::to_le_bytes).concat();
    bytes.chunks(PIECE).enumerate().map(|(i, p)| crate::app::bin_msg(9, [head(i * PIECE), p.to_vec()].concat())).collect()
}

/// The PC is about to sleep: goodbye, on the devices that have had a sound chosen for it. (Until then they only say it when
/// they're switched off, as they always have.)
#[cfg_attr(not(windows), allow(dead_code))]
fn goodbye() -> bool {
    if crate::meeting::hushed() {
        return false;
    }
    let l: Vec<String> = bots::ids().into_iter().chain(hub().desk_ids()).filter(|d| can(d) && !crate::quiet::holds(d, "sounds")).collect();
    let l: Vec<String> = with(|s| l.into_iter().filter(|d| s.all.contains_key("goodbye") || s.each.get(d).is_some_and(|e| e.contains_key("goodbye"))).filter(|d| s.choice(d, "goodbye") != "none").collect());
    l.iter().filter_map(|d| way(d)).fold(false, |sent, out| out.send(Message::text(json!({"t": "beep", "kind": "bye"}).to_string())).is_ok() | sent)
}
#[cfg(not(windows))]
pub fn watch_sleep() {}
/// Windows says when the PC is about to sleep, and waits a moment for whoever it has told.
#[cfg(windows)]
pub fn watch_sleep() {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Power::{DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, PowerRegisterSuspendResumeNotification};
    use windows::Win32::UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMSUSPEND};
    unsafe extern "system" fn told(_: *const core::ffi::c_void, what: u32, _: *const core::ffi::c_void) -> u32 {
        // (nothing may unwind into Windows)
        let _ = std::panic::catch_unwind(|| {
            if what == PBT_APMSUSPEND && goodbye() {
                // time for it to get there
                std::thread::sleep(std::time::Duration::from_millis(700));
            }
        });
        0
    }
    // (Windows keeps hold of this for as long as the program runs)
    let p = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(told), Context: std::ptr::null_mut() }));
    let mut handle = std::ptr::null_mut();
    let r = unsafe { PowerRegisterSuspendResumeNotification(DEVICE_NOTIFY_CALLBACK, HANDLE(p as *mut _ as *mut _), &mut handle) };
    if r.0 != 0 {
        tracing::warn!("can't tell when the PC goes to sleep (error {})", r.0);
    }
}

// ------------------------------------------------------------ the app ---

/// The devices there's a choice for: id, name, what it is, and whether it's here.
fn devices(cfg: &Config) -> Vec<(String, String, String, bool)> {
    let here = hub().desk_ids();
    let l = bots::all().into_iter().filter(|b| !b.blocked).map(|b| {
        let room = if b.room.is_empty() { "Bot".into() } else { format!("{} bot", b.room) };
        (b.id.clone(), bots::name_of(&b.id, cfg), room, hub().board(&b.id).is_some())
    });
    l.chain(companions::on(cfg).into_iter().map(|id| (id.clone(), companions::name(&id, cfg), "Companion".into(), here.contains(&id)))).collect()
}

/// For the app's page. It's how it always was if nothing's been chosen.
pub fn state(cfg: &Config) -> Value {
    let looks = companions::state(cfg);
    let l: Vec<Value> = devices(cfg)
        .into_iter()
        .map(|(id, name, what, here)| {
            let desk = companions::is(&id);
            let set = if desk { hub().desk_settings_of(&id) } else { hub().board(&id).map_or(Value::Null, |b| b["settings"].clone()) };
            let eye = if desk { looks["list"].as_array().into_iter().flatten().find(|c| c["id"] == id.as_str()).map_or(Value::Null, |c| c["eye"].clone()) } else { set["eye"].clone() };
            let picks: BTreeMap<&str, String> = with(|s| EVENTS.map(|e| (e, s.choice(&id, e)))).into_iter().collect();
            json!({"id": id, "name": name, "what": what, "bot": !desk, "here": here, "old": here && !can(&id), "off": set["cues"] == false, "eye": eye, "colour": bots::get(&id).map(|b| b.colour), "picks": picks})
        })
        .collect();
    json!({"devices": l, "own": with(|s| json!(s.own)), "short": SHORT, "long": LONG})
}

/// Too long for this, or only for celebrations: an error that says so.
fn fits(s: &Saved, event: &str, sound: &str) -> Result<()> {
    if let Some(id) = sound.strip_prefix("own:") {
        let o = s.own.iter().find(|o| o.id == id).context("that sound isn't here any more")?;
        if o.ms > SHORT && event != "timers" {
            bail!("{} is over {} s, so it can only be used for Timers and Alarms", o.name, SHORT as f32 / 1000.0);
        }
        return Ok(());
    }
    let how = MADE.iter().find(|m| m.0 == sound).context("there's no such sound")?.1;
    if how >= chimes::CHEERS && event != "party" {
        bail!("that sound is for celebrations");
    }
    Ok(())
}
/// (small enough for the page's numbers)
fn random() -> u64 {
    let mut b = [0u8; 4];
    getrandom::fill(&mut b).expect("no random numbers");
    u32::from_le_bytes(b) as u64
}
fn slot_of(v: &Value) -> Result<usize> {
    EVENTS.iter().position(|e| v["event"] == *e).context("there's no such thing to choose a sound for")
}
fn clean_name(v: &Value) -> Result<String> {
    let n = bots::clean(v, NAME);
    if n.is_empty() {
        bail!("give it a name");
    }
    Ok(n)
}
fn free(s: &Saved, name: &str, but: &str) -> Result<()> {
    if s.own.iter().any(|o| o.id != but && o.name.to_lowercase() == name.to_lowercase()) {
        bail!("there's already a sound called {name}");
    }
    Ok(())
}

/// A file or some words, to choose a part of: what the app needs to show it.
fn draft(pcm: &[i16], rate: u32, name: &str) -> Result<Value> {
    let mut v = resample(pcm, rate, 16_000);
    v.truncate(FILE * 16);
    let ends = cue::ends(&v);
    if ends.len() < 800 {
        bail!("that sound is silent, or too short to hear");
    }
    const BARS: usize = 120;
    let part = v.len().div_ceil(BARS).max(1);
    let loud: Vec<i32> = v.chunks(part).map(|c| c.iter().map(|s| (*s as i32).abs()).max().unwrap_or(0)).collect();
    let most = loud.iter().copied().max().unwrap_or(1).max(1);
    let (from, to) = (ends.start as u64 / 16, (ends.end as u64 / 16).min(ends.start as u64 / 16 + LONG));
    let ms = v.len() as u64 / 16;
    let n = random();
    *DRAFT.lock().unwrap_or_else(|e| e.into_inner()) = Some((n, Arc::new(v)));
    Ok(json!({"draft": n, "ms": ms, "from": from, "to": to, "bars": loud.iter().map(|l| l * 100 / most).collect::<Vec<_>>(), "name": name}))
}
/// A sound file from the app.
pub fn open_file(bytes: Vec<u8>, name: &str) -> Result<Value> {
    let (rate, pcm) = cue::decode(bytes, name, FILE / 1000)?;
    let stem = std::path::Path::new(name).file_stem().map(|s| s.to_string_lossy().replace(['_', '-'], " ")).unwrap_or_default();
    let mut c = stem.trim().chars();
    let name: String = c.next().into_iter().flat_map(char::to_uppercase).chain(c).take(NAME).collect();
    draft(&pcm, rate, name.trim())
}
/// Words, in one of the voices on this PC ("": the usual one).
async fn open_words(v: &Value) -> Result<Value> {
    let text = v["text"].as_str().unwrap_or("").trim().to_string();
    if text.is_empty() || text.chars().count() > 80 {
        bail!("use a few words (up to 80 letters), like \"Anything else?\"");
    }
    let cfg = hub().cfg();
    if cfg.voice.tts.is_empty() {
        bail!("there is no speech program (tts) set up yet: run the setup wizard on Settings and updates");
    }
    // (only a voice that's here: this ends up on a command line)
    let voice = match v["voice"].as_str().unwrap_or("") {
        "" => None,
        f => Some(crate::voices::installed().iter().find(|x| x["file"] == f).and_then(|x| x["path"].as_str().map(String::from)).context("that voice isn't on this PC")?),
    };
    let pcm = speech::synthesize_with(&cfg.voice, &text, voice.as_deref()).await?;
    draft(&pcm, 16_000, &format!("\u{201c}{}\u{201d}", text.chars().take(NAME - 2).collect::<String>()))
}
/// The part that was chosen of what's being made.
fn cut(v: &Value) -> Result<Vec<i16>> {
    let d = DRAFT.lock().unwrap_or_else(|e| e.into_inner()).clone().filter(|d| v["draft"] == d.0).context("that sound isn't here any more: open it again")?.1;
    let at = |k: &str| (v[k].as_u64().unwrap_or(0).min(FILE as u64) as usize * 16).min(d.len());
    let (from, to) = (at("from"), at("to"));
    // (a little over is rounding)
    if to <= from || to - from < 800 {
        bail!("keep a little more of it");
    }
    if (to - from) as u64 / 16 > LONG + 20 {
        bail!("keep up to {} s of it", LONG / 1000);
    }
    Ok(cue::part(&d[from..to], v["even"] != false))
}

/// The sound of a saved choice, or of the one being made, as a WAV file for the app to play.
pub fn hear(q: &HashMap<String, String>) -> Result<Vec<u8>> {
    let get = |k: &str| q.get(k).map_or("", String::as_str);
    if q.contains_key("draft") {
        let n = |k: &str| json!(get(k).parse::<u64>().unwrap_or(0));
        return Ok(cue::wav(&cut(&json!({"draft": n("draft"), "from": n("from"), "to": n("to"), "even": get("even") != "0"}))?, 16_000));
    }
    let slot = slot_of(&json!({"event": get("event")})).unwrap_or(chimes::LISTEN);
    let (rate, v) = pcm(get("sound"), slot).unwrap_or_else(|| usual(slot));
    Ok(cue::wav(&v, rate))
}

/// Play this on device `me`: on a Companion that's through the PC's speakers.
fn play_on(me: &str, how: u8, clip: Option<Arc<Clip>>, slot: usize, pcm: impl FnOnce() -> (u32, Vec<i16>)) -> Result<()> {
    let cfg = hub().cfg();
    let out = way(me).with_context(|| format!("{} isn't connected", bots::name_of(me, &cfg)))?;
    if companions::is(me) {
        pcaudio::play_over(&pcm(), &cfg.voice.pc_device, cfg.voice.pc_volume);
        return Ok(());
    }
    if !can(me) {
        bail!("{} needs its new firmware first: update it, then try again", bots::name_of(me, &cfg));
    }
    let id = clip.as_ref().map_or(0, |c| c.n);
    if clip.is_some() {
        *TRIED.lock().unwrap_or_else(|e| e.into_inner()) = clip;
    }
    let _ = out.send(Message::text(json!({"t": "sound_play", "how": how, "id": id, "slot": slot}).to_string()));
    Ok(())
}

/// A change from the app.
pub async fn act(v: &Value) -> Result<Value> {
    let cfg = hub().cfg();
    let device = v["device"].as_str().unwrap_or("");
    let known = || if devices(&cfg).iter().any(|d| d.0 == device) { Ok(()) } else { bail!("that device isn't here any more") };
    match v["op"].as_str().unwrap_or("") {
        "pick" => {
            let (event, sound) = (EVENTS[slot_of(v)?], v["sound"].as_str().unwrap_or(""));
            if device != "all" {
                known()?;
            }
            with(|s| {
                fits(s, event, sound)?;
                if device == "all" {
                    s.each.values_mut().for_each(|e| drop(e.remove(event)));
                    s.all.insert(event.into(), sound.into());
                } else {
                    s.each.entry(device.into()).or_default().insert(event.into(), sound.into());
                }
                s.each.retain(|_, e| !e.is_empty());
                anyhow::Ok(())
            })?;
        }
        // what's chosen for this, on the device itself
        "play" => {
            known()?;
            let slot = slot_of(v)?;
            let sound = with(|s| s.choice(device, EVENTS[slot]));
            let clip = sound.strip_prefix("own:").and_then(own);
            play_on(device, told(&sound, slot).0, clip, slot, || pcm(&sound, slot).unwrap_or_else(|| usual(slot)))?;
            return Ok(json!({"ok": true}));
        }
        "words" => return open_words(v).await,
        // the one being made, on a device
        "try" => {
            known()?;
            let c = Clip::new(cut(v)?);
            play_on(device, chimes::OWN, Some(c.clone()), chimes::LISTEN, || (16_000, c.pcm.clone()))?;
            return Ok(json!({"ok": true}));
        }
        "save" => {
            let (name, part) = (clean_name(&v["name"])?, cut(v)?);
            with(|s| {
                if s.own.len() >= MOST {
                    bail!("that's {MOST} sounds already: delete one first");
                }
                free(s, &name, "")
            })?;
            let id = format!("{:08x}", random());
            if let Some(d) = file(&id).parent() {
                std::fs::create_dir_all(d).context("making the folder for your sounds")?;
            }
            crate::files::write_bytes(&file(&id), &cue::wav(&part, 16_000)).context("saving the sound")?;
            with(|s| s.own.push(Own { id: id.clone(), name, ms: part.len() as u64 / 16 }));
            *DRAFT.lock().unwrap_or_else(|e| e.into_inner()) = None;
            crate::history::note("Settings saved: Sound", true);
            hub().event(json!({"k": "state"}));
            return Ok(json!({"ok": true, "id": id}));
        }
        "rename" => {
            let name = clean_name(&v["name"])?;
            with(|s| {
                let id = v["id"].as_str().unwrap_or("");
                free(s, &name, id)?;
                s.own.iter_mut().find(|o| o.id == id).context("that sound isn't here any more")?.name = name;
                anyhow::Ok(())
            })?;
        }
        "delete" => {
            let id = v["id"].as_str().unwrap_or("").to_string();
            let sound = format!("own:{id}");
            with(|s| {
                let n = s.own.iter().position(|o| o.id == id).context("that sound isn't here any more")?;
                s.own.remove(n);
                s.all.retain(|_, x| *x != sound);
                s.each.values_mut().for_each(|e| e.retain(|_, x| *x != sound));
                s.each.retain(|_, e| !e.is_empty());
                anyhow::Ok(())
            })?;
            let _ = std::fs::remove_file(file(&id));
            READ.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().remove(&id);
        }
        // what was being made isn't wanted after all
        "drop" => {
            *DRAFT.lock().unwrap_or_else(|e| e.into_inner()) = None;
            return Ok(json!({"ok": true}));
        }
        _ => bail!("unknown change"),
    }
    tell_all();
    crate::history::note("Settings saved: Sound", true);
    hub().event(json!({"k": "state"}));
    Ok(json!({"ok": true}))
}

/// A new profile starts with a copy of these.
pub fn copy_to(dir: &std::path::Path) -> std::io::Result<()> {
    with(|_| ());
    let own = with(|s| s.own.clone());
    if path().exists() {
        std::fs::copy(path(), dir.join("deskbot_sounds.json"))?;
    }
    if !own.is_empty() {
        std::fs::create_dir_all(dir.join(FOLDER))?;
    }
    for o in own.iter().filter(|o| file(&o.id).exists()) {
        std::fs::copy(file(&o.id), dir.join(FOLDER).join(format!("{}.wav", o.id)))?;
    }
    Ok(())
}

/// The celebration's own sound, unless another is chosen for all of them on this device. (One without a sound stays so.)
pub fn for_party(me: &str, sound: &str) -> crate::cheer::Clip {
    let other = if sound == "none" { None } else { on_pc(me, 9) };
    other.map_or_else(|| crate::cheer::clip(sound), Arc::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn saved() -> Saved {
        Saved { own: vec![Own { id: "a1".into(), name: "Bell".into(), ms: 5200 }, Own { id: "b2".into(), name: "Whistle".into(), ms: 1400 }], ..Default::default() }
    }
    #[test]
    fn whose_choice() {
        let mut s = saved();
        assert_eq!(s.choice("bot", "timers"), "usual");
        assert_eq!((s.choice("bot", "sent"), s.choice("bot", "hello"), s.choice("desk2", "hello")), ("none".into(), "usual".into(), "none".into()));
        s.all.insert("timers".into(), "own:a1".into());
        s.each.entry("bot".into()).or_default().insert("timers".into(), "chime".into());
        assert_eq!((s.choice("bot", "timers"), s.choice("desk", "timers")), ("chime".into(), "own:a1".into()));
        s.own.remove(0);
        assert_eq!(s.choice("desk", "timers"), "usual", "one that's been deleted");
    }
    #[test]
    fn what_fits() {
        let s = saved();
        assert!(fits(&s, "timers", "own:a1").is_ok() && fits(&s, "hello", "own:a1").is_err() && fits(&s, "hello", "own:b2").is_ok());
        assert!(fits(&s, "party", "applause").is_ok() && fits(&s, "timers", "applause").is_err());
        assert!(fits(&s, "timers", "own:zz").is_err() && fits(&s, "timers", "../x").is_err());
    }
    #[test]
    fn in_pieces() {
        let c = Clip::new((0..20_000).map(|n| n as i16).collect());
        let l: Vec<Vec<u8>> = pieces(&c).into_iter().map(|m| m.into_data().to_vec()).collect();
        assert_eq!(l.len(), 3);
        // (a bot that has just been set up may still get the older form, without the byte that says what it is)
        let skip = l[0].len() - 12 - PIECE;
        let whole: Vec<u8> = l.iter().flat_map(|p| p[skip + 12..].to_vec()).collect();
        assert_eq!(whole, c.pcm.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>());
        for (i, p) in l.iter().enumerate() {
            let n = |k: usize| u32::from_le_bytes(p[skip + k..skip + k + 4].try_into().unwrap());
            assert_eq!((n(0), n(4), n(8)), (c.n, 40_000, (i * PIECE) as u32));
        }
    }
    #[test]
    fn the_same_numbers_everywhere() {
        // each event's cue comes back to it, and nothing else has a choice
        for (c, e) in [(1, "listening"), (8, "followup"), (2, "sent"), (3, "wrong"), (4, "hello"), (7, "timers"), (200, "notices"), (11, "knock"), (12, "knock"), (9, "party"), (6, "goodbye")] {
            assert_eq!(chimes::slot(c).map(|n| EVENTS[n]), Some(e));
        }
        assert!((13..200).chain([0, 5, 10, 201, 202, 203]).all(|c| chimes::slot(c).is_none()));
    }
    /// Loud enough to hear, never cut off, silent at both ends, and in tune. SOUNDS=dir saves them.
    #[test]
    fn made_sounds() {
        for (name, how) in MADE.iter().filter(|m| (chimes::MADE..chimes::CHEERS).contains(&m.1)) {
            for slot in [chimes::LISTEN, chimes::TIMERS] {
                let mut v = vec![0i16; chimes::samples(*how, slot)];
                chimes::sound(*how, slot, &mut v);
                let peak = v.iter().map(|s| (*s as i32).abs()).max().unwrap();
                assert!((5000..20_000).contains(&peak), "{name}: {peak}");
                assert!(v[0].abs() < 300 && v[v.len() - 1].abs() < 300, "{name}: clicks");
                assert!(chimes::ms(*how, slot) as u64 <= if slot == chimes::TIMERS { LONG } else { SHORT });
                if let Ok(d) = std::env::var("SOUNDS") {
                    std::fs::write(format!("{d}/{name}-{slot}.wav"), cue::wav(&v, 16_000)).unwrap();
                }
            }
        }
        // the beep, counted: up through nothing 1175 times a second
        let mut v = vec![0i16; chimes::samples(chimes::BEEP, 0)];
        chimes::sound(chimes::BEEP, 0, &mut v);
        let ups = v.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        assert!((127..=130).contains(&ups), "{ups}");
    }
}
