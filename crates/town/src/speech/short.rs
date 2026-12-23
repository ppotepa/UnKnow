//! The short answer of one who says little: the town says when, the language finds the words.

use super::*;

impl Chat {
    pub(super) fn short_answer(&self, p: &Pending, part: &reply::ReplyPart, cx: &LanguageContext, var: lingua::voice::Variation) -> Option<String> {
        let plan = &part.said.plan;
        if plan.utt.act != Act::Assert || plan.certainty != lingua::marks::Certainty::Sure || !part.said.lost.is_empty()
            || part.response.is_some() || !part.basis.grounds_a_statement() || quote_of(plan, p.me, p.speaker).is_some() {
            return None;
        }
        let question = p.heard.readings.first().filter(|r| p.understood && matches!(r.utt.act, Act::AskIf | Act::AskWh(_)))?;
        self.language.short_answer(plan, &self.language.heard(question).0, cx, var)
    }
}
