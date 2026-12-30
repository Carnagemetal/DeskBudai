//! DeskBudai PC bridge (Rust): ESP32 touch display <-> your PC <-> Claude.
//!
//! The device only ever sends button ids and questions. What a button does is
//! defined in deskbot_config.json on the PC. Same protocol and config as the
//! Python bridge, so the two are interchangeable.

#![recursion_limit = "256"]
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use subtle::ConstantTimeEq;
use tokio::{
    net::{TcpListener, TcpStream},
    process::Command,
    sync::mpsc,
    time,
};
use tokio_tungstenite::{
    accept_async_with_config,
    tungstenite::{
        Message,
        protocol::{CloseFrame, WebSocketConfig},
    },
};
use tracing::{info, warn};

mod ai;
mod apps;
mod spotify;
mod steam;
mod switches;
mod taps;
mod local;
mod voicecmd;
mod aim;
mod discord;
mod ha;
mod github;
mod tailscale;
mod tray;
mod studio;
mod extras;
mod day;
mod docs;
mod comfy;
mod may;
mod faces;
mod files;
mod gather;
mod seal;
mod focus;
mod nfc;
mod nfc_tag;
mod breaks;
mod claude_app;
mod httpcap;
mod early;
mod posture;
mod own;
mod doors;
mod downloads;
mod profiles;
mod boards;
mod bots;
#[path = "../deskbot-fw/src/securelink.rs"]
mod securelink;
mod media;
mod meeting;
mod quiet;
mod backup;
mod tv;
mod permit;
mod pics;
mod hooks;
mod mcp;
mod mcp_add;
mod obs;
mod truenas;
mod ollama;
mod parakeet;
mod party;
mod agenda;
mod news;
mod notes;
#[allow(dead_code)] // the bot's own file
#[path = "../deskbot-fw/src/knock.rs"]
mod knock;
#[allow(dead_code)] // and this
#[path = "../deskbot-fw/src/fanfare.rs"]
mod fanfare;
#[path = "../deskbot-fw/src/chimes.rs"]
mod chimes;
mod cheer;
mod sounds;
mod render;
mod routines;
mod taskgroups;
mod codejobs;
mod calls;
mod wakesrv;
mod app;
mod cue;
mod voices;
mod pcaudio;
mod winvoice;
mod aicontrol;
mod icon;
mod keeper;
mod askall;
mod intercom;
mod internet;
mod nonet;
mod peek;
mod marks;
mod intercom_net;
mod links;
mod keyboard;
mod install;
mod provision;
mod setup;
mod update;
mod changelog;
mod usage;
// the bridge itself, in parts (each sees the others through here)
mod config;
mod actions;
mod watch;
mod companions;
mod desk;
mod progress;
mod history;
mod models;
mod sessions;
mod speech;
mod link;
mod login;
mod sign;
use ai::Ai as Claude;
pub(crate) use {actions::*, config::*, link::*, sessions::*, speech::*, watch::*};

const CONFIRM_TTL: Duration = Duration::from_secs(5);
const DEFAULT_SYSTEM: &str = "You are DeskBudai, a small desk companion with a 480x480 touchscreen. \
Answer in at most 60 words, plain text, no markdown, no lists unless asked.";

#[derive(Parser)]
struct Args {
    #[arg(long, default_value = "deskbot_config.json")]
    config: PathBuf,
    /// cli | api | echo (echo = no model, for testing the device)
    #[arg(long)]
    backend: Option<String>,
    #[arg(long)]
    host: Option<String>,
    #[arg(long)]
    port: Option<u16>,
    /// keep the bridge in this console window and show its log here (for testing)
    #[arg(long)]
    console: bool,
}

/// The settings. A damaged file (from a power cut, say) is put aside, and the copy from the save before takes its place.
fn read_config(path: &std::path::Path) -> Result<(Value, Config)> {
    let read = |p: &std::path::Path| -> Result<(Value, Config)> {
        let raw: Value = serde_json::from_str(&std::fs::read_to_string(p).with_context(|| format!("reading {}", p.display()))?).context("parsing config")?;
        let cfg = serde_json::from_value(raw.clone()).context("parsing config")?;
        Ok((raw, cfg))
    };
    let e = match read(path) {
        Ok(r) => return Ok(r),
        Err(e) => e,
    };
    // locked for a moment isn't damaged
    if std::fs::read(path).is_err() {
        return Err(e);
    }
    let Ok(good) = read(&path.with_extension("json.bak")) else { return Err(e) };
    files::aside(path)?;
    files::write(path, &serde_json::to_string_pretty(&good.0)?)?;
    warn!("the settings file was damaged: the copy from the save before is used, and the damaged one is kept beside it as \"unread\"");
    Ok(good)
}

