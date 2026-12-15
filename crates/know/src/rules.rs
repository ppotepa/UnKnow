//! What contradicts what: the frame's own rule, the game's three rival rules beside it, and
//! what concerns a person (FOUNDATION 7.1). The rival rules read the view of a claim and
//! nothing else (docs/lingua.md 13.1, step 3S1e).

use super::*;
use crate::claim::Claim;

/// Two claims that cannot both be so: `Claim::contradicts` (the frame's rule, on the message),
/// and the game's own rules beside it, which read the views. Of one exact victim on one day,
/// two exact doers or two exact places of the same deed; two feelings of one person toward
/// another, one pleasant and one not; two different incidents at one place on one day.
pub fn contradicts_claims(a: &Claim, b: &Claim) -> bool {
    if a.contradicts(b) {
        return true;
    }
    let (a, b) = (a.view(), b.view());
    if a.mode != Mode::Fact || b.mode != Mode::Fact {
        return false;
    }
    rival_deeds(a, b) || rival_feelings(a, b) || rival_incidents(a, b)
}

/// Two frames that cannot both be so: `contradicts_claims` of their claims.
pub fn contradicts(a: &Frame, b: &Frame) -> bool {
    contradicts_claims(&Claim::from_frame(a), &Claim::from_frame(b))
}

fn rival_deeds(a: &Frame, b: &Frame) -> bool {
    let victim = a.patient.is_exact() || a.patient == Ref::Town;
    let same = a.verb == b.verb && a.is_deed() && b.is_deed() && a.patient == b.patient && victim;
    let day = a.day().is_some() && a.day() == b.day();
    let doers = matches!((a.agent, b.agent), (Ref::Person(x), Ref::Person(y)) if x != y);
    let places = matches!((a.place, b.place), (Where::At(x), Where::At(y)) if x != y);
    same && day && (doers || places)
}

/// Two feelings of one person toward another are rivals only when one is
/// pleasant (liking, trust) and the other is not (contempt, fear). Two
/// pleasant feelings, or two unpleasant ones, can both be so.
fn rival_feelings(a: &Frame, b: &Frame) -> bool {
    a.is_feeling() && b.is_feeling() && a.agent == b.agent && a.patient == b.patient && a.agent.is_exact() && a.patient.is_exact() && pleasant(a.feeling()) != pleasant(b.feeling())
}

fn pleasant(f: Option<world::Feeling>) -> bool {
    matches!(f, Some(world::Feeling::Liking | world::Feeling::Trust))
}

/// An incident names no person: a fright, a quarrel, a theft or a ruin by a beast.
fn incident_like(f: &Frame) -> bool {
    matches!(f.verb, Verb::Fright | Verb::Quarrel | Verb::Steal | Verb::Ruin) && f.doer().is_none() && f.done_to().is_none()
}

fn rival_incidents(a: &Frame, b: &Frame) -> bool {
    let here = matches!(a.place, Where::At(_)) && a.place == b.place && a.day().is_some() && a.day() == b.day();
    incident_like(a) && incident_like(b) && here && (a.verb != b.verb || a.agent != b.agent)
}


impl Minds {
    /// True when a frame names the person or one of their own as doer or done to.
    pub fn concerns(&self, who: PersonId, f: &Frame) -> bool {
        f.involves(who) || self.kin_of(who).iter().any(|&k| f.involves(k))
    }

