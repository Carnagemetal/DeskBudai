//! The conversation box: a small chat window with the bot. Messages run down it one under another, each
//! with a picture, a name and the time; there's a field to type in along the bottom, and the bot's eyes in the top right corner, following what's going on. It takes
//! the place of the small DeskBudai while it's open.

use crate::bubble::{FONT, LINE, arrow, paint, plain, thoughts, wrap};
use crate::engine::{Entry, WHOLE};
use crate::gfx::{measure, rounded, words};
use crate::team::Member;
use crate::skin::{FIELD, R, SHADOW, cover, shade};
use crate::pics::{Pic, Tray};
use tiny_skia::{FillRule, Pixmap, PixmapPaint, Stroke, Transform};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone {
    Out,
    /// drag to move
    Header,
    Close,
    New,
    /// the words go, the AI remembers
    Clear,
    Undo,
    /// hold to talk
    Face,
    /// one of the Companions in the group: the next message goes to it; dragged along the row it changes places, and out of
    /// the box, it leaves
    Member(usize),
    Mic,
    Field,
    /// Pictures in Chat: add some, take one that waits out again, send them with what's typed; and, when the local model
    /// can't see them, have one that can look, or the main Companion's cloud AI
    Plus,
    PicOff(usize),
    SendPics,
    Eyes(bool),
    /// Ask All AIs: ask all of them, and whether they compare notes
    AskAll,
    Compare,
    /// Linked Screens: open or shut the list, send the chat to that screen, and what to do with a page that has come
    SendTo,
    Send(usize),
    /// Task Groups: open or shut the list under the name, start that one, end the one that's on, or change them in the app
    Tasks,
    Task(usize),
    EndTask,
    EditTasks,
    KeepIt,
    SendBack,
    /// the microphone's place, while something is being worked out: stop it
    Stop,
    /// what an AI wants to do: allow it or not
    Allow(bool),
    /// a card with buttons of its own: which was pressed
    Pick(u8),
    /// under something made: which one, and Open (0), Show in Folder (1), Copy (2) or Another One (3)
    Made(u32, u8),
    /// read the answers to typed questions out too
    Speak,
    /// an answer that was stopped or went wrong (question n): ask it again, put it back in the field, or ask another of the
    /// Companions, from a list
    Again(usize),
    Edit(usize),
    Another(usize),
    AskThem(usize),
    /// stop reading out, and copy the words that are marked
    Hush,
    CopyMarked,
    /// one of the answers to question n (WHOLE the only one, 0 the agreed one, then each AI's): read it, copy it, carry on
    /// with that AI
    Hear(usize, u8),
    Copy(usize, u8),
    CarryOn(usize, u8),
    /// open or shut each AI's own answer, under the agreed one
    Each(usize),
    /// the steps of question n: click to open or close them
    Steps(usize),
    Body,
    /// a web address: click to open it
    Link(usize),
    /// drag to resize: 1 the left edge, 2 the top, 4 the right, 8 the bottom, and a corner is two of them
    Edge(u8),
    /// open or shut the side bar
    Side,
    /// the side bar and the history: this chat, an old one, every one
    ThisChat,
    /// one Companion's chat, by its place on the cards of a group
    Whose(usize),
    Open(u64),
    History,
    Back,
    Carry(u64),
    Delete(u64),
    /// Intercom: open or shut it, pick someone, back to them all, send what's typed as an alert, play a
    /// voice note, and a card's buttons (or the card itself, to put it away)
    Intercom,
    Person(usize),
    People,
    /// to announce something, to choose who hears it, and one of those to choose from
    Announce,
    Picks,
    Tick(usize),
    Alert,
    PlayNote(usize),
    MailTap(usize),
    MailShut,
    /// the same of an announcement's plain card, and of a film's; anywhere else in a film
    NewsTap(usize),
    NewsShut,
    FilmTap(usize),
    Film,
    /// coding jobs: something in the side bar's Jobs, or on a job's page (jobs.rs)
    Jobs(crate::jobs::Tap),
}

// in ordinary (100%) pixels
const HEAD: f32 = 116.0;
const FOOT: f32 = 66.0;
/// Compare Notes and Ask All, over the field, when there are two or more AIs to ask.
const ASK_ROW: f32 = 40.0;
const SIDE: f32 = 18.0;
const ROUND: f32 = 20.0;
const PAD_X: f32 = 13.0;
const PAD_Y: f32 = 8.0;
/// Messages start this far in, past the picture beside them.
const IN: f32 = 62.0;
const PIC: f32 = 34.0;
/// Behind the messages, a little lighter than the black behind the eyes.
const PAPER: (u8, u8, u8) = (22, 23, 29);
/// The eyes' corner: the middle of the bot's screen, this big.
const FACE_W: f32 = 168.0;
const FACE_H: f32 = 98.0;
/// The side bar, beside the box, and the room its button takes beside the field.
pub const SIDE_W: f32 = 236.0;
const BTN: f32 = 48.0;
/// The + button beside that, and what's over the field while pictures wait: them, and what to do when nobody can see them.
const PLUS: f32 = 46.0;
const PICS_ROW: f32 = 74.0;
const BLIND: f32 = 98.0;

/// What the box is showing.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum View {
    #[default]
    Chat,
    /// every chat there's been
    List,
    /// one of them
    One(u64),
    /// Intercom: who there is, and what's been said with one of them
    People,
    Person,
    /// Send To: who an announcement goes to
    Picks,
    /// Coding jobs: the one that's open, a new one, the project's notes
    Job,
    JobNew,
    Notes,
}
impl View {
    pub fn intercom(self) -> bool {
        matches!(self, View::People | View::Person | View::Picks)
    }
}
/// An old chat in a list.
#[derive(Clone, PartialEq, Default)]
pub struct Row {
    pub id: u64,
    pub title: String,
    /// the end of it
    pub under: String,
    pub when: String,
    pub day: String,
}
/// Something that's going on now.
#[derive(Clone, PartialEq, Default)]
pub struct Live {
    /// "" the bot's own chat
    pub icon: &'static str,
    pub title: String,
    pub under: String,
    /// 1 needs you, 2 working
    pub dot: u8,
}
#[derive(Clone, PartialEq, Default)]
pub struct Data {
    pub active: Vec<Live>,
    pub recent: Vec<Row>,
    pub list: Vec<Row>,
    pub one: Vec<Entry>,
    pub searching: bool,
}
pub const LEAST: (u16, u16) = (376, 400);
/// Intercom's button at the top.
const INTERCOM_W: f32 = 98.0;
/// A page from a bot, with its two buttons, takes this much of the conversation.
const CAME: f32 = 296.0;

/// The Companions of a group stand in a row on a shelf under the name at the top: how tall their places are, and the room
/// between two rows of them.
const CARD: f32 = 76.0;
const CARD_GAP: f32 = 8.0;
/// The one that's picked has bigger eyes than the rest: this much of the bot's screen, when there's room for it. (Nothing
/// of a face is ever outside its own place.)
const PICKED: f32 = 96.0;
const REST: f32 = 67.0;
/// The middle of the eyes, down from the top of the place, and the base of the name.
const EYES_Y: f32 = 27.0;
const NAMED: f32 = 58.0;

/// What an AI wants to do, to be allowed or not.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Allow {
    pub id: u32,
    /// the AI's name
    pub ai: String,
    pub title: String,
    pub text: String,
    /// only part of it is in `text`, so it can only be denied here
    pub part: bool,
    /// it's to send these pictures to a cloud AI
    pub pics: Option<Vec<Pic>>,
    /// a card with its own heading and buttons (what bots may do)
    pub head: String,
    pub choices: Vec<String>,
}

/// What's going on, as the engine has it.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Now {
    /// something is being worked out, and can be stopped
    pub stop: bool,
    /// the answer that's being read out
    pub hearing: Option<(usize, u8)>,
    /// all of them are asked, so the main one leads
    pub leading: bool,
    /// the other Companions the last question could go to
    pub others: Vec<(String, String)>,
    /// what the local AI wants Allow for: the question's number, what it is, and more about it
    pub allow: Option<Allow>,
    /// the internet is away
    pub offline: bool,
}
/// A place in the words: which line of them all, and how many letters in.
pub type Spot = (usize, usize);
/// What the mouse is doing in it.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Held {
    /// the words that are marked, from where to where, and whether they still are being
    pub marked: Option<(Spot, Spot)>,
    pub marking: bool,
    /// the list under Ask Another is open, for this question
    pub another: Option<usize>,
    /// it's over the speaker button
    pub tip: bool,
    /// one of the group is being dragged along: which, by how much (ordinary pixels), and to which place
    pub drag: Option<(usize, (f32, f32), usize)>,
    /// where each of them is while they move over, and how far each has grown to being the one that's picked
    spots: Vec<(f32, f32)>,
    lift: Vec<f32>,
    /// a group's animations: the line under the one that's picked is on its way from one to another, how far the side bar's
    /// button is pressed (ordinary pixels), and how much of what's on the side bar has faded
    line: Option<(usize, usize, f32)>,
    press: f32,
    fade: f32,
}

