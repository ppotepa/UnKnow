//! Two readings of a noun slot and of a verb's object: the indefinite words ("anyone", "nobody"), and the role the valency of
//! a verb gives the thing after it.

use super::*;
use crate::english::graph::classes::{has, Cls};

/// "What is an inn?": a row may read the indefinite article outside the noun group (`Ans5A Np`). The thing is then one of
/// its kind, not the one there is, whatever the group alone says ("in town").
pub(super) fn after_article(reader: Reader, path: &[String], tree: &Tree, words: &[Word], read: Read) -> Read {
    let Capture::One(n) = tree.capture(0, &steps(path)) else { return read };
    let article = tree.nodes[n].from.checked_sub(1).and_then(|k| words.get(k)).is_some_and(|w| has(w, "DET") && !definite(&w.text));
    match read {
        Read::Got(Ent::Desc { concept, count, qualities, of, .. }) if article && reader != Reader::Given => {
            Read::Got(Ent::Desc { concept, count, qualities, of, given: false })
        }
        other => other,
    }
}

/// Whether the class is a pronoun for one not named: it says `indef`, `all` or `none`.
fn unbound(c: &Cls) -> bool {
    c.class == "PRON" && c.feats.iter().any(|f| matches!(*f, "indef" | "all" | "none"))
}

/// Whether a lone word points back to the talk: a pronoun of the third person or a word of place that stands for a place
/// ("it", "that", "there"), by the classes of the grammar and not by a list of words.
pub(in crate::english::graph) fn points_back(w: &Word) -> bool {
    !w.cls.iter().any(unbound)
        && (w.cls.iter().any(|c| (c.class == "PRON" && (c.feats.contains(&"3s") || c.feats.contains(&"3p"))) || c.class == "THERE")
            // the object forms carry no person in the classes, and point back as "he" and "she" do
            || matches!(w.text.as_str(), "him" | "her"))
}

/// One not named: a pronoun of the class says `indef` ("anyone"), `all` ("everyone") or `none` ("nobody").
pub(super) fn indefinite(w: &Word) -> Option<(Ent, Class)> {
    let c = w.cls.iter().find(|c| unbound(c))?;
    let class = if c.feats.contains(&"person") { Class::Person } else { Class::Thing };
    let concept = generic(class)?;
    if c.feats.contains(&"all") {
        let qualities = crate::english::adapt::plural_quality().into_iter().collect();
        return Some((Ent::Desc { concept, count: None, qualities, of: None, given: false }, class));
    }
    Some((desc(concept, false), class))
}

/// "Nobody came.": a word that says no one or nothing denies the event it stands in.
pub(super) fn denies(tree: &Tree, words: &[Word]) -> bool {
    // a word the row is written with ("for nothing", "know nobody") is part of what the row already means
    // "He never helps me."
    tree.leaves(0).into_iter().filter(|&l| tree.nodes[l].leaf.as_ref().is_some_and(|x| x.lex.is_some()))
        .filter_map(|l| token_of(tree, l)).any(|t| words[t].cls.iter().any(|c| matches!(c.class, "PRON" | "ADV") && c.feats.contains(&"none")))
}

impl Form {
    /// Whether a form the morphology gives is one the view takes.
    pub(super) fn is(self, said: morph::Features) -> bool {
        match (said, self) {
            (morph::Features::Verb(_), Form::Any) => true,
            (morph::Features::Verb(morph::VForm::Base), Form::Base) => true,
            (morph::Features::Verb(morph::VForm::Past | morph::VForm::Participle), Form::Past) => true,
            _ => false,
        }
    }
}

impl View {
    /// The lemmas the verb at the path is a form of, in the form the view takes.
    pub(in crate::english::graph) fn verbs(&self, tree: &Tree, words: &[Word]) -> Vec<&'static str> {
        let Found::Words([verb]) = words_at(&self.path, tree, words) else { return Vec::new() };
        morph::analyse(&verb.text).into_iter().filter(|reading| reading.cat == morph::Cat::Verb && self.form.is(reading.features)).map(|reading| reading.lemma).collect()
    }

    /// The role the valency of the verb at the path gives a lone object, when it is another than the theme and every pattern of one
    /// noun group alone agrees on it ("kill the boar": the patient; "help him": the recipient). For the family of any verb only.
    pub(in crate::english::graph) fn object_role(&self, tree: &Tree, words: &[Word]) -> Option<Role> {
        if self.family != ANY_VERB {
            return None;
        }
        let Found::Words([verb]) = words_at(&self.path, tree, words) else { return None };
        morph::analyse(&verb.text).into_iter().filter(|reading| reading.cat == morph::Cat::Verb).find_map(|reading| {
            let valency = frames::valency(reading.lemma)?;
            let mut alone = valency.patterns.iter().filter(|p| matches!(p.comps, [frames::Comp::Np])).filter_map(|p| p.roles.first().copied());
            let role = alone.next()?;
            (role != Role::Theme && alone.all(|other| other == role)).then_some(role)
        })
    }

    /// The event of the verb once a lone object written as `theme` takes the role the verb's valency gives it ("hunt the wolf":
    /// the patient). The roles are renamed in place and sorted again.
    pub(in crate::english::graph) fn event_by_valency<T>(&self, roles: &mut [(Role, T)], tree: &Tree, words: &[Word]) -> Option<Concept> {
        let to = self.object_role(tree, words)?;
        if roles.iter().any(|(have, _)| *have == to) {
            return None;
        }
        let at = roles.iter().position(|(have, _)| *have == Role::Theme)?;
        roles[at].0 = to;
        roles.sort_by_key(|(role, _)| *role);
        let used: Vec<Role> = roles.iter().map(|(role, _)| *role).collect();
        self.event(&used, tree, words)
    }
}
