//! Admissibility and quoting of a turn before it is worded: an action that its line did not bind is asked about, and a
//! question about the talk is answered by quoting it. Split out of `Chat::speak` (card D06).

use super::*;

/// Whether the message tells of something its speaker said before: a past act of a kind of saying (to say, to tell, to ask, to
/// greet, by the dictionary of concepts) done by the speaker.
fn own_saying(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{dict, legend, Ent, Node, Role, Tense};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let by_speaker = roles.iter().any(|(r, id)| *r == Role::Agent && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Speaker))));
    let saying = legend::concept("Say").is_some_and(|say| *concept == say || dict::is_a(*concept, say));
    by_speaker && saying && matches!(attrs.tense, Some((Tense::Past, _)))
}

impl Chat {
    /// A deed the line did not bind (information only, another deed than the bound one) or an earlier part that acts, turns
    /// the turn into a question. Gives whether it did.
    pub(super) fn admit_turn(&self, p: &Pending, turn: &mut reply::Turn, earlier: &[reply::Turn]) -> bool {
        // a name told ("My name is Anna, I am a baker.") commits nobody to anything: it is taken in whatever else the line says
        let acts = |d: &reply::Deed| !matches!(d, reply::Deed::Named);
        // a goodbye is taken as one whatever stands unread beside it: leaving commits nobody to anything
        let goodbye = |d: &reply::Deed| matches!(d, reply::Deed::Leave) && interpret::says_goodbye(&p.heard);
        let ambiguous_action = turn.deed().is_some_and(|d| acts(d) && !goodbye(d) && (p.before.information_only
            || p.before.binding.is_some_and(|binding| !binding.permits(d, p.before.sale))))
            || earlier.iter().any(|part| part.deed().is_some_and(acts) || part.recalled.is_some());
        // "I will pay.": a promise with a part left open is heard or agreed to, and binds nobody
        if let Some(part) = turn.parts.get_mut(turn.main).filter(|part| ambiguous_action && earlier.is_empty()
            && matches!(part.deed, Some(reply::Deed::Promise { .. })) && matches!(part.said.plan.utt.act, Act::Exclaim | Act::Accept)) {
            part.deed = None;
            return false;
        }
        if ambiguous_action {
            *turn = reply::Turn::of(vec![crate::answers::nonanswer::not_followed(None, lingua::marks::Register::Plain)], 0, None, turn.latency);
        }
        ambiguous_action
    }

    /// Check the binding again at delivery. The language can quote a past act, but cannot reissue the deed or the offer it
    /// contained. Gives the question of a quoted pair.
    pub(super) fn quote_report(&self, p: &Pending, ci: usize, turn: &mut reply::Turn, said: &mut Option<String>) -> Option<u64> {
        let mut quoted_pair = None;
        if let Report::Answer { question, .. } | Report::Pair { question } = p.report {
            let e = self.convs[ci].exchange.as_ref().filter(|e|
                e.by == p.me && e.to == p.speaker && e.question == question);
            let quote = e.and_then(|e| {
                if let Some((first, original)) = &e.pair {
                    let records = self.memory.of(p.me);
                    if ![*first, question].iter().all(|fp| records.iter().any(|r| r.fp == *fp)) { return None; }
                    if matches!(p.report, Report::Pair { .. }) {
                        quoted_pair = Some(question);
                        return Some((Say::bare(Act::Assert).plan(), format!("You asked, \"{original}\"")));
                    }
                }
                if !matches!(p.report, Report::Answer { .. }) { return None; }
                let plan = e.answer.as_ref().and_then(|a| self.language.report_plan(a))
                    .or_else(|| e.pair.as_ref().map(|_| Say::bare(Act::Assert).plan()))?;
                // a line that already reports the resident's own saying ("I said hello.") is said again as it was, not quoted inside a quote
                let own_report = e.answer.as_ref().is_some_and(own_saying);
                Some((plan, if own_report { e.words.clone() } else { self.language.reported_answer(&e.words) }))
            });
            let (report, words) = match quote {
                Some(quote) => quote,
                None => (Say::bare(Act::Assert).certainty(lingua::marks::Certainty::DontKnow).plan(),
                    lingua::response::Response::NoRecord.words()),
            };
            let print = turn.print;
            *turn = reply::Turn::of(vec![report], 0, None, turn.latency);
            turn.print = print;
            *said = Some(words);
        }
        quoted_pair
    }
}
