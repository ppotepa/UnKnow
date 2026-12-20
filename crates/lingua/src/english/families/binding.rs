//! The binding of the families (docs/lingua.md 22, packet B03A): one set of rows says, for each view of a
//! family, which syntax slot of a clause fills which typed family role and which MCL role carries it.
//!
//! The rows are derived from three tables and stand between them and the two directions of the language:
//!
//! * `families.txt` (views, carriers, converses, senses and attachments, as [`Families`] holds them),
//! * the valency of the lemma each sense names (`frames.rs`), which gives the slots of a verb,
//! * the MCL legend (`docs/mcl-legend.tsv`), which says which roles an event needs.
//!
//! A row is keyed by (template of the grammar, view, valency pattern, slot). The reading of a preposition
//! ([`Binding::parse`], used by `attach.rs`) and the wording of a clause ([`Binding::realise`] and
//! [`Binding::lost`], used by `constructions/simple/clauses.rs`) are both indexes over the same rows; there
//! is no second table. The two templates of the grammar that carry a clause with a verb, `statement` and
//! `aux-question`, differ in word order and not in binding, and [`validate`] says so for every row.
//!
//! A slot the view cannot say (a family role with no MCL carrier, a role the legend allows and the view
//! does not carry) has a row with no carrier: it is declared and unsaid, never relabelled to another role.
//! A view with no converse is legal. A refused set of rows names the file, the line and the keys.

// The checks and the listing of the rows are used by tests and by the registration of a construction (B03F).
#![cfg_attr(not(test), allow(dead_code))]

use std::fmt;

use super::{Families, Kind, RoleId, ViewId};
use crate::english::entry;
use crate::english::frames::{self, Comp};
use crate::english::morph::Cat;
use crate::mcl::legend;
use crate::mcl::Role;

/// The file the rows come from, for the errors.
pub const FILE: &str = "languages/en/families.txt";

/// The roles a clause says as a complement of their own, after a preposition. The wording of a clause checks that
/// none of them is dropped. The recipient is left out: its slot is chosen by the dative alternation of the verb
/// (`recipient_function`), and the oracle tests hold it.
pub const COMPLEMENT_ROLES: [Role; 3] = [Role::Source, Role::Amount, Role::Beneficiary];

/// The construction that tells a stock where a place holds it ("There is no bread at the inn."): its symbol in
/// `grammar.txt`, the event it means, the word of the determiner that lacks, and the prepositions of its place.
pub struct Existential {
    pub construction: &'static str,
    pub concept: &'static str,
    pub lacks: &'static str,
    pub places: [&'static str; 2],
}

/// The existential of English: the thing is the theme, the place the place, the holder not known.
pub const EXISTENTIAL: Existential = Existential { construction: "there-is", concept: "Have", lacks: "no", places: ["at", "in"] };

/// A template of the grammar that carries a clause with a verb.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Template {
    Statement,
    AuxQuestion,
}

impl Template {
    pub const ALL: [Template; 2] = [Template::Statement, Template::AuxQuestion];

    /// The name of the template in `grammar.txt`.
    pub fn symbol(self) -> &'static str {
        match self {
            Template::Statement => "statement",
            Template::AuxQuestion => "aux-question",
        }
    }
}

/// A place of the clause that a role takes.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Slot {
    Subject,
    /// The first noun phrase after the verb.
    Object,
    /// The second noun phrase after the verb ("give her bread": the bread).
    SecondObject,
    Prep(String),
}

impl Slot {
    pub fn name(&self) -> String {
        match self {
            Slot::Subject => "subject".to_string(),
            Slot::Object => "object".to_string(),
            Slot::SecondObject => "second-object".to_string(),
            Slot::Prep(p) => format!("prep {p}"),
        }
    }
}

/// Where a row comes from: one pattern of the valency of a lemma, or an attachment of the file.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Pattern {
    Valency { lemma: &'static str, index: u8 },
    Attached,
}

impl Pattern {
    pub fn name(self) -> String {
        match self {
            Pattern::Valency { lemma, index } => format!("{lemma}#{index}"),
            Pattern::Attached => "attach".to_string(),
        }
    }
}

