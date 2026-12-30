//! The bridge's settings (deskbot_config.json) and their defaults, pages, buttons and button actions.

use super::*;

// ---------------------------------------------------------------- config ---

#[derive(Deserialize, Clone)]
pub(crate) struct Config {
    /// sealed in the file on Windows (seal.rs)
    #[serde(deserialize_with = "crate::seal::de_word")]
    pub(crate) token: String,
    /// what you call the bot ("" = DeskBudai)
    #[serde(default)]
    pub(crate) name: String,
    #[serde(default = "d_host")]
    pub(crate) host: String,
    #[serde(default = "d_port")]
    pub(crate) port: u16,
    #[serde(default)]
    pub(crate) claude: ClaudeCfg,
    #[serde(default)]
    pub(crate) voice: VoiceCfg,
    /// what bots may do, and ComfyUI for pictures
    #[serde(default)]
    pub(crate) may: crate::may::MayCfg,
    #[serde(default)]
    pub(crate) comfy: crate::comfy::ComfyCfg,
    pub(crate) pages: Vec<Page>,
    /// page order and start page on the bot, set in the companion app (None = the default)
    #[serde(default)]
    pub(crate) layout: Option<LayoutCfg>,
    /// the pages and buttons that belong to one bot alone, by its id
    #[serde(default)]
    pub(crate) bot_pages: std::collections::HashMap<String, OwnPages>,
    /// the pages every bot shares, in the settings of one with its own (for_bot)
    #[serde(skip)]
    pub(crate) shared: Vec<Page>,
    #[serde(default)]
    pub(crate) app: AppCfg,
    /// Basic or Advanced: what the app's page shows
    #[serde(default)]
    pub(crate) view: ViewCfg,
    /// which AI answers, and how each is set up (the companion app's AI page)
    #[serde(default)]
    pub(crate) ai: AiCfg,
    /// tokens the bot may still be using after a new one was made in the app; dropped once the bot
    /// connects with the new token
    #[serde(default, deserialize_with = "crate::seal::de_words")]
    pub(crate) token_previous: Vec<String>,
    /// keeping the plan usage up to date (the Usage page)
    #[serde(default)]
    pub(crate) usage: UsageCfg,
    /// the bot's screen sleeps while the PC is left alone
    #[serde(default)]
    pub(crate) presence: PresenceCfg,
    #[serde(default)]
    pub(crate) spotify: SpotifyCfg,
    #[serde(default)]
    pub(crate) discord: DiscordCfg,
    #[serde(default)]
    pub(crate) home_assistant: HaCfg,
    #[serde(default)]
    pub(crate) github: GithubCfg,
    #[serde(default)]
    pub(crate) studio: StudioCfg,
    #[serde(default)]
    pub(crate) calls: CallsCfg,
    /// the bot in a window on this PC
    #[serde(default)]
    pub(crate) desktop: DesktopCfg,
    #[serde(default)]
    pub(crate) day: DayCfg,
    #[serde(default)]
    pub(crate) focus: FocusCfg,
    #[serde(default)]
    pub(crate) meeting: MeetingCfg,
    #[serde(default)]
    pub(crate) quiet: crate::quiet::QuietCfg,
    /// Message Animations (intercom/films.rs reads it: what's missing or wrong is as usual)
    #[serde(default)]
    pub(crate) post_anim: serde_json::Value,
    /// No Internet animations (nonet.rs reads it in the same way)
    #[serde(default)]
    pub(crate) no_net: serde_json::Value,
    #[serde(default)]
    pub(crate) backup: crate::backup::BackupCfg,
    #[serde(default)]
    pub(crate) breaks: BreaksCfg,
    #[serde(default)]
    pub(crate) idle: IdleCfg,
    #[serde(default)]
    pub(crate) media: MediaCfg,
    #[serde(default)]
    pub(crate) permit: PermitCfg,
    #[serde(default)]
    pub(crate) obs: ObsCfg,
    #[serde(default)]
    pub(crate) truenas: TruenasCfg,
    #[serde(default)]
    pub(crate) render: RenderCfg,
    #[serde(default)]
    pub(crate) party: PartyCfg,
    #[serde(default)]
    pub(crate) taps: TapsCfg,
    #[serde(default)]
    pub(crate) keyboard: crate::keyboard::KeyboardCfg,
    #[serde(default)]
    pub(crate) ask: crate::askall::AskCfg,
    #[serde(default)]
    pub(crate) pictures: crate::pics::PicsCfg,
    #[serde(default)]
    pub(crate) links: crate::links::LinksCfg,
}
impl Config {
    pub(crate) fn bot_name(&self) -> &str {
        if self.name.is_empty() { "DeskBudai" } else { &self.name }
    }
    /// The AI goes by the name you chose, too.
    pub(crate) fn named(mut self) -> Self {
        // (0.9.0 to 0.9.3 could save an AI without how it's connected)
        for (p, c) in [("claude", &mut self.ai.claude), ("chatgpt", &mut self.ai.chatgpt), ("gemini", &mut self.ai.gemini), ("grok", &mut self.ai.grok)] {
            if c.via.is_empty() {
                c.via = crate::ai::ways(p)[0].into();
            }
        }
        if !self.name.is_empty() {
            let was = self.claude.system.clone();
            self.claude.system = was.replacen("You are DeskBudai", &format!("You are {}", self.name), 1);
            if self.claude.system == was {
                self.claude.system = format!("Your name is {}. {was}", self.name);
            }
        }
        self
    }
}
/// A name as it's kept: one line, 20 letters at most, with only characters that can be drawn. The usual one is kept as nothing.
pub(crate) fn tidy_name(t: &str) -> String {
    let t: String = t.chars().filter(|c| c.is_alphanumeric() || " -'.!&+_".contains(*c)).collect();
    let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(20).collect();
    if t.eq_ignore_ascii_case("deskbudai") { String::new() } else { t.trim().to_string() }
}


