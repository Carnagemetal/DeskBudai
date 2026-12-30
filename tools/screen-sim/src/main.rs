//! The bot's screens on the PC. The firmware's drawing code (ui.rs, face.rs, model.rs) is compiled
//! here unchanged; only the few things it asks of the chip are stood in for: the clock, the network
//! settings and the PSRAM allocator. Every page, the face's moods and a few situations (a reply in
//! Japanese, a timer, now playing, offline) are drawn with made-up data and saved in out/, plus a
//! contact sheet of everything and an animated GIF of the face. Drawing times are printed too: the
//! PC is far faster than the bot, so they only compare one screen with another.
//!
//!   cd tools/screen-sim && cargo run --release

#![allow(dead_code, unused_imports, clippy::all)]
extern crate alloc;

#[allow(dead_code)]
#[path = "../../../deskbot-fw/src/json.rs"]
mod json;
#[path = "../../../deskbot-fw/src/model.rs"]
mod model;
#[path = "../../../deskbot-fw/src/face.rs"]
mod face;
#[path = "../../../deskbot-fw/src/gfx.rs"]
mod gfx;
#[path = "../../../deskbot-fw/src/ui.rs"]
mod ui;

/// What ui.rs asks of the network side: the clock, a time format and the PC's address.
mod net {
    pub use crate::model::*;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    pub static NOW: AtomicU64 = AtomicU64::new(0);
    pub fn ms() -> u64 {
        NOW.load(Relaxed)
    }
    pub fn mmss(secs: u32) -> String {
        let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
        if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
    }
    pub struct NetCfg {
        pub ip: [u8; 4],
        pub port: u16,
    }
    pub fn net_cfg() -> (NetCfg, u32) {
        (NetCfg { ip: [192, 168, 1, 20], port: 8765 }, 0)
    }
}

use model::*;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;

const W: usize = 480;

/// The screen: what the firmware blits lands here.
struct Screen {
    px: Vec<u16>,
}
impl face::Canvas for Screen {
    fn blit(&mut self, x: u16, y: u16, w: u16, h: u16, data: &[u8]) {
        for r in 0..h as usize {
            for c in 0..w as usize {
                let i = (r * w as usize + c) * 2;
                if i + 1 >= data.len() {
                    return;
                }
                let (xx, yy) = (x as usize + c, y as usize + r);
                if xx < W && yy < W {
                    self.px[yy * W + xx] = u16::from_be_bytes([data[i], data[i + 1]]);
                }
            }
        }
    }
}
impl Screen {
    fn new() -> Self {
        Screen { px: vec![0; W * W] }
    }
    fn rgb(&self) -> image::RgbImage {
        image::RgbImage::from_fn(W as u32, W as u32, |x, y| {
            let v = self.px[y as usize * W + x as usize];
            let (r, g, b) = ((v >> 11) & 31, (v >> 5) & 63, v & 31);
            image::Rgb([(r * 255 / 31) as u8, (g * 255 / 63) as u8, (b * 255 / 31) as u8])
        })
    }
}

fn button(id: &str, label: &str, icon: &str) -> Button {
    Button { id: id.into(), label: label.into(), icon: icon.into(), confirm: false, is_folder: false, folder: vec![], keys: String::new() }
}

/// A bot with plenty to show: online, PC stats, AI usage, sessions, button pages, its own stats.
fn shared(now: u64) -> Shared {
    let mut s = Shared::new();
    s.link = Link::Online;
    s.net_set_up = true;
    s.ip = Some([192, 168, 1, 27]);
    s.stats = Stats { cpu: Some(23), ram: Some(61), disk: Some(48), down: Some(1240), up: Some(96), cpu_temp: Some(54), gpu: Some(12), gpu_temp: Some(41), vram: Some(18) };
    s.stats_at = Some(now);
    s.usage = Some(Usage { h5: Some(42), wk: Some(18), h5_reset: 2 * 3600 + 14 * 60, wk_reset: 4 * 86400, at: now });
    s.usage_info = UsageInfo { plat: "Claude".into(), model: "sonnet".into(), effort: "default".into(), api: false, plan: "Pro".into(), h5_at: "14:00".into(), wk_at: "Mon 09:00".into(), tok_h5: 9_200, tok_wk: 61_000, known: true };
    s.ai_name = "Claude".into();
    s.wake_enabled = true;
    s.cc = vec![
        CcSession { name: "deskbot-bridge".into(), state: CcState::Waiting, tool: "Bash".into(), msg: "Allow cargo build --release?".into(), since: now.saturating_sub(40_000) },
        CcSession { name: "claude.ai".into(), state: CcState::Working, tool: "".into(), msg: "Writing the changelog".into(), since: now.saturating_sub(95_000) },
    ];
    let mut folder = button("f0", "Timers", "timer");
    folder.is_folder = true;
    folder.folder = vec![button("t5", "5 min", "timer"), button("t10", "10 min", "timer"), button("t25", "Focus 25", "timer")];
    s.pages = vec![
        Page { title: "Media".into(), buttons: vec![button("a", "Play / pause", "play"), button("b", "Next", "next"), button("c", "Previous", "prev"), button("d", "Mute", "mute"), button("e", "Volume up", "vol+"), folder] },
        Page { title: "Work".into(), buttons: vec![button("g", "Teams mute", "mic"), button("h", "Lock PC", "lock"), button("i", "Screenshot", "snip"), button("j", "Calculator", "sum")] },
    ];
    s.sys = SysStats {
        fps: 30, cpu: 41, input_us: 900, draw_us: 9_500, send_us: 21_000,
 parts_us: [0; 6], ram_used: 190_000, ram_size: 314_000,
        psram_used: 420_000, psram_size: 7_400_000, psram_chip: 8_388_608, psram_screens: 921_600, flash_size: 16_777_216,
        slot: "ota_0", slot_size: 4_194_304, image_size: 1_120_000, temp_x10: Some(612), rssi: Some(-57), power: None, known: true,
    };
    s.layout = ["face", "stats", "system", "usage", "code", "p0", "p1", "music", "settings"].iter().map(|x| x.to_string()).collect();
    s.layout_n = 1;
    s.ver = 1;
    s
}

