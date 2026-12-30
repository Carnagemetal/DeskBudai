//! Faces of the user's own: pixel art, 16, 32 or 48 a side, with pictures for seven moods, drawn in the app page. Each bot and
//! Companion can have one in place of the built-in eyes. Kept in `deskbot_faces.json`, one file for each profile.
//!
//! A face is only colours and which of them each pixel is: a picture that's added is made into that in the browser, so no
//! image file ever comes here. `check` goes over every one that comes in, imported or drawn, and a device checks what it's
//! sent again (`deskbot-fw/src/pixface.rs`, which says how it's packed). Only a device that says `"faces":true` is sent one.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

use crate::app::hub;
use crate::{bots, companions};

/// In the order a device has them.
const MOODS: [&str; 7] = ["idle", "blink", "listening", "thinking", "talking", "happy", "sleeping"];
const MOST: usize = 24;
const MOST_FRAMES: usize = 8;
const KIND: u8 = 10;
/// How long one that's being tried stays: each of its moods once, and a while after.
const TRY: Duration = Duration::from_secs(25);

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Mood {
    /// how long each picture is up
    ms: u32,
    /// a hex digit for each pixel, row by row: which of the colours it is
    frames: Vec<String>,
}
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Face {
    id: String,
    name: String,
    size: usize,
    /// "#rrggbb"; the first is the background, always black
    colours: Vec<String>,
    moods: BTreeMap<String, Mood>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Store {
    faces: Vec<Face>,
    /// which one each bot and Companion has
    on: BTreeMap<String, String>,
}

static FILE: Mutex<()> = Mutex::new(());
/// The devices there now that can draw one.
static CAN: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);
static TRIED: AtomicU32 = AtomicU32::new(0);

fn store() -> Result<Store> {
    crate::files::load(&hub().config_path().with_file_name("deskbot_faces.json"))
}
fn change<R>(f: impl FnOnce(&mut Store) -> Result<R>) -> Result<R> {
    let _one = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = store()?;
    let r = f(&mut s)?;
    crate::files::write(&hub().config_path().with_file_name("deskbot_faces.json"), &serde_json::to_string(&s)?)?;
    Ok(r)
}

fn rgb(c: &str) -> Option<u32> {
    let h = c.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
    u32::from_str_radix(h, 16).ok()
}

/// A face as it came from the page (drawn or imported), if everything about it is right. Whatever else was in it is left out.
fn check(v: &Value) -> Result<Face> {
    let Ok(mut f) = serde_json::from_value::<Face>(v.clone()) else { bail!("that isn't a DeskBudai face") };
    f.name = bots::clean(&v["name"], 24);
    if f.name.is_empty() {
        bail!("give the face a name");
    }
    if ![16, 32, 48].contains(&f.size) {
        bail!("a face is 16, 32 or 48 pixels a side");
    }
    if !(2..=16).contains(&f.colours.len()) || f.colours.iter().any(|c| rgb(c).is_none()) {
        bail!("a face has 2 to 16 colours");
    }
    if rgb(&f.colours[0]) != Some(0) {
        bail!("the first colour is the background, and has to be black");
    }
    if f.moods.keys().any(|m| !MOODS.contains(&m.as_str())) {
        bail!("that has a mood I don't know");
    }
    f.moods.retain(|_, m| !m.frames.is_empty());
    if !f.moods.contains_key("idle") {
        bail!("draw the Idle mood first: it's shown for any that are missing");
    }
    for m in f.moods.values_mut() {
        if m.frames.len() > MOST_FRAMES {
            bail!("a mood has {MOST_FRAMES} pictures at most");
        }
        m.ms = m.ms.clamp(50, 2000) / 10 * 10;
        let fits = |p: &String| p.len() == f.size * f.size && p.bytes().all(|b| (b as char).to_digit(16).is_some_and(|d| (d as usize) < f.colours.len()));
        if !m.frames.iter().all(fits) {
            bail!("one of its pictures is damaged");
        }
    }
    Ok(f)
}

