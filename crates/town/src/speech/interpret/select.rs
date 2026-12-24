//! Choosing among the readings of a whole turn: questions are bound one by one and the clear lead wins. Split out of the reader (card D08).

use super::*;

/// Whether one construction read the whole line, sure of it and with nothing left over or left unsaid ("whether it is open"):
/// its message goes with the reading.
fn read_whole(a: &Analysis) -> bool {
    let sure = |r: &lingua::speech_plan::Reading| r.confidence >= 80 && r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref())
        .is_some_and(|m| !m.nodes.contains(&lingua::mcl::Node::En(lingua::mcl::Ent::Unknown)));
    matches!(a.readings.as_slice(), [r] if sure(r)) && a.unknown.is_empty() && a.class_only.is_empty() && a.unsupported.is_none()
}

impl Chat {
    pub(super) fn select_turn(&self, listener: PersonId, u: &Utter, text: &str, cx: &LanguageContext, graph: &lingua::plan::TurnReadings, base: Analysis,
        question: Option<&Clarification>, addressed: bool, profile: Profile, g: &Ground, now: GameTime) -> Choice {
        if question.is_none() {
            if let Some(choice) = purchase_inquiry(graph, text, profile) { return choice; }
        }
        if let Some(analysis) = self.tongue().truth_question(graph, text) {
            let dialogue = if readable(&analysis, profile) && analysis.readings.iter().any(|r| r.utt.act == Act::AskIf) {
                Dialogue::Truth
            } else {
                Dialogue::Unclear
            };
            return Choice { analysis, reading: Reading { dialogue, reader: Some("turn"),
                before: Before { information_only: true, ..Before::default() }, ..Reading::default() }, trace: None };
        }
        // The port's standing on the whole line, from the one rule `TurnReadings::standing` (plan/turn.rs). `base` keeps
        // only repair hints on a refusal, so the refusal is read from the turns, not from `base`.
        let refused = graph.standing() == lingua::plan::Standing::Refused;
        // A line of several sentences each read by itself is answered as its parts, not asked about as one coordination that
        // cannot be resolved ("Do you have bread? How much is it?": the second names a thing only the first gives).
        // So is a line one construction of the package read whole ("I wonder whether the shop is still open.").
        let stands = base.sentences.len() > 1 || read_whole(&base);
        let mut base = Some(base);
        let mut single = |line: &str, pending, site, projected, form: Option<&(String, Form)>| {
            self.interpret_one(listener, u, line, cx, pending, addressed, profile, g, now, site, projected, form, if line == text { base.take() } else { None }, refused)
        };
        // The form of a line of goods, place or work read from the move's message, when the route is on: the same
        // handlers as the form of the English construction, reached by the roles of the message (`lift.rs`).
        if lift::message_route() && !refused {
            if let Some(form) = lift::form_of_turn(graph) {
                return single(text, question, None, None, Some(&form));
            }
        }
        if let Some(projected) = self.tongue().direct_question(text, &lingua::mcl::Context::default()) {
            return single(text, question, None, Some(projected.analysis), projected.form.as_ref());
        }
        // A line the port refused outright (a gap, nothing read, nothing English behind it) is not read again by the
        // English composition reader: its refusal stands. A line it only could not state as a typed meaning is no refusal.
        let turns = if refused { Vec::new() } else { self.tongue().turns(text) };
        let Some(best) = turns.first() else {
            return single(text, question, None, None, None);
        };
        let unclear = || Choice {
            analysis: lingua::voice::fragment(),
            reading: Reading { dialogue: Dialogue::Unclear, reader: Some("composition"), ..Reading::default() },
            trace: self.lab.is_some().then(|| format!("unresolved {}", best.name())),
        };
        let preferred = || turns.iter().take_while(|turn| turn.rank() == best.rank());
        if preferred().any(lingua::turn_parts::Turn::is_incomplete) {
            return if stands { single(text, question, None, None, None) } else { unclear() };
        }
        let eligible = preferred()
            .filter_map(|turn| self.bind_questions(turn, listener, profile, g, |q, site| {
                let local_question = match (q.form.as_ref(), site.and_then(Anchor::site)) {
                    (Some((_, Form::SiteHours(when))), Some(place)) =>
                        Some(self.tongue().move_work(dialogue::Work::Hours { place: Some(place), when: *when })),
                    (Some((_, Form::Route { query, destination: None })), Some(place))
                        if *query != Route::Continue => Some(self.tongue().move_route(*query, place)),
                    _ => None,
                };
                let completion = q.completion(text)?;
                let surface = if local_question.is_some() { text.get(q.span.0..q.span.1)? } else { q.surface(text)? };
                let mut choice = single(surface, None, site, local_question.or_else(|| q.analysis()), q.form.as_ref());
                choice.reading.completed = Some(completion.to_owned());
                Some(choice)
            })).collect();
        match select_questions(eligible) {
            Some(choice) => choice,
            None if stands => single(text, question, None, None, None),
            None => unclear(),
        }
    }

