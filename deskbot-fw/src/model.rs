//! What the bridge has told us, shared between the network side and the screen.
//! Plain data only, so the UI can be tested off the device. Times are milliseconds since boot.

use alloc::{string::String, vec::Vec};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Link {
    /// no secrets.rs Wi-Fi name, or not joined yet
    NoWifi,
    /// on Wi-Fi, but the PC bridge isn't answering
    NoBridge,
    Online,
}

/// How much of the claude.ai plan's limits is used, from the bridge.
#[derive(Clone, Copy, Default, Debug)]
pub struct Usage {
    /// percent of the 5-hour and weekly limits used
    pub h5: Option<u8>,
    pub wk: Option<u8>,
    /// seconds until each resets, as of `at` (board milliseconds)
    pub h5_reset: u32,
    pub wk_reset: u32,
    pub at: u64,
}

/// What the Usage page shows besides the percentages: the AI in use and when its limits reset.
/// Memory for big buffers (album art, sound clips, the incoming message buffer): PSRAM, so they
/// don't take the internal RAM that Wi-Fi needs; internal RAM only if there's no PSRAM.
#[derive(Clone, Copy)]
pub struct BigMem;

unsafe impl allocator_api2::alloc::Allocator for BigMem {
    fn allocate(&self, layout: core::alloc::Layout) -> Result<core::ptr::NonNull<[u8]>, allocator_api2::alloc::AllocError> {
        esp_alloc::ExternalMemory.allocate(layout).or_else(|_| esp_alloc::InternalMemory.allocate(layout))
    }
    unsafe fn deallocate(&self, ptr: core::ptr::NonNull<u8>, layout: core::alloc::Layout) {
        // the heap finds the region a pointer belongs to, PSRAM or internal
        unsafe { esp_alloc::ExternalMemory.deallocate(ptr, layout) }
    }
}

/// A vector in PSRAM (see BigMem).
pub type BigVec<T> = allocator_api2::vec::Vec<T, BigMem>;

pub fn big_vec<T: Clone>(from: &[T]) -> BigVec<T> {
    let mut v = BigVec::with_capacity_in(from.len(), BigMem);
    v.extend_from_slice(from);
    v
}

/// The bot's own stats, for its System page and the app.
#[derive(Clone, Debug, Default)]
pub struct SysStats {
    /// the screen loop: frames a second, and how much of each frame it was busy (%)
    pub fps: u16,
    pub cpu: u8,
    /// per frame, in microseconds: reading touch and motion, drawing, sending to the screen
    pub input_us: u32,
    pub draw_us: u32,
    pub send_us: u32,
    /// the face's drawing by part (face::PART_US), per picture
    pub parts_us: [u32; 6],
    /// heap in internal RAM and in PSRAM (bytes)
    pub ram_used: u32,
    pub ram_size: u32,
    pub psram_used: u32,
    pub psram_size: u32,
    /// the whole PSRAM chip, and the part kept for the two full-screen images
    pub psram_chip: u32,
    pub psram_screens: u32,
    /// flash: the chip, the program slot running and its size, how big the firmware is in it
    pub flash_size: u32,
    pub slot: &'static str,
    pub slot_size: u32,
    pub image_size: u32,
    /// the chip's own temperature (tenths of a degree), Wi-Fi signal (dBm)
    pub temp_x10: Option<i16>,
    pub rssi: Option<i8>,
    /// from the power chip, if it has one: the battery (None when none is fitted), and whether it's on USB power
    pub power: Option<(Option<Battery>, bool)>,
    /// filled in once the first figures are in
    pub known: bool,
}

/// What Spotify is playing, for the "now playing" screen in place of the face.
#[derive(Clone, Debug)]
pub struct NowPlaying {
    pub song: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    /// how far into the song at `at` (ms since start-up), and its length
    pub pos_ms: u32,
    pub dur_ms: u32,
    pub at: u64,
    /// shown in place of the face (else only on the Now playing page, or as the marquee)
    pub face: bool,
    /// shown as a scrolling line under the face instead of in its place; `always`, or until
    /// `until` (ms since start-up) after the song changed
    pub marquee: bool,
    pub always: bool,
    pub until: u64,
}

/// A countdown started by a Timer button.
#[derive(Clone, Debug)]
pub struct Countdown {
    /// when it ends (ms since start-up) and how long it was set for
    pub end: u64,
    pub total_s: u32,
    pub label: String,
}