/// My Day (day.rs): where you are, for the weather, and what it says by itself. The calendar links are kept
/// with the keys.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct DayCfg {
    pub(crate) place: String,
    pub(crate) lat: f64,
    pub(crate) lon: f64,
    /// minutes before something in the calendar starts to say so (0 = don't)
    pub(crate) nudge: u32,
    /// sum up the day when you first sit down in the morning
    pub(crate) morning: bool,
    /// say the summary and reminders out loud too
    pub(crate) say: bool,
    /// say so when rain is on its way
    pub(crate) rain: bool,
    /// rain, snow and the like on the face now and then
    pub(crate) face: bool,
    /// the Morning Briefing: what's in it, and when
    pub(crate) brief: crate::day::BriefCfg,
}
impl Default for DayCfg {
    fn default() -> Self {
        Self { place: String::new(), lat: 0.0, lon: 0.0, nudge: 10, morning: true, say: true, rain: true, face: false, brief: Default::default() }
    }
}

/// Focus sessions (focus.rs), in minutes.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct FocusCfg {
    pub(crate) work: u32,
    pub(crate) rest: u32,
    /// the longer break after `rounds` lots of work
    pub(crate) long: u32,
    pub(crate) rounds: u32,
    /// keep quiet, and hold messages, while working
    pub(crate) quiet: bool,
    /// ...except alarms and events about to start
    pub(crate) alarms: bool,
}
impl Default for FocusCfg {
    fn default() -> Self {
        Self { work: 25, rest: 5, long: 15, rounds: 4, quiet: true, alarms: true }
    }
}

/// Meeting mode (meeting.rs): whether it comes on by itself during calls, holds messages and pauses the wake word.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct MeetingCfg {
    pub(crate) auto: bool,
    pub(crate) hold: bool,
    pub(crate) pause_wake: bool,
}
impl Default for MeetingCfg {
    fn default() -> Self {
        Self { auto: true, hold: true, pause_wake: true }
    }
}

/// The idle animations, in the order the bot numbers them (`Idle` in deskbot-fw/src/model.rs), and the companion's games
/// (`GAMES` in desktop/src/play.rs), which come after them from bit 16.
pub(crate) const IDLES: [&str; 14] = ["laugh", "curious", "wink", "yawn", "smile", "look", "double", "think", "shake", "nod", "naps", "level", "evolve", "power"];
pub(crate) const PLAYS: [&str; 7] = ["ball", "peek", "dance", "firefly", "swap", "knock", "topple"];

/// What the bot and the companion do by themselves: seconds between idle animations, how many at a time, minutes between the
/// companion's games, and the ones that are off.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct IdleCfg {
    pub(crate) every: u32,
    pub(crate) many: u32,
    pub(crate) play_every: u32,
    /// how fast they go, percent
    pub(crate) pace: u32,
    pub(crate) off: Vec<String>,
}
impl Default for IdleCfg {
    fn default() -> Self {
        Self { every: 35, many: 1, play_every: 5, pace: 100, off: vec![] }
    }
}
impl IdleCfg {
    /// As the bot and the companion are told it.
    pub(crate) fn told(&self) -> serde_json::Value {
        let bit = |k: &String| IDLES.iter().position(|x| x == k).or_else(|| PLAYS.iter().position(|x| x == k).map(|i| i + 16));
        let off = self.off.iter().filter_map(bit).fold(0u32, |m, b| m | 1 << b);
        serde_json::json!({"every": self.every, "many": self.many, "play_every": self.play_every, "pace": self.pace, "off": off})
    }
}

/// Tap gestures (taps.rs): what two and three taps on the bot's body do, and how firm they have to be (1 light to 3 firm);
/// and what holding its screen does on any page but the face.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct TapsCfg {
    pub(crate) on: bool,
    pub(crate) double: String,
    pub(crate) triple: String,
    pub(crate) hold: String,
    pub(crate) firm: u8,
}
impl Default for TapsCfg {
    fn default() -> Self {
        Self { on: true, double: "next_page".into(), triple: "none".into(), hold: "talk".into(), firm: 2 }
    }
}