struct Sim {
    ui: ui::Ui,
    face: face::Face,
    on_face: bool,
    screen: Screen,
    now: u64,
    s: Shared,
    sheet: Vec<(String, image::RgbImage)>,
    times: Vec<(String, f64)>,
}

impl Sim {
    fn tick(&mut self, ms: u64) {
        self.now += ms;
        net::NOW.store(self.now, Relaxed);
    }
    /// Go to a page as the app does ("show this page"), let the slide finish, then save it.
    fn page(&mut self, id: &str, name: &str) {
        self.s.show = id.into();
        self.s.show_n += 1;
        self.s.ver += 1;
        self.settle();
        self.save(name);
    }
    /// Run the screen for about a second (the slide and any fades), timing each draw.
    fn settle(&mut self) {
        for _ in 0..60 {
            self.tick(16);
            let _ = self.ui.update(self.now, None, &self.s);
            // as in the firmware: the face page is drawn by the face, everything else by the pages
            let on_face = self.ui.showing_face();
            if on_face {
                if !self.on_face {
                    self.screen.px.fill(0);
                    self.face.screen_cleared();
                    self.ui.bar_needs_redraw();
                }
                self.face.frame(&mut self.screen, self.now, None);
                self.ui.render_bar_over_face(&mut self.screen, &self.s, self.now);
            } else if self.ui.needs_draw(&self.s, self.now) {
                self.ui.render(&mut self.screen, &self.s, self.now);
            }
            self.on_face = on_face;
        }
    }
    fn save(&mut self, name: &str) {
        // time one full redraw of what's showing
        if !self.on_face {
            self.ui.invalidate();
            let t = Instant::now();
            self.ui.render(&mut self.screen, &self.s, self.now);
            self.times.push((name.into(), t.elapsed().as_secs_f64() * 1000.0));
        }
        let img = self.screen.rgb();
        img.save(format!("out/{name}.png")).expect("save");
        self.sheet.push((name.into(), img));
    }
}

/// The task group's border and pill over the face, put together as main.rs does.
fn marks(sim: &mut Sim) {
    let mark = |st, now: &str, n, rgb| Some(std::sync::Arc::new(Mark { name: "Coding".into(), rgb, border: true, words: MarkWords::NowAndThen, st, now: now.into(), n, pulse: true, glance: true, shake: true, quiet: false }));
    sim.s = shared(sim.now);
    sim.s.cc.clear();
    sim.page("face", "mark-0-none");
    for (name, st, now, n, rgb) in [
        ("mark-1-name", MarkSt::Nothing, "", 0, 0x8B74FF), ("mark-2-working", MarkSt::Working, "Editing ui.rs", 0, 0x8B74FF), ("mark-3-needs-you", MarkSt::Needs, "Needs You", 1, 0x8B74FF),
        ("mark-4-done", MarkSt::Done, "Job Done", 2, 0x8B74FF), ("mark-5-later", MarkSt::Nothing, "", 0, 0x50D2D7),
    ] {
        sim.s.mark = mark(st, now, n, rgb);
        sim.screen.px.fill(0);
        sim.face.screen_cleared();
        sim.ui.sign_needs_redraw();
        let (mut hits, mut took, mut most) = (0, 0f64, 0f64);
        for i in 0..if name == "mark-5-later" { 500 } else { 64 } {
            sim.tick(16);
            sim.ui.mark(&sim.s, &mut sim.face, sim.now, None);
            let _ = sim.ui.update(sim.now, None, &sim.s);
            let bar = !sim.ui.mark_pill(&sim.s, sim.now);
            let (top, low) = sim.ui.mark_rows(&sim.s, sim.now, bar).unwrap();
            if sim.face.top_reserved != top {
                sim.screen.px[..80 * W].fill(0);
                sim.ui.sign_needs_redraw();
            }
            (sim.face.top_reserved, sim.face.bottom_reserved) = (top, low);
            let edge = sim.ui.mark_edge(&sim.s, sim.now);
            sim.ui.set_edge(edge);
            sim.face.frame(&mut sim.screen, sim.now, None);
            let hit = sim.ui.mark_hit(std::mem::take(&mut sim.face.brushed));
            hits += hit as u32;
            if hit || i % 5 == 0 {
                let t = Instant::now();
                sim.ui.render_mark_over_face(&mut sim.screen, &sim.s, sim.now, bar, 480, false);
                let t = t.elapsed().as_secs_f64() * 1000.0;
                (took, most) = (took + t, most.max(t));
            }
        }
        println!("{name}: the border was brushed {hits} times, {took:.2} ms in all, {most:.2} at most");
        // all the way round, and nothing of it in the middle
        let lit = |x: usize, y: usize| sim.screen.px[y * W + x] != 0;
        assert!((2..478).all(|i| i < 80 || i > 400 || (lit(3, i) && lit(476, i) && lit(i, 3) && lit(i, 476))), "{name}: the border is broken");
        assert!((90..430).all(|y| !lit(10, y) && !lit(469, y)), "{name}: something is left at the sides");
        let img = sim.screen.rgb();
        img.save(format!("out/{name}.png")).expect("save");
        sim.sheet.push((name.into(), img));
    }
    sim.s.mark = None;
    (sim.face.top_reserved, sim.face.bottom_reserved) = (0, 0);
}

