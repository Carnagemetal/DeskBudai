//! One Clean Cut: the chat goes black and white like an old film. A long pause in the tall grass, one slash, and nothing falls
//! until the sword clicks home. Then the colours come back. Two of the others have come along, one with a staff and one who sweeps
//! up afterwards; the rest sit under straw hats with baskets of petals.

use super::t01::{OUT, SKIN, WEAR, chat_only, cut, field_row, fits, hat_drop, lane, paw, sit, steps, tune, upto, wind, wipe};
use super::*;
use crate::grp::update::Noise::*;
use std::rc::Rc;

const PX: f64 = 364.0;
const PY: f64 = 408.0;
/// The slash, and the click that everything waits for.
const CUT: f64 = 3.55;
const CLICK: f64 = 5.0;
const PETALS: [C; 4] = [0xFFD3E0, 0xFFB3CB, 0xF68FB2, 0xFFF0F4];

pub const SCENE: Scene = Scene {
    id: "T2",
    name: "One Clean Cut",
    when: When::Clear,
    len: |_| 9.0,
    sounds,
    paint,
    words,
    actor,
    team: Some(team),
    over_team: Some(shelf_petals),
    top: Some(|t, _, g| g.grey(faded(t))),
    ..USUAL
};

fn sounds(_: &Cx) -> Notes {
    let mut l = wind(0.4, 3.1, 0.05);
    l.extend(wind(5.0, 7.4, 0.06));
    let (a, b) = (CUT * 1000.0, CLICK * 1000.0);
    l.extend([
        (2700.0, 2300.0, 1500.0, 40.0, 0.18, Hiss),
        (2700.0, 900.0, 500.0, 60.0, 0.12, Sine),
        (a - 60.0, 3000.0, 5400.0, 130.0, 0.14, Hiss),
        (a, 2700.0, 4300.0, 460.0, 0.12, Sine),
        (a + 20.0, 4000.0, 3800.0, 800.0, 0.06, Sine),
    ]);
    l.extend([(4400.0, 1300.0, 2600.0, 500.0, 0.05, Hiss), (b, 1900.0, 1200.0, 35.0, 0.2, Hiss), (b + 20.0, 700.0, 300.0, 80.0, 0.2, Sine)]);
    l.extend(upto(4.0).map(|i| (5450.0 + i * 90.0, 300.0, 120.0, 200.0, 0.14, Sine)));
    l.extend(tune(6.6, &[440.0, 494.0, 659.0, 587.0, 494.0], 0.08, 190.0, Sine));
    l
}
/// Where the cut goes through, this far down.
fn cut_at(y: f64) -> f64 {
    225.0 - 0.683 * (y - 160.0)
}
/// How much of the colours is gone.
fn faded(t: f64) -> f64 {
    keys(t, &[(0.3, 0.0), (1.0, 1.0), (6.35, 1.0), (7.2, 0.0)])
}
/// Time in the grass: it all but stops from the long pause to the click.
fn slow(t: f64) -> f64 {
    if t < 3.1 {
        t
    } else if t < CLICK {
        3.1 + (t - 3.1) * 0.05
    } else {
        3.195 + (t - CLICK)
    }
}
fn grey(c: C) -> C {
    let [_, q, g, b] = c.to_be_bytes().map(f64::from);
    r(q * 0.3 + g * 0.59 + b * 0.11) as C * 0x010101
}

