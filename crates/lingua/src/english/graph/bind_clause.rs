//! What follows the verb of a general clause (docs/lingua.md 22.25, decision 405). A row whose head has the word `clause`
//! gives the act, the tense, the modality and the negation; every phrase it does not name is bound here, by the language:
//! - a complement by one pattern of the valency of the verb, which gives the role ("think about it", "tell her the news"), or by
//!   what the family of the verb says of a preposition ("for three coins");
//! - an adjunct in the same way under any verb: a place ("here", "near the well"), a time ("yesterday", "at night"), a
//!   duration ("for two days");
//! - a question word in front by the role its gap leaves ("Who did you see?", "Where did you see it?").
//!
//! A phrase that is none of these refuses the reading: nothing is guessed. A verb the valency does not list takes what the
//! signature of its event has a place for.

use super::cover::light_word;
use super::ent;
use super::things::{days_ago, days_named, how_done, preposition, thing, way_done, COMPANY};
use super::lemma::{given, relate, relation, sky, weather};
use super::valency::{class_of, patterns, someone, ways, PLACING};
use super::open::{opined, small, undergone, voiced};
use super::{degree, group, told, Found, Recipe};
use crate::english::frames;
use crate::english::graph::classes::{has, is_site, marked, Word};
use crate::english::morph::AForm;
use crate::english::attach;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Attrs, Concept, Ent, Modality, Node, NodeId, Role, Tense};
use grammar::Tree;

/// What a question word asks for, by its feature.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Asks {
    /// "who", "whom": a person, who stands where a noun group is missing.
    Person,
    /// "what", "which": a thing, which stands there too.
    Thing,
    Place,
    Time,
    Cause,
    /// "how": by what means.
    Means,
}

impl Asks {
    fn of(word: &Word) -> Option<Asks> {
        let said = [("agent", Asks::Person), ("patient", Asks::Person), ("theme", Asks::Thing), ("place", Asks::Place), ("time", Asks::Time), ("cause", Asks::Cause), ("manner", Asks::Means)];
        said.into_iter().find(|(feature, _)| marked(word, "WH", feature)).map(|(_, asks)| asks)
    }
}

/// An adverb of degree before an adjective ("so expensive"): dropped, for the message has no place for it.
fn grades(w: &Word) -> bool {
    marked(w, "ADV", "degree")
}

/// What a phrase after the verb is.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Shape {
    /// A noun group, the thing the row itself binds, or the question word of a missing one.
    Group,
    /// A preposition and its noun group.
    Prep(String),
    Quality,
    /// The owner a pronoun names ("mine"), after "be".
    Whose,
    /// An adverb: only a particle of the verb ("come back") has a place for it.
    Adverb(String),
    /// "here", "there".
    There,
    /// A word of time ("yesterday").
    When,
    /// A clause of its own, of the kind the valency names ([`told`]).
    Told(frames::Comp),
    /// "where", "when" and "why" in front.
    Asked(&'static [Role]),
}

/// A phrase of the clause, with the node it stands for in the message.
#[derive(Clone, Debug)]
pub(super) struct Item {
    pub shape: Shape,
    pub node: NodeId,
    pub held: Node,
    /// The question word, where the phrase is what is asked.
    pub asks: Option<Asks>,
    /// A lone "it", "this" or "that": no person.
    pub thing: bool,
    /// The table of families keeps it from the role the pattern of the verb would give (bind_valency.rs).
    pub barred: bool,
    /// The noun group a question word asks one of ("which axe").
    pub kind: bool,
    /// A place called by its name ("The Ember Plow"): a name that is nobody's.
    pub site: bool,
}

impl Item {
    fn new(shape: Shape, node: NodeId, held: Node) -> Item {
        Item { shape, node, held, asks: None, thing: false, barred: false, kind: false, site: false }
    }

    /// The class of what it stands for.
    pub(super) fn class(&self) -> Option<Class> {
        if self.site { Some(Class::Place) } else { class_of(&self.held) }
    }

    /// Whether it may be one who gives, hears and is spoken to.
    pub(super) fn someone(&self) -> bool {
        !self.site && someone(&self.held)
    }
}

/// One way to bind the phrases: the event, its roles, and the nodes it adds after those of the phrases.
pub(super) struct Bound {
    pub concept: Concept,
    pub roles: Vec<(Role, NodeId)>,
    pub nodes: Vec<Node>,
    /// The class of the verb: a person a verb of cognition takes is what that person told ([`voiced`]), and what is eaten may be left unsaid.
    pub class: Option<frames::VerbClass>,
    /// What it is done for: a clause the valency has no place for.
    pub purpose: Option<NodeId>,
    /// Its topic is a clause with no verb of its own, or one the talk gives ([`small`]).
    pub small: bool,
    /// The one of a kind that is asked: "What trade do you know?".
    pub which: Option<NodeId>,
    /// The place that a second one sets apart, and that second one (parts::one_place).
    pub at: Option<(NodeId, NodeId)>,
}

/// What the row has already bound, and what is read into.
pub(super) struct Clause<'a> {
    pub tree: &'a Tree,
    pub words: &'a [Word],
    /// The node the clause is: the line, or a phrase that is a clause of its own.
    pub root: usize,
    /// The kids of the root the row does not name.
    pub phrases: Vec<usize>,
    pub roles: Vec<(Role, NodeId)>,
    /// Whether the theme of the row is the object of the verb, whose role the valency gives.
    pub object: bool,
    /// Whether the clause asks: what is told and by whom may then be left to the talk.
    pub asks: bool,
    /// What a preposition at the end of the clause is said of, where the line names it before ("someone to talk to").
    pub gap: Option<NodeId>,
}