pub struct Chat {
    /// what you call the bot
    pub name: String,
    pub now: Now,
    pub held: Held,
    /// it was just cleared: say so, and offer to undo it
    pub cleared: bool,
    /// Pictures in Chat: those that wait
    pub tray: Tray,
    /// Ask All AIs: which there are and whether they compare notes, and whether the next question goes to all of them
    pub ask: (crate::link::AllSet, bool),
    /// the answer that has just been copied
    pub copied: Option<(usize, u8)>,
    /// joined into a group: each of them, and whether the next message goes to it; their faces (this one's own is drawn as
    /// usual), and which is this one
    pub team: Vec<(Member, bool)>,
    pub faces: Vec<Pixmap>,
    pub mine: usize,
    /// the one of them whose chat is on show (None: everyone's), and its last chat from before they joined
    pub only: Option<String>,
    pub before: Vec<Entry>,
    /// Linked Screens: where the chat can be sent, whether that list is open, and a page that has come: where from, its
    /// picture, and a number that changes with it
    pub to: Vec<String>,
    pub menu: bool,
    /// Task Groups: all of them, the one that's on here, whether that list is open, and where it is (in the window's pixels)
    pub tasks: (Vec<crate::team::Task>, Option<crate::team::InTask>, bool),
    tasks_at: Option<R>,
    pub came: Option<(String, Pixmap, u32)>,
    /// Intercom: who there is and what's been said, a card that has come, and something said in passing
    pub mail: crate::mail::Intercom,
    /// Coding jobs, as the engine has them
    pub jobs: crate::jobs::Jobs,
    /// a letter on its way out of the box or in, and Intercom's card by itself while it opens out of that, with its middle
    pub batted: Option<crate::batted::Batted>,
    card_pm: Option<(Pixmap, (f32, f32))>,
    pub letter: crate::model::Mail,
    pub note: String,
    /// size without the shadow
    pub size: (u16, u16),
    /// how much of the side bar is showing, 0 to SIDE_W (it slides)
    pub slide: f32,
    pub view: View,
    pub data: Data,
    /// the chat whose Delete has been clicked once
    pub sure: Option<u64>,
    /// how far down the history is scrolled, in real pixels
    down: f32,
    k: f32,
    /// how far up from the end it's scrolled, in real pixels
    up: f32,
    most: f32,
    /// an animation of the box's own that's playing
    pub act: Option<crate::acts::Run>,
    /// the side bar being shoved open or shut: how, and seconds since it began
    pub shove: Option<(crate::acts::Shove, f32)>,
    /// what a group is doing together here; where everyone's eyes rest in their screens (a screen being 1 wide), and who has a
    /// face of their own instead
    pub grp: crate::grp::boxed::Boxed,
    pub rests: Vec<([crate::acts::Eye; 2], bool)>,
    /// a film that plays in it (film/live.rs), and whether its own eyes are a face of its own
    pub film: Option<crate::film::live::Reel>,
    pub own: bool,
    /// an announcement that has come without a film
    pub news: Option<crate::film::live::News>,
    /// Intercom's card with this number isn't drawn: a film has it
    pub hide_mail: u32,
    /// what's in the picture of the messages: the parts they're drawn from, and where each message is; how often it has been
    /// painted, and for which view
    blocks: Vec<Block>,
    pub msgs: Vec<Message>,
    pub paints: u32,
    pub painted: View,
    /// something they show together, in place of the shelf, and how far it has taken over
    pub stage: Option<(Pixmap, f32)>,
    /// or over all of the box down to the field, with everyone's eyes in it and not on the shelf
    pub whole: Option<Pixmap>,
    /// the eyes' colour and style, and where they rest, for those
    pub look: crate::spring::Eyes,
    pub typed: usize,
    /// the eyes in the bot's screen at rest, and as they were when the animation began (its own pixels)
    pub rest_px: Option<[crate::spring::Eye; 2]>,
    pub from_px: Option<[crate::spring::Eye; 2]>,
    /// everything but the eyes, and what it was drawn for
    layer: Option<Pixmap>,
    /// the same, as the window wants it: only the eyes are drawn afresh on it for each picture
    flat: Vec<u32>,
    drawn: Option<(Vec<Entry>, &'static str, String, u64, (u16, u16), u32, i32, String, bool)>,
    drawn_more: Option<(i32, View, Data, Option<u64>, (crate::link::AllSet, bool), Option<(usize, u8)>, Vec<(Member, bool)>, (Vec<String>, bool, Option<u32>, (Vec<crate::team::Task>, Option<crate::team::InTask>, bool)), (crate::mail::Intercom, (u32, u32, Option<crate::film::live::News>), String), (Option<String>, Vec<Entry>), (Now, Held, bool, Tray), crate::jobs::Jobs)>,
    /// the lines of words on show (in the window's pixels), and all there are, with what goes between each and the next
    lines: Vec<Line>,
    said: Vec<(String, &'static str)>,
    zones: Vec<(R, Zone)>,
    /// where the links on show go
    links: Vec<String>,
    /// the box alone, with its zones: only the side bar is drawn again while that slides
    inner: Option<(Pixmap, Vec<(R, Zone)>)>,
    /// how far out and how faded the side bar was when it was last put beside it, and how far right that has moved the rest
    beside_at: Option<(u32, u32)>,
    moved: f32,
}

impl Chat {
    pub fn new(size: (u16, u16)) -> Chat {
        Chat { name: "DeskBudai".into(), now: Default::default(), held: Default::default(), jobs: Default::default(), lines: vec![], said: vec![], cleared: false, tray: Default::default(), ask: Default::default(), copied: None, team: vec![], faces: vec![], mine: 0, only: None, before: vec![], to: vec![], menu: false, tasks: Default::default(), tasks_at: None, came: None, mail: Default::default(), batted: None, card_pm: None, letter: Default::default(), note: String::new(), size: (size.0.max(LEAST.0), size.1.max(LEAST.1)), slide: 0.0, view: View::Chat, data: Default::default(), sure: None, act: None, shove: None, grp: Default::default(), rests: vec![], film: None, own: false, news: None, hide_mail: 0, blocks: vec![], msgs: vec![], paints: 0, painted: View::Chat, stage: None, whole: None, look: crate::spring::Eyes { theme: 2, col: (246, 246, 248), upright: false }, typed: 0, rest_px: None, from_px: None, down: 0.0, drawn_more: None, k: 1.0, up: 0.0, most: 0.0, layer: None, flat: vec![], drawn: None, zones: vec![], links: vec![], inner: None, beside_at: None, moved: 0.0 }
    }
    /// The window with its shadow, in real pixels.
    pub fn window(&self, dpi: u32) -> (usize, usize) {
        let k = dpi as f32 / 96.0;
        (((self.size.0 as f32 + self.slide + 2.0 * SHADOW) * k).round() as usize, ((self.size.1 as f32 + 2.0 * SHADOW) * k).round() as usize)
    }
    /// How big to draw the bot's screen for the corner.
    pub fn face_side(dpi: u32) -> usize {
        (FACE_W * dpi as f32 / 96.0).round() as usize
    }
    /// Where the top left corner of the bot's screen would be, from the box's own (some of it is cut off).
    pub fn face_from(&self, dpi: u32) -> (f32, f32) {
        let k = dpi as f32 / 96.0;
        let (f, m, side) = (self.face_box(k), SHADOW * k, self.side(dpi));
        (f.x + self.slide * k - m, f.y - m - (side.saturating_sub(f.h as usize) * 46 / 100) as f32)
    }
    /// How big to draw it now: smaller on the shelf of a group.
    /// The same, at the size it was last drawn.
    pub fn wide(&self) -> usize {
        self.side((self.k * 96.0).round() as u32)
    }
    pub fn side(&self, dpi: u32) -> usize {
        if self.team.is_empty() { Self::face_side(dpi) } else { self.its_side(self.mine, dpi as f32 / 96.0) }
    }
    /// The same for each one on the shelf.
    pub fn sides(&self, dpi: u32) -> Vec<usize> {
        (0..self.team.len()).map(|n| self.its_side(n, dpi as f32 / 96.0)).collect()
    }
    fn its_side(&self, n: usize, k: f32) -> usize {
        let to = self.held.lift.get(n).copied().unwrap_or(f32::from(self.team.get(n).is_some_and(|m| m.1)));
        ((REST + (PICKED - REST) * to).min(self.card(n).w) * k).round() as usize
    }
    /// The top of the box is this much taller with the cards of a group.
    pub fn taller(&self) -> f32 {
        shelf(self.team.len(), self.size.0 as f32).last().map_or(0.0, |c| c.y + c.h - CARDS_Y + CARD_GAP)
    }
    /// Room for a stage where the shelf is, in real pixels: how wide and how high.
    pub fn stage_room(&self, dpi: u32) -> (usize, usize) {
        let k = dpi as f32 / 96.0;
        (((self.size.0 as f32 - 3.0) * k) as usize, ((self.head() - 3.0) * k) as usize)
    }
    /// The same for one over the messages as well: how wide and high, and where the messages begin.
    pub fn whole_room(&self, dpi: u32) -> ((usize, usize), usize) {
        let k = dpi as f32 / 96.0;
        let (top, foot) = self.body_span();
        (((((self.size.0 as f32 - 3.0) * k) as usize), ((foot - 1.5) * k) as usize), ((top - 1.5) * k) as usize)
    }
    /// Nothing in it needs an answer or is being used, so that one over the messages would be in nobody's way: no question for
    /// you, no page that has come, no list that's open.
    pub fn may_be_filled(&self) -> bool {
        let n = &self.now;
        let busy = n.stop || n.hearing.is_some() || n.allow.is_some() || self.menu || self.held.another.is_some() || self.held.marked.is_some();
        !busy && self.came.is_none() && self.sure.is_none() && self.note.is_empty() && (self.letter.n == 0 || self.letter.kind.is_empty()) && self.news.is_none() && !self.tasks.2 && !self.tray.some() && !self.tray.making
    }
    /// Where everyone's eyes are in that, and how big their windows are there, in 250ths.
    pub fn whole_eyes(&self, me: &str, dpi: u32) -> Vec<(String, (f32, f32), f32)> {
        let k = dpi as f32 / 96.0;
        let one = |id: &str, f: R, side: usize| {
            let s = side as f32 / 250.0;
            (id.to_string(), (f.x - (SHADOW + 1.5) * k + 125.0 * s, f.y - (SHADOW + 1.5) * k - skip(side, f.h as usize) as f32 + 107.5 * s), s)
        };
        if self.team.is_empty() {
            return vec![one(me, self.face_box(k), self.side(dpi))];
        }
        self.team.iter().enumerate().map(|(n, m)| one(&m.0.id, self.card_face(n, k), self.its_side(n, k))).collect()
    }
    fn head(&self) -> f32 {
        HEAD + self.taller() + self.row()
    }
    /// In a narrow box it's a little closer to the eyes.
    fn nearer(&self) -> f32 {
        if self.team.is_empty() && self.to.is_empty() && self.size.0 < 416 { 16.0 } else { 0.0 }
    }
    /// Where Intercom's button goes: beside the eyes (and Send To) if there's room for it, else on a row of its own.
    fn row(&self) -> f32 {
        let left = self.size.0 as f32 - if self.to.is_empty() { 0.0 } else { 96.0 } - INTERCOM_W - if self.team.is_empty() { FACE_W + 8.0 } else { SIDE };
        if self.mail.on && left + self.nearer() < 140.0 { 36.0 } else { 0.0 }
    }
    /// The eyes' room, in the corner or on this one's card, and the same on any card. In real pixels.
    fn face_box(&self, k: f32) -> R {
        if self.team.is_empty() { face_at(self.size, k) } else { self.card_face(self.mine, k) }
    }
    pub(crate) fn card_face(&self, n: usize, k: f32) -> R {
        let c = self.card(n);
        let side = self.its_side(n, k) as f32;
        let h = (side * FACE_H / FACE_W).round();
        R { x: ((SHADOW + c.x + c.w / 2.0) * k - side / 2.0).round(), y: ((SHADOW + c.y + EYES_Y) * k - h / 2.0).round(), w: side, h }
    }
    /// Where the top left corner of one's whole screen would be, from the box's own, and how wide that is, in real pixels.
    pub fn slice(&self, n: usize, k: f32) -> (f32, f32, usize) {
        let (f, side) = (self.card_face(n, k), self.its_side(n, k));
        (f.x - SHADOW * k, f.y - SHADOW * k - skip(side, f.h as usize) as f32, side)
    }
    /// One's place on the shelf, wherever it is just now. In ordinary pixels.
    fn card(&self, n: usize) -> R {
        let c = shelf(self.team.len(), self.size.0 as f32).into_iter().nth(n).unwrap_or(R { x: 0.0, y: 0.0, w: 0.0, h: 0.0 });
        self.held.spots.get(n).map_or(c, |s| R { x: s.0, y: s.1, ..c })
    }
    /// One of them is dragged along by this much, in real pixels: the others make room. (The main one stays where it is.)
    pub fn drag_card(&mut self, n: usize, by: (i32, i32)) {
        let l = shelf(self.team.len(), self.size.0 as f32);
        let Some(c) = l.get(n).filter(|_| self.can_move(n)) else { return };
        let by = (by.0 as f32 / self.k, by.1 as f32 / self.k);
        let (x, y) = (c.x + by.0, c.y + by.1);
        let first = usize::from(self.team[0].0.main);
        let to = (first..l.len()).min_by(|a, b| (l[*a].x - x).hypot(l[*a].y - y).total_cmp(&(l[*b].x - x).hypot(l[*b].y - y))).unwrap_or(n);
        self.held.drag = Some((n, by, to));
    }
    pub fn can_move(&self, n: usize) -> bool {
        self.team.len() > 2 && self.team.get(n).is_some_and(|m| !m.0.main)
    }
    /// It's let go: the order they're in now, if that has changed.
    pub fn drop_card(&mut self) -> Option<Vec<String>> {
        let (n, _, to) = self.held.drag.take()?;
        if n == to {
            return None;
        }
        fn put<T>(l: &mut Vec<T>, from: usize, to: usize) {
            if from < l.len() && to < l.len() {
                let x = l.remove(from);
                l.insert(to, x);
            }
        }
        let me = self.team.get(self.mine).map(|m| m.0.id.clone());
        put(&mut self.team, n, to);
        put(&mut self.faces, n, to);
        put(&mut self.held.spots, n, to);
        put(&mut self.held.lift, n, to);
        self.mine = self.team.iter().position(|m| Some(&m.0.id) == me.as_ref()).unwrap_or(0);
        Some(self.team.iter().map(|m| m.0.id.clone()).collect())
    }
    /// They move over, and the one that's picked grows, a little at a time. False: all is still.
    pub fn ease(&mut self, dt: u64) -> bool {
        let n = self.team.len();
        let near = 1.0 - (-(dt.min(60) as f32) / 55.0).exp();
        let l = shelf(n, self.size.0 as f32);
        if self.held.lift.len() != n {
            self.held.lift = self.team.iter().map(|m| f32::from(m.1)).collect();
        }
        let mut moved = false;
        // (while one takes over from another, that says how big they are)
        let sizes = if self.held.line.is_some() { 0 } else { n };
        for (v, m) in self.held.lift.iter_mut().zip(&self.team).take(sizes) {
            let to = f32::from(m.1);
            if *v != to {
                *v = if (to - *v).abs() < 0.02 { to } else { *v + (to - *v) * near };
                moved = true;
            }
        }
        if self.held.drag.is_none() && self.held.spots.is_empty() {
            return moved;
        }
        if self.held.spots.len() != n {
            self.held.spots = l.iter().map(|c| (c.x, c.y)).collect();
        }
        let mut still = self.held.drag.is_none();
        for (i, s) in self.held.spots.iter_mut().enumerate() {
            let to = match self.held.drag {
                Some((from, by, _)) if from == i => {
                    *s = (l[i].x + by.0, l[i].y + by.1);
                    continue;
                }
                Some((from, _, to)) if from < i && i <= to => i - 1,
                Some((from, _, to)) if to <= i && i < from => i + 1,
                _ => i,
            };
            let to = (l[to].x, l[to].y);
            if (to.0 - s.0).abs() + (to.1 - s.1).abs() < 0.3 {
                *s = to;
            } else {
                *s = (s.0 + (to.0 - s.0) * near, s.1 + (to.1 - s.1) * near);
                still = false;
            }
        }
        if still {
            self.held.spots.clear();
        }
        true
    }

    // ---- marking words with the mouse, to copy them
    /// The place in the words nearest to here.
    pub fn spot(&self, x: i32, y: i32) -> Option<Spot> {
        let (x, y) = (x as f32, y as f32);
        let l = self.lines.iter().min_by(|a, b| a.off(y).total_cmp(&b.off(y)))?;
        Some((l.n, l.letters(x)))
    }
    /// The mouse is over words, rather than the paper beside them.
    pub fn on_words(&self, x: i32, y: i32) -> bool {
        self.film.is_none() && self.lines.iter().any(|l| l.off(y as f32) == 0.0 && (x as f32) > l.x - 6.0 * self.k && (x as f32) < l.x + l.upto(usize::MAX) + 10.0 * self.k)
    }
    /// The top and the bottom of where the messages are, in the window's pixels.
    pub fn paper(&self, dpi: u32) -> (f32, f32) {
        let k = dpi as f32 / 96.0;
        ((SHADOW + self.head()) * k, (SHADOW + self.size.1 as f32 - self.foot()) * k)
    }
    /// The words that are marked.
    pub fn marked(&self) -> Option<String> {
        let (a, b) = in_order(self.held.marked?)?;
        let mut out = String::new();
        for (n, (t, glue)) in self.said.iter().enumerate().take(b.0 + 1).skip(a.0) {
            let (from, to) = (if n == a.0 { a.1 } else { 0 }, if n == b.0 { b.1 } else { usize::MAX });
            out.extend(t.chars().take(to).skip(from));
            if n < b.0 {
                out.push_str(glue);
            }
        }
        Some(out).filter(|t| !t.trim().is_empty())
    }
    pub fn hit(&self, x: i32, y: i32) -> Zone {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        if let Some(f) = self.film.as_ref().filter(|f| !f.run.skipped() && !self.tasks.2) {
            if let Some(i) = f.tapped(x, y) {
                return Zone::FilmTap(i);
            }
            // (nothing is where it was in the messages)
            let r = self.room();
            if x > r.at.0 && x < r.at.0 + r.size.0 && y > r.at.1 + r.body.0 && y < r.at.1 + r.body.1 {
                return Zone::Film;
            }
        }
        self.zones.iter().find(|(r, _)| r.dist(0.0, x, y) <= 0.0).map_or(Zone::Out, |z| z.1)
    }
    pub fn link(&self, i: usize) -> Option<&str> {
        self.links.get(i).map(|l| l.as_str())
    }
    /// Where the words being typed go, in the window's real pixels.
    pub fn text_box(&self, dpi: u32) -> (i32, i32, i32, i32) {
        let k = dpi as f32 / 96.0;
        let f = self.field(k);
        ((f.x + (self.slide + 14.0) * k) as i32, f.y as i32, (f.w - 28.0 * k) as i32, f.h as i32)
    }
    pub fn scroll(&mut self, by: f32) {
        if matches!(self.view, View::Chat | View::Person | View::Job) {
            self.up = (self.up + by).clamp(0.0, self.most);
        } else {
            self.down = (self.down - by).clamp(0.0, self.most);
        }
    }
    pub fn show(&mut self, v: View) {
        if v != self.view {
            (self.view, self.down, self.up, self.sure) = (v, 0.0, 0.0, None);
            (self.held.marked, self.held.marking, self.held.another) = (None, false, None);
        }
    }
    /// What Linked Screens has for it now.
    pub fn linked(&mut self, e: &crate::engine::Engine) {
        let now = crate::mail::NOW.lock().unwrap().clone();
        if self.view.intercom() && !now.on {
            self.show(View::Chat);
        }
        if self.mail.msgs.len() != now.msgs.len() && self.view == View::Person {
            self.up = 0.0;
        }
        if matches!(self.view, View::Person | View::Picks) && now.open.is_empty() {
            self.show(View::People); // (they've gone, or aren't paired any more)
        }
        if self.view == View::Picks && now.send.is_none() {
            self.show(View::Person);
        }
        self.mail = now;
        self.jobs = e.jobs.clone();
        self.letter = e.letter();
        self.batted = e.batted;
        self.note = e.passing.clone();
        self.to = e.screens();
        (self.tasks.0, self.tasks.1) = (e.team.tasks.clone(), e.team.at_task().filter(|_| e.team.hosting().is_some()).cloned());
        self.tasks.2 &= self.tasks.1.is_some();
        self.menu &= !self.to.is_empty();
        if self.came.as_ref().map(|c| c.2) != e.came.as_ref().map(|c| c.n) {
            if self.came.is_none() {
                self.up = 0.0; // it's at the end
            }
            self.came = e.came.as_ref().map(|c| (c.from.clone(), c.pm.clone(), c.n));
        }
    }
    /// Intercom's card is opening out of its letter.
    fn opening(&self) -> bool {
        self.batted.is_some_and(|b| b.open() < 1.0)
    }
    pub fn to_end(&mut self) {
        self.up = 0.0;
    }

    /// The whole window as premultiplied BGRA. `face` is the bot's screen, `state` what it's doing in a
    /// word, `beat` moves the dots while it thinks. None if nothing has changed but the eyes might have.
    pub fn draw(&mut self, log: &[Entry], face: &Pixmap, state: &'static str, ai: &str, beat: u64, dpi: u32, out: &mut Vec<u32>) {
        self.draw_box(log, face, state, ai, beat, dpi, out);
        // (the eyes go on last of all: the list under a task group's name is in front of them)
        if let Some((r, l)) = self.tasks_at.as_ref().zip(self.layer.as_ref()) {
            let w = l.width() as usize;
            for y in (r.y as usize)..((r.y + r.h).ceil() as usize).min(l.height() as usize) {
                for x in (r.x as usize)..((r.x + r.w).ceil() as usize).min(w) {
                    if let Some((to, c)) = out.get_mut(y * w + x).zip(l.data().get((y * w + x) * 4..(y * w + x) * 4 + 4)) {
                        *to = bgra(c);
                    }
                }
            }
        }
        if let Some(((pm, seen), w)) = self.stage.as_ref().zip(self.layer.as_ref().map(|l| l.width() as usize)) {
            // (clear of the fine line round the box)
            let (x, y) = self.corner();
            crate::grp::update::inbox::lay(out, w, pm, ((x + 1.5 * self.k).ceil() as usize, (y + 1.5 * self.k).ceil() as usize), *seen);
        }
        if let Some((pm, w)) = self.whole.as_ref().zip(self.layer.as_ref().map(|l| l.width() as usize)) {
            let (x, y) = self.corner();
            crate::grp::update::inbox::lay_over(out, w, pm, ((x + 1.5 * self.k).ceil() as usize, (y + 1.5 * self.k).ceil() as usize));
        }
        // a letter that's being batted out or in, and the card that opens out of it
        let Some((b, w)) = self.batted.zip(self.layer.as_ref().map(|l| l.width() as usize)) else { return };
        let (k, f, corner) = (self.k, self.face_box(self.k), self.corner());
        if let Some((pm, mid)) = self.card_pm.as_ref().filter(|_| b.open() < 1.0) {
            let o = b.open();
            let size = (0.12 + 0.88 * o, 0.28 + 0.72 * o);
            crate::batted::stamp(out, w, pm, (mid.0 + self.slide * k, mid.1), (pm.width() as f32 / 2.0, pm.height() as f32 / 2.0), 0.0, size, o * 3.0);
        }
        let eyes = ((f.x + f.w / 2.0) / k - SHADOW, (f.y + f.h / 2.0) / k - SHADOW);
        let shared = self.stand().filter(|_| b.shared());
        if let Some(((x, y), turn, square)) = if let Some(s) = shared { b.at_shelf(&s) } else { b.at((self.size.0 as f32, self.size.1 as f32), eyes) } {
            let (pm, s) = (crate::batted::letter(), square * k / 3.0);
            crate::batted::stamp(out, w, pm, (corner.0 + x * k, corner.1 + y * k), (pm.width() as f32 / 2.0, pm.height() as f32 * 31.0 / 44.0), turn, (s, s), 1.0);
        }
    }
    /// This much of the side bar, this faded.
    #[cfg(test)]
    pub fn put_beside(&mut self, slide: f32, fade: f32) {
        (self.slide, self.held.fade) = (slide, fade);
    }
    /// What can be pressed, and where the lines are.
    #[cfg(test)]
    pub fn zones_now(&self) -> (Vec<(f32, f32, f32, f32, Zone)>, Vec<(f32, f32)>) {
        (self.zones.iter().map(|(r, z)| (r.x, r.y, r.w, r.h, *z)).collect(), self.lines.iter().map(|l| (l.x, l.y)).collect())
    }
    /// The same without anybody's eyes, for a picture that draws them itself: not those of a game of the group's either, which go
    /// on finding their way home for a while after it has stopped. `black`: a face with nothing on it.
    pub fn without_eyes(&mut self, log: &[Entry], black: &Pixmap, state: &'static str, ai: &str, beat: u64, dpi: u32) -> Vec<u32> {
        let mut out = vec![];
        let (faces, grp, held) = (std::mem::take(&mut self.faces), std::mem::take(&mut self.grp), self.held.clone());
        (self.held.line, self.held.press, self.held.fade) = (None, 0.0, 0.0);
        self.draw(log, black, state, ai, beat, dpi, &mut out);
        (self.faces, self.grp, self.held) = (faces, grp, held);
        out
    }
    fn draw_box(&mut self, log: &[Entry], face: &Pixmap, state: &'static str, ai: &str, beat: u64, dpi: u32, out: &mut Vec<u32>) {
        self.k = dpi as f32 / 96.0;
        // (a film begins from the picture that's there)
        let was = self.film.as_ref().filter(|f| f.begins()).map(|_| std::mem::take(out));
        let waiting = log.last().is_some_and(|e| e.text.is_none()) || self.now.hearing.is_some();
        let want = (log.to_vec(), state, ai.to_string(), if waiting { beat } else { 0 }, self.size, dpi, self.up as i32, self.name.clone(), self.cleared);
        let more = (self.down as i32, self.view, self.data.clone(), self.sure, self.ask.clone(), self.copied, self.team.clone(), (self.to.clone(), self.menu, self.came.as_ref().map(|c| c.2), self.tasks.clone()), (self.mail.clone(), (self.letter.n, self.hide_mail, self.news.clone()), self.note.clone()), (self.only.clone(), self.before.clone()), (self.now.clone(), Held { fade: 0.0, ..self.held.clone() }, self.opening(), self.tray.clone()), self.jobs.clone());
        let beside = (self.slide.to_bits(), self.held.fade.to_bits());
        if self.drawn.as_ref() != Some(&want) || self.drawn_more.as_ref() != Some(&more) {
            self.paint(log, state, ai, beat, dpi);
            self.drawn = Some(want);
            self.drawn_more = Some(more);
        } else if self.beside_at != Some(beside) {
            // (only the side bar has moved: the box itself is as it was)
            self.join(dpi);
        }
        match self.film.take() {
            Some(mut f) => {
                self.film_over(&mut f, face, was, out);
                self.film = Some(f);
            }
            None => self.plain(face, out),
        }
    }
    /// The box as it is, with everybody's eyes, and whatever they do in it that isn't a film.
    fn plain(&mut self, face: &Pixmap, out: &mut Vec<u32>) {
        let Some(layer) = &self.layer else { return };
        let (w, k) = (layer.width() as usize, self.k);
        out.clear();
        if self.grp.on() && !self.team.is_empty() {
            let mut pm = layer.clone();
            let layer = self.layer.take().unwrap();
            self.together(&mut pm, face);
            self.keep_in(&mut pm, &layer);
            self.layer = Some(layer);
            out.extend(pm.data().chunks_exact(4).map(bgra));
            // (a face of one's own can't be drawn as eyes: it's moved about as it is)
            for n in (0..self.team.len()).filter(|n| self.rests.get(*n).is_some_and(|r| r.1)) {
                let Some(pm) = (if n == self.mine { Some(face) } else { self.faces.get(n) }) else { continue };
                let (f, by) = (self.card_face(n, k), self.grp.off(n));
                self.eyes_on(out, w, pm, R { x: f.x + by.0 * k, y: f.y + (by.1 * k).round(), ..f }, 256, None);
            }
            return;
        }
        if self.act.is_some() || self.shove.is_some() {
            let mut pm = layer.clone();
            let layer = self.layer.take().unwrap();
            self.animate(&mut pm);
            self.keep_in(&mut pm, &layer);
            self.layer = Some(layer);
            out.extend(pm.data().chunks_exact(4).map(bgra));
            return;
        }
        out.extend_from_slice(&self.flat);
        if self.whole.is_some() {
            return;
        }
        if !self.team.is_empty() {
            // (the one that's being dragged is in front of the rest)
            let held = self.held.drag.map(|d| d.0);
            let over = held.map(|n| self.card(n)).map(|c| R { x: (SHADOW + self.slide + c.x) * k, y: (SHADOW + c.y) * k, w: c.w * k, h: c.h * k });
            for n in 0..self.team.len() {
                let pm = if n == self.mine { face } else { match self.faces.get(n) { Some(f) => f, None => continue } };
                let to = self.held.lift.get(n).copied().unwrap_or(f32::from(self.team[n].1));
                self.eyes_on(out, w, pm, self.card_face(n, k), (205.0 + 51.0 * to) as u32, over.filter(|_| held != Some(n)));
            }
            return;
        }
        self.eyes_on(out, w, face, face_at(self.size, k), 256, None);
    }
    /// The eyes: a slice out of the middle of the bot's screen, straight on to the black at `f`, `lit` 256ths as bright. `not`:
    /// something is in front of them there.
    fn eyes_on(&self, out: &mut [u32], w: usize, face: &Pixmap, f: R, lit: u32, not: Option<R>) {
        let k = self.k;
        let side = face.width() as usize;
        // (one that's dragged can be half out of the window)
        let (x0, y0, h) = ((f.x + self.slide * k).round() as i32, f.y as i32, f.h as usize);
        let (skip, tall) = (skip(side, h), out.len() / w);
        for y in 0..h.min(side - skip) {
            let oy = y0 + y as i32;
            if oy < 0 || oy as usize >= tall {
                continue;
            }
            let src = &face.data()[(y + skip) * side * 4..(y + skip + 1) * side * 4];
            for (x, c) in src.chunks_exact(4).enumerate().take(f.w as usize) {
                let ox = x0 + x as i32;
                if ox < 0 || ox as usize >= w || c[0] | c[1] | c[2] == 0 || not.is_some_and(|n| n.dist(0.0, ox as f32, oy as f32) <= 0.0) {
                    continue;
                }
                let o = &mut out[oy as usize * w + ox as usize];
                if *o >> 24 != 255 {
                    continue;
                }
                let top = |sh: u32, c: u8| (*o >> sh & 255).max(c as u32 * lit >> 8) << sh;
                *o = 0xFF00_0000 | top(16, c[0]) | top(8, c[1]) | top(0, c[2]);
            }
        }
    }

    // ---- films (film/)
    /// Where the box is in the picture, for a film: what's between the header (and the buttons at the top of an old chat) and
    /// the field is its stage.
    pub fn room(&self) -> crate::film::stage::Room {
        let (k, (top, foot)) = (self.k, self.body_span());
        let bar = if self.view != View::Chat || self.only.is_some() { 52.0 } else { 0.0 };
        crate::film::stage::Room { at: (SHADOW * k + (self.slide * k).round(), SHADOW * k), size: (self.size.0 as f32 * k, self.size.1 as f32 * k), body: ((top + bar) * k, foot * k), team: !self.team.is_empty() }
    }
    /// How each of them looks and where its eyes rest, in a film's units, in the order of the shelf.
    fn people(&self, map: &crate::film::stage::Map, face: &Pixmap) -> Vec<(crate::film::Spot, crate::film::stage::Look)> {
        use crate::film::{Spot, stage::Look};
        let k = self.k;
        // (a face of one's own is a picture of the whole screen: this wide, from here)
        let own = |pm: &Pixmap, (x, y): (f32, f32), side: f32| {
            let s = side as f64 / 250.0 / map.z;
            let (cx, cy) = map.back((x + side / 2.0) as f64, (y + side * 0.43) as f64);
            let mut clear = pm.clone();
            // (black is only the paper behind it)
            clear.data_mut().chunks_exact_mut(4).for_each(|p| p[3] = p[0].max(p[1]).max(p[2]));
            (Spot { x: cx, y: cy, s }, clear)
        };
        if self.team.is_empty() {
            let f = self.face_box(k);
            let corner = (SHADOW * k, SHADOW * k);
            if self.own {
                let side = f.w;
                let (at, pm) = own(face, (f.x - corner.0, f.y - corner.1 - skip(side as usize, f.h as usize) as f32), side);
                return vec![(at, Look { eyes: self.look, own: Some(pm) })];
            }
            let e = self.eyes_in_box(self.rest_px).map(|e| crate::acts::Eye { x: e.x + self.size.0 as f32 - 400.0, ..e });
            return vec![(map.rests(&self.look, &e, k), Look { eyes: self.look, own: None })];
        }
        let Some(stand) = self.stand() else { return vec![] };
        self.team.iter().enumerate().map(|(n, (m, picked))| {
            // (those that aren't picked are a little darker)
            let lit = 205 + (51.0 * self.held.lift.get(n).copied().unwrap_or(f32::from(*picked))) as u32;
            let dim = |c: u8| (c as u32 * lit >> 8).min(255) as u8;
            let mut eyes = m.eyes();
            eyes.col = (dim(eyes.col.0), dim(eyes.col.1), dim(eyes.col.2));
            let pic = if n == self.mine { Some(face) } else { self.faces.get(n) };
            if let Some(pm) = pic.filter(|_| self.rests[n].1) {
                let (x, y, side) = self.slice(n, k);
                let (at, mut pm) = own(pm, (x, y), side as f32);
                pm.data_mut().iter_mut().for_each(|v| *v = dim(*v));
                return (at, Look { eyes, own: Some(pm) });
            }
            (map.rests(&eyes, &stand.rest[n], k), Look { eyes, own: None })
        }).collect()
    }
    /// This moment of a film over the box. `was`: the last picture before it, which it comes out of.
    fn film_over(&mut self, f: &mut crate::film::live::Reel, face: &Pixmap, was: Option<Vec<u32>>, out: &mut Vec<u32>) {
        use crate::film::stage::{Map, Show, draw};
        let there = f.run.there();
        if there < 1.0 {
            self.plain(face, out);
        }
        // (the messages have changed, or moved)
        if f.cut_at != self.paints && !f.keeps() {
            (f.cut, f.cut_at) = (self.cut(f.hides(), f.run.scene().tidy, f.is_try()), self.paints);
        }
        let room = self.room();
        let mut all = self.people(&Map::new(room), face);
        let Some(layer) = self.layer.take() else { return };
        let mut pm = f.blank.as_ref().filter(|b| (b.width(), b.height()) == (layer.width(), layer.height())).unwrap_or(&layer).clone();
        if !all.is_empty() {
            let lead = all.remove(f.lead.min(all.len() - 1));
            let idle = all.split_off(all.len().min(crate::film::MOST));
            f.run.cx.home = lead.0;
            f.run.cx.seats = all.iter().map(|a| a.0).collect();
            let looks: Vec<_> = std::iter::once(lead.1).chain(all.into_iter().map(|a| a.1)).collect();
            f.taps = draw(&mut pm, &Show { scene: f.run.scene(), t: f.run.t, cx: &f.run.cx, room, looks: &looks, cards: &f.cut.cards, rest: f.cut.rest.as_ref(), idle: &idle });
        }
        // (none of it gets out over the side bar)
        let (w, x) = (pm.width() as usize * 4, room.at.0.max(0.0) as usize * 4);
        if self.slide > 0.0 {
            pm.data_mut().chunks_exact_mut(w).zip(layer.data().chunks_exact(w)).for_each(|(a, b)| a[..x].copy_from_slice(&b[..x]));
        }
        self.keep_in(&mut pm, &layer);
        self.layer = Some(layer);
        if was.is_some() {
            f.from = was;
        }
        let new = pm.data().chunks_exact(4).map(bgra);
        let blend = |a: u32, b: u32, n: u32| {
            let two = |m: u32| (((a >> 8 & m) * (256 - n) + (b >> 8 & m) * n) & !m) | ((((a & m) * (256 - n) + (b & m) * n) >> 8) & m);
            two(0x00FF_00FF)
        };
        let n = (there * 256.0) as u32;
        if there < 1.0 && out.len() * 4 == pm.data().len() {
            out.iter_mut().zip(new).for_each(|(o, v)| *o = blend(*o, v, n));
        } else {
            out.clear();
            out.extend(new);
        }
        let into = (f.come() * 256.0) as u32;
        match f.from.as_ref().filter(|p| into < 256 && p.len() == out.len()) {
            Some(p) => out.iter_mut().zip(p).for_each(|(o, v)| *o = blend(*v, *o, into)),
            None => f.from = None,
        }
    }
    /// The box with an empty chat in it, for trying out something that clears it.
    pub fn blank(&mut self, cleared: bool, ai: &str) -> Option<Pixmap> {
        let was = std::mem::replace(&mut self.cleared, cleared);
        self.paint(&[], "Ready", ai, 0, (self.k * 96.0).round() as u32);
        (self.cleared, self.drawn) = (was, None);
        self.layer.clone()
    }
    /// The messages cut out for a film: the last four (in an old chat the first four that can be seen), the last one missing while
    /// it isn't there yet. `hide`: as if it weren't. `sample`: with nothing in the chat there are some to show with.
    pub fn cut(&self, hide: bool, tidy: bool, sample: bool) -> crate::film::live::Cut {
        use crate::film::live::Cut;
        let room = self.room();
        let (top, foot) = (room.body.0, room.body.1);
        let made;
        let (blocks, msgs) = if sample && self.msgs.is_empty() {
            let how = With { copied: None, now: &Now::default(), team: &self.team, last: 1, done: false };
            let widest = self.size.0 as f32 - IN - SIDE - 6.0;
            let b: Vec<Block> = [("Is a fern happy in the bathroom?", "Very happy. It loves the damp."), ("And does it need a window?", "Yes. A bright one, away from draughts.")].iter().flat_map(|(q, a)| blocks(usize::MAX, &Entry { you: Some((*q).into()), text: Some((*a).into()), at: "14:02".into(), ..Default::default() }, widest, &how)).collect();
            let tall = b.iter().map(Block::height).sum::<f32>() + 10.0;
            let m = spans(&b, foot - tall * self.k, self.k);
            made = b;
            (&made, m)
        } else {
            (&self.blocks, self.msgs.clone())
        };
        let mut l: Vec<&Message> = msgs.iter().filter(|m| !m.ask).collect();
        let mut out = Cut::default();
        let seen = |m: &Message| m.y < foot && m.y + m.tall > top;
        let late = l.last().is_some_and(|m| m.wait) || hide;
        if late {
            l.pop();
        }
        let first = if self.view == View::Chat { l.len().saturating_sub(if late { 3 } else { 4 }) } else { l.iter().position(|m| seen(m)).unwrap_or(0) };
        let shown = &l[first..l.len().min(first + 4)];
        // (fewer than four are the last ones)
        let from = if late { 3 } else { 4 } - shown.len().min(if late { 3 } else { 4 });
        for (i, m) in shown.iter().enumerate().take(4 - from) {
            out.cards[from + i] = self.card_of(blocks, m, m.y, top, foot);
        }
        // what else can be seen, over those
        let rest: Vec<&&Message> = l[..first].iter().filter(|m| seen(m)).collect();
        if let (Some(a), Some(b)) = (rest.first(), rest.last()) {
            let all = Message { from: a.from, to: b.to, y: a.y, tall: b.y + b.tall - a.y, ask: false, wait: false };
            // (where the messages stay as they are, it goes with the first of them)
            if tidy || self.view != View::Chat {
                out.rest = self.card_of(blocks, &all, all.y, top, foot);
            } else if let Some(m) = shown.first() {
                let all = Message { to: m.to, tall: m.y + m.tall - a.y, ..all };
                out.cards[from] = self.card_of(blocks, &all, all.y, top, foot);
            }
        }
        out
    }
    /// One message (or several), without the paper it's on.
    fn card_of(&self, blocks: &[Block], m: &Message, y: f32, top: f32, foot: f32) -> Option<crate::film::stage::Card> {
        let (k, w) = (self.k, self.size.0 as f32 * self.k);
        ROOM.with(|r| r.set(self.size.0 as f32 - IN - SIDE - 6.0));
        // (of a very long one only what's near is drawn, from the start of a line on)
        let room = foot - top;
        let mut skip = 0.0;
        if y < top - room {
            let line = self.lines.iter().map(|l| l.y - SHADOW * k).filter(|l| *l >= top).fold(f32::MAX, f32::min);
            skip = if line < foot { line } else { top } - y;
        }
        let tall = (m.tall - skip).min(room * 2.2).ceil().max(1.0);
        let mut pm = Pixmap::new(w as u32, tall as u32)?;
        let mut at = -skip;
        for b in blocks.get(m.from..m.to)? {
            let h = b.height() * k;
            if at + h > 0.0 && at < tall {
                b.draw(&mut pm, &self.name, at, k, &mut Pen::default());
            }
            at += h;
        }
        // (no bigger than what's on it, so that it can be moved and turned about its middle)
        let row = pm.width() as usize * 4;
        let lit = |p: &[u8]| p[3] > 8;
        let (mut l, mut r, mut t, mut b) = (usize::MAX, 0, usize::MAX, 0);
        for (j, line) in pm.data().chunks_exact(row).enumerate() {
            if let Some(i) = line.chunks_exact(4).position(lit) {
                (l, r) = (l.min(i), r.max(line.chunks_exact(4).rposition(lit).unwrap_or(i)));
                (t, b) = (t.min(j), j);
            }
        }
        let q = tiny_skia::IntRect::from_ltrb(l.min(row) as i32, t as i32, r as i32 + 1, b as i32 + 1).filter(|_| t != usize::MAX)?;
        Some(crate::film::stage::Card { pm: pm.clone_rect(q)?, x: l as f32, y: (y + skip + t as f32).round() })
    }

    /// Whatever an animation throws about stays in the box: outside its round edge (and its fine line) the
    /// picture is put back as it was.
    fn keep_in(&self, pm: &mut Pixmap, was: &Pixmap) {
        let k = self.k;
        let all = R { x: SHADOW * k, y: SHADOW * k, w: (self.size.0 as f32 + self.slide.round()) * k, h: self.size.1 as f32 * k };
        let (w, r) = (pm.width() as usize, ROUND * k);
        for (i, (to, from)) in pm.data_mut().chunks_exact_mut(4).zip(was.data().chunks_exact(4)).enumerate() {
            let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
            let deep = x > all.x + r && x < all.x + all.w - r && y > all.y + 2.0 * k && y < all.y + all.h - 2.0 * k || y > all.y + r && y < all.y + all.h - r && x > all.x + 2.0 * k && x < all.x + all.w - 2.0 * k;
            if !deep && all.dist(r, x, y) > -1.5 * k {
                to.copy_from_slice(from);
            }
        }
    }
    /// The box's corner in the picture, in real pixels.
    fn corner(&self) -> (f32, f32) {
        ((SHADOW + self.slide) * self.k, SHADOW * self.k)
    }
    /// Eyes from the bot's screen as drawn-up places, for the animations. The usual places if they weren't found.
    fn eyes_in_box(&self, e: Option<[crate::spring::Eye; 2]>) -> [crate::acts::Eye; 2] {
        let k = self.k;
        let f = self.face_box(k);
        let side = self.side((k * 96.0).round() as u32);
        let skip = skip(side, f.h as usize) as f32;
        e.map_or(crate::acts::REST, |e| {
            e.map(|e| crate::acts::Eye { x: (f.x + e.x) / k - SHADOW - (self.size.0 as f32 - 400.0), y: (f.y + e.y - skip) / k - SHADOW, w: e.w / k, h: e.h / k, rot: 0.0 })
        })
    }
    /// The messages' area: its top and bottom in ordinary pixels of the box.
    fn body_span(&self) -> (f32, f32) {
        (self.head(), self.size.1 as f32 - self.foot())
    }
    /// How much of the bottom the field takes, with the row over it.
    pub fn foot(&self) -> f32 {
        self.low() + if self.asks_row() { ASK_ROW } else { 0.0 } + if self.jobs_row().is_some() { ASK_ROW } else { 0.0 } + if self.this_job_row() { ASK_ROW } else { 0.0 }
    }
    /// Compare Notes and Ask All are over the field.
    fn asks_row(&self) -> bool {
        self.ask.0.ais.len() > 1 && !self.view.intercom() && self.jobs_page().is_none()
    }
    /// The page of the jobs that the box is on, if it's on one.
    pub fn jobs_page(&self) -> Option<crate::jobs::Page> {
        use crate::jobs::Page;
        match self.view {
            View::Job => Some(Page::Job),
            View::JobNew => Some(Page::New),
            View::Notes => Some(Page::Notes),
            _ => None,
        }
    }
    /// The group whose chat this is, if it has a project to do jobs in.
    pub fn job_group(&self) -> Option<&crate::jobs::Group> {
        let t = self.tasks.1.as_ref()?;
        self.jobs.state.groups.iter().find(|g| g.id == t.id && !g.project.is_empty())
    }
    /// A task group's name as it's shown, how wide its button is in real pixels, and whether that's at the end of the line over
    /// the shelf (other buttons have the corner).
    fn named(&self, k: f32) -> Option<(String, f32, bool)> {
        let t = shorten(&self.tasks.1.as_ref()?.name, 12.5 * k, 130.0 * k);
        let w = measure(&t, true, 12.5 * k) + 38.0 * k;
        Some((t, w, !self.to.is_empty() || self.mail.on && self.row() <= 0.0))
    }
    /// How far from the right the line over the shelf has something that belongs to that side, in ordinary pixels.
    pub fn line_end(&self, k: f32) -> f32 {
        self.named(k).filter(|n| n.2).map_or(0.0, |n| SIDE + n.1 / k)
    }
    /// The row for the jobs over the field: Some(None) Ask or Do a Job, Some(page) Changes.
    fn jobs_row(&self) -> Option<Option<crate::jobs::Page>> {
        use crate::jobs::Page;
        match self.jobs_page() {
            Some(Page::New) => Some(Some(Page::New)),
            Some(Page::Job) => self.jobs.open().filter(|o| o.row.st != "done").map(|_| Some(Page::Job)),
            Some(Page::Notes) => None,
            None => (self.view == View::Chat && self.job_group().is_some()).then_some(None),
        }
    }
    /// This job: Model and Effort, under Changes (and on their own once it's done, for what's said to it next).
    fn this_job_row(&self) -> bool {
        self.view == View::Job && self.jobs.open().is_some()
    }
    /// The field and the pictures that wait over it.
    fn low(&self) -> f32 {
        if !self.adds() || !self.tray.some() {
            return FOOT;
        }
        FOOT + PICS_ROW + if self.tray.blind().is_some() { BLIND } else { 0.0 }
    }
    /// Pictures can be added here: a question, or a job.
    fn adds(&self) -> bool {
        self.tray.on && matches!(self.view, View::Chat | View::One(_) | View::Job | View::JobNew)
    }
    fn field(&self, k: f32) -> R {
        let (f, by) = (field(self.size, k), if self.adds() { PLUS * k } else { 0.0 });
        R { x: f.x + by, w: f.w - by, ..f }
    }
    /// The words on show now, cut into pieces for New Chat and Clear to knock about.
    pub fn pieces(&self) -> Vec<crate::acts::Piece> {
        let Some(layer) = &self.layer else { return vec![] };
        let ((x, y), k, (top, bottom)) = (self.corner(), self.k, self.body_span());
        if self.view != View::Chat {
            return vec![];
        }
        crate::acts::pieces(layer, (x + 2.0 * k) as u32, (x + (self.size.0 as f32 - 10.0) * k) as u32, (y + top * k).ceil() as u32, (y + bottom * k) as u32, k)
    }
    /// Where the eyes land to open the side bar: the top of its button, in the animations' drawn-up places.
    pub fn stomp_on(&self) -> (f32, f32) {
        let b = side_button(self.size, 1.0);
        (b.x + b.w / 2.0 - SHADOW + 400.0 - self.size.0 as f32, b.y - SHADOW)
    }
    /// The middle of the word "Chats" at the top of the side bar, in the same places: what the lasso catches, and drags in with it.
    pub fn lasso_at(&self) -> (f32, f32) {
        (400.0 - self.size.0 as f32 - self.slide + 38.0, 25.0)
    }
    fn animate(&mut self, pm: &mut Pixmap) {
        let rest = self.eyes_in_box(self.rest_px);
        let was = self.eyes_in_box(self.from_px.or(self.rest_px));
        let (k, corner, body, look) = (self.k, self.corner(), self.body_span(), self.look);
        let size = (self.size.0 as f32, self.size.1 as f32);
        if let Some(run) = &mut self.act {
            // the first moment eases from wherever the real eyes were
            let n = 1.0 - (run.t / 0.15).clamp(0.0, 1.0);
            let near = std::array::from_fn(|i| {
                let (a, b) = (rest[i], was[i]);
                let mix = |a: f32, b: f32| a + (b - a) * n;
                crate::acts::Eye { x: mix(a.x, b.x), y: mix(a.y, b.y), w: mix(a.w, b.w), h: mix(a.h, b.h), rot: 0.0 }
            });
            run.paint(pm, &crate::acts::Scene { look, rest: near, size, typed: self.typed, body, k, corner });
        } else if let Some((how, t)) = self.shove {
            let shoved = how.at(t, &rest, self.stomp_on());
            let mut b = crate::acts::Brush::new(pm, k, corner.0 / k + size.0 - 400.0, corner.1 / k);
            b.eyes(look, shoved.eyes, None);
            how.art(&mut b, t, &shoved.eyes, self.lasso_at());
        }
    }

    // ---- what a group does together
    /// How everyone on the shelf stands at rest, for their animations. None until it's known where their eyes are.
    pub fn stand(&self) -> Option<crate::grp::Shelf> {
        if self.team.is_empty() || self.rests.len() != self.team.len() {
            return None;
        }
        let k = self.k.max(0.5);
        let rest = self.rests.iter().enumerate().map(|(n, (e, _))| {
            let (x, y, side) = self.slice(n, k);
            let s = side as f32;
            e.map(|e| crate::acts::Eye { x: (x + e.x * s) / k, y: (y + e.y * s) / k, w: e.w * s / k, h: e.h * s / k, rot: e.rot })
        }).collect();
        let l = shelf(self.team.len(), self.size.0 as f32);
        let b = side_button(self.size, 1.0);
        Some(crate::grp::Shelf {
            rest,
            row: l.iter().filter(|c| c.y == l[0].y).count(),
            picked: self.team.iter().position(|m| m.1).unwrap_or(0),
            size: (self.size.0 as f32, self.size.1 as f32),
            body: self.body_span(),
            button: (b.x + b.w / 2.0 - SHADOW, b.y - SHADOW),
        })
    }
    /// Where the typing is up to: `along` the field, 0 to 1.
    pub fn typing_at(&self, along: f32) -> (f32, f32) {
        let f = self.field(1.0);
        (f.x - SHADOW + 14.0 + along.clamp(0.0, 1.0) * (f.w - 28.0), f.y - SHADOW + f.h / 2.0)
    }
    /// The group is over: nothing they were doing is left half done.
    pub fn alone_again(&mut self) {
        self.grp = Default::default();
        (self.held.line, self.held.press, self.held.fade) = (None, 0.0, 0.0);
    }
    /// What they do moves on.
    pub fn play_on(&mut self, n: &crate::grp::boxed::Now) {
        let Some(s) = self.stand() else { return };
        self.grp.tick(s, n);
        let chosen = self.grp.choosing().filter(|c| c.0.max(c.1) < self.held.lift.len());
        if let Some((a, b, (from, to, _))) = chosen {
            self.held.lift.fill(0.0);
            (self.held.lift[a], self.held.lift[b]) = (from, to);
        }
        self.held.line = chosen.map(|(a, b, k)| (a, b, k.2));
        (self.held.press, self.held.fade) = self.grp.shoved().map_or((0.0, 0.0), |s| (s.1, s.2));
    }
    fn together(&mut self, pm: &mut Pixmap, face: &Pixmap) {
        let (k, corner) = (self.k, self.corner());
        let looks: Vec<_> = self.team.iter().map(|m| m.0.eyes()).collect();
        let own: Vec<bool> = self.rests.iter().map(|r| r.1).collect();
        let mut grp = std::mem::take(&mut self.grp);
        let its = |n: usize| {
            let (x, y, side) = self.slice(n, k);
            let f = if n == self.mine { face } else { self.faces.get(n)? };
            // (drawn a moment ago, it may be a little bigger or smaller)
            crate::grp::boxed::found(looks[n], f, (x / k, y / k), f.width() as f32 * k / side.max(1) as f32)
        };
        let mut b = crate::acts::Brush::new(pm, k, corner.0 / k, corner.1 / k);
        grp.paint(&mut b, &looks, &self.held.lift, &own, its);
        self.grp = grp;
    }

    /// The shelf of a group: everyone's name under where their eyes go, with a line under each. The one that's picked is lit.
    fn shelf(&self, pm: &mut Pixmap, all: &R, k: f32, zones: &mut Vec<(R, Zone)>) {
        let id = Transform::identity();
        let held = self.held.drag;
        // (the one that's being dragged goes on last, over the rest)
        let mut l: Vec<usize> = (0..self.team.len()).collect();
        l.sort_by_key(|n| held.is_some_and(|d| d.0 == *n));
        if let Some((_, _, to)) = held {
            if let Some(p) = shelf(self.team.len(), self.size.0 as f32).get(to).and_then(|c| rounded(all.x + (c.x + 3.0) * k, all.y + c.y * k, (c.w - 6.0) * k, (c.h - 8.0) * k, 12.0 * k)) {
                pm.fill_path(&p, &paint(28, 24, 52, 255), FillRule::Winding, id, None);
                let dash = tiny_skia::StrokeDash::new(vec![6.0 * k, 4.0 * k], 0.0);
                pm.stroke_path(&p, &paint(139, 115, 255, 255), &Stroke { width: 1.6 * k, dash, ..Default::default() }, id, None);
            }
        }
        for n in l {
            let (m, to) = &self.team[n];
            let c = self.card(n);
            let c = R { x: all.x + c.x * k, y: all.y + c.y * k, w: c.w * k, h: c.h * k };
            let mine = held.is_some_and(|d| d.0 == n);
            if mine {
                if let Some(p) = rounded(c.x + 3.0 * k, c.y, c.w - 6.0 * k, c.h - 8.0 * k, 12.0 * k) {
                    pm.fill_path(&p, &paint(0, 0, 0, 255), FillRule::Winding, id, None);
                    pm.stroke_path(&p, &paint(139, 115, 255, 255), &Stroke { width: 1.2 * k, ..Default::default() }, id, None);
                }
            } else if let Some(r) = tiny_skia::Rect::from_xywh(c.x, c.y + c.h - 3.0 * k, c.w, 3.0 * k) {
                pm.fill_path(&tiny_skia::PathBuilder::from_rect(r), &if *to && self.held.line.is_none() { paint(139, 115, 255, 255) } else { paint(43, 45, 57, 255) }, FillRule::Winding, id, None);
            }
            let ink = if *to || mine { paint(255, 255, 255, 255) } else { paint(196, 198, 206, 255) };
            let s = 12.5 * k;
            let star = if m.main { 13.0 * k } else { 0.0 };
            let name = shorten(&m.name, s, c.w - 8.0 * k - star);
            let wide = measure(&name, true, s);
            let x = c.x + (c.w - wide - star) / 2.0;
            words(&mut pm.as_mut(), &name, true, s, x, c.y + NAMED * k, &ink);
            if m.main {
                crate::gfx::star(&mut pm.as_mut(), x + wide + 9.0 * k, c.y + (NAMED - 4.5) * k, 5.0 * k, &ink);
                if self.now.leading {
                    let s = 10.5 * k;
                    words(&mut pm.as_mut(), "Leading", true, s, c.x + (c.w - measure("Leading", true, s)) / 2.0, c.y + 70.0 * k, &paint(185, 163, 255, 255));
                }
                if self.team.len() > 2 {
                    padlock(pm, c.x + c.w - 9.0 * k, c.y + 7.0 * k, k);
                }
            }
            // what it does in a task group
            if !m.part.is_empty() && !(m.main && self.now.leading) {
                let t = fit(&m.part, 10.5 * k, c.w - 8.0 * k);
                words(&mut pm.as_mut(), &t, false, 10.5 * k, c.x + (c.w - measure(&t, false, 10.5 * k)) / 2.0, c.y + 70.0 * k, &paint(150, 154, 168, 255));
            }
            zones.push((c, Zone::Member(n)));
        }
        // the line slides over to the next one (in two parts, if that's in the other row)
        if let Some((a, b, on)) = self.held.line {
            let (a, b) = (self.card(a), self.card(b));
            let mut bar = |c: R, from: f32, to: f32| {
                let r = tiny_skia::Rect::from_xywh(all.x + (c.x + c.w * from) * k, all.y + (c.y + c.h - 3.0) * k, c.w * (to - from) * k, 3.0 * k);
                if let Some(r) = r.filter(|r| r.width() > 0.1) {
                    pm.fill_path(&tiny_skia::PathBuilder::from_rect(r), &paint(139, 115, 255, 255), FillRule::Winding, id, None);
                }
            };
            if a.y == b.y {
                bar(R { x: a.x + (b.x - a.x) * on, ..a }, 0.0, 1.0);
            } else if b.x >= a.x {
                bar(a, on, 1.0);
                bar(b, 0.0, on);
            } else {
                bar(a, 0.0, 1.0 - on);
                bar(b, 1.0 - on, 1.0);
            }
        }
    }
    /// What lies over everything: the list under Ask Another, and what the speaker button does.
    fn over(&self, pm: &mut Pixmap, all: &R, k: f32, speak: &R, zones: &mut Vec<(R, Zone)>) {
        let id = Transform::identity();
        let (ink, dim) = (paint(244, 245, 250, 255), paint(150, 154, 168, 255));
        let from = self.held.another.and_then(|i| zones.iter().find(|z| z.1 == Zone::Another(i)).map(|z| z.0));
        if let Some(b) = from.filter(|_| !self.now.others.is_empty()) {
            let (row, s) = (34.0 * k, 14.0 * k);
            let n = self.now.others.len().min(((all.h - 100.0 * k) / row).max(1.0) as usize);
            let (w, h) = (190.0 * k, 36.0 * k + n as f32 * row + 6.0 * k);
            // over the button if it would go past the bottom
            let y = if b.y + b.h + 6.0 * k + h < all.y + all.h - 8.0 * k { b.y + b.h + 6.0 * k } else { (b.y - h - 6.0 * k).max(all.y + 8.0 * k) };
            let m = R { x: b.x.min(all.x + all.w - w - 8.0 * k), y, w, h };
            if let Some(p) = rounded(m.x, m.y, m.w, m.h, 14.0 * k) {
                pm.fill_path(&p, &paint(28, 29, 38, 255), FillRule::Winding, id, None);
                pm.stroke_path(&p, &paint(85, 88, 102, 255), &Stroke { width: k, ..Default::default() }, id, None);
            }
            words(&mut pm.as_mut(), "Ask Instead", true, 12.5 * k, m.x + 16.0 * k, m.y + 23.0 * k, &dim);
            let mut over = vec![];
            for (i, (_, t)) in self.now.others.iter().take(n).enumerate() {
                let r = R { x: m.x + 6.0 * k, y: m.y + 34.0 * k + i as f32 * row, w: m.w - 12.0 * k, h: row };
                words(&mut pm.as_mut(), &fit(t, s, r.w - 20.0 * k), false, s, r.x + 10.0 * k, r.y + 22.0 * k, &ink);
                over.push((r, Zone::AskThem(i)));
            }
            over.push((m, Zone::Out));
            zones.splice(0..0, over);
        }
        if self.held.tip {
            let t = if self.ask.0.never { "Read Aloud Is Set to Never" } else if self.ask.0.speak { "Speak Typed Replies: On" } else { "Speak Typed Replies: Off" };
            let s = 12.5 * k;
            let (w, h) = (measure(t, true, s) + 22.0 * k, 28.0 * k);
            let x = if speak.x - w - 6.0 * k > all.x + 6.0 * k { speak.x - w - 6.0 * k } else { speak.x + speak.w + 6.0 * k };
            if let Some(p) = rounded(x, speak.y, w, h, 8.0 * k) {
                pm.fill_path(&p, &paint(244, 245, 250, 255), FillRule::Winding, id, None);
            }
            words(&mut pm.as_mut(), t, true, s, x + 11.0 * k, speak.y + 18.5 * k, &paint(20, 20, 28, 255));
        }
    }

    /// The task groups, under the name of the one that's on (`b`). Returns where the list is.
    fn task_list(&self, pm: &mut Pixmap, all: &R, b: &R, k: f32, zones: &mut Vec<(R, Zone)>) -> R {
        let id = Transform::identity();
        let (ink, dim) = (paint(244, 245, 250, 255), paint(150, 154, 168, 255));
        let (row, s, w) = (34.0 * k, 14.0 * k, (all.w - 16.0 * k).min(268.0 * k));
        let on = self.tasks.1.as_ref().map(|t| t.id.as_str()).unwrap_or_default();
        // the one that's on here first (the rest are in the app, if they don't all fit)
        let mut l: Vec<usize> = (0..self.tasks.0.len()).collect();
        l.sort_by_key(|i| self.tasks.0[*i].id != on);
        let y = b.y + b.h + 6.0 * k;
        l.truncate((((all.y + all.h - y - 28.0 * k) / row) as usize).saturating_sub(2).max(1));
        let m = R { x: all.x + all.w - w - 8.0 * k, y, w, h: 21.0 * k + (l.len() + 2) as f32 * row };
        if let Some(p) = rounded(m.x, m.y, m.w, m.h, 14.0 * k) {
            pm.fill_path(&p, &paint(28, 29, 38, 255), FillRule::Winding, id, None);
            pm.stroke_path(&p, &paint(85, 88, 102, 255), &Stroke { width: k, ..Default::default() }, id, None);
        }
        let mut over = vec![];
        let at = |n: usize, gap: f32| R { x: m.x + 6.0 * k, y: m.y + 6.0 * k + n as f32 * row + gap, w: m.w - 12.0 * k, h: row };
        for (n, i) in l.iter().enumerate() {
            let (r, t) = (at(n, 0.0), &self.tasks.0[*i]);
            let here = t.id == on;
            if let Some(p) = rounded(r.x, r.y, r.w, r.h, 9.0 * k).filter(|_| here) {
                pm.fill_path(&p, &paint(84, 58, 217, 255), FillRule::Winding, id, None);
            }
            let name = shorten(&t.name, s, r.w * 0.6);
            let left = r.w - 30.0 * k - measure(&name, false, s);
            words(&mut pm.as_mut(), &name, false, s, r.x + 10.0 * k, r.y + 22.0 * k, &ink);
            let who = fit(if t.on { "On Now" } else { &t.who }, 11.5 * k, left);
            words(&mut pm.as_mut(), &who, false, 11.5 * k, r.x + r.w - 10.0 * k - measure(&who, false, 11.5 * k), r.y + 21.5 * k, if here { &ink } else { &dim });
            over.push((r, if here { Zone::Tasks } else { Zone::Task(*i) }));
        }
        let end = at(l.len(), 9.0 * k);
        if let Some(r) = tiny_skia::Rect::from_xywh(m.x + 12.0 * k, end.y - 5.0 * k, m.w - 24.0 * k, k) {
            pm.fill_path(&tiny_skia::PathBuilder::from_rect(r), &paint(62, 65, 78, 255), FillRule::Winding, id, None);
        }
        for (n, (t, z)) in [("End Group", Zone::EndTask), ("Edit Groups\u{2026}", Zone::EditTasks)].into_iter().enumerate() {
            let r = at(l.len() + n, 9.0 * k);
            words(&mut pm.as_mut(), t, false, s, r.x + 10.0 * k, r.y + 22.0 * k, &ink);
            over.push((r, z));
        }
        over.push((m, Zone::Out));
        zones.splice(0..0, over);
        m
    }

    /// Compare Notes on the left and Ask All on the right, over the field.
    fn ask_row(&self, pm: &mut Pixmap, all: &R, k: f32, zones: &mut Vec<(R, Zone)>) {
        let id = Transform::identity();
        let (set, armed) = &self.ask;
        let white = paint(244, 245, 250, 255);
        let (s, h) = (13.0 * k, 28.0 * k);
        let y = all.y + all.h - (self.low() + ASK_ROW - 8.0) * k;
        let x = all.x + SIDE * k;
        if let Some(p) = rounded(x, y + 5.5 * k, 30.0 * k, 17.0 * k, 8.5 * k) {
            pm.fill_path(&p, &if set.cmp { paint(84, 58, 217, 255) } else { paint(69, 72, 87, 255) }, FillRule::Winding, id, None);
        }
        if let Some(p) = tiny_skia::PathBuilder::from_circle(x + if set.cmp { 21.5 } else { 8.5 } * k, y + 14.0 * k, 6.5 * k) {
            pm.fill_path(&p, &paint(255, 255, 255, 255), FillRule::Winding, id, None);
        }
        words(&mut pm.as_mut(), "Compare Notes", true, s, x + 38.0 * k, y + 18.5 * k, &white);
        zones.push((R { x, y, w: 38.0 * k + measure("Compare Notes", true, s), h }, Zone::Compare));
        let n = set.ais.len().min(4) as f32;
        let w = 24.0 * k + n * 22.0 * k + measure("Ask All", true, s);
        let b = R { x: all.x + all.w - SIDE * k - w, y, w, h };
        if let Some(p) = rounded(b.x, b.y, b.w, b.h, h / 2.0) {
            // (filled while it waits for the question)
            if *armed {
                pm.fill_path(&p, &paint(84, 58, 217, 255), FillRule::Winding, id, None);
            }
            pm.stroke_path(&p, &paint(84, 58, 217, 255), &Stroke { width: 1.4 * k, ..Default::default() }, id, None);
        }
        for (i, a) in set.ais.iter().take(4).enumerate() {
            badge(pm, a, b.x + (10.0 + i as f32 * 22.0) * k, b.y + 5.0 * k, 18.0 * k);
        }
        words(&mut pm.as_mut(), "Ask All", true, s, b.x + (12.0 + n * 22.0) * k, b.y + 18.5 * k, &white);
        zones.push((b, Zone::AskAll));
    }

    /// The pictures that wait, where they go, and what to do when the one they're for can't see them.
    fn waiting(&self, pm: &mut Pixmap, all: &R, k: f32, zones: &mut Vec<(R, Zone)>) {
        if !self.tray.some() {
            return;
        }
        let (x, w, low) = (all.x + SIDE * k, all.w - 2.0 * SIDE * k, all.y + all.h);
        let r = R { x, y: low - (FOOT + 62.0) * k, w, h: 62.0 * k };
        crate::pics::strip(pm, &self.tray, r, k);
        zones.extend(crate::pics::crosses(&self.tray, r, k).into_iter().enumerate().map(|(i, r)| (r, Zone::PicOff(i))));
        let Some(who) = self.tray.blind() else { return };
        let id = Transform::identity();
        let b = R { x, y: low - (FOOT + PICS_ROW + BLIND - 6.0) * k, w, h: (BLIND - 10.0) * k };
        if let Some(p) = rounded(b.x, b.y, b.w, b.h, 12.0 * k) {
            pm.fill_path(&p, &paint(58, 44, 18, 255), FillRule::Winding, id, None);
            pm.stroke_path(&p, &paint(199, 154, 60, 255), &Stroke { width: 1.2 * k, ..Default::default() }, id, None);
        }
        let (ink, s, left, room) = (paint(255, 227, 166, 255), 13.0 * k, b.x + 12.0 * k, b.w - 24.0 * k);
        words(&mut pm.as_mut(), &shorten("This Local Model Can\u{2019}t See Pictures", s, room), true, s, left, b.y + 20.0 * k, &ink);
        let more = if who.eyes.is_none() && who.ask.is_none() { "Download one that can under Local AI in the app.".to_string() } else { format!("{} only reads words.", who.blind.as_deref().unwrap_or("It")) };
        words(&mut pm.as_mut(), &fit(&more, 12.5 * k, room), false, 12.5 * k, left, b.y + 38.0 * k, &ink);
        let buttons = [who.eyes.as_ref().map(|m| (format!("Use {m}"), Zone::Eyes(true))), who.ask.as_ref().map(|a| (format!("Ask {a}"), Zone::Eyes(false)))];
        let mut at = left;
        let each = (room - 8.0 * k) / buttons.iter().flatten().count().max(1) as f32;
        for (t, z) in buttons.into_iter().flatten() {
            let t = fit(&t, s, each - 22.0 * k);
            let r = R { x: at, y: b.y + 50.0 * k, w: measure(&t, false, s) + 22.0 * k, h: 28.0 * k };
            if let Some(p) = rounded(r.x, r.y, r.w, r.h, r.h / 2.0) {
                pm.fill_path(&p, &paint(90, 69, 28, 255), FillRule::Winding, id, None);
            }
            words(&mut pm.as_mut(), &t, false, s, r.x + 11.0 * k, r.y + 18.6 * k, &paint(255, 236, 196, 255));
            zones.push((r, z));
            at += r.w + 8.0 * k;
        }
    }

    fn paint(&mut self, log: &[Entry], state: &str, ai: &str, beat: u64, dpi: u32) {
        // (it isn't thinking: it has asked, and can't go on until it's told)
        let state = if state == "Thinking" && self.now.allow.is_some() { "Waiting for you" } else { state };
        let shown = if state == "Ready" && self.now.offline { "No Internet" } else { state };
        let k = self.k;
        // the box is drawn on its own, then put beside the side bar
        let slide = std::mem::take(&mut self.slide);
        let (w, h) = self.window(dpi);
        self.slide = slide;
        self.moved = 0.0;
        let Some(mut pm) = Pixmap::new(w as u32, h as u32) else { return };
        let m = SHADOW * k;
        let all = R { x: m, y: m, w: self.size.0 as f32 * k, h: self.size.1 as f32 * k };
        let r = ROUND * k;
        // black, with the same fine line and soft shadow as the small one
        backing(&mut pm, &all, r, k);
        let id = Transform::identity();
        self.zones.clear();
        let mut zones = vec![];
        let ink = paint(244, 245, 250, 255);
        let dim = paint(150, 154, 168, 255);
        let (x0, y0) = (m, m);

        // ---- the top: the logo (always DeskBudai), what you call the bot, what it's doing, and the buttons
        crate::logo::face(&mut pm, x0 + 20.0 * k, y0 + 16.0 * k, 21.0 * k);
        crate::logo::name(&mut pm, x0 + 49.0 * k, y0 + 32.0 * k, 11.5 * k);
        let (mut x, y, size) = (x0 + 20.0 * k, y0 + 55.0 * k, 13.0 * k);
        let more = self.taller() * k;
        // a task group's name goes in the corner, or if other buttons are there, at the end of the line below
        // (all of it over the shelf: Gather Round takes what's below that along with the eyes)
        let named = self.named(k).map(|(t, w, low)| {
            (t, R { x: all.x + all.w - SIDE * k - w, y: y0 + if low { 41.0 } else { 13.0 } * k, w, h: if low { 21.5 } else { 27.0 } * k }, low)
        });
        let taken = named.as_ref().filter(|n| n.2).map_or(0.0, |n| n.1.w + 6.0 * k);
        let leads = self.team.iter().find(|m| m.0.main).filter(|_| self.now.leading);
        if let Some((m, _)) = leads {
            // all of them are asked: the main one leads, whoever is picked
            let picked = self.team.iter().find(|p| p.1 && !p.0.main).map(|p| p.0.name.as_str()).filter(|_| state == "Ready");
            let first = if state == "Ready" { " is leading".to_string() } else { format!(" is leading \u{b7} {state}") };
            let rest = if picked.is_some() { measure(&format!("{first} \u{b7}  is picked"), false, size) } else { measure(&first, false, size) };
            let each = (all.w - 40.0 * k - taken - rest) / if picked.is_some() { 2.0 } else { 1.0 };
            let mut say = |t: &str, bold: bool| {
                words(&mut pm.as_mut(), t, bold, size, x, y, if bold { &ink } else { &dim });
                x += measure(t, bold, size);
            };
            say(&shorten(&m.name, size, each), true);
            say(&first, false);
            if let Some(p) = picked {
                say(" \u{b7} ", false);
                say(&shorten(p, size, each), true);
                say(" is picked", false);
            }
        } else if let Some((m, _)) = self.team.iter().find(|m| m.1) {
            // a group: about the one the next message goes to
            let what = if state == "Ready" && !self.now.offline { " is ready".to_string() } else { format!(" \u{b7} {shown}") };
            let name = shorten(&m.name, size, all.w - 40.0 * k - taken - measure(&what, false, size));
            words(&mut pm.as_mut(), &name, true, size, x, y, &ink);
            x += measure(&name, true, size);
            words(&mut pm.as_mut(), &what, false, size, x, y, &dim);
        } else if self.name == "DeskBudai" {
            let what = if state == "Ready" && !self.now.offline { format!("{ai} is ready") } else { shown.to_string() };
            words(&mut pm.as_mut(), &what, false, size, x, y, &dim);
        } else {
            // a long name is cut short, so it stays clear of the eyes
            let what = format!(" \u{b7} {shown}");
            let name = shorten(&self.name, size, face_at(self.size, k).x - x - 4.0 * k - measure(&what, false, size));
            words(&mut pm.as_mut(), &name, true, size, x, y, &ink);
            x += measure(&name, true, size);
            words(&mut pm.as_mut(), &what, false, size, x, y, &dim);
        }
        let mut bx = x0 + SIDE * k;
        for (t, z) in [("New Chat", Zone::New), ("Clear", Zone::Clear), ("Close", Zone::Close)] {
            let bw = measure(t, false, 13.0 * k) + 16.0 * k;
            let b = R { x: bx, y: y0 + 70.0 * k + more, w: bw, h: 28.0 * k };
            if let Some(p) = rounded(b.x, b.y, b.w, b.h, 14.0 * k) {
                pm.fill_path(&p, &paint(38, 40, 50, 255), FillRule::Winding, id, None);
            }
            words(&mut pm.as_mut(), t, false, 13.0 * k, b.x + 8.0 * k, b.y + 18.5 * k, &ink);
            zones.push((b, z));
            bx += bw + 6.0 * k;
        }
        // Speak Typed Replies: at the end of that row, or right after them where the eyes are
        let sp = R { x: if self.team.is_empty() { bx } else { all.x + all.w - (SIDE + 28.0) * k }, y: y0 + 70.0 * k + more, w: 28.0 * k, h: 28.0 * k };
        let aloud = self.ask.0.speak;
        if let Some(p) = rounded(sp.x, sp.y, sp.w, sp.h, sp.h / 2.0) {
            pm.fill_path(&p, &if aloud { paint(84, 58, 217, 255) } else { paint(38, 40, 50, 255) }, FillRule::Winding, id, None);
        }
        speaker(&mut pm, sp.x + sp.w / 2.0, sp.y + sp.h / 2.0, k, aloud);
        zones.push((sp, Zone::Speak));
        // Linked Screens: in the corner, or beside the eyes when they're there
        // (in a narrow box only "Send" fits between the logo and the eyes)
        let (alone, short) = (self.team.is_empty(), self.team.is_empty() && self.size.0 < 412);
        let (sw, said) = if short { (70.0 * k, "Send") } else { (88.0 * k, "Send To") };
        let send = R { x: if alone { face_at(self.size, k).x - sw + if short { 16.0 * k } else { 0.0 } } else { all.x + all.w - SIDE * k - sw }, y: y0 + 13.0 * k, w: sw, h: 27.0 * k };
        if !self.to.is_empty() {
            if let Some(p) = rounded(send.x, send.y, send.w, send.h, send.h / 2.0) {
                if self.menu {
                    pm.fill_path(&p, &paint(84, 58, 217, 255), FillRule::Winding, id, None);
                }
                pm.stroke_path(&p, &paint(84, 58, 217, 255), &Stroke { width: 1.4 * k, ..Default::default() }, id, None);
            }
            words(&mut pm.as_mut(), said, true, 12.5 * k, send.x + 12.0 * k, send.y + 17.8 * k, &ink);
            drop_mark(&mut pm, send.x + sw - 17.0 * k, send.y + 11.5 * k, k);
            zones.push((send, Zone::SendTo));
        }
        if let Some((t, b, _)) = &named {
            if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
                pm.fill_path(&p, &if self.tasks.2 { paint(84, 58, 217, 255) } else { paint(42, 35, 88, 255) }, FillRule::Winding, id, None);
                pm.stroke_path(&p, &paint(139, 115, 255, 255), &Stroke { width: 1.2 * k, ..Default::default() }, id, None);
            }
            words(&mut pm.as_mut(), t, true, 12.5 * k, b.x + 12.0 * k, b.y + b.h / 2.0 + 4.4 * k, &ink);
            drop_mark(&mut pm, b.x + b.w - 16.0 * k, b.y + b.h / 2.0 - 2.0 * k, k);
            zones.push((*b, Zone::Tasks));
        }
        if self.mail.on {
            let w = INTERCOM_W * k;
            let own = self.row() > 0.0;
            let b = R { x: if own { x0 + SIDE * k } else if self.to.is_empty() { (if alone { face_at(self.size, k).x + self.nearer() * k } else { send.x + sw }) - w } else { send.x - w - 8.0 * k }, y: if own { y0 + (HEAD - 9.0) * k + more } else { send.y }, w, h: send.h };
            if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
                if self.view.intercom() {
                    pm.fill_path(&p, &paint(84, 58, 217, 255), FillRule::Winding, id, None);
                }
                pm.stroke_path(&p, &paint(84, 58, 217, 255), &Stroke { width: 1.4 * k, ..Default::default() }, id, None);
            }
            words(&mut pm.as_mut(), "Intercom", true, 12.5 * k, b.x + 12.0 * k, b.y + 17.8 * k, &ink);
            drop_mark(&mut pm, b.x + w - 17.0 * k, b.y + 11.5 * k, k);
            zones.push((b, Zone::Intercom));
        }
        if self.team.is_empty() {
            zones.push((face_at(self.size, k), Zone::Face));
        }
        self.shelf(&mut pm, &all, k, &mut zones);

        let head = self.head();
        // ---- the bottom: the field and the microphone
        let f = self.field(k);
        let sb = side_button(self.size, k);
        let sb = R { y: sb.y + self.held.press * k, ..sb };
        if let Some(p) = rounded(sb.x, sb.y, sb.w, sb.h, sb.h / 2.0) {
            pm.fill_path(&p, &paint(38, 40, 50, 255), FillRule::Winding, id, None);
        }
        panel_icon(&mut pm, sb.x + sb.w / 2.0, sb.y + sb.h / 2.0, k);
        let needs = self.jobs.needs().len();
        if needs > 0 {
            if let Some(p) = tiny_skia::PathBuilder::from_circle(sb.x + sb.w - 5.0 * k, sb.y + 5.0 * k, 9.0 * k) {
                pm.fill_path(&p, &paint(227, 164, 68, 255), FillRule::Winding, id, None);
            }
            let t = needs.min(9).to_string();
            words(&mut pm.as_mut(), &t, true, 12.0 * k, sb.x + sb.w - 5.0 * k - measure(&t, true, 12.0 * k) / 2.0, sb.y + 9.5 * k, &paint(0, 0, 0, 255));
        }
        zones.push((sb, Zone::Side));
        if let Some(p) = rounded(f.x, f.y, f.w, f.h, f.h / 2.0) {
            pm.fill_path(&p, &paint(FIELD.0, FIELD.1, FIELD.2, 255), FillRule::Winding, id, None);
        }
        if self.adds() {
            let b = R { x: f.x - PLUS * k, w: f.h, ..f };
            crate::pics::plus(&mut pm, b, k);
            zones.push((b, Zone::Plus));
            self.waiting(&mut pm, &all, k, &mut zones);
        }
        let mic = R { x: f.x + f.w + 8.0 * k, y: f.y, w: f.h, h: f.h };
        // while something is being worked out, the microphone's place is for stopping it
        // a job is typed: no microphone there
        let writes = self.jobs_page().is_some();
        let stop = self.now.stop && state != "Listening" && !self.view.intercom() && !writes;
        let busy = state == "Listening" && !writes;
        let with = self.adds() && !self.tray.list.is_empty() && self.tray.blind().is_none();
        if let Some(p) = rounded(mic.x, mic.y, mic.w, mic.h, mic.h / 2.0) {
            pm.fill_path(&p, &if stop { paint(229, 72, 77, 255) } else if busy { paint(214, 92, 74, 255) } else { paint(84, 58, 217, 255) }, FillRule::Winding, id, None);
        }
        let (cx, cy) = (mic.x + mic.w / 2.0, mic.y + mic.h / 2.0);
        if stop {
            if let Some(p) = rounded(cx - 6.5 * k, cy - 6.5 * k, 13.0 * k, 13.0 * k, 2.5 * k) {
                pm.fill_path(&p, &paint(255, 255, 255, 255), FillRule::Winding, id, None);
            }
        } else if with && !busy || writes {
            crate::pics::arrow_up(&mut pm, (cx, cy), k);
        } else {
            mic_icon(&mut pm, cx, cy, k);
        }
        if self.asks_row() {
            self.ask_row(&mut pm, &all, k, &mut zones);
        }
        let mut over = all.y + all.h - (self.foot() - 6.0) * k;
        if let Some(page) = self.jobs_row() {
            crate::jobs::row_over(&mut pm, &self.jobs, page, all.x + SIDE * k, over, k, &mut zones);
            over += ASK_ROW * k;
        }
        if self.this_job_row() {
            crate::jobs::this_job(&mut pm, &self.jobs, all.x + SIDE * k, over, k, &mut zones);
        }
        zones.push((mic, if writes { Zone::Jobs(crate::jobs::Tap::Send) } else if stop { Zone::Stop } else if with && !busy { Zone::SendPics } else { Zone::Mic }));
        zones.push((f, Zone::Field));

        // ---- the conversation, newest at the bottom, cut off cleanly at the top and bottom
        let (top, bottom) = (y0 + head * k, all.y + all.h - self.foot() * k);
        let (bw, bh) = (all.w as u32, (bottom - top).max(1.0) as u32);
        let widest = self.size.0 as f32 - IN - SIDE - 6.0;
        ROOM.with(|r| r.set(widest));
        if let Some(mut body) = Pixmap::new(bw, bh) {
            // the paper keeps clear of the line round the edge
            if let Some(p) = tiny_skia::Rect::from_xywh(1.5 * k, 0.0, bw as f32 - 3.0 * k, bh as f32).map(tiny_skia::PathBuilder::from_rect) {
                body.fill_path(&p, &paint(PAPER.0, PAPER.1, PAPER.2, 255), FillRule::Winding, id, None);
            }
            let shown: &[Entry] = match self.view {
                View::Chat => log,
                View::One(_) => &self.data.one,
                _ => &[],
            };
            let jp = self.jobs_page();
            let history = self.view != View::Chat && jp.is_none();
            // (a conversation reads from the top until it's full, then its end shows)
            let said = matches!(self.view, View::Person | View::Job);
            // the history's buttons stay put at the top, over what scrolls
            let bar = if history || self.only.is_some() { 52.0 * k } else { 0.0 };
            // (and so does who an announcement goes to)
            let to = if said { crate::mail::to_tall(&self.mail, bw as f32 / k, bh as f32 / k) } else { 0.0 };
            let bar = bar + to * k + jp.map_or(0.0, |p| crate::jobs::tracker_tall(&self.jobs, p)) * k;
            // one Companion's chat: what it said before they joined, then its part in this one
            let only = self.only.clone().filter(|_| !history);
            let mut all_of: Vec<Block> = vec![];
            let how = With { copied: self.copied, now: &self.now, team: &self.team, last: log.len().wrapping_sub(1), done: state == "Ready" || state == "Talking" && !self.now.stop };
            if let Some(o) = &only {
                let name = self.team.iter().find(|m| m.0.id == *o).map(|m| m.0.name.clone());
                let (mut asked, mut pics) = (None, vec![]);
                all_of.extend(self.before.iter().flat_map(|e| blocks(usize::MAX, e, widest, &how)));
                for (i, e) in log.iter().enumerate() {
                    asked = e.you.clone().or(asked.filter(|_| e.follow));
                    if !e.follow {
                        pics = e.pics.clone();
                    }
                    if e.who.as_ref().is_some_and(|w| w == o || Some(w) == name.as_ref() || e.with.contains(o)) {
                        // (asked of all of them, the question is with the first one's answer)
                        let e = Entry { you: asked.clone(), pics: pics.clone(), ..e.clone() };
                        all_of.extend(blocks(i, &e, widest, &how));
                    }
                }
            } else {
                all_of.extend(shown.iter().enumerate().flat_map(|(i, e)| blocks(if history { usize::MAX } else { i }, e, widest, &how)));
            }
            if let Some(a) = self.now.allow.as_ref().filter(|_| !history && jp.is_none()) {
                let mut lines: Vec<String> = wrap(&a.text, NOTE, widest - 2.0 * PAD_X);
                if lines.len() > ALLOW_LINES {
                    // (the bridge sends no more than can be read here: all of it, or a part that can't be allowed)
                    lines.push(String::new());
                    lines.push("Scroll up to read all of it.".into());
                }
                all_of.push(match &a.pics {
                    Some(l) => Block::MaySend { title: a.title.clone(), lines, pics: l.clone() },
                    None if !a.choices.is_empty() => Block::Choose { ai: a.ai.clone(), head: a.head.clone(), lines, choices: a.choices.clone() },
                    None => Block::Allow { ai: a.ai.clone(), title: a.title.clone(), lines, part: a.part },
                });
            }
            let blocks = all_of;
            let empty = if only.is_some() { blocks.is_empty() } else { log.is_empty() };
            let guest = !history && self.came.is_some();
            let total = (blocks.iter().map(|b| b.height()).sum::<f32>() + 10.0 + if guest { CAME } else { 0.0 }) * k;
            let total = match self.view {
                View::List => self.list_tall() * k,
                View::People => crate::mail::people_tall(&self.mail) * k,
                View::Person => crate::mail::talk_tall(&self.mail, bw as f32 / k) * k,
                View::Picks => crate::mail::picks_tall(&self.mail, bw as f32 / k) * k,
                View::Job | View::JobNew | View::Notes => jp.map_or(0.0, |p| crate::jobs::tall(&self.jobs, p, &self.name, bw as f32 / k)) * k,
                _ => total,
            } + bar;
            self.most = (total - bh as f32).max(0.0);
            self.up = self.up.min(self.most);
            self.down = self.down.min(self.most);
            // the newest is always at the bottom, by the field; the history reads from the top
            let mut y = if said { bar - self.most + self.up } else if history || jp.is_some() { bar - self.down } else { bh as f32 - total + bar + self.up };
            self.links.clear();
            // (nothing's clicked through the button at the top)
            let under = if only.is_some() { bar } else { 0.0 };
            self.said = blocks.iter().flat_map(|b| b.said()).collect();
            // (marked words that have gone since)
            if self.held.marked.is_some_and(|(a, b)| a.0.max(b.0) >= self.said.len()) {
                (self.held.marked, self.held.marking) = (None, false);
            }
            let mut pen = Pen { marked: self.held.marked.and_then(in_order), beat, ..Default::default() };
            self.msgs = if matches!(self.view, View::Chat | View::One(_)) { spans(&blocks, y + top - y0, k) } else { vec![] };
            for b in &blocks {
                let tall = b.height() * k;
                let from = pen.n;
                if y + tall > 0.0 && y < bh as f32 {
                    let steps = b.draw(&mut body, &self.name, y, k, &mut pen);
                    for (r, z) in pen.press.drain(..) {
                        let (a, e) = ((r.y + top).max(top + under), (r.y + r.h + top).min(bottom));
                        if e > a {
                            zones.push((R { x: r.x + all.x, y: a, w: r.w, h: e - a }, z));
                        }
                    }
                    for (r, url) in pen.links.drain(..) {
                        let (a, z) = ((r.y + top).max(top + under), (r.y + r.h + top).min(bottom));
                        if z > a {
                            zones.push((R { x: r.x + all.x, y: a, w: r.w, h: z - a }, Zone::Link(self.links.len())));
                            self.links.push(url);
                        }
                    }
                    if let Some((r, i)) = steps.filter(|_| !history) {
                        let (a, z) = ((r.y + top).max(top + under), (r.y + r.h + top).min(bottom));
                        if z > a {
                            zones.push((R { x: r.x + all.x, y: a, w: r.w, h: z - a }, Zone::Steps(i)));
                        }
                    }
                }
                pen.n = from + b.said().len(); // (whether or not it was drawn)
                y += tall;
            }
            // marked words can be copied, with a button beside their end
            if let Some((_, end)) = pen.marked.filter(|_| !self.held.marking) {
                if let Some(l) = pen.lines.iter().find(|l| l.n == end.0) {
                    let (s, a, b) = (13.0 * k, "Copy", "Ctrl + C");
                    let w = measure(a, true, s) + measure(b, false, s) + 36.0 * k;
                    let h = 32.0 * k;
                    let c = R { x: (l.x + l.upto(end.1) - w / 2.0).clamp(8.0 * k, (bw as f32 - w - 8.0 * k).max(8.0 * k)), y: (l.y + l.h + 6.0 * k).min(bh as f32 - h - 6.0 * k).max(bar + 6.0 * k), w, h };
                    if let Some(p) = rounded(c.x, c.y, c.w, c.h, 8.0 * k) {
                        body.fill_path(&p, &paint(44, 46, 58, 255), FillRule::Winding, id, None);
                        body.stroke_path(&p, &paint(96, 100, 116, 255), &Stroke { width: k, ..Default::default() }, id, None);
                    }
                    words(&mut body.as_mut(), a, true, s, c.x + 12.0 * k, c.y + 20.5 * k, &ink);
                    words(&mut body.as_mut(), b, false, s, c.x + 24.0 * k + measure(a, true, s), c.y + 20.5 * k, &dim);
                    zones.insert(0, (R { x: c.x + all.x, y: c.y + top, ..c }, Zone::CopyMarked));
                }
            }
            self.lines = pen.lines;
            for l in &mut self.lines {
                (l.x, l.y) = (l.x + all.x, l.y + top);
            }
            if let Some(page) = jp {
                let mut at = vec![];
                crate::jobs::draw(&mut body, &self.jobs, page, &self.name, y, k, &mut at);
                if bar > 0.0 {
                    if let Some(p) = tiny_skia::Rect::from_xywh(1.5 * k, 0.0, bw as f32 - 3.0 * k, bar).map(tiny_skia::PathBuilder::from_rect) {
                        body.fill_path(&p, &paint(PAPER.0, PAPER.1, PAPER.2, 255), FillRule::Winding, id, None);
                    }
                    at.retain(|(r, _)| r.y + r.h > bar);
                    for (r, _) in &mut at {
                        let cut = (bar - r.y).max(0.0);
                        (r.y, r.h) = (r.y + cut, r.h - cut);
                    }
                    crate::jobs::tracker(&mut body, &self.jobs, k, &mut at);
                }
                for (r, z) in at {
                    let (a, e) = ((r.y + top).max(top), (r.y + r.h + top).min(bottom));
                    if e > a {
                        zones.push((R { x: r.x + all.x, y: a, w: r.w, h: e - a }, z));
                    }
                }
            } else if bar > 0.0 {
                let mut at = vec![];
                if self.view == View::List {
                    self.list(&mut body, y, k, &mut at);
                }
                if let Some(p) = tiny_skia::Rect::from_xywh(1.5 * k, 0.0, bw as f32 - 3.0 * k, bar).map(tiny_skia::PathBuilder::from_rect) {
                    body.fill_path(&p, &paint(PAPER.0, PAPER.1, PAPER.2, 255), FillRule::Winding, id, None);
                }
                match self.view {
                    View::People => crate::mail::people(&mut body, &self.mail, y, k, &mut at),
                    View::Person => crate::mail::talk(&mut body, &self.mail, y, k, &mut at),
                    View::Picks => crate::mail::picks(&mut body, &self.mail, y, k, &mut at),
                    _ => {}
                }
                let buttons: Vec<(String, Zone, bool)> = match self.view {
                    View::One(c) => {
                        let mut l = vec![("\u{2039} Back".into(), Zone::History, false), ("Carry On This Chat".into(), Zone::Carry(c), true)];
                        // (another Companion's is only looked at here)
                        if !crate::engine::is_others(c) {
                            l.push((if self.sure == Some(c) { "Sure?".into() } else { "Delete".into() }, Zone::Delete(c), false));
                        }
                        l
                    }
                    View::People | View::Person | View::Picks => vec![],
                    View::List => vec![("\u{2039} Back to the Chat".into(), Zone::Back, false)],
                    View::Chat => vec![("\u{2039} Everyone's Chat".into(), Zone::Back, false)],
                    View::Job | View::JobNew | View::Notes => vec![],
                };
                let mut x = 14.0 * k;
                let mut top_row = vec![];
                for (t, z, main) in buttons {
                    let s = 13.0 * k;
                    let w = measure(&t, false, s) + 24.0 * k;
                    if let Zone::Delete(_) = z {
                        x = bw as f32 - w - 14.0 * k;
                    }
                    let b = R { x, y: 11.0 * k, w, h: 30.0 * k };
                    if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
                        body.fill_path(&p, &if main { paint(84, 58, 217, 255) } else { paint(38, 40, 50, 255) }, FillRule::Winding, id, None);
                    }
                    words(&mut body.as_mut(), &t, false, s, b.x + 12.0 * k, b.y + 19.5 * k, &ink);
                    top_row.push((b, z));
                    x += w + 8.0 * k;
                }
                if self.view.intercom() {
                    // over the messages that go up behind it
                    if let Some(p) = tiny_skia::Rect::from_xywh(1.5 * k, 0.0, bw as f32 - 3.0 * k, bar).map(tiny_skia::PathBuilder::from_rect) {
                        body.fill_path(&p, &paint(PAPER.0, PAPER.1, PAPER.2, 255), FillRule::Winding, id, None);
                    }
                    let s = 16.0 * k;
                    if self.view == View::People {
                        words(&mut body.as_mut(), "Intercom", true, s, 18.0 * k, 32.0 * k, &ink);
                    } else if self.view == View::Picks {
                        let t = "\u{2039} Send To";
                        words(&mut body.as_mut(), t, true, s, 18.0 * k, 32.0 * k, &ink);
                        top_row.push((R { x: 8.0 * k, y: 6.0 * k, w: measure(t, true, s) + 22.0 * k, h: 38.0 * k }, Zone::Announce));
                        let w = measure("Done", true, 12.5 * k) + 26.0 * k;
                        let b = R { x: bw as f32 - w - 16.0 * k, y: 12.0 * k, w, h: 27.0 * k };
                        if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
                            body.fill_path(&p, &paint(84, 58, 217, 255), FillRule::Winding, id, None);
                        }
                        words(&mut body.as_mut(), "Done", true, 12.5 * k, b.x + 13.0 * k, b.y + 17.8 * k, &ink);
                        top_row.push((b, Zone::Announce));
                    } else {
                        let mut room = bw as f32 - 36.0 * k;
                        if self.mail.open != "all" {
                            let w = measure("Send Urgent", true, 12.5 * k) + 24.0 * k;
                            let b = R { x: bw as f32 - w - 16.0 * k, y: 12.0 * k, w, h: 27.0 * k };
                            if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
                                body.stroke_path(&p, &paint(84, 58, 217, 255), &Stroke { width: 1.4 * k, ..Default::default() }, id, None);
                            }
                            words(&mut body.as_mut(), "Send Urgent", true, 12.5 * k, b.x + 12.0 * k, b.y + 17.8 * k, &ink);
                            top_row.push((b, Zone::Alert));
                            room -= w + 8.0 * k;
                        }
                        let t = shorten(&format!("\u{2039} {}", self.mail.name()), s, room);
                        words(&mut body.as_mut(), &t, true, s, 18.0 * k, 32.0 * k, &ink);
                        top_row.push((R { x: 8.0 * k, y: 6.0 * k, w: measure(&t, true, s) + 22.0 * k, h: 38.0 * k }, Zone::People));
                        crate::mail::to_card(&mut body, &self.mail, 52.0 * k, to, k, &mut top_row);
                        if self.mail.open == "all" && self.mail.send.is_none() {
                            let t = "Announce to the whole house";
                            words(&mut body.as_mut(), t, false, 14.0 * k, (bw as f32 - measure(t, false, 14.0 * k)) / 2.0, bh as f32 / 2.0, &dim);
                        }
                    }
                }
                // what's under the buttons can't be clicked through them
                for (r, z) in top_row.into_iter().chain(at.into_iter().filter(|(r, _)| r.y >= bar)) {
                    // (nor through the field)
                    let h = r.h.min(bottom - top - r.y);
                    if h > 0.0 {
                        zones.push((R { x: r.x + all.x, y: r.y + top, w: r.w, h }, z));
                    }
                }
                if self.view == View::List && self.data.list.is_empty() {
                    let s = 14.0 * k;
                    let t = if self.data.searching { "Nothing with those words." } else { "No chats yet." };
                    words(&mut body.as_mut(), t, false, s, (bw as f32 - measure(t, false, s)) / 2.0, bh as f32 / 2.0, &dim);
                }
            }
            if let Some((from, page, _)) = self.came.as_ref().filter(|_| guest) {
                // a page from a bot, after the conversation
                let c = R { x: 16.0 * k, y: y + 6.0 * k, w: bw as f32 - 32.0 * k, h: (CAME - 12.0) * k };
                if let Some(p) = rounded(c.x, c.y, c.w, c.h, 16.0 * k) {
                    body.fill_path(&p, &paint(34, 36, 46, 255), FillRule::Winding, id, None);
                }
                let s = 14.0 * k;
                let t = fit(&format!("From the {from} Bot"), s, c.w - 24.0 * k);
                words(&mut body.as_mut(), &t, true, s, c.x + (c.w - measure(&t, true, s)) / 2.0, c.y + 26.0 * k, &ink);
                let side = 190.0 * k;
                let (px, py) = (c.x + (c.w - side) / 2.0, c.y + 40.0 * k);
                if let Some(p) = rounded(px, py, side, side, 32.0 * k) {
                    let z = side / page.width() as f32;
                    let how = tiny_skia::Pattern::new(page.as_ref(), tiny_skia::SpreadMode::Pad, tiny_skia::FilterQuality::Bilinear, 1.0, Transform::from_scale(z, z).post_translate(px, py));
                    body.fill_path(&p, &tiny_skia::Paint { shader: how, anti_alias: true, ..Default::default() }, FillRule::Winding, id, None);
                }
                let (a, b) = (measure("Keep It Here", false, s) + 28.0 * k, measure("Send Back", false, s) + 28.0 * k);
                let mut x = c.x + (c.w - a - b - 8.0 * k) / 2.0;
                for (t, z, w) in [("Keep It Here", Zone::KeepIt, a), ("Send Back", Zone::SendBack, b)] {
                    let r = R { x, y: py + side + 12.0 * k, w, h: 30.0 * k };
                    if let Some(p) = rounded(r.x, r.y, r.w, r.h, r.h / 2.0) {
                        body.fill_path(&p, &if z == Zone::KeepIt { paint(84, 58, 217, 255) } else { paint(52, 54, 66, 255) }, FillRule::Winding, id, None);
                    }
                    words(&mut body.as_mut(), t, false, s, r.x + 14.0 * k, r.y + 20.0 * k, &ink);
                    let (top_y, end) = ((r.y + top).max(top), (r.y + r.h + top).min(bottom));
                    if end > top_y {
                        zones.push((R { x: r.x + all.x, y: top_y, w: r.w, h: end - top_y }, z));
                    }
                    x += w + 8.0 * k;
                }
            } else if empty && !history && jp.is_none() && self.cleared && only.is_none() {
                let (s, at) = (14.0 * k, bh as f32 / 2.0);
                let t = "Chat cleared. The AI still remembers it.";
                words(&mut body.as_mut(), t, false, s, (bw as f32 - measure(t, false, s)) / 2.0, at - 14.0 * k, &dim);
                let uw = measure("Undo", false, s) + 32.0 * k;
                let u = R { x: (bw as f32 - uw) / 2.0, y: at + 2.0 * k, w: uw, h: 32.0 * k };
                if let Some(p) = rounded(u.x, u.y, u.w, u.h, 16.0 * k) {
                    body.fill_path(&p, &paint(38, 40, 50, 255), FillRule::Winding, id, None);
                }
                words(&mut body.as_mut(), "Undo", false, s, u.x + 16.0 * k, u.y + 21.0 * k, &ink);
                zones.push((R { x: u.x + all.x, y: u.y + top, ..u }, Zone::Undo));
            } else if empty && !history && jp.is_none() {
                for (i, t) in ["Ask me anything.", "Type below, or hold the microphone and talk."].iter().enumerate() {
                    let s = 14.0 * k;
                    words(&mut body.as_mut(), t, false, s, (bw as f32 - measure(t, false, s)) / 2.0, bh as f32 / 2.0 + (i as f32 * 22.0 - 8.0) * k, &dim);
                }
            }
            if self.most > 0.0 {
                let th = bh as f32 - 8.0 * k;
                let len = (th * bh as f32 / total).max(24.0 * k);
                let at = (th - len) * if (history || jp.is_some()) && !said { self.down / self.most } else { 1.0 - self.up / self.most };
                if let Some(p) = rounded(bw as f32 - 7.0 * k, 4.0 * k + at, 3.0 * k, len, 1.5 * k) {
                    body.fill_path(&p, &paint(90, 94, 108, 255), FillRule::Winding, id, None);
                }
            }
            (self.blocks, self.paints, self.painted) = (blocks, self.paints.wrapping_add(1), self.view);
            let mailed = self.letter.n != 0 && !self.letter.kind.is_empty();
            if let Some(n) = self.news.as_ref().filter(|_| !mailed) {
                let mut at = vec![];
                crate::mail::card(&mut body, &n.card(), bar, k, &mut at);
                zones.splice(0..0, at.into_iter().map(|(r, z)| (R { x: r.x + all.x, y: r.y + top, ..r }, match z { Zone::MailTap(i) => Zone::NewsTap(i), Zone::MailShut => Zone::NewsShut, z => z })));
            }
            if mailed && self.letter.n != self.hide_mail {
                let mut at = vec![];
                // (while it's opening it's drawn over the rest, and can't be pressed yet)
                if let Some(mut alone) = Pixmap::new(bw, bh).filter(|_| self.opening()) {
                    crate::mail::card(&mut alone, &self.letter, bar, k, &mut at);
                    self.card_pm = at.pop().and_then(|(c, _)| {
                        let r = tiny_skia::IntRect::from_xywh(c.x as i32 - 1, c.y as i32 - 1, c.w as u32 + 4, c.h as u32 + 4)?;
                        Some((alone.clone_rect(r)?, (all.x + r.x() as f32 + r.width() as f32 / 2.0, top + r.y() as f32 + r.height() as f32 / 2.0)))
                    });
                    at.clear();
                } else {
                    crate::mail::card(&mut body, &self.letter, bar, k, &mut at);
                }
                zones.splice(0..0, at.into_iter().map(|(r, z)| (R { x: r.x + all.x, y: r.y + top, ..r }, z)));
            }
            if !self.note.is_empty() {
                let s = 13.0 * k;
                let t = fit(&self.note, s, bw as f32 - 60.0 * k);
                let w = measure(&t, false, s) + 28.0 * k;
                if let Some(p) = rounded((bw as f32 - w) / 2.0, bh as f32 - 42.0 * k, w, 30.0 * k, 15.0 * k) {
                    body.fill_path(&p, &paint(52, 54, 66, 255), FillRule::Winding, id, None);
                }
                words(&mut body.as_mut(), &t, false, s, (bw as f32 - w) / 2.0 + 14.0 * k, bh as f32 - 22.0 * k, &ink);
            }
            pm.draw_pixmap(all.x as i32, top as i32, body.as_ref(), &PixmapPaint::default(), id, None);
            zones.push((R { x: all.x, y: top, w: all.w, h: bottom - top }, Zone::Body));
            // This Job's list, over the page
            if self.view == View::Job {
                crate::jobs::menu(&mut pm, &self.jobs, R { x: all.x, y: top, w: all.w, h: bottom - top }, k, &mut zones);
            }
        }
        zones.push((all, Zone::Header));
        if self.menu && !self.to.is_empty() {
            // the list of screens, over everything
            let (row, s) = (34.0 * k, 14.0 * k);
            let n = self.to.len().min(((all.h - 100.0 * k) / row) as usize);
            let w = 200.0 * k;
            let m = R { x: (send.x + send.w - w).max(all.x + 8.0 * k), y: send.y + send.h + 6.0 * k, w, h: 36.0 * k + n as f32 * row + 6.0 * k };
            if let Some(p) = rounded(m.x, m.y, m.w, m.h, 14.0 * k) {
                pm.fill_path(&p, &paint(28, 29, 38, 255), FillRule::Winding, id, None);
                pm.stroke_path(&p, &paint(85, 88, 102, 255), &Stroke { width: k, ..Default::default() }, id, None);
            }
            words(&mut pm.as_mut(), "Send This Chat To", true, 12.5 * k, m.x + 16.0 * k, m.y + 23.0 * k, &dim);
            let mut over = vec![];
            for (i, t) in self.to.iter().take(n).enumerate() {
                let r = R { x: m.x + 6.0 * k, y: m.y + 34.0 * k + i as f32 * row, w: m.w - 12.0 * k, h: row };
                words(&mut pm.as_mut(), &fit(t, s, r.w - 20.0 * k), false, s, r.x + 10.0 * k, r.y + 22.0 * k, &ink);
                over.push((r, Zone::Send(i)));
            }
            over.push((m, Zone::SendTo));
            over.append(&mut zones);
            zones = over;
        }
        self.tasks_at = named.as_ref().filter(|_| self.tasks.2).map(|n| self.task_list(&mut pm, &all, &n.1, k, &mut zones));
        self.over(&mut pm, &all, k, &sp, &mut zones);
        self.inner = Some((pm, zones));
        self.join(dpi);
    }
    /// The box with as much of the side bar beside it as shows now.
    fn join(&mut self, dpi: u32) {
        let (k, slide) = (self.k, self.slide);
        let Some((mut pm, mut zones)) = self.inner.take() else { return };
        self.beside_at = Some((slide.to_bits(), self.held.fade.to_bits()));
        let all = R { x: SHADOW * k, y: SHADOW * k, w: self.size.0 as f32 * k, h: self.size.1 as f32 * k };
        let sw = (slide * k).round();
        let by = sw - std::mem::replace(&mut self.moved, sw);
        self.lines.iter_mut().for_each(|l| l.x += by);
        if let Some(r) = &mut self.tasks_at {
            r.x += by;
        }
        let mut alone = (None, zones.clone());
        if slide > 0.0 {
            let (w, h) = self.window(dpi);
            if let Some(mut whole) = Pixmap::new(w as u32, h as u32) {
                for z in &mut zones {
                    z.0.x += sw;
                }
                self.beside(&mut whole, &pm, sw, k, &mut zones);
                alone.0 = Some(std::mem::replace(&mut pm, whole));
            }
        }
        self.inner = Some((alone.0.unwrap_or_else(|| pm.clone()), alone.1));
        // any edge or corner makes it bigger or smaller, the side bar's too
        let (whole, e, g) = (R { w: all.w + (slide * k).round(), ..all }, 5.0 * k, 16.0 * k);
        let (right, low) = (whole.x + whole.w, whole.y + whole.h);
        for (r, z) in [
            (R { x: whole.x, y: whole.y, w: whole.w, h: e }, 2),
            (R { x: whole.x, y: low - e, w: whole.w, h: e }, 8),
            (R { x: whole.x, y: whole.y, w: e, h: whole.h }, 1),
            (R { x: right - e, y: whole.y, w: e, h: whole.h }, 4),
            (R { x: whole.x, y: whole.y, w: g, h: g }, 3),
            (R { x: right - g, y: whole.y, w: g, h: g }, 6),
            (R { x: whole.x, y: low - g, w: g, h: g }, 9),
            (R { x: right - g, y: low - g, w: g, h: g }, 12),
        ] {
            zones.insert(0, (r, Zone::Edge(z)));
        }
        self.zones = zones;
        self.flat.clear();
        self.flat.extend(pm.data().chunks_exact(4).map(bgra));
        self.layer = Some(pm);
    }
}

