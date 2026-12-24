//! What a run uses (packet 7S6): how many times each kind of intent, each act of carrying an
//! intent out, and each operation the town writes to its report was made. A measure, not state:
//! it is read by `app-headless --speech-metrics` and by nothing that decides; it is in no hash and
//! not saved.

use std::collections::BTreeMap;

use crate::report::What;
use world::About;

/// The counts, by key: `intent <word>` for an intent made, `act <Name>` for an act of carrying one
/// out, `op <Name>` for an operation written to the report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    counts: BTreeMap<String, u32>,
}

impl Usage {
    /// Counts one report event; events of other kinds are not counted here.
    pub(crate) fn count(&mut self, what: &What) {
        let key = match what {
            What::Intent { intent, .. } => format!("intent {}", intent.kind().word()),
            What::Act(act) => format!("act {}", variant(&format!("{act:?}"))),
            What::Op { op, .. } => format!("op {}", variant(&format!("{op:?}"))),
            // The deed, who it is noted of, and the doer and the one done to that its claim names.
            What::Deed { who, claim, text } => {
                let name = |p: Option<kernel::PersonId>| p.map_or("-".to_string(), |p| p.0.to_string());
                let gist = claim.as_ref().map(|c| c.gist());
                format!("deed {text}|{}|{}|{}", who.0, name(gist.and_then(|g| g.doer())), name(gist.and_then(|g| g.done_to())))
            }
            _ => return,
        };
        self.tally(key);
    }

    /// Counts a key that no report carries.
    pub(crate) fn tally(&mut self, key: String) {
        *self.counts.entry(key).or_insert(0) += 1;
    }

    /// How many times a key was counted; `0` when never.
    pub fn get(&self, key: &str) -> u32 {
        self.counts.get(key).copied().unwrap_or(0)
    }

    /// The counted keys that start with `prefix` (for example `"op "`), with their counts, in order.
    pub fn with_prefix(&self, prefix: &str) -> Vec<(String, u32)> {
        self.counts.iter().filter_map(|(k, v)| k.strip_prefix(prefix).map(|rest| (rest.to_string(), *v))).collect()
    }
}

/// The name of a variant from its `Debug` text: the word before any field or payload.
fn variant(debug: &str) -> String {
    debug.chars().take_while(|c| c.is_alphanumeric()).collect()
}

#[cfg(test)]
mod tests {
    use super::variant;

    #[test]
    fn a_variant_is_named_by_its_first_word() {
        assert_eq!(variant("Relate { from: PersonId(1) }"), "Relate");
        assert_eq!(variant("End"), "End");
        assert_eq!(variant("AskWh(Who)"), "AskWh");
    }
}
