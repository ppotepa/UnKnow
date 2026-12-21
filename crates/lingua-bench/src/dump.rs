//! The plain-text dumps of the lexicon and of the inflection of English, for `lingua-bench --dump KIND FILE`.
//!
//! The text of each kind is made inside `lingua` (`lingua::english::dump`), which can reach the private
//! tables: `forms` (every word with its forms and how the reader reads each form back), `tables` (every
//! row of the tables and word lists) and `lookups` (what the readers give each spelling). This module
//! writes the text to the file and gives its line count and FNV-1a (64 bits).

use lingua::english::dump::{forms, lookups, tables};
#[cfg(test)]
use lingua::english::entry::ENTRIES;
use std::fs;
use std::path::Path;

/// The kinds of dump, in the order the usage lists them.
pub const DUMP_KINDS: [&str; 3] = ["forms", "tables", "lookups"];

/// The text of one dump, every line ending in a newline; `None` for a kind that is not known.
pub fn dump_text(kind: &str) -> Option<String> {
    Some(match kind {
        "forms" => forms(),
        "tables" => tables(),
        "lookups" => lookups(),
        _ => return None,
    })
}

/// Writes the dump of `kind` into `file`, and returns the line that says what was written: the kind,
/// the number of lines and the FNV-1a (64 bits) of the text in hex.
pub fn write_dump(kind: &str, file: &Path) -> Result<String, String> {
    let text = dump_text(kind).ok_or_else(|| format!("unknown dump \"{kind}\": use forms, tables or lookups"))?;
    fs::write(file, &text).map_err(|e| format!("cannot write {}: {e}", file.display()))?;
    Ok(format!("{kind}: {} lines, FNV-1a 64 {:016x}", text.lines().count(), fnv1a(&text)))
}

/// FNV-1a over the bytes of a text, 64 bits.
pub fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines_of(kind: &str) -> Vec<String> {
        dump_text(kind).expect("a known kind").lines().map(String::from).collect()
    }

    #[test]
    fn each_kind_gives_the_same_text_twice() {
        for kind in DUMP_KINDS {
            assert_eq!(dump_text(kind), dump_text(kind), "{kind}");
        }
    }

    #[test]
    fn forms_has_buy_with_bought() {
        let found = lines_of("forms").iter().any(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            f.len() == 4 && f[0] == "entries" && f[1] == "buy" && f[3].split(',').any(|x| x == "bought")
        });
        assert!(found, "no entries line of the forms dump gives buy with bought");
    }

    #[test]
    fn forms_has_a_world_word() {
        assert!(lines_of("forms").iter().any(|l| l.starts_with("world\t")), "no world word in the forms dump");
    }

    #[test]
    fn tables_has_a_line_for_each_entry() {
        let n = lines_of("tables").iter().filter(|l| l.starts_with("ENTRIES\t")).count();
        assert_eq!(n, ENTRIES.len());
    }

    #[test]
    fn tables_has_the_general_classes_and_the_concept_table() {
        let tables = lines_of("tables");
        assert!(tables.iter().any(|l| l.starts_with("GENERAL_CLASS\t")), "no general class");
        assert!(tables.iter().any(|l| l.starts_with("GENERAL_WORD\t")), "no general word");
        assert!(tables.iter().any(|l| l.starts_with("LEX\t")), "no LEX row");
    }

    #[test]
    fn lookups_has_a_line_for_buy() {
        assert!(lines_of("lookups").iter().any(|l| l.starts_with("buy\t")), "no lookup line for buy");
    }

    #[test]
    fn no_line_of_any_dump_is_empty() {
        for kind in DUMP_KINDS {
            assert!(lines_of(kind).iter().all(|l| !l.is_empty()), "an empty line in {kind}");
        }
    }

    #[test]
    fn fnv1a_has_the_published_values() {
        assert_eq!(fnv1a(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a("a"), 0xaf63_dc4c_8601_ec8c);
    }
}
