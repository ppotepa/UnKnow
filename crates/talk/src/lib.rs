//! Moves, levers and the contest (FOUNDATION 3.3): what a move pulls on, how
//! much it weighs against the listener, how the contest ends, and the rules
//! that keep a talk alive. Pure functions of their inputs; chance is passed in.
#![forbid(unsafe_code)]
use kernel::{PersonId, Unit};
use world::{Frame, Relation, Sheet, Skill, Temperament, Tension};
mod mclact;

/// The seven rows of the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Contact,
    Information,
    ThirdParties,
    Exchange,
    Regard,
    Pressure,
    Belonging,
}

/// Everything one person can say or do to another in a talk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Greet,
    TakeLeave,
    Introduce,
    Ask,
    Tell,
    Confirm,
    Deny,
    DontKnow,
    Gossip,
    Warn,
    Vouch,
    Request,
    Offer,
    Accept,
    Refuse,
    Promise,
    Give,
    Thank,
    Praise,
    Tease,
    Insult,
    Apologise,
    Console,
    Insist,
    Threaten,
    Invite,
    AskToJoin,
    Dismiss,
}

impl Act {
    pub const ALL: [Act; 28] = [
        Act::Greet, Act::TakeLeave, Act::Introduce, Act::Ask, Act::Tell, Act::Confirm, Act::Deny,
        Act::DontKnow, Act::Gossip, Act::Warn, Act::Vouch, Act::Request, Act::Offer, Act::Accept,
        Act::Refuse, Act::Promise, Act::Give, Act::Thank, Act::Praise, Act::Tease, Act::Insult,
        Act::Apologise, Act::Console, Act::Insist, Act::Threaten, Act::Invite, Act::AskToJoin,
        Act::Dismiss,
    ];

    /// The menu row the act sits in.
    pub const fn group(self) -> Group {
        use Act::*;
        match self {
            Greet | TakeLeave | Introduce => Group::Contact,
            Ask | Tell | Confirm | Deny | DontKnow => Group::Information,
            Gossip | Warn | Vouch => Group::ThirdParties,
            Request | Offer | Accept | Refuse | Promise | Give | Thank => Group::Exchange,
            Praise | Tease | Insult | Apologise | Console => Group::Regard,
            Insist | Threaten => Group::Pressure,
            Invite | AskToJoin | Dismiss => Group::Belonging,
        }
    }

    /// Lower-case English for a menu.
    pub const fn name(self) -> &'static str {
        use Act::*;
        match self {
            Greet => "greet",
            TakeLeave => "take leave",
            Introduce => "introduce",
            Ask => "ask",
            Tell => "tell",
            Confirm => "confirm",
            Deny => "deny",
            DontKnow => "say you do not know",
            Gossip => "gossip",
            Warn => "warn",
            Vouch => "vouch",
            Request => "request",
            Offer => "offer",
            Accept => "accept",
            Refuse => "refuse",
            Promise => "promise",
            Give => "give",
            Thank => "thank",
            Praise => "praise",
            Tease => "tease",
            Insult => "insult",
            Apologise => "apologise",
            Console => "console",
            Insist => "insist",
            Threaten => "threaten",
            Invite => "invite",
            AskToJoin => "ask to join",
            Dismiss => "dismiss",
        }
    }

    /// The one lever the act pulls by its nature. The only act-to-lever table.
    const fn lever(self) -> Option<Lever> {
        use Act::*;
        match self {
            Greet | TakeLeave | Introduce | DontKnow | Accept | Refuse | Thank | Insult => None,
            Ask | Deny | Request => Some(Lever::Reason),
            Tell | Confirm => Some(Lever::Proof),
            Gossip => Some(Lever::SocialProof),
            Warn | Insist => Some(Lever::Urgency),
            Vouch | Dismiss => Some(Lever::Authority),
            Offer | Promise | Give => Some(Lever::Reciprocity),
            Praise => Some(Lever::Praise),
            Tease | Apologise | Console | Invite => Some(Lever::Liking),
            Threaten => Some(Lever::Pressure),
            AskToJoin => Some(Lever::LocalReference),
        }
    }
}

/// How the act is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Plain,
    Warm,
    Firm,
    Sly,
}