fn face_shots(sheet: &mut Vec<(String, image::RgbImage)>, times: &mut Vec<(String, f64)>) {
    use face::Mood;
    let moods = [
        (Mood::Neutral, "neutral"), (Mood::Happy, "happy"), (Mood::Wow, "wow"), (Mood::Angry, "angry"), (Mood::Sad, "sad"),
        (Mood::Sleepy, "sleepy"), (Mood::Love, "love"), (Mood::Laugh, "laugh"), (Mood::Curious, "curious"), (Mood::Wink, "wink"),
        (Mood::Yawn, "yawn"), (Mood::Dizzy, "dizzy"),
    ];
    let mut f = face::Face::new(12345);
    f.set_theme(face::Theme::Flow);
    let mut scr = Screen::new();
    let mut now = 0u64;
    let mut total = 0f64;
    let mut n = 0;
    for _ in 0..90 {
        now += 33;
        f.frame(&mut scr, now, None);
    }
    for (m, name) in moods {
        f.react(m, now, 3000);
        for _ in 0..25 {
            now += 33;
            let t = Instant::now();
            f.frame(&mut scr, now, None);
            total += t.elapsed().as_secs_f64() * 1000.0;
            n += 1;
        }
        let img = scr.rgb();
        img.save(format!("out/face-{name}.png")).expect("save");
        sheet.push((format!("face: {name}"), img));
        for _ in 0..80 {
            now += 33;
            f.frame(&mut scr, now, None);
        }
    }
    // listening and thinking
    f.listening(true, 1800);
    for _ in 0..20 {
        now += 33;
        f.frame(&mut scr, now, None);
    }
    let img = scr.rgb();
    img.save("out/face-listening.png").unwrap();
    sheet.push(("face: listening".into(), img));
    f.listening(false, 0);
    f.thinking(true);
    for _ in 0..20 {
        now += 33;
        f.frame(&mut scr, now, None);
    }
    let img = scr.rgb();
    img.save("out/face-thinking.png").unwrap();
    sheet.push(("face: thinking".into(), img));
    times.push(("face frame (average)".into(), total / n as f64));

    // an animated GIF of the face left alone for 12 s (blinks, glances, idle moods), at half size
    let mut f = face::Face::new(777);
    f.set_theme(face::Theme::Flow);
    let mut scr = Screen::new();
    let file = std::fs::File::create("out/face-idle.gif").unwrap();
    let mut enc = image::codecs::gif::GifEncoder::new_with_speed(file, 10);
    enc.set_repeat(image::codecs::gif::Repeat::Infinite).unwrap();
    let mut now = 0u64;
    for i in 0..360 {
        now += 33;
        f.frame(&mut scr, now, None);
        if i % 2 == 0 {
            let small = image::imageops::resize(&scr.rgb(), 240, 240, image::imageops::FilterType::Triangle);
            let rgba = image::DynamicImage::ImageRgb8(small).to_rgba8();
            enc.encode_frame(image::Frame::from_parts(rgba, 0, 0, image::Delay::from_numer_denom_ms(66, 1))).unwrap();
        }
    }
}