    /// `concerns` of a claim: the same, read from the view.
    pub fn concerns_claim(&self, who: PersonId, c: &Claim) -> bool {
        self.concerns(who, c.view())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{PersonId, PlaceId};
    use world::{social, Feeling, Role, Thing};

    fn p(n: u32) -> PersonId {
        PersonId(n)
    }

    /// The old function, kept as the test oracle of 3S1e: the frame's rule, then the three
    /// rival rules on frames, exactly as `contradicts` was before claims.
    fn old(a: &Frame, b: &Frame) -> bool {
        if a.contradicts(b) {
            return true;
        }
        if a.mode != Mode::Fact || b.mode != Mode::Fact {
            return false;
        }
        rival_deeds(a, b) || rival_feelings(a, b) || rival_incidents(a, b)
    }

    /// The frames of the pairs: the verbs the rules read over three people, two places and two
    /// days, in fact and denied; then the game's own frames for deeds, feelings, incidents and
    /// questions. Sorted and without repeats.
    fn set() -> Vec<Frame> {
        let agents = [Ref::Person(p(1)), Ref::Person(p(2)), Ref::Someone];
        let patients = [Ref::Person(p(3)), Ref::Town];
        let places = [Where::Unknown, Where::At(PlaceId(4)), Where::At(PlaceId(5))];
        let times = [When::Unknown, When::Day(10), When::Day(11)];
        let verbs = [Verb::Attack, Verb::Kill, Verb::Steal, Verb::Quarrel, Verb::Fright, Verb::Ruin, Verb::Dwell, Verb::Feel];
        let mut out = Vec::new();
        for v in verbs {
            for a in agents {
                for q in patients {
                    for w in places {
                        for t in times {
                            let f = Frame::new(v).agent(a).patient(q).at(w).on(t);
                            out.push(f);
                            out.push(f.mode(Mode::Not));
                        }
                    }
                }
            }
        }
        for feeling in Feeling::ALL {
            out.push(social::feels(p(1), feeling, p(3)));
            out.push(social::feels(p(1), feeling, p(3)).mode(Mode::Not));
            out.push(social::feels(p(2), feeling, p(3)));
        }
        for code in [social::incident::FRIGHT, social::incident::QUARREL, social::incident::THEFT, social::incident::BOAR] {
            for place in [PlaceId(4), PlaceId(5)] {
                for day in [10, 11] {
                    out.push(social::incident(code, place, day));
                    out.push(social::incident(code, place, day).mode(Mode::Not));
                }
            }
        }
        let attack = Frame::new(Verb::Attack).agent(Ref::Person(p(1))).patient(Ref::Person(p(3))).at(Where::At(PlaceId(4))).on(When::Day(10));
        out.push(attack.mode(Mode::Asks(Role::Agent)));
        out.push(attack.mode(Mode::Asks(Role::Place)));
        out.push(attack.agent(Ref::Person(p(2))).mode(Mode::Asks(Role::Agent)));
        out.retain(|f| f.valid());
        out.sort();
        out.dedup();
        out
    }

    #[test]
    fn contradicts_claims_is_the_old_function_over_the_set() {
        let set = set();
        let claims: Vec<Claim> = set.iter().map(Claim::from_frame).collect();
        let (mut yes, mut rival_only) = (0usize, 0usize);
        for (i, f) in set.iter().enumerate() {
            for (j, g) in set.iter().enumerate() {
                let want = old(f, g);
                assert_eq!(contradicts_claims(&claims[i], &claims[j]), want, "{f:?} {g:?}");
                assert_eq!(contradicts(f, g), want, "{f:?} {g:?}");
                yes += usize::from(want);
                rival_only += usize::from(want && !f.contradicts(g));
            }
        }
        assert!(yes > 0 && rival_only > 0, "the set holds rival pairs the frame's rule does not see");
        println!("{} frames, {yes} contradicting pairs, {rival_only} only by a rival rule", set.len());
    }

    #[test]
    fn concerns_claim_is_concerns_over_the_set() {
        let mut m = Minds::new(4);
        m.set_kin(p(2), vec![p(1)]);
        for f in set() {
            let c = Claim::from_frame(&f);
            for who in 0..4 {
                assert_eq!(m.concerns_claim(p(who), &c), m.concerns(p(who), &f), "{who} {f:?}");
            }
        }
    }

    #[test]
    fn the_rival_cases_hold_on_claims_and_on_frames() {
        let deed = |who: u32, at: u32| social::deed(Verb::Attack, p(who), Ref::Person(p(3)), Thing::None, PlaceId(at), 10);
        let fright = social::incident(social::incident::FRIGHT, PlaceId(4), 10);
        let quarrel = social::incident(social::incident::QUARREL, PlaceId(4), 10);
        let cases: [(&str, Frame, Frame, bool, bool); 10] = [
            ("two doers of one attack on one day", deed(1, 4), deed(2, 4), true, true),
            ("two places of one deed on one day", deed(1, 4), deed(1, 5), true, true),
            ("the same deed twice", deed(1, 4), deed(1, 4), false, false),
            ("a liking and a fear of one person", social::feels(p(1), Feeling::Liking, p(3)), social::feels(p(1), Feeling::Fear, p(3)), true, true),
            ("a liking and a trust", social::feels(p(1), Feeling::Liking, p(3)), social::feels(p(1), Feeling::Trust, p(3)), false, false),
            ("a fear and a contempt", social::feels(p(1), Feeling::Fear, p(3)), social::feels(p(1), Feeling::Contempt, p(3)), false, false),
            ("a fright and a quarrel at one place on one day", fright, quarrel, true, true),
            ("a fright and a fright", fright, fright, false, false),
            ("a fright and a quarrel at two places", fright, social::incident(social::incident::QUARREL, PlaceId(5), 10), false, false),
            ("an attack and its denial", deed(1, 4), deed(1, 4).mode(Mode::Not), true, false),
        ];
        for (what, a, b, want, rival_only) in cases {
            let (ca, cb) = (Claim::from_frame(&a), Claim::from_frame(&b));
            for (x, y) in [(&a, &b), (&b, &a)] {
                assert_eq!(contradicts(x, y), want, "{what}");
                assert_eq!(old(x, y), want, "{what}: the oracle");
            }
            assert_eq!(contradicts_claims(&ca, &cb), want, "{what}");
            assert_eq!(contradicts_claims(&cb, &ca), want, "{what}, reversed");
            if rival_only {
                assert!(!a.contradicts(&b) && !ca.contradicts(&cb), "{what}: only a rival rule sees it");
            }
        }
    }
}
