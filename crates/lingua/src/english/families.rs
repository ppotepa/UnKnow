//! Families of events and the senses that view them, as checked data (docs/lingua.md section 22).
//!
//! `languages/en/families.txt` says which words are views of the same event and which role each side
//! has. It is read once into sorted tables ([`families`]); lookups borrow from them and allocate
//! nothing. Nothing in the game uses it yet.
//!
//! Reading checks the file against the rest of the language: a view's event and roles against the
//! MCL legend and its signature, a sense's lemma against the lexicon of `entry.rs`. An error names
//! the line and the reason ([`Error`]).
//!
//! `Buy` and `Sell` are two views of one exchange, not synonyms. [`Families::other_view`] writes a
//! message again from the converse view and gives none when a side would be lost.

use std::fmt;
use std::sync::OnceLock;

use super::entry::{self, Register};
use super::morph::Cat;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Concept, Message, Node, Role};

/// The kind of a family role, and of the child an attachment takes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind {
    Person,
    Goods,
    Money,
    Place,
    Being,
    Animal,
}

impl Kind {
    const NAMES: [&'static str; 6] = ["person", "goods", "money", "place", "being", "animal"];
    const ALL: [Kind; 6] = [Kind::Person, Kind::Goods, Kind::Money, Kind::Place, Kind::Being, Kind::Animal];
    /// The name in the data file.
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
    /// The kind of a name.
    pub fn from_name(s: &str) -> Option<Kind> {
        Self::NAMES.iter().position(|n| *n == s).map(|i| Self::ALL[i])
    }
}

/// A view: an index into [`Families`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ViewId(pub u16);

/// A role of a family: an index into [`Families`], unique across families.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RoleId(pub u16);

/// Why a line of the file is refused.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reason {
    /// The line is not of the form of its record.
    Syntax(&'static str),
    /// A concept that is not in the legend.
    UnknownConcept(String),
    /// A concept of the legend that is not an event.
    NotAnEvent(String),
    /// A word that is not an MCL role.
    UnknownRole(String),
    /// An MCL role the signature of the event does not allow.
    RoleNotAllowed { concept: String, role: String },
    /// A family, view, family role or kind that was not declared.
    Unknown { what: &'static str, name: String },
    /// A name declared twice.
    Duplicate { what: &'static str, name: String },
    /// A lemma the lexicon does not know as a verb.
    UnknownLemma(String),
    /// A family role that no view carries and that is not `loose`.
    RoleWithoutCarrier(String),
    /// Two attachments with the same view, preposition and child type, and different roles.
    ConflictingAttachment { prep: String, child: Kind },
    /// The child type of an attachment is not the kind of its role.
    KindMismatch { role: String },
}

/// A refused file: the line (from 1) and the reason.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Error {
    pub line: usize,
    pub reason: Reason,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "families line {}: ", self.line)?;
        match &self.reason {
            Reason::Syntax(s) => write!(f, "{s}"),
            Reason::UnknownConcept(c) => write!(f, "unknown legend concept {c}"),
            Reason::NotAnEvent(c) => write!(f, "{c} is not an event"),
            Reason::UnknownRole(r) => write!(f, "unknown role {r}"),
            Reason::RoleNotAllowed { concept, role } => write!(f, "{concept} does not allow the role {role}"),
            Reason::Unknown { what, name } => write!(f, "unknown {what} {name}"),
            Reason::Duplicate { what, name } => write!(f, "{what} {name} declared twice"),
            Reason::UnknownLemma(l) => write!(f, "the lexicon has no verb {l}"),
            Reason::RoleWithoutCarrier(r) => write!(f, "family role {r} has no carrier in any view"),
            Reason::ConflictingAttachment { prep, child } => {
                write!(f, "two roles for {prep} with a {} child", child.name())
            }
            Reason::KindMismatch { role } => write!(f, "the child type is not the kind of role {role}"),
        }
    }
}

/// A role of a family.
#[derive(Clone, Debug)]
struct RoleDef {
    family: u16,
    name: String,
    kind: Kind,
    loose: bool,
}

#[derive(Clone, Debug)]
struct FamilyDef {
    name: String,
    line: usize,
}

#[derive(Clone, Debug)]
struct ViewDef {
    name: String,
    family: u16,
    concept: Concept,
    /// The MCL role that carries each family role, in the order of MCL roles.
    carriers: Vec<(Role, RoleId)>,
    converse: Option<ViewId>,
}

