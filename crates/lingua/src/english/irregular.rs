//! Irregular words: the forms that rules do not give. The six tables are generated from the lexicon of the package
//! (typed forms of a word, see `lingua-compiler`'s `emit/irregular.rs`) and included here.

use super::morph::VForm;

include!(concat!(env!("OUT_DIR"), "/irregular.rs"));