fn main() -> Result<()> {
    switches::take_away();
    start()
}

#[tokio::main]
async fn start() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("hook") => run_hook(std::env::args().nth(2).as_deref()),
        Some("jobhook") => run_job_hook(),
        Some("statusline") => run_statusline(),
        Some("mcp") => return mcp::run(std::env::args().nth(2)).await,
        Some("desktop") => desk::run_window(),
        Some("release-key") => sign::make_key(),
        Some("sign") => sign::sign_file(std::env::args().nth(2)),
        Some("open") => {
            login::at(std::path::Path::new("deskbot_config.json"));
            // the desktop shortcut: open the app, starting the bridge if it isn't running
            let port = std::fs::read_to_string("deskbot_config.json")
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .and_then(|v| v["app"]["port"].as_u64())
                .unwrap_or(8767) as u16;
            app::run_open(port)
        }
        _ => {}
    }
    let args = Args::parse();
    login::at(&args.config);
    let worker = keeper::is_worker();
    keeper::init_logging(&args.config, !worker);
    if !worker {
        // this process only keeps the bridge running; the bridge is a hidden copy of it
        keeper::run(&args.config, args.console);
    }
    files::sweep(&std::env::temp_dir());
    files::sweep(&std::env::temp_dir().join("deskbot-shot"));
    let _ = USAGE_TX.set(tokio::sync::watch::channel(0u64).0);
    // the PC's own settings are the first profile's; from here on, the config is that of the profile in use
    let first = args.config.clone();
    let mut args = args;
    for n in 0.. {
        match profiles::at(&first) {
            Ok(p) => {
                args.config = p;
                break;
            }
            // never the wrong person's settings because of a file that was busy for a moment
            Err(e) if n >= 10 => return Err(e),
            Err(_) => time::sleep(Duration::from_millis(500)).await,
        }
    }
    // (before anything has read the files: what was asked to be put back from a backup)
    backup::put_back(&args.config);
    let first_run = !args.config.exists();
    if first_run {
        // first run: a starter config with a fresh random token; the rest is set up in the app
        let starter = app::starter_config();
        std::fs::write(&args.config, serde_json::to_string_pretty(&starter)?).with_context(|| format!("creating {}", args.config.display()))?;
        info!("created {} with a new token: open the app (tray icon) and go to Setup", args.config.display());
    }
    let (mut raw, mut cfg) = read_config(&args.config)?;
    if args.config != first {
        profiles::share(&first, &mut raw);
        cfg = serde_json::from_value(raw.clone()).context("parsing config")?;
    }
    let mut cfg = cfg.named();
    if let Some(b) = args.backend {
        cfg.claude.backend = b;
    }
    if cfg.token.is_empty() && seal::word_is_locked(&raw["token"]) {
        // there is a token, but Windows won't open it for this account: it's never replaced without being asked, as that
        // would cut the bot off for good. The bot can't connect meanwhile, and Security Posture says what to do
        tracing::error!("the link token is encrypted for another Windows account or PC: it's left as it is, and the bot can't connect until it can be opened or a new one is made in the app");
    } else if cfg.token.is_empty() || cfg.token == "change-me" {
        // a copied example config: make a proper random token and keep it
        let mut raw2 = raw.clone();
        cfg.token = app::new_token();
        raw2["token"] = json!(cfg.token);
        files::write(&args.config, &serde_json::to_string_pretty(&raw2)?).context("saving the new token")?;
        info!("made a new random token in {}", args.config.display());
        raw = raw2;
    }
    let host = args.host.unwrap_or_else(|| cfg.host.clone());
    let port = args.port.unwrap_or(cfg.port);
    let claude = Arc::new(Claude::new());
    {
        let claude = claude.clone();
        tokio::spawn(async move { claude.rest().await });
    }
    let backend = cfg.claude.backend.clone();
    let (app_port, tray) = (cfg.app.port, cfg.app.tray);
    login::ready();
    app::init(args.config.clone(), raw, cfg);
    tokio::spawn(app::serve(app_port));
    nfc::start(claude.clone());
    routines::start(claude.clone());
    taskgroups::start();
    codejobs::start();
    if first_run {
        // a new install: open the app, where the setup wizard starts
        tokio::spawn(async move {
            time::sleep(Duration::from_millis(800)).await;
            app::open_window(app_port);
        });
    }
    if tray {
        tray::start(app_port);
        tokio::spawn(app::refresh_shortcuts());
    }

    desk::PORT.store(port, std::sync::atomic::Ordering::Relaxed);
    gather::load();
    tokio::spawn(desk::watch());
    tokio::spawn(live_usage());
    tokio::spawn(askall::check());
    ollama::wake();
    let _ = PRESENCE_TX.set(tokio::sync::watch::channel(false).0);
    let _ = FRONT_TX.set(tokio::sync::watch::channel(String::new()).0);
    tokio::spawn(front_watch());
    tokio::spawn(playing_watch());
    tokio::spawn(github::watch());
    tokio::spawn(github::milestones());
    tokio::spawn(github::needs_you());
    tokio::spawn(studio::watch());
    tokio::spawn(day::watch());
    tokio::spawn(breaks::watch());
    tokio::spawn(claude_app::watch());
    tokio::spawn(truenas::watch());
    tokio::spawn(render::watch());
    tokio::spawn(agenda::watch());
    tokio::spawn(notes::watch());
    doors::start();
    tokio::spawn(bots::watch());
    tokio::spawn(internet::watch());
    tokio::spawn(quiet::watch());
    tokio::spawn(backup::watch());
    // speech programs left from before an update, which had other settings
    tokio::task::spawn_blocking(|| wakesrv::close(Some(8771)));
    tokio::spawn(calls_watch());
    tokio::spawn(presence_watch());
    tokio::spawn(update::watch());
    tokio::spawn(update::finish_pending());

    let code = Arc::new(Code::new());
    let _ = CODE.set(code.clone());
    tokio::spawn(hook_listener(code.clone()));
    tokio::spawn(app_watcher(code.clone()));
    tokio::spawn(crate::posture::boot_and_watch());
    sounds::watch_sleep();
    apps::warm();
    {
        // refresh the "how long ago" figures and drop old sessions once a minute
        let code = code.clone();
        tokio::spawn(async move {
            loop {
                time::sleep(Duration::from_secs(60)).await;
                code.publish();
            }
        });
    }

    // after a restart from the app, the old bridge may still be letting go of the port
    let mut tries = 0;
    let listener = loop {
        match TcpListener::bind((host.as_str(), port)).await {
            Ok(l) => break l,
            Err(e) if tries < 20 => {
                tries += 1;
                if tries == 1 {
                    warn!("port {port} busy ({e}), retrying");
                }
                time::sleep(Duration::from_millis(500)).await;
            }
            Err(e) => return Err(e.into()),
        }
    };
    info!("bridge listening on ws://{host}:{port} (claude backend: {backend})");
    tokio::spawn(setup::answer_bots(host.to_string(), port));
    tokio::spawn(intercom::watch());
    loop {
        let (stream, _) = listener.accept().await?;
        let (claude, code) = (claude.clone(), code.clone());
        tokio::spawn(async move {
            if let Err(e) = handle(stream, claude, code).await {
                link::warn_seldom("error", format_args!("connection error: {e:#}"));
            }
        });
    }
}

