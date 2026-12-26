//! Reading one line of a turn: the preceding exchange, the kind of line it is, and what the listener attends to. Split out of the reader (card D08).

use super::*;

/// What a line is read against: the conversation as it stood when the line was heard, the listener, and the ground.
#[derive(Clone, Copy)]
pub(super) struct OneTurn<'a> {
    pub(super) chat: &'a Chat,
    pub(super) listener: PersonId,
    pub(super) u: &'a Utter,
    pub(super) cx: &'a LanguageContext,
    pub(super) g: &'a Ground<'a>,
    pub(super) now: GameTime,
    pub(super) addressed: bool,
    pub(super) profile: Profile,
    pub(super) current: Option<&'a Conv>,
    pub(super) preceding: Anchor,
    pub(super) trading: Anchor,
    pub(super) story: Option<&'a story::Story>,
    pub(super) native: bool,
    pub(super) local_site: Option<Anchor>,
    pub(super) exchange: ExchangeView<'a>,
}

impl OneTurn<'_> {
    pub(super) fn attention(&self, a: &Analysis) -> u8 {
        self.chat.player_listening(self.listener, self.u, a, self.addressed, readable(a, self.profile), self.g, self.now)
    }

    /// A past speech event calls for participants even when an older parser gave high confidence to a present request.
    pub(super) fn recall(&self, a: &Analysis) -> bool {
        message(a).as_ref().is_some_and(|m| crate::answers::recall::asks(self.g.sim.world(), self.listener, self.u.speaker, m))
    }

    /// The anchor a candidate may lean on: the preceding one while the reference is still tracked.
    pub(super) fn anchored(&self, a: &Analysis) -> Anchor {
        if self.attention(a) >= TRACK_REFERENCE { self.preceding } else { Anchor::None }
    }
}

