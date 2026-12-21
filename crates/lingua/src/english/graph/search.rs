//! What a search of the chart notes beyond its reading (B03D): the budgets it runs under, the cause when it was cut
//! short, and the readings that stood at the same cost. The reader is `graph/mod.rs`; nothing here reads a line.

use std::cell::{Cell, RefCell};

use grammar::{Exhausted, SearchBudget, SearchWork};

use crate::english::Reading;
use crate::mcl::{legend, Ent, Message, Node, NodeId};
use crate::plan::SearchStop;

thread_local! {
    /// The budgets this thread searches with (tests inject smaller ones through [`with_budget`]).
    static BUDGET: Cell<SearchBudget> = const { Cell::new(SearchBudget::DEFAULT) };
    /// The account of the open [`turn`], if any: what is left for its searches, and the first stop met.
    static TURN: RefCell<Option<TurnBudget>> = const { RefCell::new(None) };
    /// Whether a listener's read opens one account for the whole turn (see [`listener_turn`]); off keeps one budget per search.
    static TURN_ACCOUNT: Cell<bool> = const { Cell::new(false) };
    /// How many diagnostic scopes are open: a search made inside one observes, and spends none of the turn's account.
    static DIAGNOSTIC: Cell<u32> = const { Cell::new(0) };
    /// What the searches of this thread noted while a [`Watching`] is open.
    static WATCH: RefCell<Watch> = const { RefCell::new(Watch { depth: 0, notes: Vec::new() }) };
}

/// The most notes a watch keeps.
const MAX_NOTES: usize = 32;

/// What a search of the chart found beyond its reading. The input overflow of `over_limit` is no search and never a
/// note: the grammar is not asked about a line over the limit.
#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    /// The search was cut short by a budget or an old cap (`cause`, counted in `work`): nothing it found is a unique winner.
    Incomplete { line: String, cause: Exhausted, work: SearchWork },
    /// Two or more distinct readings stood at the best cost.
    Tie(Tie),
}

/// The neutral cause of a cut search: every grammar cause has its `SearchStop`, one to one, so a gap says why it stopped
/// without a grammar type leaving this module.
impl From<Exhausted> for SearchStop {
    fn from(cause: Exhausted) -> Self {
        match cause {
            Exhausted::Insertions => SearchStop::Insertions,
            Exhausted::EdgeVisits => SearchStop::EdgeVisits,
            Exhausted::Derivations => SearchStop::Derivations,
            Exhausted::PeakItems => SearchStop::PeakItems,
            Exhausted::Visits => SearchStop::Visits,
            Exhausted::Depth => SearchStop::Depth,
            Exhausted::Cycle => SearchStop::Cycle,
            Exhausted::Alternatives => SearchStop::Alternatives,
        }
    }
}

/// Readings of one line that the chart gives at the same best cost, merged only where their messages are equal.
#[derive(Clone, Debug, PartialEq)]
pub struct Tie {
    /// The text the chart read (the spans of the alternatives are bytes of it).
    pub line: String,
    pub alts: Vec<Alt>,
    /// What the readings differ in, among what must be asked. Empty: they differ only in place, time, manner and the like.
    pub touches: Vec<Touch>,
}

impl Tie {
    /// A tie that touches the action, the target, the quantity or an owner is asked about, never settled by the order.
    pub fn asks(&self) -> bool {
        !self.touches.is_empty()
    }
}

/// One reading of a tie: the construction that gave it, its integer cost, the bytes of the words it covers, and its meaning.
#[derive(Clone, Debug, PartialEq)]
pub struct Alt {
    pub construction: String,
    pub cost: u32,
    pub span: (usize, usize),
    pub reading: Reading,
    pub message: Message,
}

/// What a difference between two readings is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Touch {
    Action,
    Target,
    Quantity,
    Ownership,
}

struct Watch {
    depth: usize,
    notes: Vec<Note>,
}

/// Collects the notes of the searches made while it is alive; nested watches share one list, and the list is cleared
/// when the outermost is dropped. A search with no watch open notes nothing.
pub(in crate::english) struct Watching {
    mark: usize,
}

impl Watching {
    pub(in crate::english) fn open() -> Watching {
        WATCH.with(|w| {
            let mut w = w.borrow_mut();
            w.depth += 1;
            Watching { mark: w.notes.len() }
        })
    }

    /// The notes made since this watch opened, in the order made.
    pub(in crate::english) fn notes(&self) -> Vec<Note> {
        WATCH.with(|w| w.borrow().notes.iter().skip(self.mark).cloned().collect())
    }
}

impl Drop for Watching {
    fn drop(&mut self) {
        WATCH.with(|w| {
            let mut w = w.borrow_mut();
            w.depth = w.depth.saturating_sub(1);
            if w.depth == 0 {
                w.notes.clear();
            }
        });
    }
}

