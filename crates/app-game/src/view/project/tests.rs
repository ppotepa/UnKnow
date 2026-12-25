//! What lies over the world stands where the picture shows its subject, and the pointer picks what the eye sees: in the
//! streets and in the rooms of a generated town, through every camera of a room and across the cuts between them.

use super::*;
use crate::pointer::Word;
use crate::screen::Screen;
use kernel::PlaceId;
use world::built::{RoomUse, Side};
use world::{PlaceKind, Tile};

/// A town of a seed at a number of hours after its start, on a screen of 960 by 540.
fn town(seed: u64, hours: u32) -> Game {
    let args = ["--seed".to_string(), seed.to_string()];
    let mut g = crate::session(&crate::parse_options(&args), false);
    g.screen = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    g.sim.advance(hours * 3600);
    g
}

fn place_of(g: &Game, kind: PlaceKind) -> PlaceId {
    g.sim.world().places.iter().find(|p| p.kind == kind && g.sim.world().building(p.id).is_some()).expect("a place of the kind").id
}

/// Three places of the street: before the tavern, by the well and by a stall.
fn streets(g: &Game) -> Vec<Pos> {
    let map = &g.sim.world().map;
    let near = |kind: Tile| {
        let all = (0..map.size()).flat_map(|y| (0..map.size()).map(move |x| Pos::new(x, y)));
        let around = |p: Pos| (-2..=2).flat_map(move |dy| (-2..=2).map(move |dx| Pos::new(p.x + dx, p.y + dy)));
        all.filter(|&p| map.get(p) == kind).flat_map(around).find(|&p| g.standable(p)).expect("a place by it")
    };
    let tavern = place_of(g, PlaceKind::Tavern);
    vec![g.sim.world().building(tavern).unwrap().step, near(Tile::Well), near(Tile::Stall)]
}

/// Three rooms: a taproom, a shop and a room people live or sleep in; for each a free place in the middle of it.
fn rooms(g: &mut Game) -> Vec<(sim::Floor, (i32, i32))> {
    let mut out = Vec::new();
    for uses in [&[RoomUse::Taproom][..], &[RoomUse::Shop], &[RoomUse::Living, RoomUse::Bedroom]] {
        let mut found = None;
        for b in &g.sim.world().built {
            for l in &b.levels {
                if let Some(r) = l.rooms.iter().find(|r| uses.contains(&r.purpose)) {
                    found = found.or(Some((sim::Floor::In { place: b.place, level: l.nr }, Cell::new((r.cells.x0 + r.cells.x1) / 2, (r.cells.y0 + r.cells.y1) / 2).middle())));
                }
            }
        }
        let (floor, at) = found.expect("a room of the use");
        g.teleport(floor, at.0, at.1);
        let c = g.cell_near(floor.level(), at, 8 * i64::from(UNIT)).expect("a free cell of the room");
        out.push((floor, c.middle()));
    }
    out
}

/// Everything that may be in the picture: people, doors, things of the tiles near the player, furniture.
fn goals(g: &Game) -> Vec<Goal> {
    let mut out: Vec<Goal> = (0..g.player.0).map(PersonId).filter(|&p| g.spot_of(p).floor == g.spot().floor).map(Goal::Person).collect();
    let Some(level) = g.building().and_then(|b| b.level(g.floor.level())) else {
        let here = g.player_tile();
        out.extend(g.sim.world().built.iter().map(|b| Goal::Door(b.place)));
        out.push(Goal::Board);
        let near = (-14..=14).flat_map(|dy| (-14..=14).map(move |dx| Pos::new(here.x + dx, here.y + dy)));
        out.extend(near.filter(|&p| crate::hover::piece(g, p).is_some()).map(Goal::Thing));
        return out;
    };
    let place = g.room_place().unwrap();
    out.push(Goal::Exit);
    out.extend(level.openings.iter().enumerate().filter(|(_, o)| o.out.is_none()).map(|(nr, _)| Goal::Way(level.nr, nr)));
    out.extend(level.fixtures.iter().enumerate().filter(|(_, f)| f.kind != FixtureKind::Rug).map(|(nr, _)| Goal::Fixture(Fix { place, level: level.nr, nr })));
    out
}

