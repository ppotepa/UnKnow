//! What English says by habit of a place, a part of the day, a spouse and a thing lacked.

use super::*;

fn noun_of(a: &mut Arg) -> Option<&mut NounGroup> {
    match a { Arg::Noun(g) => Some(g), _ => None }
}

impl<'a> B<'a> {
    pub(super) fn idioms(&self, concept: &str, theme: Option<NodeId>, verb: &mut VerbGroup, args: &mut Vec<(Function, Arg)>, bare: bool) {
        if concept == "Be" {
            self.said_of_it(theme, args);
        }
        let kind = theme.and_then(|t| match self.node(t) {
            Some(Node::En(Ent::Desc { concept, .. })) => Some(legend::name_of(*concept)),
            _ => None,
        });
        // "I'm married.": a spouse had is a state, not a thing had.
        if verb.lemma == "have" && kind == Some("Spouse") {
            let before = args.len();
            args.retain(|(f, _)| *f != Function::Object);
            if args.len() < before {
                verb.lemma = "be";
                args.push((Function::Complement, Arg::Adj("married")));
            }
        }
        let complemented = args.iter().any(|(f, _)| matches!(f, Function::Prep(_)));
        let know = verb.lemma == "know" && verb.negative;
        for (f, a) in args.iter_mut() {
            // "It is near." with nothing it is near to: "nearby".
            if concept == "Be" && bare && !complemented && *f == Function::Complement && matches!(a, Arg::Adj("near")) {
                *a = Arg::Adj("nearby");
                continue;
            }
            let Some(g) = noun_of(a) else { continue };
            // "the Shrine of Aelur", "the Drayley house": a name headed by a common noun takes "the"
            if let NounHead::Name(n) = &mut g.head {
                if n.ends_with(" house") && !n.starts_with("The ") || n.starts_with("Shrine of ") {
                    *n = format!("the {n}");
                }
                continue;
            }
            let NounHead::Noun(lemma) = g.head else { continue };
            let plain = g.adjectives.is_empty() && g.of.is_none() && g.quantity.is_none();
            // "It is morning."
            if concept == "Be" && kind == Some("Thing") && plain && *f == Function::Complement && matches!(g.det, Det::The | Det::A)
                && matches!(lemma, "morning" | "noon" | "afternoon" | "evening" | "night") {
                g.det = Det::None;
                g.number = Number::Singular;
            }
            // "I don't like winter."
            if plain && matches!(lemma, "winter" | "summer" | "spring" | "autumn") && g.number == Number::Plural {
                g.number = Number::Singular;
            }
            // "I don't know of any jobs."
            if know && *f == Function::Prep(Prep::Of) && matches!(g.det, Det::None | Det::A) {
                g.det = Det::Any;
            }
            if let Function::Prep(p) = f {
                // "at work", "at home"
                if plain && g.det == Det::The && matches!(lemma, "work" | "home") {
                    g.det = Det::None;
                    if lemma == "home" && *p == Prep::In {
                        *p = Prep::At;
                    }
                }
                // "in the mountains", "from the mountains"
                if plain && g.det == Det::The && lemma == "mountain" {
                    g.number = Number::Plural;
                    if *p == Prep::At {
                        *p = Prep::In;
                    }
                }
            }
        }
        // "I'm not making anything.", "I don't help anyone."
        // A refusal of what was asked has its object understood: "I can't help because I am working."
        let of_oneself = self.m.act == crate::mcl::Act::Assert && verb.modal.is_none();
        if of_oneself && verb.negative && args.len() == 1 && matches!(concept, "Make" | "Aid") {
            let word = if concept == "Aid" { "anyone" } else { "anything" };
            args.push((Function::Object, bare_noun(word)));
        }
    }
}
