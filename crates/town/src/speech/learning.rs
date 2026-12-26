//! Learning from a line: steps, own forms, acquiring and perceiving concepts.
//! Split out of `speech.rs` (card A11); the code of `own_form`, `acquire`, `perceive` and `learn` is unchanged.
//!
//! What a line teaches is the player's alone: a definition, a taught fragment and the answer to a guess about a new form stay
//! local to the player's confirmation (`learn_step`). What a line is evidence of is shared: an accepted reading, said by the
//! player or by a resident, counts once as a use of a form the listener learnt (`note_form_use`), bounded and by speech.

use super::*;
use super::route::analysed;
use crate::repertoire::{Coin, Grounding, Teaching};

/// How long after its question was heard a guess about a new form may be answered.
const GUESS_WINDOW: u64 = 10 * GameTime::MINUTE;

/// A bare answer to a question about wording.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Answer {
    Yes,
    No,
}

/// What a line is as an answer to "Do you mean ...?", by the table of fixed expressions (docs/lingua.md 7.4): a plain agreement
/// or a refusal, and nothing else. A line that is more than that ("Yes, but not that.") is no answer at all. An acceptance of a
/// proposal ("Sounds good.") is no agreement to a wording, so no clarification of wording accepts a deal.
pub(super) fn answer_of(tongue: &dyn lingua::bridge::Tongue, line: &str) -> Option<Answer> {
    use lingua::turn_parts::{Does, Kind};
    use lingua::mcl::Act as A;
    match tongue.formula(line).map(|f| (f.kind, f.does)) {
        Some((Kind::Agreement, Does::Act(A::Confirm))) => Some(Answer::Yes),
        Some((Kind::Refusal, Does::Act(A::Refuse | A::Deny))) => Some(Answer::No),
        _ => None,
    }
}

/// Whether the line a guess stands for reads whole: a reading, sure enough, with no word unknown, no syntax unsupported, no
/// role missing and no reference in doubt. Else the guess teaches nothing and the line is not taken as read.
/// The novel form a taught or coined word is: its sense is the kind it names, its form the word as the repertoire keys it.
fn form_of(word: &str, kind: Concept) -> crate::variants::FormKey {
    let text = crate::repertoire::normal_name(word).unwrap_or_else(|_| word.to_lowercase());
    crate::variants::FormKey { sense: kind as u16, form: crate::repertoire::word_key(&text) }
}

/// The novel form a learnt way of asking is: its sense is what it is read as (the canonical line, so that two ways of asking
/// the same thing compete), set apart from the codes of concepts by the high bit; its form is the pattern as the repertoire keys it.
pub(super) fn pattern_form(pattern: &str, canonical: &str) -> crate::variants::FormKey {
    crate::variants::FormKey { sense: 0x8000 | (crate::repertoire::word_key(canonical) & 0x7FFF) as u16, form: crate::repertoire::word_key(pattern) }
}

fn reads_whole(a: &Analysis) -> bool {
    a.readings.first().is_some_and(|r| r.confidence >= 50) && a.unknown.is_empty() && a.unsupported.is_none() && a.missing.is_empty() && !a.ambiguous_ref
}

