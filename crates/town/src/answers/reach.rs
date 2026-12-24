//! What a resident can tell of seeing, reaching and being allowed to take, for a thing or a place (packet P32a,
//! part 2).
//!
//! Evidence only. Three separate answers, each Yes, No or Unknown: in sight (`seen`), within arm's reach (`near`),
//! and permitted (`allowed`). None is derived from another: a chest in reach may belong to someone else, and an open
//! shop may be out of sight. Nothing here changes a world, a mind or a conversation. P32 wires them.
#![allow(dead_code)] // P32 wires these; until then nothing calls them.

use kernel::{PersonId, PlaceId};
use world::things::{check, reachable, At, Lot, Operation, Owner, Reason, Stand, Stock, ThingId};

use crate::handle;
use crate::sight::{storey, Storey};
use crate::speech::Ground;

/// One of the three answers. Unknown is what the engine's rules do not settle for this resident.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Answer {
    Yes,
    No,
    Unknown,
}

/// What a question is about: a thing in the town's store, or a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Target {
    Thing(ThingId),
    Place(PlaceId),
}

/// The three answers for one resident and one target.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Reach {
    pub seen: Answer,
    pub near: Answer,
    pub allowed: Answer,
    /// The level a thing is on against the asker's, when both are in one building: upstairs, downstairs, in the cellar.
    /// For a line to word.
    pub storey: Option<Storey>,
}

const UNKNOWN: Reach = Reach { seen: Answer::Unknown, near: Answer::Unknown, allowed: Answer::Unknown, storey: None };

fn yes(b: bool) -> Answer {
    if b {
        Answer::Yes
    } else {
        Answer::No
    }
}

/// Whether the resident is in sight of a thing: `handle::visible`, which runs `seen`. The root of the thing must be on
/// the resident's level of the building and in sight (`root_seen`, at any distance indoors) or outdoors within 4 tiles
/// (`SIGHT_OUTDOORS`); a thing held is seen when held by the resident, or by someone seen within 2 tiles
/// (`SIGHT_HELD`). A thing inside a closed container is not seen (`seen`, `is_closed`). A thing the store does not hold is not seen. This is the
/// rule for things; the rule for people is the witness rule (speech.rs:3188-3197), and the two sight distances differ.
fn seen_thing(me: PersonId, id: ThingId, g: &Ground, me_stand: Stand) -> Answer {
    let Some(l) = g.living else { return Answer::Unknown };
    let others: Vec<Stand> = g.stands.iter().filter(|o| o.who != me).copied().collect();
    yes(handle::visible(g.sim.world(), &l.things, &me_stand, &others).iter().any(|(t, _)| *t == id))
}

/// Whether `allowed` for a taken thing: `world::things::check` with a Take (`grip`,
/// which refuses a thing it is not held by, not reachable, not the actor's by ownership (`may_take`),
/// hidden in a closed container (`hidden_by`), or in the wrong quantity). The reach test inside
/// `grip` is set aside: the stand is placed where the thing lies, so reach cannot refuse it. A thing owned by a place
/// is takable only by one who is in that place (`may_take` reads the actor's place), so that is tested first from where
/// the resident really stands. A thing held by someone else is refused as not held by the resident (`NotYours`).
fn allowed_take(me: PersonId, id: ThingId, g: &Ground, me_stand: Stand) -> Answer {
    let Some(l) = g.living else { return Answer::Unknown };
    let Some(t) = l.things.get(id) else { return Answer::No };
    if let Owner::Place(pl) = t.owner {
        if me_stand.place != Some(pl) {
            return Answer::No;
        }
    }
    let stand = match l.things.root(id) {
        At::Held(h) if h == me => me_stand,
        At::Held(_) => return Answer::No,
        At::Floor { .. } | At::Tile(_) => handle::at_lot(&l.things, me, id),
        At::In(_) | At::On(_) => return Answer::Unknown,
    };
    let stock = Stock { things: &l.things, holds: &[] };
    match check(g.sim.world(), &stock, stand, &[], &Operation::Take(Lot::Thing(id, t.qty))) {
        Ok(()) => Answer::Yes,
        Err(Reason::OutOfReach) => Answer::Unknown,
        Err(_) => Answer::No,
    }
}

