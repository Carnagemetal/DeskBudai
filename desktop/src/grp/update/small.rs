//! For the scenes that are drawn small, 80 squares to a window (the size of the app's own pixel art), and blown up. Places
//! are in those squares, across the whole group; only this window's 80 are kept.

use super::pen::{C, Pen, rgb};
use tiny_skia::Pixmap;

/// Squares come and go in a pattern, not by fading.
const BAY: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
/// How far the pattern has got at this square, 0 to 1.
pub fn bay(i: i32, j: i32) -> f32 {
    (BAY[(j.rem_euclid(4) * 4 + i.rem_euclid(4)) as usize] as f32 + 0.5) / 16.0
}
pub const SIDE: i32 = 80;

pub struct Small {
    pm: Pixmap,
    left: i32,
}
impl Small {
    /// For the window in column `c`.
    pub fn new(c: usize) -> Option<Small> {
        Some(Small { pm: Pixmap::new(SIDE as u32, SIDE as u32)?, left: c as i32 * SIDE })
    }
    /// The squares across that this one keeps.
    pub fn across(&self) -> std::ops::Range<i32> {
        self.left..self.left + SIDE
    }
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: Option<C>) {
        let x = x - self.left;
        let (x0, x1, y0, y1) = (x.max(0), (x + w).min(SIDE), y.max(0), (y + h).min(SIDE));
        let to = c.map_or([0; 4], |c| [rgb(c).0, rgb(c).1, rgb(c).2, 255]);
        let d = self.pm.data_mut();
        for y in y0..y1 {
            for x in x0..x1 {
                let n = ((y * SIDE + x) * 4) as usize;
                d[n..n + 4].copy_from_slice(&to);
            }
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: C) {
        self.fill(x.round() as i32, y.round() as i32, w.round() as i32, h.round() as i32, Some(c));
    }
    pub fn dot(&mut self, x: i32, y: i32, c: C) {
        self.fill(x, y, 1, 1, Some(c));
    }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: C) {
        let mut j = -r.ceil();
        while j <= r {
            let w = (r * r - j * j).max(0.0).sqrt();
            if w > 0.4 {
                self.fill((x - w).round() as i32, (y.round() + j) as i32, ((2.0 * w).round() as i32).max(1), 1, Some(c));
            }
            j += 1.0;
        }
    }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, c: C) {
        let n = ((r * 7.0).round() as i32).max(8);
        for i in 0..n {
            let (s, z) = (i as f32 / n as f32 * super::TAU).sin_cos();
            self.dot((x + z * r - 0.5).round() as i32, (y + s * r - 0.5).round() as i32, c);
        }
    }
    pub fn line(&mut self, (ax, ay): (f32, f32), (bx, by): (f32, f32), c: C, w: f32) {
        let n = (bx - ax).abs().max((by - ay).abs()).ceil().max(1.0);
        for i in 0..=n as i32 {
            let k = i as f32 / n;
            self.rect(ax + (bx - ax) * k - w / 2.0 + 0.5, ay + (by - ay) * k - w / 2.0 + 0.5, w, w, c);
        }
    }
    pub fn art(&mut self, rows: &[&str], pal: &[(char, C)], x: f32, y: f32, flip: bool) {
        for (j, r) in rows.iter().enumerate() {
            for i in 0..r.len() {
                let ch = r.as_bytes()[if flip { r.len() - 1 - i } else { i }] as char;
                if let Some(c) = pal.iter().find(|c| c.0 == ch) {
                    self.dot(x.round() as i32 + i as i32, y.round() as i32 + j as i32, c.1);
                }
            }
        }
    }
    pub fn spark(&mut self, x: f32, y: f32, s: f32, c: C) {
        self.rect(x, y - s, 1.0, 2.0 * s + 1.0, c);
        self.rect(x - s, y, 2.0 * s + 1.0, 1.0, c);
    }
    /// Leave only `k` of the squares.
    pub fn thin(&mut self, k: f32) {
        self.thin_from(k, 0);
    }
    /// The same from this row down.
    pub fn thin_from(&mut self, k: f32, top: i32) {
        if k >= 1.0 {
            return;
        }
        for j in top..SIDE {
            for i in self.across() {
                if bay(i, j) > k {
                    self.fill(i, j, 1, 1, None);
                }
            }
        }
    }
    /// Onto the window, whose corner is where the pen's nought is.
    pub fn show(&self, p: &mut Pen) {
        let (x, y, side) = (p.at.tx.round() as i32, p.at.ty.round() as i32, (p.at.sx * 250.0).round() as i32);
        let (w, h) = (p.pm.width() as i32, p.pm.height() as i32);
        let from = self.pm.data();
        let to = p.pm.data_mut();
        for py in y.max(0)..(y + side).min(h) {
            let j = (py - y) * SIDE / side;
            for px in x.max(0)..(x + side).min(w) {
                let n = ((j * SIDE + (px - x) * SIDE / side) * 4) as usize;
                if from[n + 3] > 0 {
                    let m = ((py * w + px) * 4) as usize;
                    to[m..m + 4].copy_from_slice(&from[n..n + 4]);
                }
            }
        }
    }
}
