//! Bedtime: Quiet Hours are starting. Night falls over the chat, it's tucked in under a patchwork blanket, there's one big yawn
//! and the candle goes out. Then it's morning. The others are all in the same bed, and one of them reads on by torch.

use super::a09::{path, tune, wear};
use super::bits::*;
use super::*;
use crate::grp::update::Noise::{Hiss, Sine};
use std::rc::Rc;

const ASK: f64 = 4.75;
const BLOW: f64 = 5.35;
const DAWN: f64 = 6.85;
const PATCHES: [C; 6] = [0x5C6BC0, 0xC06A8A, 0x4FA39A, 0xD09A4A, 0x8D6FD6, 0x5A7FB8];
const DUSKY: [C; 7] = [0x1A1B40, 0x20204C, 0x2A2659, 0x382D66, 0x4A3570, 0x613F76, 0x7C4A78];
const NIGHT: [C; 7] = [0x0A0C22, 0x0D102B, 0x111534, 0x151A3D, 0x1A2046, 0x1F264E, 0x252D56];
const MORNING: [C; 7] = [0x3A4A8A, 0x5A62A0, 0x8A74AC, 0xBB86AC, 0xE29C9C, 0xF4B78C, 0xFBD593];
const LINEN: C = 0xF2EEF8;

pub const SCENE: Scene = Scene {
    id: "A16",
    name: "Bedtime",
    when: When::Bedtime,
    len: |_| 8.9,
    wait: Some((4.25, 4.7)),
    read: 1.6,
    sounds: |_| {
        let mut l = tune(0.3, &[659.0, 587.0, 523.0, 392.0], 0.08, 230.0, Sine);
        l.push((600.0, 500.0, 200.0, 700.0, 0.05, Hiss));
        l.extend(bing_at(1.55, 523.0));
        l.extend([(2700.0, 300.0, 520.0, 350.0, 0.09, Sine), (3050.0, 520.0, 210.0, 650.0, 0.09, Sine)]);
        l.extend(pop(ASK));
        l.extend([(BLOW * 1000.0 - 120.0, 1500.0, 500.0, 330.0, 0.13, Hiss), (5900.0, 110.0, 85.0, 480.0, 0.07, Sine), (6400.0, 95.0, 120.0, 420.0, 0.06, Sine)]);
        l.extend(tune(7.05, &[523.0, 659.0, 784.0, 1047.0], 0.08, 130.0, Sine));
        l
    },
    sample: || Said::new("QUIET HOURS", "Quiet until 07:00", &["Good Night", "One More Hour"], false),
    paint,
    words: |t, cx, g| {
        let k = keys(t, &[(0.7, 0.0), (1.35, 1.0), (7.05, 1.0), (7.7, 0.0)]);
        let dim = keys(t, &[(0.35, 0.0), (0.8, 1.0), (7.3, 1.0), (7.9, 0.0)]);
        for i in 0..4 {
            g.with(|g| {
                g.alpha(1.0 - dim * [0.86, 0.86, 0.25, if cx.team { 0.45 } else { 0.3 }][i]);
                g.shift(0.0, k * [0.0, 0.0, 18.0, if cx.team { 76.0 } else { 44.0 }][i]);
                g.msg(i);
                // (the last two have a nightcap on)
                if i > 1 && k > 0.0 && g.has(i) {
                    let (x, y, ..) = g.place(i);
                    g.alpha(k);
                    g.px(&nightcap(if i == 2 { 0x5C6BC0 } else { 0xC06A8A }, 0xE9E6F4).px, x + 15.0 - 34.0 * 0.74, y - 20.0 - 14.0 * (1.0 - k), 0.74);
                }
            });
        }
    },
    mid: Some(|t, _, g| g.dark(0x05061A, keys(t, &[(BLOW, 0.0), (BLOW + 0.25, 0.4), (DAWN - 0.05, 0.4), (DAWN + 0.7, 0.0)]))),
    actor,
    team: Some(team),
    top: Some(|t, cx, g| {
        let k = keys(t, &[(1.3, 0.0), (1.65, 1.0), (5.0, 1.0), (5.3, 0.0)]);
        g.notice(14.0, 134.0, 420.0, k, cx.press(t, ASK, ASK + 0.28));
    }),
    ..USUAL
};

