//! What the leader was told of a shortage (`docs/overmind.md` section 12): the held claims that say a Food thing is
//! gone, read once a day by `Chain::day`. Integers only; nothing here draws.

use super::measure_of;
use crate::concepts::things_of_mcl;
use kernel::GameTime;
use lingua::mcl::{Concept, Ent, Message, Node, Role};
use overmind::picture::Measure;
use world::Evidence;

/// The value of a told shortage of Food: milder than the hungry share at its threshold (20 percent, 60), so the
/// hunger report of the same day still wins a lower value. `Chain::day` lowers it when the leader's act threshold
/// is at or below it: a value starts a task only below `alarm_below` (`Leader::act`).
pub(super) const TOLD_SHORTAGE: u8 = 70;

/// The least a held claim is believed, in percent, to count either way: to start a shortage and to take it back.
const CREDIBLE: u32 = 50;

/// The value a told shortage is reported at when nothing measured outranks it: its own, or the largest below the leader's
/// act threshold when its own is not below it, so that a credible claim alone can start a task. An `alarm_below` of 0
/// (a leader who never acts) gives none.
pub(super) fn told_value(v: u8, alarm: u8) -> Option<u8> {
    if v < alarm { Some(v) } else { alarm.checked_sub(1) }
}

/// What a held claim says of a stock: the concept of the thing, whether it says that none is left (negated, or counted
/// zero), and of whom or where it says so. A bare "there is none" has neither a holder nor a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Stock {
    pub of: Concept,
    pub none: bool,
    /// The one who has or lacks it (the `Agent` of the event), as the claim names them.
    pub holder: Option<Ent>,
    /// The place it is said of (the `Place` role), as the claim names it.
    pub place: Option<Ent>,
}

/// Whether the same concept stands on both sides: two descriptions of a kind of thing or place are the same when their concept is (a
/// told "the inn" and "an inn" are the one kind), anything else when the two are equal.
fn same_ent(a: &Ent, b: &Ent) -> bool {
    match (a, b) {
        (Ent::Desc { concept: x, .. }, Ent::Desc { concept: y, .. }) => x == y,
        _ => a == b,
    }
}

/// Whether the later positive claim `later` takes back the shortage `short` (both of the same thing). The told lack of a place
/// ("There is no bread at the inn.") has no holder told (`Ent::Unknown`) and a place: it is taken back by the same lack read the same
/// way, and by the place itself having the stock ("The inn has bread."). It is not taken back by a person's bread ("I have bread.",
/// "Ana has bread": whose bread, and where, is not the place's), nor by a claim of another place, nor by one with no place at all: a
/// partial location or an ambiguous person leaves the shortage standing. A lack with a holder of its own is taken back only by the same
/// holder at the same place, as before.
pub(super) fn takes_back(short: &Stock, later: &Stock) -> bool {
    if later.none || later.of != short.of {
        return false;
    }
    let told_of_a_place = matches!(short.holder, Some(Ent::Unknown)) && short.place.is_some();
    if told_of_a_place {
        let same_place = |p: &Option<Ent>| matches!((p, &short.place), (Some(x), Some(y)) if same_ent(x, y));
        let by_the_place = later.place.is_none() && matches!((&later.holder, &short.place), (Some(h), Some(p)) if matches!(h, Ent::Desc { .. }) && same_ent(h, p));
        return (matches!(later.holder, Some(Ent::Unknown)) && same_place(&later.place)) || by_the_place;
    }
    later.holder == short.holder && later.place == short.place
}

/// What a held claim says of a stock. None for any claim that is not a `Have` of a thing.
pub(super) fn stock_claim(m: &Message) -> Option<Stock> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if *concept != lingua::concepts::Concept::Have.mcl() {
        return None;
    }
    let node_of = |role: Role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let (of, count) = match node_of(Role::Theme)? {
        Node::En(Ent::Desc { concept, count, .. }) => (*concept, *count),
        Node::En(Ent::Kind(concept)) => (*concept, None),
        _ => return None,
    };
    let zero_amount = roles.iter().any(|(r, id)| *r == Role::Amount && matches!(m.nodes.get(usize::from(id.0)), Some(Node::Nu { n: 0, coins: false })));
    let named = |role: Role| match node_of(role) {
        Some(Node::En(e)) => Some(e.clone()),
        _ => None,
    };
    Some(Stock { of, none: attrs.negative || count == Some(0) || zero_amount, holder: named(Role::Agent), place: named(Role::Place) })
}

/// Whether a held claim is believed enough to count: at least `CREDIBLE` percent sure.
fn credible(h: &know::Held) -> bool {
    u32::from(h.confidence.0) * 100 / 65_535 >= CREDIBLE
}

/// The Food measure of what the leader was told is gone: `TOLD_SHORTAGE` when a held claim that is told, at least
/// 50 percent sure and at most 3 days old (from `acquired`) says that a Food thing is none, and no later claim takes
/// it back. A claim takes it back (`takes_back`) when it says the same thing is there, of the same holder and the same place
/// (a located lack: the place itself), was acquired at or after the shortage and is itself at least 50 percent sure: another
/// person's bread, another place's bread and a doubted "there is bread" leave the shortage standing. None otherwise.
pub(super) fn told_shortage(held: &[know::Held], now: GameTime) -> Option<u8> {
    let stocks: Vec<(&know::Held, Stock)> = held.iter()
        .filter_map(|h| stock_claim(h.claim.message()).map(|s| (h, s)))
        .collect();
    for (h, s) in &stocks {
        if !s.none || h.evidence != Evidence::Told || !credible(h) {
            continue;
        }
        if now.since(h.acquired) > 3 * GameTime::DAY {
            continue;
        }
        if !things_of_mcl(s.of).iter().any(|&k| measure_of(k) == Measure::Food) {
            continue;
        }
        let negated_back = stocks.iter().any(|(o, os)| takes_back(s, os) && o.acquired >= h.acquired && credible(o));
        if !negated_back {
            return Some(TOLD_SHORTAGE);
        }
    }
    None
}