/// What a move leans on to move the listener.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lever {
    Reason,
    Proof,
    Authority,
    Liking,
    Praise,
    Reciprocity,
    Pretext,
    Bait,
    Urgency,
    Pressure,
    SocialProof,
    LocalReference,
}

impl Lever {
    /// The skill the lever draws on.
    pub const fn skill(self) -> Skill {
        use Lever::*;
        match self {
            Reason | Proof | Authority => Skill::Speak,
            Liking | Praise | Reciprocity => Skill::Charm,
            Pretext | Bait => Skill::Guile,
            Urgency | Pressure => Skill::Grit,
            SocialProof | LocalReference => Skill::Lore,
        }
    }

    /// How well the lever suits this listener, 0 to 100.
    fn fit(self, t: &Temperament) -> u32 {
        use Lever::*;
        let pct = |u: Unit| u.0 as u32 * 100 / 65535;
        match self {
            Liking | Praise | Reciprocity => (pct(t.sociability) + pct(t.warmth)) / 2,
            Reason | Proof | Authority => pct(t.discipline),
            Urgency | Pressure => pct(t.neuroticism),
            SocialProof | LocalReference => 100 - pct(t.openness),
            Pretext | Bait => 50,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub actor: PersonId,
    pub target: PersonId,
    pub act: Act,
    pub tone: Tone,
    pub topic: Option<Frame>,
}

/// Maximum number of people in a group conversation.
pub const CIRCLE_MEMBER_LIMIT: usize = 6;
/// Maximum number of recorded moves in one group conversation.
pub const CIRCLE_TURN_LIMIT: usize = 12;

/// Bounded group-conversation state. Membership stays in person-ID order so
/// callers can use it for deterministic iteration and tie breaking.
#[derive(Clone, Default, Debug)]
pub struct Circle {
    members: Vec<PersonId>,
    turns: Vec<Move>,
}

impl Circle {
    /// Starts a circle with two distinct members.
    pub fn new(a: PersonId, b: PersonId) -> Option<Self> {
        if a == b {
            return None;
        }
        let mut members = vec![a, b];
        members.sort_unstable();
        Some(Self { members, turns: Vec::new() })
    }

    /// The current members, ordered by stable person ID.
    pub fn members(&self) -> &[PersonId] {
        &self.members
    }

    /// Adds a distinct member while the six-person limit allows it.
    pub fn join(&mut self, person: PersonId) -> bool {
        match self.members.binary_search(&person) {
            Ok(_) => false,
            Err(_) if self.members.len() < CIRCLE_MEMBER_LIMIT => {
                let at = self.members.binary_search(&person).unwrap_err();
                self.members.insert(at, person);
                true
            }
            Err(_) => false,
        }
    }

    /// Removes a current member. Existing turns remain as conversation history.
    pub fn leave(&mut self, person: PersonId) -> bool {
        let Ok(at) = self.members.binary_search(&person) else {
            return false;
        };
        self.members.remove(at);
        true
    }

    /// Whether a move is valid for this circle and its remaining turn budget.
    /// Ask and Request cannot repeat for the same actor, target, act and topic.
    pub fn admits(&self, mv: &Move) -> bool {
        if self.turns.len() >= CIRCLE_TURN_LIMIT
            || mv.actor == mv.target
            || self.members.binary_search(&mv.actor).is_err()
            || self.members.binary_search(&mv.target).is_err()
        {
            return false;
        }
        !matches!(mv.act, Act::Ask | Act::Request)
            || !self.turns.iter().any(|old| {
                old.actor == mv.actor
                    && old.target == mv.target
                    && old.act == mv.act
                    && old.topic == mv.topic
            })
    }

    /// Records a move if admitted; returns whether it was recorded.
    pub fn note(&mut self, mv: Move) -> bool {
        if !self.admits(&mv) {
            return false;
        }
        self.turns.push(mv);
        true
    }

    /// The ordered group-conversation transcript.
    pub fn turns(&self) -> &[Move] {
        &self.turns
    }

    /// Hashes membership and turns in their stable order.
    pub fn hash_into(&self, h: &mut kernel::Hash64) {
        h.u32(self.members.len() as u32);
        for person in &self.members {
            h.u32(person.0);
        }
        h.u32(self.turns.len() as u32);
        for mv in &self.turns {
            h.u32(mv.actor.0)
                .u32(mv.target.0)
                .u8(mv.act as u8)
                .u8(mv.tone as u8)
                .u8(mv.topic.is_some() as u8);
            if let Some(topic) = mv.topic {
                topic.hash_into(h);
            }
        }
    }
}

/// What a move is made of: levers, how concrete it is, whether it is true, who hears.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reading {
    pub levers: [Option<Lever>; 2],
    pub specificity: u8,
    pub honest: bool,
    pub heard_by: u8,
}

/// Step 1. `known_false`: the engine knows the topic is untrue. `audience`: other people in earshot.
pub fn read(mv: &Move, known_false: bool, audience: u8) -> Reading {
    let by_tone = match mv.tone {
        Tone::Plain => None,
        Tone::Warm => Some(Lever::Liking),
        Tone::Firm => Some(Lever::Pressure),
        Tone::Sly => Some(Lever::Pretext),
    };
    let levers = match mv.act.lever() {
        Some(l) if by_tone == Some(l) => [Some(l), None],
        Some(l) => [Some(l), by_tone],
        None => [by_tone, None],
    };
    Reading {
        levers,
        specificity: mv.topic.map_or(0, |c| c.specificity()),
        honest: !known_false,
        heard_by: audience,
    }
}

/// The listener's side of the contest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Standing {
    /// How the listener stands toward the speaker.
    pub relation: Relation,
    pub tension: Tension,
    pub temperament: Temperament,
    /// The level of the locality's mood.
    pub mood: Unit,
    /// Times the speaker already pushed this topic in this talk.
    pub pushed: u8,
    /// The topic contradicts something the listener believes.
    pub contradicts: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Weight {
    pub power: u16,
    pub resistance: u16,
}

/// A fraction scaled to `0..=max`.
fn scaled(u: Unit, max: u32) -> u32 {
    u.0 as u32 * max / 65535
}

/// Steps 2 and 3: what the move weighs, and what it weighs against.
pub fn weigh(mv: &Move, reading: &Reading, speaker: &Sheet, speaker_tension: Tension, listener: &Sheet, standing: &Standing) -> Weight {
    let eff = |s: Skill| speaker.effective(s, speaker_tension) as u32;
    let read_skill = eff(Skill::Read);
    let pulled = reading.levers.iter().flatten().count() as u32;

    // Power: skill per lever (Guile for a lie), specificity, and fit scaled by Read.
    // A second lever, the tone's, adds a third of what the first does.
    let mut power = 0;
    for (i, lever) in reading.levers.iter().flatten().enumerate() {
        let skill = if reading.honest { eff(lever.skill()) } else { eff(Skill::Guile) };
        power += (skill + lever.fit(&standing.temperament) * (20 + read_skill) / 200) / (1 + 2 * i as u32);
    }
    if !reading.honest && pulled == 0 {
        power += eff(Skill::Guile);
    }
    let per_point = if reading.honest { 6 + eff(Skill::Speak) / 8 } else { 4 };
    power += reading.specificity as u32 * per_point;

    // Resistance: distance, distrust, suspicion, tension, mood, pushing, contradiction.
    let mut resistance = 10 + scaled(standing.relation.distance(), 50);
    resistance += (-(standing.relation.trust as i32)).max(0) as u32 * 40 / 100;
    resistance += scaled(standing.tension.suspicion, 40) + scaled(standing.tension.level(), 30);
    resistance += scaled(standing.mood, 30) + standing.pushed as u32 * 15;
    if standing.contradicts {
        resistance += 25;
    }
    let grit = listener.effective(Skill::Grit, standing.tension) as u32;
    for lever in reading.levers.iter().flatten() {
        if matches!(lever, Lever::Urgency | Lever::Pressure) {
            resistance += grit * 6 / 10;
        }
    }
    if mv.act.group() == Group::Pressure || mv.act == Act::Insult {
        resistance += reading.heard_by as u32 * 8;
    }
    Weight { power: power.min(65535) as u16, resistance: resistance.min(65535) as u16 }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Yields,
    Partly,
    Holds,
    Hardens,
}

/// The margin is `power - resistance`, shifted by chance (at most a fifth of
/// the total) and a little by fortune. Clearly positive yields, slightly
/// positive partly, slightly negative holds, clearly negative hardens.
pub fn contest(weight: Weight, chance: u16, fortune: u8) -> Outcome {
    let total = weight.power as i64 + weight.resistance as i64;
    let shift = (chance as i64 - 32768) * total / 5 / 32768;
    let tilt = (fortune.clamp(1, 10) as i64 - 5) * total / 100;
    let margin = weight.power as i64 - weight.resistance as i64 + shift + tilt;
    let clear = total / 10;
    if margin > clear {
        Outcome::Yields
    } else if margin >= 0 {
        Outcome::Partly
    } else if margin >= -clear {
        Outcome::Holds
    } else {
        Outcome::Hardens
    }
}

/// How one conversation stands: what was asked, pushed, and whether it can go on.
#[derive(Clone, Default, Debug)]
pub struct Talk {
    exchanges: u8,
    unchanged: u8,
    left: bool,
    recent: [Option<Outcome>; 2],
    asked: Vec<(Act, Option<Frame>)>,
    topics: Vec<Option<Frame>>,
}

impl Talk {
    pub fn new() -> Talk { Talk::default() }

