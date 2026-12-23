//! The pronouns a reading left open (`Back(CLASS)` of a recipe, docs/lingua.md 22.22): a thing, person or place that is
//! "given" and nothing more. After a line is read, the port puts in the place of each the entity the conversation names:
//! the newest thing, person or place of the right class in what was heard, or among the things at hand. With no such entity
//! the node stays as it is and the line is still read; the listener may ask. Pure functions of the message and the context,
//! in the order of the context.

use crate::mcl::legend::{self, Class};
use crate::mcl::{Context, Ent, Message, Node, Record};

/// The class an open pronoun stands for: its concept is the plain one of the class, given, with nothing said of it.
fn open_class(node: &Node) -> Option<Class> {
    let Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: true }) = node else { return None };
    if !qualities.is_empty() {
        return None;
    }
    [Class::Thing, Class::Person, Class::Place].into_iter().find(|c| crate::english::graph::generic(*c) == Some(*concept))
}

/// Whether a node of an earlier message is an entity of the class: a world id, a name, or a description of that class
/// (the open pronoun itself never is).
fn is_of(node: &Node, class: Class) -> bool {
    match node {
        Node::En(Ent::Person(_) | Ent::Name(_)) => class == Class::Person,
        Node::En(Ent::Place(_)) => class == Class::Place,
        Node::En(Ent::Thing(_)) => class == Class::Thing,
        Node::En(Ent::Desc { concept, .. }) => {
            let is = match legend::get(*concept).map(|e| e.class) {
                Some(Class::Thing | Class::Material | Class::Animal) => class == Class::Thing,
                Some(Class::Person | Class::Trade) => class == Class::Person,
                Some(Class::Place) => class == Class::Place,
                _ => false,
            };
            is && crate::english::graph::generic(class) != Some(*concept)
        }
        Node::En(Ent::Kind(concept)) => legend::get(*concept).is_some_and(|e| matches!(e.class, Class::Thing | Class::Material | Class::Animal)) && class == Class::Thing,
        _ => false,
    }
}

/// The entity of the first node of the class in an earlier message, in node order, as it stands in the message that names it.
/// A name is carried over as the name it is; a description is carried as the concept alone, given.
fn from_message(heard: &Message, class: Class, into: &mut Message) -> Option<Ent> {
    let node = heard.nodes.iter().find(|n| is_of(n, class))?;
    let Node::En(ent) = node else { return None };
    Some(match ent {
        Ent::Name(k) => {
            let name = heard.names.get(usize::from(*k))?;
            let at = into.names.iter().position(|n| n == name).unwrap_or_else(|| {
                into.names.push(name.clone());
                into.names.len() - 1
            });
            Ent::Name(u8::try_from(at).ok()?)
        }
        Ent::Desc { concept, .. } => Ent::Desc { concept: *concept, count: None, qualities: Vec::new(), of: None, given: true },
        other => other.clone(),
    })
}

/// The entity a record of the context names for the class: what was heard first (newest first), then the things at hand.
fn referent(context: &Context, class: Class, into: &mut Message) -> Option<Ent> {
    let heard = context.records.iter().find_map(|r| match r {
        Record::Heard { message, .. } => from_message(message, class, into),
        _ => None,
    });
    heard.or_else(|| {
        context.records.iter().find_map(|r| match r {
            Record::Thing { thing, .. } if class == Class::Thing => Some(thing.clone()),
            Record::Place { place, .. } if class == Class::Place => Some(place.clone()),
            _ => None,
        })
    })
}

