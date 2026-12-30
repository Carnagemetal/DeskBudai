//! The AI that answers questions: Claude, ChatGPT, Gemini or Grok, chosen in the companion app.
//!
//! - Claude: the `claude` command (Claude Code, signed in with your Claude plan), or an Anthropic
//!   API key.
//! - ChatGPT: the `codex` command (OpenAI's Codex CLI, signed in with your ChatGPT plan), or an
//!   OpenAI API key.
//! - Gemini: a Gemini API key, from Google AI Studio.
//! - Grok: an xAI API key.
//!
//! Sign-ins happen in the browser through each company's own tool; the bridge never sees a
//! password. API keys are kept in deskbot_keys.json next to the config and never sent to the app
//! window or the bot.

use std::{
    process::Stdio,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::Mutex,
    time,
};

/// Something that happens on the way to an answer.
pub enum Piece<'a> {
    /// more of the answer
    Text(&'a str),
    /// it has started thinking, and what it shares of its thoughts
    Thinking,
    Thought(&'a str),
    /// it wasn't something for this PC to do or answer: these AIs are being asked
    Ask(&'a [String]),
    /// something done along the way
    Step(String),
    /// the answer is only to be seen: not said, and no listening for a follow-up
    Quiet,
    /// several AIs are answering: a message about how that's going, for the bot (see askall.rs)
    All(Value),
    /// and something of theirs to read out
    Say(String),
    /// which AI this answer is from, to show under it
    By(String),
}
/// Told how an answer is coming along.
pub type OnText<'a> = Option<&'a (dyn Fn(Piece) + Send + Sync)>;

/// This Claude Code doesn't know how to share its thoughts.
static NO_THOUGHTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

use crate::{app::hub, pics::{self, Pic, Pics}, usage_from};

tokio::task_local! {
    /// asked of this platform, whichever is in use
    static AS: String;
}
/// The settings where this is being asked, for the platform it's being asked of.
fn cfg_now() -> std::sync::Arc<crate::Config> {
    let cfg = crate::bots::cfg_here();
    // (Local Only: everything that doesn't name an AI goes to the local one)
    match AS.try_with(|p| p.clone()).or_else(|e| if cfg.ai.local.only() { Ok(crate::ollama::ID.to_string()) } else { Err(e) }) {
        Ok(p) if p != cfg.ai.platform => {
            let mut c = (*cfg).clone();
            c.ai.platform = p;
            std::sync::Arc::new(c)
        }
        _ => cfg,
    }
}

/// The platforms, as named in the config, and how they are shown.
pub const PLATFORMS: [(&str, &str); 4] = [("claude", "Claude"), ("chatgpt", "ChatGPT"), ("gemini", "Gemini"), ("grok", "Grok")];

pub fn display_name(p: &str) -> &'static str {
    if p == crate::ollama::ID {
        return crate::ollama::NAME;
    }
    PLATFORMS.iter().find(|(k, _)| *k == p).map(|(_, n)| *n).unwrap_or("Claude")
}

/// The key file's name for each platform's API.
pub fn key_name(platform: &str) -> &'static str {
    match platform {
        "chatgpt" => "openai",
        "gemini" => "gemini",
        "grok" => "xai",
        _ => "anthropic",
    }
}

/// Which ways in each platform offers.
pub fn ways(platform: &str) -> &'static [&'static str] {
    match platform {
        "gemini" | "grok" => &["api"],
        _ => &["cli", "api"],
    }
}

/// How a platform is connected: "cli" (your plan, through its own command) or "api".
pub fn via(cfg: &crate::Config, platform: &str) -> String {
    if ways(platform).contains(&"cli") { cfg.ai.get(platform).via } else { "api".into() }
}

/// Is it set up: its command installed, or a key saved?
pub fn set_up(cfg: &crate::Config, platform: &str) -> bool {
    if via(cfg, platform) == "cli" {
        which::which(if platform == "chatgpt" { "codex" } else { "claude" }).is_ok()
    } else {
        hub().key(key_name(platform)).is_some() || (platform == "claude" && std::env::var("ANTHROPIC_API_KEY").is_ok())
    }
}

/// Effort levels each way understands ("" = the model's own default).
pub fn efforts(platform: &str, via: &str) -> &'static [&'static str] {
    match (platform, via) {
        ("claude", "cli") => &["low", "medium", "high", "xhigh", "max"],
        ("claude", _) => &["low", "medium", "high", "xhigh", "max"],
        ("chatgpt", "cli") => &["low", "medium", "high", "xhigh"],
        ("chatgpt", _) => &["minimal", "low", "medium", "high", "xhigh"],
        ("gemini", _) => &["minimal", "low", "medium", "high"],
        _ => &["low", "medium", "high", "xhigh"],
    }
}

pub struct Ai {
    http: reqwest::Client,
    /// the conversations: the first bot and the Companion share one (""), and each other bot has its own
    talks: std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<Talk>>>,
}

#[derive(Default)]
struct Talk {
    /// Holding this lock for a whole request means one question at a time.
    history: Mutex<Vec<Said>>,
    /// Claude Code, started and waiting for the next question
    warm: Mutex<Option<Warm>>,
    /// There have been pictures in it. An answer about one may say what was written in it, so nothing an AI says here has
    /// anything done until there's a new chat, even once the pictures have gone.
    marked: std::sync::atomic::AtomicBool,
    /// goes up when another conversation takes its place
    turned: std::sync::atomic::AtomicU32,
}

/// One thing said in a conversation. Bots and Companions with different AIs can share one, so an answer says whose it is.
#[derive(Clone)]
struct Said {
    user: bool,
    text: String,
    /// the platform that answered ("": not known, or several together)
    by: String,
    /// the pictures that went with a question
    pics: Pics,
}
impl Said {
    fn asked(text: impl Into<String>) -> Self {
        Said { user: true, text: text.into(), by: String::new(), pics: vec![] }
    }
    /// ... with the pictures it's being asked with
    fn asked_now(text: impl Into<String>) -> Self {
        Said { pics: pics::here().pics, ..Said::asked(text) }
    }
    fn answer(by: &str, text: impl Into<String>) -> Self {
        Said { user: false, text: text.into(), by: by.into(), pics: vec![] }
    }
}
/// The conversation as it's put to `me`: (is_user, text), with other AIs' answers marked as theirs.
fn as_told(h: &[Said], me: &str) -> Vec<(bool, String)> {
    for_ai(h, me).map(|s| (s.user, if s.user || s.by.is_empty() || s.by == me { s.text.clone() } else { said_by(&s.by, &s.text) })).collect()
}
/// What `me` may hear of it: what was asked of the local AI, and what it said, stays on this PC.
fn for_ai<'a>(h: &'a [Said], me: &str) -> impl Iterator<Item = &'a Said> {
    let local = |i: usize| h.get(i).is_some_and(|s| !s.user && s.by == crate::ollama::ID);
    let mine = me == crate::ollama::ID;
    h.iter().enumerate().filter(move |(i, s)| mine || !(local(*i) || s.user && local(i + 1))).map(|(_, s)| s)
}
/// The newest pictures in what `me` may hear of it.
fn pics_of(h: &[Said], me: &str) -> Pics {
    let l: Pics = for_ai(h, me).flat_map(|s| s.pics.iter().cloned()).collect();
    l[l.len().saturating_sub(pics::MOST)..].to_vec()
}

/// The instructions, and which AI it is: without that, some say they're another company's.
pub(crate) fn told(cfg: &crate::Config, platform: &str, model: &str) -> String {
    let (name, maker) = match platform {
        "chatgpt" => ("ChatGPT", "OpenAI"),
        "gemini" => ("Gemini", "Google"),
        "grok" => ("Grok", "xAI"),
        crate::ollama::ID => ("a local AI on this PC", "others and run by Ollama"),
        _ => ("Claude", "Anthropic"),
    };
    let model = if model.is_empty() { "You haven't been told which model.".to_string() } else { format!("The model is {model}.") };
    // (all on one line: it's also given on a command line)
    format!(
        "{} The AI answering is you: {name}, made by {maker}. {model} If you're asked which AI or model you are, say so, and never say you're any other. \
Earlier answers in the conversation may be from other AIs: one that starts with (Name answered) is from the AI named, not from you. Never start your own answer that way.",
        cfg.claude.system
    )
}

/// A Claude Code session kept open between questions. Starting the program takes seconds, so it's
/// started ahead of time, and it remembers the conversation itself.
struct Warm {
    child: Child,
    stdin: ChildStdin,
    out: Lines<BufReader<ChildStdout>>,
    /// the model, effort and instructions it was started with
    key: String,
    /// how many questions it has answered, and its last answer: if the conversation has moved on without it (another
    /// AI answered), it has to be told afresh
    turns: usize,
    last: String,
    used: Instant,
}

impl Warm {
    fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

/// One AI's answer when several are asked, or why there isn't one, and how long it took.
pub struct Reply {
    pub text: std::result::Result<String, String>,
    pub ms: u64,
}
/// What they agree on once they've compared notes, and where they don't.
pub struct Agreed {
    pub text: String,
    pub differ: String,
    pub ms: u64,
}
/// What happens on the way, when several are asked.
pub enum Heard<'a> {
    Got(usize, &'a Reply),
    Comparing,
    Agreed(&'a Agreed),
    /// time to show and say what there is (it can come twice)
    Show,
}
/// How long the others may take after the one that goes first, before its answer is shown without them.
const SLOW: Duration = Duration::from_secs(6);

/// An answer in the conversation that isn't from the AI in use says so.
fn said_by(ai: &str, answer: &str) -> String {
    format!("({} answered) {}", display_name(ai), crate::askall::safe(answer))
}

/// A waiting session is closed after this long without a question.
const WARM_FOR: Duration = Duration::from_secs(20 * 60);

/// The effort asked for: left to choose, Claude Code gives quick answers (a desk bot is asked short
/// questions, and more effort means more thinking before the first word).
fn claude_effort<'a>(model: &str, effort: &'a str) -> &'a str {
    if effort.is_empty() && !model.contains("haiku") { "low" } else { effort }
}

impl Ai {
    pub fn new() -> Self {
        // (a connection left open for long may have been closed at the other end: a new one is made instead)
        let http = reqwest::Client::builder().connect_timeout(Duration::from_secs(10)).pool_idle_timeout(Duration::from_secs(20)).tcp_keepalive(Duration::from_secs(15)).build().unwrap_or_default();
        Self { http, talks: Default::default() }
    }

    /// The conversation where this is being asked.
    fn talk(&self) -> std::sync::Arc<Talk> {
        self.talks.lock().unwrap().entry(crate::bots::talk_here()).or_default().clone()
    }

