//! What the bridge's messages do: each one updates the shared state that the screen draws from.
//! Used by the bot, and compiled as it is into the desktop DeskBudai (desktop/), so both
//! understand the same messages in the same way.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::sync::atomic::Ordering;

use crate::json::Json;
use crate::net::{CMDS, Cmd, OTA, OtaMsg, WANT_STATS, change, mmss, ms, with};
use crate::model::*;

fn parse_page(p: &Json) -> Page {
    Page { title: p.str("title").unwrap_or("").to_string(), buttons: parse_buttons(p, 0) }
}
fn parse_pages(v: &Json) -> Vec<Page> {
    v.arr("pages").iter().map(parse_page).collect()
}

/// A list of buttons; folders carry their own (3 deep at most).
fn parse_buttons(v: &Json, depth: usize) -> Vec<Button> {
    v.arr("buttons")
        .iter()
        .take(6)
        .map(|b| {
            let is_folder = b.bool("folder").unwrap_or(false) && depth < 4;
            Button {
                id: b.str("id").unwrap_or("").to_string(),
                label: b.str("label").unwrap_or("").to_string(),
                icon: b.str("icon").unwrap_or("").to_string(),
                confirm: b.bool("confirm").unwrap_or(false),
                is_folder,
                folder: if is_folder { parse_buttons(b, depth + 1) } else { Vec::new() },
                keys: b.str("keys").unwrap_or("").chars().take(15).collect(),
            }
        })
        .collect()
}

/// {"order": ["stats", "p0", ...], "start": "face"}
fn parse_layout(l: &Json) -> (Vec<String>, String) {
    (l.arr("order").iter().filter_map(|x| x.as_str()).map(|x| x.to_string()).collect(), l.str("start").unwrap_or("face").to_string())
}
fn set_layout(s: &mut Shared, l: &Json) {
    (s.layout, s.start) = parse_layout(l);
    s.layout_n = s.layout_n.wrapping_add(1);
}

/// Whether Keyboard Mode is allowed, if this says, and the page order it has.
fn set_away(s: &mut Shared, v: &Json) {
    if let Some(on) = v.bool("away") {
        s.away = if on { Away::Allowed } else { Away::Off };
        s.kept = v.get("kept").map(parse_layout).filter(|k| !k.0.is_empty());
    }
}

/// The pages and their order, as text for the bot to keep for Keyboard Mode. At most `room` bytes: pages at the end are
/// left out if they don't fit.
#[allow(dead_code)]
pub fn keep(s: &Shared, room: usize) -> String {
    fn buttons(out: &mut String, list: &[Button]) {
        out.push('[');
        for (i, b) in list.iter().enumerate() {
            out.push_str(if i > 0 { ",{\"id\":" } else { "{\"id\":" });
            for (k, v) in [("", &b.id), (",\"label\":", &b.label), (",\"icon\":", &b.icon), (",\"keys\":", &b.keys)] {
                out.push_str(k);
                crate::json::push_str_lit(out, v);
            }
            out.push_str(if b.confirm { ",\"confirm\":true" } else { "" });
            if b.is_folder {
                out.push_str(",\"folder\":true,\"buttons\":");
                buttons(out, &b.folder);
            }
            out.push('}');
        }
        out.push(']');
    }
    let (order, start) = s.kept.as_ref().map_or((&s.layout, &s.start), |k| (&k.0, &k.1));
    let mut end = String::from("],\"start\":");
    crate::json::push_str_lit(&mut end, start);
    end.push_str(",\"order\":[");
    for (i, o) in order.iter().enumerate() {
        end.push_str(if i > 0 { "," } else { "" });
        crate::json::push_str_lit(&mut end, o);
    }
    end.push_str("]}");
    let mut out = String::from("{\"pages\":[");
    for (i, p) in s.pages.iter().enumerate() {
        let was = out.len();
        out.push_str(if i > 0 { ",{\"title\":" } else { "{\"title\":" });
        crate::json::push_str_lit(&mut out, &p.title);
        out.push_str(",\"buttons\":");
        // (a page that isn't in it keeps its place, as they go by number, but takes no room)
        let there = s.kept.is_none() || order.iter().any(|o| o.strip_prefix('p').and_then(|n| n.parse().ok()) == Some(i));
        buttons(&mut out, if there { &p.buttons } else { &[] });
        out.push('}');
        if out.len() + end.len() > room {
            out.truncate(was);
            break;
        }
    }
    out.push_str(&end);
    out
}
/// Start in Keyboard Mode with what was kept. False if it can't be read.
#[allow(dead_code)]
pub fn start_away(s: &mut Shared, text: &str) -> bool {
    let Some(v) = crate::json::parse(text) else { return false };
    s.pages = parse_pages(&v);
    set_layout(s, &v);
    s.away = Away::On;
    s.ver = s.ver.wrapping_add(1);
    true
}

/// What it does by itself with nothing going on, if this says.
fn set_idle(s: &mut Shared, v: &Json) {
    if let Some(i) = v.get("idle") {
        let n = |k: &str, least: f64, most: f64, usual: u32| i.num(k).map_or(usual, |x| x.clamp(least, most) as u32);
        let d = Idle::default();
        s.idle = Idle { every: n("every", 5.0, 900.0, d.every), many: n("many", 1.0, 5.0, d.many as u32) as u8, off: n("off", 0.0, u32::MAX as f64, d.off), play_every: n("play_every", 1.0, 120.0, d.play_every), pace: n("pace", 50.0, 200.0, d.pace) };
    }
}

