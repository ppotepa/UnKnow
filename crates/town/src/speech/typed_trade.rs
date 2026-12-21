//! The trade acts of a typed line, read from what the reader made of it (packet L3, G06): the same acts the trade
//! window does with its buttons. Nothing here looks at words: it reads the act and the roles of the analysis
//! (who gives, who takes, what, how many, how much), so the meaning comes from the grammar. The game takes the act,
//! sets the same stage and the same count the menu would (`Stage::Wares`, `deal.count`), feeds a sum to the live
//! `overmind::trade::Haggle` and has the keeper's `Reply` worded by `keeper_line`. The engine decides; this only reads.

use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::say::Arg;
use lingua::speech_plan::{Content, LanguageContext};
use lingua::english::{Engine, LanguageEngine};
use overmind::Reply;
use crate::item_words::ItemWords;
use world::items::Item;

/// One thing a customer does in a trade, by typing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TypedTrade {
    /// Asks for the wares, or for one kind of them: "Do you have any spears?", "What do you sell?", "Can I see them?".
    /// The window's Buy row. `item` is `None` when the line names no kind (or one that is not an item).
    Wares { item: Option<Item> },
    /// Asks what a count would cost: "How much for the bread?", "What if I buy two?".
    Price { item: Option<Item>, count: u16 },
    /// Takes some of a kind: "I'll take three loaves." The window's count and Buy.
    Buy { item: Option<Item>, count: u16 },
    /// Puts a kind up for sale to the keeper: "I would like to sell this hide."
    Sell { item: Option<Item> },
    /// Names a sum: "I'll give you eighteen.", "Can you do fifteen?", "Make it fifteen." The window's haggle bid.
    Sum { coins: u32 },
    /// Agrees to the terms now on the table: "Deal.", "Fine." The window's confirm.
    Confirm,
    /// Finds the price too high: "Too dear." The window's haggle without a number.
    TooDear,
}

/// The kind of item a role names, when it names one the shops trade.
fn item_of(a: &Arg) -> Option<Item> {
    match a {
        Arg::Thing { concept, .. } => crate::concepts::item_of_mcl(concept.mcl()),
        _ => None,
    }
}

/// The count a line names; one when it names none.
fn count_of(c: &Content) -> u16 {
    c.qty.map_or(1, |n| n.clamp(1, u32::from(u16::MAX)) as u16)
}

/// The item among a clause's roles: the thing, else the patient (the reader puts "sell this hide" either way).
fn kind_in(c: &Content) -> Option<Item> {
    item_of(&c.thing).or_else(|| item_of(&c.patient))
}

/// The trade act of one reading, or none when the line is not a trade act. `act` and `content` are those of the
/// reading (`Utterance.act`, `Utterance.content`).
pub fn classify(act: Act, content: Option<&Content>) -> Option<TypedTrade> {
    let Some(c) = content else {
        // "Deal.", "Fine.": agreement with nothing said of what.
        return (act == Act::Accept).then_some(TypedTrade::Confirm);
    };
    if c.neg || c.link.is_some() {
        return None;
    }
    match (act, c.pred) {
        // "Do you have any spears?", "Do you sell spears?", "What do you sell?"
        (Act::AskIf | Act::AskWh(_), Concept::Have | Concept::Sell) if c.agent == Arg::Addressee => Some(TypedTrade::Wares { item: kind_in(c) }),
        // "Can I see them?"
        (Act::AskIf | Act::Request, Concept::See) if c.agent == Arg::Speaker => Some(TypedTrade::Wares { item: kind_in(c) }),
        // "How much for the bread?", "What if I buy two?"
        (Act::AskWh(w), Concept::Cost) if matches!(w, Wh::HowMuch | Wh::HowMany) => Some(TypedTrade::Price { item: kind_in(c), count: count_of(c) }),
        // "I'll take three loaves.": what the customer takes, said as a promise, an offer or a request.
        (Act::Promise | Act::Accept | Act::Request | Act::Offer, Concept::Take | Concept::Buy) if c.agent == Arg::Speaker && c.coins.is_none() => {
            Some(TypedTrade::Buy { item: kind_in(c), count: count_of(c) })
        }
        // "I would like to sell this hide."
        (Act::Assert | Act::Request | Act::Offer | Act::Promise, Concept::Sell) if c.agent == Arg::Speaker => Some(TypedTrade::Sell { item: kind_in(c) }),
        // "I would like to sell this hide.", "I want to sell this hide.": a wish of the speaker whose wished deed is selling
        // (the reader puts the deed in `thing` and the goods in `patient`) is the offer to sell.
        (Act::Assert | Act::Request, Concept::Want | Concept::Need)
            if c.agent == Arg::Speaker && c.inner_agent == Arg::None && matches!(&c.thing, Arg::Thing { concept: Concept::Sell, .. }) =>
        {
            Some(TypedTrade::Sell { item: item_of(&c.patient) })
        }
        // "I'll give you eighteen.", "Can you do fifteen?", "Make it fifteen.": a sum the speaker would pay.
        (Act::Promise | Act::Offer | Act::Propose, Concept::Give | Concept::Pay) if c.agent == Arg::Speaker => c.coins.map(|coins| TypedTrade::Sum { coins }),
        // "Too dear.": the price of a thing the speaker would buy is refused.
        (Act::Refuse, Concept::Buy) => Some(TypedTrade::TooDear),
        _ => None,
    }
}