impl Chat {
    /// With `learning`, what the player's line teaches (docs/lingua.md 22.16): "A crossbow is a kind of bow." coins a word; a
    /// fragment after the resident's own "What is a crossbow?" does too; a line of a new form is asked about by the line it
    /// could mean, and "yes" learns the form (the line is then answered as the one it means) and "no" drops it.
    ///
    /// A guess is answered only by the one asked, in its own talk, after its question was said and heard whole (`guess_asked`),
    /// within `GUESS_WINDOW`, and by a plain agreement or refusal (`answer_of`). A missed question, an answer to something else,
    /// a late answer, a refusal read as agreement, or a line that is more than a plain answer confirms nothing: the guess is
    /// spent. A guess whose line does not read whole teaches nothing and upgrades no reading.
    pub(super) fn learn_step(&mut self, p: &Pending, ci: usize, now: GameTime, gm: &mut GroundMut) -> Option<Step> {
        use lingua::response::Response;
        if self.mode != SpeechMode::Organic || !self.organic.learning || p.looking {
            return None;
        }
        let day = now.day() as u32;
        if p.speaker.index() < gm.sim.bodies().len() {
            // A resident's line teaches no word and confirms no guess, but an accepted reading is evidence all the same.
            self.note_form_use(p);
            return None;
        }
        let cx = {
            let g = gm.ground();
            self.lang(p.me, p.speaker, &g)
        };
        let guess = match self.convs[ci].guess.take() {
            Some(g) if g.me == p.me && g.from == p.speaker => Some(g),
            Some(g) => {
                self.convs[ci].guess = Some(g);
                None
            }
            None => None,
        };
        if let Some(g) = guess {
            let standing = g.conv == p.conv && p.because > g.thread && self.guess_asked(&g).is_some_and(|at| now.since(at) <= GUESS_WINDOW);
            match answer_of(self.tongue(), &p.line).filter(|_| standing) {
                Some(Answer::Yes) => {
                    let again = self.language.analyze(&g.hyp.line, &cx);
                    if !reads_whole(&again) {
                        return Some(Step::Reply(Response::NoFollow));
                    }
                    self.repertoires.entry(p.me.0).or_default().learn_pattern(&g.hyp.pattern, &g.hyp.canonical, p.speaker.0, day);
                    // A way of asking confirmed by the one asked is heard in understood speech: the learner holds it as a form that competes
                    // with the other ways of asking the same thing (`Variants::hear_form`; B07C).
                    self.variants.hear_form(p.me, pattern_form(&g.hyp.pattern, &g.hyp.canonical), p.speaker, p.because, None, u64::from(day), true);
                    return Some(Step::Reread(again, g.hyp.line));
                }
                Some(Answer::No) => return Some(Step::Reply(Response::NoFollow)),
                None => {}
            }
        }
        if let Some((word, parent)) = self.language.definition(&p.line, &cx) {
            let entry = self.organic.worldgraph.then(|| crate::graph_view::entry_taught(&word, parent, &p.line)).flatten();
            self.teach_word(p, &word, parent, day, entry);
            return Some(Step::Reply(Response::Learnt));
        }
        if let Some(word) = self.repertoires.get_mut(&p.me.0).and_then(|r| r.take_wondering(p.speaker.0, day)) {
            if let Some(parent) = self.language.parent_fragment(&p.line, &cx) {
                let entry = self.organic.worldgraph.then(|| crate::graph_view::entry_taught(&word, parent, &p.line)).flatten();
                self.teach_word(p, &word, parent, day, entry);
                return Some(Step::Reply(Response::Learnt));
            }
        }
        // "What is a crossbow?" of a word this resident was taught: what it was told, and by whom.
        if let Some(word) = crate::answers::coined::asks(&p.line) {
            if let Some((said, basis)) = self.repertoires.get(&p.me.0).and_then(|rep| crate::answers::coined::reply(rep, p.speaker, &word)) {
                return Some(Step::Told(said, basis));
            }
        }
        self.note_form_use(p);
        if p.dialogue == reply::Dialogue::Ordinary && (!p.understood || p.gap.is_some()) {
            if let Some(hyp) = self.language.hypotheses(&p.line, &cx).into_iter().next() {
                let line = first_person(&hyp.line);
                return Some(Step::Asking(Response::Means(line), Guess { me: p.me, from: p.speaker, at: now, hyp, thread: p.because, conv: p.conv }));
            }
        }
        None
    }

