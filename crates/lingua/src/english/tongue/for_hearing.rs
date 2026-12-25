//! `English` as `Hearing`: each method delegates to the function its doc names.

use crate::english::{composition, dialogue, formula, lead, learn, moves, quantity, read, speech};
use crate::english::port::English;
use crate::acts::Act;
use crate::asked::{Alias, Condition, Detail, Goods, Held, Kin, Notice, Payment, Personal, Route, Story, Work};
use crate::concepts::Concept;
use crate::marks::Time;
use crate::mcl::{Aspect, Context, Message};
use crate::response::Asked;
use crate::speech_plan::{Analysis, LanguageContext};
use crate::turn_parts::{BareQuantity, Candidate, DirectQuestion, Formula, LocalName, Turn};

impl crate::bridge::Hearing for English<'_> {
    fn move_detail(&self, detail: Detail) -> Analysis {
        moves::detail(detail)
    }
    fn move_knowledge(&self, item: Concept) -> Analysis {
        moves::knowledge(item)
    }
    fn move_daypart(&self, part: Concept) -> Analysis {
        moves::daypart(part)
    }
    fn move_origin(&self) -> Analysis {
        moves::origin()
    }
    fn move_residence(&self, place: Option<u32>) -> Analysis {
        moves::residence(place)
    }
    fn move_who_has_trade(&self, trade: Concept) -> Analysis {
        moves::who_has_trade(trade)
    }
    fn move_acquaintance(&self, name: String, when: Time) -> Analysis {
        moves::acquaintance(name, when)
    }
    fn move_closeness(&self, name: String) -> Analysis {
        moves::closeness(name)
    }
    fn move_waiting(&self, name: Option<String>) -> Analysis {
        moves::waiting(name)
    }
    fn move_held(&self, question: &Held) -> Analysis {
        moves::held(question)
    }
    fn move_dispute(&self, event: Concept, listener: bool, name: Option<String>) -> Analysis {
        moves::dispute(event, listener, name)
    }
    fn move_withdrawal(&self) -> Analysis {
        moves::withdrawal()
    }
    fn move_why_left(&self) -> Analysis {
        moves::why_left()
    }
    fn move_way(&self, mine: bool, goods: Concept) -> Analysis {
        moves::way(mine, goods)
    }
    fn move_work(&self, query: Work) -> Analysis {
        moves::work(query)
    }
    fn move_why_loan(&self, item: Concept) -> Analysis {
        moves::why_loan(item)
    }
    fn move_why_stock(&self, item: Option<Concept>) -> Analysis {
        moves::why_stock(item)
    }
    fn move_roles_repaired(&self, question: &Message, agent_is_listener: bool) -> Option<Analysis> {
        moves::roles_repaired(question, agent_is_listener)
    }
    fn move_work_location(&self) -> Analysis {
        moves::work_location()
    }
    fn move_follow_question(&self, m: Message, expected: Concept, item: Concept) -> Option<Analysis> {
        moves::follow_question(m, expected, item)
    }
    fn move_work_about(&self, query: Work, label: Option<String>) -> Analysis {
        moves::work_about(query, label)
    }
    fn move_notice(&self, topic: Notice) -> Analysis {
        moves::notice(topic)
    }
    fn move_personal(&self, topic: Personal) -> Analysis {
        moves::personal(topic)
    }
    fn move_goods(&self, action: Goods, item: Concept, count: Option<u32>, stack: Option<u32>) -> Analysis {
        moves::goods(action, item, count, stack)
    }
    fn move_check_lot(&self, item: Concept, qty: u32, coins: u32) -> Analysis {
        moves::check_lot(item, qty, coins)
    }
    fn move_lot_bid(&self, item: Concept, qty: u32, coins: u32) -> Analysis {
        moves::lot_bid(item, qty, coins)
    }
    fn move_can_deliver(&self, what: Option<(Concept, u32)>, coins: Option<u32>) -> Analysis {
        moves::can_deliver(what, coins)
    }
    fn move_decline(&self, item: Concept, today: bool) -> Analysis {
        moves::decline(item, today)
    }
    fn move_payment(&self, action: Payment) -> Analysis {
        moves::payment(action)
    }
    fn move_challenge(&self, why: bool, past: bool, aspect: Option<Aspect>) -> Analysis {
        moves::challenge(why, past, aspect)
    }
    fn move_challenge_about(&self, why: bool, past: bool, aspect: Option<Aspect>, claim: Option<&Message>) -> Analysis {
        moves::challenge_about(why, past, aspect, claim)
    }
    fn move_invitation(&self) -> Analysis {
        moves::invitation()
    }
    fn move_referral(&self, trade: Concept) -> Analysis {
        moves::referral(trade)
    }
    fn move_alias(&self, alias: Alias) -> Analysis {
        moves::alias(alias)
    }
    fn move_local_seller(&self, ware: &[String], completion: &str, cx: &LanguageContext) -> Analysis {
        moves::local_seller(ware, completion, cx)
    }
    fn move_courtesy(&self, act: Act) -> Analysis {
        moves::courtesy(act)
    }
    fn move_matches_past(&self, message: &Message, event: Concept, item: Option<Concept>) -> bool {
        moves::matches_past(message, event, item)
    }
    fn move_repeat(&self) -> Analysis {
        moves::repeat()
    }
    fn move_previous_words(&self) -> Analysis {
        moves::previous_words()
    }
    fn move_story(&self, question: Story) -> Analysis {
        moves::story(question)
    }
    fn move_day_account(&self, yesterday: bool) -> Analysis {
        moves::day_account(yesterday)
    }
    fn move_meal(&self, place: Option<Concept>) -> Analysis {
        moves::meal(place)
    }
    fn move_sleep_tonight(&self) -> Analysis {
        moves::sleep_tonight()
    }
    fn move_wares(&self) -> Analysis {
        moves::wares()
    }
    fn move_counter(&self, coins: u32) -> Analysis {
        moves::counter(coins)
    }
    fn move_high_price(&self, item: Concept) -> Analysis {
        moves::high_price(item)
    }
    fn move_route(&self, query: Route, destination: Concept) -> Analysis {
        moves::route(query, destination)
    }
    fn move_kin(&self, query: Kin, subject: Concept) -> Analysis {
        moves::kin(query, subject)
    }
    fn move_condition(&self, query: Condition, today: bool) -> Analysis {
        moves::condition(query, today)
    }
    fn implicit_recall(&self, text: &str, cx: &LanguageContext) -> Option<Analysis> {
        read::implicit_recall(text, cx)
    }
    fn dialogue_suggest(&self, text: &str, span: (usize, usize)) -> Option<Detail> {
        dialogue::suggest(text, span)
    }
    fn personal_ask(&self, text: &str) -> bool {
        dialogue::personal_ask(text)
    }
    fn dialogue_candidates(&self, text: &str) -> Vec<Candidate> {
        dialogue::candidates(text)
    }
    fn dialogue_choose(&self, candidates: Vec<Candidate>) -> Option<Candidate> {
        dialogue::choose(candidates)
    }
    fn direct_question(&self, text: &str, context: &Context) -> Option<DirectQuestion> {
        speech::direct_question(self, text, context)
    }
    fn turns(&self, text: &str) -> Vec<Turn> {
        composition::parses(text)
    }
    fn formula(&self, text: &str) -> Option<&'static Formula> {
        formula::formula(text)
    }
    fn bare_quantity(&self, line: &str) -> Option<BareQuantity> {
        quantity::bare_quantity(line)
    }
    fn names_coins(&self, line: &str) -> bool {
        quantity::names_coins(line)
    }
    fn describe(&self, subject: &crate::learn_kinds::Known, nearby: &[crate::learn_kinds::Known], cx: &LanguageContext, taken: &[&str]) -> Result<LocalName, crate::learn_kinds::Refusal> {
        learn::describe(subject, nearby, cx, taken)
    }
    fn definition(&self, text: &str, cx: &LanguageContext) -> Option<(String, Concept)> {
        learn::definition(text, cx).map(|d| (d.word, d.parent))
    }
    fn parent_fragment(&self, text: &str, cx: &LanguageContext) -> Option<Concept> {
        learn::parent_fragment(text, cx)
    }
    fn hypotheses(&self, text: &str, cx: &LanguageContext) -> Vec<crate::learn_kinds::Hypothesis> {
        learn::hypotheses(text, cx)
    }
    fn greeting_known(&self, how: crate::response::Known, name: Option<&str>, v: u8) -> String {
        lead::greeting_known(how, name, v)
    }
    fn asked_before(&self, how: Asked, text: &str, v: u8) -> String {
        lead::asked_before(how, text, v)
    }
    fn promise_recalled(&self, by_other: bool, promise: &str) -> Option<String> {
        lead::promise_recalled(by_other, promise)
    }
    fn afterthought(&self, rest: &str) -> String {
        lead::afterthought(rest)
    }
    fn guessed_age(&self, line: &str) -> Option<u32> {
        crate::english::read::guessed_age(line)
    }
}
