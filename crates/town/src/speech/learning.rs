//! Learning from a line: steps, own forms, acquiring and perceiving concepts.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

impl Chat {
    /// With `learning`, what the player's line teaches (docs/lingua.md 22.16): "A crossbow is a kind of bow." coins a word; a
    /// fragment after the resident's own "What is a crossbow?" does too; a line of a new form is asked about by the line it
    /// could mean, and "yes" learns the form (the line is then answered as the one it means) and "no" drops it.
    pub(super) fn learn_step(&mut self, p: &Pending, ci: usize, now: GameTime, gm: &mut GroundMut) -> Option<Step> {
        use lingua::english::{learn, lead::Response};
        if self.mode != SpeechMode::Organic || !self.organic.learning || p.looking || p.speaker.index() < gm.sim.bodies().len() {
            return None;
        }
        let day = now.day() as u32;
        let cx = {
            let g = gm.ground();
            self.lang(p.me, p.speaker, &g)
        };
        let guess = match self.convs[ci].guess.take() {
            Some(g) if g.me == p.me && g.from == p.speaker && now.0.saturating_sub(g.at.0) <= 10 * GameTime::MINUTE => Some(g),
            Some(g) if !(g.me == p.me && g.from == p.speaker) => {
                self.convs[ci].guess = Some(g);
                None
            }
            _ => None,
        };
        if let Some(g) = guess {
            let answer = p.line.trim().trim_end_matches(['.', '!', '?']).to_lowercase();
            if ["yes", "yeah", "yep", "sure", "ok", "okay", "right", "exactly", "i do"].contains(&answer.as_str()) {
                self.repertoires.entry(p.me.0).or_default().learn_pattern(&g.hyp.pattern, &g.hyp.canonical, p.speaker.0, day);
                let again = Engine.analyze(&g.hyp.line, &cx);
                return Some(Step::Reread(again, g.hyp.line));
            }
            if ["no", "nope", "not really", "no thanks"].contains(&answer.as_str()) {
                return Some(Step::Reply(Response::NoFollow));
            }
        }
        if let Some(def) = learn::definition(&p.line, &cx) {
            let entry = self.organic.worldgraph.then(|| crate::graph_view::entry_taught(&def.word, def.parent, &p.line)).flatten();
            self.repertoires.entry(p.me.0).or_default().coin_entry(&def.word, def.parent, p.speaker.0, day, entry);
            return Some(Step::Reply(Response::Learnt));
        }
        if let Some(word) = self.repertoires.get_mut(&p.me.0).and_then(|r| r.take_wondering(p.speaker.0, day)) {
            if let Some(parent) = learn::parent_fragment(&p.line, &cx) {
                let entry = self.organic.worldgraph.then(|| crate::graph_view::entry_taught(&word, parent, &p.line)).flatten();
                self.repertoires.entry(p.me.0).or_default().coin_entry(&word, parent, p.speaker.0, day, entry);
                return Some(Step::Reply(Response::Learnt));
            }
        }
        // "What is a crossbow?" of a word this resident was taught: what it was told, and by whom.
        if let Some(word) = crate::answers::coined::asks(&p.line) {
            if let Some((said, basis)) = self.repertoires.get(&p.me.0).and_then(|rep| crate::answers::coined::reply(rep, p.speaker, &word)) {
                return Some(Step::Told(said, basis));
            }
        }
        // A line understood through a rule the listener learnt (and not the reader's own) counts as a use of that rule.
        if p.understood {
            let rules = self.repertoires.get(&p.me.0).map(Repertoire::learned_rules).unwrap_or_default();
            if let Some(rule) = rules.iter().find(|r| lingua::english::intents::match_extra(&p.line, std::slice::from_ref(*r)).is_some()) {
                self.repertoires.entry(p.me.0).or_default().used(&rule.0);
            }
        }
        if p.dialogue == reply::Dialogue::Ordinary && (!p.understood || p.gap.is_some()) {
            if let Some(hyp) = learn::hypotheses(&p.line, &cx).into_iter().next() {
                let line = first_person(&hyp.line);
                return Some(Step::Asking(Response::Means(line), Guess { me: p.me, from: p.speaker, at: now, hyp }));
            }
        }
        None
    }

    /// A resident's own question in a form it learnt: "Do you want a drink?" is said "Fancy a drink?" once the form has been met
    /// often enough (`Repertoire::own_forms`). The rule is turned round (the canonical line as the pattern, the learnt pattern as
    /// the result) and used only when the result, read back through the learnt rule, is the very line it replaces.
    pub(super) fn own_form(&self, me: PersonId, text: &str, world: &world::World) -> Option<String> {
        use lingua::english::intents::match_extra;
        let curiosity = world.people.get(me.index())?.character.curiosity;
        let rep = self.repertoires.get(&me.0)?;
        let body = text.strip_suffix('?')?;
        let mut chars = body.chars();
        let first = chars.next()?;
        let small = first.to_lowercase().collect::<String>() + chars.as_str();
        for form in rep.own_forms(curiosity) {
            let canonical = form.canonical.trim_end_matches(['?', '.', '!']).to_lowercase();
            let Some(said) = match_extra(&small, &[(canonical, form.pattern.clone())]) else { continue };
            let mut letters = said.trim_end_matches(['?', '.', '!']).chars();
            let Some(head) = letters.next() else { continue };
            let line = format!("{}{}?", head.to_uppercase().collect::<String>(), letters.as_str());
            let back = line.strip_suffix('?').unwrap_or(&line);
            let mut back_chars = back.chars();
            let back_small = back_chars.next().map(|f| f.to_lowercase().collect::<String>() + back_chars.as_str())?;
            if match_extra(&back_small, &[(form.pattern.clone(), form.canonical.clone())]).as_deref() == Some(text) {
                return Some(line);
            }
        }
        None
    }

    /// Organic mode: a word heard in a sentence that was understood becomes understood at once; it
    /// is never said before it is grounded (`perceive`). What is spoken of enters the working context.
    pub(super) fn acquire(&mut self, who: PersonId, text: &str, cx: &LanguageContext, everything: &LanguageContext) {
        let full = Engine.analyze(
            text,
            &LanguageContext {
                referents: cx.referents.clone(),
                last: cx.last.clone(),
                mentions: cx.mentions.clone(),
                speaker_name: cx.speaker_name.clone(),
                addressee_name: cx.addressee_name.clone(),
                ..everything.clone()
            },
        );
        let Some(r) = full.readings.first().filter(|r| r.confidence >= 50) else { return };
        let mut used = Vec::new();
        if let Some(c) = &r.utt.content {
            concepts_of(c, &mut used);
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
        let full = Engine.analyze(
            text,
            &LanguageContext {
                referents: cx.referents.clone(),
                last: cx.last.clone(),
                mentions: cx.mentions.clone(),
                speaker_name: cx.speaker_name.clone(),
                addressee_name: cx.addressee_name.clone(),
                ..everything.clone()
            },
        );
        let Some(r) = full.readings.first().filter(|r| r.confidence >= 50) else { return };
        let mut used = Vec::new();
        if let Some(c) = &r.utt.content {
            concepts_of(c, &mut used);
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
