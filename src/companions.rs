//! Several Windows Companions: who there is, which is the main one, which are on the desktop, which AIs each uses, what they're
//! called, and which are joined into a group with one shared chat box. Each is a copy of the program with its own window
//! (desk.rs starts them) and a link of its own. With only the one, none of this changes anything.
//!
//! The first is always "desk", with the files it has always had; the others are "desk2", "desk3" and so on.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::app::hub;
use crate::{Config, bots};
use bots::DESK;
use deskbudai_desktop::group::{self, Cell};
use deskbudai_desktop::grp;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub(crate) struct Companion {
    pub(crate) id: String,
    /// "" (the first one only): what the bot is called
    pub(crate) name: String,
    /// 0xRRGGBB or -1 for the face style's own; None: whatever it has now
    pub(crate) eye: Option<i32>,
    /// its eyes stand straight up; false: tilted, as always. None: whatever it has now
    pub(crate) upright: Option<bool>,
    /// not on the desktop, though the Companions are switched on
    pub(crate) off: bool,
    /// it doesn't show the Now Playing banner (its line under the face, or the cover in its place)
    pub(crate) no_banner: bool,
    /// the AIs ticked for it, the one that goes first at the front ("": the usual one). Empty: the first bot's on the first one,
    /// and the usual one on the others
    pub(crate) ais: Vec<String>,
    /// its own wake word, voice, group and place
    pub(crate) own: crate::own::Own,
}

const NAMES: [&str; 8] = ["Sprout", "Pip", "Panel", "Nook", "Clover", "Biscuit", "Maple", "Tidbit"];
/// The eye colours to choose from; any other can be picked too.
pub(crate) const EYES: [(&str, i32); 14] = [
    ("White", 0xF6F6F8), ("Green", 0x7FE0A8), ("Orange", 0xF5BC5D), ("Blue", 0x8AB4FF), ("Pink", 0xF48FB8), ("Red", 0xFF6B6B), ("Coral", 0xFF9B7A),
    ("Yellow", 0xFFE45C), ("Lime", 0xB5EF5A), ("Teal", 0x45D6C4), ("Cyan", 0x5BD8FF), ("Purple", 0xB48CFF), ("Lavender", 0xD6C6FF), ("Gold", 0xFFCB2E),
];
/// How light a colour has to be to show on black, from 0 to 255.
const LIGHT: i32 = 110;
/// A colour that can be seen on black: a very dark one gets as much white as it takes. (The app's page has the same sums.)
pub(crate) fn seen(c: i32) -> i32 {
    if c < 0 {
        return c;
    }
    let p = [c >> 16 & 255, c >> 8 & 255, c & 255];
    let l = (p[0] * 299 + p[1] * 587 + p[2] * 114) / 1000;
    if l >= LIGHT {
        return c;
    }
    p.iter().fold(0, |a, v| a << 8 | (v + ((255 - v) * (LIGHT - l) + (255 - l) / 2) / (255 - l)))
}

/// One of the Companions, not a bot.
pub fn is(id: &str) -> bool {
    id == DESK || id.strip_prefix(DESK).is_some_and(|n| !n.is_empty() && n.len() < 7 && n.bytes().all(|b| b.is_ascii_digit()))
}
/// Every one, the first one first: always at least that.
pub(crate) fn list(cfg: &Config) -> Vec<Companion> {
    let l = &cfg.desktop.companions;
    let mut out: Vec<Companion> = vec![l.iter().find(|c| c.id == DESK).cloned().unwrap_or_else(|| Companion { id: DESK.into(), ..Default::default() })];
    out.extend(l.iter().filter(|c| c.id != DESK && is(&c.id)).cloned());
    out
}
pub(crate) fn more_than_one(cfg: &Config) -> bool {
    cfg.desktop.companions.iter().any(|c| c.id != DESK && is(&c.id))
}
pub fn several() -> bool {
    more_than_one(&hub().cfg())
}
fn get(id: &str, cfg: &Config) -> Option<Companion> {
    list(cfg).into_iter().find(|c| c.id == id)
}
pub fn known(id: &str) -> bool {
    is(id) && get(id, &hub().cfg()).is_some()
}
/// The Main Companion.
pub fn main_id(cfg: &Config) -> String {
    list(cfg).into_iter().map(|c| c.id).find(|i| *i == cfg.desktop.main).unwrap_or_else(|| DESK.into())
}
/// Those that belong on the desktop now, the main one first: that's the order they open in.
pub fn on(cfg: &Config) -> Vec<String> {
    if !cfg.desktop.on {
        return vec![];
    }
    if !more_than_one(cfg) {
        return vec![DESK.into()];
    }
    let main = main_id(cfg);
    let mut l: Vec<String> = list(cfg).into_iter().filter(|c| !c.off).map(|c| c.id).collect();
    l.sort_by_key(|i| *i != main);
    l
}
pub fn name(id: &str, cfg: &Config) -> String {
    get(id, cfg).map(|c| c.name).filter(|n| !n.is_empty()).unwrap_or_else(|| cfg.bot_name().to_string())
}
/// Where it keeps its settings or its chats: the first one's files are the ones there have always been.
pub fn file(kind: &str, id: &str) -> String {
    if id == DESK { format!("deskbot_{kind}.json") } else { format!("deskbot_{kind}_{id}.json") }
}

/// The AIs that answer on it, the one that goes first at the front: its own, or the one it has in a task group that's on.
pub fn ais(id: &str, cfg: &Config) -> Vec<String> {
    crate::taskgroups::ai_of(id).map_or_else(|| own_ais(id, cfg), |a| vec![a])
}
pub fn own_ais(id: &str, cfg: &Config) -> Vec<String> {
    match get(id, cfg).filter(|_| more_than_one(cfg)) {
        Some(c) if id != DESK || !c.ais.is_empty() => bots::ticked_of(&c.ais, &cfg.ai.platform),
        _ => bots::own_ais(bots::MAIN, cfg),
    }
}
pub fn own(id: &str, cfg: &Config) -> crate::own::Own {
    get(id, cfg).map(|c| c.own).unwrap_or_default()
}
/// The settings where this one is asked something: its own AI, name, wake word and voice.
pub fn cfg_for(id: &str, c: &mut Config) {
    own(id, c).apply(c);
    if !more_than_one(c) {
        if let Some(n) = get(id, c).map(|x| x.name).filter(|n| !n.is_empty()) {
            c.name = n;
        }
        return crate::taskgroups::onto(id, c);
    }
    if let Some(a) = ais(id, c).into_iter().next() {
        c.ai.platform = a;
    }
    c.name = name(id, c);
    crate::taskgroups::onto(id, c);
}
/// "Use Gemini", said to this one.
pub fn use_ai(id: &str, p: &str) -> Result<()> {
    if !crate::ai::set_up(&hub().cfg(), p) {
        bail!("set {} up under AI and Usage first", crate::ai::display_name(p));
    }
    if crate::taskgroups::use_ai(id, p) {
        return Ok(());
    }
    let cfg = hub().cfg();
    let usual = &cfg.ai.platform;
    let mut l = own_ais(id, &cfg);
    if l.len() > 1 {
        l.retain(|a| a != p);
        l.insert(0, p.into());
    } else {
        l = vec![p.into()];
    }
    let l = l.into_iter().map(|a| if a == *usual { String::new() } else { a }).collect();
    change(|k| {
        k.at(id)?.ais = l;
        Ok(())
    })
}
/// Which conversation with the AI this belongs to: the group's, its own, or the shared one.
pub fn talk(id: &str) -> String {
    let cfg = hub().cfg();
    if let Some(t) = crate::taskgroups::chat_of(id) {
        return format!("task:{t}");
    }
    if !more_than_one(&cfg) {
        return String::new();
    }
    match host_of(id) {
        Some(h) => format!("group:{h}"),
        None if cfg.desktop.separate && id != DESK => id.into(),
        None => String::new(),
    }
}