    pub async fn reset(&self) {
        crate::askall::carry_done();
        let t = self.talk();
        t.history.lock().await.clear();
        *t.warm.lock().await = None;
        t.marked.store(false, std::sync::atomic::Ordering::Relaxed);
        t.turned.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// The chat was cleared: its pictures aren't sent again with later questions, nor kept.
    pub async fn forget_pics(&self) {
        let t = self.talk();
        let mut had = false;
        for s in t.history.lock().await.iter_mut() {
            had |= !std::mem::take(&mut s.pics).is_empty();
        }
        if had {
            *t.warm.lock().await = None; // (that one has seen them)
        }
    }

    /// An old chat is being carried on: these are its last questions and answers, and who answered ("" if that isn't known).
    /// `marked`: there were pictures in it.
    pub async fn load(&self, turns: Vec<(String, String, String)>, marked: bool) {
        let t = self.talk();
        let mut h = t.history.lock().await;
        t.marked.store(marked, std::sync::atomic::Ordering::Relaxed);
        t.turned.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        h.clear();
        for (q, a, by) in turns {
            h.push(Said::asked(q));
            h.push(Said::answer(&by, a));
        }
        *t.warm.lock().await = None;
    }

    /// This conversation's questions and answers so far, as they were shown: without the hints that went with a question,
    /// or what the AI asked to have done. With who answered.
    pub async fn turns(&self) -> Vec<(String, String, String)> {
        let t = self.talk();
        let h = t.history.lock().await;
        h.chunks_exact(2).filter(|c| c[0].user && !c[1].user && !c[1].text.is_empty()).map(|c| (crate::actions::as_asked(&c[0].text, &cfg_now().voice.spoken_hint), crate::aicontrol::take(&c[1].text).0, c[1].by.clone())).filter(|t| !t.1.is_empty()).collect()
    }

    /// Get ready for a question that's on its way (someone is talking, or has just called it).
    pub async fn prepare(&self) {
        let cfg = cfg_now();
        if cfg.ai.local.on {
            crate::ollama::warm(&cfg).await;
            if cfg.ai.local.only() {
                return;
            }
        }
        let p = cfg.ai.get("claude");
        if cfg.ai.platform != "claude" || p.via == "api" || cfg.claude.backend == "echo" || !cfg.ai.keep_ready {
            return;
        }
        // busy with a question: it's plainly ready
        let t = self.talk();
        let Ok(mut w) = t.warm.try_lock() else { return };
        let system = told(&cfg, "claude", &p.model);
        let key = warm_key(&p.model, claude_effort(&p.model, &p.effort), &system);
        if let Some(x) = w.as_mut() {
            if x.key == key && x.alive() {
                x.used = Instant::now();
                return;
            }
        }
        *w = start_warm(&p.model, claude_effort(&p.model, &p.effort), &system).ok();
    }

    /// Close the waiting session when nothing has been asked for a while.
    pub async fn rest(&self) {
        loop {
            time::sleep(Duration::from_secs(60)).await;
            let l: Vec<_> = self.talks.lock().unwrap().values().cloned().collect();
            for t in l {
            let mut w = t.warm.lock().await;
            if w.as_ref().is_some_and(|x| x.used.elapsed() > WARM_FOR) {
                *w = None;
            }
            }
        }
    }

    pub async fn ask(&self, text: &str) -> Result<String> {
        self.ask_live(text, None).await
    }

    /// Ask this platform, whichever is in use.
    pub async fn ask_as(&self, platform: &str, text: &str, on: OnText<'_>) -> Result<String> {
        AS.scope(platform.into(), self.ask_live(text, on)).await
    }

    /// Ask, and hear the answer as it's written (where the platform in use can do that).
    pub async fn ask_live(&self, text: &str, on: OnText<'_>) -> Result<String> {
        let cfg = cfg_now();
        let t = self.talk();
        /// Takes the question out again unless it was answered, also when it's stopped half way.
        struct Asked<'a>(tokio::sync::MutexGuard<'a, Vec<Said>>, bool);
        impl Drop for Asked<'_> {
            fn drop(&mut self) {
                if !self.1 {
                    self.0.pop();
                }
            }
        }
        let mut a = Asked(t.history.lock().await, false);
        let h = &mut a.0;
        h.push(Said::asked_now(text));
        let keep = cfg.claude.history_turns * 2 + 1;
        if h.len() > keep {
            let n = h.len() - keep;
            h.drain(..n);
        }
        let reply = self.answer(&as_told(h, &cfg.ai.platform), &pics_of(h, &cfg.ai.platform), on).await?;
        let reply = clip(reply.trim(), cfg.claude.max_reply_chars);
        // (about a picture, whatever it asks to have done isn't kept either: it would be seen again with the next question)
        let safe = h.iter().any(|s| !s.pics.is_empty()) || t.marked.load(std::sync::atomic::Ordering::Relaxed);
        h.push(Said::answer(&cfg.ai.platform, if safe { crate::askall::safe(&reply) } else { reply.clone() }));
        a.1 = true;
        Ok(reply)
    }

    /// The same question to several AIs at once, then (if `compare`) each reads the others' answers and one writes what
    /// they agree on. `list` is each platform with the question as it's put to it. `aside`: outside the conversation.
    /// An error only if none of them answered.
    pub async fn ask_each(&self, list: &[(String, String)], compare: Option<&str>, aside: bool, hear: &(dyn Fn(Heard) + Send + Sync)) -> Result<(Vec<Option<Reply>>, Option<Agreed>)> {
        use futures_util::StreamExt;
        let cfg = cfg_now();
        let t = self.talk();
        let mut h = if aside { None } else { Some(t.history.lock().await) };
        let before: Vec<Said> = h.as_ref().map(|h| h[h.len().saturating_sub(cfg.claude.history_turns * 2)..].to_vec()).unwrap_or_default();
        let began = Instant::now();
        let put = |p: String, more: Vec<(bool, String)>, live: bool| {
            let mut turns = as_told(&before, &p);
            turns.extend(more);
            let mut seen = before.clone();
            seen.push(Said::asked_now(""));
            let seen = pics_of(&seen, &p);
            async move {
                let on = |_: Piece| {};
                let r = AS.scope(p, self.answer(&turns, &seen, if live { Some(&on) } else { None })).await;
                r.map(|a| clip(a.trim(), cfg_now().claude.max_reply_chars)).and_then(|a| if a.is_empty() { Err(anyhow!("no answer")) } else { Ok(a) })
            }
        };
        let mut all: Vec<Option<Reply>> = list.iter().map(|_| None).collect();
        let mut going: futures_util::stream::FuturesUnordered<_> = list
            .iter()
            .enumerate()
            .map(|(i, (p, q))| {
                let one = put(p.clone(), vec![(true, q.clone())], !aside);
                async move { (i, one.await) }
            })
            .collect();
        // the first one's answer isn't kept waiting for long by a slow one
        let mut show_at = None::<Instant>;
        loop {
            let next = match show_at {
                Some(at) => match time::timeout(at.saturating_duration_since(Instant::now()), going.next()).await {
                    Ok(x) => x,
                    Err(_) => {
                        hear(Heard::Show);
                        show_at = Some(Instant::now() + Duration::from_secs(86_400)); // (once is enough)
                        continue;
                    }
                },
                None => going.next().await,
            };
            let Some((i, r)) = next else { break };
            if let Err(e) = &r {
                tracing::warn!("{} didn't answer: {e:#}", display_name(&list[i].0));
            }
            let r = Reply { ms: began.elapsed().as_millis() as u64, text: r.map_err(|e| e.to_string().chars().take(200).collect()) };
            hear(Heard::Got(i, &r));
            if show_at.is_none() && compare.is_none() && i == 0 && r.text.is_ok() {
                show_at = Some(Instant::now() + SLOW);
            }
            all[i] = Some(r);
        }
        drop(going);
        let good: Vec<(String, String, String)> =
            all.iter().zip(list).filter_map(|(r, (p, q))| Some((p.clone(), q.clone(), crate::askall::safe(r.as_ref()?.text.as_ref().ok()?)))).collect();
        if good.is_empty() {
            bail!("{}", all.iter().flatten().find_map(|r| r.text.as_ref().err()).map_or("nobody answered", |e| e.as_str()));
        }
        let mut agreed = None;
        if let Some(writer) = compare.filter(|_| good.len() > 1) {
            hear(Heard::Comparing);
            let notes = futures_util::future::join_all(good.iter().enumerate().map(|(i, (p, q, a))| {
                let others: Vec<(&str, &str)> = good.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, (p, _, a))| (display_name(p), a.as_str())).collect();
                put(p.clone(), vec![(true, q.clone()), (false, a.clone()), (true, crate::askall::read_these(&others))], false)
            }))
            .await;
            let told: Vec<(&str, &str, String)> = good.iter().zip(notes).map(|((p, _, a), n)| (display_name(p), a.as_str(), n.map(|n| crate::askall::safe(&n)).unwrap_or_default())).collect();
            let (p, q, _) = good.iter().find(|g| g.0 == writer).unwrap_or(&good[0]);
            match put(p.clone(), vec![(true, crate::askall::write_this(q, &told))], false).await {
                Ok(r) => {
                    let (text, differ) = crate::askall::agreed(&crate::askall::safe(&r));
                    let a = Agreed { text, differ, ms: began.elapsed().as_millis() as u64 };
                    hear(Heard::Agreed(&a));
                    agreed = Some(a);
                }
                // each one's own answer is still there to see
                Err(e) => tracing::warn!("comparing notes: {e:#}"),
            }
        }
        hear(Heard::Show);
        if let Some(h) = h.as_mut() {
            // it's carried on from the agreed answer, or the one that goes first
            let (at, main) = all.iter().enumerate().find_map(|(i, r)| Some((i, r.as_ref()?.text.as_ref().ok()?.clone()))).expect("one answered");
            let names: Vec<&str> = good.iter().map(|g| display_name(&g.0)).collect();
            let own = agreed.is_none() && list[at].0 == cfg.ai.platform;
            h.push(Said::asked_now(list[at].1.clone()));
            let safe = h.iter().any(|s| !s.pics.is_empty()) || t.marked.load(std::sync::atomic::Ordering::Relaxed);
            h.push(match &agreed {
                Some(a) => Said::answer("", format!("(What {} agreed) {}", names.join(", "), a.text)),
                None if safe => Said::answer(&list[at].0, crate::askall::safe(&main)),
                None => Said::answer(&list[at].0, main),
            });
            let keep = cfg.claude.history_turns * 2;
            if h.len() > keep {
                let n = h.len() - keep;
                h.drain(..n);
            }
            if !own {
                *t.warm.lock().await = None; // it hasn't heard this one
            }
        }
        drop(h);
        if !aside {
            self.prepare().await;
        }
        Ok((all, agreed))
    }

    /// Something said before goes with a question to one of these cloud AIs.
    pub async fn earlier(&self, list: &[String]) -> bool {
        let t = self.talk();
        let h = t.history.lock().await;
        list.iter().any(|p| p != crate::ollama::ID && !as_told(&h, p).is_empty())
    }

    /// There are pictures in this conversation, or with this question.
    pub async fn looking(&self) -> bool {
        !pics::here().pics.is_empty() || self.talk().history.lock().await.iter().any(|s| !s.pics.is_empty())
    }
    /// Which conversation this is: another number once there's a new one, or an old one is carried on.
    pub fn which_talk(&self) -> u32 {
        self.talk().turned.load(std::sync::atomic::Ordering::Relaxed)
    }
    /// No AI may have anything done here: there are pictures in the conversation, or there were.
    pub async fn hands_off(&self) -> bool {
        let t = self.talk();
        if self.looking().await {
            t.marked.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        t.marked.load(std::sync::atomic::Ordering::Relaxed)
    }
    /// The pictures each of these would get with this question.
    pub async fn would_see(&self, list: &[String]) -> Vec<(String, Pics)> {
        let mut h = self.talk().history.lock().await.clone();
        h.push(Said::asked_now(""));
        list.iter().map(|p| (p.clone(), pics_of(&h, p))).collect()
    }

    /// The conversation goes on from `ai`'s answer to `q`, if that was the last question.
    pub async fn from_here(&self, q: &str, ai: &str, answer: &str) {
        let t = self.talk();
        let mut h = t.history.lock().await;
        let n = h.len();
        if n < 2 || !h[n - 2].text.starts_with(q) {
            h.push(Said::asked(q));
            h.push(Said::answer(ai, ""));
        }
        if let Some(last) = h.last_mut() {
            // (as everywhere else: with pictures in it, nothing it asks to have done is kept)
            let safe = t.marked.load(std::sync::atomic::Ordering::Relaxed);
            *last = Said::answer(ai, if safe { crate::askall::safe(answer) } else { answer.into() });
        }
        *t.warm.lock().await = None;
    }

    /// Ask the platform in use, with the conversation so far and the pictures in it.
    async fn answer(&self, h: &[(bool, String)], imgs: &[std::sync::Arc<Pic>], on: OnText<'_>) -> Result<String> {
        let cfg = cfg_now();
        if cfg.claude.backend == "echo" {
            // for testing without any AI
            let last = h.last().map(|x| x.1.as_str()).unwrap_or("");
            let r = format!("echo{}: {}", match imgs.len() { 0 => String::new(), 1 => " (with a picture)".into(), n => format!(" (with {n} pictures)") }, last.chars().take(200).collect::<String>());
            if let Some(on) = on {
                for w in r.split_inclusive(' ') {
                    time::sleep(Duration::from_millis(40)).await;
                    on(Piece::Text(w));
                }
            }
            return Ok(r);
        }
        let platform = cfg.ai.platform.as_str();
        if platform == crate::ollama::ID {
            return crate::ollama::answer(&cfg, h, imgs, on).await;
        }
        // the one place where anything leaves for a cloud AI: may it?
        let leave = crate::ollama::may_leave(&cfg, display_name(platform), h.last().map_or("", |x| x.1.as_str()), h.len() > 1);
        // (asked about a picture, the question that goes with it isn't asked about as well)
        if pics::may_go(&[(platform.to_string(), imgs.to_vec())]).await? { crate::ollama::let_go(leave).await? } else { leave.await? }
        let mut h = h.to_vec();
        if let (false, Some(last)) = (imgs.is_empty(), h.last_mut()) {
            last.1 = format!("{}\n\n{}", pics::note(imgs), last.1);
        }
        let h = h.as_slice();
        let p = cfg.ai.get(platform);
        match (platform, p.via.as_str()) {
            ("claude", "api") => self.anthropic(h, &p.model, &p.effort, imgs).await,
            ("claude", _) => {
                let effort = claude_effort(&p.model, &p.effort);
                if let (Some(on), true) = (on, cfg.ai.keep_ready) {
                    let mut r = self.claude_live(h, &p.model, effort, imgs, on).await;
                    if r.is_err() && !NO_THOUGHTS.swap(true, std::sync::atomic::Ordering::Relaxed) {
                        // an older one may not take the option for sharing its thoughts: try without
                        r = self.claude_live(h, &p.model, effort, imgs, on).await;
                    }
                    match r {
                        Ok(r) => return r,
                        // it never got going (an older Claude Code, say): the usual way still works
                        Err(e) => tracing::warn!("Claude, kept ready: {e:#}; asking the usual way"),
                    }
                }
                self.claude_cli(h, &p.model, effort, true, imgs).await
            }
            ("chatgpt", "api") => self.openai_like(&base("DESKBOT_OPENAI_BASE", "https://api.openai.com/v1"), key_name("chatgpt"), h, &p.model, &p.effort, imgs).await,
            ("chatgpt", _) => self.codex_cli(h, &p.model, &p.effort, true, imgs).await,
            ("gemini", _) => self.openai_like(&gemini_base(), key_name("gemini"), h, &p.model, &p.effort, imgs).await,
            _ => self.openai_like(&base("DESKBOT_XAI_BASE", "https://api.x.ai/v1"), key_name("grok"), h, &p.model, &p.effort, imgs).await,
        }
    }

    /// One question on its own, outside the conversation (for the clipboard buttons).
    pub async fn ask_once(&self, text: &str) -> Result<String> {
        Ok(self.answer(&[(true, text.to_string())], &[], None).await?.trim().to_string())
    }

    /// A question about a picture (a screenshot), outside the conversation.
    pub async fn ask_image(&self, text: &str, img: &std::path::Path) -> Result<String> {
        let cfg = cfg_now();
        // (its own button is the yes to that)
        let pic = Pic::screen(img)?;
        let r = pics::let_go(vec![(cfg.ai.platform.clone(), vec![pic.clone()])], self.answer(&[(true, text.to_string())], &[pic], None)).await?;
        Ok(clip(r.trim(), cfg.claude.max_reply_chars))
    }

    /// Ask the session that's kept ready. The outer error means nothing was asked or answered, so
    /// it's safe to ask another way; the inner one is Claude's own.
    async fn claude_live(&self, h: &[(bool, String)], model: &str, effort: &str, imgs: &[std::sync::Arc<Pic>], on: &(dyn Fn(Piece) + Send + Sync)) -> Result<Result<String>> {
        let cfg = cfg_now();
        let system = told(&cfg, "claude", model);
        let key = warm_key(model, effort, &system);
        let t = self.talk();
        let mut slot = t.warm.lock().await;
        // taken out while it's in use: if this is cut short, it closes and the next one starts afresh
        let waiting = slot.take().and_then(|mut w| (w.key == key && w.alive()).then_some(w));
        let mut w = match waiting {
            Some(w) => w,
            None => start_warm(model, effort, &system)?,
        };
        // a session that has been in the conversation only needs the new question
        // (one whose last answer asked for something, in a chat with pictures, starts afresh without that)
        let known = w.turns > 0 && h.len() >= 3 && (h[h.len() - 2].1 == w.last || !w.last.contains("[[") && h[h.len() - 2].1 == crate::askall::safe(&w.last));
        if w.turns > 0 && !known {
            w = start_warm(model, effort, &system)?;
        }
        let q = if known { h.last().map(|x| x.1.clone()).unwrap_or_default() } else { transcript(h, cfg.bot_name()) };
        // (it still has the pictures it was given earlier)
        let new = pics::here().pics;
        let msg = in_blocks(if known { &new } else { imgs }, &q) + "\n";
        w.stdin.write_all(msg.as_bytes()).await.context("asking Claude")?;
        w.stdin.flush().await.context("asking Claude")?;
        let until = Instant::now() + Duration::from_secs(cfg.claude.timeout_s);
        let mut any = false;
        let mut asked = model.to_string();
        loop {
            let line = match time::timeout(until.saturating_duration_since(Instant::now()), w.out.next_line()).await {
                Err(_) => return Ok(Err(anyhow!("Claude took too long"))),
                Ok(Ok(Some(l))) => l,
                _ if any => return Ok(Err(anyhow!("Claude stopped in the middle of its answer: ask again"))),
                _ => bail!("the session closed"),
            };
            let Ok(m) = serde_json::from_str::<Value>(&line) else { continue };
            match m["type"].as_str() {
                Some("stream_event") => {
                    let ev = &m["event"];
                    match (ev["type"].as_str(), ev["delta"]["type"].as_str()) {
                        (Some("content_block_start"), _) if ev["content_block"]["type"] == "thinking" => on(Piece::Thinking),
                        (Some("content_block_delta"), Some("thinking_delta")) => on(Piece::Thought(ev["delta"]["thinking"].as_str().unwrap_or(""))),
                        (Some("content_block_delta"), Some("text_delta")) => {
                            any = true;
                            on(Piece::Text(ev["delta"]["text"].as_str().unwrap_or("")));
                        }
                        _ => {}
                    }
                }
                Some("system") => asked = m["model"].as_str().map_or(asked, String::from),
                Some("rate_limit_event") => claude_usage(&m["rate_limit_info"], &asked),
                Some("result") => {
                    let u = &m["usage"];
                    let n = |k: &str| u[k].as_u64().unwrap_or(0);
                    crate::usage::add_tokens("claude", n("input_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens"), n("output_tokens"));
                    let text = m["result"].as_str().unwrap_or("").to_string();
                    if m["is_error"].as_bool().unwrap_or(false) {
                        // the session goes too: the next question starts a new one
                        return Ok(Err(anyhow!("{}", text.lines().last().filter(|l| !l.is_empty()).unwrap_or("claude failed"))));
                    }
                    w.turns += 1;
                    w.last = clip(text.trim(), cfg.claude.max_reply_chars);
                    w.used = Instant::now();
                    // a long conversation makes each question slower: start over with the last few turns
                    *slot = if w.turns >= cfg.claude.history_turns.max(4) { start_warm(model, effort, &system).ok() } else { Some(w) };
                    return Ok(Ok(text));
                }
                _ => {}
            }
        }
    }

    /// `claude -p` with every tool disabled: it uses the account you signed in with.
    async fn claude_cli(&self, h: &[(bool, String)], model: &str, effort: &str, count: bool, imgs: &[std::sync::Arc<Pic>]) -> Result<String> {
        let cfg = cfg_now();
        let exe = which::which("claude").map_err(|_| anyhow!("the `claude` command isn't installed: install Claude Code, then Sign in on the AI and usage page"))?;
        let mut cmd = Command::new(exe);
        cmd.env(crate::sessions::OWN, "1");
        // somewhere of its own, so it doesn't read a project's notes with every question
        let dir = std::env::temp_dir().join("deskbot-claude");
        std::fs::create_dir_all(&dir)?;
        // no tools and none of your own MCP servers. A picture goes inside the question, so it needs no way to read files:
        // words in a screenshot can't send it looking for others
        cmd.args(["-p", "--tools", "", "--strict-mcp-config"]).current_dir(dir);
        if !imgs.is_empty() {
            cmd.args(["--input-format", "stream-json"]);
        }
        cmd.args(["--setting-sources", "", "--no-session-persistence", "--system-prompt"])
            .arg(told(&cfg, "claude", model))
            .args(["--output-format", "stream-json", "--verbose"]);
        if !model.is_empty() {
            cmd.args(["--model", model]);
        }
        if !effort.is_empty() {
            cmd.args(["--effort", effort]);
        }
        // make sure the plan sign-in is used, not a stray API key
        cmd.env_remove("ANTHROPIC_API_KEY");
        let mut prompt = transcript(h, cfg.bot_name());
        if !imgs.is_empty() {
            prompt = in_blocks(imgs, &prompt) + "\n";
        }
        let out = run_with_stdin(cmd, &prompt, cfg.claude.timeout_s, "Claude").await?;
        // one JSON message per line: the answer is in "result"; "rate_limit_event" messages say how
        // much of the plan's 5-hour and weekly limits is used
        let stdout = String::from_utf8_lossy(&out.stdout);
        let (mut answer, mut failed) = (None, None);
        let mut summary = String::new();
        let mut asked = model.to_string();
        for line in stdout.lines() {
            let Ok(m) = serde_json::from_str::<Value>(line) else { continue };
            // message types and usage figures only, never the question or the answer
            summary.push_str(&format!("{} {}", m["type"].as_str().unwrap_or("?"), m["subtype"].as_str().unwrap_or("")));
            if m["type"] == "rate_limit_event" {
                summary.push_str(&format!(" {}", m["rate_limit_info"]));
            }
            summary.push('\n');
            match m["type"].as_str() {
                Some("result") => {
                    let u = &m["usage"];
                    let n = |k: &str| u[k].as_u64().unwrap_or(0);
                    if count {
                        crate::usage::add_tokens("claude", n("input_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens"), n("output_tokens"));
                    }
                    if m["is_error"].as_bool().unwrap_or(false) {
                        failed = m["result"].as_str().map(String::from).or(Some("claude failed".into()));
                    } else {
                        answer = m["result"].as_str().map(String::from);
                    }
                }
                Some("system") => asked = m["model"].as_str().map_or(asked, String::from),
                Some("rate_limit_event") => claude_usage(&m["rate_limit_info"], &asked),
                _ => {}
            }
        }
        let _ = std::fs::write(std::env::current_dir().unwrap_or_default().join("last_claude_run.txt"), &summary);
        if let Some(a) = answer {
            return Ok(a);
        }
        if let Some(f) = failed {
            bail!("{}", f.lines().last().unwrap_or("claude failed"));
        }
        bail!("{}", last_line(&out))
    }

    /// `codex exec`: OpenAI's Codex CLI signed in with ChatGPT. Read-only sandbox in an empty folder,
    /// so it can't change anything on the PC; the answer is the last agent message.
    async fn codex_cli(&self, h: &[(bool, String)], model: &str, effort: &str, count: bool, imgs: &[std::sync::Arc<Pic>]) -> Result<String> {
        let cfg = cfg_now();
        let exe = which::which("codex").map_err(|_| anyhow!("the `codex` command isn't installed: run `npm i -g @openai/codex`, then Sign in on the AI and usage page"))?;
        let dir = std::env::temp_dir().join("deskbot-codex");
        let _ = std::fs::create_dir_all(&dir);
        let mut cmd = Command::new(exe);
        cmd.env(crate::sessions::OWN, "1");
        cmd.arg("exec");
        // (first, with an option after them: it takes everything up to the next one as a picture)
        let files = imgs.iter().map(|p| p.file()).collect::<Result<Vec<_>>>()?;
        for f in &files {
            cmd.arg("-i").arg(&f.0);
        }
        cmd.args(["--skip-git-repo-check", "--sandbox", "read-only", "--json"]);
        // (until there's a new chat: what an answer quoted from a picture is still there once the picture has gone)
        let careful = !imgs.is_empty() || self.talk().marked.load(std::sync::atomic::Ordering::Relaxed);
        if careful {
            // (words in a picture mustn't get it to read files here, or look anything up,
            // nor use whatever tools have been added to it: a Codex too old to know this one says so, and gets no picture)
            cmd.arg("--ignore-user-config");
            for off in CODEX_OFF {
                cmd.args(["-c", &format!("features.{off}=false")]);
            }
            cmd.args(["-c", "web_search=\"disabled\""]);
        }
        if !model.is_empty() {
            cmd.args(["-m", model]);
        }
        if !effort.is_empty() {
            cmd.args(["-c", &format!("model_reasoning_effort={effort}")]);
        }
        // the prompt comes on stdin ("-"), which is safe for any text
        cmd.arg("-").current_dir(&dir);
        let prompt = format!("{}\n\n{}", told(&cfg, "chatgpt", model), transcript(h, "Assistant"));
        let out = run_with_stdin(cmd, &prompt, cfg.claude.timeout_s, "ChatGPT").await?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        let (mut answer, mut failed) = (None::<String>, None::<String>);
        let mut tokens = None::<(u64, u64)>;
        for line in stdout.lines() {
            let Ok(m) = serde_json::from_str::<Value>(line) else { continue };
            if m["type"] == "item.completed" && m["item"]["type"] == "agent_message" {
                if let Some(t) = m["item"]["text"].as_str() {
                    answer = Some(t.to_string());
                }
            }
            if matches!(m["type"].as_str(), Some("error") | Some("turn.failed")) {
                failed = m["message"].as_str().or(m["error"]["message"].as_str()).map(String::from).or(Some("codex failed".into()));
            }
            codex_usage(&m);
            // tokens: "turn.completed" carries the run's total; older Codex sends "last_token_usage"
            let u = if m["type"] == "turn.completed" { &m["usage"] } else { &m["info"]["last_token_usage"] };
            if let (Some(i), Some(o)) = (u["input_tokens"].as_u64(), u["output_tokens"].as_u64()) {
                if m["type"] == "turn.completed" || tokens.is_none() {
                    tokens = Some((i, o));
                }
            }
        }
        if let (Some((i, o)), true) = (tokens, count) {
            crate::usage::add_tokens("chatgpt", i, o);
        }
        if let Some(a) = answer {
            // its answers don't say how much of the plan is used, so that's asked for
            tokio::spawn(fresh_limits(60));
            return Ok(a);
        }
        if let Some(f) = failed {
            bail!("{f}");
        }
        if careful && String::from_utf8_lossy(&out.stderr).contains("--ignore-user-config") {
            bail!("the `codex` command here is too old to be safe in a chat with pictures: run `npm i -g @openai/codex` to update it, or press New Chat to go on without them");
        }
        bail!("{}", last_line(&out))
    }

    /// Fresh plan limits. Codex is simply asked for them. Claude gets a tiny question through the plan sign-in (its reply
    /// carries the 5-hour and weekly figures), of the smallest model, which isn't counted as the bot's own tokens.
    pub async fn probe(&self, platform: &str) -> Result<()> {
        let cfg = cfg_now();
        if via(&cfg, platform) == "api" {
            bail!("API keys have no 5-hour or weekly limits to check");
        }
        if platform == "chatgpt" {
            return codex_limits().await;
        }
        self.claude_cli(&[(true, "Reply with just the word OK.".to_string())], "haiku", "", false, &[]).await?;
        // whose limit is whose: Claude Code may know. It's a second start of the program, so not every time
        static TRIED: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
        let now = crate::usage::now();
        if crate::usage::unnamed("claude") && now - TRIED.load(std::sync::atomic::Ordering::Relaxed) > 6 * 3600 {
            TRIED.store(now, std::sync::atomic::Ordering::Relaxed);
            crate::models::claude(true).await;
        }
        Ok(())
    }

    /// The Anthropic API with a key from the app (or ANTHROPIC_API_KEY).
    async fn anthropic(&self, h: &[(bool, String)], model: &str, effort: &str, imgs: &[std::sync::Arc<Pic>]) -> Result<String> {
        let cfg = cfg_now();
        let key = hub().key("anthropic").or_else(|| std::env::var("ANTHROPIC_API_KEY").ok()).ok_or_else(|| anyhow!("no Anthropic API key: add one on the AI and usage page"))?;
        let model = if model.starts_with("claude-") { model.to_string() } else { cfg.claude.api_model.clone() };
        let mut messages: Vec<Value> = h.iter().map(|(u, t)| json!({"role": if *u { "user" } else { "assistant" }, "content": t})).collect();
        if let (false, Some(last)) = (imgs.is_empty(), messages.last_mut()) {
            last["content"] = blocks(imgs, last["content"].as_str().unwrap_or(""));
        }
        let mut body = json!({"model": model, "max_tokens": 1024, "system": told(&cfg, "claude", &model), "messages": messages});
        if !effort.is_empty() {
            body["output_config"] = json!({"effort": effort});
        }
        let req = self
            .http
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .timeout(Duration::from_secs(cfg.claude.timeout_s));
        let resp = sent("Claude", req).await?;
        crate::usage::from_headers("claude", resp.headers());
        let r = read("Claude", resp).await?;
        if let Some(e) = r["error"]["message"].as_str() {
            bail!("{}", hide_keys(e));
        }
        crate::usage::add_ask("claude");
        let n = |k: &str| r["usage"][k].as_u64().unwrap_or(0);
        crate::usage::add_tokens("claude", n("input_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens"), n("output_tokens"));
        Ok(r["content"].as_array().map(|a| a.iter().filter_map(|b| b["text"].as_str()).collect::<String>()).unwrap_or_default())
    }

    /// OpenAI, Google and xAI share the chat completions format.
    async fn openai_like(&self, base: &str, key_id: &str, h: &[(bool, String)], model: &str, effort: &str, imgs: &[std::sync::Arc<Pic>]) -> Result<String> {
        let cfg = cfg_now();
        let (name, platform) = match key_id {
            "xai" => ("xAI", "grok"),
            "gemini" => ("Gemini", "gemini"),
            _ => ("OpenAI", "chatgpt"),
        };
        let key = hub().key(key_id).ok_or_else(|| anyhow!("no {name} API key: add one on the AI and usage page"))?;
        if model.is_empty() {
            bail!("pick a model on the AI and usage page");
        }
        let mut messages = vec![json!({"role": "system", "content": told(&cfg, platform, model)})];
        messages.extend(h.iter().map(|(u, t)| json!({"role": if *u { "user" } else { "assistant" }, "content": t})));
        if let (false, Some(last)) = (imgs.is_empty(), messages.last_mut()) {
            let mut l = vec![json!({"type": "text", "text": last["content"]})];
            l.extend(imgs.iter().map(|p| json!({"type": "image_url", "image_url": {"url": format!("data:{};base64,{}", p.kind, p.base64())}})));
            last["content"] = json!(l);
        }
        let mut body = json!({"model": model, "messages": messages});
        if !effort.is_empty() {
            body["reasoning_effort"] = json!(effort);
        }
        let req = self
            .http
            .post(format!("{base}/chat/completions"))
            .bearer_auth(key)
            .json(&body)
            .timeout(Duration::from_secs(cfg.claude.timeout_s));
        let who = display_name(platform);
        let resp = sent(who, req).await?;
        crate::usage::from_headers(platform, resp.headers());
        let r = read(who, resp).await?;
        if let Some(e) = api_error(&r) {
            bail!("{}", hide_keys(e));
        }
        crate::usage::add_ask(platform);
        crate::usage::add_tokens(platform, r["usage"]["prompt_tokens"].as_u64().unwrap_or(0), r["usage"]["completion_tokens"].as_u64().unwrap_or(0));
        r["choices"][0]["message"]["content"].as_str().map(String::from).ok_or_else(|| anyhow!("{name} sent no answer"))
    }

    /// The models a platform offers: from its API when there is a key, else the CLI's names.
    pub async fn models(&self, platform: &str, via: &str) -> Result<Vec<String>> {
        let suggest = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        if via == "cli" {
            return Ok(match platform {
                "claude" => suggest(&["opus", "sonnet", "haiku", "fable"]),
                // Codex picks its own default; type another name if you want one
                _ => vec![],
            });
        }
        let (url, key) = match platform {
            "claude" => ("https://api.anthropic.com/v1/models?limit=100".to_string(), hub().key("anthropic").or_else(|| std::env::var("ANTHROPIC_API_KEY").ok())),
            "chatgpt" => (format!("{}/models", base("DESKBOT_OPENAI_BASE", "https://api.openai.com/v1")), hub().key("openai")),
            "gemini" => (format!("{}/models", gemini_base()), hub().key("gemini")),
            _ => (format!("{}/models", base("DESKBOT_XAI_BASE", "https://api.x.ai/v1")), hub().key("xai")),
        };
        let key = key.ok_or_else(|| anyhow!("add an API key first"))?;
        let mut req = self.http.get(&url).timeout(Duration::from_secs(15));
        req = if platform == "claude" { req.header("x-api-key", key).header("anthropic-version", "2023-06-01") } else { req.bearer_auth(key) };
        let r = sent(display_name(platform), req).await?;
        let status = r.status();
        let v: Value = r.json().await.unwrap_or(Value::Null);
        if !status.is_success() {
            bail!("{}", hide_keys(api_error(&v).unwrap_or(status.as_str())));
        }
        let mut ids: Vec<String> = v["data"].as_array().map(|a| a.iter().filter_map(|m| m["id"].as_str().map(String::from)).collect()).unwrap_or_default();
        if platform == "chatgpt" {
            // only models that chat
            let skip = ["embedding", "tts", "whisper", "dall-e", "image", "audio", "realtime", "transcribe", "moderation", "search", "davinci", "babbage", "sora", "computer-use"];
            ids.retain(|id| (id.starts_with("gpt-") || id.starts_with('o') || id.starts_with("chatgpt")) && !skip.iter().any(|s| id.contains(s)));
        }
        if platform == "gemini" {
            ids = gemini_chats(ids);
        }
        if platform == "grok" {
            ids.retain(|id| !id.contains("image") && !id.contains("imagine") && !id.contains("vision"));
        }
        ids.sort();
        ids.dedup();
        Ok(ids)
    }
}

