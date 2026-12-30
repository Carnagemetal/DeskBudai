//! What the desktop DeskBudai remembers: its size and place, and the settings the board keeps in flash.

use serde_json::{Value, json};
use std::path::Path;

#[derive(Clone, PartialEq, Debug)]
pub struct Prefs {
    /// top-left corner on the desktop, once it has been somewhere
    pub pos: Option<(i32, i32)>,
    /// the screen's side in ordinary (100%) pixels
    pub size: u16,
    pub on_top: bool,
    /// listen out for the wake word on the PC's microphone. Off until asked for: it keeps the
    /// microphone on, and a board on the same desk would hear the same words.
    pub wake: bool,
    /// 0..=100
    pub volume: u8,
    pub brightness: u8,
    /// 0 classic, 1 mecha, 2 flow
    pub theme: u8,
    /// 0xRRGGBB, or None for the face style's own
    pub eye: Option<u32>,
    /// its eyes stand straight up when they rest, instead of leaning
    pub upright: bool,
    pub cues: bool,
    pub motion: bool,
    /// show the board's answers here too
    pub follow: bool,
    /// a face style and eye colour of its own, instead of the board's
    pub own_look: bool,
    /// where it listens: "" the PC's usual microphone, "bot" the board's, else a PC microphone by name
    pub mic: String,
    /// noise cancelling on this PC's microphone, and how much (0 to 100)
    pub noise: bool,
    pub noise_strength: u8,
    /// how readily the microphone takes a sound for speech (0 to 100)
    pub sens: u8,
    /// stay out of sight until the wake word is said
    pub tuck: bool,
    /// a fine line and a soft shadow round it, so it stands out from what's behind
    pub edge: bool,
    /// now and then its eyes follow the mouse pointer; every few minutes it plays
    pub follow_pointer: bool,
    pub playful: bool,
    /// the conversation box's size in ordinary pixels
    pub chat: (u16, u16),
    /// the conversation box's animations: which, how often and their manners
    pub anim: crate::acts::Settings,
    /// how it starts up and shuts down
    pub show: crate::face::shows::Settings,
    /// the side bar of chats is open beside it
    pub side_bar: bool,
    /// its task group has Only Project Animations (told by the bridge)
    pub calm: bool,
    /// where the stickies are on the desktop: (which one, its top left corner), the last one moved at the end
    pub stickies: Vec<(u64, i32, i32)>,
}

pub const SIZES: [(u16, &str); 4] = [(200, "Small"), (280, "Medium"), (360, "Large"), (480, "Full size")];

const MOST_PLACES: usize = 300;

/// How it starts up and shuts down, from the saved file and into it.
fn show_from(v: &Value) -> crate::face::shows::Settings {
    let mut s = crate::face::shows::Settings::default();
    for k in crate::face::shows::KEYS {
        if let Some(n) = v[k].as_i64().or_else(|| v[k].as_bool().map(i64::from)) {
            s.set(k, n);
        }
    }
    s.last = v["last"].as_u64().map_or(s.last, |n| n.min(s.last as u64) as u8);
    s
}
fn show_json(s: &crate::face::shows::Settings) -> Value {
    let mut v = json!({"last": s.last});
    for k in crate::face::shows::KEYS {
        let n = s.get(k);
        v[k] = if matches!(k, "chance" | "speed" | "pick" | "like" | "dislike") { json!(n) } else { json!(n != 0) };
    }
    v
}

impl Default for Prefs {
    fn default() -> Self {
        Self { pos: None, size: 280, on_top: true, wake: false, volume: 100, brightness: 100, theme: 2, eye: None, upright: false, cues: true, motion: true, follow: true, own_look: false, mic: String::new(), noise: false, noise_strength: 100, sens: 50, tuck: false, edge: true, follow_pointer: true, playful: true, chat: (400, 580), anim: Default::default(), show: Default::default(), side_bar: false, calm: false, stickies: vec![] }
    }
}

