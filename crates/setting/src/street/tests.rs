//! The street of generated towns: every thing on its tile, houses on their footprints, room to walk, and the picture's
//! answers.

use super::land::{self, middle, tile_m};
use super::stand::{self, Item, What};
use crate::plan::{house_of, Town};
use crate::{Floor, Moment, Pick, Scene, Season, Setting, Spot};
use scenery::scene::solid_of;
use solid::{Mesh, Styling, Take, Val, Weather, World as Solids};
use std::sync::Arc;
use world::{Params, Pos, Tile, World};

const SEEDS: [u64; 5] = [1, 2, 3, 4, 5];
const STYLE: &str = include_str!("../../../app-game/src/world-style.json");

fn town_of(seed: u64) -> (World, Town) {
    let world = genesis::generate(&Params { seed, size: 48, ..Params::default() });
    let town = Town::of(&world);
    (world, town)
}
fn tiles(town: &Town) -> impl Iterator<Item = Pos> + '_ {
    let n = town.map.size();
    (0..n * n).map(move |i| Pos::new(i % n, i / n))
}
/// The triangles of an item where it stands.
fn placed(item: &Item) -> Option<Solids> {
    let k: Arc<Mesh> = solid_of(&item.d)?;
    let mut w = Solids::new();
    w.take(&k, &Take { at: item.at, turn: item.turn, scale: item.scale, ..Take::default() });
    Some(w)
}
/// A mesh without the triangles of some parts, by the beginnings of their names.
fn without(mut k: Mesh, parts: &[&str]) -> Mesh {
    let left: Vec<usize> = (0..k.nt()).filter(|&i| !parts.iter().any(|p| k.parts[usize::from(k.tp[i])].starts_with(p))).collect();
    k.i = left.iter().flat_map(|&i| [k.i[i * 3], k.i[i * 3 + 1], k.i[i * 3 + 2]]).collect();
    (k.tm, k.tp) = (left.iter().map(|&i| k.tm[i]).collect(), left.iter().map(|&i| k.tp[i]).collect());
    k
}
fn everything(town: &Town) -> Vec<Item> {
    let n = town.map.size();
    stand::standing(town, [0, 0, n - 1, n - 1], Season::Summer, 12.0, stand::WOOD_DETAIL)
}

#[test]
fn every_tile_that_stands_has_its_solid_on_it() {
    for seed in SEEDS {
        let (_, town) = town_of(seed);
        let t = tile_m(&town);
        let items = everything(&town);
        let boxes: Vec<_> = items.iter().filter_map(|i| placed(i).map(|w| (i.what, w.lumps[0].lo, w.lumps[0].hi))).collect();
        assert_eq!(boxes.len(), items.len(), "seed {seed}: a solid is missing");
        for p in tiles(&town) {
            let [x, z] = middle(&town, p);
            let tile = town.map.get(p);
            match tile {
                Tile::Tree | Tile::Rock | Tile::Water | Tile::Bridge | Tile::Field | Tile::Well | Tile::Stall | Tile::Lamp | Tile::Gate | Tile::GateOpen => {
                    // a crown, an open leaf and a lantern on a wall or an arm stand off the middle
                    let off = matches!(tile, Tile::Tree | Tile::GateOpen | Tile::Lamp);
                    let slack = if off { t / 2.0 } else { 0.2 * t };
                    let on = boxes.iter().filter(|b| b.0 == What::Tile(p)).any(|(_, lo, hi)| {
                        ((lo[0] + hi[0]) / 2.0 - x).abs() <= slack + 0.01 && ((lo[2] + hi[2]) / 2.0 - z).abs() <= slack + 0.01
                    });
                    assert!(on, "seed {seed}: no solid on {tile:?} at {p:?}: {:?}", boxes.iter().filter(|b| b.0 == What::Tile(p)).collect::<Vec<_>>());
                }
                Tile::Fence => {
                    let over = boxes.iter().any(|(_, lo, hi)| x >= lo[0] - 0.05 && x <= hi[0] + 0.05 && z >= lo[2] - 0.05 && z <= hi[2] + 0.05);
                    assert!(over, "seed {seed}: no fence on {p:?}");
                }
                _ => {}
            }
        }
    }
}