/// It can't answer just now, and may in a moment.
fn busy(s: u16) -> bool {
    matches!(s, 500 | 502 | 503 | 504 | 529)
}
/// An error and everything under it, for the log. Never the address: reqwest's own words have it, and they'd be shown.
fn why(e: reqwest::Error) -> String {
    let e = e.without_url();
    let mut t = e.to_string();
    let mut under = std::error::Error::source(&e);
    while let Some(u) = under {
        t.push_str(&format!(": {u}"));
        under = u.source();
    }
    t
}
/// It was asked twice, and still nothing came of it: what to say.
#[derive(Debug)]
pub struct Twice(String);
impl std::fmt::Display for Twice {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Twice {}
/// An AI's service couldn't be connected to, and nothing has got through since; or Windows said that the
/// internet has gone (`internet.rs`).
static CUT_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(crate) fn cut_off() {
    CUT_OFF.store(true, std::sync::atomic::Ordering::Relaxed);
}
/// This can be reached (again: then it's told, once, unless the No Internet animation is showing it).
pub(crate) fn online(who: &str) {
    if CUT_OFF.swap(false, std::sync::atomic::Ordering::Relaxed) && !crate::nonet::shown() {
        crate::news::tell(&[], crate::news::News::new("internet", "BACK ONLINE", format!("{who} can be reached again")));
    }
}
/// Send this to an AI's API. If it can't be reached, or it's too busy, it's tried once more; then it's said plainly, with
/// the cause in the log.
async fn sent(who: &str, req: reqwest::RequestBuilder) -> Result<reqwest::Response> {
    let (mut req, mut again) = (req.try_clone().context("asking")?, Some(req));
    loop {
        let (slow, wait) = match req.send().await {
            Ok(r) if !busy(r.status().as_u16()) => {
                online(who);
                return Ok(r);
            }
            Ok(r) if again.is_none() => return Ok(r),
            Ok(r) => {
                tracing::warn!("{who} is too busy ({}): trying once more", r.status());
                (false, 1500)
            }
            Err(e) => {
                let slow = e.is_timeout() && !e.is_connect();
                if e.is_connect() {
                    CUT_OFF.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                tracing::warn!("{who} couldn't be reached: {}", why(e));
                (slow, 300)
            }
        };
        match again.take() {
            _ if slow => bail!("{who} took too long to answer. Try again."),
            Some(r) => req = r,
            None => return Err(Twice(format!("I couldn't reach {who}. Check the internet connection, then try again.")).into()),
        }
        time::sleep(Duration::from_millis(wait)).await;
    }
}
/// What an API answered.
async fn read(who: &str, r: reqwest::Response) -> Result<Value> {
    let status = r.status();
    let v = r.json::<Value>().await;
    if busy(status.as_u16()) {
        let said = hide_keys(v.as_ref().ok().and_then(api_error).unwrap_or("")).chars().take(200).collect::<String>();
        tracing::warn!("{who} is still too busy ({status}): {said}");
        return Err(Twice(format!("{who} is very busy right now. Try again in a minute.")).into());
    }
    v.map_err(|e| {
        let slow = e.is_timeout();
        tracing::warn!("{who}'s answer couldn't be read ({status}): {}", why(e));
        anyhow!("{}", if slow { format!("{who} took too long to answer. Try again.") } else { format!("{who}'s answer didn't come through. Try again.") })
    })
}

/// The model to start with when a key has just been saved: the newest of the platform's quick, everyday ones.
pub fn first_choice(platform: &str, ids: &[String]) -> Option<String> {
    let (before, after) = match platform {
        "gemini" => ("gemini-", "-flash"),
        "chatgpt" => ("gpt-", "-mini"),
        "grok" => ("grok-", ""),
        _ => return ids.last().cloned(),
    };
    // "gemini-3.5-flash" is 3.5; "gemini-3.5-flash-lite" and previews aren't it
    let version = |id: &str| -> Option<(u32, u32)> {
        let v = id.strip_prefix(before)?.strip_suffix(after)?;
        let (a, b) = v.split_once('.').unwrap_or((v, "0"));
        Some((a.parse().ok()?, b.parse().ok()?))
    };
    ids.iter().filter_map(|id| Some((version(id)?, id))).max().map(|x| x.1.clone()).or_else(|| ids.iter().rfind(|id| !after.is_empty() && id.contains(after)).or(ids.last()).cloned())
}
/// A key is saved for this one but no model: choose one, or it could never answer. What it has now.
pub async fn choose_model(platform: &str) -> Result<String> {
    let cfg = hub().cfg();
    let now = cfg.ai.get(platform).model;
    if via(&cfg, platform) != "api" || !now.is_empty() || !set_up(&cfg, platform) {
        return Ok(now);
    }
    let m = if platform == "claude" { cfg.claude.api_model.clone() } else { first_choice(platform, &Ai::new().models(platform, "api").await?).context("it has no models to choose from")? };
    // (one may have been picked by hand meanwhile)
    let now = hub().cfg().ai.get(platform).model;
    if !now.is_empty() {
        return Ok(now);
    }
    hub().save(&json!({"ai": {platform: {"model": m}}}))?;
    tracing::info!("{}: {m} chosen to start with", display_name(platform));
    Ok(m)
}

fn warm_key(model: &str, effort: &str, system: &str) -> String {
    format!("{model}|{effort}|{system}")
}

/// Start a Claude Code session that waits for questions: signed in with your plan, no tools, and none
/// of your own Claude Code settings, hooks or MCP servers, which only slow it down here.
fn start_warm(model: &str, effort: &str, system: &str) -> Result<Warm> {
    let exe = which::which("claude").map_err(|_| anyhow!("the `claude` command isn't installed: install Claude Code, then Sign in on the AI and usage page"))?;
    let dir = std::env::temp_dir().join("deskbot-claude");
    let _ = std::fs::create_dir_all(&dir);
    let mut cmd = Command::new(exe);
    cmd.env(crate::sessions::OWN, "1");
    cmd.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--include-partial-messages", "--verbose"])
        .args(["--tools", "", "--strict-mcp-config", "--setting-sources", "", "--no-session-persistence", "--system-prompt"])
        .arg(system);
    if !model.is_empty() {
        cmd.args(["--model", model]);
    }
    if !effort.is_empty() {
        cmd.args(["--effort", effort]);
    }
    if !NO_THOUGHTS.load(std::sync::atomic::Ordering::Relaxed) {
        // a summary of its thinking comes along too, from the models that give one
        cmd.args(["--thinking-display", "summarized"]);
    }
    cmd.env_remove("ANTHROPIC_API_KEY").current_dir(dir);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // no console window
    let mut child = cmd.spawn()?;
    let stdin = child.stdin.take().context("stdin")?;
    let out = BufReader::new(child.stdout.take().context("stdout")?).lines();
    Ok(Warm { child, stdin, out, key: warm_key(model, effort, system), turns: 0, last: String::new(), used: Instant::now() })
}

/// A question with pictures in it, as Claude takes one.
fn blocks(imgs: &[std::sync::Arc<Pic>], text: &str) -> Value {
    let mut l: Vec<Value> = imgs.iter().map(|p| json!({"type": "image", "source": {"type": "base64", "media_type": p.kind, "data": p.base64()}})).collect();
    l.push(json!({"type": "text", "text": text}));
    json!(l)
}
/// ... and as a line on Claude Code's standard input.
fn in_blocks(imgs: &[std::sync::Arc<Pic>], text: &str) -> String {
    let content = if imgs.is_empty() { json!(text) } else { blocks(imgs, text) };
    json!({"type": "user", "message": {"role": "user", "content": content}}).to_string()
}

/// An API's address; tests point it at a stand-in server with an environment variable.
fn base(var: &str, default: &str) -> String {
    std::env::var(var).ok().filter(|v| crate::install::on_this_pc(v)).unwrap_or_else(|| default.to_string())
}

fn gemini_base() -> String {
    base("DESKBOT_GEMINI_BASE", "https://generativelanguage.googleapis.com/v1beta/openai")
}

/// What went wrong, from an API's reply. Google's can come inside a list.
fn api_error(r: &Value) -> Option<&str> {
    let e = if r.is_array() { &r[0]["error"] } else { &r["error"] };
    e["message"].as_str().or(e.as_str())
}

/// Google lists every model it has, as "models/…": only the Gemini ones that chat.
fn gemini_chats(ids: Vec<String>) -> Vec<String> {
    let skip = ["embedding", "image", "tts", "audio", "live", "robotics", "computer-use", "veo", "transcribe", "translate"];
    ids.into_iter().map(|id| id.trim_start_matches("models/").to_string()).filter(|id| id.starts_with("gemini-") && !skip.iter().any(|s| id.contains(s))).collect()
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max).collect();
    let cut = cut.rsplit_once(' ').map(|(a, _)| a).unwrap_or(&cut);
    format!("{cut}…")
}

/// The conversation as one prompt, for the command-line tools (which start fresh each time).
fn transcript(h: &[(bool, String)], me: &str) -> String {
    let Some((last, past)) = h.split_last() else { return String::new() };
    let mut p = String::new();
    if !past.is_empty() {
        p.push_str("Conversation so far:\n");
        for (user, t) in past {
            p.push_str(&format!("{}: {t}\n", if *user { "User" } else { me }));
        }
        p.push('\n');
    }
    p.push_str(&format!("User: {}", last.1));
    p
}

/// What Codex goes without once there have been pictures: anything that reaches further than its answer. (Last looked at against
/// its source on 28 December 2026, 0.180: look again when it has something new that's on by itself.)
const CODEX_OFF: [&str; 11] = ["shell_tool", "unified_exec", "view_image", "apps", "plugins", "hooks", "browser_use", "computer_use", "in_app_browser", "image_generation", "multi_agent"];

async fn run_with_stdin(mut cmd: Command, input: &str, timeout_s: u64, who: &str) -> Result<std::process::Output> {
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // no console window flash
    let mut child = cmd.spawn()?;
    let mut stdin = child.stdin.take().context("stdin")?;
    stdin.write_all(input.as_bytes()).await?;
    drop(stdin);
    time::timeout(Duration::from_secs(timeout_s), child.wait_with_output()).await.map_err(|_| anyhow!("{who} took too long"))?.map_err(Into::into)
}

fn last_line(out: &std::process::Output) -> String {
    let msg = String::from_utf8_lossy(if out.stderr.is_empty() { &out.stdout } else { &out.stderr });
    msg.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("failed with no message").to_string()
}

/// Claude Code's plan usage: utilization is a fraction (0 to 1). `model`: the one that was asked, if it's known.
pub(crate) fn claude_usage(i: &Value, model: &str) {
    let mut got = false;
    for w in ["five_hour", "seven_day"] {
        let win = &i["unifiedWindows"][w];
        if let Some(u) = win["utilization"].as_f64() {
            usage_from("claude", w, percent(u), reset_of(win));
            got = true;
        }
    }
    if !got {
        let window = i["rateLimitType"].as_str().or(i["rate_limit_type"].as_str());
        if let (Some(w @ ("five_hour" | "seven_day")), Some(u)) = (window, i["utilization"].as_f64()) {
            usage_from("claude", w, percent(u), reset_of(i));
        }
    }
    if let Some((l, whose)) = claude_scopes(i, model, crate::usage::now()) {
        crate::usage::set_scopes("claude", l, whose);
    }
}
fn percent(u: f64) -> f64 {
    if u <= 1.0 { u * 100.0 } else { u }
}
fn reset_of(x: &Value) -> i64 {
    x["resetsAt"].as_i64().or(x["resets_at"].as_i64()).unwrap_or(0)
}

type Scopes = std::collections::BTreeMap<String, crate::usage::Scope>;
/// The limits some models have to themselves: "claimed" is the one this answer counted toward (so it's this model's), "others"
/// the rest by their codes. None if nothing was said about them. Claude Code's notes don't say where claimed has its code, so
/// it's looked for in the likely places, and without one it still counts, until the next answer lists it.
fn claude_scopes(i: &Value, model: &str, now: i64) -> Option<(Scopes, Option<(String, String)>)> {
    let u = i["usageScopes"].as_object()?;
    let one = |x: &Value| {
        let pct = percent(x["utilization"].as_f64().filter(|p| p.is_finite())?).clamp(0.0, 100.0);
        Some(crate::usage::Scope { pct, resets_at: reset_of(x), at: now, full: x["at_limit"].as_bool().unwrap_or(false) })
    };
    let mut l: Scopes = u.get("others").and_then(Value::as_object).into_iter().flatten().filter_map(|(id, x)| Some((id.clone(), one(x)?))).collect();
    let claimed = u.get("claimed").and_then(|c| {
        if let Some(s) = one(c) {
            let id = ["usage_scope", "usageScope", "scope", "id"].iter().find_map(|k| c[*k].as_str()).unwrap_or("claimed");
            return Some((id.to_string(), s));
        }
        // or by its code, as in "others"
        c.as_object()?.iter().find_map(|(id, x)| Some((id.clone(), one(x)?)))
    });
    let mut whose = None;
    if let Some((id, s)) = claimed {
        let m = model.to_lowercase();
        whose = [("fable", "Fable"), ("opus", "Opus"), ("sonnet", "Sonnet"), ("haiku", "Haiku")].iter().find(|(k, _)| m.contains(k)).map(|(_, n)| (id.clone(), n.to_string()));
        l.insert(id, s);
    }
    Some((l, whose))
}

/// Codex's plan limits, from an account's "rate limits": a primary and a secondary window, each with how much is used and how
/// long it is. Either can be missing, and they come in no fixed order: 5 hours and a week, or for a free account one of 30 days.
/// (An event names things_like_this and an answer thingsLikeThis.)
fn codex_windows(v: &Value, now: i64) -> Vec<(&'static str, f64, i64)> {
    let mut l = vec![];
    for w in [&v["primary"], &v["secondary"]] {
        let Some(pct) = w["used_percent"].as_f64().or(w["usedPercent"].as_f64()) else { continue };
        let reset = w["resets_at"].as_i64().or(w["resetsAt"].as_i64()).unwrap_or(0);
        let name = match w["window_minutes"].as_i64().or(w["windowDurationMins"].as_i64()) {
            Some(250..=400) => "five_hour",
            Some(5_000..=20_000) => "seven_day",
            Some(38_000..=50_000) => "month",
            // it didn't say: only a monthly one is still more than eight days off
            None if reset > now + 8 * 86_400 => "month",
            _ => continue,
        };
        l.push((name, pct, reset));
    }
    l
}

/// The plan limits and the plan's name in something Codex wrote, wherever they are. Nothing happens if there are none.
fn codex_usage(v: &Value) {
    match v {
        Value::Object(m) => {
            if let Some(l) = v["plan_type"].as_str().or(v["planType"].as_str()).and_then(crate::usage::plan_label) {
                crate::usage::set_plan("chatgpt", &l);
            }
            if v["primary"].is_object() || v["secondary"].is_object() {
                // (some models have limits of their own, under another name)
                let id = v["limit_id"].as_str().or(v["limitId"].as_str()).unwrap_or("codex");
                if id == "codex" {
                    crate::usage::set_windows("chatgpt", &codex_windows(v, crate::usage::now()));
                }
                return;
            }
            m.values().for_each(codex_usage);
        }
        Value::Array(a) => a.iter().for_each(codex_usage),
        _ => {}
    }
}

/// Ask Codex itself how much of the ChatGPT plan is used: no question goes to the AI, so this uses none of it.
async fn codex_limits() -> Result<()> {
    let exe = which::which("codex").map_err(|_| anyhow!("Codex isn't installed"))?;
    let dir = std::env::temp_dir().join("deskbot-codex");
    let _ = std::fs::create_dir_all(&dir);
    let mut cmd = Command::new(exe);
    cmd.env(crate::sessions::OWN, "1").arg("app-server").current_dir(dir);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // no console window
    let mut child = cmd.spawn().context("starting Codex")?;
    let mut stdin = child.stdin.take().context("stdin")?;
    let mut out = BufReader::new(child.stdout.take().context("stdout")?).lines();
    let talk = async {
        let hello = json!({"method": "initialize", "id": 1, "params": {"clientInfo": {"name": "deskbudai", "title": "DeskBudai", "version": env!("CARGO_PKG_VERSION")}}});
        stdin.write_all(format!("{hello}\n").as_bytes()).await?;
        while let Some(line) = out.next_line().await? {
            let Ok(m) = serde_json::from_str::<Value>(&line) else { continue };
            if m["id"] == 1 && m["result"].is_object() {
                let ask = json!({"method": "account/rateLimits/read", "id": 2});
                stdin.write_all(format!("{}\n{ask}\n", json!({"method": "initialized", "params": {}})).as_bytes()).await?;
            } else if m["id"] == 2 && m["result"].is_object() {
                return Ok(m["result"]["rateLimits"].clone());
            } else if m["id"] == 1 || m["id"] == 2 {
                bail!("Codex couldn't say: {}", hide_keys(api_error(&m).unwrap_or("no reason given")).chars().take(200).collect::<String>());
            }
        }
        bail!("Codex couldn't say. A newer version may: npm install -g @openai/codex")
    };
    let r = time::timeout(Duration::from_secs(25), talk).await.map_err(|_| anyhow!("Codex took too long to say"));
    // it closes by itself when nothing more can come
    drop(stdin);
    let _ = time::timeout(Duration::from_secs(3), child.wait()).await;
    let l = r??;
    codex_usage(&l);
    if codex_windows(&l, crate::usage::now()).is_empty() {
        bail!("Codex gave no limits for this account");
    }
    Ok(())
}
/// The same on the way past, unless it was asked in the last `secs` seconds.
async fn fresh_limits(secs: i64) {
    static LAST: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
    let now = crate::usage::now();
    let last = LAST.load(std::sync::atomic::Ordering::Relaxed);
    if now - last < secs || LAST.compare_exchange(last, now, std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed).is_err() {
        return;
    }
    if let Err(e) = codex_limits().await {
        tracing::info!("ChatGPT's limits: {e:#}");
    }
}

/// How each company's API keys start. (Longer ones first: Anthropic's start like OpenAI's. Google has had two kinds.)
const KEYS: [(&str, &str); 5] = [("sk-ant-", "claude"), ("xai-", "grok"), ("AIza", "gemini"), ("AQ.", "gemini"), ("sk-", "chatgpt")];
/// Whose key this is, going by how it starts. None if it can't be told.
pub fn key_of(key: &str) -> Option<&'static str> {
    KEYS.iter().find(|(start, _)| key.starts_with(start)).map(|(_, p)| *p)
}
/// What a service said, without any part of a key (OpenAI repeats the start and end of a wrong one).
fn hide_keys(t: &str) -> String {
    t.split_inclusive(char::is_whitespace)
        .map(|w| match KEYS.iter().filter_map(|(start, _)| w.find(start)).min() {
            Some(at) if w[at..].trim_end().len() > 8 => format!("{}…{}", &w[..at], &w[w.trim_end().len()..]),
            _ => w.to_string(),
        })
        .collect()
}