/// A pixel of the drawing as Windows wants it.
fn bgra(c: &[u8]) -> u32 {
    (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
}
/// How far down the bot's screen the slice with the eyes starts.
fn skip(side: usize, h: usize) -> usize {
    side.saturating_sub(h) * 46 / 100
}
/// How far down the shelf of a group starts, and where each one's place on it is in the box: all as wide, in two rows if
/// there are too many for one. In ordinary pixels.
const CARDS_Y: f32 = 64.0;
/// Behind the chat that's on show, in the side bar.
const LIT: (u8, u8, u8) = (38, 36, 64);
fn shelf(n: usize, wide: f32) -> Vec<R> {
    let room = wide - 2.0 * SIDE;
    let most = ((room / 60.0) as usize).max(1);
    let row = n.div_ceil(n.div_ceil(most).max(1)).max(1);
    let w = room / row as f32;
    (0..n).map(|i| R { x: SIDE + (i % row) as f32 * w, y: CARDS_Y + (i / row) as f32 * (CARD + CARD_GAP), w, h: CARD }).collect()
}
fn field(size: (u16, u16), k: f32) -> R {
    let (w, h) = (size.0 as f32, size.1 as f32);
    R { x: (SHADOW + SIDE + BTN) * k, y: (SHADOW + h - FOOT + 10.0) * k, w: (w - 2.0 * SIDE - 48.0 - BTN) * k, h: 40.0 * k }
}
/// The side bar's button, beside the field.
fn side_button(size: (u16, u16), k: f32) -> R {
    let f = field(size, k);
    R { x: (SHADOW + SIDE) * k, w: f.h, ..f }
}
fn face_at(size: (u16, u16), k: f32) -> R {
    R { x: ((SHADOW + size.0 as f32 - FACE_W - 8.0) * k).round(), y: ((SHADOW + 10.0) * k).round(), w: (FACE_W * k).round(), h: (FACE_H * k).round() }
}

/// The microphone.
pub(crate) fn mic_icon(pm: &mut Pixmap, cx: f32, cy: f32, k: f32) {
    let (white, id) = (paint(255, 255, 255, 255), Transform::identity());
    if let Some(p) = rounded(cx - 3.5 * k, cy - 9.5 * k, 7.0 * k, 12.0 * k, 3.5 * k) {
        pm.fill_path(&p, &white, FillRule::Winding, id, None);
    }
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(cx - 6.5 * k, cy - 0.5 * k);
    b.cubic_to(cx - 6.5 * k, cy + 7.5 * k, cx + 6.5 * k, cy + 7.5 * k, cx + 6.5 * k, cy - 0.5 * k);
    b.move_to(cx, cy + 5.5 * k);
    b.line_to(cx, cy + 9.0 * k);
    if let Some(p) = b.finish() {
        pm.stroke_path(&p, &white, &Stroke { width: 1.8 * k, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, id, None);
    }
}
/// A loudspeaker, with waves or crossed out.
fn speaker(pm: &mut Pixmap, cx: f32, cy: f32, k: f32, on: bool) {
    let (ink, id) = (if on { paint(255, 255, 255, 255) } else { paint(150, 154, 168, 255) }, Transform::identity());
    let line = Stroke { width: 1.6 * k, line_cap: tiny_skia::LineCap::Round, ..Default::default() };
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(cx - 8.0 * k, cy - 2.6 * k);
    b.line_to(cx - 5.0 * k, cy - 2.6 * k);
    b.line_to(cx - 1.0 * k, cy - 6.0 * k);
    b.line_to(cx - 1.0 * k, cy + 6.0 * k);
    b.line_to(cx - 5.0 * k, cy + 2.6 * k);
    b.line_to(cx - 8.0 * k, cy + 2.6 * k);
    b.close();
    if let Some(p) = b.finish() {
        pm.fill_path(&p, &ink, FillRule::Winding, id, None);
    }
    let mut b = tiny_skia::PathBuilder::new();
    if on {
        for r in [2.6, 5.2] {
            b.move_to(cx + (1.4 + r * 0.45) * k, cy - r * k);
            b.quad_to(cx + (1.4 + r * 1.25) * k, cy, cx + (1.4 + r * 0.45) * k, cy + r * k);
        }
    } else {
        b.move_to(cx + 2.2 * k, cy - 2.6 * k);
        b.line_to(cx + 7.4 * k, cy + 2.6 * k);
        b.move_to(cx + 7.4 * k, cy - 2.6 * k);
        b.line_to(cx + 2.2 * k, cy + 2.6 * k);
    }
    if let Some(p) = b.finish() {
        pm.stroke_path(&p, &ink, &line, id, None);
    }
}
/// A small closed padlock: this one stays where it is.
fn padlock(pm: &mut Pixmap, cx: f32, cy: f32, k: f32) {
    let (ink, id) = (paint(182, 165, 255, 255), Transform::identity());
    if let Some(p) = rounded(cx - 4.5 * k, cy - 0.5 * k, 9.0 * k, 7.0 * k, 1.8 * k) {
        pm.fill_path(&p, &ink, FillRule::Winding, id, None);
    }
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(cx - 2.7 * k, cy);
    b.line_to(cx - 2.7 * k, cy - 2.4 * k);
    b.cubic_to(cx - 2.7 * k, cy - 6.0 * k, cx + 2.7 * k, cy - 6.0 * k, cx + 2.7 * k, cy - 2.4 * k);
    b.line_to(cx + 2.7 * k, cy);
    if let Some(p) = b.finish() {
        pm.stroke_path(&p, &ink, &Stroke { width: 1.5 * k, ..Default::default() }, id, None);
    }
}
/// One message of the conversation, for the films: which of its parts, where it is (real pixels, from the corner of the box) and
/// how tall. `ask`: it isn't one, but a question with Allow and Deny; `wait`: there's nothing in it to read yet.
#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    from: usize,
    to: usize,
    pub y: f32,
    pub tall: f32,
    pub ask: bool,
    pub wait: bool,
}
fn spans(blocks: &[Block], mut y: f32, k: f32) -> Vec<Message> {
    let mut out: Vec<Message> = vec![];
    let mut yours = false;
    for (i, b) in blocks.iter().enumerate() {
        let tall = b.height() * k;
        // (several AIs' answers have no name over them all)
        let new = match b {
            Block::Head { bot, .. } => {
                yours = !bot;
                true
            }
            Block::Steps { .. } | Block::Answer(_) => std::mem::take(&mut yours),
            Block::Allow { .. } | Block::MaySend { .. } | Block::Choose { .. } => true,
            _ => false,
        };
        if new || out.is_empty() {
            out.push(Message { from: i, to: i, y, tall: 0.0, ask: matches!(b, Block::Allow { .. } | Block::MaySend { .. } | Block::Choose { .. }), wait: false });
        }
        if let Some(m) = out.last_mut() {
            (m.to, m.tall) = (i + 1, m.tall + tall);
            m.wait |= matches!(b, Block::Thought { .. });
        }
        y += tall;
    }
    out
}
/// The one that's before the other first; None if there's nothing between them.
fn in_order((a, b): (Spot, Spot)) -> Option<(Spot, Spot)> {
    (a != b).then(|| if a < b { (a, b) } else { (b, a) })
}

/// The mark on a button that opens a list.
fn drop_mark(pm: &mut Pixmap, x: f32, y: f32, k: f32) {
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(x - 4.0 * k, y);
    b.line_to(x + 4.0 * k, y);
    b.line_to(x, y + 5.0 * k);
    b.close();
    if let Some(p) = b.finish() {
        pm.fill_path(&p, &paint(244, 245, 250, 255), FillRule::Winding, Transform::identity(), None);
    }
}

/// A window with a bar down one side: the side bar's button.
fn panel_icon(pm: &mut Pixmap, cx: f32, cy: f32, k: f32) {
    let line = Stroke { width: 1.6 * k, ..Default::default() };
    let white = paint(244, 245, 250, 255);
    if let Some(p) = rounded(cx - 8.0 * k, cy - 7.0 * k, 16.0 * k, 14.0 * k, 3.5 * k) {
        pm.stroke_path(&p, &white, &line, Transform::identity(), None);
    }
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(cx - 2.5 * k, cy - 7.0 * k);
    b.line_to(cx - 2.5 * k, cy + 7.0 * k);
    if let Some(p) = b.finish() {
        pm.stroke_path(&p, &white, &line, Transform::identity(), None);
    }
}

/// The bold text `s`, cut short with an ellipsis if it's wider than `room`.
pub fn shorten(s: &str, size: f32, room: f32) -> String {
    if measure(s, true, size) <= room {
        return s.to_string();
    }
    let mut t = s.to_string();
    while !t.is_empty() && measure(&t, true, size) + measure("\u{2026}", true, size) > room {
        t.pop();
    }
    format!("{}\u{2026}", t.trim_end())
}

/// Behind one of several answers.
const BOX: (u8, u8, u8) = (32, 34, 43);
thread_local! {
    /// how wide the messages can be now
    static ROOM: std::cell::Cell<f32> = const { std::cell::Cell::new(314.0) };
}

enum Block {
    /// who it's from: the bot or you, and when
    Head { bot: bool, at: String, who: Option<Who> },
    /// what was said, or what went wrong, or that it was stopped
    Says { lines: Vec<String>, glue: Vec<&'static str>, tone: Tone, links: Vec<crate::links::Link> },
    /// thinking now
    Thought { lines: Vec<String>, i: usize, open: bool },
    /// "Answered in 3 s", with the steps when opened out
    Note { lines: Vec<String>, i: usize, open: bool },
    /// a small word about how it went
    Aside(String),
    /// the local AI wants to do something: Allow or Deny
    Allow { ai: String, title: String, lines: Vec<String>, /** only part of it: there's no Allow */ part: bool },
    /// may these pictures go to a cloud AI? Send or Don't Send
    MaySend { title: String, lines: Vec<String>, pics: Vec<Pic> },
    /// a question with buttons of its own
    Choose { ai: String, head: String, lines: Vec<String>, choices: Vec<String> },
    /// a picture a bot has made, as wide as the box
    Made(Pic),
    /// the pictures a question was asked with
    Pics(Vec<Pic>),
    /// one of several that couldn't see them
    Out(String),
    /// how several AIs are getting on with comparing notes
    Steps { lines: Vec<String> },
    /// one AI's answer, or the one they agree on
    Answer(Box<Answer>),
    /// those of the group whose answers are folded away, and whether they're open: click to change that
    Fold { i: usize, said: String, open: bool },
    /// what can be done with the reply over it
    Row { buttons: Vec<(String, Zone)> },
}
#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Plain,
    Problem,
    Dim,
}
/// Which of a group it is: its name, its eyes if it's still here, and whether it's the main one.
type Who = (String, Option<crate::spring::Eyes>, bool);
struct Answer {
    ais: Vec<String>,
    name: String,
    /// in a group: which Companion's it is, its AI, and whether it's the one that leads
    who: Option<Who>,
    ai: String,
    leads: bool,
    agreed: bool,
    ms: Option<u32>,
    lines: Vec<String>,
    glue: Vec<&'static str>,
    more: Vec<String>,
    more_glue: Vec<&'static str>,
    links: Vec<crate::links::Link>,
    bad: bool,
    buttons: Vec<(String, Zone)>,
}
/// With more lines than this in what an AI wants to do, the box says there's more above.
const ALLOW_LINES: usize = 16;
struct With<'a> {
    copied: Option<(usize, u8)>,
    now: &'a Now,
    team: &'a [(Member, bool)],
    /// the last question, and whether it's done with
    last: usize,
    done: bool,
}
impl With<'_> {
    /// Hear It and Copy for one answer.
    fn reply(&self, i: usize, n: u8) -> Vec<(String, Zone)> {
        vec![if self.now.hearing == Some((i, n)) { ("Stop Reading".into(), Zone::Hush) } else { ("Hear It".into(), Zone::Hear(i, n)) }, (if self.copied == Some((i, n)) { "Copied" } else { "Copy" }.into(), Zone::Copy(i, n))]
    }
    /// What can be done about one that was stopped or went wrong.
    fn over(&self, i: usize, e: &Entry) -> Option<Block> {
        if i != self.last || !self.done || e.you.is_none() && !e.follow {
            return None;
        }
        let (again, edit) = ((if e.stopped { "Ask Again" } else { "Try Again" }.to_string(), Zone::Again(i)), ("Edit My Question".to_string(), Zone::Edit(i)));
        let mut buttons = if e.stopped { vec![edit, again] } else { vec![again, edit] };
        if !self.now.others.is_empty() {
            buttons.push(("Ask Another".into(), Zone::Another(i)));
        }
        Some(Block::Row { buttons })
    }
    fn who(&self, m: &Member) -> Who {
        (m.name.clone(), Some(m.eyes()), m.main)
    }
}
/// What goes between each line and the next when they're copied: they were cut to fit, or that's how the text is.
fn glue(text: &str, lines: &[String]) -> Vec<&'static str> {
    let mut rest = text;
    lines.iter().map(|l| {
        let l = l.trim();
        rest = rest.find(l).map_or(rest, |at| &rest[at + l.len()..]);
        let gap = &rest[..rest.find(|c: char| !c.is_whitespace()).unwrap_or(rest.len())];
        match gap.find('\n') {
            Some(n) => {
                rest = &rest[n + 1..];
                "\n"
            }
            None if gap.is_empty() && !rest.is_empty() => "",
            None => " ",
        }
    }).collect()
}
fn says(t: &str, max: f32, tone: Tone, links: Vec<crate::links::Link>) -> Block {
    let lines = wrap(t, FONT, max);
    Block::Says { glue: glue(t, &lines), lines, tone, links }
}