impl ViewDef {
    fn role_of_mcl(&self, role: Role) -> Option<RoleId> {
        self.carriers.iter().find(|(r, _)| *r == role).map(|(_, f)| *f)
    }
    fn mcl_of_role(&self, role: RoleId) -> Option<Role> {
        self.carriers.iter().find(|(_, f)| *f == role).map(|(r, _)| *r)
    }
}

/// A lemma and the view it names.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sense {
    pub lemma: String,
    pub view: ViewId,
    /// A register the file states; none means the lexicon's.
    pub register: Option<Register>,
}

/// What a preposition with a child of a kind fills in a view.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Attachment {
    pub view: ViewId,
    pub prep: String,
    pub child: Kind,
    pub role: RoleId,
    /// False when the view has no MCL role for the family role: the attachment is declared and a
    /// message cannot say it. It is never relabelled to another role.
    pub projectable: bool,
}

/// The families of the file, read once.
#[derive(Clone, Debug, Default)]
pub struct Families {
    immediate: Option<Projection>,
    families: Vec<FamilyDef>,
    roles: Vec<RoleDef>,
    views: Vec<ViewDef>,
    /// Sorted by lemma.
    senses: Vec<Sense>,
    /// Sorted by view, preposition, child type.
    attachments: Vec<Attachment>,
}

#[derive(Clone, Debug)]
struct Projection {
    events: Vec<Concept>,
    conditions: Vec<Condition>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Condition { Positive, Present, NoAspect, NoModality, NoTimeRoles }

impl Condition {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "polarity=positive" => Self::Positive,
            "tense=present" => Self::Present,
            "aspect=unspecified" => Self::NoAspect,
            "modality=none" => Self::NoModality,
            "temporal_constraints=empty" => Self::NoTimeRoles,
            _ => return None,
        })
    }

    fn accepts(self, attrs: &crate::mcl::Attrs, roles: &[(Role, crate::mcl::NodeId)]) -> bool {
        match self {
            Self::Positive => !attrs.negative,
            Self::Present => matches!(attrs.tense, None | Some((crate::mcl::Tense::Now, None | Some(0)))),
            Self::NoAspect => attrs.aspect.is_none(),
            Self::NoModality => attrs.modality == crate::mcl::Modality::None,
            Self::NoTimeRoles => !roles.iter().any(|(role, _)| matches!(role, Role::Time | Role::Until)),
        }
    }
}

fn fail<T>(line: usize, reason: Reason) -> Result<T, Error> {
    Err(Error { line, reason })
}

fn register_of(s: &str) -> Option<Register> {
    match s {
        "neutral" => Some(Register::Neutral),
        "formal" => Some(Register::Formal),
        "informal" => Some(Register::Informal),
        "slang" => Some(Register::Slang),
        _ => None,
    }
}

