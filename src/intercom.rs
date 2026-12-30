//! Intercom: announcements to the house, and messages, voice notes and alerts between people who have paired. People are the
//! profiles on this PC, and on other DeskBudai PCs on the home network (`intercom_net.rs` is the way to those).
//!
//! Both of a pair say OK, and each says what the other may send: that's checked here, where it arrives. What's sent stays with
//! the sender until the other person can be given it, for a day at most. Everything is in one file for the whole PC, which
//! Windows encrypts, because only one profile's bridge runs at a time: `me` is always whose it is, and nothing here takes `me`
//! from a page or a device.
//!
//! What a device shows is worked out from that (`card`), and it's told when that changes (`tell`). A device only says which
//! button was tapped. Nothing said or written here goes to the AI or the log.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

use crate::app::hub;
use crate::bots::{self, DESK};
use crate::{companions, intercom_net, profiles, speech};

pub const RATE: u32 = 16_000;
/// The longest voice note, in seconds.
pub const LONGEST: usize = 30;
pub const MOST_AUDIO: usize = LONGEST * RATE as usize * 2;
const MOST_TEXT: usize = 500;
const MOST_ANNOUNCED: usize = 200;
const DAY: i64 = 86_400;
/// An announcement is up this long, and a request to pair waits this long.
const ANNOUNCED: i64 = 60;
/// A recording or a reply that's been left alone for this long is put away: it would keep everything else off that bot.
const LEFT: i64 = 60;
const ASKING: i64 = 600;
/// Kept for each person.
const KEPT: usize = 200;
const MOST_PAIRS: usize = 24;
const REPLIES: [&str; 3] = ["OK", "On my way", "Busy"];

mod films;
mod sendto;
pub use sendto::{not_a_group, place_moved};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Allow {
    announce: bool,
    messages: bool,
    notes: bool,
    alerts: bool,
}
impl Default for Allow {
    fn default() -> Self {
        Allow { announce: false, messages: true, notes: true, alerts: false }
    }
}
impl Allow {
    fn takes(&self, kind: &str) -> bool {
        match kind {
            "announce" => self.announce,
            "message" => self.messages,
            "note" => self.notes,
            "alert" => self.alerts,
            _ => false,
        }
    }
}

/// One profile's own settings.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Mine {
    on: bool,
    /// where messages appear: "" the Default Bot, "all" (every Companion too), "desk" (the Main Companion), a bot's id, or
    /// "desk:" and a Companion's id for that one, whichever is the main one
    show: String,
    /// alerts come through meetings and focus time
    through: bool,
    /// its bots may connect for this while somebody else is signed in
    reach: bool,
    /// voice notes are kept: "" until played, "day", "week"
    keep: String,
    /// Send To, as last chosen (sendto.rs); empty: The Whole House
    to: Vec<String>,
    groups: Vec<sendto::Group>,
}

