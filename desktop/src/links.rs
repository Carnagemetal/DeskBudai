//! Web addresses in an answer: shown as short words in another colour, and opened with a click.

use crate::bubble::{FONT, paint};
use crate::gfx::{measure, words};
use crate::skin::R;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Rect, Transform};

/// The words shown for a link, and where it goes.
pub type Link = (String, String);

/// A web address as something short: "bbc.co.uk/weather/2643743".
fn short(url: &str) -> String {
    let t = url.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").trim_end_matches('/');
    if t.chars().count() > 36 { t.chars().take(35).chain(['\u{2026}']).collect() } else { t.into() }
}

/// The text with its links as short words, and those links in order. A link's words never break over two lines.
pub fn find(t: &str) -> (String, Vec<Link>) {
    let mut links: Vec<Link> = vec![];
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    let whole = |u: &str| if u.starts_with("www.") { format!("https://{u}") } else { u.to_string() };
    let web = |u: &str| u.starts_with("https://") || u.starts_with("http://") || u.starts_with("www.");
    while !rest.is_empty() {
        // [words](address)
        if let Some(r) = rest.strip_prefix('[') {
            if let Some((name, after)) = r.split_once("](").filter(|(n, _)| !n.contains(['\n', '['])) {
                if let Some((url, after)) = after.split_once(')').filter(|(u, _)| web(u) && !u.contains(char::is_whitespace)) {
                    let name = name.replace("**", "").replace('`', "");
                    let name = if name.is_empty() || web(&name) || measure(&name, false, FONT) > 230.0 { short(url) } else { name.replace(' ', "\u{a0}") };
                    out.push_str(&name);
                    links.push((name, whole(url)));
                    rest = after;
                    continue;
                }
            }
        }
        let start = out.chars().last().is_none_or(|c| !c.is_alphanumeric());
        if start && web(rest) {
            let end = rest.find(|c: char| c.is_whitespace() || "<>\"`|".contains(c)).unwrap_or(rest.len());
            // what ends the sentence isn't part of the address
            let mut url = rest[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '*']);
            if url.ends_with(')') && !url.contains('(') {
                url = url.trim_end_matches([')', '.', ',']);
            }
            if url.len() > 11 && url.contains('.') {
                let name = short(url);
                out.push_str(&name);
                links.push((name, whole(url)));
                rest = &rest[url.len()..];
                continue;
            }
        }
        let c = rest.chars().next().unwrap_or(' ');
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    (out, links)
}

/// Draw a line of text with its links in their own colour. Gives where each one is, for clicks.
pub fn line(pm: &mut Pixmap, t: &str, links: &[Link], (x, base): (f32, f32), k: f32, ink: &Paint, height: f32) -> Vec<(R, String)> {
    let size = FONT * k;
    let blue = paint(178, 158, 255, 255);
    let (mut x, mut rest, mut at) = (x, t, vec![]);
    while let Some((i, l)) = links.iter().filter_map(|l| rest.find(&l.0).map(|i| (i, l))).min_by_key(|m| (m.0, usize::MAX - m.1.0.len())) {
        let (before, here) = (&rest[..i], &rest[i..i + l.0.len()]);
        words(&mut pm.as_mut(), before, false, size, x, base, ink);
        x += measure(before, false, size);
        let w = measure(here, false, size);
        words(&mut pm.as_mut(), here, false, size, x, base, &blue);
        if let Some(r) = Rect::from_xywh(x, base + 2.5 * k, w.max(1.0), k.max(1.0)) {
            pm.fill_path(&PathBuilder::from_rect(r), &blue, FillRule::Winding, Transform::identity(), None);
        }
        at.push((R { x, y: base - height * 0.75, w, h: height }, l.1.clone()));
        x += w;
        rest = &rest[i + l.0.len()..];
    }
    words(&mut pm.as_mut(), rest, false, size, x, base, ink);
    at
}

/// Open one, in the PC's own browser (the bridge does it, and checks that it's a web address).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn open(url: &str) {
    let mut m = String::from("{\"t\":\"desk_url\",\"url\":");
    crate::json::push_str_lit(&mut m, url);
    m.push('}');
    crate::net::send(crate::net::Cmd::Raw(m));
}
