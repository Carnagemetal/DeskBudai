//! The pages you swipe to from the face: live PC stats, the bridge's button pages, and a card
//! that shows Claude's replies. Everything is drawn 16 rows at a time into a small buffer (the
//! chip has no room for a whole 480 x 480 frame) and only rows that changed are sent.
//!
//! Page 0 is the face (drawn by face.rs), 1 is PC stats, 2 is Claude Code status, 3.. are the
//! bridge's button pages.
//! The screen is round, so everything stays inside a circle of radius 240.

use alloc::{string::String, vec, vec::Vec};
use core::fmt::Write;

use crate::face::Canvas;
use crate::face::post::{Ask, Film, Post};
use crate::gfx::*;
use crate::model::{Away, Battery, Button, CcState, Hold, Link, Mail, Mark, MarkSt, MarkWords, MsgKind, PageKind, Round, Shared, Stroke};

const NSTRIPS: usize = (H as usize) / ROWS;

// colours
pub const BG: Rgb565 = Rgb565::BLACK;
const FG: Rgb565 = Rgb565::new(30, 61, 30);
const DIM: Rgb565 = Rgb565::new(17, 35, 19);
pub const FAINT: Rgb565 = Rgb565::new(7, 15, 9);
const BTN: Rgb565 = Rgb565::new(5, 11, 7);
const BTN_DOWN: Rgb565 = Rgb565::new(11, 23, 14);
const ACCENT: Rgb565 = Rgb565::new(11, 40, 31);
const AMBER: Rgb565 = Rgb565::new(31, 45, 4);
const RED: Rgb565 = Rgb565::new(29, 14, 7);
const GREEN: Rgb565 = Rgb565::new(8, 50, 12);
const NO: Rgb565 = Rgb565::new(15, 11, 5);

// button grid: two columns, three rows
const BTN_W: i32 = 156;
const BTN_H: i32 = 78;
const BTN_X: [i32; 2] = [158, 322];
const BTN_Y: [i32; 3] = [168, 258, 348];

// stats ring gauges: centres and the radius of the middle of the ring
const RING_X: [i32; 2] = [170, 310];
const RING_Y: [i32; 2] = [176, 316];
pub const RING_R: i32 = 60;
pub const RING_T: f32 = 11.0;

// status bar: centre line, and the rows it covers (whole strips, so the face can leave them alone)
const BAR_Y: i32 = 40;
const BAR_STRIPS: usize = 4;
pub const BAR_ROWS: i32 = (BAR_STRIPS * ROWS) as i32;

// settings page: row centres, the - and + buttons, the wake word switch
const SET_Y: [i32; 3] = [168, 262, 352];
const SET_MINUS_X: i32 = 118;
const SET_PLUS_X: i32 = 362;
const SET_R: i32 = 28;
const SET_PILL_W: i32 = 132;

/// What a tap at (x, y) on the settings page changes.
fn settings_tap(x: i32, y: i32) -> Option<SetAct> {
    let near = |cx: i32, cy: i32| (x - cx) * (x - cx) + (y - cy) * (y - cy) <= (SET_R + 14) * (SET_R + 14);
    for (row, make) in [(0usize, SetAct::Volume as fn(i8) -> SetAct), (1, SetAct::Brightness as fn(i8) -> SetAct)] {
        if near(SET_MINUS_X, SET_Y[row]) {
            return Some(make(-1));
        }
        if near(SET_PLUS_X, SET_Y[row]) {
            return Some(make(1));
        }
    }
    if (x - 240).abs() <= SET_PILL_W / 2 + 12 && (y - SET_Y[2]).abs() <= 36 {
        return Some(SetAct::WakeWord);
    }
    None
}

// message card text box
const CARD_X0: i32 = 72;
const CARD_X1: i32 = 408;
const CARD_Y0: i32 = 104;
const CARD_LINES: usize = 10;
const LINE_H: i32 = 28;

/// What the UI wants the network side to do.
#[derive(Debug, PartialEq)]
pub enum Act {
    Press { id: String, confirm: bool },
    Stats(bool),
    /// hold on the face to talk: true when listening starts, false when the finger lifts
    Voice(bool),
    /// "Hey Desk bot" with the question in the same breath: the answer is on its way
    Heard,
    /// a page other than the face was held, and the bridge knows what that does
    Held,
    /// Task Groups: start that one (its id), or (false) end it
    Group(String, bool),
    /// Linked Screens: this page (or "chat") goes to that screen ("left" and "right" for the ones beside it)
    Move(String, String),
    /// the page that came from another screen isn't up any more
    Left,
    /// stop listening and throw the recording away (a follow-up nobody asked)
    VoiceCancel,
    /// a change on the settings page
    Setting(SetAct),
    /// a now-playing button: "prev", "playpause" or "next"
    Media(&'static str),
    /// Keyboard Mode: this button's keys, typed by the bot itself
    Keys(Stroke),
    /// Keyboard Mode: this button asks for a second tap (its id)
    Arm(String),
    /// change to Keyboard Mode, or back to Full Mode
    Away(bool),
    /// Claude Code's question answered: its id, and "allow", "deny" or "pc" (answer it there)
    Permit(u32, &'static str),
    /// Intercom: something for the recording first (as net::Cmd::Note), then a button: the card's number and which one
    Mail(Option<u8>, Option<(u32, String)>),
    /// tapped while it was thinking: stop
    Stop,
    /// Ask All AIs: read this answer out, or (true) carry on with the AI that gave it: the question's number, and
    /// "agreed", "differ" or the AI
    All(u32, String, bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SetAct {
    /// one step quieter (-1) or louder (+1)
    Volume(i8),
    /// one step dimmer (-1) or brighter (+1)
    Brightness(i8),
    /// listen out for "Hey Desk bot", or not
    WakeWord,
}

/// What the settings page shows, kept up to date by main.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SettingsView {
    /// 0..=100
    pub volume: u8,
    pub brightness: u8,
    pub wake_word: bool,
    /// whether settings are remembered (a "deskbot" flash partition was found)
    pub saved: bool,
}

/// How long to hold still on the face before it starts listening, and the longest question.
const HOLD_TO_TALK_MS: u64 = 600;
const MAX_TALK_MS: u64 = 20_000;

// what's asked about Keyboard Mode: its text, then one button or two
const SHEET_Y0: i32 = 154;
const SHEET_BTN_Y: [i32; 2] = [338, 412];
const SHEET_BTN_W: i32 = 300;
const SHEET_BTN_H: i32 = 60;
// the way into Keyboard Mode on the settings page, and the way back (in the wake word's place)
const AWAY_Y: i32 = 416;
const AWAY_W: i32 = 320;

/// Something about Keyboard Mode, over the page it was asked on.
struct Sheet {
    /// change to it? Otherwise a button that needs the PC was tapped
    change: bool,
    lines: Vec<String>,
    page: usize,
    /// the finger: where it went down, where it is, and when it was last felt
    finger: Option<((i32, i32), (i32, i32), u64)>,
}
impl Sheet {
    fn pressed(&self) -> Option<usize> {
        let at = |(x, y): (i32, i32)| (0..if self.change { 2 } else { 1 }).find(|i| (x - 240).abs() <= SHEET_BTN_W / 2 + 6 && (y - SHEET_BTN_Y[*i]).abs() <= SHEET_BTN_H / 2 + 6);
        self.finger.and_then(|(from, to, _)| at(from).filter(|b| at(to) == Some(*b)))
    }
}

/// Linked Screens: the list of where a page can go, over that page.
struct SendTo {
    /// the first one shown
    top: usize,
    page: usize,
    at: u64,
    /// it opens under a finger, which has to lift first
    fresh: bool,
    finger: Option<((i32, i32), (i32, i32), u64)>,
}
const SEND_Y0: i32 = 134;
const SEND_STEP: i32 = 84;
const SEND_H: i32 = 74;
const SEND_W: i32 = 388;
const SEND_ROWS: usize = 4;
/// It goes away by itself after this long without a touch.
const SEND_MS: u64 = 20_000;
impl SendTo {
    fn row(&self, (x, y): (i32, i32), n: usize) -> Option<usize> {
        (0..SEND_ROWS.min(n.saturating_sub(self.top))).find(|i| (x - 240).abs() <= SEND_W / 2 && (y - SEND_Y0 - *i as i32 * SEND_STEP).abs() <= SEND_H / 2).map(|i| self.top + i)
    }
    fn pressed(&self, n: usize) -> Option<usize> {
        self.finger.filter(|_| !self.fresh).and_then(|(from, to, _)| self.row(from, n).filter(|r| self.row(to, n) == Some(*r)))
    }
}
/// The page that has come from another screen.
struct Visit {
    kind: PageKind,
    /// what was up before it, to go back to when it moves on
    back: PageKind,
    /// it has been up, so when it isn't any more it has gone
    seen: bool,
    ctl: bool,
}
/// A swipe takes the page to the next screen when it's this long and runs off the side of the glass: to within this much
/// of the edge. A shorter one turns the page as always.
const OFF_EDGE: i32 = 28;
const OFF_LONG: i32 = 170;
/// How long "From Desk" stays up.
const FROM_MS: u64 = 4000;

struct Card {
    kind: MsgKind,
    lines: Vec<String>,
    scroll: usize,
    shown_at: u64,
    /// several AIs' answers, a page each (Ask All AIs)
    all: Option<AllPage>,
}
impl Card {
    /// Lines of it on the screen at once.
    fn rows(&self) -> usize {
        if self.all.is_some() { ALL_LINES } else { CARD_LINES }
    }
    /// Which button of an answer's page is at (x, y): Hear It (0) or Carry On (1).
    fn button(&self, x: i32, y: i32) -> Option<usize> {
        let a = self.all.as_ref()?;
        let n = a.buttons();
        (0..n).find(|k| (x - ALL_BTN_X[n - 1][*k]).abs() <= ALL_BTN_W / 2 && (y - ALL_BTN_Y).abs() <= ALL_BTN_H / 2 + 6)
    }
}

/// The page of Ask All AIs that's up.
struct AllPage {
    id: u32,
    at: usize,
    of: usize,
    head: String,
    /// whose letter goes before the name ("" for none)
    ai: String,
    /// "agreed", "differ" or the AI; "" while there's nothing to hear
    what: String,
}
impl AllPage {
    /// Page `at` of a question's answers, and its words: what they agree on, where they differ, then each one's own.
    fn of(r: &Round, at: usize) -> (AllPage, String) {
        let two = if r.agreed.is_some() { 2 } else { 0 };
        let of = (two + r.each.len()).max(1);
        let at = at.min(of - 1);
        let page = |head: &str, ai: &str, what: &str| AllPage { id: r.id, at, of, head: head.into(), ai: ai.into(), what: what.into() };
        match (&r.agreed, at) {
            (Some((t, _, _)), 0) => (page("Agreed", "", "agreed"), t.clone()),
            (Some((_, d, _)), 1) => (page("Where They Differ", "", "differ"), d.clone()),
            _ => match r.each.get(at - two) {
                Some(s) => (page(&s.name, &s.ai, if s.text.is_some() && !s.bad { &s.ai } else { "" }), s.text.clone().unwrap_or_else(|| "Still thinking...".into())),
                None => (page("", "", ""), String::new()),
            },
        }
    }
    fn buttons(&self) -> usize {
        match self.what.as_str() {
            "" => 0,
            "differ" => 1,
            _ => 2,
        }
    }
}
// an answer's page: its words, its buttons, and the dots
const ALL_X: i32 = 52;
const ALL_LINES: usize = 9;
const ALL_Y0: i32 = 98;
const ALL_BTN_X: [[i32; 2]; 2] = [[240, 240], [154, 326]];
const ALL_BTN_Y: i32 = 404;
const ALL_BTN_W: i32 = 156;
const ALL_BTN_H: i32 = 48;
/// The rows at the bottom of the thinking face that say who has been asked.
pub const ASKED_Y: i32 = 400;
const ASKED_STRIPS: usize = 5;
/// A coding job's banner, under the eyes.
pub const PEEK_Y: i32 = 320;
const PEEK_STRIPS: usize = 10;
/// How long it takes to come and go, and how long a job that's done is said.
const PEEK_IN_MS: u64 = 250;
const PEEK_MS: u64 = 10_000;

/// Claude Code's or Codex's question, over everything else.
struct Asked {
    id: u32,
    run: bool,
    /// the local AI's: over the thinking face too, because the answer is waiting for it
    local: bool,
    /// only part of it is here, so there's no Allow
    part: bool,
    ai: String,
    who: String,
    tool: String,
    lines: Vec<String>,
    scroll: usize,
    /// the end of it has been on screen, so it can be allowed
    read: bool,
    at: u64,
    /// the finger: where it went down, where it is, and when it was last felt
    finger: Option<((i32, i32), (i32, i32), u64)>,
}
impl Asked {
    /// Deny, Allow or On the PC at (x, y).
    fn at(x: i32, y: i32) -> Option<usize> {
        if (y - ASK_BTN_Y).abs() <= BTN_H / 2 {
            return ASK_BTN_X.iter().position(|cx| (x - cx).abs() <= ASK_BTN_W / 2);
        }
        ((y - ASK_PC_Y).abs() <= 24 && (x - 240).abs() <= 110).then_some(2)
    }
    /// The button held down: only while the finger is still where it landed.
    fn pressed(&self) -> Option<usize> {
        let ((x0, y0), (x, y), _) = self.finger?;
        ((x - x0).abs() < 24 && (y - y0).abs() < 24).then(|| Self::at(x0, y0)).flatten()
    }
}
/// Intercom's card, over whatever page is up.
struct Letter {
    m: Mail,
    lines: Vec<String>,
    /// it's short enough for big letters
    big: bool,
    scroll: usize,
    at: u64,
    finger: Option<((i32, i32), (i32, i32), u64)>,
    /// when the finger went down
    held: u64,
    /// how far the bars have moved on
    tick: u64,
    /// recording since then; and it has stopped, after this many ms
    rec: Option<u64>,
    recorded: Option<u64>,
    /// it has been answered: it's on its way out
    gone: bool,
    bars: [u8; 13],
    /// how it's to come in, until that has begun (Message Animations), and whether it did
    film: Option<Film>,
    came: bool,
}
const MAIL_W: i32 = 392;
const MAIL_LINES: usize = 7;
const MAIL_BTN_H: i32 = 58;
impl Letter {
    fn of(m: &Mail, now: u64) -> Letter {
        let t = font_safe(&m.text);
        let (mut lines, mut big) = (wrap_with(&TITLE, &t, MAIL_W), true);
        if lines.len() > 3 {
            (lines, big) = (wrap_with(&BODY, &t, MAIL_W), false);
        }
        Letter { m: m.clone(), lines, big, scroll: 0, at: now, finger: None, held: 0, tick: 0, rec: None, recorded: None, gone: false, bars: [12; 13], film: Film::read(&m.film).filter(|f| f.n > 0 || f.joined > 0), came: false }
    }
    fn step(&self) -> i32 {
        if self.big { 42 } else { LINE_H }
    }
    /// The bars show: a recording's, or a voice note's.
    fn wavy(&self) -> bool {
        self.m.kind == "rec" || !self.m.wave.is_empty()
    }
    fn sub(&self, now: u64) -> String {
        if self.m.kind == "rec" {
            let s = self.recorded.unwrap_or_else(|| self.rec.map_or(0, |t| now.saturating_sub(t))) / 1000;
            return alloc::format!("{} of {}", crate::net::mmss(s as u32), crate::net::mmss(self.m.max));
        }
        font_safe(&self.m.sub)
    }
    /// Down the screen, all in the middle: the heading, the first line, the bars, the small line and the first buttons.
    fn places(&self) -> [i32; 5] {
        let text = self.lines.len().min(MAIL_LINES) as i32 * self.step();
        let wave = if self.wavy() { 78 } else { 0 };
        let sub = if self.m.sub.is_empty() && self.m.kind != "rec" { 0 } else { 34 };
        let rows = if self.tall() { self.m.btn.len() } else { self.m.btn.len().div_ceil(2) } as i32;
        let all = 34 + text + wave + sub + rows * (MAIL_BTN_H + 14) + 8;
        let y = 240 - all / 2;
        [y + 14, y + 38 + self.step() / 2, y + 38 + text + 36, y + 38 + text + wave + 14, y + 38 + text + wave + sub + 8 + MAIL_BTN_H / 2]
    }
    /// How wide button `i` has to be for its words.
    fn wide(&self, i: usize) -> i32 {
        self.m.btn.get(i).map_or(0, |b| width(&LABEL, &font_safe(&b.1)) + 46 + if self.mark(i).is_some() { 26 } else { 0 })
    }
    /// Two buttons side by side wouldn't fit: one under the other.
    fn tall(&self) -> bool {
        (0..self.m.btn.len()).step_by(2).any(|i| self.wide(i) + 14 + self.wide(i + 1) > 440)
    }
    /// Button `i`: its middle and its width. Two in a row, side by side in the middle, if there's room.
    fn button(&self, i: usize) -> (i32, i32, i32) {
        if self.tall() {
            return (240, self.places()[4] + i as i32 * (MAIL_BTN_H + 14), (0..self.m.btn.len()).map(|i| self.wide(i)).max().unwrap_or(0));
        }
        let w = |i: usize| self.wide(i);
        let first = i / 2 * 2;
        let (a, b) = (w(first), w(first + 1));
        let x0 = 240 - (a + b + if b > 0 { 14 } else { 0 }) / 2;
        let y = self.places()[4] + (i / 2) as i32 * (MAIL_BTN_H + 14);
        if i == first { (x0 + a / 2, y, a) } else { (x0 + a + 14 + b / 2, y, b) }
    }
    fn mark(&self, i: usize) -> Option<&'static str> {
        match self.m.btn.get(i)?.0.as_str() {
            "play" => Some("play"),
            "rec" => Some("mic"),
            _ => None,
        }
    }
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.m.btn.len()).find(|i| {
            let (cx, cy, w) = self.button(*i);
            (x - cx).abs() <= w / 2 + 6 && (y - cy).abs() <= MAIL_BTN_H / 2 + 6
        })
    }
    fn pressed(&self) -> Option<usize> {
        let ((x0, y0), (x, y), _) = self.finger?;
        ((x - x0).abs() < 24 && (y - y0).abs() < 24).then(|| self.at(x0, y0)).flatten()
    }
}

/// Where its parts are: the lines of the question, the buttons, and "Answer on the PC".
const ASK_Y0: i32 = 134;
const ASK_LINES: usize = 6;
const ASK_BTN_Y: i32 = 366;
const ASK_BTN_X: [i32; 2] = [155, 325];
const ASK_BTN_W: i32 = 156;
const ASK_PC_Y: i32 = 434;
/// A finger already on its way when the question appears doesn't answer it.
const ASK_GUARD_MS: u64 = 700;

pub struct Ui {
    asked: Option<Asked>,
    /// Intercom's card, and one that was tapped away (an announcement needs no answer)
    mail: Option<Letter>,
    mail_gone: u32,
    /// the last question answered or gone, so it doesn't come back
    asked_done: u32,
    /// Keyboard Mode's own questions
    sheet: Option<Sheet>,
    /// Linked Screens
    send_to: Option<SendTo>,
    visit: Option<Visit>,
    guest_seen: u32,
    give_seen: u32,
    /// where the page came from, and until when that's said
    came: Option<(String, u64)>,
    pub page: usize,
    /// finger state: where it went down, when, and where it is now
    down: Option<(i32, i32, u64)>,
    cur: (i32, i32),
    gone_at: Option<u64>,
    pressed: Option<usize>,
    card: Option<Card>,
    seen_msg: u32,
    seen_all: u32,
    seen_knock: u32,
    /// there's a knock to do since then (0 = none)
    knock_due: u64,
    /// what that knock says: with more than one waiting, the newest and the names of the others
    words: (bool, String, String),
    seen_ver: u32,
    shown_stats: bool,
    dirty: bool,
    drawn_at: u64,
    /// per strip: hash of what the screen shows (0 = unknown, so it gets sent)
    shown: [u32; NSTRIPS],
    /// face.rs needs a black screen when we hand back to it
    pub face_needs_clear: bool,
    /// hold-to-talk: listening since, and waiting for the answer until
    listening: Option<u64>,
    thinking_until: u64,
    /// thinking since then (0: it isn't)
    thought_at: u64,
    /// a tap while it's thinking stops it, and a pill says so (the bot only: the Companion has a button of its own)
    pub tap_stops: bool,
    /// the question was started on the face, so the face shows listening and thinking itself
    /// (from a reply card the listening and thinking screens are used instead)
    on_face: bool,
    /// listening was started by "Hey Desk bot", so it ends when you stop talking
    handsfree: bool,
    seen_wake: u32,
    /// set by main when a hands-free recording hears you stop talking
    pub speech_ended: bool,
    /// set by main: whether anything was said in the current recording, and whether the bot is talking
    pub spoke: bool,
    pub speaking: bool,
    /// after a spoken question is answered: when the answer arrived (then listen for a follow-up once
    /// the bot has finished saying it), and whether its speech has started yet
    followup_at: Option<u64>,
    saw_speaking: bool,
    /// the current listening is that follow-up window
    followup: bool,
    seen_nothing: u32,
    /// microphone level 0..1000 for the listening screen (set by main from audio::LEVEL)
    pub mic_level: u16,
    /// the settings page's values, set by main
    pub settings: SettingsView,
    /// the pages in the order the app chose (the face first), and what it was worked out from
    order: Vec<PageKind>,
    /// which screen of the Task Groups page is up, and the name of the group this bot is in while that's on
    group_at: usize,
    /// taps there count from this time on: a second one isn't for what has come up under the finger
    group_from: u64,
    in_group: Option<String>,
    group_was: String,
    order_key: (u32, usize, u32),
    /// the start page has been shown (once per boot)
    started: bool,
    show_seen: u32,
    turn_seen: u32,
    /// this touch has been a hold already: it does nothing more, however it ends
    held: bool,
    /// a wireless update in progress: percent done
    ota: Option<u8>,
    /// the AI's name, for reply cards
    ai_name: String,
    /// the wake word, shown quoted on the settings page
    wake_label: String,
    /// set by main from the power chip: Some when a battery is fitted, and whether USB power is in
    pub battery: Option<Battery>,
    pub usb: bool,
    /// answers and messages are shown somewhere else (the desktop version's speech bubbles), so they
    /// don't cover the page
    pub bubbles: bool,
    seen_more: u32,
    seen_stop: u32,
    /// the Windows Companion: the top bar has no power or plan usage, only a timer, a call and a lost link
    pub no_power: bool,
    /// what the status bar over the face last showed (per strip), so it is only sent when it changes
    bar_shown: [u32; BAR_STRIPS],
    /// the meeting sign and focus ring over the face, as last sent
    sign_shown: [u32; NSTRIPS],
    /// page change animation: the page we came from, when it started, and the direction
    /// (-1 = content moves left, the next page comes in from the right)
    slide: Option<(usize, u64, i32)>,
    /// when someone last touched it or asked for a page, and when it last turned a page by itself (Take Turns)
    used_at: u64,
    turned_at: u64,
    /// Two whole-screen images in PSRAM, if there is PSRAM: what the screen last showed, and the page
    /// a slide is going to. With them a slide frame is a quick copy instead of drawing two pages.
    cache: Option<(&'static mut [u8], &'static mut [u8])>,
    /// the first image holds what is on screen (false while the face is showing)
    shown_valid: bool,
    /// the second image holds the page being slid to
    slide_ready: bool,
    /// the 16-row strip being drawn (15 KB, kept on the heap: on the stack it overflowed the main task)
    strip: Vec<u8>,
    /// the folder that is open (button positions, outermost first) and the page it is on
    folder: Vec<usize>,
    folder_page: usize,
    /// the now-playing button being touched
    np_pressed: Option<usize>,
    /// "Hey Desk bot" was heard: start listening at this time
    wake_at: Option<u64>,
    /// when a now-playing screen last appeared or was touched (its buttons show for a while after)
    np_touch_at: u64,
    /// whether a now-playing screen was in front last frame
    np_was: bool,
    /// app-aware pages: the last auto message seen, and the page to go back to (and the page we
    /// went to) once the app is no longer in front
    auto_seen: u32,
    auto_from: Option<(usize, usize)>,
    /// Message Animations: which card is coming in over the face (0: none), and whether it can be read yet; a tap wants it to
    /// get on with it; the card that was answered goes down again; and what has been sent, till it can be shown
    reel: u32,
    reel_up: bool,
    hurry: bool,
    sink: bool,
    posted_seen: u32,
    posted: Option<(Film, String, u64)>,
    /// the finger was down last time, and the face was on the screen before this update
    was_down: bool,
    tapped: bool,
    /// the internet: what has been seen to, and what's still to be shown (since when)
    net_seen: u32,
    net_due: Option<u64>,
    /// a coding job's banner: the one that was tapped away, and the one that's up (since when)
    peek_gone: u32,
    peek_at: Option<(u32, u64)>,
    /// the one that has been said, and when the finger that tapped one away was last there
    peek_said: u32,
    peek_lift: u64,
    /// the task group's mark: whose name was last up and till when, when it's up again, the news it has told of, the one
    /// that was tapped (it needn't pulse any more), and whether a finger is down
    mark_of: String,
    mark_until: u64,
    mark_next: u64,
    mark_seen: u32,
    mark_calm: u32,
    mark_down: bool,
    /// the border that goes round what's drawn over the face
    edge: Option<Rgb565>,
    /// ...as it was last sent
    edge_shown: Option<Rgb565>,
    face_was: bool,
    /// its picture, in the second cached image: whose it is, how many strips are drawn, and which version
    picture: (u32, usize, u32),
    flash: bool,
}

/// Album art for the now-playing screen: width, height and RGB565 big-endian pixels (as the screen
/// takes them).
static ART: embassy_sync::blocking_mutex::Mutex<embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex, core::cell::RefCell<Option<(u16, u16, alloc::sync::Arc<crate::model::BigVec<u8>>)>>> =
    embassy_sync::blocking_mutex::Mutex::new(core::cell::RefCell::new(None));

/// New album art (kept in PSRAM).
pub fn set_art(w: u16, h: u16, px: crate::model::BigVec<u8>) {
    ART.lock(|a| *a.borrow_mut() = Some((w, h, alloc::sync::Arc::new(px))));
}

/// What plays now has no cover.
pub fn clear_art() {
    ART.lock(|a| *a.borrow_mut() = None);
}

/// The song marquee under the face: three strips at the bottom of the screen.
pub const MARQUEE_STRIPS: usize = 3;
pub const MARQUEE_Y: i32 = H - (MARQUEE_STRIPS * ROWS) as i32;

/// The words after a knock: where they start (the face stays above it), and the strips they're in.
pub const KNOCK_Y: i32 = 304;
const KNOCK_STRIPS: usize = 7;
const VIOLET: Rgb565 = Rgb565::new(23, 40, 31);
/// What a knock comes to: the eyes do it, or it's a card. Either way it's heard; true is the insistent one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rap {
    Knock(bool),
    Card(bool),
}

/// The pause between hearing "Hey Desk bot" and starting to listen.
const WAKE_PAUSE_MS: u64 = 500;

/// How long the now-playing buttons stay after the screen appears or is touched.
const NP_BUTTONS_MS: u64 = 5000;

