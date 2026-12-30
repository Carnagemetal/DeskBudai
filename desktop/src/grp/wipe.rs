//! What everyone's eyes do at New Chat and Clear, in the chat box they share: Hop Down, Big Breath and Lights Out, as the
//! single Companion has them in acts.rs, with all of them in it. The words, the wind, the switch and the dark are acts.rs's
//! own, by its clocks. Lengths are in the box's ordinary pixels.

use super::{Pose, STILL, Shelf, keys, ph, rnd, shelf, sm};
use crate::acts::{Brush, GUSTS, HIT, Piece, SWITCHED, UNSEEN, blown, falling, old_words, shaken, switch, thud, wind};
use crate::spring::Eyes;
use std::f32::consts::PI;
use tiny_skia::{PathBuilder, Transform};

/// Their numbers in `Part::Chat`.
pub const HOP: u8 = 7;
pub const BREATH: u8 = 8;
pub const LIGHTS: u8 = 9;

/// There's room for it, and enough of them.
pub fn fits(_: u8, s: &Shelf) -> bool {
    let l = places(s);
    l.len() > 1 && s.body.0 - under(&l) > 40.0 && s.body.1 - s.body.0 > 80.0
}
/// How long it takes, in seconds.
pub fn length(n: u8, _: &Shelf) -> f32 {
    match n {
        HOP => 6.0,
        BREATH => 6.0,
        LIGHTS => 4.35,
        _ => 0.0,
    }
}
/// How far the box is shaken: only by Hop Down's stamp.
pub fn jolt(n: u8, t: f32) -> (f32, f32) {
    (0.0, if n == HOP { shaken(t - STAMP) } else { 0.0 })
}
/// Everyone at that moment.
pub fn poses(n: u8, t: f32, s: &Shelf) -> Vec<Pose> {
    let l = places(s);
    (0..l.len()).map(|i| match n {
        HOP => hop(i, t, s, &l),
        BREATH => breath(i, t + 0.6, &l),
        LIGHTS => lights(i, t + LIT, s, &l),
        _ => STILL,
    }).collect()
}
/// All of it, over the box's picture without its eyes: the old words, what's thrown about, the dark and everyone's eyes.
pub fn paint(n: u8, b: &mut Brush, t: f32, s: &Shelf, pieces: &[Piece], looks: &[Eyes]) {
    let (l, sides, floor) = (places(s), (0.0, s.size.0), s.body.1 - 13.0);
    let left = length(n, s) - t;
    match n {
        HOP => {
            old_words(b, sides, s.body, left, pieces, |i, _, y| falling(i, t - STAMP + HIT, y, floor));
            for p in l.iter().filter(|_| (0.0..0.35).contains(&(t - STAMP))) {
                thud(b, (t - STAMP) / 0.35, p.half / PUFF, Transform::from_translate(p.x, p.y + p.tall).pre_scale(PUFF, PUFF));
            }
        }
        BREATH => {
            old_words(b, sides, s.body, left, pieces, |i, x, y| blown(i, t + 0.6 - behind(y, &l), x, y, upwind(x, y, &l)));
            for (i, p) in l.iter().enumerate() {
                for g in gusts(i, l.len()) {
                    wind(b, t + 0.6, (p.x + 8.0, p.y + p.tall), g);
                }
            }
        }
        LIGHTS => {
            old_words(b, sides, s.body, left, if t + LIT >= UNSEEN + 0.55 { &[] } else { pieces }, |_, _, _| Default::default());
            stage(b, s, &l, sm(t, 0.0, 0.45) * (1.0 - sm(t, 3.55, 4.1)));
            switch(b, t + LIT, sides, s.size.1, Transform::from_translate(l[who(s, &l)].x, s.body.0 - 4.0));
        }
        _ => {}
    }
    for (i, (p, look)) in poses(n, t, s).iter().zip(looks).enumerate() {
        shelf::pair(b, *look, p.eyes(&s.rest[i]), p, if i == s.picked { 1.0 } else { 0.8 });
    }
}

// ------------------------------------------------------------------------------- the places ---

