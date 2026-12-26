//! A listener takes a line up: what the player is heard saying, and engaging in the exchange.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

/// Whether the line says the speaker saw it themselves, naming nothing seen.
pub(crate) fn saw_it(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Ent, Node, NodeId, Role, Tense};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id): &(Role, NodeId)| m.nodes.get(usize::from(id.0)));
    m.act == lingua::mcl::Act::Assert && legend::name_of(*concept) == "See" && !attrs.negative && matches!(attrs.tense, Some((Tense::Past, _)))
        && matches!(role(Role::Agent), Some(Node::En(Ent::Speaker)))
        // "it" is left open, or is bound to the thing told of when the line says it was seen
        && match role(Role::Theme) {
            Some(Node::En(Ent::Unknown)) => true,
            Some(Node::En(Ent::Desc { given: true, .. })) => m.source == lingua::mcl::Source::Saw,
            _ => false,
        }
}

/// Whether a line of a visitor opens a talk with a resident as a greeting does (lingua.md 22.20, decision 307): a
/// greeting, or a statement of the speaker about themselves ("My name is Anna.", "I am tired."), the speaker as
/// agent or owner. Who answers is decided by the caller, as for a greeting.
pub(super) fn opens_talk(utt: &Utterance) -> bool {
    match utt.act {
        Act::Greet => true,
        Act::Assert => utt.content.as_ref().is_some_and(|c| c.agent == Arg::Speaker || c.owner == Arg::Speaker),
        _ => false,
    }
}

/// What the port made of one line, as far as the raw-text fallback for questions about work is concerned (card D41).
/// It is read off the reading itself (`TurnReadings`), never off the text again: no second tokenizer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum LineRead {
    /// The port gave at least one turn.
    Read,
    /// More content words than the chart reads (docs/lingua.md 22.19): refused whole, with its span unsupported.
    OverLimit,
    /// The search stopped at a limit other than the word budget, so a reading may be missing.
    SearchExhausted,
    /// The port ran to its end and found no turn.
    NotUnderstood,
}

impl LineRead {
    pub(super) fn of(read: &lingua::plan::TurnReadings) -> Self {
        let refused = read.gaps.iter().any(|g| matches!(g, lingua::plan::Gap::Unsupported(_)));
        match (read.truncated, read.turns.is_empty()) {
            (true, true) if refused => Self::OverLimit,
            (true, _) => Self::SearchExhausted,
            (false, true) => Self::NotUnderstood,
            (false, false) => Self::Read,
        }
    }

    /// Whether the raw words may still be matched against the shape of a question about work. A line the port refused
    /// for its length never is: its first words are no question, however valid their start.
    pub(super) fn allows_raw_frame(self) -> bool {
        self != Self::OverLimit
    }
}

