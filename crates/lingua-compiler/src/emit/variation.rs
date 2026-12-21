//! `variation.rs`: the wording a speaker varies, as the constants the engine reads (docs/lingua.md 22.22).

use crate::check::idiom_sizes;
use crate::{Diag, Package};

/// The text of `variation.rs`: `GREETINGS`, `OPENERS`, `ITEM_SYNONYMS`, `SAFE_SYNONYMS` and `IDIOM_SIZES`, each list in
/// the order of the file. `IDIOM_SIZES` is worked out from the lists; `check` stops a package whose sizes differ from
/// the recorded ones, so the build never reaches this point with another size.
pub(super) fn text(p: &Package) -> Result<String, Vec<Diag>> {
    let Some((rel, w)) = &p.variation else { return Ok(String::new()) };
    let sizes = idiom_sizes(p, w).map_err(|message| vec![Diag::new(crate::diag::file_of(&p.root, rel), 1, message)])?;
    let strings = |items: &[String]| items.iter().map(|s| format!("{s:?}")).collect::<Vec<_>>().join(", ");
    let item_rows: Vec<String> = w.item_synonyms.iter().map(|r| format!("(Concept::{}, {:?}, {:?})", r.concept, r.lemma, r.word)).collect();
    let safe_rows: Vec<String> = w
        .safe_synonyms
        .iter()
        .map(|row| {
            let alts: Vec<String> = row.alternatives.iter().map(|alt| format!("{alt:?}")).collect();
            format!("({:?}, &[{}])", row.primary, alts.join(", "))
        })
        .collect();
    let sizes: Vec<String> = sizes.iter().map(usize::to_string).collect();
    Ok(format!(
        "/// The greetings a speaker may prefer, numbered from 1.\n\
         pub const GREETINGS: [&str; {}] = [{}];\n\
         /// The fillers before a statement; the first is empty.\n\
         pub const OPENERS: [&str; {}] = [{}];\n\
         /// `(concept, lemma, word)`: the second word an odd item variant says.\n\
         pub const ITEM_SYNONYMS: [(Concept, &str, &str); {}] = [{}];\n\
         /// `(primary, alternatives)`: nouns of one concept that some speakers say by one of the alternatives.\n\
         pub const SAFE_SYNONYMS: &[(&str, &[&str])] = &[{}];\n\
         /// How many wordings each place of an idiom has: opener, yes, no, thanks, farewell, hedge.\n\
         pub const IDIOM_SIZES: [u8; 6] = [{}];\n",
        w.greetings.len(),
        strings(&w.greetings),
        w.openers.len(),
        strings(&w.openers),
        item_rows.len(),
        item_rows.join(", "),
        safe_rows.join(", "),
        sizes.join(", "),
    ))
}
