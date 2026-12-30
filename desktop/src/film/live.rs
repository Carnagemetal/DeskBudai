//! Which film plays in the chat box, and when: after a reply, while it thinks, when a chat is cleared or opened, and for
//! announcements, one after another. Nothing of Windows is in here; win.rs says how things are and passes the clicks on.

use super::play::Run;
use super::stage::Card;
use super::*;
use crate::acts::{self, Picker, Settings};
use crate::chat::{Chat, View};
use crate::engine::Engine;
use crate::json::Json;
use crate::net;
use tiny_skia::Pixmap;

/// An announcement from the app: a timer, a reminder, a job that's done and so on. (Its words are for whoever is there: they're
/// never written to the log.)
#[derive(Clone, PartialEq, Debug)]
pub struct News {
    pub id: u32,
    pub when: When,
    pub said: Said,
    /// No Internet: how that's to look
    pub net: Option<crate::model::Internet>,
}
impl News {
    /// The internet has gone, or it's back.
    fn net(i: crate::model::Internet) -> News {
        News { id: u32::MAX, when: When::Nonet, said: (nonet::D1.sample)(), net: Some(i) }
    }
    pub fn read(v: &Json) -> Option<News> {
        let s = |k: &str, most: usize| v.str(k).unwrap_or("").chars().take(most).collect::<String>();
        let btn = v.arr("btn").iter().filter_map(|b| b.as_str()).map(|b| b.chars().take(30).collect()).take(3).collect();
        let n = News { id: u32::try_from(v.int("id")?).ok()?, when: When::news(v.str("kind")?)?, said: Said { head: s("head", 60), text: s("text", 400), btn, alert: v.bool("alert") == Some(true) }, net: None };
        // (those two have a way of their own, with their own answers)
        (!matches!(n.when, When::Allow) && !(n.said.head.is_empty() && n.said.text.is_empty())).then_some(n)
    }
    /// The same as a plain card, like Intercom's.
    pub fn card(&self) -> crate::model::Mail {
        let (text, sub) = self.said.text.split_once('\n').unwrap_or((&self.said.text, ""));
        crate::model::Mail {
            n: self.id,
            kind: if self.said.alert { "alert" } else { "news" }.into(),
            head: self.said.head.to_uppercase(),
            text: text.into(),
            sub: sub.replace('\n', " "),
            btn: self.said.btn.iter().map(|b| (String::new(), b.clone())).collect(),
            ..Default::default()
        }
    }
}
/// How long it stays without a press (s): long enough to read, and to get to a button.
pub fn stays(s: &Said) -> f64 {
    if s.btn.is_empty() { (s.text.chars().count() as f64 * 0.06).max(2.5) } else { 12.0 }
}