/// A focus session's part, shown as a ring round the face.
#[derive(Clone, Debug)]
pub struct FocusView {
    /// when it ends (ms since start-up), how long it is, and what's left while paused
    pub end: u64,
    pub total_s: u32,
    pub paused: Option<u32>,
    /// "Focus", "Break" or "Long break"
    pub part: String,
    pub round: u32,
    pub rounds: u32,
}

#[derive(Clone, Default, Debug)]
pub struct UsageInfo {
    /// "Claude", "ChatGPT" or "Grok"
    pub plat: String,
    pub model: String,
    /// "" = the platform's default
    pub effort: String,
    /// an API key, which has no 5-hour or weekly limits
    pub api: bool,
    /// the plan the sign-in is on ("Pro", "Max 20x", "Plus"), "" if not known
    pub plan: String,
    /// when each window resets, in the PC's local time ("Today 20:22", "Sat 26 Dec 09:29")
    pub h5_at: String,
    pub wk_at: String,
    /// tokens the bot itself used in the last 5 hours and 7 days
    pub tok_h5: u64,
    pub tok_wk: u64,
    /// the bridge has sent this at least once
    pub known: bool,
}

/// The battery, from the power chip: None when no battery is fitted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
}

#[derive(Clone, Default, Debug)]
pub struct Stats {
    pub cpu: Option<i32>,
    pub ram: Option<i32>,
    pub disk: Option<i32>,
    pub down: Option<i32>, // KB/s
    pub up: Option<i32>,
    pub cpu_temp: Option<i32>,
    pub gpu: Option<i32>,
    pub gpu_temp: Option<i32>,
    pub vram: Option<i32>,
}

#[derive(Clone, Debug)]
pub struct Button {
    pub id: String,
    pub label: String,
    /// icon name from the bridge config ("lock", "web", ...); unknown names show no icon
    pub icon: String,
    pub confirm: bool,
    /// a folder opens its own buttons on the bot instead of asking the PC
    pub is_folder: bool,
    pub folder: Vec<Button>,
    /// what it types by itself in Keyboard Mode ("" when it needs the PC): see Stroke
    pub keys: String,
}
impl Button {
    /// It does something in Keyboard Mode, or something in the folder does.
    pub fn works_away(&self) -> bool {
        if self.is_folder { self.folder.iter().any(|b| b.works_away()) } else { Stroke::parse(&self.keys).is_some() }
    }
}

/// Keyboard Mode: the bot as a USB keyboard, away from home, with no Wi-Fi and no DeskBudai app.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Away {
    Off,
    /// allowed in the app, so Settings offers it (and the buttons are kept on the bot)
    Allowed,
    On,
}

/// What a button types, as USB codes. The bridge works them out (src/keyboard.rs) and sends them as text:
/// "k" then the modifiers and up to six keys, two hex digits each ("k0106" is Ctrl+C); or "c", a media key in four hex
/// digits, "x" and how many times ("c00e9x2" is two steps louder).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stroke {
    Keys(u8, [u8; 6]),
    Media(u16, u8),
}
impl Stroke {
    pub fn parse(s: &str) -> Option<Stroke> {
        let hex = |s: &str| if s.bytes().all(|c| c.is_ascii_hexdigit()) { u16::from_str_radix(s, 16).ok() } else { None };
        if let Some(k) = s.strip_prefix('k') {
            if !k.is_ascii() || k.len() % 2 != 0 || !(4..=14).contains(&k.len()) {
                return None;
            }
            let mut keys = [0u8; 6];
            for (i, to) in keys.iter_mut().enumerate().take(k.len() / 2 - 1) {
                *to = hex(&k[2 + i * 2..4 + i * 2])? as u8;
            }
            return Some(Stroke::Keys(hex(&k[..2])? as u8, keys));
        }
        let (code, times) = s.strip_prefix('c')?.split_once('x')?;
        let times: u8 = times.parse().ok()?;
        (code.len() == 4 && (1..=50).contains(&times)).then_some(Stroke::Media(hex(code)?, times))
    }
}