    /// A word the player taught `p.me`, kept with the speech it came in (its origin) and the one who taught it. A word taught
    /// again with the same sense adds a witness and grants nothing; a different sense is disputed, not taken (`Repertoire::teach`).
    fn teach_word(&mut self, p: &Pending, word: &str, parent: Concept, day: u32, entry: Option<u32>) -> Coin {
        let t = Teaching { parent, from: p.speaker.0, day, entry, sense: None, origin: p.because };
        let coin = self.repertoires.entry(p.me.0).or_default().teach(word, t);
        // A word heard in a line that was understood is a novel form of its sense: the listener holds it and it competes there.
        if matches!(coin, Coin::New | Coin::Again) {
            self.variants.hear_form(p.me, form_of(word, parent), p.speaker, p.because, None, u64::from(day), true);
        }
        coin
    }

    /// When the question a guess asked was heard: the first line of the one that asked, to the one asked, after the guess was
    /// made, as that one caught it (addressed to them, with no word lost). None for a question that was never said, or said and
    /// not heard whole: nothing can then be answered.
    fn guess_asked(&self, g: &Guess) -> Option<GameTime> {
        use crate::organic::{PerceivedAddress, SpeechTarget};
        let said = self.emissions.iter().find(|e| e.speaker == g.me && e.target == SpeechTarget::Person(g.from) && e.at >= g.at && e.id.0 > g.thread)?;
        // A word the listener did not catch is "..." in what it heard (`HeardSpeech::perceived_surface`).
        self.heard_log
            .iter()
            .rev()
            .find(|h| h.speech == said.id && h.listener == g.from && h.perceived_address == PerceivedAddress::ToMe && !h.perceived_surface.contains("..."))
            .map(|h| h.at)
    }

    /// A line understood through a way of asking the listener learnt (and not the reader's own) counts as a use of it, once for
    /// each speech: whoever said it, the player or a resident, when the reading was accepted (understood, with no gap).
    pub(super) fn note_form_use(&mut self, p: &Pending) {
        if !p.understood || p.gap.is_some() {
            return;
        }
        let rules = self.repertoires.get(&p.me.0).map(Repertoire::learned_rules).unwrap_or_default();
        if let Some(rule) = rules.iter().find(|r| self.language.match_extra(&p.line, std::slice::from_ref(*r)).is_some()) {
            self.repertoires.entry(p.me.0).or_default().used(&rule.0, p.because);
        }
    }

    /// A resident that needs a name for one thing among others of its kind makes one from what it knows of it, in ordinary
    /// words (`learn::describe`, docs/lingua.md 22.16): "the red lamp", "Hera's axe". `subject` and `nearby` are as `who` knows
    /// them; `referent` is the thing's id. The name is refused when it needs none, when the kind is not one `who` can say, when
    /// no two facts tell it apart, when the words are a name already taken (a person, a place, one of its own) and when a fact
    /// is not its own. A name that is made is `who`'s own entry: taught by itself, in the speech `speech`, grounded because it
    /// knows the referent. Its first public use names the referent in ordinary words, so a listener needs no new word.
    pub fn coin_name(&mut self, who: PersonId, subject: &lingua::learn_kinds::Known, nearby: &[lingua::learn_kinds::Known], referent: u32,
        g: &Ground, now: GameTime, speech: u64) -> Result<String, lingua::learn_kinds::Refusal> {
        use lingua::learn_kinds::Refusal;
        let (knows, says) = self.words(who, g);
        let cx = LanguageContext { knows, says, coined: self.names_of(who), ..LanguageContext::everything() };
        let world = g.sim.world();
        let taken: Vec<&str> = world.people.iter().map(|x| x.name.as_str()).chain(world.places.iter().map(|x| x.name.as_str())).collect();
        let name = self.language.describe(subject, nearby, &cx, &taken)?;
        let t = Teaching { parent: name.kind, from: who.0, day: now.day() as u32, entry: None, sense: Some(referent), origin: speech };
        let rep = self.repertoires.entry(who.0).or_default();
        match rep.teach(&name.phrase, t) {
            Coin::New | Coin::Again => {
                if let Ok(text) = crate::repertoire::normal_name(&name.phrase) {
                    rep.ground_name(crate::repertoire::word_key(&text), Grounding::Identified);
                }
                // The name is the coiner's own novel form of its kind, from this speech and about this thing.
                self.variants.coin_form(who, form_of(&name.phrase, name.kind), speech, Some(referent), now.day());
                Ok(name.phrase)
            }
            _ => Err(Refusal::Collides(name.phrase)),
        }
    }

