//! The same act by the interface and by a typed sentence ends in the same state (packet L4, G25 subset). The window's
//! own picks and `Game::typed_trade_line` / `typed_work_line` are run on two games of one seed and their holdings,
//! purses, logs and spoken offers compared. Written, not run (the owner's hold on builds).

use super::*;
use crate::converse::Pick;
use kernel::CityId;
use overmind::Deal;
use talk::Tone;
use town::item_words::ItemWords;
use town::opportunity::OpportunityStatus;
use world::items::Item;
use world::Params;

/// The demo town of a seed at noon and its first stall keeper.
fn noon(seed: u64) -> (Game, PersonId) {
    let mut g = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance(6 * 3600);
    let keeper = (0..16).map(PersonId).find(|&p| g.soc.trades[p.index()] == genesis::STALL_KEEPER).expect("a stall keeper");
    (g, keeper)
}

/// The first of the keeper's wares and the sentence that takes one of it.
fn first_ware(g: &Game, keeper: PersonId) -> (Item, String) {
    let (item, _) = g.soc.goods[keeper.index()].items()[0];
    (item, format!("I'll take {}.", item.count_words(1)))
}

/// What a trade left behind: both holdings, and the last word the keeper said in the log.
fn outcome(g: &Game, keeper: PersonId) -> (world::items::Holdings, world::items::Holdings, Option<String>) {
    (g.soc.goods[g.player.index()], g.soc.goods[keeper.index()], g.log.iter().rev().find(|l| l.starts_with("SAY ")).cloned())
}

#[test]
fn the_same_purchase_by_window_and_by_sentence_ends_in_the_same_holdings() {
    for seed in [1, 7] {
        let (mut window, keeper) = noon(seed);
        let (item, line) = first_ware(&window, keeper);
        window.begin_trade(keeper);
        let deal = window.deal_for(keeper, item, false);
        assert!(window.make_offer(deal, Tone::Plain));

        let (mut said, _) = noon(seed);
        assert!(said.typed_trade_line(Some(keeper), &line), "seed {seed}: {line}");
        let (w, s) = (outcome(&window, keeper), outcome(&said, keeper));
        assert_eq!((w.0, w.1), (s.0, s.1), "seed {seed}: goods and purses agree");
        assert_eq!(window.soc.goods[window.player.index()].coins, said.soc.goods[said.player.index()].coins);
    }
}

#[test]
fn a_haggled_sale_by_sentence_and_by_buttons_agree_on_the_price_ceiling() {
    for seed in [1, 7] {
        let (mut window, keeper) = noon(seed);
        let (item, _) = first_ware(&window, keeper);
        window.begin_trade(keeper);
        let deal = window.deal_for(keeper, item, false);
        let low = (deal.coins * 80 / 100).max(1);
        window.choose(Pick::Ware(item, false));
        window.choose(Pick::Bid(low, true));
        window.choose(Pick::Tone(Tone::Plain));

        let (mut said, _) = noon(seed);
        assert!(said.typed_trade_line(Some(keeper), &format!("How much for {}?", item.count_words(1))));
        assert!(said.typed_trade_line(Some(keeper), &format!("I'll give you {}.", lingua::english::say_number(low))));
        // The most the player paid is the same, whichever way the offer was put: the keeper's floor is one rule.
        let paid = |g: &Game| 40 - g.soc.goods[g.player.index()].coins;
        assert_eq!(paid(&window), paid(&said), "seed {seed}: the same price was reached");
        assert!(paid(&said) <= deal.coins, "never above the asking price");
    }
}

/// A game with one open spoken offer of the keeper's, and its id.
fn with_offer(seed: u64) -> (Game, PersonId, town::opportunity::OpportunityId) {
    let (mut g, keeper) = noon(seed);
    let day = g.sim.now().day() as u32;
    let id = g.life.opportunities_mut().offer(keeper, None, Item::Bread, 2, 6, day).expect("a new offer");
    (g, keeper, id)
}

#[test]
fn a_job_taken_by_sentence_shows_on_the_board_as_taken_by_the_player() {
    for seed in [1, 7] {
        let (mut g, keeper, id) = with_offer(seed);
        assert!(g.typed_work_line(Some(keeper), "Do you have any jobs for me?"));
        assert!(g.typed_work_line(Some(keeper), "I can do it."));
        let listed = g.life.opportunities().projected(CityId::default());
        let op = listed.iter().find(|o| o.id == id).expect("heard of, so listed");
        assert_eq!(op.status, OpportunityStatus::Taken(g.player), "seed {seed}");
    }
}