// ------------------------------------------------------------ groups ---

/// Whose shared box is open, and who a message there goes to, by the one that has the box. Only while it runs.
static OPEN: Mutex<Option<HashSet<String>>> = Mutex::new(None);
/// Those whose group has its text bar out along the bottom.
static BAR: Mutex<Option<HashSet<String>>> = Mutex::new(None);
static PICKED: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// The groups of those that are here.
pub(crate) fn groups_now(cfg: &Config) -> Vec<Vec<Cell>> {
    let here = hub().desk_ids();
    let mut l = cfg.desktop.groups.clone();
    for g in &mut l {
        g.retain(|c| here.contains(&c.0));
        group::tidy(g);
    }
    l.retain(|g| g.len() > 1);
    l
}
/// The one of these that has the box: the Main Companion if it's there; while a task group is on, the one in front in that.
fn host(g: &[Cell], cfg: &Config) -> String {
    crate::taskgroups::host_in(g).unwrap_or_else(|| group::host(g, &main_id(cfg)).to_string())
}
/// The one with the shared box of the group this is in.
pub fn host_of(id: &str) -> Option<String> {
    let cfg = hub().cfg();
    if cfg.desktop.groups.is_empty() {
        return None;
    }
    group::of(&groups_now(&cfg), id).map(|g| host(g, &cfg))
}
/// Everyone in the group whose box `host` has, in the order they answer in: that one, then from left to right.
pub(crate) fn members(host: &str) -> Vec<String> {
    let mut l: Vec<String> = group::of(&groups_now(&hub().cfg()), host).into_iter().flatten().map(|c| c.0.clone()).collect();
    let order = crate::taskgroups::order_in(host).unwrap_or_else(|| hub().cfg().desktop.order.clone());
    l.sort_by_key(|i| (i != host, order.iter().position(|o| o == i).unwrap_or(usize::MAX)));
    l
}
fn picked(host: &str) -> String {
    let p = PICKED.lock().unwrap().as_ref().and_then(|m| m.get(host).cloned());
    p.filter(|p| members(host).contains(p)).unwrap_or_else(|| host.into())
}

/// Who the next question on `me` is for: itself, or in a group the one that's picked.
pub fn next_one(me: &str) -> String {
    if host_of(me).as_deref() == Some(me) { picked(me) } else { me.into() }
}

/// A message about groups from Companion `me`.
pub fn from_desk(me: &str, m: &Value) {
    let who = m["id"].as_str().filter(|i| known(i)).unwrap_or(me).to_string();
    let n = |k: &str| m[k].as_i64().unwrap_or(0).clamp(-100_000, 100_000) as i32;
    match m["do"].as_str().unwrap_or("") {
        "join" => {
            let Some(to) = m["to"].as_str().filter(|t| known(t)) else { return };
            let r = change(|k| {
                // (those that aren't here now have no place in it to join beside)
                k.groups = groups_now(&hub().cfg());
                if !group::join(&mut k.groups, me, to, (n("col"), n("row"))) {
                    bail!("there's no room there");
                }
                Ok(())
            });
            // (their shared box stays shut till it's asked for)
            if let Err(e) = r {
                tracing::info!("Companions: {e:#}");
                tell_again(); // each goes back to where it belongs
            }
        }
        // one goes off on its own: itself, or by its face being dragged out of the shared box
        "leave" => {
            // only from its own group
            if who != me && (host_of(&who).is_none() || host_of(&who) != host_of(me)) {
                return;
            }
            let r = change(|k| {
                group::leave(&mut k.groups, &who);
                Ok(())
            });
            if let Err(e) = r {
                tracing::warn!("Companions: {e:#}");
            }
            if m["x"].is_i64() {
                hub().send_desk_to(&who, json!({"t": "group_go", "x": n("x"), "y": n("y")}));
            }
        }
        // one is being held near this one: the sides it would join light up (1 left, 2 top, 4 right, 8 bottom)
        "near" if who != me => {
            hub().send_desk_to(&who, json!({"t": "group_near", "side": n("side").clamp(0, 15)}));
        }
        // one was dragged along the top of the shared chat box
        "order" => {
            let l: Vec<String> = m["ids"].as_array().into_iter().flatten().filter_map(|i| i.as_str()).filter(|i| known(i)).map(String::from).collect();
            let r = change(|k| {
                // (those that aren't in it keep their places behind)
                let rest: Vec<String> = k.order.iter().filter(|i| !l.contains(i)).cloned().collect();
                k.order = l.into_iter().chain(rest).collect();
                Ok(())
            });
            if let Err(e) = r {
                tracing::warn!("Companions: {e:#}");
            }
        }
        // the one that listens for the group says which of them is spoken to (1) or thinking (2): that one shows it
        "mark" if who != me && host_of(&who).as_deref() == Some(me) => {
            hub().send_desk_to(&who, json!({"t": "group_mark", "what": n("what").clamp(0, 2)}));
        }
        // it's hidden until it's called, and so are the others; or that has been switched on or off on one of them
        "out" | "tuck" => {
            let on = m["on"] == true;
            for id in host_of(me).map(|h| members(&h)).unwrap_or_default() {
                if m["do"] == "tuck" {
                    hub().send_desk_to(&id, json!({"t": "desk_set", "tuck": on}));
                } else if id != me && host_of(me).as_deref() == Some(me) {
                    hub().send_desk_to(&id, json!({"t": "group_out", "on": on}));
                }
            }
        }
        "play" | "post" | "hush" | "answering" | "carry" | "haul" => {
            // (that something is over is always passed on, or the others would wait for it)
            let over = m["on"] == false || m["id"] == "" || m["do"] == "hush" || m["over"].is_number();
            if !SAID.lock().unwrap().get_or_insert_default().entry(me.into()).or_default().room(chrono::Utc::now().timestamp_millis(), over) {
                return;
            }
            let host = host_of(me);
            let all = host.as_deref().map(members).unwrap_or_default();
            for (to, m) in together(me, m, host.as_deref(), &all, &hub().desk_ids(), chrono::Utc::now().timestamp_millis()) {
                hub().send_desk_to(&to, m);
            }
        }
        "up_here" | "up_off" | "up_play" | "up_sound" | "up_call" => {
            let first = SAID.lock().unwrap().get_or_insert_default().entry(me.into()).or_default().room(chrono::Utc::now().timestamp_millis(), m["do"] == "up_off");
            if first {
                crate::gather::from_desk(me, m);
            }
        }
        w @ ("open" | "bar") => {
            let mut o = if w == "open" { &OPEN } else { &BAR }.lock().unwrap();
            let l = o.get_or_insert_default();
            if m["on"] == true { l.insert(me.into()) } else { l.remove(me) };
            drop(o);
            tell();
        }
        // a face was clicked: the next message goes to that one. (On its own window, that opens the shared box too.)
        "pick" => {
            let Some(host) = host_of(&who) else { return };
            PICKED.lock().unwrap().get_or_insert_default().insert(host.clone(), who);
            tell();
            if m["open"] == true {
                hub().send_desk_to(&host, json!({"t": "desk_set", "chat": true}));
            } else if m["bar"] == true {
                hub().send_desk_to(&host, json!({"t": "group_bar"}));
            }
        }
        _ => {}
    }
}

// ------------------------------------------------------------ what they do together ---

/// How long (ms) after it's sent a game starts, so it has reached all of them.
const SOON: i64 = 180;