/// What a film is about, and so what its buttons do and when it may leave the place where it waits.
#[derive(Clone, PartialEq, Debug)]
pub enum About {
    /// clearing, opening, or after a reply: nothing to wait for
    Own,
    /// an answer: when that question was asked, and what it was
    Answer((u64, Option<String>)),
    News(News),
    /// Intercom's card with this number. True: it waits till it's answered
    Mail(u32, bool),
    /// Allow or Deny with this number: nothing but a press or somebody else's answer ends it
    Allow(u32),
    /// only shown, from the app: its buttons answer nothing
    Try,
}
/// The messages, cut out: the four of a film, and what else was on show over them.
#[derive(Clone, Default)]
pub struct Cut {
    pub cards: [Option<Card>; 4],
    pub rest: Option<Card>,
}
/// A film in the box.
pub struct Reel {
    pub run: Run,
    pub about: About,
    /// whose story it is, by the place on the shelf
    pub lead: usize,
    pub cut: Cut,
    /// which painting of the box those are from
    pub cut_at: u32,
    /// the box with nothing in it, if that isn't what it's like
    pub blank: Option<Pixmap>,
    /// where its buttons are now, in the window's pixels
    pub taps: Vec<([f32; 4], usize)>,
    /// the last picture before it, while that goes
    pub from: Option<Vec<u32>>,
    /// how long it has been there (s), and how long it has waited where it can
    age: f64,
    waited: f64,
    /// which of its two sounds have been asked for
    heard: u8,
    size: (u16, u16),
}
/// How long the picture before it takes to go (s).
const COME: f64 = 0.15;
impl Reel {
    pub fn begins(&self) -> bool {
        self.age == 0.0 && self.from.is_none()
    }
    pub fn come(&self) -> f32 {
        cl(self.age / COME) as f32
    }
    pub fn is_try(&self) -> bool {
        self.about == About::Try
    }
    /// Its messages stay as they were when it began: they're gone from the chat.
    pub fn keeps(&self) -> bool {
        self.run.scene().when.clears() || self.blank.is_some()
    }
    /// The last message isn't shown yet: only trying out how it's waited for.
    pub fn hides(&self) -> bool {
        self.is_try() && self.run.scene().when == When::Think && !self.run.released()
    }
    pub fn tapped(&self, x: f32, y: f32) -> Option<usize> {
        if self.run.cx.pressed.is_some() || self.run.skipped() || self.run.released() {
            return None;
        }
        self.taps.iter().rev().find(|(r, _)| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]).map(|t| t.1)
    }
    /// It stays till its buttons are answered.
    pub fn holds(&self) -> bool {
        matches!(self.about, About::Mail(_, true)) && self.run.cx.pressed.is_none() && !self.run.released()
    }
    fn thinks(&self) -> bool {
        matches!(self.about, About::Answer(_))
    }
    /// What the app has to play for it now, if anything: up to where it waits, then the rest.
    fn sound(&mut self, set: &Settings) -> Option<String> {
        let past = self.run.scene().wait.is_some_and(|w| self.run.released() && self.run.t >= w.1);
        let part = if self.heard == 0 { 0 } else if self.heard == 1 && past { 1 } else { return None };
        self.heard = part + 1;
        let cx = &self.run.cx;
        let net = if let About::News(n) = &self.about { n.net } else { None };
        net.map_or(set.sounds, |i| i.sound).then(|| serde_json::json!({"t": "film_sound", "id": self.run.scene().id, "part": part, "speed": net.map_or(set.speed as i64, |i| i.speed as i64), "others": cx.team.then_some(cx.seats.len()), "pressed": cx.pressed}).to_string())
    }
}

