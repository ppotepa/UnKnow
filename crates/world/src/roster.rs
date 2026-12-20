//! The workplaces and home trades of a town, as the pack gives them: the `workplace` and `home`
//! lines of `world/packs/core/game.txt`, read through the tables that `worldgraph` generates.
use crate::PlaceKind;

/// The name that a `workplace` line gives to a place kind. Home and Well have names but no workplace line is
/// allowed for them (`worldgraph::tables::NON_WORK_PLACES`, which the data validator also reads).
fn kind_name(kind: PlaceKind) -> Option<&'static str> {
    match kind {
        PlaceKind::Square => Some("Square"),
        PlaceKind::Tavern => Some("Tavern"),
        PlaceKind::Store => Some("Store"),
        PlaceKind::Shrine => Some("Shrine"),
        PlaceKind::Workshop => Some("Workshop"),
        PlaceKind::Farm => Some("Farm"),
        PlaceKind::Home => Some("Home"),
        PlaceKind::Well => Some("Well"),
    }
}

/// The trades of the nth place of a kind (counted from 0): pair `nth % k` of the `k` pairs that
/// the pack gives the kind, as (first shift, later shift). `None` when the pack gives the kind
/// no workplace.
pub fn workplace(kind: PlaceKind, nth: usize) -> Option<(&'static str, &'static str)> {
    let name = kind_name(kind)?;
    if worldgraph::tables::NON_WORK_PLACES.contains(&name) {
        return None;
    }
    let &(_, pairs) = worldgraph::WORKPLACES.iter().find(|entry| entry.0 == name)?;
    if pairs.is_empty() {
        return None;
    }
    Some(pairs[nth % pairs.len()])
}

/// The home trades, in the order of the pack's `home` lines.
pub fn home_trades() -> &'static [&'static str] {
    worldgraph::HOME_TRADES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tavern_is_host_and_cook() {
        assert_eq!(workplace(PlaceKind::Tavern, 0), Some(("host", "cook")));
    }

    #[test]
    fn workshops_alternate_smith_and_carpenter() {
        assert_eq!(workplace(PlaceKind::Workshop, 0), Some(("smith", "smith")));
        assert_eq!(workplace(PlaceKind::Workshop, 1), Some(("carpenter", "carpenter")));
        assert_eq!(workplace(PlaceKind::Workshop, 2), Some(("smith", "smith")));
    }

    #[test]
    fn a_kind_without_a_workplace_line_has_none() {
        assert_eq!(workplace(PlaceKind::Home, 0), None);
        assert_eq!(workplace(PlaceKind::Well, 0), None);
    }

    #[test]
    fn the_places_nobody_works_at_are_the_ones_the_validator_refuses() {
        for kind in [PlaceKind::Home, PlaceKind::Well] {
            assert!(worldgraph::tables::NON_WORK_PLACES.contains(&kind_name(kind).unwrap()));
            assert_eq!(workplace(kind, 0), None);
        }
        for kind in [PlaceKind::Square, PlaceKind::Tavern, PlaceKind::Store, PlaceKind::Shrine, PlaceKind::Workshop, PlaceKind::Farm] {
            assert!(!worldgraph::tables::NON_WORK_PLACES.contains(&kind_name(kind).unwrap()));
            assert!(workplace(kind, 0).is_some());
        }
    }

    #[test]
    fn home_trades_are_the_five_in_the_old_order() {
        // the core's five in the old order; an add-on's homes (`home 6 = ...`) come after them
        assert!(home_trades().len() >= 5);
        assert_eq!(&home_trades()[..5], &["weaver", "potter", "tailor", "cooper", "basketmaker"]);
    }
}