// ---- the place
fn petal(x: &mut Px, i: f64, t: f64, col: impl Fn(C) -> C) {
    let vx = 9.0 + 13.0 * rnd(i + 8.0);
    let vy = 11.0 + 10.0 * rnd(i + 4.0);
    let px = 170.0 - (rnd(i + 3.0) * 190.0 + t * vx) % 190.0;
    let py = 44.0 + (rnd(i + 5.0) * 145.0 + t * vy) % 145.0 + 4.0 * (t * 2.0 + i).sin();
    let f = (t * 5.0 + i * 2.0).sin();
    x.rect(px, py, if f > 0.2 { 3.0 } else { 2.0 }, if f > -0.4 { 2.0 } else { 1.0 }, col(PETALS[(i % 3.0) as usize]));
    if f > 0.2 {
        x.dot(px, py, col(0xFFFFFF));
    }
}
/// The old cherry tree on the right; `shake`: how hard it shivers.
fn tree(x: &mut Px, t: f64, shake: f64) {
    let bark = tones(0x4A3038);
    for j in upto(112.0) {
        let u = j / 112.0;
        let px = 156.0 - 22.0 * u * u - 4.0 * (u * 7.0).sin();
        let w = 9.0 - 5.0 * u;
        x.rect(px - w / 2.0, 189.0 - j, w, 1.0, bark[1]);
        x.rect(px - w / 2.0, 189.0 - j, 1.5, 1.0, bark[3]);
        if j % 7.0 < 2.0 {
            x.rect(px - w / 2.0 + 2.0, 189.0 - j, w * 0.4, 1.0, bark[0]);
        }
    }
    x.line_by(140.0, 92.0, 112.0, 62.0, bark[1], 3.0);
    x.line_by(136.0, 78.0, 150.0, 54.0, bark[1], 3.0);
    x.line_by(124.0, 74.0, 100.0, 66.0, bark[1], 2.0);

    // the blossom, from the back to the front
    for (layer, many) in [(0.0, 60.0), (1.0, 170.0), (2.0, 130.0)] {
        for i in upto(many) {
            let a = rnd(i + 3.0 + layer * 70.0) * TAU;
            let far = rnd(i + 44.0 + layer * 90.0).sqrt();
            let px = 135.0 + 31.0 * a.cos() * far + shake * (t * 30.0 + i).sin();
            let py = 58.0 + 17.0 * a.sin() * far + 7.0 * ((px - 130.0) / 17.0).cos() * -0.6 + 4.0 + (t * 1.3 + i).sin() * 0.6;
            if layer == 0.0 {
                x.disc(px, py, 5.0, if i % 2.0 != 0.0 { 0xA85A7C } else { 0x8C4668 });
            } else {
                let c = if layer == 1.0 { if i % 3.0 != 0.0 { 0xE888AA } else { 0xD26C92 } } else { if i % 4.0 != 0.0 { 0xFFC4D6 } else { 0xFFE9F0 } };
                x.rect(px - 1.0, py, 3.0, 1.0, c);
                x.rect(px, py - 1.0, 1.0, 3.0, c);
            }
        }
    }
}
/// `many` blades of grass along `base`, up to `high`, in a wind of `blow`.
#[allow(clippy::too_many_arguments)]
fn grass(x: &mut Px, base: f64, high: f64, t: f64, blow: f64, cols: [C; 3], many: f64, seed: f64) {
    for i in upto(many) {
        let px = (i + rnd(i + seed)) * 160.0 / many;
        let tall = high * (0.55 + 0.55 * rnd(i + seed + 9.0));
        let bend = (2.0 + 7.0 * blow) * (0.7 + 0.5 * (t * (1.5 + blow * 2.2) - px * 0.05 + rnd(i + seed) * 1.2).sin());
        for j in upto(tall) {
            let u = j / tall;
            x.dot(px - bend * u * u, base - j, blend(cols[0], cols[1], u));
        }
        if i % 5.0 == 0.0 {
            for q in upto(4.0) {
                x.rect(px - bend - q * 0.8, base - tall + q * 0.7, 2.0, 1.0, cols[2]);
            }
        }
    }
}
/// The sky at dusk, `lit` as it gets light again; the moon, clouds and hills.
fn sky(b: &mut Px, t: f64, lit: f64) {
    const NIGHT: [C; 8] = [0x141B38, 0x1B2243, 0x26294E, 0x353157, 0x4A3A5E, 0x664664, 0x8A5868, 0xB4746A];
    const DAY: [C; 8] = [0x3A4C86, 0x5560A0, 0x7C72B0, 0xA884B4, 0xD49AB0, 0xF0B0A4, 0xFAC8A0, 0xFFDDA8];
    let l: [C; 8] = std::array::from_fn(|i| blend(NIGHT[i], DAY[i], lit * 0.75));
    b.bands(160.0, 44.0, 172.0, &l);
    b.glow(133.0, 107.0, 34, 0xE8A080, 0.4);
    b.disc(133.0, 107.0, 20.0, 0xF6D2A8);
    b.disc(132.0, 106.0, 18.0, 0xFFF0D0);
    let cloud = blend(0x4A4468, 0xFFD8C0, lit * 0.6);
    for i in upto(4.0) {
        let px = (i * 61.0 + t * 4.0) % 230.0 - 60.0;
        b.rect(px, 70.0 + i * 22.0, 52.0, 2.0, cloud);
        b.rect(px + 10.0, 68.0 + i * 22.0, 28.0, 2.0, cloud);
    }
    for px in upto(160.0) {
        let h = 11.0 * (px / 37.0 + 1.2).sin() + 5.0 * (px / 15.0).sin() + 18.0;
        b.rect(px, 172.0 - h, 1.0, h + 2.0, 0x3E3A5C);
        let q = 6.0 * (px / 25.0 + 4.0).sin() + 4.0 * (px / 11.0).sin() + 9.0;
        b.rect(px, 172.0 - q, 1.0, q + 2.0, 0x2C3048);
    }
    b.rect(0.0, 171.0, 160.0, 20.0, 0x26352E);
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    if !(0.5..=8.5).contains(&t) {
        return;
    }
    let on = keys(t, &[(0.55, 0.0), (1.35, 1.0), (7.5, 1.0), (8.4, 0.0)]);
    let k = faded(t);
    let col = |c: C| blend(c, grey(c), k);
    let now = slow(t);
    let gust = if t > CLICK { (-(t - CLICK) * 1.2).exp() } else { 0.0 };
    let blow = if t < 3.1 {
        0.4 + 0.3 * (t * 0.9).sin()
    } else if t < CLICK {
        0.12
    } else {
        0.3 + 0.7 * gust
    };
    sky(&mut l.b, now, ease((t - 6.0) / 1.2));
    tree(&mut l.b, now, gust * 1.5);
    grass(&mut l.b, 189.0, 24.0, now, blow, [0x1E2E2A, 0x5E7E4E, 0xC8C88A], 110.0, 3.0);
    wipe(&mut l.b, on);
    grass(&mut l.f, 190.0, 13.0 * on, now, blow, [col(0x101A18), col(0x3E5A3A), col(0x9AA86A)], 70.0, 50.0);
    let many = 26.0 + r(50.0 * ease((t - CLICK) / 0.6));
    for i in upto(many).filter(|i| on > rnd(i + 11.0) * 0.9) {
        petal(if i % 3.0 != 0.0 { &mut l.f } else { &mut l.m }, i, now, col);
    }
    // the petal that settles on the hat
    if t > 5.7 && t < 7.6 {
        let u = ease((t - 5.7) / 1.0);
        let px = mix(152.0, PX / 2.8, u) + 7.0 * (u * 9.0).sin() * (1.0 - u);
        let py = mix(70.0, PY / 2.8 - 24.0, u);
        l.f.rect(px - 1.0, py, 4.0, 2.0, col(0xFFB3CB));
        l.f.rect(px - 1.0, py, 2.0, 1.0, col(0xFFFFFF));
    }
    old_film(&mut l.f, t, k * on);
    slash(l, t - CUT);
    chat_only(l);
}
/// Grain, and now and then a scratch.
fn old_film(f: &mut Px, t: f64, k: f64) {
    if k <= 0.3 {
        return;
    }
    let q = (t * 12.0).floor();
    for i in upto(60.0) {
        let (c, a) = if i % 2.0 != 0.0 { (0xFFFFFF, 0.16) } else { (0, 0.3) };
        f.rect_a(rnd(q * 13.0 + i) * 160.0, 44.0 + rnd(q * 7.0 + i * 3.0) * 145.0, 1.0, 1.0, c, a);
    }
    if rnd(q) > 0.5 {
        f.rect_a(rnd(q + 5.0) * 160.0, 44.0, 1.0, 145.0, 0xFFFFFF, 0.1);
    }
}
/// `c` after the cut: a black blink, the white stroke, and the fine line it leaves.
fn slash(l: &mut Layers, c: f64) {
    if c > -0.05 && c < 0.06 {
        l.f.rect(0.0, 44.0, 160.0, 145.0, 0x050505);
    }
    let u = c / 0.6;
    for y in (44..189).map(f64::from) {
        let x = cut_at(y * CP) / CP;
        if c > 0.0 && u < 1.0 {
            let w = if c < 0.06 { 5.0 } else { (6.0 * (1.0 - u).powi(2) * (PI * (y - 44.0) / 145.0).sin()).max(1.0) };
            if cl(c / 0.05) * 145.0 > 189.0 - y && (u < 0.7 || (y + r(u * 40.0)) % 3.0 != 0.0) {
                l.f.rect(x - w / 2.0, y, w, 1.0, 0xFFFFFF);
            }
        }
        if c > 0.06 && c < 1.45 && y % 2.0 != 0.0 {
            l.m.dot(x, y, 0x8A8A8A);
        }
    }
}