    /// Every part of the conversation that can affect a later move.
    pub fn hash_into(&self, h: &mut kernel::Hash64) {
        h.u8(self.exchanges).u8(self.unchanged).u8(self.left as u8);
        for recent in self.recent { h.u8(recent.map_or(u8::MAX, |v| v as u8)); }
        h.u32(self.asked.len() as u32);
        for (act, topic) in &self.asked {
            h.u8(*act as u8).u8(topic.is_some() as u8);
            if let Some(f) = topic { f.hash_into(h); }
        }
        h.u32(self.topics.len() as u32);
        for topic in &self.topics {
            h.u8(topic.is_some() as u8);
            if let Some(f) = topic { f.hash_into(h); }
        }
    }

    /// False for a move the rules forbid: the same Ask or Request with the same topic a second time, or any move once the talk is over.
    pub fn admits(&self, mv: &Move) -> bool {
        let repeat = matches!(mv.act, Act::Ask | Act::Request) && self.asked.contains(&(mv.act, mv.topic));
        !self.over() && !repeat
    }

    /// Records one exchange. `changed`: the engine could name something that changed.
    pub fn note(&mut self, mv: &Move, outcome: Outcome, changed: bool) {
        self.exchanges = self.exchanges.saturating_add(1);
        self.unchanged = if changed { 0 } else { self.unchanged + 1 };
        self.left |= matches!(mv.act, Act::TakeLeave | Act::Dismiss);
        self.recent = [self.recent[1], Some(outcome)];
        self.topics.push(mv.topic);
        if matches!(mv.act, Act::Ask | Act::Request) {
            self.asked.push((mv.act, mv.topic));
        }
    }

