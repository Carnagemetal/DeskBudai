//! Rewind: the old chat is on a video tape. In it goes, back it whirls while the calendar gets its pages back, and Play brings
//! the words up again. Everybody watches from the sofa, and the popcorn runs backwards too.

use super::t12::{CLOTHES, GS, glance, middle, wearing};
use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::PURE;
use crate::grp::update::theme;
use crate::grp::update::theme::gear::{face, robe};

/// The tape comes, the flap shuts, it rewinds, it plays, the picture is clean, and the end of it.
const TAPE: f64 = 0.95;
const SHUT: f64 = 1.75;
const REW: f64 = 2.0;
const PLAY: f64 = 5.35;
const CLEAN: f64 = 6.15;
const OUT: f64 = 6.6;
/// How far down the chat comes round again while it whirls.
const ROUND: f64 = 300.0;
/// The leader's place on the sofa, in squares.
const SEAT: (f64, f64) = (118.0, 140.0);
const NAVY: C = 0x10143A;

pub const SCENE: Scene = Scene {
    id: "T16",
    name: "Rewind",
    when: When::Old,
    len: |cx| if cx.team { 9.4 } else { 8.4 },
    sounds,
    shake: |t| if t > 1.6 && t < 2.0 { 1.5 * (-8.0 * (t - 1.6)).exp() } else { 0.0 },
    shelf: Some(|t, _, x| {
        let k = keys(t, &[(0.5, 0.0), (1.1, 1.0), (OUT - 0.2, 1.0), (OUT + 0.3, 0.0)]);
        if k > 0.0 {
            x.rect(0.0, 0.0, 160.0, 36.0, 0x0A0B12);
            for j in 0..18 {
                x.rect(0.0, j as f64 * 2.0, 160.0, 1.0, 0x10121C);
            }
            x.rect(0.0, 34.0, 160.0, 2.0, 0x23252F);
            x.thin(k);
        }
    }),
    words,
    paint,
    actor,
    top: Some(sofa_front),
    team: Some(team),
    ..USUAL
};

/// How far up the player still is, how much the picture wobbles, how far back the tape is, and how fast it runs.
fn player(t: f64) -> f64 {
    keys(t, &[(0.4, -30.0), (1.0, 0.0), (OUT - 0.35, 0.0), (OUT + 0.15, -30.0)])
}
fn wobble(t: f64) -> f64 {
    keys(t, &[(REW - 0.2, 0.0), (REW + 0.3, 1.0), (PLAY, 1.0), (CLEAN, 0.0)])
}
fn back(t: f64) -> f64 {
    ROUND * keys(t, &[(REW - 0.6, 11.6), (REW, 11.5), (PLAY + 0.25, 0.0)])
}
fn speed(t: f64) -> f64 {
    ((back(t - 0.01) - back(t + 0.01)) / 0.02).abs()
}
/// How far down the messages the torn bar in the picture is, which goes round and round.
fn bar(t: f64) -> f64 {
    (t * 150.0) % 526.0 - 60.0
}
fn rewinds(t: f64) -> bool {
    t > REW + 0.3 && t < PLAY
}
fn sofa(t: f64) -> f64 {
    keys(t, &[(0.9, 60.0), (1.6, 0.0), (OUT - 0.3, 0.0), (OUT + 0.3, 60.0)])
}
/// Where the popcorn is: it's passed along the sofa and back.
fn tub_at(t: f64, team: bool) -> f64 {
    if team { keys(t, &[(2.5, SEAT.0), (3.4, 14.0), (3.8, 14.0), (4.9, SEAT.0)]) } else { SEAT.0 }
}

// ------------------------------------------------------------------------------------- the words ---

