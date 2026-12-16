//! The one door between the town's speech (plans and readings) and MCL (packet 6S1).
//!
//! Everything outside `lingua` that says a line or keeps what was heard reaches the message
//! through these four functions and never names `adapt`. The older readers and composers' types
//! (`SpeechPlan`, `Reading`) are still what the town builds and the reader gives; packet 6L5
//! removes them and the adapters, and with them these four, whose callers are the town's
//! delivery and hearing paths only. `tests::no_crate_outside_lingua_names_the_adapters` greps the
//! workspace so that a new caller cannot appear.
use super::adapt::{self, Lost};
use super::{Reading, SpeechPlan};
use crate::mcl::Message;

/// The message of what was heard: the reader's best reading as MCL.
pub fn heard(r: &Reading) -> (Message, Lost) {
    adapt::reading_to_mcl(r)
}

/// The message of a line to be said: the speaker's plan as MCL (`say`'s message).
pub fn said(plan: &SpeechPlan) -> (Message, Lost) {
    adapt::reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty })
}

/// The plan a message stands for (the register is the manner's, not the message's).
pub fn plan_of(m: &Message) -> (Option<SpeechPlan>, Lost) {
    adapt::mcl_to_plan(m)
}

/// The line of a message: what the speaker says of it in `register`, as the realizer words it
/// (the realizer entry that takes a message; the text of a native line equals the text of its plan,
/// tested in `say::tests`). None when the message stands for no plan the realizer can word.
pub fn realize_message(m: &Message, register: super::Register, cx: &super::LanguageContext, var: super::Variation, phrase: u32) -> Option<super::Realization> {
    use super::LanguageEngine;
    let mut plan = adapt::mcl_to_plan(m).0?;
    plan.register = register;
    Some(super::Engine.realize_phrased(&plan, cx, var, phrase))
}

/// Whether two plans say the same.
pub fn same(a: &SpeechPlan, b: &SpeechPlan) -> bool {
    adapt::same_plan(a, b)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut es: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        es.sort();
        for p in es {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|e| e == "rs") {
                out.push(p);
            }
        }
    }

    #[test]
    fn no_crate_outside_lingua_names_the_adapters() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = Vec::new();
        walk(&crates, &mut files);
        let lingua = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap();
        let mut found = Vec::new();
        for f in files {
            if f.canonicalize().is_ok_and(|c| c.starts_with(&lingua)) {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap_or_default();
            if text.contains("adapt::") || text.contains("english::adapt") {
                found.push(f.display().to_string());
            }
        }
        assert!(found.is_empty(), "callers of the adapters outside lingua: {found:?}");
    }
}