fn group_settings(cfg: &Config) -> grp::Settings {
    grp::Settings::from_json(&cfg.desktop.group_anim)
}
/// The Group Animations page's choices, as every Companion is told them.
pub fn group_set(cfg: &Config) -> Value {
    let mut m = group_settings(cfg).to_json();
    m["t"] = json!("group_set");
    m
}
/// Its place among those it's joined to, if it's the one that has their box: where each is, and which of them it is.
pub fn leads(id: &str) -> Option<(Vec<(i32, i32)>, usize)> {
    let cfg = hub().cfg();
    let groups = groups_now(&cfg);
    let g = group::of(&groups, id).filter(|g| g.len() > 1 && host(g, &cfg) == id)?;
    Some((g.iter().map(|c| (c.1, c.2)).collect(), g.iter().position(|c| c.0 == id)?))
}
/// The one that has the box in the first group there is.
pub fn a_leader() -> Option<String> {
    let cfg = hub().cfg();
    groups_now(&cfg).iter().find(|g| g.len() > 1).map(|g| host(g, &cfg))
}
/// One of the animations: its list (by name or number) and its number there.
fn which(m: &Value) -> Option<grp::Kind> {
    let part = match m["part"].as_str() {
        Some(s) => grp::PARTS.iter().find(|p| p.1 == s),
        None => grp::PARTS.get(usize::try_from(m["part"].as_u64()?).ok()?),
    }?;
    Some((part.0, u8::try_from(m["n"].as_u64()?).ok()?)).filter(|k| grp::built(*k))
}
/// How much each Companion has said about playing together lately.
static SAID: Mutex<Option<HashMap<String, Said>>> = Mutex::new(None);
#[derive(Default)]
struct Said {
    since: i64,
    many: u32,
}
impl Said {
    /// There's room for one more in this second. `over`: it's that something has ended, and there's a little more room for that.
    fn room(&mut self, now: i64, over: bool) -> bool {
        if !(0..1000).contains(&(now - self.since)) {
            *self = Said { since: now, many: 0 };
        }
        let ok = self.many < if over { 60 } else { 30 };
        self.many += u32::from(ok);
        ok
    }
}
/// What `me` said about playing together, for each that's to know. `all`: its group, if it's in one, whose box `host` has.
fn together(me: &str, m: &Value, host: Option<&str>, all: &[String], here: &[String], now: i64) -> Vec<(String, Value)> {
    let to = |l: &[String], m: Value| l.iter().map(|i| (i.clone(), m.clone())).collect::<Vec<_>>();
    let led = host == Some(me);
    let ours = |v: &Value| v.as_str().filter(|i| all.iter().any(|a| a == i)).map(String::from);
    match (m["do"].as_str().unwrap_or(""), m["on"].as_bool()) {
        ("play", _) if led => {
            // (an update, and the big ones, are gather.rs's)
            let Some((part, n)) = which(m).filter(|k| !matches!(k.0, grp::Part::Updates | grp::Part::Big | grp::Part::Calls)) else { return vec![] };
            let mut out = json!({"t": "group_play", "part": part as u8, "n": n, "seed": m["seed"].as_u64().unwrap_or(0).min(i32::MAX as u64), "at": now + SOON});
            // (who it's about: only those that are in it)
            match &m["with"] {
                Value::Array(l) => out["with"] = l.iter().filter_map(ours).collect(),
                one => {
                    if let Some(i) = ours(one) {
                        out["with"] = json!(i);
                    }
                }
            }
            to(all, out)
        }
        // a Message Animation: the one with the card has begun, or it's over there (grp/post.rs)
        ("post", _) if led => {
            let rest: Vec<String> = all.iter().filter(|i| *i != me).cloned().collect();
            if let Some(over) = m["over"].as_i64() {
                return to(&rest, json!({"t": "group_post", "over": over.clamp(1, 3)}));
            }
            let Some(n) = m["n"].as_i64().filter(|n| (1..=6).contains(n)) else { return vec![] };
            let words: String = m["words"].as_str().unwrap_or("").chars().take(120).collect();
            to(&rest, json!({"t": "group_post", "n": n, "lead": me, "at": m["at"].as_i64().unwrap_or(now).clamp(now - 2000, now + 1000), "pace": m["pace"].as_i64().unwrap_or(100).clamp(50, 200),
                "full": m["full"] == true, "windows": m["windows"] == true, "secs": m["secs"].as_i64().unwrap_or(0).clamp(0, 120), "words": words}))
        }
        ("hush", _) => to(all, json!({"t": "group_hush"})),
        ("answering", _) if led => match m["id"].as_str() {
            Some("") => to(all, json!({"t": "group_answering", "id": ""})),
            _ => ours(&m["id"]).map(|i| to(all, json!({"t": "group_answering", "id": i}))).unwrap_or_default(),
        },
        // (it may have joined as it was let go: that it isn't carried any more is told all the same)
        ("carry", Some(on)) if host.is_none() || !on => {
            let near = m["near"].as_str().filter(|i| on && *i != me && here.iter().any(|h| h == i)).unwrap_or("");
            let rest: Vec<String> = here.iter().filter(|i| *i != me).cloned().collect();
            to(&rest, json!({"t": "group_carry", "id": me, "on": on, "near": near}))
        }
        ("haul", Some(on)) => to(all, json!({"t": "group_haul", "id": me, "on": on})),
        _ => vec![],
    }
}
/// Play on the Group Animations page: the first group there is shows it.
fn group_show(v: &Value) -> Result<()> {
    let k = which(v).context("there's no such animation")?;
    let cfg = hub().cfg();
    let groups = groups_now(&cfg);
    let g = groups.first().context("your Companions aren't joined yet: put two on your desktop and drag one against the other, then press Play again")?;
    let cast = grp::idle::Cast { cells: g.iter().map(|c| (c.1, c.2)).collect(), seed: 0, lead: 0, shelf: None };
    if k.0 == grp::Part::Idle && !grp::idle::fits(k, &cast) {
        bail!("that one doesn't suit how your Companions are joined now: try it with more of them, fewer of them, or in another shape");
    }
    if !hub().send_desk_to(&host(g, &cfg), json!({"t": "group_show", "part": k.0 as u8, "n": k.1})) {
        bail!("that Companion isn't there just now");
    }
    Ok(())
}

// ------------------------------------------------------------ who a question is for ---

#[derive(Debug, PartialEq)]
enum Called {
    One(String),
    Everyone,
}
fn bare(w: &str) -> String {
    w.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}
/// "Sprout, name my fern" or "everyone, ...": who it starts by naming, and the rest. `sure`: they're in a group, so a name
/// at the start is enough; otherwise it needs a "hey" before it or a comma after it, as it may be an ordinary word.
fn called(text: &str, names: &[(String, String)], sure: bool) -> Option<(Called, String)> {
    let mut at = 0;
    let mut words: Vec<(&str, usize)> = vec![];
    for w in text.split_whitespace().take(7) {
        at += text[at..].find(w)? + w.len();
        words.push((w, at));
    }
    let hey = words.first().is_some_and(|w| ["hey", "hi", "ok", "okay", "ask"].contains(&bare(w.0).as_str())) as usize;
    let mut best: Option<(usize, Called)> = None;
    for n in 1..=3 {
        let Some(some) = words.get(hey..hey + n) else { break };
        let t = some.iter().map(|w| bare(w.0)).collect::<Vec<_>>().join(" ");
        let marked = sure || hey > 0 || some.last().is_some_and(|w| w.0.ends_with([',', ':', '.', '!']));
        if !marked || t.is_empty() {
            continue;
        }
        if let Some((id, _)) = names.iter().find(|(_, x)| x.split_whitespace().map(bare).collect::<Vec<_>>().join(" ") == t) {
            best = Some((hey + n, Called::One(id.clone())));
        } else if ["everyone", "everybody"].contains(&t.as_str()) {
            best = Some((hey + n, Called::Everyone));
        }
    }
    let (n, who) = best?;
    let rest = text[words[n - 1].1..].trim_start_matches(|c: char| c.is_whitespace() || ",:.!-".contains(c)).trim();
    let mut c = rest.chars();
    let first = c.next().filter(|_| rest.chars().any(char::is_alphanumeric))?;
    Some((who, first.to_uppercase().chain(c).collect()))
}

