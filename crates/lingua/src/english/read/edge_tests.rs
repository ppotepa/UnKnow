//! The phrase at the edge of a line (decision 375) and the graded qualities the chart binds.

use super::*;
use crate::english::{graph, peel, LanguageContext};
use crate::mcl::{legend, Message, Node, NodeId};

/// The reader as the game runs it: the chart first, the words of talk off.
struct Game;
impl Game {
    fn on() -> Game {
        set_graph_first(true);
        peel::set_peel(true);
        Game
    }
}
impl Drop for Game {
    fn drop(&mut self) {
        set_graph_first(false);
        peel::set_peel(false);
    }
}

fn read(line: &str) -> Analysis {
    analyze(line, &LanguageContext::everything())
}

fn message(a: &Analysis) -> Message {
    crate::english::speech::heard(a.readings.first().expect("a reading")).0
}

/// The message with one more role on its root event, filled by a description of the concept.
fn with_role(mut m: Message, role: crate::mcl::Role, concept: &str, given: bool) -> Message {
    let at = NodeId(u8::try_from(m.nodes.len()).unwrap());
    let (event, _) = crate::mcl::select::root_event(&m).expect("an event");
    let Some(Node::Ev { roles, .. }) = m.nodes.get_mut(usize::from(event.0)) else { panic!("no event") };
    roles.push((role, at));
    let concept = legend::concept(concept).expect("a concept");
    m.nodes.push(Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given }));
    m.canonical()
}

fn edge_marks(a: &Analysis) -> Vec<&str> {
    a.marks.iter().filter(|m| m.kind == Kind::Edge).map(|m| m.text.as_str()).collect()
}

#[test]
fn a_phrase_at_an_edge_is_cut_and_bound_or_noted() {
    use crate::mcl::Role::{Time, Until};
    let _game = Game::on();
    // the line, the line without its phrase, the role the phrase fills (none: it is noted), the phrase as typed
    let rows: [(&str, &str, Option<(crate::mcl::Role, &str, bool)>, &str); 7] = [
        ("Is the river far from here?", "Is the river far?", None, "from here"),
        ("Can I sleep here until morning?", "Can I sleep here?", Some((Until, "Morning", false)), "until morning"),
        ("I am tired after the road.", "I am tired.", None, "after the road"),
        ("In the morning, where do you work?", "Where do you work?", Some((Time, "Morning", true)), "In the morning"),
        ("At night, is the road safe?", "Is the road safe?", Some((Time, "Night", false)), "At night"),
        ("I worked at a mill before.", "I worked at a mill.", None, "before"),
        ("I am hungry after the walk.", "I am hungry.", None, "after the walk"),
    ];
    for (line, short, role, phrase) in rows {
        let (long, rest) = (read(line), read(short));
        let want = match role {
            Some((role, concept, given)) => with_role(message(&rest), role, concept, given),
            None => message(&rest).canonical(),
        };
        assert_eq!(message(&long).canonical(), want, "{line}");
        assert_eq!(edge_marks(&long), [phrase], "{line}");
        assert!(edge_marks(&rest).is_empty(), "{short}");
    }
}

#[test]
fn a_line_that_reads_whole_is_never_cut() {
    let _game = Game::on();
    let cx = LanguageContext::everything();
    for line in [
        "Where is the road to the forest?",
        "How do I get to the mill?",
        "I sell bread at the inn.",
        "What do boars eat in the forest?",
        "What do you do in the evenings?",
        "Who lives near the well?",
        "Are you the smith in this town?",
        "Do you have an axe in the shop?",
        "Is there a baker near the inn?",
        "Where is the inn?",
        "Do you sell bread?",
        "How much is the bread?",
        "I worked at a mill.",
        "Is the road safe?",
        "I come from the north.",
    ] {
        assert_ne!(reader_of(line, &cx), "edge", "{line}");
        assert!(edge_marks(&read(line)).is_empty(), "{line}");
    }
}

#[test]
fn the_cut_is_refused_where_the_rest_is_not_whole() {
    let cx = LanguageContext::everything();
    for line in ["Near the well.", "In the morning.", "Near the well, in the morning.", "Zork near the well?", "Here."] {
        assert!(cut(line, &cx).is_none(), "{line}");
    }
}

#[test]
fn forms_of_an_adjective_are_read_as_the_adjective_with_their_degree() {
    use crate::english::morph::AForm::{Comparative as C, Superlative as S};
    let graded = |w: &str| crate::english::graph::bind::graded(w);
    // regular, a doubled consonant, "-y", and two irregular forms
    for (word, lemma, degree) in [
        ("safer", "safe", C),
        ("safest", "safe", S),
        ("bigger", "big", C),
        ("biggest", "big", S),
        ("dirtier", "dirty", C),
        ("dirtiest", "dirty", S),
        ("older", "old", C),
        ("oldest", "old", S),
        ("better", "good", C),
        ("best", "good", S),
        ("worse", "bad", C),
        ("worst", "bad", S),
    ] {
        assert_eq!(graded(word), Some((lemma, degree)), "{word}");
    }
    assert_eq!(graded("safe"), None);
}

#[test]
fn a_quality_in_a_graded_form_is_kept_with_its_degree() {
    let _game = Game::on();
    let cx = LanguageContext::everything();
    for (line, quality, grade) in [
        ("Is the road safer?", "Safe", 1),
        ("Is the inn bigger?", "Big", 1),
        ("Is the road older?", "Old", 1),
        ("Is the well nearer?", "Near", 1),
        ("Is the road dirtier?", "Dirty", 1),
    ] {
        let a = graph::read(line, &cx).unwrap_or_else(|| panic!("the chart does not read {line}"));
        let m = message(&a);
        let kept = legend::concept(quality).unwrap();
        assert!(m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if *concept == kept)), "{line}: {}", m.spell());
        assert_eq!(a.marks.iter().filter(|k| k.kind == Kind::Degree).map(|k| k.grade).collect::<Vec<_>>(), [Some(grade)], "{line}");
    }
    // a word the legend itself names is that word, with no degree noted
    let a = graph::read("Is the inn better?", &cx).expect("read");
    assert!(a.marks.iter().all(|k| k.kind != Kind::Degree));
}
