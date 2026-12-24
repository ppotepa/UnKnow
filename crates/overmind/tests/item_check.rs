//! Agreement of the one place for item operations, `world::things::check`, with
//! overmind's `apply` on pinned scenarios (docs/gameplay.md section 9, step 3G2 C).
//!
//! `check` is Ok exactly when `apply` gives `Done`. Pinned here: Give, Store, Use and
//! Take. Pay has no counterpart in `world::things::Operation` (its lots are things and
//! item counts, not coins), so it cannot be compared yet.
//!
//! A case where the two disagree is not in the agreement test. It sits in its own test
//! marked `#[ignore]`, with a note of what `check` says and what `apply` does; run them
//! with `--ignored` to see each one fail.

use kernel::{GameTime, PersonId, PlaceId, Unit};
use overmind::{Moment, Note, Op, Persona, Society};
use world::built::{Building, Cell, FINE};
use world::items::Item;
use world::things::{check, Lot, Operation, Reason, Stand, Stock, Things};
use world::{Map, Params, Place, PlaceKind, Pos, Sheet, Skill, Temperament, Tension, Tile, World};

const YOU: PersonId = PersonId(0);
const EDDA: PersonId = PersonId(1);
const STORE: PlaceId = PlaceId(0);
const INN: PlaceId = PlaceId(1);
/// The north-west tiles of the two, each the sample house of six tiles by four.
const STORE_AT: Pos = Pos::new(4, 4);
const INN_AT: Pos = Pos::new(10, 4);
const NOW: GameTime = GameTime(12 * GameTime::HOUR);

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona {
        sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
        temperament: Temperament { openness: Unit::from_percent(50), discipline: h, sociability: h, warmth: Unit::from_percent(50), neuroticism: h },
    }
}

/// Two people, `YOU` (0) and `EDDA` (1), with nothing held.
fn society() -> Society {
    let mut soc = Society::new(vec![persona(), persona()]);
    soc.stores = vec![STORE];
    soc}

/// A town with a store (place 0, the tile before its door (5, 8)) and an inn (place 1, (11, 8)).
fn town() -> World {
    let place = |id: u32, kind: PlaceKind, corner: Pos, entry: Pos| Place {
        id: PlaceId(id),
        kind,
        name: format!("place {id}"),
        corner,
        width: 6,
        height: 4,
        entry,
        indoor: true,
    };
    World {
        params: Params::default(),
        name: "test".to_string(),
        map: Map::new(16, Tile::Grass),
        places: vec![place(0, PlaceKind::Store, STORE_AT, Pos::new(5, 8)), place(1, PlaceKind::Tavern, INN_AT, Pos::new(11, 8))],
        people: Vec::new(),
        bios: Vec::new(),
        lair: None,
        wild: Vec::new(),
        built: vec![Building::sample(STORE, STORE_AT), Building::sample(INN, INN_AT)],
        canon: Default::default(),
    }
}

/// One pinned scenario: what `YOU` holds, what `check` is asked, and what `apply` is given.
struct Case {
    name: &'static str,
    holds: &'static [(Item, u16)],
    who: Stand,
    others: Vec<Stand>,
    op: Operation,
    act: Op,
    /// Whether both sides should allow it.
    allowed: bool,
}

/// Somebody on the ground floor of the inn, on the middle of a cell (four to a tile) counted from its corner. The shop
/// room is cells 1 to 13 by 1 to 14.
fn inn(who: PersonId, x: i32, y: i32) -> Stand {
    let (x, y) = Cell::new(INN_AT.x * FINE + x, INN_AT.y * FINE + y).middle();
    Stand::inside(who, INN, 0, x, y)
}

/// `YOU` standing in the inn, before its counter.
fn in_inn() -> Stand {
    inn(YOU, 4, 9)
}

/// `YOU` standing in the store, by its door.
fn in_store() -> Stand {
    let (x, y) = Cell::new(STORE_AT.x * FINE + 7, STORE_AT.y * FINE + 13).middle();
    Stand::inside(YOU, STORE, 0, x, y)
}