/// The message with each open pronoun replaced by what the context names; unchanged where it names nothing.
pub(super) fn resolve(message: &Message, context: &Context) -> Message {
    let mut out = message.clone();
    for i in 0..out.nodes.len() {
        let Some(class) = open_class(&out.nodes[i]) else { continue };
        if let Some(ent) = referent(context, class, &mut out) {
            out.nodes[i] = Node::En(ent);
        }
    }
    if out.validate().is_ok() {
        out
    } else {
        message.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::dialogue;
    use crate::english::port::English;
    use crate::plan::LanguagePort;

    /// The message switch of the dialogue read, on for a test and back at its end.
    struct Messages(bool, bool);
    impl Messages {
        fn on() -> Messages {
            let was = (dialogue::message_on(), crate::english::read::graph_first());
            dialogue::set_message(true);
            crate::english::read::set_graph_first(true);
            Messages(was.0, was.1)
        }
    }
    impl Drop for Messages {
        fn drop(&mut self) {
            dialogue::set_message(self.0);
            crate::english::read::set_graph_first(self.1);
        }
    }

    fn first(line: &str, context: &Context) -> Option<Message> {
        English::without_settings().read(line, context).candidates.into_iter().next().map(|c| c.meaning)
    }

    /// A context in which `line` was just heard.
    fn after(line: &str) -> Context {
        let message = first(line, &Context::default()).unwrap_or_else(|| panic!("'{line}' reads"));
        let mut context = Context::default();
        context.push(Record::Heard { from: Ent::Speaker, message, clarity: 100, addressed: true });
        context
    }

    /// The pairs of lines: what was said, and the line with a pronoun that points back to it.
    const PAIRS: [(&str, &str); 6] = [
        ("I sell bread.", "Would you buy it?"),
        ("I sell bread.", "Fine, I'll take it."),
        ("I sell bread.", "How much is it?"),
        ("I went to the mill.", "Is it close by?"),
        ("Tom sells bread.", "Who was that?"),
        ("I sell bread.", "Where was that?"),
    ];

    /// What the older route reads for the second line when the first was said: the pronoun is resolved on the plan types
    /// (`reference::fill`), the message is the conversion of that reading.
    fn older(said: &str, line: &str) -> Option<String> {
        use crate::english::{reference, Engine, LanguageEngine};
        let mut cx = crate::english::LanguageContext::everything();
        let first = Engine.analyze(said, &cx).readings.into_iter().next()?;
        reference::note(&mut cx.mentions, &first.utt);
        cx.last = Some(first.utt);
        English::new(&cx).read(line, &Context::default()).candidates.into_iter().next().map(|c| c.meaning.spell())
    }

    /// A message spelled without its certainty, tense and aspect: the older route says none of the last two and gives a
    /// question the certainty of a statement (the recipes say the tense; `gates/W8-reference.tsv` lists the lines).
    fn plain(spelled: &str) -> String {
        spelled
            .split(' ')
            .filter(|w| !w.starts_with("t:") && !w.starts_with("a:"))
            .map(|w| if w.starts_with("c:") { "c:-" } else { w })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Lines whose older message is wrong by `docs/mcl-legend.tsv`: the older route reads no message for "close by", and
    /// takes the newest thing for "Who was that?" though a person is asked (and then says nothing of the tense). In "Would you
    /// buy it?" the bread was spoken of, so it is given; the older route says it as bread nobody has named.
    const OLD_WRONG: [&str; 3] = ["Is it close by?", "Who was that?", "Would you buy it?"];

    #[test]
    fn a_pronoun_is_the_entity_the_conversation_names_as_the_older_route_names_it() {
        for (said, line) in PAIRS {
            let old = older(said, line);
            let _on = Messages::on();
            let new = first(line, &after(said)).map(|m| m.spell()).unwrap_or_else(|| panic!("'{line}' reads after '{said}'"));
            if OLD_WRONG.contains(&line) {
                continue;
            }
            assert_eq!(old.map(|o| plain(&o)), Some(plain(&new)), "{line} after {said}");
        }
    }

    #[test]
    fn a_pronoun_the_legend_reads_better_than_the_older_route() {
        let _on = Messages::on();
        let near = first("Is it close by?", &after("I went to the mill.")).expect("reads").spell();
        assert!(near.contains("En D Mill given") && near.contains("En D Near"), "{near}");
        let who = first("Who was that?", &after("Tom sells bread.")).expect("reads");
        assert!(who.spell().contains("En name:0") && who.names == ["Tom"], "{}", who.spell());
    }

    #[test]
    fn with_no_referent_the_line_is_read_and_the_pronoun_stays_open() {
        let _on = Messages::on();
        let none = first("Would you buy it?", &Context::default()).expect("reads").spell();
        assert!(none.contains("En D Thing given"), "{none}");
        // a person is no referent of "it": the thing stays open though a person was heard
        let said = after("Tom sleeps.");
        let still = first("Would you buy it?", &said).expect("reads").spell();
        assert!(still.contains("En D Thing given"), "{still}");
    }

    #[test]
    fn the_newest_line_is_the_one_a_pronoun_points_to() {
        let _on = Messages::on();
        let mut context = after("I sell flour.");
        let newer = after("I sell bread.").records.remove(0);
        context.records.insert(0, newer);
        let said = first("How much is it?", &context).expect("reads").spell();
        assert!(said.contains("En D Bread given"), "{said}");
    }
}
