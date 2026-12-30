//! The link to the bridge: the same messages as the board's, over this PC's own network address.

use crate::json::{self, Json};
use crate::model::{self, Link};
use crate::net::{self, CMDS, Cmd};
use crate::{audio, proto};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use tungstenite::{Error, Message, WebSocket};

/// The bridge has stopped, or can't be found: time to close (it starts this again when it's back).
pub static GONE: AtomicBool = AtomicBool::new(false);

/// Show the board's answers here too.
pub static FOLLOW: AtomicBool = AtomicBool::new(true);
/// The message (Shared::msg_n) that is an answer from the board, 0 for none.
pub static BOARDS_ANSWER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The board is connected, so its microphone can be used; and it's listening for the wake word.
pub static BOT_HERE: AtomicBool = AtomicBool::new(false);
pub static BOT_WAKE: AtomicBool = AtomicBool::new(false);
/// When sound from the board's microphone last came in (net::ms).
pub static BOT_LEVEL_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Steps on the way to an answer, and what the AI shares of its thinking.
pub enum Note {
    Step(String),
    /// all of it so far
    Thought(String),
    /// which AI the answer is from
    By(String),
    /// in a group: this Companion answers now. True: the same question as the one before it had
    Who(String, bool, Vec<String>),
}
pub static NOTES: Mutex<Vec<Note>> = Mutex::new(Vec::new());
/// The other Companions, when that has changed; where this one is to go now that it's on its own; and which of its sides
/// light up, as another is held near it (1 left, 2 top, 4 right, 8 bottom).
pub static TEAM: Mutex<Option<crate::team::Team>> = Mutex::new(None);
pub static GO: Mutex<Option<(i32, i32)>> = Mutex::new(None);
pub static NEAR: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
/// Joined to others, and spoken to through the one that listens for them all: 1 it's being talked to, 2 it's thinking, 0 neither.
pub static MARK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
/// What was being answered has been stopped; what went wrong had been tried twice; and one of the group's faces was clicked,
/// for the bar to type in to come out.
pub static STOPPED: AtomicBool = AtomicBool::new(false);
pub static TWICE: AtomicBool = AtomicBool::new(false);
pub static BAR: AtomicBool = AtomicBool::new(false);
/// The one that has the box of the group this is in has gone out of sight, and so does this.
pub static OUT: AtomicBool = AtomicBool::new(false);
/// The next question to be told of was asked already: another in the group is answering it too.
static AGAIN: AtomicBool = AtomicBool::new(false);
/// The question just asked, for its speech bubble.
pub static HEARD: Mutex<Option<String>> = Mutex::new(None);
/// A conversation that has come from another screen (Linked Screens): its questions and answers.
pub static CHAT_IN: Mutex<Option<(Vec<(String, String)>, bool)>> = Mutex::new(None);

/// Ask All AIs, as it's set in the app: the AIs a question can go to (none with fewer than two), and whether they
/// compare notes.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct AllSet {
    pub ais: Vec<String>,
    pub cmp: bool,
    /// answers to typed questions are read out too; and nothing ever is
    pub speak: bool,
    pub never: bool,
    /// Pictures in Chat: they can be added, and are kept with the chat history
    pub pics: bool,
    pub keep: bool,
}
pub static ALL_SET: Mutex<AllSet> = Mutex::new(AllSet { ais: vec![], cmp: false, speak: false, never: false, pics: false, keep: false });

/// What was said was for Intercom: it isn't kept with the chats.
pub static APART: AtomicBool = AtomicBool::new(false);
/// The stickies as the bridge last sent them, waiting for the window to show them.
pub static STICKIES: Mutex<Option<crate::sticky::Board>> = Mutex::new(None);

/// The app is being updated: how much of it is likely in, and which animation goes with it.
pub static COMING: Mutex<Option<(u8, u8)>> = Mutex::new(None);