/// The middle of what is seen of a goal: of its points the one nearest to their mean, and how many there are.
fn middle(g: &Game, goal: Goal) -> Option<((i32, i32), i64)> {
    let runs = runs(g, goal);
    let n: i64 = runs.iter().map(|r| i64::from(r.2 - r.1 + 1)).sum();
    let mx = runs.iter().map(|r| i64::from(r.2 - r.1 + 1) * i64::from(r.1 + r.2)).sum::<i64>() / (2 * n).max(1);
    let my = runs.iter().map(|r| i64::from(r.2 - r.1 + 1) * i64::from(r.0)).sum::<i64>() / n.max(1);
    let near = |r: &(i32, i32, i32)| (i64::from(mx as i32).clamp(r.1.into(), r.2.into()) as i32, r.0);
    let far = |(x, y): (i32, i32)| (i64::from(x) - mx).pow(2) + (i64::from(y) - my).pow(2);
    runs.iter().map(near).min_by_key(|&p| far(p)).map(|p| (p, n))
}

/// Checks one picture: every goal in it picks itself, the floor a place to walk to or nothing, what stands up and is
/// nothing to act on, nothing. How many goals and how many points of walls were seen.
fn check(g: &Game, what: &str) -> (usize, usize) {
    let v = g.screen.world;
    let mut seen = 0;
    for goal in goals(g) {
        let Some((at, n)) = middle(g, goal) else { continue };
        let got = pick(g, at.0, at.1);
        // the beasts are flat pictures over the solids
        assert!(got == Some(goal) || matches!(got, Some(Goal::Beast(_))), "{what}: {goal:?}, {n} points round {at:?}, picks {got:?}");
        let (x, y, w, h) = box_of(g, goal).unwrap_or_else(|| panic!("{what}: {goal:?} is seen and has no box"));
        assert!((x - 1..=x + w).contains(&at.0) && (y - 1..=y + h).contains(&at.1), "{what}: {goal:?} at {at:?} is out of its box {:?}", (x, y, w, h));
        seen += 1;
    }
    let mut walls = 0;
    for y in (v.y..v.y + v.h).step_by(7) {
        for x in (v.x..v.x + v.w).step_by(7) {
            let got = pick(g, x, y);
            match got {
                Some(Goal::Tile(p)) => assert!(g.standable(p), "{what}: {p:?} at {x},{y} is no place to stand"),
                Some(Goal::Cell(level, c)) => assert!(g.free_cell(level, c), "{what}: {c:?} at {x},{y} is no place to stand"),
                _ => {}
            }
            // what is seen here a metre and more over the floor, and is not somebody; a tall loose thing is for the
            // ground it stands on
            let (px, py) = in_picture(g, x, y);
            if !matches!(picked(g, x, y), Some(Pick::Thing(_))) && shown(g).unwrap().setting.floor_at(px, py).is_some_and(|(_, over)| over > 1.0 && over.is_finite()) {
                assert!(!matches!(got, Some(Goal::Tile(_) | Goal::Cell(..))), "{what}: a wall at {x},{y} picks {got:?}");
                walls += usize::from(got.is_none());
            }
        }
    }
    (seen, walls)
}

#[test]
fn in_three_places_of_the_street_everything_seen_picks_itself() {
    let mut g = town(1, 6);
    let mut all = 0;
    for at in streets(&g) {
        g.stand_on(at);
        crate::view::settle(&mut g);
        let (seen, walls) = check(&g, &format!("the street at {at:?}"));
        assert!(seen >= 2, "{seen} things seen at {at:?}");
        assert!(walls >= 20, "{walls} points of walls and roofs at {at:?}");
        all += seen;
    }
    assert!(all >= 12, "{all} things seen in all");
}