/// Who runs it, and where its keys are made.
fn service(platform: &str) -> (&'static str, &'static str) {
    match platform {
        "chatgpt" => ("OpenAI", "platform.openai.com/api-keys"),
        "gemini" => ("Google", "aistudio.google.com/api-keys"),
        "grok" => ("xAI", "console.x.ai"),
        "ollama" => ("Ollama", ""),
        _ => ("Anthropic", "platform.claude.com/settings/keys"),
    }
}

/// Why a connection test failed, in plain words: a heading, and what to do about it.
pub fn trouble(platform: &str, via: &str, e: &str) -> (String, String) {
    let (name, (who, keys)) = (display_name(platform), service(platform));
    let l = e.to_lowercase();
    let has = |w: &[&str]| w.iter().any(|w| l.contains(w));
    let (head, what) = if has(&["couldn't reach"]) {
        (format!("Couldn’t Reach {name}"), "Check this PC’s internet connection. The full error is in the log.".to_string())
    } else if is_busy(e) {
        (format!("{name} Is Busy"), format!("{who} says it has high demand. Tried twice. Try again in a minute."))
    } else if has(&["took too long"]) {
        (format!("{name} Took Too Long"), "Try again. If it keeps happening, choose a quicker model under Model and Effort.".into())
    } else if has(&["isn't installed"]) {
        (format!("{name}’s Program Isn’t Installed"), "Follow the steps here, then press Check Again.".into())
    } else if has(&["api key: add one"]) {
        (format!("{name} Has No Key Yet"), format!("Make one at {keys}, then paste it in."))
    } else if has(&["pick a model"]) {
        (format!("{name} Has No Model Yet"), "Choose one under Model and Effort.".into())
    } else if has(&["quota", "rate limit", "usage limit", "hit your limit", "limit reached", "credit", "billing", "too many requests"]) {
        let what = match (platform, via) {
            (_, "cli") => "Your plan’s limit is used up for now. Usage shows when it starts again.",
            ("gemini", _) => "The key works, but its free allowance is used up for now. Daily limits start again at midnight US Pacific time.",
            ("grok", _) => "The key works, but the account needs credits. Add some at console.x.ai.",
            _ => "The key works, but the account needs credits, or its limit is used up for now.",
        };
        (format!("{name} Has Nothing Left to Use"), what.into())
    } else if via == "cli" && has(&["log in", "login", "logged in", "sign in", "signed in", "401", "unauthorized", "authenticat"]) {
        (format!("{name} Isn’t Signed In"), "Press Sign In, finish in the browser, then test again.".into())
    } else if has(&["api key", "api-key", "auth key", "access_token", "authenticat", "unauthorized", "unauthenticated", "permission", "401", "403"]) {
        (format!("{name} Refused the Key"), format!("Make a new one at {keys}, then paste it in."))
    } else if has(&["model"]) && has(&["not found", "does not exist", "not exist", "not supported", "no longer"]) {
        (format!("{name} Doesn’t Have That Model"), "Choose another under Model and Effort.".into())
    } else {
        (format!("{name} Didn’t Answer"), hide_keys(e).chars().take(200).collect())
    };
    (head, what)
}
fn is_busy(e: &str) -> bool {
    let l = e.to_lowercase();
    ["very busy", "overloaded", "high demand", "at capacity"].iter().any(|w| l.contains(w))
}