    pub(super) fn bind_questions(
        &self,
        turn: &lingua::turn_parts::Turn,
        listener: PersonId,
        profile: Profile,
        g: &Ground,
        mut bind: impl FnMut(&lingua::turn_parts::Question, Option<Anchor>) -> Option<Choice>,
    ) -> Option<Choice> {
        if let Some(name) = &turn.listener {
            if !g.name(listener).is_some_and(|s| s.eq_ignore_ascii_case(name)
                || s.split_whitespace().next().is_some_and(|n| n.eq_ignore_ascii_case(name))) {
                return None;
            }
        }
        let mut choices = Vec::new();
        let mut site = None;
        // The leaves: a child that is itself a composition is bound by its own children, in the place it stands.
        for q in turn.leaves() {
            let part = bind(q, site)?;
            let a = &part.analysis;
            // An informational wrapper cannot promote an embedded offer,
            // declaration or acceptance to an independent instruction.
            if !readable(a, profile) || !a.unknown.is_empty() || !a.class_only.is_empty()
                || !a.missing.is_empty() || a.ambiguous_ref || a.unsupported.is_some() || a.seq.tie().is_some()
                || part.reading.gap.is_some() || part.reading.dialogue == Dialogue::Unclear
                || !matches!(a.sentences.as_slice(), [r] if r.confidence >= 50 &&
                    matches!(r.utt.act, Act::AskWh(_) | Act::AskIf | Act::Request)) {
                return None;
            }
            site = match part.reading.dialogue {
                Dialogue::Route { destination, query } => Some(Anchor::Place { destination, query, id: None }),
                Dialogue::Site { id, kind, query } => Some(Anchor::Place { destination: kind, query, id: Some(id) }),
                Dialogue::Work(work, id) if work.site().is_some() => Some(Anchor::Work(work, id)),
                _ => None,
            };
            choices.push(part);
        }
        let mut last = choices.pop()?;
        last.reading.before.attention = last.reading.level.unwrap_or(0);
        for first in &choices {
            last.reading.independent &= first.reading.independent;
            last.reading.before.attention = last.reading.before.attention.min(first.reading.level.unwrap_or(0));
        }
        choices.retain(|first| !same_answer_issue(first, &last));
        choices.dedup_by(|a, b| same_answer_issue(a, b));
        let mut earlier = choices.into_iter();
        let first = earlier.next();
        if let Some(trace) = &mut last.trace {
            last.reading.before.composition = Some(turn.name().to_owned());
            last.reading.before.spans = turn.leaves().into_iter().map(|question| question.span).collect();
            let first = first.as_ref().and_then(|c| message(&c.analysis))
                .map_or_else(String::new, |m| format!(", earlier {}", m.spell()));
            *trace = format!("{}{first}, final {trace}", turn.name());
        }
        last.reading.before.greet = turn.greeting;
        last.reading.reader = Some("composition");
        last.reading.before.denies = turn.denies;
        last.reading.before.information_only = turn.leaves().len() > 1 || turn.is_embedded();
        if let Some(first) = first {
            last.reading.before.question = Some(Box::new((first.analysis, first.reading.dialogue)));
        }
        last.reading.before.extra_questions = earlier.map(|c| (c.analysis, c.reading.dialogue)).collect();
        Some(last)
    }
}

pub(super) fn same_answer_issue(a: &Choice, b: &Choice) -> bool {
    let meaning = |choice: &Choice| {
        let reading = choice.analysis.readings.first()?;
        let (meaning, lost) = crate::speech::default_tongue().heard(reading);
        (lost.0.is_empty() && matches!(meaning.act, lingua::mcl::Act::AskIf | lingua::mcl::Act::AskWh))
            .then(|| meaning.canonical())
    };
    a.reading.dialogue == b.reading.dialogue && meaning(a).is_some_and(|first| Some(first) == meaning(b))
}

fn question_meaning(analysis: &Analysis) -> Option<(lingua::mcl::Message, Option<lingua::speech_plan::Utterance>)> {
    let reading = analysis.readings.first()?;
    let (meaning, lost) = crate::speech::default_tongue().heard(reading);
    Some((meaning.canonical(), (!lost.0.is_empty()).then(|| reading.utt.clone())))
}

pub(super) fn same_questions(a: &Choice, b: &Choice) -> bool {
    let meaning = |choice: &Choice| {
        let earlier = choice.reading.before.question.as_deref().map(|(analysis, dialogue)| {
            (question_meaning(analysis), *dialogue)
        });
        (question_meaning(&choice.analysis), choice.reading.dialogue, earlier,
            choice.reading.before.extra_questions.iter().map(|(analysis, dialogue)| (question_meaning(analysis), *dialogue)).collect::<Vec<_>>(),
            choice.reading.before.greet, choice.reading.before.information_only)
    };
    meaning(a) == meaning(b)
}

pub(super) fn select_questions(mut choices: Vec<Choice>) -> Option<Choice> {
    // Comparable alternatives require a clear lead after the grammar has ranked them.
    const ATTENTION_MARGIN: u8 = 8;
    let level = |choice: &Choice| choice.reading.before.attention;
    choices.sort_by_key(|choice| std::cmp::Reverse(level(choice)));
    let mut choices = choices.into_iter();
    let first = choices.next()?;
    let tied = choices.take_while(|choice| level(&first) - level(choice) < ATTENTION_MARGIN)
        .any(|choice| !same_questions(&first, &choice));
    (!tied).then_some(first)
}
