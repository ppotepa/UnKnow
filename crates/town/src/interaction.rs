//! What one person may be asked or offered: the rows of a person's menu, from what is true now,
//! and how much of a thing the player may be told. Pure: nothing here changes the town.

use lingua::stock::Stock;
use crate::board::{Section, Source};
use crate::commerce::public_offer;
use crate::wait::Mood;
use crate::{Board, Life};
use kernel::PersonId;
use overmind::{Society, DISTRUST};
use sim::Sim;
use world::items::{stock_for, wanted_by};

/// What one person may be asked or offered, by kind. Objects keep `world::capabilities::Action`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum InteractionKind {
    Talk,
    Inspect,
    BrowseWares,
    Trade,
    AskForWork,
    OfferItem,
    AskDirections,
    KnownInfo,
}

/// One row of a person's menu.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Available {
    pub kind: InteractionKind,
    pub enabled: bool,
    pub why_not: Option<&'static str>,
    /// Wares, jobs: a number shown beside the row.
    pub count: u16,
}

/// How much of a thing the player may be told, from least to most private.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Visibility {
    Observable,
    Public,
    Disclosed,
    Private,
}

/// A fact about a person, as far as what the player may be shown of it goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fact {
    Appearance,
    Activity,
    Trade,
    PublicOffer,
    Name,
    SaidInTalk,
    Purse,
    PrivateStock,
    Reserved,
    Belief,
}

/// How private a kind of fact is: what can be seen, what is on show, what was told, what is kept.
pub fn visible(kind: Fact) -> Visibility {
    match kind {
        Fact::Appearance | Fact::Activity => Visibility::Observable,
        Fact::Trade | Fact::PublicOffer => Visibility::Public,
        Fact::Name | Fact::SaidInTalk => Visibility::Disclosed,
        Fact::Purse | Fact::PrivateStock | Fact::Reserved | Fact::Belief => Visibility::Private,
    }
}

/// The fixed wording of a shut row, from the language.
fn line(s: Stock) -> &'static str {
    crate::speech::default_tongue().fixed(&s)
}

/// A row that can be done.
fn row(kind: InteractionKind, count: u16) -> Available {
    Available { kind, enabled: true, why_not: None, count }
}

/// A row that exists but cannot be done now, with the reason.
fn shut(kind: InteractionKind, count: u16, why: &'static str) -> Available {
    Available { kind, enabled: false, why_not: Some(why), count }
}

/// How many open pieces of work `target` stands behind: what they posted or backed on the board
/// (requests still open, leader's jobs they wrote) and the shifts of the place they work at.
fn work_of(sim: &Sim, board: &Board, life: &Life, target: PersonId) -> u16 {
    let place = sim.world().people.get(target.index()).map(|p| p.work);
    let n = board
        .notes
        .iter()
        .filter(|n| match n.source {
            Source::Request(id) => n.section == Section::Requests && life.request(id).is_some_and(|r| r.open() && r.backs(target)),
            Source::Warning(m) => n.section == Section::Work && m & crate::leader::TASK_MARK != 0 && n.author == Some(target),
            Source::Hands(at, _) => n.section == Section::Work && Some(at) == place,
            _ => false,
        })
        .count();
    n.min(u16::MAX as usize) as u16
}

