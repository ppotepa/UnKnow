//! Questions about the one asked, answered from what the world models of them (docs/lingua.md
//! 13.6): their trade, where they live, sleep and work, and whether they have children. The world models a
//! person's name, trade, age, home, workplace, daily routine, temperament and tension, and (`world::Bio`) their
//! kin in the household, the years since they came to the town and one or two things they like. A world with no
//! bios (a test town) holds none of that, and its people refuse ("I won't say.": the realizer has no "I would
//! rather not say.", and a bare refusal reads "No."). The years are said as "I have been here for 12 years.". Kin are said
//! by their sex (wife, brother), and "Are you a man?" is answered by the speaker's own.
//!
//! 5L3b: the reader now reads "What are you doing?", "What do you like?", "Do you have a family?" and "How long
//! have you lived here?". What are you doing is the routine's activity now (`world::Person::slot_at`), told
//! with the progressive ("I am going to work." away from the place of work, "I am working at X." there); likes,
//! kin and the years in the town come from the bio. "How are you?" is
//! answered by `reply.rs` (`how_i_am`), from hunger, rest and tension.
use kernel::{GameTime, PersonId};
use super::me::{draw, Me};
use super::selfmodel;
use super::Said;
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Quality, Register};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};
use world::{Activity, Kin, Liking};

use crate::speech::Ground;

/// The one asked and the register of the answer.
pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
}

/// A personal question about kin.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Household {
    Spouse,
    Children,
    Family,
}

/// What a question wants to know of the one asked.
enum Want {
    /// "What do you do?": the trade, or the workplace when the trade has no word.
    Trade,
    /// "What do you usually do?", "What do you do every day?": the routine of the day (with `peel`).
    Routine,
    /// "Where do you live?", "Where is your home?": the home.
    Home,
    /// "Where do you sleep?": the home, where one sleeps.
    Sleep,
    /// "Where do you work?": the workplace.
    Workplace,
    /// "What are you doing?": the activity of the routine now.
    Doing,
    /// "What do you like?", "Do you like bread?": likes, which the world does not model.
    Likes(Option<Concept>),
    /// "Do you like her?" of one named only by a trade.
    LikesOne(Concept),
    /// "How long have you lived here?": the arrival, which the world does not model.
    Years,
    /// "How long have you worked here?": every year since the arrival was a working one.
    YearsWorked,
    /// "Are you a smith?": whether the trade is that one.
    IsTrade(Concept),
    /// "Are you a person?"
    IsPerson,
    /// "Are you a man?", "Are you a woman?": whether that is the speaker's sex.
    IsSex(Concept),
    /// "Do you work here?": the workplace.
    WorksHere,
    /// "Are you old?", "Are you young?": the age the world holds.
    Age(Option<Quality>),
    OtherAge,
    /// "Where are you from?": the world holds no birthplace.
    Origin,
    /// "Do you have a family?", "Do you have a child?" (true when a child is what is asked): the kin of the person.
    Family(bool),
    /// "Are you hungry?", "Are you sad?", "Are you well?": a state read from the needs, the mood and the health.
    Feel(Feel),
    /// "Why are you sad?": the state, and what lies under it.
    Why(Feel),
}

/// The states of the one asked that a question names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Feel {
    Hungry,
    /// "Do you want to eat?": the same hunger, asked as a want.
    WantsFood,
    /// "Do you need food?"
    NeedsFood,
    Tired,
    Sad,
    Angry,
    Happy,
    Afraid,
    Ill,
    Hurt,
    Well,
    Busy,
    /// "Did you sleep well?"
    SleptWell,
}

fn feel_of(q: Quality) -> Option<Feel> {
    Some(match q {
        Quality::Hungry => Feel::Hungry,
        Quality::Tired => Feel::Tired,
        Quality::Sad => Feel::Sad,
        Quality::Angry => Feel::Angry,
        Quality::Happy => Feel::Happy,
        Quality::Afraid => Feel::Afraid,
        Quality::Ill => Feel::Ill,
        Quality::Hurt => Feel::Hurt,
        Quality::Well | Quality::Good | Quality::Fine => Feel::Well,
        Quality::Busy => Feel::Busy,
        _ => return None,
    })
}