/// Somebody paired with, or about to be. Two people on this PC each have their own, with the same id.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Pair {
    pub id: String,
    pub me: String,
    /// which PC they're on ("": this one), which profile there, and what they're called
    pub pc: String,
    pub them: String,
    pub name: String,
    /// what opens the link between the two PCs
    pub key: String,
    pub addr: String,
    code: String,
    /// I asked, not they
    asked: bool,
    i_ok: bool,
    they_ok: bool,
    at: i64,
    /// what they may send me
    allow: Allow,
    bots: u32,
}
impl Pair {
    fn ready(&self) -> bool {
        self.i_ok && self.they_ok
    }
    fn shown_code(&self) -> String {
        format!("{} {}", self.code.get(..3).unwrap_or(""), self.code.get(3..).unwrap_or(""))
    }
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Msg {
    id: String,
    pair: String,
    me: String,
    /// I sent it
    mine: bool,
    /// "message", "note" or "alert"
    kind: String,
    text: String,
    secs: u32,
    wave: Vec<u8>,
    at: i64,
    /// mine: it has reached them, and they've seen it. Theirs: I've seen it
    there: bool,
    seen: bool,
    /// mine: a day went by and they weren't there
    lost: bool,
    /// theirs: put off, or came while it was quiet
    later: bool,
    /// theirs: seen, and they haven't been told yet
    owed: bool,
    /// the recording is still here
    audio: bool,
    played: bool,
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Store {
    /// this PC's own name for other PCs: a random number
    pc: String,
    people: BTreeMap<String, Mine>,
    pairs: Vec<Pair>,
    msgs: Vec<Msg>,
}
impl Store {
    fn mine(&self, me: &str) -> Mine {
        self.people.get(me).cloned().unwrap_or_default()
    }
    fn pair(&self, me: &str, id: &str) -> Option<&Pair> {
        self.pairs.iter().find(|p| p.me == me && p.id == id)
    }
    fn drop_pair(&mut self, me: &str, id: &str) {
        self.pairs.retain(|p| !(p.me == me && p.id == id));
        for m in self.msgs.iter().filter(|m| m.me == me && m.pair == id && m.audio) {
            let _ = std::fs::remove_file(audio_file(me, &m.id));
        }
        self.msgs.retain(|m| !(m.me == me && m.pair == id));
    }
}

static STORE: Mutex<Option<Store>> = Mutex::new(None);

fn file() -> PathBuf {
    profiles::root().join("deskbot_intercom.json")
}
/// `id` is one of ours, or was checked by `good_id` as it came in.
fn audio_file(me: &str, id: &str) -> PathBuf {
    profiles::root().join("intercom").join(format!("{id}-{me}.bin"))
}
fn good_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn new_id() -> String {
    crate::login::random_hex()[..32].to_string()
}
fn now() -> i64 {
    crate::usage::now()
}

/// Look, or change it and save what's changed. A change that can't be saved isn't made.
fn with<T>(f: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
    let mut g = STORE.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        let mut s: Store = crate::seal::load(&file()).context("the Intercom's file")?;
        if s.pc.is_empty() {
            s.pc = new_id();
        }
        *g = Some(s);
    }
    let s = g.as_mut().expect("just read");
    let was = s.clone();
    let r = f(s);
    if r.is_err() {
        *s = was;
    } else if *s != was
        && let Err(e) = crate::seal::write(&file(), s)
    {
        *s = was;
        return Err(e.context("that couldn't be saved on the PC"));
    }
    r
}
fn read<T: Default>(f: impl FnOnce(&Store) -> T) -> T {
    let g = STORE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = &*g {
        return f(s);
    }
    drop(g);
    match with(|s| Ok(s.clone())) {
        Ok(s) => f(&s),
        Err(e) => {
            crate::link::warn_seldom("intercom", format_args!("{e:#}"));
            T::default()
        }
    }
}

/// Whose bridge this is.
fn me() -> String {
    profiles::running().into()
}
fn on(who: &str) -> bool {
    read(|s| s.mine(who).on)
}
pub fn pc_id() -> String {
    read(|s| s.pc.clone())
}
/// Somebody on this PC uses it: only then does it answer other PCs.
pub fn in_use() -> bool {
    read(|s| s.people.values().any(|m| m.on))
}
/// The keys other PCs may open a link with, and whose pair each is.
pub fn keys() -> Vec<(String, String, String)> {
    let t = now();
    read(|s| s.pairs.iter().filter(|p| !p.pc.is_empty() && !p.key.is_empty() && s.mine(&p.me).on && (p.ready() || t - p.at < ASKING)).map(|p| (p.key.clone(), p.me.clone(), p.id.clone())).collect())
}
/// Bots of people who aren't signed in and still want to be reached: their keys, whose they are, and which.
pub fn away_keys() -> Vec<(String, String, String)> {
    let active = me();
    let who: Vec<String> = read(|s| s.people.iter().filter(|(id, m)| **id != active && m.on && m.reach).map(|(id, _)| id.clone()).collect());
    who.into_iter().filter_map(|id| Some((profiles::folder_of(&id)?, id))).flat_map(|(dir, id)| bots::keys_in(&dir).into_iter().map(move |(token, bot)| (token, id.clone(), bot))).collect()
}
/// Those other PCs can find: who has it on.
pub fn to_be_found() -> Vec<(String, String)> {
    let all = profiles::people();
    read(|s| all.into_iter().filter(|(id, _)| s.mine(id).on).collect())
}

// ------------------------------------------------------------------- devices ---

/// What a device is in the middle of.
#[derive(Clone, PartialEq)]
enum Mode {
    /// answering this message
    Reply(String),
    /// recording for this pair
    Rec(String),
    /// this voice note has been played
    Heard(String),
    /// this one is waiting: they aren't there
    Away(String),
}
struct Announced {
    id: String,
    /// the screen it was asked on
    by: Option<String>,
    me: String,
    from: String,
    text: String,
    until: i64,
    /// only on these (a room was named); empty: on all of them
    on: Vec<String>,
}
/// A bot of somebody who isn't signed in, connected for this only.
struct Guest {
    n: u64,
    who: String,
    dev: String,
    tx: mpsc::UnboundedSender<Message>,
}
#[derive(Default)]
struct State {
    /// those whose program knows about this
    can: HashSet<String>,
    /// what each was last told, its number, and what it's about
    told: HashMap<String, (Value, u64, String)>,
    n: u64,
    modes: HashMap<String, (Mode, i64)>,
    heard: HashMap<String, Vec<i16>>,
    announced: Vec<Announced>,
    /// "Paired With Sam", until then
    news: Vec<(String, String, i64)>,
    /// a pair's card that was put away on a device
    hidden: HashSet<(String, String)>,
    guests: Vec<Guest>,
    playing: HashMap<String, tokio::task::JoinHandle<()>>,
    /// when each pair last sent something
    rate: HashMap<String, Vec<Instant>>,
    /// PCs whose request was turned down: they don't get to ask again for a while
    refused: Vec<(std::net::IpAddr, Instant)>,
    /// the Main Companion's window and all that are connected, when cards were last given out
    desks: (Option<String>, Vec<String>),
    /// each Companion's view, as it was last told, and who is open there and since something was last done
    views: HashMap<String, Value>,
    open: HashMap<String, (String, i64)>,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);
fn st<T>(f: impl FnOnce(&mut State) -> T) -> T {
    f(STATE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}

/// What goes before the id of a Companion's window, as a device here, when it isn't the main one's: that's just "desk".
const OTHER: &str = "desk:";
/// One of the Companions.
fn is_desk(dev: &str) -> bool {
    dev == DESK || dev.starts_with(OTHER)
}
/// The window with this Companion's box, which is another's in a group.
fn window_of(id: &str) -> String {
    companions::host_of(id).unwrap_or_else(|| id.into())
}
fn device(id: &str) -> String {
    if !companions::is(id) {
        return id.into();
    }
    let w = window_of(id);
    if hub().box_desk().is_none_or(|m| m == w) { DESK.into() } else { format!("{OTHER}{w}") }
}
/// Whose device this is. (Ids never have a "/" in them.)
fn whose(dev: &str) -> String {
    dev.split_once('/').map_or_else(me, |(w, _)| w.to_string())
}
fn way_to(dev: &str) -> Option<mpsc::UnboundedSender<Message>> {
    if is_desk(dev) {
        return hub().desk_way(&at_hand(dev));
    }
    if dev.contains('/') { st(|s| s.guests.iter().find(|g| g.dev == dev).map(|g| g.tx.clone())) } else { hub().way_to(dev) }
}
fn send_to(dev: &str, v: Value) -> bool {
    // (what a bot may have is checked on the way)
    if !is_desk(dev) && !dev.contains('/') {
        return hub().send_to(dev, v);
    }
    way_to(dev).is_some_and(|tx| tx.send(Message::text(v.to_string())).is_ok())
}
/// Your own alarms may ring in a meeting: the same switch as for urgent messages.
pub fn alarms_too() -> bool {
    let who = me();
    read(|s| { let m = s.mine(&who); m.on && m.through })
}
fn quiet() -> bool {
    crate::meeting::hushed() || crate::studio::on()
}

/// Quiet hours on this device. (Another person's, on one of their bots, are theirs: not looked at here.)
fn hours(dev: &str) -> bool {
    !dev.contains('/') && crate::quiet::holds(&at_hand(dev), "intercom")
}
fn at_hand(dev: &str) -> String {
    if dev == DESK { hub().box_desk().unwrap_or_else(|| DESK.into()) } else { dev.strip_prefix(OTHER).unwrap_or(dev).into() }
}
/// Nothing but an urgent message comes up on it now.
fn still(dev: &str) -> bool {
    quiet() || hours(dev)
}
/// May an urgent message? `through`: this person lets them through a meeting.
fn may_alert(dev: &str, through: bool) -> bool {
    (!quiet() || through) && (dev.contains('/') || crate::quiet::heard(&at_hand(dev), "urgent"))
}
/// It's quiet on all of a person's devices.
fn all_still(who: &str) -> bool {
    let l = reach(who);
    quiet() || !l.is_empty() && l.iter().all(|d| hours(d))
}

/// A person's devices that are on and can show this, with only the main one of the Companions. `house`: for an announcement, which is no secret.
fn devices(who: &str, house: bool) -> Vec<String> {
    let can = st(|s| s.can.clone());
    if who != me() {
        return st(|s| s.guests.iter().filter(|g| g.who == who).map(|g| g.dev.clone()).collect());
    }
    let mut l: Vec<String> = bots::all().into_iter().filter(|b| (house || b.private && bots::has_screen(&b.id)) && can.contains(&b.id) && hub().here(&b.id)).map(|b| b.id).collect();
    if hub().box_desk().is_some_and(|w| can.contains(&w)) {
        l.push(DESK.into());
    }
    l
}
/// The other Companions' windows: nothing comes up on them unless they're chosen, or all of this person's bots are.
fn others(who: &str) -> Vec<String> {
    if who != me() {
        return vec![];
    }
    let (can, main) = (st(|s| s.can.clone()), hub().box_desk());
    let mut l: Vec<String> = hub().desk_ids().iter().map(|id| window_of(id)).filter(|w| can.contains(w) && Some(w) != main.as_ref()).map(|w| format!("{OTHER}{w}")).collect();
    l.sort();
    l.dedup();
    l
}
/// Where an announcement to everyone comes up: every bot, the Main Companion, and those others that messages come up on.
fn reach(who: &str) -> Vec<String> {
    let mut l = devices(who, true);
    l.extend(places(who).into_iter().filter(|d| d.starts_with(OTHER)));
    l
}
/// Where messages appear: as chosen, or while none of those is on, anywhere they can.
fn places(who: &str) -> Vec<String> {
    let all = devices(who, false);
    if who != me() {
        return all;
    }
    let show = read(|s| s.mine(who).show);
    let want = match show.as_str() {
        "" => bots::dest("message", &[]),
        "all" => vec![],
        one => vec![one.strip_prefix(OTHER).map_or_else(|| one.to_string(), device)],
    };
    chosen(all, others(who), &want, show == "all")
}
/// `want`: these; none named: all but the other Companions, which `every` brings in too.
fn chosen(all: Vec<String>, others: Vec<String>, want: &[String], every: bool) -> Vec<String> {
    let mut l: Vec<String> = all.iter().filter(|d| want.is_empty() || want.contains(d)).cloned().collect();
    l.extend(others.into_iter().filter(|d| every || want.contains(d)));
    if l.is_empty() { all } else { l }
}
/// The Companions are all on one PC: what's heard there comes from one of them, the main one if it's among these.
fn one_on_pc(l: Vec<String>) -> Vec<String> {
    let one = l.iter().find(|d| *d == DESK).or(l.iter().find(|d| is_desk(d))).cloned();
    l.into_iter().filter(|d| !is_desk(d) || Some(d) == one.as_ref()).collect()
}
/// The Companions have changed (one came or went, another is the main one, or they've joined up): their cards are given out afresh.
fn desks_changed(always: bool) {
    let mut ids = hub().desk_ids();
    ids.sort();
    let now = (hub().box_desk(), ids);
    let was = st(|s| {
        if !always && s.desks == now {
            return false;
        }
        s.desks = now;
        s.told.retain(|d, _| !is_desk(d));
        true
    });
    if was {
        hub().send_desks(json!({"t": "card", "n": 0}));
    }
}

/// `can`: it knows about this; `films`: and has the animations.
pub fn arrived(id: &str, can: bool, films: bool) {
    films::arrived(id, films);
    let dev = device(id);
    st(|s| {
        s.told.remove(&dev);
        s.modes.remove(&dev);
        s.views.remove(id);
        if can { s.can.insert(id.into()) } else { s.can.remove(id) }
    });
    if is_desk(&dev) {
        desks_changed(true);
    }
    tell();
}
pub fn left(id: &str) {
    // (it has gone from the list already: was it the main one?)
    let dev = if !companions::is(id) { id.to_string() } else if st(|s| s.desks.0.as_deref() == Some(id)) { DESK.into() } else { format!("{OTHER}{id}") };
    st(|s| {
        s.told.remove(&dev);
        s.modes.remove(&dev);
        s.heard.remove(&dev);
        for l in [id, dev.as_str()] {
            s.heard.remove(l);
            s.views.remove(l);
            s.open.remove(l);
        }
    });
}
pub fn guest_in(n: u64, who: &str, bot: &str, films: bool, tx: mpsc::UnboundedSender<Message>) -> String {
    let dev = format!("{who}/{bot}");
    films::arrived(&dev, films);
    st(|s| {
        s.told.remove(&dev);
        s.modes.remove(&dev);
        s.guests.retain(|g| {
            if g.dev == dev {
                let _ = g.tx.send(Message::Close(None));
            }
            g.dev != dev
        });
        s.guests.push(Guest { n, who: who.into(), dev: dev.clone(), tx });
    });
    poke();
    dev
}
/// Disconnect Everything: the bots of others in the house go too.
pub fn drop_guests() {
    st(|s| s.guests.iter().for_each(|g| drop(g.tx.send(Message::Close(None)))));
}
pub fn guest_out(n: u64) {
    st(|s| s.guests.retain(|g| g.n != n));
}
/// Only while they still want to be reached.
pub fn guest_may(who: &str) -> bool {
    let m = read(|s| s.mine(who));
    m.on && m.reach && who != me() && !crate::doors::shut()
}

/// How many messages you haven't seen.
pub fn waiting() -> usize {
    let who = me();
    read(|s| if s.mine(&who).on { s.msgs.iter().filter(|m| m.me == who && !m.mine && !m.seen).count() } else { 0 })
}

/// What a backup keeps of it (backup.rs): this person's own settings and who they've paired with, not the messages.
pub fn for_backup() -> Result<Value> {
    let who = me();
    with(|s| Ok(json!({"pc": s.pc, "mine": s.people.get(&who), "pairs": s.pairs.iter().filter(|p| p.me == who && p.ready() && !p.pc.is_empty()).collect::<Vec<_>>()})))
}
/// Put that back for this person, before the bridge has begun. The other people's stay as they are.
pub fn put_back(who: &str, v: &Value) -> Result<()> {
    let mine: Option<Mine> = serde_json::from_value(v["mine"].clone()).context("the Intercom's settings")?;
    let mut pairs: Vec<Pair> = serde_json::from_value(v["pairs"].clone()).context("who you've paired with")?;
    // (ids are looked up and used as they are, so only ones that could have been made here)
    pairs.retain(|p| from_elsewhere(p));
    pairs.iter_mut().for_each(|p| p.me = who.into());
    let pc = v["pc"].as_str().filter(|p| good_id(p)).map(String::from);
    with(|s| {
        // the other PCs know this one by its number: a new PC takes the old one's, unless others here go by its own
        if let Some(pc) = pc.filter(|_| s.pairs.iter().all(|p| p.me == who || p.pc.is_empty())) {
            s.pc = pc;
        }
        if let Some(mut m) = mine {
            sendto::tidy(&mut m);
            s.people.insert(who.into(), m);
        }
        for p in pairs {
            s.pairs.retain(|x| !(x.me == who && x.id == p.id));
            s.pairs.push(p);
        }
        Ok(())
    })
}

/// One a backup may bring: with somebody on another PC. (Two people on this PC pair here, each saying yes.)
fn from_elsewhere(p: &Pair) -> bool {
    good_id(&p.id) && !p.pc.is_empty()
}

/// Tell every device what it should be showing, if that has changed.
pub fn tell() {
    desks_changed(false);
    let mut l: Vec<String> = st(|s| s.guests.iter().map(|g| g.dev.clone()).collect());
    let active = me();
    l.extend(devices(&active, true));
    l.extend(others(&active));
    let mut spots: HashMap<String, Vec<String>> = HashMap::new();
    for dev in l {
        let who = whose(&dev);
        let here = spots.entry(who.clone()).or_insert_with(|| places(&who)).contains(&dev);
        let (v, about) = card(&dev, &who, here, still(&dev), may_alert(&dev, read(|s| s.mine(&who).through))).unwrap_or((Value::Null, String::new()));
        let m = st(|s| {
            let old = s.told.get(&dev);
            if old.map_or(v.is_null(), |o| o.0 == v) {
                return None;
            }
            s.n += 1;
            let mut m = v.clone();
            if m.is_null() {
                m = json!({});
            }
            (m["t"], m["n"]) = (json!("card"), json!(s.n));
            let from = s.announced.iter().any(|a| a.id == about && a.by.as_ref() == Some(&dev));
            s.told.insert(dev.clone(), (v, s.n, about.clone()));
            Some((m, from))
        });
        if let Some((mut m, from)) = m {
            if let Some(f) = films::coming(&dev, &m, &about, from) {
                m["film"] = f;
            }
            send_to(&dev, m);
        }
    }
    tell_view();
}

fn length(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}
fn up(name: &str) -> String {
    name.to_uppercase()
}

/// Does an announcement come up here? `on`: only on these; none named: everywhere, but on another Companion only if messages do.
fn announces(dev: &str, here: bool, on: &[String]) -> bool {
    if on.is_empty() { here || !dev.starts_with(OTHER) } else { on.iter().any(|d| d == dev) }
}
/// What's on a device now, and which message or pair it's about. `here`: messages come up on it.
fn card(dev: &str, who: &str, here: bool, quiet: bool, alerts: bool) -> Option<(Value, String)> {
    // an unknown device tried to connect: that comes first, whether or not Intercom is on
    if let Some(c) = crate::doors::card().filter(|_| who == me() && !dev.starts_with(OTHER)) {
        return Some((c, "risk".into()));
    }
    let trial = films::trial(dev).filter(|_| who == me());
    let t = now();
    let (mode, news, hidden, said) = st(|s| {
        s.announced.retain(|a| a.until > t);
        s.news.retain(|n| n.2 > t);
        if s.modes.get(dev).is_some_and(|m| t - m.1 >= LEFT) {
            s.modes.remove(dev);
            s.heard.remove(dev);
        }
        (s.modes.get(dev).map(|m| m.0.clone()), s.news.iter().find(|n| n.0 == who).map(|n| n.1.clone()), s.hidden.clone(), s.announced.iter().rev().find(|a| a.me == who && announces(dev, here, &a.on)).map(|a| (a.from.clone(), a.text.clone(), a.id.clone())))
    });
    read(|s| {
        let mine = s.mine(who);
        if !mine.on {
            return None;
        }
        let name = |pair: &str| s.pair(who, pair).map(|p| p.name.clone()).unwrap_or_default();
        let msg = |id: &str| s.msgs.iter().find(|m| m.me == who && m.id == id);
        let new = |alert: bool| s.msgs.iter().find(move |m| m.me == who && !m.mine && !m.seen && !m.later && (m.kind == "alert") == alert);
        let alert = || {
            let m = new(true).filter(|_| here && alerts)?;
            Some((json!({"k": "alert", "head": format!("URGENT FROM {}", up(&name(&m.pair))), "text": m.text, "btn": [["way", "On My Way"], ["dismiss", "Dismiss"]]}), m.id.clone()))
        };
        // (it comes before everything, a recording too: that stops)
        if let Some(a) = alert() {
            return Some(a);
        }
        // (one that's being tried from the panel: whatever really comes puts an end to that)
        if let Some(c) = trial {
            return Some((c, "trial".into()));
        }
        match &mode {
            Some(Mode::Rec(pair)) if s.pair(who, pair).is_some() => {
                return Some((json!({"k": "rec", "head": format!("RECORDING FOR {}", up(&name(pair))), "max": LONGEST, "btn": [["send", "Send"], ["cancel", "Cancel"]]}), pair.clone()));
            }
            Some(Mode::Reply(id)) => {
                if let Some(m) = msg(id) {
                    // (on the PC there's the conversation box to talk to)
                    return Some((json!({"k": if is_desk(dev) { "reply" } else { "say" }, "head": format!("REPLY TO {}", up(&name(&m.pair))), "text": if is_desk(dev) { "Pick one" } else { "Pick one, or say it" }, "btn": [["r0", "OK"], ["r1", "On My Way"], ["r2", "Busy"], ["rec", "Voice Note"]]}), id.clone()));
                }
            }
            Some(Mode::Heard(id)) => {
                if let Some(m) = msg(id) {
                    return Some((json!({"k": "note", "head": format!("VOICE NOTE FROM {} \u{b7} {}", up(&name(&m.pair)), length(m.secs)), "wave": m.wave, "btn": [["reply", "Reply"], ["done", "Done"]]}), id.clone()));
                }
            }
            Some(Mode::Away(id)) => {
                if let Some(m) = msg(id).filter(|m| !m.there) {
                    return Some((json!({"k": "away", "head": format!("{} IS NOT THERE", up(&name(&m.pair))), "text": "I\u{2019}ll give it to them when they\u{2019}re back", "btn": [["fine", "OK"], ["back", "Take It Back"]]}), id.clone()));
                }
            }
            _ => {}
        }
        if here && !quiet {
            for p in s.pairs.iter().filter(|p| p.me == who && !p.ready() && t - p.at < ASKING && !hidden.contains(&(dev.to_string(), p.id.clone()))) {
                let c = |head: String, sub: &str, btn: Value| Some((json!({"k": "pair", "head": head, "text": p.shown_code(), "sub": sub, "btn": btn}), p.id.clone()));
                let ask = json!([["pok", "OK"], ["pno", "No"]]);
                match (p.asked, p.i_ok, p.they_ok) {
                    (false, false, _) => return c(format!("{} WANTS TO PAIR", up(&p.name)), "Same number on their screen?", ask),
                    // they've said OK: is it really them? The other PC can't answer that
                    (true, false, true) => return c(format!("{} SAID OK", up(&p.name)), "Same number on their screen?", ask),
                    (true, _, false) if t - p.at < ANNOUNCED => return c(format!("PAIR WITH {}?", up(&p.name)), "Sent from your app", json!([["hide", "Waiting\u{2026}"]])),
                    _ => {}
                }
            }
            if let Some(m) = new(false) {
                let from = up(&name(&m.pair));
                return Some((if m.kind == "note" {
                    json!({"k": "note", "head": format!("VOICE NOTE FROM {from} \u{b7} {}", length(m.secs)), "wave": m.wave, "btn": [["play", "Play"], ["later", "Later"]]})
                } else {
                    json!({"k": "message", "head": format!("MESSAGE FROM {from}"), "text": m.text, "btn": [["reply", "Reply"], ["done", "Done"]]})
                }, m.id.clone()));
            }
        }
        if let Some((from, text, id)) = said.filter(|_| !quiet) {
            return Some((json!({"k": "announce", "head": format!("ANNOUNCEMENT \u{b7} {}", up(&from)), "text": text}), id));
        }
        if let Some(name) = news.filter(|_| here) {
            return Some((json!({"pill": format!("Paired With {name}"), "good": true}), String::new()));
        }
        let n = s.msgs.iter().filter(|m| m.me == who && !m.mine && !m.seen).count();
        if n > 0 && here && !quiet {
            return Some((json!({"pill": format!("{n} Message{} Waiting", if n == 1 { "" } else { "s" })}), String::new()));
        }
        None
    })
}

fn mode(dev: &str, m: Option<Mode>) {
    st(|s| match m {
        Some(m) => drop(s.modes.insert(dev.into(), (m, now()))),
        None => {
            s.modes.remove(dev);
            s.heard.remove(dev);
        }
    });
}
fn has_mode(dev: &str) -> Option<Mode> {
    st(|s| s.modes.get(dev).filter(|m| now() - m.1 < LEFT).map(|m| m.0.clone()))
}

/// A button on a card was tapped.
pub async fn tap(id: &str, msg: &Value) {
    let dev = device(id);
    let b = msg["b"].as_str().unwrap_or("").to_string();
    let who = whose(&dev);
    // (a bot that mayn't show private things is sent no card with buttons, so it has none to press: not Disconnect Everything either)
    if !is_desk(&dev) && !dev.contains('/') && !bots::live(&dev).is_some_and(|b| b.private) {
        return;
    }
    let risk = matches!(b.as_str(), "disconnect" | "riskok");
    if !on(&who) && !risk {
        return;
    }
    // it was for a card that has gone since
    let Some(about) = st(|s| s.told.get(&dev).filter(|t| json!(t.1) == msg["n"]).map(|t| t.2.clone())) else { return };
    let r = if risk && about == "risk" { crate::doors::tapped(&b) } else { tapped(&dev, &who, &b, &about).await };
    if let Err(e) = r {
        send_to(&dev, json!({"t": "error", "text": format!("{e:#}")}));
    }
    // (it has put its card away: if that's still what's on, it needs it again)
    st(|s| s.told.remove(&dev));
    tell();
}
async fn tapped(dev: &str, who: &str, b: &str, about: &str) -> Result<()> {
    if about == "trial" {
        films::tried();
        return Ok(());
    }
    let from = read(|s| s.msgs.iter().find(|m| m.me == who && m.id == about).map(|m| m.pair.clone())).unwrap_or_default();
    match b {
        // the line on the face: those that were put off come up one by one
        "open" => with(|s| {
            s.msgs.iter_mut().filter(|m| m.me == who && !m.mine && !m.seen).for_each(|m| m.later = false);
            Ok(())
        })?,
        "reply" => {
            saw(who, about)?;
            mode(dev, Some(Mode::Reply(about.into())));
        }
        "done" | "dismiss" => {
            mode(dev, None);
            saw(who, about)?;
        }
        "later" => change_msg(who, about, |m| m.later = true)?,
        "play" => {
            let pcm = audio(who, about)?;
            mode(dev, Some(Mode::Heard(about.into())));
            play(dev, vec![Heard::Sound(pcm)]);
            played(who, about)?;
        }
        "way" => {
            mode(dev, None);
            saw(who, about)?;
            say_sent(dev, send(who, &from, "message", REPLIES[1], None).await?);
        }
        "r0" | "r1" | "r2" => {
            mode(dev, None);
            say_sent(dev, send(who, &from, "message", REPLIES[b[1..].parse::<usize>()?], None).await?);
        }
        "rec" if is_desk(dev) => {
            mode(dev, None);
            send_to(dev, json!({"t": "intercom_go", "id": from}));
        }
        "rec" => {
            // (a voice note that hasn't been played yet stays new)
            if !read(|s| s.msgs.iter().any(|m| m.me == who && m.id == about && m.kind == "note")) {
                saw(who, about)?;
            }
            mode(dev, Some(Mode::Rec(from)));
        }
        "cancel" | "fine" => mode(dev, None),
        "send" => {
            let Some(Mode::Rec(pair)) = has_mode(dev) else { return Ok(()) };
            let pcm = st(|s| s.heard.remove(dev)).unwrap_or_default();
            mode(dev, None);
            say_sent(dev, send(who, &pair, "note", "", Some(pcm)).await?);
        }
        // it was said instead
        "said" => {
            let Some(Mode::Reply(_)) = has_mode(dev) else { return Ok(()) };
            let pcm = st(|s| s.heard.remove(dev)).unwrap_or_default();
            let text = words_in(&pcm).await?;
            if text.split_whitespace().next().is_none() {
                bail!("I didn\u{2019}t catch that");
            }
            mode(dev, None);
            say_sent(dev, send(who, &from, "message", &text, None).await?);
        }
        "back" => {
            mode(dev, None);
            take_back(who, about)?;
        }
        "pok" => answer(who, about, true).await?,
        "pno" => answer(who, about, false).await?,
        "hide" => drop(st(|s| s.hidden.insert((dev.into(), about.into())))),
        _ => {}
    }
    Ok(())
}
/// Speech, worked out on this PC.
async fn words_in(pcm: &[i16]) -> Result<String> {
    let cfg = hub().cfg();
    if cfg.voice.stt.is_empty() {
        bail!("There\u{2019}s no speech-to-text program yet: run the setup wizard on Settings and Updates");
    }
    // (`hear`, not `transcribe`: this one is never kept)
    speech::hear(&cfg.voice, &pcm.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>(), RATE).await
}
fn say_sent(dev: &str, s: Sent) {
    if s.there {
        let t = format!("Sent to {}", s.name);
        if !films::sent(dev, &s.id, &s.kind, &t) {
            send_to(dev, json!({"t": "toast", "text": t}));
        }
    } else {
        mode(dev, Some(Mode::Away(s.id)));
    }
}

/// May this device send its microphone for a voice note, or to answer a message aloud?
pub fn wants_audio(id: &str) -> bool {
    let dev = device(id);
    // (the conversation box on the PC sends a finished one with who it's for)
    is_desk(&dev) && on(&me()) || matches!(has_mode(&dev), Some(Mode::Rec(_) | Mode::Reply(_)))
}
pub fn recorded(id: &str, pcm: Vec<u8>, rate: u32) {
    let dev = device(id);
    if !wants_audio(id) {
        return;
    }
    let pcm: Vec<i16> = crate::speech::samples(&pcm).collect();
    let mut pcm = speech::resample(&pcm, rate, RATE);
    pcm.truncate(MOST_AUDIO / 2);
    // (several Companions: each sends its own)
    st(|s| s.heard.insert(if is_desk(&dev) { id.into() } else { dev }, pcm));
}

// ------------------------------------------------------------------ messages ---

pub struct Sent {
    id: String,
    kind: String,
    name: String,
    there: bool,
}

fn change_msg(who: &str, id: &str, f: impl FnOnce(&mut Msg)) -> Result<()> {
    with(|s| {
        if let Some(m) = s.msgs.iter_mut().find(|m| m.me == who && m.id == id) {
            f(m);
        }
        Ok(())
    })
}
fn saw(who: &str, id: &str) -> Result<()> {
    change_msg(who, id, |m| {
        if !m.mine && !m.seen {
            (m.seen, m.owed, m.later) = (true, true, false);
        }
    })?;
    poke();
    Ok(())
}
fn audio(who: &str, id: &str) -> Result<Vec<i16>> {
    if !read(|s| s.msgs.iter().any(|m| m.me == who && m.id == id && m.audio)) {
        bail!("That voice note isn\u{2019}t kept any more");
    }
    use base64::Engine;
    let t: String = crate::seal::load(&audio_file(who, id)).map_err(|_| anyhow!("That voice note can\u{2019}t be read"))?;
    let b = base64::engine::general_purpose::STANDARD.decode(t)?;
    Ok(crate::speech::samples(&b).collect())
}
fn keep_audio(who: &str, id: &str, pcm: &[i16]) -> Result<()> {
    use base64::Engine;
    let f = audio_file(who, id);
    std::fs::create_dir_all(f.with_file_name(""))?;
    let b: Vec<u8> = pcm.iter().flat_map(|v| v.to_le_bytes()).collect();
    crate::seal::write(&f, &base64::engine::general_purpose::STANDARD.encode(b))
}
fn drop_audio(who: &str, id: &str) {
    if let Err(e) = std::fs::remove_file(audio_file(who, id))
        && e.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!("a voice note couldn't be deleted: {e}");
    }
}
/// It has been played, so it's seen; and gone, if that's how they're kept.
fn played(who: &str, id: &str) -> Result<()> {
    let gone = read(|s| s.mine(who).keep.is_empty());
    change_msg(who, id, |m| {
        m.played = true;
        m.audio &= !gone;
    })?;
    if gone {
        drop_audio(who, id);
    }
    saw(who, id)
}
/// Thirteen bars, 0 to 100.
fn wave(pcm: &[i16]) -> Vec<u8> {
    let peak = |c: &[i16]| c.iter().map(|v| v.unsigned_abs() as u32).max().unwrap_or(0);
    let most = peak(pcm).max(1000);
    pcm.chunks(pcm.len().div_ceil(13).max(1)).map(|c| (peak(c) * 100 / most).max(12) as u8).collect()
}
fn clean(t: &str, n: usize) -> String {
    bots::clean(&json!(crate::permit::seen(t)), n)
}

/// Send something to somebody. It waits here if they aren't there.
pub async fn send(who: &str, pair: &str, kind: &str, text: &str, pcm: Option<Vec<i16>>) -> Result<Sent> {
    let text = clean(text, MOST_TEXT);
    match &pcm {
        Some(p) if p.len() < RATE as usize / 2 => bail!("That was too short to send"),
        None if text.is_empty() => bail!("There\u{2019}s nothing to send"),
        _ => {}
    }
    if !on(who) {
        bail!("Intercom is off");
    }
    let id = new_id();
    let name = with(|s| {
        let p = s.pair(who, pair).filter(|p| p.ready()).ok_or_else(|| anyhow!("You aren\u{2019}t paired with them"))?;
        Ok(p.name.clone())
    })?;
    if let Some(p) = &pcm {
        keep_audio(who, &id, p)?;
    }
    let m = Msg {
        id: id.clone(), pair: pair.into(), me: who.into(), mine: true, kind: kind.into(), text, at: now(), audio: pcm.is_some(),
        secs: pcm.as_ref().map_or(0, |p| (p.len() as u32).div_ceil(RATE)), wave: pcm.as_ref().map(|p| wave(p)).unwrap_or_default(), ..Msg::default()
    };
    with(|s| {
        s.msgs.push(m.clone());
        // the oldest of theirs make room
        while s.msgs.iter().filter(|m| m.me == who && m.pair == pair).count() > KEPT {
            let Some(i) = s.msgs.iter().position(|m| m.me == who && m.pair == pair) else { break };
            let old = s.msgs.remove(i);
            if old.audio {
                drop_audio(who, &old.id);
            }
        }
        Ok(())
    })?;
    let there = match deliver(&m).await?.as_str() {
        "there" => true,
        w @ ("off" | "no") => {
            take_back(who, &id)?;
            if w == "off" {
                bail!("{name} has Intercom switched off");
            }
            bail!("{name} hasn\u{2019}t allowed that");
        }
        _ => false,
    };
    tell();
    Ok(Sent { id, kind: m.kind, name, there })
}
/// Give it to them. What came of it: "there", "away" (it waits), "busy" (so does this), or they won't have it: "no", "off".
async fn deliver(m: &Msg) -> Result<String> {
    let Some(p) = read(|s| s.pair(&m.me, &m.pair).cloned()) else { bail!("You aren\u{2019}t paired with them") };
    let pcm = if m.audio { Some(audio(&m.me, &m.id)?) } else { None };
    let env = json!({"k": "send", "id": m.id, "kind": m.kind, "text": m.text, "at": m.at, "film": films::going(&m.id, &m.kind, &m.text)});
    let r = post(&p, env, pcm).await.unwrap_or_default();
    if r == "there" {
        change_msg(&m.me, &m.id, |m| (m.there, m.audio) = (true, false))?;
        if m.audio {
            drop_audio(&m.me, &m.id);
        }
    }
    Ok(r)
}
/// To the other person of a pair, on this PC or theirs. The answer is one word.
async fn post(p: &Pair, mut env: Value, pcm: Option<Vec<i16>>) -> Result<String> {
    env["bots"] = json!(bot_count(&p.me));
    if p.pc.is_empty() {
        return Ok(take(&p.them, &p.id, &env, pcm).into());
    }
    let (r, addr) = intercom_net::call(p, &env, pcm).await?;
    if addr != p.addr {
        let _ = with(|s| {
            s.pairs.iter_mut().filter(|x| x.me == p.me && x.id == p.id).for_each(|x| x.addr = addr.clone());
            Ok(())
        });
    }
    Ok(r)
}
fn take_back(who: &str, id: &str) -> Result<()> {
    with(|s| {
        s.msgs.retain(|m| !(m.me == who && m.id == id && m.mine && !m.there));
        Ok(())
    })?;
    drop_audio(who, id);
    Ok(())
}
fn bot_count(who: &str) -> usize {
    rooms(who).len()
}
fn rooms(who: &str) -> Vec<String> {
    if who == me() { bots::all().into_iter().map(|b| b.room).collect() } else { profiles::folder_of(who).map(|d| bots::rooms_in(&d)).unwrap_or_default() }
}

/// Something has come from the other person of this pair, for `who`. Whoever calls this has made sure it's from them.
pub fn take(who: &str, pair: &str, env: &Value, pcm: Option<Vec<i16>>) -> &'static str {
    let r = taken(who, pair, env, pcm).unwrap_or("away");
    poke();
    r
}
/// Not more than this many in a minute.
fn too_many(what: String, most: usize) -> bool {
    st(|s| {
        let l = s.rate.entry(what).or_default();
        l.retain(|t| t.elapsed() < Duration::from_secs(60));
        l.push(Instant::now());
        l.truncate(most + 1);
        l.len() > most
    })
}
fn taken(who: &str, pair: &str, env: &Value, pcm: Option<Vec<i16>>) -> Result<&'static str> {
    let Some((mine, p)) = read(|s| s.pair(who, pair).map(|p| (s.mine(who), p.clone()))) else { return Ok("no") };
    let k = env["k"].as_str().unwrap_or("");
    if k == "no" {
        with(|s| {
            s.drop_pair(who, pair);
            Ok(())
        })?;
        return Ok("done");
    }
    if !mine.on {
        return Ok("off");
    }
    // (messages and announcements have their own limits below: this is for all the rest)
    if too_many(format!("t {who} {pair}"), 120) {
        return Ok("busy");
    }
    let n = env["bots"].as_u64().unwrap_or(0).min(99) as u32;
    if n != p.bots {
        with(|s| {
            s.pairs.iter_mut().filter(|x| x.me == who && x.id == pair).for_each(|x| x.bots = n);
            Ok(())
        })?;
    }
    if k == "ok" {
        // (said before: once is enough, or they could have it chime here without end)
        if p.they_ok {
            return Ok("done");
        }
        if now() - p.at > ASKING && !p.ready() {
            return Ok("no");
        }
        with(|s| {
            s.pairs.iter_mut().filter(|x| x.me == who && x.id == pair).for_each(|x| x.they_ok = true);
            Ok(())
        })?;
        paired(who, pair);
        chime(who, "", "");
        return Ok("done");
    }
    if !p.ready() {
        return Ok("no");
    }
    match k {
        "announce" if !p.allow.announce => Ok("no"),
        "announce" if too_many(format!("a {who} {pair}"), 6) => Ok("busy"),
        "announce" => {
            let text = clean(env["text"].as_str().unwrap_or(""), MOST_ANNOUNCED);
            // it's quiet here, or nothing's on: it's there to read afterwards
            if !text.is_empty() && (all_still(who) || reach(who).is_empty()) {
                put(Msg { id: new_id(), pair: pair.into(), me: who.into(), kind: "message".into(), text: format!("Announcement: {text}"), at: now(), there: true, later: true, ..Msg::default() })?;
                return Ok("later");
            }
            announced(who, &p.name, &text, &[], &env["film"]);
            Ok("there")
        }
        "send" => {
            let (id, kind) = (env["id"].as_str().unwrap_or(""), env["kind"].as_str().unwrap_or(""));
            if !good_id(id) || !p.allow.takes(kind) || kind == "announce" {
                return Ok("no");
            }
            // (it came, and the answer was lost on the way)
            if read(|s| s.msgs.iter().any(|m| m.me == who && m.id == id)) {
                return Ok("there");
            }
            if places(who).is_empty() {
                return Ok("away");
            }
            if too_many(format!("m {who} {pair}"), 20) {
                return Ok("busy");
            }
            let pcm = pcm.filter(|_| kind == "note");
            let text = if kind == "note" { String::new() } else { clean(env["text"].as_str().unwrap_or(""), MOST_TEXT) };
            if pcm.as_ref().is_none_or(|p| p.is_empty() || p.len() > MOST_AUDIO / 2) == (kind == "note") || kind != "note" && text.is_empty() {
                return Ok("no");
            }
            if let Some(p) = &pcm {
                keep_audio(who, id, p)?;
            }
            // (put off if it's quiet now, unless it's an alert that may come through)
            let later = if kind == "alert" { !places(who).iter().any(|d| may_alert(d, mine.through)) } else { all_still(who) };
            let at = env["at"].as_i64().unwrap_or(0).clamp(now() - DAY, now());
            films::tried();
            films::theirs(id, kind, &text, &env["film"]);
            put(Msg {
                id: id.into(), pair: pair.into(), me: who.into(), kind: kind.into(), text, at, there: true, later, audio: pcm.is_some(),
                secs: pcm.as_ref().map_or(0, |p| (p.len() as u32).div_ceil(RATE)), wave: pcm.as_ref().map(|p| wave(p)).unwrap_or_default(), ..Msg::default()
            })?;
            // it's on show in the box on the PC, in the middle of a conversation: no card for that one
            if kind == "message" && !later && who == me() && st(|s| s.open.values().any(|(p, at)| p == pair && now() - at < 120)) {
                chime(who, "", "");
                saw(who, id)?;
                return Ok("there");
            }
            // (an alert makes its own noise)
            if kind != "alert" && !later {
                tell(); // (the chime goes by the animation its card is given)
                chime(who, id, kind);
            }
            Ok("there")
        }
        "seen" => {
            with(|s| {
                for id in env["ids"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    s.msgs.iter_mut().filter(|m| m.me == who && m.pair == pair && m.mine && m.id == id).for_each(|m| (m.there, m.seen) = (true, true));
                }
                Ok(())
            })?;
            Ok("done")
        }
        _ => Ok("no"),
    }
}
/// Keep a message that has come, and drop the oldest of that pair if there are too many.
fn put(m: Msg) -> Result<()> {
    let (who, pair) = (m.me.clone(), m.pair.clone());
    with(|s| {
        s.msgs.push(m);
        while s.msgs.iter().filter(|m| m.me == who && m.pair == pair).count() > KEPT {
            let Some(i) = s.msgs.iter().position(|m| m.me == who && m.pair == pair) else { break };
            let old = s.msgs.remove(i);
            if old.audio {
                drop_audio(&who, &old.id);
            }
        }
        Ok(())
    })
}
/// Something has come: the chime, as its words come up.
fn chime(who: &str, id: &str, kind: &str) {
    for d in one_on_pc(places(who).into_iter().filter(|d| !still(d)).collect()) {
        let ms = films::words_after(&d, id, kind, "", "", false);
        if ms == 0 {
            send_to(&d, json!({"t": "beep", "kind": "chime"}));
            continue;
        }
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            send_to(&d, json!({"t": "beep", "kind": "chime"}));
        });
    }
}

