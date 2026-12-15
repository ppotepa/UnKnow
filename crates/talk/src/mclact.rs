//! The older talk's acts as MCL acts (docs/lingua.md 13.3, step 3S3d). The map is total over
//! `Act::ALL` and has one `None`, for `Give`, which is an operation and not an act (7.1). An act
//! names what is said; the content stays with the caller: `Vouch` asserts trust, `Gossip` reports
//! a source, and `Ask` is told by its topic. The certainty is Sure unless the row says otherwise.
use crate::Act;
use know::claim::Claim;
use lingua::mcl::{Act as Mcl, Certainty};

impl Act {
    /// The MCL act and certainty of this act; `None` for `Give`. `topic` decides `Ask` only:
    /// no topic, or a question about a role (`Asks`), is `AskWh`; a statement or `AsksIf` is `AskIf`.
    pub fn mcl(self, topic: Option<&Claim>) -> Option<(Mcl, Certainty)> {
        use Act::*;
        let sure = Certainty::Sure;
        Some(match self {
            Greet => (Mcl::Greet, sure),
            TakeLeave => (Mcl::Farewell, sure),
            Introduce => (Mcl::Introduce, sure),
            Ask => match topic {
                Some(c) if c.message().act != Mcl::AskWh => (Mcl::AskIf, sure),
                _ => (Mcl::AskWh, sure),
            },
            Tell | Vouch => (Mcl::Assert, sure),
            Confirm => (Mcl::Confirm, sure),
            Deny => (Mcl::Deny, sure),
            DontKnow => (Mcl::Assert, Certainty::DontKnow),
            Gossip => (Mcl::Report, sure),
            Warn => (Mcl::Warn, sure),
            Request => (Mcl::Request, sure),
            Offer => (Mcl::Offer, sure),
            Accept => (Mcl::Accept, sure),
            Refuse => (Mcl::Refuse, sure),
            Promise => (Mcl::Promise, sure),
            Give => return None,
            Thank => (Mcl::Thank, sure),
            Praise => (Mcl::Praise, sure),
            Tease => (Mcl::Tease, sure),
            Insult => (Mcl::Insult, sure),
            Apologise => (Mcl::Apologise, sure),
            Console => (Mcl::Comfort, sure),
            Insist => (Mcl::Insist, sure),
            Threaten => (Mcl::Threaten, sure),
            Invite => (Mcl::Invite, sure),
            AskToJoin => (Mcl::Invite, sure),
            Dismiss => (Mcl::Dismiss, sure),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{PersonId, PlaceId};
    use world::social::{asks_feeling_message, incident_message};

    /// A topic that is a statement, a yes-or-no question, or a question about a role.
    #[derive(Clone, Copy)]
    enum Kind {
        Fact,
        AsksIf,
        Asks,
    }

    fn topic(kind: Kind) -> Claim {
        let mut m = match kind {
            Kind::Asks => asks_feeling_message(PersonId(1), PersonId(2)),
            _ => incident_message(1, PlaceId(0), 3),
        };
        if let Kind::AsksIf = kind {
            m.act = Mcl::AskIf;
        }
        Claim::try_from_message(&m).unwrap()
    }

    /// The names of `Act::ALL` in order, as they stand at this commit.
    const NAMES: [&str; 28] = [
        "greet", "take leave", "introduce", "ask", "tell", "confirm", "deny",
        "say you do not know", "gossip", "warn", "vouch", "request", "offer", "accept",
        "refuse", "promise", "give", "thank", "praise", "tease", "insult", "apologise",
        "console", "insist", "threaten", "invite", "ask to join", "dismiss",
    ];

    #[test]
    fn names_and_order_of_the_acts_are_pinned() {
        let names: Vec<&str> = Act::ALL.iter().map(|a| a.name()).collect();
        assert_eq!(names, NAMES);
    }

    #[test]
    fn total_with_exactly_one_none_for_give() {
        let none: Vec<Act> = Act::ALL.iter().copied().filter(|a| a.mcl(None).is_none()).collect();
        assert_eq!(none, vec![Act::Give]);
        let topics = [None, Some(topic(Kind::Fact)), Some(topic(Kind::Asks))];
        for t in &topics {
            for a in Act::ALL {
                assert_eq!(a.mcl(t.as_ref()).is_none(), a == Act::Give, "{:?}", a);
            }
        }
    }

    #[test]
    fn every_some_act_is_an_act_of_the_legend() {
        for t in [None, Some(topic(Kind::Fact)), Some(topic(Kind::AsksIf))] {
            for a in Act::ALL {
                if let Some((m, _)) = a.mcl(t.as_ref()) {
                    assert!(Mcl::ALL.contains(&m), "{:?} maps to {:?}", a, m);
                }
            }
        }
    }

    #[test]
    fn each_row_is_as_written() {
        use Act::*;
        let sure = Certainty::Sure;
        let rows = [
            (Greet, Mcl::Greet, sure),
            (TakeLeave, Mcl::Farewell, sure),
            (Introduce, Mcl::Introduce, sure),
            (Tell, Mcl::Assert, sure),
            (Vouch, Mcl::Assert, sure),
            (DontKnow, Mcl::Assert, Certainty::DontKnow),
            (Gossip, Mcl::Report, sure),
            (Console, Mcl::Comfort, sure),
            (AskToJoin, Mcl::Invite, sure),
            (Apologise, Mcl::Apologise, sure),
            (Confirm, Mcl::Confirm, sure),
            (Deny, Mcl::Deny, sure),
            (Warn, Mcl::Warn, sure),
            (Request, Mcl::Request, sure),
            (Offer, Mcl::Offer, sure),
            (Accept, Mcl::Accept, sure),
            (Refuse, Mcl::Refuse, sure),
            (Promise, Mcl::Promise, sure),
            (Thank, Mcl::Thank, sure),
            (Praise, Mcl::Praise, sure),
            (Tease, Mcl::Tease, sure),
            (Insult, Mcl::Insult, sure),
            (Insist, Mcl::Insist, sure),
            (Threaten, Mcl::Threaten, sure),
            (Invite, Mcl::Invite, sure),
            (Dismiss, Mcl::Dismiss, sure),
        ];
        for (a, m, c) in rows {
            assert_eq!(a.mcl(None), Some((m, c)), "{:?}", a);
            assert_eq!(a.mcl(Some(&topic(Kind::Fact))), Some((m, c)), "{:?} with a topic", a);
        }
    }

    #[test]
    fn ask_is_wh_without_a_topic_or_for_a_role_and_if_otherwise() {
        let sure = Certainty::Sure;
        assert_eq!(Act::Ask.mcl(None), Some((Mcl::AskWh, sure)));
        assert_eq!(Act::Ask.mcl(Some(&topic(Kind::Asks))), Some((Mcl::AskWh, sure)));
        assert_eq!(Act::Ask.mcl(Some(&topic(Kind::Fact))), Some((Mcl::AskIf, sure)));
        assert_eq!(Act::Ask.mcl(Some(&topic(Kind::AsksIf))), Some((Mcl::AskIf, sure)));
    }
}
