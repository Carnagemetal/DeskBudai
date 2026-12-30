//! Coast Road: a drive at sunset. The messages stand by the road as hoardings and whip past, one by one, till the car goes
//! through the checkpoint and off into the night. Two of the others have cars of their own, one flies a banner along, and the
//! rest wave the flags at the finish.

use super::*;
use crate::grp::update::Noise::*;
use crate::grp::update::pen::{PURE, WHITE};
use crate::grp::update::theme::gear::face;
use crate::grp::update::theme;
use std::rc::Rc;
use std::sync::LazyLock;
use super::stage::Al;

pub const SCENE: Scene = Scene {
    id: "T12",
    name: "Coast Road",
    when: When::Clear,
    len: |_| 9.5,
    free: true,
    sounds,
    shake: |t| PASS.iter().filter(|a| t > **a).map(|a| 1.7 * (-9.0 * (t - a)).exp()).sum(),
    paint,
    words,
    actor,
    team: Some(team),
    shelf: Some(shelf),
    ..USUAL
};

// ------------------------------------------------------- dressed-up Companions, as in several of these ---

/// How big somebody is in the scene, so that the squares of a hat are as big as the stage's.
pub const GS: f64 = 0.896;
/// The others' clothes.
pub const CLOTHES: [C; 5] = [0x2E8F6B, 0xC9822A, 0x3E6CB0, 0x7E5BC8, 0xC8523E];
/// The same, as bright as eyes are.
pub const BRIGHT: [C; 5] = [0x7FE0A8, 0xF5BC5D, 0x94BEFF, 0xC6A6FF, 0xFF9E8C];
/// How big the others are drawn in their seats once they're dressed (with smaller eyes, so that these look the same).
fn seated(cx: &Cx, i: usize) -> f64 {
    let s = match cx.others() {
        5.. => 0.42,
        4 => 0.48,
        _ => 0.54,
    };
    s * cx.seats[i].s / 0.32
}
impl Actor<'_> {
    /// One of the others, `w` dressed and `k` of the way from its seat to square (px, py), where it's `s` big. The way arches.
    #[allow(clippy::too_many_arguments)]
    pub fn place(&mut self, cx: &Cx, i: usize, w: f64, k: f64, (px, py): (f64, f64), s: f64, arc: f64) {
        let sk = seated(cx, i);
        self.put(cx.go_mate(i, k, px * CP, py * CP, s, arc));
        self.s = mix(mix(cx.seats[i].s, s * 0.62, k), mix(sk, s, k), w);
    }
    /// Just dressed, in its seat.
    pub fn stay(&mut self, cx: &Cx, i: usize, w: f64) {
        self.place(cx, i, w, 0.0, (0.0, 0.0), 0.5, 0.0);
    }
}
/// The squares where the middle of a pair of eyes is, in a picture of clothes.
pub fn middle(e: &Pair) -> (f64, f64) {
    (80.0 + r(e.x / SQ), 80.0 + r(e.y / SQ))
}
/// Dress one of them, `w` of the way: what's behind the eyes and what's in front, both told where the eyes are, and the front
/// how far above its place a hat still is.
pub fn wearing<'a>(q: &mut Actor<'a>, w: f64, under: impl Fn(&mut Px, f64, f64) + 'a, over: impl Fn(&mut Px, f64, f64, f64) + 'a) {
    let (x, y) = middle(&q.e);
    if w > 0.0 {
        q.under = Some(Box::new(move |p| {
            p.alpha(w);
            under(p, x, y);
        }));
        q.over = Some(Box::new(move |p| {
            p.alpha(w);
            over(p, x, y, r(14.0 * (1.0 - w)));
        }));
    }
    q.e.size *= mix(1.0, 0.6, w);
}
/// The eyes look this way (in their own 250 units), this much.
pub fn glance(e: &mut Pair, x: f64, y: f64, k: f64) {
    e.x += 22.0 * ((x - 125.0) / 125.0).tanh() * k;
    e.y += 17.0 * ((y - 107.0) / 125.0).tanh() * k;
}

// ------------------------------------------------------------------------------------- the road ---

/// How deep the picture is, where the sky ends, how high the driver sits, how long a slice of road is, and how far one sees.
const DEEP: f64 = 75.0;
const SKY: f64 = 104.0;
const HIGH: f64 = 1.13;
const SEG: f64 = 0.5;
const FAR: f64 = 70.0;
/// When each message goes by, and the checkpoint; which side a message is on (0: over the road).
const PASS: [f64; 4] = [3.15, 3.95, 4.8, 5.6];
const CHECK: f64 = 6.45;
const SIDE: [f64; 4] = [-1.0, 1.0, -1.0, 0.0];
/// The car leaves without the leader.
const LEAVE: f64 = 6.75;
const NIGHT: C = 0x0C0A1C;

