//! Message Animations: which plays when something is sent or comes in, chosen here so that it's the same at both ends and
//! on every screen, and the panel's settings. How they look is the bot's and the Companion's (post.rs in the bot).
//!
//! A card brings its animation along the first time a screen is given it, as numbers: which one, whose end of it, how fast,
//! what may stop it, and which one joined Companions or an open chat box have instead.

use super::*;
use deskbudai_desktop::grp::post as grouped;
use deskbudai_desktop::posts;

/// The panel's lists: what each is for, the number of its first animation, and how many there are.
pub(super) const PARTS: [(&str, u8, u8); 6] = [("message", 1, 2), ("note", 3, 2), ("alert", 5, 1), ("announce", 6, 3), ("joined", 9, 6), ("box", 15, 1)];
const ALERT: usize = 2;
const JOINED: usize = 4;
const BOX: usize = 5;
const TOWN_CRIER: u8 = 6;
const ON_AIR: u8 = 8;
/// More than this doesn't go on the scroll, or along the bottom of the news.
const SCROLL: usize = 60;
const TICKER: usize = 90;
/// One that's tried out is up for so many seconds, if Done isn't pressed.
const TRIED: i64 = 20;
/// The voice note that's sung along to when it's tried, in seconds.
const SUNG: u8 = 5;

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Settings {
    on: bool,
    bots: bool,
    desk: bool,
    speed: u8,
    /// out of a hundred times
    often: u8,
    /// 0 surprise me, 1 take turns, 2 favourites more often
    pick: u8,
    no_repeat: bool,
    skip: bool,
    full: bool,
    windows: bool,
    /// a bit for each part, and in each a bit for each animation
    parts: u8,
    like: [u8; 6],
    dislike: [u8; 6],
}
impl Default for Settings {
    fn default() -> Self {
        Self { on: true, bots: true, desk: true, speed: 100, often: 100, pick: 0, no_repeat: true, skip: true, full: true, windows: true, parts: 63, like: [0; 6], dislike: [0; 6] }
    }
}
impl Settings {
    /// Anything that isn't there, or isn't right, keeps its usual value.
    pub(super) fn read(v: &Value) -> Settings {
        let mut s = Settings::default();
        s.change(v);
        s
    }
    fn change(&mut self, v: &Value) {
        for (k, to) in [("on", &mut self.on), ("bots", &mut self.bots), ("desk", &mut self.desk), ("repeat", &mut self.no_repeat), ("skip", &mut self.skip), ("full", &mut self.full), ("windows", &mut self.windows)] {
            *to = v[k].as_bool().unwrap_or(*to);
        }
        for (k, lo, hi, to) in [("speed", 50, 200, &mut self.speed), ("often", 10, 100, &mut self.often), ("pick", 0, 2, &mut self.pick), ("parts", 0, 63, &mut self.parts)] {
            *to = v[k].as_i64().map_or(*to, |n| n.clamp(lo, hi) as u8);
        }
        for (i, (name, _, many)) in PARTS.iter().enumerate() {
            for (k, to) in [("like", &mut self.like[i]), ("dislike", &mut self.dislike[i])] {
                *to = v[format!("{k}_{name}")].as_i64().map_or(*to, |n| n.clamp(0, 255) as u8 & ((1 << many) - 1));
            }
        }
    }
    pub(super) fn show(&self) -> Value {
        let mut v = json!({"on": self.on, "bots": self.bots, "desk": self.desk, "speed": self.speed, "often": self.often, "pick": self.pick,
            "repeat": self.no_repeat, "skip": self.skip, "full": self.full, "windows": self.windows, "parts": self.parts});
        for (i, (name, ..)) in PARTS.iter().enumerate() {
            v[format!("like_{name}")] = json!(self.like[i]);
            v[format!("dislike_{name}")] = json!(self.dislike[i]);
        }
        v
    }
    /// Number `n` in this part may play.
    fn allows(&self, part: usize, n: u8) -> bool {
        self.on && self.parts >> part & 1 == 1 && self.dislike[part] >> n & 1 == 0
    }
    /// What may stop one, and what it keeps to.
    fn ways(&self) -> u8 {
        self.skip as u8 | (self.full as u8) << 1 | (self.windows as u8) << 2
    }
    /// An urgent message is never slowed down.
    fn pace(&self, part: usize) -> u8 {
        if part == ALERT { 100 } else { self.speed }
    }
    /// One of a part's animations, of those that `fits`. `last`: the one before it; `dice`: any number.
    fn choose(&self, part: usize, last: Option<u8>, dice: u32, fits: impl Fn(u8) -> bool) -> Option<u8> {
        let mut l: Vec<u8> = (0..PARTS[part].2).filter(|n| self.allows(part, *n) && fits(*n)).collect();
        if self.no_repeat && l.len() > 1 {
            l.retain(|n| Some(*n) != last);
        }
        if self.pick == 1 {
            return l.iter().find(|n| last.is_none_or(|a| **n > a)).or(l.first()).copied();
        }
        let l: Vec<u8> = l.iter().flat_map(|n| std::iter::repeat_n(*n, if self.pick == 2 && self.like[part] >> n & 1 == 1 { 3 } else { 1 })).collect();
        l.get(dice as usize % l.len().max(1)).copied()
    }
}

