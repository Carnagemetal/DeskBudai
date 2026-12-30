//! The task group's mark on a face: ui.rs decides, as main.rs on the bot and engine.rs here ask it to.

use crate::face::Face;
use crate::model::{Link, Mark, MarkSt, MarkWords, Shared};
use crate::ui::Ui;

fn mark(st: MarkSt, n: u32) -> Mark {
    let now = match st { MarkSt::Nothing => "", MarkSt::Working => "Editing ui.rs", MarkSt::Needs => "Needs You", MarkSt::Done => "Job Done" };
    Mark { name: "Coding".into(), rgb: 0x8B74FF, border: true, words: MarkWords::NowAndThen, st, now: now.into(), n, pulse: true, glance: true, shake: true, quiet: false }
}
struct One {
    ui: Ui,
    face: Face,
    s: Shared,
    now: u64,
}
impl One {
    fn new() -> One {
        let mut s = Shared::new();
        s.link = Link::Online;
        One { ui: Ui::new(), face: Face::new(3), s, now: 1000 }
    }
    fn has(&mut self, m: Mark) {
        self.s.mark = Some(m.into());
    }
    /// How often there was news in this long.
    fn go(&mut self, ms: u64, finger: Option<(u16, u16)>) -> usize {
        (0..ms / 16).filter(|_| {
            self.now += 16;
            let news = self.ui.mark(&self.s, &mut self.face, self.now, finger);
            let _ = self.ui.update(self.now, finger, &self.s);
            news
        }).count()
    }
    fn pill(&self) -> bool {
        self.ui.mark_pill(&self.s, self.now)
    }
    /// The border's colours over two seconds.
    fn edges(&mut self) -> std::collections::BTreeSet<(u8, u8, u8)> {
        (0..125).filter_map(|_| { self.go(16, None); self.ui.mark_edge(&self.s, self.now) }).collect()
    }
}

#[test]
fn its_name_is_up_now_and_then() {
    let mut o = One::new();
    o.go(100, None);
    assert!(!o.pill() && o.edges().is_empty(), "in no group: nothing");
    o.has(mark(MarkSt::Nothing, 0));
    assert_eq!(o.go(1000, None), 0);
    assert!(o.pill(), "as it starts");
    assert_eq!(o.edges().into_iter().collect::<Vec<_>>(), [(0x8B, 0x74, 0xFF)], "the group's colour, and still");
    o.go(5000, None);
    assert!(!o.pill() && o.ui.mark_edge(&o.s, o.now).is_some(), "then only the border");
    o.go(64, Some((240, 240)));
    o.go(1000, None);
    assert!(o.pill(), "a tap on the face");
    o.go(7000, None);
    assert!(!o.pill());
    o.go(586_000, None);
    assert!(o.pill(), "and every ten minutes");
    o.go(7000, None);
    let m = Mark { words: MarkWords::Always, ..mark(MarkSt::Nothing, 0) };
    o.has(m);
    o.go(60_000, None);
    assert!(o.pill());
    o.has(Mark { words: MarkWords::Off, border: false, ..mark(MarkSt::Working, 0) });
    o.go(100, None);
    assert!(!o.pill() && o.edges().is_empty(), "both switched off");
}
#[test]
fn it_needs_you_till_you_tap_it() {
    let mut o = One::new();
    o.has(mark(MarkSt::Working, 0));
    o.go(60_000, None);
    assert!(o.pill() && o.face.glance.is_none(), "a job's progress stays up");
    o.has(mark(MarkSt::Needs, 7));
    assert_eq!(o.go(5000, None), 1, "told once");
    let l = o.edges();
    assert!(l.len() > 6 && l.iter().all(|c| c.0 > c.1 && c.1 > c.2) && l.contains(&(250, 189, 82)), "amber, and it breathes: {l:?}");
    assert!(o.face.glance.is_some());
    o.go(64, Some((240, 300)));
    o.go(500, None);
    assert!(o.edges().len() > 6, "a tap on the eyes isn't an answer to it");
    o.go(64, Some((240, 50)));
    o.go(500, None);
    assert_eq!((o.edges().len(), o.face.glance), (1, None), "a tap on it: still amber, but still");
    // the same again after the link was lost isn't news
    o.s.link = Link::NoBridge;
    o.go(500, None);
    assert!(!o.pill());
    o.s.link = Link::Online;
    assert_eq!(o.go(500, None), 0);
    o.has(mark(MarkSt::Needs, 8));
    assert_eq!(o.go(500, None), 1);
    assert!(o.edges().len() > 6, "something new does breathe");
    o.has(mark(MarkSt::Done, 9));
    assert_eq!(o.go(500, None), 1);
    assert_eq!(o.edges().into_iter().collect::<Vec<_>>(), [(0x8B, 0x74, 0xFF)]);
    o.has(Mark { quiet: true, ..mark(MarkSt::Needs, 10) });
    assert_eq!(o.go(500, None), 0, "nothing shakes or buzzes in a meeting");
}
/// The border is the window's own line in another colour: the screen and the rest of the window stay as they were.
#[test]
fn the_border_changes_colour() {
    let pm = tiny_skia::Pixmap::new(280, 280).unwrap();
    for lined in [true, false] {
        let mut skin = crate::skin::Skin::new(280, 96, false, lined);
        let pm = if skin.side == 280 { pm.clone() } else { tiny_skia::Pixmap::new(skin.side as u32, skin.side as u32).unwrap() };
        let was = skin.compose(&pm, 100).to_vec();
        skin.tint = Some((80, 210, 215));
        let new = skin.compose(&pm, 100).to_vec();
        let diff: Vec<usize> = (0..was.len()).filter(|i| was[*i] != new[*i]).collect();
        let (w, m) = (skin.w, skin.margin);
        assert!(diff.len() > 4 * 250 && diff.len() < 4 * 4 * w, "{} pixels", diff.len());
        assert!(new.iter().zip(&was).all(|(a, b)| a >> 24 == b >> 24), "as see-through as before");
        let mid = new[(w / 2) * w + m + 1];
        assert!((mid >> 8 & 255) > 150 && (mid >> 16 & 255) < 130, "teal at the side: {mid:x}");
        skin.tint = None;
        assert!(skin.compose(&pm, 100) == was);
    }
}
