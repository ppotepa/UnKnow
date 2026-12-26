//! The speech of a session: a line said to someone, the time played on until the reply, and what the line did.
//! What the lab fixes and the game does not: a typed line goes to the person cast (only `/open` says it to nobody);
//! the visitor is put on their tile before each line, so distance, walls and walking off do not count;
//! it starts at 10:00 and the clock runs only for a reply or `/wait`;
//! residents name anyone, known to the player or not; no attention is set; the visitor's purse and goods are the
//! lab's, not the player's; no offers of the game, no `set_player`, no typed trade route; the leader has no head start.

use kernel::{GameTime, Hash64, PersonId};
use town::handle::Stand;
use town::speech::{DeedOutcome, Kept, Reach, Utter, Volume};
use town::Ctx;

use super::names::{clock_text, first_name};
use super::replay::{obligations, Counterparty, Possessions, ReplayEvidence, RowText};
use super::{Event, Session};
use crate::dialogs::play::{self, PATIENCE};
use crate::dialogs::scenario::{self, Wait};
use crate::Tally;

impl Session {
    /// Says a line to `target` and plays the time on until the reply is in or the patience is out.
    pub(super) fn say_line(&mut self, text: &str, target: PersonId, volume: Volume, out: &mut Vec<Event>) {
        self.restand();
        let from = play::stand_of(&self.town, self.who, self.visitor);
        if !self.say_from(self.visitor, from, text, Some(target), target, volume, out).0 {
            out.push(Event::Info("no reply".into()));
        }
    }

    /// A line said to nobody in particular, as the game sends a plain typed line: whoever the town picks answers.
    /// `/why` shows what the person spoken with made of it.
    pub(super) fn say_open(&mut self, text: &str, out: &mut Vec<Event>) {
        self.restand();
        let from = play::stand_of(&self.town, self.who, self.visitor);
        let before = out.len();
        self.say_from(self.visitor, from, text, None, self.who, Volume::Say, out);
        if !out[before..].iter().any(|e| matches!(e, Event::Say { .. })) {
            out.push(Event::Info("no reply".into()));
        }
    }

