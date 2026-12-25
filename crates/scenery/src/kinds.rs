//! The kinds of thing there are (`KINDS_OF` of `spikes/world-2d5/kit.js`).
//!
//! A kind has ranges (numbers with a least and a most) and choices (one of some words); a page or a tool makes its
//! controls from them. A description holds a value for each of them, the kind's name and `seed`.
use crate::shapes::seed_of;
use solid::{Draw, Kit, Val};
use std::sync::OnceLock;

/// A number of a kind: `key: [label, plain, least, most, step]` in the mock-up.
#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub key: &'static str,
    pub label: &'static str,
    pub plain: f64,
    pub least: f64,
    pub most: f64,
    pub step: f64,
}
/// A choice of a kind: `key: [label, plain, [values]]` in the mock-up.
#[derive(Clone, Debug)]
pub struct Choice {
    pub key: &'static str,
    pub label: &'static str,
    pub plain: &'static str,
    pub values: Vec<&'static str>,
}
impl Choice {
    /// A choice whose first value is the usual one.
    pub fn new(key: &'static str, label: &'static str, values: &[&'static str]) -> Choice {
        Choice { key, label, plain: values[0], values: values.to_vec() }
    }
}
pub const fn range(key: &'static str, label: &'static str, plain: f64, least: f64, most: f64, step: f64) -> Range {
    Range { key, label, plain, least, most, step }
}

pub struct Kind {
    pub name: &'static str,
    pub label: &'static str,
    pub group: Group,
    pub range: Vec<Range>,
    pub choose: Vec<Choice>,
    /// Builds the thing into a kit from its description, drawing its numbers from the seed.
    pub make: fn(&mut Kit, &Val, &mut Draw),
    /// The parts of the thing that live by themselves, as a door or a fire, each a description with `name`, `at` and
    /// `turn` (`usable.rs`).
    pub parts: Option<fn(&Val) -> Vec<Val>>,
}

impl Kind {
    /// The solid of a whole description of this kind, built anew with its seed.
    pub fn kit(&self, d: &Val) -> Kit {
        let mut k = Kit::new();
        (self.make)(&mut k, d, &mut Draw::new(seed_of(d)));
        k
    }
    /// The most triangles the kind may have with this description.
    pub fn budget(&self, d: &Val) -> f64 {
        match self.name {
            "ground" => 30000.0,
            "hedge" => 3000f64.max(1200.0 * d.n("long")),
            "oak" | "birch" | "pine" | "apple" | "tree" => 14000.0,
            "beehive" | "stall" | "well" | "cart" | "pots" => 6500.0,
            "crate" | "fence" => 7500.0,
            _ => self.group.budget(),
        }
    }
}

/// What sort of thing a kind is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Ground,
    Nature,
    Houses,
    Parts,
    Goods,
    Things,
    Furniture,
    Inside,
    /// The game's own things, which the mock-up lacks.
    Extra,
}
impl Group {
    /// Its name, as the mock-up writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Group::Ground => "ground",
            Group::Nature => "nature",
            Group::Houses => "houses",
            Group::Parts => "parts",
            Group::Goods => "goods",
            Group::Things => "things",
            Group::Furniture => "furniture",
            Group::Inside => "inside",
            Group::Extra => "extra",
        }
    }
    /// The most triangles a kind of the group may have when it has no budget of its own.
    pub const fn budget(self) -> f64 {
        match self {
            Group::Houses => 40000.0,
            Group::Ground | Group::Nature | Group::Parts | Group::Goods | Group::Things | Group::Furniture | Group::Inside | Group::Extra => 4500.0,
        }
    }
    /// Whether its things stand out of doors, where their lowest point is checked.
    pub const fn outdoors(self) -> bool {
        match self {
            Group::Nature | Group::Houses | Group::Things | Group::Extra => true,
            Group::Ground | Group::Parts | Group::Goods | Group::Furniture | Group::Inside => false,
        }
    }
    /// Whether another seed must give another solid.
    pub const fn varies(self) -> bool {
        match self {
            Group::Goods => false,
            Group::Ground | Group::Nature | Group::Houses | Group::Parts | Group::Things | Group::Furniture | Group::Inside | Group::Extra => true,
        }
    }
}
impl PartialEq<&str> for Group {
    fn eq(&self, name: &&str) -> bool {
        self.name() == *name
    }
}
impl std::fmt::Display for Group {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.name())
    }
}

/// All kinds, in the order the mock-up names them.
pub fn kinds() -> &'static [Kind] {
    static ALL: OnceLock<Vec<Kind>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Vec::new();
        crate::ground::register(&mut all);
        crate::nature::register(&mut all);
        crate::houses::register(&mut all);
        crate::goods::register(&mut all);
        crate::street::register(&mut all);
        crate::furniture::register(&mut all);
        crate::inside::register(&mut all);
        crate::extra::register(&mut all);
        all
    })
}
pub fn kind_of(name: &str) -> Option<&'static Kind> {
    kinds().iter().find(|k| k.name == name)
}
/// A kind as it is when nothing is said: `{kind, seed: 1, ...}` with every number and choice at its plain value.
pub fn plain_of(name: &str) -> Val {
    let mut d = Val::map();
    d.set("kind", name).set("seed", 1.0);
    if let Some(k) = kind_of(name) {
        for r in &k.range {
            d.set(r.key, r.plain);
        }
        for c in &k.choose {
            d.set(c.key, c.plain);
        }
    }
    d
}
/// A description with everything it does not say filled in from the plain one.
pub fn whole_of(t: &Val) -> Val {
    plain_of(t.s("kind")).with(t)
}
/// The solid of a description, built anew.
pub fn build(t: &Val) -> Option<Kit> {
    let d = whole_of(t);
    Some(kind_of(d.s("kind"))?.kit(&d))
}