/// Break reminders (breaks.rs), in minutes: how long at the PC before one, and how long away counts as a break.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct BreaksCfg {
    pub(crate) on: bool,
    pub(crate) every: u32,
    pub(crate) away: u32,
}
impl Default for BreaksCfg {
    fn default() -> Self {
        Self { on: false, every: 50, away: 5 }
    }
}

/// Now playing (media.rs): "auto" for whatever is playing, or the id of the one app to show.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct MediaCfg {
    pub(crate) source: String,
    /// Jellyfin and Plex servers (tv.rs): the address, and whose viewing to show ("" for everyone's)
    pub(crate) jellyfin_url: String,
    pub(crate) jellyfin_user: String,
    pub(crate) plex_url: String,
    pub(crate) plex_user: String,
}
impl Default for MediaCfg {
    fn default() -> Self {
        Self { source: "auto".into(), jellyfin_url: String::new(), jellyfin_user: String::new(), plex_url: String::new(), plex_user: String::new() }
    }
}

/// Allow or Deny on the bot when Claude Code asks (permit.rs).
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct PermitCfg {
    pub(crate) on: bool,
    /// tell you when the Claude app posts a notification (claude_app.rs)
    pub(crate) app_alert: bool,
}
impl Default for PermitCfg {
    fn default() -> Self {
        Self { on: true, app_alert: true }
    }
}

/// OBS Studio: whether to use it, and where its WebSocket server is (the password is kept with the keys).
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct ObsCfg {
    pub(crate) on: bool,
    pub(crate) addr: String,
}
impl Default for ObsCfg {
    fn default() -> Self {
        Self { on: false, addr: "127.0.0.1:4455".into() }
    }
}

/// TrueNAS: its address, the user an API key belongs to (newer versions ask for it), and the fingerprint of the
/// certificate it showed the first time.
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct TruenasCfg {
    pub(crate) addr: String,
    pub(crate) user: String,
    pub(crate) cert: String,
}

