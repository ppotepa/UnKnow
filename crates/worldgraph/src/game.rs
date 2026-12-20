//! Where the files meet the game's code: the names the code has for what the files describe
//! (`game.txt` of a pack), and the whole numbers it counts with (`coins: 12` in an entry).
//!
//! The code keeps its own lists: the legend of the messages, the kinds of things, the trades. A
//! line of `game.txt` says which entry each name means. An entry the code has no name for is known
//! to it as the nearest of its kinds that has one: a pack may add rye bread, and whoever can only
//! say "bread" still says the right thing.

use std::collections::BTreeMap;

use crate::data::{FeatId, Graph, NodeId};
use crate::source::Source;

/// What a name of the game's code stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    Concept(NodeId),
    /// A quality is no concept of its own: "big" is `size:big`.
    Feature(FeatId),
    /// A word of grammar or of play, which no file describes.
    InCode,
}

#[derive(Clone, Debug, Default)]
pub struct Names {
    /// list -> name -> what it stands for
    by_name: BTreeMap<String, BTreeMap<String, Named>>,
    /// node -> the lists and the names it has there, in the order of the file
    of: BTreeMap<NodeId, Vec<(String, String)>>,
}

impl Graph {
    /// What a name in one of the code's lists stands for: `named("thing", "Loaf")` is the bread.
    /// `None` for a name no file mentions.
    pub fn named(&self, list: &str, name: &str) -> Option<Named> {
        self.game.by_name.get(list)?.get(name).copied()
    }

    /// Every name of a list with what it stands for.
    pub fn names_in(&self, list: &str) -> impl Iterator<Item = (&str, Named)> {
        self.game.by_name.get(list).into_iter().flatten().map(|(n, to)| (n.as_str(), *to))
    }

    /// The names a concept itself has in a list. `Angry` and `Anger` are both `angry`.
    pub fn names_of<'a>(&'a self, list: &'a str, n: NodeId) -> impl Iterator<Item = &'a str> {
        self.game.of.get(&n).into_iter().flatten().filter(move |x| x.0 == list).map(|x| x.1.as_str())
    }

    /// The name the code can use for a concept: its own, or that of the nearest of its kinds, and
    /// the concept that has the name.
    pub fn known_as(&self, list: &str, n: NodeId) -> Option<(&str, NodeId)> {
        let mut x = Some(n);
        while let Some(i) = x {
            if let Some(hit) = self.game.of.get(&i).and_then(|v| v.iter().find(|y| y.0 == list)) {
                return Some((hit.1.as_str(), i));
            }
            x = self.node(i).parent;
        }
        None
    }

    /// A number of a concept, its own or its kind's: `number(knife, "coins")`.
    pub fn number(&self, n: NodeId, what: &str) -> Option<u32> {
        let k = self.counts.iter().position(|c| c == what)?;
        self.numbers[n as usize].iter().find(|x| x.0 as usize == k).map(|x| x.1)
    }

    /// Whether an entry, or its kind's, says yes: `yes(chest, "opens")`.
    pub fn yes(&self, n: NodeId, what: &str) -> bool {
        self.number(n, what).is_some_and(|x| x > 0)
    }

    /// The numbers of each entry over those of its kind, and what people say of them: a sword of 60
    /// coins is dear.
    pub(crate) fn add_numbers(&mut self, src: &Source) {
        self.counts = src.numbers.iter().map(|n| n.name.clone()).collect();
        self.numbers = vec![vec![]; self.nodes.len()];
        for i in self.by_depth() {
            let kind: Vec<(u8, u32)> = self.nodes[i].parent.map(|p| self.numbers[p as usize].clone()).unwrap_or_default();
            let mut all = kind.clone();
            for (name, n, _) in &src.concepts[i].numbers {
                let Some(k) = self.counts.iter().position(|c| c == name) else { continue };
                match all.iter_mut().find(|x| x.0 as usize == k) {
                    Some(x) => x.1 = *n,
                    None => all.push((k as u8, *n)),
                }
            }
            for b in &src.bands {
                // an entry that gives no number has its kind's, and what is said of it
                if !src.concepts[i].numbers.iter().any(|x| x.0 == b.number) { continue; }
                let Some(k) = self.counts.iter().position(|c| *c == b.number) else { continue };
                let step = |v: &[(u8, u32)]| v.iter().find(|x| x.0 as usize == k).and_then(|x| b.steps.iter().find(|s| s.from <= x.1 && x.1 <= s.to));
                let said = match (step(&all), step(&kind)) {
                    (Some(s), _) => Some((&s.value, s.weight)),
                    (None, Some(s)) => Some((&s.value, 0)),
                    (None, None) => None,
                };
                if let Some((value, w)) = said { self.own(i as NodeId, &format!("{}:{value}", b.dim), w); }
            }
            self.numbers[i] = all;
        }
    }

    /// The names of `game.txt`, and the features that no kind has but a single thing may: every
    /// value of a scale or a choice, the marks, the parts a thing has one of. After this the table
    /// of features does not grow, so one graph serves every caller.
    pub(crate) fn add_names(&mut self, src: &Source) -> Result<(), String> {
        let mut spare: Vec<String> = vec![];
        for d in &src.dims {
            spare.extend(d.values.iter().map(|v| format!("{}:{v}", d.name)));
            if d.kind == crate::source::DimKind::Flag { spare.push(d.name.clone()); }
        }
        spare.extend(self.lex.sing.iter().map(|p| format!("part:{p}")));
        for k in spare { self.intern(&k); }
        for g in &src.game {
            if crate::source::SHAPED_LISTS.contains(&g.list.as_str()) {
                continue;
            }
            let to = match &g.target {
                None => Named::InCode,
                Some(t) if t.contains(':') => Named::Feature(self.intern(t)),
                Some(t) => Named::Concept(self.id(t)?),
            };
            if let Named::Concept(n) = to { self.game.of.entry(n).or_default().push((g.list.clone(), g.name.clone())); }
            self.game.by_name.entry(g.list.clone()).or_default().insert(g.name.clone(), to);
        }
        Ok(())
    }
}