    pub fn exchanges(&self) -> u8 { self.exchanges }

    /// How often this topic was pushed so far, for `Standing::pushed`.
    pub fn pushed(&self, topic: Option<Frame>) -> u8 {
        self.topics.iter().filter(|t| **t == topic).count() as u8
    }

    /// True when the last two exchanges ended Holds or Hardens: the wall the player must be shown.
    pub fn wall(&self) -> bool {
        self.recent.iter().all(|o| matches!(o, Some(Outcome::Holds | Outcome::Hardens)))
    }

    /// True after TakeLeave or Dismiss, after two exchanges in a row that changed nothing, or after six exchanges.
    pub fn over(&self) -> bool {
        self.left || self.unchanged >= 2 || self.exchanges >= 6
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PlaceId;

    fn temper(v: u16) -> Temperament {
        Temperament { openness: Unit(v), discipline: Unit(v), sociability: Unit(v), warmth: Unit(v), neuroticism: Unit(v) }
    }

    fn sheet() -> Sheet { Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Guile]) }

    fn standing() -> Standing {
        Standing { relation: Relation::STRANGER, tension: Tension::ZERO, temperament: temper(32768), mood: Unit::ZERO, pushed: 0, contradicts: false }
    }

    fn mv(act: Act, tone: Tone, topic: Option<Frame>) -> Move {
        Move { actor: PersonId(1), target: PersonId(2), act, tone, topic }
    }

