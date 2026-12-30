//! The connection to the bot: its messages, and what the bridge sends back.

use super::*;
use crate::companions::Goes;
use crate::taps::Does;

/// Only this PC (loopback) or a private home-network address may reach the bot link.
/// A public or routed address is turned away before the WebSocket handshake.
pub(crate) fn allowed_peer(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        std::net::IpAddr::V6(v6) => {
            v6.is_loopback()
                || (v6.segments()[0] & 0xfe00) == 0xfc00 // unique-local  fc00::/7
                || (v6.segments()[0] & 0xffc0) == 0xfe80 // link-local    fe80::/10
                || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback() || v4.is_private() || v4.is_link_local())
        }
    }
}

/// Connections turned away since the start for coming from outside the home network.
pub(crate) static TURNED_AWAY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

static SEEN: std::sync::Mutex<Vec<(String, std::net::IpAddr)>> = std::sync::Mutex::new(Vec::new());
/// The bot that has connected from this address since the start.
pub(crate) fn bot_was_at(ip: &str) -> Option<String> {
    SEEN.lock().unwrap().iter().rev().find(|(_, a)| a.to_canonical().to_string() == ip).map(|(b, _)| b.clone())
}
/// Warn on the PC the first time a second, different device joins with the same bot's key this run.
/// The real bot reconnecting from the same address does not warn.
fn note_new_device(id: &str, ip: std::net::IpAddr) {
    let mut seen = SEEN.lock().unwrap();
    let new = !seen.iter().any(|(b, a)| b == id && *a == ip);
    if new && seen.iter().any(|(b, _)| b == id) {
        warn!("a different device joined the bot link with the {id} bot's key: {ip}");
        crate::extras::tell(
            &format!("A different device just joined the bot link ({ip}). If that isn't your bot, switch Allow or Deny off and make a new token."),
            "wary",
            true,
        );
    }
    if new {
        seen.push((id.into(), ip));
    }
}

/// Connections that haven't shown they know the token yet. Each has a few seconds, and only so many wait at once, so a
/// device that opens them and says nothing can't use the bridge up. This PC itself isn't counted.
struct Waiting(std::net::IpAddr);
static WAITING: std::sync::Mutex<Vec<std::net::IpAddr>> = std::sync::Mutex::new(Vec::new());
const WAITING_EACH: usize = 4;
const WAITING_ALL: usize = 64;
impl Waiting {
    fn start(ip: std::net::IpAddr) -> Option<Waiting> {
        let mut w = WAITING.lock().unwrap();
        if !ip.is_loopback() {
            if w.len() >= WAITING_ALL || w.iter().filter(|x| **x == ip).count() >= WAITING_EACH {
                return None;
            }
            w.push(ip);
        }
        Some(Waiting(ip))
    }
}
impl Drop for Waiting {
    fn drop(&mut self) {
        let mut w = WAITING.lock().unwrap();
        if let Some(i) = w.iter().position(|x| *x == self.0) {
            w.swap_remove(i);
        }
    }
}

/// Say something in the log at most once a minute for each `what` (a kind of trouble, and who has it), so a device that keeps
/// trying can't fill it, or keep what another one has to say out of it.
pub(crate) fn warn_seldom(what: &str, text: std::fmt::Arguments) {
    static LAST: std::sync::Mutex<Vec<(String, Instant)>> = std::sync::Mutex::new(Vec::new());
    let mut last = LAST.lock().unwrap();
    last.retain(|(_, t)| t.elapsed() < Duration::from_secs(60));
    if last.len() < 100 && !last.iter().any(|(w, _)| w == what) {
        last.push((what.into(), Instant::now()));
        warn!("{text}");
    }
}

// -------------------------------------------------------------- protocol ---

pub(crate) fn public_pages(cfg: &Config) -> Value {
    json!(cfg.pages.iter().map(|p| json!({"title": p.title, "buttons": public_buttons(&p.buttons, 0, false)})).collect::<Vec<_>>())
}

/// Buttons as the bot sees them; a folder carries its own buttons (folders go 3 deep at most). `keys`: with what each one
/// types in Keyboard Mode.
pub(crate) fn public_buttons(list: &[Button], depth: usize, keys: bool) -> Value {
    json!(list.iter().take(6).map(|b| match &b.action.kind {
        Action::Folder { buttons } if depth < 4 => json!({
            "id": b.id, "label": b.label, "icon": b.icon, "confirm": false, "folder": true, "buttons": public_buttons(buttons, depth + 1, keys)
        }),
        a => {
            let mut v = json!({"id": b.id, "label": b.label, "icon": b.icon, "confirm": b.action.needs_confirm()});
            let typed = if keys { crate::keyboard::typed(a) } else { String::new() };
            if !typed.is_empty() {
                v["keys"] = json!(typed);
            }
            v
        }
    }).collect::<Vec<_>>())
}

/// A button by its id, on any page or inside any folder.
pub(crate) fn find_button<'a>(pages: impl IntoIterator<Item = &'a Page>, id: &str) -> Option<&'a Button> {
    fn walk<'a>(list: &'a [Button], id: &str) -> Option<&'a Button> {
        list.iter().find_map(|b| {
            if b.id == id {
                Some(b)
            } else if let Action::Folder { buttons } = &b.action.kind {
                walk(buttons, id)
            } else {
                None
            }
        })
    }
    pages.into_iter().find_map(|p| walk(&p.buttons, id))
}

pub(crate) static CONN_N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Quiet hours may keep answers to the screen.
fn answers_heard(out: &mpsc::UnboundedSender<Message>) -> bool {
    app::hub().whose(out).is_none_or(|id| crate::quiet::heard(&id, "ask"))
}

/// Speak an answer through the bot, cutting off the one before.
pub(crate) fn say(speaking: &mut Option<tokio::task::JoinHandle<()>>, cfg: &Arc<Config>, out: &mpsc::UnboundedSender<Message>, text: String) {
    if let Some(t) = speaking.take() {
        pcaudio::stop();
        t.abort();
    }
    if !answers_heard(out) {
        return;
    }
    *speaking = Some(tokio::spawn(speak(cfg.clone(), out.clone(), text)));
}

/// The board's microphone, listening for the Windows Companion.
pub(crate) enum Mic {
    Start(u32),
    Pcm(Vec<u8>),
    End,
    /// the question came in the same breath as the wake word, or was passed on by another Companion (true: it was typed there)
    Ask(String, bool, pics::Shown),
    /// "Stop", said to this one by its id ("": to whichever is busy), wherever it was heard
    Stop(String),
}
/// The way to each Companion that's connected, by which it is.
static DESKS: std::sync::Mutex<Vec<(u64, String, mpsc::UnboundedSender<Mic>)>> = std::sync::Mutex::new(Vec::new());
/// The one the board was asked to listen for. None: the one that leads.
static LENT_TO: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
/// When the board was last asked to listen for the companion.
static ASKED: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

fn to_desk(id: &str, m: Mic) -> bool {
    DESKS.lock().unwrap().iter().find(|d| d.1 == id).is_some_and(|d| d.2.send(m).is_ok())
}
/// Stop this Companion thinking or talking ("": all of them). In a group, the one with the shared box sees to it.
fn halt(id: &str) {
    if id.is_empty() {
        DESKS.lock().unwrap().iter().for_each(|d| _ = d.2.send(Mic::Stop(String::new())));
    } else {
        to_desk(&crate::companions::host_of(id).unwrap_or_else(|| id.into()), Mic::Stop(id.into()));
    }
}
fn to_companion(m: Mic) -> bool {
    let to = LENT_TO.lock().unwrap().clone().filter(|id| DESKS.lock().unwrap().iter().any(|d| d.1 == *id));
    to.or_else(|| app::hub().box_desk()).is_some_and(|id| to_desk(&id, m))
}
/// Have the board listen. `now`: straight away, without the pause that follows the wake word.
fn board_listen(now: bool, who: Option<String>) {
    if !app::hub().lends_mic() {
        return;
    }
    *ASKED.lock().unwrap() = Some(Instant::now());
    *LENT_TO.lock().unwrap() = who;
    app::hub().send_mic(json!({"t": "wake", "listen": true, "now": now}));
}

/// Those that are recording what's said now: which link, whether it's a Companion, whether it's only the moment after an answer
/// for a follow-up, and the way to it.
struct Recording(u64, bool, bool, Box<dyn Fn(Value) + Send>);
static RECORDING: std::sync::Mutex<Vec<Recording>> = std::sync::Mutex::new(Vec::new());
/// One starts to listen. Someone who talks to one of them isn't talking to another that's only waiting for a follow-up, so that
/// one stops: else both show "!" and "?" and answer the same words. (Between bots it's left alone: they may be rooms apart.)
fn starts(conn: u64, desk: bool, followup: bool, send: impl Fn(Value) + Send + 'static) {
    let stop = || json!({"t": "stop_listening"});
    let mut l = RECORDING.lock().unwrap();
    l.retain(|r| r.0 != conn);
    let near = |r: &&Recording| desk || r.1;
    if !followup {
        l.iter().filter(near).filter(|r| r.2).for_each(|r| (r.3)(stop()));
    } else if l.iter().filter(near).any(|r| !r.2) {
        send(stop());
    }
    l.push(Recording(conn, desk, followup, Box::new(send)));
}
fn ends(conn: u64) {
    RECORDING.lock().unwrap().retain(|r| r.0 != conn);
}

