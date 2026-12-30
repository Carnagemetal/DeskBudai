//! Which of the scenes suits the Companions that are here, and where their windows go for it: only the sums. The bridge works
//! this out once for all of them (src/gather.rs there), and each window then finds its own way with `way`.

use super::{called, row, rows, scene};
use crate::group::Box4;
use crate::grp::{BEST, HERE, cl, ease, mix};

/// The three that are the face's own (upgrade.rs in the bot's code). After them come the themed ones, by their number
/// for `scene`.
pub const LEVEL_UP: u8 = 0;
pub const EVOLUTION: u8 = 1;
pub const POWER_UP: u8 = 2;
pub const OWN: u8 = 3;
pub const BUILT: &[u8] = &numbers::<{ OWN as usize + super::many() }>();
const fn numbers<const N: usize>() -> [u8; N] {
    let (mut l, mut i) = ([0; N], 0);
    while i < N {
        l[i] = i as u8;
        i += 1;
    }
    l
}
pub const NAMES: [&str; 3] = ["Level Up", "Evolution", "Power Up"];

pub fn name(n: u8) -> &'static str {
    NAMES.get(n as usize).copied().or_else(|| called(n.checked_sub(OWN)?)).unwrap_or("")
}

/// The section it's in on the app's page: the classics, the west, samurai, machines, games, then the later themes: the Hive
/// Ship, Machine From Tomorrow, the Long Road, the Winter Crown and Longship.
pub fn section(n: u8) -> u8 {
    match n {
        15..=17 => 1,
        13 | 14 => 2,
        11 | 12 | 18 => 3,
        19..=24 => 4,
        25..=27 => 5,
        28 | 29 => 6,
        30..=33 => 7,
        34..=37 => 8,
        38..=42 => 9,
        _ => 0,
    }
}

/// It can fill the chat box, over the messages: in one Companion's own, too.
pub fn fills_box(n: u8) -> bool {
    n.checked_sub(OWN).and_then(|n| scene(n, 1)).is_some_and(|s| super::theme::tale(s).is_some())
}

/// Those that only come for an animation, and aren't anyone's Companion: "guest1" and so on.
pub fn guest(i: usize) -> String {
    format!("guest{i}")
}
pub fn is_guest(id: &str) -> bool {
    guest_no(id).is_some()
}
pub fn guest_no(id: &str) -> Option<usize> {
    id.strip_prefix("guest")?.parse().ok().filter(|n| (1..=7).contains(n))
}

/// One Companion's window as it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Here {
    pub id: String,
    /// the black part's top left corner and how wide that is, in real pixels
    pub at: (i32, i32),
    pub side: i32,
    /// the size it's set to, and its screen's scale and room
    pub size: u16,
    pub dpi: u32,
    pub area: Box4,
    /// nothing is going on in it; and it may be moved about
    pub free: bool,
    pub may: bool,
    /// the chat box its group shares is open here, with nothing going on in it; or its own, that can be filled just now
    pub boxed: bool,
}
impl Here {
    fn mid(&self) -> (f32, f32) {
        (self.at.0 as f32 + self.side as f32 / 2.0, self.at.1 as f32 + self.side as f32 / 2.0)
    }
}

/// One of them in a scene: its window's corner, and its place in the layout.
#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    pub id: String,
    pub at: (i32, i32),
    pub cell: (i32, i32),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// in the order they're cast
    pub seats: Vec<Seat>,
    pub size: u16,
    pub side: i32,
    /// how they get there (see `way`), if any of them has to move
    pub way: u8,
    pub moves: bool,
    /// those that have no part in it stand by and watch, smaller: where, and the size and width of their windows
    pub aside: Vec<(String, (i32, i32))>,
    pub little: (u16, i32),
    /// it's played in the chat box that one has open, and nobody goes anywhere
    pub boxed: Option<String>,
}