struct Palm {
    z: f64,
    x: f64,
    sort: f64,
}
/// What's always the same: how far the car is, 120 times a second; where the hoardings and the checkpoint are; and the palms,
/// the farthest first.
struct Road {
    far: Vec<f64>,
    boards: [f64; 4],
    check: f64,
    palms: Vec<Palm>,
}
static ROAD: LazyLock<Road> = LazyLock::new(|| {
    let mut far = vec![0.0];
    for i in 1..1300 {
        far.push(far[i - 1] + speed(i as f64 / 120.0) / 120.0);
    }
    let mut road = Road { far, boards: [0.0; 4], check: 0.0, palms: vec![] };
    road.boards = PASS.map(|a| road.at(a) + 0.7);
    road.check = road.at(CHECK) + 0.7;
    let free = |z: f64, side: f64, room: f64| !road.boards.iter().zip(SIDE).any(|(b, s)| s * side >= 0.0 && (b - z).abs() < room);
    let mut palms = vec![];
    for k in 0..60 {
        let n = k as f64;
        let z = 2.2 + n * 2.0;
        if (z - road.check).abs() <= 2.2 {
            continue;
        }
        if free(z, 1.0, 2.4) {
            palms.push(Palm { z, x: 2.2 + rnd(n) * 1.6, sort: n });
        }
        if k % 2 == 1 && free(z, -1.0, 2.6) {
            palms.push(Palm { z: z + 1.1, x: -1.95 - rnd(n + 5.0) * 0.3, sort: n + 70.0 });
        }
    }
    palms.sort_by(|a, b| b.z.total_cmp(&a.z));
    road.palms = palms;
    road
});
impl Road {
    fn at(&self, t: f64) -> f64 {
        let a = cl(t / 10.8) * 1296.0;
        let i = a as usize;
        mix(self.far[i], self.far[i + 1], a - i as f64)
    }
}
fn speed(t: f64) -> f64 {
    keys(t, &[(1.35, 0.0), (2.9, 11.0), (6.55, 11.0), (7.5, 2.5), (8.6, 1.0)])
}
fn night(t: f64) -> f64 {
    keys(t, &[(6.2, 0.0), (7.9, 1.0)])
}
fn there(t: f64) -> f64 {
    keys(t, &[(0.4, 0.0), (1.2, 1.0), (8.0, 1.0), (8.65, 0.0)])
}
/// How the road bends, and how high it is, this far along.
fn bend(z: f64) -> f64 {
    1.4 * keys(z * 1.42, &[(4.0, 0.0), (14.0, 0.05), (25.0, 0.05), (37.0, -0.062), (53.0, -0.062), (64.0, 0.0), (74.0, 0.02), (90.0, 0.0)])
}
fn hills(z: f64) -> f64 {
    keys(z * 1.42, &[(8.0, 0.0), (23.0, 3.1), (36.0, 0.0)]) + keys(z * 1.42, &[(44.0, 0.0), (54.0, 1.9), (64.0, 0.0)])
}
/// One slice of the road on the screen: `s` squares to a unit there. `flat` is where it would be with no hill, and what's below
/// `clip` is hidden by the road in front of it.
struct Slice {
    z: f64,
    side: f64,
    s: f64,
    x: f64,
    y: f64,
    flat: f64,
    clip: f64,
    n: i32,
}
/// The road as it's seen from here, near to far.
struct View {
    l: Vec<Slice>,
    z: f64,
    eye: f64,
}
/// A place on it.
#[derive(Clone, Copy)]
struct On {
    s: f64,
    x: f64,
    y: f64,
    clip: f64,
    d: f64,
}
impl View {
    fn new(t: f64) -> View {
        let z0 = ROAD.at(t);
        let near = 0.62;
        let eye = hills(z0 + 1.2) + HIGH;
        let cx = keys(z0 * 1.42, &[(6.0, 0.0), (12.0, -0.35), (20.0, -0.3), (28.0, 0.35), (38.0, 0.3), (46.0, -0.3), (56.0, 0.0)]);
        let (mut l, mut x, mut dx, mut clip, mut before) = (vec![], 0.0, 0.0, 999.0f64, z0);
        let mut z = ((z0 + near) / SEG).ceil() * SEG - SEG;
        while z < z0 + FAR {
            let at = z.max(z0 + near);
            let (d, step) = (at - z0, at - before);
            dx += bend(at) * step;
            x += dx * step;
            before = at;
            let s = DEEP / d;
            let y = SKY + (eye - hills(at)) * s;
            l.push(Slice { z: at, side: x - cx, s, x: 80.0 + (x - cx) * s, y, flat: SKY + eye * s, clip, n: r(z / SEG) as i32 });
            clip = clip.min(y);
            z += SEG;
        }
        View { l, z: z0, eye }
    }
    fn spot(&self, z: f64) -> Option<On> {
        let d = z - self.z;
        if !(0.62..=FAR - 1.0).contains(&d) {
            return None;
        }
        let i = self.l.iter().position(|q| q.z >= z).unwrap_or(1).max(1);
        let (a, b) = (&self.l[i - 1], &self.l[i]);
        let gap = if b.z == a.z { 1.0 } else { b.z - a.z };
        let s = DEEP / d;
        Some(On { s, x: 80.0 + mix(a.side, b.side, cl((z - a.z) / gap)) * s, y: SKY + (self.eye - hills(z)) * s, clip: a.clip, d })
    }
}

// ------------------------------------------------------------------------------ cars and palms ---