/// Changes asked for in the app, waiting for the window to make them.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Req {
    pub size: Option<u16>,
    pub on_top: Option<bool>,
    pub wake: Option<bool>,
    pub volume: Option<u8>,
    pub brightness: Option<u8>,
    pub theme: Option<u8>,
    /// 0xRRGGBB, or -1 for the style's own
    pub eye: Option<i32>,
    pub upright: Option<bool>,
    pub cues: Option<bool>,
    pub motion: Option<bool>,
    pub follow: Option<bool>,
    pub own_look: Option<bool>,
    pub mic: Option<String>,
    pub noise: Option<bool>,
    pub noise_strength: Option<u8>,
    pub sens: Option<u8>,
    /// the microphone test: 1 record, 2 play it cleaned, 3 play it as heard
    pub mic_test: Option<u8>,
    pub tuck: Option<bool>,
    pub edge: Option<bool>,
    pub follow_pointer: Option<bool>,
    pub playful: Option<bool>,
    /// settings of the conversation box's animations, by name
    pub anim: Vec<(&'static str, i64)>,
    /// its lists: what's liked, what isn't, what's off
    pub anim_lists: Vec<(&'static str, Vec<String>)>,
    /// show this one now, by its name (`acts::known`)
    pub anim_play: Option<&'static str>,
    /// show a way of opening or shutting: 0 to 4 the side bar's, 5 the box open, 6 shut, 7 the typing bar up, 8 down
    pub move_play: Option<u8>,
    /// settings of starting up and shutting down, by name, and one to show now
    pub show: Vec<(&'static str, i64)>,
    pub show_play: Option<u8>,
    /// come out now, if it's waiting out of sight
    pub pop: bool,
    /// open the conversation box
    pub chat: bool,
    pub reset_place: bool,
    pub quit: bool,
}
pub static REQ: Mutex<Option<Req>> = Mutex::new(None);

/// Announcements for the chat box, and those that are over, by their numbers.
pub static NEWS: Mutex<Vec<News>> = Mutex::new(Vec::new());
#[derive(Clone, PartialEq, Debug)]
pub enum News {
    Here(crate::film::live::News),
    Over(u32),
    /// the internet has gone, or it's back
    Net(crate::model::Internet),
}

/// A text message from the bridge.
pub fn text(v: &Json) {
    if crate::grp::live::read(v) || crate::grp::post::read(v) || crate::grp::update::live::read(v) || crate::made::read(v) || crate::pics::read(v) {
        return;
    }
    match v.str("t") {
        Some("desk_set") => {
            let mut g = REQ.lock().unwrap();
            let r = g.get_or_insert_with(Default::default);
            r.size = v.int("size").map(|n| n.clamp(160, 720) as u16).or(r.size);
            r.on_top = v.bool("on_top").or(r.on_top);
            r.wake = v.bool("wake").or(r.wake);
            let n = |k: &str, lo: i32, hi: i32| v.int(k).map(|n| n.clamp(lo, hi));
            r.volume = n("volume", 0, 100).map(|x| x as u8).or(r.volume);
            r.brightness = n("brightness", 10, 100).map(|x| x as u8).or(r.brightness);
            r.theme = n("theme", 0, 2).map(|x| x as u8).or(r.theme);
            r.eye = n("eye", -1, 0xFF_FFFF).or(r.eye);
            r.upright = v.bool("upright").or(r.upright);
            r.cues = v.bool("cues").or(r.cues);
            r.motion = v.bool("motion").or(r.motion);
            r.follow = v.bool("follow").or(r.follow);
            r.own_look = v.bool("own_look").or(r.own_look);
            r.tuck = v.bool("tuck").or(r.tuck);
            r.edge = v.bool("edge").or(r.edge);
            r.follow_pointer = v.bool("follow_pointer").or(r.follow_pointer);
            r.playful = v.bool("playful").or(r.playful);
            r.mic = v.str("mic").map(String::from).or(r.mic.take());
            r.noise = v.bool("noise").or(r.noise);
            r.noise_strength = n("noise_strength", 0, 100).map(|x| x as u8).or(r.noise_strength);
            r.sens = n("sens", 0, 100).map(|x| x as u8).or(r.sens);
            r.mic_test = n("mic_test", 1, 3).map(|x| x as u8).or(r.mic_test);
            for k in crate::acts::KEYS {
                let name = format!("anim_{k}");
                if let Some(n) = v.bool(&name).map(i64::from).or_else(|| v.int(&name).map(i64::from)) {
                    r.anim.push((k, n));
                }
            }
            for k in crate::acts::LISTS {
                if let Some(Json::Arr(l)) = v.get(&format!("anim_{k}")) {
                    r.anim_lists.push((k, l.iter().take(200).filter_map(|i| i.as_str()).map(String::from).collect()));
                }
            }
            for k in crate::face::shows::KEYS {
                let name = format!("show_{k}");
                if let Some(n) = v.bool(&name).map(i64::from).or_else(|| v.int(&name).map(i64::from)) {
                    r.show.push((k, n));
                }
            }
            r.show_play = v.int("show_play").map(|n| n.clamp(0, 3) as u8).or(r.show_play);
            let older = v.int("anim_play").map(|n| crate::acts::OLDER[n.clamp(0, 5) as usize]);
            r.anim_play = v.str("anim_play").and_then(crate::acts::known).or(older).or(r.anim_play);
            r.move_play = v.int("move_play").map(|n| n.clamp(0, 8) as u8).or(r.move_play);
            r.pop |= v.bool("pop") == Some(true);
            r.chat |= v.bool("chat") == Some(true);
            r.reset_place |= v.bool("reset_place") == Some(true);
            r.quit |= v.bool("quit") == Some(true);
        }
        Some("news") => {
            let mut l = NEWS.lock().unwrap();
            if let Some(n) = crate::film::live::News::read(v).filter(|_| l.len() < 50) {
                l.push(News::Here(n));
            }
        }
        // (the face has this as well, by proto.rs: here it's for the open chat box)
        Some("net") => {
            let mut i = crate::proto::internet(v);
            i.film = if v.bool("chat") == Some(false) { 0 } else { i.film };
            NEWS.lock().unwrap().push(News::Net(i));
            proto::handle(v);
        }
        Some("news_off") => {
            if let Some(n) = v.int("id").and_then(|n| u32::try_from(n).ok()) {
                NEWS.lock().unwrap().push(News::Over(n));
            }
        }
        Some("app_update") => {
            let n = |k: &str, hi: i32| v.int(k).map(|n| n.clamp(0, hi) as u8);
            *COMING.lock().unwrap() = n("pct", 100).map(|p| (p, n("upgrade", 3).unwrap_or(1)));
        }
        // the Ask All button and the Compare Notes switch: for which AIs, if there are two or more
        Some("all_set") => {
            let ais = v.arr("ais").iter().filter_map(|a| if let json::Json::Arr(a) = a { a.first()?.as_str().map(String::from) } else { None }).collect();
            *ALL_SET.lock().unwrap() = AllSet { ais, cmp: v.bool("cmp") == Some(true), speak: v.str("speak") == Some("all"), never: v.str("speak") == Some("off"), pics: v.bool("pics") == Some(true), keep: v.bool("keep") == Some(true) };
        }
        Some("chat_in") => {
            let s = |v: Option<&json::Json>| v.and_then(|v| v.as_str()).map(String::from);
            let turns = v.arr("turns").iter().filter_map(|t| if let json::Json::Arr(t) = t { Some((s(t.first())?, s(t.get(1))?)) } else { None }).collect();
            // (with whether there were pictures in it)
            *CHAT_IN.lock().unwrap() = Some((turns, v.bool("pics") == Some(true)));
        }
        Some("stickies") => *STICKIES.lock().unwrap() = Some(crate::sticky::read(v)),
        // the board's microphone, for this to listen with: is it there, and does it hear the wake word?
        Some("bot_mic") => {
            BOT_HERE.store(v.bool("here") == Some(true), Relaxed);
            BOT_WAKE.store(v.bool("wake") == Some(true), Relaxed);
        }
        Some("mic_level") if audio::USE_BOT.load(Relaxed) => {
            BOT_LEVEL_AT.store(net::ms(), Relaxed);
            let l = v.int("v").unwrap_or(0).clamp(0, 1000) as u16;
            audio::LEVEL.store(l, Relaxed);
            if l > 90 {
                audio::SPOKE.store(true, Relaxed);
            }
        }
        // it heard you stop talking
        Some("mic_end") if audio::USE_BOT.load(Relaxed) && audio::HANDSFREE.load(Relaxed) => audio::END_OF_SPEECH.store(true, Relaxed),
        Some("mic_level" | "mic_end") => {}
        // how the answer is coming along
        Some("step") => NOTES.lock().unwrap().push(Note::Step(v.str("text").unwrap_or("").into())),
        Some("by") => NOTES.lock().unwrap().push(Note::By(v.str("text").unwrap_or("").into())),
        Some("thought") => NOTES.lock().unwrap().push(Note::Thought(v.str("text").unwrap_or("").into())),
        // what you just said, as it was understood
        Some("heard") if AGAIN.swap(false, Relaxed) => {}
        Some("companions") => *TEAM.lock().unwrap() = Some(crate::team::Team::read(v)),
        Some("answering") => {
            let again = v.bool("follow") == Some(true);
            AGAIN.store(again, Relaxed);
            let with = v.arr("with").iter().filter_map(|i| i.as_str()).map(String::from).collect();
            NOTES.lock().unwrap().push(Note::Who(v.str("id").unwrap_or("").into(), again, with));
        }
        Some("stopped") => {
            STOPPED.store(true, Relaxed);
            net::change(|s| s.nothing_n = s.nothing_n.wrapping_add(1)); // (the face stops thinking)
        }
        Some("group_bar") => BAR.store(true, Relaxed),
        Some("group_go") => *GO.lock().unwrap() = v.int("x").zip(v.int("y")),
        Some("group_mark") => MARK.store(v.int("what").unwrap_or(0).clamp(0, 2) as u8, Relaxed),
        Some("group_out") => OUT.store(v.bool("on") == Some(true), Relaxed),
        Some("group_near") => NEAR.store(v.int("side").unwrap_or(0).clamp(0, 15), Relaxed),
        Some("intercom") => *crate::mail::NOW.lock().unwrap() = crate::mail::read(v),
        Some("intercom_go") => *crate::mail::GO.lock().unwrap() = v.str("id").map(String::from),
        Some("intercom_note") => *crate::mail::NOTE.lock().unwrap() = v.str("text").map(String::from),
        Some("jobs") => crate::jobs::hear(v),
        Some("heard") => {
            APART.store(v.bool("apart") == Some(true), Relaxed);
            *HEARD.lock().unwrap() = v.str("text").map(String::from);
        }
        // the board was asked something: its answer shows here too, for a while
        _ if v.str("from") == Some("board") => {
            if FOLLOW.load(Relaxed) {
                proto::handle(v);
                if v.str("t") == Some("reply") || v.str("t") == Some("all") && v.str("k") == Some("show") {
                    BOARDS_ANSWER.store(net::with(|s| s.msg_n), Relaxed);
                }
            }
        }
        t => {
            if t == Some("error") {
                TWICE.store(v.bool("twice") == Some(true), Relaxed);
            }
            proto::handle(v);
            if matches!(t, Some("hello_ok" | "layout")) {
                // the Bot stats page is about the board's own chip, so it isn't shown here
                net::change(|s| {
                    if s.layout.is_empty() {
                        s.layout = ["stats", "usage", "code"].iter().map(|x| x.to_string()).chain((0..s.pages.len()).map(|i| format!("p{i}"))).collect();
                    }
                    s.layout.retain(|p| p != "system" && p != "groups"); // (nor are the task groups: they're in its menu)
                });
            }
        }
    }
}

/// Binary data from the bridge: one byte saying what it is, then the data.
pub fn binary(b: &[u8]) {
    let Some((&kind, d)) = b.split_first() else { return };
    let ms = (d.len() / 32) as u32; // 16 kHz mono 16-bit
    match kind {
        1 if !audio::SPEECH_DROP.load(Relaxed) && !d.is_empty() => {
            let _ = audio::PLAY.try_send(d.to_vec());
        }
        8 => {
            if let Some(l) = d.first().and_then(|n| audio::PARTY_LEN.get(*n as usize)) {
                l.store(ms, Relaxed);
            }
        }
        10 => {
            crate::face::pixface::arrived(d);
        }
        6 if d.len() > 4 => {
            let w = u16::from_le_bytes([d[0], d[1]]);
            let h = u16::from_le_bytes([d[2], d[3]]);
            if w > 0 && h > 0 && w <= 260 && h <= 260 && d.len() == 4 + w as usize * h as usize * 2 {
                crate::ui::set_art(w, h, model::big_vec(&d[4..]));
                net::change(|s| s.art_n = s.art_n.wrapping_add(1));
            }
        }
        _ => {}
    }
}

/// Say in the bridge's log why this closes, if there's still a bridge to read it.
pub fn why(t: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "closing: {t}"); // (eprintln would stop here for good if there isn't)
}

type Sock = WebSocket<std::net::TcpStream>;

fn put(ws: &mut Sock, m: Message) -> Result<(), Error> {
    match ws.send(m) {
        Err(Error::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(()), // kept, and sent with the next one
        r => r,
    }
}

/// Send the microphone audio that's waiting. `all`: it ends here, so everything goes; else a piece
/// that may belong to a question that has only just been announced waits its turn in `held`.
fn audio_out(ws: &mut Sock, held: &mut Option<Vec<u8>>, all: bool) -> Result<(), Error> {
    while let Some(pcm) = held.take().or_else(|| audio::CHUNKS.try_receive().ok()) {
        if !all && !CMDS.is_empty() {
            *held = Some(pcm);
            break;
        }
        put(ws, Message::binary(pcm))?;
    }
    Ok(())
}

fn command(ws: &mut Sock, held: &mut Option<Vec<u8>>, c: Cmd) -> Result<(), Error> {
    let t = match c {
        Cmd::Press { id, confirm } => {
            let mut o = String::from("{\"t\":\"press\",\"id\":");
            json::push_str_lit(&mut o, &id);
            o.push_str(if confirm { ",\"confirm\":true}" } else { "}" });
            o
        }
        Cmd::Stats(on) => format!("{{\"t\":\"sub\",\"stats\":{on}}}"),
        Cmd::Voice(true) => format!("{{\"t\":\"voice\",\"on\":true,\"rate\":16000,\"followup\":{},\"mic\":\"{}\"}}", net::VOICE_FOLLOWUP.load(Relaxed), if audio::USE_BOT.load(Relaxed) { "bot" } else { "pc" }),
        Cmd::Voice(false) => {
            audio_out(ws, held, true)?; // what was still waiting to be sent, before saying it's over
            "{\"t\":\"voice\",\"on\":false}".into()
        }
        Cmd::VoiceCancel => {
            *held = None;
            while audio::CHUNKS.try_receive().is_ok() {}
            "{\"t\":\"voice\",\"on\":false,\"cancel\":true}".into()
        }
        Cmd::Hear(true) => "{\"t\":\"hear\",\"on\":true,\"rate\":16000}".into(),
        Cmd::Hear(false) => {
            audio_out(ws, held, true)?;
            "{\"t\":\"hear\",\"on\":false}".into()
        }
        Cmd::Note(0) => "{\"t\":\"voice\",\"on\":true,\"rate\":16000,\"note\":true}".into(),
        Cmd::Note(1) => {
            audio_out(ws, held, true)?;
            "{\"t\":\"voice\",\"on\":false,\"note\":true}".into()
        }
        Cmd::Note(_) => {
            *held = None;
            while audio::CHUNKS.try_receive().is_ok() {}
            "{\"t\":\"voice\",\"on\":false,\"note\":true,\"cancel\":true}".into()
        }
        Cmd::Hush => "{\"t\":\"hush\"}".into(),
        Cmd::NewChat => "{\"t\":\"new_chat\"}".into(),
        Cmd::Raw(m) => m,
    };
    put(ws, Message::text(t))
}

/// One connection, until it ends. Returns whether the bridge had let it in.
fn session(port: u16, token: &str, id: &str, how: &mut String) -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(tcp) = std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(2)) else { return false };
    let _ = tcp.set_nodelay(true);
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(5)));
    let Ok((mut ws, _)) = tungstenite::client(format!("ws://127.0.0.1:{port}/"), tcp) else { return false };
    let mut hello = String::from("{\"t\":\"hello\",\"name\":\"desktop\",\"bin\":2,\"more\":true,\"all\":true,\"links\":true,\"ic\":true,\"snd\":true,\"faces\":true,\"post\":true,\"net\":true,\"mark\":true,\"companion\":");
    json::push_str_lit(&mut hello, id);
    hello.push_str(",\"token\":");
    json::push_str_lit(&mut hello, token);
    hello.push('}');
    if ws.send(Message::text(hello)).is_err() {
        return false;
    }
    // from here on, look for messages for a moment, then see to what's waiting to go
    let _ = ws.get_ref().set_read_timeout(Some(Duration::from_millis(12)));
    let mut held = None;
    let (mut online, mut heard, mut pinged) = (false, Instant::now(), Instant::now());
    loop {
        match ws.read() {
            Ok(m) => {
                heard = Instant::now();
                match m {
                    Message::Text(t) => {
                        if let Some(v) = json::parse(t.as_str()) {
                            online |= v.str("t") == Some("hello_ok");
                            text(&v);
                        }
                    }
                    Message::Binary(b) => binary(&b),
                    Message::Close(c) => {
                        *how = format!("closed by the app{}", c.map_or(String::new(), |c| format!(": {} {}", c.code, c.reason)));
                        return online;
                    }
                    _ => {}
                }
            }
            Err(Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(e) => {
                *how = format!("while reading: {e}");
                return online;
            }
        }
        if heard.elapsed() > Duration::from_secs(if online { 45 } else { 8 }) {
            *how = "nothing came for too long".into();
            return online;
        }
        if !online {
            continue;
        }
        let r = (|| {
            if pinged.elapsed() > Duration::from_secs(10) {
                pinged = Instant::now();
                put(&mut ws, Message::text("{\"t\":\"ping\"}"))?;
            }
            while let Ok(c) = CMDS.try_receive() {
                // (pictures go ahead of the question they're with)
                while let Some(p) = crate::pics::next_piece() {
                    put(&mut ws, Message::text(p))?;
                }
                command(&mut ws, &mut held, c)?;
            }
            audio_out(&mut ws, &mut held, false)
        })();
        if let Err(e) = r {
            *how = format!("while sending: {e}");
            return online;
        }
    }
}

pub fn start(port: u16, token: String, id: String) {
    net::PORT.store(port, Relaxed);
    net::with(|s| {
        s.link = Link::NoBridge;
        s.ip = Some([127, 0, 0, 1]);
    });
    let _ = std::thread::Builder::new().name("link".into()).spawn(move || {
        let begun = Instant::now();
        loop {
            let mut how = String::new();
            let was_in = session(port, &token, &id, &mut how);
            net::change(|s| s.link = Link::NoBridge);
            // the bridge stopping (or restarting with a new version) closes this too; the next one
            // starts it again
            if was_in || begun.elapsed() > Duration::from_secs(30) {
                GONE.store(true, Relaxed);
                why(&format!("its link to the app ended ({how})"));
                return;
            }
            std::thread::sleep(Duration::from_millis(700));
        }
    });
}
