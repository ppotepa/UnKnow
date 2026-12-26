//! A clause within the clause that has no subject of its own or asks (docs/lingua.md 22.25): "to hunt", "talking to you", "who you are",
//! "where to go". Its verb binds what follows it as the verb of a line does, over the nodes of the outer clause, with the doer, the
//! tense and the modality the outer clause or its own form gives it.

use super::clause::{under, Bound, Clause};
use super::things::thing;
use super::told;
use crate::english::frames::Comp;
use crate::english::graph::classes::{marked, Word};
use crate::english::morph::{self, VForm};
use crate::mcl::legend;
use crate::mcl::{Act, Aspect, Attrs, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense};
use grammar::{TNode, Tree};

/// What a phrase that is a clause leaves for its verb to bind.
struct Inner<'a> {
    tree: &'a Tree,
    words: &'a [Word],
    root: usize,
    asks: bool,
    attrs: Attrs,
    gap: Option<NodeId>,
}

const PLAIN: Attrs = Attrs { tense: None, aspect: None, negative: false, modality: Modality::None };

/// The verbs the word may be a form of, in a form that fits.
fn verbs(word: &Word, fits: impl Fn(VForm) -> bool) -> Vec<&'static str> {
    morph::analyse(&word.text).into_iter().filter(|a| matches!(a.features, morph::Features::Verb(f) if fits(f))).map(|a| a.lemma).collect()
}

fn labelled<'a>(tree: &'a Tree, root: usize, label: &str) -> Option<&'a TNode> {
    tree.nodes[root].kids.iter().map(|&k| &tree.nodes[k]).find(|n| n.label.as_deref() == Some(label))
}