// ------------------------------------------------------------- announcements ---

/// It's up on every one of this person's devices for a minute (or only on those in `on`), and said out loud.
/// `film`: the animation it has where it's from, if that's another PC.
fn announced(who: &str, from: &str, text: &str, on: &[String], film: &Value) -> String {
    if text.is_empty() {
        return String::new();
    }
    let by = bots::asker().filter(|_| who == me()).map(|a| device(&a));
    let id = new_id();
    films::tried();
    films::theirs(&id, "announce", text, film);
    st(|s| {
        s.announced.retain(|a| a.me != who);
        s.announced.push(Announced { id: id.clone(), by: by.clone(), me: who.into(), from: from.into(), text: text.into(), until: now() + ANNOUNCED, on: on.to_vec() });
    });
    tell();
    let mut l = one_on_pc(if on.is_empty() { reach(who) } else { on.to_vec() }.into_iter().filter(|d| !still(d)).collect());
    // (the PC says it only when there's no bot to)
    if l.len() > 1 {
        l.retain(|d| !is_desk(d));
    }
    for d in l {
        let ms = films::words_after(&d, &id, "announce", from, text, by.as_ref() == Some(&d));
        play(&d, vec![Heard::Free, Heard::Pause(ms), Heard::Chime, Heard::Pause(900), Heard::Words(text.into())]);
    }
    id
}
/// "A", "A and B", "A, B and C".
fn and(l: &[String]) -> String {
    match l {
        [] => String::new(),
        [a] => a.clone(),
        [a @ .., z] => format!("{} and {z}", a.join(", ")),
    }
}
/// The announcement this person has just made.
fn said_last(who: &str) -> String {
    st(|s| s.announced.iter().find(|a| a.me == who).map(|a| a.id.clone())).unwrap_or_else(new_id)
}
pub async fn announce(who: &str, text: &str, room: Option<&Room>) -> Result<String> {
    let text = clean(text, MOST_ANNOUNCED);
    if !on(who) {
        bail!("Intercom is off");
    }
    if text.is_empty() {
        bail!("There\u{2019}s nothing to announce");
    }
    let my = profiles::people().into_iter().find(|p| p.0 == who).map(|p| p.1).unwrap_or_default();
    // one room or Companion only, or all of your own: nobody else hears it
    if let Some(r) = room {
        let every = r.on.is_empty();
        let mut l = devices(who, true);
        l.extend(others(who));
        l.retain(|d| every || r.on.contains(d));
        let desk = !every && r.on.iter().all(|d| is_desk(d));
        // (a group, or a room with more than one in it, goes by its name alone)
        let many = r.on.len() > 1;
        if l.is_empty() {
            if every {
                bail!("None of your bots are on");
            }
            if desk || many {
                bail!("{} isn\u{2019}t on", r.name);
            }
            bail!("The {} bot isn\u{2019}t on", r.name);
        }
        if l.iter().all(|d| still(d)) {
            bail!("It\u{2019}s quiet time, so nothing was said. Try again afterwards.");
        }
        announced(who, &my, &text, &l, &Value::Null);
        if every || desk || many {
            return Ok(format!("Announced to {}", r.name));
        }
        return Ok(format!("Announced to the {}", r.name));
    }
    // (in your own meeting or focus time your bots stay quiet)
    let mine = reach(who).iter().filter(|d| !still(d)).count();
    let id = announced(who, &my, &text, &[], &Value::Null);
    let film = films::going(&id, "announce", &text);
    let pairs: Vec<Pair> = read(|s| s.pairs.iter().filter(|p| p.me == who && p.ready()).cloned().collect());
    let all = pairs.iter().map(|p| {
        let env = json!({"k": "announce", "text": text, "film": film});
        async move { (p.name.clone(), post(p, env, None).await.unwrap_or_default()) }
    });
    let (mut heard, mut later, mut not) = (vec![], vec![], vec![]);
    for (name, r) in futures_util::future::join_all(all).await {
        match r.as_str() {
            "there" => heard.push(name),
            "later" => later.push(name),
            _ => not.push(name),
        }
    }
    let mut t = match (mine, heard.len()) {
        (0, 0) if !later.is_empty() => "Sent".into(),
        (0, 0) if all_still(who) => "It\u{2019}s quiet time, so nothing was said here".into(),
        (0, 0) => "Nobody is there to hear that".to_string(),
        (0, _) => format!("Announced to {}", and(&heard)),
        (_, 0) => "Announced".into(),
        _ => format!("Announced, and to {}", and(&heard)),
    };
    if !later.is_empty() {
        t.push_str(&format!(". {} will get it later, as a message", and(&later)));
    }
    if !not.is_empty() {
        t.push_str(&format!(". It didn\u{2019}t reach {}", and(&not)));
    }
    Ok(t)
}

