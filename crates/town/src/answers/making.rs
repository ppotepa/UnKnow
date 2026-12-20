//! What a resident can tell of its own making and gathering (packet P34a). Two questions: what it works at now,
//! read from the runs the engine makes for it (`Living::cook_once`, `Living::saw_planks`, `Living::fell_one`,
//! `Living::harvest`), and what it made or gathered on a day, read only from a record of its own in memory.
//!
//! A recipe is what the engine runs for a job (`Task::Recipe`); a product is what a run gives (`Product`). The two
//! are kept in different types: that bread needs flour and an oven says nothing about bread being made. The ledger
//! knows `Made`, `Felled` and `Import` rows, but a ledger row is not a memory: `made` never reads the ledger. What a
//! resident made or cut itself is in its own memory (`Memory::note_work`); without such a record nothing is returned.
//!
//! Evidence only: nothing here changes a world, a mind or a conversation, and nothing here words, decides or
//! promises. The stock read is the town's, not the resident's sight, so a state that rests on the stock is
//! `Standing::Unknown` (see `standing`).
// P34 wires these functions into the answers; until then nothing calls them.
#![allow(dead_code)]

use kernel::{GameTime, PersonId, PlaceId};
use world::things::Kind;
use world::PlaceKind;

use super::exchange::Standing;
use crate::admit::{self, Holder};
use crate::ledger::Recipe;
use crate::living::{self, Living};
use crate::memory::{self, Memory};
use crate::speech::Ground;

/// What the engine runs for a resident's job.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Task {
    /// One run of a recipe: the cook's bake or stew (`Living::cook_once`), the carpenter's saw (`Living::saw_planks`).
    Recipe(Recipe),
    /// The forester's felling of the nearest mature tree (`Living::fell_one`).
    Fell,
    /// The farmer's harvest on a harvest day (`Living::harvest`).
    Harvest,
}

/// Where a resident's work stands now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// The engine ran it on the day's pass (`LivingReport::made`, `felled`, or no `idle_for_lack` for the spade).
    Doing,
    /// Its inputs and tool are in the town where the engine would run it: the next pass can start it.
    CouldStart,
    /// The kinds the engine's check finds missing (the inputs), or the tool it needs in hand.
    Lacks(Vec<Kind>),
    /// The engine has no place to run it now: no room for the output (`Living::room_for_food`), no tree in reach
    /// (`Living::nearest_tree`).
    NoPlace,
    /// The engine runs nothing for this resident now: not its job, not a harvest day, or the stock cap is met.
    NotMyWork,
}

/// What a resident works at now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Work {
    /// The recipe or job the engine runs for the resident; `None` when it runs none (`State::NotMyWork`).
    pub task: Option<Task>,
    pub state: State,
    pub standing: Standing,
}

/// What a run gives: a thing made, or a thing gathered from the land. Never a recipe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Product {
    Made(Kind),
    Gathered(Kind),
}