fn thing_is(a: &Arg, concepts: &[Concept]) -> bool {
    matches!(a, Arg::Thing { concept, .. } if concepts.contains(concept))
}

/// Whether the message of the reading puts an event where the thing liked would be.
/// Whether the line is of a thing it does not name ("What do you think of that?"), whatever was put for it since.
fn of_no_thing(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{Ent, Node, Role};
    matches!(m.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter()
        .any(|(r, id)| matches!(r, Role::Theme | Role::Patient) && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Unknown))))
}

fn likes_a_doing(c: &Content) -> bool {
    use lingua::mcl::{Node, Role};
    c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(|m| match m.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter()
            .any(|(r, id)| *r == Role::Topic && matches!(m.nodes.get(usize::from(id.0)), Some(Node::Ev { .. }))),
        _ => false,
    })
}

fn want(act: Act, c: &Content) -> Option<Want> {
    if c.neg {
        return None;
    }
    // An event with no concept of its own stands as "do": it is not the question of what one does.
    if c.pred == Concept::Do && c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(|m|
        matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. }) if lingua::concepts::from_mcl(*concept).is_none())) {
        return None;
    }
    match (act, c.pred) {
        // "What is your job?", "What's your work?": the same as "What do you do?".
        (Act::AskWh(Wh::What), Concept::Be) if c.thing == Arg::Asked && c.owner == Arg::Addressee && thing_is(&c.agent, &[Concept::Job, Concept::Work]) => Some(Want::Trade),
        // "What are you?"
        (Act::AskWh(Wh::What), Concept::Be) if c.thing == Arg::Asked && c.agent == Arg::Addressee && c.quality.is_none() => Some(Want::Trade),
        // "Are you a smith?", "Are you a person?", "Are you a man?"
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[
            Concept::Baker, Concept::Smith, Concept::Farmer, Concept::Builder, Concept::Guard, Concept::Trader, Concept::Cook,
            Concept::Keeper, Concept::Host, Concept::Clerk, Concept::Acolyte, Concept::Weaver, Concept::Potter, Concept::Tailor,
            Concept::Cooper, Concept::Basketmaker, Concept::Newcomer, Concept::Miller, Concept::Soldier, Concept::Hunter,
        ]) => {
            match c.thing {
                Arg::Thing { concept, .. } => Some(Want::IsTrade(concept)),
                _ => None,
            }
        }
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[Concept::Person]) => Some(Want::IsPerson),
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[Concept::Man, Concept::Woman]) => match c.thing {
            Arg::Thing { concept, .. } => Some(Want::IsSex(concept)),
            _ => None,
        },
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && matches!(c.quality, Some(Quality::Old | Quality::Young)) => Some(Want::Age(c.quality)),
        // "How old are you?" is read as the count of the years (the paraphrase class age): the number is the answer.
        (Act::AskWh(Wh::HowMany), Concept::Have) if thing_is(&c.thing, &[Concept::Year]) => {
            if c.agent == Arg::Addressee && matches!(c.time, lingua::marks::Time::None | lingua::marks::Time::Now) {
                Some(Want::Age(None))
            } else { Some(Want::OtherAge) }
        }
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[Concept::Well]) => Some(Want::Feel(Feel::Well)),
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee => c.quality.and_then(feel_of).map(Want::Feel),
        (Act::AskWh(Wh::Why), Concept::Be) if c.agent == Arg::Addressee => c.quality.and_then(feel_of).map(Want::Why),
        (Act::AskIf, Concept::Want) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Eat]) => Some(Want::Feel(Feel::WantsFood)),
        (Act::AskIf, Concept::Need) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Food, Concept::Bread, Concept::Meal]) => Some(Want::Feel(Feel::NeedsFood)),
        (Act::AskIf, Concept::Want | Concept::Need) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Rest, Concept::Sleep]) => Some(Want::Feel(Feel::Tired)),
        // "Did you sleep well?" asks how it slept; "Do you sleep?" asks whether it does, which the self model answers.
        (Act::AskIf, Concept::Sleep) if c.agent == Arg::Addressee && (c.quality.is_some() || !matches!(c.time, lingua::marks::Time::None | lingua::marks::Time::Now)) => Some(Want::Feel(Feel::SleptWell)),
        (Act::AskIf, Concept::WorkV) if c.agent == Arg::Addressee && c.place == Arg::None => Some(Want::WorksHere),
        // The present only: where one was born is asked of the past, and residence is no answer to that.
        (Act::AskWh(Wh::Where), Concept::Come) if c.agent == Arg::Addressee && !c.frame.as_ref().and_then(|f| f.tense).is_some_and(|t| t == lingua::mcl::Tense::Past) => Some(Want::Origin),
        (Act::AskIf, Concept::Come) if c.agent == Arg::Addressee && thing_is(&c.place, &[Concept::Town]) => Some(Want::Origin),
        // "What do you usually do?", "What do you do every day?": a habit (only with `peel` on), told as the routine.
        (Act::AskWh(Wh::What), Concept::Do) if c.agent == Arg::Addressee && c.thing == Arg::Asked && !c.ongoing && super::habit::habit_of(c) => Some(Want::Routine),
        (Act::AskWh(Wh::What), Concept::Do) if c.agent == Arg::Addressee && c.thing == Arg::Asked
            && matches!(c.time, lingua::marks::Time::None | lingua::marks::Time::Now)
            && !c.frame.as_ref().and_then(|frame| frame.tense).is_some_and(|tense| tense != lingua::mcl::Tense::Now) =>
        {
            Some(if c.ongoing { Want::Doing } else { Want::Trade })
        }
        // "Do you enjoy sewing?" asks of a doing, which the flat content does not hold: no liking of a thing answers it.
        (Act::AskWh(Wh::What) | Act::AskIf, Concept::Like) if c.agent == Arg::Addressee && likes_a_doing(c) => None,
        (Act::AskIf, Concept::Like) if c.agent == Arg::Addressee && trade::one_of_trade(c).is_some() => Some(Want::LikesOne(trade::one_of_trade(c)?)),
        // Of a thing the reader could not name ("What do you think of that?") it is no question of what is liked in general.
        (Act::AskWh(Wh::What) | Act::AskIf, Concept::Like) if c.agent == Arg::Addressee
            && (c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(of_no_thing) || ![&c.patient, &c.thing].into_iter().any(|x| match x {
                Arg::Thing { concept, .. } => *concept != Concept::Thing,
                x => act != Act::AskIf && *x == Arg::Asked,
            })) => None,
        // "Have you ever been in love?" asks of the past: nothing held answers it, and a liking of now is no answer.
        (Act::AskWh(Wh::What) | Act::AskIf, Concept::Like) if c.agent == Arg::Addressee && !matches!(c.patient, Arg::Name(_)) && c.patient != Arg::Speaker && c.thing != Arg::Speaker
            && !c.frame.as_ref().and_then(|frame| frame.tense).is_some_and(|tense| tense == lingua::mcl::Tense::Past) => {
            // the reader puts what is liked in the patient or in the thing ("Do you like bread?")
            Some(Want::Likes(match (&c.patient, &c.thing) {
                (Arg::Thing { concept, .. }, _) | (_, Arg::Thing { concept, .. }) => Some(*concept),
                _ => None,
            }))
        }
        (Act::AskWh(Wh::HowMuch), Concept::Live)
            if c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept: Concept::Duration, .. }) =>
        {
            Some(Want::Years)
        }
        (Act::AskWh(Wh::HowMuch), Concept::WorkV)
            if c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept: Concept::Duration, .. }) => Some(Want::YearsWorked),
        (Act::AskWh(Wh::Where), Concept::Live) if c.agent == Arg::Addressee && c.place == Arg::Asked => Some(Want::Home),
        (Act::AskWh(Wh::Where), Concept::Be)
            if c.place == Arg::Asked && c.owner == Arg::Addressee && matches!(c.agent, Arg::Thing { concept: Concept::Home, .. }) =>
        {
            Some(Want::Home)
        }
        (Act::AskWh(Wh::Where), Concept::Sleep) if c.agent == Arg::Addressee && c.place == Arg::Asked => Some(Want::Sleep),
        (Act::AskWh(Wh::Where), Concept::WorkV) if c.agent == Arg::Addressee && c.place == Arg::Asked => Some(Want::Workplace),
        (Act::AskIf, Concept::Have) if c.agent == Arg::Addressee =>
        {
            [&c.thing, &c.patient].into_iter().find_map(|arg| match arg {
                Arg::Thing { concept: Concept::Child, .. } => Some(Want::Family(true)),
                Arg::Thing { concept: Concept::Family, .. } => Some(Want::Family(false)),
                _ => None,
            })
        }
        _ => None,
    }
}