/// Only "stop", in so many words.
pub fn says_stop(t: &str) -> bool {
    let w: Vec<String> = t.split_whitespace().map(bare).filter(|w| !w.is_empty() && w != "please").collect();
    ["stop", "stop it", "stop that", "stop now", "stop talking", "stop thinking"].contains(&w.join(" ").as_str())
}
/// "Stop", or "Sprout, stop", heard or typed on `me`: who's to stop ("": whoever is busy).
pub fn stopping(me: &str, text: &str) -> Option<String> {
    let cfg = hub().cfg();
    let mut names: Vec<(String, String)> = list(&cfg).into_iter().map(|c| (c.id.clone(), name(&c.id, &cfg))).collect();
    names.push((me.into(), cfg.voice.wake_phrase.trim_start_matches("Hey ").into()));
    stop_in(text, &names)
}
fn stop_in(text: &str, names: &[(String, String)]) -> Option<String> {
    if says_stop(text) {
        return Some(String::new());
    }
    let (who, rest) = called(text, names, true)?;
    says_stop(&rest).then(|| if let Called::One(id) = who { id } else { String::new() })
}

/// Where a question asked on one of them goes.
#[derive(Debug, PartialEq)]
pub enum Goes {
    /// answered there, by each of these in turn: which, the question, and who else in the group its answer is from (they have the same AI)
    Here(Vec<(String, String, Vec<String>)>),
    /// to another one's window
    To(String, String),
}
/// What's to be done with this question, asked on Companion `me`. `one`: it's for that one, whatever it says. `all`: for all
/// the AIs, so in a group the main one leads. None: just answer it.
pub fn plan(me: &str, text: &str, one: Option<&str>, all: bool) -> Option<Goes> {
    let cfg = hub().cfg();
    if !more_than_one(&cfg) {
        return None;
    }
    let host = host_of(me);
    let group = host.as_deref() == Some(me);
    if let Some(id) = one.filter(|i| group || *i != me) {
        return Some(match (group && members(me).iter().any(|m| m == id), host_of(id)) {
            (true, _) => Goes::Here(vec![(id.into(), text.into(), vec![])]),
            // (its box is another's: that finds it by its name)
            (_, Some(h)) if h != id => Goes::To(h, format!("{}, {text}", name(id, &cfg))),
            _ => Goes::To(id.into(), text.into()),
        });
    }
    // asked by voice on one whose group has its box on another: it's answered there, by this one if no other was named
    if let Some(h) = host.filter(|_| !group) {
        from_desk(&h, &json!({"do": "pick", "id": me}));
        return Some(Goes::To(h, text.into()));
    }
    let names: Vec<(String, String)> = list(&cfg).into_iter().map(|c| (c.id.clone(), name(&c.id, &cfg))).collect();
    let who = if cfg.desktop.by_name { called(text, &names, group) } else { None };
    if group {
        let l = members(me);
        return Some(match who {
            // (the box is the main one's, whoever is picked)
            Some((Called::One(id), q)) if all && l.contains(&id) => Goes::Here(vec![(me.into(), q, vec![])]),
            None if all => Goes::Here(vec![(me.into(), text.into(), vec![])]),
            // something to do rather than to answer is done once
            Some((Called::Everyone, q)) if crate::taskgroups::heard(&q).is_some() || crate::aim::certain(&q) => Goes::Here(vec![(me.into(), q, vec![])]),
            Some((Called::Everyone, q)) => Goes::Here(alike(l, &cfg).into_iter().map(|i| (i[0].clone(), q.clone(), i[1..].to_vec())).collect()),
            // (and what's said next is for that one too)
            Some((Called::One(id), q)) if l.contains(&id) => {
                chosen(&id);
                Goes::Here(vec![(id, q, vec![])])
            }
            Some((Called::One(id), q)) if hub().desk_ids().contains(&id) => away(id, q, text),
            _ => Goes::Here(vec![(picked(me), text.into(), vec![])]),
        });
    }
    match who {
        Some((Called::One(id), q)) if id == me => Some(Goes::Here(vec![(id, q, vec![])])),
        Some((Called::One(id), q)) if hub().desk_ids().contains(&id) => Some(away(id, q, text)),
        _ => None,
    }
}
/// Which would answer this, asked on `me` as it's written so far: as `plan` has it, but nothing comes of it.
pub fn would_answer(me: &str, text: &str, all: bool) -> Vec<String> {
    let cfg = hub().cfg();
    let group = host_of(me).as_deref() == Some(me);
    if all || !more_than_one(&cfg) {
        return vec![me.into()];
    }
    let names: Vec<(String, String)> = list(&cfg).into_iter().map(|c| (c.id.clone(), name(&c.id, &cfg))).collect();
    // (a name with nothing after it yet counts too)
    match Some(()).filter(|_| cfg.desktop.by_name).and_then(|_| called(&format!("{text} x"), &names, group)) {
        Some((Called::Everyone, _)) if group => alike(members(me), &cfg).into_iter().filter_map(|l| l.into_iter().next()).collect(),
        Some((Called::One(id), _)) if hub().desk_ids().contains(&id) => vec![id],
        _ => vec![next_one(me)],
    }
}
/// These, with those that have the same AIs together: they're asked once, and the answer is from all of them.
fn alike(l: Vec<String>, cfg: &Config) -> Vec<Vec<String>> {
    let mut out: Vec<(Vec<String>, Vec<String>)> = vec![];
    for id in l {
        // (Local Only: it's the same one, whichever is asked)
        let mut a = if cfg.ai.local.only() { vec![crate::ollama::ID.to_string()] } else { ais(&id, cfg) };
        // (nor are those that have different things to do in a task group)
        a.push(crate::taskgroups::part_of(&id));
        match out.iter_mut().find(|x| x.0 == a) {
            Some(x) => x.1.push(id),
            None => out.push((a, vec![id])),
        }
    }
    out.into_iter().map(|x| x.1).collect()
}
/// To this one, or to its group's box, which finds it by its name again.
fn away(id: String, q: String, text: &str) -> Goes {
    match host_of(&id) {
        Some(h) if h != id => Goes::To(h, text.into()),
        _ => Goes::To(id, q),
    }
}
/// What the other Companions are called by: "Hey Sprout" said to this one is for that one, and so are its own wake words.
pub fn others(me: &str, cfg: &Config) -> Vec<(String, String)> {
    let named = more_than_one(cfg) && cfg.desktop.by_name;
    let here = hub().desk_ids();
    let mut l = vec![];
    for c in list(cfg).into_iter().filter(|c| c.id != me && here.contains(&c.id)) {
        if named {
            l.push((c.id.clone(), format!("Hey {}", name(&c.id, cfg))));
        }
        if !c.own.phrase.is_empty() {
            l.extend([c.own.phrase, c.own.like].into_iter().filter(|p| !p.is_empty()).map(|p| (c.id.clone(), p)));
        }
    }
    l
}
/// "Hey <its own name>", when there's more than one.
pub fn own_phrase(me: &str, cfg: &Config) -> Option<String> {
    (more_than_one(cfg) && cfg.desktop.by_name).then(|| format!("Hey {}", name(me, cfg)))
}
/// Who was called by what `me` heard: the one (None: `me`), whether that was by a name of its own, and what was said after it.
/// `mine` and `theirs`: the phrases, as `bots::phrases` and `others` have them. What was heard just so comes before what's only
/// like it, and a name before the wake word they share: "Hey Sprout" is never for Sprite, or for whoever checked it first.
pub fn who_woke(heard: &str, me: &str, mine: &[(String, bool)], theirs: &[(String, String)], cfg: &Config) -> Option<(Option<String>, bool, String)> {
    let name = own_phrase(me, cfg).filter(|_| is(me)).map(|n| n.to_lowercase());
    let named = |m: &(String, bool)| m.1 || name.as_ref() == Some(&m.0.to_lowercase());
    for near in [false, true] {
        let hear = |p: &str| crate::speech::find_wake_as(heard, p, near);
        let own = mine.iter().filter(|m| named(m)).find_map(|m| Some((None, true, hear(&m.0)?)));
        let other = || theirs.iter().find_map(|(id, p)| Some((Some(id.clone()), true, hear(p)?)));
        let shared = || mine.iter().find_map(|m| Some((None, false, hear(&m.0)?)));
        if let Some(x) = own.or_else(other).or_else(shared) {
            return Some(x);
        }
    }
    None
}
/// Whose window sees to the wake word they share, whichever of them was the first to make it out: the Main Companion's (in a
/// group, for the one that's picked), or this one's if that doesn't listen.
pub fn for_anyone(me: &str) -> String {
    let id = hub().lead_desk().filter(|l| hub().desk_settings_of(l)["wake"] != false).unwrap_or_else(|| me.into());
    host_of(&id).unwrap_or(id)
}
/// It was asked by its name: in a group it's the one that's spoken to from now on, the one with the box as much as the rest.
pub fn chosen(id: &str) {
    if let Some(host) = host_of(id) {
        from_desk(&host, &json!({"do": "pick", "id": id}));
    }
}
/// It was called with nothing asked yet: it listens. In a group, the shared box does that for it. `named`: by its own name.
pub fn wake(id: &str, named: bool) {
    if named {
        chosen(id);
    }
    let host = host_of(id).unwrap_or_else(|| id.into());
    hub().send_desk_to(&host, json!({"t": "wake", "listen": true}));
}

