//! `lingua LANG levels` and `lingua LANG features`: the words and the constructions at each learner level, and the
//! classes, features and open classes of each grammar.

use lingua_compiler::schema::{Cat, Level, Word};
use lingua_compiler::Package;

use crate::filters::{joined, row};
use crate::json;
use crate::package::views;

const LEVELS: [(Level, &str); 6] = [
    (Level::A1, "A1"),
    (Level::A2, "A2"),
    (Level::B1, "B1"),
    (Level::B2, "B2"),
    (Level::C1, "C1"),
    (Level::C2, "C2"),
];

const CATS: [(Cat, &str); 4] = [(Cat::Noun, "noun"), (Cat::Verb, "verb"), (Cat::Adj, "adj"), (Cat::Adv, "adv")];

/// `levels`: for each level, its words by category and its constructions by grammar (their effective level). The plain
/// rows are `level kind key count`; with `--json` one object keyed by level.
pub fn levels(package: &Package, as_json: bool) -> String {
    let words: Vec<&Word> = package.lexicon.iter().flat_map(|(_, part)| part.words.iter()).collect();
    let mut built: Vec<(&str, Level)> = Vec::new();
    for grammar in &package.grammars {
        for view in views(grammar) {
            if let Some((level, _)) = view.level() {
                built.push((grammar.emit.as_str(), level));
            }
        }
    }
    let grammars: Vec<&str> = package.grammars.iter().map(|grammar| grammar.emit.as_str()).collect();
    let word_count = |level: Level, cat: Cat| words.iter().filter(|word| word.level == level && word.cat == cat).count();
    let built_count = |level: Level, emit: &str| built.iter().filter(|(name, at)| *name == emit && *at == level).count();

    if as_json {
        let mut fields: Vec<(&str, String)> = Vec::new();
        for (level, name) in LEVELS {
            let cats: Vec<(&str, String)> =
                CATS.iter().map(|(cat, cat_name)| (*cat_name, word_count(level, *cat).to_string())).collect();
            let counts: Vec<(&str, String)> =
                grammars.iter().map(|emit| (*emit, built_count(level, emit).to_string())).collect();
            let entry = json::object(&[("words", json::object(&cats)), ("constructions", json::object(&counts))]);
            fields.push((name, entry));
        }
        return format!("{}\n", json::object(&fields));
    }
    let mut out = String::new();
    for (level, name) in LEVELS {
        for (cat, cat_name) in CATS {
            let count = word_count(level, cat).to_string();
            out.push_str(&row(&[name.to_string(), "words".to_string(), cat_name.to_string(), count]));
        }
        for emit in &grammars {
            let count = built_count(level, emit).to_string();
            out.push_str(&row(&[name.to_string(), "constructions".to_string(), emit.to_string(), count]));
        }
    }
    out
}

/// `features`: for each grammar its classes, features and open classes, from the header of the grammar. The plain rows
/// are `grammar kind items`; with `--json` one object keyed by grammar.
pub fn features(package: &Package, as_json: bool) -> String {
    type Row<'a> = (&'a str, Vec<String>, Vec<String>, Vec<String>);
    let rows: Vec<Row> = package
        .grammars
        .iter()
        .map(|grammar| {
            let header = grammar.files.iter().find_map(|(_, file)| file.header.as_ref());
            match header {
                Some(header) => {
                    (grammar.emit.as_str(), header.classes.clone(), header.features.clone(), header.open.clone())
                }
                None => (grammar.emit.as_str(), Vec::new(), Vec::new(), Vec::new()),
            }
        })
        .collect();
    if as_json {
        let fields: Vec<(&str, String)> = rows
            .iter()
            .map(|(emit, classes, feature_names, open)| {
                let entry = json::object(&[
                    ("classes", json::strings(classes)),
                    ("features", json::strings(feature_names)),
                    ("open", json::strings(open)),
                ]);
                (*emit, entry)
            })
            .collect();
        return format!("{}\n", json::object(&fields));
    }
    let mut out = String::new();
    for (emit, classes, feature_names, open) in &rows {
        out.push_str(&row(&[emit.to_string(), "classes".to_string(), joined(classes, " ")]));
        out.push_str(&row(&[emit.to_string(), "features".to_string(), joined(feature_names, " ")]));
        out.push_str(&row(&[emit.to_string(), "open".to_string(), joined(open, " ")]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::{self, check_object};

    #[test]
    fn levels_count_words_and_constructions_at_their_effective_level() {
        let package = fixture::package("levels");
        let text = levels(&package, false);
        assert!(text.contains("A1\twords\tnoun\t1\n"));
        assert!(text.contains("A1\twords\tverb\t1\n"));
        assert!(text.contains("A1\tconstructions\tgrammar.txt\t2\n"));
        assert!(text.contains("A2\tconstructions\tgrammar.txt\t1\n"));
        assert!(text.contains("C2\twords\tadv\t0\n"));
        let object = levels(&package, true);
        check_object(&object, &["A1", "B2", "C2"]);
        assert!(object.contains("\"A1\":{\"words\":{\"noun\":1,\"verb\":1,\"adj\":0,\"adv\":0}"));
    }

    #[test]
    fn features_list_each_grammar_header() {
        let package = fixture::package("features");
        let text = features(&package, false);
        assert!(text.contains("grammar.txt\tclasses\tPRON NP END AUX\n"));
        assert!(text.contains("grammar.txt\tfeatures\tbase past\n"));
        assert!(text.contains("grammar.txt\topen\tNP\n"));
        check_object(&features(&package, true), &["grammar.txt", "classes", "features", "open"]);
    }
}