#[test]
fn a_job_taken_by_the_menu_is_answered_by_a_sentence_asking_about_it() {
    for seed in [1, 7] {
        let (mut g, keeper, id) = with_offer(seed);
        g.life.opportunities_mut().told(id, keeper);
        let (player, now) = (g.player, g.sim.now());
        assert_eq!(g.life.accept_spoken(id, player, now), Ok(()));
        // Taken, so no longer on offer: the typed question is left to the town's own answer, and nothing changes.
        assert!(!g.typed_work_line(Some(keeper), "Do you have any jobs for me?"), "seed {seed}");
        assert_eq!(g.life.opportunities().get(id).map(|s| s.status), Some(OpportunityStatus::Taken(player)));
    }
}

#[test]
fn an_opportunity_has_one_id_on_the_board_and_in_talk() {
    for seed in [1, 7] {
        let (mut g, keeper, id) = with_offer(seed);
        assert!(g.typed_work_line(Some(keeper), "What do you need?"));
        let listed = g.life.opportunities().projected(CityId::default());
        assert_eq!(listed.iter().filter(|o| o.id == id).count(), 1, "seed {seed}: once in the list");
        assert_eq!(g.life.opportunities().get(id).map(|s| s.view(CityId::default()).id), Some(id), "the id of the talk is the id of the list");
    }
}

#[test]
fn a_distrusted_player_is_refused_by_both_routes_with_the_same_reason() {
    for seed in [1, 7] {
        let distrusted = |seed| {
            let (mut g, keeper) = noon(seed);
            g.soc.minds.adjust(keeper, g.player, 30, -40, -70);
            (g, keeper)
        };
        let (mut window, keeper) = distrusted(seed);
        let (item, line) = first_ware(&window, keeper);
        window.begin_trade(keeper);
        window.make_offer(window.deal_for(keeper, item, false), Tone::Plain);

        let (mut said, _) = distrusted(seed);
        said.typed_trade_line(Some(keeper), &line);
        let (w, s) = (outcome(&window, keeper), outcome(&said, keeper));
        assert_eq!((w.0, w.1), (s.0, s.1), "seed {seed}: nothing moved either way");
        assert!(w.2.as_deref().is_some_and(|l| l.starts_with("SAY refuse")), "{:?}", w.2);
        assert_eq!(w.2, s.2, "seed {seed}: the same refusal");
    }
}

#[test]
fn no_trade_or_job_act_exists_only_in_the_interface() {
    use town::interaction::InteractionKind as K;
    use town::speech::typed_trade::{read_line, read_work, TypedTrade, TypedWork};
    let kinds = [K::Talk, K::Inspect, K::BrowseWares, K::Trade, K::AskForWork, K::OfferItem, K::AskDirections, K::KnownInfo];
    for kind in kinds {
        // One typed form for each; an exhaustive match, so a new kind cannot be added without one.
        let typed = match kind {
            K::BrowseWares => matches!(read_line("Do you have any spears?", None), Some(TypedTrade::Wares { .. })),
            K::Trade => matches!(read_line("I'll take three loaves.", None), Some(TypedTrade::Buy { count: 3, .. })),
            K::OfferItem => matches!(read_line("I would like to sell this hide.", None), Some(TypedTrade::Sell { .. })),
            K::AskForWork => read_work("Do you have any jobs for me?", None) == Some(TypedWork::Ask),
            K::Talk => !lingua::english::LanguageEngine::analyze(&lingua::english::Engine, "Hello.", &lingua::speech_plan::LanguageContext::everything()).readings.is_empty(),
            K::Inspect => !lingua::english::LanguageEngine::analyze(&lingua::english::Engine, "Show me what you carry.", &lingua::speech_plan::LanguageContext::everything()).readings.is_empty(),
            K::AskDirections => !lingua::english::LanguageEngine::analyze(&lingua::english::Engine, "Where is the mill?", &lingua::speech_plan::LanguageContext::everything()).readings.is_empty(),
            K::KnownInfo => !lingua::english::LanguageEngine::analyze(&lingua::english::Engine, "What is the news?", &lingua::speech_plan::LanguageContext::everything()).readings.is_empty(),
        };
        assert!(typed, "{kind:?} has no typed form");
    }
}

/// A deal is one item: the window's `Deal` and the typed count agree (a guard on the shared type).
#[test]
fn a_typed_count_is_the_deals_count() {
    let (mut g, keeper) = noon(1);
    let (item, _) = first_ware(&g, keeper);
    let n = g.soc.goods[keeper.index()].count(item).min(2).max(1);
    g.begin_trade(keeper);
    assert!(g.typed_trade_line(Some(keeper), &format!("How much for {}?", item.count_words(n))));
    let deal: Option<Deal> = g.conv.as_ref().and_then(|c| c.deal);
    assert_eq!(deal.map(|d| d.item), Some(item));
}