#[derive(Clone, Debug)]
pub struct Page {
    pub title: String,
    pub buttons: Vec<Button>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum CcState {
    /// needs you: a permission prompt or a question (most urgent, sorts first)
    Waiting,
    Working,
    Done,
    Idle,
}

/// One Claude Code session on the PC, as reported by the bridge's hooks.
#[derive(Clone, Debug)]
pub struct CcSession {
    pub name: String,
    pub state: CcState,
    pub tool: String,
    pub msg: String,
    /// when it entered this state (ms since boot)
    pub since: u64,
}

/// What Claude Code asks permission for.
#[derive(Clone, Debug)]
pub struct Permit {
    pub id: u32,
    /// which AI tool is asking ("Codex"), or empty for the AI in use
    pub ai: String,
    /// the project it's working on
    pub who: String,
    pub tool: String,
    /// the whole command, or the file (shared, so that a copy of all this doesn't copy it)
    pub text: alloc::sync::Arc<str>,
    /// one of your own routines (`tool` is its name): Cancel or Run
    pub run: bool,
    /// the local AI wants to do something (`tool` says what): it can come while an answer is being worked out
    pub local: bool,
    /// only part of it is here: it can be denied, but allowed only in the app
    pub part: bool,
    /// when it goes away by itself (ms since boot)
    pub until: u64,
}

/// What Intercom has for this screen (the bridge says what's on it, and what its buttons do).
#[derive(Clone, Debug, Default)]
pub struct Mail {
    /// which one it is, to answer with; 0: none
    pub n: u32,
    /// "announce", "message", "note", "alert", "reply" (or "say": and it listens), "rec", "away", "pair"; "" for a line
    /// on the face (`pill`)
    pub kind: String,
    pub head: String,
    pub text: String,
    pub sub: String,
    /// a voice note's bars, 0 to 100
    pub wave: Vec<u8>,
    /// what each button is and what it says
    pub btn: Vec<(String, String)>,
    /// the longest recording, in seconds
    pub max: u32,
    pub pill: String,
    /// good news: in green, with a ring
    pub good: bool,
    /// how it comes in: `face::post::Film` as the bridge writes it (empty: it's just there)
    pub film: Vec<i32>,
}
/// Something has been sent from here: how that looks, and what to say in words if it can't be shown.
#[derive(Clone, Debug, Default)]
pub struct Posted {
    pub film: Vec<i32>,
    pub text: String,
}

/// The internet, as the bridge says it: there or not, and how that's to look (nonet.rs). `film` 0: only the words.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Internet {
    pub up: bool,
    pub film: u8,
    /// per cent, and how long the film stays up before the usual face is back (seconds)
    pub speed: u8,
    pub stay: u16,
    pub sound: bool,
    /// on the Companion: with a window open in front, and with something full screen
    pub windows: bool,
    pub full: bool,
}
impl Internet {
    pub const fn default() -> Self {
        Internet { up: true, film: 0, speed: 100, stay: 20, sound: false, windows: true, full: false }
    }
}
/// A coding job on the PC has something to say: it needs you, or it's done. Allow and Deny are only on the PC.
#[derive(Clone, Debug)]
pub struct Peek {
    pub n: u32,
    pub done: bool,
    pub name: String,
}

/// The task group this one is in, on its face: a thin border in the group's colour, and a pill at the top with its name and
/// what its job is doing.
#[derive(Clone, PartialEq, Debug)]
pub struct Mark {
    pub name: String,
    pub rgb: u32,
    pub border: bool,
    pub words: MarkWords,
    pub st: MarkSt,
    /// what it's doing, in a few words
    pub now: String,
    /// a new number: it needs you, or it's done
    pub n: u32,
    pub pulse: bool,
    pub glance: bool,
    pub shake: bool,
    /// nothing is to buzz or shake now
    pub quiet: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MarkWords {
    Always,
    NowAndThen,
    Off,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MarkSt {
    Nothing,
    Working,
    Needs,
    Done,
}
/// The vibration motor somebody may have added (haptic.rs on the bot).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Motor {
    pub on: bool,
    pub alerts: bool,
    pub taps: bool,
    pub power: u8,
}

/// One line of a list page: what it is, what it says, a note at the right, and maybe a bar.
#[derive(Clone, Debug)]
pub struct BoardRow {
    pub name: String,
    pub value: String,
    pub side: String,
    pub pct: Option<u8>,
    /// 0 ordinary, 1 good, 2 take note, 3 bad
    pub tone: u8,
}

/// A list page the bridge fills: "My day", the server's and your notes.
#[derive(Clone, Debug)]
pub struct Board {
    pub title: String,
    pub rows: Vec<BoardRow>,
}
/// The list pages there are, by the names the bridge uses.
pub const BOARDS: [&str; 4] = ["day", "nas", "weather", "notes"];

/// The weather, for its page.
#[derive(Clone, Debug)]
pub struct Weather {
    pub place: String,
    pub now: i32,
    /// 0 sun, 1 sun and cloud, 2 cloud, 3 rain, 4 snow, 5 thunder, 6 fog, 7 a clear night
    pub kind: u8,
    pub text: String,
    pub line: String,
    /// the days ahead: name, kind, warmest
    pub days: Vec<(String, u8, i32)>,
}

/// What holding a page other than the face does: listen, or tell the bridge, which knows what was chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hold {
    #[default]
    Nothing,
    Talk,
    Tell,
}
/// Linked Screens: where a page can go from here, as the bridge says.
#[derive(Clone, Debug, Default)]
pub struct Links {
    /// there's a screen to the left and to the right to swipe a page to
    pub left: bool,
    pub right: bool,
    /// holding a page opens the list of screens
    pub hold: bool,
    /// the screens that are on: the bridge's name for each, what it's called, and what's said beside it
    pub to: Vec<(String, String, String)>,
}
/// A page that has come from another screen.
#[derive(Clone, Debug, Default)]
pub struct Guest {
    /// which page, or "guest" for another bot's own buttons: `own`
    pub page: String,
    pub own: Option<Page>,
    /// where from, to say so ("" for a swipe: that was plain to see)
    pub from: String,
    /// it comes in from the left; otherwise from the right
    pub left: bool,
    /// the music's buttons work on it
    pub ctl: bool,
    /// not known here yet, or gone again: there's no page
    pub on: bool,
}
/// Another bot's own buttons, as a page: they aren't among this one's.
pub const GUEST: usize = usize::MAX;

