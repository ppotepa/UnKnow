//! Realisation of a reply: the language context of the pair, the variation, the manner, the wording of every part, and
//! the name the player gave. Split out of `Chat::speak` (card D06); delivery and deeds stay with the chat.

use super::*;

/// The draw of whether a broken manner breaks this reply into a stammer, and its chance per cent.
const STAMMER_SALT: u64 = 0x4E54_3331;
const STAMMER_PER_CENT: u32 = 35;
/// The draw of whether a reply in the middle of a talk says the name of the one spoken to: one in so many.
const NAME_SALT: u64 = 0x0A3E;
const NAME_ONE_IN: u32 = 4;

/// The words of a reply and what was decided while wording it.
pub(super) struct Realized {
    pub cx: LanguageContext,
    pub var: lingua::voice::Variation,
    pub lv: LineVar,
    /// The part that is the main answer.
    pub at: usize,
    /// How each part was worded, for the counts.
    pub counted: Vec<answer::Via>,
    /// The parts kept for the lab's record of what was said (`keep_said`).
    pub kept_parts: Vec<crate::said_record::Part>,
    /// The words were fixed by the engine, not a reply's own answer.
    pub repaired: bool,
    /// One part, and a reply's own answer.
    pub plain: bool,
    /// The meaning of the typed report the text states, if it does.
    pub report: Option<lingua::mcl::Message>,
    pub text: String,
    pub worded_parts: Vec<wording::WordedPart>,
    /// How each part arrived, by the sentence it answers and its place there (`reply::arrival`); `pending` is the sentence the
    /// talk goes on under when a required part did not arrive whole.
    pub arrival: reply::Arrival,
    /// The speaker's own turn of phrase for the one hesitation of this turn (kept out of the wording of the parts): put before
    /// the first sentence by the one who delivers the turn, and only where no lead-in of a repeat stands before it.
    pub hesitation: lingua::voice::Idiom,
}

