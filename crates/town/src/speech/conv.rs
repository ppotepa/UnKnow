//! The state of a conversation (members, exchanges, pending replies, watches, loans, promises) and its upkeep.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

#[derive(Clone)]
pub(super) struct Member {
    pub(super) who: PersonId,
    pub(super) engagement: u8,
    pub(super) last: GameTime,
}

/// A resident's own answer, linked to the move remembered in this conversation.
#[derive(Clone)]
pub(super) struct Exchange {
    pub(super) by: PersonId,
    pub(super) to: PersonId,
    pub(super) latest: bool,
    pub(super) question: u64,
    /// Earlier question fingerprint and the original two-question line.
    pub(super) pair: Option<(u64, String)>,
    /// Some answers can be quoted but cannot be represented losslessly.
    pub(super) answer: Option<lingua::mcl::Message>,
    /// Quotation is local to this exchange. Never use these words as another plan.
    pub(super) words: String,
    pub(super) in_focus: bool,
}

#[derive(Clone)]
pub(super) struct Conv {
    pub(super) id: u32,
    pub(super) members: Vec<Member>,
    pub(super) ctx: Context,
    pub(super) refs: Vec<Referent>,
    pub(super) last: Option<Utterance>,
    /// What was spoken of in this exchange, newest first (packet 5L5).
    pub(super) mentions: Vec<lingua::mentions::Mention>,
    /// A bounded, directed, conversation-only list of unnamed relatives.
    pub(super) relatives: Vec<super::relatives::Relative>,
    pub(super) last_at: GameTime,
    pub(super) closed: bool,
    /// The newest line of each speaker here.
    pub(super) newest: Vec<(PersonId, u64)>,
    pub(super) quote: Option<Quote>,
    /// Every price said and not yet taken (organic mode only; empty in the old mode), oldest first.
    pub(super) open: Vec<Quote>,
    /// Who has already said "Pardon?" in this exchange (organic mode): once is enough.
    pub(super) pardoned: Vec<PersonId>,
    /// How many times a price was called too much here (organic mode), bounded.
    pub(super) haggled: u8,
    /// How the residents here have worded their last replies: what a manner is rationed by. In no hash.
    pub(super) manner: Manner,
    /// The order open between a buyer and a seller here (`sale_order.rs`); kept only with the switch `orders` on.
    pub(super) order: Option<crate::sale_order::Order>,
    /// The plan of the last line a resident said here, who said it: what "Repeat that." goes back to.
    pub(super) last_said: Option<(PersonId, SpeechPlan)>,
    /// The plans of all the parts of the last reply a resident said here that arrived whole, who said it: what "Pardon?" and "I don't
    /// follow." go back to (`answers::talk::mend`; in no hash).
    pub(super) last_parts: Option<(PersonId, Vec<SpeechPlan>)>,
    /// What the last part a resident said here rests on, and the memory it was told from: what "How do you know?" asks about.
    pub(super) last_ground: Option<(crate::basis::Basis, Option<u64>)>,
    /// The news told last and who told it: what a later question of when and from whom goes back to.
    pub(super) told_news: Option<(PersonId, SpeechPlan)>,
    /// A line with a name in doubt that a resident asked about: the resident, the speaker and what was asked.
    pub(super) which: Option<(PersonId, PersonId, lingua::mcl::Message)>,
    /// The novel forms residents said in this talk, waiting for the exchange to settle: who, the form, the line and when
    /// (`Variants::settle_form`; bounded by `FORMS_WAIT_MAX`, in no hash).
    pub(super) forms: Vec<FormWait>,
    /// Completed location topics, scoped to the speaker and addressed listener.
    pub(super) locations: Vec<(PersonId, PersonId, interpret::LocationTopic)>,
    pub(super) anchor: interpret::Anchor,
    /// The account of a day this resident is giving.
    pub(super) story: Option<story::Story>,
    /// The latest completely delivered conflict answer, scoped to this pair.
    pub(super) dispute: Option<(PersonId, PersonId, u64)>,
    /// What this resident asked about goods before the talk turned aside.
    pub(super) suspended: Option<expect::Suspended>,
    pub(super) claim: Option<interpret::Claim>,
    pub(super) reports: Vec<u64>,
    pub(super) delivered_news: Vec<crate::answers::news::Event>,
    /// Last answered question that allows a new topic. Pending turns may
    /// change the live context before the player hears their answer.
    pub(super) follow_topic: Option<(Concept, lingua::mcl::Message)>,
    /// The visitor's last question as this resident took it, once it was answered aloud: what "You, not me." puts right.
    pub(super) asked: Option<lingua::mcl::Message>,
    /// One question actually heard by the player, never restored from an earlier episode.
    pub(super) clarification: Option<Clarification>,
    pub(super) exchange: Option<Exchange>,
    /// The last statement and the last line a resident heard here: who heard it and the record.
    pub(super) last_told: Option<(PersonId, u64)>,
    pub(super) last_heard: Option<(PersonId, u64)>,
    /// When the talk began (hashed only with `organic.memory` on): what "before this talk" means to a memory.
    pub(super) started: GameTime,
    /// The meaning guessed for a line of a new form, asked about and waiting for "yes" or "no" (`learning`; in no hash).
    pub(super) guess: Option<Guess>,
    /// The resident's own questions that wait for an answer, newest last (`intent`; in no hash).
    pub(super) opens: Vec<expect::Open>,
}

