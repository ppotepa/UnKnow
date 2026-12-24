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
    a.contradicts(b) || a.rivals(b)
}

impl Minds {
    /// True when a claim names the person or one of their own as doer or done to.
    pub fn concerns_claim(&self, who: PersonId, c: &Claim) -> bool {
        c.involves(who) || self.kin_of(who).iter().any(|&k| c.involves(k))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::build::{deed, feels, incident};
    use golden::check;
    use kernel::{Hash64, PersonId, PlaceId};
    use world::{social, Feeling, Who, Facet, Stuff, Moment, Site};

    fn p(n: u32) -> PersonId {
        PersonId(n)
    }

    /// What one person meets from several doers on one day is several deeds: two liars are no two accounts of one lie, and
    /// two hunters of one beast killed it together. A theft and an attack keep one doer.
    #[test]
    fn deeds_many_can_do_to_one_person_on_one_day_are_no_rivals() {
        let by = |verb: &'static str, who: u32, to: Who| Claim::event(verb).agent(Who::Person(p(who))).patient(to).at(Site::At(PlaceId(4))).on(Moment::Day(10));
        for verb in ["Lie", "Insult", "Threaten", "Aid"] {
            assert!(!contradicts_claims(&by(verb, 1, Who::Person(p(3))), &by(verb, 2, Who::Person(p(3)))), "{verb}");
        }
        let boar = Who::Beast(world::beast::BOAR);
        assert!(!contradicts_claims(&by("Kill", 1, boar), &by("Kill", 2, boar)));
        for verb in ["Steal", "Attack"] {
            assert!(contradicts_claims(&by(verb, 1, Who::Person(p(3))), &by(verb, 2, Who::Person(p(3)))), "{verb}");
        }
    }

    /// The claims of the pairs: the verbs the rules read over three people, two places and two
    /// days, in fact and denied; then the game's own claims for deeds, feelings, incidents and
    /// questions. Sorted and without repeats.
    fn set() -> Vec<Claim> {
        let agents = [Who::Person(p(1)), Who::Person(p(2)), Who::Someone];
        let patients = [Who::Person(p(3)), Who::Town];
        let places = [Site::Unknown, Site::At(PlaceId(4)), Site::At(PlaceId(5))];
        let times = [Moment::Unknown, Moment::Day(10), Moment::Day(11)];
        let verbs = ["Attack", "Kill", "Steal", "Quarrel", "Frighten", "Ruin", "Live", "Feel"];
        let mut out = Vec::new();
        for v in verbs {
            for a in agents {
                for q in patients {
                    for w in places {
                        for t in times {
                            let c = Claim::event(v).agent(a).patient(q).at(w).on(t);
                            out.push(c.not());
                            out.push(c);
                        }
                    }
                }
            }
        }
        for feeling in Feeling::ALL {
            out.push(feels(p(1), feeling, p(3)));
            out.push(feels(p(1), feeling, p(3)).not());
            out.push(feels(p(2), feeling, p(3)));
        }
        for code in [social::incident::FRIGHT, social::incident::QUARREL, social::incident::THEFT, social::incident::BOAR] {
            for place in [PlaceId(4), PlaceId(5)] {
                for day in [10, 11] {
                    out.push(incident(code, place, day));
                    out.push(incident(code, place, day).not());
                }
            }
        }
        let attack = Claim::event("Attack").agent(Who::Person(p(1))).patient(Who::Person(p(3))).at(Site::At(PlaceId(4))).on(Moment::Day(10));
        out.push(attack.asks(Facet::Agent));
        out.push(attack.asks(Facet::Place));
        out.push(attack.agent(Who::Person(p(2))).asks(Facet::Agent));
        out.retain(|c| c.valid());
        out.sort();
        out.dedup();
        out
    }

    /// The rules over every pair of the set, digested: the golden `golden/know-rules-contradicts.txt`
    /// was written from the frame's own rules before claims (the frame's rule, then the three rival
    /// rules), with the set's own digest first.
    #[test]
    fn contradicts_over_the_set_is_the_golden() {
        let set = set();
        let mut sp = Hash64::new();
        for c in &set {
            sp.bytes(c.spell_view().as_bytes());
            sp.bytes(b"\n");
        }
        let (mut yes, mut rival, mut pairs) = (0usize, 0usize, 0usize);
        let mut hc = Hash64::new();
        for a in &set {
            for b in &set {
                let want = contradicts_claims(a, b);
                pairs += 1;
                yes += usize::from(want);
                rival += usize::from(want && !a.contradicts(b));
                hc.u8(u8::from(want));
            }
        }
        let text = format!("set {} {:016x}\ncontradicts {pairs} {yes} {rival} {:016x}", set.len(), sp.finish(), hc.finish());
        check("know-rules-contradicts", &text);
    }

    /// What concerns each person over the set, digested: the golden `golden/know-rules-concerns.txt`
    /// was written from the frame's `involves` and the kin of each holder, before claims.
    #[test]
    fn concerns_over_the_set_is_the_golden() {
        let set = set();
        let mut m = Minds::new(4);
        m.set_kin(p(2), vec![p(1)]);
        let (mut inv, mut hi) = (0usize, Hash64::new());
        for c in &set {
            for who in 0..4 {
                let want = c.involves(p(who)) || m.kin_of(p(who)).iter().any(|&k| c.involves(k));
                assert_eq!(m.concerns_claim(p(who), c), want, "{who} {}", c.spell_view());
                inv += usize::from(want);
                hi.u8(u8::from(want));
            }
        }
        check("know-rules-concerns", &format!("concerns {} {inv} {:016x}", set.len() * 4, hi.finish()));
    }

    #[test]
    fn the_rival_cases_hold_on_claims() {
        let deed = |who: u32, at: u32| deed("Attack", p(who), Who::Person(p(3)), Stuff::None, PlaceId(at), 10);
        let fright = incident(social::incident::FRIGHT, PlaceId(4), 10);
        let quarrel = incident(social::incident::QUARREL, PlaceId(4), 10);
        let cases: [(&str, Claim, Claim, bool, bool); 10] = [
            ("two doers of one attack on one day", deed(1, 4), deed(2, 4), true, true),
            ("two places of one deed on one day", deed(1, 4), deed(1, 5), true, true),
            ("the same deed twice", deed(1, 4), deed(1, 4), false, false),
            ("a liking and a fear of one person", feels(p(1), Feeling::Liking, p(3)), feels(p(1), Feeling::Fear, p(3)), true, true),
            ("a liking and a trust", feels(p(1), Feeling::Liking, p(3)), feels(p(1), Feeling::Trust, p(3)), false, false),
            ("a fear and a contempt", feels(p(1), Feeling::Fear, p(3)), feels(p(1), Feeling::Contempt, p(3)), false, false),
            ("a fright and a quarrel at one place on one day", fright.clone(), quarrel, true, true),
            ("a fright and a fright", fright.clone(), fright.clone(), false, false),
            ("a fright and a quarrel at two places", fright, incident(social::incident::QUARREL, PlaceId(5), 10), false, false),
            ("an attack and its denial", deed(1, 4), deed(1, 4).not(), true, false),
        ];
        for (what, a, b, want, rival_only) in cases {
            assert_eq!(contradicts_claims(&a, &b), want, "{what}");
            assert_eq!(contradicts_claims(&b, &a), want, "{what}, reversed");
            if rival_only {
                assert!(!a.contradicts(&b), "{what}: only a rival rule sees it");
            }
        }
    }
}
