//! The short answer of one who says little: the town says when, the language finds the words.

use super::*;
use lingua::mcl::{legend, Ent, Message, Node, Role};

impl Chat {
    pub(super) fn short_answer(&self, p: &Pending, part: &reply::ReplyPart, cx: &LanguageContext, var: lingua::voice::Variation) -> Option<String> {
        let plan = &part.said.plan;
        if plan.utt.act != Act::Assert || plan.certainty != lingua::marks::Certainty::Sure || !part.said.lost.is_empty()
            || part.response.is_some() || !part.basis.grounds_a_statement() || quote_of(plan, p.me, p.speaker).is_some() {
            return None;
        }
        let question = p.heard.readings.first().filter(|r| p.understood && matches!(r.utt.act, Act::AskIf | Act::AskWh(_)))?;
        let asked = self.language.heard(question).0;
        if asks_deed(&asked) {
            return None;
        }
        self.language.short_answer(plan, &asked, cx, var)
    }
}

/// Whether what is asked is what one does ("What have you been doing today?"): the answer is a deed with its subject, so
/// the clause stays whole. A short answer is the asked constituent or a yes or a no, never a clause without its subject.
fn asks_deed(question: &Message) -> bool {
    let Some(Node::Ev { concept, roles, .. }) = question.nodes.first() else { return false };
    legend::name_of(*concept) == "Do"
        && roles.iter().any(|(role, id)| *role == Role::Theme && question.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Asked)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_one_does_is_answered_by_a_whole_clause() {
        let asked = |event: &str| Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev {event} agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked")).unwrap();
        assert!(asks_deed(&asked("Do")));
        assert!(!asks_deed(&asked("Sell")));
    }
}