#[test]
fn every_house_covers_its_footprint_with_its_door_at_the_entry() {
    for seed in SEEDS {
        let (_, town) = town_of(seed);
        let t = tile_m(&town);
        for place in town.places.iter().filter(|p| town.building(p.id).is_some()) {
            let house = house_of(&town, place.id).expect("a house");
            // what hangs out over the street is not the building: ivy, the sign on its arm, the step at the door
            let mut all = Solids::new();
            all.take(&without(house.mesh(Season::Summer), &["ivy", "stem", "sign", "chain", "emblem", "step"]), &Take { at: house.at, turn: house.turn, ..Take::default() });
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for &i in &all.i {
                for a in 0..3 {
                    let v = f64::from(all.v[i as usize * 8 + a]);
                    (lo[a], hi[a]) = (lo[a].min(v), hi[a].max(v));
                }
            }
            let (x0, z0) = (f64::from(place.corner.x) * t, f64::from(place.corner.y) * t);
            let (x1, z1) = (x0 + f64::from(place.width) * t, z0 + f64::from(place.height) * t);
            let name = &place.name;
            assert!(lo[0] <= x0 + 0.1 && lo[2] <= z0 + 0.1 && hi[0] >= x1 - 0.1 && hi[2] >= z1 - 0.1, "seed {seed} {name}: the house does not cover its footprint: {lo:?} {hi:?} {x0} {z0} {x1} {z1}");
            let most = t / 2.0 + 0.01;
            assert!(lo[0] >= x0 - most && lo[2] >= z0 - most && hi[0] <= x1 + most && hi[2] <= z1 + most, "seed {seed} {name}: the house reaches too far: {lo:?} {hi:?} {x0} {z0} {x1} {z1}");
            let leaves = house.leaves(0.0);
            assert!(!leaves.is_empty(), "seed {seed} {name}: no door");
            let mut door = Solids::new();
            for (d, at, turn) in &leaves {
                door.take(&solid_of(d).expect("a leaf"), &Take { at: *at, turn: *turn, ..Take::default() });
            }
            let [ex, ez] = middle(&town, place.entry);
            let (x, z) = ((door.lo[0] + door.hi[0]) / 2.0, (door.lo[2] + door.hi[2]) / 2.0);
            assert!((x - ex).abs() <= t / 2.0 + 0.05 && (z - ez).abs() <= t / 2.0 + 0.35, "seed {seed} {name}: the door at {x:.2} {z:.2}, the entry at {ex:.2} {ez:.2}");
        }
    }
}

/// The distance on the ground from a point to the shadow of a triangle.
fn apart(p: [f64; 2], tri: [[f64; 2]; 3]) -> f64 {
    let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let s = [side(tri[0], tri[1]), side(tri[1], tri[2]), side(tri[2], tri[0])];
    if s.iter().all(|v| *v > 0.0) || s.iter().all(|v| *v < 0.0) {
        return 0.0;
    }
    (0..3)
        .map(|i| {
            let (a, b) = (tri[i], tri[(i + 1) % 3]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0] * d[0] + d[1] * d[1];
            let u = if l > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
            (p[0] - a[0] - d[0] * u).hypot(p[1] - a[1] - d[1] * u)
        })
        .fold(f64::INFINITY, f64::min)
}
/// Whether a body of 24 cm radius at a point, from a hand above the ground to its head, meets a triangle.
fn meets(w: &Solids, p: [f64; 2]) -> bool {
    let r = 0.24;
    if p[0] + r < w.lo[0] || p[0] - r > w.hi[0] || p[1] + r < w.lo[2] || p[1] - r > w.hi[2] {
        return false;
    }
    (0..w.nt()).any(|t| {
        let c: [[f64; 3]; 3] = [0, 1, 2].map(|k| {
            let o = w.i[t * 3 + k] as usize * 8;
            [f64::from(w.v[o]), f64::from(w.v[o + 1]), f64::from(w.v[o + 2])]
        });
        let (lo, hi) = c.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, q| (a.0.min(q[1]), a.1.max(q[1])));
        hi > 0.3 && lo < 1.6 && apart(p, c.map(|q| [q[0], q[2]])) < r
    })
}

