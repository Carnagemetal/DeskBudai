//! Linked Screens: a page goes from one screen to another, between the bots and the Windows Companions on this PC, each a
//! screen of its own ("desk", "desk2", ...). By a
//! swipe to the screen beside it, by a list ("Send To"), or by voice ("move this to the kitchen", "bring it here").
//!
//! Each device is told where it can send to (`links`). It says what goes where (`move`), and the other one is given the page
//! (`guest`) or the conversation. A page that came from elsewhere is only visiting: the device says when it's gone (`left`).
//! What a page shows is always worked out here, from the bridge's own settings: a device only ever names a page.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use anyhow::{Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::hub;
use crate::bots::{self, DESK};
use crate::{Claude, Config, companions, voicecmd};

#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct LinksCfg {
    pub(crate) on: bool,
    /// the screens that sit side by side, from left to right: bots' ids and Companions'. A bot that isn't here is in another
    /// room; a Companion is always on this PC, so it's beside the others unless it keeps to itself
    pub(crate) row: Vec<String>,
    /// those that keep to themselves: nothing goes to or from them
    pub(crate) apart: Vec<String>,
    /// the Companions' order follows where their windows are on the desktop
    pub(crate) follow: bool,
    // the ways to move a page
    pub(crate) swipe: bool,
    pub(crate) send: bool,
    pub(crate) voice: bool,
    // what comes with it
    pub(crate) music: bool,
    pub(crate) timers: bool,
    pub(crate) chat: bool,
    pub(crate) note: bool,
}
impl Default for LinksCfg {
    fn default() -> Self {
        LinksCfg { on: false, row: vec![], apart: vec![], follow: true, swipe: true, send: true, voice: true, music: true, timers: true, chat: true, note: true }
    }
}
const SWITCHES: [&str; 9] = ["on", "follow", "swipe", "send", "voice", "music", "timers", "chat", "note"];

