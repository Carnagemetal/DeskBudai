//! Companions joined into one: which goes where, where another can join, and where their shared chat box comes out.
//! Only the sums: the bridge keeps who is joined to whom, and win.rs moves the windows.

/// One of them, and its place: columns from the left, and row 0 or 1 (never more than two high). The bottom row is always
/// full, so there's never a gap over the bar that's typed in.
pub type Cell = (String, i32, i32);
/// Left, top, right, bottom, in real pixels.
pub type Box4 = (i32, i32, i32, i32);

/// Close the gaps: nothing hangs over an empty place (it drops down), and there are no empty columns.
pub fn tidy(cells: &mut Vec<Cell>) {
    let floor = floor(cells);
    let mut cols: Vec<i32> = cells.iter().map(|c| c.1).collect();
    cols.sort_unstable();
    cols.dedup();
    let taken: Vec<(i32, i32)> = cells.iter().map(|c| (c.1, c.2)).collect();
    for c in cells.iter_mut() {
        if !taken.contains(&(c.1, floor)) {
            c.2 = floor;
        }
        c.1 = cols.iter().position(|x| *x == c.1).unwrap_or(0) as i32;
    }
    if let Some(top) = cells.iter().map(|c| c.2).min() {
        cells.iter_mut().for_each(|c| c.2 -= top);
    }
    cells.sort_by_key(|c| (c.2, c.1));
}
/// The bottom row.
pub fn floor(cells: &[Cell]) -> i32 {
    cells.iter().map(|c| c.2).max().unwrap_or(0)
}

/// The places another can join: at either end of the bottom row, on top of one with nothing over it, or under one that's alone.
pub fn free(cells: &[Cell]) -> Vec<(i32, i32)> {
    let Some(last) = cells.iter().map(|c| c.1).max() else { return vec![] };
    let low = floor(cells);
    let mut l = vec![(-1, low), (last + 1, low)];
    l.extend((0..=last).map(|c| (c, low - 1)).filter(|p| !cells.iter().any(|x| (x.1, x.2) == *p)));
    if cells.len() == 1 {
        l.push((0, 1));
    }
    l
}
/// Which sides of one at this place would touch another: left, top, right, bottom.
pub fn touches(cells: &[Cell], at: (i32, i32)) -> [bool; 4] {
    [(-1, 0), (0, -1), (1, 0), (0, 1)].map(|(dx, dy)| cells.iter().any(|c| (c.1, c.2) == (at.0 + dx, at.1 + dy)))
}

/// The group this one is in.
pub fn of<'a>(groups: &'a [Vec<Cell>], id: &str) -> Option<&'a Vec<Cell>> {
    groups.iter().find(|g| g.iter().any(|c| c.0 == id))
}
/// The one that has the shared chat box: the Main Companion if it's there, else the first.
pub fn host<'a>(cells: &'a [Cell], main: &str) -> &'a str {
    cells.iter().find(|c| c.0 == main).or(cells.first()).map_or("", |c| c.0.as_str())
}

/// `id` joins the one called `to` (and any it's joined to) at this place, counted as `free` does. False: it can't.
pub fn join(groups: &mut Vec<Vec<Cell>>, id: &str, to: &str, at: (i32, i32)) -> bool {
    if id == to || of(groups, id).is_some_and(|g| g.iter().any(|c| c.0 == to)) {
        return false;
    }
    let mut g = of(groups, to).cloned().unwrap_or_else(|| vec![(to.into(), 0, 0)]);
    if !free(&g).contains(&at) {
        return false;
    }
    leave(groups, id);
    groups.retain(|x| !x.iter().any(|c| c.0 == to));
    g.push((id.into(), at.0, at.1));
    tidy(&mut g);
    groups.push(g);
    true
}
/// `id` goes off on its own; one left by itself isn't a group. False: it wasn't in one.
pub fn leave(groups: &mut Vec<Vec<Cell>>, id: &str) -> bool {
    let was = of(groups, id).is_some();
    for g in groups.iter_mut() {
        g.retain(|c| c.0 != id);
        tidy(g);
    }
    groups.retain(|g| g.len() > 1);
    was
}

