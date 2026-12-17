//! The one door between the town's speech (plans and readings) and MCL (packet 6S1).
//!
//! Everything outside `lingua` that says a line or keeps what was heard reaches the message
//! through these functions and never names `adapt`. The older readers and composers' types
//! (`SpeechPlan`, `Reading`) are still what the town builds and the reader gives; packet 6L5
//! removes them and the adapters, and with them these, whose callers are the town's
//! delivery and hearing paths only. `tests::no_crate_outside_lingua_names_the_adapters` greps the
//! workspace so that a new caller cannot appear.
use super::adapt::{self, Lost};
use super::{Reading, SpeechPlan};
use crate::mcl::Message;

/// The message of what was heard: the reader's best reading as MCL.
pub fn heard(r: &Reading) -> (Message, Lost) {
    if frame_only() {
        if let Some(c) = r.utt.content.as_ref() {
            if c.frame.as_ref().and_then(|f| f.message.as_ref()).is_none() {
                // no frame message: the line has none (an empty message of its act, never the older parser's)
                let mut q = r.clone();
                q.utt.content = None;
                return adapt::reading_to_mcl(&q);
            }
        }
    }
    adapt::reading_to_mcl(r)
}

thread_local! {
    static FRAME_ONLY: std::cell::Cell<bool> = std::cell::Cell::new(std::env::var_os("UKNOWN_FRAME_ONLY").is_some());
}

/// The experiment of packet 6L7 (this thread, off by default): what was heard is the frame reader's message only,
/// and a line the frame reader gives no message is left without content. `pin_heard::frame_only_difference` counts
/// what that changes; the switch goes on for good when that is under 5 percent (6L5 then removes the older reader).
pub fn set_frame_only(on: bool) {
    FRAME_ONLY.with(|e| e.set(on));
}

/// Whether [`set_frame_only`] is on.
pub fn frame_only() -> bool {
    FRAME_ONLY.with(|e| e.get())
}

/// What the composer says of a message as the town's listener would hear it (a measure of packet 6L9: whether the
/// composer says back the message that was read).
pub fn said_back(m: &Message) -> Option<String> {
    super::frame::worded(m)
}

/// The message of a line to be said: the speaker's plan as MCL (`say`'s message).
pub fn said(plan: &SpeechPlan) -> (Message, Lost) {
    adapt::reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty })
}

/// The line of a message: what the speaker says of it in `register`, as the realizer words it
/// (the realizer entry that takes a message; the text of a native line equals the text of its plan,
/// tested in `say::tests`). None when the message stands for no plan the realizer can word.
pub fn realize_message(m: &Message, register: super::Register, cx: &super::LanguageContext, var: super::Variation, phrase: u32) -> Option<super::Realization> {
    let plan = plan_of_message(m, register)?;
    super::realize::realize_composed(&plan, cx, var, phrase)
}

/// The plan of a line the town makes from its message (a message `Say` has no words for, as a duration): the plan the
/// adapter makes of it, which tells the realizer the act, the idioms and the roles it may drop, carrying the message
/// beside it, from which the line is worded.
pub fn plan_of_message(m: &Message, register: super::Register) -> Option<super::SpeechPlan> {
    let mut plan = adapt::mcl_to_plan(m).0?;
    plan.register = register;
    if let Some(c) = plan.utt.content.as_mut() {
        let f = c.frame.get_or_insert(super::Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message: None });
        f.message = Some(Box::new(m.clone()));
    }
    Some(plan)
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