/// Confetti when something has gone well (party.rs). `renders`, `ai` and `sound` are how 0.8.1 kept the choices.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct PartyCfg {
    pub(crate) on: bool,
    pub(crate) renders: bool,
    pub(crate) ai: bool,
    pub(crate) secs: u32,
    /// what's heard as it pops: "applause", "chime", "cheer" or "none"
    pub(crate) sound: String,
    /// for each kind of thing (party::KINDS): its sound, or "off"
    pub(crate) choices: std::collections::BTreeMap<String, String>,
    /// calendar events with one of these words in are special days
    pub(crate) words: String,
    /// and so are the ones called this
    pub(crate) events: Vec<String>,
    /// days of your own, every year
    pub(crate) days: Vec<DayOf>,
    /// how an update is shown: one of UPGRADES, or anything else ("surprise") for a random one
    pub(crate) upgrade: String,
    /// an update is heard as well as seen
    pub(crate) upgrade_sound: bool,
}
/// The update animations, as the bot counts them from 1.
pub(crate) const UPGRADES: [&str; 3] = ["level", "evolve", "power"];
/// One of them, by this number.
pub(crate) fn random_upgrade(n: u32) -> usize {
    let h = (n ^ n >> 16).wrapping_mul(0x9E37_79B1);
    ((h ^ h >> 15).wrapping_mul(0x85EB_CA6B) >> 16) as usize % UPGRADES.len()
}
impl PartyCfg {
    /// Which it is, 1 to 3. A random one goes by this version's number, well mixed, so it's the same one while the update
    /// comes in and once it's there.
    pub(crate) fn upgrade_style(&self) -> u8 {
        self.upgrade_style_for(env!("CARGO_PKG_VERSION"))
    }
    /// The same, for an update to this version.
    pub(crate) fn upgrade_style_for(&self, version: &str) -> u8 {
        let version: usize = version.split('.').fold(0usize, |n, p| n * 100 + p.parse::<usize>().unwrap_or(0));
        UPGRADES.iter().position(|u| *u == self.upgrade).unwrap_or_else(|| random_upgrade(version as u32)) as u8 + 1
    }
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub(crate) struct DayOf {
    pub(crate) name: String,
    pub(crate) month: u32,
    pub(crate) day: u32,
}
impl Default for PartyCfg {
    fn default() -> Self {
        Self { on: true, renders: true, ai: true, secs: 30, sound: "applause".into(), choices: Default::default(), words: "birthday, anniversary, wedding, engagement, graduation, christening, party, celebration, christmas day, new year".into(), events: vec![], days: vec![], upgrade: "surprise".into(), upgrade_sound: true }
    }
}

/// The folders to watch for finished renders.
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct RenderCfg {
    pub(crate) folders: Vec<String>,
}

fn yes() -> bool {
    true
}
/// The desktop DeskBudai: whether it's shown. Its size, place and settings are its own
/// (deskbot_desktop.json).
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct DesktopCfg {
    pub(crate) on: bool,
    /// it has pages and buttons of its own (off: the bot's); they're kept when this is switched off
    pub(crate) own_pages: bool,
    pub(crate) pages: Option<Vec<Page>>,
    pub(crate) layout: Option<LayoutCfg>,
    /// the lists and notes on the desktop: dark, or each in its own colour
    pub(crate) dark_stickies: bool,
    /// when there's more than one Companion (companions.rs): who they are, the main one, and who's joined to whom
    pub(crate) companions: Vec<crate::companions::Companion>,
    pub(crate) main: String,
    pub(crate) groups: Vec<Vec<deskbudai_desktop::group::Cell>>,
    /// the order they stand in along the top of a shared chat box, once it has been changed there (the main one is always first)
    pub(crate) order: Vec<String>,
    /// how joined ones play together (deskbudai_desktop::grp::Settings reads it: what's missing or wrong is as usual)
    pub(crate) group_anim: serde_json::Value,
    /// one answers when it's called by its name; and each has a conversation with the AI of its own
    #[serde(default = "yes")]
    pub(crate) by_name: bool,
    #[serde(default = "yes")]
    pub(crate) separate: bool,
}

/// One bot's own pages and buttons. They're kept when this is switched off.
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct OwnPages {
    pub(crate) own_pages: bool,
    pub(crate) pages: Option<Vec<Page>>,
    pub(crate) layout: Option<LayoutCfg>,
}

impl Config {
    /// This bot's own pages, while it has some.
    pub(crate) fn own_pages(&self, id: &str) -> Option<&Vec<Page>> {
        self.bot_pages.get(id).filter(|o| o.own_pages)?.pages.as_ref()
    }
    /// The settings with the pages and buttons this bot shows.
    pub(crate) fn for_bot(&self, id: &str) -> Config {
        let mut c = self.clone();
        if let Some(p) = self.own_pages(id) {
            c.shared = std::mem::replace(&mut c.pages, p.clone());
            c.layout = self.bot_pages[id].layout.clone();
        }
        c
    }
    /// The Windows Companion's own pages, while it has some.
    pub(crate) fn desk_pages(&self) -> Option<&Vec<Page>> {
        self.desktop.pages.as_ref().filter(|_| self.desktop.own_pages)
    }
    /// The settings with the pages and buttons the Windows Companion shows.
    pub(crate) fn for_desk(&self) -> Config {
        let mut c = self.clone();
        if let Some(p) = self.desk_pages() {
            c.pages = p.clone();
            c.layout = self.desktop.layout.clone();
        }
        c
    }
    /// Every button page there is: the bot's, then the companion's own and the other bots'.
    pub(crate) fn every_page(&self) -> impl Iterator<Item = &Page> {
        let own = self.bot_pages.values().filter(|o| o.own_pages).filter_map(|o| o.pages.as_ref());
        self.pages.iter().chain(&self.shared).chain(self.desk_pages().into_iter().flatten()).chain(own.flatten())
    }
}

/// Studio mode (studio.rs): whether it comes on by itself, and for which programs (the start of the name is enough).
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct StudioCfg {
    pub(crate) auto: bool,
    pub(crate) apps: Vec<String>,
    /// a switch for it in the app's top bar
    pub(crate) bar: bool,
}
impl Default for StudioCfg {
    fn default() -> Self {
        Self { auto: true, apps: ["cubase", "adobe premiere", "resolve"].map(String::from).to_vec(), bar: false }
    }
}

/// Discord: your own Discord application's Client ID (its secret and the sign-in are kept with the
/// API keys).
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct DiscordCfg {
    pub(crate) client_id: String,
}

/// Home Assistant: its address, like http://homeassistant.local:8123 (the token is kept with the keys).
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct HaCfg {
    pub(crate) url: String,
}

/// GitHub: the repository for build status ("owner/name"), and whether to say when builds finish.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct GithubCfg {
    pub(crate) repo: String,
    pub(crate) watch_builds: bool,
    /// celebrate work pushed, pull requests merged and versions released
    pub(crate) celebrate: bool,
    /// tell you when a pull request is ready to merge, or gets a comment
    pub(crate) needs_you: bool,
}
impl Default for GithubCfg {
    fn default() -> Self {
        Self { repo: String::new(), watch_builds: false, celebrate: true, needs_you: true }
    }
}

/// The "on a call" light: shown while an app is using the PC's microphone.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct CallsCfg {
    pub(crate) light: bool,
}
impl Default for CallsCfg {
    fn default() -> Self {
        Self { light: true }
    }
}

/// Spotify: your own Spotify app's Client ID (the sign-in itself is kept with the API keys).
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct SpotifyCfg {
    pub(crate) client_id: String,
    /// show the song on the bot when it changes
    pub(crate) show_song: bool,
    /// show what's playing (album art, song, artist, album) in place of the face
    pub(crate) now_playing: bool,
    /// keep the song scrolling under the face the whole time it plays (else only when it changes)
    pub(crate) marquee_always: bool,
}