/// The rows for `target`, in menu order, from what is true now. Pure.
pub fn available(sim: &Sim, soc: &Society, board: &Board, life: &Life, player: PersonId, target: PersonId) -> Vec<Available> {
    use InteractionKind::*;
    let mut rows = Vec::new();
    let leaving = life.waiting().is_some_and(|w| w.who == target && w.mood == Mood::Leaving);
    rows.push(if leaving { shut(Talk, 0, line(Stock::ShutTurningAway)) } else { row(Talk, 0) });

    let trade = soc.trades.get(target.index()).map_or("", String::as_str);
    let holds = soc.goods.get(target.index()).is_some_and(|h| !h.items().is_empty());
    let (toward, _) = soc.standing(target, player);
    let distrusts = toward.trust <= DISTRUST;
    if holds || !stock_for(trade).is_empty() {
        let shown = public_offer(soc, sim, target, player).len().min(u16::MAX as usize) as u16;
        rows.push(row(BrowseWares, shown));
        rows.push(if distrusts { shut(Trade, 0, line(Stock::ShutWillNotDeal)) } else { row(Trade, 0) });
    }

    let work = work_of(sim, board, life, target);
    if work > 0 {
        rows.push(row(AskForWork, work));
    }

    let offered = soc.goods.get(player.index()).map_or(0, |h| h.items().iter().filter(|&&(i, _)| wanted_by(trade, i)).count()).min(u16::MAX as usize) as u16;
    if offered > 0 {
        rows.push(if distrusts { shut(OfferItem, offered, line(Stock::ShutWillNotDeal)) } else { row(OfferItem, offered) });
    }

    rows.push(row(Inspect, 0));
    rows.push(row(AskDirections, 0));
    // Whether the player knows anything of them is the game layer's to say; here it is always offered.
    rows.push(row(KnownInfo, 0));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commerce::fixture::{town, Town};
    use world::items::{Holdings, Item};

    const KEEPER: PersonId = PersonId(1);
    const PLAYER: PersonId = PersonId(0);

    fn rows_of(t: &Town) -> Vec<Available> {
        available(&t.sim, &t.soc, &t.board, &t.life, PLAYER, KEEPER)
    }

    fn kinds(rows: &[Available]) -> Vec<InteractionKind> {
        rows.iter().map(|r| r.kind).collect()
    }

    /// A town where person 1 keeps a shop and the player holds nothing.
    fn with_keeper() -> Town {
        let mut t = town();
        t.soc.trades[KEEPER.index()] = "keeper".to_string();
        let mut h = Holdings { coins: 40, ..Holdings::default() };
        h.add(Item::Bread, 3);
        h.add(Item::Coat, 1);
        t.soc.goods[KEEPER.index()] = h;
        t.soc.goods[PLAYER.index()] = Holdings::default();
        t
    }

    #[test]
    fn a_keeper_with_goods_lists_browse_and_trade() {
        let t = with_keeper();
        let rows = rows_of(&t);
        let browse = rows.iter().find(|r| r.kind == InteractionKind::BrowseWares).expect("browse is listed");
        assert!(browse.enabled && browse.count > 0);
        let trade = rows.iter().find(|r| r.kind == InteractionKind::Trade).expect("trade is listed");
        assert!(trade.enabled && trade.why_not.is_none());
    }

    #[test]
    fn a_person_with_nothing_to_sell_has_no_trade_row() {
        let mut t = town();
        t.soc.trades[KEEPER.index()] = "warden".to_string();
        t.soc.goods[KEEPER.index()] = Holdings::default();
        let k = kinds(&rows_of(&t));
        assert!(!k.contains(&InteractionKind::Trade) && !k.contains(&InteractionKind::BrowseWares), "{k:?}");
        assert!(k.contains(&InteractionKind::Talk));
    }

    #[test]
    fn a_distrusted_player_sees_trade_disabled_with_a_reason() {
        let mut t = with_keeper();
        t.soc.minds.adjust(KEEPER, PLAYER, 30, -40, -200);
        let rows = rows_of(&t);
        let trade = rows.iter().find(|r| r.kind == InteractionKind::Trade).expect("trade is listed");
        assert!(!trade.enabled);
        assert_eq!(trade.why_not, Some("They will not deal with you."));
    }

    #[test]
    fn rows_come_in_menu_order() {
        use InteractionKind::*;
        let mut t = with_keeper();
        t.soc.goods[PLAYER.index()].add(Item::Bread, 1);
        let k = kinds(&rows_of(&t));
        let order = [Talk, BrowseWares, Trade, AskForWork, OfferItem, Inspect, AskDirections, KnownInfo];
        let at = |kind| order.iter().position(|&o| o == kind).expect("in the menu order");
        assert!(k.windows(2).all(|w| at(w[0]) < at(w[1])), "{k:?}");
        assert!(k.contains(&OfferItem) && k.contains(&Trade), "{k:?}");
    }

    #[test]
    fn visibility_table_is_fixed() {
        use Fact::*;
        use Visibility::*;
        let table = [
            (Appearance, Observable),
            (Activity, Observable),
            (Fact::Trade, Public),
            (PublicOffer, Public),
            (Name, Disclosed),
            (SaidInTalk, Disclosed),
            (Purse, Private),
            (PrivateStock, Private),
            (Reserved, Private),
            (Belief, Private),
        ];
        for (fact, want) in table {
            assert_eq!(visible(fact), want, "{fact:?}");
        }
        assert!(visible(Appearance) < visible(Belief));
    }
}
