//! Planning the turn: which answer a line gets, fixed or worded by the reader. Split out of `Chat::speak` (card D06).

use super::*;
use lingua::response::Response;
use lingua::say::{Np, Say};

/// What a request to mend the talk goes back to: the request, the parts of the last reply of this resident that arrived whole,
/// worded as the request asks (`answers::talk::mend`), and which of them is the main one.
pub(super) struct Mended {
    pub meta: crate::answers::talk::Meta,
    pub plans: Vec<SpeechPlan>,
    pub main: usize,
}

impl Chat {
    /// The parts to say again for a line that asks to hear the last reply again or plainer, read from the typed reading of the line
    /// (`talk::want`) and never from its words. None for any other line, when this resident said nothing delivered whole here, and
    /// when a doubt is asked to be put plainer (the ladder of `talk::reply_with` words that another way).
    pub(super) fn mend_of(&self, p: &Pending, ci: usize) -> Option<Mended> {
        if self.mode != SpeechMode::Organic || p.dialogue != reply::Dialogue::Ordinary {
            return None;
        }
        let first = p.heard.readings.first()?;
        let meta = crate::answers::talk::want(first.utt.act, first.utt.content.as_ref())?;
        let conv = &self.convs[ci];
        let (by, parts) = conv.last_parts.as_ref()?;
        let (_, last) = conv.last_said.as_ref().filter(|l| l.0 == p.me)?;
        // a doubt asked to be heard again is said again; asked to be put plainer it is the ladder's
        if *by != p.me || meta != crate::answers::talk::Meta::Repeat && crate::answers::talk::unsure(last) {
            return None;
        }
        let plans = crate::answers::talk::mend(meta, parts)?;
        let main = parts.iter().position(|x| x.utt == last.utt).unwrap_or(0);
        Some(Mended { meta, plans, main })
    }

