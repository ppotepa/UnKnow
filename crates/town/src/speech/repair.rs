//! Reading a line before it is planned: the step of `learning` (a definition, a taught fragment, a guess), a fragment
//! that answers a question the resident asked, and the repair of a line that cannot be acted on. Split out of
//! `Chat::speak` (card D06).

use super::*;

/// What the repair of an unreadable line came to.
pub(super) struct RepairRead {
    /// The question that asks about the trouble, if one is to be asked.
    pub repair: Option<lingua::plan::ClarificationWords>,
    /// The word was asked about already today: a short line instead.
    pub hush: bool,
    /// The open slot of a line cut short, kept for the reply to complete.
    pub gap: Option<Trouble>,
    /// A line cut short whose trouble is less sure: its question waits for a reply that would be a bare "what".
    pub vague: Option<(String, Trouble)>,
    /// The question about a word of a line that was read whole: the reply of last resort, said only when nothing else of the
    /// line was answered (`WordAsk`).
    pub word: Option<WordAsk>,
    /// A word the reader holds no meaning for is one the language writes, and was not asked about: a reply that would be a
    /// bare "what?" is an honest one instead (`honest`).
    pub written: bool,
}

/// The question about one word, kept for the end of the turn: it is asked, and counted for the day, only when the reply has
/// nothing else to say.
pub(super) struct WordAsk {
    pub text: String,
    pub key: u64,
    /// The word asked about, kept so that a fragment as the next answer teaches it.
    pub learned: Option<String>,
}

/// How a thing the resident knows nothing of is answered, by the event of the line (decision 373), and the thing: an entry of
/// the world's files with no ware behind it (its key), or a word the reader could not name (no key; the line's own word).
/// The event and its roles are read from the typed message of the best reading, never from words.
fn strange(language: &dyn Tongue, a: &Analysis, by_word: bool) -> Option<(lingua::plan::ClarificationStyle, Option<u32>)> {
    use lingua::mcl::{legend, select, Ent, Node, Role};
    use lingua::plan::{ClarificationStyle, Unasked};
    let best = a.readings.first()?;
    let m = language.heard(best).0;
    // "Is there any porridge?" has no event in a message: its content asks, of a thing no word of the reader names, whether any is.
    let Some((ev, _)) = select::root_event(&m) else {
        let c = best.utt.content.as_ref()?;
        let there = best.utt.act == Act::AskIf && c.pred == Concept::Be && !c.neg && c.thing == Arg::Unknown && c.quality.is_none();
        return there.then_some((ClarificationStyle::Unknown(Unasked::Exists), None));
    };
    let concept = select::event_concept(&m, ev)?;
    let is = |name: &str| legend::concept(name) == Some(concept);
    let thing = match select::role(&m, ev, Role::Theme)? {
        Node::En(Ent::Entry(k)) => Some(*k),
        Node::En(Ent::Unknown) => None,
        // A word the reader lacks, or knows by its class only, stands for its class in the message: it is a stranger all the same.
        Node::En(Ent::Desc { .. }) if by_word => None,
        _ => return None,
    };
    let who = |r: Role| match select::role(&m, ev, r) {
        Some(Node::En(e)) => Some(e.clone()),
        _ => None,
    };
    let held = is("Have") || is("Sell");
    let style = match m.act {
        lingua::mcl::Act::AskWh if who(Role::Agent) == Some(Ent::Asked) && held => ClarificationStyle::Unknown(Unasked::Holder { sells: is("Sell") }),
        // Where it is: an event of being somewhere or of finding, buying, selling or having, never of coming from or making.
        lingua::mcl::Act::AskWh if who(Role::Place) == Some(Ent::Asked) && (is("Be") || is("Find") || held || is("Buy")) => ClarificationStyle::Unknown(Unasked::Place),
        lingua::mcl::Act::AskWh if is("Cost") => ClarificationStyle::NoStock,
        lingua::mcl::Act::AskIf | lingua::mcl::Act::Request if (held || is("Buy")) && who(Role::Agent) == Some(Ent::Addressee) => ClarificationStyle::NoStock,
        // "Is there a doctor here?": a thing and nothing said of it, asked whether it is; "Is the barn red?": what it is like.
        lingua::mcl::Act::AskIf if is("Be") && (who(Role::Quality) == Some(Ent::Unknown) || (select::role(&m, ev, Role::Quality).is_none() && who(Role::Place).is_some_and(|p| p != Ent::Asked))) => ClarificationStyle::Unknown(Unasked::Exists),
        lingua::mcl::Act::AskIf if is("Be") && select::role(&m, ev, Role::Quality).is_some() => ClarificationStyle::Unknown(Unasked::Being),
        lingua::mcl::Act::AskIf | lingua::mcl::Act::Request | lingua::mcl::Act::Assert if (is("Need") || is("Want")) && who(Role::Agent) == Some(Ent::Speaker) => ClarificationStyle::NoStock,
        _ => return None,
    };
    Some((style, thing))
}

