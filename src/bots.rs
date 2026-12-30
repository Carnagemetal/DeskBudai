//! Several bots on one profile, for different rooms. Each has its own key (link token), so the key a bot connects with says
//! which one it is; a name it sends is never trusted. What each may do is checked here, not on the bot. Kept in
//! deskbot_bots.json, encrypted. The first bot ("main") goes on using the token in the settings.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use chrono::Timelike;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::{info, warn};

use crate::app::hub;
use crate::boards::Kind;
use crate::voicecmd::Cmd;
use crate::{Action, Config, companions};

pub const MAIN: &str = "main";
/// The Windows Companion, where something says which of them it's for.
pub const DESK: &str = "desk";
const MOST: usize = 8;
const COLOURS: [&str; 6] = ["p", "g", "o", "r", "b", "y"];
/// What can have a usual place for new ones.
const KINDS: [&str; 4] = ["list", "note", "remind", "alarm"];
/// How long a bot has to have been back before the next one is updated.
const SETTLED: Duration = Duration::from_secs(60);
const MISSING: Duration = Duration::from_secs(600);
/// Away this long, the Companion shows that it's offline (a blip on the Wi-Fi is over sooner). After a restart it's given longer.
const GONE: Duration = Duration::from_secs(15);
const RESTARTS: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Bot {
    pub id: String,
    pub room: String,
    /// what it calls itself; empty: the name in the settings (always so for the first one)
    pub name: String,
    pub colour: String,
    /// the AI that answers on it ("" the one chosen for all: always so for the first one), or that goes first
    pub ai: String,
    /// others that answer too, each question ("" as above)
    pub also: Vec<String>,
    /// which board it is (boards.rs): as chosen when it was added, then what it last said itself. Empty: the usual one
    board: String,
    /// parts that weren't found when it started, and whether you say it has them
    says: HashMap<String, bool>,
    /// its own link token (empty for the first bot, whose token is in the settings), and the one before while it changes over
    token: String,
    before: String,
    /// its key doesn't work any more
    pub blocked: bool,
    /// may press buttons that change the PC, answer Allow or Deny, and show private things
    pub pc: bool,
    pub permit: bool,
    pub private: bool,
    /// shows what's playing; rings for timers and alarms set for another room
    pub playing: bool,
    pub ring: bool,
    /// say so when it goes missing
    pub missing: bool,
    /// last seen (unix time), and the firmware it had then
    pub seen: i64,
    pub version: String,
    /// its chip's own address, which no other has
    uid: String,
    /// its own idle screen, once one has been chosen (until then the one they share)
    idle: Option<IdleScreen>,
    /// when its connection dropped, in the last week
    drops: Vec<i64>,
    /// when it was added (0: before that was kept)
    added: i64,
    /// its own wake word, voice and group
    pub own: crate::own::Own,
}
impl Default for Bot {
    fn default() -> Self {
        Bot {
            id: String::new(),
            room: String::new(),
            name: String::new(),
            colour: "p".into(),
            ai: String::new(),
            also: vec![],
            board: String::new(),
            says: HashMap::new(),
            token: String::new(),
            before: String::new(),
            blocked: false,
            pc: true,
            permit: false,
            private: true,
            playing: true,
            ring: false,
            missing: true,
            seen: 0,
            version: String::new(), uid: String::new(), idle: None,
            drops: vec![],
            added: 0,
            own: Default::default(),
        }
    }
}
impl Bot {
    fn main() -> Bot {
        Bot { id: MAIN.into(), room: "Desk".into(), permit: true, missing: false, ..Bot::default() }
    }
    /// Its room, for a sentence: "the Kitchen bot".
    fn said(&self) -> String {
        format!("the {} bot", self.room)
    }
}