/// The now-playing screen's touch buttons: previous, play/pause, next (centre x, y, radius).
const NP_BTN: [(i32, i32, i32); 3] = [(150, 400, 34), (240, 400, 40), (330, 400, 34)];

/// Bytes in one whole-screen image.
pub const FRAME_BYTES: usize = (W * H * 2) as usize;

/// How long each page stays when they take turns as the idle screen.
pub const TURN_MS: u64 = 20_000;
/// How long a page slide takes.
const SLIDE_MS: u64 = 260;

impl Ui {
    pub fn new() -> Self {
        Ui {
            page: 0,
            down: None,
            cur: (0, 0),
            gone_at: None,
            pressed: None,
            card: None,
            asked: None,
            mail: None,
            mail_gone: 0,
            asked_done: 0,
            sheet: None,
            send_to: None,
            visit: None,
            guest_seen: 0,
            give_seen: 0,
            came: None,
            seen_msg: 0,
            seen_all: 0,
            seen_knock: 0,
            knock_due: 0,
            words: (false, String::new(), String::new()),
            seen_ver: 0,
            shown_stats: false,
            dirty: true,
            drawn_at: 0,
            shown: [0; NSTRIPS],
            face_needs_clear: false,
            listening: None,
            thinking_until: 0,
            thought_at: 0,
            tap_stops: false,
            on_face: false,
            handsfree: false,
            seen_wake: 0,
            speech_ended: false,
            spoke: false,
            speaking: false,
            followup_at: None,
            saw_speaking: false,
            followup: false,
            seen_nothing: 0,
            mic_level: 0,
            settings: SettingsView::default(),
            order: alloc::vec![PageKind::Face, PageKind::Stats, PageKind::Code, PageKind::Settings],
            group_at: 0,
            group_from: 0,
            group_was: String::new(),
            in_group: None,
            order_key: (u32::MAX, usize::MAX, 0),
            started: false,
            show_seen: 0,
            turn_seen: 0,
            held: false,
            ota: None,
            ai_name: String::from("Claude"),
            wake_label: String::from("\"Hey Desk bot\""),
            battery: None,
            usb: true,
            no_power: false,
            bubbles: false,
            seen_more: 0,
            seen_stop: 0,
            bar_shown: [0; BAR_STRIPS],
            sign_shown: [0; NSTRIPS],
            folder: Vec::new(),
            folder_page: usize::MAX,
            np_pressed: None,
            wake_at: None,
            np_touch_at: 0,
            np_was: false,
            auto_seen: 0,
            auto_from: None,
            reel: 0,
            reel_up: false,
            hurry: false,
            sink: false,
            posted_seen: 0,
            posted: None,
            was_down: false,
            tapped: false,
            net_seen: 0,
            net_due: None,
            peek_gone: 0,
            peek_at: None,
            peek_said: 0,
            peek_lift: 0,
            mark_of: String::new(),
            mark_until: 0,
            mark_next: 0,
            mark_seen: 0,
            mark_calm: 0,
            mark_down: false,
            edge: None,
            edge_shown: None,
            face_was: false,
            picture: (0, 0, 0),
            flash: false,
            slide: None,
            used_at: 0,
            turned_at: 0,
            cache: None,
            shown_valid: false,
            slide_ready: false,
            strip: alloc::vec![0u8; W as usize * 2 * ROWS],
        }
    }

    /// Give the UI two whole-screen buffers (FRAME_BYTES each) for smooth page slides.
    pub fn set_cache(&mut self, shown: &'static mut [u8], next: &'static mut [u8]) {
        if shown.len() >= FRAME_BYTES && next.len() >= FRAME_BYTES {
            self.cache = Some((shown, next));
        }
    }

    pub fn page_count(&self) -> usize {
        self.order.len()
    }

    /// What is on page `i` (None for usize::MAX, a closed card, while sliding).
    fn kind_of(&self, i: usize) -> Option<PageKind> {
        self.order.get(i).copied()
    }
    pub fn kind(&self) -> Option<PageKind> {
        self.kind_of(self.page)
    }

    /// Follow the page order from the app, keeping the same page on screen if it is still there.
    fn sync_order(&mut self, s: &Shared) {
        let key = (s.layout_n, s.pages.len(), self.guest_seen);
        if key == self.order_key {
            return;
        }
        let was = self.kind();
        self.order = s.page_order();
        if let Some(v) = self.visit.as_ref().filter(|v| !self.order.contains(&v.kind)) {
            self.order.push(v.kind); // (it isn't one of its own pages, or it's a hidden one)
        }
        self.order_key = key;
        self.folder.clear();
        self.page = was.and_then(|k| self.order.iter().position(|o| *o == k)).unwrap_or(0);
        self.slide = None;
        self.dirty = true;
    }

    /// A reply or message covers the page.
    fn covered(&self) -> bool {
        self.card.is_some() && !self.bubbles
    }

    /// The page being left when a slide starts; a card that covers it is put away.
    fn leave(&mut self) -> usize {
        if self.covered() {
            self.card = None;
            return usize::MAX;
        }
        self.page
    }

    /// Go to page `i` with the usual slide.
    fn go_to(&mut self, i: usize, now: u64) {
        if i == self.page && !self.covered() {
            return;
        }
        let from = self.leave();
        let dir = if i > self.page { -1 } else { 1 };
        self.page = i;
        self.slide = Some((from, now, dir));
        self.slide_ready = false;
    }

    /// Left alone for long enough, it goes back to its idle screen. Anything over the page waits its turn, and so does a page
    /// that came up with the app in front.
    fn rest(&mut self, now: u64, s: &Shared) {
        let busy = self.down.is_some() || self.in_conversation() || self.speaking || self.covered() || self.asked.is_some() || self.mail.as_ref().is_some_and(|m| !m.gone) || self.sheet.is_some() || self.send_to.is_some() || self.knock_due != 0;
        if busy {
            self.used_at = now;
        }
        let with_app = self.auto_from.is_some_and(|(_, went)| went == self.page);
        // (a page that was sent here stays until it's touched away)
        if busy || self.visiting() || !self.started || s.idle_after == 0 || with_app || self.ota.is_some() || self.slide.is_some() || now.saturating_sub(self.used_at) < s.idle_after as u64 * 1000 {
            return;
        }
        if s.idle_page != "turns" {
            // (a page that has been hidden since: the face)
            let to = PageKind::from_id(&s.idle_page, s.pages.len()).and_then(|k| self.order.iter().position(|o| *o == k)).unwrap_or(0);
            self.go_to(to, now);
        } else if self.turned_at == 0 || now.saturating_sub(self.turned_at) >= TURN_MS {
            self.turned_at = now;
            // every page but Settings, which is only for touching
            let n = self.page_count();
            if let Some(to) = (1..n).map(|i| (self.page + i) % n).find(|i| self.order[*i] != PageKind::Settings) {
                let from = self.leave();
                self.page = to;
                self.slide = Some((from, now, -1));
                self.slide_ready = false;
            }
        }
    }

    /// The next page (1) or the one before (-1), round and round.
    fn turn(&mut self, by: i8, now: u64) {
        let n = self.page_count();
        let from = self.leave();
        self.page = if by > 0 { (self.page + 1) % n } else { (self.page + n - 1) % n };
        self.slide = Some((from, now, if by > 0 { -1 } else { 1 }));
        self.slide_ready = false;
    }

    #[allow(dead_code)]
    pub fn ota(&self) -> Option<u8> {
        self.ota
    }
    /// A wireless update in progress (percent), or None when there isn't one.
    pub fn set_ota(&mut self, p: Option<u8>) {
        if self.ota != p {
            self.ota = p;
            self.slide = None;
            self.dirty = true;
            self.shown = [0; NSTRIPS];
        }
    }

    /// New values for the settings page; redraws it if they changed.
    pub fn set_settings(&mut self, v: SettingsView) {
        if self.settings != v {
            self.settings = v;
            self.dirty = true;
        }
    }


    /// Spotify's song is shown in place of the face.
    pub fn showing_np(&self, s: &Shared) -> bool {
        s.np.as_ref().is_some_and(|n| n.face) && self.showing_face() && self.listening.is_none() && self.thinking_until == 0
    }

    /// A now-playing screen is in front: in place of the face, or the Now playing page.
    fn np_screen(&self, s: &Shared) -> bool {
        !self.covered() && !self.asking() && !self.mailing() && self.slide.is_none() && (self.showing_np(s) || (self.kind() == Some(PageKind::Music) && self.listening.is_none() && self.thinking_until == 0))
    }

    /// The media buttons show for 5 s after the screen appears or is touched, then hide.
    fn np_buttons_shown(&self, now: u64) -> bool {
        now.saturating_sub(self.np_touch_at) < NP_BUTTONS_MS && !(self.visiting() && self.visit.as_ref().is_some_and(|v| !v.ctl))
    }

    /// The song's scrolling line under the face is showing.
    pub fn showing_marquee(&self, s: &Shared, now: u64) -> bool {
        s.np.as_ref().is_some_and(|n| n.marquee && (n.always || now < n.until)) && self.showing_face() && !self.face_listening()
    }

    /// Draw the song's scrolling line under the face (rows from MARQUEE_Y) and send it.
    pub fn render_marquee_over_face<C: Canvas>(&mut self, c: &mut C, s: &Shared, now: u64) {
        let Some((line, w)) = marquee_line(s) else { return };
        let mut buf = core::mem::take(&mut self.strip);
        for si in 0..MARQUEE_STRIPS {
            let y0 = MARQUEE_Y + (si * ROWS) as i32;
            buf.fill(0);
            draw_marquee(&mut Strip::new(&mut buf[..], y0), s, &line, w, now);
            draw_edge(&mut buf[..], y0, self.edge);
            c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
        }
        self.strip = buf;
    }

    /// The whole page in one go, for a screen that isn't sent in strips (the desktop version).
    #[allow(dead_code)]
    pub fn draw_whole(&mut self, t: &mut Strip, s: &Shared, now: u64) {
        self.seen_ver = s.ver;
        self.drawn_at = now;
        self.draw(t, s, now, 0, H);
    }
    /// The status bar as it shows over the face, and the song's line, for the desktop version.
    #[allow(dead_code)]
    pub fn draw_bar_whole(&self, t: &mut Strip, s: &Shared, now: u64) {
        self.draw_bar(t, s, now, true);
    }
    #[allow(dead_code)]
    /// A task is due or coming up (`knock_n`): the eyes knock on the glass, then the words come up under them. It waits
    /// for a question to be over (`busy`: something else, such as talking, is going on), and with something else on the
    /// screen it's a card instead. Says what to do now.
    pub fn knock(&mut self, s: &Shared, face: &mut crate::face::Face, busy: bool, room: bool, now: u64) -> Option<Rap> {
        if s.knock_n != self.seen_knock {
            self.seen_knock = s.knock_n;
            let (hard, title, line) = s.knock.clone();
            // one still waiting for its moment isn't lost: it's named under the new one
            self.words = if self.knock_due != 0 {
                let (was_hard, was, more) = &self.words;
                let also = more.strip_prefix("Also: ").map_or(was.clone(), |m| alloc::format!("{was}, {m}"));
                (hard || *was_hard, title, alloc::format!("Also: {also}"))
            } else {
                (hard, title, line)
            };
            self.knock_due = now.max(1);
        }
        if face.knocking() && !self.showing_face() {
            face.stop_knock(now);
        }
        if face.knock_missed() {
            self.knock_due = now.max(1);
        }
        if self.knock_due == 0 {
            return None;
        }
        face.end_treat(now); // (that was only for fun)
        let busy = busy || self.in_conversation() || face.partying() || face.showing_off();
        if busy && now.saturating_sub(self.knock_due) < 60_000 {
            return None;
        }
        self.knock_due = 0;
        self.used_at = now;
        let hard = self.words.0;
        Some(if room && self.showing_face() && face.knock(now, hard) { Rap::Knock(hard) } else { Rap::Card(hard) })
    }
    /// The words of the knock, as a title and a line.
    pub fn knock_text(&self) -> String {
        alloc::format!("{}: {}", self.words.1, self.words.2)
    }
    /// There's a knock waiting for its moment.
    #[allow(dead_code)]
    pub fn knock_due(&self) -> bool {
        self.knock_due != 0
    }
    /// The words after a knock, over the bottom of the face; `up` is how far they have come (Face::knock_words).
    pub fn render_knock_over_face<C: Canvas>(&mut self, c: &mut C, up: i32) {
        let mut buf = core::mem::take(&mut self.strip);
        for si in 0..KNOCK_STRIPS {
            let y0 = KNOCK_Y + (si * ROWS) as i32;
            buf.fill(0);
            draw_knock(&mut Strip::new(&mut buf[..], y0), &self.words, up);
            draw_edge(&mut buf[..], y0, self.edge);
            c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
        }
        self.strip = buf;
    }
    /// Who has been asked (Ask All AIs), for the bottom of the thinking face: None unless it's several. The number
    /// changes with each answer that comes in.
    pub fn asked_all(&self, s: &Shared) -> Option<u32> {
        s.all.as_ref().filter(|r| r.shown.is_none() && self.face_thinking()).map(|_| s.all_n)
    }
    /// Thinking, and a tap would stop it: "Tap to Stop" shows.
    pub fn stop_pill(&self) -> bool {
        self.tap_stops && self.thinking() && !self.covered() && !self.mailing()
    }
    /// The row that who has been asked and "Tap to Stop" start at, under the face.
    pub fn under_face(&self, s: &Shared) -> i32 {
        if self.stop_pill() && self.asked_all(s).is_some() { STOP_Y } else { ASKED_Y }
    }
    #[allow(dead_code)]
    pub fn render_asked_over_face<C: Canvas>(&mut self, c: &mut C, s: &Shared) {
        let mut buf = core::mem::take(&mut self.strip);
        for y0 in (self.under_face(s)..H).step_by(ROWS) {
            buf.fill(0);
            self.draw_asked_whole(&mut Strip::new(&mut buf[..], y0), s);
            draw_edge(&mut buf[..], y0, self.edge);
            c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
        }
        self.strip = buf;
    }
    #[allow(dead_code)]
    pub fn draw_asked_whole(&self, t: &mut Strip, s: &Shared) {
        if let Some(r) = s.all.as_ref().filter(|_| self.asked_all(s).is_some()) {
            draw_asked(t, r, if self.stop_pill() { ASKED_HIGH } else { ASKED_MID });
        }
        if self.stop_pill() {
            draw_stop(t);
        }
    }
    /// Put page `at` of several AIs' answers on the card that's up.
    fn all_page(&mut self, r: &Round, at: usize) {
        let (page, words) = AllPage::of(r, at);
        if let Some(c) = &mut self.card {
            (c.lines, c.scroll, c.all) = (wrap(&words, W - 2 * ALL_X), 0, Some(page));
            self.dirty = true;
        }
    }
    #[allow(dead_code)]
    pub fn draw_knock_whole(&self, t: &mut Strip, up: i32) {
        draw_knock(t, &self.words, up);
    }
    pub fn draw_marquee_whole(&self, t: &mut Strip, s: &Shared, now: u64) {
        if let Some((line, w)) = marquee_line(s) {
            draw_marquee(t, s, &line, w, now);
        }
    }

    /// Forget what the screen shows, so the next draw sends every row (after the face drew on it).
    pub fn invalidate(&mut self) {
        self.shown = [0; NSTRIPS];
        self.dirty = true;
    }

    /// The face is on screen (page 0, no reply card over it).
    pub fn showing_face(&self) -> bool {
        let busy = self.listening.is_some() || self.thinking_until != 0;
        self.page == 0 && !self.asking() && (self.reel != 0 || !self.covered() && !self.mailing()) && self.slide.is_none() && self.ota.is_none() && (!busy || self.on_face)
    }

    /// Claude Code's question is on screen. (Talking to the bot comes first, and an update covers it.)
    pub fn asking(&self) -> bool {
        self.asked.as_ref().is_some_and(|a| a.local || self.thinking_until == 0) && self.listening.is_none() && self.ota.is_none()
    }

    /// Intercom's card is on screen. Talking to the bot, an answer, and a timer that has rung come first; an alert goes over
    /// everything but Allow or Deny. One that's being recorded for stays.
    pub fn mailing(&self) -> bool {
        self.mail.as_ref().is_some_and(|m| {
            let clear = match &self.card {
                Some(_) if !self.bubbles => m.rec.is_some() || m.m.kind == "alert",
                _ => true,
            };
            clear && !m.gone && self.listening.is_none() && self.thinking_until == 0 && self.ota.is_none() && !self.asking()
        })
    }
    /// An alert is up: it's loud, and flashes until it's answered.
    pub fn alerting(&self) -> bool {
        self.mailing() && self.mail.as_ref().is_some_and(|m| m.m.kind == "alert")
    }
    /// It's to be heard, even while Allow or Deny is over it. (Not while it's listening to you.)
    pub fn alert_sounds(&self) -> bool {
        self.listening.is_none() && self.ota.is_none() && self.mail.as_ref().is_some_and(|m| m.m.kind == "alert" && !m.gone)
    }
    /// It's recording for Intercom.
    pub fn noting(&self) -> bool {
        self.mail.as_ref().is_some_and(|m| m.rec.is_some())
    }
    /// This recording ends by itself, when the speaker stops.
    pub fn note_ends(&self) -> bool {
        self.mail.as_ref().is_some_and(|m| m.m.kind == "say")
    }
    /// Show Intercom's card, put it away, and see to its buttons and its recording. While it's up, touches are its own.
    fn letter(&mut self, now: u64, touch: &mut Option<(u16, u16)>, s: &Shared) -> Option<Act> {
        let new = Some(&s.mail).filter(|m| m.n != 0 && !m.kind.is_empty() && s.link == Link::Online && m.n != self.mail_gone && self.ota.is_none());
        let same = new.map(|m| m.n) == self.mail.as_ref().map(|m| m.m.n);
        if !same && (self.down.is_none() && touch.is_none() || self.noting()) {
            let rec = self.noting();
            self.mail = new.map(|m| Letter::of(m, now));
            self.dirty = true;
            if self.mail.is_some() {
                self.slide = None;
            }
            if rec {
                return Some(Act::Mail(Some(2), None));
            }
        }
        if !self.mailing() {
            // a line on the face: tap it to see what's waiting
            if self.showing_face() && self.mail_pill(s) && !s.mail.good {
                if let Some((_, y)) = *touch {
                    if y as i32 >= ASKED_Y && self.down.is_none() {
                        *touch = None;
                        self.mail_gone = s.mail.n;
                        return Some(Act::Mail(None, Some((s.mail.n, "open".into()))));
                    }
                }
            }
            return None;
        }
        let (level, spoke, ended) = (self.mic_level, self.spoke, self.speech_ended);
        let m = self.mail.as_mut()?;
        let n = m.m.n;
        let answer = |id: &str| Some((n, String::from(id)));
        // it listens as soon as it's up
        if m.rec.is_none() && m.recorded.is_none() && (m.m.kind == "rec" || m.m.kind == "say") && now.saturating_sub(m.at) > 400 {
            m.rec = Some(now);
            self.dirty = true;
            return Some(Act::Mail(Some(0), None));
        }
        if let Some(t) = m.rec {
            let ms = now.saturating_sub(t);
            if ms / 110 != m.tick {
                m.tick = ms / 110;
                m.bars.rotate_left(1);
                m.bars[12] = (12 + level as u32 * 88 / 700).min(100) as u8;
                self.dirty = true;
            }
            if m.m.kind == "say" {
                if ended && spoke {
                    (m.rec, m.recorded, m.gone) = (None, Some(ms), true);
                    self.dirty = true;
                    return Some(Act::Mail(Some(1), answer("said")));
                }
                // nobody said anything: the buttons are still there
                if ms > 8000 && !spoke || ended {
                    (m.rec, m.recorded) = (None, Some(ms));
                    return Some(Act::Mail(Some(2), None));
                }
            }
            if ms >= m.m.max as u64 * 1000 {
                (m.rec, m.recorded, m.gone) = (None, Some(ms), m.m.kind == "say");
                return Some(Act::Mail(Some(1), if m.gone { answer("said") } else { None }));
            }
        }
        // it's still coming in: there's nothing to press yet, but a tap can hurry it up
        if self.reel == n && !self.reel_up {
            self.hurry |= touch.take().is_some();
            (m.at, m.finger) = (now, None);
            return None;
        }
        let was = m.pressed();
        let mut act = None;
        if let Some((x, y)) = touch.take() {
            let here = (x as i32, y as i32);
            let from = m.finger.map_or(here, |f| f.0);
            if m.finger.is_none() {
                m.held = now;
            }
            let t0 = m.held;
            m.finger = Some((from, here, now));
            // hold the screen to record an answer
            let still = (here.0 - from.0).abs() < 24 && (here.1 - from.1).abs() < 24;
            if still && was.is_none() && now.saturating_sub(t0) > 700 && matches!(m.m.kind.as_str(), "message" | "note" | "say") && m.m.btn.iter().any(|b| b.0 == "reply" || b.0 == "rec" || b.0 == "play") {
                m.gone = true;
                act = Some(Act::Mail(m.rec.take().map(|_| 2), answer("rec")));
            }
        } else if let Some((from, to, t)) = m.finger {
            if now.saturating_sub(t) >= 90 {
                let dy = to.1 - from.1;
                if let Some(b) = was.filter(|_| same && now.saturating_sub(m.at) > 350) {
                    let id = m.m.btn[b].0.clone();
                    let rec = match m.rec.take() {
                        Some(_) if id == "send" => Some(1),
                        Some(_) => Some(2),
                        None => None,
                    };
                    m.gone = true;
                    self.sink = m.came && matches!(id.as_str(), "done" | "dismiss" | "later" | "way" | "r0" | "r1" | "r2");
                    act = Some(Act::Mail(rec, answer(&id)));
                } else if dy.abs() > 40 {
                    let max = m.lines.len().saturating_sub(MAIL_LINES);
                    let step = (dy.abs() / m.step()).clamp(1, MAIL_LINES as i32 - 1) as usize;
                    m.scroll = if dy < 0 { (m.scroll + step).min(max) } else { m.scroll.saturating_sub(step) };
                } else if m.m.kind == "announce" {
                    m.gone = true;
                    self.mail_gone = n;
                }
                m.finger = None;
                self.dirty = true;
            }
        }
        if self.mail.as_ref().is_some_and(|m| m.pressed() != was) {
            self.dirty = true;
        }
        act
    }
    /// Message Animations: begin, carry on and end them. After `update`, every time. `may`: this one may move here now (the
    /// Companion minds full-screen apps); `touch`: a finger is down. What it gives back is to be said in words instead.
    pub fn posts(&mut self, s: &Shared, face: &mut crate::face::Face, now: u64, may: impl Fn(&Film) -> bool, joined: Ask, touch: bool) -> Option<String> {
        let (mailing, np) = (self.mailing(), s.np.as_ref().is_some_and(|n| n.face));
        let tapped = touch && !core::mem::replace(&mut self.was_down, touch);
        self.tapped = tapped;
        let mut words = None;
        // ---- sent from here ----
        if s.posted_n != self.posted_seen {
            self.posted_seen = s.posted_n;
            self.posted = Film::read(&s.posted.film).map(|f| (f, s.posted.text.clone(), now));
        }
        if let Some((f, text, at)) = self.posted.take() {
            let free = self.can_post(s) && may(&f);
            let p = if free { joined(&f, &text, "").or((f.n > 0).then(|| Post::new(f, true, now))) } else { None };
            if p.is_some_and(|p| face.play_post(p, now)) {
                self.sink = false;
            } else if !text.is_empty() {
                words = Some(text);
            } else if f.n > 0 && now.saturating_sub(at) < 12_000 {
                self.posted = Some((f, text, at)); // (what was said about it is still up)
            }
        }
        // ---- a card has come ----
        let page = self.page == 0 && self.slide.is_none() && !np && !self.covered();
        let ready = cfg!(not(target_arch = "xtensa")) || self.cache.is_some();
        if let Some(m) = self.mail.as_mut().filter(|_| mailing) {
            if let Some(f) = m.film.take().filter(|f| page && may(f)) {
                let alone = || {
                    let told = if f.tells() { scroll_words(&m.m.text) } else { Some(Default::default()) };
                    let told = told.filter(|_| f.n > 0 && (f.tells() || ready))?;
                    let mut p = Post::new(f, false, now);
                    p.words(&font_safe(&m.m.text), m.m.head.rsplit('\u{b7}').next().unwrap_or("").trim(), told);
                    Some(p)
                };
                if let Some(p) = joined(&f, &m.m.text, &m.m.head).or_else(alone) {
                    let f = *p.film();
                    if face.play_post(p, now) {
                        (self.reel, self.reel_up, self.hurry) = (m.m.n, false, false);
                        (m.at, m.came, m.finger) = (now, !f.tells(), None);
                        self.picture = (0, 0, self.picture.2);
                        self.face_needs_clear |= !self.face_was;
                    }
                }
            }
        }
        // ---- how it's getting on ----
        let up = mailing && self.reel != 0 && self.mail.as_ref().is_some_and(|m| m.m.n == self.reel);
        let hurry = core::mem::take(&mut self.hurry);
        let talking = self.listening.is_some() || self.thinking_until != 0 || self.covered() || self.asking();
        match face.post() {
            Some(p) if p.only_sends() || p.sinking() => {
                if tapped {
                    p.hurry(now);
                }
                if mailing || talking || np || self.page != 0 {
                    face.stop_post();
                }
            }
            // (the card itself is drawn from this very moment, or the eyes would show for one)
            Some(p) if up && !np && p.over(now) => face.stop_post(),
            // (the page was turned: the card is there as usual, or it would never be done)
            Some(_) if up && !np && (self.page != 0 || self.slide.is_some()) => face.stop_post(),
            Some(p) if up && !np => {
                if hurry {
                    p.hurry(now);
                }
                self.reel_up = p.up();
            }
            // (it's told, or it has been answered)
            Some(p) if p.film().tells() && !p.sending() && !mailing && !talking && self.page == 0 => p.read(now),
            Some(_) => face.stop_post(),
            None => {}
        }
        if face.posting().is_none() && self.reel != 0 {
            self.reel = 0;
            self.invalidate(); // (the card is drawn the usual way from here on)
            self.face_needs_clear |= self.showing_face();
        }
        if core::mem::take(&mut self.sink) && self.showing_face() && !mailing && self.picture.1 == NSTRIPS && face.posting().is_none() {
            face.play_post(Post::sink(now), now);
        }
        words
    }
    /// The internet has gone, or it's back (after `posts`): the face's part in it, and leaving it. `may`: the Companion's manners.
    pub fn internet(&mut self, s: &Shared, face: &mut crate::face::Face, now: u64, may: impl Fn(bool, bool) -> bool) {
        let i = &s.internet;
        if s.internet_n != self.net_seen {
            self.net_seen = s.internet_n;
            self.net_due = Some(now);
        }
        let on_face = self.can_post(s) && face.posting().is_none();
        if let Some(n) = face.net() {
            let (age, round) = n.age(now);
            if !on_face || s.link != Link::Online || s.meeting.is_some() || s.focus.is_some() {
                face.stop_net(now); // (there's something else to show)
            } else if self.tapped || !i.up && !n.ending() && round && age >= i.stay as u64 * 1000 {
                n.leave(now);
            }
        }
        let Some(due) = self.net_due else { return };
        self.net_due = None;
        if let Some(n) = face.net().filter(|n| i.up && !n.leaving()) {
            return n.put_right();
        }
        if i.film == 0 || !may(i.windows, i.full) || s.meeting.is_some() || s.focus.is_some() {
            return;
        }
        if !(on_face && face.play_net(now, i.film, i.speed, i.up)) && now.saturating_sub(due) < 10_000 {
            self.net_due = Some(due); // (what's on it now may soon be over)
        }
    }
    /// "No Internet" shows under the face.
    pub fn net_label(&self, s: &Shared, face: &crate::face::Face) -> bool {
        !s.internet.up && s.link == Link::Online && self.showing_face() && !self.face_listening() && !self.face_thinking() && !face.showing_off() && !self.mail_pill(s) && self.peek_at.is_none()
    }
    pub fn draw_net_label(&self, t: &mut Strip) {
        text(t, &LABEL, "No Internet", 240, ASKED_MID, HorizontalAlignment::Center, DIM);
    }
    #[allow(dead_code)]
    pub fn render_net_over_face<C: Canvas>(&mut self, c: &mut C) {
        let mut buf = core::mem::take(&mut self.strip);
        for y0 in (ASKED_Y..H).step_by(ROWS) {
            buf.fill(0);
            self.draw_net_label(&mut Strip::new(&mut buf[..], y0));
            draw_edge(&mut buf[..], y0, self.edge);
            c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
        }
        self.strip = buf;
    }
    /// A coding job has something to say (after `letter`): its banner under the eyes, which look down at it now and then. With
    /// another page up it's said in words as well, which come back from here. A tap on it puts it away: its number.
    pub fn peek(&mut self, s: &Shared, face: &mut crate::face::Face, now: u64, touch: &mut Option<(u16, u16)>) -> (Option<String>, Option<u32>) {
        let p = s.peek.as_ref().filter(|p| p.n != self.peek_gone && s.link == Link::Online);
        let clear = self.showing_face() && !self.in_conversation() && !s.busy && !self.mail_pill(s) && !face.showing_off() && !face.partying() && !face.knocking() && s.meeting.is_none() && s.focus.is_none();
        let mut words = None;
        // (the finger that tapped it away does nothing else)
        if touch.is_some() && self.peek_lift != 0 && now.saturating_sub(self.peek_lift) < 110 {
            (self.peek_lift, *touch) = (now, None);
        }
        match p {
            None => self.peek_at = None,
            Some(p) if !clear => {
                if self.page != 0 && self.slide.is_none() && !self.covered() && s.meeting.is_none() && s.focus.is_none() && self.peek_said != p.n {
                    self.peek_said = p.n;
                    words = Some(alloc::format!("{}: {}", if p.done { "Job Done" } else { "Needs You" }, p.name));
                }
                self.peek_at = None;
            }
            Some(p) => {
                self.peek_said = p.n;
                let at = self.peek_at.filter(|a| a.0 == p.n).map_or(now, |a| a.1);
                self.peek_at = Some((p.n, at));
                let tapped = self.down.is_none() && touch.is_some_and(|t| t.1 as i32 >= PEEK_Y);
                if tapped || p.done && now.saturating_sub(at) >= PEEK_MS {
                    (self.peek_gone, self.peek_at) = (p.n, None);
                    if tapped {
                        (self.peek_lift, *touch) = (now.max(1), None);
                        face.peek = None;
                        return (None, Some(p.n));
                    }
                }
            }
        }
        face.peek = self.peek_at.map(|a| a.1);
        (words, None)
    }
    /// How far the banner has come up (1 to 100), if it's there.
    pub fn peeking(&self, s: &Shared, now: u64) -> Option<i32> {
        let (_, at) = self.peek_at?;
        let age = now.saturating_sub(at);
        let left = if s.peek.as_ref()?.done { PEEK_MS.saturating_sub(age) } else { u64::MAX };
        Some((age.min(left) * 100 / PEEK_IN_MS).clamp(1, 100) as i32)
    }
    pub fn draw_peek(&self, t: &mut Strip, s: &Shared, up: i32) {
        let Some(p) = &s.peek else { return };
        let (k, col) = (up as f32 / 100.0, if p.done { GREEN } else { AMBER });
        let mid = PEEK_Y + 14 + 53 + (100 - up) * 20 / 100;
        let r = |w: u32, h: u32| Rectangle::with_center(Point::new(240, mid), Size::new(w, h));
        let _ = RoundedRectangle::with_equal_corners(r(410, 106), Size::new(32, 32)).into_styled(PrimitiveStyle::with_fill(mix(BG, col, k))).draw(t);
        let _ = RoundedRectangle::with_equal_corners(r(404, 100), Size::new(29, 29)).into_styled(PrimitiveStyle::with_fill(mix(BG, Rgb565::new(3, 6, 4), k))).draw(t);
        text(t, &TITLE, if p.done { "Job Done" } else { "Needs You" }, 240, mid - 20, HorizontalAlignment::Center, mix(BG, col, k));
        text(t, &LABEL, &fit(&LABEL, &font_safe(&p.name), 360), 240, mid + 22, HorizontalAlignment::Center, mix(BG, FG, k * 0.85));
    }
    #[allow(dead_code)]
    pub fn render_peek_over_face<C: Canvas>(&mut self, c: &mut C, s: &Shared, up: i32) {
        let mut buf = core::mem::take(&mut self.strip);
        for si in 0..PEEK_STRIPS {
            let y0 = PEEK_Y + (si * ROWS) as i32;
            buf.fill(0);
            self.draw_peek(&mut Strip::new(&mut buf[..], y0), s, up);
            draw_edge(&mut buf[..], y0, self.edge);
            c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
        }
        self.strip = buf;
    }
    // ---- the task group's mark ----

