//! Who an announcement goes to: The Whole House, all your bots, locations (a bot's room, a Companion's place), groups of
//! your own, and bots and Companions one by one. The last choice is remembered.

use super::*;

const MOST_GROUPS: usize = 12;
const MOST_PICKS: usize = 40;
const HOUSE: &str = "house";
const ALL: &str = "all";

/// A named set of locations, bots and Companions: "loc:Kitchen", "bot:<id>", "c:<id>".
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub members: Vec<String>,
}

/// A bot or a Companion that can be picked.
#[derive(Clone)]
struct One {
    key: String,
    /// what it's announced on
    dev: String,
    name: String,
    place: String,
    bot: bool,
    here: bool,
}

fn everyone(who: &str) -> Vec<One> {
    let cfg = hub().cfg();
    let can = devices(who, true);
    let mut l: Vec<One> = bots::all()
        .into_iter()
        .map(|b| One { key: format!("bot:{}", b.id), here: can.contains(&b.id), dev: b.id.clone(), name: bots::name_of(&b.id, &cfg), place: b.room, bot: true })
        .collect();
    let (desks, seen) = (hub().desk_ids(), others(who));
    for c in companions::list(&cfg) {
        if companions::more_than_one(&cfg) && c.off {
            continue;
        }
        let dev = device(&c.id);
        let here = desks.contains(&c.id) && (can.contains(&dev) || seen.contains(&dev));
        l.push(One { key: format!("c:{}", c.id), dev, name: companions::name(&c.id, &cfg), place: c.own.place, bot: false, here });
    }
    // (one spelling for each place: the first)
    let places = locations(&l);
    for x in &mut l {
        x.place = places.iter().find(|p| p.eq_ignore_ascii_case(&x.place)).cloned().unwrap_or_default();
    }
    l
}

/// Every location there is, as first spelt.
fn locations(l: &[One]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for x in l.iter().filter(|x| !x.place.is_empty()) {
        if !out.iter().any(|p| p.eq_ignore_ascii_case(&x.place)) {
            out.push(x.place.clone());
        }
    }
    out.sort_by_key(|p| p.to_lowercase());
    out
}

/// The bots and Companions (by their keys) that one pick stands for.
fn under(k: &str, groups: &[Group], l: &[One]) -> Vec<String> {
    let of = |k: &str| -> Vec<String> {
        match k.split_once(':') {
            Some(("loc", p)) => l.iter().filter(|x| x.place.eq_ignore_ascii_case(p)).map(|x| x.key.clone()).collect(),
            Some(("bot" | "c", _)) => l.iter().filter(|x| x.key == k).map(|x| x.key.clone()).collect(),
            _ => vec![],
        }
    };
    match k {
        HOUSE | ALL => l.iter().map(|x| x.key.clone()).collect(),
        _ => match k.strip_prefix("grp:") {
            Some(id) => groups.iter().filter(|g| g.id == id).flat_map(|g| g.members.iter().flat_map(|m| of(m))).collect(),
            None => of(k),
        },
    }
}

fn member_ok(k: &str) -> bool {
    k.len() <= 80 && matches!(k.split_once(':'), Some(("loc" | "bot" | "c", x)) if !x.is_empty())
}
fn pick_ok(k: &str) -> bool {
    k == HOUSE || k == ALL || member_ok(k) || k.strip_prefix("grp:").is_some_and(good_id)
}
/// Kept to what could have been made here (a backup brings these too).
pub(super) fn tidy(m: &mut Mine) {
    m.to.retain(|k| pick_ok(k) && k != HOUSE);
    m.to.truncate(MOST_PICKS);
    m.groups.retain(|g| good_id(&g.id));
    m.groups.truncate(MOST_GROUPS);
    for g in &mut m.groups {
        g.name = clean(&g.name, 24);
        g.members.retain(|k| member_ok(k));
        g.members.truncate(MOST_PICKS);
    }
}

