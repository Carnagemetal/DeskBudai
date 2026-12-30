//! `FILMS=folder` has what tools/theme-oracle/chat.js wrote: the films' own pictures. `FILM=T1,A3` for only those. It fails for
//! eyes in the wrong place, other sounds, or pictures that differ by more than `MOST` in a hundred (3); `OUT=folder` gets both
//! next to each other, and `SHOTS=folder` a sheet of every film as it is in a real box.

use super::stage::{Card, Look, Room, Show, draw};
use super::*;
use crate::spring::Eyes;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

const COLS: [(u8, u8, u8); 6] = [(0xF6, 0xF6, 0xF8), (0x7F, 0xE0, 0xA8), (0xF5, 0xBC, 0x5D), (0x94, 0xBE, 0xFF), (0xC6, 0xA6, 0xFF), (0xFF, 0x9E, 0x8C)];
fn look(i: usize) -> Look {
    Look { eyes: Eyes { theme: 2, col: COLS[i % 6], upright: false }, own: None }
}
/// As the films have them: `team` share the box, 0 for one on its own.
pub fn cx(team: usize, s: &Scene, t: f64, pressed: usize) -> Cx {
    let seat = |i: usize| 20.0 + 408.0 * (i as f64 + 0.5) / team as f64;
    let (home, seats) = if team == 0 { (Spot { x: 362.0, y: 62.0, s: 0.5 }, vec![]) } else { (Spot { x: seat(team - 1), y: 1.0, s: 0.4 }, (0..team - 1).map(|i| Spot { x: seat(i), y: 1.0, s: 0.32 }).collect()) };
    Cx { c: t, home, seats, team: team > 0, said: (s.sample)(), pressed: Some(pressed) }
}
fn chosen() -> impl Iterator<Item = (usize, &'static Scene)> {
    let only = std::env::var("FILM").unwrap_or_default();
    ALL.iter().enumerate().filter(move |s| only.is_empty() || only.split(',').any(|o| o == s.1.id))
}
fn pic_of(p: String) -> Pixmap {
    let d = std::fs::read(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let n = |i: usize| u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]);
    let mut pm = Pixmap::new(n(0), n(4)).unwrap();
    for (o, c) in pm.data_mut().chunks_exact_mut(4).zip(d[8..].chunks_exact(4)) {
        let k = |v: u8| (v as u32 * c[3] as u32 / 255) as u8;
        o.copy_from_slice(&[k(c[0]), k(c[1]), k(c[2]), c[3]]);
    }
    pm
}
fn cards(dir: &str, gh: f32) -> Vec<Option<Card>> {
    (0..4).map(|i| Some(Card { pm: pic_of(format!("{dir}/msg-{i}.pic")), x: 12.0, y: CHAT[i].y as f32 + gh })).collect()
}