/// How things are, as far as only the window knows.
#[derive(Clone, Copy, Default)]
pub struct Room {
    pub now: u64,
    /// since the last time (s)
    pub dt: f64,
    /// the manners allow it: Windows' own setting, and nothing that fills the screen
    pub may: bool,
    /// nothing else moves in the box, and nobody drags anything
    pub free: bool,
    /// something is being typed
    pub typing: bool,
}
/// Whoever decides what plays.
#[derive(Default)]
pub struct Films {
    news: Vec<News>,
    /// the plain card is there since then
    since: u64,
    /// Intercom's card, and the question, that have had their turn. True: a film is still to come
    mail: (u32, bool),
    allow: (u32, bool),
    /// the question that has had its throw of the dice while it was thought about, and since when it's thinking
    thought: Option<(u64, Option<String>)>,
    /// one to be shown, and since when it's wanted
    show: Option<(&'static str, u64)>,
    /// an old chat was opened: which one, for which view, and how often the box had been painted by then
    old: Option<(&'static str, View, u32, u64)>,
    opened: Option<u64>,
    /// whether the next message to the house, and the next urgent one, gets a film: the bot's own way of bringing one in has to
    /// know before it comes
    next: Option<[bool; 2]>,
    /// when the last one was stopped (ms)
    skipped: u64,
}
/// It starts after this long thinking (ms): most answers are there before.
pub const THINKS: u64 = 3000;
/// This much of what an AI wants to do can be read in full in every film. More than that is asked for the usual way.
const ALLOW_FITS: usize = 72;

/// How many usual letters' room this takes. (Chinese and Japanese ones, and signs, take twice that, and capitals half as much again.)
fn wide(t: &str) -> usize {
    t.chars().map(|c| if c >= '\u{1100}' && !('\u{2000}'..='\u{206f}').contains(&c) { 4 } else if c.is_uppercase() || matches!(c, 'm' | 'w' | '@' | '%') { 3 } else { 2 }).sum::<usize>().div_ceil(2)
}

/// An announcement that somebody's at the door: there are films just for that.
fn at_the_door(text: &str) -> bool {
    let t = text.to_lowercase();
    ["at the door", "at the front door", "at the back door", "doorbell"].iter().any(|w| t.contains(w))
}

impl Films {
    fn tell(m: String) {
        net::send(net::Cmd::Raw(m));
    }
    /// Begin one of them. `cut`: the messages it has, if they're from before.
    fn start(&mut self, c: &mut Chat, e: &mut Engine, id: &str, about: About, said: Said, cut: Option<Cut>) -> bool {
        let Some(n) = ALL.iter().position(|s| s.id == id) else { return false };
        // (never over a question from an AI, but the one about it)
        if !matches!(about, About::Allow(_)) && e.chat_now().allow.is_some() {
            return false;
        }
        let s = &ALL[n];
        c.look = e.eyes();
        c.own = e.own_face();
        if c.team.is_empty() {
            c.rest_px = e.eyes_at_rest(c.wide(), true);
        } else {
            c.rests = e.stands();
        }
        // whose story it is: the one that answers, or the one that's picked
        let picked = c.team.iter().position(|m| m.1).unwrap_or(0);
        let who = e.log.last().and_then(|x| x.who.as_ref()).and_then(|w| c.team.iter().position(|m| m.0.id == *w));
        let lead = match (&about, s.when) {
            (About::Answer(_), _) => e.thinker().or(who).unwrap_or(picked),
            (About::Own, When::Reply) => who.unwrap_or(picked),
            _ => picked,
        };
        let seat = Spot { x: 362.0, y: 62.0, s: 0.5 };
        let cx = Cx { c: 0.0, home: seat, seats: vec![seat; c.team.len().saturating_sub(1).min(MOST)], team: !c.team.is_empty(), said, pressed: None };
        let tries = about == About::Try;
        let hide = tries && s.when == When::Think;
        let mut cut = cut.unwrap_or_else(|| c.cut(hide, s.tidy, tries));
        let blank = (tries && s.when.clears()).then(|| c.blank(s.when == When::Clear, "")).flatten();
        if tries && s.when == When::Think && cut.cards.iter().all(Option::is_none) {
            cut = Cut::default();
        }
        // (whatever else was going on in the box is over: the picture eases out of it)
        (c.act, c.menu, c.tasks.2) = (None, false, false);
        c.held.drag = None;
        c.held.marked = None;
        c.held.another = None;
        if !c.team.is_empty() {
            c.alone_again();
        }
        let net = if let About::News(n) = &about { n.net } else { None };
        let mut run = Run::new(n, net.map_or(e.anim().speed as f64, |i| i.speed as f64) / 100.0, cx);
        let back = net.is_some_and(|i| i.up);
        if back {
            run.end_only(nonet::BACK);
        }
        c.film = Some(Reel { run, about, lead, cut, cut_at: c.paints, blank, taps: vec![], from: None, age: 0.0, waited: 0.0, heard: back as u8, size: c.size });
        true
    }
    /// One is on, or on its way out.
    pub fn on(&self, c: &Chat) -> bool {
        c.film.is_some()
    }
    /// The box can be a stage now: the chat itself is on show, with nothing over it.
    fn clear(c: &Chat) -> bool {
        c.view == View::Chat && !c.tasks.2 && c.only.is_none() && c.came.is_none() && c.batted.is_none() && c.shove.is_none() && !c.grp.shoves()
    }
    /// The chat has just been cleared, or a new one begun; `cut` is how it was.
    pub fn wiped(&mut self, c: &mut Chat, e: &mut Engine, id: &str, cut: Cut) -> bool {
        c.film = None;
        self.start(c, e, id, About::Own, Said::default(), Some(cut))
    }
    /// After a reply.
    pub fn replied(&mut self, c: &mut Chat, e: &mut Engine, id: &str) -> bool {
        if c.film.is_some() || !Self::clear(c) {
            return false;
        }
        // (none of them shows more than this, and a long one would be laid out again for every picture)
        let text = e.log.last().and_then(|x| x.text.as_ref()).map_or(String::new(), |t| t.chars().take(600).collect());
        self.start(c, e, id, About::Own, Said { text, ..Default::default() }, None)
    }
    /// An old chat has been opened, to look at or to go on with. (Going on with the one that's being looked at isn't another.)
    pub fn opened(&mut self, c: &Chat, e: &Engine, picker: &mut Picker, id: u64, view: View, now: u64) {
        if self.opened.replace(id) == Some(id) && view == View::Chat {
            return;
        }
        self.old = picker.chance("old", !c.team.is_empty(), &e.anim()).map(|f| (f, view, c.paints, now));
    }
    /// Show this one, whatever the settings are.
    pub fn show(&mut self, id: &'static str, now: u64) {
        self.show = Some((id, now));
    }
    pub fn to_show(&self) -> bool {
        self.show.is_some()
    }
    /// Its button is pressed.
    pub fn press(&mut self, i: usize, c: &mut Chat, e: &mut Engine) {
        let Some(f) = c.film.as_mut().filter(|f| f.run.cx.pressed.is_none() && i < f.run.cx.said.btn.len()) else { return };
        match f.about.clone() {
            About::News(n) => Self::tell(serde_json::json!({"t": "news_tap", "id": n.id, "b": i}).to_string()),
            About::Mail(n, _) => {
                let m = e.letter();
                let Some((b, _)) = m.btn.get(i).filter(|_| m.n == n) else { return };
                e.answer_mail(n, b);
            }
            About::Allow(id) => {
                // (only the one that's asked in the picture)
                if e.chat_now().allow.is_none_or(|a| a.id != id) {
                    return;
                }
                e.allow(i == 0);
            }
            About::Try | About::Own | About::Answer(_) => {}
        }
        f.run.press(i);
    }
    /// The same on the plain card. None: anywhere on one without buttons.
    pub fn press_card(&mut self, i: Option<usize>, c: &mut Chat) {
        if let Some((n, i)) = c.news.take().and_then(|n| i.map(|i| (n, i))) {
            Self::tell(serde_json::json!({"t": "news_tap", "id": n.id, "b": i}).to_string());
        }
    }
    /// Stop it: what's really there comes through. An announcement that couldn't be read yet, or still has to be answered, is
    /// there as a card.
    pub fn skip(&mut self, c: &mut Chat, now: u64) {
        let Some(f) = c.film.as_mut().filter(|f| !f.run.skipped()) else { return };
        f.run.skip();
        self.skipped = now;
        if let (About::News(n), None) = (&f.about, f.run.cx.pressed) {
            if n.net.is_none() && f.run.seen < stays(&n.said).min(2.5) || !n.said.btn.is_empty() && !f.run.released() {
                (c.news, self.since) = (Some(n.clone()), now);
            }
        }
        if let About::Mail(..) = f.about {
            c.hide_mail = 0;
        }
    }
    /// One was stopped so lately that a click could still be meant for it.
    pub fn just_skipped(&self, now: u64) -> bool {
        self.skipped != 0 && now.saturating_sub(self.skipped) < 600
    }
    /// The box shuts: whatever was announced in it has had its time.
    pub fn shut(&mut self, e: &mut Engine) {
        self.news.clear();
        crate::link::NEWS.lock().unwrap().clear();
        (self.show, self.old, self.next) = (None, None, None);
        (e.film_on, e.film_mail) = (false, [false; 2]);
    }

    /// A moment later: what's on goes on, and what's next begins. Says whether the box has to be drawn again.
    pub fn step(&mut self, c: &mut Chat, e: &mut Engine, picker: &mut Picker, r: Room) -> bool {
        for n in std::mem::take(&mut *crate::link::NEWS.lock().unwrap()) {
            match n {
                crate::link::News::Here(n) => {
                    self.news.retain(|o| o.id != n.id);
                    if self.news.len() < 12 {
                        self.news.push(n);
                    }
                }
                // (whatever it was about to say is out of date)
                crate::link::News::Net(i) => {
                    self.news.retain(|o| o.net.is_none());
                    c.news.take_if(|n| n.net.is_some());
                    let on = c.film.as_mut().filter(|f| !f.run.skipped() && !f.run.released() && matches!(&f.about, About::News(n) if n.net.is_some()));
                    if let Some(f) = on.filter(|_| i.up) {
                        f.run.release();
                    } else if i.film > 0 {
                        self.news.push(News::net(i));
                    }
                }
                crate::link::News::Over(id) => {
                    self.news.retain(|o| o.id != id);
                    c.news.take_if(|n| n.id == id);
                    if let Some(f) = c.film.as_mut().filter(|f| matches!(&f.about, About::News(n) if n.id == id)) {
                        f.run.release();
                    }
                }
            }
        }
        let was = c.film.is_some();
        self.go_on(c, e, r);
        let before = c.news.is_some();
        if c.news.as_ref().is_some_and(|n| r.now.saturating_sub(self.since) as f64 / 1000.0 > stays(&n.said).max(4.0)) {
            c.news = None;
        }
        self.next(c, e, picker, r);
        // (what came in by post is this one's, if it's to have a film)
        let set = &e.anim();
        let ready = r.may && set.on && Self::clear(c) && !r.typing && e.state() == "Ready";
        let next = *self.next.get_or_insert_with(|| ["house", "urgent"].map(|p| picker.roll(100) < set.news as u32 && set.plays(p) && acts::pool(p, true).iter().any(|i| set.wants(i))));
        e.film_mail = next.map(|n| n && ready);
        e.film_on = c.film.is_some();
        was || c.film.is_some() || before != c.news.is_some()
    }
    /// The one that's on: whether it may go on from where it waits, and its end.
    fn go_on(&mut self, c: &mut Chat, e: &mut Engine, r: Room) {
        let (mail, allow) = (e.letter(), e.chat_now().allow.map(|a| a.id));
        let view = c.view;
        let (state, last) = (e.state(), e.log.last().map(|x| ((x.began, x.you.clone()), x.text.is_some(), x.problem || x.stopped)));
        let Some(f) = &mut c.film else { return };
        f.age += r.dt.min(0.05);
        if f.size != c.size {
            // (it's being made bigger or smaller: what it said is there as a card, if it's still wanted)
            self.skip(c, r.now);
            c.film = None;
            c.hide_mail = 0;
            return;
        }
        let when = f.run.scene().when;
        if f.run.waits() {
            f.waited += r.dt;
        }
        let quiet = f.run.cx.pressed.is_none() && !f.run.released();
        let said = &f.run.cx.said;
        let stop = match &f.about {
            About::Own => state != "Ready" && !(when == When::Reply && state == "Talking"),
            About::Answer(q) => match &last {
                Some((k, there, bad)) if k == q && !bad => {
                    if *there {
                        f.run.release();
                    }
                    state == "Listening"
                }
                _ => true,
            },
            // (it goes round till it's back, but not for hours)
            About::News(News { net: Some(i), .. }) => quiet && (f.age >= i.stay as f64 || matches!(state, "Listening" | "Thinking")),
            About::News(n) => {
                if quiet && f.run.seen >= stays(&n.said) {
                    f.run.release();
                }
                // (something is asked meanwhile)
                quiet && matches!(state, "Listening" | "Thinking")
            }
            About::Mail(n, stay) => {
                if quiet && (mail.n != *n || !stay && f.run.seen >= stays(said)) {
                    f.run.release();
                }
                quiet && (matches!(state, "Listening" | "Thinking" | "Writing") || view != View::Chat)
            }
            // (answered elsewhere, or too late: it goes without a verdict)
            About::Allow(id) => f.run.cx.pressed.is_none() && allow != Some(*id),
            About::Try => {
                let long = if when == When::Think { 1.2 } else if said.btn.is_empty() { 1.0 } else { 3.5 };
                let over = quiet && f.waited > long;
                if over && when != When::Allow {
                    f.run.release();
                }
                over && when == When::Allow
            }
        };
        if stop {
            self.skip(c, r.now);
        }
        let Some(f) = &mut c.film else { return };
        if let Some(m) = f.sound(&e.anim()).filter(|_| !f.run.skipped()) {
            Self::tell(m);
        }
        if !f.run.step(r.dt) {
            return;
        }
        // it's over
        let (about, pressed, seen) = (f.about.clone(), f.run.cx.pressed, f.run.seen);
        c.film = None;
        if let About::Mail(n, _) = about {
            c.hide_mail = 0;
            if pressed.is_none() && mail.n == n && mail.btn.is_empty() && seen >= 2.0 {
                e.answer_mail(n, "");
            }
        }
    }
    /// Something is waiting: urgent things first, then one after another.
    fn next(&mut self, c: &mut Chat, e: &mut Engine, picker: &mut Picker, r: Room) {
        let set = e.anim();
        let (letter, allow, state) = (e.letter(), e.chat_now().allow, e.state());
        let part = match letter.kind.as_str() {
            _ if letter.n == 0 => None,
            "announce" => Some(When::House),
            "alert" => Some(When::Urgent),
            _ => None,
        };
        // ---- does what has just come get a film?
        let ok = r.may && Self::clear(c) && !r.typing;
        if letter.n != self.mail.0 {
            let filmed = e.film_mail[(part == Some(When::Urgent)) as usize] && part.is_some();
            self.mail = (letter.n, ok && filmed && letter.wave.is_empty() && e.batted.is_none());
            if part.is_some() {
                self.next = None; // (another throw of the dice for the one after)
            }
        }
        let asked = allow.as_ref().map_or(0, |a| a.id);
        if asked != self.allow.0 {
            // what's asked has to be there to read, all of it
            let whole = allow.as_ref().is_some_and(|a| !a.part && a.pics.is_none() && wide(&a.text) <= ALLOW_FITS && !a.text.trim().contains('\n') && wide(&a.title) <= 40);
            self.allow = (asked, ok && whole && set.plays("allow") && picker.roll(100) < set.news as u32);
        }
        // (using the box: it's the usual card then)
        if !ok || state == "Listening" {
            (self.mail.1, self.allow.1) = (false, false);
        }
        // (something else moves in the box, which could take minutes; or there's a question: a message is there as a card)
        if e.inbox.on() || asked != 0 {
            self.mail.1 = false;
        }
        c.hide_mail = if self.mail.1 || matches!(c.film.as_ref().filter(|f| !f.run.skipped()).map(|f| &f.about), Some(About::Mail(n, _)) if *n == letter.n) { letter.n } else { 0 };
        let urgent = self.allow.1 || self.mail.1 && part == Some(When::Urgent) || self.news.iter().any(|n| n.said.alert);
        let some = urgent || self.mail.1 || !self.news.is_empty();
        // an AI is waiting to be answered: nothing is in front of that but a film about it
        if asked != 0 && c.film.as_ref().is_some_and(|f| !f.run.skipped() && f.about != About::Allow(asked)) {
            self.skip(c, r.now);
            return;
        }
        if let Some(f) = c.film.as_mut().filter(|f| !f.run.skipped()) {
            let give = match &f.about {
                // (what's thought about can take a while: the news is over it as a card)
                About::Answer(_) => some,
                About::Own => urgent,
                About::Try => some || self.show.is_some(),
                About::News(n) => {
                    if urgent && !n.said.alert && f.run.seen >= 2.5 {
                        f.run.release();
                    }
                    false
                }
                _ => false,
            };
            if give {
                self.skip(c, r.now);
            }
            return;
        }
        if c.film.is_none() && e.inbox.on() && asked == 0 && c.news.is_none() && !self.news.is_empty() && (letter.n == 0 || letter.kind.is_empty()) {
            // (it's a card then, and a big one makes way for it)
            let i = self.news.iter().position(|n| n.said.alert).unwrap_or(0);
            (c.news, self.since) = (Some(self.news.remove(i)), r.now);
        }
        if c.film.is_some() || !r.free || asked != 0 && !self.allow.1 {
            return;
        }
        // ---- one to be shown
        if let Some((id, since)) = self.show {
            if Self::clear(c) {
                self.show = None;
                let said = find(id).map(|s| (s.sample)()).unwrap_or_default();
                self.start(c, e, id, About::Try, said, None);
                return;
            }
            self.show.take_if(|_| r.now.saturating_sub(since) > 6000);
        }
        // ---- somebody asks something, or there's a message
        if std::mem::take(&mut self.allow.1) {
            if let Some((id, a)) = picker.one_of("allow", &acts::pool("allow", true), &set).zip(allow) {
                let ai = if a.ai.is_empty() { net::with(|s| s.ai().to_string()) } else { a.ai.clone() };
                let said = Said { head: format!("{ai} asks"), text: format!("{}\n{}", a.text.trim(), a.title), btn: vec!["Allow".into(), "Deny".into()], alert: false };
                let said = if a.text.trim().is_empty() { Said { text: a.title.clone(), ..said } } else { said };
                self.start(c, e, id, About::Allow(a.id), said, None);
                return;
            }
        }
        let mails = |this: &mut Films, c: &mut Chat, e: &mut Engine, picker: &mut Picker| {
            let Some(when) = part.filter(|_| std::mem::take(&mut this.mail.1)) else { return false };
            let door = (when == When::House && at_the_door(&letter.text)).then(|| picker.one_of("door", &acts::pool("door", true), &set)).flatten();
            let Some(id) = door.or_else(|| picker.one_of(when.part(), &acts::pool(when.part(), true), &set)) else {
                c.hide_mail = 0;
                return false;
            };
            let text = if letter.sub.is_empty() { letter.text.clone() } else { format!("{}\n{}", letter.text, letter.sub) };
            let said = Said { head: letter.head.clone(), text, btn: letter.btn.iter().map(|b| b.1.clone()).collect(), alert: when == When::Urgent };
            let stays = when == When::Urgent && !said.btn.is_empty();
            this.start(c, e, id, About::Mail(letter.n, stays), said, None)
        };
        if part == Some(When::Urgent) && mails(self, c, e, picker) {
            return;
        }
        // (one card at a time)
        let shown = letter.n != 0 && !letter.kind.is_empty() && c.hide_mail != letter.n || c.news.is_some();
        let first = self.news.iter().position(|n| n.said.alert).or((!self.news.is_empty() && !self.mail.1).then_some(0));
        if let Some(i) = first.filter(|_| !shown && state != "Listening") {
            let n = self.news.remove(i);
            let free = ok && (state == "Ready" || n.said.alert && state != "Thinking");
            let film = match n.net {
                Some(i) => ALL.iter().filter(|s| s.when == When::Nonet).nth(i.film.max(1) as usize - 1).map(|s| s.id).filter(|_| free),
                None => free.then(|| picker.news(n.when.part(), &set)).flatten(),
            };
            let said = n.said.clone();
            if !film.is_some_and(|id| self.start(c, e, id, About::News(n.clone()), said, None)) && n.net.is_none_or(|i| !i.up) {
                (c.news, self.since) = (Some(n), r.now);
            }
            return;
        }
        if mails(self, c, e, picker) || c.news.is_some() || shown || !r.may || r.typing {
            return;
        }
        // ---- an old chat that has been opened, once it's there to see (to look at it, it has a view of its own)
        if let Some((id, view, paints, since)) = self.old {
            let there = c.painted == view && c.paints != paints && !c.msgs.is_empty();
            if c.view != view || state != "Ready" || r.now.saturating_sub(since) > 1500 {
                self.old = None;
            } else if there {
                self.old = None;
                self.start(c, e, id, About::Own, Said::default(), None);
                return;
            }
        }
        if !ok {
            return;
        }
        // ---- it has been thinking for a while
        if let Some(x) = e.log.last().filter(|x| x.text.is_none() && x.all.is_none() && state == "Thinking") {
            let key = (x.began, x.you.clone());
            if r.now.saturating_sub(x.began) >= THINKS && self.thought.as_ref() != Some(&key) {
                self.thought = Some(key.clone());
                if let Some(id) = picker.chance("think", !c.team.is_empty(), &set) {
                    self.start(c, e, id, About::Answer(key), Said::default(), None);
                }
            }
        }
    }
    /// The answer that has just come was waited for with a film: that was enough.
    pub fn answers(&self, c: &Chat) -> bool {
        c.film.as_ref().is_some_and(Reel::thinks)
    }
}
