//! `Over` as `Answering`: English for every call.

use lingua::mcl::Concept;
use lingua::response::Recall;
use lingua::stock::Stock;
use lingua::speech_plan::{Analysis, LanguageContext, Realization, SpeechPlan};
use lingua::voice::Variation;

use super::Over;

impl<P> lingua::bridge::Answering for Over<P> {
    fn day_account(&self, yesterday: bool) -> Analysis { self.english.day_account(yesterday) }
    fn realize_phrased(&self, p: &SpeechPlan, cx: &LanguageContext, v: Variation, phrase: u32) -> Realization { self.english.realize_phrased(p, cx, v, phrase) }
    fn when_said(&self, now_day: u32, now_minute: u16, day: u32, minute: u16, clarity: u8) -> &'static str { self.english.when_said(now_day, now_minute, day, minute, clarity) }
    fn recalled(&self, how: Recall, when: &str, detail: Option<&str>) -> String { self.english.recalled(how, when, detail) }
    fn recalled_when(&self, how: Recall, when: &str) -> String { self.english.recalled_when(how, when) }
    fn recalled_where(&self, how: Recall, place: &str, when: &str) -> String { self.english.recalled_where(how, place, when) }
    fn recalled_who(&self, how: Recall, names: &[String], when: &str) -> String { self.english.recalled_who(how, names, when) }
    fn confirmed(&self, how: Recall) -> &'static str { self.english.confirmed(how) }
    fn often_said(&self, yes_no: bool, days_seen: u32, days_span: u32) -> String { self.english.often_said(yes_no, days_seen, days_span) }
    fn no_event(&self, event: &str, by_me: bool, indefinite: bool) -> String { self.english.no_event(event, by_me, indefinite) }
    fn line(&self, s: &Stock) -> String { self.english.line(s) }
    fn fixed(&self, s: &Stock) -> &'static str { self.english.fixed(s) }
    fn item_name(&self, c: Concept) -> Option<&'static str> { self.english.item_name(c) }
}