impl Clause<'_> {
    /// The ways to bind the clause, the likeliest first, over the nodes `ents` (numbered from 1), to which the nodes of the phrases
    /// are added; and whether a question word was bound. None when a phrase is not one the clause can hold.
    pub(super) fn bind(&self, event: Option<Concept>, verbs: Option<&[&'static str]>, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<(Vec<Bound>, bool)> {
        let (mut items, mut held) = (Vec::new(), self.roles.clone());
        // "Is the bread good to eat?": a thing is so and feels nothing
        let pointed = self.tree.kid(self.root, "S").map(|s| &self.tree.nodes[s]).is_some_and(|s| matches!(self.words.get(s.from..s.to), Some([w]) if matches!(w.text.as_str(), "it" | "this" | "that")));
        let felt = event.is_some_and(|e| legend::name_of(e) == "Feel") && (pointed || held.iter().any(|(r, id)| *r == Role::Agent && matches!(usize::from(id.0).checked_sub(1).and_then(|k| ents.get(k)).and_then(class_of), Some(Class::Thing | Class::Material))));
        if felt {
            return None;
        }
        // "Were you born here?": where nothing is done to anything, the subject of the passive is the doer
        let alone: Vec<&'static str> = verbs.unwrap_or(&[]).iter().copied().filter(|&l| self.object && ent::event_of(l, None).is_some_and(lone_doer)).collect();
        let (doer, verbs) = (!alone.is_empty(), if alone.is_empty() { verbs } else { Some(&alone[..]) });
        if doer && held.iter().any(|(r, _)| *r == Role::Theme) {
            held.retain(|(r, _)| *r != Role::Agent);
            held.iter_mut().filter(|(r, _)| *r == Role::Theme).for_each(|(r, _)| *r = Role::Agent);
        } else if self.object {
            if let Some(at) = held.iter().position(|(r, _)| *r == Role::Theme) {
                let (_, node) = held.remove(at);
                let mut item = Item::new(Shape::Group, node, ents.get(usize::from(node.0).checked_sub(1)?)?.clone());
                // "Who was killed?"
                item.asks = (item.held == Node::En(Ent::Asked)).then(|| self.words.first().and_then(Asks::of)).flatten();
                items.push(item);
            }
        }
        let passive = !items.is_empty();
        let front = self.read(&mut items, &mut held, ents, names)?;
        let which = self.kind_asked().and_then(|_| items.iter().find(|i| i.kind).map(|i| i.node).or(held.first().map(|(_, id)| *id)));
        if passive {
            done_by(&mut items, &mut held, ents);
        }
        let mut out = Vec::new();
        match (event, verbs) {
            (Some(concept), _) if legend::name_of(concept) == "Be" => be(&mut items, &mut held, ents, self.root != 0, &mut out),
            (Some(concept), _) => {
                // "It was nice talking to you.": what the row's own event is about
                let mut about: Vec<_> = items.iter().filter_map(|i| if let Shape::Told(comp) = i.shape { Some((vec![comp], vec![Role::Topic], None)) } else { None }).collect();
                // "I have got work.": and with nothing told, the thing that follows
                if about.is_empty() && !held.iter().any(|(r, _)| matches!(r, Role::Theme | Role::Patient)) {
                    about = patterns(None, concept);
                }
                ways(&about, &items, None, concept, &mut out);
            }
            (None, Some(verbs)) => {
                for &lemma in verbs {
                    let known = frames::valency(lemma);
                    if let Some(noun) = relation(lemma) {
                        let have = legend::concept("Have")?;
                        let from = out.len();
                        ways(&patterns(known, have), &items, None, have, &mut out);
                        let kept = relate(&mut out[from..], noun, ents.len());
                        out.truncate(from + kept);
                        continue;
                    }
                    let table = attach::table();
                    if let Some(weather) = weather(lemma, &held, ents) {
                        ents.push(weather);
                        held = vec![(Role::Theme, held[0].1), (Role::Quality, NodeId(u8::try_from(ents.len()).ok()?))];
                        ways(&[], &items, None, legend::concept("Be")?, &mut out);
                        continue;
                    }
                    let Some(concept) = ent::event_of(lemma, table.view_of(lemma))else { continue };
                    let family = table.view_of(lemma).or_else(|| table.view_of_concept(concept));
                    let from = out.len();
                    if legend::name_of(concept) == "Be" {
                        be(&mut items, &mut held, ents, self.root != 0, &mut out);
                        continue;
                    }
                    ways(&patterns(known, concept), &items, family, concept, &mut out);
                    // "time to talk": an infinitive the verb has no place for is what the deed or the thing is
                    // for; "Is he going to tell them?" is about what is to come, which its own rows say
                    if let (true, Some(at)) = (out.len() == from && !self.about_to(), items.iter().position(|i| i.shape == Shape::Told(frames::Comp::ToInf))) {
                        let mut main = items.clone();
                        let purpose = main.remove(at).node;
                        ways(&patterns(known, concept), &main, family, concept, &mut out);
                        out[from..].iter_mut().for_each(|way| way.purpose = Some(purpose));
                    }
                    out[from..].iter_mut().for_each(|way| way.class = known.map(|v| v.class));
                }
            }
            (None, None) => return None,
        }
        let mut bound = Vec::new();
        for mut way in out {
            way.which = which;
            let subject = |(r, id): &(Role, NodeId)| (if *r == Role::Agent && undergone(way.concept) { Role::Theme } else { *r }, *id);
            let held: Vec<_> = held.iter().map(subject).collect();
            way.roles.extend(held);
            super::parts::one_place(&mut way, ents);
            small(&mut way, &items, ents.len());
            let voice = voiced(&way, &items, ents);
            bound.push(way);
            bound.extend(voice);
        }
        for way in &mut bound {
            self.complete(way, ents.len());
        }
        let named_it = self.tree.nodes[self.root].kids.iter().map(|&k| &self.tree.nodes[k]).any(|n| n.label.as_deref() == Some("S") && self.words.get(n.from).is_some_and(|w| w.text == "it"));
        if let Some(it) = bound.iter().filter(|_| named_it).find_map(|way| sky(way, ents)) {
            ents[it] = given(legend::concept("Weather")?);
        }
        // tried after the others: a deed of the mind that takes a thing as it is ("What do you know?") has its message already
        let opined: Vec<Bound> = bound.iter().filter_map(|way| opined(way, &items, ents)).collect();
        bound.extend(opined);
        // "What did you say about the inn?": what one speaks about is spoken to by nobody
        let about: Vec<NodeId> = items.iter().filter(|i| i.shape == Shape::Prep("about".to_string())).map(|i| i.node).collect();
        bound.retain(|way| !way.roles.iter().any(|(r, id)| *r == Role::Recipient && about.contains(id)));
        bound.iter_mut().for_each(|way| way.roles.sort_by_key(|(r, _)| *r));
        Some((bound, front))
    }

    /// Whether the verb of the clause is the "going" of "going to".
    fn about_to(&self) -> bool {
        let kids = &self.tree.nodes[self.root].kids;
        kids.iter().map(|&k| &self.tree.nodes[k]).any(|n| matches!(n.label.as_deref(), Some("L" | "v")) && self.words.get(n.from).is_some_and(|w| w.text == "going"))
    }

    /// The number of the described thing whose words end where a phrase begins, when nobody has it yet: the phrase read last, else the
    /// subject.
    fn named_until(&self, at: usize, items: &[Item], ents: &[Node]) -> Option<usize> {
        let ends = |k: &usize| self.tree.nodes[*k].to == at;
        let id = if self.phrases.iter().any(ends) {
            // "at the shrine of Aelur": the thing named may stand behind a preposition
            items.last().filter(|i| matches!(i.shape, Shape::Group | Shape::Prep(_)))?.node
        } else {
            let subject = self.tree.nodes[self.root].kids.iter().find(|k| ends(k) && self.tree.nodes[**k].label.as_deref() == Some("S"))?;
            self.tree.nodes.get(*subject).and(self.roles.iter().find(|(r, _)| matches!(r, Role::Agent | Role::Theme)))?.1
        };
        let k = usize::from(id.0);
        matches!(ents.get(k.checked_sub(1)?)?, Node::En(Ent::Desc { of: None, concept, .. }) if legend::get(*concept).is_some_and(|e| e.class != Class::Event)).then_some(k)
    }

    /// Reads the phrases into items and their nodes into the message; whether a question word stands in front.
    fn read(&self, items: &mut Vec<Item>, held: &mut Vec<(Role, NodeId)>, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<bool> {
        // "This is very good.": a degree word where the predicate stands is not the predicate
        let grading = |k: usize| self.words.get(self.tree.nodes[k].from).is_some_and(grades);
        let predicate = self.phrases.iter().any(|&k| self.tree.nodes[k].sym == "Pred" && !grading(k));
        let (mut front, mut strand): (Option<Asks>, Option<&str>) = (None, None);
        let kind = self.kind_asked();
        // "When I come back, ...": only "what" and "which" ask with a noun group behind them; another word opens a clause of time or place
        if let (0, [first, next, ..]) = (self.root, self.tree.nodes[self.root].kids.as_slice()) {
            let first = &self.tree.nodes[*first];
            if first.sym == "WH" && first.label.as_deref() == Some("w") && self.tree.nodes[*next].sym == "Np" && Asks::of(&self.words[first.from]) != Some(Asks::Thing) {
                return None;
            }
        }
        let mut one: Option<Vec<Node>> = None;
        // the quality read last, which a phrase after it may measure
        let mut compared: Option<(usize, AForm)> = None;
        let mut spans = false;
        let push = |shape: Shape, mut nodes: Vec<Node>, items: &mut Vec<Item>, ents: &mut Vec<Node>| -> Option<()> {
            let held = nodes.pop()?;
            ents.extend(nodes);
            ents.push(held.clone());
            items.push(Item::new(shape, NodeId(u8::try_from(ents.len()).ok()?), held));
            Some(())
        };
        for &at in &self.phrases {
            let k = match (self.tree.nodes[at].sym.as_str(), self.tree.nodes[at].kids.as_slice()) {
                // "right there", "over there"
                ("Rest" | "Pred", [only]) | ("Rest", [_, only]) => *only,
                _ => at,
            };
            let node = &self.tree.nodes[k];
            // "about Bran and the shop": the first of the two is read, and the other told as left out
            let first_of = node.kids.last().and_then(|&pair| self.tree.nodes[pair].kids.first()).filter(|_| node.sym == "OfBoth").map(|&k| self.tree.nodes[k].to);
            if first_of.is_some() && !super::loose::loose() {
                return None;
            }
            let said = self.words.get(node.from..first_of.unwrap_or(node.to))?;
            if let Some(rest) = first_of {
                super::loose::leave(self.words.get(rest + 1..node.to)?);
            }
            let sym = if first_of.is_some() { "Pp" } else { node.sym.as_str() };
            // "I'm fine, thanks.": a noun group does not go over a pause, "Who took it, the smith?" has none after one, and "Say, I
            // have work." tells nobody to say so
            let pause = |k: usize| k > 0 && self.words[k].span.0 > self.words[k - 1].span.1 + 1;
            if match node.sym.as_str() {
                "Np" if at != self.phrases[0] && pause(node.from) => true,
                "Np" | "Pp" => (node.from + 1..node.to).any(pause),
                "Told" | "Bare" => pause(node.from),
                _ => false,
            } {
                return None;
            }
            let first = said.first()?.text.as_str();
            // "I work hard.": a lone word that is adjective and adverb, after the verb, says how and is no thing
            let how = self.tree.nodes[at].sym != "Pred" && matches!(said, [w] if has(w, "ADV") && has(w, "ADJ") && !grades(w) && !light_word(w));
            match sym {
                // "What bread do you have?": it stands for the question word, where that stands for it
                "Np" if kind == Some(at) => one = Some(thing(said, names, ents.len() + 1)?),
                // "Did you see it yourself?": with its thing already said, the word only stresses who
                "Np" if (front.is_some() || self.object || items.iter().any(|i| i.shape == Shape::Group)) && matches!(said, [w] if marked(w, "PRON", "self")) => {}
                "Np" if how && !predicate => items.push(Item::new(Shape::Adverb(first.to_string()), NodeId(0), Node::En(Ent::Unknown))),
                // "Will it be cold tonight?": a lone word after "be" that says what a thing is like names no thing
                "Np" if matches!(said, [w] if has(w, "ADJ") && has(w, "N")) && node.from > 0 && matches!(self.words[node.from - 1].text.as_str(), "be" | "been") && ent::quality_of(first, Class::Quality).is_some() => {
                    push(Shape::Quality, vec![Node::En(degree::predicate(said)?.0)], items, ents)?;
                }
                "Np" | "Pred" if group::whose(said).is_some() => push(Shape::Whose, vec![Node::En(group::whose(said)?)], items, ents)?,
                // "every morning": a time it is so at each time; "every day" is a time of its own
                "Np" if first == "every" && said.len() == 2 => {
                    let (concept, _) = group::noun(&said[1].text).filter(|(c, _)| legend::get(*c).is_some_and(|e| e.class == Class::Time))?;
                    let concept = if legend::name_of(concept) == "Day" { legend::concept("Daily")? } else { concept };
                    push(Shape::When, vec![plain(concept)], items, ents)?;
                }
                // "I'll come next month.": the tense says that it is to come, and no word of time says when
                "Np" if first == "next" && said.len() == 2 && group::noun(&said[1].text).and_then(|(c, _)| legend::get(c)).is_some_and(|e| e.class == Class::Time) => {}
                // "Who were you with last time?": the tense says that it was before
                "Np" if first == "last" && matches!(said, [_, w] if w.text == "time") => {}
                // "He died last week."
                "Np" if days_named(said).is_some() => push(Shape::When, vec![Node::En(days_named(said)?)], items, ents)?,
                // "Would you teach me to weave one?": one of what was spoken of
                "Np" if self.root != 0 && matches!(said, [w] if w.text == "one") => {
                    push(Shape::Group, vec![Node::En(Ent::Unknown)], items, ents)?;
                    items.last_mut()?.thing = true;
                }
                "Np" => {
                    // "Do you bake them all by hand?": that it is all of them has no place in the message
                    let said = if matches!(said, [w, all] if has(w, "PRON") && matches!(all.text.as_str(), "all" | "both")) { &said[..1] } else { said };
                    let mut nodes = thing(said, names, ents.len() + 1)?;
                    super::parts::stand_for(said, &mut nodes, items.iter().rev().map(|i| i.node).chain(held.iter().map(|(_, id)| *id)), ents);
                    push(Shape::Group, nodes, items, ents)?;
                    items.last_mut()?.site = is_site(said);
                    items.last_mut()?.thing = matches!(said, [w] if matches!(w.text.as_str(), "it" | "this" | "that" | "these" | "those"));
                }
                "Pp" if first == "of" && matches!(compared, Some((_, AForm::Superlative))) => {
                    let nodes = thing(said.get(1..)?, names, ents.len() + 1)?;
                    measured(compared.take()?.0, nodes, ents)?;
                }
                // "the name of the inn": whose the thing just named is
                "Pp" if first == "of" && self.named_until(node.from, items, ents).is_some() => {
                    let at = self.named_until(node.from, items, ents)?;
                    let nodes = thing(said.get(1..)?, names, ents.len() + 1)?;
                    // "a loaf of bread": the loaf is bread already
                    let concept = |n: Option<&Node>| if let Some(Node::En(Ent::Desc { concept, .. })) = n { Some(*concept) } else { None };
                    if concept(ents.get(at - 1)).is_some() && concept(ents.get(at - 1)) == concept(nodes.last()) {
                        continue;
                    }
                    // a person, a place or a beast has things; another "of" says what a thing is made of
                    if !matches!(nodes.last().map(class_of), Some(None | Some(Class::Person | Class::Trade | Class::Place | Class::Animal))) {
                        return None;
                    }
                    measured(at, nodes, ents)?;
                }
                // "What do deer eat around here?": where the talk is
                "Pp" if first == "around" && matches!(said, [_, w] if has(w, "THERE")) => {}
                // "by hand", "by boat": how, which the message has no place for (edge::left_out tells it)
                "Pp" if !self.object && way_done(said) => {}
                // "with care": how, which claims nothing
                "Pp" if COMPANY.contains(&first) && said.get(1..).is_some_and(how_done) => {}
                "Pp" => {
                    // "because of the boar": two words that are one preposition
                    let (prep, n) = preposition(said)?;
                    // "until the end of the week": it is until the week is over
                    let n = n + ends_of_time(said.get(n..)?);
                    let nodes = thing(said.get(n..)?, names, ents.len() + 1)?;
                    push(Shape::Prep(prep.to_string()), nodes, items, ents)?;
                    items.last_mut()?.site = is_site(said.get(n..)?) || said.get(n..).is_some_and(|rest| matches!(rest, [w] if has(w, "THERE")));
                }
                // "What brings you out here?", "He is back there.": which way it is, beside the place
                "ADV" if frames::is_particle(first) && self.words.get(node.to).is_some_and(|w| has(w, "THERE")) => {}
                // "Do you think so?": a word of degree with nothing to grade is what was just said
                "ADV" if said.first().is_some_and(grades) && self.asks && node.to >= self.words.len() - 1 => {}
                // "Have you lived here long?" asks how long; "I have lived here long." says so
                "ADV" | "ADJ" if self.tree.nodes[at].sym != "Pred" && !predicate && ent::quality_of(first, Class::Quality).is_some_and(|(q, _)| legend::name_of(q) == "Long") => {
                    let quality = ent::quality_of(first, Class::Quality)?.0;
                    let qualities = if self.asks { Vec::new() } else { vec![quality] };
                    ents.push(Node::En(Ent::Desc { concept: legend::concept("Duration")?, count: None, qualities, of: None, given: false }));
                    held.push((Role::Time, NodeId(u8::try_from(ents.len()).ok()?)));
                    if self.asks {
                        ents.push(Node::En(Ent::Asked));
                        held.push((Role::Amount, NodeId(u8::try_from(ents.len()).ok()?)));
                        spans = true;
                    }
                }
                "ADV" | "ADJ" if said.first().is_some_and(light_word) => {}
                // "He never helps me.": the word denies the deed (`denies`) and is no phrase of it
                "ADV" if said.first().is_some_and(|w| marked(w, "ADV", "none")) => {}
                // "They work a lot.": how much a thing is done has no place in the message
                "Extent" => {}
                // "I don't want wood later.": more late than now is a time, which the reader of times has, and no quality of the wood
                "ADJ" if !predicate && ent::quality_of(first, Class::Quality).is_some_and(|(q, form)| legend::name_of(q) == "Late" && form == Some(AForm::Comparative)) => return None,
                // "Did you see anything strange?": the quality of a thing nobody names stands behind it
                "ADJ" if node.from > 0 && marked(&self.words[node.from - 1], "PRON", "indef") => {
                    let quality = ent::quality_of(first, Class::Quality)?.0;
                    let Some(Node::En(Ent::Desc { qualities, .. })) = ents.last_mut() else { return None };
                    qualities.push(quality);
                }
                // after the predicate "later" is no quality ("You are at the inn later.")
                "ADJ" if predicate && self.tree.nodes[at].sym != "Pred" => return None,
                "ADJ" if how && !predicate => items.push(Item::new(Shape::Adverb(first.to_string()), NodeId(0), Node::En(Ent::Unknown))),
                // "as cold as today": the quality, measured by the other's
                "Equal" => {
                    let split = said.iter().rposition(|w| w.text == "as")?;
                    push(Shape::Quality, vec![Node::En(degree::predicate(said.get(1..split)?)?.0)], items, ents)?;
                    let nodes = thing(said.get(split + 1..)?, names, ents.len() + 1)?;
                    measured(ents.len(), nodes, ents)?;
                }
                // "The inn is open.": what a house of trade does and no quality of it ([`be`])
                "ADJ" | "Pred" if first == "open" && said.len() == 1 => items.push(Item::new(Shape::Adverb(first.to_string()), NodeId(0), Node::En(Ent::Unknown))),
                "ADJ" | "Pred" | "Topmost" | "Grade" => {
                    let (quality, form) = degree::predicate(said)?;
                    push(Shape::Quality, vec![Node::En(quality)], items, ents)?;
                    compared = Some((ents.len(), form));
                }
                // "How big is it?": the quality, and what is asked is its measure
                "Howso" => {
                    push(Shape::Quality, vec![Node::En(degree::predicate(said.get(1..)?)?.0)], items, ents)?;
                    measured(ents.len(), vec![Node::En(Ent::Asked)], ents)?;
                }
                // what a quality in a degree is measured by: "older than the inn", "the oldest of them"
                "Than" => {
                    let nodes = thing(said.get(1..)?, names, ents.len() + 1)?;
                    measured(compared.take().filter(|(_, form)| *form == AForm::Comparative)?.0, nodes, ents)?;
                }
                "ADV" if said.first().is_some_and(grades) && self.words.get(node.to).is_some_and(|w| w.cls.iter().any(|c| c.class == "ADJ")) => {}
                // it stands for no node: a particle is a part of its verb
                "ADV" => items.push(Item::new(Shape::Adverb(first.to_string()), NodeId(0), Node::En(Ent::Unknown))),
                "Told" | "Bare" => {
                    let subject = |role: Role| self.roles.iter().find(|(r, _)| *r == role).map(|(_, id)| *id);
                    let held = |id: NodeId| usize::from(id.0).checked_sub(1).and_then(|k| ents.get(k));
                    // "I am here to buy bread.": who is so does it; "Is the water good to drink?": it is done to what is so
                    let (doer, so) = (subject(Role::Agent), subject(Role::Theme).filter(|_| !self.object));
                    let agent = doer.or(so.filter(|&id| held(id).is_some_and(|n| *n != Node::En(Ent::Unknown) && super::valency::someone(n))));
                    let so = so.filter(|&id| held(id).is_some_and(|n| *n != Node::En(Ent::Unknown) && !super::valency::someone(n)));
                    let groups = || items.iter().filter(|i| i.shape == Shape::Group && i.asks.is_none());
                    let (mut doer, thing) = (groups().rfind(|i| i.someone()).map(|i| i.node).or(agent), groups().rfind(|i| !i.someone()).map(|i| i.node).or(so));
                    // "It was nice talking to you.": with nobody named it is the speaker who did it, and in a question anyone
                    if doer.is_none() {
                        ents.push(Node::En(if self.asks { Ent::Unknown } else { Ent::Speaker }));
                        doer = Some(NodeId(u8::try_from(ents.len()).ok()?));
                    }
                    // "someone to talk to": the one named is whom the preposition is said of, and the subject does it
                    let gap = node.kids.last().filter(|&&k| self.tree.nodes[k].sym == "PREP").and_then(|_| groups().last()).map(|i| i.node);
                    if gap.is_some() {
                        doer = agent.or(doer);
                    }
                    let outer = told::Outer { doer, thing, gap };
                    let (comp, id) = told::read(self.tree, k, self.words, &outer, ents, names)?;
                    // "Do you know who stole it?" asks who did, which the reader of such openings gives
                    if comp == frames::Comp::Wh && self.asks {
                        return None;
                    }
                    items.push(Item::new(Shape::Told(comp), id, ents.get(usize::from(id.0) - 1)?.clone()));
                }
                "THERE" => push(Shape::There, vec![Node::En(Ent::Unknown)], items, ents)?,
                // the tense says "now" already
                "TIME" if first == "now" => {}
                "TIME" => push(Shape::When, vec![plain(ent::quality_of(first, Class::Time)?.0)], items, ents)?,
                "Ago" => push(Shape::When, vec![Node::En(days_ago(said)?)], items, ents)?,
                "WH" if node.label.as_deref() == Some("w") => front = Some(Asks::of(said.first()?)?),
                "PREP" if node.label.as_deref() == Some("strand") => strand = Some(first),
                _ => return None,
            }
        }
        let shape = match (front, strand) {
            (None, None) => return Some(spans),
            (None, Some(p)) => {
                let gap = self.gap?;
                items.push(Item::new(Shape::Prep(p.to_string()), gap, ents.get(usize::from(gap.0).checked_sub(1)?)?.clone()));
                return Some(spans);
            }
            (Some(Asks::Person | Asks::Thing), None) => Shape::Group,
            (Some(Asks::Person | Asks::Thing), Some(p)) => Shape::Prep(p.to_string()),
            (Some(Asks::Place), None) => Shape::Asked(&[Role::Goal, Role::Place, Role::Source]),
            (Some(Asks::Place), Some("to")) => Shape::Asked(&[Role::Goal]),
            (Some(Asks::Place), Some("from")) => Shape::Asked(&[Role::Source]),
            (Some(Asks::Place), Some("at" | "in")) => Shape::Asked(&[Role::Place]),
            (Some(Asks::Time), None) => Shape::Asked(&[Role::Time]),
            (Some(Asks::Cause), None) => Shape::Asked(&[Role::Cause]),
            (Some(Asks::Means), None) => Shape::Asked(&[Role::Instrument]),
            _ => return None,
        };
        if kind.is_some() {
            // the kind is the subject, which the row binds
            let Some(nodes) = one else { return Some(true) };
            let time = nodes.last().map(class_of) == Some(Some(Class::Time));
            let group = !time && shape == Shape::Group;
            push(if time { Shape::When } else { shape }, nodes, items, ents)?;
            let item = items.last_mut()?;
            item.kind = true;
            item.asks = front.filter(|_| group);
        } else {
            push(shape, vec![Node::En(Ent::Asked)], items, ents)?;
            items.last_mut()?.asks = front;
        }
        Some(true)
    }

    /// The noun group of the kind the question word asks one of ("which axe", "what kind of bread").
    fn kind_asked(&self) -> Option<usize> {
        let kids = &self.tree.nodes[self.root].kids;
        let (first, rest) = kids.split_first()?;
        if self.tree.nodes[*first].sym != "WH" || Asks::of(&self.words[self.tree.nodes[*first].from]) != Some(Asks::Thing) {
            return None;
        }
        rest.iter().copied().find(|k| self.tree.nodes[*k].sym != "Sort").filter(|k| self.tree.nodes[*k].sym == "Np").filter(|k| self.root == 0 || self.phrases.contains(k))
    }

    /// What the event needs and the line leaves to the hearer is unknown: from whom, to whom, where; in a question also what was
    /// told, and of a telling whom it is told to is enough ("Do not tell the smith."). What is done, given or said is no such role:
    /// without it the clause is cut short, and stays without its message.
    fn complete(&self, way: &mut Bound, from: usize) {
        for need in legend::signature(way.concept).needs {
            let told = way.class == Some(frames::VerbClass::Communication) && way.roles.iter().any(|(r, _)| *r == Role::Recipient);
            // "Have you ever stolen from the inn?": anything at all
            let placed = way.roles.iter().any(|(k, _)| matches!(k, Role::Source | Role::Place));
            let open = |r: &Role| matches!(r, Role::Recipient | Role::Source | Role::Goal | Role::Place) || ((self.asks || told) && need == [Role::Topic]) || (way.class == Some(frames::VerbClass::Consumption) && *r == Role::Theme) || (self.asks && *r == Role::Patient) || (self.asks && *r == Role::Theme && placed);
            if need.iter().any(|r| way.roles.iter().any(|(k, _)| k == r)) || !need.iter().all(open) {
                continue;
            }
            let Ok(id) = u8::try_from(from + way.nodes.len() + 1) else { return };
            way.nodes.push(Node::En(Ent::Unknown));
            way.roles.push((need[0], NodeId(id)));
        }
    }
}

impl Recipe {
    pub(in crate::english::graph) fn binds_clause(&self) -> bool {
        self.clause
    }

    /// The modal of the clause, when the head takes the modality from it (`m=@PATH`).
    pub(in crate::english::graph) fn modal<'a>(&self, tree: &Tree, words: &'a [Word]) -> Option<&'a str> {
        match ent::words_at(self.attrs.modal.as_ref()?, tree, words) {
            Found::Words([modal]) => Some(&modal.text),
            _ => None,
        }
    }

    /// Whether the modal of the clause says what would be ("would"), and not what is to be.
    pub(in crate::english::graph) fn supposes(&self, tree: &Tree, words: &[Word]) -> bool {
        self.attrs.modal.as_ref().is_some_and(|path| matches!(ent::words_at(path, tree, words), Found::Words([modal]) if marked(modal, "MOD", "unreal")))
    }
}

