//! The claims `app-game` builds: one builder for each deed and question the game makes itself,
//! and the helpers that turn a claim into what `world` still takes (docs/lingua.md 13.5, step
//! 3G1a). Each builder gives the claim of the frame the old expression gave, so its view equals
//! that frame; nothing here builds a message by hand. The later steps of 3G1 move the callers
//! onto it. `town`'s own builders are crate-private, so the one wrapper that `town` exports
//! (`attack_claim`) is called where it is needed and the rest are built here from `world::social`.

// The builders have no caller until the later steps of 3G1 move onto them.
#![allow(dead_code)]

use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::Held;
use overmind::claim_of;
use world::social::{asks_feeling, deed};
use world::{beast, Deed, Evidence, Pos, Ref, Thing, Verb};

/// Board: the player's claim of a boar hunt, at a place on a day (`Game::hunt_claim`).
pub(crate) fn boar_kill(player: PersonId, place: PlaceId, day: u32) -> Claim {
    claim_of(&deed(Verb::Kill, player, Ref::Beast(beast::BOAR), Thing::None, place, day))
}

/// Wild: a giver gives meat to a person, or to the town when `to` is `None`.
pub(crate) fn meat_given(giver: PersonId, to: Option<PersonId>, place: PlaceId, day: u32) -> Claim {
    let to = to.map_or(Ref::Town, Ref::Person);
    claim_of(&deed(Verb::Give, giver, to, Thing::Item(world::items::Item::Meat as u8), place, day))
}

/// Room: a person insults the owner of a place by going in uninvited.
pub(crate) fn insulted(who: PersonId, owner: PersonId, place: PlaceId, day: u32) -> Claim {
    claim_of(&deed(Verb::Insult, who, Ref::Person(owner), Thing::None, place, day))
}

/// Room: a host rescues a person at the tavern.
pub(crate) fn rescued(host: PersonId, who: PersonId, place: PlaceId, day: u32) -> Claim {
    claim_of(&deed(Verb::Rescue, host, Ref::Person(who), Thing::None, place, day))
}

/// Converse: the question "how does `of` feel about `whom`?".
pub(crate) fn asks_about(of: PersonId, whom: PersonId) -> Claim {
    claim_of(&asks_feeling(of, whom))
}

/// What the player learns, as a belief to give a mind: no teller, no go-between, nothing worn.
pub(crate) fn learned(c: &Claim, percent: u8, evidence: Evidence, hops: u8, now: GameTime) -> Held {
    Held { claim: c.clone(), confidence: Unit::from_percent(percent), evidence, teller: None, via: None, hops, acquired: now, worn: 0 }
}

/// The deed of a claim, done at a tile: `world`'s `Deed` takes a frame.
pub(crate) fn deed_of(c: &Claim, at: Pos) -> Deed {
    Deed { frame: *c.view(), at }
}

/// The claim of a deed's true frame.
pub(crate) fn of_deed(d: &Deed) -> Claim {
    claim_of(&d.claim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::social;
    use world::{Frame, Mode, When, Where};

    const P: PersonId = PersonId(3);
    const Q: PersonId = PersonId(7);
    const PL: PlaceId = PlaceId(5);

    fn same(c: Claim, f: Frame) {
        assert_eq!(*c.view(), f);
        assert!(c.exact(), "{f:?}");
    }

    #[test]
    fn each_builder_equals_the_frame_it_twins() {
        for day in [0, 4, 31] {
            same(boar_kill(P, PL, day), social::deed(Verb::Kill, P, Ref::Beast(beast::BOAR), Thing::None, PL, day));
            same(meat_given(P, Some(Q), PL, day), social::deed(Verb::Give, P, Ref::Person(Q), Thing::Item(world::items::Item::Meat as u8), PL, day));
            same(meat_given(P, None, PL, day), social::deed(Verb::Give, P, Ref::Town, Thing::Item(world::items::Item::Meat as u8), PL, day));
            same(insulted(P, Q, PL, day), social::deed(Verb::Insult, P, Ref::Person(Q), Thing::None, PL, day));
            same(rescued(P, Q, PL, day), social::deed(Verb::Rescue, P, Ref::Person(Q), Thing::None, PL, day));
        }
        same(asks_about(P, Q), social::asks_feeling(P, Q));
    }

    /// The builders also equal the frame written out field by field, not through `deed`.
    #[test]
    fn the_builders_equal_the_frames_written_out() {
        same(boar_kill(P, PL, 3), Frame::new(Verb::Kill).agent(Ref::Person(P)).patient(Ref::Beast(beast::BOAR)).at(Where::At(PL)).on(When::Day(3)));
        same(asks_about(P, Q), Frame::new(Verb::Feel).agent(Ref::Person(P)).patient(Ref::Person(Q)).mode(Mode::Asks(world::Role::Thing)));
    }

    #[test]
    fn learned_equals_the_old_literal_field_by_field() {
        let c = boar_kill(P, PL, 2);
        let now = GameTime(1234);
        for (percent, evidence, hops) in [(70, Evidence::Told, 1), (60, Evidence::Hearsay, 1), (90, Evidence::Witnessed, 0)] {
            let old = world::Belief { claim: *c.view(), confidence: Unit::from_percent(percent), evidence, teller: None, via: None, hops, acquired: now, worn: 0 };
            let h = learned(&c, percent, evidence, hops, now);
            assert_eq!(h.claim, c);
            assert_eq!(h.belief(), old);
            assert_eq!(Held::from(&old), h);
        }
    }

    #[test]
    fn deed_of_then_of_deed_is_the_identity() {
        for c in [boar_kill(P, PL, 2), meat_given(P, None, PL, 9), insulted(P, Q, PL, 1), rescued(Q, P, PL, 6)] {
            let d = deed_of(&c, Pos::new(4, 9));
            assert_eq!(d.frame, *c.view());
            assert_eq!(d.at, Pos::new(4, 9));
            assert_eq!(of_deed(&d), c);
            assert_eq!(of_deed(&d).view(), &d.claim());
        }
    }
}
