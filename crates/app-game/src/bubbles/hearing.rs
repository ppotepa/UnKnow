//! What the player hears of the talks of the town: the ear, the bands, the lines kept and the names learnt.

use super::*;

impl Game {
    /// How far, in tiles, the player hears a talk whole and in part: from
    /// their Senses and Read skill. At the start, 5 and 10 tiles.
    pub fn ear(&self) -> (u32, u32) {
        let sheet = self.soc.people[self.player.index()].sheet;
        let reach = sheet.attribute(Attribute::Senses) as u32 * 3 + sheet.skill(Skill::Read) as u32 / 5;
        (reach / 5, reach * 2 / 5)
    }

    /// True when a person stands in the player's view, a fixed window round the player.
    pub(super) fn in_view(&self, who: PersonId) -> bool {
        let (x, y) = self.feet(who);
        let (w, h) = (world::built::UNIT * VIEW_HALF.0 / 4, world::built::UNIT * VIEW_HALF.1 / 4);
        self.indoors() || ((x - self.x).abs() <= w && (y - self.y).abs() <= h)
    }

    /// The band in which the player hears a talk now, from where they and the talkers stand.
    pub fn band(&self, t: &Talk) -> Band {
        if !self.observing || !self.with_player(t.speaker) || !self.with_player(t.other) {
            return Band::Out;
        }
        let steps = self.tile_of(t.speaker).steps_to(self.player_tile());
        band_for(steps, self.ear(), reads::loudness(&t.claim))
    }

    /// How much of a talk's bubble is drawn now, in quarters (4 whole, 1 a quarter): it fades in
    /// the last `FADE` frames of its time and is `None` once gone.
    pub fn talk_fade(&self, t: &Talk) -> Option<u8> {
        fade_of(t.until, self.age)
    }

    pub(crate) fn visible_talks(&self) -> impl Iterator<Item = (Band, &Talk)> {
        self.hearing.talks.iter().filter_map(|t| {
            if self.talk_fade(t).is_none() || !self.in_view(t.speaker) || !self.in_view(t.other) {
                return None;
            }
            let band = self.band(t);
            (band != Band::Out).then_some((band, t))
        })
    }

    /// What the speaker says when telling `claim` to `to`: a sentence by the
    /// speaker's own manner, firmer for a warning.
    pub(crate) fn tell_words_claim(&self, from: PersonId, to: PersonId, claim: &Claim, mark: u32) -> String {
        let sheet = self.soc.people[from.index()].sheet;
        let held = self.soc.minds.held(from, claim);
        let tone = if reads::loudness(claim) > 0 { Tone::Firm } else { Tone::Plain };
        let said = phrase::Utterance { act: Act::Tell, tone, claim: None, evidence: held.as_ref().map(|h| h.evidence).or(Some(Evidence::Told)), source: None, confidence: held.as_ref().map_or(Unit::from_percent(80), |h| h.confidence), about: None }.with_claim(claim);
        let tension = if from == self.player { self.player_tension } else { self.sim.tension(from) };
        let sp = phrase::Speaker { id: from, wits: sheet.attribute(Attribute::Wits), warmth: sheet.attribute(Attribute::Warmth), tension };
        let seed = draw(self.sim.world().params.seed, stream::VOICE, from.0 as u64, mark as u64, self.sim.now().0);
        phrase::say(&said, &sp, to, self.sim.now().day() as u32, &self.names(), seed)
    }

    /// Words every telling in a batch of reports, for the chronicle's line of
    /// it (written next) and for the bubble. Gives (mark, teller, listener, frame, sentence).
    pub(crate) fn speak_town(&mut self, reports: &[Report]) -> Vec<Spoken> {
        let mut out = Vec::new();
        for r in reports {
            if let What::Told { from, to, .. } | What::GroupTold { from, to, private: false, primary: true, .. } = &r.what {
                let claim = r.claim().expect("a telling carries a claim");
                let words = self.tell_words_claim(*from, *to, claim, r.mark);
                if self.journal.on {
                    self.journal.spoken.push((*from, *to, claim.clone(), words.clone()));
                }
                if *from != self.player {
                    out.push((r.mark, *from, *to, claim.clone(), words));
                }
            }
        }
        out
    }