/// An answer on its way to one bot: shown as it's written (if the bot can do that), and read out a
/// sentence at a time.
struct Live {
    send: Box<dyn Fn(Value) + Send + Sync>,
    /// the bot can show an answer that's still growing
    grows: bool,
    asked: String,
    say: Option<mpsc::UnboundedSender<String>>,
    /// it shows the steps on the way to the answer
    steps: bool,
    /// it can show several AIs' answers one by one
    all: bool,
    most: usize,
    began: Instant,
    st: std::sync::Mutex<LiveState>,
}
#[derive(Default)]
struct LiveState {
    raw: String,
    /// how much of the text has gone to be spoken
    spoken: usize,
    shown: bool,
    sent: Option<Instant>,
    first: Option<f32>,
    thought: String,
    thought_sent: Option<Instant>,
    /// see ai::Piece::Quiet
    quiet: bool,
    /// several AIs answered (see askall.rs): it has been shown and said along the way
    many: bool,
}
impl Live {
    fn quoted(&self, t: &str) -> String {
        format!("\u{201c}{}\u{201d}\n\n{}", self.asked, without_lang_tags(t))
    }
    fn show(&self, st: &mut LiveState, t: &str) {
        let kind = if st.shown { "reply_more" } else { "reply" };
        st.shown = true;
        st.sent = Some(Instant::now());
        (self.send)(json!({"t": kind, "text": self.quoted(t)}));
    }
    fn step(&self, t: &str) {
        if self.steps {
            (self.send)(json!({"t": "step", "text": t}));
        }
    }
    fn hear(&self, p: ai::Piece) {
        match p {
            ai::Piece::Quiet => self.st.lock().unwrap().quiet = true,
            ai::Piece::Text(t) => self.more(t),
            // (who was left out, before the answers)
            ai::Piece::All(m) if m["t"] == "pic_out" => {
                if self.steps {
                    (self.send)(m);
                }
            }
            ai::Piece::All(m) => {
                self.st.lock().unwrap().many = true;
                if self.all {
                    (self.send)(m);
                }
            }
            ai::Piece::Say(t) => {
                if let Some(say) = &self.say {
                    let _ = say.send(t);
                }
            }
            ai::Piece::By(t) => {
                // (only the Companion shows it)
                if self.steps {
                    (self.send)(json!({"t": "by", "text": t}));
                }
            }
            ai::Piece::Ask(_) => {} // (see converse)
            ai::Piece::Step(t) => self.step(&t),
            ai::Piece::Thinking => self.step("Thinking it over"),
            ai::Piece::Thought(t) => {
                let mut st = self.st.lock().unwrap();
                st.thought.push_str(t);
                if self.steps && st.thought_sent.is_none_or(|s| s.elapsed() > Duration::from_millis(150)) {
                    self.thoughts(&mut st);
                }
            }
        }
    }
    fn thoughts(&self, st: &mut LiveState) {
        st.thought_sent = Some(Instant::now());
        let t: String = st.thought.chars().take(6000).collect();
        (self.send)(json!({"t": "thought", "text": t}));
    }
    fn more(&self, piece: &str) {
        let mut st = self.st.lock().unwrap();
        if st.first.is_none() {
            st.first = Some(self.began.elapsed().as_secs_f32());
            if self.steps && !st.thought.is_empty() {
                self.thoughts(&mut st); // the last of them
            }
            self.step("Writing the answer");
        }
        st.raw.push_str(piece);
        // the AI's instructions to the bot come last and aren't part of the answer; a tag that's still
        // being written waits for its end
        let mut t = st.raw.split("[[").next().unwrap_or("").trim_end_matches('[').to_string();
        if let Some(i) = t.rfind('<').filter(|&i| !t[i..].contains('>') && t.len() - i < 80) {
            t.truncate(i);
        }
        if t.trim().is_empty() || t.chars().count() > self.most {
            return;
        }
        if let Some(say) = &self.say {
            let first = st.spoken == 0;
            if let Some(n) = sentence_end(&t[st.spoken..], first) {
                let _ = say.send(t[st.spoken..st.spoken + n].to_string());
                st.spoken += n;
            }
        }
        if self.grows && st.sent.is_none_or(|s| s.elapsed() > Duration::from_millis(100)) {
            self.show(&mut st, t.trim_end());
        }
    }
    /// The whole answer is in: show it as it should stay, and say what hasn't been said.
    fn done(self, answer: &str) {
        let mut st = self.st.lock().unwrap();
        if st.quiet {
            // a passing note instead of an answer card
            (self.send)(json!({"t": "toast", "text": answer}));
            return;
        }
        if st.many {
            if !self.all {
                self.show(&mut st, answer);
            }
            return;
        }
        self.show(&mut st, answer);
        if let Some(say) = &self.say {
            let written: String = st.raw.split("[[").next().unwrap_or("").chars().take(self.most).collect();
            // (the answer is the text as written, with the ends trimmed and long ones cut short)
            let rest = if st.spoken == 0 { answer } else { written.get(st.spoken..).unwrap_or("") };
            if !rest.trim().is_empty() {
                let _ = say.send(rest.to_string());
            }
        }
        if let Some(f) = st.first {
            info!("answer: first words after {f:.1} s, finished after {:.1} s", self.began.elapsed().as_secs_f32());
        }
    }
}

/// How long a bot may say nothing (its pings come every 10 s) before it's taken as gone, and the same in the middle of an update.
const SILENT: Duration = Duration::from_secs(25);
const SILENT_UPDATING: Duration = Duration::from_secs(90);
/// What came in next, for one bot's connection.
enum In {
    Frame(Message),
    Mic(Mic),
    Gone,
}
struct Inbox {
    /// when anything last came from a bot: it says something every 10 s, so a long silence means it's gone (switched off or
    /// out of reach, which nothing else tells). None: a Companion, on this PC.
    heard: Option<time::Instant>,
    rx: futures_util::stream::SplitStream<tokio_tungstenite::WebSocketStream<TcpStream>>,
    mic: mpsc::UnboundedReceiver<Mic>,
    /// when the link is encrypted, this opens each app frame; None on a legacy plaintext link
    opener: Option<crate::securelink::Opener>,
    /// what came in while an answer was being worked on, to be dealt with after it
    later: std::collections::VecDeque<In>,
    /// this side has ended the link (the bot was blocked, removed or replaced): nothing more is read, whatever it does
    over: tokio::sync::watch::Receiver<bool>,
    /// whose link it is
    me: String,
}
impl Inbox {
    /// Decrypt an incoming frame when the link is encrypted. A frame that won't open means
    /// tampering or a wrong key, and one that isn't sealed was put there by someone else, so the
    /// link is dropped (In::Gone). Control frames pass through.
    fn decrypt(&mut self, m: Message) -> In {
        let Some(op) = self.opener.as_mut() else { return In::Frame(m) };
        match m {
            Message::Binary(ct) => match op.open(ct.as_ref()) {
                Ok((0, pt)) => In::Frame(Message::text(String::from_utf8_lossy(&pt).into_owned())),
                Ok((_, pt)) => In::Frame(Message::Binary(pt.into())),
                Err(_) => In::Gone,
            },
            Message::Text(_) => In::Gone,
            other => In::Frame(other),
        }
    }
    async fn fresh(&mut self) -> In {
        let x = self.wait().await;
        if *self.over.borrow() { In::Gone } else { x }
    }
    async fn wait(&mut self) -> In {
        // (what's here already is read first: an answer may have kept this side from looking for longer than that)
        let quiet = self.heard.map(|t| t + if app::hub().updating(&self.me) { SILENT_UPDATING } else { SILENT });
        let f = tokio::select! {
            biased;
            _ = self.over.wait_for(|x| *x) => return In::Gone,
            f = self.rx.next() => f,
            Some(m) = self.mic.recv() => return In::Mic(m),
            _ = async { time::sleep_until(quiet.expect("only a bot's")).await }, if quiet.is_some() => {
                info!("{}: nothing heard from it: taken as gone", self.me);
                return In::Gone;
            }
        };
        if let Some(t) = self.heard.as_mut() {
            *t = time::Instant::now();
        }
        match f {
            Some(Ok(f)) => self.decrypt(f),
            _ => In::Gone,
        }
    }
    async fn next(&mut self) -> In {
        match self.later.pop_front() {
            Some(x) if !*self.over.borrow() => x,
            _ => self.fresh().await,
        }
    }
}

type Speaking = Option<tokio::task::JoinHandle<()>>;
fn stop_talking(speaking: &mut Speaking) -> bool {
    speaking.take().map(|t| {
        pcaudio::stop();
        t.abort();
    }).is_some()
}

/// How an answer ended.
#[derive(Clone, Copy, PartialEq)]
enum Ended {
    Gone,
    /// it was answered (true: by an AI, rather than by the PC doing it)
    Done(bool),
    /// stopped: this one, or (true) everyone who was going to answer
    Stopped(bool),
}
/// What a burst of speech says when only "stop" matters: who it's for ("": whoever is busy). Never logged, saved or sent on.
async fn stop_heard(cfg: Arc<Config>, me: String, pcm: Vec<u8>, rate: u32) -> Option<String> {
    if studio::on() || pcm.len() < (rate as usize) * 2 * 25 / 100 {
        return None;
    }
    let t = wake_text(&cfg, &pcm, rate, &format!("Stop. {}. Stop.", crate::companions::name(&me, &cfg))).await.ok()?;
    crate::companions::stopping(&me, &t)
}
/// The words in a burst of speech, by the quick model that listens out for the wake word.
async fn wake_text(cfg: &Config, pcm: &[u8], rate: u32, prompt: &str) -> Result<String> {
    let wake_cmd = if cfg.voice.wake_stt.is_empty() { &cfg.voice.stt } else { &cfg.voice.wake_stt };
    let is_whisper = wake_cmd.first().is_some_and(|p| p.to_lowercase().contains("whisper"));
    let hint: Vec<&str> = if is_whisper { vec!["--prompt", prompt] } else { vec![] };
    // the whisper server (model already loaded) when there is one; else the usual check
    if is_whisper && wakesrv::server_for(wake_cmd).is_some() {
        if let Ok(t) = wakesrv::transcribe(wakesrv::WAKE, wake_cmd, wav(&clean_for_stt(pcm, rate), rate), prompt).await {
            return Ok(t);
        }
    }
    match run_stt(wake_cmd, &hint, pcm, rate).await {
        Err(e) if !cfg.voice.wake_stt.is_empty() => {
            // the faster wake model is broken: use the main one so the wake word still works
            static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !TOLD.swap(true, std::sync::atomic::Ordering::Relaxed) {
                warn!("wake word check: {e:#}; using the main speech model instead (fix wake_stt, or run Speech in the setup wizard)");
            }
            run_stt(&cfg.voice.stt, &hint, pcm, rate).await
        }
        r => r,
    }
}