    /// The turn that answers the line: a word taught, a guess asked about, a question about work read from the frames of
    /// the graph, the repair question, a short line, or the decision of the reply module. `said` is set when the words are
    /// fixed. The arms that take `taught`, `told_word` or `framed` are guarded by their being set.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn plan_turn(&self, p: &Pending, repair: Option<lingua::plan::ClarificationWords>, hush: bool,
        taught: &mut Option<lingua::response::Response>, told_word: &mut Option<(String, crate::basis::Basis)>,
        framed: &mut Option<(SpeechPlan, crate::basis::Basis)>, said: &mut Option<String>, ctx: &mut Context,
        g2: &Ground<'_>, now: GameTime, tr: &reply::Trade<'_>, seed: u64, mend: Option<&Mended>) -> Option<reply::Turn> {
        let clarify = |content: bool| if content {
            reply::Turn::of(vec![crate::answers::nonanswer::word_unknown()], 0, None, 0).with_basis(crate::basis::Basis::Inferred("word"))
        } else {
            reply::Turn::of(vec![crate::answers::nonanswer::not_followed(None, Register::Plain)], 0, None, 0)
        };
        // A line taken by one of its clauses says so, with what was left unread.
        let left: Vec<&str> = p.heard.marks.iter().filter(|m| m.kind == lingua::peel_kinds::Kind::Unread).map(|m| m.text.as_str()).collect();
        if !left.is_empty() {
            crate::trace::note(tr.trace, format_args!("clause, left \"{}\"", left.join("\" \"")));
        }
        // A line with no reading is first answered from what was caught of it (`salvage.rs`).
        let caught = p.partial.as_ref().filter(|_| self.mode == SpeechMode::Organic && self.organic.salvage && (repair.is_some() || hush)
            && taught.is_none() && told_word.is_none() && framed.is_none() && mend.is_none());
        let salvaged = caught.and_then(|partial| crate::salvage::answer(partial, &p.line, p.me, p.speaker, ctx, g2, now, tr));
        // The run of lines this resident could not follow, this one included (`read_repair` counts it): from the second on,
        // the third says so plainly (`ladder`); before it the narrow question about the unread part stands.
        let misses = self.convs.iter().find(|c| c.id == p.conv).map_or(0, |c| c.manner.misses(p.me));
        let free = salvaged.is_none() && taught.is_none() && told_word.is_none() && framed.is_none() && mend.is_none();
        let climbed = (free && self.organic.repair).then(|| ladder(misses)).flatten();
        // a word nobody knows, asked about by itself, stands: it says more than the thing beside it
        let names_a_word = repair.as_ref().is_some_and(|w| w.asks && !w.clause) && !p.heard.unknown.is_empty();
        let turn = match repair {
            _ if salvaged.is_some() => salvaged,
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
            // A request to hear it again or to have it plainer: the parts of the last reply that arrived whole, said again (card B05D).
            _ if mend.is_some() => {
                let m = mend?;
                Some(reply::Turn::of(m.plans.clone(), m.main, None, 2).with_basis(crate::basis::Basis::Inferred("last-line")))
            }
            _ if climbed.is_some() => climbed,
            Some(words) => {
                let asks = words.asks;
                *said = Some(words.text);
                // Words that ask nothing ("I don't have quuxes.") say that nothing is held.
                Some(if asks { clarify(words.clause) } else { clarify(false).with_basis(crate::basis::Basis::Inferred("nothing-held")) })
            }
            // The word was asked about already today: never silence, a short line that asks again.
            None if hush => {
                *said = Some(short_line(&*self.language, seed, p.because, self.organic.repair));
                Some(clarify(false))
            }
            None if p.looking => Some(reply::Turn::of(vec![looking_plan()], 0, None, 0)),
            None => {
                let turn = reply::respond_to(p.dialogue, p.me, &p.heard, ctx, g2, now, p.bias, tr)
                    .map(|t| if tr.basis { crate::answers::news::grounded(t, p.me, p.speaker, g2, now) } else { t })
                    .map(|t| if tr.basis || tr.initiative || tr.appraise { self.composed(t, p, ctx, g2, now, tr) } else { t });
                // A line of which words were lost on the way, and which came to nothing, was not heard: that is what is asked
                // about ("Pardon?", "The bakery, you said?"), never what it meant.
                let came_to_nothing = turn.as_ref().is_some_and(|t| matches!(t.parts.as_slice(), [part]
                    if part.said.plan.utt.act == Act::Clarify && part.said.plan.utt.content.is_none()));
                if came_to_nothing && crate::delivery::words_lost(&p.line) {
                    let style = lingua::plan::ClarificationStyle::NameGap { variant: seed ^ p.because };
                    if let Some(words) = self.language.clarify(&p.line, self.language.clarification(None), style) {
                        *said = Some(words.text);
                    }
                }
                turn
            }
        };
        // The first line not followed says what was caught of it; from the second on the reply stands as it is.
        let mut turn = turn?;
        let bare_miss = turn.parts.len() == 1 && crate::trace::reply_kind(&turn.parts[0].said.plan, turn.parts[0].basis) == crate::trace::ReplyKind::NotFollowed;
        if bare_miss && free && !names_a_word && p.dialogue == reply::Dialogue::Ordinary && turn.parts[0].response.is_none() && misses <= 1 && self.organic.repair && self.mode == SpeechMode::Organic && !g2.resident(p.speaker) && !crate::delivery::words_lost(&p.line) {
            if let Some(response) = self.language.caught(&p.line).and_then(|caught| about_the_caught(&caught, p.me, g2)) {
                let plan = response.plan(Register::Plain);
                turn = reply::Turn::of(vec![plan], 0, None, turn.latency);
                turn.parts[0].response = Some(reply::ExplicitResponse { text: response.words(), complete: true, revises_price: false, short: None });
                turn.parts[0].basis = crate::basis::Basis::Inferred("missed");
                *said = None;
            }
        }
        Some(turn)
    }

    /// The turn as it leaves the decision: checked against what was asked, with at most one move of the resident's own (`reply/compose.rs`).
    fn composed(&self, turn: reply::Turn, p: &Pending, ctx: &mut Context, g: &Ground<'_>, now: GameTime, tr: &reply::Trade<'_>) -> reply::Turn {
        let message = p.heard.readings.first().map(|r| crate::speech::default_tongue().heard(r).0);
        let appraisal = message.as_ref().filter(|_| tr.appraise).map(|m| crate::appraise::appraise(m, p.speaker, p.me, g, now));
        let heard = reply::compose::Heard { message: message.as_ref(), appraisal: appraisal.as_ref() };
        reply::compose::compose(turn, &heard, p.me, p.speaker, ctx, g, now, tr)
    }
}

