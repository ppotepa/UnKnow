use super::*;

/// A room of 12 by 9 cells inside walls one cell thick, a doorway three cells wide in the south wall, a table.
fn hut() -> Level {
    Level {
        nr: 0,
        cells: Rect::new(0, 0, 14, 11),
        rooms: vec![Room { cells: Rect::new(1, 1, 13, 10), purpose: RoomUse::Living }],
        openings: vec![Opening { kind: OpeningKind::Door, cells: Rect::new(6, 10, 9, 11), out: Some(Side::South) }, Opening { kind: OpeningKind::Window, cells: Rect::new(3, 0, 5, 1), out: Some(Side::North) }],
        fixtures: vec![Fixture { kind: FixtureKind::Table, floor: Rect::new(4, 4, 8, 6).in_units(), facing: Side::South, seed: 1 }, Fixture { kind: FixtureKind::Rug, floor: Rect::new(9, 2, 12, 4).in_units(), facing: Side::South, seed: 2 }],
        stations: Vec::new(),
    }
}

#[test]
fn a_body_keeps_off_walls_and_furniture_and_passes_the_door() {
    let l = hut().lattice(120);
    // beside the wall a body would touch it; one cell further it stands free
    assert!(!l.free(Cell::new(1, 1)));
    assert!(l.free(Cell::new(2, 2)));
    // of a doorway three cells wide the middle one is passed
    assert!(!l.free(Cell::new(6, 10)) && l.free(Cell::new(7, 10)) && !l.free(Cell::new(8, 10)));
    // nobody walks through a window, a table is in the way, a rug is not
    assert!(!l.free(Cell::new(3, 0)));
    assert!(!l.free(Cell::new(5, 5)) && !l.free(Cell::new(8, 5)) && l.free(Cell::new(9, 7)));
    assert!(l.free(Cell::new(10, 3)));
}

#[test]
fn no_corner_is_cut() {
    let l = hut().lattice(120);
    // in the open room one steps straight on; in the doorway the only way is in, and never slantwise past a jamb
    let around: Vec<Cell> = l.around(Cell::new(9, 7)).collect();
    assert!(around.contains(&Cell::new(10, 7)) && around.contains(&Cell::new(9, 8)));
    assert!(l.around(Cell::new(7, 10)).all(|c| c == Cell::new(7, 9)));
}

#[test]
fn a_position_knows_its_cell_and_room() {
    assert_eq!(Cell::of(-1, 64), Cell::new(-1, 1));
    assert_eq!(Cell::new(5, 9).tile(), Pos::new(1, 2));
    assert_eq!(units(24, 120), 51);
    let h = hut();
    assert_eq!(h.room_at(3 * CELL, 3 * CELL), Some(0));
    assert_eq!(h.room_at(7 * CELL, 10 * CELL + 5), None);
}

/// The sample house away from the origin, and a cell of it counted from its corner.
const CORNER: Pos = Pos::new(10, 4);

fn house() -> Building {
    Building::sample(PlaceId(1), CORNER)
}

fn cell(x: i32, y: i32) -> Cell {
    Cell::new(CORNER.x * FINE + x, CORNER.y * FINE + y)
}

fn at(x: i32, y: i32) -> (i32, i32) {
    cell(x, y).middle()
}

/// Every cell that can be walked to on a level from one cell.
fn walked(l: &Lattice, from: Cell) -> Vec<Cell> {
    let mut seen = vec![from];
    let mut i = 0;
    while i < seen.len() {
        for c in l.around(seen[i]) {
            if !seen.contains(&c) {
                seen.push(c);
            }
        }
        i += 1;
    }
    seen
}

