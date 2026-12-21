//! A recipe seen from the speaker's side (docs/lingua.md 22.22, R3): the same compiled lines that read a construction
//! tell the realizer which message it can say. Read-only; no new key, nothing interpreted twice.
//!
//! Declared in `bind.rs` as `#[path = "bind_speak.rs"] mod speak;` with
//! `pub(in crate::english) use speak::{spoken, Fix, Spoken, TenseSpec};` (the lead adds both lines).

use super::ent::Told;
use super::{Direction, Fixed, Recipe};
use crate::mcl::{Act, Aspect, Concept, Modality, Role, Tense};

/// What fills a role of the message that no words of the line fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::english) enum Fix {
    Unknown,
    Speaker,
    Addressee,
    Asked,
    /// A description of a concept: the row says it with no words of its own.
    Desc(Concept),
}

/// Where the tense of the event comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::english) enum TenseSpec {
    /// The recipe gives it (`t=past`).
    Is(Tense),
    /// The auxiliary of the line gives it (`t=@x`): any tense of the message.
    Aux,
}

/// A recipe that can be said as well as read (`direction both` or `direction output`), with an event of its own.
#[derive(Clone, Debug)]
pub(in crate::english) struct Spoken {
    pub act: Act,
    pub event: Concept,
    pub negative: bool,
    pub tense: Option<TenseSpec>,
    pub aspect: Option<Aspect>,
    pub modality: Modality,
    /// Role, path from the construction root, and whether the role may be missing.
    pub binds: Vec<(Role, Vec<String>, bool)>,
    pub fixed: Vec<(Role, Fix)>,
    /// Path and the words it may be (`require`).
    pub requires: Vec<(Vec<String>, Vec<String>)>,
}

/// The recipe's speaking side; none for a recipe that only reads (`input`, `lossy`) or whose event comes from a view or a
/// graph (those are said by the old constructions).
pub(in crate::english) fn spoken(r: &Recipe) -> Option<Spoken> {
    if !matches!(r.direction, Direction::Both | Direction::Output) || r.view.is_some() || r.graph.is_some() {
        return None;
    }
    let tense = r.attrs.tense.as_ref().map(|t| match t {
        Told::Is(t) => TenseSpec::Is(*t),
        Told::Aux(_) => TenseSpec::Aux,
    });
    Some(Spoken {
        act: r.act,
        event: r.event?,
        negative: r.negative,
        tense,
        aspect: r.attrs.aspect,
        modality: r.attrs.modality.unwrap_or(Modality::None),
        binds: r.binds.iter().map(|b| (b.role, b.path.clone(), b.opt)).collect(),
        fixed: r
            .fixed
            .iter()
            .map(|(role, f)| {
                let fix = match f {
                    Fixed::Unknown => Fix::Unknown,
                    Fixed::Speaker => Fix::Speaker,
                    Fixed::Addressee => Fix::Addressee,
                    Fixed::Asked => Fix::Asked,
                    Fixed::Desc(concept, _) => Fix::Desc(*concept),
                };
                (*role, fix)
            })
            .collect(),
        requires: r.requires.iter().map(|q| (q.path.clone(), q.words.clone())).collect(),
    })
}
