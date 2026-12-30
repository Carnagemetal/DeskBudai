//! Intercom in the conversation box: who there is to talk to, what's been said with one of them, and a card that comes
//! while the box is open. The bridge keeps all of it; none of it goes into the chat history or to the AI.

use crate::bubble::{paint, wrap};
use crate::chat::{Zone, fit};
use crate::gfx::{measure, rounded, words};
use crate::json::Json;
use crate::model::Mail;
use crate::skin::R;
use std::sync::Mutex;
use tiny_skia::{FillRule, Pixmap, Stroke, Transform};

#[derive(Clone, PartialEq, Default, Debug)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub last: String,
    pub new: u32,
}
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Line {
    pub id: String,
    pub mine: bool,
    pub kind: String,
    pub text: String,
    pub len: String,
    pub wave: Vec<u8>,
    pub play: bool,
    pub at: String,
}
/// As the bridge last sent it. `open`: whose messages these are, "all" for everyone, "" for nobody.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Intercom {
    pub on: bool,
    pub people: Vec<Person>,
    pub open: String,
    pub msgs: Vec<Line>,
    /// who an announcement goes to; None: a bridge from before that could be chosen
    pub send: Option<SendTo>,
}
/// Send To: what's picked and who that comes to, as the bridge worked it out.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct SendTo {
    pub chips: String,
    pub who: String,
    pub missed: String,
    pub ticks: Vec<Tick>,
}
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Tick {
    pub k: String,
    pub name: String,
    /// its place in `SECTIONS`
    pub section: usize,
    /// 1 ticked, 2 comes with another tick, 0 neither
    pub state: u8,
}
const SECTIONS: [(&str, &str); 5] = [("top", ""), ("places", "Locations"), ("groups", "Groups"), ("bots", "Bots"), ("companions", "Companions")];
impl Intercom {
    pub fn name(&self) -> String {
        if self.open == "all" { "Announce".into() } else { self.people.iter().find(|p| p.id == self.open).map(|p| p.name.clone()).unwrap_or_default() }
    }
    /// What the field says while an announcement is being typed.
    pub fn hint(&self) -> String {
        format!("Announce to {}\u{2026}", self.send.as_ref().map(|s| s.chips.as_str()).filter(|c| !c.is_empty()).unwrap_or("The Whole House"))
    }
}
pub static NOW: Mutex<Intercom> = Mutex::new(Intercom { on: false, people: vec![], open: String::new(), msgs: vec![], send: None });
/// Open the box at this person.
pub static GO: Mutex<Option<String>> = Mutex::new(None);
/// Something to say in passing.
pub static NOTE: Mutex<Option<String>> = Mutex::new(None);

pub fn read(v: &Json) -> Intercom {
    let s = |j: Option<&Json>| j.and_then(|j| j.as_str()).unwrap_or("").to_string();
    let n = |j: Option<&Json>| if let Some(Json::Num(n)) = j { *n as i64 } else { 0 };
    Intercom {
        on: v.bool("on") == Some(true),
        people: v.arr("people").iter().filter_map(|p| if let Json::Arr(p) = p { Some(Person { id: s(p.first()), name: s(p.get(1)), last: s(p.get(2)), new: n(p.get(3)).clamp(0, 999) as u32 }) } else { None }).collect(),
        open: v.str("open").unwrap_or("").into(),
        msgs: v
            .arr("msgs")
            .iter()
            .map(|m| Line {
                id: m.str("id").unwrap_or("").into(),
                mine: m.bool("me") == Some(true),
                kind: m.str("k").unwrap_or("").into(),
                text: m.str("text").unwrap_or("").into(),
                len: m.str("len").unwrap_or("").into(),
                wave: m.arr("wave").iter().take(40).map(|x| n(Some(x)).clamp(0, 100) as u8).collect(),
                play: m.bool("play") == Some(true),
                at: m.str("at").unwrap_or("").into(),
            })
            .collect(),
        send: v.get("send").filter(|s| matches!(s, Json::Obj(_))).map(|d| SendTo {
            chips: d.arr("chips").iter().filter_map(|c| if let Json::Arr(c) = c { c.get(1).and_then(|n| n.as_str()) } else { None }).collect::<Vec<_>>().join(", "),
            who: d.str("who").unwrap_or("").into(),
            missed: d.str("missed").unwrap_or("").into(),
            ticks: SECTIONS
                .iter()
                .enumerate()
                .flat_map(|(section, (key, _))| d.arr(key).iter().map(move |i| Tick { k: i.str("k").unwrap_or("").into(), name: i.str("name").unwrap_or("").into(), section, state: n(i.get("state")).clamp(0, 2) as u8 }))
                .collect(),
        }),
    }
}
/// Tell the bridge.
pub fn tell(what: &str, id: &str, text: &str) {
    crate::net::send(crate::net::Cmd::Raw(serde_json::json!({"t": "intercom", "do": what, "id": id, "text": text}).to_string()));
}
/// Show this one's messages (they come from the bridge), or nobody's.
pub fn open(id: &str) {
    let mut n = NOW.lock().unwrap();
    if n.open != id {
        n.msgs.clear();
    }
    n.open = id.into();
    tell("open", id, "");
}