    /// See to it, before `update`: when its name is up, and the eyes glancing at it. True: there's news to feel (the bot
    /// buzzes, the Companion's window shakes).
    pub fn mark(&mut self, s: &Shared, face: &mut crate::face::Face, now: u64, touch: Option<(u16, u16)>) -> bool {
        let down = core::mem::replace(&mut self.mark_down, touch.is_some());
        let Some(m) = s.mark.as_deref().filter(|_| s.link == Link::Online) else {
            face.glance = None;
            if s.mark.is_none() {
                self.mark_of.clear();
            }
            return false;
        };
        if self.mark_of != m.name {
            self.mark_of = m.name.clone();
            (self.mark_until, self.mark_next) = (now + MARK_MS, now + MARK_EVERY);
        }
        if now >= self.mark_next {
            (self.mark_until, self.mark_next) = (now + MARK_MS, now + MARK_EVERY);
        }
        if let Some(t) = touch.filter(|_| !down && self.showing_face()) {
            if m.st == MarkSt::Needs && (t.1 as i32) < MARK_ROWS && self.mark_pill(s, now) {
                self.mark_calm = m.n;
            }
            self.mark_until = now + MARK_MS;
        }
        let news = m.n != 0 && m.n != self.mark_seen;
        if news {
            self.mark_seen = m.n;
        }
        let needs = m.st == MarkSt::Needs && self.mark_calm != m.n;
        face.glance = if needs && m.glance { face.glance.filter(|_| !news).or(Some(now)) } else { None };
        news && !m.quiet
    }
    /// The pill is up. (Something else may still be in its place: whoever draws it knows.)
    pub fn mark_pill(&self, s: &Shared, now: u64) -> bool {
        s.mark.as_ref().is_some_and(|m| s.link == Link::Online && match m.words {
            MarkWords::Off => false,
            MarkWords::Always => true,
            MarkWords::NowAndThen => m.st != MarkSt::Nothing || now < self.mark_until,
        })
    }
    /// How bright the amber is now, 0 to 16: it breathes once in two seconds.
    fn mark_breath(&self, m: &Mark, now: u64) -> i32 {
        if m.st != MarkSt::Needs || !m.pulse || self.mark_calm == m.n {
            return 16;
        }
        let t = (now % 2000) as i32;
        5 + ((t - 1000).abs() * 11 + 500) / 1000
    }
    /// The border's colour now, if there is one.
    pub fn mark_edge(&self, s: &Shared, now: u64) -> Option<(u8, u8, u8)> {
        let m = s.mark.as_deref().filter(|m| m.border && s.link == Link::Online)?;
        let (r, g, b) = if m.st == MarkSt::Needs { (250, 189, 82) } else { ((m.rgb >> 16) as i32, (m.rgb >> 8 & 255) as i32, (m.rgb & 255) as i32) };
        let k = self.mark_breath(m, now);
        Some(((r * k / 16) as u8, (g * k / 16) as u8, (b * k / 16) as u8))
    }
    /// What the pill and the border look like now, to tell when they've changed.
    #[allow(dead_code)]
    pub fn mark_look(&self, s: &Shared, now: u64) -> (Option<(u8, u8, u8)>, Option<(alloc::sync::Arc<Mark>, i32)>) {
        (self.mark_edge(s, now), s.mark.clone().filter(|_| self.mark_pill(s, now)).map(|m| { let k = self.mark_breath(&m, now); (m, k) }))
    }
    pub fn draw_mark_pill(&self, t: &mut Strip, s: &Shared, now: u64) {
        let Some(m) = s.mark.as_deref() else { return };
        const MOST: i32 = 404;
        let more = m.st != MarkSt::Nothing && !m.now.is_empty();
        let name = fit(&LABEL, &font_safe(&m.name), if more { 190 } else { MOST - 72 });
        let nw = width(&LABEL, &name);
        let what = if more { fit(&LABEL, &font_safe(&m.now), MOST - 72 - 24 - nw) } else { String::new() };
        let all = 26 + nw + if more { 24 + width(&LABEL, &what) } else { 0 };
        let x = 240 - all / 2;
        let of = |c: u32| Rgb565::new((c >> 19) as u8 & 31, (c >> 10) as u8 & 63, (c >> 3) as u8 & 31);
        pill(t, MARK_MID, all + 44, 44, MARK_BG);
        let dot = match m.st {
            MarkSt::Nothing => of(m.rgb),
            MarkSt::Working => of(0x56_AAFF),
            MarkSt::Needs => mix(MARK_BG, of(0xFA_BD52), self.mark_breath(m, now) as f32 / 16.0),
            MarkSt::Done => of(0x57_D694),
        };
        let _ = Circle::with_center(Point::new(x + 7, MARK_MID), 14).into_styled(PrimitiveStyle::with_fill(dot)).draw(t);
        text(t, &LABEL, &name, x + 26, MARK_MID, HorizontalAlignment::Left, FG);
        if more {
            let _ = Circle::with_center(Point::new(x + 26 + nw + 12, MARK_MID), 5).into_styled(PrimitiveStyle::with_fill(FG)).draw(t);
            text(t, &LABEL, &what, x + 26 + nw + 24, MARK_MID, HorizontalAlignment::Left, FG);
        }
    }
    /// The rows it takes at the top and bottom of the face, with the status bar (`bar`) in the pill's place if that's up.
    #[allow(dead_code)]
    pub fn mark_rows(&self, s: &Shared, now: u64, bar: bool) -> Option<(i32, i32)> {
        let (edge, pill) = (self.mark_edge(s, now).is_some(), self.mark_pill(s, now) && !bar);
        (edge || pill).then_some((if pill { MARK_ROWS } else if bar { BAR_ROWS } else { EDGE_ROWS }, if edge { EDGE_ROWS } else { 0 }))
    }
    /// How often it has to be drawn: it breathes, or it doesn't.
    #[allow(dead_code)]
    pub fn mark_gap(&self, s: &Shared, now: u64) -> u64 {
        s.mark.as_deref().map_or(250, |m| if self.mark_breath(m, now) < 16 || self.mark_breath(m, now + 100) < 16 { 80 } else { 250 })
    }
    /// The face has drawn over the border in these strips: they're to be sent again.
    #[allow(dead_code)]
    pub fn mark_hit(&mut self, strips: u32) -> bool {
        (0..NSTRIPS).filter(|si| strips >> si & 1 == 1).for_each(|si| self.sign_shown[si] = 0);
        strips != 0
    }
    /// The border that's round everything while the face is up; what's drawn over the face from now on has it too.
    #[allow(dead_code)]
    pub fn set_edge(&mut self, col: Option<(u8, u8, u8)>) {
        self.edge = col.map(|(r, g, b)| Rgb565::new(r >> 3, g >> 2, b >> 3));
    }
    /// Draw it over the face and send what has changed. `low`: the row that something else has, down to the bottom; `busy`: that
    /// draws itself all the time, border and all.
    #[allow(dead_code)]
    pub fn render_mark_over_face<C: Canvas>(&mut self, c: &mut C, s: &Shared, now: u64, bar: bool, low: i32, busy: bool) {
        let Some((top, _)) = self.mark_rows(s, now, bar) else { return };
        let pill = self.mark_pill(s, now) && !bar;
        let mut buf = core::mem::take(&mut self.strip);
        let stride = W as usize * 2;
        for si in 0..NSTRIPS {
            let y0 = (si * ROWS) as i32;
            let (whole, theirs) = (y0 < top, y0 + ROWS as i32 > low);
            // (the sides only change with the colour)
            let same = !whole && self.sign_shown[si] != 0 && self.edge == self.edge_shown;
            if theirs && busy || !whole && self.edge.is_none() || same {
                continue;
            }
            buf.fill(0);
            if whole {
                let mut t = Strip::new(&mut buf[..], y0);
                if bar && y0 < BAR_ROWS {
                    self.draw_bar(&mut t, s, now, true);
                }
                if pill {
                    self.draw_mark_pill(&mut t, s, now);
                }
            }
            draw_edge(&mut buf[..], y0, self.edge);
            let mut h: u32 = 0x811C_9DC5;
            for ch in buf.chunks_exact(4) {
                h = (h.rotate_left(5) ^ u32::from_ne_bytes([ch[0], ch[1], ch[2], ch[3]])).wrapping_mul(0x9E37_79B1);
            }
            h |= 1;
            if self.sign_shown[si] == h {
                continue;
            }
            self.sign_shown[si] = h;
            let corner = y0 >= H - EDGE_ROWS;
            if whole || corner && !theirs {
                c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
                continue;
            }
            // (just the sides, and at the very bottom the line under what's there)
            let side = if corner { EDGE_CORNER } else { RING_SIDE };
            c.blit_part(0, y0 as u16, side, ROWS as u16, &buf, stride);
            c.blit_part(W as u16 - side, y0 as u16, side, ROWS as u16, &buf[stride - side as usize * 2..], stride);
            if y0 + ROWS as i32 == H {
                c.blit_part(0, H as u16 - 8, W as u16, 8, &buf[stride * (ROWS - 8)..], stride);
            }
        }
        self.edge_shown = self.edge;
        self.strip = buf;
    }

    /// The face is free for something that's sent.
    pub fn can_post(&self, s: &Shared) -> bool {
        self.showing_face() && !self.mailing() && !s.np.as_ref().is_some_and(|n| n.face) && !s.busy && !self.in_conversation()
    }
    /// The card that's coming in, drawn beforehand, a few strips each time: its picture and its number.
    #[allow(dead_code)]
    pub fn card_picture(&mut self, now: u64, face: &crate::face::Face) -> Option<(&[u8], u32)> {
        let p = face.posting().filter(|p| !p.only_sends())?;
        if let Some(m) = self.mail.as_ref().filter(|m| self.reel == m.m.n && !p.film().tells()) {
            let flash = m.m.kind == "alert" && now / 500 % 2 == 0;
            if self.picture.0 != m.m.n || self.picture.1 == NSTRIPS && (self.dirty || flash != self.flash) {
                (self.picture, self.flash, self.dirty) = ((m.m.n, 0, self.picture.2.wrapping_add(1)), flash, false);
            }
            let most = if p.lift > 0.0 { NSTRIPS } else { (self.picture.1 + 4).min(NSTRIPS) };
            let mut buf = core::mem::take(&mut self.strip);
            while let Some((_, next)) = self.cache.as_mut().filter(|_| self.picture.1 < most) {
                let at = self.picture.1 * buf.len();
                let y0 = (self.picture.1 * ROWS) as i32;
                buf.fill(0);
                draw_letter(&mut Strip::new(&mut buf[..], y0), m, now, |top, bot| bot > y0 && top < y0 + ROWS as i32);
                next[at..at + buf.len()].copy_from_slice(&buf);
                self.picture.1 += 1;
            }
            self.strip = buf;
        }
        self.cache.as_ref().filter(|_| self.picture.1 == NSTRIPS).map(|c| (&*c.1, self.picture.2))
    }
    /// The same all at once (the Companion keeps its own picture of it). False: nothing about it has changed.
    #[allow(dead_code)]
    pub fn card_whole(&mut self, t: Option<&mut Strip>, now: u64) -> bool {
        let Some(m) = self.mail.as_ref().filter(|m| self.reel == m.m.n) else { return false };
        let flash = m.m.kind == "alert" && now / 500 % 2 == 0;
        let new = self.picture.0 != m.m.n || self.dirty || flash != self.flash;
        if let Some(t) = t {
            draw_letter(t, m, now, |_, _| true);
            (self.picture, self.flash, self.dirty) = ((m.m.n, NSTRIPS, 0), flash, false);
        }
        new
    }
    /// A line of Intercom's shows under the face.
    pub fn mail_pill(&self, s: &Shared) -> bool {
        s.mail.n != 0 && !s.mail.pill.is_empty() && s.mail.n != self.mail_gone && s.link == Link::Online && self.showing_face() && !self.face_listening() && !self.face_thinking()
    }
    pub fn draw_mail_pill(&self, t: &mut Strip, s: &Shared) {
        let words = font_safe(&s.mail.pill);
        pill(t, ASKED_MID, width(&LABEL, &words) + 52, 52, if s.mail.good { GREEN } else { PURPLE });
        text(t, &LABEL, &words, 240, ASKED_MID, HorizontalAlignment::Center, if s.mail.good { BG } else { FG });
    }
    #[allow(dead_code)]
    pub fn render_mail_over_face<C: Canvas>(&mut self, c: &mut C, s: &Shared) {
        let mut buf = core::mem::take(&mut self.strip);
        for si in 0..ASKED_STRIPS {
            let y0 = ASKED_Y + (si * ROWS) as i32;
            buf.fill(0);
            self.draw_mail_pill(&mut Strip::new(&mut buf[..], y0), s);
            draw_edge(&mut buf[..], y0, self.edge);
            c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
        }
        self.strip = buf;
    }

    /// Show, put away and answer Claude Code's question. While it's up, touches are its own.
    fn ask(&mut self, now: u64, touch: &mut Option<(u16, u16)>, s: &Shared) -> Option<Act> {
        let p = s.permit.as_ref().filter(|p| s.link == Link::Online && now < p.until && p.id != self.asked_done && self.ota.is_none());
        let same = p.map(|p| p.id) == self.asked.as_ref().map(|a| a.id);
        // it waits for a finger to lift, so a swipe or a tap for something else isn't taken for an answer
        if !same && self.down.is_none() && touch.is_none() {
            self.asked = p.map(|p| {
                let lines = wrap(&p.text, CARD_X1 - CARD_X0);
                Asked { id: p.id, run: p.run, local: p.local, part: p.part, ai: p.ai.clone(), who: p.who.clone(), tool: p.tool.clone(), read: lines.len() <= ASK_LINES, lines, scroll: 0, at: now, finger: None }
            });
            if let Some(a) = &self.asked {
                self.slide = None;
                if a.local && self.thinking_until != 0 {
                    // the answer comes after this one
                    self.thinking_until = self.thinking_until.max(p.map_or(0, |p| p.until) + 60_000);
                }
            }
            self.dirty = true;
        }
        if !self.asking() {
            return None;
        }
        let a = self.asked.as_mut()?;
        let was = a.pressed();
        let mut done = None;
        if let Some((x, y)) = touch.take() {
            let here = (x as i32, y as i32);
            let from = a.finger.map_or(here, |f| f.0);
            a.finger = Some((from, here, now));
        } else if let Some((from, to, t)) = a.finger {
            // (the chip skips reports: lifted after 90 ms of silence)
            if now.saturating_sub(t) >= 90 {
                let dy = to.1 - from.1;
                if let Some(b) = was {
                    // gone from the PC in the meantime: nothing to answer
                    if same && now.saturating_sub(a.at) > ASK_GUARD_MS && (b != 1 || a.read && !a.part) {
                        done = Some(Act::Permit(a.id, ["deny", "allow", "pc"][b]));
                    }
                } else if dy.abs() > 40 {
                    let max = a.lines.len().saturating_sub(ASK_LINES);
                    let step = (dy.abs() / LINE_H).clamp(1, ASK_LINES as i32 - 1) as usize;
                    a.scroll = if dy < 0 { (a.scroll + step).min(max) } else { a.scroll.saturating_sub(step) };
                    a.read |= a.scroll == max;
                }
                a.finger = None;
                self.dirty = true;
            }
        }
        if was != a.pressed() {
            self.dirty = true;
        }
        if done.is_some() {
            self.asked_done = a.id;
            self.asked = None;
        }
        done
    }

    /// Keyboard Mode's own questions. While one is up, touches are its own.
    fn sheet(&mut self, now: u64, touch: &mut Option<(u16, u16)>) -> Option<Act> {
        let busy = self.covered() || self.asked.is_some() || self.listening.is_some() || self.thinking_until != 0;
        let sh = self.sheet.as_mut()?;
        if sh.page != self.page {
            self.sheet = None;
            self.dirty = true;
            return None;
        }
        if busy {
            sh.finger = None;
            return None;
        }
        let was = sh.pressed();
        let mut act = None;
        if let Some((x, y)) = touch.take() {
            let here = (x as i32, y as i32);
            sh.finger = Some((sh.finger.map_or(here, |f| f.0), here, now));
            self.dirty |= was != sh.pressed();
        } else if sh.finger.is_some_and(|f| now.saturating_sub(f.2) >= 90) {
            // (the chip skips reports: lifted after 90 ms of silence)
            sh.finger = None;
            if let Some(b) = was {
                act = (sh.change && b == 0).then_some(Act::Away(true));
                self.sheet = None;
            }
            self.dirty = true;
        }
        act
    }

    /// The page that's up came from another screen.
    pub fn visiting(&self) -> bool {
        self.visit.as_ref().is_some_and(|v| self.kind() == Some(v.kind) && self.page != 0)
    }
    /// There's somewhere to send a page, and holding it is how.
    fn sendable(&self, s: &Shared) -> bool {
        s.links.hold && !s.links.to.is_empty() && s.link == Link::Online
    }
    /// A swipe that ran off the side of the glass, with a screen there: which side, and the way the page slides.
    fn off_side(&self, dx: i32, dy: i32, s: &Shared) -> Option<(&'static str, i32)> {
        if dx.abs() < OFF_LONG || dx.abs() < dy.abs() * 2 || s.link != Link::Online {
            return None;
        }
        match self.cur.0 {
            x if dx > 0 && s.links.right && x >= W - OFF_EDGE => Some(("right", 1)),
            x if dx < 0 && s.links.left && x <= OFF_EDGE => Some(("left", -1)),
            _ => None,
        }
    }
    /// What would go: this page, the song that's in place of the face, or the conversation on a reply card.
    fn goes(&self, s: &Shared) -> Option<String> {
        if self.covered() {
            return self.card.as_ref().filter(|c| c.kind == MsgKind::Reply).map(|_| "chat".into());
        }
        match self.kind()? {
            PageKind::Face => s.np.as_ref().filter(|n| n.face).map(|_| PageKind::Music.id()),
            k => k.moves().then(|| k.id()),
        }
    }
    /// The page goes to another screen, and this one shows its next (or what was up before a page that had come here).
    fn send_off(&mut self, to: &str, dir: i32, now: u64, s: &Shared) -> Option<Act> {
        let page = self.goes(s)?;
        if page != "chat" {
            let n = self.page_count();
            let back = self.visit.as_ref().filter(|_| self.visiting()).map(|v| v.back);
            let next = back.and_then(|k| self.order.iter().position(|o| *o == k)).unwrap_or_else(|| {
                // (not Settings, and not a page that's only visiting)
                let skip = |i: &usize| self.order[*i] == PageKind::Settings || self.visit.as_ref().is_some_and(|v| v.kind == self.order[*i]);
                (1..n).map(|i| (self.page + i) % n).find(|i| !skip(i)).unwrap_or(0)
            });
            let from = self.leave();
            self.page = next;
            self.slide = Some((from, now, dir));
            self.slide_ready = false;
            self.came = None;
        } else {
            self.card = None;
            self.followup_at = None;
        }
        self.dirty = true;
        Some(Act::Move(page, to.into()))
    }
    /// Pages that come from other screens, and being asked for the one that's here.
    fn linked(&mut self, now: u64, s: &Shared) -> Option<Act> {
        if self.came.as_ref().is_some_and(|c| now > c.1) {
            self.came = None;
            self.dirty = true;
        }
        let free = self.listening.is_none() && self.wake_at.is_none() && !self.asking() && self.ota.is_none() && self.down.is_none() && self.slide.is_none();
        if s.guest_n != self.guest_seen && (free || self.bubbles) {
            let was = self.kind().unwrap_or(PageKind::Face);
            // (one page after another: back to what was up before the first)
            let back = self.visit.as_ref().filter(|v| v.kind == was).map_or(was, |v| v.back);
            self.guest_seen = s.guest_n;
            let g = &s.guest;
            let kind = PageKind::from_id(&g.page, s.pages.len()).filter(|k| g.on && k.moves());
            self.visit = kind.map(|kind| Visit { kind, back, seen: false, ctl: g.ctl });
            self.folder.clear();
            self.sync_order(s);
            // (on the PC it's shown in the conversation box first)
            if kind.is_some() && !self.bubbles {
                self.card = None;
                self.send_to = None;
                self.welcome(g.left, now);
                self.came = (!g.from.is_empty()).then(|| (g.from.clone(), now + FROM_MS));
            }
        }
        if s.give_n != self.give_seen && (free || self.bubbles) {
            self.give_seen = s.give_n;
            if !self.bubbles {
                // with nothing else to give, it's the conversation
                return self.send_off(&s.give, -1, now, s).or_else(|| {
                    // (a page that's about this bot alone can't go; the bridge says so)
                    Some(Act::Move(if self.page == 0 { "chat" } else { "own" }.into(), s.give.clone()))
                });
            }
        }
        // it has been turned away from, or something else was asked for
        if self.slide.is_none() && self.visit.as_ref().is_some_and(|v| v.seen) && !self.visiting() {
            self.visit = None;
            self.came = None;
            self.order_key.2 = self.order_key.2.wrapping_sub(1); // (work the pages out again)
            self.sync_order(s);
            return Some(Act::Left);
        }
        None
    }
    /// Show the page that has come here, sliding in from the side it came from.
    pub fn welcome(&mut self, left: bool, now: u64) {
        let Some(v) = &mut self.visit else { return };
        v.seen = true;
        let kind = v.kind;
        if let Some(i) = self.order.iter().position(|o| *o == kind).filter(|i| *i != self.page) {
            self.page = i;
            self.slide = Some((usize::MAX, now, if left { 1 } else { -1 }));
            self.slide_ready = false;
        }
        (self.used_at, self.np_touch_at) = (now, now);
        self.auto_from = None;
        self.dirty = true;
    }
    /// A page has come and hasn't been shown yet: the kind of page (the desktop version shows it in its conversation box).
    pub fn arrived(&self) -> Option<PageKind> {
        self.visit.as_ref().filter(|v| !v.seen).map(|v| v.kind)
    }
    /// The page that has come isn't wanted here (the desktop version, where it's shown in the conversation box).
    #[allow(dead_code)]
    pub fn unwelcome(&mut self, s: &Shared) {
        self.visit = None;
        self.order_key.2 = self.order_key.2.wrapping_sub(1);
        self.sync_order(s);
    }
    /// The page that has come, drawn whole wherever it's wanted (the desktop version).
    #[allow(dead_code)]
    pub fn draw_visit(&mut self, t: &mut Strip, s: &Shared, now: u64) -> bool {
        let Some(i) = self.visit.as_ref().and_then(|v| self.order.iter().position(|o| *o == v.kind)) else { return false };
        let (was, touched) = (core::mem::replace(&mut self.page, i), core::mem::replace(&mut self.np_touch_at, now));
        self.draw_page(t, s, now, i, |_, _| true);
        (self.page, self.np_touch_at) = (was, touched);
        true
    }
    /// The list of screens. While it's up, touches are its own.
    fn pick(&mut self, now: u64, touch: &mut Option<(u16, u16)>, s: &Shared) -> Option<Act> {
        let busy = self.covered() || self.asked.is_some() || self.listening.is_some() || self.thinking_until != 0;
        let (n, page) = (s.links.to.len(), self.page);
        let gone = !self.sendable(s);
        let p = self.send_to.as_mut()?;
        if busy || gone || p.page != page || now.saturating_sub(p.at) > SEND_MS {
            self.send_to = None;
            self.dirty = true;
            return None;
        }
        // (one of them may have been switched off)
        p.top = p.top.min(n.saturating_sub(1) / SEND_ROWS * SEND_ROWS);
        let was = p.pressed(n);
        if let Some((x, y)) = touch.take() {
            let here = (x as i32, y as i32);
            p.finger = Some((p.finger.map_or(here, |f| f.0), here, now));
            p.at = now;
            self.dirty |= was != p.pressed(n);
            return None;
        }
        // (the chip skips reports: lifted after 90 ms of silence)
        let (from, to, _) = p.finger.filter(|f| now.saturating_sub(f.2) >= 90)?;
        p.finger = None;
        self.dirty = true;
        if core::mem::take(&mut p.fresh) {
            return None;
        }
        if let Some(id) = was.and_then(|r| s.links.to.get(r)).map(|t| t.0.clone()) {
            self.send_to = None;
            return self.send_off(&id, -1, now, s);
        }
        let dy = to.1 - from.1;
        if dy.abs() > 40 && n > SEND_ROWS {
            if dy > 0 {
                p.top = p.top.saturating_sub(SEND_ROWS);
            } else if p.top + SEND_ROWS < n {
                p.top += SEND_ROWS;
            }
        } else if p.row(from, n).is_none() || (to.0 - from.0).abs() > 70 {
            self.send_to = None; // beside the list, or swiped away
        }
        None
    }

