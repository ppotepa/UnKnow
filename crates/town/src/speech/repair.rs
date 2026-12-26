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
    let near = |e: &Ent| matches!(e, Ent::Desc { concept, .. } if legend::concept("Near") == Some(*concept));
    let held = is("Have") || is("Sell");
    // "Is this yours?": with neither end known nothing was caught to deny; it is asked back
    if m.act == lingua::mcl::Act::AskIf && is("Be") && who(Role::Theme) == Some(Ent::Unknown) && who(Role::Quality) == Some(Ent::Unknown) {
        return None;
    }
    let style = match m.act {
        lingua::mcl::Act::AskWh if who(Role::Agent) == Some(Ent::Asked) && held => ClarificationStyle::Unknown(Unasked::Holder { sells: is("Sell") }),
        // Where it is: an event of being somewhere or of finding, buying, selling or having, never of coming from or making.
        lingua::mcl::Act::AskWh if who(Role::Place) == Some(Ent::Asked) && (is("Be") || is("Find") || held || is("Buy")) => ClarificationStyle::Unknown(Unasked::Place),
        lingua::mcl::Act::AskWh if is("Cost") => ClarificationStyle::NoStock,
        lingua::mcl::Act::AskIf | lingua::mcl::Act::Request if (held || is("Buy")) && who(Role::Agent) == Some(Ent::Addressee) => ClarificationStyle::NoStock,
        // "Is there a doctor here?": a thing and nothing said of it, asked whether it is; "Is the barn red?": what it is like.
        lingua::mcl::Act::AskIf if is("Be") && (who(Role::Quality).is_some_and(|q| q == Ent::Unknown || near(&q)) || (select::role(&m, ev, Role::Quality).is_none() && who(Role::Place) != Some(Ent::Asked))) => ClarificationStyle::Unknown(Unasked::Exists),
        // "Is there any porridge?": whether anybody has it
        lingua::mcl::Act::AskIf if is("Have") && who(Role::Agent) == Some(Ent::Unknown) => ClarificationStyle::Unknown(Unasked::Exists),
        lingua::mcl::Act::AskIf if is("Be") && select::role(&m, ev, Role::Quality).is_some() => ClarificationStyle::Unknown(Unasked::Being),
        lingua::mcl::Act::AskIf | lingua::mcl::Act::Request | lingua::mcl::Act::Assert if (is("Need") || is("Want")) && who(Role::Agent) == Some(Ent::Speaker) => ClarificationStyle::NoStock,
        _ => return None,
    };
    Some((style, thing))
}

/// A line that turns on a thing the resident knows nothing of, denied as that: none for a line that asks no such thing.
fn thing_denial(language: &dyn Tongue, a: &Analysis, r: &lingua::speech_plan::Repair, surface: &str) -> Option<lingua::plan::ClarificationWords> {
    strange(language, a, true).and_then(|(style, entry)| match entry {
        Some(key) => entry_denial(language, surface, key, style),
        None => language.clarify(surface, language.clarification(Some(r)), style),
    })
}