/// The denial of an entry of the world's files: its noun, as a count noun said with "a" (so it is told in the plural) or a mass
/// noun bare, worded as the denial of a word of the line.
fn entry_denial(language: &dyn Tongue, key: u32, style: lingua::plan::ClarificationStyle) -> Option<lingua::plan::ClarificationWords> {
    let graph = worldgraph::graph();
    let lemma = graph.words.noun(graph.by_key(key)?)?;
    let line = if lemma.mass || lemma.plural_only { lemma.lemma.clone() } else { format!("a {}", lemma.lemma) };
    let start = line.len() - lemma.lemma.len();
    language.clarify(&line, lingua::plan::Clarification::Word { start, end: line.len(), class_only: false }, style)
}

/// Whether the best reading of a line is a whole message to be answered by what it asks for: a question, a request, or a
/// statement of need or want. A statement of anything else turns on its words and is repaired when one is lacking.
fn answerable(language: &dyn Tongue, a: &Analysis) -> bool {
    use lingua::mcl::{legend, select, Ent, Node, Role};
    let Some(best) = a.readings.first() else { return false };
    if best.utt.content.is_none() || a.unsupported.is_some() || !a.missing.is_empty() {
        return false;
    }
    match best.utt.act {
        Act::AskIf | Act::AskWh(_) | Act::Request => true,
        Act::Assert => {
            let m = language.heard(best).0;
            let Some((ev, _)) = select::root_event(&m) else { return false };
            let wanted = select::event_concept(&m, ev).is_some_and(|c| legend::concept("Need") == Some(c) || legend::concept("Want") == Some(c));
            wanted && matches!(select::role(&m, ev, Role::Agent), Some(Node::En(Ent::Speaker)))
        }
        _ => false,
    }
}

/// Why a fragment was or was not bound to a question of the resident's own (`bind_fragment`), kept in the lab.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum BindWhy {
    /// Not organic, or `intent` is off.
    Off,
    /// The line was already handed on as something other than an ordinary one.
    NotOrdinary,
    /// A resident spoke: only a visitor's bare answer is bound.
    ResidentSpeaker,
    /// The talk is about goods: a short answer goes back to the trade, not to a question.
    Trading,
    /// The line has no reading to take a fragment from.
    NoReading,
    /// No open question of the pair fits the fragment, or two fit equally.
    NoFit,
    /// The line pointed back to a question that has lapsed.
    Lapsed,
    /// The line pointed back to a topic of several live questions.
    Ambiguous,
    /// A question fit, but the completed message could not be said back without a loss.
    NotRetained,
    /// The fragment completed the question and the reading was replaced.
    Bound,
}

/// What `bind_fragment` decided for one line and listener (the dialogue lab).
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // read through Debug by the dialogue lab
pub(super) struct BindTrace {
    pub(super) line: u64,
    pub(super) listener: PersonId,
    pub(super) speaker: PersonId,
    pub(super) why: BindWhy,
}

impl Chat {
    /// With `learning`: a definition, a taught fragment, or the guess about a new form (`learn_step`). A line read again
    /// as another line is changed in `p`. Gives the fixed answer, the word told, and the guess to keep once it is asked.
    pub(super) fn read_step(&mut self, p: &mut Pending, ci: usize, now: GameTime, gm: &mut GroundMut)
        -> (Option<lingua::response::Response>, Option<(String, crate::basis::Basis)>, Option<Guess>) {
        let mut taught: Option<lingua::response::Response> = None;
        let mut told_word: Option<(String, crate::basis::Basis)> = None;
        let mut asking: Option<Guess> = None;
        match self.learn_step(p, ci, now, gm) {
            Some(Step::Reply(response)) => taught = Some(response),
            Some(Step::Asking(response, guess)) => {
                taught = Some(response);
                asking = Some(guess);
            }
            Some(Step::Told(words, basis)) => told_word = Some((words, basis)),
            Some(Step::Reread(heard, line)) => {
                p.heard = heard;
                p.line = line;
                p.work = None;
                p.completed = None;
                p.understood = true;
                p.gap = None;
                p.dialogue = reply::Dialogue::Ordinary;
            }
            None => {}
        }
        (taught, told_word, asking)
    }