#[test]
fn the_sample_house_can_be_walked_from_its_door_to_every_station() {
    let b = house();
    assert_eq!(b.door, cell(7, 15));
    assert_eq!(b.step, Pos::new(11, 8));
    assert_eq!(b.levels.iter().map(|l| l.nr).collect::<Vec<_>>(), [-1, 0, 1]);
    for (nr, start) in [(0, b.door), (-1, b.links[0].low.1), (1, b.links[1].high.1)] {
        let level = b.level(nr).unwrap();
        let lattice = level.lattice(120);
        assert!(lattice.free(start), "level {nr} starts in a free cell");
        let seen = walked(&lattice, start);
        for s in &level.stations {
            assert!(seen.contains(&s.stand), "level {nr}: {s:?}");
            assert!((s.fixture as usize) < level.fixtures.len());
        }
        for (here, _, _) in b.links_of(nr) {
            assert!(seen.contains(&here), "level {nr}: the link at {here:?}");
        }
        assert!(level.stations.windows(2).all(|w| (w[0].fixture, w[0].task as u8) <= (w[1].fixture, w[1].task as u8)));
    }
}

#[test]
fn a_position_has_a_level_a_room_or_a_doorway() {
    let b = house();
    let room = |nr: i8, x: i32, y: i32| b.room_at(nr, at(x, y).0, at(x, y).1).map(|(l, r)| (l.nr, l.rooms[r].purpose));
    assert_eq!(room(0, 5, 9), Some((0, RoomUse::Shop)));
    assert_eq!(room(0, 18, 9), Some((0, RoomUse::Living)));
    assert_eq!(room(1, 5, 9), Some((1, RoomUse::Bedroom)));
    assert_eq!(room(-1, 5, 9), Some((-1, RoomUse::Store)));
    // the doorway, the wall, the ground beside the cellar, a level the house has not
    assert_eq!((room(0, 14, 7), room(0, 14, 3), room(-1, 18, 9), room(2, 5, 9)), (None, None, None, None));
    let ground = b.level(0).unwrap();
    let doorway = |x: i32, y: i32| ground.doorway_at(at(x, y).0, at(x, y).1);
    assert_eq!((doorway(7, 15), doorway(14, 7), doorway(19, 0), doorway(5, 9)), (Some(0), Some(1), None, None));
    let beside = |o: usize| ground.rooms.iter().map(|r| ground.openings[o].beside(r)).collect::<Vec<_>>();
    assert_eq!((beside(0), beside(1), beside(2)), (vec![true, false], vec![true, true], vec![false, true]));
}

#[test]
fn a_doorway_is_together_with_the_rooms_beside_it() {
    let b = house();
    let l = b.level(0).unwrap();
    let together = |p: (i32, i32), q: (i32, i32)| {
        assert_eq!(l.together(p, q), l.together(q, p));
        l.together(p, q)
    };
    assert!(together(at(2, 2), at(12, 13)));
    assert!(!together(at(12, 7), at(16, 7)));
    assert!(together(at(14, 7), at(12, 7)) && together(at(14, 7), at(16, 7)) && together(at(14, 6), at(14, 8)));
    // the outer doorway opens into the shop alone; who stands in two doorways of the shop is together over it
    assert!(together(at(7, 15), at(5, 9)) && !together(at(7, 15), at(16, 7)) && together(at(7, 15), at(14, 7)));
    // a wall is with nobody
    assert!(!together(at(14, 3), at(14, 3)));
}

#[test]
fn a_line_of_cells_is_whole_and_the_same_both_ways() {
    for (dx, dy) in [(0, 0), (5, 0), (0, -5), (4, 4), (7, 3), (-3, 8), (-9, -2), (2, -1)] {
        let (a, b) = (Cell::new(3, -2), Cell::new(3 + dx, -2 + dy));
        let there: Vec<Cell> = line(a, b).collect();
        assert_eq!(there, line(b, a).collect::<Vec<_>>());
        assert_eq!(there.len() as i32, dx.abs().max(dy.abs()) + 1);
        assert_eq!((there[0], there[there.len() - 1]), (a.min(b), a.max(b)));
        assert!(there.windows(2).all(|w| (w[0].x - w[1].x).abs() <= 1 && (w[0].y - w[1].y).abs() <= 1));
    }
}