const CARD: f32 = 57.0;
const GAP: f32 = 8.0;
const TALL: f32 = 20.0;
fn fill(pm: &mut Pixmap, r: &R, round: f32, c: (u8, u8, u8)) {
    if let Some(p) = rounded(r.x, r.y, r.w, r.h, round) {
        pm.fill_path(&p, &paint(c.0, c.1, c.2, 255), FillRule::Winding, Transform::identity(), None);
    }
}
fn triangle(pm: &mut Pixmap, x: f32, y: f32, k: f32) {
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(x, y - 7.0 * k);
    b.line_to(x + 12.0 * k, y);
    b.line_to(x, y + 7.0 * k);
    b.close();
    if let Some(p) = b.finish() {
        pm.fill_path(&p, &paint(244, 245, 250, 255), FillRule::Winding, Transform::identity(), None);
    }
}
/// The bars of a voice note, `w` wide in all.
fn bars(pm: &mut Pixmap, wave: &[u8], x: f32, mid: f32, w: f32, tall: f32, k: f32) {
    let step = w / wave.len().max(1) as f32;
    for (i, v) in wave.iter().enumerate() {
        let h = (tall * *v as f32 / 100.0).max(2.0 * k);
        fill(pm, &R { x: x + i as f32 * step, y: mid - h / 2.0, w: (step - 1.5 * k).max(k), h }, k, (244, 245, 250));
    }
}

pub fn people_tall(d: &Intercom) -> f32 {
    (d.people.len() + 1) as f32 * (CARD + GAP) + 8.0
}
/// Announce, then everyone there is, a card each.
pub fn people(pm: &mut Pixmap, d: &Intercom, mut y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let (ink, dim) = (paint(240, 241, 246, 255), paint(150, 154, 168, 255));
    let w = pm.width() as f32;
    let all = Person { name: "Announce".into(), last: if d.send.is_some() { "Pick places, groups, bots or Companions" } else { "Tell the whole house" }.into(), ..Person::default() };
    for (i, p) in [&all].into_iter().chain(&d.people).enumerate() {
        let c = R { x: 16.0 * k, y, w: w - 32.0 * k, h: CARD * k };
        fill(pm, &c, 14.0 * k, (34, 36, 46));
        let mut room = c.w - 28.0 * k;
        if i == 0 {
            leads_on(pm, &c, k);
            room -= 18.0 * k;
        }
        if p.new > 0 {
            let t = format!("{} New", p.new);
            let pw = measure(&t, true, 12.0 * k) + 20.0 * k;
            fill(pm, &R { x: c.x + c.w - 14.0 * k - pw, y: c.y + 18.0 * k, w: pw, h: 21.0 * k }, 10.5 * k, (84, 58, 217));
            words(&mut pm.as_mut(), &t, true, 12.0 * k, c.x + c.w - 4.0 * k - pw, c.y + 32.5 * k, &ink);
            room -= pw + 8.0 * k;
        }
        words(&mut pm.as_mut(), &fit(&p.name, 14.5 * k, room), true, 14.5 * k, c.x + 14.0 * k, c.y + 25.0 * k, &ink);
        words(&mut pm.as_mut(), &fit(&p.last, 12.5 * k, room), false, 12.5 * k, c.x + 14.0 * k, c.y + 43.0 * k, &dim);
        at.push((c, if i == 0 { Zone::Announce } else { Zone::Person(i - 1) }));
        y += (CARD + GAP) * k;
    }
}