#[test]
fn in_three_rooms_everything_seen_picks_itself() {
    let mut g = town(1, 6);
    for (floor, (x, y)) in rooms(&mut g) {
        g.teleport(floor, x, y);
        crate::view::settle(&mut g);
        let (seen, walls) = check(&g, &format!("the room at {floor:?}"));
        assert!(seen >= 3, "{seen} things seen in {floor:?}");
        assert!(walls >= 20, "{walls} points of walls in {floor:?}");
    }
}

#[test]
fn the_board_is_a_solid_that_picks_itself_and_a_house_before_it_hides_it() {
    let mut g = town(1, 6);
    let at = g.board.at;
    g.stand_on(Pos::new(at.x, at.y + 2));
    crate::view::settle(&mut g);
    let (x, y) = pixel_of(&g, Goal::Board).expect("the board is seen from before it");
    assert_eq!(picked(&g, x, y), Some(Pick::Tile(at)));
    let (_, top, _, h) = box_of(&g, Goal::Board).expect("a box");
    assert!(h > tile_px(&g) / 2, "the board stands up: {h}");
    assert!(runs(&g, Goal::Board).iter().any(|r| r.0 <= top + h / 2 && pick(&g, (r.1 + r.2) / 2, r.0) == Some(Goal::Board)), "its upper half is seen");
    // The same board on the tile north of a house.
    let mut g = town(1, 6);
    let world = g.sim.world();
    let behind = world.built.iter().map(|b| world.place(b.place)).map(|p| Pos::new(p.corner.x + p.width / 2, p.corner.y - 1)).find(|&p| g.standable(p)).expect("a way behind a house");
    g.board.at = behind;
    g.stand_on(Pos::new(behind.x - 1, behind.y));
    crate::view::settle(&mut g);
    let [lo, hi] = shown(&g).unwrap().setting.extent(&Pick::Tile(behind)).expect("the board stands there");
    let (x, y) = place_px(&g, [0, 1, 2].map(|n| (lo[n] + hi[n]) / 2.0)).unwrap();
    assert!(g.screen.world.contains(x, y));
    assert_ne!(picked(&g, x, y), Some(Pick::Tile(behind)), "the house hides the middle of the board");
    assert_ne!(pick(&g, x, y), Some(Goal::Board));
}

/// Steps the game to the end of a walk.
fn walk(g: &mut Game) {
    for _ in 0..900 {
        g.step();
        if g.pointer.route.is_none() {
            return;
        }
    }
    panic!("the walk never ends: {:?}", g.pointer.walking_to());
}

fn click(g: &mut Game, goal: Goal) {
    crate::view::settle(g);
    let (x, y) = pixel_of(g, goal).unwrap_or_else(|| panic!("{goal:?} is not in the picture"));
    g.word(Word::Click(x, y));
}

