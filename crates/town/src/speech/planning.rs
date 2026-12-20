//! Planning the turn: which answer a line gets, fixed or worded by the reader. Split out of `Chat::speak` (card D06).

use super::*;

impl Chat {
    /// The turn that answers the line: a word taught, a guess asked about, a question about work read from the frames of
    /// the graph, the repair question, a short line, or the decision of the reply module. `said` is set when the words are
    /// fixed. The arms that take `taught`, `told_word` or `framed` are guarded by their being set.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn plan_turn(&self, p: &Pending, repair: Option<lingua::plan::ClarificationWords>, hush: bool,
        taught: &mut Option<lingua::english::lead::Response>, told_word: &mut Option<(String, crate::basis::Basis)>,
        framed: &mut Option<(SpeechPlan, crate::basis::Basis)>, said: &mut Option<String>, ctx: &mut Context,
        g2: &Ground<'_>, now: GameTime, tr: &reply::Trade<'_>, seed: u64) -> Option<reply::Turn> {
        let clarify = |content: bool| if content { Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).plan() } else { Say::bare(Act::Clarify).plan() };
        match repair {
            // A word taught, or a guess about a new form asked about: a fixed answer, whatever else was unclear.
            _ if taught.is_some() => {
                let response = taught.take()?;
                let plan = response.plan(Register::Plain);
                *said = Some(response.words());
                Some(reply::Turn::of(vec![plan], 0, None, 0))
            }
            // A word taught, asked about: what the player told, said as a statement resting on the one who told it.
            _ if told_word.is_some() => {
                let (words, basis) = told_word.take()?;
                *said = Some(words);
                Some(reply::Turn::of(vec![Say::bare(Act::Assert).plan()], 0, None, 0).with_basis(basis))
            }
            // A question about work the reader could not read, answered from the frames of the graph: a message, worded as any plan.
            _ if framed.is_some() => {
                let (plan, basis) = framed.take()?;
                Some(reply::Turn::of(vec![plan], 0, None, 0).with_basis(basis))
            }
            Some(words) => {
                *said = Some(words.text);
                Some(reply::Turn::of(vec![clarify(words.clause)], 0, None, 0))
            }
            // The word was asked about already today: never silence, a short line that asks again.
            None if hush => {
                *said = Some(short_line(seed, p.because, self.organic.repair));
                Some(reply::Turn::of(vec![clarify(false)], 0, None, 0))
            }
            None if p.looking => Some(reply::Turn::of(vec![looking_plan()], 0, None, 0)),
            None => reply::respond_to(p.dialogue, p.me, &p.heard, ctx, g2, now, p.bias, tr)
                .map(|t| if tr.basis { crate::answers::news::grounded(t, p.me, p.speaker, g2, now) } else { t }),
        }
    }
}
