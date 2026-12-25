use super::*;
use crate::screen::Screen;
use world::built::FixtureKind;
use world::Tile;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

fn game() -> Game {
    let mut g = crate::session(&crate::parse_options(&args(&["--seed", "1"])), false);
    g.screen = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    g.sim.advance(8 * 3600);
    assert!(g.life.living().is_some(), "the living world is on by default");
    g
}

fn toast(g: &Game) -> String {
    g.toast.as_ref().map(|t| t.0.clone()).unwrap_or_default()
}

fn tile_of_kind(g: &Game, kind: Tile) -> Pos {
    let map = &g.sim.world().map;
    (0..map.size()).flat_map(|y| (0..map.size()).map(move |x| Pos::new(x, y))).find(|&p| map.get(p) == kind).expect("a tile of the kind")
}

fn held_kinds(g: &Game) -> Vec<Kind> {
    let l = g.life.living().unwrap();
    l.things.held_by(g.player).into_iter().filter_map(|id| l.things.get(id)).map(|t| t.kind).collect()
}

#[test]
fn every_listed_kind_is_an_object_the_game_can_name() {
    // The table has all thirteen; the street and the rooms are mapped to eleven of them (a bush and a
    // flower have no tile in the town yet).
    let placed = [Object::Tree, Object::Stone, Object::Door, Object::Chest, Object::Bed, Object::Chair, Object::Well, Object::Fire, Object::Table, Object::Fence, Object::Gate];
    for o in placed {
        assert!(cap::OBJECTS.contains(&o));
    }
    assert_eq!(cap::OBJECTS.len(), 13);
}

#[test]
fn felling_a_tree_needs_an_axe_and_makes_dirt_and_wood() {
    let mut g = game();
    let tree = tile_of_kind(&g, Tile::Tree);
    let goal = Goal::Thing(tree);
    assert_eq!(object_of(&g, goal), Some(Object::Tree));
    assert!(offered(&g, goal).contains(&Action::Fell));
    assert!(!perform(&mut g, goal, Action::Fell));
    assert_eq!(toast(&g), "You need an axe to fell a tree.");
    assert_eq!(g.sim.world().map.get(tree), Tile::Tree);
    grant_axe(&mut g).unwrap();
    assert!(why(&g, goal, Action::Fell).is_none());
    let before = g.sim.now();
    assert!(perform(&mut g, goal, Action::Fell), "{}", toast(&g));
    assert!(toast(&g).starts_with("You fell the tree and take 8 wood."), "{}", toast(&g));
    assert_eq!(g.sim.world().map.get(tree), Tile::Dirt, "the simulation sees the felled tree");
    assert!(held_kinds(&g).contains(&Kind::Wood));
    assert!(g.sim.now().0 >= before.0 + 20 * 60, "felling takes twenty minutes");
    assert_eq!(object_of(&g, goal), None, "a felled tree is no object");
}

#[test]
fn a_door_the_player_shut_does_not_open_to_a_push_until_opened() {
    let mut g = game();
    let place = g.sim.world().places.iter().find(|p| p.indoor && p.kind == PlaceKind::Tavern).map(|p| p.id).expect("an inn");
    g.sim.advance(2 * 3600);
    let goal = Goal::Door(place);
    assert_eq!(object_of(&g, goal), Some(Object::Door));
    assert!(g.hours_shut(place).is_none(), "the inn is open at midday");
    assert_eq!(offered(&g, goal), vec![Action::Close]);
    assert!(perform(&mut g, goal, Action::Close));
    assert_eq!(offered(&g, goal), vec![Action::Open]);
    g.enter(place);
    assert!(!g.indoors(), "a shut door is not entered");
    assert_eq!(toast(&g), "You have shut the door.");
    assert!(perform(&mut g, goal, Action::Open));
    g.enter(place);
    assert!(g.indoors());
}

/// The first room of a kind of place, entered, with the player standing beside the thing.
fn into(g: &mut Game, kind: PlaceKind) -> PlaceId {
    let place = g.sim.world().places.iter().find(|p| p.kind == kind && p.indoor).map(|p| p.id).expect("a place");
    g.enter(place);
    assert!(g.indoors(), "{}", toast(g));
    place
}

#[test]
fn a_chest_opens_and_closes_in_the_room() {
    let mut g = game();
    // A home that has a chest: the player may go in, whoever lives there.
    let homes: Vec<PlaceId> = g.sim.world().places.iter().filter(|p| p.kind == PlaceKind::Home && p.indoor).map(|p| p.id).collect();
    let at = homes.into_iter().find_map(|id| {
        g.put_in(id);
        g.fixtures_of(FixtureKind::Chest).into_iter().find(|&f| thing_of(&g, f).is_some())
    }).expect("a chest in some home");
    let goal = Goal::Fixture(at);
    assert_eq!(object_of(&g, goal), Some(Object::Chest));
    g.stand_at(at);
    let id = thing_of(&g, at).unwrap();
    let open = |g: &Game| g.life.living().unwrap().things.get(id).unwrap().open;
    // The chest offers what its state allows: a lid that is up is shut, one that is down is lifted.
    let first = if open(&g) { Action::Close } else { Action::Open };
    assert_eq!(offered(&g, goal), vec![Action::Look, first]);
    assert!(perform(&mut g, goal, first), "{}", toast(&g));
    let was = open(&g);
    let second = if was { Action::Close } else { Action::Open };
    assert_eq!(offered(&g, goal), vec![Action::Look, second]);
    assert!(perform(&mut g, goal, second), "{}", toast(&g));
    assert_ne!(open(&g), was);
}

