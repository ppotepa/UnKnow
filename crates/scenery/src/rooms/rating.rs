//! Where an eye may be in a room, and how good a camera it makes for each part of the floor.
use super::extent::{cap, Block, CELL};
use super::eye::{covered, eye_of, net_of, Eye, TALL, WIDE};
use super::{Room, Spot, Zone};
use crate::plan::Side;
use solid::math::{mix, round, RAD, V3};

/// A kind of camera: the heights of its eye and its tilt.
pub struct Shot {
    pub name: &'static str,
    heights: &'static [f64],
    roll: f64,
}
/// The kinds of camera.
const SHOTS: [Shot; 6] = [
    Shot { name: "low", heights: &[0.5, 0.68, 0.86], roll: 2.0 },
    Shot { name: "corner", heights: &[9.0], roll: -3.0 },
    Shot { name: "over", heights: &[1.55, 1.75], roll: 0.0 },
    Shot { name: "wall", heights: &[1.15, 1.35], roll: 0.0 },
    Shot { name: "fire", heights: &[0.95, 1.2], roll: 1.5 },
    Shot { name: "high", heights: &[1.95, 2.2], roll: -1.0 },
];
/// Of things on legs only this much of the lower part is open: the floor shows under them.
fn legs(kind: &str) -> f64 {
    match kind {
        "table" => 0.7,
        "stool" => 0.6,
        "benchIn" => 0.5,
        "chair" | "spinning" | "cradle" | "anvil" => 0.3,
        "loom" => 0.2,
        _ => 0.0,
    }
}

/// A place an eye may be, as one kind of camera, and how well it suits that kind.
struct Place {
    e: V3,
    shot: &'static Shot,
    fit: f64,
}
/// A camera that may be taken for a part of the floor.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub name: &'static str,
    pub eye: Eye,
    /// How good it is.
    pub v: f64,
    /// From the eye to the middle of its part of the floor.
    pub d: f64,
    /// The height of the eye.
    pub h: f64,
    /// How much of the picture's height a person in the middle takes.
    size: f64,
    /// The share of places from which a walker is seen whole.
    inside: f64,
}
impl Candidate {
    /// One that was not rated.
    pub fn plain(name: &'static str, eye: Eye, v: f64, d: f64) -> Candidate {
        Candidate { name, eye, v, d, h: eye.e[1], size: 0.0, inside: 0.0 }
    }
}
/// What the pictures of a room are rated by.
struct Sights<'a> {
    room: &'a Room,
    /// What covers a person.
    shut: Vec<Block>,
    /// What the net of rays meets.
    block: Vec<Block>,
    /// The bright things, each with its worth: the fire, the windows, the lamps.
    bright: Vec<(V3, f64)>,
    /// The places reached from the door.
    free: Vec<Spot>,
}

/// Whether a place lies in a box or nearer than `m` to it.
fn in_box(p: V3, b: &Block, m: f64) -> bool {
    p[0] > b.x0 - m && p[0] < b.x1 + m && p[2] > b.z0 - m && p[2] < b.z1 + m && p[1] > b.y0 - m && p[1] < b.y1 + m
}

impl Room {
    /// The best cameras of each kind for each part of the floor.
    pub fn candidates(&self) -> Vec<Vec<Candidate>> {
        let places = self.eyes();
        let sights = Sights::of(self);
        self.zones().iter().map(|z| sights.best(z, &places)).collect()
    }