/// Answer a question: the bot shows and says it as it's written. Meanwhile a tap still stops the
/// talking, and Stop (pressed or said) the answer itself.
async fn converse(cfg: &Arc<Config>, claude: &Claude, ask: &Config, asked: &str, aloud: bool, (grows, steps, all): (bool, bool, bool), inbox: &mut Inbox, speaking: &mut Speaking, send: &(impl Fn(Value) + Clone + Send + Sync + 'static), out: &mpsc::UnboundedSender<Message>) -> Ended {
    stop_talking(speaking); // a new question cuts off the last answer
    let _talking = speech::Talking::on(out);
    // (Intercom's words aren't kept with the chats)
    let apart = pics::here().pics.is_empty() && (crate::intercom::heard(asked).is_some() || crate::docs::heard(asked).is_some() || crate::codejobs::asks(asked));
    send(json!({"t": "heard", "text": asked, "apart": apart}));
    let say = (aloud && answers_heard(out)).then(|| {
        let (tx, rx) = mpsc::unbounded_channel();
        *speaking = Some(tokio::spawn(speak_live(cfg.clone(), out.clone(), rx)));
        tx
    });
    let live = Live { send: Box::new(send.clone()), grows, asked: asked.to_string(), say, steps, all, most: cfg.claude.max_reply_chars, began: Instant::now(), st: Default::default() };
    let asking = std::sync::atomic::AtomicBool::new(false);
    let going = |who: &[String]| {
        asking.store(true, std::sync::atomic::Ordering::Relaxed);
        let p = cfg.ai.get(&who[0]);
        let model = match p.model.as_str() {
            "" => String::new(),
            // "sonnet" as a name; the full ones as they are
            m if m.chars().all(|c| c.is_ascii_lowercase()) => format!(" ({}{})", m[..1].to_uppercase(), &m[1..]),
            m => format!(" ({m})"),
        };
        let names: Vec<&str> = who.iter().map(|p| ai::display_name(p)).collect();
        live.step(&if let [one] = names[..] { format!("Asking {one}{model}") } else { format!("Asking {} and {}", names[..names.len() - 1].join(", "), names[names.len() - 1]) });
    };
    let r = {
        let on = |p: ai::Piece| if let ai::Piece::Ask(who) = p { going(who) } else { live.hear(p) };
        let answer = voice_answer(ask, claude, asked, Some(&on));
        tokio::pin!(answer);
        // speech that comes in meanwhile: it may be "stop"
        let mut hear: Option<(u32, Vec<u8>)> = None;
        let mut checks: futures_util::stream::FuturesUnordered<std::pin::Pin<Box<dyn Future<Output = Option<String>> + Send>>> = Default::default();
        loop {
            tokio::select! {
                r = &mut answer => break Ok(r),
                Some(who) = checks.next(), if !checks.is_empty() => match who {
                    None => {}
                    Some(id) if id.is_empty() || crate::bots::asker().is_none_or(|a| a == id) => break Err(false),
                    Some(id) => halt(&id),
                },
                x = inbox.fresh() => {
                    if let In::Gone = x {
                        inbox.later.push_back(x);
                        return Ended::Gone;
                    }
                    if let In::Mic(Mic::Stop(id)) = &x {
                        if id.is_empty() || crate::bots::asker().is_none_or(|a| a == *id) {
                            break Err(false);
                        }
                        continue;
                    }
                    if let (In::Frame(Message::Binary(b)), Some((rate, pcm))) = (&x, hear.as_mut()) {
                        if pcm.len() + b.len() <= *rate as usize * 2 * 5 {
                            pcm.extend_from_slice(b);
                        }
                        continue;
                    }
                    if let In::Frame(Message::Text(t)) = &x {
                        let m: Value = serde_json::from_str(t.as_str()).unwrap_or_default();
                        if m["t"] == "stop" {
                            break Err(true);
                        }
                        if m["t"] == "hear" {
                            if m["on"] == true {
                                hear = Some((m["rate"].as_u64().unwrap_or(16000).clamp(8000, 48000) as u32, vec![]));
                            } else if let Some((rate, pcm)) = hear.take().filter(|_| checks.is_empty()) {
                                checks.push(Box::pin(stop_heard(cfg.clone(), inbox.me.clone(), pcm, rate)));
                            }
                            continue;
                        }
                        if m["t"] == "hush" || m["t"] == "ping" {
                            if m["t"] == "ping" {
                                send(json!({"t": "pong"}));
                            } else if stop_talking(speaking) {
                                send(json!({"t": "say", "on": false}));
                            }
                            continue;
                        }
                        // Allow or Deny can be about this very question
                        if m["t"] == "permit" {
                            if steps || crate::bots::live(&inbox.me).is_some_and(|b| crate::bots::can_permit(&b)) {
                                crate::permit::answer(m["id"].as_u64().unwrap_or(0), m["a"].as_str().unwrap_or(""));
                            }
                            continue;
                        }
                        // (a group of Companions doesn't wait for the answer: who's thinking, who's next, who goes)
                        if steps && m["t"] == "group" {
                            crate::companions::from_desk(&inbox.me, &m);
                            continue;
                        }
                    }
                    inbox.later.push_back(x);
                }
            }
        }
    };
    let asked_ai = asking.load(std::sync::atomic::Ordering::Relaxed);
    let r = match r {
        Ok(r) => r,
        Err(all) => {
            // (whatever was being asked has been let go of, which ends it)
            info!("stopped after {:.1} s", live.began.elapsed().as_secs_f32());
            stop_talking(speaking);
            send(json!({"t": "say", "on": false}));
            send(json!({"t": if steps { "stopped" } else { "nothing" }}));
            return Ended::Stopped(all);
        }
    };
    match r {
        Ok(a) => {
            let took = live.began.elapsed();
            live.done(&a);
            if asked_ai {
                crate::party::ai(took);
            }
        }
        Err(e) => {
            if !apart {
                warn!("question: {e:#}");
            }
            stop_talking(speaking);
            send(json!({"t": "say", "on": false}));
            send(json!({"t": "error", "text": e.to_string().chars().take(200).collect::<String>(), "twice": e.downcast_ref::<crate::ai::Twice>().is_some()}));
        }
    }
    Ended::Done(asked_ai)
}

pub(crate) type WsSink = futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<TcpStream>, Message>;
pub(crate) type WsStream = futures_util::stream::SplitStream<tokio_tungstenite::WebSocketStream<TcpStream>>;

/// Whose key a link was made with.
enum Proved {
    Bot(String),
    /// the other PC of an Intercom pair: whose pair, and which
    Pair(String, String),
    /// a bot of somebody who isn't signed in: whose, and which
    Guest(String, String),
}

/// Server side of the encrypted handshake (0.9.16). `client_hello` is the first binary frame,
/// already read. Keys are swapped in clear over `sink`/`rx` (the keys themselves never cross the
/// wire); the token authenticates via key confirmation. Tries the current token, then any
/// previous ones, so a bot still on an older token during an update still connects; then the other
/// bots' keys and Intercom's. Returns the confirmed session and whose key it was, or None to refuse the link.
async fn server_handshake(sink: &mut WsSink, rx: &mut WsStream, client_hello: &[u8], cfg: &Config) -> Option<(crate::securelink::Session, Proved)> {
    use crate::securelink::{Handshake, Role, SEED_LEN};
    let mut seed = [0u8; SEED_LEN];
    if getrandom::fill(&mut seed).is_err() {
        return None;
    }
    let (hs, server_hello) = Handshake::start(Role::Server, &seed);
    if sink.send(Message::Binary(server_hello.into())).await.is_err() {
        return None;
    }
    // the client confirms first; we verify, then confirm back
    let confirm = match time::timeout(Duration::from_secs(5), rx.next()).await {
        Ok(Some(Ok(Message::Binary(b)))) => b,
        _ => return None,
    };
    let mut session = None;
    let keys = crate::bots::keys(cfg).into_iter().map(|(t, id, _)| (t, Proved::Bot(id)));
    let keys = keys.chain(crate::intercom::keys().into_iter().map(|(t, who, id)| (t, Proved::Pair(who, id))));
    // (these are read from their files, so only when nothing else fits)
    let away = std::iter::once_with(crate::intercom::away_keys).flatten().map(|(t, who, id)| (t, Proved::Guest(who, id)));
    for (tok, id) in keys.chain(away) {
        if let Ok(mut s) = hs.recv_hello_with(client_hello, tok.as_bytes()) {
            if s.recv_confirm(confirm.as_ref()).is_ok() {
                session = Some((s, id));
                break;
            }
        }
    }
    let (mut session, id) = session?; // no token matched
    let ours = session.confirm().ok()?;
    if sink.send(Message::Binary(ours.into())).await.is_err() {
        return None;
    }
    Some((session, id))
}

pub(crate) async fn handle(stream: TcpStream, claude: Arc<Claude>, code: Arc<Code>) -> Result<()> {
    let mut cfg = app::hub().cfg();
    let peer = stream.peer_addr()?;
    if !allowed_peer(peer.ip()) {
        TURNED_AWAY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        warn!("turned away a connection from {peer}: not a home-network address");
        crate::doors::turned_away(peer.ip(), "it came from outside your home network");
        return Ok(());
    }
    // Disconnect Everything: nothing but this PC, until you let them back in
    if crate::doors::keeps_out(peer.ip()) {
        return Ok(());
    }
    let Some(waiting) = Waiting::start(peer.ip()) else {
        warn_seldom(&format!("many {}", peer.ip()), format_args!("turned away a connection from {}: too many at once", peer.ip()));
        return Ok(());
    };
    let ws = accept_async_with_config(stream, Some(WebSocketConfig::default().max_message_size(Some(64 * 1024))));
    let Ok(ws) = time::timeout(Duration::from_secs(5), ws).await else {
        warn_seldom(&format!("silent {}", peer.ip()), format_args!("closed a connection from {}: it said nothing", peer.ip()));
        return Ok(());
    };
    let ws = ws?;
    let (mut sink, mut rx) = ws.split();
    let (mic_tx, mic_rx) = mpsc::unbounded_channel();

    // The first frame decides the link. A binary frame is the encrypted handshake; a text
    // {"t":"hello"} is the plain link, which only the companion on this PC may use. The
    // handshake runs on the raw sink/rx, before the writer owns the sink.
    let mut proved = None::<String>;
    let (hello, sealer, opener): (Value, Option<crate::securelink::Sealer>, Option<crate::securelink::Opener>) =
        match time::timeout(Duration::from_secs(5), rx.next()).await {
            Ok(Some(Ok(Message::Text(_)))) if !peer.ip().is_loopback() => {
                warn_seldom(&format!("plain {}", peer.ip()), format_args!("turned away {}: its link isn't encrypted. A bot with firmware from before 0.9.18 needs updating over USB", peer.ip()));
                crate::doors::turned_away(peer.ip(), "its link wasn't encrypted");
                let _ = sink.send(Message::Close(Some(CloseFrame { code: 4000u16.into(), reason: "encrypted link only".into() }))).await;
                return Ok(());
            }
            Ok(Some(Ok(Message::Text(t)))) => (serde_json::from_str(t.as_str()).unwrap_or(Value::Null), None, None),
            Ok(Some(Ok(Message::Binary(b)))) if crate::securelink::is_hello(b.as_ref(), crate::securelink::Role::Client) => {
                match server_handshake(&mut sink, &mut rx, b.as_ref(), &cfg).await {
                    Some((session, Proved::Pair(who, id))) => return crate::intercom_net::serve(sink, rx, session.split(), who, id).await,
                    Some((session, Proved::Guest(who, id))) => {
                        drop(waiting);
                        let n = CONN_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        return crate::intercom_net::guest(sink, rx, session.split(), n, who, id).await;
                    }
                    Some((session, Proved::Bot(id))) => {
                        proved = Some(id);
                        let (sealer, mut opener) = session.split();
                        // the first encrypted message is the JSON hello
                        let hello = match time::timeout(Duration::from_secs(5), rx.next()).await {
                            Ok(Some(Ok(Message::Binary(ct)))) => match opener.open(ct.as_ref()) {
                                Ok((0, pt)) => serde_json::from_slice::<Value>(&pt).unwrap_or(Value::Null),
                                _ => Value::Null,
                            },
                            _ => Value::Null,
                        };
                        (hello, Some(sealer), Some(opener))
                    }
                    None => {
                        warn_seldom(&format!("handshake {}", peer.ip()), format_args!("rejected {peer}: encrypted handshake failed"));
                        crate::doors::turned_away(peer.ip(), "it didn't have one of your keys");
                        let _ = sink.send(Message::Close(Some(CloseFrame { code: 4001u16.into(), reason: "bad token".into() }))).await;
                        return Ok(());
                    }
                }
            }
            Ok(Some(Ok(Message::Binary(b)))) if crate::intercom_net::is_ask(b.as_ref()) => return crate::intercom_net::asked(sink, rx, b.as_ref(), peer).await,
            _ => {
                let _ = sink.send(Message::Close(Some(CloseFrame { code: 4000u16.into(), reason: "hello expected".into() }))).await;
                return Ok(());
            }
        };
    if hello["t"] != "hello" {
        let _ = sink.send(Message::Close(Some(CloseFrame { code: 4000u16.into(), reason: "hello expected".into() }))).await;
        return Ok(());
    }

    let encrypted = sealer.is_some();

    // One writer task, so the stats loop and the request handler can both send. On an encrypted
    // link it seals each app frame here; control frames (ping/pong/close) stay plaintext.
    let (out, mut out_rx) = mpsc::unbounded_channel::<Message>();
    let is_desk = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let desk_out = is_desk.clone();
    let writer = tokio::spawn(async move {
        let mut sealer = sealer;
        while let Some(m) = out_rx.recv().await {
            let m = if desk_out.load(std::sync::atomic::Ordering::Relaxed) { desk::typed(m) } else { m };
            let close = matches!(m, Message::Close(_));
            let m = match sealer.as_mut() {
                Some(s) => match m {
                    Message::Text(t) => match s.seal(0, t.as_bytes()) { Ok(ct) => Message::Binary(ct.into()), Err(_) => break },
                    Message::Binary(b) => match s.seal(1, b.as_ref()) { Ok(ct) => Message::Binary(ct.into()), Err(_) => break },
                    other => other,
                },
                None => m,
            };
            if sink.send(m).await.is_err() || close {
                break;
            }
        }
    });
    // which bot it is, once it's known
    let whose = Arc::new(std::sync::Mutex::new(None::<String>));
    let send = {
        let (out, is_desk, me) = (out.clone(), is_desk.clone(), whose.clone());
        move |v: Value| {
            // answers on the board show on the Windows Companion too (it says whether it wants them)
            let desk = is_desk.load(std::sync::atomic::Ordering::Relaxed);
            // only what this bot may have (it's checked each time: that can change while it's connected)
            if !desk && me.lock().unwrap().as_ref().is_some_and(|id| !crate::bots::live(id).is_some_and(|b| crate::bots::may_have(&b, &v))) {
                return;
            }
            let first = me.lock().unwrap().as_deref().is_none_or(|id| id == crate::bots::MAIN);
            if !desk && first && matches!(v["t"].as_str(), Some("reply" | "reply_more" | "busy" | "all")) {
                let mut m = v.clone();
                m["from"] = json!("board");
                app::hub().send_desk(m);
            }
            let _ = out.send(Message::text(v.to_string()));
        }
    };
    let reject = |code: u16, why: &str| {
        let _ = out.send(Message::Close(Some(CloseFrame { code: code.into(), reason: why.to_string().into() })));
    };
    let given = hello["token"].as_str().unwrap_or("");
    // whose key it is says which bot this is; on an encrypted link it has to be the one the link was made with
    let key = crate::bots::keys(&cfg).into_iter().filter(|(t, id, _)| !given.is_empty() && bool::from(given.as_bytes().ct_eq(t.as_bytes())) && proved.as_ref().is_none_or(|p| p == id)).next();
    let current = key.as_ref().is_some_and(|k| k.2);
    // a bot still running firmware with the token from before a new one was made in the app
    let previous = key.as_ref().is_some_and(|k| !k.2);
    if previous {
        info!("{peer} used the previous token: press Save and send on the setup page to give it the new one");
    }
    if !(current || previous) {
        warn_seldom(&format!("token {}", peer.ip()), format_args!("rejected {peer}"));
        crate::doors::turned_away(peer.ip(), "it didn't have one of your keys");
        reject(4001, "bad token");
        let _ = writer.await;
        return Ok(());
    }
    drop(waiting);
    let me = key.map(|k| k.1).unwrap_or_default();
    // the bot in a window on this PC: only from this PC, and its sounds play on the PC's speakers
    let on_desk = hello["name"] == "desktop" && peer.ip().is_loopback() && me == crate::bots::MAIN;
    // (which of the Companions, if there are several)
    let me = if on_desk { hello["companion"].as_str().unwrap_or(crate::bots::DESK).to_string() } else { me };
    if on_desk && !crate::companions::known(&me) {
        reject(4001, "that Companion was removed");
        let _ = writer.await;
        return Ok(());
    }
    if !on_desk {
        *whose.lock().unwrap() = Some(me.clone());
    }
    is_desk.store(on_desk, std::sync::atomic::Ordering::Relaxed);
    if current && !on_desk {
        crate::bots::has_new_key(&me);
    }
    if current && (on_desk || me == crate::bots::MAIN) && !cfg.token_previous.is_empty() {
        // the bot has the new token now: the old ones can go (the companion having it says nothing about the bot)
        app::hub().forget_previous_tokens();
    }
    let grows = hello["more"] == true;
    let all = hello["all"] == true;
    let mut desk_volume = 100u8;
    let now_cfg = {
        let me = me.clone();
        move |volume: u8| if on_desk { desk::cfg_for(app::hub().cfg(), volume, &me) } else { crate::bots::cfg_for(&me, app::hub().cfg()) }
    };
    cfg = now_cfg(desk_volume);
    // why the bot's last link ended (it says so in its hello), to track down dropped connections
    let why = hello["last_drop"].as_str().unwrap_or("");
    let drops = hello["wifi_drops"].as_u64().unwrap_or(0);
    let how = if encrypted { "encrypted" } else { "not encrypted" };
    if why.is_empty() {
        info!("deskbot connected from {peer} ({}, {me}, {how})", hello["name"].as_str().unwrap_or("?"));
    } else {
        info!("deskbot connected from {peer} ({}, {how}); its last link ended: {why}; Wi-Fi drops since it started: {drops}", hello["name"].as_str().unwrap_or("?"));
    }
    if !on_desk {
        note_new_device(&me, peer.ip());
    }
    let ready = {
        let (claude, me) = (claude.clone(), me.clone());
        move || {
            let (claude, me) = (claude.clone(), me.clone());
            tokio::spawn(async move { crate::bots::asked_on(&me, claude.prepare()).await });
        }
    };
    ready();
    let wake_on = cfg.voice.wake_word && !cfg.voice.stt.is_empty();
    if wake_on && !studio::on() {
        // get the wake-word server going now, so the first "Hey Desk bot" is quick too
        let cmd = if cfg.voice.wake_stt.is_empty() { cfg.voice.stt.clone() } else { cfg.voice.wake_stt.clone() };
        if wakesrv::server_for(&cmd).is_some() {
            tokio::spawn(async move {
                if let Err(e) = wakesrv::ensure(wakesrv::WAKE, &cmd).await {
                    warn!("wake word: {e:#}; using the usual check");
                }
            });
        }
    }
    // firmware from 0.5.1 reads typed binary messages; older firmware gets the older form
    let typed = hello["bin"].as_u64() == Some(2);
    if !on_desk {
        app::BOT_TYPED.store(typed, std::sync::atomic::Ordering::Relaxed);
        if hello["own"] == true {
            app::bot_keeps_its_own();
        }
    }
    let mut p = if on_desk { json!({"pages": public_pages(&cfg), "away": false}) } else { crate::keyboard::pages_for(&cfg, &me) };
    send(json!({"t": "hello_ok", "pages": p["pages"].take(), "away": p["away"], "kept": p["kept"].take(), "wake": wake_on, "layout": app::layout_in(&cfg, false), "ai": ai::display_name(&cfg.ai.platform), "name": crate::bots::name_of(&me, &cfg), "upgrade": cfg.party.upgrade_style(), "upgrade_sound": cfg.party.upgrade_sound, "idle": cfg.idle.told(), "bin": if typed { 2 } else { 0 }}));
    send(json!({"t": "studio", "on": studio::on()}));
    send(crate::meeting::message());
    send(crate::focus::message());
    send(crate::quiet::message(&me));
    crate::sounds::arrived(&me, hello["snd"] == true, &out);
    for m in cheer::device_messages() {
        let _ = out.send(m);
    }
    send(route_msg(&cfg));
    for b in extras::boards(&me) {
        send(b);
    }
    let (end, over) = tokio::sync::watch::channel(false);
    let conn = CONN_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if on_desk {
        send(crate::askall::for_desk(&cfg));
        DESKS.lock().unwrap().push((conn, me.clone(), mic_tx));
        app::hub().desk_connected(conn, &me, out.clone());
        crate::codejobs::arrived(&me);
    } else {
        app::hub().device_connected(conn, &me, (out.clone(), end.clone()), peer.ip().to_string(), encrypted);
        // blocked or removed while it was joining, or everything has been disconnected
        if crate::bots::live(&me).is_none() || crate::doors::keeps_out(peer.ip()) {
            app::hub().close_board(&me);
        }
        app::hub().tell_bot_shows();
        send(crate::taps::message(&cfg.taps));
        send(crate::bots::idle_message(&me, &app::hub().cfg()));
    }
    crate::links::arrived(&me, hello["links"] == true);
    crate::intercom::arrived(&me, hello["ic"] == true, hello["post"] == true);
    crate::faces::arrived(&me, hello["faces"] == true);
    crate::nonet::arrived(&me, hello["net"] == true);
    if !on_desk {
        crate::peek::arrived(&me, hello["peek"] == true);
    }
    crate::marks::arrived(&me, hello["mark"] == true, !on_desk && hello["motor"] == true);
    crate::taskgroups::arrived(&me);
    // Claude Code status: send it now and whenever it changes
    let cc_task = {
        let send = send.clone();
        let mut w = code.tx.subscribe();
        tokio::spawn(async move {
            send(w.borrow_and_update().clone());
            while w.changed().await.is_ok() {
                let v = w.borrow_and_update().clone();
                send(v);
            }
        })
    };

    // a heartbeat every 15 s: the bot takes 45 s of silence as a dead link, and some quiet spells
    // (nothing to report, no stats page open) last longer than that
    let beat_task = {
        let out = out.clone();
        tokio::spawn(async move {
            loop {
                time::sleep(Duration::from_secs(15)).await;
                if out.send(Message::Ping(Vec::new().into())).is_err() {
                    break;
                }
            }
        })
    };
    // the screen sleeps and wakes with the PC
    let presence_task = {
        let send = send.clone();
        let mut w = PRESENCE_TX.get().map(|t| t.subscribe());
        tokio::spawn(async move {
            let Some(w) = w.as_mut() else { return };
            loop {
                let away = *w.borrow_and_update();
                send(json!({"t": "presence", "away": away}));
                if w.changed().await.is_err() {
                    break;
                }
            }
        })
    };
    // pages that go with the app in front come up by themselves
    let front_task = {
        let (send, now_cfg) = (send.clone(), now_cfg.clone());
        let mut w = FRONT_TX.get().map(|t| t.subscribe());
        tokio::spawn(async move {
            let Some(w) = w.as_mut() else { return };
            let mut last = String::new();
            loop {
                let exe = w.borrow_and_update().clone();
                let cfg = now_cfg(100);
                let page = if cfg.presence.follow_apps { page_for_app(&cfg, &exe) } else { String::new() };
                if page != last {
                    send(json!({"t": "auto", "page": page}));
                    last = page;
                }
                if w.changed().await.is_err() {
                    break;
                }
            }
        })
    };
    let usage_task = {
        let send = send.clone();
        let mut w = USAGE_TX.get().map(|t| t.subscribe());
        tokio::spawn(async move {
            loop {
                send(usage_msg());
                match w.as_mut() {
                    Some(w) => {
                        let _ = time::timeout(Duration::from_secs(60), w.changed()).await;
                    }
                    None => time::sleep(Duration::from_secs(60)).await,
                }
            }
        })
    };
    let mut stats_task: Option<tokio::task::JoinHandle<()>> = None;
    let mut pending: std::collections::HashMap<String, Instant> = Default::default();

    // hold-to-talk audio being received: (sample rate, PCM bytes)
    let mut voice: Option<(u32, Vec<u8>)> = None;
    // a short burst of speech to check for the wake word
    let mut hear: Option<(u32, Vec<u8>)> = None;
    // a recording for Intercom: it isn't a question
    let mut note: Option<(u32, Vec<u8>)> = None;
    // the question being recorded is a follow-up: if it turns out to be nothing, say nothing
    let mut followup = false;
    // the answer being spoken, so a tap on the board can stop it
    let mut speaking: Speaking = None;
    // on the board: this recording is for the companion
    let mut lent = false;
    // on the companion: what the board's microphone has heard for it, and whether it's the one in use
    let mut from_board: Option<(u32, Vec<u8>)> = None;
    let mut by_board = false;
    // working out what's said before it's over
    let mut early: Option<crate::early::Early> = None;
    const MAX_VOICE_BYTES: usize = 16_000 * 2 * 25; // 25 s at 16 kHz

    let mut inbox = Inbox { heard: (!on_desk).then(time::Instant::now), rx, mic: mic_rx, opener, later: Default::default(), over, me: me.clone() };
    // Ask All was pressed on the Companion: the next question goes to all of them
    let mut all_next = false;
    // ... or it's for this one, chosen beside the question
    let mut to_one: Option<String> = None;
    // pictures from the Companion's chat box, and the ones that go with the next question
    let mut tray = pics::Tray::default();
    let mut to_see = pics::Shown::default();
    macro_rules! asking {
        () => {{
            let mut c = (*cfg).clone();
            c.ask.now = std::mem::take(&mut all_next);
            c
        }};
    }
    // Answer a question. With several Companions it may be for another of them, or for each one in a group in turn.
    macro_rules! answer {
        ($c:expr, $q:expr, $aloud:expr) => {{
            let (mut c, q, aloud): (Config, String, bool) = ($c, $q.to_string(), $aloud);
            let one = to_one.take();
            let shown = std::mem::take(&mut to_see);
            crate::taskgroups::used(&me);
            // "stop", or "Sprout, stop": nothing is asked, and nothing is said back
            let stop = if !shown.pics.is_empty() { None } else if on_desk { crate::companions::stopping(&me, &q) } else { crate::companions::says_stop(&q).then(String::new) };
            let stopped = match &stop {
                Some(id) if !id.is_empty() && *id != me => {
                    halt(id);
                    true
                }
                // (with nothing to stop here, it's for the music, as it always was)
                Some(_) if stop_talking(&mut speaking) => {
                    send(json!({"t": "say", "on": false}));
                    true
                }
                Some(id) => !id.is_empty(),
                None => false,
            };
            let to_all = c.ask.on && one.is_none() && (c.ask.now || matches!(crate::askall::parse(&q), Some((crate::askall::Who::All, _))));
            match if on_desk && !stopped { crate::companions::plan(&me, &q, one.as_deref(), to_all) } else { None } {
                None if stopped => {
                    send(json!({"t": "nothing"}));
                    true
                }
                None => crate::bots::asked_on(&me, pics::with(shown, converse(&cfg, &claude, &c, &q, aloud, (grows, on_desk, all), &mut inbox, &mut speaking, &send, &out))).await != Ended::Gone,
                Some(Goes::To(id, q)) => {
                    let ours = crate::companions::host_of(&me).as_ref() == Some(&id);
                    if !ours {
                        send(json!({"t": "toast", "text": format!("Asking {}", crate::companions::name(&id, &cfg))}));
                    }
                    to_desk(&id, Mic::Ask(q, c.voice.spoken_hint.is_empty(), shown));
                    if ours {
                        // it's still this one that was asked: its "?" stays, till the one with the box says it's thinking
                        let send = send.clone();
                        tokio::spawn(async move {
                            time::sleep(Duration::from_millis(150)).await;
                            send(json!({"t": "nothing"}));
                        });
                    }
                    true
                }
                Some(Goes::Here(l)) => {
                    let mut there = true;
                    // the one that leads writes the answer they agree on, with its own AI
                    if to_all {
                        c.ask.writer.clear();
                    }
                    c.ask.each = l.len() > 1;
                    let (several, mut told) = (l.len() > 1, false);
                    for (id, q, with) in l {
                        let its = desk::cfg_for(app::hub().cfg(), desk_volume, &id);
                        let mut c = Config { ask: c.ask.clone(), ..(*its).clone() };
                        if !aloud {
                            c.voice.spoken_hint.clear();
                        }
                        // (one that can't see the pictures is left out, when the others can answer)
                        if several && !shown.pics.is_empty() && !pics::can_see(&c, &id).await {
                            send(json!({"t": "pic_out", "name": crate::companions::name(&id, &c)}));
                            continue;
                        }
                        send(json!({"t": "answering", "id": id, "follow": told, "with": with}));
                        // the rest only answer: nothing is done twice, and the first one's voice isn't cut off
                        let mut quiet = None;
                        let first = !std::mem::replace(&mut told, true);
                        if !first {
                            (c.voice.commands, c.voice.ai_control, c.ask.now) = (false, false, false);
                        }
                        let how = crate::bots::asked_on(&id, pics::with(shown.clone(), converse(&its, &claude, &c, &q, aloud && first, (grows, on_desk, all), &mut inbox, if first { &mut speaking } else { &mut quiet }, &send, &out))).await;
                        there = how != Ended::Gone;
                        // (the PC did it, or answered it itself: once is enough, and the others' AIs aren't told)
                        if !matches!(how, Ended::Done(true) | Ended::Stopped(false)) {
                            break;
                        }
                    }
                    there
                }
            }
        }};
    }
    // a command that's certain before the recording is over: stop listening, and do it
    macro_rules! act_now {
        ($heard:expr) => {{
            info!("voice: a command, done without waiting for the end");
            (voice, early, from_board) = (None, None, None);
            if std::mem::take(&mut by_board) {
                app::hub().send_mic(json!({"t": "stop_listening"}));
            }
            send(json!({"t": "stop_listening"}));
            send(json!({"t": "busy", "on": true}));
            if !answer!(asking!(), $heard, cfg.voice.speak != "off") {
                break;
            }
            send(json!({"t": "busy", "on": false}));
        }};
    }
    // do what a button does, and show how it went
    macro_rules! press {
        ($kind:expr) => {{
            send(json!({"t": "busy", "on": true}));
            match crate::bots::asked_on(&me, run_action($kind, &claude)).await {
                Ok((kind, text)) if !text.is_empty() => {
                    send(json!({"t": kind, "text": text}));
                    if kind == "reply" && cfg.voice.speak == "all" {
                        say(&mut speaking, &cfg, &out, text);
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    warn!("request failed: {e:#}");
                    send(json!({"t": "error", "text": e.to_string().chars().take(160).collect::<String>()}));
                }
            }
            send(json!({"t": "busy", "on": false}));
        }};
    }
    loop {
        let frame = match inbox.next().await {
            In::Gone => break,
            In::Frame(f) => f,
            In::Mic(m) => {
                let mut sure = None;
                match m {
                    Mic::Start(rate) => from_board = Some((rate, Vec::with_capacity(16_000 * 2 * 5))),
                    Mic::Pcm(p) => {
                        let peak = crate::speech::samples(&p).map(|s| s.unsigned_abs() as u32).max().unwrap_or(0);
                        send(json!({"t": "mic_level", "v": (peak * 1000 / 12_000).min(1000)}));
                        if let Some((_, pcm)) = from_board.as_mut() {
                            if pcm.len() + p.len() <= MAX_VOICE_BYTES {
                                pcm.extend_from_slice(&p);
                            }
                            if let Some(e) = early.as_mut().filter(|_| by_board) {
                                sure = e.more(&cfg, pcm).await;
                            }
                        }
                    }
                    Mic::End => {
                        if !by_board {
                            from_board = None; // nobody asked for it after all
                        }
                        send(json!({"t": "mic_end"}));
                    }
                    Mic::Stop(_) => {
                        if stop_talking(&mut speaking) {
                            send(json!({"t": "say", "on": false}));
                        }
                    }
                    Mic::Ask(q, typed, s) => {
                        to_see = s;
                        cfg = now_cfg(desk_volume);
                        let aloud = cfg.voice.speak == "all" || cfg.voice.speak != "off" && !typed;
                        let mut c = asking!();
                        if !aloud {
                            c.voice.spoken_hint.clear();
                        }
                        send(json!({"t": "wake", "listen": false}));
                        send(json!({"t": "busy", "on": true}));
                        if !answer!(c, q, aloud) {
                            break;
                        }
                        send(json!({"t": "busy", "on": false}));
                    }
                }
                if let Some(heard) = sure {
                    act_now!(heard);
                }
                continue;
            }
        };
        if let Message::Binary(b) = &frame {
            if let Some((rate, pcm)) = note.as_mut() {
                if pcm.len() + b.len() <= *rate as usize * 2 * crate::intercom::LONGEST {
                    pcm.extend_from_slice(b);
                }
                continue;
            }
            if lent {
                to_companion(Mic::Pcm(b.to_vec()));
                continue;
            }
            let mut sure = None;
            if let Some((_, pcm)) = voice.as_mut() {
                if pcm.len() + b.len() <= MAX_VOICE_BYTES {
                    pcm.extend_from_slice(b);
                }
                if let Some(e) = early.as_mut() {
                    sure = e.more(&cfg, pcm).await;
                }
            } else if let Some((_, pcm)) = hear.as_mut() {
                if pcm.len() + b.len() <= MAX_VOICE_BYTES {
                    pcm.extend_from_slice(b);
                }
            }
            if let Some(heard) = sure {
                act_now!(heard);
            }
            continue;
        }
        let Message::Text(raw) = frame else {
            if matches!(frame, Message::Close(_)) {
                break;
            }
            continue;
        };
        let Ok(msg) = serde_json::from_str::<Value>(raw.as_str()) else { continue };
        // the companion app may have changed the config since the last message
        cfg = now_cfg(desk_volume);
        if on_desk {
            if msg["t"] == "desk_volume" {
                desk_volume = msg["pct"].as_u64().unwrap_or(100).min(100) as u8;
                crate::gather::volume(&me, desk_volume);
                continue;
            }
            if app::hub().desk_message(&me, &msg) {
                continue;
            }
        } else if app::hub().device_message(conn, &msg) {
            continue;
        }
        // you're at this bot: alerts may follow you to it
        if !on_desk && (matches!(msg["t"].as_str(), Some("used" | "press" | "peek" | "tap" | "hold" | "ask" | "np_ctl" | "permit" | "move")) || msg["t"] == "voice" && msg["on"] == true) {
            crate::bots::used(&me);
        }
        match msg["t"].as_str().unwrap_or("") {
            "used" => {}
            // the banner about a coding job was tapped away
            "peek" if !on_desk => msg["n"].as_u64().into_iter().for_each(|n| crate::peek::tapped(&me, n)),
            // Linked Screens: a page is off to another screen, or one that came here isn't up any more
            "move" => crate::links::moved(&me, &msg, &claude).await,
            "left" => crate::links::left(&me),
            "at" if on_desk => msg["x"].as_i64().into_iter().for_each(|x| crate::links::at(&me, x)),
            // a task group is started or ended from its page, a menu or the chat box: it takes a moment
            // coding jobs: only what's pressed or typed in a Companion's chat box, on this PC
            "jobs" if on_desk => {
                // (a screenshot came ahead of it, in pieces)
                let shots = tray.take(&msg);
                let (me, msg) = (me.clone(), msg.clone());
                tokio::spawn(async move { crate::codejobs::from_desk(&me, &msg, shots).await });
            }
            "tgroup" => {
                let (me, msg) = (me.clone(), msg.clone());
                tokio::spawn(async move { crate::bots::asked_on(&me, crate::taskgroups::from_device(&me, &msg)).await });
            }
            "sub" => {
                let want = msg["stats"].as_bool().unwrap_or(false);
                if want && stats_task.is_none() {
                    let send = send.clone();
                    stats_task = Some(tokio::spawn(async move {
                        let mut st = match Stats::new() {
                            Ok(s) => s,
                            Err(e) => {
                                warn!("stats unavailable: {e}");
                                return;
                            }
                        };
                        loop {
                            time::sleep(Duration::from_secs(1)).await;
                            send(st.sample().await);
                        }
                    }));
                } else if !want {
                    if let Some(t) = stats_task.take() {
                        t.abort();
                    }
                }
            }
            "press" => {
                let id = msg["id"].as_str().unwrap_or("");
                let visiting = crate::links::button(&me, id);
                let Some(b) = visiting.as_ref().or_else(|| find_button(&cfg.pages, id)) else {
                    send(json!({"t": "error", "text": "unknown button"}));
                    continue;
                };
                if b.action.needs_confirm() {
                    // Enforced here, not on the device: first tap arms, a second tap
                    // with confirm=true inside CONFIRM_TTL runs it.
                    let armed = pending.get(id).is_some_and(|d| *d > Instant::now());
                    if !(msg["confirm"].as_bool().unwrap_or(false) && armed) {
                        pending.insert(id.to_string(), Instant::now() + CONFIRM_TTL);
                        send(json!({"t": "confirm", "id": id, "ttl": CONFIRM_TTL.as_secs()}));
                        continue;
                    }
                    pending.remove(id);
                }
                press!(&b.action.kind);
            }
            // a knock, for the live test in the app
            "jolt" if !on_desk => {
                if let Some(how) = crate::taps::listening(&msg) {
                    app::hub().log(format!("{}: {how}", crate::bots::name_of(&me, &cfg)));
                    continue;
                }
                if let Some(e) = crate::taps::jolt(&crate::bots::name_of(&me, &cfg), &msg) {
                    app::hub().event(e);
                }
            }
            // two or three taps on the bot's body, or its screen held on a page other than the face
            t @ ("tap" | "hold") if !on_desk => {
                let n = msg["n"].as_u64().unwrap_or(0);
                if t == "tap" {
                    app::hub().event(json!({"k": "tap", "n": n, "bot": me}));
                }
                let does = if t == "tap" && crate::taps::testing() {
                    Does::Nothing
                } else if t == "hold" { crate::taps::held(&cfg) } else { crate::taps::meaning(&cfg, n, msg["woke"] == true) };
                match does {
                    Does::Nothing => {}
                    Does::Tell(m) => send(m),
                    Does::Press(kind) => press!(&kind),
                    Does::Not(why) => send(json!({"t": "error", "text": why})),
                    Does::Profile => match crate::bots::asked_on(&me, async { crate::bots::check_pc().and_then(|()| crate::login::next_profile()) }).await {
                        Ok(name) => send(json!({"t": "toast", "text": format!("Changing to {name}")})),
                        Err(e) => send(json!({"t": "error", "text": e.to_string().chars().take(160).collect::<String>()})),
                    },
                }
            }
            "ask" => {
                let text: String = msg["text"].as_str().unwrap_or("").chars().take(1000).collect();
                let text = text.trim();
                let seen = if on_desk { tray.take(&msg) } else { Ok(vec![]) };
                if let Err(e) = &seen {
                    send(json!({"t": "heard", "text": text}));
                    send(json!({"t": "error", "text": e.to_string()}));
                    send(json!({"t": "busy", "on": false}));
                } else if !text.is_empty() {
                    send(json!({"t": "busy", "on": true}));
                    to_see = pics::Shown { pics: seen.unwrap_or_default(), cloud: msg["cloud"] == true };
                    // (picked beside the pictures: this local model looks at them from now on)
                    if let (Some(m), true) = (msg["eyes"].as_str(), on_desk) {
                        if let Err(e) = pics::look_with(m).await {
                            warn!("a model for pictures: {e:#}");
                        }
                        cfg = now_cfg(desk_volume);
                    }
                    info!("typed question ({} characters)", text.chars().count());
                    // the same commands and controls as a spoken question; read out only if every answer is
                    // (or it says "read me ...")
                    let aloud = cfg.voice.speak == "all" || cfg.voice.speak != "off" && speech::wants_reading(text);
                    to_one = msg["to"].as_str().filter(|i| on_desk && crate::companions::known(i)).map(String::from);
                    let mut c = asking!();
                    if !aloud {
                        c.voice.spoken_hint.clear();
                    }
                    if !answer!(c, text, aloud) {
                        break;
                    }
                    send(json!({"t": "busy", "on": false}));
                }
            }
            // pictures, in pieces, ahead of the question they go with; and who would get them
            "pic" if on_desk => {
                if let Err(e) = tray.piece(&msg) {
                    warn!("a picture for the chat box: {e:#}");
                }
            }
            "pic_who" if on_desk => {
                let r = crate::bots::asked_on(&me, pics::who(&me, &msg)).await;
                send(r);
            }
            // the chat was cleared: they go from its conversation as well
            "pics_gone" if on_desk => crate::bots::asked_on(&me, claude.forget_pics()).await,
            "voice" if msg["note"] == true => note = crate::intercom_net::note(&me, &msg, note),
            // a button on an Intercom card, or something done in the Companion's Intercom
            "ic" => {
                let me = me.clone();
                tokio::spawn(async move { crate::intercom::tap(&me, &msg).await });
            }
            "intercom" if on_desk && crate::intercom::picked(&me, &msg) => {}
            "intercom" if on_desk => {
                let me = me.clone();
                tokio::spawn(async move { crate::intercom::from_desk(&me, &msg).await });
            }
            "voice" => {
                let rate = msg["rate"].as_u64().unwrap_or(16000).clamp(8000, 48000) as u32;
                if msg["on"].as_bool().unwrap_or(false) {
                    ready();
                    wakesrv::warm(&cfg.voice);
                    apps::warm();
                    stop_talking(&mut speaking); // a new question cuts off the last answer
                    crate::intercom::hush(&me);
                    if !on_desk && me == crate::bots::MAIN && app::hub().lends_mic() && ASKED.lock().unwrap().take().is_some_and(|t| t.elapsed() < Duration::from_secs(4)) {
                        lent = to_companion(Mic::Start(rate));
                        if lent {
                            continue;
                        }
                    }
                    followup = msg["followup"].as_bool().unwrap_or(false);
                    starts(conn, on_desk, followup, send.clone());
                    early = Some(crate::early::Early::new(rate, followup));
                    by_board = on_desk && msg["mic"] == "bot" && app::hub().lends_mic();
                    if by_board {
                        // the wake word may have started the board listening already
                        let asked = ASKED.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_secs(3));
                        if !asked && from_board.is_none() {
                            board_listen(true, Some(me.clone()));
                        }
                    } else {
                        voice = Some((rate, Vec::with_capacity(16_000 * 2 * 5)));
                    }
                    continue;
                }
                ends(conn);
                if lent {
                    // the board has stopped listening; the companion has the question
                    lent = false;
                    to_companion(Mic::End);
                    send(json!({"t": "nothing"}));
                    continue;
                }
                if std::mem::take(&mut by_board) {
                    voice = from_board.take().or(Some((rate, vec![])));
                    app::hub().send_mic(json!({"t": "stop_listening"}));
                }
                let early = early.take();
                if msg["cancel"].as_bool().unwrap_or(false) {
                    voice = None; // a follow-up nobody asked: throw the audio away
                } else if let Some((rate, pcm)) = voice.take() {
                    send(json!({"t": "busy", "on": true}));
                    if on_desk {
                        send(json!({"t": "step", "text": "Working out what you said"}));
                    }
                    let t0 = Instant::now();
                    let ahead = match early {
                        Some(e) => e.finish().await,
                        None => None,
                    };
                    let heard = match ahead {
                        Some(t) => Ok(t),
                        None => transcribe(&cfg.voice, pcm, rate).await,
                    };
                    match heard {
                        // a follow-up that was only noise: no error card, just stop
                        Ok(heard) if followup && heard.split_whitespace().count() < 2 && !crate::routines::setting_up() => {
                            info!("voice: follow-up had no question in it");
                            send(json!({"t": "busy", "on": false}));
                            send(json!({"t": "nothing"}));
                            continue;
                        }
                        Ok(heard) if heard.is_empty() => send(json!({"t": "error", "text": "I didn't catch that. Hold the face and speak a little closer."})),
                        Ok(heard) => {
                            info!("voice: heard {} characters in {:.1} s", heard.len(), t0.elapsed().as_secs_f32());
                            if !answer!(asking!(), heard, cfg.voice.speak != "off") {
                                break;
                            }
                        }
                        Err(e) => {
                            warn!("voice: {e:#}");
                            send(json!({"t": "error", "text": e.to_string().chars().take(200).collect::<String>()}))
                        }
                    }
                    send(json!({"t": "busy", "on": false}));
                }
            }
            "hear" => {
                if msg["on"].as_bool().unwrap_or(false) {
                    let rate = msg["rate"].as_u64().unwrap_or(16000).clamp(8000, 48000) as u32;
                    hear = Some((rate, Vec::with_capacity(16_000 * 2 * 4)));
                    continue;
                }
                let Some((rate, pcm)) = hear.take() else { continue };
                if !wake_on || studio::on() || voice.is_some() || pcm.len() < (rate as usize) * 2 * 35 / 100 {
                    continue; // switched off, already talking, or too short to be the phrase
                }
                // how well this one heard it, before the check: others may have heard the same words
                let hearing = crate::bots::heard(&me, &pcm);
                // Only the wake check runs here: the words are never logged, saved or sent anywhere.
                let (mine, others) = crate::bots::phrases(&me, &cfg);
                // another Companion's name may be called here too: this passes it on
                let theirs = if on_desk || me == crate::bots::MAIN && app::hub().companion_uses_bot_mic() { crate::companions::others(&me, &cfg) } else { vec![] };
                let prompt = mine.iter().map(|m| &m.0).chain(theirs.iter().map(|t| &t.1)).map(|p| format!("{p}.")).collect::<Vec<_>>().join(" ");
                let t0 = Instant::now();
                let heard = match wake_text(&cfg, &pcm, rate, &prompt).await {
                    Ok(t) => {
                        // timing only: the words are never logged
                        info!("wake check: {} ms of speech checked in {} ms", pcm.len() as u64 * 500 / rate as u64, t0.elapsed().as_millis());
                        t
                    }
                    Err(e) => {
                        warn!("wake word check: {e:#}");
                        continue;
                    }
                };
                // "stop", or "Hey Sprout, stop": whichever is busy stops, and nothing is said
                if let Some(id) = if on_desk { crate::companions::stopping(&me, &heard) } else { mine.iter().find_map(|p| find_wake(&heard, &p.0)).filter(|r| crate::companions::says_stop(r)).map(|_| me.clone()) } {
                    if (id.is_empty() || id == me) && stop_talking(&mut speaking) {
                        send(json!({"t": "say", "on": false}));
                    }
                    if on_desk {
                        halt(&id);
                    }
                    continue;
                }
                // (every Companion that listens hears it: one of them sees to it)
                let one_of_us = on_desk && crate::companions::several();
                let called = crate::companions::who_woke(&heard, &me, &mine, &theirs, &cfg);
                if let Some((Some(id), _, rest)) = &called {
                    if desk::first_to_hear(conn, true) {
                        info!("wake: another Companion was called by its name");
                        if rest.split_whitespace().count() < 2 {
                            crate::early::woken();
                            crate::companions::wake(id, true);
                        } else {
                            let rest = speech::hear(&cfg.voice, &pcm, rate).await.ok().and_then(|t| theirs.iter().filter(|o| o.0 == *id).find_map(|(_, p)| find_wake(&t, p))).unwrap_or(rest.clone());
                            crate::companions::chosen(id);
                            to_desk(&crate::companions::host_of(id).unwrap_or_else(|| id.clone()), Mic::Ask(rest, false, Default::default()));
                        }
                    }
                    continue;
                }
                let Some((_, by_name, mut rest)) = called else {
                    if others.iter().any(|p| find_wake(&heard, p).is_some()) {
                        info!("wake: another bot was called by its name");
                    }
                    continue;
                };
                ready();
                wakesrv::warm(&cfg.voice);
                apps::warm();
                let lend = !on_desk && app::hub().companion_uses_bot_mic() && me == crate::bots::MAIN && app::hub().lends_mic() && crate::bots::desk_first();
                // several bots heard it: the one that heard it best answers (or the one chosen to)
                if !on_desk && !by_name && !hearing.best().await {
                    info!("wake: another bot heard it better");
                    continue;
                }
                // when the companion and the bot both hear it, the companion takes it (it shows its
                // "!" and "?"): the bot waits a moment for the companion's own check to get in first
                let desk_first = crate::bots::desk_first();
                if !lend && !by_name && if on_desk { !desk_first } else { desk_first && app::hub().companion_hears_wake() } {
                    time::sleep(desk::COMPANION_FIRST).await;
                }
                if !lend && !desk::first_to_hear(conn, on_desk) && (!by_name || one_of_us) {
                    info!("wake: another bot heard it first");
                    continue;
                }
                if rest.split_whitespace().count() >= 2 && !cfg.voice.wake_stt.is_empty() {
                    // the question came in the same breath: the main model hears it more accurately
                    // (unless it's a plain command already)
                    let plain = cfg.voice.commands && !crate::routines::setting_up() && crate::aim::certain(&rest);
                    if let Some(t) = if plain { None } else { speech::hear(&cfg.voice, &pcm, rate).await.ok() } {
                        rest = mine.iter().find_map(|p| find_wake(&t, &p.0)).unwrap_or(rest);
                    }
                }
                if rest.split_whitespace().count() < 2 {
                    info!("wake: \"{}\", listening", cfg.voice.wake_phrase);
                    stop_talking(&mut speaking);
                    crate::early::woken();
                    if lend {
                        // the companion takes the question; the board only listens for it
                        let who = app::hub().box_desk();
                        if let Some(id) = &who {
                            app::hub().send_desk_to(id, json!({"t": "wake", "listen": true}));
                        }
                        board_listen(false, who);
                    } else if one_of_us {
                        crate::companions::wake(&if by_name { me.clone() } else { crate::companions::for_anyone(&me) }, by_name);
                    } else {
                        send(json!({"t": "wake", "listen": true}));
                    }
                    continue;
                }
                info!("wake: \"{}\" with a question ({} characters)", cfg.voice.wake_phrase, rest.len());
                if lend && app::hub().box_desk().is_some_and(|id| to_desk(&id, Mic::Ask(rest.clone(), false, Default::default()))) {
                    continue;
                }
                if one_of_us && by_name {
                    crate::companions::chosen(&me);
                } else if one_of_us {
                    let to = crate::companions::for_anyone(&me);
                    if to != me && to_desk(&to, Mic::Ask(rest.clone(), false, Default::default())) {
                        continue;
                    }
                }
                send(json!({"t": "wake", "listen": false}));
                send(json!({"t": "busy", "on": true}));
                if !answer!(asking!(), rest, cfg.voice.speak != "off") {
                    break;
                }
                send(json!({"t": "busy", "on": false}));
            }
            // Allow or Deny, for what Claude Code asked
            "permit" if !on_desk && !crate::bots::live(&me).is_some_and(|b| crate::bots::can_permit(&b)) => warn!("an answer from a bot that may not give one: {me}"),
            "permit" => crate::permit::answer(msg["id"].as_u64().unwrap_or(0), msg["a"].as_str().unwrap_or("")),
            // a button under a picture or a document, on a Companion
            "made_do" if me == crate::bots::DESK || crate::companions::is(&me) => {
                let (id, what) = (msg["id"].as_u64().unwrap_or(0) as u32, msg["a"].as_str().unwrap_or("").to_string());
                if let Err(e) = crate::bots::asked_on(&me, async { crate::may::act(id, &what) }).await {
                    send(json!({"t": "error", "text": e.to_string()}));
                }
            }
            "np_ctl" | "studio" if let Err(e) = crate::bots::asked_on(&me, async { crate::bots::check_pc() }).await => send(json!({"t": "error", "text": e.to_string()})),
            "np_ctl" => {
                let cmd = msg["cmd"].as_str().unwrap_or("").to_string();
                tokio::spawn(async move {
                    if let Err(e) = np_control(&cmd).await {
                        warn!("now playing: {e:#}");
                    }
                });
            }
            "cue" => {
                // the bot played a sound cue that's heard on the PC
                match msg["c"].as_u64().unwrap_or(0) {
                    c if !crate::quiet::lets_cue(&me, c, msg["ok"] == 1) => {}
                    9 => crate::party::popped(&cfg, &me, on_desk),
                    // both of them play it; once is enough. (The app's own update is on the companion alone.)
                    c @ 10..=14 if on_desk && app::hub().bot_connected() && !crate::desk::alone(c) => {}
                    c => cue_on_pc(&cfg, &me, c, msg["p"].as_u64().unwrap_or(100).clamp(50, 200) as u8),
                }
            }
            // your own sounds that this bot hasn't got yet
            "sounds_need" => crate::sounds::needed(&me, &msg["ids"], &out),
            // a countdown has ended (a focus session has its own way of saying so); the alarm is heard first
            "timer_done" if !focus::running() => {
                if on_desk && !crate::meeting::holding() {
                    crate::news::to(&me, crate::news::News::new("timer", "TIMER", "Time's up"));
                }
                party::after("timers", Duration::from_millis(1700));
            }
            // (nothing is being worked out any more: it only has talking to stop)
            // (one that's joined to others is stopped where the box is)
            "stop" if on_desk && crate::companions::host_of(&me).is_some_and(|h| h != me) => halt(&me),
            "stop" => {
                if stop_talking(&mut speaking) {
                    send(json!({"t": "say", "on": false}));
                }
                send(json!({"t": "nothing"}));
            }
            // Hear It, on an answer in the chat box
            "hear_it" if on_desk => match msg["text"].as_str().map(|t| t.chars().take(6000).collect::<String>()) {
                _ if cfg.voice.tts.is_empty() => send(json!({"t": "error", "text": "There's no voice set up yet: see Sound in the app."})),
                _ if crate::meeting::on() => send(json!({"t": "toast", "text": "Nothing is read out in Meeting Mode"})),
                Some(t) => say(&mut speaking, &cfg, &out, t),
                None => {}
            },
            // the speaker button in the chat box: Speak Typed Replies
            "speak_all" if on_desk => {
                if cfg.voice.speak == "off" {
                    send(json!({"t": "toast", "text": "Reading aloud is set to Never under Sound"}));
                } else if let Err(e) = app::hub().save(&json!({"voice": {"speak": if msg["on"] == true { "all" } else { "voice" }}})) {
                    send(json!({"t": "error", "text": e.to_string()}));
                }
            }
            "hush" => {
                crate::intercom::hush(&me);
                if stop_talking(&mut speaking) {
                    send(json!({"t": "say", "on": false}));
                }
            }
            "new_chat" => {
                // the middle button on the board
                if stop_talking(&mut speaking) {
                    send(json!({"t": "say", "on": false}));
                }
                crate::bots::asked_on(&me, claude.reset()).await;
                ready();
                info!("new chat (button on the board)");
                send(json!({"t": "toast", "text": "New chat"}));
            }
            // one of several AIs' answers: read it out, or carry on with the AI that gave it
            "all_hear" => match crate::askall::hear_it(&msg, &me) {
                Some(_) if cfg.voice.tts.is_empty() => send(json!({"t": "error", "text": "There's no voice set up yet: see Sound in the app."})),
                Some(t) => say(&mut speaking, &cfg, &out, t),
                None => send(json!({"t": "toast", "text": "That answer isn't kept any more"})),
            },
            "all_carry" => {
                stop_talking(&mut speaking);
                send(json!({"t": "say", "on": false}));
                if crate::bots::asked_on(&crate::companions::next_one(&me), crate::askall::carry_on(&msg, &me, &claude)).await {
                    ready();
                    send(json!({"t": "wake", "listen": true, "now": true}));
                } else {
                    send(json!({"t": "toast", "text": "That answer isn't kept any more"}));
                }
            }
            "all_next" if on_desk => all_next = msg["on"] == true,
            "all_cmp" if on_desk => {
                if let Err(e) = app::hub().save(&json!({"ask": {"compare": msg["on"] == true}})) {
                    send(json!({"t": "error", "text": e.to_string()}));
                }
            }
            // (sent just as its task group ended or began: it's for a chat that isn't the one here any more)
            "chat_load" if on_desk && msg.get("chat").is_some_and(|c| c.as_str() != crate::taskgroups::chat_of(&me).as_deref()) => {}
            "chat_load" if on_desk => {
                let short = |v: &Value| v.as_str().map(|s| s.chars().take(4000).collect::<String>());
                let turns: Vec<(String, String, String)> = msg["turns"].as_array().into_iter().flatten().filter_map(|t| Some((short(&t[0])?, short(&t[1])?, String::new()))).filter(|t| !crate::actions::stays_here(&t.0) && crate::docs::heard(&t.0).is_none()).collect();
                let keep = turns.len().saturating_sub(cfg.claude.history_turns);
                crate::bots::asked_on(&me, claude.load(turns[keep..].to_vec(), msg["pics"] == true)).await;
            }
            "studio" => {
                // the middle button, held for a second
                send(json!({"t": "toast", "text": studio::set(None)}));
            }
            "ping" => send(json!({"t": "pong"})),
            "net_ok" => {
                info!("the bot reached the bridge with its new Wi-Fi and PC details, and saved them");
                crate::history::note("The bot is using its new Wi-Fi and PC details", true);
                app::hub().event(json!({"k": "net", "ok": true, "msg": "The bot is using its new Wi-Fi and PC details"}));
            }
            "net_bad" => {
                warn!("the bot turned down the new Wi-Fi and PC details (incomplete or too long)");
                crate::history::note("The bot turned its new Wi-Fi and PC details down", false);
                app::hub().event(json!({"k": "net", "ok": false, "msg": "The bot turned the new details down: check them and save again"}));
            }
            _ => {}
        }
    }
    ends(conn);
    stop_talking(&mut speaking);
    if let Some(t) = stats_task {
        t.abort();
    }
    cc_task.abort();
    usage_task.abort();
    beat_task.abort();
    presence_task.abort();
    front_task.abort();
    if on_desk {
        app::hub().desk_gone(conn);
        crate::intercom::left(&me);
        DESKS.lock().unwrap().retain(|d| d.0 != conn);
    } else {
        app::hub().device_gone(conn);
        if !app::hub().here(&me) {
            crate::intercom::left(&me);
        }
    }
    crate::links::tell();
    // what's waiting to go out has a moment to, then the link is closed even if the bot isn't reading
    let stop = writer.abort_handle();
    tokio::spawn(async move {
        time::sleep(Duration::from_secs(5)).await;
        stop.abort();
    });
    info!("deskbot disconnected");
    Ok(())
}
