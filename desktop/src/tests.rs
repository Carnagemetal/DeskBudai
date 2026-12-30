//! The desktop bot without a window: its own state is shared by the whole program, so everything
//! that touches it runs in one test.

use crate::engine::{Engine, Talk};
use crate::prefs::Prefs;
use crate::skin::{Hit, Skin};
use crate::{audio, json, link, net};
use std::sync::atomic::Ordering::Relaxed;

fn cmds() -> Vec<String> {
    let mut v = vec![];
    while let Ok(c) = net::CMDS.try_receive() {
        v.push(match c {
            net::Cmd::Note(n) => format!("note {n}"),
            net::Cmd::Press { id, confirm } => format!("press {id} {confirm}"),
            net::Cmd::Stats(b) => format!("stats {b}"),
            net::Cmd::Voice(b) => format!("voice {b}"),
            net::Cmd::Hear(b) => format!("hear {b}"),
            net::Cmd::Hush => "hush".into(),
            net::Cmd::NewChat => "new_chat".into(),
            net::Cmd::VoiceCancel => "cancel".into(),
            net::Cmd::Raw(s) => s,
        });
    }
    v
}
/// The tests share one connection and one set of messages, so those that use them take turns, each from a clean start.
fn alone() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    crate::net::with(|s| *s = crate::model::Shared::new());
    // (what the last one may have left on its way)
    msg(r#"{"t":"answering","id":"desk","follow":false}"#);
    link::NOTES.lock().unwrap_or_else(|e| e.into_inner()).clear();
    *link::TEAM.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *link::HEARD.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *link::CHAT_IN.lock().unwrap_or_else(|e| e.into_inner()) = None;
    link::APART.store(false, Relaxed);
    link::MARK.store(0, Relaxed);
    cmds();
    turn
}

fn msg(t: &str) {
    link::text(&json::parse(t).expect("json"));
}

#[test]
fn works_like_the_board() {
    let _alone = alone();
    let mut e = Engine::new(Prefs::default());
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64, t: Option<(u16, u16)>| {
        for _ in 0..ms / 16 {
            now += 16;
            e.tick(now, t);
        }
    };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["p0","system","settings"],"start":"face"},"pages":[{"title":"Keys","buttons":[{"id":"copy","label":"Copy","icon":"clip"},{"id":"off","label":"Shut down","icon":"power","confirm":true}]}]}"#);
    assert_eq!(net::with(|s| s.layout.clone()), ["p0", "settings"], "no Bot stats page on the desktop");
    run(&mut e, 400, None);
    assert!(e.screen.pm.data().chunks_exact(4).any(|p| p[0] != 0), "the face is drawn");
    // it says how loud it is, and nothing listens unless asked to
    assert!(cmds().iter().any(|c| c.contains("desk_volume") && c.contains("100")));
    assert!(!e.wants_mic(), "the microphone stays off until it's wanted");
    // swipe left to the button page and tap the first button
    for x in (100..=380).rev().step_by(40) {
        run(&mut e, 16, Some((x, 240)));
    }
    run(&mut e, 800, None);
    run(&mut e, 80, Some((120, 160)));
    run(&mut e, 200, None);
    assert_eq!(cmds(), ["press copy false"]);
    // back to the face, then hold it to talk
    for x in (100..=380).step_by(40) {
        run(&mut e, 16, Some((x, 240)));
    }
    run(&mut e, 800, None);
    // a click leaves the microphone alone
    run(&mut e, 160, Some((240, 260)));
    assert!(!e.wants_mic());
    run(&mut e, 600, None);
    cmds();
    run(&mut e, 1000, Some((240, 260)));
    assert!(e.wants_mic() && audio::RECORDING.load(Relaxed));
    run(&mut e, 300, None);
    let c = cmds();
    assert_eq!(c.first().map(String::as_str), Some("voice true"), "{c:?}");
    assert_eq!(c.last().map(String::as_str), Some("voice false"), "{c:?}");
    // the answer
    msg(r#"{"t":"reply","text":"Hello"}"#);
    run(&mut e, 3300, None);
    // it listens for a follow-up; when none comes, that ends by itself
    assert!(cmds().contains(&"voice true".to_string()) && e.wants_mic());
    audio::END_OF_SPEECH.store(true, Relaxed);
    run(&mut e, 200, None);
    assert_eq!(cmds(), ["cancel"]);
    // the wake word only when it's switched on here
    msg(r#"{"t":"nothing"}"#);
    run(&mut e, 12_000, None);
    assert!(!audio::AMBIENT.load(Relaxed));
    e.prefs.wake = true;
    run(&mut e, 12_000, None);
    assert!(audio::AMBIENT.load(Relaxed) && e.wants_mic());
    cmds();
    // a burst of speech is sent for the wake-word check, with what came just before it
    let mut ears = audio::Ears::new();
    let quiet = [0i16; audio::BLOCK];
    let mut n = 0f32;
    let mut speech = || -> Vec<i16> {
        (0..audio::BLOCK).map(|_| { n += 1.0; ((n * 0.2).sin() * 9000.0) as i16 }).collect()
    };
    for _ in 0..30 { ears.block(&quiet, false); }
    for _ in 0..20 { ears.block(&speech(), false); }
    for _ in 0..20 { ears.block(&quiet, false); }
    assert_eq!(cmds(), ["hear true", "hear false"]);
    let mut bytes = 0;
    while let Ok(c) = audio::CHUNKS.try_receive() { bytes += c.len(); }
    assert!(bytes > 40_000, "{bytes}");
    // and the bot never hears itself
    for _ in 0..20 { ears.block(&speech(), true); }
    assert!(cmds().is_empty());
    // a typed question: the face thinks until the answer comes, and the microphone stays off
    e.prefs.wake = false;
    run(&mut e, 200, Some((240, 300)));
    run(&mut e, 400, None);
    cmds();
    assert!(e.click_to_type());
    e.ask(200_000, "What's \"two\" + 2?");
    assert_eq!(cmds(), [r#"{"t":"ask","text":"What's \"two\" + 2?"}"#]);
    run(&mut e, 100, None);
    assert!(!e.click_to_type());
    msg(r#"{"t":"reply","text":"4"}"#);
    run(&mut e, 5000, None);
    assert!(cmds().is_empty() && !e.wants_mic(), "no listening for a spoken follow-up");
    // the app's changes
    msg(r#"{"t":"desk_set","size":360,"wake":false}"#);
    let r = link::REQ.lock().unwrap().take().unwrap();
    assert_eq!((r.size, r.wake, r.on_top, r.quit), (Some(360), Some(false), None, false));
    // the board's answers show here too, unless that's switched off, and go away by themselves
    run(&mut e, 200, Some((240, 300)));
    run(&mut e, 400, None);
    let n = net::with(|s| s.msg_n);
    msg(r#"{"t":"reply","from":"board","text":"Paris"}"#);
    run(&mut e, 1000, None);
    assert_eq!(net::with(|s| s.msg_n), n + 1);
    assert_eq!(e.talk().unwrap().text.as_deref(), Some("Paris"));
    assert!(e.click_to_type(), "the answer is in a bubble beside the face");
    run(&mut e, 46_000, None);
    assert!(e.talk().is_none() && e.click_to_type() && !e.wants_mic());
    e.apply(&link::Req { follow: Some(false), ..Default::default() });
    run(&mut e, 32, None);
    msg(r#"{"t":"reply","from":"board","text":"Rome"}"#);
    assert_eq!(net::with(|s| s.msg_n), n + 1);
    // the sign-in code stays till it's typed in or runs out
    let shown = |e: &Engine| e.screen.pm.data().to_vec();
    run(&mut e, 200, None);
    msg(r#"{"t":"toast","code":true,"text":"App code: 123456"}"#);
    run(&mut e, 100_000, None);
    let with = shown(&e);
    msg(r#"{"t":"code_done"}"#);
    run(&mut e, 200, None);
    assert!(with != shown(&e) && !matches!(net::with(|s| s.msg.clone()), Some((net::MsgKind::Code, _))));
    // a look of its own, or the board's
    e.apply(&link::Req { own_look: Some(true), theme: Some(1), eye: Some(-1), ..Default::default() });
    msg(r#"{"t":"set","theme":0,"eye":255}"#);
    run(&mut e, 32, None);
    assert_eq!((e.prefs.theme, e.prefs.eye), (1, None));
    e.apply(&link::Req { own_look: Some(false), ..Default::default() });
    msg(r#"{"t":"set","theme":0,"eye":16711680}"#);
    run(&mut e, 100, None);
    assert_eq!((e.prefs.theme, e.prefs.eye), (0, Some(0xFF0000)));

    // an answer arriving bit by bit, in a bubble with the question over it
    e.ask(400_000, "Tell me a story");
    run(&mut e, 50, None);
    assert_eq!(e.talk(), Some(Talk { you: Some("Tell me a story".into()), text: None, problem: false, ..Default::default() }));
    msg(r#"{"t":"busy","on":true}"#);
    msg("{\"t\":\"reply\",\"text\":\"\u{201c}Tell me a story\u{201d}\\n\\nOnce\"}");
    run(&mut e, 50, None);
    assert_eq!(e.talk().unwrap().text.as_deref(), Some("Once"));
    msg("{\"t\":\"reply_more\",\"text\":\"\u{201c}Tell me a story\u{201d}\\n\\nOnce upon a time.\"}");
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 50, None);
    let t = e.talk().unwrap();
    assert_eq!((t.you.as_deref(), t.text.as_deref()), (Some("Tell me a story"), Some("Once upon a time.")));
    // and it's all in the conversation box
    let l = e.log.last().unwrap();
    assert_eq!((l.you.as_deref(), l.text.as_deref(), l.took.is_some()), (Some("Tell me a story"), Some("Once upon a time."), true));
    // it goes by itself after a while, unless it's being read
    run(&mut e, 19_000, None);
    e.reading();
    run(&mut e, 19_000, None);
    assert!(e.talk().is_some());
    run(&mut e, 5000, None);
    assert!(e.talk().is_none());

    // out of sight until the wake word
    cmds();
    e.apply(&link::Req { tuck: Some(true), ..Default::default() });
    assert!(e.prefs.wake, "something listens for the wake word");
    run(&mut e, 5000, None);
    assert!(e.wants_show(), "time to see what happened");
    run(&mut e, 2000, None);
    assert!(!e.wants_show() && e.wants_mic());
    e.hidden = true;
    msg(r#"{"t":"wake","listen":true}"#);
    run(&mut e, 700, None);
    assert!(e.wants_show() && audio::RECORDING.load(Relaxed));
    e.hidden = false;
    audio::END_OF_SPEECH.store(true, Relaxed);
    run(&mut e, 50, None);
    msg(r#"{"t":"heard","text":"What time is it?"}"#);
    run(&mut e, 50, None);
    assert_eq!(e.talk().unwrap().you.as_deref(), Some("What time is it?"));
    // the thought bubble: the step it's on, and all of them when it's clicked
    msg(r#"{"t":"step","text":"Asking Claude"}"#);
    msg(r#"{"t":"step","text":"Thinking it over"}"#);
    msg(r#"{"t":"thought","text":"Hmm"}"#);
    run(&mut e, 50, None);
    e.click_talk();
    let t = e.talk().unwrap();
    assert_eq!((t.steps, t.thought, t.open, t.text), (vec!["Asking Claude".to_string(), "Thinking it over".into()], "Hmm".to_string(), true, None));
    msg(r#"{"t":"nothing"}"#);
    run(&mut e, 14_000, None);
    assert!(!e.wants_show());
    // never out of reach: with nothing listening, it stays
    e.prefs.wake = false;
    assert!(e.wants_show());
    e.prefs.wake = true;

    // the board's microphone instead of this PC's
    e.apply(&link::Req { mic: Some("bot".into()), tuck: Some(false), ..Default::default() });
    run(&mut e, 50, None);
    assert!(e.wants_mic(), "the board isn't here: this PC's own does the job");
    msg(r#"{"t":"bot_mic","here":true,"wake":true}"#);
    run(&mut e, 5000, None);
    assert!(!e.wants_mic() && !audio::AMBIENT.load(Relaxed));
    cmds();
    msg(r#"{"t":"wake","listen":true}"#);
    run(&mut e, 700, None);
    assert_eq!(cmds(), ["voice true"], "and no listening sound of its own");
    msg(r#"{"t":"mic_level","v":500}"#);
    run(&mut e, 50, None);
    assert!(audio::LEVEL.load(Relaxed) == 500 && !e.wants_mic());
    msg(r#"{"t":"mic_end"}"#);
    run(&mut e, 50, None);
    assert_eq!(cmds(), ["voice false"]);
}

#[test]
fn remembers() {
    let p = Prefs { pos: Some((-1200, 40)), size: 360, wake: true, eye: Some(0x00FF88), mic: "bot".into(), tuck: true, edge: false, playful: false, follow_pointer: false, ..Prefs::default() };
    assert_eq!(Prefs::from_json(&p.to_json()), p);
    assert_eq!(Prefs::from_json(&serde_json::json!({"size": 99999, "eye": -1, "x": 5})), Prefs { size: 720, ..Prefs::default() });
}

#[test]
fn microphone_rates() {
    for rate in [8_000u32, 16_000, 44_100, 48_000, 96_000] {
        let mut d = audio::Down::new(rate);
        let mut out = vec![];
        for _ in 0..rate { d.push(0.5, &mut out); }
        assert!((out.len() as i32 - 16_000).abs() <= 1, "{rate}: {}", out.len());
        assert!((out[8000] as i32 - 16_383).abs() < 3);
    }
}

#[test]
fn picture() {
    for (size, dpi) in [(200, 96), (280, 96), (280, 144), (360, 192), (480, 96), (720, 96)] {
        for lined in [false, true] {
            let mut s = Skin::new(size, dpi, false, lined);
            let mut white = tiny_skia::Pixmap::new(s.side as u32, s.side as u32).unwrap();
            white.fill(tiny_skia::Color::WHITE);
            let (w, h, m) = (s.w, s.h, s.margin);
            let px = s.compose(&white, 100).to_vec();
            assert_eq!(px.len(), w * h);
            let c = px[(h / 2) * w + w / 2];
            assert!(c & 0xFF >= 0xFD && c >> 24 == 0xFF, "{size}@{dpi}: {c:08x}");
            assert_eq!(px[0] >> 24, 0, "corners are see-through");
            assert!(px[w / 2] >> 24 < if lined { 3 } else { 256 }, "the shadow fades out before the window ends");
            // premultiplied: no colour is brighter than its alpha
            assert!(px.iter().all(|p| { let a = p >> 24; (p & 255) <= a && (p >> 8 & 255) <= a && (p >> 16 & 255) <= a }));
            assert!(matches!(s.hit(w as i32 / 2, h as i32 / 2), Hit::Screen(239..=242, 239..=242)));
            assert_eq!(s.hit(m as i32, m as i32), Hit::Out);
            assert_eq!(s.hit(w as i32 / 2, m as i32 + 3), Hit::Border);
            if !lined {
                assert_eq!(px[3 * w + w / 2], 0xFF00_0000, "a plain black border");
            }
            // with the field to type in: taller, the same width, and the field is where the words go
            let mut t = Skin::new(size, dpi, true, lined);
            assert!(t.w == w && t.h > h);
            let (x, y, fw, fh) = t.text_box().unwrap();
            assert_eq!(t.hit(x + fw / 2, y + fh / 2), Hit::Field);
            assert_eq!(t.hit(w as i32 / 2, (t.h - m) as i32 - 3), Hit::Border);
            let tw = t.w;
            let px = t.compose(&white, 100);
            assert_eq!(px[(y + fh / 2) as usize * tw + tw / 2], 0xFF26_2832);
            assert!(s.text_box().is_none());
        }
    }
}

#[test]
fn bubbles() {
    use crate::bubble::{Side, draw, place, wrap};
    let say = |t: &str| Talk { you: Some("What's the capital of France?".into()), text: Some(t.into()), problem: false, ..Default::default() };
    let area = (0, 0, 1920, 1040);
    // room above, no room above, and in a corner with room at the side only
    assert_eq!(place(&say("Paris."), 1.0, (1600, 700, 1900, 1000), area).2, Side::Above);
    assert_eq!(place(&say("Paris."), 1.0, (1600, 10, 1900, 310), area).2, Side::Left);
    assert_eq!(place(&say("Paris."), 1.0, (10, 10, 310, 310), area).2, Side::Right);
    let long = "A line of the answer that is long enough to wrap.\n".repeat(30);
    for k in [1.0, 1.5, 2.0] {
        for t in [say("Paris."), say(&long), Talk { you: None, text: Some("No microphone".into()), problem: true, ..Default::default() }, Talk { you: Some("Hm".into()), steps: vec!["Asking Claude".into()], open: true, ..Default::default() }] {
            let (x, y, side, tail) = place(&t, k, (1600, 700, 1900, 1000), area);
            let b = draw(&t, k, side, tail, 0, 1);
            assert!(b.w > 60 && b.px.len() == b.w * b.h);
            let m = (18.0 * k) as i32 + 1;
            assert!(x + b.w as i32 <= 1920 + m && y >= -m, "{x},{y} {}x{}", b.w, b.h);
            assert!(b.px.iter().all(|p| { let a = p >> 24; (p & 255) <= a && (p >> 16 & 255) <= a }));
        }
    }
    let b = draw(&say(&long), 1.0, Side::Above, 100.0, 9999, 0);
    assert!(b.most > 0 && b.scroll == b.most);
    // every line fits, long words are cut, and Japanese breaks anywhere
    for t in ["https://example.com/a/very/long/address/that/has/no/spaces/in/it/at/all/and/keeps/going", "\u{4eca}\u{65e5}\u{306f}\u{3044}\u{3044}\u{5929}\u{6c17}\u{3067}\u{3059}\u{306d}\u{4eca}\u{65e5}\u{306f}\u{3044}\u{3044}\u{5929}\u{6c17}\u{3067}\u{3059}\u{306d}", "plain words that go on for a while and wrap at the spaces"] {
        let l = wrap(t, 15.0, 200.0);
        assert!(l.len() > 1 && l.iter().all(|l| crate::gfx::measure(l, false, 15.0) <= 201.0), "{l:?}");
        assert_eq!(l.concat().replace(' ', ""), t.replace(' ', ""));
    }
}

#[test]
fn list_pages() {
    let _alone = alone();
    msg(r#"{"t":"board","id":"nas","title":"vault","rows":[{"n":"tank","v":"Healthy","s":"3.9 TB free","p":65,"c":1},{"n":"Alerts","v":"None","s":"","p":null,"c":0}]}"#);
    msg(r#"{"t":"board","id":"other","title":"x","rows":[]}"#);
    let b = crate::net::with(|s| s.boards[1].clone()).unwrap();
    assert_eq!((b.title.as_str(), b.rows.len(), b.rows[0].pct, b.rows[0].tone, b.rows[1].pct), ("vault", 2, Some(65), 1, None));
    use crate::model::PageKind;
    assert_eq!(PageKind::from_id("nas", 0), Some(PageKind::Board(1)));
    assert_eq!(PageKind::Board(0).id(), "day");
    assert_eq!(PageKind::from_id("notes", 0), Some(PageKind::Board(3)));
}

/// Pictures to look at: `SHOTS=folder cargo test --release shots` saves raw BGRA files there.
#[test]
fn shots() {
    let _alone = alone();
    let Ok(dir) = std::env::var("SHOTS") else { return };
    let save = |n: &str, w: usize, h: usize, px: &[u32]| std::fs::write(format!("{dir}/{n}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    let mut skin = Skin::new(280, 192, false, true);
    e.set_side(skin.side);
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["stats","usage","day","nas","p0","music","code","settings"],"start":"face"},"pages":[{"title":"Work","buttons":[{"id":"a","label":"Copy","icon":"clip"},{"id":"b","label":"Lock","icon":"lock"},{"id":"c","label":"Snip","icon":"snip"},{"id":"d","label":"Web","icon":"web"},{"id":"e","label":"Search","icon":"search"},{"id":"f","label":"Shuffle","icon":"shuffle"}]}]}"#);
    msg(r#"{"t":"usage","h5":42,"wk":18,"h5_reset":5400,"wk_reset":200000,"plat":"Claude","model":"sonnet","plan":"Max 20x","h5_at":"Today 16:30","wk_at":"Fri 25 Dec 09:00"}"#);
    msg(r#"{"t":"stats","cpu":23,"ram":61,"gpu":12,"vram":34,"gpu_temp":48,"cpu_temp":55,"down":812,"up":44}"#);
    for (t, n) in [(0, "classic"), (1, "mecha"), (2, "flow")] {
        e.apply(&link::Req { own_look: Some(true), theme: Some(t), ..Default::default() });
        run(&mut e, 1500);
        save(n, skin.w, skin.h, &skin.compose(&e.screen.pm, 100).to_vec());
    }
    msg(r#"{"t":"board","id":"day","title":"My Day","rows":[{"n":"Tuesday 22 December","v":"6\u00b0, light rain","s":"9\u00b0 / 2\u00b0, rain 60%","p":null,"c":0},{"n":"Next","v":"Team stand-up","s":"in 8 min","p":null,"c":2},{"n":"Then","v":"Mix review with Sam and the whole of the band","s":"14:00","p":null,"c":0},{"n":"All day","v":"Mum's birthday","s":"","p":null,"c":0},{"n":"Reminders","v":"Post the parcel","s":"+2 more","p":null,"c":0}]}"#);
    msg(r#"{"t":"board","id":"nas","title":"vault","rows":[{"n":"tank","v":"Healthy","s":"3.9 TB free","p":65,"c":1},{"n":"backup","v":"Rebuilding 42%","s":"1.5 TB free","p":88,"c":3},{"n":"Drives","v":"Hottest 49 \u00b0C","s":"5 drives","p":null,"c":2},{"n":"Alerts","v":"Disk sdc failed","s":"","p":null,"c":3}]}"#);
    for p in ["stats", "usage", "day", "nas", "p0", "settings"] {
        msg(&format!(r#"{{"t":"show","page":"{p}"}}"#));
        run(&mut e, 700);
        save(p, skin.w, skin.h, &skin.compose(&e.screen.pm, 100).to_vec());
    }
    let t = Talk { you: Some("What's the tallest mountain in Wales?".into()), text: Some("**Yr Wyddfa**, or Snowdon, at 1,085 metres.\n\n- It has a railway to the top\n- The Llanberis Path is the easiest walk up\n\n\u{5bcc}\u{58eb}\u{5c71} is over three times as high.".into()), ..Default::default() };
    use crate::bubble::{Side, draw};
    for (n, s, tail) in [("above", Side::Above, 420.0), ("left", Side::Left, 200.0)] {
        let b = draw(&t, 2.0, s, tail, 0, 0);
        save(n, b.w, b.h, &b.px);
    }
    let b = draw(&Talk { text: None, steps: vec!["Working out what you said".into(), "Asking Claude (Sonnet)".into(), "Thinking it over".into()], ..t.clone() }, 2.0, Side::Above, 300.0, 0, 1);
    save("thinking", b.w, b.h, &b.px);
    let b = draw(&Talk { you: None, text: Some("Can't use this PC's microphone.".into()), problem: true, ..Default::default() }, 2.0, Side::Right, 60.0, 0, 1);
    save("problem", b.w, b.h, &b.px);
    let steps = vec!["Working out what you said".to_string(), "Asking Claude (Sonnet)".into(), "Thinking it over".into()];
    let b = draw(&Talk { text: None, steps: steps.clone(), thought: "They want a mountain in Wales. Yr Wyddfa is the highest, at 1,085 metres.".into(), open: true, ..t.clone() }, 2.0, Side::Above, 300.0, 0, 1);
    save("thinking-open", b.w, b.h, &b.px);
    // the conversation box
    use crate::{chat::Chat, engine::Entry};
    msg(r#"{"t":"show","page":"face"}"#);
    e.chat = true;
    e.set_side(Chat::face_side(192));
    run(&mut e, 2200);
    let done = Entry { you: Some("What's the tallest mountain in Wales?".into()), text: t.text.clone(), steps: steps.clone(), at: "14:04".into(), took: Some(2300), ..Default::default() };
    let now_ = Entry { you: Some("And how long does it take to walk up?".into()), steps: steps.clone(), at: "14:05".into(), ..Default::default() };
    let mut px = vec![];
    let mut c = Chat::new((400, 580));
    let (w, h) = c.window(192);
    c.draw(&[done.clone(), now_.clone()], &e.screen.pm, "Thinking", "Claude", 0, 192, &mut px);
    save("chat", w, h, &px);
    assert_eq!(c.hit(w as i32 / 2, h as i32 - 90), crate::chat::Zone::Field);
    c.name = "Sprocket".into();
    c.draw(&[Entry { open: true, thought: "Yr Wyddfa is the highest.".into(), ..done }, Entry { open: true, thought: "The Llanberis path is about nine miles there and back, so most people take five to seven hours.".into(), ..now_ }], &e.screen.pm, "Thinking", "Claude", 1, 192, &mut px);
    save("chat-open", w, h, &px);
    c.draw(&[], &e.screen.pm, "Ready", "Claude", 1, 192, &mut px);
    save("chat-empty", w, h, &px);
    c.size = crate::chat::LEAST;
    c.name = "Sir Bleeps-a-Lot III".into();
    let (w, h) = c.window(192);
    c.draw(&[], &e.screen.pm, "Ready", "Claude", 1, 192, &mut px);
    save("chat-small", w, h, &px);
    e.chat = false;
    e.set_side(skin.side);
    let t0 = std::time::Instant::now();
    msg(r#"{"t":"show","page":"face"}"#);
    run(&mut e, 16_000);
    println!("{:.2} ms a frame", t0.elapsed().as_secs_f64());
}

/// The window's shaking and falling always ends with it standing where it was.
#[test]
fn stands_up_again() {
    use crate::play::{GAMES, Play};
    for g in GAMES {
        for stop in [0u64, 3000] {
            let mut p = Play::default();
            p.space = (true, true);
            p.start(g, 1000);
            let mut far = 0.0f32;
            for t in (1000..13_000).step_by(16) {
                p.tick(t, None, (0, 0), stop == 0 || t < 1000 + stop, true, (true, true));
                far = far.max(p.tip.map_or(0.0, |t| t.turn.abs()));
            }
            assert_eq!(p.tip, None, "{g:?}");
            assert_eq!(g == crate::play::Game::Topple, far > 1.5, "{g:?} {far}");
        }
    }
}

/// The games that move the window: `TIPS=folder cargo test --release tips` saves a scene of each.
#[test]
fn tips() {
    let _alone = alone();
    let Ok(dir) = std::env::var("TIPS") else { return };
    use crate::play::Game;
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let mut now = 0u64;
    for (n, g) in [Game::Knock, Game::Topple].into_iter().enumerate() {
        let mut e = Engine::new(Prefs::default());
        let mut skin = Skin::new(230, 144, false, true);
        e.set_side(skin.side);
        e.play.space = (false, true);
        for _ in 0..500 {
            now += 10;
            e.tick(now, None);
            e.face.stay_awake(now);
            if e.face.mood == crate::face::Mood::Sleepy { e.face.react(crate::face::Mood::Neutral, now, 50); }
        }
        while { e.play.start(g, now); e.play.to_the_left() } {}
        let (w, h) = (skin.w * 21 / 10, skin.h * 125 / 100);
        let side = (skin.w as f32 * 1.45) as usize;
        let (mut all, mut buf) = (vec![], vec![]);
        for i in 0..900u64 {
            now += 10;
            e.tick(now, None);
            if i % 4 != 0 { continue; }
            let px = skin.compose(&e.screen.pm, 100).to_vec();
            let t = e.play.tip.unwrap_or_default();
            let wide = (skin.w - 2 * skin.margin) as f32;
            crate::skin::turned(&px, skin.w, skin.h, t.turn, (0.0, 0.0), side, &mut buf);
            let mut scene = vec![0u32; w * h];
            let (cx, cy) = (skin.w as f32 * 0.52 + t.x * wide, h as f32 - skin.h as f32 * 0.5 + t.y * wide);
            let (x0, y0) = (cx as i32 - side as i32 / 2, cy as i32 - side as i32 / 2);
            for (j, p) in buf.iter().enumerate() {
                let (x, y) = (x0 + (j % side) as i32, y0 + (j / side) as i32);
                if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h { scene[y as usize * w + x as usize] = *p; }
            }
            all.extend(scene.iter().flat_map(|p| p.to_le_bytes()));
        }
        std::fs::write(format!("{dir}/t{n}-{w}x{h}.bgra"), all).unwrap();
    }
}

/// The little games and following the pointer, as frames to look at: `MOVES=folder cargo test --release moves`.
#[test]
fn moves() {
    let _alone = alone();
    let Ok(dir) = std::env::var("MOVES") else { return };
    use crate::play::GAMES;
    let mut now = 0u64;
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    for n in 0..=GAMES.len() {
        let mut e = Engine::new(Prefs { theme: std::env::var("THEME").ok().and_then(|t| t.parse().ok()).unwrap_or(2), ..Prefs::default() });
        let mut skin = Skin::new(230, 128, false, true);
        e.set_side(skin.side);
        let at = |ms: u64| {
            let a = ms as f32 / 6400.0 * std::f32::consts::TAU;
            (0.62 * (a - 1.4).cos(), 0.55 * (2.0 * a - 0.6).sin())
        };
        let tick = |now: &mut u64, e: &mut Engine, ms: u64| {
            *now += 10;
            let p = at(ms);
            e.pointer = Some((p, ((p.0 * 400.0) as i32, (p.1 * 400.0) as i32)));
            e.tick(*now, None);
        };
        for _ in 0..500 {
            tick(&mut now, &mut e, 0);
            e.face.stay_awake(now);
            if e.face.mood == crate::face::Mood::Sleepy { e.face.react(crate::face::Mood::Neutral, now, 50); }
        }
        let t = now;
        if n == 0 { e.play.follow(t, 6100) } else { e.play.start(GAMES[n - 1], t) }
        let mut all = vec![];
        for i in 0..640u64 {
            tick(&mut now, &mut e, i * 10);
            if i % 4 == 0 {
                all.extend(skin.compose(&e.screen.pm, 100).iter().flat_map(|p| p.to_le_bytes()));
            }
        }
        std::fs::write(format!("{dir}/m{n}-{}x{}.bgra", skin.w, skin.h), all).unwrap();
    }
}

/// Pouring into the tray: `GENIE=folder cargo test --release genie` saves the frames.
#[test]
fn genie() {
    let _alone = alone();
    use crate::genie::Path;
    let mut skin = Skin::new(230, 120, false, true);
    let mut pm = tiny_skia::Pixmap::new(skin.side as u32, skin.side as u32).unwrap();
    pm.fill(tiny_skia::Color::BLACK);
    let (w, h) = (skin.w, skin.h);
    let still = skin.compose(&pm, 100).to_vec();
    let mut out = vec![];
    for to in [(1200.0, 940.0), (100.0, 20.0), (700.0, 500.0)] {
        let p = Path::new((600.0, 400.0, w as f32, h as f32), to, 1.25);
        let (ax, ay, aw, _) = p.area();
        // at the start it's the window exactly where it is, at the end there's nothing left
        p.draw(&still, w, h, 0.0, &mut out);
        for y in 0..h {
            let at = (400 - ay) as usize + y;
            let row = &out[at * aw + (600 - ax) as usize..][..w];
            assert!(row.iter().zip(&still[y * w..]).all(|(a, b)| (a >> 24).abs_diff(b >> 24) <= 2), "{to:?} row {y}");
        }
        p.draw(&still, w, h, 1.0, &mut out);
        assert!(out.iter().all(|p| *p == 0));
    }
    let Ok(dir) = std::env::var("GENIE") else { return };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let mut e = Engine::new(Prefs::default());
    e.set_side(skin.side);
    let mut now = 0;
    let (sw, sh) = (900usize, 560usize);
    let path = Path::new((330.0, 90.0, w as f32, h as f32), (742.0, 538.0), 1.25);
    let (ax, ay, aw, ah) = path.area();
    let mut all = vec![];
    for i in 0..125u64 {
        for _ in 0..4 {
            now += 10;
            e.tick(now + 4000, None);
            e.face.stay_awake(now + 4000);
        }
        // 0.8 s there, away in 0.55, 0.9 gone, back in 0.55
        let t = i as f32 * 0.04;
        let p = ((t - 0.8) / 0.55).clamp(0.0, 1.0) - ((t - 2.25) / 0.55).clamp(0.0, 1.0);
        let px = skin.compose(&e.screen.pm, 100).to_vec();
        path.draw(&px, w, h, p, &mut out);
        let mut scene = vec![0u32; sw * sh];
        for y in 0..ah { for x in 0..aw {
            let (gx, gy) = (ax as usize + x, ay as usize + y);
            if gx < sw && gy < sh { scene[gy * sw + gx] = out[y * aw + x]; }
        } }
        all.extend(scene.iter().flat_map(|p| p.to_le_bytes()));
    }
    std::fs::write(format!("{dir}/g-{sw}x{sh}.bgra"), all).unwrap();
}

/// Single things the face does, as frames: `FACES=folder cargo test --release faces`.
#[test]
fn faces() {
    let _alone = alone();
    let Ok(dir) = std::env::var("FACES") else { return };
    use crate::face::Mood;
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let theme = std::env::var("THEME").ok().and_then(|t| t.parse().ok()).unwrap_or(2);
    let mut now = 0u64;
    for (n, name) in ["sleep", "dizzy"].iter().enumerate() {
        let mut e = Engine::new(Prefs { theme, follow_pointer: false, playful: false, ..Prefs::default() });
        let mut skin = Skin::new(230, 128, false, true);
        e.set_side(skin.side);
        for i in 0..1700u64 {
            now += 10;
            e.tick(now, None);
            if n == 1 || i < 250 { e.face.stay_awake(now); }
        }
        // (asleep after 25 s without anyone about)
        let mut all = vec![];
        for i in 0..(if n == 0 { 2500 } else { 700u64 }) {
            now += 10;
            if n == 1 && i == 100 { e.face.react(Mood::Dizzy, now, 2600); }
            if n == 1 { e.face.stay_awake(now); }
            if n == 0 && i == 2380 { e.face.stay_awake(now); e.face.react(Mood::Wow, now, 900); }
            e.tick(now, None);
            if i % 4 == 0 { all.extend(skin.compose(&e.screen.pm, 100).iter().flat_map(|p| p.to_le_bytes())); }
        }
        std::fs::write(format!("{dir}/{name}-{}x{}.bgra", skin.w, skin.h), all).unwrap();
    }
}

/// The eyes in the conversation box's corner: nothing of them, or of the marks beside them, is cut off.
#[test]
fn corner_fits() {
    let _alone = alone();
    use crate::chat::Chat;
    let save = std::env::var("CORNER").ok();
    for theme in 0..3u8 {
        let mut f = crate::face::Face::new(7);
        f.set_theme([crate::face::Theme::Classic, crate::face::Theme::Mecha, crate::face::Theme::Flow][theme as usize]);
        f.corner = true;
        for what in ["listening", "thinking", "asleep"] {
            let mut now = 0;
            let mut worst = (480, 0);
            let mut left = 480;
            for i in 0..(if what == "asleep" { 4200 } else { 400 }) {
                now += 16;
                f.listening(what == "listening", 1000);
                f.thinking(what == "thinking");
                let still = f.still::<1>(now, None);
                if i > 60 && (what != "asleep" || i > 2700) && theme == 2 {
                    let mut seen = false;
                    for y in 0..480 {
                        let mut r = vec![0u8; 960];
                        f.still_row::<1, [u8]>(&still, &mut r[..], y);
                        if r.iter().any(|b| *b != 0) {
                            (worst.0, worst.1) = (worst.0.min(y), worst.1.max(y));
                            seen = true;
                            left = left.min(r.iter().position(|b| *b != 0).unwrap() / 2);
                        }
                        // the bot's own screen is wider than the corner by nothing: only the sides can cut
                        assert!(r[..4].iter().chain(&r[956..]).all(|b| *b == 0), "{what}: touches the side at row {y}");
                    }
                    assert!(seen);
                }
            }
            if theme == 2 {
                println!("{what}: rows {worst:?}, from {left}");
                assert!(left >= 26, "{what}: {left} is under the Close button");
                assert!(worst.0 >= 92 && worst.1 <= 371, "{what} {worst:?}");
            }
        }
    }
    let Some(dir) = save else { return };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let mut e = Engine::new(Prefs::default());
    e.chat = true;
    e.set_side(Chat::face_side(192));
    let mut now = 0;
    for (n, t) in ["listening", "thinking"].iter().enumerate() {
        let mut c = Chat::new((360, 380));
        let (w, h) = c.window(192);
        let mut px = vec![];
        if n == 1 {
            e.ask(now, "How long does it take to walk up?");
            msg(r#"{"t":"busy","on":true}"#);
        }
        for _ in 0..90 + n * 40 {
            now += 16;
            e.tick(now, (n == 0).then_some((240, 260)));
        }
        c.draw(&[], &e.screen.pm, if n == 0 { "Listening" } else { "Thinking" }, "Claude", 0, 192, &mut px);
        std::fs::write(format!("{dir}/{t}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    }
}

#[test]
fn links() {
    use crate::links::find;
    let (t, l) = find("See [the BBC](https://www.bbc.co.uk/weather) or https://www.metoffice.gov.uk/. Not http, nor awww.no.");
    assert_eq!(t, "See the\u{a0}BBC or metoffice.gov.uk. Not http, nor awww.no.");
    assert_eq!(l.iter().map(|l| l.1.as_str()).collect::<Vec<_>>(), ["https://www.bbc.co.uk/weather", "https://www.metoffice.gov.uk/"]);
    // each can be clicked, in the bubble and in the box
    let t = Talk { you: Some("Any good walks?".into()), text: Some("Try [Pen y Fan](https://www.nationaltrust.org.uk/visit/wales/pen-y-fan), or look here: https://www.google.com/search?q=walks+in+wales".into()), ..Default::default() };
    let b = crate::bubble::draw(&t, 2.0, crate::bubble::Side::Above, 300.0, 0, 0);
    assert_eq!(b.links.len(), 2);
    let mut c = crate::chat::Chat::new((400, 580));
    let face = tiny_skia::Pixmap::new(crate::chat::Chat::face_side(192) as u32, crate::chat::Chat::face_side(192) as u32).unwrap();
    let mut px = vec![];
    c.draw(&[crate::engine::Entry { you: t.you.clone(), text: t.text.clone(), at: "18:02".into(), ..Default::default() }], &face, "Ready", "Claude", 0, 192, &mut px);
    let (w, h) = c.window(192);
    let hit: std::collections::BTreeSet<_> = (0..h as i32).step_by(4).flat_map(|y| (0..w as i32).step_by(4).map(move |x| (x, y))).filter_map(|(x, y)| if let crate::chat::Zone::Link(i) = c.hit(x, y) { c.link(i).map(String::from) } else { None }).collect();
    assert_eq!(hit.len(), 2, "{hit:?}");
    if let Ok(dir) = std::env::var("SHOTS") {
        std::fs::write(format!("{dir}/links-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    }
}

/// The dream bubble, and the Zzz after it, stay clear of the bot's status bar (its top 64 rows) and the sides. DREAM=folder keeps pictures.
#[test]
fn dream_fits() {
    let mut f = crate::face::Face::new(7);
    f.set_theme(crate::face::Theme::Flow);
    let save = std::env::var("DREAM").ok();
    let (mut now, mut film) = (0, vec![]);
    for i in 0..1900 {
        now += 20;
        let still = f.still::<1>(now, None);
        if i < 1250 {
            continue; // awake, and the first yawn
        }
        let mut all = vec![0u8; 480 * 960];
        for y in 0..480 {
            f.still_row::<1, [u8]>(&still, &mut all[y as usize * 960..][..960], y);
        }
        assert!(all[..64 * 960].iter().all(|b| *b == 0), "frame {i}: under the status bar");
        assert!(all.chunks(960).all(|r| r[..4].iter().chain(&r[956..]).all(|b| *b == 0)), "frame {i}: touches the side");
        if i % 2 == 0 {
            film.extend(all);
        }
    }
    if let Some(d) = save {
        std::fs::write(format!("{d}/dream.raw"), film).unwrap();
    }
}

/// Weather: its page, the face joining in, clearing the conversation, and the box springing open and shut.
/// `NEW79=folder cargo test --release new79` saves pictures.
#[test]
fn new79() {
    let _alone = alone();
    let dir = std::env::var("NEW79").ok();
    let save = |n: &str, w: usize, h: usize, px: &[u32]| {
        if let Some(d) = &dir {
            std::fs::write(format!("{d}/{n}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap()
        }
    };
    let mut e = Engine::new(Prefs { theme: 2, own_look: true, ..Prefs::default() });
    let mut skin = Skin::new(304, 96, false, true);
    e.set_side(skin.side);
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["weather","settings"],"start":"face"},"pages":[]}"#);
    run(&mut e, 1500);
    save("face", skin.w, skin.h, &skin.compose(&e.screen.pm, 100).to_vec());
    for k in [0, 3, 4, 5] {
        msg(&format!(r#"{{"t":"sky","k":{k},"ms":8000}}"#));
        run(&mut e, 1000);
        save(&format!("sky{k}a"), skin.w, skin.h, &skin.compose(&e.screen.pm, 100).to_vec());
        run(&mut e, 3300);
        save(&format!("sky{k}b"), skin.w, skin.h, &skin.compose(&e.screen.pm, 100).to_vec());
        run(&mut e, 5000);
    }
    for (i, w) in [r#"{"t":"weather","place":"Leeds","now":6,"k":3,"text":"Light rain, dry by 14:00","line":"9\u00b0 / 2\u00b0 today, 60% chance of rain","days":[{"n":"Wed","k":3,"t":8},{"n":"Thu","k":1,"t":7},{"n":"Fri","k":0,"t":5},{"n":"Sat","k":4,"t":2},{"n":"Sun","k":2,"t":6}]}"#, r#"{"t":"weather","place":"Leeds","now":-12,"k":7,"text":"Clear","line":"x","days":[{"n":"Wed","k":5,"t":-8},{"n":"Thu","k":6,"t":7},{"n":"Fri","k":7,"t":5}]}"#].iter().enumerate() {
        msg(w);
        msg(r#"{"t":"show","page":"weather"}"#);
        run(&mut e, 900);
        save(&format!("page{i}"), skin.w, skin.h, &skin.compose(&e.screen.pm, 100).to_vec());
    }
    assert_eq!(crate::net::with(|s| s.weather.as_ref().map(|w| (w.now, w.days.len()))), Some((-12, 3)));
    // clear, undo
    use crate::{chat::{Chat, Zone}, engine::Entry};
    let it = Entry { you: Some("Is it raining?".into()), text: Some("It is, until about two o'clock. Take a coat if you're going out before then.".into()), at: "12:10".into(), ..Default::default() };
    e.log = vec![it.clone(), it.clone()];
    e.clear_chat();
    assert!(e.log.is_empty() && e.just_cleared());
    let mut c = Chat::new((400, 580));
    c.cleared = true;
    let (w, h) = c.window(96);
    let mut black = tiny_skia::Pixmap::new(Chat::face_side(96) as u32, Chat::face_side(96) as u32).unwrap();
    black.fill(tiny_skia::Color::BLACK);
    let mut px = vec![];
    c.draw(&e.log, &black, "Ready", "Claude", 0, 96, &mut px);
    save("cleared", w, h, &px);
    let at = |z: Zone, c: &Chat| (0..h).step_by(4).any(|y| (0..w).step_by(4).any(|x| c.hit(x as i32, y as i32) == z));
    assert!(at(Zone::Undo, &c) && at(Zone::Clear, &c) && at(Zone::New, &c) && at(Zone::Close, &c));
    e.undo_clear();
    assert!(e.log.len() == 2 && !e.just_cleared());
    c.cleared = false;
    c.size = crate::chat::LEAST;
    let (sw, sh) = c.window(96);
    c.draw(&e.log, &black, "Ready", "Claude", 0, 96, &mut px);
    save("least", sw, sh, &px);
    c.size = (400, 580);
    c.draw(&e.log, &black, "Ready", "Claude", 0, 96, &mut px);
}

/// Films of the companion's animations as raw BGRA, 60 a second: `FILM=folder cargo test --release film`.
#[test]
fn film() {
    let _alone = alone();
    let Ok(dir) = std::env::var("FILM") else { return };
    use crate::{chat::Chat, engine::Entry, play, skin::SHADOW, spring};
    const CW: usize = 520;
    const CH: usize = 700;
    let dpi = 96;
    let k = 1.0f32;
    let theme: u8 = std::env::var("THEME").ok().and_then(|t| t.parse().ok()).unwrap_or(2);
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    msg(r#"{"t":"usage","h5":42,"wk":18,"h5_reset":5400,"wk_reset":200000,"plat":"Claude","model":"sonnet","plan":"Max 20x","h5_at":"Today 16:30","wk_at":"Fri 25 Dec 09:00"}"#);
    let new = || {
        let mut e = Engine::new(Prefs { theme, own_look: true, playful: false, follow_pointer: false, ..Prefs::default() });
        let skin = Skin::new(304, dpi, false, true);
        e.set_side(skin.side);
        (e, skin)
    };
    // a window's picture on the desktop, its own bottom right corner at `at`
    let over = |out: &mut Vec<u32>, px: &[u32], w: usize, at: (i32, i32)| {
        let h = px.len() / w;
        for y in 0..h {
            for x in 0..w {
                let (ox, oy) = (at.0 - w as i32 + x as i32, at.1 - h as i32 + y as i32);
                if ox >= 0 && oy >= 0 && (ox as usize) < CW && (oy as usize) < CH {
                    let (s, o) = (px[y * w + x], &mut out[oy as usize * CW + ox as usize]);
                    let a = 255 - (s >> 24);
                    let c = |sh: u32| ((s >> sh & 255) + (*o >> sh & 255) * a / 255).min(255) << sh;
                    *o = 0xFF00_0000 | c(16) | c(8) | c(0);
                }
            }
        }
    };
    let desk = || {
        let mut v = vec![0u32; CW * CH];
        for (i, p) in v.iter_mut().enumerate() {
            let q = (i / CW) as f32 / CH as f32;
            let c = |a: f32, b: f32| (a + (b - a) * q) as u32;
            *p = 0xFF00_0000 | c(72.0, 38.0) << 16 | c(82.0, 44.0) << 8 | c(112.0, 66.0);
        }
        v
    };
    let bytes = |v: &[u32]| v.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>();
    let m = SHADOW as i32;
    let corner = (CW as i32 - 40, CH as i32 - 40);
    // ---- the firefly
    let (mut e, mut skin) = new();
    let mut now = 0u64;
    let mut out = vec![];
    for _ in 0..90 { now += 16; e.tick(now, None); }
    let start = now;
    let mut begun = false;
    while now < start + 11_400 {
        now += 1000 / 60 + (now % 3 == 0) as u64;
        if !begun && now > start + 900 {
            begun = true;
            e.play.start(play::Game::Firefly, now);
        }
        e.tick(now, None);
        let mut v = desk();
        let sm = skin.margin as i32;
        let spot = (CW as i32 / 2 + skin.w as i32 / 2, CH as i32 / 2 + skin.h as i32 / 2 + 40);
        over(&mut v, &skin.compose(&e.screen.pm, 100).to_vec(), skin.w, spot);
        let mut pm = tiny_skia::Pixmap::new(CW as u32, CH as u32).unwrap();
        let edge = (skin.w - skin.side) as i32 / 2;
        play::draw_at(&e.play.extras, &mut pm, skin.side as f32 / 480.0, ((spot.0 - skin.w as i32 + edge) as f32, (spot.1 - skin.h as i32 + edge) as f32));
        let glow: Vec<u32> = pm.data().chunks_exact(4).map(|c| (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).collect();
        over(&mut v, &glow, CW, (CW as i32, CH as i32));
        let _ = sm;
        out.extend(bytes(&v));
    }
    std::fs::write(format!("{dir}/firefly.raw"), &out).unwrap();
    // ---- weather on the face, then moods, for the README
    for (name, steps) in [("weather", vec![(r#"{"t":"sky","k":3,"ms":3600}"#, 4300), (r#"{"t":"sky","k":5,"ms":3600}"#, 4300), (r#"{"t":"sky","k":4,"ms":4200}"#, 4900)]),
        ("moods", vec![(r#"{"t":"mood","mood":1,"ms":1500}"#, 2100), (r#"{"t":"mood","mood":6,"ms":1700}"#, 2300), (r#"{"t":"mood","mood":2,"ms":1300}"#, 1900), (r#"{"t":"mood","mood":8,"ms":1700}"#, 2300), (r#"{"t":"mood","mood":11,"ms":2200}"#, 3400)])] {
        let (mut e, mut skin) = new();
        let mut now = 0u64;
        out.clear();
        for _ in 0..90 { now += 16; e.tick(now, None); }
        for (m, ms) in steps {
            msg(m);
            let end = now + ms;
            while now < end {
                now += 1000 / 60 + (now % 3 == 0) as u64;
                e.tick(now, None);
                let mut v = desk();
                let spot = (CW as i32 / 2 + skin.w as i32 / 2, CH as i32 / 2 + skin.h as i32 / 2);
                over(&mut v, &skin.compose(&e.screen.pm, 100).to_vec(), skin.w, spot);
                out.extend(bytes(&v));
            }
        }
        std::fs::write(format!("{dir}/{name}.raw"), &out).unwrap();
    }
    // ---- the box, open and shut
    let (mut e, mut skin) = new();
    let it = Entry { you: Some("Is it raining?".into()), text: Some("It is, until about two o'clock. Take a coat if you're going out before then.".into()), at: "12:10".into(), ..Default::default() };
    e.log = vec![it];
    out.clear();
    let sizes = spring::Sizes { small: (skin.w - 2 * skin.margin) as f32, box_: (400.0, 580.0), bar: 34.0 };
    let (sw, sh) = (CW, CH);
    let small_body = (skin.w - 2 * skin.margin) as f32;
    let edge = ((skin.w - skin.side) / 2 - skin.margin) as f32;
    let mut chat: Option<Chat> = None;
    let mut px = vec![];
    let mut black = tiny_skia::Pixmap::new(Chat::face_side(dpi) as u32, Chat::face_side(dpi) as u32).unwrap();
    black.fill(tiny_skia::Color::BLACK);
    struct Run { opening: bool, begun: u64, words: Vec<u32>, wide: usize, first: spring::First, from: Option<[spring::Eye; 2]>, to: Option<[spring::Eye; 2]>, settled: bool }
    let mut run: Option<Run> = None;
    let mut now = 0u64;
    let step = |now: &mut u64| *now += 1000 / 60 + (*now % 3 == 0) as u64;
    for _ in 0..200 { step(&mut now); e.tick(now, None); }
    let start = now;
    let mut turn = 0;
    while now < start + 7200 {
        step(&mut now);
        let due = [1200, 4300].get(turn).is_some_and(|t| now >= start + t);
        if due {
            turn += 1;
            let opening = chat.is_none();
            let face = e.screen.pm.clone();
            let found = spring::find(&face);
            let mut words = vec![];
            let (at, size) = if let Some(c) = &chat { (c.face_from(dpi), (400.0, 580.0)) } else { ((edge, edge), (small_body, small_body)) };
            let from = found.map(|f| spring::place(f, at, size, k));
            let first = spring::First { mid: found.map_or(face.height() as f32 / 2.0, |f| (f[0].y + f[1].y) / 2.0), at: (size.0 - at.0 - face.width() as f32, size.1 - at.1 - face.height() as f32), pm: face };
            let mut c = Chat::new((400, 580));
            c.draw(&e.log, &black, "Ready", "Claude", 0, dpi, &mut words);
            let wide = c.window(dpi).0;
            let to = if opening {
                let r = e.eyes_at_rest(Chat::face_side(dpi), true).map(|f| spring::place(f, c.face_from(dpi), (400.0, 580.0), k));
                chat = Some(c);
                e.chat = true;
                e.set_side(Chat::face_side(dpi));
                r
            } else {
                chat = None;
                e.chat = false;
                e.set_side(skin.side);
                e.eyes_at_rest(skin.side, false).map(|f| spring::place(f, (edge, edge), (small_body, small_body), k))
            };
            run = Some(Run { opening, begun: now, words, wide, first, from, to, settled: false });
        }
        if let Some(r) = &mut run {
            let whole = if r.opening { spring::OPEN } else { spring::SHUT };
            if !r.settled && (now - r.begun) as f32 / 1000.0 >= whole - spring::LID {
                r.settled = true;
                e.settle(!r.opening);
            }
        }
        e.tick(now, None);
        // the real window as it is now
        let mut real = desk();
        if let Some(c) = &mut chat {
            c.draw(&e.log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
            over(&mut real, &px, c.window(dpi).0, (corner.0 + m, corner.1 + m));
        } else {
            let sm = skin.margin as i32;
            over(&mut real, &skin.compose(&e.screen.pm, 100).to_vec(), skin.w, (corner.0 + sm, corner.1 + sm));
        }
        if let Some(r) = &run {
            let t = (now - r.begun) as f32 / 1000.0;
            let whole = if r.opening { spring::OPEN } else { spring::SHUT };
            if t < whole {
                let p = if r.opening { sizes.open(t) } else { sizes.shut(t) };
                let eyes = spring::eyes(&p, t, whole, r.from, r.to);
                let shut = spring::LID * 0.8;
                let first = (t < shut).then(|| (&r.first, (1.0 - t / shut).max(0.06)));
                let mut a = vec![];
                spring::draw(&p, e.eyes(), eyes, first, None, &r.words, r.wide, k, (sw, sh), (corner.0 as f32, corner.1 as f32), &mut a);
                let mut v = desk();
                over(&mut v, &a, CW, (CW as i32, CH as i32));
                let n = (((t - whole + spring::LID) / spring::LID).clamp(0.0, 1.0) * 256.0) as u32;
                spring::blend(&mut v, &real, n);
                real = v;
            } else {
                run = None;
            }
        }
        out.extend(bytes(&real));
    }
    std::fs::write(format!("{dir}/box.raw"), &out).unwrap();
}

/// Every mood and effect in each style: `MOODS=folder cargo test --release every_mood`.
#[test]
fn every_mood() {
    use crate::face::{Canvas, Face, Mood, Theme};
    struct Pic(Vec<u8>);
    impl Canvas for Pic {
        fn blit(&mut self, x: u16, y: u16, w: u16, h: u16, px: &[u8]) {
            for r in 0..h as usize {
                let o = ((y as usize + r) * 480 + x as usize) * 2;
                self.0[o..o + w as usize * 2].copy_from_slice(&px[r * w as usize * 2..(r + 1) * w as usize * 2]);
            }
        }
    }
    let dir = std::env::var("MOODS").ok();
    let moods = [("happy", Mood::Happy), ("wow", Mood::Wow), ("angry", Mood::Angry), ("sad", Mood::Sad), ("sleepy", Mood::Sleepy), ("love", Mood::Love), ("laugh", Mood::Laugh), ("curious", Mood::Curious), ("wink", Mood::Wink), ("yawn", Mood::Yawn), ("dizzy", Mood::Dizzy)];
    for (tn, t) in [("flow", Theme::Flow), ("mecha", Theme::Mecha), ("classic", Theme::Classic)] {
        let mut f = Face::new(7);
        f.set_theme(t);
        let (mut now, mut pic) = (0u64, Pic(vec![0; 480 * 480 * 2]));
        let mut go = |f: &mut Face, ms: u64, touch: Option<(u16, u16)>| {
            for _ in 0..ms / 20 {
                now += 20;
                f.frame(&mut pic, now, touch);
            }
            (now, pic.0.clone())
        };
        let mut out: Vec<(String, Vec<u8>)> = vec![];
        let mut now = go(&mut f, 1500, None).0;
        out.push(("idle".into(), go(&mut f, 20, None).1));
        for (n, m) in moods {
            f.stay_awake(now);
            f.react(m, now, 2600);
            for ms in [120u64, 1000, 900] {
                out.push((n.into(), go(&mut f, ms, None).1));
            }
            now = go(&mut f, 2600, None).0;
        }
        for (n, a) in [("listen", 0), ("think", 1), ("tilt", 2), ("poke", 3), ("snow", 4), ("rain", 5)] {
            f.stay_awake(now);
            for i in 0..45 {
                match a { 0 => f.listening(true, 700), 1 => f.thinking(true), 2 => f.tilt(now, 700, 500), 4 if i == 0 => f.weather(5, now, 3000), 5 if i == 0 => f.weather(3, now, 3000), _ => {} }
                let r = go(&mut f, 40, (a == 3).then_some((40, 60)));
                now = r.0;
                if i % 15 == 14 { out.push((n.into(), r.1)); }
            }
            f.listening(false, 0);
            f.thinking(false);
            for _ in 0..200 {
                f.tilt(now, 0, 0);
                now = go(&mut f, 40, None).0;
            }
        }
        for (n, px) in &out {
            assert!(px.iter().any(|b| *b != 0), "{tn} {n}: nothing on the face");
        }
        if let Some(d) = &dir {
            std::fs::write(format!("{d}/{tn}.565"), out.iter().flat_map(|o| o.1.clone()).collect::<Vec<u8>>()).unwrap();
            std::fs::write(format!("{d}/{tn}.txt"), out.iter().map(|o| o.0.clone()).collect::<Vec<_>>().join("\n")).unwrap();
        }
    }
}

/// It really is smooth: over a minute of looking about, no eye jumps from one picture to the next.
#[test]
fn no_jumps() {
    use crate::face::{Face, Theme};
    for t in [Theme::Flow, Theme::Mecha, Theme::Classic] {
        let mut f = Face::new(3);
        f.set_theme(t);
        let (mut was, mut most, mut bend) = ([0.0f32; 2], 0.0f32, 0.0f32);
        for i in 0..3600u64 {
            f.stay_awake(i * 16);
            f.still::<1>(i * 16, None);
            let x = f.eye_x();
            if i > 30 {
                let v = x - was[0];
                most = most.max(v.abs());
                bend = bend.max((v - was[1]).abs());
                was[1] = v;
            }
            was[0] = x;
        }
        println!("{t:?}: fastest {most:.1} px, sharpest change {bend:.1} px a picture");
        assert!(most < 34.0 && bend < 12.0, "{t:?}: {most} {bend}");
    }
}

/// Films of the celebration, raw BGRA 520x700 and the bot's RGB565 480x480, 60 a second: `PARTY=folder cargo test --release party`.
#[test]
fn party() {
    let _alone = alone();
    use crate::{chat::Chat, face, play, skin::SHADOW};
    // no piece starts or ends in the middle of nowhere at full size, and all of it is over in time
    for i in 0..face::CONFETTI {
        let on: Vec<_> = (0..face::PARTY_MS).step_by(10).filter_map(|t| face::confetti(i, t)).collect();
        assert!(!on.is_empty() && on.iter().any(|p| p.at[0].1 < -60.0), "piece {i} never goes up");
        assert!({ let l = on.last().unwrap(); (l.at[0].0 - l.at[2].0).abs() < 3.0 } && face::confetti(i, face::PARTY_MS - face::POP_MS).is_none(), "piece {i} is cut short");
        let k = 1.0;
        let (w, h, at) = play::paper_room((304.0, 304.0), k);
        assert!(on.iter().flat_map(|p| p.at).all(|c| (0.0..w as f32).contains(&(at.0 + c.0)) && at.1 + c.1 > 0.0 && at.1 + c.1 < h as f32 + 40.0), "piece {i} leaves its picture");
    }
    let Ok(dir) = std::env::var("PARTY") else { return };
    const CW: usize = 520;
    const CH: usize = 700;
    let corner = (CW - 60, CH - 40);
    for chat in [false, true] {
        let mut e = Engine::new(Prefs { theme: 2, own_look: true, playful: false, follow_pointer: false, ..Prefs::default() });
        let mut skin = Skin::new(280, 96, false, true);
        let mut c = Chat::new((360, 440));
        e.chat = chat;
        e.set_side(if chat { Chat::face_side(96) } else { skin.side });
        if chat {
            e.log = vec![crate::engine::Entry { you: Some("Plan the whole project, step by step".into()), text: Some("Done. That took a minute and a half: twelve steps in four stages, with the risky parts first so there's time to change course.".into()), at: "14:20".into(), ..Default::default() }];
        }
        let mut now = 0u64;
        for _ in 0..90 { now += 16; e.tick(now, None); }
        let mut out: Vec<u8> = vec![];
        for f in 0..380u64 {
            now += 16 + (f % 3 != 0) as u64;
            if f == 30 { assert!(e.face.party(now)); e.party = Some(now); }
            e.tick(now, None);
            let (px, w, h) = if chat {
                let (w, h) = c.window(96);
                let mut px = vec![];
                c.draw(&e.log, &e.screen.pm, "Ready", "Claude", now / 350, 96, &mut px);
                (px, w, h)
            } else {
                (skin.compose(&e.screen.pm, 100).to_vec(), skin.w, skin.h)
            };
            let mut desk: Vec<u32> = (0..CW * CH).map(|i| { let q = (i / CW) as f32 / CH as f32; let c = |a: f32, b: f32| (a + (b - a) * q) as u32; 0xFF00_0000 | c(72.0, 38.0) << 16 | c(82.0, 44.0) << 8 | c(112.0, 66.0) }).collect();
            let mut over = |px: &[u32], w: usize, h: usize, x0: i32, y0: i32| {
                for y in 0..h { for x in 0..w {
                    let (ox, oy) = (x0 + x as i32, y0 + y as i32);
                    if (0..CW as i32).contains(&ox) && (0..CH as i32).contains(&oy) {
                        let (s, o) = (px[y * w + x], &mut desk[oy as usize * CW + ox as usize]);
                        let a = 255 - (s >> 24);
                        let c = |sh: u32| ((s >> sh & 255) + (*o >> sh & 255) * a / 255).min(255) << sh;
                        *o = 0xFF00_0000 | c(16) | c(8) | c(0);
                    }
                } }
            };
            let m = if chat { SHADOW as usize } else { skin.margin };
            let (x0, y0) = ((corner.0 + m) as i32 - w as i32, (corner.1 + m) as i32 - h as i32);
            over(&px, w, h, x0, y0);
            if let Some(t) = e.party.map(|t| now.saturating_sub(t)).filter(|t| *t > face::POP_MS) {
                let k = if chat { 0.7 } else { skin.side as f32 / 480.0 };
                let (bw, bh) = (w - 2 * m, h - 2 * m);
                let (pw, ph, at) = play::paper_room((bw as f32, bh as f32), k);
                let mut pm = tiny_skia::Pixmap::new(pw as u32, ph as u32).unwrap();
                play::paper(t - face::POP_MS, &mut pm, k, at);
                let px: Vec<u32> = pm.data().chunks_exact(4).map(|c| (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).collect();
                over(&px, pw, ph, x0 + (m + bw / 2) as i32 - at.0 as i32, y0 + m as i32 - at.1 as i32);
            }
            out.extend(desk.iter().flat_map(|p| p.to_le_bytes()));
        }
        std::fs::write(format!("{dir}/{}.raw", if chat { "chat" } else { "small" }), out).unwrap();
    }
    struct Pic(Vec<u8>);
    impl face::Canvas for Pic {
        fn blit(&mut self, x: u16, y: u16, w: u16, h: u16, px: &[u8]) {
            for r in 0..h as usize {
                let o = ((y as usize + r) * 480 + x as usize) * 2;
                self.0[o..o + w as usize * 2].copy_from_slice(&px[r * w as usize * 2..(r + 1) * w as usize * 2]);
            }
        }
    }
    for (n, theme) in [("flow", face::Theme::Flow), ("mecha", face::Theme::Mecha), ("classic", face::Theme::Classic)] {
        let (mut f, mut pic, mut out) = (face::Face::new(7), Pic(vec![0; 480 * 480 * 2]), vec![]);
        f.set_theme(theme);
        // (as the companion draws it, at its own size: tests::updating)
        for style in 1..=3 {
            out.clear();
            for i in 0..700u64 {
                let now = i * 50 / 3;
                if i == 90 { assert!(f.updated(now, [0, 8, 3], style)); }
                f.frame(&mut pic, now, None);
                if i >= 75 { out.extend_from_slice(&pic.0); }
            }
            assert!(!f.showing_off());
            std::fs::write(format!("{dir}/news-{n}-{style}.565"), &out).unwrap();
            (f, pic) = (face::Face::new(7), Pic(vec![0; 480 * 480 * 2]));
            f.set_theme(theme);
        }
    }
    let (mut f, mut pic, mut out) = (face::Face::new(7), Pic(vec![0; 480 * 480 * 2]), vec![]);
    f.set_theme(face::Theme::Flow);
    for i in 0..470u64 {
        let now = i * 50 / 3;
        if i == 120 { f.party(now); }
        f.frame(&mut pic, now, None);
        if i >= 90 { out.extend_from_slice(&pic.0); }
    }
    std::fs::write(format!("{dir}/bot.565"), out).unwrap();
}

/// An update coming in and shown off, in each of the three ways. Films of the companion's face (RGBA 480x480, 30 a second,
/// `<style>-<face>.raw`) and what's heard after it (16 kHz): `UPGRADE=folder cargo test --release updating`. The bot's
/// are made by tools/screen-sim.
#[test]
fn updating() {
    let _alone = alone();
    use crate::face::{Face, Theme, fanfare};
    // the sound is as long as it says, never too loud, and ends quietly; the hatching and the blast are heard as they're seen
    for style in 1..=3u8 {
        let mut pcm = vec![0i16; fanfare::samples(style, 100)];
        fanfare::sound(style, 100, &mut pcm);
        // (the very top of the bang may be cut off)
        let most = pcm.iter().filter(|v| v.abs() >= 32_000).count();
        assert!(most < 50 && pcm.iter().any(|v| v.abs() > 2000), "{style}: {most}");
        assert!(pcm[pcm.len() - 32..].iter().all(|v| v.abs() < 2000), "{style}: cut off");
    }
    for theme in [Theme::Flow, Theme::Mecha, Theme::Classic] {
        for style in 0..=3u8 {
            let mut f = Face::new(7);
            f.set_theme(theme);
            let mut row = vec![0u8; 960];
            // it follows the real percentage, however it comes: slowly, all at once, or given up on
            for (i, pct) in [0, 1, 1, 24, 25, 99, 100, 100, 200].into_iter().enumerate() {
                let now = 1000 + i as u64 * 900;
                f.coming(now, style, Some(pct));
                assert!(f.is_coming());
                let s = f.still::<1>(now, None);
                (0..480).for_each(|y| f.still_row::<1, [u8]>(&s, &mut row, y));
            }
            f.coming(10_000, style, None);
            assert!(!f.is_coming());
            // then it's shown off, until it's over; a question stops it
            assert!(f.updated(11_000, [0, 10, 12], style) && f.showing_off());
            let mut now = 11_000;
            while f.showing_off() {
                now += 40;
                let s = f.still::<1>(now, None);
                (0..480).for_each(|y| f.still_row::<1, [u8]>(&s, &mut row, y));
            }
            assert!((6_000..10_000).contains(&(now - 11_000)));
            assert!(f.updated(30_000, [0, 8, 3], style));
            f.listening(true, 100);
            f.update(30_100, None);
            assert!(!f.showing_off() && !f.updated(30_200, [0, 8, 3], style));
        }
    }
    // each has its sounds while it comes in: levelling up, one for each thing it catches, higher as it fills; the egg, each
    // time it rocks, and stirring in between; the power, a pulse that's stronger each time, and the bursts
    let heard = |style: u8| {
        let mut f = Face::new(7);
        (0..2100u64).filter_map(|i| { f.coming(1000 + i * 10, style, Some((i / 20).min(100) as u8)); f.coming_sound(1000 + i * 10, 190) }).collect::<Vec<u8>>()
    };
    let (level, egg, power) = (heard(1), heard(2), heard(3));
    assert!(level.iter().copied().eq(0..fanfare::PIECES), "{level:?}");
    assert!(egg.iter().copied().filter(|n| *n != fanfare::STIR).eq(fanfare::ROCK..fanfare::STIR) && egg.contains(&fanfare::STIR), "{egg:?}");
    assert!(power.iter().copied().filter(|n| *n >= fanfare::BURST).eq(fanfare::BURST..fanfare::COMING), "{power:?}");
    let pulses: Vec<u8> = power.into_iter().filter(|n| *n < fanfare::BURST).collect();
    assert!(pulses.len() > 20 && pulses.is_sorted() && pulses.iter().all(|n| *n >= fanfare::PULSE), "{pulses:?}");
    let pcm = |n: u8| { let mut v = vec![0i16; fanfare::coming_samples(n)]; fanfare::coming(n, &mut v); v };
    for n in 0..fanfare::COMING {
        let v = pcm(n);
        assert!(v.iter().any(|x| x.abs() > 1000) && v.iter().filter(|x| x.abs() >= 32_000).count() < 20 && v[v.len() - 16..].iter().all(|x| x.abs() < 2500), "{n}");
    }
    let power_of = |n: u8| { let v = pcm(n); v.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / v.len() as f64 };
    assert!(power_of(fanfare::PULSE + 100) > 3.0 * power_of(fanfare::PULSE));
    // a name it hasn't the letters for is left as it was
    let mut f = Face::new(7);
    f.about("Zoë", [0, 8, 2]);
    f.about("A name that's too long for the box", [0, 8, 2]);
    let Ok(dir) = std::env::var("UPGRADE") else { return };
    for n in 0..fanfare::COMING {
        std::fs::write(format!("{dir}/coming-{n}.pcm"), pcm(n).iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    }
    for (name, theme) in [("flow", Theme::Flow), ("mecha", Theme::Mecha)] {
        for style in 1..=3u8 {
            let (mut e, mut out) = (Engine::new(Prefs { theme: theme as u8, own_look: true, playful: false, follow_pointer: false, ..Prefs::default() }), vec![]);
            e.set_side(480);
            for i in 0..600u64 {
                e.tick(1000 + i * 33, None);
            }
            let start = 1000 + 600 * 33;
            let mut i = 0;
            msg(&format!(r#"{{"t":"updated","upgrade":{style}}}"#));
            while i == 0 || e.face.showing_off() {
                e.tick(start + i * 100 / 3, None);
                out.extend_from_slice(e.screen.pm.data());
                i += 1;
            }
            assert!(i > 170, "it wasn't shown");
            std::fs::write(format!("{dir}/{style}-{name}.raw"), out).unwrap();
        }
    }
    for style in 1..=3u8 {
        let mut pcm = vec![0i16; fanfare::samples(style, 0)];
        fanfare::sound(style, 0, &mut pcm);
        std::fs::write(format!("{dir}/{style}.pcm"), pcm.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    }
}

/// Now Playing in place of the face goes away as soon as that's no longer wanted, though the song plays on.
#[test]
fn face_comes_back() {
    let _alone = alone();
    let mut e = Engine::new(Prefs { playful: false, follow_pointer: false, ..Prefs::default() });
    net::change(|s| s.link = net::Link::Online);
    let mut now = 0;
    let mut run = |e: &mut Engine| {
        for _ in 0..40 {
            now += 33;
            e.tick(now, None);
        }
        e.screen.pm.data().to_vec()
    };
    let np = |face: bool| msg(&format!(r#"{{"t":"np","on":true,"mode":"{}","face":{face},"always":false,"song":"A Song","artist":"Someone","album":"","playing":true,"pos":1000,"dur":200000}}"#, if face { "face" } else { "marquee" }));
    let white = |p: &[u8]| p.chunks_exact(4).filter(|c| c[0] > 200 && c[1] > 200 && c[2] > 200).count();
    let before = white(&run(&mut e));
    np(true);
    let song = white(&run(&mut e));
    assert!(song < before / 2, "{before} {song}");
    np(false);
    let after = white(&run(&mut e));
    assert!(after > before / 2, "{before} {song} {after}");
    // on the page of its own, asking for the face brings it back
    msg(r#"{"t":"layout","order":["music"],"start":"face"}"#);
    msg(r#"{"t":"show","page":"music"}"#);
    run(&mut e);
    assert!(white(&e.screen.pm.data().to_vec()) < before / 2);
    msg(r#"{"t":"show","page":"face"}"#);
    // (a blink or a glance can fall on the last frame, so it has a few looks)
    assert!((0..6).any(|_| white(&run(&mut e)) > before / 2));
}

/// The Now Playing banner: off where it's been switched off, and of those joined together only on the main one.
#[test]
fn banner_on_the_main_one() {
    let team = |me: &str, host: &str, off: &str| crate::team::Team::read(&crate::json::parse(&format!(r#"{{"me":"{me}","list":[{{"id":"desk","main":true}},{{"id":"desk2"}},{{"id":"desk3"}},{{"id":"desk4"}}],"groups":[{{"cells":[["desk",0,0],["desk2",1,0]],"host":"{host}"}},{{"cells":[["desk3",0,0],["desk4",1,0]],"host":"desk4"}}],"no_banner":[{off}]}}"#)).unwrap());
    // (the main one, even where the box is another's; the one with the box in a group without it)
    assert!(team("desk", "desk2", "").banner_here() && !team("desk2", "desk2", "").banner_here());
    assert!(team("desk4", "desk", "").banner_here() && !team("desk3", "desk", "").banner_here());
    assert!(!team("desk", "desk", r#""desk""#).banner_here() && !team("desk2", "desk", r#""desk""#).banner_here());
    let _alone = alone();
    let mut e = Engine::new(Prefs { playful: false, follow_pointer: false, ..Prefs::default() });
    net::change(|s| s.link = net::Link::Online);
    let mut now = 0;
    let mut run = |e: &mut Engine| {
        for _ in 0..40 {
            now += 33;
            e.tick(now, None);
        }
        e.screen.pm.data().to_vec()
    };
    let white = |p: &[u8]| p.chunks_exact(4).filter(|c| c[0] > 200 && c[1] > 200 && c[2] > 200).count();
    let before = white(&run(&mut e));
    msg(r#"{"t":"np","on":true,"mode":"face","face":true,"always":false,"song":"A Song","artist":"Someone","album":"","playing":true,"pos":1000,"dur":200000}"#);
    assert!(white(&run(&mut e)) < before / 2);
    // switched off: the face is back, though the song plays on; on again: the song is back
    msg(r#"{"t":"companions","me":"desk","list":[],"groups":[],"no_banner":["desk"]}"#);
    assert!(white(&run(&mut e)) > before / 2);
    msg(r#"{"t":"companions","me":"desk","list":[],"groups":[],"no_banner":[]}"#);
    assert!(white(&run(&mut e)) < before / 2);
    msg(r#"{"t":"np","on":false}"#);
}

/// The app being updated shows on the companion: it follows how much is likely in, makes way for being used, and shows
/// off the new version once it's back. A film of it: `UPGRADE=folder` as above (`app-<style>.raw`).
#[test]
fn app_updating() {
    let _alone = alone();
    let coming = |pct: &str, style: u8| msg(&format!(r#"{{"t":"app_update","pct":{pct},"upgrade":{style}}}"#));
    for style in 1..=3u8 {
        let mut e = Engine::new(Prefs { own_look: true, playful: false, follow_pointer: false, cues: true, ..Prefs::default() });
        e.set_side(480);
        net::with(|s| *s = crate::model::Shared::new());
        net::change(|s| s.link = net::Link::Online);
        let (mut now, mut out) = (1000, vec![]);
        for _ in 0..60 {
            now += 33;
            e.tick(now, None);
        }
        cmds();
        let mut sounds = vec![];
        for i in 0..=1000u32 {
            now += 33;
            coming(&(i / 10).to_string(), style);
            e.tick(now, None);
            assert!(e.face.is_coming(), "{style}: {i}");
            sounds.extend(cmds().into_iter().filter(|c| c.contains("cue")));
            if std::env::var("UPGRADE").is_ok() && i % 3 == 0 {
                out.extend_from_slice(e.screen.pm.data());
            }
        }
        // a sound now and then, but not one that goes on all the time
        assert!((3..=30).contains(&sounds.len()), "{style}: {sounds:?}");
        // a question comes first, then it goes on
        e.ask(now, "What's the time?");
        e.tick(now + 33, None);
        assert!(!e.face.is_coming());
        msg(r#"{"t":"reply","text":"Noon."}"#);
        e.tick(now + 66, None);
        assert!(!e.face.is_coming(), "the answer is up");
        now += 200_000;
        for _ in 0..40 {
            now += 33;
            e.tick(now, None);
        }
        assert!(e.face.is_coming(), "{style}: it didn't go back to it");
        // with its sounds switched off, it's only seen
        net::with(|s| s.upgrade_sound = true);
        msg(r#"{"t":"upgrade","upgrade_sound":false}"#);
        coming("null", style);
        e.tick(now + 1, None);
        cmds();
        for i in 0..=100u32 {
            now += 33;
            coming(&i.to_string(), style);
            e.tick(now, None);
        }
        assert!(e.face.is_coming() && !cmds().iter().any(|c| c.contains("cue")), "{style}: heard");
        msg(r#"{"t":"upgrade","upgrade_sound":true}"#);
        // the build failed: back to normal
        coming("null", style);
        e.tick(now + 33, None);
        assert!(!e.face.is_coming());
        // out of sight, it comes out for the news and only then shows it
        e.hidden = true;
        msg(&format!(r#"{{"t":"updated","from":"0.9.0","upgrade":{style}}}"#));
        e.tick(now + 66, None);
        assert!(!e.face.showing_off() && e.wants_show());
        e.hidden = false;
        e.tick(now + 99, None);
        assert!(e.face.showing_off());
        if let Ok(dir) = std::env::var("UPGRADE") {
            now += 99;
            while e.face.showing_off() {
                now += 33;
                e.tick(now, None);
                out.extend_from_slice(e.screen.pm.data());
            }
            std::fs::write(format!("{dir}/app-{style}.raw"), out).unwrap();
        }
    }
}

/// Left alone for three hours it naps, but wakes for a look round every few minutes; and while it's awake it does
/// something now and then, never one thing on top of another.
#[test]
fn idle_pace() {
    use crate::face::{Face, Mood};
    for seed in [7, 99, 1234] {
        let mut f = Face::new(seed);
        let (mut naps, mut asleep, mut was, mut last) = (vec![], 0u64, Mood::Neutral, 0u64);
        for now in (0..3 * 3_600_000u64).step_by(33) {
            f.update(now, None);
            if f.mood != was {
                if f.mood == Mood::Sleepy {
                    naps.push((now - last) / 1000);
                } else if was == Mood::Sleepy {
                    assert!((230..=375).contains(&((now - last) / 1000)), "a nap of {} s", (now - last) / 1000);
                    asleep += now - last;
                }
                if f.mood == Mood::Sleepy || was == Mood::Sleepy {
                    last = now;
                }
                was = f.mood;
            }
        }
        assert!((18..=32).contains(&naps.len()), "{} naps", naps.len());
        assert!(naps.iter().all(|s| (115..=130).contains(s)), "awake for {naps:?}");
        assert!(asleep < 3 * 3_600_000 * 3 / 4);
    }
}

/// With someone at the PC the companion plays about nine times an hour, and not the moment it's left alone.
#[test]
fn play_pace() {
    let mut p = crate::play::Play::default();
    let (mut starts, mut was) = (vec![], false);
    for now in (1..3 * 3_600_000u64).step_by(33) {
        // talked to for ten minutes in the middle
        let free = !(3_600_000..4_200_000).contains(&now);
        p.tick(now, Some((0.2, 0.2)), ((now / 5000) as i32, 0), free, true, (false, true));
        if p.playing() && !was {
            starts.push(now);
        }
        was = p.playing();
    }
    assert!((24..=42).contains(&starts.len()), "{} games", starts.len());
    assert!(starts.windows(2).all(|w| w[1] - w[0] >= 239_000), "{starts:?}");
    assert!(!starts.iter().any(|t| (3_600_000..4_219_000).contains(t)), "{starts:?}");
}

/// Knocking on the glass. Films of the companion's window (BGRA 520x520), 60 a second, and the sound
/// (16 kHz); the bot's are made by tools/screen-sim: `KNOCK=folder cargo test --release knocking`.
#[test]
fn knocking() {
    let _alone = alone();
    use crate::{face::{Face, Theme, knock}, model::Shared, ui::{Rap, Ui}};
    // each tap is where the eye lands, the sound with it, and it's all quiet before the words
    for hard in [false, true] {
        let mut pcm = vec![0i16; knock::samples(hard, 100)];
        knock::sound(hard, 100, &mut pcm);
        let loud = |a: i32, b: i32| pcm[(a - 100).max(0) as usize * 16..((b - 100) as usize * 16).min(pcm.len())].iter().map(|v| v.unsigned_abs()).max().unwrap();
        for p in knock::taps(hard) {
            assert!(knock::near(hard, p.side >= 0, p.at) >= p.hard - 0.01 && loud(p.at, p.at + 20) > 5000 && loud(p.at - 25, p.at) < 3000, "{hard} {}", p.at);
        }
        let last = knock::taps(hard).last().unwrap().at;
        assert!(last + knock::RING_MS < knock::words(hard).1 && loud(last + 250, last + 320) < 40);
        assert!(pcm.iter().all(|v| v.abs() < 32_000), "too loud");
    }
    let ask = |n: u32, hard: bool| Shared { knock: (hard, "Send the invoice".into(), "Due now".into()), knock_n: n, ..crate::net::with(|_| Shared::new()) };
    let (mut u, mut f) = (Ui::new(), Face::new(7));
    // it waits for a question to be over, then knocks, once
    let s = ask(1, true);
    assert_eq!((u.knock(&s, &mut f, true, true, 1000), u.knock(&s, &mut f, false, true, 2000), u.knock(&s, &mut f, false, true, 2016)), (None, Some(Rap::Knock(true)), None));
    assert_eq!((f.knock_words(4000), f.knock_words(5000)), (None, Some(100)));
    assert!(f.jolt(2310).is_some() && f.jolt(5000).is_none());
    // cut short by a question before it was read: again afterwards. Read: not again
    f.stop_knock(3000);
    assert_eq!(u.knock(&s, &mut f, false, true, 9000), Some(Rap::Knock(true)));
    f.stop_knock(9000 + 6000);
    assert_eq!(u.knock(&s, &mut f, false, true, 16_000), None);
    // something else is on the screen, or it has waited for too long: a card
    assert_eq!(u.knock(&ask(2, false), &mut f, false, false, 20_000), Some(Rap::Card(false)));
    assert_eq!((u.knock(&ask(3, false), &mut f, true, true, 21_000), u.knock(&ask(3, false), &mut f, true, false, 82_000)), (None, Some(Rap::Card(false))));
    // two that had to wait together are both named
    assert_eq!(u.knock(&ask(4, true), &mut f, true, true, 90_000), None);
    assert_eq!(u.knock(&ask(5, false), &mut f, false, false, 90_500), Some(Rap::Card(true)));
    assert_eq!(u.knock_text(), "Send the invoice: Also: Send the invoice");

    let Ok(dir) = std::env::var("KNOCK") else { return };
    const SIDE: usize = 520;
    let (first, second, frames) = (90u64, 90 + 390, 90 + 390 + 420);
    for (name, theme) in [("flow", Theme::Flow), ("mecha", Theme::Mecha)] {
        let mut win = vec![];
        let mut e = Engine::new(Prefs { theme: theme as u8, own_look: true, playful: false, follow_pointer: false, ..Prefs::default() });
        let mut skin = Skin::new(360, 96, false, true);
        e.set_side(skin.side);
        for i in 0..frames {
            let now = 1000 + i * 50 / 3;
            if i == first || i == second {
                let line = if i == first { "Due in 30 minutes" } else { "Due now" };
                msg(&format!(r#"{{"t":"knock","hard":{},"title":"Send the invoice","line":"{line}"}}"#, i == second));
            }
            // touched once it has been read
            let touch = (first + 330..first + 336).contains(&i).then_some((240, 240));
            e.tick(now, touch);
            if i >= first {
                let (y, turn) = e.face.jolt(now).unwrap_or_default();
                let mut px = vec![];
                let y = y * skin.side as f32;
                let (w, h) = (skin.w, skin.h);
                crate::skin::turned(skin.compose(&e.screen.pm, 100), w, h, turn, (0.0, y), SIDE, &mut px);
                win.extend(px.iter().flat_map(|p| p.to_le_bytes()));
            }
        }
        std::fs::write(format!("{dir}/{name}-win.bgra"), win).unwrap();
    }
    let mut pcm = vec![0i16; 16_000 * 14];
    for (at, hard) in [(0, false), ((second - first) as usize * 16_000 / 60, true)] {
        knock::sound(hard, 0, &mut pcm[at..]);
    }
    std::fs::write(format!("{dir}/knock.pcm"), pcm.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
}

/// The mock-up's stickies.
const STICKIES: &str = r#"{"t":"stickies","dark":false,"items":[
 {"id":1,"list":true,"name":"Client Launch","colour":"p","small":false,"body":"","due":"","soon":false,"tasks":[{"id":2,"text":"Final mix approved","done":true,"due":"","soon":true,"ends":null,"left":null},{"id":3,"text":"Export the stems","done":true},{"id":4,"text":"Book the call","done":true},{"id":5,"text":"Send the invoice","done":false,"due":"Due today 17:00","soon":true},{"id":6,"text":"Upload the masters","done":false,"due":"","ends":1766486450,"left":null}]},
 {"id":7,"list":true,"name":"Shopping","colour":"y","tasks":[{"id":8,"text":"Dog food","done":true},{"id":9,"text":"Coffee"},{"id":10,"text":"Wrapping paper"},{"id":11,"text":"Batteries"}]},
 {"id":12,"list":false,"name":"Wi-Fi engineer","colour":"b","body":"Comes Tuesday, between 9 and 12"},
 {"name":"no id"}]}"#;
const NOW: i64 = 1766485000;
fn board() -> crate::sticky::Board {
    crate::sticky::read(&crate::json::parse(STICKIES).unwrap())
}

#[test]
fn sticky_clicks() {
    let _alone = alone();
    use crate::sticky::{Hit, Item, Task, draw, message, read};
    let b = board();
    msg(STICKIES);
    assert_eq!(link::STICKIES.lock().unwrap().take().as_ref(), Some(&b), "kept for the window");
    assert_eq!((b.dark, b.items.len(), b.items[0].tasks[4].ends, b.items[0].tasks[0].left), (false, 3, Some(1766486450), None));
    assert_eq!(b.items.iter().map(Item::ticking).collect::<Vec<_>>(), [true, false, false]);
    assert!(!Item { small: true, ..b.items[0].clone() }.ticking());
    assert!(read(&crate::json::parse(r#"{"t":"stickies"}"#).unwrap()).items.is_empty());
    for k in [1.0, 1.5, 2.0] {
        let p = draw(&b.items[0], false, k, NOW);
        // a point of the sticky in ordinary pixels
        let at = |x: f32, y: f32| p.hit(p.margin as i32 + (x * k) as i32, p.margin as i32 + (y * k) as i32);
        assert_eq!((at(28.0, 55.0), at(28.0, 157.0), at(299.0, 22.0), at(278.0, 22.0)), (Some(Hit::Tick(2, false)), Some(Hit::Tick(5, true)), Some(Hit::Close), Some(Hit::Small(true))));
        assert_eq!((at(100.0, 22.0), at(100.0, 157.0), at(1.0, 1.0), at(-9.0, 100.0)), (Some(Hit::Body), Some(Hit::Body), None, None), "dragged by its title and its words; its shadow isn't it");
        assert_eq!((p.px.len(), p.px[0]), (p.w * p.h, 0));
        assert!(p.px.iter().all(|c| { let a = c >> 24; [c >> 16 & 255, c >> 8 & 255, c & 255].iter().all(|v| *v <= a) }), "premultiplied");
        // the sizes of the mock-up
        let (w, h) = p.size();
        assert!((w as f32 / k - 320.0).abs() < 1.0 && (h as f32 / k - 277.0).abs() < 5.0, "{w} {h} {k}");
        // the same second looks the same, the next one doesn't
        assert!(p.px == draw(&b.items[0], false, k, NOW).px && p.px != draw(&b.items[0], false, k, NOW + 1).px);
    }
    let small = draw(&Item { small: true, ..b.items[0].clone() }, false, 1.0, NOW);
    assert_eq!((small.size(), small.hit(small.margin as i32 + 278, small.margin as i32 + 22)), ((320, 45), Some(Hit::Small(false))));
    // everything the bridge can be asked for is something it can read
    for (h, want) in [(Hit::Close, r#"{"t":"desk_note","id":7,"do":"close"}"#), (Hit::Small(true), r#"{"t":"desk_note","id":7,"do":"small","on":true}"#), (Hit::Tick(8, false), r#"{"t":"desk_note","id":7,"do":"tick","task":8,"done":false}"#)] {
        assert_eq!(serde_json::from_str::<serde_json::Value>(&message(7, h).unwrap()).unwrap(), serde_json::from_str::<serde_json::Value>(want).unwrap());
    }
    assert_eq!(message(7, Hit::Body), None);
    // a long list: ten rows, and what's done makes way first
    let long = Item { id: 1, list: true, tasks: (1..=14).map(|n| Task { id: n, text: format!("Task {n}"), done: n <= 3, ..Task::default() }).collect(), ..Item::default() };
    let p = draw(&long, true, 1.0, NOW);
    let got: Vec<_> = (0..p.h as i32).filter_map(|y| p.hit(p.margin as i32 + 28, y)).filter(|h| matches!(h, Hit::Tick(..))).collect::<Vec<_>>();
    let mut ids: Vec<_> = got.iter().map(|h| if let Hit::Tick(n, _) = h { *n } else { 0 }).collect();
    ids.dedup();
    assert_eq!(ids, (4..=13).collect::<Vec<_>>());
    // a long note stops at twelve lines, and neither a huge word nor an empty one is any trouble
    let note = |body: &str| draw(&Item { id: 1, body: body.into(), ..Item::default() }, false, 1.0, NOW).size();
    assert!(note(&"word ".repeat(300)).1 == note(&"w".repeat(3000)).1 && note(&"word ".repeat(300)).1 < 330 && note("").1 < 90);
    for i in &b.items {
        draw(&Item { name: "A name that is much too long for the space there is".into(), tasks: vec![Task { id: 1, text: "x".repeat(200), due: "Overdue: Wed 30 Dec 17:00".into(), left: Some(35999), ..Task::default() }], ..i.clone() }, true, 0.75, NOW);
    }
}

#[test]
fn sticky_places() {
    use crate::sticky::{fresh, home};
    let a = (0, 0, 1920, 1040);
    assert_eq!(home((500, 300), (320, 280), a, 1.0), (500, 300));
    assert_eq!(home((1800, 900), (320, 280), a, 1.0), (1800, 900), "partly off is fine: its title can be reached");
    assert_eq!(home((-200, 300), (320, 280), a, 1.0), (-200, 300));
    for lost in [(2600, 200), (-1500, 300), (500, 1300), (500, -400), (1900, 200)] {
        let (x, y) = home(lost, (320, 280), a, 1.0);
        assert!(x >= 0 && y >= 0 && x + 320 <= 1920 && y + 280 <= 1040, "{lost:?}");
    }
    assert_eq!(home((9999, 9999), (3000, 2000), a, 1.0), (0, 0), "bigger than the screen: its corner shows");
    // new ones: clear of the companion and of each other for as long as there's room
    for (a, k) in [(a, 1.0), ((-2560, 100, 0, 1500), 1.5)] {
        let (w, h) = ((320.0 * k) as i32, (280.0 * k) as i32);
        let bot = (a.2 - (320.0 * k) as i32, a.3 - (320.0 * k) as i32, a.2 - 16, a.3 - 16);
        let mut taken = vec![bot];
        for n in 0..60 {
            let (x, y) = fresh((w, h), &taken, a, k);
            assert!(x >= a.0 && y >= a.1 && x + w <= a.2 && y + h <= a.3, "{n}: {x} {y}");
            let over = |t: &(i32, i32, i32, i32)| x < t.2 && x + w > t.0 && y < t.3 && y + h > t.1;
            assert!(!over(&bot), "{n} covers the companion");
            assert!(n >= 6 || !taken.iter().any(over), "{n} covers another");
            taken.push((x, y, x + w, y + h));
        }
    }
    // remembered, the last one moved at the end, and never too many
    let mut p = Prefs { stickies: vec![(1, 5, 6), (2, -300, 40)], ..Prefs::default() };
    p.put_sticky(1, (7, 8));
    assert_eq!((p.stickies.clone(), p.sticky(2), p.sticky(3)), (vec![(2, -300, 40), (1, 7, 8)], Some((-300, 40)), None));
    assert_eq!(Prefs::from_json(&p.to_json()), p);
    for n in 0..400 {
        p.put_sticky(n, (0, 0));
    }
    assert_eq!((p.stickies.len(), p.sticky(399)), (300, Some((0, 0))));
}

/// `SHOTS=folder cargo test --release sticky_shots` saves them there, in both looks.
#[test]
fn sticky_shots() {
    let Ok(dir) = std::env::var("SHOTS") else { return };
    let mut b = board();
    b.items.push(crate::sticky::Item { small: true, colour: "g".into(), name: "Set List".into(), id: 13, ..b.items[0].clone() });
    let mut all = vec![];
    for dark in [false, true] {
        for i in &b.items {
            let p = crate::sticky::draw(i, dark, 2.0, NOW);
            all.push((format!("sticky-{}-{}", i.id, if dark { "dark" } else { "colour" }), p.w, p.h, p.px));
        }
    }
    for (n, w, h, px) in all {
        std::fs::write(format!("{dir}/{n}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    }
}

/// On the battery it only looks about: nothing played by itself, and it sleeps till it's woken.
#[test]
fn saves_the_battery() {
    use crate::face::{Face, Mood};
    let mut f = Face::new(7);
    f.calm = true;
    for now in (0..3_600_000u64).step_by(33) {
        f.update(now, None);
        assert!(matches!(f.mood, Mood::Neutral | Mood::Yawn | Mood::Sleepy), "{:?} at {now}", f.mood);
        assert!(now < 130_000 || f.mood == Mood::Sleepy);
    }
    f.wake_up(3_600_000);
    f.update(3_600_033, None);
    assert_eq!(f.mood, Mood::Neutral);
}

/// The big ones of an update, just for fun: each comes to an end by itself, and gives way to anything that matters.
#[test]
fn treats() {
    let _alone = alone();
    use crate::{face::{Face, Mood}, model::Idle};
    let from = |n: u32| {
        let mut f = Face::new(7);
        f.set_idle(Idle { off: 0xFFFF_FFFF, ..Idle::default() }, 0);
        (0..3000u64).step_by(33).for_each(|t| f.update(t, None));
        f.show_idle(n, 3000);
        (3000..6000u64).step_by(33).for_each(|t| f.update(t, None));
        assert!(f.showing_off() && !f.is_coming(), "{n}: it isn't an update");
        f
    };
    for n in Idle::TREATS {
        let mut f = from(n);
        let mut t = 6000;
        while f.showing_off() {
            t += 33;
            assert!(t < 25_000, "{n}");
            f.update(t, None);
        }
        assert!(t > 11_000 && f.mood == Mood::Neutral, "{n} {t}");
        // something's to be seen there
        let mut f = from(n);
        f.room = false;
        f.update(6033, None);
        assert!(!f.showing_off());
        // it's told how to look
        let mut f = from(n);
        f.react(Mood::Love, 6000, 1000);
        f.update(6033, None);
        assert!(!f.showing_off() && f.mood == Mood::Love);
        // another one is tried
        let mut f = from(n);
        f.show_idle(0, 6000);
        f.update(6033, None);
        assert!(!f.showing_off() && f.mood == Mood::Laugh);
        // a real update
        let mut f = from(n);
        f.coming(6000, 1, Some(5));
        assert!(f.is_coming());
        (6000..30_000u64).step_by(33).for_each(|t| f.update(t, None));
        assert!(f.is_coming(), "it waits for that");
        // it was touched: it's wide awake afterwards
        let mut f = from(n);
        f.update(6033, Some((240, 240)));
        assert!(!f.showing_off());
    }
    // saved before there were these lists
    let old = crate::grp::Settings::from_json(&serde_json::json!({"parts": 5, "dislike_idle": 0}));
    assert_eq!(old.parts, 5 | 16 | 32 | 64);
    let new = crate::grp::Settings { parts: 5, ..Default::default() };
    assert_eq!(crate::grp::Settings::from_json(&new.to_json()).parts, 5);
}

/// The idle animations as chosen in the app: how often, how many at a time, and only the ones that are on.
#[test]
fn idle_choices() {
    let _alone = alone();
    use crate::{face::{Face, Mood}, model::Idle};
    // three hours of it: when it laughed, yawned and slept
    let run = |idle: Idle| {
        let mut f = Face::new(7);
        f.set_idle(idle, 0);
        let (mut laughs, mut yawns, mut slept, mut was) = (vec![], 0, 0, Mood::Neutral);
        for now in (0..3 * 3_600_000u64).step_by(33) {
            f.update(now, None);
            if f.mood != was {
                match f.mood {
                    Mood::Laugh => laughs.push(now / 1000),
                    Mood::Yawn => yawns += 1,
                    Mood::Sleepy => slept += 1,
                    Mood::Neutral => {}
                    m => panic!("{m:?} is off"),
                }
                was = f.mood;
            }
        }
        (laughs, yawns, slept)
    };
    let naps = 1 << Idle::NAPS;
    let big = Idle::TREATS.fold(0, |m, n| m | 1 << n);
    let only_laugh = 0x3FE | big;
    let (l, y, z) = run(Idle { off: only_laugh | naps, ..Idle::default() });
    assert_eq!((y, z), (0, 0));
    assert!((280..=340).contains(&l.len()) && l.windows(2).all(|w| (24..=46).contains(&(w[1] - w[0]))), "{}", l.len());
    // seldom, three at a time
    let (l, ..) = run(Idle { every: 300, many: 3, off: only_laugh | naps, ..Idle::default() });
    assert!((90..=125).contains(&l.len()), "{}", l.len());
    assert!(l.windows(2).all(|w| (4..=7).contains(&(w[1] - w[0])) || (210..=390).contains(&(w[1] - w[0]))), "{l:?}");
    // seldom, with naps: it stays up long enough to do it
    let (l, _, z) = run(Idle { every: 300, off: only_laugh, ..Idle::default() });
    assert!(l.len() >= 12 && z >= 10, "{} {z}", l.len());
    // all off: nothing but the yawns before a nap
    let (l, y, z) = run(Idle { off: 0x3FF | big, ..Idle::default() });
    assert!(l.is_empty() && z > 15 && y >= z, "{y} {z}");
    // a nap it's in when they're switched off ends
    let mut f = Face::new(7);
    f.set_idle(Idle { off: big, ..Idle::default() }, 0);
    let mut at = 0;
    while f.mood != Mood::Sleepy {
        at += 33;
        assert!(at < 400_000);
        f.update(at, None);
    }
    f.set_idle(Idle { off: 0x7FF, ..Idle::default() }, at);
    (at..at + 200).step_by(33).for_each(|t| f.update(t, None));
    assert_eq!(f.mood, Mood::Neutral);

    // the games: only the dance, about every ten minutes; then none
    for (off, some) in [(0x7F & !(1 << 2), true), (0x7F, false)] {
        let mut p = crate::play::Play::default();
        p.set_idle(Idle { play_every: 10, off: off << Idle::GAMES, ..Idle::default() }, 0);
        let (mut starts, mut was) = (0, false);
        for now in (1..3 * 3_600_000u64).step_by(33) {
            p.tick(now, None, ((now / 5000) as i32, 0), true, true, (false, true));
            starts += (p.playing() && !was) as u32;
            was = p.playing();
            assert!(p.tip.is_none(), "only the dance is on");
        }
        assert!(if some { (12..=24).contains(&starts) } else { starts == 0 }, "{starts}");
    }

    // and as the bridge says it
    let v = crate::json::parse(r#"{"t":"idle","idle":{"every":60,"many":2,"off":66560,"play_every":8}}"#).unwrap();
    let was = crate::net::with(|s| s.idle);
    crate::proto::handle(&v);
    assert_eq!(crate::net::with(|s| s.idle), Idle { every: 60, many: 2, off: 1 << 10 | 1 << 16, play_every: 8, pace: 100 });
    crate::net::change(|s| s.idle = was);
}

/// Chats are kept, found, carried on and deleted; the side bar and the history draw and can be clicked.
/// `HISTORY=folder cargo test --release history` saves pictures.
#[test]
fn history() {
    let _alone = alone();
    use crate::{chat::{Chat, SIDE_W, View, Zone}, chats::Store};
    let file = std::env::temp_dir().join("deskbot_chats_test.json");
    let _ = std::fs::remove_file(&file);
    let mut s = Store::load(file.clone());
    let day = 86_400;
    let now = crate::chats::now();
    let old = s.put(None, Some("Train times to Leeds?"), None, "The 08:15 gets in first.", now - 3 * day);
    s.current = None;
    let a = s.put(None, Some("What's the tallest mountain in Wales?"), None, "Yr Wyddfa,", now - 100);
    assert_eq!(s.put(Some(a), Some("What's the tallest mountain in Wales?"), None, "Yr Wyddfa, at 1,085 metres.", now - 99), a, "the answer grew");
    s.put(None, Some("And how long to walk up?"), None, "Five to seven hours.", now);
    assert_eq!((s.all.len(), s.all[0].turns.len(), s.find("LEEDS").count(), s.find("").count()), (2, 2, 1, 2));
    s.save();
    assert_eq!(Store::load(file.clone()).all, s.all);
    // that there were pictures is known even when they aren't kept, or have been deleted
    let mut p = Store::load(file.clone());
    p.with_pics(a);
    p.drop_pics(&[a]);
    p.save();
    assert!(Store::load(file.clone()).get(a.0).is_some_and(|c| c.had_pics()) && !s.get(a.0).unwrap().had_pics());
    for n in 0..120 {
        p.current = Some(a.0);
        p.put(None, Some("And then?"), None, "This.", now + n);
    }
    assert!(p.get(a.0).unwrap().had_pics(), "the question itself is long gone");
    assert_eq!(crate::chats::day(0, 0, 0), "Today");
    assert_eq!((crate::chats::day(1_797_984_000, 1_797_984_000 + 3 * day, 0), crate::chats::clock(1_797_984_000 + 50_700, 0)), ("Wednesday 23 December".into(), "14:05".into()));

    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.chats = s;
    cmds();
    e.carry_on(old.0);
    assert_eq!((e.log.len(), e.chats.current), (1, Some(old.0)));
    assert!(cmds().iter().any(|c| c.contains("chat_load") && c.contains("Leeds") && c.contains("\"pics\":false")));
    e.chats.with_pics(old);
    e.carry_on(old.0);
    assert!(cmds().iter().any(|c| c.contains("chat_load") && c.contains("\"pics\":true")));
    e.new_chat();
    assert!(e.chats.current.is_none() && e.log.is_empty() && e.chats.all.len() == 2);

    e.chats.current = Some(a.0);
    let mut c = Chat::new((400, 580));
    let face = tiny_skia::Pixmap::new(Chat::face_side(192) as u32, Chat::face_side(192) as u32).unwrap();
    let mut px = vec![];
    for (name, slide, view) in [("side", SIDE_W, View::Chat), ("sliding", SIDE_W / 2.0, View::Chat), ("list", 0.0, View::List), ("one", 0.0, View::One(old.0))] {
        c.slide = slide;
        c.show(view);
        c.data = e.chat_data(view, "", "Claude");
        c.draw(&[crate::engine::Entry { you: Some("Hello".into()), text: Some("Hi".into()), at: "14:05".into(), ..Default::default() }], &face, "Ready", "Claude", 0, 192, &mut px);
        let (w, h) = c.window(192);
        assert_eq!(px.len(), w * h);
        let zones: Vec<Zone> = (0..h as i32).step_by(6).flat_map(|y| (0..w as i32).step_by(6).map(move |x| (x, y))).map(|(x, y)| c.hit(x, y)).collect();
        let has = |z: Zone| zones.contains(&z);
        assert!(has(Zone::Side) && has(Zone::Field), "{name}");
        match name {
            "side" => assert!(has(Zone::History) && has(Zone::ThisChat) && has(Zone::Open(old.0))),
            "list" => assert!(has(Zone::Back) && has(Zone::Open(old.0)) && has(Zone::Open(a.0))),
            "one" => assert!(has(Zone::Carry(old.0)) && has(Zone::Delete(old.0))),
            _ => {}
        }
        if let Ok(dir) = std::env::var("HISTORY") {
            std::fs::write(format!("{dir}/{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    }
    e.delete_chat(old.0);
    assert_eq!(Store::load(file.clone()).all.len(), 1);
    let _ = std::fs::remove_file(&file);
}

#[test]
fn the_box_animations() {
    use crate::{chat::Chat, engine::Entry};
    use crate::acts::{KINDS, Kind, Picker, Run, Settings, Shove};
    let _a = alone();
    // ---- the settings go to disk and back, and the app's names are understood
    let mut s = Settings::default();
    for (k, v) in [("chance", 60), ("pick", 2), ("repeat", 0), ("speed", 150), ("sounds", 0), ("news", 40)] {
        s.set(k, v);
    }
    s.set_list("likes", ["K1", "T3", "nonsense", "T3"].into_iter());
    s.set_list("dislikes", ["K5", "M2"].into_iter());
    s.set_list("off", ["think", "T1", "moves"].into_iter());
    assert!(s.likes == ["K1", "T3"] && s.dislikes == ["K5", "M2"] && s.off == ["think", "moves"]);
    assert_eq!(Settings::from_json(&s.to_json()), s);
    let p = Prefs { anim: s.clone(), ..Default::default() };
    assert_eq!(Prefs::from_json(&p.to_json()).anim, s);
    // (what was chosen before there were films is still chosen, and isn't read again once it has been saved)
    let old = Settings::from_json(&serde_json::json!({"chance": 60, "like": 2, "dislike": 33}));
    assert!(old.likes == ["K1"] && old.dislikes == ["K0", "K5"] && old.chance == 60 && old.sounds && old.news == 100);
    let kept = old.to_json();
    assert!(kept.get("like").is_none() && Settings::from_json(&kept) == old);
    // ---- disliked ones never play, nothing twice in a row, all the others get their turn, and off means off
    let mut pick = Picker::new(7);
    let always = Settings { chance: 100, ..Default::default() };
    let mut was = None;
    let mut all = std::collections::HashSet::new();
    let no_lights = Settings { dislikes: vec!["K5"], ..always.clone() };
    for _ in 0..600 {
        let k = pick.chance("clear", false, &no_lights).unwrap();
        assert!(k != "K5" && Some(k) != was);
        was = Some(k);
        all.insert(k);
    }
    assert_eq!(all.len(), crate::acts::pool("clear", false).len() - 1);
    assert!(all.contains("K3") && all.contains("T1"));
    let turns = Settings { pick: 1, ..always.clone() };
    let l = crate::acts::pool("clear", false);
    let got: Vec<_> = (0..l.len()).filter_map(|_| pick.chance("clear", false, &turns)).collect();
    let from = l.iter().position(|k| *k == got[0]).unwrap();
    assert!(got.iter().enumerate().all(|(i, k)| *k == l[(from + i) % l.len()]), "{got:?}");
    let liked = Settings { pick: 2, no_repeat: false, likes: vec!["T1"], ..always.clone() };
    let n = (0..3000).filter(|_| pick.chance("clear", false, &liked) == Some("T1")).count();
    assert!((n as f64 / 3000.0 - 3.0 / (l.len() + 2) as f64).abs() < 0.05, "{n}");
    // (several who share a box have films, but not the older ones)
    assert!((0..200).filter_map(|_| pick.chance("clear", true, &always)).all(|k| k.starts_with('T')));
    assert_eq!(pick.after_reply("Thanks, that's perfect!", false, &Settings::default()), Some("K2"));
    assert_ne!(pick.after_reply("Thanks, that's perfect!", false, &Settings { dislikes: vec!["K2"], ..always.clone() }), Some("K2"));
    assert_eq!(pick.after_reply("What's a tandem?", false, &Settings { chance: 0, ..Default::default() }), None);
    assert!(pick.after_reply("What's a tandem?", false, &always).is_some_and(|k| crate::acts::pool("reply", false).contains(&k)));
    for none in [Settings { on: false, ..always.clone() }, Settings { off: vec!["reply", "clear", "timer", "moves"], ..always.clone() }] {
        assert!(pick.after_reply("thank you", false, &none).is_none() && pick.chance("clear", false, &none).is_none() && pick.news("timer", &none).is_none());
        assert!(Shove::pick(true, &mut pick, &none).is_none());
    }
    assert!(pick.news("timer", &Settings { chance: 0, ..always.clone() }).is_some() && pick.news("timer", &Settings { news: 0, ..always }).is_none());
    let some = Settings { dislikes: vec!["M0", "M2", "M4"], ..Default::default() };
    assert!((0..20).all(|_| Shove::pick(true, &mut pick, &some) == Some(Shove::Stomp) && Shove::pick(false, &mut pick, &some) == Some(Shove::Lasso)));
    // every film can be chosen for what it's for, and is told apart
    let mut ids: Vec<_> = crate::acts::PARTS.iter().flat_map(|p| crate::acts::pool(p, false)).collect();
    assert_eq!(ids.len(), crate::film::ALL.iter().filter(|s| s.when != crate::film::When::Nonet).count() + 5);
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), crate::film::ALL.iter().filter(|s| s.when != crate::film::When::Nonet).count() + 5);
    // ---- every side bar move starts and ends with the eyes at rest and the bar home, in its corner all along
    for how in [Shove::Barge, Shove::Stomp, Shove::Slam, Shove::Lasso, Shove::Magnet] {
        let rest = crate::acts::REST;
        let button = Chat::new((400, 580)).stomp_on();
        let (a, z) = (how.at(0.0, &rest, button), how.at(how.length(), &rest, button));
        let ends = if how.opens() { (0.0, 1.0) } else { (1.0, 0.0) };
        assert!((a.out - ends.0).abs() < 0.01 && (z.out - ends.1).abs() < 0.01, "{how:?} {} {}", a.out, z.out);
        for i in 0..=(how.length() * 100.0) as i32 {
            for e in how.at(i as f32 / 100.0, &rest, button).eyes {
                if how == Shove::Stomp {
                    // all the way down to the button, but never out of the box
                    assert!(e.x - e.w / 2.0 > 2.0 && e.x + e.w / 2.0 < 400.0 && e.y - e.h / 2.0 > 0.0 && e.y + e.h / 2.0 < button.1 + 6.0, "{how:?} at {i}: {e:?}");
                    continue;
                }
                assert!(e.x - e.w / 2.0 > 195.0 && e.x + e.w / 2.0 < 400.0 && e.y - e.h / 2.0 > -6.0 && e.y + e.h / 2.0 < 120.0, "{how:?} at {i}: {e:?}");
            }
        }
    }
    // ---- the stomp lands on the side bar's button, and the window shakes then, once
    let (button, rest) = (Chat::new((400, 580)).stomp_on(), crate::acts::REST);
    for e in Shove::Stomp.at(0.84, &rest, button).eyes {
        assert!((e.x - button.0).abs() < 25.0 && (e.y + e.h / 2.0 - button.1 - 5.0).abs() < 1.0, "{e:?} on {button:?}");
    }
    let knocks: Vec<f32> = (0..170).map(|i| Shove::Stomp.knock(i as f32 / 100.0).1).collect();
    assert!(knocks[..=84].iter().all(|y| *y == 0.0) && knocks[86] > 1.0 && knocks[103..].iter().all(|y| y.abs() < 0.01) && knocks.iter().all(|y| *y >= -0.01));
    // ---- Hop Down's shake starts as they land
    let mut hop = Run::new(Kind::Hop, vec![]);
    hop.t = 1.27;
    assert_eq!(hop.jolt(), (0.0, 0.0));
    hop.t = 1.29;
    assert!(hop.jolt().1 > 4.0);
    // ---- and pictures: every animation paints over a real box, at three scales
    let dir = std::env::var("SHOTS").ok();
    for dpi in [96, 144] {
        let mut e = Engine::new(Prefs::default());
        let side = Chat::face_side(dpi);
        e.set_side(side);
        for t in 0..90 {
            e.tick(t * 16, None);
        }
        let entry = |q: &str, a: &str| Entry { you: Some(q.into()), text: Some(a.into()), at: "14:05".into(), ..Default::default() };
        let log = vec![entry("How long does it take to walk up?", "About five to seven hours there and back."), entry("Is there parking at the start?", "Yes, at Llanberis. It fills up early, so aim to arrive by nine.")];
        let mut c = Chat::new((400, 580));
        c.rest_px = e.eyes_at_rest(side, true);
        assert!(c.rest_px.is_some(), "the eyes weren't found");
        c.look = e.eyes();
        let mut px = vec![];
        c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
        let (w, h) = c.window(dpi);
        let plain = px.clone();
        let pieces = c.pieces().len();
        assert!(pieces > 20, "{pieces} pieces at {dpi}");
        let save = |name: String, px: &[u32]| {
            let w = px.len() / h;
            if let Some(d) = &dir {
                let raw: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
                std::fs::write(format!("{d}/{name}-{w}x{h}.raw"), raw).unwrap();
            }
        };
        for kind in KINDS {
            let pieces = if kind.clears() { c.pieces() } else { vec![] };
            c.act = None;
            c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
            let pieces = if kind.clears() { c.pieces() } else { pieces };
            c.act = Some(Run::new(kind, pieces));
            let after: &[Entry] = if kind.clears() { &[] } else { &log };
            for f in [0.1, 0.28, 0.4, 0.55, 0.7, 0.85] {
                c.act.as_mut().unwrap().t = kind.length() * f;
                c.draw(after, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
                assert_eq!(px.len(), w * h);
                save(format!("act-{}-{dpi}-{}", kind as u8, (f * 100.0) as u8), &px);
            }
            assert!(!c.act.as_ref().unwrap().done());
            c.act = None;
        }
        c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
        assert!(px.len() == plain.len());
        for how in [Shove::Barge, Shove::Stomp, Shove::Lasso, Shove::Magnet] {
            c.slide = if how.opens() { 118.0 } else { 236.0 };
            for f in [0.15, 0.35, 0.55] {
                c.shove = Some((how, how.length() * f));
                c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
                save(format!("shove-{}-{dpi}-{}", how as u8, (f * 100.0) as u8), &px);
            }
        }
        // the moments that matter: the stamp and just after, the breath, the dark and the light, the button
        c.shove = None;
        for (kind, at) in [(Kind::Hop, 1.26), (Kind::Hop, 1.29), (Kind::Hop, 1.4), (Kind::Breath, 2.1), (Kind::Breath, 2.6), (Kind::Lights, 1.7), (Kind::Lights, 3.3)] {
            c.slide = 0.0;
            c.act = None;
            c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
            c.act = Some(Run::new(kind, c.pieces()));
            c.act.as_mut().unwrap().t = at;
            c.draw(&[], &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
            save(format!("key-{kind:?}-{dpi}-{}", (at * 100.0f32).round()), &px);
        }
        c.act = None;
        for at in [0.44, 0.7, 0.84, 0.95, 1.25] {
            c.slide = (Shove::Stomp.at(at, &crate::acts::REST, c.stomp_on()).out * 236.0).round();
            c.shove = Some((Shove::Stomp, at));
            c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
            save(format!("key-Stomp-{dpi}-{}", (at * 100.0f32).round()), &px);
        }
        c.shove = None;
        c.slide = 0.0;
    }
}

#[test]
fn the_little_bar() {
    use crate::spring;
    let _a = alone();
    let dir = std::env::var("SHOTS").ok();
    let mut e = Engine::new(Prefs::default());
    let skin = Skin::new(280, 96, false, true);
    let tall = Skin::new(280, 96, true, true);
    let small = skin.w - 2 * skin.margin;
    let extra = (tall.body.h - tall.body.w).round();
    let field = tall.field.map(|f| crate::skin::R { x: f.x - tall.margin as f32, y: f.y - tall.margin as f32, ..f });
    assert!(extra > 20.0 && field.is_some());
    let s = spring::Sizes { small: small as f32, box_: (small as f32, small as f32), bar: extra };
    let (w, h) = (small + 80, small + extra as usize + 100);
    let mut px = vec![];
    for (name, up, len) in [("up", true, spring::BAR_UP), ("down", false, spring::BAR_DOWN)] {
        for f in [0.12, 0.3, 0.45, 0.6, 0.75, 0.95] {
            let p = if up { s.bar_open(len * f) } else { s.bar_shut(len * f) };
            let eyes = spring::eyes(&p, len * f, len, None, None);
            spring::draw(&p, e.eyes(), eyes, None, field, &[0], 1, 1.0, (w, h), ((w - 40) as f32, (40.0f32 + p.h).round()), &mut px);
            if let Some(d) = &dir {
                let raw: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
                std::fs::write(format!("{d}/bar{name}-96-{}-{w}x{h}.raw", (f * 100.0) as u8), raw).unwrap();
            }
        }
    }
    e.settle(false);
}

/// Films of the lasso and the magnet, to look at: `SIDE_FILM=folder cargo test --release side_films` saves raw BGRA frames there.
#[test]
fn side_films() {
    let Ok(dir) = std::env::var("SIDE_FILM") else { return };
    use crate::acts::Shove;
    use crate::{chat::Chat, engine::Entry};
    let _a = alone();
    let dpi = 144;
    let mut e = Engine::new(Prefs::default());
    e.set_side(Chat::face_side(dpi));
    for t in 0..90 {
        e.tick(t * 16, None);
    }
    let entry = |q: &str, a: &str| Entry { you: Some(q.into()), text: Some(a.into()), at: "14:05".into(), ..Default::default() };
    let log = vec![entry("How long does it take to walk up?", "About five to seven hours there and back."), entry("Is there parking at the start?", "Yes, at Llanberis. It fills up early, so aim to arrive by nine.")];
    let mut c = Chat::new((400, 580));
    c.rest_px = e.eyes_at_rest(Chat::face_side(dpi), true);
    c.look = e.eyes();
    let mut px = vec![];
    c.slide = 236.0;
    c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
    let (full, h) = c.window(dpi);
    for how in [Shove::Lasso, Shove::Magnet] {
        let mut out = vec![];
        // half a second of stillness either side
        for n in 0..=((how.length() + 1.0) * 30.0) as i32 {
            let t = n as f32 / 30.0 - 0.5;
            let on = t >= 0.0 && t < how.length();
            let at = t.clamp(0.0, how.length());
            c.slide = (how.at(at, &crate::acts::REST, c.stomp_on()).out * 236.0).round();
            c.shove = on.then_some((how, at));
            c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
            // the window is widest with the bar out: keep its right edge still
            let w = px.len() / h;
            for y in 0..h {
                for x in 0..full {
                    let p = if x + w >= full { px[y * w + x + w - full] } else { 0 };
                    let a = p >> 24;
                    // over the desktop's grey (the picture is premultiplied)
                    let over = |s: u32, bg: u32| (s + bg * (255 - a) / 255).min(255) as u8;
                    out.extend_from_slice(&[over(p & 255, 112), over(p >> 8 & 255, 98), over(p >> 16 & 255, 90), 255]);
                }
            }
        }
        std::fs::write(format!("{dir}/{how:?}-{full}x{h}.raw"), out).unwrap();
    }
}

/// Starting up and shutting down: every one of them, on the bot and in the Companion's window.
/// `SHOWS=folder cargo test --release shows` saves the frames, raw BGRA, 30 a second.
#[test]
fn shows() {
    let _alone = alone();
    use crate::face::shows::{Show, Window};
    use crate::genie::Path;
    let dir = std::env::var("SHOWS").ok();
    let mut skin = Skin::new(224, 96, false, true);
    let (w, h) = (skin.w, skin.h);
    let path = Path::new((400.0, 156.0, w as f32, h as f32), (508.0, 416.0), 1.0);
    let (ax, ay, aw, ah) = path.area();
    let (sw, sh) = (720usize, 440usize);
    let lit = |e: &Engine| e.screen.pm.data().chunks_exact(4).filter(|p| p[0] > 128).count();
    for kind in 0..4u8 {
        for window in [true, false] {
            for opening in [true, false] {
                let mut e = Engine::new(Prefs::default());
                e.set_side(if window { skin.side } else { 240 });
                e.prefs.playful = false;
                e.prefs.follow_pointer = false;
                net::change(|s| s.link = net::Link::Online);
                let mut now = 5000;
                while now < 6000 { now += 10; e.tick(now, None); }
                e.face.enter(Show::new(kind, opening, now, 100, window, 7));
                let (mut out, mut all, mut n, mut last) = (vec![], vec![], 0, 0);
                let (begun, mut gone, mut out_at) = (now, false, vec![]);
                loop {
                    e.tick(now, None);
                    let Some(show) = e.face.show().copied() else { break };
                    let t = show.t(now);
                    last = lit(&e);
                    if window {
                        let px = skin.compose(&e.screen.pm, 100).to_vec();
                        let does = show.window(t);
                        gone = path.show(&px, w, h, does, &mut out);
                        if let Window::Pour(p) = does { out_at.push(p); }
                        if dir.is_some() {
                            let mut scene = vec![0xFFB0B0B0u32; sw * sh];
                            for y in 0..ah { for x in 0..aw {
                                let (gx, gy) = (ax + x as i32, ay + y as i32);
                                if gx >= 0 && gy >= 0 && (gx as usize) < sw && (gy as usize) < sh {
                                    let (c, b) = (out[y * aw + x], &mut scene[gy as usize * sw + gx as usize]);
                                    let a = 255 - (c >> 24);
                                    *b = (0..3).fold(0xFF << 24, |o, i| o | ((c >> (8 * i) & 255) + (*b >> (8 * i) & 255) * a / 255).min(255) << (8 * i));
                                }
                            } }
                            all.extend(scene.iter().flat_map(|p| p.to_le_bytes()));
                        }
                    } else {
                        gone = show.over(t);
                        all.extend(e.screen.pm.data().chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 255]));
                    }
                    n += 1;
                    if gone && !opening { break; }
                    assert!(now - begun < 12_000, "{kind} {opening} never ends");
                    now += 33;
                }
                let took = (now - begun) as f32 / 1000.0;
                eprintln!("kind {kind} opening {opening} window {window}: {took:.2} s, {n} frames");
                if opening {
                    // it hands over to the usual eyes without a jump
                    let usual = lit(&e);
                    assert!(last.abs_diff(usual) * 50 < usual, "{kind}: {last} lit, usually {usual}");
                    assert!(took < 9.0);
                } else {
                    assert!(gone);
                    if !window { assert_eq!(last, 0, "{kind} is still on the bot's screen"); }
                    if window { assert!(out.iter().all(|p| *p == 0), "{kind} is still there"); }
                }
                if let Some(d) = &dir {
                    let (a, b) = if window { (sw, sh) } else { (240, 240) };
                    std::fs::write(format!("{d}/{kind}-{}-{a}x{b}.bgra", if opening { "open" } else { "shut" }), &all).unwrap();
                }
            }
        }
    }
}

/// Which one plays: the switches, the chance, turns, favourites, and never one that's disliked.
#[test]
fn choosing_shows() {
    use crate::face::shows::Settings;
    let mut roll = 12345u32;
    let mut next = || { roll = roll.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); roll >> 4 };
    let mut s = Settings::default();
    let got: Vec<u8> = (0..400).map(|_| s.choose(true, next()).unwrap()).collect();
    assert!((0..4).all(|k| got.contains(&k)) && got.windows(2).all(|w| w[0] != w[1]));
    s.pick = 1;
    let t: Vec<u8> = (0..8).map(|_| s.choose(true, next()).unwrap()).collect();
    assert!(t.windows(2).all(|w| w[1] == (w[0] + 1) % 4), "{t:?}");
    s = Settings { dislike: 0b1101, ..s };
    assert!((0..20).all(|_| s.choose(false, next()) == Some(1)));
    s = Settings { dislike: 15, ..s };
    assert_eq!(s.choose(true, next()), None);
    s = Settings { pick: 2, like: 0b10, no_repeat: false, ..Settings::default() };
    let n = (0..600).filter(|_| s.choose(true, next()) == Some(1)).count();
    assert!((230..370).contains(&n), "{n}");
    s = Settings { chance: 50, ..Settings::default() };
    let n = (0..600).filter(|_| s.choose(true, next()).is_some()).count();
    assert!((230..370).contains(&n), "{n}");
    for off in [Settings { on: false, ..Settings::default() }, Settings { start: false, ..Settings::default() }, Settings { chance: 0, ..Settings::default() }] {
        assert_eq!({ off }.choose(true, next()), None);
    }
    assert!(Settings { start: false, ..Settings::default() }.choose(false, next()).is_some());
}

/// Meeting mode's sign and a focus session's ring on the Companion, the same as the bot's. `SHOTS=folder` saves them.
#[test]
fn sign_shots() {
    let _alone = alone();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    let mut skin = Skin::new(480, 96, false, true);
    e.set_side(skin.side);
    let mut now = 0;
    msg(r#"{"t":"hello_ok","bin":2,"pages":[]}"#);
    for (name, meeting, focus) in [
        ("meeting", r#"{"t":"meeting","on":true,"secs":720,"held":2}"#, r#"{"t":"focus","on":false}"#),
        ("focus", r#"{"t":"meeting","on":false}"#, r#"{"t":"focus","on":true,"left":992,"total":1500,"part":"Focus","round":2,"rounds":4}"#),
    ] {
        msg(meeting);
        msg(focus);
        for _ in 0..150 {
            now += 16;
            e.tick(now, None);
        }
        let (w, h) = (skin.w, skin.h);
        let px = skin.compose(&e.screen.pm, 100);
        assert!(px.iter().any(|p| p & 0x00FF_FFFF != 0));
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    }
    msg(r#"{"t":"focus","on":false}"#);
}
/// Holding a page other than the face, as the bot does it.
#[test]
fn holding_a_page() {
    use crate::model::{Button, Hold, Link, Page, Shared};
    use crate::ui::{Act, Ui};
    let lock = Button { id: "lock".into(), label: "Lock".into(), icon: "".into(), confirm: false, is_folder: false, folder: vec![], keys: String::new() };
    let start = |hold, page: &str| {
        let s = Shared { link: Link::Online, pages: vec![Page { title: "One".into(), buttons: vec![lock.clone()] }], hold, show: page.into(), show_n: 1, ..Shared::new() };
        let (mut u, mut now) = (Ui::new(), 10_000);
        for _ in 0..60 {
            now += 16;
            u.update(now, None, &s);
        }
        (u, now, s)
    };
    // a finger there for this long, then lifted; `turn`: the app answers a hold by turning the page
    let touch = |u: &mut Ui, now: &mut u64, s: &mut Shared, ms: u64, turn: bool| {
        let (at, mut out) = (*now, vec![]);
        while *now < at + ms + 300 {
            *now += 16;
            let act = u.update(*now, (*now < at + ms).then_some((130, 150)), s);
            if turn && act == Some(Act::Held) {
                (s.turn, s.turn_n) = (1, s.turn_n + 1);
            }
            out.extend(act.filter(|a| !matches!(a, Act::Stats(_))));
        }
        out
    };
    let press = || Act::Press { id: "lock".into(), confirm: false };
    for hold in [Hold::Nothing, Hold::Talk, Hold::Tell] {
        let (mut u, mut now, mut s) = start(hold, "p0");
        assert_eq!(touch(&mut u, &mut now, &mut s, 150, false), [press()], "{hold:?}: a tap still presses");
        let (mut u, mut now, mut s) = start(hold, "p0");
        let want = match hold {
            Hold::Nothing => vec![],
            Hold::Talk => vec![Act::Voice(true), Act::Voice(false)],
            Hold::Tell => vec![Act::Held],
        };
        assert_eq!(touch(&mut u, &mut now, &mut s, 1500, false), want, "{hold:?}: a hold on a button");
        // lifted just after it counts: not a tap as well
        let (mut u, mut now, mut s) = start(hold, "p0");
        assert_eq!(touch(&mut u, &mut now, &mut s, 650, false).contains(&press()), hold == Hold::Nothing, "{hold:?}");
        let (mut u, mut now, mut s) = start(hold, "face");
        assert_eq!(touch(&mut u, &mut now, &mut s, 1500, false), [Act::Voice(true), Act::Voice(false)], "{hold:?}: the face always talks");
    }
    // the page turns under the finger, once, and what's there then isn't pressed or talked to
    let (mut u, mut now, mut s) = start(Hold::Tell, "p0");
    let was = u.kind();
    assert_eq!(touch(&mut u, &mut now, &mut s, 3000, true), [Act::Held]);
    assert!(u.kind() != was);
    // back to work: the next touch is an ordinary one
    s.show = "p0".into();
    s.show_n += 1;
    for _ in 0..60 {
        now += 16;
        u.update(now, None, &s);
    }
    assert_eq!(touch(&mut u, &mut now, &mut s, 150, false), [press()]);
}
/// Keyboard Mode, as the bot does it: allowed, changed to, used without a PC, and back. (Typing itself is the USB port's.)
#[test]
fn keyboard_mode() {
    use crate::model::{Away, Button, Link, Page, PageKind, Shared, Stroke};
    use crate::proto::{keep, start_away};
    use crate::ui::{Act, SetAct, Ui};
    assert_eq!(Stroke::parse("k0106"), Some(Stroke::Keys(1, [6, 0, 0, 0, 0, 0])));
    assert_eq!(Stroke::parse("k0f040506070809"), Some(Stroke::Keys(15, [4, 5, 6, 7, 8, 9])));
    assert_eq!(Stroke::parse("c00e9x5"), Some(Stroke::Media(0xE9, 5)));
    for bad in ["", "k", "k01", "k0", "k010", "k01060", "k+1+2", "kéé", "k01020304050607ff", "c00e9", "c00e9x0", "c00e9x99", "ce9x1", "x0106", "c+0e9x1"] {
        assert_eq!(Stroke::parse(bad), None, "{bad}");
    }
    let b = |id: &str, label: &str, keys: &str| Button { id: id.into(), label: label.into(), icon: "lock".into(), confirm: false, is_folder: false, folder: vec![], keys: keys.into() };
    let asks = Button { confirm: true, ..b("lock", "Lock \"PC\"\n", "k080f") };
    let folder = |id: &str, list: Vec<Button>| Button { is_folder: true, folder: list, ..b(id, "Folder", "") };
    let page = Page { title: "Ünder".into(), buttons: vec![b("copy", "Copy", "k0106"), asks, b("t", "Timer", ""), folder("f", vec![b("up", "Up", "c00e9x1")]), folder("g", vec![b("n", "New chat", "")])] };
    let mut home = Shared { link: Link::Online, pages: vec![page.clone(), page], layout: ["stats", "p1", "system", "p0", "code", "settings"].map(String::from).to_vec(), away: Away::Allowed, start: "p0".into(), ..Shared::new() };
    home.layout_n = 1;
    let touch = |u: &mut Ui, now: &mut u64, s: &Shared, at: Option<(u16, u16)>| {
        let (from, mut out) = (*now, vec![]);
        while *now < from + 900 {
            *now += 16;
            out.extend(u.update(*now, at.filter(|_| *now < from + 150), s).filter(|a| !matches!(a, Act::Stats(_))));
        }
        out
    };
    let show = |s: &mut Shared, page: &str| (s.show, s.show_n) = (page.into(), s.show_n + 1);

    // the way in: only when it's allowed, and only after it's been asked
    let (mut u, mut now) = (Ui::new(), 10_000);
    show(&mut home, "settings");
    touch(&mut u, &mut now, &home, None);
    let (bar, switch, cancel) = (Some((240, 416)), Some((240, 338)), Some((240, 412)));
    assert_eq!(touch(&mut u, &mut now, &home, bar), []);
    assert_eq!(touch(&mut u, &mut now, &home, cancel), []);
    assert_eq!(touch(&mut u, &mut now, &home, switch), [Act::Setting(SetAct::WakeWord)], "cancelled, so that's the wake word again");
    touch(&mut u, &mut now, &home, bar);
    assert_eq!(touch(&mut u, &mut now, &home, switch), [Act::Away(true)]);
    home.away = Away::Off;
    touch(&mut u, &mut now, &home, bar);
    assert_eq!(touch(&mut u, &mut now, &home, switch), [Act::Setting(SetAct::WakeWord)], "not allowed: nothing was asked");

    // what's kept comes back as it was, and only what works without a PC has a page
    let text = keep(&home, 50_000);
    let mut s = Shared::new();
    assert!(start_away(&mut s, &text) && s.away == Away::On);
    assert_eq!(format!("{:?}", s.pages), format!("{:?}", home.pages));
    assert_eq!((s.layout.clone(), s.start.as_str()), (home.layout.clone(), "p0"));
    assert_eq!(s.page_order(), [PageKind::Face, PageKind::Buttons(1), PageKind::Buttons(0), PageKind::Settings]);
    assert!(!start_away(&mut Shared::new(), &text[..text.len() - 1]));
    // too much: the last page is left out, and it can still be read
    let less = keep(&home, text.len() - 1);
    let mut one = Shared::new();
    assert!(less.len() < text.len() && start_away(&mut one, &less) && one.pages.len() == 1);
    let mut none = Shared::new();
    assert!(start_away(&mut none, &keep(&home, 150)) && none.page_order() == [PageKind::Face, PageKind::Settings]);

    // no PC and no Wi-Fi: it opens on its start page and the buttons work
    let (mut u, mut now) = (Ui::new(), 10_000);
    assert_eq!(touch(&mut u, &mut now, &s, None), []);
    assert_eq!(u.kind(), Some(PageKind::Buttons(0)));
    let at = [(158, 168), (322, 168), (158, 258), (322, 258), (158, 348)].map(Some);
    assert_eq!(touch(&mut u, &mut now, &s, at[0]), [Act::Keys(Stroke::Keys(1, [6, 0, 0, 0, 0, 0]))]);
    assert_eq!(touch(&mut u, &mut now, &s, at[1]), [Act::Arm("lock".into())]);
    s.confirm = Some(("lock".into(), now + 5000));
    assert_eq!(touch(&mut u, &mut now, &s, at[1]), [Act::Keys(Stroke::Keys(8, [15, 0, 0, 0, 0, 0]))]);
    // greyed: it says why, and what's under that can't be pressed till it's gone
    for grey in [at[2], at[4]] {
        assert_eq!(touch(&mut u, &mut now, &s, grey), []);
        assert_eq!(touch(&mut u, &mut now, &s, at[0]), []);
        assert_eq!(touch(&mut u, &mut now, &s, switch), []);
        assert_eq!(touch(&mut u, &mut now, &s, at[0]).len(), 1);
    }
    // a folder: Back is first, then what's in it
    touch(&mut u, &mut now, &s, at[3]);
    assert_eq!(touch(&mut u, &mut now, &s, at[1]), [Act::Keys(Stroke::Media(0xE9, 1))]);
    // a hold doesn't listen, and the way back is in Settings
    show(&mut s, "face");
    for _ in 0..200 {
        now += 16;
        assert_eq!(u.update(now, Some((240, 240)), &s), None);
    }
    show(&mut s, "settings");
    touch(&mut u, &mut now, &s, None);
    assert_eq!(touch(&mut u, &mut now, &s, bar), []);
    assert_eq!(touch(&mut u, &mut now, &s, Some((118, 168))), [Act::Setting(SetAct::Volume(-1))]);
    assert_eq!(touch(&mut u, &mut now, &s, Some((240, 352))), [Act::Away(false)]);
}

/// The idle screen: a bot left alone goes back to its page, waits for a finger and anything on top, and can take turns.
#[test]
fn idle_screen() {
    use crate::model::{Link, Page, PageKind, Shared};
    use crate::ui::Ui;
    let _alone = alone();
    let shared = |after: u32, page: &str| {
        let (mut s, page) = (Shared::new(), page.to_string());
        msg(&format!(r#"{{"t":"idle_page","page":"{page}","after":{after}}}"#));
        net::with(|n| (s.idle_page, s.idle_after) = (n.idle_page.clone(), n.idle_after));
        s.link = Link::Online;
        s.layout = ["stats", "p0", "settings"].map(String::from).to_vec();
        s.start = "face".into();
        s.pages = vec![Page { title: "Media".into(), buttons: vec![] }];
        s.layout_n = 1;
        s
    };
    let wait = |u: &mut Ui, now: &mut u64, s: &Shared, secs: u64| for _ in 0..secs * 10 { *now += 100; u.update(*now, None, s); };
    let show = |s: &mut Shared, p: &str| { s.show = p.into(); s.show_n += 1; };
    // back to its page after a minute, and at once when another is chosen while it's alone
    let (mut s, mut u, mut now) = (shared(60, "stats"), Ui::new(), 10_000);
    wait(&mut u, &mut now, &s, 58);
    assert_eq!(u.kind(), Some(PageKind::Face));
    wait(&mut u, &mut now, &s, 4);
    assert_eq!(u.kind(), Some(PageKind::Stats));
    s.idle_page = "p0".into();
    wait(&mut u, &mut now, &s, 1);
    assert_eq!(u.kind(), Some(PageKind::Buttons(0)));
    // a page asked for stays for a minute; a finger starts it again
    show(&mut s, "face");
    wait(&mut u, &mut now, &s, 50);
    u.update(now, Some((240, 470)), &s);
    wait(&mut u, &mut now, &s, 50);
    assert_eq!(u.kind(), Some(PageKind::Face));
    wait(&mut u, &mut now, &s, 12);
    assert_eq!(u.kind(), Some(PageKind::Buttons(0)));
    // a page that came up with the app in front stays while the app does
    (s.auto, s.auto_n) = ("stats".into(), 1);
    wait(&mut u, &mut now, &s, 200);
    assert_eq!(u.kind(), Some(PageKind::Stats));
    (s.auto, s.auto_n) = (String::new(), 2);
    wait(&mut u, &mut now, &s, 1);
    assert_eq!(u.kind(), Some(PageKind::Buttons(0)));
    // hidden since: the face
    s.idle_page = "weather".into();
    wait(&mut u, &mut now, &s, 1);
    assert_eq!(u.kind(), Some(PageKind::Face));
    // not told, or never: it stays where it was left
    s.idle_after = 0;
    show(&mut s, "stats");
    wait(&mut u, &mut now, &s, 4000);
    assert_eq!(u.kind(), Some(PageKind::Stats));
    // in turns, without Settings, until it's touched
    let (s, mut u, mut now) = (shared(30, "turns"), Ui::new(), 10_000);
    wait(&mut u, &mut now, &s, 31);
    let mut seen = vec![];
    for _ in 0..4 {
        seen.push(u.kind().unwrap());
        wait(&mut u, &mut now, &s, 20);
    }
    assert_eq!(seen, [PageKind::Stats, PageKind::Buttons(0), PageKind::Face, PageKind::Stats]);
    let at = u.kind();
    u.update(now, Some((240, 470)), &s);
    wait(&mut u, &mut now, &s, 28);
    assert_eq!(u.kind(), at);
    msg(r#"{"t":"idle_page","page":"face","after":0}"#);
}

/// Several AIs' answers (Ask All AIs) in the conversation box: as they come in, in boxes, then agreed. `SHOTS=folder` saves pictures.
#[test]
fn several_ais_in_the_box() {
    use crate::chat::{Chat, Zone};
    let _alone = alone();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.chat = true;
    e.set_side(Chat::face_side(192));
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    while net::CMDS.try_receive().is_ok() {}
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    msg(r#"{"t":"all_set","ais":[["claude","Claude"],["gemini","Gemini"],["chatgpt","ChatGPT"]],"cmp":false}"#);
    run(&mut e, 100);
    let mut px = vec![];
    let mut c = Chat::new((436, 640));
    let mut draw = |c: &mut Chat, e: &Engine, name: &str| {
        c.ask = (link::ALL_SET.lock().unwrap().clone(), e.armed);
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
        let (w, h) = c.window(192);
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/all-{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
        let has = |z: Zone| (0..h as i32).step_by(6).any(|y| (0..w as i32).step_by(6).any(|x| c.hit(x, y) == z));
        (has(Zone::AskAll) && has(Zone::Compare), [Zone::Hear(0, 1), Zone::Copy(0, 2), Zone::CarryOn(0, 2), Zone::Hear(0, 0), Zone::Each(0)].map(has))
    };
    let sent = || { let mut l = vec![]; while let Ok(c) = net::CMDS.try_receive() { if let net::Cmd::Raw(m) = c && m.starts_with("{\"t\":\"all") { l.push(m); } } l };
    // the button first, then the question
    e.arm(true);
    assert!(draw(&mut c, &e, "armed").0);
    e.ask(0, "Is it better to water plants in the morning or the evening?");
    assert!(!e.armed);
    assert_eq!(sent()[0], r#"{"t":"all_next","on":true}"#);
    msg(r#"{"t":"busy","on":true}"#);
    let start = |n: u32, cmp: bool, ask: &str| msg(&format!(r#"{{"t":"all","k":"start","n":{n},"ask":"{ask}","cmp":{cmp},"ais":[["claude","Claude"],["gemini","Gemini"],["chatgpt","ChatGPT"]]}}"#));
    let got = |n: u32, i: u32, ms: u32, t: &str| msg(&format!(r#"{{"t":"all","k":"got","n":{n},"i":{i},"ms":{ms},"bad":false,"text":"{t}"}}"#));
    let a = ["Morning is better. The soil has time to drink before the day warms up, and the leaves dry quickly, which keeps mould away.", "Morning, mostly. Evening watering is fine in a heatwave if you water the soil and keep the leaves dry.", "Morning is usual, so less water is lost. If you can only manage evenings, water at the base."];
    start(7, false, "Is it better to water plants in the morning or the evening?");
    run(&mut e, 50);
    assert_eq!(e.log.len(), 1);
    got(7, 1, 1600, a[1]);
    run(&mut e, 50);
    assert_eq!(draw(&mut c, &e, "coming").1, [false, true, true, false, false]);
    got(7, 0, 2100, a[0]);
    msg(r#"{"t":"all","k":"show","n":7}"#);
    run(&mut e, 50);
    // the last one is in after they're shown: it joins them
    got(7, 2, 9100, a[2]);
    msg(r#"{"t":"all","k":"done","n":7}"#);
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 50);
    assert_eq!(e.log.len(), 1);
    assert!(e.log[0].text.as_ref().is_some_and(|t| t.starts_with("Claude: Morning") && t.contains("\n\nGemini: ") && t.contains("\n\nChatGPT: ")), "{:?}", e.log[0].text);
    assert!(e.talk().is_some_and(|t| t.text.is_some()));
    assert_eq!(draw(&mut c, &e, "answers").1, [true, true, true, false, false]);
    sent();
    e.hear_one(0, 1, false);
    e.hear_one(0, 2, true);
    assert_eq!(sent(), [r#"{"t":"all_hear","n":7,"what":"claude"}"#, r#"{"t":"all_carry","n":7,"what":"gemini"}"#]);
    // comparing notes, this time asked by voice with the words first: the question stays as it was put
    e.new_chat();
    e.compare();
    assert!(link::ALL_SET.lock().unwrap().cmp);
    e.ask(0, "Ask all, is it better to water plants in the morning?");
    msg(r#"{"t":"busy","on":true}"#);
    start(8, true, "Is it better to water plants in the morning?");
    (0..3).for_each(|i| got(8, i, 1500, a[i as usize]));
    msg(r#"{"t":"all","k":"cmp","n":8}"#);
    run(&mut e, 50);
    assert_eq!(draw(&mut c, &e, "comparing").1, [false; 5]);
    msg(r#"{"t":"all","k":"agreed","n":8,"ms":6800,"text":"Water in the morning. If you can only do evenings, water the soil and keep the leaves dry.","differ":"Gemini is easier on evening watering during a heatwave."}"#);
    msg(r#"{"t":"all","k":"show","n":8}"#);
    msg(r#"{"t":"all","k":"done","n":8}"#);
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 50);
    assert_eq!((e.log.len(), e.log[0].you.as_deref()), (1, Some("Ask all, is it better to water plants in the morning?")));
    assert!(e.log[0].text.as_ref().is_some_and(|t| t.contains("Where They Differ: Gemini")));
    assert_eq!(draw(&mut c, &e, "agreed").1, [false, false, false, true, true]);
    e.show_each(0);
    assert_eq!(draw(&mut c, &e, "agreed-all").1[1..3], [true, true]);
    // one AI on its own: no row over the field
    msg(r#"{"t":"all_set","ais":[],"cmp":true}"#);
    assert!(!draw(&mut c, &e, "one-ai").0);
    *link::ALL_SET.lock().unwrap() = Default::default();
    net::change(|s| s.all = None);
}

/// The same on the bot: who has been asked under its eyes, then a page for each answer.
#[test]
fn several_ais_on_the_bot() {
    use crate::{face, ui::{Act, Ui}};
    use crate::gfx::Strip;
    let _alone = alone();
    let mut u = Ui::new();
    let mut now = 10_000u64;
    let mut p = tiny_skia::Pixmap::new(480, 480).unwrap();
    let mut save = |u: &mut Ui, now: u64, name: &str| {
        let s = net::with(|s| s.clone());
        if u.showing_face() {
            let mut f = face::Face::new(7);
            f.set_theme(face::Theme::Flow);
            f.bottom_reserved = 480 - crate::ui::ASKED_Y;
            f.thinking(true);
            (0..60u64).for_each(|i| f.update(now + i * 16, None));
            let still = f.still::<{ crate::engine::FINE }>(now + 1000, None);
            crate::engine::paint_face(&f, &still, &mut p);
            u.draw_asked_whole(&mut Strip::on(p.as_mut(), 1.0), &s);
        } else {
            p.fill(tiny_skia::Color::BLACK);
            u.draw_whole(&mut Strip::on(p.as_mut(), 1.0), &s, now);
        }
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/bot-{name}-480x480.bgra"), p.data().chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], 255]).collect::<Vec<u8>>()).unwrap();
        }
    };
    let mut go = |u: &mut Ui, at: &[Option<(u16, u16)>]| {
        let mut act = None;
        for t in at {
            now += 33;
            act = act.or(u.update(now, *t, &net::with(|s| s.clone())));
        }
        (now, act.filter(|a| matches!(a, Act::All(..))))
    };
    let tap = |x, y| [Some((x, y)), Some((x, y)), None, None, None, None, None];
    let swipe = |a: (u16, u16), b: (u16, u16)| [Some(a), Some(b), Some(b), None, None, None, None, None];
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    go(&mut u, &[None; 40]);
    msg(r#"{"t":"wake","listen":false}"#);
    go(&mut u, &[None; 3]);
    assert!(u.face_thinking());
    let long = "Morning is better. The soil has time to drink before the day warms up. ".repeat(8);
    msg(r#"{"t":"all","k":"start","n":3,"ask":"q","cmp":true,"ais":[["claude","Claude"],["gemini","Gemini"],["chatgpt","ChatGPT"]]}"#);
    msg(&format!(r#"{{"t":"all","k":"got","n":3,"i":0,"ms":2100,"text":"{long}"}}"#));
    let (at, _) = go(&mut u, &[None; 3]);
    assert!(u.asked_all(&net::with(|s| s.clone())).is_some());
    save(&mut u, at, "asking");
    msg(r#"{"t":"all","k":"got","n":3,"i":1,"ms":1600,"text":"Morning, mostly."}"#);
    msg(r#"{"t":"all","k":"cmp","n":3}"#);
    let (at, _) = go(&mut u, &[None; 3]);
    save(&mut u, at, "comparing");
    msg(r#"{"t":"all","k":"agreed","n":3,"ms":6800,"text":"Water in the morning. If you can only do evenings, water the soil and keep the leaves dry.","differ":"Gemini is easier on evening watering during a heatwave."}"#);
    msg(r#"{"t":"all","k":"show","n":3}"#);
    let (at, _) = go(&mut u, &[None; 3]);
    assert!(!u.in_conversation() && !u.showing_face());
    save(&mut u, at, "agreed");
    // Hear It leaves it up; a swipe goes on to the next, and on the last there's no further
    assert_eq!(go(&mut u, &tap(154, 404)).1, Some(Act::All(3, "agreed".into(), false)));
    go(&mut u, &swipe((400, 200), (100, 200)));
    let (at, _) = go(&mut u, &[None; 3]);
    save(&mut u, at, "differ");
    assert_eq!(go(&mut u, &tap(240, 404)).1, Some(Act::All(3, "differ".into(), false)));
    go(&mut u, &swipe((400, 200), (100, 200)));
    let (at, _) = go(&mut u, &[None; 3]);
    save(&mut u, at, "claude");
    go(&mut u, &swipe((240, 300), (240, 120)));
    let (at, _) = go(&mut u, &[None; 3]);
    save(&mut u, at, "claude-down");
    (0..4).for_each(|_| drop(go(&mut u, &swipe((400, 200), (100, 200)))));
    let (at, _) = go(&mut u, &[None; 3]);
    save(&mut u, at, "still-thinking");
    assert_eq!(go(&mut u, &tap(154, 404)).1, None); // nothing to hear yet, so it's a tap to close
    assert!(u.showing_face());
    // carrying on closes them
    msg(r#"{"t":"all","k":"start","n":4,"ask":"q","cmp":false,"ais":[["claude","Claude"],["gemini","Gemini"]]}"#);
    msg(r#"{"t":"all","k":"got","n":4,"i":0,"ms":2100,"text":"Yes."}"#);
    msg(r#"{"t":"all","k":"show","n":4}"#);
    go(&mut u, &[None; 3]);
    assert_eq!(go(&mut u, &tap(326, 404)).1, Some(Act::All(4, "claude".into(), true)));
    assert!(u.showing_face());
    // an ordinary answer after that is an ordinary card
    msg(r#"{"t":"reply","text":"Hello"}"#);
    go(&mut u, &[None; 3]);
    assert_eq!(go(&mut u, &tap(326, 404)).1, None);
    net::change(|s| (s.all, s.msg) = (None, None));
}

/// Several Companions joined into a group: each one's name under its eyes, their outlines run together, one shared box with a
/// card for each, and each one's own chat back afterwards. `SHOTS=folder` saves pictures.
#[test]
fn a_group_in_the_box() {
    use crate::chat::{Chat, Zone};
    use crate::skin::Shape;
    let _alone = alone();
    let save = |n: &str, w: usize, h: usize, px: &[u32]| if let Ok(dir) = std::env::var("SHOTS") {
        std::fs::write(format!("{dir}/group-{n}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    };
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    let who = |me: &str, groups: &str| format!(r#"{{"t":"companions","me":"{me}","list":[{{"id":"desk","name":"Buddy","main":true,"eye":-1,"theme":2,"ai":"claude","label":"Claude","plan":{{"h5":[43,"Today 05:10"],"wk":[82,"Wed 30 Dec 17:00"]}},"size":280,"edge":true}},{{"id":"desk2","name":"Sprout","main":false,"eye":8380584,"theme":2,"ai":"gemini","label":"Gemini","plan":null,"size":200,"edge":true}},{{"id":"desk3","name":"Panel","main":false,"eye":16104541,"theme":2,"ai":"chatgpt","label":"3 AIs","plan":null,"size":280,"edge":true}}],"groups":[{groups}]}}"#);
    let joined = r#"{"cells":[["desk",0,0],["desk2",1,0],["desk3",0,1]],"host":"desk","open":true,"to":"desk"}"#;
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    // apart: each with its name under its eyes. Alone, there's none
    for (id, eye) in [("desk", None), ("desk2", Some(8380584u32)), ("desk3", Some(16104541))] {
        let mut e = Engine::new(Prefs { theme: 2, eye, ..Prefs::default() });
        let skin = Skin::new(280, 192, false, true);
        e.set_side(skin.side);
        msg(r#"{"t":"companions","me":"desk","list":[],"groups":[]}"#);
        run(&mut e, 2000);
        let low = |e: &Engine| { let w = e.screen.pm.width() as usize; e.screen.pm.data()[w * 4 * (w * 400 / 480)..].chunks(4).any(|p| p[0] > 100) };
        assert!(!low(&e), "nothing under the eyes of the only one");
        msg(&who(id, ""));
        run(&mut e, 400);
        assert!(low(&e), "its name");
        assert!(e.team.several() && e.team.group().is_none() && e.team.others().len() == 2);
        // and joined: no line, shadow or round corners where they meet
        msg(&who(id, joined));
        run(&mut e, 400);
        assert_eq!((e.size(), e.team.cards().len()), (280, 3), "all as big as the one they go with");
        let mut s = Skin::shaped(280, 192, false, true, Shape { joins: e.team.joins(), ..Default::default() });
        let (w, h, m) = (s.w, s.h, s.margin);
        let px = s.compose(&e.screen.pm, 100).to_vec();
        save(id, w, h, &px);
        if id == "desk" {
            assert_eq!(e.team.joins(), [false, false, true, true]);
            assert!(px[h / 2 * w + w - m] == 0 && px[(h - m) * w + w / 2] == 0, "nothing over its neighbours");
            assert!(px[h / 2 * w + w - m - 1] >> 24 == 255 && px[(h - m - 1) * w + w - m - 1] >> 24 == 255, "square where they meet");
            assert!(px[m * w + m] >> 24 < 255, "round where they don't");
        }
        if id == "desk2" {
            let mut s = Skin::shaped(280, 192, false, true, Shape { glow: [true, false, false, true], picked: true, ..Default::default() });
            save("lit", s.w, s.h, &s.compose(&e.screen.pm, 100).to_vec());
        }
    }
    // the shared box, on the one that has it. Its own chat is put away meanwhile
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    msg(&who("desk", ""));
    run(&mut e, 100);
    msg(r#"{"t":"reply","text":"\u201cRemind me about the dentist\u201d\n\nDone, at 10:00."}"#);
    run(&mut e, 100);
    assert_eq!(e.log.len(), 1);
    msg(&who("desk", joined));
    e.chat = true;
    run(&mut e, 100);
    assert!(e.log.is_empty());
    // one is asked by name, then all of them: the question shows once, and each answer under its own name
    msg(r#"{"t":"busy","on":true}"#);
    for m in [r#"{"t":"answering","id":"desk2","follow":false}"#, r#"{"t":"heard","text":"Name my fern"}"#, r#"{"t":"reply","text":"\u201cName my fern\u201d\n\nFernando."}"#] {
        msg(m);
        run(&mut e, 50);
    }
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 50);
    msg(r#"{"t":"busy","on":true}"#);
    for (n, (id, a)) in [("desk", "Morning, so the leaves dry quickly."), ("desk2", "Morning. Evening is fine in a heatwave."), ("desk3", "Morning, to lose less water.")].into_iter().enumerate() {
        msg(&format!(r#"{{"t":"answering","id":"{id}","follow":{}}}"#, n > 0));
        msg(r#"{"t":"heard","text":"Best time to water it?"}"#);
        msg(r#"{"t":"step","text":"Asking"}"#);
        run(&mut e, 50);
        msg(&format!(r#"{{"t":"reply","text":"\u201cBest time to water it?\u201d\n\n{a}"}}"#));
        run(&mut e, 50);
    }
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 100);
    let said: Vec<_> = e.log.iter().map(|x| (x.you.as_deref(), x.who.as_deref().unwrap(), x.text.as_deref().unwrap().split(['.', ',']).next().unwrap())).collect();
    assert_eq!(said, [(Some("Name my fern"), "desk2", "Fernando"), (Some("Best time to water it?"), "desk", "Morning"), (None, "desk2", "Morning"), (None, "desk3", "Morning")]);
    // the next message goes to Sprout, which has no limits to show
    msg(&who("desk", &joined.replace(r#""to":"desk""#, r#""to":"desk2""#)));
    run(&mut e, 2000);
    let mut c = Chat::new((400, 580));
    (c.team, c.mine, c.name) = (e.team.cards(), 0, "Buddy".into());
    assert!(c.team[1].1);
    e.set_side(c.side(192));
    e.draw_mates(&c.sides(192), &mut c.faces);
    run(&mut e, 1500);
    e.draw_mates(&c.sides(192), &mut c.faces);
    c.slide = crate::chat::SIDE_W;
    c.data = e.chat_data(crate::chat::View::Chat, "", "Claude");
    assert_eq!(c.data.active.iter().map(|a| a.title.as_str()).collect::<Vec<_>>()[..4], ["Group: 3 Companions", "Buddy", "Sprout", "Panel"]);
    let mut px = vec![];
    c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
    let (w, h) = c.window(192);
    save("box", w, h, &px);
    let has = |c: &Chat, z: Zone| (0..h as i32).step_by(6).any(|y| (0..w as i32).step_by(6).any(|x| c.hit(x, y) == z));
    assert!((0..3).all(|n| has(&c, Zone::Member(n))) && !has(&c, Zone::Face) && has(&c, Zone::Close));
    // a face of its own colour on each card
    let green = px.iter().filter(|p| ((*p >> 8) & 255) as i32 - ((*p >> 16) & 255) as i32 > 60).count();
    assert!(green > 1000, "Sprout's eyes: {green}");
    // Sprout is clicked in the side bar: its own chat from before, its part in this one, and its row lit up instead
    let dir = std::env::temp_dir().join(format!("deskbud-group-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("deskbot_chats_desk2.json"), r#"[{"id":5,"title":"Moss","turns":[{"you":"Is moss alive?","text":"Yes, it is.","at":1000}]},{"id":4,"title":"Older","turns":[{"you":"x","text":"y","at":10}]}]"#).unwrap();
    e.group_chats = dir.join("deskbot_chats_group.json");
    cmds();
    assert!((0..3).all(|n| has(&c, Zone::Whose(n))));
    e.pick("desk3", false);
    assert_eq!(cmds(), [r#"{"do":"pick","id":"desk3","t":"group"}"#], "the next message goes to it");
    assert!(e.only.as_deref() == Some("desk3") && e.before.is_empty());
    e.pick("desk2", false);
    assert_eq!((e.before.len(), e.before[0].text.as_deref()), (1, Some("Yes, it is.")));
    (c.only, c.before) = (e.only.clone(), e.before.clone());
    c.data = e.chat_data(crate::chat::View::Chat, "", "Claude");
    assert_eq!(c.data.active.iter().map(|a| a.under.as_str()).collect::<Vec<_>>()[..4], ["Everyone's chat", "Its own chat", "This chat", "Its own chat"]);
    c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
    save("one", w, h, &px);
    assert!(has(&c, Zone::Back), "the way back to everyone's");
    // clicked again it's everyone's; and so it is once another one answers
    e.pick("desk2", true);
    assert!(e.only.is_none() && e.before.is_empty());
    e.pick("desk2", true);
    msg(r#"{"t":"busy","on":true}"#);
    msg(r#"{"t":"answering","id":"desk2","follow":false}"#);
    run(&mut e, 50);
    assert!(e.only.is_some());
    msg(r#"{"t":"answering","id":"desk3","follow":true}"#);
    run(&mut e, 50);
    assert!(e.only.is_none());
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 200);
    // asked of all of them, and two have the same AI: one answer, from both
    msg(r#"{"t":"busy","on":true}"#);
    for m in [r#"{"t":"answering","id":"desk","follow":false,"with":["desk3"]}"#, r#"{"t":"heard","text":"Is it too warm?"}"#, r#"{"t":"reply","text":"\u201cIs it too warm?\u201d\n\nA little."}"#, r#"{"t":"busy","on":false}"#] {
        msg(m);
        run(&mut e, 50);
    }
    let last = e.log.last().unwrap();
    assert_eq!((last.with.as_slice(), e.chats.all[0].turns.last().unwrap().who.as_deref()), (&["desk3".to_string()][..], Some("Buddy and Panel")));
    (c.only, c.before) = (None, vec![]);
    c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
    save("both", w, h, &px);
    // the history has everyone's own chats too, with whose they are
    use crate::chat::View;
    e.look_around(true);
    let list = e.chat_data(View::List, "", "Claude").list;
    let of = |n: &str| list.iter().find(|r| r.under.starts_with(n)).map(|r| r.id);
    assert_eq!((list.len(), list[0].under.starts_with("Everyone")), (4, true), "{:?}", list.iter().map(|r| &r.under).collect::<Vec<_>>());
    let moss = list.iter().find(|r| r.title == "Moss").unwrap().id;
    assert!(crate::engine::is_others(moss) && !crate::engine::is_others(list[0].id) && of("Sprout").is_some() && of("Buddy").is_some());
    assert_eq!(e.chat_data(View::List, "fern alive", "Claude").list.len(), 0);
    assert_eq!(e.chat_data(View::List, "is moss", "Claude").list.len(), 1);
    assert_eq!(e.chat_data(View::One(moss), "", "Claude").one[0].who.as_deref(), Some("desk2"));
    for (n, v, back) in [("history", View::List, Zone::Back), ("history-one", View::One(moss), Zone::Carry(moss))] {
        c.show(v);
        c.data = e.chat_data(v, "", "Claude");
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
        save(n, w, h, &px);
        assert!(has(&c, back) && !has(&c, Zone::Delete(moss)));
    }
    // carried on, it's in the group's chats as well
    let n = e.chats.all.len();
    e.carry_on(moss);
    assert_eq!((e.chats.all.len(), e.log.len(), e.log[0].who.as_deref()), (n + 1, 1, Some("Sprout")));
    e.delete_chat(e.chats.current.unwrap());
    e.look_around(false);
    c.show(View::Chat);
    // carried on: what each of them said goes back to the AI, with what they were asked
    let talked = e.chats.all[0].clone();
    assert!(talked.turns.last().is_some_and(|t| t.who.is_some()));
    cmds();
    e.carry_on(talked.id);
    assert_eq!(cmds().iter().find(|c| c.contains("chat_load")).map(|c| c.matches("Best time to water it?").count()), Some(3));
    // a chat that comes from another screen is in everyone's, whichever one's was being looked at
    e.pick("desk2", false);
    msg(r#"{"t":"chat_in","turns":[["Is it late?","Yes."]]}"#);
    run(&mut e, 50);
    assert!(e.only.is_none() && e.log.last().is_some_and(|x| x.you.as_deref() == Some("Is it late?")));
    let _ = std::fs::remove_dir_all(&dir);
    // they hide together: this one says when, and one that's a guest does as it's told
    e.chat = false;
    cmds();
    msg(r#"{"t":"desk_set","tuck":true}"#);
    e.prefs.tuck = true;
    e.prefs.wake = true;
    net::with(|s| s.wake_enabled = true);
    run(&mut e, 60_000);
    assert!(!e.wants_show() && cmds().iter().any(|c| c.contains(r#""do":"out","on":true"#)));
    e.stay();
    run(&mut e, 50);
    assert!(e.wants_show() && cmds().iter().any(|c| c.contains(r#""do":"out","on":false"#)));
    e.prefs.tuck = false;
    // more of them take a second row
    let one = c.team[1].clone();
    c.team = vec![one.clone(); 5];
    assert_eq!(c.taller(), 84.0);
    c.team = vec![one; 7];
    assert_eq!(c.taller(), 168.0);
    // apart again: its own chat is back
    msg(&who("desk", ""));
    run(&mut e, 100);
    assert_eq!(e.log.iter().map(|x| x.you.as_deref()).collect::<Vec<_>>(), [Some("Remind me about the dentist")]);
    msg(r#"{"t":"companions","me":"desk","list":[],"groups":[]}"#);
    run(&mut e, 50);
}

/// A group's eyes: they stay on their own cards with nothing cut off, move as smoothly as one alone, the main one comes
/// first, and "!" and "?" are only on the one that's spoken to.
#[test]
fn a_groups_eyes() {
    use crate::chat::Chat;
    let _alone = alone();
    let who = |me: &str, to: &str, open: bool| format!(r#"{{"t":"companions","me":"{me}","list":[{{"id":"desk","name":"Buddy","main":false,"eye":-1,"theme":2,"ai":"claude","label":"Claude","size":280}},{{"id":"desk2","name":"Sprout","main":false,"eye":8380584,"theme":2,"ai":"gemini","label":"Gemini","size":280}},{{"id":"desk3","name":"Panel","main":true,"eye":16104541,"theme":2,"ai":"chatgpt","label":"3 AIs","size":280}}],"groups":[{{"cells":[["desk",0,0],["desk2",1,0],["desk3",2,0]],"host":"desk3","open":{open},"to":"{to}"}}]}}"#);
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let mut now = 0;
    let mut e = Engine::new(Prefs { theme: 2, follow_pointer: false, playful: false, ..Prefs::default() });
    msg(&who("desk3", "desk2", true));
    e.chat = true;
    let mut c = Chat::new((400, 580));
    e.tick(now, None);
    c.team = e.team.cards();
    assert_eq!(c.team.iter().map(|m| m.0.id.as_str()).collect::<Vec<_>>(), ["desk3", "desk", "desk2"], "the main one is beside the side bar");
    // however many there are, a face is inside its card
    for n in 1..=9 {
        c.team = vec![c.team[0].clone(); n];
        for k in [1.0, 1.25, 2.0] {
            let (a, side) = (c.card_face(0, k), c.side((96.0 * k) as u32) as f32);
            assert!((a.w - side).abs() <= 1.0 && (n < 2 || c.card_face(1, k).x >= a.x + a.w || c.card_face(1, k).y > a.y), "{n} cards at {k}");
        }
    }
    c.team = e.team.cards();
    let sides = c.sides(192);
    assert!(sides[2] > sides[0] && sides[0] == sides[1] && sides[0] == c.side(192), "the one that's picked is bigger: {sides:?}");
    let side = sides[2];
    // Sprout's, as it would be by itself (it's the third, and so has that one's luck)
    let mut alone = crate::face::Face::new(2 * 7919 + 17);
    (alone.paper, alone.corner) = (false, true);
    alone.set_theme(crate::face::Theme::Flow);
    let rgb = 8380584u32;
    alone.eye_tint = Some(((((rgb >> 16) & 255) >> 3) << 11 | (((rgb >> 8) & 255) >> 2) << 5 | (rgb & 255) >> 3) as u16);
    let seen = |p: &tiny_skia::Pixmap| p.pixels().iter().enumerate().filter(|(_, c)| c.red().max(c.green()).max(c.blue()) > 60).map(|(i, _)| (i % p.width() as usize, i / p.width() as usize)).fold((999, 0, 999, 0), |b, (x, y)| (b.0.min(x), b.1.max(x), b.2.min(y), b.3.max(y)));
    e.set_side(sides[0]);
    e.draw_mates(&c.sides(192), &mut c.faces);
    let (mut moved, mut marks) = (0, [0; 3]);
    for i in 0..1500 {
        now += 16;
        if i == 700 { e.ask(now, "Why is moss green?"); msg(r#"{"t":"busy","on":true}"#); msg(r#"{"t":"answering","id":"desk2","follow":false}"#); }
        e.tick(now, None);
        moved += e.draw_mates(&c.sides(192), &mut c.faces) as u32;
        if i < 700 {
            alone.stay_awake(now);
            let still = alone.still::<{ crate::engine::FINE }>(now, None);
            let mut pm = tiny_skia::Pixmap::new(side as u32, side as u32).unwrap();
            pm.fill(tiny_skia::Color::BLACK);
            crate::engine::paint_face(&alone, &still, &mut pm);
            if i > 60 && i % 5 == 0 {
                assert!(seen(&pm) == seen(&c.faces[2]), "picture {i}: {:?} by itself, {:?} on its card", seen(&pm), seen(&c.faces[2]));
            }
        }
        // the marks: a third and fourth thing beside the two eyes on one row
        if i > 800 {
            let own = [&e.screen.pm, &c.faces[1], &c.faces[2]];
            (0..3).for_each(|n| marks[n] += (most_on_a_row(own[n]) > 3) as u32);
        }
        if i > 60 && i % 4 == 0 {
            for (n, p) in c.faces.iter().enumerate().skip(1) {
                let (b, side, high) = (seen(p), sides[n], c.card_face(n, 2.0).h as usize);
                let top = (side - high) * 46 / 100;
                assert!(b.0 > 0 && b.1 < side - 1 && b.2 >= top && b.3 < top + high, "picture {i}: {b:?} in {side}, rows {top} to {}", top + high);
            }
        }
    }
    assert!(moved > 100, "{moved}");
    // it thinks, and the others don't (theirs is only a yawn with a tear, now and then)
    assert!(marks[2] > 350 && marks[0] < 300 && marks[1] < 300, "{marks:?}");
    assert!(cmds().contains(&r#"{"do":"mark","id":"desk2","t":"group","what":2}"#.to_string()), "its own window is told too");
    msg(r#"{"t":"reply","text":"\u201cWhy is moss green?\u201d\n\nChlorophyll."}"#);
    msg(r#"{"t":"busy","on":false}"#);
    for _ in 0..60 { now += 16; e.tick(now, None); }
    assert!(cmds().contains(&r#"{"do":"mark","id":"desk2","t":"group","what":0}"#.to_string()));
    // called by its name, with the box shut: "!" on its own window, and not on the one that listens for it
    let mut g = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    msg(&who("desk2", "desk2", false));
    g.tick(now, None);
    let rows = |e: &Engine| seen_rows(&e.screen.pm);
    for _ in 0..60 { now += 16; g.tick(now, None); }
    let before = rows(&g);
    msg(r#"{"t":"group_mark","what":1}"#);
    for _ in 0..60 { now += 16; g.tick(now, None); }
    assert!(rows(&g) < before, "the marks are over its eyes: {} then {before}", rows(&g));
    msg(r#"{"t":"companions","me":"desk2","list":[],"groups":[]}"#);
    for _ in 0..90 { now += 16; g.tick(now, None); }
    assert_eq!(crate::link::MARK.load(Relaxed), 0, "by itself again, there's nobody to speak for it");
}
/// How many separate things there are on one row, at most.
fn most_on_a_row(p: &tiny_skia::Pixmap) -> usize {
    let on = |c: &tiny_skia::PremultipliedColorU8| c.green() > 60;
    p.pixels().chunks(p.width() as usize).map(|r| r.windows(2).filter(|w| !on(&w[0]) && on(&w[1])).count()).max().unwrap_or(0)
}
/// The first row with anything bright in it.
fn seen_rows(p: &tiny_skia::Pixmap) -> usize {
    p.pixels().iter().position(|c| c.red() > 60).map_or(0, |i| i / p.width() as usize)
}

/// Linked Screens on the bot: swiped off the side, sent from the list, and one that comes. `SHOTS=folder` saves pictures.
#[test]
fn pages_between_bots() {
    use crate::{model::PageKind, ui::{Act, Ui}};
    use crate::gfx::Strip;
    let _alone = alone();
    let mut u = Ui::new();
    let mut now = 10_000u64;
    let save = |u: &mut Ui, now: u64, name: &str| if let Ok(dir) = std::env::var("SHOTS") {
        let mut p = tiny_skia::Pixmap::new(480, 480).unwrap();
        p.fill(tiny_skia::Color::BLACK);
        u.draw_whole(&mut Strip::on(p.as_mut(), 1.0), &net::with(|s| s.clone()), now);
        std::fs::write(format!("{dir}/links-{name}-480x480.bgra"), p.data().chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], 255]).collect::<Vec<u8>>()).unwrap();
    };
    let mut go = |u: &mut Ui, at: &[Option<(u16, u16)>]| {
        let mut acts = vec![];
        for t in at {
            now += 33;
            acts.extend(u.update(now, *t, &net::with(|s| s.clone())).filter(|a| matches!(a, Act::Move(..) | Act::Left | Act::Press { .. })).map(|a| match a {
                Act::Move(p, to) => format!("{p} {to}"),
                Act::Press { id, .. } => id,
                _ => "left".into(),
            }));
        }
        (now, acts)
    };
    let swipe = |a: u16, b: u16| {
        let mut l: Vec<_> = (0..=8).map(|i| Some(((a as i32 + (b as i32 - a as i32) * i / 8) as u16, 240))).collect();
        l.extend([None; 20]);
        l
    };
    let hold = |x, y| [vec![Some((x, y)); 32], vec![None; 4]].concat();
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"layout":{"order":["stats","p0","settings"],"start":"stats"},"pages":[{"title":"Work","buttons":[{"id":"a","label":"Copy","icon":"clip"}]}]}"#);
    net::change(|s| s.link = crate::model::Link::Online);
    go(&mut u, &[None; 40]);
    assert_eq!(u.kind(), Some(PageKind::Stats));
    // nothing beside it: every swipe turns the page
    assert!(go(&mut u, &swipe(200, 478)).1.is_empty());
    assert_eq!(u.kind(), Some(PageKind::Face));
    go(&mut u, &swipe(400, 200));
    assert_eq!(u.kind(), Some(PageKind::Stats));
    msg(r#"{"t":"links","left":false,"right":true,"hold":true,"to":[["k","Kitchen","On your right"],["lr","Living Room","Dot"],["desk","This PC","Companion"]]}"#);
    // a short one, one that stops before the edge and one to a side with nobody there still turn it
    assert!(go(&mut u, &swipe(360, 478)).1.is_empty());
    assert!(go(&mut u, &swipe(300, 60)).1.is_empty());
    msg(r#"{"t":"show","page":"stats"}"#);
    go(&mut u, &[None; 40]);
    assert!(go(&mut u, &swipe(150, 400)).1.is_empty());
    msg(r#"{"t":"show","page":"stats"}"#);
    go(&mut u, &[None; 40]);
    assert!(go(&mut u, &swipe(300, 2)).1.is_empty());
    // off the right-hand side: it goes, and the next page is here
    msg(r#"{"t":"show","page":"stats"}"#);
    go(&mut u, &[None; 40]);
    assert_eq!(go(&mut u, &swipe(180, 476)).1, ["stats right"]);
    assert_eq!(u.kind(), Some(PageKind::Buttons(0)));
    // held, not on a button: the list. Beside it, it closes
    let (at, a) = go(&mut u, &hold(240, 440));
    assert!(a.is_empty(), "{a:?}");
    save(&mut u, at, "send-to");
    assert_eq!(go(&mut u, &[vec![Some((200, 218)); 3], vec![None; 4]].concat()).1, ["p0 lr"]);
    msg(r#"{"t":"show","page":"p0"}"#);
    go(&mut u, &[None; 40]);
    go(&mut u, &hold(240, 440));
    assert!(go(&mut u, &[vec![Some((240, 470)); 3], vec![None; 4]].concat()).1.is_empty());
    assert_eq!(u.kind(), Some(PageKind::Buttons(0)));
    // Settings stays where it is
    msg(r#"{"t":"show","page":"settings"}"#);
    go(&mut u, &[None; 40]);
    assert!(go(&mut u, &swipe(180, 476)).1.is_empty());
    // another bot's own buttons come here, with its timer; what's pressed is one of those, and swiped back it's gone
    msg(r#"{"t":"show","page":"stats"}"#);
    go(&mut u, &[None; 40]);
    msg(r#"{"t":"guest","page":"guest","own":{"title":"Cooking","buttons":[{"id":"guest:m1","label":"Eggs","icon":"timer"}]},"from":"Kitchen","left":false,"ctl":true,"timer":{"left":200,"total":300,"label":"Pasta"}}"#);
    let (at, _) = go(&mut u, &[None; 30]);
    assert!(u.visiting() && matches!(u.kind(), Some(PageKind::Buttons(crate::model::GUEST))));
    save(&mut u, at, "came");
    assert!(net::with(|s| s.timer.as_ref().is_some_and(|t| t.label == "Pasta" && t.total_s == 300)));
    go(&mut u, &[None; 60]);
    assert_eq!(go(&mut u, &[vec![Some((110, 170)); 3], vec![None; 6]].concat()).1, ["guest:m1"]);
    assert_eq!(go(&mut u, &swipe(180, 476)).1[0], "guest right");
    assert_eq!(u.kind(), Some(PageKind::Stats), "what was up before");
    // and one that's turned away from here is told of
    msg(r#"{"t":"guest","page":"music","from":"","left":true,"ctl":true}"#);
    go(&mut u, &[None; 30]);
    assert!(u.visiting());
    assert_eq!(go(&mut u, &swipe(300, 160)).1, ["left"]);
    // asked by voice: whatever is up
    msg(r#"{"t":"show","page":"stats"}"#);
    go(&mut u, &[None; 40]);
    msg(r#"{"t":"give","to":"k"}"#);
    assert_eq!(go(&mut u, &[None; 4]).1, ["stats k"]);
    msg(r#"{"t":"links","left":false,"right":false,"hold":false,"to":[]}"#);
    net::change(|s| s.timer = None);
}

/// Linked Screens in the Companion's conversation box: Send To, a page that comes and a chat. `SHOTS=folder` saves pictures.
#[test]
fn pages_in_the_box() {
    use crate::chat::{Chat, Zone};
    let _alone = alone();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.chat = true;
    e.set_side(Chat::face_side(192));
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["stats","music","settings"],"start":"face"},"pages":[]}"#);
    msg(r#"{"t":"links","left":false,"right":false,"hold":false,"to":[]}"#);
    net::change(|s| s.link = crate::model::Link::Online);
    run(&mut e, 100);
    let mut px = vec![];
    let mut draw = |c: &mut Chat, e: &Engine, name: &str| {
        c.linked(e);
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
        let (w, h) = c.window(192);
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/links-{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
        [Zone::SendTo, Zone::Send(0), Zone::Send(2), Zone::KeepIt, Zone::SendBack].map(|z| (0..h as i32).step_by(6).any(|y| (0..w as i32).step_by(6).any(|x| c.hit(x, y) == z)))
    };
    let sent = || { let mut l = vec![]; while let Ok(c) = net::CMDS.try_receive() { if let net::Cmd::Raw(m) = c && (m.starts_with("{\"t\":\"move") || m.starts_with("{\"t\":\"left")) { l.push(m); } } l };
    sent();
    let mut c = Chat::new((436, 640));
    assert_eq!(draw(&mut c, &e, "box-off"), [false; 5]);
    // the conversation goes from the box
    msg(r#"{"t":"links","left":false,"right":false,"hold":true,"to":[["main","Desk","On your left"],["k","Kitchen","Pebble"],["lr","Living Room","Dot"]]}"#);
    msg(r#"{"t":"chat_in","turns":[["What goes with sea bass?","Fennel, lemon and new potatoes."],["And to drink?","A dry white, or sparkling water with lime."]]}"#);
    run(&mut e, 50);
    assert_eq!((e.log.len(), e.log[1].you.as_deref()), (2, Some("And to drink?")));
    assert_eq!(draw(&mut c, &e, "box-chat"), [true, false, false, false, false]);
    c.menu = true;
    assert_eq!(draw(&mut c, &e, "box-send-to"), [true, true, true, false, false]);
    e.send_chat(1);
    assert_eq!(sent(), [r#"{"t":"move","page":"chat","to":"k"}"#]);
    c.menu = false;
    // the narrowest it can be
    let mut thin = Chat::new(crate::chat::LEAST);
    thin.name = "Sir Bleeps-a-Lot III".into();
    assert!(draw(&mut thin, &e, "box-narrow")[0]);
    thin.menu = true;
    assert!(draw(&mut thin, &e, "box-narrow-menu")[2]);
    // the same conversation again isn't put there twice
    msg(r#"{"t":"chat_in","turns":[["And to drink?","A dry white, or sparkling water with lime."]]}"#);
    run(&mut e, 50);
    assert_eq!(e.log.len(), 2);
    // a page comes: back, then one that's kept
    msg(r#"{"t":"stats","cpu":23,"ram":61,"gpu":12,"vram":34,"gpu_temp":48,"cpu_temp":55,"down":812,"up":44}"#);
    let page = r#"{"t":"guest","page":"stats","from":"Kitchen","left":false,"ctl":true}"#;
    msg(page);
    run(&mut e, 50);
    assert!(net::CMDS.try_receive().is_ok(), "it asks for the figures");
    assert_eq!(draw(&mut c, &e, "box-page"), [true, false, false, true, true]);
    assert!(!e.visiting());
    sent();
    e.send_back();
    run(&mut e, 50);
    assert_eq!(sent()[0], r#"{"t":"move","page":"stats","to":"back"}"#);
    assert_eq!(draw(&mut c, &e, "box-back")[3..], [false, false]);
    msg(page);
    run(&mut e, 50);
    e.keep_page();
    e.chat = false;
    run(&mut e, 800);
    assert!(e.visiting() && e.came.is_none());
    msg(r#"{"t":"links","left":false,"right":false,"hold":false,"to":[]}"#);
}

/// Intercom in the conversation box: who there is, a conversation, a card that comes, and what goes back to the bridge.
#[test]
fn intercom_in_the_box() {
    use crate::chat::{Chat, View, Zone};
    let _alone = alone();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.chat = true;
    e.set_side(Chat::face_side(192));
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["stats","settings"],"start":"face"},"pages":[]}"#);
    msg(r#"{"t":"links","left":false,"right":false,"hold":false,"to":[]}"#);
    net::change(|s| s.link = crate::model::Link::Online);
    run(&mut e, 100);
    let mut px = vec![];
    let mut draw = |c: &mut Chat, e: &Engine, name: &str| {
        c.linked(e);
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
        let (w, h) = c.window(192);
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/intercom-{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    };
    let find = |c: &Chat, z: Zone| { let (w, h) = c.window(192); (0..h as i32).step_by(5).any(|y| (0..w as i32).step_by(5).any(|x| c.hit(x, y) == z)) };
    let sent = || { let mut l = vec![]; while let Ok(c) = net::CMDS.try_receive() { if let net::Cmd::Raw(m) = c && (m.starts_with("{\"b\"") || m.contains("intercom")) { l.push(m); } } l };
    let mut c = Chat::new((420, 620));
    draw(&mut Chat::new((400, 580)), &e, "off");
    draw(&mut c, &e, "off");
    assert!(!find(&c, Zone::Intercom));
    msg(r#"{"t":"intercom","on":true,"people":[["p1","Sam","Voice note \u00b7 0:12",1],["p2","Alex","You: see you at six",0]],"open":"","msgs":[]}"#);
    draw(&mut Chat::new((400, 580)), &e, "ordinary");
    draw(&mut c, &e, "button");
    assert!(find(&c, Zone::Intercom) && !find(&c, Zone::Person(0)));
    c.show(View::People);
    draw(&mut c, &e, "people");
    assert!(find(&c, Zone::Person(0)) && find(&c, Zone::Person(1)) && find(&c, Zone::Announce) && !find(&c, Zone::Person(2)));
    // the narrowest, with Send To as well: both buttons are there
    msg(r#"{"t":"links","left":false,"right":false,"hold":true,"to":[["main","Desk","On your left"]]}"#);
    run(&mut e, 50);
    let mut thin = Chat::new(crate::chat::LEAST);
    draw(&mut thin, &e, "narrow");
    assert!(find(&thin, Zone::Intercom) && find(&thin, Zone::SendTo) && find(&thin, Zone::Close));
    msg(r#"{"t":"links","left":false,"right":false,"hold":false,"to":[]}"#);
    run(&mut e, 50);
    sent();
    // one of them
    crate::mail::open("p1");
    assert_eq!(sent().len(), 1);
    c.show(View::Person);
    msg(r#"{"t":"intercom","on":true,"people":[["p1","Sam","On my way",0]],"open":"p1","msgs":[{"id":"a","me":false,"k":"message","text":"Can you put the oven on?","at":"17:40"},{"id":"b","me":true,"k":"message","text":"Done. 200 degrees.","at":"17:41 \u00b7 Seen"},{"id":"c","me":false,"k":"note","text":"","len":"0:12","wave":[20,40,70,100,60,30,50,80,40,20,30,60,90,50,20],"play":true,"at":"17:55"},{"id":"d","me":true,"k":"message","text":"On my way","at":"17:56 \u00b7 Waiting, Sam is away"}]}"#);
    draw(&mut c, &e, "person");
    assert!(find(&c, Zone::PlayNote(2)) && find(&c, Zone::Alert) && find(&c, Zone::People) && !find(&c, Zone::PlayNote(0)));
    crate::mail::open("all");
    sent();
    draw(&mut c, &e, "announce-old");
    assert!(!find(&c, Zone::Alert) && !find(&c, Zone::Picks) && c.mail.hint() == "Announce to The Whole House\u{2026}");
    // who hears an announcement: ticked, or there because of another tick
    msg(r#"{"t":"intercom","on":true,"people":[["p1","Sam","Voice note \u00b7 0:12",1],["p2","Alex","You: see you at six",0]],"open":"all","msgs":[{"id":"a0","me":true,"k":"message","text":"Back in five minutes","at":"17:40 \u00b7 Kitchen"},{"id":"a1","me":true,"k":"message","text":"Dinner\u2019s ready","at":"18:02 \u00b7 Downstairs, Study \u00b7 Dot missed it"}],
        "send":{"chips":[["grp:g","Downstairs"],["loc:Study","Study"]],"who":"Pebble (Kitchen), Biscuit, Juniper and Moss (Study)","missed":"Dot (Hall) isn\u2019t connected, so it will miss this.",
        "top":[{"k":"house","name":"The Whole House","state":0},{"k":"all","name":"All My Bots","state":0}],
        "places":[{"k":"loc:Bedroom","name":"Bedroom","state":0},{"k":"loc:Desk","name":"Desk","state":0},{"k":"loc:Hall","name":"Hall","state":2},{"k":"loc:Kitchen","name":"Kitchen","state":2},{"k":"loc:Study","name":"Study","state":1}],
        "groups":[{"k":"grp:g","name":"Downstairs","state":1},{"k":"grp:h","name":"Upstairs","state":0},{"k":"grp:i","name":"Office","state":0}],
        "bots":[{"k":"bot:a","name":"Biscuit","state":2},{"k":"bot:b","name":"Dot","state":2},{"k":"bot:c","name":"Nook","state":0},{"k":"bot:d","name":"Pebble","state":2},{"k":"bot:e","name":"Scout","state":0}],
        "companions":[{"k":"c:desk","name":"Juniper","state":2},{"k":"c:desk2","name":"Moss","state":2}]}}"#);
    draw(&mut c, &e, "announcing");
    assert!(find(&c, Zone::Picks) && find(&c, Zone::People) && !find(&c, Zone::Alert) && c.mail.hint() == "Announce to Downstairs, Study\u{2026}");
    let mut thin = Chat::new(crate::chat::LEAST);
    thin.show(View::Person);
    draw(&mut thin, &e, "announcing-narrow");
    assert!(find(&thin, Zone::Picks));
    c.show(View::People);
    draw(&mut c, &e, "people-send-to");
    assert!(find(&c, Zone::Announce) && find(&c, Zone::Person(1)));
    c.show(View::Picks);
    draw(&mut c, &e, "send-to");
    let n = c.mail.send.as_ref().unwrap().ticks.len();
    assert!(n == 17 && (0..n).all(|i| find(&c, Zone::Tick(i))) && find(&c, Zone::Announce));
    // low and narrow: the rest is there once it's scrolled to
    thin.show(View::Picks);
    draw(&mut thin, &e, "send-to-narrow");
    assert!(find(&thin, Zone::Tick(0)) && !find(&thin, Zone::Tick(n - 1)));
    thin.scroll(-2000.0);
    draw(&mut thin, &e, "send-to-narrow-end");
    assert!(!find(&thin, Zone::Tick(0)) && find(&thin, Zone::Tick(n - 1)) && find(&thin, Zone::Announce));
    // a card comes while the box is open: it's in the conversation, and a button's press goes back once
    c.show(View::Chat);
    msg(r#"{"t":"card","n":7,"k":"alert","head":"URGENT FROM SAM","text":"Please come downstairs","btn":[["way","On My Way"],["dismiss","Dismiss"]]}"#);
    run(&mut e, 50);
    draw(&mut c, &e, "alert");
    assert!(find(&c, Zone::MailTap(0)) && find(&c, Zone::MailTap(1)));
    sent();
    e.answer_mail(7, "way");
    assert_eq!(sent(), [r#"{"b":"way","n":7,"t":"ic"}"#]);
    run(&mut e, 50);
    draw(&mut c, &e, "answered");
    assert!(!find(&c, Zone::MailTap(0)));
    msg(r#"{"t":"card","n":8,"k":"announce","head":"ANNOUNCEMENT \u00b7 SAM","text":"Dinner is ready","btn":[]}"#);
    run(&mut e, 50);
    draw(&mut c, &e, "announce");
    assert!(find(&c, Zone::MailShut));
    // with the box shut the same card is on the small screen
    e.chat = false;
    e.set_side(480);
    msg(r#"{"t":"card","n":9,"k":"message","head":"MESSAGE FROM SAM","text":"Can you put the oven on?","btn":[["reply","Reply"],["done","Done"]]}"#);
    run(&mut e, 600);
    if let Ok(dir) = std::env::var("SHOTS") {
        std::fs::write(format!("{dir}/intercom-small-480x480.rgba"), e.screen.pm.data()).unwrap();
    }
    sent();
    for _ in 0..12 { now += 16; e.tick(now, Some((308, 298))); }
    for _ in 0..20 { now += 16; e.tick(now, None); }
    assert_eq!(sent(), [r#"{"b":"done","n":9,"t":"ic"}"#]);
    // an urgent one is over any other card, and isn't kept quiet by one
    msg(r#"{"t":"error","text":"That didn't work"}"#);
    msg(r#"{"t":"card","n":19,"k":"alert","head":"URGENT FROM SAM","text":"Come down","btn":[["way","On My Way"],["dismiss","Dismiss"]]}"#);
    for _ in 0..30 { now += 16; e.tick(now, None); }
    assert!(e.ui_for_test().alerting() && e.ui_for_test().alert_sounds());
    msg(r#"{"t":"card","n":20}"#);
    for _ in 0..30 { now += 16; e.tick(now, None); }
    // held too briefly, a voice note is dropped; for longer, it goes
    e.note();
    assert!(e.wants_mic() && e.state() == "Listening" && !e.note_done(true) && !e.passing.is_empty());
    e.note();
    for _ in 0..60 { now += 16; e.tick(now, None); }
    assert!(e.note_done(true) && !e.wants_mic());
    // what's said to Intercom isn't kept with the chats
    let n = e.chats.all.len();
    msg(r#"{"t":"heard","text":"message Sam I'm running late","apart":true}"#);
    msg(r#"{"t":"reply","text":"Sent to Sam"}"#);
    for _ in 0..10 { now += 16; e.tick(now, None); }
    assert!(e.log.last().is_some_and(|l| l.apart && l.kept.is_none()) && e.chats.all.len() == n);
    msg(r#"{"t":"card","n":10}"#);
    msg(r#"{"t":"intercom","on":false}"#);
    crate::mail::NOW.lock().unwrap().open.clear();
}

/// Hours of use in a minute: nothing may grow. `SOAK=1 cargo test --release soak -- --nocapture`
#[test]
fn soak() {
    use crate::chat::Chat;
    if std::env::var("SOAK").is_err() { return }
    let _alone = alone();
    let mem = || { let s = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap(); s.lines().find(|l| l.starts_with("Private_Dirty")).unwrap().split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() };
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    let mut skin = Skin::new(280, 192, false, true);
    e.set_side(skin.side);
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["music","settings"],"start":"face"},"pages":[]}"#);
    let (mut now, mut box_, mut out, mut mates) = (0u64, Chat::new((400, 580)), vec![], vec![]);
    let was = mem();
    crate::gfx::is_cjk('\u{6f22}');
    println!("a Japanese letter: {} KB", mem().saturating_sub(was));
    println!("start {} KB", mem());
    for r in 0..12 {
        for q in 0..60u64 {
            e.ask(now, &format!("question {q}"));
            for n in 0..4 { msg(&format!(r#"{{"t":"step","text":"step {n}"}}"#)); }
            msg(&format!(r#"{{"t":"reply","text":"answer {q} {}"}}"#, "some words that wrap over lines ".repeat(20)));
            msg(&format!(r#"{{"t":"np","on":true,"song":"song {q}","artist":"a","playing":true,"pos":1,"dur":200000}}"#));
            let mut art = vec![6u8, 188, 0, 188, 0]; art.resize(5 + 188 * 188 * 2, q as u8);
            link::binary(&art);
            for _ in 0..12 { now += 16; e.tick(now, None); }
            now += 2_000;
            e.tick(now, None);
            if q % 6 == 0 {
                box_.draw(&e.log, &e.screen.pm, e.state(), "claude", q, 192, &mut out);
                e.draw_mates(&[80; 9], &mut mates);
                skin.compose(&e.screen.pm, 100);
                skin = Skin::new(280, if q % 12 == 0 { 192 } else { 96 }, false, true);
                e.set_side(skin.side);
            }
            cmds();
        }
        println!("round {r}: {} KB, {} in the log", mem(), e.log.len());
    }
}

/// A face of the user's own: in the window, in the conversation box's corner and on another Companion's card; its moods, and
/// back to the eyes. `SHOTS=folder` saves pictures.
#[test]
fn a_face_of_your_own() {
    use crate::face::pixface;
    let _alone = alone();
    // eyes and a mouth, drawn as words: a colour for each mood, so they're told apart
    let face = |moods: &[(u8, u8)]| {
        let mut v = vec![1u8, 16, 8];
        for c in [0u16, 0x7F98, 0xFFFF, 0x56BF, 0xFDC7, 0xFBCB, 0xFC78, 0xBD1F] {
            v.extend(c.to_be_bytes());
        }
        for m in 0..7 {
            v.extend([moods.iter().any(|x| x.0 == m) as u8, 20]);
        }
        let mut l = moods.to_vec();
        l.sort();
        for (m, c) in l {
            let on = |x: i32, y: i32| match m {
                1 => y == 7 && matches!(x, 3..=5 | 10..=12) || y == 12 && matches!(x, 6..=9),
                _ => matches!(y, 4..=8) && matches!(x, 3..=5 | 10..=12) || matches!(y, 12..=14) && matches!(x, 6..=9) && (y == 12 || m == 4),
            };
            for y in 0..16 {
                for x in (0..16).step_by(2) {
                    v.push((on(x, y) as u8 * c) << 4 | on(x + 1, y) as u8 * c);
                }
            }
        }
        v
    };
    let send = |id: &str, d: &[u8]| link::binary(&[&[10, 0, id.len() as u8], id.as_bytes(), d].concat());
    let count = |p: &tiny_skia::Pixmap, c: (u8, u8, u8)| p.pixels().iter().filter(|x| x.red().abs_diff(c.0) < 12 && x.green().abs_diff(c.1) < 12 && x.blue().abs_diff(c.2) < 12).count();
    const MINT: (u8, u8, u8) = (123, 243, 198);
    const BLUE: (u8, u8, u8) = (82, 215, 255);
    const AMBER: (u8, u8, u8) = (255, 186, 57);
    let shot = |p: &tiny_skia::Pixmap, name: &str| if let Ok(dir) = std::env::var("SHOTS") {
        std::fs::write(format!("{dir}/own-{name}-{}x{}.bgra", p.width(), p.height()), p.data().chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], 255]).collect::<Vec<u8>>()).unwrap();
    };
    for theme in 0..3 {
        while pixface::take().is_some() {}
        msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
        let mut e = Engine::new(Prefs { theme, playful: false, follow_pointer: false, ..Prefs::default() });
        e.set_side(480);
        let mut now = 0;
        let run = |e: &mut Engine, now: &mut u64, n: u32| for _ in 0..n { *now += 16; e.tick(*now, None); };
        run(&mut e, &mut now, 120);
        assert_eq!(count(&e.screen.pm, MINT), 0);
        send("", &face(&[(0, 1), (1, 1), (4, 1), (3, 3)]));
        run(&mut e, &mut now, 30);
        // two eyes of 15 and a mouth of 4, each pixel 26 screen pixels a side
        let lit = count(&e.screen.pm, MINT);
        assert!((lit as i32 - 34 * 26 * 26).abs() < 2500, "style {theme}: {lit}");
        assert!(most_on_a_row(&e.screen.pm) == 2, "nothing of the eyes is left");
        if theme == 2 { shot(&e.screen.pm, "window"); }
        // it blinks, and keeps clear of the edges as it looks about
        let mut least = lit;
        for _ in 0..900 {
            run(&mut e, &mut now, 1);
            least = least.min(count(&e.screen.pm, MINT));
        }
        assert!(least < lit / 2, "{least} of {lit}");
        // thinking has a picture of its own, so no "?" goes with it
        e.face.stay_awake(now);
        msg(r#"{"t":"busy","on":true}"#);
        e.ask(now, "Why is moss green?");
        run(&mut e, &mut now, 30);
        shot(&e.screen.pm, "thinking");
        assert!(count(&e.screen.pm, BLUE) > lit / 2, "style {theme}");
        assert!(most_on_a_row(&e.screen.pm) == 2);
        msg(r#"{"t":"busy","on":false}"#);
        // one that makes no sense changes nothing
        send("", &[1, 16, 8, 0]);
        send("", &[]);
        run(&mut e, &mut now, 30);
        shot(&e.screen.pm, "eyes");
        assert!(count(&e.screen.pm, MINT) == 0 && count(&e.screen.pm, BLUE) < 1000, "back to the eyes");
    }
    // in the corner of the box it's all there, in the part of the picture that shows
    let mut e = Engine::new(Prefs { theme: 2, playful: false, follow_pointer: false, ..Prefs::default() });
    let mut now = 0;
    e.chat = true;
    let c = crate::chat::Chat::new((400, 580));
    let side = c.side(192);
    e.set_side(side);
    send("", &face(&[(0, 1)]));
    // a card for another one, whose face came before it did
    send("desk2", &face(&[(0, 4)]));
    for i in 0..400 {
        now += 16;
        e.tick(now, None);
        if i > 20 {
            let rows: Vec<usize> = (0..side).filter(|y| (0..side).any(|x| e.screen.pm.pixels()[y * side + x].green() > 100)).collect();
            assert!(rows[0] > side * 92 / 480 && *rows.last().unwrap() < side * 372 / 480, "{:?}", (rows[0], rows.last()));
        }
    }
    shot(&e.screen.pm, "corner");
    msg(r#"{"t":"companions","me":"desk","list":[{"id":"desk","name":"Buddy","main":true,"eye":-1,"theme":2,"ai":"claude","label":"Claude","size":280},{"id":"desk2","name":"Sprout","main":false,"eye":-1,"theme":2,"ai":"gemini","label":"Gemini","size":280}],"groups":[{"cells":[["desk",0,0],["desk2",1,0]],"host":"desk","open":true,"to":""}]}"#);
    let mut cards = vec![];
    for _ in 0..30 { now += 16; e.tick(now, None); e.draw_mates(&[side; 2], &mut cards); }
    assert!(count(&cards[1], AMBER) > 500, "Sprout's own");
    send("desk2", &[]);
    for _ in 0..30 { now += 16; e.tick(now, None); e.draw_mates(&[side; 2], &mut cards); }
    assert_eq!(count(&cards[1], AMBER), 0);
}

/// Tap to Stop: on the bot a tap while it thinks stops it, but not the touch that asked; the Companion has no such pill.
/// `SHOTS=folder` saves pictures.
#[test]
fn tap_to_stop_on_the_bot() {
    use crate::gfx::Strip;
    use crate::{face, ui::{Act, Ui}};
    let _alone = alone();
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    net::change(|s| s.link = net::Link::Online);
    let look = || net::with(|s| s.clone());
    let mut now = 10_000u64;
    let mut run = |u: &mut Ui, ms: u64, at: Option<(u16, u16)>| {
        let mut l = vec![];
        for _ in 0..ms / 20 {
            now += 20;
            l.extend(u.update(now, at, &look()).filter(|a| !matches!(a, Act::Stats(_))));
        }
        l
    };
    let save = |u: &mut Ui, name: &str| {
        let s = look();
        let mut p = tiny_skia::Pixmap::new(480, 480).unwrap();
        p.fill(tiny_skia::Color::BLACK);
        if u.showing_face() {
            let mut f = face::Face::new(7);
            f.set_theme(face::Theme::Flow);
            f.bottom_reserved = 480 - u.under_face(&s);
            f.thinking(true);
            (0..60u64).for_each(|i| f.update(10_000 + i * 16, None));
            let still = f.still::<{ crate::engine::FINE }>(11_000, None);
            crate::engine::paint_face(&f, &still, &mut p);
            u.draw_asked_whole(&mut Strip::on(p.as_mut(), 1.0), &s);
        } else {
            u.draw_whole(&mut Strip::on(p.as_mut(), 1.0), &s, 11_000);
        }
        let red = p.pixels().iter().skip(480 * 400).filter(|c| c.red() > 200 && c.green() < 90).count();
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/stop-{name}-480x480.bgra"), p.data().chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], 255]).collect::<Vec<u8>>()).unwrap();
        }
        red > 2000
    };
    for tap_stops in [false, true] {
        let mut u = Ui::new();
        u.tap_stops = tap_stops;
        run(&mut u, 1000, None);
        // held to talk, and let go: a second touch straight away isn't a tap to stop
        assert_eq!(run(&mut u, 1200, Some((240, 200))), [Act::Voice(true)]);
        assert_eq!(run(&mut u, 200, None), [Act::Voice(false)]);
        assert!(u.thinking());
        assert!(run(&mut u, 60, Some((240, 200))).is_empty() && run(&mut u, 200, None).is_empty() && u.thinking());
        assert_eq!(save(&mut u, "face"), tap_stops);
        run(&mut u, 600, None);
        // a hold does nothing, and a tap stops it
        assert!(run(&mut u, 1500, Some((240, 200))).is_empty() && run(&mut u, 200, None).is_empty() && u.thinking());
        run(&mut u, 60, Some((100, 100)));
        let did = run(&mut u, 200, None);
        if !tap_stops {
            assert!(did.is_empty() && u.thinking());
            msg(r#"{"t":"nothing"}"#);
            run(&mut u, 40, None);
            continue;
        }
        assert_eq!(did, [Act::Stop]);
        assert!(!u.in_conversation());
        // several AIs are asked: who they are is over the pill, and once it's stopped they're forgotten
        msg(r#"{"t":"nothing"}"#);
        msg(r#"{"t":"wake","listen":false}"#);
        run(&mut u, 40, None);
        msg(r#"{"t":"all","k":"start","n":4,"ask":"q","cmp":false,"ais":[["claude","Claude"],["gemini","Gemini"],["chatgpt","ChatGPT"]]}"#);
        run(&mut u, 700, None);
        assert!(u.asked_all(&look()).is_some() && save(&mut u, "asked"));
        msg(r#"{"t":"nothing"}"#);
        run(&mut u, 40, None);
        assert!(!u.thinking() && look().all.is_none());
        // on another page it's a card that thinks
        run(&mut u, 40, Some((400, 200)));
        run(&mut u, 40, Some((100, 200)));
        run(&mut u, 800, None);
        assert!(!u.showing_face());
        msg(r#"{"t":"wake","listen":false}"#);
        run(&mut u, 700, None);
        assert!(u.thinking() && save(&mut u, "card"));
        run(&mut u, 60, Some((240, 200)));
        assert_eq!(run(&mut u, 200, None), [Act::Stop]);
    }
}

/// The chat window with everything a reply can have under it: the shelf, dragging along it, marked words, Stop, what's left
/// after a stop or a failure, reading out, and the main one leading Ask All. `SHOTS=folder` saves pictures.
#[test]
fn the_chat_window() {
    use crate::chat::{Chat, Zone};
    use crate::engine::{Entry, WHOLE};
    let _alone = alone();
    let who = |to: &str, order: &str| format!(r#"{{"t":"companions","me":"desk","list":[{{"id":"desk","name":"Buddy","main":true,"eye":-1,"theme":2,"ai":"claude","label":"Claude"}},{{"id":"desk2","name":"Sprout","eye":8380584,"theme":2,"ai":"gemini","label":"Gemini"}},{{"id":"desk3","name":"Panel","eye":16104541,"theme":2,"ai":"chatgpt","label":"ChatGPT","upright":true}},{{"id":"desk4","name":"Pip","eye":9155071,"theme":2,"ai":"grok","label":"Grok"}}],"groups":[{{"cells":[["desk4",0,0],["desk",0,1],["desk2",1,1],["desk3",2,1]],"host":"desk","open":true,"to":"{to}","order":[{order}]}}]}}"#);
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    msg(r#"{"t":"all_set","ais":[["claude","Claude"],["gemini","Gemini"],["chatgpt","ChatGPT"],["grok","Grok"]],"cmp":false,"speak":"voice"}"#);
    msg(&who("desk2", ""));
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.chat = true;
    let mut now = 1000;
    let mut c = Chat::new((400, 580));
    let mut px = vec![];
    let mut show = |c: &mut Chat, e: &mut Engine, ms: u64, name: &str| {
        for _ in 0..ms / 16 {
            now += 16;
            e.tick(now, None);
            c.team = e.team.cards();
            c.mine = c.team.iter().position(|m| m.0.id == "desk").unwrap();
            c.ease(16);
            e.set_side(c.side(192));
            e.draw_mates(&c.sides(192), &mut c.faces);
        }
        (c.now, c.ask) = (e.chat_now(), (link::ALL_SET.lock().unwrap().clone(), e.armed));
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", now / 350, 192, &mut px);
        let (w, h) = c.window(192);
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/window-{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    };
    let find = |c: &Chat, z: Zone| { let (w, h) = c.window(192); (0..h as i32).step_by(4).find_map(|y| (0..w as i32).step_by(4).find(|x| c.hit(*x, y) == z).map(|x| (x, y))) };
    // the shelf: the main one first, then as they stand on the desktop
    show(&mut c, &mut e, 2500, "ready");
    assert_eq!(c.team.iter().map(|m| m.0.id.as_str()).collect::<Vec<_>>(), ["desk", "desk4", "desk2", "desk3"]);
    assert!(c.sides(192)[2] > c.sides(192)[1] && find(&c, Zone::Speak).is_some() && find(&c, Zone::Mic).is_some());
    for z in [1, 2, 4, 8, 3, 6, 9, 12] {
        assert!(find(&c, Zone::Edge(z)).is_some(), "edge {z}");
    }
    // Pip is dragged to the end. The main one can't be, and stays first
    assert!(!c.can_move(0) && c.can_move(1));
    c.drag_card(1, (200, 12));
    show(&mut c, &mut e, 80, "dragging");
    assert_eq!(c.held.drag.unwrap().2, 2);
    c.drag_card(1, (-900, 0));
    assert_eq!(c.held.drag.unwrap().2, 1, "never before the main one");
    c.drag_card(1, (700, 0));
    show(&mut c, &mut e, 600, "dragged");
    cmds();
    let ids = c.drop_card().unwrap();
    e.put_order(ids);
    assert_eq!(cmds(), [r#"{"do":"order","ids":["desk","desk2","desk3","desk4"],"t":"group"}"#]);
    show(&mut c, &mut e, 600, "dropped");
    assert_eq!(c.team.iter().map(|m| m.0.id.as_str()).collect::<Vec<_>>(), ["desk", "desk2", "desk3", "desk4"]);
    // asked: the microphone's place is Stop. Then stopped: what can be done about it
    e.ask(now_ms(&e), "Write me a long story about a teapot.");
    msg(r#"{"t":"busy","on":true}"#);
    msg(r#"{"t":"answering","id":"desk2","follow":false}"#);
    msg(r#"{"t":"heard","text":"Write me a long story about a teapot."}"#);
    msg(r#"{"t":"step","text":"Asking Gemini"}"#);
    show(&mut c, &mut e, 200, "thinking");
    assert!(find(&c, Zone::Stop).is_some() && find(&c, Zone::Mic).is_none() && e.can_stop());
    cmds();
    e.stop();
    assert_eq!(cmds(), [r#"{"t":"stop"}"#]);
    for m in [r#"{"t":"say","on":false}"#, r#"{"t":"stopped"}"#, r#"{"t":"busy","on":false}"#] { msg(m); }
    show(&mut c, &mut e, 200, "stopped");
    assert!(e.log.len() == 1 && e.log[0].stopped && !e.can_stop() && e.talk().is_none() && e.state() == "Ready");
    assert!([Zone::Edit(0), Zone::Again(0), Zone::Another(0), Zone::Mic].map(|z| find(&c, z)).iter().all(|z| z.is_some()));
    assert_eq!(e.question(0).as_deref(), Some("Write me a long story about a teapot."));
    c.held.another = Some(0);
    show(&mut c, &mut e, 50, "another");
    assert_eq!(c.now.others.iter().map(|o| o.1.as_str()).collect::<Vec<_>>(), ["Buddy", "Panel", "Pip"]);
    assert!(find(&c, Zone::AskThem(2)).is_some());
    c.held.another = None;
    cmds();
    e.ask_another(0, "desk3");
    assert!(cmds().iter().any(|m| m == r#"{"t":"ask","text":"Write me a long story about a teapot.","to":"desk3"}"#) && e.log[1].who.as_deref() == Some("desk3"));
    // that one fails, twice
    msg(r#"{"t":"busy","on":true}"#);
    show(&mut c, &mut e, 50, "asked");
    msg(r#"{"t":"error","text":"ChatGPT is very busy right now. Try again in a minute.","twice":true}"#);
    msg(r#"{"t":"busy","on":false}"#);
    show(&mut c, &mut e, 200, "failed");
    assert!(e.log[1].problem && e.log[1].twice && find(&c, Zone::Again(1)).is_some() && find(&c, Zone::Again(0)).is_none());
    // a reply is read out, and part of it is marked to copy
    e.log = vec![Entry { you: Some("How do I keep a fern happy?".into()), who: Some("desk".into()), text: Some("Here's a week that keeps it happy.\n\nMonday: feel the top of the soil. If it's dry, water until it drains.\nFriday: turn the pot a quarter so that it grows evenly.".into()), at: "11:20".into(), took: Some(2100), steps: vec!["Asking Claude".into()], ..Default::default() }];
    show(&mut c, &mut e, 50, "reply");
    assert!(find(&c, Zone::Hear(0, WHOLE)).is_some() && find(&c, Zone::Copy(0, WHOLE)).is_some());
    cmds();
    e.hear_one(0, WHOLE, false);
    assert!(cmds()[0].starts_with(r#"{"t":"hear_it","text":"Here's a week"#) || cmds().is_empty());
    c.held.tip = true;
    show(&mut c, &mut e, 50, "reading");
    assert!(find(&c, Zone::Hush).is_some() && find(&c, Zone::Hear(0, WHOLE)).is_none());
    c.held.tip = false;
    e.hush();
    c.held.marked = Some(((3, 8), (5, 6)));
    show(&mut c, &mut e, 50, "marked");
    assert_eq!(c.marked().as_deref(), Some("feel the top of the soil. If it's dry, water until it drains.\nFriday"));
    assert!(find(&c, Zone::CopyMarked).is_some());
    c.held.marked = Some(((5, 6), (3, 8)));
    show(&mut c, &mut e, 50, "marked-back");
    assert_eq!(c.marked().as_deref(), Some("feel the top of the soil. If it's dry, water until it drains.\nFriday"), "from the end back too");
    let at = (0..1300).find_map(|y| (0..900).find(|x| c.on_words(*x, y)).map(|x| (x + 8, y + 2))).unwrap();
    assert_eq!(c.spot(at.0, at.1), Some((0, 0)), "the first letters of the question");
    c.held.marked = None;
    // all of them are asked while Sprout is picked: Buddy leads, and the two others are folded away
    let ais = r#"[["claude","Claude"],["gemini","Gemini"],["chatgpt","ChatGPT"],["grok","Grok"]]"#;
    let round = |n: u32, cmp: bool| {
        msg(r#"{"t":"busy","on":true}"#);
        msg(&format!(r#"{{"t":"all","k":"start","n":{n},"ask":"Is it better to water plants in the morning?","cmp":{cmp},"ais":{ais}}}"#));
        for (i, t) in ["Morning is better. The soil has time to drink before the day warms up.", "Morning, mostly. Evening is fine in a heatwave.", "Morning.", "Morning, at the base."].iter().enumerate() {
            msg(&format!(r#"{{"t":"all","k":"got","n":{n},"i":{i},"ms":{},"bad":false,"text":"{t}"}}"#, 1600 + i * 400));
        }
    };
    let end = |n: u32| {
        msg(&format!(r#"{{"t":"all","k":"show","n":{n}}}"#));
        msg(&format!(r#"{{"t":"all","k":"done","n":{n}}}"#));
        msg(r#"{"t":"busy","on":false}"#);
    };
    e.log.clear();
    round(31, false);
    show(&mut c, &mut e, 50, "asking-all");
    end(31);
    show(&mut c, &mut e, 100, "led");
    assert!(e.leading() && [Zone::Hear(0, 1), Zone::Hear(0, 2), Zone::Each(0)].map(|z| find(&c, z)).iter().all(|z| z.is_some()));
    assert!([Zone::Hear(0, 3), Zone::Hear(0, 4), Zone::CarryOn(0, 1)].map(|z| find(&c, z)).iter().all(|z| z.is_none()));
    e.show_each(0);
    show(&mut c, &mut e, 50, "led-all");
    assert!(find(&c, Zone::Hear(0, 4)).is_some());
    e.log.clear();
    round(32, true);
    msg(r#"{"t":"all","k":"cmp","n":32}"#);
    msg(r#"{"t":"all","k":"agreed","n":32,"ms":6800,"text":"Water in the morning. If you can only do evenings, water the soil and keep the leaves dry.","differ":"Gemini is easier on evenings in a heatwave."}"#);
    end(32);
    show(&mut c, &mut e, 100, "agreed");
    assert!([Zone::Hear(0, 0), Zone::Copy(0, 0), Zone::Each(0)].map(|z| find(&c, z)).iter().all(|z| z.is_some()));
    // made wide, and with one alone
    c.size = (760, 640);
    show(&mut c, &mut e, 50, "wide");
    // eleven of them still fit
    let l = c.team.clone();
    c.team = (0..11).map(|i| l[i % 4].clone()).collect();
    c.size = (400, 580);
    assert!(c.sides(96).iter().all(|s| *s as f32 <= 364.0 / 6.0 + 1.0) && c.taller() == 168.0);
    *link::ALL_SET.lock().unwrap() = Default::default();
    msg(r#"{"t":"companions","me":"desk","list":[],"groups":[]}"#);
    net::change(|s| s.all = None);
}

fn now_ms(_: &Engine) -> u64 {
    1000
}
#[test]
fn how_readily_it_hears() {
    use crate::model::gate;
    assert_eq!((gate(50), gate(0), gate(100)), (1.0, 2.0, 0.5), "50 is as it always was");
    assert!((0..100).all(|s| gate(s) > gate(s + 1)), "further up hears quieter sounds");
}

/// The local AI on the Companion: which one answered is written under the answer, and what it wants to do waits in the
/// box for Allow or Deny, once. `SHOTS=folder` saves the pictures.
#[test]
fn local_ai_asks_first() {
    use crate::chat::{Chat, Zone};
    let _alone = alone();
    let mut e = Engine::new(Prefs::default());
    e.chat = true;
    e.set_side(Chat::face_side(192));
    let mut c = Chat::new((400, 580));
    let (mut now, mut px) = (0u64, vec![]);
    let mut show = |c: &mut Chat, e: &mut Engine, ms: u64, name: &str| {
        for _ in 0..ms / 16 {
            now += 16;
            e.tick(now, None);
        }
        c.now = e.chat_now();
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", now / 350, 192, &mut px);
        let (w, h) = c.window(192);
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/local-{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    };
    let find = |c: &Chat, z: Zone| { let (w, h) = c.window(192); (0..h as i32).step_by(4).any(|y| (0..w as i32).step_by(4).any(|x| c.hit(x, y) == z)) };
    show(&mut c, &mut e, 1500, "ready");
    e.ask(1500, "Open my holiday plan and add a budget line");
    msg(r#"{"t":"busy","on":true}"#);
    show(&mut c, &mut e, 100, "asked");
    assert!(!find(&c, Zone::Allow(true)));
    let ask = r#"{"t":"permit","on":true,"id":7,"local":true,"run":true,"ai":"Local AI","tool":"Save Holiday plan.md?","text":"+ Budget: about 600 pounds","secs":30}"#;
    msg(ask);
    show(&mut c, &mut e, 100, "allow");
    assert!(find(&c, Zone::Allow(true)) && find(&c, Zone::Allow(false)));
    // one answer, sent once
    cmds();
    e.allow(false);
    e.allow(true);
    assert_eq!(cmds().iter().filter(|m| m.contains("permit")).collect::<Vec<_>>(), [r#"{"t":"permit","id":7,"a":"deny"}"#]);
    show(&mut c, &mut e, 50, "denied");
    assert!(!find(&c, Zone::Allow(true)));
    // left alone for its 30 seconds, it goes away, and can't be allowed any more
    msg(&ask.replace("\"id\":7", "\"id\":8"));
    crate::net::change(|s| s.permit.as_mut().unwrap().until = 0);
    show(&mut c, &mut e, 50, "too-late");
    e.allow(true);
    assert!(!find(&c, Zone::Allow(true)) && cmds().is_empty());
    // one that isn't all there can be denied, but not allowed
    msg(&ask.replace("\"id\":7", "\"id\":10,\"part\":true"));
    show(&mut c, &mut e, 50, "part");
    assert!(!find(&c, Zone::Allow(true)) && find(&c, Zone::Allow(false)));
    let answers = || cmds().iter().filter(|m| m.contains("permit")).count();
    e.allow(true);
    assert_eq!(answers(), 0);
    e.allow(false);
    assert_eq!(answers(), 1);
    // a long one is all there, and says so
    msg(&ask.replace("\"id\":7", "\"id\":11").replace("Local AI", "Gemini").replace("+ Budget", &"+ a line\\n".repeat(60)));
    show(&mut c, &mut e, 50, "long");
    let a = e.chat_now().allow.unwrap();
    assert!(a.ai == "Gemini" && a.text.lines().count() == 61 && find(&c, Zone::Allow(true)));
    e.allow(false);
    cmds();
    // Claude Code's own questions aren't shown in the conversation
    msg(r#"{"t":"permit","on":true,"id":9,"ai":"Claude","tool":"Bash","text":"cargo test","secs":60}"#);
    show(&mut c, &mut e, 50, "claude-code");
    assert!(!find(&c, Zone::Allow(true)));
    // and the answer says who gave it
    for m in [r#"{"t":"by","text":"Local AI · qwen3.5:9b"}"#, r#"{"t":"reply","text":"Nothing was changed."}"#, r#"{"t":"busy","on":false}"#] { msg(m); }
    show(&mut c, &mut e, 200, "answered");
    assert_eq!(e.log.last().unwrap().by.as_deref(), Some("Local AI · qwen3.5:9b"));
}

/// "!" and "?" in a group are on the one that's asked, whoever was picked or answered before.
#[test]
fn marks_are_on_the_one_asked() {
    let _alone = alone();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    let team = |me: &str, to: &str| msg(&format!(r#"{{"t":"companions","me":"{me}","list":[{{"id":"desk","name":"Buddy","main":true}},{{"id":"desk2","name":"Rei"}},{{"id":"desk3","name":"Pip"}}],"groups":[{{"cells":[["desk",0,0],["desk2",1,0],["desk3",2,0]],"host":"desk","to":"{to}"}}]}}"#));
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64, touch: Option<(u16, u16)>| for _ in 0..ms / 16 { now += 16; e.tick(now, touch); };
    // which one the marks are on now, by what this one tells the others
    let mut on: std::collections::BTreeMap<String, i32> = Default::default();
    let mut told = || {
        let mut picks = 0;
        while let Ok(c) = net::CMDS.try_receive() {
            let net::Cmd::Raw(m) = c else { continue };
            let v = json::parse(&m).unwrap();
            match v.str("do") {
                Some("mark") => _ = on.insert(v.str("id").unwrap().into(), v.int("what").unwrap()),
                Some("pick") => picks += 1,
                _ => {}
            }
        }
        on.retain(|_, w| *w != 0);
        (on.clone().into_iter().collect::<Vec<_>>(), picks)
    };
    let at = |l: &[(&str, i32)]| l.iter().map(|(a, b)| (a.to_string(), *b)).collect::<Vec<_>>();
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    team("desk", "desk3");
    run(&mut e, 200, None);
    told();
    // Pip is picked, and this one's own face is held: it's this one that listens and thinks, at once
    e.held_here = true;
    run(&mut e, 900, Some((240, 240)));
    assert_eq!(e.state(), "Listening");
    assert_eq!(told(), (vec![], 1), "nobody else shows it, and the question is for this one");
    run(&mut e, 200, None);
    assert_eq!(told(), (vec![], 0));
    msg(r#"{"t":"nothing"}"#);
    run(&mut e, 100, None);
    // the bar's microphone is for the one that's picked
    team("desk", "desk3");
    e.held_here = false;
    run(&mut e, 900, Some((240, 260)));
    assert_eq!(told(), (at(&[("desk3", 1)]), 0));
    run(&mut e, 200, None);
    assert_eq!(told().0, at(&[("desk3", 2)]));
    // it answers, and while that's still being said Rei is called: the marks go to Rei, not to the last one that answered
    for m in [r#"{"t":"busy","on":true}"#, r#"{"t":"answering","id":"desk3","follow":false}"#, r#"{"t":"heard","text":"How old?"}"#, r#"{"t":"reply","text":"\u201cHow old?\u201d\n\nTen."}"#] {
        msg(m);
        run(&mut e, 32, None);
    }
    assert_eq!(told().0, []);
    team("desk", "desk2");
    msg(r#"{"t":"wake","listen":true,"now":true}"#);
    run(&mut e, 64, None);
    assert_eq!(told().0, at(&[("desk2", 1)]));
    crate::audio::SPOKE.store(true, std::sync::atomic::Ordering::Relaxed);
    crate::audio::END_OF_SPEECH.store(true, std::sync::atomic::Ordering::Relaxed);
    run(&mut e, 64, None);
    crate::audio::SPOKE.store(false, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(told().0, at(&[("desk2", 2)]), "while the words are worked out");
    for m in [r#"{"t":"answering","id":"desk2","follow":false}"#, r#"{"t":"heard","text":"And you?"}"#] {
        msg(m);
        run(&mut e, 32, None);
    }
    assert_eq!(told().0, at(&[("desk2", 2)]));
    assert_eq!(e.log.iter().map(|l| (l.you.as_deref().unwrap(), l.who.as_deref().unwrap())).collect::<Vec<_>>(), [("How old?", "desk3"), ("And you?", "desk2")]);
    msg(r#"{"t":"reply","text":"\u201cAnd you?\u201d\n\nNine."}"#);
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 100, None);
    assert_eq!(told().0, []);
    // one of the others shows what it's told, and nothing once that's over
    team("desk2", "desk2");
    run(&mut e, 100, None);
    msg(r#"{"t":"group_mark","what":2}"#);
    run(&mut e, 32, None);
    assert!(e.thinks());
    msg(r#"{"t":"group_mark","what":0}"#);
    run(&mut e, 32, None);
    assert!(!e.thinks());
}

/// Gather Round with real Companions: it starts as they stand and ends as their chat box is, the eyes and names too, so
/// there's no join to see. `GRPSHOTS=folder` saves sheets of moments, for uneven shapes and an even one.
#[test]
fn a_group_gathers_round() {
    use crate::chat::Chat;
    use crate::pour::{LEN, SHUT};
    use crate::skin::{SHADOW, Shape};
    let _alone = alone();
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    let dir = std::env::var("GRPSHOTS").ok();
    let ids = ["desk", "desk2", "desk3", "desk4", "desk5", "desk6"];
    let list = [("DeskBudai", -1, "claude"), ("Pip", 16104541, "claude"), ("Sprout", 8380584, "gemini"), ("Tilly", 9422847, "chatgpt"), ("Fern", 16095936, "grok"), ("Otto", 13215743, "claude")].iter().enumerate()
        .map(|(n, (name, eye, ai))| format!(r#"{{"id":"{}","name":"{name}","main":{},"eye":{eye},"theme":2,"ai":"{ai}","label":"","upright":{},"size":280}}"#, ids[n], n == 0, n == 2)).collect::<Vec<_>>().join(",");
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let shapes: [(&str, &[(usize, i32, i32)]); 8] = [
        ("one-on-two-left", &[(0, 0, 0), (1, 0, 1), (2, 1, 1)]),
        ("one-on-two-right", &[(2, 1, 0), (0, 0, 1), (1, 1, 1)]),
        ("two-on-three", &[(0, 0, 0), (2, 1, 0), (1, 0, 1), (3, 1, 1), (4, 2, 1)]),
        ("one-on-three-middle", &[(2, 1, 0), (0, 0, 1), (1, 1, 1), (3, 2, 1)]),
        ("two-on-three-gap", &[(3, 0, 0), (2, 2, 0), (1, 0, 1), (0, 1, 1), (4, 2, 1)]),
        ("two-on-four", &[(2, 1, 0), (3, 2, 0), (1, 0, 1), (4, 1, 1), (5, 2, 1), (0, 3, 1)]),
        ("two-on-two", &[(0, 0, 0), (1, 1, 0), (2, 0, 1), (3, 1, 1)]),
        ("three-in-a-row", &[(0, 0, 0), (1, 1, 0), (2, 2, 0)]),
    ];
    for (n, (called, cells)) in shapes.iter().enumerate() {
        let dpi = if n % 2 == 0 { 192 } else { 96 };
        let k = dpi as f32 / 96.0;
        let who = |me: &str| format!(r#"{{"t":"companions","me":"{me}","list":[{list}],"groups":[{{"cells":[{}],"host":"desk","open":false,"to":"desk2"}}]}}"#, cells.iter().map(|c| format!(r#"["{}",{},{}]"#, ids[c.0], c.1, c.2)).collect::<Vec<_>>().join(","));
        // each as it is on the desktop, looking straight ahead
        let mut stand = vec![];
        for (id, col, row) in cells.iter().filter(|c| c.0 != 0).chain(cells.iter().filter(|c| c.0 == 0)) {
            let eye = [None, Some(16104541), Some(8380584), Some(9422847), Some(16095936), Some(13215743)][*id];
            let mut e = Engine::new(Prefs { theme: 2, eye, upright: *id == 2, ..Prefs::default() });
            msg(&who(ids[*id]));
            let mut s = Skin::shaped(280, dpi, false, true, Shape::default());
            e.set_side(s.side);
            run(&mut e, 2000);
            e.settle(false);
            run(&mut e, 400);
            s = Skin::shaped(280, dpi, false, true, Shape { joins: e.team.joins(), ..Default::default() });
            // (at rest they float about a little: a few pixels at most)
            let (is, to) = (crate::spring::find(&e.screen.pm).unwrap(), e.eyes_at_rest(s.side, false).unwrap());
            assert!(is.iter().zip(to).all(|(a, b)| (a.x - b.x).abs().max((a.y - b.y).abs()) < 5.0 * k), "{is:?} {to:?}");
            stand.push((s.compose(&e.screen.pm, 100).to_vec(), s, *col, *row, e));
        }
        let (_, s, col, row, _) = stand.last().unwrap();
        let (screen, small, home) = (s.side, s.w - 2 * s.margin, (*col, *row));
        let mut e = stand.pop().map(|s| { stand.push((s.0, s.1, s.2, s.3, Engine::new(Prefs::default()))); s.4 }).unwrap();
        e.chat = true;
        for (id, q, a) in [("desk3", "Best time to water it?", "Morning, so the leaves dry."), ("desk2", "Tallest mountain in Wales?", "Yr Wyddfa, at 1,085 metres. The Llanberis path is the easiest walk.")] {
            msg(&format!(r#"{{"t":"answering","id":"{id}","follow":false}}"#));
            msg(&format!(r#"{{"t":"heard","text":"{q}"}}"#));
            msg(&format!(r#"{{"t":"reply","text":"\u201c{q}\u201d\n\n{a}"}}"#));
        }
        run(&mut e, 100);
        let mut c = Chat::new((400, 580));
        (c.team, c.mine) = (e.team.cards(), 0);
        assert_eq!(c.team.len(), cells.len());
        e.set_side(c.side(dpi));
        run(&mut e, 1000);
        e.settle(false);
        run(&mut e, 400);
        // the box, with only the eyes of the one that has it: the others look about
        let (mut words, mut real) = (vec![], vec![]);
        let blank = tiny_skia::Pixmap::new(e.screen.pm.width(), e.screen.pm.height()).unwrap();
        c.draw(&e.log, &blank, "Ready", "Claude", 0, dpi, &mut words);
        c.draw(&e.log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut real);
        let (ww, wh) = c.window(dpi);
        let far = |f: fn(&(usize, i32, i32)) -> i32| cells.iter().map(f).max().unwrap() + 1;
        let (gw, gh) = (far(|c| c.1) * small as i32, far(|c| c.2) * small as i32);
        let at = ((gw - (400.0 * k) as i32) / 2, gh - (580.0 * k) as i32);
        let p = e.pour(&c, k, at, small, screen, None).unwrap();
        let (x, y, w, h) = p.canvas();
        let mut px = vec![];
        // how far off the picture is, inside the black: the average, and how many points are quite different
        let off = |px: &[u32], real: &[u32], (rw, rh): (usize, usize), m: usize, at: (i32, i32), skip: &dyn Fn(usize, usize) -> bool| {
            let (mut sum, mut bad, mut n) = (0u64, 0, 0u64);
            for j in m..rh - m { for i in (m..rw - m).filter(|i| !skip(*i, j)) {
                let a = px[(at.1 + (j as i32 - m as i32) - y) as usize * w + (at.0 + (i as i32 - m as i32) - x) as usize];
                let d = [0, 8, 16, 24].map(|sh| (a >> sh & 255).abs_diff(real[j * rw + i] >> sh & 255)).into_iter().max().unwrap();
                (sum, bad, n) = (sum + d as u64, bad + usize::from(d > 60), n + 1);
            } }
            (sum as f32 / n as f32, bad as f32 / n as f32)
        };
        assert_eq!((p.home().0 * k).round() as i32, home.0 * small as i32);
        for (t, opening) in [(0.0, true), (SHUT, false)] {
            p.draw(t, opening, &words, ww, (w, h), &mut px);
            for (real, s, col, row, _) in &stand {
                let d = off(&px, real, (s.w, s.h), s.margin, (col * small as i32, row * small as i32), &|_, j| (s.h / 5..s.h * 7 / 10).contains(&j));
                assert!(d.0 < 1.0 && d.1 < 0.004, "{called}: {col}, {row} isn't as it stands: {d:?}");
            }
        }
        for (t, opening) in [(LEN, true), (0.0, false)] {
            p.draw(t, opening, &words, ww, (w, h), &mut px);
            // (not the eyes, which float about)
            let faces: Vec<_> = (0..c.team.len()).map(|n| c.card_face(n, k)).collect();
            let d = off(&px, &real, (ww, wh), (SHADOW * k) as usize, at, &|i, j| faces.iter().any(|f| (j as f32) < f.y + f.h * 0.75 && (j as f32) > f.y && (i as f32) > f.x && (i as f32) < f.x + f.w));
            assert!(d.0 < 0.8 && d.1 < 0.002, "{called}: the box isn't as it is: {d:?}");
        }
        let Some(dir) = &dir else { continue };
        for (opening, name) in [(true, "opening"), (false, "closing")] {
            let whole = if opening { LEN } else { SHUT };
            let parts = [0.0, 0.15, 0.25, 0.35, 0.45, 0.6, 0.7, 0.8, 0.9, 1.0];
            let (s, across) = (if dpi == 96 { 1 } else { 2 }, 5);
            let (sw, sh) = (w / s, h / s);
            let mut out = vec![0u8; sw * across * sh * 2 * 4];
            for (n, part) in parts.iter().enumerate() {
                p.draw(whole * part, opening, &words, ww, (w, h), &mut px);
                for y in 0..sh { for x in 0..sw {
                    let to = ((y + n / across * sh) * sw * across + x + n % across * sw) * 4;
                    for (i, (sh, back)) in [(0, 0x70), (8, 0x40), (16, 0x35)].into_iter().enumerate() {
                        let sum: u32 = (0..s * s).map(|j| px[(y * s + j / s) * w + x * s + j % s]).map(|c| (c >> sh & 255) + (255 - (c >> 24)) * back / 255).sum();
                        out[to + i] = (sum / (s * s) as u32).min(255) as u8;
                    }
                    out[to + 3] = 255;
                } }
            }
            std::fs::write(format!("{dir}/{called}-{name}-{}x{}.bgra", sw * across, sh * 2), out).unwrap();
        }
    }
}

/// A group's animations in the box they share, drawn as they are in the app: each one begins and ends with everyone's own face,
/// nothing jumps on the way in or out, and it's quick enough. `GRPSHOTS=folder` saves some moments of each.
#[test]
fn a_group_plays_in_its_box() {
    use crate::chat::{Chat, SIDE_W};
    use crate::engine::Entry;
    use crate::grp::{Part, Settings, boxed, shelf::How, side};
    let _alone = alone();
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let l = [("desk", "Buddy", -1), ("desk2", "Sprout", 8380584), ("desk3", "Panel", 16104541), ("desk4", "Pip", 9155071)];
    let list: Vec<String> = l.iter().enumerate().map(|(i, (id, name, eye))| format!(r#"{{"id":"{id}","name":"{name}","main":{},"eye":{eye},"theme":2,"ai":"claude","label":"Claude","size":280}}"#, i == 0)).collect();
    let cells: Vec<String> = l.iter().enumerate().map(|(i, m)| format!(r#"["{}",{i},0]"#, m.0)).collect();
    msg(&format!(r#"{{"t":"companions","me":"desk","list":[{}],"groups":[{{"cells":[{}],"host":"desk","open":true,"to":"desk3"}}]}}"#, list.join(","), cells.join(",")));
    let mut e = Engine::new(Prefs { theme: 2, follow_pointer: false, playful: false, ..Prefs::default() });
    e.chat = true;
    e.tick(0, None);
    let mut c = Chat::new((400, 578));
    c.team = e.team.cards();
    let say = |you: &str, who: &str, text: &str, at: &str| Entry { you: Some(you.into()), who: Some(who.into()), text: Some(text.into()), at: at.into(), took: Some(1900), ..Default::default() };
    let log = [say("How do I keep basil alive?", "desk3", "Water it from below, twice a week.", "10:24"), say("Can it live on a windowsill?", "desk", "Yes. A bright one, away from draughts.", "10:26")];
    let dir = std::env::var("GRPSHOTS").ok();
    let set = Settings::default();
    let (clock, mut out) = (std::cell::Cell::new(0u64), vec![]);
    struct Say {
        caret: Option<f32>,
        thinking: Option<usize>,
        landed: bool,
    }
    const NONE: Say = Say { caret: None, thinking: None, landed: false };
    let step = |e: &mut Engine, c: &mut Chat, log: &[Entry], s: Say, out: &mut Vec<u32>| {
        clock.set(clock.get() + 16);
        let now = clock.get();
        e.set_side(c.side(144));
        e.tick(now, None);
        c.ease(16);
        e.draw_mates(&c.sides(144), &mut c.faces);
        c.rests = e.stands();
        let caret = s.caret.map(|a| c.typing_at(a));
        c.play_on(&boxed::Now { now, dt: 0.016, set: &set, may: true, caret, sent: false, thinking: s.thinking, landed: s.landed, batted: None });
        e.hold = c.grp.on();
        if let Some((o, ..)) = c.grp.shoved() {
            c.slide = (o * SIDE_W).round();
        }
        c.draw(log, &e.screen.pm, "Ready", "Claude", 0, 144, out);
    };
    // everyone's eyes: the middle of what's lit on their part of the shelf
    let eyes = |c: &Chat, out: &[u32]| -> Vec<Option<(f32, f32)>> {
        let w = c.window(144).0;
        (0..4).map(|n| {
            let f = c.card_face(n, 1.5);
            let x0 = f.x + (c.slide * 1.5).round();
            let (mut sum, mut at) = (0.0, (0.0, 0.0));
            for y in f.y as usize..(f.y + f.h * 0.8) as usize {
                for x in x0 as usize..(x0 + f.w) as usize {
                    let p = out[y * w + x];
                    if (p >> 8 & 255).max(p >> 16 & 255) > 70 {
                        (sum, at) = (sum + 1.0, (at.0 + x as f32 - x0, at.1 + y as f32 - f.y));
                    }
                }
            }
            (sum > 40.0).then(|| (at.0 / sum, at.1 / sum))
        }).collect()
    };
    let bmp = |c: &Chat, out: &[u32]| (c.window(144), out.to_vec());
    let mut all: Vec<(crate::grp::Kind, bool)> = vec![];
    all.extend((1..=9).map(|n| ((Part::Chat, n), false)));
    all.extend(side::BUILT.iter().map(|n| ((Part::Side, *n), false)));
    all.extend([((Part::Chat, 0), true), ((Part::Chat, 200), true)]);
    for (kind, live) in all {
        let clears = kind.0 == Part::Chat && boxed::CLEARS.contains(&kind.1);
        if kind.0 == Part::Side {
            c.slide = if side::opens(kind.1) { 0.0 } else { SIDE_W };
        }
        let pick = |c: &mut Chat, n: usize| c.team.iter_mut().enumerate().for_each(|(i, m)| m.1 = i == n);
        pick(&mut c, if kind == (Part::Chat, boxed::CHOSEN) { 1 } else { 2 });
        for _ in 0..80 {
            step(&mut e, &mut c, &log, NONE, &mut out);
        }
        assert!(!c.grp.on());
        let mut was = eyes(&c, &out);
        let pieces = if clears { c.pieces() } else { vec![] };
        assert!(!clears || pieces.len() > 10);
        pick(&mut c, 2);
        if !live {
            assert!(boxed::fits(kind, &c.stand().unwrap()), "{kind:?}");
            c.grp.start(kind, How { seed: 5, from: 1, to: 2, who: 2 }, pieces, clock.get());
        }
        let (mut shots, mut f, mut slow, mut rest) = (vec![], 0u32, 0u128, 0);
        while f < 1200 && rest < 40 {
            let s = match kind.1 {
                200 => Say { caret: (f < 240).then_some((f / 12) as f32 * 0.03), ..NONE },
                0 if live => Say { thinking: (f < 200).then_some(2), landed: f == 200, ..NONE },
                _ => NONE,
            };
            let from = std::time::Instant::now();
            step(&mut e, &mut c, if clears { &[] } else { &log }, s, &mut out);
            slow += from.elapsed().as_micros();
            let at = eyes(&c, &out);
            // (in the first moments and the last ones, where it changes over)
            if f < 4 || rest > 0 && rest < 3 {
                for (n, (a, b)) in at.iter().zip(&was).enumerate() {
                    if let (Some(a), Some(b)) = (a, b) {
                        // (starting in the middle of a blink moves the middle of what's lit a little)
                        assert!((a.0 - b.0).hypot(a.1 - b.1) < if f == 0 { 6.5 } else { 4.5 }, "{kind:?}: {n} jumps from {b:?} to {a:?} in picture {f}");
                    }
                }
            }
            was = at;
            rest = if c.grp.on() { 0 } else { rest + 1 };
            assert!(f != 30 || c.grp.on(), "{kind:?} doesn't start");
            if f % 24 == 6 {
                shots.push(bmp(&c, &out));
            }
            f += 1;
        }
        assert!(f < 1200, "{kind:?} never ends");
        let each = slow / f as u128;
        assert!(each < 60_000, "{kind:?}: {each} us a picture");
        if let Some(d) = &dir {
            eprintln!("{kind:?}: {:.1} s, {each} us a picture", f as f32 * 0.016);
            let part = if kind.0 == Part::Side { "side" } else { "chat" };
            for (i, ((w, h), px)) in shots.iter().enumerate() {
                std::fs::write(format!("{d}/{part}-{}-{i:02}-{w}x{h}.bgra", kind.1), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<_>>()).unwrap();
            }
        }
    }
    // the group is over while they shove the side bar: nothing is left holding it
    c.slide = 0.0;
    c.grp.start((Part::Side, side::BUILT[0]), How::default(), vec![], clock.get());
    (0..30).for_each(|_| step(&mut e, &mut c, &log, NONE, &mut out));
    assert!(c.grp.shoves() && c.grp.shoved().is_some());
    c.team.clear();
    c.alone_again();
    assert!(!c.grp.shoves() && c.grp.shoved().is_none());
    msg(r#"{"t":"companions","me":"desk","list":[],"groups":[]}"#);
}

/// Message Animations 1 to 8: each one sent, and coming in with its card. `POSTS=folder` saves pictures, a sheet for each.
#[test]
fn message_animations() {
    let _alone = alone();
    let dir = std::env::var("POSTS").ok();
    let mut now = 0;
    for n in 1..=8 {
        for coming in [false, true] {
            crate::net::with(|s| *s = crate::model::Shared::new());
            let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
            msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude"}"#);
            crate::net::with(|s| s.link = crate::model::Link::Online);
            let tick = |e: &mut Engine, now: &mut u64, ms: u64| for _ in 0..ms.div_ceil(16) { *now += 16; e.tick(*now, None); };
            tick(&mut e, &mut now, 2600);
            let mut sheet: Vec<Vec<u8>> = vec![];
            let mut side = 0;
            let tells = n == 6 || n == 8;
            if coming {
                let kind = ["message", "message", "note", "note", "alert", "announce", "announce", "announce"][n - 1];
                msg(&format!(r#"{{"t":"card","n":{},"k":"{kind}","head":"Message \u00b7 Dana","text":"Tea is ready!","sub":"Just now","wave":[10,60,90,40,20,70],"btn":[["reply","Reply"],["done","Done"]],"max":30,"film":[{n},0,100,7,0,0]}}"#, n + 40));
            } else {
                msg(&format!(r#"{{"t":"post","film":[{n},1,100,7,0,0],"text":"Sent to Dana"}}"#));
            }
            let mut played = 0;
            for i in 0..200 {
                tick(&mut e, &mut now, 48);
                let on = e.face.posting().is_some();
                played += on as u32;
                side = e.screen.pm.width();
                if i % 5 == 0 && dir.is_some() {
                    sheet.push(e.screen.pm.data().to_vec());
                }
                if tells && coming && i == 170 {
                    msg(r#"{"t":"card","n":0}"#); // (it has been read out)
                }
                if !on && i > 4 && !(coming && tells) {
                    break;
                }
            }
            assert!(played > 20, "{n} {coming}: played for {played}");
            tick(&mut e, &mut now, 4000);
            assert!(e.face.posting().is_none(), "{n} {coming}: it ends");
            if let Some(dir) = &dir {
                sheet.push(e.screen.pm.data().to_vec());
                let (cols, s) = (8, side as usize);
                let rows = sheet.len().div_ceil(cols);
                let mut out = vec![90u8; cols * s * rows * s * 4];
                for (k, f) in sheet.iter().enumerate() {
                    for y in 0..s - 2 {
                        let at = ((k / cols * s + y) * cols * s + k % cols * s) * 4;
                        out[at..at + (s - 2) * 4].copy_from_slice(&f[y * s * 4..(y * s + s - 2) * 4]);
                    }
                }
                std::fs::write(format!("{dir}/{n}-{}-{}x{}.rgba", if coming { "in" } else { "sent" }, cols * s, rows * s), out).unwrap();
            }
        }
    }
}

/// Message Animations with the chat box open: one goes, one comes and opens into its card. `POSTS=folder` saves pictures.
#[test]
fn chat_box_post() {
    let _alone = alone();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude"}"#);
    let mut now = 0;
    e.chat = true;
    e.set_side(crate::chat::Chat::face_side(144));
    let mut c = crate::chat::Chat::new((400, 580));
    let mut px = vec![];
    let mut run = |e: &mut Engine, c: &mut crate::chat::Chat, ms: u64, name: &str| {
        let mut seen = 0;
        for i in 0..ms / 16 {
            now += 16;
            e.tick(now, None);
            c.linked(e);
            if e.batted.is_some() {
                seen += 1;
            }
            if i % 9 == 0 {
                c.draw(&e.log, &e.screen.pm, "Ready", "Claude", 0, 144, &mut px);
                if let Some(dir) = std::env::var("POSTS").ok().filter(|_| !name.is_empty()) {
                    let (w, h) = c.window(144);
                    std::fs::write(format!("{dir}/box-{name}-{:02}-{w}x{h}.rgba", i / 9), px.iter().flat_map(|p| { let b = p.to_le_bytes(); [b[2], b[1], b[0], b[3]] }).collect::<Vec<u8>>()).unwrap();
                }
            }
        }
        seen
    };
    run(&mut e, &mut c, 2600, "");
    msg(r#"{"t":"post","film":[1,1,100,7,0,1],"text":"Sent to Dana"}"#);
    assert!(run(&mut e, &mut c, 3300, "sent") > 150);
    assert!(e.batted.is_none() && e.face.posting().is_none(), "the other one isn't played as well");
    msg(r#"{"t":"card","n":7,"k":"message","head":"MESSAGE FROM DANA","text":"Can you put the oven on?","btn":[["reply","Reply"],["done","Done"]],"film":[1,0,100,7,0,1]}"#);
    assert!(run(&mut e, &mut c, 2700, "in") > 120);
    assert_eq!(c.letter.n, 7);
    // switched off: the card is just there
    msg(r#"{"t":"card","n":8,"k":"message","head":"MESSAGE FROM DANA","text":"And the hob","btn":[["done","Done"]],"film":[1,0,100,7,0,0]}"#);
    assert_eq!(run(&mut e, &mut c, 300, ""), 0);
    // the box is shut: what came in through it doesn't come again
    e.chat = false;
    run(&mut e, &mut c, 300, "");
    assert!(e.snap_mail().n == 8 && e.face.posting().is_none());
    e.chat = true;
    msg(r#"{"t":"card","n":9}"#);
    // tried from the app, twice: out and in each time, and the card goes by itself
    for _ in 0..2 {
        msg(r#"{"t":"post","film":[0,2,100,7,0,1],"text":"Open my chat box to see that one"}"#);
        assert!(run(&mut e, &mut c, 6000, "") > 300);
        assert_eq!(c.letter.n, u32::MAX);
        run(&mut e, &mut c, 21_000, "");
        assert_eq!(c.letter.n, 0);
    }
}

/// Message Animations of joined Companions: each its own part of one picture, from what the one with the card tells the
/// rest. `POSTS=folder` saves sheets of moments.
#[test]
fn joined_message_animations() {
    let _alone = alone();
    let dir = std::env::var("POSTS").ok();
    let ids = ["desk", "desk2", "desk3", "desk4", "desk5", "desk6", "desk7", "desk8"];
    let list = ids.iter().enumerate().map(|(n, id)| format!(r#"{{"id":"{id}","name":"N{n}","main":{},"eye":-1,"theme":2,"ai":"claude","label":"","upright":false,"size":280}}"#, n == 0)).collect::<Vec<_>>().join(",");
    let two: &[(i32, i32)] = &[(0, 0), (1, 0)];
    let shapes: [(&str, &[(i32, i32)]); 9] = [("square", &[(0, 0), (1, 0), (0, 1), (1, 1)]), ("row5", &[(2, 0), (0, 0), (1, 0), (3, 0), (4, 0)]), ("two-on-three", &[(0, 0), (1, 0), (0, 1), (1, 1), (2, 1)]), ("three-on-three", &[(1, 1), (0, 0), (1, 0), (2, 0), (0, 1), (2, 1)]), ("four-on-four", &[(3, 1), (0, 0), (1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)]), ("row3", &[(0, 0), (1, 0), (2, 0)]), ("two", two), ("corner", &[(0, 1), (1, 1), (1, 0)]), ("stack", &[(0, 0), (0, 1)])];
    let mut now = 0u64;
    let clock = 1_800_000_000_000i64;
    for (shape, cells) in shapes {
        let who = |me: &str| format!(r#"{{"t":"companions","me":"{me}","list":[{list}],"groups":[{{"cells":[{}],"host":"desk","open":false,"to":"desk"}}]}}"#, cells.iter().enumerate().map(|(i, c)| format!(r#"["{}",{},{}]"#, ids[i], c.0, c.1)).collect::<Vec<_>>().join(","));
        for n in 1..=6u8 {
            // (what came for one mustn't reach the next, as they'd each be a program of their own)
            let mut all: Vec<Engine> = vec![];
            let mut snaps = vec![];
            for i in 0..cells.len() {
                crate::net::with(|s| *s = crate::model::Shared::new());
                msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude"}"#);
                crate::net::with(|s| s.link = crate::model::Link::Online);
                let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
                msg(&who(ids[i]));
                for _ in 0..160 {
                    now += 16;
                    e.around.clear = true;
                    e.tick(now, None);
                }
                assert_eq!(e.team.me, ids[i]);
                snaps.push(crate::net::with(|s| s.clone()));
                all.push(e);
            }
            let from = now;
            let sends = n == 1 || n == 5;
            let suits = crate::grp::post::suits(n, cells, 0, "ANNOUNCEMENT \u{b7} DANA", "Tea is ready!");
            assert_eq!(suits, n != 6 || shape != "stack", "{n} {shape}");
            let told = crate::grp::post::part(n, &crate::grp::post::Cast::new(cells, 0, 0), 5.0, "DANA: TEA IS READY!");
            let mut played = vec![0u32; cells.len()];
            let mut sheet: Vec<Vec<Vec<u8>>> = vec![];
            let steps = 560;
            for step in 0..steps {
                now += 16;
                for (i, e) in all.iter_mut().enumerate() {
                    crate::net::with(|s| *s = snaps[i].clone());
                    if step == 0 && i == 0 {
                        if sends {
                            msg(&format!(r#"{{"t":"post","film":[1,1,100,7,{n},0],"text":"Sent"}}"#));
                        } else {
                            let k = ["", "", "message", "note", "alert", "", "announce"][n as usize];
                            msg(&format!(r#"{{"t":"card","n":9,"k":"{k}","head":"ANNOUNCEMENT \u00b7 DANA","text":"Tea is ready!","wave":[10,60,90,40,20,70],"btn":[["reply","Reply"],["done","Done"]],"max":30,"film":[0,0,100,7,{n},0,5]}}"#));
                        }
                    }
                    if step == 330 && i == 0 && n == 6 {
                        msg(r#"{"t":"card","n":0}"#);
                    }
                    // (the bridge would pass these on)
                    if step == 2 && i > 0 && suits {
                        msg(&format!(r#"{{"t":"group_post","n":{n},"lead":"desk","at":{},"pace":100,"secs":5,"words":"DANA: TEA IS READY!"}}"#, clock + 16 + crate::grp::post::wait(n)));
                    }
                    if step == 332 && i > 0 && n == 6 {
                        msg(r#"{"t":"group_post","over":2}"#);
                    }
                    e.around.clear = true;
                    e.around.clock = clock + (now - from) as i64;
                    e.tick(now, None);
                    let on = e.face.posting().is_some_and(|p| p.joint());
                    played[i] += on as u32;
                    snaps[i] = crate::net::with(|s| s.clone());
                }
                if dir.is_some() && step % 14 == 6 {
                    sheet.push(all.iter().map(|e| e.screen.pm.data().to_vec()).collect());
                }
            }
            if suits {
                let took = told.unwrap().over;
                assert!(played.iter().all(|p| *p > 100), "{n} {shape}: {played:?} of {took}");
                assert!(all.iter().all(|e| e.face.posting().is_none()), "{n} {shape}: it ends");
            } else {
                assert!(played.iter().all(|p| *p == 0));
            }
            if let Some(dir) = &dir {
                let s = all[0].screen.pm.width() as usize;
                let (w, h) = cells.iter().fold((0, 0), |a, c| (a.0.max(c.0 as usize + 1), a.1.max(c.1 as usize + 1)));
                let (cols, half) = (if w > 2 { 4 } else { 6 }, s / 2);
                let (cw, ch) = (w * half + 12, h * half + 12);
                let rows = sheet.len().div_ceil(cols);
                let (tw, th) = (cols * cw, rows * ch);
                let mut out = vec![110u8; tw * th * 4];
                for (k, f) in sheet.iter().enumerate() {
                    for (c, px) in cells.iter().zip(f) {
                        for y in 0..half {
                            for x in 0..half {
                                let to = ((k / cols * ch + c.1 as usize * half + y) * tw + k % cols * cw + c.0 as usize * half + x) * 4;
                                let at = (y * 2 * s + x * 2) * 4;
                                out[to..to + 4].copy_from_slice(&px[at..at + 4]);
                            }
                        }
                    }
                }
                std::fs::write(format!("{dir}/joined-{n}-{shape}-{tw}x{th}.rgba"), out).unwrap();
            }
        }
    }
    // put away early by the one with the card: the rest stop too
    use crate::grp::post::{Told, read};
    let j = |s: &str| read(&crate::json::parse(s).unwrap());
    assert!(j(r#"{"t":"group_post","over":1}"#) && !j(r#"{"t":"group_play"}"#));
    assert_eq!(std::mem::take(&mut *crate::grp::post::TOLD.lock().unwrap()).last(), Some(&Told::Stop));
}

/// When a card's animation is over, the card stays as it is: the face doesn't show through in between.
#[test]
fn a_card_stays_up_after_its_animation() {
    let _alone = alone();
    for (n, kind) in [(1, "message"), (3, "note"), (5, "alert"), (7, "announce")] {
        crate::net::with(|s| *s = crate::model::Shared::new());
        let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
        msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude"}"#);
        crate::net::with(|s| s.link = crate::model::Link::Online);
        let mut now = 0;
        let mut tick = |e: &mut Engine| { now += 16; e.tick(now, None); };
        for _ in 0..160 { tick(&mut e); }
        msg(&format!(r#"{{"t":"card","n":3,"k":"{kind}","head":"MESSAGE FROM DANA","text":"Tea is ready!","wave":[10,60,90],"btn":[["reply","Reply"]],"max":30,"film":[{n},0,100,7,0,0]}}"#));
        tick(&mut e);
        while e.face.posting().is_some() { tick(&mut e); }
        // (white: the words are thin, and eyes are big)
        let white = |e: &Engine| e.screen.pm.pixels().iter().filter(|p| p.red() > 240 && p.green() > 240 && p.blue() > 240).count();
        let usual = { let mut l = vec![]; for _ in 0..40 { l.push(white(&e)); tick(&mut e); } l };
        assert!(usual.iter().all(|w| w.abs_diff(usual[39]) < 600), "{n}: {usual:?}");
    }
}

/// A Message Animation comes before one that's only for fun, and leaves nothing of it behind.
#[test]
fn a_treat_gives_way_to_a_message() {
    let _alone = alone();
    crate::net::with(|s| *s = crate::model::Shared::new());
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude"}"#);
    crate::net::with(|s| s.link = crate::model::Link::Online);
    let now = std::cell::Cell::new(0);
    let tick = |e: &mut Engine, n: u32| for _ in 0..n { now.set(now.get() + 16); e.tick(now.get(), None); };
    tick(&mut e, 160);
    // (Level Up, Evolution and Power Up)
    for n in 11..14 {
        msg(r#"{"t":"card","n":0}"#);
        tick(&mut e, 2);
        e.face.show_idle(n, now.get());
        tick(&mut e, 90);
        assert!(e.face.showing_off(), "{n}");
        msg(&format!(r#"{{"t":"card","n":{},"k":"message","head":"MESSAGE FROM DANA","text":"Tea is ready!","btn":[["done","Done"]],"film":[1,0,100,7,0,0]}}"#, n + 5));
        tick(&mut e, 2);
        assert!(e.face.posting().is_some() && !e.face.is_coming(), "{n}");
        tick(&mut e, 400);
        assert!(e.face.posting().is_none() && !e.face.showing_off(), "{n}");
        msg(r#"{"t":"card","n":0}"#);
        tick(&mut e, 60);
    }
}

/// Chat Box Post in a box that 2 to 8 of them share: the letter goes to each of them once and never out of the top of the box, and the card is
/// up at the end. `POSTS=folder` saves pictures.
#[test]
fn shared_box_post() {
    use crate::chat::Chat;
    use crate::grp::{Settings, boxed};
    let _alone = alone();
    let dir = std::env::var("POSTS").ok();
    for n in 2..=8usize {
        crate::net::with(|s| *s = crate::model::Shared::new());
        msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude"}"#);
        let id = |i: usize| if i == 0 { "desk".to_string() } else { format!("desk{}", i + 1) };
        let eyes = [-1, 8380584, 16104541, 9155071, 16095936, 13215743, 9422847, 8380584];
        let list: Vec<String> = (0..n).map(|i| format!(r#"{{"id":"{}","name":"N{i}","main":{},"eye":{},"theme":2,"ai":"claude","label":"Claude","size":280}}"#, id(i), i == 0, eyes[i])).collect();
        let cells: Vec<String> = (0..n).map(|i| format!(r#"["{}",{},{}]"#, id(i), i % 4, i / 4)).collect();
        msg(&format!(r#"{{"t":"companions","me":"desk","list":[{}],"groups":[{{"cells":[{}],"host":"desk","open":true,"to":"desk"}}]}}"#, list.join(","), cells.join(",")));
        let mut e = Engine::new(Prefs { theme: 2, follow_pointer: false, playful: false, ..Prefs::default() });
        e.chat = true;
        let mut c = Chat::new((400, 578));
        let (mut now, mut out, set) = (0, vec![], Settings::default());
        // where the letter was, and when its card was up
        let mut run = |e: &mut Engine, c: &mut Chat, ms: u64, name: &str| {
            let mut path = vec![];
            for i in 0..ms / 16 {
                now += 16;
                e.set_side(c.side(144));
                e.tick(now, None);
                c.team = e.team.cards();
                c.linked(e);
                c.ease(16);
                e.draw_mates(&c.sides(144), &mut c.faces);
                c.rests = e.stands();
                c.play_on(&boxed::Now { now, dt: 0.016, set: &set, may: true, caret: None, sent: false, thinking: None, landed: false, batted: e.batted });
                e.hold = c.grp.on();
                if let (Some(b), Some(s)) = (e.batted, c.stand()) {
                    path.extend(b.at_shelf(&s).map(|l| l.0));
                }
                if i % 12 == 0 {
                    c.draw(&e.log, &e.screen.pm, "Ready", "Claude", 0, 144, &mut out);
                    if let Some(dir) = dir.as_ref().filter(|_| !name.is_empty()) {
                        let (w, h) = c.window(144);
                        std::fs::write(format!("{dir}/shared{n}-{name}-{:02}-{w}x{h}.rgba", i / 12), out.iter().flat_map(|p| { let b = p.to_le_bytes(); [b[2], b[1], b[0], b[3]] }).collect::<Vec<u8>>()).unwrap();
                    }
                }
            }
            path
        };
        run(&mut e, &mut c, 2400, "");
        let s = c.stand().expect("everyone's there");
        assert_eq!(s.rest.len(), n);
        for name in ["sent", "in"] {
            msg(if name == "sent" { r#"{"t":"post","film":[1,1,100,7,0,1],"text":"Sent to Dana"}"# } else { r#"{"t":"card","n":7,"k":"message","head":"MESSAGE FROM DANA","text":"Can you put the oven on?","btn":[["reply","Reply"],["done","Done"]],"film":[1,0,100,7,0,1]}"# });
            let path = run(&mut e, &mut c, 5400, name);
            assert!(path.len() > 60, "{n} {name}");
            for i in 0..n {
                let m = s.mid(i);
                assert!(path.iter().any(|p| (p.0 - m.0).abs() < 8.0 && (p.1 - m.1).abs() < 40.0), "{n} {name}: not to {i}");
            }
            assert!(path.iter().all(|p| p.1 > 20.0), "{n} {name}: up through the top");
            assert!(path.windows(2).all(|p| (p[0].0 - p[1].0).hypot(p[0].1 - p[1].1) < 40.0), "{n} {name}: it jumps");
            assert!(e.batted.is_none() && !c.grp.on(), "{n} {name}: it ends");
        }
        assert_eq!(c.letter.n, 7);
    }
}

/// Those that can fill the box: the messages go under one picture and come back just as they were, the row over it and the
/// field stay, everyone's eyes come down out of the shelf, and it makes way at once for whoever comes back to the box. In
/// one Companion's own box, too. `WHOLESHOTS=folder` saves some moments of each.
#[test]
fn over_all_the_messages() {
    use crate::chat::Chat;
    use crate::engine::Entry;
    use crate::grp::update::{gather, live};
    let _alone = alone();
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let names = [("desk", "Buddy", -1), ("desk2", "Sprout", 8380584), ("desk3", "Panel", 16104541), ("desk4", "Pip", 9155071), ("desk5", "Fern", 16751510), ("desk6", "Moss", 12756735)];
    let dir = std::env::var("WHOLESHOTS").ok();
    let say = |you: &str, text: &str| Entry { you: Some(you.into()), who: Some("desk".into()), text: Some(text.into()), at: "10:24".into(), took: Some(1900), ..Default::default() };
    let log = [say("How do I keep basil alive?", "Water it from below, twice a week."), say("Can it live on a windowsill?", "Yes. A bright one, away from draughts.")];
    // (how many share the box, how many take part, which, and whether it's an update)
    for (here, many, n, real) in [(1, 1, 42u8, false), (1, 3, 25, false), (3, 3, 38, false), (3, 4, 30, true), (6, 8, 34, false)] {
        let l = &names[..here];
        let list: Vec<String> = l.iter().enumerate().map(|(i, (id, name, eye))| format!(r#"{{"id":"{id}","name":"{name}","main":{},"eye":{eye},"theme":2,"ai":"claude","label":"Claude","size":280}}"#, i == 0)).collect();
        let cells: Vec<String> = l.iter().enumerate().map(|(i, m)| format!(r#"["{}",{i},0]"#, m.0)).collect();
        let groups = if here > 1 { format!(r#"{{"cells":[{}],"host":"desk","open":true,"to":"desk"}}"#, cells.join(",")) } else { String::new() };
        msg(&format!(r#"{{"t":"companions","me":"desk","list":[{}],"groups":[{groups}]}}"#, list.join(",")));
        let mut e = Engine::new(Prefs { theme: 2, follow_pointer: false, playful: false, ..Prefs::default() });
        e.chat = true;
        let mut c = Chat::new((440, 578));
        let (dpi, base, mut now) = (144, 1_798_000_000_000i64, 0u64);
        let mut out = vec![];
        let mut step = |e: &mut Engine, c: &mut Chat, out: &mut Vec<u32>, alone: bool| {
            now += 16;
            e.set_side(c.side(dpi));
            (e.around.clock, e.around.alone) = (base + now as i64, alone);
            e.tick(now, None);
            c.team = e.team.cards();
            c.ease(16);
            e.draw_mates(&c.sides(dpi), &mut c.faces);
            let (room, top) = c.whole_room(dpi);
            c.whole = e.inbox.picture_big(room, top, &c.whole_eyes(&e.team.me, dpi), now).cloned();
            c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, out);
            (now, room, top)
        };
        let (mut t0, mut room, mut top) = (0, (0, 0), 0);
        for _ in 0..90 {
            (t0, room, top) = step(&mut e, &mut c, &mut out, true);
        }
        // (something to read, and others it could have been asked: that's no reason not to)
        e.log = log.to_vec();
        c.now = e.chat_now();
        assert!(c.now.others.len() + 1 == here && c.may_be_filled());
        c.held.another = Some(0);
        assert!(!c.may_be_filled(), "a list is open");
        (c.held.another, c.now) = (None, Default::default());
        // (a long reminder comes in as an answer nobody asked for)
        let was = e.news();
        msg(r#"{"t":"reply","text":"Time to water the basil"}"#);
        step(&mut e, &mut c, &mut out, true);
        assert!(e.news() != was && e.state() == "Ready", "it's something new to read");
        for _ in 0..90 {
            step(&mut e, &mut c, &mut out, true);
        }
        let before = out.clone();
        let who: Vec<String> = l.iter().map(|m| m.0.to_string()).collect();
        let p = gather::in_box(n, "desk", &who, many).unwrap();
        let seats: Vec<String> = p.seats.iter().map(|s| format!(r#"{{"id":"{}","x":{},"y":{},"c":{},"r":{}}}"#, s.id, s.at.0, s.at.1, s.cell.0, s.cell.1)).collect();
        let to = if real { "0.10.2" } else { "" };
        let go = |now: i64| msg(&format!(r#"{{"t":"group_update","do":"go","box":true,"n":{n},"real":false,"fin":false,"seats":[{}],"size":200,"side":{},"way":0,"start":{},"at":{},"from":"0.10.1","to":"{to}","host":"desk"}}"#, seats.join(","), p.side, base + now + 50, base + now + 150));
        go(t0 as i64);
        let (w, _) = c.window(dpi);
        let (body, foot) = ((top + 60) * w, (room.1 + 40) * w);
        let frames = ((live::lasts(n, many, false) + 0.9) * 62.5) as usize;
        let (mut shots, mut covered) = (vec![], 0);
        for f in 0..frames {
            step(&mut e, &mut c, &mut out, true);
            assert!(!e.upd.on() && out[foot..] == before[foot..], "{n}: the field stays as it is ({f})");
            let same = out[body..foot].iter().zip(&before[body..foot]).filter(|p| p.0 == p.1).count();
            covered = covered.max(100 - same * 100 / (foot - body));
            if dir.is_some() && f % (frames / 7) == frames / 14 {
                shots.extend(out.iter().flat_map(|p| p.to_le_bytes()));
            }
        }
        assert!(covered > 70, "{n} with {many}: it covers {covered} in a hundred");
        assert!(!e.inbox.on() && c.whole.is_none(), "{n}: it's over");
        // (the real eyes may be blinking)
        assert!(out[body..] == before[body..], "{n}: the messages are back");
        if let Some(d) = &dir {
            std::fs::write(format!("{d}/whole-{n}-{here}-{many}-{w}x{}.bgra", shots.len() / 4 / w), shots).unwrap();
        }
        // ---- somebody comes back in the middle of it
        let t = step(&mut e, &mut c, &mut out, true).0;
        go(t as i64);
        for _ in 0..200 {
            step(&mut e, &mut c, &mut out, true);
        }
        assert!(e.inbox.big() && c.whole.is_some());
        assert_eq!(e.inbox.make_way(), !real, "an update goes on, small");
        assert!(e.inbox.on() == real && !e.inbox.big());
        step(&mut e, &mut c, &mut out, false);
        assert!(c.whole.is_none() && (!real || e.inbox.picture(600, 200, t + 4000).is_some()));
        e.inbox.stop();
        // and with the box in use it's a small one, or none at all if there's only one
        let t = step(&mut e, &mut c, &mut out, false).0;
        go(t as i64);
        step(&mut e, &mut c, &mut out, false);
        assert!(e.inbox.on() == (here > 1) && !e.inbox.big());
        e.inbox.stop();
    }
}

/// The big ones in the box they share: the stage comes up over the shelf and gives way to it again, nothing below it changes,
/// it's quick enough, and stopping it leaves the box as it was. `BOXSHOTS=folder` saves some moments of each.
#[test]
fn big_ones_in_the_box() {
    use crate::chat::Chat;
    use crate::engine::Entry;
    use crate::grp::update::{gather, live};
    let _alone = alone();
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let names = [("desk", "Buddy", -1), ("desk2", "Sprout", 8380584), ("desk3", "Panel", 16104541), ("desk4", "Pip", 9155071), ("desk5", "Fern", 16751510), ("desk6", "Moss", 12756735)];
    let dir = std::env::var("BOXSHOTS").ok();
    let say = |you: &str, who: &str, text: &str| Entry { you: Some(you.into()), who: Some(who.into()), text: Some(text.into()), at: "10:24".into(), took: Some(1900), ..Default::default() };
    let log = [say("How do I keep basil alive?", "desk3", "Water it from below, twice a week."), say("Can it live on a windowsill?", "desk", "Yes. A bright one, away from draughts.")];
    for (here, many, n) in [(2, 4, 3u8), (4, 4, 0), (6, 6, 3), (6, 6, 9), (4, 8, 23), (4, 4, 1), (3, 3, 2)] {
        let l = &names[..here];
        let list: Vec<String> = l.iter().enumerate().map(|(i, (id, name, eye))| format!(r#"{{"id":"{id}","name":"{name}","main":{},"eye":{eye},"theme":2,"ai":"claude","label":"Claude","size":280}}"#, i == 0)).collect();
        let cells: Vec<String> = l.iter().enumerate().map(|(i, m)| format!(r#"["{}",{i},0]"#, m.0)).collect();
        msg(&format!(r#"{{"t":"companions","me":"desk","list":[{}],"groups":[{{"cells":[{}],"host":"desk","open":true,"to":"desk"}}]}}"#, list.join(","), cells.join(",")));
        let mut e = Engine::new(Prefs { theme: 2, follow_pointer: false, playful: false, ..Prefs::default() });
        e.chat = true;
        let mut c = Chat::new((440, 578));
        let (dpi, base, mut now) = (144, 1_798_000_000_000i64, 0u64);
        let mut out = vec![];
        let mut step = |e: &mut Engine, c: &mut Chat, out: &mut Vec<u32>| {
            now += 16;
            e.set_side(c.side(dpi));
            e.around.clock = base + now as i64;
            e.tick(now, None);
            c.team = e.team.cards();
            c.ease(16);
            e.draw_mates(&c.sides(dpi), &mut c.faces);
            c.rests = e.stands();
            let (w, h) = c.stage_room(dpi);
            c.stage = e.inbox.picture(w, h, now);
            c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, out);
        };
        for _ in 0..90 {
            step(&mut e, &mut c, &mut out);
        }
        assert!(!e.inbox.on() && c.stage.is_none());
        let before = out.clone();
        let who: Vec<String> = l.iter().map(|m| m.0.to_string()).collect();
        let p = gather::in_box(n, "desk", &who, many).unwrap();
        let seats: Vec<String> = p.seats.iter().map(|s| format!(r#"{{"id":"{}","x":{},"y":{},"c":{},"r":{}}}"#, s.id, s.at.0, s.at.1, s.cell.0, s.cell.1)).collect();
        let go = |now: i64| msg(&format!(r#"{{"t":"group_update","do":"go","box":true,"n":{n},"real":false,"fin":false,"seats":[{}],"size":200,"side":{},"way":0,"start":{},"at":{},"from":"0.10.1","to":"0.10.2","host":"desk"}}"#, seats.join(","), p.side, base + now + 50, base + now + 150));
        go(90 * 16);
        let (w, _) = c.window(dpi);
        let room = c.stage_room(dpi);
        let foot = (room.1 + 40) * w;
        let frames = ((live::lasts(n, many, false) + 0.8) * 62.5) as usize;
        let (mut shots, mut slow, mut most) = (vec![], 0, 0.0f32);
        for f in 0..frames {
            let t = std::time::Instant::now();
            step(&mut e, &mut c, &mut out);
            slow += t.elapsed().as_micros();
            assert!(!e.upd.on(), "its window has nothing to do with it");
            most = most.max(c.stage.as_ref().map_or(0.0, |s| s.1));
            assert!(out[foot..] == before[foot..], "{n}: the messages stay as they are ({f})");
            if dir.is_some() && f % (frames / 7) == frames / 14 {
                shots.extend(out.iter().flat_map(|p| p.to_le_bytes()));
            }
        }
        let each = slow / frames as u128;
        assert!(most >= 1.0 && each < 40_000, "{n}: {each} us a picture");
        assert!(!e.inbox.on() && c.stage.is_none(), "{n}: it's over");
        if let Some(d) = &dir {
            eprintln!("{n} with {many}: {each} us a picture");
            std::fs::write(format!("{d}/box-{n}-{many}-{w}x{}.bgra", shots.len() / 4 / w), shots).unwrap();
        }
        // stopped in the middle, the shelf is there at once
        go((90 + frames) as i64 * 16);
        for _ in 0..120 {
            step(&mut e, &mut c, &mut out);
        }
        assert!(e.inbox.on() && c.stage.is_some() && e.inbox.stop());
        step(&mut e, &mut c, &mut out);
        assert!(!e.inbox.on() && c.stage.is_none());
    }
}

/// Pictures in Chat: they wait over the field, go with the question, show under it, and are let go of. `SHOTS=folder` saves pictures.
#[test]
fn pictures_in_the_box() {
    use crate::chat::{Chat, Zone};
    use crate::{chats, pics};
    let _alone = alone();
    let dir = std::env::temp_dir().join(format!("deskbudai-pics-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.chats = chats::Store::load(dir.join("chats.json"));
    e.chat = true;
    e.set_side(Chat::face_side(192));
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    let sent = || { let mut l = vec![]; while let Ok(c) = net::CMDS.try_receive() { if let net::Cmd::Raw(m) = c { l.push(m); } } l };
    let pieces = || std::iter::from_fn(pics::next_piece).collect::<Vec<_>>();
    (sent(), pieces());
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    msg(r#"{"t":"all_set","ais":[["claude","Claude"],["gemini","Gemini"]],"cmp":false,"pics":true,"keep":true}"#);
    run(&mut e, 100);
    let mut c = Chat::new((436, 640));
    let mut px = vec![];
    let mut draw = |c: &mut Chat, e: &Engine, name: &str, z: &[Zone]| {
        c.ask = (link::ALL_SET.lock().unwrap().clone(), e.armed);
        (c.tray, c.now) = (e.tray.clone(), e.chat_now());
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
        let (w, h) = c.window(192);
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/pics-{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
        z.iter().map(|z| (0..h as i32).step_by(6).any(|y| (0..w as i32).step_by(6).any(|x| c.hit(x, y) == *z))).collect::<Vec<_>>()
    };
    assert_eq!(draw(&mut c, &e, "none", &[Zone::Plus, Zone::Mic, Zone::SendPics]), [true, true, false]);
    let before = c.text_box(192);
    let plant = |w, h| pics::Pic::new(&pics::tests::file(&pics::tests::plant(w, h), image::ImageFormat::Png)).unwrap();
    e.tray.list = vec![plant(1600, 1200), plant(900, 1200)];
    run(&mut e, 50);
    // the bridge is asked who they'd go to, once
    let l = sent();
    assert_eq!(l.iter().filter(|m| m.contains("\"pic_who\"")).count(), 1, "{l:?}");
    msg(r#"{"t":"pic_who","names":"Claude","cloud":true,"local":false,"out":[]}"#);
    run(&mut e, 50);
    assert_eq!(draw(&mut c, &e, "waiting", &[Zone::Plus, Zone::Mic, Zone::SendPics, Zone::PicOff(0), Zone::PicOff(1), Zone::PicOff(2)]), [true, false, true, true, true, false]);
    assert_eq!(c.text_box(192), before, "the field stays where it is");
    // no more than four
    e.tray.list = (0..4).map(|_| plant(400, 300)).collect();
    pics::add(vec![pics::From::Bytes(pics::tests::file(&pics::tests::plant(300, 200), image::ImageFormat::Png))]);
    for _ in 0..200 {
        run(&mut e, 16);
        if !pics::making() { break; }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    run(&mut e, 32);
    assert_eq!(e.tray.list.len(), 4);
    draw(&mut c, &e, "four", &[]);
    // a local model that can't see them
    msg(r#"{"t":"pic_who","names":"","cloud":false,"local":false,"out":[],"blind":"deepseek-r1:14b","eyes":"qwen3.5:9b","ask":"Buddy (Claude)"}"#);
    e.tray.list.truncate(1);
    run(&mut e, 32);
    assert!(e.unseen());
    assert_eq!(draw(&mut c, &e, "blind", &[Zone::Eyes(true), Zone::Eyes(false), Zone::SendPics]), [true, true, false]);
    e.look_by(false);
    assert!(!e.unseen());
    sent();
    e.ask(0, "What plant is this, and is it healthy?");
    let l = sent();
    let q = l.iter().find(|m| m.starts_with("{\"t\":\"ask\"")).unwrap();
    let v: serde_json::Value = serde_json::from_str(q).unwrap();
    assert_eq!((v["pics"].as_array().unwrap().len(), &v["eyes"]), (1, &serde_json::json!("qwen3.5:9b")));
    let p = pieces();
    assert!(!p.is_empty() && p.iter().all(|m| m.len() < 60_000 && m.contains(&format!("\"n\":{}", v["pics"][0]))));
    assert!(!e.tray.some() && e.log.last().unwrap().pics.len() == 1);
    // may it go? With what's going
    msg(r#"{"t":"busy","on":true}"#);
    msg(r#"{"t":"permit","on":true,"id":7,"secs":60,"run":true,"local":true,"pic":1,"ai":"Pictures in Chat","who":"","tool":"Send This Picture to Claude","text":"It leaves your PC and goes to Anthropic, with your question."}"#);
    run(&mut e, 50);
    assert!(e.chat_now().allow.is_some_and(|a| a.pics.is_some_and(|l| l.len() == 1)));
    assert_eq!(draw(&mut c, &e, "may-it", &[Zone::Allow(true), Zone::Allow(false)]), [true, true]);
    msg(r#"{"t":"permit","on":false,"id":7}"#);
    // another kind of question isn't about them
    msg(r#"{"t":"permit","on":true,"id":8,"secs":60,"run":true,"local":true,"ai":"Claude","who":"","tool":"Close 1 App","text":"Word"}"#);
    run(&mut e, 50);
    assert!(e.chat_now().allow.is_some_and(|a| a.pics.is_none()));
    msg(r#"{"t":"permit","on":false,"id":8}"#);
    msg(r#"{"t":"pic_out","name":"Pip"}"#);
    msg(r#"{"t":"reply","text":"That is a tomato plant. The lower leaves are yellowing, which is most often too much water."}"#);
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 100);
    assert_eq!(e.log[0].out, ["Pip"]);
    draw(&mut c, &e, "answered", &[]);
    // nothing typed is a question too, and with several there's a row of them
    e.tray.list = vec![plant(1600, 1200), plant(900, 1200), plant(800, 600)];
    e.ask(0, "");
    assert!(sent().iter().any(|m| m.contains("in these pictures?")));
    msg(r#"{"t":"reply","text":"Three pictures of the same plant."}"#);
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 100);
    draw(&mut c, &e, "several", &[]);
    // asked again, they go again
    pieces();
    e.ask_again(1);
    assert!(sent().iter().any(|m| m.contains("\"pics\":[")) && !pieces().is_empty());
    msg(r#"{"t":"reply","text":"Still three."}"#);
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 100);
    // kept, as the switch says; and Clear lets go of them everywhere
    let kept = || std::fs::read_dir(dir.join("deskbot_chat_pics")).map_or(0, |d| d.count());
    assert!(kept() >= 4, "{}", kept());
    e.clear_chat();
    assert_eq!(kept(), 0);
    assert!(sent().iter().any(|m| m.contains("pics_gone")));
    // off: none can be added
    e.tray.list = vec![plant(400, 300)];
    msg(r#"{"t":"all_set","ais":[["claude","Claude"],["gemini","Gemini"]],"cmp":false,"pics":false,"keep":false}"#);
    run(&mut e, 50);
    assert_eq!(draw(&mut c, &e, "off", &[Zone::Plus, Zone::PicOff(0), Zone::Mic]), [false, false, true]);
    *link::ALL_SET.lock().unwrap() = Default::default();
    let _ = std::fs::remove_dir_all(dir);
}

/// Task Groups: the box has the group's own chat while it's on, carried on from the last one; its name opens the list; and
/// what's chosen there, or in the right-click menu, goes to the bridge.
#[test]
fn a_task_group_in_the_box() {
    use crate::chat::{Chat, Zone};
    let _alone = alone();
    let mut now = 0;
    let mut run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { now += 16; e.tick(now, None); };
    let since = crate::chats::now();
    let list = r#"[{"id":"desk","name":"Buddy","main":true,"eye":-1,"theme":2,"ai":"claude","label":"Claude","size":280,"edge":true,"part":"Writes the code"},{"id":"desk2","name":"Sprout","main":false,"eye":8380584,"theme":2,"ai":"chatgpt","label":"ChatGPT","size":280,"edge":true,"part":"Looks for mistakes"},{"id":"desk3","name":"Panel","main":false,"eye":16104541,"theme":2,"ai":"gemini","label":"Gemini","size":280,"edge":true,"part":""}]"#;
    let tasks = |on: &str| format!(r#"[{}]"#, [("t1", "Coding", "Buddy, Sprout and Panel"), ("t2", "Writing the Newsletter for the Club", "Pip and Sprout"), ("t3", "Cooking", "Kitchen and Nook")].map(|(i, n, w)| format!(r#"{{"id":"{i}","name":"{n}","who":"{w}","on":{},"since":0}}"#, i == on)).join(","));
    let who = |me: &str, joined: bool, task: Option<(&str, &str, &str)>| {
        let g = if joined { r#"{"cells":[["desk",0,0],["desk2",1,0],["desk3",2,0]],"host":"desk","open":true,"to":"desk","bar":false,"order":["desk","desk2","desk3"]}"# } else { "" };
        let t = task.map_or("null".into(), |(i, n, c)| format!(r#"{{"id":"{i}","name":"{n}","chat":"{c}","since":{since},"lead":"Buddy","many":3}}"#));
        format!(r#"{{"t":"companions","me":"{me}","list":{list},"groups":[{g}],"tasks":{},"task":{t}}}"#, tasks(task.map_or("", |t| t.0)))
    };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    let dir = std::env::temp_dir().join(format!("deskbud-task-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let yesterday = since - 86_400;
    std::fs::write(dir.join("deskbot_chats_task_t1.json"), format!(r#"[{{"id":7,"title":"Flicker","turns":[{{"you":"Why does the clock flicker?","who":"Buddy","text":"It draws the whole page every second.","at":{yesterday}}},{{"who":"Sprout","text":"Clear the old digit first.","at":{yesterday}}}]}}]"#)).unwrap();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.group_chats = dir.join("deskbot_chats_group.json");
    msg(&who("desk", false, None));
    run(&mut e, 100);
    msg(r#"{"t":"reply","text":"\u201cRemind me about the dentist\u201d\n\nDone, at 10:00."}"#);
    run(&mut e, 100);
    cmds();
    // on: its last chat is there, and the AI is given it; its name shows for a few seconds
    msg(&who("desk", true, Some(("t1", "Coding", "t1"))));
    e.chat = true;
    run(&mut e, 100);
    assert_eq!(e.named.as_ref().map(|n| n.0.as_str()), Some("Coding"));
    assert_eq!(e.log.iter().map(|x| x.aside.as_deref().or(x.text.as_deref()).unwrap()).collect::<Vec<_>>(), ["It draws the whole page every second.", "Clear the old digit first.", "Coding \u{b7} carried on from yesterday"]);
    assert!(cmds().iter().any(|c| c.contains("chat_load") && c.contains("clock flicker")));
    msg(r#"{"t":"busy","on":true}"#);
    for m in [r#"{"t":"answering","id":"desk","follow":false}"#, r#"{"t":"heard","text":"Everyone, does it still?"}"#, r#"{"t":"reply","text":"\u201cEveryone, does it still?\u201d\n\nNot any more."}"#, r#"{"t":"busy","on":false}"#] {
        msg(m);
        run(&mut e, 50);
    }
    assert!(e.log.len() == 4 && e.log[2].aside.is_some() && e.log[2].text.as_deref() == Some("") && e.log[3].text.as_deref() == Some("Not any more."));
    // told the same again, nothing is loaded afresh
    msg(&who("desk", true, Some(("t1", "Coding", "t1"))).replace("Looks for", "Finds"));
    run(&mut e, 100);
    assert!(e.log.len() == 4 && cmds().iter().all(|c| !c.contains("chat_load")));
    msg(&who("desk", true, Some(("t1", "Coding", "t1"))));
    run(&mut e, 100);
    // the box, wide and narrow, with other buttons in the corner or not
    let save = |n: &str, w: usize, h: usize, px: &[u32]| if let Ok(dir) = std::env::var("SHOTS") {
        std::fs::write(format!("{dir}/task-{n}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    };
    for (n, wide, to) in [("wide", 400, false), ("narrow", 340, false), ("both", 400, true)] {
        let mut c = Chat::new((wide, 580));
        (c.team, c.mine, c.name) = (e.team.cards(), 0, "Buddy".into());
        e.set_side(c.side(192));
        run(&mut e, 600);
        e.draw_mates(&c.sides(192), &mut c.faces);
        c.linked(&e);
        c.mail.on = to;
        if to {
            c.to = vec!["Kitchen".into()];
        }
        let mut px = vec![];
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
        let (w, h) = c.window(192);
        save(n, w, h, &px);
        let at = |c: &Chat, z: Zone| (0..h as i32).step_by(4).flat_map(|y| (0..w as i32).step_by(4).map(move |x| (x, y))).find(|(x, y)| c.hit(*x, *y) == z);
        let name = at(&c, Zone::Tasks).expect("its name");
        assert!((0..3).all(|n| at(&c, Zone::Member(n)).is_some()) && at(&c, Zone::EndTask).is_none() && (!to || at(&c, Zone::SendTo).is_some() && at(&c, Zone::Intercom).is_some()));
        // open: in front of the eyes, and nothing under it can be pressed
        c.tasks.2 = true;
        c.draw(&e.log, &e.screen.pm, e.state(), "Claude", 0, 192, &mut px);
        save(&format!("{n}-open"), w, h, &px);
        assert!([Zone::Tasks, Zone::Task(1), Zone::Task(2), Zone::EndTask, Zone::EditTasks].iter().all(|z| at(&c, *z).is_some()) && at(&c, Zone::Task(0)).is_none());
        let (x, y) = at(&c, Zone::Task(1)).unwrap();
        assert!(y > name.1);
        assert!((0..40).all(|d| px[(y as usize + 4 + d) * w + x as usize + 6] >> 24 == 255 && px[(y as usize + 4 + d) * w + x as usize + 6] & 0xFFFFFF == 0x1C1D26), "the list is in front");
    }
    cmds();
    e.task(2);
    e.task(9);
    e.task_do("end");
    e.task_do("edit");
    assert_eq!(cmds(), [r#"{"do":"start","id":"t3","t":"tgroup"}"#, r#"{"do":"end","id":"t1","t":"tgroup"}"#, r#"{"do":"edit","id":"t1","t":"tgroup"}"#]);
    // straight on to another, which has no chat yet; then none: its own chat is back
    msg(&who("desk", true, Some(("t2", "Writing", "t2"))));
    run(&mut e, 100);
    assert!(e.log.is_empty());
    msg(&who("desk", false, None));
    run(&mut e, 100);
    assert_eq!(e.log.iter().map(|x| x.text.as_deref().unwrap()).collect::<Vec<_>>(), ["Done, at 10:00."]);
    // one by itself that's in it has a chat of its own there; a guest has none; and a name that isn't one is left alone
    msg(&who("desk", false, Some(("t1", "Coding", "t1_desk"))));
    run(&mut e, 100);
    assert!(e.log.is_empty() && e.team.at_task().is_some());
    msg(&who("desk2", true, Some(("t1", "Coding", "t1"))));
    run(&mut e, 100);
    assert!(e.team.at_task().is_none() && e.log.len() == 1);
    msg(&who("desk", false, Some(("t1", "Coding", "../../x"))));
    run(&mut e, 100);
    assert!(e.team.task.is_none() && e.log.len() == 1);
    // a document is asked about, and the group starts before its answer is there: that's kept nowhere
    msg(&who("desk", false, None));
    run(&mut e, 100);
    msg(r#"{"t":"busy","on":true}"#);
    msg(r#"{"t":"heard","text":"Summarise my holiday plan"}"#);
    run(&mut e, 50);
    e.log.last_mut().unwrap().apart = true;
    msg(&who("desk", true, Some(("t1", "Coding", "t1"))));
    run(&mut e, 50);
    msg(r#"{"t":"reply","text":"\u201cSummarise my holiday plan\u201d\n\nTwo weeks in Wales."}"#);
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 100);
    assert!(e.log.last().unwrap().apart && !std::fs::read_to_string(dir.join("deskbot_chats_task_t1.json")).unwrap().contains("Wales"));
    // everyone's asked in the group's chat, which ends after the first answer: the other one doesn't take its place
    let kept = || std::fs::read_to_string(dir.join("deskbot_chats_task_t1.json")).unwrap();
    msg(r#"{"t":"busy","on":true}"#);
    for m in [r#"{"t":"answering","id":"desk","follow":false}"#, r#"{"t":"heard","text":"Everyone, which font?"}"#, r#"{"t":"reply","text":"\u201cEveryone, which font?\u201d\n\nInter it is."}"#] {
        msg(m);
        run(&mut e, 50);
    }
    msg(&who("desk", false, None));
    run(&mut e, 50);
    for m in [r#"{"t":"answering","id":"desk2","follow":true}"#, r#"{"t":"heard","text":"Everyone, which font?"}"#, r#"{"t":"reply","text":"\u201cEveryone, which font?\u201d\n\nPoppins, I say."}"#, r#"{"t":"busy","on":false}"#] {
        msg(m);
        run(&mut e, 50);
    }
    assert!(kept().contains("Inter it is.") && kept().contains("Poppins, I say.") && kept().matches("which font?").count() == 1, "{}", kept());
    assert!(!e.chats.all.iter().any(|c| c.turns.iter().any(|t| t.text.contains("Poppins"))));
    e.log.retain(|x| !x.apart);
    // asked in its own chat, a group is started before the answer is there: it's shown there, and kept with its own
    msg(&who("desk", false, None));
    run(&mut e, 100);
    msg(r#"{"t":"busy","on":true}"#);
    msg(r#"{"t":"heard","text":"How tall is Snowdon?"}"#);
    run(&mut e, 50);
    msg(&who("desk", true, Some(("t1", "Coding", "t1"))));
    run(&mut e, 50);
    for a in ["It is", "It is 1085 metres."] {
        msg(&format!(r#"{{"t":"reply","text":"\u201cHow tall is Snowdon?\u201d\n\n{a}"}}"#));
        run(&mut e, 50);
    }
    assert_eq!(e.log.last().and_then(|x| x.text.as_deref()), Some("It is 1085 metres."));
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 100);
    msg(&who("desk", false, None));
    run(&mut e, 100);
    assert_eq!(e.log.iter().map(|x| x.text.as_deref().unwrap()).collect::<Vec<_>>(), ["Done, at 10:00.", "It is 1085 metres."]);
    assert_eq!(e.chats.all[0].turns.iter().filter(|t| t.text.starts_with("It is")).count(), 1);
    // and the other way about: asked in the group's, which ends
    msg(&who("desk", true, Some(("t1", "Coding", "t1"))));
    run(&mut e, 50);
    msg(r#"{"t":"busy","on":true}"#);
    msg(r#"{"t":"heard","text":"Which pin is the clock?"}"#);
    run(&mut e, 50);
    msg(&who("desk", false, None));
    run(&mut e, 50);
    msg(r#"{"t":"reply","text":"\u201cWhich pin is the clock?\u201d\n\nPin nine."}"#);
    msg(r#"{"t":"busy","on":false}"#);
    run(&mut e, 100);
    assert!(e.log.last().unwrap().text.as_deref() == Some("Pin nine.") && !e.chats.all.iter().any(|c| c.turns.iter().any(|t| t.text == "Pin nine.")));
    let kept = std::fs::read_to_string(dir.join("deskbot_chats_task_t1.json")).unwrap();
    assert!(kept.contains("Pin nine.") && !kept.contains("Snowdon"));
    assert!(kept.contains("Not any more.") && !kept.contains("dentist") && !dir.join("deskbot_chats_group.json").exists());
    let _ = std::fs::remove_dir_all(dir);
}

/// Gather Round for a task group: its name, at the right of the line over the shelf when other buttons have the corner, goes
/// with that edge of the box all the way. `SHOTS=folder` saves some moments.
#[test]
fn a_task_groups_name_keeps_to_its_edge() {
    use crate::chat::Chat;
    use crate::pour::LEN;
    use crate::skin::{SHADOW, Shape};
    let _alone = alone();
    let ids = ["desk", "desk2", "desk3"];
    let list = [("Buddy", -1), ("Sprout", 8380584), ("Panel", 16104541)].iter().enumerate().map(|(n, (name, eye))| format!(r#"{{"id":"{}","name":"{name}","main":{},"eye":{eye},"theme":2,"ai":"claude","label":"Claude","size":280,"part":"Writes the code"}}"#, ids[n], n == 0)).collect::<Vec<_>>().join(",");
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    msg(&format!(r#"{{"t":"companions","me":"desk","list":[{list}],"groups":[{{"cells":[["desk",0,0],["desk2",1,0],["desk3",2,0]],"host":"desk","open":false,"to":"desk"}}],"tasks":[{{"id":"t1","name":"Coding","who":"Buddy","on":true}}],"task":{{"id":"t1","name":"Coding","chat":"t1","since":0}}}}"#));
    let dir = std::env::temp_dir().join(format!("deskbud-edge-{}", std::process::id()));
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.group_chats = dir.join("deskbot_chats_group.json");
    for (dpi, corner) in [(96, false), (96, true), (192, true)] {
        let k = dpi as f32 / 96.0;
        let s = Skin::shaped(280, dpi, false, true, Shape::default());
        let (screen, small) = (s.side, s.w - 2 * s.margin);
        e.set_side(screen);
        for n in 1..60 {
            e.tick(n * 16, None);
        }
        let mut c = Chat::new((400, 580));
        (c.team, c.mine) = (e.team.cards(), 0);
        c.linked(&e);
        c.mail.on = corner;
        let blank = tiny_skia::Pixmap::new(c.side(dpi) as u32, c.side(dpi) as u32).unwrap();
        let mut words = vec![];
        c.draw(&e.log, &blank, "Ready", "Claude", 0, dpi, &mut words);
        let p = e.pour(&c, k, (((3 * small) as f32 - 400.0 * k) as i32 / 2, 0), small, screen, None).unwrap();
        let ((_, _, w, h), ww) = (p.canvas(), c.window(dpi).0);
        // (the line round the name: nothing else at the top of the box is that colour)
        let right = |px: &[u32], w: usize, rows: std::ops::Range<usize>| rows.flat_map(|y| (0..w).map(move |x| (x, y))).filter(|(x, y)| { let c = px[y * w + x]; ((c >> 16) & 255).abs_diff(139) < 14 && ((c >> 8) & 255).abs_diff(115) < 14 && (c & 255).abs_diff(255) < 14 }).map(|p| p.0).max();
        let top = (SHADOW * k) as usize;
        let rows = top + (12.0 * k) as usize..top + (63.0 * k) as usize;
        let its = ww as f32 - right(&words, ww, rows).unwrap() as f32 - SHADOW * k;
        // (and nothing of it is down among the eyes, which take what's there along)
        let shelf = top + (64.0 * k) as usize;
        assert!((shelf..shelf + (6.0 * k) as usize).all(|y| (ww / 2..ww * 7 / 8).all(|x| words[y * ww + x] & 0xFF_FFFF == 0)), "{dpi} {corner}: the name hangs over the shelf");
        let mut px = vec![];
        for part in [0.6, 0.65, 0.7, 0.8, 1.0] {
            p.draw(LEN * part, true, &words, ww, (w, h), &mut px);
            if let Ok(dir) = std::env::var("SHOTS") {
                std::fs::write(format!("{dir}/gather-task-{dpi}-{corner}-{part}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
            }
            // the box's right edge now, half way down
            let y = h / 2;
            let edge = (0..w).rev().find(|x| px[y * w + x] >> 24 == 255).unwrap() as f32 + 1.0;
            // (while it's faint, by what's brighter than black at the end of the name's line)
            let y = top + ((if corner { 53.0 } else { 26.5 }) * k) as usize + (5.0 * k) as usize;
            let end = (0..(edge - 8.0 * k) as usize).rev().find(|x| px[y * w + x] & 0xFF > 12).unwrap() as f32;
            assert!((edge - end - its).abs() < 5.0 * k, "{dpi} {corner} {part}: {} from the edge, not {its}", edge - end);
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The bot's Task Groups page: pick one, coming in, on, and more than fit; and which group an answer is for.
#[test]
fn task_groups_on_the_bot() {
    use crate::gfx::Strip;
    use crate::model::{Link, PageKind, Shared};
    use crate::ui::{Act, Ui};
    let _alone = alone();
    let mut u = Ui::new();
    let mut now = 10_000u64;
    let mut s = Shared { link: Link::Online, layout: vec!["groups".into(), "settings".into()], layout_n: 1, show: "groups".into(), show_n: 1, net_set_up: true, ..Shared::new() };
    let mut turn = |u: &mut Ui, s: &Shared, ms: u64, t: Option<(u16, u16)>| (0..ms / 16).filter_map(|_| {
        now += 16;
        u.update(now, t, s)
    }).last();
    let save = |n: &str, u: &mut Ui, s: &Shared| if let Ok(dir) = std::env::var("SHOTS") {
        let mut p = tiny_skia::Pixmap::new(480, 480).unwrap();
        p.fill(tiny_skia::Color::BLACK);
        u.draw_whole(&mut Strip::on(p.as_mut(), 1.0), s, 60_000);
        std::fs::write(format!("{dir}/bot-{n}-480x480.bgra"), p.data().chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], c[3]]).collect::<Vec<u8>>()).unwrap();
    };
    let tell = |s: &mut Shared, m: &str| {
        msg(m);
        s.tgroups = net::with(|x| x.tgroups.clone());
        s.ver += 1;
    };
    let one = |i: usize, n: &str, of: &str, on: bool| format!(r#"{{"id":"t{i}","name":"{n}","of":"{of}","on":{on}}}"#);
    let six: Vec<String> = [("Coding", "3 and this bot"), ("Writing the Newsletter", "2"), ("Cooking", "2"), ("Drawing", "this bot"), ("Homework", "5"), ("Garden", "2")].iter().enumerate().map(|(i, g)| one(i, g.0, g.1, false)).collect();
    let list = |l: &[String], on: &str, coming: &str| format!(r#"{{"t":"tgroups","l":[{}],"on":{on},"coming":"{coming}","private":true}}"#, l.join(","));
    tell(&mut s, &list(&six[..3], "null", ""));
    turn(&mut u, &s, 200, None);
    assert_eq!(u.kind(), Some(PageKind::Groups));
    save("1 pick", &mut u, &s);
    let mut tap = |u: &mut Ui, s: &Shared, x: u16, y: u16| {
        turn(u, s, 64, Some((x, y)));
        turn(u, s, 200, None)
    };
    assert_eq!(tap(&mut u, &s, 200, 228), Some(Act::Group("t1".into(), true)));
    assert_eq!(tap(&mut u, &s, 200, 420), None, "nothing there");
    tell(&mut s, &list(&six[..3], "null", "Writing the Newsletter"));
    assert_eq!(tap(&mut u, &s, 200, 150), None, "nothing else is started meanwhile");
    save("2 coming in", &mut u, &s);
    let who = |n: usize| [("Buddy", -1, 2), ("Sprout", 8380584, 2), ("Panel", 16104541, 2), ("Kitchen", -1, 1), ("Nook", 9090303, 0), ("Pip", 16027576, 2)][..n].iter().map(|w| format!(r#"{{"name":"{}","eye":{},"theme":{}}}"#, w.0, w.1, w.2)).collect::<Vec<_>>().join(",");
    let on = |n: usize, more: &str| format!(r#"{{"id":"t0","name":"Coding","who":[{}],"line":"Buddy leads {} on since 14:05{more}","in":true}}"#, who(n), '\u{b7}');
    let mut l = six.clone();
    l[0] = one(0, "Coding", "3 and this bot", true);
    for (n, more) in [(1, ""), (3, ""), (4, ""), (6, " \u{b7} and 2 more")] {
        tell(&mut s, &list(&l, &on(n, more), ""));
        tap(&mut u, &s, 10, 10);
        save(&format!("3 on, {n}"), &mut u, &s);
    }
    assert_eq!(tap(&mut u, &s, 240, 362), Some(Act::Group("t0".into(), false)));
    // swiped up: the list, then the rest of it, and no further; and down again
    let mut swipe = |u: &mut Ui, s: &Shared, from: u16, to: u16| (0..24).filter_map(|i| {
        now += 100;
        let _ = i;
        u.update(now, match i { 0..3 => Some((240, from)), 3..6 => Some((240, to)), _ => None }, s)
    }).last();
    assert_eq!(swipe(&mut u, &s, 400, 200), None);
    save("4 list", &mut u, &s);
    swipe(&mut u, &s, 400, 200);
    swipe(&mut u, &s, 400, 200);
    save("5 rest", &mut u, &s);
    let mut press = |u: &mut Ui, s: &Shared, y: u16| (0..20).filter_map(|i| {
        now += 30;
        u.update(now, (i < 3).then_some((200, y)), s)
    }).last();
    assert_eq!(press(&mut u, &s, 150), Some(Act::Group("t4".into(), true)));
    assert_eq!(press(&mut u, &s, 362), None, "too soon");
    assert_eq!(press(&mut u, &s, 362), Some(Act::Group("t0".into(), false)), "back at the one that's on");
    // an answer says whose it is and for which group
    s.msg = Some((crate::model::MsgKind::Reply, "Draw only the digits that change.".into()));
    s.msg_n += 1;
    for i in 0..9 {
        u.update(50_000 + i * 16, None, &s);
    }
    save("6 answer", &mut u, &s);
    // it may not show them
    s.msg = None;
    tell(&mut s, r#"{"t":"tgroups","l":[],"no":true}"#);
    assert!(s.tasks().no && s.tasks().on.is_none());
    let mut u = Ui::new();
    for i in 0..20 {
        u.update(100_000 + i * 16, None, &s);
    }
    save("7 not here", &mut u, &s);
    // rubbish is taken as nothing, and long names are cut
    tell(&mut s, &format!(r#"{{"t":"tgroups","l":[{{"id":7,"name":"{}"}}],"on":{{"name":"x"}},"coming":3}}"#, "x".repeat(300)));
    assert!(s.tasks().on.is_none() && s.tasks().coming.is_empty() && s.tasks().list[0].1.len() == 24);
    tell(&mut s, r#"{"t":"tgroups","l":[]}"#);
}

// ------------------------------------------------------------------------------ films in the chat box ---

/// A chat box with a film in it, and everything round it but Windows.
struct Cinema {
    e: Engine,
    c: crate::chat::Chat,
    f: crate::film::live::Films,
    p: crate::acts::Picker,
    r: crate::film::live::Room,
    px: Vec<u32>,
    dpi: u32,
    said: Vec<serde_json::Value>,
}
impl Cinema {
    fn new(size: (u16, u16), dpi: u32) -> Cinema {
        while net::CMDS.try_receive().is_ok() {}
        link::NEWS.lock().unwrap().clear();
        let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
        e.prefs.anim.chance = 100;
        msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude"}"#);
        e.chat = true;
        e.set_side(crate::chat::Chat::face_side(dpi));
        let r = crate::film::live::Room { now: 0, dt: 0.016, may: true, free: true, typing: false };
        let mut it = Cinema { e, c: crate::chat::Chat::new(size), f: Default::default(), p: crate::acts::Picker::new(11), r, px: vec![], dpi, said: vec![] };
        it.run(2.5);
        it.e.log = vec![talk("How long does it take to walk up?", Some("About five to seven hours there and back.")), talk("Is there parking at the start?", Some("Yes, at Llanberis."))];
        it.run(0.1);
        it
    }
    /// So many seconds pass.
    fn run(&mut self, secs: f64) {
        for _ in 0..(secs / 0.016).ceil() as usize {
            self.r.now += 16;
            self.f.step(&mut self.c, &mut self.e, &mut self.p, self.r);
            self.e.hold = self.c.film.is_some();
            self.e.tick(self.r.now, None);
        }
        self.draw();
        while let Ok(c) = net::CMDS.try_receive() {
            if let net::Cmd::Raw(m) = c {
                self.said.push(serde_json::from_str(&m).unwrap());
            }
        }
    }
    fn draw(&mut self) {
        self.c.now = self.e.chat_now();
        self.c.linked(&self.e);
        self.c.draw(&self.e.log, &self.e.screen.pm, self.e.state(), "Claude", 0, self.dpi, &mut self.px);
    }
    fn on(&self) -> Option<&'static str> {
        self.c.film.as_ref().filter(|f| !f.run.skipped()).map(|f| f.run.scene().id)
    }
    fn part(&self) -> Option<&'static str> {
        self.c.film.as_ref().filter(|f| !f.run.skipped()).map(|f| f.run.scene().when.part())
    }
    /// What has been told to the app since the last time: only these.
    fn told(&mut self, t: &str) -> Vec<serde_json::Value> {
        std::mem::take(&mut self.said).into_iter().filter(|m| m["t"] == t).collect()
    }
    /// Until it's in the place where it waits.
    fn waits(&mut self) {
        for _ in 0..400 {
            if self.c.film.as_ref().is_some_and(|f| f.run.waits()) {
                return self.draw();
            }
            self.run(0.05);
        }
        panic!("{:?} doesn't wait", self.on());
    }
    /// Click in the middle of button `i`.
    fn tap(&mut self, i: usize) {
        let (q, _) = *self.c.film.as_ref().unwrap().taps.iter().find(|t| t.1 == i).expect("the button");
        let at = ((q[0] + q[2] / 2.0) as i32, (q[1] + q[3] / 2.0) as i32);
        assert_eq!(self.c.hit(at.0, at.1), crate::chat::Zone::FilmTap(i));
        self.f.press(i, &mut self.c, &mut self.e);
    }
    /// How much of the picture isn't as it is with no film at all.
    fn other(&mut self) -> f64 {
        let film = self.c.film.take();
        let was = std::mem::take(&mut self.px);
        self.draw();
        let n = self.px.iter().zip(&was).filter(|(a, b)| (0..3).any(|c| ((**a >> (8 * c) & 255) as i32 - (**b >> (8 * c) & 255) as i32).abs() > 24)).count();
        self.c.film = film;
        n as f64 / was.len().max(1) as f64
    }
}
fn talk(q: &str, a: Option<&str>) -> crate::engine::Entry {
    crate::engine::Entry { you: Some(q.into()), text: a.map(String::from), at: "14:05".into(), ..Default::default() }
}
/// Only films that are really there (the extras are on their way).
fn only(e: &mut Engine, part: &str, id: &'static str) {
    e.prefs.anim.dislikes = crate::acts::pool(part, false).into_iter().filter(|i| *i != id).collect();
}

#[test]
fn chat_films_play_through() {
    let _alone = alone();
    let mut t = Cinema::new((400, 580), 144);
    // ---- after a reply: from the box as it is, through a film, and back to the box as it is
    assert!(t.f.replied(&mut t.c, &mut t.e, "T5"));
    t.draw();
    assert!(t.other() < 0.002, "it starts from the picture that's there: {}", t.other());
    t.run(4.0);
    assert!(t.other() > 0.05 && t.on() == Some("T5"));
    let cards = t.c.film.as_ref().unwrap().cut.cards.clone();
    assert!(cards.iter().all(|c| c.as_ref().is_some_and(|c| c.pm.width() > 60 && c.pm.height() > 40 && c.pm.pixels().iter().any(|p| p.alpha() == 0))));
    assert!(cards.windows(2).all(|c| c[0].as_ref().unwrap().y + 40.0 < c[1].as_ref().unwrap().y));
    let s = t.told("film_sound");
    assert!(s.len() == 1 && s[0]["id"] == "T5" && s[0]["part"] == 0 && s[0]["others"].is_null() && s[0]["pressed"].is_null(), "{s:?}");
    while !t.c.film.as_ref().unwrap().run.skipped() {
        t.run(0.016);
    }
    assert!(t.other() < 0.02, "the eyes are where they rest at the end: {}", t.other());
    t.run(0.5);
    assert!(t.c.film.is_none() && !t.e.film_on);
    // ---- clearing: the old words are in it, and they're gone afterwards
    let cut = t.c.cut(false, true, false);
    t.e.clear_chat();
    assert!(t.f.wiped(&mut t.c, &mut t.e, "T1", cut));
    t.run(0.3);
    assert!(t.c.film.as_ref().unwrap().cut.cards.iter().all(Option::is_some) && t.c.msgs.is_empty());
    // a click anywhere skips it, and isn't for what was there
    let r = t.c.room();
    let mid = ((r.at.0 + r.size.0 / 2.0) as i32, (r.at.1 + (r.body.0 + r.body.1) / 2.0) as i32);
    assert_eq!(t.c.hit(mid.0, mid.1), crate::chat::Zone::Film);
    t.f.skip(&mut t.c, t.r.now);
    t.run(0.3);
    assert!(t.c.film.is_none() && t.c.news.is_none());
    // ---- something else to do is more important
    t.e.undo_clear();
    t.run(0.1);
    assert!(t.f.replied(&mut t.c, &mut t.e, "T7"));
    t.run(1.0);
    t.e.ask(t.r.now, "And the train?");
    t.run(0.4);
    assert!(t.c.film.is_none());
}

#[test]
fn chat_films_wait_for_an_answer() {
    let _alone = alone();
    let mut t = Cinema::new((400, 580), 96);
    only(&mut t.e, "think", "T3");
    t.e.ask(t.r.now, "What time does the train go?");
    t.run(2.8);
    assert!(t.c.film.is_none(), "most answers are there before");
    t.run(0.6);
    assert_eq!(t.on(), Some("T3"));
    let has = |t: &Cinema| t.c.film.as_ref().unwrap().cut.cards.iter().map(Option::is_some).collect::<Vec<_>>();
    assert_eq!(has(&t), [true, true, true, false], "the question, and room for the answer");
    t.run(20.0);
    assert!(t.c.film.as_ref().unwrap().run.waits() && t.told("film_sound").len() == 1);
    msg(r#"{"t":"reply","text":"At ten past nine, from platform two."}"#);
    t.run(0.5);
    assert_eq!(has(&t), [true; 4]);
    assert!(t.f.answers(&t.c));
    t.run(10.0);
    let s = t.told("film_sound");
    assert!(t.c.film.is_none() && s.len() == 1 && s[0]["part"] == 1, "{s:?}");
    // ---- skipped: the usual look, and not again for the same question
    t.e.ask(t.r.now, "And back?");
    t.run(3.4);
    assert_eq!(t.on(), Some("T3"));
    t.f.skip(&mut t.c, t.r.now);
    t.run(6.0);
    assert!(t.c.film.is_none() && t.e.state() == "Thinking");
    msg(r#"{"t":"reply","text":"Every hour."}"#);
    t.run(0.5);
    // ---- an answer that never comes
    t.e.ask(t.r.now, "And on Sundays?");
    t.run(4.0);
    assert!(t.on().is_some());
    msg(r#"{"t":"error","text":"No internet"}"#);
    t.run(0.6);
    assert!(t.c.film.is_none());
}

#[test]
fn chat_films_for_announcements() {
    let _alone = alone();
    let mut t = Cinema::new((400, 580), 96);
    let news = |id: u32, kind: &str, alert: bool, btn: &str| msg(&format!(r#"{{"t":"news","id":{id},"kind":"{kind}","head":"HEAD {id}","text":"Something of note\nand more of it","btn":{btn},"alert":{alert}}}"#));
    // ---- one after another, the urgent one first, with the real words; a press is told once
    news(1, "timer", false, r#"["Done","Later"]"#);
    news(2, "reminder", false, r#"["Done"]"#);
    news(3, "door", true, r#"["Open"]"#);
    news(4, "nonsense", false, "[]");
    news(5, "allow", false, r#"["Allow","Deny"]"#);
    only(&mut t.e, "door", "A14");
    t.run(0.1);
    assert_eq!((t.part(), &*t.c.film.as_ref().unwrap().run.cx.said.head), (Some("door"), "HEAD 3"));
    t.waits();
    t.tap(0);
    t.f.press(0, &mut t.c, &mut t.e);
    t.run(0.05);
    let s = t.told("news_tap");
    assert!(s.len() == 1 && s[0] == serde_json::json!({"t": "news_tap", "id": 3, "b": 0}), "{s:?}");
    while t.part() == Some("door") {
        t.run(0.1);
    }
    only(&mut t.e, "timer", "A4");
    t.run(0.4);
    assert_eq!(t.part(), Some("timer"));
    // ---- answered elsewhere: it goes, and nothing is told
    t.waits();
    t.said.clear();
    msg(r#"{"t":"news_off","id":1}"#);
    only(&mut t.e, "reminder", "A5");
    t.run(9.0);
    assert_eq!(t.part(), Some("reminder"));
    // ---- nobody presses anything: it leaves by itself
    t.run(30.0);
    assert!(t.c.film.is_none() && t.told("news_tap").is_empty());
    // ---- skipped before it's been answered, it's there as a card, that can be answered too
    news(6, "timer", false, r#"["Done","Later"]"#);
    t.run(0.5);
    t.f.skip(&mut t.c, t.r.now);
    t.run(0.3);
    assert!(t.c.film.is_none() && t.c.news.as_ref().is_some_and(|n| n.id == 6));
    let (w, h) = t.c.window(96);
    let all = || (0..h as i32).step_by(4).flat_map(move |y| (0..w as i32).step_by(4).map(move |x| (x, y)));
    assert!(all().any(|p| t.c.hit(p.0, p.1) == crate::chat::Zone::NewsTap(1)));
    t.f.press_card(Some(1), &mut t.c);
    t.run(0.1);
    assert!(t.c.news.is_none() && t.told("news_tap")[0]["b"] == 1);
    // ---- only a card: while something is typed, when they're off, and when Windows doesn't want things to move
    for how in 0..3 {
        match how {
            0 => t.r.typing = true,
            1 => (t.r.typing, t.e.prefs.anim.off) = (false, vec!["timer"]),
            _ => (t.r.may, t.e.prefs.anim.off) = (false, vec![]),
        }
        news(10 + how, "timer", false, "[]");
        t.run(0.2);
        assert!(t.c.film.is_none() && t.c.news.is_some(), "{how}");
        t.run(6.0);
        assert!(t.c.news.is_none(), "it goes by itself");
    }
    // ---- the box shuts: what's left is dropped
    t.r.may = true;
    news(20, "timer", false, "[]");
    t.f.shut(&mut t.e);
    t.run(0.2);
    assert!(t.c.film.is_none() && t.c.news.is_none());
}

#[test]
fn chat_films_for_the_post_and_for_allow() {
    let _alone = alone();
    let mut t = Cinema::new((400, 580), 96);
    // ---- an urgent message: with its own answers, and it stays till it has one. The bot's way of bringing it in keeps out of it
    msg(r#"{"t":"card","n":7,"k":"alert","head":"URGENT FROM DANA","text":"Can you ring me?","btn":[["way","On My Way"],["dismiss","Dismiss"]],"film":[1,0,100,7,0,1]}"#);
    t.run(0.3);
    assert!(t.part() == Some("urgent") && t.e.batted.is_none() && t.c.hide_mail == 7);
    t.run(40.0);
    assert!(t.c.film.as_ref().is_some_and(|f| f.run.waits()));
    t.said.clear();
    t.tap(0);
    t.run(0.1);
    assert!(t.said.iter().any(|m| m.to_string().contains("way")), "{:?}", t.said);
    t.run(12.0);
    assert!(t.c.film.is_none() && t.e.letter().n == 0);
    // ---- a call to the house, and one that somebody's at the door
    for (n, text, part) in [(8, "Dinner is ready", "house"), (9, "There's someone at the door", "door")] {
        t.run(0.2);
        msg(&format!(r#"{{"t":"card","n":{n},"k":"announce","head":"ANNOUNCEMENT","text":"{text}","btn":[]}}"#));
        t.run(0.3);
        assert_eq!(t.part(), Some(part));
        t.run(20.0);
        assert!(t.c.film.is_none() && t.e.letter().n == 0, "{text}");
    }
    // ---- Allow or Deny: never by itself, and nothing but the real answer is sent
    let ask = |id: u32, text: &str, part: bool| msg(&format!(r#"{{"t":"permit","on":true,"id":{id},"ai":"Llama","tool":"Run a command","text":"{text}","local":true,"part":{part},"secs":600}}"#));
    ask(41, "cargo test", false);
    t.run(0.3);
    assert_eq!(t.part(), Some("allow"));
    t.run(30.0);
    assert!(t.c.film.as_ref().is_some_and(|f| f.run.waits() && f.run.cx.pressed.is_none()) && t.told("permit").is_empty());
    t.tap(1);
    t.run(0.1);
    let s = t.told("permit");
    assert!(s.len() == 1 && s[0]["a"] == "deny" && s[0]["id"] == 41, "{s:?}");
    t.run(12.0);
    // (a click elsewhere: the usual buttons are there, and nothing has been answered)
    ask(42, "cargo test", false);
    t.run(3.0);
    t.f.skip(&mut t.c, t.r.now);
    t.run(3.0);
    assert!(t.c.film.is_none() && t.e.chat_now().allow.is_some() && t.told("permit").is_empty());
    msg(r#"{"t":"permit"}"#);
    net::change(|s| s.permit = None);
    t.run(0.2);
    // (what can't be read in full in a film, or only be denied, is asked the usual way)
    for (id, text, part) in [(43, "x".repeat(200), false), (44, "cargo test".into(), true)] {
        ask(id, &text, part);
        t.run(0.5);
        assert!(t.c.film.is_none() && t.e.chat_now().allow.is_some(), "{id}");
        net::change(|s| s.permit = None);
        t.run(0.2);
    }
    // ---- a film is never in front of a question: one that's on makes way, and none begins
    t.e.prefs.anim.news = 100;
    msg(r#"{"t":"news","id":90,"kind":"reminder","head":"REMINDER","text":"Water the plants"}"#);
    let held = std::mem::take(&mut *link::NEWS.lock().unwrap());
    msg(r#"{"t":"busy","on":true}"#);
    msg(r#"{"t":"heard","text":"Look it up"}"#);
    t.f.show("T1", t.r.now);
    ask(46, "This leaves your PC:\\nLook it up", false);
    link::NEWS.lock().unwrap().extend(held);
    t.run(6.0);
    assert!(t.c.film.is_none() && t.e.chat_now().allow.is_some(), "{:?}", t.on());
    net::change(|s| s.permit = None);
    msg(r#"{"t":"busy","on":false}"#);
    t.f.shut(&mut t.e);
    t.run(6.0);
    // ---- the group list closes as one begins, and is in front if it's opened over it
    t.c.tasks.2 = true;
    ask(47, "cargo test", false);
    t.run(1.0);
    assert!(t.c.film.is_none(), "nothing over an open list");
    t.c.tasks.2 = false;
    net::change(|s| s.permit = None);
    t.run(0.5);
    // ---- it's gone before anybody said anything: no verdict
    ask(45, "cargo test", false);
    t.run(4.0);
    assert_eq!(t.part(), Some("allow"));
    net::change(|s| s.permit = None);
    t.run(0.5);
    assert!(t.c.film.is_none() && t.told("permit").is_empty());
}

#[test]
fn chat_films_shown_from_the_app() {
    let _alone = alone();
    let mut t = Cinema::new((400, 580), 96);
    // everything off: it's shown all the same, in an empty chat too, and it answers nothing
    t.e.prefs.anim.on = false;
    msg(r#"{"t":"desk_set","anim_play":"T1","anim_likes":["T1","K0",3,"x"],"anim_off":["think"],"anim_news":30}"#);
    let r = link::REQ.lock().unwrap().take().unwrap();
    assert_eq!(r.anim_play, Some("T1"));
    t.e.apply(&r);
    assert!(t.e.prefs.anim.likes == ["T1", "K0"] && t.e.prefs.anim.off == ["think"] && t.e.prefs.anim.news == 30);
    msg(r#"{"t":"desk_set","anim_play":3}"#);
    assert_eq!(link::REQ.lock().unwrap().take().unwrap().anim_play, Some("K3"));
    for (id, empty) in [("T1", false), ("T3", false), ("T3", true), ("A8", true), ("A4", false), ("T10", true)] {
        let log = std::mem::take(&mut t.e.log);
        t.e.log = if empty { vec![] } else { log.clone() };
        t.run(0.1);
        t.said.clear();
        t.f.show(id, t.r.now);
        t.run(0.3);
        assert_eq!(t.on(), Some(id));
        assert!(t.c.film.as_ref().unwrap().cut.cards[2].is_some(), "{id} has something to show");
        if id == "A8" {
            t.waits();
            t.tap(0);
        }
        t.run(20.0);
        assert!(t.c.film.is_none() && t.e.log.is_empty() == empty, "{id}");
        assert!(t.said.iter().all(|m| m["t"] == "film_sound"), "{id}: {:?}", t.said);
        t.e.log = log;
    }
    // (an old chat, once it's there to see)
    t.e.prefs.anim.on = true;
    only(&mut t.e, "old", "T4");
    let view = crate::chat::View::One(5);
    t.c.show(view);
    t.f.opened(&t.c, &t.e, &mut t.p, 5, view, t.r.now);
    t.run(0.1);
    assert!(t.c.film.is_none());
    t.c.data.one = t.e.log.clone();
    t.run(0.1);
    t.run(0.1);
    assert_eq!(t.on(), Some("T4"));
    assert!(t.c.film.as_ref().unwrap().cut.cards.iter().all(Option::is_some));
}

/// How long a picture takes, as it's really made: FILMTIME=1, best with --release.
#[test]
fn chat_films_are_quick() {
    if std::env::var("FILMTIME").is_err() {
        return;
    }
    let _alone = alone();
    for dpi in [96, 144] {
        let mut t = Cinema::new((400, 580), dpi);
        let mut worst = vec![];
        for s in crate::film::ALL {
            t.f.show(s.id, t.r.now);
            t.run(0.3);
            let (mut n, mut sum, mut most) = (0, 0.0, 0.0f64);
            while t.c.film.is_some() {
                t.run(0.1);
                let b = std::time::Instant::now();
                t.draw();
                let ms = b.elapsed().as_secs_f64() * 1000.0;
                (n, sum, most) = (n + 1, sum + ms, most.max(ms));
            }
            worst.push((sum / n as f64, most, s.id));
        }
        worst.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("{dpi}: {:?}", worst.iter().take(8).map(|w| format!("{} {:.1} ({:.1})", w.2, w.0, w.1)).collect::<Vec<_>>());
    }
}

/// How long the box takes to draw while its side bar slides, and with nothing moving but the eyes:
/// `cargo test --release box_how_quick -- --ignored --nocapture`.
#[test]
#[ignore]
fn box_how_quick() {
    use crate::chat::Chat;
    use crate::engine::Entry;
    let _a = alone();
    let log: Vec<Entry> = (0..12).map(|i| Entry { you: Some(format!("Question {i}, and is there parking at the start?")), text: Some("Yes, at Llanberis. It fills up early, so aim to arrive by nine, and take a coat with you as the top is a good deal colder than the car park.".into()), at: "14:05".into(), ..Default::default() }).collect();
    for dpi in [96, 144, 192] {
        let mut e = Engine::new(Prefs::default());
        e.set_side(Chat::face_side(dpi));
        e.tick(16, None);
        let mut c = Chat::new((400, 580));
        let mut px = vec![];
        let mut go = |c: &mut Chat, still: bool| {
            let began = std::time::Instant::now();
            for i in 0..40 {
                c.slide = if still { 100.0 } else { 5.0 + i as f32 * 5.0 };
                c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, dpi, &mut px);
            }
            began.elapsed().as_secs_f32() * 1000.0 / 40.0
        };
        let (slid, still) = (go(&mut c, false), go(&mut c, true));
        println!("{dpi} dpi: {slid:.2} ms while it slides, {still:.2} ms standing still");
    }
}

/// Closing a group's box while their eyes are still on the way home from a game: the picture it closes with has no eyes in it, or
/// a second pair of them would trail after the ones that are drawn. And a side bar that only slides leaves the box as it was:
/// the picture is the same as if all of it had been drawn again.
#[test]
fn a_closing_box_has_no_eyes_left_in_it() {
    use crate::chat::Chat;
    use crate::engine::Entry;
    use crate::grp::{Part, Settings, boxed, shelf::How, side};
    let _alone = alone();
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","layout":{"order":["settings"],"start":"face"},"pages":[]}"#);
    msg(r#"{"t":"companions","me":"desk","list":[{"id":"desk","name":"Buddy","main":true,"eye":-1,"theme":2,"ai":"claude","label":"Claude","size":280},{"id":"desk2","name":"Sprout","main":false,"eye":8380584,"theme":2,"ai":"claude","label":"Claude","size":280}],"groups":[{"cells":[["desk",0,0],["desk2",1,0]],"host":"desk","open":true,"to":"desk2"}]}"#);
    let mut e = Engine::new(Prefs { theme: 2, follow_pointer: false, playful: false, ..Prefs::default() });
    e.chat = true;
    e.set_side(Chat::face_side(144));
    let new = |e: &mut Engine| {
        let mut c = Chat::new((400, 578));
        c.team = e.team.cards();
        e.draw_mates(&c.sides(144), &mut c.faces);
        c.rests = e.stands();
        c
    };
    for i in 0..60 {
        e.tick(i * 16, None);
        new(&mut e);
    }
    let mut c = new(&mut e);
    assert!(c.stand().is_some(), "where their eyes are is known");
    let log = [Entry { you: Some("How do I keep basil alive?".into()), text: Some("Water it from below, twice a week.".into()), at: "10:24".into(), ..Default::default() }];
    let black = { let n = c.side(144) as u32; let mut p = tiny_skia::Pixmap::new(n, n).unwrap(); p.fill(tiny_skia::Color::BLACK); p };
    let mut out = vec![];
    let clean = c.without_eyes(&log, &black, "Ready", "Claude", 0, 144);
    let set = Settings::default();
    let now = |now: u64| boxed::Now { now, dt: 0.016, set: &set, may: true, caret: None, sent: false, thinking: None, landed: false, batted: None };
    c.play_on(&now(984));
    c.grp.start((Part::Side, *side::BUILT.iter().find(|n| side::opens(**n)).unwrap()), How { seed: 5, from: 0, to: 1, who: 1 }, vec![], 1000);
    for i in 0..30 {
        c.play_on(&now(1000 + i * 16));
    }
    assert!(c.grp.stop());
    c.play_on(&now(1500));
    assert!(c.grp.on(), "their eyes are still on the way home");
    c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, 144, &mut out);
    assert!(out != clean, "with the eyes in it");
    assert!(c.without_eyes(&log, &black, "Ready", "Claude", 0, 144) == clean, "eyes are left in the picture it closes with");
    assert!(c.grp.on(), "and they carry on");
    // the side bar: the box that's kept against one that's drawn from nothing
    for (slide, fade) in [(0.0, 0.0), (120.0, 0.0), (236.0, 0.5), (57.0, 1.0), (0.0, 0.0)] {
        let mut fresh = new(&mut e);
        c.rests = fresh.rests.clone();
        c.faces = fresh.faces.clone();
        for c in [&mut c, &mut fresh] {
            c.grp = Default::default();
            c.put_beside(slide, fade);
        }
        let mut other = vec![];
        c.draw(&log, &e.screen.pm, "Ready", "Claude", 0, 144, &mut out);
        fresh.draw(&log, &e.screen.pm, "Ready", "Claude", 0, 144, &mut other);
        assert!(out == other, "{slide}: not the same picture");
        assert!(c.zones_now() == fresh.zones_now(), "{slide}: something else is pressed");
    }
}

#[test]
fn calm_keeps_what_tells_you_something() {
    let mut s = crate::acts::Settings::default();
    s.set_list("off", ["timer"].into_iter());
    let c = s.clone().calm();
    assert!(["reply", "think", "allow", "event", "reminder", "house", "urgent"].iter().all(|p| c.plays(p)));
    assert!(["moves", "party", "clear", "door", "old", "timer"].iter().all(|p| !c.plays(p)), "and what was off stays off");
    assert!(s.plays("moves"), "the person's own choices are as they were");
}

/// Coding jobs in the box: `SHOTS=folder cargo test --release jobs_shots` saves raw BGRA files there.
#[test]
fn jobs_shots() {
    let _alone = alone();
    use crate::chat::{Chat, View, Zone};
    use crate::jobs::Tap;
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    e.chat = true;
    e.set_side(Chat::face_side(192));
    let mut now = 0;
    for _ in 0..150 {
        now += 16;
        e.tick(now, None);
    }
    crate::jobs::hear(&crate::json::parse(r#"{"t":"jobs","state":{"groups":[{"id":"t1","name":"Coding","leader":"Buddy","project":"recipe-box","jobs":[{"id":"j1","text":"Add a search box","st":"working","steps":4,"step":3,"now":"Add it to the list page","needs":"Allow or Deny: change list.js"},{"id":"j2","text":"Make the buttons bigger","st":"queued"},{"id":"j3","text":"Add a print page","st":"queued"},{"id":"j4","text":"Fix the list order","st":"done","how":"done"}]},{"id":"t2","name":"Website","project":"club-site","jobs":[]}]},"one":{"id":"j1","text":"Add a search box","st":"working","steps":4,"step":3,"now":"Add it to the list page","needs":"Allow or Deny","log":[{"who":"you","text":"Add a search box."},{"who":"bot","text":"Here\u2019s my plan. Nothing has changed yet."},{"who":"you","text":"Go."},{"who":"step","text":"Read 6 files"},{"who":"step","text":"Made search.js"}],"question":{"n":2,"file":"list.js","every":true,"lines":[[" ","const list = [];"],["-","draw(recipes);"],["+","const box = searchBox(onType);"],["+","draw(recipes);"]]}}}"#).unwrap());
    e.jobs.ui.tab = true;
    e.jobs.ui.group = "t1".into();
    e.jobs.ui.job = "j1".into();
    assert!(e.hear_jobs().is_none());
    let mut c = Chat::new((400, 580));
    c.linked(&e);
    c.show(View::Job);
    c.slide = crate::chat::SIDE_W;
    let (w, h) = c.window(192);
    let mut px = vec![];
    c.draw(&[], &e.screen.pm, "Ready", "Claude", 0, 192, &mut px);
    let zones: Vec<Zone> = c.zones_now().0.iter().map(|z| z.4).collect();
    for t in [Tap::Answer(2, 0), Tap::Answer(2, 1), Tap::Answer(2, 2), Tap::Stop, Tap::Own(true), Tap::Send, Tap::Open(0), Tap::Job(0), Tap::Queued, Tap::NewJob, Tap::Notes] {
        assert!(zones.contains(&Zone::Jobs(t)), "{t:?}: {zones:?}");
    }
    let Ok(dir) = std::env::var("SHOTS") else { return };
    let save = |n: &str, px: &[u32]| std::fs::write(format!("{dir}/{n}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    save("job", &px);
    let shot = crate::pics::Pic::new(&crate::pics::tests::file(&crate::pics::tests::plant(1600, 1200), image::ImageFormat::Png)).unwrap();
    e.tray = crate::pics::Tray { on: true, job: true, list: vec![shot], ..Default::default() };
    c.tray = e.tray.clone();
    c.draw(&[], &e.screen.pm, "Ready", "Claude", 1, 192, &mut px);
    assert!(c.zones_now().0.iter().any(|z| z.4 == Zone::Plus) && c.zones_now().0.iter().any(|z| z.4 == Zone::PicOff(0)));
    save("picture", &px);
    e.tray.list.clear();
    c.tray = e.tray.clone();
    e.jobs.ui.group.clear();
    c.linked(&e);
    c.show(View::Chat);
    c.draw(&[], &e.screen.pm, "Ready", "Claude", 1, 192, &mut px);
    save("groups", &px);

    // this job's model and effort, and Search Past Jobs
    crate::jobs::hear(&crate::json::parse(r#"{"t":"jobs","one":{"id":"j1","text":"Add a search box","st":"planning","use_effort":"high","log":[{"who":"you","text":"Add a search box."}]},"models":[{"id":"","name":"Default (Opus 5.6)","about":"Claude Code's own choice"},{"id":"opus","name":"Opus 5.6","about":"For complex work and everyday tasks"},{"id":"sonnet","name":"Sonnet 5.6","about":"Most efficient for simpler tasks"},{"id":"haiku","name":"Haiku 5.5","about":"Fastest for quick answers"},{"id":"fable","name":"Fable 5.2","about":"For your toughest challenges","extra":true}]}"#).unwrap());
    e.hear_jobs();
    let mut view = |c: &mut Chat, e: &Engine, v: View, name: &str, beat: u64, want: &[Tap]| {
        c.linked(e);
        c.show(v);
        c.draw(&[], &e.screen.pm, "Ready", "Claude", beat, 192, &mut px);
        let zones: Vec<Zone> = c.zones_now().0.iter().map(|z| z.4).collect();
        for t in want {
            assert!(zones.contains(&Zone::Jobs(*t)), "{name} {t:?}: {zones:?}");
        }
        let (w, h) = c.window(192);
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/{name}-{w}x{h}.bgra"), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    };
    use crate::jobs::Pick;
    e.jobs.ui.job = "j1".into();
    e.jobs.ui.group = "t1".into();
    view(&mut c, &e, View::Job, "this-job", 2, &[Tap::Menu(Pick::Model), Tap::Menu(Pick::Effort), Tap::Own(true), Tap::Search]);
    e.jobs.ui.menu = Some(Pick::Model);
    view(&mut c, &e, View::Job, "model", 3, &[Tap::Choose(0), Tap::Choose(4), Tap::MenuShut]);
    e.jobs.ui.menu = Some(Pick::Effort);
    view(&mut c, &e, View::Job, "effort", 4, &[Tap::Choose(0), Tap::Choose(5)]);
    c.size = crate::chat::LEAST;
    view(&mut c, &e, View::Job, "effort-small", 5, &[Tap::Choose(0), Tap::Choose(5)]);
    c.size = (400, 580);
    e.jobs.ui.menu = None;
    e.jobs.ui.group.clear();
    e.jobs.ui.finding = true;
    e.search_jobs("search".into());
    crate::jobs::hear(&crate::json::parse(r#"{"t":"jobs","found":{"q":"search","all":3,"hits":[{"job":"j1","name":"Add a search box","group":"Coding","st":"done","how":"done","when":"Today 14:05"},{"job":"j8","name":"Fix the slow search","group":"Website","st":"done","how":"stopped","when":"Mon 21 Dec"},{"job":"j9","name":"Tidy the header","group":"Website","st":"done","how":"done","when":"12 Dec","bit":"\u2026moved the search button to the right\u2026"}]}}"#).unwrap());
    e.hear_jobs();
    view(&mut c, &e, View::Chat, "found", 6, &[Tap::Search, Tap::Found(0), Tap::Found(2)]);
    e.search_jobs("invoice".into());
    crate::jobs::hear(&crate::json::parse(r#"{"t":"jobs","found":{"q":"invoice","all":0,"hits":[]}}"#).unwrap());
    e.hear_jobs();
    view(&mut c, &e, View::Chat, "nothing", 7, &[Tap::Search]);
}

// ------------------------------------------------------------------------------------- No Internet ---

fn down(film: u8, more: &str) {
    msg(&format!(r#"{{"t":"net","up":false,"film":{film},"speed":100,"stay":12,"snd":true,"win":true,"full":true{more}}}"#));
}
fn up(film: u8) {
    msg(&format!(r#"{{"t":"net","up":true,"film":{film},"speed":100,"stay":12,"snd":true,"win":true,"full":true}}"#));
}
/// `NET=folder` saves pictures of it, as plain RGBA.
fn net_shot(pm: &tiny_skia::Pixmap, name: &str) {
    if let Ok(d) = std::env::var("NET") {
        std::fs::write(format!("{d}/{name}-{}x{}.rgba", pm.width(), pm.height()), pm.data()).unwrap();
    }
}
const NET_NAMES: [&str; 5] = ["Desert Island", "The Lighthouse", "Deep Dive", "The Jungle", "The Arcade"];

/// Till it's no longer pulling a face of its own accord.
fn settle(e: &mut Engine, run: &mut impl FnMut(&mut Engine, f64, Option<(u16, u16)>)) {
    for _ in 0..40 {
        if e.face.showing_off() && !e.face.net_on() {
            run(e, 0.5, None);
        }
    }
}
#[test]
fn no_internet_over_the_face() {
    let _alone = alone();
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude"}"#);
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    let mut now = 0;
    let mut run = |e: &mut Engine, secs: f64, t: Option<(u16, u16)>| {
        for _ in 0..(secs / 0.016).ceil() as usize {
            now += 16;
            e.tick(now, t);
        }
    };
    let label = |e: &Engine| { let k = e.screen.pm.width() as usize; let d = e.screen.pm.data(); (k * k * 9 / 10..k * k).filter(|i| d[i * 4] > 60).count() };
    run(&mut e, 3.0, None);
    assert_eq!(label(&e), 0, "nothing under the face");
    for film in 1..=5u8 {
        let name = NET_NAMES[film as usize - 1];
        down(film, "");
        for (i, at) in [1.0, 2.5, 4.2, 6.5].into_iter().enumerate() {
            run(&mut e, at - [0.0, 1.0, 2.5, 4.2][i], None);
            assert!(e.face.net_on() && e.face.showing_off(), "{name} at {at}");
            net_shot(&e.screen.pm, &format!("{film} {name}, {}", ["going down 1", "going down 2", "going down 3", "while it's down"][i]));
        }
        // it doesn't hold the face for hours
        run(&mut e, 14.0, None);
        assert!(!e.face.net_on(), "{name}: the usual face is back");
        // (a face it pulls by itself may have come first)
        settle(&mut e, &mut run);
        assert!(!e.face.showing_off() && label(&e) > 40, "{name}: with the words under it");
        if film == 1 {
            net_shot(&e.screen.pm, "0 The usual face, with No Internet under it");
        }
        up(film);
        run(&mut e, 1.4, None);
        assert!(e.face.net_on(), "{name}: it comes back");
        net_shot(&e.screen.pm, &format!("{film} {name}, coming back 1"));
        run(&mut e, 1.4, None);
        net_shot(&e.screen.pm, &format!("{film} {name}, coming back 2"));
        run(&mut e, 9.0, None);
        settle(&mut e, &mut run);
        assert!(!e.face.net_on() && label(&e) == 0, "{name}: all as it was");
    }
    // back while it's still on: it goes straight on to the end
    down(2, "");
    run(&mut e, 6.0, None);
    up(2);
    run(&mut e, 1.0, None);
    assert!(e.face.net_on());
    run(&mut e, 14.0, None);
    settle(&mut e, &mut run);
    assert!(!e.face.net_on() && label(&e) == 0);
    // a tap puts it away, and does nothing else
    down(3, "");
    run(&mut e, 2.0, None);
    run(&mut e, 0.1, Some((240, 240)));
    run(&mut e, 2.0, None);
    assert!(!e.face.net_on() && label(&e) > 40 && e.state() == "Ready");
    up(0);
    run(&mut e, 2.0, None);
    assert!(!e.face.net_on() && label(&e) == 0, "only the words: there's no film to end");
    // film 0 (quiet hours, or it joined late), where it may not move, and with the chat box open
    down(0, "");
    run(&mut e, 1.0, None);
    assert!(!e.face.net_on() && label(&e) > 40);
    up(0);
    e.manners = |_, _| false;
    down(1, "");
    run(&mut e, 1.0, None);
    assert!(!e.face.net_on() && label(&e) > 40);
    e.manners = |_, _| true;
    up(0);
    e.chat = true;
    down(1, "");
    run(&mut e, 1.0, None);
    assert!(!e.face.net_on() && e.chat_now().offline);
    link::NEWS.lock().unwrap().clear();
}

#[test]
fn no_internet_in_the_chat_box() {
    let _alone = alone();
    let mut c = Cinema::new((400, 640), 96);
    fn shot(c: &Cinema, name: &str) {
        {
            let (w, h) = c.c.window(c.dpi);
            let mut pm = tiny_skia::Pixmap::new(w as u32, h as u32).unwrap();
            for (o, p) in pm.data_mut().chunks_exact_mut(4).zip(&c.px) {
                o.copy_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]);
            }
            net_shot(&pm, name);
        }
    }
    for film in 1..=5u8 {
        let (name, id) = (NET_NAMES[film as usize - 1], ["D1", "D2", "D3", "D4", "D5"][film as usize - 1]);
        down(film, "");
        c.run(2.5);
        assert_eq!(c.on(), Some(id));
        shot(&c, &format!("{film} {name}, chat box, going down"));
        c.waits();
        c.run(1.5);
        shot(&c, &format!("{film} {name}, chat box, while it's down"));
        assert!(c.on().is_some());
        if film % 2 == 1 {
            // back while it's going round
            up(film);
            c.run(1.0);
            assert_eq!(c.on(), Some(id), "{name}");
            shot(&c, &format!("{film} {name}, chat box, coming back"));
            c.run(9.0);
        } else {
            c.run(15.0);
            assert_eq!(c.on(), None, "{name}: not for hours");
            assert!(c.c.now.offline);
            up(film);
            c.run(1.0);
            assert_eq!(c.on(), Some(id), "{name}");
            shot(&c, &format!("{film} {name}, chat box, coming back"));
            c.run(9.0);
        }
        assert_eq!((c.on(), c.c.now.offline), (None, false), "{name}: over");
    }
    // switched off for the chat box: the top of it says so, and that's all
    down(4, r#","chat":false"#);
    c.run(1.0);
    assert!(c.on().is_none() && c.c.now.offline);
    up(0);
    c.run(1.0);
    assert!(c.on().is_none() && !c.c.now.offline);
}

/// The task group's mark from the bridge's message to the window: `SHOTS=folder` saves pictures.
#[test]
fn task_group_marks() {
    let _alone = alone();
    let mut e = Engine::new(Prefs { theme: 2, ..Prefs::default() });
    let mut skin = Skin::new(280, 192, false, true);
    e.set_side(skin.side);
    let clock = std::cell::Cell::new(0u64);
    let run = |e: &mut Engine, ms: u64| for _ in 0..ms / 16 { clock.set(clock.get() + 16); e.tick(clock.get(), None); };
    msg(r#"{"t":"hello_ok","bin":2,"wake":true,"ai":"Claude","pages":[]}"#);
    run(&mut e, 1500);
    let mut shot = |e: &mut Engine, n: &str| {
        skin.tint = e.tint;
        let px = skin.compose(&e.screen.pm, 100).to_vec();
        if let Ok(dir) = std::env::var("SHOTS") {
            std::fs::write(format!("{dir}/mark {n}-{}x{}.bgra", skin.w, skin.h), px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
        // how much is lit where the pill goes
        let (w, a) = (e.screen.pm.width() as usize, e.screen.pm.data());
        (a[w * 4 * (w * 40 / 480)..w * 4 * (w * 72 / 480)].chunks_exact(4).filter(|p| p[0] > 30).count(), px)
    };
    let (none, plain) = shot(&mut e, "0 none");
    let mark = |st: &str, now: &str, n: u32, rgb: u32| msg(&format!(r#"{{"t":"mark","name":"Coding","rgb":{rgb},"border":true,"words":"now","st":"{st}","now":"{now}","n":{n},"pulse":true,"glance":true,"shake":true,"quiet":false}}"#));
    mark("work", "Editing ui.rs", 0, 0x8B74FF);
    run(&mut e, 800);
    let (some, new) = shot(&mut e, "1 working");
    assert!(none == 0 && some > 4000 && new != plain && e.tint == Some((0x8B, 0x74, 0xFF)), "{none} {some}");
    mark("needs", "Needs You", 5, 0x8B74FF);
    run(&mut e, 48);
    assert!((1..12).any(|_| { run(&mut e, 16); e.nudged(clock.get()).abs() > 1.0 }), "the window shakes");
    run(&mut e, 1200);
    assert_eq!(e.nudged(clock.get()), 0.0);
    shot(&mut e, "2 needs you");
    mark("done", "Job Done", 6, 0x8B74FF);
    run(&mut e, 800);
    shot(&mut e, "3 done");
    mark("work", "Reading a_very_long_name_for_a_file.rs", 0, 0x50D2D7);
    run(&mut e, 800);
    shot(&mut e, "4 long");
    // a timer has the top while it runs
    msg(r#"{"t":"timer","secs":300,"label":"Tea"}"#);
    run(&mut e, 800);
    shot(&mut e, "5 timer");
    msg(r#"{"t":"timer","stop":true}"#);
    msg(r#"{"t":"mark"}"#);
    run(&mut e, 800);
    let (gone, px) = shot(&mut e, "6 gone");
    assert!(gone == 0 && e.tint.is_none() && px.len() == plain.len());
}