/// Ticking: The Whole House stands alone, and ticking anything else takes its place.
fn ticked(to: &mut Vec<String>, k: &str) -> Result<()> {
    if k == HOUSE {
        to.clear();
    } else if let Some(i) = to.iter().position(|x| x.eq_ignore_ascii_case(k)) {
        to.remove(i);
    } else if to.len() < MOST_PICKS {
        to.push(k.into());
    } else {
        bail!("that\u{2019}s as many as can be picked");
    }
    Ok(())
}
/// A name as it's said: "The House" and "house" are the same.
fn bare(n: &str) -> String {
    let w: Vec<String> = n.split_whitespace().map(norm).filter(|x| !x.is_empty()).collect();
    if w.len() > 1 && w[0] == "the" { w[1..].join(" ") } else { w.join(" ") }
}
/// Is one of this person's groups called that? A room or a location can't be as well.
pub fn not_a_group(name: &str) -> Result<()> {
    let who = me();
    if read(|s| s.mine(&who).groups.iter().any(|g| bare(&g.name) == bare(name))) {
        bail!("you have an Intercom group called {name}: choose another name");
    }
    Ok(())
}
/// A place has a new name: where nothing is left at the old one, the groups and Send To follow.
/// (Not when it joined others at a place that was there already: that's a move, and would bring them in too.)
pub fn place_moved(old: &str, new: &str) {
    let who = me();
    if old.is_empty() || new.is_empty() || old == new {
        return;
    }
    let all = everyone(&who);
    let at = |p: &str| all.iter().filter(|x| x.place.eq_ignore_ascii_case(p)).count();
    if at(old) > 0 || at(new) > 1 {
        return;
    }
    let (from, to) = (format!("loc:{old}"), format!("loc:{new}"));
    let swap = |l: &mut Vec<String>| {
        l.iter_mut().filter(|k| k.eq_ignore_ascii_case(&from)).for_each(|k| *k = to.clone());
        let mut had: Vec<String> = vec![];
        l.retain(|k| {
            let first = !had.iter().any(|x| x.eq_ignore_ascii_case(k));
            had.push(k.clone());
            first
        });
    };
    let r = with(|s| {
        if let Some(m) = s.people.get_mut(&who) {
            swap(&mut m.to);
            m.groups.iter_mut().for_each(|g| swap(&mut g.members));
        }
        Ok(())
    });
    if let Err(e) = r {
        crate::link::warn_seldom("intercom", format_args!("{e:#}"));
    }
}

/// A change to Send To or to the groups, from the app or a Companion.
pub(super) fn change(who: &str, v: &Value) -> Result<()> {
    let (k, id) = (v["k"].as_str().unwrap_or(""), v["id"].as_str().unwrap_or(""));
    // (looked up first: it reads the store itself, which is held while the change is made)
    let all = everyone(who);
    with(|s| {
        let m = s.people.entry(who.into()).or_default();
        match v["op"].as_str().unwrap_or("") {
            "tick" => {
                if !pick_ok(k) {
                    bail!("that can\u{2019}t be picked");
                }
                // (what has gone since can't be seen to take off)
                m.to.retain(|x| label(x, &m.groups, &all).is_some());
                ticked(&mut m.to, k)?;
            }
            "clear" => m.to.clear(),
            "group" => {
                let name = clean(v["name"].as_str().unwrap_or(""), 24);
                let said = bare(&name);
                if said.is_empty() {
                    bail!("give the group a name");
                }
                let taken = ["everyone", "everybody", "house", "whole house", "family", "all my bots"].contains(&said.as_str())
                    || m.groups.iter().any(|g| g.id != id && bare(&g.name) == said)
                    || all.iter().any(|x| bare(&x.name) == said || bare(&x.place) == said);
                if taken {
                    bail!("something else is called {name} already");
                }
                if !m.groups.iter().any(|g| g.id == id && bare(&g.name) == said) {
                    crate::taskgroups::not_one(&name)?;
                }
                let members: Vec<String> = v["members"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| member_ok(x)).take(MOST_PICKS).map(String::from).collect();
                if members.is_empty() {
                    bail!("tick who is in it");
                }
                match m.groups.iter_mut().find(|g| g.id == id) {
                    Some(g) => (g.name, g.members) = (name, members),
                    None => {
                        if m.groups.len() >= MOST_GROUPS {
                            bail!("there\u{2019}s room for {MOST_GROUPS} groups");
                        }
                        m.groups.push(Group { id: new_id(), name, members });
                    }
                }
            }
            "ungroup" => {
                // (nothing picked is the whole house: it mustn't come to that by itself)
                if m.to.len() == 1 && m.to[0].strip_prefix("grp:") == Some(id) {
                    bail!("it\u{2019}s all that\u{2019}s picked under Send To: pick somewhere else first");
                }
                m.groups.retain(|g| g.id != id);
                m.to.retain(|x| x.strip_prefix("grp:") != Some(id));
            }
            _ => bail!("unknown request"),
        }
        Ok(())
    })?;
    poke();
    Ok(())
}