/// The work a resident does now, from the runs the engine makes for it. `None` only when there is no town
/// with its own engine (`g.living` is absent); a resident the engine runs nothing for is `NotMyWork`.
///
/// The selection is the engine's own: a cook is the one `living::cook_of` names for a tavern (`Living::cook_once`
/// is run for it); the carpenter is a `carpenter` by the filter of `Living::saw_planks`; the forester is the one
/// `living::axe_holder` names (`Living::fell_trees`); a farmer is a `farmer` by the filter of `Living::harvest`.
/// The day's report (`Living::last_report`) says what ran; it is read only when its day is today.
pub(crate) fn now_making(me: PersonId, g: &Ground, now: GameTime) -> Option<Work> {
    let l = g.living?;
    let world = g.sim.world();
    let person = world.people.get(me.index())?;
    let day = now.day() as u32;
    let todays = l.last_report.day == day;
    let job: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
    let ran = |task_done: bool| todays && task_done;
    let not_mine = |task: Option<Task>| Work { task, state: State::NotMyWork, standing: Standing::Held };

    // The cook: the tavern whose cook (or host, or any worker there) is this resident, as `Living::cook` finds it.
    let tavern = world.places.iter().filter(|p| p.kind == PlaceKind::Tavern).map(|p| p.id).find(|&t| living::cook_of(world, &job, t) == Some(me));
    if let Some(t) = tavern {
        // The recipes are the ones the engine runs for a cook: the pack's `cook` lines, and the mill inside a bake.
        let cooks = living::cook_recipes();
        let done = if todays { cook_done(&l.last_report.made, me, &cooks) } else { None };
        let seller = living::seller_of(world, &job, t).unwrap_or(me);
        return Some(cook_work(&cooks, done, |r| missing(l, r, t, me), |r| l.room_for_outputs(world, t, seller, r.info().outputs)));
    }

    // The carpenter: the engine's filter on the trade (`Living::saw_planks`), at the workplace.
    if person.trade == "carpenter" {
        let shop = person.work;
        let sawn = ran(l.last_report.made.iter().any(|&(p, r)| p == me && r == Recipe::Saw));
        if sawn {
            return Some(Work { task: Some(Task::Recipe(Recipe::Saw)), state: State::Doing, standing: Standing::Held });
        }
        if l.things.total(Kind::Plank) >= living::PLANK_CAP {
            return Some(not_mine(Some(Task::Recipe(Recipe::Saw))));
        }
        let lacks = missing(l, Recipe::Saw, shop, me);
        let state = if !lacks.is_empty() {
            State::Lacks(lacks)
        } else if !in_hand(l, me, Kind::Saw) {
            State::Lacks(vec![Kind::Saw])
        } else {
            State::CouldStart
        };
        return Some(Work { task: Some(Task::Recipe(Recipe::Saw)), state, standing: Standing::Unknown });
    }

    // The forester: the one `living::axe_holder` names; it fells while the wood is under the target.
    if living::axe_holder(world) == Some(me) {
        if ran(l.last_report.felled.iter().any(|&(p, _)| p == me)) {
            return Some(Work { task: Some(Task::Fell), state: State::Doing, standing: Standing::Held });
        }
        if l.things.total(Kind::Wood) >= living::wood_target(world) {
            return Some(not_mine(Some(Task::Fell)));
        }
        let state = if !in_hand(l, me, Kind::Axe) {
            State::Lacks(vec![Kind::Axe])
        } else if l.nearest_tree(world.place(person.work).entry).is_none() {
            State::NoPlace
        } else {
            State::CouldStart
        };
        return Some(Work { task: Some(Task::Fell), state, standing: Standing::Unknown });
    }

    // The farmer: harvests on harvest days only (`Living::harvest`), with a spade in hand.
    if person.trade == "farmer" {
        if !living::is_harvest_day(day) {
            return Some(not_mine(Some(Task::Harvest)));
        }
        let spade = in_hand(l, me, Kind::Spade);
        let state = if !spade {
            State::Lacks(vec![Kind::Spade])
        } else if ran(!l.last_report.idle_for_lack.contains(&(me, Kind::Spade))) {
            State::Doing
        } else {
            State::CouldStart
        };
        let standing = if state == State::Doing { Standing::Held } else { Standing::Unknown };
        return Some(Work { task: Some(Task::Harvest), state, standing });
    }

    Some(not_mine(None))
}

/// The recipe a cook ran last in a day's report: one of the recipes the engine tries for a cook (`cooks`), or the mill
/// it runs inside a bake. A recipe of another trade in the report (the carpenter's saw) is not the cook's.
fn cook_done(made: &[(PersonId, Recipe)], me: PersonId, cooks: &[Recipe]) -> Option<Recipe> {
    made.iter().rev().find(|(p, r)| *p == me && (*r == Recipe::Mill || cooks.contains(r))).map(|&(_, r)| r)
}

