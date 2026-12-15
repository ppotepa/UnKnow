//! Knowing less over MCL: the ladders of lingua.md 7.4 and the specificity they lower.
//!
//! Each step keeps the shape of the message and makes one part vaguer; it never adds. A step
//! that would make the message invalid is not taken (the message comes back as it was).
//!
//! Rungs of one node, "more known = higher":
//!
//! | Node | Rungs |
//! |---|---|
//! | person, place, thing | an id, a record, speaker, addressee or name 4; a description of a kind 2 (+1 with an amount, +1 with a holder); the generic description (a person, a place, food, a tool, a thing) 1; unknown 0 |
//! | time | a number of days or an hour of the day 4; a day number about 3, today, tomorrow, yesterday 3; a day or a near day 2; a far day, a week 1; unknown 0 |
//! | amount | a number 4; unknown 0 (the rungs "about" and "some" have no form in version 1; a description's amount goes straight to none) |
//! | event | a concept and a day-exact tense 2 + tense (a day 2, a tense 1, none 0); `Do` 1 + tense; a part not understood 0 |
//! | source (header) | Saw or Did 4, Told(a person) 3, Told(someone) or Inferred 2, Rumour 1, none 0 |

use super::legend::{self, Class};
use super::*;

/// Which ladder a step goes down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Person,
    Place,
    Thing,
    Time,
    Amount,
    Event,
    Source,
}

/// The concept of a legend name. The names used here are in the legend.
pub(super) fn cn(name: &str) -> Concept {
    legend::concept(name).unwrap_or(Concept(0))
}

pub(super) fn class(c: Concept) -> Option<Class> {
    legend::get(c).map(|e| e.class)
}

pub(super) fn is_name(c: Concept, name: &str) -> bool {
    legend::name_of(c) == name
}

pub(super) fn person_class(c: Concept) -> bool {
    matches!(class(c), Some(Class::Person | Class::Trade))
}

pub(super) fn thing_class(c: Concept) -> bool {
    matches!(class(c), Some(Class::Thing | Class::Material))
}

const FOODS: [&str; 10] = ["Bread", "Meal", "Wheat", "Flour", "Meat", "Salt", "Milk", "Egg", "Fish", "Apple"];
const TOOLS: [&str; 7] = ["Axe", "Saw", "Hammer", "Spade", "Knife", "Spear", "Bow"];
const HOURS: [&str; 7] = ["Today", "Tomorrow", "Yesterday", "Morning", "Evening", "Night", "Noon"];

/// The one concept above this one on its ladder: a person for a trade or a kind of person, a
/// place for a kind of place, food or a tool or a thing for a kind of thing, a day for a day
/// or an hour of it. None at the top of the ladder.
pub(super) fn general_of(c: Concept) -> Option<Concept> {
    let name = legend::name_of(c);
    match class(c)? {
        Class::Person | Class::Trade => (name != "Person").then(|| cn("Person")),
        Class::Place => (name != "Place").then(|| cn("Place")),
        Class::Thing | Class::Material => {
            if FOODS.contains(&name) {
                Some(cn("Food"))
            } else if TOOLS.contains(&name) {
                Some(cn("Tool"))
            } else if matches!(name, "Food" | "Tool" | "Thing") {
                None
            } else {
                Some(cn("Thing"))
            }
        }
        Class::Time => HOURS.contains(&name).then(|| cn("Day")),
        _ => None,
    }
}

/// True when `general` is `specific` or the concept above it.
pub(super) fn generalises(general: Concept, specific: Concept) -> bool {
    general == specific || general_of(specific) == Some(general)
}

fn desc(concept: Concept, count: Option<u16>, qualities: Vec<Concept>, of: Option<NodeId>, given: bool) -> Ent {
    Ent::Desc { concept, count, qualities, of, given }
}

fn plain(name: &str) -> Ent {
    desc(cn(name), None, Vec::new(), None, false)
}

/// The rung of a description.
pub(super) fn desc_rung(concept: Concept, count: Option<u16>, qualities: &[Concept], of: Option<NodeId>) -> u16 {
    let name = legend::name_of(concept);
    let mut r: u16 = match class(concept) {
        Some(Class::Person | Class::Trade) => if name == "Person" { 1 } else { 2 },
        Some(Class::Place) => if name == "Place" { 1 } else { 2 },
        Some(Class::Thing | Class::Material) => if matches!(name, "Food" | "Tool" | "Thing") { 1 } else { 2 },
        Some(Class::Time) => {
            return if name == "Day" {
                if count.is_some() {
                    3
                } else if qualities == [cn("Near")] {
                    2
                } else if qualities == [cn("Far")] {
                    1
                } else {
                    2
                }
            } else if name == "Week" {
                1
            } else if HOURS.contains(&name) {
                if matches!(name, "Today" | "Tomorrow" | "Yesterday") { 3 } else { 4 }
            } else {
                2
            };
        }
        Some(Class::Animal) if count == Some(0) => 1,
        Some(Class::Animal) => 2,
        _ => 2,
    };
    if matches!(count, Some(n) if n > 0) {
        r += 1;
    }
    if of.is_some() {
        r += 1;
    }
    r
}