    /// `who` met the thing `referent`, of the kind `concept` (a sale, a gift, being shown it): the names made or given for exactly
    /// that thing are grounded, and a name met with no thing stays only understood (`Repertoire::meet`). `perceive` is the same
    /// for the kind of thing as a word; this is for a thing of one's own naming.
    pub fn meet_referent(&mut self, who: PersonId, referent: u32, concept: Concept, settled: bool) -> usize {
        self.repertoires.entry(who.0).or_default().meet(referent, concept, settled)
    }


    /// A resident's own question in a form it learnt: "Do you want a drink?" is said "Fancy a drink?" once the form has been met
    /// often enough (`Repertoire::own_forms`). The rule is turned round (the canonical line as the pattern, the learnt pattern as
    /// the result) and used only when the result, read back through the learnt rule, is the very line it replaces.
    #[allow(dead_code)] // the learnt forms are said through `own_form_rule`
    pub(super) fn own_form(&self, me: PersonId, text: &str, world: &world::World) -> Option<String> {
        self.own_form_rule(me, text, world, 0).map(|(line, _)| line)
    }

    /// As `own_form`, with the form that was said. Where two learnt ways of asking give the line, the one the speaker prefers is
    /// said (`Variants::choose_form` by `rng`, B07C); with no preference held the first learnt goes, as it did before.
    pub(super) fn own_form_rule(&self, me: PersonId, text: &str, world: &world::World, rng: u64) -> Option<(String, crate::variants::FormKey)> {
        let curiosity = world.people.get(me.index())?.character.curiosity;
        let rep = self.repertoires.get(&me.0)?;
        let body = text.strip_suffix('?')?;
        let mut chars = body.chars();
        let first = chars.next()?;
        let small = first.to_lowercase().collect::<String>() + chars.as_str();
        let mut fits: Vec<(String, crate::variants::FormKey)> = Vec::new();
        for form in rep.own_forms(curiosity) {
            let canonical = form.canonical.trim_end_matches(['?', '.', '!']).to_lowercase();
            let Some(said) = self.language.match_extra(&small, &[(canonical, form.pattern.clone())]) else { continue };
            let mut letters = said.trim_end_matches(['?', '.', '!']).chars();
            let Some(head) = letters.next() else { continue };
            let line = format!("{}{}?", head.to_uppercase().collect::<String>(), letters.as_str());
            let back = line.strip_suffix('?').unwrap_or(&line);
            let mut back_chars = back.chars();
            let back_small = back_chars.next().map(|f| f.to_lowercase().collect::<String>() + back_chars.as_str())?;
            if self.language.match_extra(&back_small, &[(form.pattern.clone(), form.canonical.clone())]).as_deref() == Some(text) {
                fits.push((line, pattern_form(&form.pattern, &form.canonical)));
            }
        }
        let sense = fits.first()?.1.sense;
        let chosen = self.variants.choose_form(me, sense, rng).and_then(|key| fits.iter().position(|(_, k)| *k == key));
        Some(fits.swap_remove(chosen.unwrap_or(0)))
    }

    /// The line as the adapter reads it for a listener. The listeners of a line mostly share the context, and it
    /// is read once for each context there is.
    pub(super) fn read_line(&mut self, text: &str, cx: &LanguageContext) -> (lingua::plan::ListenerReading, Option<lingua::diagnostics::Rejections>) {
        if let Some((_, read, evidence)) = self.line_reads.iter().find(|k| k.0 == *cx) {
            return (read.clone(), evidence.as_ref().filter(|(source, _)| source == text)
                .map(|(_, details)| details.clone()));
        }
        let facts = self.language.listener_facts(cx);
        let read = || self.language.read_for_listener(text, &lingua::mcl::Context::default(), &facts.view());
        let (result, evidence) = if self.lab.is_some() {
            let (result, evidence) = lingua::diagnostics::capture(text, read);
            (result, Some(evidence))
        } else {
            (read(), None)
        };
        self.line_reads.push((cx.clone(), result.clone(), evidence.as_ref()
            .map(|details| (text.to_owned(), details.clone()))));
        (result, evidence)
    }

