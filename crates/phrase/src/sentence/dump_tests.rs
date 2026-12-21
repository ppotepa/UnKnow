//! Writes every verb form of the table, and the plural and the article of the nouns the lines use, one line each, to
//! the file named by `FORMS_DUMP`. Ignored by default: it is the proof that a change of the rules moves only the forms
//! it should.

use super::*;

const VERBS: [&str; 19] = [
    "Attack", "Flee", "Kill", "Steal", "Give", "Aid", "Insult", "Lie", "BreakPromise", "Trespass", "Quarrel", "Frighten", "Ruin", "Feel", "Owe", "Need",
    "Offer", "Borrow", "Live",
];

#[test]
#[ignore]
fn dump_forms() {
    let mut lines: Vec<String> = vec![];
    let mut verb = |name: String, l: Lex| {
        for (kind, form) in [("base", l.base.to_string()), ("third", l.third()), ("past", l.past()), ("part", l.part())] {
            lines.push(format!("verb\t{name}\t{kind}\t{form}"));
        }
    };
    for v in VERBS {
        for wide in [false, true] {
            verb(format!("{v}/{wide}"), lex(v, wide));
        }
    }
    for f in Feeling::ALL {
        for wide in [false, true] {
            verb(format!("{f:?}/{wide}"), feel_lex(f, wide));
        }
    }
    let mut nouns: Vec<String> = ["loaf", "knife", "bread", "pair of boots", "berry", "key", "brush", "calming draught", "man", "farmer", "hour", "umbrella", "hat", "ox"].map(String::from).into();
    nouns.extend(crate::MASS.map(String::from));
    nouns.extend(world::items::Item::ALL.iter().map(|i| i.graph_name().to_lowercase()));
    nouns.extend(world::social::trades().iter().map(|t| t.to_string()));
    nouns.extend((0..3).map(|b| world::beast::word(b).to_string()));
    nouns.extend(Feeling::ALL.iter().map(|f| f.word().to_string()));
    nouns.sort();
    nouns.dedup();
    for n in &nouns {
        lines.push(format!("noun\t{n}\tplural\t{}", crate::plural(n)));
        lines.push(format!("noun\t{n}\tarticle\t{}", article_a(n)));
    }
    lines.sort();
    std::fs::write(std::env::var("FORMS_DUMP").expect("FORMS_DUMP names the file"), lines.join("\n") + "\n").expect("write the dump");
}