/// The layout for this many of them, if this one can be played by that many.
fn layout(n: u8, many: usize) -> Option<Vec<(i32, i32)>> {
    match n {
        LEVEL_UP | POWER_UP if (1..=8).contains(&many) => Some(row(many).to_vec()),
        EVOLUTION if (1..=8).contains(&many) => Some(rows(many).to_vec()),
        n if n >= OWN => scene(n - OWN, many).filter(|s| (s.few..=s.many).contains(&many)).map(|s| (s.cells)(many).to_vec()),
        _ => None,
    }
}
/// It can be played by this many, if they may move.
pub fn suits(n: u8, many: usize) -> bool {
    layout(n, many).is_some()
}
/// The fewest it takes, and the most.
pub fn takes(n: u8) -> (usize, usize) {
    let l: Vec<usize> = (1..=8).filter(|m| suits(n, *m)).collect();
    (l.first().copied().unwrap_or(0), l.last().copied().unwrap_or(0))
}
/// How many take part in it when there are `here` of them and that's what's wanted (`Settings::wants`). `asked`: it's to be
/// played whatever happens; else none may do, with whoever is there.
pub fn number(n: u8, here: usize, wants: u8, asked: bool) -> Option<usize> {
    let ok = |m: &usize| suits(n, *m);
    match wants {
        // (one that can be played by one alone is as it should be)
        BEST if here == 1 && ok(&1) => Some(1),
        BEST => Some(n.checked_sub(OWN).and_then(|n| super::best(n)).unwrap_or(4)),
        HERE => (1..=here.min(8)).rev().find(ok).or_else(|| (here + 1..=8).find(ok).filter(|_| asked)),
        // (the nearest to it that it can be)
        k => (1..=8).filter(ok).min_by_key(|m| (m.abs_diff(k as usize), usize::MAX - m)),
    }
}
/// It can be played by a group as it stands: any shape will do for the ones that go from one to the next.
pub fn as_they_stand(n: u8, cells: &[(i32, i32)]) -> Option<Vec<usize>> {
    if n == LEVEL_UP || n == POWER_UP {
        return (1..=8).contains(&cells.len()).then(|| in_turn(cells));
    }
    let want = layout(n, cells.len())?;
    want.iter().map(|w| cells.iter().position(|c| c == w)).collect()
}
/// The order things go from window to window in: along the top, and back along the bottom, so it's never far.
fn in_turn(cells: &[(i32, i32)]) -> Vec<usize> {
    let low = cells.iter().map(|c| c.1).max().unwrap_or(0);
    let mut l: Vec<usize> = (0..cells.len()).collect();
    let two = cells.iter().any(|c| c.1 < low);
    l.sort_by_key(|i| (cells[*i].1, if two && cells[*i].1 == low { -cells[*i].0 } else { cells[*i].0 }));
    l
}

/// Room for the bar under them.
fn bar(side: i32, wide: i32) -> i32 {
    (super::bar_tall(wide as usize) * side as f32 / 250.0).ceil() as i32
}
/// Played where they are: a group (its cells, in the order of `here`). They only go up a little if there's no room for the
/// bar, if there is one. `lead` is the one whose size and place count.
pub fn stay(n: u8, here: &[Here], cells: &[(i32, i32)], lead: usize, with_bar: bool) -> Option<Plan> {
    let order = as_they_stand(n, cells)?;
    let l = here.get(lead).filter(|_| here.len() == cells.len())?;
    let (side, at) = (l.side, |c: (i32, i32)| (l.at.0 + (c.0 - cells[lead].0) * l.side, l.at.1 + (c.1 - cells[lead].1) * l.side));
    let foot = cells.iter().map(|c| at(*c).1 + side).max()? + if with_bar { bar(side, cells.iter().map(|c| c.0).max()? + 1) } else { 0 };
    let head = cells.iter().map(|c| at(*c).1).min()?;
    let up = (foot - l.area.3).min(head - l.area.1).max(0);
    let seats: Vec<Seat> = order.iter().map(|i| Seat { id: here[*i].id.clone(), at: (at(cells[*i]).0, at(cells[*i]).1 - up), cell: cells[*i] }).collect();
    let moves = up > 0 && l.may;
    if !moves {
        // (what doesn't fit is off the screen, as it would be for a window)
        return Some(Plan { seats: seats.into_iter().map(|s| Seat { at: (s.at.0, s.at.1 + up), ..s }).collect(), size: l.size, side, way: 0, moves: false, ..Default::default() });
    }
    Some(Plan { seats, size: l.size, side, way: 0, moves, ..Default::default() })
}