    /// With `intent`: a fragment ("Tom") that answers a question of the resident's own goes on as the full message.
    pub(super) fn bind_fragment(&mut self, p: &mut Pending, ci: usize, now: GameTime, gm: &GroundMut) {
        let guard = if self.mode != SpeechMode::Organic || !self.organic.intent { Some(BindWhy::Off) }
            else if p.dialogue != reply::Dialogue::Ordinary { Some(BindWhy::NotOrdinary) }
            else if p.speaker.index() < gm.sim.bodies().len() { Some(BindWhy::ResidentSpeaker) }
            else if expect::trades(self.convs[ci].anchor) { Some(BindWhy::Trading) }
            else { None };
        let mut why = guard.unwrap_or(BindWhy::NoReading);
        if guard.is_none() {
            // A question nobody answered in time is no longer waited for.
            self.convs[ci].opens.retain(|o| o.live(now));
            // A line the repair completed ("My name is" and "Tom") gave the name already: it is no longer asked for.
            if p.completed.is_some() {
                expect::drop_names(&mut self.convs[ci].opens, p.me, p.speaker);
            }
            // A bare noun ("Bread.") has no meaning of its own for the reader, which may give it no reading at all; its typed
            // construction (`Form::Nominal`) is still the fragment. A reading that is already a bare fragment is kept.
            let bare = |m: &lingua::mcl::Message| matches!(m.nodes.as_slice(), [lingua::mcl::Node::En(_)]);
            let read = p.heard.readings.first().map(|r| (self.language.heard(r).0, r.confidence));
            let from_line = || expect::nominal_fragment(&*self.language, &p.line);
            // A reading marked as a correction changes one role of the visitor's earlier question; the call is guarded by
            // the act of the typed reading (`mcl::Act::Correct`), which no reader marks yet.
            let correction = marked(read.as_ref());
            let taken = match read {
                Some((m, c)) if bare(&m) => Some((m, c, true)),
                Some((m, c)) => Some(from_line().map_or((m, c, true), |f| (f, c, true))),
                None => from_line().map(|f| (f, 50, false)),
            };
            if let Some((mut fragment, confidence, had_reading)) = taken {
                why = BindWhy::NoFit;
                // Keep the live queue intact until the listener can use the entire answer.
                let mut proposed = self.convs[ci].opens.clone();
                // A line that points back to an earlier question ("About the bread you asked, ..."): the question is the pair's own, by
                // what it asked (`BackReference::points_to`), and the part after the lead-in is the answer (`expect::resume`).
                let cx = LanguageContext::everything();
                let back = self.language.back_reference(&p.line, &cx);
                let mut resumed = None;
                if let Some(back) = &back {
                    let rest = back.rest.as_deref().and_then(|rest| self.language.analyze(rest, &cx).readings.first().map(|r| self.language.heard(r).0));
                    match expect::resume(&mut proposed, back, rest.as_ref(), now, p.me, p.speaker) {
                        expect::Resumed::Answered(full) => resumed = Some(full),
                        // What the question was is still waited for (`Waiting`), or never asked (`Unasked`): the line goes on as any other.
                        expect::Resumed::Waiting | expect::Resumed::Unasked => proposed = self.convs[ci].opens.clone(),
                        // A question that lapsed is dropped and not revived (`resume` drops it, so nothing is bound and no offer comes back):
                        // the resident says it was asked some time ago (`Dialogue::Lapsed`, a typed plan). Two fit: ask which.
                        expect::Resumed::Expired => {
                            self.convs[ci].opens = proposed.clone();
                            p.dialogue = reply::Dialogue::Lapsed;
                            why = BindWhy::Lapsed;
                        }
                        expect::Resumed::Ambiguous => {
                            p.dialogue = reply::Dialogue::WhichQuestion;
                            why = BindWhy::Ambiguous;
                        }
                    }
                    if let Some(rest) = rest {
                        fragment = rest;
                    }
                }
                if let (None, Some(fix)) = (&resumed, &correction) {
                    match corrected(self.convs[ci].asked.as_ref(), fix, None) {
                        Corrected::Move(full) => resumed = Some(full),
                        Corrected::Ask => {
                            p.dialogue = reply::Dialogue::WhichQuestion;
                            why = BindWhy::Ambiguous;
                        }
                        Corrected::Nothing => {}
                    }
                }
                let bound = match resumed {
                    Some(full) => Some(full),
                    None if p.dialogue != reply::Dialogue::Ordinary => None,
                    None => expect::bind(&mut proposed, &fragment, now, p.me, p.speaker),
                };
                // A common noun said to a question for a name is no answer to it: the resident says so and asks again.
                if bound.is_none() && p.dialogue == reply::Dialogue::Ordinary && expect::refused_as_name(&proposed, &fragment, now, p.me, p.speaker) {
                    p.dialogue = reply::Dialogue::NotAName;
                }
                if let Some(full) = bound {
                    why = BindWhy::NotRetained;
                    let retained = |plan: &lingua::speech_plan::SpeechPlan| {
                        let (back, loss) = self.language.said(plan);
                        loss.0.is_empty() && back.canonical() == full.canonical()
                    };
                    if let Some(plan) = self.language.plan_of(&full, Register::Plain).filter(retained) {
                        // The question taken off the queue was a thread of the pair: its speech id (`Open::speech`) finds it on the
                        // floor (`Floor::resolve`), and the answer closes it.
                        let taken: Vec<u64> = self.convs[ci].opens.iter().filter(|o| !proposed.iter().any(|q| q.speech == o.speech && q.role == o.role
                            && q.asked.canonical() == o.asked.canonical())).map(|o| o.speech).collect();
                        for speech in taken {
                            if let crate::floor::Resolved::One(id) = self.floor.resolve(p.me, p.speaker, Some(speech), None, now) {
                                self.floor.answer(id, now);
                            }
                        }
                        self.convs[ci].opens = proposed;
                        let completed = lingua::speech_plan::Reading { utt: plan.utt, confidence, certainty: plan.certainty };
                        match p.heard.readings.first_mut() {
                            Some(first) if had_reading => *first = completed,
                            _ => p.heard.readings.insert(0, completed),
                        }
                        p.reconstructed = true;
                        p.understood = true;
                        self.turns.answered(p.me, p.speaker);
                        why = BindWhy::Bound;
                    }
                }
            }
        }
        // A trace only: nothing here reads a draw or a score, and nothing of the chat changes but the lab.
        if let Some(lab) = self.lab.as_mut() {
            lab.binds.push(BindTrace { line: p.because, listener: p.me, speaker: p.speaker, why });
        }
    }

