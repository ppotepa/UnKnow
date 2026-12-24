//! What walls, floors and doors do to a theft, to a circle and to who is near: people are put on spots of the buildings.

use kernel::{PersonId, PlaceId, Unit};
use overmind::{Persona, Society};
use sim::{Floor, ShockKind, Sim};
use world::built::{Cell, OpeningKind};
use world::things::{At, Kind, Owner, Stand, ThingId};
use world::{Activity, Params, PlaceKind, Sheet, Skill, Temperament, World};

use crate::report::{Cause, What};
use crate::{Board, Ctx, Life};

struct Town {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
}

impl Town {
    fn cx(&mut self) -> (&mut Life, Ctx<'_>) {
        (&mut self.life, Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board })
    }
}

/// The small town with its goods, at the first time when `n` people are awake in a tavern that has a door between two rooms;
/// when `strangers`, only those count who neither live nor work there.
fn guests(n: usize, strangers: bool) -> (Town, PlaceId, Vec<PersonId>) {
    for seed in 1..=12 {
        let mut sim = Sim::new(genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() }));
        let inn = sim.world().places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("a tavern").id;
        if by_a_door(sim.world(), inn).is_none() {
            continue;
        }
        for _ in 0..24 * 6 {
            sim.advance(600);
            let guest = |p: &PersonId| {
                let (body, who) = (sim.bodies()[p.index()], sim.world().person(*p));
                body.inside() == Some(inn) && body.activity != Activity::Sleep && !(strangers && (who.home == inn || who.work == inn))
            };
            let in_it: Vec<PersonId> = (0..16).map(PersonId).filter(guest).collect();
            if in_it.len() >= n {
                let h = Unit::HALF;
                let temperament = Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h };
                let mut soc = Society::from_world(sim.world(), Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament }, sim.now());
                let board = Board::on_square(sim.world());
                let mut life = Life::new(&sim, &mut soc);
                life.set_living(&sim);
                return (Town { sim, soc, board, life }, inn, in_it);
            }
        }
    }
    panic!("no {n} guests in twelve towns");
}

/// Two spots of the ground floor of a building that see each other through a doorway with a leaf, and the spot in the
/// doorway between them.
fn by_a_door(world: &World, place: PlaceId) -> Option<[(i8, i32, i32); 3]> {
    let l = world.building(place)?.level(0)?;
    let lattice = l.lattice(i32::from(world.params.tile_cm));
    let room = |c: Cell| l.room_at(c.middle().0, c.middle().1);
    l.openings.iter().filter(|o| o.kind == OpeningKind::Door && o.out.is_none()).find_map(|o| {
        let mid = Cell::new((o.cells.x0 + o.cells.x1 - 1) / 2, (o.cells.y0 + o.cells.y1 - 1) / 2);
        let (dx, dy) = if o.cells.width() > o.cells.height() { (0, 2) } else { (2, 0) };
        let (p, q) = (Cell::new(mid.x - dx, mid.y - dy), Cell::new(mid.x + dx, mid.y + dy));
        let good = [p, mid, q].into_iter().all(|c| lattice.free(c)) && room(p).is_some() && room(q).is_some();
        good.then(|| [p, mid, q].map(|c| (0, c.middle().0, c.middle().1)))
    })
}

fn on(who: PersonId, place: PlaceId, (level, x, y): (i8, i32, i32)) -> Stand {
    Stand::inside(who, place, level, x, y)
}

/// A free spot of a level of a building, the `n`th.
fn spot(sim: &Sim, place: PlaceId, level: i8, n: usize) -> (i8, i32, i32) {
    let l = sim.world().building(place).and_then(|b| b.level(level)).expect("a level");
    let lattice = l.lattice(i32::from(sim.world().params.tile_cm));
    let cells = (l.cells.y0..l.cells.y1).flat_map(|y| (l.cells.x0..l.cells.x1).map(move |x| Cell::new(x, y)));
    let c = cells.filter(|&c| lattice.free(c) && l.room_at(c.middle().0, c.middle().1) == Some(0)).nth(n).expect("a free cell");
    (level, c.middle().0, c.middle().1)
}

/// Leaves one loaf in a building that is not the thief's own, on the floor at `at`.
fn one_loaf(t: &mut Town, place: PlaceId, thief: PersonId, (level, x, y): (i8, i32, i32)) -> ThingId {
    let world = t.sim.world().clone();
    let things = &mut t.life.living.as_mut().expect("goods").things;
    for id in things.ids() {
        if crate::handle::lies_at(&world, things, id) == Some(place) {
            things.set_owner(id, Owner::Person(thief)).expect("another owner");
        }
    }
    things.spawn(Kind::Loaf, At::Floor { place, level, x, y }, 1, Owner::Place(place)).expect("a loaf")
}

/// Gives `thief` a grudge against everybody of a place, so that they take what they can there.
fn grudge(t: &mut Town, thief: PersonId, place: PlaceId) {
    for i in 0..16 {
        let person = t.sim.world().person(PersonId(i));
        if person.work == place || person.home == place {
            t.soc.minds.adjust(thief, PersonId(i), 0, -100, 0);
        }
    }
}

fn steals(t: &mut Town, place: PlaceId) {
    let at = t.sim.world().place(place).entry;
    let (life, mut cx) = t.cx();
    life.befall(ShockKind::Theft, at, None, &mut cx);
}

fn lies(t: &Town, id: ThingId) -> Option<At> {
    t.life.living.as_ref().expect("goods").things.get(id).map(|t| t.at)
}