/// Every message is cut in two; the halves slip, and fall.
fn words(t: f64, _: &Cx, g: &mut G) {
    if t < CUT {
        return g.all();
    }
    for i in (0..4).filter(|i| g.has(*i)).collect::<Vec<_>>() {
        let n = i as f64;
        for s in [-1.0, 1.0] {
            let u = (t - CLICK - 0.28 - n * 0.1 - if s > 0.0 { 0.06 } else { 0.0 }).max(0.0);
            let slip = if s > 0.0 { 16.0 } else { -3.0 } * ease((t - CLICK) / 0.3);
            let (dx, dy) = (-0.56 * slip + s * (26.0 + 12.0 * rnd(n)) * u * 1.2, 0.83 * slip + 780.0 * u * u);
            if dy > 470.0 {
                continue;
            }
            g.with(|g| {
                g.shift(dx, dy);
                g.about(if s < 0.0 { 100.0 } else { 240.0 }, CHAT[i].y + 30.0, s * (0.35 + 0.4 * rnd(n + 4.0)) * u * 1.6, 1.0);
                half(g, i, s < 0.0);
            });
        }
    }
    g.empty(keys(t, &[(8.0, 0.0), (8.6, 1.0)]));
}
/// What's on one side of the cut, in strips.
fn half(g: &mut G, i: usize, left: bool) {
    let (x, y, w, h) = g.place(i);
    let many = (h / 8.0).ceil().max(1.0);
    for j in upto(many) {
        let at = cl((cut_at(y + (j + 0.5) / many * h) - x) / w);
        g.part(i, if left { (0.0, j / many, at, 1.0 / many) } else { (at, j / many, 1.0 - at, 1.0 / many) });
    }
}
/// Petals fly up from the baskets on the shelf and fall into the chat.
fn shelf_petals(t: f64, cx: &Cx, g: &mut G) {
    for (n, s) in cx.seats.iter().enumerate().skip(2) {
        let i = n as f64;
        for q in upto(16.0) {
            let u = (t - CLICK - 0.15 - q * 0.085) / 1.5;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let x = s.x + (rnd(q + i * 9.0) - 0.5) * 70.0 + 18.0 * (u * 7.0 + q).sin();
            let y = s.y + 24.0 - if u < 0.34 { 26.0 * ((u * 3.0).min(1.0) * PI).sin() } else { 0.0 } + 150.0 * u * u;
            g.rect(r(x / CP) * CP, r(y / CP) * CP, if (t * 6.0 + q).sin() > 0.0 { 8.4 } else { 5.6 }, if u > 0.92 { 2.8 } else { 5.6 }, PETALS[q as usize % 3]);
        }
    }
}

