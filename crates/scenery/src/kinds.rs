//! The kinds of thing there are (`KINDS_OF` of `spikes/world-2d5/kit.js`).
//!
//! A kind has ranges (numbers with a least and a most) and choices (one of some words); a page or a tool makes its
//! controls from them. A description holds a value for each of them, the kind's name and `seed`.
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
    /// `ground`, `nature`, `houses`, `parts`, `goods`, `things` or `furniture`.
    pub group: &'static str,
    pub range: Vec<Range>,
    pub choose: Vec<Choice>,
    /// Builds the thing into a kit from its description, drawing its numbers from the seed.
    pub make: fn(&mut Kit, &Val, &mut Draw),
    /// The parts of the thing that live by themselves, as a door or a fire, each a description with `name`, `at` and
    /// `turn` (`usable.rs`).
    pub parts: Option<fn(&Val) -> Vec<Val>>,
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
    let kind = kind_of(d.s("kind"))?;
    let mut k = Kit::new();
    let seed = d.n("seed");
    (kind.make)(&mut k, &d, &mut Draw::new(if seed != 0.0 { seed } else { 1.0 }));
    Some(k)
}