#[test]
fn sight_goes_through_an_open_doorway_and_no_wall() {
    let b = house();
    let sees = |nr: i8, p: (i32, i32), q: (i32, i32), open: bool| {
        let (p, q) = ((nr, at(p.0, p.1).0, at(p.0, p.1).1), (nr, at(q.0, q.1).0, at(q.0, q.1).1));
        assert_eq!(b.sees(p, q, |_| open), b.sees(q, p, |_| open));
        b.sees(p, q, |_| open)
    };
    // one room, over the counter
    assert!(sees(0, (7, 3), (7, 13), false));
    // through the door while it stands open, and past the jamb never
    assert!(sees(0, (12, 7), (18, 7), true) && !sees(0, (12, 7), (18, 7), false));
    assert!(!sees(0, (12, 2), (18, 2), true) && !sees(0, (2, 13), (16, 11), true));
    // who stands in the doorway holds the leaf open
    assert!(sees(0, (14, 7), (18, 7), false) && sees(0, (12, 7), (14, 7), false));
    // an arch has no leaf
    assert!(sees(1, (12, 7), (18, 7), false));
    // nobody sees through a floor
    let (x, y) = at(5, 12);
    assert!(b.sees((0, x, y), (0, x, y), |_| false) && !b.sees((0, x, y), (-1, x, y), |_| true) && !b.sees((5, x, y), (5, x, y), |_| true));
}

#[test]
fn a_counter_is_between_who_serves_and_who_buys() {
    let b = house();
    let l = b.level(0).unwrap();
    let between = |p: (i32, i32), q: (i32, i32)| {
        let there = l.fixture_between(FixtureKind::Counter, p, q);
        assert_eq!(there, l.fixture_between(FixtureKind::Counter, q, p));
        there
    };
    assert_eq!(between(at(7, 3), at(7, 8)), Some(0));
    assert_eq!(between(at(5, 3), at(9, 8)), Some(0));
    // past its end, along its front, and slantwise by its corner
    assert_eq!((between(at(12, 3), at(12, 8)), between(at(4, 8), at(10, 8)), between(at(10, 3), at(13, 6))), (None, None, None));
    // along the very edge the line only touches it
    let edge = cell(11, 5).x * CELL;
    assert_eq!(between((edge, at(0, 3).1), (edge, at(0, 8).1)), None);
    // what lies on the counter is not beyond it, and another kind is not a counter
    assert_eq!(between(at(7, 3), at(7, 6)), None);
    assert_eq!(l.fixture_between(FixtureKind::Bench, at(7, 3), at(7, 8)), None);
}

#[test]
fn fixtures_and_stations_are_found_by_what_they_are_for() {
    let b = house();
    let l = b.level(0).unwrap();
    assert_eq!(l.fixtures_of(FixtureKind::Hearth).map(|(i, _)| i).collect::<Vec<_>>(), [4]);
    assert_eq!(l.fixtures_of(FixtureKind::Bed).count(), 0);
    assert_eq!(l.stations_of(Task::Buy).map(|(i, _)| i).collect::<Vec<_>>(), [1, 2]);
    let near = |from: (i32, i32), taken: &[usize]| l.nearest_station(Task::Buy, from, |i| taken.contains(&i)).map(|(i, _)| i);
    assert_eq!((near(at(3, 9), &[]), near(at(12, 9), &[])), (Some(1), Some(2)));
    assert_eq!((near(at(3, 9), &[1]), near(at(3, 9), &[1, 2])), (Some(2), None));
    // of two as near the first
    assert_eq!(near(at(7, 9), &[]), Some(1));
    assert!(l.nearest_station(Task::Sleep, at(3, 9), |_| false).is_none());
}

#[test]
fn a_link_leads_toward_a_level() {
    let b = house();
    assert_eq!(b.link_toward(0, 1), Some((cell(21, 11), (1, cell(21, 3)), 12)));
    assert_eq!(b.link_toward(1, 0), Some((cell(21, 3), (0, cell(21, 11)), 12)));
    // from the cellar to the storey one goes by way of the ground floor
    assert_eq!(b.link_toward(-1, 1), Some((cell(5, 12), (0, cell(5, 12)), 8)));
    assert_eq!((b.link_toward(0, 0), b.link_toward(1, 2), b.link_toward(3, 0)), (None, None, None));
}

