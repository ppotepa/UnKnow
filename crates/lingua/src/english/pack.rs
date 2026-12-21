//! Other texts of a compiled language package for one thread (docs/lingua.md 22.22): the tool and the chat lab test an
//! edited package with them, without a rebuild. [`load`] takes the texts `lingua en compile --emit DIR` writes, by their
//! emitted names, and from then on this thread reads with them; [`unload`] gives back the texts compiled in.
//!
//! What can be loaded: the chart grammar (`grammar.txt`), the dialogue grammar with the recipes of its constructions
//! (`turns.txt`, `turns-meaning.txt`), the grammar of the family questions (`questions.txt`) and the grammar of
//! compositions (`complex.txt`). The others (`families.txt`, `peel.txt`, `intents.txt`, `intents-2.txt`, `classes.tsv`)
//! stay compiled in for now, and a name that is not one of the five is not read.
//!
//! The cost of a thread that loads nothing is what it was: each reader keeps its compiled-in grammar in a `OnceLock`
//! and looks at its thread's override first.

use super::{composition, dialogue, graph, questions};

/// From now on this thread reads with these texts of a compiled package, by their emitted names
/// (`grammar.txt`, `turns.txt` with `turns-meaning.txt`, `questions.txt`, `complex.txt`); a name left out keeps what the
/// thread had. Every text is compiled and checked before any is taken: on an error nothing changes.
/// Gives the number of constructions of each text taken, in the order above (for `turns-meaning.txt`, the number of
/// constructions that have a recipe). A name given twice reads as its last text.
pub fn load(texts: &[(&str, &str)]) -> Result<Vec<(String, usize)>, String> {
    let text = |name: &str| texts.iter().rev().find(|(n, _)| *n == name).map(|(_, t)| *t);
    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut note = |name: &str, n: usize| counts.push((name.to_owned(), n));

    let chart = match text("grammar.txt") {
        Some(t) => {
            let g = graph::prepare(t).map_err(|e| format!("grammar.txt: {e}"))?;
            note("grammar.txt", g.constructions().len());
            Some(g)
        }
        None => None,
    };
    let (turns, recipes) = (text("turns.txt"), text("turns-meaning.txt"));
    let turn = if turns.is_some() || recipes.is_some() {
        let p = dialogue::prepare(turns, recipes)?;
        if turns.is_some() {
            note("turns.txt", p.constructions());
        }
        if recipes.is_some() {
            note("turns-meaning.txt", p.recipes());
        }
        Some(p)
    } else {
        None
    };
    let family = match text("questions.txt") {
        Some(t) => {
            let g = questions::prepare(t).map_err(|e| format!("questions.txt: {e}"))?;
            note("questions.txt", g.constructions().len());
            Some(g)
        }
        None => None,
    };
    let composed = match text("complex.txt") {
        Some(t) => {
            let c = composition::prepare(t).map_err(|e| format!("complex.txt: {e}"))?;
            note("complex.txt", c.constructions());
            Some(c)
        }
        None => None,
    };

    // Everything compiled: now the thread takes it.
    if chart.is_some() {
        graph::install(chart);
    }
    if turn.is_some() {
        dialogue::install(turn);
    }
    if family.is_some() {
        questions::install(family);
    }
    if composed.is_some() {
        composition::install(composed);
    }
    Ok(counts)
}