// ---- clothes
fn straw_hat() -> Rc<Pic> {
    pic("t2kasa", 56, 24, (28.0, 16.0), |x| {
        let c = [0x5E4A22, 0x8A6E36, 0xC8A860, 0xE8CE8A];
        for j in upto(13.0) {
            let w = 4.0 + j * 3.4;
            x.rect(-w / 2.0, j - 13.0, w, 1.0, c[2]);
            x.rect(w * 0.12, j - 13.0, w * 0.38, 1.0, c[1]);
            x.rect(-w / 2.0, j - 13.0, (w * 0.16).max(1.0), 1.0, c[3]);
            if j % 3.0 == 2.0 {
                for i in steps(0.0, w, 4.0) {
                    x.dot(i - w / 2.0, j - 13.0, c[0]);
                }
            }
        }
        x.rect(-23.0, 0.0, 46.0, 2.0, 0x3A2C14);
        x.rect(-23.0, 0.0, 46.0, 1.0, 0x8A6E36);
    })
}
/// The pale edges of a robe's collar, `long` down.
fn collar(x: &mut Px, long: f64) {
    for j in upto(long) {
        let w = 8.5 - j * 0.42;
        if w > 0.0 {
            x.rect(-w, j, 2.0, 1.0, 0xF2EDE0);
            x.rect(w - 1.0, j, 2.0, 1.0, 0xC4BCA8);
        }
    }
}
fn robe() -> Rc<Pic> {
    pic("t2robe", 72, 42, (36.0, 2.0), |x| {
        x.plate(0.0, 0.0, &[(-9.0, 0.0), (9.0, 0.0), (24.0, 8.0), (31.0, 36.0), (-31.0, 36.0), (-24.0, 8.0)], &tones(0x3A4778));
        collar(x, 24.0);
        x.rect(-29.0, 25.0, 58.0, 5.0, 0xA83A3A);
        x.rect(-29.0, 25.0, 58.0, 1.0, 0xD86A5A);
    })
}
fn small_robe(c: C) -> Rc<Pic> {
    pic(&format!("t2r{c}"), 72, 42, (36.0, 2.0), |x| {
        x.plate(0.0, 0.0, &[(-9.0, 0.0), (9.0, 0.0), (21.0, 8.0), (25.0, 36.0), (-25.0, 36.0), (-21.0, 8.0)], &tones(blend(c, 0x1A2038, 0.35)));
        collar(x, 22.0);
    })
}
/// A dark face for the eyes, `k` of its width, this much lower.
fn face(x: &mut Px, k: f64, low: f64) {
    for j in upto(20.0) {
        let q = 32.0 * k * (if j < 15.0 { 1.0 } else { 1.0 - 0.09 * (j - 14.0) });
        x.rect(80.0 - q / 2.0, 72.0 + j + low, q, 1.0, if j < 4.0 { 0x0A0810 } else { 0x1A1420 });
    }
}

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let k = keys(t, &[(0.35, 0.0), (1.15, 1.0), (7.65, 1.0), (8.4, 0.0)]);
    let p = cx.go(k, PX, PY, OUT, 0.0);
    let mut e = EYES;
    e.open = mix(1.0, 0.4, keys(t, &[(1.5, 0.0), (2.0, 1.0), (5.15, 1.0), (5.5, 0.0)]));
    if t > CUT - 0.1 && t < CUT + 0.8 {
        e.open *= mix(1.0, 0.35, keys(t, &[(CUT - 0.1, 0.0), (CUT, 1.0), (CUT + 0.5, 1.0), (CUT + 0.8, 0.0)]));
    }
    e.blink(t, 2.35);
    e.x += keys(t, &[(5.3, 0.0), (5.5, -7.0), (5.9, -7.0), (6.2, 3.0), (6.6, 0.0)]);
    e.y -= 6.0 * keys(t, &[(5.95, 0.0), (6.2, 1.0), (6.6, 1.0), (6.8, 0.0)]);
    e.joyful(t, 6.75, 7.5, 5.0);

    e.size *= mix(1.0, 0.56, k);
    let by = keys(t, &[(0.85, 60.0), (1.35, 0.0), (7.4, 0.0), (7.85, 60.0)]);
    let row = field_row(p.y, p.s);
    let mut a = Actor::at(p, e, Whose::Lead);
    a.under = Some(Box::new(move |x| {
        if by <= 58.0 {
            x.stamp(&robe(), 80.0, 95.0 + by);
            face(x, 1.0, by);
            cut(x, row);
        }
    }));
    a.over = Some(Box::new(move |x| {
        if by < 58.0 {
            sword(x, t, by);
            cut(x, row);
        }
        let hy = keys(t, &[(1.0, -90.0), (1.5, 0.0), (7.45, 0.0), (7.85, -110.0)]);
        if hy > -88.0 || t > 7.4 && hy > -108.0 {
            x.stamp(&straw_hat(), 80.0, 72.0 + hy);
        }
    }));
    a
}
/// The scabbard to the right, and the sword in it, a thumb's width out of it, swung, or on its way back.
fn sword(x: &mut Px, t: f64, by: f64) {
    let hx = 64.0 + keys(t, &[(2.9, 0.0), (3.4, 3.0), (CUT + 0.04, -3.0), (4.3, -3.0), (4.9, 0.0)]);
    let hy = 111.0 + by;
    let out = (CUT..4.35).contains(&t);
    let back = if t >= 4.35 { 1.0 - ease((t - 4.35) / 0.62) } else { 0.0 };
    let thumb = if t > 2.7 { 2.0 } else { 0.0 };
    for i in upto(34.0) {
        x.rect(hx + 3.0 + i, hy + 1.0 + i * 0.5, 2.0, 3.0, if i % 9.0 == 0.0 { 0xC8A860 } else { 0x3A1A20 });
    }
    x.rect(hx + 3.0, hy, 2.0, 5.0, 0xE8CE8A);
    let hand = if out {
        x.line_by(hx - 12.0, hy - 2.0, hx - 48.0, hy + 13.0, 0xFFFFFF, 2.0);
        x.line(hx - 12.0, hy - 1.0, hx - 47.0, hy + 14.0, 0x9AA0B0);
        x.line_by(hx - 2.0, hy - 6.0, hx - 12.0, hy - 2.0, 0x2A2030, 3.0);
        x.rect(hx - 13.0, hy - 5.0, 2.0, 6.0, 0xF2E6C0);

        (hx - 9.0, hy - 4.0)
    } else if back > 0.0 {
        let ax = hx + 2.0 - 22.0 * back;
        let ay = hy - 11.0 * back;
        x.line_by(hx + 3.0, hy + 1.0, ax, ay, 0xFFFFFF, 2.0);
        x.line_by(ax, ay, ax - 14.0, ay - 7.0, 0x2A2030, 3.0);
        x.rect(ax - 1.0, ay - 3.0, 2.0, 6.0, 0xF2E6C0);

        (hx - 6.0 - 22.0 * back, hy - 5.0 - 11.0 * back)
    } else {
        for i in upto(16.0) {
            x.rect(hx - i - thumb, hy - i * 0.5, 2.0, 3.0, if i % 4.0 < 2.0 { 0x2A2030 } else { 0xD8D0C0 });
        }
        x.rect(hx - thumb, hy - 2.0, 2.0, 6.0, 0xF2E6C0);
        if thumb > 0.0 && t < 3.1 {
            x.rect(hx + 1.0, hy, 2.0, 3.0, 0xFFFFFF);
        }
        if t > 2.7 && t < 2.95 {
            x.spark(hx + 1.0, hy, r(5.0 * (1.0 - (t - 2.7) / 0.25)), 0xFFFFFF);
        }
        if t > CLICK - 0.02 && t < CLICK + 0.25 {
            x.spark(hx + 2.0, hy, r(7.0 * (1.0 - (t - CLICK) / 0.25)), 0xFFFFFF);
        }

        (hx - 10.0 - thumb, hy - 5.0)
    };
    x.rect(hand.0, hand.1, 7.0, 6.0, 0xE0B088);
    x.rect(hand.0, hand.1, 7.0, 1.0, 0xF8D8B8);
}