/// Whether the line is a question of this file's.
pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| want(act, c).is_some())
}

/// "I live at X.", "I sleep at X.", "I work at X.": the predicate, with the place of the one asked.
fn at(a: &Ask, pred: Concept, place: Np) -> SpeechPlan {
    Say::new(Act::Assert, pred).agent(Np::Speaker).place(place).register(a.reg).said()
}

/// "I am a builder.": the trade of the one asked, or else where they work.
pub(crate) fn trade(a: &Ask) -> SpeechPlan {
    let world = a.g.sim.world();
    let p = &world.people[a.me.index()];
    match crate::concepts::mcl_of_trade(&p.trade).and_then(lingua::concepts::from_mcl) {
        Some(c) => Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(c)).register(a.reg).said(),
        None => at(a, Concept::WorkV, Np::Name(world.place(p.work).name.clone())),
    }
}

/// What the routine holds for the morning, the afternoon and the evening (the longest slot of each, `plans::longest`),
/// as the parts to say: the word of the part ("Morning", "Evening"; none for all the day), the activity and the place.
/// Parts next to each other that do the same are one, said for the first part that has a word (the legend has none for
/// the afternoon, so a group of the afternoon and the evening is said for the evening). At most two: with three that
/// differ the afternoon is left out. `None` when the routine is empty.
fn routine_parts(p: &world::Person) -> Option<Vec<(Option<&'static str>, Activity, kernel::PlaceId)>> {
    const PARTS: [(&str, Option<&str>); 3] = [("Morning", Some("Morning")), ("Afternoon", None), ("Evening", Some("Evening"))];
    if p.routine.is_empty() {
        return None;
    }
    // each group: the slot, the word of the first part of it that has one
    let mut groups: Vec<((Activity, kernel::PlaceId), Option<&'static str>)> = Vec::new();
    for (name, word) in PARTS {
        let slot = super::plans::longest(p, super::plans::part_range(name)?)?;
        match groups.last_mut() {
            Some(last) if last.0 == slot => {
                if last.1.is_none() {
                    last.1 = word;
                }
            }
            _ => groups.push((slot, word)),
        }
    }
    if let [(slot, _)] = groups.as_slice() {
        return Some(vec![(None, slot.0, slot.1)]);
    }
    Some(groups.into_iter().filter_map(|((activity, place), word)| word.map(|w| (Some(w), activity, place))).take(2).collect())
}

/// "I work at Woldley Farm in the morning.": one part of the routine as a sentence in the present. The part is a time of
/// the message, which the plan of `Say` has no way to name, so the message is made and the plan comes of it. An event that
/// cannot stand as it is (a meal says what is eaten, which the routine does not) is said as being there: "I am at the inn
/// in the evening." When neither holds, the sentence goes without its part.
pub(crate) fn routine_sentence(a: &Ask, activity: Activity, place: kernel::PlaceId, part: Option<&str>) -> SpeechPlan {
    let say = |kinds: bool| super::plans::at_slot(activity, a.g.sim.world().place(place), kinds).register(a.reg);
    let timed = part.and_then(|word| [true, false].into_iter().find_map(|kinds| in_part(say(kinds), word, a.reg)));
    timed.unwrap_or_else(|| say(true).said())
}

/// A sentence with a part of the day as its time; none when the message holds its place only by a number, or is not valid.
pub(crate) fn in_part(say: Say, part: &str, reg: Register) -> Option<SpeechPlan> {
    use lingua::mcl::{legend, Ent, Node, NodeId, Role};
    let concept = legend::concept(part)?;
    let mut m = say.message();
    if m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Place(_)))) {
        return None;
    }
    let id = NodeId(m.nodes.len() as u8);
    m.nodes.push(Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false }));
    let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() else { return None };
    roles.push((Role::Time, id));
    let m = m.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