#[test]
fn same_as_the_films() {
    let Ok(dir) = std::env::var("FILMS") else { return };
    let most: f64 = std::env::var("MOST").ok().and_then(|m| m.parse().ok()).unwrap_or(3.0);
    let bad = std::sync::Mutex::new(vec![]);
    let jobs: Vec<_> = chosen().flat_map(|s| (0..if s.1.when == When::Allow { 2 } else { 1 }).flat_map(move |b| [0, 2, 4, 6].map(|t| (s, t, b)))).collect();
    std::thread::scope(|sc| {
        for w in 0..4 {
            let (jobs, bad, dir) = (&jobs, &bad, &dir);
            sc.spawn(move || {
                for ((_, s), team, pressed) in jobs.iter().skip(w).step_by(4) {
                    let l = film(dir, s, *team, *pressed, most);
                    bad.lock().unwrap().extend(l);
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
fn film(dir: &str, s: &Scene, team: usize, pressed: usize, most: f64) -> Vec<String> {
    let mut bad = vec![];
    // (Allow or Deny has a film for each)
    let id = format!("{}{}", s.id, if pressed > 0 { "N" } else { "" });
    let base = format!("{dir}/{id}-{team}");
    let info: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{base}.json")).unwrap()).unwrap();
    let c0 = cx(team, s, 0.0, pressed);
    if ((s.len)(&c0) - info["len"].as_f64().unwrap()).abs() > 0.01 {
        bad.push(format!("{} {team}: {} long, not {}", id, (s.len)(&c0), info["len"]));
    }
    // ---- sounds
    let mut own: Vec<[f64; 6]> = (s.sounds)(&c0).iter().map(|b| [b.0, b.1, b.2, b.3, b.4, b.5 as u8 as f64]).collect();
    let mut theirs: Vec<[f64; 6]> = info["snd"].as_array().unwrap().iter().map(|e| std::array::from_fn(|i| if i < 5 { e[i].as_f64().unwrap() } else { match e[5].as_str().unwrap() { "sq" => 0.0, "sin" => 1.0, _ => 2.0 } })).collect();
    let by = |a: &[f64; 6], b: &[f64; 6]| (a[0].round(), a[1].round(), a[2].round(), a[5]).partial_cmp(&(b[0].round(), b[1].round(), b[2].round(), b[5])).unwrap();
    own.sort_by(by);
    theirs.sort_by(by);
    if own.len() != theirs.len() {
        bad.push(format!("{} {team}: {} sounds, not {}", id, own.len(), theirs.len()));
    }
    if let Some((a, b)) = own.iter().zip(&theirs).find(|(a, b)| (0..6).any(|i| (a[i] - b[i]).abs() > [2.0, 2.0, 2.0, 2.0, 0.006, 0.1][i])) {
        bad.push(format!("{} {team}: sound {a:?}, not {b:?}", id));
    }
    // ---- pictures
    let gh = if team > 0 { 99.0 } else { 0.0 };
    let room = Room { at: (0.0, 0.0), size: (448.0, 600.0 + gh), body: (124.0 + gh, 530.0 + gh), team: team > 0 };
    let looks: Vec<Look> = (0..6).map(look).collect();
    let cards = cards(dir, gh);
    let plain = pic_of(format!("{dir}/plain-{team}.pic"));
    for m in info["at"].as_array().unwrap() {
        let t = m["t"].as_f64().unwrap();
        let cx = cx(team, s, t, pressed);
        let mut eyes = |what: &str, a: &Actor, l: &serde_json::Value| {
            let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0);
            let none = l["e"]["none"].as_bool().unwrap_or(f(&l["e"]["none"]) > 0.0);
            let e = &a.e;
            let far = (a.x - f(&l["x"])).abs() > 0.6 || (a.y - f(&l["y"])).abs() > 0.6 || (a.s - f(&l["s"])).abs() > 0.004 || [("x", e.x), ("y", e.y), ("open", e.open), ("joy", e.joy), ("size", e.size), ("w", e.w), ("h", e.h), ("roll", e.roll), ("strain", e.strain)].iter().any(|(k, v)| (f(&l["e"][*k]) - v).abs() > 0.03);
            if none != e.none || !none && far {
                bad.push(format!("{} {team} at {t}: {what} ({:.1}, {:.1}, {:.3}) {e:?}, not {l}", id, a.x, a.y, a.s));
            }
        };
        eyes("the leader", &(s.actor)(t, &cx), &m["lead"]);
        let extras = s.extras.map(|f| f(t, &cx)).unwrap_or_default();
        extras.iter().zip(m["extras"].as_array().unwrap()).enumerate().for_each(|(i, (a, l))| eyes(&format!("extra {i}"), a, l));
        let mates = mates(t, &cx, s);
        mates.iter().zip(m["mates"].as_array().unwrap()).enumerate().for_each(|(i, (a, l))| eyes(&format!("other {i}"), a, l));
        if (extras.len(), mates.len()) != (m["extras"].as_array().unwrap().len(), m["mates"].as_array().unwrap().len()) {
            bad.push(format!("{} {team} at {t}: {} extras and {} others", id, extras.len(), mates.len()));
        }
        let mut pm = plain.clone();
        draw(&mut pm, &Show { scene: s, t, cx: &cx, room, looks: &looks, rest: None, cards: &cards, idle: &[] });
        let theirs = pic_of(format!("{base}-{t}.pic"));
        // (letters and edges aren't drawn the same way: boxes of 4 by 4 are compared)
        let (w, h) = (pm.width() as usize, pm.height() as usize);
        let mut off = 0.0;
        let sum = |p: &Pixmap, x: usize, y: usize, i: usize| (0..16).map(|n| p.data()[((y + n / 4) * w + x + n % 4) * 4 + i] as f64).sum::<f64>() / 16.0;
        for y in (0..h - 3).step_by(4) {
            for x in (0..w - 3).step_by(4) {
                let d = (0..3).map(|i| (sum(&pm, x, y, i) - sum(&theirs, x, y, i)).abs()).fold(0.0, f64::max);
                off += (d / 40.0).min(1.0) * f64::from(d > 14.0);
            }
        }
        let pc = off * 100.0 / (w * h / 16) as f64;
        if pc > most {
            bad.push(format!("{} {team} at {t}: {pc:.2}% differs", id));
        }
        if let Ok(out) = std::env::var("OUT") {
            let mut both = Pixmap::new(w as u32 * 2 + 8, h as u32).unwrap();
            both.draw_pixmap(0, 0, theirs.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            both.draw_pixmap(w as i32 + 8, 0, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            crate::grp::side::tests::png(&format!("{out}/{}-{team}-{t}.png", id), &both);
            println!("{} {team} {t}: {pc:.2}%", id);
        }
    }
    bad
}

// ------------------------------------------------------------------------- in a real box ---

/// Any box, any number of others, any words: nobody jumps at the start or the end, everything stays in the box, and an
/// announcement's words and buttons are there while it waits.
#[test]
fn fits_every_box() {
    let long = "The meeting about the new shelves has moved to the big room upstairs, please bring your own chair and a pencil";
    let jobs: Vec<_> = chosen().collect();
    let bad = std::sync::Mutex::new(vec![]);
    std::thread::scope(|sc| {
        for w in 0..4 {
            let (jobs, bad) = (&jobs, &bad);
            sc.spawn(move || {
                for (_, s) in jobs.iter().skip(w).step_by(4) {
                    let mut l = vec![];
                    for (n, (wide, body)) in [(400.0, 480.0), (300.0, 200.0), (620.0, 900.0)].into_iter().enumerate() {
                        for others in [0, 1, 3, 5] {
                            let said = match (n + others) % 3 {
                                0 => (s.sample)(),
                                1 => Said::new("REMINDER", long, &["Done", "In Ten Minutes", "Tomorrow"], true),
                                _ => Said::new("NEWS", "Hi", &[], false),
                            };
                            l.extend(one_box(s, wide, body, others, said));
                        }
                    }
                    l.truncate(6);
                    bad.lock().unwrap().extend(l);
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
fn one_box(s: &Scene, wide: f32, body: f32, others: usize, said: Said) -> Vec<String> {
    let mut bad = vec![];
    let team = others > 0;
    let head = if team { 206.0 } else { 116.0 };
    let room = Room { at: (10.0, 6.0), size: (wide, head + body + 70.0), body: (head, head + body), team };
    let seat = |i: usize| 24.0 + 400.0 * (i as f64 + 0.5) / (others + 1) as f64;
    let (home, seats) = if team { (Spot { x: seat(others), y: 0.0, s: 0.36 }, (0..others).map(|i| Spot { x: seat(i), y: 0.0, s: 0.31 }).collect()) } else { (Spot { x: 370.0, y: 60.0, s: 0.47 }, vec![]) };
    let mut cx = Cx { c: 0.0, home, seats, team, said: said.clone(), pressed: None };
    let what = format!("{} in {wide} by {body} with {others} others, {:?}", s.id, said.head);
    let len = (s.len)(&cx);
    for t in [0.0, len] {
        let a = (s.actor)(t, &cx);
        let e = a.e;
        if (a.x - home.x).abs() > 1.0 || (a.y - home.y).abs() > 1.0 || (a.s - home.s).abs() > 0.02 || e.x.abs() > 1.5 || e.y.abs() > 1.5 || (e.open - 1.0).abs() > 0.05 || e.joy > 0.05 || e.none || (e.size - 1.0).abs() > 0.02 || e.roll.abs() > 0.03 {
            bad.push(format!("{what}: the leader isn't at rest at {t}: {:.1} {:.1} {:.2} {e:?}", a.x, a.y, a.s));
        }
        for (i, h) in cx.seats.iter().enumerate() {
            match mates(t, &cx, s).iter().find(|a| a.who == Whose::Mate(i)) {
                Some(a) if (a.x - h.x).abs() < 2.0 && (a.y - h.y).abs() < 2.0 && (a.s - h.s).abs() < 0.02 && !a.e.none => {}
                Some(a) => bad.push(format!("{what}: other {i} isn't at rest at {t}: {:.1} {:.1} {:.2} {:?}", a.x, a.y, a.s, a.e)),
                None => bad.push(format!("{what}: other {i} isn't there at {t}")),
            }
        }
    }
    let looks: Vec<Look> = (0..6).map(look).collect();
    // (one message is taller than any place for it, one is missing)
    let cards: Vec<Option<Card>> = (0..4).map(|i| {
        let mut pm = Pixmap::new(200, if i == 1 { 300 } else { 40 })?;
        pm.fill(tiny_skia::Color::from_rgba8(200, 80, 80, 255));
        (i != 2).then_some(Card { pm, x: 12.0, y: head + 10.0 + i as f32 * 60.0 })
    }).collect();
    let blank = Pixmap::new(wide as u32 + 20, (head + body) as u32 + 82).unwrap();
    for i in 0..=24 {
        let t = len * i as f64 / 24.0;
        if s.wait.is_some_and(|w| t > w.1) && !said.btn.is_empty() {
            cx.pressed = Some(said.btn.len() - 1);
        }
        cx.c = t + 40.0;
        let mut pm = blank.clone();
        draw(&mut pm, &Show { scene: s, t, cx: &cx, room, looks: &looks, rest: None, cards: &cards, idle: &[] });
    }
    if let (true, Some((a, b))) = (s.when.is_news(), s.wait) {
        cx.pressed = None;
        for t in [a, (a + b) / 2.0, b] {
            cx.c = t + 7.0;
            let mut pm = blank.clone();
            let taps = draw(&mut pm, &Show { scene: s, t, cx: &cx, room, looks: &looks, rest: None, cards: &cards, idle: &[] });
            for i in 0..said.btn.len() {
                let Some((q, _)) = taps.iter().find(|q| q.1 == i) else {
                    bad.push(format!("{what}: no button {i} at {t}"));
                    continue;
                };
                if q[0] < 9.0 || q[1] < 6.0 || q[0] + q[2] > wide + 11.0 || q[1] + q[3] > head + body + 76.0 || q[2] < 18.0 {
                    bad.push(format!("{what}: button {i} at {t} is at {q:?}"));
                }
            }
        }
    }
    if s.when.is_news() && s.wait.is_none() {
        bad.push(format!("{what}: it never waits"));
    }
    bad
}

/// `SHOTS=folder`: a sheet of each, in a box as wide as it usually is with `N` others (2) and words of its own.
#[test]
fn sheets() {
    let (Ok(dir), Ok(oracle)) = (std::env::var("SHOTS"), std::env::var("FILMS")) else { return };
    let others: usize = std::env::var("N").ok().and_then(|n| n.parse().ok()).unwrap_or(2);
    for (_, s) in chosen() {
        let (w, h) = (400.0f32, 640.0f32);
        let (k, team) = (w / 448.0, others > 0);
        let head = if team { 206.0 } else { 116.0 };
        let mut cards = cards(&oracle, 0.0);
        for (i, c) in cards.iter_mut().flatten().enumerate() {
            let mut pm = Pixmap::new((c.pm.width() as f32 * k) as u32, (c.pm.height() as f32 * k) as u32).unwrap();
            let how = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
            pm.draw_pixmap(0, 0, c.pm.as_ref(), &how, Transform::from_scale(k, k), None);
            (c.pm, c.x, c.y) = (pm, 11.0, head + 60.0 + i as f32 * 78.0);
        }
        let seat = |i: usize| 24.0 + 400.0 * (i as f64 + 0.5) / (others + 1) as f64;
        let (home, seats) = if team { (Spot { x: seat(others), y: 0.0, s: 0.36 }, (0..others).map(|i| Spot { x: seat(i), y: 0.0, s: 0.31 }).collect()) } else { (Spot { x: 370.0, y: 60.0, s: 0.47 }, vec![]) };
        let said = std::env::var("SAY").map_or_else(|_| (s.sample)(), |t| Said { text: t, ..(s.sample)() });
        let mut cx = Cx { c: 0.0, home, seats, team, said, pressed: None };
        let len = (s.len)(&cx);
        let mut all = Pixmap::new((w as u32 + 8) * 6, (h as u32 + 8) * 2).unwrap();
        all.fill(tiny_skia::Color::from_rgba8(58, 65, 81, 255));
        for i in 0..12 {
            let t = len * (i as f64 + 0.35) / 11.7;
            if s.wait.is_some_and(|w| t > w.1) {
                cx.pressed = Some(0);
            }
            cx.c = t;
            let mut pm = Pixmap::new(w as u32, h as u32).unwrap();
            pm.fill(tiny_skia::Color::BLACK);
            draw(&mut pm, &Show { scene: s, t, cx: &cx, room: Room { at: (0.0, 0.0), size: (w, h), body: (head, h - 66.0), team }, looks: &(0..6).map(look).collect::<Vec<_>>(), rest: None, cards: &cards, idle: &[] });
            all.draw_pixmap((i % 6) * (w as i32 + 8), (i / 6) * (h as i32 + 8), pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        crate::grp::side::tests::png(&format!("{dir}/{}-{others}.png", s.id), &all);
    }
}
