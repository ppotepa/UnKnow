//! One room as a scene, with its people and its first camera.
use super::eye::{covered, eye_of};
use super::extent::Block;
use super::{Room, Spot};
use crate::town::someone;
use solid::math::{fixed, mix, sub};
use solid::Val;

/// Where the walker starts: in the middle ground of the first camera, uncovered.
fn start(m: &Room) -> Spot {
    let walk = m.walk();
    let (Some(cam), Some(&first)) = (m.cams().first(), walk.first()) else {
        return m.gate;
    };
    let eye = [cam.eye[0], cam.eye[1] - m.r.y, cam.eye[2]];
    let d = sub(cam.at, cam.eye);
    let c = eye_of(eye, d[0].atan2(d[2]), (-d[1]).atan2(d[0].hypot(d[2])), cam.fov, cam.roll);
    let boxes: Vec<Block> = m.boxes.iter().filter(|b| b.kind != "candles").copied().collect();
    let (mut start, mut best) = (first, -1e9);
    for (i, a) in walk.iter().enumerate() {
        let b = walk[(i + 1) % walk.len()];
        for j in 0..8 {
            let t = f64::from(j) / 8.0;
            let p = [mix(a[0], b[0], t), mix(a[1], b[1], t)];
            let Some(s) = c.see([p[0], 0.9, p[1]]) else {
                continue;
            };
            // not on top of who stands there
            let crowd = m.stands.iter().fold(0.0, |a, q| a + (0.9 - (p[0] - q.at[0]).hypot(p[1] - q.at[1])).max(0.0));
            let v = if c.whole(p) { 4.0 } else { 0.0 } - if covered(eye, p, &boxes) { 5.0 } else { 0.0 } + if cam.zone.holds(p) { 3.0 } else { 0.0 } - (c.tall(p) - 0.5).abs() * 4.0 - s[0].abs() * 1.5 - crowd * 3.0;
            if v > best {
                best = v;
                start = p;
            }
        }
    }
    start
}

/// The scene of a furnished house that stands alone.
pub fn scene(house: &Val, m: &Room) -> Val {
    let who = |n: f64, more: Val| opts! {person: someone(n), y: m.r.y, own: n * 0.13}.with(&more);
    let mut people: Vec<Val> = m.stands.iter().zip([4.0, 8.0]).map(|(q, n)| who(n, opts! {at: q.at, turn: q.turn, action: q.action})).collect();
    // one goes round the room, so that the cameras can follow
    people.push(who(11.0, opts! {at: start(m).map(|v| fixed(v, 3)), turn: 0.0, action: "walk", path: "room", inside: 0.0}));
    let mut things = vec![house.clone()];
    things.extend(m.things.iter().cloned());
    let camera = m.cams().first().map_or(Val::Null, |c| c.to_val());
    opts! {ground: Val::map(), things: Val::List(things), people: Val::List(people), camera: camera, light: opts! {hour: 17.0, weather: "clear"}}
}