/// What one question looks like in the box, for lines up to `max` wide. (`i` is usize::MAX for an old one: nothing is to be
/// done with it.)
fn blocks(i: usize, e: &Entry, max: f32, how: &With) -> Vec<Block> {
    if let Some(t) = &e.aside {
        return vec![Block::Aside(t.clone())];
    }
    let mut out = vec![];
    let team = how.team;
    // which of a group answers (one that has left since goes by the name that was kept)
    let mut who: Option<Who> = e.who.as_ref().map(|w| team.iter().find(|m| m.0.id == *w || m.0.name == *w).map_or((w.clone(), None, false), |m| how.who(&m.0)));
    if let Some((n, _, main)) = who.as_mut().filter(|_| !e.with.is_empty()) {
        *n = crate::team::and(std::iter::once(n.clone()).chain(e.with.iter().filter_map(|w| team.iter().find(|m| m.0.id == *w)).map(|m| m.0.name.clone())).collect());
        *main = false;
    }
    if let Some(y) = &e.you {
        out.push(Block::Head { bot: false, who: None, at: match e.all.as_ref().map(|r| &r.each[..]) {
            Some([one]) => format!("{} \u{b7} Asked {}", e.at, one.name),
            Some(_) => format!("{} \u{b7} Asked All", e.at),
            None => e.at.clone(),
        } });
        out.push(says(y.trim(), max, Tone::Plain, vec![]));
        if !e.pics.is_empty() {
            out.push(Block::Pics(e.pics.clone()));
        }
    }
    if let Some(r) = &e.all {
        // (in a group each box says whose it is)
        if who.is_some() && (r.each.len() < 2 || team.is_empty()) {
            out.push(Block::Head { bot: true, at: e.at.clone(), who });
        }
        out.extend(answers(i, e, r, max, how));
        out.extend(e.out.iter().cloned().map(Block::Out));
        if e.stopped || e.problem {
            if e.problem {
                out.extend(e.text.as_ref().map(|t| says(t, max, Tone::Problem, vec![])));
            } else {
                out.push(Block::Aside("Stopped.".into()));
            }
            out.extend(how.over(i, e));
        }
        return out;
    }
    out.push(Block::Head { bot: true, at: e.at.clone(), who });
    match &e.text {
        None => out.push(Block::Thought { lines: thoughts(&e.steps, &e.thought, e.open, max - 2.0 * PAD_X - 26.0), i, open: e.open }),
        Some(t) if e.problem => {
            if e.twice {
                out.push(Block::Aside("Tried twice".into()));
            }
            out.push(says(t, max, Tone::Problem, vec![]));
            out.extend(how.over(i, e));
        }
        Some(t) => {
            // how it got there, above the answer
            if !e.steps.is_empty() && !e.stopped {
                let secs = e.took.unwrap_or(0) as f32 / 1000.0;
                let mut lines = vec![if secs >= 10.0 { format!("Answered in {secs:.0} s") } else { format!("Answered in {secs:.1} s") }];
                if e.open {
                    let mut done = e.steps.clone();
                    done.push(String::new()); // so that every step shows as finished
                    lines.extend(thoughts(&done, &e.thought, true, max).into_iter().filter(|l| l.trim() != "\u{2022}"));
                }
                out.push(Block::Note { lines, i, open: e.open });
            }
            if !t.is_empty() {
                let (t, links) = crate::links::find(&plain(t));
                out.push(says(&t, max, Tone::Plain, links));
            }
            if let Some(by) = &e.by {
                out.push(Block::Aside(by.clone()));
            }
            out.extend(e.out.iter().cloned().map(Block::Out));
            for m in &e.made {
                out.extend(m.picture.clone().map(Block::Made));
                if i != usize::MAX {
                    let id = m.id;
                    let mut b = vec![("Open".to_string(), Zone::Made(id, 0)), ("Show in Folder".into(), Zone::Made(id, 1)), ("Copy".into(), Zone::Made(id, 2))];
                    if m.again.is_some() {
                        b.push(("Another One".into(), Zone::Made(id, 3)));
                    }
                    out.push(Block::Row { buttons: b });
                }
            }
            if e.stopped {
                out.push(says("Stopped.", max, Tone::Dim, vec![]));
                out.extend(how.over(i, e));
            } else if i != usize::MAX && !t.is_empty() && (i != how.last || how.done) {
                out.push(Block::Row { buttons: how.reply(i, WHOLE) });
            }
        }
    }
    out
}