/// Whether a watch is open: a search that nobody listens to need not enumerate the readings beside its own.
pub(super) fn watched() -> bool {
    WATCH.with(|w| w.borrow().depth > 0)
}

pub(super) fn note(n: Note) {
    WATCH.with(|w| {
        let mut w = w.borrow_mut();
        if w.depth > 0 && w.notes.len() < MAX_NOTES && !w.notes.contains(&n) {
            w.notes.push(n);
        }
    });
}

/// The one account of a listener's turn: what is left to spend on insertions, edge visits and derivations, and the
/// first stop any search of the turn met. Peak items is a high-water mark, not a sum, so it is not debited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TurnBudget {
    left: SearchBudget,
    stop: Option<SearchStop>,
}

impl TurnBudget {
    fn new(b: SearchBudget) -> TurnBudget {
        TurnBudget { left: b, stop: None }
    }

    /// Debits the work of one search; the first cause is kept.
    fn debit(&mut self, work: SearchWork, cause: Option<Exhausted>) {
        self.left.insertions = self.left.insertions.saturating_sub(work.insertions);
        self.left.edge_visits = self.left.edge_visits.saturating_sub(work.edge_visits);
        self.left.derivations = self.left.derivations.saturating_sub(work.derivations);
        if self.stop.is_none() {
            self.stop = cause.map(SearchStop::from);
        }
    }
}

/// Runs `f` with one shared account of work under `b`: every search started through `graph` inside it debits the
/// account, a later search gets only what is left, and the first exhaustion is kept ([`turn_stop`]). Nested turns
/// share the account of the outermost. Outside a turn each search has the thread's budget, as before.
pub(crate) fn turn<R>(b: SearchBudget, f: impl FnOnce() -> R) -> R {
    struct Close(bool);
    impl Drop for Close {
        fn drop(&mut self) {
            if self.0 {
                TURN.with(|t| *t.borrow_mut() = None);
            }
        }
    }
    let opened = TURN.with(|t| {
        let mut t = t.borrow_mut();
        let fresh = t.is_none();
        if fresh {
            *t = Some(TurnBudget::new(b));
        }
        fresh
    });
    let _close = Close(opened);
    f()
}

/// The first stop a search of the open turn met, when a turn is open and one search was cut.
pub(crate) fn turn_stop() -> Option<SearchStop> {
    TURN.with(|t| t.borrow().and_then(|t| t.stop))
}

/// What is left of the open turn's account (tests).
#[cfg(test)]
pub(super) fn turn_left() -> Option<SearchBudget> {
    TURN.with(|t| t.borrow().map(|t| t.left))
}

/// The budgets of this thread's next search: what is left of the turn's account inside a turn, else the thread's own.
pub(super) fn budget() -> SearchBudget {
    if diagnostic_open() {
        return BUDGET.with(Cell::get);
    }
    TURN.with(|t| t.borrow().map(|t| t.left)).unwrap_or_else(|| BUDGET.with(Cell::get))
}

/// Debits the work of a finished search from the open turn's account (nothing outside a turn).
pub(super) fn spend(work: SearchWork, cause: Option<Exhausted>) {
    if diagnostic_open() {
        return;
    }
    TURN.with(|t| {
        if let Some(t) = t.borrow_mut().as_mut() {
            t.debit(work, cause);
        }
    });
}

fn diagnostic_open() -> bool {
    DIAGNOSTIC.with(|d| d.get() > 0)
}

/// Runs `f` as a diagnostic: the searches it makes (the readings that stood beside the winner, for a watch) run under
/// the thread's own budget and debit nothing from the turn's account, so that what the reader chooses does not depend
/// on whether anybody watches (B03D). What they find is noted for the watch, never used to choose.
pub(super) fn diagnostic<R>(f: impl FnOnce() -> R) -> R {
    struct Close;
    impl Drop for Close {
        fn drop(&mut self) {
            DIAGNOSTIC.with(|d| d.set(d.get().saturating_sub(1)));
        }
    }
    DIAGNOSTIC.with(|d| d.set(d.get() + 1));
    let _close = Close;
    f()
}

/// Switches the one account per listener turn on or off for this thread (default off: one budget per search).
pub(crate) fn set_turn_account(on: bool) {
    TURN_ACCOUNT.with(|c| c.set(on));
}

/// Whether this thread opens one account per listener turn.
pub(crate) fn turn_account() -> bool {
    TURN_ACCOUNT.with(Cell::get)
}

/// Runs the primary read of a listener's turn. With [`set_turn_account`] on, every search of the read (the sentence
/// chart, each composition child, completion and repair) debits one account that starts as the thread's budget, and
/// the first stop met comes back with the result; the caller refuses any deed then. Off, `f` runs as it always did and
/// there is no stop.
pub(crate) fn listener_turn<R>(f: impl FnOnce() -> R) -> (R, Option<SearchStop>) {
    if !turn_account() {
        return (f(), None);
    }
    let b = BUDGET.with(Cell::get);
    turn(b, || {
        let out = f();
        (out, turn_stop())
    })
}