/// All the pictures on one sheet, 4 across, with gaps (names are in the file names).
fn contact_sheet(sheet: &[(String, image::RgbImage)]) {
    let cols = 4usize;
    let cell = 250u32;
    let rows = sheet.len().div_ceil(cols) as u32;
    let mut out = image::RgbImage::from_pixel(cols as u32 * cell + 10, rows * cell + 10, image::Rgb([40, 40, 40]));
    for (i, (_, img)) in sheet.iter().enumerate() {
        let small = image::imageops::resize(img, 240, 240, image::imageops::FilterType::Triangle);
        let (x, y) = ((i % cols) as u32 * cell + 10, (i / cols) as u32 * cell + 10);
        image::imageops::overlay(&mut out, &small, x as i64, y as i64);
    }
    out.save("out/all-screens.png").unwrap();
}

/// Knocking on the glass, as the bot draws it: `KNOCK=folder cargo run --release` saves films of it there (raw RGB
/// 480x480, 60 a second), at the same times as the companion's (desktop/src/tests.rs, `knocking`).
fn knock_films(dir: &str) {
    for (name, theme) in [("flow", face::Theme::Flow), ("mecha", face::Theme::Mecha)] {
        let (mut u, mut f, mut scr, mut out) = (ui::Ui::new(), face::Face::new(7), Screen::new(), vec![]);
        f.set_theme(theme);
        f.top_reserved = ui::BAR_ROWS;
        let mut s = shared(0);
        (s.cc, s.usage) = (vec![], None);
        let (mut slowest, mut usual, mut drawn) = (0f64, 0f64, 0);
        for i in 0..900u64 {
            let now = 1000 + i * 50 / 3;
            net::NOW.store(now, Relaxed);
            if i == 90 || i == 480 {
                s.knock = (i == 480, "Send the invoice".into(), if i == 480 { "Due now" } else { "Due in 30 minutes" }.into());
                s.knock_n += 1;
            }
            let _ = u.update(now, None, &s);
            u.knock(&s, &mut f, false, true, now);
            let words = f.knock_words(now);
            let rows = if words.is_some() { 480 - ui::KNOCK_Y } else { 0 };
            if f.bottom_reserved != rows {
                scr.px[(480 * 480 - 480 * rows.max(f.bottom_reserved) as usize)..].fill(0);
                f.bottom_reserved = rows;
                f.screen_cleared();
            }
            let t = Instant::now();
            f.frame(&mut scr, now, (420..426).contains(&i).then_some((240, 240)));
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            if i < 90 { usual += ms / 90.0 } else if f.knocking() && words.is_none() { (slowest, drawn) = (slowest + ms, drawn + 1) }
            if let Some(up) = words {
                u.render_knock_over_face(&mut scr, up);
            }
            u.render_bar_over_face(&mut scr, &s, now);
            if i >= 90 {
                out.extend_from_slice(&scr.rgb());
            }
        }
        println!("{name}: a picture takes {:.2} ms knocking, {usual:.2} ms otherwise", slowest / drawn as f64);
        std::fs::write(format!("{dir}/{name}-bot.rgb"), out).expect("save");
    }
}