/// The question about what was caught of a line: the thing the line is most likely about that the resident knows, else, of a deed of their
/// own trade said of them, their work.
fn about_the_caught(caught: &lingua::plan::Caught, me: PersonId, g: &Ground<'_>) -> Option<Response> {
    let world = g.sim.world();
    // first what is neither a place nor after a preposition; else a named place, else another thing, else a place
    let known = crate::hear::met(&world.people, &g.soc.minds, me);
    let thing = caught.things.iter().filter_map(|thing| {
        let (them, named_place, place) = match thing.name.as_deref() {
            None => (thing.them, false, thing.place),
            Some(name) if known(name).is_some_and(|id| id != me) => (true, false, false),
            Some(name) => {
                let ask = crate::answers::place::Ask { me, asker: me, now: GameTime::default(), reg: Register::Plain, g };
                (crate::answers::site::named(&ask, name) != crate::answers::site::Named::None).then_some((false, true, true))?
            }
        };
        let rank = match (place, thing.after) {
            (false, false) => 0,
            _ if named_place => 1,
            (false, true) => 2,
            (true, _) => 3,
        };
        Some((rank, Response::Caught { asked: thing.asked.clone(), them }))
    }).min_by_key(|(rank, _)| *rank).map(|(_, response)| response);
    thing.or_else(|| {
        let trade = &world.people.get(me.index())?.trade;
        let own = caught.about_you && caught.deeds.iter().any(|d| crate::concepts::trades_of_mcl(d.mcl()).contains(&trade.as_str()));
        own.then_some(Response::AboutWork)
    })
}

/// The count of lines in a row not followed at which the resident says so plainly, once in the run.
const SAYS_SO_AT: u8 = 3;

/// The reply to the third line in a row that was not followed: one statement that it does not follow, and what it can talk
/// about, its work and the news. It asks nothing, so nothing of it is returned to later, and makes no move of its own.
fn ladder(misses: u8) -> Option<reply::Turn> {
    if misses != SAYS_SO_AT {
        return None;
    }
    let mut turn = reply::Turn::of(vec![
        Response::NoFollow.plan(Register::Plain),
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::The(Concept::Work)).owner(Np::Speaker).plan(),
        Say::new(Act::Offer, Concept::Tell).agent(Np::Speaker).patient(Np::Addressee).thing(Np::The(Concept::News)).plan(),
    ], 0, None, 0);
    // The words of the short lines: the response's own begins with "Then", which answers a refused guess alone.
    turn.parts[0].response = Some(reply::ExplicitResponse { text: super::helpers::SHORT_LINES[4].to_string(), complete: true, revises_price: false, short: None });
    turn.parts[0].basis = crate::basis::Basis::Inferred("missed");
    Some(turn)
}

#[cfg(test)]
mod ladder_tests {
    use super::*;

    #[test]
    fn only_the_third_miss_in_a_row_is_answered_by_the_ladder_and_it_asks_nothing() {
        assert!(ladder(1).is_none() && ladder(2).is_none() && ladder(4).is_none());
        let turn = ladder(3).expect("the third");
        assert_eq!(turn.parts.len(), 3);
        assert!(turn.parts.iter().all(|p| !matches!(p.said.plan.utt.act, Act::AskIf | Act::AskWh(_) | Act::Clarify)));
        assert_eq!(turn.parts[0].response.as_ref().map(|r| r.text.as_str()), Some("I don't follow."));
    }
}
