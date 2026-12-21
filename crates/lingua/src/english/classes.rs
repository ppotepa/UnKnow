//! The classes of words of `languages/en/paraphrase/intents-*.ron` that the files of the world fill (docs/lingua.md 22.18).
//!
//! `@placen` and `@goods` are written there with the words most asked for. With the switch `worldgraph` on they hold as well
//! every place of the town and its country, and everything that has a price: a place or a thing added to `world/` is then asked
//! for in every wording of the file, and no list is kept by hand. The lists stay for the switch off and for the words the files
//! do not have ("church", "hay"). Only these two: the words the lexicon holds for work would add "task" and "toil" to `@job`.

use std::collections::BTreeSet;

use worldgraph::lexicon::{Form, Pos};
use worldgraph::{graph, Graph, NodeId};

/// Places nobody asks the way to: a room is asked for as a bed is, and a wall is everywhere.
const NO_WAY_TO: [&str; 2] = word_list!(CLASSES_NO_WAY_TO);

/// Whether the classes are filled (the graph of the world is on).
pub(super) fn filled() -> bool {
    super::worldread::worldgraph_enabled()
}

/// The words of a class the files of the world add, each as its words, in order; none for a class they do not fill.
pub(super) fn more(class: &str) -> Vec<Vec<String>> {
    let kept: fn(&Graph, NodeId) -> bool = match class {
        "placen" => |g, n| (g.under(n, "town_place") || g.under(n, "region")) && !NO_WAY_TO.contains(&g.node(n).name.as_str()),
        // what money is has a price of its own, and is not asked the price of
        "goods" => |g, n| g.yes(n, "coins") && !g.under(n, "coin"),
        _ => return Vec::new(),
    };
    let g = graph();
    let mut out: BTreeSet<Vec<String>> = BTreeSet::new();
    for n in (0..g.nodes.len()).map(|i| i as NodeId).filter(|&n| kept(g, n)) {
        for l in g.words.of(n).filter(|l| l.pos == Pos::Noun) {
            for w in std::iter::once(l.lemma.as_str()).chain(l.form(Form::Plural)) {
                let said = w.replace(['\'', '\u{2019}'], "").to_lowercase();
                let words: Vec<String> = said.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).map(str::to_string).collect();
                if !words.is_empty() {
                    out.insert(words);
                }
            }
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::super::{intents, set_worldgraph};
    use super::more;

    fn has(class: &str, word: &str) -> bool {
        more(class).iter().any(|w| w.join(" ") == word)
    }

    #[test]
    fn the_files_of_the_world_fill_the_places_and_the_goods() {
        for w in ["tannery", "mill", "river", "inn"] {
            assert!(has("placen", w), "{w}");
        }
        for w in ["lantern", "bread", "swords"] {
            assert!(has("goods", w), "{w}");
        }
        assert!(!has("placen", "wall") && !has("placen", "room") && !has("placen", "bread"));
        assert!(!has("goods", "coin") && !has("goods", "coins") && !has("goods", "river"));
        assert!(more("job").is_empty());
    }

    #[test]
    fn a_place_of_the_files_is_asked_for_in_every_wording_with_the_graph_on_only() {
        let line = |text: &str| intents::canonical(text).map(|m| m.line);
        assert_eq!(line("Which way to the tannery?"), None);
        assert_eq!(line("Which way to the inn?").as_deref(), Some("Where is the inn?"));
        set_worldgraph(true);
        let (tannery, inn, lantern) = (line("Which way to the tannery?"), line("Which way to the inn?"), line("How much lantern?"));
        set_worldgraph(false);
        assert_eq!(tannery.as_deref(), Some("Where is the tannery?"));
        assert_eq!(inn.as_deref(), Some("Where is the inn?"), "a word of the list reads as before");
        assert!(lantern.is_some());
    }
}