/// What a cook does now. `done` is the recipe the report of today says it ran (`cook_done`): then it is doing it.
/// Otherwise the engine will try the recipes in the order of `cooks` and start the first it can (a bake that lacks
/// only flour starts when the mill can make it): that one `CouldStart`; when none can, the first one is what is
/// lacking. A recipe whose outputs cannot be set out (`Living::room_for_outputs`: a stack of the seller's to join, or a
/// free place for each new food) does not start; when some recipe could start but none has room, the answer is `NoPlace`,
/// and a lacking input is still `Lacks`. A pack that gives the cook no recipe leaves the cook
/// with no work to tell of, and none is invented. Only a run in the report is `Standing::Held`; the rest is a plan.
fn cook_work(cooks: &[Recipe], done: Option<Recipe>, lacks: impl Fn(Recipe) -> Vec<Kind>, room: impl Fn(Recipe) -> bool) -> Work {
    if let Some(r) = done {
        return Work { task: Some(Task::Recipe(r)), state: State::Doing, standing: Standing::Held };
    }
    let Some(&first) = cooks.first() else {
        return Work { task: None, state: State::NotMyWork, standing: Standing::Held };
    };
    let startable = |r: Recipe| {
        let lacking = lacks(r);
        lacking.is_empty() || (r == Recipe::Bake && lacking == [Kind::Flour] && lacks(Recipe::Mill).is_empty())
    };
    let (r, state) = match cooks.iter().copied().find(|&r| startable(r) && room(r)) {
        Some(r) => (r, State::CouldStart),
        // Something could start but has nowhere to put what it makes: the first of those is the one without a place.
        None => match cooks.iter().copied().find(|&r| startable(r)) {
            Some(r) => (r, State::NoPlace),
            None => (first, State::Lacks(lacks(first))),
        },
    };
    Work { task: Some(Task::Recipe(r)), state, standing: Standing::Unknown }
}

/// What the resident made or cut on `day`, each with the record it rests on (`Mem::fp`), from records of its own only
/// (`Memory::note_work`). Empty when it holds none: an empty list means "nothing remembered", not "nothing made". A
/// harvest leaves no record of who reaped, so none is told.
pub(crate) fn made(me: PersonId, memory: &Memory, day: u32) -> Vec<(Product, u64)> {
    memory
        .of(me)
        .into_iter()
        .filter(|m| m.day == day && memory::own_work(m))
        .filter_map(|m| {
            let (verb, kind) = memory::work_of(m)?;
            match verb {
                "Make" => Some((Product::Made(kind), m.fp)),
                "Cut" => Some((Product::Gathered(kind), m.fp)),
                // "Eat" is a meal (`wellbeing::last_meal`), not a product. A verb is a string, so the match cannot be
                // exhaustive; `memory::WORK` lists the three verbs `work_of` can return, and only these two are products.
                "Eat" => None,
                _ => None,
            }
        })
        .collect()
}

/// The stock of a kind the engine's check counts for a run at `at`: the lots rooted at the place, and those the
/// resident holds (`admit::world_stock`). Negative counts are not possible; zero when none.
fn stock(l: &Living, kind: Kind, at: PlaceId, who: PersonId) -> u32 {
    let n = admit::world_stock(&l.things, kind, Holder::Place(at)) + admit::world_stock(&l.things, kind, Holder::Person(who));
    n.max(0) as u32
}

/// The input kinds a recipe lacks at `at`, in the order of `RecipeInfo::inputs`.
pub(crate) fn missing(l: &Living, r: Recipe, at: PlaceId, who: PersonId) -> Vec<Kind> {
    r.info().inputs.iter().filter(|&&(k, n)| stock(l, k, at, who) < u32::from(n)).map(|&(k, _)| k).collect()
}