fn tense_rung(a: &Attrs) -> u16 {
    match a.tense {
        Some((_, Some(_))) => 2,
        Some((_, None)) => 1,
        None => 0,
    }
}

fn rung(n: &Node) -> u16 {
    match n {
        Node::Ev { concept, attrs, .. } => (if is_name(*concept, "Do") { 1 } else { 2 }) + tense_rung(attrs),
        Node::Op { .. } => 1,
        Node::En(Ent::Unknown | Ent::Asked) => 0,
        Node::En(Ent::Desc { concept, count, qualities, of, .. }) => desc_rung(*concept, *count, qualities, *of),
        Node::En(_) => 4,
        Node::Nu { .. } => 4,
        Node::Nx { .. } => 0,
    }
}

fn source_rung(s: &Source) -> u16 {
    match s {
        Source::Saw | Source::Did => 4,
        Source::Told(Ent::Unknown) | Source::Inferred => 2,
        Source::Told(_) => 3,
        Source::Rumour => 1,
        Source::None => 0,
    }
}

fn kind_desc(id: u32, fallback: &str, ok: fn(Concept) -> bool, kind_of: &dyn Fn(u32) -> Option<Concept>) -> Ent {
    let concept = kind_of(id).filter(|c| ok(*c)).unwrap_or_else(|| cn(fallback));
    desc(concept, None, Vec::new(), None, false)
}

fn place_class(c: Concept) -> bool {
    class(c) == Some(Class::Place)
}

/// One step down for a description on the ladder of `part`.
fn desc_down(part: Part, e: &Ent) -> Option<Ent> {
    let Ent::Desc { concept, count, qualities, of, given } = e else { return None };
    if part == Part::Person {
        // The frame's codes: an animal goes to "some animal" (a boar counted 0), then to
        // unknown; a kind beyond the trades (a person with a count) goes to a person; a bare
        // thing (a participant of no category) goes to unknown.
        if class(*concept) == Some(Class::Animal) {
            return Some(if *count == Some(0) { Ent::Unknown } else { desc(cn("Boar"), Some(0), qualities.clone(), *of, *given) });
        }
        if is_name(*concept, "Person") && matches!(count, Some(n) if *n > 0) {
            return Some(desc(*concept, None, qualities.clone(), *of, *given));
        }
        if is_name(*concept, "Thing") && count.is_none() && qualities.is_empty() && of.is_none() {
            return Some(Ent::Unknown);
        }
    }
    let applies = match part {
        Part::Person => person_class(*concept) || class(*concept) == Some(Class::Animal),
        Part::Place => place_class(*concept),
        Part::Thing => thing_class(*concept),
        _ => false,
    };
    if !applies {
        return None;
    }
    if part == Part::Thing && count.is_some() {
        return Some(desc(*concept, None, qualities.clone(), *of, *given));
    }
    Some(match general_of(*concept) {
        Some(g) => desc(g, *count, qualities.clone(), *of, *given),
        None => Ent::Unknown,
    })
}

fn ent_down(e: &Ent, part: Part, kind_of: &dyn Fn(u32) -> Option<Concept>) -> Option<Ent> {
    match (part, e) {
        (Part::Person, Ent::Person(id)) => Some(kind_desc(*id, "Person", person_class, kind_of)),
        (Part::Person, Ent::Record(_) | Ent::Speaker | Ent::Addressee | Ent::Name(_)) => Some(plain("Person")),
        (Part::Place, Ent::Place(id)) => Some(kind_desc(*id, "Place", place_class, kind_of)),
        (Part::Place, Ent::Record(_)) => Some(plain("Place")),
        (Part::Thing, Ent::Thing(id)) => Some(kind_desc(*id, "Thing", thing_class, kind_of)),
        (Part::Thing, Ent::Record(_)) => Some(plain("Thing")),
        (Part::Person | Part::Place | Part::Thing, Ent::Desc { .. }) => desc_down(part, e),
        _ => None,
    }
}

/// One step down the time ladder of a description: a day number, a near day, a far day, none.
fn time_down(e: &Ent) -> Option<Ent> {
    let Ent::Desc { concept, count, qualities, .. } = e else { return None };
    if class(*concept) != Some(Class::Time) {
        return None;
    }
    if is_name(*concept, "Day") {
        return Some(if count.is_some() {
            desc(*concept, None, vec![cn("Near")], None, false)
        } else if qualities == &[cn("Near")] {
            desc(*concept, None, vec![cn("Far")], None, false)
        } else {
            Ent::Unknown
        });
    }
    Some(general_of(*concept).map_or(Ent::Unknown, |g| desc(g, None, Vec::new(), None, false)))
}

