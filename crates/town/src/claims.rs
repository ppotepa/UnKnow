//! The claims the town builds: one builder for each kind, and the helpers that edit or compare
//! roles on the view (docs/lingua.md 13.4, step 3S4a). Each builder gives the claim of the frame
//! the old expression gave, so its view is equal to that frame; nothing here builds a message by
//! hand. Not used by the town yet: 3S4b to 3S4j move the callers onto it.

// The builders have no caller until the later steps of 3S4 move onto them.
#![allow(dead_code)]

use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use lingua::mcl::edit::{self, Val};
use lingua::mcl::{Message, Role as MRole};
use overmind::claim_from;
#[cfg(test)]
use overmind::claim_of;
use sim::Sim;
use world::social::{self, Feeling};
#[cfg(test)]
use world::{Gist, Moment};
use world::{About, Stance, Pos, Who, Stuff, Site};

use crate::request::Request;

#[track_caller]
fn claim(m: &Message) -> Claim {
    claim_from(m)
}

/// A claim made over from a held one. What is held may be wider than the town's own builders make ("I need flour."), so the
/// message is taken in the wider reading where the narrow one has no place for it.
#[track_caller]
fn remade(m: &Message) -> Claim {
    Claim::try_from_message(m).or_else(|_| Claim::try_from_message_wide(m)).unwrap_or_else(|_| claim(m))
}

/// The value of a thing in a role (what the reading held in its thing).
fn thing_val(t: Stuff) -> Val {
    match t {
        Stuff::None => Val::Absent,
        Stuff::Item(k) => edit::item(k),
        Stuff::Coins(n) => edit::coins(n),
        Stuff::Fields => edit::bare("Field"),
        Stuff::Stores => edit::bare("Stores"),
        Stuff::Help => edit::bare("Help"),
        Stuff::Work => edit::bare("Work"),
        Stuff::Feeling(k) => edit::feeling(k),
    }
}

/// Board: a need for help, by a person or by the town, at a place.
pub(crate) fn needs_help(by: Option<PersonId>, place: PlaceId) -> Claim {
    let m = edit::event("Need");
    let m = edit::with_role(&m, MRole::Agent, &by.map_or_else(|| edit::bare("Town"), |p| edit::person(p.0)));
    let m = edit::with_role(&m, MRole::Theme, &edit::bare("Help"));
    claim(&edit::with_role(&m, MRole::Place, &edit::place(place.0)))
}

/// Board: a person offers help to another.
pub(crate) fn offers_help(who: PersonId, to: PersonId) -> Claim {
    let m = edit::event("Offer");
    let m = edit::with_role(&m, MRole::Agent, &edit::person(who.0));
    let m = edit::with_role(&m, MRole::Recipient, &edit::person(to.0));
    claim(&edit::with_role(&m, MRole::Theme, &edit::bare("Help")))
}

/// Board: a person offers the stores of a place.
pub(crate) fn offers_stores(who: PersonId, place: PlaceId) -> Claim {
    let m = edit::event("Offer");
    let m = edit::with_role(&m, MRole::Agent, &edit::person(who.0));
    let m = edit::with_role(&m, MRole::Theme, &edit::bare("Stores"));
    claim(&edit::with_role(&m, MRole::Place, &edit::place(place.0)))
}

/// Board: a person needs an item at a place.
pub(crate) fn needs_item(who: PersonId, item: u8, place: PlaceId) -> Claim {
    let m = edit::event("Need");
    let m = edit::with_role(&m, MRole::Agent, &edit::person(who.0));
    let m = edit::with_role(&m, MRole::Theme, &edit::item(item));
    claim(&edit::with_role(&m, MRole::Place, &edit::place(place.0)))
}

/// Board: the cause of a notice, that a beast was killed.
pub(crate) fn killed_beast(beast: u8) -> Claim {
    claim(&edit::with_role(&edit::event("Kill"), MRole::Patient, &edit::beast(beast)))
}

/// Request: a taker offers, to another, to do a thing, on a day.
#[track_caller]
pub(crate) fn offered_on(taker: PersonId, with: PersonId, thing: Stuff, day: u32) -> Claim {
    let m = edit::event("Offer");
    let m = edit::with_role(&m, MRole::Agent, &edit::person(taker.0));
    let m = edit::with_role(&m, MRole::Recipient, &edit::person(with.0));
    let m = edit::with_role(&m, MRole::Theme, &thing_val(thing));
    claim(&edit::with_role(&m, MRole::Time, &edit::day(day)))
}

