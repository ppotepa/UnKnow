//! The calls of answers, reply and motive (lane T3 of B16-B18), each the neutral form of one `english` function.

use crate::mcl::Concept;
use crate::response::Recall;
use crate::stock::Stock;
use crate::speech_plan::{Analysis, LanguageContext, Realization, SpeechPlan};
use crate::voice::Variation;

pub trait Answering {
    /// The line that asks what the addressee did within the named day (`english::moves::day_account`).
    fn day_account(&self, yesterday: bool) -> Analysis;
    /// One phrasing of a plan, chosen by `phrase` (`english::realize_phrased`).
    fn realize_phrased(&self, p: &SpeechPlan, cx: &LanguageContext, v: Variation, phrase: u32) -> Realization;
    /// When something happened, as a memory says it (`english::lead::when_said`).
    fn when_said(&self, now_day: u32, now_minute: u16, day: u32, minute: u16, clarity: u8) -> &'static str;
    /// The answer to whether something happened (`english::lead::recalled`).
    fn recalled(&self, how: Recall, when: &str, detail: Option<&str>) -> String;
    /// `english::lead::recalled_when`.
    fn recalled_when(&self, how: Recall, when: &str) -> String;
    /// `english::lead::recalled_where`.
    fn recalled_where(&self, how: Recall, place: &str, when: &str) -> String;
    /// `english::lead::recalled_who`.
    fn recalled_who(&self, how: Recall, names: &[String], when: &str) -> String;
    /// `english::lead::confirmed`.
    fn confirmed(&self, how: Recall) -> &'static str;
    /// `english::lead::often_said`.
    fn often_said(&self, yes_no: bool, days_seen: u32, days_span: u32) -> String;
    /// `english::lead::no_event`.
    fn no_event(&self, event: &str, by_me: bool, indefinite: bool) -> String;
    /// A line the game writes itself, in the words of the language (`languages/<code>/formulas/ui.ron`).
    fn line(&self, s: &Stock) -> String;
    /// The same for a variant without slots, as the text the language holds; a variant with slots gives its template.
    fn fixed(&self, s: &Stock) -> &'static str;
    /// The phrase the game says for an item of that concept ("leather jerkin"); none when the table has no such item.
    fn item_name(&self, c: Concept) -> Option<&'static str>;
}