/// One binding: a slot of a view, the family role it fills and the MCL role that carries it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Row {
    pub template: Template,
    pub view: ViewId,
    pub pattern: Pattern,
    pub slot: Slot,
    /// The kind of the phrase an attachment takes; none for a slot of the valency.
    pub child: Option<Kind>,
    /// The MCL role the slot fills; none when the view has no carrier for an attachment's family role.
    pub mcl: Option<Role>,
    /// The family role the view carries that MCL role as; none when the view does not carry it.
    pub role: Option<RoleId>,
    /// The legend needs the MCL role (or one of its alternatives).
    pub required: bool,
    /// The other slot the same role legally takes in the same view (the dative alternation: "give her bread",
    /// "give bread to her").
    pub inverse: Option<Slot>,
    /// The line of `families.txt` the row stands for (the view, or the attachment).
    pub line: usize,
}

impl Row {
    /// The attachments "for money" and "for a person" share a preposition and differ by the kind of their child.
    fn key(&self) -> (Template, ViewId, Pattern, &Slot, Option<Kind>) {
        (self.template, self.view, self.pattern, &self.slot, self.child)
    }
}

/// What a row of the parse index gives.
#[derive(Clone, Copy, Debug)]
pub struct Bound<'a> {
    pub role: RoleId,
    /// None when the view cannot say the role: the attachment is declared and a message cannot hold it.
    pub mcl: Option<Role>,
    pub row: &'a Row,
}

/// A slot a clause used, as the wording sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Said {
    Subject,
    /// A noun phrase with no preposition.
    Bare,
    Prep(&'static str),
}

fn fits(slot: &Slot, said: Said) -> bool {
    match (slot, said) {
        (Slot::Subject, Said::Subject) => true,
        (Slot::Object | Slot::SecondObject, Said::Bare) => true,
        (Slot::Prep(p), Said::Prep(q)) => p == q,
        _ => false,
    }
}

/// The rows of a table of families, and the two indexes both directions read.
#[derive(Clone, Debug, Default)]
pub struct Binding {
    rows: Vec<Row>,
    /// (view, preposition, kind of the phrase, row) of the attachments, sorted.
    parse: Vec<(ViewId, String, Kind, usize)>,
    /// (view, MCL role, row) of every row that has a carrier, sorted.
    realise: Vec<(ViewId, Role, usize)>,
}

fn slot_of(comp: Comp) -> Option<Slot> {
    let prep = |p: &str| Some(Slot::Prep(p.to_string()));
    match comp {
        Comp::Np => Some(Slot::Object),
        Comp::Np2 => Some(Slot::SecondObject),
        Comp::PpTo => prep("to"),
        Comp::PpFor => prep("for"),
        Comp::PpAbout => prep("about"),
        Comp::PpFrom => prep("from"),
        Comp::PpWith => prep("with"),
        Comp::PpAgainst => prep("against"),
        Comp::PpAlongside => prep("alongside"),
        Comp::PpAt => prep("at"),
        Comp::PpIn => prep("in"),
        Comp::PpOn => prep("on"),
        // A clause, an infinitive, an adjective or a particle fills no slot a family binds.
        _ => None,
    }
}

