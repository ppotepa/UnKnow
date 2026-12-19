//! Plays one scenario in a town of its own and records every turn.
//!
//! The player's line goes the way the game's chat line goes: `Life::say` with an `Utter` from the
//! player's stand, addressed (as `/to NAME` does) to the resident, then game time passes second by
//! second until the reply is spoken (`chat_script::Stage` does the same). The visitor stands where
//! the resident stands before each line, so a wait never walks the resident out of hearing.

use town::item_words::ThingWords;
use std::collections::BTreeSet;

use kernel::{GameTime, PersonId};
use lingua::english::{Act, Analysis, Arg, Content, Engine, LanguageContext, LanguageEngine, Reading};
use town::handle::Stand;
use town::speech::{Reach, Utter, Volume};
use town::Ctx;
use world::Pos;

use super::scenario::{Aim, Edits, Scenario, Sel, Step, Tag, Wait};
use crate::{Tally, Town};

/// Coins the visitor carries.
pub(crate) const PURSE: u32 = 50;
/// The longest a reply is waited for, in game seconds.
pub(crate) const PATIENCE: u64 = 300;

#[derive(Clone, Debug)]
pub struct AnswerView {
    pub speaker: String,
    pub act: Act,
    pub text: String,
    pub mcl: String,
    pub topics: BTreeSet<String>,
    pub reason: bool,
    pub after: u64,
}