/// Several AIs' answers, in boxes one under another; or the one they agree on, with theirs opened out under it. In a group
/// each goes by the Companion that has that AI, and the main one leads: its answer is first, then the one that's picked,
/// and the rest are folded away.
fn answers(i: usize, e: &Entry, r: &crate::model::Round, max: f32, how: &With) -> Vec<Block> {
    let mut out = vec![];
    let words = |t: &str| {
        let (t, links) = crate::links::find(&plain(t));
        let lines = wrap(&t, FONT, max - 2.0 * PAD_X - 3.0);
        (glue(&t, &lines), lines, links)
    };
    let of = |ai: &str| how.team.iter().find(|m| m.0.ai == ai && m.0.main).or(how.team.iter().find(|m| m.0.ai == ai));
    let called = |s: &crate::model::Said| of(&s.ai).map_or(s.name.clone(), |m| m.0.name.clone());
    let leader = how.team.iter().find(|m| m.0.main).map(|m| &m.0).filter(|_| r.each.len() > 1);
    let rest = || crate::team::and(r.each.iter().filter(|s| of(&s.ai).is_none_or(|m| !m.0.main)).map(called).collect());
    if r.cmp {
        let asked = r.comparing || r.agreed.is_some() || r.shown.is_some();
        let n = r.each.iter().filter(|s| s.text.is_some()).count();
        let mut lines = vec![match leader {
            Some(m) if asked => format!("{} asked {} \u{2713}", m.name, rest()),
            Some(m) => format!("{} is asking {}: {n} of {} are in", m.name, rest(), r.each.len()),
            None if asked => "Each gave an answer \u{2713}".to_string(),
            None => format!("{n} of {} have answered", r.each.len()),
        }];
        if r.agreed.is_some() {
            lines.push(leader.map_or("Compared notes \u{2713}".into(), |m| format!("{} compared the answers \u{2713}", m.name)));
        } else if r.comparing {
            lines.push(leader.map_or("Comparing notes\u{2026}".into(), |m| format!("{} is comparing the answers\u{2026}", m.name)));
        } else if r.shown.is_some() {
            lines.push("They couldn't compare notes this time".into());
        }
        let lines = lines.iter().flat_map(|l| wrap(l, NOTE, max - 2.0 * PAD_X)).collect();
        out.push(Block::Steps { lines });
    }
    if let Some((a, d, ms)) = &r.agreed {
        let (glue, lines, links) = words(a);
        let (more_glue, more, _) = if d.is_empty() { Default::default() } else { words(&format!("Where They Differ: {d}")) };
        let mut buttons = if i == usize::MAX { vec![] } else { how.reply(i, 0) };
        buttons.push((if e.each { "Hide Their Answers".into() } else { format!("See All {} Answers", r.each.len()) }, Zone::Each(i)));
        let name = leader.map_or("Agreed Answer".into(), |m| format!("{}\u{2019}s Agreed Answer", m.name));
        out.push(Block::Answer(Box::new(Answer { ais: r.each.iter().map(|s| s.ai.clone()).collect(), name, who: leader.map(|m| (m.name.clone(), Some(m.eyes()), false)), ai: String::new(), leads: false, agreed: true, ms: Some(*ms), lines, glue, more, more_glue, links, bad: false, buttons })));
    }
    if r.agreed.is_none() && (!r.cmp || r.shown.is_some()) || r.agreed.is_some() && e.each {
        // (the one that leads, then the one that's picked, then the others)
        let place = |s: &crate::model::Said| of(&s.ai).map_or(2, |m| if m.0.main { 0 } else if m.1 { 1 } else { 2 });
        let mut l: Vec<_> = r.each.iter().enumerate().collect();
        if leader.is_some() {
            l.sort_by_key(|(_, s)| place(s));
        }
        // folding one of them away saves nothing
        let folds = leader.is_some() && r.agreed.is_none() && l.iter().filter(|(_, s)| place(s) == 2).count() > 1;
        let mut folded = false;
        for (n, s) in l {
            let k = n as u8 + 1;
            if folds && place(s) == 2 {
                if !std::mem::replace(&mut folded, true) {
                    let them = r.each.iter().filter(|s| place(s) == 2);
                    let names = crate::team::and(them.clone().map(called).collect());
                    let said = if them.clone().all(|s| s.text.is_some()) { format!("{names} Answered Too") } else { format!("{names} Are Answering Too") };
                    out.push(Block::Fold { i, said, open: e.each });
                }
                if !e.each {
                    continue;
                }
            }
            let (glue, lines, links) = words(s.text.as_deref().unwrap_or("Thinking\u{2026}"));
            let m = of(&s.ai).filter(|_| leader.is_some());
            let mut buttons = if s.text.is_some() && !s.bad && i != usize::MAX { how.reply(i, k) } else { vec![] };
            // (in a group, that's picking the one that has it)
            if !buttons.is_empty() && m.is_none() {
                buttons.push((format!("Carry On With {}", s.name), Zone::CarryOn(i, k)));
            }
            out.push(Block::Answer(Box::new(Answer { ais: vec![s.ai.clone()], name: m.map_or(s.name.clone(), |m| m.0.name.clone()), who: m.map(|m| how.who(&m.0)), ai: if m.is_some() { s.name.clone() } else { String::new() }, leads: m.is_some_and(|m| m.0.main), agreed: false, ms: s.text.as_ref().map(|_| s.ms), lines, glue, more: vec![], more_glue: vec![], links, bad: s.bad, buttons })));
        }
    }
    out
}