    /// Starts each telling and catches what the player can hear. Called after
    /// the reports are written so the chronicle can point to the telling.
    pub(crate) fn hear_town(&mut self, told: Vec<Spoken>) {
        if !self.observing { return; }
        let began = self.sim.now();
        for (mark, speaker, other, claim, sentence) in told {
            let event = self.journal.event_of_mark(mark);
            let talk = Talk { speaker, other, claim, sentence, born: self.age, until: self.age + SHOW, began, mark, event, caught: Band::Out };
            self.hearing.talks.push(talk);
            self.catch_up(self.hearing.talks.len() - 1);
        }
    }

    /// True when these two people began a telling at this game instant.
    pub fn talked_now(&self, a: PersonId, b: PersonId) -> bool {
        self.hearing.talks.iter().any(|t| {
            t.began == self.sim.now() && ((t.speaker, t.other) == (a, b) || (t.speaker, t.other) == (b, a))
        })
    }

    /// True when a talk bubble stands near enough to `who` to be covered by theirs.
    pub fn talking_near(&self, who: PersonId) -> bool {
        let at = self.tile_of(who);
        self.visible_talks().any(|(_, t)| self.tile_of(t.speaker).steps_to(at) < 6)
    }

    /// One frame of hearing: talks that ended go, and a talk the player has
    /// come nearer to is caught the better for it.
    pub(crate) fn hear_step(&mut self) {
        self.project_speech();
        let now = self.sim.now();
        self.hearing.talks.retain(|t| now.since(t.began) < SHOW);
        for i in 0..self.hearing.talks.len() {
            self.catch_up(i);
        }
    }

    /// Shows what the player perceived of each emission not yet shown, in organic mode only: the
    /// own line as sent, others' lines as heard, one transcript line and at most one bubble for
    /// each `SpeechId`. Reads the town and changes none of it.
    pub(crate) fn project_speech(&mut self) {
        let age = self.age;
        self.hearing.speech.bubbles.retain(|b| b.until > age);
        if self.life.speech_mode() != SpeechMode::Organic {
            return;
        }
        let player = self.player;
        let fresh: Vec<(SpeechEmission, Option<HeardSpeech>)> = {
            let chat = self.life.chat();
            let done = &self.hearing.speech.done;
            chat.emissions()
                .iter()
                .filter(|e| !done.contains(&e.id))
                .map(|e| (e.clone(), chat.heard_log().iter().rev().find(|h| h.speech == e.id && h.listener == player).cloned()))
                .collect()
        };
        for (em, heard) in fresh {
            let seen = em.speaker.index() < self.sim.bodies().len() && self.with_player(em.speaker) && self.in_view(em.speaker);
            let shown = project(player, &em, heard.as_ref(), seen || em.speaker == player);
            // A reply to the player waits 60 to 120 frames behind the dots (`hold.rs`), in this order.
            if em.speaker != player && shown.to_me {
                let due = self.hearing.speech.due_of(em.id, em.speaker, &em.surface, age);
                if age < due {
                    continue;
                }
                self.hearing.speech.release(em.id);
            }
            if let Some(l) = shown.line {
                let own = em.speaker == player;
                let source = if own { crate::lines::Source::Said } else { crate::lines::Source::Heard };
                // A whisper or a call is marked in the stream by its channel, as the line is
                // written; a reply to the player is a line of that person's thread.
                let to = match em.target {
                    SpeechTarget::Person(p) if own => Some(self.known.short_label(self.sim.world(), p)),
                    _ => None,
                };
                let text = match crate::side::say::channel(shown.volume, to.as_deref()) {
                    Some(c) if l.speaker.is_some() => format!("{c}: {}", l.text),
                    _ => l.text.clone(),
                };
                let at = em.at;
                let (day, second) = (at.day() as u32, at.second_of_day() as u32);
                if let (Some(p), true) = (l.speaker, shown.to_me && !own) {
                    let view = &mut self.hearing.speech;
                    view.to_me.push((day, second, p));
                    if view.to_me.len() > REPLIES {
                        view.to_me.remove(0);
                    }
                }
                self.note_speech_line(at, source, l.speaker, text);
                if !own {
                    if let Some(h) = heard.as_ref().filter(|h| h.clarity.0 > 0) {
                        self.learn_names(em.speaker, &h.perceived_surface, shown.to_me, seen);
                    }
                }
            }
            if let (Some(mark), true) = (shown.bubble, self.hearing.speech.show) {
                let bubbles = &mut self.hearing.speech.bubbles;
                // One head, one bubble; at the cap the oldest goes (the transcript keeps its line).
                bubbles.retain(|b| b.who != em.speaker);
                if bubbles.len() >= MOST {
                    bubbles.remove(0);
                }
                let stay = match &mark {
                    Mark::Words(t) => stay(t),
                    Mark::Talking => SHOW,
                };
                bubbles.push(SpeechBubble { id: em.id, who: em.speaker, mark, whisper: shown.whisper, until: age + stay });
            }
            self.hearing.speech.done.push(em.id);
        }
        let live: Vec<SpeechId> = self.life.chat().emissions().iter().map(|e| e.id).collect();
        self.hearing.speech.done.retain(|id| live.contains(id));
        self.hearing.speech.keep_held(&live);
    }