/// Those that are there stay where they are, and guests join on to them till there are `many`: if that makes the layout it
/// needs, and there's room on the screen. (`cells`: how they're joined, in the order of `here`.)
pub fn join_on(n: u8, here: &[Here], cells: &[(i32, i32)], lead: usize, many: usize, with_bar: bool) -> Option<Plan> {
    let l = here.get(lead).filter(|_| here.len() == cells.len() && many > here.len())?;
    let want = layout(n, many)?;
    let at = |c: (i32, i32)| (l.at.0 + (c.0 - cells[lead].0) * l.side, l.at.1 + (c.1 - cells[lead].1) * l.side);
    let foot = if with_bar { bar(l.side, want.iter().map(|c| c.0).max()? + 1) } else { 0 };
    let (low, a) = (want.iter().map(|c| c.1).max()?, l.area);
    // every way the layout can lie over them: the one that goes on to the right first, and as they're counted from the left
    let mut l2: Vec<(i32, i32)> = want.iter().map(|w| (w.0 - cells[0].0, w.1 - cells[0].1)).collect();
    l2.sort_by_key(|d| (d.0.abs() + d.1.abs(), d.1, d.0));
    let d = l2.into_iter().find(|d| {
        let on = |w: &(i32, i32)| at((w.0 - d.0, w.1 - d.1));
        cells.iter().all(|c| want.contains(&(c.0 + d.0, c.1 + d.1)))
            && want.iter().map(on).zip(&want).all(|(p, w)| p.0 >= a.0 && p.1 >= a.1 && p.0 + l.side <= a.2 && p.1 + l.side + if w.1 == low { foot } else { 0 } <= a.3)
    })?;
    let mut nth = 0;
    let seats = want.iter().map(|w| {
        let c = (w.0 - d.0, w.1 - d.1);
        let id = cells.iter().position(|x| *x == c).map_or_else(|| { nth += 1; guest(nth) }, |i| here[i].id.clone());
        Seat { id, at: at(c), cell: *w }
    }).collect();
    Some(Plan { seats, size: l.size, side: l.side, way: 0, moves: true, ..Default::default() })
}
/// Played in the chat box that `host` has: `who` are the ones on its shelf, in order. Those that aren't needed stay out of
/// it, but never that one.
pub fn in_box(n: u8, host: &str, who: &[String], many: usize) -> Option<Plan> {
    let mut on: Vec<String> = who.to_vec();
    while on.len() > many {
        on.remove(on.iter().rposition(|i| i != host)?);
    }
    on.extend((1..=many.saturating_sub(on.len())).map(guest));
    let seats = layout(n, many)?.into_iter().zip(on).map(|(cell, id)| Seat { id, at: super::inbox::seat(cell).0, cell }).collect();
    Some(Plan { seats, size: 200, side: super::inbox::seat((0, 0)).1, boxed: Some(host.into()), ..Default::default() })
}
/// So many more windows for `gather`: they come from the corner where the tray is.
pub fn guests(l: &Here, many: usize) -> impl Iterator<Item = Here> + '_ {
    // (as if from another screen, so that the middle is of those that are here)
    (1..=many).map(move |i| Here { id: guest(i), at: (l.area.2 - l.side, l.area.3 - l.side), area: (0, 0, 0, 0), ..l.clone() })
}
/// The rest of them stand by, smaller, clear of the others and of the bar: at the sides if there's room, else above or below.
pub fn stand_by(p: &mut Plan, l: &Here, rest: &[String]) -> bool {
    if rest.is_empty() {
        return true;
    }
    let (Some(x0), Some(y0), Some(x1), Some(y1)) = (p.seats.iter().map(|s| s.at.0).min(), p.seats.iter().map(|s| s.at.1).min(), p.seats.iter().map(|s| s.at.0 + p.side).max(), p.seats.iter().map(|s| s.at.1 + p.side).max()) else { return false };
    let cols = p.seats.iter().map(|s| s.cell.0).max().unwrap_or(0) + 1;
    let (a, foot) = (l.area, y1 + bar(p.side, cols));
    let size = (p.size as f32 * 0.6).round() as u16;
    let (s, gap) = (crate::skin::measures(size, l.dpi, false).0, p.side / 12);
    let step = s + gap;
    let side = |room: i32| (room / step).max(0) as usize;
    let (left, right) = (side(x0 - a.0), side(a.2 - x1));
    let many = rest.len();
    let places: Vec<(i32, i32)> = if left + right >= many {
        // one on each side in turn, beside the middle of them
        let y = (y0 + y1 - s) / 2;
        let (mut l, mut r) = (0, 0);
        (0..many).map(|i| {
            let go_left = if l >= left { false } else { r >= right || i % 2 == 0 };
            if go_left { l += 1; (x0 - step * l as i32, y) } else { r += 1; (x1 + gap + step * (r as i32 - 1), y) }
        }).collect()
    } else {
        let wide = many as i32 * step - gap;
        let y = if a.3 - foot >= step { foot + gap } else if y0 - a.1 >= step { y0 - step } else { return false };
        if wide > a.2 - a.0 {
            return false;
        }
        let x = ((x0 + x1 - wide) / 2).clamp(a.0, a.2 - wide);
        (0..many as i32).map(|i| (x + i * step, y)).collect()
    };
    p.aside = rest.iter().cloned().zip(places).collect();
    (p.little, p.moves) = ((size, s), true);
    true
}

