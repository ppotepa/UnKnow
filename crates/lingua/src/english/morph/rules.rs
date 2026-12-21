//! The rules by which a regular English word takes its forms, as the constant tables `grammar::morph` interprets.
//! The tables are written by the language compiler from `languages/en/morphology/rules.ron` and the lexicon; this
//! file includes them. `MORPH` holds the letters, the word classes and the seven paradigms; `VERB_THIRD` and its
//! six siblings number the paradigms; `MORPH_EXAMPLES` lists the example of every rule (read by the tests only).

pub use generated::*;

#[allow(dead_code)]
mod generated {
    #[allow(unused_imports)]
    use grammar::morph::{Cond, Letters, Op, Rule, Tables};

    include!(concat!(env!("OUT_DIR"), "/morph_rules.rs"));
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