/// "I would love a bowl of soup.", "Would you like to come?": to like a thing that is only supposed is to want it now.
pub(super) fn wished(way: &mut Bound, attrs: &mut Attrs) {
    let Some(want) = legend::concept("Want").filter(|_| legend::name_of(way.concept) == "Like") else { return };
    way.concept = want;
    way.roles.iter_mut().filter(|(r, _)| *r == Role::Patient).for_each(|(r, _)| *r = Role::Theme);
    attrs.tense = Some((Tense::Now, None));
}

/// The tense and the modality the modal of a clause says; none for one that says neither ("shall"). What would be is to come.
fn modal(word: &Word) -> Option<(Tense, Modality)> {
    let said = [
        ("can", Tense::Now, Modality::Can),
        ("may", Tense::Now, Modality::May),
        ("must", Tense::Now, Modality::Must),
        ("should", Tense::Now, Modality::Should),
        ("fut", Tense::Future, Modality::None),
        ("unreal", Tense::Future, Modality::None),
    ];
    said.into_iter().find(|(feature, ..)| marked(word, "MOD", feature)).map(|(_, tense, modality)| (tense, modality))
}

/// The attributes with what the modal of the clause says.
pub(super) fn under(word: &Word, attrs: Attrs) -> Option<Attrs> {
    let (tense, modality) = modal(word)?;
    Some(Attrs { tense: Some((tense, None)), modality, ..attrs })
}

