//! What a deed told of amounts to (switch `appraise`): "I took two coins from the shop." is a theft whatever verb it is told with.
//! The rules are data (`data/deeds.txt`), read as `intention.rs` reads `data/intentions.txt`.
use std::sync::OnceLock;

use kernel::PersonId;
use lingua::mcl::gist::Gist;
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{Act, Concept, Ent, Message, Modality, Node, NodeId, Role, Tense};
use world::things::{Owner, ThingId};
use world::{About, PlaceKind};

use crate::speech::Ground;

/// A condition of a rule's `when`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cond {
    ThemeOfOther,
    SourceOfOther,
    PlaceOfOther,
    Owed,
}

/// The name and the examples are for the tests of the file.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rule {
    pub name: String,
    pub event: Concept,
    /// The roles the line must have.
    pub roles: Vec<Role>,
    /// The deed is said not done ("I didn't pay.").
    pub not_done: bool,
    /// One of them must hold.
    pub when: Vec<Cond>,
    pub to: Concept,
    pub examples: Vec<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Rules {
    pub rules: Vec<Rule>,
    public: Vec<Concept>,
    no_thing: Vec<Concept>,
}

/// A rule being read.
#[derive(Default)]
struct Open {
    header: usize,
    name: String,
    from: Option<(Concept, Vec<Role>, bool)>,
    when: Vec<Cond>,
    to: Option<Concept>,
    examples: Vec<String>,
}

impl Open {
    fn finish(self) -> Result<Rule, String> {
        let header = self.header;
        let (event, roles, not_done) = self.from.ok_or(format!("line {header}: deed {} has no from", self.name))?;
        let to = self.to.ok_or(format!("line {header}: deed {} has no to", self.name))?;
        Ok(Rule { name: self.name, event, roles, not_done, when: self.when, to, examples: self.examples })
    }
}

fn concept(word: &str, n: usize) -> Result<Concept, String> {
    legend::concept(word).ok_or(format!("line {n}: unknown concept {word}"))
}

/// Whether the town holds the deed as a wrong when it is done to someone.
fn wrongs(name: &'static str) -> bool {
    let mut deed = Gist::new(name);
    deed.patient = world::Who::Someone;
    deed.wrong()
}

/// Reads a rules file (see its head comment). An error names its line.
pub(crate) fn parse(src: &str) -> Result<Rules, String> {
    let mut out = Rules::default();
    let mut open: Option<Open> = None;
    for (i, raw) in src.lines().enumerate() {
        let n = i + 1;
        let text = raw.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = text.split_whitespace().collect();
        if !raw.starts_with(char::is_whitespace) {
            match words[0] {
                "public" | "no-thing" => {
                    for word in &words[1..] {
                        let c = concept(word, n)?;
                        if words[0] == "public" { out.public.push(c) } else { out.no_thing.push(c) }
                    }
                }
                "deed" if words.len() == 2 => {
                    if let Some(rule) = open.take() {
                        out.rules.push(rule.finish()?);
                    }
                    open = Some(Open { header: n, name: words[1].to_string(), ..Open::default() });
                }
                _ => return Err(format!("line {n}: expected deed NAME, found {text}")),
            }
            continue;
        }
        let rule = open.as_mut().ok_or(format!("line {n}: a field before any deed"))?;
        match words[0] {
            "from" if words.len() >= 2 => {
                let (mut roles, mut not_done) = (Vec::new(), false);
                for word in &words[2..] {
                    if *word == "!done" {
                        not_done = true;
                        continue;
                    }
                    let role = word.strip_suffix(":any").and_then(Role::from_name);
                    roles.push(role.ok_or(format!("line {n}: expected role:any or !done, found {word}"))?);
                }
                rule.from = Some((concept(words[1], n)?, roles, not_done));
            }
            "when" => {
                for word in words[1..].iter().filter(|w| **w != "|") {
                    rule.when.push(match *word {
                        "theme-of-other" => Cond::ThemeOfOther,
                        "source-of-other" => Cond::SourceOfOther,
                        "place-of-other" => Cond::PlaceOfOther,
                        "owed" => Cond::Owed,
                        _ => return Err(format!("line {n}: unknown condition {word}")),
                    });
                }
            }
            "to" if words.len() == 2 => {
                let to = concept(words[1], n)?;
                if !wrongs(legend::name_of(to)) {
                    return Err(format!("line {n}: {} is no wrong to the town", words[1]));
                }
                rule.to = Some(to);
            }
            "example" => rule.examples.push(text["example".len()..].trim().to_string()),
            other => return Err(format!("line {n}: unknown field {other}")),
        }
    }
    if let Some(rule) = open.take() {
        out.rules.push(rule.finish()?);
    }
    Ok(out)
}