/// What a bot goes back to when nobody has touched it for a while: "face", a page as in the page order, or "turns" for each
/// page in turn. `after` is in seconds (0: it stays where it was left).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct IdleScreen {
    page: String,
    after: u32,
}
impl Default for IdleScreen {
    fn default() -> Self {
        IdleScreen { page: "face".into(), after: 60 }
    }
}
/// The same button page after the pages have changed: the one with its title, or if it was only renamed the one in its place.
fn same_page(page: &str, old: &[&str], new: &[&str]) -> String {
    let Some(i) = page.strip_prefix('p').and_then(|n| n.parse::<usize>().ok()) else { return page.into() };
    let Some(title) = old.get(i) else { return "face".into() };
    let at = if new.get(i) == Some(title) { Some(i) } else { new.iter().position(|t| t == title) };
    match at.or((old.len() == new.len() && !old.contains(&new[i])).then_some(i)) {
        Some(n) => format!("p{n}"),
        None => "face".into(),
    }
}
fn titles<'a>(cfg: &'a Config, id: Option<&str>) -> Vec<&'a str> {
    id.and_then(|id| cfg.own_pages(id)).unwrap_or(&cfg.pages).iter().map(|p| p.title.as_str()).collect()
}
/// The pages have changed: the idle screens stay with theirs. `was` and `cfg` are the settings before and now, for every bot.
pub fn pages_moved(was: &Config, cfg: &Config) {
    let move_to = |i: &mut IdleScreen, id: Option<&str>| i.page = same_page(&i.page, &titles(was, id), &titles(cfg, id));
    let (mut old, mut new) = (read(|s| s.clone()), read(|s| s.clone()));
    move_to(&mut new.idle, None);
    for b in new.bots.iter_mut() {
        if let Some(i) = &mut b.idle {
            move_to(i, Some(&b.id));
        }
    }
    let l = |s: &mut Store| (s.idle.clone(), s.bots.iter().map(|b| b.idle.clone()).collect::<Vec<_>>());
    if l(&mut old) == l(&mut new) {
        return;
    }
    let r = change(|s| {
        s.idle = new.idle.clone();
        for b in s.bots.iter_mut() {
            b.idle = new.bots.iter().find(|x| x.id == b.id).and_then(|x| x.idle.clone());
        }
        Ok(())
    });
    if let Err(e) = r {
        warn!("the idle screens couldn't be saved: {e:#}");
    }
}
/// What this bot's idle screen is: its own, or the one they share.
fn idle_of(b: &Bot, each: bool, shared: &IdleScreen, cfg: &Config) -> IdleScreen {
    if let Some(i) = b.idle.as_ref().filter(|_| each) {
        return i.clone();
    }
    IdleScreen { page: same_page_in(&shared.page, &titles(cfg, None), &titles(cfg, Some(&b.id))), after: shared.after }
}
/// A page the bots share, among one bot's own: the one with the same title.
fn same_page_in(page: &str, shared: &[&str], own: &[&str]) -> String {
    let Some(i) = page.strip_prefix('p').and_then(|n| n.parse::<usize>().ok()) else { return page.into() };
    shared.get(i).and_then(|t| own.iter().position(|o| o == t)).map_or("face".into(), |n| format!("p{n}"))
}
/// The idle screen as this bot is told it. With one bot there's none: it stays on the page it was left on.
pub fn idle_message(id: &str, cfg: &Config) -> Value {
    let i = live(id).filter(|_| several()).map(|b| read(|s| idle_of(&b, s.idle_each, &s.idle, cfg)));
    let i = i.unwrap_or(IdleScreen { after: 0, ..IdleScreen::default() });
    json!({"t": "idle_page", "page": i.page, "after": i.after})
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Store {
    bots: Vec<Bot>,
    /// update bots by themselves, and not between these times (minutes after midnight)
    auto: bool,
    quiet: Option<(u32, u32)>,
    /// where new lists, notes, reminders and alarms go; nothing: every bot
    usual: HashMap<String, Vec<String>>,
    /// who answers when several hear you: the one that heard it best (empty), or this bot whenever it hears you
    answers: String,
    /// the Companion answers first while you're at the PC
    desk_first: bool,
    /// each bot answers to "Hey" and its own name too
    names: bool,
    /// which bot each kind of alert goes to
    alerts: Alerts,
    /// the idle screen all bots have, unless each has its own
    idle: IdleScreen,
    idle_each: bool,
}

/// The kinds of alert: reminders and events, alarms and timers, a task that's finished, a list's or note's deadline.
pub const ALERTS: [&str; 4] = ["remind", "alarm", "task", "deadline"];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Alerts {
    /// the Default Bot ("": every bot)
    main: String,
    /// kinds sent somewhere else than the Default Bot (an empty list: every bot)
    kinds: HashMap<String, Vec<String>>,
    /// the kinds in `follows` go to the bot used last, if that was within `quiet` minutes (0: however long ago)
    follow: bool,
    follows: Vec<String>,
    quiet: u32,
}
impl Default for Alerts {
    fn default() -> Self {
        Alerts { main: String::new(), kinds: HashMap::new(), follow: false, follows: ALERTS.map(String::from).to_vec(), quiet: 120 }
    }
}

/// The bot you last spoke to, touched or tapped.
static LAST: Mutex<Option<(String, Instant)>> = Mutex::new(None);
pub fn used(id: &str) {
    *LAST.lock().unwrap() = Some((id.to_string(), Instant::now()));
}

/// Where an alert of this kind goes; none named: every bot. One given rooms of its own (`own`) stays with those.
pub fn dest(kind: &str, own: &[String]) -> Vec<String> {
    if !own.is_empty() || !several() {
        return own.to_vec();
    }
    let last = LAST.lock().unwrap().clone().filter(|(id, _)| hub_here(id) && live(id).is_some_and(|b| b.private)).map(|(id, t)| (id, t.elapsed()));
    let known = ids();
    read(|s| route(&s.alerts, &s.usual, kind, last, &known))
}
fn route(a: &Alerts, usual: &HashMap<String, Vec<String>>, kind: &str, last: Option<(String, Duration)>, known: &[String]) -> Vec<String> {
    if a.follow && a.follows.iter().any(|k| k == kind) {
        if let Some((id, _)) = last.filter(|(_, ago)| a.quiet == 0 || ago.as_secs() < a.quiet as u64 * 60) {
            return vec![id];
        }
    }
    // (before there was an Alerts page, Where New Ones Go had reminders and alarms)
    let mut l = a.kinds.get(kind).or_else(|| usual.get(kind).filter(|l| !l.is_empty())).cloned().unwrap_or_else(|| vec![a.main.clone()]);
    l.retain(|i| i == DESK || known.contains(i));
    l
}
impl Default for Store {
    fn default() -> Self {
        Store { bots: vec![Bot::main()], auto: true, quiet: Some((22 * 60, 7 * 60)), usual: HashMap::new(), answers: String::new(), desk_first: true, names: true, alerts: Alerts::default(), idle: IdleScreen::default(), idle_each: false }
    }
}

static STORE: Mutex<Option<Store>> = Mutex::new(None);

pub fn path() -> PathBuf {
    hub().config_path().with_file_name("deskbot_bots.json")
}

/// The bots, read from their file the first time. An error while it can't be read: then only the first bot is known, and
/// nothing is saved over the file.
fn with<T>(f: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
    let mut s = STORE.lock().unwrap_or_else(|e| e.into_inner());
    if s.is_none() {
        let mut v: Store = crate::seal::load(&path()).context("the list of bots")?;
        if !v.bots.iter().any(|b| b.id == MAIN) {
            v.bots.insert(0, Bot::main());
        }
        // (before a bot could have several AIs, the first one could be given another than the usual; that one goes first now)
        for b in v.bots.iter_mut().filter(|b| b.id == MAIN && !b.ai.is_empty()) {
            let own = std::mem::take(&mut b.ai);
            b.also.push(own);
        }
        *s = Some(v);
    }
    f(s.as_mut().expect("just read"))
}
fn read<T>(f: impl FnOnce(&Store) -> T) -> T {
    let mut f = Some(f);
    match with(|s| Ok(f.take().expect("once")(s))) {
        Ok(v) => v,
        Err(e) => {
            crate::link::warn_seldom("bots", format_args!("{e:#}"));
            f.take().expect("not used")(&Store::default())
        }
    }
}
/// Change them and write it down: all of it or nothing.
fn change<T>(f: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
    with(|s| {
        let mut new = s.clone();
        let r = f(&mut new)?;
        crate::seal::write(&path(), &new).context("saving the list of bots")?;
        *s = new;
        Ok(r)
    })
}

/// Every bot that may connect, the first one first.
pub fn all() -> Vec<Bot> {
    read(|s| s.bots.iter().filter(|b| !b.blocked).cloned().collect())
}
/// The room as it's said for this bot. Where two share one, the room's name means just one of them: the one that was asked,
/// else the first that's connected. The others go by their nicknames ("").
pub fn spoken_room(b: &Bot, l: &[Bot]) -> String {
    let asked = asker();
    let mut shared: Vec<&Bot> = l.iter().filter(|x| x.room.eq_ignore_ascii_case(&b.room)).collect();
    shared.sort_by_key(|x| (asked.as_ref() != Some(&x.id), !hub().here(&x.id)));
    if shared.first().is_some_and(|x| x.id != b.id) { String::new() } else { b.room.clone() }
}
fn label_of(b: &Bot, l: &[Bot], cfg: &Config) -> String {
    let shared = l.iter().filter(|x| !x.blocked && x.room.eq_ignore_ascii_case(&b.room)).count() > 1;
    if shared { format!("{} ({})", b.room, name_of(&b.id, cfg)) } else { b.room.clone() }
}
pub fn ids() -> Vec<String> {
    all().into_iter().map(|b| b.id).collect()
}
pub fn get(id: &str) -> Option<Bot> {
    read(|s| s.bots.iter().find(|b| b.id == id).cloned())
}
/// The same, unless it's blocked: what a bot may do or have goes by this one.
pub fn live(id: &str) -> Option<Bot> {
    get(id).filter(|b| !b.blocked)
}
/// There's more than the one bot.
pub fn several() -> bool {
    read(|s| s.bots.iter().filter(|b| !b.blocked).count() > 1)
}

/// The tokens that open the link, each with the bot it belongs to and whether it's the current one.
pub fn keys(cfg: &Config) -> Vec<(String, String, bool)> {
    let mut l = vec![(cfg.token.clone(), MAIN.to_string(), true)];
    l.extend(cfg.token_previous.iter().map(|t| (t.clone(), MAIN.to_string(), false)));
    for b in all().iter().filter(|b| b.id != MAIN) {
        l.push((b.token.clone(), b.id.clone(), true));
        l.push((b.before.clone(), b.id.clone(), false));
    }
    l.retain(|(t, _, _)| !t.is_empty());
    l
}
/// The same for a profile that isn't in use, from its own folder: only bots that may show private things.
pub fn keys_in(dir: &std::path::Path) -> Vec<(String, String)> {
    let first = || {
        let t = std::fs::read_to_string(dir.join("deskbot_config.json")).ok()?;
        Some(crate::seal::open_word(serde_json::from_str::<Value>(&t).ok()?["token"].as_str()?))
    };
    // (looked at only, never through `with`: that's for the bots of whoever is signed in)
    let l = bots_in(dir);
    let mut keys: Vec<(String, String)> = l.iter().filter(|b| b.private && !b.blocked).map(|b| (if b.id == MAIN { first().unwrap_or_default() } else { b.token.clone() }, b.id.clone())).collect();
    keys.retain(|k| k.0.len() >= 16);
    keys
}
fn bots_in(dir: &std::path::Path) -> Vec<Bot> {
    let f = dir.join("deskbot_bots.json");
    let mut l = if f.exists() { crate::seal::load::<Store>(&f).map(|s| s.bots).unwrap_or_default() } else { vec![] };
    if !l.iter().any(|b| b.id == MAIN) {
        l.insert(0, Bot::main());
    }
    l
}
pub fn rooms_in(dir: &std::path::Path) -> Vec<String> {
    bots_in(dir).into_iter().filter(|b| !b.blocked).map(|b| b.room).collect()
}
/// This bot's key; the first one's is `first`.
pub fn token_of(id: &str, first: &str) -> Option<String> {
    if id == MAIN { Some(first.into()) } else { get(id).map(|b| b.token).filter(|t| !t.is_empty()) }
}
/// It connected with its new key: the one before is done with.
pub fn has_new_key(id: &str) {
    if id != MAIN && get(id).is_some_and(|b| !b.before.is_empty()) {
        let _ = change(|s| {
            s.bots.iter_mut().filter(|b| b.id == id).for_each(|b| b.before.clear());
            Ok(())
        });
        info!("the {id} bot has its new key; the old one is no longer accepted");
    }
}

/// The parts of a bot, as its firmware names them.
const PARTS: [&str; 6] = ["screen", "touch", "mic", "speaker", "motion", "power"];
/// Which parts it has: {"mic": {"has": true, "found": true}, ..}. Found: it answered when the bot started. When it didn't,
/// or the firmware is from before it said, it's as you say; else firmware that can't say was on a board with all of them.
/// The firmware can also say "maybe" (there's no way to ask that part: taken to be there, unless you say not) and "none"
/// (never on that board: not a question).
fn parts(b: &Bot, settings: &Value) -> Value {
    let l = PARTS.iter().map(|p| {
        let found = settings["parts"][p] == true;
        if settings["parts"][p] == "none" {
            return (p.to_string(), json!({"has": false, "found": false, "never": true}));
        }
        let has = found || b.says.get(*p).copied().unwrap_or(settings["parts"].is_null() || settings["parts"][p] == "maybe");
        (p.to_string(), json!({"has": has, "found": found}))
    });
    Value::Object(l.collect())
}

/// It has somewhere to show a page.
pub fn has_screen(id: &str) -> bool {
    get(id).zip(hub().board(id)).is_some_and(|(b, l)| parts(&b, &l["settings"])["screen"]["has"] == true)
}

/// May this bot be asked Allow or Deny, and answer? It's here, you've said it may, and it has a screen to show the question and
/// take the tap. (One that hasn't said what it has yet is left out for that moment.)
pub fn can_permit(b: &Bot) -> bool {
    b.permit && hub().board(&b.id).is_some_and(|l| can_ask(b, &l["settings"]))
}
fn can_ask(b: &Bot, settings: &Value) -> bool {
    let p = parts(b, settings);
    settings["version"].is_string() && p["screen"]["has"] == true && p["touch"]["has"] == true
}

/// The board this bot was last on (the usual one if it has never said).
pub fn board_of(id: &str) -> &'static Kind {
    get(id).and_then(|b| crate::boards::get(&b.board)).unwrap_or(crate::boards::usual())
}
/// The board a connected bot says it is. One that has only just connected gets a few seconds to say.
pub async fn said_board(id: &str) -> Result<&'static Kind> {
    for _ in 0..50 {
        let l = hub().board(id).ok_or_else(|| anyhow!("the bot isn't connected"))?;
        if l["settings"]["version"].is_string() {
            return crate::boards::of(&l["settings"]).ok_or_else(|| anyhow!("there's no firmware for its board here"));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    bail!("the bot hasn't said which board it is: try again in a moment")
}
/// The bot on the cable says it's another board than the one chosen: which bot is being set up, and what it says.
static DIFFERS: Mutex<Option<(String, String)>> = Mutex::new(None);
pub fn says_its(it: &str) {
    *DIFFERS.lock().unwrap() = ADDING.lock().unwrap().clone().map(|id| (id, it.into()));
}

/// The settings with this bot's own AI, pages and buttons in them, if it has them.
pub fn cfg_for(id: &str, cfg: std::sync::Arc<Config>) -> std::sync::Arc<Config> {
    // (with one bot there's nowhere to change its own pages, so it has the shared ones; they're kept)
    let cfg = if cfg.own_pages(id).is_some() && several() { std::sync::Arc::new(cfg.for_bot(id)) } else { cfg };
    let on = crate::taskgroups::is_on(id);
    if companions::is(id) {
        if !on && !companions::more_than_one(&cfg) && !companions::own(id, &cfg).speaks() {
            return cfg;
        }
        let mut c = (*cfg).clone();
        companions::cfg_for(id, &mut c);
        return std::sync::Arc::new(c);
    }
    let Some(b) = get(id) else { return cfg };
    let ai = !b.ai.is_empty() && b.ai != cfg.ai.platform;
    if !on && !ai && !b.own.speaks() {
        return cfg;
    }
    let mut c = (*cfg).clone();
    if ai {
        c.ai.platform = b.ai;
    }
    b.own.apply(&mut c);
    crate::taskgroups::onto(id, &mut c);
    std::sync::Arc::new(c)
}
/// The AIs that answer on this bot (the Companion has the first bot's), the one that goes first at the front.
pub fn ais_for(id: &str, cfg: &Config) -> Vec<String> {
    crate::taskgroups::ai_of(id).map_or_else(|| own_ais(id, cfg), |a| vec![a])
}
/// The same without what a task group that's on has made of it.
pub fn own_ais(id: &str, cfg: &Config) -> Vec<String> {
    let usual = &cfg.ai.platform;
    if companions::is(id) && companions::more_than_one(cfg) {
        return companions::own_ais(id, cfg);
    }
    let b = get(if companions::is(id) { MAIN } else { id }).unwrap_or_default();
    ticked(&b, usual)
}
fn ticked(b: &Bot, usual: &str) -> Vec<String> {
    let mut l: Vec<String> = vec![];
    for a in std::iter::once(&b.ai).chain(&b.also) {
        let a = if a.is_empty() { usual } else { a.as_str() };
        if !l.iter().any(|x| x == a) {
            l.push(a.into());
        }
    }
    l
}
/// These have been ticked for it: which goes first, and the others. The usual one goes first when it's newly ticked, and
/// always on the first bot, where it can't be unticked; else whichever did carries on.
fn tick(b: &mut Bot, picked: &[String], usual: &str) {
    let same = |a: &str, x: &str| a == x || (if a.is_empty() { usual } else { a }) == (if x.is_empty() { usual } else { x });
    let has = |l: &[String], a: &str| l.iter().any(|x| same(x, a));
    let before = ticked(b, usual);
    let first = if b.id == MAIN {
        String::new()
    } else if has(picked, &b.ai) && (has(&before, "") || !has(picked, "")) {
        b.ai.clone()
    } else {
        picked.iter().find(|x| same(x, "")).or(picked.first()).cloned().unwrap_or_default()
    };
    let mut also: Vec<String> = vec![];
    for p in picked {
        if !same(p, &first) && !has(&also, p) {
            also.push(p.clone());
        }
    }
    (b.ai, b.also) = (first, also);
}
/// The same for a Companion, whose ticks are kept as one list.
pub fn ticked_of(l: &[String], usual: &str) -> Vec<String> {
    ticked(&Bot { ai: l.first().cloned().unwrap_or_default(), also: l.iter().skip(1).cloned().collect(), ..Bot::default() }, usual)
}
/// These have been ticked on a Companion that had `had` (kept as `kept`): checked, and in the order they're to be kept in.
pub fn pick_ais(had: &[String], kept: &[String], picked: &[Value], cfg: &Config) -> Result<Vec<String>> {
    let picked = picked_ais(picked, had, cfg)?;
    let mut b = Bot { ai: kept.first().cloned().unwrap_or_default(), also: kept.iter().skip(1).cloned().collect(), ..Bot::default() };
    tick(&mut b, &picked, &cfg.ai.platform);
    Ok(std::iter::once(b.ai).chain(b.also).collect())
}
/// The AIs ticked in the app: ones there are, and connected if they're new.
fn picked_ais(l: &[Value], had: &[String], cfg: &Config) -> Result<Vec<String>> {
    let picked: Vec<String> = l.iter().filter_map(|x| x.as_str()).map(String::from).collect();
    for a in picked.iter().filter(|a| !a.is_empty()) {
        if !crate::ai::PLATFORMS.iter().any(|(k, _)| k == a) {
            bail!("that isn't an AI I know");
        }
        if !had.contains(a) && !crate::askall::connected(cfg, a) {
            bail!("connect {} under AI and Usage first", crate::ai::display_name(a));
        }
    }
    if picked.is_empty() {
        bail!("a bot needs at least one AI");
    }
    Ok(picked)
}
/// `to` goes first in place of `from`: with one AI it's a change of AI, with several the others stay.
fn go_first(also: &mut Vec<String>, from: &str, to: &str) {
    if !also.is_empty() {
        also.retain(|a| a != to && a != from);
        also.insert(0, from.into());
    }
}

/// "Use Gemini", said or pressed on this bot. On the first one, and the Companion, it becomes the usual AI.
pub fn use_ai(id: &str, p: &str) -> Result<()> {
    if crate::ai::set_up(&hub().cfg(), p) && crate::taskgroups::use_ai(id, p) {
        if companions::is(id) { companions::names_and_ais() } else { says_its_ai(id) }
        return Ok(());
    }
    if companions::is(id) && companions::several() {
        companions::use_ai(id, p)?;
        companions::names_and_ais();
        return Ok(());
    }
    if companions::is(id) || id == MAIN {
        return hub().save(&json!({"ai": {"platform": p}}));
    }
    if !crate::ai::set_up(&hub().cfg(), p) {
        bail!("set {} up under AI and Usage first", crate::ai::display_name(p));
    }
    let usual = hub().cfg().ai.platform.clone();
    change(|s| {
        let b = s.bots.iter_mut().find(|b| b.id == id).context("that bot isn't here any more")?;
        if ticked(b, &usual)[0] != p {
            let from = std::mem::replace(&mut b.ai, p.into());
            b.also.retain(|a| !(a.is_empty() && usual == p));
            go_first(&mut b.also, &from, p);
        }
        Ok(())
    })?;
    says_its_ai(id);
    Ok(())
}
/// The usual AI has changed: on the first bot the others that were ticked stay.
pub fn usual_changed(from: &str, to: &str) {
    if get(MAIN).is_some_and(|b| !b.also.is_empty()) {
        let r = change(|s| {
            s.bots.iter_mut().filter(|b| b.id == MAIN).for_each(|b| go_first(&mut b.also, from, to));
            Ok(())
        });
        if let Err(e) = r {
            warn!("{e:#}");
        }
    }
}
fn says_its_ai(id: &str) {
    hub().send_to(id, json!({"t": "ai", "name": crate::ai::display_name(&cfg_for(id, hub().cfg()).ai.platform)}));
    hub().event(json!({"k": "state"}));
}

/// The settings where this is being asked.
pub fn cfg_here() -> std::sync::Arc<Config> {
    let cfg = hub().cfg();
    match asker() {
        Some(a) => cfg_for(&a, cfg),
        None => cfg,
    }
}

/// What this bot is called.
pub fn name_of(id: &str, cfg: &Config) -> String {
    if companions::is(id) {
        return companions::name(id, cfg);
    }
    get(id).map(|b| b.name).filter(|n| id != MAIN && !n.is_empty()).unwrap_or_else(|| cfg.bot_name().to_string())
}

// ------------------------------------------------------------ what each may do ---

/// Those a timer or an alarm for `chosen` rings on: them, and any that ring for the other rooms' too.
pub fn ringing(chosen: &[String]) -> Vec<String> {
    let mut l = chosen.to_vec();
    if !l.is_empty() {
        l.extend(all().into_iter().filter(|b| b.ring && !chosen.contains(&b.id)).map(|b| b.id));
    }
    l
}

/// May this bot have this message? Everything the bridge sends to a bot goes past here.
pub fn may_have(b: &Bot, m: &Value) -> bool {
    match m["t"].as_str().unwrap_or("") {
        "np" => b.playing || m["on"] == false,
        "permit" => b.permit || m["on"] == false,
        "board" | "note" | "knock" | "cc" | "usage" => b.private,
        // (an announcement is for the whole house, and taking a card away is always all right)
        "card" => b.private || m["k"] == "announce" || m["k"].is_null() && m["pill"].is_null(),
        _ => b.private || m["private"] != true,
    }
}

tokio::task_local! {
    /// The bot (or the Companion) that what's being done now was asked on.
    static ASKER: String;
}
/// Do this for the bot it was asked on.
pub async fn asked_on<F: Future>(id: &str, f: F) -> F::Output {
    ASKER.scope(id.to_string(), f).await
}
pub fn asker() -> Option<String> {
    ASKER.try_with(|a| a.clone()).ok()
}
/// The bot it was asked on, if that isn't the Companion.
fn asking_bot() -> Option<Bot> {
    let id = asker().filter(|a| !companions::is(a))?;
    // (one that has just been removed may do nothing)
    Some(live(&id).unwrap_or(Bot { pc: false, permit: false, private: false, ..Bot::default() }))
}
/// Which conversation with the AI this belongs to: the first bot and the Companion share theirs (""), unless that bot
/// mayn't show private things; the other rooms each have their own.
pub fn talk_here() -> String {
    if let Some(a) = asker().filter(|a| companions::is(a)) {
        return companions::talk(&a);
    }
    let Some(b) = asking_bot() else { return String::new() };
    // (in a task group each bot has its own part of the group's, and carries on with its usual one afterwards)
    if let Some(t) = crate::taskgroups::chat_of(&b.id) {
        return format!("task:{t}");
    }
    if b.id != MAIN || !b.private { b.id } else { String::new() }
}

const NOT_PC: &str = "This bot isn't allowed to change things on the PC. You can allow it under Bots.";
const NOT_PRIVATE: &str = "This bot isn't allowed to show private things. You can allow it under Bots.";

fn check(pc: bool, private: bool) -> Result<()> {
    let Some(b) = asking_bot() else { return Ok(()) };
    if pc && !b.pc {
        bail!(NOT_PC);
    }
    if private && !b.private {
        bail!(NOT_PRIVATE);
    }
    Ok(())
}
/// The bot this was asked on may change the PC.
pub fn check_pc() -> Result<()> {
    check(true, false)
}
/// May private things (notes, lists, the calendar) be shown on the bot it was asked on?
pub fn check_private() -> Result<()> {
    check(false, true)
}
/// May this be asked for, on the bot it was asked on? (what it needs: the PC, private things)
pub fn check_cmd(c: &Cmd) -> Result<()> {
    let (pc, private) = match c {
        Cmd::Timer(..) | Cmd::StopTimer | Cmd::NewChat | Cmd::Celebrate | Cmd::NowPlaying => (false, false),
        Cmd::Day("weather") => (false, false),
        Cmd::Day(_) | Cmd::Remind(..) | Cmd::Done(_) => (false, true),
        Cmd::Server => (true, true),
        _ => (true, false),
    };
    check(pc, private)
}
/// The same for a button. What isn't known to be harmless counts as changing the PC.
pub fn check_action(a: &Action) -> Result<()> {
    let (pc, private) = match a {
        Action::Timer { .. } | Action::Folder { .. } => (false, false),
        Action::Claude { prompt } if !prompt.contains("{clipboard}") => (false, false),
        Action::Day { cmd } if cmd == "weather" => (false, false),
        Action::Day { .. } => (false, true),
        // (what these answer with is private too)
        Action::Github { .. } | Action::Truenas { .. } | Action::Tailscale { .. } => (true, true),
        Action::ScreenAsk { .. } | Action::AiClip { .. } | Action::Claude { .. } => (true, true),
        _ => (true, false),
    };
    check(pc, private)
}

// ------------------------------------------------------------ what's for which ---

/// A choice of bots from the app: only ones there are, each once; all of them is the same as none chosen.
pub fn tidy(v: &Value) -> Vec<String> {
    let known = ids();
    let mut l: Vec<String> = vec![];
    for id in v.as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
        if known.iter().any(|k| k == id) && !l.iter().any(|x| x == id) {
            l.push(id.into());
        }
    }
    l
}
/// It's for this bot. (The Companion shows what's for every bot.) One whose bots are all gone is for every bot again.
pub fn is_for(chosen: &[String], id: &str, known: &[String]) -> bool {
    let mut left = chosen.iter().filter(|c| known.contains(c)).peekable();
    left.peek().is_none() || left.any(|c| c == id)
}
/// Where new ones of this kind go.
pub fn usual(kind: &str) -> Vec<String> {
    // (reminders and alarms are sent by the Alerts page, when they're due)
    if kind == "remind" || kind == "alarm" {
        return vec![];
    }
    read(|s| s.usual.get(kind).cloned().unwrap_or_default())
}
/// The bots a timer set now is for: the one it was asked on, or the usual ones.
pub fn for_timer() -> Vec<String> {
    match asker() {
        Some(a) if !companions::is(&a) && several() => vec![a],
        _ => dest("alarm", &[]),
    }
}
/// Two choices have a bot in common.
pub fn overlap(a: &[String], b: &[String]) -> bool {
    a.is_empty() || b.is_empty() || a.iter().any(|x| b.contains(x))
}

