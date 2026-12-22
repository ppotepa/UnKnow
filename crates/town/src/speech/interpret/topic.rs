//! Forms that go back to the topic of the last reply: roles, why, challenges, "all" and rephrasing. Split out of `interpret_one` by whole match arms (card D08); the arms keep their order.

use super::*;

impl OneTurn<'_> {
    pub(super) fn topic_form(&self, form: Form, analysis: Analysis, source: &mut Source) -> (Analysis, Dialogue) {
        let OneTurn { chat, current, preceding, story, listener, u, now, .. } = *self;
        let attention = |a: &Analysis| self.attention(a);
        let bind = |a: &Analysis| self.anchored(a);
        match form {
            Form::Roles { agent_is_listener } => {
                let question = current.and_then(|c| c.asked.as_ref())
                    .and_then(|m| self.chat.tongue().move_roles_repaired(m, agent_is_listener))
                    .filter(|a| attention(a) >= TRACK_REFERENCE);
                match question {
                    Some(question) => {
                        *source = Source::PrecedingTopic;
                        (question, Dialogue::Ordinary)
                    }
                    None => (lingua::voice::fragment(), Dialogue::WhichQuestion),
                }
            }
            Form::Why if preceding == Anchor::None && story.is_some_and(|s| s.nearest(now)) =>
                (self.chat.tongue().move_story(dialogue::Story::Why), Dialogue::Story(dialogue::Story::Why)),
            Form::Why if matches!(preceding, Anchor::Loan { .. }) => {
                if let Anchor::Loan { item, ground } = bind(&analysis) {
                    (self.chat.tongue().move_why_loan(item), Dialogue::RefusalReason(ground))
                } else { (lingua::voice::fragment(), Dialogue::Unclear) }
            }
            Form::Why if matches!(preceding, Anchor::Referral(_)) => {
                if let Anchor::Referral(trade) = bind(&analysis) {
                    (self.chat.tongue().move_referral(trade), Dialogue::Referral { trade, matched: true })
                } else {
                    (lingua::voice::fragment(), Dialogue::Unclear)
                }
            }
            Form::Why => match bind(&analysis) {
                Anchor::NoStock { item, lied: false } => (self.chat.tongue().move_why_stock(Some(item)), Dialogue::StockReason(item)),
                Anchor::NoWares => (self.chat.tongue().move_why_stock(None), Dialogue::WaresReason),
                // With `basis` the reason of the last refusal is remembered (answers/recall.rs), and "Why what?" is
                // said when there was none.
                _ if chat.organic.basis && chat.organic.memory => {
                    *source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                }
                // Something was just said that has no reason of its own to give: the resident does not know why.
                _ if preceding != Anchor::None =>
                    (self.chat.tongue().move_story(dialogue::Story::Why), Dialogue::Story(dialogue::Story::Why)),
                _ => (lingua::voice::fragment(), Dialogue::WhichReason),
            },
            Form::Challenge { why, past, aspect } => {
                let candidate = self.chat.tongue().move_challenge(why, past, aspect);
                let claim = current.and_then(|c| c.claim.as_ref())
                    .filter(|claim| claim.shared(listener, u.speaker) && attention(&candidate) >= TRACK_REFERENCE);
                let question = match claim.and_then(|c| c.proposition.as_deref()) {
                    Some(topic) => self.chat.tongue().move_challenge_about(why, past, aspect, Some(topic)),
                    None => candidate,
                };
                let topic = claim.and_then(|c| c.proposition.as_ref()).map(|m| m.fingerprint());
                (question, Dialogue::Challenge { why, lied: claim.map(|c| c.lied), topic })
            }
            Form::WhyTrade(trade) => {
                let candidate = self.chat.tongue().move_referral(trade);
                let matched = bind(&candidate) == Anchor::Referral(trade);
                (candidate, Dialogue::Referral { trade, matched })
            }
            Form::All => {
                // This fragment has no set of its own. Bind it only while
                // attending to the previous objection or request for words.
                let fragment = lingua::voice::fragment();
                let claims = match bind(&fragment) {
                    Anchor::Dispute => Some(true),
                    Anchor::Words => Some(false),
                    _ => None,
                };
                (fragment, Dialogue::All { claims })
            }
            Form::Rephrase => (lingua::voice::fragment(), Dialogue::Rephrase),
            _ => unreachable!("routed to its own family of forms"),
        }
    }
}