/// "I work at Woldley Farm in the morning. I am at the inn in the evening.": the routine of the day, a sentence for each
/// part (`routine_parts`). Empty when the routine is.
fn routine(a: &Ask) -> Vec<SpeechPlan> {
    let Some(p) = a.g.sim.world().people.get(a.me.index()) else { return Vec::new() };
    routine_parts(p).unwrap_or_default().into_iter().map(|(part, activity, place)| routine_sentence(a, activity, place, part)).collect()
}

/// The sentences after the first of the answer to a question about the routine, to be said beside it; none for any other.
pub(crate) fn routine_more(a: &Ask, act: Act, c: &Content) -> Vec<SpeechPlan> {
    match want(act, c) {
        Some(Want::Routine) => routine(a).into_iter().skip(1).collect(),
        _ => Vec::new(),
    }
}

/// "I am going to work.", "I am sleeping.": the activity of the routine at this minute of the day, with
/// the progressive; away from the place the routine puts them at, they are going there.
fn doing(a: &Ask) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    let minute = (a.now.hour() * 60 + a.now.minute()) as u16;
    if p.routine.is_empty() {
        return None;
    }
    let slot = p.slot_at(minute);
    let place = world.place(slot.place);
    let here = a.g.stands.iter().find(|s| s.who == a.me).and_then(|s| s.place);
    let pred = match (slot.activity, here == Some(slot.place)) {
        (Activity::Sleep, true) => Concept::Sleep,
        (Activity::Meal, true) => Concept::Eat,
        (Activity::Work, true) => Concept::WorkV,
        (Activity::Home | Activity::Social | Activity::Worship | Activity::Errand, true) => Concept::Stay,
        (Activity::Work, false) => {
            // "I am going to work."
            return Some(going_to_work(a.reg));
        }
        _ => Concept::Go,
    };
    Some(Say::new(Act::Assert, pred).agent(Np::Speaker).ongoing().place(Np::Name(place.name.clone())).register(a.reg).said())
}