fn palm(x: &mut Px, (px, y): (f64, f64), s: f64, sort: f64, t: f64, nk: f64) {
    let (high, lean) = (s * (2.7 + 0.8 * rnd(sort)), (rnd(sort + 3.0) - 0.5) * s * 0.9);
    let (w, n) = ((s * 0.13).max(1.0), (high / 2.0).ceil().min(60.0));
    for j in 0..=n as i32 {
        let u = j as f64 / n;
        x.rect(px + lean * u * u - w / 2.0, y - high * u - 1.0, w * (1.25 - 0.4 * u), (high / n).ceil() + 1.0, blend(if j % 3 > 0 { 0x7A4A3A } else { 0x55302E }, NIGHT, nk * 0.7));
    }
    let (tx, ty, long) = (px + lean, y - high, s * 1.15);
    if s < 3.0 {
        x.oval(tx, ty, (long * 0.6).max(1.0), (long * 0.35).max(1.0), blend(0x1F5A4A, NIGHT, nk * 0.6));
        return;
    }
    for i in 0..9 {
        let a = -PI * (i as f64 / 8.0) + 0.12 * (t * 3.0 + i as f64 + sort).sin();
        let m = (long * 1.1).ceil().min(46.0);
        for j in 0..=m as i32 {
            let u = j as f64 / m;
            let c = if j % 3 == 0 { 0x5CC07A } else if i % 2 == 1 { 0x2E8A5C } else { 0x1F6A50 };
            x.rect(tx + a.cos() * long * u, ty + a.sin() * long * 0.55 * u + long * 0.62 * u * u, (long / m + 1.0).max(1.0), (s * 0.16 * (1.0 - u * 0.7)).max(1.0), blend(c, NIGHT, nk * 0.65));
        }
    }
    for q in [-1.0, 0.0, 1.0] {
        x.disc(tx + q * s * 0.09, ty + s * 0.08, (s * 0.07).max(1.0), 0x4A2C1A);
    }
}
/// The windscreen and the seats of an open car, seen from behind.
fn car_back(key: &str, glass: Tones, seat: C) -> Rc<Pic> {
    pic(key, 90, 60, (45.0, 54.0), |x| {
        x.plate_by(0.0, 0.0, &[(-24.0, -26.0), (-19.0, -44.0), (19.0, -44.0), (24.0, -26.0)], &glass, 0.2, 0.0);
        for q in [-1.0, 1.0] {
            x.line_by(q * 19.0, -44.0, q * 24.0, -26.0, 0xC9CEDB, 2.0);
            x.plate(q * 11.0, -24.0, &[(-8.0, -12.0), (8.0, -12.0), (9.0, 0.0), (-9.0, 0.0)], &tones(seat));
        }
        x.rect(-19.0, -45.0, 38.0, 2.0, WHITE);
    })
}
fn wheels(x: &mut Px) {
    for q in [-1.0, 1.0] {
        x.rect(q * 25.0 - 7.0, -13.0, 14.0, 13.0, 0x0C0B12);
        x.rect(q * 25.0 - 6.0, -12.0, 3.0, 11.0, 0x2A2A36);
    }
    x.rect(-24.0, -10.0, 48.0, 6.0, 0x15131C);
}
fn plate_with(x: &mut Px, s: &str, dark: C) {
    x.rect(-12.0, -19.0, 24.0, 9.0, dark);
    x.rect(-10.0, -18.0, 20.0, 7.0, 0xFFF6D8);
    x.words(s, 0.0, -17.0, 1.0, dark, None, flat);
}
/// The leader's own: the seats behind it, and the boot in front.
fn own_back() -> Rc<Pic> {
    car_back("T12back", [0x2B1420, 0x5A3A5E, 0x7A5A80, 0xA98AAE, 0xE8D6EC], 0xF1DDB0)
}
fn own_front() -> Rc<Pic> {
    pic("T12front", 100, 48, (50.0, 42.0), |x| {
        let t = [0x4A0A14, 0x9A1624, 0xD8283A, 0xF2545C, 0xFFC0B8];
        wheels(x);
        x.plate_by(0.0, 0.0, &[(-31.0, -17.0), (-27.0, -25.0), (27.0, -25.0), (31.0, -17.0), (32.0, -8.0), (29.0, -5.0), (-29.0, -5.0), (-32.0, -8.0)], &t, 0.12, 0.0);
        x.plate_by(0.0, 0.0, &[(-25.0, -29.0), (25.0, -29.0), (29.0, -23.0), (-29.0, -23.0)], &t, 0.2, 0.0);
        x.rect(-22.0, -30.0, 44.0, 2.0, 0x2B1420);
        for q in [-1.0, 1.0] {
            x.rect(q * 21.0 - 7.0, -19.0, 14.0, 7.0, 0x3A0A12);
            x.rect(q * 21.0 - 6.0, -18.0, 6.0, 5.0, 0xFF5A4A);
            x.rect(q * 21.0 + 1.0, -18.0, 5.0, 5.0, 0xFFB03C);
            x.rect(q * 21.0 - 6.0, -18.0, 12.0, 1.0, 0xFFE3C0);
        }
        plate_with(x, "BYE", 0x2B1420);
        x.rect(-31.0, -9.0, 62.0, 3.0, 0xC9CEDB);
        x.rect(-31.0, -9.0, 62.0, 1.0, PURE);
        x.rect(-31.0, -7.0, 62.0, 1.0, 0x7A8098);
        for q in [-1.0, 1.0] {
            x.disc(q * 13.0, -4.0, 2.4, 0x8A8FA3);
            x.disc(q * 13.0, -4.0, 1.4, 0x15131C);
        }
    })
}
fn mate_back() -> Rc<Pic> {
    car_back("T12mates", [0x2B1420, 0x3A4A6A, 0x5A6A8A, 0x8AA0BE, 0xE1ECF8], 0xE8DDBE)
}
fn mate_front(i: usize) -> Rc<Pic> {
    pic(&format!("T12mate{i}"), 100, 48, (50.0, 42.0), |x| {
        let t = tones(CLOTHES[i]);
        wheels(x);
        x.plate_by(0.0, 0.0, &[(-30.0, -17.0), (-28.0, -24.0), (28.0, -24.0), (30.0, -17.0), (31.0, -8.0), (28.0, -5.0), (-28.0, -5.0), (-31.0, -8.0)], &t, 0.12, 0.0);
        x.plate_by(0.0, 0.0, &[(-26.0, -29.0), (26.0, -29.0), (29.0, -22.0), (-29.0, -22.0)], &t, 0.2, 0.0);
        x.rect(-22.0, -30.0, 44.0, 2.0, 0x1A1420);
        for q in [-1.0, 1.0] {
            x.disc(q * 21.0, -15.0, 5.0, 0x1A1420);
            x.disc(q * 21.0, -15.0, 3.8, 0xFF5A4A);
            x.rect(q * 21.0 - 2.0, -17.0, 2.0, 2.0, 0xFFE3C0);
        }
        plate_with(x, ["TATA", "CIAO"][i], 0x1A1420);
        x.rect(-30.0, -9.0, 60.0, 3.0, 0xC9CEDB);
        x.rect(-30.0, -9.0, 60.0, 1.0, PURE);
    })
}
/// A racing helmet with its goggles pushed up.
fn helmet(c: C, stripe: C) -> Rc<Pic> {
    pic(&format!("T12helmet{c}"), 60, 52, (30.0, 30.0), |x| {
        x.plate(0.0, 0.0, &[(-18.0, -3.0), (-18.0, -13.0), (-12.0, -21.0), (0.0, -24.0), (12.0, -21.0), (18.0, -13.0), (18.0, -3.0), (16.0, -8.0), (-16.0, -8.0)], &tones(c));
        x.rect(-3.0, -23.0, 6.0, 14.0, stripe);
        x.rect(-3.0, -23.0, 1.0, 14.0, light(stripe, 0.5));
        x.rect(-18.0, -15.0, 36.0, 5.0, 0x2B2F3A);
        for q in [-1.0, 1.0] {
            x.plate(q * 8.0, -13.0, &[(-6.0, -4.0), (6.0, -4.0), (6.0, 3.0), (3.0, 5.0), (-3.0, 5.0), (-6.0, 3.0)], &[0x3A2410, 0xB4661C, 0xF08A2A, 0xFFC65C, 0xFFF1B8]);
        }
    })
}