#[test]
fn a_click_on_a_door_goes_through_it_in_out_and_between_two_rooms() {
    let mut g = town(1, 6);
    let tavern = place_of(&g, PlaceKind::Tavern);
    assert!(g.public_open(tavern), "the tavern is open at noon");
    let step = g.sim.world().building(tavern).unwrap().step;
    g.stand_on(Pos::new(step.x, step.y + 1));
    click(&mut g, Goal::Door(tavern));
    walk(&mut g);
    assert_eq!(g.room_place(), Some(tavern));
    click(&mut g, Goal::Exit);
    if g.pointer.route.is_some() {
        walk(&mut g);
    }
    assert!(!g.indoors(), "a click on the way out leads out");
    // A door between two rooms with free floor on both its sides.
    let inner: Vec<(PlaceId, i8, usize)> = g.sim.world().built.iter().flat_map(|b| b.levels.iter().flat_map(move |l| l.openings.iter().enumerate().filter(|(_, o)| o.kind == world::built::OpeningKind::Door && o.out.is_none()).map(move |(nr, _)| (b.place, l.nr, nr)))).collect();
    let mut passed = 0;
    for (place, level, nr) in inner.into_iter().take(12) {
        let r = g.sim.world().building(place).unwrap().level(level).unwrap().openings[nr].cells.in_units();
        g.teleport(sim::Floor::In { place, level }, (r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2);
        let Some(c) = g.beyond(level, nr) else { continue };
        let (x, y) = c.middle();
        g.teleport(sim::Floor::In { place, level }, x, y);
        crate::view::settle(&mut g);
        let Some((x, y)) = pixel_of(&g, Goal::Way(level, nr)) else { continue };
        let from = g.building().unwrap().level(level).unwrap().room_at(g.x, g.y);
        // the leaf swings away as time goes on, so the click is made in this very picture
        g.word(Word::Click(x, y));
        walk(&mut g);
        let to = g.building().unwrap().level(level).unwrap().room_at(g.x, g.y);
        assert_ne!(from, to, "the player is on the other side of door {nr} of {place:?}");
        passed += 1;
    }
    assert!(passed >= 1, "no door between two rooms was ever seen");
}

#[test]
fn a_click_on_stairs_climbs_them() {
    let mut g = town(1, 6);
    let mut climbed = 0;
    let all: Vec<_> = g.sim.world().built.iter().map(|b| (b.place, b.links.clone())).collect();
    for (place, links) in all {
        for l in links {
            let (level, c) = l.low;
            g.teleport(sim::Floor::In { place, level }, c.middle().0, c.middle().1);
            let Some(stairs) = g.fixtures_of(FixtureKind::Stairs).into_iter().find(|f| f.level == level) else { continue };
            // a few steps away from the foot of the stairs
            let (mx, my) = c.middle();
            let free = (0..8).flat_map(|k| Side::ALL.map(|s| (mx + s.step().0 * k * 64, my + s.step().1 * k * 64))).filter_map(|p| g.cell_near(level, p, 40)).last().unwrap();
            g.teleport(sim::Floor::In { place, level }, free.middle().0, free.middle().1);
            crate::view::settle(&mut g);
            if pixel_of(&g, Goal::Fixture(stairs)).is_none() {
                continue;
            }
            click(&mut g, Goal::Fixture(stairs));
            if g.pointer.route.is_some() {
                walk(&mut g);
            }
            assert_eq!(g.floor.level(), l.high.0, "a click on the stairs of {place:?} leads up");
            climbed += 1;
        }
        if climbed >= 2 {
            return;
        }
    }
    assert!(climbed >= 1, "no stairs were ever seen");
}

#[test]
fn what_cannot_be_reached_says_so() {
    let mut g = town(1, 6);
    let tavern = place_of(&g, PlaceKind::Tavern);
    g.put_in(tavern);
    // a goal with no way to it: a door of another level's plan
    g.go_then(Goal::Way(0, 999), None);
    assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("There is no way there."));
}

