//! The scripted lab: one resident, one visitor and the turns between them (moved out of `play.rs`).

use super::*;
use lingua::speech_plan::LanguageContext;
use lingua::english::Engine;
use town::speech::{Reach, Utter};
use town::Ctx;

pub(super) struct Lab<'a> {
    pub(super) town: &'a mut Town,
    pub(super) visitor: PersonId,
    pub(super) who: PersonId,
    pub(super) who_name: String,
    pub(super) stand: Stand,
    pub(super) turns: Vec<Turn>,
    pub(super) last_reply_at: Option<u64>,
    pub(super) last_closed: bool,
    pub(super) last_answer_text: Option<String>,
    pub(super) facts_seen: Vec<String>,
    /// The bystanders, their distance in tiles, and the claims each held before the turn.
    pub(super) by: Vec<(PersonId, i32)>,
    pub(super) held_seen: Vec<BTreeSet<String>>,
    /// Who the turn's replies are waited from (the resident, or a bystander the player asked).
    pub(super) focus: PersonId,
}

impl Lab<'_> {
    pub(super) fn now(&self) -> u64 {
        self.town.sim.now().0
    }

    pub(super) fn restand(&mut self) {
        self.stand = stand_of(self.town, self.who, self.visitor);
        self.town.life.set_visitors(vec![self.stand], PURSE);
        if !self.by.is_empty() {
            let placed = self.by.iter().map(|(b, d)| Stand { who: *b, place: self.stand.place, tile: Pos::new(self.stand.tile.x + d, self.stand.tile.y) }).collect();
            self.town.life.place_residents(placed);
        }
    }

    pub(super) fn name_of(&self, who: PersonId) -> String {
        self.town.sim.world().people.get(who.index()).map_or("someone".to_string(), |p| p.name.split_whitespace().next().unwrap_or("someone").to_string())
    }

    /// What each bystander made of the line just said (stored, refused and why, or not taken in).
    pub(super) fn took_in(&self, except: PersonId) -> Vec<String> {
        self.by
            .iter()
            .filter(|(b, _)| *b != except)
            .map(|(b, _)| {
                let how = match self.town.life.chat().kept_of(*b) {
                    None => "did not take it in".to_string(),
                    Some(town::speech::Kept::Stored(h)) => format!("kept {:?}", h.held.claim),
                    Some(town::speech::Kept::Refused(r)) => format!("refused: {r}"),
                };
                format!("{} {how}", self.name_of(*b))
            })
            .collect()
    }

    /// What the bystanders made of what was said since `from` (a line number): the things overheard and the
    /// claims they hold now that they did not before.
    pub(super) fn bystander_lines(&mut self, from: u64, mut out: Vec<String>) -> Vec<String> {
        if self.by.is_empty() {
            return out;
        }
        let log: Vec<town::overhear::Entry> = self.town.life.overheard().iter().filter(|e| e.line >= from).copied().collect();
        for e in log {
            let (l, s) = (self.name_of(e.listener), self.name_of(e.speaker));
            let sp = if e.speaker == self.visitor { "you".to_string() } else { s };
            out.push(format!("{l} overheard {sp}: {:?}, {} percent of the words lost, confidence {} percent", e.kind, e.lost, u32::from(e.confidence.0) * 100 / 65_535));
        }
        for k in 0..self.by.len() {
            let who = self.by[k].0;
            let name = self.name_of(who);
            let now: Vec<(String, String)> = self
                .town
                .soc
                .minds
                .all_held(who)
                .iter()
                .map(|h| {
                    let teller = h.teller.map_or("-".to_string(), |t| if t == self.visitor { "you".to_string() } else { self.name_of(t) });
                    (format!("{:?}", h.claim), format!("{:?} {} percent, teller {teller}", h.evidence, u32::from(h.confidence.0) * 100 / 65_535))
                })
                .collect();
            for (claim, how) in &now {
                if !self.held_seen[k].contains(claim) {
                    out.push(format!("{name} now holds {claim} ({how})"));
                }
            }
            self.held_seen[k] = now.into_iter().map(|(c, _)| c).collect();
        }
        out
    }

    /// Lets game time pass to `until`, a second at a time while a reply waits, a minute at a time otherwise;
    /// returns what others said to the player meanwhile and the replies of the resident.
    pub(super) fn flow(&mut self, until: u64, patient: bool) -> (Vec<(String, String)>, Vec<AnswerView>) {
        let mut others = Vec::new();
        let mut answers = Vec::new();
        let start = self.now();
        let mut tally = Tally::default();
        while self.now() < until {
            let left = until - self.now();
            let waiting = self.town.life.chat().waiting();
            if patient && !waiting {
                break;
            }
            let step = if waiting { 1 } else { left.min(60) };
            self.town.advance(step as u32, &mut tally).expect("advance without a file");
            let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
            self.town.life.tick(&mut cx);
            self.town.life.take_deed_trace();
            for (spoken, heard) in self.town.life.take_speech() {
                let speaker = spoken.utter.speaker;
                let to_me = heard.iter().any(|d| d.listener == self.visitor && d.reach != Reach::OutOfRange);
                let name = self.town.sim.world().people.get(speaker.index()).map_or("someone".to_string(), |p| p.name.clone());
                if speaker == self.focus && spoken.utter.to == Some(self.visitor) {
                    let mut topics = BTreeSet::new();
                    if let Some(c) = &spoken.plan.utt.content {
                        topics_of(c, &mut topics);
                    }
                    answers.push(AnswerView {
                        speaker: name,
                        act: spoken.plan.utt.act,
                        text: spoken.utter.text.clone(),
                        mcl: lingua::english::speech::said(&spoken.plan).0.spell(),
                        topics,
                        reason: spoken.plan.utt.content.as_ref().is_some_and(|c| c.reason.is_some()),
                        after: self.now() - start,
                        kind: town::trace::reply_kind(&spoken.plan, spoken.basis),
                    });
                } else if to_me {
                    others.push((name, spoken.utter.text.clone()));
                }
            }
        }
        (others, answers)
    }

    pub(super) fn facts(&self) -> Vec<String> {
        self.town.life.chat().facts().of(self.focus, self.visitor).iter().map(|f| format!("{:?} {:?} {:?}", f.said.kind, f.said.concept, f.said.text)).collect()
    }

    pub(super) fn new_turn(&self, kind: Kind, tag: Tag, line: String) -> Turn {
        let at = self.now();
        Turn {
            n: self.turns.len() + 1,
            kind,
            tag,
            line,
            clock: stamp(at),
            at,
            place: place_name(self.town, self.stand.place, self.stand.tile),
            reach: "-".into(),
            waited: 0,
            timeout: false,
            answers: Vec::new(),
            others: Vec::new(),
            read: None,
            ctx: None,
            control: None,
            kept: "-".into(),
            voice: "you".into(),
            bystander: Vec::new(),
            facts_new: Vec::new(),
            facts_all: self.facts(),
            thread_expected: false,
            thread_after: "-".into(),
            cells: Vec::new(),
            notes: Vec::new(),
            stages: Vec::new(),
        }
    }

    /// Starts the boar trouble at a severity, or ends it when there is none.
    pub(super) fn trouble(&mut self, severity: Option<u8>) -> bool {
        let Some(severity) = severity else {
            self.town.sim.end_trouble();
            return true;
        };
        let Some(lair) = lair_of(self.town.sim.world()) else { return false };
        self.town.sim.begin_trouble(lair, severity)
    }

    /// The resident posts a request to kill the boar.
    pub(super) fn request(&mut self, coins: u16) -> bool {
        let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
        self.town.life.raise_boar_request(self.who, coins, &mut cx).is_some()
    }

    /// The visitor's purse becomes `coins`, through the ledger.
    pub(super) fn purse(&mut self, coins: u32) -> bool {
        const WHY: u32 = 0x5055_00F0;
        self.town.life.one_purse(&mut self.town.soc);
        let Some(living) = self.town.life.living_mut() else { return false };
        let account = town::ledger::Account::Person(self.visitor);
        let have = living.ledger.coins(account);
        if coins > have {
            living.ledger.mint(account, coins - have, WHY);
            return true;
        }
        coins == have || living.ledger.sink(account, have - coins, WHY).is_ok()
    }

    pub(super) fn say(&mut self, text: &str, tag: Tag) {
        self.say_aimed(text, tag, Volume::Say, self.who);
    }

    /// A line of the player to `target` (the resident, or a bystander) at a volume.
    pub(super) fn say_aimed(&mut self, text: &str, tag: Tag, volume: Volume, target: PersonId) {
        self.focus = target;
        self.restand();
        let mut t = self.new_turn(Kind::Say, tag, text.to_string());
        if target != self.who || volume == Volume::Whisper {
            let how = if volume == Volume::Whisper { "whispering".to_string() } else { format!("to {}", self.name_of(target)) };
            t.voice = format!("you ({how})");
        }
        t.thread_expected = self.last_reply_at.is_some_and(|r| self.now().saturating_sub(r) <= 10 * GameTime::MINUTE) && !self.last_closed;
        self.town.life.take_lab();
        let id = self.town.life.next_line_id();
        let u = Utter { id, speaker: self.visitor, from: self.stand, text: text.to_string(), volume, to: Some(target) };
        let deliveries = {
            let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
            self.town.life.say(u, &mut cx)
        };
        t.reach = deliveries.iter().find(|d| d.listener == target).map_or("-".to_string(), |d| format!("{:?}", d.reach));
        let trace = self.town.life.take_lab().into_iter().find(|r| r.listener == target && r.line == id);
        if let Some(r) = &trace {
            let ctx = &r.cx;
            t.ctx = Some(CtxView {
                conv: r.conv,
                refs: ctx.referents.len(),
                last: describe_last(&ctx.last),
                mentions: ctx.mentions.iter().map(mention_text).collect(),
                knows: ctx.knows.len(),
                says: ctx.says.len(),
            });
            let mut view = read_view(&r.analysis, &r.text);
            view.choice.clone_from(&r.choice);
            t.read = Some(view);
            // The control: the same words read with no thread at all.
            let bare = LanguageContext { referents: Vec::new(), last: None, mentions: Vec::new(), ..ctx.clone() };
            let c = Engine.analyze(&r.text, &bare);
            t.control = Some(ControlView {
                act: c.readings.first().map_or(Act::Exclaim, |r| r.utt.act),
                conf: c.readings.first().map_or(0, |r| r.confidence),
                missing: c.missing.iter().map(|m| format!("{m:?}")).collect(),
                topics: reading_topics(&c),
                some: c.readings.first().is_some(),
            });
        }
        let took = self.took_in(target);
        t.kept = match self.town.life.chat().kept_of(target) {
            None => "not taken in".into(),
            Some(town::speech::Kept::Stored(h)) => format!("stored {:?}", h.held.claim),
            Some(town::speech::Kept::Refused(r)) => format!("refused: {r}"),
        };
        let sent = self.now();
        let (others, answers) = self.flow(sent + PATIENCE, true);
        t.waited = answers.last().map_or(self.now() - sent, |a| a.after);
        t.timeout = answers.is_empty() && t.waited >= PATIENCE;
        t.others = others;
        t.answers = answers;
        t.stages = self.town.life.take_trace().map_or_else(Vec::new, |s| s.stages.into_iter().map(|(name, text)| (name.to_string(), text)).collect());
        let now_facts = self.facts();
        t.facts_new = now_facts.iter().filter(|f| !self.facts_seen.contains(f)).cloned().collect();
        self.facts_seen = now_facts.clone();
        t.facts_all = now_facts;
        if !t.answers.is_empty() {
            self.last_reply_at = Some(self.now());
        }
        t.bystander = self.bystander_lines(id, took);
        t.thread_after = match self.town.life.chat().thread_of(target, self.visitor) {
            None => "none".into(),
            Some((refs, last, mentions, closed)) => format!(
                "refs={} last={} mentions=[{}]{}",
                refs.len(),
                describe_last(&last),
                mentions.iter().map(mention_text).collect::<Vec<_>>().join(", "),
                if closed { " closed" } else { "" }
            ),
        };
        self.last_closed = self.town.life.chat().thread_of(target, self.visitor).is_some_and(|x| x.3)
            || t.read.as_ref().is_some_and(|r| r.act == Act::Farewell);
        self.last_answer_text = t.answers.last().map(|a| a.text.clone());
        self.turns.push(t);
        self.focus = self.who;
    }

    /// The resident says a line aloud to the first bystander; the player stands by.
    pub(super) fn between(&mut self, text: &str) {
        let to = self.by[0].0;
        self.focus = to;
        self.restand();
        let mut t = self.new_turn(Kind::Aside, Tag::Plain, text.to_string());
        t.voice = format!("{} (to {})", self.name_of(self.who), self.name_of(to));
        let id = self.town.life.next_line_id();
        let from = Stand { who: self.who, ..self.stand };
        let u = Utter { id, speaker: self.who, from, text: text.to_string(), volume: Volume::Say, to: Some(to) };
        let deliveries = {
            let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
            self.town.life.say(u, &mut cx)
        };
        t.reach = deliveries.iter().find(|d| d.listener == self.visitor).map_or("-".to_string(), |d| format!("{:?}", d.reach));
        let took = self.took_in(to);
        let sent = self.now();
        let (others, _) = self.flow(sent + PATIENCE, true);
        t.others = others;
        t.bystander = self.bystander_lines(id, took);
        self.turns.push(t);
        self.focus = self.who;
    }

    /// Waits; a wait with no checked end is refused before the clock or the turns are touched.
    pub(super) fn wait(&mut self, w: Wait, time_of_day: u64) -> Result<(), String> {
        let target = crate::dialogs::scenario::wait_end(GameTime(self.now()), &w, time_of_day).map_err(|e| format!("wait: {e}"))?.0;
        let text = match w {
            Wait::Secs(s) => format!("wait {}", span_text(s)),
            Wait::NextDay => "wait next day".to_string(),
        };
        let (mut others, unprompted) = self.flow(target, false);
        // What the resident said on its own during the wait (a prompt, an afterthought, a leave-taking) is part of the wait.
        others.extend(unprompted.into_iter().map(|a| (a.speaker, a.text)));
        self.restand();
        let mut t = self.new_turn(Kind::Wait, Tag::Plain, text);
        t.others = others;
        self.turns.push(t);
        Ok(())
    }
}