    /// Where an eye may be: off the walls, off every thing.
    fn eyes(&self) -> Vec<Place> {
        const OFF: f64 = 0.42;
        let (r, f) = (&self.r, &self.fire);
        let steps = |a: f64, b: f64| -> Vec<f64> {
            let n = round((b - a) / 0.45).clamp(6.0, 9.0);
            (0..=n as usize).map(|i| mix(a, b, i as f64 / n)).collect()
        };
        let (xs, zs) = (steps(r.x0 + OFF, r.x1 - OFF), steps(r.z0 + OFF, r.z1 - OFF));
        // not up against a thing, and well back from who stands there
        let free = |e: V3| {
            !self.boxes.iter().any(|b| {
                if b.kind == "person" {
                    return (e[0] - b.x).hypot(e[2] - b.z) < 1.15;
                }
                let off = if b.on_wall || b.hung {
                    0.27
                } else if b.y1 > 1.6 && b.kind == "bed" {
                    0.8
                } else {
                    0.36
                };
                in_box(e, b, off)
            })
        };
        let walk = self.walk();
        // how far from the way of the walker
        let trod = |e: V3| {
            walk.iter().enumerate().fold(9.0_f64, |m, (i, a)| {
                let b = walk[(i + 1) % walk.len()];
                let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                let l = dx * dx + dz * dz;
                let t = cap(((e[0] - a[0]) * dx + (e[2] - a[1]) * dz) / if l == 0.0 { 1.0 } else { l }, 0.0, 1.0);
                m.min((e[0] - a[0] - dx * t).hypot(e[2] - a[1] - dz * t))
            })
        };
        let mut out = Vec::new();
        for shot in &SHOTS {
            for h0 in shot.heights {
                let h = h0.min(r.h - 0.45);
                for &x in &xs {
                    for &z in &zs {
                        let e = [x, h, z];
                        let (wx, wz) = ((x - r.x0).min(r.x1 - x), (z - r.z0).min(r.z1 - z));
                        let fire = (x - f.x).hypot(z - f.z1);
                        let wrong = match shot.name {
                            "corner" => wx > 1.0 || wz > 1.0,
                            "wall" => wx > 0.65 && wz > 0.65,
                            "fire" => fire > 1.7,
                            _ => false,
                        };
                        if wrong || !free(e) {
                            continue;
                        }
                        let t = trod(e);
                        if h < 1.9 && t < 0.3 {
                            continue;
                        }
                        // what is right for this kind: a piece close by, of the right height
                        let by = |lo: f64, hi: f64, to: f64| {
                            self.boxes.iter().any(|b| {
                                if b.on_wall || b.hung || b.y1 < lo || b.y1 > hi {
                                    return false;
                                }
                                let d = (b.x0 - x).max(0.0).max(x - b.x1).hypot((b.z0 - z).max(0.0).max(z - b.z1));
                                d > 0.0 && d < to
                            })
                        };
                        let fit = match shot.name {
                            "low" => (if by(0.3, 1.0, 1.1) { 2.0 } else { 0.0 }) + if h < 0.6 { 1.0 } else { 0.0 },
                            "over" if by(1.0, h - 0.05, 0.9) => 2.5,
                            "over" => 0.0,
                            "corner" => 2.5 - wx - wz,
                            "wall" => 1.2,
                            "fire" => 2.0 - fire,
                            _ => 1.0,
                        };
                        out.push(Place { e, shot, fit: fit + t.min(1.2) * 0.5 });
                    }
                }
            }
        }
        out
    }
}

