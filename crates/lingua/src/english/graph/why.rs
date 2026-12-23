//! Why the constructions that fit the words of a line give it no reading (docs/lingua.md 22.22): for looking at a line, never
//! for reading one.

use super::classes::classify;
use super::{bind, content_words, meaning, run, with_grammar, MAX_WORDS};
use crate::english::LanguageContext;

/// Each construction whose words and slots fit the line, with what became of it: its message, or why it has none. Empty
/// when none fits.
pub fn reasons(text: &str, cx: &LanguageContext) -> Vec<(String, String)> {
    let words = classify(text);
    if content_words(&words) > MAX_WORDS {
        return Vec::new();
    }
    with_grammar(|g| {
        run(g, text, &words)
            .outcome
            .parses
            .iter()
            .map(|p| {
                let c = &g.constructions()[p.construction];
                let recipe = match &*bind::recipe(c) {
                    Ok(Some(r)) => match bind::lower(r, &p.tree, &words) {
                        bind::Lowered::Meaning(m) => format!("recipe: {}", m.spell()),
                        other => format!("recipe: {other:?}"),
                    },
                    Ok(None) => "no recipe".to_string(),
                    Err(e) => format!("bad recipe: {e:?}"),
                };
                let whole = match meaning::of(g, p, &words, text, cx) {
                    Ok(meaning::Meaning::Reading(_, m)) => format!("reads {}", m.spell()),
                    Ok(meaning::Meaning::Line(line)) => format!("reads as \"{line}\""),
                    Ok(meaning::Meaning::Nothing) => "no message".to_string(),
                    Err(meaning::Fail::Unknown { token, class }) => format!("the word \"{}\" is no {class}", words[token].text),
                    Err(meaning::Fail::Needs { verb, need, .. }) => format!("\"{verb}\" needs its {need}"),
                    Err(meaning::Fail::NoMeaning) => "no meaning".to_string(),
                    Err(meaning::Fail::Conflict(all)) => {
                        format!("differ: {}", all.iter().map(|(_, m)| m.spell()).collect::<Vec<_>>().join(" // "))
                    }
                };
                (c.name.clone(), format!("{whole}; {recipe}"))
            })
            .collect()
    })
    .unwrap_or_default()
}
