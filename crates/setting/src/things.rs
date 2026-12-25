//! Loose things: the solid that shows each kind of the game, and where it lies.

use crate::{Lies, Lying};
use scenery::kinds::kind_of;
use solid::Val;
use world::things::Kind;

/// The description of the solid that shows a loose thing: as many pieces as there are, where the kind can show them.
pub(crate) fn solid_for(t: &Lying) -> Val {
    let (kind, more) = shows(t.kind);
    let mut d = Val::map();
    d.set("kind", kind).set("seed", f64::from(t.id % 9973) + 1.0);
    let mut d = d.with(&more);
    if let Some(r) = kind_of(kind).and_then(|k| k.range.iter().find(|r| r.key == "count")) {
        if more.at("count").is_null() {
            d.set("count", f64::from(t.count).clamp(r.least, r.most));
        }
    }
    d
}

/// The kind of solid that shows a kind of thing of the game, with its settings.
pub(crate) fn shows(kind: Kind) -> (&'static str, Val) {
    let mut more = Val::map();
    let solid = match kind {
        Kind::Table => "table",
        Kind::Shelf => "shelf",
        Kind::Counter => "counter",
        Kind::Barrel => "barrel",
        Kind::Chest => "chest",
        Kind::Basket => {
            more.set("fill", "empty");
            "basket"
        }
        Kind::Bowl => "bowl",
        Kind::Cup => {
            more.set("full", "empty");
            "mug"
        }
        Kind::Loaf => "loaf",
        Kind::Stew => "stew",
        Kind::Grain => "grainheap",
        Kind::Flour => {
            more.set("what", "flour").set("count", 1.0);
            "sack"
        }
        Kind::Seed => {
            more.set("what", "beans").set("neck", "open").set("count", 1.0).set("tall", 0.45);
            "sack"
        }
        Kind::Wood => "firewood",
        Kind::Plank => "planks",
        Kind::Axe => "axe",
        Kind::Saw => "saw",
        Kind::Hammer => "hammer",
        Kind::Spade => "spade",
        Kind::Notebook => {
            more.set("count", 1.0).set("thick", 0.025);
            "book"
        }
        Kind::Key => "key",
        Kind::Lamp => {
            more.set("holder", "dish");
            "candle"
        }
    };
    (solid, more)
}

/// Where a thing lies in the end when it lies in or on others: the place of the lowest, and how many are under it
/// (their numbers from the top down). `None` when it goes in a ring or lies on nothing known.
pub(crate) fn foot<'a>(all: &'a [Lying], t: &'a Lying) -> Option<(Lies, Vec<&'a Lying>)> {
    let (mut at, mut under) = (t, Vec::new());
    while let Lies::OnThing(id) = at.lies {
        at = all.iter().find(|q| q.id == id)?;
        under.push(at);
        if under.len() > 6 {
            return None;
        }
    }
    Some((at.lies, under))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_the_game_has_a_solid_and_a_pile_has_a_foot() {
        let kinds = [Kind::Table, Kind::Basket, Kind::Bowl, Kind::Cup, Kind::Loaf, Kind::Stew, Kind::Grain, Kind::Flour, Kind::Seed, Kind::Wood, Kind::Plank, Kind::Axe, Kind::Saw, Kind::Hammer, Kind::Spade, Kind::Notebook, Kind::Key, Kind::Lamp];
        for (n, kind) in kinds.into_iter().enumerate() {
            // the street still asks `scenery` by name, and must be answered the same
            let named = scenery::extra::shown_as(&format!("Kind::{kind:?}")).expect("named");
            let (solid, more) = shows(kind);
            assert_eq!((named.0, named.1.write()), (solid, more.write()), "{kind:?}");
            let found = scenery::kind_of(solid).expect("a registered kind");
            for (key, value) in more.entries() {
                let known = found.range.iter().any(|g| g.key == key && value.num().is_some_and(|n| n >= g.least && n <= g.most))
                    || found.choose.iter().any(|c| c.key == key && value.text().is_some_and(|t| c.values.contains(&t)));
                assert!(known, "{kind:?}: {solid} has no setting {key}");
            }
            let d = solid_for(&Lying { id: n as u32, kind, count: 3, lies: Lies::OnThing(0) });
            assert!(kind == Kind::Table || !d.is("kind", "table"), "{kind:?}");
            assert!(scenery::build(&d).is_some_and(|k| k.mesh.nt() > 0), "{kind:?}");
        }
        let lie = |id, lies| Lying { id, kind: Kind::Bowl, count: 1, lies };
        let tile = Lies::Tile(world::Pos::new(2, 3));
        let all = [lie(1, tile), lie(2, Lies::OnThing(1)), lie(3, Lies::OnThing(2)), lie(4, Lies::OnThing(5)), lie(5, Lies::OnThing(4))];
        let (at, under) = foot(&all, &all[2]).unwrap();
        assert_eq!((at, under.iter().map(|u| u.id).collect::<Vec<_>>()), (tile, vec![2, 1]));
        assert!(foot(&all, &all[3]).is_none());
    }
}
