//! The board's main loop without the board: pages, face, touches and settings, 60 times a second.
//! Follows deskbot-fw/src/main.rs; what's left out is hardware (battery, power chip, motion sensor,
//! screen sleep, wireless update).

use crate::grp::post as together;
use crate::prefs::Prefs;
use crate::gfx::Strip;
use crate::grp::update;
use crate::pics::{Pic, Tray};
use crate::{audio, face, link, net, ui};
use core::sync::atomic::Ordering::Relaxed;
use tiny_skia::Pixmap;

pub const W: usize = 480;

/// The face is worked out this many times finer than the bot's own pixels, so its curves are smooth.
pub(crate) const FINE: i32 = 8;
/// Lines the face is drawn with for each one on the screen.
const SUB: usize = 4;

/// The screen, at the size it's really shown.
pub struct Screen {
    pub pm: Pixmap,
    /// something changed since this was last cleared
    pub dirty: bool,
    /// the status bar over the face, drawn now and then and kept
    bar: Pixmap,
}
impl Screen {
    fn new(side: u32) -> Self {
        let n = side.max(16);
        let new = |h: u32| Pixmap::new(n, h.max(1)).expect("a picture for the screen");
        let mut pm = new(n);
        pm.fill(tiny_skia::Color::BLACK);
        Screen { pm, dirty: true, bar: new(n * ui::BAR_ROWS as u32 / W as u32) }
    }
    fn k(&self) -> f32 {
        self.pm.width() as f32 / W as f32
    }
}

/// One line of the face as the runs of colour it's made of.
#[derive(Default)]
struct Runs(Vec<(i32, i32, u16, f32)>);
impl face::Row for Runs {
    fn span(&mut self, x0: i32, x1: i32, col: u16) {
        if x1 <= x0 {
            return;
        }
        // side by side with the one before (the squares of a picture): no gap where they meet
        if let Some(l) = self.0.last_mut().filter(|l| l.3 == 1.0 && l.0 < x0 && (l.1 - x0).abs() <= 2) {
            if l.2 == col {
                l.1 = x1;
                return;
            }
            l.1 = x0 + (x1 - x0).min(3 * FINE);
        }
        self.0.push((x0, x1, col, 1.0));
    }
    fn veil(&mut self, x0: i32, x1: i32, col: u16, a: i32) {
        if x1 > x0 {
            self.0.push((x0, x1, col, a as f32 / 256.0));
        }
    }
}

/// Draw the face: every line of the screen is the average of a few finer ones, and each run of
/// colour covers its end pixels only as far as it reaches into them.
pub(crate) fn paint_face(f: &face::Face, s: &face::Still, pm: &mut Pixmap) {
    paint_all(f, s, pm, pm.width() as usize, (0, 0), None);
}
/// The same, with a card on its way up over it (as big as `pm`): from where the face says it starts, that's what's behind.
pub(crate) fn paint_over(f: &face::Face, s: &face::Still, pm: &mut Pixmap, card: Option<&Pixmap>) {
    paint_all(f, s, pm, pm.width() as usize, (0, 0), card);
}
/// Only the part of it from `at` on, of a face that's `whole` pixels wide: beyond its edges it's black.
pub(crate) fn paint_part(f: &face::Face, s: &face::Still, pm: &mut Pixmap, whole: usize, at: (i32, i32)) {
    paint_all(f, s, pm, whole, at, None);
}
/// The colour most of its two sides have.
pub(crate) fn side_colour(f: &face::Face, s: &face::Still) -> [u8; 3] {
    let mut l = vec![];
    let mut runs = Runs::default();
    for y in (0..face::H).step_by(8) {
        runs.0.clear();
        f.still_row::<FINE, _>(s, &mut runs, y * FINE);
        for x in [FINE, (face::W - 1) * FINE] {
            let c = runs.0.iter().rfind(|r| r.0 <= x && x < r.1 && r.3 >= 1.0).map_or((0, 0, 0), |r| crate::gfx::rgb(r.2));
            l.push([c.0, c.1, c.2]);
        }
    }
    l.sort_by_key(|c| c.iter().map(|v| *v as u32).sum::<u32>());
    l[l.len() / 2]
}
fn paint_all(f: &face::Face, s: &face::Still, pm: &mut Pixmap, whole: usize, at: (i32, i32), card: Option<&Pixmap>) {
    let card = card.filter(|c| c.width() == pm.width()).zip(s.card_from());
    let side = pm.width() as usize;
    let k = whole as f32 / (W as f32 * FINE as f32);
    let left = at.0 as f32;
    let step = 1.0 / k / SUB as f32;
    let mut runs = Runs::default();
    let mut line = vec![[0f32; 3]; side];
    let mut sum = vec![[0f32; 3]; side];
    for (y, out) in pm.data_mut().chunks_exact_mut(side * 4).enumerate() {
        let (mut lo, mut hi) = (side, 0);
        for i in 0..SUB {
            runs.0.clear();
            let line_at = (((y as i32 + at.1) as f32 * SUB as f32 + i as f32 + 0.5) * step).floor() as i32;
            if (0..face::H * FINE).contains(&line_at) {
                f.still_row::<FINE, _>(s, &mut runs, line_at);
            }
            let (mut a, mut b) = (side, 0);
            if let Some((card, top)) = card.filter(|c| line_at >= c.1 * FINE) {
                let from = ((line_at - top * FINE) as f32 / step / SUB as f32) as usize * side * 4;
                if let Some(px) = card.data().get(from..from + side * 4) {
                    for (l, p) in line.iter_mut().zip(px.chunks_exact(4)) {
                        *l = [p[0] as f32, p[1] as f32, p[2] as f32];
                    }
                    (a, b) = (0, side);
                }
            }
            for &(x0, x1, col, thick) in &runs.0 {
                let (x0, x1) = ((x0 as f32 * k - left).clamp(0.0, side as f32), (x1 as f32 * k - left).clamp(0.0, side as f32));
                if x1 <= x0 {
                    continue;
                }
                let c = crate::gfx::rgb(col);
                let c = [c.0 as f32, c.1 as f32, c.2 as f32];
                let (i0, i1) = (x0 as usize, x1 as usize);
                let mut blend = |x: usize, n: f32| {
                    let n = n * thick;
                    if let Some(p) = line.get_mut(x).filter(|_| n > 0.0) {
                        for (p, c) in p.iter_mut().zip(c) {
                            *p += (c - *p) * n;
                        }
                    }
                };
                if i0 == i1 {
                    blend(i0, x1 - x0);
                } else {
                    blend(i0, 1.0 - (x0 - i0 as f32));
                    blend(i1, x1 - i1 as f32);
                    if thick < 1.0 {
                        (i0 + 1..i1).for_each(|x| blend(x, 1.0));
                    } else {
                        line[i0 + 1..i1].fill(c);
                    }
                }
                a = a.min(i0);
                b = b.max((i1 + 1).min(side));
            }
            if b > a {
                for (s, l) in sum[a..b].iter_mut().zip(&mut line[a..b]) {
                    for (s, l) in s.iter_mut().zip(l.iter()) {
                        *s += *l;
                    }
                    *l = [0.0; 3];
                }
                (lo, hi) = (lo.min(a), hi.max(b));
            }
        }
        for p in out.chunks_exact_mut(4) {
            p.copy_from_slice(&[0, 0, 0, 255]);
        }
        if hi > lo {
            for (p, s) in out[lo * 4..hi * 4].chunks_exact_mut(4).zip(&mut sum[lo..hi]) {
                for (p, s) in p.iter_mut().zip(s.iter()) {
                    *p = (*s / SUB as f32 + 0.5) as u8;
                }
                *s = [0.0; 3];
            }
        }
    }
}

/// What the speech bubbles say.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Talk {
    /// your question
    pub you: Option<String>,
    /// the answer (or a message), None while it's being thought about
    pub text: Option<String>,
    pub problem: bool,
    /// how it's getting there, while there's no answer yet; opened out or just the latest
    pub steps: Vec<String>,
    pub thought: String,
    pub open: bool,
}

/// One question and its answer, for the conversation box.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Entry {
    /// what was made for it: pictures and documents
    pub made: Vec<crate::made::Made>,
    pub you: Option<String>,
    pub text: Option<String>,
    pub problem: bool,
    pub steps: Vec<String>,
    pub thought: String,
    /// the steps are opened out
    pub open: bool,
    /// the time of day it was asked
    pub at: String,
    pub began: u64,
    /// how long it took, once it's done
    pub took: Option<u64>,
    /// where it's kept in the chat history
    pub kept: Option<(u64, u64)>,
    /// several AIs were asked (Ask All AIs): what each said; and with an agreed answer, whether theirs are opened out
    pub all: Option<crate::model::Round>,
    pub each: bool,
    /// in a group: which Companion answers, and whether it's the question before again, for another of them
    pub who: Option<String>,
    pub follow: bool,
    /// and the others there it's from: they have the same AI, which was asked once
    pub with: Vec<String>,
    /// which AI it's from, shown under it
    pub by: Option<String>,
    /// it was for Intercom: not kept in the chat history
    pub apart: bool,
    /// it was stopped before it was done; it was tried twice before it went wrong
    pub stopped: bool,
    pub twice: bool,
    /// the pictures it was asked with, and who couldn't see them and was left out
    pub pics: Vec<Pic>,
    pub out: Vec<String>,
    /// no question at all: a line that says something about the chat itself
    pub aside: Option<String>,
}
/// The whole reply, where there's only one (for Hear It and Copy).
pub const WHOLE: u8 = 255;
impl Entry {
    /// One of several answers: 0 what they agree on, then each AI's. The bridge's name for it, and its words.
    pub fn answer(&self, n: u8) -> Option<(String, String)> {
        if n == WHOLE {
            return self.text.clone().filter(|_| !self.problem).map(|t| (String::new(), crate::bubble::plain(&t)));
        }
        let r = self.all.as_ref()?;
        match n {
            0 => r.agreed.as_ref().map(|(a, d, _)| ("agreed".into(), format!("{a}\n\nWhere They Differ: {d}"))),
            n => r.each.get(n as usize - 1).and_then(|s| Some((s.ai.clone(), s.text.clone()?))),
        }
    }
}
/// Who looks at the pictures, when the local model that would answer can't see them.
#[derive(Clone, PartialEq, Default, Debug)]
pub enum Look {
    #[default]
    Usual,
    /// this local model, from now on
    With(String),
    /// the main Companion's cloud AI, this once
    Cloud,
}
/// Send these ahead of a question, and say in it (`m`, all but its end) that they're with it.
fn with_pics(m: &mut String, l: &[Pic], how: &Look) {
    if l.is_empty() {
        return;
    }
    crate::pics::send(l);
    m.push_str(&format!(",\"pics\":[{}]", l.iter().map(|p| p.n.to_string()).collect::<Vec<_>>().join(",")));
    match how {
        Look::Usual => {}
        Look::With(name) => {
            m.push_str(",\"eyes\":");
            crate::json::push_str_lit(m, name);
        }
        Look::Cloud => m.push_str(",\"cloud\":true"),
    }
}
/// The pictures kept with an old question.
fn kept_pics(c: &crate::chats::Store, t: &crate::chats::Turn) -> Vec<Pic> {
    t.pics.iter().filter_map(|n| c.pic(n)).collect()
}
/// Questions kept in the conversation box.
const KEEP: usize = 60;

/// An answer comes as "\u{201c}the question\u{201d}", a blank line, then the answer.
fn split_quote(t: &str) -> (Option<&str>, &str) {
    t.strip_prefix('\u{201c}').and_then(|r| r.split_once("\u{201d}\n\n")).map(|(q, a)| (Some(q), a)).unwrap_or((None, t))
}

/// How long it stays after it was last needed, when it hides until it's called.
const LINGER: u64 = 12_000;

/// This version's number.
fn version() -> [u8; 3] {
    let mut v = env!("CARGO_PKG_VERSION").split('.').map(|x| x.parse().unwrap_or(0));
    [(); 3].map(|_| v.next().unwrap_or(0))
}

/// Where its window is, and what it's on, as the bridge is told when they're to show something together.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    pub here: update::live::Home,
    /// where the tray's icons are
    pub tray: (f32, f32),
    pub dpi: u32,
    pub area: (i32, i32, i32, i32),
    /// it's out, where it can be seen
    pub shown: bool,
}

/// The pill's words and state, and how bright its dot is.
type MarkLook = Option<(std::sync::Arc<crate::model::Mark>, i32)>;