    /// The player takes in the names a villager said in their hearing. The speaker's own name
    /// ("My name is Ada") ties to the face when the speaker is near and seen; a name said of
    /// another is heard, told by the speaker when the line was for the player, else overheard.
    pub(crate) fn learn_names(&mut self, speaker: PersonId, words: &str, to_me: bool, seen: bool) {
        let named = names_in(self.sim.world(), self.player.0, words);
        for who in named {
            if who == speaker {
                self.hear_name(who, if to_me { How::Greeted } else { How::Overheard }, seen);
            } else {
                self.hear_name(who, if to_me { How::Told(speaker) } else { How::Overheard }, false);
            }
        }
    }

    /// What of a talk is shown now: the whole sentence, some of it, or nothing.
    pub fn shown(&self, t: &Talk, band: Band) -> String {
        match band {
            Band::Near => t.sentence.clone(),
            Band::Middle => partial(&t.sentence, self.sim.world().params.seed, t.mark),
            _ => String::new(),
        }
    }

    /// Takes in a talk as far as the band the player stands in now allows,
    /// if that is better than what they caught before.
    pub(super) fn catch_up(&mut self, i: usize) {
        let t = &self.hearing.talks[i];
        let band = self.band(t);
        if band <= t.caught {
            return;
        }
        let (speaker, other, mark, event, began) = (t.speaker, t.other, t.mark, t.event, t.began);
        self.hearing.talks[i].caught = band;
        if band < Band::Middle {
            if band == Band::Far {
                self.note_catch_claim(began, crate::lines::Source::TooFar, speaker, String::new(), None);
            }
            return;
        }
        // The talk's claim is taken once, here; what the mind lowers is its view's, wrapped.
        let told = self.hearing.talks[i].claim.clone();
        let now = self.sim.now();
        let seed = self.sim.world().params.seed;
        let claim = if band == Band::Near {
            told
        } else {
            let steps = 1 + draw_below(seed, stream::TALK, self.player.0 as u64, mark as u64, 0x4845_4152, 2);
            let d = know::Draw { seed, who: self.player, salt: mark as u64 };
            self.soc.minds.lower_claim(&told, steps, d, now.day() as u32)
        };
        self.hear_spoken_of(&claim, speaker, other, How::Overheard, false);
        let words = self.shown(&self.hearing.talks[i], band);
        self.note_catch_claim(began, crate::lines::Source::Heard, speaker, words, Some(&claim));
        if self.soc.minds.held(self.player, &claim).is_some() {
            return;
        }
        self.soc.minds.absorb_held(self.player, claims::learned(&claim, 60, Evidence::Hearsay, 1, now));
        let from = self.known.get(speaker).filter(|a| a.face.is_some()).map(|_| speaker);
        self.hearing.heard.push(Overheard { claim: claim.clone(), from, mark });
        let how = format!("overheard:{}{}", if band == Band::Near { "near" } else { "middle" }, from.map_or(String::new(), |p| format!(" from:{}", self.journal.name(p))));
        self.jot_learnt_claim(self.player, &claim, &how, &[event]);
    }
}