/// Where the leader's car is: its wheels, how big, how much it shakes, and below which row it can't be seen.
struct Car {
    x: f64,
    y: f64,
    s: f64,
    b: f64,
    clip: f64,
}
/// Every other moment, 22 of them a second.
fn rattle(t: f64, i: i64) -> f64 {
    (((t * 22.0).floor() as i64 + i).rem_euclid(2)) as f64
}
fn car(t: f64) -> Car {
    let (up, v) = (keys(t, &[(0.75, 60.0), (1.5, 0.0)]), speed(t));
    let x = 80.0 - bend(ROAD.at(t) + 3.0) * 107.0 * cl(v / 8.5);
    let base = 183.0;
    if t >= LEAVE + 0.15 {
        let view = View::new(t);
        if let Some(q) = view.spot(view.z + 1.18 + keys(t, &[(LEAVE + 0.15, 0.0), (8.45, 26.0)])) {
            let k = ease((t - LEAVE - 0.15) / 0.5);
            return Car { x: mix(x, q.x, k), y: mix(base, q.y, k), s: mix(1.0, q.s / (DEEP / 1.18), k), b: 0.0, clip: mix(400.0, q.clip, ease((t - LEAVE - 0.6) / 0.3)) };
        }
    }
    Car { x, y: base + up, s: 1.0, b: if v > 1.0 { rattle(t, 0) * 0.9 } else { 0.0 }, clip: 400.0 }
}
fn put_car(f: &mut Px, p: &Pic, c: &Car, t: f64) {
    if t < 0.75 || c.s < 0.03 {
        return;
    }
    let (w, h) = (p.px.w as f64, p.px.h as f64);
    f.with(|f| {
        f.only(0.0, 0.0, 160.0, (c.clip + 1.0).min(189.0));
        f.shift(r(c.x - p.at.0 * c.s), r(c.y - p.at.1 * c.s - c.b));
        f.scale(r(w * c.s) / w, r(h * c.s) / h);
        f.show(&p.px, 0.0, 0.0);
    });
}
/// Where car `i` of the others is, beside the leader's.
fn mates_car(i: usize, t: f64) -> Option<Car> {
    let ahead = keys(t, &[(LEAVE + 0.2, 0.0), (8.4, 24.0)]);
    let view = View::new(t);
    let p = view.spot(view.z + 1.95 + 0.16 * (t * 1.3 + i as f64 * 2.0).sin() * cl(t - 2.0) + ahead)?;
    let side = if i == 0 { -1.0 } else { 1.0 };
    let lane = mix(1.02, 1.02 * 0.35, ease(ahead / 6.0)) * side;
    let late = i as f64 * 0.15;
    let inn = keys(t, &[(1.15 + late, 1.9), (2.05 + late, 0.0)]);
    // (it keeps clear of the leader's car, and in the picture)
    let c0 = car(t).x;
    let x0 = p.x + (lane + side * inn) * p.s;
    let apart = 41.0 + 3.0 * (1.0 + (((x0 - c0) * side - 41.0) / 3.0).min(60.0).exp()).ln();
    let x1 = (c0 + side * apart).clamp(13.0, 147.0);
    let own = if inn > 0.0 { inn / 1.9 } else { cl((t - LEAVE - 0.1) / 0.7) };
    Some(Car { x: mix(x1, x0, ease(own)), y: p.y - if speed(t) > 1.0 { rattle(t, i as i64) * 0.6 } else { 0.0 }, s: p.s / (DEEP / 1.18), b: 0.0, clip: p.clip })
}

// --------------------------------------------------------------------------------- the picture ---