/// Where a pair rests: its middle, half the room it takes up, its place in the rows, and how big it is next to the single
/// Companion's eyes.
#[derive(Clone, Copy)]
struct Place {
    x: f32,
    y: f32,
    half: f32,
    tall: f32,
    row: usize,
    col: usize,
    u: f32,
}
fn places(s: &Shelf) -> Vec<Place> {
    s.rest.iter().enumerate().map(|(i, e)| {
        let (x, y) = s.mid(i);
        let room = e.map(|e| {
            let ((sn, cs), a, b) = (e.rot.to_radians().sin_cos(), e.w / 2.0, e.h / 2.0);
            ((a * cs).hypot(b * sn), (a * sn).hypot(b * cs))
        });
        let far = (e[1].x - e[0].x).abs();
        Place { x, y, half: far / 2.0 + room[0].0.max(room[1].0), tall: room[0].1.max(room[1].1), row: i / s.row.max(1), col: i % s.row.max(1), u: far / 59.0 }
    }).collect()
}
/// The bottom of the shelf, with the line under the names.
fn under(l: &[Place]) -> f32 {
    l.iter().map(|p| p.y).fold(0.0, f32::max) + 49.5
}
/// The black between the shelf and the messages is cleared of its buttons.
fn stage(b: &mut Brush, s: &Shelf, l: &[Place], a: f32) {
    let all = tiny_skia::Rect::from_ltrb(1.5, under(l), s.size.0 - 1.5, s.body.0).map(PathBuilder::from_rect);
    b.fill(all, (0, 0, 0), a, Transform::identity());
}
// --------------------------------------------------------------------------------- the sums ---

fn bump(t: f32, a: f32, b: f32) -> f32 {
    (PI * ph(t, a, b)).sin().powi(2)
}
fn hold(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    keys(t, &[(a, 0.0), (b, 1.0), (c, 1.0), (d, 0.0)])
}
/// `f` evened out over `w` seconds either way, so nothing starts or stops with a jolt.
fn soft(t: f32, w: f32, f: impl Fn(f32) -> f32) -> f32 {
    let (sum, all) = (-6..=6).map(|j| (j as f32 / 7.0, (j as f32 / 7.0 * PI / 2.0).cos().powi(2))).fold((0.0, 0.0), |v, (j, k)| (v.0 + f(t + j * w) * k, v.1 + k));
    sum / all
}
/// How far through the air at `k` of the way: up by `arc` first, and down (or up) by `drop` in the end, as if thrown.
fn flight(k: f32, drop: f32, arc: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    let (up, dn) = ((arc - drop.min(0.0)).sqrt(), (arc + drop.max(0.0)).sqrt());
    let far = (up + dn) * k - up;
    far * far - up * up
}
/// Crouched before a jump at `a`, long in the air, and squashed as it lands at `b`: 1 is as low as it gets.
fn spring(t: f32, a: f32, b: f32, soft: f32) -> f32 {
    keys(t, &[(a - 0.24, 0.0), (a - 0.03, 0.55), (a + 0.12, -0.3), (b - 0.09, -0.3), (b + 0.05, soft), (b + 0.4, 0.0)])
}
/// The pose with its feet kept where they are as it's squashed.
fn squash(e: &mut Pose, q: f32, tall: f32) {
    (e.tall, e.wide) = (1.0 - 0.34 * q.max(0.0) - 0.16 * q.min(0.0), 1.0 + 0.14 * q.max(0.0) + 0.08 * q.min(0.0));
    e.y += tall * e.size * (1.0 - e.tall);
}

// -------------------------------------------------------------------------------- Hop Down ---

/// When they all stamp: the box shakes and the words let go on that very frame.
const STAMP: f32 = 2.15;
const AIR: f32 = 0.42; // in the air, on the first small hop
const PUFF: f32 = 0.5; // as big as the single one's