    fn claim() -> Frame { world::social::incident(1, PlaceId(0), 3) }

    fn power_of(m: &Move, honest: bool, s: &Sheet, st: &Standing) -> u16 {
        weigh(m, &read(m, !honest, 0), s, Tension::ZERO, &sheet(), st).power
    }

    fn resistance_of(st: &Standing) -> u16 {
        let m = mv(Act::Tell, Tone::Plain, Some(claim()));
        weigh(&m, &read(&m, false, 0), &sheet(), Tension::ZERO, &sheet(), st).resistance
    }

    #[test]
    fn the_menu_is_whole() {
        for (i, a) in Act::ALL.iter().enumerate() {
            assert!(!a.name().is_empty());
            assert!(Act::ALL[i + 1..].iter().all(|b| b != a && b.name() != a.name()));
        }
        for g in [Group::Contact, Group::Information, Group::ThirdParties, Group::Exchange, Group::Regard, Group::Pressure, Group::Belonging] {
            assert!(Act::ALL.iter().filter(|a| a.group() == g).count() >= 2);
        }
    }

    #[test]
    fn skill_topic_and_fit_raise_power() {
        let m = mv(Act::Tell, Tone::Plain, Some(claim()));
        let (weak, mut strong) = (sheet(), sheet());
        strong.skills[Skill::Speak as usize] += 20;
        assert!(power_of(&m, true, &strong, &standing()) > power_of(&m, true, &weak, &standing()));
        let bare = mv(Act::Tell, Tone::Plain, None);
        assert!(power_of(&m, true, &weak, &standing()) > power_of(&bare, true, &weak, &standing()));
        let fitting = Standing { temperament: temper(65535), ..standing() };
        let unfitting = Standing { temperament: temper(0), ..standing() };
        assert!(power_of(&m, true, &weak, &fitting) > power_of(&m, true, &weak, &unfitting));
    }

    #[test]
    fn a_rattled_speaker_is_weaker() {
        let m = mv(Act::Tell, Tone::Plain, Some(claim()));
        let r = read(&m, false, 0);
        let u = Unit(50000);
        let rattled = Tension { anxiety: u, irritability: u, suspicion: u };
        let calm = weigh(&m, &r, &sheet(), Tension::ZERO, &sheet(), &standing());
        assert!(weigh(&m, &r, &sheet(), rattled, &sheet(), &standing()).power < calm.power);
    }

    #[test]
    fn each_of_these_raises_resistance() {
        let friend = Relation { familiarity: 80, liking: 60, trust: 0 };
        let base = Standing { relation: friend, ..standing() };
        let r0 = resistance_of(&base);
        let high = Unit(50000);
        let more = [
            Standing { relation: Relation::STRANGER, ..base },
            Standing { relation: Relation { trust: -50, ..friend }, ..base },
            Standing { tension: Tension { suspicion: high, ..Tension::ZERO }, ..base },
            Standing { mood: high, ..base },
            Standing { pushed: 1, ..base },
            Standing { contradicts: true, ..base },
        ];
        for st in more {
            assert!(resistance_of(&st) > r0, "{st:?}");
        }
    }

    #[test]
    fn a_lie_follows_guile() {
        let m = mv(Act::Tell, Tone::Plain, Some(claim()));
        let base = sheet();
        let (mut guileful, mut eloquent) = (base, base);
        guileful.skills[Skill::Guile as usize] += 20;
        eloquent.skills[Skill::Speak as usize] += 20;
        let p = power_of(&m, false, &base, &standing());
        assert!(power_of(&m, false, &guileful, &standing()) > p);
        assert_eq!(power_of(&m, false, &eloquent, &standing()), p);
    }

    #[test]
    fn the_contest_has_three_regimes() {
        for chance in [0, 32768, 65535] {
            assert_eq!(contest(Weight { power: 900, resistance: 100 }, chance, 5), Outcome::Yields);
            assert_eq!(contest(Weight { power: 100, resistance: 900 }, chance, 5), Outcome::Hardens);
        }
        let even = Weight { power: 500, resistance: 500 };
        assert_ne!(contest(even, 0, 5), contest(even, 65535, 5));
    }