/// The infinitive, the gerund or the bare verb phrase at the node `root` as what the doer the outer clause gives does, its nodes put behind `ents`: which
/// complement it is, and the node it is.
pub(super) fn deed(tree: &Tree, root: usize, words: &[Word], outer: &told::Outer, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<(Comp, NodeId)> {
    let word = &words[labelled(tree, root, "v")?.from];
    let (comp, verbs) = if labelled(tree, root, "to").is_some() {
        (Comp::ToInf, verbs(word, |f| f == VForm::Base))
    } else if tree.nodes[root].sym == "Bare" {
        (Comp::BareInf, verbs(word, |f| f == VForm::Base))
    } else {
        (Comp::Ing, verbs(word, |f| f == VForm::Ing))
    };
    let (doer, lone) = (outer.doer?, outer.thing.filter(|_| outer.gap.is_none()));
    let inner = Inner { tree, words, root, asks: false, attrs: PLAIN, gap: outer.gap };
    let id = inner.read(None, Some(&verbs), vec![(Role::Agent, doer)], ents, names).or_else(|| {
        // what is eaten is the thing the clause already names
        inner.read(None, Some(&verbs), vec![(Role::Agent, doer), (Role::Theme, lone?)], ents, names)
    })?;
    Some((comp, id))
}

/// A question within the clause ("who you are", "where to go"): what it asks is what the clause leaves unknown.
pub(super) fn question(tree: &Tree, root: usize, words: &[Word], doer: Option<NodeId>, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<NodeId> {
    let (outer, held) = (ents.len(), names.len());
    let id = asked(tree, root, words, doer, ents, names);
    if id.is_none() {
        ents.truncate(outer);
        names.truncate(held);
    }
    ents[outer..].iter_mut().filter(|n| **n == Node::En(Ent::Asked)).for_each(|n| *n = Node::En(Ent::Unknown));
    id
}

fn asked(tree: &Tree, root: usize, words: &[Word], doer: Option<NodeId>, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<NodeId> {
    let part = |label: &str| labelled(tree, root, label);
    let past = |f: VForm| if f == VForm::Past { Tense::Past } else { Tense::Now };
    let now = |tense: Tense| Attrs { tense: Some((tense, None)), ..PLAIN };
    let inner = |attrs: Attrs| Inner { tree, words, root, asks: true, attrs, gap: None };
    if part("to").is_some() {
        let verbs = verbs(&words[part("v")?.from], |f| f == VForm::Base);
        return inner(Attrs { modality: Modality::Should, ..now(Tense::Now) }).read(None, Some(&verbs), vec![(Role::Agent, doer?)], ents, names);
    }
    let subject = part("S")?;
    let nodes = if subject.sym == "WH" { vec![Node::En(Ent::Asked)] } else { thing(words.get(subject.from..subject.to)?, names, ents.len() + 1)? };
    let from = ents.len();
    ents.extend(nodes);
    let roles = vec![(Role::Agent, NodeId(u8::try_from(ents.len()).ok()?))];
    let aid = part("x").map(|x| &words[x.from]);
    let id = match (aid, part("L").map(|l| &words[l.from])) {
        (Some(be), None) => inner(now(if has_past(be) { Tense::Past } else { Tense::Now })).read(legend::concept("Be"), None, roles, ents, names),
        (None, Some(verb)) => {
            let form = morph::analyse(&verb.text).into_iter().find_map(|a| if let morph::Features::Verb(f) = a.features { Some(f) } else { None })?;
            inner(now(past(form))).read(None, Some(&verbs(verb, |f| f != VForm::Ing)), roles, ents, names)
        }
        (Some(aid), Some(verb)) => {
            let (attrs, form) = group(aid, chain(tree, root, words))?;
            let verbs = verbs(verb, |f| f == form);
            inner(Attrs { negative: part("neg").is_some(), ..attrs }).read(None, Some(&verbs), roles, ents, names)
        }
        (None, None) => None,
    }?;
    // the subject stands where the clause holds it; one that is not held any more would hang on nothing
    (usize::from(id.0) > from).then_some(id)
}

/// What stands between the first auxiliary of the clause and its verb: "have", "be", "been", "have been", or nothing.
fn chain<'a>(tree: &Tree, root: usize, words: &'a [Word]) -> &'a [Word] {
    tree.nodes[root].kids.iter().map(|&k| &tree.nodes[k]).find(|n| n.sym == "Chain").and_then(|n| words.get(n.from..n.to)).unwrap_or(&[])
}

/// What a verb group says of the deed, from its first auxiliary and what stands behind it, and the form its verb has then: "might have
/// taken", "has been working", "will be sleeping".
fn group(aid: &Word, chain: &[Word]) -> Option<(Attrs, VForm)> {
    let is = |class: &str| aid.cls.iter().any(|c| c.class == class);
    let tense = Attrs { tense: Some((if has_past(aid) { Tense::Past } else { Tense::Now }, None)), ..PLAIN };
    let (has, goes) = (is("HAVE") || chain.first().is_some_and(|w| w.text == "have"), chain.last().is_some_and(|w| w.text != "have"));
    let said = if is("MOD") { under(aid, PLAIN)? } else { tense };
    Some(match (is("MOD"), has, goes) {
        // what a modal says of a deed gone by; what would have been has no word in the legend
        (true, true, false) if said.modality != Modality::None => (Attrs { tense: Some((Tense::Past, None)), ..said }, VForm::Participle),
        (true, true, _) => return None,
        (false, true, false) => (Attrs { aspect: Some(Aspect::Done), ..said }, VForm::Participle),
        (false, true, true) => (Attrs { aspect: Some(Aspect::DoneOngoing), ..said }, VForm::Ing),
        (_, false, true) => (Attrs { aspect: Some(Aspect::Ongoing), ..said }, VForm::Ing),
        (true, false, false) => (said, VForm::Base),
        (false, false, false) if is("DO") => (said, VForm::Base),
        (false, false, false) => (Attrs { aspect: Some(Aspect::Ongoing), ..said }, VForm::Ing),
    })
}

fn has_past(word: &Word) -> bool {
    ["COP", "DO", "HAVE"].iter().any(|class| marked(word, class, "past"))
}

impl Inner<'_> {
    /// The phrases of the clause but those its caller has read, a coordination none of them.
    fn phrases(&self) -> Option<Vec<usize>> {
        let mut out = Vec::new();
        for &k in &self.tree.nodes[self.root].kids {
            let node = &self.tree.nodes[k];
            match (node.sym.as_str(), node.kids.as_slice()) {
                ("Tail", [only]) => out.push(*only),
                ("Tail", _) => return None,
                ("WH", _) if node.label.as_deref() == Some("w") => out.push(k),
                ("PREP", _) if node.label.as_deref() == Some("strand") => out.push(k),
                _ => {}
            }
        }
        Some(out)
    }

    /// The first way to bind the clause that is a meaning, put behind `ents`; its node.
    fn read(&self, event: Option<Concept>, verbs: Option<&[&'static str]>, roles: Vec<(Role, NodeId)>, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<NodeId> {
        let object = roles.iter().any(|(r, _)| *r == Role::Theme);
        let clause = Clause { tree: self.tree, words: self.words, root: self.root, phrases: self.phrases()?, roles, object, asks: self.asks, gap: self.gap };
        let (mut held, mut called) = (ents.clone(), names.clone());
        let (ways, _) = clause.bind(event, verbs, &mut held, &mut called)?;
        let at = ents.len() + 1;
        let nodes = ways.into_iter().find_map(|way| self.stated(way, &held, &called))?;
        // the nodes of the clause behind those of the line: the event first, then what only it holds
        let shift = |id: &mut NodeId| id.0 += u8::from(usize::from(id.0) >= at);
        let mut own: Vec<Node> = std::iter::once(nodes[0].clone()).chain(nodes.into_iter().skip(at)).collect();
        own.iter_mut().flat_map(told::children).for_each(shift);
        ents.extend(told::reached(own, at));
        *names = called;
        NodeId(u8::try_from(at).ok()?).into()
    }

    /// The nodes of one way, the clause first and those of the line numbered as they are; none when it is no meaning.
    fn stated(&self, way: Bound, held: &[Node], names: &[String]) -> Option<Vec<Node>> {
        if way.which.is_some() {
            return None;
        }
        let mut nodes = vec![Node::Ev { concept: way.concept, roles: way.roles, attrs: self.attrs }];
        nodes.extend(held.iter().cloned().chain(way.nodes));
        if let Some(purpose) = way.purpose {
            let deed = NodeId(u8::try_from(nodes.len()).ok()?);
            nodes.push(nodes[0].clone());
            nodes[0] = Node::Op { op: Op::SoThat, args: vec![deed, purpose] };
        }
        let act = if self.asks { Act::AskWh } else { Act::Request };
        let m = Message { act, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: Certainty::Sure, source: Source::None, nodes, names: names.to_vec() };
        let m = told::attitude(m, None);
        m.canonical().validate().is_ok().then_some(m.nodes)
    }
}