/// The sky, the sun going down, the clouds, the land on the right and the sea on the left.
fn sunset(b: &mut Px, t: f64, z: f64, dusk: &dyn Fn(C, f64) -> C) {
    let nk = night(t);
    let turn = -keys(z * 1.42, &[(4.0, 0.0), (30.0, 34.0), (62.0, -16.0), (90.0, 0.0)]);
    let sky = [0x120B2E, 0x1A0F3C, 0x26144C, 0x3A1A5E, 0x561F6C, 0x7A2874, 0xA23474, 0xC8466C, 0xE8625E, 0xF88852, 0xFFAE58, 0xFFD078].map(|c| dusk(c, 0.8));
    b.bands(160.0, 0.0, SKY + 2.0, &sky);
    for i in 0..44 {
        let n = i as f64;
        b.dot(rnd(n) * 160.0, rnd(n + 50.0) * (40.0 + 40.0 * nk), if i % 4 > 0 { 0x8E6EB0 } else { PURE });
    }
    let (sx, sy, rad) = (80.0 + turn * 0.35, mix(80.0, 143.0, ease((t - 5.9) / 2.1)), 33);
    for j in -rad..=rad {
        let y = sy + j as f64;
        if y > SKY + 1.0 {
            break;
        }
        let u = (j + rad) as f64 / (2 * rad) as f64;
        if u > 0.42 && ((j + 200) % 7) as f64 - (u - 0.38) * 6.6 < 0.0 {
            continue;
        }
        let w = ((rad * rad - j * j) as f64).sqrt();
        b.rect(sx - w, y, 2.0 * w, 1.0, dusk(across(&[(0.0, 0xFFF3A0), (0.35, 0xFFD94A), (0.6, 0xFF9A4A), (1.0, 0xF0457A)], u + (bay(0, j) / 16.0 - 0.5) * 0.06), 0.3));
    }
    for i in 0..6 {
        let x = (i as f64 * 53.0 + turn * 0.6 + t * 1.2).rem_euclid(210.0) - 26.0;
        for (dx, dy, w) in [(0.0, 0.0, 34.0), (6.0, -2.0, 18.0), (9.0, 2.0, 30.0)] {
            b.rect(x + dx, 64.0 + ((i * 17) % 30) as f64 + dy, w, 2.0, dusk(if i % 2 == 1 { 0xD85A72 } else { 0xA83C78 }, 0.72));
        }
    }
    for x in 0..160 {
        let u = x as f64 - turn;
        let h = ((u - 88.0) * 0.16 + 5.0 * (u / 11.0).sin() + 3.0 * (u / 5.0).sin()).max(0.0);
        if h > 0.0 {
            b.rect(x as f64, SKY + 1.0 - h, 1.0, h + 1.0, dusk(0x4A2460, 0.72));
            b.dot(x as f64, SKY + 1.0 - h, dusk(0x8A3E7C, 0.72));
        }
    }
    for y in SKY as i32..189 {
        b.rect(0.0, y as f64, 160.0, 1.0, dusk(blend(0xF0785A, 0x2C2A78, (y as f64 - SKY) / 85.0 * 2.2), 0.72));
    }
    for i in 0..46 {
        let n = i as f64;
        let y = SKY + 1.0 + rnd(n).powf(1.8) * 70.0;
        let w = (3.0 + rnd(n + 4.0) * 9.0) * (1.0 + (y - SKY) * 0.03);
        let x = if i % 3 > 0 { sx + (rnd(n + 8.0) - 0.5) * (30.0 + (y - SKY) * 1.2) } else { rnd(n + 8.0) * 160.0 } + 2.0 * (t * 3.0 + n).sin();
        b.rect(x - w / 2.0, y, w, 1.0, dusk(if i % 3 > 0 { 0xFFD078 } else { 0xB8609A }, 0.72));
    }
}
/// The colour at `v`, between these.
fn across(l: &[(f64, C)], v: f64) -> C {
    if v <= l[0].0 {
        return l[0].1;
    }
    l.windows(2).find(|w| v < w[1].0).map_or(l[l.len() - 1].1, |w| blend(w[0].1, w[1].1, (v - w[0].0) / (w[1].0 - w[0].0)))
}
/// Far to near: each slice is filled down to the next one, with the palms in between.
fn road(x: &mut Px, view: &View, t: f64, dusk: &dyn Fn(C, f64) -> C) {
    let nk = night(t);
    let mut palms = ROAD.palms.iter().peekable();
    for i in (1..view.l.len()).rev() {
        let (a, b) = (&view.l[i - 1], &view.l[i]);
        while let Some(q) = palms.next_if(|q| q.z >= a.z) {
            if q.z < view.z + FAR - 1.0 && q.z > view.z + 0.75 {
                if let Some(p) = view.spot(q.z) {
                    palm(x, (p.x + q.x * p.s, p.y), p.s, q.sort, t, nk);
                }
            }
        }
        let first = i == 1;
        if a.y <= b.y && !first {
            continue;
        }
        let fade = cl((a.z - view.z - 38.0) / 30.0) * 0.8;
        let hue = |c: C| dusk(blend(c, 0xC8506A, fade), 0.72);
        let odd = (a.n / 3) % 2 == 1;
        let pick = |p: C, q: C| hue(if odd { p } else { q });
        let (grass, sand, verge, tar) = (pick(0x3E8A5A, 0x57A566), pick(0xE0A878, 0xEFC08E), pick(0xF6EFE0, 0xD8283A), pick(0x4E4660, 0x575069));
        let n = a.n as f64;
        for y in (b.y.floor().max(0.0) as i32)..((a.y.floor() + if first { 4.0 } else { 0.0 }).min(189.0) as i32) {
            let y = y as f64;
            let u = (y + 0.5 - b.y) / (a.y - b.y);
            let (s, mid) = (mix(b.s, a.s, u), mix(b.x, a.x, u));
            let (l, right, vw, beach) = (mid - s, mid + s, (0.15 * s).max(1.0), mid - 2.6 * s);
            x.rect(l - vw, y, 161.0 - (l - vw) + 1.0, 1.0, grass);
            x.rect(beach, y, l - vw - beach + 1.0, 1.0, sand);
            x.rect(beach, y, (0.12 * s).max(1.0), 1.0, hue(0xFFF1DC));
            x.rect(l - vw, y, 2.0 * vw + 2.0 * s, 1.0, verge);
            x.rect(l, y, right - l, 1.0, tar);
            if s > 5.0 {
                let e = (0.035 * s).max(1.0);
                x.rect(l + 0.07 * s, y, e, 1.0, hue(0xE8E2F0));
                x.rect(right - 0.07 * s - e, y, e, 1.0, hue(0xE8E2F0));
            }
            if a.n % 8 < 4 {
                let e = (0.045 * s).max(1.0);
                for q in [-0.34, 0.34] {
                    x.rect(mid + q * s - e / 2.0, y, e, 1.0, hue(0xF6EFE0));
                }
            }
            if s > 9.0 && rnd(n * 7.0 + r(u * 3.0)) > 0.5 {
                x.rect(mid + (rnd(n + 3.0) * 1.7 - 0.85) * s, y, (0.12 * s).max(1.0), 1.0, pick(0x463E58, 0x5F5872));
            }
            if s > 8.0 && rnd(n) > 0.35 {
                x.rect(mid + (1.4 + rnd(n + 1.0) * 4.0) * s, y, (0.2 * s).max(1.0), 1.0, pick(0x57A566, 0x6CBC74));
            }
        }
        // the drop from the road to the sea, when the road is up on a hill
        if b.flat > b.y + 2.0 {
            let (p, q) = (a.x - 2.6 * a.s, b.x - 2.6 * b.s);
            x.rect(p.min(q), b.y + 1.0, ((p - q).abs() + 1.0).max(1.0), b.flat.min(189.0) - b.y, pick(0x8A5068, 0x9A5C70));
        }
    }
}
fn paint(t: f64, _: &Cx, l: &mut Layers) {
    let on = there(t);
    if on <= 0.0 {
        return;
    }
    let (view, nk) = (View::new(t), night(t));
    let dusk = |c: C, k: f64| blend(c, NIGHT, nk * k);
    sunset(&mut l.b, t, view.z, &dusk);
    road(&mut l.b, &view, t, &dusk);
    if speed(t) > 6.4 {
        for i in 0..14 {
            let n = i as f64;
            let u = (t * 2.6 + rnd(n)) % 1.0;
            let q = if i % 2 == 1 { 1.0 } else { -1.0 };
            l.b.rect(80.0 + q * (34.0 + 60.0 * rnd(n + 4.0)) * (0.4 + u * 1.5), 128.0 + u * 62.0, 1.0 + u * 9.0, 1.0, dusk(0xFFE3C0, 0.72));
        }
    }
    // the car's shadow and dust, then the car, the front of it over the driver
    let c = car(t);
    if t > 0.75 && c.s > 0.05 {
        l.m.with(|m| {
            m.alpha(0.45);
            m.oval(c.x, c.y, 34.0 * c.s, 3.5 * c.s, 0x10081E);
        });
    }
    let way = bend(view.z + 2.0);
    if speed(t) > 5.7 && way.abs() > 0.03 && t < LEAVE {
        for i in 0..16 {
            let u = (t * 2.4 + i as f64 / 16.0) % 1.0;
            let q = if i % 2 == 1 { 1.0 } else { -1.0 };
            l.m.disc(c.x + q * (26.0 + 14.0 * u) - way * 143.0 * u, c.y - 2.0 - 8.0 * u, 1.0 + 3.5 * u * (1.0 - u) * 3.0, dusk(if i % 3 > 0 { 0xE8C8B0 } else { 0xC9A498 }, 0.72));
        }
    }
    if t > 1.4 && t < 2.6 {
        l.m.steam(t, 1.4, (c.x - 13.0, c.y - 3.0), (-16.0, -10.0), 0.9, 14, [0xE8D6EC, 0xB09AB8], 3.0);
    }
    put_car(&mut l.m, &own_back(), &c, t);
    put_car(&mut l.f, &own_front(), &c, t);
    if nk > 0.2 && c.s > 0.06 {
        for q in [-1.0, 1.0] {
            l.f.glow(c.x + q * 21.0 * c.s, c.y - 15.5 * c.s, r(3.0 + 9.0 * c.s) as i32, 0xFF5A4A, 0.9 * nk);
        }
    }
    for p in [&mut l.b, &mut l.m, &mut l.f] {
        p.clear(0.0, 189.0, 160.0, 26.0);
        p.thin(on);
    }
}
fn shelf(t: f64, _: &Cx, x: &mut Px) {
    let on = there(t);
    if on <= 0.0 {
        return;
    }
    let (nk, view) = (night(t), View::new(t));
    let (low, high) = (blend(0x120B2E, NIGHT, nk * 0.8), blend(0x0D0824, NIGHT, nk * 0.8));
    x.rect(0.0, 0.0, 160.0, 36.0, low);
    x.rect(0.0, 0.0, 160.0, 14.0, high);
    for a in 0..80 {
        x.dot(a as f64 * 2.0, 14.0, high);
    }
    for i in 0..26 {
        x.dot(rnd(i as f64 + 400.0) * 160.0, rnd(i as f64 + 430.0) * 36.0, if i % 4 > 0 { 0x6E5690 } else { 0xD8C8F0 });
    }
    for q in ROAD.palms.iter().filter(|q| q.z - view.z > 0.75 && q.z - view.z < 8.0) {
        if let Some(p) = view.spot(q.z).filter(|p| p.y - p.s * 4.2 < 4.0) {
            palm(x, (p.x + q.x * p.s, p.y + 36.0), p.s, q.sort, t, nk);
        }
    }
    x.thin(on);
}