/// The rules of `data/deeds.txt`, read once.
pub(crate) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| parse(include_str!("../data/deeds.txt")).expect("data/deeds.txt reads"))
}

/// What the world says of whose a thing or a place is; any part may be left out, and the line alone is then read.
#[derive(Clone, Copy, Default)]
pub(crate) struct Whose<'a> {
    pub places: &'a [world::Place],
    pub people: &'a [world::Person],
    pub living: Option<&'a crate::living::Living>,
}

/// One line with its two talkers, for the conditions.
struct Line<'a> {
    m: &'a Message,
    by: PersonId,
    to: PersonId,
    whose: Whose<'a>,
    /// The doer of the deed, as the line names it.
    agent: Option<&'a Ent>,
}

impl<'a> Line<'a> {
    fn ent(&self, id: NodeId) -> Option<&'a Ent> {
        match self.m.nodes.get(usize::from(id.0))? {
            Node::En(e) => Some(e),
            _ => None,
        }
    }

    fn role(&self, roles: &[(Role, NodeId)], role: Role) -> Option<&'a Node> {
        roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| self.m.nodes.get(usize::from(id.0)))
    }

    fn doer(&self) -> Option<PersonId> {
        match self.agent? {
            Ent::Speaker => Some(self.by),
            Ent::Addressee => Some(self.to),
            Ent::Person(p) => Some(PersonId(*p)),
            Ent::Name(k) => self.m.names.get(usize::from(*k)).and_then(|n| self.whose.people.iter().find(|p| p.name == *n)).map(|p| p.id),
            _ => None,
        }
    }

    /// Whether a place belongs to someone who is not the doer.
    fn place_of_other(&self, place: &world::Place) -> bool {
        let own = self.doer().and_then(|d| self.whose.people.iter().find(|p| p.id == d)).is_some_and(|p| p.home == place.id || p.work == place.id);
        !own && !matches!(place.kind, PlaceKind::Square | PlaceKind::Well)
    }

    /// Whether what a role names is, or is held by, someone who is not the doer.
    fn of_other(&self, node: Option<&Node>, public: &[Concept]) -> bool {
        let Some(Node::En(e)) = node else { return false };
        if Some(e) == self.agent {
            return false;
        }
        match e {
            Ent::Desc { concept, of, .. } => match of.and_then(|h| self.ent(h)) {
                Some(holder) => Some(holder) != self.agent && *holder != Ent::Unknown,
                None => match legend::get(*concept).map(|e| e.class) {
                    Some(Class::Person | Class::Trade) => true,
                    Some(Class::Place) => !public.contains(concept),
                    _ => false,
                },
            },
            Ent::Name(k) => {
                let Some(name) = self.m.names.get(usize::from(*k)) else { return false };
                self.whose.places.iter().find(|p| p.name == *name).is_none_or(|p| self.place_of_other(p))
            }
            Ent::Place(p) => self.whose.places.iter().find(|x| x.id.0 == *p).is_none_or(|x| self.place_of_other(x)),
            Ent::Thing(t) => self.whose.living.and_then(|l| l.things.get(ThingId(*t))).is_some_and(|thing| match thing.owner {
                Owner::Nobody => false,
                Owner::Person(p) => Some(p) != self.doer(),
                Owner::Place(p) => self.whose.places.iter().find(|x| x.id == p).is_some_and(|x| self.place_of_other(x)),
            }),
            Ent::Person(_) | Ent::Addressee | Ent::Speaker => true,
            _ => false,
        }
    }

    /// Whether what a role names is held by someone else ("my purse" taken by another, "your door").
    fn held_by_other(&self, node: Option<&Node>) -> bool {
        match node {
            Some(Node::En(Ent::Desc { of: Some(h), .. })) => self.ent(*h).is_some_and(|holder| Some(holder) != self.agent && *holder != Ent::Unknown),
            Some(Node::En(Ent::Thing(_))) => self.of_other(node, &[]),
            _ => false,
        }
    }

    fn holds(&self, cond: Cond, roles: &[(Role, NodeId)], rules: &Rules) -> bool {
        match cond {
            Cond::ThemeOfOther => self.held_by_other(self.role(roles, Role::Theme)),
            Cond::SourceOfOther => self.of_other(self.role(roles, Role::Source), &rules.public),
            Cond::PlaceOfOther => self.held_by_other(self.role(roles, Role::Place)),
            Cond::Owed => [Role::Theme, Role::Purpose, Role::Amount, Role::Recipient].into_iter().any(|r| self.role(roles, r).is_some()),
        }
    }
}