/// What a typed line is as a trade act. `topic` is the kind just spoken of ("it", "them" and a bare sum refer to it).
/// The best reading is taken, as the chat takes it; a line that reads to no trade act gives none.
pub fn read_line(line: &str, topic: Option<Item>) -> Option<TypedTrade> {
    let mut cx = LanguageContext::everything();
    if let Some(item) = topic {
        let concept = lingua::concepts::from_mcl(crate::concepts::mcl_of_item(item))?;
        cx.referents.push(lingua::speech_plan::Referent { id: 7, concept, person: false, name: None });
    }
    let analysis = analysis_of(line, &cx);
    let reading = analysis.readings.first()?;
    classify(reading.utt.act, reading.utt.content.as_ref())
}

thread_local! {
    static THROUGH_PORT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Reads typed trade and work lines through the language port, as `route.rs` reads a line (`read_for_listener`, then
/// `compat::analysis_for`), instead of calling the English engine directly. Per thread, off by default; tests switch it on.
pub fn set_through_port(on: bool) {
    THROUGH_PORT.with(|s| s.set(on));
}

/// Whether typed lines are read through the language port.
pub fn through_port() -> bool {
    THROUGH_PORT.with(std::cell::Cell::get)
}

/// What the reader made of a typed line for this listener: through the port when switched on, else the engine itself.
fn analysis_of(line: &str, cx: &LanguageContext) -> lingua::speech_plan::Analysis {
    if !through_port() {
        return Engine.analyze(line, cx);
    }
    use lingua::plan::LanguagePort;
    let port = lingua::english::port::English::new(cx);
    let facts = lingua::english::listener_facts(cx);
    let read = port.read_for_listener(line, &lingua::mcl::Context::default(), &facts.view());
    lingua::english::compat::analysis_for(&read, line, cx)
}

/// One thing a player does about work, by typing (packet L3, G09): the same acts the menu's work rows do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TypedWork {
    /// Asks for work: "Do you have any jobs for me?", "Is anyone looking for help?", "What do you need?".
    Ask,
    /// Takes the work on: "I can do it.", "I will bring the flour before sunset.", or a bare "Deal." (the game decides
    /// by whether an offer was just told).
    Take,
}

/// True when the argument names work or a need of help.
fn is_work(a: &Arg) -> bool {
    matches!(a, Arg::Thing { concept: Concept::Job | Concept::Work | Concept::Help, .. })
}

/// The work act of one reading, or none.
pub fn classify_work(act: Act, content: Option<&Content>) -> Option<TypedWork> {
    let Some(c) = content else { return (act == Act::Accept).then_some(TypedWork::Take) };
    if c.neg || c.link.is_some() {
        return None;
    }
    match (act, c.pred) {
        (Act::AskIf | Act::AskWh(_), Concept::Have | Concept::Need | Concept::Look | Concept::Want | Concept::Find)
            if is_work(&c.thing) || is_work(&c.agent) || is_work(&c.patient) || (c.agent == Arg::Addressee && c.thing == Arg::Asked && c.pred == Concept::Need) =>
        {
            Some(TypedWork::Ask)
        }
        // The reader may put "any jobs for me?" as the existence of work: work is the one that is.
        (Act::AskIf, Concept::Be) if is_work(&c.agent) && c.thing == Arg::None => Some(TypedWork::Ask),
        // "Is anyone looking for help?" is read as the speaker's own need of work ("I need work.").
        (Act::Assert, Concept::Need) if c.agent == Arg::Speaker && (is_work(&c.thing) || is_work(&c.patient)) => Some(TypedWork::Ask),
        (Act::Offer | Act::Promise, Concept::Do | Concept::Bring) if c.agent == Arg::Speaker => Some(TypedWork::Take),
        _ => None,
    }
}

/// The work act of a typed line, read as the chat reads it. `topic` is the kind just spoken of.
pub fn read_work(line: &str, topic: Option<Item>) -> Option<TypedWork> {
    let mut cx = LanguageContext::everything();
    if let Some(concept) = topic.and_then(|i| lingua::concepts::from_mcl(crate::concepts::mcl_of_item(i))) {
        cx.referents.push(lingua::speech_plan::Referent { id: 7, concept, person: false, name: None });
    }
    let analysis = analysis_of(line, &cx);
    let reading = analysis.readings.first()?;
    classify_work(reading.utt.act, reading.utt.content.as_ref())
}

/// The keeper's words for the answer of the haggle (`overmind::trade::Haggle::respond`), as the window words it: an
/// acceptance at the sum, a counter in one line ("Twenty, and we have a deal."), or a refusal. The wording comes from
/// the phrase book by the seed, so the same haggle says the same thing every run.
pub fn keeper_line(reply: Reply, item: Item, count: u16, who: &phrase::Speaker, seed: u64) -> String {
    let thing = |price| phrase::Thing { name: item.name(), count, price };
    match reply {
        Reply::Accept(coins) => phrase::say_trade(talk::Act::Accept, talk::Tone::Plain, &thing(Some(coins)), who, seed),
        Reply::Counter(coins) => phrase::say_counter(coins, Some(&thing(None)), talk::Tone::Plain, who, seed),
        Reply::Refuse => phrase::say_trade(talk::Act::Refuse, talk::Tone::Firm, &thing(None), who, seed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Option<TypedTrade> {
        read_line(line, Some(Item::Spear))
    }

    #[test]
    fn a_question_about_wares_is_the_wares_act_with_or_without_a_kind() {
        assert_eq!(read("Hi, do you have any spears?"), Some(TypedTrade::Wares { item: Some(Item::Spear) }));
        assert_eq!(read("Do you have bread?"), Some(TypedTrade::Wares { item: Some(Item::Bread) }));
        assert!(matches!(read("What do you sell?"), Some(TypedTrade::Wares { .. })));
    }

    #[test]
    fn a_count_in_a_taking_line_is_the_count_of_the_deal() {
        assert_eq!(read("I'll take three loaves."), Some(TypedTrade::Buy { item: Some(Item::Bread), count: 3 }));
        assert_eq!(read("What if I buy two?"), Some(TypedTrade::Price { item: Some(Item::Spear), count: 2 }));
    }

    #[test]
    fn a_sum_said_by_the_customer_is_a_sum_whatever_the_wording() {
        assert_eq!(read("I'll give you eighteen."), Some(TypedTrade::Sum { coins: 18 }));
        assert_eq!(read("Can you do fifteen?"), Some(TypedTrade::Sum { coins: 15 }));
        assert_eq!(read("Make it fifteen."), Some(TypedTrade::Sum { coins: 15 }));
    }

    #[test]
    fn agreement_and_complaint_have_no_numbers() {
        assert_eq!(read("Deal."), Some(TypedTrade::Confirm));
        assert_eq!(read("Fine."), Some(TypedTrade::Confirm));
        assert_eq!(read("Too dear."), Some(TypedTrade::TooDear));
    }

    #[test]
    fn work_questions_and_offers_are_work_acts() {
        assert_eq!(read_work("Do you have any jobs for me?", None), Some(TypedWork::Ask));
        assert_eq!(read_work("What do you need?", None), Some(TypedWork::Ask));
        assert_eq!(read_work("I can do it.", Some(Item::Bread)), Some(TypedWork::Take));
        assert_eq!(read_work("Where can I find him?", None), None);
    }

    #[test]
    fn a_wrong_item_is_asked_again_not_guessed() {
        // "the zorbleberries" is no kind of item: the act is read, the kind is none, and the game asks which.
        assert!(matches!(read_line("I'll take the zorbleberries.", None), Some(TypedTrade::Buy { item: None, .. }) | None));
    }

    #[test]
    fn a_wish_to_sell_is_the_offer_to_sell() {
        let hide = Some(TypedTrade::Sell { item: Some(Item::Hide) });
        assert_eq!(read("I would like to sell this hide."), hide);
        assert_eq!(read("I want to sell this hide."), hide);
        assert_eq!(read("I will sell this hide."), hide);
        // a wish to buy, or another's wish to sell, is no offer to sell
        assert_ne!(read("I want to buy this hide."), hide);
        assert_eq!(read("I don't want to sell this hide."), None);
    }

    #[test]
    fn a_line_that_is_no_trade_act_is_none() {
        assert_eq!(read("Where can I find him?"), None);
        assert_eq!(read("Hello."), None);
    }

    #[test]
    fn the_keepers_words_follow_the_reply_and_repeat_for_a_seed() {
        let who = phrase::Speaker { id: kernel::PersonId(3), wits: 60, warmth: 50, tension: world::Tension::default() };
        let said = |r| keeper_line(r, Item::Spear, 1, &who, 9);
        assert_eq!(said(Reply::Counter(20)), said(Reply::Counter(20)));
        assert!(said(Reply::Counter(20)).contains("20"), "{}", said(Reply::Counter(20)));
        assert_ne!(said(Reply::Refuse), said(Reply::Accept(20)));
    }

    #[test]
    fn typed_lines_read_through_the_language_port_give_the_same_acts_as_the_engine() {
        let lines = ["Hi, do you have any spears?", "How much for the spear?", "I'll take two.", "I'll give you eighteen.", "Deal."];
        let direct: Vec<_> = lines.iter().map(|l| (read(l), read_work(l, None))).collect();
        set_through_port(true);
        let ported: Vec<_> = lines.iter().map(|l| (read(l), read_work(l, None))).collect();
        set_through_port(false);
        assert_eq!(direct, ported, "the port route reads what the engine route reads");
        assert!(!through_port());
    }

    #[test]
    fn the_port_route_is_the_one_a_replacement_adapter_would_change() {
        // The switch is per thread and off by default: only a caller that turns it on reads through `read_for_listener`.
        assert!(!through_port());
        set_through_port(true);
        assert!(through_port());
        set_through_port(false);
    }
}