    /// Put away the reply or message on screen (the desktop version, when a new question is typed).
    #[allow(dead_code)]
    pub fn close_card(&mut self) {
        if self.card.take().is_some() {
            self.followup_at = None;
            self.dirty = true;
            self.face_needs_clear |= self.page == 0;
        }
    }

    /// Straight to the face, with nothing over it (the desktop version's conversation box).
    #[allow(dead_code)]
    pub fn home(&mut self) {
        if self.page != 0 || self.slide.is_some() {
            self.page = 0;
            self.slide = None;
            self.folder.clear();
            self.dirty = true;
        }
    }

    /// What kind of message is up (shown as a card, or in a speech bubble), if there is one.
    #[allow(dead_code)]
    pub fn card_kind(&self) -> Option<MsgKind> {
        self.card.as_ref().map(|c| c.kind)
    }

    pub fn listening(&self) -> bool {
        self.listening.is_some()
    }

    /// Listening, with the face on screen (the face draws the listening look).
    pub fn face_listening(&self) -> bool {
        self.on_face && self.listening.is_some()
    }

    /// The current question was started by "Hey Desk bot" (or is a follow-up), so it ends by itself.
    pub fn handsfree(&self) -> bool {
        self.handsfree
    }

    /// Listening for a follow-up question.
    pub fn following_up(&self) -> bool {
        self.followup && self.listening.is_some()
    }

    /// Listening, or waiting for an answer.
    pub fn in_conversation(&self) -> bool {
        self.listening.is_some() || self.thinking_until != 0 || self.wake_at.is_some()
    }

    /// Waiting for an answer.
    pub fn thinking(&self) -> bool {
        self.thinking_until != 0 && self.listening.is_none() && self.wake_at.is_none()
    }
    /// Waiting for an answer, with the face on screen.
    pub fn face_thinking(&self) -> bool {
        self.on_face && self.listening.is_none() && self.thinking_until != 0
    }

    /// Feed one frame of touch input and the latest bridge state. Returns what to send to the bridge.
    pub fn update(&mut self, now: u64, mut touch: Option<(u16, u16)>, s: &Shared) -> Option<Act> {
        self.sync_order(s);
        if self.ai_name != s.ai() {
            self.ai_name = String::from(s.ai());
        }
        if !s.wake_phrase.is_empty() && self.wake_label.get(1..self.wake_label.len().saturating_sub(1)) != Some(s.wake_phrase.as_str()) {
            self.wake_label = alloc::format!("\"{}\"", s.wake_phrase);
            self.dirty = true;
        }
        // open the start page once the bridge has said which it is, and pages the app asks to show
        if !self.started && (s.link == Link::Online || s.away == Away::On) {
            self.started = true;
            self.used_at = now;
            if let Some(i) = PageKind::from_id(&s.start, s.pages.len()).and_then(|k| self.order.iter().position(|o| *o == k)) {
                if i != 0 && self.listening.is_none() {
                    self.go_to(i, now);
                }
            }
        }
        // the app in front on the PC has a page of its own: show it, and go back afterwards (unless
        // someone has moved to another page in the meantime)
        if s.auto_n != self.auto_seen {
            self.auto_seen = s.auto_n;
            let to = PageKind::from_id(&s.auto, s.pages.len()).and_then(|k| self.order.iter().position(|o| *o == k));
            let busy = self.listening.is_some() || self.covered() || self.down.is_some();
            match to {
                Some(i) if !busy && i != self.page => {
                    let back = match self.auto_from {
                        Some((from, went)) if went == self.page => from,
                        _ => self.page,
                    };
                    self.auto_from = Some((back, i));
                    self.go_to(i, now);
                }
                Some(_) => {}
                None => {
                    if let Some((from, went)) = self.auto_from.take() {
                        if went == self.page && !busy && from < self.page_count() {
                            self.go_to(from, now);
                        }
                    }
                }
            }
        }
        if touch.is_some() || s.show_n != self.show_seen || s.turn_n != self.turn_seen {
            (self.used_at, self.turned_at) = (now, 0);
        }
        if s.show_n != self.show_seen {
            self.show_seen = s.show_n;
            if let Some(i) = PageKind::from_id(&s.show, s.pages.len()).and_then(|k| self.order.iter().position(|o| *o == k)) {
                if self.listening.is_none() {
                    self.go_to(i, now);
                }
            }
        }
        if s.turn_n != self.turn_seen {
            self.turn_seen = s.turn_n;
            if self.listening.is_none() && (self.down.is_none() || self.held) && self.page_count() > 1 {
                self.turn(s.turn, now);
            }
        }
        let was_face = self.showing_face();
        self.face_was = was_face;
        let mut act = self.linked(now, s);
        self.rest(now, s);
        act = act.or(self.ask(now, &mut touch, s));
        act = act.or(self.letter(now, &mut touch, s));
        act = act.or(self.sheet(now, &mut touch));
        act = act.or(self.pick(now, &mut touch, s));
        let before = (self.page, self.pressed, self.card.as_ref().map(|c| (c.scroll, c.shown_at)), self.listening.is_some(), self.thinking_until != 0);

        // a new reply, toast or error pops up as a card
        if s.msg_n != self.seen_msg {
            self.seen_msg = s.msg_n;
            let asked = self.thinking_until != 0;
            self.thinking_until = 0; // the answer (or an error) has arrived
            self.followup_at = None;
            if let Some((kind, text)) = &s.msg {
                let round = s.all.as_ref().filter(|r| r.shown == Some(s.msg_n) && *kind == MsgKind::Reply && !self.bubbles);
                self.card = Some(Card { kind: *kind, lines: if round.is_some() { vec![] } else { wrap(text, CARD_X1 - CARD_X0) }, scroll: 0, shown_at: now, all: None });
                if let Some(r) = round {
                    // (no listening for a follow-up after these: Carry On says who it's for)
                    self.all_page(r, 0);
                } else if asked && *kind == MsgKind::Reply {
                    // the answer to a spoken question: listen for a follow-up once it has been said
                    self.followup_at = Some(now);
                    self.saw_speaking = false;
                }
            }
        }
        // Ask All AIs: another answer is in
        if s.all_n != self.seen_all {
            self.seen_all = s.all_n;
            self.dirty = true;
            if self.thinking_until != 0 {
                self.thinking_until = now + 120_000; // they're at work, so it's worth waiting for
            }
            let up = self.card.as_ref().and_then(|c| c.all.as_ref().map(|a| (a.id, a.at, a.of)));
            if let (Some((id, at, of)), Some(r)) = (up, &s.all) {
                if r.id == id {
                    let was = self.card.as_ref().map_or(0, |c| c.scroll);
                    // (the agreed answer's two pages go in at the front)
                    let more = (r.each.len() + if r.agreed.is_some() { 2 } else { 0 }).saturating_sub(of);
                    self.all_page(r, if at == 0 { 0 } else { at + more });
                    if let Some(c) = self.card.as_mut().filter(|_| more == 0) {
                        c.scroll = was;
                    }
                }
            }
        }
        // more of an answer that's still being written
        if s.more_n != self.seen_more {
            self.seen_more = s.more_n;
            if let (Some(c), Some((MsgKind::Reply, text))) = (self.card.as_mut().filter(|c| c.kind == MsgKind::Reply && c.all.is_none()), &s.msg) {
                c.lines = wrap(text, CARD_X1 - CARD_X0);
                self.dirty = true;
            }
        }
        if s.nothing_n != self.seen_nothing {
            // the bridge heard nothing worth asking: stop thinking
            self.seen_nothing = s.nothing_n;
            self.thinking_until = 0;
        }
        // ---- follow-up: once the answer has been spoken, listen for a few seconds ----
        if let Some(t) = self.followup_at {
            self.saw_speaking |= self.speaking;
            let card_up = matches!(&self.card, Some(c) if c.kind == MsgKind::Reply);
            if !card_up || self.down.is_some() || self.listening.is_some() || self.thinking_until != 0 {
                self.followup_at = None; // you moved on
            } else if !self.speaking && !s.busy && (self.saw_speaking || now.saturating_sub(t) > 3000) {
                self.followup_at = None;
                self.listening = Some(now);
                self.handsfree = true;
                self.followup = true;
                if self.bubbles {
                    self.on_face = self.page == 0; // the face is what's showing
                }
                act = Some(Act::Voice(true));
            }
        }
        if let Some(c) = &self.card {
            let life = match c.kind {
                MsgKind::Toast => 2500,
                MsgKind::Note => 10_000,
                MsgKind::Message => 60_000,
                // (each step's card gives way to the next)
                MsgKind::Step(..) => 8000,
                // (the bridge takes it for two minutes)
                MsgKind::Code if matches!(s.msg, Some((MsgKind::Code, _))) => 120_000,
                MsgKind::Code => 0,
                MsgKind::Error => 8000,
                MsgKind::Reply => u64::MAX,
            };
            if now.saturating_sub(c.shown_at) > life {
                self.card = None;
            }
        }

        // ---- "Hey Desk bot" ----
        if s.wake_n != self.seen_wake {
            self.seen_wake = s.wake_n;
            // (not while a voice note is being recorded: what's said would go into that)
            if self.listening.is_none() && self.thinking_until == 0 && !self.noting() {
                self.on_face = self.page == 0 && !self.covered() || matches!(&self.card, Some(c) if c.kind == MsgKind::Reply) && self.page == 0;
                self.card = None;
                if s.wake_listen {
                    // a short pause after "Hey Desk bot" before the listening sound, so it doesn't
                    // jump in while you finish saying it
                    self.wake_at = Some(if s.wake_now { now } else { now + WAKE_PAUSE_MS });
                } else {
                    self.thinking_until = now + 60_000;
                    act = Some(Act::Heard);
                }
            }
        }
        if self.wake_at.is_some_and(|t| now >= t) {
            self.wake_at = None;
            if self.listening.is_none() && self.thinking_until == 0 {
                self.listening = Some(now);
                self.handsfree = true;
                act = Some(Act::Voice(true));
            }
        }
        if s.stop_n != self.seen_stop {
            // it was listening for the desktop version, which has what it needs
            self.seen_stop = s.stop_n;
            self.wake_at = None;
            if self.handsfree && self.listening.take().is_some() {
                self.handsfree = false;
                self.followup = false;
                act = Some(Act::VoiceCancel);
            }
        }
        if self.handsfree && self.listening.is_some() && core::mem::take(&mut self.speech_ended) {
            self.listening = None;
            self.handsfree = false;
            if self.followup && !self.spoke {
                // no follow-up: stop listening quietly, the answer stays on screen
                act = Some(Act::VoiceCancel);
            } else {
                // you stopped talking: send the question
                if self.followup {
                    self.on_face = self.page == 0;
                    self.card = None;
                }
                self.thinking_until = now + 60_000;
                act = Some(Act::Voice(false));
            }
            self.followup = false;
        }

        // ---- touch: the chip skips reports, so a finger only counts as lifted after 90 ms of silence ----
        match touch {
            Some((x, y)) => {
                let (x, y) = (x as i32, y as i32);
                self.gone_at = None;
                if self.down.is_none() {
                    if self.followup && self.listening.is_some() {
                        // touching the screen ends the follow-up window; the touch then works as usual
                        self.listening = None;
                        self.handsfree = false;
                        self.followup = false;
                        act = Some(Act::VoiceCancel);
                    }
                    self.down = Some((x, y, now));
                    self.pressed = if !self.covered() { self.button_at(s, x, y) } else { None };
                    // on a now-playing screen a touch brings the buttons back; it only presses one if
                    // they were already showing
                    self.np_pressed = None;
                    if self.np_screen(s) {
                        if self.np_buttons_shown(now) {
                            self.np_pressed = Self::np_button_at(x, y);
                        }
                        self.np_touch_at = now;
                        self.dirty = true;
                    }
                }
                self.cur = (x, y);
                // hold still on the face to talk to Claude
                if let Some((x0, y0, t0)) = self.down {
                    let still = (x - x0).abs() < 24 && (y - y0).abs() < 24;
                    // on the face, or on a reply card to ask a follow-up (Claude keeps the conversation)
                    let on_reply = self.covered() && matches!(&self.card, Some(c) if c.kind == MsgKind::Reply);
                    // on any other page a hold does what was chosen in the app
                    let page = if self.page != 0 && !self.covered() { s.hold } else { Hold::Nothing };
                    let long = self.listening.is_none() && !self.held && self.thinking_until == 0 && s.link == Link::Online && still && now.saturating_sub(t0) >= HOLD_TO_TALK_MS;
                    if long && self.sendable(s) && self.kind().is_some_and(PageKind::moves) && !self.covered() {
                        (self.pressed, self.np_pressed) = (None, None);
                        self.send_to = Some(SendTo { top: 0, page: self.page, at: now, fresh: true, finger: Some(((x, y), (x, y), now)) });
                        self.down = None;
                        self.dirty = true;
                    } else if long && page == Hold::Tell {
                        self.held = true;
                        (self.pressed, self.np_pressed) = (None, None);
                        self.dirty = true;
                        act = Some(Act::Held);
                    } else if long && ((self.page == 0 && !self.covered() && self.np_pressed.is_none()) || on_reply || page == Hold::Talk) {
                        (self.pressed, self.np_pressed) = (None, None);
                        self.on_face = !self.covered() && self.page == 0;
                        self.listening = Some(now);
                        self.card = None;
                        act = Some(Act::Voice(true));
                    }
                }
                if let Some(t) = self.listening {
                    if now.saturating_sub(t) > MAX_TALK_MS {
                        self.listening = None;
                        self.handsfree = false;
                        self.thinking_until = now + 60_000;
                        act = Some(Act::Voice(false));
                        self.down = None;
                    }
                }
                if let (Some((x0, y0, _)), Some(_)) = (self.down, self.pressed) {
                    if (x - x0).abs() > 24 || (y - y0).abs() > 24 {
                        self.pressed = None; // turned into a swipe
                    }
                }
                if let (Some((x0, y0, _)), Some(_)) = (self.down, self.np_pressed) {
                    if (x - x0).abs() > 24 || (y - y0).abs() > 24 {
                        self.np_pressed = None;
                        self.dirty = true;
                    }
                }
            }
            None => {
                if let Some((x0, y0, t0)) = self.down {
                    let gone = *self.gone_at.get_or_insert(now);
                    if now - gone >= 90 && self.listening.take().is_some() {
                        self.handsfree = false;
                        // finger lifted while listening: send the question
                        self.down = None;
                        self.pressed = None;
                        self.thinking_until = now + 60_000;
                        act = Some(Act::Voice(false));
                    } else if now - gone >= 90 && core::mem::take(&mut self.held) {
                        self.down = None;
                    } else if now - gone >= 90 {
                        self.down = None;
                        let (dx, dy) = (self.cur.0 - x0, self.cur.1 - y0);
                        let all = self.card.as_ref().filter(|_| self.covered()).and_then(|c| c.all.as_ref()).map(|a| a.at);
                        if let Some((at, r)) = all.zip(s.all.as_ref()).filter(|_| dx.abs() > 70 && dx.abs() > dy.abs()) {
                            // the next AI's answer, or the one before
                            let to = if dx < 0 { at + 1 } else { at.saturating_sub(1) };
                            self.all_page(r, to);
                        } else if let Some(m) = self.off_side(dx, dy, s).and_then(|(to, dir)| self.send_off(to, dir, now, s)) {
                            act = Some(m);
                        } else if dx.abs() > 70 && dx.abs() > dy.abs() {
                            // swipe left = next page
                            self.turn(if dx < 0 { 1 } else { -1 }, now);
                        } else if self.covered() && dy.abs() > 40 {
                            let c = self.card.as_mut().unwrap();
                            let max = c.lines.len().saturating_sub(c.rows());
                            let step = (dy.abs() / LINE_H).max(1) as usize;
                            c.scroll = if dy < 0 { (c.scroll + step).min(max) } else { c.scroll.saturating_sub(step) };
                        } else if self.kind() == Some(PageKind::Groups) && dy.abs() > 40 {
                            // the next few groups, or those before
                            let n = self.group_screens(s);
                            self.group_at = if dy < 0 { (self.group_at + 1).min(n - 1) } else { self.group_at.min(n - 1).saturating_sub(1) };
                            self.dirty = true;
                        } else if dx.abs() < 30 && dy.abs() < 30 && t0 + 700 > gone {
                            // a tap
                            let stops = self.stop_pill();
                            let on = self.card.as_ref().filter(|_| self.covered()).and_then(|c| Some((c.button(x0, y0)?, c.all.as_ref()?)));
                            if let Some((k, a)) = on {
                                act = Some(Act::All(a.id, a.what.clone(), k == 1));
                                if k == 1 {
                                    self.card = None; // it listens next
                                }
                            } else if self.covered() {
                                self.card = None;
                            } else if stops {
                                // (not the touch that asked the question)
                                if t0 >= self.thought_at + STOP_AFTER_MS {
                                    self.thinking_until = 0;
                                    act = Some(Act::Stop);
                                }
                            } else if self.kind() == Some(PageKind::Settings) {
                                let in_pill = |y: i32, h: i32| (x0 - 240).abs() <= AWAY_W / 2 && (y0 - y).abs() <= h / 2;
                                act = match settings_tap(x0, y0) {
                                    _ if s.away == Away::On && in_pill(SET_Y[2], 72) => Some(Act::Away(false)),
                                    Some(SetAct::WakeWord) if s.away == Away::On => None,
                                    change => change.map(Act::Setting),
                                };
                                if s.away == Away::Allowed && in_pill(AWAY_Y, 48) {
                                    let lines = ["Wi-Fi turns off and the bot restarts.", "Only media and shortcut", "buttons will work.", "Full Mode is in Settings."].map(String::from).to_vec();
                                    self.sheet = Some(Sheet { change: true, lines, page: self.page, finger: None });
                                }
                                self.dirty = true;
                            } else if self.kind() == Some(PageKind::Groups) {
                                if t0 >= self.group_from {
                                    act = self.tap_group(s, x0, y0);
                                }
                                if act.is_some() {
                                    self.group_from = now + 700;
                                }
                            } else if let Some(b) = self.pressed {
                                act = self.tap_button(s, b, now);
                            } else if let Some(b) = self.np_pressed {
                                if s.link == Link::Online {
                                    act = Some(Act::Media(["prev", "playpause", "next"][b]));
                                }
                            }
                        }
                        self.pressed = None;
                        if self.np_pressed.take().is_some() {
                            self.dirty = true;
                        }
                    }
                }
            }
        }
        if self.page >= self.page_count() {
            self.page = 0;
        }
        if self.kind() != Some(PageKind::Groups) {
            self.group_at = 0;
        }
        let on = s.tasks().on.as_ref().map_or("", |g| &g.id);
        if self.group_was != on {
            (self.group_was, self.group_from) = (on.into(), now + 700);
        }
        let mine = s.tasks().on.as_ref().filter(|g| g.mine).map(|g| g.name.as_str());
        if self.in_group.as_deref() != mine {
            self.in_group = mine.map(String::from);
        }
        // a now-playing screen that has just come up shows its buttons for a while
        let np = self.np_screen(s);
        if np && !self.np_was {
            self.np_touch_at = now;
            self.dirty = true;
        }
        self.np_was = np;
        if !self.folder.is_empty() && self.kind() != Some(PageKind::Buttons(self.folder_page)) {
            self.folder.clear();
        }
        if let Some((_, t0, _)) = self.slide {
            if now.saturating_sub(t0) >= SLIDE_MS || self.listening.is_some() || self.covered() {
                self.slide = None;
                self.dirty = true;
            }
        }
        if self.thinking_until != 0 && (now > self.thinking_until || s.link != Link::Online) {
            self.thinking_until = 0; // gave up waiting
        }
        self.thought_at = if self.thinking_until == 0 { 0 } else if self.thought_at == 0 { now } else { self.thought_at };
        if self.listening.is_some() && s.link != Link::Online {
            self.listening = None;
            self.handsfree = false;
            act = Some(Act::Voice(false));
        }

        // subscribe to stats only while they are on screen
        let on_stats = (self.kind() == Some(PageKind::Stats) && !self.covered() && !self.asking()) || self.arrived() == Some(PageKind::Stats);
        if act.is_none() && on_stats != self.want_stats_last() {
            act = Some(Act::Stats(on_stats));
            self.set_want_stats_last(on_stats);
        }

        if before != (self.page, self.pressed, self.card.as_ref().map(|c| (c.scroll, c.shown_at)), self.listening.is_some(), self.thinking_until != 0) {
            self.dirty = true;
        }
        if was_face && !self.showing_face() {
            self.shown = [0; NSTRIPS]; // the face was on screen: redraw everything
        }
        if !was_face && self.showing_face() {
            self.face_needs_clear = true;
        }
        if self.showing_face() {
            self.shown_valid = false; // the face draws straight to the screen, not through the cache
        }
        act
    }

    /// Something on screen should change: a page, card or pressed button, new bridge data, or the
    /// busy animation. Drawing a page costs several ms, so it is only redrawn when this says so.
    pub fn needs_draw(&mut self, s: &Shared, now: u64) -> bool {
        let blinking = self.kind() == Some(PageKind::Code) && s.cc_top() == Some(CcState::Waiting);
        let tick = if self.mailing() && (self.alerting() || self.noting()) {
            110
        } else if self.listening.is_some() || self.slide.is_some() {
            if self.slide.is_some() {
                0
            } else {
                80
            }
        } else if s.busy || self.thinking_until != 0 {
            220
        } else if blinking {
            250
        } else {
            1000
        };
        let due = self.dirty || s.ver != self.seen_ver || now.saturating_sub(self.drawn_at) >= tick;
        self.dirty = false;
        due
    }

    fn want_stats_last(&self) -> bool {
        self.shown_stats
    }
    fn set_want_stats_last(&mut self, v: bool) {
        self.shown_stats = v;
    }