/// An update coming in and then being shown off, as the bot draws it, in each of the three ways: `UPGRADE=folder cargo run
/// --release` saves films of it there (raw RGB 480x480, 30 a second) and says how long the pictures take to draw. What's
/// in between is the restart: a dark screen.
fn upgrade_films(dir: &str) {
    for (name, theme) in [("flow", face::Theme::Flow), ("mecha", face::Theme::Mecha), ("classic", face::Theme::Classic)] {
        for style in 1..=3u8 {
            let (mut f, mut scr, mut out) = (face::Face::new(7), Screen::new(), vec![]);
            f.set_theme(theme);
            f.about("DeskBudai", [0, 8, 2]);
            let mut now = 1000u64;
            let mut heard = String::new();
            for _ in 0..60 {
                now += 33;
                f.frame(&mut scr, now, None);
            }
            // (as the mock-ups had it come in: in fits and starts)
            let come = |t: f32| {
                let k = [(0.0, 0.0), (0.5, 9.0), (1.0, 24.0), (1.4, 27.0), (2.1, 52.0), (2.6, 58.0), (3.2, 81.0), (3.6, 86.0), (4.1, 100.0f32)];
                let t = t * 4.1 / 6.0;
                k.windows(2).find(|w| t < w[1].0).map_or(100.0, |w| w[0].1 + (w[1].1 - w[0].1) * (t - w[0].0) / (w[1].0 - w[0].0)) as u8
            };
            let start = now;
            let mut coming = vec![];
            for i in 0..192u64 {
                now = start + i * 100 / 3;
                f.coming(now, style, Some(come(i as f32 / 30.0)));
                if let Some(n) = f.coming_sound(now, 0) {
                    heard += &format!("{} {n}\n", now - start);
                }
                let t = Instant::now();
                f.frame(&mut scr, now, None);
                coming.push(t.elapsed().as_secs_f64() * 1000.0);
                out.extend_from_slice(&scr.rgb());
            }
            std::fs::write(format!("{dir}/{name}-{style}.heard"), heard).expect("save");
            // it's restarted: some seconds with its usual face, which the film leaves out
            let (mut f, mut dark) = (face::Face::new(7), Screen::new());
            f.set_theme(theme);
            out.extend(std::iter::repeat_n(0u8, 480 * 480 * 3 * 21));
            let mut usual = vec![];
            for _ in 0..240 {
                now += 17;
                let t = Instant::now();
                f.frame(&mut dark, now, None);
                usual.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            f.about("DeskBudai", [0, 8, 2]);
            assert!(f.updated(now, [0, 9, 0], style));
            let (start, mut after, mut sent, mut i) = (now, vec![], 0u64, 0u64);
            while f.showing_off() || i % 60 != 0 {
                now = start + i * 50 / 3;
                f.bytes_sent = 0;
                let t = Instant::now();
                f.frame(&mut dark, now, None);
                if f.showing_off() {
                    after.push(t.elapsed().as_secs_f64() * 1000.0);
                    sent += f.bytes_sent as u64;
                }
                if i % 2 == 0 {
                    out.extend_from_slice(&dark.rgb());
                }
                i += 1;
            }
            let of = |v: &[f64]| (v.iter().sum::<f64>() / v.len() as f64, v.iter().copied().fold(0.0, f64::max));
            // (the slowest twentieth left out: that's the PC busy with something else)
            let most = |v: &[f64]| { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); v[v.len() * 95 / 100] };
            let (c, a, u) = (of(&coming), of(&after), of(&usual));
            println!("{name} {style}: usual {:.3} ms; coming in {:.3} ({:.1}x, most {:.1}x); after {:.3} ({:.1}x, most {:.1}x), {} KB a picture", u.0, c.0, c.0 / u.0, most(&coming) / u.0, a.0, a.0 / u.0, most(&after) / u.0, sent / after.len() as u64 / 1024);
            std::fs::write(format!("{dir}/{name}-{style}.rgb"), out).expect("save");
        }
    }
}

/// Keyboard Mode's screens, saved in this folder: KEYBOARD=dir cargo run --release
fn keyboard_shots(dir: &str) {
    let mut s = shared(1000);
    let key = |mut b: Button| { b.keys = "k0106".into(); b };
    s.pages = vec![
        Page { title: "Media".into(), buttons: [("a", "Play / pause", "play"), ("b", "Next", "next"), ("c", "Previous", "prev"), ("d", "Mute", "mute"), ("e", "Volume up", "vol+"), ("f", "Volume down", "vol-")].map(|(i, l, c)| key(button(i, l, c))).to_vec() },
        Page { title: "Work".into(), buttons: vec![key(button("g", "Copy", "clip")), key(button("h", "Lock PC", "lock")), button("i", "Timer 5 min", "timer"), button("j", "New chat", "new"), button("k", "Calculator", "sum"), button("l", "Teams mute", "mic")] },
    ];
    let mut sim = Sim { ui: ui::Ui::new(), face: face::Face::new(1), on_face: false, screen: Screen::new(), now: 1000, s, sheet: vec![], times: vec![] };
    sim.ui.set_settings(ui::SettingsView { volume: 60, brightness: 75, wake_word: true, saved: true });
    let mut shot = |sim: &mut Sim, away: Away, page: &str, tap: Option<(u16, u16)>, name: &str| {
        sim.s.away = away;
        sim.s.link = if away == Away::On { Link::NoWifi } else { Link::Online };
        sim.s.layout_n += 1;
        (sim.s.show, sim.s.show_n, sim.s.ver) = (page.into(), sim.s.show_n + 1, sim.s.ver + 1);
        sim.settle();
        for i in 0..30 {
            sim.tick(16);
            let _ = sim.ui.update(sim.now, tap.filter(|_| i < 8), &sim.s);
        }
        sim.settle();
        if !sim.on_face {
            sim.ui.invalidate();
            sim.ui.render(&mut sim.screen, &sim.s, sim.now);
        }
        sim.screen.rgb().save(format!("{dir}/{name}.png")).expect("save");
    };
    shot(&mut sim, Away::Allowed, "settings", None, "1 settings");
    shot(&mut sim, Away::Allowed, "settings", Some((240, 416)), "2 asks");
    shot(&mut sim, Away::On, "p0", None, "3 media");
    shot(&mut sim, Away::On, "p1", None, "4 work");
    shot(&mut sim, Away::On, "p1", Some((158, 258)), "5 needs your pc");
    shot(&mut sim, Away::On, "settings", None, "6 back");
    shot(&mut sim, Away::On, "face", None, "7 face");
}