// ---------------------------------------------------------------------------------- the words ---

fn words(t: f64, _: &Cx, g: &mut G) {
    let view = View::new(t);
    g.with(|g| {
        g.only(-9.0, 0.0, CW + 18.0, FOOT);
        checkpoint(g, &view, t);
        for i in (0..4).rev() {
            hoarding(g, &view, i, t);
        }
    });
    g.empty(ease((t - 8.55) / 0.5));
}
/// A box with soft edges: the frames are far off and small.
fn plank(g: &mut G, x: f64, y: f64, w: f64, h: f64, c: C) {
    g.poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], c);
}
fn checkpoint(g: &mut G, view: &View, t: f64) {
    let Some(p) = view.spot(ROAD.check) else { return };
    let (s, x, y) = (p.s * CP, p.x * CP, p.y * CP);
    g.with(|g| {
        g.only(-9.0, -9.0, CW + 18.0, p.clip * CP + 9.0);
        g.alpha(cl((FAR - 4.0 - p.d) / 10.0) * there(t));
        for q in [-1.45, 1.45] {
            plank(g, x + q * s - 0.09 * s, y - 3.3 * s, 0.18 * s, 3.3 * s, 0xC9CEDB);
            plank(g, x + q * s - 0.09 * s, y - 3.3 * s, 0.05 * s, 3.3 * s, PURE);
            plank(g, x + q * s - 0.2 * s, y - 0.22 * s, 0.4 * s, 0.22 * s, 0xD8283A);
        }
        plank(g, x - 1.6 * s, y - 3.45 * s, 3.2 * s, 1.05 * s, 0x2B1420);
        plank(g, x - 1.55 * s, y - 3.18 * s, 3.1 * s, 0.5 * s, 0xFFD94A);
        for i in 0..24 {
            for j in (0..2).filter(|j| (i + j) % 2 == 1) {
                for top in [-3.42, -2.66] {
                    plank(g, x - 1.56 * s + i as f64 * 0.13 * s, y + (top + j as f64 * 0.12) * s, 0.131 * s, 0.121 * s, PURE);
                }
            }
        }
        g.word("CHECKPOINT", x, y - 3.1 * s, 0.068 * s, 0x2B1420, Al::Mid);
    });
}
/// Message `i` leaves its place, gets a frame, and stands at the road.
fn hoarding(g: &mut G, view: &View, i: usize, t: f64) {
    if !g.has(i) {
        return;
    }
    let late = (3 - i) as f64 * 0.07;
    let k = keys(t, &[(0.55 + late, 0.0), (1.45 + late, 1.0)]);
    let over = i == 3;
    let p = match view.spot(ROAD.boards[i]) {
        Some(p) => p,
        None if k >= 1.0 => return,
        None => On { s: 1.0, x: 80.0, y: SKY, clip: SKY + 2.0, d: 60.0 },
    };
    // (as wide and as tall as the words really need)
    let (_, my, _, mh) = g.place(i);
    let (tall, half) = (mh + 2.0, (g.reach(i) + 10.0).max(356.0) / 2.0);
    let (mx, my) = (half + 2.0, my + (mh - 8.0) / 2.0);
    let s = p.s * CP;
    let wide = if over { 3.3 } else { 3.5 };
    let ks = wide * s / (2.0 * half - 4.0);
    let cx = (p.x + SIDE[i] * (0.12 + wide / 2.0) * p.s) * CP;
    let cy = p.y * CP - if over { 1.6 } else { 1.3 } * s - tall * ks / 2.0;
    let x = mix(mx, cx, k) + SIDE[i] * 420.0 * cl((1.25 - p.d) / 0.6).powi(2);
    let y = mix(my, cy, k);
    let size = (ks.ln() * k).exp();
    if size > 3.0 {
        return;
    }
    g.with(|g| {
        g.only(-9.0, -9.0, CW + 18.0, mix(545.0, p.clip * CP + 9.0, ease((k - 0.8) / 0.2)));
        if k >= 0.98 {
            let w = (0.11 * s).max(1.2);
            let foot = p.y * CP;
            let posts = if over { [(cx - 1.5 * s, cy - tall * ks / 2.0), (cx + 1.5 * s, cy - tall * ks / 2.0)] } else { [1.3, 3.3].map(|q| ((p.x + SIDE[i] * q * p.s) * CP, cy)) };
            g.with(|g| {
                g.alpha(ease((t - 1.45) / 0.3));
                for (x, y) in posts {
                    plank(g, x - w / 2.0, y, w, foot - y, 0x5A3A2E);
                    plank(g, x - w / 2.0, y, w * 0.35, foot - y, 0xA9743F);
                }
            });
        }
        g.shift(x, y);
        g.scale(size, size);
        g.with(|g| {
            g.alpha(k * 1.6);
            let (l, h) = (-half, tall / 2.0);
            plank(g, l - 4.0, -h - 7.0, 2.0 * half + 8.0, tall + 14.0, 0x3A2024);
            plank(g, l - 1.0, -h - 4.0, 2.0 * half + 2.0, tall + 8.0, [0xF0A83A, 0x4FC3D9, 0xF06A8A, 0xFFD94A][i]);
            plank(g, l - 1.0, -h - 4.0, 2.0 * half + 2.0, 3.0, 0xFFF6D8);
            plank(g, l + 4.0, -h + 1.0, 2.0 * half - 8.0, tall - 2.0, PAPER);
            for q in [-120.0, -40.0, 40.0, 120.0] {
                plank(g, q - 9.0, -h - 13.0, 18.0, 6.0, 0xC9CEDB);
                plank(g, q - 6.0, -h - 8.0, 12.0, 3.0, 0xFFF1B8);
            }
        });
        g.shift(-mx, -my);
        g.msg(i);
    });
}