#[test]
fn a_body_walks_every_passable_tile() {
    for seed in SEEDS {
        let (_, town) = town_of(seed);
        let t = tile_m(&town);
        let mut solids: Vec<(String, Solids)> = everything(&town).iter().filter(|i| !i.flat).filter_map(|i| placed(i).map(|w| (format!("{:?} {}", i.what, i.d.s("kind")), w))).collect();
        for place in &town.places {
            let Some(house) = house_of(&town, place.id) else {
                continue;
            };
            let mut w = Solids::new();
            // ivy gives way to whoever passes, and an open shutter swings
            w.take(&without(house.mesh(Season::Summer), &["ivy", "stem", "shutter"]), &Take { at: house.at, turn: house.turn, ..Take::default() });
            solids.push((format!("house {}", place.name), w));
        }
        let open: Vec<Pos> = tiles(&town).filter(|&p| town.map.walkable(p) && town.map.get(p) != Tile::Door).collect();
        let step = open.len().div_ceil(2000).max(1);
        let mut met = Vec::new();
        for &p in open.iter().step_by(step) {
            let at = middle(&town, p);
            let near = solids.iter().filter(|(_, w)| (w.lo[0] - at[0]) < t && (at[0] - w.hi[0]) < t);
            for (name, w) in near {
                if meets(w, at) {
                    met.push(format!("{:?} {p:?} meets {name}", town.map.get(p)));
                }
            }
        }
        assert!(met.is_empty(), "seed {seed}: {} of {} tiles meet a solid: {:#?}", met.len(), open.len() / step, &met[..met.len().min(12)]);
    }
}

fn pictured(world: &World) -> Setting {
    let styling = Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling");
    let mut setting = Setting::new(world, styling);
    setting.size(480, 320, 1);
    setting
}
fn noon() -> Moment {
    Moment { hour: 12.0, weather: Weather::named("clear").expect("clear"), season: Season::Summer, day: 1 }
}
fn spot(p: Pos) -> Spot {
    Spot { floor: Floor::Out, x: p.x * 256 + 128, y: p.y * 256 + 128 }
}
fn look(setting: &mut Setting, at: Spot) -> Vec<u8> {
    let done = setting.wait_until_ready(at, &noon(), 120_000);
    assert!(done >= 1.0, "the picture at {at:?} is not whole after two minutes: {done}");
    setting.draw(None, 1.0).to_vec()
}
/// A tile of open ground with open ground all round it, near the square.
fn open_ground(town: &Town) -> Pos {
    let c = town.map.size() / 2;
    let open = |p: Pos| (-1..=2).all(|dx| (-1..=1).all(|dy| matches!(town.map.get(Pos::new(p.x + dx, p.y + dy)), Tile::Grass | Tile::Tuft | Tile::Path | Tile::Dirt)));
    tiles(town).filter(|&p| open(p)).min_by_key(|p| (p.x - c).abs() + (p.y - c).abs()).expect("open ground")
}

#[test]
fn the_picture_answers_where_things_are() {
    for seed in SEEDS {
        let (world, town) = town_of(seed);
        let mut setting = pictured(&world);
        let here = open_ground(&town);
        let first = look(&mut setting, spot(here));
        assert!(first.chunks(4).any(|p| p[..3] != [0, 0, 0]), "seed {seed}: a black picture");
        let q = setting.see(spot(here), 0).expect("the watcher is in view");
        assert!((q[0] - 240.0).abs() <= 1.0 && (q[1] - 160.0).abs() <= 1.0, "seed {seed}: the watcher at {q:?}");
        let east = Pos::new(here.x + 1, here.y);
        let q = setting.see(spot(east), 0).expect("in view");
        assert_eq!(setting.pick(q[0], q[1]), Some(Pick::Tile(east)), "seed {seed}");
        assert_eq!(setting.metres(spot(here))[1], 0.0);
        // a step of the watcher moves the picture by whole points
        let half = Spot { x: spot(here).x + 40, ..spot(here) };
        setting.watch(half, &noon());
        let moved = setting.draw(None, 1.0).to_vec();
        let by = (40.0_f64 / 256.0 * super::view::TILE_POINTS).round() as usize;
        let row = 480 * 4;
        let same = (0..320).all(|y| moved[y * row..y * row + (480 - by) * 4] == first[y * row + by * 4..(y + 1) * row]);
        assert!(same, "seed {seed}: the background shimmers");
        let mut again = pictured(&world);
        assert_eq!(look(&mut again, spot(here)), first, "seed {seed}: not the same picture twice");
    }
}