/// What a resident's last replies to this listener were worded with. One row for each resident who speaks here.
#[derive(Clone, Debug, Default)]
pub(super) struct Manner {
    /// The short line said last (its index in `SHORT_LINES`).
    pub(super) short: Vec<(PersonId, usize)>,
    /// Who stammered in its last reply.
    pub(super) stammered: Vec<PersonId>,
    /// How many replies ago each opened one with its opener.
    pub(super) opened: Vec<(PersonId, u8)>,
    /// How many lines in a row each could not follow: what the ladder of `plan_turn` goes by.
    pub(super) misses: Vec<(PersonId, u8)>,
}

impl Manner {
    /// The lines in a row that `who` could not follow, this one included.
    pub(super) fn misses(&self, who: PersonId) -> u8 {
        self.misses.iter().find(|row| row.0 == who).map_or(0, |row| row.1)
    }

    /// A line was heard by `who`: one more in the run when it was not followed, else the run is over.
    pub(super) fn count_miss(&mut self, who: PersonId, missed: bool) {
        let before = self.misses(who);
        self.misses.retain(|row| row.0 != who);
        if missed {
            self.misses.push((who, before.saturating_add(1)));
        }
    }
}

/// The most forms waiting to settle in one talk.
pub(super) const FORMS_WAIT_MAX: usize = 8;

/// A novel form a resident said, waiting for the exchange it was said in to settle: it goes up with a sale or a plain
/// understanding and down with a repair asked of it (B07C). The wait is for `variants::ITEM_WAIT` seconds, as an item word's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FormWait {
    pub(super) who: PersonId,
    pub(super) key: crate::variants::FormKey,
    /// The line it was said in.
    pub(super) line: u64,
    pub(super) at: GameTime,
}

/// A line of a new form and the known line it may mean (docs/lingua.md 22.16). It is answered only by the one asked, in this
/// talk, to the question about it that was said and heard whole, in time (`Chat::learn_step`).
#[derive(Clone)]
pub(super) struct Guess {
    /// The resident that asked.
    pub(super) me: PersonId,
    /// The one asked: the intended teacher.
    pub(super) from: PersonId,
    /// When the guess was made. The question is the first line of `me` to `from` after it.
    pub(super) at: GameTime,
    pub(super) hyp: lingua::learn_kinds::Hypothesis,
    /// The speech of the line of the new form: the thread. The answer is a later line.
    pub(super) thread: u64,
    /// The talk it was made in.
    pub(super) conv: u32,
}

/// What learning makes of a line, before it is answered as any other.
pub(super) enum Step {
    /// A fixed answer instead of the usual reply.
    Reply(lingua::response::Response),
    /// The question about a line of a new form, and the guess it asks about. The guess is kept only once the question
    /// is to be said (`Chat::speak`): a question that is cancelled is not one anyone heard, so a later "yes" confirms nothing.
    Asking(lingua::response::Response, Guess),
    /// The line is answered as another line: the reading and the text of the line it was taken to mean.
    Reread(Analysis, String),
    /// A word the player taught, asked about: what was told, in words, and what that rests on (`answers::coined`).
    Told(String, crate::basis::Basis),
}