// ------------------------------------------------------------ who answers ---

/// Something said that a bot or the Companion heard, being checked for the wake word.
struct Heard {
    n: u64,
    who: String,
    at: Instant,
    loud: f32,
    /// None while it's being checked; then whether it was the wake word
    woke: Option<bool>,
    /// this one is answering
    answers: bool,
}
static HEARD: Mutex<Vec<Heard>> = Mutex::new(Vec::new());
/// Sounds that ended this close together were the same words, heard in different places.
const TOGETHER: Duration = Duration::from_millis(900);
/// The longest one waits to know if another heard it better.
const LONGEST: Duration = Duration::from_millis(1500);

/// Take note of a sound that's about to be checked. Kept until `n` is judged, or it's old.
pub fn heard(who: &str, pcm: &[u8]) -> Hearing {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut l = HEARD.lock().unwrap();
    l.retain(|h| h.at.elapsed() < Duration::from_secs(10));
    l.push(Heard { n, who: who.into(), at: Instant::now(), loud: loudness(pcm), woke: None, answers: false });
    Hearing(n)
}
/// One bot's hearing of it. Not the wake word, unless `woke` says so before this goes.
pub struct Hearing(u64);
impl Drop for Hearing {
    fn drop(&mut self) {
        if let Some(h) = HEARD.lock().unwrap().iter_mut().find(|h| h.n == self.0) {
            h.woke.get_or_insert(false);
        }
    }
}
impl Hearing {
    /// It was the wake word. Is this the bot that heard it best? Waits for those that heard it better to be checked.
    pub async fn best(&self) -> bool {
        let t0 = Instant::now();
        let chosen = read(|s| s.answers.clone());
        loop {
            let r = {
                let mut l = HEARD.lock().unwrap();
                if let Some(h) = l.iter_mut().find(|h| h.n == self.0) {
                    h.woke = Some(true);
                }
                let r = standing(&l, self.0, &chosen);
                // (one that has waited long enough answers, and then a better one that took even longer to check doesn't)
                let r = r.or((t0.elapsed() > LONGEST).then_some(true));
                if let (Some(true), Some(h)) = (r, l.iter_mut().find(|h| h.n == self.0)) {
                    h.answers = true;
                }
                r
            };
            match r {
                Some(b) => return b,
                None => tokio::time::sleep(Duration::from_millis(40)).await,
            }
        }
    }
}
/// Did bot hearing `n` hear it best (or is it the one chosen to answer)? None: a louder one is still being checked. The Companion isn't compared: its microphone is another kind.
fn standing(l: &[Heard], n: u64, chosen: &str) -> Option<bool> {
    let me = l.iter().find(|h| h.n == n)?;
    let gap = |a: Instant, b: Instant| if a > b { a - b } else { b - a };
    let others = || l.iter().filter(|h| h.who != me.who && !companions::is(&h.who) && gap(h.at, me.at) < TOGETHER);
    if others().any(|h| h.answers) {
        return Some(false);
    }
    let better = others().filter(|h| (h.who == chosen, h.loud, me.n) > (me.who == chosen, me.loud, h.n));
    let mut wait = false;
    for h in better {
        match h.woke {
            Some(true) => return Some(false),
            None => wait = true,
            Some(false) => {}
        }
    }
    if wait { None } else { Some(true) }
}
/// How loud the speech in it is, over the quiet around it. The bots' microphones and their gain are all alike, so it can be compared.
fn loudness(pcm: &[u8]) -> f32 {
    let mut each: Vec<f32> = pcm
        .chunks(640)
        .map(crate::speech::rms)
        .collect();
    if each.is_empty() {
        return 0.0;
    }
    each.sort_by(f32::total_cmp);
    let top = &each[each.len() * 3 / 4..];
    (top.iter().sum::<f32>() / top.len() as f32 - each[each.len() / 10]).max(0.0)
}