fn hash(b: &Building) -> u64 {
    let mut h = kernel::Hash64::new();
    b.hash_into(&mut h);
    h.finish()
}

#[test]
fn every_field_of_a_building_is_in_its_hash() {
    let changes: [fn(&mut Building); 29] = [
        |b| b.place = PlaceId(2),
        |b| b.door.x += 1,
        |b| b.step.y += 1,
        |b| b.links[0].low.0 = 0,
        |b| b.links[0].low.1.x += 1,
        |b| b.links[0].high.0 = 1,
        |b| b.links[0].high.1.y += 1,
        |b| b.links[1].steps += 1,
        |b| b.links.truncate(1),
        |b| b.levels.truncate(2),
        |b| b.levels[0].nr = -2,
        |b| b.levels[0].cells.x1 += 1,
        |b| b.levels[1].rooms[0].cells.y0 += 1,
        |b| b.levels[1].rooms[0].purpose = RoomUse::Taproom,
        |b| b.levels[1].openings[1].kind = OpeningKind::Arch,
        |b| b.levels[1].openings[1].cells.y1 += 1,
        |b| b.levels[1].openings[1].out = Some(Side::North),
        |b| b.levels[1].fixtures[0].kind = FixtureKind::Table,
        |b| b.levels[1].fixtures[0].floor.x0 += 1,
        |b| b.levels[1].fixtures[0].facing = Side::North,
        |b| b.levels[1].fixtures[0].seed += 1,
        |b| b.levels[1].stations[0].fixture += 1,
        |b| b.levels[1].stations[0].task = Task::Work,
        |b| b.levels[1].stations[0].stand.x += 1,
        |b| b.levels[1].stations[0].facing = Side::West,
        |b| b.levels[1].stations[0].rest.0 += 1,
        |b| b.levels[1].stations[0].rest.1 += 1,
        |b| b.levels[1].stations.truncate(5),
        |b| b.levels.swap(0, 1),
    ];
    let mut seen = vec![hash(&house())];
    assert_eq!(seen[0], hash(&house()));
    for (i, change) in changes.iter().enumerate() {
        let mut b = house();
        change(&mut b);
        let h = hash(&b);
        assert!(!seen.contains(&h), "change {i} is not in the hash");
        seen.push(h);
    }
}

#[test]
fn the_world_holds_its_buildings_and_hashes_them() {
    let world = |built: Vec<Building>, tile_cm: u16| crate::World {
        params: crate::Params { tile_cm, ..Default::default() },
        name: "test".into(),
        map: crate::Map::new(16, crate::Tile::Grass),
        places: Vec::new(),
        people: Vec::new(),
        bios: Vec::new(),
        lair: None,
        wild: Vec::new(),
        built,
        canon: Default::default(),
    };
    let two = || vec![Building::sample(PlaceId(1), Pos::new(1, 1)), Building::sample(PlaceId(4), Pos::new(8, 1))];
    let w = world(two(), 120);
    assert_eq!(w.building(PlaceId(4)), Some(&w.built[1]));
    assert_eq!(w.building(PlaceId(1)), Some(&w.built[0]));
    assert!(w.building(PlaceId(2)).is_none());
    assert_eq!(w.hash(), world(two(), 120).hash());
    let mut other = two();
    other[1] = Building::sample(PlaceId(4), Pos::new(8, 2));
    let hashes = [w.hash(), world(other, 120).hash(), world(Vec::new(), 120).hash(), world(two(), 128).hash()];
    assert!((0..4).all(|i| (0..i).all(|j| hashes[i] != hashes[j])));
}

#[test]
fn a_position_names_the_furniture_it_is_on_and_a_rug_only_where_nothing_stands() {
    let mut l = hut();
    let at = |l: &Level, c: Cell| l.fixture_at(c.middle().0, c.middle().1);
    assert_eq!(at(&l, Cell::new(5, 5)), Some(0));
    assert_eq!(at(&l, Cell::new(10, 3)), Some(1));
    assert_eq!(at(&l, Cell::new(2, 8)), None);
    // a table put on the rug is what the position is on, though the rug comes first in the list
    l.fixtures.swap(0, 1);
    l.fixtures[1].floor = Rect::new(9, 2, 11, 4).in_units();
    assert_eq!(at(&l, Cell::new(10, 3)), Some(1));
}