fn words(t: f64, _: &Cx, g: &mut G) {
    if t < 0.6 {
        g.empty(1.0 - ease((t - 0.35) / 0.25));
    }
    let seen = keys(t, &[(REW - 0.35, 0.0), (REW + 0.1, 1.0)]);
    if seen <= 0.0 {
        return;
    }
    g.alpha(seen);
    let w = wobble(t);
    if w <= 0.01 {
        return reel(g, t, 0.0, FOOT - TOP);
    }
    let (all, bar) = (FOOT - TOP, bar(t));
    let (a, b) = (bar.max(0.0), (bar + 44.0).clamp(0.0, all));
    for (n, (from, to)) in [(0.0, a), (a, b), (b, all)].into_iter().enumerate() {
        if to <= from {
            continue;
        }
        g.with(|g| {
            g.only(-9.0, TOP + from, CW + 18.0, to - from);
            g.shift(if n == 1 { w * (26.0 + 10.0 * (t * 37.0).sin()) } else { w * 2.2 * (t * 23.0 + n as f64 * 2.0).sin() }, 0.0);
            reel(g, t, from, to);
        });
    }
}
/// The chat over and over again, one above the other, with ghosts when it's fast. Only what's in this strip.
fn reel(g: &mut G, t: f64, from: f64, to: f64) {
    let (o, v) = (back(t), speed(t));
    let ghosts: &[f64] = if v > 900.0 { &[-1.0, 0.0, 1.0] } else { &[0.0] };
    for q in ghosts {
        // (once it's back, only the chat itself)
        for n in if o < 1.0 { 0 } else { -13 }..1 {
            for i in 0..4 {
                let down = n as f64 * ROUND + o;
                let (_, y, _, h) = g.place(i);
                let y = y + down;
                let off = if ghosts.len() > 1 { q * v * 0.006 } else { 0.0 };
                if !(40.0..=560.0).contains(&y) || y + off > TOP + to || y + off + h < TOP + from {
                    continue;
                }
                g.with(|g| {
                    g.alpha(if ghosts.len() > 1 { 0.42 } else { 1.0 });
                    g.shift(0.0, down + off);
                    g.msg(i);
                });
            }
        }
    }
}

// ----------------------------------------------------------------------------------- the picture ---