/// The update animation it's to have, and whether it's heard, if this says.
fn set_upgrade(s: &mut Shared, v: &Json) {
    if let Some(n) = v.num("upgrade") {
        s.upgrade = n.clamp(1.0, 3.0) as u8;
    }
    s.upgrade_sound = v.bool("upgrade_sound").unwrap_or(s.upgrade_sound);
}

/// Ask All AIs: who was asked, each answer as it comes in, and when it's time to show them.
/// How something sent or coming in looks: numbers, as `Film::read` takes them.
fn film(v: &Json) -> Vec<i32> {
    v.arr("film").iter().take(8).filter_map(|x| if let Json::Num(n) = x { Some(n.clamp(0.0, 255.0) as i32) } else { None }).collect()
}
fn round(v: &Json) {
    // the bot has less room, and shows ten lines at a time
    const MOST: usize = if cfg!(target_arch = "xtensa") { 1200 } else { 20_000 };
    let words = |k: &str| {
        let t = v.str(k).unwrap_or("");
        let mut o: String = t.chars().take(MOST).collect();
        if o.len() < t.len() {
            o.push_str("...");
        }
        o
    };
    let (id, ms) = (v.int("n").unwrap_or(0) as u32, v.int("ms").unwrap_or(0).max(0) as u32);
    let kind = v.str("k").unwrap_or("");
    change(|s| {
        if kind == "start" {
            let each = v
                .arr("ais")
                .iter()
                .take(6)
                .filter_map(|a| match a {
                    Json::Arr(a) => Some(Said { ai: a.first()?.as_str()?.chars().take(12).collect(), name: a.get(1)?.as_str()?.chars().take(16).collect(), ..Default::default() }),
                    _ => None,
                })
                .collect();
            s.all = Some(Round { id, ask: words("ask"), each, cmp: v.bool("cmp") == Some(true), ..Default::default() });
            s.all_n = s.all_n.wrapping_add(1);
            return;
        }
        let Some(r) = s.all.as_mut().filter(|r| r.id == id) else { return };
        match kind {
            "got" => {
                if let Some(a) = r.each.get_mut(v.int("i").unwrap_or(-1).max(-1) as usize) {
                    (a.text, a.bad, a.ms) = (Some(words("text")), v.bool("bad") == Some(true), ms);
                }
            }
            "cmp" => r.comparing = true,
            "agreed" => (r.agreed, r.comparing) = (Some((words("text"), words("differ"), ms)), false),
            "show" | "done" => r.comparing = false,
            _ => return,
        }
        s.all_n = s.all_n.wrapping_add(1);
        // it comes up as an answer does, once; what comes in after that joins it
        let new = kind == "show" && r.shown.is_none();
        if new {
            s.msg_n = s.msg_n.wrapping_add(1);
            r.shown = Some(s.msg_n);
        }
        if r.shown == Some(s.msg_n) && (new || matches!(s.msg, Some((MsgKind::Reply, _)))) {
            // (the bot shows them one by one, so it needs no copy of them all)
            let text = if cfg!(target_arch = "xtensa") { String::new() } else { alloc::format!("\u{201c}{}\u{201d}\n\n{}", r.ask, r.text()) };
            s.msg = Some((MsgKind::Reply, text));
            if !new {
                s.more_n = s.more_n.wrapping_add(1);
            }
        }
    });
}