/// Task Groups, as the bridge tells of them: saved groups of bots and Companions with a job.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct TaskGroups {
    /// each one's id, its name, how many are in it, and whether it's on
    pub list: Vec<(String, String, String, bool)>,
    pub on: Option<GroupOn>,
    /// the one that's being called in at this moment
    pub coming: String,
    /// this bot may not show them
    pub no: bool,
}
impl TaskGroups {
    pub const fn new() -> TaskGroups {
        TaskGroups { list: Vec::new(), on: None, coming: String::new(), no: false }
    }
}
/// The one that's on.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct GroupOn {
    pub id: String,
    pub name: String,
    /// the names of those in it, and their eyes: the colour (0xRRGGBB, or -1 for the style's own) and the style
    pub who: Vec<(String, i32, u8)>,
    pub line: String,
    /// this bot is in it
    pub mine: bool,
}

/// The kinds of page, in the order the companion app chose. The face is always first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageKind {
    Face,
    Stats,
    /// the AI in use, its model and effort, and how much of its limits is used
    Usage,
    /// the bot's own stats: CPU, memory, storage, Wi-Fi
    System,
    /// Spotify's song with album art and media buttons, as a page of its own
    Music,
    Code,
    /// one of the bridge's button pages, by its index in `Shared::pages`
    Buttons(usize),
    /// one of the list pages, by its place in BOARDS
    Board(u8),
    /// Task Groups: which there are, and the one that's on
    Groups,
    Settings,
}

impl PageKind {
    /// It can go to another screen. The face, and what's about this bot alone, stay.
    pub fn moves(self) -> bool {
        !matches!(self, PageKind::Face | PageKind::System | PageKind::Groups | PageKind::Settings)
    }
    /// The name the bridge and the app use for this page: face, stats, code, p0, p1, ..., settings.
    pub fn id(self) -> String {
        match self {
            PageKind::Face => "face".into(),
            PageKind::Stats => "stats".into(),
            PageKind::Usage => "usage".into(),
            PageKind::Music => "music".into(),
            PageKind::System => "system".into(),
            PageKind::Code => "code".into(),
            PageKind::Groups => "groups".into(),
            PageKind::Settings => "settings".into(),
            PageKind::Buttons(GUEST) => "guest".into(),
            PageKind::Buttons(i) => alloc::format!("p{}", i),
            PageKind::Board(i) => BOARDS[i as usize % BOARDS.len()].into(),
        }
    }
    pub fn from_id(id: &str, pages: usize) -> Option<PageKind> {
        Some(match id {
            "face" => PageKind::Face,
            "guest" => PageKind::Buttons(GUEST),
            "stats" => PageKind::Stats,
            "usage" => PageKind::Usage,
            "music" => PageKind::Music,
            "system" => PageKind::System,
            "code" => PageKind::Code,
            "groups" => PageKind::Groups,
            "settings" => PageKind::Settings,
            b if BOARDS.contains(&b) => PageKind::Board(BOARDS.iter().position(|x| *x == b)? as u8),
            p => match p.strip_prefix('p')?.parse::<usize>() {
                Ok(i) if i < pages => PageKind::Buttons(i),
                _ => return None,
            },
        })
    }
}

