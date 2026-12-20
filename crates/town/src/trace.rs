//! What the pipeline did with one line, stage by stage, for the lab (docs/lingua.md#contracts-of-reading). It is in no hash
//! and decides nothing.

/// The stages, in the order a line passes them.
pub const STAGES: [&str; 8] = ["read", "construction", "message", "intention", "dialogue", "source", "plan", "text"];

/// The most entries one line keeps.
const MAX: usize = 16;

/// The stages of the last line, each with what it came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    pub stages: Vec<(&'static str, String)>,
}

impl Trace {
    /// Writes down what a stage came to; past the limit nothing is kept.
    pub fn push(&mut self, stage: &'static str, text: String) {
        debug_assert!(STAGES.contains(&stage), "{stage} is no stage");
        if self.stages.len() < MAX {
            self.stages.push((stage, text));
        }
    }
}