// ---------------------------------------------------------------------------------- everybody ---

fn actor<'a>(t: f64, cx: &'a Cx) -> Actor<'a> {
    let mut e = EYES;
    let k = keys(t, &[(0.85, 0.0), (1.6, 1.0)]);
    let home = keys(t, &[(LEAVE - 0.05, 0.0), (LEAVE + 0.85, 1.0)]);
    let c = car(t.min(LEAVE));
    let (x, y) = (c.x * CP, (c.y - c.b - 36.5) * CP);
    let mut at = cx.go(k, x, y, GS, 20.0);
    if home > 0.0 {
        at = Spot { x: mix(x, cx.home.x, home), y: mix(y, cx.home.y, home), s: mix(GS, cx.home.s, home) };
    }
    let wear = keys(t, &[(1.35, 0.0), (1.65, 1.0), (LEAVE - 0.05, 1.0), (LEAVE + 0.3, 0.0)]);
    e.size = mix(1.0, 0.6, k * (1.0 - home));
    let way = bend(ROAD.at(t) + 3.0) * cl(speed(t) / 8.5) * (1.0 - home);
    e.x += way * 107.0;
    e.roll += way * 0.93;
    e.y += (1.0 - home) * 3.0 * hill(t, 2.9, 3.4);
    for (a, side) in PASS.into_iter().zip(SIDE) {
        e.x += side * 7.0 * keys(t, &[(a - 0.4, 0.0), (a - 0.12, 1.0), (a + 0.05, 1.0), (a + 0.3, 0.0)]);
        if side == 0.0 {
            e.y -= 6.0 * keys(t, &[(a - 0.45, 0.0), (a - 0.12, 1.0), (a, 1.0), (a + 0.3, 0.0)]);
        }
    }
    e.blink(t, 2.3);
    e.joyful(t, CHECK + 0.02, LEAVE + 0.15, 5.0);
    glance(&mut e, 60.0, 230.0, 0.7 * keys(t, &[(7.55, 0.0), (7.75, 1.0), (8.2, 1.0), (8.45, 0.0)]));
    e.blink(t, 8.5);
    let (x, y) = middle(&e);
    let mut a = Actor::at(at, e, Whose::Lead);
    if wear > 0.0 {
        a.under = Some(Box::new(move |p| {
            p.alpha(wear);
            face(p, x, y, 34.0);
        }));
        a.over = Some(Box::new(move |p| {
            p.alpha(cl(wear * 1.6));
            p.stamp(&helmet(0xF6EFE0, 0xD8283A), x, y - 1.0 - r(16.0 * (1.0 - wear)));
            // a scarf in the wind
            let v = cl(speed(t) / 8.5);
            for i in 0..18 {
                let (n, u) = (i as f64, i as f64 / 18.0);
                p.rect(x + 15.0 + n * 0.95 * mix(0.25, 1.0, v), y + 10.0 + (1.0 - v) * n * 0.7 + (u * 7.0 - t * 20.0).sin() * 2.4 * u * v - u * 3.0 * v, 2.0, 4.0 - u, if i % 6 < 3 { 0x4FC3D9 } else { 0xD6F4FA });
            }
        }));
    }
    a
}
fn team<'a>(t: f64, cx: &'a Cx, l: &mut Vec<Actor<'a>>) {
    for (i, mut q) in std::mem::take(l).into_iter().enumerate() {
        match i {
            0 | 1 => driver(t, cx, i, q, l),
            2 => pilot(t, cx, q, l),
            _ => {
                flagman(t, cx, i, &mut q);
                l.push(q);
            }
        }
    }
}
fn mates_helmet(p: &mut Px, i: usize, x: f64, y: f64, up: f64) {
    p.stamp(&helmet(light(BRIGHT[i], 0.12), 0xF6EFE0), x, y - 1.0 - up);
}
fn driver<'a>(t: f64, cx: &'a Cx, i: usize, mut q: Actor<'a>, l: &mut Vec<Actor<'a>>) {
    let n = i as f64;
    let k = keys(t, &[(1.4 + n * 0.15, 0.0), (2.3 + n * 0.15, 1.0), (LEAVE + 0.02 + n * 0.06, 1.0), (LEAVE + 0.9 + n * 0.06, 0.0)]);
    let w = keys(t, &[(1.7 + n * 0.15, 0.0), (2.0 + n * 0.15, 1.0), (LEAVE + 0.5, 1.0), (LEAVE + 0.85, 0.0)]);
    if let Some(c) = mates_car(i, t.min(LEAVE + 0.1)) {
        q.place(cx, i, w, k, (c.x, c.y - 36.5 * c.s), GS * c.s, if i == 1 { -30.0 } else { 10.0 });
    }
    wearing(&mut q, w, |p, x, y| face(p, x, y, 34.0), move |p, x, y, up| mates_helmet(p, i, x, y, up));
    let seen = there(t) * ease((t - 1.1) / 0.25);
    let Some(c) = mates_car(i, t).filter(|c| c.s > 0.03 && seen > 0.0) else { return l.push(q) };
    let hidden = c.clip < c.y - 1.0 && t > LEAVE + 0.8;
    let at = Spot { x: c.x * CP, y: (c.y - 36.5 * c.s) * CP, s: GS * c.s };
    let part = |back: bool| {
        Actor::prop(at, Box::new(move |p: &mut Px| {
            if hidden {
                return;
            }
            if back {
                p.alpha(seen * 0.4);
                p.oval(80.0, 116.0, 32.0, 3.0, 0x10081E);
            }
            p.alpha(seen);
            let car = if back { mate_back() } else { mate_front(i) };
            p.stamp(&car, 80.0, 116.5);
        }))
    };
    l.extend([part(true), q, part(false)]);
}
/// A small plane with a banner behind it: the wing and struts behind the pilot, or the rest in front.
fn plane(p: &mut Px, t: f64, back: bool) {
    let c = tones(CLOTHES[2]);
    if back {
        p.rect(60.0, 54.0, 44.0, 4.0, c[1]);
        p.line(64.0, 58.0, 66.0, 92.0, 0x8A5A34);
        p.line(98.0, 58.0, 96.0, 92.0, 0x8A5A34);
        return;
    }
    p.line(38.0, 97.0, 30.0, 97.0, 0xE8E2F0);
    for a in 0..30 {
        let a = a as f64;
        let y = (a * 0.3 - t * 8.0).sin() * 1.6;
        p.rect(a, 90.0 + y, 1.0, 14.0, 0xFFF6D8);
        p.dot(a, 90.0 + y, PURE);
        p.dot(a, 103.0 + y, 0xC9B890);
    }
    p.words("BYE BYE", 15.0, 95.0 + (4.5 - t * 8.0).sin() * 1.2, 1.0, 0xD8313A, None, flat);
    p.plate(80.0, 97.0, &[(-42.0, -14.0), (-36.0, -14.0), (-28.0, -3.0), (-18.0, -4.0), (26.0, -6.0), (34.0, 0.0), (30.0, 9.0), (-10.0, 11.0), (-40.0, 2.0)], &c);
    for (x, y, w, h, c) in [(60.0, 103.0, 40.0, 4.0, c[3]), (60.0, 106.0, 40.0, 1.0, c[0]), (60.0, 51.0, 44.0, 4.0, c[3]), (60.0, 51.0, 44.0, 1.0, c[4])] {
        p.rect(x, y, w, h, c);
    }
    p.disc(115.0, 97.0, 4.0, 0xC9CEDB);
    let tall = rattle(t, 0) > 0.0;
    p.rect_a(119.0, if tall { 80.0 } else { 89.0 }, 2.0, if tall { 34.0 } else { 16.0 }, 0xE6ECF8, 0.8);
    for x in [74.0, 96.0] {
        p.disc(x, 113.0, 4.0, 0x15131C);
        p.disc(x, 113.0, 1.6, 0x8A8FA3);
    }
}
fn pilot<'a>(t: f64, cx: &'a Cx, mut q: Actor<'a>, l: &mut Vec<Actor<'a>>) {
    let (x, y) = (keys(t, &[(2.0, -34.0), (3.1, 44.0), (4.7, 112.0), (5.7, 200.0)]), 57.0 + 2.5 * (t * 2.4).sin());
    let w = keys(t, &[(2.2, 0.0), (2.6, 1.0), (4.9, 1.0), (5.3, 0.0)]);
    let k = keys(t, &[(2.35, 0.0), (3.15, 1.0), (4.55, 1.0), (5.45, 0.0)]);
    q.place(cx, 2, w, k, (x + 1.0, y), 0.5, -34.0);
    wearing(&mut q, w, |p, x, y| face(p, x, y, 34.0), |p, x, y, up| mates_helmet(p, 2, x, y, up));
    if t <= 2.0 || t >= 5.75 {
        return l.push(q);
    }
    let part = |back: bool| Actor::prop(Spot { x: x * CP, y: y * CP, s: 0.5 }, Box::new(move |p: &mut Px| plane(p, t, back)));
    l.extend([part(true), q, part(false)]);
}
/// A chequered flag for the finish.
fn flagman<'a>(t: f64, cx: &'a Cx, i: usize, q: &mut Actor<'a>) {
    let n = i as f64;
    let w = keys(t, &[(4.7 + n * 0.1, 0.0), (5.1 + n * 0.1, 1.0), (7.3, 1.0), (7.65, 0.0)]);
    q.stay(cx, i, w);
    q.e.y -= 6.0 * (t * 7.0 + n).sin().abs() * keys(t, &[(5.9, 0.0), (6.1, 1.0), (6.9, 1.0), (7.1, 0.0)]);
    wearing(q, w, |p, x, y| face(p, x, y, 34.0), move |p, x, y, up| {
        mates_helmet(p, i, x, y, up);
        let (s, c) = (-1.5 + 0.2 * (t * 9.0 + n).sin()).sin_cos();
        let (x, y) = (x + 17.0, y + 18.0);
        for j in 0..58 {
            p.rect(x + c * j as f64, y + s * j as f64, 2.0, 1.0, 0xD8A668);
        }
        for row in 0..5 {
            for k in 0..9 {
                let (at, k1) = (44.0 + row as f64 * 3.0, k as f64);
                p.rect(x + c * at - 3.0 - k1 * 3.0, y + s * at + (k1 * 0.8 - t * 12.0).sin() * 1.6, 3.0, 3.0, if (row + k) % 2 == 1 { 0x15131C } else { PURE });
            }
        }
    });
}

