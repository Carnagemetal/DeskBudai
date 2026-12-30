//! The Windows Companion (the desktop DeskBudai): the bot in a window on this PC (the desktop/ crate). The bridge starts it as
//! a second copy of this program, so a problem in one can't stop the other, and it connects back
//! like a board does. This keeps it running while it's switched on in the app.

use super::*;
use std::sync::{Mutex, atomic::Ordering::Relaxed};

/// Look again now: it was switched on or off.
static POKE: tokio::sync::Notify = tokio::sync::Notify::const_new();
/// The bridge's port for bots, as it was started with.
pub(crate) static PORT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

/// It opens a window, which so far is made for Windows only.
pub(crate) const SUPPORTED: bool = cfg!(windows);

/// `deskbot-bridge desktop --config <file> --port <n>`: the window itself. Never returns.
pub(crate) fn run_window() -> ! {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let path = PathBuf::from(arg("--config").unwrap_or_else(|| "deskbot_config.json".into()));
    let raw: Value = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let port = arg("--port").and_then(|p| p.parse().ok()).or_else(|| raw["port"].as_u64().map(|p| p as u16)).unwrap_or(8765);
    let id = arg("--id").filter(|i| crate::companions::is(i)).unwrap_or_else(|| crate::bots::DESK.into());
    let r = deskbudai_desktop::run(deskbudai_desktop::Opts {
        port,
        token: crate::seal::open_word(raw["token"].as_str().unwrap_or("")),
        state: path.with_file_name(crate::companions::file("desktop", &id)),
        chats: path.with_file_name(crate::companions::file("chats", &id)),
        group_chats: path.with_file_name(crate::companions::file("chats_group", &id)),
        nth: arg("--nth").and_then(|n| n.parse().ok()).unwrap_or(0),
        seat: arg("--at").and_then(|t| crate::gather::read_seat(&t)),
        id,
    });
    if let Err(e) = r {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
    std::process::exit(0);
}

/// Something changed in the app (or in its own menu).
pub(crate) fn poke() {
    POKE.notify_one();
}

fn start(id: &str, nth: usize) -> Result<tokio::process::Child> {
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg("desktop").arg("--config").arg(app::hub().config_path()).arg("--port").arg(PORT.load(Relaxed).to_string());
    if id != crate::bots::DESK {
        cmd.arg("--id").arg(id).arg("--nth").arg(nth.to_string());
    }
    // (they were showing an update together: it opens where it was for that)
    if let Some(at) = crate::gather::seat(id) {
        cmd.arg("--at").arg(at);
    }
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // no console window of its own
    let mut child = cmd.spawn()?;
    if let Some(err) = child.stderr.take() {
        // what it has to say goes in the bridge's log
        tokio::spawn(async move {
            use tokio::io::AsyncBufReadExt;
            let mut lines = tokio::io::BufReader::new(err).lines();
            while let Ok(Some(l)) = lines.next_line().await {
                warn!("Windows Companion: {l}");
            }
        });
    }
    Ok(child)
}

/// One Companion, as it's kept running.
#[derive(Default)]
struct Kept {
    child: Option<tokio::process::Child>,
    ends: Vec<Instant>,
    off_since: Option<Instant>,
}

/// The bridge is stopping and has told the Companions to close: one that does isn't started again.
pub(crate) static STOPPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Keep them running while they're switched on.
pub(crate) async fn watch() {
    let mut all: std::collections::HashMap<String, Kept> = Default::default();
    loop {
        tokio::select! {
            _ = POKE.notified() => all.values_mut().for_each(|k| k.ends.clear()),
            _ = time::sleep(Duration::from_secs(2)) => {}
        }
        let want = if SUPPORTED && !crate::profiles::out() { crate::companions::on(&app::hub().cfg()) } else { vec![] };
        for id in &want {
            all.entry(id.clone()).or_default();
        }
        for (id, k) in &mut all {
            let on = want.contains(id);
            if let Some(Ok(Some(status))) = k.child.as_mut().map(|c| c.try_wait()) {
                k.child = None;
                if on {
                    k.ends.retain(|t| t.elapsed() < Duration::from_secs(120));
                    k.ends.push(Instant::now());
                    warn!("the Windows Companion closed ({status}){}", if k.ends.len() < 5 { ", starting it again" } else { " 5 times in 2 minutes: leaving it off until it's switched on again" });
                }
            }
            if on {
                k.off_since = None;
            } else if let Some(c) = k.child.as_mut() {
                // asked to close; it may count sheep first (10 s at half speed). If it hasn't by then, end it
                app::hub().send_desk_to(id, json!({"t": "desk_set", "quit": true}));
                if k.off_since.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(15) {
                    let _ = c.start_kill();
                }
            }
        }
        all.retain(|id, k| k.child.is_some() || want.contains(id));
        // in their order: the main one opens first
        for (nth, id) in want.iter().enumerate() {
            let Some(k) = all.get_mut(id).filter(|k| k.child.is_none() && k.ends.len() < 5) else { continue };
            if !crate::profiles::here() || crate::backup::leaving() || STOPPING.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            match start(id, nth) {
                Ok(c) => {
                    info!("Windows Companion started");
                    k.child = Some(c);
                    time::sleep(Duration::from_millis(if want.len() > 1 { 350 } else { 0 })).await;
                }
                Err(e) => {
                    warn!("can't start the Windows Companion: {e:#}");
                    k.ends.push(Instant::now());
                }
            }
        }
    }
}

// ---- the app's own update, on the companion: the bot's animation, while it comes in and once it's done ----

/// The version the app was updated from, and when it started again: waiting for the companion to come back.
static WAS: Mutex<Option<(String, Instant)>> = Mutex::new(None);
/// The companion has shown off this version already.
static SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// When the companion was last told to show off the app's own update, which the bot has no part in.
static ALONE: Mutex<Option<Instant>> = Mutex::new(None);
/// Sound `c` from the companion goes with that, so the bot isn't playing it too. (Asked once.)
pub(crate) fn alone(c: u64) -> bool {
    matches!(c, 10 | 13 | 14) && ALONE.lock().unwrap().take().is_some_and(|t| t.elapsed() < Duration::from_secs(30))
}

/// It's told to now.
pub(crate) fn let_alone() {
    *ALONE.lock().unwrap() = Some(Instant::now());
}

/// An update to the app that's under way, showing on the companion for as long as this is kept.
pub(crate) struct Coming {
    ticks: tokio::task::JoinHandle<()>,
    style: u8,
    done: bool,
}
impl Coming {
    /// To version `to`; it usually takes `usual` seconds.
    pub(crate) fn new(to: &str, usual: f32) -> Self {
        let style = app::hub().cfg().party.upgrade_style_for(to);
        let (begun, to) = (Instant::now(), to.to_string());
        let ticks = tokio::spawn(async move {
            // several of them show it together, if they can
            crate::gather::begin(&to).await;
            loop {
                let pct = (progress::likely(begun.elapsed().as_secs_f32(), usual) * 100.0) as u8;
                if crate::gather::coming() {
                    crate::gather::pct(pct);
                } else {
                    app::hub().send_desk(json!({"t": "app_update", "pct": pct, "upgrade": style}));
                }
                time::sleep(Duration::from_secs(1)).await;
            }
        });
        Self { ticks, style, done: false }
    }
    /// It's all there: that stays up until the companion closes to start again with the app.
    pub(crate) fn done(mut self) {
        self.done = true;
    }
}
impl Drop for Coming {
    fn drop(&mut self) {
        self.ticks.abort();
        if self.done && crate::gather::coming() {
            return crate::gather::done();
        }
        crate::gather::failed();
        app::hub().send_desk(json!({"t": "app_update", "pct": self.done.then_some(100), "upgrade": self.style}));
    }
}

/// The app has been updated from version `was` and has started again.
pub(crate) fn updated_from(was: &str) {
    if was != env!("CARGO_PKG_VERSION") && update::parse_version(was).is_some() {
        *WAS.lock().unwrap() = Some((was.into(), Instant::now()));
    }
}

/// The companion is back: after an update, it shows it off. (Not if it's only switched on much later.)
pub(crate) fn back() {
    // several of them were showing it together: they carry on with that once they're all here
    if crate::gather::back(|was| {
        let_alone();
        show_off(was);
    }) {
        WAS.lock().unwrap().take();
        SHOWN.store(true, Relaxed);
        return;
    }
    let Some((was, _)) = WAS.lock().unwrap().take().filter(|(_, t)| t.elapsed() < Duration::from_secs(600)) else { return };
    SHOWN.store(true, Relaxed);
    tokio::spawn(async move {
        time::sleep(Duration::from_millis(2500)).await; // once its window is there
        let_alone();
        show_off(&was);
    });
}

/// The bot is on firmware `v` now: the companion shows that too, unless it has just done so for the app.
pub(crate) fn bot_updated(v: &str, was: &str) {
    if v != env!("CARGO_PKG_VERSION") || !SHOWN.load(Relaxed) {
        show_off(was);
    }
}

fn show_off(was: &str) {
    app::hub().send_desk(json!({"t": "updated", "from": was, "upgrade": app::hub().cfg().party.upgrade_style()}));
}

/// The settings as the desktop DeskBudai's connection sees them: everything it says and plays comes
/// out of this PC's speakers (it has none of its own), at its own volume.
pub(crate) fn cfg_for(cfg: Arc<Config>, volume: u8, id: &str) -> Arc<Config> {
    let mut c = cfg.for_desk();
    crate::companions::cfg_for(id, &mut c);
    c.voice.output = "pc".into();
    // the volume buttons go by ear: half way sounds about half as loud
    let v = volume.min(100) as f32 / 100.0;
    c.voice.pc_volume *= v * v;
    Arc::new(c)
}

/// A binary message as the desktop one reads it (a kind byte, then the data), whatever form the
/// board connected at the moment needs.
pub(crate) fn typed(m: Message) -> Message {
    use tokio_tungstenite::tungstenite::protocol::frame::coding::{Data, OpCode};
    match m {
        Message::Frame(f) => {
            let OpCode::Data(Data::Reserved(k)) = f.header().opcode else { return Message::Frame(f) };
            let mut v = vec![k];
            v.extend_from_slice(f.payload());
            Message::binary(v)
        }
        // the older form sends speech as it is
        Message::Binary(b) if !app::BOT_TYPED.load(Relaxed) => {
            let mut v = vec![1u8];
            v.extend_from_slice(&b);
            Message::binary(v)
        }
        m => m,
    }
}

/// How long the bot gives the Windows Companion to claim the wake word they both heard.
pub(crate) const COMPANION_FIRST: Duration = Duration::from_millis(500);

/// The wake word was just heard by bot `conn`. False if another bot on the desk heard the same
/// words a moment ago: that one answers. (Between bots `bots::Hearing` decides; this is between them and the Companion.)
pub(crate) fn first_to_hear(conn: u64, desk: bool) -> bool {
    static LAST: Mutex<Option<(Instant, u64, bool)>> = Mutex::new(None);
    let mut l = LAST.lock().unwrap();
    if l.is_some_and(|(t, c, d)| c != conn && (d || desk) && t.elapsed() < Duration::from_secs(4)) {
        return false;
    }
    *l = Some((Instant::now(), conn, desk));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_answers() {
        assert!(first_to_hear(1, false));
        assert!(first_to_hear(1, false));
        assert!(!first_to_hear(2, true));
        assert!(first_to_hear(3, false), "another room");
    }
    #[test]
    fn one_of_the_three() {
        // a random one is the same while it comes in and afterwards
        let p = config::PartyCfg { upgrade: "surprise".into(), ..Default::default() };
        assert_eq!(p.upgrade_style_for(env!("CARGO_PKG_VERSION")), p.upgrade_style());
    }
    #[test]
    fn plays_on_the_pc() {
        let c: Config = serde_json::from_value(json!({"token": "x", "pages": [], "voice": {"pc_volume": 1.0}})).unwrap();
        let d = cfg_for(Arc::new(c), 50, "desk");
        assert_eq!((d.voice.route("speech"), d.voice.route("listen"), d.voice.route("alerts")), ("pc", "pc", "pc"));
        assert!((d.voice.pc_volume - 0.25).abs() < 1e-6);
    }
}