#[test]
fn a_thing_and_a_tree_can_be_picked_and_outlined() {
    let (world, town) = town_of(1);
    let mut setting = pictured(&world);
    let here = open_ground(&town);
    let at = Pos::new(here.x + 1, here.y + 1);
    setting.lay(&[crate::Lying { id: 7, kind: world::things::Kind::Barrel, count: 1, lies: crate::Lies::Tile(at) }]);
    look(&mut setting, spot(here));
    let runs = setting.runs(&Pick::Thing(7));
    assert!(!runs.is_empty(), "the barrel is not seen");
    let &(y, x0, x1) = &runs[runs.len() / 2];
    assert_eq!(setting.pick(f64::from((x0 + x1) / 2), f64::from(y)), Some(Pick::Thing(7)));
    let t = tile_m(&town);
    assert_eq!(land::tiles_of(&town, [0.0, 0.0, t * 1.5, t * 2.5]), [0, 0, 1, 2]);
}

#[test]
fn what_lies_over_the_street_finds_its_place() {
    let (world, town) = town_of(1);
    let mut setting = pictured(&world);
    let here = open_ground(&town);
    let at = Pos::new(here.x + 1, here.y + 1);
    setting.lay(&[crate::Lying { id: 7, kind: world::things::Kind::Barrel, count: 1, lies: crate::Lies::Tile(at) }]);
    look(&mut setting, spot(here));
    // somebody as wide as a hand, a metre high, on the tile west of the watcher
    let west = Pos::new(here.x - 1, here.y);
    let mut k = solid::Kit::new();
    let m = k.mat([200.0, 60.0, 60.0], solid::Stuff::Cloth, None);
    k.block("body", m, [0.0, 0.0, 0.0], [0.3, 1.0, 0.3], solid::BoxOpt::default());
    let mut folk = Solids::new();
    folk.take(&k.mesh, &Take { at: setting.metres(spot(west)), thing: 3, ..Take::default() });
    setting.draw(Some(Arc::new(folk)), 1.0);

    let (barrel, person) = (Pick::Thing(7), Pick::Person(3));
    let points = |runs: Vec<(u32, u32, u32)>| runs.into_iter().flat_map(|(y, a, b)| (a..=b).map(move |x| (y, x))).collect::<std::collections::BTreeSet<_>>();
    let (one, two) = (points(setting.runs(&barrel)), points(setting.runs(&person)));
    assert!(!one.is_empty() && !two.is_empty());
    assert_eq!(points(setting.runs_of(&[barrel.clone(), person.clone()])), one.union(&two).copied().collect());
    for (pick, seen, tile) in [(&barrel, &one, at), (&person, &two, west)] {
        let [lo, hi] = setting.extent(pick).expect("a box");
        let mid = setting.metres(spot(tile));
        assert!(lo[0] <= mid[0] && mid[0] <= hi[0] && lo[2] <= mid[2] && mid[2] <= hi[2] && hi[1] - lo[1] > 0.3, "{pick:?}: {lo:?} {hi:?}");
        // all that is seen of it lies in the box round its corners
        let corners = (0..8).map(|n| [0, 1, 2].map(|a| if n >> a & 1 == 0 { lo[a] } else { hi[a] })).map(|p| setting.toward_place(p).expect("a picture"));
        let (mut a, mut b) = ([f64::MAX; 2], [f64::MIN; 2]);
        for q in corners {
            (a, b) = ([a[0].min(q[0]), a[1].min(q[1])], [b[0].max(q[0]), b[1].max(q[1])]);
        }
        let inside = |&(y, x): &(u32, u32)| (a[0] - 4.0..=b[0] + 4.0).contains(&f64::from(x)) && (a[1] - 4.0..=b[1] + 4.0).contains(&f64::from(y));
        assert!(seen.iter().all(inside), "{pick:?}");
        let &(y, x) = seen.iter().nth(seen.len() / 2).expect("a point");
        let (_, over) = setting.floor_at(f64::from(x), f64::from(y)).expect("a floor");
        assert_eq!(over.is_infinite(), *pick == person, "{pick:?} is {over} over the floor");
    }
    // bare ground is the floor, where the picture says it is
    let q = setting.see(spot(here), 0).expect("in view");
    let (found, over) = setting.floor_at(q[0], q[1]).expect("a floor");
    assert!(over.abs() < 0.05 && (found.x - spot(here).x).abs() < 8 && (found.y - spot(here).y).abs() < 8, "{found:?}, {over}");
    assert!(setting.before(q[0], q[1], spot(Pos::new(here.x, here.y - 1))) && !setting.before(q[0], q[1], spot(Pos::new(here.x, here.y + 1))));
    // out of the picture there is still a way toward a place
    let far = spot(Pos::new(here.x + 12, here.y));
    assert_eq!(setting.see(far, 0), None);
    assert!(setting.toward(far, 0).expect("a picture")[0] > 480.0);
    assert_eq!((setting.looking(), setting.extent(&Pick::Thing(99))), (None, None));
    assert_eq!(setting.spot_under(setting.metres(far)), Some(far));
}

