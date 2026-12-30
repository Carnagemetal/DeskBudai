//! Ding Dong: someone is at the door. A front door slides in and its bell shakes. The leader gets up on a stool and looks through
//! the peephole: a parcel! It's brought in and opened, and there's a plant in it. The others peek, pull it in and get the foam.

use super::a04::{card_tall, idle, tune};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine};

/// The button; the door opens, the parcel comes in, the door closes; the parcel bursts open; up comes the leader.
const PRESS: f64 = 4.35;
const OPENS: (f64, f64) = (4.85, 5.2);
const COMES: (f64, f64) = (5.15, 5.7);
const SHUTS: (f64, f64) = (5.85, 6.12);
const BURST: f64 = 6.35;
const UP: f64 = 6.95;
const WAIT: (f64, f64) = (4.1, 4.3);
/// The floor, the door, and the round window that shows what the peephole does.
const FLOOR: f64 = 189.0;
const DX: f64 = 16.0;
const DW: f64 = 46.0;
const DH: f64 = 98.0;
const SEEN: (f64, f64, f64) = (112.0, 127.0, 29.0);

pub const SCENE: Scene = Scene {
    id: "A14",
    name: "Ding Dong",
    when: When::Door,
    len: |_| 9.0,
    wait: Some(WAIT),
    read: 0.95,
    tidy: false,
    sounds: |_| {
        let mut l = whoosh(0.15, true, 420.0);
        l.extend([(620.0, 784.0, 780.0, 620.0, 0.24, Sine), (620.0, 1568.0, 1560.0, 300.0, 0.08, Sine), (1050.0, 622.0, 618.0, 900.0, 0.24, Sine), (1050.0, 1244.0, 1240.0, 420.0, 0.08, Sine)]);
        l.extend([(1500.0, 220.0, 130.0, 90.0, 0.2, Sine), (1700.0, 500.0, 900.0, 160.0, 0.08, Sine)]);
        l.extend(pop(PRESS));
        l.extend([(4850.0, 180.0, 420.0, 330.0, 0.08, Hiss), (5160.0, 300.0, 110.0, 480.0, 0.13, Hiss), (5610.0, 200.0, 60.0, 200.0, 0.28, Sine), (6080.0, 130.0, 60.0, 160.0, 0.28, Sine), (6350.0, 900.0, 2200.0, 200.0, 0.14, Hiss)]);
        l.extend((0..5).map(|i| (6480.0 + i as f64 * 95.0, 2600.0 - (i % 2) as f64 * 700.0, 1500.0, 70.0, 0.08, Hiss)));
        l.extend(tune(UP + 0.12, &[659.0, 784.0, 988.0, 1319.0], 0.12, 110.0, crate::grp::update::Noise::Square));
        l.extend(whoosh(7.95, false, 420.0));
        l
    },
    sample: || Said::new("FRONT DOOR", "Someone rang the bell", &["Look", "OK"], false),
    paint,
    words: |t, _, g| {
        let (a, q) = (mix(1.0, 0.12, there(t)), chime(t));
        g.all_by(|i| (a, 2.5 * q * (t * 48.0 + i as f64).sin(), 0.0));
    },
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(0.6, 0.0), (0.95, 1.0), (PRESS + 0.3, 1.0), (PRESS + 0.6, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, PRESS, PRESS + 0.28));
    }),
    ..USUAL
};

fn there(t: f64) -> f64 {
    keys(t, &[(0.12, 0.0), (0.7, 1.0), (7.95, 1.0), (8.5, 0.0)])
}
/// How loud the bell still is, after its two notes.
fn chime(t: f64) -> f64 {
    if t < 0.62 { 0.0 } else if t < 1.05 { (-(t - 0.62) * 2.5).exp() } else { (-(t - 1.05) * 1.6).exp() }
}
/// Where the parcel is, and how big: it squashes as it lands.
fn parcel_at(t: f64) -> (f64, f64, f64) {
    let u = t - COMES.1 + 0.1;
    let (w, h) = if u < 0.0 { (40.0, 50.0) } else { (40.0 + 18.0 * (1.0 - (-u * 14.0).exp() * (u * 24.0).cos()), 50.0 - 5.0 * (-u * 8.0).exp() * ((u - 0.1) * 24.0).cos()) };
    (keys(t, &[(COMES.0, DX + 22.0), (COMES.1, 96.0)]), w, h)
}