/// Back to the texts compiled in.
pub fn unload() {
    graph::install(None);
    dialogue::install(None);
    questions::install(None);
    composition::install(None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::dialogue::TURNS_TEXT;

    const GRAMMAR: &str = include_str!(concat!(env!("OUT_DIR"), "/en/grammar.txt"));
    const RECIPES: &str = include_str!(concat!(env!("OUT_DIR"), "/en/turns-meaning.txt"));
    const QUESTIONS: &str = include_str!(concat!(env!("OUT_DIR"), "/en/questions.txt"));
    const COMPLEX: &str = include_str!(concat!(env!("OUT_DIR"), "/en/complex.txt"));

    /// Three lines of the dialogue grammar and one family question, as this thread reads them now: the construction, the
    /// form and the message of every candidate, and the messages of the question.
    fn readings() -> Vec<String> {
        let mut out = Vec::new();
        for line in ["What was your answer?", "Let's trade.", "Why not?"] {
            for (c, m) in dialogue::meant(line) {
                out.push(format!("{line} | {} | {:?} | {:?}", c.name(), c.form, m.map(|m| m.spell())));
            }
        }
        for said in questions::read("Is the chest open?") {
            out.push(format!("Is the chest open? | {} | {:?}", said.message.spell(), said.unsaid));
        }
        out
    }

    /// The names of the constructions that read a line of the dialogue grammar, and whether the first has a message.
    fn constructions_of(line: &str) -> Vec<(String, bool)> {
        dialogue::meant(line).into_iter().map(|(c, m)| (c.name().to_owned(), m.is_some())).collect()
    }

    #[test]
    fn loading_the_compiled_in_texts_again_changes_no_reading() {
        let before = readings();
        assert!(["What was your answer?", "Let's trade.", "Why not?"].iter().all(|l| before.iter().any(|r| r.starts_with(l))), "{before:?}");
        let turns = TURNS_TEXT.concat();
        let counts = load(&[
            ("grammar.txt", GRAMMAR),
            ("turns.txt", &turns),
            ("turns-meaning.txt", RECIPES),
            ("questions.txt", QUESTIONS),
            ("complex.txt", COMPLEX),
        ])
        .expect("the compiled-in texts load");
        let names: Vec<&str> = counts.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["grammar.txt", "turns.txt", "turns-meaning.txt", "questions.txt", "complex.txt"]);
        assert!(counts.iter().all(|(_, n)| *n > 0), "{counts:?}");
        assert_eq!(readings(), before);
        unload();
        assert_eq!(readings(), before);
    }

    #[test]
    fn a_dialogue_text_with_one_construction_more_reads_its_example_until_unload() {
        let line = "What was my answer?";
        assert!(!constructions_of(line).iter().any(|(n, _)| n == "answer-mine"));
        let mut turns = TURNS_TEXT.concat();
        turns.push_str("\nconstruction answer-mine\n  seq     \"what\" \"was\" \"my\" \"answer\" END\n  means   ask-previous-answer\n  example What was my answer?\n");
        let mut recipes = RECIPES.to_owned();
        recipes.push_str("\nrecipe answer-mine\n  meaning AskWh Say t=past\n  fixed   agent = addressee\n  fixed   topic = asked\n");
        let counts = load(&[("turns.txt", &turns), ("turns-meaning.txt", &recipes)]).expect("the longer texts load");
        assert_eq!(counts.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["turns.txt", "turns-meaning.txt"]);
        assert_eq!(load(&[]).expect("nothing to load is no error"), Vec::new());
        assert!(constructions_of(line).iter().any(|(n, has_message)| n == "answer-mine" && *has_message), "{:?}", constructions_of(line));
        unload();
        assert!(!constructions_of(line).iter().any(|(n, _)| n == "answer-mine"), "{:?}", constructions_of(line));
    }

    #[test]
    fn a_text_that_does_not_compile_gives_an_error_and_changes_nothing() {
        let before = readings();
        let turns = TURNS_TEXT.concat();
        // The good texts come first; the bad one comes last, so that a load which took texts as it went would show.
        let mut longer = turns.clone();
        longer.push_str("\nconstruction answer-mine\n  seq     \"what\" \"was\" \"my\" \"answer\" END\n  means   ask-previous-answer\n  example What was my answer?\n");
        let failed = load(&[("turns.txt", &longer), ("questions.txt", QUESTIONS), ("complex.txt", "this is not a grammar\n")]);
        let why = failed.expect_err("a text that does not compile is refused");
        assert!(why.starts_with("complex.txt:"), "{why}");
        assert_eq!(readings(), before);
        assert!(!constructions_of("What was my answer?").iter().any(|(n, _)| n == "answer-mine"));
        // A recipe for a construction that does not exist is refused as well.
        let why = load(&[("turns-meaning.txt", "recipe nowhere\n  meaning Confirm graph n0 En unknown\n")]).expect_err("a recipe with no construction");
        assert!(why.starts_with("turns-meaning.txt:"), "{why}");
        assert_eq!(readings(), before);
        unload();
    }
}