    /// Says `text` from `speaker`, standing at `from`, to `target`; plays the time on until the reply is in or
    /// the patience is out, and records what the line did for `/why`. Returns whether `target` answered the
    /// visitor, and what `target` made of the line (`stored`, `refused: REASON` or `not taken in`), taken right
    /// after the line is said: the town clears that list on later ticks.
    pub(super) fn say_from(&mut self, speaker: PersonId, from: Stand, text: &str, to: Option<PersonId>, target: PersonId, volume: Volume, out: &mut Vec<Event>) -> (bool, String) {
        let before = Possessions::of(self);
        let seller = Counterparty::of(self, target);
        let commitments = obligations(self);
        self.town.life.take_deed_trace();
        let id = self.town.life.next_line_id();
        let u = Utter { id, speaker, from, text: text.to_string(), volume, to };
        // The lab has no board and no shift: the list holds the offers made in talk.
        let offers = town::opportunity::listed(&self.town.sim, &self.town.soc, &self.town.board, &self.town.life, kernel::CityId::default(), &[], &[], speaker);
        self.town.life.show_offers(offers);
        let deliveries = {
            let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
            self.town.life.say(u, &mut cx)
        };
        self.last_heard = Some(deliveries.iter().filter(|d| d.reach != Reach::OutOfRange).map(|d| (d.listener, d.reach)).collect());
        let traces = self.town.life.take_lab();
        let trace = traces.iter().find(|r| r.listener == target && r.line == id);
        let view = trace.map(|r| play::read_view(&r.analysis, &r.text));
        let chosen = trace.and_then(|r| r.analysis.readings.first())
            .map(|r| lingua::english::speech::heard(r).0);
        let read = view.as_ref().map_or("none".to_string(), |v| format!("{:?}, confidence {}", v.act, v.conf));
        let unknown = view.map_or(Vec::new(), |v| v.unknown_words);
        let kept = match self.town.life.chat().kept_of(target) {
            None => "not taken in".to_string(),
            Some(Kept::Stored(_)) => "stored".to_string(),
            Some(Kept::Refused(reason)) => format!("refused: {reason}"),
        };
        self.reply_mcl = None;
        self.worded.clear();
        self.reply_parts.clear();
        let until = self.now() + PATIENCE;
        let mut noted = None;
        let answered = self.flow_noting(until, true, target, Some(id), out, &mut noted);
        let (kind, delivered_basis, heard_answers) = noted.map_or((None, None, Vec::new()), |(kind, basis, heard)| (Some(kind), Some(basis), heard));
        let family_traces = self.town.life.take_family_trace();
        let mut stages = self.town.life.take_trace_for(id, target, speaker);
        let binding = self.town.life.take_binding_for(id, target, speaker);
        let (arm, gate) = arm_and_gate(stages.as_mut(), kind.is_some(), delivered_basis, family_traces.iter()
            .find(|r| r.trigger == id && r.listener == target));
        let family_trace = family_traces.iter().find(|r| r.trigger == id && r.listener == target);
        let visitor = before.zip(Possessions::of(self)).map(|(before, after)| before.change(after));
        let counterparty = seller.zip(Counterparty::of(self, target)).map(|(before, after)| before.change(after));
        let change = visitor.as_ref().map_or_else(|| "unobserved".into(), Possessions::describe);
        let counterpart = counterparty.as_ref().map_or_else(|| "unobserved".into(), Counterparty::describe);
        let current = obligations(self);
        let obligation_delta = std::array::from_fn(|i| i64::from(current[i]) - i64::from(commitments[i]));
        let changes: Vec<_> = ["loan", "returned", "overdue", "promise", "kept", "broken"].into_iter()
            .zip(obligation_delta).filter(|(_, delta)| *delta != 0)
            .map(|(label, delta)| format!("{label} {delta:+}")).collect();
        let (thread, listening, focus) = self.attention(target);
        let open_question = self.town.life.chat().has_open_question(target, speaker);
        let delivered: Vec<_> = std::mem::take(&mut self.reply_parts).into_iter()
            .filter(|(trigger, _, _)| *trigger == id)
            .map(|(_, index, meaning)| (index, meaning))
            .collect();
        let delivered_text: Vec<_> = delivered.iter()
            .map(|(index, meaning)| format!("{id}:{index} {}", meaning.spell())).collect();
        let deeds: Vec<_> = self.town.life.take_deed_trace().into_iter()
            .filter(|d| d.trigger == id && d.actor == target && d.addressee == speaker)
            .map(|d| (d.deed, d.outcome)).collect();
        let volume_id = match volume { Volume::Whisper => 0, Volume::Say => 1, Volume::Call => 2 };
        let input = Hash64::new().u32(speaker.0).u32(to.map_or(u32::MAX, |p| p.0)).u32(target.0).u8(volume_id).bytes(text.as_bytes()).finish();
        let obligations = if changes.is_empty() { "none".into() } else { changes.join(", ") };
        let reply = self.reply_mcl.take();
        let worded: Vec<_> = self.worded.drain(..).filter(|(trigger, _, _)| *trigger == id).collect();
        let deed_text = if deeds.is_empty() { "none".into() } else {
            deeds.iter().map(|(deed, outcome)| {
                let word = match outcome {
                    DeedOutcome::Queued => "queued",
                    DeedOutcome::Applied => "applied",
                    DeedOutcome::Rejected => "rejected",
                    DeedOutcome::Suppressed => "suppressed",
                };
                format!("{word} {}", describe_deed(deed))
            })
                .collect::<Vec<_>>().join(" | ")
        };
        // The row of the line (`/row`): the family that gave the answer, and what it rests on, as the trace shows them.
        let family = family_trace.and_then(|r| r.outcomes.iter().find_map(|o| {
            let (name, state) = o.fields();
            (state == "answered").then_some(name)
        }));
        let basis = stages.as_ref()
            .and_then(|t| t.stages.iter().find(|(name, _)| *name == "source"))
            .and_then(|(_, value)| value.strip_prefix("basis="))
            .and_then(|value| value.split_whitespace().next());
        let said_text = worded.iter().map(|(_, text, _)| text.as_str()).collect::<Vec<_>>().join(" | ");
        let row = RowText(crate::chatlab::inspect::row_of(text, trace, family, basis, &said_text));
        self.evidence = Some(ReplayEvidence {
            input, chosen: chosen.clone(), earlier: trace.and_then(|trace| trace.earlier.clone()),
            reply: reply.clone(), delivered, deeds,
            visitor, counterparty, obligations: obligation_delta, row,
        });
        self.why = Some(vec![
            ("read".into(), read),
            ("heard_text".into(), trace.map_or_else(|| "unobserved".into(), |r| r.text.clone())),
            ("reader".into(), trace.map_or("unobserved", |r| r.reader).into()),
            ("chosen".into(), chosen.as_ref().map_or_else(|| "none".into(), |meaning| meaning.spell())),
            ("choice".into(), trace.and_then(|r| r.choice.clone()).unwrap_or_else(|| "none".into())),
            ("choice_schema".into(), "1".into()),
            ("turn_graph".into(), trace.and_then(|r| r.graph.clone()).unwrap_or_else(|| "none".into())),
            ("composition".into(), trace.and_then(|r| r.composition.clone()).unwrap_or_else(|| "none".into())),
            ("child_spans".into(), trace.filter(|r| !r.child_spans.is_empty()).map_or_else(
                || "none".into(),
                |r| r.child_spans.iter().map(|(start, end)| format!("{start}..{end}")).collect::<Vec<_>>().join(","),
            )),
            ("turns".into(), trace.and_then(|r| r.observed.as_ref()).map_or_else(
                || "none".into(), |o| format!("{}: {}", o.verdict.name(), o.moves.join(" // ")))),
            ("families".into(), match family_trace {
                None => "unobserved".into(),
                Some(r) if r.outcomes.is_empty() => gate.split(',').find_map(|g| g.strip_prefix("families:"))
                    .map_or_else(|| "not-asked".into(), |why| format!("not-asked:{why}")),
                Some(r) => r.outcomes.iter().map(|outcome| {
                    let (family, state) = outcome.fields();
                    format!("{family}={state}")
                }).collect::<Vec<_>>().join(","),
            }),
            ("earlier".into(), trace.and_then(|r| r.earlier.as_ref()).map_or_else(|| "none".into(), |m| m.spell())),
            ("unknown".into(), if unknown.is_empty() { "none".to_string() } else { unknown.join(", ") }),
            ("verdict".into(), crate::chatlab::inspect::verdict_text(text)),
            ("kept".into(), kept.clone()),
            ("reply".into(), reply.as_ref().map_or_else(|| "none".into(), |meaning| meaning.spell())),
            ("kind".into(), kind.map_or("none", town::trace::ReplyKind::word).into()),
            ("decision_meaning".into(), if worded.is_empty() { "unobserved".into() } else {
                worded.iter().map(|(_, _, meaning)| meaning.spell()).collect::<Vec<_>>().join(" | ")
            }),
            ("worded_text".into(), if worded.is_empty() { "unobserved".into() } else {
                worded.iter().map(|(_, text, _)| text.as_str()).collect::<Vec<_>>().join(" | ")
            }),
            ("input_fingerprint".into(), format!("{input:016x}")),
            ("deeds".into(), deed_text),
            ("open_question".into(), if open_question { "open" } else { "none" }.into()),
            ("delivered_parts".into(), if delivered_text.is_empty() { "none".into() } else { delivered_text.join(" | ") }),
            ("change".into(), change),
            ("counterpart".into(), counterpart),
            ("obligations".into(), obligations),
            ("thread".into(), thread.into()),
            ("listening".into(), listening),
            ("focus".into(), focus),
        ]);
        // What each stage of the pipeline made of the line (`town::trace`), as `stage.<name>`.
        if let (Some(why), Some(stages)) = (self.why.as_mut(), stages) {
            if let Some(answers) = stages.answers.as_deref() {
                why.push(("answer_sources".into(), answers.lab_text()));
            }
            why.extend(stages.stages.into_iter().map(|(name, value)| (format!("stage.{name}"), value)));
        }
        // The last keys, after the stage keys: the moves of the chosen turn plan, the limit the reader stopped at, then the observer's moves, the interpretation used and the tie count.
        if let Some(why) = self.why.as_mut() {
            // Facts of the observation, as recorded when the line was heard (`why_facts`): the moves count as the
            // listener's only when the observer chose one turn; the cause of a limit is not guessed.
            why.push(("chosen_moves".into(), super::why_facts::chosen_moves(trace)));
            why.push(("limit".into(), super::why_facts::limit(trace).to_string()));
            why.push(("observer_moves".into(), super::why_facts::observer_moves(trace)));
            why.push(("used_moves".into(), super::why_facts::used_moves(trace)));
            why.push(("tied".into(), super::why_facts::tied(trace)));
            why.push(("arm".into(), arm));
            why.push(("gate".into(), gate));
            why.push(("unread".into(), unread_spans(trace)));
            why.push(("trace_key".into(), format!("{id}:{}:{}", target.0, speaker.0)));
            why.push(("read_status".into(), super::why_facts::read_status(trace).into()));
            why.push(("reading_rejections".into(), super::why_facts::read_rejections(trace)));
            why.push(("reading_alternatives".into(), super::why_facts::read_alternatives(trace)));
            why.push(("binding".into(), binding.unwrap_or_else(|| "unobserved".into())));
            why.push(("heard_answers".into(), if heard_answers.is_empty() { "none".into() } else { heard_answers.join(" | ") }));
            why.push(("heard_token_spans".into(), trace.map_or_else(|| "unobserved".into(), |observed| {
                if observed.text.len() > 4096 { return "over-limit".into(); }
                lingua::english::diagnostic_token_spans(&observed.text).into_iter()
                    .map(|(start, end)| format!("{start}..{end}")).collect::<Vec<_>>().join(",")
            })));
        }
        (answered, kept)
    }