fn plain(concept: Concept) -> Node {
    Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false })
}

/// Puts what a quality is measured by on the quality of that degree at the node `of`.
fn measured(at: usize, nodes: Vec<Node>, ents: &mut Vec<Node>) -> Option<()> {
    ents.extend(nodes);
    let by = NodeId(u8::try_from(ents.len()).ok()?);
    let Some(Node::En(Ent::Desc { of, .. })) = ents.get_mut(at.checked_sub(1)?) else { return None };
    *of = Some(by);
    Some(())
}

/// "He will be cold.": the subject of "be" is what is so, not one who does a thing; to be back is to have come back ("I will be back
/// tomorrow.").
fn be(items: &mut Vec<Item>, held: &mut Vec<(Role, NodeId)>, ents: &[Node], within: bool, out: &mut Vec<Bound>) {
    if let Some(at) = items.iter().position(|i| i.shape == Shape::Adverb("open".to_string())) {
        let house = |n: &Node| matches!(n, Node::En(Ent::Name(_) | Ent::Addressee | Ent::Unknown)) || class_of(n) == Some(Class::Place);
        let shuts = held.iter().any(|(r, id)| matches!(r, Role::Theme | Role::Agent) && ents.get(usize::from(id.0).wrapping_sub(1)).is_some_and(house));
        if let (true, Some(concept)) = (shuts, legend::concept("BusinessOpen")) {
            items.remove(at);
            held.iter_mut().filter(|(r, _)| *r == Role::Agent).for_each(|(r, _)| *r = Role::Theme);
            ways(&[], items, None, concept, out);
        }
        return;
    }
    let back = items.iter().position(|i| i.shape == Shape::Adverb("back".to_string()));
    if let Some(at) = back {
        items.remove(at);
    } else if let Some(subject) = held.iter_mut().find(|(r, _)| *r == Role::Agent) {
        subject.0 = Role::Theme;
    }
    // "What is the mayor's name?": of a thing named by its owner one asks what it is, and so does a question within a clause ("who you are")
    let owned = within || held.iter().any(|(r, id)| *r == Role::Theme && matches!(ents.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Desc { of: Some(_), .. }))));
    if let (true, Some(asked)) = (owned, items.iter_mut().find(|i| i.shape == Shape::Group && matches!(i.asks, Some(Asks::Thing | Asks::Person)))) {
        asked.shape = Shape::Quality;
    } else if let (Some(who), Some(subject)) = (items.iter().position(|i| i.shape == Shape::Group && i.asks == Some(Asks::Person)), held.iter().position(|(r, id)| *r == Role::Theme && matches!(ents.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Desc { count: None, .. }))))) {
        // "Who is that man over there?": which one it is that is so
        held[subject].0 = Role::Quality;
        held.push((Role::Theme, items.remove(who).node));
    }
    // "in the room next to the kitchen": beside another place, nearness says which one that is (parts::one_place)
    let placed = |i: &Item| matches!(&i.shape, Shape::Prep(p) if p != "near" && PLACING.contains(&p.as_str())) && i.asks.is_none();
    if let Some(at) = items.iter().position(placed) {
        items[at + 1..].iter_mut().filter(|i| i.shape == Shape::Prep("near".to_string())).for_each(|i| i.shape = Shape::Prep("beside".to_string()));
    }
    // "Are you happy with your life here?": what one is so about has no place in the message, and one who talks is so where one talks
    let about = |i: &Item| i.shape == Shape::Prep("with".to_string()) && !i.someone() && i.asks.is_none();
    if items.iter().any(|i| i.shape == Shape::Quality && i.asks.is_none()) && items.iter().any(about) {
        let talks = held.iter().any(|(r, id)| *r == Role::Theme && matches!(ents.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Speaker | Ent::Addressee))));
        items.retain(|i| !about(i) && !(talks && i.shape == Shape::There));
    }
    // "This axe is mine.": it belongs to the speaker
    let whose = items.iter().position(|i| i.shape == Shape::Whose);
    if let Some(at) = whose {
        held.push((Role::Recipient, items.remove(at).node));
    }
    // "The bread is for the smith.": it is to be that one's
    let meant = |i: &Item| i.shape == Shape::Prep("for".to_string()) && if i.asks.is_some() { i.asks == Some(Asks::Person) } else { i.someone() };
    if let (true, [only]) = (back.is_none() && whose.is_none(), items.as_mut_slice()) {
        if meant(only) {
            held.push((Role::Recipient, only.node));
            items.clear();
            out.extend(legend::concept("Belong").map(|concept| Bound { concept, roles: Vec::new(), nodes: Vec::new(), class: None, purpose: None, small: false, which: None, at: None }));
            return;
        }
    }
    if let Some(concept) = legend::concept(if back.is_some() { "Come" } else if whose.is_some() { "Belong" } else { "Be" }) {
        let from = out.len();
        ways(&[], items, None, concept, out);
        // "I am here to work.", "Is the water good to drink?": what one is there or a thing is good for
        // "Is it safe to walk there?": the walking is what is safe, and nothing the talk has named
        let nothing = items.iter().any(|i| i.shape == Shape::Quality) && held.iter().any(|(r, id)| *r == Role::Theme && matches!(ents.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Unknown))));
        if let (true, Some(at)) = (out.len() == from && items.len() > 1, items.iter().position(|i| i.shape == Shape::Told(frames::Comp::ToInf))) {
            let mut main = items.clone();
            let purpose = main.remove(at).node;
            ways(&[], &main, None, concept, out);
            let seem = legend::concept("Seem").filter(|_| nothing);
            for way in &mut out[from..] {
                match seem {
                    Some(seem) => {
                        way.concept = seem;
                        way.roles.push((Role::Topic, purpose));
                    }
                    None => way.purpose = Some(purpose),
                }
            }
        }
    }
}

