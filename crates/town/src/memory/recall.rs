//! Recalling: a cue, what it admits, how a record fades, and how sure the recall is.

use super::*;

/// The first other person a message names, in a node or as its speaker or addressee; `u32::MAX` when there is none.
pub(super) fn other_of(m: &Message, who: u32) -> u32 {
    let person = |e: &Ent| match e {
        Ent::Person(p) if *p != who => Some(*p),
        _ => None,
    };
    m.nodes.iter().find_map(|n| match n {
        Node::En(e) => person(e),
        _ => None,
    }).or_else(|| person(&m.speaker)).or_else(|| person(&m.addressee)).unwrap_or(u32::MAX)
}

/// A message said as a habit: the same event with the aspect `Habit` and no day of its own.
pub(super) fn habit_of(m: &Message) -> Option<Message> {
    let mut msg = m.clone();
    let Some(Node::Ev { roles, attrs, .. }) = msg.nodes.first_mut() else { return None };
    roles.retain(|(r, _)| *r != Role::Time);
    attrs.aspect = Some(Aspect::Habit);
    let msg = msg.canonical();
    msg.validate().ok()?;
    (Message::parse(&msg.spell()).ok()? == msg).then_some(msg)
}

/// What a question asks of a memory (docs/lingua.md 18.4). Hard cues drop a record; each soft cue a record misses
/// moves it four steps away (at most twelve).
#[derive(Clone, Default, Debug)]
pub struct Cue {
    /// Prefer this fingerprint only among otherwise equally strong matches.
    pub preferred: Option<u64>,
    /// An explicit number of goods or coins constrains a daily trade total.
    pub quantity: Option<u16>,
    pub coins: Option<u32>,
    /// The kinds of record to look in; empty is any kind.
    pub kinds: Vec<Kind>,
    /// The legend name the record's message must have as its event. For a `Move` record, whose message is the line
    /// that was said, `Ask` means a question, `Tell` a statement and `Say` any line.
    pub verb: Option<&'static str>,
    /// A person the record's message must name (in any role, or as its speaker or addressee).
    pub other: Option<PersonId>,
    /// A talk by this holder to this interlocutor. A person in Topic cannot qualify.
    pub talk_pair: Option<(PersonId, PersonId)>,
    /// Concept names the record's message should hold (soft).
    pub mentions: Vec<&'static str>,
    /// The record's place should be one of these (soft); empty is any.
    pub places: Vec<PlaceId>,
    /// The inclusive range of days the record must lie in (hard).
    pub days: Option<(u32, u32)>,
    /// The part of the day the record should overlap (soft).
    pub minutes: Option<(u16, u16)>,
    /// Only records that began before this moment (hard).
    pub before: Option<When>,
    /// How the record must be known (hard): for example `Did` for what the holder did.
    pub ev: Option<Ev>,
}

/// What a recall found: the best record, how sure the holder is, and how many records passed the hard cues.
#[derive(Clone, Debug)]
pub struct Recalled {
    pub mem: Option<Mem>,
    pub confidence: u8,
    pub found: u16,
    /// How many soft cues the best record misses (0 when it met them all).
    pub miss: u8,
}

/// The weights of a match by its distance (docs/lingua.md 18.4).
pub(super) const WEIGHT: [u64; 13] = [1892, 1833, 1669, 1428, 1147, 866, 614, 409, 256, 150, 83, 43, 21];

/// The decay table: minutes of age and the strength left (Q8).
pub(super) const DECAY_AT: [u64; 11] = [0, 60, 120, 180, 360, 720, 1440, 2880, 4320, 8640, 12960];

pub(super) const DECAY_TO: [u64; 11] = [256, 252, 249, 246, 236, 217, 183, 131, 94, 35, 13];

/// Where the decay falls to nothing, in minutes (432 hours).
pub(super) const DECAY_END: u64 = 25920;

/// The strength left (Q8, 256 is all) of a memory `age` minutes old, for one who keeps `keep` percent of the normal time.
pub fn decay(age: u64, keep: u64) -> u64 {
    let t = age * 100 / keep.max(1);
    let last = DECAY_AT.len() - 1;
    if t >= DECAY_END {
        return 0;
    }
    if t >= DECAY_AT[last] {
        return DECAY_TO[last] * (DECAY_END - t) / (DECAY_END - DECAY_AT[last]);
    }
    let i = DECAY_AT.iter().rposition(|a| *a <= t).unwrap_or(0);
    let (t0, t1, d0, d1) = (DECAY_AT[i], DECAY_AT[i + 1], DECAY_TO[i], DECAY_TO[i + 1]);
    d0 - (d0 - d1) * (t - t0) / (t1 - t0)
}