    /// The buttons on page `pi` as shown: the page's own, or the open folder's (with Back first).
    /// Returns the title, the buttons, and whether a folder is open.
    fn shown_buttons<'a>(&self, s: &'a Shared, pi: usize) -> Option<(&'a str, &'a [Button], bool)> {
        let page = s.buttons(pi)?;
        let (mut title, mut list) = (page.title.as_str(), page.buttons.as_slice());
        let mut inside = false;
        if self.folder_page == pi {
            for &k in &self.folder {
                let b = list.get(k)?;
                title = b.label.as_str();
                list = b.folder.as_slice();
                inside = true;
            }
        }
        Some((title, list, inside))
    }

    fn button_at(&self, s: &Shared, x: i32, y: i32) -> Option<usize> {
        let Some(PageKind::Buttons(pi)) = self.kind() else { return None };
        let (_, list, inside) = self.shown_buttons(s, pi)?;
        let n = if inside { 1 + list.len().min(5) } else { list.len().min(6) };
        for i in 0..n {
            let (cx, cy) = (BTN_X[i % 2], BTN_Y[i / 2]);
            if (x - cx).abs() <= BTN_W / 2 + 4 && (y - cy).abs() <= BTN_H / 2 + 4 {
                return Some(i);
            }
        }
        None
    }

    fn tap_button(&mut self, s: &Shared, i: usize, now: u64) -> Option<Act> {
        let Some(PageKind::Buttons(pi)) = self.kind() else { return None };
        let (_, list, inside) = self.shown_buttons(s, pi)?;
        // Back, out of a folder
        if inside && i == 0 {
            self.folder.pop();
            self.dirty = true;
            return None;
        }
        let k = if inside { i - 1 } else { i };
        let b = list.get(k)?;
        if s.away == Away::On && !b.works_away() {
            let mut lines = wrap_with(&SMALL, &alloc::format!("{} works only with the DeskBudai app.", font_safe(&b.label)), 330);
            lines.truncate(3);
            lines.extend([String::new(), String::from("Go back to Full Mode to use it.")]);
            self.sheet = Some(Sheet { change: false, lines, page: self.page, finger: None });
            self.dirty = true;
            return None;
        }
        // a folder opens on the bot, even with the PC away
        if b.is_folder {
            if self.folder_page != pi {
                self.folder.clear();
                self.folder_page = pi;
            }
            self.folder.push(k);
            self.dirty = true;
            return None;
        }
        let armed = matches!(&s.confirm, Some((id, until)) if *id == b.id && *until > now);
        if s.away == Away::On {
            return if b.confirm && !armed { Some(Act::Arm(b.id.clone())) } else { Stroke::parse(&b.keys).map(Act::Keys) };
        }
        if s.link != Link::Online {
            return None;
        }
        Some(Act::Press { id: b.id.clone(), confirm: armed })
    }

    // ------------------------------------------------------------------ drawing ---

    /// Draw the current page (or the card) and send the rows that changed.
    #[inline(never)]
    pub fn render<C: Canvas>(&mut self, c: &mut C, s: &Shared, now: u64) -> u32 {
        self.seen_ver = s.ver;
        self.drawn_at = now;
        let mut buf = core::mem::take(&mut self.strip);
        let sent = if self.slide.is_some() && self.cache.is_some() {
            self.render_slide(c, s, now, &mut buf)
        } else {
            self.render_page(c, s, now, &mut buf)
        };
        self.strip = buf;
        sent
    }

    #[inline(never)]
    fn render_page<C: Canvas>(&mut self, c: &mut C, s: &Shared, now: u64, buf: &mut [u8]) -> u32 {
        let mut sent = 0;
        for si in 0..NSTRIPS {
            let y0 = (si * ROWS) as i32;
            buf.fill(0);
            {
                let mut t = Strip::new(&mut buf[..], y0);
                self.draw(&mut t, s, now, y0, y0 + ROWS as i32);
            }
            sent += self.send_strip(c, si, buf);
        }
        sent
    }

    /// One frame of a page slide, made from the two cached images.
    #[inline(never)]
    fn render_slide<C: Canvas>(&mut self, c: &mut C, s: &Shared, now: u64, buf: &mut [u8]) -> u32 {
        let Some((_, t0, dir)) = self.slide else { return 0 };
        if !self.slide_ready {
            (self.picture.0, self.picture.1) = (0, 0); // (that's what the second image is for now)
            // Draw both pages once: the one we are leaving into the first image, the one we are going
            // to into the second. (Copying every frame into PSRAM instead cost ~15 ms a frame, which
            // starved the microphone stream.) Leaving the face or a card slides out a blank screen.
            let slide = self.slide.take();
            let to = self.page;
            let from = slide.map(|(f, _, _)| f).unwrap_or(usize::MAX);
            self.shown_valid = from != 0 && from < self.page_count();
            for (which, page) in [(0, from), (1, to)] {
                if which == 0 && !self.shown_valid {
                    continue;
                }
                self.page = page;
                for si in 0..NSTRIPS {
                    let y0 = (si * ROWS) as i32;
                    buf.fill(0);
                    {
                        let mut t = Strip::new(&mut buf[..], y0);
                        self.draw(&mut t, s, now, y0, y0 + ROWS as i32);
                    }
                    if let Some((shown, next)) = self.cache.as_mut() {
                        let img = if which == 0 { shown } else { next };
                        let at = si * buf.len();
                        img[at..at + buf.len()].copy_from_slice(buf);
                    }
                }
            }
            self.page = to;
            self.slide = slide;
            self.slide_ready = true;
        }
        let k = (now.saturating_sub(t0) as f32 / SLIDE_MS as f32).min(1.0);
        let e = 1.0 - (1.0 - k) * (1.0 - k) * (1.0 - k);
        let off = (e * W as f32) as i32 * dir;
        let row = (W * 2) as usize;
        let mut sent = 0;
        for si in 0..NSTRIPS {
            buf.fill(0);
            if let Some((shown, next)) = self.cache.as_ref() {
                for r in 0..ROWS {
                    let line = (si * ROWS + r) * row;
                    let dst = &mut buf[r * row..(r + 1) * row];
                    // the old screen moves by `off`, the new page follows one screen width behind
                    for (img, shift, ok) in [(&**shown, off, self.shown_valid), (&**next, off - dir * W, true)] {
                        let x0 = shift.max(0);
                        let x1 = (W + shift).min(W);
                        if ok && x1 > x0 {
                            let (a, b) = (((x0 - shift) * 2) as usize, ((x1 - shift) * 2) as usize);
                            dst[(x0 * 2) as usize..(x1 * 2) as usize].copy_from_slice(&img[line + a..line + b]);
                        }
                    }
                }
            }
            sent += self.send_strip(c, si, buf);
        }
        sent
    }

    /// Send a strip if it differs from what the screen shows.
    fn send_strip<C: Canvas>(&mut self, c: &mut C, si: usize, buf: &[u8]) -> u32 {
        let y0 = (si * ROWS) as i32;
        {
            let mut h: u32 = 0x811C_9DC5;
            for ch in buf.chunks_exact(4) {
                h = (h.rotate_left(5) ^ u32::from_ne_bytes([ch[0], ch[1], ch[2], ch[3]])).wrapping_mul(0x9E37_79B1);
            }
            h |= 1; // never 0, which means "unknown"
            if self.shown[si] != h {
                self.shown[si] = h;
                c.blit(0, y0 as u16, W as u16, ROWS as u16, buf);
                return 1;
            }
        }
        0
    }

    fn draw(&self, t: &mut Strip, s: &Shared, now: u64, y0: i32, y1: i32) {
        let vis = move |top: i32, bot: i32| bot > y0 && top < y1;
        if self.ota.is_some() {
            return; // a wireless update: the face has the screen (Face::coming)
        }
        if let Some(a) = self.asked.as_ref().filter(|_| self.asking()) {
            self.draw_ask(t, a, vis);
            return;
        }
        if let Some(m) = self.mail.as_ref().filter(|_| self.mailing()) {
            draw_letter(t, m, now, vis);
            return;
        }
        if let Some(card) = self.card.as_ref().filter(|_| !self.bubbles) {
            self.draw_card(t, card, vis);
            return;
        }
        if self.listening.is_some() {
            // a ring that swells with your voice
            let r = 70 + self.mic_level as i32 * 70 / 1000;
            if vis(240 - r - 4, 240 + r + 4) {
                let _ = Circle::with_center(Point::new(240, 220), (r * 2 + 8) as u32).into_styled(PrimitiveStyle::with_fill(FAINT)).draw(t);
                let _ = Circle::with_center(Point::new(240, 220), (r * 2) as u32).into_styled(PrimitiveStyle::with_fill(ACCENT)).draw(t);
                let _ = Circle::with_center(Point::new(240, 220), 100).into_styled(PrimitiveStyle::with_fill(FG)).draw(t);
            }
            if vis(360, 420) {
                text(t, &LABEL, "Listening", 240, 372, HorizontalAlignment::Center, FG);
                let mut ask = String::from("let go to ask ");
                ask.push_str(s.ai());
                text(t, &SMALL, &ask, 240, 404, HorizontalAlignment::Center, DIM);
            }
            return;
        }
        if self.thinking_until != 0 {
            if vis(200, 300) {
                let ph = (now / 220 % 3) as i32;
                for k in 0..3 {
                    let col = if k == ph { FG } else { FAINT };
                    let _ = Circle::with_center(Point::new(204 + k * 36, 220), 22).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
                }
                text(t, &BODY, "Thinking", 240, 280, HorizontalAlignment::Center, DIM);
            }
            if let Some(r) = s.all.as_ref().filter(|r| r.shown.is_none() && vis(330, 370)) {
                draw_asked(t, r, 350);
            }
            if self.stop_pill() && vis(STOP_MID - 26, STOP_MID + 26) {
                draw_stop(t);
            }
            return;
        }
        if let Some(sh) = &self.sheet {
            self.draw_sheet(t, sh, vis);
            return;
        }
        if let Some(p) = &self.send_to {
            draw_send_to(t, p, s, vis);
            return;
        }
        let n = self.page_count();
        // page dots along the bottom
        if vis(440, 456) {
            let x0 = 240 - (n as i32 - 1) * 11;
            for i in 0..n {
                let col = if i == self.page { FG } else { FAINT };
                let _ = Circle::with_center(Point::new(x0 + i as i32 * 22, 448), 10).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
            }
        }
        // status bar at the top: link, battery, Claude plan usage
        if vis(BAR_Y - 12, BAR_Y + 26) {
            self.draw_bar(t, s, now, false);
        }
        match self.slide {
            Some((from, t0, dir)) => {
                // ease out: fast at first, settling gently
                let k = (now.saturating_sub(t0) as f32 / SLIDE_MS as f32).min(1.0);
                let e = 1.0 - (1.0 - k) * (1.0 - k) * (1.0 - k);
                let off = (e * W as f32) as i32 * dir;
                t.dx = off;
                self.draw_page(t, s, now, from, vis);
                t.dx = off - dir * W;
                self.draw_page(t, s, now, self.page, vis);
                t.dx = 0;
            }
            None => self.draw_page(t, s, now, self.page, vis),
        }
        if self.slide.is_none() && vis(CAME_Y - 24, CAME_Y + 24) {
            if let Some((from, _)) = &self.came {
                let line = alloc::format!("From {from}");
                pill(t, CAME_Y, width(&LABEL, &line) + 48, 46, PURPLE);
                text(t, &LABEL, &line, 240, CAME_Y, HorizontalAlignment::Center, FG);
            }
        }
    }

    fn draw_page(&self, t: &mut Strip, s: &Shared, now: u64, page: usize, vis: impl Fn(i32, i32) -> bool + Copy) {
        match self.kind_of(page) {
            Some(PageKind::Stats) => self.draw_stats(t, s, now, vis),
            Some(PageKind::Usage) => self.draw_usage(t, s, now, vis),
            Some(PageKind::Music) => self.draw_np(t, s, now, vis),
            Some(PageKind::System) => self.draw_system(t, s, now, vis),
            Some(PageKind::Code) => self.draw_code(t, s, now, vis),
            Some(PageKind::Buttons(i)) => self.draw_buttons(t, s, now, i, vis),
            Some(PageKind::Board(2)) => self.draw_weather(t, s, vis),
            Some(PageKind::Board(i)) => self.draw_board(t, s, i as usize, vis),
            Some(PageKind::Groups) => self.draw_groups(t, s, vis),
            Some(PageKind::Settings) => self.draw_settings(t, s, vis),
            // the face page shows Spotify's song in its place, when the app asks for that
            Some(PageKind::Face) if s.np.is_some() => self.draw_np(t, s, now, vis),
            _ => {} // the face (or a closed card): empty while sliding
        }
    }

    fn offline_text(&self, t: &mut Strip, s: &Shared, y: i32, vis: impl Fn(i32, i32) -> bool) -> bool {
        let (a, b): (&str, String) = match s.link {
            _ if s.away == Away::On => return false,
            Link::Online => return false,
            _ if !s.net_set_up => ("Not set up yet", String::from("Plug in by USB and open the DeskBudai app")),
            Link::NoWifi => ("Connecting to Wi-Fi", String::from("(check the Wi-Fi in the DeskBudai app if this stays)")),
            Link::NoBridge => {
                let mut b = String::new();
                let (cfg, _) = crate::net::net_cfg();
                let [i0, i1, i2, i3] = cfg.ip;
                let _ = write!(b, "{}.{}.{}.{}:{}", i0, i1, i2, i3, cfg.port);
                ("Looking for the PC bridge", b)
            }
        };
        if vis(y - 30, y + 60) {
            text(t, &BODY, a, 240, y, HorizontalAlignment::Center, DIM);
            text(t, &SMALL, &b, 240, y + 36, HorizontalAlignment::Center, FAINT);
        }
        true
    }

    fn draw_stats(&self, t: &mut Strip, s: &Shared, now: u64, vis: impl Fn(i32, i32) -> bool + Copy) {
        if vis(64, 104) {
            text(t, &TITLE, "PC", 240, 84, HorizontalAlignment::Center, FG);
        }
        if self.offline_text(t, s, 230, vis) {
            return;
        }
        let st = &s.stats;
        if s.stats_at.is_none() {
            if vis(200, 260) {
                text(t, &BODY, "Waiting for stats", 240, 230, HorizontalAlignment::Center, DIM);
            }
            return;
        }
        let stale = s.stats_at.is_some_and(|a| now.saturating_sub(a) > 5000);
        let mut rings: Vec<(&str, i32, Option<i32>)> = Vec::new();
        for (name, v, temp) in [("CPU", st.cpu, st.cpu_temp), ("GPU", st.gpu, st.gpu_temp), ("RAM", st.ram, None), ("VRAM", st.vram, None), ("Disk", st.disk, None)] {
            if let Some(v) = v {
                rings.push((name, v, temp));
            }
        }
        rings.truncate(4);
        // two by two; a lone last ring sits in the middle
        for (k, (name, v, temp)) in rings.iter().enumerate() {
            let alone = k == rings.len() - 1 && k % 2 == 0;
            let cx = if alone { 240 } else if k % 2 == 0 { RING_X[0] } else { RING_X[1] };
            let cy = RING_Y[k / 2];
            if !vis(cy - RING_R - 8, cy + RING_R + 8) {
                continue;
            }
            let col = if stale { DIM } else if *v >= 85 { RED } else if *v >= 60 { AMBER } else { ACCENT };
            ring_gauge(t, cx, cy, (*v).clamp(0, 100) as f32 / 100.0, col, vis);
            let mut val = String::new();
            let _ = write!(val, "{}%", v);
            text(t, &LABEL, &val, cx, cy - 8, HorizontalAlignment::Center, if stale { DIM } else { FG });
            let mut sub = String::from(*name);
            if let Some(tc) = temp {
                let _ = write!(sub, " {}\u{b0}", tc);
            }
            text(t, &SMALL, &sub, cx, cy + 22, HorizontalAlignment::Center, DIM);
        }
        let have_net = st.down.is_some() || st.up.is_some();
        if have_net && vis(392, 424) {
            let mut a = String::from("\u{2193} ");
            rate(&mut a, st.down.unwrap_or(0));
            a.push_str("    \u{2191} ");
            rate(&mut a, st.up.unwrap_or(0));
            text_arrows(t, &SMALL, &a, 240, 408, if stale { DIM } else { FG });
        }
    }

    /// The bot's own stats: how busy the screen loop is, internal RAM and PSRAM, the firmware's share
    /// of its flash slot, and a line with the frame rate, Wi-Fi signal, chip temperature and uptime.
    fn draw_system(&self, t: &mut Strip, s: &Shared, now: u64, vis: impl Fn(i32, i32) -> bool + Copy) {
        if vis(64, 104) {
            text(t, &TITLE, s.called(), 240, 84, HorizontalAlignment::Center, FG);
        }
        let y = &s.sys;
        if !y.known {
            if vis(200, 260) {
                text(t, &BODY, "Measuring", 240, 230, HorizontalAlignment::Center, DIM);
            }
            return;
        }
        let pct = |a: u32, b: u32| if b == 0 { 0 } else { (a as u64 * 100 / b as u64) as i32 };
        let kb = |v: u32| {
            let mut o = String::new();
            if v >= 1024 * 1024 {
                let _ = write!(o, "{}.{} MB", v / (1024 * 1024), v % (1024 * 1024) * 10 / (1024 * 1024));
            } else {
                let _ = write!(o, "{} KB", v / 1024);
            }
            o
        };
        let detail = |a: u32, b: u32| {
            let mut o = kb(a);
            o.push_str(" / ");
            o.push_str(&kb(b));
            o
        };
        let rings: [(&str, i32); 4] = [
            ("CPU", y.cpu as i32),
            ("RAM", pct(y.ram_used, y.ram_size)),
            // PSRAM: the two screen images count as used
            ("PSRAM", pct(y.psram_used + y.psram_screens, y.psram_chip)),
            ("Flash", pct(y.image_size, y.slot_size)),
        ];
        for (k, (name, v)) in rings.iter().enumerate() {
            let cx = RING_X[k % 2];
            let cy = RING_Y[k / 2] - 8;
            if vis(cy - RING_R - 8, cy + RING_R + 24) {
                let col = if *v >= 85 { RED } else if *v >= 60 { AMBER } else { ACCENT };
                ring_gauge(t, cx, cy, (*v).clamp(0, 100) as f32 / 100.0, col, vis);
                let mut val = String::new();
                let _ = write!(val, "{}%", v);
                text(t, &LABEL, &val, cx, cy - 8, HorizontalAlignment::Center, FG);
                text(t, &SMALL, name, cx, cy + 22, HorizontalAlignment::Center, DIM);
            }
        }
        // the details under the rings, two to a line
        if vis(366, 396) {
            let mut l = String::from("RAM ");
            l.push_str(&detail(y.ram_used, y.ram_size));
            l.push_str("  \u{b7}  PSRAM ");
            l.push_str(&detail(y.psram_used + y.psram_screens, y.psram_chip));
            text(t, &SMALL, &l, 240, 380, HorizontalAlignment::Center, FAINT);
        }
        if vis(390, 420) {
            let mut l = String::from("Flash ");
            l.push_str(&detail(y.image_size, y.slot_size));
            let _ = write!(l, "  \u{b7}  {} fps", y.fps);
            text(t, &SMALL, &l, 240, 404, HorizontalAlignment::Center, FAINT);
        }
        if vis(414, 444) {
            let mut l = String::new();
            match y.rssi {
                Some(r) => {
                    let _ = write!(l, "Wi-Fi {} dBm", r);
                }
                None => l.push_str("Wi-Fi --"),
            }
            if let Some(c) = y.temp_x10 {
                let _ = write!(l, "  \u{b7}  {}\u{b0}C", c / 10);
            }
            let up = now / 1000;
            let _ = write!(l, "  \u{b7}  up {}h {}m", up / 3600, up / 60 % 60);
            text(t, &SMALL, &l, 240, 428, HorizontalAlignment::Center, DIM);
        }
    }

    /// The AI in use (platform, model, effort), how much of its 5-hour and weekly limits is used,
    /// and when each resets: a date and time from the PC, and a countdown kept here.
    fn draw_usage(&self, t: &mut Strip, s: &Shared, now: u64, vis: impl Fn(i32, i32) -> bool + Copy) {
        if vis(64, 104) {
            text(t, &TITLE, "AI usage", 240, 84, HorizontalAlignment::Center, FG);
        }
        if self.offline_text(t, s, 230, vis) {
            return;
        }
        let i = &s.usage_info;
        if !i.known {
            if vis(200, 260) {
                text(t, &BODY, "Waiting for usage", 240, 230, HorizontalAlignment::Center, DIM);
            }
            return;
        }
        // which AI, model and effort
        if vis(110, 170) {
            // "Claude Max 20x", or "Claude" with an API key or an unknown plan
            let mut head = i.plat.clone();
            if !i.api && !i.plan.is_empty() {
                let _ = write!(head, " {}", i.plan);
            }
            text(t, &BODY, &head, 240, 128, HorizontalAlignment::Center, ACCENT);
            let mut sub = i.model.clone();
            if !i.effort.is_empty() {
                let _ = write!(sub, " \u{b7} {} effort", i.effort);
            }
            if i.api {
                sub.push_str(" \u{b7} API key");
            } else if i.plan.is_empty() {
                sub.push_str(" \u{b7} plan");
            }
            text(t, &SMALL, &sub, 240, 158, HorizontalAlignment::Center, DIM);
        }
        if i.api {
            if vis(220, 300) {
                text(t, &BODY, "No 5-hour or weekly limits", 240, 236, HorizontalAlignment::Center, FG);
                text(t, &SMALL, "API keys are paid per token", 240, 270, HorizontalAlignment::Center, DIM);
            }
        } else if let Some(u) = s.usage {
            // seconds gone since the bridge sent the figures
            let gone = (now.saturating_sub(u.at) / 1000) as u32;
            let cols: [(Option<u8>, u32, &str, &str, i32); 2] = [(u.h5, u.h5_reset, "5 hours", &i.h5_at, 150), (u.wk, u.wk_reset, "Week", &i.wk_at, 330)];
            const CY: i32 = 256;
            for (pct, reset, name, when, cx) in cols {
                let left = reset.saturating_sub(gone);
                // a window that has reset since starts again empty
                let pct = pct.map(|p| if reset > 0 && left == 0 { 0 } else { p });
                if vis(CY - RING_R - 8, CY + RING_R + 8) {
                    let v = pct.unwrap_or(0);
                    let col = if pct.is_none() { DIM } else if v > 90 { RED } else if v > 70 { AMBER } else { GREEN };
                    ring_gauge(t, cx, CY, v as f32 / 100.0, col, vis);
                    let mut val = String::new();
                    match pct {
                        Some(p) => {
                            let _ = write!(val, "{}%", p);
                        }
                        None => val.push_str("--"),
                    }
                    text(t, &LABEL, &val, cx, CY - 8, HorizontalAlignment::Center, FG);
                    text(t, &SMALL, name, cx, CY + 22, HorizontalAlignment::Center, DIM);
                }
                if pct.is_some() && vis(330, 400) {
                    if reset > 0 && left > 0 {
                        text(t, &SMALL, "Resets", cx, 340, HorizontalAlignment::Center, DIM);
                        text(t, &SMALL, if when.is_empty() { "soon" } else { when }, cx, 364, HorizontalAlignment::Center, FG);
                        let mut c = String::from("in ");
                        countdown(&mut c, left);
                        text(t, &SMALL, &c, cx, 388, HorizontalAlignment::Center, DIM);
                    } else {
                        text(t, &SMALL, "Starts with the", cx, 352, HorizontalAlignment::Center, DIM);
                        text(t, &SMALL, "next question", cx, 376, HorizontalAlignment::Center, DIM);
                    }
                }
            }
        } else if vis(200, 290) {
            text(t, &BODY, "No figures yet", 240, 236, HorizontalAlignment::Center, DIM);
            text(t, &SMALL, "They arrive with the next check", 240, 270, HorizontalAlignment::Center, FAINT);
        }
        // the bot's own share
        if vis(410, 440) && (i.tok_wk > 0 || i.api) {
            let mut b = String::from("Bot: ");
            tokens(&mut b, i.tok_h5);
            b.push_str(" in 5 h \u{b7} ");
            tokens(&mut b, i.tok_wk);
            b.push_str(" this week");
            text(t, &SMALL, &b, 240, 424, HorizontalAlignment::Center, FAINT);
        }
    }

    /// The weather now, what the rest of today brings, and the days ahead.
    fn draw_weather(&self, t: &mut Strip, s: &Shared, vis: impl Fn(i32, i32) -> bool + Copy) {
        let w = s.weather.as_ref();
        if vis(64, 104) {
            text(t, &TITLE, &fit(&TITLE, w.map_or("Weather", |w| &w.place), 300), 240, 88, HorizontalAlignment::Center, FG);
        }
        if self.offline_text(t, s, 230, vis) {
            return;
        }
        let Some(w) = w else {
            if vis(200, 290) {
                text(t, &BODY, "No weather yet", 240, 228, HorizontalAlignment::Center, DIM);
                text(t, &SMALL, "Choose your town in the app", 240, 264, HorizontalAlignment::Center, FAINT);
            }
            return;
        };
        if vis(112, 224) {
            weather_icon(t, w.kind, 170, 168, 48);
            let mut n = String::new();
            let _ = write!(n, "{}", w.now);
            text(t, &BIG, &n, 236, 168, HorizontalAlignment::Left, FG);
            let x = 236 + crate::gfx::width(&BIG, &n) + 16;
            let _ = Circle::with_center(Point::new(x, 175 - crate::gfx::BIG_TALL / 2), 15).into_styled(PrimitiveStyle::with_stroke(FG, 4)).draw(t);
        }
        if vis(226, 296) {
            text(t, &BODY, &fit(&BODY, &w.text, 330), 240, 246, HorizontalAlignment::Center, FG);
            text(t, &SMALL, &fit(&SMALL, &w.line, 340), 240, 278, HorizontalAlignment::Center, DIM);
        }
        if vis(310, 420) {
            let n = w.days.len() as i32;
            for (i, (name, kind, temp)) in w.days.iter().enumerate() {
                let x = 240 + (2 * i as i32 - (n - 1)) * 33;
                text(t, &SMALL, name, x, 326, HorizontalAlignment::Center, DIM);
                weather_icon(t, *kind, x, 360, 17);
                let mut d = String::new();
                let _ = write!(d, "{}\u{b0}", temp);
                text(t, &SMALL, &d, x + 2, 398, HorizontalAlignment::Center, FG);
            }
        }
    }

    /// A list page: up to five lines, each with its name, a note at the right, and what it says.
    // ---- Task Groups: the one that's on, then the list, four to a screen (swiped up and down) ----
    fn group_screens(&self, s: &Shared) -> usize {
        (usize::from(s.tasks().on.is_some()) + s.tasks().list.len().div_ceil(GROUP_ROWS)).max(1)
    }
    /// Which screen of them is up: None is the one that's on, else the first group on it.
    fn groups_from(&self, s: &Shared) -> Option<usize> {
        let at = self.group_at.min(self.group_screens(s) - 1);
        let on = usize::from(s.tasks().on.is_some());
        (at >= on).then(|| (at - on) * GROUP_ROWS)
    }
    fn tap_group(&mut self, s: &Shared, x: i32, y: i32) -> Option<Act> {
        let g = &s.tasks();
        if s.link != Link::Online || !g.coming.is_empty() || (x - 240).abs() > SEND_W / 2 {
            return None;
        }
        self.dirty = true;
        match (self.groups_from(s), &g.on) {
            (None, Some(on)) => ((y - GROUP_END).abs() <= 40).then(|| Act::Group(on.id.clone(), false)),
            (Some(from), _) => {
                let t = g.list.iter().skip(from).take(GROUP_ROWS).enumerate().find(|(i, _)| (y - GROUP_Y0 - *i as i32 * GROUP_STEP).abs() <= GROUP_H / 2)?.1;
                self.group_at = 0; // (it's shown once it's on)
                Some(Act::Group(t.0.clone(), true))
            }
            _ => None,
        }
    }
    fn draw_groups(&self, t: &mut Strip, s: &Shared, vis: impl Fn(i32, i32) -> bool + Copy) {
        let g = &s.tasks();
        let from = self.groups_from(s);
        let title = if !g.coming.is_empty() { g.coming.as_str() } else { g.on.as_ref().filter(|_| from.is_none()).map_or("Task Groups", |o| &o.name) };
        if vis(60, 108) {
            text(t, &TITLE, &fit(&TITLE, title, 320), 240, 84, HorizontalAlignment::Center, FG);
        }
        if self.offline_text(t, s, 230, vis) {
            return;
        }
        if !g.coming.is_empty() {
            if vis(170, 300) {
                small_eyes(t, 240, 235, 84, -1, 2);
            }
            if vis(350, 390) {
                text(t, &BODY, "Calling everyone in...", 240, 370, HorizontalAlignment::Center, DIM);
            }
            return;
        }
        if g.list.is_empty() {
            if vis(200, 290) {
                text(t, &BODY, if g.no { "Not shown on this bot" } else { "No groups yet" }, 240, 228, HorizontalAlignment::Center, DIM);
                text(t, &SMALL, if g.no { "It may not show private things" } else { "Make one in the app" }, 240, 264, HorizontalAlignment::Center, FAINT);
            }
            return;
        }
        if let (None, Some(on)) = (from, &g.on) {
            // up to three beside each other, and as many again under them
            let rows = on.who.len().div_ceil(3).max(1);
            let (eyes, y0) = if rows > 1 { (46, 142) } else { (62, 176) };
            for (r, l) in on.who.chunks(3).enumerate() {
                let y = y0 + r as i32 * 78;
                if !vis(y - 40, y + 64) {
                    continue;
                }
                for (i, (name, eye, theme)) in l.iter().enumerate() {
                    let x = 240 + (2 * i as i32 + 1 - l.len() as i32) * 62;
                    small_eyes(t, x, y, eyes * 5 / 8, *eye, *theme);
                    text(t, &SMALL, &fit(&SMALL, name, 118), x, y + eyes * 3 / 4, HorizontalAlignment::Center, FG);
                }
            }
            if vis(276, 316) {
                text(t, &SMALL, &fit(&SMALL, &on.line, 390), 240, 297, HorizontalAlignment::Center, DIM);
            }
            if vis(GROUP_END - 40, GROUP_END + 40) {
                pill(t, GROUP_END, SEND_W, GROUP_H, BTN);
                text(t, &LABEL, "End Group", 240, GROUP_END, HorizontalAlignment::Center, FG);
            }
        }
        for (i, (_, name, of, on)) in g.list.iter().skip(from.unwrap_or(usize::MAX)).take(GROUP_ROWS).enumerate() {
            let y = GROUP_Y0 + i as i32 * GROUP_STEP;
            if !vis(y - GROUP_H / 2, y + GROUP_H / 2) {
                continue;
            }
            let r = Rectangle::with_center(Point::new(240, y), Size::new(SEND_W as u32, GROUP_H as u32));
            let _ = RoundedRectangle::with_equal_corners(r, Size::new(24, 24)).into_styled(PrimitiveStyle::with_fill(if *on { PURPLE } else { BTN })).draw(t);
            let (x0, x1) = (240 - SEND_W / 2 + 24, 240 + SEND_W / 2 - 24);
            let side = if *on { "On Now" } else { of.as_str() };
            text(t, &SMALL, side, x1, y, HorizontalAlignment::Right, if *on { FG } else { DIM });
            text(t, &LABEL, &fit(&LABEL, name, x1 - x0 - width(&SMALL, side) - 12), x0, y, HorizontalAlignment::Left, FG);
        }
        // more than fit: a dot for each screen of them, down the side
        let n = self.group_screens(s) as i32;
        for i in (0..n).filter(|_| n > 1) {
            let y = 240 - (n - 1) * 11 + i * 22;
            if vis(y - 6, y + 6) {
                let col = if i == (self.group_at as i32).min(n - 1) { FG } else { FAINT };
                let _ = Circle::with_center(Point::new(462, y), 10).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
            }
        }
    }

    fn draw_board(&self, t: &mut Strip, s: &Shared, i: usize, vis: impl Fn(i32, i32) -> bool + Copy) {
        let b = s.boards.get(i).and_then(|b| b.as_ref());
        if vis(64, 104) {
            text(t, &TITLE, &fit(&TITLE, b.map_or(["Daily Planner", "Server", "Weather", "Notes"][i & 3], |b| &b.title), 300), 240, 84, HorizontalAlignment::Center, FG);
        }
        if self.offline_text(t, s, 230, vis) {
            return;
        }
        let Some(b) = b.filter(|b| !b.rows.is_empty()) else {
            if vis(200, 290) {
                text(t, &BODY, "Nothing here yet", 240, 228, HorizontalAlignment::Center, DIM);
                text(t, &SMALL, "Set it up in the app", 240, 264, HorizontalAlignment::Center, FAINT);
            }
            return;
        };
        // the screen's corners are round, so the lines keep clear of the edges
        const X0: i32 = 74;
        const X1: i32 = 406;
        let step = if b.rows.len() > 4 { 62 } else { 68 };
        let mut y = 146;
        for r in &b.rows {
            if vis(y - 34, y + 34) {
                let col = match r.tone {
                    1 => GREEN,
                    2 => AMBER,
                    3 => RED,
                    _ => ACCENT,
                };
                let _ = Rectangle::new(Point::new(X0 - 16, y - 20), Size::new(4, 40)).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
                let side = fit(&SMALL, &r.side, 200);
                text(t, &SMALL, &side, X1, y - 12, HorizontalAlignment::Right, if r.tone >= 2 { col } else { DIM });
                let room = X1 - X0 - 12 - crate::gfx::width(&SMALL, &side);
                text(t, &SMALL, &fit(&SMALL, &r.name, room), X0, y - 12, HorizontalAlignment::Left, DIM);
                match r.pct {
                    // what it says, then how full it is
                    Some(p) => {
                        text(t, &BODY, &fit(&BODY, &r.value, 190), X0, y + 13, HorizontalAlignment::Left, FG);
                        let track = Rectangle::new(Point::new(X1 - 126, y + 9), Size::new(126, 8));
                        let _ = RoundedRectangle::with_equal_corners(track, Size::new(4, 4)).into_styled(PrimitiveStyle::with_fill(FAINT)).draw(t);
                        let fill = Rectangle::new(Point::new(X1 - 126, y + 9), Size::new((126 * p.min(100) as u32 / 100).max(8), 8));
                        let _ = RoundedRectangle::with_equal_corners(fill, Size::new(4, 4)).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
                    }
                    None => text(t, &BODY, &fit(&BODY, &r.value, X1 - X0), X0, y + 13, HorizontalAlignment::Left, FG),
                }
            }
            y += step;
        }
    }

    fn draw_code(&self, t: &mut Strip, s: &Shared, now: u64, vis: impl Fn(i32, i32) -> bool + Copy) {
        if vis(64, 104) {
            text(t, &TITLE, "Active sessions", 240, 84, HorizontalAlignment::Center, FG);
        }
        if self.offline_text(t, s, 230, vis) {
            return;
        }
        if s.cc.is_empty() {
            if vis(200, 290) {
                let mut none = String::from("No ");
                none.push_str(s.ai());
                none.push_str(" sessions");
                text(t, &BODY, &fit(&BODY, &none, 330), 240, 228, HorizontalAlignment::Center, DIM);
                let hint = if s.ai() == "Claude" { "start claude, or open the app" } else { "open its app or website" };
                text(t, &SMALL, hint, 240, 264, HorizontalAlignment::Center, FAINT);
            }
            return;
        }
        // one row per session: a status dot, the project name, and what it is doing
        let mut y = 136;
        for c in s.cc.iter().take(4) {
            if vis(y - 30, y + 40) {
                let (col, what): (Rgb565, String) = match c.state {
                    CcState::Waiting => (AMBER, if c.msg.is_empty() { String::from("Needs you") } else { c.msg.clone() }),
                    CcState::Working => {
                        let mut w = String::from("Working");
                        if !c.tool.is_empty() {
                            w.push_str(" \u{b7} ");
                            w.push_str(&c.tool);
                        }
                        (ACCENT, w)
                    }
                    CcState::Done => {
                        let mut w = String::from("Done ");
                        ago(&mut w, now.saturating_sub(c.since));
                        (GREEN, w)
                    }
                    // an idle Claude Code session, or a chat open in the Claude app / claude.ai (the bridge
                    // puts where it is open in `msg`)
                    CcState::Idle => (FAINT, if c.msg.is_empty() { String::from("Idle") } else { c.msg.clone() }),
                };
                // the waiting dot blinks so it catches your eye
                let blink = c.state == CcState::Waiting && (now / 500) % 2 == 1;
                if !blink {
                    let _ = Circle::with_center(Point::new(100, y - 2), 18).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
                }
                let name = fit(&LABEL, &c.name, 270);
                text(t, &LABEL, &name, 124, y - 4, HorizontalAlignment::Left, FG);
                let what = fit(&SMALL, &what, 270);
                text(t, &SMALL, &what, 124, y + 22, HorizontalAlignment::Left, if c.state == CcState::Waiting { AMBER } else { DIM });
            }
            y += 70;
        }
    }

    fn draw_sheet(&self, t: &mut Strip, sh: &Sheet, vis: impl Fn(i32, i32) -> bool + Copy) {
        if vis(72, 112) {
            text(t, &TITLE, if sh.change { "Keyboard Mode?" } else { "Needs Your PC" }, 240, 92, HorizontalAlignment::Center, FG);
        }
        for (i, l) in sh.lines.iter().enumerate() {
            let y = SHEET_Y0 + i as i32 * 30;
            if vis(y - 14, y + 14) {
                text(t, &SMALL, l, 240, y, HorizontalAlignment::Center, DIM);
            }
        }
        let shown: &[&str] = if sh.change { &["Switch", "Cancel"] } else { &["OK"] };
        for (i, label) in shown.iter().enumerate() {
            let y = SHEET_BTN_Y[i];
            if !vis(y - SHEET_BTN_H / 2, y + SHEET_BTN_H / 2) {
                continue;
            }
            let (fill, col) = if sh.pressed() == Some(i) { (BTN_DOWN, FG) } else if i == 0 { (ACCENT, BG) } else { (BTN, FG) };
            pill(t, y, SHEET_BTN_W, SHEET_BTN_H, fill);
            text(t, &LABEL, label, 240, y, HorizontalAlignment::Center, col);
        }
    }

    fn draw_settings(&self, t: &mut Strip, s: &Shared, vis: impl Fn(i32, i32) -> bool + Copy) {
        if vis(70, 110) {
            text(t, &TITLE, "Settings", 240, 90, HorizontalAlignment::Center, FG);
        }
        let v = self.settings;
        for (row, label, value) in [(0, "Volume", v.volume), (1, "Brightness", v.brightness)] {
            let y = SET_Y[row];
            if !vis(y - 50, y + 30) {
                continue;
            }
            text(t, &SMALL, label, 240, y - 34, HorizontalAlignment::Center, DIM);
            // - and + buttons either side of a level bar
            for (cx, plus) in [(SET_MINUS_X, false), (SET_PLUS_X, true)] {
                let _ = Circle::with_center(Point::new(cx, y), (SET_R * 2) as u32).into_styled(PrimitiveStyle::with_fill(BTN_DOWN)).draw(t);
                let _ = Line::new(Point::new(cx - 11, y), Point::new(cx + 11, y)).into_styled(PrimitiveStyle::with_stroke(FG, 4)).draw(t);
                if plus {
                    let _ = Line::new(Point::new(cx, y - 11), Point::new(cx, y + 11)).into_styled(PrimitiveStyle::with_stroke(FG, 4)).draw(t);
                }
            }
            let (x0, x1) = (SET_MINUS_X + SET_R + 14, SET_PLUS_X - SET_R - 14);
            let track = Rectangle::new(Point::new(x0, y - 5), Size::new((x1 - x0) as u32, 10));
            let _ = RoundedRectangle::with_equal_corners(track, Size::new(5, 5)).into_styled(PrimitiveStyle::with_fill(FAINT)).draw(t);
            let w = ((x1 - x0) * value.min(100) as i32 / 100).max(10);
            let fill = Rectangle::new(Point::new(x0, y - 5), Size::new(w as u32, 10));
            let _ = RoundedRectangle::with_equal_corners(fill, Size::new(5, 5)).into_styled(PrimitiveStyle::with_fill(ACCENT)).draw(t);
        }
        // the wake word switch
        let y = SET_Y[2];
        if s.away == Away::On {
            if vis(y - 50, y + 40) {
                text(t, &SMALL, "Wi-Fi is off", 240, y - 40, HorizontalAlignment::Center, DIM);
                pill(t, y, AWAY_W, 56, ACCENT);
                text(t, &LABEL, "Back to Full Mode", 240, y, HorizontalAlignment::Center, BG);
            }
        } else if vis(y - 50, y + 40) {
            text(t, &SMALL, &fit(&SMALL, &self.wake_label, 300), 240, y - 40, HorizontalAlignment::Center, DIM);
            let pill = Rectangle::with_center(Point::new(240, y), Size::new(SET_PILL_W as u32, 48));
            let col = if v.wake_word { GREEN } else { BTN_DOWN };
            let _ = RoundedRectangle::with_equal_corners(pill, Size::new(24, 24)).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
            text(t, &LABEL, if v.wake_word { "On" } else { "Off" }, 240, y, HorizontalAlignment::Center, if v.wake_word { BG } else { FG });
        }
        // (the version's place; it's in the app too)
        if s.away == Away::Allowed {
            if vis(AWAY_Y - 22, AWAY_Y + 22) {
                pill(t, AWAY_Y, AWAY_W, 44, BTN);
                text(t, &SMALL, "Switch to Keyboard Mode", 240, AWAY_Y, HorizontalAlignment::Center, FG);
            }
        } else if s.away == Away::Off && vis(398, 430) {
            let mut foot = String::from("v");
            foot.push_str(env!("CARGO_PKG_VERSION"));
            if !v.saved {
                foot.push_str(" - not remembered");
            }
            text(t, &SMALL, &foot, 240, 414, HorizontalAlignment::Center, FAINT);
        }
    }

    /// Now playing: album art, the song, artist and album, how far into it, and previous, play/pause
    /// and next buttons.
    fn draw_np(&self, t: &mut Strip, s: &Shared, now: u64, vis: impl Fn(i32, i32) -> bool + Copy) {
        let Some(np) = &s.np else {
            // the Now playing page with nothing playing
            if vis(180, 300) {
                icon(t, "music", 240, 210, DIM);
                text(t, &LABEL, "Nothing playing", 240, 262, HorizontalAlignment::Center, DIM);
                text(t, &SMALL, "Play something on the PC", 240, 292, HorizontalAlignment::Center, FAINT);
            }
            return;
        };
        let buttons = self.np_buttons_shown(now);
        const ART_X: i32 = 146;
        // (clear of the figures at the top)
        const ART_Y: i32 = 72;
        const ART_S: i32 = 188;
        if vis(ART_Y, ART_Y + ART_S) {
            match ART.lock(|a| a.borrow().clone()) {
                Some((w, h, px)) => {
                    let (w, h) = (w as i32, h as i32);
                    t.art(ART_X + (ART_S - w) / 2, ART_Y + (ART_S - h) / 2, w, h, &px);
                }
                None => {
                    let r = RoundedRectangle::with_equal_corners(Rectangle::new(Point::new(ART_X, ART_Y), Size::new(ART_S as u32, ART_S as u32)), Size::new(16, 16));
                    let _ = r.into_styled(PrimitiveStyle::with_fill(BTN)).draw(t);
                    icon(t, "music", 240, ART_Y + ART_S / 2, DIM);
                }
            }
        }
        // one line each, cut short with "..." when too long
        let line = |t: &mut Strip, f: &FontRenderer, txt: &str, y: i32, col: Rgb565| {
            let lines = wrap_with(f, txt, 400);
            let mut l = lines.first().cloned().unwrap_or_default();
            if lines.len() > 1 {
                while !l.is_empty() && width(f, &l) > 380 {
                    l.pop();
                }
                l.push_str("...");
            }
            text(t, f, &l, 240, y, HorizontalAlignment::Center, col);
        };
        if vis(272, 303) {
            line(t, &LABEL, &np.song, 287, FG);
        }
        if vis(303, 329) {
            line(t, &SMALL, &np.artist, 316, DIM);
        }
        if vis(326, 352) {
            line(t, &SMALL, &np.album, 339, FAINT);
        }
        // how far into the song, moving on by itself while it plays
        if vis(350, 372) && np.dur_ms > 0 {
            let pos = if np.playing { np.pos_ms as u64 + now.saturating_sub(np.at) } else { np.pos_ms as u64 }.min(np.dur_ms as u64);
            let (x0, w) = (110i32, 260i32);
            let track = Rectangle::new(Point::new(x0, 359), Size::new(w as u32, 5));
            let _ = RoundedRectangle::with_equal_corners(track, Size::new(2, 2)).into_styled(PrimitiveStyle::with_fill(FAINT)).draw(t);
            let fw = (w as u64 * pos / np.dur_ms as u64) as i32;
            if fw > 0 {
                let r = Rectangle::new(Point::new(x0, 359), Size::new(fw as u32, 5));
                let _ = RoundedRectangle::with_equal_corners(r, Size::new(2, 2)).into_styled(PrimitiveStyle::with_fill(GREEN)).draw(t);
            }
            let mmss = |ms: u64| crate::net::mmss((ms / 1000) as u32);
            text(t, &SMALL, &mmss(pos), x0 - 10, 361, HorizontalAlignment::Right, DIM);
            text(t, &SMALL, &mmss(np.dur_ms as u64), x0 + w + 10, 361, HorizontalAlignment::Left, DIM);
        }
        // previous, play/pause, next (they hide 5 s after the last touch)
        if buttons && vis(360, 442) {
            for (i, &(cx, cy, r)) in NP_BTN.iter().enumerate() {
                let fill = if self.np_pressed == Some(i) { BTN_DOWN } else if i == 1 { FG } else { BTN };
                let _ = Circle::with_center(Point::new(cx, cy), (r * 2) as u32).into_styled(PrimitiveStyle::with_fill(fill)).draw(t);
                match i {
                    0 => icon(t, "prev", cx, cy, FG),
                    2 => icon(t, "next", cx, cy, FG),
                    _ if np.playing => {
                        // pause: two bars
                        for dx in [-7, 7] {
                            let _ = Rectangle::with_center(Point::new(cx + dx, cy), Size::new(8, 26)).into_styled(PrimitiveStyle::with_fill(BG)).draw(t);
                        }
                    }
                    _ => {
                        let _ = Triangle::new(Point::new(cx - 8, cy - 13), Point::new(cx - 8, cy + 13), Point::new(cx + 13, cy)).into_styled(PrimitiveStyle::with_fill(BG)).draw(t);
                    }
                }
            }
        }
    }

    /// The now-playing button at (x, y): 0 previous, 1 play/pause, 2 next.
    fn np_button_at(x: i32, y: i32) -> Option<usize> {
        NP_BTN.iter().position(|&(cx, cy, r)| (x - cx) * (x - cx) + (y - cy) * (y - cy) <= (r + 8) * (r + 8))
    }

    fn draw_buttons(&self, t: &mut Strip, s: &Shared, now: u64, pi: usize, vis: impl Fn(i32, i32) -> bool + Copy) {
        let Some((title, list, inside)) = self.shown_buttons(s, pi) else { return };
        if vis(70, 110) {
            text(t, &TITLE, title, 240, 90, HorizontalAlignment::Center, FG);
        }
        if !inside && self.offline_text(t, s, 230, vis) {
            return;
        }
        // in a folder the first place is Back
        let back = Button { id: String::new(), label: String::from("Back"), icon: String::from("left"), confirm: false, is_folder: false, folder: Vec::new(), keys: String::new() };
        let shown = core::iter::once(&back).filter(|_| inside).chain(list.iter().take(if inside { 5 } else { 6 }));
        for (i, b) in shown.enumerate() {
            let (cx, cy) = (BTN_X[i % 2], BTN_Y[i / 2]);
            if !vis(cy - BTN_H / 2, cy + BTN_H / 2) {
                continue;
            }
            let is_back = inside && i == 0;
            let armed = matches!(&s.confirm, Some((id, until)) if *id == b.id && *until > now);
            let grey = s.away == Away::On && !is_back && !b.works_away();
            let fg = if grey { FAINT } else { FG };
            let fill = if armed {
                RED
            } else if grey {
                mix(BG, BTN, 0.3)
            } else if self.pressed == Some(i) {
                BTN_DOWN
            } else if is_back {
                mix(BG, BTN, 0.55)
            } else {
                BTN
            };
            let r = RoundedRectangle::with_equal_corners(Rectangle::with_center(Point::new(cx, cy), Size::new(BTN_W as u32, BTN_H as u32)), Size::new(22, 22));
            let _ = r.into_styled(PrimitiveStyle::with_fill(fill)).draw(t);
            let label = if armed { "Tap again" } else { b.label.as_str() };
            // a folder with no icon of its own shows the folder icon
            let ic = if b.is_folder && !icon_known(&b.icon) { "folder" } else { b.icon.as_str() };
            let has_icon = !armed && icon_known(ic);
            let lines = wrap_with(&LABEL, label, BTN_W - 20);
            if has_icon {
                // icon on top, the label underneath (two smaller lines if it is long)
                if width(&SMALL, label) <= BTN_W - 16 {
                    icon(t, ic, cx, cy - 11, fg);
                    text(t, &SMALL, label, cx, cy + 22, HorizontalAlignment::Center, fg);
                } else {
                    icon(t, ic, cx, cy - 19, fg);
                    let lines = wrap_with(&SMALL, label, BTN_W - 16);
                    for (k, l) in lines.iter().take(2).enumerate() {
                        text(t, &SMALL, l, cx, cy + 9 + k as i32 * 19, HorizontalAlignment::Center, fg);
                    }
                }
            } else if lines.len() <= 1 {
                text(t, &LABEL, label, cx, cy, HorizontalAlignment::Center, fg);
            } else {
                // two lines in the smaller font
                let lines = wrap_with(&SMALL, label, BTN_W - 16);
                let n = lines.len().min(3) as i32;
                for (k, l) in lines.iter().take(3).enumerate() {
                    text(t, &SMALL, l, cx, cy + (k as i32 * 2 - (n - 1)) * 11, HorizontalAlignment::Center, fg);
                }
            }
        }
        // busy: three dots pulsing over the title while the PC works on it
        if s.busy && vis(100, 124) {
            let ph = (now / 220 % 3) as i32;
            for k in 0..3 {
                let col = if k == ph { FG } else { FAINT };
                let _ = Circle::with_center(Point::new(222 + k * 18, 112), 10).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
            }
        }
    }

    /// The status bar: a link dot, the battery (or "USB" when there is none) and how much of the
    /// Claude plan's 5-hour and weekly limits is used. `dim` for drawing it quietly over the face.
    fn draw_bar(&self, t: &mut Strip, s: &Shared, now: u64, dim: bool) {
        let _ = now;
        if s.away == Away::On {
            text(t, &SMALL, "Keyboard Mode", 240, BAR_Y + 6, HorizontalAlignment::Center, if dim { mix(BG, ACCENT, 0.7) } else { ACCENT });
            return;
        }
        // traffic lights, quieter when drawn over the face
        let soft = |c: Rgb565| if dim { mix(BG, c, 0.65) } else { c };
        let usage_col = |v: u8| if v > 90 { RED } else if v > 70 { AMBER } else { GREEN };
        let (fg, faint) = if dim { (DIM, FAINT) } else { (FG, DIM) };
        // three columns: power on the left, the 5-hour limit in the middle, the week on the right
        // on the Windows Companion the plan's figures are in its conversation box: here, only a timer, in the middle
        let cols: [i32; 3] = if self.no_power { [240, 0, 0] } else { [154, 240, 326] };
        const BAR_W: i32 = 58;
        let progress = |t: &mut Strip, cx: i32, frac: Option<u8>, col: Rgb565| {
            let x0 = cx - BAR_W / 2;
            let y = BAR_Y + 14;
            let track = Rectangle::new(Point::new(x0, y - 2), Size::new(BAR_W as u32, 5));
            let _ = RoundedRectangle::with_equal_corners(track, Size::new(2, 2)).into_styled(PrimitiveStyle::with_fill(soft(FAINT))).draw(t);
            if let Some(f) = frac {
                let w = (BAR_W * f.min(100) as i32 / 100).max(if f > 0 { 3 } else { 0 });
                if w > 0 {
                    let r = Rectangle::new(Point::new(x0, y - 2), Size::new(w as u32, 5));
                    let _ = RoundedRectangle::with_equal_corners(r, Size::new(2, 2)).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
                }
            }
        };

        // ---- power, or a running timer ----
        let cx = cols[0];
        if let Some(tm) = &s.timer {
            let left = (tm.end.saturating_sub(crate::net::ms()) / 1000) as u32 + 1;
            let left = left.min(tm.total_s);
            let txt = crate::net::mmss(left);
            text(t, &SMALL, &txt, cx, BAR_Y, HorizontalAlignment::Center, soft(ACCENT));
            let done = 100 - (left as u64 * 100 / tm.total_s.max(1) as u64) as u8;
            progress(t, cx, Some(100 - done), soft(ACCENT));
        } else if !self.no_power {
        match self.battery {
            Some(b) => {
                let col = if b.charging || b.percent > 30 { GREEN } else if b.percent > 15 { AMBER } else { RED };
                let mut txt = String::new();
                let _ = write!(txt, "{}%", b.percent);
                // a small battery icon before the number
                let w = 16 + 3 + width(&SMALL, &txt);
                let x = cx - w / 2;
                let _ = Rectangle::new(Point::new(x, BAR_Y - 5), Size::new(14, 10)).into_styled(PrimitiveStyle::with_stroke(fg, 2)).draw(t);
                let _ = Rectangle::new(Point::new(x + 14, BAR_Y - 2), Size::new(2, 4)).into_styled(PrimitiveStyle::with_fill(fg)).draw(t);
                if b.charging {
                    let _ = Rectangle::new(Point::new(x + 3, BAR_Y - 2), Size::new(8, 4)).into_styled(PrimitiveStyle::with_fill(soft(GREEN))).draw(t);
                }
                text(t, &SMALL, &txt, x + 19, BAR_Y, HorizontalAlignment::Left, soft(col));
                progress(t, cx, Some(b.percent), soft(col));
            }
            None => {
                text(t, &SMALL, "USB", cx, BAR_Y, HorizontalAlignment::Center, faint);
                progress(t, cx, Some(100), soft(mix(BG, GREEN, 0.45)));
            }
        }
        }
        // on a call (an app on the PC is using its microphone): a red dot on the left
        if !s.call.is_empty() {
            let _ = Circle::with_center(Point::new(100, BAR_Y), 12).into_styled(PrimitiveStyle::with_fill(soft(RED))).draw(t);
        }
        // Studio mode: a violet dot beside it
        if s.studio {
            let _ = Circle::with_center(Point::new(80, BAR_Y), 12).into_styled(PrimitiveStyle::with_fill(soft(Rgb565::new(17, 29, 31)))).draw(t);
        }
        // if the bridge or Wi-Fi is missing, a dot above the middle says so
        if s.link != Link::Online {
            let c = if s.link == Link::NoBridge { AMBER } else { RED };
            let _ = Circle::with_center(Point::new(240, BAR_Y - 24), 9).into_styled(PrimitiveStyle::with_fill(soft(c))).draw(t);
        }

        // ---- plan usage ----
        if self.no_power {
            return;
        }
        let usage = s.usage;
        for (cx, label, pct) in [(cols[1], "5h", usage.and_then(|u| u.h5)), (cols[2], "wk", usage.and_then(|u| u.wk))] {
            let mut txt = String::from(label);
            match pct {
                Some(v) => {
                    let _ = write!(txt, " {}%", v);
                    text(t, &SMALL, &txt, cx, BAR_Y, HorizontalAlignment::Center, soft(usage_col(v)));
                    progress(t, cx, Some(v), soft(usage_col(v)));
                }
                None => {
                    txt.push_str(" --");
                    text(t, &SMALL, &txt, cx, BAR_Y, HorizontalAlignment::Center, faint);
                    progress(t, cx, None, faint);
                }
            }
        }
    }

    /// Draw the status bar over the face (rows 0..BAR_ROWS, which the face leaves alone) and send
    /// whatever changed. Call after the face's frame.
    pub fn render_bar_over_face<C: Canvas>(&mut self, c: &mut C, s: &Shared, now: u64) {
        let mut buf = core::mem::take(&mut self.strip);
        for si in 0..BAR_STRIPS {
            let y0 = (si * ROWS) as i32;
            buf.fill(0);
            {
                let mut t = Strip::new(&mut buf[..], y0);
                self.draw_bar(&mut t, s, now, true);
            }
            let mut h: u32 = 0x811C_9DC5;
            for ch in buf.chunks_exact(4) {
                h = (h.rotate_left(5) ^ u32::from_ne_bytes([ch[0], ch[1], ch[2], ch[3]])).wrapping_mul(0x9E37_79B1);
            }
            h |= 1;
            if self.bar_shown[si] != h {
                self.bar_shown[si] = h;
                c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
            }
        }
        self.strip = buf;
    }

    /// Meeting mode's sign or a focus session's ring is over the face: the rows it takes at the top and bottom.
    pub fn sign_rows(&self, s: &Shared) -> Option<(i32, i32)> {
        if s.meeting.is_some() {
            Some((SIGN_TOP, SIGN_BOTTOM))
        } else {
            (s.focus.is_some() || s.mail.good && self.mail_pill(s)).then_some((ROWS as i32 * 5, SIGN_BOTTOM))
        }
    }

    /// The sign or ring, the whole screen's worth (the face's middle is left alone). Meeting mode comes first.
    pub fn draw_sign(&self, t: &mut Strip, s: &Shared, now: u64) {
        if let Some((since, held)) = s.meeting {
            let pill = Rectangle::with_center(Point::new(240, 68), Size::new(310, 60));
            let _ = RoundedRectangle::with_equal_corners(pill, Size::new(30, 30)).into_styled(PrimitiveStyle::with_fill(Rgb565::new(9, 9, 5))).draw(t);
            let _ = Circle::with_center(Point::new(122, 68), 18).into_styled(PrimitiveStyle::with_fill(RED)).draw(t);
            text(t, &TITLE, "In A Meeting", 256, 68, HorizontalAlignment::Center, FG);
            let mins = (now as i64 - since).max(0) / 60_000;
            let mut line = String::new();
            let _ = write!(line, "{} minute{}", mins, if mins == 1 { "" } else { "s" });
            text(t, &TITLE, &line, 240, 386, HorizontalAlignment::Center, FG);
            if self.stop_pill() {
                draw_stop(t);
            } else if held > 0 {
                let mut line = String::new();
                let _ = write!(line, "{} message{} held", held, if held == 1 { "" } else { "s" });
                text(t, &BODY, &line, 240, 428, HorizontalAlignment::Center, DIM);
            }
            return;
        }
        let Some(f) = &s.focus else {
            // two people have just paired
            if s.mail.good {
                ring(t, 1, 1, GREEN);
                self.draw_mail_pill(t, s);
            }
            return;
        };
        let left = f.paused.unwrap_or_else(|| ((f.end.saturating_sub(now) + 999) / 1000) as u32).min(f.total_s);
        let col = if f.part == "Focus" { VIOLET } else { GREEN };
        let time = crate::net::mmss(left);
        let label = String::from(if f.paused.is_some() { "Paused" } else if f.part == "Break" { "Break, Stand Up" } else { f.part.as_str() });
        ring(t, left, f.total_s, col);
        // whole rows only from H - SIGN_BOTTOM (352) down: the figures have to start below that
        text(t, &BIG, &time, 240, 384, HorizontalAlignment::Center, if f.paused.is_some() { DIM } else { FG });
        if self.stop_pill() {
            draw_stop(t);
        } else {
            text(t, &BODY, &label, 240, 431, HorizontalAlignment::Center, col);
        }
    }

    /// Draw the sign or ring over the face and send what changed: whole strips at the top and bottom, and just the
    /// ring's two sides beside the face, so the eyes aren't drawn over. `bar`: the status bar shows inside the ring.
    pub fn render_sign_over_face<C: Canvas>(&mut self, c: &mut C, s: &Shared, now: u64, bar: bool) {
        let Some((top, bottom)) = self.sign_rows(s) else { return };
        let mut buf = core::mem::take(&mut self.strip);
        for si in 0..NSTRIPS {
            let y0 = (si * ROWS) as i32;
            let whole = y0 < top || y0 >= H - bottom;
            if !whole && s.meeting.is_some() {
                continue;
            }
            buf.fill(0);
            let mut t = Strip::new(&mut buf[..], y0);
            if bar && y0 < BAR_ROWS {
                self.draw_bar(&mut t, s, now, true);
            }
            self.draw_sign(&mut t, s, now);
            let mut h: u32 = 0x811C_9DC5;
            for ch in buf.chunks_exact(4) {
                h = (h.rotate_left(5) ^ u32::from_ne_bytes([ch[0], ch[1], ch[2], ch[3]])).wrapping_mul(0x9E37_79B1);
            }
            h |= 1;
            if self.sign_shown[si] == h {
                continue;
            }
            self.sign_shown[si] = h;
            if whole {
                c.blit(0, y0 as u16, W as u16, ROWS as u16, &buf);
            } else {
                let stride = W as usize * 2;
                c.blit_part(0, y0 as u16, RING_SIDE, ROWS as u16, &buf, stride);
                c.blit_part(W as u16 - RING_SIDE, y0 as u16, RING_SIDE, ROWS as u16, &buf[stride - RING_SIDE as usize * 2..], stride);
            }
        }
        self.strip = buf;
    }

    /// The screen under the sign was cleared or has moved on: send all of it next time.
    pub fn sign_needs_redraw(&mut self) {
        self.sign_shown = [0; NSTRIPS];
    }

    /// The screen under the bar was changed by something else: send the bar again next time.
    pub fn bar_needs_redraw(&mut self) {
        self.bar_shown = [0; BAR_STRIPS];
    }

    fn draw_ask(&self, t: &mut Strip, a: &Asked, vis: impl Fn(i32, i32) -> bool + Copy) {
        if vis(40, 82) {
            let mut head = font_safe(if a.ai.is_empty() { self.ai_name.as_str() } else { a.ai.as_str() });
            head.push_str(" Asks");
            if a.run {
                head = font_safe(&a.tool);
                head.push('?');
            }
            if a.local {
                let mut words = font_safe(&a.ai);
                words.push_str(" Wants To");
                let x = 240 - (width(&LABEL, &words) + 46) / 2;
                badge(t, asker(&a.ai), x + 17, 62, true);
                text(t, &LABEL, &words, x + 46, 62, HorizontalAlignment::Left, FG);
            } else {
                text(t, &TITLE, &head, 240, 62, HorizontalAlignment::Center, AMBER);
            }
        }
        if vis(86, 126) && a.local {
            text(t, &TITLE, &fit(&TITLE, &font_safe(&a.tool), 400), 240, 107, HorizontalAlignment::Center, FG);
        }
        if vis(86, 114) && !a.run {
            let mut l = a.tool.clone();
            if !a.who.is_empty() {
                l.push_str(" in ");
                l.push_str(&a.who);
            }
            let l = font_safe(&l);
            text(t, &SMALL, &fit(&SMALL, &l, 340), 240, 100, HorizontalAlignment::Center, DIM);
        }
        for (k, l) in a.lines.iter().skip(a.scroll).take(ASK_LINES).enumerate() {
            let y = ASK_Y0 + k as i32 * LINE_H + LINE_H / 2;
            if vis(y - LINE_H / 2, y + LINE_H / 2) {
                let (x, side) = if a.local && a.lines.len() == 1 { (240, HorizontalAlignment::Center) } else { (CARD_X0, HorizontalAlignment::Left) };
                text(t, &BODY, l, x, y, side, if a.local { DIM } else { FG });
            }
        }
        if vis(304, 326) && a.lines.len() > a.scroll + ASK_LINES {
            // (how far through it: a swipe moves on by a line less than what's shown)
            let step = ASK_LINES - 1;
            let words = alloc::format!("{} ({} of {})", if a.read { "swipe up for more" } else { "swipe up to read the rest" }, a.scroll / step + 1, (a.lines.len() - ASK_LINES).div_ceil(step) + 1);
            text(t, &SMALL, &words, 240, 314, HorizontalAlignment::Center, AMBER);
        }
        let held = a.pressed();
        if vis(ASK_BTN_Y - BTN_H / 2, ASK_BTN_Y + BTN_H / 2) {
            for (i, label) in if a.run && !a.local { ["Cancel", "Run"] } else { ["Deny", "Allow"] }.into_iter().enumerate() {
                if i == 1 && a.part {
                    text(t, &SMALL, "Allow it", ASK_BTN_X[i], ASK_BTN_Y - 12, HorizontalAlignment::Center, AMBER);
                    text(t, &SMALL, "in the app", ASK_BTN_X[i], ASK_BTN_Y + 12, HorizontalAlignment::Center, AMBER);
                    continue;
                }
                let ready = i == 0 || a.read;
                let r = Rectangle::with_center(Point::new(ASK_BTN_X[i], ASK_BTN_Y), Size::new(ASK_BTN_W as u32, 64));
                let fill = if held == Some(i) && ready { BTN_DOWN } else if i == 1 && ready { GREEN } else if i == 0 && a.local { NO } else { BTN };
                let _ = RoundedRectangle::with_equal_corners(r, Size::new(18, 18)).into_styled(PrimitiveStyle::with_fill(fill)).draw(t);
                let col = if !ready { FAINT } else if fill == GREEN { BG } else { FG };
                text(t, &LABEL, label, ASK_BTN_X[i], ASK_BTN_Y, HorizontalAlignment::Center, col);
            }
        }
        if vis(ASK_PC_Y - 14, ASK_PC_Y + 14) && !a.run {
            text(t, &SMALL, "Answer on the PC", 240, ASK_PC_Y, HorizontalAlignment::Center, if held == Some(2) { FG } else { DIM });
        }
    }

    /// One AI's answer, or what they agree on: swipe across for the next.
    fn draw_all(&self, t: &mut Strip, c: &Card, a: &AllPage, vis: impl Fn(i32, i32) -> bool + Copy) {
        if vis(40, 84) {
            let mut x = ALL_X;
            if !a.ai.is_empty() {
                badge(t, &a.ai, x + 17, 62, true);
                x += 46;
            }
            text(t, &LABEL, &a.head, x, 62, HorizontalAlignment::Left, FG);
            if a.of > 1 {
                let n = alloc::format!("{} of {}", a.at + 1, a.of);
                text(t, &SMALL, &n, W - ALL_X, 63, HorizontalAlignment::Right, DIM);
            }
        }
        for (k, l) in c.lines.iter().skip(c.scroll).take(ALL_LINES).enumerate() {
            let y = ALL_Y0 + k as i32 * LINE_H + LINE_H / 2;
            if vis(y - LINE_H / 2, y + LINE_H / 2) {
                text(t, &BODY, l, ALL_X, y, HorizontalAlignment::Left, FG);
            }
        }
        if vis(350, 376) && c.lines.len() > c.scroll + ALL_LINES {
            text(t, &SMALL, "swipe up for more", 240, 364, HorizontalAlignment::Center, FAINT);
        }
        let n = a.buttons();
        if n > 0 && vis(ALL_BTN_Y - ALL_BTN_H / 2, ALL_BTN_Y + ALL_BTN_H / 2) {
            for (x, l) in ALL_BTN_X[n - 1].into_iter().zip(["Hear It", "Carry On"]).take(n) {
                let r = Rectangle::with_center(Point::new(x, ALL_BTN_Y), Size::new(ALL_BTN_W as u32, ALL_BTN_H as u32));
                let _ = RoundedRectangle::with_equal_corners(r, Size::new(24, 24)).into_styled(PrimitiveStyle::with_fill(BTN)).draw(t);
                text(t, &LABEL, l, x, ALL_BTN_Y, HorizontalAlignment::Center, FG);
            }
        }
        if a.of > 1 && vis(440, 458) {
            for k in 0..a.of {
                let x = 240 + (k as i32 * 2 - (a.of as i32 - 1)) * 11;
                let _ = Circle::with_center(Point::new(x, 449), 10).into_styled(PrimitiveStyle::with_fill(if k == a.at { FG } else { FAINT })).draw(t);
            }
        }
    }

    fn draw_card(&self, t: &mut Strip, c: &Card, vis: impl Fn(i32, i32) -> bool + Copy) {
        if let Some(a) = &c.all {
            return self.draw_all(t, c, a, vis);
        }
        let (head, col) = match c.kind {
            MsgKind::Reply => (self.ai_name.as_str(), ACCENT),
            MsgKind::Toast => ("Done", GREEN),
            MsgKind::Note => ("Reminder", AMBER),
            MsgKind::Code => ("Sign-In Code", ACCENT),
            MsgKind::Message => ("Message", ACCENT),
            MsgKind::Step(..) => ("Routine", ACCENT),
            MsgKind::Error => ("Problem", RED),
        };
        if vis(50, 90) {
            match self.in_group.as_deref().filter(|_| c.kind == MsgKind::Reply) {
                // (in a task group: whose answer, and which group it's for)
                Some(g) => {
                    let line = fit(&LABEL, &alloc::format!("{head} \u{b7} {g}"), 280);
                    let w = width(&LABEL, &line);
                    badge(t, asker(head), 240 - w / 2 - 4, 72, true);
                    text(t, &LABEL, &line, 240 + 22, 72, HorizontalAlignment::Center, col);
                }
                None => text(t, &LABEL, head, 240, 72, HorizontalAlignment::Center, col),
            }
        }
        for (k, l) in c.lines.iter().skip(c.scroll).take(CARD_LINES).enumerate() {
            let y = CARD_Y0 + k as i32 * LINE_H + LINE_H / 2;
            if vis(y - LINE_H / 2, y + LINE_H / 2) {
                text(t, &BODY, l, CARD_X0, y, HorizontalAlignment::Left, FG);
            }
        }
        if let MsgKind::Step(n, of) = c.kind {
            if vis(360, 376) {
                for (w, col) in [(320, BTN), (320 * n.min(of) as u32 / of.max(1) as u32, ACCENT)] {
                    let bar = Rectangle::new(Point::new(80, 362), Size::new(w, 12));
                    let _ = RoundedRectangle::with_equal_corners(bar, Size::new(6, 6)).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
                }
            }
        }
        if vis(400, 440) {
            let more = c.lines.len() > c.scroll + CARD_LINES;
            if self.followup && self.listening.is_some() {
                // listening for a follow-up: three dots that swell with your voice
                let l = self.mic_level as i32;
                for k in 0..3 {
                    let r = 5 + l * 5 / 1000 + if l < 60 && (self.drawn_at / 300) % 3 == k as u64 { 2 } else { 0 };
                    let _ = Circle::with_center(Point::new(156 + k * 24, 420), (r * 2) as u32).into_styled(PrimitiveStyle::with_fill(ACCENT)).draw(t);
                }
                text(t, &SMALL, "listening...", 226, 420, HorizontalAlignment::Left, DIM);
                return;
            }
            let hint = if more {
                "swipe up for more"
            } else if c.kind == MsgKind::Reply {
                "hold to reply, tap to close"
            } else {
                "tap to close"
            };
            text(t, &SMALL, hint, 240, 420, HorizontalAlignment::Center, FAINT);
        }
    }
}