/// Whether what the deed is done to can be anyone's property: a thing, a stuff, a beast or coins, or nothing named.
fn property(node: Option<&Node>, no_thing: &[Concept]) -> bool {
    match node {
        Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) => !no_thing.contains(concept)
            && legend::get(*concept).is_some_and(|e| matches!(e.class, Class::Thing | Class::Material | Class::Animal)),
        Some(Node::En(_) | Node::Nu { .. }) | None => true,
        _ => false,
    }
}

/// The roles a concept of the legend cannot do without.
fn needed(c: Concept) -> Vec<Role> {
    let signature = legend::get(c).map_or("", |e| e.signature);
    signature.split('[').next().unwrap_or("").split_whitespace()
        .filter_map(|w| w.split(['|', ':']).next().and_then(Role::from_name))
        .collect()
}

/// The message named for what its deed amounts to by the first rule that holds, or none.
fn renamed(m: &Message, by: PersonId, to: PersonId, whose: Whose, rules: &Rules) -> Option<Message> {
    if !matches!(m.act, Act::Assert) {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if attrs.modality != Modality::None || !matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    let mut line = Line { m, by, to, whose, agent: None };
    line.agent = match line.role(roles, Role::Agent) {
        Some(Node::En(e)) => Some(e),
        _ => None,
    };
    let rule = rules.rules.iter().find(|r| r.event == *concept && r.not_done == attrs.negative
        && r.roles.iter().all(|x| line.role(roles, *x).is_some())
        && property(line.role(roles, Role::Theme), &rules.no_thing)
        && (r.when.is_empty() || r.when.iter().any(|&c| line.holds(c, roles, rules))))?;
    let mut roles = roles.clone();
    // what was not paid is what was taken, and whom is from whom
    if rule.not_done {
        for (from, into) in [(Role::Recipient, Role::Source), (Role::Purpose, Role::Theme), (Role::Amount, Role::Theme)] {
            if !roles.iter().any(|(r, _)| *r == into) {
                if let Some(at) = roles.iter_mut().find(|(r, _)| *r == from) {
                    at.0 = into;
                }
            }
        }
    }
    let mut nodes = m.nodes.clone();
    for role in needed(rule.to) {
        if !roles.iter().any(|(r, _)| *r == role) {
            roles.push((role, NodeId(u8::try_from(nodes.len()).ok()?)));
            nodes.push(Node::En(Ent::Unknown));
        }
    }
    roles.sort_by_key(|(r, _)| *r);
    let mut attrs = *attrs;
    attrs.negative = false;
    *nodes.first_mut()? = Node::Ev { concept: rule.to, roles, attrs };
    let out = Message { nodes, ..m.clone() };
    out.validate().is_ok().then(|| out.canonical())
}

/// The message with its root event named for what the deed amounts to, or the message as it is, with what `whose` holds.
pub(crate) fn normalised(m: &Message, by: PersonId, to: PersonId, whose: Whose) -> Message {
    renamed(m, by, to, whose, rules()).unwrap_or_else(|| m.clone())
}

/// The message with its root event named for what the deed amounts to, or the message as it is.
pub(crate) fn normalise(m: &Message, by: PersonId, to: PersonId, g: &Ground) -> Message {
    let world = g.sim.world();
    normalised(m, by, to, Whose { places: &world.places, people: &world.people, living: g.living })
}

#[cfg(test)]
#[path = "wrongdoing_tests.rs"]
mod tests;