/// The one under `id` has just gone, so it comes down.
pub fn drops(was: &[Cell], now: &[Cell], id: &str) -> bool {
    let at = |l: &[Cell], id: &str| l.iter().find(|c| c.0 == id).map(|c| (c.1, c.2));
    let Some(me) = at(was, id).filter(|_| at(now, id).is_some()) else { return false };
    was.len() == now.len() + 1 && was.iter().any(|c| (c.1, c.2) == (me.0, me.1 + 1) && at(now, &c.0).is_none())
}

/// How near its place it has to be let go, in ordinary pixels.
pub const NEAR: f32 = 34.0;

/// Where a window at `me` would join: the groups (or single ones) as each one's top left corner in the desktop's pixels
/// and its cells, all squares `side` across, as `me` is too with its own size. The nearest free place within `near`: (which, place).
pub fn snap(me: (i32, i32, i32), others: &[((i32, i32), i32, Vec<Cell>)], near: f32) -> Option<(usize, (i32, i32))> {
    let mut best: Option<(f32, usize, (i32, i32))> = None;
    for (n, (at, side, cells)) in others.iter().enumerate() {
        let mut l: Vec<_> = free(cells).into_iter().map(|p| (p, p)).collect();
        // beside the top row there'd be nothing under it, so held there it goes in below, on the bottom row
        let (low, last) = (floor(cells), cells.iter().map(|c| c.1).max().unwrap_or(0));
        if low == 1 {
            l.extend([-1, last + 1].map(|c| ((c, 0), (c, 1))));
        }
        for (p, lands) in l {
            // (to the left or over the top, it's its own size that counts)
            let to = |at: i32, n: i32| if n < 0 { at + n * me.2 } else { at + n * side };
            let (dx, dy) = ((to(at.0, p.0) - me.0) as f32, (to(at.1, p.1) - me.1) as f32);
            let d = dx.hypot(dy);
            if d <= near && best.is_none_or(|b| d < b.0) {
                best = Some((d, n, lands));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// Where one goes when it's taken out of its group at a join: off to the side it was on, with a gap. `at` is where the one
/// that has the box is now and `side` how wide they all are; the rest close up round that one. `towards` is the way from the
/// join to the one that goes (left, top, right, bottom): if there's no room there it's the next best way.
pub fn apart(cells: &[Cell], id: &str, host: &str, at: (i32, i32), side: i32, towards: usize, gap: i32, area: Box4) -> Option<(i32, i32)> {
    let me = cells.iter().find(|c| c.0 == id)?;
    let was = cells.iter().find(|c| c.0 == host)?;
    let here = (at.0 + (me.1 - was.1) * side, at.1 + (me.2 - was.2) * side);
    let mut rest: Vec<Cell> = cells.iter().filter(|c| c.0 != id).cloned().collect();
    tidy(&mut rest);
    // (those left are placed from the one that has the box, or if that's what goes, from the next one's place)
    let from = rest.iter().find(|c| c.0 == host).or(rest.first())?;
    let its = cells.iter().find(|c| c.0 == from.0)?;
    let its = (at.0 + (its.1 - was.1) * side, at.1 + (its.2 - was.2) * side);
    let (left, top) = (its.0 - from.1 * side, its.1 - from.2 * side);
    let right = left + (rest.iter().map(|c| c.1).max()? + 1) * side;
    let low = top + (floor(&rest) + 1) * side;
    let ways = [(left - gap - side, here.1), (here.0, top - gap - side), (right + gap, here.1), (here.0, low + gap)];
    let fits = |p: &(i32, i32)| p.0 >= area.0 && p.1 >= area.1 && p.0 + side <= area.2 && p.1 + side <= area.3;
    let order = [towards, (towards + 2) % 4, 2, 0, 1, 3];
    let p = order.iter().map(|n| ways[*n]).find(fits).unwrap_or(ways[towards]);
    Some((p.0.min(area.2 - side).max(area.0), p.1.min(area.3 - side).max(area.1)))
}

/// Where the shared box goes: over the faces, growing out of the bottom of the group, or out of the top when there's no
/// room below. In the middle of the group, and on the screen. Its top left corner, and whether it grows down.
pub fn box_at(group: Box4, (w, h): (i32, i32), area: Box4) -> ((i32, i32), bool) {
    let x = ((group.0 + group.2 - w) / 2).min(area.2 - w).max(area.0);
    let down = group.1 + h <= area.3 || group.3 - h < area.1 && area.3 - group.1 >= group.3 - area.1;
    let y = if down { group.1 } else { group.3 - h };
    ((x, y.min(area.3 - h).max(area.1)), down)
}

/// Where the small one goes, as near `at` as leaves room on the screen for all it's joined to: `cell` is its own place and
/// `size` how many columns and rows there are, all `side` across. Its top left corner.
pub fn home(at: (i32, i32), cell: (i32, i32), size: (i32, i32), side: i32, area: Box4) -> (i32, i32) {
    let fit = |v: i32, n: i32, of: i32, from: i32, to: i32| v.min(to - (of - n) * side).max(from + n * side);
    (fit(at.0, cell.0, size.0, area.0, area.2), fit(at.1, cell.1, size.1, area.1, area.3))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn g(l: &[(&str, i32, i32)]) -> Vec<Cell> {
        l.iter().map(|c| (c.0.to_string(), c.1, c.2)).collect()
    }
    #[test]
    fn taken_apart() {
        let area = (0, 0, 1920, 1040);
        let row = g(&[("a", 0, 0), ("b", 1, 0), ("c", 2, 0)]);
        // the last one goes on to the right; the first, to the left
        assert_eq!(apart(&row, "c", "a", (300, 400), 100, 2, 48, area), Some((548, 400)));
        assert_eq!(apart(&row, "a", "b", (400, 400), 100, 0, 48, area), Some((252, 400)));
        // one from the middle clears the one that moves up into its place
        assert_eq!(apart(&row, "b", "a", (300, 400), 100, 2, 48, area), Some((548, 400)));
        // no room at that edge of the screen: the other side
        assert_eq!(apart(&row, "c", "a", (1600, 400), 100, 2, 48, area), Some((1452, 400)));
        // off the top of a pile, up or out to the side
        let pile = g(&[("b", 0, 0), ("a", 0, 1)]);
        assert_eq!(apart(&pile, "b", "a", (300, 400), 100, 1, 48, area), Some((300, 252)));
        assert_eq!(apart(&pile, "b", "a", (300, 100), 100, 1, 48, area), Some((300, 248)));
        assert_eq!(apart(&pile, "z", "a", (300, 100), 100, 1, 48, area), None);
    }
    #[test]
    fn what_was_under_it_leaves() {
        let pile = g(&[("b", 0, 0), ("a", 0, 1), ("c", 1, 1)]);
        // the one under "b" goes: it drops
        assert!(drops(&pile, &g(&[("b", 0, 1), ("c", 1, 1)]), "b"));
        // the others don't, and neither does "b" when somebody else goes, or when it's "b" itself
        assert!(!drops(&pile, &g(&[("b", 0, 1), ("c", 1, 1)]), "c"));
        assert!(!drops(&pile, &g(&[("b", 0, 0), ("a", 0, 1)]), "b"));
        assert!(!drops(&pile, &g(&[("a", 0, 0), ("c", 1, 0)]), "b"));
        assert!(!drops(&pile, &pile, "b"));
    }
    #[test]
    fn joins_and_splits() {
        let mut l = vec![];
        assert!(join(&mut l, "b", "a", (1, 0)));
        assert_eq!(l, [g(&[("a", 0, 0), ("b", 1, 0)])]);
        assert!(join(&mut l, "c", "b", (-1, 0)), "on the left of the whole group");
        assert_eq!(l, [g(&[("c", 0, 0), ("a", 1, 0), ("b", 2, 0)])]);
        assert!(!join(&mut l, "e", "a", (1, 1)), "nothing under a row");
        assert!(join(&mut l, "d", "a", (1, -1)));
        assert_eq!(l, [g(&[("d", 1, 0), ("c", 0, 1), ("a", 1, 1), ("b", 2, 1)])]);
        assert!(!join(&mut l, "e", "a", (1, 0)) && !join(&mut l, "e", "a", (0, -1)) && !join(&mut l, "e", "a", (-1, 0)) && !join(&mut l, "a", "a", (0, 0)) && !join(&mut l, "d", "a", (0, 0)), "taken, too high, hanging, itself, there already");
        assert_eq!((touches(&l[0], (0, 0)), touches(&l[0], (3, 1))), ([false, false, true, true], [true, false, false, false]), "in a corner both sides");
        // the one below goes: the one on top of it drops down into its place
        assert!(leave(&mut l, "a"));
        assert_eq!(l, [g(&[("c", 0, 0), ("d", 1, 0), ("b", 2, 0)])]);
        assert!(leave(&mut l, "d") && leave(&mut l, "c") && l.is_empty() && !leave(&mut l, "b"));
        assert!(join(&mut l, "a", "b", (0, 1)), "one that's alone: under it too");
        assert_eq!(l, [g(&[("b", 0, 0), ("a", 0, 1)])]);
        // from one group to another
        assert!(join(&mut l, "d", "c", (1, 0)) && join(&mut l, "a", "c", (0, -1)));
        assert_eq!(l, [g(&[("a", 0, 0), ("c", 0, 1), ("d", 1, 1)])]);
        // saved before the bottom row had to be flat
        let mut old = g(&[("a", 0, 0), ("b", 1, 0), ("c", 0, 1)]);
        tidy(&mut old);
        assert_eq!(old, g(&[("a", 0, 0), ("c", 0, 1), ("b", 1, 1)]));
        l.retain(|x| x[0].0 == "a");
        assert_eq!((host(&l[0], "a"), host(&l[0], "z")), ("a", "a"));
    }
    #[test]
    fn nearest_place() {
        let one = vec![((100, 100), 200, g(&[("a", 0, 0)]))];
        assert_eq!(snap((310, 92, 200), &one, 34.0), Some((0, (1, 0))));
        assert_eq!(snap((95, 310, 200), &one, 34.0), Some((0, (0, 1))));
        assert_eq!(snap((-95, 100, 200), &one, 34.0), Some((0, (-1, 0))));
        assert_eq!(snap((100, -90, 200), &one, 34.0), Some((0, (0, -1))));
        assert_eq!(snap((-25, 100, 120), &one, 34.0), Some((0, (-1, 0))), "a smaller one");
        assert_eq!(snap((340, 100, 200), &one, 34.0), None);
        // two side by side, with one on top of the first
        let three = vec![((100, 100), 200, g(&[("a", 0, 0), ("b", 0, 1), ("c", 1, 1)]))];
        assert_eq!(snap((310, 92, 200), &three, 34.0), Some((0, (1, 0))));
        assert_eq!(snap((-95, 100, 200), &three, 34.0), Some((0, (-1, 1))), "beside the top one: it lands on the bottom row");
        assert_eq!(snap((100, 500, 200), &three, 34.0), None, "nothing underneath");
    }
    #[test]
    fn where_it_goes_back_to() {
        let area = (0, 0, 1920, 1040);
        assert_eq!(home((1600, 700), (0, 0), (1, 1), 280, area), (1600, 700), "on its own, where it was");
        assert_eq!(home((1700, 900), (0, 0), (1, 1), 280, area), (1640, 760));
        // joined while its box was open at the edge of the screen: the others are on the screen too
        assert_eq!(home((1640, 700), (0, 0), (3, 1), 280, area), (1080, 700));
        assert_eq!(home((0, 0), (1, 1), (2, 2), 280, area), (280, 280));
    }
    #[test]
    fn where_the_box_goes() {
        let area = (0, 0, 1920, 1040);
        assert_eq!(box_at((100, 100, 700, 300), (600, 580), area), ((100, 100), true));
        assert_eq!(box_at((100, 800, 700, 1000), (600, 580), area), ((100, 420), false), "no room below");
        assert_eq!(box_at((0, 100, 200, 500), (400, 580), area), ((0, 100), true), "kept on the screen");
        assert_eq!(box_at((100, 200, 300, 400), (400, 900), area).0.1, 140, "too tall either way");
    }
}