// ------------------------------------------------------------ telling them, and the app ---

static TOLD: Mutex<(String, String)> = Mutex::new((String::new(), String::new()));

/// Tell every one who else there is, who's joined to whom and whose box is open, if that has changed.
pub fn tell() {
    let cfg = hub().cfg();
    let here = hub().desk_ids();
    let lead = hub().lead_desk().unwrap_or_default();
    let main = main_id(&cfg);
    // (in a task group, the one with its box is the main one of those)
    let groups = groups_now(&cfg);
    let hosts: Vec<(String, bool)> = groups.iter().flat_map(|g| {
        let h = host(g, &cfg);
        g.iter().filter(|_| crate::taskgroups::host_in(g).is_some()).map(move |c| (c.0.clone(), c.0 == h)).collect::<Vec<_>>()
    }).collect();
    let is_main = |id: &str| hosts.iter().find(|h| h.0 == id).map_or(id == main, |h| h.1);
    for l in [&OPEN, &BAR] {
        l.lock().unwrap().get_or_insert_default().retain(|h| here.contains(h));
    }
    let l: Vec<Value> = if !more_than_one(&cfg) { vec![] } else {
        list(&cfg).into_iter().filter(|c| here.contains(&c.id)).map(|c| {
            let (s, a) = (hub().desk_settings_of(&c.id), ais(&c.id, &cfg));
            json!({"id": c.id, "name": name(&c.id, &cfg), "main": is_main(&c.id), "eye": s["eye"].as_i64().unwrap_or(-1), "theme": s["theme"].as_i64().unwrap_or(2), "upright": s["upright"] == true, "ai": a[0], "ais": a.len(), "label": if a.len() > 1 { format!("{} AIs", a.len()) } else { crate::ai::display_name(&a[0]).to_string() }, "size": s["size"].as_u64().unwrap_or(280), "edge": s["edge"] != false, "tuck": s["tuck"] == true, "part": crate::taskgroups::part_of(&c.id)})
        }).collect()
    };
    let groups: Vec<Value> = groups.iter().map(|g| {
        let h = host(g, &cfg);
        let order = crate::taskgroups::order_in(&h).unwrap_or_else(|| cfg.desktop.order.clone());
        json!({"cells": g, "host": h, "open": OPEN.lock().unwrap().get_or_insert_default().contains(&h), "bar": BAR.lock().unwrap().get_or_insert_default().contains(&h), "to": picked(&h), "order": order})
    }).collect();
    let quiet: Vec<String> = list(&cfg).into_iter().filter(|c| c.no_banner).map(|c| c.id).collect();
    let m = json!({"t": "companions", "list": l, "groups": groups, "tasks": crate::taskgroups::for_desks(&cfg), "no_banner": quiet});
    let tasks: HashMap<String, Value> = here.iter().map(|id| (id.clone(), crate::taskgroups::for_desk(id, &cfg))).collect();
    let text = format!("{here:?}{m}{}", json!(tasks));
    let mut told = TOLD.lock().unwrap();
    if told.0 != text {
        for id in &here {
            let mut m = m.clone();
            m["me"] = json!(id);
            m["task"] = tasks[id].clone();
            hub().send_desk_to(id, m);
        }
        told.0 = text;
    }
    // the stickies are the main one's: they go from one to the other
    let moved = told.1 != lead && !lead.is_empty();
    told.1 = lead.clone();
    drop(told);
    if moved {
        for id in here.iter().filter(|i| **i != lead) {
            hub().send_desk_to(id, json!({"t": "stickies", "dark": false, "items": []}));
        }
        crate::notes::to_desk(true);
    }
}
/// The same, whether or not it has changed.
pub fn tell_again() {
    TOLD.lock().unwrap().0.clear();
    tell();
}

/// For the app's page.
pub fn state(cfg: &Config) -> Value {
    let (here, main) = (hub().desk_ids(), main_id(cfg));
    let l: Vec<Value> = list(cfg).into_iter().map(|c| {
        let a = own_ais(&c.id, cfg);
        let picks = if c.ais.is_empty() { a.iter().map(|x| if *x == cfg.ai.platform { String::new() } else { x.clone() }).collect() } else { c.ais.clone() };
        let s = hub().desk_settings_of(&c.id);
        json!({"id": c.id, "name": name(&c.id, cfg), "main": c.id == main, "on": !c.off, "banner": !c.no_banner, "connected": here.contains(&c.id), "eye": c.eye.map(i64::from).or(s["eye"].as_i64()).unwrap_or(-1), "upright": c.upright.or(s["upright"].as_bool()).unwrap_or(false), "ais": a, "picks": picks, "own": c.own, "state": s})
    }).collect();
    json!({"list": l, "by_name": cfg.desktop.by_name, "separate": cfg.desktop.separate, "eyes": EYES.map(|e| json!([e.0, e.1])), "group_anim": group_settings(cfg).to_json(), "joined": !groups_now(cfg).is_empty()})
}