    /// The words of a line as one who attends reads them.
    fn concepts_heard(&mut self, text: &str, cx: &LanguageContext, everything: &LanguageContext) -> Vec<Concept> {
        let with = LanguageContext {
            referents: cx.referents.clone(),
            last: cx.last.clone(),
            mentions: cx.mentions.clone(),
            speaker_name: cx.speaker_name.clone(),
            addressee_name: cx.addressee_name.clone(),
            ..everything.clone()
        };
        let full = analysed(&mut self.line_analyses, &*self.language, text, &with);
        let mut used = Vec::new();
        if let Some(c) = full.readings.first().filter(|r| r.confidence >= 50).and_then(|r| r.utt.content.as_ref()) {
            concepts_of(c, &mut used);
        }
        used
    }

    /// Organic mode: a word heard in a sentence that was understood becomes understood at once; it
    /// is never said before it is grounded (`perceive`). What is spoken of enters the working context.
    pub(super) fn acquire(&mut self, who: PersonId, text: &str, cx: &LanguageContext, everything: &LanguageContext) {
        let used = self.concepts_heard(text, cx, everything);
        if used.is_empty() {
            return;
        }
        let Some(v) = self.vocab.get_mut(&who.0) else { return };
        let rep = self.repertoires.entry(who.0).or_default();
        for c in used {
            let known = v.knows.binary_search(&c).is_ok();
            if !c.is_verb() {
                rep.mention(c, None);
            }
            if rep.understood(c, known) == Gain::Receptive {
                if let Err(at) = v.knows.binary_search(&c) {
                    v.knows.insert(at, c);
                    self.counters.learnt += 1;
                }
            }
        }
    }

    /// Organic mode: `who` met the thing a word names (a sale, a gift, being shown it). A word it had
    /// heard is said from now on; one it never heard is not taught by the sight.
    pub(super) fn perceive(&mut self, who: PersonId, concept: Concept, settled: bool, g: &Ground) {
        let (known, says) = {
            let v = self.vocab_of(who, g);
            (v.knows.binary_search(&concept).is_ok(), v.says.binary_search(&concept).is_ok())
        };
        let rep = self.repertoires.entry(who.0).or_default();
        rep.identify(concept, None);
        if settled {
            rep.confirm(concept, None);
        }
        if rep.grounded(concept, known, says) == Gain::Productive {
            if let Some(v) = self.vocab.get_mut(&who.0) {
                if let Err(at) = v.says.binary_search(&concept) {
                    v.says.insert(at, concept);
                }
            }
        }
    }

    /// Counts the concepts a listener who paid attention would have read had
    /// they known the word; at the third hearing it is theirs.
    pub(super) fn learn(&mut self, who: PersonId, text: &str, cx: &LanguageContext, everything: &LanguageContext) {
        let used = self.concepts_heard(text, cx, everything);
        if used.is_empty() {
            return;
        }
        let Some(v) = self.vocab.get_mut(&who.0) else { return };
        for c in used {
            if v.knows.binary_search(&c).is_ok() && v.says.binary_search(&c).is_ok() {
                continue;
            }
            let n = match v.heard.iter_mut().find(|h| h.0 == c) {
                Some(h) => {
                    h.1 = h.1.saturating_add(1);
                    h.1
                }
                None => {
                    v.heard.push((c, 1));
                    1
                }
            };
            if n == LEARN {
                if let Err(at) = v.knows.binary_search(&c) {
                    v.knows.insert(at, c);
                    self.counters.learnt += 1;
                }
            }
            if n == 2 * LEARN {
                if let Err(at) = v.says.binary_search(&c) {
                    v.says.insert(at, c);
                }
            }
        }
    }
}