/// The reach of a place from where the resident stands. Seen: the resident is in it; inside another place the walls
/// hide it (the witness rule, speech.rs:3190-3191); from outside, no town rule settles whether a place is in sight,
/// so Unknown. Near: the resident is in it, or outdoors on its entry tile or one step from it (REACH). Allowed: no
/// town rule decides whether a resident may go into a place: the welcome rule for a home is app-game's
/// (objects.rs:117-124, which reads who is invited and who is inside, not kept in the town), so Unknown.
fn place_reach(me_stand: Stand, p: PlaceId, g: &Ground) -> Reach {
    let Some(place) = g.sim.world().places.get(p.index()) else { return UNKNOWN };
    let inside_it = me_stand.place == Some(p);
    let inside_other = me_stand.place.is_some() && !inside_it;
    let seen = if inside_it {
        Answer::Yes
    } else if inside_other {
        Answer::No
    } else {
        Answer::Unknown
    };
    let near = if inside_it {
        Answer::Yes
    } else if inside_other {
        Answer::No
    } else {
        let d = super::place::dist(me_stand.tile(), place.entry);
        yes(d <= handle::REACH)
    };
    Reach { seen, near, allowed: Answer::Unknown, storey: None }
}

/// The level of a thing against the level the asker is on, when both are in one building.
fn thing_storey(asker: PersonId, id: ThingId, g: &Ground) -> Option<Storey> {
    let things = &g.living?.things;
    things.get(id)?;
    match things.root(id) {
        At::Floor { place, level, .. } => {
            let from = g.stands.iter().find(|s| s.who == asker)?;
            (from.place == Some(place)).then(|| storey(from.level, level))
        }
        At::Held(who) => person_storey(asker, who, g),
        _ => None,
    }
}

/// The level somebody is on against the level the asker is on, when both are in one building.
pub(crate) fn person_storey(asker: PersonId, who: PersonId, g: &Ground) -> Option<Storey> {
    let stand = |p: PersonId| g.stands.iter().find(|s| s.who == p);
    let (from, to) = (stand(asker)?, stand(who)?);
    (from.place.is_some() && from.place == to.place).then(|| storey(from.level, to.level))
}

/// The three answers for `me` about a thing or a place. Each answer is read from its own rule; see the functions above
/// for the rule each one rests on. Unknown for all three when the resident has no stand, or no town is held (no
/// `Living`) for a thing.
pub(crate) fn reach(me: PersonId, asker: PersonId, target: Target, g: &Ground) -> Reach {
    let Some(me_stand) = g.stands.iter().find(|s| s.who == me).copied() else { return UNKNOWN };
    match target {
        Target::Thing(id) => Reach {
            seen: seen_thing(me, id, g, me_stand),
            near: match g.living {
                Some(l) => yes(l.things.get(id).is_some() && reachable(g.sim.world(), &l.things, &me_stand, id)),
                None => Answer::Unknown,
            },
            allowed: allowed_take(me, id, g, me_stand),
            storey: thing_storey(asker, id, g),
        },
        Target::Place(p) => place_reach(me_stand, p, g),
    }
}

/// Whether a thing is shut, only when the resident sees it: a container of the kind `openable` (a barrel or a chest)
/// with `open` false (`handle::is_closed`). Doors and gates are not answered: their state is
/// not in the town. A door's state is app-game's (`g.used.shut`, `hours_shut`, objects.rs:111-112). A gate's is the
/// world's terrain tile (`GateOpen`, objects.rs:116), which a Target does not address; the smallest change is a
/// `Target::Tile` read from the world map when seen. A place has no shut state in the town, so it is None.
pub(crate) fn shut(me: PersonId, target: Target, g: &Ground) -> Option<bool> {
    let Target::Thing(id) = target else { return None };
    let l = g.living?;
    let t = l.things.get(id)?;
    if !t.kind.info().openable {
        return None;
    }
    let me_stand = g.stands.iter().find(|s| s.who == me).copied()?;
    if seen_thing(me, id, g, me_stand) != Answer::Yes {
        return None;
    }
    Some(!t.open)
}