// ---- what's drawn

fn parcel(x: &mut Px, px: f64, y: f64, w: f64, h: f64) {
    x.plate_by(px, y, &[(-w / 2.0, -h), (w / 2.0, -h), (w / 2.0, 0.0), (-w / 2.0, 0.0)], &tones(0xC08A52), 0.3, 0.0);
    x.rect(px - 4.0, y - h + 1.0, 8.0, h - 2.0, 0xE3BE8A);
    x.rect(px - 4.0, y - h + 1.0, 1.0, h - 2.0, 0xF5DDB4);
    // (its label, and "this way up")
    let a = px + w / 2.0;
    x.rect(a - 15.0, y - h + 6.0, 10.0, 8.0, 0xF4F5FA);
    x.rect(a - 13.0, y - h + 8.0, 6.0, 1.0, 0x8E93A8);
    x.rect(a - 13.0, y - h + 10.0, 4.0, 1.0, 0x8E93A8);
    let a = px - w / 2.0 + 9.0;
    x.rect(a - 1.0, y - 16.0, 2.0, 10.0, 0x7A4E28);
    for i in 0..4 {
        let i = i as f64;
        x.dot(a - 1.0 - i, y - 16.0 + i, 0x7A4E28);
        x.dot(a + i, y - 16.0 + i, 0x7A4E28);
    }
}
/// Whoever brings it, looking this far to the side.
fn courier(x: &mut Px, px: f64, y: f64, look: f64) {
    for q in [-7.0, 1.0] {
        x.rect(px + q, y - 14.0, 6.0, 13.0, 0x23304A);
    }
    for q in [-9.0, 1.0] {
        x.rect(px + q, y - 2.0, 8.0, 3.0, 0x15171D);
    }
    let t = tones(0xE07A2C);
    x.plate(px, y - 13.0, &[(-10.0, -20.0), (10.0, -20.0), (12.0, -4.0), (10.0, 2.0), (-10.0, 2.0), (-12.0, -4.0)], &t);
    x.rect(px - 11.0, y - 23.0, 22.0, 2.0, 0xF5EFDC);
    x.disc(px, y - 41.0, 8.0, 0x8A5636);
    x.disc(px - 0.5, y - 41.5, 7.0, 0xB8794E);
    let a = px + look;
    x.rect(a - 4.0, y - 43.0, 2.0, 3.0, 0x15171D);
    x.rect(a + 3.0, y - 43.0, 2.0, 3.0, 0x15171D);
    x.disc(a, y - 39.0, 2.4, 0xD09468);
    x.oval(a - 3.0, y - 36.0, 3.0, 1.6, 0x3A2416);
    x.oval(a + 4.0, y - 36.0, 3.0, 1.6, 0x3A2416);
    x.plate(px, y - 46.0, &[(-9.0, 1.0), (-8.0, -6.0), (-3.0, -8.0), (4.0, -8.0), (9.0, -5.0), (9.0, 1.0)], &t);
    x.rect(a - 11.0, y - 46.0, 14.0, 2.0, 0x7A3A10);
}
/// Outside, `w` by `h`, with the ground from `gy`.
fn street(x: &mut Px, w: f64, h: f64, gy: f64, t: f64) {
    x.bands(w, 0.0, gy, &[0x5FA6DE, 0x7DB9E6, 0x9DCBEC, 0xBDDDF1]);
    for (px, y) in [(w * 0.2, 9.0), (w * 0.75, 15.0)] {
        for (a, b, rad) in [(-5.0, 1.0, 4.0), (0.0, -1.0, 5.0), (6.0, 1.0, 4.0)] {
            x.disc(px + a + t * 1.5, y + b, rad, 0xF4F8FC);
        }
    }
    for (px, c, tall) in [(w * 0.12, 0xB8705A, 26.0), (w * 0.85, 0xC9A06A, 30.0)] {
        x.plate(px, gy, &[(-13.0, -tall), (13.0, -tall), (13.0, 0.0), (-13.0, 0.0)], &tones(c));
        x.plate(px, gy - tall, &[(-16.0, 0.0), (0.0, -11.0), (16.0, 0.0)], &tones(0x6B3A34));
        x.rect(px - 7.0, gy - tall + 7.0, 5.0, 6.0, 0xCFE6FF);
        x.rect(px + 3.0, gy - tall + 7.0, 5.0, 6.0, 0xCFE6FF);
    }
    x.rect(0.0, gy, w, h - gy, 0x6FA85A);
    for i in 0..20 {
        x.rect(rnd(i as f64) * w, gy + rnd(i as f64 + 30.0) * (h - gy), 2.0, 1.0, if i % 2 == 1 { 0x8CC474 } else { 0x568A46 });
    }
    x.plate(w / 2.0, gy, &[(-6.0, 0.0), (6.0, 0.0), (20.0, h - gy), (-20.0, h - gy)], &[0x8E8674, 0xA39A86, 0xB8AF9A, 0xCBC3AE, 0xCBC3AE]);
}
/// The hall's wall and floor.
fn hall(x: &mut Px, k: f64) {
    x.alpha(k * 0.9);
    x.bands(160.0, 44.0, 166.0, &[0x1E2233, 0x212639, 0x242A3F, 0x272E45]);
    for i in (6..160).step_by(16) {
        for j in (50..150).step_by(16) {
            let a = (i + j / 2 % 16) as f64;
            x.rect(a, j as f64, 2.0, 2.0, 0x343C58);
            x.rect(a - 1.0, j as f64 + 3.0, 4.0, 1.0, 0x2D3450);
        }
    }
    x.rect(0.0, 150.0, 160.0, 2.0, 0x4A4350);
    x.rect(0.0, 152.0, 160.0, 28.0, 0x2B2A3A);
    for i in (8..160).step_by(20) {
        x.rect(i as f64, 155.0, 14.0, 21.0, 0x343347);
        x.rect(i as f64, 155.0, 14.0, 1.0, 0x4A4862);
    }
    x.rect(0.0, 179.0, 160.0, 3.0, 0x4A4350);
    x.rect(0.0, 182.0, 160.0, 7.0, 0x5A3E2E);
    for i in (0..160).step_by(22) {
        x.rect(i as f64, 182.0, 1.0, 7.0, 0x3E2A20);
    }
    x.alpha(1.0);
}
/// The door itself, shut. `flap`: how far someone holds the letter box open.
fn door(flap: f64) -> Px {
    let (mut l, t) = (Px::new(DW as i32, DH as i32), tones(0x2F7D6B));
    let mid = DW / 2.0;
    l.plate_by(mid, DH, &[(-mid, -DH), (mid, -DH), (mid, 0.0), (-mid, 0.0)], &t, 0.2, 0.0);
    for (a, b, w, h) in [(6.0, 8.0, 15.0, 24.0), (25.0, 8.0, 15.0, 24.0), (6.0, 70.0, 15.0, 21.0), (25.0, 70.0, 15.0, 21.0)] {
        l.rect(a, b, w, h, t[1]);
        l.rect(a + 1.0, b + 1.0, w - 1.0, h - 1.0, t[2]);
        l.rect(a, b + h - 1.0, w, 1.0, t[3]);
        l.rect(a + w - 1.0, b, 1.0, h, t[3]);
    }
    l.words("14", mid, 38.0, 2.0, 0xF0C04A, Some(t[0]), flat);
    l.rect(13.0, 55.0, 20.0, 8.0, 0x8A5A10);
    l.rect(14.0, 56.0, 18.0, 6.0 - 4.0 * flap, 0xF0C04A);
    l.rect(14.0, 56.0, 18.0, 1.0, 0xFFF1B8);
    if flap > 0.0 {
        l.rect(14.0, 60.0 - 2.0 * flap, 18.0, 2.0 + 2.0 * flap, 0x0B0C10);
    }
    l.disc(DW - 5.0, 60.0, 2.6, 0x8A5A10);
    l.disc(DW - 5.5, 59.5, 1.8, 0xFFE39A);
    l.disc(mid, 30.0, 3.0, 0x8A5A10);
    l.disc(mid, 30.0, 2.0, 0x15171D);
    l
}
fn doorway(m: &mut Px, t: f64, cx: &Cx, x0: f64) {
    let y0 = FLOOR - DH;
    let open = keys(t, &[(OPENS.0, 0.0), (OPENS.1, 1.0), (SHUTS.0, 1.0), (SHUTS.1, 0.0)]);
    let half = DW / 2.0 + 5.0;
    m.plate(x0 + DW / 2.0, FLOOR, &[(-half, -DH - 5.0), (half, -DH - 5.0), (half, 0.0), (-half, 0.0)], &tones(0xD9D3C4));
    m.rect(x0, y0, DW, DH, 0x0D0F14);
    if open > 0.0 {
        let mut l = Px::new(DW as i32, DH as i32);
        street(&mut l, DW, DH, 64.0, t);
        courier(&mut l, DW / 2.0 + 2.0, DH - 3.0, 0.0);
        if t < COMES.0 + 0.2 {
            parcel(&mut l, DW / 2.0 - 1.0, DH, 40.0, 50.0);
        }
        // (a wave, with hands free)
        if t > COMES.1 - 0.1 {
            let wave = (t * 16.0).sin() * 3.0;
            l.line_by(DW / 2.0 + 12.0, DH - 32.0, DW / 2.0 + 18.0, DH - 46.0 + wave, 0xE07A2C, 3.0);
            l.disc(DW / 2.0 + 18.0, DH - 48.0 + wave, 2.4, 0xB8794E);
        }
        m.show(&l, x0, y0);
    }
    let flap = if cx.others() > 0 { keys(t, &[(1.6, 0.0), (1.8, 1.0), (4.4, 1.0), (4.6, 0.0)]) } else { 0.0 };
    let w = r((DW * (1.0 - 0.93 * open)).max(3.0));
    m.with(|m| {
        m.shift(x0, y0);
        m.scale(w / DW, 1.0);
        m.show(&door(flap), 0.0, 0.0);
    });
    if open > 0.05 {
        m.rect(x0 + w - 2.0, y0, 2.0, DH, 0x8FE3D2);
    }
}
fn bell(m: &mut Px, t: f64, x: f64, y: f64) {
    let q = chime(t);
    let lean = (0.5 * q * (t * 38.0).sin()).sin();
    m.rect(x - 7.0, y - 9.0, 14.0, 3.0, 0x8A5A2C);
    m.rect(x - 7.0, y - 9.0, 14.0, 1.0, 0xD9A066);
    for j in 0..12 {
        let f = j as f64;
        let (rad, a) = (3.0 + f * 0.55 + if j > 9 { 1.5 } else { 0.0 }, x + lean * f);
        m.rect(a - rad, y - 5.0 + f, 2.0 * rad, 1.0, if j > 9 { 0xB07A12 } else { 0xF0B52E });
        m.rect(a - rad + 1.0, y - 5.0 + f, 2.0, 1.0, 0xFFF1B8);
        m.rect(a + rad - 2.0, y - 5.0 + f, 2.0, 1.0, 0xB07A12);
    }
    m.disc(x + lean * 17.0, y + 8.0, 2.0, 0x8A5A10);
    if q > 0.15 && t < 2.0 {
        for from in [0.0, PI] {
            for n in -3..=3 {
                let (s, c) = (from + n as f64 * 0.16).sin_cos();
                for far in [11.0, 15.0] {
                    m.dot(x + c * far, y + 2.0 + s * far, 0xFFE39A);
                }
            }
        }
    }
}
fn stool(m: &mut Px, x: f64) {
    for q in [-1.0, 1.0] {
        m.line_by(x + q * 9.0, 140.0, x + q * 13.0, FLOOR - 2.0, 0x5F3818, 4.0);
        m.line_by(x + q * 9.0 - 1.0, 140.0, x + q * 13.0 - 1.0, FLOOR - 2.0, 0xB07A40, 2.0);
    }
    m.rect(x - 11.0, 177.0, 23.0, 2.0, 0x7A4E28);
    m.plate(x, 141.0, &[(-14.0, -4.0), (14.0, -4.0), (13.0, 2.0), (-13.0, 2.0)], &tones(0xB8324A));
}
/// What's seen through the peephole, `p` open: whoever it is holds the parcel up to it.
fn peephole(m: &mut Px, t: f64, c: f64, p: f64, y: f64) {
    let (x, rad) = (SEEN.0, SEEN.2 * p);
    let mut l = Px::new(68, 68);
    street(&mut l, 68.0, 68.0, 38.0, t);
    let near = keys(t, &[(2.7, 0.0), (3.05, 1.0), (3.7, 1.0), (4.0, 0.0)]);
    l.with(|l| {
        l.shift(34.0, 60.0);
        l.scale(1.0 + 0.75 * near, 1.0 + 0.75 * near);
        courier(l, -5.0, 6.0 + near * 16.0, keys(t, &[(2.2, -2.0), (2.5, 2.0), (2.8, 0.0)]));
    });
    parcel(&mut l, 43.0 + near * 13.0, 72.0 + near * 10.0 - 1.4 * (c * 4.0).sin().abs(), 42.0, 41.0);
    l.every(|i, j, d| {
        let far = (i as f64 - 33.5).hypot(j as f64 - 33.5);
        if far > rad - 1.0 {
            *d = [0; 4];
        } else if far > rad - 6.0 && (bay(i, j) + 0.5) / 16.0 < (far - rad + 6.0) / 7.0 {
            *d = [0x10, 0x15, 0x22, 255];
        }
    });
    for (q, big) in [(0.3, 2.0), (0.55, 3.0), (0.8, 4.0)] {
        if p > q {
            m.disc(mix(DX + 38.0, x - SEEN.2, q), mix(122.0, y, q), big, 0xB9A3FF);
        }
    }
    for (d, more, c) in [(0.0, 3.0, 0x5A3E08), (0.0, 2.0, 0xF0C04A), (1.0, 1.0, 0xA87814), (0.0, 0.0, 0x15171D)] {
        m.disc(x + d, y + d, rad + more, c);
    }
    m.show(&l, x - 34.0, y - 34.0);
    for i in 0..27 {
        let (s, c) = (3.6 + i as f64 * 0.03).sin_cos();
        m.rect(x + c * (rad - 5.0), y + s * (rad - 5.0), 2.0, 1.0, 0xFFFFFF);
    }
}
/// The parcel in the hall: it bursts open, and its foam flies.
fn unpack(l: &mut Layers, t: f64) {
    let ((x, w, h), y) = (parcel_at(t), FLOOR + keys(t, &[(7.9, 0.0), (8.4, 80.0)]));
    let open = ease((t - BURST) / 0.2);
    let foam = |i: i32| if i % 3 > 0 { 0xE8DFC0 } else { 0xF5EFDC };
    for i in (0..24).filter(|_| open > 0.0) {
        let n = i as f64;
        l.m.disc(x - w / 2.0 + 4.0 + rnd(n + 60.0) * (w - 8.0), y - h - 1.0 - 3.0 * rnd(n + 20.0) * open, 3.0 + 3.0 * rnd(n + 80.0), foam(i));
    }
    parcel(&mut l.f, x, y, w, h);
    for q in [-1.0, 1.0].into_iter().filter(|_| open > 0.0) {
        l.f.plate(x + q * w / 2.0, y - h, &[(0.0, 0.0), (q * 13.0 * open, -7.0 + 12.0 * open), (q * 13.0 * open, -3.0 + 12.0 * open), (0.0, 4.0)], &tones(0xA8743E));
    }
    for i in 0..34 {
        let n = i as f64;
        let u = (t - BURST - 0.02 - rnd(n + 7.0) * 0.5) / 1.35;
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let px = x + (rnd(n) - 0.5) * 150.0 * (1.0 - (-u * 2.4).exp());
        let py = y - h - 62.0 * (0.4 + 0.6 * rnd(n + 40.0)) * (PI * u * 0.85).sin() + 52.0 * u * u;
        if py < FLOOR - 2.0 {
            let s = 2.0 + rnd(n + 3.0) * 3.4 * if u > 0.8 { (1.0 - u) * 5.0 } else { 1.0 };
            l.f.disc(px, py, s, if i % 3 > 0 { 0xD9CFAE } else { 0xF5EFDC });
            l.f.rect(px - s * 0.4, py - s * 0.4, s * 0.6, 1.0, 0xFFFFFF);
        }
    }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let k = there(t);
    if k <= 0.0 {
        return;
    }
    hall(&mut l.b, k);
    let x0 = DX + r(-(1.0 - k) * 80.0);
    doorway(&mut l.m, t, cx, x0);
    // (the bell and the peephole are lower under a tall card)
    let card = (134.0 + card_tall(cx, 420.0)) / CP;
    bell(&mut l.m, t, x0 + DW + 15.0, (card + 10.0).max(100.0) - (1.0 - k) * 30.0);
    let x = DX + 22.0 - keys(t, &[(0.45, 75.0), (0.95, 0.0), (4.72, 0.0), (5.1, 75.0)]);
    if x > -25.0 {
        stool(&mut l.m, x);
    }
    let p = keys(t, &[(1.75, 0.0), (2.15, 1.0), (PRESS + 0.12, 1.0), (PRESS + 0.42, 0.0)]);
    if p > 0.0 {
        peephole(&mut l.m, t, cx.c, p, (card + SEEN.2 + 5.0).max(SEEN.1));
    }
    if t > COMES.0 {
        unpack(l, t);
    }
    for l in [&mut l.m, &mut l.f] {
        l.clear(0.0, 0.0, 160.0, 44.0);
        l.clear(0.0, FLOOR, 160.0, 26.0);
    }
}