#[derive(Clone, Debug)]
pub struct ReadView {
    pub choice: Option<String>,
    pub act: Act,
    pub pred: String,
    pub conf: u8,
    pub unknown: usize,
    pub class_only: usize,
    pub missing: Vec<String>,
    pub ambiguous: bool,
    pub unsupported: bool,
    /// "frame" (the frame reader's message stands), "old" (the older parser's content only) "act-only" (an act with no content, a greeting) or "none" (no reading).
    pub kind: &'static str,
    pub mcl: String,
    pub topics: BTreeSet<String>,
    pub sentences: usize,
    pub unknown_words: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct CtxView {
    pub conv: bool,
    pub refs: usize,
    pub last: String,
    pub mentions: Vec<String>,
    pub knows: usize,
    pub says: usize,
}

impl CtxView {
    pub fn empty(&self) -> bool {
        self.refs == 0 && self.last == "-" && self.mentions.is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct ControlView {
    pub act: Act,
    pub conf: u8,
    pub missing: Vec<String>,
    pub topics: BTreeSet<String>,
    pub some: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Say,
    Wait,
    /// The resident speaks to a bystander (two residents talk); the player only stands by.
    Aside,
}

#[derive(Clone, Debug)]
pub struct Turn {
    pub n: usize,
    pub kind: Kind,
    pub tag: Tag,
    /// The player's line, or the wait as written.
    pub line: String,
    /// "d1 10:04:12": the day and clock when the line was said (a wait: when it ended).
    pub clock: String,
    pub at: u64,
    pub place: String,
    pub reach: String,
    /// Game seconds from sending the line until the last reply was spoken (or until the wait was given up).
    pub waited: u64,
    /// No reply came within the patience: the turn is logged as NO REPLY and the next line goes out.
    pub timeout: bool,
    pub answers: Vec<AnswerView>,
    /// Lines of others that reached the player meanwhile (speaker, text).
    pub others: Vec<(String, String)>,
    pub read: Option<ReadView>,
    pub ctx: Option<CtxView>,
    pub control: Option<ControlView>,
    pub kept: String,
    /// Who says the line: "you", "you (whispering)", "you (to Bran)", or a resident's name.
    pub voice: String,
    /// What the bystanders made of the lines of this turn (and the replies to it): what they overheard and what they hold newly.
    pub bystander: Vec<String>,
    pub facts_new: Vec<String>,
    pub facts_all: Vec<String>,
    /// A thread with this resident was open before the line (a reply within ten minutes, no farewell).
    pub thread_expected: bool,
    pub thread_after: String,
    /// Indicator cells, filled by `judge`.
    pub cells: Vec<super::judge::Cell>,
    pub notes: Vec<String>,
    /// What each stage of the pipeline made of the line (`town::trace`): stage name and text, as `/why` shows them.
    pub stages: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct Played {
    pub scenario: Scenario,
    pub profile: String,
    pub resident: String,
    pub resident_id: u32,
    /// The full description of the resident when the first line goes out (`describe`).
    pub describe: Vec<String>,
    /// The bystanders as the header describes them: name and trade, id, distance, then `describe`.
    pub bystanders: Vec<(String, u32, i32, Vec<String>)>,
    /// The resident as the oracles of the organic-speech lab read them.
    pub facts: super::oracle::Facts,
    pub notes: Vec<String>,
    pub turns: Vec<Turn>,
}

fn stamp(t: u64) -> String {
    let (d, s) = (t / GameTime::DAY, t % GameTime::DAY);
    format!("d{} {:02}:{:02}:{:02}", d + 1, s / 3600, s % 3600 / 60, s % 60)
}

pub(super) fn topics_of(c: &Content, out: &mut BTreeSet<String>) {
    let p = format!("{:?}", c.pred);
    if !matches!(p.as_str(), "Be" | "Do" | "Have") {
        out.insert(p);
    }
    for a in [&c.agent, &c.patient, &c.thing, &c.owner, &c.place] {
        if let Arg::Thing { concept, .. } = a {
            out.insert(format!("{concept:?}"));
        }
    }
    if let Some(r) = &c.reason {
        topics_of(r, out);
    }
}

fn reading_topics(a: &Analysis) -> BTreeSet<String> {
    let mut t = BTreeSet::new();
    for r in a.sentences.iter().chain(a.readings.first()) {
        if let Some(c) = &r.utt.content {
            topics_of(c, &mut t);
        }
    }
    t
}

fn describe_last(u: &Option<lingua::english::Utterance>) -> String {
    match u {
        None => "-".into(),
        Some(u) => format!("{:?} {}", u.act, u.content.as_ref().map_or("-".to_string(), |c| format!("{:?}", c.pred))),
    }
}

pub(crate) fn mention_text(m: &lingua::english::reference::Mention) -> String {
    let mut s = format!("{:?}", m.concept);
    if let Some(n) = &m.name {
        s.push_str(&format!("({n})"));
    }
    if let Some(c) = m.coins {
        s.push_str(&format!(" {c}c"));
    }
    s
}

pub(crate) fn read_view(a: &Analysis, text: &str) -> ReadView {
    let r: Option<&Reading> = a.readings.first();
    let (mcl, kind) = match r {
        None => ("-".to_string(), "none"),
        Some(r) => {
            let kind = match r.utt.content.as_ref() {
                Some(c) if c.frame.as_ref().is_some_and(|f| f.message.is_some()) => "frame",
                Some(_) => "old",
                None => "act-only",
            };
            (lingua::english::speech::heard(r).0.spell(), kind)
        }
    };
    ReadView {
        choice: None,
        act: r.map_or(Act::Exclaim, |r| r.utt.act),
        pred: r.and_then(|r| r.utt.content.as_ref()).map_or("-".into(), |c| format!("{:?}", c.pred)),
        conf: r.map_or(0, |r| r.confidence),
        unknown: a.unknown.len(),
        class_only: a.class_only.len(),
        missing: a.missing.iter().map(|m| format!("{m:?}")).collect(),
        ambiguous: a.ambiguous_ref,
        unsupported: a.unsupported.is_some(),
        kind: if r.is_none() { "none" } else { kind },
        mcl,
        topics: reading_topics(a),
        sentences: a.sentences.len(),
        unknown_words: a.unknown.iter().filter_map(|&(s, e)| text.get(s..e)).map(str::to_string).collect(),
    }
}

fn pick(town: &Town, sel: &Sel) -> Option<PersonId> {
    let people = &town.sim.world().people;
    match sel {
        Sel::Id(i) => people.iter().find(|p| p.id.0 == *i).map(|p| p.id),
        Sel::Role(r) if r == ELDER => elder(people).map(|i| people[i].id),
        Sel::Role(r) => people.iter().find(|p| &p.trade == r).map(|p| p.id),
    }
}

/// The role that names the oldest person of the town (the lowest id among equals), for the scenarios of what the old remember.
const ELDER: &str = "elder";

fn elder(people: &[world::Person]) -> Option<usize> {
    people.iter().enumerate().max_by_key(|(_, p)| (p.age, std::cmp::Reverse(p.id.0))).map(|(i, _)| i)
}

fn pick_world(w: &world::World, sel: &Sel) -> Option<usize> {
    match sel {
        Sel::Id(i) => w.people.iter().position(|p| p.id.0 == *i),
        Sel::Role(r) if r == ELDER => elder(&w.people),
        Sel::Role(r) => w.people.iter().position(|p| &p.trade == r),
    }
}

pub fn apply_trait_edits(w: &mut world::World, sel: &Sel, e: &Edits) {
    let Some(i) = pick_world(w, sel) else { return };
    let p = &mut w.people[i];
    for (k, v) in &e.traits {
        let u = kernel::Unit::from_percent(*v);
        match k.as_str() {
            "openness" => p.temperament.openness = u,
            "discipline" => p.temperament.discipline = u,
            "sociability" => p.temperament.sociability = u,
            "warmth" => p.temperament.warmth = u,
            "neuroticism" => p.temperament.neuroticism = u,
            _ => {
                let mut vals = p.character.values();
                if let Some(at) = world::character::NAMES.iter().position(|n| n == k || n.split_whitespace().last() == Some(k.as_str())) {
                    vals[at] = *v;
                    p.character = world::Character::from_values(vals);
                }
            }
        }
    }
}

/// The names the trait overrides may use, for the error of a wrong one.
pub fn trait_names() -> Vec<String> {
    let mut v: Vec<String> = ["openness", "discipline", "sociability", "warmth", "neuroticism"].iter().map(|s| s.to_string()).collect();
    v.extend(world::character::NAMES.iter().map(|n| n.split_whitespace().last().unwrap_or(n).to_string()));
    v
}

fn place_name(town: &Town, id: Option<kernel::PlaceId>, tile: Pos) -> String {
    match id.and_then(|id| town.sim.world().places.iter().find(|p| p.id == id)) {
        Some(p) => p.name.clone(),
        None => format!("outdoors at {},{}", tile.x, tile.y),
    }
}

pub(crate) fn stand_of(town: &Town, who: PersonId, visitor: PersonId) -> Stand {
    let b = &town.sim.bodies()[who.index()];
    Stand { who: visitor, place: b.inside, tile: Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)) }
}

fn in_place_kind(town: &Town, who: PersonId, want: &str) -> bool {
    let b = &town.sim.bodies()[who.index()];
    let Some(p) = b.inside.and_then(|id| town.sim.world().places.iter().find(|p| p.id == id)) else { return false };
    let kind = format!("{:?}", p.kind).to_lowercase();
    let want = match want {
        "inn" => "tavern",
        "shop" => "store",
        w => w,
    };
    kind == want || p.name.to_lowercase().contains(want)
}

struct Lab<'a> {
    town: &'a mut Town,
    visitor: PersonId,
    who: PersonId,
    who_name: String,
    stand: Stand,
    turns: Vec<Turn>,
    last_reply_at: Option<u64>,
    last_closed: bool,
    last_answer_text: Option<String>,
    facts_seen: Vec<String>,
    /// The bystanders, their distance in tiles, and the claims each held before the turn.
    by: Vec<(PersonId, i32)>,
    held_seen: Vec<BTreeSet<String>>,
    /// Who the turn's replies are waited from (the resident, or a bystander the player asked).
    focus: PersonId,
}

impl Lab<'_> {
    fn now(&self) -> u64 {
        self.town.sim.now().0
    }