#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct PresenceCfg {
    pub(crate) sleep_with_pc: bool,
    /// show the page that goes with the app in front
    pub(crate) follow_apps: bool,
    /// minutes without keyboard or mouse before the PC counts as left alone
    pub(crate) away_min: u64,
}
impl Default for PresenceCfg {
    fn default() -> Self {
        Self { sleep_with_pc: true, follow_apps: true, away_min: 5 }
    }
}

/// Live usage (off unless switched on, so that an idle DeskBudai spends nothing): while the bot is connected, check the plan limits of the platform in use every few
/// minutes with a tiny question (only when signed in with a plan, never with an API key).
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct UsageCfg {
    pub(crate) live: bool,
    pub(crate) every_min: u64,
    /// the plan name for each platform, set by hand ("auto" or missing = as the sign-in reports it)
    pub(crate) plans: std::collections::BTreeMap<String, String>,
    /// how many requests a day the Gemini key may make, as typed on the Usage page (0: not known, so no daily bar)
    pub(crate) gemini_daily: u32,
}
impl Default for UsageCfg {
    fn default() -> Self {
        Self { live: false, every_min: 10, plans: Default::default(), gemini_daily: 0 }
    }
}

#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct AiCfg {
    /// "claude", "chatgpt", "gemini" or "grok"
    pub(crate) platform: String,
    pub(crate) claude: PlatCfg,
    pub(crate) chatgpt: PlatCfg,
    pub(crate) gemini: PlatCfg,
    pub(crate) grok: PlatCfg,
    /// keep Claude Code open between questions, so answers start sooner
    pub(crate) keep_ready: bool,
    /// a model on this PC, by Ollama (see ollama.rs)
    pub(crate) local: crate::ollama::LocalCfg,
}
impl Default for AiCfg {
    fn default() -> Self {
        Self {
            platform: "claude".into(),
            claude: PlatCfg { via: "cli".into(), model: "sonnet".into(), effort: String::new() },
            chatgpt: PlatCfg { via: "cli".into(), model: String::new(), effort: String::new() },
            gemini: PlatCfg { via: "api".into(), model: String::new(), effort: String::new() },
            grok: PlatCfg { via: "api".into(), model: String::new(), effort: String::new() },
            keep_ready: true,
            local: Default::default(),
        }
    }
}
impl AiCfg {
    pub(crate) fn get(&self, platform: &str) -> PlatCfg {
        match platform {
            "chatgpt" => self.chatgpt.clone(),
            "gemini" => self.gemini.clone(),
            "grok" => self.grok.clone(),
            crate::ollama::ID => PlatCfg { via: "local".into(), model: self.local.model.clone(), effort: String::new() },
            _ => self.claude.clone(),
        }
    }
}

/// One platform: "cli" (its command, signed in with your plan) or "api" (an API key), the model
/// ("" = the default) and the effort ("" = the default).
#[derive(Deserialize, Serialize, Clone, Default, PartialEq)]
#[serde(default)]
pub(crate) struct PlatCfg {
    pub(crate) via: String,
    pub(crate) model: String,
    pub(crate) effort: String,
}

#[derive(Deserialize, Clone)]
pub(crate) struct LayoutCfg {
    pub(crate) order: Vec<String>,
    #[serde(default = "d_face")]
    pub(crate) start: String,
    /// the layout was saved since the Usage page existed (before that, it is shown by default)
    #[serde(default)]
    pub(crate) usage_known: bool,
    /// the layout was saved since the bot's own stats page existed
    #[serde(default)]
    pub(crate) system_known: bool,
    /// the layout was saved since the Task Groups page existed
    #[serde(default)]
    pub(crate) tasks_known: bool,
}
pub(crate) fn d_face() -> String {
    "face".into()
}

/// What the app's page shows. It only hides: nothing is switched on or off by it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ViewCfg {
    /// "basic", "advanced", or "" when not chosen (everything shows)
    pub(crate) mode: String,
    /// advanced features shown in Basic too (the first run's Custom)
    pub(crate) extras: Vec<String>,
    /// risky features whose warning has been accepted
    pub(crate) warned: Vec<String>,
}

/// The companion app: its port on this PC, where the code is, and the bot's USB port for flashing.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct AppCfg {
    pub(crate) port: u16,
    pub(crate) tray: bool,
    /// the bridge's project folder, relative to where the bridge runs
    pub(crate) bridge_dir: String,
    /// the firmware folder, relative to bridge_dir
    pub(crate) fw_dir: String,
    pub(crate) serial_port: String,
    /// the setup wizard has been finished (or closed) once
    pub(crate) setup_done: bool,
    /// what the setup wizard was last setting up and hasn't finished: "bot", "pc", "both" or ""
    pub(crate) setup_for: String,
    /// look for new versions on GitHub (daily) and offer them
    pub(crate) check_updates: bool,
    /// where updates come from: "owner/repo" on GitHub
    pub(crate) update_repo: String,
}
impl Default for AppCfg {
    fn default() -> Self {
        Self { port: 8767, tray: true, bridge_dir: ".".into(), fw_dir: "deskbot-fw".into(), serial_port: String::new(), setup_done: false, setup_for: String::new(), check_updates: true, update_repo: String::new() }
    }
}