enum Heard {
    Words(String),
    Sound(Vec<i16>),
    Pause(u64),
    Chime,
    /// wait until it isn't in the middle of an answer
    Free,
}
/// Let a device hear these, one after another, from its own speaker.
fn play(dev: &str, l: Vec<Heard>) {
    if let Some(tx) = way_to(dev) {
        play_on(tx, dev, l);
    }
}
fn play_on(tx: mpsc::UnboundedSender<Message>, dev: &str, l: Vec<Heard>) {
    hush_on(dev);
    let mut cfg = (*hub().cfg()).clone();
    cfg.voice.output = "bot".into();
    let cfg = Arc::new(cfg);
    let t = tokio::spawn(async move {
        for h in l {
            match h {
                Heard::Free => {
                    // (not for ever: an announcement is about now)
                    let t = Instant::now();
                    while speech::talking(&tx) && t.elapsed() < Duration::from_secs(45) {
                        tokio::time::sleep(Duration::from_millis(150)).await;
                    }
                }
                Heard::Chime => drop(tx.send(Message::text(json!({"t": "beep", "kind": "chime"}).to_string()))),
                Heard::Pause(ms) => tokio::time::sleep(Duration::from_millis(ms)).await,
                Heard::Words(t) => crate::speak(cfg.clone(), tx.clone(), t).await,
                Heard::Sound(p) => speech::play_pcm(&tx, &p).await,
            }
        }
    });
    st(|s| s.playing.insert(dev.into(), t));
}
/// Stop what a device is playing from here. True: there was something.
pub fn hush(id: &str) -> bool {
    // (what was asked for on another Companion plays on the main one)
    let main = companions::is(id) && hush_on(DESK);
    hush_on(&device(id)) || main
}
fn hush_on(dev: &str) -> bool {
    let Some(t) = st(|s| s.playing.remove(dev)) else { return false };
    let going = !t.is_finished();
    t.abort();
    if going {
        send_to(dev, json!({"t": "say", "on": false}));
    }
    going
}