fn cassette(x: &mut Px, px: f64, y: f64) {
    x.plate(px, y, &[(-23.0, -13.0), (23.0, -13.0), (23.0, 13.0), (-23.0, 13.0)], &tones(0x3A3A48));
    x.rect(px - 19.0, y - 10.0, 38.0, 8.0, 0xF5EFDC);
    x.rect(px - 19.0, y - 10.0, 38.0, 2.0, 0xE8503C);
    x.words("OLD CHAT", px, y - 7.0, 1.0, 0x2A2540, None, flat);
    x.rect(px - 14.0, y + 1.0, 28.0, 9.0, 0x15151E);
    for q in [-8.0, 8.0] {
        x.disc(px + q, y + 5.0, 3.6, 0xE1E4F0);
        x.disc(px + q, y + 5.0, 1.6, 0x15151E);
    }
    x.rect(px - 3.0, y + 3.0, 6.0, 5.0, 0x6E4A3A);
}
fn arrow(x: &mut Px, px: f64, y: f64, s: i32, right: bool, c: C) {
    for j in -s..=s {
        let w = (s - j.abs()) as f64;
        x.rect(if right { px } else { px + s as f64 - w }, y + j as f64, w + 1.0, 1.0, c);
    }
}
/// The blue screen: snow as the tape goes in, streaks and a torn bar while it whirls.
fn screen(t: f64) -> Option<Px> {
    let s = keys(t, &[(0.35, 0.0), (1.0, 1.0), (CLEAN - 0.3, 1.0), (CLEAN + 0.35, 0.0)]);
    if s <= 0.0 {
        return None;
    }
    let mut x = Px::new(SW, SH);
    x.bands(160.0, 44.0, 189.0, &[0x151C52, 0x141A4A, 0x121742, NAVY]);
    for y in (44..189).step_by(3) {
        x.rect(0.0, y as f64, 160.0, 1.0, 0x0E1232);
    }
    if t > 1.5 && t < REW + 0.5 {
        let k = keys(t, &[(1.55, 0.0), (1.75, 1.0), (REW, 1.0), (REW + 0.5, 0.0)]);
        let n = (t * 14.0).floor() * 7.0;
        for i in 0..(700.0 * k).ceil() as i32 {
            let q = i as f64 + n;
            x.rect(rnd(q) * 160.0, 44.0 + rnd(q + 900.0) * 145.0, 2.0, 1.0, if i % 3 > 0 { 0x2E3A78 } else { 0x5A6AB0 });
        }
    }
    let w = wobble(t);
    if w > 0.0 {
        for i in 0..(40.0 * (speed(t) / 900.0).min(1.0)).ceil() as i32 {
            let n = i as f64;
            let u = 1.0 - (t * 3.2 + rnd(n)) % 1.0;
            x.rect(rnd(n + 5.0) * 160.0, 44.0 + u * 160.0 - 10.0, 1.0, 8.0 + rnd(n) * 16.0, 0x3A4A9A);
        }
        let (y, n) = (bar(t) / CP + 44.0, (t * 20.0).floor());
        for j in 0..16 {
            for i in 0..22 {
                let (a, b) = (i as f64, j as f64);
                if rnd(a + b * 30.0 + n * 3.0) < 0.55 * w {
                    x.rect(rnd(a * 3.0 + b + n) * 160.0, y + b, 3.0 + rnd(a) * 9.0, 1.0, if j % 3 > 0 { 0x6A78C0 } else { 0xC9D2FF });
                }
            }
        }
    }
    x.clear(0.0, 0.0, 160.0, 44.0);
    x.clear(0.0, 189.0, 160.0, 26.0);
    x.thin(s);
    Some(x)
}
/// The player under the header, with its three buttons, its flap and what it counts.
fn machine(x: &mut Px, t: f64) {
    let y = 44.0 + player(t);
    for (a, b, w, h, c) in [(0.0, 0.0, 160.0, 22.0, 0x1E2029), (0.0, 0.0, 160.0, 1.0, 0x5A5E70), (0.0, 20.0, 160.0, 2.0, 0x0A0B10), (0.0, 19.0, 160.0, 1.0, 0x3A3E4E), (54.0, 4.0, 52.0, 11.0, 0x05060A), (53.0, 3.0, 54.0, 1.0, 0x0A0B10), (53.0, 15.0, 54.0, 1.0, 0x5A5E70)] {
        x.rect(a, y + b, w, h, c);
    }
    let open = keys(t, &[(1.0, 0.0), (1.2, 1.0), (1.6, 1.0), (SHUT, 0.0)]);
    x.rect(54.0, y + 4.0, 52.0, (11.0 * (1.0 - open)).max(1.0), 0x2B2E3A);
    x.rect(54.0, y + 4.0, 52.0, 1.0, 0x4A4E60);
    x.rect(112.0, y + 4.0, 42.0, 11.0, 0x0A1410);
    let n = if t < REW { 0 } else { r(back(t) / ROUND * 36.0).max(0.0) as i32 };
    x.words(&format!("{:02}:{:02}", n / 60, n % 60), 133.0, y + 5.0, 2.0, 0x5CFFA0, None, flat);
    for (i, (c, on)) in [(0xE8503C, false), (0x7FD4FF, t > REW - 0.1 && t < PLAY), (0x5CE07A, t >= PLAY)].into_iter().enumerate() {
        let (a, down) = (i as f64 * 14.0, f64::from(on));
        x.rect(7.0 + a, y + 5.0 + down, 11.0, 8.0, if on { dark(c, 0.1) } else { 0x3A3E4E });
        x.rect(7.0 + a, y + 5.0 + down, 11.0, 1.0, STEEL);
        match i {
            0 => x.rect(11.0 + a, y + 8.0, 4.0, 3.0, 0xC9CEDB),
            1 => [0.0, 3.0].iter().for_each(|q| arrow(x, 9.0 + q + a, y + 9.0 + down, 2, false, PURE)),
            _ => arrow(x, 11.0 + a, y + 9.0 + down, 2, true, PURE),
        }
    }
}
const STEEL: C = 0x8A8FA3;
fn tape_goes_in(x: &mut Px, t: f64) {
    if t <= TAPE - 0.35 || t >= SHUT {
        return;
    }
    let (a, b) = (keys(t, &[(TAPE - 0.35, 0.0), (1.35, 1.0)]), keys(t, &[(1.38, 0.0), (1.62, 1.0)]));
    let (px, y) = (mix(14.0, 80.0, a), mix(204.0, 82.0, a) - 14.0 * (PI * a).sin());
    if b <= 0.0 {
        return cassette(x, px, y);
    }
    let mut l = Px::new(46, 26);
    cassette(&mut l, 23.0, 13.0);
    x.with(|x| {
        x.shift(r(px - 23.0 * mix(1.0, 0.92, b)), r(mix(y - 13.0, 50.0 + player(t), b)));
        x.scale(r(46.0 * mix(1.0, 0.92, b)) / 46.0, r(26.0 * mix(1.0, 0.22, b)).max(1.0) / 26.0);
        x.show(&l, 0.0, 0.0);
    });
}
/// A page of the calendar with its top here, `flat` of its height as it flies. No number: the last one, with a little chat on it.
fn page(x: &mut Px, px: f64, y: f64, n: Option<i32>, high: f64) {
    x.rect(px - 21.0, y, 42.0, 42.0 * high, 0x2A2540);
    x.rect(px - 20.0, y + 1.0, 40.0, (40.0 * high).max(1.0), 0xF5EFDC);
    x.rect(px - 20.0, y + 1.0, 40.0, (10.0 * high).max(1.0), 0xE8384A);
    if high <= 0.8 {
        return;
    }
    match n {
        Some(n) => x.words(&n.to_string(), px, y + 15.0, 4.0, 0x2A2540, None, flat),
        None => {
            x.rect(px - 12.0, y + 16.0, 24.0, 14.0, 0x2A2540);
            x.rect(px - 13.0, y + 17.0, 26.0, 12.0, 0x2A2540);
            for j in 0..5 {
                x.rect(px - 8.0, y + 30.0 + j as f64, 5.0 - j as f64, 1.0, 0x2A2540);
            }
            for q in [-6.0, 0.0, 6.0] {
                x.rect(px + q - 1.0, y + 22.0, 3.0, 3.0, 0xF5EFDC);
            }
        }
    }
}
/// The pages come flying home as time runs back.
fn calendar(x: &mut Px, t: f64) {
    let k = keys(t, &[(REW - 0.1, 0.0), (REW + 0.35, 1.0), (PLAY + 0.1, 1.0), (PLAY + 0.55, 0.0)]);
    if k <= 0.0 {
        return;
    }
    let (px, y) = (38.0, r(mix(-70.0, 76.0, k)));
    let gone = if t < REW + 0.4 { 0 } else { ((t - REW - 0.4) / (PLAY - REW - 0.7) * 19.99) as i32 };
    let n = (gone < 19).then_some(28 - gone);
    x.with(|x| {
        let top = r(66.0 + player(t)).max(44.0);
        x.only(0.0, top, 160.0, SH as f64 - top);
        if t > REW + 0.4 && t < PLAY - 0.2 {
            for i in 0..3 {
                let i = i as f64;
                let u = (t * 1.7 + i / 3.0) % 1.0;
                if u < 0.94 {
                    page(x, mix(182.0, px, u), mix(101.0 + i * 2.0, y + 14.0, u) - 6.0 * (PI * u).sin(), n, 0.22 + 0.34 * (u * 8.0 + i).cos().abs());
                }
            }
        }
        for (q, c) in [(3.0, 0xC9C0A8), (2.0, 0xE1D9C2), (1.0, 0xC9C0A8)] {
            x.rect(px - 21.0 + q, y + q + 1.0, 42.0, 42.0, c);
        }
        page(x, px, y, n, 1.0);
        for q in [-10.0, 0.0, 10.0] {
            x.rect(px + q - 1.0, y - 3.0, 2.0, 6.0, STEEL);
        }
    });
}
/// From where to where the sofa goes: as wide as there are people on it.
fn width(cx: &Cx) -> (f64, f64) {
    if cx.team { (0.0, 159.0) } else { (92.0, 145.0) }
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    if let Some(x) = screen(t) {
        l.b.show(&x, 0.0, 0.0);
    }
    if t > 0.4 && t < OUT + 0.2 {
        machine(&mut l.m, t);
    }
    tape_goes_in(&mut l.m, t);
    l.m.clear(0.0, 0.0, 160.0, 44.0);
    // what it's doing, big
    if t > REW - 0.15 && t < PLAY - 0.05 {
        l.f.words("REW", 122.0, 72.0, 4.0, PURE, Some(NAVY), flat);
        if (t * 9.0).sin() > -0.4 {
            arrow(&mut l.f, 84.0, 82.0, 7, false, PURE);
            arrow(&mut l.f, 92.0, 82.0, 7, false, PURE);
        }
    } else if t >= PLAY - 0.05 && t < CLEAN + 0.15 {
        l.f.words("PLAY", 116.0, 72.0, 4.0, 0x8AF0A0, Some(NAVY), flat);
        arrow(&mut l.f, 142.0, 82.0, 8, true, 0x8AF0A0);
    }
    calendar(&mut l.f, t);
    let o = sofa(t);
    if o < 60.0 {
        let ((a, b), c) = (width(cx), tones(0x8E3A5E));
        l.m.plate_by(0.0, o, &[(a, 140.0), (a + 3.0, 136.0), (b - 3.0, 136.0), (b, 140.0), (b, 192.0), (a, 192.0)], &c, 0.05, 0.0);
        let mut x = a + 12.0;
        while x < b - 6.0 {
            l.m.dot(x, o + 146.0, c[0]);
            x += 12.0;
        }
    }
    l.m.clear(0.0, 189.0, 160.0, 26.0);
    l.f.clear(0.0, 189.0, 160.0, 26.0);
}
fn tub(x: &mut Px, px: f64, y: f64) {
    for i in 0..13 {
        x.disc(px - 12.0 + i as f64 * 2.0, y - 1.0 - (i % 3) as f64 * 2.0 - 2.4 * (i as f64 / 12.0 * PI).sin(), 3.0, [0xFFF1C4, 0xF6D98A, 0xFFFBEA][i % 3]);
    }
    for j in 0..20 {
        let (w, y) = (14.0 - j as f64 * 0.22, y + j as f64);
        let mut a = -w;
        while a < w {
            x.dot(px + a, y, if ((a + 60.0) / 4.0) as i32 % 2 == 1 { 0xE8384A } else { 0xFFF6E8 });
            a += 1.0;
        }
        x.dot(px - w, y, 0xA81F2C);
        x.dot(px + w - 1.0, y, 0xA81F2C);
    }
    x.rect(px - 14.0, y, 28.0, 1.0, PURE);
}
/// The sofa's seat and arms, over everybody's lap, and the popcorn: out of the mouth and into the tub.
fn sofa_front(t: f64, cx: &Cx, g: &mut G) {
    let o = sofa(t);
    if o >= 60.0 {
        return;
    }
    let mut x = Px::new(SW, SH);
    let ((a, b), c) = (width(cx), tones(0xA8486E));
    x.plate_by(0.0, o, &[(a + 4.0, 171.0), (b - 4.0, 171.0), (b - 4.0, 192.0), (a + 4.0, 192.0)], &c, 0.05, 0.0);
    for q in [a - 3.0, b - 7.0] {
        x.plate_by(q, o, &[(0.0, 160.0), (3.0, 156.0), (8.0, 156.0), (11.0, 160.0), (11.0, 192.0), (0.0, 192.0)], &c, 0.05, 0.0);
    }
    let px = tub_at(t, cx.team);
    let pass = if cx.team && px < SEAT.0 - 1.0 && px > 15.0 { ((px - SEAT.0) / 14.0).sin().abs() * 3.0 } else { 0.0 };
    let y = if cx.team { mix(162.0, 169.0, cl((SEAT.0 - px) / 20.0)) } else { 162.0 } + o - pass * 0.6;
    tub(&mut x, px, y);
    if t > REW + 0.3 && t < PLAY - 0.1 {
        for i in 0..12 {
            let n = i as f64;
            let u = 1.0 - (t * 1.15 + n / 12.0) % 1.0;
            let up = (PI * u).sin();
            let (kx, ky) = (px + (rnd(n) - 0.5) * (10.0 + 34.0 * up), y - 4.0 - 38.0 * up * (0.6 + 0.6 * rnd(n + 3.0)));
            x.disc(kx, ky, 2.0, 0xFFF1C4);
            x.rect(kx - 1.0, ky - 1.0, 2.0, 1.0, PURE);
        }
    }
    if t > PLAY + 0.05 && t < PLAY + 1.0 {
        x.burst(t, PLAY + 0.08, (px, y - 4.0), 26, 52.0, &[0xFFF1C4, 0xF6D98A, PURE], 0.9, 90.0, 3.0);
    }
    x.clear(0.0, 189.0, 160.0, 26.0);
    g.full(&x);
}