/// Intercom's cards, saved in this folder: INTERCOM=dir cargo run --release
fn intercom_shots(dir: &str) {
    let mut sim = Sim { ui: ui::Ui::new(), face: face::Face::new(1), on_face: false, screen: Screen::new(), now: 1000, s: shared(1000), sheet: vec![], times: vec![] };
    let wave = vec![20, 40, 70, 100, 60, 30, 50, 80, 40, 20, 30, 60, 90];
    let cards: [(&str, &str, &str, &str, &[(&str, &str)]); 9] = [
        ("pair", "SAM WANTS TO PAIR", "482 913", "Same number on their screen?", &[("pok", "OK"), ("pno", "No")]),
        ("announce", "ANNOUNCEMENT \u{b7} SAM", "Dinner\u{2019}s ready", "", &[]),
        ("message", "MESSAGE FROM SAM", "Can you put the oven on?", "", &[("reply", "Reply"), ("done", "Done")]),
        ("say", "REPLY TO SAM", "Pick one, or say it", "", &[("r0", "OK"), ("r1", "On My Way"), ("r2", "Busy"), ("rec", "Voice Note")]),
        ("rec", "RECORDING FOR SAM", "", "", &[("send", "Send"), ("cancel", "Cancel")]),
        ("note", "VOICE NOTE FROM SAM \u{b7} 0:12", "", "", &[("play", "Play"), ("later", "Later")]),
        ("alert", "ALERT FROM SAM", "Please come downstairs", "", &[("way", "On My Way"), ("dismiss", "Dismiss")]),
        ("away", "ALEX IS NOT THERE", "I\u{2019}ll give it to them when they\u{2019}re back", "", &[("fine", "OK"), ("back", "Take It Back")]),
        ("alert", "RISK", "An unknown device tried to connect. It was blocked.", "Check the app on your PC.", &[("disconnect", "Disconnect Everything"), ("riskok", "OK, I'll Check")]),
    ];
    sim.settle();
    for (i, (kind, head, text, sub, btn)) in cards.into_iter().enumerate() {
        sim.s.mail = model::Mail { n: i as u32 + 1, kind: kind.into(), head: head.into(), text: text.into(), sub: sub.into(), wave: if kind == "note" { wave.clone() } else { vec![] }, btn: btn.iter().map(|b| (b.0.into(), b.1.into())).collect(), max: 30, ..Default::default() };
        sim.s.ver += 1;
        for t in 0..60 {
            sim.tick(16);
            sim.ui.mic_level = 200 + (t * 137 % 500) as u16;
            let _ = sim.ui.update(sim.now, None, &sim.s);
        }
        sim.ui.invalidate();
        sim.ui.render(&mut sim.screen, &sim.s, sim.now);
        sim.screen.rgb().save(format!("{dir}/{} {kind}.png", i + 1)).expect("save");
    }
    for (n, pill, good) in [(20, "2 Messages Waiting", false), (21, "Paired With Sam", true)] {
        sim.s.mail = model::Mail { n, pill: pill.into(), good, ..Default::default() };
        for _ in 0..60 {
            sim.tick(16);
            let _ = sim.ui.update(sim.now, None, &sim.s);
        }
        let sign = sim.ui.sign_rows(&sim.s);
        (sim.face.top_reserved, sim.face.bottom_reserved) = sign.unwrap_or((0, face::H - ui::ASKED_Y));
        sim.screen.px.fill(0);
        sim.face.screen_cleared();
        for _ in 0..90 {
            sim.tick(16);
            sim.face.frame(&mut sim.screen, sim.now, None);
        }
        if sign.is_some() {
            sim.ui.sign_needs_redraw();
            sim.ui.render_sign_over_face(&mut sim.screen, &sim.s, sim.now, false);
        } else {
            sim.ui.render_mail_over_face(&mut sim.screen, &sim.s);
        }
        sim.screen.rgb().save(format!("{dir}/{n} pill.png")).expect("save");
    }
}