/// "Pebble (Kitchen), Biscuit and Moss (Study)": those in a row from one place share its name.
fn named(l: &[&One]) -> String {
    let mut parts = vec![];
    for (i, x) in l.iter().enumerate() {
        let last = l.get(i + 1).is_none_or(|n| !n.place.eq_ignore_ascii_case(&x.place));
        parts.push(if last && !x.place.is_empty() { format!("{} ({})", x.name, x.place) } else { x.name.clone() });
    }
    and(&parts)
}

/// What's picked, by name.
fn label(k: &str, groups: &[Group], l: &[One]) -> Option<String> {
    match k {
        HOUSE => Some("The Whole House".into()),
        ALL => Some("All My Bots".into()),
        _ => match k.split_once(':')? {
            ("loc", p) => locations(l).into_iter().find(|x| x.eq_ignore_ascii_case(p)),
            ("grp", id) => groups.iter().find(|g| g.id == id).map(|g| g.name.clone()),
            _ => l.iter().find(|x| x.key == k).map(|x| x.name.clone()),
        },
    }
}

/// Those picked: the ones there now, and the ones that will miss it.
fn split(to: &[String], groups: &[Group], l: &[One]) -> (Vec<One>, Vec<One>) {
    let keys: Vec<String> = to.iter().flat_map(|k| under(k, groups, l)).collect();
    let mut got: Vec<One> = l.iter().filter(|x| keys.contains(&x.key)).cloned().collect();
    got.sort_by_key(|x| (x.place.to_lowercase(), !x.bot));
    got.into_iter().partition(|x| x.here)
}

fn count(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}
fn counted(keys: &[String]) -> String {
    let b = keys.iter().filter(|k| k.starts_with("bot:")).count();
    let c = keys.len() - b;
    let l: Vec<String> = [(b, "bot"), (c, "Companion")].iter().filter(|x| x.0 > 0).map(|x| count(x.0, x.1)).collect();
    l.join(", ")
}

