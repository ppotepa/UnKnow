//! The log of a session and what a rebuild compares: each line kept with the replies and the evidence of its effect.

use kernel::PersonId;
use town::speech::DeedOutcome;
use town::item_words::ThingWords;

use super::{Event, Scene, Session};
use crate::chatlab::command::{Class, Command};

/// One line of the session that changed it: a scene or live line that was not refused, with the replies a live
/// line drew (the `Say` events), so that a rebuild can tell what changed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub(crate) line: String,
    pub(crate) cmd: Command,
    pub(crate) says: Vec<Event>,
    pub(crate) evidence: Option<ReplayEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReplayEvidence {
    pub(super) input: u64,
    pub(super) chosen: Option<lingua::mcl::Message>,
    pub(super) earlier: Option<lingua::mcl::Message>,
    pub(super) reply: Option<lingua::mcl::Message>,
    pub(super) delivered: Vec<(usize, lingua::mcl::Message)>,
    pub(super) deeds: Vec<(town::reply::Deed, DeedOutcome)>,
    pub(super) visitor: Option<Possessions>,
    pub(super) counterparty: Option<Counterparty>,
    pub(super) obligations: [i64; 6],
    pub(super) row: RowText,
}

/// The row of a line said (`inspect::row_of`), kept with the evidence of the line. It tells nothing of what the
/// line did, so two evidences are equal whatever their rows are.
#[derive(Clone, Debug)]
pub(crate) struct RowText(pub(super) Vec<String>);

impl PartialEq for RowText {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for RowText {}

/// The scene the log's scene lines make of `base`.
pub(crate) fn folded(base: &Scene, entries: &[Entry]) -> Result<Scene, String> {
    let mut scene = base.clone();
    for e in entries {
        if e.cmd.class() == Class::Scene {
            scene.change(&e.cmd)?;
        }
    }
    Ok(scene)
}

/// A session made from `scene` and the log `entries`: the town is built from the scene, then every live line
/// of the log is said again in order. Returns the session, the notes of the replay, and how many of the live
/// lines' replies changed out of how many.
pub(crate) fn rebuild(base: Scene, scene: Scene, entries: Vec<Entry>) -> Result<(Session, Vec<Event>, usize, usize), String> {
    let mut fresh = Session::new(scene)?;
    let mut notes = std::mem::take(&mut fresh.pending);
    let (mut changed, mut total) = (0, 0);
    let mut log = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.cmd.class() != Class::Live {
            log.push(entry);
            continue;
        }
        total += 1;
        let mut out = Vec::new();
        fresh.live(&entry.line, &entry.cmd, &mut out);
        if let Some(reason) = out.iter().find_map(|e| match e {
            Event::Err(r) => Some(r.clone()),
            _ => None,
        }) {
            notes.push(Event::Info(format!("replay: {}: {reason}", entry.line)));
        }
        let says: Vec<Event> = out.into_iter().filter(|e| matches!(e, Event::Say { .. })).collect();
        let evidence = fresh.evidence.take();
        if says != entry.says || entry.evidence.as_ref().is_some_and(|old| Some(old) != evidence.as_ref()) {
            changed += 1;
        }
        log.push(Entry { says, evidence, ..entry });
    }
    fresh.base = base;
    fresh.log = log;
    Ok((fresh, notes, changed, total))
}

/// Directly observed changes to the visitor, independent of the language
/// and memory systems. A borrowed tool is held but owned by someone else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Possessions {
    coins: i64,
    held: std::collections::BTreeMap<(world::things::Kind, bool), i64>,
}

impl Possessions {
    pub(super) fn of(session: &Session) -> Option<Self> {
        let l = session.town.life.living()?;
        let coins = l.ledger.coins(town::ledger::Account::Person(session.visitor));
        let mut held = std::collections::BTreeMap::new();
        for id in l.things.held_by(session.visitor) {
            let t = l.things.get(id)?;
            let owned = t.owner == world::things::Owner::Person(session.visitor);
            *held.entry((t.kind, owned)).or_default() += i64::from(t.qty);
        }
        Some(Self { coins: i64::from(coins), held })
    }

    pub(super) fn change(self, mut after: Self) -> Self {
        after.coins -= self.coins;
        for (stack, qty) in self.held { *after.held.entry(stack).or_default() -= qty; }
        after.held.retain(|_, qty| *qty != 0);
        after
    }

    pub(super) fn describe(&self) -> String {
        let mut changes = Vec::new();
        if self.coins != 0 { changes.push(format!("coins {:+}", self.coins)); }
        for (&(kind, owned), &qty) in &self.held {
            let status = if owned { "owned" } else { "held" };
            changes.push(format!("{status} {} {qty:+}", kind.name()));
        }
        if changes.is_empty() { "none".into() } else { changes.join(", ") }
    }
}

/// The two possible sellers keep separate books. Observe the actual
/// balances so an incorrect destination of payment cannot pass as a sale.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Counterparty {
    coins: [i64; 2],
    goods: std::collections::BTreeMap<(usize, world::things::Kind), i64>,
}

impl Counterparty {
    pub(super) fn of(session: &Session, target: PersonId) -> Option<Self> {
        use town::ledger::Account;
        use world::things::Owner;
        let l = session.town.life.living()?;
        let site = session.town.sim.world().people.get(target.index())?.work;
        let coins = [Account::Person(target), Account::Place(site)].map(|a| i64::from(l.ledger.coins(a)));
        let mut goods = std::collections::BTreeMap::new();
        for id in l.things.ids() {
            let t = l.things.get(id)?;
            let side = match t.owner {
                Owner::Person(p) if p == target => 0,
                Owner::Place(p) if p == site => 1,
                _ => continue,
            };
            *goods.entry((side, t.kind)).or_default() += i64::from(t.qty);
        }
        Some(Self { coins, goods })
    }

    pub(super) fn change(self, mut after: Self) -> Self {
        for (coins, first) in after.coins.iter_mut().zip(self.coins) { *coins -= first; }
        for (key, qty) in self.goods { *after.goods.entry(key).or_default() -= qty; }
        after.goods.retain(|_, qty| *qty != 0);
        after
    }

    pub(super) fn describe(&self) -> String {
        let sides = ["resident", "workplace"];
        let mut changes = Vec::new();
        for (label, coins) in sides.iter().zip(self.coins) {
            if coins != 0 { changes.push(format!("{label} coins {coins:+}")); }
        }
        for (&(side, kind), &qty) in &self.goods {
            changes.push(format!("{} {} {qty:+}", sides[side], kind.name()));
        }
        if changes.is_empty() { "none".into() } else { changes.join(", ") }
    }
}

pub(super) fn obligations(session: &Session) -> [u32; 6] {
    let c = session.town.life.chat().counters();
    [c.loans, c.loans_returned, c.loans_overdue, c.promises, c.promises_kept, c.promises_broken]
}

#[cfg(test)]
mod tests;