    pub(super) fn wait(&mut self, w: Wait, out: &mut Vec<Event>) {
        // The end is worked out once and checked; a refusal is an `Err` event before anything moves, so it is not logged.
        let until = match scenario::wait_end(GameTime(self.now()), &w, self.scene.time) {
            Ok(t) => t.0,
            Err(e) => {
                out.push(Event::Err(format!("/wait: {e}")));
                return;
            }
        };
        let text = match w {
            Wait::Secs(s) => format!("waited {}", play::span_text(s)),
            Wait::NextDay => "waited next day".to_string(),
        };
        self.flow(until, false, self.who, None, out);
        self.town.life.take_deed_trace();
        self.town.life.take_family_trace();
        self.town.life.take_trace();
        self.restand();
        out.push(Event::Info(format!("{text}; now {}", clock_text(self.now(), self.day0))));
    }

    /// Lets game time pass to `until`, a second at a time while a reply waits, a minute at a time otherwise.
    /// Every line the visitor heard becomes a `Say`, in order. True when `target` answered the visitor.
    /// `line` is the line being answered: only a reply to that line counts as its answer (a late reply to an earlier
    /// line is still heard and shown, but is not taken for this one); `None` for no line in particular (`/wait`).
    pub(super) fn flow(&mut self, until: u64, patient: bool, target: PersonId, line: Option<u64>, out: &mut Vec<Event>) -> bool {
        self.flow_noting(until, patient, target, line, out, &mut None)
    }

