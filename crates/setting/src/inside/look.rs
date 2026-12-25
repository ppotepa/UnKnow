//! People and the leaves of doors in a room look as they do with every lamp asked at every point, though only the strongest are.

use super::cameras::shots;
use super::level::Level;
use super::maker::FEW;
use crate::plan::{house_of, Town};
use crate::{Floor, Spot};
use solid::layer::{MOVING_PART, P0};
use solid::{yard, Kit, Moment, Show, Styles, Styling, Take, Val, View, ViewKind, World};
use std::collections::BTreeMap;
use std::sync::Arc;
use world::{Params, PlaceKind};

#[path = "../../examples/rooms/png.rs"]
mod png;

const STYLE: &str = include_str!("../../../app-game/src/world-style.json");
const SIZE: [usize; 2] = [1152, 918];

/// Ten people where the plan has them stand.
fn folk(town: &Town, level: &Level, room: usize) -> World {
    let plan = town.level(level.place, level.nr).expect("a level");
    let (mut k, mut w) = (Kit::new(), World::new());
    yard::walker(&mut k);
    let lattice = plan.lattice(town.tile_cm);
    let r = plan.rooms[room].cells;
    let free: Vec<_> = (r.y0..r.y1).flat_map(|y| (r.x0..r.x1).map(move |x| world::built::Cell::new(x, y))).filter(|c| lattice.free(*c)).collect();
    for n in 0..10 {
        let (x, y) = free[(n * free.len() / 10 + free.len() / 20) % free.len()].middle();
        let at = town.metres(Spot { floor: Floor::In { place: level.place, level: level.nr }, x, y });
        w.take(&k.mesh, &Take { at, turn: n as f64 * 47.0, thing: n as i32, ..Take::default() });
    }
    w
}

#[test]
fn people_look_as_if_every_lamp_were_asked() {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let town = Town::of(&world);
    let styles = Styles::of(&mut Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"), ViewKind::Room);
    let of = |kind| world.places.iter().find(|p| p.kind == kind && town.building(p.id).is_some()).expect("such a house").id;
    let out = std::env::var("LOOK_OUT").ok();
    let (mut worst, mut darker) = (0.0_f64, 0.0_f64);
    for (name, place, nr) in [("tavern", of(PlaceKind::Tavern), 0), ("home", of(PlaceKind::Home), 0), ("upstairs", of(PlaceKind::Tavern), 1)] {
        let house = Arc::new(house_of(&town, place).expect("a house"));
        let level = Level::new(&town, house, nr, &[]).expect("a level");
        let shot = shots(&town, &level).swap_remove(0);
        for hour in [13.0, 21.0] {
            let mut view = View::new(SIZE[0], SIZE[1]);
            view.threads(4).styled(&styles, false);
            view.set_world(Arc::new(level.still(&Default::default())), &Moment { hour, ..Moment::default() }, &Show { inside: true, ..Show::default() });
            view.look(&shot.camera).draw(None);
            let mut movers = folk(&town, &level, shot.room);
            level.live(&Default::default(), 0.3, &mut movers);
            let movers = Arc::new(movers);
            let mut look = |few| {
                view.few = few;
                view.draw_live(Some(movers.clone()), 0.3);
                (view.live.out.clone(), view.live.part.clone(), view.live.ids.clone(), view.compose())
            };
            let (all, some) = (look(None), look(Some(FEW)));
            assert_eq!((&all.1, &all.2), (&some.1, &some.2));
            let l = &view.live;
            // whose a point is, by the finer point in its middle
            let (mut sum, mut points, mut light) = (0.0, 0, BTreeMap::<i32, [f64; 3]>::new());
            for i in (0..l.cols * l.rows).filter(|i| all.1[*i] >= MOVING_PART) {
                let id = all.2[(i / l.cols * l.q + l.q / 2) * l.w + i % l.cols * l.q + l.q / 2] - P0;
                let Some(who) = movers.lumps.iter().find(|l| (l.t0 as i32..l.t1 as i32).contains(&id)).map(|l| l.thing) else { continue };
                let [a, b] = [&all.0, &some.0].map(|o| [0, 1, 2].map(|n| f64::from(o[i * 4 + n])));
                sum += (0..3).map(|n| (a[n] - b[n]).abs()).sum::<f64>() / 3.0;
                points += 1;
                let of = light.entry(who).or_default();
                (of[0], of[1], of[2]) = (of[0] + a.iter().sum::<f64>(), of[1] + b.iter().sum::<f64>(), of[2] + 1.0);
            }
            let mean = sum / f64::from(points.max(1));
            // somebody of whom only a few points are seen has no brightness of their own; and on somebody in the dark two of
            // 255 are a large part of what there is, and nothing to the eye
            let seen = |v: &&[f64; 3]| v[2] >= 20.0 && (v[1] - v[0]).abs() / v[2] / 3.0 > 2.0;
            let shift = light.values().filter(seen).map(|v| (v[1] / v[0] - 1.0) * 100.0).fold(0.0, |a: f64, b| if b.abs() > a.abs() { b } else { a });
            println!("{name} at {hour}:00: {} people and leaves, {points} points, differ by {mean:.2} of 255 on average; the most changed is {shift:+.1} % as bright; {} lamps", light.len(), view.sight.lamps.len());
            if let Some(dir) = &out {
                for (which, picture) in [("before", &all.3), ("after", &some.3)] {
                    std::fs::write(format!("{dir}/{name}-{hour}-{which}.png"), png::png(picture, SIZE[0], SIZE[1])).expect("a picture");
                }
            }
            (worst, darker) = (worst.max(mean), darker.max(shift.abs()));
        }
    }
    assert!(worst <= 6.0 && darker <= 5.0, "{worst:.2} of 255, {darker:.1} %");
}