// ---- the leader

/// A pot plant, with sparkles going round it.
fn plant(x: &mut Px, y: f64, t: f64) {
    x.plate(80.0, y, &[(-5.0, 0.0), (5.0, 0.0), (4.0, 7.0), (-4.0, 7.0)], &tones(0xC9683A));
    x.rect(74.0, y - 1.0, 12.0, 2.0, 0xE08A5A);
    x.rect(80.0, y - 6.0, 1.0, 5.0, 0x2E8B4A);
    for (a, b, rad) in [(-3.0, -5.0, 2.4), (3.0, -5.0, 2.4), (0.0, -9.0, 2.8), (-2.0, -8.0, 2.0), (3.0, -8.0, 2.0)] {
        x.disc(80.0 + a, y + b, rad, 0x23935A);
        x.disc(79.5 + a, y + b - 0.6, rad - 1.0, 0x5FD98A);
    }
    for i in 0..8 {
        let (s, c) = (i as f64 / 8.0 * TAU + t * 0.8).sin_cos();
        let far = 15.0 + 2.0 * (t * 5.0 + i as f64).sin();
        let (px, py) = (80.0 + c * far, y - 2.0 + s * far * 0.8);
        if i % 2 == 1 { x.spark(px, py, 1.0, 0xFFF1B8) } else { x.dot(px, py, 0xFFC740) }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let (mut e, h) = (EYES, cx.home);
    let mut p = h;
    let far = 96.0 * CP;
    // (from one place to the next: from, till, where, how big, how high the way there arches)
    let way = [
        (0.3, 1.25, (DX + 22.0) * CP, 352.0, 0.62, if cx.others() > 3 { -90.0 } else { 0.0 }),
        (4.55, 5.05, 310.0, 400.0, 0.62, 20.0),
        (5.35, 5.8, far, 350.0, 0.7, 26.0),
        (BURST + 0.08, BURST + 0.4, far, 436.0, 0.7, 14.0),
        (UP - 0.05, UP + 0.32, far, 350.0, 0.74, 0.0),
        (7.95, 8.7, h.x, h.y, h.s, 0.0),
    ];
    for (a, b, x, y, s, arch) in way {
        let k = keys(t, &[(a, 0.0), (b, 1.0)]);
        p = Spot { x: mix(p.x, x, k), y: mix(p.y, y, k) - arch * (PI * k).sin(), s: mix(p.s, s, k) };
    }
    p.y += 9.0 * bump(t, 1.2, 1.45);
    let peeps = keys(t, &[(1.55, 0.0), (1.8, 1.0), (PRESS + 0.05, 1.0), (PRESS + 0.25, 0.0)]);
    e.size = 1.0 + 0.16 * peeps + 0.1 * bump(t, 2.75, 3.2);
    e.x = 3.0 * peeps * (cx.c * 3.0).sin() + keys(t, &[(4.9, 0.0), (5.05, -14.0), (5.4, -14.0), (5.7, 0.0)]);
    e.y = -4.0 * peeps + keys(t, &[(5.75, 0.0), (5.95, 10.0), (BURST, 10.0), (BURST + 0.2, 0.0)]) + keys(t, &[(7.2, 0.0), (7.35, -6.0), (7.8, -6.0), (7.95, 0.0)]);
    e.open = 1.0 - 0.55 * bump(t, 1.2, 1.5);
    e.blink(t, 3.85);
    if t > UP + 0.2 {
        e.joyful(t, UP + 0.3, 8.35, 7.0);
    }
    idle(&mut e, t, cx, WAIT.1, 1.4);
    let mut a = Actor::at(p, e, Whose::Lead);
    let k = keys(t, &[(UP, 0.0), (UP + 0.2, 1.0), (7.9, 1.0), (8.15, 0.0)]);
    if k > 0.0 {
        a.over = Some(Box::new(move |x| {
            plant(x, 50.0 + 18.0 * (1.0 - k) + e.y / SQ, t);
            x.thin(k);
        }));
    }
    a
}

// ---- the others

fn bobble_hat(x: &mut Px, c: C) {
    let t = tones(c);
    x.plate(80.0, 68.0, &[(-20.0, -3.0), (-17.0, -13.0), (-8.0, -19.0), (8.0, -19.0), (17.0, -13.0), (20.0, -3.0)], &t);
    for n in 0..6 {
        for j in [0.0, 3.0, 6.0, 9.0] {
            x.rect(65.0 + n as f64 * 6.0 + j % 2.0, 53.0 + j, 2.0, 1.0, t[3]);
        }
    }
    x.rect(58.0, 63.0, 44.0, 6.0, 0xE8E6DC);
    for n in 0..11 {
        x.rect(58.0 + n as f64 * 4.0, 63.0, 1.0, 6.0, 0xB4B7C6);
    }
    x.disc(80.0, 46.0, 5.0, 0xC9CBDA);
    x.disc(79.0, 45.0, 4.0, 0xFFFFFF);
}
/// The parcel's foam, landed on someone's head.
fn foam_hat(x: &mut Px) {
    for (a, b, rad) in [(-9.0, 60.0, 6.0), (0.0, 56.0, 8.0), (10.0, 60.0, 6.0)] {
        x.disc(80.0 + a, b, rad, 0xB8AE8C);
        x.disc(79.0 + a, b - 1.0, rad - 1.4, 0xF5EFDC);
    }
}
/// Glasses on a stick.
fn glasses(x: &mut Px) {
    for d in [-15.0, 15.0] {
        for i in 0..53 {
            let (s, c) = (i as f64 * 0.12).sin_cos();
            x.rect(80.0 + d + c * 12.0, 80.0 + s * 15.0, 2.0, 2.0, 0xD9A32A);
        }
    }
    x.rect(77.0, 78.0, 6.0, 2.0, 0xD9A32A);
    x.line_by(107.0, 84.0, 112.0, 106.0, 0xD9A32A, 2.0);
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    // (they hop to see; if the story waited, they settle before it goes on)
    let settle = 1.0 - ease((t - WAIT.1) / 0.1) * cl((cx.c - t) * 4.0 - 1.0);
    let clock = t + (cx.c - t) * ease((cx.c - t - 0.25) / 0.5);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let foam = keys(t, &[(6.95 + n * 0.06, 0.0), (7.15 + n * 0.06, 1.0), (7.45, 1.0), (7.7, 0.0)]);
        let w = worn(t, if i > 0 { 1.0 } else { 0.5 }, if i < 3 { 6.35 } else { 4.6 }, 0);
        idle(&mut q.e, t, cx, WAIT.1, 0.7 + n * 0.5);
        match i {
            // (it looks through the letter box, and is squashed behind the door as that opens)
            0 => {
                let k = keys(t, &[(0.35, 0.0), (1.0, 1.0), (7.6, 1.0), (8.35, 0.0)]);
                let flat = keys(t, &[(OPENS.0 + 0.05, 0.0), (OPENS.1, 1.0), (SHUTS.0 + 0.05, 1.0), (SHUTS.1 + 0.1, 0.0)]);
                let (x, y) = (keys(t, &[(4.4, (DX + 22.0) * CP), (4.8, 27.0)]), keys(t, &[(1.7, 474.0), (1.9, 455.0), (4.35, 455.0), (4.75, 470.0)]));
                q.near(cx, i, k, x, y, 0.36, 14.0, 1);
                q.e.w = 1.0 - 0.32 * flat;
                q.e.h = 1.0 + 0.12 * flat;
                q.e.size = 1.0 - 0.12 * flat;
                if t < 4.4 {
                    q.e.y -= k * (1.0 - flat) * 5.0;
                }
                q.e.x += k * 14.0 * keys(t, &[(6.2, 0.0), (6.4, 1.0), (7.6, 1.0), (7.8, 0.0)]) * (1.0 - q.e.joy);
                if flat > 0.5 {
                    q.e.open *= 0.6;
                }
                let (e, w) = (q.e, w * (1.0 - flat));
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| bobble_hat(x, c));
                    don(x, &e, foam, foam_hat);
                }));
            }
            1 | 2 => {
                let m = n - 1.0;
                let k = keys(t, &[(0.95 + n * 0.12, 0.0), (1.7 + n * 0.12, 1.0), (7.4 + n * 0.08, 1.0), (8.1 + n * 0.08, 0.0)]);
                let goes = keys(t, &[(4.45 - m * 0.12, 0.0), (5.05 - m * 0.12, 1.0)]);
                let pull = keys(t, &[(COMES.0 - 0.1, 0.0), (COMES.0 + 0.05, 1.0), (COMES.1, 1.0), (COMES.1 + 0.15, 0.0)]);
                let hop = if t < 4.4 && t > 1.9 { 10.0 * (clock * 3.6 + n * 1.3).sin().abs() * settle } else { 0.0 };
                let (a, b, down) = if i == 1 { (74.0, 131.0, 452.0) } else { (98.0, 149.0, 486.0) };
                q.near(cx, i, k, mix(a, b, goes) * CP + 3.0 * pull, mix(486.0 - hop, down, goes), 0.34, 14.0, 2);
                q.e.x += k * if t >= 4.4 { -10.0 * (1.0 - q.e.joy) } else if i == 1 { -9.0 } else { 6.0 * (cx.c * 2.2).sin() };
                let e = q.e;
                // (a rope from the parcel)
                let long = ((q.x / CP - parcel_at(t).0 - 20.0) * 2.485).clamp(0.0, 76.0).ceil() as i32;
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| bobble_hat(x, c));
                    don(x, &e, foam, foam_hat);
                    thinned(x, pull, |x| {
                        for n in 0..long {
                            let f = n as f64;
                            x.rect(72.0 - f, 100.0 + if i == 1 { f * 0.05 } else { -f * 0.05 }, 2.0, 3.0, if n % 6 < 3 { 0xD9A066 } else { 0x8A5A2C });
                        }
                    });
                }));
            }
            _ => {
                q.e.y -= 5.0 * (cx.c * 4.0 + n).sin().abs() * keys(t, &[(1.6, 0.0), (1.8, 1.0), (4.4, 1.0), (4.6, 0.0)]);
                let e = q.e;
                let has = keys(t, &[(1.9, 0.0), (2.1, 1.0), (4.4, 1.0), (4.6, 0.0)]);
                q.over = Some(Box::new(move |x| {
                    don(x, &e, w, |x| bobble_hat(x, c));
                    thinned(x, has, glasses);
                    don(x, &e, foam, foam_hat);
                }));
            }
        }
    }
}