/// The player walks through the tavern from door to counter to stairs; in every frame the words over the head, the box
/// and the ring are where that very frame shows the player, whichever camera it is drawn through.
#[test]
fn across_a_cut_what_hangs_over_somebody_goes_with_the_picture_in_the_same_frame() {
    let mut g = town(1, 6);
    let tavern = place_of(&g, PlaceKind::Tavern);
    g.put_in(tavern);
    crate::view::settle(&mut g);
    let mut frame = platform::Frame::new(960, 540);
    let mut cameras = Vec::new();
    let level = g.building().unwrap().level(0).unwrap().clone();
    let corners: Vec<Cell> = level.rooms.iter().flat_map(|r| [(r.cells.x0, r.cells.y0), (r.cells.x1, r.cells.y1), (r.cells.x1, r.cells.y0), (r.cells.x0, r.cells.y1)]).filter_map(|(x, y)| g.cell_near(0, Cell::new(x, y).middle(), 2 * i64::from(UNIT))).collect();
    let mut checked = 0;
    for c in corners {
        g.go_then(Goal::Cell(0, c), None);
        for n in 0..600 {
            if g.pointer.route.is_none() {
                break;
            }
            g.step();
            if n % 6 != 0 {
                continue;
            }
            crate::view::still(&mut frame, &mut g);
            let camera = crate::view::camera(&g).expect("a room has its camera").nr;
            if cameras.last() != Some(&camera) {
                cameras.push(camera);
            }
            let runs = runs(&g, Goal::Person(g.player));
            let (Some(top), Some((hx, hy))) = (runs.iter().map(|r| r.0).min(), head(&g, g.player)) else { continue };
            let (x0, x1) = (runs.iter().map(|r| r.1).min().unwrap(), runs.iter().map(|r| r.2).max().unwrap());
            // close to the camera a figure bends further out of the box round it
            let (b, m) = (person_box(&g, g.player).expect("a box"), 6.max((x1 - x0) / 5));
            assert!((x0 - m..=x1 + m).contains(&hx) || hidden(&g, g.player), "camera {camera}: the head at {hx} is not over {x0}..{x1}");
            assert!(hy <= top + m, "camera {camera}: words at {hy} hang below the top of the head at {top}");
            assert!(b.0 - m <= x0 && x1 <= b.0 + b.2 + m, "camera {camera}: {b:?} is not round {x0}..{x1}");
            checked += 1;
        }
    }
    assert!(cameras.len() >= 2, "no cut was ever made: {cameras:?}");
    assert!(checked >= 10, "{checked} frames checked");
}

#[test]
fn in_a_passage_nothing_has_a_place_and_the_game_waits() {
    let mut g = town(1, 6);
    crate::view::settle(&mut g);
    let mut frame = platform::Frame::new(960, 540);
    let tavern = place_of(&g, PlaceKind::Tavern);
    let mut at = |g: &mut Game, ms| {
        crate::view::hand_time(g, std::time::Duration::from_millis(ms));
        crate::view::frame(&mut frame, g);
    };
    at(&mut g, 1000);
    g.enter(tavern);
    at(&mut g, 1000);
    assert!(crate::view::waiting(&g), "the door is passed in the dark");
    assert!(head(&g, g.player).is_none() && pick(&g, 200, 200).is_none());
    // the dark goes by the time handed in alone, however long the frames take
    std::thread::sleep(std::time::Duration::from_millis(300));
    at(&mut g, 1249);
    assert!(crate::view::waiting(&g), "the door is seen to open");
    at(&mut g, 1250);
    assert!(!crate::view::waiting(&g), "the picture was drawn to its end while the dark lasted");
    assert!(head(&g, g.player).is_some(), "the first picture of the room has the player in it");
}

/// A picture of a room without anybody in it, drawn by a `Setting` of its own that was told nothing but the hour: the
/// fires burn, the doors are shut. Its light is the measure of the game's.
#[test]
fn a_room_is_as_light_as_the_workshop_of_the_pictures_draws_it() {
    let mut g = town(1, 8);
    let mut own = setting::Setting::new(g.sim.world(), solid::looks::start());
    let v = g.view();
    own.size(v.w as usize, v.h as usize, 1);
    let light = |sum: u64, n: usize| sum as f64 / n as f64;
    for (floor, (x, y)) in rooms(&mut g) {
        g.teleport(floor, x, y);
        crate::view::settle(&mut g);
        let picture = &g.stage.as_ref().unwrap().picture().rgb;
        let mine = light(picture.iter().map(|p| u64::from(p >> 16 & 255) + u64::from(p >> 8 & 255) + u64::from(p & 255)).sum(), picture.len());
        own.watch(g.spot(), &super::super::stage::moment(&g));
        while own.work(1000.0) < 1.0 {}
        let picture = own.draw(None, 0.0);
        let theirs = light(picture.as_chunks::<4>().0.iter().map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2])).sum(), picture.len() / 4);
        assert!((0.85..1.15).contains(&(mine / theirs)), "{floor:?}: {mine:.0} in the game, {theirs:.0} in the workshop");
    }
}
