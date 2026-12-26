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
        let of_self = plan.utt.content.as_ref().is_some_and(|c| c.agent == lingua::say::Arg::Speaker);
        if asks_deed(&asked) || of_self && asks_of_another(&asked) {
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

/// Whether an open question is about somebody or something other than the one asked ("What is your job?"): an answer
/// that speaks of the speaker does not name the asked part's subject, so a bare word of it ("Busy.") answers nothing.
fn asks_of_another(question: &Message) -> bool {
    let Some(Node::Ev { roles, .. }) = question.nodes.first() else { return false };
    let subject = [Role::Agent, Role::Theme].into_iter().find_map(|r| roles.iter().find(|(role, _)| *role == r));
    matches!(question.act, lingua::mcl::Act::AskWh)
        && subject.is_some_and(|(_, id)| matches!(question.nodes.get(usize::from(id.0)), Some(Node::En(e)) if !matches!(e, Ent::Addressee | Ent::Asked)))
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

    #[test]
    fn a_question_about_another_thing_is_not_answered_by_a_bare_word_of_oneself() {
        let asked = |nodes: &str| asks_of_another(&Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | {nodes}")).unwrap());
        assert!(asked("n0 Ev Be theme:n1 quality:n3 t:now a:state | n1 En D Job of:n2 given | n2 En addressee | n3 En asked"));
        assert!(!asked("n0 Ev Live agent:n1 place:n2 t:now a:state | n1 En addressee | n2 En asked"));
    }
}