pub(crate) fn going_to_work(reg: Register) -> SpeechPlan {
    let mut plan = Say::new(Act::Assert, Concept::Go).agent(Np::Speaker)
        .patient(Np::Bare(Concept::Work)).ongoing().register(reg).said();
    if let Some(content) = plan.utt.content.as_mut() {
        content.place = std::mem::replace(&mut content.patient, Arg::None);
    }
    plan
}

mod refusal;
#[allow(unused_imports)]
pub(crate) use refusal::*;

/// "I am a smith." or "I am not a baker.": the trade the world holds against the one asked about.
fn is_trade(a: &Ask, asked: Concept) -> SpeechPlan {
    let world = a.g.sim.world();
    let mine = crate::concepts::mcl_of_trade(&world.people[a.me.index()].trade);
    Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(asked)).negated(mine != Some(asked.mcl())).register(a.reg).said()
}

enum AgeDecision {
    Relative { old: bool, agrees: bool },
    Exact { years: u8, brief: bool },
}

fn decide_age(a: &Ask, asked: Option<Quality>) -> Option<AgeDecision> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let draw = draw(a.g, a.me, a.asker, a.now, 1, 2);
    Some(match (asked, draw) {
        (Some(Quality::Old), 0) => AgeDecision::Relative { old: true, agrees: me.age >= 55 },
        (Some(Quality::Young), 0) => AgeDecision::Relative { old: false, agrees: me.age <= 28 },
        _ => AgeDecision::Exact { years: me.age, brief: draw == 1 && !me.talkative() },
    })
}