/// A line said to the resident, as the resident says it of itself: "Do you want a drink?" is "Do I want a drink?".
pub(super) fn first_person(line: &str) -> String {
    line.split(' ')
        .map(|word| {
            let end = word.find(|c: char| !(c.is_alphabetic() || c == '\'')).unwrap_or(word.len());
            let (core, tail) = word.split_at(end);
            let swapped = match core.to_lowercase().as_str() {
                "you" => "I",
                "your" => "my",
                "yours" => "mine",
                "you're" => "I'm",
                "you've" => "I've",
                _ => return word.to_string(),
            };
            format!("{swapped}{tail}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Conv {
    pub(super) fn location_topic(&self, by: PersonId, to: PersonId) -> Option<interpret::LocationTopic> {
        self.locations.iter().find(|(speaker, listener, _)| *speaker == by && *listener == to).map(|row| row.2)
    }

    pub(super) fn note_location(&mut self, by: PersonId, to: PersonId, topic: Option<interpret::LocationTopic>) {
        const KEEP: usize = 8;
        self.locations.retain(|(speaker, listener, _)| *speaker != by || *listener != to);
        if let Some(topic) = topic {
            if self.locations.len() == KEEP {
                self.locations.remove(0);
            }
            self.locations.push((by, to, topic));
        }
    }
}

#[derive(Clone)]
pub(super) struct Clarification {
    pub(super) player: PersonId,
    pub(super) listener: PersonId,
    pub(super) original: String,
    pub(super) trouble: Trouble,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Report {
    None,
    Question,
    Pair { question: u64 },
    Answer { question: u64, explicit_report: bool },
}

#[derive(Clone)]
pub(super) struct Pending {
    pub(super) work: Option<crate::answers::frames_q::Work>,
    pub(super) before: interpret::Before,
    pub(super) conv: u32,
    pub(super) me: PersonId,
    pub(super) speaker: PersonId,
    pub(super) because: u64,
    /// When the line was heard. Days named in it are counted from here.
    pub(super) heard_at: GameTime,
    pub(super) due: GameTime,
    pub(super) volume: Volume,
    pub(super) heard: Analysis,
    pub(super) dialogue: reply::Dialogue,
    pub(super) gap: Option<Trouble>,
    pub(super) understood: bool,
    /// `heard`'s reading was put together by `bind_fragment` from a bare answer and the resident's own open question: the
    /// player said only the fragment, so the full message is no record of what was heard (transient; in no hash).
    pub(super) reconstructed: bool,
    /// The line filled an open part of the wrong its speaker told last (`hear/fill.rs`).
    pub(super) filled: bool,
    /// The player just asked which question they had put to this resident.
    pub(super) report: Report,
    /// The words as heard, kept for the episode and pacing.
    pub(super) line: String,
    /// The surface the reader's spans refer to when two turns formed one construction.
    pub(super) completed: Option<String>,
    /// What was caught of a line with no reading (`salvage.rs`; in no hash).
    pub(super) partial: Option<lingua::plan::Partial>,
    /// The willingness points the net added when the reply was decided.
    pub(super) bias: i8,
    /// The speak decision the reply's outcome is credited to.
    pub(super) decision: Option<u64>,
    /// The reply is "Are you looking for me?" to a greeting said to nobody in particular.
    pub(super) looking: bool,
    /// What the reader made of the line, for the lab's `/why` (`trace.rs`); in no hash.
    pub(super) stages: Option<crate::trace::Trace>,
}

/// A reply spoken, watched for two minutes: does the one answered go on?
#[derive(Clone)]
pub(super) struct Watch {
    pub(super) me: PersonId,
    pub(super) speaker: PersonId,
    pub(super) decision: u64,
    pub(super) at: GameTime,
}

/// How many times in one exchange a price is called too much before the buyer lets it be.
pub(super) const HAGGLES: u8 = 3;

/// How long after a reply the answered speaker's next line counts as going on.
pub(super) const FOLLOW_UP: u64 = 2 * GameTime::MINUTE;

#[derive(Clone)]
pub(super) struct Loan {
    pub(super) thing: ThingId,
    pub(super) item: lingua::mcl::Concept,
    pub(super) lender: PersonId,
    pub(super) borrower: PersonId,
    pub(super) due_day: u32,
    /// The lender's decision to lend, when the lender has a mind.
    pub(super) decision: Option<u64>,
}

#[derive(Clone)]
pub(super) struct Promised {
    pub(super) id: u32,
    pub(super) me: PersonId,
    pub(super) speaker: PersonId,
    pub(super) item: lingua::mcl::Concept,
    pub(super) delivered: bool,
    pub(super) due_day: u32,
    pub(super) mark: usize,
    /// The decision of `me` that accepted the promise, when `me` has a mind.
    pub(super) decision: Option<u64>,
}

impl Promised {
    pub(super) fn accepts(&self, delivered: lingua::mcl::Concept) -> bool {
        self.item == delivered || crate::concepts::things_of_mcl(self.item).iter()
            .any(|&k| crate::concepts::mcl_of_thing(k) == delivered)
    }

    pub(super) fn specific(&self) -> Option<lingua::mcl::Concept> {
        (crate::concepts::things_of_mcl(self.item).len() <= 1).then_some(self.item)
    }

    /// Both attention before the deadline and settlement use the actual handover.
    pub(super) fn fulfilled(&self, living: Option<&Living>) -> bool {
        self.delivered || living.is_some_and(|l| {
            l.ledger.entries().iter().skip(self.mark).any(|e| {
                e.delivery(self.speaker, self.me, &l.things).is_some_and(|k| self.accepts(crate::concepts::mcl_of_thing(k)))
            })
        })
    }
}

impl Chat {
    /// Greetings not returned in time count against their form.
    pub(super) fn expire_greets(&mut self, now: GameTime) {
        if self.open_greets.is_empty() {
            return;
        }
        let (old, keep): (Vec<OpenGreet>, Vec<OpenGreet>) =
            std::mem::take(&mut self.open_greets).into_iter().partition(|g| now.since(g.at) > GREET_WAIT);
        self.open_greets = keep;
        for g in old {
            self.variants.reinforce(g.from, g.v, false);
        }
    }

    /// A greeting line was said: it returns an open one, or opens one itself.
    pub(super) fn note_greeting(&mut self, u: &Utter, v: Variant, now: GameTime) {
        let hit = self.open_greets.iter().position(|g| {
            g.from != u.speaker && g.to.is_none_or(|t| t == u.speaker) && u.to.is_none_or(|t| t == g.from)
        });
        match hit {
            Some(i) => {
                let g = self.open_greets.remove(i);
                self.variants.reinforce(g.from, g.v, true);
            }
            None => {
                self.open_greets.push(OpenGreet { from: u.speaker, to: u.to, at: now, v });
                if self.open_greets.len() > 16 {
                    let g = self.open_greets.remove(0);
                    self.variants.reinforce(g.from, g.v, false);
                }
            }
        }
    }

    /// A sale was made or refused: the item word each of the two said in the exchange, if its wait is not over, goes up or down.
    /// A word is taken by the sale, so one sale pays one word once (`Variants::take_item`).
    pub(super) fn note_trade_words(&mut self, people: [PersonId; 2], success: bool, now: GameTime) {
        for p in people {
            self.last_item.remove(&p.0);
            if let Some(v) = self.variants.take_item(p, now.0) {
                self.variants.reinforce(p, v, success);
            }
        }
        // The novel forms they said in this exchange settle with it (B07C): one outcome for each form, once.
        self.settle_forms(people, success, now);
    }

    /// A resident said the novel form `key` in line `line`: the talk of the pair keeps it until the exchange settles. A form of
    /// the same speaker and key waits once (the newest line), and the oldest goes first past `FORMS_WAIT_MAX`.
    pub(super) fn wait_form(&mut self, ci: usize, who: PersonId, key: crate::variants::FormKey, line: u64, now: GameTime) {
        let forms = &mut self.convs[ci].forms;
        forms.retain(|f| !(f.who == who && f.key == key));
        forms.push(FormWait { who, key, line, at: now });
        if forms.len() > FORMS_WAIT_MAX {
            forms.remove(0);
        }
    }

    /// The forms `people` said in their talk, whose wait is not over, settle with `success`; the rest are let go (`Variants::settle_form`).
    pub(super) fn settle_forms(&mut self, people: [PersonId; 2], success: bool, now: GameTime) {
        let Some(ci) = self.conv_of(people[0], people[1]) else { return };
        let (mine, keep): (Vec<FormWait>, Vec<FormWait>) = std::mem::take(&mut self.convs[ci].forms).into_iter().partition(|f| people.contains(&f.who));
        self.convs[ci].forms = keep;
        for f in mine.into_iter().filter(|f| now.since(f.at) <= crate::variants::ITEM_WAIT) {
            self.variants.settle_form(f.who, f.key, success, now.day());
        }
    }

    /// The talk `a` and `b` are in. A pair has one talk at a time (a new one replaces the old, `Chat::engage`); were more
    /// than one to match, the open one wins, then the newest, then the lowest id, so the choice never rests on list order.
    /// Questions of one pair on several topics live inside the one talk (`Conv::opens`, at most `expect::MAX_OPEN` for a
    /// pair, each tied to the speech that asked it); a talk with no word for `STALE` is dropped by `Chat::expire`.
    pub(super) fn conv_of(&self, a: PersonId, b: PersonId) -> Option<usize> {
        self.convs
            .iter()
            .enumerate()
            .filter(|(_, c)| c.members.iter().any(|m| m.who == a) && c.members.iter().any(|m| m.who == b))
            .max_by_key(|(_, c)| (!c.closed, c.last_at, std::cmp::Reverse(c.id)))
            .map(|(i, _)| i)
    }

    /// The next player turn spends the opportunity, even if addressed elsewhere or lost.
    pub(super) fn take_clarification(&mut self, u: &Utter, g: &Ground) -> Option<Clarification> {
        let mut found = None;
        for c in &mut self.convs {
            if !c.clarification.as_ref().is_some_and(|q| q.player == u.speaker) {
                continue;
            }
            let q = c.clarification.take()?;
            if !c.closed && u.to.is_none_or(|to| to == q.listener) {
                found = Some(q);
            }
        }
        let q = found?;
        if self.mode != SpeechMode::Organic || !self.organic.grammar {
            return None;
        }
        if u.to.is_none() && (self.engaged(u.speaker) != Some(q.listener)
            || g.stands.iter().any(|s| s.who != q.listener && g.name(s.who).is_some_and(|n| names_in(&u.text, &n)))) {
            return None;
        }
        Some(q)
    }

    pub(super) fn expire(&mut self, now: GameTime) {
        self.expire_greets(now);
        self.note_unspoken();
        let pending = &self.pending;
        self.convs.retain(|c| {
            let keep = now.since(c.last_at) <= STALE || pending.iter().any(|p| p.conv == c.id);
            if !keep && self.organic.turns {
                for a in &c.members {
                    for b in c.members.iter().filter(|b| b.who != a.who) {
                        self.turns.end(a.who, b.who);
                    }
                }
            }
            keep
        });
        self.settle_episodes(now);
    }

    /// A talk the player has had with a resident who has not spoken in it yet is kept for the episode as well.
    pub(super) fn note_unspoken(&mut self) {
        if !self.organic.episodes {
            return;
        }
        // Once settled, a closed conversation must not seed a new draft on
        // every tick. That would evict the real departure from memory.
        for c in self.convs.iter().filter(|c| !c.closed) {
            for a in c.members.iter().filter(|m| !self.visitors.iter().any(|v| v.who == m.who)) {
                for b in c.members.iter().filter(|m| self.visitors.iter().any(|v| v.who == m.who)) {
                    self.episodes.heard(c.id, a.who, b.who, c.last_at, &c.mentions);
                }
            }
        }
    }

    /// The speaker of a line goes on within two minutes of a reply to them: the answering
    /// decision of the one who replied is credited +1 (once: the id is the decision's own).
    pub(super) fn follow_up(&mut self, me: PersonId, u: &Utter, now: GameTime, minds: Option<&mut Minds>) {
        let Some(m) = minds else { return };
        let (hit, keep): (Vec<Watch>, Vec<Watch>) = std::mem::take(&mut self.watches)
            .into_iter()
            .partition(|w| w.me == me && w.speaker == u.speaker && now.since(w.at) <= FOLLOW_UP);
        self.watches = keep;
        for w in hit {
            let id = crate::minds::outcome_id(crate::minds::SPEAK_RESULT | w.decision << 8, w.me, w.speaker, now.day() as u32);
            m.observe(w.me, w.decision, id, kernel::fx::Fx::ONE, now.day() as u32);
        }
    }

    /// Replies whose two minutes have passed without a follow-up: when the one answered is no
    /// longer within hearing the answer was left unheard, which counts -1 to the decision;
    /// otherwise the talk simply ended and nothing is credited.
    pub(super) fn settle_watches(&mut self, now: GameTime, gm: &mut GroundMut) {
        let (over, keep): (Vec<Watch>, Vec<Watch>) = std::mem::take(&mut self.watches).into_iter().partition(|w| now.since(w.at) > FOLLOW_UP);
        self.watches = keep;
        for w in over {
            let (me_at, from_at) = {
                let g = gm.ground();
                (g.stands.iter().find(|s| s.who == w.me).copied(), g.stands.iter().find(|s| s.who == w.speaker).copied())
            };
            let near = matches!((me_at, from_at), (Some(a), Some(b)) if hearing(&gm.sight(), &a, &b, Volume::Say, true).is_some());
            if near {
                continue;
            }
            if let Some(m) = gm.minds.as_deref_mut() {
                let id = crate::minds::outcome_id(crate::minds::SPEAK_RESULT | w.decision << 8, w.me, w.speaker, now.day() as u32);
                m.observe(w.me, w.decision, id, -kernel::fx::Fx::ONE, now.day() as u32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn talk(id: u32, a: u32, b: u32, at: u64, closed: bool) -> Conv {
        let member = |who: u32| Member { who: PersonId(who), engagement: 100, last: GameTime(at) };
        Conv {
            id,
            members: vec![member(a), member(b)],
            ctx: Context::new(id),
            refs: Vec::new(),
            last: None,
            mentions: Vec::new(),
            relatives: Vec::new(),
            last_at: GameTime(at),
            closed,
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
            started: GameTime(at),
            guess: None,
            opens: Vec::new(),
        }
    }

    #[test]
    fn a_pair_with_several_talks_gets_the_open_newest_one_whatever_the_order() {
        let (a, b) = (PersonId(1), PersonId(2));
        let mut chosen = Vec::new();
        for order in [[0usize, 1, 2, 3], [3, 2, 1, 0], [1, 3, 0, 2]] {
            let mut chat = Chat::new();
            let mut talks = vec![Some(talk(1, 1, 2, 500, true)), Some(talk(2, 1, 2, 100, false)), Some(talk(3, 1, 2, 300, false)), Some(talk(4, 1, 9, 900, false))];
            for i in order {
                chat.convs.push(talks[i].take().expect("each talk once"));
            }
            let i = chat.conv_of(a, b).expect("the pair is talking");
            chosen.push(chat.convs[i].id);
            // The other pair's talk is its own, and a pair with no talk has none.
            assert_eq!(chat.conv_of(PersonId(9), a).map(|j| chat.convs[j].id), Some(4));
            assert_eq!(chat.conv_of(b, PersonId(9)), None);
        }
        // The closed talk (newest of all) never wins over an open one; of two open, the newer.
        assert_eq!(chosen, vec![3, 3, 3]);
    }
}

#[cfg(test)]
mod miss_tests {
    use super::{Manner, PersonId};

    #[test]
    fn misses_in_a_row_are_counted_for_each_resident_and_end_with_a_followed_line() {
        let (mut manner, me, other) = (Manner::default(), PersonId(1), PersonId(2));
        manner.count_miss(me, true);
        manner.count_miss(me, true);
        assert_eq!((manner.misses(me), manner.misses(other)), (2, 0));
        manner.count_miss(me, false);
        assert_eq!(manner.misses(me), 0);
    }
}