/// Whether the resident holds a usable thing of a kind (condition above zero, as `Living::tool_of` checks).
fn in_hand(l: &Living, who: PersonId, kind: Kind) -> bool {
    l.things.held_by(who).into_iter().any(|id| l.things.get(id).is_some_and(|t| t.kind == kind && t.condition > 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: PersonId = PersonId(1);
    const OTHER: PersonId = PersonId(2);

    /// W08: what the cook ran is read against the recipes the engine tries for a cook, not against three fixed ones.
    #[test]
    fn a_run_of_any_recipe_the_cook_tries_is_what_it_did_and_the_mill_inside_a_bake_too() {
        // a recipe beyond the old three (here the saw, standing for a pack's own) counts when the cook list has it
        assert_eq!(cook_done(&[(ME, Recipe::Saw)], ME, &[Recipe::Saw]), Some(Recipe::Saw));
        assert_eq!(cook_done(&[(ME, Recipe::Saw)], ME, &[Recipe::Bake, Recipe::Stew]), None, "the carpenter's saw is no cook's run");
        assert_eq!(cook_done(&[(ME, Recipe::Mill)], ME, &[Recipe::Bake]), Some(Recipe::Mill), "the mill runs inside a bake");
        assert_eq!(cook_done(&[(ME, Recipe::Mill), (ME, Recipe::Bake)], ME, &[Recipe::Bake]), Some(Recipe::Bake), "the last run is told");
        assert_eq!(cook_done(&[(OTHER, Recipe::Bake)], ME, &[Recipe::Bake]), None, "another person's run is not mine");
        assert_eq!(cook_done(&[], ME, &[Recipe::Bake]), None);
    }

    fn lacks(table: &'static [(Recipe, &'static [Kind])]) -> impl Fn(Recipe) -> Vec<Kind> {
        move |r| table.iter().find(|row| row.0 == r).map(|row| row.1.to_vec()).unwrap_or_default()
    }

    #[test]
    fn a_cook_is_told_by_the_order_of_the_pack_and_the_first_recipe_it_can_start() {
        let all_there: &[(Recipe, &[Kind])] = &[];
        // the pack lists the stew first: with both possible, the stew is what the cook starts
        let w = cook_work(&[Recipe::Stew, Recipe::Bake], None, lacks(all_there), |_| true);
        assert_eq!((w.task, w.state, w.standing), (Some(Task::Recipe(Recipe::Stew)), State::CouldStart, Standing::Unknown));
        // the stew lacks grain, the bake can start: the bake
        let no_grain: &[(Recipe, &[Kind])] = &[(Recipe::Stew, &[Kind::Grain])];
        let w = cook_work(&[Recipe::Stew, Recipe::Bake], None, lacks(no_grain), |_| true);
        assert_eq!((w.task, w.state), (Some(Task::Recipe(Recipe::Bake)), State::CouldStart));
        // a bake that lacks only flour starts when the mill can make it; when the mill lacks grain, it does not
        let flourless: &[(Recipe, &[Kind])] = &[(Recipe::Bake, &[Kind::Flour])];
        let w = cook_work(&[Recipe::Bake, Recipe::Stew], None, lacks(flourless), |_| true);
        assert_eq!((w.task, w.state), (Some(Task::Recipe(Recipe::Bake)), State::CouldStart));
        let both_lack: &[(Recipe, &[Kind])] = &[(Recipe::Bake, &[Kind::Flour]), (Recipe::Mill, &[Kind::Grain]), (Recipe::Stew, &[Kind::Grain, Kind::Wood])];
        let w = cook_work(&[Recipe::Bake, Recipe::Stew], None, lacks(both_lack), |_| true);
        assert_eq!((w.task, w.state), (Some(Task::Recipe(Recipe::Bake)), State::Lacks(vec![Kind::Flour])), "nothing can start: the first recipe is what is lacking");
        // no room on the surfaces
        let w = cook_work(&[Recipe::Bake], None, lacks(all_there), |_| false);
        assert_eq!(w.state, State::NoPlace);
    }

    #[test]
    fn a_run_in_the_report_is_doing_and_a_pack_without_a_cook_recipe_gives_no_work() {
        let none: &[(Recipe, &[Kind])] = &[];
        let w = cook_work(&[Recipe::Bake], Some(Recipe::Saw), lacks(none), |_| false);
        assert_eq!((w.task, w.state, w.standing), (Some(Task::Recipe(Recipe::Saw)), State::Doing, Standing::Held), "what ran is told as it ran, room or no room");
        let w = cook_work(&[], None, lacks(none), |_| true);
        assert_eq!((w.task, w.state), (None, State::NotMyWork), "no cook line: no work is invented");
    }

    /// W45: room is asked for each recipe's own outputs. A recipe whose food can join a stack starts at a full counter; when
    /// only the second recipe has room, it is the one that could start; when none has, the answer is `NoPlace`.
    #[test]
    fn room_is_asked_recipe_by_recipe_and_a_lack_is_not_called_a_full_counter() {
        let none: &[(Recipe, &[Kind])] = &[];
        let w = cook_work(&[Recipe::Bake, Recipe::Stew], None, lacks(none), |r| r == Recipe::Stew);
        assert_eq!((w.task, w.state), (Some(Task::Recipe(Recipe::Stew)), State::CouldStart), "only the second has room");
        let w = cook_work(&[Recipe::Bake, Recipe::Stew], None, lacks(none), |r| r == Recipe::Bake);
        assert_eq!((w.task, w.state), (Some(Task::Recipe(Recipe::Bake)), State::CouldStart));
        let w = cook_work(&[Recipe::Bake, Recipe::Stew], None, lacks(none), |_| false);
        assert_eq!((w.task, w.state), (Some(Task::Recipe(Recipe::Bake)), State::NoPlace), "none has room");
        // The bake lacks grain and has no room, the stew has what it needs but no room: the stew is the one without a place.
        let no_flour: &[(Recipe, &[Kind])] = &[(Recipe::Bake, &[Kind::Flour]), (Recipe::Mill, &[Kind::Grain])];
        let w = cook_work(&[Recipe::Bake, Recipe::Stew], None, lacks(no_flour), |_| false);
        assert_eq!((w.task, w.state), (Some(Task::Recipe(Recipe::Stew)), State::NoPlace));
        // Nothing can start for want of an input: that is what is told, whatever the counter.
        let w = cook_work(&[Recipe::Bake], None, lacks(no_flour), |_| false);
        assert_eq!(w.state, State::Lacks(vec![Kind::Flour]));
    }

    /// The cook of the town's tavern with the inputs of a bake in the tavern and every place of its surfaces taken by cups,
    /// with `stack` (an owner and whether it is still there) of loaves added in place of one cup. What `now_making` says.
    fn at_a_full_counter(stack: Option<(world::things::Owner, bool)>) -> State {
        use crate::graph_view::fixture::fx;
        use world::things::{At, Owner};
        let f = fx();
        let world = f.sim.world();
        let tavern = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("a tavern").id;
        let job: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let cook = living::cook_of(world, &job, tavern).expect("a cook");
        let seller = living::seller_of(world, &job, tavern).expect("a seller");
        let mut l = Living::seed(world, 1);
        // The town as seeded may already hold loaves: the cases mean to start with none.
        for id in l.things.ids() {
            if let Some(t) = l.things.get(id).copied().filter(|t| t.kind == Kind::Loaf) {
                l.things.consume(id, t.qty).unwrap();
            }
        }
        let spot = world::rooms::lay(world, tavern).spots[0];
        for &(k, n) in Recipe::Bake.info().inputs {
            l.ledger.import(&mut l.things, k, n * 2, At::Room(tavern, spot), Owner::Place(tavern)).unwrap();
        }
        let surfaces: Vec<_> = l.things.ids().into_iter()
            .filter(|&i| l.things.get(i).is_some_and(|t| matches!(t.kind, Kind::Counter | Kind::Table)) && matches!(l.things.root(i), At::Room(p, _) if p == tavern))
            .collect();
        for &s in &surfaces {
            let cap = l.things.get(s).unwrap().kind.info().capacity as usize;
            while l.things.contents(s).len() < cap {
                l.ledger.import(&mut l.things, Kind::Cup, 1, At::On(s), Owner::Place(tavern)).unwrap();
            }
        }
        if let Some((owner, there)) = stack {
            let s = surfaces[0];
            let cup = l.things.contents(s).into_iter().find(|&c| l.things.get(c).is_some_and(|t| t.kind == Kind::Cup)).expect("a cup");
            l.things.consume(cup, 1).unwrap();
            let loaf_owner = if owner == Owner::Nobody { Owner::Person(seller) } else { owner };
            let loaves = l.ledger.import(&mut l.things, Kind::Loaf, 2, At::On(s), loaf_owner).unwrap();
            if !there {
                // The stack is used up and its slot taken again by a cup: the counter is full with no stack to join.
                l.things.consume(loaves, 2).unwrap();
                l.ledger.import(&mut l.things, Kind::Cup, 1, At::On(s), Owner::Place(tavern)).unwrap();
            }
        }
        let g = Ground { living: Some(&l), ..f.ground() };
        let now = GameTime(5 * GameTime::DAY + 8 * GameTime::HOUR);
        now_making(cook, &g, now).expect("the cook's work").state
    }

    /// The counter is full: a matching stack of the seller's lets the bake start (the engine joins the loaves to it), a stack of
    /// another owner or a consumed one does not, and with no stack there is no place.
    #[test]
    fn a_full_counter_has_room_only_for_a_stack_the_seller_can_join() {
        use world::things::Owner;
        assert_eq!(at_a_full_counter(None), State::NoPlace, "no stack, no place");
        assert_eq!(at_a_full_counter(Some((Owner::Nobody, true))), State::CouldStart, "a loaf stack of the seller on the counter");
        assert_eq!(at_a_full_counter(Some((Owner::Person(PersonId(u32::MAX - 1)), true))), State::NoPlace, "a stack of another owner");
        assert_eq!(at_a_full_counter(Some((Owner::Nobody, false))), State::NoPlace, "the product was consumed");
    }
}