/// The song, artist and album in one line, and how wide that is.
/// Rows the meeting sign takes at the top, and it or the focus ring at the bottom.
const SIGN_TOP: i32 = ROWS as i32 * 7;
const SIGN_BOTTOM: i32 = ROWS as i32 * 8;
/// How wide a strip of the ring is beside the face.
const RING_SIDE: u16 = 28;

/// The task group's pill: its middle, and the rows it takes at the top. (The same place as Meeting Mode's sign, a little higher.)
const MARK_MID: i32 = 56;
pub const MARK_ROWS: i32 = ROWS as i32 * 5;
const MARK_BG: Rgb565 = Rgb565::new(5, 11, 7);
/// How long the name is up, and how often it comes back.
const MARK_MS: u64 = 6000;
const MARK_EVERY: u64 = 600_000;
/// The border's: the rows with its corners in them, and how wide the corners are in the last two strips.
const EDGE_ROWS: i32 = ROWS as i32 * 2;
const EDGE_CORNER: u16 = 56;

/// A ring just inside the screen's edge, clockwise from the top, showing how much is left.
fn ring(t: &mut Strip, left: u32, total: u32, col: Rgb565) {
    const NEAR: i32 = 17;
    const FAR: i32 = 480 - NEAR;
    const R: f32 = 56.0;
    const STEP: i32 = 4;
    let (a, b) = (NEAR + R as i32, FAR - R as i32);
    // once round to count the dots, once to draw them
    let mut lit = 0u32;
    for pass in 0..2 {
        let mut i = 0u32;
        let mut dot = |t: &mut Strip, x: i32, y: i32| {
            // (hundreds of dots for each of thirty strips: only those in this one)
            if pass == 1 && t.holds(y - 6, y + 6) {
                let c = if i < lit { col } else { FAINT };
                let _ = Circle::with_center(Point::new(x, y), 10).into_styled(PrimitiveStyle::with_fill(c)).draw(t);
            }
            i += 1;
        };
        // a corner: sixteen steps of a quarter turn from (dx, dy)
        let corner = |t: &mut Strip, dot: &mut dyn FnMut(&mut Strip, i32, i32), cx: i32, cy: i32, mut dx: f32, mut dy: f32| {
            const C: f32 = 0.995_184_7;
            const S: f32 = 0.098_017_14;
            for _ in 0..16 {
                dot(t, cx + dx as i32, cy + dy as i32);
                (dx, dy) = (dx * C - dy * S, dx * S + dy * C);
            }
        };
        (240..b).step_by(STEP as usize).for_each(|x| dot(t, x, NEAR));
        corner(t, &mut dot, b, a, 0.0, -R);
        (a..b).step_by(STEP as usize).for_each(|y| dot(t, FAR, y));
        corner(t, &mut dot, b, b, R, 0.0);
        (a + 1..=b).rev().step_by(STEP as usize).for_each(|x| dot(t, x, FAR));
        corner(t, &mut dot, a, b, 0.0, R);
        (a + 1..=b).rev().step_by(STEP as usize).for_each(|y| dot(t, NEAR, y));
        corner(t, &mut dot, a, a, -R, 0.0);
        (a..240).step_by(STEP as usize).for_each(|x| dot(t, x, NEAR));
        if pass == 0 {
            lit = (i as u64 * left as u64 / total.max(1) as u64) as u32;
        }
    }
}