pub struct Engine {
    ui: ui::Ui,
    pub(crate) face: face::Face,
    pub screen: Screen,
    pub prefs: Prefs,
    snap: crate::model::Shared,
    was_busy: bool,
    /// its own face is what's held, not a card or the bar's microphone: in a group, what's said then is for this one
    pub held_here: bool,
    /// a spoken question is on its way, and who answers it hasn't been said yet: it's for the one that's picked
    voiced: bool,
    seen_msg: u32,
    seen_mood: u32,
    seen_sky: u32,
    seen_party: u32,
    seen_news: u32,
    seen_play: u32,
    /// celebrating since: win.rs throws the confetti
    pub party: Option<u64>,
    /// it has popped, and been heard
    popped: bool,
    /// it has said hello
    greeted: bool,
    /// how far the words after a knock had come up when last drawn
    sign_at: u64,
    words_up: i32,
    cc_was: Option<net::CcState>,
    cc_nudge: u64,
    touching: bool,
    /// when the mouse button went down
    touched_at: u64,
    now: u64,
    np_was: bool,
    art_seen: u32,
    bar_drawn: u64,
    bar_was: bool,
    pub play: crate::play::Play,
    played: bool,
    /// the mouse pointer: from the middle of the window in window widths, and on the desktop
    pub pointer: Option<((f32, f32), (i32, i32))>,
    /// what the eyes are batting out of the open chat box, or into it (batted.rs); and what had been sent, and the card, before
    pub batted: Option<crate::batted::Batted>,
    box_was: (u32, u32),
    /// a card that's on its way up, drawn whole
    card: Option<Pixmap>,
    /// whether an animation may play now: with Windows' own switched off, and with something full screen (true: that counts)
    pub manners: fn(bool, bool) -> bool,
    /// a film has the chat box, so that nothing else moves in it; and whether the next announcement to the house, or urgent
    /// message, gets one
    pub film_on: bool,
    pub film_mail: [bool; 2],
    /// a Message Animation that it has together with those it's joined to
    joint: Option<together::On>,
    /// the face as it was last drawn
    still: Option<face::Still>,
    /// your question, for its bubble until the answer brings it along
    you: Option<String>,
    /// the conversation, and whether its last question is still being answered
    pub log: Vec<Entry>,
    /// what was cleared away last, until there's something new
    cleared: Vec<Entry>,
    /// every chat, for the history
    pub chats: crate::chats::Store,
    /// coding jobs: what there is, and what's open here; and when the open one's question came
    pub jobs: crate::jobs::Jobs,
    asked_job: u64,
    /// Pictures in Chat: those that wait for the question, how it's to be asked, and what's being typed with them, which can
    /// say who it's for; what the bridge was last asked about that, and when
    pub tray: Tray,
    pub look: Look,
    pub typed_so_far: String,
    /// what's typed now goes to a job
    pub job_words: bool,
    who_for: (String, u64),
    asking: bool,
    log_msg: (u32, u32),
    /// the conversation box is open: only the face is drawn, for its corner
    pub chat: bool,
    /// something is being typed
    typing_at: u64,
    /// Ask All is pressed and waits for the question; the last of their answers seen; and what's under the thinking face
    pub armed: bool,
    seen_all: u32,
    asked_up: Option<u32>,
    /// reading along with what's being typed
    reading: bool,
    /// how far along the field the next letter goes, 0..1
    pub caret: f32,
    /// when the answer in its bubble was last being written, spoken or looked at
    fresh: u64,
    /// hiding until it's called: showing until then
    awake: u64,
    /// an update to the app has been noticed, and when it was last drawn
    update_seen: bool,
    coming_drawn: u64,
    /// out of sight: nothing is drawn
    pub hidden: bool,
    told_volume: Option<(u8, bool)>,
    /// a typed question is waiting for its answer: messages seen when it was asked, and when to give up
    typed: Option<(u32, u64)>,
    /// an answer from the board is showing: which message, and when it goes away by itself
    boards: Option<(u32, u64)>,
    /// the other Companions, and which of them it's joined to
    pub team: crate::team::Team,
    /// the others' faces, for their cards in the group's chat box
    mates: std::collections::HashMap<String, Mate>,
    /// the faces of their own that they have, for the same cards
    mates_own: std::collections::HashMap<String, face::pixface::PixFace>,
    /// where a group's chats are kept; and its own conversation, put away while it's joined and has the shared box
    pub group_chats: std::path::PathBuf,
    /// which of those is in the box now, and the name of a task group that has just started here, until when it shows
    chats_at: Option<std::path::PathBuf>,
    pub named: Option<(String, u64)>,
    /// asked just before another chat took the box: the question, the chats it belongs to (None: its own), and where its
    /// answer has been kept there
    late: Option<Late>,
    /// the pictures that go with it
    asked_pics: Option<Vec<Pic>>,
    /// in a group's box: the one whose chat is looked at (None: everyone's), and its own last chat from before they joined
    pub only: Option<String>,
    pub before: Vec<Entry>,
    /// the one of the group that was told it's being talked to (1) or is thinking (2)
    marked: Option<(String, u8)>,
    /// when it last listened for a question itself
    listened: u64,
    own: Option<Own>,
    /// Linked Screens: a page that has come from a bot, for the chat box until it's kept or sent back
    pub came: Option<Came>,
    /// Intercom: the card that's up and the one that was answered here last, a voice note being recorded since then,
    /// something to say in passing and until when, when an alert sounds again, and the line on the face
    mail: crate::model::Mail,
    mail_done: u32,
    /// the one that has come in once, in the open chat box; and until when one that's only being tried is up
    came_in: u32,
    trying: u64,
    pub noting: Option<u64>,
    pub passing: String,
    passes: u64,
    alert_at: u64,
    /// the answer that's being read out by its Hear It button, since when, and whether it has been heard yet
    hearing: Option<(usize, u8, u64, bool)>,
    /// what the others in its group were last told: it's out of sight, and how many they are
    told_out: Option<(bool, usize)>,
    /// the others' own chats, while the history is up, and when they were read
    shelf: Vec<(String, String, Vec<crate::chats::Talked>)>,
    shelf_at: u64,
    loud: bool,
    mail_up: Option<u32>,
    label_up: bool,
    /// the task group's mark as it's drawn now (its border is the window's: see `Skin::tint`), and when to shake for it
    mark_look: MarkLook,
    pub tint: Option<(u8, u8, u8)>,
    pub nudge: Option<u64>,
    came_n: u32,
    /// it's to be kept here: shown once the box is shut
    keep: bool,
    seen_give: u32,
    /// the name under its eyes, as last drawn
    tagged: Option<(String, String, bool)>,
    /// what joined Companions do together: how it is (win.rs says how things are around the window first), and which mood
    /// that has put on the face
    pub grp: crate::grp::live::Live,
    pub around: crate::grp::live::Around,
    /// what they all show together for an update; how things are with the window for that; and where its middle is to be
    pub upd: update::live::Upd,
    /// those that have come for it, if this is the one that shows them
    pub guests: update::guests::Guests,
    /// or it's in the chat box they share
    pub inbox: update::inbox::InBox,
    pub spot: Spot,
    pub upd_mid: Option<(f32, f32)>,
    grp_mood: Option<face::Mood>,
    /// where the eyes of each look are in a screen that's 1 wide
    rests: std::cell::RefCell<Vec<((u8, i32, bool), [crate::acts::Eye; 2])>>,
    /// a job of Claude Code's has just gone well
    pub well_done: bool,
    /// everyone in the shared box looks straight ahead: their eyes are drawn by an animation meanwhile
    pub hold: bool,
}
/// A page that has come from another screen: where from, and its picture (`n` goes up when that changes).
pub struct Came {
    pub from: String,
    pub pm: Pixmap,
    pub n: u32,
    /// what it was drawn from, and in which second
    drawn: (u32, u64),
}
/// Another Companion's face, and the style and colour it was given.
struct Mate {
    face: face::Face,
    look: (u8, i32, bool),
    still: Option<face::Still>,
    pm: Pixmap,
}
/// A question that was asked in other chats than those in the box now, and is still being answered.
struct Late {
    you: String,
    at: Option<std::path::PathBuf>,
    /// the chat it was asked in (None: a new one), and where the answer is in it
    chat: Option<u64>,
    kept: Option<(u64, u64)>,
    /// who's answering, by name; and that's the next one of several, so the question is there already
    who: Option<String>,
    again: bool,
    /// it isn't kept in any chat (Intercom, a document)
    apart: bool,
    pics: Vec<Pic>,
}
struct Own {
    log: Vec<Entry>,
    cleared: Vec<Entry>,
    chats: crate::chats::Store,
}
/// A question and answer from the history, with when that was.
/// A chat of another Companion in the group, as it's called in the history here: its own number, with the Companion's in front.
fn others(id: &str, chat: u64) -> u64 {
    let n = id.bytes().fold(7u64, |n, b| (n * 131 + b as u64) % 65_521) + 1;
    n << 40 | chat & 0xFF_FFFF_FFFF
}
pub fn is_others(chat: u64) -> bool {
    chat >> 40 != 0
}
fn old(t: &crate::chats::Turn) -> Entry {
    use crate::chats;
    let (now, off) = (chats::now(), chats::offset());
    let at = format!("{} {}", chats::short(t.at, now, off), if chats::day(t.at, now, off) == "Today" { String::new() } else { chats::clock(t.at, off) }).trim().to_string();
    Entry { you: t.you.clone(), who: t.who.clone(), text: Some(t.text.clone()), at, ..Default::default() }
}
/// It pulls a face, or in a group the one it's about does.
fn feel(face: &mut face::Face, mates: &mut std::collections::HashMap<String, Mate>, who: &Option<String>, m: face::Mood, now: u64, ms: u64) {
    match who {
        Some(id) => if let Some(x) = mates.get_mut(id) {
            x.face.react(m, now, ms);
        },
        None => face.react(m, now, ms),
    }
}
/// The name under the eyes goes here on the bot's screen, when there are several Companions.
const TAG_Y: i32 = 396;
/// The line it stands on there, and how big it is on a screen drawn at `k`: never smaller than can be read.
const TAG_BASE: f32 = TAG_Y as f32 + 38.0;
fn tag_size(k: f32) -> f32 {
    (26.0 * k).max(11.5)
}