/// What's saved about them, as it's changed.
pub(crate) struct Kept {
    pub(crate) list: Vec<Companion>,
    main: String,
    by_name: bool,
    separate: bool,
    groups: Vec<Vec<Cell>>,
    order: Vec<String>,
    group_anim: Value,
}
impl Kept {
    fn at(&mut self, id: &str) -> Result<&mut Companion> {
        self.list.iter_mut().find(|c| c.id == id).context("that Companion isn't here any more")
    }
}
fn change<T>(f: impl FnOnce(&mut Kept) -> Result<T>) -> Result<T> {
    let saving = hub().saving();
    let (mut raw, d) = (hub().raw(), hub().cfg());
    let mut k = Kept { list: list(&d), main: d.desktop.main.clone(), by_name: d.desktop.by_name, separate: d.desktop.separate, groups: d.desktop.groups.clone(), order: d.desktop.order.clone(), group_anim: d.desktop.group_anim.clone() };
    let r = f(&mut k)?;
    if !raw["desktop"].is_object() {
        raw["desktop"] = json!({});
    }
    for (key, v) in [("companions", json!(k.list)), ("main", json!(k.main)), ("by_name", json!(k.by_name)), ("separate", json!(k.separate)), ("groups", json!(k.groups)), ("order", json!(k.order))] {
        raw["desktop"][key] = v;
    }
    if !k.group_anim.is_null() {
        raw["desktop"]["group_anim"] = k.group_anim;
    }
    hub().write_raw(raw)?;
    drop(saving);
    tell();
    crate::desk::poke();
    hub().event(json!({"k": "state"}));
    Ok(r)
}

/// Join them, or take them apart, for a task group.
pub(crate) fn regroup(f: impl FnOnce(&mut Vec<Vec<Cell>>)) -> Result<()> {
    change(|k| {
        f(&mut k.groups);
        Ok(())
    })
}

/// Its look was changed on its own settings page: the card says the same.
pub fn look_changed(id: &str, eye: Option<i32>, upright: Option<bool>) {
    if several() {
        let _ = change(|k| {
            let c = k.at(id)?;
            c.eye = if upright.is_some() { eye.or(c.eye) } else { eye };
            c.upright = upright.or(c.upright);
            Ok(())
        });
    }
}
/// Its own eyes, as it's told when it starts.
pub fn look(id: &str, cfg: &Config) -> Option<Value> {
    let c = get(id, cfg).filter(|_| more_than_one(cfg))?;
    let mut m = json!({"t": "desk_set"});
    if let Some(e) = c.eye {
        (m["own_look"], m["eye"]) = (json!(true), json!(e));
    }
    if let Some(u) = c.upright {
        m["upright"] = json!(u);
    }
    (c.eye.is_some() || c.upright.is_some()).then_some(m)
}
/// Put it on the desktop, or away. The last one there going away is the same as switching them all off.
pub fn show(id: &str, yes: bool) -> Result<()> {
    let cfg = hub().cfg();
    if more_than_one(&cfg) && (yes || on(&cfg).iter().any(|i| i != id)) {
        change(|k| {
            k.at(id)?.off = !yes;
            // the others stay away if they all were
            if yes && !cfg.desktop.on {
                k.list.iter_mut().for_each(|c| c.off = c.id != id);
            }
            Ok(())
        })?;
        if !yes || cfg.desktop.on {
            return Ok(());
        }
    }
    hub().save(&json!({"desktop": {"on": yes}}))
}

/// A name that can be called out: not another's, and not what the AIs or everyone are called by.
fn good_name(v: &Value, id: &str, cfg: &Config) -> Result<String> {
    let n = bots::clean(v, 20);
    if !n.chars().any(char::is_alphanumeric) {
        bail!("a Companion needs a name");
    }
    if crate::askall::taken(&n) || ["everyone", "everybody"].contains(&bare(&n).as_str()) {
        bail!("\u{201c}{n}\u{201d} is for asking all of them, or an AI: choose another name");
    }
    let same = |x: &str| bare(x) == bare(&n);
    if list(cfg).iter().any(|c| c.id != id && same(&name(&c.id, cfg))) || bots::all().iter().any(|b| b.id != bots::MAIN && same(&bots::name_of(&b.id, cfg))) {
        bail!("something else is called {n} already");
    }
    if !same(&name(id, cfg)) {
        crate::intercom::not_a_group(&n)?;
        crate::taskgroups::not_one(&n)?;
    }
    Ok(n)
}

/// The settings of each sub-tab that go to the others with "Copy These to All Companions" (its name, AIs, eye colour and place stay its own).
fn copied(part: &str) -> &'static [&'static str] {
    match part {
        "window" => &["size", "on_top", "tuck"],
        "look" => &["brightness", "volume", "motion", "cues", "follow", "edge", "follow_pointer", "playful"],
        "anim" => &["anim"],
        "show" => &["show"],
        _ => &[],
    }
}

