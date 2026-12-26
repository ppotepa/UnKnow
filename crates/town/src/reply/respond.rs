//! The answer of a listener to one sentence: the paths that come before the arms (memory, plans, habits, families, the canon,
//! the query) and then the arms, in groups, in the order that decides which answer wins.

use lingua::speech_plan::Utterance;
use lingua::mcl::Message; use crate::trace::{arm as mark, gates};

mod entry;
mod takeup;
mod manner;
mod asked;
mod facts;
mod dealing;
mod confirm;
mod rest;
mod rungs;
mod work_need;

pub use entry::*;
pub(in crate::reply) use rungs::ladder_or;
use work_need::respond_one;

use super::*;

/// What an arm of `respond_one` reads of the line and of the speaker: the same names the arms always used, kept together so
/// that a group of arms can live in its own file.
pub(super) struct Arm<'a, 'g, 't> {
    me: PersonId,
    asker: PersonId,
    ctx: &'a mut Context,
    g: &'a Ground<'g>,
    now: GameTime,
    tr: &'a Trade<'t>,
    reading: Option<&'a Reading>,
    message: &'a Option<Message>,
    utt: &'a Utterance,
    c: Option<&'a Content>,
    reg: Register,
    slow: u32,
    w: u8,
    player: bool,
    grudge: bool,
    /// What is asked stands beside an open question of the line, or beside words that were not read.
    beside_open: bool,
}

/// What an arm decides: `None` is no answer, `Some` is the plan, the deed and the latency (a chosen refusal is a plan).
pub(super) type Out = Option<(SpeechPlan, Option<Deed>, u32)>;

