//! What `app-game` reads off a claim (docs/lingua.md 13.5, step 3G1a). Each reader looks at the
//! claim's view once and builds nothing: the view is read, the message is changed. A rule of the
//! game over verbs, modes and roles lives here and nowhere else in `app-game` (apart from the two
//! files `app-headless` shares, which cannot name this module).

// The readers have no caller until the later steps of 3G1 move onto them.
#![allow(dead_code)]

use kernel::PersonId;
use know::claim::Claim;
use world::{About, Mode, Ref, Verb};

/// The people a claim is about: its agent, its patient and the one who wants it.
pub(crate) fn persons_of(c: &Claim) -> Vec<PersonId> {
    let f = c.view();
    let mut refs = vec![f.agent, f.patient];
    if let Mode::Wants(r) = f.mode {
        refs.push(r);
    }
    refs.into_iter().filter_map(|r| if let Ref::Person(p) = r { Some(p) } else { None }).collect()
}

/// How loud a deed is when overheard: 1 for a warning, -1 for a confidence, 0 otherwise.
pub(crate) fn loudness(c: &Claim) -> i32 {
    match c.view().verb {
        Verb::Attack | Verb::Kill | Verb::Flee | Verb::Fright | Verb::Ruin | Verb::Quarrel | Verb::Insult | Verb::Rescue => 1,
        Verb::Feel | Verb::Owe | Verb::Steal | Verb::Lie | Verb::BreakPromise | Verb::Trespass => -1,
        _ => 0,
    }
}

/// The person who did it, if named.
pub(crate) fn doer(c: &Claim) -> Option<PersonId> {
    c.view().doer()
}

/// The person it was done to, if named.
pub(crate) fn done_to(c: &Claim) -> Option<PersonId> {
    c.view().done_to()
}

/// The person the claim is about.
pub(crate) fn subject(c: &Claim) -> Option<PersonId> {
    c.view().subject()
}

/// A feeling of one person toward another.
pub(crate) fn is_feeling(c: &Claim) -> bool {
    c.view().is_feeling()
}

/// A deed done to someone or something, held as so.
pub(crate) fn is_deed(c: &Claim) -> bool {
    c.view().is_deed()
}

/// A debt.
pub(crate) fn owes(c: &Claim) -> bool {
    c.view().verb == Verb::Owe
}

/// A lie.
pub(crate) fn is_lie(c: &Claim) -> bool {
    c.view().verb == Verb::Lie
}

/// The mode is a wish (`Wants(_)`).
pub(crate) fn wants(c: &Claim) -> bool {
    matches!(c.view().mode, Mode::Wants(_))
}

/// A feeling of `who`: `Feel`, with `who` as the doer.
pub(crate) fn feeling_of(c: &Claim, who: PersonId) -> bool {
    let f = c.view();
    f.verb == Verb::Feel && f.doer() == Some(who)
}

/// The beast of a kill or a hunt of a beast.
pub(crate) fn hunted(c: &Claim) -> Option<u8> {
    let f = c.view();
    match (f.verb, f.patient) {
        (Verb::Kill | Verb::Hunt, Ref::Beast(b)) => Some(b),
        _ => None,
    }
}

/// True when what was seen shows a claimed kill false (`Frame::belies`, a game rule over roles).
pub(crate) fn belies(seen: &Claim, said: &Claim) -> bool {
    seen.view().belies(said.view())
}

