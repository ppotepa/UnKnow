//! A learned form of question bound to the structure of the line it stands for (docs/lingua.md 22.16, packet B07B).
//!
//! A person who met "Fancy a drink?" and was told it means "Do you want a drink?" holds a rule: the pattern `fancy {x}` and the
//! canonical line `Do you want {x}?`. [`bind`] reads the canonical line with the noun group it was taught with and keeps what
//! that line is as a message: its act, its event, its attributes, its roles and the one role the group fills (the slot, with
//! the kind of thing that fills it). [`Bound::say`] then words a fresh message of the same shape in the learned form, and
//! says nothing for a message that differs in more than the filler of the slot.
//!
//! Only the surface of a line may change: a form is bound only to a plain question (the act `AskIf`, so that it grants,
//! orders and offers nothing), with no negation, no modality and a single entity for its slot. A message that differs from the
//! bound one in polarity, modality, time, the number of the thing, the roles it has or their order, or the party in another
//! role, is [`Reject`]ed with the one reason; so is a filler of another kind of thing than the one taught (a person or a
//! place for a thing). The families of `families.txt` are read, never written: when the event of the form has a family, the
//! slot must be a role that family's view carries, and its kind must take the filler's. No rule is run and nothing recurses:
//! the rule's pattern and canonical line are used once, as text with one slot.

use super::Hypothesis;
use crate::english::families::{families, Kind};
use crate::english::intents::match_extra;
use crate::english::{read, speech, LanguageContext, Register, Variation};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Act, Attrs, Concept, Ent, Message, Modality, Node, Role};

/// Why a form is not bound to a line, or a message is not said in a form.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reject {
    /// The line or the message is not read as one clean message with an event at its root.
    Unread,
    /// The rule has no single `{x}`, or the line has no one entity for it, or the entity is of another shape (a possessed thing).
    Slot,
    /// Not a plain question: any other act would grant, order, offer or tell something the rule's surface does not say.
    Act(Act),
    /// The message is of another event than the one the form was bound to.
    Event(Concept),
    /// Negated where the form is not, or the other way round.
    Polarity,
    /// A modality (can, may, must, should, intend) where the form has another.
    Modality,
    /// Another tense or aspect.
    Time,
    /// Another number of the thing: a count, a kind in the plural, an amount.
    Quantity,
    /// The roles are the form's, in another order.
    RoleOrder,
    /// A role added or dropped.
    Roles,
    /// Another party in a role besides the slot.
    Role(Role),
    /// The filler is of another kind of thing than the form was taught with (`found` is none for a concept of no kind).
    Filler { wanted: Kind, found: Option<Kind> },
    /// The event's family does not carry the slot, or its kind does not take the filler's.
    Family,
    /// The realiser words the message in another shape than the canonical line, so the learned surface does not stand for it.
    Wording,
    /// The learned form, read back, is not the line it was made of.
    RoundTrip,
}

/// A learned form bound to the line it was taught with.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Bound {
    /// The surface, with `{x}` for the filler: `fancy {x}`.
    pub pattern: String,
    /// The line it stands for, with `{x}`: `Do you want {x}?`.
    pub canonical: String,
    /// The act of the line: always a plain question.
    pub act: Act,
    /// The event of the line.
    pub event: Concept,
    /// The role the filler has in the event.
    pub role: Role,
    /// The kind of thing the filler was taught as.
    pub kind: Kind,
    /// The family of the event, when `families.txt` has one that views it.
    pub family: Option<String>,
    /// The canonical line read with the taught group.
    skeleton: Message,
}

/// The thing a filler names: a concept of the legend, or an entry of the graph of the world that the legend has no name for
/// ("a drink": the reader takes the word from the graph as an `Ent::Entry`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Named {
    Concept(Concept),
    Entry(u32),
}

/// What of an entity a form compares: what it names, the number it has, and whether it is spoken of as a kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Shape {
    named: Named,
    count: Option<u16>,
    kind: bool,
}

/// The kind of thing a concept names, as the families type their roles.
fn kind_of(concept: Concept) -> Option<Kind> {
    match legend::get(concept).map(|e| e.class)? {
        Class::Person | Class::Trade => Some(Kind::Person),
        Class::Place => Some(Kind::Place),
        Class::Animal => Some(Kind::Animal),
        Class::Thing | Class::Material => Some(Kind::Goods),
        _ => None,
    }
}