fn marquee_line(s: &Shared) -> Option<(String, i32)> {
    let np = s.np.as_ref()?;
    let mut line = np.song.clone();
    if !np.artist.is_empty() {
        line.push_str("  -  ");
        line.push_str(&np.artist);
    }
    if !np.album.is_empty() {
        line.push_str("  -  ");
        line.push_str(&np.album);
    }
    if !np.playing {
        line.insert_str(0, "Paused:  ");
    }
    let w = width(&LABEL, &line);
    Some((line, w))
}

/// Somebody else's eyes, in their colour, `h` high, with their middle at (x, y).
fn small_eyes(t: &mut Strip, x: i32, y: i32, h: i32, eye: i32, theme: u8) {
    let c = if eye < 0 { [0xF6F6F8, 0xFFBA38, 0xF6F6F8][theme.min(2) as usize] } else { eye };
    let col = Rgb565::new((c >> 19 & 31) as u8, (c >> 10 & 63) as u8, (c >> 3 & 31) as u8);
    let wide = h * 2 / 3;
    // (they lean, as at rest; a plain style's stand up)
    let lean = if theme == 2 { h / 10 } else { 0 };
    for side in [-1, 1] {
        // an oval: rounds down the middle of it, smaller towards the ends
        for u in -6..=6 {
            let d = wide * (100 - u * u) / 100;
            let c = Point::new(x + side * h * 7 / 12 - u * lean / 6, y + u * (h - wide * 64 / 100) / 12);
            let _ = Circle::with_center(c, d as u32).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
        }
    }
}
/// The rows of the Task Groups page, and the middle of End Group's button.
const GROUP_Y0: i32 = 152;
const GROUP_STEP: i32 = 76;
const GROUP_H: i32 = 66;
const GROUP_ROWS: usize = 4;
const GROUP_END: i32 = 364;

/// A rounded bar in the middle of the screen.
fn pill(t: &mut Strip, y: i32, w: i32, h: i32, fill: Rgb565) {
    let r = Rectangle::with_center(Point::new(240, y), Size::new(w as u32, h as u32));
    let _ = RoundedRectangle::with_equal_corners(r, Size::new(h as u32 / 2, h as u32 / 2)).into_styled(PrimitiveStyle::with_fill(fill)).draw(t);
}

/// The app's purple, for what's picked and for where a page came from.
const PURPLE: Rgb565 = Rgb565::new(10, 14, 26);
const CAME_Y: i32 = 88;
/// What's announced in the bot's own letters, for the scroll; None: it's too long for that.
fn scroll_words(words: &str) -> Option<crate::face::postpen::Words> {
    const WIDE: i32 = 372;
    let t = font_safe(words);
    let (mut lines, mut big) = (wrap_with(&TITLE, &t, WIDE), true);
    if lines.len() > 2 {
        (lines, big) = (wrap_with(&BODY, &t, WIDE), false);
    }
    let step = if big { 40 } else { LINE_H };
    let fits = lines.len() <= if big { 2 } else { 4 } && lines.iter().all(|l| width(if big { &TITLE } else { &BODY }, l) <= WIDE);
    fits.then(|| {
        mask(WIDE, lines.len() as i32 * step, |t| {
            for (i, l) in lines.iter().enumerate() {
                text(t, if big { &TITLE } else { &BODY }, l, WIDE / 2, i as i32 * step + step / 2, HorizontalAlignment::Center, FG);
            }
        })
    })
}
fn draw_letter(t: &mut Strip, m: &Letter, now: u64, vis: impl Fn(i32, i32) -> bool + Copy) {
    let [head, line, wave, sub, _] = m.places();
    if m.m.kind == "alert" && now / 500 % 2 == 0 {
        ring(t, 1, 1, AMBER);
    }
    if vis(head - 16, head + 16) {
        let mark = match m.m.kind.as_str() {
            "alert" => 1,
            "rec" => 2,
            _ => 0,
        };
        let words = fit(&LABEL, &font_safe(&m.m.head), if mark == 0 { 410 } else { 370 });
        let x0 = 240 - (width(&LABEL, &words) + if mark == 0 { 0 } else { 30 }) / 2;
        if mark == 1 {
            let _ = Triangle::new(Point::new(x0 + 10, head - 11), Point::new(x0 - 1, head + 9), Point::new(x0 + 21, head + 9)).into_styled(PrimitiveStyle::with_fill(VIOLET)).draw(t);
            let _ = Rectangle::new(Point::new(x0 + 9, head - 4), Size::new(3, 7)).into_styled(PrimitiveStyle::with_fill(BG)).draw(t);
            let _ = Rectangle::new(Point::new(x0 + 9, head + 5), Size::new(3, 3)).into_styled(PrimitiveStyle::with_fill(BG)).draw(t);
        } else if mark == 2 {
            let _ = Circle::with_center(Point::new(x0 + 10, head), 16).into_styled(PrimitiveStyle::with_fill(if m.rec.is_some() { RED } else { VIOLET })).draw(t);
        }
        text(t, &LABEL, &words, x0 + if mark == 0 { 0 } else { 30 }, head, HorizontalAlignment::Left, VIOLET);
    }
    for (k, l) in m.lines.iter().skip(m.scroll).take(MAIL_LINES).enumerate() {
        let y = line + k as i32 * m.step();
        if vis(y - m.step() / 2, y + m.step() / 2) {
            text(t, if m.big { &TITLE } else { &BODY }, l, 240, y, HorizontalAlignment::Center, FG);
        }
    }
    // more of it than fits: a mark at the side it's on
    if m.lines.len() > MAIL_LINES && vis(line, line + MAIL_LINES as i32 * m.step()) {
        let (all, h) = (m.lines.len() as i32, MAIL_LINES as i32 * m.step());
        let r = Rectangle::new(Point::new(450, line + h * m.scroll as i32 / all), Size::new(5, (h * MAIL_LINES as i32 / all) as u32));
        let _ = r.into_styled(PrimitiveStyle::with_fill(FAINT)).draw(t);
    }
    if m.wavy() && vis(wave - 34, wave + 34) {
        let bars: &[u8] = if m.m.kind == "rec" { &m.bars } else { &m.m.wave };
        for (i, b) in bars.iter().enumerate() {
            let h = 10 + *b as i32 * 56 / 100;
            let r = Rectangle::with_center(Point::new(240 - (bars.len() as i32 - 1) * 9 + i as i32 * 18, wave), Size::new(9, h as u32));
            let _ = RoundedRectangle::with_equal_corners(r, Size::new(4, 4)).into_styled(PrimitiveStyle::with_fill(VIOLET)).draw(t);
        }
    }
    if vis(sub - 14, sub + 14) {
        text(t, &BODY, &m.sub(now), 240, sub, HorizontalAlignment::Center, DIM);
    }
    let held = m.pressed();
    for (i, (_, label)) in m.m.btn.iter().enumerate() {
        let (x, y, w) = m.button(i);
        if !vis(y - MAIL_BTN_H / 2, y + MAIL_BTN_H / 2) {
            continue;
        }
        let r = Rectangle::with_center(Point::new(x, y), Size::new(w as u32, MAIL_BTN_H as u32));
        let half = MAIL_BTN_H as u32 / 2;
        let fill = if held == Some(i) { BTN_DOWN } else if m.m.btn[i].0 == "disconnect" { RED } else if i == 0 { PURPLE } else { BTN };
        let _ = RoundedRectangle::with_equal_corners(r, Size::new(half, half)).into_styled(PrimitiveStyle::with_fill(fill)).draw(t);
        let mark = m.mark(i);
        if let Some(k) = mark {
            icon(t, k, x - w / 2 + 28, y, FG);
        }
        text(t, &LABEL, &font_safe(label), x + if mark.is_some() { 15 } else { 0 }, y, HorizontalAlignment::Center, FG);
    }
}
fn draw_send_to(t: &mut Strip, p: &SendTo, s: &Shared, vis: impl Fn(i32, i32) -> bool + Copy) {
    let to = &s.links.to;
    if vis(40, 86) {
        text(t, &TITLE, "Send To", 240, 62, HorizontalAlignment::Center, FG);
    }
    let on = p.pressed(to.len());
    for (i, (_, name, side)) in to.iter().enumerate().skip(p.top).take(SEND_ROWS) {
        let y = SEND_Y0 + (i - p.top) as i32 * SEND_STEP;
        if !vis(y - SEND_H / 2, y + SEND_H / 2) {
            continue;
        }
        let r = Rectangle::with_center(Point::new(240, y), Size::new(SEND_W as u32, SEND_H as u32));
        let _ = RoundedRectangle::with_equal_corners(r, Size::new(24, 24)).into_styled(PrimitiveStyle::with_fill(if on == Some(i) { PURPLE } else { BTN })).draw(t);
        let (x0, x1) = (240 - SEND_W / 2 + 24, 240 + SEND_W / 2 - 24);
        let side = fit(&SMALL, side, 170);
        text(t, &SMALL, &side, x1, y, HorizontalAlignment::Right, DIM);
        text(t, &LABEL, &fit(&LABEL, name, x1 - x0 - width(&SMALL, &side) - 12), x0, y, HorizontalAlignment::Left, FG);
    }
    // more of them than fit: a dot for each four
    let pages = to.len().div_ceil(SEND_ROWS);
    if pages > 1 && vis(444, 460) {
        for i in 0..pages {
            let col = if i == p.top / SEND_ROWS { FG } else { FAINT };
            let _ = Circle::with_center(Point::new(240 - (pages as i32 - 1) * 11 + i as i32 * 22, 452), 10).into_styled(PrimitiveStyle::with_fill(col)).draw(t);
        }
    }
}

