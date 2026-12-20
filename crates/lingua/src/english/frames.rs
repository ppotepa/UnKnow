//! Valency: the complements a verb takes, by pattern, and the MCL role each one fills.
//!
//! Each pattern lists the complements after the verb in order, and for each the role it fills; the
//! subject is the agent unless the class says otherwise ("be" and "cost" take the theme as subject).
//! A particle fills the role of the object it goes with ("give away the bread": the theme).

use crate::mcl::Role;

/// A complement of a verb.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Comp {
    /// A noun phrase: the object.
    Np,
    /// A second noun phrase: "give her bread".
    Np2,
    PpTo,
    PpFor,
    PpAbout,
    PpFrom,
    PpWith,
    PpAgainst,
    PpAlongside,
    PpAt,
    PpIn,
    PpOn,
    /// A that-clause.
    That,
    /// A question clause.
    Wh,
    /// "to" and the base form.
    ToInf,
    /// The "-ing" form.
    Ing,
    /// The base form alone.
    BareInf,
    /// An adjective.
    Adj,
    /// A particle: "away", "up".
    Particle(&'static str),
}

/// One way a verb is used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pattern {
    pub comps: &'static [Comp],
    /// The role each complement fills, in order.
    pub roles: &'static [Role],
    pub example: &'static str,
}

/// The classes of verbs that share constructions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VerbClass {
    Transfer,
    Motion,
    Communication,
    Cognition,
    Perception,
    Creation,
    Change,
    Possession,
    Emotion,
    Consumption,
    Contact,
    Labour,
    Social,
    Stative,
}

/// The patterns of a verb.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Valency {
    pub lemma: &'static str,
    pub class: VerbClass,
    pub patterns: &'static [Pattern],
}

mod rows_a;
mod rows_b;
mod rows_c;

/// The verbs that have a valency.
pub const VALENCY: [Valency; 298] = join(rows_a::ROWS, rows_b::ROWS, rows_c::ROWS);

/// Joins the parts of the table in order; the length is checked at compile time.
const fn join<const A: usize, const B: usize, const C: usize, const N: usize>(a: [Valency; A], b: [Valency; B], c: [Valency; C]) -> [Valency; N] {
    assert!(A + B + C == N);
    let mut out = [a[0]; N];
    let mut at = 0;
    let mut i = 0;
    while i < A { out[at] = a[i]; at += 1; i += 1; }
    let mut i = 0;
    while i < B { out[at] = b[i]; at += 1; i += 1; }
    let mut i = 0;
    while i < C { out[at] = c[i]; at += 1; i += 1; }
    out
}

/// The valency of a verb, if it has one.
pub fn valency(lemma: &str) -> Option<&'static Valency> {
    VALENCY.iter().find(|v| v.lemma == lemma)
}
