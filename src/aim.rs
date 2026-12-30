//! A spoken command for one bot, by its room or nickname: "set a timer in the kitchen", "turn Pebble down",
//! "restart the bedroom bot". Said on any bot or the Companion, and only with several bots. Only what a bot itself does
//! can be aimed: "turn off the lights in the kitchen" stays with Home Assistant.

use std::collections::HashMap;
use std::sync::Mutex;

use anyhow::{Result, bail};
use serde_json::{Value, json};

use crate::voicecmd::{self, Cmd};
use crate::Claude;
use crate::{ai, app, bots, day, party};

#[derive(Debug, PartialEq)]
pub enum What {
    Timer(u64, String),
    StopTimer,
    VolumeStep(i32),
    VolumeSet(i32),
    Mute,
    Unmute,
    Celebrate,
    Remind(String, Option<i64>),
    NewChat,
    UseAi(&'static str),
    Page(String),
    Find,
    Restart,
    Off,
    /// "tell the kitchen dinner's ready": a message to show and say there
    Announce(String),
}

impl What {
    /// Volume, which may be done without a spoken reply.
    pub fn is_control(&self) -> bool {
        matches!(self, What::VolumeStep(_) | What::VolumeSet(_) | What::Mute | What::Unmute)
    }
}

/// A bot as it can be spoken of: (id, room, nickname).
pub type Called = (String, String, String);

fn split(t: &str) -> Vec<String> {
    t.to_lowercase().replace('\'', "").split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// Where one bot is spoken of: the words to take out, and which bot.
struct Mention {
    from: usize,
    to: usize,
    id: String,
    /// "the kitchen bot" or its nickname, not just somewhere called "kitchen"
    bot: bool,
    /// "in the kitchen", "on Pebble", "tell Pebble to": where, not what
    placed: bool,
    /// "for the kitchen": only a timer goes by that
    only_for: bool,
}

fn mention(w: &[String], all: &[Called]) -> Option<Mention> {
    let mut found: Vec<Mention> = vec![];
    for (id, room, name) in all {
        for (called, nickname) in [(split(name), true), (split(room), false)] {
            let n = called.len();
            if n == 0 || w.len() < n {
                continue;
            }
            for at in 0..=w.len() - n {
                // ("the kitchens volume": the apostrophe is gone by now)
                let same = (0..n).all(|i| w[at + i] == called[i] || i == n - 1 && w[at + i].strip_suffix('s') == Some(called[i].as_str()));
                if !same {
                    continue;
                }
                let (mut from, mut to) = (at, at + n);
                let mut bot = nickname;
                if w.get(to).is_some_and(|x| ["bot", "bots"].contains(&x.as_str())) {
                    (to, bot) = (to + 1, true);
                }
                if from > 0 && ["the", "my"].contains(&w[from - 1].as_str()) {
                    from -= 1;
                }
                let before = if from > 0 { w[from - 1].as_str() } else { "" };
                let placed = ["in", "on", "at"].contains(&before);
                let told = ["tell", "ask"].contains(&before);
                let whose = w.get(to).is_some_and(|x| ["timer", "volume", "speaker"].contains(&x.as_str()));
                let only_for = before == "for" && !bot;
                if !(bot || placed || told || whose || only_for) {
                    continue;
                }
                if placed || told || before == "for" {
                    from -= 1;
                }
                if told && w.get(to).is_some_and(|x| x == "to") {
                    to += 1;
                }
                found.push(Mention { from, to, id: id.clone(), bot, placed: placed || told, only_for });
            }
        }
    }
    // the longest wins ("Big Kitchen" over "Kitchen"); two different bots is more than this can do
    found.sort_by_key(|m| (m.from, std::cmp::Reverse(m.to)));
    let mut found = found.into_iter();
    let mut first = found.next()?;
    for m in found {
        if m.id != first.id {
            return None;
        }
        first.bot |= m.bot && m.from < first.to;
        first.placed |= m.placed && m.from < first.to;
    }
    Some(first)
}

/// What's said for one of `all`, and which; None: it isn't, so it's taken as it always was.
pub fn parse(heard: &str, all: &[Called]) -> Option<(String, What)> {
    command(heard, all).or_else(|| announce(heard, all))
}

/// Words that only make a request polite.
const POLITE: [&str; 8] = ["please", "can", "could", "would", "you", "hey", "ok", "okay"];

/// "tell <bot> <message>", when it isn't a command for that bot.
fn announce(heard: &str, all: &[Called]) -> Option<(String, What)> {
    let w = split(heard);
    let tell = w.iter().position(|x| !POLITE.contains(&x.as_str()))?;
    if w[tell] != "tell" {
        return None;
    }
    let mut at = tell + 1;
    if w.get(at).is_some_and(|x| x == "the" || x == "my") {
        at += 1;
    }
    // the bot named at `at`: the longest name that fits, and only if it means one bot
    let named = |at: usize| {
        let fits: Vec<(usize, &String)> = all
            .iter()
            .flat_map(|(id, room, name)| [(split(name), id), (split(room), id)])
            .filter(|(c, _)| !c.is_empty() && w.get(at..at + c.len()) == Some(c.as_slice()))
            .map(|(c, id)| (c.len(), id))
            .collect();
        let n = fits.iter().map(|f| f.0).max()?;
        let mut ids = fits.iter().filter(|f| f.0 == n).map(|f| f.1);
        let id = ids.next()?;
        ids.all(|x| x == id).then(|| (at + n, id.clone()))
    };
    let (mut to, id) = named(at)?;
    if w.get(to).is_some_and(|x| x == "bot") {
        to += 1;
    }
    // ("tell the kitchen and Nook …" is more than this can do)
    if w.get(to).is_some_and(|x| x == "and") && [to + 1, to + 2].iter().any(|&i| named(i).is_some()) {
        return None;
    }
    let lead = w.get(to).map(String::as_str)?;
    let order = lead == "to";
    if order || lead == "that" {
        to += 1;
    }
    // ("tell Pebble a joke" asks for one)
    let rest = w.get(to..)?.join(" ");
    if ["me", "us", "about", "a joke", "a story"].iter().any(|q| rest == *q || rest.starts_with(&format!("{q} "))) {
        return None;
    }
    let mut n = 0;
    let mut said: Vec<&str> = heard.split_whitespace().skip_while(|s| {
        let before = n < to;
        n += split(s).len();
        before
    }).collect();
    if said.last().is_some_and(|s| split(s) == ["please"]) {
        said.pop();
    }
    let text = said.join(" ");
    let text = text.trim_matches(|c: char| c.is_whitespace() || ",:;-".contains(c));
    // ("tell the kitchen to open Spotify" is a command that can't be sent there, not a message)
    if split(text).is_empty() || order && voicecmd::parse(text).is_some() {
        return None;
    }
    let mut c = text.chars();
    let text: String = c.next()?.to_uppercase().chain(c).collect();
    Some((id, What::Announce(text)))
}

fn command(heard: &str, all: &[Called]) -> Option<(String, What)> {
    let w = split(heard);
    let m = mention(&w, all)?;
    let left: Vec<&str> = w[..m.from].iter().chain(&w[m.to..]).map(String::as_str).filter(|x| !POLITE.contains(x)).collect();
    let r = left.join(" ");
    let what = match r.as_str() {
        "restart" | "reboot" if m.bot => What::Restart,
        "turn off" | "switch off" | "power off" | "power down" | "shut down" | "shutdown" if m.bot => What::Off,
        "find" | "wheres" | "where is" | "locate" => What::Find,
        "turn up" | "turn it up" => What::VolumeStep(10),
        "turn down" | "turn it down" => What::VolumeStep(-10),
        "unmute" | "unmute it" | "unmute the sound" => What::Unmute,
        _ => {
            // "show the stats page on the kitchen bot"
            let page = ["show me ", "show ", "open ", "go to ", "switch to "].iter().find_map(|v| r.strip_prefix(v)).and_then(|p| p.strip_suffix(" page"));
            if let Some(p) = page {
                What::Page(p.trim_start_matches("the ").into())
            } else {
                // (as it was said, less the bot: a reminder's text and a time keep their marks)
                match voicecmd::parse(&without(heard, &w, &m))? {
                    Cmd::Timer(s, l) => What::Timer(s, l),
                    Cmd::StopTimer => What::StopTimer,
                    Cmd::VolumeStep(s) => What::VolumeStep(s),
                    Cmd::VolumeSet(p) => What::VolumeSet(p),
                    Cmd::Mute => What::Mute,
                    Cmd::Celebrate => What::Celebrate,
                    // "remind me to clean the oven in the kitchen" is about the oven, not the bot
                    // (and "remind me to feed Pebble" about Pebble)
                    Cmd::Remind(t, at) if m.bot && m.placed || !w[..m.from].iter().any(|x| ["to", "about", "that"].contains(&x.as_str())) => What::Remind(t, at),
                    Cmd::NewChat => What::NewChat,
                    Cmd::UseAi(p) => What::UseAi(p),
                    _ => return None,
                }
            }
        }
    };
    (!m.only_for || matches!(what, What::Timer(..))).then_some((m.id, what))
}

/// The sentence without the words about the bot.
fn without(heard: &str, w: &[String], m: &Mention) -> String {
    // (the same words, but as they were written: "5:30", "a.m.", "twenty-five")
    let said: Vec<&str> = heard.split_whitespace().collect();
    let mut at = 0;
    let mut out = vec![];
    for s in said {
        let n = split(s).len();
        if at + n <= m.from || at >= m.to {
            out.push(s);
        }
        at += n;
    }
    debug_assert_eq!(at, w.len());
    out.join(" ")
}

/// The bots as they can be spoken of; none with only the one.
fn called() -> Vec<Called> {
    if !bots::several() {
        return vec![];
    }
    let cfg = app::hub().cfg();
    let l = bots::all();
    l.iter().map(|b| (b.id.clone(), bots::spoken_room(b, &l), bots::name_of(&b.id, &cfg))).collect()
}

pub fn heard(text: &str) -> Option<(String, What)> {
    parse(text, &called())
}

/// May this be done before the sentence is over? Only what's undone as easily. And with several bots, a command said
/// "in the …" that names none of them may be a room misheard, so the better ear gets to hear it.
pub fn certain(text: &str) -> bool {
    if crate::intercom::heard(text).is_some() {
        return false; // (there may be more to the message)
    }
    if bots::several() {
        if let Some((_, what)) = heard(text) {
            return matches!(what, What::StopTimer | What::VolumeStep(_) | What::VolumeSet(_) | What::Mute | What::Unmute);
        }
        let w = split(text);
        if w.windows(2).any(|p| ["in", "on"].contains(&p[0].as_str()) && ["the", "my"].contains(&p[1].as_str())) {
            return false;
        }
    }
    voicecmd::parse(text).is_some_and(|c| crate::early::certain(&c))
}

/// How loud each was before it was turned right down.
static MUTED: Mutex<Option<HashMap<String, i64>>> = Mutex::new(None);

/// Do it, on behalf of the bot (or Companion) it was asked on. Returns what to show and say.
pub async fn run(id: &str, what: What, claude: &Claude) -> Result<String> {
    let Some(b) = bots::live(id) else { bail!("that bot isn't here any more") };
    match &what {
        What::Timer(..) | What::StopTimer | What::Celebrate | What::Find | What::Announce(_) => {}
        What::Remind(t, at) => bots::check_cmd(&Cmd::Remind(t.clone(), *at))?,
        _ => bots::check_pc()?,
    }
    let room = &b.room;
    let on = format!("the {room} bot");
    let gone = || format!("The {room} bot isn't connected");
    // (a reminder is kept till the bot's back)
    if !matches!(what, What::Remind(..)) && !app::hub().here(id) {
        return Ok(gone());
    }
    let send = |v: Value| if app::hub().send_to(id, v) { Ok(()) } else { Err(anyhow::anyhow!(gone())) };
    let volume = |pct: i64| {
        send(json!({"t": "set", "volume": pct}))?;
        anyhow::Ok(format!("The {room} bot's volume is {pct}%"))
    };
    let now = || app::hub().board(id).and_then(|l| l["settings"]["volume"].as_i64()).unwrap_or(50);
    Ok(match what {
        What::Announce(text) => {
            // (what waits for a meeting's end is only handed to bots that may show private things)
            if b.private && crate::meeting::hold(std::slice::from_ref(&b.id), &format!("Message: {text}")) {
                return Ok(format!("Busy just now: {on} gets it afterwards"));
            }
            if !b.private && crate::meeting::hushed() && (crate::focus::quiet() || app::hub().cfg().meeting.hold) {
                return Ok(format!("Busy just now, so {on} wasn't told. Say it again afterwards."));
            }
            send(json!({"t": "toast", "msg": true, "text": text}))?;
            // (nothing is heard in a meeting, or while you're recording)
            if !crate::meeting::hushed() && !crate::studio::on() && !app::hub().say_there(id, &text) {
                send(json!({"t": "beep", "kind": "done"}))?;
            }
            format!("Told {on}")
        }
        What::Remind(text, at) => format!("{} on {on}", day::remind(&text, at, vec![b.id.clone()])),
        What::Timer(secs, label) => {
            app::hub().send_for(&bots::ringing(&[b.id.clone()]), json!({"t": "timer", "secs": secs, "label": label, "replace": true}));
            let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
            let t: Vec<String> = [(h, "hour"), (m, "minute"), (s, "second")].iter().filter(|x| x.0 > 0).map(|x| format!("{} {}{}", x.0, x.1, if x.0 == 1 { "" } else { "s" })).collect();
            format!("Timer set for {} on {on}", t.join(" and "))
        }
        What::StopTimer => {
            app::hub().send_for(&bots::ringing(&[b.id.clone()]), json!({"t": "timer", "secs": 0, "stop": true}));
            format!("Timer stopped on {on}")
        }
        What::VolumeStep(step) => volume((now() + step as i64).clamp(0, 100))?,
        What::VolumeSet(pct) => volume(pct as i64)?,
        What::Mute => {
            let was = now();
            if was > 0 {
                MUTED.lock().unwrap().get_or_insert_default().insert(b.id.clone(), was);
            }
            // (the bot's lowest setting is very quiet, not silent)
            send(json!({"t": "set", "volume": 0}))?;
            format!("Turned {on} right down")
        }
        What::Unmute => {
            let was = MUTED.lock().unwrap().as_mut().and_then(|m| m.remove(id));
            volume(was.unwrap_or(50))?
        }
        What::Celebrate => {
            send(party::message("cheer"))?;
            format!("Celebrating on {on}")
        }
        What::NewChat => {
            bots::asked_on(id, claude.reset()).await;
            format!("New chat on {on}")
        }
        What::UseAi(p) => {
            bots::use_ai(id, p)?;
            format!("The {room} bot now uses {}", ai::display_name(p))
        }
        What::Page(name) => {
            let cfg = bots::cfg_for(id, app::hub().cfg());
            let best = cfg.pages.iter().filter(|p| p.in_full()).map(|p| (voicecmd::name_match(&name, &p.title), &p.title)).filter(|x| x.0 >= 60).max_by_key(|x| x.0);
            let Some((_, title)) = best else { bail!("there's no {name} page") };
            if !bots::asked_on(id, async { app::hub().show_titled(title) }).await {
                bail!(gone());
            }
            format!("Showing {title} on {on}")
        }
        What::Find => {
            bots::act(&json!({"op": "find", "id": id})).await?;
            format!("The {room} bot is calling out")
        }
        What::Restart | What::Off => {
            let off = what == What::Off;
            bots::act(&json!({"op": if off { "off" } else { "restart" }, "id": id})).await?;
            format!("{} {on}", if off { "Switching off" } else { "Restarting" })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn all() -> Vec<Called> {
        [("main", "Desk", "Budai"), ("k", "Kitchen", "Pebble"), ("b", "Living Room", "Nook")].map(|(i, r, n)| (i.into(), r.into(), n.into())).to_vec()
    }
    fn p(t: &str) -> Option<(String, What)> {
        parse(t, &all())
    }
    #[test]
    fn by_room_or_name() {
        let k = |w| Some(("k".to_string(), w));
        assert_eq!(p("Set a 10 minute timer in the kitchen."), k(What::Timer(600, String::new())));
        assert_eq!(p("set a kitchen timer for 5 minutes"), k(What::Timer(300, String::new())));
        assert_eq!(p("set a timer for the kitchen for 5 minutes"), k(What::Timer(300, String::new())));
        assert_eq!(p("Tell Pebble to set a timer for one minute"), k(What::Timer(60, String::new())));
        assert_eq!(p("stop the kitchen timer"), k(What::StopTimer));
        assert_eq!(p("turn the kitchen bot down"), k(What::VolumeStep(-10)));
        assert_eq!(p("Turn Pebble's volume up."), k(What::VolumeStep(10)));
        assert_eq!(p("volume to 30 on the kitchen bot"), k(What::VolumeSet(30)));
        assert_eq!(p("mute Pebble"), k(What::Mute));
        assert_eq!(p("unmute the kitchen bot"), k(What::Unmute));
        assert_eq!(p("can you restart the kitchen bot please"), k(What::Restart));
        assert_eq!(p("switch off Pebble"), k(What::Off));
        assert_eq!(p("where's the kitchen bot?"), k(What::Find));
        assert_eq!(p("celebrate in the living room"), Some(("b".into(), What::Celebrate)));
        assert_eq!(p("show the stats page on Nook"), Some(("b".into(), What::Page("stats".into()))));
        assert_eq!(p("use Claude on the kitchen bot"), k(What::UseAi("claude")));
        assert!(matches!(p("remind me to check the oven on Pebble"), Some((_, What::Remind(t, None))) if t == "Check the oven"));
        assert!(matches!(p("remind me in the kitchen to check the oven"), Some((_, What::Remind(t, None))) if t == "Check the oven"));
    }
    #[test]
    fn announcements() {
        let k = |t: &str| Some(("k".to_string(), What::Announce(t.into())));
        assert_eq!(p("Tell the kitchen dinner's ready."), k("Dinner's ready."));
        assert_eq!(p("can you tell Pebble that the taxi is here please"), k("The taxi is here"));
        assert_eq!(p("Tell the kitchen bot, I'm on my way"), k("I'm on my way"));
        assert_eq!(p("tell the kitchen to come downstairs"), k("Come downstairs"));
        assert_eq!(p("tell the kitchen I've done the washing"), k("I've done the washing"));
        assert_eq!(p("tell the kitchen the post is in the living room"), k("The post is in the living room"));
        assert_eq!(p("tell the living room tea's up"), Some(("b".into(), What::Announce("Tea's up".into()))));
        for t in ["tell Pebble a joke", "tell the kitchen about your day", "tell me about the kitchen", "tell the kitchen", "tell the kitchen and Nook dinner's ready", "tell the kitchen to open Spotify", "tell Sam dinner's ready", "ask Pebble what the weather is"] {
            assert_eq!(p(t), None, "{t}");
        }
    }
    #[test]
    fn what_stays_as_it_was() {
        for t in [
            "turn off the lights in the kitchen",
            "turn off the kitchen light",
            "turn off the kitchen",
            "restart the kitchen",
            "remind me to clean the oven in the kitchen",
            "remind me to buy paint for the kitchen",
            "remind me to feed Pebble",
            "remind me to clean the kitchen bot",
            "open Spotify in the kitchen",
            "set a timer called kitchen for 5 minutes",
            "what's the weather in the kitchen",
            "turn the volume down",
            "set timers in the kitchen and on Nook for 5 minutes",
        ] {
            assert_eq!(p(t), None, "{t}");
        }
        assert_eq!(parse("set a timer in the kitchen", &[]), None, "only one bot");
    }
}
