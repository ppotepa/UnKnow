//! Cards S01 and S02: what the ledger does with a recipe the pack should not have written (nothing
//! going in, one kind taken twice, the tool also an input, a list the save cannot hold), and the
//! numbers of the recipes a save keeps. The recipe is given to `make_with`, as the pack has none such.
//! None of these has been run yet.

use super::codec::put_entry;
use super::*;

const P1: PersonId = PersonId(1);
const HOME: PlaceId = PlaceId(1);
const ROOM: At = At::Floor { place: HOME, level: 0, x: 640, y: 640 };

fn town() -> World {
    genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() })
}

fn info(inputs: &'static [(Kind, u16)], tool: Option<Kind>, outputs: &'static [(Kind, u16)]) -> RecipeInfo {
    RecipeInfo { activity: "test_act", inputs, tool, outputs, minutes: 5, wear: 1, oven: false }
}

fn dig(l: &Ledger, t: &Things) -> u64 {
    let mut h = Hash64::new();
    l.digest(&mut h);
    t.digest(&mut h);
    h.finish()
}

fn starts(t: &Things) -> Vec<(Kind, u32)> {
    KINDS.iter().map(|&k| (k, t.total(k))).collect()
}

fn held(things: &mut Things, kind: Kind, qty: u16) -> ThingId {
    things.spawn(kind, At::Held(P1), qty, Owner::Person(P1)).unwrap()
}

#[test]
fn a_recipe_that_takes_or_makes_nothing_is_refused_before_anything_changes() {
    // On the old code the first of these indexed an empty plan and panicked.
    let world = town();
    let mut things = Things::new();
    let mut l = Ledger::new();
    held(&mut things, Kind::Wood, 3);
    let before = dig(&l, &things);
    for bad in [info(&[], None, &[(Kind::Plank, 1)]), info(&[(Kind::Wood, 1)], None, &[]), info(&[], None, &[])] {
        assert_eq!(l.make_with(&world, &mut things, Recipe::Saw, bad, P1, ROOM, true), Err(No::BadRecipe));
        assert_eq!(dig(&l, &things), before);
        assert!(l.entries().is_empty());
    }
}

#[test]
fn two_inputs_of_one_kind_reserve_two_stacks_and_never_one_twice() {
    let world = town();
    let two_wood = info(&[(Kind::Wood, 1), (Kind::Wood, 1)], None, &[(Kind::Plank, 1)]);
    // One stack of one: the second input is missing and nothing changes. The old plan took the same stack
    // for both inputs, so it found nothing missing and failed inside the consumption instead.
    {
        let (mut things, mut l) = (Things::new(), Ledger::new());
        held(&mut things, Kind::Wood, 1);
        let before = dig(&l, &things);
        assert_eq!(l.make_with(&world, &mut things, Recipe::Saw, two_wood, P1, ROOM, false), Err(No::Missing(Kind::Wood)));
        assert_eq!(dig(&l, &things), before);
        assert!(l.entries().is_empty());
    }
    // Two stacks of one: both are used up, exactly once, and the product has the owner of the first.
    {
        let (mut things, mut l) = (Things::new(), Ledger::new());
        let a = held(&mut things, Kind::Wood, 1);
        let table = things.spawn(Kind::Table, ROOM, 1, Owner::Place(HOME)).unwrap();
        let b = things.spawn(Kind::Wood, At::On(table), 1, Owner::Place(HOME)).unwrap();
        let start = starts(&things);
        let out = l.make_with(&world, &mut things, Recipe::Saw, two_wood, P1, ROOM, false).unwrap();
        assert!(things.get(a).is_none() && things.get(b).is_none());
        assert_eq!(things.total(Kind::Wood), 0);
        assert_eq!(out.len(), 1);
        assert_eq!(things.get(out[0]).unwrap().owner, Owner::Person(P1));
        assert!(matches!(l.entries(), [Entry::Made { inputs, .. }] if inputs == &[(Kind::Wood, 1), (Kind::Wood, 1)]));
        l.reconcile(&things, &start).unwrap_or_else(|e| panic!("{e}"));
    }
    // One stack of two serves both inputs, once.
    {
        let (mut things, mut l) = (Things::new(), Ledger::new());
        let a = held(&mut things, Kind::Wood, 2);
        let start = starts(&things);
        l.make_with(&world, &mut things, Recipe::Saw, two_wood, P1, ROOM, false).unwrap();
        assert!(things.get(a).is_none());
        l.reconcile(&things, &start).unwrap_or_else(|e| panic!("{e}"));
    }
}