impl Families {
    /// Reads the text of a file and checks it.
    pub fn parse(text: &str) -> Result<Families, Error> {
        let mut f = Families::default();
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let body = raw.split('#').next().unwrap_or("");
            let words: Vec<&str> = body.split_whitespace().collect();
            let Some((head, rest)) = words.split_first() else { continue };
            match *head {
                "family" => f.add_family(line, rest)?,
                "projection" => f.add_projection(line, rest)?,
                "view" => f.add_view(line, rest)?,
                "converse" => f.add_converse(line, rest)?,
                "sense" => f.add_sense(line, rest)?,
                "attach" => f.add_attachment(line, rest)?,
                _ => return fail(line, Reason::Syntax("unknown record")),
            }
        }
        for (r, role) in f.roles.iter().enumerate() {
            let carried = f.views.iter().any(|v| v.carriers.iter().any(|(_, c)| c.0 as usize == r));
            if !carried && !role.loose {
                let line = f.families[role.family as usize].line;
                return fail(line, Reason::RoleWithoutCarrier(role.name.clone()));
            }
        }
        f.senses.sort_by(|a, b| a.lemma.cmp(&b.lemma));
        f.attachments.sort_by(|a, b| (a.view, a.prep.as_str(), a.child).cmp(&(b.view, b.prep.as_str(), b.child)));
        Ok(f)
    }

    fn family_named(&self, name: &str) -> Option<u16> {
        self.families.iter().position(|x| x.name == name).map(|i| i as u16)
    }

    fn add_projection(&mut self, line: usize, rest: &[&str]) -> Result<(), Error> {
        let ["immediate_transaction", "events", body @ ..] = rest else {
            return fail(line, Reason::Syntax("expected projection immediate_transaction events CONCEPT ... requires CONDITION ..."));
        };
        if self.immediate.is_some() {
            return fail(line, Reason::Duplicate { what: "projection", name: rest[0].into() });
        }
        let Some(split) = body.iter().position(|&word| word == "requires") else {
            return fail(line, Reason::Syntax("projection needs requires"));
        };
        let mut events = Vec::new();
        for &name in &body[..split] {
            let Some(event) = legend::concept(name) else { return fail(line, Reason::UnknownConcept(name.into())) };
            if legend::entry(event).class != Class::Event { return fail(line, Reason::NotAnEvent(name.into())); }
            if events.contains(&event) { return fail(line, Reason::Duplicate { what: "projection event", name: name.into() }); }
            events.push(event);
        }
        let mut conditions = Vec::new();
        for &name in &body[split + 1..] {
            let Some(rule) = Condition::parse(name) else { return fail(line, Reason::Unknown { what: "projection condition", name: name.into() }) };
            if conditions.contains(&rule) { return fail(line, Reason::Duplicate { what: "projection condition", name: name.into() }); }
            conditions.push(rule);
        }
        if events.is_empty() || conditions.is_empty() {
            return fail(line, Reason::Syntax("projection requires at least one event and one condition"));
        }
        self.immediate = Some(Projection { events, conditions });
        Ok(())
    }

    /// Classifies an event for a question about a current transaction. World authorization is separate.
    pub fn immediate_transaction(&self, event: &Node) -> bool {
        let Node::Ev { concept, attrs, roles } = event else { return false };
        self.immediate.as_ref().is_some_and(|p| p.events.contains(concept) && p.conditions.iter().all(|rule| rule.accepts(attrs, roles)))
    }

    fn role_in(&self, family: u16, name: &str) -> Option<RoleId> {
        self.roles.iter().position(|r| r.family == family && r.name == name).map(|i| RoleId(i as u16))
    }

    fn add_family(&mut self, line: usize, rest: &[&str]) -> Result<(), Error> {
        let Some((name, roles)) = rest.split_first() else {
            return fail(line, Reason::Syntax("family needs a name"));
        };
        if self.family_named(name).is_some() {
            return fail(line, Reason::Duplicate { what: "family", name: name.to_string() });
        }
        let family = self.families.len() as u16;
        self.families.push(FamilyDef { name: name.to_string(), line });
        for spec in roles {
            let parts: Vec<&str> = spec.split(':').collect();
            let loose = match parts.get(2) {
                None => false,
                Some(&"loose") if parts.len() == 3 => true,
                Some(_) => return fail(line, Reason::Syntax("a family role is name:kind or name:kind:loose")),
            };
            if parts.len() < 2 {
                return fail(line, Reason::Syntax("a family role is name:kind or name:kind:loose"));
            }
            let Some(kind) = Kind::from_name(parts[1]) else {
                return fail(line, Reason::Unknown { what: "kind", name: parts[1].to_string() });
            };
            if self.role_in(family, parts[0]).is_some() {
                return fail(line, Reason::Duplicate { what: "role", name: parts[0].to_string() });
            }
            self.roles.push(RoleDef { family, name: parts[0].to_string(), kind, loose });
        }
        Ok(())
    }

    fn add_view(&mut self, line: usize, rest: &[&str]) -> Result<(), Error> {
        let (name, concept_name, family_name, pairs) = match rest {
            [name, "family", family, "event", concept, pairs @ ..] => (*name, *concept, *family, pairs),
            _ => return fail(line, Reason::Syntax("view NAME family FAMILY event CONCEPT role=role ...")),
        };
        if self.views.iter().any(|v| v.name == name) {
            return fail(line, Reason::Duplicate { what: "view", name: name.to_string() });
        }
        let Some(family) = self.family_named(family_name) else {
            return fail(line, Reason::Unknown { what: "family", name: family_name.to_string() });
        };
        let Some(concept) = legend::concept(concept_name) else {
            return fail(line, Reason::UnknownConcept(concept_name.to_string()));
        };
        if legend::entry(concept).class != Class::Event {
            return fail(line, Reason::NotAnEvent(concept_name.to_string()));
        }
        if self.views.iter().any(|v| v.concept == concept) {
            return fail(line, Reason::Duplicate { what: "event", name: concept_name.to_string() });
        }
        let sig = legend::signature(concept);
        let mut carriers: Vec<(Role, RoleId)> = Vec::new();
        for pair in pairs {
            let Some((mcl, own)) = pair.split_once('=') else {
                return fail(line, Reason::Syntax("a carrier is mclrole=familyrole"));
            };
            let Some(role) = Role::from_name(mcl) else {
                return fail(line, Reason::UnknownRole(mcl.to_string()));
            };
            let allowed = matches!(role, Role::Time | Role::Place | Role::Until)
                || sig.may.contains(&role)
                || sig.needs.iter().any(|alt| alt.contains(&role));
            if !allowed {
                return fail(line, Reason::RoleNotAllowed { concept: concept_name.to_string(), role: mcl.to_string() });
            }
            let Some(id) = self.role_in(family, own) else {
                return fail(line, Reason::Unknown { what: "family role", name: own.to_string() });
            };
            if carriers.iter().any(|(r, f)| *r == role || *f == id) {
                return fail(line, Reason::Duplicate { what: "carrier", name: pair.to_string() });
            }
            carriers.push((role, id));
        }
        carriers.sort_by_key(|(r, _)| *r);
        self.views.push(ViewDef { name: name.to_string(), family, concept, carriers, converse: None });
        Ok(())
    }

    fn add_converse(&mut self, line: usize, rest: &[&str]) -> Result<(), Error> {
        let [a, b] = rest else {
            return fail(line, Reason::Syntax("converse VIEW VIEW"));
        };
        let (Some(a), Some(b)) = (self.view_named(a), self.view_named(b)) else {
            let missing = if self.view_named(a).is_none() { a } else { b };
            return fail(line, Reason::Unknown { what: "view", name: missing.to_string() });
        };
        if a == b || self.views[a.0 as usize].family != self.views[b.0 as usize].family {
            return fail(line, Reason::Syntax("a converse is another view of the same family"));
        }
        if self.views[a.0 as usize].converse.is_some() || self.views[b.0 as usize].converse.is_some() {
            return fail(line, Reason::Duplicate { what: "converse", name: self.views[a.0 as usize].name.clone() });
        }
        self.views[a.0 as usize].converse = Some(b);
        self.views[b.0 as usize].converse = Some(a);
        Ok(())
    }

    fn add_sense(&mut self, line: usize, rest: &[&str]) -> Result<(), Error> {
        let (lemma, view_name, register) = match rest {
            [lemma, "view", view] => (*lemma, *view, None),
            [lemma, "view", view, "register", r] => match register_of(r) {
                Some(r) => (*lemma, *view, Some(r)),
                None => return fail(line, Reason::Unknown { what: "register", name: r.to_string() }),
            },
            _ => return fail(line, Reason::Syntax("sense LEMMA view VIEW [register R]")),
        };
        let Some(view) = self.view_named(view_name) else {
            return fail(line, Reason::Unknown { what: "view", name: view_name.to_string() });
        };
        if !entry::entries_for(lemma).any(|e| e.cat == Cat::Verb) {
            return fail(line, Reason::UnknownLemma(lemma.to_string()));
        }
        if self.senses.iter().any(|s| s.lemma == lemma) {
            return fail(line, Reason::Duplicate { what: "sense", name: lemma.to_string() });
        }
        self.senses.push(Sense { lemma: lemma.to_string(), view, register });
        Ok(())
    }

    fn add_attachment(&mut self, line: usize, rest: &[&str]) -> Result<(), Error> {
        let [view_name, prep, kind_name, role_name] = rest else {
            return fail(line, Reason::Syntax("attach VIEW PREPOSITION kind role"));
        };
        let Some(view) = self.view_named(view_name) else {
            return fail(line, Reason::Unknown { what: "view", name: view_name.to_string() });
        };
        let Some(child) = Kind::from_name(kind_name) else {
            return fail(line, Reason::Unknown { what: "kind", name: kind_name.to_string() });
        };
        let family = self.views[view.0 as usize].family;
        let Some(role) = self.role_in(family, role_name) else {
            return fail(line, Reason::Unknown { what: "family role", name: role_name.to_string() });
        };
        let required = self.roles[role.0 as usize].kind;
        if required != child && !(required == Kind::Being && matches!(child, Kind::Person | Kind::Animal)) {
            return fail(line, Reason::KindMismatch { role: role_name.to_string() });
        }
        if let Some(old) = self.attachments.iter().find(|a| a.view == view && a.prep == *prep && a.child == child) {
            let reason = if old.role == role {
                Reason::Duplicate { what: "attachment", name: format!("{prep} {kind_name}") }
            } else {
                Reason::ConflictingAttachment { prep: prep.to_string(), child }
            };
            return fail(line, reason);
        }
        let projectable = self.views[view.0 as usize].mcl_of_role(role).is_some();
        self.attachments.push(Attachment { view, prep: prep.to_string(), child, role, projectable });
        Ok(())
    }

    /// The view of a name.
    pub fn view_named(&self, name: &str) -> Option<ViewId> {
        self.views.iter().position(|v| v.name == name).map(|i| ViewId(i as u16))
    }

    /// The name of a view.
    pub fn view_name(&self, view: ViewId) -> &str {
        &self.views[view.0 as usize].name
    }

    /// The name of the family a view belongs to.
    pub fn family_name(&self, view: ViewId) -> &str {
        &self.families[self.views[view.0 as usize].family as usize].name
    }

    /// The legend concept of a view's event.
    pub fn concept(&self, view: ViewId) -> Concept {
        self.views[view.0 as usize].concept
    }

    /// The name of a family role.
    pub fn role_name(&self, role: RoleId) -> &str {
        &self.roles[role.0 as usize].name
    }

    /// The kind of a family role.
    pub fn role_kind(&self, role: RoleId) -> Kind {
        self.roles[role.0 as usize].kind
    }

    /// The family role an MCL role of a view carries.
    pub fn carried(&self, view: ViewId, role: Role) -> Option<RoleId> {
        self.views[view.0 as usize].role_of_mcl(role)
    }

    /// The MCL role that carries a family role in a view; none when the view cannot say it.
    pub fn carrier(&self, view: ViewId, role: RoleId) -> Option<Role> {
        self.views[view.0 as usize].mcl_of_role(role)
    }

    /// The other side of a view, if the file declares one.
    pub fn converse(&self, view: ViewId) -> Option<ViewId> {
        self.views[view.0 as usize].converse
    }

    /// The view of the event of a concept.
    pub fn view_of_concept(&self, concept: Concept) -> Option<ViewId> {
        self.views.iter().position(|v| v.concept == concept).map(|i| ViewId(i as u16))
    }

    /// The senses, sorted by lemma.
    pub fn senses(&self) -> &[Sense] {
        &self.senses
    }

    /// The attachments, sorted by view, preposition and child type.
    pub fn attachments(&self) -> &[Attachment] {
        &self.attachments
    }

    /// The sense of a lemma.
    pub fn sense(&self, lemma: &str) -> Option<&Sense> {
        self.senses.binary_search_by(|s| s.lemma.as_str().cmp(lemma)).ok().map(|i| &self.senses[i])
    }

    /// The view a lemma names.
    pub fn view_of(&self, lemma: &str) -> Option<ViewId> {
        self.sense(lemma).map(|s| s.view)
    }

    /// What a preposition with a child of a kind fills in a view.
    pub fn role_of(&self, view: ViewId, prep: &str, child: Kind) -> Option<&Attachment> {
        let exact = |kind| self.attachments
            .binary_search_by(|a| (a.view, a.prep.as_str(), a.child).cmp(&(view, prep, kind)))
            .ok()
            .map(|i| &self.attachments[i]);
        exact(child).or_else(|| match child {
            Kind::Person | Kind::Animal => exact(Kind::Being),
            _ => None,
        })
    }

    /// The same event seen from the other view: `Buy` to `Sell` with agent and source exchanged.
    ///
    /// Every role goes through the family role it carries to the carrier of the converse view; time,
    /// place and until stay as they are when no family role carries them. None when the message is
    /// not an event of a view with a converse, when a role would be lost, or when the result is not
    /// a valid message (a side that was not said stays missing, it is not made up).
    pub fn other_view(&self, m: &Message) -> Option<Message> {
        let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
        let from = &self.views[self.view_of_concept(*concept)?.0 as usize];
        let to = &self.views[from.converse?.0 as usize];
        let mut out: Vec<_> = Vec::with_capacity(roles.len());
        for (role, node) in roles {
            let moved = match from.role_of_mcl(*role) {
                Some(own) => to.mcl_of_role(own)?,
                None if matches!(role, Role::Time | Role::Place | Role::Until) => *role,
                None => return None,
            };
            out.push((moved, *node));
        }
        out.sort_by_key(|(r, _)| *r);
        let mut seen = out.iter().map(|(r, _)| *r).collect::<Vec<_>>();
        seen.dedup();
        if seen.len() != out.len() {
            return None;
        }
        let mut result = m.clone();
        result.nodes[0] = Node::Ev { concept: to.concept, roles: out, attrs: *attrs };
        result.validate().ok()?;
        Some(result)
    }
}