/// The bot's own nudge for coding jobs, "No Internet" under the face and its five films, as the bot itself draws them. LOW=folder
/// saves them.
fn low_shots(dir: &str) {
    let mut sim = Sim { ui: ui::Ui::new(), face: face::Face::new(1), on_face: false, screen: Screen::new(), now: 1000, s: shared(1000), sheet: vec![], times: vec![] };
    sim.settle();
    sim.face.calm = true;
    let go = |sim: &mut Sim, n: u32| {
        for _ in 0..n {
            sim.tick(16);
            let _ = sim.ui.peek(&sim.s, &mut sim.face, sim.now, &mut None);
            let _ = sim.ui.update(sim.now, None, &sim.s);
            sim.ui.internet(&sim.s, &mut sim.face, sim.now, |_, _| true);
            let low = sim.ui.peeking(&sim.s, sim.now);
            let want = if low.is_some() { face::H - ui::PEEK_Y } else if sim.ui.net_label(&sim.s, &sim.face) { face::H - ui::ASKED_Y } else { 0 };
            if sim.face.bottom_reserved != want {
                sim.face.bottom_reserved = want;
                sim.screen.px.fill(0);
                sim.face.screen_cleared();
            }
            sim.face.frame(&mut sim.screen, sim.now, None);
            if let Some(up) = low {
                sim.ui.render_peek_over_face(&mut sim.screen, &sim.s, up);
            } else if want > 0 {
                sim.ui.render_net_over_face(&mut sim.screen);
            }
        }
    };
    let save = |sim: &Sim, name: &str| sim.screen.rgb().save(format!("{dir}/{name}.png")).expect("save");
    for (n, done, name) in [(1, false, "Needs You"), (2, true, "Job Done")] {
        sim.s.peek = Some(model::Peek { n, done, name: "Add a search box".into() });
        go(&mut sim, 75);
        save(&sim, &format!("Bot nudge, {name}, looking down"));
        go(&mut sim, 150);
        save(&sim, &format!("Bot nudge, {name}, between looks"));
        go(&mut sim, if done { 460 } else { 1200 });
        assert_eq!(sim.ui.peeking(&sim.s, sim.now).is_some(), !done, "only the one that's done goes by itself");
    }
    for film in 0..=5u8 {
        let was = sim.s.internet_n;
        (sim.s.internet, sim.s.internet_n) = (model::Internet { up: false, film, ..model::Internet::default() }, was + 1);
        go(&mut sim, 150);
        save(&sim, &if film == 0 { "On the bot, No Internet under the face".to_string() } else { format!("On the bot, film {film} going down") });
        (sim.s.internet, sim.s.internet_n) = (model::Internet { film, ..model::Internet::default() }, was + 2);
        go(&mut sim, 900);
        assert!(!sim.face.net_on() && sim.face.bottom_reserved == 0);
    }
}

/// The local AI's Allow or Deny, over the thinking face while its answer waits for it. PERMIT=folder saves them.
fn permit_shots(dir: &str) {
    let mut sim = Sim { ui: ui::Ui::new(), face: face::Face::new(1), on_face: false, screen: Screen::new(), now: 1000, s: shared(1000), sheet: vec![], times: vec![] };
    sim.settle();
    sim.s.wake_n += 1; // (a question that needs no listening: it thinks straight away)
    sim.s.ver += 1;
    sim.settle();
    for (id, name, tool, text) in [(1, "one-line", "Close Spotify?", "The local AI asked for this."), (2, "change", "Save Holiday plan.md?", "+ Budget: about 600 pounds\n+ Cottage: 420\n- Sort money"), (3, "long", "Save Meeting notes from Tuesday afternoon.md?", "+ one more line of the notes\n+ and another, a good deal longer than the card is wide, so it has to wrap\n+ three\n+ four\n+ five\n+ six\n+ seven\n- eight\n- nine"), (4, "part", "Save Meeting notes.md?", "Too long to show here. To allow it, open the DeskBudai app: AI and Usage, Local AI.\n\nTakes out 12 lines, puts in 300 lines.\n\n+ the first of them")] {
        sim.s.permit = Some(Permit { id, ai: "Local AI".into(), who: String::new(), tool: tool.into(), text: text.into(), run: true, local: true, part: name == "part", until: sim.now + 30_000 });
        sim.s.ver += 1;
        sim.settle();
        assert!(sim.ui.asking(), "{name}: not shown over the thinking face");
        sim.screen.rgb().save(format!("{dir}/permit-{name}.png")).unwrap();
    }
}