pub(super) fn root(m: &Message) -> Option<(lingua::mcl::Concept, &Vec<(Role, lingua::mcl::NodeId)>)> {
    match m.nodes.first() {
        Some(Node::Ev { concept, roles, .. }) => Some((*concept, roles)),
        _ => None,
    }
}

/// The verbs of `Memory::note_work`.
pub(crate) const WORK: [&str; 3] = ["Make", "Cut", "Eat"];

/// Whether a record is of the holder's own work or meal.
pub(crate) fn own_work(m: &Mem) -> bool {
    m.kind == Kind::Deed && m.ev == Ev::Did
        && root(&m.msg).is_some_and(|(verb, _)| WORK.contains(&lingua::mcl::legend::name_of(verb)))
}

/// The verb and the kind of thing of a record of own work; none for any other record.
pub(crate) fn work_of(m: &Mem) -> Option<(&'static str, world::things::Kind)> {
    if !own_work(m) {
        return None;
    }
    let (verb, roles) = root(&m.msg)?;
    let (_, theme) = roles.iter().find(|(role, _)| *role == Role::Theme)?;
    let Node::En(Ent::Desc { concept, .. }) = m.msg.nodes.get(usize::from(theme.0))? else { return None };
    let kind = crate::reply::GOODS.into_iter().find(|&k| crate::reply::concept_of(k).is_some_and(|c| c.mcl() == *concept))?;
    Some((lingua::mcl::legend::name_of(verb), kind))
}

/// Whether a message names a person, in a node or as its speaker or addressee.
pub(super) fn names_person(m: &Message, id: u32) -> bool {
    m.speaker == Ent::Person(id) || m.addressee == Ent::Person(id) || m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(p)) if *p == id))
}

/// Whether a message holds a description of a concept.
pub(super) fn holds_concept(m: &Message, c: lingua::mcl::Concept) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if *concept == c))
}

/// The place a message puts its event in.
pub fn place_of(m: &Message) -> Option<u32> {
    let (_, roles) = root(m)?;
    roles.iter().find(|(r, _)| *r == Role::Place).and_then(|(_, id)| match m.nodes.get(id.0 as usize) {
        Some(Node::En(Ent::Place(l))) => Some(*l),
        _ => None,
    })
}