impl Binding {
    /// The rows of a table of families, derived from its views, senses and attachments, the valency of the lemmas
    /// the senses name and the legend.
    pub fn derive(f: &Families) -> Binding {
        let mut rows = Vec::new();
        for template in Template::ALL {
            for (v, view) in f.views.iter().enumerate() {
                let id = ViewId(v as u16);
                let required = |mcl: Role| {
                    legend::signature(view.concept).needs.iter().any(|alt| alt.contains(&mcl))
                };
                let valency_row = |pattern: Pattern, slot: Slot, mcl: Role| Row {
                    template,
                    view: id,
                    pattern,
                    slot,
                    child: None,
                    mcl: Some(mcl),
                    role: view.role_of_mcl(mcl),
                    required: required(mcl),
                    inverse: None,
                    line: view.line,
                };
                for sense in f.senses.iter().filter(|s| s.view == id) {
                    let Some(val) = frames::valency(&sense.lemma) else { continue };
                    for (index, pattern) in val.patterns.iter().enumerate() {
                        let key = Pattern::Valency { lemma: val.lemma, index: index as u8 };
                        rows.push(valency_row(key, Slot::Subject, Role::Agent));
                        for (comp, role) in pattern.comps.iter().zip(pattern.roles.iter()) {
                            if let Some(slot) = slot_of(*comp) {
                                rows.push(valency_row(key, slot, *role));
                            }
                        }
                    }
                }
                for a in f.attachments.iter().filter(|a| a.view == id) {
                    rows.push(Row {
                        template,
                        view: id,
                        pattern: Pattern::Attached,
                        slot: Slot::Prep(a.prep.clone()),
                        child: Some(a.child),
                        mcl: view.mcl_of_role(a.role),
                        role: Some(a.role),
                        required: false,
                        inverse: None,
                        line: a.line,
                    });
                }
            }
        }
        link_inverses(&mut rows);
        Binding::from_rows(rows)
    }

    /// The indexes over a set of rows (the rows are sorted by key). A test builds a mutated set this way.
    pub fn from_rows(mut rows: Vec<Row>) -> Binding {
        rows.sort_by(|a, b| a.key().cmp(&b.key()));
        let mut parse = Vec::new();
        let mut realise = Vec::new();
        for (i, r) in rows.iter().enumerate().filter(|(_, r)| r.template == Template::Statement) {
            if let (Slot::Prep(p), Some(child), Pattern::Attached) = (&r.slot, r.child, r.pattern) {
                parse.push((r.view, p.clone(), child, i));
            }
            if let Some(mcl) = r.mcl {
                realise.push((r.view, mcl, i));
            }
        }
        parse.sort_by(|a, b| (a.0, a.1.as_str(), a.2).cmp(&(b.0, b.1.as_str(), b.2)));
        realise.sort();
        Binding { rows, parse, realise }
    }

    /// Every row, sorted by template, view, pattern and slot.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// What a preposition with a phrase of a kind fills in a view: the family role and the MCL role that carries
    /// it. A person or an animal also takes the attachment of a being.
    pub fn parse(&self, view: ViewId, prep: &str, child: Kind) -> Option<Bound<'_>> {
        let exact = |kind: Kind| {
            self.parse
                .binary_search_by(|(v, p, k, _)| (*v, p.as_str(), *k).cmp(&(view, prep, kind)))
                .ok()
                .map(|i| &self.rows[self.parse[i].3])
        };
        let row = exact(child).or_else(|| match child {
            Kind::Person | Kind::Animal => exact(Kind::Being),
            _ => None,
        })?;
        Some(Bound { role: row.role?, mcl: row.mcl, row })
    }

    /// The rows that give an MCL role of a view a slot, from the valency and the attachments alike.
    pub fn realise(&self, view: ViewId, mcl: Role) -> Vec<&Row> {
        let start = self.realise.partition_point(|(v, r, _)| (*v, *r) < (view, mcl));
        self.realise[start..]
            .iter()
            .take_while(|(v, r, _)| (*v, *r) == (view, mcl))
            .map(|(_, _, i)| &self.rows[*i])
            .collect()
    }

    /// The slots an MCL role of a view legally takes, sorted and without repeats.
    pub fn slots(&self, view: ViewId, mcl: Role) -> Vec<&Slot> {
        let mut slots: Vec<&Slot> = self.realise(view, mcl).into_iter().map(|r| &r.slot).collect();
        slots.sort();
        slots.dedup();
        slots
    }

    /// The first of `present` (MCL roles of a message the clause has to say) that the view binds to a slot and
    /// that no slot `said` fills: a dropped amount, a missing source. A role the view has no row for is not
    /// checked, and one slot never says two roles.
    pub fn lost(&self, view: ViewId, present: &[Role], said: &[Said]) -> Option<Role> {
        let mut open = vec![true; said.len()];
        for role in present {
            let legal = self.realise(view, *role);
            if legal.is_empty() {
                continue;
            }
            let hit = said.iter().enumerate().position(|(i, s)| open[i] && legal.iter().any(|r| fits(&r.slot, *s)));
            match hit {
                Some(i) => open[i] = false,
                None => return Some(*role),
            }
        }
        None
    }
}

