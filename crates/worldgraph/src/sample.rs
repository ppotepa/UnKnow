//! An example town (world/sample), for the tests and the examples. In the game the simulation and
//! `know` implement [`Town`]; nothing here is part of it.

use crate::data::{rows, FeatId, Graph, NodeId};
use crate::frames::Resolved;
use crate::price::USUAL;
use crate::town::{Single, SingleId, Town, Who};

const INSTANCES: &str = world!("sample/instances.tsv");
const PEOPLE: &str = world!("sample/people.tsv");
const TRUST: &str = world!("sample/trust.tsv");
const SEEN: &str = world!("sample/seen.tsv");
const ECONOMY: &str = world!("sample/economy.tsv");

/// The player's number: nobody here knows them yet.
pub const PLAYER: Who = Who::MAX;

#[derive(Clone, Debug)]
pub struct Person { pub id: String, pub name: String, pub kind: NodeId, pub cred: u8, pub old: bool, pub interest: Vec<(String, u8)>, pub at: Option<NodeId> }

#[derive(Clone, Debug)]
pub struct Thing { pub id: String, pub name: String, pub owner: Option<Who>, pub single: Single }

#[derive(Clone, Debug)]
pub struct Event { pub id: String, pub phrase: String, pub fx: Vec<(String, i32)>, pub season: bool }

pub struct World {
    pub people: Vec<Person>,
    pub things: Vec<Thing>,
    /// Listener, teller, how far the one trusts the other.
    pub trust: Vec<(Who, Who, u8)>,
    pub seen: Vec<(SingleId, Vec<Who>)>,
    pub events: Vec<Event>,
}

/// The place of an id in a list, which is its number.
fn number_of<T>(list: &[T], id: &str, of: impl Fn(&T) -> &str) -> u32 {
    list.iter().position(|x| of(x) == id).unwrap_or_else(|| panic!("world/sample: there is no `{id}`")) as u32
}

/// "bread -30, pie -20" as names with whole numbers.
fn pairs<N: std::str::FromStr>(text: &str) -> Vec<(String, N)> {
    text.split(", ").map(|p| {
        let (k, v) = p.rsplit_once(' ').unwrap_or_else(|| panic!("world/sample: `{p}` has no number"));
        (k.to_string(), v.parse().unwrap_or_else(|_| panic!("world/sample: `{v}` is no number")))
    }).collect()
}

impl World {
    pub fn load(g: &Graph) -> World {
        let look = |id: &str| g.look(id).unwrap_or_else(|| panic!("world/sample: there is no concept `{id}`"));
        let people: Vec<Person> = rows(PEOPLE).map(|r| {
            let kind = look(r[2]);
            let works = g.node(kind).eff.iter().map(|&(f, _)| &g.feats[f as usize]).find(|f| f.dim == "works_at").and_then(|f| g.look(&f.val));
            Person { id: r[0].into(), name: r[1].into(), kind, cred: r[3].parse().unwrap(), old: r[4] == "old", interest: pairs(r[5]), at: works.or_else(|| g.look("houses")) }
        }).collect();
        let who = |id: &str| number_of(&people, id, |p| p.id.as_str());
        let things: Vec<Thing> = rows(INSTANCES).map(|r| {
            let own: Vec<(String, u8)> = if r[4] == "-" { vec![] } else { pairs(r[4]) };
            let over: Vec<(FeatId, u8)> = own.iter().map(|(k, w)| (g.feat(k).unwrap_or_else(|| panic!("world/sample/instances.tsv: no kind and no scale has `{k}`")), *w)).collect();
            Thing { id: r[0].into(), name: r[2].into(), owner: (r[7] != "-").then(|| who(r[7])), single: g.single(look(r[1]), g.look(r[3]), over) }
        }).collect();
        let trust = rows(TRUST).map(|r| (who(r[0]), who(r[1]), r[2].parse().unwrap())).collect();
        let seen = rows(SEEN).map(|r| (number_of(&things, r[0], |t| t.id.as_str()), r[1].split(',').map(&who).collect())).collect();
        let events = rows(ECONOMY).map(|r| {
            let season = r[3] == "season";
            Event { id: r[0].into(), phrase: r[2].into(), season, fx: if season || r[3] == "-" { vec![] } else { pairs(r[3]) } }
        }).collect();
        World { people, things, trust, seen, events }
    }

    /// The number of a person, by the id in people.tsv.
    pub fn who(&self, id: &str) -> Who { number_of(&self.people, id, |p| p.id.as_str()) }
    /// The number of a single thing, by the id in instances.tsv.
    pub fn one(&self, id: &str) -> SingleId { number_of(&self.things, id, |t| t.id.as_str()) }

    /// The first single thing a frame's target fits.
    pub fn quarry(&self, r: &Resolved) -> Option<&Single> {
        let target = r.roles.iter().find(|x| x.role == "target")?;
        self.things.iter().map(|t| &t.single).find(|s| match target.fixed { Some(f) => f == s.kind, None => target.cand.contains(&s.kind) })
    }

    /// How much of a good there is while these events go on, and how people say why.
    pub fn supply(&self, g: &Graph, good: NodeId, events: &[&str]) -> (i32, Vec<&str>) {
        let name = g.node(good).name.as_str();
        let (mut much, mut why) = (USUAL, vec![]);
        for e in self.events.iter().filter(|e| events.contains(&e.id.as_str())) {
            if let Some((_, v)) = e.fx.iter().find(|x| x.0 == name) { much += v; why.push(e.phrase.as_str()); }
        }
        (much, why)
    }

    pub fn knows_word(&self, g: &Graph, who: Who, n: NodeId) -> bool {
        let p = &self.people[who as usize];
        let interest = p.interest.iter().find(|x| x.0 == g.node(n).dom).map_or(30, |x| x.1);
        g.knows_word(n, interest, p.old, crate::fnv(&format!("{}|{}", p.id, g.node(n).id)) % 100)
    }
}

impl Town for World {
    fn name(&self, who: Who) -> &str { self.people.get(who as usize).map_or("the stranger", |p| p.name.as_str()) }
    fn resident(&self, kind: NodeId) -> Option<&str> { self.people.iter().find(|p| p.kind == kind).map(|p| p.name.as_str()) }
    fn credulity(&self, who: Who) -> u8 { self.people.get(who as usize).map_or(50, |p| p.cred) }
    fn old(&self, who: Who) -> bool { self.people.get(who as usize).is_some_and(|p| p.old) }
    fn day_place(&self, who: Who) -> Option<NodeId> { self.people.get(who as usize).and_then(|p| p.at) }
    fn trust(&self, listener: Who, teller: Who) -> u8 { self.trust.iter().find(|t| t.0 == listener && t.1 == teller).map_or(50, |t| t.2) }
    fn single(&self, id: SingleId) -> &Single { &self.things[id as usize].single }
    fn saw(&self, who: Who, id: SingleId) -> bool { self.seen.iter().any(|(i, l)| *i == id && l.contains(&who)) }
    fn owns(&self, who: Who, id: SingleId) -> bool { self.things[id as usize].owner == Some(who) }
}