impl Chat {
    pub(super) fn interpret_one(&self, listener: PersonId, u: &Utter, text: &str, cx: &LanguageContext,
        question: Option<&Clarification>, addressed: bool, profile: Profile, g: &Ground, now: GameTime, local_site: Option<Anchor>,
        projected: Option<Analysis>, projected_form: Option<&(String, Form)>, base: Option<Analysis>, refused: bool) -> Choice {
        let current = self.conv_of(listener, u.speaker).map(|i| &self.convs[i]).filter(|c| !c.closed);
        let preceding = current.map_or(Anchor::None, |c| c.anchor);
        let story = current.and_then(|c| c.story.as_ref());
        // What a short answer about goods goes back to: the last reply, or what was asked before an aside.
        let trading = current.and_then(|c| super::expect::Suspended::resumes(c.suspended, preceding, now)).unwrap_or(preceding);
        let native = projected.is_some();
        // The port's refusal of the whole line stands for every reader here: the dialogue constructions and the recall
        // reader below are English readings of the same text, and none of them is asked behind a refusal (card L41).
        let refusal = refused && base.is_some() && !native;
        // A request to mend the talk is read by the chart before any ordinary reader (`Reader::repair_request`): "Pardon?" asks to
        // hear the last line again, whole; "I don't follow." asks for the same thing said plainer (`answers::talk::Meta`).
        if let Some(request) = self.tongue().repair_request(text, cx) {
            use lingua::mentions::RepairRequest;
            let analysis = match request {
                RepairRequest::Repeat => self.tongue().move_repeat(),
                RepairRequest::Reword => lingua::voice::fragment(),
            };
            let reading = Reading { reader: Some("repair"), ..Reading::default() };
            return Choice { analysis, reading, trace: None };
        }
        // A question of the families of events is read only where the older reader finds no clear meaning.
        let (base, reader) = if let Some(projected) = projected {
            (projected, "turn")
        } else {
            // The port's refusal of the whole line (`compat::refused`, passed in by `select_turn`): no English reader is
            // asked behind it, the family reader included (card L41). Only a line handed over as `base` can be refused.
            let refused = refused && base.is_some();
            let older = base.unwrap_or_else(|| self.tongue().analyze(text, cx));
            let clear = older.readings.first().is_some_and(|r| r.confidence >= 50) && older.unknown.is_empty()
                && older.class_only.is_empty() && older.missing.is_empty() && older.unsupported.is_none();
            if let Some(family) = (!clear && !refused).then(|| self.tongue().family_question(text)).flatten() {
                (family, "family")
            } else {
                (older, "legacy")
            }
        };
        let proposed = self.lab.is_some().then(|| message(&base).map_or_else(|| "-".into(), |m| m.spell()));
        let exchange = ExchangeView { tongue: self.tongue(), current, cx, listener, speaker: u.speaker, g };
        let turn = OneTurn { chat: self, listener, u, cx, g, now, addressed, profile, current, preceding, trading, story, native, local_site, exchange };
        let attention = |a: &Analysis| turn.attention(a);
        let mut reading = Reading::default();
        let mut source = Source::Direct;
        // What the line itself said, before a form stands in for it.
        let said = message(&base).map(|m| m.act);
        let mut analysis = base;

        // A past speech event calls for participants even when an older
        // parser gave high confidence to a present request on the same noun.
        let recall = |a: &Analysis| turn.recall(a);
        // A form read from the move's message needs no second look at the words of the line.
        let by_message = projected_form.is_some_and(|(name, _)| name == lift::LABEL);
        let personal = !native && !refusal && !by_message && self.tongue().personal_ask(text);
        let paths = if native || refusal || projected_form.is_some() { Vec::new() } else { self.tongue().dialogue_candidates(text) };
        let parsed = projected_form.is_some() || !paths.is_empty();
        let candidate = self.tongue().dialogue_choose(paths);
        let graph_name = proposed.as_ref().and_then(|_| {
            projected_form.map(|(name, _)| name.clone()).or_else(|| candidate.as_ref().map(|c| c.name().to_owned()))
        });
        let form = projected_form.map(|(_, form)| form.clone()).or_else(|| candidate.map(|c| c.form));
        // A short move by meaning, whatever its words ("Deal.", "Fine.", "Here you are."), takes up what the other one last held
        // out: a price that stands is closed on, a telling that stopped goes on. With nothing held out it stays a courtesy.
        let accepts = |r: &lingua::speech_plan::Reading| r.utt.content.is_none() && matches!(r.utt.act, Act::Accept | Act::Refuse);
        let short = (form.is_none() && !parsed && !native && !refusal && analysis.unknown.is_empty() && analysis.sentences.iter().all(accepts))
            .then(|| analysis.readings.first().filter(|r| r.confidence >= 50 && accepts(r)).cloned()).flatten();
        let taken = short.as_ref().filter(|r| r.utt.act == Act::Accept).and_then(|_| match preceding {
            Anchor::Price { .. } => Some(Form::Confirmation(true)),
            // the price waits through a clarification (`quote_stands`)
            Anchor::Words if exchange.focused().is_some() => Some(Form::Confirmation(true)),
            Anchor::News => Some(Form::Continue),
            _ => None,
        });
        if let Some(said) = short.filter(|_| taken.is_none()).and_then(|r| super::taken::taken_up(current, preceding, &r)) {
            analysis = said;
            source = Source::OpenSlot;
        }
        let agrees = taken.is_some();
        let form = taken.or(form);
        let ordered = if form.is_none() && !native && !refusal { super::carried::ordered(&analysis) } else { None };
        let parsed = parsed || agrees || ordered.is_some();
        let form = form.or(ordered);
        let dependent = form.as_ref().is_some_and(Form::needs_context);
        let can_fill_slot = !parsed || matches!(form, Some(Form::Nominal(_) | Form::Where));
        if parsed && form.is_none() {
            source = Source::Competing;
            analysis = lingua::voice::fragment();
            reading.dialogue = Dialogue::Unclear;
        } else if let Some(Form::Memory { event, item }) = form {
            let chosen = (event == Concept::Ask).then(|| self.tongue().implicit_recall(text, cx)).flatten().unwrap_or(analysis);
            if message(&chosen).is_some_and(|m| self.tongue().move_matches_past(&m, event, item)) && recall(&chosen) {
                source = Source::PastEvent;
                analysis = chosen;
            } else {
                source = Source::UnresolvedPastEvent;
                analysis = lingua::voice::fragment();
                reading.dialogue = Dialogue::UnresolvedRecall;
            }
        } else if let Some(candidate) = personal.then(|| self.tongue().implicit_recall(text, cx)).flatten().filter(&recall) {
            source = Source::PastAskForAddressee;
            analysis = candidate;
        } else if let (Some(Form::Topic(item)), Some(c)) = (&form, current.filter(|c| c.follow_topic.is_some())) {
            // Both the direct inventory reading and a continuation can be
            // grammatical. A fresh memory check predicts a change of topic
            // within that question, carrying even its day and participants.
            if let Some(candidate) = substitute(c, *item).filter(|a| !matches!(c.follow_topic, Some((Concept::Ask, _))) || recall(a))
                .filter(|a| attention(a) >= TRACK_REFERENCE) {
                source = Source::PrecedingTopic;
                analysis = candidate;
            } else {
                source = Source::AmbiguousFollowUp;
                analysis = lingua::voice::fragment();
                reading.dialogue = Dialogue::WhichQuestion;
            }
        } else if let Some(form) = form {
            source = Source::Construction;
            (analysis, reading.dialogue) = match form {
                Form::Memory { .. } => unreachable!("checked against event reader above"),
                form @ (Form::Confirmation(_) | Form::Nominal(_) | Form::TakeNamed { .. } | Form::TakeSelected | Form::PriceSelected | Form::GiveCoins(_) | Form::CheckPrice(_)
            | Form::HighPrice | Form::TakeSingle | Form::Counter(_) | Form::TakeCount(_) | Form::QuantityOnly(_) | Form::QuoteAsk(_) | Form::Goods { .. } | Form::Payment(_)
            | Form::LotBid { .. } | Form::BringLot | Form::CanPayLater(_) | Form::Decline { .. } | Form::Topic(_)) =>
                turn.goods_form(form, analysis, &mut source, &mut reading),
                form @ (Form::Residence(_) | Form::Work(_) | Form::NamedWork { .. } | Form::SiteOwner | Form::SiteHours(_) | Form::Route { .. } | Form::Where) =>
                turn.place_form(form, analysis, &mut source),
                form @ (Form::Acquaintance { .. } | Form::Held(_) | Form::Notice(_) | Form::DayAccount { .. } | Form::Continue | Form::Story(_)
            | Form::ReportAnswer | Form::Repeat) =>
                turn.history_form(form, analysis, &mut source),
                form @ (Form::Roles { .. } | Form::Why | Form::Challenge { .. } | Form::WhyTrade(_) | Form::All | Form::Rephrase) =>
                turn.topic_form(form, analysis, &mut source),
                form @ (Form::Detail(_) | Form::Alias(_) | Form::Courtesy(_) | Form::Meal(_) | Form::SleepTonight | Form::Closeness { .. } | Form::Waiting { .. }
            | Form::Withdraw | Form::DisputeMatter { .. } | Form::WhyLeft | Form::Way { .. } | Form::Wares | Form::Knowledge(_) | Form::Condition { .. }
            | Form::Daypart(_) | Form::Origin | Form::TradeRole(_) | Form::Kin(_) | Form::Personal(_) | Form::LocalSeller { .. } | Form::Trade { .. } | Form::TaskOutcome { .. }) =>
                turn.further_form(form, analysis, &mut reading),
            };
        } else if personal && !recall(&analysis) {
            // A named third person, unresolved topic or unsupported time is
            // never a default licence to ask the current listener about stock.
            source = Source::UnresolvedSpeechEvent;
            analysis = lingua::voice::fragment();
            reading.dialogue = Dialogue::UnresolvedRecall;
        }
        if !native && source == Source::Direct && can_fill_slot {
            if let Some((line, joined)) = question.and_then(|q| self.tongue().complete(&q.original, &q.trouble, text, cx)) {
                source = Source::OpenSlot;
                analysis = joined;
                if let Some(Form::Route { query, destination: Some(destination) }) = self.tongue().form_of(&line) {
                    analysis = self.tongue().move_route(query, destination);
                    reading.dialogue = Dialogue::Route { destination, query };
                }
                reading.completed = Some(line);
            }
        }
        if reading.dialogue == Dialogue::Ordinary {
            if let Some(id) = turn.anchored(&analysis).site_id() {
                super::place::bind_open_place(&mut analysis, id);
            }
        }
        if let Anchor::NoStock { item, .. } = preceding {
            if let Some(whole) = super::carried::who_sells(item, &analysis) {
                analysis = whole;
                reading.dialogue = Dialogue::Ordinary;
            }
        }
        // "Too much.", "Ok fine." after a price that was not given: there is one thing in the talk and no price to
        // take or to better, so the word is acknowledged and no item is asked.
        if matches!(preceding, Anchor::NoStock { .. }) && reading.dialogue == Dialogue::WhichItem
            && matches!(said, Some(lingua::mcl::Act::Refuse | lingua::mcl::Act::Accept)) {
            reading.dialogue = Dialogue::Withdraw;
        }
        // "I'll take it." after the same: the ware is the one named, and it is not to be had.
        if let Anchor::NoStock { item, .. } = preceding {
            if reading.dialogue == Dialogue::WhichItem && said == Some(lingua::mcl::Act::Promise) {
                analysis = self.tongue().move_goods(lingua::asked::Goods::Take { pair: false }, item, None, None);
                reading.dialogue = Dialogue::Ordinary;
            }
        }
        // What the line left open on purpose is settled here as open: nothing said before may fill it,
        // and it is no gap to ask about.
        if reading.dialogue == Dialogue::Ordinary {
            let unread = !analysis.unknown.is_empty() || !analysis.class_only.is_empty();
            let bound = match analysis.sentences.as_slice() {
                [_] if message(&analysis).and_then(|m| crate::answers::projection::purchase(&m, unread))
                    .is_some_and(|p| p.theme == crate::answers::projection::Theme::Open) => Some(Dialogue::AskedToBuy),
                [r] if !unread => r.utt.content.as_ref().and_then(|c| {
                    use crate::answers::place::{sought, Ask, Sought};
                    let a = Ask { me: listener, asker: u.speaker, now, reg: Register::Plain, g };
                    sought(&a, r.utt.act, c).map(|found| match found {
                        Sought::Place { id, kind, query } => Dialogue::Site { id: id.0, kind, query },
                        Sought::Unsettled => Dialogue::WhichPlace,
                    })
                }),
                _ => None,
            };
            // "Where is the inn?" however it was opened: the way there, not the name of the place.
            let bound = bound.or_else(|| match analysis.sentences.as_slice() {
                [r] if !unread && r.utt.act == Act::AskWh(lingua::acts::Wh::Where) => r.utt.content.as_ref()
                    .filter(|c| c.pred == Concept::Be && !c.neg && c.owner == Arg::None)
                    .and_then(|c| [&c.agent, &c.thing].into_iter().find_map(|x| match x {
                        Arg::Thing { concept, .. } if crate::answers::place::is_place_kind(*concept) => Some(*concept),
                        _ => None,
                    }))
                    .map(|destination| Dialogue::Route { destination, query: lingua::asked::Route::Location }),
                _ => None,
            });
            if let Some(bound) = bound {
                analysis.missing.clear();
                reading.dialogue = bound;
            }
        }
        // "he" or "she" with nobody to stand for, or with two who fit, stays open: who is meant is asked.
        if reading.dialogue == Dialogue::Ordinary && !native {
            let open = analysis.readings.first().and_then(|r| r.utt.content.as_ref())
                .is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner].into_iter().any(|x| matches!(x, lingua::say::Arg::Third(0 | 1))));
            if open {
                reading.dialogue = Dialogue::WhichPeople;
            }
        }
        let meaning = message(&analysis);
        if reading.dialogue == Dialogue::Ordinary {
            if let Some(day) = meaning.as_ref().and_then(crate::answers::day::request) {
                reading.dialogue = Dialogue::DayAccount(day.resolve(now));
            }
        }
        // A today or a yesterday the listener holds nothing of is no failed recall: its own day answers, by the routine it keeps.
        if let Dialogue::DayAccount(Some(day)) = reading.dialogue {
            let ask = crate::answers::own::Ask { me: listener, asker: u.speaker, now, reg: Register::Plain, g };
            if self.organic.memory && day + 1 >= now.day() && crate::answers::day::account_with_sources(&ask, &self.memory, day).is_empty() {
                reading.dialogue = Dialogue::Ordinary;
            }
        }
        if (!self.organic.memory && personal) || meaning.as_ref().is_some_and(|m| {
            crate::answers::recall::past_deal(m) && !(self.organic.memory && crate::answers::recall::of_others(m)) && (!self.organic.memory ||
                !crate::answers::recall::asks(g.sim.world(), listener, u.speaker, m))
        }) {
            reading.dialogue = Dialogue::UnresolvedRecall;
        }
        if !native && source == Source::Direct && reading.dialogue == Dialogue::Ordinary && reading.completed.is_none() && !recall(&analysis) {
            reading.gap = self.tongue().trouble(text, &analysis);
            if let Some(Trouble { kind: Gap::Unknown { span, .. }, .. }) = &reading.gap {
                if let Some(detail) = self.tongue().dialogue_suggest(text, *span) {
                    source = Source::PredictedWord;
                    reading.gap = None;
                    reading.dialogue = Dialogue::CheckWord(detail);
                    analysis = lingua::voice::fragment();
                }
            }
        }
        let level = attention(&analysis);
        reading.independent = !dependent && reading.gap.is_none() && level >= TRACK_REFERENCE &&
            matches!(analysis.sentences.as_slice(), [r] if matches!(r.utt.act, Act::AskWh(_) | Act::AskIf)
                && r.utt.content.is_some());
        reading.level = Some(level);
        let trace = proposed.map(|old| {
            let last = current.and_then(|c| c.exchange.as_ref()).map(|e| e.question);
            let graph = graph_name.as_deref().unwrap_or("-");
            let source = source.label();
            format!("{source}, {:?}, graph {graph}, anchor {preceding:?}, attention {level}, gap {:?}, prior question {last:?}, base {old}", reading.dialogue, reading.gap)
        });
        reading.graph = graph_name;
        reading.reader = Some(reader);
        Choice { analysis, reading, trace }
    }
}