    fn restand(&mut self) {
        self.stand = stand_of(self.town, self.who, self.visitor);
        self.town.life.set_visitors(vec![self.stand], PURSE);
        if !self.by.is_empty() {
            let placed = self.by.iter().map(|(b, d)| Stand { who: *b, place: self.stand.place, tile: Pos::new(self.stand.tile.x + d, self.stand.tile.y) }).collect();
            self.town.life.place_residents(placed);
        }
    }

    fn name_of(&self, who: PersonId) -> String {
        self.town.sim.world().people.get(who.index()).map_or("someone".to_string(), |p| p.name.split_whitespace().next().unwrap_or("someone").to_string())
    }

    /// What each bystander made of the line just said (stored, refused and why, or not taken in).
    fn took_in(&self, except: PersonId) -> Vec<String> {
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
    fn bystander_lines(&mut self, from: u64, mut out: Vec<String>) -> Vec<String> {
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
    fn flow(&mut self, until: u64, patient: bool) -> (Vec<(String, String)>, Vec<AnswerView>) {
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
                    });
                } else if to_me {
                    others.push((name, spoken.utter.text.clone()));
                }
            }
        }
        (others, answers)
    }

    fn facts(&self) -> Vec<String> {
        self.town.life.chat().facts().of(self.focus, self.visitor).iter().map(|f| format!("{:?} {:?} {:?}", f.said.kind, f.said.concept, f.said.text)).collect()
    }

    fn new_turn(&self, kind: Kind, tag: Tag, line: String) -> Turn {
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

    fn say(&mut self, text: &str, tag: Tag) {
        self.say_aimed(text, tag, Volume::Say, self.who);
    }

    /// A line of the player to `target` (the resident, or a bystander) at a volume.
    fn say_aimed(&mut self, text: &str, tag: Tag, volume: Volume, target: PersonId) {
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
    fn between(&mut self, text: &str) {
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

    fn wait(&mut self, w: Wait, time_of_day: u64) {
        let (target, text) = match w {
            Wait::Secs(s) => (self.now() + s, format!("wait {}", span_text(s))),
            Wait::NextDay => ((self.now() / GameTime::DAY + 1) * GameTime::DAY + time_of_day, "wait next day".to_string()),
        };
        let (mut others, unprompted) = self.flow(target, false);
        // What the resident said on its own during the wait (a prompt, an afterthought, a leave-taking) is part of the wait.
        others.extend(unprompted.into_iter().map(|a| (a.speaker, a.text)));
        self.restand();
        let mut t = self.new_turn(Kind::Wait, Tag::Plain, text);
        t.others = others;
        self.turns.push(t);
    }
}

pub(crate) fn span_text(s: u64) -> String {
    if s % 86_400 == 0 {
        format!("{}d", s / 86_400)
    } else if s % 3600 == 0 {
        format!("{}h", s / 3600)
    } else if s % 60 == 0 {
        format!("{}m", s / 60)
    } else {
        format!("{s}s")
    }
}

/// A town made ready for a scenario: the resident chosen, the clock at the first line, the edits applied.
pub struct Ready {
    pub town: Town,
    pub who: PersonId,
    pub visitor: PersonId,
    pub notes: Vec<String>,
}

/// Builds the scenario's town and brings it to the hour of the first line (no line is said).
pub fn setup(sc: &Scenario, profile: &str) -> Result<Ready, String> {
    let sel = sc.sel.clone();
    let edits = sc.edits.clone();
    let edit = move |w: &mut world::World| apply_trait_edits(w, &sel, &edits);
    for (k, _) in &sc.edits.traits {
        if !trait_names().contains(k) {
            return Err(format!("scenario {}: unknown trait {k:?}; use {}", sc.name, trait_names().join(", ")));
        }
    }
    let mut town = super::build_town(profile, sc.seed, sc.small, Some(&edit))?;
    let who = pick(&town, &sc.sel).ok_or_else(|| format!("scenario {}: nobody matches {:?} in the town of seed {}", sc.name, sc.sel, sc.seed))?;
    let visitor = PersonId(town.sim.world().people.len() as u32);
    let mut notes = Vec::new();
    // To the hour of the first line, then (with a place) forward until the resident is there.
    let day0 = town.sim.now().0 / GameTime::DAY * GameTime::DAY;
    let mut tally = Tally::default();
    let first = day0 + sc.time;
    while town.sim.now().0 < first {
        let left = first - town.sim.now().0;
        town.advance(left.min(60) as u32, &mut tally).map_err(|e| e.to_string())?;
    }
    if let Some(want) = &sc.place {
        let limit = town.sim.now().0 + 2 * GameTime::DAY;
        while !in_place_kind(&town, who, want) && town.sim.now().0 < limit {
            town.advance(600, &mut tally).map_err(|e| e.to_string())?;
        }
        if !in_place_kind(&town, who, want) {
            notes.push(format!("the resident was not found in a place called {want:?} within two days; spoken to where they stand"));
        }
    }
    town.life.set_lab(true);
    // Overrides that live outside the world: mood, hunger.
    for (k, v) in &sc.edits.mood {
        let mut t = town.sim.tension(who);
        let u = kernel::Unit::from_percent(*v);
        match k.as_str() {
            "anxiety" => t.anxiety = u,
            "irritability" => t.irritability = u,
            "suspicion" => t.suspicion = u,
            _ => return Err(format!("scenario {}: unknown mood {k:?}; use anxiety, irritability or suspicion", sc.name)),
        }
        town.sim.set_tension(who, t);
    }
    for (k, v) in &sc.edits.needs {
        match (k.as_str(), town.life.living_mut()) {
            ("hunger", Some(l)) => l.set_hunger(who, *v),
            ("hunger", None) => notes.push("need hunger ignored: the living world is off".into()),
            _ => return Err(format!("scenario {}: unknown need {k:?}; use hunger", sc.name)),
        }
    }
    Ok(Ready { town, who, visitor, notes })
}

/// Plays a scenario on a profile in a town of its own. Same scenario, same profile, same text.
pub fn play(sc: &Scenario, profile: &str) -> Result<Played, String> {
    let Ready { mut town, who, visitor, notes } = setup(sc, profile)?;
    let names = town.sim.world().people[who.index()].name.clone();
    let trade = town.sim.world().people[who.index()].trade.clone();
    let stand = stand_of(&town, who, visitor);
    let mut by: Vec<(PersonId, i32)> = Vec::new();
    for b in &sc.bystanders {
        let people = &town.sim.world().people;
        let found = match &b.sel {
            Sel::Id(i) => people.iter().find(|p| p.id.0 == *i).map(|p| p.id),
            Sel::Role(r) => people.iter().find(|p| &p.trade == r && p.id != who && !by.iter().any(|(x, _)| *x == p.id)).map(|p| p.id),
        };
        match found {
            Some(id) if id != who && !by.iter().any(|(x, _)| *x == id) => by.push((id, b.at)),
            _ => return Err(format!("scenario {}: nobody matches the bystander {:?} (other than the resident) in the town of seed {}", sc.name, b.sel, sc.seed)),
        }
    }
    let held_seen = by.iter().map(|(b, _)| town.soc.minds.all_held(*b).iter().map(|h| format!("{:?}", h.claim)).collect()).collect();
    let mut lab = Lab { town: &mut town, visitor, who, who_name: names.clone(), stand, turns: Vec::new(), last_reply_at: None, last_closed: false, last_answer_text: None, facts_seen: Vec::new(), by, held_seen, focus: who };
    lab.restand();
    let header = describe(lab.town, who, visitor);
    let facts = super::oracle::Facts::of(lab.town, who, visitor);
    let bystanders: Vec<(String, u32, i32, Vec<String>)> = lab
        .by
        .iter()
        .map(|(b, d)| {
            let p = &lab.town.sim.world().people[b.index()];
            (format!("{} ({})", p.name, p.trade), b.0, *d, describe(lab.town, *b, visitor))
        })
        .collect();
    let by_ids: Vec<PersonId> = lab.by.iter().map(|(b, _)| *b).collect();
    let _ = &lab.who_name;
    for step in &sc.steps {
        match step {
            Step::Say(text, tag) => lab.say(text, *tag),
            Step::Aimed(Aim::Whisper, text) => lab.say_aimed(text, Tag::Plain, Volume::Whisper, who),
            Step::Aimed(Aim::Ask(k), text) => lab.say_aimed(text, Tag::Plain, Volume::Say, by_ids[*k]),
            Step::Aimed(Aim::Between, text) => lab.between(text),
            Step::Wait(w) => lab.wait(*w, sc.time),
        }
    }
    let turns = std::mem::take(&mut lab.turns);
    Ok(Played { scenario: sc.clone(), profile: profile.to_string(), resident: format!("{names} ({trade})"), resident_id: who.0, describe: header, bystanders, facts, notes, turns })
}

/// The resident as the transcript's header describes them, so that answers can be judged against it:
/// who they are, traits, mood, needs, what they carry and what they know of the town.
pub fn describe(town: &Town, who: PersonId, player: PersonId) -> Vec<String> {
    let w = town.sim.world();
    let p = &w.people[who.index()];
    let place = |id: kernel::PlaceId| w.places.iter().find(|x| x.id == id).map_or("?".to_string(), |x| format!("{} ({:?})", x.name, x.kind));
    let mut o = Vec::new();
    let t = &p.temperament;
    let pc = |u: kernel::Unit| u32::from(u.0) * 100 / 65_535;
    o.push(format!("person: {} id {} trade {} age {}", p.name, p.id.0, p.trade, p.age));
    o.push(format!("temperament: openness {} discipline {} sociability {} warmth {} neuroticism {} (percent)", pc(t.openness), pc(t.discipline), pc(t.sociability), pc(t.warmth), pc(t.neuroticism)));
    let ch = p.character.values();
    o.push(format!("character: {}", world::character::NAMES.iter().zip(ch).map(|(n, v)| format!("{n} {v}")).collect::<Vec<_>>().join(", ")));
    let tn = town.sim.tension(who);
    o.push(format!("mood: anxiety {} irritability {} suspicion {} (percent)", pc(tn.anxiety), pc(tn.irritability), pc(tn.suspicion)));
    o.push(format!("home: {}; work: {}", place(p.home), place(p.work)));
    if let Some(l) = town.life.living() {
        o.push(format!("needs: hunger {} (0 fed, 100 starving)", l.hunger(who)));
        let mut held: std::collections::BTreeMap<&'static str, u32> = Default::default();
        for id in l.things.held_by(who) {
            if let Some(th) = l.things.get(id) {
                *held.entry(th.kind.name()).or_default() += u32::from(th.qty);
            }
        }
        let coins = l.ledger.coins(town::ledger::Account::Person(who));
        o.push(format!("carries: {}; coins {coins}", if held.is_empty() { "nothing".to_string() } else { held.iter().map(|(k, n)| format!("{k} x{n}")).collect::<Vec<_>>().join(", ") }));
    }
    let known: Vec<String> = w
        .people
        .iter()
        .filter(|q| q.id != who)
        .filter_map(|q| {
            let r = town.soc.minds.relation(who, q.id);
            (r.familiarity > 0).then(|| format!("{} ({}) familiarity {} liking {} trust {}", q.name, q.trade, r.familiarity, r.liking, r.trust))
        })
        .collect();
    o.push(format!("relations: {} people known{}", known.len(), if known.is_empty() { String::new() } else { format!(": {}", known.iter().take(8).cloned().collect::<Vec<_>>().join("; ")) }));
    let held = town.soc.minds.all_held(who);
    o.push(format!("beliefs: {} held{}", held.len(), if held.is_empty() { String::new() } else { format!(", first {}: {}", held.len().min(8), held.iter().take(8).map(|h| format!("{:?} at {}%", h.claim, u32::from(h.confidence.0) * 100 / 65_535)).collect::<Vec<_>>().join("; ")) }));
    let places: Vec<String> = w.places.iter().map(|x| format!("{} ({:?})", x.name, x.kind)).collect();
    o.push(format!("places in town: {}", places.join(", ")));
    let r = town.soc.minds.relation(who, player);
    o.push(format!("of the player: familiarity {} liking {} trust {}", r.familiarity, r.liking, r.trust));
    o
}
