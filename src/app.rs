//! The DeskBudai companion app: a small web server on this PC only (127.0.0.1), shown in its own
//! Edge window. It edits the config (pages, buttons, voice), changes the bot's settings live, and
//! builds and installs new bridge and firmware versions.
//!
//! Safety: it listens on 127.0.0.1 only, and every request must name this server as its Host (so a
//! web page can't reach it through a look-alike domain). Changes also need an `X-Deskbot` header,
//! which a web page on another site can't add without this server's permission (it never gives it).
//! The token in the config is never sent to the page.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex, OnceLock, RwLock},
    time::Duration,
};

use anyhow::{Context, Result, anyhow, bail};
use axum::{
    Json, Router,
    extract::Request,
    http::{Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response, Sse, sse::Event},
    routing::{get, post},
};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
    sync::{broadcast, mpsc},
    time,
};
use tokio_stream::{StreamExt as _, wrappers::BroadcastStream};
use tokio_tungstenite::tungstenite::Message;
use tracing::{info, warn};

use crate::boards::Kind;
use crate::Config;

mod hub_impl;
mod layouts;
mod server;
mod jobs;
mod shell;
mod ai_routes;
mod setup_routes;
pub(crate) use layouts::*;
pub(crate) use server::*;
pub(crate) use jobs::*;
pub(crate) use shell::*;
pub(crate) use ai_routes::*;
pub(crate) use setup_routes::*;

// the app's page, built into the bridge: its layout, styles and two scripts
const PAGE: &str = include_str!("web/index.html");
const CSS: &str = include_str!("web/app.css");
/// the new design, while its beta switch is on
const FRESH: &str = include_str!("web/fresh.css");
const JS: &str = include_str!("web/app.js");
const PROGRAMS_JS: &str = include_str!("web/programs.js");
const CALENDAR_JS: &str = include_str!("web/calendar.js");
const NOTES_JS: &str = include_str!("web/notes.js");
const LAYOUT_JS: &str = include_str!("web/layout.js");
const LOCAL_JS: &str = include_str!("web/local.js");
const SUBTABS_JS: &str = include_str!("web/subtabs.js");
const NFC_JS: &str = include_str!("web/nfc.js");
const KEYBOARD_JS: &str = include_str!("web/keyboard.js");
const SOUNDS_JS: &str = include_str!("web/sounds.js");
const ASKALL_JS: &str = include_str!("web/askall.js");
const PICTURES_JS: &str = include_str!("web/pictures.js");
const AISETUP_JS: &str = include_str!("web/aisetup.js");
const ROUTINES_JS: &str = include_str!("web/routines.js");
const VIEW_JS: &str = include_str!("web/view.js");
/// The advanced features that can be shown in Basic, and the warnings there are (both as view.js names them).
const VIEW_EXTRAS: &[&str] = &["cc", "allow", "github", "mcp", "ha", "nas", "tail", "nfc", "routines", "rooms", "who", "aieach", "idle", "companions", "links", "taskgroups", "alerts", "intercom"];
const VIEW_WARNINGS: &[&str] = &["pc", "mcp", "allow", "ha", "bots", "routines", "keyboard"];

/// A fingerprint of this page, so an open window knows when a rebuilt bridge serves a newer one.
fn page_id() -> String {
    static ID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ID.get_or_init(|| {
        // FNV-1a
        let h = PAGE.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        format!("{h:016x}")
    })
    .clone()
}

/// The icons the firmware can draw (ui.rs ICONS).
pub const ICONS: [&str; 39] = [
    "lock", "snip", "desk", "web", "restart", "power", "sum", "info", "fix", "lang", "bug", "new", "play", "prev", "next", "mute", "vol-", "vol+", "mic", "timer", "clip", "screen", "dark", "audio", "music", "stop", "folder", "tasks", "swap", "emoji", "ai", "look",
    "left", "right", "gear", "heart", "shuffle", "repeat", "search",
];

type Map = serde_json::Map<String, Value>;

/// A bot that's connected: which one it is (by its key), its outgoing queue, and what it last said about itself.
struct Board {
    n: u64,
    id: String,
    tx: mpsc::UnboundedSender<Message>,
    /// ends the link from this side, whatever the bot does
    over: tokio::sync::watch::Sender<bool>,
    peer: String,
    sealed: bool,
    since: std::time::Instant,
    /// its settings and version, with its own stats under "sys"
    settings: Value,
    /// a timer is running on it until then
    timer: Option<std::time::Instant>,
}
impl Board {
    /// End it: ask the bot to close, and stop reading from it at once.
    fn end(&self) {
        let _ = self.tx.send(Message::Close(None));
        let _ = self.over.send(true);
    }
    /// Give it this, if it may have it.
    fn send(&mut self, v: &Value) -> bool {
        if !crate::bots::live(&self.id).is_some_and(|b| crate::bots::may_have(&b, v)) {
            return false;
        }
        // (dealt with: it isn't to be heard somewhere else instead)
        if !crate::quiet::lets(&self.id, v) {
            return true;
        }
        if v["t"] == "timer" {
            self.timer = v["secs"].as_u64().filter(|s| *s > 0).map(|s| std::time::Instant::now() + Duration::from_secs(s));
        }
        self.tx.send(Message::text(v.to_string())).is_ok()
    }
}
/// The first bot, or while it's away the next one there.
fn lead(l: &[Board]) -> Option<&Board> {
    l.iter().find(|b| b.id == crate::bots::MAIN).or(l.first())
}