/// Gives each valency row the other slot its role takes in the same view, if there is one.
fn link_inverses(rows: &mut [Row]) {
    let slots: Vec<(Template, ViewId, Role, Slot)> = rows
        .iter()
        .filter(|r| matches!(r.pattern, Pattern::Valency { .. }))
        .filter_map(|r| r.mcl.map(|m| (r.template, r.view, m, r.slot.clone())))
        .collect();
    for r in rows.iter_mut() {
        let (Some(m), Pattern::Valency { .. }) = (r.mcl, r.pattern) else { continue };
        r.inverse = slots
            .iter()
            .filter(|(t, v, mm, s)| *t == r.template && *v == r.view && *mm == m && *s != r.slot)
            .map(|(_, _, _, s)| s.clone())
            .min();
    }
}

/// Why a set of rows is refused.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Fault {
    /// A sense names a lemma the lexicon has no verb for.
    UnknownLemma,
    /// A sense names a lemma with no valency.
    NoValency,
    /// A role the legend needs, and no carrier of the view says it.
    UnmappedRequired(Role),
    /// The kind of the phrase is not the kind of the family role.
    IncompatibleKind { role: Kind, child: Option<Kind> },
    /// The valency and an attachment give one slot of a view two roles.
    ConflictingRole,
    /// The inverse of a row is no slot of the same role in the same view.
    BrokenInverse,
    /// A role of a view has no carrier in its converse.
    BrokenConverse,
    /// Two rows with one key.
    DuplicateKey,
    /// A row of one template has no equal in the other.
    TemplatesDiverge,
}

/// A refused set of rows: the file, the line of the record, and the keys that conflict.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Error {
    pub file: &'static str,
    pub row: usize,
    pub keys: String,
    pub fault: Fault,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} line {}: ", self.file, self.row)?;
        match &self.fault {
            Fault::UnknownLemma => write!(f, "the lexicon has no verb for the sense")?,
            Fault::NoValency => write!(f, "the sense has no valency")?,
            Fault::UnmappedRequired(r) => write!(f, "the legend needs {} and no carrier says it", r.name())?,
            Fault::IncompatibleKind { role, child } => match child {
                Some(c) => write!(f, "a {} phrase cannot fill a {} role", c.name(), role.name())?,
                None => write!(f, "a {} role cannot be the subject", role.name())?,
            },
            Fault::ConflictingRole => write!(f, "the valency and an attachment give the slot two roles")?,
            Fault::BrokenInverse => write!(f, "the inverse is no other slot of the role")?,
            Fault::BrokenConverse => write!(f, "a role has no carrier in the converse view")?,
            Fault::DuplicateKey => write!(f, "two rows have the same keys")?,
            Fault::TemplatesDiverge => write!(f, "the templates bind the slot differently")?,
        }
        write!(f, " [{}]", self.keys)
    }
}

fn kind_fits(role: Kind, child: Kind) -> bool {
    role == child || (role == Kind::Being && matches!(child, Kind::Person | Kind::Animal))
}

fn keys_of(f: &Families, r: &Row) -> String {
    let child = r.child.map_or(String::new(), |k| format!(" {}", k.name()));
    format!("{} {} {} {}{}", r.template.symbol(), f.view_name(r.view), r.pattern.name(), r.slot.name(), child)
}

/// What a row binds, for an error: the family role it fills and the MCL role that carries it (a dash for none).
fn bound_of(f: &Families, r: &Row) -> String {
    format!("{}/{}", r.role.map_or("-", |x| f.role_name(x)), r.mcl.map_or("-", |m| m.name()))
}

/// The rows as the other template must hold them.
fn bound_as(r: &Row) -> (ViewId, Pattern, &Slot, Option<RoleId>, Option<Role>, Option<Kind>) {
    (r.view, r.pattern, &r.slot, r.role, r.mcl, r.child)
}