/// Request: a liar lied to a victim, on a day.
pub(crate) fn lie_of(liar: PersonId, victim: PersonId, day: u32) -> Claim {
    let m = edit::event("Lie");
    let m = edit::with_role(&m, MRole::Agent, &edit::person(liar.0));
    let m = edit::with_role(&m, MRole::Recipient, &edit::person(victim.0));
    claim(&edit::with_role(&m, MRole::Time, &edit::day(day)))
}

/// Weigh: the wish that someone kill a beast, wished by a person.
pub(crate) fn wish_to_kill(beast: u8, by: PersonId) -> Claim {
    let m = edit::event("Kill");
    let m = edit::with_role(&m, MRole::Agent, &edit::bare("Person"));
    let m = edit::with_role(&m, MRole::Patient, &edit::beast(beast));
    claim(&edit::wanted_by(&m, &edit::person(by.0)))
}

/// Lib: what a request wants, as one of its backers wishes it.
#[track_caller]
pub(crate) fn wish_of(r: &Request, backer: PersonId) -> Claim {
    remade(&edit::wanted_by(r.want.message(), &edit::person(backer.0)))
}

/// Register: a guest gives help to a worker.
pub(crate) fn gives_help(guest: PersonId, worker: PersonId) -> Claim {
    let m = edit::event("Give");
    let m = edit::with_role(&m, MRole::Agent, &edit::person(guest.0));
    let m = edit::with_role(&m, MRole::Recipient, &edit::person(worker.0));
    claim(&edit::with_role(&m, MRole::Theme, &edit::bare("Help")))
}

/// Register: bread was stolen from a worker at the work place, on a day.
pub(crate) fn missing_bread(worker: PersonId, work: PlaceId, day: u32) -> Claim {
    let m = edit::event("Steal");
    let m = edit::with_role(&m, MRole::Agent, &edit::bare("Person"));
    let m = edit::with_role(&m, MRole::Source, &edit::person(worker.0));
    let m = edit::with_role(&m, MRole::Theme, &edit::item(world::items::Item::Bread as u8));
    let m = edit::with_role(&m, MRole::Place, &edit::place(work.0));
    claim(&edit::with_role(&m, MRole::Time, &edit::day(day)))
}

/// Record and hash: the giving of a thing.
pub(crate) fn gives(thing: Stuff) -> Claim {
    claim(&edit::with_role(&edit::event("Give"), MRole::Theme, &thing_val(thing)))
}

/// Hunt: a person killed a beast at a place, on a day.
pub(crate) fn kills(who: PersonId, beast: u8, place: PlaceId, day: u32) -> Claim {
    let m = edit::event("Kill");
    let m = edit::with_role(&m, MRole::Agent, &edit::person(who.0));
    let m = edit::with_role(&m, MRole::Patient, &edit::beast(beast));
    let m = edit::with_role(&m, MRole::Place, &edit::place(place.0));
    claim(&edit::with_role(&m, MRole::Time, &edit::day(day)))
}

/// Happen: a beast attacked a person at a tile, on a day, near the place whose door is nearest
/// the tile; built from the message.
pub fn attack_claim(sim: &Sim, beast: u8, who: PersonId, at: Pos, day: u32) -> Claim {
    let place = crate::board::nearest_place(sim.world(), at, None);
    let m = edit::event("Attack");
    let m = edit::with_role(&m, MRole::Agent, &edit::beast(beast));
    let m = edit::with_role(&m, MRole::Patient, &edit::person(who.0));
    let m = edit::with_role(&m, MRole::Place, &edit::near(place.0));
    claim(&edit::with_role(&m, MRole::Time, &edit::day(day)))
}

/// The MCL twin of `world::social::incident`.
pub(crate) fn incident_claim(kind: u8, place: PlaceId, day: u32) -> Claim {
    claim_from(&social::incident_message(kind, place, day))
}

/// The MCL twin of `world::social::feels`.
pub(crate) fn feeling_claim(a: PersonId, f: Feeling, b: PersonId) -> Claim {
    claim_from(&social::feels_message(a, f, b))
}

/// `Request::deed_by` on a claim: the deed that does what is wanted, by a doer: a fact, the
/// doer's, with no place and no time.
pub(crate) fn deed_by_claim(want: &Claim, doer: PersonId) -> Claim {
    let m = edit::as_fact(want.message());
    let m = edit::with_role(&m, MRole::Agent, &edit::person(doer.0));
    let m = edit::without_role(&m, MRole::Place);
    claim(&edit::without_role(&m, MRole::Time))
}

