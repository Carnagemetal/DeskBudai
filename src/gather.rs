//! Several Windows Companions show an update together, or one of them does on its own (desktop/src/grp/update/): which animation suits those that are here,
//! where each window goes for it, and when it all begins. Each window finds its own way from there. An update closes and starts
//! all of them in the middle of it: their places are kept in deskbot_gather.json for that one restart, so that they can carry
//! on; where each one belongs is in its own settings, which this never touches. The same animations play now and then with
//! nothing about an update in them.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::app::hub;
use crate::companions;
use deskbudai_desktop::group::Cell;
use deskbudai_desktop::grp::update::{self, calls::{self, Ring}, gather::{self, Here, Plan, Seat}, live::GOES};
use deskbudai_desktop::grp::{Kind, Part, Picker, Settings};

const HERE: &str = env!("CARGO_PKG_VERSION");

/// What's being shown now.
struct Show {
    n: u8,
    ids: Vec<String>,
    /// those joined to them that have no part in it: they mustn't follow
    rest: Vec<String>,
    host: String,
    /// a real update that's coming in, and not one that's shown or has only its end to play
    coming: bool,
    /// it's over by then
    till: Instant,
    /// what it takes to go on with it after the restart
    kept: Kept,
    /// how its guests were called in
    call: Option<Ring>,
}
static NOW: Mutex<Option<Show>> = Mutex::new(None);
/// Where each says it is, while they're being asked. (None: it can't be seen.)
static SAID: Mutex<Option<HashMap<String, Option<Here>>>> = Mutex::new(None);
static ANSWER: tokio::sync::Notify = tokio::sync::Notify::const_new();
/// How loud each has been set to on the PC.
static VOLUME: Mutex<Option<HashMap<String, u8>>> = Mutex::new(None);
static PICKER: Mutex<Option<Picker>> = Mutex::new(None);
/// After the restart: what they were showing, till they go on with it.
static BACK: Mutex<Option<Kept>> = Mutex::new(None);
static WAITING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Kept {
    /// when it was written (seconds since 1970), and the versions before and after
    at: i64,
    from: String,
    to: String,
    n: u8,
    host: String,
    size: u16,
    side: i32,
    way: u8,
    seats: Vec<Place>,
    /// those that only watch, and the size and width of their windows
    #[serde(default)]
    aside: Vec<Place>,
    #[serde(default)]
    little: (u16, i32),
    /// it was in the chat box they share: they were where they belong all the time
    #[serde(default)]
    boxed: bool,
}
impl Kept {
    /// The Companions that take part, without the guests; and those that watch.
    fn ours(&self) -> Vec<String> {
        self.seats.iter().filter(|s| !gather::is_guest(&s.id)).map(|s| s.id.clone()).collect()
    }
    fn guests(&self) -> usize {
        self.seats.iter().filter(|s| gather::is_guest(&s.id)).count()
    }
    fn watch(&self) -> Vec<String> {
        self.aside.iter().map(|s| s.id.clone()).collect()
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Place {
    id: String,
    x: i32,
    y: i32,
    c: i32,
    r: i32,
}
/// It's only good for the restart that comes straight after.
const FRESH: i64 = 15 * 60;
/// How long after the first of them is back the rest have to be.
const ALL_BACK: Duration = Duration::from_secs(20);
/// With no word of how far an update is for this long, it isn't being shown any more. (They go home a little before that.)
const QUIET: Duration = Duration::from_secs(60);

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
fn settings() -> Settings {
    Settings::from_json(&hub().cfg().desktop.group_anim)
}

// ------------------------------------------------------------ choosing ---

/// Whether they can: which one, and where they go for it.
type Chosen = std::result::Result<(u8, Plan), &'static str>;
const TOO_FEW: &str = "too few";
const BUSY: &str = "busy";
const NO_ROOM: &str = "no room";
const BOXED: &str = "in the chat box";

/// `all`: those that can be seen, the main one first. `groups`: how they're joined. `n`: that one and no other, whatever's
/// disliked. Each takes as many as the settings say: guests come if there are too few, and the rest stand by if there are too
/// many. If they aren't all free to move, a group that suits one plays it where it is; and if they can't play the one asked
/// for together, and it can be played by one alone, the main one does that.
fn choose(part: Part, n: Option<u8>, all: &[Here], groups: &[Vec<Cell>], set: &Settings, picker: &mut Picker) -> Chosen {
    if all.is_empty() {
        return Err(TOO_FEW);
    }
    let from: Vec<u8> = gather::BUILT.iter().copied().filter(|x| n.map_or(set.allows((part, *x)), |n| n == *x)).collect();
    // ---- in the chat box a group has open
    // (one that a group shares comes before one of somebody on its own)
    let shares = |h: &Here| groups.iter().any(|g| g.iter().any(|c| c.0 == h.id));
    if let Some(h) = all.iter().filter(|h| h.boxed).min_by_key(|h| !shares(h)) {
        let mut who: Vec<String> = groups.iter().find(|g| g.iter().any(|c| c.0 == h.id)).into_iter().flatten().map(|c| c.0.clone()).collect();
        // (its own box, which it says can be filled just now: that's for the ones that can do it, just for fun)
        let own = who.is_empty();
        if own && part != Part::Updates {
            who.push(h.id.clone());
        }
        let l: Vec<(u8, Plan)> = from.iter().filter(|x| !own || gather::fills_box(**x)).filter_map(|x| Some((*x, gather::in_box(*x, &h.id, &who, gather::number(*x, who.len(), set.wants(*x), n.is_some())?)?))).collect();
        let k = match n {
            _ if who.len() < 2 && !own || who.is_empty() || !set.big_box => None,
            Some(n) => Some(n),
            None => picker.one_of(part, &l.iter().map(|p| p.0).collect::<Vec<_>>(), set),
        };
        if let Some(p) = k.and_then(|k| l.into_iter().find(|p| p.0 == k)) {
            return Ok(p);
        }
        // (the rest of them are behind that box; one with a box of its own is only busy)
        let left: Vec<Here> = all.iter().filter(|x| !who.contains(&x.id)).cloned().collect();
        if !own {
            return if left.is_empty() { Err(BUSY) } else { choose(part, n, &left, groups, set, picker) };
        }
    }
    let bar = part == Part::Updates;
    let mut pick = |l: Vec<(u8, Plan)>| {
        let k = match n {
            Some(n) => n,
            None => picker.one_of(part, &l.iter().map(|p| p.0).collect::<Vec<_>>(), set)?,
        };
        l.into_iter().find(|p| p.0 == k)
    };
    let free = |h: &Here| h.free && h.may;
    // ---- all of them, moved about as it needs
    if set.move_windows && all.iter().all(|h| h.dpi == all[0].dpi && free(h)) {
        if let Some(p) = pick(from.iter().filter_map(|x| Some((*x, moved(*x, all, groups, gather::number(*x, all.len(), set.wants(*x), n.is_some())?, bar)?))).collect()) {
            return Ok(p);
        }
    }
    // ---- a group as it stands, with guests joined on to it if that's all it takes
    let mut busy = all.iter().any(|h| !free(h));
    let mut l: Vec<&Vec<Cell>> = groups.iter().collect();
    l.sort_by_key(|g| (!g.iter().any(|c| c.0 == all[0].id), std::cmp::Reverse(g.len())));
    for g in l {
        let here: Vec<Here> = g.iter().filter_map(|c| all.iter().find(|h| h.id == c.0).cloned()).collect();
        if here.len() != g.len() || here.iter().any(|h| !h.free) {
            busy |= here.len() == g.len();
            continue;
        }
        let cells: Vec<(i32, i32)> = g.iter().map(|c| (c.1, c.2)).collect();
        let lead = here.iter().position(|h| h.id == all[0].id).unwrap_or(0);
        let standing = |x: u8| {
            let many = gather::number(x, here.len(), set.wants(x), n.is_some()).unwrap_or(0);
            let joined = (many > here.len() && here[lead].may).then(|| gather::join_on(x, &here, &cells, lead, many, bar)).flatten();
            joined.or_else(|| gather::stay(x, &here, &cells, lead, bar))
        };
        if let Some(p) = pick(from.iter().filter_map(|x| Some((*x, standing(*x)?))).collect()) {
            return Ok(p);
        }
    }
    // ---- the main one, with guests or alone
    let joined = groups.iter().any(|g| g.iter().any(|c| c.0 == all[0].id));
    let alone = [Here { may: all[0].may && set.move_windows && !joined, ..all[0].clone() }];
    if alone[0].free && (n.is_some() || all.len() == 1) {
        let l = from.iter().filter_map(|x| {
            let many = gather::number(*x, 1, set.wants(*x), n.is_some())?;
            let more = (many > 1 && all[0].may && !joined).then(|| gather::join_on(*x, &alone, &[(0, 0)], 0, many, bar)).flatten();
            Some((*x, more.or_else(|| gather::stay(*x, &alone, &[(0, 0)], 0, bar))?))
        }).collect();
        if let Some(p) = pick(l) {
            return Ok(p);
        }
    }
    Err(if busy { BUSY } else if n.is_some_and(|n| gather::takes(n).0 > all.len()) { TOO_FEW } else { NO_ROOM })
}
/// Animation `n` with `many`, when they're all free to go anywhere: guests join on to them where they are, if that will do.
fn moved(n: u8, all: &[Here], groups: &[Vec<Cell>], many: usize, bar: bool) -> Option<Plan> {
    let whole = groups.iter().find(|g| g.len() == all.len() && g.iter().all(|c| all.iter().any(|h| h.id == c.0)));
    if many > all.len() {
        let cells: Vec<(i32, i32)> = match whole {
            Some(g) => all.iter().filter_map(|h| g.iter().find(|c| c.0 == h.id).map(|c| (c.1, c.2))).collect(),
            None if all.len() == 1 => vec![(0, 0)],
            None => vec![],
        };
        let more: Vec<Here> = all.iter().cloned().chain(gather::guests(&all[0], many - all.len())).collect();
        return gather::join_on(n, all, &cells, 0, many, bar).or_else(|| gather::gather(n, &more, 0));
    }
    if many == all.len() {
        return gather::gather(n, all, 0);
    }
    // those in the middle of their group take part, with the main one among them; else the first few
    let mut order: Vec<&Here> = all.iter().collect();
    let mut from = 0;
    if let Some(g) = whole {
        let at = |h: &Here| g.iter().find(|c| c.0 == h.id).map_or((0, 0), |c| (c.2, c.1));
        order.sort_by_key(|h| at(h));
        let main = order.iter().position(|h| h.id == all[0].id).unwrap_or(0);
        from = ((all.len() - many) / 2).clamp((main + 1).saturating_sub(many), main);
    }
    let on: Vec<Here> = order[from..from + many].iter().map(|h| (*h).clone()).collect();
    let rest: Vec<String> = order.iter().filter(|h| !on.iter().any(|o| o.id == h.id)).map(|h| h.id.clone()).collect();
    let lead = on.iter().position(|h| h.id == all[0].id).unwrap_or(0);
    let mut p = gather::gather(n, &on, lead)?;
    gather::stand_by(&mut p, &all[0], &rest);
    Some(p)
}

/// Where guests go when they're called in and there's nothing else to see. One of those there calls them; any shape will do.
fn to_call(all: &[Here], groups: &[Vec<Cell>], set: &Settings, picker: &mut Picker) -> Chosen {
    if all.iter().any(|h| h.boxed) {
        return Err(BOXED);
    }
    let wanted = [set.take as usize, all.len() + 2, all.len() + 1].into_iter().filter(|m| *m > all.len() && *m <= 8);
    let mut why = Err(NO_ROOM);
    for many in wanted {
        let set = Settings { take: many as u8, take_each: [0; 64], ..set.clone() };
        why = choose(Part::Big, Some(gather::LEVEL_UP), all, groups, &set, picker);
        if why.as_ref().is_ok_and(|p| p.1.seats.iter().any(|s| gather::is_guest(&s.id))) {
            break;
        }
    }
    why
}
/// How the guests in a plan are called in, if there are any. Without the windows moving about, they're just there; and so
/// they are when only the end of an update is left.
fn called(p: &Plan, all: &[Here], only: Option<u8>, how: How, set: &Settings, picker: &mut Picker) -> Option<Ring> {
    let guests = p.seats.iter().any(|s| gather::is_guest(&s.id));
    if !guests || p.boxed.is_some() || how == How::End || only.is_none() && !set.move_windows || p.seats.iter().any(|s| all.iter().any(|h| h.id == s.id && !h.may)) {
        return None;
    }
    let n = only.or_else(|| picker.one_of(Part::Calls, calls::BUILT, set))?;
    Some(Ring { n, other: picker.roll(2) == 1, only: only.is_some() })
}

// ------------------------------------------------------------ asking, and saying go ---

/// Everyone that can be seen says where it is, the main one first.
pub(crate) async fn ask(only: Option<&[String]>) -> Vec<Here> {
    // (one at a time: the answers go in one place)
    static ASKING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _one = ASKING.lock().await;
    let ids = hub().desk_ids();
    *SAID.lock().unwrap() = Some(HashMap::new());
    hub().send_desks(json!({"t": "group_update", "do": "ask"}));
    let end = Instant::now() + Duration::from_millis(600);
    while SAID.lock().unwrap().as_ref().is_some_and(|s| s.len() < ids.len()) {
        if tokio::time::timeout_at(end.into(), ANSWER.notified()).await.is_err() {
            break;
        }
    }
    let mut said = SAID.lock().unwrap().take().unwrap_or_default();
    let cfg = hub().cfg();
    let mut order = companions::on(&cfg);
    order.extend(ids); // (any that isn't in the settings any more)
    order.iter().filter(|i| only.is_none_or(|o| o.contains(i))).filter_map(|i| said.remove(i)?).collect()
}
/// What one of them answered. (It could be anything.)
fn here(me: &str, m: &Value) -> Option<Here> {
    let n = |v: &Value, lo: i64, hi: i64| v.as_i64().filter(|n| (lo..=hi).contains(n)).map(|n| n as i32);
    let far = |v: &Value| n(v, -60_000, 60_000);
    let area = (far(&m["area"][0])?, far(&m["area"][1])?, far(&m["area"][2])?, far(&m["area"][3])?);
    let boxed = m["box"] == true;
    if m["shown"] != true && !boxed || area.2 - area.0 < 200 || area.3 - area.1 < 200 {
        return None;
    }
    Some(Here { id: me.into(), at: (far(&m["x"])?, far(&m["y"])?), side: n(&m["side"], 100, 3000)?, size: n(&m["size"], 160, 720)? as u16, dpi: n(&m["dpi"], 72, 960)? as u32, area, free: m["free"] == true, may: m["may"] == true, boxed })
}

/// The message that starts it, for every one of them. If the guests are called in, that comes first, once the rest are there.
fn go(k: &Kept, call: Option<Ring>, real: bool, fin: bool, moves: bool, speed: u8, now: i64) -> (Value, i64) {
    let start = now + 250;
    let ready = start + if moves { (GOES * 100.0 / speed.clamp(50, 200) as f32) as i64 + 350 } else { 100 };
    let at = ready + call.map_or(0, |c| (calls::lasts(c, k.guests()).0 * 100_000.0 / speed.clamp(50, 200) as f32) as i64);
    let call = call.map(|c| json!({"n": c.n, "other": c.other, "only": c.only, "at": ready}));
    let seats: Vec<Value> = k.seats.iter().map(|s| json!({"id": s.id, "x": s.x, "y": s.y, "c": s.c, "r": s.r})).collect();
    let aside: Vec<Value> = k.aside.iter().map(|s| json!({"id": s.id, "x": s.x, "y": s.y})).collect();
    (json!({"t": "group_update", "do": "go", "call": call, "speed": speed.clamp(50, 200), "box": k.boxed, "aside": aside, "little": k.little.0, "little_side": k.little.1, "n": k.n, "real": real, "fin": fin, "seats": seats, "size": k.size, "side": k.side, "way": k.way, "start": start, "at": at, "from": k.from, "to": k.to, "host": k.host}), at)
}
fn tell(ids: &[String], m: &Value) {
    for i in ids {
        hub().send_desk_to(i, m.clone());
    }
}
/// What they're showing now, if it isn't over.
fn with<R>(f: impl FnOnce(&mut Show) -> R) -> Option<R> {
    let mut n = NOW.lock().unwrap();
    if n.as_ref().is_some_and(|s| Instant::now() > s.till) {
        *n = None;
    }
    n.as_mut().map(f)
}
/// Only one start at a time.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// What of it is to be played.
#[derive(Clone, Copy, PartialEq)]
enum How {
    /// all of it, for show
    Shown,
    /// as far as an update that's coming in has got
    Real,
    /// only the end: the new version has started
    End,
}
/// Without `to` it's only for fun. `only`: a group's own idea, which waits for whatever's on.
async fn start(part: Part, n: Option<u8>, how: How, (from, to): (&str, &str), only: Option<&[String]>) -> Result<()> {
    let (real, fin) = (how != How::Shown, how == How::End);
    let _turn = TURN.lock().await;
    if with(|s| s.coming).is_some_and(|c| c || only.is_some()) {
        bail!("they're showing one already: wait till it's over, or click one of them");
    }
    if with(|_| ()).is_some() {
        // (what was only for show makes way)
        end();
        tokio::time::sleep(Duration::from_millis(2400)).await;
    }
    let all = ask(only).await;
    let set = settings();
    let groups = companions::groups_now(&hub().cfg());
    // (a call that's only to be seen: with one or two guests, or as many as are wanted, and no animation)
    let only = (part == Part::Calls).then_some(n).flatten();
    let (chosen, call) = {
        let mut picker = PICKER.lock().unwrap();
        let picker = picker.get_or_insert_with(|| Picker::new(now_ms() as u64));
        let chosen = match only {
            Some(_) => to_call(&all, &groups, &set, picker),
            None => choose(part, n, &all, &groups, &set, picker),
        };
        let call = chosen.as_ref().ok().and_then(|(_, p)| called(p, &all, only, how, &set, picker));
        (chosen, call)
    };
    let (n, plan) = match chosen {
        Ok(_) if only.is_some() && call.is_none() => bail!("there's nobody to call: every place is taken, or there's no room for a guest on the screen your Main Companion is on"),
        Ok(p) => p,
        Err(BOXED) => bail!("guests are called in across the desktop: shut the shared chat box first, and try again"),
        Err(TOO_FEW) if only.is_some() => bail!("there's no Companion on your desktop to call anyone: show one first"),
        Err(TOO_FEW) => {
            let (what, few) = n.map_or(("that", 2), |n| (gather::name(n), if gather::suits(n, 1) { 1 } else { gather::takes(n).0 }));
            bail!("{what} takes {few} Companion{} on your desktop, and there {}", if few == 1 { "" } else { "s" }, match all.len() { 0 => "are none that can be seen".into(), 1 => "is one".to_string(), m => format!("are {m}") })
        }
        Err(BUSY) => bail!("one of your Companions is busy, or nothing may move just now: shut their chat boxes and any full screen program, and try again"),
        Err(_) if !set.move_windows => bail!("your Companions aren't joined in the shape that one needs: switch on Move Windows Into Place, or drag them into it"),
        Err(_) => bail!("there's no room for that one on the screen your Main Companion is on"),
    };
    let ids: Vec<String> = plan.seats.iter().filter(|s| !gather::is_guest(&s.id)).map(|s| s.id.clone()).collect();
    let host = plan.boxed.clone().or_else(|| all.iter().find(|h| ids.contains(&h.id)).map(|h| h.id.clone())).unwrap_or_else(|| ids[0].clone());
    let kept = Kept { at: 0, from: from.into(), to: to.into(), n, host: host.clone(), size: plan.size, side: plan.side, way: plan.way, seats: plan.seats.iter().map(|s: &Seat| Place { id: s.id.clone(), x: s.at.0, y: s.at.1, c: s.cell.0, r: s.cell.1 }).collect(), aside: plan.aside.iter().map(|a| Place { id: a.0.clone(), x: a.1.0, y: a.1.1, c: 0, r: 0 }).collect(), little: plan.little, boxed: plan.boxed.is_some() };
    if !real && !to.is_empty() {
        crate::desk::let_alone();
    }
    // (guests that are called find their own way: it only waits for the others)
    let moves = match call {
        None => plan.moves && (set.move_windows || kept.guests() == 0),
        Some(_) => plan.seats.iter().any(|s| all.iter().any(|h| h.id == s.id && h.at != s.at)),
    };
    let (m, at) = go(&kept, call, real, fin, moves, set.big_speed, now_ms());
    let long = (at - now_ms()) as f32 / 1000.0 + if how == How::Real { QUIET.as_secs_f32() } else { (if only.is_some() { update::live::ONLY } else { update::live::lasts(n, kept.seats.len(), fin) } + call.map_or(0.0, |c| calls::lasts(c, kept.guests()).1 + calls::EARLY) + 2.2) * 100.0 / set.big_speed.max(50) as f32 };
    let cfg = hub().cfg();
    let mut rest = kept.watch();
    for i in companions::groups_now(&cfg).into_iter().filter(|g| g.iter().any(|c| ids.contains(&c.0))).flatten().map(|c| c.0) {
        if !ids.contains(&i) && !rest.contains(&i) {
            rest.push(i);
        }
    }
    let all = [ids.clone(), rest.clone()].concat();
    *NOW.lock().unwrap() = Some(Show { n, ids: ids.clone(), rest, host, coming: how == How::Real, till: Instant::now() + Duration::from_secs_f32(long), kept, call });
    tell(&all, &m);
    Ok(())
}
/// How a Task Group's Companions can be called in, by its settings: the ones that look right with nobody but the caller drawn.
/// How long after it begins the others set off, and when the caller has put its thing away (s, as it was filmed).
pub(crate) const FOR_TASKS: [(&str, u8, f32, f32); 3] = [("whistle", 0, 2.25, 3.25), ("phone", 1, 3.3, 4.5), ("megaphone", 2, 2.65, 3.4)];

/// The one that leads a Task Group calls the rest of it in: they're on the desktop already, so only the caller has anything to
/// show. `way`: one of `FOR_TASKS`, or "surprise". Waits till it's time for them to set off, and gives how long it is after that till
/// the caller is free again. None: it can't just now, and they only slide into place.
pub(crate) async fn call_them(lead: &Here, way: &str, left: bool) -> Option<Duration> {
    if lead.boxed || !lead.free || !lead.may {
        return None;
    }
    let set = settings();
    let pick = now_ms() as usize % FOR_TASKS.len();
    let (_, n, sets_off, away) = FOR_TASKS.iter().copied().find(|c| c.0 == way).or((way == "surprise").then_some(FOR_TASKS[pick]))?;
    let _turn = TURN.lock().await;
    // (whatever they're showing comes first)
    if with(|_| ()).is_some() {
        return None;
    }
    let ring = Ring { n, other: false, only: true };
    let (kept, m) = to_tasks(lead, ring, left, set.big_speed, now_ms());
    let k = 100.0 / set.big_speed.clamp(50, 200) as f32;
    let begins = 0.35;
    *NOW.lock().unwrap() = Some(Show { n: kept.n, ids: vec![lead.id.clone()], rest: vec![], host: lead.id.clone(), coming: false, till: Instant::now() + Duration::from_secs_f32(begins + away * k + 1.0), kept, call: Some(ring) });
    tell(&[lead.id.clone()], &m);
    let id = lead.id.clone();
    let free = Duration::from_secs_f32(begins + away * k);
    tokio::spawn(async move {
        tokio::time::sleep(free).await;
        // (its sound goes on to its end; and if it was called off, or something else is on, that's left alone)
        let ours = with(|s| s.kept.seats.iter().any(|s| s.id == CALLED) && s.host == id) == Some(true);
        if ours {
            NOW.lock().unwrap().take();
            tell(&[id], &json!({"t": "group_update", "do": "home", "at": now_ms()}));
        }
    });
    let wait = Duration::from_secs_f32(begins + sets_off * k);
    tokio::time::sleep(wait).await;
    // (it takes a moment to fade)
    Some(free.saturating_sub(wait) + Duration::from_millis(700))
}
/// The one that stands for all those who are called: it's never drawn.
const CALLED: &str = "guest1";
fn to_tasks(lead: &Here, ring: Ring, left: bool, speed: u8, now: i64) -> (Kept, Value) {
    let by = if left { -lead.side } else { lead.side };
    let seats = vec![Place { id: lead.id.clone(), x: lead.at.0, y: lead.at.1, c: left as i32, r: 0 }, Place { id: CALLED.into(), x: lead.at.0 + by, y: lead.at.1, c: !left as i32, r: 0 }];
    let kept = Kept { at: 0, from: String::new(), to: String::new(), n: gather::LEVEL_UP, host: lead.id.clone(), size: lead.size, side: lead.side, way: 0, seats, aside: vec![], little: (0, 0), boxed: false };
    let mut m = go(&kept, Some(ring), false, false, false, speed, now).0;
    m["real_ones"] = json!(true);
    (kept, m)
}
/// It's over, or called off: they all go home.
fn end() {
    if let Some(s) = NOW.lock().unwrap().take() {
        crate::pcaudio::stop_show();
        tell(&[s.ids, s.rest].concat(), &json!({"t": "group_update", "do": "home", "at": now_ms() + 80}));
    }
}

// ------------------------------------------------------------ an update ---

/// An update to version `to` is coming in: they show it together if they can. One on its own has the themed ones too, unless one
/// of the face's three has been chosen for updates; those it shows by itself, as the bot does.
pub(crate) async fn begin(to: &str) {
    failed(); // (one that never got to its end)
    let set = settings();
    let many = hub().desk_ids().len();
    if !set.big_on || many == 0 {
        return;
    }
    let mut n = None;
    if many == 1 {
        if hub().cfg().party.upgrade != "surprise" {
            return;
        }
        let l: Vec<u8> = gather::BUILT.iter().copied().filter(|n| gather::number(*n, 1, set.wants(*n), false).is_some()).collect();
        // (its face has these three in it already)
        let own = |n: &u8| *n < gather::OWN && gather::number(*n, 1, set.wants(*n), false) == Some(1);
        n = PICKER.lock().unwrap().get_or_insert_with(|| Picker::new(now_ms() as u64)).one_of(Part::Updates, &l, &set).filter(|n| !own(n));
        if n.is_none() {
            return;
        }
    }
    if let Err(e) = start(Part::Updates, n, How::Real, (HERE, to), None).await {
        tracing::info!("the update shows on one Companion only: {e:#}");
    }
}
/// They're showing the update that's coming in.
pub(crate) fn coming() -> bool {
    with(|s| s.coming) == Some(true)
}
/// This much of it is in.
pub(crate) fn pct(p: u8) {
    let ids = with(|s| {
        s.coming.then(|| {
            s.till = Instant::now() + QUIET;
            [s.ids.clone(), s.rest.clone()].concat()
        })
    });
    if let Some(ids) = ids.flatten() {
        tell(&ids, &json!({"t": "group_update", "do": "pct", "p": p.min(100), "at": now_ms() + 200}));
    }
}
/// All of it is: they stay where they are till the app has started again.
pub(crate) fn done() {
    pct(100);
    let Some(mut k) = with(|s| s.coming.then(|| s.kept.clone())).flatten() else { return };
    k.at = chrono::Utc::now().timestamp();
    if let Err(e) = serde_json::to_string(&k).map_err(std::io::Error::other).and_then(|t| crate::files::write(&path(), &t)) {
        tracing::warn!("can't keep what the Companions are showing: {e}"); // (then they open where they belong)
    }
}
/// It couldn't be built or downloaded.
pub(crate) fn failed() {
    if coming() {
        end();
    }
}
fn path() -> PathBuf {
    hub().config_path().with_file_name("deskbot_gather.json")
}

fn fresh(k: &Kept, now: i64) -> bool {
    (0..FRESH).contains(&now.saturating_sub(k.at))
}
/// What was kept, if it's from just now and this is the version it was for.
fn good(text: &str, now: i64, version: &str) -> Option<Kept> {
    let k: Kept = serde_json::from_str(text).ok()?;
    let ids: Vec<&String> = k.seats.iter().map(|s| &s.id).collect();
    let right = fresh(&k, now) && k.to == version && k.from != k.to && gather::BUILT.contains(&k.n) && gather::suits(k.n, ids.len()) && ids.contains(&&k.host) && k.aside.len() <= 16 && (k.aside.is_empty() || (100..=720).contains(&k.little.0) && (60..=3000).contains(&k.little.1))
        && !gather::is_guest(&k.host) && ids.iter().all(|i| companions::is(i) || gather::is_guest(i)) && k.aside.iter().all(|s| companions::is(&s.id)) && (160..=720).contains(&k.size) && (100..=3000).contains(&k.side) && k.seats.iter().chain(&k.aside).all(|s| s.x.unsigned_abs() < 60_000 && s.y.unsigned_abs() < 60_000);
    right.then_some(k)
}
/// The app has started: before any Companion does. Whatever comes of it, it's only used once.
pub(crate) fn load() {
    let Ok(t) = std::fs::read_to_string(path()) else { return };
    let _ = std::fs::remove_file(path());
    *BACK.lock().unwrap() = good(&t, chrono::Utc::now().timestamp(), HERE);
}
/// Where this one's window was, for when it starts: left, top, side and size.
pub(crate) fn seat(id: &str) -> Option<String> {
    let mut b = BACK.lock().unwrap();
    // (it was a long time before any of them started)
    if b.as_ref().is_some_and(|k| !fresh(k, chrono::Utc::now().timestamp())) {
        *b = None;
    }
    let k = b.as_ref().filter(|k| !k.boxed)?;
    if let Some(s) = k.aside.iter().find(|s| s.id == id) {
        return Some(format!("{},{},{},{}", s.x, s.y, k.little.1, k.little.0));
    }
    let s = k.seats.iter().find(|s| s.id == id)?;
    Some(format!("{},{},{},{}", s.x, s.y, k.side, k.size))
}
/// What `seat` said.
pub(crate) fn read_seat(t: &str) -> Option<((i32, i32), i32, u16)> {
    let l: Vec<i32> = t.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    let [x, y, side, size] = l[..] else { return None };
    Some(((x, y), side.clamp(60, 3000), size.clamp(100, 720) as u16))
}
/// One of them has connected again. True: they'll show the end of the update together (or if somebody's missing, `alone` is
/// called once those that are here have gone home).
pub(crate) fn back(alone: impl FnOnce(&str) + Send + 'static) -> bool {
    if BACK.lock().unwrap().is_none() {
        return false;
    }
    if WAITING.swap(true, Relaxed) {
        return true;
    }
    tokio::spawn(async move {
        let end = Instant::now() + ALL_BACK;
        let all = || {
            let here = hub().desk_ids();
            BACK.lock().unwrap().as_ref().is_some_and(|k| k.ours().iter().all(|s| here.contains(s)))
        };
        while !all() && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        // (once their windows are there)
        tokio::time::sleep(Duration::from_millis(2500)).await;
        let whole = all();
        let Some(k) = BACK.lock().unwrap().take() else { return };
        let (ids, rest) = (k.ours(), k.watch());
        let everyone = [ids.clone(), rest.clone()].concat();
        if !whole {
            tell(&everyone, &json!({"t": "group_update", "do": "home", "at": now_ms() + 80}));
            tokio::time::sleep(Duration::from_millis(2500)).await;
            return alone(&k.from);
        }
        crate::desk::let_alone();
        if k.boxed {
            // (the box they had it in is shut again: they play the end of it in their windows)
            if let Err(e) = start(Part::Updates, Some(k.n), How::End, (&k.from, &k.to), None).await {
                tracing::info!("the end of the update shows on one Companion only: {e:#}");
                alone(&k.from);
            }
            return;
        }
        let speed = settings().big_speed;
        let (m, _) = go(&k, None, true, true, false, speed, now_ms());
        let long = 0.5 + (update::live::lasts(k.n, k.seats.len(), true) + 2.2) * 100.0 / speed.max(50) as f32;
        *NOW.lock().unwrap() = Some(Show { n: k.n, ids: ids.clone(), rest, host: k.host.clone(), coming: false, call: None, till: Instant::now() + Duration::from_secs_f32(long), kept: k });
        tell(&everyone, &m);
    });
    true
}

// ------------------------------------------------------------ now and then, and from the app ---

/// Play on the Group Animations page.
pub(crate) async fn play((part, n): Kind) -> Result<()> {
    // the version before this one, from the changelog
    let was = include_str!("../CHANGELOG.md").lines().filter_map(|l| l.strip_prefix("## [")?.split(']').next()).nth(1).unwrap_or("");
    start(part, Some(n), How::Shown, if part == Part::Updates { (was, HERE) } else { ("", "") }, None).await
}

/// The settings for what's heard on the PC for this one, as loud as it has been set to.
pub(crate) fn cfg_of(me: &str) -> std::sync::Arc<crate::config::Config> {
    crate::desk::cfg_for(hub().cfg(), VOLUME.lock().unwrap().as_ref().and_then(|v| v.get(me).copied()).unwrap_or(100), me)
}
pub(crate) fn volume(me: &str, pct: u8) {
    VOLUME.lock().unwrap().get_or_insert_default().insert(me.into(), pct);
}

/// What Companion `me` says about it.
pub(crate) fn from_desk(me: &str, m: &Value) {
    match m["do"].as_str().unwrap_or("") {
        "up_here" => {
            if let Some(s) = SAID.lock().unwrap().as_mut() {
                s.insert(me.into(), here(me, m));
            }
            ANSWER.notify_one();
        }
        // somebody has a use for its window
        "up_off" => {
            if with(|s| s.ids.iter().any(|i| i == me) || s.kept.aside.iter().any(|a| a.id == me)) == Some(true) {
                end();
            } else if BACK.lock().unwrap().as_ref().is_some_and(|k| k.seats.iter().chain(&k.aside).any(|s| s.id == me)) {
                // (they were only waiting for the end of it)
                if let Some(k) = BACK.lock().unwrap().take() {
                    tell(&[k.ours(), k.watch()].concat(), &json!({"t": "group_update", "do": "home", "at": now_ms() + 80}));
                }
            }
        }
        // the one with its group's box, or one that isn't joined to any, thinks it's time for a big one
        "up_play" => {
            let Some(n) = m["n"].as_u64().and_then(|n| u8::try_from(n).ok()).filter(|n| settings().allows((Part::Big, *n))) else { return };
            let ids = match companions::host_of(me) {
                None => vec![me.to_string()],
                Some(h) if h == me => companions::members(me),
                _ => return,
            };
            tokio::spawn(async move {
                if let Err(e) = start(Part::Big, Some(n), How::Shown, ("", ""), Some(&ids)).await {
                    tracing::debug!("a big one didn't play: {e:#}");
                }
            });
        }
        // its guests are being called, or sent home again
        "up_call" => {
            let Some((ring, kept)) = with(|s| (s.host == me).then(|| Some((s.call?, s.kept.clone())))).flatten().flatten() else { return };
            let out = m["out"] == true;
            let seats: Vec<Seat> = kept.seats.iter().map(|s| Seat { id: s.id.clone(), at: (s.x, s.y), cell: (s.c, s.r) }).collect();
            sounds(me, kept.to.is_empty(), move |speed| calls::Stage::new(ring, &seats, kept.side, Default::default(), vec![]).map_or(vec![], |s| calls::sound(&s, out, speed)));
        }
        // a stretch of a themed one: that's longer than what a device has as a cue
        "up_sound" => {
            let (Some(n), Some(p)) = (m["n"].as_u64().filter(|n| *n < update::many() as u64), m["p"].as_u64().and_then(|p| u8::try_from(p).ok())) else { return };
            let n = n as u8;
            let Some((many, fun)) = with(|s| (s.host == me && s.n == n + gather::OWN).then(|| (s.kept.seats.len(), s.kept.to.is_empty()))).flatten() else { return };
            sounds(me, fun, move |speed| update::sound(n, p, many, speed));
        }
        _ => {}
    }
}

/// Plays what `make` gives (16 kHz, at that speed) on the PC, as loud as Companion `me` is, if it may be heard. `fun`: it has
/// nothing to do with an update.
fn sounds(me: &str, fun: bool, make: impl FnOnce(f32) -> Vec<i16> + Send + 'static) {
    let cfg = cfg_of(me);
    if !(if fun { settings().big_sound } else { cfg.party.upgrade_sound }) || !crate::quiet::lets_cue(me, 10, false) {
        return;
    }
    let turn = crate::pcaudio::show_turn();
    let (device, volume) = (cfg.voice.pc_device.clone(), crate::quiet::volume(me, cfg.voice.pc_volume));
    tokio::task::spawn_blocking(move || {
        let pcm = make(settings().big_speed as f32 / 100.0);
        if !pcm.is_empty() {
            crate::pcaudio::play_show(turn, pcm, &device, volume);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    const AREA: (i32, i32, i32, i32) = (0, 0, 1920, 1040);
    fn at(l: &[(i32, i32)]) -> Vec<Here> {
        l.iter().enumerate().map(|(i, a)| Here { id: id(i), at: *a, side: 218, size: 200, dpi: 96, area: AREA, free: true, may: true, boxed: false }).collect()
    }
    fn id(i: usize) -> String {
        if i == 0 { "desk".into() } else { format!("desk{}", i + 1) }
    }
    fn group(l: &[(i32, i32)]) -> Vec<Vec<Cell>> {
        vec![l.iter().enumerate().map(|(i, c)| (id(i), c.0, c.1)).collect()]
    }
    const ROW: [(i32, i32); 4] = [(0, 0), (1, 0), (2, 0), (3, 0)];
    fn row() -> Vec<Here> {
        at(&ROW.map(|c| (300 + c.0 * 218, 500)))
    }
    fn many(part: Part, all: &[Here], groups: &[Vec<Cell>], set: &Settings) -> std::collections::BTreeSet<u8> {
        let mut p = Picker::new(7);
        (0..1500).filter_map(|_| choose(part, None, all, groups, set, &mut p).ok()).map(|p| p.0).collect()
    }

    /// Whoever is there, and no guests.
    fn here_only() -> Settings {
        Settings { take: deskbudai_desktop::grp::HERE, ..Settings::default() }
    }
    fn guests(p: &Plan) -> usize {
        p.seats.iter().filter(|s| gather::is_guest(&s.id)).count()
    }

    #[test]
    fn one_that_suits() {
        let set = here_only();
        // free to move: any of them, however many there are; on its own, what one can do alone
        for n in 2..=4 {
            assert_eq!(many(Part::Updates, &row()[..n], &[], &set).len(), 43, "{n}");
        }
        assert_eq!(many(Part::Updates, &row()[..1], &[], &set), [0, 1, 2].into_iter().chain(11..43).collect());
        // disliked ones never, and that goes for both
        let mut s = set.clone();
        s.dislike[Part::Updates as usize] = !(1 << 8);
        assert_eq!(many(Part::Updates, &row(), &[], &s), [8].into());
        assert_eq!(many(Part::Big, &row(), &[], &s), [8].into());
        s.dislike[Part::Updates as usize] = !0;
        assert_eq!(choose(Part::Updates, None, &row(), &[], &s, &mut Picker::new(1)), Err(NO_ROOM));
        // one asked for is shown all the same, with a guest if it can't be done alone
        assert_eq!(choose(Part::Updates, Some(3), &row(), &[], &s, &mut Picker::new(1)).unwrap().0, 3);
        let p = choose(Part::Updates, Some(3), &row()[..1], &[], &set, &mut Picker::new(1)).unwrap().1;
        assert_eq!((p.seats.len(), guests(&p)), (2, 1));
        assert_eq!(choose(Part::Updates, Some(3), &[], &[], &set, &mut Picker::new(1)), Err(TOO_FEW));
        // all six of them do it
        let six = at(&[(0, 0), (300, 0), (600, 0), (900, 0), (1200, 0), (0, 500)]);
        assert_eq!(choose(Part::Big, Some(9), &six, &[], &set, &mut Picker::new(1)).unwrap().1.seats.len(), 6);
    }
    /// How Many Take Part: guests come if there are too few, and the rest stand by if there are too many.
    #[test]
    fn how_many_take_part() {
        let mut set = Settings::default();
        let one = |n, all: &[Here], groups: &[Vec<Cell>], set: &Settings| choose(Part::Updates, Some(n), all, groups, set, &mut Picker::new(1)).unwrap().1;
        // two that are joined stay where they are, and two guests join on to them
        let two = at(&[(300, 500), (518, 500)]);
        let p = one(3, &two, &group(&ROW[..2]), &set);
        assert_eq!((p.seats.len(), guests(&p), p.aside.len(), p.moves), (4, 2, 0, true));
        assert!(p.seats.iter().filter(|s| !gather::is_guest(&s.id)).all(|s| two.iter().any(|h| h.id == s.id && h.at == s.at)));
        // there's no room to their right: the guests go to the left, or wherever there is some
        let edge = at(&[(1920 - 436, 500), (1920 - 218, 500)]);
        let p = one(3, &edge, &group(&ROW[..2]), &set);
        assert!(guests(&p) == 2 && p.seats.iter().all(|s| s.at.0 >= 0 && s.at.0 + p.side <= 1920));
        // Mad Lab was drawn for three: one of the four stands by, clear of the rest, but never the main one
        let p = one(5, &row(), &group(&ROW), &set);
        assert_eq!((p.seats.len(), guests(&p), p.aside.len()), (3, 0, 1));
        assert!(p.seats.iter().any(|s| s.id == "desk") && p.little.1 < p.side);
        let (l, r) = (p.seats.iter().map(|s| s.at.0).min().unwrap(), p.seats.iter().map(|s| s.at.0 + p.side).max().unwrap());
        assert!(p.aside.iter().all(|a| a.1.0 + p.little.1 <= l || a.1.0 >= r));
        // a number of its own goes before the general one
        set.take = 8;
        set.take_each[9] = 2;
        assert_eq!((one(3, &row(), &[], &set).seats.len(), one(9, &row(), &[], &set).seats.len()), (8, 2));
        let p = one(9, &row()[..1], &[], &set);
        assert_eq!((p.seats.len(), guests(&p)), (2, 1));
        // a film is on, so nobody comes or goes: those that are there do it
        let mut still = two.clone();
        still.iter_mut().for_each(|h| h.may = false);
        let p = one(3, &still, &group(&ROW[..2]), &set);
        assert_eq!((p.seats.len(), guests(&p), p.moves), (2, 0, false));
        // nothing may be moved: guests may still come to a group that suits
        set.move_windows = false;
        set.take = 4;
        let p = one(3, &two, &group(&ROW[..2]), &set);
        assert_eq!((p.seats.len(), guests(&p)), (4, 2));
    }
    /// The box they share is open: it's played in there, by the one that has it, whatever shape they're joined in.
    #[test]
    fn in_the_shared_chat_box() {
        let mut set = Settings::default();
        let mut all = at(&[(300, 500)]);
        (all[0].boxed, all[0].free) = (true, false);
        let p = choose(Part::Big, Some(9), &all, &group(&ROW[..3]), &set, &mut Picker::new(1)).unwrap().1;
        assert_eq!((p.seats.len(), guests(&p), p.boxed.as_deref(), p.moves), (4, 1, Some("desk"), false));
        assert_eq!(many(Part::Big, &all, &group(&ROW), &set).len(), 43);
        // fewer than there are: the one with the box is always among them
        set.take = 2;
        let p = choose(Part::Big, Some(9), &all, &group(&ROW), &set, &mut Picker::new(1)).unwrap().1;
        assert!(p.seats.len() == 2 && p.aside.is_empty() && p.seats.iter().any(|s| s.id == "desk"));
        set.big_box = false;
        assert_eq!(choose(Part::Big, Some(9), &all, &group(&ROW), &set, &mut Picker::new(1)), Err(BUSY));
        // somebody who isn't in that group does it on the desktop
        all.push(Here { id: "desk9".into(), at: (1200, 300), boxed: false, free: true, ..all[0].clone() });
        assert_eq!(choose(Part::Big, Some(11), &all, &group(&ROW), &here_only(), &mut Picker::new(1)).unwrap().1.boxed.as_deref(), Some("desk"));
        assert_eq!(choose(Part::Big, Some(11), &all, &group(&ROW), &Settings { big_box: false, ..here_only() }, &mut Picker::new(1)).unwrap().1.seats[0].id, "desk9");
    }
    /// A lone Companion's own box, which nobody's using: only the ones that fill it, and never a small one.
    #[test]
    fn in_a_box_of_its_own() {
        let mut all = at(&[(300, 500)]);
        (all[0].boxed, all[0].free) = (true, false);
        assert_eq!(many(Part::Big, &all, &[], &here_only()), (25..43).collect());
        let p = choose(Part::Big, Some(30), &all, &[], &Settings::default(), &mut Picker::new(1)).unwrap().1;
        assert_eq!((p.seats.len(), p.boxed.as_deref()), (1, Some("desk")));
        assert_eq!(choose(Part::Big, Some(11), &all, &[], &here_only(), &mut Picker::new(1)), Err(BUSY));
        // an update has no small one to go on with there if somebody comes back, so it's shown the plain way
        assert_eq!(choose(Part::Updates, Some(30), &all, &[], &here_only(), &mut Picker::new(1)), Err(BUSY));
        assert_eq!(choose(Part::Big, None, &all, &[], &Settings { big_box: false, ..here_only() }, &mut Picker::new(1)), Err(BUSY));
    }
    #[test]
    fn the_themed_ones_alone() {
        let set = here_only();
        let one = |n, all: &[Here], groups: &[Vec<Cell>]| choose(Part::Updates, Some(n), all, groups, &set, &mut Picker::new(1));
        let (all, joined) = (row(), group(&ROW[..3]));
        // on its own it stays where it is; if there's no room for the bar under it, it goes up a little
        let p = one(11, &all[..1], &[]).unwrap().1;
        assert!(p.seats.len() == 1 && p.seats[0].at == all[0].at);
        let low = at(&[(300, 1040 - 218)]);
        let p = one(24, &low, &[]).unwrap().1;
        assert!(p.moves && p.seats[0].at.1 < low[0].at.1);
        // one of them is busy: the main one does it alone, and as it's joined it isn't pulled away from the others
        let mut three = at(&[(300, 1040 - 218), (518, 1040 - 218), (736, 1040 - 218)]);
        assert_eq!(one(12, &three, &joined).unwrap().1.seats.len(), 3);
        three[2].free = false;
        let p = one(12, &three, &joined).unwrap().1;
        assert!(p.seats.len() == 1 && p.seats[0].id == "desk" && !p.moves);
        three[0].free = false;
        assert_eq!(one(12, &three, &joined), Err(BUSY));
        assert_eq!(one(12, &[], &[]), Err(TOO_FEW));
    }
    #[test]
    fn nobody_moves_when_they_may_not() {
        let set = Settings::default();
        // a film is on: only what suits how they're joined, where they are
        let mut all = row();
        all.iter_mut().for_each(|h| h.may = false);
        let got = many(Part::Updates, &all, &group(&ROW), &set);
        assert_eq!(got, [0, 2, 3, 5, 7, 8, 10].into_iter().chain(11..43).collect());
        let p = choose(Part::Updates, Some(3), &all, &group(&ROW), &set, &mut Picker::new(1)).unwrap().1;
        assert!(!p.moves && p.seats.iter().enumerate().all(|(i, s)| s.at == all[i].at));
        assert_eq!(choose(Part::Updates, None, &all, &[], &set, &mut Picker::new(1)), Err(BUSY), "not joined, so there's nothing they can do");
        // switched off: the same
        let s = Settings { move_windows: false, ..set.clone() };
        assert_eq!(many(Part::Updates, &row(), &group(&ROW), &s), got);
        // one of the group has its box open: not that group
        let mut all = row();
        all[2].free = false;
        assert_eq!(choose(Part::Updates, None, &all, &group(&ROW), &set, &mut Picker::new(1)), Err(BUSY));
    }
    #[test]
    fn what_they_say_is_checked() {
        let m = json!({"x": 10, "y": -20, "side": 218, "size": 200, "dpi": 96, "area": [0, 0, 1920, 1040], "free": true, "may": false, "shown": true});
        let h = here("desk2", &m).unwrap();
        assert!(h.id == "desk2" && h.at == (10, -20) && h.free && !h.may);
        for (k, v) in [("x", json!("a")), ("x", json!(1e12)), ("side", json!(0)), ("side", json!(90_000)), ("size", json!(-1)), ("dpi", json!(null)), ("area", json!([0, 0, 1])), ("area", json!([0, 0, 0, 0])), ("shown", json!(false))] {
            let mut m = m.clone();
            m[k] = v;
            assert!(here("desk2", &m).is_none(), "{k}");
        }
    }
    fn kept() -> Kept {
        let seats = row().iter().enumerate().map(|(i, h)| Place { id: h.id.clone(), x: h.at.0, y: h.at.1, c: i as i32, r: 0 }).collect();
        Kept { at: 1000, from: "0.1.0".into(), to: "0.2.0".into(), n: 3, host: "desk".into(), size: 200, side: 218, way: 1, seats, aside: vec![], little: (0, 0), boxed: false }
    }
    #[test]
    fn only_for_the_restart() {
        let t = |k: &Kept| serde_json::to_string(k).unwrap();
        let k = kept();
        assert_eq!(good(&t(&k), 1090, "0.2.0"), Some(k.clone()));
        assert_eq!(good(&t(&k), 1000 + FRESH, "0.2.0"), None, "long ago");
        assert_eq!(good(&t(&k), 900, "0.2.0"), None, "the clock went back");
        assert_eq!(good(&t(&k), 1090, "0.1.0"), None, "the new version never started");
        let alone = Kept { n: 11, seats: k.seats[..1].to_vec(), ..k.clone() };
        assert_eq!(good(&t(&alone), 1090, "0.2.0"), Some(alone));
        // with a guest, who isn't one of theirs, and one that stands by
        let place = |id: &str| Place { id: id.into(), x: 0, y: 0, c: 1, r: 0 };
        let taken = Kept { seats: vec![k.seats[0].clone(), place("guest1")], aside: vec![place("desk2")], little: (120, 144), ..k.clone() };
        assert_eq!(good(&t(&taken), 1090, "0.2.0"), Some(taken.clone()));
        assert_eq!((taken.ours(), taken.watch()), (vec!["desk".to_string()], vec!["desk2".to_string()]));
        for bad in [Kept { host: "guest1".into(), ..taken.clone() }, Kept { aside: vec![place("guest2")], ..taken.clone() }, Kept { little: (0, 0), ..taken.clone() }] {
            assert_eq!(good(&t(&bad), 1090, "0.2.0"), None);
        }
        assert_eq!(good("{}", 1090, ""), None);
        assert_eq!(good("not json", 1090, "0.2.0"), None);
        for bad in [Kept { side: 0, ..k.clone() }, Kept { n: 43, ..k.clone() }, Kept { seats: vec![k.seats[0].clone(), place("x")], ..k.clone() }, Kept { host: "desk9".into(), ..k.clone() }, Kept { seats: vec![], ..k.clone() }] {
            assert_eq!(good(&t(&bad), 1090, "0.2.0"), None);
        }
        assert_eq!(read_seat("-10,20,218,200"), Some(((-10, 20), 218, 200)));
        assert!(["", "1,2,3", "1,2,3,x"].iter().all(|t| read_seat(t).is_none()));
    }
    #[test]
    fn guests_are_called() {
        use deskbudai_desktop::grp::update::live::{Told, ONLY};
        let (one, set, mut p) = (row()[..1].to_vec(), Settings::default(), Picker::new(1));
        let with_guests = choose(Part::Big, Some(3), &one, &[], &set, &mut p).unwrap().1;
        assert!(guests(&with_guests) > 0);
        let mut ask = |plan: &Plan, all: &[Here], how, set: &Settings| called(plan, all, None, how, set, &mut p);
        // any of the ten, and either ending
        let seen: std::collections::HashSet<(u8, bool)> = (0..400).filter_map(|_| ask(&with_guests, &one, How::Shown, &set)).map(|r| (r.n, r.other)).collect();
        assert_eq!(seen.len(), 20);
        assert!(ask(&with_guests, &one, How::Real, &set).is_some_and(|r| !r.only));
        // they're just there: only the end is left, windows stay where they are, the list is off or all of it is disliked
        assert_eq!(ask(&with_guests, &one, How::End, &set), None);
        let stays = vec![Here { may: false, ..one[0].clone() }];
        assert_eq!(ask(&with_guests, &stays, How::Shown, &set), None);
        let mut none = set.clone();
        none.dislike[Part::Calls as usize] = !0;
        for s in [Settings { move_windows: false, ..set.clone() }, Settings { parts: set.parts & !(1 << Part::Calls as u8), ..set.clone() }, none] {
            assert_eq!(ask(&with_guests, &one, How::Shown, &s), None);
        }
        let own = choose(Part::Big, Some(3), &row(), &[], &here_only(), &mut Picker::new(1)).unwrap().1;
        assert_eq!(ask(&own, &row(), How::Shown, &set), None, "nobody to call");
        // Play: two guests, or as many as are wanted; never with eight there, or in the chat box
        for (many, take, want) in [(1, 255, 2), (3, 255, 2), (2, 7, 5), (4, 3, 2), (2, 0, 2)] {
            let plan = to_call(&row()[..many], &[], &Settings { take, ..set.clone() }, &mut Picker::new(1)).unwrap().1;
            assert_eq!((guests(&plan), plan.seats.len()), (want, many + want), "{many} {take}");
        }
        let eight = at(&(0..8).map(|i| (i % 4 * 300, i / 4 * 400)).collect::<Vec<_>>());
        assert_eq!(to_call(&eight, &[], &set, &mut Picker::new(1)).unwrap_err(), NO_ROOM);
        let boxed = vec![Here { boxed: true, ..one[0].clone() }];
        assert_eq!(to_call(&boxed, &[], &set, &mut Picker::new(1)).unwrap_err(), BOXED);
        // and the message: it's called first, and then it starts
        let mut k = kept();
        k.seats[3].id = "guest1".into();
        for (speed, by) in [(100, 1.0), (200, 2.0)] {
            let ring = Ring { n: 8, other: true, only: true };
            let (m, at) = go(&k, Some(ring), false, true, false, speed, 1000);
            let Some(Told::Go(g)) = update::live::understood(&m.to_string()) else { panic!("{m}") };
            assert_eq!(g.call, Some((ring, 1350)));
            assert!((at as f32 - 1350.0 - calls::lasts(ring, 1).0 * 1000.0 / by).abs() < 2.0, "{at}");
        }
        assert!(ONLY > 0.5);
    }
    /// A Task Group's: nobody comes out of the tray, and the caller is done with it before it's called off.
    #[test]
    fn a_task_group_is_called() {
        use deskbudai_desktop::grp::update::live::Told;
        for (name, n, sets_off, away) in FOR_TASKS {
            assert!(calls::BUILT.contains(&n) && 1.0 < sets_off && sets_off < away && away < calls::lasts(Ring { n, other: false, only: true }, 1).0, "{name}");
            for left in [false, true] {
                let me = &row()[0];
                let (k, m) = to_tasks(me, Ring { n, other: false, only: true }, left, 100, 1000);
                let Some(Told::Go(g)) = update::live::understood(&m.to_string()) else { panic!("{m}") };
                assert!(g.real_ones && g.host == me.id && g.seats[0].at == me.at && gather::is_guest(&g.seats[1].id) && (g.seats[1].at.0 < me.at.0) == left);
                assert!(g.call.is_some_and(|c| c.1 == 1350) && k.to.is_empty() && !g.real);
            }
        }
    }
    /// A group's open box comes before one of somebody on its own.
    #[test]
    fn the_shared_box_comes_first() {
        let mut l = row();
        l.iter_mut().for_each(|h| (h.free, h.boxed) = (false, false));
        (l[0].boxed, l[1].boxed) = (true, true);
        let g = vec![vec![(id(1), 0, 0), (id(2), 1, 0)]];
        let p = choose(Part::Big, Some(3), &l, &g, &Settings::default(), &mut Picker::new(1)).unwrap().1;
        assert_eq!(p.boxed, Some(id(1)));
    }
    #[test]
    fn they_understand_it() {
        use deskbudai_desktop::grp::update::live::Told;
        let (m, at) = go(&kept(), None, true, false, true, 100, 50_000);
        let Some(Told::Go(g)) = update::live::understood(&m.to_string()) else { panic!("{m}") };
        assert_eq!((g.n, g.real, g.fin, g.seats.len(), g.side, g.at, g.host.as_str(), g.to.as_str()), (3, true, false, 4, 218, at, "desk", "0.2.0"));
        assert_eq!(at, 50_250 + 1800);
        assert_eq!(go(&kept(), None, true, false, true, 200, 0).1, 250 + 725 + 350, "twice as fast");
        for m in [json!({"t": "group_update", "do": "ask"}), json!({"t": "group_update", "do": "pct", "p": 40, "at": 5}), json!({"t": "group_update", "do": "home", "at": 5})] {
            assert!(update::live::understood(&m.to_string()).is_some(), "{m}");
        }
    }
}