fn age(a: &Ask, asked: Option<Quality>) -> Option<SpeechPlan> {
    Some(match decide_age(a, asked)? {
        AgeDecision::Relative { old, agrees } => {
            let quality = if old { Quality::Old } else { Quality::Young };
            Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(quality)
                .negated(!agrees).register(a.reg).said()
        }
        AgeDecision::Exact { years, brief } => crate::answer::exact_age(years, brief, a.reg),
    })
}

/// Where one comes from is where one was born, when that is held; else how long one has lived here.
fn origin(a: &Ask) -> Option<SpeechPlan> {
    if let Some(born) = born(a) {
        return Some(born);
    }
    let world = a.g.sim.world();
    if world.bio(a.me).is_some() { return years(a); }
    Some(at(a, Concept::Live, Np::Name(world.place(world.people.get(a.me.index())?.home).name.clone())))
}

/// "I was born in Ravmere.": the one asked holds its birth as it holds any other claim.
fn born(a: &Ask) -> Option<SpeechPlan> {
    use lingua::mcl::{legend, Ent, Node, Role};
    let tr = crate::reply::Trade { basis: true, ..crate::reply::Trade::OLD };
    let q = super::query::Query { me: a.me, asker: a.asker, now: a.now, g: a.g, tr: &tr };
    let found = super::query::beliefs(&q, false).find_map(|h| {
        let m = h.claim.message();
        let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
        let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
        (legend::name_of(*concept) == "Born" && at(Role::Place).is_some() && at(Role::Agent) == Some(&Node::En(Ent::Person(a.me.0))))
            .then(|| super::query::found_of(&q, h, *concept))
    })?;
    super::query::said_unasked(&q, &found, a.reg)
}

/// The concept of a liked thing.
pub(crate) fn liking_concept(l: Liking) -> Concept {
    match l {
        Liking::Bread => Concept::Bread,
        Liking::Fish => Concept::Fish,
        Liking::Milk => Concept::Milk,
        Liking::Salt => Concept::Salt,
        Liking::Wheat => Concept::Wheat,
        Liking::Rain => Concept::Rain,
    }
}

/// "I like bread.", or for "Do you like bread?" the yes or the no of it: what the person is fond of
/// (`world::Bio::likes`). The world holds nothing of a person with no bio, so nothing is answered.
fn likes(a: &Ask, asked: Option<Concept>) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let bio = a.g.sim.world().bio(a.me)?;
    let mine: Vec<Concept> = bio.likes.iter().flatten().map(|&l| liking_concept(l)).collect();
    let like = |c: Concept| Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(c)).register(a.reg);
    let trade_opinion = asked.and_then(|c| trade::opinion_of_trade(a, c));
    Some(match asked {
        // Work is no liking of the bio: nothing against it (no worry, anger or sadness over the bars, and a routine that works)
        // is no dislike either, so it is "It is work." and not "I don't like work.".
        Some(c @ (Concept::Work | Concept::Job)) if !mine.contains(&c) && me.calm() && !me.sad() && a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.routine.iter().any(|s| s.activity == Activity::Work)) => {
            Say::new(Act::Assert, Concept::Be).agent(Np::Dummy).thing(Np::Bare(Concept::Work)).register(a.reg).said()
        }
        Some(c) if mine.contains(&c) => like(c).said(),
        // What it holds of its own town, home and trade (its years here, its mood), never of the kind of them: "I like the
        // town.", or the denial when nothing speaks for liking it.
        Some(c) if own_thing(a, c) => {
            let years = a.g.sim.world().bio(a.me).map_or(0, |b| b.years_here);
            if years >= 2 && me.calm() && !me.sad() {
                Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::The(c)).register(a.reg).said()
            } else {
                Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::The(c)).negated(true).register(a.reg).said()
            }
        }
        // A trade is the person of it the resident knows, when it knows one.
        Some(_) if trade_opinion.is_some() => trade_opinion?,
        // A kind the world's files call dangerous is not liked.
        Some(c) if selfmodel::fears::danger_of(c) >= selfmodel::fears::DANGEROUS_AT => like(c).negated(true).said(),
        // Anything else is no dislike: the list holds what one is fond of, not all one thinks of.
        Some(c) => no_liking_held(a, c)?,
        None => like(*mine.get(draw(a.g, a.me, a.asker, a.now, 3, mine.len()))?).said(),
    })
}