/// The AI's badge and the Companion's name, with a star for the main one.
fn name_tag(pm: &mut Pixmap, k: f32, name: &str, ai: &str, main: bool) {
    let s = tag_size(k);
    let ink = crate::bubble::paint(244, 245, 250, 255);
    let (badge, gap, star) = (s * 1.05, s * 0.4, if main { s * 1.1 } else { 0.0 });
    let room = pm.width() as f32 * 0.86 - badge - gap - star;
    let mut t = name.to_string();
    while t.chars().count() > 1 && crate::gfx::measure(&t, true, s) > room {
        t.pop();
    }
    let wide = crate::gfx::measure(&t, true, s);
    let x = (pm.width() as f32 - badge - gap - wide - star) / 2.0;
    let y = TAG_BASE * k;
    crate::chat::badge(pm, ai, x, y - badge * 0.8, badge);
    crate::gfx::words(&mut pm.as_mut(), &t, true, s, x + badge + gap, y, &ink);
    if main {
        crate::gfx::star(&mut pm.as_mut(), x + badge + gap + wide + s * 0.72, y - s * 0.36, s * 0.42, &ink);
    }
}
pub(crate) fn theme_of(n: u8) -> face::Theme {
    match n {
        0 => face::Theme::Classic,
        1 => face::Theme::Mecha,
        _ => face::Theme::Flow,
    }
}
pub(crate) fn rgb565(rgb: u32) -> u16 {
    let (r, g, b) = ((rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF);
    (((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)) as u16
}

impl Engine {
    pub fn new(prefs: Prefs) -> Engine {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_micros() as u32).unwrap_or(1);
        let mut f = face::Face::new(seed);
        f.set_theme(theme_of(prefs.theme));
        f.paper = false;
        f.eye_tint = prefs.eye.map(rgb565);
        f.upright = prefs.upright;
        audio::CUES_ON.store(prefs.cues, Relaxed);
        audio::SENS.store(prefs.sens, Relaxed);
        let mut u = ui::Ui::new();
        u.bubbles = true; // answers go in speech bubbles beside it
        u.no_power = true;
        let mut e = Engine {
            ui: u,
            face: f,
            screen: Screen::new(W as u32),
            prefs,
            snap: net::with(|s| s.clone()),
            was_busy: false,
            held_here: false,
            voiced: false,
            seen_msg: 0,
            seen_mood: 0,
            seen_sky: 0,
            seen_party: 0,
            seen_play: 0, seen_news: 0,
            party: None,
            popped: false,
            greeted: false,
            sign_at: 0, words_up: 0,
            cc_was: None,
            cc_nudge: 0,
            touching: false,
            touched_at: 0,
            now: 0,
            np_was: false,
            batted: None,
            box_was: (0, 0),
            card: None,
            manners: |_, _| true,
            film_on: false,
            film_mail: [false; 2],
            joint: None,
            art_seen: 0,
            bar_drawn: 0,
            bar_was: false,
            play: Default::default(),
            played: false,
            pointer: None,
            still: None,
            you: None,
            log: vec![],
            cleared: vec![], chats: Default::default(), tray: Default::default(), look: Look::Usual, typed_so_far: String::new(), job_words: false, who_for: Default::default(),
            asking: false,
            log_msg: (0, 0),
            chat: false,
            typing_at: 0,
            armed: false,
            seen_all: 0,
            asked_up: None,
            caret: 0.0,
            reading: false,
            fresh: 0,
            awake: LINGER,
            update_seen: false,
            coming_drawn: 0,
            hidden: false,
            told_volume: None,
            typed: None,
            boards: None,
            jobs: Default::default(), asked_job: 0, team: Default::default(), mates: Default::default(), mates_own: Default::default(), group_chats: Default::default(), chats_at: None, named: None, late: None, asked_pics: None, only: None, before: vec![], marked: None, listened: 0, own: None, came: None, mail: Default::default(), mail_done: 0, came_in: 0, trying: 0, noting: None, passing: String::new(), passes: 0, alert_at: 0, hearing: None, told_out: None, shelf: vec![], shelf_at: 0, loud: false, mail_up: None, label_up: false, mark_look: Default::default(), tint: None, nudge: None, came_n: 0, keep: false, seen_give: 0, tagged: None,
            grp: Default::default(), around: Default::default(), upd: Default::default(), guests: Default::default(), inbox: Default::default(), spot: Default::default(), upd_mid: None, grp_mood: None, rests: Default::default(), well_done: false, hold: false,
        };
        e.show_settings();
        e
    }

    /// How big the screen is shown, in real pixels: everything is drawn at that size.
    pub fn set_side(&mut self, side: usize) {
        if self.screen.pm.width() as usize != side {
            self.screen = Screen::new(side as u32);
            self.redraw();
        }
    }
    fn redraw(&mut self) {
        self.still = None;
        self.bar_drawn = 0;
        self.ui.invalidate();
        self.screen.dirty = true;
    }

    /// It listens with the board's microphone (when the board is there; if not, with this PC's).
    fn uses_bot(&self) -> bool {
        self.prefs.mic == "bot" && link::BOT_HERE.load(Relaxed)
    }

    /// Should it be on the screen now? Always, unless it hides until the wake word: then for as long
    /// as it's being used and a little after. Never hidden when nothing could call it back.
    pub fn wants_show(&self) -> bool {
        let heard = self.snap.wake_enabled && if self.uses_bot() { link::BOT_WAKE.load(Relaxed) } else { self.prefs.wake };
        // (one that's joined to others is there when the one with their box is)
        if let Some(m) = self.leader() {
            return !(m.tuck && link::OUT.load(Relaxed));
        }
        !self.prefs.tuck || !heard || self.now < self.awake
    }
    /// Come out, or stay out.
    pub fn stay(&mut self) {
        self.awake = self.now + LINGER;
    }

    /// The speech bubbles, if there's something to say.
    pub fn talk(&self) -> Option<Talk> {
        if let (Some(kind), Some((_, t))) = (self.ui.card_kind(), &self.snap.msg) {
            let (q, a) = if kind == net::MsgKind::Reply { split_quote(t) } else { (None, t.as_str()) };
            return Some(Talk { you: q.map(String::from), text: Some(a.to_string()), problem: kind == net::MsgKind::Error, ..Default::default() });
        }
        let waiting = self.typed.is_some() || self.ui.face_thinking() || (self.snap.busy && self.you.is_some());
        let e = self.log.last().filter(|_| self.asking).cloned().unwrap_or_default();
        let you = self.you.clone().or(e.you);
        (waiting && (you.is_some() || !e.steps.is_empty())).then_some(Talk { you, text: None, problem: false, steps: e.steps, thought: e.thought, open: e.open })
    }
    /// The bubble was clicked: put it away.
    pub fn close_talk(&mut self) {
        self.ui.close_card();
        self.you = None;
    }
    /// The bubble was clicked: a thought opens out (or folds up again), an answer is put away.
    pub fn click_talk(&mut self) {
        match self.talk() {
            Some(t) if t.text.is_none() => self.unfold(self.log.len().wrapping_sub(1)),
            _ => self.close_talk(),
        }
    }
    /// Show or hide the steps of one question.
    pub fn unfold(&mut self, i: usize) {
        if let Some(e) = self.log.get_mut(i) {
            e.open = !e.open;
        }
    }
    /// A key was pressed in the field: it looks at what you're typing.
    pub fn typing(&mut self) {
        self.typing_at = self.now.max(1);
        self.stay();
    }
    /// Studio mode is on.
    pub fn studio(&self) -> bool {
        self.snap.studio
    }
    /// Something was sent, or a card has come, with the chat box open: its eyes have their own way with that.
    fn bat(&mut self, now: u64) {
        let new = (self.snap.posted_n, self.letter().n);
        let was = std::mem::replace(&mut self.box_was, new);
        if new.1 == u32::MAX && now > self.trying {
            return self.answer_mail(new.1, "");
        }
        if !self.chat || self.hidden {
            self.batted = None;
            return;
        }
        if new.1 != 0 {
            self.came_in = new.1; // (it isn't to come in again on the small face)
        }
        let l = self.letter();
        if let Some(b) = &mut self.batted {
            b.tick(now);
            if b.done() {
                // (when there's none any more the bridge sends an empty one)
                let again = b.again && (l.n == 0 || l.kind.is_empty() && l.pill.is_empty());
                self.batted = None;
                if again {
                    self.trying = now + 20_000;
                    if self.mail_done == u32::MAX {
                        self.mail_done = 0;
                    }
                    // (only to try it: the bridge knows nothing of this card)
                    net::change(|s| {
                        // (a real one has come at this very moment)
                        if s.mail.n != 0 && !(s.mail.kind.is_empty() && s.mail.pill.is_empty()) {
                            return;
                        }
                        let mut film = s.posted.film.clone();
                        if let Some(f) = film.get_mut(1) {
                            *f = 0;
                        }
                        s.mail = crate::model::Mail { n: u32::MAX, kind: "message".into(), head: "MESSAGE \u{b7} JUST A TRY".into(), text: "Tea is ready!".into(), btn: vec![("done".into(), "Done".into())], film, ..Default::default() };
                    });
                }
            }
        }
        let filmed = self.film_on || match l.kind.as_str() {
            "announce" => self.film_mail[0],
            "alert" => self.film_mail[1],
            _ => false,
        };
        let read = |l: &[i32]| face::post::Film::read(l).filter(|f| f.boxed && (self.manners)(f.windows, f.full));
        let came = Some(&self.mail.film).filter(|_| !filmed && new.1 != 0 && new.1 != was.1).and_then(|f| read(f));
        let gone = Some(&self.snap.posted.film).filter(|_| !self.film_on && new.0 != was.0).and_then(|f| read(f));
        // (another card has come, without one: its words and buttons don't wait for the last one's to be over)
        if new.1 != 0 && new.1 != was.1 && came.is_none() {
            self.batted.take_if(|b| !b.sent);
        }
        let next = came.map(|f| (f, false)).or(gone.map(|f| (f, true))).and_then(|(f, sent)| crate::batted::Batted::new(&f, sent, now));
        if let Some(b) = next {
            // (in a box that several share, it goes to each of them)
            let b = b.among(self.team.hosting().map_or(1, |g| g.cells.len()));
            self.batted = Some(b);
            // (it's seen going, so it needn't be said)
            (self.snap.posted.film, self.snap.posted.text) = (vec![], String::new());
            let (n, pace) = b.sound();
            audio::cue_post(n, pace);
        }
    }
    #[cfg(test)]
    pub fn snap_mail(&self) -> &crate::model::Mail {
        &self.snap.mail
    }
    /// Intercom's card, unless it has been answered.
    pub fn letter(&self) -> crate::model::Mail {
        if self.mail.n == self.mail_done { Default::default() } else { self.mail.clone() }
    }
    /// A button on it was pressed; "" only puts it away.
    pub fn answer_mail(&mut self, n: u32, b: &str) {
        self.mail_done = n;
        if !b.is_empty() {
            audio::cue(audio::CUE_TICK);
            net::send(net::Cmd::Raw(serde_json::json!({"t": "ic", "n": n, "b": b}).to_string()));
        }
    }
    /// Say something in passing, at the bottom of the box.
    pub fn pass(&mut self, t: String) {
        (self.passing, self.passes) = (t, self.now + 6000);
    }
    /// Record a voice note for Intercom while the microphone is held.
    pub fn note(&mut self) {
        if self.ui.in_conversation() {
            return self.pass("Finish your question first".into());
        }
        // (an answer that's cut off here doesn't listen for the next question)
        self.ui.close_card();
        audio::hush();
        self.noting = Some(self.now);
        net::send(net::Cmd::Note(0));
        audio::HANDSFREE.store(false, Relaxed);
        audio::END_OF_SPEECH.store(false, Relaxed);
        audio::RECORDING.store(true, Relaxed);
        audio::cue(audio::CUE_LISTEN);
    }
    /// It was let go. True if there's something to send.
    pub fn note_done(&mut self, keep: bool) -> bool {
        let Some(t) = self.noting.take() else { return false };
        audio::RECORDING.store(false, Relaxed);
        let good = keep && self.now.saturating_sub(t) >= 500;
        net::send(net::Cmd::Note(if good { 1 } else { 2 }));
        if keep && !good {
            self.pass("Hold the microphone while you talk".into());
        }
        good
    }
    /// Listening, thinking or talking, in a word.
    pub fn state(&self) -> &'static str {
        if self.snap.link != net::Link::Online {
            "Looking for the app"
        } else if self.ui.listening() || self.noting.is_some() {
            "Listening"
        } else if audio::SPEAKING.load(Relaxed) {
            "Talking"
        } else if self.asking {
            if self.log.last().is_some_and(|e| e.text.is_some()) { "Writing" } else { "Thinking" }
        } else {
            "Ready"
        }
    }

    /// Something is being worked out or written, and Stop would end it.
    pub fn can_stop(&self) -> bool {
        self.asking && (self.snap.busy || self.typed.is_some())
    }
    /// Stop it. (The bridge says when it has.)
    pub fn stop(&mut self) {
        audio::hush();
        net::send(net::Cmd::Raw("{\"t\":\"stop\"}".into()));
    }
    /// It has stopped: what there was of the answer stays, and says so.
    fn stopped(&mut self) {
        (self.typed, self.you) = (None, None);
        if let Some(e) = self.log.last_mut().filter(|_| self.asking) {
            e.stopped = true;
            e.text.get_or_insert_default();
        }
        self.asking = false;
        self.ui.close_card();
    }
    /// The question of this entry (asked of everyone, it's with the first answer).
    pub fn question(&self, i: usize) -> Option<String> {
        self.log.get(..=i)?.iter().rev().find_map(|e| e.you.clone())
    }
    /// Ask it again, as it was asked.
    pub fn ask_again(&mut self, i: usize) {
        let Some(q) = self.question(i) else { return };
        if self.log[i].all.as_ref().is_some_and(|r| r.each.len() > 1) {
            self.arm(true);
        }
        let to = self.log[i].who.clone().filter(|w| self.team.hosting().is_some_and(|g| g.to != *w && g.cells.iter().any(|c| c.0 == *w)));
        self.ask_one(self.now, &q, to.as_deref(), &self.pics_of(i), Look::Usual);
    }
    /// The pictures question `i` was asked with.
    pub fn pics_of(&self, i: usize) -> Vec<Pic> {
        self.log.get(..=i).and_then(|l| l.iter().rev().find(|e| e.you.is_some())).map_or(vec![], |e| e.pics.clone())
    }
    /// The other Companions this question could go to instead: their ids and names.
    pub fn instead_of(&self, i: usize) -> Vec<(String, String)> {
        let was = self.log.get(i).and_then(|e| e.who.clone()).filter(|w| self.team.get(w).is_some()).unwrap_or(self.team.me.clone());
        self.team.list.iter().filter(|m| m.id != was).map(|m| (m.id.clone(), m.name.clone())).collect()
    }
    /// Ask Another: in the same group it's answered here, else in that one's own window.
    pub fn ask_another(&mut self, i: usize, id: &str) {
        let Some(q) = self.question(i) else { return };
        if self.team.hosting().is_some_and(|g| g.cells.iter().any(|c| c.0 == id)) {
            return self.ask_one(self.now, &q, Some(id), &self.pics_of(i), Look::Usual);
        }
        let mut m = serde_json::json!({"t": "ask", "text": q, "to": id}).to_string();
        m.pop();
        with_pics(&mut m, &self.pics_of(i), &Look::Usual);
        m.push('}');
        net::send(net::Cmd::Raw(m));
        let name = self.team.get(id).map_or(String::new(), |m| m.name.clone());
        self.pass(format!("{name} is answering that in its own window"));
    }
    /// The answer that's being read out: the one whose button was pressed, else the last.
    pub fn heard_now(&self) -> Option<(usize, u8)> {
        if let Some((i, n, ..)) = self.hearing {
            return Some((i, n));
        }
        let e = self.log.last().filter(|e| audio::SPEAKING.load(Relaxed) && e.text.as_ref().is_some_and(|t| !t.is_empty()))?;
        let n = match &e.all { None => WHOLE, Some(r) => u8::from(r.agreed.is_none()) };
        Some((self.log.len() - 1, n))
    }
    /// The speaker button: read the answers to typed questions out as well.
    pub fn speak_all(&mut self) {
        let mut s = link::ALL_SET.lock().unwrap();
        if !s.never {
            s.speak = !s.speak;
        }
        net::send(net::Cmd::Raw(format!("{{\"t\":\"speak_all\",\"on\":{}}}", s.speak)));
    }
    /// Quiet, whatever is being read out.
    pub fn hush(&mut self) {
        self.hearing = None;
        audio::hush();
        net::send(net::Cmd::Hush);
    }
    /// They've been put in this order in the chat box.
    pub fn put_order(&mut self, ids: Vec<String>) {
        net::send(net::Cmd::Raw(serde_json::json!({"t": "group", "do": "order", "ids": ids}).to_string()));
        let me = self.team.me.clone();
        if let Some(g) = self.team.groups.iter_mut().find(|g| g.host == me) {
            g.order = ids;
        }
    }
    /// The last question went to all of them (or the next one will): the main one leads.
    pub fn leading(&self) -> bool {
        self.team.hosting().is_some() && (self.armed || self.log.last().is_some_and(|e| e.all.as_ref().is_some_and(|r| r.each.len() > 1)))
    }

    fn entry(&mut self) -> &mut Entry {
        if !self.asking || self.log.is_empty() {
            self.asking = true;
            self.cleared.clear();
            let who = self.team.hosting().map(|g| g.to.clone());
            self.log.push(Entry { began: self.now, at: net::clock(), who, ..Default::default() });
            if self.log.len() > KEEP {
                self.log.remove(0);
                self.hearing = None;
            }
            self.in_view();
        }
        self.log.last_mut().unwrap()
    }
    /// One Companion's chat is being looked at and another is answering now: back to everyone's.
    fn in_view(&mut self) {
        if let (Some(o), Some(w)) = (&self.only, self.log.last().and_then(|e| e.who.as_ref())) {
            if o != w && !self.log.last().is_some_and(|e| e.with.contains(o)) {
                self.everyone();
            }
        }
    }
    pub fn everyone(&mut self) {
        self.only = None;
        self.before.clear();
    }
    /// One of the group was clicked: the next message goes to it, and its chat is shown. `again`: a second click shows
    /// everyone's again.
    pub fn pick(&mut self, id: &str, again: bool) {
        let Some(g) = self.team.hosting().filter(|g| g.cells.iter().any(|c| c.0 == id)) else { return };
        if g.to != id {
            net::send(net::Cmd::Raw(serde_json::json!({"t": "group", "do": "pick", "id": id}).to_string()));
        } else if again && self.only.as_deref() == Some(id) {
            return self.everyone();
        }
        let turns = if id == self.team.me {
            self.own.as_ref().and_then(|o| o.chats.all.first()).map_or(vec![], |c| c.turns.clone())
        } else {
            self.its_chats(id).into_iter().next().map_or(vec![], |c| c.turns)
        };
        self.before = turns[turns.len().saturating_sub(KEEP)..].iter().map(|t| Entry { who: Some(id.into()), ..old(t) }).collect();
        self.only = Some(id.into());
    }
    /// This one itself is spoken to, in the group whose box it has: what's asked next is for it, whoever was picked before.
    pub fn pick_me(&mut self) {
        let me = self.team.me.clone();
        if self.team.hosting().is_none_or(|g| g.to == me) {
            return;
        }
        net::send(net::Cmd::Raw("{\"t\":\"group\",\"do\":\"pick\"}".into()));
        // (the bridge says so too, in a moment: its mark doesn't wait for that)
        if let Some(g) = self.team.groups.iter_mut().find(|g| g.host == me) {
            g.to = me;
        }
    }
    /// A swipe has somewhere to go: another page, or a screen beside this one.
    pub fn has_pages(&self) -> bool {
        self.ui.page_count() > 1 || self.snap.links.left || self.snap.links.right
    }
    fn its_chats(&self, id: &str) -> Vec<crate::chats::Talked> {
        if !id.chars().all(|c| c.is_ascii_alphanumeric()) {
            return vec![];
        }
        let name = if id == "desk" { "deskbot_chats.json".into() } else { format!("deskbot_chats_{id}.json") };
        crate::chats::Store::peek(&self.group_chats.with_file_name(name))
    }
    /// The history is up (or not any more): in a group it has everyone's own chats too, read again now and then.
    pub fn look_around(&mut self, on: bool) {
        if !on || self.team.hosting().is_none() {
            (self.shelf, self.shelf_at) = (vec![], 0);
        } else if self.shelf_at == 0 || self.now.saturating_sub(self.shelf_at) > 5000 {
            self.shelf_at = self.now.max(1);
            self.shelf = self.team.cards().into_iter().map(|(m, _)| {
                let l = if m.id == self.team.me { self.own.as_ref().map_or(vec![], |o| o.chats.all.clone()) } else { self.its_chats(&m.id) };
                (m.id, m.name, l)
            }).collect();
        }
    }
    /// Another's chat, and whose it is.
    fn on_shelf(&self, chat: u64) -> Option<(&str, &str, &crate::chats::Talked)> {
        self.shelf.iter().find_map(|(id, name, l)| l.iter().find(|c| others(id, c.id) == chat).map(|c| (id.as_str(), name.as_str(), c)))
    }
    /// In a group, the one that's being spoken to or answers now, if that's another than this. `after`: also once it has.
    fn other(&self, after: bool) -> Option<String> {
        let g = self.team.hosting()?;
        let last = self.log.last().filter(|_| (self.asking || after) && !self.ui.listening() && !self.voiced).and_then(|e| e.who.clone());
        last.or(Some(g.to.clone())).filter(|i| *i != self.team.me && g.cells.iter().any(|c| c.0 == *i))
    }
    /// The one whose question or answer is in the speech bubble, if that's another one of its group.
    pub fn speaker(&self) -> Option<String> {
        self.other(true)
    }
    /// Something it was asked itself went wrong (a guest says only that: the rest is said by the one it goes with).
    pub fn own_trouble(&self) -> bool {
        self.listened > 0 && self.now.saturating_sub(self.listened) < 60_000 && self.ui.card_kind() == Some(net::MsgKind::Error)
    }
    /// Is this the answer to a question that belongs to other chats than those in the box? Then it's kept there.
    fn late_answer(&mut self, q: Option<&str>, a: &str) -> bool {
        let Some(mut l) = self.late.take_if(|l| q.is_some_and(|q| q == l.you)) else { return false };
        if l.apart {
            // (it's shown here, and kept nowhere)
            self.late = Some(l);
            return true;
        }
        if l.at == self.chats_at {
            // (it's back already)
            return false;
        }
        let now = crate::chats::now();
        let you = Some(l.you.as_str()).filter(|_| !l.again);
        let keep = (l.kept.is_none() && !l.pics.is_empty() && link::ALL_SET.lock().unwrap().keep).then(|| l.pics.iter().filter_map(|p| p.to_keep()).collect::<Vec<_>>());
        if let Some(f) = &l.at {
            // (a task group that has been deleted since has no chats any more)
            if self.has_chats(f) {
                let mut s = crate::chats::Store::load(f.clone());
                s.current = l.chat.filter(|id| s.get(*id).is_some());
                let kept = s.put(l.kept, you, l.who.as_deref(), a, now);
                if !l.pics.is_empty() {
                    s.with_pics(kept);
                }
                if let Some(p) = keep {
                    s.keep_pics(kept, &p);
                }
                (l.kept, l.chat) = (Some(kept), Some(kept.0));
                s.save();
            }
        } else if let Some(o) = &mut self.own {
            let kept = o.chats.put(l.kept, you, l.who.as_deref(), a, now);
            if !l.pics.is_empty() {
                o.chats.with_pics(kept);
            }
            if let Some(p) = keep {
                o.chats.keep_pics(kept, &p);
            }
            o.chats.save();
            match o.log.iter_mut().find(|e| e.kept == Some(kept)) {
                Some(e) => e.text = Some(a.into()),
                None => o.log.push(Entry { you: you.map(String::from), text: Some(a.into()), at: net::clock(), kept: Some(kept), pics: l.pics.clone(), ..Default::default() }),
            }
            l.kept = Some(kept);
        }
        self.late = Some(l); // (there may be more of it)
        true
    }
    /// The chats in this file are still wanted: it isn't a task group's that has been deleted.
    fn has_chats(&self, f: &std::path::Path) -> bool {
        let n = f.file_name().unwrap_or_default().to_string_lossy();
        let Some(n) = n.strip_prefix("deskbot_chats_task_") else { return true };
        self.team.tasks.iter().any(|t| n.strip_prefix(t.id.as_str()).is_some_and(|r| r.starts_with('_') || r.starts_with(".json")))
    }
    /// A question was asked.
    fn asked(&mut self, q: &str) {
        self.late.take_if(|l| l.you != q);
        if self.asking && self.log.last().is_some_and(|e| e.you.as_deref() == Some(q) && e.text.is_none()) {
            return; // the bridge saying what was just typed here
        }
        if self.log.last().is_some_and(|e| e.you.is_some() || e.follow) {
            self.asking = false; // the one before is over, whatever became of it
        }
        self.entry().you = Some(q.into());
        self.armed = false;
    }
    /// Ask All was pressed: the next question, typed or spoken, goes to all of them.
    pub fn arm(&mut self, on: bool) {
        self.armed = on;
        net::send(net::Cmd::Raw(format!("{{\"t\":\"all_next\",\"on\":{on}}}")));
    }
    /// The Compare Notes switch, by that button.
    pub fn compare(&mut self) {
        let mut s = link::ALL_SET.lock().unwrap();
        s.cmp = !s.cmp;
        net::send(net::Cmd::Raw(format!("{{\"t\":\"all_cmp\",\"on\":{}}}", s.cmp)));
    }
    /// Read one of several answers out, or carry on with the AI that gave it.
    pub fn hear_one(&mut self, i: usize, n: u8, carry: bool) {
        if n == WHOLE {
            let Some(t) = self.log.get(i).and_then(|e| e.text.clone()) else { return };
            audio::hush();
            net::send(net::Cmd::Raw(serde_json::json!({"t": "hear_it", "text": t}).to_string()));
            self.hearing = Some((i, n, self.now, false));
            return;
        }
        let Some((e, (what, _))) = self.log.get(i).and_then(|e| Some((e.all.as_ref()?.id, e.answer(n)?))) else { return };
        if audio::SPEAKING.load(Relaxed) {
            audio::hush();
        }
        net::send(net::Cmd::Raw(format!("{{\"t\":\"all_{}\",\"n\":{e},\"what\":\"{what}\"}}", if carry { "carry" } else { "hear" })));
        if !carry {
            self.hearing = Some((i, n, self.now, false));
        }
    }
    /// Show or hide each AI's own answer, under the one they agree on.
    pub fn show_each(&mut self, i: usize) {
        if let Some(e) = self.log.get_mut(i) {
            e.each = !e.each;
        }
    }
    /// Where this chat can be sent (Linked Screens).
    pub fn screens(&self) -> Vec<String> {
        self.snap.links.to.iter().map(|t| t.1.clone()).collect()
    }
    fn send_page(&self, page: &str, to: &str) {
        net::send(net::Cmd::Raw(self.snap.moving(page, to, net::ms())));
    }
    pub fn send_chat(&self, i: usize) {
        if let Some((id, ..)) = self.snap.links.to.get(i) {
            self.send_page("chat", id);
        }
    }
    /// A page from another screen is up on the small one.
    #[cfg(test)]
    pub fn visiting(&self) -> bool {
        self.ui.visiting()
    }
    #[cfg(test)]
    pub fn ui_for_test(&self) -> &crate::ui::Ui {
        &self.ui
    }
    /// The page that has come stays here, on the small screen.
    pub fn keep_page(&mut self) {
        self.came = None;
        self.keep = true;
    }
    pub fn send_back(&mut self) {
        if let Some(k) = self.ui.arrived() {
            self.send_page(&k.id(), "back");
        }
        self.came = None;
        self.ui.unwelcome(&self.snap);
    }
    /// Pages and conversations that come here from other screens, and being asked for what's here.
    fn linked(&mut self, now: u64) {
        if let Some((turns, pics)) = link::CHAT_IN.lock().unwrap().take() {
            self.everyone(); // (it's nobody's here in particular)
            // (what was asked on the bot may be here already)
            if turns.last().is_some_and(|t| self.log.last().and_then(|e| e.text.as_ref()) != Some(&t.1)) {
                self.log.clear();
                self.cleared.clear();
                self.asking = false;
                self.chats.current = None;
                for (you, text) in turns {
                    let kept = self.chats.put(None, Some(&you), None, &text, crate::chats::now());
                    if pics {
                        self.chats.with_pics(kept);
                    }
                    self.log.push(Entry { you: Some(you), text: Some(text), at: net::clock(), kept: Some(kept), ..Default::default() });
                }
            }
        }
        if self.keep && !self.chat {
            self.keep = false;
            self.ui.welcome(self.snap.guest.left, now);
            self.stay();
        }
        if self.snap.give_n != self.seen_give {
            self.seen_give = self.snap.give_n;
            let to = self.snap.give.clone();
            match self.ui.arrived().or(self.ui.kind().filter(|_| self.ui.visiting())) {
                Some(k) => {
                    self.send_page(&k.id(), &to);
                    self.came = None;
                    self.keep = false;
                    self.ui.home();
                    self.ui.unwelcome(&self.snap);
                }
                None => self.send_page("chat", &to),
            }
        }
        if self.ui.arrived().is_none() || self.keep {
            self.came = None;
            return;
        }
        let what = (self.snap.ver, now / 1000);
        if self.chat && self.came.as_ref().is_none_or(|c| c.drawn != what) {
            let Some(mut pm) = Pixmap::new(400, 400) else { return };
            pm.fill(tiny_skia::Color::BLACK);
            self.ui.draw_visit(&mut Strip::on(pm.as_mut(), 400.0 / W as f32), &self.snap, now);
            if self.came.as_ref().is_none_or(|c| c.pm != pm) {
                self.came_n += 1;
            }
            self.came = Some(Came { from: self.snap.guest.from.clone(), pm, n: self.came_n, drawn: what });
        }
    }
    /// Several AIs were asked: their answers go with the question as they come in.
    fn keep_all(&mut self) {
        if self.snap.all_n == self.seen_all {
            return;
        }
        self.seen_all = self.snap.all_n;
        let Some(r) = self.snap.all.clone() else { return };
        if let Some(e) = self.log.iter_mut().rev().find(|e| e.all.as_ref().is_some_and(|a| a.id == r.id)) {
            e.all = Some(r);
            return;
        }
        // (the question that's waiting may have been typed as "Ask all, ...": it stays as it was put)
        if !(self.asking && self.log.last().is_some_and(|e| e.you.is_some() && e.text.is_none() && e.all.is_none())) {
            self.asked(&r.ask);
        }
        self.armed = false;
        self.entry().all = Some(r);
    }
    /// Keep the conversation up with what has come in.
    fn keep_log(&mut self) {
        // Hear It is over once it has been heard, or nothing has come of it
        let speaking = audio::SPEAKING.load(Relaxed);
        if let Some((i, _, since, heard)) = &mut self.hearing {
            *heard |= speaking;
            if *i >= self.log.len() || !speaking && (*heard || self.now.saturating_sub(*since) > 20_000) {
                self.hearing = None;
            }
        }
        let over = link::STOPPED.swap(false, Relaxed);
        for m in std::mem::take(&mut *crate::made::NEW.lock().unwrap()) {
            self.entry().made.push(m);
        }
        for n in link::NOTES.lock().unwrap().drain(..).collect::<Vec<_>>() {
            match n {
                link::Note::Step(t) => {
                    // an action comes after the answer: it belongs with it
                    let e = if let (false, Some(e)) = (self.asking, self.log.last_mut()) && t.starts_with("Doing") { e } else { self.entry() };
                    // (how far a picture has got takes the place of how far it had)
                    if t.starts_with("Making your picture") && e.steps.last().is_some_and(|l| l.starts_with("Making your picture")) {
                        e.steps.pop();
                    }
                    e.steps.push(t);
                }
                link::Note::Thought(t) => self.entry().thought = t,
                link::Note::By(t) => self.entry().by = Some(t),
                link::Note::Who(id, again, with) => {
                    // the one before has answered
                    if again || self.log.last().is_some_and(|e| e.you.is_some() && e.text.is_some()) {
                        self.asking = false;
                    }
                    self.voiced = false;
                    if let Some(l) = &mut self.late {
                        // (the next one of several has an answer of its own)
                        l.who = self.team.get(&id).map(|m| m.name.clone());
                        if again {
                            (l.kept, l.again) = (None, true);
                            l.pics.clear(); // (they're with the first one's)
                        }
                    }
                    let e = self.entry();
                    (e.who, e.follow, e.with) = (Some(id), again, with);
                    self.in_view();
                }
            }
        }
        self.keep_all();
        let at = (self.snap.msg_n, self.snap.more_n);
        if at != self.log_msg {
            self.log_msg = at;
            match self.snap.msg.clone() {
                Some((net::MsgKind::Reply, t)) => {
                    let (q, a) = split_quote(&t);
                    let round = self.snap.all.as_ref().filter(|r| r.shown == Some(self.snap.msg_n)).map(|r| r.id);
                    if let Some(q) = q.filter(|q| round.is_none() && self.log.last().is_none_or(|e| e.you.as_deref() != Some(q) && !(e.follow && self.asking))) {
                        self.asked(q); // asked on the board
                    }
                    // (what it was asked before a task group took the box, or gave it back: kept with that, and only shown here)
                    let late = self.late_answer(q, a);
                    let now = self.now;
                    // (an answer that comes in late goes with its own question)
                    let its = round.and_then(|id| self.log.iter().position(|e| e.all.as_ref().is_some_and(|r| r.id == id)));
                    let e = match its {
                        Some(i) => &mut self.log[i],
                        None => self.entry(),
                    };
                    e.apart |= late;
                    e.text = Some(a.into());
                    e.took = Some(now.saturating_sub(e.began));
                    let (was, you, apart) = (e.kept, e.you.clone(), e.apart);
                    let (with, pics) = (e.with.clone(), e.pics.clone());
                    let who = e.who.clone().and_then(|w| self.team.get(&w)).map(|m| crate::team::and(std::iter::once(&m.id).chain(&with).filter_map(|i| self.team.get(i)).map(|m| m.name.clone()).collect()));
                    let kept = (!apart).then(|| self.chats.put(was, you.as_deref(), who.as_deref(), a, crate::chats::now()));
                    if let Some(at) = kept.filter(|_| !pics.is_empty()) {
                        self.chats.with_pics(at);
                    }
                    if let Some(at) = kept.filter(|_| was.is_none() && !pics.is_empty() && link::ALL_SET.lock().unwrap().keep) {
                        self.chats.keep_pics(at, &pics.iter().filter_map(|p| p.to_keep()).collect::<Vec<_>>());
                    }
                    let e = match its {
                        Some(i) => self.log.get_mut(i),
                        None => self.log.last_mut(),
                    };
                    if let Some(e) = e {
                        e.kept = kept;
                    }
                }
                Some((net::MsgKind::Error, t)) => {
                    let e = self.entry();
                    (e.text, e.problem, e.twice) = (Some(t), true, link::TWICE.load(Relaxed));
                    self.asking = false;
                }
                _ => {}
            }
        }
        if over {
            self.stopped();
        }
        if !self.snap.busy && self.typed.is_none() {
            (self.late, self.asked_pics) = (None, None);
        }
        if self.asking && !self.snap.busy && self.typed.is_none() && !self.ui.in_conversation() {
            self.asking = false;
            if self.log.last().is_some_and(|e| e.text.is_none()) {
                self.log.pop(); // it came to nothing
            }
        }
        if !self.asking {
            self.chats.save();
        }
    }

    /// The mouse is over the bubble: it's being read.
    pub fn reading(&mut self) {
        self.fresh = self.now;
        self.stay();
    }

    /// Put the settings on the bot's own Settings page.
    fn show_settings(&mut self) {
        self.ui.set_settings(ui::SettingsView { volume: self.prefs.volume, brightness: self.prefs.brightness, wake_word: self.prefs.wake, saved: true });
    }

    /// Volume on the Settings page: one step (the same 13 or so steps as on the board).
    fn volume_step(&mut self, d: i8) {
        self.prefs.volume = (self.prefs.volume as i16 + 8 * d as i16).clamp(0, 100) as u8;
        self.tell_volume();
        audio::cue(audio::CUE_TICK);
    }

    /// The bridge plays the desktop bot's sounds, so it has to know how loud.
    fn tell_volume(&mut self) {
        let online = self.snap.link == net::Link::Online;
        let volume = if self.loud { 100 } else { self.prefs.volume };
        if self.told_volume != Some((volume, online)) {
            self.told_volume = Some((volume, online));
            if online {
                net::send(net::Cmd::Raw(format!("{{\"t\":\"desk_volume\",\"pct\":{volume}}}")));
            }
        }
    }

    /// Settings changed in the app's Windows Companion tab.
    pub fn apply(&mut self, r: &link::Req) {
        let p = &mut self.prefs;
        p.size = r.size.unwrap_or(p.size);
        p.on_top = r.on_top.unwrap_or(p.on_top);
        p.wake = r.wake.unwrap_or(p.wake);
        p.volume = r.volume.unwrap_or(p.volume);
        p.motion = r.motion.unwrap_or(p.motion);
        p.follow = r.follow.unwrap_or(p.follow);
        p.own_look = r.own_look.unwrap_or(p.own_look);
        p.edge = r.edge.unwrap_or(p.edge);
        if let Some(u) = r.upright {
            (p.upright, self.face.upright) = (u, u);
        }
        p.follow_pointer = r.follow_pointer.unwrap_or(p.follow_pointer);
        p.playful = r.playful.unwrap_or(p.playful);
        for (k, v) in &r.anim {
            p.anim.set(k, *v);
        }
        for (k, l) in &r.anim_lists {
            p.anim.set_list(k, l.iter().map(String::as_str));
        }
        for (k, v) in &r.show {
            p.show.set(k, *v);
        }
        // switched on or off: show what it does, or stop
        self.play.switched(r.follow_pointer, r.playful);
        if let Some(m) = &r.mic {
            p.mic = m.clone();
        }
        p.noise = r.noise.unwrap_or(p.noise);
        p.noise_strength = r.noise_strength.unwrap_or(p.noise_strength);
        p.sens = r.sens.unwrap_or(p.sens);
        audio::SENS.store(p.sens, Relaxed);
        if let Some(a) = r.mic_test {
            audio::TEST_ASK.store(a, Relaxed);
        }
        if let Some(t) = r.tuck {
            p.tuck = t;
            if t {
                p.wake |= p.mic != "bot"; // something has to be listening for it to come back
            }
            self.awake = self.now + 6000;
        }
        if r.pop || r.show_play.is_some() || r.reset_place || r.size.is_some() || r.edge.is_some() || r.theme.is_some() || r.eye.is_some() || r.upright.is_some() || r.playful.is_some() || r.follow_pointer.is_some() {
            self.awake = self.now + LINGER; // to see what's being changed
        }
        if let Some(b) = r.brightness {
            p.brightness = b;
            self.screen.dirty = true;
        }
        if let Some(c) = r.cues {
            p.cues = c;
            audio::CUES_ON.store(c, Relaxed);
        }
        if self.prefs.own_look {
            self.look(r.theme, r.eye);
        }
    }
    fn look(&mut self, theme: Option<u8>, eye: Option<i32>) {
        if let Some(t) = theme.filter(|t| *t != self.prefs.theme) {
            self.prefs.theme = t.min(2);
            self.face.set_theme(theme_of(self.prefs.theme));
            self.ui.face_needs_clear = true;
        }
        if let Some(e) = eye.filter(|e| u32::try_from(*e).ok() != self.prefs.eye) {
            self.prefs.eye = u32::try_from(e).ok();
            self.face.eye_tint = self.prefs.eye.map(rgb565);
            self.ui.face_needs_clear = true;
        }
    }

    /// A click on the face now would be to type a question: the face is showing and nothing else is
    /// going on (a click stops the bot talking, and works the now-playing buttons).
    pub fn click_to_type(&self) -> bool {
        self.ui.showing_face() && !self.ui.showing_np(&self.snap) && !self.ui.in_conversation() && self.typed.is_none() && !audio::SPEAKING.load(Relaxed)
    }
    /// It's only a face now, so in a group it's what they're all dragged by.
    pub fn only_a_face(&self) -> bool {
        self.ui.showing_face() && !self.ui.showing_np(&self.snap) && !self.ui.in_conversation()
    }
    /// Ask a typed question. The answer comes up like any other; the microphone stays off.
    pub fn ask(&mut self, now: u64, text: &str) {
        let l = std::mem::take(&mut self.tray.list);
        let q = match l.len() {
            _ if !text.is_empty() => text,
            1 => "What\u{2019}s in this picture?",
            _ => "What\u{2019}s in these pictures?",
        };
        let how = std::mem::take(&mut self.look);
        self.ask_one(now, q, None, &l, how);
        self.tray.who = None;
    }
    /// The same; `to`: it's for this one of the group, whoever is picked.
    fn ask_one(&mut self, now: u64, text: &str, to: Option<&str>, pics: &[Pic], how: Look) {
        self.typing_at = 0; // done reading: on to thinking
        if audio::SPEAKING.load(Relaxed) {
            audio::hush();
        }
        let mut m = String::from("{\"t\":\"ask\",\"text\":");
        crate::json::push_str_lit(&mut m, text);
        if let Some(id) = to {
            m.push_str(",\"to\":");
            crate::json::push_str_lit(&mut m, id);
        }
        with_pics(&mut m, pics, &how);
        m.push('}');
        net::send(net::Cmd::Raw(m));
        self.ui.close_card();
        self.typed = Some((net::with(|s| s.msg_n), now + 180_000));
        self.you = Some(text.into());
        self.asking &= pics.is_empty(); // (the same words about other pictures are another question)
        self.asked(text);
        self.entry().pics = pics.to_vec();
        if let Some(id) = to {
            self.entry().who = Some(id.into());
        }
    }

    /// Pictures that are ready now, and who they'd go to.
    fn tray_now(&mut self) {
        self.tray.on = link::ALL_SET.lock().unwrap().pics;
        for r in crate::pics::ready() {
            match r {
                Ok(_) if !self.tray.on => {}
                Ok(_) if self.tray.list.len() >= crate::pics::MOST => self.pass("Four pictures at most".into()),
                Ok(p) => self.tray.list.push(p),
                Err(e) => self.pass(e),
            }
        }
        if !self.tray.on {
            self.tray.list.clear();
        }
        self.tray.making = self.tray.on && crate::pics::making();
        let out = std::mem::take(&mut *crate::pics::LEFT.lock().unwrap());
        if !out.is_empty() {
            self.entry().out.extend(out);
        }
        if let Some(w) = crate::pics::WHO.lock().unwrap().take().filter(|_| !self.tray.list.is_empty()) {
            self.tray.who = Some(match (&self.look, &w.ask) {
                (Look::With(_), _) => crate::pics::Who { blind: None, ..w },
                (Look::Cloud, Some(a)) => crate::pics::Who { names: a.clone(), local: false, blind: None, ..w },
                _ => w,
            });
        }
        self.tray.job = self.job_words;
        // (a job's pictures only go to Claude, so there's nobody to ask about)
        if self.tray.list.is_empty() || self.job_words {
            (self.tray.who, self.who_for, self.look) = (None, Default::default(), Look::Usual);
            return;
        }
        // asked again when it may have changed, and now and then in case something was set in the app
        // (only a name at the start can say who it's for, so no more of it goes)
        let so_far: String = self.typed_so_far.split_whitespace().take(5).collect::<Vec<_>>().join(" ").chars().take(60).collect();
        let m = serde_json::json!({"t": "pic_who", "text": so_far, "all": self.armed}).to_string();
        if m != self.who_for.0 || self.now.saturating_sub(self.who_for.1) > 3000 {
            self.who_for = (m.clone(), self.now);
            net::send(net::Cmd::Raw(m));
        }
    }
    /// The one the question would go to can't see them: that has to be settled first.
    pub fn unseen(&self) -> bool {
        self.tray.blind().is_some() && self.look == Look::Usual
    }
    /// ... with one of the buttons under that: a local model that can, or the main Companion's cloud AI.
    pub fn look_by(&mut self, cloud: bool) {
        let Some(w) = self.tray.blind().cloned() else { return };
        self.look = if cloud { Look::Cloud } else if let Some(m) = w.eyes { Look::With(m) } else { return };
        self.who_for = Default::default(); // (the line beside them says so at once)
    }
    pub fn drop_pic(&mut self, i: usize) {
        if i < self.tray.list.len() {
            self.tray.list.remove(i);
        }
    }

    /// An AI wants to do something, and there's still time to say.
    fn wants_allow(&self) -> Option<crate::chat::Allow> {
        let card = crate::made::CARD.lock().unwrap().clone();
        self.snap.permit.as_ref().filter(|p| p.local && self.now < p.until).map(|p| crate::chat::Allow { head: card.as_ref().filter(|c| c.id == p.id).map_or(String::new(), |c| c.head.clone()), choices: card.as_ref().filter(|c| c.id == p.id).map_or(vec![], |c| c.choices.iter().map(|x| x.0.clone()).collect()), id: p.id, ai: p.ai.clone(), title: p.tool.clone(), text: p.text.to_string(), part: p.part, pics: if crate::pics::ASKS.load(Relaxed) == p.id as u64 { Some(self.asked_pics.clone().or_else(|| self.log.iter().rev().find(|e| !e.pics.is_empty()).map(|e| e.pics.clone())).unwrap_or_default()) } else { None } })
    }
    /// Allow or Deny, pressed in the conversation box.
    pub fn allow(&mut self, yes: bool) {
        let Some(crate::chat::Allow { id, .. }) = self.wants_allow().filter(|a| !(yes && a.part)) else { return };
        audio::cue(audio::CUE_TICK);
        net::send(net::Cmd::Raw(format!("{{\"t\":\"permit\",\"id\":{id},\"a\":\"{}\"}}", if yes { "allow" } else { "deny" })));
        net::change(|s| s.permit = None);
        self.snap.permit = None;
    }

    /// A button on a card with buttons of its own.
    pub fn choose_card(&mut self, i: u8) {
        let Some(crate::chat::Allow { id, .. }) = self.wants_allow() else { return };
        let Some(key) = crate::made::CARD.lock().unwrap().as_ref().filter(|c| c.id == id).and_then(|c| c.choices.get(i as usize).map(|x| x.1.clone())) else { return };
        audio::cue(audio::CUE_TICK);
        let mut m = format!("{{\"t\":\"permit\",\"id\":{id},\"a\":");
        crate::json::push_str_lit(&mut m, &key);
        m.push('}');
        net::send(net::Cmd::Raw(m));
        net::change(|s| s.permit = None);
        self.snap.permit = None;
    }
    /// A button under something that was made.
    pub fn made(&mut self, id: u32, what: u8) {
        if what == 3 {
            if let Some(q) = self.log.iter().flat_map(|e| &e.made).find(|m| m.id == id).and_then(|m| m.again.clone()) {
                self.ask_one(self.now, &q, None, &[], Look::Usual);
            }
            return;
        }
        let a = ["open", "folder", "copy"][what.min(2) as usize];
        audio::cue(audio::CUE_TICK);
        net::send(net::Cmd::Raw(format!("{{\"t\":\"made_do\",\"id\":{id},\"a\":\"{a}\"}}")));
    }

    /// What's going on, for the conversation box.
    pub fn chat_now(&self) -> crate::chat::Now {
        crate::chat::Now { stop: self.can_stop(), hearing: self.heard_now(), leading: self.leading(), others: self.log.len().checked_sub(1).map_or(vec![], |i| self.instead_of(i)), allow: self.wants_allow(), offline: !self.snap.internet.up && self.snap.link == net::Link::Online }
    }
    /// It's different when there's something new in the box to read: an answer, or a message nobody asked for.
    pub fn news(&self) -> (usize, (u32, u32)) {
        (self.log.len(), self.log_msg)
    }
    /// Clear the words away. The AI still has them; a question that's still being answered stays. Its pictures are let go of
    /// everywhere: here, by the AI, and from the chat history.
    pub fn clear_chat(&mut self) {
        self.everyone();
        let keep = if self.asking { self.log.pop() } else { None };
        if self.log.iter().any(|e| !e.pics.is_empty()) {
            let l: Vec<(u64, u64)> = self.log.iter_mut().filter_map(|e| Some(e).filter(|e| !e.pics.is_empty()).and_then(|e| { e.pics.clear(); e.kept })).collect();
            self.chats.drop_pics(&l);
        }
        // (said every time: some may have been asked about from another's box, or before this was started)
        net::send(net::Cmd::Raw("{\"t\":\"pics_gone\"}".into()));
        if !self.log.is_empty() {
            self.cleared = std::mem::take(&mut self.log);
        }
        self.log.extend(keep);
    }
    pub fn undo_clear(&mut self) {
        let mut l = std::mem::take(&mut self.cleared);
        l.append(&mut self.log);
        self.log = l;
    }
    /// It was cleared, and that can still be undone.
    pub fn just_cleared(&self) -> bool {
        self.log.is_empty() && !self.cleared.is_empty()
    }
    /// This one is thinking, and shows it: itself, or in a group as the one that has their box says.
    pub fn thinks(&self) -> bool {
        self.marked.is_none() && (self.state() == "Thinking" || self.team.guest().is_some() && link::MARK.load(Relaxed) == 2)
    }
    /// Where the eyes are, looking straight ahead, in the bot's screen drawn `side` wide.
    pub fn eyes_at_rest(&self, side: usize, corner: bool) -> Option<[crate::spring::Eye; 2]> {
        self.at_rest((self.face.theme, self.face.eye_tint, self.face.upright), side, corner)
    }
    /// The same for another in the group.
    pub fn its_eyes_at_rest(&self, m: &crate::team::Member, side: usize, corner: bool) -> Option<[crate::spring::Eye; 2]> {
        if m.id == self.team.me {
            return self.eyes_at_rest(side, corner);
        }
        self.at_rest((theme_of(m.theme), u32::try_from(m.eye).ok().map(rgb565), m.upright), side, corner)
    }
    /// The joined group on its way into its chat box or out of it, all of them with their eyes at rest. `at`: from the top
    /// left of the group's black part to that of the box; `small` and `screen`: how wide each one's black part and screen
    /// are. All in real pixels. `now`: where this one's eyes are in its screen instead.
    pub fn pour(&self, c: &crate::chat::Chat, k: f32, at: (i32, i32), small: usize, screen: usize, now: Option<[crate::spring::Eye; 2]>) -> Option<crate::pour::Pour> {
        use crate::skin::R;
        use crate::spring::Eye;
        let g = self.team.hosting()?;
        let edge = (small - screen) as f32 / 2.0;
        let small_k = screen as f32 / W as f32;
        let in_row = (0..c.team.len()).filter(|n| (c.card_face(*n, k).y - c.card_face(0, k).y).abs() < 40.0 * k).count().max(1);
        let mates = c.team.iter().enumerate().map(|(n, (m, picked))| {
            let (col, row) = self.team.cell(&m.id)?;
            let me = m.id == self.team.me;
            let rest = now.filter(|_| me).or_else(|| self.its_eyes_at_rest(m, screen, false))?;
            let (x, y, side) = c.slice(n, k);
            let place = self.its_eyes_at_rest(m, side, true)?;
            // the name as `name_tag` has it, and as it is on the shelf
            let s = tag_size(small_k) / k;
            let star = |s: f32| if m.main { s } else { 0.0 };
            let (mid, base, card) = crate::pour::on_shelf(n, in_row, c.size.0 as f32);
            let name = crate::pour::Name {
                text: m.name.clone(),
                ai: m.ai.clone(),
                star: m.main,
                picked: *picked,
                rest: [small as f32 / k / 2.0, (edge + TAG_BASE * small_k) / k, s, screen as f32 / k * 0.86 - s * 1.45 - star(s * 1.1)],
                place: [mid, base, 12.5, card - 8.0 - star(13.0)],
                card,
            };
            Some(crate::pour::Mate {
                col,
                row,
                main: me,
                look: m.eyes(),
                rest: rest.map(|e| Eye { x: (edge + e.x) / k, y: (edge + e.y) / k, w: e.w / k, h: e.h / k }),
                place: place.map(|e| Eye { x: (x + e.x) / k, y: (y + e.y) / k, w: e.w / k, h: e.h / k }),
                name,
            })
        }).collect::<Option<Vec<_>>>()?;
        let far = |f: fn(&crate::group::Cell) -> i32| (g.cells.iter().map(f).max().unwrap_or(0) + 1) as f32;
        let side = small as f32 / k;
        let group = R { x: 0.0, y: 0.0, w: far(|c| c.1) * side, h: far(|c| c.2) * side };
        let box_ = R { x: at.0 as f32 / k, y: at.1 as f32 / k, w: c.size.0 as f32, h: c.size.1 as f32 };
        let mut p = crate::pour::Pour::new(k, side, mates, group, box_, c.foot());
        p.line_end = c.line_end(k);
        Some(p)
    }
    fn at_rest(&self, (theme, tint, upright): (face::Theme, Option<u16>, bool), side: usize, corner: bool) -> Option<[crate::spring::Eye; 2]> {
        let mut f = face::Face::new(1);
        f.set_theme(theme);
        f.eye_tint = tint;
        f.upright = upright;
        f.corner = corner;
        f.top_reserved = if corner { 0 } else { self.face.top_reserved };
        f.settle(1000, false);
        let mut pm = Pixmap::new(side as u32, side as u32)?;
        pm.fill(tiny_skia::Color::BLACK);
        // after the blink, before it looks anywhere
        let mut still = None;
        for t in (1000..1700).step_by(16) {
            still = Some(f.still::<FINE>(t, None));
        }
        paint_face(&f, &still?, &mut pm);
        crate::spring::find(&pm)
    }
    /// Start up or shut down with one of the four, if there's nothing in the way of the face.
    pub fn enter(&mut self, kind: u8, opening: bool, again: bool, now: u64, roll: u32) -> bool {
        self.ui.home();
        if self.chat || self.hidden || !self.ui.showing_face() || self.ui.in_conversation() || self.snap.busy || self.typed.is_some() || self.face.is_coming() {
            return false;
        }
        self.play.stop();
        (self.party, self.still) = (None, None);
        self.face.enter(face::shows::Show { again, ..face::shows::Show::new(kind, opening, now, self.prefs.show.speed, true, roll) });
        true
    }
    /// The real eyes take over from the animation: they blink with it, and stay looking ahead for a moment.
    pub fn settle(&mut self, twice: bool) {
        self.play.stop();
        self.face.settle(self.now, twice);
    }
    /// It has a face of its own, in place of eyes.
    pub fn own_face(&self) -> bool {
        self.face.own.face.is_some()
    }
    /// The eyes as the face has them: style and colour.
    pub fn eyes(&self) -> crate::spring::Eyes {
        let own = [0xF6F6F8, 0xFFBA38, 0xF6F6F8][self.prefs.theme.min(2) as usize];
        let c = self.prefs.eye.unwrap_or(own);
        crate::spring::Eyes { theme: self.prefs.theme, col: ((c >> 16) as u8, (c >> 8) as u8, c as u8), upright: self.prefs.upright }
    }
    /// The size it's shown at and whether there's a line round it: its own, or while it's joined, the group's.
    pub fn size(&self) -> u16 {
        self.upd.size().unwrap_or_else(|| self.leader().map_or(self.prefs.size, |m| m.size))
    }
    pub fn edge(&self) -> bool {
        self.leader().map_or(self.prefs.edge, |m| m.edge)
    }
    fn leader(&self) -> Option<&crate::team::Member> {
        self.team.guest().and_then(|g| self.team.get(&g.host))
    }
    /// Its task group has Only Project Animations: nothing that's just for show until the group ends.
    pub fn calm(&self) -> bool {
        self.prefs.calm
    }
    /// The chat box's animations as they're chosen, or only those that tell you something.
    pub fn anim(&self) -> crate::acts::Settings {
        let set = self.prefs.anim.clone();
        if self.calm() { set.calm() } else { set }
    }
    /// Where the banner isn't wanted, what's playing stays on its own page only.
    fn hush_banner(&mut self) {
        if let Some(n) = self.snap.np.as_mut().filter(|_| !self.team.banner_here()) {
            (n.face, n.marquee) = (false, false);
        }
    }
    /// Someone has joined, left, or been picked in the shared box. The one that has that box keeps the group's chat apart from
    /// its own, which comes back when they split.
    fn set_team(&mut self, t: crate::team::Team) {
        let led = |t: &crate::team::Team| t.guest().map(|g| g.host.clone());
        if led(&t).is_none() || led(&t) != led(&self.team) {
            link::MARK.store(0, Relaxed);
            link::OUT.store(false, Relaxed);
        }
        let new = t.at_task().filter(|n| self.team.task.as_ref().is_none_or(|o| o.id != n.id) && crate::chats::now().saturating_sub(n.since) < 20);
        if let Some(n) = new {
            self.named = Some((n.name.clone(), self.now + 5000));
            // (and its box, if that's open already, turns to its jobs)
            self.jobs.ui.tab = true;
        }
        let banner = self.team.banner_here();
        self.team = t;
        if banner != self.team.banner_here() {
            // (a new look at what's playing, and a new picture)
            self.snap.ver = self.snap.ver.wrapping_sub(1);
            self.still = None;
            self.ui.invalidate();
        }
        // (kept, for the next time it starts)
        self.prefs.calm = self.team.task.as_ref().is_some_and(|t| t.calm);
        let host = self.team.hosting().is_some();
        // a task group has chats of its own, and those that are only joined share theirs
        let task = self.team.at_task().map(|t| (t.name.clone(), self.group_chats.with_file_name(format!("deskbot_chats_task_{}.json", t.chat))));
        let at = task.as_ref().map(|t| t.1.clone()).or(host.then(|| self.group_chats.clone()));
        if at != self.chats_at {
            // a question that's still being answered: its answer goes with it, wherever that is by then
            if std::mem::take(&mut self.asking) {
                // (what's asked about in the card for it, if that's still up)
                self.asked_pics = self.log.iter().rev().find(|e| !e.pics.is_empty()).map(|e| e.pics.clone());
                if let Some(e) = self.log.last() {
                    // (of several answers, only the first has the question)
                    let you = e.you.clone().or_else(|| self.log.iter().rev().filter(|_| e.follow).find_map(|x| x.you.clone()));
                    let who = e.who.as_ref().and_then(|w| self.team.get(w)).map(|m| m.name.clone());
                    if let Some(you) = you {
                        self.late = Some(Late { you, at: self.chats_at.clone(), chat: self.chats.current, kept: e.kept, who, again: e.follow, apart: e.apart, pics: e.pics.clone() });
                    }
                }
                if self.log.last().is_some_and(|e| e.text.is_none()) {
                    self.log.pop();
                }
            }
            if self.chats_at.as_ref().is_none_or(|f| self.has_chats(f)) {
                self.chats.save();
            }
            // (who the waiting pictures would go to is another now)
            (self.tray.who, self.who_for, self.look) = (None, Default::default(), Look::Usual);
            if let Some(f) = &at {
                let chats = std::mem::replace(&mut self.chats, crate::chats::Store::load(f.clone()));
                let (log, cleared) = (std::mem::take(&mut self.log), std::mem::take(&mut self.cleared));
                // (from one group's to another's, its own is put away already)
                self.own.get_or_insert(Own { log, cleared, chats });
            } else if let Some(o) = self.own.take() {
                (self.log, self.cleared, self.chats) = (o.log, o.cleared, o.chats);
            }
            self.chats_at = at;
            // a task group carries on where it was
            if let Some((name, last)) = task.and_then(|t| Some((t.0, self.chats.all.first().map(|c| (c.id, c.last()))?))) {
                self.carry_on(last.0);
                let day = crate::chats::day(last.1, crate::chats::now(), crate::chats::offset());
                let day = match day.as_str() {
                    "Today" => "earlier today".into(),
                    "Yesterday" => "yesterday".into(),
                    _ => day,
                };
                self.log.push(Entry { text: Some(String::new()), aside: Some(format!("{name} \u{b7} carried on from {day}")), ..Default::default() });
            }
        }
        let here: Vec<String> = self.team.cards().into_iter().map(|m| m.0.id).collect();
        self.mates.retain(|id, _| here.contains(id));
        if !host || self.only.as_ref().is_some_and(|o| !here.contains(o)) {
            self.everyone();
        }
    }
    /// The faces along the top of the shared box, each so many real pixels wide; its own is left out. Says whether any has
    /// moved.
    pub fn draw_mates(&mut self, sides: &[usize], out: &mut Vec<Pixmap>) -> bool {
        let now = self.now;
        let cards = self.team.cards();
        let mut moved = out.len() != cards.len();
        out.truncate(cards.len());
        for (n, (m, _)) in cards.iter().enumerate() {
            let side = sides.get(n).copied().unwrap_or(16);
            let Some(blank) = Pixmap::new(side.max(16) as u32, side.max(16) as u32) else { continue };
            if m.id != self.team.me {
                let mate = self.mates.entry(m.id.clone()).or_insert_with(|| {
                    let mut face = face::Face::new(n as u32 * 7919 + 17);
                    (face.paper, face.corner) = (false, true);
                    face.set_own(self.mates_own.get(&m.id).cloned(), false, now);
                    Mate { face, look: (u8::MAX, 0, false), still: None, pm: blank.clone() }
                });
                // (only when it changes: it starts the eyes' movement afresh)
                if mate.look != (m.theme, m.eye, m.upright) {
                    mate.look = (m.theme, m.eye, m.upright);
                    mate.face.upright = m.upright;
                    mate.face.set_theme(theme_of(m.theme));
                    mate.face.eye_tint = u32::try_from(m.eye).ok().map(rgb565);
                    mate.still = None;
                }
                mate.face.stay_awake(now);
                // "!" and "?" are on the one that's spoken to
                let mark = self.marked.as_ref().filter(|k| k.0 == m.id).map_or(0, |k| k.1);
                mate.face.listening(mark == 1, self.ui.mic_level);
                mate.face.thinking(mark == 2);
                mate.face.look = self.hold.then_some((0, 0));
                let still = mate.face.still::<FINE>(now, None);
                if mate.pm.width() != blank.width() || mate.still.as_ref().is_none_or(|s| !s.same(&still)) {
                    mate.pm = blank.clone();
                    paint_face(&mate.face, &still, &mut mate.pm);
                    mate.still = Some(still);
                    moved = true;
                    if let Some(o) = out.get_mut(n) {
                        *o = mate.pm.clone();
                    }
                }
            }
            if out.len() <= n {
                out.push(self.mates.get(&m.id).map_or(blank, |m| m.pm.clone()));
            }
        }
        moved
    }
    /// What the history and the side bar show.
    pub fn chat_data(&self, view: crate::chat::View, query: &str, ai: &str) -> crate::chat::Data {
        use crate::{chat::{Data, Row, View}, chats};
        let (now, off) = (chats::now(), chats::offset());
        let row = |c: &chats::Talked| Row { id: c.id, title: c.title.clone(), under: c.turns.last().map_or(String::new(), |t| t.text.split_whitespace().take(20).collect::<Vec<_>>().join(" ")), when: chats::short(c.last(), now, off), day: chats::day(c.last(), now, off) };
        let this = self.chats.current.and_then(|id| self.chats.get(id));
        let mut active = vec![crate::chat::Live { icon: "", title: this.map_or("New chat".into(), |c| c.title.clone()), under: "This chat".into(), dot: 0 }];
        if self.team.hosting().is_some() {
            let l = self.team.cards();
            active[0].title = format!("Group: {} Companions", l.len());
            let said = |on: bool| if on { "This chat" } else { "Its own chat" }.to_string();
            if self.only.is_some() {
                active[0].under = "Everyone's chat".into();
            }
            active.extend(l.into_iter().map(|(m, _)| crate::chat::Live { icon: "AI", under: said(self.only.as_ref() == Some(&m.id)), title: m.name, dot: 0 }));
        }
        for c in self.snap.cc.iter() {
            let (icon, name) = match c.name.split_once(": ") {
                Some(("Codex", n)) => ("Cx", n),
                Some(("Claude Code", n)) => ("CC", n),
                _ => (if ai == "ChatGPT" { "Cx" } else { "CC" }, c.name.as_str()),
            };
            let (under, dot, icon) = match c.state {
                net::CcState::Waiting => ("Needs you".to_string(), 1, icon),
                net::CcState::Working => ("Working".to_string(), 2, icon),
                net::CcState::Done => ("Done".to_string(), 0, icon),
                // an AI app or site that's open
                net::CcState::Idle if !c.msg.is_empty() => (c.msg.clone(), 0, "AI"),
                net::CcState::Idle => ("Idle".to_string(), 0, icon),
            };
            active.push(crate::chat::Live { icon, title: name.to_string(), under, dot });
        }
        let recent = self.chats.all.iter().filter(|c| Some(c.id) != self.chats.current).take(20).map(row).collect();
        let list = if view != View::List { vec![] } else if self.shelf.is_empty() { self.chats.find(query).map(row).collect() } else {
            // everyone's together, the one used last first, each with whose it is
            let q = query.trim().to_lowercase();
            let of = |c: &chats::Talked, whose: &str, id: u64| {
                let r = row(c);
                (c.last(), Row { id, under: format!("{whose} \u{b7} {}", r.under), ..r })
            };
            let mut l: Vec<_> = self.chats.find(query).map(|c| of(c, "Everyone", c.id)).collect();
            l.extend(self.shelf.iter().flat_map(|(id, name, all)| all.iter().filter(|c| c.fits(&q)).map(move |c| (id, name, c))).map(|(id, name, c)| of(c, name, others(id, c.id))));
            l.sort_by_key(|r| std::cmp::Reverse(r.0));
            l.into_iter().map(|r| r.1).collect()
        };
        let one = match view {
            View::One(id) if is_others(id) => self.on_shelf(id).map_or(vec![], |(of, _, c)| c.turns.iter().map(|t| Entry { who: Some(of.into()), pics: kept_pics(&self.chats, t), ..old(t) }).collect()),
            View::One(id) => self.chats.get(id).map_or(vec![], |c| c.turns.iter().map(|t| Entry { pics: kept_pics(&self.chats, t), ..old(t) }).collect()),
            _ => vec![],
        };
        Data { active, recent, list, one, searching: !query.trim().is_empty() }
    }
    /// The task group that's this far down the list is to start.
    pub fn task(&self, i: usize) {
        if let Some(t) = self.team.tasks.get(i) {
            net::send(net::Cmd::Raw(serde_json::json!({"t": "tgroup", "do": "start", "id": t.id}).to_string()));
        }
    }
    /// The app's Task Groups page, at the group that's open in the side bar.
    pub fn open_tasks(&self) {
        net::send(net::Cmd::Raw(serde_json::json!({"t": "tgroup", "do": "edit", "id": self.jobs.ui.group}).to_string()));
    }
    /// Coding jobs: what the bridge has said since the last look. Returns a job that has just been added, to show.
    pub fn hear_jobs(&mut self) -> Option<String> {
        let h = std::mem::take(&mut *crate::jobs::HEARD.lock().unwrap());
        if let Some(s) = h.state {
            if !s.groups.iter().any(|g| g.id == self.jobs.ui.group) {
                self.jobs.ui.group.clear();
            }
            self.jobs.state = std::sync::Arc::new(s);
        }
        if let Some(o) = h.one {
            if self.jobs.one.as_ref().is_none_or(|old| old.question.as_ref().map(|q| q.n) != o.question.as_ref().map(|q| q.n)) {
                self.asked_job = crate::net::ms();
            }
            self.jobs.one = Some(std::sync::Arc::new(o));
        }
        if let Some(c) = h.changes {
            self.jobs.changes = Some(std::sync::Arc::new(c));
        }
        if let Some(s) = h.since {
            self.jobs.since = Some(std::sync::Arc::new(s));
        }
        if let Some(e) = h.err {
            self.pass(e);
        }
        if let Some(m) = h.models {
            self.jobs.models = std::sync::Arc::new(m);
        }
        if let Some(f) = h.found {
            self.jobs.found = Some(std::sync::Arc::new(f));
        }
        if h.made.is_some() {
            self.jobs.ui.own = None;
        }
        h.made
    }
    /// Show this job: the bridge is asked to send it, and go on sending it as it changes.
    pub fn open_job(&mut self, id: &str) {
        self.jobs.ui.sure.clear();
        self.jobs.ui.menu = None;
        // (so the buttons have the models' names)
        self.jobs_send(serde_json::json!({"op": "models"}));
        if let Some(g) = self.jobs.group_of(id).map(|g| g.id.clone()) {
            self.jobs.ui.group = g;
        }
        self.jobs.ui.job = id.to_string();
        (self.jobs.changes, self.jobs.since) = (None, None);
        self.jobs_send(serde_json::json!({"op": "see", "job": id}));
    }
    /// Search Past Jobs: what's in the box now.
    pub fn search_jobs(&mut self, q: String) {
        let want = crate::jobs::words_of(&q);
        if !want.is_empty() && want != crate::jobs::words_of(&self.jobs.ui.query) {
            self.jobs_send(serde_json::json!({"op": "search", "q": want}));
        }
        self.jobs.ui.query = q;
    }
    pub fn end_search(&mut self) {
        (self.jobs.ui.finding, self.jobs.found) = (false, None);
        self.jobs.ui.query.clear();
    }
    pub fn jobs_send(&self, mut v: serde_json::Value) {
        v["t"] = "jobs".into();
        net::send(net::Cmd::Raw(v.to_string()));
    }
    /// What was just typed for a job: a new one, or more said to the open one.
    pub fn job_typed(&mut self, new: bool, group: &str, text: &str) {
        let l = std::mem::take(&mut self.tray.list);
        let text = match text {
            "" if l.is_empty() => return,
            "" if new => "Fix what\u{2019}s shown in the picture I added.",
            "" => "Here\u{2019}s a picture of it.",
            t => t,
        };
        let mut v = if new { serde_json::json!({"op": "add", "group": group, "text": text, "own": self.jobs.own(true)}) } else { serde_json::json!({"op": "say", "job": self.jobs.ui.job, "text": text}) };
        v["t"] = "jobs".into();
        let mut m = v.to_string();
        m.pop();
        with_pics(&mut m, &l, &Look::Usual);
        m.push('}');
        net::send(net::Cmd::Raw(m));
    }
    /// Allow only counts once its question has been there long enough to be read: it may appear under a click meant for something else.
    pub fn job_question_is_new(&self) -> bool {
        crate::net::ms().saturating_sub(self.asked_job) < 600
    }

    /// End the one it's in ("end"), change it in the app ("edit"), or make one of those it's joined to ("save").
    pub fn task_do(&self, what: &str) {
        let id = self.team.task.as_ref().map(|t| t.id.as_str()).unwrap_or_default();
        net::send(net::Cmd::Raw(serde_json::json!({"t": "tgroup", "do": what, "id": id}).to_string()));
    }
    /// Go back to an old chat: it's in the box again, and the AI is given what was said.
    pub fn carry_on(&mut self, id: u64) {
        self.everyone();
        // (another's own chat is copied into the group's, and stays as it was there)
        let id = match self.on_shelf(id).map(|(_, name, c)| (c.title.clone(), c.turns.iter().map(|t| crate::chats::Turn { who: t.who.clone().or(Some(name.into())), seen: t.had_pics(), pics: vec![], ..t.clone() }).collect())) {
            Some((title, turns)) => self.chats.take_in(turns, title, crate::chats::now()),
            None => id,
        };
        let Some(c) = self.chats.get(id) else { return };
        let off = crate::chats::offset();
        let turns = &c.turns[c.turns.len().saturating_sub(KEEP)..];
        self.log = turns.iter().map(|t| Entry { you: t.you.clone(), who: t.who.clone(), text: Some(t.text.clone()), at: crate::chats::clock(t.at, off), kept: Some((id, t.at)), follow: t.you.is_none() && t.who.is_some(), pics: kept_pics(&self.chats, t), ..Default::default() }).collect();
        // (asked of everyone in a group, the question is only with the first one's answer)
        let mut asked: Option<(&String, &Option<String>)> = None;
        let mut last = vec![];
        for t in &c.turns {
            match &t.you {
                Some(y) => asked = Some((y, &t.who)),
                None if t.who.is_none() || asked.is_none_or(|a| *a.1 == t.who) => continue,
                None => {}
            }
            last.extend(asked.map(|(q, _)| serde_json::json!([q, t.text])));
        }
        let last = last.split_off(last.len().saturating_sub(12));
        let marked = c.had_pics();
        self.cleared.clear();
        self.asking = false;
        self.chats.current = Some(id);
        net::send(net::Cmd::Raw(serde_json::json!({"t": "chat_load", "turns": last, "pics": marked, "chat": self.team.at_task().map(|t| &t.chat)}).to_string()));
    }
    pub fn delete_chat(&mut self, id: u64) {
        self.chats.delete(id);
        for e in self.log.iter_mut().chain(self.cleared.iter_mut()) {
            e.kept = e.kept.filter(|k| k.0 != id);
        }
    }
    pub fn new_chat(&mut self) {
        self.everyone();
        if self.armed {
            self.arm(false);
        }
        self.log.clear();
        self.chats.current = None;
        self.chats.save();
        self.cleared.clear();
        self.asking = false;
        net::send(net::Cmd::NewChat);
    }

    /// Being dragged about, its eyes do what a group's animations say, in place of its own way with that.
    fn moves_together(&self) -> bool {
        self.team.several() && self.grp.allows((crate::grp::Part::Moves, if self.team.group().is_some() { 8 } else { 4 }), self.around.may)
    }
    /// Grabbed by the border and lifted: as surprised as the board is when it's picked up.
    pub fn picked_up(&mut self, now: u64) {
        if self.prefs.motion && !self.moves_together() {
            self.face.react(face::Mood::Wow, now, 1400);
        }
    }
    /// How it's being dragged about: speed in pixels per ms, and whether it was just jerked the
    /// other way (keep that up for two seconds and it goes dizzy).
    pub fn moved(&mut self, now: u64, vx: f32, vy: f32, jerk: bool) {
        if self.moves_together() {
            // (a shake makes one that's on its own dizzy all the same)
            self.face.tilt(now, 0, 0);
            self.face.motion(now, if jerk && self.prefs.motion && self.team.group().is_none() { 1000 } else { 0 });
        } else if self.prefs.motion {
            self.face.motion(now, if jerk { 1000 } else { 0 });
            self.face.tilt(now, (-vx * 350.0).clamp(-900.0, 900.0) as i32, (-vy * 350.0).clamp(-900.0, 900.0) as i32);
        }
    }

    /// The microphone should be on (or ready): held to talk, mid-conversation, or listening out. A
    /// click doesn't open it, only a hold: 0.2 s in, so it's ready when listening starts at 0.6 s.
    pub fn wants_mic(&self) -> bool {
        if self.noting.is_some() {
            return true;
        }
        if self.uses_bot() {
            return false;
        }
        self.ui.in_conversation() || (self.touching && self.now.saturating_sub(self.touched_at) >= 200 && self.ui.showing_face()) || audio::RECORDING.load(Relaxed) || audio::AMBIENT.load(Relaxed)
    }

    /// One frame. `touch` is where the mouse is held down on the screen (0..480).
    pub fn tick(&mut self, now: u64, touch: Option<(u16, u16)>) {
        if touch.is_some() && !self.touching && audio::SPEAKING.load(Relaxed) {
            audio::hush();
            net::send(net::Cmd::Hush);
        }
        if touch.is_some() && !self.touching {
            self.touched_at = now;
        }
        self.touching = touch.is_some();
        self.now = now;
        if net::with(|s| s.ver) != self.snap.ver {
            self.snap = net::with(|s| s.clone());
            self.mail = std::mem::take(&mut self.snap.mail);
            self.hush_banner();
        }
        self.bat(now);
        // (with the box open Intercom's card is in the conversation, not on the small screen)
        let card = if self.chat { 0 } else { self.letter().n };
        if self.snap.mail.n != card {
            self.snap.mail = if card == 0 { Default::default() } else { self.mail.clone() };
            if card == self.came_in {
                self.snap.mail.film.clear();
            }
        }
        if let Some(t) = crate::mail::NOTE.lock().unwrap().take() {
            self.pass(t);
        }
        if now > self.passes {
            self.passing.clear();
        }
        self.tell_volume();
        let bot = self.uses_bot();
        if audio::USE_BOT.swap(bot, Relaxed) != bot {
            audio::LEVEL.store(0, Relaxed);
        }
        // the board was asked to listen but nothing comes from it: that's the end of that
        if bot && audio::RECORDING.load(Relaxed) && audio::HANDSFREE.load(Relaxed) && net::ms().saturating_sub(link::BOT_LEVEL_AT.load(Relaxed)) > 4000 {
            audio::END_OF_SPEECH.store(true, Relaxed);
        }
        if let Some(t) = link::TEAM.lock().unwrap().take() {
            self.set_team(t);
        }
        self.tray_now();
        if let Some(q) = link::HEARD.lock().unwrap().take() {
            self.asked(&q);
            self.voiced = false;
            self.entry().apart = link::APART.swap(false, Relaxed);
            self.you = Some(q);
        }
        if self.chat {
            self.face.stay_awake(now);
            self.ui.home();
        }
        let u = &mut self.ui;
        u.mic_level = audio::LEVEL.load(Relaxed);
        u.speech_ended = audio::END_OF_SPEECH.swap(false, Relaxed);
        u.spoke = audio::SPOKE.load(Relaxed);
        u.speaking = audio::SPEAKING.load(Relaxed);
        if u.asking() || u.mailing() {
            self.awake = now + LINGER; // out from behind the edge, to be answered
        }
        match u.update(now, touch, &self.snap) {
            Some(ui::Act::Press { id, confirm }) => net::send(net::Cmd::Press { id, confirm }),
            Some(ui::Act::Stats(on)) => {
                net::WANT_STATS.store(on, Relaxed);
                net::send(net::Cmd::Stats(on));
            }
            Some(ui::Act::Voice(on)) => {
                self.voiced = true;
                if on && self.held_here && !self.ui.handsfree() {
                    self.pick_me();
                }
                let u = &mut self.ui;
                if on {
                    net::VOICE_FOLLOWUP.store(u.following_up(), Relaxed);
                    net::send(net::Cmd::Voice(true));
                    audio::HANDSFREE.store(u.handsfree(), Relaxed);
                    audio::END_OF_SPEECH.store(false, Relaxed);
                    if bot {
                        link::BOT_LEVEL_AT.store(net::ms(), Relaxed);
                        audio::SPOKE.store(false, Relaxed);
                    }
                    self.you = None;
                    self.listened = now.max(1);
                    audio::RECORDING.store(true, Relaxed);
                    audio::cue(if u.following_up() { audio::CUE_FOLLOW } else { audio::CUE_LISTEN });
                } else {
                    audio::RECORDING.store(false, Relaxed);
                    net::send(net::Cmd::Voice(false));
                    audio::cue(audio::CUE_SENT);
                }
            }
            Some(ui::Act::VoiceCancel) => {
                audio::RECORDING.store(false, Relaxed);
                net::send(net::Cmd::VoiceCancel);
            }
            Some(ui::Act::Setting(ch)) => match ch {
                ui::SetAct::Volume(d) => self.volume_step(d),
                ui::SetAct::Brightness(d) => {
                    self.prefs.brightness = (self.prefs.brightness as i16 + 12 * d as i16).clamp(10, 100) as u8;
                    self.screen.dirty = true;
                }
                ui::SetAct::WakeWord => self.prefs.wake = !self.prefs.wake,
            },
            Some(ui::Act::Media(cmd)) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(format!("{{\"t\":\"np_ctl\",\"cmd\":\"{cmd}\"}}")));
            }
            Some(ui::Act::Permit(id, a)) => {
                audio::cue(audio::CUE_TICK);
                net::send(net::Cmd::Raw(format!("{{\"t\":\"permit\",\"id\":{id},\"a\":\"{a}\"}}")));
            }
            // (only a bot is told what holding a page does)
            // (the last three are Keyboard Mode, which is the bot's only)
            // (nor does it show several AIs' answers as pages: they're in the conversation box)
            Some(ui::Act::Stop) => net::send(net::Cmd::Raw("{\"t\":\"stop\"}".into())),
            Some(ui::Act::Left) => net::send(net::Cmd::Raw("{\"t\":\"left\"}".into())),
            // (Move: a page is swiped or held only on a bot)
            // (Group: here they're in the menu and the conversation box)
            Some(ui::Act::Move(..) | ui::Act::Group(..) | ui::Act::All(..) | ui::Act::Held | ui::Act::Keys(_) | ui::Act::Arm(_) | ui::Act::Away(_)) => {}
            // (Intercom's recordings are made in the conversation box, so here there are only buttons)
            Some(ui::Act::Mail(_, tapped)) => {
                if let Some((n, b)) = tapped {
                    self.answer_mail(n, &b);
                }
            }
            Some(ui::Act::Heard) => {
                self.voiced = true;
                audio::cue(audio::CUE_LISTEN)
            }
            None => {}
        }
        // an alert is louder than the rest, and goes on until it's answered
        let alert = self.letter().kind == "alert" && self.snap.link == net::Link::Online;
        self.loud = alert;
        if !alert {
            self.alert_at = 0;
        } else if now >= self.alert_at {
            self.alert_at = now + 4000;
            // (whatever the small sounds are set to)
            net::send(net::Cmd::Raw(format!("{{\"t\":\"cue\",\"c\":{}}}", audio::CUE_ALERT)));
        }
        // the others in its group hide and come out with it
        let out = self.team.hosting().map(|g| (!self.wants_show(), g.cells.len()));
        if out != self.told_out {
            self.told_out = out;
            if let Some((on, _)) = out {
                net::send(net::Cmd::Raw(format!("{{\"t\":\"group\",\"do\":\"out\",\"on\":{on}}}")));
            }
        }
        self.linked(now);
        self.reactions(now);
        self.updating(now);
        audio::AMBIENT.store(
            !bot && self.noting.is_none() && !self.snap.studio && !self.snap.meeting_deaf && self.prefs.wake && self.snap.wake_enabled && self.snap.link == net::Link::Online && !self.ui.in_conversation() && !audio::SPEAKING.load(Relaxed),
            Relaxed,
        );
        // "!" and "?" show on the one that's spoken to: this, another one's card, or another one's window
        let doing = if self.ui.face_listening() { 1 } else if self.ui.face_thinking() || self.typed.is_some() { 2 } else { 0 };
        // (another's own face shows it whatever page is up on this one)
        let any = if self.ui.listening() { 1 } else if self.ui.thinking() || self.typed.is_some() { 2 } else { 0 };
        self.voiced &= self.ui.in_conversation();
        let mark = self.other(false).filter(|_| any > 0).map(|id| (id, any));
        if mark != self.marked {
            let tell = |id: &str, what: u8| net::send(net::Cmd::Raw(serde_json::json!({"t": "group", "do": "mark", "id": id, "what": what}).to_string()));
            if let Some((id, _)) = self.marked.as_ref().filter(|m| mark.as_ref().is_none_or(|n| n.0 != m.0)) {
                tell(id, 0);
            }
            if let Some((id, what)) = &mark {
                tell(id, *what);
            }
            self.marked = mark;
        }
        let told = if self.team.guest().is_some() { link::MARK.load(Relaxed) } else { 0 };
        let mine = if self.marked.is_none() { doing.max(told) } else { 0 };
        self.face.listening(mine == 1, if doing == 1 { self.ui.mic_level } else { 300 });
        if self.typed.is_some_and(|(n, until)| self.snap.msg_n != n || now > until || self.snap.link != net::Link::Online) {
            self.typed = None;
        }
        self.face.thinking(mine == 2 && (told == 2 || self.ui.face_thinking() || self.typed.is_some()));
        // the look and sounds chosen in the app
        if let Some(r) = net::with(|s| s.set_req.take()) {
            if let Some(v) = r.volume {
                self.prefs.volume = v.min(100);
            }
            if let Some(b) = r.brightness {
                self.prefs.brightness = b.clamp(10, 100);
                self.screen.dirty = true;
            }
            if let Some(w) = r.wake_word {
                self.prefs.wake = w;
            }
            if !self.prefs.own_look {
                self.look(r.theme, r.eye);
            }
            if let Some(m) = r.motion {
                self.prefs.motion = m;
            }
            if let Some(c) = r.cues {
                self.prefs.cues = c;
                audio::CUES_ON.store(c, Relaxed);
            }
        }
        link::FOLLOW.store(self.prefs.follow, Relaxed);
        // an answer from the board clears itself: nobody is at this one to tap it away
        let n = link::BOARDS_ANSWER.swap(0, Relaxed);
        if n != 0 {
            self.boards = Some((n, now + 45_000));
        }
        if let Some((n, until)) = self.boards {
            let newer = net::with(|s| s.msg_n) != n;
            if newer || now > until {
                self.boards = None;
                if !newer {
                    self.ui.close_card();
                }
            }
        }
        self.keep_log();
        // in the conversation box it follows what's going on: the words you type, then the answer
        self.reading = self.typing_at > 0 && now.saturating_sub(self.typing_at) < 1800 && !self.ui.listening() && self.ui.showing_face();
        self.face.look = if self.hold {
            Some((0, 0))
        } else if self.reading {
            Some((0, 8)) // the rest is in playing()
        } else if !self.chat || self.ui.listening() {
            None
        } else if self.asking && self.log.last().is_some_and(|e| e.text.is_some()) {
            Some((-36, 14 + (now / 700 % 3) as i32 * 5))
        } else {
            None
        };
        self.face.corner = self.chat;
        self.own_faces(now);
        self.show_settings();
        if audio::CHOSEN.swap(false, Relaxed) && !std::mem::replace(&mut self.greeted, true) {
            audio::cue(audio::CUE_HELLO);
        }
        if net::timer_check(now) {
            net::send(net::Cmd::Raw("{\"t\":\"timer_done\"}".into()));
            audio::cue(audio::CUE_DONE);
            self.stay();
        }
        // an answer goes away once there's been time to read it
        let len = match &self.snap.msg {
            Some((net::MsgKind::Reply, t)) if self.ui.card_kind() == Some(net::MsgKind::Reply) => t.len() as u64,
            _ => 0,
        };
        if self.snap.busy || self.ui.in_conversation() || audio::SPEAKING.load(Relaxed) || self.fresh == 0 || len == 0 {
            self.fresh = now;
        } else if now.saturating_sub(self.fresh) > 20_000 + len * 60 {
            self.close_talk();
        }
        if self.touching || self.boards.is_none() && (self.ui.in_conversation() || self.typed.is_some() || audio::SPEAKING.load(Relaxed) || (len > 0 && !self.hidden)) {
            self.stay();
        }
        if self.face.show().is_some() {
            self.stay();
        }
        // Message Animations: a card coming in, or something sent
        let may = self.manners;
        let (team, clock, alone) = (&self.team, self.around.clock, self.chat || self.hidden || self.upd.on());
        let mut begins = None;
        let mut joined = |f: &face::post::Film, text: &str, head: &str| {
            let n = f.joined;
            let cast = together::Cast::of(team, &team.me).filter(|_| n > 0 && !alone && team.hosting().is_some())?;
            let (secs, words) = (f.secs as f32, if n == together::BIG { together::says(head, text) } else { String::new() });
            let part = together::part(n, &cast, secs, &words)?;
            let wait = together::wait(n);
            begins = Some(together::begin(n, f, clock + wait, secs, &words));
            Some(together::post(n, f, part, head.is_empty(), now + wait as u64))
        };
        if let Some(t) = self.ui.posts(&self.snap, &mut self.face, now, |f| may(f.windows, f.full), &mut joined, touch.is_some()) {
            net::change(|s| s.put_msg(net::MsgKind::Toast, t));
        }
        if let Some(m) = begins.filter(|_| self.face.posting().is_some_and(|p| p.joint())) {
            net::send(net::Cmd::Raw(m.to_string()));
            self.joint = Some(together::On::new(&self.team, true, now));
        }
        // No Internet: over the face, or in the open chat box (film/nonet.rs)
        if alone {
            self.face.stop_net(now);
        }
        self.ui.internet(&self.snap, &mut self.face, now, |w, f| !alone && may(w, f));
        if self.face.net_on() {
            self.stay();
        }
        if let Some((n, pace)) = self.face.net_sound().filter(|_| self.snap.internet.sound) {
            audio::cue_post(n, pace);
        }
        self.play_along(now);
        if let Some((n, pace)) = self.face.post_sound() {
            audio::cue_post(n, pace);
        }
        self.playing(now, touch);
        // (what they show together is in front of all of it)
        if !self.upd.hides(now) {
            self.mark(now, touch);
            self.draw(now, touch);
        }
    }

    /// Joined ones have a Message Animation together: this one's part of it, and what the others are to know.
    fn play_along(&mut self, now: u64) {
        for t in std::mem::take(&mut *together::TOLD.lock().unwrap_or_else(|e| e.into_inner())) {
            let mine = self.face.post().filter(|p| p.joint() && p.only_sends());
            match t {
                together::Told::Begin { n, lead, at, film, secs, words } => {
                    let free = !self.chat && !self.hidden && !self.upd.on() && self.ui.can_post(&self.snap) && self.around.clear && (self.manners)(film.windows, film.full);
                    let Some(cast) = together::Cast::of(&self.team, &lead).filter(|_| free && lead != self.team.me) else { continue };
                    let Some(part) = together::part(n, &cast, secs, &words) else { continue };
                    let from = now.saturating_add_signed((at - self.around.clock).clamp(-3000, 1000));
                    if self.face.play_post(together::post(n, &film, part, true, from), now) {
                        self.joint = Some(together::On::new(&self.team, false, now));
                    }
                }
                together::Told::Stop => {
                    if mine.is_some() {
                        self.face.stop_post();
                    }
                }
                together::Told::Read => {
                    if let Some(p) = mine {
                        p.read(now);
                    }
                }
                together::Told::Hurry => {
                    if let Some(p) = mine {
                        p.hurry(now);
                    }
                }
            }
        }
        if let Some(on) = &mut self.joint {
            let (say, still) = on.tick(&self.team, self.face.post(), now);
            if let Some(t) = say {
                net::send(net::Cmd::Raw(together::over(&t).to_string()));
            }
            if !still {
                self.joint = None;
            }
        }
    }

    /// A face of the user's own has come from the bridge, or been taken off: this one's, or another Companion's.
    fn own_faces(&mut self, now: u64) {
        while let Some((id, play, own)) = face::pixface::take() {
            if id.is_empty() || id == self.team.me {
                self.face.set_own(own, play, now);
                self.still = None;
                continue;
            }
            if let Some(m) = self.mates.get_mut(&id) {
                m.face.set_own(own.clone(), play, now);
                m.still = None;
            }
            match own {
                Some(f) => self.mates_own.insert(id, f),
                None => self.mates_own.remove(&id),
            };
        }
        self.face.own.talking = audio::SPEAKING.load(Relaxed);
    }

    /// With nothing else to do, it follows the pointer now and then, and plays.
    fn playing(&mut self, now: u64, touch: Option<(u16, u16)>) {
        let s = &self.snap;
        let quiet = !s.busy && s.msg.is_none() && !self.ui.in_conversation() && !self.ui.listening() && self.typed.is_none() && !audio::SPEAKING.load(Relaxed);
        let free = quiet && touch.is_none() && !self.touching && !self.hidden && self.ui.showing_face() && self.face.look.is_none() && self.party.is_none() && !self.face.showing_off() && !self.face.is_coming() && !self.face.knocking();
        let room = !self.chat && !self.bar_was && !self.ui.showing_marquee(s, now) && !self.ui.showing_np(s);
        let calm = self.calm() || self.snap.studio || self.snap.meeting.is_some() || self.snap.focus.as_ref().is_some_and(|f| f.part == "Focus");
        self.face.quiet = calm && !self.snap.studio;
        let on = (self.prefs.follow_pointer && !calm, self.prefs.playful && !calm);
        self.play.reading = self.reading.then_some((self.caret, now.saturating_sub(self.typing_at)));
        if self.reading && !s.busy && self.face.mood != face::Mood::Neutral {
            self.face.react(face::Mood::Neutral, now, 50);
        }
        // joined to others, they may have something to do together: then it does nothing of its own
        let open = quiet && !self.hidden && self.ui.showing_face() && self.face.look.is_none() && self.party.is_none() && !self.face.showing_off() && !self.face.is_coming() && !self.face.knocking() && self.face.show().is_none() && self.face.posting().is_none();
        self.around.now = now;
        self.around.playful = self.prefs.playful;
        self.around.untouched = touch.is_none() && !self.touching;
        self.around.free = self.around.clear && open && room && !calm && !self.upd.on();
        self.around.answering = self.answers();
        // (its window says whether the box is wanted for anything else)
        self.around.boxed &= quiet && self.chat && !self.hidden && !calm && !self.inbox.on() && !self.asking && (self.team.hosting().is_some() || self.around.alone && self.team.group().is_none());
        let mut group = self.grp.tick(&self.team, &self.around);
        let used = !quiet || self.chat || touch.is_some() || !self.ui.showing_face() || self.party.is_some() || self.face.showing_off() || self.face.knocking();
        self.together(now, calm, used);
        if let Some(p) = self.upd.pose(now) {
            group = Some(p.nudge());
        }
        for m in self.grp.say.drain(..) {
            net::send(net::Cmd::Raw(m.to_string()));
        }
        let (free, room) = (free && group.is_none(), room && group.is_none());
        if group.is_some() && self.play.playing() && !self.reading {
            self.play.stop();
        }
        let (nudge, mood) = self.play.tick(now, self.pointer.map(|p| p.0), self.pointer.map_or((0, 0), |p| p.1), free, room, on);
        let (nudge, theirs) = group.filter(|_| open).map_or((nudge, None), |(n, m)| (Some(n), m));
        let (nudge, theirs) = self.batted.filter(|b| !b.shared()).map_or((nudge, theirs), |b| (Some(b.nudge().0), b.nudge().1));
        // (a mood is put on for as long as it's wanted)
        if theirs != self.grp_mood || theirs.is_some_and(|m| self.face.mood != m) {
            if let Some(m) = theirs {
                self.face.react(m, now, 60_000);
            } else if self.grp_mood == Some(self.face.mood) {
                self.face.react(face::Mood::Neutral, now, 50);
            }
            self.grp_mood = theirs;
        }
        if nudge.is_some() {
            // it wakes up for that
            self.face.stay_awake(now);
            if self.face.mood == face::Mood::Sleepy {
                self.face.react(face::Mood::Neutral, now, 50);
            }
        }
        self.face.play = nudge;
        if let Some((m, ms)) = mood {
            self.face.react(m, now, ms);
        }
    }

    /// Its part in what they all show for an update, or just for fun (grp/update/). `calm`: a meeting or a focus session is on.
    fn together(&mut self, now: u64, calm: bool, used: bool) {
        use update::live::{Sound, TOLD};
        let mut told = TOLD.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
        self.upd.speed = self.grp.set.big_speed as f32 / 100.0;
        let mine = self.eyes(); // (on its own, nobody has told it about itself)
        let me = self.team.me.clone();
        let (team, face, mates) = (&self.team, &self.face, &self.mates_own);
        let who = |id: &str| update::Who { look: team.get(id).map_or(mine, |m| m.eyes()), name: team.get(id).map_or(String::new(), |m| m.name.clone()) };
        let own = |id: &str| if id == team.me { face.own.face.clone() } else { mates.get(id).cloned() };
        self.inbox.hear(&told, (self.around.alone, team.hosting().is_some()), &me, &who, &own, now, self.around.clock);
        // (what's in the box is nothing to do with anybody's window)
        told.retain(|t| !matches!(t, update::live::Told::Go(g) if g.boxed));
        let ground = update::calls::Ground { tray: self.spot.tray, area: self.spot.area };
        self.upd.ground = ground;
        self.guests.hear(&told, &me, &who, ground, self.upd.speed, now, self.around.clock);
        if self.upd.hear(told, &me, &who, &own, self.spot.here, now, self.around.clock) {
            let (s, a) = (&self.spot, self.spot.area);
            // (a meeting or a full screen film doesn't stop it being shown, but nothing's moved about)
            let m = serde_json::json!({"t": "group", "do": "up_here", "x": s.here.at.0, "y": s.here.at.1, "side": s.here.side, "size": self.size(), "dpi": s.dpi,
                "area": [a.0, a.1, a.2, a.3], "free": self.around.clear && !used, "may": self.around.may && !calm, "shown": s.shown, "box": self.around.boxed});
            net::send(net::Cmd::Raw(m.to_string()));
        }
        self.upd_mid = self.upd.tick(&me, used, now);
        if self.upd.on() {
            self.stay();
            self.face.end_treat(now);
        }
        let fun = self.upd.for_fun() || self.inbox.for_fun();
        let loud = if fun { self.grp.set.big_sound } else { self.snap.upgrade_sound };
        let boxed = self.inbox.tick(now);
        for s in std::mem::take(&mut self.upd.sounds).into_iter().chain(boxed).filter(|_| loud) {
            match s {
                Sound::Coming(n) => audio::cue(audio::CUE_COMING + n),
                Sound::Done(n) => audio::cue(audio::CUE_UPDATED[n.clamp(1, 3) as usize - 1]),
                // (these are longer than what a cue can be: the bridge has them)
                Sound::Call(out) => net::send(net::Cmd::Raw(format!("{{\"t\":\"group\",\"do\":\"up_call\",\"out\":{out}}}"))),
                Sound::Part(n, p) => net::send(net::Cmd::Raw(format!("{{\"t\":\"group\",\"do\":\"up_sound\",\"n\":{n},\"p\":{p}}}"))),
            }
        }
        if std::mem::take(&mut self.inbox.off) | std::mem::take(&mut self.upd.off) {
            net::send(net::Cmd::Raw("{\"t\":\"group\",\"do\":\"up_off\"}".into()));
        }
    }

    /// The one of the group that's working out an answer or giving it, as the one that has their box knows.
    fn answers(&self) -> Option<String> {
        self.team.hosting().filter(|_| self.asking && !self.ui.listening() && !self.voiced)?;
        let who = self.log.last().and_then(|e| e.who.clone()).unwrap_or_default();
        Some(if who.is_empty() { self.team.me.clone() } else { who })
    }
    /// The same, as its place among the cards of the shared box, while there's nothing to read yet.
    pub fn thinker(&self) -> Option<usize> {
        let who = self.answers().filter(|_| self.log.last().is_some_and(|e| e.text.is_none()))?;
        self.team.cards().iter().position(|c| c.0.id == who)
    }
    /// Where everyone's eyes rest in their screens, in the order of the cards, and who has a face of their own.
    pub fn stands(&self) -> Vec<([crate::acts::Eye; 2], bool)> {
        const SIDE: usize = 240;
        self.team.cards().iter().map(|(m, _)| {
            let key = (m.theme, m.eye, m.upright);
            let own = if m.id == self.team.me { self.face.own.face.is_some() } else { self.mates_own.contains_key(&m.id) };
            if let Some(r) = self.rests.borrow().iter().find(|r| r.0 == key) {
                return (r.1, own);
            }
            let room = self.at_rest((theme_of(m.theme), u32::try_from(m.eye).ok().map(rgb565), m.upright), SIDE, true);
            let e = room.map_or([-1.0, 1.0].map(|d| crate::acts::Eye { x: 0.5 + 0.17 * d, y: 0.45, w: 0.23, h: 0.31, rot: 0.0 }), |e| {
                let k = 1.0 / SIDE as f32;
                crate::grp::shelf::leaning(m.eyes(), e.map(|e| crate::acts::Eye { x: e.x * k, y: e.y * k, w: e.w * k, h: e.h * k, rot: 0.0 }))
            });
            let mut l = self.rests.borrow_mut();
            if l.len() > 40 {
                l.clear();
            }
            l.push((key, e));
            (e, own)
        }).collect()
    }

    /// While the app is being updated, its face shows that, as the bot's does for its own. It can still be used: it goes
    /// back to it afterwards. It comes out for the start of it if it's waiting out of sight, but doesn't stay out.
    fn updating(&mut self, now: u64) {
        let coming = *link::COMING.lock().unwrap();
        if coming.is_some() && !self.update_seen {
            self.awake = now + LINGER;
            if !self.ui.in_conversation() && !self.ui.asking() {
                self.ui.home();
            }
        }
        self.update_seen = coming.is_some();
        if coming.is_some() {
            self.face.end_treat(now); // (that was only for fun)
        }
        let used = self.touching || self.chat || self.typed.is_some() || self.snap.busy || self.ui.card_kind().is_some() || self.ui.in_conversation() || audio::SPEAKING.load(Relaxed);
        let shows = !used && !self.calm() && !self.upd.on() && !self.hidden && !self.snap.studio && self.ui.showing_face() && !self.face.knocking() && !self.face.showing_off() && !self.face.partying();
        let coming = coming.filter(|_| shows);
        if coming.is_some() != self.face.is_coming() {
            self.still = None;
            if coming.is_some() {
                self.play.stop();
                self.face.about(&self.snap.name, version());
            }
        }
        self.face.coming(now, coming.map_or(0, |c| c.1), coming.map(|c| c.0));
        // what's heard all the time (the egg stirring, the power's hum) is too much here: this takes minutes, not seconds
        use face::fanfare::{BURST, PULSE, STIR};
        if let Some(n) = self.face.coming_sound(now, 100).filter(|n| self.snap.upgrade_sound && *n != STIR && !(PULSE..BURST).contains(n)) {
            audio::cue(audio::CUE_COMING + n);
        }
    }

    /// The face shows what the PC is doing, and any reaction the AI asked for.
    fn reactions(&mut self, now: u64) {
        use face::Mood as M;
        let (who, after) = (self.other(false), self.other(true));
        let (snap, face, mates) = (&self.snap, &mut self.face, &mut self.mates);
        if snap.busy != self.was_busy {
            self.was_busy = snap.busy;
            if snap.busy {
                feel(face, mates, &who, M::Curious, now, 120_000);
            } else {
                face.react(M::Neutral, now, 50);
                mates.values_mut().for_each(|m| m.face.react(M::Neutral, now, 50));
            }
        }
        if snap.msg_n != self.seen_msg {
            self.seen_msg = snap.msg_n;
            match snap.msg {
                Some((net::MsgKind::Error, _)) => audio::cue(audio::CUE_ERROR),
                Some(_) => feel(face, mates, &after, M::Happy, now, 2000),
                None => {}
            }
        }
        if snap.party_n != self.seen_party && face.show().is_none() {
            self.seen_party = snap.party_n;
            if !self.hidden && !face.knocking() && !face.is_coming() && face.party(now) {
                self.play.stop();
                self.party = Some(now);
                self.popped = false;
            }
        }
        if snap.news_n != self.seen_news && self.hidden {
            self.awake = now + LINGER; // it comes out for that
        } else if snap.news_n != self.seen_news && face.show().is_none() {
            self.seen_news = snap.news_n;
            face.about(&snap.name, snap.was);
            if !face.knocking() && face.updated(now, version(), snap.upgrade) {
                self.play.stop();
                if snap.upgrade_sound {
                    audio::cue(audio::CUE_UPDATED[snap.upgrade.clamp(1, 3) as usize - 1]);
                }
            }
        }
        // a task is due or coming up. (In the conversation box there's no room for the words.)
        let talking = snap.busy || self.typed.is_some() || audio::SPEAKING.load(Relaxed);
        let room = !self.chat && !self.hidden && !self.ui.showing_np(snap) && !face.is_coming();
        if let Some(rap) = self.ui.knock(snap, face, talking, room, now) {
            self.play.stop();
            let (ui::Rap::Knock(hard) | ui::Rap::Card(hard)) = rap;
            audio::cue(if hard { audio::CUE_KNOCK_HARD } else { audio::CUE_KNOCK });
            if matches!(rap, ui::Rap::Card(_)) {
                net::note_knock(self.ui.knock_text());
            }
            self.awake = now + LINGER;
        }
        if !self.popped && self.party.is_some_and(|t| now.saturating_sub(t) >= face::POP_MS) {
            self.popped = true;
            if face.partying() {
                audio::PARTY_SOUND.store(snap.party_s, Relaxed);
                audio::cue(audio::CUE_PARTY);
            }
        }
        if !face.partying() {
            self.party = None; // cut short by a question
        }
        if self.party.is_some_and(|t| now.saturating_sub(t) >= face::PARTY_MS) {
            self.party = None;
        }
        face.set_idle(snap.idle, now);
        self.play.set_idle(snap.idle, now);
        if snap.play_n != self.seen_play {
            self.seen_play = snap.play_n;
            match snap.play_what as u32 {
                n if crate::model::Idle::is_face(n) => {
                    self.play.stop();
                    face.show_idle(n, now);
                }
                n => {
                    if let Some(g) = crate::play::GAMES.get((n - crate::model::Idle::GAMES.min(n)) as usize).filter(|_| n >= crate::model::Idle::GAMES) {
                        self.play.start(*g, now);
                    }
                }
            }
            self.awake = now + LINGER;
        }
        if snap.sky_n != self.seen_sky {
            self.seen_sky = snap.sky_n;
            face.weather(snap.sky.0, now, snap.sky.1 as u64);
        }
        if snap.mood_n != self.seen_mood {
            self.seen_mood = snap.mood_n;
            const MOODS: [M; 12] = [M::Neutral, M::Happy, M::Wow, M::Angry, M::Sad, M::Sleepy, M::Love, M::Laugh, M::Curious, M::Wink, M::Yawn, M::Dizzy];
            feel(face, mates, &after, MOODS[(snap.mood.0 as usize).min(11)], now, snap.mood.1 as u64);
        }
        use net::CcState as C;
        let (cc, was) = (snap.cc_top(), self.cc_was);
        if cc != was {
            match cc {
                Some(C::Working) if !snap.busy => face.react(M::Curious, now, 600_000),
                Some(C::Waiting) => face.react(M::Wow, now, 1500),
                Some(C::Done) if was == Some(C::Working) || was == Some(C::Waiting) => {
                    face.react(M::Happy, now, 3000);
                    self.well_done = true;
                }
                _ if was == Some(C::Working) => face.react(M::Neutral, now, 50),
                _ => {}
            }
            self.cc_was = cc;
            self.cc_nudge = now;
        } else if cc == Some(C::Waiting) && now.saturating_sub(self.cc_nudge) > 6000 {
            self.cc_nudge = now;
            face.react(M::Wow, now, 1200);
        }
    }

    /// How far the window is off to the side as it shakes for a job that needs somebody (0.6 s), in ordinary pixels.
    pub fn nudged(&self, now: u64) -> f32 {
        let Some(t) = self.nudge.map(|n| now.saturating_sub(n) as f32 / 600.0).filter(|t| *t < 1.0) else { return 0.0 };
        7.0 * (1.0 - t) * (t * 5.0 * std::f32::consts::TAU).sin()
    }
    /// The task group it's in: its news, and the colour of the window's border.
    fn mark(&mut self, now: u64, touch: Option<(u16, u16)>) {
        let news = self.ui.mark(&self.snap, &mut self.face, now, touch);
        if let Some(m) = self.snap.mark.as_ref().filter(|m| news && !m.quiet && m.st == crate::model::MarkSt::Needs) {
            if m.shake {
                self.nudge = Some(now);
            }
            self.awake = now + LINGER;
        }
        if self.chat {
            self.face.glance = None;
        }
        let tint = self.ui.mark_edge(&self.snap, now);
        if self.tint != tint {
            self.tint = tint;
            self.screen.dirty = true;
        }
    }

    fn draw(&mut self, now: u64, touch: Option<(u16, u16)>) {
        if self.hidden {
            return;
        }
        let (ui, face, scr, snap) = (&mut self.ui, &mut self.face, &mut self.screen, &self.snap);
        let k = scr.k();
        let coming = face.is_coming();
        let np = ui.showing_np(snap) && !self.chat && !coming && face.show().is_none();
        if np != self.np_was {
            self.np_was = np;
            ui.invalidate();
            self.still = None;
        }
        if !ui.showing_face() || np {
            face.end_treat(now);
        }
        if snap.art_n != self.art_seen {
            self.art_seen = snap.art_n;
            ui.invalidate();
        }
        if ui.showing_face() && !np {
            if std::mem::take(&mut ui.face_needs_clear) {
                self.still = None;
            }
            // the status bar sits over the face, except while the face shows "!" or "?" up there
            // (a timer, a call or a lost link: without one there's no bar at all)
            let news = snap.timer.is_some() || !snap.call.is_empty() || snap.link != net::Link::Online;
            face.room = !news && ui.sign_rows(snap).is_none() && !ui.mail_pill(snap);
            if !face.room {
                face.end_treat(now);
            }
            let sign = if self.chat || ui.face_listening() || ui.face_thinking() || self.typed.is_some() || face.showing_off() || coming { None } else { ui.sign_rows(snap) };
            let bar = sign.is_none() && news && !(self.chat || ui.face_listening() || ui.face_thinking() || self.typed.is_some() || face.showing_off() || coming);
            // the task group's pill, where the bar would be
            let pill = !bar && sign.is_none() && !self.chat && !ui.face_listening() && !ui.face_thinking() && self.typed.is_none() && !face.showing_off() && !coming && !face.partying() && !face.knocking() && ui.mark_pill(snap, now);
            let look = if pill { ui.mark_look(snap, now).1 } else { None };
            let new_mark = self.mark_look != look;
            self.mark_look = look;
            face.top_reserved = sign.map_or(if pill { ui::MARK_ROWS } else if bar { ui::BAR_ROWS } else { 0 }, |s| s.0);
            let marquee = !self.chat && !ui.mail_pill(snap) && ui.showing_marquee(snap, now) && !face.showing_off() && !coming;
            let words = face.knock_words(now);
            // who has been asked, while several AIs think
            let asked = snap.all.as_ref().filter(|r| r.shown.is_none() && !self.chat && !coming && (ui.face_thinking() || self.typed.is_some())).map(|_| snap.all_n);
            let words = words.filter(|_| asked.is_none());
            // Intercom's line: something's waiting, or two have just been paired
            let mail = (sign.is_none() && asked.is_none() && words.is_none() && !self.chat && !coming && self.typed.is_none() && !face.showing_off() && ui.mail_pill(snap)).then_some(snap.mail.n);
            let new_mail = std::mem::replace(&mut self.mail_up, mail) != mail;
            let new_asked = std::mem::replace(&mut self.asked_up, asked) != asked;
            // "No Internet", in the same place
            let offline = sign.is_none() && asked.is_none() && words.is_none() && mail.is_none() && !self.chat && !coming && self.typed.is_none() && face.show().is_none() && !face.partying() && ui.net_label(snap, face);
            let new_label = std::mem::replace(&mut self.label_up, offline) != offline;
            let marquee = marquee && !offline;
            // several Companions: whose face it is, under the eyes, unless something else needs the room
            let free = !self.chat && sign.is_none() && asked.is_none() && words.is_none() && mail.is_none() && !offline && !marquee && !coming && !face.showing_off() && !face.partying() && face.show().is_none();
            let tag = if free && self.team.several() { self.team.mine().map(|m| (m.name.clone(), m.ai.clone(), m.main)) } else { None };
            let retagged = self.tagged != tag;
            self.tagged = tag;
            face.bottom_reserved = if let Some(s) = sign { s.1 } else if self.tagged.is_some() { face::H - TAG_Y } else if asked.is_some() || mail.is_some() || offline { face::H - ui::ASKED_Y } else if words.is_some() { face::H - ui::KNOCK_Y } else if marquee { (ui::MARQUEE_STRIPS * 16) as i32 } else { 0 };
            if bar != self.bar_was {
                self.bar_was = bar;
                self.bar_drawn = 0;
                self.still = None;
            }
            // (the PC is busy with the update: 30 pictures a second will do)
            if coming && self.still.is_some() && now.saturating_sub(self.coming_drawn) < 30 {
                return;
            }
            self.coming_drawn = now;
            let still = face.still::<FINE>(now, touch);
            let mut fresh_bar = false;
            if bar && (self.bar_drawn == 0 || now.saturating_sub(self.bar_drawn) >= 250) {
                self.bar_drawn = now.max(1);
                let was = scr.bar.data().to_vec();
                scr.bar.fill(tiny_skia::Color::BLACK);
                ui.draw_bar_whole(&mut Strip::on(scr.bar.as_mut(), k), snap, now);
                fresh_bar = was != scr.bar.data();
            }
            let toys = !self.play.extras.is_empty() || self.grp.draws();
            let toys_now = std::mem::replace(&mut self.played, toys) || toys;
            // (the sign counts in seconds: a new picture when the second changes)
            let tick = sign.map_or(0, |_| now / 1000 + 1);
            let ticked = std::mem::replace(&mut self.sign_at, tick) != tick;
            if !retagged && !fresh_bar && !ticked && !new_asked && !new_mail && !new_label && !new_mark && !toys_now && !marquee && words.is_none_or(|up| up == self.words_up) && self.still.as_ref().is_some_and(|s| s.same(&still)) {
                return;
            }
            self.words_up = words.unwrap_or(0);
            if still.card_from().is_some() {
                if self.card.as_ref().is_none_or(|c| c.width() != scr.pm.width()) {
                    self.card = Pixmap::new(scr.pm.width(), scr.pm.height());
                    ui.invalidate();
                }
                if let Some(c) = self.card.as_mut().filter(|_| ui.card_whole(None, now)) {
                    c.fill(tiny_skia::Color::BLACK);
                    ui.card_whole(Some(&mut Strip::on(c.as_mut(), k)), now);
                }
            }
            paint_over(face, &still, &mut scr.pm, self.card.as_ref());
            // (the firefly isn't kept in by the window: win.rs draws it over everything)
            let inside: Vec<_> = self.play.extras.iter().filter(|e| !matches!(e, crate::play::Extra::Glow { .. })).copied().collect();
            crate::play::draw(&inside, &mut scr.pm);
            crate::grp::idle::carry(&mut scr.pm, self.grp.by);
            self.still = Some(still);
            if bar {
                let n = scr.bar.data().len();
                scr.pm.data_mut()[..n].copy_from_slice(scr.bar.data());
            }
            if marquee {
                ui.draw_marquee_whole(&mut Strip::on(scr.pm.as_mut(), k), snap, now);
            }
            if pill {
                ui.draw_mark_pill(&mut Strip::on(scr.pm.as_mut(), k), snap, now);
            }
            if sign.is_some() {
                ui.draw_sign(&mut Strip::on(scr.pm.as_mut(), k), snap, now);
            }
            if asked.is_some() && sign.is_none() {
                ui.draw_asked_whole(&mut Strip::on(scr.pm.as_mut(), k), snap);
            }
            if mail.is_some() {
                ui.draw_mail_pill(&mut Strip::on(scr.pm.as_mut(), k), snap);
            }
            if offline {
                ui.draw_net_label(&mut Strip::on(scr.pm.as_mut(), k));
            }
            if let Some(up) = words.filter(|_| sign.is_none()) {
                ui.draw_knock_whole(&mut Strip::on(scr.pm.as_mut(), k), up);
            }
            if let Some((name, ai, main)) = &self.tagged {
                name_tag(&mut scr.pm, k, name, ai, *main);
            }
            self.grp.draw(&self.team, &mut scr.pm);
            scr.dirty = true;
        } else if ui.needs_draw(snap, now) {
            self.still = None;
            scr.pm.fill(tiny_skia::Color::BLACK);
            ui.draw_whole(&mut Strip::on(scr.pm.as_mut(), k), snap, now);
            scr.dirty = true;
        }
    }
}