// ------------------------------------------------------------------- pairing ---

/// Everybody who could be asked: profiles on this PC, and people on other PCs at home.
pub async fn find() -> Result<Value> {
    let who = me();
    if !on(&who) {
        bail!("Intercom is off");
    }
    let (pc, near) = (pc_id(), intercom_net::look().await);
    let have: Vec<(String, String)> = read(|s| s.pairs.iter().filter(|p| p.me == who).map(|p| (p.pc.clone(), p.them.clone())).collect());
    let mut l: Vec<Value> = profiles::people().into_iter().filter(|(id, _)| *id != who).map(|(id, name)| json!({"pc": "", "id": id, "name": name, "on": on(&id)})).collect();
    l.extend(near.into_iter().filter(|n| n.pc != pc).map(|n| json!({"pc": n.pc, "id": n.id, "name": n.name, "on": true})));
    l.retain(|v| !have.iter().any(|h| v["pc"] == h.0.as_str() && v["id"] == h.1.as_str()));
    Ok(json!({"found": l}))
}
async fn ask(who: &str, pc: &str, them: &str) -> Result<()> {
    if !on(who) {
        bail!("Intercom is off");
    }
    if read(|s| s.pairs.iter().filter(|p| p.me == who).count()) >= MOST_PAIRS {
        bail!("That\u{2019}s as many people as there\u{2019}s room for");
    }
    if read(|s| s.pairs.iter().any(|p| p.me == who && p.pc == pc && p.them == them)) {
        bail!("You\u{2019}ve asked them already");
    }
    let people = profiles::people();
    let my = people.iter().find(|p| p.0 == who).map(|p| p.1.clone()).unwrap_or_default();
    if !pc.is_empty() {
        let near = intercom_net::look().await.into_iter().find(|n| n.pc == pc && n.id == them).ok_or_else(|| anyhow!("That PC isn\u{2019}t there any more"))?;
        let made = intercom_net::pair(&near, who, &my).await?;
        // (I say OK once they have, with the number in front of me)
        with(|s| {
            s.pairs.push(Pair { id: made.id, me: who.into(), pc: pc.into(), them: them.into(), name: near.name.clone(), key: made.key, addr: near.addr.to_string(), code: made.code, asked: true, at: now(), ..Pair::default() });
            Ok(())
        })?;
        return Ok(());
    }
    let name = people.iter().find(|p| p.0 == them && p.0 != who).map(|p| p.1.clone()).ok_or_else(|| anyhow!("That profile isn\u{2019}t there any more"))?;
    if !on(them) {
        bail!("{name} has Intercom switched off. They can switch it on in their own profile.");
    }
    let (id, code) = (new_id(), intercom_net::digits(&crate::login::random_hex()));
    with(|s| {
        let p = Pair { id, code, at: now(), ..Pair::default() };
        // (it never leaves this PC, so I've said OK by asking)
        s.pairs.push(Pair { me: who.into(), them: them.into(), name, asked: true, i_ok: true, ..p.clone() });
        s.pairs.push(Pair { me: them.into(), them: who.into(), name: my, they_ok: true, ..p });
        Ok(())
    })?;
    chime(them, "", "");
    Ok(())
}
/// Somebody on another PC asks to pair with `to` here. True: their owner will be asked.
pub fn asked_from(to: &str, made: intercom_net::Made, pc: &str, them: &str, name: &str, addr: std::net::SocketAddr) -> bool {
    let refused = st(|s| {
        s.refused.retain(|r| r.1.elapsed() < Duration::from_secs(ASKING as u64));
        s.refused.iter().any(|r| r.0 == addr.ip())
    });
    if refused || too_many("pair".into(), 6) || !on(to) || !profiles::people().iter().any(|p| p.0 == to) || pc.is_empty() || pc == pc_id() {
        return false;
    }
    let t = now();
    let r = with(|s| {
        s.pairs.retain(|p| p.ready() || t - p.at < ASKING);
        // (asking again takes the place of the last time; a pair that stands is never replaced from outside)
        if s.pairs.iter().any(|p| p.me == to && p.pc == pc && p.them == them && (p.ready() || p.i_ok)) {
            bail!("already paired");
        }
        // (asked again while the last one is still up: its card changes, but it doesn't chime each time)
        let again = s.pairs.iter().any(|p| p.me == to && p.pc == pc && p.them == them);
        s.pairs.retain(|p| !(p.me == to && p.pc == pc && p.them == them));
        if s.pairs.iter().filter(|p| p.me == to && !p.ready()).count() >= 3 || s.pairs.iter().filter(|p| p.me == to).count() >= MOST_PAIRS {
            bail!("too many");
        }
        s.pairs.push(Pair { id: made.id, me: to.into(), pc: pc.into(), them: them.into(), name: name.into(), key: made.key, addr: addr.to_string(), code: made.code, at: t, ..Pair::default() });
        Ok(again)
    });
    if let Ok(again) = r {
        if !again {
            chime(to, "", "");
        }
        poke();
    }
    r.is_ok()
}
async fn answer(who: &str, id: &str, yes: bool) -> Result<()> {
    let Some(p) = read(|s| s.pair(who, id).cloned()).filter(|p| !p.ready()) else { return Ok(()) };
    if !yes {
        return unpair(who, id).await;
    }
    if now() - p.at >= ASKING {
        bail!("That was too long ago. Ask again.");
    }
    if p.asked && !p.they_ok {
        bail!("They haven\u{2019}t answered yet");
    }
    // they have to hear of it: a pair stands on both sides or not at all
    if post(&p, json!({"k": "ok"}), None).await.is_ok_and(|r| r == "done") {
        with(|s| {
            s.pairs.iter_mut().filter(|x| x.me == who && x.id == id).for_each(|x| x.i_ok = true);
            Ok(())
        })?;
        paired(who, id);
        Ok(())
    } else {
        bail!("{} can\u{2019}t be reached just now. Try again.", p.name)
    }
}
fn paired(who: &str, id: &str) {
    if let Some(name) = read(|s| s.pair(who, id).filter(|p| p.ready()).map(|p| p.name.clone())) {
        st(|s| s.news.push((who.into(), name, now() + 8)));
        tracing::info!("intercom: a pair was made");
    }
    poke();
}
async fn unpair(who: &str, id: &str) -> Result<()> {
    let Some(p) = read(|s| s.pair(who, id).cloned()) else { return Ok(()) };
    with(|s| {
        s.drop_pair(who, id);
        Ok(())
    })?;
    if !p.asked && !p.ready() && let Ok(a) = p.addr.parse::<std::net::SocketAddr>() {
        st(|s| s.refused.push((a.ip(), Instant::now())));
    }
    // (if they can't be told now, their PC finds that the key opens nothing here any more)
    tokio::spawn(async move { post(&p, json!({"k": "no"}), None).await });
    Ok(())
}
/// A profile was removed: so is all that was its.
pub fn forget(who: &str) {
    let r = with(|s| {
        let l: Vec<(String, String)> = s.pairs.iter().filter(|p| p.me == who || p.pc.is_empty() && p.them == who).map(|p| (p.me.clone(), p.id.clone())).collect();
        for (me, id) in l {
            s.drop_pair(&me, &id);
        }
        s.people.remove(who);
        Ok(())
    });
    if let Err(e) = r {
        tracing::warn!("intercom: {e:#}");
    }
}