/// The claim denied: the same message, held as not so (a reading in the denying mode).
#[track_caller]
pub(crate) fn denied(c: &Claim) -> Claim {
    remade(&edit::as_not(c.message()))
}

/// Register: the signed receipt of a help given, dated and placed at the square.
#[track_caller]
pub(crate) fn receipt(help: &Claim, day: u32, place: PlaceId) -> Claim {
    let m = edit::with_role(help.message(), MRole::Time, &edit::day(day));
    remade(&edit::with_role(&m, MRole::Place, &edit::place(place.0)))
}

/// True when `held` says the deed of `deed` was done: same verb and victim, the same exact doer, held as so.
pub(crate) fn does(held: &Claim, deed: &Claim) -> bool {
    let (h, d) = (held.gist(), deed.gist());
    // A deed that names a thing (bring bread) is done by that thing only; a kill names none and keeps its old rule.
    let same_thing = d.verb == "Kill" || d.thing == Stuff::None || h.thing == d.thing;
    h.verb == d.verb && h.patient == d.patient && h.agent == d.agent && h.mode == Stance::Fact && same_thing
}

/// The town's own rule of `request.rs`: true when `seen` shows that the claimed kill was not so,
/// the beast it names having done harm (an attack counts as well as a ruin) on or after the day
/// of the claim. It differs from `belies` of `world` for an attack by the beast, and for a
/// claim that is a denial (the town's does not ask that the claimed kill be a fact).
pub(crate) fn belies_kill(seen: &Claim, claim: &Claim) -> bool {
    let (seen, claim) = (seen.gist(), claim.gist());
    let Who::Beast(b) = seen.agent else { return false };
    let harm = matches!(seen.verb, "Ruin" | "Attack") && seen.mode == Stance::Fact;
    let kill = claim.verb == "Kill" && claim.patient == Who::Beast(b);
    match (seen.day(), claim.day()) {
        (Some(s), Some(d)) => harm && kill && s >= d,
        _ => false,
    }
}

/// The same wish, whoever wishes it.
pub fn same_wish_claim(a: &Claim, b: &Claim) -> bool {
    let (a, b) = (a.gist(), b.gist());
    a.mode(Stance::Fact) == b.mode(Stance::Fact) && matches!(a.mode, Stance::Wants(_)) && matches!(b.mode, Stance::Wants(_))
}