/// What it does by itself with nothing going on, as chosen in the app. The bridge keeps it and says so when they connect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Idle {
    /// about how many seconds between idle animations
    pub every: u32,
    /// how many it does each time, one after another
    pub many: u8,
    /// the ones that are off: bits 0 to 9 as numbered in Face::do_idle, 10 naps, 11 to 13 what it does for an update, from 16 the companion's games in order
    pub off: u32,
    /// about how many minutes between the companion's games
    pub play_every: u32,
    /// how fast they go, percent
    pub pace: u32,
}
impl Default for Idle {
    fn default() -> Self {
        Self::USUAL
    }
}
impl Idle {
    pub const USUAL: Idle = Idle { every: 35, many: 1, off: 0, play_every: 5, pace: 100 };
    pub const NAPS: u32 = 10;
    /// levelling up, hatching and powering up, just for fun
    pub const TREATS: core::ops::Range<u32> = 11..14;
    /// it's an animation of the face: not napping, nor one of the companion's games
    pub fn is_face(n: u32) -> bool {
        n < Self::NAPS || Self::TREATS.contains(&n)
    }
    /// the companion's first game
    #[allow(dead_code)]
    pub const GAMES: u32 = 16;
    pub fn is_on(&self, n: u32) -> bool {
        self.off >> n & 1 == 0
    }
    /// ms between idle animations: at least, and up to so much more
    pub fn gap(&self) -> (u64, u32) {
        (self.every as u64 * 5000 / 7, self.every * 4000 / 7)
    }
}

/// A change asked for by the companion app; main applies it (it owns the speaker, screen and flash).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SetReq {
    /// 0..=100
    pub volume: Option<u8>,
    /// 0..=100
    pub brightness: Option<u8>,
    pub wake_word: Option<bool>,
    /// 0 classic, 1 mecha, 2 flow
    pub theme: Option<u8>,
    /// eye colour as 0xRRGGBB, or -1 for the face style's own colour
    pub eye: Option<i32>,
    /// turn the screen off after this many idle minutes (0 = never)
    pub screen_off: Option<u8>,
    /// the little listen / sent / error sounds
    pub cues: Option<bool>,
    /// face reactions to being moved
    pub motion: Option<bool>,
    /// how readily the microphones take a sound for speech, 0..=100 (50 as it always was)
    pub sens: Option<u8>,
    /// which microphone: 0 both, 1 left, 2 right
    pub mic: Option<u8>,
}

/// How loud a sound has to be to be taken for speech, against the usual: 2 at no sensitivity, 1 at 50, half at 100.
pub fn gate(sens: u8) -> f32 {
    let s = sens.min(100) as f32;
    if s <= 50.0 { 2.0 - s / 50.0 } else { 1.0 - (s - 50.0) / 100.0 }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MsgKind {
    Reply,
    Toast,
    Error,
    /// a reminder
    Note,
    /// the code for signing in to the app: it stays up till it's typed in or runs out
    Code,
    /// someone's message from another room
    Message,
    /// a routine running: (which step, of how many)
    Step(u8, u8),
}

/// Ask All AIs: one AI's answer to the question.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    /// "claude", "gemini"...
    pub ai: String,
    pub name: String,
    /// None: still thinking
    pub text: Option<String>,
    /// what went wrong, in place of an answer
    pub bad: bool,
    pub ms: u32,
}

/// Ask All AIs: a question several of them were asked, and what they've said so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Round {
    /// the bridge's number for it
    pub id: u32,
    pub ask: String,
    pub each: Vec<Said>,
    /// they compare notes afterwards; and they're doing that now
    pub cmp: bool,
    pub comparing: bool,
    /// the answer they agree on, where they differ, and how long it took
    pub agreed: Option<(String, String, u32)>,
    /// the message (Shared::msg_n) it came up as, once it's time to show it
    pub shown: Option<u32>,
}
impl Round {
    /// All of it as one text, for where there's no room to show them apart.
    pub fn text(&self) -> String {
        let mut t = String::new();
        if let Some((a, d, _)) = &self.agreed {
            t.push_str(a);
            t.push_str("\n\nWhere They Differ: ");
            t.push_str(d);
            return t;
        }
        for (s, a) in self.each.iter().filter_map(|s| s.text.as_ref().map(|a| (s, a))) {
            if !t.is_empty() {
                t.push_str("\n\n");
            }
            t.push_str(&s.name);
            t.push_str(": ");
            t.push_str(a);
        }
        t
    }
}