// ---- the night
fn nightcap(c: C, stripe: C) -> Rc<Pic> {
    pic(&format!("a16 cap{c}{stripe}"), 80, 62, (34.0, 42.0), |x| {
        x.plate(0.0, 0.0, &[(-23.0, -15.0), (-19.0, -27.0), (-9.0, -36.0), (6.0, -39.0), (20.0, -34.0), (30.0, -22.0), (36.0, -6.0), (31.0, -4.0), (24.0, -16.0), (23.0, -15.0)], &tones(c));
        for j in -39..-3 {
            for i in -23..37 {
                let (a, b) = (i as f64, j as f64);
                if (a - b * 0.6 + 80.0) % 10.0 < 4.0 && x.get(a, b).is_some() {
                    x.dot(a, b, if i < -8 { light(stripe, 0.3) } else { stripe });
                }
            }
        }
        x.plate(0.0, 0.0, &[(-25.0, -18.0), (25.0, -18.0), (25.0, -12.0), (-25.0, -12.0)], &[0x9A93B0, 0xCFC8DE, 0xF2EEF8, 0xFFFFFF, 0xFFFFFF]);
        x.disc(34.0, -1.0, 5.0, 0xCFC8DE);
        x.disc(33.0, -2.0, 4.0, 0xFFFFFF);
    })
}
/// A sky over the chat, this much of it.
fn sky(x: &mut Px, key: &str, l: &[C], k: f64) {
    if k > 0.0 {
        let p = pic(key, 160, 146, (0.0, 0.0), |x| x.bands(160.0, 0.0, 146.0, l));
        let mut one = Px::new(160, 146);
        one.stamp(&p, 0.0, 0.0);
        one.thin(k);
        x.show(&one, 0.0, 44.0);
    }
}
/// The blanket, its edge this far down. It goes up and down as they breathe.
fn quilt(x: &mut Px, c: f64, y: f64) {
    if y >= 190.0 {
        return;
    }
    const S: i32 = 16;
    let near = |a: i32| a == 2 || a == S - 2;
    for i in 0..160 {
        let px = i as f64;
        let top = r(y + 2.0 * (px * 0.055 + 0.6).sin() + 1.1 * (c * 1.9).sin() + (px * 0.13 + c * 1.9).sin()) as i32;
        for j in top + 7..189 {
            let (col, row) = (i / S, (j - top - 7) / S);
            let (a, b) = (i % S, (j - top - 7) % S);
            let own = PATCHES[((col * 2 + row * 3 + col % 2) % 6) as usize];
            let mut c = match (col + row) % 3 {
                0 if (a - 8).pow(2) + (b - 8).pow(2) < 12 => light(own, 0.45),
                1 if (a + b) % 8 < 2 => light(own, 0.25),
                2 if a % 6 == 3 && b % 6 == 3 => 0xF1E6CF,
                _ => own,
            };
            if a == 0 || b == 0 {
                c = dark(own, 0.5);
            } else if (near(a) || near(b)) && (a + b) % 4 < 2 {
                c = light(own, 0.5);
            } else if bay(i, j) / 16.0 < (j - top) as f64 / 170.0 + 0.02 {
                c = dark(c, 0.22);
            }
            x.dot(px, j as f64, c);
        }
        // the sheet, turned back over it
        let top = top as f64;
        x.rect(px, top, 1.0, 8.0, 0xDAD3E8);
        x.rect(px, top, 1.0, 2.0, 0xFFFFFF);
        x.rect(px, top + 2.0, 1.0, 4.0, LINEN);
        x.dot(px, top + 8.0, 0x2A2040);
        if i % 6 < 2 {
            x.dot(px, top + 5.0, 0xA9A0C4);
        }
    }
}
/// It hangs from the top bar on a string.
fn moon(x: &mut Px, px: f64, y: f64) {
    let mut j = 44.0;
    while j < y - 15.0 {
        x.dot(px + 0.6 * (j * 0.05).sin(), j, 0xC9BFA6);
        j += 1.0;
    }
    x.disc(px, y, 16.0, 0xA8915A);
    x.disc(px - 0.5, y - 0.5, 15.0, 0xF2D98A);
    x.disc(px - 2.0, y - 2.0, 12.0, 0xFBEBB4);
    for (a, b, rad) in [(-5.0, -6.0, 2.4), (6.0, 3.0, 3.0), (-3.0, 7.0, 1.8), (5.0, -8.0, 1.4)] {
        x.disc(px + a, y + b, rad, 0xD9BC6C);
        x.disc(px + a + 0.6, y + b + 0.6, rad * 0.7, 0xE8CD80);
    }
    for i in -2..=2i32 {
        let (n, mid) = (i as f64, i.abs() < 2);
        for s in [-1.0, 1.0] {
            x.dot(px - 1.0 + s * 5.0 + n, y + if mid { 1.0 } else { 0.0 }, 0x6B5626);
        }
        x.dot(px - 1.0 + n, y + if mid { 6.0 } else { 5.0 }, 0x6B5626);
    }
    x.rect(px - 2.0, y - 19.0, 5.0, 4.0, 0x8A6A3A);
    x.ring(px + 0.5, y - 20.0, 1.6, 0xC9BFA6);
}
/// How much the candle burns.
fn lit(t: f64) -> f64 {
    keys(t, &[(1.2, 0.0), (1.45, 1.0), (BLOW, 1.0), (BLOW + 0.08, 0.0)])
}
fn paint(t: f64, cx: &Cx, l: &mut Layers) {
    let a = keys(t, &[(0.1, 0.0), (0.9, 1.0), (7.75, 1.0), (8.35, 0.0)]);
    if a <= 0.0 {
        return;
    }
    let (c, mut b) = (cx.c, Px::new(SW, SH));
    let day = keys(t, &[(DAWN - 0.1, 0.0), (DAWN + 0.7, 1.0)]);
    sky(&mut b, "a16 dusk", &DUSKY, 1.0);
    sky(&mut b, "a16 night", &NIGHT, keys(t, &[(1.0, 0.0), (2.6, 0.55), (BLOW, 0.55), (BLOW + 0.35, 1.0)]));
    sky(&mut b, "a16 morning", &MORNING, day);
    for i in 0..46 {
        let n = i as f64;
        let (x, y) = (r(5.0 + rnd(n) * 149.0), r(48.0 + rnd(n + 60.0) * 96.0));
        if cl(a * 2.4 - rnd(n + 9.0) * 1.2) * (1.0 - day) < 0.5 {
            continue;
        }
        let bright = (c * (1.5 + rnd(n + 3.0) * 2.0) + n).sin();
        if i % 9 == 0 {
            b.spark(x, y, if bright > 0.2 { 2.0 } else { 1.0 }, 0xFFF6D0);
        } else {
            b.dot(x, y, if bright > -0.3 { 0xE8EAFF } else { 0x8A8FC0 });
        }
    }
    if lit(t) > 0.0 {
        b.glow(if cx.team { 151.0 } else { 101.0 }, 140.0, r(34.0 + 1.5 * (c * 11.0).sin()) as i32, 0xE08A3A, 0.75 * lit(t));
    }
    b.thin(a);
    l.b.show(&b, 0.0, 0.0);
    moon(&mut l.m, 104.0, keys(t, &[(0.4, 20.0), (1.15, 108.0), (1.4, 105.0), (7.05, 105.0), (7.6, 16.0)]) + 1.2 * (c * 1.4).sin());
    quilt(&mut l.m, c, keys(t, &[(0.55, 196.0), (1.35, 149.0), (7.0, 149.0), (7.75, 200.0)]));
    l.m.clear(0.0, 0.0, 160.0, 44.0);
}