#[test]
fn a_thing_that_goes_in_is_never_the_tool() {
    let world = town();
    let saw_by_saw = info(&[(Kind::Saw, 1)], Some(Kind::Saw), &[(Kind::Plank, 1)]);
    // One saw cannot be used up and used as the tool: refused, nothing changes.
    {
        let (mut things, mut l) = (Things::new(), Ledger::new());
        held(&mut things, Kind::Saw, 1);
        let before = dig(&l, &things);
        assert_eq!(l.make_with(&world, &mut things, Recipe::Saw, saw_by_saw, P1, ROOM, false), Err(No::NoTool));
        assert_eq!(dig(&l, &things), before);
    }
    // Two saws: the first goes in, the second is the tool and wears.
    {
        let (mut things, mut l) = (Things::new(), Ledger::new());
        let (first, second) = (held(&mut things, Kind::Saw, 1), held(&mut things, Kind::Saw, 1));
        l.make_with(&world, &mut things, Recipe::Saw, saw_by_saw, P1, ROOM, false).unwrap();
        assert!(things.get(first).is_none());
        assert_eq!(things.get(second).unwrap().condition, 99);
    }
}

#[test]
fn the_core_recipes_keep_their_indexes_and_the_bytes_a_save_has_for_them() {
    assert_eq!([Recipe::Saw, Recipe::Mill, Recipe::Bake, Recipe::Stew].map(Recipe::index), [0, 1, 2, 3]);
    assert_eq!(Recipe::from_index(2), Some(Recipe::Bake));
    // An index past the table makes no recipe, so `info` cannot be asked for one.
    for v in worldgraph::RECIPES.len()..=255 {
        assert_eq!(Recipe::from_index(v as u8), None, "{v}");
    }
    assert_eq!(Recipe::check_table(), Ok(()));
    // The bytes of a baker's entry, written out by hand: tag 4, recipe 2, person 1, two inputs (flour 11,
    // wood 13), one output (loaf 8 x 3), no tool, 45 minutes. A new recipe or a new coder must not move them.
    let e = Entry::Made { recipe: Recipe::Bake, by: P1, inputs: vec![(Kind::Flour, 1), (Kind::Wood, 1)], outputs: vec![(Kind::Loaf, 3)], tool: None, minutes: 45 };
    let mut bytes = Vec::new();
    put_entry(&e, &mut bytes);
    assert_eq!(bytes, [4, 2, 1, 0, 0, 0, 2, 11, 1, 0, 13, 1, 0, 1, 8, 3, 0, 0, 45, 0]);
}

#[test]
fn a_list_of_255_items_is_saved_whole_and_one_of_256_is_refused() {
    let at_most = Entry::Made { recipe: Recipe::Saw, by: P1, inputs: vec![(Kind::Wood, 1); 255], outputs: vec![(Kind::Plank, 1); 255], tool: None, minutes: 0 };
    let l = Ledger { coins: BTreeMap::new(), entries: vec![at_most] };
    let mut bytes = Vec::new();
    l.encode(&mut bytes);
    assert_eq!(Ledger::decode(&bytes), Some(l), "255 items come back as 255");
    // `make` refuses a recipe whose list would not fit before it changes anything.
    let world = town();
    let (mut things, mut ledger) = (Things::new(), Ledger::new());
    held(&mut things, Kind::Wood, 1);
    let before = dig(&ledger, &things);
    let too_long = info(&[(Kind::Wood, 1)], None, &[(Kind::Plank, 1); 256]);
    assert_eq!(ledger.make_with(&world, &mut things, Recipe::Saw, too_long, P1, ROOM, false), Err(No::BadRecipe));
    assert_eq!(dig(&ledger, &things), before);
}

#[test]
fn a_recipe_row_that_names_a_kind_the_code_lacks_is_found_before_the_first_use() {
    // W02: a pack may write `thing Rye = rye` and a recipe with `rye*1`; the code has no such kind. `named` would panic
    // at the first run of the row; the check finds it when a session starts, naming the recipe and the kind.
    let row = |activity: &'static str, inputs: &'static [(&'static str, u16)]| worldgraph::RecipeRow { activity, inputs, tool: None, outputs: &[("loaf", 1)], minutes: 1, wear: 0, oven: false };
    let core: Vec<worldgraph::RecipeRow> = worldgraph::RECIPES.to_vec();
    assert_eq!(check_rows(&core), Ok(()));
    let mut with_rye = core.clone();
    with_rye.push(row("bake_rye", &[("rye", 1)]));
    let why = check_rows(&with_rye).unwrap_err();
    assert!(why.contains("bake_rye") && why.contains("`rye`"), "{why}");
    // a tool that is no kind is found too, and so is a table of fewer than the four the code names by number
    let mut bad_tool = core.clone();
    bad_tool.push(worldgraph::RecipeRow { tool: Some("plough"), ..row("till", &[("seed", 1)]) });
    assert!(check_rows(&bad_tool).unwrap_err().contains("plough"));
    assert!(check_rows(&core[..3]).is_err());
}

#[test]
#[should_panic(expected = "at most 255 items")]
fn an_entry_with_a_longer_list_is_never_cut_to_a_byte() {
    let e = Entry::Made { recipe: Recipe::Saw, by: P1, inputs: vec![(Kind::Wood, 1); 256], outputs: vec![(Kind::Plank, 1)], tool: None, minutes: 0 };
    put_entry(&e, &mut Vec::new());
}
