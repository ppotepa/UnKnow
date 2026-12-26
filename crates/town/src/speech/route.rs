//! Routing a said line to its listeners.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

impl Chat {
    pub(super) fn route(&mut self, u: Utter, now: GameTime, g: &Ground, may_answer: bool, mut minds: Option<&mut Minds>) -> Vec<Delivery> {
        self.expire(now);
        // An item word whose sale did not come in time is owed nothing by a later, unrelated sale; unused forms fade.
        for who in self.variants.expire_items(now.0) {
            self.last_item.remove(&who.0);
        }
        self.variants.lapse_forms(now.day());
        self.heard.clear();
        self.withdrawn.clear();
        self.kept.clear();
        self.filled.clear();
        self.counters.lines += 1;
        self.note_history(&u, now);
        let lv = self.next_line_var.take().unwrap_or_default();
        if self.mode == SpeechMode::Organic {
            if let Some(v) = lv.greeting {
                self.note_greeting(&u, v, now);
            }
            if let Some(v) = lv.item {
                self.last_item.insert(u.speaker.0, v);
                self.variants.bind_item(u.speaker, v, u.id, now.0);
            }
        }
        let seed = g.sim.world().params.seed;
        let everything = LanguageContext::everything();
        self.line_reads.clear();
        self.line_analyses.clear();
        let mut out: Vec<Delivery> = Vec::new();
        let mut heard_by: Vec<(PersonId, Delivery, Option<Analysis>)> = Vec::new();
        let clarification = if may_answer && !g.resident(u.speaker) { self.take_clarification(&u, g) } else { None };
        // Only the very next player turn may ask for the other half of a recalled exchange.
        let mut recalled_in = None;
        if may_answer && !g.resident(u.speaker) {
            for c in self.convs.iter_mut().filter(|c| c.members.iter().any(|m| m.who == u.speaker)) {
                if c.exchange.as_mut().is_some_and(|e| std::mem::take(&mut e.in_focus)) && !c.closed {
                    recalled_in = Some(c.id);
                }
            }
        }
        let mut readings = Vec::new();
        let mut line_reads = Vec::new();
        // What each caught of a line it could not read (switch `salvage`).
        let mut partials: Vec<(PersonId, Option<lingua::plan::Partial>)> = Vec::new();
        let mut res_kept = 0u32;
        // The one who had turned away and was apologised to in the open: they answer it.
        let mut forgiven: Option<PersonId> = None;
        let organic = self.mode == SpeechMode::Organic;
        let awake = |g: &Ground, who: PersonId| !(g.resident(who) && reply::asleep(g, who));
        let sounding: Vec<Stand> = if organic { g.stands.iter().filter(|s| awake(g, s.who)).copied().collect() } else { Vec::new() };
        // Everybody holds a door open by standing in it; the noise and the floor are of those awake.
        let (sight, about) = (g.sight(), Sight::in_town(g.sim, &sounding));
        if organic {
            let group = if u.to.is_none() { self.floor.target_group(&u.from, &about) } else { None };
            self.emit(&u, now, g.resident(u.speaker), group);
        }
        let mut listeners: Vec<&Stand> = g.stands.iter().filter(|s| s.who != u.speaker).collect();
        if organic {
            listeners.sort_by_key(|s| s.who.0);
        }
        for s in listeners {
            let addressed = u.to == Some(s.who);
            let mut at_clarity = kernel::Unit::ONE;
            let (text, blurred) = if organic {
                let topo = delivery::TownTopology(sight);
                // A whisper to someone is meant for them alone: nobody else catches it.
                if u.volume == Volume::Whisper && u.to.is_some() && !addressed {
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, understood: false, heard: String::new() });
                    continue;
                }
                // Overhearing (packet OA): a crowd and work cost clarity, and each ear is its own.
                let (crowd, ear) = if self.organic.overhear {
                    let work = g.resident(s.who) && reply::workplace(g.sim.world(), &g.stands, s.who) == s.place && s.place.is_some();
                    (crate::overhear::noise(s, u.speaker, &about, work), crate::overhear::ear(seed, s.who))
                } else {
                    (kernel::Unit::ZERO, kernel::Unit::ZERO)
                };
                let clarity = delivery::clarity(
                    u.volume,
                    &u.from,
                    s,
                    &topo,
                    kernel::Unit(delivery::noise_at(&u.from, s).0.saturating_add(crowd.0)),
                    kernel::Unit(delivery::sensitivity_of(s.who).0.saturating_add(ear.0)),
                );
                at_clarity = clarity;
                if clarity.0 == 0 {
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, understood: false, heard: String::new() });
                    continue;
                }
                let (h, lost) = delivery::hear(
                    SpeechId(u.id),
                    u.speaker,
                    u.to,
                    &u.text,
                    u.volume,
                    now,
                    seed,
                    s.who,
                    topo.path(&u.from, s),
                    clarity,
                );
                let text = h.perceived_surface.clone();
                self.log_heard(h);
                (text, lost)
            } else {
                let Some(eff) = hearing(&sight, &u.from, s, u.volume, addressed) else {
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, understood: false, heard: String::new() });
                    continue;
                };
                blur(&u.text, eff, u.volume, seed, u.id, s.who)
            };
            let named = g.name(s.who).is_some_and(|n| names_in(if organic { &text } else { &u.text }, &n));
            let engaged = self.conv_of(s.who, u.speaker).is_some_and(|i| {
                !self.convs[i].closed && self.convs[i].members.iter().any(|m| m.who == s.who && m.engagement > 0)
            });
            // One who has turned away from the visitor still listens for a word said in the open.
            let shunned = may_answer && !g.resident(u.speaker) && u.to.is_none() && self.organic.turns && self.turns.shuns(s.who, u.speaker, now);
            let attention = addressed || named || engaged || shunned;
            if !g.resident(s.who) {
                let reach = if blurred {
                    Reach::Heard
                } else if addressed {
                    Reach::Attentive
                } else {
                    Reach::Understood
                };
                out.push(Delivery { listener: s.who, reach, understood: !blurred, heard: text });
                continue;
            }
            // Someone addressed does not pretend not to hear because of a grudge: they answer (and may refuse),
            // so only their own state decides to ignore them; a passer-by's also weighs the asker.
            let willing = reply::willing_toward(s.who, u.speaker, g);
            let unwilling = (!attention && willing < 20) || reply::willing(s.who, g) < 10;
            let asleep = reply::asleep(g, s.who);
            if asleep && addressed && may_answer && organic && self.organic.turns && !g.resident(u.speaker) {
                self.turns.woke(s.who, u.speaker, now, u.id);
            }
            // One too stirred to talk turns away from a visitor who speaks to it: it says so once, meets later lines
            // with silence, and still hears an apology.
            let turns_away = unwilling && !asleep && (addressed || shunned) && may_answer && organic && self.organic.turns && !g.resident(u.speaker);
            if turns_away && !self.turns.walking(s.who, u.speaker, now) {
                self.turns.shun(s.who, u.speaker, now.plus(crate::slight::STIRRED_SHUN));
            }
            if asleep || (unwilling && !turns_away) {
                out.push(Delivery { listener: s.who, reach: Reach::Ignored, understood: false, heard: text });
                continue;
            }
            let cx = self.lang(s.who, u.speaker, g);
            let profile = self.vocab_of(s.who, g).profile;
            let third = organic && self.organic.overhear && u.to.is_some_and(|t| t != s.who);
            let of_resident = g.resident(u.speaker);
            let visitor = may_answer && !of_resident && u.to.is_none_or(|to| to == s.who);
            let player = organic && visitor;
            let repair = clarification.as_ref().filter(|q| q.listener == s.who && !blurred);
            // One read of the adapter, handed the neutral view of this listener alone (contract C2), made from the same
            // `cx`: what it knows and says, whom it heard of, who speaks, when and where. No English type crosses the
            // port. `cx` itself stays for the English readers further down (interpret, overhearing, the lab's trace).
            let (read, rejections) = self.read_line(&text, &cx);
            // Compatibility only: what English adds is its own analysis when the adapter is English, one made now when
            // the adapter passed the line on, and none when the adapter refused it (`compat::analysis_for`). It asks the
            // adapter nothing.
            let base = self.language.analysis_for(&read, &text, &cx);
            if self.organic.salvage {
                partials.push((s.who, read.hints.partial));
            }
            let graph = read.turns;
            let interpret::Choice { analysis: a, mut reading, trace } = self.interpret(
                s.who, &u, &text, &cx, &graph, base, repair, addressed || named, profile, g, now,
                player, visitor, attention, blurred,
            );
            let reads = interpret::readable(&a, profile);
            if self.lab.is_some() {
                let conv = self.conv_of(s.who, u.speaker).is_some_and(|i| !self.convs[i].closed);
                let observed = player.then(|| observe::observe(&*self.language, &graph, &a));
                if let Some(l) = self.lab.as_mut() {
                    let earlier = reading.before.question.as_ref()
                        .and_then(|part| part.0.readings.first())
                        .map(|r| self.language.heard(r).0);
                    l.reads.push(ReadTrace { line: u.id, listener: s.who, text: text.clone(), conv, cx: cx.clone(),
                        reader: reading.reader.unwrap_or("legacy"),
                        analysis: a.clone(), choice: trace, composition: reading.before.composition.clone(),
                        graph: reading.graph.clone(), earlier, child_spans: reading.before.spans.clone(),
                        observed, alternatives: if rejections.is_some() { observe::alternatives(&graph) } else { Vec::new() },
                        rejections });
                }
            }
            let clear = reads && a.readings.first().is_some_and(|r| r.confidence >= 50)
                && a.unknown.is_empty() && a.class_only.is_empty()
                && a.unsupported.is_none();
            // A plausible first reading may still need a role or a choice of referent.
            let understood = clear && !blurred && a.missing.is_empty() && !a.ambiguous_ref && a.seq.tie().is_none();
            // An apology is heard by one who turned away, and answered.
            if player && (addressed || shunned) && !blurred && crate::slight::says_sorry(&a, |r| self.language.heard(r).0, u.speaker, s.who) {
                if shunned {
                    forgiven = forgiven.or(Some(s.who));
                }
                self.turns.forgive(s.who, u.speaker);
            }
            if player && self.organic.turns && self.turns.walking(s.who, u.speaker, now)
                && (addressed || shunned) && !blurred && self.calls_back(&a, u.speaker, s.who, g, now)
            {
                // An apology or the news of a wrong calls it back: the line is answered as any other.
                self.turns.call_back(s.who, u.speaker);
            }
            if player && self.organic.turns && self.turns.walking(s.who, u.speaker, now) {
                // One who has walked off answers a thanks or a farewell with its courtesy, and one other line with the
                // acknowledgement of one it cannot stay for. Later lines are not answered.
                if addressed {
                    match a.readings.first().map(|r| r.utt.act).filter(|act| understood && matches!(act, Act::Farewell | Act::Thank)) {
                        Some(act) => self.turns.part_once(s.who, u.speaker, now, u.id, act == Act::Thank),
                        None => self.turns.decline_once(s.who, u.speaker, now, u.id),
                    }
                }
                out.push(Delivery { listener: s.who, reach: Reach::Ignored, understood: false, heard: text });
                continue;
            }
            // A reply may settle the very request that made the listener pay attention.
            let level = (organic && attention && understood && !of_resident && !third)
                .then(|| reading.level.unwrap_or_else(|| self.player_listening(s.who, &u, &a, addressed || named || shunned, reads, g, now)));
            reading.level = level;
            if !understood && reading.dialogue != reply::Dialogue::Ordinary {
                reading.dialogue = reply::Dialogue::Unclear;
            }
            // A name is kept from a line whose rest was not understood ("Hello, I'm Pawel, the new thatcher."), when its own sentence was.
            if organic && !understood && !blurred && !g.resident(u.speaker) {
                let named = a.sentences.iter().chain(a.readings.first()).filter(|r| r.confidence >= 50).find_map(|r| given_name(Some(&r.utt)));
                // The attentive listener's own hearing keeps the fact.
                if let Some(name) = named.filter(|n| n.starts_with(char::is_uppercase) && !(attention && !blurred)) {
                    self.facts.overhear_name(s.who, u.speaker, &name, now);
                }
            }
            if organic && understood {
                self.motives.note_heard(s.who, u.speaker, u.to, &a, now);
                // A name said in the open is heard by everyone in hearing, not only the one who answers.
                if !g.resident(u.speaker) {
                    if let Some(name) = given_name(a.readings.first().map(|r| &r.utt)).filter(|_| !(attention && !blurred)) {
                        self.facts.overhear_name(s.who, u.speaker, &name, now);
                    }
                }
                // Only a variant this listener heard and understood spreads: the line was understood, and its typed reading
                // holds a greeting for a greeting form, or a thing whose word varies for an item word. A form the
                // speaker meant but the listener did not read teaches nothing.
                let read_as = |keep: &dyn Fn(&lingua::speech_plan::Reading) -> bool| a.sentences.iter().chain(a.readings.first()).any(|r| keep(r));
                let greeted = read_as(&|r| r.utt.act == Act::Greet);
                let itemised = read_as(&|r| {
                    r.utt.content.as_ref().is_some_and(|c| {
                        let mut cs = Vec::new();
                        concepts_of(c, &mut cs);
                        cs.iter().any(|k| lingua::voice::Variation::item_varies(*k))
                    })
                });
                if let Some(v) = lv.greeting.filter(|_| greeted) {
                    self.variants.expose(s.who, v, true);
                }
                if let Some(v) = lv.item.filter(|_| itemised) {
                    self.variants.expose(s.who, v, true);
                    self.last_item.insert(s.who.0, v);
                    self.variants.bind_item(s.who, v, u.id, now.0);
                }
            }
            // Overhearing (packet OA): a bystander keeps what it caught, and a blurred line keeps a partial claim.
            // A telling to another, said where a third stands (a member of the group, a passer-by) is overheard,
            // not told; a resident's line to anyone else is overheard by the few nearest (packet OA2).
            let keeps = organic
                && self.organic.overhear
                && g.resident(s.who)
                && if of_resident { !addressed && res_kept < crate::overhear::PER_LINE } else { !attention || blurred || third };
            if keeps {
                res_kept += u32::from(of_resident);
                let line = crate::overhear::Line {
                    id: u.id,
                    seed,
                    listener: s.who,
                    speaker: u.speaker,
                    heard: &text,
                    clarity: at_clarity,
                    trust: g.soc.minds.relation(s.who, u.speaker).trust,
                    now,
                    people: &g.sim.world().people,
                    places: &g.sim.world().places,
                    minds: &g.soc.minds,
                };
                let memo = std::cell::RefCell::new(std::mem::take(&mut self.line_analyses));
                let kept = crate::overhear::keep_wide(&mut self.overheard, &line, &a, &|t| analysed(&mut memo.borrow_mut(), &*self.language, t, &cx), self.organic.wide_memory);
                self.line_analyses = memo.into_inner();
                match kept {
                    Ok(claims) => {
                        for heard in claims {
                            self.kept.push((s.who, Kept::Stored(Box::new(heard.clone()))));
                            if of_resident {
                                self.overheard.hold(s.who, heard.held);
                            } else {
                                self.heard.push((s.who, heard));
                            }
                        }
                    }
                    Err(code) => self.kept.push((s.who, Kept::refused_by(code))),
                }
            }
            if attention && !blurred {
                if organic {
                    self.acquire(s.who, &text, &cx, &everything);
                } else {
                    self.learn(s.who, &u.text, &cx, &everything);
                }
                if reading.dialogue == reply::Dialogue::Withdraw {
                    self.withdrawn.push((s.who, u.speaker));
                } else if let Some(level) = level {
                    self.hear_player(s.who, u.speaker, &a, g, now, level);
                }
            }
            let reach = match (clear, attention) {
                (true, true) => Reach::Attentive,
                (true, false) => Reach::Understood,
                _ => Reach::Heard,
            };
            line_reads.push((s.who, engage::LineRead::of(&graph)));
            readings.push((s.who, reading));
            heard_by.push((s.who, Delivery { listener: s.who, reach, understood, heard: text }, Some(a)));
        }
        // Only one listener answers: the addressee, else one named, else the most engaged. A greeting
        // said to nobody in particular is the exception (organic): each who heard it decides alone.
        let chosen: Vec<(usize, bool)> = if !may_answer {
            Vec::new()
        } else if let Some(to) = u.to {
            heard_by.iter().position(|h| h.0 == to).map(|i| (i, false)).into_iter().collect()
        } else {
            let named = heard_by.iter().position(|h| g.name(h.0).is_some_and(|n| names_in(if organic { &h.1.heard } else { &u.text }, &n)));
            let apologised = forgiven.and_then(|p| heard_by.iter().position(|h| h.0 == p));
            let one = named.or(apologised).or_else(|| {
                heard_by
                    .iter()
                    .enumerate()
                    .filter_map(|(i, h)| {
                        let c = &self.convs[self.conv_of(h.0, u.speaker)?];
                        let e = c.members.iter().find(|m| m.who == h.0)?.engagement;
                        (!c.closed && e > 0).then_some((e, std::cmp::Reverse(h.0 .0), i))
                    })
                    .max()
                    .map(|x| x.2)
            });
            let greeting = organic && heard_by.iter().any(|h| h.2.as_ref().and_then(|a| a.readings.first()).is_some_and(|r| super::engage::opens_talk(&r.utt)));
            if let Some(i) = one {
                vec![(i, false)]
            } else if greeting {
                self.greeting_answerers(&u, &heard_by, g, seed)
            } else if organic {
                self.open_line(&u, &heard_by, g, now)
            } else {
                // Nobody addressed, nobody engaged: the nearest who understood a greeting, or a question or
                // request in the second person, notices it and answers; the rest are bystanders.
                heard_by
                    .iter()
                    .enumerate()
                    .filter_map(|(i, h)| {
                        let r = h.2.as_ref()?.readings.first()?;
                        if !matches!(h.1.reach, Reach::Understood | Reach::Attentive) {
                            return None;
                        }
                        let second = r.utt.content.as_ref().is_some_and(|c| {
                            [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Addressee)
                        });
                        let ok = match r.utt.act {
                            Act::Greet => true,
                            Act::AskIf | Act::AskWh(_) | Act::Request => second,
                            _ => false,
                        };
                        let s = g.stands.iter().find(|s| s.who == h.0)?;
                        ok.then_some((std::cmp::Reverse(gap(&u.from, s)), reply::willing_toward(h.0, u.speaker, g), std::cmp::Reverse(h.0 .0), i))
                    })
                    .max()
                    .map(|x| (x.3, false))
                    .into_iter()
                    .collect()
            }
        };
        for (turn, (i, looking)) in chosen.into_iter().enumerate() {
            let me = heard_by[i].0;
            let Some(mut analysis) = heard_by[i].2.clone() else { continue };
            let mut reading = readings.iter_mut().find(|(who, _)| *who == me).map(|(_, r)| std::mem::take(r)).unwrap_or_default();
            // Audible words stop silence prompts. Only an understood move can change the topic.
            if organic && self.organic.turns && !g.resident(u.speaker) {
                let understood = heard_by[i].1.understood;
                let asks = understood && analysis.readings.first().is_some_and(|r| !matches!(r.utt.act,
                    Act::Accept | Act::Refuse | Act::Assert | Act::Farewell));
                let topic = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| match &c.thing {
                    Arg::Thing { concept, .. } => Some(*concept),
                    _ => None,
                });
                // A bare yes or no names nothing but answers the oldest open question; any other statement
                // with no topic closes no question that has one (`turns::Heard::closes`).
                let replies = understood && analysis.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Accept | Act::Refuse));
                // A bare count fills the one open quantity role (no purchase, no unit conversion); with two goods
                // waiting and none named the resident asks which and nothing is bound.
                // What this listener caught decides, not what was said: a count or good lost on the way binds nothing.
                let amount = reading.before.information_only && matches!(reading.dialogue, reply::Dialogue::WhichItem | reply::Dialogue::Requote { .. })
                    && analysis.readings.first().is_some_and(|r| reply::names_a_count(r.utt.act, r.utt.content.as_ref()));
                // A polite count is still a count. Only the complete heard form may supply it.
                let quantity = Self::heard_quantity(self.tongue(), &u.text, &heard_by[i].1.heard)
                    .or_else(|| {
                        if !amount || !understood || u.text != heard_by[i].1.heard { return None; }
                        Some((analysis.readings.first()?.utt.content.as_ref()?.qty?, None, None))
                    })
                    .filter(|(qty, _, _)| *qty > 0);
                let counted = quantity.is_some() && topic.is_none() && analysis.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Request | Act::Clarify));
                let asks = asks && !counted;
                if !asks {
                    if let Some((qty, unit, named)) = quantity {
                        use crate::turns::QuantityBinding;
                        match self.turns.bind_quantity(me, u.speaker, qty, unit, named) {
                            QuantityBinding::Tie(_) => {
                                self.turns.ask_which(me, u.speaker, now, u.id);
                                if amount { reading.dialogue = reply::Dialogue::WhichItem; }
                            }
                            QuantityBinding::Bound { topic: Some(item), .. } if amount && understood => {
                                // A seller's outstanding quantity question identifies the goods.
                                // A price already in focus must be for that same good.
                                if let reply::Dialogue::Requote { offer, .. } = reading.dialogue {
                                    if g.living.and_then(|l| l.things.get(offer.thing)).and_then(|t| reply::concept_of(t.kind)) != Some(item) {
                                        reading.dialogue = reply::Dialogue::WhichItem;
                                    }
                                } else {
                                    analysis = self.tongue().move_goods(lingua::asked::Goods::Price, item, Some(qty), None);
                                    reading.dialogue = reply::Dialogue::Ordinary;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                self.turns.heard_line(me, u.speaker, crate::turns::Heard { understood, asks, replies, topic: topic.filter(|_| understood) }, now);
            }
            self.follow_up(me, &u, now, minds.as_deref_mut());
            let read = line_reads.iter().find(|(who, _)| *who == me).map_or(engage::LineRead::Read, |(_, r)| *r);
            let partial = partials.iter_mut().find(|(who, _)| *who == me).and_then(|(_, p)| p.take());
            if self.engage(me, &u, now, g, analysis, &heard_by[i].1, reading, read, partial, minds.as_deref_mut()) {
                heard_by[i].1.reach = Reach::Responding;
                // Those who answer a greeting do so in turn, a few seconds apart, never together.
                if let Some(p) = self.pending.last_mut().filter(|p| p.me == me && p.because == u.id) {
                    p.looking = looking;
                    if p.understood && !p.looking && self.organic.memory && p.dialogue == reply::Dialogue::Ordinary {
                        use crate::answers::talk::{want, Meta};
                        let exchange = self.convs.iter().find(|c| c.id == p.conv && !c.closed)
                            .and_then(|c| c.exchange.as_ref()).filter(|e| e.by == p.me && e.to == p.speaker);
                        if let (Some(e), [r]) = (exchange, p.heard.sentences.as_slice()) {
                            let focus = recalled_in == Some(p.conv);
                            let direct = e.latest && self.organic.grammar && self.organic.intent;
                            p.report = match (want(r.utt.act, r.utt.content.as_ref()), r.utt.act) {
                                _ if direct && e.pair.is_some() && p.before.question.is_none()
                                    && crate::answers::recall::asks_last_question(g.sim.world(), me, u.speaker, &self.language.heard(r).0) =>
                                    Report::Pair { question: e.question },
                                (Some(Meta::Repeat), Act::AskWh(lingua::acts::Wh::What)) if focus || direct =>
                                    Report::Answer { question: e.question, explicit_report: true },
                                (Some(Meta::Repeat | Meta::Reword), _) if focus => Report::Question,
                                (Some(Meta::Repeat), _) if direct => Report::Answer { question: e.question, explicit_report: false },
                                _ => Report::None,
                            };
                        }
                    }
                    p.due = p.due.plus(GREET_TURN * turn as u64);
                }
            }
        }
        out.extend(heard_by.into_iter().map(|h| h.1));
        out.sort_by_key(|d| d.listener.0);
        if may_answer && organic && self.organic.turns && g.resident(u.speaker)
            && out.iter().any(|d| Some(d.listener) == u.to && d.reach == Reach::Attentive)
        {
            self.turns_asked(&u, None, now, g);
        }
        if organic {
            // The line takes the floor, and each one who heard it has its part in it.
            let hearers: Vec<PersonId> = out.iter().filter(|d| d.reach != Reach::OutOfRange).map(|d| d.listener).collect();
            let words = u.text.split_whitespace().count() as u32;
            self.floor.note_turn(u.id, &u.from, u.to, &hearers, &Sight::in_town(g.sim, &sounding), (words / 2).max(1), now);
        }
        self.seen.push(Seen { id: u.id, speaker: u.speaker, text: u.text.clone(), deliveries: out.clone() });
        if self.seen.len() > SEEN {
            self.seen.remove(0);
        }
        out
    }

    /// Who answers a line said to nobody in particular when nobody is engaged (organic mode). First the
    /// keeper standing in their own workplace, when the speaker stands in it too: they answer any
    /// understood question, request or offer, and what stands between them does not stop it. Else the one
    /// the speaker talked with last, within ten game minutes, if they heard it. Else the nearest who
    /// understood a question, request or offer and faces the speaker (or is spoken to as "you"). The rest
    /// are bystanders.
    pub(super) fn open_line(&self, u: &Utter, heard_by: &[(PersonId, Delivery, Option<Analysis>)], g: &Ground, now: GameTime) -> Vec<(usize, bool)> {
        let reading = |h: &(PersonId, Delivery, Option<Analysis>)| h.2.as_ref().and_then(|a| a.readings.first()).cloned();
        let understood = |h: &(PersonId, Delivery, Option<Analysis>)| matches!(h.1.reach, Reach::Understood | Reach::Attentive);
        let asks = |act: Act| matches!(act, Act::AskIf | Act::AskWh(_) | Act::Request | Act::Offer);
        let keeper = heard_by
            .iter()
            .enumerate()
            .filter_map(|(i, h)| {
                let r = reading(h)?;
                let at = u.from.place?;
                let s = g.stands.iter().find(|s| s.who == h.0)?;
                let mine = g.resident(h.0) && s.place == Some(at) && reply::workplace(g.sim.world(), &g.stands, h.0) == Some(at);
                (mine && understood(h) && asks(r.utt.act)).then_some((gap(&u.from, s), h.0 .0, i))
            })
            .min();
        if let Some((_, _, i)) = keeper {
            return vec![(i, false)];
        }
        // The last partner of the last ten minutes: a talk closed by a farewell still counts.
        let partner = self
            .convs
            .iter()
            .filter(|c| now.since(c.last_at) <= STALE && c.members.iter().any(|m| m.who == u.speaker))
            .max_by_key(|c| (c.last_at, c.id))
            .and_then(|c| c.members.iter().map(|m| m.who).find(|&w| w != u.speaker));
        if let Some(i) = partner.and_then(|w| heard_by.iter().position(|h| h.0 == w)) {
            return vec![(i, false)];
        }
        heard_by
            .iter()
            .enumerate()
            .filter_map(|(i, h)| {
                let r = reading(h)?;
                if !understood(h) {
                    return None;
                }
                let second = r.utt.content.as_ref().is_some_and(|c| {
                    [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Addressee)
                });
                let s = g.stands.iter().find(|s| s.who == h.0)?;
                let faces = g.sim.bodies().get(h.0.index()).is_some_and(|b| faces_toward(b.facing, s, &u.from));
                // A greeting never gets here: `greeting_answerers` takes it before this is asked.
                let ok = match r.utt.act {
                    act if asks(act) => second || faces,
                    _ => false,
                };
                ok.then_some((std::cmp::Reverse(gap(&u.from, s)), reply::willing_toward(h.0, u.speaker, g), std::cmp::Reverse(h.0 .0), i))
            })
            .max()
            .map(|x| (x.3, false))
            .into_iter()
            .collect()
    }

    /// Who answers a greeting said to nobody in particular, each deciding alone from motive and
    /// context: a keeper at the counter answers, and answers alone; someone in a group may ask
    /// whether they are the one looked for; an idle passer-by who is willing answers; one at work,
    /// pressed, asleep or far stays silent. At most `GREET_ANSWERS` answer, nearest first. The only
    /// draw is keyed by the seed, the line and the listener.
    pub(super) fn greeting_answerers(&self, u: &Utter, heard_by: &[(PersonId, Delivery, Option<Analysis>)], g: &Ground, seed: u64) -> Vec<(usize, bool)> {
        // (rank, distance, who, index, looking)
        let mut cands: Vec<(u8, i32, u32, usize, bool)> = Vec::new();
        for (i, h) in heard_by.iter().enumerate() {
            let me = h.0;
            let greets = h.2.as_ref().and_then(|a| a.readings.first()).is_some_and(|r| super::engage::opens_talk(&r.utt));
            if !g.resident(me) || !greets || !matches!(h.1.reach, Reach::Understood | Reach::Attentive) {
                continue;
            }
            let Some(s) = g.stands.iter().find(|s| s.who == me) else { continue };
            let d = gap(&u.from, s);
            if !g.sight().together(&u.from, s, crate::floor::NEAR) {
                continue;
            }
            let w = reply::willing_toward(me, u.speaker, g);
            let working = g.sim.bodies().get(me.index()).is_some_and(|b| b.activity == world::Activity::Work);
            let keeper = working && reply::workplace(g.sim.world(), &g.stands, me).is_some();
            if keeper {
                cands.push((0, d, me.0, i, false));
                continue;
            }
            if working || w < 30 || (reply::pledged(me, g) && w < 60) {
                continue;
            }
            let own = self.floor.group_of(me);
            if own.is_some() && own != self.floor.group_of(u.speaker) {
                let ask = draw_below(seed, stream::TALK, u.id, LOOKING_SALT ^ u64::from(me.0), 0, 100) < LOOKING_PER_CENT;
                if ask {
                    cands.push((2, d, me.0, i, true));
                }
            } else if w >= 45 {
                cands.push((1, d, me.0, i, false));
            }
        }
        cands.sort();
        if cands.first().is_some_and(|c| c.0 == 0) {
            cands.truncate(1);
        }
        cands.truncate(GREET_ANSWERS);
        cands.into_iter().map(|c| (c.3, c.4)).collect()
    }
}

/// A line analysed in a context, once for each pair.
pub(super) fn analysed(
    kept: &mut Vec<(String, LanguageContext, lingua::speech_plan::Analysis)>,
    language: &dyn lingua::bridge::Tongue,
    text: &str,
    cx: &LanguageContext,
) -> lingua::speech_plan::Analysis {
    if let Some((_, _, a)) = kept.iter().find(|k| k.0 == text && k.1 == *cx) {
        return a.clone();
    }
    let a = language.analyze(text, cx);
    kept.push((text.to_string(), cx.clone(), a.clone()));
    a
}
