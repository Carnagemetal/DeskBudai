//! The DeskBudai logo, drawn as shapes (docs/logo has it as pictures). It stays the same whatever the bot is called.
use tiny_skia::{FillRule, Path, PathBuilder, Pixmap, Transform};

use crate::{bubble::paint, gfx::rounded};

/// The lettering, from deskbudai-name.svg: its capitals stand from 15.8 down to 100, and it starts at 13.4.
const DESKBUD: &str = "M89.2 57.9Q89.2 70.2 83.7 79.8Q78.2 89.4 68.2 94.7Q58.2 100 45 100H13.4V15.8H45Q58.3 15.8 68.3 21Q78.2 26.3 83.7 35.9Q89.2 45.4 89.2 57.9ZM68.3 57.9Q68.3 46.2 61.8 39.8Q55.3 33.3 43.7 33.3H34V82.2H43.7Q55.3 82.2 61.8 75.9Q68.3 69.5 68.3 57.9ZM161.9 71.4H115.5Q116 77.7 119.5 81Q123.1 84.3 128.2 84.3Q135.9 84.3 138.9 77.8H160.7Q159.1 84.4 154.7 89.7Q150.3 95 143.7 98Q137.1 101 128.9 101Q119.1 101 111.4 96.8Q103.7 92.6 99.4 84.8Q95.1 77 95.1 66.5Q95.1 56.1 99.4 48.3Q103.6 40.5 111.3 36.3Q119 32.1 128.9 32.1Q138.7 32.1 146.2 36.2Q153.8 40.2 158 47.8Q162.3 55.4 162.3 65.4Q162.3 68.3 161.9 71.4ZM141.3 60Q141.3 54.8 137.7 51.6Q134.1 48.5 128.7 48.5Q123.5 48.5 120 51.5Q116.5 54.5 115.6 60ZM168 78H188.3Q188.6 81.5 191.5 83.7Q194.4 85.8 198.6 85.8Q202.4 85.8 204.5 84.3Q206.6 82.8 206.6 80.4Q206.6 77.6 203.6 76.2Q200.6 74.8 193.9 73.1Q186.7 71.4 181.9 69.6Q177.1 67.7 173.6 63.7Q170.2 59.7 170.2 52.8Q170.2 47.1 173.3 42.3Q176.5 37.6 182.7 34.8Q188.9 32.1 197.4 32.1Q210 32.1 217.3 38.3Q224.5 44.6 225.6 54.9H206.6Q206.2 51.4 203.6 49.4Q201 47.3 196.8 47.3Q193.2 47.3 191.3 48.7Q189.4 50.1 189.4 52.5Q189.4 55.4 192.4 56.8Q195.5 58.2 202 59.7Q209.4 61.6 214.1 63.5Q218.8 65.3 222.3 69.5Q225.8 73.6 226 80.6Q226 86.4 222.7 91.1Q219.4 95.7 213.2 98.3Q207 101 198.8 101Q190.1 101 183.2 98Q176.4 95 172.4 89.7Q168.5 84.5 168 78ZM278 100 257.6 71.9V100H237.1V11.2H257.6V60.3L277.9 33H303.2L275.3 66.6L303.4 100ZM376.9 77.1Q376.9 87.6 369.5 93.8Q362.2 100 349 100H309.7V15.8H347.6Q360.5 15.8 367.7 21.6Q375 27.5 375 37.6Q375 45 371.1 50Q367.2 54.9 360.7 56.8Q368 58.4 372.5 64.1Q376.9 69.8 376.9 77.1ZM330.2 49.8H343.7Q348.7 49.8 351.4 47.6Q354.1 45.4 354.1 41.1Q354.1 36.8 351.4 34.5Q348.7 32.2 343.7 32.2H330.2ZM356.2 74.3Q356.2 69.9 353.2 67.4Q350.3 64.8 345.1 64.8H330.2V83.4H345.4Q350.5 83.4 353.3 81.1Q356.2 78.8 356.2 74.3ZM453.4 33V100H432.9V90.9Q429.8 95.3 424.4 98Q419.1 100.7 412.6 100.7Q404.9 100.7 399.1 97.3Q393.2 93.9 389.9 87.4Q386.7 80.9 386.7 72.2V33H407.1V69.4Q407.1 76.1 410.6 79.8Q414.1 83.6 419.9 83.6Q425.9 83.6 429.4 79.8Q432.9 76.1 432.9 69.4V33ZM492.1 32.1Q498.7 32.1 504.2 34.8Q509.6 37.6 512.8 42.3V11.2H533.3V100H512.8V90.4Q509.9 95.2 504.5 98.1Q499.2 101 492.1 101Q483.8 101 477.1 96.7Q470.4 92.4 466.5 84.6Q462.6 76.7 462.6 66.4Q462.6 56.1 466.5 48.3Q470.4 40.5 477.1 36.3Q483.8 32.1 492.1 32.1ZM498.1 50Q492 50 487.7 54.3Q483.5 58.7 483.5 66.4Q483.5 74.1 487.7 78.6Q492 83.1 498.1 83.1Q504.2 83.1 508.5 78.6Q512.8 74.2 512.8 66.5Q512.8 58.8 508.5 54.4Q504.2 50 498.1 50Z";
const AI: &str = "M572.1 32.1Q579.2 32.1 584.5 35Q589.9 37.8 592.7 42.5V33H613.3V100H592.7V90.5Q589.7 95.2 584.4 98.1Q579.1 101 572 101Q563.8 101 557.1 96.7Q550.4 92.4 546.5 84.6Q542.6 76.7 542.6 66.4Q542.6 56.1 546.5 48.3Q550.4 40.5 557.1 36.3Q563.8 32.1 572.1 32.1ZM578.1 50Q572 50 567.7 54.3Q563.5 58.7 563.5 66.4Q563.5 74.1 567.7 78.6Q572 83.1 578.1 83.1Q584.2 83.1 588.5 78.6Q592.7 74.2 592.7 66.5Q592.7 58.8 588.5 54.4Q584.2 50 578.1 50ZM624.7 15Q624.7 10.2 628.1 7.1Q631.6 3.9 637 3.9Q642.2 3.9 645.7 7.1Q649.1 10.2 649.1 15Q649.1 19.7 645.7 22.9Q642.2 26.1 637 26.1Q631.6 26.1 628.1 22.9Q624.7 19.7 624.7 15ZM647.2 33V100H626.6V33Z";
const LEFT: f32 = 13.4;
const CAPS: f32 = 84.2;