fn sounds(_: &Cx) -> Notes {
    let mut l = vec![
        (150.0, 700.0, 900.0, 50.0, 0.12, Square),
        (850.0, 160.0, 90.0, 300.0, 0.12, Hiss),
        (1350.0, 60.0, 95.0, 420.0, 0.16, Square),
        (1770.0, 75.0, 130.0, 480.0, 0.15, Square),
        (2250.0, 95.0, 165.0, 600.0, 0.14, Square),
        (2850.0, 165.0, 172.0, 1700.0, 0.1, Square),
        (4550.0, 172.0, 168.0, 2000.0, 0.1, Square),
        (6550.0, 160.0, 70.0, 900.0, 0.1, Square),
        (7000.0, 440.0, 440.0, 90.0, 0.12, Square),
        (7120.0, 554.0, 554.0, 180.0, 0.12, Square),
    ];
    for a in PASS {
        l.extend([((a - 0.16) * 1000.0, 500.0, 2200.0, 150.0, 0.16, Hiss), (a * 1000.0, 2200.0, 300.0, 280.0, 0.2, Hiss)]);
    }
    let tune = [440.0, 523.0, 587.0, 659.0, 0.0, 587.0, 523.0, 0.0, 440.0, 523.0, 587.0, 784.0, 0.0, 659.0, 587.0, 523.0, 698.0, 659.0, 523.0, 440.0, 0.0, 523.0, 587.0, 0.0];
    for (i, n) in tune.into_iter().enumerate() {
        let (a, low) = (2200.0 + i as f64 * 175.0, [110.0, 87.0, 98.0, 131.0][i / 6] * if i % 2 == 1 { 2.0 } else { 1.0 });
        if n > 0.0 {
            l.push((a, n, n, 150.0, 0.075, Square));
        }
        l.push((a, low, low, 120.0, 0.1, Sine));
    }
    l.extend(theme::tune(CHECK, &[784.0, 988.0, 1175.0, 1568.0], 0.14, 90.0, Square));
    l
}