/// An AI's letter and colour, the same as on the bot and in the app: not anybody's logo.
pub fn mark(ai: &str) -> (&'static str, (u8, u8, u8)) {
    match ai {
        "claude" => ("C", (232, 130, 90)),
        "gemini" => ("G", (79, 141, 247)),
        "chatgpt" => ("O", (47, 163, 124)),
        "ollama" => ("L", (122, 79, 196)),
        _ => ("X", (122, 125, 140)),
    }
}
pub fn badge(pm: &mut Pixmap, ai: &str, x: f32, y: f32, s: f32) {
    let (l, (r, g, b)) = mark(ai);
    if let Some(p) = rounded(x, y, s, s, s / 3.0) {
        pm.fill_path(&p, &paint(r, g, b, 255), FillRule::Winding, Transform::identity(), None);
    }
    let f = s * 0.58;
    words(&mut pm.as_mut(), l, true, f, x + (s - measure(l, true, f)) / 2.0, y + s * 0.71, &paint(255, 255, 255, 255));
}
/// Buttons from left to right, on more lines if they don't fit: where each goes, and how tall it all is.
fn in_rows(buttons: &[(String, Zone)], room: f32) -> (Vec<R>, f32) {
    let (mut x, mut y, mut out) = (0.0, 0.0, vec![]);
    for (t, z) in buttons {
        let w = measure(t, false, NOTE) + 20.0 + match z { Zone::Hush => 26.0, Zone::Another(_) => 13.0, _ => 0.0 };
        if x > 0.0 && x + w > room {
            (x, y) = (0.0, y + 30.0);
        }
        out.push(R { x, y, w, h: 25.0 });
        x += w + 6.0;
    }
    (out, if buttons.is_empty() { 0.0 } else { y + 32.0 })
}