    /// Organic: what cannot be acted on is asked about, never guessed at. `g2` is the ground with the quote of the talk.
    pub(super) fn read_repair(&mut self, p: &Pending, now: GameTime, g: &Ground<'_>, g2: &Ground<'_>, open: &[Quote], surface: &str) -> RepairRead {
        let organic = self.mode == SpeechMode::Organic;
        // A bare count with a price open ("Three, please.") is the count for that price, not a line to ask about.
        if organic && p.dialogue == reply::Dialogue::Ordinary && (!open.is_empty() || g2.quote.is_some()) && p.heard.readings.first().is_some_and(|r| reply::names_a_count(r.utt.act, r.utt.content.as_ref())) {
            return RepairRead { repair: None, hush: false, gap: None, vague: None, word: None, written: false };
        }
        let mut gap = None;
        let mut vague = None;
        let mut hush = false;
        let day = now.day() as u32;
        use lingua::plan::{ClarificationStyle, ClarificationWords};
        let language = &*self.language;
        let repairing = if organic && p.dialogue == reply::Dialogue::Ordinary { language.repair(&p.heard, &reply::open_offers(&open, &g2)) } else { None };
        // A line read whole is answered by what it asks. The question about its lacking word waits as the reply of last resort.
        let mut word = None;
        // A thing of the world's files that no ware stands behind has no word the reader lacks, and is answered the same way.
        if repairing.is_none() && organic && p.dialogue == reply::Dialogue::Ordinary && answerable(language, &p.heard) {
            if let Some((style, Some(key))) = strange(language, &p.heard, false) {
                if let Some(denial) = entry_denial(language, key, style) {
                    return RepairRead { repair: Some(denial), hush: false, gap: None, vague: None, word: None, written: false };
                }
            }
        }
        // A word the language writes is not asked about (one known by its class only is a guess, and still is): the line is answered as far as it was read, and "What is a ...?" is
        // kept for a word nobody has heard. The denial of a thing nobody has ("I don't have cheese.") is still given.
        let written = |r: &lingua::speech_plan::Repair| matches!(r, lingua::speech_plan::Repair::UnknownWord((from, to)) if surface.get(*from..*to).is_some_and(|w| language.knows_words(w)));
        let was_written = repairing.as_ref().is_some_and(written);
        let repairing = match repairing {
            Some(r @ (lingua::speech_plan::Repair::UnknownWord(_) | lingua::speech_plan::Repair::ClassWord(_))) if answerable(language, &p.heard) => {
                let denial = strange(language, &p.heard, true).and_then(|(style, entry)| match entry {
                    Some(key) => entry_denial(language, key, style),
                    None => language.clarify(surface, language.clarification(Some(&r)), style),
                });
                if denial.is_some() {
                    return RepairRead { repair: denial, hush: false, gap: None, vague: None, word: None, written: false };
                }
                if let Some(words) = language.clarify(surface, language.clarification(Some(&r)), ClarificationStyle::Standard).filter(|_| !written(&r)) {
                    let key = repertoire::word_key(&words.text);
                    let may = self.repertoires.get(&p.me.0).is_none_or(|rep| rep.may_ask(p.speaker.0, key, day));
                    if may {
                        // Said as the repair says it when it is the whole reply (`NameGap`), counted by the plain question.
                        let named = ClarificationStyle::NameGap { variant: g.sim.world().params.seed ^ p.because };
                        let text = language.clarify(surface, language.clarification(Some(&r)), named).map_or(words.text.clone(), |w| w.text);
                        word = Some(WordAsk { learned: language.asked_word(&words.text), text, key });
                    }
                }
                None
            }
            other => other.filter(|r| !written(r)),
        };
        // An unknown word is asked about once for each speaker and day; after that, silence.
        let repairing = repairing.filter(|r| match r {
            lingua::speech_plan::Repair::UnknownWord(_) | lingua::speech_plan::Repair::ClassWord(_) => {
                let Some(words) = language.clarify(surface, language.clarification(Some(r)), ClarificationStyle::Standard) else {
                    return true;
                };
                let key = repertoire::word_key(&words.text);
                let rep = self.repertoires.entry(p.me.0).or_default();
                hush = !rep.ask(p.speaker.0, key, day);
                // With `learning`, the word asked about is kept: a fragment as the next answer teaches it.
                if !hush && self.organic.learning {
                    if let Some(word) = language.asked_word(&words.text) {
                        rep.wonder(p.speaker.0, &word, day);
                    }
                }
                !hush
            }
            _ => true,
        });
        let repair = if organic && p.dialogue == reply::Dialogue::Ordinary && self.organic.repair && !hush {
            // Packet OF: the trouble is named (answers/fallback.rs).
            let have = p.heard.readings.first().is_some_and(|r| {
                matches!(r.utt.act, Act::AskIf | Act::Request) && r.utt.content.as_ref().is_some_and(|c| matches!(c.pred, Concept::Have | Concept::Sell | Concept::Buy))
            });
            let gap = language.clarification(repairing.as_ref());
            let style = if have && language.unmodelled_goods(surface, gap) {
                ClarificationStyle::NoStock
            } else {
                ClarificationStyle::NameGap { variant: g.sim.world().params.seed ^ p.because }
            };
            language.clarify(surface, gap, style)
        } else if organic {
            language.clarify(surface, language.clarification(repairing.as_ref()), ClarificationStyle::Standard)
        } else {
            None
        };
        // A line cut short is asked about by its open slot ("Where is what?", docs/lingua.md 20.7); where the trouble
        // is less sure, the question waits for a reply that would be a bare "Sorry, what do you mean?".
        let from_player = p.speaker.index() >= g.sim.bodies().len();
        let mut repair = repair;
        if organic && self.organic.grammar && from_player && !hush && !p.looking && p.completed.is_none() && !was_written {
            if let Some(t) = p.gap.clone() {
                if let Some(words) = &repair {
                    // The older reader can ask about the same unknown argument first.
                    // A stock denial ("I don't have ...") leaves no question open.
                    if let (Some(lingua::speech_plan::Repair::UnknownWord(span)), Gap::Unknown { span: missing, .. }) = (&repairing, &t.kind) {
                        if span == missing && words.asks {
                            gap = Some(t);
                        }
                    }
                } else if let Some(question) = language.trouble_question(&t, surface) {
                    if t.certain {
                        repair = Some(ClarificationWords { text: question, clause: true, asks: true });
                        gap = Some(t);
                    } else {
                        vague = Some((question, t));
                    }
                }
            }
        }
        RepairRead { repair, hush, gap, vague, word, written: was_written }
    }
}