/// The same wish, whoever wishes it: both are wishes and are the same once each is put as a fact.
/// `town`'s `same_wish_claim` is the same rule, but it is crate-private there, so the rule is
/// written here, and the test below holds it to `town::same_wish` over the set.
pub(crate) fn same_wish(a: &Claim, b: &Claim) -> bool {
    let (a, b) = (a.view(), b.view());
    a.mode(Mode::Fact) == b.mode(Mode::Fact) && matches!(a.mode, Mode::Wants(_)) && matches!(b.mode, Mode::Wants(_))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PlaceId;
    use overmind::claim_of;
    use world::social::{asks_feeling, feels, Feeling};
    use world::{beast, Frame, Role, Thing, When, Where};

    const P: PersonId = PersonId(3);
    const Q: PersonId = PersonId(7);
    const PL: PlaceId = PlaceId(5);

    /// The old function of `known.rs`, kept as the oracle.
    fn old_persons_of(f: &Frame) -> Vec<PersonId> {
        let mut refs = vec![f.agent, f.patient];
        if let Mode::Wants(r) = f.mode {
            refs.push(r);
        }
        refs.into_iter().filter_map(|r| if let Ref::Person(p) = r { Some(p) } else { None }).collect()
    }

    /// The old function of `bubbles.rs`.
    fn old_loudness(f: &Frame) -> i32 {
        match f.verb {
            Verb::Attack | Verb::Kill | Verb::Flee | Verb::Fright | Verb::Ruin | Verb::Quarrel | Verb::Insult | Verb::Rescue => 1,
            Verb::Feel | Verb::Owe | Verb::Steal | Verb::Lie | Verb::BreakPromise | Verb::Trespass => -1,
            _ => 0,
        }
    }

    /// The old match of `request.rs`'s `job_name`.
    fn old_hunted(f: &Frame) -> Option<u8> {
        match (f.verb, f.patient) {
            (Verb::Kill | Verb::Hunt, Ref::Beast(b)) => Some(b),
            _ => None,
        }
    }

    /// Frames of every shape the game meets, with the vague references.
    fn set() -> Vec<Frame> {
        let mut out = Vec::new();
        let verbs = [Verb::Kill, Verb::Hunt, Verb::Attack, Verb::Ruin, Verb::Steal, Verb::Give, Verb::Feel, Verb::Owe, Verb::Lie, Verb::Insult, Verb::Rescue, Verb::Need];
        let refs = [Ref::Unknown, Ref::SomeBeast, Ref::Someone, Ref::Town, Ref::Person(P), Ref::Person(Q), Ref::Beast(beast::BOAR)];
        let times = [When::Unknown, When::Day(4), When::Day(9)];
        let places = [Where::Unknown, Where::At(PL), Where::Near(PL)];
        let modes = [Mode::Fact, Mode::Wants(Ref::Person(P)), Mode::Wants(Ref::Person(Q)), Mode::Not, Mode::AsksIf, Mode::Asks(Role::Thing)];
        let things = [Thing::None, Thing::Help, Thing::Fields, Thing::Feeling(Feeling::Liking.code()), Thing::Coins(5)];
        for &verb in &verbs {
            for &agent in &refs {
                for &patient in &refs {
                    for (i, &time) in times.iter().enumerate() {
                        let thing = things[(i + verb as usize) % things.len()];
                        let mode = modes[(i + agent_index(agent) + verb as usize) % modes.len()];
                        let f = Frame { agent, patient, time, place: places[i], mode, thing, ..Frame::new(verb) };
                        let blank = Frame::new(verb);
                        let fits = (verb.takes(Role::Agent) || agent == blank.agent)
                            && (verb.takes(Role::Patient) || patient == blank.patient)
                            && (verb.takes(Role::Place) || f.place == blank.place)
                            && (verb.takes(Role::Time) || time == blank.time)
                            && (verb.takes(Role::Thing) || thing == blank.thing);
                        if fits {
                            out.push(f);
                        }
                    }
                }
            }
        }
        out
    }

    fn agent_index(r: Ref) -> usize {
        match r {
            Ref::Person(p) => p.0 as usize,
            _ => 1,
        }
    }

    #[test]
    fn each_reader_equals_the_frames_method_or_the_old_function() {
        let fs = set();
        assert!(fs.len() > 200, "{}", fs.len());
        for f in &fs {
            let c = claim_of(f);
            assert_eq!(persons_of(&c), old_persons_of(f), "{f:?}");
            assert_eq!(loudness(&c), old_loudness(f));
            assert_eq!(doer(&c), f.doer());
            assert_eq!(done_to(&c), f.done_to());
            assert_eq!(subject(&c), f.subject());
            assert_eq!(is_feeling(&c), f.is_feeling());
            assert_eq!(is_deed(&c), f.is_deed());
            assert_eq!(owes(&c), f.verb == Verb::Owe);
            assert_eq!(is_lie(&c), f.verb == Verb::Lie);
            assert_eq!(wants(&c), matches!(f.mode, Mode::Wants(_)));
            assert_eq!(hunted(&c), old_hunted(f));
            for who in [P, Q] {
                assert_eq!(feeling_of(&c, who), f.verb == Verb::Feel && f.doer() == Some(who));
            }
        }
    }

    #[test]
    fn belies_equals_the_frames_over_the_set() {
        let fs = set();
        for s in fs.iter().step_by(3) {
            for c in fs.iter().step_by(5) {
                let (a, b) = (claim_of(s), claim_of(c));
                assert_eq!(belies(&a, &b), s.belies(c));
            }
        }
        // And one belied kill by hand: the boar seen ruining the fields on the claimed day.
        let kill = Frame::new(Verb::Kill).agent(Ref::Person(P)).patient(Ref::Beast(beast::BOAR)).on(When::Day(5));
        let ruin = Frame::new(Verb::Ruin).agent(Ref::Beast(beast::BOAR)).thing(Thing::Fields).on(When::Day(6));
        assert!(belies(&claim_of(&ruin), &claim_of(&kill)) && ruin.belies(&kill));
        assert!(!belies(&claim_of(&kill), &claim_of(&ruin)));
    }

    /// The three tests of "a feeling of the person addressed" in `converse` and `jot`:
    /// `c.verb == Verb::Feel && c.doer() == Some(target)`.
    #[test]
    fn feeling_of_the_person_addressed_is_exact_for_asks_and_facts() {
        let ask = claim_of(&asks_feeling(P, Q));
        let fact = claim_of(&feels(P, Feeling::Trust, Q));
        for c in [&ask, &fact] {
            assert!(feeling_of(c, P) && !feeling_of(c, Q));
            assert_eq!(done_to(c), Some(Q));
        }
        assert!(!is_feeling(&ask) && is_feeling(&fact));
        // `asks_about` is exact: the question survives the claim.
        assert!(ask.exact() && fact.exact());
        assert_eq!(ask.view().mode, Mode::Asks(Role::Thing));
    }

    /// `same_wish` is `town::same_wish` over the set, and the set has wishes that are the same
    /// and wishes that are not, and a fact that is not a wish.
    #[test]
    fn same_wish_equals_the_towns_over_the_set() {
        let fs = set();
        let (mut same, mut other) = (0, 0);
        for s in fs.iter().step_by(3) {
            for c in fs.iter().step_by(5) {
                let got = same_wish(&claim_of(s), &claim_of(c));
                assert_eq!(got, town::same_wish(s, c), "{s:?} / {c:?}");
                if got { same += 1 } else { other += 1 }
            }
        }
        assert!(same > 0 && other > 0, "{same} {other}");
        let wish = Frame::new(Verb::Kill).agent(Ref::Person(P)).patient(Ref::Beast(beast::BOAR)).mode(Mode::Wants(Ref::Person(Q)));
        let fact = Frame::new(Verb::Kill).agent(Ref::Person(P)).patient(Ref::Beast(beast::BOAR));
        assert!(same_wish(&claim_of(&wish), &claim_of(&wish)) && !same_wish(&claim_of(&wish), &claim_of(&fact)));
    }
}