fn tense_down(n: &Node) -> Option<Node> {
    let Node::Ev { concept, roles, attrs } = n else { return None };
    let tense = match attrs.tense? {
        (t, Some(_)) => Some((t, None)),
        (_, None) => None,
    };
    Some(Node::Ev { concept: *concept, roles: roles.clone(), attrs: Attrs { tense, ..*attrs } })
}

fn event_down(n: &Node) -> Option<Node> {
    let Node::Ev { concept, roles, attrs } = n else { return None };
    let fits = |r: &Role| matches!(r, Role::Agent | Role::Theme | Role::Time | Role::Place);
    let has = |want: Role| roles.iter().any(|(r, _)| *r == want);
    if !is_name(*concept, "Do") && roles.iter().all(|(r, _)| fits(r)) && has(Role::Agent) && has(Role::Theme) {
        Some(Node::Ev { concept: cn("Do"), roles: roles.clone(), attrs: *attrs })
    } else {
        Some(Node::Nx { start: 0, len: 0 })
    }
}

fn node_down(n: &Node, part: Part, kind_of: &dyn Fn(u32) -> Option<Concept>) -> Option<Node> {
    match (part, n) {
        (Part::Person | Part::Place | Part::Thing, Node::En(e)) => ent_down(e, part, kind_of).map(Node::En),
        (Part::Amount, Node::Nu { .. }) => Some(Node::En(Ent::Unknown)),
        (Part::Amount, Node::En(Ent::Desc { concept, count: Some(_), qualities, of, given })) => {
            Some(Node::En(desc(*concept, None, qualities.clone(), *of, *given)))
        }
        (Part::Time, Node::Nu { n, coins: false }) => {
            let day = u16::try_from(*n).unwrap_or(u16::MAX);
            Some(Node::En(desc(cn("Day"), Some(day), Vec::new(), None, false)))
        }
        (Part::Time, Node::En(e)) => time_down(e).map(Node::En),
        (Part::Time, Node::Ev { .. }) => tense_down(n),
        (Part::Event, Node::Ev { .. }) => event_down(n),
        _ => None,
    }
}

fn source_down(s: &Source) -> Option<Source> {
    match s {
        Source::Saw | Source::Did | Source::Inferred => Some(Source::Told(Ent::Unknown)),
        Source::Told(Ent::Unknown) => Some(Source::Rumour),
        Source::Told(_) => Some(Source::Told(Ent::Unknown)),
        Source::Rumour | Source::None => None,
    }
}

/// Drops the roles of events that hold `unknown` where the signature does not need them: an
/// unknown role that is not needed says nothing, as an absent one does.
fn prune_unknown(m: &mut Message) {
    let unknown: Vec<bool> = m.nodes.iter().map(|n| matches!(n, Node::En(Ent::Unknown))).collect();
    for n in &mut m.nodes {
        let Node::Ev { concept, roles, .. } = n else { continue };
        let needs = legend::signature(*concept).needs;
        let held: Vec<Role> = roles.iter().map(|(r, _)| *r).collect();
        let keep = |r: Role| {
            needs.iter().any(|alt| alt.contains(&r) && !alt.iter().any(|x| *x != r && held.contains(x)))
        };
        roles.retain(|(r, id)| !(unknown.get(id.0 as usize) == Some(&true) && !keep(*r)));
    }
}

impl Message {
    /// The message with one node one step down the ladder of `part`: a person from an id to a
    /// description of its kind (`kind_of` gives the kind of a world id), to "a person", to
    /// unknown; and so on as in lingua.md 7.4. A node that is not of that part, or already at
    /// the bottom, stays; so does a step that would leave the message invalid. `Part::Source`
    /// lowers the header's source and acts on the root node only. Never adds: the result is
    /// valid when this is, has no higher [`specificity`](Message::specificity), and is covered
    /// by this message.
    pub fn blur(&self, node: NodeId, part: Part, kind_of: &dyn Fn(u32) -> Option<Concept>) -> Message {
        let mut out = self.clone();
        let changed = if part == Part::Source {
            match source_down(&self.source) {
                Some(s) if node.0 == 0 => {
                    out.source = s;
                    true
                }
                _ => false,
            }
        } else {
            match self.nodes.get(node.0 as usize).and_then(|n| node_down(n, part, kind_of)) {
                Some(n) => {
                    out.nodes[node.0 as usize] = n;
                    true
                }
                None => false,
            }
        };
        if !changed {
            return self.clone();
        }
        prune_unknown(&mut out);
        let c = out.canonical();
        if c.validate().is_ok() {
            c
        } else {
            self.clone()
        }
    }

    /// How much the message says: the sum of the rungs of its nodes and of its source. More
    /// known is higher; a step of [`blur`](Message::blur) never raises it.
    pub fn specificity(&self) -> u16 {
        self.nodes.iter().map(rung).fold(source_rung(&self.source), |a, r| a.saturating_add(r))
    }
}