/// The families of `languages/en/families.txt`, read once.
pub fn families() -> &'static Families {
    static F: OnceLock<Families> = OnceLock::new();
    F.get_or_init(|| {
        Families::parse(include_str!("../../../../languages/en/families.txt")).expect("checked English families")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "family Exchange buyer:person seller:person goods:goods price:money site:place\n\
        view Buy family Exchange event Buy agent=buyer source=seller theme=goods amount=price place=site\n\
        view Sell family Exchange event Sell agent=seller recipient=buyer theme=goods amount=price place=site\n\
        converse Buy Sell\n";

    fn bad(extra: &str) -> Error {
        Families::parse(&format!("{BASE}{extra}")).expect_err("the text is refused")
    }

    #[test]
    fn immediate_transaction_applies_the_package_conditions_to_each_listed_event() {
        use crate::mcl::{Aspect, Attrs, Modality, NodeId, Tense};
        for name in ["Buy", "Sell", "Give", "Borrow", "Pay"] {
            let event = |attrs, roles| Node::Ev { concept: legend::concept(name).unwrap(), attrs, roles };
            assert!(families().immediate_transaction(&event(Attrs::NONE, vec![])));
            assert!(families().immediate_transaction(&event(Attrs { tense: Some((Tense::Now, Some(0))), ..Attrs::NONE }, vec![])));
            for attrs in [
                Attrs { negative: true, ..Attrs::NONE }, Attrs { aspect: Some(Aspect::Habit), ..Attrs::NONE },
                Attrs { modality: Modality::May, ..Attrs::NONE }, Attrs { tense: Some((Tense::Future, None)), ..Attrs::NONE },
            ] {
                assert!(!families().immediate_transaction(&event(attrs, vec![])));
            }
            for role in [Role::Time, Role::Until] {
                assert!(!families().immediate_transaction(&event(Attrs::NONE, vec![(role, NodeId(1))])));
            }
        }
    }

    #[test]
    fn immediate_transaction_rejects_bad_records_and_takes_its_rules_from_data() {
        use crate::mcl::Attrs;
        const PREFIX: &str = "projection immediate_transaction events ";
        for tail in ["Buy Buy requires polarity=positive", "Buy requires tense=never", "Foo requires tense=present",
            "Bread requires tense=present", "requires tense=present", "Buy requires", "Buy requires tense=present tense=present"] {
            assert!(Families::parse(&format!("{PREFIX}{tail}")).is_err());
        }
        let line = format!("{PREFIX}Give requires tense=present");
        assert!(Families::parse(&format!("{line}\n{line}")).is_err());
        let data = Families::parse(&line).unwrap();
        let neg = |name| Node::Ev { concept: legend::concept(name).unwrap(), attrs: Attrs { negative: true, ..Attrs::NONE }, roles: vec![] };
        assert!(data.immediate_transaction(&neg("Give")));
        assert!(!data.immediate_transaction(&neg("Buy")));
    }

    fn msg(body: &str) -> Message {
        Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {body}")).unwrap()
    }

    #[test]
    fn the_file_is_read_and_the_base_is_sound() {
        assert!(Families::parse(BASE).is_ok());
        let f = families();
        assert_eq!(f.senses().len(), 36);
        let theft = f.view_of("steal").unwrap();
        assert_eq!(f.view_of_concept(Concept(40)), Some(theft));
        assert_ne!(f.view_of("take"), Some(theft));
        assert!(f.views[theft.0 as usize].converse.is_none());
        assert!(f.senses().windows(2).all(|w| w[0].lemma < w[1].lemma));
        assert!(f.attachments().windows(2).all(|w| (w[0].view, &w[0].prep, w[0].child) < (w[1].view, &w[1].prep, w[1].child)));
    }

    #[test]
    fn error_unknown_concept() {
        let e = bad("view Foo family Exchange event Nonsuch agent=buyer\n");
        assert_eq!(e.line, 5);
        assert_eq!(e.reason, Reason::UnknownConcept("Nonsuch".into()));
    }

    #[test]
    fn error_unknown_role() {
        let e = bad("view Foo family Exchange event Lend agentt=buyer\n");
        assert_eq!(e.line, 5);
        assert_eq!(e.reason, Reason::UnknownRole("agentt".into()));
    }

    #[test]
    fn error_role_the_signature_does_not_allow() {
        // Lend is "agent theme recipient": no amount
        let e = bad("view Foo family Exchange event Lend amount=price\n");
        assert_eq!(e.line, 5);
        assert!(matches!(e.reason, Reason::RoleNotAllowed { .. }));
    }

    #[test]
    fn error_unknown_lemma() {
        let e = bad("sense zzyzx view Buy\n");
        assert_eq!(e.line, 5);
        assert_eq!(e.reason, Reason::UnknownLemma("zzyzx".into()));
    }

    #[test]
    fn error_family_role_without_carrier() {
        let e = Families::parse("\nfamily Exchange buyer:person extra:goods\nview Buy family Exchange event Buy agent=buyer\n")
            .expect_err("refused");
        assert_eq!(e.line, 2);
        assert_eq!(e.reason, Reason::RoleWithoutCarrier("extra".into()));
    }

    #[test]
    fn error_two_roles_for_one_preposition_and_child() {
        let e = bad("attach Buy from person seller\nattach Buy from person buyer\n");
        assert_eq!(e.line, 6);
        assert_eq!(e.reason, Reason::ConflictingAttachment { prep: "from".into(), child: Kind::Person });
    }

    #[test]
    fn error_duplicate_sense() {
        let e = bad("sense buy view Buy\nsense buy view Buy\n");
        assert_eq!(e.line, 6);
        assert!(matches!(e.reason, Reason::Duplicate { what: "sense", .. }));
    }

    #[test]
    fn views_of_lemmas() {
        let f = families();
        let name = |l: &str| f.view_of(l).map(|v| f.view_name(v));
        assert_eq!(name("buy"), Some("Buy"));
        assert_eq!(name("purchase"), Some("Buy"));
        assert_eq!(name("sell"), Some("Sell"));
        assert_eq!(name("give"), Some("Give"));
        assert_eq!(name("lend"), Some("Lend"));
        assert_eq!(name("borrow"), Some("Borrow"));
        assert_eq!(name("pay"), None);
        assert_eq!(f.sense("purchase").unwrap().register, Some(Register::Formal));
        assert_eq!(f.family_name(f.view_of("buy").unwrap()), "Exchange");
        assert_eq!(f.family_name(f.view_of("lend").unwrap()), "Transfer");
    }

    #[test]
    fn attachments_by_preposition_and_child_type() {
        let f = families();
        let buy = f.view_named("Buy").unwrap();
        let sell = f.view_named("Sell").unwrap();
        let role = |v, p, k| {
            let a = f.role_of(v, p, k)?;
            Some((f.role_name(a.role), a.projectable))
        };
        assert_eq!(role(buy, "from", Kind::Person), Some(("seller", true)));
        assert_eq!(role(buy, "for", Kind::Money), Some(("price", true)));
        // the same preposition with another child type is another role
        assert_eq!(role(buy, "for", Kind::Person), Some(("beneficiary", true)));
        assert_eq!(role(buy, "at", Kind::Place), Some(("site", true)));
        assert_eq!(role(buy, "in", Kind::Place), Some(("site", true)));
        assert_eq!(role(buy, "from", Kind::Money), None);
        assert_eq!(role(sell, "to", Kind::Person), Some(("buyer", true)));
        assert_eq!(role(sell, "from", Kind::Person), None);
        let give = f.view_named("Give").unwrap();
        assert_eq!(role(give, "to", Kind::Person), Some(("receiver", true)));
    }

    #[test]
    fn carriers_name_the_side() {
        let f = families();
        let buy = f.view_named("Buy").unwrap();
        let sell = f.view_named("Sell").unwrap();
        let seller = f.role_of(buy, "from", Kind::Person).unwrap().role;
        assert_eq!(f.carrier(buy, seller), Some(Role::Source));
        assert_eq!(f.carrier(sell, seller), Some(Role::Agent));
        assert_eq!(f.converse(buy), Some(sell));
        assert_eq!(f.view_of_concept(f.concept(sell)), Some(sell));
    }

    const BUY: &str = "n0 Ev Buy agent:n1 theme:n2 source:n3 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee";
    const SELL: &str = "n0 Ev Sell agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En addressee | n2 En D Bread x1 | n3 En speaker";

    #[test]
    fn buy_seen_from_sell_and_back() {
        let f = families();
        let buy = msg(BUY);
        let sell = msg(SELL);
        assert_eq!(f.other_view(&buy), Some(sell.clone()));
        assert_eq!(f.other_view(&sell), Some(buy));
        assert_eq!(f.other_view(&f.other_view(&sell).unwrap()), Some(sell));
    }

    #[test]
    fn other_view_keeps_what_every_view_may_say() {
        let f = families();
        let buy = msg("n0 Ev Buy agent:n1 theme:n2 source:n3 amount:n4 place:n5 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee | n4 Nu 2c | n5 En D Inn");
        let sell = f.other_view(&buy).expect("the converse");
        let Node::Ev { concept, roles, .. } = &sell.nodes[0] else { panic!("an event") };
        assert_eq!(legend::name_of(*concept), "Sell");
        let mut have: Vec<Role> = roles.iter().map(|(r, _)| *r).collect();
        have.sort();
        let mut want = vec![Role::Agent, Role::Theme, Role::Recipient, Role::Place, Role::Amount];
        want.sort();
        assert_eq!(have, want);
        assert_eq!(f.other_view(&sell), Some(buy));
    }

    #[test]
    fn other_view_gives_none_when_a_side_is_missing() {
        let f = families();
        // a buyer and a good, no seller: the Sell would have no agent
        let buy = msg("n0 Ev Buy agent:n1 theme:n2 t:past a:done | n1 En speaker | n2 En D Bread x1");
        assert_eq!(f.other_view(&buy), None);
        // a seller and a good, no buyer: the Buy would have no agent
        let sell = msg("n0 Ev Sell agent:n1 theme:n2 t:past a:done | n1 En speaker | n2 En D Bread x1");
        assert_eq!(f.other_view(&sell), None);
        // an event that is no view, and a role the other view cannot say
        let walk = msg("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En speaker | n2 En D Inn");
        assert_eq!(f.other_view(&walk), None);
        let give = msg("n0 Ev Give agent:n1 theme:n2 recipient:n3 amount:n4 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee | n4 Nu 2c");
        assert_eq!(f.other_view(&give), None, "Give has no converse");
    }

    #[test]
    fn lend_and_borrow_are_two_views() {
        let f = families();
        let lend = msg("n0 Ev Lend agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee");
        let borrow = msg("n0 Ev Borrow agent:n1 theme:n2 source:n3 t:past a:done | n1 En addressee | n2 En D Bread x1 | n3 En speaker");
        assert_eq!(f.other_view(&lend), Some(borrow.clone()));
        assert_eq!(f.other_view(&borrow), Some(lend));
    }

    /// The verbs of `entry.rs` that have a valency and no concept: each is a word the legend does
    /// not model. A sense of `families.txt` ("purchase" is a sense of Buy) names a view for the word
    /// and gives it no concept in `entry.rs`, so the senses of that file do not change this pin; a
    /// change of the entries or of the valencies does.
    /// Four verbs left the list when they were given a concept: carry and fight (448a151: Bring and Attack), exist and
    /// refuse (a1349ff: Exist and Refuse).
    #[test]
    fn verbs_with_a_valency_and_no_concept_are_pinned() {
        use super::super::frames;
        let mut lemmas: Vec<&str> = entry::ENTRIES
            .iter()
            .filter(|e| e.cat == Cat::Verb && e.concept.is_none() && frames::valency(e.lemma).is_some())
            .map(|e| e.lemma)
            .collect();
        lemmas.sort_unstable();
        lemmas.dedup();
        let mut hash: u64 = 0xcbf29ce484222325;
        for l in &lemmas {
            for b in l.bytes().chain(std::iter::once(b'\n')) {
                hash = (hash ^ b as u64).wrapping_mul(0x100000001b3);
            }
        }
        assert!(
            lemmas.len() == 223 && hash == 0xf39980ee1166e85a,
            "the verbs with a valency and no concept changed: {} verbs, hash {hash:#x}\n{}",
            lemmas.len(),
            lemmas.join(" ")
        );
    }

    #[test]
    fn a_synonym_in_the_data_alone_is_found() {
        let text = include_str!("../../../../languages/en/families.txt");
        let before = Families::parse(text).unwrap();
        assert_eq!(before.view_of("obtain"), None);
        let after = Families::parse(&format!("{text}\nsense obtain view Buy register formal\n")).unwrap();
        let buy = after.view_named("Buy").unwrap();
        assert_eq!(after.view_of("obtain"), Some(buy));
        assert_eq!(after.view_of("buy"), Some(buy));
        assert_eq!(after.senses().len(), before.senses().len() + 1);
    }
}