    /// As `flow`; `noted` takes the kind and the ground of the first reply that answers the line.
    fn flow_noting(&mut self, until: u64, patient: bool, target: PersonId, line: Option<u64>, out: &mut Vec<Event>, noted: &mut Option<NotedReply>) -> bool {
        let mut tally = Tally::default();
        let mut answered = false;
        let mut quiet_since: Option<u64> = None;
        while self.now() < until {
            let chat = self.town.life.chat();
            let waiting = chat.waiting();
            // Said to someone: the time runs only while a reply is due, so that an owed prompt or leave-taking
            // does not come at once ("Well?"); `/wait` lets them come.
            if patient && !chat.replying_any() {
                let since = *quiet_since.get_or_insert(self.now());
                if self.now() >= since + AFTER_REPLY {
                    break;
                }
            }
            let left = until - self.now();
            let step = if waiting || patient { 1 } else { left.min(60) };
            self.town.advance(step as u32, &mut tally).expect("advance without a file");
            let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
            self.town.life.tick(&mut cx);
            for (spoken, heard) in self.town.life.take_speech() {
                let speaker = spoken.utter.speaker;
                let answer = speaker == target && spoken.utter.to == Some(self.visitor) && line.is_none_or(|l| spoken.because == l);
                if patient && answer {
                    self.worded.push((spoken.because, spoken.utter.text.clone(), lingua::english::speech::said(&spoken.plan).0));
                }
                let to_me = heard.iter().find(|d| d.listener == self.visitor && d.reach != Reach::OutOfRange);
                let Some(delivery) = to_me.filter(|_| speaker != self.visitor) else {
                    continue;
                };
                if answer {
                    answered = true;
                    let (_, _, words) = noted.get_or_insert_with(|| {
                        (town::trace::reply_kind(&spoken.plan, spoken.basis), spoken.basis, Vec::new())
                    });
                    words.push(delivery.heard.clone());
                    self.reply_mcl = Some(lingua::english::speech::said(&spoken.plan).0);
                    self.reply_parts.extend(spoken.delivered_parts.into_iter().map(|(index, meaning)| {
                        (spoken.because, index, meaning)
                    }));
                }
                let who = first_name(&self.town.sim.world().people[speaker.index()].name);
                out.push(Event::Say { who, text: delivery.heard.clone() });
            }
        }
        answered
    }
}