#[allow(clippy::too_many_arguments)]
fn answer_one(
    me: PersonId,
    heard: &Analysis,
    reading: Option<&Reading>,
    whole: bool,
    known_words: bool,
    ctx: &mut Context,
    g: &Ground,
    now: GameTime,
    bias: i8,
    tr: &Trade,
) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let asker = ctx.owner.filter(|&a| a != me)?;
    let wary = tr.suspicion.clamp(0, 100) as i16;
    let w = (i16::from(willing_toward(me, asker, g)) + i16::from(bias) - wary / 2).clamp(0, 100) as u8;
    let (grudge, heated) = stance(me, asker, g, tr.suspicion);
    let low_listening = tr.listening.is_some_and(|l| l < 30);
    let reg = if grudge || heated || low_listening { Register::Curt } else { cooler(register_for(me, asker, g), tr.suspicion) };
    let slow = slowness(me, g);
    // A line of several sentences is read by parts: what is unclear in another sentence does not unsettle this one.
    // The reader puts the place sought by "Where can I find the smith?" in the patient and reports the thing missing:
    // for that question of the place, the missing thing is no gap.
    let player = tr.organic && tr.intent && asker.index() >= g.sim.bodies().len();
    let restated = reading.filter(|_| player).and_then(|r| answers::restated::reading(r, g, me));
    let typed = Trade { expected_wh: reading.and_then(|r| match r.utt.act {
        Act::AskWh(wh) => Some(wh),
        _ => None,
    }), ..*tr };
    let tr = &typed;
    let reading = restated.as_ref().or(reading);
    let finds = tr.organic && reading.is_some_and(|r| {
        let c = r.utt.content.as_ref();
        answers::place::asks(r.utt.act, c) || (player && answers::own::asks(r.utt.act, c))
    });
    let closes = player && open_quote(g, me, asker).is_some() && reading.is_some_and(|r| {
        r.utt.act == Act::Promise && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Take && !c.neg && c.qty.is_some() && matches!(c.thing, Arg::None | Arg::Unknown))
    });
    // "Three, please." or "another one": the count is for the price open or the ware of the talk, the thing is no gap.
    let counts = player && tr.organic && (dealing::last_quote(g, tr, me, asker).is_some() || dealing::ware_focused(ctx, me, g).is_some()) && reading.is_some_and(|r| names_a_count(r.utt.act, r.utt.content.as_ref()));
    // "Do you want to buy something?": goods left open are no gap, the answer asks for them or names its own.
    let message = reading.map(|r| crate::speech::default_tongue().heard(r).0);
    let offered = message.as_ref().filter(|_| player)
        .and_then(|m| answers::buying::asked(m, !entry::side_words_only(heard, reading) || !heard.class_only.is_empty()));
    // "Will you pay me now?" of a job: the sum left unsaid is the job's, no gap
    let pays = player && reading.is_some_and(|r| r.utt.content.as_ref().is_some_and(|c| {
        answers::takeup_done::asks_pay(&answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again }, r.utt.act, c)
    }));
    let missing = |m: &[lingua::speech_plan::Role]| {
        use lingua::speech_plan::Role::{Patient, Thing};
        m.is_empty() || (pays && m.iter().all(|r| *r == Thing)) || ((finds || closes || counts) && m.iter().all(|r| *r == Thing)) || (offered.is_some() && m.iter().all(|r| matches!(r, Thing | Patient)))
    };
    // "I see.", "Great.": what was seen is what was just told. "I am passing through.": the place not stayed at is this one.
    // "Tell me more.", "What else?": what is to be told is the listener's to choose.
    // "I do not want to eat.": what one declines to do is whole without what it would be done to.
    let noted = reading.is_some_and(|r| r.utt.content.as_ref().is_some_and(|c| match r.utt.act {
        Act::Exclaim => c.agent == Arg::Speaker && c.pred == Concept::See,
        Act::Refuse => c.agent == Arg::Speaker,
        Act::Assert => c.agent == Arg::Speaker && c.pred == Concept::Stay || wish_of_act(c),
        Act::Request => c.agent == Arg::Addressee && c.pred == Concept::Tell && c.thing == Arg::Unknown,
        _ => false,
    }));
    // Thanks and an apology are met whole, whatever word in them is not known ("Thank you for forgiving me.").
    let formula = reading.is_some_and(|r| r.confidence >= 50 && r.utt.content.is_none() && matches!(r.utt.act, Act::Thank | Act::Apologize));
    let clear = reading.is_some_and(|r| r.confidence >= 50)
        && (!whole || formula
            || (entry::side_words_only(heard, reading) && heard.unsupported.is_none() && missing(&heard.missing) && !heard.ambiguous_ref))
        && (whole || offered.is_some()
            || noted || !reading.and_then(|r| r.utt.content.as_ref()).is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown)));
    // A reading that rests on a word known only by its class, or that has a role of no known thing, never
    // leads to a reply that commits (an acceptance, a refusal, a promise, a fact): it is asked about.
    let committing = |a: Act| matches!(a, Act::Assert | Act::Request | Act::Offer | Act::Propose | Act::Promise | Act::Accept | Act::Refuse | Act::Exclaim | Act::Warn);
    let guessed = reading.is_some_and(|r| {
        let unknown_role = r.utt.content.as_ref().is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown));
        (whole && !heard.class_only.is_empty() && lingua::acts::rests_on_class(r.utt.act)) || (unknown_role && !noted && !closes && !counts && committing(r.utt.act))
    });
    // A question about what was seen, said, sold or talked of: answered from the memory when it is on. The reading of such a
    // question may leave a role unsaid ("How much did I pay?"): the memory does not need it said, so that is no gap.
    // A follow-up that leans on the line this resident said last ("Where?", "Who told you?") is answered from that line
    // (answers/followup.rs), before the memory is asked.
    let followed = message.as_ref().filter(|_| player && tr.organic && !grudge).and_then(|m| {
        answers::followup::answer(&answers::followup::Ask { asker, reg: direct(reg), name_of: &|p| g.sim.world().people.get(p as usize).map(|x| x.name.clone()), again: tr.again, news: tr.news }, reading.map(|r| r.utt.act), reading.and_then(|r| r.utt.content.as_ref()), Some(m))
    });
    let recalled = match (tr.organic, tr.memory, message.as_ref().filter(|_| followed.is_none())) {
        (true, Some(memory), Some(message)) => {
            let ask = answers::recall::Ask { me, asker, now, heard: tr.heard.unwrap_or(now), reg, g, memory, since: tr.since, last_question: tr.last_question, basis: tr.basis, said: tr.again.is_some(), last_told: tr.last_told, last_heard: tr.last_heard };
            match tr.trace {
                Some(cell) => answers::recall::answer_observed(&ask, message, Some(cell)),
                None => answers::recall::answer(&ask, message),
            }
        }
        _ => None,
    };
    // A question of the families of events is answered from the evidence of its family, before any older answer. A role
    // left open is the family's to judge; a word the resident does not know is asked about first.
    // What a thing is made of or used for, or has as parts, comes before the arms that say where it is bought.
    if let Some((plan, basis)) = message.as_ref().filter(|_| player && tr.worldgraph && !grudge && known_words && recalled.is_none()).and_then(|m| answers::kinds::linked_reply(m, direct(reg)).or_else(|| answers::kinds::own_work(m, crate::graph_view::trade_entry(&g.sim.world().people.get(me.index())?.trade)?, direct(reg)))) {
        return { resting_on(tr, basis); mark(tr.trace, "kinds-linked"); Some((plan, None, 2 + slow)) };
    } // else on to the older arms
    // What it will do tomorrow (answers/plans.rs): from its agreed requests, its loans and its routine, before the families.
    let plans = message.as_ref().filter(|_| player && tr.intent && !grudge && known_words && recalled.is_none() && offered.is_none()).and_then(|m| {
        answers::plans::reply(&answers::plans::Ask { me, asker, reg: direct(reg), g, tr }, m)
    });
    // A habit of the one asked ("Do you work at the farm every day?", answers/habit.rs), with `peel` on: from its routine and
    // its trade, before the families too.
    let going = message.as_ref().and_then(answers::restated::as_habit);
    let habit = going.as_ref().or(message.as_ref()).filter(|_| player && tr.intent && tr.peel && !grudge && known_words && recalled.is_none() && offered.is_none() && plans.is_none()).filter(|m| answers::habit::asks(m)).and_then(|m| {
        answers::habit::answer(&answers::habit::Ask { me, asker, reg: direct(reg), g, tr, tongue: crate::speech::default_tongue() }, m)
    });
    // The resident's own life asked in a yes-or-no question or of the day (answers/selfmodel: its doings, its day, its friends
    // and kin): always answered from what it holds.
    let of_self = message.as_ref().filter(|_| player && tr.basis && !grudge && known_words && recalled.is_none() && offered.is_none() && plans.is_none() && habit.is_none());
    // With `focus`: what it thinks of a person asked by a quality, by trust or by the tie of the two comes first.
    let spoken = answers::selfmodel::in_focus(ctx, me, asker);
    let named = of_self.and_then(|m| { let a = answers::own::Ask { me, asker, now, reg: direct(reg), g }; tr.focus_on.then(|| answers::selfmodel::viewed_words(&a, m, spoken)).flatten().or_else(|| answers::selfmodel::words(&a, m)) });
    let lived = named.as_ref().map(|words| words.plan(direct(reg)))
        .or_else(|| {
            let m = of_self?;
            let kin = answers::selfmodel::them_as_kin(m, tr.again);
            let a = answers::own::Ask { me, asker, now, reg: direct(reg), g };
            tr.focus_on.then(|| answers::selfmodel::viewed(&a, m, spoken)).flatten().or_else(|| answers::selfmodel::lived(&a, kin.as_ref().unwrap_or(m), tr.worldgraph))
        });
    // With `worldgraph`: what is asked of the trade of the one asked (answers/frames_q/own.rs).
    let of_trade = message.as_ref().filter(|_| player && tr.worldgraph && !grudge && known_words && recalled.is_none() && offered.is_none() && plans.is_none())
        .and_then(|m| answers::frames_q::about_own(&answers::query::Query { me, asker, now, g, tr }, m, direct(reg)));
    let family = message.as_ref().filter(|_| player && !grudge && known_words && recalled.is_none() && offered.is_none() && plans.is_none() && habit.is_none() && lived.is_none() && of_trade.is_none()).and_then(|m| {
        let ask = answers::families::Ask { me, asker, now, heard: tr.heard.unwrap_or(now), reg: direct(reg), g, memory: tr.memory, debts: tr.debts, tr, chain: tr.chain, episodes: tr.episodes, tongue: crate::speech::default_tongue() };
        families::answer_traced(&ask, m, &tr.modes, tr.family_trace)
    }); if family.is_none() { crate::trace::gate(tr.trace, match message.as_ref() { _ if !player => "families:not-player", _ if grudge => "families:grudge", _ if !known_words => "families:unknown-words", _ if recalled.is_some() || offered.is_some() || plans.is_some() || habit.is_some() || lived.is_some() || of_trade.is_some() => "families:other-source", Some(m) if matches!(m.act, lingua::mcl::Act::AskWh | lingua::mcl::Act::AskIf) => "families:none-mine", _ => "families:not-question" }); }
    // The board and the town's roles: what anyone here can tell.
    let around = message.as_ref().filter(|_| player && tr.basis && !grudge && known_words && recalled.is_none() && offered.is_none() && plans.is_none() && habit.is_none() && family.is_none() && lived.is_none())
        .and_then(|m| {
            let ask = answers::own::Ask { me, asker, now, reg: direct(reg), g };
            answers::posted::answer(&ask, m).or_else(|| answers::roles::answer(&ask, m))
        });
    let found = followed.is_some() || lived.is_some() || around.is_some() || recalled.is_some() || family.is_some() || plans.is_some() || habit.is_some() || of_trade.is_some();
    let clear = (clear && !guessed) || (found && reading.is_some_and(|r| r.confidence >= 50));
    // A keeper in their own shop, with the asker standing there, is addressed: they always answer.
    let keeper = tr.organic && workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
    if !formula && tr.listening.is_some_and(|l| l < 50) && (!heard.unknown.is_empty() || whole && !found && !entry::side_words_only(heard, reading)) {
        if w < 25 && !keeper && !player {
            gates(tr.trace, &[(true, "barely-listening"), (true, "unwilling")]); return None;
        }
        // words that are known and were not followed are no word to ask about
        if heard.unknown.is_empty() {
            gates(tr.trace, &[(true, "barely-listening"), (true, "unsupported")]);
            resting_on(tr, crate::basis::Basis::Formula); mark(tr.trace, "barely-listening/not-followed");
            return Some((answers::nonanswer::not_followed(None, reg), None, 2 + slow));
        }
        resting_on(tr, crate::basis::Basis::Inferred("word")); mark(tr.trace, "barely-listening");
        return Some((answers::nonanswer::word_unknown(), None, 2 + slow));
    }
    // A request to be told of the king or a tale is the open question, answered before the line is asked about.
    if let Some(m) = message.as_ref().filter(|m| player && tr.basis && tr.canon && !grudge && known_words
        && m.act == lingua::mcl::Act::Request && tr.modes.get(AnswerFamily::Canon) == Mode::Selected && answers::query::canon_asked(g, m))
    {
        let q = answers::query::Query { me, asker, now, g, tr };
        if let Some(turn) = answers::canon::reply(&q, m, direct(reg), &[]) {
            mark(tr.trace, "canon-request"); return canon_out(tr, turn, slow);
        }
    }
    // "Who is the oldest in town?": nothing held ranks the town's people, so its existence is no answer
    let superlative = message.as_ref().filter(|_| player && !grudge && known_words).is_some_and(|m| {
        matches!(m.act, lingua::mcl::Act::AskWh) && matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { concept, roles, .. })
            if lingua::mcl::legend::name_of(*concept) == "Be" && roles.iter().any(|(r, id)| *r == lingua::mcl::Role::Theme && m.nodes.get(usize::from(id.0)) == Some(&lingua::mcl::Node::En(lingua::mcl::Ent::Asked)))
                && roles.iter().any(|(r, id)| *r == lingua::mcl::Role::Quality && matches!(m.nodes.get(usize::from(id.0)), Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { qualities, .. }))
                    if qualities.iter().any(|q| lingua::mcl::legend::name_of(*q) == "Best"))))
    });
    if superlative {
        resting_on(tr, crate::basis::Basis::Inferred("nothing-held")); mark(tr.trace, "superlative");
        return Some((answers::nonanswer::not_known(None, direct(reg)), None, 2 + slow));
    }
    // "What happened yesterday?" that no memory answered: nothing it knows of, not a not-known
    let quiet = message.as_ref().filter(|_| player && !grudge && known_words).is_some_and(|m| {
        matches!(m.act, lingua::mcl::Act::AskWh) && matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { concept, roles, attrs })
            if lingua::mcl::legend::name_of(*concept) == "Happen" && !attrs.negative && attrs.modality == lingua::mcl::Modality::None && crate::answers::extra::core(m, roles) == 2
                && roles.iter().any(|(r, id)| *r == lingua::mcl::Role::Time && matches!(m.nodes.get(usize::from(id.0)), Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, .. }))
                    if lingua::mcl::legend::name_of(*concept) == "Yesterday")))
    });
    if quiet {
        resting_on(tr, crate::basis::Basis::Inferred("own-past")); mark(tr.trace, "nothing-much");
        return Some((answers::news::nothing_much(direct(reg)), None, 2 + slow));
    }
    // "Who lives over there?" with nothing in focus: which place is asked back.
    let there = player && !grudge && known_words && reading.is_some_and(|r| matches!(r.utt.act, Act::AskWh(lingua::acts::Wh::Who))
        && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Live && c.agent == Arg::Asked && !c.neg
            && (tr.again.is_none() && matches!(c.place, Arg::Thing { concept: Concept::Place, det: Det::The, referent: None })
                || c.place == Arg::None && g.stands.iter().find(|s| s.who == me).is_some_and(|s| s.place.is_none()))));
    if there {
        mark(tr.trace, "which-place"); let words = lingua::response::Response::WhichPlace;
        let said = words.plan(direct(reg));
        if let Some(out) = tr.beside {
            out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
        }
        return Some((said, None, 2 + slow));
    }
    // "What was your worst day?": no day is held as better or worse than another.
    if message.as_ref().filter(|_| player && !grudge && known_words).is_some_and(answers::time::ranks_a_day) {
        resting_on(tr, crate::basis::Basis::Inferred("nothing-held")); mark(tr.trace, "ranks-a-day");
        return Some((answers::nonanswer::not_known(None, direct(reg)), None, 2 + slow));
    }
    // "How many days until winter?": from the clock and the calendar.
    if let Some(said) = message.as_ref().filter(|_| player && !grudge && known_words)
        .and_then(|m| answers::time::until(&answers::time::Ask { now, reg: direct(reg), calendar: tr.intent }, m))
    {
        resting_on(tr, crate::basis::Basis::World("town")); mark(tr.trace, "time-until");
        return Some((said, None, 2 + slow));
    }
    // "When do you close?": the hours of the place the one asked works at.
    let asked_hours = message.as_ref().filter(|_| player && !grudge && known_words).and_then(|m| answers::restated::hours_asked(m)
        .or_else(|| answers::work::asks_closing(m).then_some((Concept::Work, lingua::asked::Hours::Closing))));
    let hours = asked_hours.and_then(|(place, when)| answers::work::answer(&answers::own::Ask { me, asker, now, reg: direct(reg), g },
        lingua::asked::Work::Hours { place: Some(place), when }, None));
    if let Some(words) = hours {
        let said = words.plan(reg);
        if let Some(out) = tr.beside {
            out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
        }
        resting_on(tr, crate::basis::Basis::World("places")); mark(tr.trace, "closing-hours");
        return Some((said, None, 2 + slow));
    }
    // "Which way is north?": a place known that way is pointed to.
    if let Some(words) = message.as_ref().filter(|_| player && !grudge && known_words)
        .and_then(|m| answers::place::toward(&answers::place::Ask { me, asker, now, reg: direct(reg), g }, m))
    {
        let said = words.plan(reg);
        if let Some(out) = tr.beside {
            out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
        }
        resting_on(tr, crate::basis::Basis::World("places")); mark(tr.trace, "direction");
        return Some((said, None, 2 + slow));
    }
    // "Which is cheaper, a cup or a candle?": two things known, compared.
    if let Some(p) = message.as_ref().filter(|_| player && tr.basis && !grudge && known_words).and_then(|m| super::compare::compared(me, asker, m, g, direct(reg), tr)) {
        resting_on(tr, crate::basis::Basis::World("stock")); mark(tr.trace, "compare");
        return Some((p, None, 2 + slow));
    }
    // An invitation, a proposal, company wished for (answers/company.rs): before the line is doubted or refused as unread.
    if let Some(m) = message.as_ref().filter(|_| player && tr.intent && !grudge && known_words && going.is_none() && reading.is_some_and(|r| r.confidence >= 50)) {
        let ask = answers::requests::Ask { me, asker, now, reg: direct(reg), g, willing: w };
        let owed = open_quote(g, me, asker).is_some()
            || tr.debts.iter().any(|d| d.by == asker && d.to == me && d.state != answers::families::DebtState::Kept);
        if let Some(said) = answers::company::reply(&ask, m).or_else(|| answers::company::unowed(m, owed, direct(reg))) {
            resting_on(tr, crate::basis::Basis::SelfModel); mark(tr.trace, "company");
            if let Some(out) = tr.beside {
                let more = said.more.into_iter().map(|plan| (plan, crate::basis::Basis::SelfModel)).collect();
                *out.borrow_mut() = Some(answers::families::Beside { words: said.words, basis: crate::basis::Basis::SelfModel, more, ..Default::default() });
            }
            return Some((said.plan, None, 2 + slow));
        }
    }
    if let Some(m) = message.as_ref().filter(|_| player && !grudge && known_words && reading.is_some_and(|r| r.confidence >= 50)) {
        if let Some(out) = supposed_asked(tr, m, me, asker, now, g, reg, slow) {
            mark(tr.trace, "supposed"); return out;
        }
    }
    // How the two stand is known from the bond, before any path that gives the not-known or refuses.
    if let Some(m) = message.as_ref().filter(|_| player && tr.basis && known_words) {
        if let Some(plan) = answers::selfmodel::stands(&answers::own::Ask { me, asker, now, reg: direct(reg), g }, m) {
            resting_on(tr, crate::basis::Basis::SelfModel); mark(tr.trace, "bond");
            return Some((plan, None, 2 + slow));
        }
    }
    if !clear { gates(tr.trace, &[(reading.is_none(), "no-reading"), (reading.is_some_and(|r| r.confidence < 50), "low-confidence"), (!heard.unknown.is_empty(), "unknown-word"), (heard.unsupported.is_some(), "unsupported"), (!heard.class_only.is_empty(), "class-only"), (!missing(&heard.missing), "missing-role"), (heard.ambiguous_ref, "ambiguous-ref"), (reading.and_then(|r| r.utt.content.as_ref()).is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown)), "unknown-role"), (guessed, "guessed"), (true, "unclear")]);
        // Of several sentences, one that cannot be read is passed over: the others are answered.
        // One who is unwilling lets a resident's line pass; a visitor is always answered, shortly.
        let unwilling = w < 25 && !keeper && !player;
        if !whole || unwilling {
            gates(tr.trace, &[(!whole, "one-sentence-of-several"), (unwilling, "unwilling")]); return None;
        }
        // A line read whole that leaves a role open ("I can cut wood.") is answered from its message before it is asked about.
        // Of a word nobody knows inside a question that is read whole ("Do you know what ... is?") the resident says it does not know.
        let strange = |m: &lingua::mcl::Message| matches!(m.act, lingua::mcl::Act::AskWh | lingua::mcl::Act::AskIf)
            && m.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::Nx { len, .. } if *len > 0));
        // A deed of its own, or one done to it, is not passed off as unknown.
        if let Some(m) = message.as_ref().filter(|_| player && tr.basis && !grudge && known_words) {
            if let Some(turn) = answers::deeds::denied(&answers::query::Query { me, asker, now, g, tr }, m, direct(reg)) {
                mark(tr.trace, "unclear/deeds-denied"); return canon_out(tr, turn, slow);
            }
        }
        if let Some(said) = message.as_ref().filter(|m| player && !grudge && (known_words || strange(m))).and_then(|m| {
            answers::unanswered::answer(&answers::unanswered::Ask { me, asker, now, reg: direct(reg), g, tr, again: tr.again }, m)
        }) {
            mark(tr.trace, "unclear/unanswered"); return Some(dealing::unanswered_out(tr, said, slow));
        }
        mark(tr.trace, "unclear/not-followed"); return Some((answers::nonanswer::not_followed(None, reg), None, 2 + slow));
    }
    // Both sides of a past transaction can have the same roles as a
    // present bid. A supported event reading has already resolved them.
    if let Some(answer) = followed {
        resting_on(tr, crate::basis::Basis::Formula); mark(tr.trace, "followup");
        return Some((answer, None, 2 + slow));
    }
    if let Some((answer, line)) = recalled {
        mark(tr.trace, "recall"); if let Some(out) = tr.recalled { *out.borrow_mut() = Some(line); }
        return Some((answer, None, 2 + slow));
    }
    // "What did you just say?" where the talk keeps no exchange to quote: the resident's last line again.
    if let Some(again) = tr.again.filter(|_| player && reading.is_some_and(|r| {
        r.utt.content.as_ref().is_some_and(|c| matches!(r.utt.act, Act::AskWh(_)) && matches!(c.time, lingua::marks::Time::None)
            && answers::talk::want(r.utt.act, Some(c)) == Some(answers::talk::Meta::Repeat))
    })) {
        resting_on(tr, crate::basis::Basis::Inferred("last-line")); mark(tr.trace, "last-line");
        return Some((again.clone(), None, 2 + slow));
    }
    if let Some(answer) = plans {
        resting_on(tr, crate::basis::Basis::SelfModel); mark(tr.trace, "plans");
        return Some((answer, None, 2 + slow));
    }
    if let Some((answer, more, basis)) = of_trade {
        resting_on(tr, basis); mark(tr.trace, "own-trade");
        if let (Some(out), false) = (tr.beside, more.is_empty()) {
            out.borrow_mut().get_or_insert_with(Default::default).more = more.into_iter().map(|plan| (plan, basis)).collect();
        }
        return Some((answer, None, 2 + slow));
    }
    if let Some(answer) = habit {
        mark(tr.trace, "habit"); let basis = answer.basis.unwrap_or(crate::basis::Basis::Formula);
        if answer.basis.is_some() {
            resting_on(tr, basis);
        }
        // The sentence after a no (where they are instead) goes beside the plan.
        if let (Some(out), false) = (tr.beside, answer.more.is_empty()) {
            let more = answer.more.into_iter().map(|plan| (plan, basis)).collect();
            out.borrow_mut().get_or_insert_with(Default::default).more = more;
        }
        return Some((answer.plan, None, 2 + slow));
    }
    if let Some(answer) = around {
        resting_on(tr, crate::basis::Basis::World("town")); mark(tr.trace, "town-posted");
        if let (Some(out), Some(m)) = (tr.beside, message.as_ref()) {
            let more = answers::posted::more(&answers::own::Ask { me, asker, now, reg: direct(reg), g }, m);
            if !more.is_empty() {
                out.borrow_mut().get_or_insert_with(Default::default).more = more.into_iter().map(|p| (p, crate::basis::Basis::World("town"))).collect();
            }
        }
        return Some((answer, None, 2 + slow));
    }
    if let Some(answer) = lived {
        if answer.utt.act == Act::Refuse || answers::own::refused(&answer) {
            decided_because(tr, answers::own::refusal_reason(me, asker, g, true));
        }
        resting_on(tr, crate::basis::Basis::SelfModel); mark(tr.trace, "self");
        if let (Some(out), Some(words)) = (tr.beside, named) {
            out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
        }
        return Some((answer, None, 2 + slow));
    }
    if let Some(answer) = family {
        mark(tr.trace, "family");        if let Some(out) = tr.beside { *out.borrow_mut() = Some(answers::families::Beside { source: answer.source, words: answer.words, basis: answer.basis, why: answer.why, ..Default::default() }); }
        return Some((answer.plan, None, 2 + slow));
    }
    // One query over what the resident holds (answers/query.rs): questions about the one asked and about people. With `basis`
    // off the modes `Own` and `People` are as `Legacy`; `Selected` answers only when the query finds something, else the
    // older arms below say the line. A question an older arm decides by character (the name, the home, the kin, another
    // person) stays with that arm: it may refuse, and the query cannot.
    // A name the resident cannot place is not left out of the answer (answers/query/names.rs): "I don't know France.".
    if let Some(m) = message.as_ref().filter(|_| player && tr.basis && !grudge) {
        if let Some(turn) = answers::query::unknown_name(&answers::query::Query { me, asker, now, g, tr }, m, direct(reg)) {
            resting_on(tr, turn.parts[turn.main].basis); mark(tr.trace, "unknown-name");
            return Some((turn.plan().clone(), None, 2 + slow));
        }
    }
    // What lies beyond the town (answers/canon.rs): from the beliefs of the canon only, said as a tale or as held; nobody's
    // character decides it (a belief is not private), and one who holds nothing leaves the line to the ladder.
    if let (Some(m), true) = (message.as_ref(), player && tr.basis && tr.canon && !grudge
        && tr.modes.get(AnswerFamily::Canon) == Mode::Selected
        && reading.is_some_and(|r| answers::canon::asks(r.utt.act, r.utt.content.as_ref())))
    {
        let q = answers::query::Query { me, asker, now, g, tr };
        if let Some(turn) = answers::canon::reply(&q, m, direct(reg), &[]) {
            mark(tr.trace, "canon"); return canon_out(tr, turn, slow);
        }
    }
    // What was done to the one asked: "Did I insult you?", "What happened to you?".
    if let Some(m) = message.as_ref().filter(|_| player && tr.basis && !grudge) {
        let q = answers::query::Query { me, asker, now, g, tr };
        if let Some(turn) = answers::weighed::better(m, direct(reg)).or_else(|| answers::weighed::unknown_doer(g, me, m, direct(reg))).or_else(|| answers::telling::befell(&q, m, direct(reg), &[])).or_else(|| answers::deeds::denied(&q, m, direct(reg))).or_else(|| answers::telling::unseen(&q, m, direct(reg))) {
            mark(tr.trace, "happened"); return canon_out(tr, turn, slow);
        }
    }
    if player && tr.basis && !grudge && message.as_ref().is_some_and(asks_of_life) {
        let q = answers::query::Query { me, asker, now, g, tr };
        if let Some(turn) = answers::selfmodel::life(&q, direct(reg)) {
            mark(tr.trace, "life"); return canon_out(tr, turn, slow);
        }
    }
    let decided = reading.is_some_and(|r| {
        let c = r.utt.content.as_ref();
        c.is_some_and(|c| c.pred == Concept::Name) || answers::own::asks(r.utt.act, c) || answers::people::asks(r.utt.act, c)
    });
    let query_family = message.as_ref().filter(|_| player && tr.basis && !grudge && !decided)
        .and_then(answers::query::family_of).filter(|family| tr.modes.get(*family) == Mode::Selected);
    if let (Some(m), Some(_)) = (message.as_ref(), query_family) {
        let q = answers::query::Query { me, asker, now, g, tr };
        if let Some(turn) = answers::query::answer_early(&q, m, direct(reg)) {
            resting_on(tr, turn.parts[turn.main].basis); mark(tr.trace, "query");
            return Some((turn.plan().clone(), None, 2 + slow));
        }
    }
    let utt = &reading?.utt;
    let c = utt.content.as_ref();
    if matches!(utt.act, Act::AskIf | Act::AskWh(Wh::What)) && offered.is_some() {
        let answer = families::choose(AnswerFamily::Exchange, &tr.modes, tr.family_trace, || {
            if let Some(goods) = c.and_then(answers::buying::for_bid).filter(|_| offered == Some(answers::buying::Offered::Named)) {
                return bid_for(me, &goods, g, now, reg, slow);
            }
            let willing = (w >= 25 || keeper) && !grudge && offered == Some(answers::buying::Offered::Unsaid);
            Some((answers::buying::answer(me, g, now, direct(reg), willing), None, 3 + slow))
        });
        if tr.modes.get(AnswerFamily::Exchange) == Mode::Selected {
            mark(tr.trace, "exchange"); return answer;
        }
    }
    let beside_open = left_unread(heard) || heard.sentences.len() > 1 && heard.sentences.iter().any(|r| matches!(r.utt.act, Act::AskWh(_)));
    let mut arm = Arm { me, asker, ctx, g, now, tr, reading, message: &message, utt, c, reg, slow, w, player, grudge, beside_open };
    if let Some(done) = dealing::work_group(&mut arm) {
        mark(tr.trace, format_args!("work/{:?}", utt.act)); return done;
    }
    if let Some(done) = takeup::takeup_group(&mut arm) {
        mark(tr.trace, format_args!("takeup/{:?}", utt.act)); return done;
    }
    if let Some(done) = manner::manner_group(&mut arm) {
        mark(tr.trace, format_args!("manner/{:?}", utt.act)); return done;
    }
    if let Some(done) = asked::asked_group(&mut arm) {
        mark(tr.trace, format_args!("asked/{:?}", utt.act)); return done;
    }
    if let Some(done) = facts::facts_group(&mut arm) {
        mark(tr.trace, format_args!("facts/{:?}", utt.act)); return done;
    }
    if let Some(done) = dealing::dealing_group(&mut arm) {
        mark(tr.trace, format_args!("dealing/{:?}", utt.act)); return done;
    }
    mark(tr.trace, format_args!("rest/{:?}", utt.act)); rest::rest_group(&mut arm).flatten()
}