/// How far apart two windows would have to go to be clear of each other.
fn over(a: (f32, f32), b: (f32, f32), side: f32) -> f32 {
    (side - (a.0 - b.0).abs()).min(side - (a.1 - b.1).abs()).max(0.0)
}
const WAYS: u8 = 7;
/// Where the middle of window `i` of `many` is, `k` of the time (0 to 1) from `from` to `to`.
pub fn way(way: u8, i: usize, many: usize, from: (f32, f32), to: (f32, f32), k: f32) -> (f32, f32) {
    let late = 0.35 / many.saturating_sub(1).max(1) as f32;
    let k = match way {
        // one after the other
        3 | 5 => cl((k - i as f32 * late) / 0.65),
        4 | 6 => cl((k - (many - 1 - i) as f32 * late) / 0.65),
        _ => cl(k),
    };
    // along and then up or down, or the other way about: round the corner, not into it and out again
    let (one, two) = (ease(k / 0.56), ease((k - 0.44) / 0.56));
    let (x, y) = match way {
        1 | 5 => (two, one),
        2 | 6 => (one, two),
        _ => (ease(k), ease(k)),
    };
    (mix(from.0, to.0, x), mix(from.1, to.1, y))
}
/// Every order of `n` things.
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    orders(n - 1).into_iter().flat_map(|o| (0..n).map(move |at| { let mut o = o.clone(); o.insert(at, n - 1); o })).collect()
}