/// What a correction of an earlier move came to for the listener.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Corrected {
    /// The earlier move with only the addressed role changed; the rest of it stands.
    Move(lingua::mcl::Message),
    /// The correction fits no one role by type (or two): ask which is meant, change nothing.
    Ask,
    /// There is no earlier move to correct.
    Nothing,
}

/// A correction ("Two, sorry, three loaves", "I meant five coins, not five loaves") applied to the earlier move: one role
/// changes, the others are kept (`know::context::amend`). `wrong` is the value taken back, when the line says it.
pub(super) fn corrected(earlier: Option<&lingua::mcl::Message>, fix: &lingua::mcl::Message, wrong: Option<&lingua::mcl::Message>) -> Corrected {
    let Some(earlier) = earlier else { return Corrected::Nothing };
    match know::context::amend(earlier, fix, wrong) {
        know::context::Amend::Changed(m) => Corrected::Move(m),
        know::context::Amend::Ask => Corrected::Ask,
    }
}

/// Whether a line was read with nothing of it left unread or unsettled: whatever has no answer to it was understood.
pub(super) fn read_whole(a: &Analysis) -> bool {
    a.unknown.is_empty() && a.class_only.is_empty() && a.unsupported.is_none() && a.missing.is_empty() && !a.ambiguous_ref
        && a.readings.first().is_some_and(|r| r.confidence >= 50)
}

