//! The DeskBudai logo (a violet rounded square with two leaning eyes; docs/logo has it as pictures),
//! drawn in code and saved as a Windows
//! .ico for the desktop shortcut and the tray.

/// Coverage of a rounded rectangle at (x, y), all in the same units.
fn in_rrect(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> bool {
    if x < x0 || x > x1 || y < y0 || y > y1 {
        return false;
    }
    let cx = x.clamp(x0 + r, x1 - r);
    let cy = y.clamp(y0 + r, y1 - r);
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}

/// Coverage of a leaning eye: an upright pill `w` x `h` round (cx, cy), turned `deg` clockwise.
fn in_eye(x: f32, y: f32, cx: f32, cy: f32, w: f32, h: f32, deg: f32) -> bool {
    let (s, c) = deg.to_radians().sin_cos();
    let (dx, dy) = (x - cx, y - cy);
    let (u, v) = (dx * c + dy * s, -dx * s + dy * c);
    let v = (v.abs() - (h - w) / 2.0).max(0.0);
    u * u + v * v <= w * w / 4.0
}

/// One size of the icon as BGRA rows, top row first.
fn draw(n: usize) -> Vec<u8> {
    let mut px = vec![0u8; n * n * 4];
    let ss = 4; // 4 x 4 samples a pixel for smooth edges
    for py in 0..n {
        for pxx in 0..n {
            let (mut bg, mut eye) = (0u32, 0u32);
            for sy in 0..ss {
                for sx in 0..ss {
                    // in a 64-unit square
                    let x = (pxx as f32 + (sx as f32 + 0.5) / ss as f32) * 64.0 / n as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / ss as f32) * 64.0 / n as f32;
                    if in_rrect(x, y, 2.0, 2.0, 62.0, 62.0, 16.7) {
                        bg += 1;
                        if in_eye(x, y, 20.0, 31.3, 12.3, 24.7, 12.0) || in_eye(x, y, 44.0, 31.3, 12.3, 24.7, 8.4) {
                            eye += 1;
                        }
                    }
                }
            }
            let t = (ss * ss) as u32;
            let a = bg * 255 / t;
            let e = if bg > 0 { eye * 255 / bg } else { 0 };
            // white eyes on violet #4b2fd6
            let mix = |lo: u32, hi: u32| ((lo * (255 - e) + hi * e) / 255) as u8;
            let i = (py * n + pxx) * 4;
            px[i] = mix(0xd6, 0xff);
            px[i + 1] = mix(0x2f, 0xff);
            px[i + 2] = mix(0x4b, 0xff);
            px[i + 3] = a as u8;
        }
    }
    px
}

/// A .ico file with the icon at 16, 24, 32, 48 and 64 pixels.
pub fn ico() -> Vec<u8> {
    let sizes = [16usize, 24, 32, 48, 64];
    let mut images: Vec<Vec<u8>> = Vec::new();
    for &n in &sizes {
        let px = draw(n);
        let mut b = Vec::new();
        // BITMAPINFOHEADER: the height counts the colour rows and the mask rows
        b.extend_from_slice(&40u32.to_le_bytes());
        b.extend_from_slice(&(n as i32).to_le_bytes());
        b.extend_from_slice(&((n * 2) as i32).to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&32u16.to_le_bytes());
        b.extend_from_slice(&[0u8; 24]);
        // pixels, bottom row first
        for row in (0..n).rev() {
            b.extend_from_slice(&px[row * n * 4..(row + 1) * n * 4]);
        }
        // the AND mask (unused with alpha, but required): 1 bit a pixel, rows padded to 4 bytes
        let mask_row = n.div_ceil(32) * 4;
        b.extend(std::iter::repeat_n(0u8, mask_row * n));
        images.push(b);
    }
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len();
    for (i, &n) in sizes.iter().enumerate() {
        out.push(n as u8);
        out.push(n as u8);
        out.push(0);
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(images[i].len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += images[i].len();
    }
    for im in images {
        out.extend_from_slice(&im);
    }
    out
}