/// The kind of thing an entry of the graph is, by the tree it stands in: a person, a creature, a place, or an object (a thing
/// that is held, made, eaten or drunk).
fn entry_kind(key: u32) -> Option<Kind> {
    let g = worldgraph::graph();
    let node = g.by_key(key)?;
    [("person", Kind::Person), ("creature", Kind::Animal), ("place", Kind::Place), ("object", Kind::Goods)]
        .into_iter()
        .find(|(root, _)| g.under(node, root))
        .map(|(_, kind)| kind)
}

/// The kind of thing a filler names.
fn kind_named(named: Named) -> Option<Kind> {
    match named {
        Named::Concept(c) => kind_of(c),
        Named::Entry(key) => entry_kind(key),
    }
}

/// Whether a family role of kind `role` takes a filler of kind `found` ("being" takes a person or an animal).
fn takes(role: Kind, found: Kind) -> bool {
    role == found || (role == Kind::Being && matches!(found, Kind::Person | Kind::Animal))
}

/// The one message a line is read as, when it is read whole and clean.
fn message_of(line: &str, cx: &LanguageContext) -> Result<Message, Reject> {
    let analysis = read::analyze(line, cx);
    if !analysis.unknown.is_empty() || analysis.unsupported.is_some() {
        return Err(Reject::Unread);
    }
    let reading = analysis.readings.first().filter(|r| r.confidence >= 50).ok_or(Reject::Unread)?;
    let message = speech::heard(reading).0;
    message.validate().map_err(|_| Reject::Unread)?;
    Ok(message)
}

/// The event, the attributes and the roles at the root of a message.
fn root(m: &Message) -> Result<(Concept, Attrs, &[(Role, crate::mcl::NodeId)]), Reject> {
    match m.nodes.first() {
        Some(Node::Ev { concept, attrs, roles }) => Ok((*concept, *attrs, roles.as_slice())),
        _ => Err(Reject::Unread),
    }
}

/// The shape of the entity that fills a role of the root, when it is a described thing or a kind.
fn filler(m: &Message, role: Role) -> Result<Shape, Reject> {
    let (_, _, roles) = root(m)?;
    let (_, id) = roles.iter().find(|(r, _)| *r == role).ok_or(Reject::Slot)?;
    match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Desc { concept, count, of: None, .. })) => Ok(Shape { named: Named::Concept(*concept), count: *count, kind: false }),
        Some(Node::En(Ent::Kind(concept))) => Ok(Shape { named: Named::Concept(*concept), count: None, kind: true }),
        Some(Node::En(Ent::Entry(key))) => Ok(Shape { named: Named::Entry(*key), count: None, kind: false }),
        _ => Err(Reject::Slot),
    }
}

/// Binds a rule (`pattern`, `canonical`, each with one `{x}`) to the line made of the canonical line and `group`, the noun group
/// the rule was taught with ("a drink"): the line must read as one plain question about an event, positive, with no modality,
/// and one entity in one role for the slot. The town calls it again from its stored rule and the group it was taught with.
pub fn bind(pattern: &str, canonical: &str, group: &str, cx: &LanguageContext) -> Result<Bound, Reject> {
    if pattern.matches("{x}").count() != 1 || canonical.matches("{x}").count() != 1 || group.trim().is_empty() {
        return Err(Reject::Slot);
    }
    let skeleton = message_of(&canonical.replace("{x}", group.trim()), cx)?;
    if skeleton.act != Act::AskIf {
        return Err(Reject::Act(skeleton.act));
    }
    let (event, attrs, roles) = root(&skeleton)?;
    if attrs.negative {
        return Err(Reject::Polarity);
    }
    if attrs.modality != Modality::None {
        return Err(Reject::Modality);
    }
    // the slot is the one role whose node is a described thing or a kind; the parties are entities of the talk
    let slots: Vec<Role> = roles.iter().map(|(r, _)| *r).filter(|r| filler(&skeleton, *r).is_ok()).collect();
    let [role] = slots.as_slice() else { return Err(Reject::Slot) };
    let shape = filler(&skeleton, *role)?;
    let kind = kind_named(shape.named).ok_or(Reject::Filler { wanted: Kind::Goods, found: None })?;
    let family = match families().view_of_concept(event) {
        None => None,
        Some(view) => {
            let carried = families().carried(view, *role).ok_or(Reject::Family)?;
            if !takes(families().role_kind(carried), kind) {
                return Err(Reject::Family);
            }
            Some(families().family_name(view).to_string())
        }
    };
    Ok(Bound { pattern: pattern.to_string(), canonical: canonical.to_string(), act: skeleton.act, event, role: *role, kind, family, skeleton })
}

impl Hypothesis {
    /// The guess bound to the line it was made of ([`bind`]); a guess that does not bind is not one to ask about.
    pub fn bind(&self, cx: &LanguageContext) -> Result<Bound, Reject> {
        bind(&self.pattern, &self.canonical, &self.group, cx)
    }
}