/// The Companion answers before the bots do, while you're at the PC (always so with only the one bot, as before).
pub fn desk_first() -> bool {
    !several() || read(|s| s.desk_first) && crate::watch::pc_idle_secs().is_none_or(|s| s < 120)
}

/// The phrases that wake this one, and whether each is for this one only: the wake word (its own, or the shared one), how that
/// sounds, and (with several bots) its own name. `cfg` is as this one has it (`cfg_for`).
/// `others`: names of the others that are connected, which are for them to answer.
pub fn phrases(id: &str, cfg: &Config) -> (Vec<(String, bool)>, Vec<String>) {
    let mut mine = crate::own::of(id, cfg).phrases(cfg);
    if companions::is(id) {
        mine.extend(companions::own_phrase(id, cfg).filter(|p| *p != cfg.voice.wake_phrase).map(|p| (p, true)));
    }
    if !several() || !read(|s| s.names) {
        return (mine, vec![]);
    }
    let hey = |b: &Bot| format!("Hey {}", name_of(&b.id, cfg));
    let l = all();
    let me = if companions::is(id) { MAIN } else { id };
    let own = l.iter().find(|b| b.id == me && (!companions::is(id) || id == DESK)).map(hey);
    let others = l.iter().filter(|b| b.id != me && hub().here(&b.id)).map(hey).filter(|h| Some(h) != own.as_ref() && *h != mine[0].0).collect();
    let new = own.filter(|o| !mine.iter().any(|m| m.0 == *o));
    mine.extend(new.map(|n| (n, true)));
    (mine, others)
}

// ------------------------------------------------------------ for the app ---

/// Free of what doesn't belong in a name.
pub fn clean(v: &Value, n: usize) -> String {
    v.as_str().unwrap_or("").chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(n).collect()
}