/// Whether the line needs a thing of the world's files that somebody makes ("I need a horseshoe."): no stranger, so
/// nothing of it is repaired, and the answer names who makes it.
fn can_be_met(language: &dyn Tongue, a: &Analysis) -> bool {
    use lingua::mcl::{legend, Node};
    let needs = a.readings.first().is_some_and(|best| matches!(language.heard(best).0.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Need"));
    let graph = worldgraph::graph();
    needs && strange(language, a, true).and_then(|(_, key)| graph.by_key(key?)).is_some_and(|n| !crate::answers::unanswered::makers_of(n).is_empty())
}

/// The denial of an entry of the world's files: its noun, as a count noun said with "a" (so it is told in the plural) or a mass
/// noun bare, worded as the denial of a word of the line. A line that says the noun is denied as it says it ("the barn").
fn entry_denial(language: &dyn Tongue, surface: &str, key: u32, style: lingua::plan::ClarificationStyle) -> Option<lingua::plan::ClarificationWords> {
    let graph = worldgraph::graph();
    let entry = graph.by_key(key)?;
    let lemma = graph.words.noun(entry)?;
    let said = surface.to_lowercase();
    // "a doctor" and "a healer" are one entry: the word the line has is the one denied
    let at = graph.words.of(entry).filter(|l| l.pos == lemma.pos).find_map(|l| said.match_indices(&l.lemma).map(|(at, word)| (at, at + word.len())).find(|&(start, end)| {
        let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        !letter(said[..start].chars().next_back()) && !letter(said[end..].chars().next())
    }));
    let counted = !(lemma.mass || lemma.plural_only);
    // one that is counted and not had is denied in the plural ("I don't have jugs."), whatever article the line gave it
    let denied = counted && matches!(style, lingua::plan::ClarificationStyle::NoStock);
    if let Some((start, end)) = at.filter(|_| !denied && said.len() == surface.len()) {
        return language.clarify(surface, lingua::plan::Clarification::Word { start, end, class_only: false }, style);
    }
    let line = if lemma.mass || lemma.plural_only { lemma.lemma.clone() } else { format!("{} {}", language.article(&lemma.lemma), lemma.lemma) };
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

/// Puts the full reading a fragment stands for in the line. A line nothing read is now read whole: nothing of it is left over.
fn put_whole(heard: &mut lingua::speech_plan::Analysis, full: lingua::speech_plan::Reading, had_reading: bool) {
    match heard.readings.first_mut() {
        Some(first) if had_reading => *first = full,
        _ => {
            heard.sentences = vec![full.clone()];
            heard.readings.insert(0, full);
            heard.unknown.clear();
            heard.class_only.clear();
            heard.missing.clear();
            heard.unsupported = None;
        }
    }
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
                // A surname or a trade said to "Do you mean A or B?" asks the first question again with the name whole.
                let which = self.convs[ci].which.take().filter(|w| w.0 == p.me && w.1 == p.speaker);
                let filled = which.and_then(|(_, _, asked)| crate::answers::which::fill(&gm.ground(), p.me, &asked, &fragment));
                if let Some(plan) = filled.and_then(|full| self.language.plan_of(&full, Register::Plain)) {
                    let completed = lingua::speech_plan::Reading { utt: plan.utt, confidence, certainty: plan.certainty };
                    put_whole(&mut p.heard, completed, had_reading);
                    p.reconstructed = true;
                    p.understood = true;
                    why = BindWhy::Bound;
                } else {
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
                        put_whole(&mut p.heard, completed, had_reading);
                        p.reconstructed = true;
                        p.understood = true;
                        self.turns.answered(p.me, p.speaker);
                        why = BindWhy::Bound;
                    }
                }
                }
            }
        }
        // A trace only: nothing here reads a draw or a score, and nothing of the chat changes but the lab.
        if let Some(lab) = self.lab.as_mut() {
            if lab.binds.len() == 64 {
                lab.binds.remove(0);
            }
            lab.binds.push(BindTrace { line: p.because, listener: p.me, speaker: p.speaker, why });
        }
    }

    /// Organic: what cannot be acted on is asked about, never guessed at. `g2` is the ground with the quote of the talk.
    pub(super) fn read_repair(&mut self, p: &Pending, now: GameTime, g: &Ground<'_>, g2: &Ground<'_>, open: &[Quote], surface: &str) -> RepairRead {
        let found = self.find_repair(p, now, g, g2, open, surface);
        // The run of lines a resident could not follow in a talk with the visitor (`ladder`).
        if self.mode == SpeechMode::Organic && !g.resident(p.speaker) && !p.looking {
            let missing_item = p.dialogue == reply::Dialogue::WhichItem
                && p.heard.readings.first().is_some_and(|r| reply::names_a_count(r.utt.act, r.utt.content.as_ref()));
            // The third miss offers a way out. A successful turn breaks the run, including a named purchase.
            let missed = missing_item || p.dialogue == reply::Dialogue::Ordinary
                && (found.hush || found.gap.is_some() || found.repair.as_ref().is_some_and(|words| words.asks) || p.heard.readings.is_empty()
                    || found.word.is_none() && !reply::side_words_only(&p.heard, p.heard.readings.first()));
            if let Some(conv) = self.convs.iter_mut().find(|c| c.id == p.conv) {
                conv.manner.count_miss(p.me, missed);
            }
        }
        found
    }

    fn find_repair(&mut self, p: &Pending, now: GameTime, g: &Ground<'_>, g2: &Ground<'_>, open: &[Quote], surface: &str) -> RepairRead {
        let organic = self.mode == SpeechMode::Organic;
        // A bare count with a price open ("Three, please.") is the count for that price, not a line to ask about.
        if organic && p.dialogue == reply::Dialogue::Ordinary && (!open.is_empty() || g2.quote.is_some()) && p.heard.readings.first().is_some_and(|r| reply::names_a_count(r.utt.act, r.utt.content.as_ref())) {
            return RepairRead { repair: None, hush: false, gap: None, vague: None, word: None };
        }
        let mut gap = None;
        let mut vague = None;
        let mut hush = false;
        let day = now.day() as u32;
        use lingua::plan::{ClarificationStyle, ClarificationWords};
        let language = &*self.language;
        // "I didn't do it." names no deed to ask after: which one would be no question to a denial.
        let denies_nothing = p.heard.readings.first().is_some_and(|r| r.utt.act == Act::Assert && r.utt.content.as_ref()
            .is_some_and(|c| c.neg && c.pred == Concept::Do && c.agent == Arg::Speaker))
            // "Who posted it?": the board answers what is posted, and whether anything is (`answers/posted.rs`)
            || p.heard.readings.first().is_some_and(|r| matches!(r.utt.act, Act::AskWh(_)) && r.utt.content.as_ref()
                .is_some_and(|c| c.pred == Concept::Post && c.agent == Arg::Asked))
            // "Who did it?": the deed just told is "it" (`answers/followup.rs`)
            || p.heard.readings.first().is_some_and(|r| matches!(r.utt.act, Act::AskWh(_)) && r.utt.content.as_ref()
                .is_some_and(|c| c.pred == Concept::Do && c.agent == Arg::Asked))
            // "I won't do it again.": a promise to refrain names nothing to ask after
            || p.heard.readings.first().is_some_and(|r| r.utt.act == Act::Refuse && r.utt.content.as_ref()
                .is_some_and(|c| c.pred == Concept::Do && c.agent == Arg::Speaker))
            // "That looks good.", "That's a pity.", "That's too expensive.": a judgement of what was just said asks for no
            // name of it
            || p.heard.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Assert | Act::Exclaim) && r.utt.content.as_ref()
                .is_some_and(|c| c.quality.is_some() && matches!(c.agent, Arg::None | Arg::Unknown | Arg::Third(2) | Arg::Thing { concept: Concept::Thing, .. })))
            // "Nobody told me that.": a denial of having been told
            || p.heard.readings.first().is_some_and(|r| r.utt.act == Act::Assert && r.utt.content.as_ref()
                .is_some_and(|c| c.neg && c.pred == Concept::Tell && c.patient == Arg::Speaker))
            // "I can do it.": the work just told is what "it" is (`dealing::takes_offer`), and which one is no question
            || p.heard.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Assert | Act::Offer | Act::Promise) && r.utt.content.as_ref()
                .is_some_and(|c| c.pred == Concept::Do && c.agent == Arg::Speaker && !c.neg && !crate::reply::reaction::in_the_past(c)));
        // A resident's remark that asks nothing is not asked back about ("Pardon?"): nothing hangs on it.
        let remark = g.resident(p.speaker) && p.heard.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Assert | Act::Greet | Act::Thank));
        let repairing = if organic && p.dialogue == reply::Dialogue::Ordinary && !denies_nothing && !remark { language.repair(&p.heard, &reply::open_offers(&open, &g2)) } else { None };
        // A line read whole is answered by what it asks. The question about its lacking word waits as the reply of last resort.
        let mut word = None;
        if organic && can_be_met(language, &p.heard) {
            return RepairRead { repair: None, hush: false, gap: None, vague: None, word: None };
        }
        // A thing of the world's files that no ware stands behind has no word the reader lacks, and is answered the same way.
        if repairing.is_none() && organic && p.dialogue == reply::Dialogue::Ordinary && answerable(language, &p.heard) {
            // a role someone of the town answers to ("the priest") is answered by who that is, not denied
            if let Some((style, Some(key))) = strange(language, &p.heard, false).filter(|(_, key)| key.is_none_or(|k| crate::answers::roles::stand_in(g, k).is_none())) {
                if let Some(denial) = entry_denial(language, surface, key, style) {
                    return RepairRead { repair: Some(denial), hush: false, gap: None, vague: None, word: None };
                }
            }
        }
        // A word known only by its class is read as its concept and is no trouble of the line; a thing nobody here holds is still
        // denied as one.
        if repairing.is_none() && organic && p.dialogue == reply::Dialogue::Ordinary && !denies_nothing && !remark && answerable(language, &p.heard) {
            if let Some(&span) = p.heard.class_only.first() {
                if let Some(denial) = thing_denial(language, &p.heard, &lingua::speech_plan::Repair::ClassWord(span), surface) {
                    return RepairRead { repair: Some(denial), hush: false, gap: None, vague: None, word: None };
                }
            }
        }
        let repairing = match repairing {
            Some(r @ (lingua::speech_plan::Repair::UnknownWord(_) | lingua::speech_plan::Repair::ClassWord(_))) if answerable(language, &p.heard) => {
                let denial = thing_denial(language, &p.heard, &r, surface);
                if denial.is_some() {
                    return RepairRead { repair: denial, hush: false, gap: None, vague: None, word: None };
                }
                if let Some(words) = language.clarify(surface, language.clarification(Some(&r)), ClarificationStyle::Standard) {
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
            other => other,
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
        let repair = if remark {
            None
        } else if organic && p.dialogue == reply::Dialogue::Ordinary && self.organic.repair && !hush {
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
        if organic && self.organic.grammar && from_player && !hush && !p.looking && p.completed.is_none() {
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
        // A word of the language is never asked about, so a line that turns on one may be left with no question. It was still not
        // understood: it is not acted on, and it is not met with silence.
        if organic && !hush && !p.looking && repair.is_none() && gap.is_none()
            && matches!(repairing, Some(lingua::speech_plan::Repair::UnknownWord(_) | lingua::speech_plan::Repair::ClassWord(_))) {
            hush = true;
        }
        // A line with no reading of which something was caught is met from that (`salvage.rs`), or with a short line.
        if organic && self.organic.salvage && !hush && !p.looking && repair.is_none() && gap.is_none() && p.partial.is_some() {
            hush = true;
        }
        RepairRead { repair, hush, gap, vague, word }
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

/// The reply to a question that was read whole and has no answer, or to a wish to hear a story: the resident does not
/// know. None for a line with a word left unread or unsettled, which was not understood, and for any other line.
pub(super) fn unanswered(a: &Analysis) -> Option<lingua::speech_plan::SpeechPlan> {
    let whole = a.unknown.is_empty() && a.class_only.is_empty() && a.unsupported.is_none() && a.missing.is_empty() && !a.ambiguous_ref;
    let best = a.readings.first().filter(|r| whole && r.confidence >= 50 && r.utt.content.is_some())?;
    let story = best.utt.act == Act::Request && best.utt.content.as_ref().is_some_and(|c| {
        c.pred == Concept::Tell && [&c.agent, &c.patient, &c.thing].into_iter().any(|a| matches!(a, Arg::Thing { concept: Concept::Legend, .. }))
    });
    // "Do you want the meat?" offers it: that is no thing to know
    let offer = best.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Want && c.agent == Arg::Addressee);
    // "Really?" is about the talk itself: with nothing said before it the question back stands
    let offer = offer || crate::answers::talk::asks(best.utt.act, best.utt.content.as_ref());
    (story || !offer && matches!(best.utt.act, Act::AskIf | Act::AskWh(_))).then(|| crate::answers::nonanswer::not_known(None, lingua::marks::Register::Plain))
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

#[cfg(test)]
mod scratch_tests {
    #[test]
    fn scratch_words() {
        let t = crate::speech::default_tongue();
        let h = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | ";
        let r = "mcl1 Request sp:speaker ad:addressee c:Sure s:None | ";
        for s in [
            format!("{h}n0 Ev Follow agent:n1 theme:n2 t:now neg | n1 En speaker | n2 En addressee"),
            format!("{h}n0 Ev Follow agent:n1 t:now neg | n1 En speaker"),
            format!("{h}n0 Ev Know agent:n1 theme:n2 t:now neg | n1 En speaker | n2 En D Way"),
            format!("{r}n0 Ev Ask agent:n1 recipient:n2 topic:n3 | n1 En addressee | n2 En speaker | n3 En D Work of:n2"),
            format!("{r}n0 Ev Ask agent:n1 recipient:n2 topic:n3 | n1 En addressee | n2 En speaker | n3 Op Or n4 n5 | n4 En D Work | n5 En D News"),
            format!("{h}n0 Ev Talk agent:n1 topic:n2 m:can | n1 En speaker | n2 Op Or n3 n4 n5 | n3 En D Work | n4 En D News | n5 En D Town given"),
            format!("{h}n0 Ev Talk agent:n1 topic:n2 m:can | n1 En speaker | n2 En D Work of:n1"),
            format!("{h}n0 Ev Tell agent:n1 recipient:n2 topic:n3 m:can | n1 En speaker | n2 En addressee | n3 En D News"),
        ] {
            match lingua::mcl::Message::parse(&s) {
                Ok(m) => {
                    let p = t.plan_of(&m, lingua::marks::Register::Plain);
                    println!("{s}\n  valid={:?} -> {:?}", m.validate().is_ok(), p.map(|p| t.realize(&p, &lingua::speech_plan::LanguageContext::everything()).text));
                }
                Err(e) => println!("{s} ERR {e:?}"),
            }
        }
    }
}