/// Runs `check` and `apply` on one case. Returns the verdict and what `apply` gave.
fn outcome(c: &Case, world: &World) -> (Result<(), Reason>, Note) {
    let mut soc = society();
    for &(item, n) in c.holds {
        soc.goods[YOU.index()].add(item, n);
    }
    let things = Things::new();
    let verdict = check(world, &Stock { things: &things, holds: &soc.goods }, c.who, &c.others, &c.op);
    let mut tension = vec![Tension::ZERO; soc.people.len()];
    let mut m = Moment { now: NOW, seed: 7, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
    let done = soc.alone(YOU, &[c.act.clone()], &mut m);
    (verdict, done[0].note)
}

/// Cases both sides must agree on.
fn agreeing() -> Vec<Case> {
    const BREAD: Item = Item::Bread;
    vec![
        // Give: the receiver stands within reach.
        Case {
            name: "give one bread to a neighbour in reach",
            holds: &[(BREAD, 2)],
            who: in_inn(),
            others: vec![inn(EDDA, 8, 9)],
            op: Operation::Give(Lot::Count(BREAD, 1), EDDA),
            act: Op::Give { from: YOU, to: EDDA, item: BREAD, n: 1 },
            allowed: true,
        },
        Case {
            name: "give bread not held",
            holds: &[],
            who: in_inn(),
            others: vec![inn(EDDA, 8, 9)],
            op: Operation::Give(Lot::Count(BREAD, 1), EDDA),
            act: Op::Give { from: YOU, to: EDDA, item: BREAD, n: 1 },
            allowed: false,
        },
        Case {
            name: "give two bread with one held",
            holds: &[(BREAD, 1)],
            who: in_inn(),
            others: vec![inn(EDDA, 8, 9)],
            op: Operation::Give(Lot::Count(BREAD, 2), EDDA),
            act: Op::Give { from: YOU, to: EDDA, item: BREAD, n: 2 },
            allowed: false,
        },
        Case {
            name: "give to oneself",
            holds: &[(BREAD, 1)],
            who: in_inn(),
            others: vec![in_inn()],
            op: Operation::Give(Lot::Count(BREAD, 1), YOU),
            act: Op::Give { from: YOU, to: YOU, item: BREAD, n: 1 },
            allowed: false,
        },
        // Store: meat at the store's door, inside or one step outside it.
        Case {
            name: "store two meat inside the store",
            holds: &[(Item::Meat, 2)],
            who: in_store(),
            others: Vec::new(),
            op: Operation::Store(Lot::Count(Item::Meat, 2), STORE),
            act: Op::Store { from: YOU, item: Item::Meat, n: 2, at: STORE },
            allowed: true,
        },
        Case {
            name: "store one meat one step outside the door",
            holds: &[(Item::Meat, 1)],
            who: Stand::outdoors(YOU, Pos::new(5, 9)),
            others: Vec::new(),
            op: Operation::Store(Lot::Count(Item::Meat, 1), STORE),
            act: Op::Store { from: YOU, item: Item::Meat, n: 1, at: STORE },
            allowed: true,
        },
        Case {
            name: "store two meat with one held",
            holds: &[(Item::Meat, 1)],
            who: in_store(),
            others: Vec::new(),
            op: Operation::Store(Lot::Count(Item::Meat, 2), STORE),
            act: Op::Store { from: YOU, item: Item::Meat, n: 2, at: STORE },
            allowed: false,
        },
        Case {
            name: "store meat not held",
            holds: &[],
            who: in_store(),
            others: Vec::new(),
            op: Operation::Store(Lot::Count(Item::Meat, 1), STORE),
            act: Op::Store { from: YOU, item: Item::Meat, n: 1, at: STORE },
            allowed: false,
        },
        Case {
            name: "store none of the meat held",
            holds: &[(Item::Meat, 1)],
            who: in_store(),
            others: Vec::new(),
            op: Operation::Store(Lot::Count(Item::Meat, 0), STORE),
            act: Op::Store { from: YOU, item: Item::Meat, n: 0, at: STORE },
            allowed: false,
        },
        // Use: food is eaten; goods and items not held are refused.
        Case {
            name: "eat a loaf of bread held",
            holds: &[(BREAD, 1)],
            who: in_inn(),
            others: Vec::new(),
            op: Operation::Use(Lot::Count(BREAD, 1)),
            act: Op::Use { who: YOU, item: BREAD },
            allowed: true,
        },
        Case {
            name: "drink a draught held",
            holds: &[(Item::Draught, 1)],
            who: in_inn(),
            others: Vec::new(),
            op: Operation::Use(Lot::Count(Item::Draught, 1)),
            act: Op::Use { who: YOU, item: Item::Draught },
            allowed: true,
        },
        Case {
            name: "eat bread not held",
            holds: &[],
            who: in_inn(),
            others: Vec::new(),
            op: Operation::Use(Lot::Count(BREAD, 1)),
            act: Op::Use { who: YOU, item: BREAD },
            allowed: false,
        },
        Case {
            name: "use hide, which is goods",
            holds: &[(Item::Hide, 1)],
            who: in_inn(),
            others: Vec::new(),
            op: Operation::Use(Lot::Count(Item::Hide, 1)),
            act: Op::Use { who: YOU, item: Item::Hide },
            allowed: false,
        },
        // Take: a count already in hand; nothing taken when the count is zero.
        Case {
            name: "take two meat already in hand",
            holds: &[(Item::Meat, 2)],
            who: in_inn(),
            others: Vec::new(),
            op: Operation::Take(Lot::Count(Item::Meat, 2)),
            act: Op::Take { who: YOU, item: Item::Meat, n: 2 },
            allowed: true,
        },
        Case {
            name: "take none",
            holds: &[(Item::Meat, 1)],
            who: in_inn(),
            others: Vec::new(),
            op: Operation::Take(Lot::Count(Item::Meat, 0)),
            act: Op::Take { who: YOU, item: Item::Meat, n: 0 },
            allowed: false,
        },
    ]
}

#[test]
fn check_agrees_with_apply_on_pinned_scenarios() {
    let world = town();
    let mut wrong = Vec::new();
    for c in agreeing() {
        let (verdict, note) = outcome(&c, &world);
        let done = note == Note::Done;
        if verdict.is_ok() != c.allowed || done != c.allowed {
            wrong.push(format!("{}: check {:?}, apply {:?}, expected allowed {}", c.name, verdict, note, c.allowed));
        }
        if verdict.is_ok() != done {
            wrong.push(format!("{}: check disagrees with apply: check {:?}, apply {:?}", c.name, verdict, note));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Disagreement: `check` refuses a give whose receiver is named but not within reach,
/// while `apply` carries the give out, since it checks no reach.
#[test]
#[ignore = "expected: overmind has no places, so check stands in front of apply for a give out of reach"]
fn give_to_a_receiver_out_of_reach_is_done_by_apply_only() {
    let world = town();
    let c = Case {
        name: "give one bread to a receiver four tiles away",
        holds: &[(Item::Bread, 1)],
        who: in_inn(),
        others: vec![inn(EDDA, 20, 9)],
        op: Operation::Give(Lot::Count(Item::Bread, 1), EDDA),
        act: Op::Give { from: YOU, to: EDDA, item: Item::Bread, n: 1 },
        allowed: true,
    };
    let (verdict, note) = outcome(&c, &world);
    assert_eq!(verdict.is_ok(), note == Note::Done, "{}: check {:?}, apply {:?}", c.name, verdict, note);
}

/// Closed by 3G3: a give of zero items is dropped by `apply`, as `check` refuses it with TooFew.
#[test]
fn give_of_zero_is_refused_by_both() {
    let world = town();
    let c = Case {
        name: "give zero bread to a neighbour in reach",
        holds: &[(Item::Bread, 1)],
        who: in_inn(),
        others: vec![inn(EDDA, 8, 9)],
        op: Operation::Give(Lot::Count(Item::Bread, 0), EDDA),
        act: Op::Give { from: YOU, to: EDDA, item: Item::Bread, n: 0 },
        allowed: false,
    };
    let (verdict, note) = outcome(&c, &world);
    assert_eq!(verdict.is_ok(), note == Note::Done, "{}: check {:?}, apply {:?}", c.name, verdict, note);
}

/// Disagreement: `apply` stores meat from anywhere; `check` refuses a store away from
/// its door with OutOfReach.
#[test]
#[ignore = "expected: overmind has no places, so check stands in front of apply for a store away from its door"]
fn store_away_from_the_door_is_done_by_apply_only() {
    let world = town();
    let c = Case {
        name: "store two meat twenty tiles from the door",
        holds: &[(Item::Meat, 2)],
        who: Stand::outdoors(YOU, Pos::new(20, 20)),
        others: Vec::new(),
        op: Operation::Store(Lot::Count(Item::Meat, 2), STORE),
        act: Op::Store { from: YOU, item: Item::Meat, n: 2, at: STORE },
        allowed: true,
    };
    let (verdict, note) = outcome(&c, &world);
    assert_eq!(verdict.is_ok(), note == Note::Done, "{}: check {:?}, apply {:?}", c.name, verdict, note);
}

/// Closed by 3G3: `Op::Store` names the place it stores into, and `apply` refuses one that is
/// not a store as `check` does (NotAStore). The inn is not a store, so both refuse.
#[test]
fn store_into_an_inn_is_refused_by_both() {
    let world = town();
    let c = Case {
        name: "store one meat inside the inn",
        holds: &[(Item::Meat, 1)],
        who: in_inn(),
        others: Vec::new(),
        op: Operation::Store(Lot::Count(Item::Meat, 1), INN),
        act: Op::Store { from: YOU, item: Item::Meat, n: 1, at: INN },
        allowed: false,
    };
    let (verdict, note) = outcome(&c, &world);
    assert_eq!(verdict, Err(Reason::NotAStore));
    assert_eq!(note, Note::Dropped);
}

/// Closed by 3G3, as a mistake of the case: overmind's `Op::Use` of a weapon or armour is the
/// wield or wear toggle, which `check` knows as `Equip` (the book sends `Equip` for them). Both
/// allow it; `Use` of a weapon is still refused by `check` with NotFood, and the game never asks.
/// (was: `apply` wields and wears a weapon or armour on the book's Use; `check`
/// refuses that Use with NotFood, since its equip is the separate `Equip` operation.
#[test]
fn equip_of_a_weapon_is_done_by_both() {
    let world = town();
    let c = Case {
        name: "use a knife held",
        holds: &[(Item::Knife, 1)],
        who: in_inn(),
        others: Vec::new(),
        op: Operation::Equip(Lot::Count(Item::Knife, 1)),
        act: Op::Use { who: YOU, item: Item::Knife },
        allowed: true,
    };
    let (verdict, note) = outcome(&c, &world);
    assert_eq!(verdict.is_ok(), note == Note::Done, "{}: check {:?}, apply {:?}", c.name, verdict, note);
}

/// Closed by 3G3 on the side of `check`: a take of a count is the land's yield (the spoils of a
/// kill, `hunt`), so it is not held first; `check` now bounds it instead (1 to `MAX_TAKE`).
/// (was: `apply` takes meat from the land, so a take of a count not in hand is
/// Done; `check` needs the count in hand and refuses with NotHeld.
#[test]
fn take_from_the_land_is_done_by_both() {
    let world = town();
    let c = Case {
        name: "take one meat from the land, none in hand",
        holds: &[],
        who: in_inn(),
        others: Vec::new(),
        op: Operation::Take(Lot::Count(Item::Meat, 1)),
        act: Op::Take { who: YOU, item: Item::Meat, n: 1 },
        allowed: true,
    };
    let (verdict, note) = outcome(&c, &world);
    assert_eq!(verdict.is_ok(), note == Note::Done, "{}: check {:?}, apply {:?}", c.name, verdict, note);
}

/// Closed by 3G3: a take above `MAX_TAKE` is refused whole by both (TooFew, Dropped), not cut.
/// (was: `apply` takes at most four items at a time and cuts a larger take to
/// Clamped; `check` allows the whole count in hand.
#[test]
fn take_of_five_is_refused_by_both() {
    let world = town();
    let c = Case {
        name: "take five meat already in hand",
        holds: &[(Item::Meat, 5)],
        who: in_inn(),
        others: Vec::new(),
        op: Operation::Take(Lot::Count(Item::Meat, 5)),
        act: Op::Take { who: YOU, item: Item::Meat, n: 5 },
        allowed: false,
    };
    let (verdict, note) = outcome(&c, &world);
    assert_eq!(verdict.is_ok(), note == Note::Done, "{}: check {:?}, apply {:?}", c.name, verdict, note);
}