/// The face: a violet rounded square, `s` across, with two leaning eyes.
pub fn face(pm: &mut Pixmap, x: f32, y: f32, s: f32) {
    if let Some(p) = rounded(x, y, s, s, s * 0.28) {
        pm.fill_path(&p, &paint(75, 47, 214, 255), FillRule::Winding, Transform::identity(), None);
    }
    eyes(pm, x, y, s, (255, 255, 255), false);
}
/// Only its eyes, in any colour.
pub fn eyes(pm: &mut Pixmap, x: f32, y: f32, s: f32, (r, g, b): (u8, u8, u8), upright: bool) {
    for (cx, turn) in [(0.3, 12.0), (0.7, 8.4)] {
        let turn = if upright { 0.0 } else { turn };
        if let Some(p) = rounded(-0.1 * s, -0.2 * s, 0.2 * s, 0.4 * s, 0.1 * s) {
            pm.fill_path(&p, &paint(r, g, b, 255), FillRule::Winding, Transform::from_translate(x + cx * s, y + 0.49 * s).pre_rotate(turn), None);
        }
    }
}

/// The name for dark backgrounds, with its baseline starting at (x, y) and capitals `caps` tall.
pub fn name(pm: &mut Pixmap, x: f32, y: f32, caps: f32) {
    let k = caps / CAPS;
    let to = Transform::from_translate(x - LEFT * k, y - 100.0 * k).pre_scale(k, k);
    for (d, c) in [(DESKBUD, paint(255, 255, 255, 255)), (AI, paint(185, 163, 255, 255))] {
        if let Some(p) = path(d) {
            pm.fill_path(&p, &c, FillRule::Winding, to, None);
        }
    }
}

/// An SVG path with the few commands the lettering uses: M, L, H, V, Q and Z, all absolute.
fn path(d: &str) -> Option<Path> {
    let mut b = PathBuilder::new();
    let (mut x, mut y) = (0.0, 0.0);
    for part in d.split_inclusive(|c: char| c.is_ascii_alphabetic()).collect::<Vec<_>>().windows(2) {
        let cmd = part[0].chars().last()?;
        let n: Vec<f32> = part[1].trim_end_matches(|c: char| c.is_ascii_alphabetic()).split([' ', ',']).filter_map(|v| v.parse().ok()).collect();
        match cmd {
            // more points after the first are lines (the leg of the k is one)
            'M' => for (i, p) in n.chunks_exact(2).enumerate() {
                (x, y) = (p[0], p[1]);
                if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
            },
            'L' => for p in n.chunks_exact(2) { (x, y) = (p[0], p[1]); b.line_to(x, y); },
            'H' => { x = *n.last()?; b.line_to(x, y); }
            'V' => { y = *n.last()?; b.line_to(x, y); }
            'Q' => for p in n.chunks_exact(4) { (x, y) = (p[2], p[3]); b.quad_to(p[0], p[1], x, y); },
            'Z' => b.close(),
            _ => return None,
        }
    }
    if d.ends_with('Z') { b.close(); }
    b.finish()
}

#[cfg(test)]
mod tests {
    #[test]
    fn lettering_is_whole() {
        let (a, b) = (super::path(super::DESKBUD).unwrap().bounds(), super::path(super::AI).unwrap().bounds());
        assert!((a.left() - super::LEFT).abs() < 0.1 && a.right() < b.left() + 1.0 && b.right() < 661.0, "{a:?} {b:?}");
        // every number in the lettering is used: one point for each pair, or one for each lone H or V
        for d in [super::DESKBUD, super::AI] {
            let given: usize = d.split(|c: char| c.is_ascii_alphabetic()).map(|n| n.split_whitespace().count().div_ceil(2)).sum();
            assert_eq!(super::path(d).unwrap().points().len(), given);
        }
        assert!(a.top() > 0.0 && b.top() > 0.0 && a.bottom() < 116.0 && b.bottom() < 116.0, "{a:?} {b:?}");
    }
}