/// A file of faces out of a backup, as it's put back: each goes through the same checks as one that's imported, and what isn't
/// right is left out.
pub fn from_backup(v: &Value) -> Value {
    let mut s = Store::default();
    let id_ok = |i: &str| i.strip_prefix('f').is_some_and(|n| n.parse::<u32>().is_ok());
    for f in v["faces"].as_array().into_iter().flatten().take(MOST).filter_map(|f| check(f).ok()) {
        if id_ok(&f.id) && !s.faces.iter().any(|o| o.id == f.id) {
            s.faces.push(f);
        }
    }
    for (d, i) in v["on"].as_object().into_iter().flatten().take(100) {
        if let Some(i) = i.as_str().filter(|i| d.len() <= 40 && s.faces.iter().any(|f| f.id == *i)) {
            s.on.insert(d.clone(), i.into());
        }
    }
    json!(s)
}

/// The face as a device takes it: see pixface.rs in the firmware. It must have been through `check`.
fn pack(f: &Face) -> Vec<u8> {
    let mut v = vec![1, f.size as u8, f.colours.len() as u8];
    for c in &f.colours {
        let c = rgb(c).unwrap_or(0);
        v.extend((((c >> 19 & 31) << 11 | (c >> 10 & 63) << 5 | c >> 3 & 31) as u16).to_be_bytes());
    }
    for m in MOODS {
        let m = f.moods.get(m);
        v.extend([m.map_or(0, |m| m.frames.len() as u8), m.map_or(20, |m| (m.ms / 10).clamp(5, 200) as u8)]);
    }
    for m in MOODS.iter().filter_map(|m| f.moods.get(*m)) {
        for p in &m.frames {
            let d = |b: u8| (b as char).to_digit(16).unwrap_or(0) as u8;
            v.extend(p.as_bytes().chunks_exact(2).map(|b| d(b[0]) << 4 | d(b[1])));
        }
    }
    v
}

/// Send it (or none: the built-in eyes) to a device. `whose`: another Companion's, for its card; "" for its own.
fn send(to: &str, whose: &str, f: Option<&Face>, play: bool) -> bool {
    if CAN.lock().unwrap().get_or_insert_default().get(to) != Some(&true) {
        return false;
    }
    let mut v = vec![KIND, play as u8, whose.len() as u8];
    v.extend(whose.bytes());
    if let Some(f) = f {
        v.extend(pack(f));
    }
    hub().send_raw(to, Message::binary(v))
}
/// The one this device has now, to it and to the other Companions if it's one of them.
fn tell(s: &Store, id: &str, play: bool) {
    let f = s.on.get(id).and_then(|i| s.faces.iter().find(|f| f.id == *i));
    send(id, "", f, play);
    if companions::is(id) {
        for other in hub().desk_ids().iter().filter(|o| *o != id) {
            send(other, id, f, false);
        }
    }
}

/// A device has connected.
pub fn arrived(id: &str, can: bool) {
    CAN.lock().unwrap().get_or_insert_default().insert(id.into(), can);
    if can {
        match store() {
            Ok(s) => {
                tell(&s, id, false);
                if companions::is(id) {
                    for (o, i) in s.on.iter().filter(|(o, _)| companions::is(o) && *o != id) {
                        send(id, o, s.faces.iter().find(|f| f.id == *i), false);
                    }
                }
            }
            Err(e) => tracing::warn!("your faces: {e:#}"),
        }
    }
    hub().event(json!({"k": "faces"}));
}

/// Every bot and Companion there is.
fn known() -> Vec<String> {
    bots::ids().into_iter().chain(companions::list(&hub().cfg()).into_iter().map(|c| c.id)).collect()
}