impl Cue {
    /// The first failed hard cue, in the same order used for weighted and exact recall.
    pub(super) fn exclusion(&self, m: &Mem) -> Option<&'static str> {
        if !self.kinds.is_empty() && !self.kinds.contains(&m.kind) {
            return Some("kind");
        }
        if self.ev.is_some_and(|e| e != m.ev) {
            return Some("source-kind");
        }
        if self.quantity.is_some() || self.coins.is_some() {
            let (quantity, coins) = amounts(&m.msg);
            if m.kind != Kind::Trade || self.quantity.is_some_and(|n| n != quantity)
                || self.coins.is_some_and(|n| n != coins) {
                return Some("amount");
            }
        }
        if self.days.is_some_and(|(lo, hi)| m.day < lo || m.day > hi) {
            return Some("day");
        }
        if self.before.is_some_and(|b| (m.day, m.first) >= (b.day, b.minute)) {
            return Some("before");
        }
        if let Some(who) = self.other {
            if !names_person(&m.msg, who.0) {
                return Some("other");
            }
        }
        if let Some((holder, other)) = self.talk_pair {
            let Some((verb, roles)) = root(&m.msg) else { return Some("talk-root") };
            let has = |role, who: PersonId| roles.iter().any(|(r, id)| *r == role &&
                matches!(m.msg.nodes.get(id.0 as usize), Some(Node::En(Ent::Person(p))) if *p == who.0));
            if m.kind != Kind::Talk || lingua::mcl::legend::name_of(verb) != "Talk"
                || !has(Role::Agent, holder) || !has(Role::Recipient, other) {
                return Some("talk-pair");
            }
        }
        if let Some(verb) = self.verb {
            let is_line = m.kind == Kind::Move;
            let ok = if is_line {
                use lingua::mcl::Act;
                match verb {
                    // A request is something asked too: "What did I ask you?" after "Can I buy some bread?".
                    "Ask" => matches!(m.msg.act, Act::AskIf | Act::AskWh | Act::Request),
                    "Tell" => m.msg.act == Act::Assert,
                    _ => true,
                }
            } else {
                root(&m.msg).is_some_and(|(c, _)| lingua::mcl::legend::name_of(c) == verb)
            };
            if !ok {
                return Some("verb");
            }
        }
        None
    }

    /// How many soft cues a record misses.
    pub fn misses(&self, m: &Mem) -> u8 {
        let mut n = 0;
        if !self.mentions.is_empty() {
            let all = self.mentions.iter().all(|name| lingua::mcl::legend::concept(name).is_some_and(|c| holds_concept(&m.msg, c)));
            n += u8::from(!all);
        }
        if !self.places.is_empty() {
            let at = place_of(&m.msg);
            n += u8::from(!at.is_some_and(|l| self.places.iter().any(|p| p.0 == l)));
        }
        if let Some((lo, hi)) = self.minutes {
            n += u8::from(m.first > hi || m.last < lo);
        }
        n
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecallScore {
    pub age: u64,
    pub decay_q8: u64,
    pub eff: u64,
    pub miss: u8,
    pub weight_q8: u64,
    pub w: u64,
}

impl Memory {
    /// What `who` recalls of a cue at `now`: every record that passes the hard cues weighs its strength (from the
    /// holder's vividness, decayed by age at the holder's `keep`) by how far it is from the soft cues, against a fixed
    /// weight for "nothing comes to mind". Ties favour a specified exchange, then the lower fingerprint.
    pub fn recall(&self, who: PersonId, cue: &Cue, now: When, p: &Profile) -> Recalled {
        self.recall_observed(who, cue, now, p, |_, _| {})
    }

    pub(crate) fn recall_observed(
        &self, who: PersonId, cue: &Cue, now: When, p: &Profile,
        mut observe: impl FnMut(&Mem, Result<RecallScore, &'static str>),
    ) -> Recalled {
        let none = Recalled { mem: None, confidence: 0, found: 0, miss: 0 };
        let Some(mine) = self.by.get(&who.0) else { return none };
        let at = |day: u32, minute: u16| u64::from(day) * 1440 + u64::from(minute);
        let (mut sum, mut found) = (0u64, 0u16);
        let mut best: Option<(u64, u8, &Mem)> = None;
        for m in mine.values() {
            if let Some(why) = cue.exclusion(m) {
                observe(m, Err(why));
                continue;
            }
            found = found.saturating_add(1);
            let miss = cue.misses(m);
            let age = at(now.day, now.minute).saturating_sub(at(m.day, m.last));
            let decay_q8 = decay(age, u64::from(p.keep[m.kind as usize]));
            let eff = u64::from(m.strength) * decay_q8 >> 8;
            let w = eff * WEIGHT[usize::from(miss) * 4] >> 8;
            observe(m, Ok(RecallScore { age, decay_q8, eff, miss, weight_q8: WEIGHT[usize::from(miss) * 4], w }));
            sum += w;
            if best.is_none_or(|b| w > b.0 || (w == b.0 && cue.preferred == Some(m.fp))) {
                best = Some((w, miss, m));
            }
        }
        let Some((_, miss, m)) = best else { return none };
        let prior = 25600 / (256 + sum);
        let confidence = ((100 - prior) * (50 + u64::from(m.clarity.min(100)) / 2) / 100) as u8;
        Recalled { mem: Some(m.clone()), confidence, found, miss }
    }
}

/// The wording of a confidence (docs/lingua.md 18.4): 60 and over sure, 30 to 59 I think, 10 to 29 not sure.
pub fn recall_word(confidence: u8, found: u16) -> lingua::response::Recall {
    use lingua::response::Recall;
    match confidence {
        _ if found == 0 => Recall::Nothing,
        60.. => Recall::Sure,
        30..=59 => Recall::Think,
        10..=29 => Recall::Unsure,
        _ => Recall::Nothing,
    }
}

#[cfg(test)]
mod trace_checks {
    use super::*;
    #[test]
    fn recall_trace_reasons() {
        let (holder, speaker, other) = (PersonId(2), PersonId(7), PersonId(8));
        let p = Profile::plain();
        let m = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread").unwrap();
        let mut memory = Memory::new();
        let older = heard(holder, speaker, &m, 100, When { day: 1, minute: 470 }, &p).unwrap();
        let correct = older.fp;
        memory.note(holder, older);
        memory.note(holder, heard(holder, other, &m, 100, When { day: 1, minute: 570 }, &p).unwrap());
        let cue = Cue { kinds: vec![Kind::Move], verb: Some("Tell"), other: Some(speaker), ev: Some(Ev::Heard), ..Default::default() };
        let now = When { day: 1, minute: 600 };
        let before = memory.recall(holder, &cue, now, &p);
        let mut reasons = Vec::new();
        let after = memory.recall_observed(holder, &cue, now, &p, |_, outcome| reasons.push(outcome));
        assert_eq!(before.mem, after.mem);
        assert_eq!(before.confidence, after.confidence);
        assert_eq!(after.mem.unwrap().fp, correct);
        assert_eq!((after.found, after.confidence), (1, 79));
        assert!(reasons.contains(&Err("other")));
        assert!(reasons.contains(&Ok(RecallScore { age: 130, decay_q8: 249, eff: 124, miss: 0, weight_q8: 1892, w: 916 })));
    }
}