/// How many words before a time say which end of it is meant ("the end of", "the middle of").
fn ends_of_time(said: &[Word]) -> usize {
    let part = matches!(said, [the, end, of, ..] if has(the, "DET") && matches!(end.text.as_str(), "end" | "start" | "beginning" | "middle") && of.text == "of");
    let time = said.last().and_then(|w| group::noun(&w.text)).and_then(|(c, _)| legend::get(c)).is_some_and(|e| e.class == Class::Time);
    if part && time { 3 } else { 0 }
}

/// Whether an event has its doer and nothing else but what any deed may take.
fn lone_doer(concept: Concept) -> bool {
    let sig = legend::signature(concept);
    sig.may.iter().chain(sig.needs.iter().flatten()).all(|r| *r == Role::Agent || crate::english::any_deed(*r))
}

/// "The bread was stolen by a boy.": in a passive, a phrase with "by" that names someone is the doer the row leaves unknown.
fn done_by(items: &mut Vec<Item>, held: &mut [(Role, NodeId)], ents: &[Node]) {
    let Some(agent) = held.iter_mut().find(|(r, id)| *r == Role::Agent && matches!(ents.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Unknown)))) else { return };
    let doer = |i: &Item| i.shape == Shape::Prep("by".to_string()) && (i.someone() || i.class() == Some(Class::Animal));
    if let Some(at) = items.iter().position(doer) {
        agent.1 = items.remove(at).node;
    }
}

#[cfg(test)]
#[path = "bind_clause_tests.rs"]
mod clause_tests;
#[cfg(test)]
#[path = "bind_told_tests.rs"]
mod told_tests;