/// A turn of the query as the reply: its main part, the others beside it.
/// "I want to eat.": a wish of the speaker to do an act. What the act is done to is not said, and need not be: the wish is
/// whole without it, so the role left open is no gap to ask about.
pub(in crate::reply) fn wish_of_act(c: &Content) -> bool {
    c.agent == Arg::Speaker && c.pred == Concept::Want && c.patient == Arg::Unknown && matches!(c.thing, Arg::Thing { det: lingua::marks::Det::Bare, .. })
}

fn canon_out(tr: &Trade, turn: Turn, slow: u32) -> Out {
    resting_on(tr, turn.parts[turn.main].basis);
    // What is said after the main sentence ("My grandfather saw a dragon.") goes beside the plan.
    if let Some(out) = tr.beside {
        let more: Vec<_> = turn.parts.iter().skip(turn.main + 1).map(|part| (part.said.plan.clone(), part.basis)).collect();
        if !more.is_empty() {
            out.borrow_mut().get_or_insert_with(Default::default).more = more;
        }
    }
    Some((turn.plan().clone(), None, 3 + slow))
}

/// "What will you give me if I kill it?": the pay of the job; goods on a condition are said when it comes.
#[allow(clippy::too_many_arguments)]
fn supposed_asked(tr: &Trade, m: &lingua::mcl::Message, me: PersonId, asker: PersonId, now: GameTime, g: &Ground, reg: Register, slow: u32) -> Option<Out> {
    use lingua::mcl::{legend, Act as MAct, Ent, Modality, Node, NodeId, Op, Role, Tense};
    if !matches!(m.act, MAct::AskWh | MAct::AskIf | MAct::Request) {
        return None;
    }
    let at = |id: NodeId| m.nodes.get(usize::from(id.0));
    let Some(Node::Op { op: Op::If(_), args }) = m.nodes.first() else { return None };
    let [condition, deed] = args.as_slice() else { return None };
    let Some(Node::Ev { concept, roles, .. }) = at(*deed) else { return None };
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| at(*id));
    let by_me = role(Role::Agent) == Some(&Node::En(Ent::Addressee));
    // "What if I don't pay?": unpaid is unsold. Of any other "what would happen" nothing is held, and no news answers it.
    if legend::name_of(*concept) == "Happen" {
        // "What if I take three?" is a count offered, which the trade answers
        if matches!(at(*condition), Some(Node::Ev { concept, .. }) if matches!(legend::name_of(*concept), "Take" | "Buy")) {
            return None;
        }
        let unpaid = matches!(at(*condition), Some(Node::Ev { concept, roles, attrs }) if legend::name_of(*concept) == "Pay" && attrs.negative
            && roles.iter().any(|(r, id)| *r == Role::Agent && at(*id) == Some(&Node::En(Ent::Speaker))));
        let said = if unpaid {
            crate::answers::Said::said(Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(Np::Dummy)
                .verb_group(Some(Tense::Future), None, Modality::None).no().register(direct(reg)))
        } else {
            answers::nonanswer::not_known(None, reg)
        };
        resting_on(tr, crate::basis::Basis::SelfModel);
        return Some(Some((said, None, 2 + slow)));
    }
    // "What would you do if the boar came?": a beast is met as the resident dares.
    if legend::name_of(*concept) == "Do" && by_me && role(Role::Theme) == Some(&Node::En(Ent::Asked)) {
        let beast = legend::concept("Animal").is_some_and(|animal| matches!(at(*condition), Some(Node::Ev { roles, .. })
            if roles.iter().any(|(_, id)| matches!(at(*id), Some(Node::En(Ent::Desc { concept, .. })) if lingua::mcl::dict::is_a(*concept, animal)))));
        if !beast {
            return None;
        }
        let bold = g.sim.world().people.get(me.index()).is_some_and(|p| p.character.risk >= crate::slight::BOLD_RISK);
        let say = Say::new(Act::Assert, Concept::Fight).agent(Np::Speaker).verb_group(Some(Tense::Future), None, Modality::None);
        let said = crate::answers::Said::said(if bold { say } else { say.no() }.register(direct(reg)));
        resting_on(tr, crate::basis::Basis::SelfModel);
        return Some(Some((said, None, 2 + slow)));
    }
    if matches!(legend::name_of(*concept), "Tell" | "Aid") && by_me {
        // "... would you tell me?": a condition binds nobody.
        let words = lingua::response::Response::WhenItComes;
        let said = words.plan(reg);
        if let Some(out) = tr.beside {
            out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
        }
        resting_on(tr, crate::basis::Basis::Formula);
        return Some(Some((said, None, 2 + slow)));
    }
    if !matches!(legend::name_of(*concept), "Give" | "Bring" | "Pay" | "Sell") || !by_me {
        return None;
    }
    if role(Role::Theme) == Some(&Node::En(Ent::Asked)) {
        if !matches!(at(*condition), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Kill") {
            return None;
        }
        let ask = answers::news::Ask { me, asker, now, reg: direct(reg), g, mentioned: &[] };
        let posted = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
        let said = answers::news::pay_asked(&ask).or_else(|| answers::takeup::posted_pay(&posted)).or_else(|| answers::news::beast_killed(&ask)).unwrap_or_else(|| {
            // No request for the deed is open: there is no job that pays for it.
            let words = lingua::response::Response::NoJobs;
            let said = words.plan(reg);
            if let Some(out) = tr.beside {
                out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
            }
            said
        });
        resting_on(tr, crate::basis::Basis::World("requests"));
        return Some(Some((said, None, 2 + slow)));
    }
    // "If I bring you wood, will you give me bread?": answered from the price of both.
    if let Some(mut turn) = answers::weighed::deal(g, me, m, direct(reg)) {
        let mut parts = std::mem::take(&mut turn.parts).into_iter();
        let first = parts.next()?;
        if let Some(out) = tr.beside {
            out.borrow_mut().get_or_insert_with(Default::default).more = parts.map(|p| (p.said.plan, p.basis)).collect();
        }
        resting_on(tr, first.basis);
        return Some(Some((first.said.plan, None, 2 + slow)));
    }
    let words = lingua::response::Response::WhenItComes;
    let said = words.plan(reg);
    if let Some(out) = tr.beside {
        out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
    }
    Some(Some((said, None, 2 + slow)))
}

/// "Tell me about yourself.": what is the one asked like.
fn asks_of_life(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return false };
    let is = |role: Role, ent: Ent| roles.iter().any(|(r, id)| *r == role && m.nodes.get(usize::from(id.0)) == Some(&Node::En(ent.clone())));
    m.act == MAct::AskWh && legend::name_of(*concept) == "Be" && is(Role::Theme, Ent::Asked) && is(Role::Quality, Ent::Addressee)
}