/// A change from the app.
pub async fn act(v: &Value) -> Result<Value> {
    let id = v["id"].as_str().unwrap_or("").to_string();
    let cfg = hub().cfg();
    match v["op"].as_str().unwrap_or("") {
        "add" => {
            let main = main_id(&cfg);
            let l = list(&cfg);
            // (never the id of one that was removed: its chats are still in the folder, and would come up in this one)
            let used = |i: &str| ["desktop", "chats", "chats_group"].iter().any(|k| hub().config_path().with_file_name(file(k, i)).exists());
            let id = (2..).map(|n| format!("{DESK}{n}")).find(|i| !l.iter().any(|c| c.id == *i) && !used(i)).unwrap_or_default();
            // (a name that's been asked for, or the next of its own)
            let n = if v["name"].as_str().is_some_and(|n| !n.trim().is_empty()) {
                good_name(&v["name"], &id, &cfg)?
            } else {
                NAMES.iter().map(|n| n.to_string()).chain((2..).map(|n| format!("Companion {n}"))).find(|n| good_name(&json!(n), &id, &cfg).is_ok()).unwrap_or_default()
            };
            let eye = EYES[1..].iter().map(|e| e.1).find(|e| !l.iter().any(|c| c.eye == Some(*e))).unwrap_or(EYES[l.len() % EYES.len()].1);
            // it starts as the main one is, but in its own colour and place, and leaving the listening to that one
            let mut s = hub().desk_settings_of(&main);
            if let Some(m) = s.as_object_mut() {
                for k in ["t", "x", "y", "stickies", "mics", "mic_test", "wake", "tuck"] {
                    m.remove(k);
                }
                (m.insert("own_look".into(), json!(true)), m.insert("eye".into(), json!(eye)));
                crate::files::write(&hub().config_path().with_file_name(file("desktop", &id)), &serde_json::to_string_pretty(&s)?).context("saving its settings")?;
            }
            hub().forget_desk(&id);
            let name = n.clone();
            change(|k| {
                k.list.push(Companion { id: id.clone(), name: n, eye: Some(eye), ..Default::default() });
                Ok(())
            })?;
            crate::news::tell(&[], crate::news::News::new("newbot", "NEW ARRIVAL", format!("Say hello to {name}")));
        }
        "remove" => {
            if id == DESK {
                bail!("the first Companion stays: switch it off instead");
            }
            change(|k| {
                k.at(&id)?;
                k.list.retain(|c| c.id != id);
                group::leave(&mut k.groups, &id);
                k.order.retain(|i| *i != id);
                if k.main == id {
                    k.main = DESK.into();
                }
                Ok(())
            })?;
            hub().forget_desk(&id);
        }
        "main" => {
            if !known(&id) {
                bail!("that Companion isn't here any more");
            }
            change(|k| {
                k.main = id.clone();
                Ok(())
            })?;
        }
        "options" => change(|k| {
            k.by_name = v["by_name"].as_bool().unwrap_or(k.by_name);
            k.separate = v["separate"].as_bool().unwrap_or(k.separate);
            Ok(())
        })?,
        "group_anim" => {
            if !v["change"].is_object() {
                bail!("nothing to change");
            }
            change(|k| {
                let mut s = grp::Settings::from_json(&k.group_anim);
                s.change(&v["change"]);
                k.group_anim = s.to_json();
                Ok(())
            })?;
            hub().send_desks(group_set(&hub().cfg()));
        }
        "group_play" => match which(v) {
            Some(k @ (grp::Part::Updates | grp::Part::Big | grp::Part::Calls, _)) => crate::gather::play(k).await?,
            _ => group_show(v)?,
        },
        "copy" => {
            let from = hub().desk_settings_of(&id);
            let keys = copied(v["part"].as_str().unwrap_or(""));
            if keys.is_empty() || !known(&id) {
                bail!("nothing to copy");
            }
            for c in list(&cfg).iter().filter(|c| c.id != id) {
                let mut m = json!({"t": "desk_set"});
                let path = hub().config_path().with_file_name(file("desktop", &c.id));
                let mut kept = hub().desk_settings_of(&c.id);
                for k in keys {
                    match from[*k].as_object() {
                        Some(o) => {
                            let last = kept[*k]["last"].clone();
                            kept[*k] = json!(o);
                            if !last.is_null() {
                                kept[*k]["last"] = last;
                            }
                            o.iter().filter(|(x, _)| *x != "last").for_each(|(x, v)| m[format!("{k}_{x}")] = v.clone());
                        }
                        None if !from[*k].is_null() => (kept[*k], m[*k]) = (from[*k].clone(), from[*k].clone()),
                        None => {}
                    }
                }
                // one that's there saves them itself
                if !hub().send_desk_to(&c.id, m) {
                    crate::files::write(&path, &serde_json::to_string_pretty(&kept)?).context("saving its settings")?;
                    hub().forget_desk(&c.id);
                }
            }
        }
        "set" => {
            if let Some(yes) = v["on"].as_bool() {
                show(&id, yes)?;
            }
            let new = if v["name"].is_string() { Some(good_name(&v["name"], &id, &cfg)?) } else { None };
            let eye = v["eye"].as_i64().map(|e| e.clamp(-1, 0xFF_FFFF) as i32).map(seen);
            let upright = v["upright"].as_bool();
            let banner = v["banner"].as_bool();
            let ais = match v["ais"].as_array() {
                Some(l) => Some(bots::pick_ais(&own_ais(&id, &cfg), &get(&id, &cfg).map(|c| c.ais).unwrap_or_default(), l, &cfg)?),
                None => None,
            };
            let was = own(&id, &cfg);
            let mut its = was.clone();
            its.set(&id, v, &cfg)?;
            if its.place != was.place {
                crate::intercom::not_a_group(&its.place)?;
            }
            if new.is_some() || eye.is_some() || upright.is_some() || banner.is_some() || ais.is_some() || its != was {
                change(|k| {
                    let c = k.at(&id)?;
                    c.name = new.clone().unwrap_or(std::mem::take(&mut c.name));
                    c.eye = eye.or(c.eye);
                    c.upright = upright.or(c.upright);
                    c.no_banner = banner.map_or(c.no_banner, |b| !b);
                    c.ais = ais.unwrap_or(std::mem::take(&mut c.ais));
                    c.own = its.clone();
                    Ok(())
                })?;
                if its != was {
                    crate::own::told(&id);
                    crate::intercom::place_moved(&was.place, &its.place);
                }
            }
            if let Some(e) = eye {
                hub().send_desk_to(&id, json!({"t": "desk_set", "own_look": true, "eye": e}));
            }
            if let Some(u) = upright {
                hub().send_desk_to(&id, json!({"t": "desk_set", "upright": u}));
            }
            names_and_ais();
        }
        _ => bail!("unknown change"),
    }
    Ok(state(&hub().cfg()))
}
/// Tell each what it's called and which AI goes first on it.
pub fn names_and_ais() {
    let cfg = hub().cfg();
    for id in hub().desk_ids() {
        hub().send_desk_to(&id, json!({"t": "name", "name": name(&id, &cfg)}));
        let a = crate::taskgroups::ai_of(&id).unwrap_or_else(|| if more_than_one(&cfg) { own_ais(&id, &cfg).remove(0) } else { cfg.ai.platform.clone() });
        hub().send_desk_to(&id, json!({"t": "ai", "name": crate::ai::display_name(&a)}));
    }
    tell();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_may_play_together() {
        let ids = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // desk and desk2 are joined, desk3 is on its own
        let (all, here) = (ids(&["desk", "desk2"]), ids(&["desk", "desk2", "desk3"]));
        let say = |me: &str, m: Value| {
            let g = me != "desk3";
            together(me, &m, g.then_some("desk"), if g { &all } else { &[] }, &here, 1000)
        };
        let who = |l: Vec<(String, Value)>| l.into_iter().map(|x| x.0).collect::<Vec<_>>();
        let play = json!({"do": "play", "part": 0, "n": 3, "seed": 5_000_000_000u64, "with": ["desk2", "desk3"]});
        let l = say("desk", play.clone());
        assert_eq!(l[0].1, json!({"t": "group_play", "part": 0, "n": 3, "seed": i32::MAX, "at": 1180, "with": ["desk2"]}));
        assert!(l[0].1 == l[1].1 && who(l) == all);
        assert!(say("desk2", play.clone()).is_empty() && say("desk3", play).is_empty(), "only the one with the box");
        for bad in [json!({"part": 4, "n": 0}), json!({"part": 0, "n": 99}), json!({"part": -1, "n": 0}), json!({"n": 0}), json!({"part": 0, "n": 256})] {
            let mut m = bad.clone();
            m["do"] = json!("play");
            assert!(say("desk", m).is_empty(), "{bad}");
        }
        // a Message Animation goes to the others, and only from the one with the card
        let l = say("desk", json!({"do": "post", "n": 6, "at": 99_999, "pace": 900, "secs": -4, "words": "x".repeat(500), "full": true}));
        assert_eq!(l, vec![("desk2".to_string(), json!({"t": "group_post", "n": 6, "lead": "desk", "at": 2000, "pace": 200, "full": true, "windows": false, "secs": 0, "words": "x".repeat(120)}))]);
        assert_eq!(say("desk", json!({"do": "post", "over": 9}))[0].1, json!({"t": "group_post", "over": 3}));
        assert!(say("desk2", json!({"do": "post", "n": 1})).is_empty() && say("desk", json!({"do": "post", "n": 7})).is_empty() && say("desk3", json!({"do": "post", "over": 1})).is_empty());
        assert_eq!((who(say("desk2", json!({"do": "hush"}))), say("desk3", json!({"do": "hush"})).len()), (all.clone(), 0));
        assert_eq!(say("desk", json!({"do": "answering", "id": "desk2"}))[1].1, json!({"t": "group_answering", "id": "desk2"}));
        assert_eq!(say("desk", json!({"do": "answering", "id": ""})).len(), 2);
        for (me, id) in [("desk2", "desk2"), ("desk3", "desk3"), ("desk", "desk3"), ("desk", "x")] {
            assert!(say(me, json!({"do": "answering", "id": id})).is_empty(), "{me} {id}");
        }
        let l = say("desk3", json!({"do": "carry", "on": true, "near": "desk2"}));
        assert_eq!(l[0].1, json!({"t": "group_carry", "id": "desk3", "on": true, "near": "desk2"}));
        assert_eq!(who(l), all);
        assert_eq!(say("desk3", json!({"do": "carry", "on": true, "near": "desk9"}))[0].1["near"], "");
        // one that's joined isn't carried about by itself, but it may have joined as it was let go
        assert!(say("desk2", json!({"do": "carry", "on": true})).is_empty() && say("desk3", json!({"do": "carry", "on": 1})).is_empty());
        assert_eq!(who(say("desk2", json!({"do": "carry", "on": false}))), ids(&["desk", "desk3"]));
        assert_eq!(say("desk2", json!({"do": "haul", "on": true}))[0].1, json!({"t": "group_haul", "id": "desk2", "on": true}));
        assert!(say("desk3", json!({"do": "haul", "on": true})).is_empty());
    }

    #[test]
    fn group_animations_not_too_many() {
        let mut s = Said::default();
        let told = |s: &mut Said, now: i64, over: bool| (0..100).filter(|_| s.room(now, over)).count();
        assert_eq!(told(&mut s, 5_000, false), 30);
        // the next second there's room again, and what's over still gets through after too many of the rest
        assert_eq!(told(&mut s, 6_100, false), 30);
        assert!(s.room(6_200, true) && !s.room(6_300, false));
        // (the clock was put back)
        assert_eq!(told(&mut s, 1_000, true), 60);
    }
    #[test]
    fn group_animations_settings() {
        let c = |v: Value| group_set(&serde_json::from_value::<Config>(json!({"token": "x", "pages": [], "desktop": v})).unwrap());
        let usual = c(json!({}));
        assert_eq!((&usual["t"], &usual["speed"], &usual["like_idle"]), (&json!("group_set"), &json!(100), &json!(0)));
        // damaged ones are as usual, and never stop the rest of the settings from being read
        for bad in [json!(null), json!("x"), json!([1, 2]), json!(7), json!({"speed": "fast", "on": 3, "like_idle": {}})] {
            assert_eq!(c(json!({"group_anim": bad})), usual, "{bad}");
        }
        assert_eq!(c(json!({"group_anim": {"speed": 150, "pick": "x"}}))["speed"], 150);
        assert_eq!(which(&json!({"part": "side", "n": 8})), Some((grp::Part::Side, 8)));
        assert_eq!(which(&json!({"part": "x", "n": 0})), None);
    }

    #[test]
    fn who_is_called() {
        let l: Vec<(String, String)> = [("desk", "Budai"), ("desk2", "Sprout"), ("desk3", "Little Pip")].map(|(a, b)| (a.into(), b.into())).to_vec();
        let one = |i: &str, q: &str| Some((Called::One(i.into()), q.to_string()));
        assert_eq!(called("Sprout, name my fern.", &l, false), one("desk2", "Name my fern."));
        assert_eq!(called("hey sprout what's the weather", &l, false), one("desk2", "What's the weather"));
        assert_eq!(called("Sprout recipes for lunch", &l, false), None, "an ordinary word");
        assert_eq!(called("sprout name my fern", &l, true), one("desk2", "Name my fern"));
        assert_eq!(called("Little Pip: how tall is a giraffe?", &l, false), one("desk3", "How tall is a giraffe?"));
        assert_eq!(called("Everyone, best time to water it?", &l, true), Some((Called::Everyone, "Best time to water it?".into())));
        for t in ["Sprout", "Sprout, ?", "", "Pip, hello", "What does Sprout, the plant, eat"] {
            assert_eq!(called(t, &l, true), None, "{t}");
        }
    }

    #[test]
    fn who_is_woken() {
        let cfg: Config = serde_json::from_value(json!({"token": "x", "pages": [], "desktop": {"companions": [{"id": "desk", "name": "Budai"}, {"id": "desk2", "name": "Sprout"}, {"id": "desk3", "name": "Sprouts"}]}})).unwrap();
        let p = |l: &[(&str, bool)]| l.iter().map(|(a, b)| (a.to_string(), *b)).collect::<Vec<_>>();
        let t = |l: &[(&str, &str)]| l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        let said = |h: &str, me: &str, m: &[(&str, bool)], o: &[(&str, &str)]| who_woke(h, me, &p(m), &t(o), &cfg).map(|w| (w.0.unwrap_or_default(), w.1, w.2));
        // the wake word they share is the main one's name as well: it's for that one, on whichever it was heard
        let (one, three) = ([("Hey Budai", false)], [("Hey Budai", false), ("Hey Sprouts", true)]);
        let (o1, o3) = ([("desk2", "Hey Sprout"), ("desk3", "Hey Sprouts")], [("desk", "Hey Budai"), ("desk2", "Hey Sprout")]);
        assert_eq!(said("Hey Budai.", "desk", &one, &o1), Some(("".into(), true, "".into())));
        assert_eq!(said("Hey Budai, time?", "desk3", &three, &o3), Some(("desk".into(), true, "Time?".into())));
        // names that are nearly the same
        assert_eq!(said("Hey Sprout.", "desk3", &three, &o3), Some(("desk2".into(), true, "".into())));
        assert_eq!(said("Hey Sprouts.", "desk3", &three, &o3), Some(("".into(), true, "".into())));
        // only nearly heard right; the shared one; and nobody's
        assert_eq!(said("Hey Sprour.", "desk", &one, &o1), Some(("desk2".into(), true, "".into())));
        assert_eq!(said("Hey Desk bot.", "desk2", &[("Hey Desk bot", false), ("Hey Sprout", true)], &o3), Some(("".into(), false, "".into())));
        assert_eq!(said("Good morning.", "desk", &one, &o1), None);
    }

    #[test]
    fn who_is_to_stop() {
        let l: Vec<(String, String)> = [("desk", "Budai"), ("desk2", "Sprout")].map(|(a, b)| (a.into(), b.into())).to_vec();
        let s = |t: &str| stop_in(t, &l);
        assert_eq!((s("Stop."), s("stop it please"), s("Everyone, stop")), (Some("".into()), Some("".into()), Some("".into())));
        assert_eq!((s("Sprout, stop!"), s("hey Budai stop talking")), (Some("desk2".into()), Some("desk".into())));
        for t in ["stop the music", "Sprout, stop the timer", "Sprout", "don't stop", "", "bus stop"] {
            assert_eq!(s(t), None, "{t}");
        }
    }

    #[test]
    fn dark_eyes_are_lightened() {
        assert!(EYES.iter().all(|e| seen(e.1) == e.1), "none of ours is");
        assert_eq!((seen(-1), seen(0xFF5FD2), seen(0)), (-1, 0xFF5FD2, 0x6E6E6E));
        let c = seen(0x00_1080);
        assert!(c & 255 > (c >> 16) + 40 && seen(c) == c, "still blue: {c:06x}");
    }

    #[test]
    fn which_there_are() {
        let c = |d: Value| serde_json::from_value::<Config>(json!({"token": "x", "pages": [], "desktop": d})).unwrap();
        // the settings as they've always been: the one, as before
        let one = c(json!({"on": true}));
        assert!(!more_than_one(&one));
        assert_eq!((on(&one), main_id(&one)), (vec!["desk".to_string()], "desk".to_string()));
        assert!(on(&c(json!({"on": false}))).is_empty());
        let l = json!([{"id": "desk", "off": true}, {"id": "desk2", "name": "Sprout"}, {"id": "desk3", "name": "Pip"}, {"id": "../x"}]);
        let two = c(json!({"on": true, "companions": l, "main": "desk3"}));
        assert_eq!((on(&two), list(&two).len()), (vec!["desk3".to_string(), "desk2".to_string()], 3));
        assert!(two.desktop.by_name && two.desktop.separate);
        assert_eq!(main_id(&c(json!({"companions": l, "main": "desk9"}))), "desk");
        assert_eq!((file("desktop", "desk"), file("chats", "desk2")), ("deskbot_desktop.json".into(), "deskbot_chats_desk2.json".into()));
        for bad in ["desk/../x", "b1234", "deskx", "main", "desk12345678"] {
            assert!(!is(bad), "{bad}");
        }
    }
}