/// A connection test: did it answer, who replied and with which model.
pub async fn test(platform: &str) -> Result<Value> {
    let cfg = hub().cfg();
    let (way, t0) = (via(&cfg, platform), Instant::now());
    let ask = || async {
        // (a key that was refused when it was saved got no model: asking for one again says why)
        choose_model(platform).await?;
        crate::ollama::let_go(Ai::new().ask_as(platform, "Say hello and which AI model you are, in under 12 words.", None)).await
    };
    let mut r = ask().await;
    // (an API that's busy has been asked twice already: see `sent`)
    if way == "cli" && r.as_ref().is_err_and(|e| is_busy(&e.to_string())) {
        time::sleep(Duration::from_millis(1500)).await;
        r = ask().await;
    }
    crate::usage::set_tested(platform, r.is_ok().then_some(way.as_str()));
    let reply = r?;
    Ok(json!({"ok": true, "reply": reply, "by": display_name(platform), "service": service(platform).0, "model": hub().cfg().ai.get(platform).model, "via": way, "ms": t0.elapsed().as_millis() as u64}))
}

/// A plan name anywhere in a tool's answer: a value under a key that names the plan or subscription ("subscriptionType": "max",
/// "plan_type": "plus"). A tier says more ("rateLimitTier": "default_claude_max_20x"), and is the limits really in force, so it
/// comes first; but a team's seats have such tiers too, and are still a team's.
fn find_plan(v: &Value) -> Option<String> {
    fn all(v: &Value, out: &mut Vec<(bool, String)>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    let k = k.to_lowercase();
                    let tier = k.contains("tier");
                    if tier || k.contains("subscription") || k.contains("plan") {
                        out.extend(x.as_str().and_then(crate::usage::plan_label).map(|l| (tier, l)));
                    }
                    all(x, out);
                }
            }
            Value::Array(a) => a.iter().for_each(|x| all(x, out)),
            _ => {}
        }
    }
    if let Value::String(t) = v {
        // plain text: "Logged in using ChatGPT (Plus)"
        return t.lines().find(|l| l.to_lowercase().contains("plan") || l.contains('(')).and_then(crate::usage::plan_label);
    }
    let mut found = Vec::new();
    all(v, &mut found);
    let shared = |l: &str| matches!(l, "Team" | "Business" | "Enterprise");
    found.iter().find(|(_, l)| shared(l)).or(found.iter().find(|(tier, _)| *tier)).or(found.first()).map(|(_, l)| l.clone())
}