/// Moved into the layout this one needs, where they are on the screen of `lead`. Whoever is nearest a place takes it, and they
/// go the way that keeps them clear of each other.
pub fn gather(n: u8, here: &[Here], lead: usize) -> Option<Plan> {
    let l = here.get(lead)?;
    let cells = layout(n, here.len())?;
    let (cols, rows) = (cells.iter().map(|c| c.0).max()? + 1, cells.iter().map(|c| c.1).max()? + 1);
    let a = l.area;
    let fits = |side: i32| cols * side <= a.2 - a.0 && rows * side + bar(side, cols) <= a.3 - a.1;
    // as big as that one, or as big as there's room for
    let (mut size, mut side) = (l.size, l.side);
    while !fits(side) {
        size = size.checked_sub(8).filter(|s| *s >= 160)?;
        side = crate::skin::measures(size, l.dpi, false).0;
    }
    // (anyone on another screen comes over, but the middle is of those that are on this one)
    let near: Vec<&Here> = here.iter().filter(|h| h.area == a).collect();
    let mid = |f: fn((f32, f32)) -> f32| near.iter().map(|h| f(h.mid())).sum::<f32>() / near.len().max(1) as f32;
    let (w, h) = (cols * side, rows * side);
    let x = ((mid(|p| p.0) - w as f32 / 2.0).round() as i32).clamp(a.0, a.2 - w);
    let y = ((mid(|p| p.1) - h as f32 / 2.0).round() as i32).clamp(a.1, a.3 - h - bar(side, cols));
    let from: Vec<(f32, f32)> = here.iter().map(Here::mid).collect();
    let s = side as f32;
    let to: Vec<(f32, f32)> = cells.iter().map(|c| ((x + c.0 * side) as f32 + s / 2.0, (y + c.1 * side) as f32 + s / 2.0)).collect();
    let many = here.len();
    let all = if many <= 4 { orders(many) } else {
        // (with more it's from left to right, the higher ones on top)
        let mut o: Vec<usize> = (0..many).collect();
        o.sort_by(|a, b| from[*a].1.total_cmp(&from[*b].1));
        let top = cells.iter().filter(|c| c.1 == 0).count();
        o[..top].sort_by(|a, b| from[*a].0.total_cmp(&from[*b].0));
        o[top..].sort_by(|a, b| from[*a].0.total_cmp(&from[*b].0));
        vec![o]
    };
    let mut best: Option<(f32, Vec<usize>, u8)> = None;
    for o in &all {
        let far: f32 = o.iter().zip(&to).map(|(i, t)| (from[*i].0 - t.0).hypot(from[*i].1 - t.1)).sum();
        for w in 0..WAYS {
            // (those that start on top of each other can't help it at first)
            let mut cost = far + w as f32 * 0.02 * s;
            for j in 1..24 {
                let at: Vec<_> = o.iter().enumerate().map(|(i, h)| way(w, i, many, from[*h], to[i], j as f32 / 24.0)).collect();
                for b in 0..many {
                    for c in 0..b {
                        cost += 1.5 * (over(at[b], at[c], s) - 0.03 * s).max(0.0);
                    }
                }
            }
            if best.as_ref().is_none_or(|b| cost < b.0) {
                best = Some((cost, o.clone(), w));
            }
        }
    }
    let (_, order, way) = best?;
    // they're there already
    let there = order.iter().zip(&to).all(|(i, t)| here[*i].side == side && (from[*i].0 - t.0).abs() < 2.0 && (from[*i].1 - t.1).abs() < 2.0);
    let seats = order.iter().zip(&cells).map(|(i, c)| Seat { id: here[*i].id.clone(), at: if there { here[*i].at } else { (x + c.0 * side, y + c.1 * side) }, cell: *c }).collect();
    Some(Plan { seats, size, side, way: if there { 0 } else { way }, moves: !there, ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    const AREA: Box4 = (0, 0, 1920, 1040);
    fn at(l: &[(i32, i32)], size: u16) -> Vec<Here> {
        let side = crate::skin::measures(size, 96, true).0;
        l.iter().enumerate().map(|(i, p)| Here { id: format!("desk{i}"), at: *p, side, size, dpi: 96, area: AREA, free: true, may: true, boxed: false }).collect()
    }
    /// How far any two windows are ever over each other, and whether they all stay on the screen.
    fn worst(p: &Plan, here: &[Here]) -> (f32, bool) {
        let s = p.side as f32;
        let mid = |a: (i32, i32), s: f32| (a.0 as f32 + s / 2.0, a.1 as f32 + s / 2.0);
        let (mut most, mut on) = (0.0f32, true);
        for j in 0..=200 {
            let l: Vec<_> = p.seats.iter().enumerate().map(|(i, t)| {
                let h = here.iter().find(|h| h.id == t.id).unwrap();
                way(p.way, i, p.seats.len(), mid(h.at, h.side as f32), mid(t.at, s), j as f32 / 200.0)
            }).collect();
            on &= l.iter().all(|m| m.0 - s / 2.0 >= -1.0 && m.1 - s / 2.0 >= -1.0 && m.0 + s / 2.0 <= AREA.2 as f32 + 1.0 && m.1 + s / 2.0 <= AREA.3 as f32 + 1.0);
            for a in 0..l.len() {
                for b in 0..a {
                    most = most.max(over(l[a], l[b], s));
                }
            }
        }
        (most, on)
    }
    #[test]
    fn upd_into_place() {
        let s = crate::skin::measures(280, 96, true).0;
        let row: Vec<_> = (0..4).map(|i| (300 + i * s, 380)).collect();
        let square = vec![(600, 200), (600 + s, 200), (600, 200 + s), (600 + s, 200 + s)];
        // from a row to a square, back again, and from all over
        for (n, from, most) in [(9u8, &row, 0.05), (10, &square, 0.05), (3, &vec![(40, 60), (420, 640), (900, 90), (1500, 600)], 0.05), (1, &vec![(1500, 60), (30, 640), (1100, 700), (90, 90)], 0.05)] {
            let here = at(from, 280);
            let p = gather(n, &here, 0).unwrap();
            let (o, on) = worst(&p, &here);
            assert!(p.moves && on && o <= most * s as f32, "{}: over by {o}, on the screen: {on}, way {}", name(n), p.way);
            let foot = p.seats.iter().map(|x| x.at.1 + s).max().unwrap() + bar(s, 2);
            assert!(foot <= AREA.3);
            let mut who: Vec<_> = p.seats.iter().map(|x| x.id.clone()).collect();
            who.sort();
            assert_eq!(who, ["desk0", "desk1", "desk2", "desk3"]);
        }
        // already as it needs them: nobody moves
        for (n, l) in [(3u8, &row), (9, &square), (1, &square), (0, &row)] {
            let here = at(l, 280);
            let p = gather(n, &here, 0).unwrap();
            assert!(!p.moves && p.seats.iter().zip(&here).all(|(s, h)| s.at == h.at && s.id == h.id), "{}: {p:?}", name(n));
        }
    }
    /// Many places, sizes and numbers of them: always on the screen, never one hidden behind another when they've arrived.
    #[test]
    fn upd_anywhere() {
        let mut p = crate::grp::Picker::new(77);
        let mut tight = 0;
        for i in 0..300 {
            let size = [200u16, 280, 360, 480][i % 4];
            let s = crate::skin::measures(size, 96, true).0;
            let many = 2 + p.roll(7) as usize;
            let l: Vec<_> = (0..many).map(|_| (p.roll((1920 - s) as u32) as i32, p.roll((1040 - s) as u32) as i32)).collect();
            let here = at(&l, size);
            for n in BUILT.iter().copied() {
                let Some(q) = gather(n, &here, 0) else {
                    assert!(!suits(n, many) || size == 480 || many > 6, "{} with {many} at {size}", name(n));
                    continue;
                };
                assert_eq!(q.seats.len(), many);
                for a in &q.seats {
                    assert!(a.at.0 >= 0 && a.at.1 >= 0 && a.at.0 + q.side <= 1920 && a.at.1 + q.side <= 1040, "{q:?}");
                    assert!(q.seats.iter().filter(|b| (a.at.0 - b.at.0).abs() < q.side && (a.at.1 - b.at.1).abs() < q.side).count() == 1);
                }
                tight += usize::from(q.size < size);
            }
        }
        assert!(tight > 0, "big ones get smaller to fit");
    }
    #[test]
    fn upd_where_they_are() {
        let s = crate::skin::measures(280, 96, true).0;
        // one on top of the second of three: only those that go from one to the next will do
        let cells = [(1, 0), (0, 1), (1, 1), (2, 1)];
        let here = at(&cells.map(|c| (300 + c.0 * s, 300 + c.1 * s)), 280);
        let can: Vec<u8> = BUILT.iter().copied().filter(|n| stay(*n, &here, &cells, 1, true).is_some()).collect();
        assert_eq!(can, [LEVEL_UP, POWER_UP]);
        let p = stay(LEVEL_UP, &here, &cells, 1, true).unwrap();
        assert!(!p.moves);
        // each is beside the one before, and the last is on the bottom row
        assert_eq!(p.seats.iter().map(|s| s.cell).collect::<Vec<_>>(), [(1, 0), (2, 1), (1, 1), (0, 1)]);
        // at the foot of the screen they go up for the bar, unless they mayn't move
        let mut low = at(&[(300, 1040 - s), (300 + s, 1040 - s)], 280);
        let p = stay(LEVEL_UP, &low, &[(0, 0), (1, 0)], 0, true).unwrap();
        assert!(p.moves && p.seats[0].at.1 + s + bar(s, 2) == 1040);
        low[0].may = false;
        assert!(!stay(LEVEL_UP, &low, &[(0, 0), (1, 0)], 0, true).unwrap().moves);
        assert_eq!((takes(0), takes(1), takes(5), takes(7), takes(3)), ((1, 8), (1, 8), (2, 8), (2, 8), (2, 8)));
        assert!(BUILT.len() == 43 && BUILT.iter().all(|n| section(*n) < 10 && fills_box(*n) == (*n >= 25)) && BUILT.iter().all(|n| !name(*n).is_empty()));
        // Level Up, Evolution, Power Up and the ones in theme/ are for one on its own, too
        assert!(BUILT.iter().all(|n| suits(*n, 1) == (*n < 3 || *n >= 11)));
    }
}
