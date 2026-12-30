//! What a change to a file comes to, line by line, for the Allow card and Show Changes.

use serde_json::{Value, json};

/// How many lines are shown round each change.
const ROUND: usize = 2;

/// The fewest lines out and in that make `y` of `x` (Myers' way). None: they've so little in common that it isn't worth it.
fn steps<'a>(x: &[&'a str], y: &[&'a str]) -> Option<Vec<(char, &'a str)>> {
    const MOST: usize = 1500;
    let (n, m) = (x.len() as isize, y.len() as isize);
    // how far each diagonal gets with `d` changes, for every `d` so far: it's walked back through at the end
    let mut far: Vec<Vec<isize>> = vec![];
    let get = |v: &Vec<isize>, d: isize, k: isize| if k.abs() > d { -1 } else { v[(k + d) as usize] };
    // from the diagonal above (a line added) or the one below (one taken out)
    let come = |v: &Vec<isize>, d: isize, k: isize| (get(v, d - 1, k + 1), match get(v, d - 1, k - 1) { -1 => -1, i => i + 1 });
    'found: {
        for d in 0..=(n + m).min(MOST as isize) {
            let mut v = vec![-1; 2 * d as usize + 1];
            for k in (-d..=d).step_by(2) {
                let mut i = match far.last() {
                    None => 0,
                    Some(p) => { let (a, b) = come(p, d, k); a.max(b) }
                };
                while i >= 0 && i < n && i - k < m && i - k >= 0 && x[i as usize] == y[(i - k) as usize] {
                    i += 1;
                }
                // (off the edge: this diagonal is no use)
                v[(k + d) as usize] = if i > n || i - k > m || i < k { -1 } else { i };
                if i == n && i - k == m {
                    far.push(v);
                    break 'found;
                }
            }
            far.push(v);
        }
        return None;
    }
    let (mut i, mut j, mut out) = (n, m, vec![]);
    for d in (0..far.len() as isize).rev() {
        let k = i - j;
        let (down, right) = if d == 0 { (0, 0) } else { come(&far[d as usize - 1], d, k) };
        let from = if d == 0 { 0 } else { down.max(right) };
        while i > from {
            (i, j) = (i - 1, j - 1);
            out.push((' ', x[i as usize]));
        }
        if d > 0 {
            if down >= right {
                j -= 1;
                out.push(('+', y[j as usize]));
            } else {
                i -= 1;
                out.push(('-', x[i as usize]));
            }
        }
    }
    out.reverse();
    Some(out)
}

/// The lines of a change: ("+" new, "-" taken out, " " as it was, "~" some lines left out here), with how many were added and
/// taken out. Characters that can't be seen are shown as "?".
pub fn of(old: &str, new: &str) -> (Vec<(char, String)>, usize, usize) {
    let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a[same..].iter().rev().zip(b[same..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (x, y) = (&a[same..a.len() - end], &b[same..b.len() - end]);
    let mut l: Vec<(char, &str)> = a[..same].iter().map(|t| (' ', *t)).collect();
    match steps(x, y) {
        Some(m) => l.extend(m),
        None => {
            l.extend(x.iter().map(|t| ('-', *t)));
            l.extend(y.iter().map(|t| ('+', *t)));
        }
    }
    l.extend(a[a.len() - end..].iter().map(|t| (' ', *t)));
    let many = |c: char| l.iter().filter(|x| x.0 == c).count();
    let (add, gone) = (many('+'), many('-'));
    let mut near = vec![false; l.len()];
    for (i, _) in l.iter().enumerate().filter(|(_, x)| x.0 != ' ') {
        near[i.saturating_sub(ROUND)..(i + ROUND + 1).min(l.len())].fill(true);
    }
    let mut out: Vec<(char, String)> = vec![];
    for (i, (c, t)) in l.into_iter().enumerate() {
        if near[i] {
            out.push((c, crate::permit::seen(t)));
        } else if out.last().is_none_or(|x| x.0 != '~') {
            out.push(('~', String::new()));
        }
    }
    (out, add, gone)
}
pub fn shown(l: &[(char, String)]) -> Value {
    l.iter().map(|(c, t)| json!([c.to_string(), t])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_by_line() {
        let old = "1\n2\n3\n4\n5\n6\n7\n8\n9\n";
        let (l, add, gone) = of(old, "1\n2\n3\n4\nfive\n5b\n6\n7\n8\n9\nten\n");
        let t: Vec<String> = l.iter().map(|(c, t)| format!("{c}{t}")).collect();
        assert_eq!(t, ["~", " 3", " 4", "-5", "+five", "+5b", " 6", " 7", " 8", " 9", "+ten"]);
        assert_eq!((add, gone), (3, 1));
        assert_eq!(of("", "a\nb").0, [('+', "a".to_string()), ('+', "b".to_string())]);
        assert_eq!(of("a", "").0, [('-', "a".to_string())]);
        assert_eq!(of("same", "same").1, 0);
        assert_eq!(of("", "a\u{202e}b").0[0].1, "a?b");
        // two changes far apart stay two
        let big: String = (0..5000).map(|i| format!("{i}\n")).collect();
        let (l, add, gone) = of(&big, &big.replace("\n10\n", "\nten\n").replace("\n4000\n", "\n"));
        assert_eq!((add, gone), (1, 2));
        assert!(l.len() < 20);
        // whatever they are, the lines come to the old text and to the new one
        let mut r = 7u32;
        for n in 0..3000 {
            let mut some = |most: u32| -> Vec<&str> {
                (0..{ r = r.wrapping_mul(1103515245).wrapping_add(12345); (r >> 16) % most }).map(|_| { r = r.wrapping_mul(1103515245).wrapping_add(12345); ["a", "b", "c"][(r >> 16) as usize % 3] }).collect()
            };
            let (x, y) = (some(9), some(9));
            let l = steps(&x, &y).unwrap();
            let side = |c: char| l.iter().filter(|t| t.0 != c).map(|t| t.1).collect::<Vec<_>>();
            assert_eq!((side('+'), side('-')), (x.clone(), y.clone()), "{n}: {x:?} {y:?}");
            let mut both = vec![[0usize; 10]; 10];
            for (i, a) in x.iter().enumerate() {
                for (j, b) in y.iter().enumerate() {
                    both[i + 1][j + 1] = if a == b { both[i][j] + 1 } else { both[i][j + 1].max(both[i + 1][j]) };
                }
            }
            assert_eq!(l.iter().filter(|t| t.0 == ' ').count(), both[x.len()][y.len()], "{n}: {x:?} {y:?}");
        }
    }
}