// ------------------------------------------------------------------ the page ---

pub fn state() -> Value {
    let who = me();
    let all = profiles::people();
    let (mine, pairs) = read(|s| (s.mine(&who), s.pairs.iter().filter(|p| p.me == who && (p.ready() || now() - p.at < ASKING)).cloned().collect::<Vec<_>>()));
    let people: Vec<Value> = pairs.iter().map(|p| {
        let rooms = if p.pc.is_empty() && p.ready() { rooms(&p.them) } else { vec![] };
        let name = if p.pc.is_empty() { all.iter().find(|x| x.0 == p.them).map_or(p.name.clone(), |x| x.1.clone()) } else { p.name.clone() };
        let state = if p.ready() { "ready" } else if p.i_ok || p.asked && !p.they_ok { "them" } else { "you" };
        json!({"id": p.id, "name": name, "home": !p.pc.is_empty(), "bots": if p.pc.is_empty() { rooms.len() as u32 } else { p.bots }, "rooms": rooms, "state": state, "asked": p.asked, "code": if p.ready() { String::new() } else { p.shown_code() }, "allow": p.allow})
    }).collect();
    json!({"on": mine.on, "show": mine.show, "through": mine.through, "reach": mine.reach, "keep": mine.keep, "people": people, "others": all.len() > 1, "send": sendto::choices(&who), "anim": films::settings().show()})
}
/// From the app's page, where somebody is signed in: it's always about that person.
pub async fn act(v: &Value) -> Result<Value> {
    let who = me();
    let id = v["id"].as_str().unwrap_or("");
    let mut more = json!({});
    match v["op"].as_str().unwrap_or("") {
        "set" => {
            let was = read(|s| s.mine(&who));
            let mut m = was.clone();
            for (k, b) in [("on", &mut m.on), ("through", &mut m.through), ("reach", &mut m.reach)] {
                *b = v[k].as_bool().unwrap_or(*b);
            }
            if let Some(k) = v["keep"].as_str() {
                if !["", "day", "week"].contains(&k) {
                    bail!("unknown choice");
                }
                m.keep = k.into();
            }
            if let Some(d) = v["show"].as_str() {
                if !["", "all", DESK].contains(&d) && !d.strip_prefix(OTHER).is_some_and(companions::known) && bots::live(d).is_none() {
                    bail!("that bot isn't there any more");
                }
                m.show = d.into();
            }
            if m != was {
                with(|s| {
                    s.people.insert(who.clone(), m);
                    Ok(())
                })?;
            }
        }
        "find" => more = find().await?,
        "ask" => ask(&who, v["pc"].as_str().unwrap_or(""), id).await?,
        "answer" => answer(&who, id, v["ok"] == true).await?,
        "allow" => with(|s| {
            let p = s.pairs.iter_mut().find(|p| p.me == who && p.id == id && p.ready()).ok_or_else(|| anyhow!("You aren\u{2019}t paired with them"))?;
            p.allow = serde_json::from_value(v["allow"].clone())?;
            Ok(())
        })?,
        "unpair" => unpair(&who, id).await?,
        "announce" => more = json!({"said": sendto::announce(&who, v["text"].as_str().unwrap_or(""), None).await?}),
        "anim" => films::change(&v["change"])?,
        "anim_play" => films::try_out(&who, v["part"].as_str().unwrap_or(""), v["n"].as_u64().unwrap_or(99))?,
        "tick" | "clear" | "group" | "ungroup" => sendto::change(&who, v)?,
        _ => bail!("unknown request"),
    }
    tell();
    let mut s = state();
    if let (Some(s), Some(m)) = (s.as_object_mut(), more.as_object_mut()) {
        s.append(m);
    }
    Ok(s)
}
/// Hold to Speak on the page: the words, worked out on this PC. Nothing is kept.
pub async fn hear(pcm: &[u8]) -> Result<String> {
    if !on(&me()) {
        bail!("Intercom is off");
    }
    if pcm.len() < RATE as usize {
        bail!("Hold the button while you speak");
    }
    let pcm: Vec<i16> = crate::speech::samples(pcm).take(MOST_AUDIO / 2).collect();
    Ok(clean(&words_in(&pcm).await?, MOST_ANNOUNCED))
}

// ------------------------------------------------------------- the Companion ---

fn clock(at: i64) -> String {
    use chrono::TimeZone;
    let t = chrono::Local.timestamp_opt(at, 0).single().unwrap_or_default();
    let today = chrono::Local::now().date_naive() == t.date_naive();
    t.format(if today { "%H:%M" } else { "%a %H:%M" }).to_string()
}
/// Its Intercom view: who there is, and the conversation with whoever is open there.
fn view(desk: &str) -> Value {
    let who = me();
    let open = st(|s| s.open.get(desk).map(|o| o.0.clone())).unwrap_or_default();
    let mut v = read(|s| {
        if !s.mine(&who).on {
            return json!({"t": "intercom", "on": false});
        }
        let of = |id: &str| s.msgs.iter().filter(|m| m.me == who && m.pair == id).cloned().collect::<Vec<_>>();
        let line = |m: &Msg| if m.kind == "note" { format!("Voice note \u{b7} {}", length(m.secs)) } else { m.text.chars().take(80).collect() };
        let pairs: Vec<&Pair> = s.pairs.iter().filter(|p| p.me == who && p.ready()).collect();
        let people: Vec<Value> = pairs.iter().map(|p| {
            let l = of(&p.id);
            let last = l.last().map(|m| if m.mine { format!("You: {}", line(m)) } else { line(m) }).unwrap_or_default();
            json!([p.id, p.name, last, l.iter().filter(|m| !m.mine && !m.seen).count()])
        }).collect();
        let msgs: Vec<Value> = pairs.iter().find(|p| p.id == open).map(|p| {
            let l = of(&p.id);
            l[l.len().saturating_sub(60)..].iter().map(|m| {
                let how = if !m.mine { String::new() } else if m.seen { " \u{b7} Seen".into() } else if m.there { String::new() } else if m.lost { " \u{b7} Not Delivered".into() } else { format!(" \u{b7} Waiting, {} is away", p.name) };
                json!({"id": m.id, "me": m.mine, "k": m.kind, "text": m.text, "len": length(m.secs), "wave": m.wave, "play": m.audio && !m.mine, "at": format!("{}{how}", clock(m.at))})
            }).collect()
        }).unwrap_or_default();
        json!({"t": "intercom", "on": true, "people": people, "open": if open == "all" || pairs.iter().any(|p| p.id == open) { open.clone() } else { String::new() }, "msgs": msgs})
    });
    // (worked out with the store let go: it reads it itself)
    if v["on"] == true {
        v["send"] = sendto::choices(&who);
        if v["open"] == "all" {
            v["msgs"] = sendto::said_lately(&who);
        }
    }
    v
}
fn tell_view() {
    for id in hub().desk_ids() {
        let v = view(&id);
        if st(|s| s.views.insert(id.clone(), v.clone()).as_ref() != Some(&v)) {
            hub().send_desk_to(&id, v);
        }
    }
}
/// Open the box on the PC at this person.
fn open_view(pair: &str) {
    // (the one that was asked, or the main one; it says so itself once it's open)
    hub().send_desk(json!({"t": "intercom_go", "id": pair}));
}
/// A tick under Send To in a Companion. It's done there and then, so that what's sent next goes by it. True: it was one.
pub fn picked(at: &str, msg: &Value) -> bool {
    if !["tick", "clear"].iter().any(|x| msg["do"] == *x) {
        return false;
    }
    let who = me();
    if on(&who) && let Err(e) = sendto::change(&who, &json!({"op": msg["do"], "k": msg["id"]})) {
        hub().send_desk_to(at, json!({"t": "intercom_note", "text": format!("{e:#}")}));
    }
    tell();
    true
}
/// Something done in a Companion's Intercom view: `at` is which one, and what comes of it goes back there.
pub async fn from_desk(at: &str, msg: &Value) {
    let who = me();
    let r = desk(at, &who, msg).await;
    if let Err(e) = r {
        hub().send_desk_to(at, json!({"t": "intercom_note", "text": format!("{e:#}")}));
    }
    tell();
}
async fn desk(at: &str, who: &str, msg: &Value) -> Result<()> {
    if !on(who) {
        return Ok(());
    }
    let (id, text) = (msg["id"].as_str().unwrap_or("").to_string(), msg["text"].as_str().unwrap_or(""));
    // (it's in the conversation, so it needn't be said)
    let gone = |s: Sent| if s.there {
        films::sent(&device(at), &s.id, &s.kind, "");
    };
    let note = |t: String| hub().send_desk_to(at, json!({"t": "intercom_note", "text": t}));
    st(|s| s.open.entry(at.into()).or_default().1 = now());
    match msg["do"].as_str().unwrap_or("") {
        "open" => {
            st(|s| s.open.insert(at.into(), (id.clone(), now())));
            // what's on show has been seen (a voice note once it's played)
            let l: Vec<String> = read(|s| s.msgs.iter().filter(|m| m.me == who && m.pair == id && !m.mine && !m.seen && m.kind != "note").map(|m| m.id.clone()).collect());
            for m in l {
                saw(who, &m)?;
            }
        }
        "send" if id == "all" => {
            note(sendto::announce(who, text, None).await?);
            films::sent(&device(at), &said_last(who), "announce", "");
        }
        "send" => gone(send(who, &id, "message", text, None).await?),
        "alert" => gone(send(who, &id, "alert", text, None).await?),
        "note" => {
            let pcm = st(|s| s.heard.remove(at)).unwrap_or_default();
            if id == "all" {
                // (where to is as it was ticked when this was sent, not once it has been written out)
                let to = read(|s| s.mine(who).to);
                note(sendto::announce(who, &words_in(&pcm).await?, Some(to)).await?);
                films::sent(&device(at), &said_last(who), "announce", "");
            } else {
                gone(send(who, &id, "note", "", Some(pcm)).await?);
            }
        }
        "play" => {
            let sound = vec![Heard::Sound(audio(who, &id)?)];
            if let Some(tx) = hub().desk_way(at) {
                play_on(tx, &device(at), sound);
            }
            played(who, &id)?;
        }
        _ => {}
    }
    Ok(())
}

// ------------------------------------------------------------------ by voice ---

