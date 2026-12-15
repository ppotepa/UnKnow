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
use overmind::{claim_from, claim_of};
use sim::Sim;
use world::social::{self, Feeling};
use world::{About, Frame, Mode, Pos, Ref, Thing, Verb, When, Where};

use crate::request::Request;

fn claim(m: &Message) -> Claim {
    claim_from(m)
}

/// The value of a thing in a role (what `Frame::thing` held).
fn thing_val(t: Thing) -> Val {
    match t {
        Thing::None => Val::Absent,
        Thing::Item(k) => edit::item(k),
        Thing::Coins(n) => edit::coins(n),
        Thing::Fields => edit::bare("Field"),
        Thing::Stores => edit::bare("Stores"),
        Thing::Help => edit::bare("Help"),
        Thing::Work => edit::bare("Work"),
        Thing::Feeling(k) => edit::feeling(k),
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
pub(crate) fn offered_on(taker: PersonId, with: PersonId, thing: Thing, day: u32) -> Claim {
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
pub(crate) fn wish_of(r: &Request, backer: PersonId) -> Claim {
    if !r.want.exact() {
        return claim_of(&r.want.view().mode(Mode::Wants(Ref::Person(backer))));
    }
    claim(&edit::wanted_by(r.want.message(), &edit::person(backer.0)))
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
pub(crate) fn gives(thing: Thing) -> Claim {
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
    if !want.exact() {
        // A claim that does not hold all its frame says (13.3): the view is the claim, until 4L1h.
        let w = want.view();
        return claim_of(&Frame { agent: Ref::Person(doer), mode: Mode::Fact, place: Where::Unknown, time: When::Unknown, ..*w });
    }
    let m = edit::as_fact(want.message());
    let m = edit::with_role(&m, MRole::Agent, &edit::person(doer.0));
    let m = edit::without_role(&m, MRole::Place);
    claim(&edit::without_role(&m, MRole::Time))
}

/// The claim denied: the same message, held as not so (`Frame::mode(Mode::Not)`).
pub(crate) fn denied(c: &Claim) -> Claim {
    claim(&edit::as_not(c.message()))
}

/// Register: the signed receipt of a help given, dated and placed at the square.
pub(crate) fn receipt(help: &Claim, day: u32, place: PlaceId) -> Claim {
    let m = edit::with_role(help.message(), MRole::Time, &edit::day(day));
    claim(&edit::with_role(&m, MRole::Place, &edit::place(place.0)))
}

/// True when `held` says the deed of `deed` was done: same verb and victim, the same exact doer, held as so.
pub(crate) fn does(held: &Claim, deed: &Claim) -> bool {
    let (h, d) = (held.view(), deed.view());
    h.verb == d.verb && h.patient == d.patient && h.agent == d.agent && h.mode == Mode::Fact
}

/// The town's own rule of `request.rs`: true when `seen` shows that the claimed kill was not so,
/// the beast it names having done harm (an attack counts as well as a ruin) on or after the day
/// of the claim. It differs from `Frame::belies` of `world` for an attack by the beast, and for a
/// claim that is a denial (the town's does not ask that the claimed kill be a fact).
pub(crate) fn belies_kill(seen: &Claim, claim: &Claim) -> bool {
    let (seen, claim) = (seen.view(), claim.view());
    let Ref::Beast(b) = seen.agent else { return false };
    let harm = matches!(seen.verb, Verb::Ruin | Verb::Attack) && seen.mode == Mode::Fact;
    let kill = claim.verb == Verb::Kill && claim.patient == Ref::Beast(b);
    match (seen.day(), claim.day()) {
        (Some(s), Some(d)) => harm && kill && s >= d,
        _ => false,
    }
}

/// The same wish, whoever wishes it.
pub fn same_wish_claim(a: &Claim, b: &Claim) -> bool {
    let (a, b) = (a.view(), b.view());
    a.mode(Mode::Fact) == b.mode(Mode::Fact) && matches!(a.mode, Mode::Wants(_)) && matches!(b.mode, Mode::Wants(_))
}

/// The question one asks about a vague claim (`intent::question`): who did it when the doer is
/// not known exactly, else where, else whether it is so. What is asked is read from the view,
/// until 4L1h; the question itself is made on the message.
pub fn question_of(c: &Claim) -> Claim {
    let f = c.view();
    let m = c.message();
    if !c.exact() {
        // A claim that does not hold all its frame says (13.3): the view is the claim, until 4L1h.
        return claim_of(&crate::question(f));
    }
    if !matches!(f.agent, Ref::Person(_) | Ref::Beast(_)) {
        claim(&edit::ask_role(m, MRole::Agent))
    } else if !matches!(f.place, Where::At(_) | Where::Near(_) | Where::Wild(_)) && f.verb.takes(world::Role::Place) {
        claim(&edit::ask_role(m, MRole::Place))
    } else {
        claim(&edit::as_asks_if(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{beast, Role};

    const P: PersonId = PersonId(3);
    const Q: PersonId = PersonId(7);
    const PL: PlaceId = PlaceId(5);

    fn same(c: Claim, f: Frame) {
        assert_eq!(*c.view(), f);
        assert!(c.exact(), "{f:?}");
    }

    /// The same wish, whoever wishes it, as the frame function said it.
    fn old_same_wish(a: &Frame, b: &Frame) -> bool {
        a.mode(Mode::Fact) == b.mode(Mode::Fact) && matches!(a.mode, Mode::Wants(_)) && matches!(b.mode, Mode::Wants(_))
    }

    /// A request of which only the `want` matters.
    fn request(want: Frame) -> Request {
        Request { id: 0, want: claim_of(&want), author: P, backers: vec![(P, 5)], day: 1, mark: 0, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None }
    }

    /// Frames of every shape the town meets, with the vague references.
    fn set() -> Vec<Frame> {
        let mut out = Vec::new();
        let verbs = [Verb::Kill, Verb::Attack, Verb::Ruin, Verb::Steal, Verb::Give, Verb::Need, Verb::Offer, Verb::Lie];
        let refs = [Ref::Unknown, Ref::SomeBeast, Ref::Unspecified, Ref::Someone, Ref::Town, Ref::Person(P), Ref::Person(Q), Ref::Beast(beast::BOAR)];
        let times = [When::Unknown, When::Day(4), When::Day(9)];
        let places = [Where::Unknown, Where::At(PL), Where::Near(PL)];
        let modes = [Mode::Fact, Mode::Wants(Ref::Person(P)), Mode::Not, Mode::AsksIf];
        for &verb in &verbs {
            for &agent in &refs {
                for &patient in &refs {
                    for (i, &time) in times.iter().enumerate() {
                        let place = places[i];
                        let mode = modes[(i + verb as usize) % modes.len()];
                        let f = Frame { agent, patient, time, place, mode, ..Frame::new(verb) };
                        // Only frames a verb can mean: a role it does not take stays as `Frame::new` left it.
                        let blank = Frame::new(verb);
                        let fits = (verb.takes(Role::Agent) || agent == blank.agent)
                            && (verb.takes(Role::Patient) || patient == blank.patient)
                            && (verb.takes(Role::Place) || place == blank.place)
                            && (verb.takes(Role::Time) || time == blank.time);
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
        same(needs_help(Some(P), PL), Frame::new(Verb::Need).agent(Ref::Person(P)).thing(Thing::Help).at(Where::At(PL)));
        same(needs_help(None, PL), Frame::new(Verb::Need).agent(Ref::Town).thing(Thing::Help).at(Where::At(PL)));
        same(offers_help(P, Q), Frame::new(Verb::Offer).agent(Ref::Person(P)).patient(Ref::Person(Q)).thing(Thing::Help));
        same(offers_stores(P, PL), Frame::new(Verb::Offer).agent(Ref::Person(P)).thing(Thing::Stores).at(Where::At(PL)));
        same(needs_item(P, 2, PL), Frame::new(Verb::Need).agent(Ref::Person(P)).thing(Thing::Item(2)).at(Where::At(PL)));
        same(killed_beast(beast::BOAR), Frame::new(Verb::Kill).patient(Ref::Beast(beast::BOAR)));
        for thing in [Thing::None, Thing::Help, Thing::Coins(5), Thing::Coins(65535), Thing::Item(1)] {
            same(offered_on(P, Q, thing, 12), Frame::new(Verb::Offer).agent(Ref::Person(P)).patient(Ref::Person(Q)).thing(thing).on(When::Day(12)));
            same(gives(thing), Frame::new(Verb::Give).thing(thing));
        }
        same(lie_of(P, Q, 8), Frame::new(Verb::Lie).agent(Ref::Person(P)).patient(Ref::Person(Q)).on(When::Day(8)));
        same(wish_to_kill(beast::BOAR, P), Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Beast(beast::BOAR)).mode(Mode::Wants(Ref::Person(P))));
        same(gives_help(P, Q), Frame::new(Verb::Give).agent(Ref::Person(P)).patient(Ref::Person(Q)).thing(Thing::Help));
        same(
            missing_bread(P, PL, 6),
            Frame::new(Verb::Steal).agent(Ref::Someone).patient(Ref::Person(P)).thing(Thing::Item(world::items::Item::Bread as u8)).at(Where::At(PL)).on(When::Day(6)),
        );
        same(kills(P, beast::BOAR, PL, 3), Frame::new(Verb::Kill).agent(Ref::Person(P)).patient(Ref::Beast(beast::BOAR)).at(Where::At(PL)).on(When::Day(3)));
        for kind in 0..=social::incident::BOAR + 1 {
            same(incident_claim(kind, PL, 5), social::incident(kind, PL, 5));
        }
        for f in [Feeling::Liking, Feeling::Trust, Feeling::Contempt, Feeling::Fear] {
            same(feeling_claim(P, f, Q), social::feels(P, f, Q));
        }
    }

    #[test]
    fn a_wish_of_a_request_is_its_want_as_the_backer_wishes_it() {
        for want in set().into_iter().filter(|f| f.verb == Verb::Kill) {
            let r = request(want);
            same(wish_of(&r, Q), want.mode(Mode::Wants(Ref::Person(Q))));
        }
    }

    #[test]
    fn deed_by_equals_request_deed_by_over_the_set() {
        for f in set() {
            let r = request(f);
            let old = Frame { agent: Ref::Person(Q), mode: Mode::Fact, place: Where::Unknown, time: When::Unknown, ..f };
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
        let claim = Frame::new(Verb::Kill).agent(Ref::Person(P)).patient(Ref::Beast(beast::BOAR));
        assert!(does(&claim_of(&claim), &claim_of(&claim)));
        for vague in [Ref::Unknown, Ref::SomeBeast, Ref::Unspecified, Ref::Someone] {
            assert!(!does(&claim_of(&claim.patient(vague)), &claim_of(&claim)));
        }
        for a in fs.iter().step_by(5) {
            for b in fs.iter().step_by(13) {
                assert_eq!(does(&claim_of(a), &claim_of(b)), a.verb == b.verb && a.patient == b.patient && a.agent == b.agent && a.mode == Mode::Fact);
            }
        }
    }

    #[test]
    fn question_of_equals_question_and_is_exact_over_the_set() {
        for f in set() {
            same(question_of(&claim_of(&f)), crate::question(&f));
        }
        // The roles a question blanks are never also filled.
        let q = question_of(&claim_of(&Frame::new(Verb::Attack).agent(Ref::Someone).patient(Ref::Person(P))));
        assert_eq!(q.view().mode, Mode::Asks(Role::Agent));
    }

    /// The old expression of the claim: the test of `attack_claim`.
    fn attack_frame(sim: &Sim, beast: u8, who: PersonId, at: Pos, day: u32) -> Frame {
        let place = crate::board::nearest_place(sim.world(), at, None);
        Frame::new(Verb::Attack).agent(Ref::Beast(beast)).patient(Ref::Person(who)).at(Where::Near(place)).on(When::Day(day))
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
        for f in set() {
            assert!(claim_of(&f).exact(), "{f:?}");
        }
    }

    #[test]
    fn belies_kill_names_the_cases_in_which_it_differs_from_the_frames() {
        use world::About;
        let beast = Ref::Beast(beast::BOAR);
        let kill = Frame::new(Verb::Kill).agent(Ref::Person(P)).patient(beast).on(When::Day(5));
        let ruin = Frame::new(Verb::Ruin).agent(beast).thing(Thing::Fields).on(When::Day(6));
        let attack = Frame::new(Verb::Attack).agent(beast).patient(Ref::Person(Q)).on(When::Day(6));
        let denial = kill.mode(Mode::Not);
        let (k, r, a, d) = (claim_of(&kill), claim_of(&ruin), claim_of(&attack), claim_of(&denial));
        // The same: a ruin on or after the claimed day, and one before it.
        assert!(belies_kill(&r, &k) && ruin.belies(&kill));
        let early = claim_of(&ruin.on(When::Day(4)));
        assert!(!belies_kill(&early, &k) && !ruin.on(When::Day(4)).belies(&kill));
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
        let old = |seen: &Frame, claim: &Frame| {
            let Ref::Beast(b) = seen.agent else { return false };
            let harm = matches!(seen.verb, Verb::Ruin | Verb::Attack) && seen.mode == Mode::Fact;
            let kill = claim.verb == Verb::Kill && claim.patient == Ref::Beast(b);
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