#[test]
fn spare_cells_are_free_and_hold_no_station_and_no_end_of_a_link() {
    let b = Building::sample(PlaceId(0), Pos::new(0, 0));
    for level in &b.levels {
        for room in 0..level.rooms.len() {
            let spare = b.spare_cells(level.nr, room, 120);
            assert!(!spare.is_empty(), "level {} room {room}", level.nr);
            for c in spare {
                let (x, y) = c.middle();
                assert_eq!(level.room_at(x, y), Some(room));
                assert!(level.lattice(120).free(c));
                assert!(level.stations.iter().all(|s| s.stand != c));
                assert!(b.links_of(level.nr).all(|(here, _, _)| here != c));
            }
        }
    }
    assert!(b.spare_cells(9, 0, 120).is_empty() && b.spare_cells(0, 99, 120).is_empty());
}

#[test]
fn a_door_is_open_while_anybody_of_the_list_is_in_its_doorway() {
    let b = house();
    let on = |nr: i8, x: i32, y: i32| (nr, at(x, y).0, at(x, y).1);
    let (p, q) = (on(0, 12, 7), on(0, 18, 7));
    let sees = |stands: &[(i8, i32, i32)]| b.in_sight(p, q, stands.iter().copied());
    assert!(!sees(&[]) && !sees(&[p, q]));
    assert!(sees(&[p, q, on(0, 14, 7)]));
    // over the doorway is not in it
    assert!(!sees(&[on(1, 14, 7), on(0, 7, 15)]));
}

#[test]
fn the_places_of_stations_and_the_ends_of_links_are_kept() {
    let b = house();
    for level in &b.levels {
        assert!(level.stations.iter().all(|s| b.kept(level, s.stand)));
        assert!(b.links_of(level.nr).all(|(here, _, _)| b.kept(level, here)));
    }
    assert!(!b.kept(b.level(0).unwrap(), cell(0, 0)));
}

#[test]
fn the_sample_house_is_sound_for_every_width_of_a_tile() {
    let b = house();
    for tile_cm in [90, 100, 110, 120, 150, 240] {
        assert!(crate::TILE_CMS.contains(&(tile_cm as u16)));
        for level in &b.levels {
            let lattice = level.lattice(tile_cm);
            assert!(level.stations.iter().all(|s| lattice.free(s.stand)), "{tile_cm} cm, level {}", level.nr);
            assert!(b.links_of(level.nr).all(|(here, _, _)| lattice.free(here)), "{tile_cm} cm, level {}", level.nr);
        }
        assert!(b.level(0).unwrap().lattice(tile_cm).free(b.door));
    }
}

#[test]
fn the_cells_of_a_box_go_row_by_row_and_the_nearest_free_one_is_the_smaller_of_two() {
    let cells: Vec<Cell> = Rect::new(1, 2, 3, 4).cells().collect();
    assert_eq!(cells, [Cell::new(1, 2), Cell::new(2, 2), Cell::new(1, 3), Cell::new(2, 3)]);
    let b = Building::sample(PlaceId(0), Pos::new(0, 0));
    for level in &b.levels {
        let lattice = level.lattice(120);
        let free: Vec<Cell> = level.cells.cells().filter(|&c| lattice.free(c)).collect();
        for &c in &free {
            assert_eq!(lattice.nearest(c.middle(), level.cells, |_| true), Some(c));
            // without the cell itself one of its neighbours is as near as any, the smallest of them
            let (x, y) = c.middle();
            let apart = |n: Cell| Rect::new(x, y, x, y).apart2(n.middle().0, n.middle().1);
            let want = free.iter().copied().filter(|&n| n != c).min_by_key(|&n| (apart(n), n));
            assert_eq!(lattice.nearest((x, y), level.cells, |n| n != c), want);
        }
        assert_eq!(lattice.nearest((0, 0), level.cells, |_| false), None);
    }
}