#[derive(Clone, Debug)]
pub struct Shared {
    /// (shared, as all of this is copied at each change)
    pub tgroups: Option<alloc::sync::Arc<TaskGroups>>,
    pub link: Link,
    pub ip: Option<[u8; 4]>,
    pub stats: Stats,
    pub stats_at: Option<u64>,
    pub pages: Vec<Page>,
    /// Claude Code sessions, most urgent first
    pub cc: Vec<CcSession>,
    /// the latest reply/toast/error and a counter that goes up with each new one
    pub msg: Option<(MsgKind, String)>,
    pub msg_n: u32,
    /// the latest question that went to several AIs, and a counter that goes up as their answers come in
    pub all: Option<Round>,
    pub all_n: u32,
    /// bumped each time an answer that's still being written gets longer
    pub more_n: u32,
    pub busy: bool,
    /// a button that needs a second tap: (id, until)
    pub confirm: Option<(String, u64)>,
    /// the bridge checks for "Hey Desk bot"
    pub wake_enabled: bool,
    /// a counter that goes up each time the wake word is heard, and whether to listen for the question
    pub wake_n: u32,
    pub wake_listen: bool,
    /// listen straight away, without the pause after the wake word
    pub wake_now: bool,
    /// bumped when the bridge says to stop listening (it was for the desktop version, which has finished)
    pub stop_n: u32,
    /// goes up when the bridge says a follow-up had nothing in it
    pub nothing_n: u32,
    pub usage: Option<Usage>,
    pub usage_info: UsageInfo,
    /// why the last link to the bridge ended, and how often Wi-Fi has dropped since start-up
    /// (sent with the next hello, so the bridge's log shows why the bot reconnected)
    pub last_drop: &'static str,
    pub wifi_drops: u32,
    /// the PC has been left alone for a while (from the bridge): the screen sleeps with it
    pub pc_away: bool,
    pub pc_away_n: u32,
    /// the bot has Wi-Fi and PC details (from the app, or a firmware built with them)
    pub net_set_up: bool,
    /// a countdown from a Timer button
    pub timer: Option<Countdown>,
    /// an app on the PC is using its microphone (a call): its name, or "" when none is
    pub call: String,
    /// Studio mode on the PC: no listening out for the wake word
    pub studio: bool,
    /// meeting mode: since when (ms since start-up, roughly) and how many messages are waiting
    pub meeting: Option<(i64, u32)>,
    /// meeting mode pauses the wake word
    pub meeting_deaf: bool,
    pub focus: Option<FocusView>,
    /// what the list pages say, in the order of BOARDS
    pub boards: [Option<Board>; 4],
    pub weather: Option<Weather>,
    /// the weather to play on the face for a moment (3 rain, 4 snow, 5 thunder, 0 hot), for how long, and a counter
    pub idle: Idle,
    pub sky: (u8, u32),
    pub sky_n: u32,
    /// celebrations so far
    pub party_n: u32,
    /// the sound for the latest one: 0 applause, 1 the chime, 2 a cheer, 3 none
    pub party_s: u8,
    /// show off about the update (again)
    pub news_n: u32,
    /// asked from the app to show an idle animation: which, and how many times it has been asked
    pub play_what: u8,
    pub play_n: u32,
    /// how it's to start up and shut down, if the bridge has said; and one asked for from the app, to see it
    pub shows: Option<crate::face::shows::Settings>,
    pub show_play: u8,
    pub show_play_n: u32,
    /// asked from the app to restart (true) or switch off (false)
    pub power_req: Option<bool>,
    /// how it does that, and what it does while an update comes in: 1 levels up, 2 hatches, 3 powers up (0: not told yet)
    pub upgrade: u8,
    /// an update is heard as well as seen
    pub upgrade_sound: bool,
    /// which version it had before, if the bridge says
    pub was: [u8; 3],
    /// a reminder to knock on the glass for: it's due (not just coming up), what it is, and when
    pub knock: (bool, String, String),
    pub knock_n: u32,
    /// Claude Code asks for permission: shown over everything, with Deny and Allow
    pub permit: Option<Permit>,
    pub mail: Mail,
    /// the last thing sent from here, to be shown (Message Animations), and how many there have been
    pub posted: Posted,
    pub posted_n: u32,
    pub internet: Internet,
    pub internet_n: u32,
    pub peek: Option<Peek>,
    pub mark: Option<alloc::sync::Arc<Mark>>,
    pub motor: Motor,
    /// Test It was pressed for the motor
    pub motor_try: u32,
    /// the song or video playing, shown in place of the face when the app asks for it
    pub np: Option<NowPlaying>,
    /// the bot's own stats
    pub sys: SysStats,
    /// goes up when new album art arrives
    pub art_n: u32,
    /// the page that goes with the app in front on the PC ("p2"), or "" when none does
    pub auto: String,
    pub auto_n: u32,
    /// page order from the companion app ("stats", "code", "p0", ..., "settings"); empty = the default
    pub layout: Vec<String>,
    pub layout_n: u32,
    /// Keyboard Mode's own page order and start page, to be kept for it. None from a bridge that doesn't say: the same ones
    pub kept: Option<(Vec<String>, String)>,
    /// the page to open at start-up
    pub start: String,
    /// "show this page now" from the app: the page id and a counter
    pub show: String,
    pub show_n: u32,
    /// the page it goes back to when nobody has touched it for so many seconds (0: it stays where it is); "turns": each in turn
    pub idle_page: String,
    pub idle_after: u32,
    /// "turn the page" from the app: on (1) or back (-1), and a counter
    pub turn: i8,
    pub turn_n: u32,
    /// how many taps on the body mean something (0 = none do, 2 or 3), and how firm they have to be (1 to 3)
    pub taps: (u8, u8),
    /// the live test is on: say how hard every knock is
    pub taps_test: bool,
    /// what holding a page other than the face does
    pub hold: Hold,
    /// Linked Screens: where a page can go, the page that has come here, and being asked for the one that's up (and
    /// which screen it's for)
    pub links: Links,
    pub guest: Guest,
    pub guest_n: u32,
    pub give: String,
    pub give_n: u32,
    /// Keyboard Mode
    pub away: Away,
    /// settings the app wants changed, waiting for main to apply them
    pub set_req: Option<SetReq>,
    /// the AI that answers (Claude, ChatGPT or Grok), as the bridge names it
    pub ai_name: String,
    /// what you call the bot ("" = DeskBudai)
    pub name: String,
    /// the wake word as the user set it ("" = the default)
    pub wake_phrase: String,
    /// a face reaction the AI asked for: (mood 0-11 as in face::Mood, for how long in ms), and a
    /// counter that goes up with each one
    pub mood: (u8, u32),
    pub mood_n: u32,
    /// bumped whenever anything above changes, so the UI knows to redraw
    pub ver: u32,
}