/// The line round a card that opens something, and its arrow.
fn leads_on(pm: &mut Pixmap, c: &R, k: f32) {
    if let Some(p) = rounded(c.x + 0.7 * k, c.y + 0.7 * k, c.w - 1.4 * k, c.h - 1.4 * k, 13.3 * k) {
        pm.stroke_path(&p, &paint(123, 108, 240, 255), &Stroke { width: 1.4 * k, ..Default::default() }, Transform::identity(), None);
    }
    line(pm, &[(c.x + c.w - 21.0 * k, c.y + c.h / 2.0 - 5.5 * k), (c.x + c.w - 15.5 * k, c.y + c.h / 2.0), (c.x + c.w - 21.0 * k, c.y + c.h / 2.0 + 5.5 * k)], k);
}
fn line(pm: &mut Pixmap, l: &[(f32, f32)], k: f32) {
    let mut b = tiny_skia::PathBuilder::new();
    for (i, p) in l.iter().enumerate() {
        if i == 0 { b.move_to(p.0, p.1) } else { b.line_to(p.0, p.1) }
    }
    if let Some(p) = b.finish() {
        let s = Stroke { width: 2.0 * k, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
        pm.stroke_path(&p, &paint(244, 245, 250, 255), &s, Transform::identity(), None);
    }
}

const SMALL: f32 = 12.5;
const NOTE_TALL: f32 = 17.0;
/// Who gets the announcement, in no more than two lines, and who misses it.
fn gets(s: &SendTo, wide: f32) -> Vec<String> {
    let mut l = if s.who.is_empty() { vec!["Nobody will get it.".to_string()] } else { wrap(&format!("{} will get it.", s.who), SMALL, wide) };
    if l.len() > 2 {
        l.truncate(2);
        l[1] = fit(&format!("{}\u{2026}", l[1].trim_end()), SMALL, wide);
    }
    if !s.missed.is_empty() {
        l.push(fit(&s.missed, SMALL, wide));
    }
    l
}
/// How much Send To and who gets it take, over the announcements. `most`: a low box has room for the card only.
pub fn to_tall(d: &Intercom, wide: f32, most: f32) -> f32 {
    let Some(s) = d.send.as_ref().filter(|_| d.open == "all") else { return 0.0 };
    let words = gets(s, wide - 36.0).len() as f32 * NOTE_TALL + 8.0;
    CARD + GAP + if most > 230.0 { words } else { 0.0 }
}
pub fn to_card(pm: &mut Pixmap, d: &Intercom, y: f32, tall: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let Some(s) = d.send.as_ref().filter(|_| tall > 0.0) else { return };
    let (ink, dim) = (paint(240, 241, 246, 255), paint(166, 168, 186, 255));
    let w = pm.width() as f32;
    let c = R { x: 16.0 * k, y, w: w - 32.0 * k, h: CARD * k };
    fill(pm, &c, 14.0 * k, (34, 36, 46));
    leads_on(pm, &c, k);
    let to = if s.chips.is_empty() { "Pick who hears it" } else { &s.chips };
    words(&mut pm.as_mut(), "Send To", false, 12.5 * k, c.x + 14.0 * k, c.y + 23.0 * k, &dim);
    words(&mut pm.as_mut(), &fit(to, 14.5 * k, c.w - 46.0 * k), true, 14.5 * k, c.x + 14.0 * k, c.y + 42.0 * k, &ink);
    at.push((c, Zone::Picks));
    if tall > CARD + GAP {
        for (i, t) in gets(s, w / k - 36.0).iter().enumerate() {
            words(&mut pm.as_mut(), t, false, SMALL * k, 18.0 * k, y + (CARD + 18.0 + i as f32 * NOTE_TALL) * k, &dim);
        }
    }
}

const CHIP: f32 = 29.0;
const CHIP_S: f32 = 13.0;
/// Where each chip and section's name goes, in ordinary pixels, and how far down they reach.
fn laid(s: &SendTo, wide: f32) -> (Vec<(usize, R)>, Vec<(usize, f32)>, f32) {
    let (mut chips, mut heads, mut y) = (vec![], vec![], 0.0);
    for section in 0..SECTIONS.len() {
        let l: Vec<usize> = (0..s.ticks.len()).filter(|i| s.ticks[*i].section == section).collect();
        if l.is_empty() {
            continue;
        }
        if section > 0 {
            heads.push((section, y));
            y += 23.0;
        }
        let mut x = 16.0;
        for i in l {
            let t = &s.ticks[i];
            let w = (measure(&t.name, t.state == 1, CHIP_S) + 26.0 + if t.state == 1 { 15.0 } else { 0.0 }).min(wide - 32.0);
            if x > 16.0 && x + w > wide - 16.0 {
                (x, y) = (16.0, y + CHIP + 7.0);
            }
            chips.push((i, R { x, y, w, h: CHIP }));
            x += w + 7.0;
        }
        y += CHIP + 11.0;
    }
    (chips, heads, y)
}
fn ends(s: &SendTo, wide: f32) -> (Vec<String>, Vec<String>) {
    let who = if s.who.is_empty() { "Nobody yet" } else { &s.who };
    (wrap(who, CHIP_S, wide - 32.0), if s.missed.is_empty() { vec![] } else { wrap(&s.missed, SMALL, wide - 32.0) })
}
pub fn picks_tall(d: &Intercom, wide: f32) -> f32 {
    let Some(s) = &d.send else { return 0.0 };
    let (a, b) = ends(s, wide);
    laid(s, wide).2 + 34.0 + (a.len() + b.len()) as f32 * 19.0 + 14.0
}
/// Send To: everything that can be picked, `y` down.
pub fn picks(pm: &mut Pixmap, d: &Intercom, y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let Some(s) = &d.send else { return };
    let (ink, dim, soft) = (paint(240, 241, 246, 255), paint(166, 168, 186, 255), paint(185, 174, 255, 255));
    let w = pm.width() as f32;
    let (chips, heads, tall) = laid(s, w / k);
    for (n, top) in heads {
        words(&mut pm.as_mut(), SECTIONS[n].1, true, SMALL * k, 16.0 * k, y + (top + 14.0) * k, &soft);
    }
    for (i, r) in chips {
        let (t, c) = (&s.ticks[i], R { x: r.x * k, y: y + r.y * k, w: r.w * k, h: r.h * k });
        fill(pm, &c, c.h / 2.0, [(37, 39, 48), (80, 57, 214), (43, 36, 88)][t.state as usize]);
        if let Some(p) = rounded(c.x, c.y, c.w, c.h, c.h / 2.0) {
            let round = [(58, 61, 75), (123, 108, 240), (143, 126, 240)][t.state as usize];
            pm.stroke_path(&p, &paint(round.0, round.1, round.2, 255), &Stroke { width: 1.2 * k, ..Default::default() }, Transform::identity(), None);
        }
        let on = t.state == 1;
        let x = c.x + if on { 28.0 } else { 13.0 } * k;
        if on {
            let (x, y) = (c.x + 13.0 * k, c.y + c.h / 2.0);
            line(pm, &[(x, y), (x + 3.2 * k, y + 3.4 * k), (x + 9.0 * k, y - 3.6 * k)], k);
        }
        words(&mut pm.as_mut(), &fit(&t.name, CHIP_S * k, c.x + c.w - 11.0 * k - x), on, CHIP_S * k, x, c.y + 19.0 * k, &ink);
        at.push((c, Zone::Tick(i)));
    }
    fill(pm, &R { x: 16.0 * k, y: y + (tall + 2.0) * k, w: w - 32.0 * k, h: k }, 0.0, (58, 61, 75));
    let (who, missed) = ends(s, w / k);
    let mut y = y + (tall + 23.0) * k;
    words(&mut pm.as_mut(), "Who Will Get It", true, CHIP_S * k, 16.0 * k, y, &ink);
    for (l, size, c) in [(&who, CHIP_S, &ink), (&missed, SMALL, &dim)] {
        for t in l {
            y += 19.0 * k;
            words(&mut pm.as_mut(), t, false, size * k, 16.0 * k, y, c);
        }
    }
}

/// A message's lines, and how wide and tall its bubble is, in ordinary pixels.
fn sized(m: &Line, wide: f32) -> (Vec<String>, f32, f32) {
    let small = measure(&m.at, false, 11.5);
    if m.kind == "note" {
        let w = 24.0 + 100.0 + 10.0 + measure(&m.len, false, 14.0);
        return (vec![], w.max(small).min(wide) + 28.0, 57.0);
    }
    let l = wrap(&m.text, 14.5, wide - 28.0);
    let w = l.iter().map(|t| measure(t, false, 14.5)).fold(small, f32::max);
    let tall = l.len() as f32 * TALL + 37.0;
    (l, w + 28.0, tall)
}
fn most(pm_w: f32) -> f32 {
    pm_w * 0.76
}
pub fn talk_tall(d: &Intercom, wide: f32) -> f32 {
    d.msgs.iter().map(|m| sized(m, most(wide)).2 + 10.0).sum::<f32>() + 8.0
}
/// What's been said with one of them, `y` down.
pub fn talk(pm: &mut Pixmap, d: &Intercom, mut y: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let (ink, dim) = (paint(240, 241, 246, 255), paint(166, 168, 186, 255));
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    for (i, m) in d.msgs.iter().enumerate() {
        let (lines, bw, bh) = sized(m, most(w / k));
        let b = R { x: if m.mine { w - (16.0 + bw) * k } else { 16.0 * k }, y, w: bw * k, h: bh * k };
        y += (bh + 10.0) * k;
        if b.y > h || b.y + b.h < 0.0 {
            continue;
        }
        fill(pm, &b, 14.0 * k, if m.mine { (44, 36, 92) } else { (34, 36, 46) });
        let x = b.x + 14.0 * k;
        if m.kind == "note" {
            let mid = b.y + 20.0 * k;
            triangle(pm, x, mid, k);
            bars(pm, &m.wave, x + 20.0 * k, mid, 100.0 * k, 20.0 * k, k);
            words(&mut pm.as_mut(), &m.len, false, 14.0 * k, x + 128.0 * k, mid + 5.0 * k, &ink);
            if m.play {
                at.push((b, Zone::PlayNote(i)));
            }
        }
        for (n, t) in lines.iter().enumerate() {
            words(&mut pm.as_mut(), t, false, 14.5 * k, x, b.y + (24.0 + n as f32 * TALL) * k, &ink);
        }
        words(&mut pm.as_mut(), &m.at, false, 11.5 * k, x, b.y + b.h - 12.0 * k, &dim);
    }
}

/// A card that has come while the box is open, over the top of what's there. Anywhere on one without buttons shuts it.
pub fn card(pm: &mut Pixmap, m: &Mail, top: f32, k: f32, at: &mut Vec<(R, Zone)>) {
    let (ink, soft) = (paint(244, 245, 250, 255), paint(190, 193, 206, 255));
    let w = pm.width() as f32;
    let alert = m.kind == "alert";
    let room = w - 60.0 * k;
    let big = if m.kind == "pair" { 26.0 } else { 15.0 };
    let mut lines = if m.text.is_empty() { vec![] } else { wrap(&m.text, big, room / k) };
    if lines.len() > 5 {
        lines.truncate(5);
        lines[4] = format!("{}\u{2026}", lines[4].trim_end());
    }
    let step = big * 1.4;
    let mut tall = 34.0 + lines.len() as f32 * step + 8.0;
    if !m.wave.is_empty() {
        tall += 34.0;
    }
    if !m.sub.is_empty() {
        tall += 20.0;
    }
    if !m.btn.is_empty() {
        tall += 46.0;
    }
    let c = R { x: 14.0 * k, y: top + 10.0 * k, w: w - 28.0 * k, h: tall * k };
    fill(pm, &c, 16.0 * k, (40, 42, 54));
    if let Some(p) = rounded(c.x, c.y, c.w, c.h, 16.0 * k) {
        pm.stroke_path(&p, &if alert { paint(255, 174, 33, 255) } else { paint(84, 58, 217, 255) }, &Stroke { width: 1.4 * k, ..Default::default() }, Transform::identity(), None);
    }
    let x = c.x + 16.0 * k;
    words(&mut pm.as_mut(), &fit(&m.head, 12.0 * k, room - 10.0 * k), true, 12.0 * k, x, c.y + 23.0 * k, &paint(185, 163, 255, 255));
    let mut y = 34.0;
    for t in &lines {
        words(&mut pm.as_mut(), t, m.kind == "pair", big * k, x, c.y + (y + big) * k, &ink);
        y += step;
    }
    if !m.wave.is_empty() {
        bars(pm, &m.wave, x, c.y + (y + 15.0) * k, room.min(220.0 * k), 24.0 * k, k);
        y += 34.0;
    }
    if !m.sub.is_empty() {
        words(&mut pm.as_mut(), &fit(&m.sub, 12.5 * k, room), false, 12.5 * k, x, c.y + (y + 12.0) * k, &soft);
        y += 20.0;
    }
    let s = 13.0 * k;
    let mut bx = x;
    for (i, (_, t)) in m.btn.iter().enumerate() {
        let b = R { x: bx, y: c.y + (y + 6.0) * k, w: measure(t, false, s) + 24.0 * k, h: 30.0 * k };
        fill(pm, &b, 15.0 * k, if i == 0 { (84, 58, 217) } else { (62, 65, 80) });
        words(&mut pm.as_mut(), t, false, s, b.x + 12.0 * k, b.y + 19.5 * k, &ink);
        bx += b.w + 8.0 * k;
        at.push((b, Zone::MailTap(i)));
    }
    at.push((c, if m.btn.is_empty() { Zone::MailShut } else { Zone::Body }));
}