pub fn save(raw: &mut Value, v: &Value) -> Result<()> {
    if !raw["links"].is_object() {
        raw["links"] = json!({});
    }
    for k in SWITCHES {
        if let Some(b) = v[k].as_bool() {
            raw["links"][k] = json!(b);
        }
    }
    for key in ["row", "apart"] {
        let Some(l) = v[key].as_array() else { continue };
        let known = bots::ids();
        let mut ids: Vec<&str> = vec![];
        for id in l.iter().filter_map(Value::as_str) {
            if !companions::known(id) && !known.iter().any(|k| k == id) {
                bail!("that screen isn't here any more");
            }
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        raw["links"][key] = json!(ids);
    }
    Ok(())
}
pub fn state(cfg: &Config) -> Value {
    let c = &cfg.links;
    json!({"on": c.on, "row": row_now(cfg), "apart": c.apart, "follow": c.follow, "swipe": c.swipe, "send": c.send, "voice": c.voice, "music": c.music, "timers": c.timers, "chat": c.chat, "note": c.note})
}
/// The Companions that belong on the desktop.
fn companions_on(cfg: &Config) -> Vec<String> {
    companions::list(cfg).into_iter().filter(|c| !c.off || !companions::more_than_one(cfg)).map(|c| c.id).collect()
}
fn row_now(cfg: &Config) -> Vec<String> {
    order(&cfg.links.row, &cfg.links.apart, &companions_on(cfg), &with(|s| s.at.clone()), cfg.links.follow)
}
/// Who sits where: the saved row, less those that keep to themselves; a Companion that isn't in it yet goes after the last
/// that is; and if they follow the desktop, the Companions' places are filled from left to right as their windows are.
fn order(saved: &[String], apart: &[String], pcs: &[String], at: &HashMap<String, i32>, follow: bool) -> Vec<String> {
    let mut row: Vec<String> = saved.iter().filter(|id| !apart.contains(id) && (!companions::is(id) || pcs.contains(id))).cloned().collect();
    for id in pcs {
        if !row.contains(id) && !apart.contains(id) {
            let i = row.iter().rposition(|r| companions::is(r)).map_or(row.len(), |i| i + 1);
            row.insert(i, id.clone());
        }
    }
    if follow {
        // (only those whose window has said where it is change places)
        let slots: Vec<usize> = (0..row.len()).filter(|i| companions::is(&row[*i]) && at.contains_key(&row[*i])).collect();
        let mut l: Vec<String> = slots.iter().map(|i| row[*i].clone()).collect();
        l.sort_by_key(|id| at[id]);
        for (i, id) in slots.into_iter().zip(l) {
            row[i] = id;
        }
    }
    row
}
/// A Companion says where its window is: how far across the desktop its middle is.
pub fn at(me: &str, x: i64) {
    let x = x.clamp(-100_000, 100_000) as i32;
    let cfg = hub().cfg();
    let was = row_now(&cfg);
    with(|s| s.at.insert(me.into(), x));
    if cfg.links.on && row_now(&cfg) != was {
        tell();
        hub().event(json!({"k": "state"}));
    }
}

/// A page that's on a screen it doesn't belong to.
#[derive(Clone, PartialEq, Debug)]
struct Guest {
    /// whose page it is, and which: another bot's own buttons, for one
    owner: String,
    page: String,
    /// where it came from last
    from: String,
    /// the note or list on it
    item: Option<u64>,
}
#[derive(Default)]
struct State {
    /// those whose program knows about this
    can: HashSet<String>,
    told: HashMap<String, Value>,
    guests: HashMap<String, Guest>,
    /// where each Companion's window is, from left to right
    at: HashMap<String, i32>,
    /// the last page moved: from, to
    last: Option<(String, String)>,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    f(STATE.lock().unwrap().get_or_insert_default())
}

fn send(id: &str, v: Value) -> bool {
    if companions::is(id) { hub().send_desk_to(id, v) } else { hub().send_to(id, v) }
}
/// What a screen is called: its room, this PC, or with several Companions its name.
fn name(id: &str) -> String {
    if !companions::is(id) {
        return bots::get(id).map(|b| b.room).unwrap_or_default();
    }
    let cfg = hub().cfg();
    if companions::more_than_one(&cfg) { companions::name(id, &cfg) } else { "This PC".into() }
}
/// The same, in a sentence.
fn called(id: &str) -> String {
    match (companions::is(id), name(id)) {
        (false, n) => format!("the {n} bot"),
        (true, n) if n == "This PC" => "this PC".into(),
        (true, n) => n,
    }
}
/// The screens that are on now, and don't keep to themselves.
fn here() -> Vec<String> {
    let (can, apart) = (with(|s| s.can.clone()), hub().cfg().links.apart.clone());
    let bots = bots::ids().into_iter().filter(|id| hub().here(id) && bots::has_screen(id));
    bots.chain(hub().desk_ids()).filter(|id| can.contains(id) && !apart.contains(id)).collect()
}

/// The screens beside this one, if they're on: to the left and to the right.
fn beside(row: &[String], me: &str, here: &[String]) -> [Option<String>; 2] {
    let Some(i) = row.iter().position(|r| r == me) else { return [None, None] };
    [i.checked_sub(1), Some(i + 1)].map(|n| n.and_then(|n| row.get(n)).filter(|r| here.contains(r)).cloned())
}

/// Tell every device where it can send to, if that has changed.
pub fn tell() {
    let (cfg, here) = (hub().cfg(), here());
    let (c, row) = (&cfg.links, row_now(&cfg));
    // (one that now keeps to itself is told it has nowhere to send to)
    let apart = with(|s| s.told.keys().filter(|k| c.apart.contains(k)).cloned().collect::<Vec<_>>());
    for me in here.iter().chain(&apart) {
        let kept = c.apart.contains(me);
        let [left, right] = beside(&row, me, &here);
        let to: Vec<Value> = here.iter().filter(|id| *id != me && !kept).map(|id| {
            let side = if Some(id) == left.as_ref() { "On your left".into() } else if Some(id) == right.as_ref() { "On your right".into() } else if companions::is(id) { "Companion".into() } else { bots::name_of(id, &cfg) };
            json!([id, name(id), side])
        }).collect();
        let hold = c.on && c.send && !kept;
        let m = json!({"t": "links", "left": c.on && c.swipe && left.is_some(), "right": c.on && c.swipe && right.is_some(), "hold": hold, "to": if hold { to } else { vec![] }});
        if with(|s| s.told.insert(me.clone(), m.clone()).as_ref() != Some(&m)) {
            send(me, m);
        }
    }
}
/// A device has connected; `can`: its program knows about this.
pub fn arrived(me: &str, can: bool) {
    let again = with(|s| {
        s.told.remove(me);
        if can { s.can.insert(me.into()) } else { s.can.remove(me) };
        // (this PC shows it in its chat box, and it may have been dealt with)
        if companions::is(me) { s.guests.remove(me).and(None) } else { s.guests.get(me).cloned() }
    });
    tell();
    if let Some(g) = again.filter(|_| hub().cfg().links.on) {
        send(me, page_for(me, &g, "", false));
    }
}
/// Its page from elsewhere isn't up any more.
pub fn left(me: &str) {
    if with(|s| s.guests.remove(me)).is_some_and(|g| g.item.is_some()) {
        crate::notes::again();
    }
}
/// The note or list that has come to this screen.
pub fn note_on(me: &str) -> Option<u64> {
    with(|s| s.guests.get(me).and_then(|g| g.item))
}
/// The notes that have come to Companions.
pub fn notes_on_desks() -> Vec<(String, u64)> {
    with(|s| s.guests.iter().filter(|(k, _)| companions::is(k)).filter_map(|(k, g)| Some((k.clone(), g.item?))).collect())
}

/// The settings, or which bots there are, changed.
pub fn changed() {
    if !hub().cfg().links.on {
        // every page goes back to where it belongs
        for (id, _) in with(|s| std::mem::take(&mut s.guests)) {
            send(&id, json!({"t": "guest", "page": ""}));
        }
        crate::notes::again();
    } else {
        // (and from any that now keeps to itself)
        let apart = hub().cfg().links.apart.clone();
        let gone: Vec<String> = with(|s| s.guests.keys().filter(|k| apart.contains(k)).cloned().collect());
        for id in gone {
            with(|s| s.guests.remove(&id));
            send(&id, json!({"t": "guest", "page": ""}));
        }
        crate::notes::again();
    }
    tell();
}

const PREFIX: &str = "guest:";
/// The buttons of a visiting page have names of their own, so they can't be taken for this bot's.
fn renamed(list: &mut Value) {
    for b in list.as_array_mut().into_iter().flatten() {
        b["id"] = json!(format!("{PREFIX}{}", b["id"].as_str().unwrap_or("")));
        if b["buttons"].is_array() {
            renamed(&mut b["buttons"]);
        }
    }
}
/// The pages of buttons this screen has. (The Companions share theirs.)
fn pages_of(id: &str) -> Vec<crate::Page> {
    if companions::is(id) {
        let cfg = hub().cfg();
        cfg.desk_pages().unwrap_or(&cfg.pages).clone()
    } else {
        bots::cfg_for(id, hub().cfg()).pages.clone()
    }
}
/// The page of buttons `page` ("p0", ...) of this screen.
fn buttons(id: &str, page: &str) -> Option<crate::Page> {
    let i: usize = page.strip_prefix('p')?.parse().ok()?;
    pages_of(id).get(i).cloned()
}
/// What a button on the page that's visiting `me` does. Only that page's: it's looked up in the settings as they are now.
pub fn button(me: &str, id: &str) -> Option<crate::config::Button> {
    let id = id.strip_prefix(PREFIX)?;
    let g = with(|s| s.guests.get(me).cloned())?;
    let page = buttons(&g.owner, &g.page)?;
    crate::link::find_button([&page], id).cloned()
}

/// The message that puts a page on a screen. `left`: it comes from that side.
fn page_for(to: &str, g: &Guest, from: &str, left: bool) -> Value {
    let mut m = json!({"t": "guest", "page": g.page, "from": from, "left": left, "ctl": hub().cfg().links.music});
    if let Some(p) = buttons(&g.owner, &g.page) {
        // the same page may be one of its own already
        let its = pages_of(to);
        let shown = |p: &crate::Page| json!([p.title, crate::link::public_buttons(&p.buttons, 0, false)]);
        if let Some(i) = its.iter().position(|x| x.in_full() && shown(x) == shown(&p)) {
            m["page"] = json!(format!("p{i}"));
        } else {
            let mut b = crate::link::public_buttons(&p.buttons, 0, false);
            renamed(&mut b);
            m["page"] = json!("guest");
            m["own"] = json!({"title": p.title, "buttons": b});
        }
    }
    m
}

/// May this bot have this page? Its owner decides that under Bots.
fn allowed(to: &str, page: &str) -> Result<()> {
    let Some(b) = bots::live(to) else {
        if companions::is(to) {
            return Ok(());
        }
        bail!("That screen isn't here any more");
    };
    if match page {
        "music" => !b.playing,
        "stats" | "weather" => false,
        p if p.starts_with('p') => false, // (what a button does is checked when it's pressed)
        _ => !b.private,
    } {
        bail!("{} isn't allowed to show that. You can allow it under Bots.", called(to).replacen("the", "The", 1));
    }
    Ok(())
}

/// Whether nothing may leave this screen: it keeps to itself, or it shares the chat box (`host`) of one that does.
fn kept(apart: &[String], id: &str, host: Option<String>) -> bool {
    apart.iter().any(|a| a == id || Some(a) == host.as_ref())
}

/// A page (or the conversation) goes from `me` to another screen.
pub async fn moved(me: &str, msg: &Value, claude: &Claude) {
    let from = me.to_string();
    if !hub().cfg().links.on || kept(&hub().cfg().links.apart, &from, companions::host_of(&from)) {
        return;
    }
    let page: String = msg["page"].as_str().unwrap_or("").chars().take(8).collect();
    let visiting = with(|s| s.guests.get(&from).cloned());
    // (its own page, unless the one that's visiting is what it has up)
    let g = match visiting.filter(|g| page_for(&from, g, "", false)["page"] == json!(page)) {
        Some(g) => g,
        None => Guest { owner: from.clone(), page: page.clone(), from: from.clone(), item: None },
    };
    if let Err(e) = go(&from, &g, msg, claude).await {
        send(&from, json!({"t": "error", "text": format!("{e:#}")}));
        // it stays where it was
        if page != "chat" && page != "own" {
            if g.owner == from { send(&from, json!({"t": "show", "page": page})) } else { send(&from, page_for(&from, &g, "", false)) };
        }
    }
}
async fn go(from: &str, g: &Guest, msg: &Value, claude: &Claude) -> Result<()> {
    let (cfg, here) = (hub().cfg(), here());
    let c = &cfg.links;
    let [left, right] = beside(&row_now(&cfg), from, &here);
    let way = msg["to"].as_str().unwrap_or("");
    let to = match way {
        "left" => left,
        "right" => right,
        "back" => Some(g.from.clone()).filter(|b| here.contains(b)),
        id => here.iter().find(|h| *h == id).cloned(),
    };
    let Some(to) = to.filter(|t| t != from) else { bail!("That screen isn't on") };
    let swiped = ["left", "right"].contains(&way);
    let quiet = crate::meeting::hushed() || crate::studio::on();
    match g.page.as_str() {
        "chat" => {
            // (a bot in another room mayn't have a conversation with private things in it)
            let private = |id: &str| bots::get(id).is_none_or(|b| b.private);
            if !companions::is(&to) && !private(&to) && private(from) {
                allowed(&to, "chat")?;
            }
            // (joined Companions share one chat box, on the one that has it)
            let there = if companions::is(&to) { companions::host_of(&to).unwrap_or_else(|| to.clone()) } else { to.clone() };
            if c.apart.contains(&there) {
                bail!("Its chat box is on a screen that keeps to itself");
            }
            let (a, b) = (bots::asked_on(from, async { bots::talk_here() }).await, bots::asked_on(&there, async { bots::talk_here() }).await);
            let turns = bots::asked_on(from, claude.turns()).await;
            let Some(last) = turns.last().cloned() else { bail!("There's no chat to send yet") };
            let marked = bots::asked_on(from, claude.hands_off()).await;
            if c.chat && a != b {
                bots::asked_on(&there, claude.load(turns.clone(), marked)).await;
            }
            if companions::is(&to) {
                let l: Vec<_> = turns[if c.chat { turns.len().saturating_sub(12) } else { turns.len() - 1 }..].iter().map(|t| (&t.0, &t.1)).collect();
                send(&there, json!({"t": "chat_in", "turns": l, "pics": marked}));
                send(&there, json!({"t": "desk_set", "chat": true}));
            } else {
                send(&to, json!({"t": "reply", "text": last.1}));
            }
        }
        "stats" | "usage" | "music" | "code" | "day" | "nas" | "weather" | "notes" => land(from, &to, g, msg, swiped)?,
        p if buttons(&g.owner, p).is_some() => land(from, &to, g, msg, swiped)?,
        _ => bail!("That page is about one bot alone, so it stays there"),
    }
    with(|s| s.last = Some((from.into(), to.clone())));
    if !companions::is(&to) && !swiped && !quiet {
        send(&to, json!({"t": "beep", "kind": "chime"}));
    }
    tracing::info!("linked screens: a page went from {from} to {to}");
    Ok(())
}
fn land(from: &str, to: &str, g: &Guest, msg: &Value, swiped: bool) -> Result<()> {
    allowed(to, &g.page)?;
    let cfg = hub().cfg();
    let c = &cfg.links;
    let item = if g.page == "notes" && c.note { crate::notes::shown_on(from) } else { None };
    let its = Guest { from: from.into(), item, ..g.clone() };
    let mut m = page_for(to, &its, &if swiped && !companions::is(to) { String::new() } else { name(from) }, msg["to"] == "right");
    if let Some(t) = msg["timer"].as_object().filter(|_| c.timers) {
        let n = |k: &str| t.get(k).and_then(Value::as_u64).unwrap_or(0).min(86_400);
        m["timer"] = json!({"left": n("left"), "total": n("total"), "label": t.get("label").map(|l| bots::clean(l, 24)).unwrap_or_default()});
    }
    // back where it belongs, it's not a visitor
    let home = its.owner == to;
    if home {
        m["page"] = json!(its.page);
        m.as_object_mut().map(|m| m.remove("own"));
    }
    with(|s| {
        s.guests.remove(from);
        if home { s.guests.remove(to) } else { s.guests.insert(to.into(), its.clone()) }
    });
    if g.page == "notes" {
        crate::notes::again();
    }
    if !send(to, m) {
        with(|s| s.guests.remove(to));
        bail!("That screen isn't on");
    }
    // (one joined to others shows it on its own face: the chat box is the group's)
    if companions::is(to) && companions::host_of(to).is_none_or(|h| h == to) {
        send(to, json!({"t": "desk_set", "chat": true}));
    }
    Ok(())
}

// ------------------------------------------------------------ by voice ---

#[derive(Clone, PartialEq, Debug)]
pub enum Ask {
    To(String),
    Here,
    Back,
}
/// "Move this to the kitchen", "bring it here", "send it back". Nothing else in the sentence.
fn parse(text: &str, screens: &[(String, Vec<String>)]) -> Option<Ask> {
    let w = voicecmd::words(text);
    let mut w: Vec<&str> = w.iter().map(String::as_str).collect();
    if !["move", "send", "bring", "put", "take", "pass"].contains(w.first()?) {
        return None;
    }
    let bring = w.remove(0) == "bring";
    const THINGS: [&[&str]; 13] = [&["this", "page"], &["that", "page"], &["the", "page"], &["this", "chat"], &["that", "chat"], &["the", "chat"], &["this", "song"], &["the", "song"], &["the", "music"], &["this", "screen"], &["this"], &["that"], &["it"]];
    let n = THINGS.iter().find(|t| w.starts_with(t))?.len();
    w.drain(..n);
    let back = w.first() == Some(&"back");
    if back {
        w.remove(0);
    }
    match w[..] {
        [] if back => return Some(if bring { Ask::Here } else { Ask::Back }),
        ["here"] | ["over", "here"] | ["to", "me"] | ["to", "here"] => return Some(Ask::Here),
        ["over", "to", ..] => w.drain(..2),
        ["to" | "on" | "onto" | "in" | "into", ..] => w.drain(..1),
        _ => return None,
    };
    if ["the", "my"].contains(w.first()?) {
        w.remove(0);
    }
    let whole = w.join(" ");
    let less = whole.trim_end_matches(" screen").trim_end_matches(" bot").to_string();
    let l: Vec<&String> = screens.iter().filter(|(_, names)| names.iter().any(|n| [&whole, &less].iter().any(|t| voicecmd::name_match(t, n) == 100))).map(|s| &s.0).collect();
    if let [one] = l[..] { Some(Ask::To(one.clone())) } else { None }
}
pub fn heard(text: &str) -> Option<Ask> {
    let cfg = hub().cfg();
    if !cfg.links.on || !cfg.links.voice || bots::asker().is_none() {
        return None;
    }
    let every = bots::all();
    let mut l: Vec<(String, Vec<String>)> = every.iter().map(|b| (b.id.clone(), vec![bots::spoken_room(b, &every), bots::name_of(&b.id, &cfg)])).collect();
    // ("the PC" is the main Companion; each of several also answers to its name)
    let lead = hub().lead_desk().unwrap_or_else(|| DESK.into());
    let mut pc: Vec<String> = ["pc", "this pc", "computer", "desktop", "companion", "windows companion"].map(String::from).to_vec();
    if companions::several() {
        pc.push(companions::name(&lead, &cfg));
        l.extend(hub().desk_ids().into_iter().filter(|i| *i != lead).map(|i| (i.clone(), vec![companions::name(&i, &cfg)])));
    }
    l.push((lead, pc));
    // (a room called Desktop is that room)
    let taken: Vec<String> = l.iter().filter(|x| !companions::is(&x.0)).flat_map(|x| x.1.clone()).map(|n| n.to_lowercase()).collect();
    l.iter_mut().filter(|x| companions::is(&x.0)).for_each(|x| x.1.retain(|n| !taken.contains(&n.to_lowercase())));
    parse(text, &l)
}
/// Do that, on behalf of the screen it was asked on. What's up there now is what goes: the device says which page that is.
pub fn ask(a: Ask) -> Result<String> {
    let me = bots::asker().unwrap_or_default();
    let on = here();
    if kept(&hub().cfg().links.apart, &me, companions::host_of(&me)) {
        bail!("This screen keeps to itself. You can change that under Linked Screens.");
    }
    let (last, came) = with(|s| (s.last.clone(), s.guests.get(&me).map(|g| g.from.clone())));
    let (from, to) = match a {
        Ask::To(id) => (me.clone(), id),
        Ask::Back => (me.clone(), match came.or(last.filter(|l| l.1 == me).map(|l| l.0)) {
            Some(b) => b,
            None => bail!("Nothing has come here from another screen"),
        }),
        Ask::Here => (match last {
            Some((_, to)) if to != me => to,
            Some(_) => return Ok("It's already here".into()),
            // nothing has been moved yet: with two screens there's no doubt which is meant
            None => match on.iter().filter(|o| **o != me).collect::<Vec<_>>()[..] {
                [one] => one.clone(),
                _ => bail!("Nothing has been moved yet"),
            },
        }, me.clone()),
    };
    if from == to {
        return Ok("It's already here".into());
    }
    if kept(&hub().cfg().links.apart, &from, companions::host_of(&from)) {
        bail!("{} keeps to itself", called(&from).replacen("the", "The", 1));
    }
    for id in [&from, &to] {
        if !on.contains(id) {
            let c = called(id);
            bail!("{}{} isn't on", c[..1].to_uppercase(), &c[1..]);
        }
    }
    send(&from, json!({"t": "give", "to": to}));
    Ok(if to == me { "Bringing it here".into() } else { format!("Moving it to {}", called(&to)) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_joined_companion_cannot_send_from_a_group_that_keeps_to_itself() {
        let apart = vec!["desk".to_string()];
        assert!(kept(&apart, "desk", None));
        assert!(kept(&apart, "desk2", Some("desk".into())));
        assert!(!kept(&apart, "desk2", None));
        assert!(!kept(&apart, "desk2", Some("desk3".into())));
    }

    fn s(l: &[&str]) -> Vec<String> {
        l.iter().map(|x| x.to_string()).collect()
    }
    #[test]
    fn neighbours() {
        let (row, all) = (s(&["a", "main", "desk"]), s(&["main", "a", "desk", "k"]));
        assert_eq!(beside(&row, "main", &all), [Some("a".into()), Some("desk".into())]);
        assert_eq!(beside(&row, "a", &all), [None, Some("main".into())]);
        assert_eq!(beside(&row, "k", &all), [None, None], "in another room");
        // one that's off isn't stepped over: the page would land two along
        assert_eq!(beside(&row, "a", &s(&["a", "desk"])), [None, None]);
    }
    #[test]
    fn companions_have_places_of_their_own() {
        let (pcs, none) = (s(&["desk", "desk2"]), HashMap::new());
        // one that was never placed sits beside the first, not at the far end
        assert_eq!(order(&s(&["main", "desk", "k"]), &[], &pcs, &none, true), s(&["main", "desk", "desk2", "k"]));
        assert_eq!(order(&[], &[], &pcs, &none, true), pcs);
        assert_eq!(order(&s(&["desk", "main"]), &s(&["desk2", "main"]), &pcs, &none, true), s(&["desk"]), "keeps to itself");
        assert_eq!(order(&s(&["desk", "desk9"]), &[], &s(&["desk"]), &none, true), s(&["desk"]), "removed or off");
        let at = HashMap::from([("desk".to_string(), 900), ("desk2".to_string(), 100)]);
        assert_eq!(order(&s(&["desk", "main", "desk2"]), &[], &pcs, &at, true), s(&["desk2", "main", "desk"]), "the bot stays put");
        assert_eq!(order(&s(&["desk", "desk2"]), &[], &pcs, &at, false), pcs);
    }
    #[test]
    fn a_chat_goes_as_it_was_shown() {
        let hint = "(Answer in a sentence or two.)";
        let q = format!("What goes with sea bass?\n\nAnd rice?\n\n{hint}{}", crate::aicontrol::hint(&["Work".into()]));
        assert_eq!(crate::actions::as_asked(&q, hint), "What goes with sea bass?\n\nAnd rice?");
        assert_eq!(crate::actions::as_asked(&format!("Hello\n\n{}", crate::aicontrol::hint(&[]).trim_start()), ""), "Hello");
        assert_eq!(crate::actions::as_asked("Hello", ""), "Hello");
    }
    #[test]
    fn said() {
        let l = [("main".to_string(), s(&["Desk", "Buddy"])), ("k".to_string(), s(&["Kitchen", "Pebble"])), ("lr".to_string(), s(&["Living Room", "Dot"])), ("desk".to_string(), s(&["pc", "computer"]))];
        let p = |t: &str| parse(t, &l);
        let to = |id: &str| Some(Ask::To(id.into()));
        assert_eq!(p("Move this to the kitchen."), to("k"));
        assert_eq!(p("Please send this page to Pebble"), to("k"));
        assert_eq!(p("put the music on the kitchen bot"), to("k"));
        assert_eq!(p("Can you move it over to the living room?"), to("lr"));
        assert_eq!(p("send this chat to my computer"), to("desk"));
        assert_eq!(p("Bring it here"), Some(Ask::Here));
        assert_eq!(p("bring it back"), Some(Ask::Here));
        assert_eq!(p("Bring that over here, please."), Some(Ask::Here));
        assert_eq!(p("Send it back"), Some(Ask::Back));
        // anything else is for something else
        for t in ["Move this to the garage", "put it on pause", "move this to the kitchen and turn it up", "bring the bins in", "send a message to the kitchen", "move", "put this on my shopping list", "take it", "what is this"] {
            assert_eq!(p(t), None, "{t}");
        }
    }
    #[test]
    fn visiting_buttons_have_their_own_names() {
        let mut b = json!([{"id": "a", "label": "A"}, {"id": "f", "folder": true, "buttons": [{"id": "b"}]}]);
        renamed(&mut b);
        assert_eq!(b, json!([{"id": "guest:a", "label": "A"}, {"id": "guest:f", "folder": true, "buttons": [{"id": "guest:b"}]}]));
    }
}
