//! What a part of a reply rests on (docs/lingua.md section 22.16). A resident states only what it holds, remembers,
//! sees, knows of itself, infers by a named rule, or tells as a lie with a motive; the answer carries which.

use kernel::PersonId;

/// The ground of one part of a reply. `Unset` on a statement is an error once the switch `basis` is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Basis {
    #[default]
    Unset,
    /// A greeting, thanks, an acknowledgement: it states nothing.
    Formula,
    /// The name, trade, home or routine of the one who answers.
    SelfModel,
    /// The clock, the calendar, the weather, the stock in front of them; by name.
    World(&'static str),
    /// A belief, by the key of its claim.
    Held(u64),
    /// A record of the memory, by its fingerprint.
    Mem(u64),
    /// A belief about an entry of the world's canon.
    Canon(u32),
    /// A held part of a legend. None records the speaker's admission that the ending is unknown.
    Tale { legend: u32, episode: Option<u8> },
    /// Reported with the one who told it.
    Told(PersonId),
    /// Concluded; by the name of the rule.
    Inferred(&'static str),
    /// Said against what is held; by the motive.
    Lie(&'static str),
}

/// Where a part's ground comes from, as a question about the source of what was said needs it ("How do you know?").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    /// Its own life: its trade, home, stock, wish, plan. It was there.
    Own,
    /// A person or a place of the town it knows: the acquaintance is the source.
    Acquaintance,
    /// What the world's kinds, the clock and the canon say: known to everyone, told by no one.
    Common,
    /// Heard around, from nobody it can name.
    Hearsay,
    /// Told by a named person.
    Teller(PersonId),
}

impl Basis {
    /// The origin of what the ground rests on. The named grounds are those the answers of the town give themselves
    /// (`resting_on`); a ground that names none of them is taken as common knowledge.
    pub fn origin(self) -> Origin {
        match self {
            Basis::Tale { episode: None, .. } => Origin::Own,
            Basis::Told(p) => Origin::Teller(p),
            Basis::SelfModel | Basis::Held(_) | Basis::Mem(_) => Origin::Own,
            Basis::World("town") | Basis::Inferred("people" | "place" | "known") => Origin::Acquaintance,
            Basis::Inferred("news" | "referral") | Basis::World("board") => Origin::Hearsay,
            Basis::World("stock" | "trade" | "routine" | "ownership" | "hours" | "ledger" | "prices" | "requests" | "request" | "offers"
                | "needs" | "works" | "deed") | Basis::Inferred("need" | "plan" | "partial" | "nothing-held" | "nothing-seen") => Origin::Own,
            _ => Origin::Common,
        }
    }

    /// Whether the part speaks as a report: it rests on what somebody told, and says so.
    pub fn is_report(self) -> bool {
        matches!(self, Basis::Told(_))
    }

    /// Whether the part names a ground a statement may rest on. `Unset` names none, and `Formula` grounds only what
    /// states nothing (a greeting, an "I don't know.").
    pub fn grounds_a_statement(self) -> bool {
        !matches!(self, Basis::Unset | Basis::Formula)
    }

    /// The word the lab, the traces and the dialogue suites use for it.
    pub fn name(self) -> &'static str {
        match self {
            Basis::Unset => "unset",
            Basis::Formula => "formula",
            Basis::SelfModel => "self",
            Basis::World(_) => "world",
            Basis::Held(_) => "held",
            Basis::Mem(_) => "mem",
            Basis::Canon(_) | Basis::Tale { episode: Some(_), .. } => "canon",
            Basis::Tale { episode: None, .. } => "inferred",
            Basis::Told(_) => "told",
            Basis::Inferred(_) => "inferred",
            Basis::Lie(_) => "lie",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One of every ground, so a new variant that is left out of a rule shows up here.
    fn every() -> [Basis; 10] {
        [
            Basis::Unset, Basis::Formula, Basis::SelfModel, Basis::World("clock"), Basis::Held(1), Basis::Mem(2),
            Basis::Canon(3), Basis::Told(PersonId(4)), Basis::Inferred("rule"), Basis::Lie("motive"),
        ]
    }

    #[test]
    fn only_a_telling_speaks_as_a_report_and_nothing_else_is_a_report() {
        let reports: Vec<Basis> = every().into_iter().filter(|b| b.is_report()).collect();
        assert_eq!(reports, [Basis::Told(PersonId(4))]);
        // An inferred or a held ground is not a report, whatever it names: "I will bring it" is no evidence that it was brought.
        assert!(!Basis::Inferred("plan").is_report() && !Basis::Held(0).is_report());
    }

    #[test]
    fn a_statement_needs_a_named_ground_and_a_greeting_or_an_unset_part_grounds_none() {
        let grounded: Vec<&str> = every().into_iter().filter(|b| b.grounds_a_statement()).map(Basis::name).collect();
        assert_eq!(grounded, ["self", "world", "held", "mem", "canon", "told", "inferred", "lie"]);
        assert!(!Basis::default().grounds_a_statement(), "the default ground is Unset and grounds nothing");
    }

    #[test]
    fn every_ground_has_its_own_name_for_the_traces() {
        let mut names: Vec<&str> = every().into_iter().map(Basis::name).collect();
        assert_eq!(names.len(), 10);
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 10, "two grounds share a name");
    }
}
