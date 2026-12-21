//! `English` as `Answering`: each method delegates to the function its doc names.

use crate::english::lead;
use crate::response::Recall;
use crate::speech_plan::{Analysis, LanguageContext, Realization, SpeechPlan};
use crate::voice::Variation;

impl crate::bridge::Answering for crate::english::port::English<'_> {
    fn day_account(&self, yesterday: bool) -> Analysis {
        crate::english::moves::day_account(yesterday)
    }
    fn realize_phrased(&self, p: &SpeechPlan, cx: &LanguageContext, v: Variation, phrase: u32) -> Realization {
        crate::english::Engine.realize_phrased(p, cx, v, phrase)
    }
    fn when_said(&self, now_day: u32, now_minute: u16, day: u32, minute: u16, clarity: u8) -> &'static str {
        lead::when_said(now_day, now_minute, day, minute, clarity)
    }
    fn recalled(&self, how: Recall, when: &str, detail: Option<&str>) -> String { lead::recalled(how, when, detail) }
    fn recalled_when(&self, how: Recall, when: &str) -> String { lead::recalled_when(how, when) }
    fn recalled_where(&self, how: Recall, place: &str, when: &str) -> String { lead::recalled_where(how, place, when) }
    fn recalled_who(&self, how: Recall, names: &[String], when: &str) -> String { lead::recalled_who(how, names, when) }
    fn confirmed(&self, how: Recall) -> &'static str { lead::confirmed(how) }
    fn often_said(&self, yes_no: bool, days_seen: u32, days_span: u32) -> String { lead::often_said(yes_no, days_seen, days_span) }
    fn no_event(&self, event: &str, by_me: bool, indefinite: bool) -> String { lead::no_event(event, by_me, indefinite) }
}