/// Game seconds the clock runs on after the last reply is out: a line that follows a reply at once (a parting)
/// is heard before the next line, as in the game. The prompts of an unanswered question are due much later.
const AFTER_REPLY: u64 = 10;

type NotedReply = (town::trace::ReplyKind, town::basis::Basis, Vec<String>);

/// The arm that answered and the gates the line met, for `/why`. A reply made before the decision of the reply module
/// (salvage, a word taught, a repair, a short line) has no stages of it and is named by what it rests on. The `source`
/// stage is written by the decision; an answer taken back after it (`reply/compose.rs`) is added here.
fn arm_and_gate(stages: Option<&mut town::trace::Trace>, replied: bool, basis: Option<town::basis::Basis>,
    families: Option<&town::speech::FamilyTrace>) -> (String, String) {
    use town::basis::Basis;
    let Some(stages) = stages else {
        return ("unobserved".into(), "unobserved".into());
    };
    let gate = stages.gate();
    if !replied {
        return ("none".into(), gate);
    }
    let mut arm = stages.arm();
    if let Some((_, source)) = stages.stages.iter_mut().find(|(name, _)| *name == "source") {
        if basis == Some(Basis::Inferred("uncovered")) {
            arm = format!("uncovered:{arm}");
            source.push_str(" then=uncovered");
        }
    } else {
        arm = match basis {
            Some(Basis::Inferred("partial")) => "salvage",
            Some(Basis::Inferred("last-line")) => "mend",
            _ => "before-respond",
        }.into();
    }
    if let Some(name) = families.and_then(|r| r.outcomes.iter().find_map(|o| {
        let (name, state) = o.fields();
        (state == "answered").then_some(name)
    })) {
        arm = arm.replace("family", &format!("family:{name}"));
    }
    (if arm.is_empty() { "unnamed".into() } else { arm }, gate)
}

/// The parts of the line the reader did not take in: the syntax it does not support and the words it does not know or
/// knows only by their class, each as `from..to "text"`.
fn unread_spans(trace: Option<&town::speech::ReadTrace>) -> String {
    let Some(r) = trace else { return "unobserved".into() };
    let a = &r.analysis;
    let spans: Vec<String> = a.unsupported.iter().map(|s| ("unsupported", *s))
        .chain(a.unknown.iter().map(|s| ("unknown", *s)))
        .chain(a.class_only.iter().map(|s| ("class-only", *s)))
        .map(|(why, (from, to))| format!("{why} {from}..{to} \"{}\"", r.text.get(from..to).unwrap_or("")))
        .collect();
    if spans.is_empty() { "none".into() } else { spans.join(", ") }
}

fn describe_deed(deed: &town::reply::Deed) -> String {
    use town::reply::Deed;
    match deed {
        Deed::Gift { thing, qty } => format!("gift thing={} qty={qty}", thing.0),
        Deed::Sell { thing, qty, coins } => format!("sell thing={} qty={qty} coins={coins}", thing.0),
        Deed::Lend { thing, until_day } => format!("lend thing={} until_day={until_day}", thing.0),
        Deed::Promise { what, due_day } => {
            let plan = lingua::say::Say::of_content(lingua::acts::Act::Promise, what).plan();
            format!("promise due_day={due_day} {}", lingua::english::speech::said(&plan).0.spell())
        }
        Deed::Support(project) => format!("support project={}", project.0),
        Deed::Leave => "leave".into(),
        Deed::TakeUp { id, ask, answer, reward } => format!("take_up request={id} ask={ask} answer={answer:?} reward={reward}"),
        Deed::Accept { id } => format!("accept request={id}"),
        Deed::TakeOffer { id } => format!("take_offer offer={id}"),
        Deed::TakeMeat => "take_meat".into(),
        Deed::Named => "named".into(),
    }
}

#[cfg(test)]
mod tests;