pub fn handle(v: &Json) {
    use core::sync::atomic::Ordering::Relaxed;
    match v.str("t").unwrap_or("") {
        "presence" => {
            // the PC has been left alone (or someone is back): the screen sleeps and wakes with it
            let away = v.bool("away").unwrap_or(false);
            change(|s| {
                if s.pc_away != away {
                    s.pc_away = away;
                    s.pc_away_n = s.pc_away_n.wrapping_add(1);
                }
            });
        }
        "usage" => {
            let at = ms();
            let pct = |k: &str| v.num(k).map(|p| p.clamp(0.0, 100.0) as u8);
            let secs = |k: &str| v.num(k).map(|x| x.clamp(0.0, 4e9) as u32).unwrap_or(0);
            let u = Usage { h5: pct("h5"), wk: pct("wk"), h5_reset: secs("h5_reset"), wk_reset: secs("wk_reset"), at };
            let short = |k: &str, n: usize| v.str(k).unwrap_or("").chars().take(n).collect::<String>();
            let info = UsageInfo {
                plat: short("plat", 16),
                model: short("model", 40),
                effort: short("effort", 12),
                api: v.str("via") == Some("api"),
                plan: short("plan", 16),
                h5_at: short("h5_at", 24),
                wk_at: short("wk_at", 24),
                tok_h5: v.num("tok_h5").map(|x| x.max(0.0) as u64).unwrap_or(0),
                tok_wk: v.num("tok_wk").map(|x| x.max(0.0) as u64).unwrap_or(0),
                known: v.str("plat").is_some(),
            };
            change(|s| {
                s.usage = if u.h5.is_none() && u.wk.is_none() { None } else { Some(u) };
                s.usage_info = info;
            });
        }
        "nothing" => {
            // a follow-up turned out to be just noise: stop waiting for an answer
            change(|s| {
                s.nothing_n = s.nothing_n.wrapping_add(1);
                // (stopped while several AIs were at it: they won't answer now)
                s.all = s.all.take().filter(|r| r.shown.is_some());
            });
        }
        "wake" => {
            // the bridge heard "Hey Desk bot": listen for the question, or (listen: false) it was
            // asked in the same breath and the answer is on its way
            let listen = v.bool("listen").unwrap_or(true);
            change(|s| {
                s.wake_n = s.wake_n.wrapping_add(1);
                s.wake_listen = listen;
                s.wake_now = v.bool("now").unwrap_or(false);
            });
        }
        "stop_listening" => change(|s| s.stop_n = s.stop_n.wrapping_add(1)),
        "route" => {
            // where the listening sounds and the other cues are heard (0 bot, 1 PC, 2 both)
            let r = |k: &str| v.int(k).map(|n| (n as u8).min(2)).unwrap_or(0);
            crate::audio::ROUTE_LISTEN.store(r("listen"), Relaxed);
            crate::audio::ROUTE_ALERT.store(r("alert"), Relaxed);
        }
        "say" => {
            // the bridge is about to send (or has finished sending) a spoken answer
            let on = v.bool("on").unwrap_or(false);
            if on {
                crate::audio::SPEECH_DROP.store(false, Relaxed);
                crate::audio::SPEECH_QUIET.store(v.bool("quiet").unwrap_or(false), Relaxed);
            }
            crate::audio::SAY_OPEN.store(on, Relaxed);
        }
        "hello_ok" => {
            let pages = parse_pages(v);
            let wake = v.bool("wake").unwrap_or(false);
            change(|s| {
                s.pages = pages;
                s.link = Link::Online;
                s.all = None;
                s.wake_enabled = wake;
                // (the bridge says these again, if it still has them)
                s.links = Links::default();
                s.mail = Mail::default();
                s.internet.up = true; // (the bridge says so next if it's away)
                s.peek = None;
                if s.guest.on {
                    s.guest = Guest::default();
                    s.guest_n = s.guest_n.wrapping_add(1);
                }
                set_upgrade(s, v);
                set_idle(s, v);
                if let Some(n) = v.str("ai") {
                    s.ai_name = n.chars().take(16).collect();
                }
                if let Some(n) = v.str("name") {
                    s.name = n.chars().take(20).collect();
                }
                if let Some(l) = v.get("layout") {
                    set_layout(s, l);
                }
                set_away(s, v);
            });
            // the UI may already be on the stats page
            let _ = CMDS.try_send(Cmd::Stats(WANT_STATS.load(Ordering::Relaxed)));
        }
        // the companion app changed the button pages or the page order
        "pages" => {
            let pages = parse_pages(v);
            change(|s| {
                s.pages = pages;
                s.layout_n = s.layout_n.wrapping_add(1);
                set_away(s, v);
            });
        }
        "layout" => change(|s| set_layout(s, v)),
        // quiet hours: how long still, what makes no sound, how loud the rest may be
        "quiet" => {
            use crate::audio::*;
            let secs = if v.bool("on").unwrap_or(false) { v.num("secs").unwrap_or(0.0).clamp(0.0, 700_000.0) as u32 } else { 0 };
            let mute = [("cues", MUTE_CUES), ("knock", MUTE_KNOCK), ("alarms", MUTE_ALARMS), ("dim", QUIET_DIM)].into_iter().filter(|(k, _)| v.bool(k).unwrap_or(false)).map(|(_, b)| b).sum();
            set_quiet(secs, mute, v.num("vol").unwrap_or(100.0).clamp(0.0, 100.0) as u8);
        }
        // the wake word (what's heard when it starts listening is in "sounds")
        "cue" => {
            if let Some(p) = v.str("phrase") {
                let p: String = p.chars().take(32).collect();
                change(|s| s.wake_phrase = p);
            }
        }
        // the sound chosen for each thing (chimes.rs), and one to hear now
        "sounds" => {
            let l = |k: &str| {
                let mut out = [0u32; crate::face::chimes::SLOTS];
                for (o, n) in out.iter_mut().zip(v.arr(k)) {
                    *o = n.as_num().map_or(0, |n| n as u32);
                }
                out
            };
            crate::audio::set_sounds(l("how").map(|n| n as u8), l("id"), l("ms"));
        }
        "sound_play" => {
            let n = |k: &str| v.int(k).unwrap_or(0).max(0);
            crate::audio::try_sound(n("how") as u8, n("id") as u32, n("slot") as usize);
        }
        // the companion app switched AI platform
        "ai" => {
            let name: String = v.str("name").unwrap_or("Claude").chars().take(16).collect();
            change(|s| s.ai_name = name);
        }
        "name" => {
            let n: String = v.str("name").unwrap_or("").chars().take(20).collect();
            change(|s| s.name = n);
        }
        "studio" => {
            let on = v.bool("on").unwrap_or(false);
            change(|s| s.studio = on);
        }
        "meeting" => {
            let on = v.bool("on").unwrap_or(false);
            let secs = v.int("secs").unwrap_or(0).clamp(0, 86_400) as u64;
            let held = v.int("held").unwrap_or(0).clamp(0, 99) as u32;
            let deaf = on && v.bool("deaf").unwrap_or(false);
            let since = crate::net::ms() as i64 - secs as i64 * 1000;
            change(|s| {
                s.meeting = on.then_some((since, held));
                s.meeting_deaf = deaf;
            });
        }
        "focus" => {
            let on = v.bool("on").unwrap_or(false);
            let left = v.int("left").unwrap_or(0).clamp(0, 86_400) as u64;
            let f = on.then(|| crate::model::FocusView {
                end: crate::net::ms() + left * 1000,
                total_s: v.int("total").unwrap_or(1).clamp(1, 86_400) as u32,
                paused: v.bool("paused").unwrap_or(false).then_some(left as u32),
                part: v.str("part").unwrap_or("Focus").chars().take(12).collect(),
                round: v.int("round").unwrap_or(1).clamp(1, 99) as u32,
                rounds: v.int("rounds").unwrap_or(1).clamp(1, 99) as u32,
            });
            change(|s| s.focus = f);
        }
        "weather" => {
            let short = |r: &Json, k: &str, n: usize| r.str(k).unwrap_or("").chars().take(n).collect::<String>();
            let kind = |r: &Json| r.num("k").map(|k| k.clamp(0.0, 7.0) as u8).unwrap_or(2);
            let temp = |r: &Json, k: &str| r.num(k).map(|t| t.clamp(-99.0, 99.0) as i32).unwrap_or(0);
            let w = Weather {
                place: short(v, "place", 24),
                now: temp(v, "now"),
                kind: kind(v),
                text: short(v, "text", 40),
                line: short(v, "line", 48),
                days: v.arr("days").iter().take(5).map(|d| (short(d, "n", 3), kind(d), temp(d, "t"))).collect(),
            };
            change(|s| s.weather = (!w.place.is_empty()).then_some(w));
        }
        // something long has finished: confetti
        "party" => change(|s| {
            s.party_s = v.num("s").map_or(0, |n| n.clamp(0.0, 3.0) as u8);
            s.party_n = s.party_n.wrapping_add(1);
        }),
        // a task is due, or coming up: a knock on the glass, then what it is
        "knock" => {
            let short = |k: &str| v.str(k).unwrap_or("").chars().take(80).collect::<String>();
            change(|s| {
                s.knock = (v.bool("hard").unwrap_or(false), short("title"), short("line"));
                s.knock_n = s.knock_n.wrapping_add(1);
            });
        }
        "updated" => change(|s| {
            set_upgrade(s, v);
            s.was = [0; 3];
            for (a, b) in s.was.iter_mut().zip(v.str("from").unwrap_or("").split('.')) {
                *a = b.parse().unwrap_or(0);
            }
            s.news_n = s.news_n.wrapping_add(1);
        }),
        "upgrade" => change(|s| set_upgrade(s, v)),
        "idle" => change(|s| set_idle(s, v)),
        "idle_play" => change(|s| {
            s.play_what = v.num("n").unwrap_or(0.0).clamp(0.0, 31.0) as u8;
            s.play_n = s.play_n.wrapping_add(1);
        }),
        // starting up and shutting down: the app's choices, and one to show now
        "shows" => {
            use crate::face::shows::{KEYS, Settings};
            let mut c = Settings::default();
            if let Some(v) = v.get("show") {
                for k in KEYS {
                    if let Some(n) = v.bool(k).map(i64::from).or_else(|| v.int(k).map(i64::from)) {
                        c.set(k, n);
                    }
                }
                change(|s| s.shows = Some(c));
            }
        }
        "show_play" => change(|s| {
            s.show_play = v.num("n").unwrap_or(0.0).clamp(0.0, 3.0) as u8;
            s.show_play_n = s.show_play_n.wrapping_add(1);
        }),
        // Restart or Power Down, pressed in the app. Anything else is nobody's business
        "power" => {
            let restart = match v.str("do") {
                Some("restart") => true,
                Some("off") => false,
                _ => return,
            };
            change(|s| s.power_req = Some(restart));
        }
        // Claude Code asks for permission: Deny or Allow, here or on the PC
        "permit" => {
            let id = v.num("id").unwrap_or(0.0) as u32;
            let text = |k: &str| v.str(k).unwrap_or("").to_string();
            let p = v.bool("on").unwrap_or(false).then(|| Permit {
                id,
                ai: text("ai"),
                who: text("who"),
                tool: text("tool"),
                text: v.str("text").unwrap_or("").into(),
                run: v.bool("run") == Some(true),
                local: v.bool("local") == Some(true),
                part: v.bool("part") == Some(true),
                until: ms() + v.num("secs").map_or(60, |s| s.clamp(1.0, 600.0) as u64) * 1000,
            });
            change(|s| {
                // (an old one's "off" mustn't take away the next one)
                if p.is_some() || s.permit.as_ref().is_some_and(|o| o.id == id) {
                    s.permit = p;
                }
            });
        }
        // rain, snow, thunder or heat on the face for a moment
        "sky" => {
            let kind = v.num("k").map(|k| k.clamp(0.0, 7.0) as u8).unwrap_or(3);
            let ms = v.num("ms").map(|x| x.clamp(1000.0, 20_000.0) as u32).unwrap_or(8000);
            change(|s| {
                s.sky = (kind, ms);
                s.sky_n = s.sky_n.wrapping_add(1);
            });
        }
        // Task Groups: which there are, and the one that's on
        "tgroups" => {
            let short = |r: &Json, k: &str, n: usize| r.str(k).unwrap_or("").chars().take(n).collect::<String>();
            let on = v.get("on").filter(|o| o.str("id").is_some()).map(|o| GroupOn {
                id: short(o, "id", 24),
                name: short(o, "name", 24),
                who: o.arr("who").iter().take(6).map(|w| (short(w, "name", 24), w.int("eye").unwrap_or(-1).clamp(-1, 0xFF_FFFF) as i32, w.int("theme").unwrap_or(2).clamp(0, 2) as u8)).collect(),
                line: short(o, "line", 80),
                mine: o.bool("in").unwrap_or(false),
            });
            let t = TaskGroups {
                list: v.arr("l").iter().take(40).map(|g| (short(g, "id", 24), short(g, "name", 24), short(g, "of", 24), g.bool("on").unwrap_or(false))).collect(),
                on,
                coming: short(v, "coming", 24),
                no: v.bool("no").unwrap_or(false),
            };
            change(|s| s.tgroups = Some(alloc::sync::Arc::new(t)));
        }
        // what one of the list pages says ("My day", the server)
        "board" => {
            let Some(i) = BOARDS.iter().position(|b| Some(*b) == v.str("id")) else { return };
            let short = |r: &Json, k: &str, n: usize| r.str(k).unwrap_or("").chars().take(n).collect::<String>();
            let b = Board {
                title: short(v, "title", 24),
                rows: v
                    .arr("rows")
                    .iter()
                    .take(5)
                    .map(|r| BoardRow {
                        name: short(r, "n", 28),
                        value: short(r, "v", 60),
                        side: short(r, "s", 28),
                        pct: r.num("p").map(|p| p.clamp(0.0, 100.0) as u8),
                        tone: r.num("c").map(|c| c.clamp(0.0, 3.0) as u8).unwrap_or(0),
                    })
                    .collect(),
            };
            change(|s| s.boards[i] = Some(b));
        }
        // an app on the PC is using the microphone: the "on a call" light
        "call" => {
            let on = v.bool("on").unwrap_or(false);
            let app: String = if on { v.str("app").unwrap_or("call").chars().take(16).collect() } else { String::new() };
            change(|s| s.call = app);
        }
        // what Spotify is playing (or "on": false to go back to the face)
        "np" => {
            let np = if v.bool("on").unwrap_or(false) {
                let t = |k: &str, n: usize| v.str(k).unwrap_or("").chars().take(n).collect::<String>();
                let marquee = v.str("mode") == Some("marquee");
                let face = v.bool("face").unwrap_or(v.str("mode") == Some("face"));
                // a new song scrolls by for 25 s (or stays, with "always")
                let same = with(|s| s.np.as_ref().is_some_and(|o| o.song == t("song", 80) && o.artist == t("artist", 80)));
                let until = if same { with(|s| s.np.as_ref().map(|o| o.until).unwrap_or(0)) } else { ms() + 25_000 };
                Some(NowPlaying {
                    face,
                    marquee,
                    always: v.bool("always").unwrap_or(false),
                    until,
                    song: t("song", 80),
                    artist: t("artist", 80),
                    album: t("album", 80),
                    playing: v.bool("playing").unwrap_or(false),
                    pos_ms: v.int("pos").unwrap_or(0).max(0) as u32,
                    dur_ms: v.int("dur").unwrap_or(0).max(0) as u32,
                    at: ms(),
                })
            } else {
                None
            };
            if v.bool("art") == Some(false) {
                crate::ui::clear_art(); // this one has no cover
            }
            change(|s| s.np = np);
        }
        // a sound from the PC (a build failed, ...)
        "mood" => {
            // the AI wants the face to react: happy, love, laugh... for a few seconds
            let m = v.num("mood").map(|x| x.clamp(0.0, 11.0) as u8).unwrap_or(1);
            let ms = v.num("ms").map(|x| x.clamp(500.0, 15_000.0) as u32).unwrap_or(3000);
            change(|s| {
                s.mood = (m, ms);
                s.mood_n = s.mood_n.wrapping_add(1);
            });
        }
        "beep" => crate::audio::cue_through(match v.str("kind").unwrap_or("") {
            "error" => crate::audio::CUE_ERROR,
            // a timer or an alarm, or anything else to tell you
            "done" if v.str("of") == Some("alarm") => crate::audio::CUE_DONE,
            "done" => crate::audio::CUE_NOTICE,
            "chime" => crate::audio::CUE_CHIME,
            "bye" => crate::audio::CUE_BYE,
            _ => crate::audio::CUE_TICK,
        }),
        // the page that goes with the app in front on the PC ("" = none)
        "auto" => {
            let id = v.str("page").unwrap_or("").to_string();
            change(|s| {
                s.auto = id;
                s.auto_n = s.auto_n.wrapping_add(1);
            });
        }
        // the page it goes back to when it's left alone
        "idle_page" => {
            let id: String = v.str("page").unwrap_or("face").chars().take(8).collect();
            let after = v.int("after").unwrap_or(0).clamp(0, 86_400) as u32;
            change(|s| {
                s.idle_page = id;
                s.idle_after = after;
            });
        }
        // Linked Screens: where a page can go from here
        "links" => {
            let short = |v: Option<&Json>, n: usize| v.and_then(|v| v.as_str()).unwrap_or("").chars().take(n).collect::<String>();
            let to = v
                .arr("to")
                .iter()
                .take(24)
                .filter_map(|a| match a {
                    Json::Arr(a) => Some((short(a.first(), 40), short(a.get(1), 24), short(a.get(2), 24))),
                    _ => None,
                })
                .collect();
            let on = |k: &str| v.bool(k) == Some(true);
            change(|s| s.links = Links { left: on("left"), right: on("right"), hold: on("hold"), to });
        }
        // Intercom: what's on this screen, or that there's nothing any more
        "card" => {
            let short = |v: Option<&Json>, n: usize| v.and_then(|v| v.as_str()).unwrap_or("").chars().take(n).collect::<String>();
            let btn = v
                .arr("btn")
                .iter()
                .take(4)
                .filter_map(|a| match a {
                    Json::Arr(a) => Some((short(a.first(), 10), short(a.get(1), 24))),
                    _ => None,
                })
                .collect();
            let wave = v.arr("wave").iter().take(16).filter_map(|x| if let Json::Num(n) = x { Some(n.clamp(0.0, 100.0) as u8) } else { None }).collect();
            let m = Mail {
                n: v.num("n").unwrap_or(0.0) as u32,
                kind: short(v.get("k"), 10),
                head: short(v.get("head"), 60),
                text: short(v.get("text"), 500),
                sub: short(v.get("sub"), 60),
                wave,
                btn,
                max: v.int("max").unwrap_or(30).clamp(1, 120) as u32,
                pill: short(v.get("pill"), 40),
                good: v.bool("good") == Some(true),
                film: film(v),
            };
            change(|s| s.mail = m);
        }
        // it has been sent from here
        "post" => {
            let p = Posted { film: film(v), text: v.str("text").unwrap_or("").chars().take(60).collect() };
            change(|s| {
                s.posted = p;
                s.posted_n = s.posted_n.wrapping_add(1);
            });
        }
        // the internet has gone, or it's back
        "net" => {
            let i = internet(v);
            change(|s| {
                s.internet = i;
                s.internet_n = s.internet_n.wrapping_add(1);
            });
        }
        // a coding job needs you or is done; with no name, it has been seen to
        "peek" => {
            let name: String = v.str("name").unwrap_or("").chars().take(80).collect();
            let p = (!name.is_empty()).then(|| Peek { n: v.int("n").unwrap_or(0).max(0) as u32, done: v.str("kind") == Some("done"), name });
            change(|s| s.peek = p);
        }
        // the task group it's in, for its face; with no name: none
        "mark" => {
            let short = |k: &str, n: usize| v.str(k).unwrap_or("").chars().take(n).collect::<String>();
            let name = short("name", 24);
            let is = |k: &str| v.bool(k) == Some(true);
            let m = (!name.is_empty()).then(|| alloc::sync::Arc::new(Mark {
                name,
                rgb: v.int("rgb").unwrap_or(0).clamp(0, 0xFF_FFFF) as u32,
                border: is("border"),
                words: match v.str("words") {
                    Some("always") => MarkWords::Always,
                    Some("off") => MarkWords::Off,
                    _ => MarkWords::NowAndThen,
                },
                st: match v.str("st") {
                    Some("work") => MarkSt::Working,
                    Some("needs") => MarkSt::Needs,
                    Some("done") => MarkSt::Done,
                    _ => MarkSt::Nothing,
                },
                now: short("now", 48),
                n: v.int("n").unwrap_or(0).max(0) as u32,
                pulse: is("pulse"),
                glance: is("glance"),
                shake: is("shake"),
                quiet: is("quiet"),
            }));
            change(|s| s.mark = m);
        }
        // the vibration motor: whether there is one, and what it's for
        "motor" => change(|s| {
            if v.bool("try") == Some(true) {
                s.motor_try = s.motor_try.wrapping_add(1);
            } else {
                let is = |k: &str| v.bool(k) == Some(true);
                s.motor = Motor { on: is("on"), alerts: is("alerts"), taps: is("taps"), power: v.int("power").unwrap_or(70).clamp(10, 100) as u8 };
            }
        }),
        // a page has come from another screen
        "guest" => {
            let page: String = v.str("page").unwrap_or("").chars().take(8).collect();
            let own = v.get("own").map(parse_page);
            let from = v.str("from").unwrap_or("").chars().take(24).collect();
            let timer = v.get("timer").and_then(|t| {
                let n = |k: &str| t.int(k).unwrap_or(0).clamp(0, 86_400) as u32;
                (n("left") > 0).then(|| Countdown { end: ms() + n("left") as u64 * 1000, total_s: n("total").max(n("left")), label: t.str("label").unwrap_or("").chars().take(24).collect() })
            });
            change(|s| {
                s.guest = Guest { on: !page.is_empty(), page, own, from, left: v.bool("left") == Some(true), ctl: v.bool("ctl") != Some(false) };
                s.guest_n = s.guest_n.wrapping_add(1);
                // (one that's already counting here stays)
                if s.timer.is_none() {
                    s.timer = timer;
                }
            });
        }
        // the page that's up is wanted on another screen
        "give" => {
            let to = v.str("to").unwrap_or("").chars().take(40).collect();
            change(|s| {
                s.give = to;
                s.give_n = s.give_n.wrapping_add(1);
            });
        }
        "show" => {
            let id = v.str("page").unwrap_or("").to_string();
            change(|s| {
                s.show = id;
                s.show_n = s.show_n.wrapping_add(1);
            });
        }
        "turn" => change(|s| {
            s.turn = if v.num("by").unwrap_or(1.0) < 0.0 { -1 } else { 1 };
            s.turn_n = s.turn_n.wrapping_add(1);
        }),
        "taps" => change(|s| {
            let most = v.num("max").map_or(0, |n| n.clamp(0.0, 3.0) as u8);
            s.taps = (if most < 2 { 0 } else { most }, v.num("firm").map_or(2, |n| n.clamp(1.0, 3.0) as u8));
            s.taps_test = v.bool("test").unwrap_or(false);
            s.hold = match v.str("hold") {
                Some("talk") => crate::model::Hold::Talk,
                Some("tell") => crate::model::Hold::Tell,
                _ => crate::model::Hold::Nothing,
            };
        }),
        "set" => {
            let pct = |k: &str| v.num(k).map(|x| x.clamp(0.0, 100.0) as u8);
            let mut r = crate::model::SetReq {
                volume: pct("volume"),
                brightness: pct("brightness"),
                wake_word: v.bool("wake_word"),
                theme: v.num("theme").map(|x| x.clamp(0.0, 2.0) as u8),
                eye: v.num("eye").map(|x| x.clamp(-1.0, 16777215.0) as i32),
                screen_off: v.num("screen_off").map(|x| x.clamp(0.0, 240.0) as u8),
                cues: v.bool("cues"),
                motion: v.bool("motion"),
                sens: pct("sens"),
                mic: v.num("mic").map(|x| x.clamp(0.0, 2.0) as u8),
            };
            change(|s| {
                // merge with anything not yet applied
                if let Some(old) = s.set_req {
                    r.volume = r.volume.or(old.volume);
                    r.brightness = r.brightness.or(old.brightness);
                    r.wake_word = r.wake_word.or(old.wake_word);
                    r.theme = r.theme.or(old.theme);
                    r.eye = r.eye.or(old.eye);
                    r.screen_off = r.screen_off.or(old.screen_off);
                    r.cues = r.cues.or(old.cues);
                    r.motion = r.motion.or(old.motion);
                    r.sens = r.sens.or(old.sens);
                    r.mic = r.mic.or(old.mic);
                }
                s.set_req = Some(r);
            });
        }
        "ota_begin" => {
            let size = v.num("size").unwrap_or(0.0).clamp(0.0, 16e6) as u32;
            let crc = v.num("crc").unwrap_or(0.0).clamp(0.0, 4294967295.0) as u32;
            let board = v.str("board").map(String::from);
            let _ = OTA.try_send(OtaMsg::Begin { size, crc, board });
        }
        "ota_end" => {
            let _ = OTA.try_send(OtaMsg::End);
        }
        "ota_abort" => {
            let _ = OTA.try_send(OtaMsg::Abort);
        }
        "stats" => {
            let st = Stats {
                cpu: v.int("cpu"),
                ram: v.int("ram"),
                disk: v.int("disk"),
                down: v.int("down"),
                up: v.int("up"),
                cpu_temp: v.int("cpu_temp"),
                gpu: v.int("gpu"),
                gpu_temp: v.int("gpu_temp"),
                vram: v.int("vram"),
            };
            change(|s| {
                s.stats = st;
                s.stats_at = Some(ms());
            });
        }
        "timer" => {
            // pressing a Timer button while one is running stops it
            let secs = v.int("secs").unwrap_or(0).clamp(0, 86_400) as u32;
            let label: String = v.str("label").unwrap_or("").chars().take(24).collect();
            // from a voice command: "replace" sets it even if one is running, "stop" only stops
            let replace = v.bool("replace").unwrap_or(false);
            let stop = v.bool("stop").unwrap_or(false);
            change(|s| {
                let (text, set) = if stop || (s.timer.is_some() && !replace) {
                    if s.timer.is_none() {
                        return;
                    }
                    s.timer = None;
                    (String::from("Timer stopped"), None)
                } else if secs > 0 {
                    let mut t = String::from("Timer: ");
                    let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}", mmss(secs)));
                    if !label.is_empty() {
                        t.push_str(" - ");
                        t.push_str(&label);
                    }
                    (t, Some(crate::model::Countdown { end: ms() + secs as u64 * 1000, total_s: secs, label }))
                } else {
                    return;
                };
                s.timer = set;
                s.msg = Some((MsgKind::Toast, text));
                s.msg_n = s.msg_n.wrapping_add(1);
            });
        }
        "all" => round(v),
        // the answer on screen so far, as more of it is written
        "reply_more" => {
            let text = v.str("text").unwrap_or("").to_string();
            change(|s| {
                if let Some((MsgKind::Reply, t)) = &mut s.msg {
                    *t = text;
                    s.more_n = s.more_n.wrapping_add(1);
                }
            });
        }
        k @ ("reply" | "toast" | "error" | "note") => {
            let kind = match k {
                "reply" => MsgKind::Reply,
                "toast" if v.bool("code") == Some(true) => MsgKind::Code,
                "toast" if v.bool("msg") == Some(true) => MsgKind::Message,
                "toast" if v.int("of").unwrap_or(0) > 0 => MsgKind::Step(v.int("step").unwrap_or(0).clamp(0, 99) as u8, v.int("of").unwrap_or(0).clamp(1, 99) as u8),
                "toast" => MsgKind::Toast,
                "note" => MsgKind::Note,
                _ => MsgKind::Error,
            };
            let text = v.str("text").unwrap_or("").to_string();
            change(|s| {
                // (an ordinary answer, or an error, in place of several that never came)
                if matches!(kind, MsgKind::Reply | MsgKind::Error) && s.all.as_ref().is_some_and(|r| r.shown.is_none()) {
                    s.all = None;
                }
                s.msg = Some((kind, text));
                s.msg_n = s.msg_n.wrapping_add(1);
            });
        }
        "cc" => {
            let now = ms();
            let list = v
                .arr("sessions")
                .iter()
                .map(|c| CcSession {
                    name: c.str("name").unwrap_or("").to_string(),
                    state: match c.str("state").unwrap_or("") {
                        "waiting" => CcState::Waiting,
                        "working" => CcState::Working,
                        "done" => CcState::Done,
                        _ => CcState::Idle,
                    },
                    tool: c.str("tool").unwrap_or("").to_string(),
                    msg: c.str("msg").unwrap_or("").to_string(),
                    since: now.saturating_sub(c.int("age").unwrap_or(0).max(0) as u64 * 1000),
                })
                .collect();
            change(|s| s.cc = list);
        }
        // the sign-in code has been typed in
        "code_done" => change(|s| {
            if matches!(s.msg, Some((MsgKind::Code, _))) {
                s.msg = None;
            }
        }),
        "busy" => {
            let on = v.bool("on").unwrap_or(false);
            change(|s| s.busy = on);
        }
        "confirm" => {
            let id = v.str("id").unwrap_or("").to_string();
            let ttl = v.int("ttl").unwrap_or(5).clamp(1, 30) as u64;
            change(|s| s.confirm = Some((id, ms() + ttl * 1000)));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn order(s: &Shared) -> Vec<String> {
        s.page_order().iter().map(|k| k.id()).collect()
    }
    /// What the bridge sends ends up as each mode's own pages: kept as text, then read back at a start in Keyboard Mode.
    #[test]
    fn keyboard_mode_keeps_its_own_order() {
        let page = |t: &str| alloc::format!("{{\"title\":\"{t}\",\"buttons\":[{{\"id\":\"{t}\",\"label\":\"Copy\",\"icon\":\"\",\"keys\":\"k0106\"}}]}}");
        let pages = alloc::format!("\"pages\":[{},{},{}],\"away\":true", page("Presenting"), page("Work"), page("Home"));
        let layout = crate::json::parse("{\"order\":[\"stats\",\"p1\",\"p2\",\"settings\"],\"start\":\"face\"}").unwrap();
        let told = |more: &str| {
            let v = crate::json::parse(&alloc::format!("{{{pages}{more}}}")).unwrap();
            let mut s = Shared::new();
            s.pages = parse_pages(&v);
            set_layout(&mut s, &layout);
            set_away(&mut s, &v);
            s
        };
        let s = told(",\"kept\":{\"order\":[\"stats\",\"p0\",\"p1\",\"settings\"],\"start\":\"p0\"}");
        assert_eq!(order(&s), ["face", "stats", "p1", "p2", "settings"]);
        let text = keep(&s, 4000);
        let mut away = Shared::new();
        assert!(start_away(&mut away, &text));
        assert_eq!((order(&away), away.start.as_str()), (["face", "p0", "p1", "settings"].map(String::from).to_vec(), "p0"));
        // the page that isn't in it keeps its number, without its buttons
        assert_eq!(away.pages.iter().map(|p| (p.title.as_str(), p.buttons.len())).collect::<Vec<_>>(), [("Presenting", 1), ("Work", 1), ("Home", 0)]);
        // an older bridge says nothing of it, and it's as it was
        for more in ["", ",\"kept\":null"] {
            let mut away = Shared::new();
            assert!(start_away(&mut away, &keep(&told(more), 4000)));
            assert_eq!(order(&away), ["face", "p1", "p2", "settings"]);
            assert_eq!(away.pages[2].buttons.len(), 1);
        }
    }
}

/// The internet has gone, or it's back ("net").
pub fn internet(v: &Json) -> Internet {
    let was = Internet::default();
    let n = |k: &str, d: i32| v.int(k).unwrap_or(d);
    let is = |k: &str, d: bool| v.bool(k).unwrap_or(d);
    Internet { up: is("up", true), film: n("film", 0).clamp(0, crate::face::nonet::FILMS as i32) as u8, speed: n("speed", 100).clamp(50, 200) as u8, stay: n("stay", was.stay as i32).clamp(5, 120) as u16, sound: is("snd", was.sound), windows: is("win", was.windows), full: is("full", was.full) }
}