/// Everything about the bots but their keys.
pub fn state() -> Value {
    let cfg = hub().cfg();
    let want = crate::app::fw_target();
    let now = crate::usage::now();
    let (bots, auto, quiet, usual, answers, first, names) = read(|s| (s.bots.clone(), s.auto, s.quiet, s.usual.clone(), s.answers.clone(), s.desk_first, s.names));
    let mut alerts = read(|s| s.alerts.clone());
    for (k, l) in &usual {
        if ALERTS.contains(&k.as_str()) && !l.is_empty() {
            alerts.kinds.entry(k.clone()).or_insert_with(|| l.clone());
        }
    }
    let (idle, each) = read(|s| (s.idle.clone(), s.idle_each));
    let l: Vec<Value> = bots
        .iter()
        .map(|b| {
            let live = hub().board(&b.id);
            let version = live.as_ref().and_then(|l| l["settings"]["version"].as_str()).unwrap_or(&b.version).to_string();
            json!({
                "board": live.as_ref().and_then(|l| l["settings"]["board"].as_str()).unwrap_or(if b.board.is_empty() { crate::boards::usual().id } else { &b.board }),
                "differs": DIFFERS.lock().unwrap().as_ref().filter(|(id, _)| *id == b.id).map(|(_, it)| it),
                "parts": parts(b, live.as_ref().map_or(&Value::Null, |l| &l["settings"])), "updating": UPDATING.lock().unwrap().as_ref() == Some(&b.id),
                "ai": b.ai, "ais": ticked(b, &cfg.ai.platform), "picks": std::iter::once(&b.ai).chain(&b.also).collect::<Vec<_>>(), "ai_name": crate::ai::display_name(if b.ai.is_empty() { &cfg.ai.platform } else { &b.ai }), "id": b.id, "main": b.id == MAIN, "room": b.room, "label": label_of(b, &bots, &cfg), "name": name_of(&b.id, &cfg), "colour": b.colour, "blocked": b.blocked,
                "pc": b.pc, "permit": b.permit, "private": b.private, "playing": b.playing, "ring": b.ring, "missing": b.missing, "idle": idle_of(b, each, &idle, &cfg),
                "connected": live.is_some(), "live": live, "version": version, "uid": b.uid, "behind": !version.is_empty() && want.as_ref().is_some_and(|w| *w != version),
                "seen": b.seen, "added": b.added, "own": b.own, "drops": b.drops.iter().filter(|t| now - **t < 7 * 86400).count(),
                "failed": FAILED.lock().unwrap().as_ref().is_some_and(|f| f.contains_key(&b.id)),
            })
        })
        .collect();
    json!({"list": l, "boards": crate::boards::list(), "auto": auto, "quiet": quiet.map(|(a, b)| [clock(a), clock(b)]), "usual": usual, "alerts": alerts, "answers": answers, "desk_first": first, "names": names, "idle": {"each": each, "page": idle.page, "after": idle.after}, "want": want, "adding": *ADDING.lock().unwrap(), "now": now})
}
fn clock(m: u32) -> String {
    format!("{:02}:{:02}", m / 60 % 24, m % 60)
}
fn minutes(t: &str) -> Option<u32> {
    let (h, m) = t.split_once(':')?;
    let (h, m) = (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// The new bot being set up over USB: its id, once "Add" has been pressed.
static ADDING: Mutex<Option<String>> = Mutex::new(None);
/// You've said that it's the chosen board, though it says it's this one. For the next try only.
static SURE: Mutex<Option<String>> = Mutex::new(None);

/// "Ask all" and "ask Claude" are for the AIs, so a bot or its room can't be called that.
fn free(name: &str) -> Result<()> {
    if crate::askall::taken(name) {
        bail!("\u{201c}{name}\u{201d} is for asking your AIs: choose another name");
    }
    Ok(())
}
/// Nor what a group is called, Intercom's or a task's.
fn no_group(name: &str) -> Result<()> {
    crate::intercom::not_a_group(name)?;
    crate::taskgroups::not_one(name)
}
/// Bots may share a room, as long as each there has a name of its own to go by.
fn apart(l: &[Bot], id: &str, room: &str, name: &str) -> Result<()> {
    if l.iter().any(|b| b.id != id && b.room.eq_ignore_ascii_case(room) && b.name.eq_ignore_ascii_case(name)) {
        bail!("there's a bot in the {room} already: give this one a nickname of its own");
    }
    Ok(())
}

/// A change from the app.
pub async fn act(v: &Value) -> Result<Value> {
    let id = v["id"].as_str().unwrap_or("").to_string();
    let known = || get(&id).ok_or_else(|| anyhow!("that bot isn't here any more"));
    match v["op"].as_str().unwrap_or("") {
        "add" => {
            let room = clean(&v["room"], 24);
            if room.is_empty() {
                bail!("say which room it's for");
            }
            free(&room)?;
            free(&clean(&v["name"], 24))?;
            no_group(&room)?;
            no_group(&clean(&v["name"], 24))?;
            let board = match v["board"].as_str().unwrap_or("") {
                "" => bail!("say which kind of board it is"),
                b => crate::boards::get(b).ok_or_else(|| anyhow!("there's no firmware for that board here"))?.id.to_string(),
            };
            let new = change(|s| {
                if s.bots.len() >= MOST {
                    bail!("there's room for {MOST} bots");
                }
                apart(&s.bots, "", &room, &clean(&v["name"], 24))?;
                let colour = COLOURS.iter().find(|c| !s.bots.iter().any(|b| b.colour == **c)).unwrap_or(&"p").to_string();
                let b = Bot { id: format!("b{}", &crate::app::new_token()[..8]), room, name: clean(&v["name"], 24), board, colour, token: crate::app::new_token(), added: crate::usage::now(), ..Bot::default() };
                let id = b.id.clone();
                s.bots.push(b);
                Ok(id)
            })?;
            hub().send_all_pages();
            info!("a new bot was added: {new}");
            let name = read(|s| s.bots.iter().find(|b| b.id == new).map(|b| if b.name.is_empty() { b.room.clone() } else { b.name.clone() })).unwrap_or_default();
            crate::news::tell(&[], crate::news::News::new("newbot", "NEW ARRIVAL", format!("Say hello to {name}")));
        }
        "set" => {
            let b = known()?;
            // (without a screen to ask on it would only hold the question up)
            if v["permit"] == true && hub().board(&id).is_some_and(|l| !can_ask(&b, &l["settings"])) {
                bail!("Allow or Deny needs a touch screen");
            }
            let mut named = false;
            let cfg = hub().cfg();
            // (worked out before the list is held: it looks at the others)
            let mut own = b.own.clone();
            own.set(&id, v, &cfg)?;
            let new_own = own != b.own;
            let was = b.room.clone();
            // (looked up before the list is held, as above)
            for (k, long, old) in [("room", 24, &b.room), ("name", 24, &b.name)] {
                let n = clean(&v[k], long);
                if v[k].is_string() && n != *old && !(k == "name" && id == MAIN) {
                    no_group(&n)?;
                }
            }
            let rename = |k: &str, old: &str, can: bool| if v[k].is_string() && can { clean(&v[k], 24) } else { old.to_string() };
            let (room, name) = (rename("room", &b.room, true), rename("name", &b.name, id != MAIN));
            change(|s| {
                if (&room, &name) != (&b.room, &b.name) {
                    apart(&s.bots, &id, &room, &name)?;
                }
                let b = s.bots.iter_mut().find(|b| b.id == id).context("that bot isn't here any more")?;
                b.own = own;
                if v["room"].is_string() {
                    let r = clean(&v["room"], 24);
                    if r.is_empty() {
                        bail!("a bot needs a room");
                    }
                    if r != b.room {
                        free(&r)?;
                    }
                    b.room = r;
                }
                if v["name"].is_string() && id != MAIN {
                    let n = clean(&v["name"], 24);
                    if n != b.name {
                        free(&n)?;
                    }
                    b.name = n;
                    named = true;
                }
                if let Some(c) = v["colour"].as_str().filter(|c| COLOURS.contains(c)) {
                    b.colour = c.into();
                }
                if let Some(l) = v["ais"].as_array() {
                    let cfg = hub().cfg();
                    let picked = picked_ais(l, &ticked(b, &cfg.ai.platform), &cfg)?;
                    tick(b, &picked, &cfg.ai.platform);
                }
                for (k, f) in [("pc", &mut b.pc), ("permit", &mut b.permit), ("private", &mut b.private), ("playing", &mut b.playing), ("ring", &mut b.ring), ("missing", &mut b.missing)] {
                    if let Some(on) = v[k].as_bool() {
                        *f = on;
                    }
                }
                Ok(())
            })?;
            let b = known()?;
            crate::intercom::place_moved(&was, &b.room);
            if named {
                hub().send_to(&id, json!({"t": "name", "name": name_of(&id, &hub().cfg())}));
            }
            if new_own {
                crate::own::told(&id);
            }
            if v["ais"].is_array() {
                says_its_ai(&id);
            }
            if v["pc"].is_boolean() {
                hub().send_pages(&id);
            }
            // what it may no longer have goes from its screen; what it may again comes back
            if v["private"].is_boolean() || v["playing"].is_boolean() || v["permit"].is_boolean() {
                if v["playing"] == false {
                    hub().send_to(&id, json!({"t": "np", "on": false}));
                }
                if v["permit"] == false {
                    hub().send_to(&id, json!({"t": "permit", "on": false}));
                }
                if v["private"].is_boolean() {
                    if !b.private {
                        for m in crate::extras::blanks() {
                            hub().send_plain(&id, m);
                        }
                    }
                    hub().close_board(&id); // it connects again with only what's for it
                }
            }
            hub().tell_bot_mic(); // (what the first one may do decides whether it lends its microphone)
            info!("bots: {} changed (PC {}, Allow or Deny {}, private things {})", b.id, b.pc, b.permit, b.private);
        }
        // a part that couldn't be found: whether it has one. What was found isn't a matter of opinion
        "has" => {
            known()?;
            let part = v["part"].as_str().filter(|p| PARTS.contains(p)).ok_or_else(|| anyhow!("unknown part"))?;
            let on = v["on"].as_bool().context("say yes or no")?;
            let said = hub().board(&id).map(|l| l["settings"]["parts"][part].clone()).unwrap_or_default();
            if said == true {
                bail!("that part was found, so it's there");
            }
            if said == "none" {
                bail!("this kind of board can't have one");
            }
            change(|s| {
                s.bots.iter_mut().filter(|b| b.id == id).for_each(|b| {
                    b.says.insert(part.into(), on);
                });
                Ok(())
            })?;
        }
        // the idle screens: whether each bot has its own, and one bot's (or, while they're all the same, everybody's)
        "idle" => {
            let cfg = hub().cfg();
            if let Some(p) = v["page"].as_str() {
                let n = titles(&cfg, Some(id.as_str()).filter(|_| read(|s| s.idle_each))).len();
                let known = ["face", "turns", "stats", "system", "usage", "music", "code", "day", "notes", "weather", "nas", "groups"].contains(&p);
                if !known && p.strip_prefix('p').and_then(|i| i.parse::<usize>().ok()).is_none_or(|i| i >= n) {
                    bail!("that page isn't there any more");
                }
            }
            change(|s| {
                if let Some(each) = v["each"].as_bool() {
                    s.idle_each = each;
                }
                let (each, shared) = (s.idle_each, s.idle.clone());
                if v["page"].is_string() || v["after"].is_u64() {
                    let i = if each {
                        let b = s.bots.iter_mut().find(|b| b.id == id).context("that bot isn't here any more")?;
                        let now = idle_of(b, each, &shared, &cfg);
                        b.idle.insert(now)
                    } else {
                        &mut s.idle
                    };
                    if let Some(p) = v["page"].as_str() {
                        i.page = p.into();
                    }
                    if let Some(n) = v["after"].as_u64() {
                        i.after = if n == 0 { 0 } else { n.clamp(10, 3600) as u32 };
                    }
                }
                Ok(())
            })?;
            for id in ids() {
                hub().send_to(&id, idle_message(&id, &cfg));
            }
        }
        "usual" => {
            let kind = v["kind"].as_str().filter(|k| KINDS.contains(k)).ok_or_else(|| anyhow!("unknown kind"))?;
            let l = tidy(&v["bots"]);
            change(|s| {
                s.usual.insert(kind.into(), l);
                Ok(())
            })?;
        }
        "alerts" => {
            // (worked out first: tidy() reads the list too)
            let mut picked = tidy(&v["bots"]);
            if v["bots"].as_array().into_iter().flatten().any(|x| x == DESK) {
                picked.push(DESK.into());
            }
            change(|s| {
                let a = &mut s.alerts;
                if let Some(m) = v["main"].as_str() {
                    if !m.is_empty() && m != DESK && !s.bots.iter().any(|b| b.id == m && !b.blocked) {
                        bail!("that bot isn't here any more");
                    }
                    a.main = m.into();
                }
                if let Some(k) = v["kind"].as_str() {
                    if !ALERTS.contains(&k) {
                        bail!("unknown kind");
                    }
                    s.usual.remove(k);
                    if v["bots"].is_array() {
                        a.kinds.insert(k.into(), picked.clone());
                    } else {
                        a.kinds.remove(k);
                    }
                }
                if let Some(on) = v["follow"].as_bool() {
                    a.follow = on;
                }
                if v["follows"].is_array() {
                    a.follows = ALERTS.iter().filter(|k| v["follows"].as_array().into_iter().flatten().any(|x| x.as_str() == Some(k))).map(|k| k.to_string()).collect();
                }
                if let Some(q) = v["quiet"].as_u64() {
                    a.quiet = q.min(24 * 60) as u32;
                }
                Ok(())
            })?;
        }
        // who answers when several hear you
        "voice" => {
            if v["answers"].as_str().is_some_and(|a| !a.is_empty() && get(a).is_none_or(|b| b.blocked)) {
                bail!("that bot isn't here any more");
            }
            change(|s| {
                if let Some(a) = v["answers"].as_str() {
                    s.answers = a.into();
                }
                if let Some(on) = v["desk_first"].as_bool() {
                    s.desk_first = on;
                }
                if let Some(on) = v["names"].as_bool() {
                    s.names = on;
                }
                Ok(())
            })?;
        }
        "updates" => change(|s| {
            if let Some(on) = v["auto"].as_bool() {
                s.auto = on;
            }
            if v["quiet"] == false {
                s.quiet = None;
            } else if let Some(q) = v["quiet"].as_array() {
                let t = |i: usize| q.get(i).and_then(|x| x.as_str()).and_then(minutes).ok_or_else(|| anyhow!("say the times like 22:00"));
                s.quiet = Some((t(0)?, t(1)?));
            }
            Ok(())
        })?,
        // a key that's lost, or might be: the old one stops at once
        "block" | "remove" => {
            known()?;
            if id == MAIN {
                bail!("the first bot can't be removed: make it a new key instead");
            }
            change(|s| {
                if v["op"] == "remove" {
                    s.bots.retain(|b| b.id != id);
                    for l in s.usual.values_mut() {
                        l.retain(|x| *x != id);
                    }
                } else if let Some(b) = s.bots.iter_mut().find(|b| b.id == id) {
                    (b.blocked, b.token, b.before) = (true, String::new(), String::new());
                }
                if s.answers == id {
                    s.answers.clear();
                }
                Ok(())
            })?;
            ADDING.lock().unwrap().take_if(|a| *a == id);
            hub().close_board(&id);
            if v["op"] == "remove" && hub().cfg().bot_pages.contains_key(&id) {
                hub().save(&json!({"bot_pages": {&id: null}}))?;
            }
            hub().send_all_pages(); // (the last one left has no idle screen, or pages of its own)
            info!("bots: {id}: its key doesn't work any more");
        }
        // over the link it has now, if it's connected; else it needs the cable
        "key" => {
            known()?;
            if id == MAIN {
                bail!("the first bot's key is changed under Setup and Connection");
            }
            let live = hub().here(&id);
            if live {
                details(&id)?; // (nothing to send it without the Wi-Fi details: its key stays as it was)
            }
            let token = crate::app::new_token();
            change(|s| {
                let b = s.bots.iter_mut().find(|b| b.id == id).context("that bot isn't here any more")?;
                b.before = if live { std::mem::take(&mut b.token) } else { String::new() };
                (b.token, b.blocked) = (token.clone(), false);
                Ok(())
            })?;
            if live {
                let mut m = details(&id)?.json(false);
                m["t"] = json!("net_set");
                hub().send_to(&id, m);
            }
        }
        // over USB: its firmware, then the details with its own key
        "usb" => {
            if known()?.blocked {
                bail!("make it a new key first");
            }
            // which board it is after all, or that it's really the chosen one, whatever it says
            let asked = DIFFERS.lock().unwrap().clone().filter(|(i, _)| *i == id).map(|(_, it)| it);
            let sure = asked.filter(|it| v["sure"] == it.as_str());
            if let Some(b) = v["board"].as_str() {
                let k = crate::boards::get(b).ok_or_else(|| anyhow!("there's no firmware for that board here"))?;
                change(|s| {
                    s.bots.iter_mut().filter(|b| b.id == id).for_each(|b| b.board = k.id.into());
                    Ok(())
                })?;
            }
            *ADDING.lock().unwrap() = Some(id.clone());
            *SURE.lock().unwrap() = sure;
            crate::app::start_job("addbot")?;
        }
        "find" => {
            let b = known()?;
            let sent = hub().send_to(&id, json!({"t": "toast", "text": format!("Here I am: {}", b.room)}));
            hub().send_to(&id, json!({"t": "beep", "kind": "done"}));
            hub().send_to(&id, json!({"t": "mood", "mood": crate::aicontrol::mood("wink"), "ms": 4000}));
            if !sent {
                bail!("{} isn't connected", b.said());
            }
        }
        // it saves its settings and starts again, or switches itself off
        "restart" | "off" => {
            let (b, off) = (known()?, v["op"] == "off");
            let live = hub().board(&id).ok_or_else(|| anyhow!("{} isn't connected", b.said()))?;
            if hub().busy() {
                bail!("something is being installed: wait until it has finished");
            }
            if !live["settings"]["uid"].is_string() {
                bail!("{} needs its new firmware first: update it, then try again", b.said());
            }
            if off && live["settings"]["parts"]["power"] != true {
                bail!("{} can't switch itself off: unplug it instead", b.said());
            }
            if !hub().send_plain(&id, json!({"t": "power", "do": if off { "off" } else { "restart" }})) {
                bail!("{} isn't connected", b.said());
            }
            info!("bots: {id}: asked to {}", if off { "switch off" } else { "restart" });
            PLANNED.lock().unwrap().get_or_insert_default().insert(id, (off, Instant::now()));
        }
        "update" => {
            FAILED.lock().unwrap().take();
            crate::app::start_job("fw")?;
        }
        _ => bail!("unknown change"),
    }
    crate::notes::again();
    crate::day::poke();
    hub().event(json!({"k": "state"}));
    Ok(state())
}

/// The Wi-Fi and PC details for this bot, with its own key.
fn details(id: &str) -> Result<crate::provision::NetRec> {
    let mut r = crate::app::saved_net();
    if r.ssid.is_empty() {
        bail!("fill in the Wi-Fi details under Setup and Connection first");
    }
    r.token = get(id).map(|b| b.token).filter(|t| !t.is_empty()).ok_or_else(|| anyhow!("that bot has no key"))?;
    Ok(r)
}

/// Set up the bot on the USB cable as the one being added.
pub async fn set_up() -> Result<String> {
    let id = ADDING.lock().unwrap().clone().ok_or_else(|| anyhow!("say which bot it is first"))?;
    let sure = SURE.lock().unwrap().take();
    DIFFERS.lock().unwrap().take();
    let rec = details(&id)?;
    hub().log("looking for the new bot on a USB cable...");
    let ports = tokio::task::spawn_blocking(crate::provision::board_ports).await?;
    let port = match ports.as_slice() {
        [] => bail!("no bot on a USB cable: plug the new one into this PC and try again"),
        [p] => p.clone(),
        _ => bail!("more than one is plugged in: leave only the new bot on the cable"),
    };
    let (room, board) = get(&id).map(|b| (b.room, b.board)).unwrap_or_default();
    let board = match board.as_str() {
        "" => crate::boards::usual(), // (added before there was a choice)
        b => crate::boards::get(b).ok_or_else(|| anyhow!("there's no firmware here for the board that was chosen ({b}): update DeskBudai, or remove this bot and add it again"))?,
    };
    // (it stops there if that's a bot in use already: it would turn into the new one)
    crate::app::flash_new(port, rec, board, sure).await?;
    hub().log("waiting for it to connect...");
    for _ in 0..90 {
        if hub().here(&id) {
            ADDING.lock().unwrap().take();
            return Ok(format!("the {room} bot is connected"));
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    bail!("the new bot has its details, but hasn't connected yet: check its screen or light, and that the Wi-Fi reaches it")
}

// ------------------------------------------------------------ comings and goings ---

pub fn arrived(id: &str) {
    if let Some(a) = AWAY.lock().unwrap().as_mut() {
        a.remove(id);
    }
    // (back already, though its old link never ended: the next drop is a real one)
    if let Some(p) = PLANNED.lock().unwrap().as_mut() {
        p.remove(id);
    }
}
/// Its link ended.
pub fn left(id: &str) {
    // (switched off from the app: that's not going missing. Nor is a restart a dropped connection)
    let planned = PLANNED.lock().unwrap().as_mut().and_then(|p| p.remove(id)).filter(|(_, t)| t.elapsed() < Duration::from_secs(120)).map(|(off, _)| off);
    if planned != Some(true) {
        AWAY.lock().unwrap().get_or_insert_default().insert(id.into(), Away { since: Instant::now(), shown: if planned.is_some() { RESTARTS } else { GONE } });
    }
    let now = crate::usage::now();
    let _ = change(|s| {
        if let Some(b) = s.bots.iter_mut().find(|b| b.id == id) {
            b.seen = now;
            b.drops.retain(|t| now - t < 7 * 86400);
            if planned.is_none() && b.drops.len() < 500 {
                b.drops.push(now);
            }
        }
        Ok(())
    });
}
/// It said which firmware it's on, and its board, if there's firmware for that here.
pub fn on_version(id: &str, v: &str, uid: &str, board: Option<&Kind>) {
    let v: String = v.chars().take(20).collect();
    // (only what an address is made of)
    let uid: String = uid.chars().filter(|c| c.is_ascii_hexdigit() || *c == ':').take(17).collect();
    if get(id).is_some_and(|b| b.version != v || b.uid != uid || board.is_some_and(|k| b.board != k.id)) {
        let _ = change(|s| {
            s.bots.iter_mut().filter(|b| b.id == id).for_each(|b| {
                (b.version, b.uid, b.seen) = (v.clone(), uid.clone(), crate::usage::now());
                if let Some(k) = board {
                    b.board = k.id.into();
                }
            });
            Ok(())
        });
    }
}

/// Bots that have been here since the start and aren't now, and since when.
static AWAY: Mutex<Option<HashMap<String, Away>>> = Mutex::new(None);
#[derive(Clone, Copy)]
struct Away {
    since: Instant,
    /// shown as offline after this long
    shown: Duration,
}
impl Away {
    /// Time to show it as offline (once), and time to warn that it has gone missing (once).
    fn due(&self, now: Instant, shown: bool, warned: bool) -> (bool, bool) {
        let t = now.saturating_duration_since(self.since);
        (!shown && t >= self.shown, !warned && t > MISSING)
    }
}
/// Asked from the app to switch off (true) or restart, and when.
static PLANNED: Mutex<Option<HashMap<String, (bool, Instant)>>> = Mutex::new(None);
/// The bot being updated now.
static UPDATING: Mutex<Option<String>> = Mutex::new(None);
/// Bots an update failed on, and the version: not tried again by itself.
static FAILED: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// Which bots need new firmware and can take it over Wi-Fi now, the first one first.
pub fn behind() -> Vec<String> {
    let Some(want) = crate::app::fw_target() else { return vec![] };
    all()
        .into_iter()
        .filter(|b| {
            hub().board(&b.id).is_some_and(|l| l["settings"]["ota"] == true && crate::boards::of(&l["settings"]).is_some() && l["settings"]["version"].as_str().is_some_and(|v| v != want))
        })
        .map(|b| b.id)
        .collect()
}
/// Update Bots, in the app: every bot that's connected and behind, over Wi-Fi. Says why when there's nothing to do.
pub async fn update_asked() -> Result<String> {
    // (asked for by hand, so one that failed before is tried again)
    FAILED.lock().unwrap().take();
    if behind().is_empty() {
        let live: Vec<Value> = ids().iter().filter_map(|id| hub().board(id)).collect();
        if live.is_empty() {
            bail!("no bot is connected");
        }
        if live.iter().any(|l| l["settings"]["ota"] != true) {
            bail!("a bot here can't take wireless updates yet: update it over USB once");
        }
        bail!("every bot that's connected is up to date");
    }
    update_all().await
}
/// Update these one at a time, the first as a trial for the others: the next only starts when the one before is back on the
/// new version and has stayed for a minute. A failure stops the rest.
pub async fn update_all() -> Result<String> {
    let l = behind();
    if l.is_empty() {
        bail!("no bot that's connected needs an update");
    }
    // the firmware for the board of the one before: the next often has the same
    let mut made = None;
    let want = crate::app::fw_target();
    let room = |id: &str| get(id).map(|b| b.said()).unwrap_or_default();
    let mut done = vec![];
    for (i, id) in l.iter().enumerate() {
        hub().log(format!("updating {} ({} of {})", room(id), i + 1, l.len()));
        *UPDATING.lock().unwrap() = Some(id.clone());
        hub().event(json!({"k": "state"}));
        let r = async {
            let board = said_board(id).await?;
            if made.as_ref().is_none_or(|(b, _, _)| *b != board) {
                let (want, image) = crate::app::fw_image(board).await?;
                made = Some((board, want, image));
            }
            let (_, want, image) = made.as_ref().expect("just made");
            crate::app::ota_to(id, board, want, image).await?;
            if i + 1 < l.len() {
                hub().log("it's back: waiting a minute to see that it stays, before the next one");
                settled(id).await?;
            }
            anyhow::Ok(())
        }
        .await;
        UPDATING.lock().unwrap().take();
        if let Err(e) = r {
            FAILED.lock().unwrap().get_or_insert_default().insert(id.clone(), want.clone().unwrap_or_default());
            let rest = l.len() - i - 1;
            bail!("{}: {e:#}{}", room(id), if rest > 0 { format!(". The other {rest} {} left as they were", if rest == 1 { "bot was" } else { "bots were" }) } else { String::new() });
        }
        done.push(room(id));
    }
    Ok(format!("{} updated{}", done.join(" and "), want.map(|w| format!(" to {w}")).unwrap_or_default()))
}
/// It stays connected for a minute.
async fn settled(id: &str) -> Result<()> {
    let link = |id: &str| hub().board(id).map(|l| l["link"].clone());
    let was = link(id);
    let t0 = Instant::now();
    while t0.elapsed() < if std::env::var_os("DESKBOT_DRYRUN").is_some() { Duration::from_secs(2) } else { SETTLED } {
        tokio::time::sleep(Duration::from_millis(500)).await;
        if was.is_none() || link(id) != was {
            bail!("it took the update but didn't stay connected");
        }
    }
    Ok(())
}

fn in_quiet(q: Option<(u32, u32)>, now: u32) -> bool {
    q.is_some_and(|(a, b)| if a <= b { (a..b).contains(&now) } else { now >= a || now < b })
}

/// Tell of a bot that has gone missing, and update one that comes back on old firmware.
pub async fn watch() {
    // (shown as offline, and warned about after ten minutes)
    let (mut shown, mut warned) = (HashSet::<String>::new(), HashSet::<String>::new());
    let mut last = Instant::now();
    let mut n = 0u32;
    loop {
        tokio::time::sleep(Duration::from_secs(5)).await;
        // the PC slept: everyone was away
        if last.elapsed() > Duration::from_secs(60) {
            let now = Instant::now();
            AWAY.lock().unwrap().iter_mut().flatten().for_each(|(_, a)| a.since = now);
        }
        last = Instant::now();
        let gone: Vec<(String, Away)> = AWAY.lock().unwrap().iter().flatten().map(|(k, v)| (k.clone(), *v)).collect();
        let title = |b: &Bot| b.said().replacen('t', "T", 1);
        warned.retain(|id| gone.iter().any(|(g, _)| g == id));
        shown.retain(|id| {
            let away = gone.iter().any(|(g, _)| g == id);
            if let Some(b) = get(id).filter(|b| !away && !b.blocked && hub().here(id)) {
                let name = title(&b);
                crate::news::extra(crate::news::News::new("offline", "BOT OFFLINE", format!("{name} was away for a while\n\n{name} is back")));
            }
            away
        });
        for (id, a) in gone {
            let (show, warn) = a.due(Instant::now(), shown.contains(&id), warned.contains(&id));
            // (an update restarts it, and may take a while)
            if show && !hub().busy() && !hub().here(&id) {
                if let Some(b) = get(&id).filter(|b| !b.blocked) {
                    info!("bots: {id} is offline");
                    crate::news::tell(&[], crate::news::News::new("offline", "BOT OFFLINE", format!("{} has gone offline", title(&b))));
                }
                shown.insert(id.clone());
            }
            if warn {
                if let Some(b) = get(&id).filter(|b| b.missing && !b.blocked) {
                    warn!("bots: {id} has been away for ten minutes");
                    crate::extras::tell(&format!("{} has been away for 10 minutes", title(&b)), "wary", true);
                }
                warned.insert(id);
            }
        }
        // the rest needn't be looked at as often
        n += 1;
        if n % 4 != 0 {
            continue;
        }
        // the first bot gets its update with the app's, as before; the others follow once it has it and is well
        let (auto, quiet) = read(|s| (s.auto, s.quiet));
        let now = chrono::Local::now();
        // (the hours under Organiser, Quiet Hours, take the place of these)
        let waits = crate::quiet::updates_wait().unwrap_or_else(|| in_quiet(quiet, now.hour() * 60 + now.minute()));
        if !auto || hub().busy() || waits || !several() {
            continue;
        }
        let want = crate::app::fw_target();
        let l = behind();
        let tried = |id: &String| FAILED.lock().unwrap().as_ref().and_then(|f| f.get(id).cloned()) == want;
        let fit = |id: &String| hub().board(id).is_some_and(|b| b["for"].as_u64().unwrap_or(0) >= SETTLED.as_secs() && b["timing"] != true);
        let trial = hub().board(MAIN).is_some_and(|b| b["settings"]["version"].as_str().map(String::from) == want);
        if trial && !l.is_empty() && !l.contains(&MAIN.to_string()) && !FAILED.lock().unwrap().as_ref().is_some_and(|f| f.values().any(|v| Some(v) == want.as_ref())) && l.iter().all(|id| fit(id) && !tried(id)) {
            info!("bots: updating {} by itself", l.len());
            if let Err(e) = crate::app::start_job("fw") {
                warn!("bots: {e:#}");
            }
        }
    }
}

// ------------------------------------------------------------ a low battery ---

const LOW: u64 = 15;
/// The bots that have been said to be running low, until they're charged or plugged in.
static RAN_LOW: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// What a bot with a battery says of it: told to the Companion once each time it runs low.
pub fn battery(id: &str, m: &Value) {
    let Some(pct) = m["battery"].as_u64() else { return };
    if !low(&mut RAN_LOW.lock().unwrap(), id, pct, m["charging"] == true || m["usb"] == true) {
        return;
    }
    let name = read(|s| s.bots.iter().find(|b| b.id == id).map(|b| if b.name.is_empty() { b.room.clone() } else { b.name.clone() })).unwrap_or_default();
    crate::news::tell(&[], crate::news::News::new("battery", &format!("BATTERY LOW \u{b7} {name}"), format!("{pct}% left\nPlug it in soon")).alert());
}
/// It has just run low (and wasn't already known to have).
fn low(ran: &mut Vec<String>, id: &str, pct: u64, fed: bool) -> bool {
    if fed || pct >= LOW + 10 {
        ran.retain(|i| i != id);
        return false;
    }
    if pct > LOW || ran.iter().any(|i| i == id) {
        return false;
    }
    ran.push(id.into());
    true
}

// ------------------------------------------------------------ Security Posture ---

/// How the bots' keys and links stand: (state, note).
pub fn posture() -> (&'static str, String) {
    let l = read(|s| s.bots.clone());
    let live: Vec<&Bot> = l.iter().filter(|b| !b.blocked).collect();
    let now = crate::usage::now();
    let mut keys: Vec<&str> = live.iter().map(|b| b.token.as_str()).filter(|t| !t.is_empty()).collect();
    let first = hub().cfg().token.clone();
    keys.push(&first);
    let n = keys.len();
    keys.sort();
    keys.dedup();
    judge(&live, keys.len() == n, now)
}
fn judge(live: &[&Bot], own: bool, now: i64) -> (&'static str, String) {
    let rooms = |f: &dyn Fn(&Bot) -> bool| live.iter().filter(|b| f(b)).map(|b| b.room.clone()).collect::<Vec<_>>().join(", ");
    if !own {
        return ("bad", "Two bots share a key. Make a new key for one of them, under Bots.".into());
    }
    let old = rooms(&|b| b.id != MAIN && b.seen > 0 && now - b.seen > 30 * 86400 && !hub_here(&b.id));
    if !old.is_empty() {
        return ("warn", format!("Not seen for 30 days: {old}. If you don't have it any more, block it under Bots."));
    }
    let allow = rooms(&|b| b.id != MAIN && b.permit);
    if !allow.is_empty() {
        return ("warn", format!("Can answer Allow or Deny from another room: {allow}. Anyone near it could approve what Claude Code does."));
    }
    ("ok", if live.len() == 1 { "One bot, with its own key.".into() } else { format!("{} bots, each with its own key.", live.len()) })
}
#[cfg(not(test))]
fn hub_here(id: &str) -> bool {
    hub().here(id)
}
#[cfg(test)]
fn hub_here(_: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_missing_bot_is_shown_soon_and_warned_about_later() {
        let t0 = Instant::now();
        let at = |s| t0 + Duration::from_secs(s);
        let a = Away { since: t0, shown: GONE };
        assert_eq!(a.due(at(10), false, false), (false, false), "only a blip");
        assert_eq!(a.due(at(15), false, false), (true, false));
        assert_eq!(a.due(at(300), true, false), (false, false), "once");
        assert_eq!(a.due(at(601), true, false), (false, true));
        assert_eq!(a.due(at(900), true, true), (false, false));
        assert_eq!(Away { since: t0, shown: RESTARTS }.due(at(30), false, false), (false, false), "restarting");
    }
    fn s(l: &[&str]) -> Vec<String> {
        l.iter().map(|x| x.to_string()).collect()
    }
    #[test]
    fn a_low_battery_is_said_once() {
        let mut l = vec![];
        assert!(!low(&mut l, "a", 40, false));
        assert!(low(&mut l, "a", 15, false) && !low(&mut l, "a", 9, false), "once");
        assert!(!low(&mut l, "a", 20, false) && !low(&mut l, "a", 14, false), "a little better isn't charged");
        assert!(!low(&mut l, "a", 14, true) && low(&mut l, "a", 14, false), "plugged in, then out again");
    }
    #[test]
    fn what_it_has() {
        let mut b = Bot::default();
        assert_eq!(parts(&b, &Value::Null)["mic"], json!({"has": true, "found": false}), "older firmware: a board with everything");
        let s = json!({"parts": {"screen": true, "mic": false}});
        assert_eq!((parts(&b, &s)["screen"]["has"].clone(), parts(&b, &s)["mic"]["has"].clone()), (json!(true), json!(false)));
        b.says = [("mic".to_string(), true), ("screen".to_string(), false)].into();
        assert_eq!((parts(&b, &s)["mic"]["has"].clone(), parts(&b, &s)["screen"]["has"].clone()), (json!(true), json!(true)), "you decide only what wasn't found");
        let s = json!({"parts": {"screen": "none", "mic": true, "speaker": "maybe"}});
        assert_eq!(parts(&b, &s)["screen"], json!({"has": false, "found": false, "never": true}), "whatever you said");
        assert_eq!(parts(&b, &s)["speaker"], json!({"has": true, "found": false}));
        b.says.insert("speaker".into(), false);
        assert_eq!(parts(&b, &s)["speaker"]["has"], false);
        // Allow or Deny: only with a screen to tap, and only once it has said so
        let b = Bot::default();
        assert!(can_ask(&b, &json!({"version": "0.9.27"})) && !can_ask(&b, &Value::Null));
        assert!(!can_ask(&b, &json!({"version": "1", "parts": {"screen": "none", "touch": "none"}})) && !can_ask(&b, &json!({"version": "1", "parts": {"screen": true, "touch": false}})));
        assert!(can_ask(&b, &json!({"version": "1", "parts": {"screen": true, "touch": true}})));
    }
    #[test]
    fn where_alerts_go() {
        let (known, none) = (s(&["main", "b"]), HashMap::new());
        let mut a = Alerts::default();
        assert!(route(&a, &none, "task", None, &known).is_empty(), "every bot to start with");
        a.main = "b".into();
        assert_eq!(route(&a, &none, "task", None, &known), s(&["b"]));
        a.kinds.insert("alarm".into(), s(&["main", "gone"]));
        assert_eq!(route(&a, &none, "alarm", None, &known), s(&["main"]));
        let last = |m: u64| Some(("main".to_string(), Duration::from_secs(m * 60)));
        assert_eq!(route(&a, &none, "task", last(1), &known), s(&["b"]));
        a.follow = true;
        assert_eq!(route(&a, &none, "task", last(1), &known), s(&["main"]));
        assert_eq!(route(&a, &none, "task", last(121), &known), s(&["b"]));
    }
    #[test]
    fn who_its_for() {
        let known = s(&["main", "k", "b"]);
        assert!(is_for(&[], "k", &known) && is_for(&[], DESK, &known));
        assert!(is_for(&s(&["k"]), "k", &known) && !is_for(&s(&["k"]), "b", &known) && !is_for(&s(&["k"]), DESK, &known));
        assert!(is_for(&s(&["gone"]), "b", &known), "a bot that's gone doesn't hide things");
        assert!(overlap(&[], &s(&["k"])) && overlap(&s(&["k", "b"]), &s(&["b"])) && !overlap(&s(&["k"]), &s(&["b"])));
    }
    #[test]
    fn idle_screens_stay_with_their_page() {
        // moved, renamed, gone, and a page that isn't one of buttons
        assert_eq!(same_page("p0", &["Media", "Work"], &["Work", "Media"]), "p1");
        assert_eq!(same_page("p1", &["Media", "Work"], &["Media", "Office"]), "p1");
        assert_eq!(same_page("p0", &["Media", "Work"], &["Work"]), "face");
        assert_eq!(same_page("p1", &["Media", "Work"], &["Work"]), "p0");
        assert_eq!(same_page("p1", &["A", "A"], &["A", "A"]), "p1");
        assert_eq!(same_page("stats", &["Media"], &[]), "stats");
        assert_eq!(same_page("p7", &["Media"], &["Media"]), "face");
        // the shared one on a bot with its own pages
        assert_eq!(same_page_in("p0", &["Media"], &["Lights", "Media"]), "p1");
        assert_eq!(same_page_in("p0", &["Media"], &["Lights"]), "face");
        assert_eq!(same_page_in("turns", &["Media"], &[]), "turns");
    }
    #[test]
    fn may() {
        let b = Bot::default();
        assert!(!may_have(&b, &json!({"t": "permit", "on": true})) && may_have(&b, &json!({"t": "permit", "on": false})) && may_have(&b, &json!({"t": "board"})));
        let shy = Bot { private: false, playing: false, ..b };
        assert!(["board", "note", "knock", "cc", "usage"].iter().all(|t| !may_have(&shy, &json!({"t": t}))));
        let git = json!({"t": "toast", "private": true, "text": "acme: build failed"});
        assert!(!may_have(&shy, &git) && may_have(&Bot::default(), &git) && may_have(&shy, &json!({"t": "toast", "text": "Hello"})));
        assert!(!may_have(&shy, &json!({"t": "np", "on": true})) && may_have(&shy, &json!({"t": "timer"})) && may_have(&Bot::main(), &json!({"t": "permit", "on": true})));
    }
    #[test]
    fn loudest_answers() {
        let t = Instant::now();
        let h = |n: u64, who: &str, ms: u64, loud: f32, woke: Option<bool>| Heard { n, who: who.into(), at: t + Duration::from_millis(ms), loud, woke, answers: false };
        let mut l = vec![h(1, "main", 0, 200.0, Some(true)), h(2, "k", 120, 900.0, None), h(3, DESK, 100, 9000.0, None)];
        assert_eq!(standing(&l, 1, ""), None, "the louder one is still being checked");
        l[1].woke = Some(true);
        assert_eq!((standing(&l, 1, ""), standing(&l, 2, "")), (Some(false), Some(true)));
        l[1].woke = Some(false);
        assert_eq!(standing(&l, 1, ""), Some(true), "it was something else");
        l[1] = h(2, "k", 5000, 900.0, Some(true));
        assert_eq!(standing(&l, 1, ""), Some(true), "said later");
        // the one that's to answer does, however loud; when it hasn't heard it, the clearest does
        l[1] = h(2, "k", 10, 900.0, Some(true));
        assert_eq!((standing(&l, 1, "main"), standing(&l, 2, "main"), standing(&l, 2, "b")), (Some(true), Some(false), Some(true)));
        // just as loud: one of them, not both and not neither
        l[1] = h(2, "k", 10, 200.0, Some(true));
        assert_eq!([standing(&l, 1, ""), standing(&l, 2, "")].iter().filter(|x| **x == Some(true)).count(), 1);
        // one had waited long enough and is answering: the louder one, checked late, doesn't as well
        let mut l = vec![h(1, "main", 0, 100.0, Some(true)), h(2, "b", 100, 300.0, Some(true))];
        assert_eq!(standing(&l, 2, ""), Some(true));
        l[0].answers = true;
        assert_eq!(standing(&l, 2, ""), Some(false));
    }
    #[test]
    fn louder_is_louder() {
        let tone = |v: i16| (0..16000).flat_map(|i| (if i % 2 == 0 { v } else { -v }).to_le_bytes()).chain([0u8; 6400]).collect::<Vec<u8>>();
        assert!(loudness(&tone(4000)) > loudness(&tone(1500)) && loudness(&[]) == 0.0);
    }
    #[test]
    fn quiet_hours() {
        assert!(in_quiet(Some((1320, 420)), 1400) && in_quiet(Some((1320, 420)), 10) && !in_quiet(Some((1320, 420)), 600) && in_quiet(Some((60, 120)), 60) && !in_quiet(None, 0));
        assert_eq!((minutes("22:00"), minutes("24:00"), clock(425)), (Some(1320), None, "07:05".into()));
    }
    #[test]
    fn stands() {
        let (a, mut b) = (Bot::main(), Bot { id: "k".into(), room: "Kitchen".into(), seen: 1, ..Bot::default() });
        assert_eq!(judge(&[&a], true, 9).0, "ok");
        assert_eq!(judge(&[&a, &b], false, 9).0, "bad");
        assert!(judge(&[&a, &b], true, 40 * 86400).1.contains("Kitchen"));
        b.permit = true;
        assert_eq!(judge(&[&a, &b], true, 9).0, "warn");
    }

    #[test]
    fn which_ais_are_ticked() {
        let l = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let mut b = Bot { id: "b1".into(), ..Bot::default() };
        assert_eq!(ticked(&b, "claude"), ["claude"]);
        // the usual one goes first, and follows a change of the usual
        tick(&mut b, &l(&["gemini", ""]), "claude");
        assert_eq!((ticked(&b, "claude"), ticked(&b, "gemini")), (l(&["claude", "gemini"]), l(&["gemini"])));
        // without it, the first that's ticked; and one that goes first stays so while others come and go
        tick(&mut b, &l(&["gemini", "grok"]), "claude");
        assert_eq!(ticked(&b, "claude"), ["gemini", "grok"]);
        tick(&mut b, &l(&["chatgpt", "gemini"]), "claude");
        assert_eq!(ticked(&b, "claude"), ["gemini", "chatgpt"]);
        // the usual one ticked again goes back to the front
        tick(&mut b, &l(&["chatgpt", "gemini", ""]), "claude");
        assert_eq!(ticked(&b, "claude"), ["claude", "chatgpt", "gemini"]);
        // "use Grok": the others stay, unless there was only one
        let from = std::mem::replace(&mut b.ai, "grok".into());
        go_first(&mut b.also, &from, "grok");
        assert_eq!(ticked(&b, "claude"), ["grok", "claude", "chatgpt", "gemini"]);
        tick(&mut b, &l(&["grok", "", "chatgpt"]), "claude");
        assert_eq!(ticked(&b, "claude"), ["grok", "claude", "chatgpt"]);
        let mut one = vec![];
        go_first(&mut one, "claude", "grok");
        assert!(one.is_empty());
        // on the first bot the usual one is always there, and first
        let mut m = Bot::main();
        tick(&mut m, &l(&["gemini"]), "claude");
        assert_eq!(ticked(&m, "claude"), ["claude", "gemini"]);
        go_first(&mut m.also, "claude", "grok");
        assert_eq!(ticked(&m, "grok"), ["grok", "claude", "gemini"]);
    }
}