// ---- the others
/// The first one's straw hat, which was in the way: `u` after it was cut, its halves part and fall.
fn halved_hat(x: &mut Px, u: f64) {
    if u >= 1.1 {
        return;
    }
    let late = (u - 0.25).max(0.0);
    for q in [-1.0, 1.0] {
        x.with(|x| {
            x.only(if q < 0.0 { 0.0 } else { 81.0 }, 0.0, 81.0, 160.0);
            x.shift(r(q * (4.0 * ease(u / 0.2) + 34.0 * late)), r(120.0 * late * late - 16.0 * late));
            x.stamp(&straw_hat(), 80.0, 72.0);
        });
    }
}
/// A staff, held up, or struck out sideways (`st` 0 to 1).
fn staff(x: &mut Px, by: f64, st: f64) {
    let (s, c) = mix(-1.25, 2.75, st).sin_cos();
    let (y, tall) = (112.0 + by, if st > 0.02 { 14.0 } else { 32.0 });
    x.line_by(94.0, y, 94.0 + c * 32.0, y + s * tall, 0x8A6A3E, 3.0);
    x.line(94.0, y - 1.0, 94.0 + c * 31.0, y - 1.0 + s * tall, 0xC8A468);
    paw(x, 94.0, y, SKIN);
}
/// A broom, sweeping this much.
fn broom(x: &mut Px, t: f64, by: f64, sweep: f64) {
    let foot = 108.0 + 9.0 * ((t - 6.0) * 4.2).cos() * sweep;
    x.line_by(100.0, 92.0 + by, foot, 124.0 + by, 0x8A6A3E, 2.0);
    for q in steps(-5.0, 5.0 + 0.001, 1.0) {
        x.line(foot, 122.0 + by, foot + q, 134.0 + by, if q % 2.0 != 0.0 { 0xC8A468 } else { 0x9A7A44 });
    }

    paw(x, 101.0, 100.0 + by, SKIN);
    paw(x, 104.0, 110.0 + by, SKIN);
    if sweep > 0.1 {
        for q in upto(12.0) {
            x.rect(foot + 10.0 + rnd(q) * 18.0, 124.0 - rnd(q + 4.0) * 7.0 + 2.0 * (t * 9.0 + q).sin(), 4.0, 2.0, if q % 3.0 != 0.0 { 0xF0F1F6 } else { 0x8C6ADF });
        }
    }
}
fn basket(x: &mut Px, y: f64, c: C) {
    x.rect(69.0, y, 22.0, 10.0, blend(c, 0x2A1A10, 0.3));
    for q in upto(7.0) {
        x.rect(69.0 + q * 3.0 + q % 2.0, y + 2.0, 2.0, 7.0, light(c, 0.2));
    }
    x.rect(68.0, y - 1.0, 24.0, 2.0, light(c, 0.4));
    for q in upto(7.0) {
        x.rect(70.0 + q * 3.0, y - 3.0 - q % 2.0, 3.0, 2.0, PETALS[(q % 3.0) as usize]);
    }
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (n, q) in l.iter_mut().enumerate() {
        let (i, c, down) = (n as f64, WEAR[n], n < 2);
        let k = if down { keys(t, &[(0.5 + 0.12 * i, 0.0), (1.45 + 0.12 * i, 1.0), (7.35 + 0.1 * i, 1.0), (8.35 + 0.1 * i, 0.0)]) } else { 0.0 };
        let dressed = if down { k } else { keys(t, &[(0.7 + 0.08 * i, 0.0), (1.1 + 0.08 * i, 1.0), (7.3, 1.0), (7.8, 0.0)]) };
        let hy = hat_drop(t, if down { 1.25 } else { 0.9 }, 7.25, 0.08 * i);
        let by = keys(t, &[(1.0 + 0.1 * i, 60.0), (1.45 + 0.1 * i, 0.0), (7.15, 0.0), (7.5, 60.0)]);
        let sweep = if n == 1 { keys(t, &[(5.75, 0.0), (6.0, 1.0), (7.0, 1.0), (7.15, 0.0)]) } else { 0.0 };
        sit(q, dressed, if down { 0.5 } else { fits(cx, 47.0, 0.5) }, 0.58);
        if down {
            let (h, x, y) = (cx.seats[n], [66.0, 168.0][n], [474.0, 484.0][n]);
            if t > 5.0 && k < 1.0 {
                (q.x, q.y) = (mix(h.x, x, k), mix(h.y, y, k));
            } else {
                lane(q, h, k, x + sweep * 47.0 * (0.5 + 0.5 * ((t - 6.0) * 4.2).sin()), y, 560.0);
            }
            if t > 1.4 && t < CUT + 0.3 {
                q.e.open *= 0.5;
            }
        } else {
            let bow = hill(t, 6.7 + 0.1 * i, 7.3 + 0.1 * i);
            q.e.open *= 1.0 + 0.12 * keys(t, &[(CUT, 0.0), (CUT + 0.1, 1.0), (4.3, 1.0), (4.8, 0.0)]);
            q.y += 9.0 * bow;
            q.e.y += 8.0 * bow;
        }
        if n == 0 {
            // (it can't believe its hat)
            let w = keys(t, &[(CLICK + 0.15, 0.0), (CLICK + 0.3, 1.0), (6.3, 1.0), (6.6, 0.0)]);
            q.e.open = mix(q.e.open, 1.1, w) * (1.0 - 0.9 * bump(t, 5.5, 5.75));
            q.e.y -= 6.0 * w;
            q.e.joyful(t, 6.65, 7.2, 6.0);
        }
        let row = if down { field_row(q.y, q.s) } else { 160.0 };
        q.under = Some(Box::new(move |x| {
            if by > 58.0 {
                return;
            }
            if down {
                x.stamp(&small_robe(c), 80.0, 95.0 + by);
                face(x, 1.0, by);
                cut(x, row);
            } else {
                face(x, cl(1.0 - by / 40.0), 0.0);
            }
        }));
        q.over = Some(Box::new(move |x| {
            if by < 58.0 {
                match n {
                    0 => staff(x, by, keys(t, &[(CUT + 0.12, 0.0), (CUT + 0.24, 1.0), (CLICK + 0.1, 1.0), (CLICK + 0.4, 0.0)])),
                    1 => broom(x, t, by, sweep),
                    _ => {}
                }
            }
            cut(x, row);
            if n == 0 && t > CLICK + 0.12 {
                halved_hat(x, t - CLICK - 0.12);
            } else if hy > -108.0 {
                x.stamp(&straw_hat(), 80.0, 72.0 + hy - if down { 0.0 } else { 4.0 * hill(t, CLICK + 0.1, CLICK + 0.5) });
            }
            if !down && by < 50.0 {
                basket(x, 100.0 + by, c);
            }
        }));
    }
}