fn button(pm: &mut Pixmap, b: R, t: &str, z: Zone, k: f32, beat: u64) {
    let id = Transform::identity();
    let white = paint(244, 245, 250, 255);
    if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
        pm.fill_path(&p, &if z == Zone::Hush { paint(84, 58, 217, 255) } else { paint(43, 45, 57, 255) }, FillRule::Winding, id, None);
    }
    let mut x = b.x + 10.0 * k;
    if z == Zone::Hush {
        // the sound, going up and down
        for (n, h) in [4.0, 8.0, 12.0, 6.0, 9.0].into_iter().enumerate() {
            let h = if (n as u64 + beat) % 2 == 0 { h } else { 13.0 - h } * k;
            if let Some(p) = rounded(x + n as f32 * 4.0 * k, b.y + (b.h - h) / 2.0, 2.0 * k, h, k) {
                pm.fill_path(&p, &white, FillRule::Winding, id, None);
            }
        }
        x += 26.0 * k;
    }
    words(&mut pm.as_mut(), t, false, NOTE * k, x, b.y + 17.0 * k, &white);
    if let Zone::Another(_) = z {
        drop_mark(pm, b.x + b.w - 14.0 * k, b.y + 10.5 * k, k * 0.85);
    }
}

/// A line of words as it's drawn, for marking them with the mouse.
struct Line {
    /// which it is of them all
    n: usize,
    x: f32,
    y: f32,
    h: f32,
    size: f32,
    text: String,
    /// this many letters at its start are bold, with a wider space after them
    bold: usize,
}
impl Line {
    /// How far along the first `n` letters go.
    fn upto(&self, n: usize) -> f32 {
        let part = |from: usize, to: usize| self.text.chars().take(to).skip(from).collect::<String>();
        if self.bold == 0 {
            return measure(&part(0, n), false, self.size);
        }
        measure(&part(0, n.min(self.bold)), true, self.size) + if n > self.bold { self.size / FONT / 0.95 * 5.0 + measure(&part(self.bold + 1, n), false, self.size) } else { 0.0 }
    }
    /// How many letters are before this point.
    fn letters(&self, x: f32) -> usize {
        let all = self.text.chars().count();
        (0..=all).min_by(|a, b| (self.x + self.upto(*a) - x).abs().total_cmp(&(self.x + self.upto(*b) - x).abs())).unwrap_or(0)
    }
    /// How far above or below it this is.
    fn off(&self, y: f32) -> f32 {
        if y < self.y { self.y - y } else { (y - self.y - self.h).max(0.0) }
    }
}
/// What's gathered as the messages are drawn: links, buttons and lines of words, and what's marked of those.
#[derive(Default)]
struct Pen {
    links: Vec<(R, String)>,
    press: Vec<(R, Zone)>,
    lines: Vec<Line>,
    n: usize,
    marked: Option<(Spot, Spot)>,
    beat: u64,
}
impl Pen {
    /// The next line of words, whose top is at `y`: it's marked if it should be, and the words go over that.
    fn line(&mut self, pm: &mut Pixmap, text: &str, (x, y): (f32, f32), h: f32, size: f32, bold: usize) {
        let l = Line { n: self.n, x, y, h, size, text: text.into(), bold };
        self.n += 1;
        if let Some((a, b)) = self.marked.filter(|(a, b)| a.0 <= l.n && l.n <= b.0) {
            let from = if a.0 == l.n { l.upto(a.1) } else { 0.0 };
            let to = if b.0 == l.n { l.upto(b.1) } else { l.upto(usize::MAX).max(size * 0.3) };
            if let Some(r) = tiny_skia::Rect::from_xywh(x + from, y, (to - from).max(0.0), h) {
                pm.fill_path(&tiny_skia::PathBuilder::from_rect(r), &paint(96, 72, 232, 255), FillRule::Winding, Transform::identity(), None);
            }
        }
        self.lines.push(l);
    }
}

const NOTE: f32 = 12.5;
const NOTE_LINE: f32 = 18.0;

/// Which of a group it is: its own eyes on black.
fn portrait(pm: &mut Pixmap, x: f32, y: f32, s: f32, k: f32, eyes: &crate::spring::Eyes) {
    let id = Transform::identity();
    if let Some(p) = rounded(x, y, s, s, s * 0.28) {
        pm.fill_path(&p, &paint(0, 0, 0, 255), FillRule::Winding, id, None);
        pm.stroke_path(&p, &paint(70, 73, 88, 255), &Stroke { width: k, ..Default::default() }, id, None);
    }
    crate::logo::eyes(pm, x, y, s, eyes.col, eyes.upright);
}

impl Block {
    fn height(&self) -> f32 {
        let n = |l: &Vec<String>, h: f32| l.len().max(1) as f32 * h;
        match self {
            Block::Head { .. } => 36.0,
            Block::Says { lines, .. } => n(lines, LINE),
            Block::Thought { lines, .. } => n(lines, LINE) + 2.0 * PAD_Y + 16.0,
            Block::Note { lines, .. } => n(lines, NOTE_LINE) + 3.0,
            Block::Steps { lines } => n(lines, NOTE_LINE) + 24.0,
            Block::Answer(a) => 8.0 + 38.0 + n(&a.lines, LINE) + if a.more.is_empty() { 0.0 } else { n(&a.more, LINE) + 8.0 } + in_rows(&a.buttons, self.room()).1 + 10.0,
            Block::Aside(_) => NOTE_LINE + 3.0,
            Block::Allow { lines, part, .. } => 8.0 + 38.0 + LINE + n(lines, NOTE_LINE) + 12.0 + in_rows(&Self::choice(*part), self.room()).1 + 12.0,
            Block::Fold { .. } | Block::Out(_) => 8.0 + 38.0,
            Block::Pics(l) => 7.0 + Self::shots(l.len()).last().map_or(0.0, |r| r.y + r.h) + 2.0,
            Block::Made(p) => 7.0 + Self::made_size(p).1 + 2.0,
            Block::Choose { lines, choices, .. } => 8.0 + 38.0 + n(lines, NOTE_LINE) + 12.0 + in_rows(&Self::choose(choices), self.room()).1 + 12.0,
            Block::MaySend { lines, .. } => 8.0 + 32.0 + n(lines, LINE) + 74.0 + in_rows(&Self::send(), self.room()).1 + 12.0,
            Block::Row { buttons } => 7.0 + in_rows(buttons, ROOM.with(|r| r.get())).1,
        }
    }
    /// The words in it that can be marked and copied, line by line, with what goes between each and the next.
    fn said(&self) -> Vec<(String, &'static str)> {
        let of = |l: &[String], g: &[&'static str]| -> Vec<_> { l.iter().enumerate().map(|(i, t)| (t.clone(), if i + 1 < l.len() { g.get(i).copied().unwrap_or(" ") } else { "\n" })).collect() };
        match self {
            Block::Says { lines, glue, tone, .. } if *tone != Tone::Dim => of(lines, glue),
            Block::Answer(a) => [of(&a.lines, &a.glue), of(&a.more, &a.more_glue)].concat(),
            _ => vec![],
        }
    }
    /// Where pictures go under a question: one is bigger, and more are side by side.
    fn shots(n: usize) -> Vec<R> {
        let (w, h) = if n > 1 { (136.0, 102.0) } else { (190.0, 136.0) };
        let row = ((ROOM.with(|r| r.get()) + 8.0) / (w + 8.0)).max(1.0) as usize;
        (0..n).map(|i| R { x: (i % row) as f32 * (w + 8.0), y: (i / row) as f32 * (h + 8.0), w, h }).collect()
    }
    fn made_size(p: &Pic) -> (f32, f32) {
        let room = ROOM.with(|r| r.get());
        let (w, h) = (p.size.0.max(1) as f32, p.size.1.max(1) as f32);
        let k = (room / w).min(260.0 / h);
        (w * k, h * k)
    }
    fn choose(choices: &[String]) -> Vec<(String, Zone)> {
        choices.iter().enumerate().map(|(i, t)| (t.clone(), Zone::Pick(i as u8))).collect()
    }
    fn send() -> Vec<(String, Zone)> {
        vec![("Send".into(), Zone::Allow(true)), ("Don\u{2019}t Send".into(), Zone::Allow(false))]
    }
    fn choice(part: bool) -> Vec<(String, Zone)> {
        let mut l = vec![("Allow".into(), Zone::Allow(true)), ("Deny".into(), Zone::Allow(false))];
        if part {
            l.remove(0);
        }
        l
    }
    /// The width inside an answer's box.
    fn room(&self) -> f32 {
        ROOM.with(|r| r.get()) - 2.0 * PAD_X - 3.0
    }
    /// Draw it at `y` in the list's own picture; says where a click on it would open or close steps.
    fn draw(&self, pm: &mut Pixmap, called: &str, y: f32, k: f32, pen: &mut Pen) -> Option<(R, usize)> {
        let id = Transform::identity();
        let x = IN * k;
        let ink = paint(228, 230, 238, 255);
        let dim = paint(150, 154, 168, 255);
        match self {
            Block::Head { bot, at, who } => {
                let y = y + 14.0 * k; // the gap from the message before
                let (px, s) = (14.0 * k, PIC * k);
                if let Some((_, Some(eyes), _)) = who {
                    portrait(pm, px, y, s, k, eyes);
                } else if *bot {
                    crate::logo::face(pm, px, y, s);
                } else {
                    if let Some(p) = rounded(px, y, s, s, s / 2.0) {
                        pm.fill_path(&p, &paint(62, 66, 80, 255), FillRule::Winding, id, None);
                    }
                    let white = paint(255, 255, 255, 255);
                    // a head and shoulders
                    if let Some(p) = tiny_skia::PathBuilder::from_circle(px + s / 2.0, y + s * 0.38, s * 0.17) {
                        pm.fill_path(&p, &white, FillRule::Winding, id, None);
                    }
                    let mut b = tiny_skia::PathBuilder::new();
                    b.move_to(px + s * 0.22, y + s * 0.8);
                    b.cubic_to(px + s * 0.22, y + s * 0.54, px + s * 0.78, y + s * 0.54, px + s * 0.78, y + s * 0.8);
                    b.close();
                    if let Some(p) = b.finish() {
                        pm.fill_path(&p, &white, FillRule::Winding, id, None);
                    }
                }
                let f = FONT * k;
                let name = shorten(if let Some((n, ..)) = who { n.as_str() } else if *bot { called } else { "You" }, f, pm.width() as f32 - x - 110.0 * k);
                let name = name.as_str();
                let base = y + 13.0 * k;
                words(&mut pm.as_mut(), name, true, f, x, base, &if *bot { paint(185, 163, 255, 255) } else { paint(255, 255, 255, 255) });
                let mut at_x = x + measure(name, true, f) + 8.0 * k;
                if who.as_ref().is_some_and(|w| w.2) {
                    crate::gfx::star(&mut pm.as_mut(), at_x + 4.0 * k, base - 4.5 * k, 5.5 * k, &paint(185, 163, 255, 255));
                    at_x += 17.0 * k;
                }
                if *bot {
                    if let Some(p) = rounded(at_x, base - 11.0 * k, 21.0 * k, 14.0 * k, 4.0 * k) {
                        pm.fill_path(&p, &paint(75, 47, 214, 255), FillRule::Winding, id, None);
                    }
                    words(&mut pm.as_mut(), "AI", true, 10.0 * k, at_x + 5.0 * k, base - 0.5 * k, &paint(255, 255, 255, 255));
                    at_x += 29.0 * k;
                }
                words(&mut pm.as_mut(), at, false, 12.0 * k, at_x, base, &dim);
                None
            }
            Block::Says { lines, tone, links, .. } => {
                let ink = match tone { Tone::Plain => ink, Tone::Problem => paint(240, 140, 124, 255), Tone::Dim => dim };
                for (i, l) in lines.iter().enumerate() {
                    let top = y + i as f32 * LINE * k;
                    if *tone != Tone::Dim {
                        pen.line(pm, l, (x, top), LINE * k, FONT * k, 0);
                    }
                    pen.links.extend(crate::links::line(pm, l, links, (x, top + 15.0 * k), k, &ink, LINE * k));
                }
                None
            }
            Block::Aside(t) => {
                words(&mut pm.as_mut(), t, false, NOTE * k, x, y + 13.0 * k, &dim);
                None
            }
            Block::Allow { ai, title, lines, part } => {
                let (y, w, h) = (y + 8.0 * k, ROOM.with(|r| r.get()) * k, (self.height() - 8.0) * k);
                if let Some(p) = rounded(x + 0.7 * k, y, w - 1.4 * k, h, 12.0 * k) {
                    pm.fill_path(&p, &paint(BOX.0, BOX.1, BOX.2, 255), FillRule::Winding, id, None);
                    pm.stroke_path(&p, &paint(232, 163, 61, 255), &Stroke { width: 1.4 * k, ..Default::default() }, id, None);
                }
                let left = x + PAD_X * k;
                badge(pm, crate::ui::asker(ai), left, y + 10.0 * k, 20.0 * k);
                words(&mut pm.as_mut(), "Allow This?", true, FONT * k, left + 28.0 * k, y + 25.0 * k, &paint(255, 255, 255, 255));
                let at = y + 38.0 * k;
                words(&mut pm.as_mut(), &shorten(title, FONT * k, w - 2.0 * PAD_X * k), true, FONT * k, left, at + 15.0 * k, &ink);
                for (i, l) in lines.iter().enumerate() {
                    words(&mut pm.as_mut(), l, false, NOTE * k, left, at + (LINE + i as f32 * NOTE_LINE + 13.0) * k, &dim);
                }
                let top = at + (LINE + lines.len().max(1) as f32 * NOTE_LINE + 12.0) * k;
                let buttons = Self::choice(*part);
                for (r, (t, z)) in in_rows(&buttons, self.room()).0.into_iter().zip(&buttons) {
                    let col = if *z == Zone::Allow(true) { (31, 122, 69) } else { (125, 45, 45) };
                    let b = R { x: left + r.x * k, y: top + r.y * k, w: r.w * k, h: r.h * k };
                    if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
                        pm.fill_path(&p, &paint(col.0, col.1, col.2, 255), FillRule::Winding, id, None);
                    }
                    let s = 13.0 * k;
                    words(&mut pm.as_mut(), t, true, s, b.x + (b.w - measure(t, true, s)) / 2.0, b.y + b.h / 2.0 + 4.6 * k, &paint(255, 255, 255, 255));
                    pen.press.push((b, *z));
                }
                None
            }
            Block::Pics(l) => {
                for (r, p) in Self::shots(l.len()).into_iter().zip(l) {
                    crate::pics::draw(pm, p, R { x: x + r.x * k, y: y + (7.0 + r.y) * k, w: r.w * k, h: r.h * k }, 12.0 * k, k);
                }
                None
            }
            Block::Out(name) => {
                let r = R { x, y: y + 8.0 * k, w: ROOM.with(|r| r.get()) * k, h: 38.0 * k };
                if let Some(p) = rounded(r.x, r.y, r.w, r.h, 12.0 * k) {
                    pm.fill_path(&p, &paint(BOX.0, BOX.1, BOX.2, 255), FillRule::Winding, id, None);
                }
                let (s, why) = (13.0 * k, "Can\u{2019}t See Pictures");
                let at = r.x + r.w - PAD_X * k - measure(why, false, s);
                words(&mut pm.as_mut(), &fit(&format!("{name} Was Left Out"), s, at - r.x - 24.0 * k), false, s, r.x + PAD_X * k, r.y + 24.0 * k, &dim);
                words(&mut pm.as_mut(), why, false, s, at, r.y + 24.0 * k, &ink);
                None
            }
            Block::Made(p) => {
                let (w, h) = Self::made_size(p);
                crate::pics::draw(pm, p, R { x, y: y + 7.0 * k, w: w * k, h: h * k }, 12.0 * k, k);
                None
            }
            Block::Choose { ai, head, lines, choices } => {
                let (y, w, h) = (y + 8.0 * k, ROOM.with(|r| r.get()) * k, (self.height() - 8.0) * k);
                if let Some(p) = rounded(x + 0.7 * k, y, w - 1.4 * k, h, 12.0 * k) {
                    pm.fill_path(&p, &paint(BOX.0, BOX.1, BOX.2, 255), FillRule::Winding, id, None);
                    // (purple asks; amber: you turned it off, or something's wrong)
                    let asks = head.contains("Wants to") || head.starts_with("Save");
                    let edge = if asks { paint(139, 115, 255, 255) } else { paint(232, 163, 61, 255) };
                    pm.stroke_path(&p, &edge, &Stroke { width: 1.4 * k, ..Default::default() }, id, None);
                }
                let left = x + PAD_X * k;
                badge(pm, crate::ui::asker(ai), left, y + 10.0 * k, 20.0 * k);
                let f = FONT * k * ((w - 2.0 * PAD_X * k - 28.0 * k) / measure(head, true, FONT * k)).min(1.0);
                words(&mut pm.as_mut(), head, true, f, left + 28.0 * k, y + 25.0 * k, &paint(255, 255, 255, 255));
                let at = y + 38.0 * k;
                for (i, l) in lines.iter().enumerate() {
                    words(&mut pm.as_mut(), l, false, NOTE * k, left, at + (i as f32 * NOTE_LINE + 13.0) * k, &ink);
                }
                let top = at + (lines.len().max(1) as f32 * NOTE_LINE + 12.0) * k;
                let buttons = Self::choose(choices);
                let n = buttons.len();
                for (i, (r, (t, z))) in in_rows(&buttons, self.room()).0.into_iter().zip(&buttons).enumerate() {
                    let col = if i == 0 { (31, 122, 69) } else if i + 1 == n { (125, 45, 45) } else { (52, 54, 66) };
                    let b = R { x: left + r.x * k, y: top + r.y * k, w: r.w * k, h: r.h * k };
                    if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
                        pm.fill_path(&p, &paint(col.0, col.1, col.2, 255), FillRule::Winding, id, None);
                    }
                    let s = 13.0 * k;
                    words(&mut pm.as_mut(), t, true, s, b.x + (b.w - measure(t, true, s)) / 2.0, b.y + b.h / 2.0 + 4.6 * k, &paint(255, 255, 255, 255));
                    pen.press.push((b, *z));
                }
                None
            }
            Block::MaySend { title, lines, pics } => {
                let (y, w, h) = (y + 8.0 * k, ROOM.with(|r| r.get()) * k, (self.height() - 8.0) * k);
                if let Some(p) = rounded(x + 0.7 * k, y, w - 1.4 * k, h, 12.0 * k) {
                    pm.fill_path(&p, &paint(38, 40, 51, 255), FillRule::Winding, id, None);
                    pm.stroke_path(&p, &paint(139, 115, 255, 255), &Stroke { width: 1.4 * k, ..Default::default() }, id, None);
                }
                let left = x + PAD_X * k;
                let white = paint(255, 255, 255, 255);
                // (naming several it's long, so it's made to fit)
                let title = format!("{title}?");
                let f = 15.0 * k * ((w - 2.0 * PAD_X * k) / measure(&title, true, 15.0 * k)).min(1.0);
                words(&mut pm.as_mut(), &title, true, f, left, y + 24.0 * k, &white);
                for (i, l) in lines.iter().enumerate() {
                    words(&mut pm.as_mut(), l, false, NOTE * k * 1.05, left, y + (32.0 + i as f32 * LINE + 14.0) * k, &ink);
                }
                let at = y + (32.0 + lines.len().max(1) as f32 * LINE + 8.0) * k;
                let (n, mut px) = (pics.len().max(1), left);
                let tw = if n > 1 { 52.0 * k } else { 74.0 * k };
                for p in pics {
                    crate::pics::draw(pm, p, R { x: px, y: at, w: tw, h: 56.0 * k }, 10.0 * k, k);
                    px += tw + 7.0 * k;
                }
                let (px, room) = (px + 4.0 * k, x + w - px - PAD_X * k);
                let size = if let [p] = &pics[..] { format!("{} \u{d7} {}", p.size.0, p.size.1) } else { format!("{} pictures", pics.len()) };
                let mut ly = at + 16.0 * k;
                for l in std::iter::once(size).filter(|_| !pics.is_empty()).chain(wrap("Location and camera details removed", 12.0, room / k)).take(4) {
                    words(&mut pm.as_mut(), &l, false, 12.0 * k, px, ly, &dim);
                    ly += 15.5 * k;
                }
                let top = at + 66.0 * k;
                let buttons = Self::send();
                for (r, (t, z)) in in_rows(&buttons, self.room()).0.into_iter().zip(&buttons) {
                    let yes = *z == Zone::Allow(true);
                    let b = R { x: left + r.x * k, y: top + r.y * k, w: r.w * k, h: r.h * k };
                    if let Some(p) = rounded(b.x, b.y, b.w, b.h, b.h / 2.0) {
                        pm.fill_path(&p, &if yes { paint(84, 58, 217, 255) } else { paint(52, 54, 66, 255) }, FillRule::Winding, id, None);
                    }
                    let s = 12.5 * k;
                    words(&mut pm.as_mut(), t, yes, s, b.x + (b.w - measure(t, yes, s)) / 2.0, b.y + b.h / 2.0 + 4.4 * k, &white);
                    pen.press.push((b, *z));
                }
                None
            }
            Block::Row { buttons } => {
                for (r, (t, z)) in in_rows(buttons, ROOM.with(|r| r.get())).0.into_iter().zip(buttons) {
                    let b = R { x: x + r.x * k, y: y + (7.0 + r.y) * k, w: r.w * k, h: r.h * k };
                    button(pm, b, t, *z, k, pen.beat);
                    pen.press.push((b, *z));
                }
                None
            }
            Block::Fold { i, said, open } => {
                let r = R { x, y: y + 8.0 * k, w: ROOM.with(|r| r.get()) * k, h: 38.0 * k };
                if let Some(p) = rounded(r.x, r.y, r.w, r.h, 12.0 * k) {
                    pm.fill_path(&p, &paint(BOX.0, BOX.1, BOX.2, 255), FillRule::Winding, id, None);
                }
                let show = if *open { "Hide" } else { "Show" };
                let s = 13.0 * k;
                let at = r.x + r.w - 30.0 * k - measure(show, false, s);
                words(&mut pm.as_mut(), &fit(said, s, at - r.x - 24.0 * k), false, s, r.x + PAD_X * k, r.y + 24.0 * k, &dim);
                words(&mut pm.as_mut(), show, false, s, at, r.y + 24.0 * k, &ink);
                drop_mark(pm, r.x + r.w - 18.0 * k, r.y + 17.0 * k, k * 0.85);
                pen.press.push((r, Zone::Each(*i)));
                None
            }
            Block::Note { lines, i, open } => {
                for (i, l) in lines.iter().enumerate() {
                    words(&mut pm.as_mut(), l, false, NOTE * k, x, y + (i as f32 * NOTE_LINE + 13.0) * k, &dim);
                }
                let first = measure(&lines[0], false, NOTE);
                arrow(pm, x + (first + 11.0) * k, y + 9.0 * k, k * 0.8, *open);
                let widest = lines.iter().map(|l| measure(l, false, NOTE)).fold(first + 22.0, f32::max);
                Some((R { x, y, w: widest * k, h: (lines.len() as f32 * NOTE_LINE + 2.0) * k }, *i))
            }
            Block::Steps { lines } => {
                let (y, w) = (y + 8.0 * k, ROOM.with(|r| r.get()) * k);
                if let Some(p) = rounded(x, y, w, (lines.len() as f32 * NOTE_LINE + 14.0) * k, 12.0 * k) {
                    pm.fill_path(&p, &paint(BOX.0, BOX.1, BOX.2, 255), FillRule::Winding, id, None);
                }
                for (i, l) in lines.iter().enumerate() {
                    words(&mut pm.as_mut(), l, false, NOTE * k, x + PAD_X * k, y + (i as f32 * NOTE_LINE + 20.0) * k, &dim);
                }
                None
            }
            Block::Answer(a) => {
                let Answer { ais, name, who, ai, leads, agreed, ms, lines, more, links, bad, buttons, .. } = &**a;
                let (y, w, h) = (y + 8.0 * k, ROOM.with(|r| r.get()) * k, (self.height() - 8.0) * k);
                if let Some(p) = rounded(x, y, w, h, 12.0 * k) {
                    // its own colour down the left edge; the agreed one has a line all round
                    if *agreed {
                        pm.fill_path(&p, &paint(BOX.0, BOX.1, BOX.2, 255), FillRule::Winding, id, None);
                        pm.stroke_path(&p, &paint(123, 108, 240, 255), &Stroke { width: 1.4 * k, ..Default::default() }, id, None);
                    } else {
                        let (_, (r, g, b)) = mark(&ais[0]);
                        pm.fill_path(&p, &paint(r, g, b, 255), FillRule::Winding, id, None);
                        if let Some(p) = rounded(x + 3.0 * k, y, w - 3.0 * k, h, 11.0 * k) {
                            pm.fill_path(&p, &paint(BOX.0, BOX.1, BOX.2, 255), FillRule::Winding, id, None);
                        }
                    }
                }
                let (left, right) = (x + (3.0 + PAD_X) * k, x + w - PAD_X * k);
                let mut hx = left;
                match who {
                    Some((_, Some(eyes), _)) if *agreed => {
                        portrait(pm, hx, y + 8.0 * k, 24.0 * k, k, eyes);
                        hx += 29.0 * k;
                    }
                    _ => for a in ais {
                        badge(pm, a, hx, y + 10.0 * k, 20.0 * k);
                        hx += 25.0 * k;
                    },
                }
                let (white, f) = (paint(255, 255, 255, 255), 14.0 * k);
                hx += 3.0 * k;
                let room = right - hx - 46.0 * k - if *leads { 72.0 * k } else { 0.0 };
                let name = shorten(name, f, room);
                words(&mut pm.as_mut(), &name, true, f, hx, y + 25.0 * k, &white);
                hx += measure(&name, true, f) + 7.0 * k;
                if who.as_ref().is_some_and(|w| w.2) {
                    crate::gfx::star(&mut pm.as_mut(), hx + 4.0 * k, y + 20.0 * k, 5.5 * k, &white);
                    hx += 16.0 * k;
                }
                let end = right - 46.0 * k - if *leads { 66.0 * k } else { 0.0 };
                if !ai.is_empty() && hx + 20.0 * k < end {
                    let t = fit(ai, f, end - hx);
                    words(&mut pm.as_mut(), &t, false, f, hx, y + 25.0 * k, &dim);
                    hx += measure(&t, false, f) + 8.0 * k;
                }
                if *leads {
                    let (t, s) = ("Leading", 11.0 * k);
                    let w = measure(t, true, s) + 16.0 * k;
                    if let Some(p) = rounded(hx, y + 10.0 * k, w, 20.0 * k, 10.0 * k) {
                        pm.fill_path(&p, &paint(84, 58, 217, 255), FillRule::Winding, id, None);
                    }
                    words(&mut pm.as_mut(), t, true, s, hx + 8.0 * k, y + 24.0 * k, &white);
                }
                if let Some(ms) = ms {
                    let t = format!("{:.1} s", *ms as f32 / 1000.0);
                    words(&mut pm.as_mut(), &t, false, 12.0 * k, right - measure(&t, false, 12.0 * k), y + 25.0 * k, &dim);
                }
                let said = if *bad { paint(240, 140, 124, 255) } else if ms.is_none() { dim.clone() } else { ink };
                let mut ly = y + 38.0 * k;
                for l in lines {
                    pen.line(pm, l, (left, ly), LINE * k, FONT * k, 0);
                    pen.links.extend(crate::links::line(pm, l, links, (left, ly + 15.0 * k), k, &said, LINE * k));
                    ly += LINE * k;
                }
                if !more.is_empty() {
                    ly += 8.0 * k;
                    for (i, l) in more.iter().enumerate() {
                        // (the first line starts with what it is, in bold)
                        let lead = "Where They Differ:";
                        let first = l.strip_prefix(lead).filter(|_| i == 0);
                        pen.line(pm, l, (left, ly), LINE * k, FONT * k * 0.95, first.map_or(0, |_| lead.len()));
                        match first {
                            Some(rest) => {
                                words(&mut pm.as_mut(), lead, true, FONT * k * 0.95, left, ly + 15.0 * k, &said);
                                words(&mut pm.as_mut(), rest.trim_start(), false, FONT * k * 0.95, left + measure(lead, true, FONT * k * 0.95) + 5.0 * k, ly + 15.0 * k, &said);
                            }
                            None => words(&mut pm.as_mut(), l, false, FONT * k * 0.95, left, ly + 15.0 * k, &said),
                        }
                        ly += LINE * k;
                    }
                }
                ly += 6.0 * k;
                for (r, (t, z)) in in_rows(buttons, self.room()).0.into_iter().zip(buttons) {
                    let b = R { x: left + r.x * k, y: ly + r.y * k, w: r.w * k, h: r.h * k };
                    button(pm, b, t, *z, k, pen.beat);
                    pen.press.push((b, *z));
                }
                None
            }
            Block::Thought { lines, i, open } => {
                // a thought bubble, with two little ones drifting up to it from the bot's picture
                let widest = lines.iter().map(|l| measure(l, false, FONT)).fold(0.0, f32::max);
                let r = R { x: x + 8.0 * k, y: y + 3.0 * k, w: (widest + 2.0 * PAD_X + 26.0) * k, h: (lines.len().max(1) as f32 * LINE + 2.0 * PAD_Y) * k };
                let (body, edge) = (paint(38, 40, 50, 255), paint(96, 100, 116, 255));
                let line = Stroke { width: k, ..Default::default() };
                for n in 0..2u64 {
                    let s = [4.0, 2.5][n as usize] + if pen.beat % 2 == n { 0.7 } else { 0.0 };
                    if let Some(c) = tiny_skia::PathBuilder::from_circle(r.x - (3.0 + n as f32 * 8.0) * k, r.y + (16.0 - n as f32 * 6.0) * k, s * k) {
                        pm.fill_path(&c, &body, FillRule::Winding, id, None);
                        pm.stroke_path(&c, &edge, &line, id, None);
                    }
                }
                if let Some(p) = rounded(r.x, r.y, r.w, r.h, 17.0 * k) {
                    pm.fill_path(&p, &body, FillRule::Winding, id, None);
                    pm.stroke_path(&p, &edge, &line, id, None);
                }
                for (i, l) in lines.iter().enumerate() {
                    words(&mut pm.as_mut(), l, false, FONT * k, r.x + PAD_X * k, r.y + (PAD_Y + i as f32 * LINE + 15.5) * k, &paint(200, 203, 216, 255));
                }
                arrow(pm, r.x + r.w - (PAD_X + 4.0) * k, r.y + (PAD_Y + LINE / 2.0) * k, k, *open);
                Some((r, *i))
            }
        }
    }
}

