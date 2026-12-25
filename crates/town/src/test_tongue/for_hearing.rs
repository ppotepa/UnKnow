//! `Over` as `Hearing`: English for every call, but a direct question reads through the test port.

use super::Over;
use lingua::acts::Act;
use lingua::asked::{Alias, Condition, Detail, Goods, Held, Kin, Notice, Payment, Personal, Route, Story, Work};
use lingua::concepts::Concept;
use lingua::marks::Time;
use lingua::mcl::{Aspect, Context, Message};
use lingua::response::Asked;
use lingua::speech_plan::{Analysis, LanguageContext};
use lingua::turn_parts::{BareQuantity, Candidate, DirectQuestion, Formula, LocalName, Turn};

impl<P: lingua::plan::LanguagePort> lingua::bridge::Hearing for Over<P> {
    fn move_detail(&self, detail: Detail) -> Analysis { self.english.move_detail(detail) }
    fn move_knowledge(&self, item: Concept) -> Analysis { self.english.move_knowledge(item) }
    fn move_daypart(&self, part: Concept) -> Analysis { self.english.move_daypart(part) }
    fn move_origin(&self) -> Analysis { self.english.move_origin() }
    fn move_residence(&self, place: Option<u32>) -> Analysis { self.english.move_residence(place) }
    fn move_who_has_trade(&self, trade: Concept) -> Analysis { self.english.move_who_has_trade(trade) }
    fn move_acquaintance(&self, name: String, when: Time) -> Analysis { self.english.move_acquaintance(name, when) }
    fn move_closeness(&self, name: String) -> Analysis { self.english.move_closeness(name) }
    fn move_waiting(&self, name: Option<String>) -> Analysis { self.english.move_waiting(name) }
    fn move_held(&self, question: &Held) -> Analysis { self.english.move_held(question) }
    fn move_dispute(&self, event: Concept, listener: bool, name: Option<String>) -> Analysis { self.english.move_dispute(event, listener, name) }
    fn move_withdrawal(&self) -> Analysis { self.english.move_withdrawal() }
    fn move_why_left(&self) -> Analysis { self.english.move_why_left() }
    fn move_way(&self, mine: bool, goods: Concept) -> Analysis { self.english.move_way(mine, goods) }
    fn move_work(&self, query: Work) -> Analysis { self.english.move_work(query) }
    fn move_why_loan(&self, item: Concept) -> Analysis { self.english.move_why_loan(item) }
    fn move_why_stock(&self, item: Option<Concept>) -> Analysis { self.english.move_why_stock(item) }
    fn move_roles_repaired(&self, question: &Message, agent_is_listener: bool) -> Option<Analysis> { self.english.move_roles_repaired(question, agent_is_listener) }
    fn move_work_location(&self) -> Analysis { self.english.move_work_location() }
    fn move_follow_question(&self, m: Message, expected: Concept, item: Concept) -> Option<Analysis> { self.english.move_follow_question(m, expected, item) }
    fn move_work_about(&self, query: Work, label: Option<String>) -> Analysis { self.english.move_work_about(query, label) }
    fn move_notice(&self, topic: Notice) -> Analysis { self.english.move_notice(topic) }
    fn move_personal(&self, topic: Personal) -> Analysis { self.english.move_personal(topic) }
    fn move_goods(&self, action: Goods, item: Concept, count: Option<u32>, stack: Option<u32>) -> Analysis { self.english.move_goods(action, item, count, stack) }
    fn move_check_lot(&self, item: Concept, qty: u32, coins: u32) -> Analysis { self.english.move_check_lot(item, qty, coins) }
    fn move_lot_bid(&self, item: Concept, qty: u32, coins: u32) -> Analysis { self.english.move_lot_bid(item, qty, coins) }
    fn move_can_deliver(&self, what: Option<(Concept, u32)>, coins: Option<u32>) -> Analysis { self.english.move_can_deliver(what, coins) }
    fn move_decline(&self, item: Concept, today: bool) -> Analysis { self.english.move_decline(item, today) }
    fn move_payment(&self, action: Payment) -> Analysis { self.english.move_payment(action) }
    fn move_challenge(&self, why: bool, past: bool, aspect: Option<Aspect>) -> Analysis { self.english.move_challenge(why, past, aspect) }
    fn move_challenge_about(&self, why: bool, past: bool, aspect: Option<Aspect>, claim: Option<&Message>) -> Analysis { self.english.move_challenge_about(why, past, aspect, claim) }
    fn move_invitation(&self) -> Analysis { self.english.move_invitation() }
    fn move_referral(&self, trade: Concept) -> Analysis { self.english.move_referral(trade) }
    fn move_alias(&self, alias: Alias) -> Analysis { self.english.move_alias(alias) }
    fn move_local_seller(&self, ware: &[String], completion: &str, cx: &LanguageContext) -> Analysis { self.english.move_local_seller(ware, completion, cx) }
    fn move_courtesy(&self, act: Act) -> Analysis { self.english.move_courtesy(act) }
    fn move_matches_past(&self, message: &Message, event: Concept, item: Option<Concept>) -> bool { self.english.move_matches_past(message, event, item) }
    fn move_repeat(&self) -> Analysis { self.english.move_repeat() }
    fn move_previous_words(&self) -> Analysis { self.english.move_previous_words() }
    fn move_story(&self, question: Story) -> Analysis { self.english.move_story(question) }
    fn move_day_account(&self, yesterday: bool) -> Analysis { self.english.move_day_account(yesterday) }
    fn move_meal(&self, place: Option<Concept>) -> Analysis { self.english.move_meal(place) }
    fn move_sleep_tonight(&self) -> Analysis { self.english.move_sleep_tonight() }
    fn move_wares(&self) -> Analysis { self.english.move_wares() }
    fn move_counter(&self, coins: u32) -> Analysis { self.english.move_counter(coins) }
    fn move_high_price(&self, item: Concept) -> Analysis { self.english.move_high_price(item) }
    fn move_route(&self, query: Route, destination: Concept) -> Analysis { self.english.move_route(query, destination) }
    fn move_kin(&self, query: Kin, subject: Concept) -> Analysis { self.english.move_kin(query, subject) }
    fn move_condition(&self, query: Condition, today: bool) -> Analysis { self.english.move_condition(query, today) }
    fn implicit_recall(&self, text: &str, cx: &LanguageContext) -> Option<Analysis> { self.english.implicit_recall(text, cx) }
    fn dialogue_suggest(&self, text: &str, span: (usize, usize)) -> Option<Detail> { self.english.dialogue_suggest(text, span) }
    fn personal_ask(&self, text: &str) -> bool { self.english.personal_ask(text) }
    fn dialogue_candidates(&self, text: &str) -> Vec<Candidate> { self.english.dialogue_candidates(text) }
    fn dialogue_choose(&self, candidates: Vec<Candidate>) -> Option<Candidate> { self.english.dialogue_choose(candidates) }
    fn direct_question(&self, text: &str, context: &Context) -> Option<DirectQuestion> { lingua::tongues::direct_question(self, text, context) }
    fn turns(&self, text: &str) -> Vec<Turn> { self.english.turns(text) }
    fn formula(&self, text: &str) -> Option<&'static Formula> { self.english.formula(text) }
    fn bare_quantity(&self, line: &str) -> Option<BareQuantity> { self.english.bare_quantity(line) }
    fn names_coins(&self, line: &str) -> bool { self.english.names_coins(line) }
    fn describe(&self, subject: &lingua::learn_kinds::Known, nearby: &[lingua::learn_kinds::Known], cx: &LanguageContext, taken: &[&str]) -> Result<LocalName, lingua::learn_kinds::Refusal> { self.english.describe(subject, nearby, cx, taken) }
    fn definition(&self, text: &str, cx: &LanguageContext) -> Option<(String, Concept)> { self.english.definition(text, cx) }
    fn parent_fragment(&self, text: &str, cx: &LanguageContext) -> Option<Concept> { self.english.parent_fragment(text, cx) }
    fn hypotheses(&self, text: &str, cx: &LanguageContext) -> Vec<lingua::learn_kinds::Hypothesis> { self.english.hypotheses(text, cx) }
    fn greeting_known(&self, how: lingua::response::Known, name: Option<&str>, v: u8) -> String { self.english.greeting_known(how, name, v) }
    fn asked_before(&self, how: Asked, text: &str, v: u8) -> String { self.english.asked_before(how, text, v) }
    fn promise_recalled(&self, by_other: bool, promise: &str) -> Option<String> { self.english.promise_recalled(by_other, promise) }
    fn afterthought(&self, rest: &str) -> String { self.english.afterthought(rest) }
    fn guessed_age(&self, line: &str) -> Option<u32> { self.english.guessed_age(line) }
}