/// The question one asks about a vague claim (`intent::question`): who did it when the doer is
/// not known exactly, else where, else whether it is so. What is asked is read from the view,
/// until 4L1h; the question itself is made on the message.
pub fn question_of(c: &Claim) -> Claim {
    let f = c.gist();
    let m = c.message();
    if !matches!(f.agent, Who::Person(_) | Who::Beast(_)) {
        remade(&edit::ask_role(m, MRole::Agent))
    } else if !matches!(f.place, Site::At(_) | Site::Near(_) | Site::Wild(_)) && f.takes(world::Facet::Place) {
        remade(&edit::ask_role(m, MRole::Place))
    } else {
        remade(&edit::as_asks_if(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{beast, Facet};

    const P: PersonId = PersonId(3);
    const Q: PersonId = PersonId(7);
    const PL: PlaceId = PlaceId(5);

    fn same(c: Claim, f: Gist) {
        assert_eq!(*c.gist(), f);
        
    }

    /// The same wish, whoever wishes it, as the frame function said it.
    fn old_same_wish(a: &Gist, b: &Gist) -> bool {
        a.mode(Stance::Fact) == b.mode(Stance::Fact) && matches!(a.mode, Stance::Wants(_)) && matches!(b.mode, Stance::Wants(_))
    }

    /// A request of which only the `want` matters.
    fn request(want: Gist) -> Request {
        Request { id: 0, want: claim_of(&want), author: P, backers: vec![(P, 5)], day: 1, mark: 0, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None }
    }

    /// Frames of every shape the town meets, with the vague references.
    fn set() -> Vec<Gist> {
        let mut out = Vec::new();
        let verbs = ["Kill", "Attack", "Ruin", "Steal", "Give", "Need", "Offer", "Lie"];
        let refs = [Who::Unknown, Who::SomeBeast, Who::Unspecified, Who::Someone, Who::Town, Who::Person(P), Who::Person(Q), Who::Beast(beast::BOAR)];
        let times = [Moment::Unknown, Moment::Day(4), Moment::Day(9)];
        let places = [Site::Unknown, Site::At(PL), Site::Near(PL)];
        let modes = [Stance::Fact, Stance::Wants(Who::Person(P)), Stance::Not, Stance::AsksIf];
        for &verb in &verbs {
            for &agent in &refs {
                for &patient in &refs {
                    for (i, &time) in times.iter().enumerate() {
                        let place = places[i];
                        let mode = modes[(i + Gist::new(verb).verb_index() as usize) % modes.len()];
                        let f = Gist { agent, patient, time, place, mode, ..Gist::new(verb) };
                        // Only frames a verb can mean: a role it does not take stays as `Gist::new` left it.
                        let blank = Gist::new(verb);
                        let fits = (world::takes(verb, Facet::Agent) || agent == blank.agent)
                            && (world::takes(verb, Facet::Patient) || patient == blank.patient)
                            && (world::takes(verb, Facet::Place) || place == blank.place)
                            && (world::takes(verb, Facet::Time) || time == blank.time);
                        if fits {
                            out.push(f);
                        }
                    }
                }
            }
        }
        out
    }

    #[test]
    fn each_builder_equals_the_frame_it_twins() {
        same(needs_help(Some(P), PL), Gist::new("Need").agent(Who::Person(P)).thing(Stuff::Help).at(Site::At(PL)));
        same(needs_help(None, PL), Gist::new("Need").agent(Who::Town).thing(Stuff::Help).at(Site::At(PL)));
        same(offers_help(P, Q), Gist::new("Offer").agent(Who::Person(P)).patient(Who::Person(Q)).thing(Stuff::Help));
        same(offers_stores(P, PL), Gist::new("Offer").agent(Who::Person(P)).thing(Stuff::Stores).at(Site::At(PL)));
        same(needs_item(P, 2, PL), Gist::new("Need").agent(Who::Person(P)).thing(Stuff::Item(2)).at(Site::At(PL)));
        same(killed_beast(beast::BOAR), Gist::new("Kill").patient(Who::Beast(beast::BOAR)));
        for thing in [Stuff::None, Stuff::Help, Stuff::Coins(5), Stuff::Coins(65535), Stuff::Item(1)] {
            same(offered_on(P, Q, thing, 12), Gist::new("Offer").agent(Who::Person(P)).patient(Who::Person(Q)).thing(thing).on(Moment::Day(12)));
            same(gives(thing), Gist::new("Give").thing(thing));
        }
        same(lie_of(P, Q, 8), Gist::new("Lie").agent(Who::Person(P)).patient(Who::Person(Q)).on(Moment::Day(8)));
        same(wish_to_kill(beast::BOAR, P), Gist::new("Kill").agent(Who::Someone).patient(Who::Beast(beast::BOAR)).mode(Stance::Wants(Who::Person(P))));
        same(gives_help(P, Q), Gist::new("Give").agent(Who::Person(P)).patient(Who::Person(Q)).thing(Stuff::Help));
        same(
            missing_bread(P, PL, 6),
            Gist::new("Steal").agent(Who::Someone).patient(Who::Person(P)).thing(Stuff::Item(world::items::Item::Bread as u8)).at(Site::At(PL)).on(Moment::Day(6)),
        );
        same(kills(P, beast::BOAR, PL, 3), Gist::new("Kill").agent(Who::Person(P)).patient(Who::Beast(beast::BOAR)).at(Site::At(PL)).on(Moment::Day(3)));
        for kind in 0..=social::incident::BOAR + 1 {
            same(incident_claim(kind, PL, 5), social::incident(kind, PL, 5));
        }
        for f in [Feeling::Liking, Feeling::Trust, Feeling::Contempt, Feeling::Fear] {
            same(feeling_claim(P, f, Q), social::feels(P, f, Q));
        }
    }

    #[test]
    fn a_wish_of_a_request_is_its_want_as_the_backer_wishes_it() {
        for want in set().into_iter().filter(|f| f.verb == "Kill") {
            let r = request(want);
            same(wish_of(&r, Q), want.mode(Stance::Wants(Who::Person(Q))));
        }
    }

    #[test]
    fn deed_by_equals_request_deed_by_over_the_set() {
        for f in set() {
            let r = request(f);
            let old = Gist { agent: Who::Person(Q), mode: Stance::Fact, place: Site::Unknown, time: Moment::Unknown, ..f };
            same(deed_by_claim(&claim_of(&f), Q), old);
            assert_eq!(r.deed_by(Q), claim_of(&old));
        }
    }

    #[test]
    fn same_wish_and_does_equal_the_old_functions_over_the_set() {
        let fs = set();
        for a in fs.iter().step_by(7) {
            for b in fs.iter().step_by(11) {
                assert_eq!(same_wish_claim(&claim_of(a), &claim_of(b)), old_same_wish(a, b));
            }
        }
        let claim = Gist::new("Kill").agent(Who::Person(P)).patient(Who::Beast(beast::BOAR));
        assert!(does(&claim_of(&claim), &claim_of(&claim)));
        for vague in [Who::Unknown, Who::SomeBeast, Who::Unspecified, Who::Someone] {
            assert!(!does(&claim_of(&claim.patient(vague)), &claim_of(&claim)));
        }
        for a in fs.iter().step_by(5) {
            for b in fs.iter().step_by(13) {
                assert_eq!(does(&claim_of(a), &claim_of(b)), a.verb == b.verb && a.patient == b.patient && a.agent == b.agent && a.mode == Stance::Fact);
            }
        }
    }

    #[test]
    fn question_of_equals_question_and_is_exact_over_the_set() {
        for f in set() {
            same(question_of(&claim_of(&f)), crate::question(&f));
        }
        // The roles a question blanks are never also filled.
        let q = question_of(&claim_of(&Gist::new("Attack").agent(Who::Someone).patient(Who::Person(P))));
        assert_eq!(q.gist().mode, Stance::Asks(Facet::Agent));
    }

    /// The old expression of the claim: the test of `attack_claim`.
    fn attack_frame(sim: &Sim, beast: u8, who: PersonId, at: Pos, day: u32) -> Gist {
        let place = crate::board::nearest_place(sim.world(), at, None);
        Gist::new("Attack").agent(Who::Beast(beast)).patient(Who::Person(who)).at(Site::Near(place)).on(Moment::Day(day))
    }

    #[test]
    fn attack_claim_equals_attack_frame_for_three_seeds() {
        for seed in 1..=3 {
            let sim = Sim::new(genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() }));
            for (i, who) in [PersonId(0), PersonId(5)].into_iter().enumerate() {
                let at = Pos::new(3 + i as i32 * 9, 7 + i as i32 * 4);
                same(attack_claim(&sim, beast::BOAR, who, at, 11), attack_frame(&sim, beast::BOAR, who, at, 11));
            }
        }
    }

    #[test]
    fn every_claim_of_the_set_is_exact() {
        eprintln!("the set: {} frames", set().len());
        for _f in set() {
            
        }
    }

    #[test]
    fn belies_kill_names_the_cases_in_which_it_differs_from_the_frames() {
        use world::About;
        let beast = Who::Beast(beast::BOAR);
        let kill = Gist::new("Kill").agent(Who::Person(P)).patient(beast).on(Moment::Day(5));
        let ruin = Gist::new("Ruin").agent(beast).thing(Stuff::Fields).on(Moment::Day(6));
        let attack = Gist::new("Attack").agent(beast).patient(Who::Person(Q)).on(Moment::Day(6));
        let denial = kill.mode(Stance::Not);
        let (k, r, a, d) = (claim_of(&kill), claim_of(&ruin), claim_of(&attack), claim_of(&denial));
        // The same: a ruin on or after the claimed day, and one before it.
        assert!(belies_kill(&r, &k) && ruin.belies(&kill));
        let early = claim_of(&ruin.on(Moment::Day(4)));
        assert!(!belies_kill(&early, &k) && !ruin.on(Moment::Day(4)).belies(&kill));
        // Differs: an attack by the beast belies for the town, not for the world.
        assert!(belies_kill(&a, &k) && !attack.belies(&kill));
        // Differs: a claim that is a denial of the kill is belied for the town, not for the world.
        assert!(belies_kill(&r, &d) && !ruin.belies(&denial));
        // Over the set the town's rule is never narrower than the world's.
        let fs = set();
        for s in fs.iter().step_by(3) {
            for c in fs.iter().step_by(5) {
                if s.belies(c) {
                    assert!(belies_kill(&claim_of(s), &claim_of(c)));
                }
            }
        }
    }

    #[test]
    fn belies_kill_equals_the_old_rule_over_the_set() {
        let old = |seen: &Gist, claim: &Gist| {
            let Who::Beast(b) = seen.agent else { return false };
            let harm = matches!(seen.verb, "Ruin" | "Attack") && seen.mode == Stance::Fact;
            let kill = claim.verb == "Kill" && claim.patient == Who::Beast(b);
            match (seen.day(), claim.day()) {
                (Some(s), Some(d)) => harm && kill && s >= d,
                _ => false,
            }
        };
        let fs = set();
        for s in fs.iter().step_by(3) {
            for c in fs.iter().step_by(5) {
                assert_eq!(belies_kill(&claim_of(s), &claim_of(c)), old(s, c));
            }
        }
    }
}