/// A Companion that's connected: which (companions.rs), its connection, and where its messages go.
struct Desk {
    id: String,
    n: u64,
    tx: mpsc::UnboundedSender<Message>,
}
/// What every Companion gets when there are several, to look and work alike. Anything else is for one of them: the one it
/// was asked on, or the main one.
const EVERY_DESK: [&str; 14] = ["set", "layout", "pages", "idle", "studio", "meeting", "focus", "presence", "np", "upgrade", "call", "board", "bot_mic", "usage"];

pub struct Hub {
    path: PathBuf,
    /// the config file as JSON, so saving keeps every field this code doesn't know about
    pub(crate) raw: Mutex<Value>,
    cfg: RwLock<Arc<Config>>,
    /// the bots that are connected, one connection each
    boards: Mutex<Vec<Board>>,
    /// the Companions that are connected, beside (or instead of) the board, and each one's size and switches
    desks: Mutex<Vec<Desk>>,
    desk_state: Mutex<std::collections::HashMap<String, Value>>,
    /// news for the app window: log lines, job progress, the bot coming and going
    events: broadcast::Sender<String>,
    /// the build or update that is running, if any
    job: Mutex<Option<String>>,
    /// the last update check, for the Update card
    pub(crate) update: Mutex<Option<Value>>,
    /// replies from the bot that's being updated wirelessly
    ota: Mutex<Option<(String, mpsc::UnboundedSender<Value>)>>,
    pub app_port: u16,
    /// API keys (anthropic, openai, xai), kept in deskbot_keys.json next to the config
    keys: Mutex<Option<Map>>,
    keys_path: PathBuf,
    /// apps that were in front lately (newest first), for picking one for a page
    recent: Mutex<Vec<(String, String)>>,
}

pub(crate) static HUB: OnceLock<Hub> = OnceLock::new();

/// The connected bot reads typed binary messages (it says so in its hello).
pub static BOT_TYPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Binary data for the bot. Kinds: 1 speech, 3 update piece, 4 listening sound, 5 follow-up sound,
/// 6 album art. A bot that reads typed messages gets an ordinary binary message with the kind as its
/// first byte; older firmware gets the kind as the frame's own type (speech as plain binary).
pub fn bin_msg(kind: u8, data: Vec<u8>) -> Message {
    use tokio_tungstenite::tungstenite::protocol::frame::{
        Frame,
        coding::{Data, OpCode},
    };
    if BOT_TYPED.load(std::sync::atomic::Ordering::Relaxed) {
        let mut v = Vec::with_capacity(data.len() + 1);
        v.push(kind);
        v.extend_from_slice(&data);
        Message::binary(v)
    } else if kind == 1 {
        Message::binary(data)
    } else {
        Message::Frame(Frame::message(data, OpCode::Data(Data::Reserved(kind)), true))
    }
}

/// What the desktop DeskBudai should get of a message for the bots. `board`: a board got it too, so
/// the settings that are its own (volume, brightness) aren't the desktop one's; the look is shared.
/// Listening for the wake word is only ever switched on there, as it keeps the PC's microphone on.
fn for_desk(v: &Value, board: bool) -> Option<Value> {
    match v["t"].as_str().unwrap_or("") {
        "route" | "net_set" | "net_forget" | "ota_begin" | "ota_end" | "ota_abort" => None,
        "set" => {
            let mut m = v.as_object()?.clone();
            for k in ["wake_word", "screen_off"] {
                m.remove(k);
            }
            if board {
                for k in ["volume", "brightness", "cues", "motion"] {
                    m.remove(k);
                }
            }
            (m.len() > 1).then_some(Value::Object(m))
        }
        _ => Some(v.clone()),
    }
}

pub fn hub() -> &'static Hub {
    HUB.get().expect("hub not set up")
}

pub fn init(path: PathBuf, raw: Value, cfg: Config) -> &'static Hub {
    let app_port = cfg.app.port;
    let keys_path = path.with_file_name("deskbot_keys.json");
    let _ = HUB.set(Hub {
        keys: Mutex::new(None),
        keys_path,
        path,
        desks: Mutex::new(Vec::new()),
        desk_state: Default::default(),
        raw: Mutex::new(raw),
        cfg: RwLock::new(Arc::new(cfg)),
        boards: Mutex::new(Vec::new()),
        events: broadcast::channel(512).0,
        job: Mutex::new(None),
        update: Mutex::new(None),
        recent: Mutex::new(Vec::new()),
        ota: Mutex::new(None),
        app_port,
    });
    hub()
}