impl Shared {
    /// A message of its own on the screen.
    pub fn put_msg(&mut self, kind: MsgKind, text: String) {
        self.msg = Some((kind, text));
        self.msg_n = self.msg_n.wrapping_add(1);
    }

    /// Is a timer's time up?
    pub fn timer_due(&self, now: u64) -> bool {
        self.timer.as_ref().is_some_and(|t| now >= t.end)
    }

    /// Takes the timer off and says "Time's up".
    pub fn time_up(&mut self) {
        let label = self.timer.take().map(|t| t.label).unwrap_or_default();
        let mut text = String::from("Time's up");
        if !label.is_empty() {
            text.push_str(": ");
            text.push_str(&label);
        }
        self.put_msg(MsgKind::Toast, text);
    }

    /// The most urgent Claude Code state across all sessions, if there are any.
    /// The AI's name ("Claude" until the bridge says otherwise).
    pub fn called(&self) -> &str {
        if self.name.is_empty() { "DeskBudai" } else { &self.name }
    }
    pub fn ai(&self) -> &str {
        if self.ai_name.is_empty() { "Claude" } else { &self.ai_name }
    }

    /// One of the pages of buttons: its own, or the one that has come from another bot.
    pub fn buttons(&self, i: usize) -> Option<&Page> {
        if i == GUEST { self.guest.own.as_ref() } else { self.pages.get(i) }
    }
    /// What tells the bridge that a page is off to another screen, with the countdown that's running here.
    pub fn moving(&self, page: &str, to: &str, now: u64) -> String {
        let mut m = String::from("{\"t\":\"move\",\"page\":");
        crate::json::push_str_lit(&mut m, page);
        m.push_str(",\"to\":");
        crate::json::push_str_lit(&mut m, to);
        if let Some(t) = &self.timer {
            m.push_str(&alloc::format!(",\"timer\":{{\"left\":{},\"total\":{},\"label\":", t.end.saturating_sub(now) / 1000, t.total_s));
            crate::json::push_str_lit(&mut m, &t.label);
            m.push('}');
        }
        m.push('}');
        m
    }