/// The guesses at what a new form of question means ([`super::hypotheses`]) that bind, each with its binding.
pub fn safe_hypotheses(text: &str, cx: &LanguageContext) -> Vec<(Hypothesis, Bound)> {
    super::hypotheses(text, cx).into_iter().filter_map(|h| h.bind(cx).ok().map(|b| (h, b))).collect()
}

impl Bound {
    /// Whether a message is the bound one with another filler of the slot, and the concept of that filler when it is. The
    /// reason of the first difference otherwise: act, event, polarity, modality, time, roles, parties, number, kind.
    pub fn check(&self, m: &Message) -> Result<Concept, Reject> {
        if m.act != self.act {
            return Err(Reject::Act(m.act));
        }
        let (event, attrs, roles) = root(m)?;
        let (_, mine, mine_roles) = root(&self.skeleton)?;
        if event != self.event {
            return Err(Reject::Event(event));
        }
        if attrs.negative != mine.negative {
            return Err(Reject::Polarity);
        }
        if attrs.modality != mine.modality {
            return Err(Reject::Modality);
        }
        if attrs.tense != mine.tense || attrs.aspect != mine.aspect {
            return Err(Reject::Time);
        }
        let (said, held): (Vec<Role>, Vec<Role>) = (roles.iter().map(|r| r.0).collect(), mine_roles.iter().map(|r| r.0).collect());
        if said != held {
            let same_set = said.len() == held.len() && said.iter().all(|r| held.contains(r));
            let amount = said.iter().chain(held.iter()).any(|r| *r == Role::Amount && said.contains(r) != held.contains(r));
            return Err(if same_set {
                Reject::RoleOrder
            } else if amount {
                Reject::Quantity
            } else {
                Reject::Roles
            });
        }
        for (role, id) in roles.iter().filter(|(r, _)| *r != self.role) {
            let theirs = mine_roles.iter().find(|(r, _)| r == role).map(|(_, i)| *i).ok_or(Reject::Roles)?;
            if m.nodes.get(usize::from(id.0)) != self.skeleton.nodes.get(usize::from(theirs.0)) {
                return Err(Reject::Role(*role));
            }
        }
        let (now, taught) = (filler(m, self.role)?, filler(&self.skeleton, self.role)?);
        if now.count != taught.count || now.kind != taught.kind {
            return Err(Reject::Quantity);
        }
        let found = kind_named(now.named);
        if found != Some(self.kind) {
            return Err(Reject::Filler { wanted: self.kind, found });
        }
        // an entry the legend does not name has no concept to hand on: it fits the shape but is not a filler to say
        match now.named {
            Named::Concept(concept) => Ok(concept),
            Named::Entry(_) => Err(Reject::Slot),
        }
    }

    /// A message of the bound shape worded in the learned form: "Fancy a loaf?" for the question of a loaf. The message is
    /// [`check`](Bound::check)ed first and the plain wording of the realiser must be the canonical line around the filler;
    /// then the filler's words go into the pattern, and the pattern read forwards must give the plain wording back.
    pub fn say(&self, m: &Message, cx: &LanguageContext) -> Result<String, Reject> {
        self.check(m)?;
        let plain = speech::realize_message(m, Register::Plain, cx, Variation::default(), 0).ok_or(Reject::Wording)?.text;
        let (head, tail) = self.canonical.split_once("{x}").ok_or(Reject::Slot)?;
        let group = plain
            .strip_prefix(head)
            .and_then(|rest| rest.strip_suffix(tail))
            .map(str::trim)
            .filter(|g| !g.is_empty())
            .ok_or(Reject::Wording)?;
        let said = self.pattern.replace("{x}", group);
        let mark = tail.trim_end().chars().last().filter(|c| matches!(c, '?' | '.' | '!')).unwrap_or('?');
        let body = said.trim().trim_end_matches(['?', '.', '!']);
        let mut letters = body.chars();
        let first = letters.next().ok_or(Reject::Slot)?;
        let line = format!("{}{}{mark}", first.to_uppercase(), letters.as_str());
        // the rule read forwards gives the plain wording back (compared without case and marks, as the rule reads)
        let plain_words = |s: &str| s.trim().trim_end_matches(['?', '.', '!']).to_lowercase();
        let back = match_extra(&plain_words(&line), &[(self.pattern.clone(), self.canonical.clone())]);
        if back.as_deref().map(plain_words) != Some(plain_words(&plain)) {
            return Err(Reject::RoundTrip);
        }
        Ok(line)
    }
}

#[cfg(test)]
mod tests;