    #[test]
    fn a_talk_ends_and_remembers() {
        let ask = mv(Act::Ask, Tone::Plain, Some(claim()));
        let tell = mv(Act::Tell, Tone::Plain, None);
        let mut t = Talk::new();
        assert!(t.admits(&ask));
        t.note(&ask, Outcome::Holds, true);
        assert!(!t.admits(&ask) && t.pushed(Some(claim())) == 1 && !t.wall());
        t.note(&tell, Outcome::Hardens, true);
        assert!(t.wall());
        t.note(&tell, Outcome::Yields, true);
        assert!(!t.wall() && !t.over());
        for _ in 0..2 {
            t.note(&tell, Outcome::Yields, true);
        }
        assert!(!t.over());
        t.note(&tell, Outcome::Yields, true);
        assert!(t.over() && !t.admits(&tell) && t.exchanges() == 6);

        let mut t = Talk::new();
        t.note(&tell, Outcome::Partly, false);
        assert!(!t.over());
        t.note(&tell, Outcome::Partly, false);
        assert!(t.over());

        let mut t = Talk::new();
        t.note(&mv(Act::TakeLeave, Tone::Plain, None), Outcome::Yields, true);
        assert!(t.over());
    }

    #[test]
    fn a_circle_orders_members_and_bounds_membership() {
        assert!(Circle::new(PersonId(4), PersonId(4)).is_none());
        let mut c = Circle::new(PersonId(4), PersonId(1)).unwrap();
        assert_eq!(c.members(), &[PersonId(1), PersonId(4)]);
        assert!(!c.join(PersonId(1)));
        for id in [2, 3, 5, 6] {
            assert!(c.join(PersonId(id)));
        }
        assert_eq!(c.members(), &[PersonId(1), PersonId(2), PersonId(3), PersonId(4), PersonId(5), PersonId(6)]);
        assert!(!c.join(PersonId(7)));
        assert!(c.leave(PersonId(3)));
        assert!(!c.leave(PersonId(3)));
        assert_eq!(c.members(), &[PersonId(1), PersonId(2), PersonId(4), PersonId(5), PersonId(6)]);
    }

    #[test]
    fn circle_repetition_is_scoped_to_actor_target_act_and_topic() {
        let mut c = Circle::new(PersonId(1), PersonId(2)).unwrap();
        assert!(c.join(PersonId(3)));
        let topic = Some(claim());
        let first = Move { actor: PersonId(1), target: PersonId(2), act: Act::Ask, tone: Tone::Plain, topic };
        assert!(c.note(first));
        assert!(!c.admits(&first));
        assert!(c.admits(&Move { target: PersonId(3), ..first }));
        assert!(c.admits(&Move { actor: PersonId(3), ..first }));
        assert!(c.admits(&Move { act: Act::Request, ..first }));
        assert!(c.admits(&Move { topic: None, ..first }));
        assert!(c.admits(&Move { act: Act::Tell, ..first }));
        assert!(!c.admits(&Move { target: PersonId(8), ..first }));
        assert!(!c.admits(&Move { actor: PersonId(2), target: PersonId(2), ..first }));
        assert!(c.leave(PersonId(2)));
        assert!(!c.admits(&first));
    }

    #[test]
    fn a_circle_stops_at_twelve_turns_and_hashes_its_state() {
        fn digest(c: &Circle) -> u64 {
            let mut h = kernel::Hash64::new();
            c.hash_into(&mut h);
            h.finish()
        }

        let mut c = Circle::new(PersonId(9), PersonId(1)).unwrap();
        let reverse = Circle::new(PersonId(1), PersonId(9)).unwrap();
        assert_eq!(digest(&c), digest(&reverse));
        for _ in 0..CIRCLE_TURN_LIMIT {
            assert!(c.note(Move { actor: PersonId(1), target: PersonId(9), act: Act::Tell, tone: Tone::Plain, topic: None }));
        }
        assert_eq!(c.turns().len(), CIRCLE_TURN_LIMIT);
        assert!(!c.admits(&Move { actor: PersonId(1), target: PersonId(9), act: Act::Tell, tone: Tone::Plain, topic: None }));
        assert_ne!(digest(&c), digest(&reverse));
    }
}