// ------------------------------------------------------------- the history and the side bar ---

const ROW: f32 = 62.0;
const DAY: f32 = 30.0;

impl Chat {
    /// How tall the list of every chat is, in ordinary pixels.
    fn list_tall(&self) -> f32 {
        let days = self.data.list.iter().enumerate().filter(|(i, r)| *i == 0 || self.data.list[i - 1].day != r.day).count();
        days as f32 * DAY + self.data.list.len() as f32 * ROW + 8.0
    }
    /// Every chat, a day at a time, from `y` down.
    fn list(&self, pm: &mut Pixmap, mut y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
        let (w, h) = (pm.width() as f32, pm.height() as f32);
        let (ink, dim) = (paint(240, 241, 246, 255), paint(150, 154, 168, 255));
        let mut day = "";
        for r in &self.data.list {
            if r.day != day {
                day = &r.day;
                words(&mut pm.as_mut(), day, true, 12.0 * k, 20.0 * k, y + 20.0 * k, &paint(185, 163, 255, 255));
                y += DAY * k;
            }
            if y + ROW * k > 0.0 && y < h {
                let when = measure(&r.when, false, 12.0 * k);
                words(&mut pm.as_mut(), &fit(&r.title, 14.5 * k, w - 52.0 * k - when), false, 14.5 * k, 20.0 * k, y + 26.0 * k, &ink);
                words(&mut pm.as_mut(), &r.when, false, 12.0 * k, w - 20.0 * k - when, y + 26.0 * k, &dim);
                words(&mut pm.as_mut(), &fit(&r.under, 12.5 * k, w - 40.0 * k), false, 12.5 * k, 20.0 * k, y + 46.0 * k, &dim);
                if let Some(p) = rounded(16.0 * k, y + (ROW - 1.0) * k, w - 32.0 * k, k, 0.5 * k) {
                    pm.fill_path(&p, &paint(36, 38, 47, 255), FillRule::Winding, Transform::identity(), None);
                }
                at.push((R { x: 0.0, y, w, h: ROW * k }, Zone::Open(r.id)));
            }
            y += ROW * k;
        }
    }

    /// The side bar on the left of the box `inner`, as far out as `sw` real pixels.
    fn beside(&self, pm: &mut Pixmap, inner: &Pixmap, sw: f32, k: f32, zones: &mut Vec<(R, Zone)>) {
        let id = Transform::identity();
        let (w, h) = (pm.width() as usize, pm.height() as usize);
        let m = SHADOW * k;
        let all = R { x: m, y: m, w: self.size.0 as f32 * k + sw, h: self.size.1 as f32 * k };
        let r = ROUND * k;
        // the same black, fine line and shadow round the two together
        backing(pm, &all, r, k);
        // the box, without its own line, corners and shadow on the side that joins
        let iw = inner.width() as usize;
        let right = (m + self.size.0 as f32 * k - 2.0 * k) as usize;
        for y in (m + 2.0 * k).round() as usize..((m + all.h - 2.0 * k) as usize).min(h) {
            // the top and bottom rows curve away at the corners
            let curved = (y as f32) < m + r || y as f32 > m + all.h - r;
            let from = (m + if curved { r } else { 2.0 * k }).round() as usize;
            let to = if curved { right.saturating_sub(r as usize) } else { right };
            let n = to.min(iw).saturating_sub(from);
            let at = from + sw as usize;
            if at + n <= w {
                pm.data_mut()[(y * w + at) * 4..(y * w + at + n) * 4].copy_from_slice(&inner.data()[(y * iw + from) * 4..(y * iw + from + n) * 4]);
            }
        }
        // the panel itself, sliding out from behind the box: laid out at its full width, cut off at what's showing
        let (pw, ph) = ((SIDE_W * k).round(), (all.h - 4.0 * k).max(1.0));
        let Some(mut p) = Pixmap::new(sw.max(1.0) as u32, ph as u32) else { return };
        // (once roped, what's on it goes with its edge: it's being dragged, not covered up)
        let off = if matches!(self.shove, Some((crate::acts::Shove::Lasso, t)) if t >= crate::acts::ROPED) { 0.0 } else { sw - pw };
        let (ink, dim) = (paint(240, 241, 246, 255), paint(150, 154, 168, 255));
        let mut found = vec![];
        let mut y = 8.0 * k;
        let grouped = !self.jobs.state.groups.is_empty();
        if grouped {
            crate::jobs::tabs(&mut p, &self.jobs, off, k, &mut found);
        } else {
            words(&mut p.as_mut(), "Chats", true, 15.0 * k, off + 16.0 * k, y + 20.0 * k, &ink);
        }
        y += 34.0 * k;
        // (what waits for you follows you to every page of it)
        y = crate::jobs::attention(&mut p, &self.jobs, off, pw, y + 4.0 * k, k, &mut found);
        if grouped && self.jobs.ui.tab {
            crate::jobs::side(&mut p, &self.jobs, off, pw, ph, y, k, &mut found);
        } else {
            let foot = ph - 52.0 * k;
            words(&mut p.as_mut(), "Active", true, 11.5 * k, off + 16.0 * k, y + 14.0 * k, &dim);
            y += 22.0 * k;
            for (n, a) in self.data.active.iter().enumerate() {
                if y + 46.0 * k > foot {
                    break;
                }
                let row = R { x: off + 6.0 * k, y, w: pw - 12.0 * k, h: 44.0 * k };
                // the chat that's on show is lit up: this one, or one Companion's of a group
                let its = self.team.get(n.wrapping_sub(1)).map(|m| &m.0.id);
                if if n == 0 { self.only.is_none() } else { its.is_some() && its == self.only.as_ref() } {
                    if let Some(path) = rounded(row.x, row.y, row.w, row.h, 10.0 * k) {
                        p.fill_path(&path, &paint(LIT.0, LIT.1, LIT.2, 255), FillRule::Winding, id, None);
                    }
                }
                if its.is_some() {
                    found.push((row, Zone::Whose(n - 1)));
                }
                if n == 0 {
                    crate::logo::face(&mut p, row.x + 8.0 * k, y + 10.0 * k, 24.0 * k);
                    found.push((row, Zone::ThisChat));
                } else {
                    let col = match a.icon {
                        "Cx" => paint(47, 125, 107, 255),
                        "AI" => paint(84, 58, 217, 255),
                        _ => paint(181, 88, 60, 255),
                    };
                    if let Some(path) = rounded(row.x + 8.0 * k, y + 10.0 * k, 24.0 * k, 24.0 * k, 7.0 * k) {
                        p.fill_path(&path, &col, FillRule::Winding, id, None);
                    }
                    let white = paint(255, 255, 255, 255);
                    words(&mut p.as_mut(), a.icon, true, 11.0 * k, row.x + 20.0 * k - measure(a.icon, true, 11.0 * k) / 2.0, y + 26.0 * k, &white);
                }
                let x = row.x + 41.0 * k;
                let room = row.w - 49.0 * k;
                words(&mut p.as_mut(), &fit(&a.title, 13.5 * k, room), false, 13.5 * k, x, y + 19.0 * k, &ink);
                let mut ux = x;
                if a.dot > 0 {
                    if let Some(path) = tiny_skia::PathBuilder::from_circle(x + 3.5 * k, y + 31.0 * k, 3.5 * k) {
                        p.fill_path(&path, &if a.dot == 1 { paint(240, 177, 74, 255) } else { paint(88, 201, 139, 255) }, FillRule::Winding, id, None);
                    }
                    ux += 12.0 * k;
                }
                words(&mut p.as_mut(), &fit(&a.under, 12.0 * k, room - (ux - x)), false, 12.0 * k, ux, y + 35.0 * k, &dim);
                y += 46.0 * k;
            }
            if !self.data.recent.is_empty() && y + 54.0 * k < foot {
                words(&mut p.as_mut(), "Recent", true, 11.5 * k, off + 16.0 * k, y + 20.0 * k, &dim);
                y += 28.0 * k;
                for r in &self.data.recent {
                    if y + 32.0 * k > foot {
                        break;
                    }
                    let when = measure(&r.when, false, 12.0 * k);
                    words(&mut p.as_mut(), &fit(&r.title, 13.5 * k, pw - 40.0 * k - when), false, 13.5 * k, off + 16.0 * k, y + 21.0 * k, &ink);
                    words(&mut p.as_mut(), &r.when, false, 12.0 * k, off + pw - 16.0 * k - when, y + 21.0 * k, &dim);
                    found.push((R { x: off + 6.0 * k, y, w: pw - 12.0 * k, h: 31.0 * k }, Zone::Open(r.id)));
                    y += 32.0 * k;
                }
            }
            let b = R { x: off + 10.0 * k, y: ph - 46.0 * k, w: pw - 20.0 * k, h: 38.0 * k };
            if let Some(path) = rounded(b.x, b.y, b.w, b.h, 12.0 * k) {
                p.fill_path(&path, &paint(38, 40, 50, 255), FillRule::Winding, id, None);
            }
            let t = "Chat History";
            words(&mut p.as_mut(), t, false, 13.5 * k, b.x + (b.w - measure(t, false, 13.5 * k)) / 2.0, b.y + 24.0 * k, &ink);
            found.push((b, Zone::History));
        }
        // what's on it makes room for a group that hauls it shut (its name stays)
        if self.held.fade > 0.0 {
            let (from, seen) = ((36.0 * k) as usize * p.width() as usize * 4, 1.0 - 0.88 * self.held.fade);
            p.data_mut()[from..].iter_mut().for_each(|v| *v = (*v as f32 * seen) as u8);
        }
        let top = (m + 2.0 * k) as i32;
        pm.draw_pixmap((m + 1.5 * k) as i32, top, p.as_ref(), &PixmapPaint::default(), id, None);
        if let Some(line) = tiny_skia::Rect::from_xywh(m + sw - k, m + k, k.max(1.0), all.h - 2.0 * k).map(tiny_skia::PathBuilder::from_rect) {
            pm.fill_path(&line, &paint(44, 46, 56, 255), FillRule::Winding, id, None);
        }
        // in front of the Header zone, which takes whatever's left
        for (r, z) in found.into_iter().rev() {
            zones.insert(0, (R { x: r.x + m, y: r.y + top as f32, ..r }, z));
        }
        zones.push((R { w: sw, ..all }, Zone::Header));
    }
}

/// The black box `all` with its round corners, fine line and soft shadow, on an empty picture.
fn backing(pm: &mut Pixmap, all: &R, r: f32, k: f32) {
    let w = pm.width() as usize;
    // (deep inside, clear of the corners or of the sides, it's plain black)
    let (near, clear) = (r.max(3.0 * k) + 1.0, 3.0 * k + 1.0);
    let inside = |v: f32, from: f32, len: f32, by: f32| v > from + by && v < from + len - by;
    for (j, row) in pm.data_mut().chunks_exact_mut(w * 4).enumerate() {
        let y = j as f32 + 0.5;
        let by = if inside(y, all.y, all.h, near) { clear } else if inside(y, all.y, all.h, clear) { near } else { f32::MAX };
        for (i, px) in row.chunks_exact_mut(4).enumerate() {
            let x = i as f32 + 0.5;
            if inside(x, all.x, all.w, by) {
                px.copy_from_slice(&[0, 0, 0, 255]);
                continue;
            }
            let d = all.dist(r, x, y);
            let on = cover(d);
            let line = if d > -3.0 * k { (0.5 + d + k).clamp(0.0, 1.0) * on } else { 0.0 };
            let a = if d > 0.0 { on + shade(|x, y| all.dist(r, x, y), x, y, k) * (1.0 - on) } else { on };
            px.copy_from_slice(&[(104.0 * line) as u8, (108.0 * line) as u8, (117.0 * line) as u8, (a * 255.0).round() as u8]);
        }
    }
}

/// Ordinary text cut short with an ellipsis if it's wider than `room`.
pub(crate) fn fit(s: &str, size: f32, room: f32) -> String {
    if measure(s, false, size) <= room {
        return s.to_string();
    }
    let mut t: String = s.chars().take(120).collect();
    while !t.is_empty() && measure(&t, false, size) + measure("\u{2026}", false, size) > room {
        t.pop();
    }
    format!("{}\u{2026}", t.trim_end())
}