#[cfg(test)]
mod window_tests {
    use super::ai_window;
    fn w(l: &str) -> Option<(String, String, String)> {
        ai_window(l)
    }
    #[test]
    fn finds_each_platform() {
        assert_eq!(w("claude|Trip plan - Claude"), Some(("claude".into(), "Claude app".into(), "Trip plan".into())));
        assert_eq!(w("msedge|Recipe ideas - Claude and 2 more pages - Personal - Microsoft\u{200b} Edge").unwrap().1, "claude.ai");
        assert_eq!(w("ChatGPT|ChatGPT"), Some(("chatgpt".into(), "ChatGPT app".into(), "Open".into())));
        assert_eq!(w("chrome|Holiday packing list - ChatGPT - Google Chrome"), Some(("chatgpt".into(), "chatgpt.com".into(), "Holiday packing list".into())));
        assert_eq!(w("Codex|Codex").unwrap().0, "chatgpt");
        assert_eq!(w("firefox|Grok / X - Mozilla Firefox"), None);
        assert_eq!(w("firefox|Space news | Grok — Mozilla Firefox"), Some(("grok".into(), "grok.com".into(), "Space news".into())));
        assert_eq!(w("chrome|Grok - Google Chrome").unwrap().2, "New chat");
        assert_eq!(w("chrome|Packing list - Google Gemini - Google Chrome"), Some(("gemini".into(), "gemini.google.com".into(), "Packing list".into())));
        assert_eq!(w("msedge|Google Gemini - Personal - Microsoft\u{200b} Edge").unwrap().2, "New chat");
        assert_eq!(w("notepad|ChatGPT notes.txt - Notepad"), None);
        assert_eq!(w("chrome|How Claude Shannon invented information theory - Wikipedia - Google Chrome"), None);
    }
}