/// "I can't say that I like fish.": what one says of a thing its list of likings does not touch.
fn no_liking_held(a: &Ask, c: Concept) -> Option<SpeechPlan> {
    use lingua::mcl::{legend, Act as MAct, Attrs, Certainty, Ent, Message, Modality, Node, NodeId, Role, Source};
    let m = Message {
        act: MAct::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: Certainty::Sure,
        source: Source::None,
        nodes: vec![
            Node::Ev { concept: legend::concept("Say")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Topic, NodeId(2))], attrs: Attrs { modality: Modality::Can, negative: true, ..Attrs::NONE } },
            Node::En(Ent::Speaker),
            Node::Ev { concept: legend::concept("Like")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(3))], attrs: Attrs::NONE },
            Node::En(Ent::Desc { concept: c.mcl(), count: None, qualities: Vec::new(), of: None, given: false }),
        ],
        names: Vec::new(),
    }.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, a.reg)
}

/// Whether the concept is the resident's own town, its home or its trade.
fn own_thing(a: &Ask, c: Concept) -> bool {
    let trade = a.g.sim.world().people.get(a.me.index()).and_then(|p| crate::concepts::mcl_of_trade(&p.trade)).and_then(lingua::concepts::from_mcl);
    matches!(c, Concept::Town | Concept::Home) || trade == Some(c)
}

/// "I don't have a family.": the message, a state, worded by the composer (whose town voice says a denied thing in
/// the plural, "I don't have axes", but not one's kin as a whole).
fn no_family(reg: Register) -> Option<SpeechPlan> {
    use lingua::mcl::{legend, Act as MAct, Aspect, Attrs, Certainty, Ent, Message, Modality, Node, NodeId, Role, Source, Tense};
    let family = Ent::Desc { concept: legend::concept("Family")?, count: None, qualities: Vec::new(), of: None, given: false };
    let attrs = Attrs { tense: Some((Tense::Now, None)), aspect: Some(Aspect::State), negative: true, modality: Modality::None };
    let m = Message {
        act: MAct::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: Certainty::Sure,
        source: Source::None,
        nodes: vec![Node::Ev { concept: legend::concept("Have")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))], attrs }, Node::En(Ent::Speaker), Node::En(family)],
        names: Vec::new(),
    };
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

mod family;
mod pastime;
mod trade;
pub(crate) use pastime::*;
pub(crate) use trade::opinion_of_trade;
#[allow(unused_imports)]
pub use family::*;