/// A room (or a bot or a Companion by its name), and the bots that are there; none: all of this person's own.
#[derive(Clone, PartialEq, Debug)]
pub struct Room {
    pub name: String,
    pub on: Vec<String>,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Said {
    /// to one room, one Companion or all my bots, or everywhere
    Announce(Option<Room>, String),
    Message(String, String),
    Alert(String, String),
    Note(String),
    Play,
    Reply(String),
    /// there's nobody called that
    Nobody(String),
    /// an announcement for somewhere that isn't known (""), or that has nothing in it: it goes nowhere
    Nowhere(String),
}
fn norm(w: &str) -> String {
    if w == "&" {
        return "and".into();
    }
    w.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}
/// `people`: each pair's id and name. `rooms`: what each bot may be called, and which it is ("": a group with nothing in it).
fn parse(heard: &str, people: &[(String, String)], rooms: &[(String, String)]) -> Option<Said> {
    let raw: Vec<&str> = heard.split_whitespace().filter(|w| !norm(w).is_empty()).collect();
    let mut w: Vec<String> = raw.iter().map(|x| norm(x)).collect();
    let polite = w.iter().take_while(|x| ["please", "can", "could", "would", "you", "hey", "ok", "okay"].contains(&x.as_str())).count();
    w.drain(..polite);
    let raw = &raw[polite..];
    let word = |i: usize| w.get(i).map_or("", String::as_str);
    // the words from the i-th on, as they were said
    let rest = |mut i: usize| {
        if ["that", "saying"].contains(&word(i)) && w.len() > i + 1 {
            i += 1;
        }
        let mut l = raw.get(i..).unwrap_or(&[]).to_vec();
        if l.len() > 1 && l.last().is_some_and(|x| norm(x) == "please") {
            l.pop();
        }
        let t = l.join(" ");
        let t = t.trim_matches(|c: char| c.is_whitespace() || ",:;-".contains(c));
        let mut c = t.chars();
        c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
    };
    // who is named at i, and where the name ends: the longest that fits, and only if it's one person
    let named = |i: usize| -> Option<(String, usize)> {
        let mut fits: Vec<(usize, bool, &String)> = people.iter().filter_map(|(id, name)| {
            let n: Vec<String> = name.split_whitespace().map(norm).filter(|x| !x.is_empty()).collect();
            let got = w.get(i..i + n.len()).filter(|_| !n.is_empty())?;
            got.iter().zip(&n).all(|(a, b)| speech::similar(a, b)).then(|| (n.len(), got == n.as_slice(), id))
        }).collect();
        fits.sort_by_key(|f| std::cmp::Reverse((f.0, f.1)));
        match fits[..] {
            [] => None,
            [a, b, ..] if (a.0, a.1) == (b.0, b.1) => None,
            [a, ..] => Some((a.2.clone(), i + a.0)),
        }
    };
    let or_nobody = |i: usize| if ["me", "us"].contains(&word(i)) { None } else { Some(Said::Nobody(raw.get(i).map(|x| x.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).unwrap_or_default())) };
    match word(0) {
        "announce" => {
            // "announce to all my bots ...": every one of them, the other Companions too, and nobody else's
            if let Some(p) = [&["all", "my", "bots"][..], &["all", "of", "my", "bots"]].iter().find(|p| ["to", "on"].contains(&word(1)) && p.iter().enumerate().all(|(k, x)| word(2 + k) == *x)) {
                return Some(rest(2 + p.len())).filter(|t| !t.is_empty()).map(|t| Said::Announce(Some(Room { name: "all your bots".into(), on: vec![] }), t));
            }
            // "announce to the kitchen that dinner's ready", "announce in the kitchen ..."
            if ["to", "in"].contains(&word(1)) {
                let i = if word(2) == "the" { 3 } else { 2 };
                let mut l: Vec<(usize, &String, &String)> = rooms.iter().filter_map(|(called, id)| {
                    let mut n: Vec<String> = called.split_whitespace().map(norm).filter(|x| !x.is_empty()).collect();
                    // (said or not, "the" isn't part of the name)
                    if n.len() > 1 && n[0] == "the" {
                        n.remove(0);
                    }
                    (!n.is_empty() && w.get(i..i + n.len()) == Some(n.as_slice())).then_some((n.len(), called, id))
                }).collect();
                l.sort_by_key(|x| std::cmp::Reverse(x.0));
                if let Some(&(n, called, _)) = l.first() {
                    let mut on: Vec<String> = l.iter().filter(|x| x.0 == n).map(|x| x.2.clone()).collect();
                    on.retain(|x| !x.is_empty());
                    on.sort();
                    on.dedup();
                    if on.is_empty() {
                        return Some(Said::Nowhere(called.clone()));
                    }
                    return Some(rest(i + n)).filter(|t| !t.is_empty()).map(|t| Said::Announce(Some(Room { name: called.clone(), on }), t));
                }
            }
            let whole = [&["to", "everyone"][..], &["to", "everybody"], &["to", "the", "whole", "house"], &["to", "the", "house"], &["to", "the", "family"]];
            // (a name that wasn't caught mustn't turn into everybody)
            let all = whole.iter().find(|p| p.iter().enumerate().all(|(k, x)| word(1 + k) == *x)).map(|p| 1 + p.len());
            let n = all.unwrap_or(1);
            // ("in the kitchen", but not "in the morning")
            let place = |i: usize| word(i) == "in" && word(i + 1) == "the" && !["next", "morning", "afternoon", "evening", "meantime", "end"].contains(&word(i + 2));
            if place(n) || (all.is_none() && word(1) == "to") || (all.is_some() && word(n) == "room") {
                return Some(Said::Nowhere(String::new()));
            }
            Some(rest(n)).filter(|t| !t.is_empty()).map(|t| Said::Announce(None, t))
        }
        k @ ("message" | "alert" | "text") if w.len() > 1 => match named(1) {
            Some((id, to)) => Some(rest(to)).filter(|t| !t.is_empty()).map(|t| if k == "alert" { Said::Alert(id, t) } else { Said::Message(id, t) }),
            // ("text" starts too many other things)
            None if k == "text" => None,
            None => or_nobody(1),
        },
        "send" | "leave" | "record" => {
            // "send Sam a voice note", "send a message to Sam saying ..."
            let kind = |i: usize| {
                let i = if ["a", "an"].contains(&word(i)) { i + 1 } else { i };
                match (word(i), word(i + 1)) {
                    ("voice", "note" | "message") => Some(("note", i + 2)),
                    ("voicenote", _) => Some(("note", i + 1)),
                    ("message", _) => Some(("message", i + 1)),
                    ("alert", _) => Some(("alert", i + 1)),
                    ("urgent", "message") => Some(("alert", i + 2)),
                    _ => None,
                }
            };
            let (k, id, to) = if let Some((k, i)) = kind(1) {
                if !["to", "for"].contains(&word(i)) {
                    return None;
                }
                match named(i + 1) {
                    Some((id, to)) => (k, id, to),
                    None => return or_nobody(i + 1),
                }
            } else {
                let (id, i) = named(1)?;
                let (k, to) = kind(i)?;
                (k, id, to)
            };
            match k {
                "note" => Some(Said::Note(id)),
                _ if rest(to).is_empty() => None,
                "alert" => Some(Said::Alert(id, rest(to))),
                _ => Some(Said::Message(id, rest(to))),
            }
        }
        "play" | "read" => {
            let l: Vec<&str> = w[1..].iter().map(String::as_str).filter(|x| !["me", "my", "the", "new", "please"].contains(x)).collect();
            matches!(l[..], ["messages" | "message"] | ["voice", "notes" | "note" | "messages"]).then_some(Said::Play)
        }
        "reply" => {
            // "reply to Sam, on my way" is for the last one as well, if that's Sam
            let i = if word(1) == "to" { named(2) } else { None };
            match i {
                Some((id, to)) => Some(rest(to)).filter(|t| !t.is_empty()).map(|t| Said::Message(id, t)),
                None => Some(rest(1)).filter(|t| !t.is_empty()).map(Said::Reply),
            }
        }
        _ => None,
    }
}
pub fn heard(text: &str) -> Option<Said> {
    let who = me();
    if !on(&who) {
        return None;
    }
    parse(text, &read(|s| s.pairs.iter().filter(|p| p.me == who && p.ready()).map(|p| (p.id.clone(), p.name.clone())).collect::<Vec<_>>()), &rooms_here())
}
fn rooms_here() -> Vec<(String, String)> {
    let cfg = hub().cfg();
    let mut l: Vec<(String, String)> = bots::all().into_iter().flat_map(|b| [(b.room.clone(), b.id.clone()), (bots::name_of(&b.id, &cfg), b.id)]).collect();
    // (several Companions can be told apart by name; a name that's a bot's as well is the bot's)
    if companions::several() {
        let desks: Vec<(String, String)> = companions::list(&cfg).into_iter().map(|c| (companions::name(&c.id, &cfg), device(&c.id))).filter(|d| !l.iter().any(|b| norm(&b.0) == norm(&d.0))).collect();
        l.extend(desks);
    }
    l.extend(sendto::called(&me()));
    l.retain(|x| !x.0.trim().is_empty());
    l
}
/// Do it, for whoever is signed in. What to say back; true: only in passing.
pub async fn said(s: Said) -> Result<(String, bool)> {
    let who = me();
    // (asked on any of the Companions, what comes of it is on the main one)
    let dev = bots::asker().map(|a| if companions::is(&a) { DESK.into() } else { a });
    // (a bot that mayn't show private things mayn't read messages out, or send them in your name)
    if !matches!(s, Said::Announce(..) | Said::Nowhere(_)) && dev.as_deref().is_some_and(|d| d != DESK && !bots::live(d).is_some_and(|b| b.private)) {
        bail!("This bot isn\u{2019}t allowed to show private things. You can allow it under Bots.");
    }
    let sent = |s: Sent| if s.there {
        if let Some(d) = &dev {
            films::sent(d, &s.id, &s.kind, "");
        }
        format!("Sent to {}", s.name)
    } else {
        if let Some(d) = &dev {
            mode(d, Some(Mode::Away(s.id)));
        }
        format!("{} isn\u{2019}t there", s.name)
    };
    let t = match s {
        Said::Announce(r, t) => {
            let t = announce(&who, &t, r.as_ref()).await?;
            // (where it was asked it's seen going off, if it doesn't come up there as well)
            let id = st(|s| s.announced.iter().find(|a| a.me == who && dev.as_ref().is_some_and(|d| !announces(d, true, &a.on))).map(|a| a.id.clone()));
            if let Some((d, id)) = dev.as_ref().zip(id) {
                films::sent(d, &id, "announce", "");
            }
            t
        }
        Said::Message(id, t) => sent(send(&who, &id, "message", &t, None).await?),
        Said::Alert(id, t) => sent(send(&who, &id, "alert", &t, None).await?),
        Said::Nowhere(n) if n.is_empty() => "I don\u{2019}t know where that is, so I haven\u{2019}t announced it. Say a room, a group, a bot\u{2019}s name or \u{201c}everyone\u{201d}.".into(),
        Said::Nowhere(n) => format!("There\u{2019}s nothing in {n} now, so I haven\u{2019}t announced it"),
        Said::Nobody(n) => format!("There\u{2019}s nobody called {n} in your Intercom"),
        Said::Note(id) => match dev {
            None => bail!("Ask for that on a bot"),
            Some(d) if d == DESK => {
                open_view(&id);
                "Hold the microphone to record it".into()
            }
            Some(d) => {
                if !bots::has_screen(&d) || !st(|s| s.can.contains(&d)) {
                    bail!("This bot can\u{2019}t record a voice note");
                }
                mode(&d, Some(Mode::Rec(id)));
                // (once this answer has been given)
                poke();
                "Recording".into()
            }
        },
        Said::Reply(t) => {
            let last = read(|s| s.msgs.iter().rfind(|m| m.me == who && !m.mine).map(|m| (m.pair.clone(), m.id.clone())));
            let Some((pair, id)) = last else { return Ok(("There\u{2019}s nothing to reply to".into(), false)) };
            saw(&who, &id)?;
            sent(send(&who, &pair, "message", &t, None).await?)
        }
        Said::Play => {
            let Some(d) = dev else { bail!("Ask for that on a bot") };
            let l: Vec<(Msg, String)> = read(|s| s.msgs.iter().filter(|m| m.me == who && !m.mine && !m.seen).map(|m| (m.clone(), s.pair(&who, &m.pair).map(|p| p.name.clone()).unwrap_or_default())).collect());
            if l.is_empty() {
                return Ok(("You have no new messages".into(), false));
            }
            let mut out = vec![];
            for (m, name) in &l {
                if m.kind == "note" {
                    out.push(Heard::Words(format!("Voice note from {name}.")));
                    out.push(Heard::Sound(audio(&who, &m.id).unwrap_or_default()));
                    played(&who, &m.id)?;
                } else {
                    out.push(Heard::Words(format!("{name} says: {}", m.text)));
                    saw(&who, &m.id)?;
                }
            }
            play(&d, out);
            format!("{} message{}", l.len(), if l.len() == 1 { "" } else { "s" })
        }
    };
    poke();
    Ok((t, true))
}

// --------------------------------------------------------------- in between ---

static WORK: tokio::sync::Notify = tokio::sync::Notify::const_new();
/// Something has changed: look at it soon.
fn poke() {
    WORK.notify_one();
    hub().event(json!({"k": "intercom"}));
}
/// Keeps every screen right, gives people what waited for them, and tidies up.
pub async fn watch() {
    let mut tried: Option<Instant> = None;
    loop {
        let poked = tokio::time::timeout(Duration::from_secs(1), WORK.notified()).await.is_ok();
        if !in_use() {
            if poked {
                tell(); // (it has just been switched off)
            }
            continue;
        }
        tell();
        // another PC is tried at once when something has happened here, and every half a minute otherwise
        let far = tried.is_none_or(|t| t.elapsed() > Duration::from_secs(30));
        if far {
            tried = Some(Instant::now());
            if let Err(e) = tidy() {
                crate::link::warn_seldom("intercom tidy", format_args!("intercom: {e:#}"));
            }
        }
        if far || poked {
            tokio::spawn(round(far));
        }
    }
}
/// Voice notes that have been kept long enough, messages nobody came for, and requests nobody answered.
fn tidy() -> Result<()> {
    let t = now();
    let old = with(|s| {
        let mut old = vec![];
        let keeps: HashMap<String, i64> = s.people.iter().map(|(id, m)| (id.clone(), if m.keep == "week" { 7 * DAY } else { DAY })).collect();
        for m in &mut s.msgs {
            if m.mine && !m.there && !m.lost && t - m.at > DAY {
                m.lost = true;
            }
            // (one that hasn't been played waits; a week is enough for that too)
            let most = if m.seen || m.mine { keeps.get(&m.me).copied().unwrap_or(DAY) } else { 7 * DAY };
            if m.audio && (m.lost || t - m.at > most) {
                m.audio = false;
                old.push((m.me.clone(), m.id.clone()));
            }
        }
        s.pairs.retain(|p| p.ready() || t - p.at < ASKING);
        Ok(old)
    })?;
    for (who, id) in old {
        drop_audio(&who, &id);
    }
    Ok(())
}
/// Give out what's waiting, and say what has been seen. `far`: other PCs too.
async fn round(far: bool) {
    static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let Ok(_one) = ONE.try_lock() else { return };
    let t = now();
    let pairs: Vec<Pair> = read(|s| s.pairs.iter().filter(|p| p.ready() && s.mine(&p.me).on).cloned().collect());
    for p in pairs {
        let (out, seen) = read(|s| {
            let of = || s.msgs.iter().filter(|m| m.me == p.me && m.pair == p.id);
            // (one just sent is on its way already)
            (of().filter(|m| m.mine && !m.there && !m.lost && t - m.at > 5).cloned().collect::<Vec<_>>(), of().filter(|m| m.owed).map(|m| m.id.clone()).collect::<Vec<_>>())
        });
        if !seen.is_empty() && post(&p, json!({"k": "seen", "ids": seen}), None).await.is_ok() {
            let _ = with(|s| {
                s.msgs.iter_mut().filter(|m| m.me == p.me && seen.contains(&m.id)).for_each(|m| m.owed = false);
                Ok(())
            });
        }
        if !p.pc.is_empty() && !far {
            continue;
        }
        for m in out {
            match deliver(&m).await.as_deref() {
                Ok("there") => {}
                // they've stopped it since
                Ok("no") => drop(change_msg(&m.me, &m.id, |m| m.lost = true)),
                _ => break, // still not there
            }
        }
    }
    tell();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_voice() {
        let l = [("s".to_string(), "Sam".to_string()), ("a".to_string(), "Alex".to_string()), ("m".to_string(), "Mary Ann".to_string())];
        let r = [("Kitchen".to_string(), "k".to_string()), ("Pebble".to_string(), "k".to_string()), ("Living Room".to_string(), "lr".to_string())];
        let p = |t: &str| parse(t, &l, &r);
        let to = |n: &str, id: &str, t: &str| Some(Said::Announce(Some(Room { name: n.into(), on: vec![id.into()] }), t.into()));
        assert_eq!(p("Announce to the kitchen, dinner's ready"), to("Kitchen", "k", "Dinner's ready"));
        assert_eq!(p("announce in the living room that we're leaving"), to("Living Room", "lr", "We're leaving"));
        assert_eq!(p("send Sam an urgent message come downstairs"), Some(Said::Alert("s".into(), "Come downstairs".into())));
        let say = |t: &str| t.to_string();
        assert_eq!(p("Announce dinner's ready."), Some(Said::Announce(None, say("Dinner's ready."))));
        assert_eq!(p("Please announce to everyone that we're leaving in ten"), Some(Said::Announce(None, say("We're leaving in ten"))));
        assert_eq!(p("Message Sam, running late"), Some(Said::Message(say("s"), say("Running late"))));
        assert_eq!(p("message Mary Ann: tea?"), Some(Said::Message(say("m"), say("Tea?"))));
        assert_eq!(p("Send a message to Alex saying see you at six"), Some(Said::Message(say("a"), say("See you at six"))));
        assert_eq!(p("Send Sam a voice note."), Some(Said::Note(say("s"))));
        assert_eq!(p("send a voice note to Alec"), Some(Said::Note(say("a"))), "as whisper may hear it");
        assert_eq!(p("Alert Sam, come downstairs"), Some(Said::Alert(say("s"), say("Come downstairs"))));
        assert_eq!(p("Play my messages"), Some(Said::Play));
        assert_eq!(p("Reply, on my way"), Some(Said::Reply(say("On my way"))));
        assert_eq!(p("reply to Sam, on my way"), Some(Said::Message(say("s"), say("On my way"))));
        // never on to the AI with what was to be said
        assert_eq!(p("Message Bob, the code is 1234"), Some(Said::Nobody(say("Bob"))));
        assert_eq!(p("send a message to Bob saying hello"), Some(Said::Nobody(say("Bob"))));
        // anything else is for something else
        for t in ["play some music", "read me a story", "send this to the kitchen", "text wrapping in a table", "send Sam", "announce", "what did Sam say", "tell Sam hello"] {
            assert_eq!(p(t), None, "{t}");
        }
    }
    #[test]
    fn to_a_companion_or_all_by_voice() {
        let r = [("Kitchen".to_string(), "k".to_string()), ("Sprout".to_string(), "desk:desk2".to_string())];
        let p = |t: &str| parse(t, &[], &r);
        let to = |n: &str, on: &[&str], t: &str| Some(Said::Announce(Some(Room { name: n.into(), on: on.iter().map(|x| x.to_string()).collect() }), t.into()));
        assert_eq!(p("Announce to Sprout, dinner's ready"), to("Sprout", &["desk:desk2"], "Dinner's ready"));
        assert_eq!(p("announce to all my bots that dinner's ready"), to("all your bots", &[], "Dinner's ready"));
        assert_eq!(p("Announce on all of my bots: tea"), to("all your bots", &[], "Tea"));
        assert_eq!(p("announce to all my bots"), None);
        // a group with nothing in it, or a name that wasn't caught, never turns into everybody
        assert_eq!(p("announce to upstares that dinner's ready"), Some(Said::Nowhere(String::new())));
        for t in ["announce in the upstares that dinner's ready", "announce to the family room tea's up", "announce to everyone in the kitchin tea's up"] {
            assert_eq!(p(t), Some(Said::Nowhere(String::new())), "{t}");
        }
        assert_eq!(p("announce in the morning we leave at eight"), Some(Said::Announce(None, "In the morning we leave at eight".into())));
        let groups = [("The Kids", "k1"), ("Mum & Dad", "m"), ("Shed", "")].map(|(a, b)| (a.to_string(), b.to_string()));
        let g = |t: &str| parse(t, &[], &groups);
        assert_eq!(g("Announce to the kids, bath time"), to("The Kids", &["k1"], "Bath time"));
        assert_eq!(g("announce to mum and dad tea's up"), to("Mum & Dad", &["m"], "Tea's up"));
        assert_eq!(g("announce to the shed tea's up"), Some(Said::Nowhere("Shed".into())));
        assert_eq!(g("announce to the whole house tea's up"), Some(Said::Announce(None, "Tea's up".into())));
        assert_eq!(p("announce to everyone tea"), Some(Said::Announce(None, "Tea".into())));
    }
    #[test]
    fn other_companions_only_when_chosen() {
        let l = |x: &[&str]| x.iter().map(|d| d.to_string()).collect::<Vec<_>>();
        let go = |want: &[&str], every| chosen(l(&["k", "desk"]), l(&["desk:desk2", "desk:desk3"]), &l(want), every);
        assert_eq!(go(&[], false), l(&["k", "desk"]), "the default, with one bot");
        assert_eq!(go(&["desk"], false), l(&["desk"]), "the main one alone");
        assert_eq!(go(&["desk:desk2"], false), l(&["desk:desk2"]));
        assert_eq!(go(&[], true), l(&["k", "desk", "desk:desk2", "desk:desk3"]), "All My Bots");
        assert_eq!(go(&["desk:desk9"], false), l(&["k", "desk"]), "the chosen one isn't there: as if none was chosen");
        // announcements
        assert!(announces("k", false, &[]) && announces(DESK, false, &[]) && !announces("desk:desk2", false, &[]) && announces("desk:desk2", true, &[]));
        let one = l(&["desk:desk2"]);
        assert!(announces("desk:desk2", false, &one) && !announces("desk:desk3", true, &one) && !announces(DESK, true, &one));
    }
    #[test]
    fn heard_once_on_the_pc() {
        let l = |x: &[&str]| x.iter().map(|d| d.to_string()).collect::<Vec<_>>();
        assert_eq!(one_on_pc(l(&["k", "desk:desk2", "desk", "lr"])), l(&["k", "desk", "lr"]));
        assert_eq!(one_on_pc(l(&["desk:desk2", "desk:desk3"])), l(&["desk:desk2"]));
        assert!(is_desk(DESK) && is_desk("desk:desk2") && !is_desk("k") && !is_desk("desk2/k"));
    }
    #[test]
    fn a_backup_only_brings_other_households() {
        let p = |id: String, pc: &str| Pair { id, pc: pc.into(), ..Pair::default() };
        assert!(from_elsewhere(&p(new_id(), "abc")) && !from_elsewhere(&p(new_id(), "")) && !from_elsewhere(&p("../x".into(), "abc")));
    }
    #[test]
    fn what_may_come() {
        let a = Allow::default();
        assert!(a.takes("message") && a.takes("note") && !a.takes("announce") && !a.takes("alert") && !a.takes("anything"));
    }
    #[test]
    fn ids_are_safe_in_a_path() {
        assert!(good_id(&new_id()));
        for id in ["", "../../x", "ABCDEF00112233445566778899aabbcc", "00112233445566778899aabbccddee/f"] {
            assert!(!good_id(id));
        }
    }
    #[test]
    fn bars() {
        let l: Vec<i16> = (0..16_000).map(|i| (i % 8000) as i16).collect();
        let w = wave(&l);
        assert!(w.len() == 13 && w.iter().all(|v| (12..=100).contains(v)));
        assert!(wave(&[]).is_empty());
    }
}