#[test]
fn a_thief_takes_what_they_see_and_nothing_from_the_cellar() {
    let (mut t, inn, who) = guests(1, true);
    let thief = who[0];
    grudge(&mut t, thief, inn);
    let below = spot(&t.sim, inn, -1, 0);
    let loaf = one_loaf(&mut t, inn, thief, below);
    let down = lies(&t, loaf);
    let above = spot(&t.sim, inn, 0, 0);
    t.life.place_residents(who.iter().map(|&p| on(p, inn, above)).collect());
    steals(&mut t, inn);
    assert_eq!(lies(&t, loaf), down, "a loaf in the cellar is safe from the tap room");
    let floor = At::Floor { place: inn, level: 0, x: above.1, y: above.2 };
    t.life.living.as_mut().unwrap().things.move_to(loaf, floor).unwrap();
    steals(&mut t, inn);
    assert_ne!(lies(&t, loaf), Some(floor), "a loaf before the thief goes");
}

#[test]
fn who_sees_the_goods_go_is_an_onlooker_though_the_thief_is_behind_a_door() {
    let (mut t, inn, who) = guests(2, true);
    let (thief, watcher) = (who[0], who[1]);
    grudge(&mut t, thief, inn);
    let [near, door, far] = by_a_door(t.sim.world(), inn).unwrap();
    let loaf = one_loaf(&mut t, inn, thief, door);
    // everybody else out of the way, on the storey
    let away = spot(&t.sim, inn, 1, 0);
    let mut stands: Vec<Stand> = (0..16).map(PersonId).map(|p| on(p, inn, away)).collect();
    stands[thief.index()] = on(thief, inn, near);
    stands[watcher.index()] = on(watcher, inn, far);
    t.life.place_residents(stands);
    {
        let (life, cx) = t.cx();
        assert!(!life.hears(&cx, thief, watcher), "the door between them is shut");
    }
    steals(&mut t, inn);
    assert_eq!(lies(&t, loaf), Some(At::Held(thief)));
    assert!(t.soc.minds.held_of(watcher).iter().any(|h| h.claim.gist().verb == "Steal"));
}

#[test]
fn a_door_the_player_or_a_visitor_holds_is_open_for_the_town() {
    let (mut t, inn, who) = guests(2, false);
    let [near, door, far] = by_a_door(t.sim.world(), inn).unwrap();
    let away = spot(&t.sim, inn, 1, 0);
    let mut stands: Vec<Stand> = (0..16).map(PersonId).map(|p| on(p, inn, away)).collect();
    stands[who[0].index()] = on(who[0], inn, near);
    stands[who[1].index()] = on(who[1], inn, far);
    t.life.place_residents(stands);
    let hears = |t: &mut Town| {
        let (life, cx) = t.cx();
        life.hears(&cx, who[0], who[1])
    };
    assert!(!hears(&mut t));
    t.sim.set_player(door.1, door.2, Floor::In { place: inn, level: door.0 });
    assert!(hears(&mut t), "the player stands in the doorway");
    t.sim.clear_player();
    assert!(!hears(&mut t));
    t.life.set_visitors(vec![on(PersonId(16), inn, door)], 0);
    assert!(hears(&mut t), "a visitor does");
}

#[test]
fn a_circle_lets_go_who_goes_upstairs_and_ends_when_one_is_left() {
    let (mut t, inn, who) = guests(3, false);
    let (up, down) = (spot(&t.sim, inn, 1, 0), spot(&t.sim, inn, 0, 0));
    t.life.enable_group_conversations();
    t.life.place_residents((0..3).map(|i| on(who[i], inn, down)).collect());
    let (life, cx) = t.cx();
    let id = life.start_group(inn, true, who[0], who[1], Cause::Snap, &cx).expect("a circle");
    assert!(life.join_group(id, who[2], Cause::None));
    life.place_residents(vec![on(who[0], inn, down), on(who[1], inn, down), on(who[2], inn, up)]);
    life.let_go(id, &cx);
    let mut left = vec![who[0], who[1]];
    left.sort_unstable();
    assert_eq!(life.group_at(inn, true).map(|(_, members)| members.to_vec()), Some(left));
    life.place_residents(vec![on(who[0], inn, down), on(who[1], inn, up), on(who[2], inn, up)]);
    life.let_go(id, &cx);
    assert_eq!(life.group_at(inn, true), None);
    assert!(life.take().iter().any(|r| matches!(r.what, What::Group(_))));
}

#[test]
fn two_rooms_of_one_house_may_each_have_a_circle() {
    let (mut t, inn, who) = guests(4, false);
    let (up, down) = (spot(&t.sim, inn, 1, 0), spot(&t.sim, inn, 0, 0));
    t.life.enable_group_conversations();
    t.life.place_residents((0..4).map(|i| on(who[i], inn, if i < 2 { down } else { up })).collect());
    let (life, cx) = t.cx();
    let first = life.start_group(inn, true, who[0], who[1], Cause::Snap, &cx).expect("a circle below");
    let second = life.start_group(inn, true, who[2], who[3], Cause::Snap, &cx).expect("a circle above");
    assert_ne!(first, second);
    assert_eq!(life.group_with(inn, true, |p| p == who[3]).map(|g| g.0), Some(second));
    // and none more where one is heard
    life.place_residents((0..4).map(|i| on(who[i], inn, down)).collect());
    assert!(life.start_group(inn, true, who[1], who[2], Cause::Snap, &cx).is_none());
}