/// Send To and the groups, for the app's page and the Companion: each item with whether it's ticked (1), comes with
/// another tick (2) or neither (0).
pub(super) fn choices(who: &str) -> Value {
    let m = read(|s| s.mine(who));
    let l = everyone(who);
    let to: Vec<String> = if m.to.is_empty() { vec![HOUSE.into()] } else { m.to.clone() };
    let covered: Vec<String> = to.iter().flat_map(|k| under(k, &m.groups, &l)).collect();
    // (the whole house leaves out the Companions that messages don't come up on)
    let house: Option<Vec<String>> = to.iter().any(|k| k == HOUSE).then(|| reach(who));
    let left_out = |x: &One| x.here && house.as_ref().is_some_and(|h| !h.contains(&x.dev));
    let wide = to.iter().any(|k| k == HOUSE || k == ALL);
    let state = |k: &str| -> u8 {
        if to.iter().any(|x| x.eq_ignore_ascii_case(k)) {
            return 1;
        }
        let u = under(k, &m.groups, &l);
        // (a bot or a Companion comes with any tick that holds it; a location or group only if one holds all of it)
        let held = !u.is_empty() && u.iter().all(|x| covered.contains(x));
        if k != HOUSE && k != ALL && (wide || held) { 2 } else { 0 }
    };
    let item = |k: String, name: &str, sub: String| json!({"k": k, "name": name, "sub": sub, "state": state(&k)});
    let in_groups = |key: &str| m.groups.iter().find(|g| g.members.iter().any(|x| x == key)).map(|g| g.name.clone());
    let places: Vec<Value> = locations(&l).into_iter().map(|p| {
        let k = format!("loc:{p}");
        let mut sub = counted(&under(&k, &m.groups, &l));
        if let Some(g) = in_groups(&k) {
            sub = format!("{sub}, in {g}");
        }
        item(k, &p, sub)
    }).collect();
    let groups: Vec<Value> = m.groups.iter().map(|g| {
        let k = format!("grp:{}", g.id);
        let names: Vec<String> = g.members.iter().filter_map(|x| label(x, &m.groups, &l)).collect();
        let mut v = item(k.clone(), &g.name, and(&names));
        v["id"] = json!(g.id);
        v["members"] = json!(g.members);
        v["count"] = json!(counted(&{
            let mut u = under(&k, &m.groups, &l);
            u.sort();
            u.dedup();
            u
        }));
        v
    }).collect();
    let ones = |bot: bool| -> Vec<Value> {
        l.iter().filter(|x| x.bot == bot).map(|x| {
            let mut sub = if x.place.is_empty() { String::new() } else { format!("In {}", x.place) };
            if !x.here {
                sub = if sub.is_empty() { "Not connected".into() } else { format!("{sub}. Not connected") };
            }
            let mut v = item(x.key.clone(), &x.name, sub);
            v["place"] = json!(x.place);
            if left_out(x) {
                v["state"] = json!(0);
            }
            v
        }).collect()
    };
    let (mut got, miss) = split(&to, &m.groups, &l);
    got.retain(|x| !left_out(x));
    let paired = to.iter().any(|k| k == HOUSE) && read(|s| s.pairs.iter().any(|p| p.me == who && p.ready()));
    let mut who_gets = named(&got.iter().collect::<Vec<_>>());
    if paired {
        who_gets = if who_gets.is_empty() { "The people you have paired with".into() } else { format!("{who_gets}, and the people you have paired with") };
    }
    let missed = match &miss[..] {
        [] => String::new(),
        [_] => format!("{} isn\u{2019}t connected, so it will miss this.", named(&miss.iter().collect::<Vec<_>>())),
        _ => format!("{} aren\u{2019}t connected, so they will miss this.", named(&miss.iter().collect::<Vec<_>>())),
    };
    json!({
        "chips": to.iter().filter_map(|k| label(k, &m.groups, &l).map(|n| json!([k, n]))).collect::<Vec<_>>(),
        "top": [item(HOUSE.into(), "The Whole House", "Your bots, and people you have paired with".into()),
                item(ALL.into(), "All My Bots", format!("{}, and the Companions on this PC", count(l.iter().filter(|x| x.bot).count(), "bot")))],
        "places": places,
        "groups": groups,
        "bots": ones(true),
        "companions": ones(false),
        "who": who_gets,
        "missed": missed,
    })
}

/// Locations and groups by name, as they're said, with each device that's in them.
pub(super) fn called(who: &str) -> Vec<(String, String)> {
    let m = read(|s| s.mine(who));
    let l = everyone(who);
    let devs = |k: String| -> Vec<String> {
        let u = under(&k, &m.groups, &l);
        l.iter().filter(|x| u.contains(&x.key)).map(|x| x.dev.clone()).collect()
    };
    let mut out = vec![];
    for p in locations(&l) {
        out.extend(devs(format!("loc:{p}")).into_iter().map(|d| (p.clone(), d)));
    }
    for g in &m.groups {
        // (its name is known even if there's nothing in it)
        let mut l = devs(format!("grp:{}", g.id));
        if l.is_empty() {
            l.push(String::new());
        }
        out.extend(l.into_iter().map(|d| (g.name.clone(), d)));
    }
    out
}