/// For the app's page.
pub fn state() -> Result<Value> {
    let s = store()?;
    let cfg = hub().cfg();
    let can = CAN.lock().unwrap().clone().unwrap_or_default();
    let several = companions::several();
    let screens: Vec<Value> = bots::all()
        .into_iter()
        .map(|b| (bots::name_of(&b.id, &cfg), b.room, b.id, false))
        .chain(companions::list(&cfg).into_iter().map(|c| (if several { companions::name(&c.id, &cfg) } else { "Windows Companion".into() }, String::new(), c.id, true)))
        .filter(|x| x.3 || bots::has_screen(&x.2))
        .map(|(name, room, id, pc)| {
            let (on, here) = (s.on.get(&id), if pc { hub().desk_ids().contains(&id) } else { hub().board(&id).is_some() });
            // (one that's there and can't: its firmware is older)
            let main = if pc { companions::main_id(&cfg) == id } else { id == bots::MAIN };
            // (a Companion without a look of its own has the bot's)
            let follows = pc && hub().desk_settings_of(&id)["own_look"] != true;
            json!({"id": id, "name": name, "room": room, "pc": pc, "main": main, "follows": follows, "here": here, "old": here && can.get(&id) == Some(&false), "face": on})
        })
        .collect();
    Ok(json!({"faces": s.faces, "screens": screens, "most": MOST}))
}

fn ids(v: &Value) -> Vec<String> {
    let known = known();
    v.as_array().map(|l| l.iter().filter_map(|x| x.as_str()).filter(|x| known.iter().any(|k| k == x)).map(String::from).collect()).unwrap_or_default()
}

