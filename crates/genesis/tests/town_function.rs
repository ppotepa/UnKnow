//! The town as a place that functions (packet 2G5), measured on fifty seeds of the default town:
//! every building has an entrance on its outline, every entrance reaches a road, every entrance
//! has room in front, the roads form one network, there is a public space, farms lie outside the
//! centre, the services are present, and some nature is kept. A failure names its seed and the
//! building or tile at fault. Tests only: nothing here changes the generator or the world.

use std::collections::VecDeque;

use genesis::generate;
use world::{Map, Params, Place, PlaceKind, Pos, Tile, World};

const SEEDS: std::ops::RangeInclusive<u64> = 1..=50;

/// The open ground of a public space: at least this many walkable tiles in one piece of its
/// footprint. The square is 7 by 7 tiles; the well and at most three stalls take four of them,
/// and 30 leaves room for a market crowd to stand and still walk round it.
const PUBLIC_SPACE_TILES: usize = 30;

/// The centre of the town, in tiles from the middle of the square: the square and the first
/// street on each side. Farms must lie outside it.
const CENTRE_RADIUS: i32 = 8;

fn town(seed: u64) -> World {
    generate(&Params {
        seed,
        ..Params::default()
    })
}

/// Runs `check` on each seed and fails once, listing the first fault of every seed that has one.
fn over_seeds(check: impl Fn(&World) -> Result<(), String>) {
    let failures: Vec<String> = SEEDS
        .filter_map(|seed| {
            check(&town(seed))
                .err()
                .map(|what| format!("seed {seed}: {what}"))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of 50 seeds failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The tiles a breadth-first search over `walk` reaches from `start`, the start included.
struct Reached {
    n: i32,
    cells: Vec<bool>,
}

impl Reached {
    fn from(map: &Map, start: Pos, walk: impl Fn(Pos) -> bool) -> Reached {
        let n = map.size();
        let mut reached = Reached {
            n,
            cells: vec![false; (n * n) as usize],
        };
        let mut queue = VecDeque::new();
        if map.contains(start) {
            reached.cells[(start.y * n + start.x) as usize] = true;
            queue.push_back(start);
        }
        while let Some(p) = queue.pop_front() {
            for q in [
                Pos::new(p.x + 1, p.y),
                Pos::new(p.x - 1, p.y),
                Pos::new(p.x, p.y + 1),
                Pos::new(p.x, p.y - 1),
            ] {
                let i = (q.y * n + q.x) as usize;
                if map.contains(q) && !reached.cells[i] && walk(q) {
                    reached.cells[i] = true;
                    queue.push_back(q);
                }
            }
        }
        reached
    }

    fn has(&self, p: Pos) -> bool {
        p.x >= 0
            && p.y >= 0
            && p.x < self.n
            && p.y < self.n
            && self.cells[(p.y * self.n + p.x) as usize]
    }

    fn positions(&self) -> impl Iterator<Item = Pos> + '_ {
        (0..self.n * self.n)
            .filter(|&i| self.cells[i as usize])
            .map(|i| Pos::new(i % self.n, i / self.n))
    }
}

fn inside(place: &Place, p: Pos) -> bool {
    p.x >= place.corner.x
        && p.x < place.corner.x + place.width
        && p.y >= place.corner.y
        && p.y < place.corner.y + place.height
}

fn on_outline(place: &Place, p: Pos) -> bool {
    inside(place, p)
        && (p.x == place.corner.x
            || p.x == place.corner.x + place.width - 1
            || p.y == place.corner.y
            || p.y == place.corner.y + place.height - 1)
}

/// The tile outside a door, straight below it.
fn front(place: &Place) -> Pos {
    Pos::new(place.entry.x, place.entry.y + 1)
}

/// A road: a street or a bridge.
fn road(t: Tile) -> bool {
    matches!(t, Tile::Path | Tile::Bridge)
}

fn square(w: &World) -> &Place {
    w.places
        .iter()
        .find(|p| p.kind == PlaceKind::Square)
        .expect("a square")
}

#[test]
fn every_building_has_an_entrance() {
    over_seeds(|w| {
        for b in w.places.iter().filter(|p| p.indoor) {
            if !on_outline(b, b.entry) || w.map.get(b.entry) != Tile::Door {
                return Err(format!(
                    "{} (place {}) has no door at its entry {},{}",
                    b.name, b.id.0, b.entry.x, b.entry.y
                ));
            }
            let doors = (b.corner.x..b.corner.x + b.width)
                .flat_map(|x| (b.corner.y..b.corner.y + b.height).map(move |y| Pos::new(x, y)))
                .filter(|&p| on_outline(b, p) && w.map.get(p) == Tile::Door)
                .count();
            if doors != 1 {
                return Err(format!(
                    "{} (place {}) has {doors} doors on its outline, not one",
                    b.name, b.id.0
                ));
            }
        }
        Ok(())
    });
}

#[test]
fn every_entrance_reaches_a_road() {
    over_seeds(|w| {
        for b in w.places.iter().filter(|p| p.indoor) {
            let start = front(b);
            if !w.map.walkable(start) {
                return Err(format!(
                    "the tile in front of the door of {} (place {}) is not walkable",
                    b.name, b.id.0
                ));
            }
            // The tile in front is itself a road by construction, so the walk must reach a road beyond it.
            let reached = Reached::from(&w.map, start, |p| w.map.walkable(p));
            if !reached
                .positions()
                .any(|p| p != start && road(w.map.get(p)))
            {
                return Err(format!(
                    "the door of {} (place {}) at {},{} reaches no road",
                    b.name, b.id.0, b.entry.x, b.entry.y
                ));
            }
        }
        Ok(())
    });
}

#[test]
fn every_entrance_has_room() {
    over_seeds(|w| {
        for b in w.places.iter().filter(|p| p.indoor) {
            let at = front(b);
            if !w.map.walkable(at) {
                return Err(format!(
                    "no room at the door of {} (place {}): the tile in front is not walkable",
                    b.name, b.id.0
                ));
            }
            if let Some(other) = w.places.iter().find(|q| q.id != b.id && inside(q, at)) {
                return Err(format!(
                    "the tile in front of the door of {} (place {}) lies in {} (place {})",
                    b.name, b.id.0, other.name, other.id.0
                ));
            }
            let steps = [(1, 0), (-1, 0), (0, 1)].iter().filter(|(dx, dy)| {
                let q = Pos::new(at.x + dx, at.y + dy);
                q != b.entry && w.map.walkable(q)
            });
            if steps.count() == 0 {
                return Err(format!(
                    "the door of {} (place {}) opens onto no tile to step to",
                    b.name, b.id.0
                ));
            }
        }
        Ok(())
    });
}

#[test]
fn all_roads_are_connected() {
    over_seeds(|w| {
        let sq = square(w);
        let reached = Reached::from(&w.map, sq.entry, |p| w.map.walkable(p));
        let n = w.map.size();
        for y in 0..n {
            for x in 0..n {
                let p = Pos::new(x, y);
                if road(w.map.get(p)) && !reached.has(p) {
                    return Err(format!("road tile at {x},{y} is cut off from the square"));
                }
            }
        }
        Ok(())
    });
}

#[test]
fn there_is_a_public_space() {
    over_seeds(|w| {
        let sq = square(w);
        let reached = Reached::from(&w.map, sq.entry, |p| inside(sq, p) && w.map.walkable(p));
        let open = reached.positions().count();
        if open < PUBLIC_SPACE_TILES {
            return Err(format!(
                "the square ({}) has {open} open tiles in one piece, needs {PUBLIC_SPACE_TILES}",
                sq.name
            ));
        }
        Ok(())
    });
}

#[test]
fn farms_lie_outside_the_centre() {
    over_seeds(|w| {
        let c = w.map.size() / 2;
        for f in w.places.iter().filter(|p| p.kind == PlaceKind::Farm) {
            // The fenced area: the footprint with its ring of fence.
            for y in f.corner.y - 1..=f.corner.y + f.height {
                for x in f.corner.x - 1..=f.corner.x + f.width {
                    if (x - c).abs().max((y - c).abs()) <= CENTRE_RADIUS {
                        return Err(format!(
                            "{} (place {}) reaches into the centre at {x},{y}",
                            f.name, f.id.0
                        ));
                    }
                }
            }
        }
        Ok(())
    });
}

#[test]
fn services_are_present() {
    over_seeds(|w| {
        for kind in [PlaceKind::Tavern, PlaceKind::Store, PlaceKind::Well] {
            if !w.places.iter().any(|p| p.kind == kind) {
                let have: Vec<String> = w.places.iter().map(|p| format!("{:?}", p.kind)).collect();
                return Err(format!("no {kind:?}; the world has {}", have.join(", ")));
            }
        }
        Ok(())
    });
}

#[test]
fn some_nature_is_kept() {
    over_seeds(|w| {
        let c = w.map.size() / 2;
        let n = w.map.size();
        let mut trees = 0;
        for y in 0..n {
            for x in 0..n {
                if (x - c).abs().max((y - c).abs()) <= 40 && w.map.get(Pos::new(x, y)) == Tile::Tree
                {
                    trees += 1;
                }
            }
        }
        if trees < 100 {
            return Err(format!(
                "{trees} trees within 40 tiles of the square, needs 100"
            ));
        }
        Ok(())
    });
}

// Districts (packet 2G5): `genesis::districts` names the parts of the town.

use genesis::districts::{district_at, district_of_place, District};

#[test]
fn every_plot_has_a_district() {
    over_seeds(|w| {
        for p in &w.places {
            let d = district_of_place(p);
            // The plot's own tiles agree with its district, except where the centre covers it.
            let mid = Pos::new(p.corner.x + p.width / 2, p.corner.y + p.height / 2);
            let at = district_at(w, mid);
            if at != d && at != District::Centre {
                return Err(format!(
                    "{} (place {}) is {d:?} but its middle lies in {at:?}",
                    p.name, p.id.0
                ));
            }
        }
        Ok(())
    });
}

#[test]
fn every_district_kind_is_present() {
    over_seeds(|w| {
        let n = w.map.size();
        let mut tiles = std::collections::HashSet::new();
        for y in 0..n {
            for x in 0..n {
                tiles.insert(district_at(w, Pos::new(x, y)));
            }
        }
        for d in District::ALL {
            if !tiles.contains(&d) {
                return Err(format!("no tile lies in {d:?}"));
            }
        }
        // And by plot: a public space, farms, services (nature has no plots).
        for d in [
            District::Centre,
            District::Homes,
            District::Services,
            District::Farms,
        ] {
            if !w.places.iter().any(|p| district_of_place(p) == d) {
                return Err(format!("no plot belongs to {d:?}"));
            }
        }
        Ok(())
    });
}

/// The centre is one square block, so one piece. The other districts are not required to be
/// one piece: homes and services alternate along the same streets (the generator fills each
/// street's row with whatever comes next in its queue), and farms and nature ring the town on
/// several sides. Instead each plot must lie near its own kind's streets: a plot outside the
/// centre has its entrance tile in the district of its own kind or in the centre.
#[test]
fn the_centre_is_one_piece_and_plots_face_their_district() {
    over_seeds(|w| {
        let sq = square(w);
        let reached = Reached::from(&w.map, sq.entry, |p| {
            district_at(w, p) == District::Centre && w.map.walkable(p)
        });
        let open = reached.positions().count();
        if open < PUBLIC_SPACE_TILES {
            return Err(format!("only {open} walkable centre tiles in one piece"));
        }
        for p in w.places.iter().filter(|p| p.indoor) {
            let at = district_at(w, p.entry);
            if at != district_of_place(p) && at != District::Centre {
                return Err(format!(
                    "the door of {} (place {}) lies in {at:?}, not {:?}",
                    p.name,
                    p.id.0,
                    district_of_place(p)
                ));
            }
        }
        Ok(())
    });
}