/// One that's being tried out from the panel.
struct Trial {
    dev: String,
    n: u8,
    /// the one for joined Companions, from 1 (0: `n` it is)
    joined: u8,
    card: Value,
    until: i64,
}
#[derive(Default)]
struct Films {
    /// the bots and Companions that can play them
    can: HashSet<String>,
    /// which goes with each message or announcement (none: it just comes up), and since when
    of: HashMap<String, (Option<u8>, i64)>,
    /// the screens that have been given it
    shown: HashSet<(String, String)>,
    /// and those it was played on, as far as is known here
    given: HashSet<(String, String)>,
    last: [Option<u8>; 6],
    trial: Option<Trial>,
}
impl Films {
    /// Those of more than a day ago aren't needed any more.
    fn tidy(&mut self, t: i64) {
        if self.of.len() > 400 {
            // (and the older half of what's left, if a lot came in one day)
            let mut when: Vec<i64> = self.of.values().map(|o| o.1).collect();
            when.sort_unstable();
            let from = (t - DAY).max(if when.len() > 2000 { when[when.len() / 2] } else { 0 });
            self.of.retain(|_, o| o.1 > from);
            self.shown.retain(|x| self.of.contains_key(&x.1));
            self.given.retain(|x| self.of.contains_key(&x.1));
        }
    }
}
static FILMS: Mutex<Option<Films>> = Mutex::new(None);
fn films<T>(f: impl FnOnce(&mut Films) -> T) -> T {
    f(FILMS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}
fn dice() -> u32 {
    let mut b = [0; 4];
    let _ = getrandom::fill(&mut b);
    u32::from_le_bytes(b)
}

pub(super) fn settings() -> Settings {
    Settings::read(&hub().cfg().post_anim)
}
pub(super) fn change(v: &Value) -> Result<()> {
    if !v.is_object() {
        bail!("nothing to change");
    }
    let saving = hub().saving();
    let mut raw = hub().raw();
    let mut s = Settings::read(&raw["post_anim"]);
    s.change(v);
    raw["post_anim"] = s.show();
    hub().write_raw(raw)?;
    drop(saving);
    Ok(())
}
/// A bot (or another person's, `sam/kitchen`) or a Companion is here, and can play them or can't.
pub(super) fn arrived(id: &str, can: bool) {
    films(|f| if can { f.can.insert(id.into()) } else { f.can.remove(id) });
}
fn part_of(kind: &str) -> Option<usize> {
    PARTS[..JOINED].iter().position(|p| p.0 == kind)
}
/// This screen can play them, and is to.
fn plays(dev: &str, s: &Settings) -> bool {
    s.on && if is_desk(dev) { s.desk } else { s.bots } && films(|f| f.can.contains(&at_hand(dev)))
}
/// Does it show these words, if it shows them itself?
fn fits(n: u8, text: &str) -> bool {
    match n {
        TOWN_CRIER => text.chars().count() <= SCROLL,
        ON_AIR => text.chars().count() <= TICKER && posts::on_the_ticker(text),
        _ => true,
    }
}
/// The animation for a message or an announcement: chosen the first time anybody asks, and the same from then on.
fn film_of(id: &str, part: usize, text: &str, s: &Settings) -> Option<u8> {
    let (play, dice) = (dice() % 100 < s.often as u32, dice());
    films(|f| {
        // (two may ask at the same moment: it's looked up and chosen in one go)
        if let Some(o) = f.of.get(id) {
            return o.0;
        }
        let t = now();
        f.tidy(t);
        let got = if play { s.choose(part, f.last[part], dice, |n| fits(PARTS[part].1 + n, text)) } else { None };
        f.last[part] = got.or(f.last[part]);
        let n = got.map(|n| PARTS[part].1 + n);
        f.of.insert(id.into(), (n, t));
        n
    })
}
/// The one that goes with something sent from here: the PC it goes to is told, to show the same.
pub(super) fn going(id: &str, kind: &str, text: &str) -> Option<u8> {
    let s = settings();
    part_of(kind).filter(|_| s.on).and_then(|part| film_of(id, part, text, &s))
}
/// Something has come from another PC, with the one its sender has (`n`). It's the one here as well if it's allowed here;
/// if not, one is chosen here.
pub(super) fn theirs(id: &str, kind: &str, text: &str, n: &Value) {
    same(id, kind, text, n, &settings());
}
fn same(id: &str, kind: &str, text: &str, n: &Value, s: &Settings) {
    let (Some(part), Some(n)) = (part_of(kind), n.as_u64().and_then(|n| u8::try_from(n).ok())) else { return };
    let Some(i) = n.checked_sub(PARTS[part].1).filter(|i| *i < PARTS[part].2) else { return };
    if !s.on || !s.allows(part, i) || !fits(n, text) {
        return;
    }
    let play = dice() % 100 < s.often as u32;
    films(|f| {
        if !f.of.contains_key(id) {
            f.tidy(now());
            f.of.insert(id.into(), (play.then_some(n), now()));
            f.last[part] = if play { Some(i) } else { f.last[part] };
        }
    });
}
/// What a screen is told about it. `side`: 0 it comes in; 1 it's sent from here, and then the card comes; 2 it's sent, and
/// comes in (to try it). `joined`: the one of those for joined Companions that goes with it, from 1.
fn numbers(dev: &str, s: &Settings, n: u8, side: u8, pace: u8, joined: u8) -> Value {
    let group = joined > 0 && is_desk(dev) && s.allows(JOINED, joined - 1) && companions::leads(&at_hand(dev)).is_some();
    json!([n, side, pace, s.ways(), if group { joined } else { 0 }, (is_desk(dev) && s.allows(BOX, 0)) as u8])
}
/// The one joined Companions have when this comes in, or goes out.
fn together(part: usize, sent: bool) -> u8 {
    match (part, sent) {
        (0 | 1, true) => 1,
        (0, false) => 2,
        (2, false) => 4,
        (3, true) => 5,
        (3, false) => 6,
        _ => 0,
    }
}

/// A card is on its way to a screen: the animation that brings it in, the first time it's shown there. `from`: it was
/// announced from this very screen.
pub(super) fn coming(dev: &str, card: &Value, about: &str, from: bool) -> Option<Value> {
    let s = settings();
    if about == "trial" {
        let (n, joined) = films(|f| f.trial.as_ref().map(|t| (t.n, t.joined)))?;
        if joined > 0 {
            return Some(json!([0, 0, if joined == grouped::HANDS { 100 } else { s.speed }, s.ways(), joined, 0, if joined == grouped::SING { SUNG } else { 0 }]));
        }
        return Some(numbers(dev, &s, n, 2, s.speed, 0));
    }
    let part = part_of(card["k"].as_str()?)?;
    // (a voice note is playing: joined ones sing along, and its card comes back when it's over)
    if card["k"] == "note" && card["btn"][0][0] == "reply" {
        let first = films(|f| f.shown.insert((dev.into(), format!("{about}/heard"))));
        let secs = read(|s| s.msgs.iter().find(|m| m.id == about).map_or(0, |m| m.secs)).min(120);
        let sing = first && plays(dev, &s) && s.allows(JOINED, grouped::SING - 1) && companions::leads(&at_hand(dev)).is_some();
        // (a tap always brings the card back, or its buttons would be out of reach for as long as the note)
        return sing.then(|| json!([0, 0, 100, s.ways() | 1, grouped::SING, 0, secs]));
    }
    // (one that's being played or answered was up before)
    if about.is_empty() || part < 2 && !matches!(card["btn"][0][0].as_str(), Some("reply" | "play")) || card["head"].as_str().is_some_and(|h| h.starts_with("REPLY")) {
        return None;
    }
    let n = film_of(about, part, card["text"].as_str().unwrap_or(""), &s);
    let first = films(|f| f.shown.insert((dev.into(), about.into())));
    if !first || !plays(dev, &s) {
        return None;
    }
    let mut film = numbers(dev, &s, n?, from as u8, s.pace(part), together(part, false));
    if part == ALERT {
        film[5] = json!(0); // (its words are never late: in the open chat box it's just there)
    }
    films(|f| f.given.insert((dev.into(), about.into())));
    Some(film)
}
/// How long after a card is given to this screen its words are up, ms: what's to be heard with them waits for that.
pub(super) fn words_after(dev: &str, id: &str, kind: &str, who: &str, text: &str, from: bool) -> u64 {
    let s = settings();
    let Some(part) = part_of(kind).filter(|_| plays(dev, &s)) else { return 0 };
    let Some(n) = film_of(id, part, text, &s) else { return 0 };
    if !films(|f| f.given.contains(&(dev.into(), id.into()))) {
        return 0;
    }
    let joined = together(part, false);
    if joined > 0 && is_desk(dev) && s.allows(JOINED, joined - 1) {
        // (its heading is as `card` has it)
        let ms = companions::leads(&at_hand(dev)).and_then(|(cells, me)| grouped::words_after(joined, &cells, me, &format!("ANNOUNCEMENT \u{b7} {}", up(who)), text));
        if let Some(ms) = ms {
            return ms as u64 * 100 / s.pace(part) as u64;
        }
    }
    let ms = posts::words_after(n) + if from { posts::sending_for(n) } else { 0 };
    ms as u64 * 100 / s.pace(part) as u64
}
/// Something was sent from this screen. False: it can't show that, so it's to be told in words.
pub(super) fn sent(dev: &str, id: &str, kind: &str, words: &str) -> bool {
    let s = settings();
    let Some(part) = part_of(kind).filter(|_| plays(dev, &s)) else { return false };
    let Some(n) = film_of(id, part, "", &s) else { return false };
    send_to(dev, json!({"t": "post", "film": numbers(dev, &s, n, 1, s.pace(part), together(part, true)), "text": words}))
}

/// One from the panel, on the Main Companion, or on a bot if that's not on.
pub(super) fn try_out(who: &str, part: &str, n: u64) -> Result<()> {
    let (_, first, many) = PARTS.iter().find(|p| p.0 == part).ok_or_else(|| anyhow!("unknown animation"))?;
    if n >= *many as u64 {
        bail!("unknown animation");
    }
    if first == &PARTS[BOX].1 {
        let s = settings();
        let mut film = numbers(DESK, &s, 0, 2, s.speed, 0);
        film[5] = json!(1);
        if !films(|f| f.can.contains(&at_hand(DESK))) || !send_to(DESK, json!({"t": "post", "film": film, "text": "Open my chat box to see that one"})) {
            bail!("The Companion isn\u{2019}t open");
        }
        return Ok(());
    }
    if first == &PARTS[JOINED].1 {
        return try_joined(who, n as u8 + 1);
    }
    let l: Vec<String> = devices(who, false);
    let able = |d: &&String| films(|f| f.can.contains(&at_hand(d))) && (is_desk(d) || bots::has_screen(d));
    let dev = l.iter().filter(|d| is_desk(d)).chain(l.iter().filter(|d| !is_desk(d))).find(able).cloned();
    let Some(dev) = dev else {
        bail!("{}", if l.is_empty() { "There\u{2019}s nothing on to play it: open the Companion, or switch a bot on" } else { "What\u{2019}s on can\u{2019}t play these yet: update it first" });
    };
    let done = json!([["done", "Done"]]);
    let card = match part {
        "message" => json!({"k": "message", "head": "MESSAGE \u{b7} JUST A TRY", "text": "Tea is ready!", "btn": done}),
        "note" => json!({"k": "note", "head": "VOICE NOTE \u{b7} JUST A TRY", "wave": [20, 45, 80, 60, 100, 70, 40, 85, 55, 30, 65, 40, 20], "btn": done}),
        "alert" => json!({"k": "alert", "head": "URGENT \u{b7} JUST A TRY", "text": "Please come downstairs", "btn": done}),
        _ => json!({"k": "announce", "head": "ANNOUNCEMENT \u{b7} JUST A TRY", "text": "Tea is ready!"}),
    };
    films(|f| f.trial = Some(Trial { dev: dev.clone(), n: first + n as u8, joined: 0, card, until: now() + TRIED }));
    // (the same one again is played again)
    st(|s| s.told.remove(&dev));
    Ok(())
}
/// One that joined Companions have, on the first group there is.
fn try_joined(who: &str, n: u8) -> Result<()> {
    let lead = companions::a_leader().context("Join two Companions together first: drag one against the other on your desktop")?;
    let dev = device(&lead);
    if !devices(who, true).contains(&dev) && !others(who).contains(&dev) || !films(|f| f.can.contains(&lead)) {
        bail!("The Companion isn\u{2019}t open");
    }
    let (cells, me) = companions::leads(&lead).context("they\u{2019}re not joined any more")?;
    let (head, text) = ("ANNOUNCEMENT \u{b7} JUST A TRY", "Tea is ready!");
    if !grouped::suits(n, &cells, me, head, text) {
        bail!("That one needs two Companions side by side");
    }
    let done = json!([["done", "Done"]]);
    let card = match n {
        grouped::DROP => json!({"k": "message", "head": "MESSAGE \u{b7} JUST A TRY", "text": text, "btn": done}),
        grouped::SING => json!({"k": "note", "head": "VOICE NOTE \u{b7} JUST A TRY", "wave": [20, 45, 80, 60, 100, 70, 40, 85, 55, 30, 65, 40, 20], "btn": done}),
        grouped::HANDS => json!({"k": "alert", "head": "URGENT \u{b7} JUST A TRY", "text": "Please come downstairs", "btn": done}),
        grouped::BIG => json!({"k": "announce", "head": head, "text": text}),
        // (the ones for sending have no card)
        _ => {
            let s = settings();
            if !send_to(&dev, json!({"t": "post", "film": [0, 1, s.speed, s.ways(), n, 0], "text": "Close my chat box to see that one"})) {
                bail!("The Companion isn\u{2019}t open");
            }
            return Ok(());
        }
    };
    films(|f| f.trial = Some(Trial { dev: dev.clone(), n: 0, joined: n, card, until: now() + TRIED }));
    st(|s| s.told.remove(&dev));
    Ok(())
}
pub(super) fn trial(dev: &str) -> Option<Value> {
    films(|f| {
        if f.trial.as_ref().is_some_and(|t| now() >= t.until) {
            f.trial = None;
        }
        f.trial.as_ref().filter(|t| t.dev == dev).map(|t| t.card.clone())
    })
}
pub(super) fn tried() {
    films(|f| f.trial = None);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_that_are_wrong_stay_as_usual() {
        let usual = Settings::default();
        for bad in [Value::Null, json!([]), json!({"speed": "fast", "on": 3, "parts": null}), json!("x")] {
            assert_eq!(Settings::read(&bad), usual, "{bad}");
        }
        let s = Settings::read(&json!({"speed": 900, "often": 0, "parts": 999, "like_message": 255, "dislike_alert": 1}));
        assert_eq!((s.speed, s.often, s.parts, s.like[0], s.dislike[2]), (200, 10, 63, 3, 1));
        assert_eq!(Settings::read(&s.show()), s, "as it's kept");
    }
    #[test]
    fn chosen_as_asked() {
        let mut s = Settings::default();
        let all = |s: &Settings, part, last| -> HashSet<u8> { (0..60).filter_map(|d| s.choose(part, last, d, |_| true)).collect() };
        assert_eq!(all(&s, 3, None), [0, 1, 2].into());
        assert_eq!(all(&s, 3, Some(1)), [0, 2].into(), "not the same one twice");
        assert_eq!(all(&s, 2, Some(0)), [0].into(), "unless there's only one");
        s.dislike[3] = 0b011;
        assert_eq!(all(&s, 3, None), [2].into());
        s.dislike[3] = 7;
        assert_eq!(all(&s, 3, None), HashSet::new());
        s.dislike[3] = 0;
        s.pick = 1;
        assert_eq!([None, Some(0), Some(1), Some(2)].map(|l| s.choose(3, l, 7, |_| true)), [Some(0), Some(1), Some(2), Some(0)], "in turn");
        s.parts = 0;
        assert_eq!(s.choose(3, None, 7, |_| true), None);
        assert_eq!((s.pace(2), Settings::read(&json!({"speed": 50})).pace(2), Settings::read(&json!({"speed": 50})).pace(0)), (100, 100, 50));
    }
    #[test]
    fn words_that_fit() {
        assert!(fits(ON_AIR, "Tea is ready!") && !fits(ON_AIR, "\u{304a}\u{8336}") && !fits(ON_AIR, &"a".repeat(91)));
        assert!(fits(TOWN_CRIER, "Tea is ready!") && !fits(TOWN_CRIER, &"a".repeat(61)) && fits(7, &"a".repeat(200)));
    }
    #[test]
    fn one_animation_for_a_message_wherever_it_shows() {
        let s = Settings::default();
        let n = film_of("one-for-all", 0, "Hi", &s);
        assert!((0..20).all(|_| film_of("one-for-all", 0, "Hi", &s) == n) && n.is_some_and(|n| n == 1 || n == 2));
        // two asking at the same moment
        for i in 0..200 {
            let id = format!("both-{i}");
            let ask = || film_of(&id, 0, "Hi", &Settings::default());
            let (a, b) = std::thread::scope(|t| { let a = t.spawn(ask); let b = ask(); (a.join().unwrap(), b) });
            assert_eq!(a, b);
        }
    }
    #[test]
    fn the_senders_animation_if_its_allowed_here() {
        let mut s = Settings::default();
        let of = |id: &str| films(|f| f.of.get(id).map(|o| o.0));
        for i in 0..20u8 {
            let id = format!("theirs-{i}");
            same(&id, "message", "Hi", &json!(1 + i % 2), &s);
            assert_eq!(film_of(&id, 0, "Hi", &s), Some(1 + i % 2));
        }
        // not one of a message's, or no number at all: it's chosen here
        for (i, n) in [json!(0), json!(3), json!(300), json!(-1), json!("1"), Value::Null].iter().enumerate() {
            same(&format!("odd-{i}"), "message", "Hi", n, &s);
            assert_eq!(of(&format!("odd-{i}")), None);
        }
        s.dislike[0] = 1;
        same("disliked", "message", "Hi", &json!(1), &s);
        assert_eq!(film_of("disliked", 0, "Hi", &s), Some(2));
        s.often = 0;
        same("never", "message", "Hi", &json!(2), &s);
        assert_eq!(of("never"), Some(None));
    }
}
