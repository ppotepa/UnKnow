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
    /// Reported with the one who told it.
    Told(PersonId),
    /// Concluded; by the name of the rule.
    Inferred(&'static str),
    /// Said against what is held; by the motive.
    Lie(&'static str),
}

impl Basis {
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
            Basis::Canon(_) => "canon",
            Basis::Told(_) => "told",
            Basis::Inferred(_) => "inferred",
            Basis::Lie(_) => "lie",
        }
    }
}
