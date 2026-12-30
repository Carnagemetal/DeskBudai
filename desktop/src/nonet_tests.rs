//! No Internet (nonet.rs): the films as the bot draws them.

use crate::face::nonet;

/// `ORACLE=folder` (raw 80x80 pictures of the films they were ported from, `<film>_<seconds>.raw`) says how far off each is.
#[test]
fn net_pictures() {
    let Ok(dir) = std::env::var("ORACLE") else { return };
    for film in 1..=nonet::FILMS {
        let mut worst = Vec::new();
        for q in 0..48 {
            let t = q as f32 * 0.25;
            let mine = nonet::picture(film, t);
            let name = format!("{dir}/{film}_{t:.2}");
            let Ok(d) = std::fs::read(format!("{name}.raw")) else { continue };
            let off = mine.iter().zip(d.chunks(4)).filter(|(m, d)| [(**m >> 16) as u8, (**m >> 8) as u8, **m as u8].iter().zip(*d).any(|(a, b)| a.abs_diff(*b) > 24)).count();
            std::fs::write(format!("{name}.mine"), mine.iter().flat_map(|m| [(m >> 16) as u8, (m >> 8) as u8, *m as u8]).collect::<Vec<u8>>()).unwrap();
            worst.push((off * 100 / 6400, t));
        }
        println!("film {film}: {worst:?}");
    }
}

/// The bot's own nudge for coding jobs: ui.rs decides, as main.rs there asks it to.
#[test]
fn a_coding_jobs_banner() {
    use crate::model::{Link, Peek, Shared};
    let (mut ui, mut face, mut s) = (crate::ui::Ui::new(), crate::face::Face::new(3), Shared::new());
    s.link = Link::Online;
    let peek = |n, done| Some(Peek { n, done, name: "Add a search box".into() });
    let mut now = 1000u64;
    let mut go = |ui: &mut crate::ui::Ui, s: &Shared, ms: u64, finger: Option<(u16, u16)>| {
        let mut said = (None, None);
        for _ in 0..ms / 16 {
            now += 16;
            let mut t = finger;
            let (words, tapped) = ui.peek(s, &mut face, now, &mut t);
            said = (words.or(said.0), tapped.or(said.1));
            let _ = ui.update(now, t, s);
        }
        (said.0, said.1, ui.peeking(s, now), face.peek.is_some())
    };
    assert_eq!(go(&mut ui, &s, 100, None), (None, None, None, false));
    // it needs you: till it's tapped, and the tap is told once
    s.peek = peek(5, false);
    assert_eq!(go(&mut ui, &s, 60_000, None), (None, None, Some(100), true));
    assert_eq!(go(&mut ui, &s, 64, Some((240, 120))).1, None, "not a tap on the eyes");
    go(&mut ui, &s, 1000, None);
    assert_eq!(go(&mut ui, &s, 160, Some((240, 390))).1, Some(5));
    assert_eq!(go(&mut ui, &s, 5000, None), (None, None, None, false), "it's gone, and the finger did nothing else");
    // done: ten seconds
    s.peek = peek(6, true);
    assert!(go(&mut ui, &s, 9000, None).2.is_some() && go(&mut ui, &s, 1500, None).2.is_none());
    // answered on the PC
    s.peek = peek(7, false);
    assert!(go(&mut ui, &s, 1000, None).2.is_some());
    s.peek = None;
    assert_eq!(go(&mut ui, &s, 100, None), (None, None, None, false));
    // in a meeting it waits
    (s.peek, s.meeting) = (peek(8, true), Some((0, 0)));
    assert_eq!(go(&mut ui, &s, 20_000, None), (None, None, None, false));
    s.meeting = None;
    assert!(go(&mut ui, &s, 1000, None).2.is_some());
}