// ---- who's in bed
/// A candle in its holder.
fn candle(x: &mut Px, px: f64, y: f64, c: f64, on: f64) {
    x.plate(px, y, &[(-10.0, -2.0), (10.0, -2.0), (7.0, 3.0), (-7.0, 3.0)], &tones(0xC9921A));
    x.ring_by(px + 12.0, y - 1.0, (3.0, 3.0), 0xC9921A, 2.0);
    x.rect(px - 3.0, y - 19.0, 6.0, 17.0, 0xC9BFA6);
    x.rect(px - 3.0, y - 19.0, 4.0, 17.0, 0xF5EFDC);
    x.rect(px - 3.0, y - 19.0, 1.0, 17.0, 0xFFFFFF);
    x.rect(px + 2.0, y - 15.0, 2.0, 5.0, 0xF5EFDC);
    x.rect(px, y - 21.0, 1.0, 2.0, 0x23252D);
    if on > 0.0 {
        let s = (c * 15.0).sin() * 0.6;
        x.oval(px + 0.5 + s * 0.5, y - 25.0, 3.0 * on, 5.0 * on, 0xFF9A2E);
        x.oval(px + 0.5, y - 24.0, 1.7 * on, 3.0 * on, 0xFFF1B8);
    }
}
/// The eyes squeeze shut and stretch up, then open slowly.
fn yawn(e: &mut Pair, t: f64, a: f64) {
    let y = keys(t, &[(a, 0.0), (a + 0.32, 1.0), (a + 0.72, 1.0), (a + 1.05, 0.0)]);
    e.open *= 1.0 - 0.9 * y;
    e.w *= 1.0 + 0.16 * y;
    e.y -= 9.0 * y;
    e.roll += 0.07 * y;
}
/// Somebody has been asleep for this long (s).
fn snore(x: &mut Px, px: f64, y: f64, ago: f64, bigger: f64) {
    for i in 0..3 {
        let u = ago / 1.3 - i as f64 / 3.0;
        if u >= 0.0 {
            let v = u % 1.0;
            x.words("Z", px + v * 13.0 + 2.0 * (v * 8.0).sin(), y - v * 30.0, if v < 0.35 { 1.0 } else { 2.0 } + bigger, blend(0xE8EAFF, 0x1A2046, v * v * 0.9), None, flat);
        }
    }
}
fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let bed = Spot { x: 372.0, y: 372.0, s: 0.56 };
    let mut p = path(t, &[(0.35, cx.home), (1.3, bed), (7.3, bed), (8.25, cx.home)]);
    p.y += 2.2 * (cx.c * 1.9).sin() * keys(t, &[(1.3, 0.0), (1.6, 1.0), (7.0, 1.0), (7.3, 0.0)]);
    yawn(&mut e, t, 2.7);
    e.lid = 0.34 * keys(t, &[(3.6, 0.0), (4.0, 1.0), (BLOW, 1.0), (BLOW + 0.2, 0.3), (7.0, 0.0)]);
    let blow = keys(t, &[(BLOW - 0.3, 0.0), (BLOW - 0.05, 1.0), (BLOW + 0.1, 1.0), (BLOW + 0.35, 0.0)]);
    e.x -= 11.0 * blow + 4.0 * keys(t, &[(BLOW - 0.6, 0.0), (BLOW - 0.35, -1.0), (BLOW - 0.25, 0.0)]);
    e.y += 4.0 * blow + 4.0 * keys(t, &[(1.7, 0.0), (1.95, -1.0), (2.5, -1.0), (2.7, 0.0)]);
    e.h = 1.0 - 0.42 * blow;
    // (it peeps at the one that's still reading)
    let peep = if cx.team { keys(t, &[(6.12, 0.0), (6.25, 1.0), (6.6, 1.0), (6.75, 0.0)]) } else { 0.0 };
    e.open *= 1.0 - 0.94 * keys(t, &[(BLOW + 0.35, 0.0), (BLOW + 0.75, 1.0), (7.05, 1.0), (7.35, 0.0)]) * (1.0 - 0.55 * peep);
    e.x -= 13.0 * peep;
    e.joyful(t, 7.5, 8.2, 8.0);
    let mut a = Actor::at(p, e, Whose::Lead);
    let (team, c) = (cx.team, cx.c);
    a.over = Some(Box::new(move |x| {
        wear(x, &nightcap(PURPLE, LINEN), cl((t - 1.1) / 0.35).min(1.0 - cl((t - 7.2) / 0.35)));
        don_from(x, &EYES, worn(t, 1.0, 6.95, 0), 12.0, |x| {
            let (px, y, smoke) = if team { (111.0, 112.0, (4.0, 86.0)) } else { (32.0, 104.0, (-5.0, 78.0)) };
            candle(x, px, y, c, lit(t));
            if t > BLOW {
                x.steam(t, BLOW + 0.02, (if team { px } else { 36.0 }, smoke.1), (smoke.0, -20.0), 0.8, 7, [0xC9CBDA, 0x8D8FA8], 3.0);
            }
        });
        if t > 5.9 && t < 7.0 {
            snore(x, 62.0, 40.0, t - 5.9, 0.0);
        }
    }));
    a
}
/// Everyone in a row in the one bed. The yawn goes along it; the second is asleep already, and the first reads on by torch till
/// it's caught.
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    let many = l.len() as f64;
    let gap = if many > 1.0 { (248.0 / (many - 1.0)).min(66.0) } else { 0.0 };
    let first = if many > 1.0 { 288.0 - gap * (many - 1.0) } else { 250.0 };
    for (i, q) in l.iter_mut().enumerate() {
        let (n, c) = (i as f64, HATS[i]);
        let (along, w) = (many - 1.0 - n, worn(t, 1.15, 7.15, i));
        let k = keys(t, &[(0.45 + n * 0.08, 0.0), (1.35 + n * 0.08, 1.0), (7.35 + n * 0.05, 1.0), (8.2 + n * 0.05, 0.0)]);
        q.near(cx, i, k, first + gap * n, 390.0 + 2.2 * (cx.c * 1.9 + n * 0.4).sin() * k, 0.32, 0.0, 1);
        q.e.joy = 0.0;
        let (asleep, late) = (i == 1, i == 0);
        if asleep {
            q.e.open *= 1.0 - 0.94 * keys(t, &[(1.35, 0.0), (1.75, 1.0), (7.0, 1.0), (7.3, 0.0)]);
        } else {
            q.e.x += 8.0 * k * keys(t, &[(1.6, 0.0), (1.9, 1.0), (2.8, 1.0), (3.0, 0.0)]);
            yawn(&mut q.e, t, 3.15 + along * 0.2);
            q.e.lid = 0.3 * keys(t, &[(3.9, 0.0), (4.3, 1.0), (BLOW, 1.0), (DAWN, 0.0)]);
            let wakes = [(7.0 + n * 0.06, 1.0), (7.3 + n * 0.06, 0.0)];
            let shut = if late {
                keys(t, &[(BLOW, 0.0), (BLOW + 0.3, 1.0), (5.8, 1.0), (5.95, 0.0), (6.42, 0.0), (6.5, 1.0), wakes[0], wakes[1]])
            } else {
                keys(t, &[(BLOW + 0.05 + along * 0.05, 0.0), (BLOW + 0.4 + along * 0.05, 1.0), wakes[0], wakes[1]])
            };
            q.e.open *= 1.0 - 0.94 * shut;
            if late {
                if t > 5.75 && t < 6.6 {
                    q.e.lid = 0.0;
                }
                q.e.y += 9.0 * keys(t, &[(5.95, 0.0), (6.05, 1.0), (6.3, 1.0), (6.4, 0.0)]);
                q.e.x += 8.0 * ((t - 5.95) * 14.0).sin() * keys(t, &[(5.95, 0.0), (6.05, 1.0), (6.3, 1.0), (6.35, 0.0)]);
            }
        }
        q.e.joyful(t, 7.45, 8.3, 8.0);
        let book = if late { keys(t, &[(5.72, 0.0), (5.92, 1.0), (6.4, 1.0), (6.55, 0.0)]) } else { 0.0 };
        if book > 0.0 {
            q.under = Some(Box::new(move |x| x.glow(80.0, 92.0, 46, 0xFFE08A, 0.8 * book)));
        }
        let (e, ago) = (q.e, cx.c - 1.9);
        q.over = Some(Box::new(move |x| {
            don(x, &e, w, |x| x.stamp(&nightcap(c, LINEN), 80.0, 80.0));
            if asleep && t > 1.9 && t < 7.0 {
                snore(x, 78.0, 40.0, ago, 1.0);
            }
            don_from(x, &EYES, book, 12.0, |x| {
                x.plate(80.0, 98.0, &[(-20.0, -2.0), (0.0, 1.0), (0.0, 15.0), (-20.0, 12.0)], &tones(0xB8324A));
                x.plate(80.0, 98.0, &[(0.0, 1.0), (20.0, -2.0), (20.0, 12.0), (0.0, 15.0)], &tones(0xB8324A));
                for j in 0..3 {
                    x.rect(64.0, 101.0 + j as f64 * 3.0, 13.0, 1.0, 0xF5EFDC);
                    x.rect(84.0, 101.0 + j as f64 * 3.0, 13.0, 1.0, 0xF5EFDC);
                }
            });
        }));
    }
}