fn draw_knock(t: &mut Strip, words: &(bool, String, String), up: i32) {
    let (hard, title, line) = words;
    let (k, y) = (up as f32 / 100.0, KNOCK_Y + 26 + (100 - up) * 16 / 100);
    // a long one gets smaller letters
    let f = if width(&TITLE, title) <= W - 40 { &TITLE } else { &LABEL };
    text(t, f, &fit(f, title, W - 40), 240, y, HorizontalAlignment::Center, mix(BG, FG, k));
    text(t, &LABEL, &fit(&LABEL, line, W - 40), 240, y + 42, HorizontalAlignment::Center, mix(BG, if *hard { AMBER } else { VIOLET }, k));
}

const ASKED_MID: i32 = ASKED_Y + 36;
/// An AI's letter in its own colour: not anybody's logo. Quieter until it has answered.
fn badge(t: &mut Strip, ai: &str, x: i32, y: i32, on: bool) {
    let (l, col) = match ai {
        "claude" => ("C", Rgb565::new(28, 32, 11)),
        "gemini" => ("G", Rgb565::new(9, 35, 30)),
        "chatgpt" => ("O", Rgb565::new(5, 40, 15)),
        "ollama" => ("L", Rgb565::new(15, 19, 24)),
        _ => ("X", Rgb565::new(15, 31, 17)),
    };
    let r = Rectangle::with_center(Point::new(x, y), Size::new(34, 34));
    let _ = RoundedRectangle::with_equal_corners(r, Size::new(11, 11)).into_styled(PrimitiveStyle::with_fill(if on { col } else { mix(BG, col, 0.45) })).draw(t);
    text(t, &LABEL, l, x, y, HorizontalAlignment::Center, if on { FG } else { DIM });
}
/// The badge for an AI by its name.
pub fn asker(name: &str) -> &'static str {
    match name {
        "Claude" => "claude",
        "Gemini" => "gemini",
        "ChatGPT" => "chatgpt",
        "Grok" => "grok",
        _ => "ollama",
    }
}
/// Who has been asked, in the middle at `y`, and what they're doing.
/// "Tap to Stop", with those that have been asked over it.
const STOP_MID: i32 = ASKED_MID;
const STOP_Y: i32 = ASKED_Y - 48;
const ASKED_HIGH: i32 = STOP_Y + 22;
/// It has been thinking this long before a tap counts.
const STOP_AFTER_MS: u64 = 500;
fn draw_stop(t: &mut Strip) {
    const WORDS: &str = "Tap to Stop";
    pill(t, STOP_MID, width(&LABEL, WORDS) + 52, 52, Rgb565::new(28, 18, 9));
    text(t, &LABEL, WORDS, 240, STOP_MID, HorizontalAlignment::Center, FG);
}

fn draw_asked(t: &mut Strip, r: &Round, y: i32) {
    let what = if r.comparing { "Comparing" } else { "..." };
    let n = r.each.len() as i32;
    let x0 = 240 - (n * 46 + width(&LABEL, what)) / 2;
    for (k, s) in r.each.iter().enumerate() {
        badge(t, &s.ai, x0 + 17 + k as i32 * 46, y, r.comparing || s.text.is_some());
    }
    text(t, &LABEL, what, x0 + n * 46 + 4, y, HorizontalAlignment::Left, FG);
}

fn draw_marquee(t: &mut Strip, s: &Shared, line: &str, w: i32, now: u64) {
    let gap = 120;
    let cy = MARQUEE_Y + 22;
    let x0 = 70;
    if w <= W - x0 - 40 {
        // it fits: no need to scroll
        text(t, &LABEL, line, x0, cy, HorizontalAlignment::Left, DIM);
    } else {
        // 60 pixels a second, round and round
        let span = (w + gap) as u64;
        let off = (now / 16 % span) as i32;
        for k in 0..2 {
            text(t, &LABEL, line, x0 + 20 - off + k * (w + gap), cy, HorizontalAlignment::Left, DIM);
        }
        // the note stays put on the left, over a clear patch
        let patch = Rectangle::new(Point::new(0, MARQUEE_Y), Size::new(x0 as u32 + 10, (H - MARQUEE_Y) as u32));
        let _ = patch.into_styled(PrimitiveStyle::with_fill(BG)).draw(t);
    }
    icon(t, "music", 44, cy, if s.np.as_ref().is_some_and(|n| n.playing) { GREEN } else { DIM });
}

/// "just now", "5 min ago", "2 h ago"
fn ago(out: &mut String, ms: u64) {
    let m = ms / 60_000;
    if m < 1 {
        out.push_str("just now");
    } else if m < 60 {
        let _ = write!(out, "{} min ago", m);
    } else {
        let _ = write!(out, "{} h ago", m / 60);
    }
}

/// Shorten text with "..." until it fits in `max` px.
fn fit(f: &FontRenderer, s: &str, max: i32) -> String {
    if width(f, s) <= max {
        return String::from(s);
    }
    let mut out: String = String::from(s);
    while !out.is_empty() {
        out.pop();
        let mut c = String::from(out.trim_end());
        c.push_str("...");
        if width(f, &c) <= max {
            return c;
        }
    }
    String::from("...")
}

fn rate(out: &mut String, kbs: i32) {
    if kbs >= 1024 {
        let _ = write!(out, "{}.{} MB/s", kbs / 1024, kbs % 1024 * 10 / 1024);
    } else {
        let _ = write!(out, "{} KB/s", kbs);
    }
}

/// Split text into lines no wider than `max` px in the card font, breaking at spaces
/// (and inside words that are too long on their own). Newlines start a new line.
pub fn wrap(text: &str, max: i32) -> Vec<String> {
    wrap_with(&BODY, &font_safe(text), max)
}

/// The card fonts only hold Latin-1 characters, and a line stops drawing at the first one they lack.
/// Swap common typographic characters for plain ones; Japanese and Chinese are kept (drawn with the
/// Japanese font), and anything else unknown becomes '?'.
pub fn font_safe(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{2032}' => out.push('\''),
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{2033}' => out.push('"'),
            '\u{2013}' | '\u{2014}' | '\u{2212}' => out.push('-'),
            '\u{2026}' => out.push_str("..."),
            '\u{2022}' | '\u{2023}' | '\u{25cf}' => out.push('\u{b7}'),
            '\u{a0}' | '\u{2009}' | '\u{202f}' => out.push(' '),
            '\u{2192}' => out.push_str("->"),
            '\t' => out.push(' '),
            c if c == '\n' || (' '..='\u{ff}').contains(&c) || is_cjk(c) => out.push(c),
            c if c.is_control() => {}
            _ => out.push('?'),
        }
    }
    out
}

fn wrap_with(f: &FontRenderer, text: &str, max: i32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ').filter(|w| !w.is_empty()) {
            let mut cand = line.clone();
            if !cand.is_empty() {
                cand.push(' ');
            }
            cand.push_str(word);
            if width(f, &cand) <= max {
                line = cand;
                continue;
            }
            if !line.is_empty() {
                out.push(core::mem::take(&mut line));
            }
            // the word alone may still be too wide: cut it
            let mut part = String::new();
            for ch in word.chars() {
                part.push(ch);
                if width(f, &part) > max {
                    part.pop();
                    out.push(core::mem::take(&mut part));
                    part.push(ch);
                }
            }
            line = part;
        }
        out.push(line);
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out
}

// ------------------------------------------------------------------ gauges ---

/// "2 d 4 h", "1 h 38 min", "12 min" or "under a minute".
fn countdown(out: &mut String, secs: u32) {
    let (d, h, m) = (secs / 86_400, secs % 86_400 / 3600, secs % 3600 / 60);
    let _ = if d > 0 {
        write!(out, "{} d {} h", d, h)
    } else if h > 0 {
        write!(out, "{} h {} min", h, m)
    } else if m > 0 {
        write!(out, "{} min", m)
    } else {
        write!(out, "under a minute")
    };
}

/// A token count: "850", "12.3k", "1.2M".
fn tokens(out: &mut String, n: u64) {
    let _ = if n >= 1_000_000 {
        write!(out, "{}.{}M", n / 1_000_000, n % 1_000_000 / 100_000)
    } else if n >= 10_000 {
        write!(out, "{}k", n / 1000)
    } else if n >= 1000 {
        write!(out, "{}.{}k", n / 1000, n % 1000 / 100)
    } else {
        write!(out, "{}", n)
    };
}

/// A picture of the weather about `2 r` across: see Weather::kind.
fn weather_icon(t: &mut Strip, kind: u8, x: i32, y: i32, r: i32) {
    const CLOUD: Rgb565 = Rgb565::new(24, 50, 26);
    const DROP: Rgb565 = Rgb565::new(11, 40, 31);
    let dot = |t: &mut Strip, x: i32, y: i32, d: i32, c: Rgb565| {
        let _ = Circle::with_center(Point::new(x, y), d.max(1) as u32).into_styled(PrimitiveStyle::with_fill(c)).draw(t);
    };
    let sun = |t: &mut Strip, x: i32, y: i32, r: i32| {
        dot(t, x, y, r, AMBER);
        let thick = (r / 9).max(2) as u32;
        // eight rays, straight and slanting
        for (dx, dy) in [(10, 0), (7, 7), (0, 10), (-7, 7), (-10, 0), (-7, -7), (0, -10), (7, -7)] {
            let _ = Line::new(Point::new(x + dx * r * 72 / 1000, y + dy * r * 72 / 1000), Point::new(x + dx * r * 96 / 1000, y + dy * r * 96 / 1000)).into_styled(PrimitiveStyle::with_stroke(AMBER, thick)).draw(t);
        }
    };
    let cloud = |t: &mut Strip, x: i32, y: i32, r: i32, c: Rgb565| {
        dot(t, x - r * 48 / 100, y + r * 12 / 100, r * 76 / 100, c);
        dot(t, x + r * 2 / 100, y - r * 16 / 100, r * 108 / 100, c);
        dot(t, x + r * 54 / 100, y + r * 10 / 100, r * 80 / 100, c);
        let base = Rectangle::new(Point::new(x - r * 48 / 100, y), Size::new((r * 102 / 100) as u32, (r / 2) as u32));
        let _ = base.into_styled(PrimitiveStyle::with_fill(c)).draw(t);
    };
    match kind {
        0 => sun(t, x, y, r),
        7 => {
            dot(t, x, y, r * 140 / 100, FG);
            dot(t, x + r * 36 / 100, y - r * 24 / 100, r * 120 / 100, BG);
        }
        1 => {
            sun(t, x + r * 34 / 100, y - r * 30 / 100, r * 76 / 100);
            cloud(t, x - r * 8 / 100, y + r * 22 / 100, r * 84 / 100, CLOUD);
        }
        2 => cloud(t, x, y, r, CLOUD),
        6 => {
            for i in 0..4 {
                let w = [70, 96, 96, 60][i as usize] * r / 50;
                let h = (r / 5).max(3);
                let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(Point::new(x + [0, -4, 4, 0][i as usize] * r / 48, y + (2 * i - 3) * r / 4), Size::new(w as u32, h as u32)), Size::new(h as u32 / 2, h as u32 / 2)).into_styled(PrimitiveStyle::with_fill(CLOUD)).draw(t);
            }
        }
        _ => {
            cloud(t, x, y - r * 26 / 100, r * 94 / 100, CLOUD);
            let y1 = y + r * 40 / 100;
            if kind == 5 {
                let p = |a: i32, b: i32| Point::new(x + a * r / 100, y1 + b * r / 100);
                let _ = Triangle::new(p(8, -18), p(-26, 34), p(6, 28)).into_styled(PrimitiveStyle::with_fill(AMBER)).draw(t);
                let _ = Triangle::new(p(-8, 20), p(26, 16), p(-10, 70)).into_styled(PrimitiveStyle::with_fill(AMBER)).draw(t);
            } else {
                for i in -1..=1 {
                    let cx = x + i * r * 44 / 100;
                    if kind == 4 {
                        dot(t, cx, y1 + r * 14 / 100 + (i & 1) * r * 22 / 100, (r * 20 / 100).max(4), FG);
                    } else {
                        let _ = Line::new(Point::new(cx + r * 6 / 100, y1), Point::new(cx - r * 8 / 100, y1 + r * 40 / 100)).into_styled(PrimitiveStyle::with_stroke(DROP, (r / 8).max(3) as u32)).draw(t);
                    }
                }
            }
        }
    }
}

/// Text with arrows: the fonts have no arrow glyphs, so draw them as small triangles.
/// `s` uses U+2193 (down) and U+2191 (up) as markers.
fn text_arrows(t: &mut Strip, f: &FontRenderer, s: &str, cx: i32, y: i32, col: Rgb565) {
    // measure: each arrow takes 14 px
    let parts: Vec<&str> = s.split(['\u{2193}', '\u{2191}']).collect();
    let arrows: Vec<char> = s.chars().filter(|c| *c == '\u{2193}' || *c == '\u{2191}').collect();
    let total: i32 = parts.iter().map(|p| width(f, p)).sum::<i32>() + arrows.len() as i32 * 14;
    let mut x = cx - total / 2;
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            let down = arrows[i - 1] == '\u{2193}';
            let (a, b, c) = if down {
                (Point::new(x + 1, y - 4), Point::new(x + 13, y - 4), Point::new(x + 7, y + 5))
            } else {
                (Point::new(x + 1, y + 5), Point::new(x + 13, y + 5), Point::new(x + 7, y - 4))
            };
            let _ = Triangle::new(a, b, c).into_styled(PrimitiveStyle::with_fill(if down { ACCENT } else { AMBER })).draw(t);
            x += 14;
        }
        text(t, f, p, x, y, HorizontalAlignment::Left, col);
        x += width(f, p);
    }
}

// ------------------------------------------------------------------- icons ---

const ICONS: [&str; 39] = [
    "lock", "snip", "desk", "web", "restart", "power", "sum", "info", "fix", "lang", "bug", "new", "play", "prev", "next", "mute", "vol-", "vol+",
    "mic", "timer", "clip", "screen", "dark", "audio", "music", "stop", "folder", "tasks", "swap", "emoji", "ai", "look", "left", "right", "gear",
    "heart", "shuffle", "repeat", "search",
];

fn icon_known(name: &str) -> bool {
    ICONS.contains(&name)
}

/// Simple line icons, about 30 px across, centred on (x, y).
fn icon(t: &mut Strip, name: &str, x: i32, y: i32, col: Rgb565) {
    let st = PrimitiveStyle::with_stroke(col, 3);
    let fill = PrimitiveStyle::with_fill(col);
    let p = |dx: i32, dy: i32| Point::new(x + dx, y + dy);
    let line = |t: &mut Strip, a: Point, b: Point| {
        let _ = Line::new(a, b).into_styled(st).draw(t);
    };
    match name {
        "lock" => {
            let _ = Arc::with_center(p(0, -4), 18, Angle::from_degrees(180.0), Angle::from_degrees(180.0)).into_styled(st).draw(t);
            line(t, p(-9, -4), p(-9, 2));
            line(t, p(9, -4), p(9, 2));
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, 7), Size::new(26, 18)), Size::new(4, 4)).into_styled(fill).draw(t);
        }
        "snip" => {
            let _ = Circle::with_center(p(-8, 9), 11).into_styled(st).draw(t);
            let _ = Circle::with_center(p(8, 9), 11).into_styled(st).draw(t);
            line(t, p(-5, 4), p(9, -14));
            line(t, p(5, 4), p(-9, -14));
        }
        "desk" => {
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, -3), Size::new(32, 21)), Size::new(3, 3)).into_styled(st).draw(t);
            line(t, p(0, 8), p(0, 12));
            line(t, p(-9, 13), p(9, 13));
        }
        "web" => {
            let _ = Circle::with_center(p(0, 0), 29).into_styled(st).draw(t);
            let _ = Ellipse::with_center(p(0, 0), Size::new(12, 29)).into_styled(PrimitiveStyle::with_stroke(col, 2)).draw(t);
            let _ = Line::new(p(-13, 0), p(13, 0)).into_styled(PrimitiveStyle::with_stroke(col, 2)).draw(t);
        }
        "restart" => {
            let _ = Arc::with_center(p(0, 0), 26, Angle::from_degrees(-40.0), Angle::from_degrees(290.0)).into_styled(st).draw(t);
            let _ = Triangle::new(p(4, -16), p(15, -12), p(7, -3)).into_styled(fill).draw(t);
        }
        "power" => {
            let _ = Arc::with_center(p(0, 2), 26, Angle::from_degrees(-55.0), Angle::from_degrees(290.0)).into_styled(st).draw(t);
            line(t, p(0, -14), p(0, 0));
        }
        "sum" => {
            line(t, p(-13, -9), p(13, -9));
            line(t, p(-13, -1), p(13, -1));
            line(t, p(-13, 7), p(4, 7));
            line(t, p(-13, 15), p(-2, 15));
        }
        "info" => {
            let _ = Circle::with_center(p(0, 0), 29).into_styled(st).draw(t);
            let _ = Circle::with_center(p(0, -7), 5).into_styled(fill).draw(t);
            line(t, p(0, -1), p(0, 8));
        }
        "fix" => {
            let _ = Line::new(p(-8, 8), p(9, -9)).into_styled(PrimitiveStyle::with_stroke(col, 7)).draw(t);
            let _ = Triangle::new(p(-14, 14), p(-12, 5), p(-5, 12)).into_styled(fill).draw(t);
            line(t, p(-2, 15), p(14, 15));
        }
        "lang" => {
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, -3), Size::new(30, 22)), Size::new(6, 6)).into_styled(st).draw(t);
            let _ = Triangle::new(p(-8, 7), p(0, 7), p(-9, 15)).into_styled(fill).draw(t);
            text(t, &SMALL, "Aa", x, y - 3, HorizontalAlignment::Center, col);
        }
        "bug" => {
            let _ = Ellipse::with_center(p(0, 3), Size::new(16, 22)).into_styled(fill).draw(t);
            let _ = Circle::with_center(p(0, -10), 9).into_styled(fill).draw(t);
            let thin = PrimitiveStyle::with_stroke(col, 2);
            for (a, b) in [((-7, -1), (-14, -5)), ((-8, 4), (-15, 4)), ((-7, 9), (-14, 14)), ((7, -1), (14, -5)), ((8, 4), (15, 4)), ((7, 9), (14, 14)), ((-2, -13), (-6, -17)), ((2, -13), (6, -17))] {
                let _ = Line::new(p(a.0, a.1), p(b.0, b.1)).into_styled(thin).draw(t);
            }
        }
        "new" => {
            let _ = Circle::with_center(p(0, 0), 29).into_styled(st).draw(t);
            line(t, p(-7, 0), p(7, 0));
            line(t, p(0, -7), p(0, 7));
        }
        "play" => {
            let _ = Triangle::new(p(-8, -12), p(-8, 12), p(12, 0)).into_styled(fill).draw(t);
        }
        "prev" | "next" => {
            let s = if name == "next" { 1 } else { -1 };
            let _ = Triangle::new(p(-10 * s, -10), p(-10 * s, 10), p(3 * s, 0)).into_styled(fill).draw(t);
            line(t, p(8 * s, -10), p(8 * s, 10));
        }
        "mic" => {
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, -6), Size::new(12, 20)), Size::new(6, 6)).into_styled(fill).draw(t);
            let _ = Arc::with_center(p(0, -2), 24, Angle::from_degrees(0.0), Angle::from_degrees(180.0)).into_styled(st).draw(t);
            line(t, p(0, 10), p(0, 15));
            line(t, p(-6, 15), p(6, 15));
        }
        "timer" => {
            let _ = Circle::with_center(p(0, 3), 26).into_styled(st).draw(t);
            line(t, p(-4, -14), p(4, -14));
            line(t, p(0, 3), p(0, -4));
            line(t, p(0, 3), p(5, 7));
        }
        "clip" => {
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, 2), Size::new(24, 28)), Size::new(3, 3)).into_styled(st).draw(t);
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, -12), Size::new(12, 7)), Size::new(2, 2)).into_styled(fill).draw(t);
            line(t, p(-5, 0), p(5, 0));
            line(t, p(-5, 7), p(5, 7));
        }
        "screen" | "dark" => {
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, -3), Size::new(32, 21)), Size::new(3, 3)).into_styled(st).draw(t);
            line(t, p(-9, 13), p(9, 13));
            if name == "dark" {
                // a screen crossed out
                line(t, p(-9, -10), p(9, 4));
            } else {
                let _ = Circle::with_center(p(0, -3), 9).into_styled(PrimitiveStyle::with_stroke(col, 2)).draw(t);
                let _ = Circle::with_center(p(0, -3), 3).into_styled(fill).draw(t);
            }
        }
        "audio" => {
            // headphones
            let _ = Arc::with_center(p(0, 2), 28, Angle::from_degrees(180.0), Angle::from_degrees(180.0)).into_styled(st).draw(t);
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(-12, 8), Size::new(7, 13)), Size::new(2, 2)).into_styled(fill).draw(t);
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(12, 8), Size::new(7, 13)), Size::new(2, 2)).into_styled(fill).draw(t);
        }
        "music" => {
            let _ = Ellipse::with_center(p(-8, 10), Size::new(11, 8)).into_styled(fill).draw(t);
            let _ = Ellipse::with_center(p(9, 7), Size::new(11, 8)).into_styled(fill).draw(t);
            line(t, p(-3, 10), p(-3, -12));
            line(t, p(14, 7), p(14, -15));
            let _ = Line::new(p(-3, -12), p(14, -15)).into_styled(PrimitiveStyle::with_stroke(col, 5)).draw(t);
        }
        "stop" => {
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, 0), Size::new(20, 20)), Size::new(3, 3)).into_styled(fill).draw(t);
        }
        "folder" => {
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(0, 3), Size::new(30, 20)), Size::new(3, 3)).into_styled(st).draw(t);
            let _ = RoundedRectangle::with_equal_corners(Rectangle::with_center(p(-8, -8), Size::new(12, 5)), Size::new(2, 2)).into_styled(fill).draw(t);
        }
        "tasks" => {
            for dy in [-9, 0, 9] {
                let _ = Rectangle::with_center(p(-11, dy), Size::new(5, 5)).into_styled(fill).draw(t);
                line(t, p(-5, dy), p(14, dy));
            }
        }
        "swap" => {
            line(t, p(-13, -6), p(11, -6));
            let _ = Triangle::new(p(8, -12), p(15, -6), p(8, 0)).into_styled(fill).draw(t);
            line(t, p(13, 6), p(-11, 6));
            let _ = Triangle::new(p(-8, 0), p(-15, 6), p(-8, 12)).into_styled(fill).draw(t);
        }
        "emoji" => {
            let _ = Circle::with_center(p(0, 0), 29).into_styled(st).draw(t);
            let _ = Circle::with_center(p(-5, -4), 4).into_styled(fill).draw(t);
            let _ = Circle::with_center(p(5, -4), 4).into_styled(fill).draw(t);
            let _ = Arc::with_center(p(0, 1), 16, Angle::from_degrees(20.0), Angle::from_degrees(140.0)).into_styled(PrimitiveStyle::with_stroke(col, 2)).draw(t);
        }
        "ai" => {
            // a four-point sparkle and a small one
            let _ = Triangle::new(p(-3, -14), p(3, -14), p(0, 14)).into_styled(fill).draw(t);
            let _ = Triangle::new(p(0, -16), p(-3, 0), p(3, 0)).into_styled(fill).draw(t);
            let _ = Triangle::new(p(0, 16), p(-3, 0), p(3, 0)).into_styled(fill).draw(t);
            let _ = Triangle::new(p(-14, 0), p(0, -3), p(0, 3)).into_styled(fill).draw(t);
            let _ = Triangle::new(p(14, 0), p(0, -3), p(0, 3)).into_styled(fill).draw(t);
            let _ = Circle::with_center(p(11, -11), 6).into_styled(fill).draw(t);
        }
        "look" => {
            let _ = Ellipse::with_center(p(0, 0), Size::new(32, 18)).into_styled(st).draw(t);
            let _ = Circle::with_center(p(0, 0), 9).into_styled(fill).draw(t);
        }
        "left" | "right" => {
            let s = if name == "right" { 1 } else { -1 };
            line(t, p(-12 * s, 0), p(10 * s, 0));
            let _ = Triangle::new(p(4 * s, -9), p(14 * s, 0), p(4 * s, 9)).into_styled(fill).draw(t);
        }
        "gear" => {
            let _ = Circle::with_center(p(0, 0), 22).into_styled(PrimitiveStyle::with_stroke(col, 4)).draw(t);
            for (dx, dy) in [(0, -14), (0, 14), (-14, 0), (14, 0), (-10, -10), (10, 10), (-10, 10), (10, -10)] {
                let _ = Rectangle::with_center(p(dx, dy), Size::new(6, 6)).into_styled(fill).draw(t);
            }
        }
        "heart" => {
            let _ = Circle::with_center(p(-6, -4), 15).into_styled(fill).draw(t);
            let _ = Circle::with_center(p(6, -4), 15).into_styled(fill).draw(t);
            let _ = Triangle::new(p(-13, 0), p(13, 0), p(0, 14)).into_styled(fill).draw(t);
        }
        "shuffle" => {
            line(t, p(-14, -8), p(-5, -8));
            line(t, p(-5, -8), p(5, 8));
            line(t, p(5, 8), p(10, 8));
            line(t, p(-14, 8), p(-5, 8));
            line(t, p(-5, 8), p(5, -8));
            line(t, p(5, -8), p(10, -8));
            let _ = Triangle::new(p(9, -13), p(16, -8), p(9, -3)).into_styled(fill).draw(t);
            let _ = Triangle::new(p(9, 3), p(16, 8), p(9, 13)).into_styled(fill).draw(t);
        }
        "repeat" => {
            line(t, p(-13, 2), p(-13, -6));
            line(t, p(-13, -6), p(9, -6));
            let _ = Triangle::new(p(8, -12), p(15, -6), p(8, 0)).into_styled(fill).draw(t);
            line(t, p(13, -2), p(13, 6));
            line(t, p(13, 6), p(-9, 6));
            let _ = Triangle::new(p(-8, 0), p(-15, 6), p(-8, 12)).into_styled(fill).draw(t);
        }
        "search" => {
            let _ = Circle::with_center(p(-4, -4), 20).into_styled(st).draw(t);
            let _ = Line::new(p(4, 4), p(13, 13)).into_styled(PrimitiveStyle::with_stroke(col, 5)).draw(t);
        }
        _ => {
            // speaker: mute, vol-, vol+
            let _ = Rectangle::with_center(p(-10, 0), Size::new(7, 10)).into_styled(fill).draw(t);
            let _ = Triangle::new(p(-8, 0), p(1, -11), p(1, 11)).into_styled(fill).draw(t);
            match name {
                "mute" => {
                    line(t, p(5, -5), p(14, 5));
                    line(t, p(5, 5), p(14, -5));
                }
                "vol-" => line(t, p(5, 0), p(14, 0)),
                _ => {
                    line(t, p(5, 0), p(15, 0));
                    line(t, p(10, -5), p(10, 5));
                }
            }
        }
    }
}