/// A street with its painter, looking at open ground at noon.
fn standing_there() -> (super::Street, super::Maker, Arc<Town>, Spot) {
    let (_, town) = town_of(1);
    let town = Arc::new(town);
    let styling = Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling");
    let (mut street, maker) = super::Street::new(town.clone(), styling);
    let eye = spot(open_ground(&town));
    street.size(480, 320, 1);
    street.watch(eye, &noon());
    (street, maker, town, eye)
}

#[test]
fn a_door_that_is_shut_again_goes_back_to_the_still_picture() {
    let (mut street, _, town, _) = standing_there();
    let place = town.places.iter().find(|p| town.building(p.id).is_some()).expect("a house");
    let opening = house_of(&town, place.id).expect("a house").door;
    let door = crate::Part::Door { place: place.id, level: 0, opening };
    street.part(door, 0.5, false);
    assert!(street.moved.contains(&door));
    street.part(door, 0.0, false);
    assert!(street.movers.parts.is_empty() && street.moved.is_empty());
}

#[test]
fn a_change_while_indoors_is_recorded_by_its_place() {
    let (mut street, _, town, eye) = standing_there();
    street.leave();
    let (oldest, at) = (street.changes.oldest, town.metres(eye));
    street.change([at[0], at[2]], [1.0, 1.0], true);
    street.changes.commit();
    assert_eq!((street.changes.oldest, street.changes.log.len()), (oldest, 1));
}

#[test]
fn only_what_stands_asks_for_a_new_light() {
    let (mut street, _, town, eye) = standing_there();
    let (before, at) = (street.changes.shaded, town.metres(eye));
    street.change([at[0], at[2]], [1.0, 1.0], false);
    street.changes.commit();
    assert_eq!(street.changes.shaded, before);
    street.change([at[0], at[2]], [1.0, 1.0], true);
    street.changes.commit();
    assert_eq!(street.changes.shaded, street.changes.version);
    let p = open_ground(&town);
    let shades = |tile: Tile| {
        let mut new = (*town).clone();
        new.map.set(p, tile);
        stand::changes(&town, &new, &[p], Season::Summer, stand::WOOD_DETAIL).iter().any(|c| c.2)
    };
    assert!(shades(Tile::Rock) && !shades(Tile::Water));
}

#[test]
fn a_world_serves_other_quarters_until_a_lamp_is_lit() {
    let (street, _, town, eye) = standing_there();
    let m = street.measure.expect("a measure");
    let at = town.metres(eye);
    let points = m.points(m.pieces(m.seen(m.centre(at[0], at[2]))));
    let points = [points[0], points[1], points[0] + m.side - 1, points[1] + m.side - 1];
    let moved = std::collections::BTreeSet::new();
    let key = |quarter| super::piece::Key { quarter, weather: Weather::Clear, season: Season::Summer };
    let built = |quarter| {
        let ask = super::build::Ask { town: &town, things: &[], moved: &moved, season: Season::Summer, detail: stand::WOOD_DETAIL, hour: key(quarter).hour(), ground: true, threads: 1 };
        let mut lab = super::maker::Lab::default();
        lab.build(&m, points, &key(quarter), 0, &ask, &mut super::build::Cache::default());
        lab
    };
    let noon = built(48);
    assert!(noon.serves(&m, &points, &key(49), 0) && !noon.serves(&m, &points, &key(52), 0) && !noon.serves(&m, &points, &key(49), 1));
    // the lamps of the posts are lit at seven in the evening
    let dusk = built(75);
    assert!(dusk.serves(&m, &points, &key(75), 0) && !dusk.serves(&m, &points, &key(76), 0));
}

#[test]
fn a_step_of_the_painter_draws_a_few_pieces() {
    let (mut street, mut maker, _, _) = standing_there();
    let Some(crate::Work::Street(wish)) = street.wish() else { panic!("no wish") };
    let mut drawn = 0;
    for _ in 0..8 {
        // the same wish runs out of pieces once they are all sent
        if !maker.step(&wish) {
            break;
        }
        let step = street.plan.answers.try_iter().count();
        assert!(step <= 6, "{step} pieces in one step");
        drawn += step;
    }
    assert!(drawn > 0);
}