pub fn post(v: &Value) -> Result<Value> {
    let id = v["id"].as_str().unwrap_or("");
    let mut out = json!({});
    match v["op"].as_str().unwrap_or("") {
        "save" => {
            let mut f = check(&v["face"])?;
            out["id"] = json!(change(|s| {
                if let Some(old) = s.faces.iter_mut().find(|o| o.id == f.id) {
                    *old = f.clone();
                } else {
                    // (an id is only ever one of ours, so an imported face never takes the place of another)
                    if s.faces.len() >= MOST {
                        bail!("that's {MOST} faces already: delete one first");
                    }
                    let n = s.faces.iter().filter_map(|f| f.id.strip_prefix('f')?.parse::<u32>().ok()).max().unwrap_or(0);
                    f.id = format!("f{}", n.saturating_add(1));
                    s.faces.push(f.clone());
                }
                Ok(f.id.clone())
            })?);
            let (s, id) = (store()?, out["id"].as_str().unwrap_or("").to_string());
            TRIED.fetch_add(1, Relaxed);
            s.on.iter().filter(|(_, i)| **i == id).for_each(|(d, _)| tell(&s, d, false));
        }
        "delete" => {
            let was = change(|s| {
                let was: Vec<String> = s.on.iter().filter(|(_, i)| *i == id).map(|(d, _)| d.clone()).collect();
                s.faces.retain(|f| f.id != id);
                s.on.retain(|_, i| i != id);
                Ok(was)
            })?;
            let s = store()?;
            was.iter().for_each(|d| tell(&s, d, false));
        }
        // these have this one, and any other that had it goes back to the eyes. With no id: these go back to the eyes
        "use" => {
            let (on, known) = (ids(&v["on"]), known());
            let moved = change(|s| {
                if !id.is_empty() && !s.faces.iter().any(|f| f.id == id) {
                    bail!("that face has been deleted");
                }
                let was = s.on.clone();
                s.on.retain(|d, i| known.contains(d) && (id.is_empty() || i != id) && !on.contains(d));
                if !id.is_empty() {
                    s.on.extend(on.iter().map(|d| (d.clone(), id.to_string())));
                }
                Ok(known.iter().filter(|d| was.get(*d) != s.on.get(*d)).cloned().collect::<Vec<_>>())
            })?;
            let s = store()?;
            moved.iter().for_each(|d| tell(&s, d, false));
        }
        "play" => {
            let s = store()?;
            s.on.iter().filter(|(_, i)| *i == id).for_each(|(d, _)| tell(&s, d, true));
        }
        // one that isn't saved: it's on there for a while, then what was there comes back
        "try" => {
            let (f, on) = (check(&v["face"])?, ids(&v["on"]));
            if !on.iter().fold(false, |sent, d| send(d, "", Some(&f), true) | sent) {
                bail!("there's no bot connected that can show it. A bot with older software has to be updated first");
            }
            let n = TRIED.fetch_add(1, Relaxed) + 1;
            tokio::spawn(async move {
                tokio::time::sleep(TRY).await;
                if TRIED.load(Relaxed) == n {
                    put_back(&on);
                }
            });
            return Ok(out);
        }
        "untry" => {
            TRIED.fetch_add(1, Relaxed);
            put_back(&ids(&v["on"]));
            return Ok(out);
        }
        _ => bail!("I don't know how to do that with a face"),
    }
    hub().event(json!({"k": "faces"}));
    Ok(out)
}
fn put_back(on: &[String]) {
    if let Ok(s) = store() {
        on.iter().for_each(|d| tell(&s, d, false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pal() -> Value {
        json!({"id": "../x", "name": " Pixel \n Pal ", "size": 16, "colours": ["#000000", "#7cf0c0", "#FFFFFF"], "note": "left out",
            "moods": {"idle": {"ms": 204, "frames": ["01".repeat(128)]}, "talking": {"ms": 9, "frames": ["2".repeat(256), "0".repeat(256)]}, "happy": {"ms": 100, "frames": []}}})
    }
    #[test]
    fn a_good_one_is_packed_as_the_bot_reads_it() {
        let f = check(&pal()).unwrap();
        assert_eq!((f.name.as_str(), f.moods.len(), f.moods["idle"].ms, f.moods["talking"].ms), ("Pixel Pal", 2, 200, 50));
        assert!(!serde_json::to_string(&f).unwrap().contains("left out"));
        let b = pack(&f);
        assert_eq!(b[..9], [1, 16, 3, 0, 0, 0x7F, 0x98, 0xFF, 0xFF]);
        assert_eq!(b[9..23], [1, 20, 0, 20, 0, 20, 0, 20, 2, 5, 0, 20, 0, 20]);
        assert_eq!((b.len(), b[23], b[23 + 128], b[23 + 256]), (23 + 3 * 128, 0x01, 0x22, 0));
    }
    #[test]
    fn anything_else_is_turned_away() {
        let bad = |k: &str, v: Value| {
            let mut p = pal();
            *p.pointer_mut(k).unwrap() = v;
            check(&p).is_err()
        };
        assert!(bad("/name", json!("  ")) && bad("/name", json!(3)) && bad("/size", json!(17)) && bad("/size", json!(-16)) && bad("/size", json!(1e9)));
        assert!(bad("/colours", json!(["#000000"])) && bad("/colours", json!(vec!["#000000"; 17])) && bad("/colours", json!(["#000000", "red", "#ffffff"])) && bad("/colours/0", json!("#ffffff")));
        assert!(bad("/colours/1", json!("#+12345")) && bad("/colours/1", json!("#ééé")));
        assert!(bad("/moods", json!({})) && bad("/moods/idle/frames", json!([])) && bad("/moods/idle", json!("x")));
        assert!(bad("/moods/idle/frames/0", json!("0".repeat(255))) && bad("/moods/idle/frames/0", json!("3".repeat(256))) && bad("/moods/idle/frames/0", json!("é".repeat(128))));
        assert!(bad("/moods/talking/frames", json!(vec!["0".repeat(256); 9])));
        let mut p = pal();
        p["moods"]["angry"] = json!({"ms": 100, "frames": ["0".repeat(256)]});
        assert!(check(&p).is_err() && check(&json!([])).is_err() && check(&Value::Null).is_err());
    }
}