/// How high one can jump without leaving its own place on the shelf.
fn headroom(p: &Place) -> f32 {
    (27.0 - 1.1 * p.tall).clamp(4.0, 17.0)
}
/// A small hop each, one after another, then all of them jump and stamp together. Everyone stays in their own place.
fn hop(i: usize, t: f32, s: &Shelf, l: &[Place]) -> Pose {
    let (p, n, mut e) = (l[i], l.len(), STILL);
    let go = 0.3 + (0.7 / (n - 1) as f32).min(0.3) * i as f32;
    let high = headroom(&p);
    let feet = |t: f32| {
        // up together, and down like a stone
        let (up, dn) = (ph(t, STAMP - 0.45, STAMP - 0.15), ph(t, STAMP - 0.15, STAMP));
        flight((t - go) / AIR, 0.0, 0.6 * high) - high * if dn > 0.0 { 1.0 - dn.powi(3) } else { up * (2.0 - up) }
    };
    e.y = soft(t, if t > STAMP - 0.2 && t < STAMP + 0.1 { 0.012 } else { 0.04 }, feet);
    let stamp = keys(t, &[(STAMP - 0.75, 0.0), (STAMP - 0.48, 0.8), (STAMP - 0.34, -0.3), (STAMP - 0.04, -0.4), (STAMP + 0.04, 1.0), (STAMP + 0.2, 1.0), (STAMP + 0.8, 0.0)]);
    squash(&mut e, spring(t, go, go + AIR, 0.5) + stamp, p.tall);
    // down at the words, then at what they've done to them
    let mid = ((s.size.0 / 2.0 - p.x) / 120.0).tanh();
    let see = hold(t, STAMP + 0.75, STAMP + 1.15, STAMP + 2.35, STAMP + 2.85);
    e.look = (0.3 * mid * see, 0.6 * hold(t, go + AIR, go + AIR + 0.3, STAMP - 0.45, STAMP - 0.1) + 0.8 * see);
    let lag = 0.12 * rnd(5, i as u32);
    e.open = [1.0 - 0.9 * bump(t, STAMP + 0.62 + lag, STAMP + 0.94 + lag); 2];
    e
}

// ------------------------------------------------------------------------------ Big Breath ---

/// Which gusts come from one: at first one from each, and then a few more, steeper than the single one's.
fn gusts(i: usize, n: usize) -> impl Iterator<Item = (f32, f32, f32, f32)> {
    let many = if n < 5 || i % 2 == 0 { 2 } else { 1 };
    (0..many).map(move |k| {
        let (deg, _, size, solid) = GUSTS[(k + i) % 4];
        // the first from each comes at once
        let start = if k == 0 { GUSTS[0].1 + 0.12 * rnd(7, i as u32) } else { 2.35 + 0.6 * k as f32 + 0.35 * rnd(9, i as u32) };
        (deg + 12.0, start, size * 0.72, solid)
    })
}
/// The breath that takes a word comes from the shelf, up and to the right of it: they all blow the same way.
fn upwind(x: f32, y: f32, l: &[Place]) -> (f32, f32) {
    let top = under(l) - 27.0;
    (x + 0.3 * (y - top), top)
}
/// The shelf is further from the words than the single one's eyes are, so they go that much later: as the wind gets there.
fn behind(y: f32, l: &[Place]) -> f32 {
    0.35 + (y - under(l)).max(0.0) / 900.0
}
fn breath(i: usize, t: f32, l: &[Place]) -> Pose {
    let (p, mut e) = (l[i], STILL);
    let lag = 0.12 * rnd(3, i as u32);
    let fill = sm(t, 0.95 + lag, 2.2) * (1.0 - sm(t, 2.32, 2.6));
    let blow = sm(t, 2.32, 2.6) * (1.0 - sm(t, 4.9 + lag, 5.5 + lag));
    let q = blow * 0.6 - fill * 0.2;
    let shiver = (t * 50.0 + i as f32 * 1.7).sin() * 1.2 * blow * blow;
    (e.x, e.y) = ((7.0 * fill - 7.0 * blow + shiver) * p.u, (9.0 * blow - 10.0 * fill) * p.u);
    e.size = 1.0 + 0.16 * fill - 0.08 * blow;
    (e.wide, e.tall) = (1.0 + 0.22 * q, (1.0 - 0.25 * q) * (1.0 - 0.34 * blow));
    e.lean = 1.0 - 2.4 * blow;
    e.look = (0.12 * fill - 0.45 * blow, 0.6 * blow - 0.35 * fill);
    e
}

// ------------------------------------------------------------------------------ Lights Out ---

/// The single one's clock is this far on when it starts.
const LIT: f32 = 0.55;