/// Runs `f` with the chart searching under `b` on this thread (a test injects a limit this way).
#[cfg(test)]
pub(in crate::english) fn with_budget<R>(b: SearchBudget, f: impl FnOnce() -> R) -> R {
    struct Restore(SearchBudget);
    impl Drop for Restore {
        fn drop(&mut self) {
            BUDGET.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(BUDGET.with(|c| c.replace(b)));
    f()
}

/// What the readings of one line differ in. Differences of place, time, manner and the like are not listed.
fn touched(a: &Message, b: &Message) -> Vec<Touch> {
    use std::collections::{BTreeMap, BTreeSet};
    type Facts = BTreeMap<(&'static str, &'static str), Vec<[String; 3]>>;
    fn show(m: &Message, id: NodeId, counts: bool, holders: bool, depth: u8) -> String {
        let Some(node) = m.nodes.get(usize::from(id.0)).filter(|_| depth > 0) else { return String::new() };
        let below = |n: &NodeId| show(m, *n, counts, holders, depth - 1);
        match node {
            Node::En(Ent::Desc { concept, count, qualities, of, .. }) => format!(
                "{}/{}/{:?}/{}",
                legend::name_of(*concept),
                if counts { format!("{count:?}") } else { String::new() },
                qualities.iter().map(|q| legend::name_of(*q)).collect::<Vec<_>>(),
                of.as_ref().filter(|_| holders).map(below).unwrap_or_default(),
            ),
            Node::En(Ent::Name(k)) => m.names.get(usize::from(*k)).cloned().unwrap_or_default(),
            Node::Ev { concept, roles, .. } => format!(
                "{}({})",
                legend::name_of(*concept),
                roles.iter().map(|(r, n)| format!("{}={}", r.name(), below(n))).collect::<Vec<_>>().join(",")
            ),
            Node::Op { op, args } => format!("{op:?}({})", args.iter().map(below).collect::<Vec<_>>().join(",")),
            other => format!("{other:?}"),
        }
    }
    // The roles of every event with the fillers at three depths (plain, with counts, with holders), and the shape: the
    // events and operators, with their denial.
    fn facts(m: &Message) -> (Facts, Vec<String>) {
        let mut facts = Facts::new();
        let mut shape = Vec::new();
        for node in &m.nodes {
            match node {
                Node::Ev { concept, roles, attrs } => {
                    shape.push(format!("{}{}", legend::name_of(*concept), if attrs.negative { "!" } else { "" }));
                    for (role, id) in roles {
                        let row = [show(m, *id, false, false, 4), show(m, *id, true, false, 4), show(m, *id, true, true, 4)];
                        facts.entry((legend::name_of(*concept), role.name())).or_default().push(row);
                    }
                }
                Node::Op { op, .. } => shape.push(format!("{op:?}")),
                _ => {}
            }
        }
        facts.values_mut().for_each(|rows| rows.sort());
        shape.sort();
        (facts, shape)
    }
    let ((fa, sa), (fb, sb)) = (facts(a), facts(b));
    let mut out = Vec::new();
    if a.act != b.act || sa != sb {
        out.push(Touch::Action);
    }
    let level = |rows: Option<&Vec<[String; 3]>>, at: usize| rows.map(|r| r.iter().map(|x| x[at].clone()).collect::<Vec<_>>()).unwrap_or_default();
    let keys: BTreeSet<_> = fa.keys().chain(fb.keys()).copied().collect();
    for key in keys {
        let (x, y) = (fa.get(&key), fb.get(&key));
        if level(x, 0) != level(y, 0) {
            match key.1 {
                "agent" | "recipient" | "source" | "beneficiary" | "side" => out.push(Touch::Ownership),
                "amount" => out.push(Touch::Quantity),
                "patient" | "theme" | "goal" | "topic" => out.push(Touch::Target),
                _ => {}
            }
        } else if level(x, 1) != level(y, 1) {
            out.push(Touch::Quantity);
        } else if level(x, 2) != level(y, 2) {
            out.push(Touch::Ownership);
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The tie of readings given at one cost: equal messages are one reading, and none stands for another. None when one
/// reading is left.
pub(in crate::english) fn tie_of(line: &str, alts: Vec<Alt>) -> Option<Tie> {
    let mut distinct: Vec<Alt> = Vec::new();
    for alt in alts {
        if !distinct.iter().any(|known| known.message == alt.message) {
            distinct.push(alt);
        }
    }
    if distinct.len() < 2 {
        return None;
    }
    let mut touches: Vec<Touch> = distinct[1..].iter().flat_map(|alt| touched(&distinct[0].message, &alt.message)).collect();
    touches.sort();
    touches.dedup();
    Some(Tie { line: line.to_string(), alts: distinct, touches })
}