// ------------------------------------------------------------------------------------- everybody ---

/// Glasses with one red and one blue side.
fn glasses(x: &mut Px, px: f64, y: f64) {
    for (q, c) in [(-10.0, 0xFF3A4E), (10.0, 0x27C8F0)] {
        x.rect_a(px + q - 9.0, y - 8.0, 18.0, 16.0, c, 0.5);
        for (a, b, w, h) in [(-11.0, -11.0, 22.0, 3.0), (-11.0, 8.0, 22.0, 3.0), (-11.0, -11.0, 2.0, 22.0), (9.0, -11.0, 2.0, 22.0)] {
            x.rect(px + q + a, y + b, w, h, 0xF6F4FF);
        }
        x.rect(px + q - 11.0, y + 10.0, 22.0, 1.0, 0xB9B4CC);
        for j in 0..4 {
            x.rect(px + q - 6.0 + j as f64, y - 2.0 - j as f64, 2.0, 1.0, PURE);
        }
    }
}
/// The way home goes round the words: from place to place along these, `k` of the way, with soft corners.
fn round(p: &[(f64, f64)], k: f64) -> (f64, f64) {
    let mut far = vec![0.0];
    for w in p.windows(2) {
        far.push(far[far.len() - 1] + (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1));
    }
    let all = far[far.len() - 1].max(1e-6);
    let at = |d: f64| {
        let d = d.clamp(0.0, all);
        let mut i = 1;
        while i < p.len() - 1 && far[i] < d {
            i += 1;
        }
        let u = (d - far[i - 1]) / (far[i] - far[i - 1]).max(1e-6);
        (mix(p[i - 1].0, p[i].0, u), mix(p[i - 1].1, p[i].1, u))
    };
    let soft = (k * all).min((1.0 - k) * all).min(70.0);
    let (mut x, mut y, mut n) = (0.0, 0.0, 0.0);
    for q in -6..=6 {
        let q = q as f64;
        let (a, w) = (at(k * all + q / 6.0 * soft), 1.0 - q.abs() / 7.0);
        (x, y, n) = (x + a.0 * w, y + a.1 * w, n + w);
    }
    (x / n, y / n)
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.75, 0.0), (1.6, 1.0), (OUT - 0.05, 1.0), (OUT + 0.85, 0.0)]);
    let w = keys(t, &[(1.35, 0.0), (1.7, 1.0), (OUT - 0.25, 1.0), (OUT + 0.05, 0.0)]);
    e.size = mix(1.0, 0.6, w);
    glance(&mut e, 0.0, 60.0, 0.8 * keys(t, &[(1.0, 0.0), (1.3, 1.0), (1.7, 1.0), (1.95, 0.0)]));
    glance(&mut e, 30.0, 70.0, 0.6 * keys(t, &[(2.1, 0.0), (2.4, 1.0), (5.2, 1.0), (5.5, 0.0)]));
    if rewinds(t) {
        e.y += 1.6 * (t * 26.0).sin();
    }
    e.blink(t, 3.1);
    e.blink(t, 4.7);
    e.joyful(t, PLAY + 0.1, OUT - 0.1, 7.0);
    let (x, y) = (SEAT.0 * CP, SEAT.1 * CP);
    let mut at = cx.go(k, x, y, mix(cx.home.s, GS, w), 0.0);
    let h = keys(t, &[(OUT - 0.05, 0.0), (OUT + 1.0, 1.0)]);
    if h > 0.0 {
        (at.x, at.y) = round(&[(x, y), (394.0, y - 12.0), (394.0, 110.0), (cx.home.x, cx.home.y)], h);
        at.s = mix(cx.home.s, GS, w);
    }
    let mut a = Actor::at(at, e, Whose::Lead);
    if w > 0.0 {
        let (x, y) = middle(&e);
        a.under = Some(Box::new(move |p| {
            p.alpha(w);
            p.with(|p| {
                p.only(0.0, 0.0, 160.0, 112.0);
                p.stamp(&robe(0x4A4E8E, 1.0), x, y + 8.0);
            });
            face(p, x, y, 34.0);
        }));
        a.over = Some(Box::new(move |p| {
            p.alpha(w);
            glasses(p, x, y - r(14.0 * (1.0 - w)));
        }));
    }
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let many = l.len();
    let size = if many > 4 { 0.4 } else { 0.52 };
    let tub = tub_at(t, cx.team);
    for (i, q) in l.iter_mut().enumerate() {
        let (n, last) = (i as f64 * 0.06, (many - 1 - i) as f64 * 0.17);
        let w = keys(t, &[(1.5 + n, 0.0), (1.85 + n, 1.0), (OUT - 0.2, 1.0), (OUT + 0.1, 0.0)]);
        let k = keys(t, &[(0.95 + n, 0.0), (1.75 + n, 1.0)]);
        let x = 3.0 + 96.0 * (i as f64 + 0.5) / many as f64;
        q.place(cx, i, w, k, (x, 150.0), size, 0.0);
        q.x -= 16.0 * (PI * k).sin();
        let home = keys(t, &[(OUT + 0.05 + last, 0.0), (OUT + 1.7 + last, 1.0)]);
        if home > 0.0 {
            let (h, x) = (cx.seats[i], x * CP);
            (q.x, q.y) = round(&[(x, 150.0 * CP), (x + 20.0, 446.0), (394.0, 446.0), (394.0, 94.0), (h.x + 26.0, 48.0), (h.x, h.y)], home);
            q.s = mix(h.s, size, w);
        }
        if t > PLAY + 0.05 && t < OUT - 0.2 {
            q.e.joy = q.e.joy.max(keys(t, &[(PLAY + 0.1 + n, 0.0), (PLAY + 0.4 + n, 1.0), (OUT - 0.4, 1.0), (OUT - 0.2, 0.0)]));
        }
        // the tub comes past: a look, and a taste
        let near = (1.0 - (tub - x).abs() / 16.0).max(0.0);
        q.e.y -= 8.0 * near * w;
        if near > 0.2 {
            q.e.x += 10.0 * (tub - x) / 16.0 * w;
            q.e.y += 14.0 * near * w;
        }
        if rewinds(t) {
            q.e.y += 1.6 * (t * 26.0 + i as f64).sin();
        }
        let c = CLOTHES[i];
        wearing(q, w, move |p, x, y| {
            p.stamp(&robe(c, 1.0), x, y + 8.0);
            face(p, x, y, 34.0);
        }, |p, x, y, up| glasses(p, x, y - up));
    }
}

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![
        (TAPE * 1000.0 - 150.0, 300.0, 900.0, 300.0, 0.08, Hiss),
        (1450.0, 240.0, 120.0, 130.0, 0.2, Square),
        (1560.0, 900.0, 300.0, 160.0, 0.16, Hiss),
        (SHUT * 1000.0 + 150.0, 110.0, 70.0, 120.0, 0.22, Sine),
        (REW * 1000.0 - 60.0, 400.0, 1500.0, 700.0, 0.1, Square),
        (4950.0, 1500.0, 300.0, 420.0, 0.1, Square),
        (PLAY * 1000.0, 180.0, 90.0, 90.0, 0.24, Sine),
        (PLAY * 1000.0 + 40.0, 1400.0, 300.0, 240.0, 0.12, Hiss),
        (OUT * 1000.0 - 350.0, 500.0, 250.0, 250.0, 0.09, Hiss),
    ];
    l.extend((0..17).map(|i| i as f64).map(|i| (2500.0 + i * 150.0, 1500.0 + i * 22.0, 1800.0 + i * 22.0, 130.0, 0.05, Square)));
    l.extend((0..14).map(|i| (2500.0 + i as f64 * 180.0, 900.0, 600.0, 50.0, 0.08, Hiss)));
    l.extend(theme::tune(5.7, &[523.0, 659.0, 784.0], 0.1, 130.0, Sine));
    l
}