/// Who sees to the switch: whoever is picked, or the one under them, with nobody in the way.
fn who(s: &Shelf, l: &[Place]) -> usize {
    let (last, col) = (l[l.len() - 1].row, l.get(s.picked).map_or(0, |p| p.col));
    (0..l.len()).filter(|i| l[*i].row == last).min_by_key(|i| l[*i].col.abs_diff(col)).unwrap_or(0)
}
fn lights(i: usize, t: f32, s: &Shelf, l: &[Place]) -> Pose {
    let (p, mut e, w) = (l[i], STILL, who(s, l));
    let (off, on) = SWITCHED;
    if i == w {
        let (go, back) = (off - 0.5, on + 0.4);
        // on the button, which is 7 tall and goes down 3
        let drop = s.body.0 - 11.0 - p.tall - p.y;
        let feet = |t: f32| {
            let there = if t > back { drop + flight((t - back) / 0.5, -drop, 9.0) } else { flight((t - go) / (off - go), drop, 13.0) };
            there + flight((t - on + 0.36) / 0.36, 0.0, 20.0)
        };
        e.y = soft(t, 0.04, feet) + 3.0 * (hold(t, off - 0.04, off, off + 0.28, off + 0.45) + hold(t, on - 0.04, on, on + 0.28, on + 0.45));
        let there = sm(t, go, off) * (1.0 - sm(t, back, back + 0.5));
        e.gap = 1.0 - 0.2 * there;
        squash(&mut e, spring(t, go, off, 0.7) + spring(t, on - 0.36, on, 0.7) + spring(t, back, back + 0.5, 0.3), p.tall);
        // it has a look round in the dark too
        e.look = (keys(t, &[(1.95, 0.0), (2.15, -0.7), (2.3, -0.7), (2.55, 0.7), (2.65, 0.7), (2.85, 0.0)]), 0.7 * hold(t, 0.65, 0.95, 1.5, 1.8));
        e.open = [1.0 - 0.9 * bump(t, off + 0.66, off + 0.96); 2];
        return e;
    }
    // the rest watch it go, and are surprised by the dark
    let (o, lag) = (l[w], 0.05 * (i % 3) as f32);
    let see = ((o.x - p.x) / 90.0).tanh();
    let watch = hold(t, 0.75 + lag, 1.15 + lag, off + 0.02, off + 0.2);
    let start = hold(t, off + 0.02 + lag, off + 0.2 + lag, 2.5 + lag, 2.95 + lag);
    let side = if (i + usize::from(i > w)) % 2 == 0 { 1.0 } else { -1.0 };
    let round = keys(t, &[(1.95 + lag, 0.0), (2.2 + lag, side), (2.4 + lag, side), (2.65 + lag, -side), (2.8 + lag, -side), (3.05 + lag, 0.0)]);
    e.look = (0.75 * see * watch + 0.6 * round, 0.7 * watch);
    (e.size, e.tall, e.lean) = (1.0 + 0.1 * start, 1.0 + 0.1 * start, 1.0 - 0.8 * start);
    e.y = -7.0 * p.u * bump(t, off + 0.02 + lag, off + 0.5 + lag);
    // dazzled as it comes back
    let blinks = bump(t, 2.3 + lag * 2.0, 2.6 + lag * 2.0).max(0.6 * hold(t, on + 0.02, on + 0.14, on + 0.36, on + 0.75));
    e.open = [1.0 - 0.9 * blinks; 2];
    e
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::Eye;
    use crate::chat::Chat;
    use crate::engine::Entry;
    use crate::team::Member;
    use tiny_skia::Pixmap;

    const FLOW: Eyes = Eyes { theme: 2, col: (246, 246, 248), upright: false };
    /// A shelf as the box has it, with this one picked.
    fn shelf(n: usize, wide: f32, picked: usize) -> Shelf {
        let room = wide - 36.0;
        let row = n.div_ceil(n.div_ceil((room / 60.0) as usize));
        let w = room / row as f32;
        let rest = (0..n).map(|i| {
            let (x, y) = (18.0 + ((i % row) as f32 + 0.5) * w, 91.0 + (i / row) as f32 * 84.0);
            let k = if i == picked { 96f32.min(w) / 67.0 } else { 1.0 };
            super::shelf::leaning(FLOW, [-1.0, 1.0].map(|s| Eye { x: x + s * 11.5 * k, y, w: 15.5 * k, h: 21.0 * k, rot: 0.0 }))
        }).collect();
        Shelf { rest, row, picked, size: (wide, 578.0), body: (if n > row { 284.0 } else { 200.0 }, 512.0), button: (38.0, 523.0) }
    }
    /// The room a pair takes up: left, top, right, bottom.
    fn room(e: &[Eye; 2]) -> [f32; 4] {
        let r = e.map(|e| {
            let ((s, c), a, b) = (e.rot.to_radians().sin_cos(), e.w / 2.0, e.h / 2.0);
            let (w, h) = ((a * c).hypot(b * s), (a * s).hypot(b * c));
            [e.x - w, e.y - h, e.x + w, e.y + h]
        });
        [r[0][0].min(r[1][0]), r[0][1].min(r[1][1]), r[0][2].max(r[1][2]), r[0][3].max(r[1][3])]
    }
    #[test]
    fn grp_wipe_smooth() {
        for (many, wide) in (2..=8).flat_map(|n| [360.0, 400.0, 480.0, 700.0].map(|w| (n, w))) {
            for (n, picked) in [HOP, BREATH, LIGHTS].into_iter().flat_map(|n| (0..many).map(move |p| (n, p))) {
                let s = shelf(many, wide, picked);
                let name = format!("{n}, {many} in {wide}, {picked}");
                assert!(fits(n, &s), "{name}");
                let long = length(n, &s);
                let (mut was, mut last): (Vec<Eye>, Vec<(f32, f32)>) = (vec![], vec![]);
                for f in 0..=(long * 60.0).ceil() as u32 {
                    let t = f as f32 / 60.0;
                    let l = poses(n, t, &s);
                    if f == 0 || t >= long {
                        assert!(l.iter().all(Pose::resting), "{name}: not at rest at {t}: {l:?}");
                    }
                    let now: Vec<[Eye; 2]> = l.iter().zip(&s.rest).map(|(p, e)| p.eyes(e)).collect();
                    let r: Vec<_> = now.iter().map(room).collect();
                    for (i, a) in r.iter().enumerate() {
                        assert!(a[0] > 2.0 && a[2] < wide - 2.0 && a[1] > 56.0 && a[3] < s.body.0 + 6.0 && (n != HOP || (a[1] - s.mid(i).1).abs().max(a[3] - s.mid(i).1) < 28.0), "{name}: {i} is out of its place at {t}: {a:?}");
                        for (j, b) in r.iter().enumerate().skip(i + 1) {
                            let apart = (a[0] - b[2]).max(b[0] - a[2]).max(a[1] - b[3]).max(b[1] - a[3]);
                            assert!(apart > -0.6, "{name}: {i} and {j} overlap by {} at {t}", -apart);
                        }
                    }
                    let now: Vec<Eye> = now.into_iter().flatten().collect();
                    let steps: Vec<_> = now.iter().zip(&was).map(|(a, b)| (a.x - b.x, a.y - b.y)).collect();
                    // (landing is a bump, and the stamp is meant to be)
                    let (far, jerk) = match n { HOP => (15.0, if (t - STAMP).abs() < 0.06 { 9.0 } else { 6.0 }), LIGHTS => (15.0, 6.0), _ => (3.0, 1.6) };
                    for (i, s) in steps.iter().enumerate() {
                        assert!(s.0.hypot(s.1) < far, "{name}: eye {i} jumps {s:?} at {t}");
                        if let Some(l) = last.get(i) {
                            assert!((s.0 - l.0).hypot(s.1 - l.1) < jerk, "{name}: eye {i} jerks {l:?} to {s:?} at {t}");
                        }
                        assert!((now[i].w - was[i].w).abs().max((now[i].h - was[i].h).abs()) < 7.0, "{name}: eye {i} snaps at {t}");
                    }
                    (was, last) = (now, steps);
                }
            }
        }
        assert!(jolt(HOP, STAMP).1 > 7.0 && jolt(HOP, STAMP - 0.01).1 == 0.0 && jolt(BREATH, STAMP).1 == 0.0);
    }

    // ---- the film: `GRPSHOTS=folder` writes its frames to film.rgba there (a pipe will do), `GRPSTILLS=folder` some moments
    const SIZE: (u32, u32) = (1080, 1440);
    /// The real box with this many in it, without their eyes, before and after it's cleared; and its words.
    struct Set {
        full: Pixmap,
        empty: Pixmap,
        pieces: Vec<Piece>,
        shelf: Shelf,
        looks: Vec<Eyes>,
    }
    fn set(many: usize, wide: u16, picked: usize) -> Set {
        let all = [("Buddy", -1), ("Pip", 0x8FB2FF), ("Sprout", 0x7BE3AD), ("Panel", 0xF5BC5D), ("Fern", 0xF59BC0), ("Otto", 0xC9A7FF), ("Tilly", 0x8FE0F0), ("Moss", 0xC5E07B)];
        let mut c = Chat::new((wide, 578));
        c.team = all[..many].iter().enumerate().map(|(i, (name, eye))| (Member { id: name.to_string(), name: name.to_string(), main: i == 0, eye: *eye, theme: 2, ai: "claude".into(), label: "Claude".into(), size: 280, edge: true, ..Default::default() }, i == picked)).collect();
        c.name = "Buddy".into();
        c.faces = vec![Pixmap::new(16, 16).unwrap(); many];
        let say = |you: &str, who: &str, text: &str, at: &str| Entry { you: Some(you.into()), who: Some(who.into()), text: Some(text.into()), at: at.into(), took: Some(1900), ..Default::default() };
        let log = [say("How do I keep basil alive?", all[picked].0, "Water it from below, twice a week.", "10:24"), say("Can it live on a windowsill?", all[0].0, "Yes. A bright one, away from draughts.", "10:26")];
        let mut shot = |log: &[Entry]| {
            let mut px = vec![];
            c.draw(log, &Pixmap::new(16, 16).unwrap(), "Ready", "Claude", 0, 192, &mut px);
            let (w, h) = c.window(192);
            let mut pm = Pixmap::new(w as u32, h as u32).unwrap();
            for (to, c) in pm.data_mut().chunks_exact_mut(4).zip(&px) {
                to.copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8]);
            }
            (pm, c.pieces())
        };
        let (empty, (full, pieces)) = (shot(&[]).0, shot(&log));
        let mut shelf = shelf(many, wide as f32, picked);
        shelf.body = (116.0 + c.taller(), 578.0 - c.foot());
        Set { full, empty, pieces, shelf, looks: c.team.iter().map(|m| m.0.eyes()).collect() }
    }
    /// The box at that moment: before and after it, with everyone at rest.
    fn moment(n: u8, t: f32, s: &Set) -> Pixmap {
        let long = length(n, &s.shelf);
        // (the real box is cleared under the old words straight away)
        let was = if t < 0.0 { &s.full } else { &s.empty };
        let mut pm = was.clone();
        let mut b = Brush::new(&mut pm, 2.0, 18.0, 18.0);
        if (0.0..long).contains(&t) {
            paint(n, &mut b, t, &s.shelf, &s.pieces, &s.looks);
        } else {
            for (i, l) in s.looks.iter().enumerate() {
                super::shelf::pair(&mut b, *l, s.shelf.rest[i], &STILL, if i == s.shelf.picked { 1.0 } else { 0.8 });
            }
        }
        // (kept in the box's round corners, as Chat::keep_in does)
        let mut mask = tiny_skia::Mask::new(pm.width(), pm.height()).unwrap();
        let inside = crate::gfx::rounded(39.0, 39.0, s.shelf.size.0 * 2.0 - 6.0, s.shelf.size.1 * 2.0 - 6.0, 37.0).unwrap();
        mask.fill_path(&inside, tiny_skia::FillRule::Winding, true, Transform::identity());
        for ((to, from), m) in pm.data_mut().chunks_exact_mut(4).zip(was.data().chunks_exact(4)).zip(mask.data()) {
            for (a, b) in to.iter_mut().zip(from) {
                *a = ((*a as u32 * *m as u32 + *b as u32 * (255 - *m as u32)) / 255) as u8;
            }
        }
        pm
    }
    const BEHIND: (u8, u8, u8) = (57, 63, 79);
    const SCENES: [(u8, &str, &str); 3] = [
        (HOP, "Hop Down", "They hop one after another, then all stamp together."),
        (BREATH, "Big Breath", "They all breathe in, and blow the words away."),
        (LIGHTS, "Lights Out", "One stamps on the switch. The rest weren't ready."),
    ];
    fn say(pm: &mut Pixmap, s: &str, bold: bool, size: f32, x: f32, y: f32, c: u8) {
        crate::gfx::words(&mut pm.as_mut(), s, bold, size, x, y, &crate::acts::solid((c, c, c), 1.0));
    }
    const NOTE: [&str; 2] = ["Drawn by the app’s own code, not filmed on Windows. Use At Your Own Risk: a hobby project,", "built largely with AI, with no warranty."];
    #[test]
    fn grp_wipe_film() {
        use std::io::Write;
        let id = Transform::identity();
        let put = |to: &mut Pixmap, pm: &Pixmap, x: i32, y: i32| to.draw_pixmap(x, y, pm.as_ref(), &Default::default(), id, None);
        let save = |dir: &str, name: &str, pm: &Pixmap| std::fs::write(format!("{dir}/{name}-{}x{}.rgba", pm.width(), pm.height()), pm.data()).unwrap();
        let sheet = |scenes: &[(u8, Set, Vec<f32>)], head: f32, foot: f32| {
            let (w, h) = (scenes[0].1.full.width() / 2, scenes[0].1.full.height() / 2);
            let across = scenes[0].2.len() as u32;
            let mut all = Pixmap::new(w * across + 40, scenes.len() as u32 * (h + head as u32) + 20 + foot as u32).unwrap();
            all.fill(tiny_skia::Color::from_rgba8(BEHIND.0, BEHIND.1, BEHIND.2, 255));
            for (r, (n, s, ts)) in scenes.iter().enumerate() {
                let y = 20 + r as u32 * (h + head as u32);
                if head > 0.0 {
                    let (_, name, what) = SCENES[*n as usize - 7];
                    say(&mut all, name, true, 30.0, 38.0, y as f32 + 34.0, 250);
                    say(&mut all, what, false, 20.0, 60.0 + crate::gfx::measure(name, true, 30.0), y as f32 + 34.0, 215);
                }
                for (i, t) in ts.iter().enumerate() {
                    let half = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
                    all.draw_pixmap(0, 0, moment(*n, *t, s).as_ref(), &half, Transform::from_row(0.5, 0.0, 0.0, 0.5, (20 + i as u32 * w) as f32, y as f32 + head), None);
                    say(&mut all, &format!("{t:.2} s"), false, 13.0, (20 + i as u32 * w) as f32 + w as f32 / 2.0 - 18.0, y as f32 + head + 14.0, 200);
                }
            }
            all
        };
        if let Ok(dir) = std::env::var("GRPSTILLS") {
            for (many, wide, picked) in [(4, 400, 2), (2, 400, 0), (8, 400, 1), (5, 700, 4), (3, 376, 1)] {
                for (n, _, _) in SCENES {
                    let s = set(many, wide, picked);
                    let long = length(n, &s.shelf);
                    let row = |r: usize| (n, set(many, wide, picked), (0..6).map(|i| (r * 6 + i) as f32 / 23.0 * (long - 0.02)).collect());
                    save(&dir, &format!("{n}-{many}"), &sheet(&[row(0), row(1), row(2), row(3)], 0.0, 0.0));
                }
            }
        }
        let Ok(dir) = std::env::var("GRPSHOTS") else { return };
        let team = || set(4, 400, 2);
        let mut board = sheet(&[(HOP, team(), vec![0.72, 2.24, 2.58, 3.9, 4.98]), (BREATH, team(), vec![1.56, 2.2, 2.6, 2.9, 3.3]), (LIGHTS, team(), vec![0.45, 0.8, 1.32, 2.07, 3.4])], 56.0, 40.0);
        let h = board.height() as f32;
        say(&mut board, &NOTE.join(" "), false, 17.0, 38.0, h - 20.0, 190);
        save(&dir, "storyboard", &board);
        let mut to = std::io::BufWriter::new(std::fs::File::create(format!("{dir}/film.rgba")).unwrap());
        let s = team();
        for (n, name, what) in SCENES {
            let mut back = Pixmap::new(SIZE.0, SIZE.1).unwrap();
            back.fill(tiny_skia::Color::from_rgba8(BEHIND.0, BEHIND.1, BEHIND.2, 255));
            say(&mut back, name, true, 44.0, 104.0, 84.0, 250);
            say(&mut back, what, false, 25.0, 104.0, 126.0, 215);
            say(&mut back, NOTE[0], false, 19.0, 104.0, 1384.0, 185);
            say(&mut back, NOTE[1], false, 19.0, 104.0, 1410.0, 185);
            let long = length(n, &s.shelf);
            for f in -60..(long * 60.0) as i32 + 60 {
                let t = f as f32 / 60.0;
                let mut all = back.clone();
                put(&mut all, &moment(n, t, &s), 104, 134 + (jolt(n, t).1 * 2.0).round() as i32);
                to.write_all(all.data()).unwrap();
            }
        }
    }
}