impl Sights<'_> {
    fn of(room: &Room) -> Sights<'_> {
        let (r, f) = (&room.r, &room.fire);
        let shut: Vec<Block> = room.boxes.iter().filter(|b| b.kind != "candles" && b.kind != "chimney").copied().collect();
        let block = shut
            .iter()
            .filter(|b| b.kind != "person")
            .map(|b| Block { x0: b.x0 + 0.04, x1: b.x1 - 0.04, z0: b.z0 + 0.04, z1: b.z1 - 0.04, y0: b.y0 + (b.y1 - b.y0) * legs(b.kind), y1: b.y1 - 0.03, ..*b })
            .collect();
        let mut bright = vec![([f.x, 0.55, f.z1], 1.5)];
        bright.extend(room.windows.iter().map(|w| {
            let (m, y) = ((w.a + w.b) / 2.0, w.sill + 0.45);
            let p = match w.wall {
                Side::Back => [m, y, r.z0],
                Side::Front => [m, y, r.z1],
                Side::Left => [r.x0, y, m],
                Side::Right => [r.x1, y, m],
            };
            (p, 1.0)
        }));
        bright.extend(room.boxes.iter().filter(|b| b.kind == "wallLamp" || b.kind == "candles").map(|b| ([b.x, (b.y0 + b.y1) / 2.0, b.z], 0.6)));
        let (g, reached) = room.reached();
        Sights { room, shut, block, bright, free: reached.iter().map(|&c| g.place(c)).collect() }
    }

    /// The best cameras for one part of the floor: up to five of each kind, the best first.
    fn best(&self, z: &Zone, eyes: &[Place]) -> Vec<Candidate> {
        let r = &self.room.r;
        let mid = z.mid();
        let all: Vec<Spot> = self.free.iter().filter(|p| z.holds(**p)).copied().collect();
        // about 22 places stand for all of them
        let step = round((all.len() as f64 / 22.0).sqrt()).max(1.0);
        let mut places: Vec<Spot> = all.iter().filter(|p| round((p[0] - r.x0) / CELL) % step == 0.0 && round((p[1] - r.z0) / CELL) % step == 0.0).copied().collect();
        if places.is_empty() {
            places = if all.is_empty() { vec![mid] } else { all.clone() };
        }
        let mut out = Vec::new();
        for shot in &SHOTS {
            let mut list: Vec<Candidate> = eyes.iter().filter(|q| q.shot.name == shot.name).flat_map(|q| self.rough(q, mid, &places)).collect();
            list.sort_by(|a, b| b.v.total_cmp(&a.v));
            // not all from one spot
            let mut some: Vec<Candidate> = Vec::new();
            for c in &list {
                if some.len() >= 60 {
                    break;
                }
                if some.iter().filter(|o| (o.eye.e[0] - c.eye.e[0]).hypot(o.eye.e[2] - c.eye.e[2]) < 0.5).count() < 3 {
                    some.push(*c);
                }
            }
            let mut done = Vec::new();
            for c in &mut some {
                if self.finer(c, &all, &places) {
                    done.push(*c);
                }
                if done.len() >= 22 {
                    break;
                }
            }
            done.sort_by(|a, b| b.v.total_cmp(&a.v));
            if done.is_empty() {
                // the first will do when none is good, for less
                out.extend(some.first().map(|c| Candidate { v: c.v - 80.0, ..*c }));
            } else {
                out.extend(done.into_iter().take(5));
            }
        }
        out
    }

    /// A camera from one place for each height of the picture, looking the best way: what is quickly told of it.
    fn rough(&self, q: &Place, mid: Spot, places: &[Spot]) -> Vec<Candidate> {
        let mut out = Vec::new();
        let e = q.e;
        let (dx, dz) = (mid[0] - e[0], mid[1] - e[2]);
        let d = dx.hypot(dz);
        if d < 1.7 {
            return out;
        }
        let yaw = dx.atan2(dz);
        let p0 = (e[1].atan2(d) + (e[1] - TALL).atan2(d)) / 2.0;
        for fov in [42.0, 48.0, 54.0] {
            let k = (fov * RAD / 2.0_f64).tan();
            let tall = TALL / (2.0 * d * k);
            if !(0.34..=0.8).contains(&tall) {
                continue;
            }
            let mut pick: Option<(f64, Eye, f64)> = None;
            for dy in [-0.3, -0.15, 0.0, 0.15, 0.3] {
                for dp in [-0.17, -0.1, -0.03, 0.04, 0.11] {
                    let c = eye_of(e, yaw + dy, cap(p0 + dp, -0.2, 0.75), fov, q.shot.roll);
                    let inside = places.iter().filter(|p| c.whole(**p)).count() as f64 / places.len() as f64;
                    let mut lit = 0.0_f64;
                    for (b, worth) in &self.bright {
                        if let Some(s) = c.see(*b) {
                            if s[0].abs() < 1.2 && s[1].abs() < 0.9 && s[2] > d * 0.85 {
                                lit = lit.max(*worth);
                            }
                        }
                    }
                    let v = -70.0 * (0.9 - inside).max(0.0) + inside * 4.0 + lit * 1.6;
                    if pick.is_none_or(|p| v > p.0) {
                        pick = Some((v, c, inside));
                    }
                }
            }
            let Some((v, eye, inside)) = pick else {
                continue;
            };
            let bare = net_of(&eye, &[], &self.room.r);
            let size = eye.tall(mid);
            let v = -25.0 * (bare.floor - 0.38).max(0.0) - 30.0 * (bare.ceil - 0.2).max(0.0) + v + q.fit - 40.0 * (0.38 - size).max(size - 0.72).max(0.0) - (size - 0.52).abs() * 3.0;
            out.push(Candidate { name: q.shot.name, eye, v, d, h: e[1], size, inside });
        }
        out
    }

    /// Rates a camera with everything that stands in the room. False when a walker is covered too often.
    fn finer(&self, c: &mut Candidate, all: &[Spot], places: &[Spot]) -> bool {
        let eye = c.eye;
        let hid = places.iter().filter(|p| covered(eye.e, **p, &self.shut)).count() as f64 / places.len() as f64;
        c.v -= 60.0 * (hid - 0.12).max(0.0) + hid * 5.0 + if hid > 0.18 { 25.0 } else { 0.0 };
        if hid >= 0.4 {
            return false;
        }
        if !all.is_empty() {
            c.inside = all.iter().filter(|p| eye.whole(**p)).count() as f64 / all.len() as f64;
        }
        // nor someone's head right before the eye
        for b in self.room.boxes.iter().filter(|b| b.kind == "person") {
            if let Some(q) = eye.see([b.x, 1.5, b.z]) {
                if q[2] < 2.4 && q[0].abs() < WIDE && q[1] > -1.3 && q[1] < 1.1 {
                    c.v -= (2.4 - q[2]) * 40.0;
                }
            }
        }
        // nor the ring of candles
        for b in self.room.boxes.iter().filter(|b| b.kind == "candles" || b.kind == "wallLamp") {
            if let Some(q) = eye.see([b.x, (b.y0 + b.y1) / 2.0, b.z]) {
                if q[2] < 2.2 && q[0].abs() < WIDE * 1.1 && q[1].abs() < 1.5 {
                    c.v -= (2.2 - q[2]) * 60.0;
                }
            }
        }
        c.v -= 90.0 * (0.9 - c.inside).max(0.0) + if c.inside < 0.83 { 30.0 } else { 0.0 };
        let net = net_of(&eye, &self.block, &self.room.r);
        let (floor, ceil) = (net.floor, net.ceil);
        let (mut near, mut big, mut clutter) = (0.0, 0.0_f64, 0.0);
        for ((b, &s), &edge) in self.block.iter().zip(&net.got).zip(&net.edge) {
            let d = ((b.x0 + b.x1) / 2.0 - eye.e[0]).hypot((b.z0 + b.z1) / 2.0 - eye.e[2]);
            if d < (c.d * 0.7).min(2.0) && edge && !b.hung {
                near += s.min(0.14);
            }
            big = big.max(s);
            clutter += s;
        }
        if c.size < 0.37 || c.size > 0.72 {
            c.v -= 20.0;
        }
        // what stands close by belongs to the border of the picture, not to its middle
        c.v -= 80.0 * (net.front - 0.025).max(0.0) + 110.0 * (net.close - 0.11).max(0.0);
        c.v += -110.0 * (floor - 0.25).max(0.0) - floor * 6.0 - 90.0 * (ceil - 0.16).max(0.0) - if floor > 0.3 { 22.0 } else { 0.0 } - if ceil > 0.17 { 20.0 } else { 0.0 } + near.min(0.2) * 14.0 - 30.0 * (big - 0.24).max(0.0) + clutter.min(0.35) * 4.0;
        // the door seen from along a wall
        if c.name == "wall" {
            if let Some(s) = eye.see([self.room.plan.door.x, 1.1, self.room.r.z1]) {
                if s[0].abs() < 1.2 && s[1].abs() < 0.8 {
                    c.v += 2.5;
                }
            }
        }
        true
    }
}