/// `now` with the folders from `saved` that it doesn't have yet at the end; None if it has them all.
#[cfg_attr(not(windows), allow(dead_code))]
fn with_folders(now: &str, saved: &[String]) -> Option<String> {
    let bare = |p: &str| p.trim().trim_matches('"').trim_end_matches(['\\', '/']).to_lowercase();
    let mut have: Vec<String> = now.split(';').map(bare).collect();
    let mut all = now.trim_end_matches(';').to_string();
    for p in saved.iter().flat_map(|s| s.split(';')).map(str::trim) {
        // (one with a name that couldn't be filled in is no use)
        if p.is_empty() || p.contains('%') || have.contains(&bare(p)) {
            continue;
        }
        have.push(bare(p));
        all.push(';');
        all.push_str(p);
    }
    (have.len() > now.split(';').count()).then_some(all)
}
/// A program installed while DeskBudai is running is in Windows' saved PATH, but not in the one DeskBudai started with:
/// take the new folders in, so it's found without a restart.
#[cfg(windows)]
fn newer_path() {
    use winreg::{RegKey, enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}};
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap();
    let saved: Vec<String> = [(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment"), (HKEY_CURRENT_USER, "Environment")]
        .into_iter()
        .filter_map(|(root, at)| RegKey::predef(root).open_subkey(at).ok()?.get_value::<String, _>("Path").ok())
        .map(|p| {
            // "%SystemRoot%\system32": every other piece is a name
            let mut out = String::new();
            for (i, part) in p.split('%').enumerate() {
                match std::env::var(part) {
                    Ok(v) if i % 2 == 1 => out.push_str(&v),
                    _ if i % 2 == 1 => out.push_str(&format!("%{part}%")),
                    _ => out.push_str(part),
                }
            }
            out
        })
        .collect();
    if let Some(p) = with_folders(&std::env::var("PATH").unwrap_or_default(), &saved) {
        tracing::info!("new folders in Windows' PATH: taken in");
        // SAFETY: on Windows this may be called at any time, with other threads running
        unsafe { std::env::set_var("PATH", p) };
    }
}

/// Is each platform's command installed, and is it signed in?
pub async fn cli_status(platform: &str) -> Value {
    #[cfg(windows)]
    newer_path();
    let tool = if platform == "chatgpt" { "codex" } else { "claude" };
    let Ok(exe) = which::which(tool) else {
        return json!({"installed": false, "signed_in": false, "tool": tool});
    };
    let mut cmd = Command::new(&exe);
    cmd.env(crate::sessions::OWN, "1");
    if platform == "chatgpt" {
        cmd.args(["login", "status"]);
    } else {
        cmd.args(["auth", "status", "--json"]).env_remove("ANTHROPIC_API_KEY");
    }
    cmd.stdin(Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = time::timeout(Duration::from_secs(15), cmd.output()).await;
    let (signed_in, detail) = match out {
        Ok(Ok(o)) => {
            let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            // (its answer alone: a warning beside it would spoil it)
            let said = serde_json::from_slice::<Value>(&o.stdout).ok();
            let ok = if platform == "chatgpt" {
                o.status.success() && !text.to_lowercase().contains("not logged in")
            } else {
                said.as_ref().and_then(|v| v["loggedIn"].as_bool().or(v["logged_in"].as_bool())).unwrap_or(o.status.success())
            };
            // which plan the sign-in is on, if the tool says
            if ok {
                if platform == "chatgpt" {
                    tokio::spawn(fresh_limits(300));
                }
                match find_plan(said.as_ref().unwrap_or(&Value::String(text.clone()))) {
                    Some(label) => crate::usage::set_plan(platform, &label),
                    // (Codex says it with its limits instead)
                    None if platform == "claude" && said.is_some() => crate::usage::forget_plan(platform),
                    None => {}
                }
            } else {
                crate::usage::forget_plan(platform);
            }
            // one line about the account, if the tool says (e.g. "Logged in using ChatGPT")
            let line = text.lines().map(str::trim).find(|l| l.to_lowercase().contains("logged in") || l.to_lowercase().contains("signed in")).unwrap_or("").chars().take(80).collect::<String>();
            (ok, line)
        }
        _ => (false, String::new()),
    };
    json!({"installed": true, "signed_in": signed_in, "tool": tool, "detail": detail})
}

/// Open a window on the PC that runs the platform's own sign-in (it opens the browser).
pub fn sign_in(platform: &str) -> Result<()> {
    let (tool, args): (&str, &[&str]) = if platform == "chatgpt" { ("codex", &["login"]) } else { ("claude", &["auth", "login", "--claudeai"]) };
    which::which(tool).map_err(|_| anyhow!("`{tool}` isn't installed yet"))?;
    #[cfg(windows)]
    {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", "DeskBudai sign-in", "cmd", "/K", tool]).args(args);
        c.spawn().context("opening the sign-in window")?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = args;
        bail!("run `{tool}` sign-in in a terminal on this computer")
    }
}

#[cfg(test)]
mod gemini_tests {
    use super::*;
    #[test]
    fn models_and_errors() {
        let all = ["models/gemini-3-flash", "models/gemini-3-flash-image", "models/gemini-embedding-001", "models/imagen-4", "gemini-3-pro-preview"];
        assert_eq!(gemini_chats(all.map(String::from).to_vec()), ["gemini-3-flash", "gemini-3-pro-preview"]);
        assert_eq!(api_error(&json!([{"error": {"code": 400, "message": "API key not valid"}}])), Some("API key not valid"));
        assert_eq!(api_error(&json!({"error": {"message": "no"}})), Some("no"));
        assert_eq!(api_error(&json!({"choices": []})), None);
    }
    #[test]
    fn the_plan_a_sign_in_says() {
        let p = |v: Value| find_plan(&v);
        assert_eq!(p(json!({"loggedIn": true, "authMethod": "claude.ai", "orgName": "Max Planck", "subscriptionType": "pro"})).as_deref(), Some("Pro"));
        // the tier is newer and says which Max, wherever it is; a team's seat is still a team's
        assert_eq!(p(json!({"account": {"subscriptionType": "pro"}, "rateLimitTier": "default_claude_max_5x"})).as_deref(), Some("Max 5x"));
        assert_eq!(p(json!({"rateLimitTier": "default_claude_max_5x", "subscriptionType": "team"})).as_deref(), Some("Team"));
        assert_eq!(p(json!({"rateLimitTier": "default_claude_ai", "subscriptionType": "max"})).as_deref(), Some("Max"));
        assert_eq!(p(json!({"loggedIn": true, "subscriptionType": null})), None);
        assert_eq!(p(json!("Logged in using ChatGPT (Plus)")).as_deref(), Some("Plus"));
    }
    #[test]
    fn limits_of_one_model() {
        // as it came on 28 December 2026, from a question to Haiku
        let e = json!({"rateLimitType": "five_hour", "resetsAt": 1798455600, "status": "allowed",
            "unifiedWindows": {"five_hour": {"resetsAt": 1798455600, "utilization": 0.04}, "seven_day": {"resetsAt": 1798650000, "utilization": 0.11}},
            "usageScopes": {"others": {"264d05e766ec": {"at_limit": false, "resets_at": 1798650000, "utilization": 0.02}}}});
        let scope = |pct, full| crate::usage::Scope { pct, resets_at: 1798650000, at: 5, full };
        let id = || "264d05e766ec".to_string();
        assert_eq!(claude_scopes(&e, "claude-haiku-4-5", 5), Some(([(id(), scope(2.0, false))].into(), None)));
        // Fable's own answer says which is Fable's, however its code is given
        for c in [json!({"usage_scope": id(), "utilization": 0.97, "resets_at": 1798650000, "at_limit": true}), json!({id(): {"utilization": 0.97, "resets_at": 1798650000, "at_limit": true}})] {
            let e = json!({"usageScopes": {"claimed": c, "others": {}}});
            assert_eq!(claude_scopes(&e, "claude-fable-5-2", 5), Some(([(id(), scope(97.0, true))].into(), Some((id(), "Fable".into())))));
        }
        // a plan with none, and an answer that says nothing about them
        assert_eq!(claude_scopes(&json!({"usageScopes": {"others": {}}}), "", 5), Some(Default::default()));
        assert_eq!(claude_scopes(&json!({"unifiedWindows": {}}), "", 5), None);
        assert_eq!(claude_scopes(&json!({"usageScopes": {"claimed": null, "others": null}}), "", 5), Some(Default::default()));
    }
    #[test]
    fn codex_limits_of_every_plan() {
        let now = 1_800_000_000;
        let w = |v: Value| codex_windows(&v, now);
        // Plus: both, whichever comes first, as an event has them and as the answer does
        assert_eq!(w(json!({"primary": {"used_percent": 21.0, "window_minutes": 300, "resets_at": 5}, "secondary": {"used_percent": 34.0, "window_minutes": 10080, "resets_at": 6}})), [("five_hour", 21.0, 5), ("seven_day", 34.0, 6)]);
        assert_eq!(w(json!({"primary": {"usedPercent": 34, "windowDurationMins": 10080, "resetsAt": 6}, "secondary": null})), [("seven_day", 34.0, 6)]);
        // free: one, of 30 days
        assert_eq!(w(json!({"primary": {"usedPercent": 12, "windowDurationMins": 43200, "resetsAt": now + 9}, "secondary": null})), [("month", 12.0, now + 9)]);
        assert_eq!(w(json!({"primary": {"usedPercent": 12, "windowDurationMins": null, "resetsAt": now + 20 * 86_400}})), [("month", 12.0, now + 20 * 86_400)]);
        assert!(w(json!({"primary": {"usedPercent": 12, "windowDurationMins": null, "resetsAt": now + 60}})).is_empty());
        assert!(w(json!({"primary": null, "secondary": null})).is_empty() && w(Value::Null).is_empty());
    }
    #[test]
    fn whose_key() {
        for (k, p) in [("sk-ant-api03-x", Some("claude")), ("sk-proj-x", Some("chatgpt")), ("xai-abc", Some("grok")), ("AIzaSyX", Some("gemini")), ("AQ.Ab8", Some("gemini")), ("something", None), ("", None)] {
            assert_eq!(key_of(k), p, "{k}");
        }
        assert_eq!(hide_keys("Incorrect API key provided: sk-abcd*****wxyz. You can find it"), "Incorrect API key provided: … You can find it");
        assert_eq!(hide_keys("key=\"AIzaSyABCDEFG\" is wrong"), "key=\"… is wrong");
        assert_eq!(hide_keys("API key not valid."), "API key not valid.");
    }
    #[test]
    fn why_a_test_failed() {
        let head = |p: &str, via: &str, e: &str| trouble(p, via, e).0;
        assert_eq!(head("gemini", "api", "API key not valid. Please pass a valid API key."), "Gemini Refused the Key");
        assert_eq!(head("gemini", "api", "Request had invalid authentication credentials. Expected OAuth 2 access token"), "Gemini Refused the Key");
        assert_eq!(head("gemini", "api", "Gemini is very busy right now. Try again in a minute."), "Gemini Is Busy");
        assert_eq!(head("gemini", "api", "I couldn't reach Gemini. Check the internet connection, then try again."), "Couldn’t Reach Gemini");
        assert_eq!(head("chatgpt", "api", "You exceeded your current quota, please check your plan and billing details."), "ChatGPT Has Nothing Left to Use");
        assert_eq!(head("chatgpt", "cli", "401 Unauthorized"), "ChatGPT Isn’t Signed In");
        assert_eq!(head("claude", "cli", "Not logged in · Please run /login"), "Claude Isn’t Signed In");
        assert_eq!(head("grok", "api", "no xAI API key: add one on the AI and usage page"), "Grok Has No Key Yet");
        assert_eq!(head("chatgpt", "cli", "the `codex` command isn't installed: run"), "ChatGPT’s Program Isn’t Installed");
        let (h, w) = trouble("grok", "api", "odd: xai-abcdefghij");
        assert_eq!((h.as_str(), w.as_str()), ("Grok Didn’t Answer", "odd: …"));
    }
    #[test]
    fn a_model_to_start_with() {
        let pick = |p: &str, l: &[&str]| first_choice(p, &l.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap_or_default();
        assert_eq!(pick("gemini", &["gemini-2.5-flash", "gemini-3-pro", "gemini-3.5-flash", "gemini-3.5-flash-lite", "gemini-4-flash-preview", "gemini-flash-latest"]), "gemini-3.5-flash");
        assert_eq!(pick("gemini", &["gemini-10-flash", "gemini-9.5-flash"]), "gemini-10-flash");
        assert_eq!(pick("gemini", &["gemini-4-flash-preview", "gemini-4-pro"]), "gemini-4-flash-preview");
        assert_eq!(pick("grok", &["grok-4.3", "grok-4", "grok-4-1-fast", "grok-code"]), "grok-4.3");
        assert_eq!(pick("chatgpt", &["gpt-5", "gpt-5-mini", "gpt-5.4-mini", "gpt-5.4-nano"]), "gpt-5.4-mini");
        assert_eq!(pick("gemini", &[]), "");
    }
    #[test]
    fn whose_answer_it_was() {
        let h = [Said::asked("Which AI are you?"), Said::answer("chatgpt", "I'm ChatGPT."), Said::asked("And you?"), Said::answer("claude", "Claude."), Said::answer("", "Old")];
        let l: Vec<String> = as_told(&h, "claude").into_iter().map(|x| x.1).collect();
        assert_eq!(l, ["Which AI are you?", "(ChatGPT answered) I'm ChatGPT.", "And you?", "Claude.", "Old"]);
        assert_eq!(as_told(&h, "chatgpt")[1].1, "I'm ChatGPT.");
        assert_eq!(as_told(&h, "chatgpt")[3].1, "(Claude answered) Claude.");
    }
    #[test]
    fn new_folders_in_the_path() {
        let l = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(with_folders(r"C:\Windows;C:\Bin\", &l(&[r"c:\windows\;C:\bin", r"C:\Bin"])), None);
        assert_eq!(with_folders(r"C:\Windows;", &l(&[r"C:\Windows;C:\Program Files\nodejs\;%NOPE%\x", r"C:\Me\npm;C:\Me\npm"])).as_deref(), Some(r"C:\Windows;C:\Program Files\nodejs\;C:\Me\npm"));
    }
}