/// What is true of the one asked, said as the state asked after; `why` adds the cause of a state they are in.
/// A missing sample licenses neither a positive assertion nor a denial.
fn feel(a: &Ask, f: Feel, why: bool) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let be = |q: Quality, yes: bool| Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(q).negated(!yes);
    let want = |c: Concept, yes: bool| Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(c)).negated(!yes);
    use super::wellbeing::Level;
    if matches!(f, Feel::Hungry | Feel::WantsFood | Feel::NeedsFood) && me.food == Level::Unknown
        || f == Feel::Tired && me.rest == Level::Unknown {
        return Some(super::nonanswer::not_known(None, a.reg));
    }
    let n = draw(a.g, a.me, a.asker, a.now, 2, 2);
    let (yes, say) = match f {
        Feel::Hungry => (me.hungry(), if n == 1 && me.hungry() { want(Concept::Eat, true) } else { be(Quality::Hungry, me.hungry()) }),
        Feel::WantsFood => (me.wants_meal(), want(Concept::Eat, me.wants_meal())),
        Feel::NeedsFood => (me.hungry(), Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(Concept::Food)).negated(!me.hungry())),
        Feel::Tired => (me.tired(), if n == 1 && me.tired() { want(Concept::Sleep, true) } else { be(Quality::Tired, me.tired()) }),
        Feel::Sad => (me.sad(), be(Quality::Sad, me.sad())),
        Feel::Angry => (me.angry(), be(Quality::Angry, me.angry())),
        Feel::Afraid => (me.afraid(), be(Quality::Afraid, me.afraid())),
        Feel::Happy => (me.glad(), be(Quality::Happy, me.glad())),
        Feel::Ill => (me.health < 40, be(Quality::Ill, me.health < 40)),
        Feel::Hurt => (me.health < 60, be(Quality::Hurt, me.health < 60)),
        Feel::Well => (me.health >= 60 && !me.hungry(), be(Quality::Well, me.health >= 60 && !me.hungry())),
        Feel::Busy => (me.working, be(Quality::Busy, me.working)),
        // The world holds no sleep; a mind at ease and a night's rest are what "well" is here.
        Feel::SleptWell => (me.anxiety < 50, be(if me.anxiety < 50 { Quality::Well } else { Quality::Tired }, true)),
    };
    let mut say = say.register(a.reg);
    if why && yes {
        // Reasons drawn from measured conditions only.
        if me.hungry() && f != Feel::Hungry {
            say = say.because(be(Quality::Hungry, true));
        } else if me.tired() && f != Feel::Tired {
            say = say.because(be(Quality::Tired, true));
        } else if me.anxiety >= super::me::UNEASY_AT && f != Feel::Afraid {
            say = say.because(Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(Concept::Help)));
        }
    }
    Some(say.said())
}

/// The plan of the answer to a question of this file's (`asks`), or none when it is not one.
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    Some(match want(act, c)? {
        Want::Trade => trade(a),
        Want::Routine => routine(a).into_iter().next().unwrap_or_else(|| {
            crate::answers::nonanswer::not_known(None, a.reg)
        }),
        Want::Home => at(a, Concept::Live, Np::Name(world.place(p.home).name.clone())),
        Want::Sleep => at(a, Concept::Sleep, Np::Name(world.place(p.home).name.clone())),
        Want::Workplace => at(a, Concept::WorkV, Np::Name(world.place(p.work).name.clone())),
        Want::Likes(asked) => likes(a, asked)?,
        Want::LikesOne(c) => trade::opinion_of_one(a, c)?,
        Want::Years => years(a)?,
        Want::YearsWorked => years_worked(a)?,
        Want::Doing => doing(a)?,
        Want::IsTrade(k) => is_trade(a, k),
        Want::IsPerson => Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(Concept::Person)).register(a.reg).said(),
        Want::IsSex(asked) => {
            let own = if p.sex == world::Sex::Man { Concept::Man } else { Concept::Woman };
            let say = Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(asked)).register(a.reg);
            if asked == own { say.said() } else { say.no().said() }
        }
        Want::WorksHere => at(a, Concept::WorkV, Np::Name(world.place(p.work).name.clone())),
        Want::Age(q) => age(a, q)?,
        Want::OtherAge => {
            let own = if let Arg::Name(name) = &c.agent {
                let mut people = world.people.iter().filter(|person| person.name.eq_ignore_ascii_case(name)
                    || person.name.split_whitespace().next().is_some_and(|s| s.eq_ignore_ascii_case(name)));
                people.next().is_some_and(|person| person.id == a.me) && people.next().is_none()
            } else { false };
            if own && matches!(c.time, lingua::marks::Time::None | lingua::marks::Time::Now) { age(a, None)? }
            else { crate::answers::nonanswer::not_known(None, a.reg) }
        }
        Want::Origin => origin(a)?,
        Want::Family(child) => household(a, if child { Household::Children } else { Household::Family })?,
        Want::Feel(f) => feel(a, f, false)?,
        Want::Why(f) => feel(a, f, true)?,
    })
}

#[cfg(test)]
mod tests;