#[cfg(test)]
mod lang_tests {
    use super::*;
    #[test]
    fn parts() {
        let p = lang_parts("In French you say <fr>bonjour, ça va?</fr> and in Spanish <es>hola</es>.");
        assert_eq!(p, vec![(None, "In French you say".into(), None), (Some("fr".into()), "bonjour, ça va?".into(), None), (None, "and in Spanish".into(), None), (Some("es".into()), "hola".into(), None), (None, ".".into(), None)]);
        assert_eq!(lang_parts("2 < 3 and <b>bold</b>"), vec![(None, "2 < 3 and <b>bold</b>".into(), None)]);
        assert_eq!(without_lang_tags("Say <de>Guten Tag</de> politely, 2 < 3"), "Say Guten Tag politely, 2 < 3");
        let ja = "Hello is <ja r=\"konnichiwa\">こんにちは</ja> in Japanese.";
        assert_eq!(lang_parts(ja), vec![(None, "Hello is".into(), None), (Some("ja".into()), "こんにちは".into(), Some("konnichiwa".into())), (None, "in Japanese.".into(), None)]);
        assert_eq!(readable("Thank you is ありがとう (arigatou)."), "Thank you is (arigatou).");
        assert_eq!(readable("Café, naïve, Ελλάδα"), "Café, naïve, Ελλάδα");
        assert_eq!(without_lang_tags(ja), "Hello is こんにちは (konnichiwa) in Japanese.");
    }
}

#[cfg(test)]
mod wake_tests {
    use super::find_wake;
    #[test]
    fn default_phrase_still_matches_what_whisper_writes() {
        let p = "Hey Desk bot";
        assert_eq!(find_wake("Hey Deskbot.", p).as_deref(), Some(""));
        assert_eq!(find_wake("Hey desk bot, what's the time?", p).as_deref(), Some("What's the time?"));
        assert_eq!(find_wake("Hey desktop what's the weather", p).as_deref(), Some("What's the weather"));
        assert_eq!(find_wake("Desk but, play music", p).as_deref(), Some("Play music"));
        assert_eq!(find_wake("I left it on the desk, bot", p), None);
    }
    #[test]
    fn other_phrases() {
        assert_eq!(find_wake("Hey Jarvis, lights on", "Hey Jarvis").as_deref(), Some("Lights on"));
        assert_eq!(find_wake("Hey Jarvus.", "Hey Jarvis").as_deref(), Some(""));
        assert_eq!(find_wake("Jarvis what time is it", "Hey Jarvis").as_deref(), Some("What time is it"));
        assert_eq!(find_wake("Tell Jarvis I said hi", "Hey Jarvis"), None);
        assert_eq!(find_wake("Computer, status report", "Computer").as_deref(), Some("Status report"));
        assert_eq!(find_wake("My computer is slow", "Computer"), None);
        assert_eq!(find_wake("OK Robo Buddy what's up", "OK Robo Buddy").as_deref(), Some("What's up"));
        assert_eq!(find_wake("Okay robo buddy", "OK Robo Buddy").as_deref(), Some(""));
        assert_eq!(find_wake("Hey Max", "Hey Max").as_deref(), Some(""));
        assert_eq!(find_wake("Hey Mix", "Hey Max"), None, "short names must match exactly");
    }
}