    pub fn tasks(&self) -> &TaskGroups {
        static NONE: TaskGroups = TaskGroups::new();
        self.tgroups.as_deref().unwrap_or(&NONE)
    }
    pub fn page_order(&self) -> Vec<PageKind> {
        let n = self.pages.len();
        let mut v = alloc::vec![PageKind::Face];
        if self.layout.is_empty() {
            v.push(PageKind::Stats);
            v.push(PageKind::System);
            v.push(PageKind::Usage);
            v.push(PageKind::Code);
            v.extend((0..n).map(PageKind::Buttons));
        } else {
            for id in &self.layout {
                if let Some(k) = PageKind::from_id(id, n) {
                    if !v.contains(&k) {
                        v.push(k);
                    }
                }
            }
        }
        // settings can't be hidden, or there would be no way back from a bad change
        if !v.contains(&PageKind::Settings) {
            v.push(PageKind::Settings);
        }
        if self.away == Away::On {
            // the rest have nothing to show without the PC
            v.retain(|k| matches!(k, PageKind::Face | PageKind::Buttons(_) | PageKind::Settings));
        }
        v
    }

    pub fn cc_top(&self) -> Option<CcState> {
        self.cc.iter().map(|c| c.state).min()
    }

    pub const fn new() -> Self {
        Shared {
            link: Link::NoWifi,
            ip: None,
            stats: Stats { cpu: None, ram: None, disk: None, down: None, up: None, cpu_temp: None, gpu: None, gpu_temp: None, vram: None },
            stats_at: None,
            pages: Vec::new(),
            cc: Vec::new(),
            msg: None,
            msg_n: 0,
            more_n: 0,
            busy: false,
            confirm: None,
            wake_enabled: false,
            wake_n: 0,
            wake_listen: false,
            wake_now: false,
            stop_n: 0,
            nothing_n: 0,
            usage: None,
            usage_info: UsageInfo { plat: String::new(), model: String::new(), effort: String::new(), api: false, plan: String::new(), h5_at: String::new(), wk_at: String::new(), tok_h5: 0, tok_wk: 0, known: false },
            last_drop: "",
            wifi_drops: 0,
            pc_away: false,
            pc_away_n: 0,
            net_set_up: true,
            timer: None,
            call: String::new(),
            studio: false,
            meeting: None,
            meeting_deaf: false,
            focus: None,
            tgroups: None,
            boards: [None, None, None, None],
            weather: None,
            idle: Idle::USUAL,
            sky: (0, 0),
            sky_n: 0,
            party_n: 0,
            party_s: 0,
            news_n: 0,
            play_what: 0,
            play_n: 0,
            shows: None,
            show_play: 0,
            show_play_n: 0,
            power_req: None,
            upgrade: 0,
            upgrade_sound: true,
            was: [0; 3],
            knock: (false, String::new(), String::new()),
            knock_n: 0,
            all: None,
            all_n: 0,
            permit: None,
            mail: Mail { n: 0, kind: String::new(), head: String::new(), text: String::new(), sub: String::new(), wave: Vec::new(), btn: Vec::new(), max: 0, pill: String::new(), good: false, film: Vec::new() },
            posted: Posted { film: Vec::new(), text: String::new() },
            posted_n: 0,
            internet: Internet::default(),
            internet_n: 0,
            peek: None,
            mark: None,
            motor: Motor { on: false, alerts: false, taps: false, power: 0 },
            motor_try: 0,
            np: None,
            sys: SysStats {
                fps: 0,
                cpu: 0,
                input_us: 0,
                draw_us: 0,
                send_us: 0,
                parts_us: [0; 6],
                ram_used: 0,
                ram_size: 0,
                psram_used: 0,
                psram_size: 0,
                psram_chip: 0,
                psram_screens: 0,
                flash_size: 0,
                slot: "",
                slot_size: 0,
                image_size: 0,
                temp_x10: None,
                rssi: None,
                power: None,
                known: false,
            },
            art_n: 0,
            auto: String::new(),
            auto_n: 0,
            idle_page: String::new(),
            idle_after: 0,
            layout: Vec::new(),
            layout_n: 0,
            kept: None,
            start: String::new(),
            show: String::new(),
            show_n: 0,
            turn: 1,
            turn_n: 0,
            taps: (0, 2),
            taps_test: false,
            hold: Hold::Nothing,
            links: Links { left: false, right: false, hold: false, to: Vec::new() },
            guest: Guest { page: String::new(), own: None, from: String::new(), left: false, ctl: true, on: false },
            guest_n: 0,
            give: String::new(),
            give_n: 0,
            away: Away::Off,
            set_req: None,
            ai_name: String::new(),
            name: String::new(),
            wake_phrase: String::new(),
            mood: (0, 0),
            mood_n: 0,
            ver: 0,
        }
    }
}
