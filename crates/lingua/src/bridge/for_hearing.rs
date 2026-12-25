//! The calls of the reader side: turns, interpretation, listening (lane T2 of B16-B18), each the neutral form of one `english` function.
//! The `move_*` methods build the candidate meaning of a typed form (`english::moves`); nothing here reads a word.

use crate::acts::Act;
use crate::asked::{Alias, Condition, Detail, Goods, Held, Kin, Notice, Payment, Personal, Route, Story, Work};
use crate::concepts::Concept;
use crate::marks::Time;
use crate::mcl::{Aspect, Context, Message};
use crate::response::Asked;
use crate::speech_plan::{Analysis, LanguageContext};
use crate::turn_parts::{BareQuantity, Candidate, DirectQuestion, Formula, LocalName, Turn};

pub trait Hearing {
    /// `english::moves::detail`.
    fn move_detail(&self, detail: Detail) -> Analysis;
    /// `english::moves::knowledge`.
    fn move_knowledge(&self, item: Concept) -> Analysis;
    /// `english::moves::daypart`.
    fn move_daypart(&self, part: Concept) -> Analysis;
    /// `english::moves::origin`.
    fn move_origin(&self) -> Analysis;
    /// `english::moves::residence`.
    fn move_residence(&self, place: Option<u32>) -> Analysis;
    /// `english::moves::who_has_trade`.
    fn move_who_has_trade(&self, trade: Concept) -> Analysis;
    /// `english::moves::acquaintance`.
    fn move_acquaintance(&self, name: String, when: Time) -> Analysis;
    /// `english::moves::closeness`.
    fn move_closeness(&self, name: String) -> Analysis;
    /// `english::moves::waiting`.
    fn move_waiting(&self, name: Option<String>) -> Analysis;
    /// `english::moves::held`.
    fn move_held(&self, question: &Held) -> Analysis;
    /// `english::moves::dispute`.
    fn move_dispute(&self, event: Concept, listener: bool, name: Option<String>) -> Analysis;
    /// `english::moves::withdrawal`.
    fn move_withdrawal(&self) -> Analysis;
    /// `english::moves::why_left`.
    fn move_why_left(&self) -> Analysis;
    /// `english::moves::way`.
    fn move_way(&self, mine: bool, goods: Concept) -> Analysis;
    /// `english::moves::work`.
    fn move_work(&self, query: Work) -> Analysis;
    /// `english::moves::why_loan`.
    fn move_why_loan(&self, item: Concept) -> Analysis;
    /// `english::moves::why_stock`.
    fn move_why_stock(&self, item: Option<Concept>) -> Analysis;
    /// `english::moves::roles_repaired`.
    fn move_roles_repaired(&self, question: &Message, agent_is_listener: bool) -> Option<Analysis>;
    /// `english::moves::work_location`.
    fn move_work_location(&self) -> Analysis;
    /// `english::moves::follow_question`.
    fn move_follow_question(&self, m: Message, expected: Concept, item: Concept) -> Option<Analysis>;
    /// `english::moves::work_about`.
    fn move_work_about(&self, query: Work, label: Option<String>) -> Analysis;
    /// `english::moves::notice`.
    fn move_notice(&self, topic: Notice) -> Analysis;
    /// `english::moves::personal`.
    fn move_personal(&self, topic: Personal) -> Analysis;
    /// `english::moves::goods`.
    fn move_goods(&self, action: Goods, item: Concept, count: Option<u32>, stack: Option<u32>) -> Analysis;
    /// `english::moves::check_lot`.
    fn move_check_lot(&self, item: Concept, qty: u32, coins: u32) -> Analysis;
    /// `english::moves::lot_bid`.
    fn move_lot_bid(&self, item: Concept, qty: u32, coins: u32) -> Analysis;
    /// `english::moves::can_deliver`.
    fn move_can_deliver(&self, what: Option<(Concept, u32)>, coins: Option<u32>) -> Analysis;
    /// `english::moves::decline`.
    fn move_decline(&self, item: Concept, today: bool) -> Analysis;
    /// `english::moves::payment`.
    fn move_payment(&self, action: Payment) -> Analysis;
    /// `english::moves::challenge`.
    fn move_challenge(&self, why: bool, past: bool, aspect: Option<Aspect>) -> Analysis;
    /// `english::moves::challenge_about`.
    fn move_challenge_about(&self, why: bool, past: bool, aspect: Option<Aspect>, claim: Option<&Message>) -> Analysis;
    /// `english::moves::invitation`.
    fn move_invitation(&self) -> Analysis;
    /// `english::moves::referral`.
    fn move_referral(&self, trade: Concept) -> Analysis;
    /// `english::moves::alias`.
    fn move_alias(&self, alias: Alias) -> Analysis;
    /// `english::moves::local_seller`.
    fn move_local_seller(&self, ware: &[String], completion: &str, cx: &LanguageContext) -> Analysis;
    /// `english::moves::courtesy`.
    fn move_courtesy(&self, act: Act) -> Analysis;
    /// `english::moves::matches_past`.
    fn move_matches_past(&self, message: &Message, event: Concept, item: Option<Concept>) -> bool;
    /// `english::moves::repeat`.
    fn move_repeat(&self) -> Analysis;
    /// `english::moves::previous_words`.
    fn move_previous_words(&self) -> Analysis;
    /// `english::moves::story`.
    fn move_story(&self, question: Story) -> Analysis;
    /// `english::moves::day_account`.
    fn move_day_account(&self, yesterday: bool) -> Analysis;
    /// `english::moves::meal`.
    fn move_meal(&self, place: Option<Concept>) -> Analysis;
    /// `english::moves::sleep_tonight`.
    fn move_sleep_tonight(&self) -> Analysis;
    /// `english::moves::wares`.
    fn move_wares(&self) -> Analysis;
    /// `english::moves::counter`.
    fn move_counter(&self, coins: u32) -> Analysis;
    /// `english::moves::high_price`.
    fn move_high_price(&self, item: Concept) -> Analysis;
    /// `english::moves::route`.
    fn move_route(&self, query: Route, destination: Concept) -> Analysis;
    /// `english::moves::kin`.
    fn move_kin(&self, query: Kin, subject: Concept) -> Analysis;
    /// `english::moves::condition`.
    fn move_condition(&self, query: Condition, today: bool) -> Analysis;
    /// `english::read::implicit_recall`.
    fn implicit_recall(&self, text: &str, cx: &LanguageContext) -> Option<Analysis>;
    /// `english::dialogue::suggest`.
    fn dialogue_suggest(&self, text: &str, span: (usize, usize)) -> Option<Detail>;
    /// `english::dialogue::personal_ask`.
    fn personal_ask(&self, text: &str) -> bool;
    /// `english::dialogue::candidates`.
    fn dialogue_candidates(&self, text: &str) -> Vec<Candidate>;
    /// `english::dialogue::choose`.
    fn dialogue_choose(&self, candidates: Vec<Candidate>) -> Option<Candidate>;
    /// `english::speech::direct_question` over this tongue's own port.
    fn direct_question(&self, text: &str, context: &Context) -> Option<DirectQuestion>;
    /// `english::composition::parses`.
    fn turns(&self, text: &str) -> Vec<Turn>;
    /// `english::formula::formula`.
    fn formula(&self, text: &str) -> Option<&'static Formula>;
    /// `english::quantity::bare_quantity`.
    fn bare_quantity(&self, line: &str) -> Option<BareQuantity>;
    /// `english::quantity::names_coins`.
    fn names_coins(&self, line: &str) -> bool;
    /// `english::learn::describe::describe`.
    fn describe(&self, subject: &crate::learn_kinds::Known, nearby: &[crate::learn_kinds::Known], cx: &LanguageContext, taken: &[&str]) -> Result<LocalName, crate::learn_kinds::Refusal>;
    /// The word a line teaches and the kind it says the word is (`english::learn::definition`): lower case word, parent.
    fn definition(&self, text: &str, cx: &LanguageContext) -> Option<(String, Concept)>;
    /// The kind a bare fragment names, as the answer to a question about a word (`english::learn::parent_fragment`).
    fn parent_fragment(&self, text: &str, cx: &LanguageContext) -> Option<Concept>;
    /// The guesses at what a new form of question means (`english::learn::hypotheses`).
    fn hypotheses(&self, text: &str, cx: &LanguageContext) -> Vec<crate::learn_kinds::Hypothesis>;
    /// `english::lead::greeting_known`.
    fn greeting_known(&self, how: crate::response::Known, name: Option<&str>, v: u8) -> String;
    /// `english::lead::asked_before`.
    fn asked_before(&self, how: Asked, text: &str, v: u8) -> String;
    /// `english::lead::promise_recalled`.
    fn promise_recalled(&self, by_other: bool, promise: &str) -> Option<String>;
    /// `english::lead::afterthought`.
    fn afterthought(&self, rest: &str) -> String;
    /// The years a garbled line about an age seems to give ("How old I am 42 years old"), when it gives one
    /// (`english::read::guessed_age`).
    fn guessed_age(&self, line: &str) -> Option<u32>;
}