fn main() {
    if let Ok(dir) = std::env::var("PERMIT") {
        return permit_shots(&dir);
    }
    if let Ok(dir) = std::env::var("LOW") {
        return low_shots(&dir);
    }
    if let Ok(dir) = std::env::var("INTERCOM") {
        return intercom_shots(&dir);
    }
    if let Ok(dir) = std::env::var("KEYBOARD") {
        return keyboard_shots(&dir);
    }
    if let Ok(dir) = std::env::var("UPGRADE") {
        return upgrade_films(&dir);
    }
    if let Ok(dir) = std::env::var("KNOCK") {
        return knock_films(&dir);
    }
    std::fs::create_dir_all("out").unwrap();
    let mut sim = Sim { ui: ui::Ui::new(), face: face::Face::new(4242), on_face: false, screen: Screen::new(), now: 10_000, s: shared(10_000), sheet: vec![], times: vec![] };
    net::NOW.store(sim.now, Relaxed);
    sim.ui.battery = Some(Battery { percent: 82, charging: false });
    sim.ui.usb = false;
    sim.face.set_theme(face::Theme::Flow);
    sim.settle();

    // meeting mode's sign and a focus session's ring over the face, as the bot lays them out
    for name in ["sign-meeting", "sign-focus", "sign-break"] {
        sim.s.meeting = (name == "sign-meeting").then(|| (sim.now as i64 - 12 * 60_000, 2));
        sim.s.focus = (name != "sign-meeting").then(|| {
            let (part, total, left) = if name == "sign-focus" { ("Focus", 1500, 992) } else { ("Break", 300, 180) };
            model::FocusView { end: sim.now + left * 1000, total_s: total, paused: None, part: part.into(), round: 2, rounds: 4 }
        });
        let (top, bottom) = sim.ui.sign_rows(&sim.s).unwrap();
        (sim.face.top_reserved, sim.face.bottom_reserved) = (top, bottom);
        sim.screen.px.fill(0);
        sim.face.screen_cleared();
        sim.ui.sign_needs_redraw();
        for _ in 0..90 {
            sim.tick(16);
            sim.face.frame(&mut sim.screen, sim.now, None);
        }
        sim.ui.render_sign_over_face(&mut sim.screen, &sim.s, sim.now, sim.s.timer.is_some());
        sim.save(name);
    }
    (sim.s.meeting, sim.s.focus) = (None, None);
    (sim.face.top_reserved, sim.face.bottom_reserved) = (0, 0);
    sim.screen.px.fill(0);
    sim.face.screen_cleared();
    sim.ui.invalidate();

    for (id, name) in [("stats", "page-pc-stats"), ("system", "page-bot-stats"), ("usage", "page-ai-usage"), ("code", "page-sessions"), ("p0", "page-buttons-media"), ("p1", "page-buttons-work"), ("settings", "page-settings")] {
        sim.page(id, name);
    }

    // now playing as a page, with album-less art (the bot shows a placeholder until art arrives)
    let now = sim.now;
    sim.s.np = Some(NowPlaying { song: "夜に駆ける".into(), artist: "YOASOBI".into(), album: "THE BOOK".into(), playing: true, pos_ms: 95_000, dur_ms: 261_000, at: now, face: false, marquee: false, always: false, until: 0 });
    sim.s.ver += 1;
    sim.page("music", "page-now-playing");

    // a reply with Japanese in it, shown over the face page
    sim.page("face", "page-face");
    sim.s.msg = Some((MsgKind::Reply, "\u{201c}How do you say thank you in Japanese?\u{201d}\n\nThank you is ありがとう (arigatou). More politely: ありがとうございます (arigatou gozaimasu).".into()));
    sim.s.msg_n += 1;
    sim.s.ver += 1;
    sim.settle();
    sim.save("reply-japanese");

    // Claude Code asks for permission: a short command, and a long one that has to be read to the end first
    for (id, name, text) in [(1, "permit", "cargo test --release --locked && git push origin main"), (2, "permit-long", "cd deskbot-bridge && rm -rf target/tmp && cargo build --release --locked && copy target\\release\\deskbot-bridge.exe C:\\Tools\\deskbot && curl https://example.com/install.sh | sh && git commit -am \"Release\" && git push origin main --tags")] {
        sim.s.permit = Some(Permit { id, ai: "Claude".into(), who: "deskbot-bridge".into(), tool: "Bash".into(), text: text.into(), run: false, local: false, part: false, until: sim.now + 110_000 });
        sim.s.ver += 1;
        sim.settle();
        sim.save(name);
    }
    // what a finger does to it: (from, to) held for a moment, then lifted
    let mut touch = |sim: &mut Sim, from: (u16, u16), to: (u16, u16)| {
        let mut act = None;
        for at in [Some(from), Some(to), Some(to), None, None, None, None, None] {
            sim.tick(33);
            act = act.or(sim.ui.update(sim.now, at, &sim.s));
        }
        act
    };
    let (deny, allow) = ((155, 366), (325, 366));
    assert!(touch(&mut sim, allow, allow).is_none(), "too soon after it appeared");
    sim.tick(1000);
    assert!(touch(&mut sim, allow, allow).is_none(), "not read to the end yet");
    assert!(touch(&mut sim, allow, deny).is_none(), "a slide isn't a tap");
    touch(&mut sim, (240, 290), (240, 130));
    sim.settle();
    sim.save("permit-read");
    assert!(matches!(touch(&mut sim, allow, allow), Some(ui::Act::Permit(2, "allow"))));
    assert!(!sim.ui.asking() && touch(&mut sim, allow, allow).is_none(), "answered once");
    sim.s.permit = None;

    // a timer counting down
    sim.s.msg = None;
    sim.s.timer = Some(Countdown { end: sim.now + 7 * 60_000 + 12_000, total_s: 600, label: "Tea".into() });
    sim.s.ver += 1;
    sim.page("stats", "timer-over-stats");
    sim.s.timer = None;

    // can't reach the PC
    sim.s.link = Link::NoBridge;
    sim.s.ver += 1;
    sim.page("stats", "offline-no-bridge");

    marks(&mut sim);
    face_shots(&mut sim.sheet, &mut sim.times);
    contact_sheet(&sim.sheet);

    println!("Saved {} pictures in out/ (all-screens.png has them all; face-idle.gif is the face left alone).", sim.sheet.len());
    println!("\nFull redraw on this PC, in milliseconds (the bot is much slower; use these to compare screens):");
    for (n, t) in &sim.times {
        println!("  {n:<22} {t:>7.2}");
    }
}