impl Chat {
    /// Evaluate the turn against the context *before* admitting its contents.
    /// Admission and the reply use the same level, even when the previous topic differs.
    pub(super) fn player_listening(&self, listener: PersonId, u: &Utter, a: &Analysis, addressed: bool, reads: bool, g: &Ground, now: GameTime) -> u8 {
        if !self.organic.listening {
            return 100;
        }
        let conv = self.conv_of(listener, u.speaker).map(|i| &self.convs[i]).filter(|c| !c.closed && c.ctx.turn > 0);
        let prev = conv.and_then(|c| c.members.iter().find(|m| m.who == listener).map(|m| m.engagement));
        let focus = conv.filter(|_| self.organic.focus).map(|c| c.ctx.focus_concepts()).unwrap_or_default();
        let msg = a.readings.first().map(|r| self.language.heard(r).0);
        let turn = crate::listening::ListenTurn {
            listener, speaker: u.speaker, prev, addressed, streak: conv.map_or(1, |c| c.ctx.turn / 2 + 1),
            msg: msg.as_ref(), profile_reads: reads, has_unknown: !a.unknown.is_empty() || !a.class_only.is_empty(), g,
        };
        let mut stakes = self.stakes(&turn, now);
        // A request to continue a story still has a conversation to finish.
        // An unrelated question cannot borrow that interest.
        if self.organic.focus && conv.is_some_and(|c| c.anchor == interpret::Anchor::News || c.story.as_ref().is_some_and(|s| s.nearest(now)))
            && a.readings.first().is_some_and(|r| r.utt.act == Act::AskWh(lingua::acts::Wh::What)
                && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Happen)) {
            stakes.unfinished = true;
        }
        crate::listening::selective(&turn, &focus, self.organic.memory.then_some(&self.memory), now, stakes)
    }

    /// A line of the player that a resident attended and heard clearly (lingua.md 13.7, step 3S8c): the
    /// reader's reading, normalised, is kept for the listener (`take_heard`), or its refusal is (`kept_of`).
    pub(super) fn hear_player(&mut self, listener: PersonId, speaker: PersonId, a: &Analysis, g: &Ground, now: GameTime, listening_lvl: u8) {
        let Some(r) = a.readings.first() else { return };
        let trust = g.soc.minds.relation(listener, speaker).trust;
        let people = &g.sim.world().people;
        // A name the listener knows: a person they have met, whose name or first name it is, and only one.
        let known = |name: &str| -> Option<PersonId> {
            let mut met = people.iter().enumerate().filter(|(i, p)| {
                let first = p.name.split_whitespace().next().unwrap_or("");
                (p.name == name || first == name) && g.soc.minds.relation(listener, PersonId(*i as u32)).familiarity > 0
            });
            let (i, _) = met.next()?;
            met.next().is_none().then_some(PersonId(i as u32))
        };
        let worldgraph = self.organic.worldgraph;
        let rule = |c: &know::claim::Claim| crate::plausible::plausible_with(c, listener, speaker, g, worldgraph).0;
        let likely: Option<&dyn Fn(&know::claim::Claim) -> u8> = (self.organic.canon || self.organic.norms).then_some(&rule as &dyn Fn(&know::claim::Claim) -> u8);
        let h = crate::hear::Hearing { listener, speaker, trust, now, known: &known, places: &g.sim.world().places, likely };
        // A joined line about oneself keeps the facts of each of its clauses (lingua.md 22.20).
        let parts: Vec<&lingua::speech_plan::Reading> = if a.sentences.len() > 1 { a.sentences.iter().collect() } else { vec![r] };
        for part in &parts {
            for said in crate::player_facts::read(part, given_name(Some(&part.utt))) {
                self.facts.keep(listener, speaker, said, trust, now);
            }
        }
        // An affront or a kindness is taken by its meaning; an affront is no fact about the world to keep.
        let appraise = self.organic.appraise;
        let meanings: Vec<lingua::mcl::Message> = parts.iter().map(|part| {
            let m = default_tongue().heard(part).0;
            if appraise { crate::wrongdoing::normalise(&m, speaker, listener, g) } else { m }
        }).collect();
        let kinds: Vec<Option<crate::slight::Kind>> = meanings.iter().map(|m| crate::slight::classify_with(m, speaker, listener, appraise)).collect();
        self.slights.extend(kinds.iter().flatten().map(|&kind| crate::slight::Felt { who: listener, by: speaker, kind }));
        // The claim of each clause is normalised in the order said, with the same scope, doubt and listening as a line of
        // one clause: a clause that is no assertion, is quoted or conditional, or names someone unknown is refused with
        // its own reason and does not take the others with it. The same claim said twice in one line is kept once.
        let mut stored: Vec<crate::hear::Heard> = Vec::new();
        let mut refused: Vec<crate::hear::Why> = Vec::new();
        let before = self.last_claim.get(&(listener.0, speaker.0)).filter(|c| now.since(c.held.acquired) < GameTime::DAY)
            .map(|c| c.held.claim.clone());
        for (part, kind) in parts.iter().zip(&kinds) {
            if kind.is_some_and(crate::slight::Kind::affront) {
                refused.push(crate::hear::Why::Act);
                continue;
            }
            // a part that goes on from the deed told last fills what it left open
            let last = stored.last().map(|s| &s.held.claim).or(before.as_ref());
            if let Some(full) = last.and_then(|c| crate::hear::filled(c, part, &h, self.organic.wide_memory, listening_lvl)) {
                stored.pop();
                stored.push(full);
                self.filled.push(listener);
                continue;
            }
            let claims = if appraise {
                crate::hear::normalise_deed_line(part, &h, self.organic.wide_memory, listening_lvl)
            } else {
                crate::hear::normalise_line(part, &h, self.organic.wide_memory, listening_lvl)
            };
            match claims {
                Ok(claims) => {
                    for heard in claims {
                        if !stored.iter().any(|s| s.held.claim == heard.held.claim) {
                            stored.push(heard);
                        }
                    }
                }
                Err(e) => refused.push(e.why),
            }
        }
        // `kept_of` says the last of them: a claim kept outranks the refusal of another clause.
        for why in refused {
            self.kept.push((listener, Kept::Refused(why)));
        }
        // "I saw it.": the claim told before is surer, and is kept again.
        if meanings.iter().any(saw_it) {
            // "I saw it." is no fact of its own: it must not take the place of the one it speaks for.
            stored.clear();
            if let Some(claim) = self.last_claim.get_mut(&(listener.0, speaker.0)).filter(|c| c.held.claim.is_deed() || c.held.claim.wrong()) {
                let confidence = &mut claim.held.confidence.0;
                *confidence = confidence.saturating_add(kernel::Unit::from_percent(20).0).min(kernel::Unit::from_percent(95).0);
                self.surer.push((listener, claim.clone()));
            }
        }
        for heard in stored {
            self.last_claim.insert((listener.0, speaker.0), heard.clone());
            self.kept.push((listener, Kept::Stored(Box::new(heard.clone()))));
            self.heard.push((listener, heard));
        }
    }

    /// What `me` promised to keep to itself, in the order of the map.
    pub(super) fn hushed(&self, me: PersonId) -> Vec<know::claim::Claim> {
        self.secrets.iter().filter(|((by, _), _)| *by == me.0).map(|(_, claim)| claim.clone()).collect()
    }

    /// "Don't tell anyone.": what this speaker told last is not passed on, once the reply has promised that.
    fn keep_secret(&mut self, me: PersonId, speaker: PersonId, a: &Analysis, turn: &reply::Turn) {
        let parts = if a.sentences.len() > 1 { &a.sentences } else { &a.readings };
        let asked = parts.iter().any(|r| crate::answers::requests::asks_silence(&default_tongue().heard(r).0));
        let promised = turn.parts.iter().map(|p| &p.said.plan.utt)
            .any(|u| u.act == Act::Refuse && u.content.as_ref().is_some_and(|c| c.pred == Concept::Tell && c.agent == Arg::Speaker));
        if let Some(heard) = self.last_claim.get(&(me.0, speaker.0)).filter(|_| asked && promised) {
            let claim = heard.held.claim.clone();
            self.secrets.insert((me.0, claim.message().to_bytes()), claim);
        }
    }

    /// `me` is the one who answers: join the conversation, plan the reply and
    /// set its deadline. False when they choose silence.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn engage(&mut self, me: PersonId, u: &Utter, now: GameTime, g: &Ground, analysis: Analysis, delivery: &Delivery, resolved: interpret::Reading, read: LineRead, partial: Option<lingua::plan::Partial>, minds: Option<&mut Minds>) -> bool {
        let interpret::Reading { level, gap, mut dialogue, completed, mut before, graph, reader, relative, .. } = resolved;
        let staged = self.lab.as_ref().filter(|lab| lab.trace_stages).map(|_| {
            let mut t = crate::trace::Trace::default();
            t.push("read", format!("reader={} readings={} unknown={} class_only={} unsupported={}", reader.unwrap_or("legacy"),
                analysis.readings.len(), analysis.unknown.len(), analysis.class_only.len(), analysis.unsupported.is_some()));
            t.push("construction", graph.unwrap_or_else(|| "none".to_string()));
            t
        });
        let mut analysis = analysis;
        let filled = self.filled.contains(&me);
        // "it" in a line that filled a claim is the thing of that deed, whatever the reader took it for
        if let Some(heard) = self.last_claim.get(&(me.0, u.speaker.0)).filter(|_| filled) {
            crate::hear::point_at(&mut analysis, &heard.held.claim);
        }
        let line = &delivery.heard;
        let since = self.conv_of(me, u.speaker).filter(|&i| !self.convs[i].closed).map(|i| now.since(self.convs[i].last_at).min(u64::from(u32::MAX)) as u32);
        let at = match self.conv_of(me, u.speaker) {
            Some(i) if !self.convs[i].closed => i,
            _ => {
                self.convs.retain(|c| {
                    !(c.members.iter().any(|m| m.who == me) && c.members.iter().any(|m| m.who == u.speaker))
                });
                let id = self.next_conv;
                self.next_conv += 1;
                self.convs.push(Conv {
                    id,
                    members: vec![
                        Member { who: u.speaker, engagement: 0, last: now },
                        Member { who: me, engagement: 0, last: now },
                    ],
                    ctx: Context::new(id),
                    refs: Vec::new(),
                    last: None,
                    mentions: Vec::new(),
                    relatives: Vec::new(),
                    last_at: now,
                    closed: false,
                    newest: Vec::new(),
                    quote: None,
                    open: Vec::new(),
                    pardoned: Vec::new(),
                    haggled: 0,
                    manner: Default::default(),
                    order: None,
                    last_said: None,
                    last_parts: None,
                    last_ground: None,
                    told_news: None,
                    which: None,
                    forms: Vec::new(),
                    dispute: None,
                    locations: Vec::new(),
                    anchor: interpret::Anchor::None,
                    story: None,
                    suspended: None,
                    claim: None,
                    reports: Vec::new(),
                    delivered_news: Vec::new(),
                    follow_topic: None,
                    asked: None,
                    clarification: None,
                    exchange: None,
                    last_told: None,
                    last_heard: None,
                    started: now,
                    guess: None,
                    opens: Vec::new(),
                });
                self.convs.len() - 1
            }
        };
        let listener_profile = self.organic.listening.then(|| self.vocab_of(me, g).profile);
        let heard_mcl = (self.organic.focus || self.organic.listening)
            .then(|| analysis.readings.first().map(|r| self.language.heard(r).0))
            .flatten();
        let conv = &mut self.convs[at];
        conv.note_location(me, u.speaker, None);
        let prev_listening = (conv.ctx.turn > 0)
            .then(|| conv.members.iter().find(|m| m.who == me).map_or(100, |m| m.engagement));
        conv.last_at = now;
        conv.ctx.next_turn(u.speaker);
        let streak = conv.ctx.turn.div_ceil(2).max(1);
        let listening_lvl = listener_profile.map(|prof| {
            if let Some(level) = level {
                return level;
            }
            let addressed = u.to == Some(me) || g.name(me).is_some_and(|n| names_in(line, &n));
            let profile_reads = heard_mcl.as_ref().is_none_or(|m| prof.reads(m));
            crate::listening::compute(&crate::listening::ListenTurn {
                listener: me,
                speaker: u.speaker,
                prev: prev_listening,
                addressed,
                streak,
                msg: heard_mcl.as_ref(),
                profile_reads,
                has_unknown: !analysis.unknown.is_empty() || !analysis.class_only.is_empty(),
                g,
            })
        });
        for m in &mut conv.members {
            m.engagement = if m.who == me { listening_lvl.unwrap_or(100) } else { 100 };
            m.last = now;
        }
        if self.organic.focus {
            if let Some(mut hm) = heard_mcl {
                resolve_names_for_focus(&mut hm, me, u.speaker, false, g);
                conv.ctx.ingest_message(&hm, u.speaker);
            }
        }
        // A visitor who speaks to someone is never met with silence, however little of them is listening.
        if listening_lvl == Some(0) && (g.resident(u.speaker) || u.to != Some(me)) {
            return false;
        }
        match conv.newest.iter_mut().find(|n| n.0 == u.speaker) {
            Some(n) => n.1 = u.id,
            None => conv.newest.push((u.speaker, u.id)),
        }
        // A local description is for answering only. Intake and the speaker's
        // facts have already seen the original reading.
        let mut reconstructed = false;
        if self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent
            && !g.resident(u.speaker) && u.to == Some(me) && delivery.understood && !filled {
            let action = relatives::accept(&mut conv.relatives, (u.speaker, me), u.id, now,
                relative, &conv.mentions, &mut analysis, &*self.language);
            match action {
                relatives::Outcome::Bound => {
                    reconstructed = true;
                    dialogue = reply::Dialogue::Ordinary;
                    before.information_only = true;
                }
                relatives::Outcome::Which(kind) => dialogue = reply::Dialogue::WhichRelative(kind),
                relatives::Outcome::Unchanged => {}
            }
        }
        let reading = analysis.readings.first().map(|r| r.utt.clone());
        // End the talk at intake only on the same authority as a delivered Leave.
        let farewell = reading.as_ref().is_some_and(|r| r.act == Act::Farewell)
            && (g.resident(u.speaker) || delivery.understood && !before.information_only
                && matches!(before.binding, Some(interpret::Binding::Farewell)));
        let mut ctx = conv.ctx.clone();
        // The plan made now and the one made when the line is said must see the same open prices.
        if self.organic.episodes && self.mode == SpeechMode::Organic && dialogue == reply::Dialogue::Ordinary {
            self.restore_quotes(at, me, u.speaker, now, g);
        }
        let g2 = g.with_quote(self.convs[at].quote);
        // The mind of the one who would answer weighs whether to, and how fast.
        let (speak, decision) = match minds {
            Some(m) => {
                let act = reading.as_ref().map(|r| r.act);
                let kind = match act {
                    Some(Act::AskIf | Act::AskWh(_)) => LineKind::Question,
                    Some(Act::Request | Act::Offer | Act::Propose) => LineKind::Request,
                    _ if reading.as_ref().is_some_and(opens_talk) => LineKind::Greeting,
                    _ => LineKind::Other,
                };
                let feel = g.soc.affect_of(me, g.sim.tension(me));
                let f = SpeakFeatures {
                    willing: reply::willing_toward(me, u.speaker, g),
                    familiarity: g.soc.minds.relation(me, u.speaker).familiarity,
                    addressed: u.to == Some(me),
                    kind,
                    arousal: feel.map_or(0, |a| (a.arousal.0.clamp(0, 65_536) * 100 / 65_536) as u8),
                    hunger: g.living.map_or(0, |l| l.hunger(me)).min(100),
                    work_pressing: reply::pledged(me, g),
                    since_secs: since,
                };
                m.speak_decision(me, &f, now.day() as u32)
            }
            None => (Default::default(), None),
        };
        let open = self.convs[at].open.clone();
        let suspicion = if self.mode == SpeechMode::Organic { self.motives.suspicion(me, u.speaker, now) } else { 0 };
        let known = self.known_names.as_deref();
        let facts = self.facts.of(me, u.speaker);
        let again_plan = self.convs[at].last_said.as_ref().filter(|l| l.0 == me).map(|l| l.1.clone());
        let news_plan = self.convs[at].told_news.as_ref().filter(|l| l.0 == me).map(|l| l.1.clone());
        let debts = self.debts_between(me, u.speaker, now, g.living);
        let hushed = self.hushed(me);
        let tr = reply::Trade { expected_wh: None, hushed: &hushed, filled, guard_sales: self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent && !g.resident(u.speaker), organic: self.mode == SpeechMode::Organic, infer: self.mode == SpeechMode::Organic && self.organic.infer, og: crate::deceit::Og::of(self.organic, &self.lies, &self.overheard), open: &open, suspicion, known, facts, prev_name: self.facts.superseded_name(me, u.speaker, now), again: again_plan.as_ref(), ladder: self.organic.ladder, repair: self.organic.repair, wide_memory: self.organic.wide_memory, focus_on: self.organic.focus, listening: listening_lvl, memory: self.organic.memory.then_some(&self.memory), heard: Some(now), told: self.convs[at].story.as_ref().map_or(&[][..], |s| s.told.as_slice()), telling: self.convs[at].story.as_ref().and_then(|s| s.topic.as_ref()), claimed: self.last_claim(me, u.speaker).is_some(), recent: self.convs[at].story.as_ref().map_or(&[][..], |s| s.recent.as_slice()), since: self.organic.memory.then_some(self.convs[at].started), last_question: self.convs[at].exchange.as_ref().map(|e| e.question), last_told: self.convs[at].last_told.filter(|(by, _)| *by == me).map(|(_, fp)| fp), last_heard: self.convs[at].last_heard.filter(|(by, _)| *by == me).map(|(_, fp)| fp), debts: &debts, chain: self.chain.as_deref(), episodes: self.organic.episodes.then_some(&self.episodes), assertion: self.convs[at].claim.as_ref().filter(|c| c.shared(me, u.speaker)).and_then(|c| c.proposition.as_deref()), reports: &self.convs[at].reports, delivered_news: &self.convs[at].delivered_news, said_on: self.convs[at].last_ground, news: news_plan.as_ref(), recalled: None, aside: self.convs[at].story.as_ref().is_some_and(|s| s.aside), beside: None, modes: self.family_modes, family_trace: None, dispute: self.convs[at].dispute.filter(|&(by, to, _)| by == me && to == u.speaker).map(|(_, _, source)| source), intent: self.mode == SpeechMode::Organic && self.organic.intent, canon: self.mode == SpeechMode::Organic && self.organic.canon, norms: self.mode == SpeechMode::Organic && self.organic.norms, learning: self.mode == SpeechMode::Organic && self.organic.learning, basis: self.mode == SpeechMode::Organic && self.organic.basis, worldgraph: self.mode == SpeechMode::Organic && self.organic.worldgraph, peel: self.mode == SpeechMode::Organic && self.organic.peel, appraise: self.mode == SpeechMode::Organic && self.organic.appraise, idiolect: self.mode == SpeechMode::Organic && self.organic.idiolect, initiative: self.mode == SpeechMode::Organic && self.organic.initiative, orders: self.mode == SpeechMode::Organic && self.organic.orders, pressed: self.mode == SpeechMode::Organic && self.turns.pressed(me, u.speaker), offers: &self.offers, trace: None };
        let planned = if gap.as_ref().is_some_and(|t| t.certain && self.language.trouble_question(t, line).is_some()) {
            // "My name is" and no name: the name is asked for, as a question that waits for it (RAPORT A3), not a bare "what?".
            let asks_name = g_open_predicate(gap.as_ref()) && reply::naming::introduction_without_name(&analysis);
            let ask = if asks_name { reply::naming::ask_name(reply::register_for(me, u.speaker, &g2)) } else { crate::answers::nonanswer::not_followed(None, lingua::marks::Register::Plain) };
            Some(reply::Turn::of(vec![ask], 0, None, 0))
        } else {
            reply::respond_to(dialogue, me, &analysis, &mut ctx, &g2, now, speak.score, &tr)
                .map(|t| if tr.basis { crate::answers::news::grounded(t, me, u.speaker, &g2, now) } else { t })
        };
        // A garbled age ("How old I am 42 years old") that nothing placed is not met with "I see.": the years it seems to give are
        // asked back, and kept only when confirmed (`age_check.rs`).
        let planned = match (planned, self.language.guessed_age(line)) {
            (Some(turn), Some(years)) if self.mode == SpeechMode::Organic && !g.resident(u.speaker) && turn.parts.len() == 1 && super::age_check::is_blank_answer(&turn.parts[turn.main].said.plan) => {
                Some(reply::Turn::one(super::age_check::check_back(years, reply::register_for(me, u.speaker, &g2)), None, turn.latency))
            }
            (planned, _) => planned,
        };
        self.keep_heard(at, me, u.speaker, line, &analysis, reading.as_ref(), g);
        let conv = &mut self.convs[at];
        // An anonymous mention keyed only by kind would merge two sisters.
        // Leave named people and their resident identities in the ordinary reader.
        if relative.is_some() {
            conv.mentions.retain(|m| m.kind != lingua::mentions::Kind::Person || m.id.is_some()
                || m.name.is_some() || !conv.relatives.iter().any(|r| r.pair == (u.speaker, me) && r.kind == m.concept));
        }
        conv.last = reading;
        let cid = conv.id;
        // A newer line of the same speaker replaces any reply still waiting.
        if farewell {
            conv.closed = true;
            self.turns.end(me, u.speaker);
        }
        if self.mode == SpeechMode::Organic {
            // Only what this line supersedes goes: the listener's reply still waiting to this
            // speaker. An answer owed to someone else (or by the speaker) stays owed.
            self.pending.retain(|p| !(p.conv == cid && p.me == me && p.speaker == u.speaker));
        } else {
            self.pending.retain(|p| p.conv != cid);
        }
        match planned {
            None => false,
            Some(turn) => {
                self.keep_secret(me, u.speaker, &analysis, &turn);
                if let (Some(interpret::Binding::Quote), Some(Deed::Sell { thing, qty, coins })) = (before.binding, turn.deed()) {
                    before.sale = Some((*thing, *qty, *coins));
                }
                let latency = turn.latency;
                // The pace of the one who answers (2S2): patience and fear move the delay; a long
                // line is cut into by one who is ready to, and the answer then comes at once.
                let paced = if self.mode == SpeechMode::Organic { reply::pace(me, u.speaker, g, line.split_whitespace().count()) } else { reply::Pace { delay: 0, cut_in: false } };
                self.counters.cut_in += u32::from(paced.cut_in);
                let wait = if paced.cut_in { 0 } else { i64::from(latency) + i64::from(speak.delay_secs) + i64::from(paced.delay) };
                let unread = !delivery.understood || analysis.readings.is_empty()
                    || !analysis.unknown.is_empty() || !analysis.class_only.is_empty();
                let work = (unread && read.allows_raw_frame() && self.mode == SpeechMode::Organic && self.organic.worldgraph
                    && dialogue == reply::Dialogue::Ordinary && !g.resident(u.speaker))
                    .then(|| crate::answers::frames_q::from_text(line)).flatten();
                self.pending.push(Pending {
                    work,
                    before: before.for_delivery(delivery.understood),
                    conv: cid,
                    me,
                    speaker: u.speaker,
                    because: u.id,
                    heard_at: now,
                    due: now.plus(wait.max(0) as u64),
                    volume: u.volume,
                    heard: analysis,
                    understood: delivery.understood,
                    reconstructed,
                    filled,
                    report: Report::None,
                    line: line.clone(),
                    completed,
                    partial,
                    dialogue,
                    gap,
                    bias: speak.score,
                    decision,
                    looking: false,
                    stages: staged,
                });
                true
            }
        }
    }
}

/// Whether the trouble of a line is a cut-off predicate ("My name is"): the line stops at the slot after the verb.
fn g_open_predicate(t: Option<&lingua::verdict::Trouble>) -> bool {
    t.is_some_and(|t| matches!(t.kind, lingua::verdict::Kind::Open { slot: lingua::verdict::Slot::Predicate, .. }))
}