/// Checks a set of rows against the table they were derived from: the lemmas of the senses, the roles the legend
/// needs, the types of the phrases, the inverses, the converses, the keys and the two templates.
pub fn validate(f: &Families, rows: &[Row]) -> Result<(), Error> {
    let plain = |row: usize, keys: String, fault: Fault| Error { file: FILE, row, keys, fault };
    for s in f.senses() {
        if !entry::entries_for(&s.lemma).any(|e| e.cat == Cat::Verb) {
            return Err(plain(s.line, format!("sense {}", s.lemma), Fault::UnknownLemma));
        }
        if frames::valency(&s.lemma).is_none() {
            return Err(plain(s.line, format!("sense {}", s.lemma), Fault::NoValency));
        }
    }
    for view in &f.views {
        for alt in legend::signature(view.concept).needs {
            if !alt.iter().any(|r| view.role_of_mcl(*r).is_some()) {
                return Err(plain(view.line, format!("view {}", view.name), Fault::UnmappedRequired(alt[0])));
            }
        }
        let Some(other) = view.converse else { continue };
        let to = &f.views[other.0 as usize];
        for (mcl, role) in &view.carriers {
            if to.mcl_of_role(*role).is_none() {
                let keys = format!("converse {} {} {}", view.name, to.name, mcl.name());
                return Err(plain(view.line, keys, Fault::BrokenConverse));
            }
        }
    }
    let mut order: Vec<&Row> = rows.iter().collect();
    order.sort_by(|a, b| a.key().cmp(&b.key()));
    if let Some(w) = order.windows(2).find(|w| w[0].key() == w[1].key()) {
        // both bindings of the one key are named: a row that repeats another and a row that contradicts it differ here
        let both = format!("{}; line {} binds {}, line {} binds {}", keys_of(f, w[1]), w[0].line, bound_of(f, w[0]), w[1].line, bound_of(f, w[1]));
        return Err(plain(w[1].line, both, Fault::DuplicateKey));
    }
    for r in rows {
        let at = |fault: Fault| plain(r.line, keys_of(f, r), fault);
        if let Some(role) = r.role {
            let want = f.role_kind(role);
            match (&r.slot, r.child) {
                (_, Some(child)) if !kind_fits(want, child) => {
                    return Err(at(Fault::IncompatibleKind { role: want, child: Some(child) }));
                }
                (Slot::Subject, _) if !matches!(want, Kind::Person | Kind::Being | Kind::Animal) => {
                    return Err(at(Fault::IncompatibleKind { role: want, child: None }));
                }
                (Slot::Prep(p), None) => {
                    let clash = f.attachments.iter().any(|a| a.view == r.view && a.prep == *p && kind_fits(want, a.child) && a.role != role);
                    if clash {
                        return Err(at(Fault::ConflictingRole));
                    }
                }
                _ => {}
            }
        }
        if let (true, None, Some(mcl)) = (r.required, r.role, r.mcl) {
            let view = &f.views[r.view.0 as usize];
            let carried = legend::signature(view.concept).needs.iter().any(|alt| alt.contains(&mcl) && alt.iter().any(|x| view.role_of_mcl(*x).is_some()));
            if !carried {
                return Err(at(Fault::UnmappedRequired(mcl)));
            }
        }
        if let Some(inverse) = &r.inverse {
            let other = rows.iter().any(|o| o.template == r.template && o.view == r.view && o.mcl == r.mcl && o.slot == *inverse && *inverse != r.slot);
            if r.mcl.is_none() || !other {
                return Err(at(Fault::BrokenInverse));
            }
        }
        let twin = rows.iter().any(|o| o.template != r.template && bound_as(o) == bound_as(r));
        if !twin {
            return Err(at(Fault::TemplatesDiverge));
        }
    }
    Ok(())
}

/// Derives the rows of a table and checks them.
pub fn check(f: &Families) -> Result<Binding, Error> {
    let binding = Binding::derive(f);
    validate(f, binding.rows())?;
    Ok(binding)
}