/// The honest reply to a line that was read, holds only words of the language and has no answer: a question or a request
/// is one it does not know the answer to, a statement is taken in. None for a line with no reading, which was not
/// understood, for a reading of a courtesy and for a request of a deed.
pub(super) fn honest(a: &Analysis) -> Option<lingua::speech_plan::SpeechPlan> {
    let best = a.readings.first()?;
    // A request to be told something is answered like a question; any other deed asked for is not a thing to know.
    let told = best.utt.content.as_ref().filter(|c| c.pred == Concept::Tell);
    best.utt.content.as_ref()?;
    match best.utt.act {
        Act::Request if told.is_none() => None,
        Act::AskIf | Act::AskWh(_) | Act::Request => Some(Say::bare(Act::Assert).certainty(lingua::marks::Certainty::DontKnow).plan()),
        Act::Assert | Act::Offer | Act::Promise => Some(Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).plan()),
        _ => None,
    }
}

/// The message of a reading that marks a correction by its act, and none for any other reading.
fn marked(read: Option<&(lingua::mcl::Message, u8)>) -> Option<lingua::mcl::Message> {
    read.filter(|(m, _)| m.act == lingua::mcl::Act::Correct).map(|(m, _)| m.clone())
}

#[cfg(test)]
mod corrected_tests {
    use super::*;

    #[test]
    fn only_a_reading_marked_with_the_act_of_correction_is_taken_as_one() {
        let mut said = earlier();
        assert_eq!(marked(Some(&(said.clone(), 90))), None, "an assertion is no correction");
        said.act = lingua::mcl::Act::Correct;
        assert_eq!(marked(Some(&(said.clone(), 90))), Some(said));
        assert_eq!(marked(None), None);
    }

    fn earlier() -> lingua::mcl::Message {
        lingua::mcl::Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 amount:n3 | n1 En speaker | n2 En D Bread x2 | n3 Nu 4c").expect("fixture")
    }

    #[test]
    fn a_count_correction_keeps_the_price_and_the_buyer() {
        let mut fix = earlier();
        fix.nodes = vec![lingua::mcl::Node::Nu { n: 3, coins: false }];
        let Corrected::Move(m) = corrected(Some(&earlier()), &fix, None) else { panic!("the count is the addressed role") };
        assert!(m.nodes.contains(&lingua::mcl::Node::Nu { n: 4, coins: true }));
        assert!(m.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::En(lingua::mcl::Ent::Desc { count: Some(3), .. }))));
    }

    #[test]
    fn a_correction_with_nothing_to_correct_changes_nothing() {
        assert_eq!(corrected(None, &earlier(), None), Corrected::Nothing);
    }
}