impl Chat {
    /// Words the parts of the reply. Takes the fixed words of the turn, if any (`said`); a single part may be set in the
    /// manner of the speaker (`parts` is changed then).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn realize(&mut self, p: &Pending, gm: &GroundMut, plan: &SpeechPlan, parts: &mut Vec<reply::ReplyPart>, said: Option<String>,
        main: usize, worded: bool, joined: bool, revises_price: bool, explicit_complete: bool, mend: Option<crate::answers::talk::Meta>) -> Realized {
        // One who has said it must go answers curtly, every part of the reply.
        let curt;
        let plan = if self.organic.turns && self.turns.pressed(p.me, p.speaker) {
            for part in parts.iter_mut() {
                part.said.plan.register = Register::Curt;
                if let lingua::mcl::Operation::Say { manner, .. } = &mut part.said.op {
                    manner.register = Register::Curt;
                }
            }
            curt = SpeechPlan { register: Register::Curt, ..plan.clone() };
            &curt
        } else {
            plan
        };
        let mut cx = {
            let g = gm.ground();
            self.lang(p.me, p.speaker, &g)
        };
        cx.speaker_name = gm.ground().name(p.me);
        cx.addressee_name = gm
            .ground()
            .name(p.speaker)
            .filter(|_| self.nameable(p.speaker))
            .or_else(|| self.given_name(p.me, p.speaker).map(str::to_string));
        let (mut var, mut lv) = self.vary(p.me, &plan);
        // Said again in plainer words (card B05D): the same message, the plain register, the usual word of a thing, no turn of
        // phrase of the speaker's own and no manner of the moment. The variation of the next line is not touched.
        let plainer = mend == Some(crate::answers::talk::Meta::Reword);
        if plainer {
            var.item = 0;
            var.idiom = Default::default();
        }
        // A sure yes answers what was asked: it is "yes", not the speaker's word for agreeing.
        if plan.utt.act == Act::Accept && plan.certainty == lingua::marks::Certainty::Sure {
            var.idiom.yes = 0;
        }
        // A greeting that is a part of a longer turn is worded by its own variant.
        if plan.utt.act != Act::Greet {
            if let Some(gp) = parts.iter().map(|part| &part.said.plan).find(|plan| plan.utt.act == Act::Greet) {
                let (v2, lv2) = self.vary(p.me, gp);
                var.greeting = v2.greeting;
                lv.greeting = lv2.greeting;
            }
        }
        // A hesitation is said once in a turn, before its first sentence, and never in a repeat: it is not worded with the parts.
        // Whether this turn has one is drawn from the speaker's anxiety and neuroticism and the line it answers.
        let mut hesitation = if self.organic.idiolect && !plainer {
            let g = gm.ground();
            g.sim.world().people.get(p.me.index()).map_or_else(Default::default, |person| {
                let mut h = Hash64::new();
                h.bytes(p.line.as_bytes());
                crate::idiolect::hesitation(g.sim.world().params.seed, h.finish() ^ self.next_id, p.me, person, &reply::Mood::of(p.me, &g))
            })
        } else {
            Default::default()
        };
        // The filler is on a budget: at most one reply in three to one listener (`idiolect::budget`).
        if self.organic.idiolect {
            if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv) {
                let statement = said.is_none() && !worded && !p.before.greet
                    && parts.first().is_some_and(|part| part.said.plan.utt.act == Act::Assert && part.said.plan.register != Register::Curt);
                let opens = statement && hesitation.opener != 0 && crate::idiolect::budget::allowed(&c.manner.opened, p.me);
                if !opens {
                    hesitation.opener = 0;
                }
                crate::idiolect::budget::note(&mut c.manner.opened, p.me, opens);
            }
        }
        var.idiom.opener = 0;
        let at = main.min(parts.len() - 1);
        // A question is said back under "I don't know." only after a sure reading of it.
        if self.organic.idiolect && said.is_none() {
            for part in parts.iter_mut().filter(|part| part.response.is_none()) {
                if let Some(bare) = crate::answers::nonanswer::bare_when_unsure(&part.said.plan, &p.heard) {
                    let to = match &part.said.op {
                        lingua::mcl::Operation::Say { to, .. } => *to,
                        _ => None,
                    };
                    part.said = crate::answer::Said::of(bare, to);
                }
            }
        }
        // "No, thank you." turns an offer down; a question is answered with a plain no.
        if p.heard.readings.first().is_some_and(|r| matches!(r.utt.act, Act::AskIf | Act::AskWh(_))) {
            for part in parts.iter_mut().filter(|part| part.said.plan.utt.act == Act::Refuse && part.said.plan.utt.content.is_none()) {
                part.said.plan.register = match part.said.plan.register { Register::Curt => Register::Curt, _ => Register::Plain };
                // of the words for no only "no" and "nope" say that a thing is not so
                var.idiom.no = if var.idiom.no > 1 { 0 } else { var.idiom.no };
            }
        }
        // One who is not wordy answers a visitor with the asked part alone, where the question gives the rest; a hesitant answer stays whole.
        let short_now = var.profile.wordiness <= 1 && mend.is_none() && parts.len() == 1 && p.report == Report::None
            && hesitation.opener == 0 && !gm.ground().resident(p.speaker);
        // How the speaker says it (packet 4S10): a rattled or low speaker says the same message
        // shortly or broken. The message, the plan and the deed are not touched; the whole manner
        // (a calm speaker, or the affect model off) leaves the text exactly as it was. Every part of
        // the reply carries the manner (a reply of several parts is the same speaker in the same
        // state); the words of the main part are set in it when it is worded by itself.
        let mut broke = false;
        if self.mode == SpeechMode::Organic && said.is_none() && !plainer {
            let mut manner = reply::Mood::of(p.me, &gm.ground()).manner(plan.register);
            // A rattled speaker stammers now and then, and never in two replies running to one listener.
            if self.organic.idiolect && manner.broken {
                let again = self.convs.iter().any(|c| c.id == p.conv && c.manner.stammered.contains(&p.me));
                let seed = gm.ground().sim.world().params.seed;
                manner.broken = !again && draw_below(seed, stream::TALK, u64::from(p.me.0), STAMMER_SALT, p.because, 100) < STAMMER_PER_CENT;
            }
            // A stammer ("I - I need help.") is once in a turn: the first part that is said as a clause takes it, the later
            // parts are said whole (the rest of the manner, short or cut off, stays on every part).
            let mut stammered = false;
            for part in parts.iter_mut() {
                let clause = matches!(part.said.op, lingua::mcl::Operation::Say { .. }) && part.said.lost.is_empty();
                let own = if manner.broken && stammered { lingua::mcl::Manner { broken: false, ..manner } } else { manner };
                stammered |= manner.broken && clause;
                // What is said of a named person keeps its verb: "Faric is honest.", never "Faric honest.".
                let of_person = self.organic.idiolect && matches!(&part.said.op, lingua::mcl::Operation::Say { message, .. } if crate::answers::people::keeps_verb(message));
                let own = if of_person { lingua::mcl::Manner { brevity: 0, ..own } } else { own };
                part.said = part.said.clone().in_manner(own);
            }
            broke = stammered;
        }
        if self.organic.idiolect {
            if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv) {
                c.manner.stammered.retain(|&who| who != p.me);
                if broke {
                    c.manner.stammered.push(p.me);
                }
            }
        }
        let sources: Vec<_> = parts.iter().map(|part| {
            let usual = part.said.wording_source();
            if said.is_some() || part.response.is_some() { answer::Via::Text } else { usual }
        }).collect();
        // The parts for the lab's record, each with its place among the parts; those not delivered whole are left out below.
        let fixed_words = said.is_some();
        let recorded: Vec<(usize, crate::said_record::Part)> = if self.keep_said {
            parts.iter().zip(&sources).enumerate().filter_map(|(id, (part, &source))| crate::said_record::Part::of(&part.said, source).map(|row| (id, row))).collect()
        } else {
            Vec::new()
        };
        let counted = if said.is_some() { vec![answer::Via::Text] } else { sources };
        // A typed Response supplies its own wording. That is still the
        // answer to this question, unlike an improvised repair or report.
        let repaired = said.is_some() && !worded;
        let plain = parts.len() == 1 && !repaired;
        let report = parts.get(at).map(|part| &part.said).filter(|answer| {
            said.is_some() && answer.lost.is_empty() && matches!(p.report, Report::Answer { .. })
        }).and_then(|answer| {
            match &answer.op {
                lingua::mcl::Operation::Say { message, manner, .. } if message.act == lingua::mcl::Act::Report =>
                    Some((message, *manner)),
                _ => None,
            }
        });
        let output = if let Some(text) = said {
            let native = parts.get(at).filter(|part| {
                // A price and a count have the same complete meaning. Keep the requested emphasis.
                !matches!(p.dialogue, reply::Dialogue::QuoteDetail { .. })
                    && part.response.as_ref().is_some_and(|response| response.complete) && part.said.lost.is_empty()
            }).and_then(|part| match &part.said.op {
                lingua::mcl::Operation::Say { message, manner, .. } => Some((message, *manner)),
                _ => None,
            });
            let text = report.or(native).and_then(|(message, manner)| wording::contextual_words(&*self.language, message, manner))
                .unwrap_or(text);
            let text = parts.get(at).and_then(|part| part.response.as_ref()).and_then(|r| r.short.clone()).filter(|_| short_now).unwrap_or(text);
            // A typed price check states the amount of the active lot.
            let price = if revises_price { quote_of(&plan, p.me, p.speaker) } else { None };
            let parts = if text.trim().is_empty() {
                Vec::new()
            } else {
                vec![wording::WordedPart { id: at, complete: price.is_some() || explicit_complete, price, said: None }]
            };
            wording::Wording { text, parts }
        } else {
            let limit = if joined || worded {
                parts.len()
            } else {
                reply::PLAN_CAP
            };
            let short = if short_now { self.short_answer(p, &parts[at], &cx, var) } else { None };
            let prepared = parts.iter().take(limit).enumerate().map(|(id, part)| {
                let answer = &part.said;
                let native = Some(answer).filter(|answer| answer.lost.is_empty()).and_then(|answer| {
                    let lingua::mcl::Operation::Say { message, manner, .. } = &answer.op else { return None };
                    Some((
                        message,
                        lingua::mcl::Manner { register: manner.register, ..lingua::voice::WHOLE },
                    ))
                });
                wording::Part {
                    id,
                    plan: &answer.plan,
                    words: short.as_deref().filter(|_| id == at).map(|text| (text, true))
                        .or_else(|| part.response.as_ref().map(|response| (response.text.as_str(), response.complete))),
                    can_quote: joined || id == main || parts.len() == 1,
                    native,
                    link: part.link,
                }
            });
            let mannered = parts.get(at).and_then(|part| part.said.mannered(&crate::answer::sex_of(gm.ground().sim.world()))).map(|text| (at, text));
            let language = self.language.with(PortSettings { cx: &cx, var, told_days: 0 });
            // The reply just said, over again: it is worded another way where the language has one that reads the same.
            let again = mend.is_none() && self.convs.iter().find(|c| c.id == p.conv).and_then(|c| c.last_parts.as_ref())
                .is_some_and(|(who, last)| *who == p.me && last.len() == parts.len()
                    && parts.iter().zip(last).all(|(part, said)| part.said.plan.utt == said.utt && part.said.plan.certainty == said.certainty));
            let phrase = if again { 1 + (self.next_id % u64::from(lingua::voice::PHRASES - 1)) as u32 } else { 0 };
            wording::realise_again(prepared, &*self.language, &*language, &cx, var, (p.me, p.speaker), mannered, phrase)
        };
        let wording::Wording { mut text, parts: worded_parts } = output;
        // What was recorded as said is what was delivered whole: a part left out of the text, cut short or worded as opaque
        // words that do not carry its meaning is not a part of the reply that was said. A line of fixed words keeps its parts.
        let kept_parts: Vec<crate::said_record::Part> = recorded.into_iter()
            .filter(|(id, _)| fixed_words || worded_parts.iter().any(|worded| worded.id == *id && worded.complete))
            .map(|(_, row)| row)
            .collect();
        // A name the player gave is used when a turn opens or closes with a greeting or a farewell.
        let names = crate::idiolect::bearing_toward(p.me, p.speaker, &gm.ground()).names;
        // The answer to one who gave their name says it back, whoever answers.
        let met = parts.iter().any(|x| x.said.plan.utt.act == Act::Greet && x.said.plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Meet));
        if let Some(name) = self.given_name(p.me, p.speaker).filter(|_| (names || met) && plan.register != Register::Curt) {
            let opens = matches!(parts[0].said.plan.utt.act, Act::Greet | Act::Farewell);
            let closes = parts.last().is_some_and(|x| x.said.plan.utt.act == Act::Farewell);
            if !text.contains(name) {
                if opens {
                    text = call_by_name(&text, name);
                } else if closes {
                    text = call_by_name_at_end(&text, name);
                } else if self.organic.initiative && names
                    && draw_below(gm.ground().sim.world().params.seed, stream::TALK, p.because, NAME_SALT, 0, NAME_ONE_IN) == 0
                {
                    text = call_by_name_at_end(&text, name);
                }
            }
        }
        let report = report.map(|(message, _)| message.clone());
        // The worded id is the index into `parts`; delivery is read by `PartId` from here on.
        let arrival = reply::arrival(parts, worded_parts.iter().map(|w| (w.id, w.complete)));
        Realized { cx, var, lv, at, counted, kept_parts, repaired, plain, report, text, worded_parts, arrival, hesitation }
    }

    /// A greeting the player opened with, worded in front of the reply. Gives the number of parts the text then has and the
    /// meaning of the greeting, if it was delivered whole.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prefix_greeting(&self, p: &Pending, plan: &SpeechPlan, cx: &LanguageContext, var: lingua::voice::Variation,
        repaired: bool, text: &mut String, parts_len: usize) -> Option<(usize, lingua::mcl::Message)> {
        let mut delivered_greeting = None;
        if p.before.greet && !repaired && !text.trim().is_empty() {
            let greeting = Say::bare(Act::Greet).register(plan.register).plan();
            let (meaning, _) = self.language.said(&greeting);
            let manner = lingua::mcl::Manner {
                register: greeting.register,
                ..lingua::voice::WHOLE
            };
            let part = wording::Part { id: 0, plan: &greeting, words: None, can_quote: false, native: Some((&meaning, manner)), link: lingua::plan::Link::First };
            let compatible = self.language.with(PortSettings { cx, var, told_days: 0 });
            let prefix = wording::realise([part], &*self.language, &*compatible, cx, var, (p.me, p.speaker), None);
            if !prefix.text.is_empty() {
                *text = format!("{} {text}", prefix.text);
                if prefix.parts.iter().any(|part| part.complete) {
                    delivered_greeting = Some((parts_len, meaning));
                }
            }
        }
        delivered_greeting
    }

    /// The resident remembers this talk, and words the line as one who remembers the last (`episodes`). `direct` is a reply
    /// of its own to the line. Changes `text`; gives the answer to settle once the line is delivered.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn word_episode(&mut self, p: &Pending, ci: usize, now: GameTime, gm: &GroundMut, from: Stand, plan: &SpeechPlan,
        cx: &LanguageContext, text: &mut String, direct: bool, worded: bool) -> Option<crate::episodes::PendingAnswer> {
        let mut episode = None;
        if self.organic.episodes && !text.trim().is_empty() {
            // The resident remembers this talk, and words the line as one who remembers the last.
            self.settle_episodes(now);
            let (mut mentions, haggled, closed) = (self.convs[ci].mentions.clone(), self.convs[ci].haggled, self.convs[ci].closed);
            self.language.note_mentions(&mut mentions, &plan.utt);
            let heard = p.heard.readings.first().map(|r| &r.utt);
            let open_promise = self.promised.iter().any(|x| x.me == p.me && x.speaker == p.speaker && !x.fulfilled(gm.living.as_deref()));
            let reply = (direct && !gm.ground().resident(p.speaker)
                && matches!(plan.utt.act, Act::Assert | Act::Refuse) && (plan.utt.content.is_some() || worded)
                // what a statement was met with is no answer that could be given again
                && !heard.is_some_and(|u| u.act == Act::Assert && !asks_for_work(u) || crate::answers::talk::asks(u.act, u.content.as_ref())))
                .then(|| {
                    let mut h = Hash64::new();
                    if let Some(question) = p.heard.readings.first().filter(|r| matches!(r.utt.act, Act::AskIf | Act::AskWh(_))) {
                        let meaning = self.language.heard(question).0;
                        if matches!(meaning.nodes.first(), Some(lingua::mcl::Node::Ev { roles, .. })
                            if roles.iter().any(|(role, _)| *role == lingua::mcl::Role::Place)) {
                            h.bytes(&meaning.to_bytes());
                        }
                    }
                    h.bytes(&self.language.said(&plan).0.to_bytes()).bytes(text.as_bytes());
                    h.finish()
                });
            let (worded, pending) = self.episodes.word(crate::episodes::Turn {
                conv: p.conv,
                me: p.me,
                other: p.speaker,
                cold: crate::reply::cold_toward(p.me, p.speaker, &gm.ground()),
                now,
                place: from.place,
                seed: gm.ground().sim.world().params.seed,
                intent: self.organic.intent,
                line: &p.line,
                heard: heard.map(|u| u.act),
                heard_promise: heard.and_then(crate::episodes::promise_in),
                said: plan.utt.act,
                said_promise: crate::episodes::promise_in(&plan.utt),
                // A curt greeting is never replaced by a welcome.
                plain: direct && !(plan.utt.act == Act::Greet && plan.register == Register::Curt),
                mentions,
                closed,
                haggled,
                open_promise,
                // asked "again" (docs/lingua.md 22.18): the asker says themself that they asked before, so nobody reminds them of it
                // a request to go on, or to give the reason once more, is no question asked twice
                corrected: p.before.denies || goes_on(p.dialogue) || p.heard.marks.iter().any(|m| m.kind == lingua::peel_kinds::Kind::Again),
                met: heard.is_some_and(|u| u.act == Act::Greet && u.content.as_ref().is_some_and(|c| c.pred == Concept::Meet)),
                name: cx.addressee_name.as_deref(),
                key: self.organic.memory.then(|| p.heard.readings.first().and_then(|r| crate::episodes::meaning_key(&self.language.heard(r).0))).flatten(),
                reply,
                text: std::mem::take(text),
            });
            *text = worded;
            episode = Some(pending);
        }
        episode
    }
}

/// "I need a job.": told, and asked all the same.
fn asks_for_work(u: &Utterance) -> bool {
    u.content.as_ref().is_some_and(|c| c.pred == Concept::Need && c.agent == Arg::Speaker && matches!(c.thing, Arg::Thing { concept: Concept::Job | Concept::Work, .. }))
}

/// A line that asks to go on, or for the reason of what was said, is never reproached as a question asked twice.
fn goes_on(dialogue: crate::reply::Dialogue) -> bool {
    use crate::reply::Dialogue as D;
    matches!(dialogue, D::Notice(lingua::asked::Notice::More) | D::DayMore(_) | D::ToldMore | D::Legend { .. } | D::Whole | D::StockReason(_) | D::WaresReason
        | D::RefusalReason(_) | D::Story(lingua::asked::Story::Why))
}