impl Prefs {
    pub fn from_json(v: &Value) -> Prefs {
        let d = Prefs::default();
        let n = |k: &str, lo: i64, hi: i64, or: i64| v[k].as_i64().unwrap_or(or).clamp(lo, hi);
        let b = |k: &str, or: bool| v[k].as_bool().unwrap_or(or);
        let at = |v: &Value| v.as_i64().map(|x| x.clamp(-100_000, 100_000) as i32);
        Prefs {
            pos: at(&v["x"]).zip(at(&v["y"])),
            size: n("size", 160, 720, d.size as i64) as u16,
            on_top: b("on_top", d.on_top),
            wake: b("wake", d.wake),
            volume: n("volume", 0, 100, 100) as u8,
            brightness: n("brightness", 10, 100, 100) as u8,
            theme: n("theme", 0, 2, 2) as u8,
            eye: v["eye"].as_i64().filter(|e| (0..=0xFF_FFFF).contains(e)).map(|e| e as u32),
            upright: b("upright", false),
            cues: b("cues", d.cues),
            motion: b("motion", d.motion),
            follow: b("follow", d.follow),
            own_look: b("own_look", d.own_look),
            mic: v["mic"].as_str().unwrap_or("").chars().take(200).collect(),
            noise: b("noise", d.noise),
            noise_strength: n("noise_strength", 0, 100, 100) as u8,
            sens: n("sens", 0, 100, 50) as u8,
            tuck: b("tuck", d.tuck),
            edge: b("edge", d.edge),
            follow_pointer: b("follow_pointer", true),
            playful: b("playful", true),
            chat: (n("chat_w", 320, 1000, 400) as u16, n("chat_h", 380, 1600, 580) as u16),
            anim: crate::acts::Settings::from_json(&v["anim"]),
            show: show_from(&v["show"]),
            side_bar: b("side_bar", false),
            calm: b("calm", false),
            stickies: v["stickies"].as_array().into_iter().flatten().take(MOST_PLACES).filter_map(|s| Some((s[0].as_u64()?, at(&s[1])?, at(&s[2])?))).collect(),
        }
    }
    pub fn to_json(&self) -> Value {
        json!({
            "x": self.pos.map(|p| p.0), "y": self.pos.map(|p| p.1), "size": self.size, "on_top": self.on_top, "wake": self.wake,
            "volume": self.volume, "brightness": self.brightness, "theme": self.theme, "eye": self.eye, "upright": self.upright, "cues": self.cues, "motion": self.motion, "follow": self.follow, "own_look": self.own_look,
            "mic": self.mic, "noise": self.noise, "noise_strength": self.noise_strength, "sens": self.sens, "tuck": self.tuck, "edge": self.edge, "follow_pointer": self.follow_pointer, "playful": self.playful, "chat_w": self.chat.0, "chat_h": self.chat.1, "side_bar": self.side_bar, "anim": self.anim.to_json(), "show": show_json(&self.show),
            "calm": self.calm, "stickies": self.stickies,
        })
    }
    pub fn sticky(&self, id: u64) -> Option<(i32, i32)> {
        self.stickies.iter().find(|s| s.0 == id).map(|s| (s.1, s.2))
    }
    /// Remember where a sticky is. One that's closed keeps its place, for when it's back.
    pub fn put_sticky(&mut self, id: u64, (x, y): (i32, i32)) {
        self.stickies.retain(|s| s.0 != id);
        self.stickies.push((id, x, y));
        let extra = self.stickies.len().saturating_sub(MOST_PLACES);
        self.stickies.drain(..extra);
    }
    /// The last saved settings; the usual ones if there are none or the file is damaged.
    pub fn load(p: &Path) -> Prefs {
        std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(|v| Prefs::from_json(&v)).unwrap_or_default()
    }
    pub fn save(&self, p: &Path) {
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, serde_json::to_string_pretty(&self.to_json()).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(&tmp, p);
        }
    }
}