#[test]
fn sleep_in_a_bed_passes_the_night() {
    let mut g = game();
    // At twenty past eight in the evening some home stands empty of people.
    let day = g.sim.now().0 % kernel::GameTime::DAY;
    g.sim.advance((20u64 * 3600 + 20 * 60).saturating_sub(day) as u32);
    let empty = g.sim.world().places.iter().find(|p| p.kind == PlaceKind::Home && g.inside(p.id).is_empty()).map(|p| p.id).expect("an empty home");
    g.enter(empty);
    assert!(g.indoors(), "{}", toast(&g));
    let bed = g.fixtures_of(FixtureKind::Bed)[0];
    let goal = Goal::Fixture(bed);
    g.stand_at(bed);
    assert_eq!(object_of(&g, goal), Some(Object::Bed));
    // It is night: the night passes and the clock stands at six.
    assert!(g.sim.now().hour() >= 20, "{}", g.sim.now().hour());
    assert!(perform(&mut g, goal, Action::Sleep), "{}", toast(&g));
    assert_eq!(g.sim.now().hour(), 6, "{}", toast(&g));
    assert!(toast(&g).starts_with("You sleep until morning."), "{}", toast(&g));
}

#[test]
fn drink_at_the_well_and_sit_and_warm() {
    let mut g = game();
    let well = tile_of_kind(&g, Tile::Well);
    let before = g.sim.now().0;
    assert!(perform(&mut g, Goal::Thing(well), Action::Drink));
    assert!(toast(&g).starts_with("You drink the cold water."), "{}", toast(&g));
    assert!(g.sim.now().0 >= before + 60);
    let mut g = game();
    into(&mut g, PlaceKind::Shrine);
    let bench = g.fixtures_of(FixtureKind::Bench)[0];
    g.stand_at(bench);
    assert_eq!(object_of(&g, Goal::Fixture(bench)), Some(Object::Chair));
    assert!(perform(&mut g, Goal::Fixture(bench), Action::Sit));
    let mut g = game();
    into(&mut g, PlaceKind::Tavern);
    let hearth = g.fixtures_of(FixtureKind::Hearth)[0];
    g.stand_at(hearth);
    assert_eq!(object_of(&g, Goal::Fixture(hearth)), Some(Object::Fire));
    assert!(perform(&mut g, Goal::Fixture(hearth), Action::Warm));
}

#[test]
fn a_table_takes_what_is_held_and_gives_it_back() {
    let mut g = game();
    into(&mut g, PlaceKind::Tavern);
    let at = g.fixtures_of(FixtureKind::Table)[0];
    let goal = Goal::Fixture(at);
    g.stand_at(at);
    assert!(!perform(&mut g, goal, Action::Put), "nothing is held");
    assert_eq!(toast(&g), "You hold nothing to put down.");
    grant_axe(&mut g).unwrap();
    assert!(perform(&mut g, goal, Action::Put), "{}", toast(&g));
    assert!(!held_kinds(&g).contains(&Kind::Axe));
    assert_eq!(toast(&g), "You put the axe on the table.");
    assert!(perform(&mut g, goal, Action::Take) || toast(&g).contains("not yours"), "{}", toast(&g));
}

#[test]
fn a_gate_swings_in_the_game_and_the_tile_lets_through() {
    let mut g = game();
    let free = tile_of_kind(&g, Tile::Grass);
    {
        let l = g.life.living_mut().unwrap();
        // A gate is laid where the generator laid none: through the terrain's own door.
        let mut t = l.terrain.clone();
        let _ = &mut t;
    }
    // The generator lays no gate, so one is set in the simulation's map by a terrain built for the test.
    let mut terrain = g.life.living().unwrap().terrain.clone();
    let mut map = terrain.map().clone();
    map.set(free, Tile::Gate);
    terrain = world::terrain::Terrain::new(map);
    g.life.living_mut().unwrap().terrain = terrain.clone();
    g.sim.set_terrain(&terrain);
    let goal = Goal::Thing(free);
    assert_eq!(object_of(&g, goal), Some(Object::Gate));
    assert!(!g.sim.world().map.walkable(free));
    assert_eq!(offered(&g, goal), vec![Action::Look, Action::Open]);
    assert!(perform(&mut g, goal, Action::Open), "{}", toast(&g));
    assert!(g.sim.world().map.walkable(free), "an open gate is walked through");
    assert_eq!(offered(&g, goal), vec![Action::Look, Action::Close]);
    assert!(perform(&mut g, goal, Action::Close));
    assert!(!g.sim.world().map.walkable(free));
}

#[test]
fn what_the_player_did_to_nothing_leaves_the_hash_as_it_was() {
    let a = game();
    let b = game();
    assert_eq!(a.sim.doors, sim::doors::Doors::default());
    assert_eq!(a.hash(), b.hash());
}