/// Speech to text for hold-to-talk. `stt` is the command line of any program that reads a WAV
/// file and prints the words, with `{wav}` where the file name goes, for example whisper.cpp:
/// ["C:\\whisper\\whisper-cli.exe", "-m", "C:\\whisper\\ggml-base.en.bin", "-nt", "-np", "-f", "{wav}"]
///
/// Speaking answers: `tts` is the command line of a program that reads text on its standard input
/// and writes a WAV file, with `{wav}` where the file name goes, for example Piper:
/// ["C:\\piper\\piper.exe", "--model", "C:\\piper\\en_GB-alba-medium.onnx", "--output_file", "{wav}"]
/// `speak` says which answers are spoken: "voice" (answers to spoken questions, the default),
/// "all" (also replies to Claude buttons) or "off".
#[derive(Deserialize, Clone)]
pub(crate) struct VoiceCfg {
    #[serde(default)]
    pub(crate) stt: Vec<String>,
    #[serde(default)]
    pub(crate) tts: Vec<String>,
    #[serde(default = "d_speak")]
    pub(crate) speak: String,
    /// added to spoken questions so the answers are short enough to listen to ("" to turn off)
    #[serde(default = "d_spoken_hint")]
    pub(crate) spoken_hint: String,
    /// what writes down questions: "whisper", or anything else for Parakeet once it's been downloaded
    #[serde(default)]
    pub(crate) questions_with: String,
    /// "Hey Desk bot": the board sends short bursts of speech, and whisper checks them for the phrase
    #[serde(default = "d_true")]
    pub(crate) wake_word: bool,
    /// spoken commands ("set a 10 minute timer", "next song", "open Spotify") are done on the PC
    /// instead of going to the AI
    #[serde(default = "d_true")]
    pub(crate) commands: bool,
    /// volume and media commands are just done, with a short note: nothing said, no follow-up
    #[serde(default)]
    pub(crate) quiet_controls: bool,
    /// the AI may control the bot and the PC when asked ("dim the screen", "show my stats")
    #[serde(default = "d_true")]
    pub(crate) ai_control: bool,
    /// how slowly Piper speaks: 1.0 its normal pace, bigger is slower (Piper's length scale)
    #[serde(default = "d_speech_pace")]
    pub(crate) pace: f32,
    /// words in other languages are spoken by a voice for that language (when one is installed)
    #[serde(default = "d_true")]
    pub(crate) languages: bool,
    /// the voice chosen for each language ("fr" -> "fr_FR-siwis-medium.onnx"); else the first one
    #[serde(default)]
    pub(crate) lang_voices: std::collections::HashMap<String, String>,
    /// where sounds are heard: "bot" (all on its speaker), "pc" (all on the PC's speakers; the bot's
    /// face still talks along) or "mixed" (each kind as set in `mix`). Older configs may say "both":
    /// spoken answers on both, everything else on the bot.
    #[serde(default = "d_speech_output")]
    pub(crate) output: String,
    /// for "mixed": where each kind of sound is heard ("bot", "pc" or "both")
    #[serde(default)]
    pub(crate) mix: MixCfg,
    /// the PC output device by name ("" = Windows' default)
    #[serde(default)]
    pub(crate) pc_device: String,
    /// loudness on the PC, 1.0 = as made
    #[serde(default = "d_one")]
    pub(crate) pc_volume: f32,
    /// a faster speech-to-text command just for spotting the wake word (optional, else `stt`)
    #[serde(default)]
    pub(crate) wake_stt: Vec<String>,
    /// the wake word, set in the app
    #[serde(default = "d_wake_phrase")]
    pub(crate) wake_phrase: String,
    /// the sound when the bot starts listening: "beep", "chime", "file", "speech" or "none"
    #[serde(default = "d_listen_sound")]
    pub(crate) listen_sound: String,
    /// the words for "speech" (the clip itself is made when they are saved)
    #[serde(default)]
    pub(crate) listen_text: String,
    /// words said when the bot listens again for a follow-up question ("" = the listening sound)
    #[serde(default)]
    pub(crate) followup_text: String,
    /// where Piper voices are kept (relative to the config's folder)
    #[serde(default = "d_voices_dir")]
    pub(crate) voices_dir: String,
    /// save each spoken question as last_voice.wav, for checking the microphone (off by default)
    #[serde(default)]
    pub(crate) keep_recording: bool,
    /// `tts` has this bot's own voice in it (own.rs), not the shared one
    #[serde(skip)]
    pub(crate) own_voice: bool,
}
pub(crate) fn d_voices_dir() -> String {
    "voices".into()
}
impl Default for VoiceCfg {
    fn default() -> Self {
        Self {
            stt: vec![],
            tts: vec![],
            speak: d_speak(),
            spoken_hint: d_spoken_hint(),
            questions_with: String::new(),
            wake_word: true,
            commands: true,
            quiet_controls: false,
            ai_control: true,
            pace: d_speech_pace(),
            languages: true,
            lang_voices: Default::default(),
            output: d_speech_output(),
            mix: MixCfg::default(),
            pc_device: String::new(),
            pc_volume: 1.0,
            wake_stt: vec![],
            wake_phrase: d_wake_phrase(),
            listen_sound: d_listen_sound(),
            listen_text: String::new(),
            followup_text: String::new(),
            voices_dir: d_voices_dir(),
            keep_recording: false,
            own_voice: false,
        }
    }
}
pub(crate) fn d_wake_phrase() -> String {
    "Hey Desk bot".into()
}
pub(crate) fn d_listen_sound() -> String {
    "beep".into()
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct MixCfg {
    /// spoken answers
    #[serde(default = "d_mix_pc")]
    pub speech: String,
    /// the listening and follow-up sounds
    #[serde(default = "d_mix_bot")]
    pub listen: String,
    /// beeps, chimes and timer alerts
    #[serde(default = "d_mix_bot")]
    pub alerts: String,
}
impl Default for MixCfg {
    fn default() -> Self {
        Self { speech: d_mix_pc(), listen: d_mix_bot(), alerts: d_mix_bot() }
    }
}
pub(crate) fn d_mix_pc() -> String {
    "pc".into()
}
pub(crate) fn d_mix_bot() -> String {
    "bot".into()
}

impl VoiceCfg {
    /// Where a kind of sound ("speech", "listen" or "alerts") is heard: "bot", "pc" or "both".
    pub(crate) fn route(&self, kind: &str) -> &str {
        match self.output.as_str() {
            "pc" => "pc",
            "both" => if kind == "speech" { "both" } else { "bot" },
            "mixed" => match kind {
                "speech" => &self.mix.speech,
                "listen" => &self.mix.listen,
                _ => &self.mix.alerts,
            },
            _ => "bot",
        }
    }
    /// Whether anything plays on the PC.
    pub(crate) fn uses_pc(&self) -> bool {
        ["speech", "listen", "alerts"].iter().any(|k| self.route(k) != "bot")
    }
}

/// Where the bot's own sounds go, for the bot (0 on the bot, 1 on the PC, 2 both).
pub(crate) fn route_msg(cfg: &Config) -> Value {
    let n = |k: &str| match cfg.voice.route(k) { "pc" => 1, "both" => 2, _ => 0 };
    json!({"t": "route", "listen": n("listen"), "alert": n("alerts")})
}

pub(crate) fn d_speech_output() -> String {
    "bot".into()
}
pub(crate) fn d_one() -> f32 {
    1.0
}
pub(crate) fn d_speech_pace() -> f32 {
    // a little slower than Piper's own pace, which is quick for a small speaker
    1.12
}

pub(crate) fn d_toggle() -> String {
    "toggle".into()
}

pub(crate) fn d_true() -> bool {
    true
}
pub(crate) fn d_speak() -> String {
    "voice".into()
}
pub(crate) fn d_spoken_hint() -> String {
    "(This was spoken aloud and your answer will be read out: reply in plain spoken English, no markdown, lists or code, in one to three short sentences unless more is really needed.)".into()
}
pub(crate) fn d_host() -> String {
    "0.0.0.0".into()
}
pub(crate) fn d_port() -> u16 {
    8765
}

#[derive(Deserialize, Clone)]
#[serde(default)]
pub(crate) struct ClaudeCfg {
    pub(crate) backend: String,
    pub(crate) cli_model: String,
    pub(crate) api_model: String,
    pub(crate) system: String,
    pub(crate) history_turns: usize,
    pub(crate) max_reply_chars: usize,
    pub(crate) timeout_s: u64,
}
impl Default for ClaudeCfg {
    fn default() -> Self {
        Self {
            backend: "cli".into(),
            cli_model: "sonnet".into(),
            api_model: "claude-sonnet-5-5".into(),
            system: DEFAULT_SYSTEM.into(),
            history_turns: 6,
            max_reply_chars: 600,
            timeout_s: 90,
        }
    }
}

#[derive(Deserialize, Clone)]
pub(crate) struct Page {
    pub(crate) title: String,
    pub(crate) buttons: Vec<Button>,
    /// programs (file names, lower case) that bring this page up on the bot when they're in front
    #[serde(default)]
    pub(crate) apps: Vec<String>,
    /// the mode it shows in: "full" or "keyboard" for only that one, anything else for both
    #[serde(default)]
    pub(crate) show_in: String,
}
impl Page {
    /// It shows in Full Mode (and so may show on the Windows Companion).
    pub(crate) fn in_full(&self) -> bool {
        self.show_in != "keyboard"
    }
    /// It shows in Keyboard Mode.
    pub(crate) fn in_keyboard(&self) -> bool {
        self.show_in != "full"
    }
}
#[derive(Deserialize, Clone)]
pub(crate) struct Button {
    pub(crate) id: String,
    pub(crate) label: String,
    #[serde(default)]
    pub(crate) icon: String,
    pub(crate) action: ActionCfg,
}
#[derive(Deserialize, Clone)]
pub(crate) struct ActionCfg {
    #[serde(flatten)]
    pub(crate) kind: Action,
    #[serde(default)]
    pub(crate) confirm: bool,
}
#[derive(Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum Action {
    Key {
        keys: String,
        #[serde(default)]
        toast: String,
        /// the program they're for, by the start of its file name ("cubase"), or several with commas: it's brought
        /// to the front first
        #[serde(default)]
        app: String,
    },
    Launch {
        target: String,
        toast: Option<String>,
    },
    Lock,
    /// Change the PC's volume by `step` percent (negative = quieter).
    Volume {
        step: i32,
    },
    /// Fixed argv from the config. Never a string, never from the device.
    Shell {
        argv: Vec<String>,
        toast: Option<String>,
    },
    Claude {
        prompt: String,
    },
    /// Ask the AI about the copied text and put its answer back on the clipboard (rewrites,
    /// translations, tidying code). The conversation isn't touched.
    AiClip {
        prompt: String,
    },
    /// Show the AI a screenshot of this PC's screen and ask about it (always asks for a second tap).
    ScreenAsk {
        prompt: String,
    },
    /// The microphone on or off, for every app.
    MicMute,
    /// Turn the monitors off (any input wakes them).
    ScreensOff,
    /// Studio mode on or off
    Studio,
    /// A countdown on the bot, with a sound at the end. Pressing it while one runs stops it.
    Timer {
        minutes: f64,
        #[serde(default)]
        label: String,
    },
    /// Switch to the next AI platform that is set up.
    NextAi,
    /// A folder: opens its own page of buttons on the bot (handled on the bot; never pressed).
    Folder {
        #[serde(default)]
        buttons: Vec<Button>,
    },
    /// Spotify through its Web API (needs Spotify connected on the Integrations page): playpause, next,
    /// prev, like, shuffle, repeat, vol_up, vol_down, now, or play (a link in `uri`).
    Spotify {
        cmd: String,
        #[serde(default)]
        uri: String,
    },
    /// Discord through its desktop app (connected on the Integrations page): mute, deafen, leave.
    Discord {
        cmd: String,
    },
    /// Teams meetings, with Teams' own keyboard shortcuts: Teams comes to the front for a moment, then
    /// the window you were using comes back. mute, camera, hand, share, leave, accept, accept_video,
    /// decline, blur.
    Teams {
        cmd: String,
    },
    /// Home Assistant: toggle, on, off or show an entity (scenes and scripts run).
    HomeAssistant {
        #[serde(default = "d_toggle")]
        cmd: String,
        entity: String,
    },
    /// GitHub: reviews, mine, notifications, ci, open_reviews, open_repo.
    Github {
        cmd: String,
    },
    /// Tailscale: status, device (is it online?), connect, disconnect, toggle, copy_ip.
    Tailscale {
        cmd: String,
        #[serde(default)]
        device: String,
    },
    /// My Day: summary, next, weather, reminders.
    Day {
        cmd: String,
    },
    /// Start or stop a focus session.
    Focus,
    /// Start a task group, or end it if it's on.
    TaskGroup {
        id: String,
    },
    /// Confetti, with a sound (cheer::SOUNDS).
    Celebrate {
        #[serde(default)]
        sound: String,
    },
    /// OBS Studio: record, pause, stream, camera, replay, mic, scene (named in `scene`), status.
    Obs {
        cmd: String,
        #[serde(default)]
        scene: String,
    },
    /// TrueNAS: status, open.
    Truenas {
        cmd: String,
    },
    /// Open an app chosen from the PC's installed apps (or bring it to the front if it's open).
    App {
        /// what to start: a Start-menu app id (shell:AppsFolder\...), an .exe, or a shortcut
        target: String,
        /// the program's file name, to find its window if it's already open (e.g. "Spotify.exe")
        #[serde(default)]
        exe: String,
        #[serde(default)]
        name: String,
    },
    ResetChat,
    Restart,
    Shutdown,
}
impl ActionCfg {
    pub(crate) fn needs_confirm(&self) -> bool {
        // a screenshot leaves this PC, and going live is seen by others, so they always ask first
        self.confirm || matches!(&self.kind, Action::Restart | Action::Shutdown | Action::ScreenAsk { .. }) || matches!(&self.kind, Action::Obs { cmd, .. } if cmd == "stream")
    }
}

// The AI that answers questions lives in ai.rs.