/// What was announced from a Companion or the page a little while ago, for its box. Not saved.
static LATELY: Mutex<Vec<(String, String, String)>> = Mutex::new(Vec::new());
pub(super) fn said_lately(who: &str) -> Value {
    let l = LATELY.lock().unwrap();
    json!(l.iter().enumerate().filter(|(_, x)| x.0 == who).map(|(i, x)| json!({"id": format!("a{i}"), "me": true, "k": "message", "text": x.1, "len": "", "wave": [], "play": false, "at": x.2})).collect::<Vec<_>>())
}

/// Announce to what's picked under Send To.
pub(super) async fn announce(who: &str, text: &str, to: Option<Vec<String>>) -> Result<String> {
    let mut m = read(|s| s.mine(who));
    m.to = to.unwrap_or(m.to);
    let l = everyone(who);
    let house = m.to.is_empty() || m.to.iter().any(|k| k == HOUSE);
    let chips: Vec<String> = if house { vec!["The Whole House".into()] } else { m.to.iter().filter_map(|k| label(k, &m.groups, &l)).collect() };
    let mut missed = vec![];
    let done = if house {
        super::announce(who, text, None).await?
    } else {
        let (got, miss) = split(&m.to, &m.groups, &l);
        let mut on: Vec<String> = got.iter().map(|x| x.dev.clone()).collect();
        on.sort();
        on.dedup();
        // (empty would mean everywhere)
        if on.is_empty() {
            bail!("Nothing picked under Send To is connected");
        }
        missed = miss.iter().map(|x| x.name.clone()).collect();
        super::announce(who, text, Some(&Room { name: and(&chips), on })).await?;
        format!("Announced to {}", and(&chips))
    };
    {
        let mut to = chips.join(", ");
        if !missed.is_empty() {
            to = format!("{to} \u{b7} {} missed it", and(&missed));
        }
        let mut kept = LATELY.lock().unwrap();
        kept.push((who.into(), clean(text, MOST_ANNOUNCED), format!("{} \u{b7} {to}", clock(now()))));
        let extra = kept.len().saturating_sub(8);
        kept.drain(..extra);
    }
    Ok(if missed.is_empty() { done } else { format!("{done}. {} missed it", and(&missed)) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(key: &str, name: &str, place: &str, here: bool) -> One {
        One { key: key.into(), dev: key.into(), name: name.into(), place: place.into(), bot: key.starts_with("bot"), here }
    }
    fn house() -> Vec<One> {
        vec![one("bot:p", "Pebble", "Kitchen", true), one("bot:d", "Dot", "Hall", false), one("bot:b", "Biscuit", "Study", true), one("c:desk", "Juniper", "study", true)]
    }

    #[test]
    fn who_is_picked() {
        let groups = [Group { id: "g".into(), name: "Downstairs".into(), members: vec!["loc:Kitchen".into(), "loc:Hall".into()] }];
        let l = house();
        let names = |to: &[&str]| {
            let (got, miss) = split(&to.iter().map(|s| s.to_string()).collect::<Vec<_>>(), &groups, &l);
            (named(&got.iter().collect::<Vec<_>>()), miss.iter().map(|x| x.name.clone()).collect::<Vec<_>>())
        };
        assert_eq!(names(&["grp:g"]), ("Pebble (Kitchen)".into(), vec!["Dot".to_string()]));
        // one of each, however often it's picked
        assert_eq!(names(&["loc:Study", "bot:b", "c:desk"]).0, "Biscuit and Juniper (study)");
        assert_eq!(locations(&l), ["Hall", "Kitchen", "Study"]);
        assert_eq!(names(&["loc:Attic", "bot:gone"]), (String::new(), vec![]));
    }

    #[test]
    fn ticking() {
        let mut to = vec![];
        for k in ["loc:Study", "grp:g"] {
            ticked(&mut to, k).unwrap();
        }
        assert_eq!(to, ["loc:Study", "grp:g"]);
        ticked(&mut to, "loc:study").unwrap();
        assert_eq!(to, ["grp:g"]);
        ticked(&mut to, HOUSE).unwrap();
        assert_eq!((bare("The House"), bare("Mum & Dad")), ("house".into(), "mum and dad".into()));
        assert!(to.is_empty());
        assert!(!pick_ok("x:1") && !pick_ok("loc:") && pick_ok("all") && pick_ok("c:desk2"));
    }
}
