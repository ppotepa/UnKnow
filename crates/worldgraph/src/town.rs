//! What the crate has to be told of a running town.
//!
//! The graph knows kinds. Who lives here, what they saw and whom they trust belongs to the
//! simulation, so it is asked through [`Town`]. The game implements it over its own people and
//! memory; `sample` implements it over the example files, for the tests.
//!
//! People and single things go by the numbers the town gives them. The crate never counts them,
//! keeps them or makes them up.

use crate::data::{FeatId, Graph, NodeId};
use crate::describe::{art, sp, ADJ_ORDER};

/// A person, by the town's number. The player is one as well.
pub type Who = u32;
/// A single thing, by the town's number: this boar, Ida's hens.
pub type SingleId = u32;

/// Where a claim comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Teller {
    Person(Who),
    /// What has always been told, with nobody to ask.
    Legend,
}

/// A single thing as the graph sees it: its kind, what it has unlike its kind, where it is.
/// Make one with [`Graph::single`].
#[derive(Clone, Debug)]
pub struct Single {
    pub kind: NodeId,
    pub at: Option<NodeId>,
    /// Its own features; 0 takes one of its kind's away.
    pub over: Vec<(FeatId, u8)>,
    /// The features of its kind with its own laid over them.
    pub eff: Vec<(FeatId, u8)>,
}

pub trait Town {
    fn name(&self, who: Who) -> &str;
    /// The name of someone here who is of a kind: the first baker, if the town has one.
    fn resident(&self, kind: NodeId) -> Option<&str>;
    /// How readily a person believes what they are told, 0 to 100.
    fn credulity(&self, who: Who) -> u8;
    /// Whether they are old enough to hold by the old stories.
    fn old(&self, who: Who) -> bool;
    /// The kind of place where they spend their days, and so would have seen what happened there.
    fn day_place(&self, who: Who) -> Option<NodeId>;
    /// How far a listener trusts a teller, 0 to 100; 50 for someone they know nothing of.
    fn trust(&self, listener: Who, teller: Who) -> u8;
    fn single(&self, id: SingleId) -> &Single;
    /// Whether a person has seen a single thing with their own eyes.
    fn saw(&self, who: Who, id: SingleId) -> bool;
    fn owns(&self, who: Who, id: SingleId) -> bool;
}

impl Graph {
    /// A single thing of a kind. The features it has of its own must be in the graph already:
    /// every value of a scale or a choice is, every mark, and every part of `singular_parts.txt`.
    pub fn single(&self, kind: NodeId, at: Option<NodeId>, over: Vec<(FeatId, u8)>) -> Single {
        let mut eff = self.node(kind).eff.clone();
        for &(f, w) in &over { self.lay(&mut eff, f, w); }
        Single { kind, at, over, eff }
    }

    /// "the fierce boar with a broken tusk" (SPEC 8)
    pub fn describe_single(&self, s: &Single) -> String {
        let mut ov: Vec<(FeatId, u8)> = s.over.iter().copied().filter(|x| x.1 > 0).collect();
        ov.sort_by(|a, b| b.1.cmp(&a.1));
        let (mut adj, mut post): (Option<String>, String) = (None, String::new());
        for (f, _) in ov {
            let (d, v) = (self.feats[f as usize].dim.as_str(), self.feats[f as usize].val.as_str());
            if d == "part" && post.is_empty() {
                post = format!(" with {}", if self.lex.is_sing(v) { art(&sp(v)) } else { sp(v) });
            } else if adj.is_none() && ADJ_ORDER.contains(&d) {
                adj = self.adj_of(self.key(f), s.kind);
            }
        }
        let word = &self.node(s.kind).word;
        match adj {
            Some(a) => format!("the {a} {word}{post}"),
            None => format!("the {word}{post}"),
        }
    }

    /// What proves that a beast is dead: the trophy that comes from its kind, or failing that from
    /// the nearest of its kinds. A boar's is a tusk, a wolf's a pelt like any beast's.
    pub fn proof(&self, kind: NodeId) -> Option<NodeId> {
        let mut x = Some(kind);
        while let Some(i) = x {
            if let Some(r) = self.rels.iter().find(|r| r.b == i && r.r == "comes_from" && self.under(r.a, "trophy")) { return Some(r.a); }
            x = self.node(i).parent;
        }
        None
    }

    /// Whether a person has the word for a concept (SPEC 9): nearly always for what the town holds,
    /// about half the time for what is only told of. `interest` is theirs in the concept's domain,
    /// 0 to 100; `roll` is a draw of 0 to 99 that the town makes from the person and the concept, so
    /// that the answer stays the same.
    pub fn knows_word(&self, n: NodeId, interest: u8, old: bool, roll: u32) -> bool {
        let nd = self.node(n);
        // counted in halves, so that (interest - 50) / 2 is exact
        let mut twice: i32 = 2 * match nd.reality { crate::Reality::Sim => 92, crate::Reality::Canon => 55, _ => 45 };
        twice += interest as i32 - 50;
        if old && nd.reality != crate::Reality::Sim { twice += 40; }
        2 * (roll as i32) < twice
    }
}
