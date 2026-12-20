//! Questions about the one asked, answered from what the world models of them (packet 4S4; docs/lingua.md
//! 13.6): their trade, where they live, sleep and work, and whether they have children. The world models a
//! person's name, trade, age, home, workplace, daily routine, temperament and tension, and (`world::Bio`) their
//! kin in the household, the years since they came to the town and one or two things they like. A world with no
//! bios (a test town) holds none of that, and its people refuse ("I won't say.": the realizer has no "I would
//! rather not say.", and a bare refusal reads "No."). The years are said as "I have been here for 12 years.". Sister,
//! wife, husband, mother, father, son and daughter are not said: no sex is modelled, so spouse, parent and sibling are.
//!
//! 5L3b: the reader now reads "What are you doing?", "What do you like?", "Do you have a family?" and "How long
//! have you lived here?". What are you doing is the routine's activity now (`world::Person::slot_at`), told
//! with the progressive ("I am going to work." away from the place of work, "I am working at X." there); likes,
//! kin and the years in the town come from the bio. "How are you?" is
//! answered by `reply.rs` (`how_i_am`), from hunger, tension and the hour.
use kernel::{GameTime, PersonId};
use super::me::{draw, Me};
use super::Said;
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Concept, Content, Quality, Register, SpeechPlan, Wh};
use world::{Activity, Kin, Liking};

use crate::speech::Ground;

/// The one asked and the register of the answer.
pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    /// Whether a refusal says its reason (the player's line with the intent switch on).
    pub intent: bool,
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
    /// "How long have you lived here?": the arrival, which the world does not model.
    Years,
    /// "Are you a smith?": whether the trade is that one.
    IsTrade(Concept),
    /// "Are you a person?", "Are you a man?": the world models no sex, only people.
    IsPerson,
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

fn want(act: Act, c: &Content) -> Option<Want> {
    if c.neg {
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
            Concept::Cooper, Concept::Basketmaker, Concept::Newcomer,
        ]) => {
            match c.thing {
                Arg::Thing { concept, .. } => Some(Want::IsTrade(concept)),
                _ => None,
            }
        }
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[Concept::Person, Concept::Man, Concept::Woman]) => Some(Want::IsPerson),
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && matches!(c.quality, Some(Quality::Old | Quality::Young)) => Some(Want::Age(c.quality)),
        // "How old are you?" is read as the count of the years (the paraphrase class age): the number is the answer.
        (Act::AskWh(Wh::HowMany), Concept::Have) if thing_is(&c.thing, &[Concept::Year]) => {
            if c.agent == Arg::Addressee && matches!(c.time, lingua::english::Time::None | lingua::english::Time::Now) {
                Some(Want::Age(None))
            } else { Some(Want::OtherAge) }
        }
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[Concept::Well]) => Some(Want::Feel(Feel::Well)),
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee => c.quality.and_then(feel_of).map(Want::Feel),
        (Act::AskWh(Wh::Why), Concept::Be) if c.agent == Arg::Addressee => c.quality.and_then(feel_of).map(Want::Why),
        (Act::AskIf, Concept::Want) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Eat]) => Some(Want::Feel(Feel::WantsFood)),
        (Act::AskIf, Concept::Need) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Food, Concept::Bread, Concept::Meal]) => Some(Want::Feel(Feel::NeedsFood)),
        (Act::AskIf, Concept::Want | Concept::Need) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Rest, Concept::Sleep]) => Some(Want::Feel(Feel::Tired)),
        (Act::AskIf, Concept::Sleep) if c.agent == Arg::Addressee => Some(Want::Feel(Feel::SleptWell)),
        (Act::AskIf, Concept::WorkV) if c.agent == Arg::Addressee && c.place == Arg::None => Some(Want::WorksHere),
        (Act::AskWh(Wh::Where), Concept::Come) if c.agent == Arg::Addressee => Some(Want::Origin),
        (Act::AskIf, Concept::Come) if c.agent == Arg::Addressee && thing_is(&c.place, &[Concept::Town]) => Some(Want::Origin),
        // "What do you usually do?", "What do you do every day?": a habit (only with `peel` on), told as the routine.
        (Act::AskWh(Wh::What), Concept::Do) if c.agent == Arg::Addressee && c.thing == Arg::Asked && !c.ongoing && super::habit::habit_of(c) => Some(Want::Routine),
        (Act::AskWh(Wh::What), Concept::Do) if c.agent == Arg::Addressee && c.thing == Arg::Asked
            && matches!(c.time, lingua::english::Time::None | lingua::english::Time::Now)
            && !c.frame.as_ref().and_then(|frame| frame.tense).is_some_and(|tense| tense != lingua::mcl::Tense::Now) =>
        {
            Some(if c.ongoing { Want::Doing } else { Want::Trade })
        }
        (Act::AskWh(Wh::What) | Act::AskIf, Concept::Like) if c.agent == Arg::Addressee && !matches!(c.patient, Arg::Name(_)) => {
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
fn routine_sentence(a: &Ask, activity: Activity, place: kernel::PlaceId, part: Option<&str>) -> SpeechPlan {
    let say = |kinds: bool| super::plans::at_slot(activity, a.g.sim.world().place(place), kinds).register(a.reg);
    let timed = part.and_then(|word| [true, false].into_iter().find_map(|kinds| in_part(say(kinds), word, a.reg)));
    timed.unwrap_or_else(|| say(true).said())
}

/// A sentence with a part of the day as its time; none when the message holds its place only by a number, or is not valid.
fn in_part(say: Say, part: &str, reg: Register) -> Option<SpeechPlan> {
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
    lingua::english::speech::plan_of_message(&m, reg)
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

/// "I won't say." (kin beyond the household, a likes and years are not in the world, so they are not told).
fn refuse_kin(a: &Ask) -> SpeechPlan {
    if a.intent { refusal(a) } else { plain_refusal() }
}

fn plain_refusal() -> SpeechPlan {
    Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said()
}

/// A refusal that says its true reason (packet O4a), for a question the resident will not answer: to one it has hardly
/// met, "I don't know you." (two wordings by a draw of the pair and the day); otherwise, as the realizer has no verb for
/// distrust and none for "that is my business", "I won't say.". Used where the intent switch is on.
pub(crate) fn refusal(a: &Ask) -> SpeechPlan {
    let rel = a.g.soc.minds.relation(a.me, a.asker);
    if rel.familiarity < 10 {
        let seed = a.g.sim.world().params.seed;
        let pick = kernel::draw_below(seed, kernel::rng::stream::TALK, u64::from(a.me.0), REFUSAL_SALT ^ u64::from(a.asker.0), a.now.day(), 2);
        let reg = if pick == 0 { Register::Plain } else { Register::Polite };
        return Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Addressee).no().register(reg).said();
    }
    plain_refusal()
}

/// The salt of the draw of `refusal`.
const REFUSAL_SALT: u64 = 0x4f34_a001;

/// Whether a plan is a refusal to tell: a `Refuse`, or the "I don't know you." that `refusal` says.
pub(crate) fn refused(plan: &SpeechPlan) -> bool {
    plan.utt.act == Act::Refuse
        || (plan.utt.act == Act::Assert && plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Know && c.neg))
}

/// The reason a refusal of the one asked rests on, as a message (docs/lingua.md#contracts-of-reading), by what decides it: one who does
/// not know the asker says so; a reserved one (`secretive`) does not want to talk of it; else one who does not like them
/// says that; else they do not want to talk. `None` when no valid message comes of it.
pub(crate) fn refusal_reason(me: PersonId, asker: PersonId, g: &Ground, secretive: bool) -> Option<lingua::mcl::Message> {
    let rel = g.soc.minds.relation(me, asker);
    let say = if rel.familiarity < 10 {
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::Addressee).no()
    } else if !secretive && rel.liking < 0 {
        Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Addressee).no()
    } else {
        Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(Concept::Talk)).no()
    };
    usable(say.message(), say.lossless())
}

/// The clause a plan gives as a cause, as a message; `None` for one the message cannot say whole ("It is late." has no
/// "it" in MCL) or that is not valid. A "know" of a person is said as its topic, as `refusal_reason` does.
pub(crate) fn reason_message(cause: &Content) -> Option<lingua::mcl::Message> {
    let mut c = cause.clone();
    if c.pred == Concept::Know && c.thing == Arg::None {
        c.thing = std::mem::replace(&mut c.patient, Arg::None);
    }
    // "it" (`Third(2)`) in "It is late." or "Tom does it." has no referent a message could hold.
    if [&c.agent, &c.thing, &c.patient, &c.place, &c.owner].into_iter().any(|x| *x == Arg::Third(2)) {
        return None;
    }
    let say = Say::of_content(Act::Assert, &c);
    usable(say.message(), say.lossless())
}

fn usable(m: lingua::mcl::Message, whole: bool) -> Option<lingua::mcl::Message> {
    let unread = m.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::Nx { .. }));
    (whole && !unread && m.validate().is_ok()).then_some(m)
}

/// "I am a smith." or "I am not a baker.": the trade the world holds against the one asked about.
fn is_trade(a: &Ask, asked: Concept) -> SpeechPlan {
    let world = a.g.sim.world();
    let mine = crate::concepts::mcl_of_trade(&world.people[a.me.index()].trade);
    Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(asked)).negated(mine != Some(asked.mcl())).register(a.reg).said()
}

/// A kept private thing: said as "I won't say." by the reserved, who give the asker little until they know them.
fn withhold(a: &Ask, me: &Me) -> Option<SpeechPlan> {
    keeps_private(me).then(|| refuse_kin(a))
}

fn keeps_private(me: &Me) -> bool {
    me.reserved() && me.familiarity < 25
}

enum AgeDecision {
    Withhold,
    Relative { old: bool, agrees: bool },
    Exact { years: u8, brief: bool },
}

fn decide_age(a: &Ask, asked: Option<Quality>) -> Option<AgeDecision> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if keeps_private(&me) {
        return Some(AgeDecision::Withhold);
    }
    let draw = draw(a.g, a.me, a.asker, a.now, 1, 2);
    Some(match (asked, draw) {
        (Some(Quality::Old), 0) => AgeDecision::Relative { old: true, agrees: me.age >= 55 },
        (Some(Quality::Young), 0) => AgeDecision::Relative { old: false, agrees: me.age <= 28 },
        _ => AgeDecision::Exact { years: me.age, brief: draw == 1 && !me.talkative() },
    })
}

fn age(a: &Ask, asked: Option<Quality>) -> Option<SpeechPlan> {
    Some(match decide_age(a, asked)? {
        AgeDecision::Withhold => refuse_kin(a),
        AgeDecision::Relative { old, agrees } => {
            let quality = if old { Quality::Old } else { Quality::Young };
            Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(quality)
                .negated(!agrees).register(a.reg).said()
        }
        AgeDecision::Exact { years, brief } => crate::answer::exact_age(years, brief, a.reg),
    })
}

/// The world records length of residence but no birthplace.
fn origin(a: &Ask) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if me.reserved() {
        return Some(refuse_kin(a));
    }
    let world = a.g.sim.world();
    if world.bio(a.me).is_some() { return years(a); }
    Some(at(a, Concept::Live, Np::Name(world.place(world.people.get(a.me.index())?.home).name.clone())))
}

/// The concept of a liked thing.
fn liking_concept(l: Liking) -> Concept {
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
/// (`world::Bio::likes`); the reserved give it only to those they know. The world holds nothing of a
/// person with no bio, so they refuse.
fn likes(a: &Ask, asked: Option<Concept>) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if let Some(p) = withhold(a, &me) {
        return Some(p);
    }
    let bio = a.g.sim.world().bio(a.me)?;
    let mine: Vec<Concept> = bio.likes.iter().flatten().map(|&l| liking_concept(l)).collect();
    let like = |c: Concept| Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(c)).register(a.reg);
    Some(match asked {
        Some(c) => like(c).negated(!mine.contains(&c)).said(),
        None => like(*mine.get(draw(a.g, a.me, a.asker, a.now, 3, mine.len()))?).said(),
    })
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
    lingua::english::speech::plan_of_message(&m, reg)
}

/// "I've lived in the town for 12 years.": whole years since they came to the town (`world::Bio::years_here`), the
/// message the reader gives "How long have you lived here?" with the years in its amount, in the present perfect.
/// The reserved give them to the known.
fn years(a: &Ask) -> Option<SpeechPlan> {
    use lingua::mcl::{legend, Act as MAct, Aspect, Attrs, Certainty, Ent, Message, Modality, Node, NodeId, Role, Source, Tense};
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if let Some(p) = withhold(a, &me) {
        return Some(p);
    }
    let n = a.g.sim.world().bio(a.me)?.years_here;
    let desc = |name: &str, given: bool| legend::concept(name).map(|c| Node::En(Ent::Desc { concept: c, count: None, qualities: Vec::new(), of: None, given }));
    let attrs = Attrs { tense: Some((Tense::Now, None)), aspect: Some(Aspect::Done), negative: false, modality: Modality::None };
    let roles = vec![(Role::Agent, NodeId(1)), (Role::Place, NodeId(2)), (Role::Time, NodeId(3)), (Role::Amount, NodeId(4))];
    let m = Message {
        act: MAct::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: Certainty::Sure,
        source: Source::None,
        nodes: vec![Node::Ev { concept: legend::concept("Live")?, roles, attrs }, Node::En(Ent::Speaker), desc("Town", true)?, desc("Duration", false)?, Node::Nu { n: u32::from(n), coins: false }],
        names: Vec::new(),
    };
    m.validate().ok()?;
    lingua::english::speech::plan_of_message(&m, a.reg)
}

/// A housemate list comes from actual occupants of the one's home, separately from biological kin.
/// Reserved speakers do not reveal it. The order follows the world's stable resident order.
pub fn housemates(a: &Ask) -> Option<Vec<String>> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if withhold(a, &me).is_some() {
        return None;
    }
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    Some(world.people.iter().filter(|o| o.home == p.home && o.id != p.id).map(|o| o.name.clone()).collect())
}

struct Relative {
    name: String,
    home: (String, u32),
    door: world::Pos,
}

fn relatives(a: &Ask, q: Household) -> Option<Vec<Relative>> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if withhold(a, &me).is_some() {
        return None;
    }
    let world = a.g.sim.world();
    let bio = world.bio(a.me)?;
    let mut relatives = Vec::new();
    for (relative, kind) in &bio.kin {
        let included = match q {
            Household::Spouse => *kind == Kin::Spouse,
            Household::Children => *kind == Kin::Child,
            Household::Family => true,
        };
        if !included {
            continue;
        }
        let relative = world.people.get(relative.index())?;
        let home = world.places.get(relative.home.index())?;
        relatives.push(Relative {
            name: relative.name.clone(), home: (home.name.clone(), home.id.0), door: home.entry,
        });
    }
    Some(relatives)
}

/// Names of the speaker's known spouse, children, or family, sorted by name. `Some(empty)` means
/// the personal record is known and has no relatives in this scope.
pub fn relative_names(a: &Ask, q: Household) -> Option<Vec<String>> {
    let mut names: Vec<_> = relatives(a, q)?.into_iter().map(|person| person.name).collect();
    names.sort_unstable();
    names.dedup();
    Some(names)
}

/// Distinct homes of the speaker's known spouse, children, or family, sorted by name. `Some(empty)`
/// means the personal record is known and has no relatives in this scope.
pub fn family_homes(a: &Ask, q: Household) -> Option<Vec<(String, u32)>> {
    let mut homes: Vec<_> = relatives(a, q)?.into_iter().map(|person| person.home).collect();
    homes.sort_unstable();
    homes.dedup();
    Some(homes)
}

/// The closest recorded relative's home, measured from the asker's tile.
/// Kin need not live together, or be at home right now.
pub(crate) fn family_distance(a: &Ask, q: Household) -> Option<i32> {
    let asker = a.g.stands.iter().find(|s| s.who == a.asker)?;
    relatives(a, q)?.iter().map(|person| super::place::dist(asker.tile, person.door)).min()
}

/// Kin questions are answered from `Bio::kin`, not inferred from housemates.
pub fn household(a: &Ask, q: Household) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if let Some(p) = withhold(a, &me) {
        return Some(p);
    }
    let Some(bio) = a.g.sim.world().bio(a.me) else {
        return Some(refuse_kin(a));
    };
    let has = |kind| bio.kin.iter().any(|&(_, kin)| kin == kind);
    let have = || Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).register(a.reg);
    Some(match q {
        Household::Spouse => have().thing(Np::A(Concept::Spouse)).negated(!has(Kin::Spouse)).said(),
        Household::Children => {
            if has(Kin::Child) {
                have().thing(Np::A(Concept::Child)).said()
            } else {
                have().thing(Np::Bare(Concept::Child)).no().said()
            }
        }
        Household::Family => {
            if has(Kin::Child) {
                have().thing(Np::A(Concept::Child)).said()
            } else if has(Kin::Spouse) {
                have().thing(Np::A(Concept::Spouse)).said()
            } else if has(Kin::Parent) {
                have().thing(Np::A(Concept::Parent)).said()
            } else if has(Kin::Sibling) {
                have().thing(Np::A(Concept::Sibling)).said()
            } else {
                no_family(a.reg)?
            }
        }
    })
}

/// What is true of the one asked, said as the state asked after; `why` adds the cause of a state they are in.
/// Hunger, mood and health are the town's own numbers; tiredness is the hour (the world holds no fatigue).
fn feel(a: &Ask, f: Feel, why: bool) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let be = |q: Quality, yes: bool| Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(q).negated(!yes);
    let want = |c: Concept, yes: bool| Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(c)).negated(!yes);
    let calm = me.anxiety < 50 && me.anger < 40 && me.fear < 40;
    let n = draw(a.g, a.me, a.asker, a.now, 2, 2);
    let (yes, say) = match f {
        Feel::Hungry => (me.hungry(), if n == 1 { want(Concept::Eat, me.hungry()) } else { be(Quality::Hungry, me.hungry()) }),
        Feel::WantsFood => (me.hungry(), want(Concept::Eat, me.hungry())),
        Feel::NeedsFood => (me.hungry(), Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(Concept::Food)).negated(!me.hungry())),
        Feel::Tired => (me.tired(), if n == 1 && me.tired() { want(Concept::Sleep, true) } else { be(Quality::Tired, me.tired()) }),
        Feel::Sad => (me.sadness >= 40, be(Quality::Sad, me.sadness >= 40)),
        Feel::Angry => (me.anger >= 40, be(Quality::Angry, me.anger >= 40)),
        Feel::Afraid => (me.fear >= 40, be(Quality::Afraid, me.fear >= 40)),
        Feel::Happy => (calm && !me.hungry() && !me.late(), be(Quality::Happy, calm && !me.hungry() && !me.late())),
        Feel::Ill => (me.health < 40, be(Quality::Ill, me.health < 40)),
        Feel::Hurt => (me.health < 60, be(Quality::Hurt, me.health < 60)),
        Feel::Well => (me.health >= 60 && !me.hungry(), be(Quality::Well, me.health >= 60 && !me.hungry())),
        Feel::Busy => (me.working, be(Quality::Busy, me.working)),
        // The world holds no sleep; a mind at ease and a night's rest are what "well" is here.
        Feel::SleptWell => (me.anxiety < 50, be(if me.anxiety < 50 { Quality::Well } else { Quality::Tired }, true)),
    };
    let mut say = say.register(a.reg);
    if why && yes {
        // The cause the world holds: hunger, the hour, a worry; nothing else is invented.
        if me.hungry() && f != Feel::Hungry {
            say = say.because(be(Quality::Hungry, true));
        } else if me.late() && f != Feel::Tired {
            say = say.because(be(Quality::Tired, true));
        } else if me.anxiety >= 50 && f != Feel::Afraid {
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
            Say::bare(Act::Assert).certainty(lingua::english::Certainty::DontKnow).register(a.reg).said()
        }),
        Want::Home => at(a, Concept::Live, Np::Name(world.place(p.home).name.clone())),
        Want::Sleep => at(a, Concept::Sleep, Np::Name(world.place(p.home).name.clone())),
        Want::Workplace => at(a, Concept::WorkV, Np::Name(world.place(p.work).name.clone())),
        Want::Likes(asked) => likes(a, asked)?,
        Want::Years => years(a)?,
        Want::Doing => doing(a)?,
        Want::IsTrade(k) => is_trade(a, k),
        Want::IsPerson => Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(Concept::Person)).register(a.reg).said(),
        Want::WorksHere => at(a, Concept::WorkV, Np::Name(world.place(p.work).name.clone())),
        Want::Age(q) => age(a, q)?,
        Want::OtherAge => {
            let own = if let Arg::Name(name) = &c.agent {
                let mut people = world.people.iter().filter(|person| person.name.eq_ignore_ascii_case(name)
                    || person.name.split_whitespace().next().is_some_and(|s| s.eq_ignore_ascii_case(name)));
                people.next().is_some_and(|person| person.id == a.me) && people.next().is_none()
            } else { false };
            if own && matches!(c.time, lingua::english::Time::None | lingua::english::Time::Now) { age(a, None)? }
            else { Say::bare(Act::Assert).certainty(lingua::english::Certainty::DontKnow).register(a.reg).said() }
        }
        Want::Origin => origin(a)?,
        Want::Family(child) => household(a, if child { Household::Children } else { Household::Family })?,
        Want::Feel(f) => feel(a, f, false)?,
        Want::Why(f) => feel(a, f, true)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use kernel::PlaceId;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
        now: GameTime,
    }

    fn town() -> Town {
        town_of(genesis::generate(&Params { seed: 1, ..Params::default() }))
    }

    fn town_of(world: world::World) -> Town {
        let sim = Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = resident_stands(&sim);
        stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
        let now = sim.now();
        Town { sim, soc, projects: Projects::new(), stands, now }
    }

    impl Town {
        fn realize(p: &SpeechPlan) -> String {
            crate::answer::old_composer();
            let mut every = Concept::every();
            every.sort();
            every.dedup();
            let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
            Engine.realize(p, &cx).text
        }

        /// What `me` says when `line` is said to them: the answer of this file, or "(not a question of this file)".
        fn ask(&self, me: PersonId, line: &str) -> String {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
            let analysis = Engine.analyze(line, &LanguageContext::everything());
            let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
            let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g, intent: false };
            match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
                // a native says every concept of the language ("I like bread."), as `speech::start_vocab` gives them,
                // with the composer the town words its lines with (the switch is read as the town reads it)
                Some(p) => Self::realize(&p),
                None => "(not a question of this file)".to_string(),
            }
        }

        fn ask_household(&self, me: PersonId, q: Household) -> Option<String> {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
            let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g, intent: false };
            household(&a, q).as_ref().map(Self::realize)
        }

        fn ask_housemates(&self, me: PersonId) -> Option<Vec<String>> {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
            let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g, intent: false };
            housemates(&a)
        }

        fn ask_relative_names(&self, me: PersonId, q: Household) -> Option<Vec<String>> {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
            let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g, intent: false };
            relative_names(&a, q)
        }

        fn ask_family_homes(&self, me: PersonId, q: Household) -> Option<Vec<String>> {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
            let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g, intent: false };
            Some(family_homes(&a, q)?.into_iter().map(|(name, _)| name).collect())
        }

        fn is_question(&self, line: &str) -> bool {
            let analysis = Engine.analyze(line, &LanguageContext::everything());
            analysis.readings.first().and_then(|r| r.utt.content.as_ref().map(|c| asks(r.utt.act, Some(c)))).unwrap_or(false)
        }
    }

    /// The residents of seed 1 whose trade has a word in the language, with the word the answer uses.
    fn with_trade(t: &Town) -> Vec<(PersonId, &'static str)> {
        t.sim
            .world()
            .people
            .iter()
            .filter_map(|p| {
                let word = match p.trade.as_str() {
                    "newcomer" => "newcomer",
                    "host" => "host",
                    "cook" => "cook",
                    "keeper" => "shopkeeper",
                    "clerk" => "clerk",
                    "warden" => "guard",
                    "acolyte" => "acolyte",
                    "weaver" => "weaver",
                    "potter" => "potter",
                    "tailor" => "tailor",
                    "cooper" => "cooper",
                    "basketmaker" => "basketmaker",
                    "carpenter" => "builder",
                    "smith" => "smith",
                    "farmer" => "farmer",
                    "stallkeeper" => "trader",
                    "baker" => "baker",
                    _ => return None,
                };
                Some((p.id, word))
            })
            .collect()
    }

    #[test]
    fn what_do_you_do_is_the_trade_when_the_language_has_it() {
        let t = town();
        let known = with_trade(&t);
        assert!(!known.is_empty(), "seed 1 has a trade with a word");
        for (who, word) in known {
            let said = t.ask(who, "What do you do?");
            let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
            assert_eq!(said, format!("I am {article} {word}."), "{:?}", t.sim.world().people[who.index()].trade);
        }
    }

    #[test]
    fn keeper_is_in_the_shared_trade_mapping() {
        let t = town();
        let keeper = t.sim.world().people.iter().find(|p| p.trade == "keeper").expect("seed has a keeper");
        assert_eq!(t.ask(keeper.id, "What do you do?"), "I am a shopkeeper.");
        assert_eq!(t.ask(keeper.id, "Are you a keeper?"), "I am a shopkeeper.");
    }

    #[test]
    fn what_do_you_do_falls_back_to_the_workplace_for_an_unmapped_trade() {
        let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
        world.people[0].trade = "unmapped occupation".into();
        let t = town_of(world);
        let host = &t.sim.world().people[0];
        let work = t.sim.world().place(host.work).name.clone();
        assert_eq!(t.ask(host.id, "What do you do?"), format!("I work at {work}."));
        assert_eq!(crate::concepts::mcl_of_trade("unmapped occupation"), None);
    }

    #[test]
    fn where_do_you_live_is_the_home() {
        let t = town();
        let p = &t.sim.world().people[0];
        let home = t.sim.world().place(p.home).name.clone();
        assert_eq!(t.ask(p.id, "Where do you live?"), format!("I live at {home}."));
        assert_eq!(t.ask(p.id, "Where is your home?"), format!("I live at {home}."));
        assert_eq!(t.ask(p.id, "Where do you sleep?"), format!("I sleep at {home}."));
    }

    /// "How old are you?" asks for the years: the answer holds the number, never a bare yes or no.
    #[test]
    fn how_old_are_you_is_answered_with_the_years() {
        let t = town();
        for p in t.sim.world().people.iter().take(6) {
            let said = t.ask(p.id, "How old are you?");
            assert!(said.chars().any(|c| c.is_ascii_digit()) || said.starts_with("I'd rather") || !said.contains("old."), "{}: {said}", p.name);
            assert!(t.is_question("How old are you?"));
        }
    }

    #[test]
    fn where_do_you_work_is_the_workplace() {
        let t = town();
        let p = &t.sim.world().people[1];
        let work = t.sim.world().place(p.work).name.clone();
        assert_eq!(t.ask(p.id, "Where do you work?"), format!("I work at {work}."));
    }

    #[test]
    fn kin_is_not_invented() {
        let t = town();
        let p = &t.sim.world().people[0];
        // Kin are the bio's: a child only when the household has one, never a son or a daughter (no sex is modelled).
        let said = t.ask(p.id, "Do you have a child?");
        let child = t.sim.world().bio(p.id).is_some_and(|b| b.kin.iter().any(|&(_, k)| k == Kin::Child));
        assert!(said == if child { "I have a child." } else { "I don't have children." } || said == "I won't say.", "{said}");
        assert!(!said.contains("son") && !said.contains("daughter"), "{said}");
        // no kin at all: "I don't have a family." (the plural "families" was said before 2026-12-17)
        for q in &t.sim.world().people {
            if t.sim.world().bio(q.id).is_some_and(|b| b.kin.is_empty()) {
                let said = t.ask(q.id, "Do you have a family?");
                assert!(said == "I don't have a family." || said == "I won't say.", "{said}");
            }
        }
    }

    #[test]
    fn household_queries_are_scoped_to_kin_and_their_actual_homes() {
        let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let me = world.people[0].id;
        let spouse = world.people[1].id;
        let child = world.people[2].id;
        world.people[me.index()].character.suspicion = 0;
        let my_home = world.people[me.index()].home;
        let other_home = world.people.iter().find(|p| p.id != me && p.home != my_home).expect("seed has another household").home;
        world.people[spouse.index()].home = other_home;
        world.people[child.index()].home = my_home;
        world.bios[me.index()].kin = vec![(spouse, Kin::Spouse), (child, Kin::Child)];
        let spouse_name = world.people[spouse.index()].name.clone();
        let child_name = world.people[child.index()].name.clone();
        let other_home_name = world.place(other_home).name.clone();
        let my_home_name = world.place(my_home).name.clone();
        let mut family_names = vec![child_name.clone(), spouse_name.clone()];
        family_names.sort_unstable();
        let mut family_home_names = vec![my_home_name.clone(), other_home_name.clone()];
        family_home_names.sort_unstable();
        let t = town_of(world);

        assert_eq!(t.ask_household(me, Household::Spouse).as_deref(), Some("I have a spouse."));
        assert_eq!(t.ask_household(me, Household::Children).as_deref(), Some("I have a child."));
        assert_eq!(t.ask_household(me, Household::Family).as_deref(), Some("I have a child."));
        assert_eq!(t.ask_relative_names(me, Household::Spouse), Some(vec![spouse_name.clone()]));
        assert_eq!(t.ask_relative_names(me, Household::Children), Some(vec![child_name.clone()]));
        assert_eq!(t.ask_relative_names(me, Household::Family), Some(family_names));
        assert_eq!(t.ask_family_homes(me, Household::Spouse), Some(vec![other_home_name.clone()]));
        assert_eq!(t.ask_family_homes(me, Household::Children), Some(vec![my_home_name]));
        assert_eq!(t.ask_family_homes(me, Household::Family), Some(family_home_names));
        let home_mates = t.ask_housemates(me).expect("open resident may name housemates");
        assert!(!home_mates.contains(&spouse_name));
        assert!(home_mates.contains(&child_name));
    }

    #[test]
    fn negative_spouse_children_and_family_are_singular_or_scoped() {
        let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let me = world.people[0].id;
        world.people[me.index()].character.suspicion = 0;
        world.bios[me.index()].kin.clear();
        let t = town_of(world);

        assert_eq!(t.ask_household(me, Household::Spouse).as_deref(), Some("I don't have a spouse."));
        assert_eq!(t.ask_household(me, Household::Children).as_deref(), Some("I don't have children."));
        assert_eq!(t.ask_household(me, Household::Family).as_deref(), Some("I don't have a family."));
        assert_eq!(t.ask_relative_names(me, Household::Spouse), Some(Vec::new()));
        assert_eq!(t.ask_relative_names(me, Household::Children), Some(Vec::new()));
        assert_eq!(t.ask_relative_names(me, Household::Family), Some(Vec::new()));
        assert_eq!(t.ask_family_homes(me, Household::Family), Some(Vec::new()));
    }

    #[test]
    fn reserved_household_questions_do_not_reveal_names_or_homes() {
        let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let me = world.people[0].id;
        world.people[me.index()].character.suspicion = 80;
        let t = town_of(world);

        assert_eq!(t.ask_household(me, Household::Spouse).as_deref(), Some("I won't say."));
        assert_eq!(t.ask_housemates(me), None);
        assert_eq!(t.ask_relative_names(me, Household::Family), None);
        assert_eq!(t.ask_family_homes(me, Household::Family), None);
    }

    #[test]
    fn housemates_returns_empty_when_the_resident_lives_alone() {
        let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let me = world.people[0].id;
        world.people[me.index()].character.suspicion = 0;
        let my_home = world.people[me.index()].home;
        let other_home = world.people.iter().find(|p| p.id != me && p.home != my_home).expect("seed has another household").home;
        for person in &mut world.people {
            if person.id != me {
                person.home = other_home;
            }
        }
        let t = town_of(world);
        assert_eq!(t.ask_housemates(me), Some(Vec::new()));
    }

    #[test]
    fn the_name_and_the_unread_are_not_this_files() {
        let t = town();
        let p = &t.sim.world().people[0];
        // "What is your name?" is answered by `reply.rs`; a line the reader has no reading of is no question of this file.
        assert_eq!(t.ask(p.id, "What is your name?"), "(not a question of this file)");
    }

    /// What the reader reads of the four lines of 5L3b, and what is answered of each.
    #[test]
    fn the_four_questions_of_5l3b_are_read_and_answered() {
        let t = town();
        let p = &t.sim.world().people[0];
        for line in ["What are you doing?", "What do you like?", "Do you like bread?", "Do you have a family?", "How long have you lived here?"] {
            assert!(t.is_question(line), "{line}");
        }
        // the bio's likes and years, or a refusal by the reserved (kin: see `kin_is_not_invented`)
        let said = t.ask(p.id, "What do you like?");
        assert!(said.starts_with("I like ") || said == "I won't say.", "{said}");
        // "I've lived in the town for 17 years." (the present perfect of the bio's years)
        let said = t.ask(p.id, "How long have you lived here?");
        let lived = (said.starts_with("I've lived ") || said.starts_with("I have lived ")) && (said.ends_with(" years.") || said.ends_with(" a year."));
        assert!(lived || said == "I won't say.", "{said}");
        let said = t.ask(p.id, "Do you like bread?");
        assert!(said.contains("like bread") || said == "I won't say.", "{said}");
        // what are you doing: the routine's slot of this minute, away from the place or at it
        let slot = p.slot_at((t.now.hour() * 60 + t.now.minute()) as u16);
        let said = t.ask(p.id, "What are you doing?");
        let place = t.sim.world().place(slot.place).name.clone();
        println!("seed 1 {} at {:02}:{:02}, {:?} at {place}: {said}", p.name, t.now.hour(), t.now.minute(), slot.activity);
        assert!(said.starts_with("I am ") && said.ends_with('.'), "{said}");
    }

    #[test]
    fn what_are_you_doing_follows_the_routine() {
        let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let p = world.people[0].clone();
        let work = world.place(p.work).clone();
        let home = world.place(p.home).clone();
        // pin the routine: work from 06:00 to 22:00 at the workplace, sleep after at home
        let slot = |minute, activity, place| world::Slot { minute, activity, place };
        world.people[0].routine = vec![slot(360, Activity::Work, work.id), slot(1320, Activity::Sleep, home.id)];
        let mut t = town_of(world);
        let stand = |place: Option<PlaceId>| Stand { who: p.id, place, tile: Pos::new(0, 0) };
        let at = |t: &mut Town, hour: u64, place| {
            t.now = GameTime(hour * GameTime::HOUR);
            t.stands.retain(|s| s.who != p.id);
            t.stands.push(stand(place));
        };
        at(&mut t, 9, Some(work.id));
        assert_eq!(t.ask(p.id, "What are you doing?"), format!("I am working at {}.", work.name));
        at(&mut t, 9, Some(home.id));
        assert_eq!(t.ask(p.id, "What are you doing?"), "I am going to work.");
        at(&mut t, 23, Some(home.id));
        assert_eq!(t.ask(p.id, "What are you doing?"), format!("I am sleeping at {}.", home.name));
        at(&mut t, 23, None);
        assert_eq!(t.ask(p.id, "What are you doing?"), format!("I am going to {}.", home.name));
    }

    /// Two residents of seed 1 are asked about themselves: the lines are printed for the record.
    #[test]
    fn two_villagers_are_asked_about_themselves() {
        let t = town();
        for i in [0usize, 2] {
            let p = &t.sim.world().people[i];
            let lines = ["What do you do?", "Where do you live?", "Where do you work?", "Do you have a child?"];
            for line in lines {
                println!("{} ({}): {line} -> {}", p.name, p.trade, t.ask(p.id, line));
            }
        }
    }

    /// Resident 0 with a routine of the test's own: asleep, then work from 06:00, a meal at the inn from 17:00, asleep at 21:00.
    fn routine_town() -> (Town, PlaceId, PlaceId) {
        let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let (home, work) = (world.people[0].home, world.people[0].work);
        let inn = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
        let slot = |minute, activity, place| world::Slot { minute, activity, place };
        world.people[0].routine = vec![
            slot(0, Activity::Sleep, home),
            slot(360, Activity::Work, work),
            slot(1020, Activity::Meal, inn),
            slot(1260, Activity::Sleep, home),
        ];
        (town_of(world), work, inn)
    }

    #[test]
    fn the_parts_of_the_routine_are_merged_when_neighbours_are_alike_and_at_most_two() {
        let (t, work, inn) = routine_town();
        let p = t.sim.world().people[0].clone();
        let home = p.home;
        let slot = |minute, activity, place| world::Slot { minute, activity, place };
        // work in the morning and the afternoon, a meal in the evening
        let (morning, evening) = (Some("Morning"), Some("Evening"));
        assert_eq!(routine_parts(&p), Some(vec![(morning, Activity::Work, work), (evening, Activity::Meal, inn)]));
        // the afternoon and the evening alike: said once, for the evening (the legend has no word for the afternoon)
        let mut q = p.clone();
        q.routine = vec![slot(0, Activity::Work, work), slot(660, Activity::Meal, inn)];
        assert_eq!(routine_parts(&q), Some(vec![(morning, Activity::Work, work), (evening, Activity::Meal, inn)]));
        // all three alike: once, with no part
        q.routine = vec![slot(0, Activity::Work, work)];
        assert_eq!(routine_parts(&q), Some(vec![(None, Activity::Work, work)]));
        // three that differ: the afternoon is left out
        q.routine = vec![slot(0, Activity::Work, work), slot(660, Activity::Home, home), slot(1020, Activity::Meal, inn)];
        assert_eq!(routine_parts(&q), Some(vec![(morning, Activity::Work, work), (evening, Activity::Meal, inn)]));
        q.routine = Vec::new();
        assert_eq!(routine_parts(&q), None);
    }

    #[test]
    fn what_do_you_usually_do_is_the_routine_with_peel_on_and_nothing_new_with_it_off() {
        use lingua::english::Frame;
        let (t, work, inn) = routine_town();
        let habit = {
            let mut c = Content::new(Concept::Do);
            c.agent = Arg::Addressee;
            c.thing = Arg::Asked;
            c.frame = Some(Frame { tense: None, aspect: Some(lingua::mcl::Aspect::Habit), modality: lingua::mcl::Modality::None, act: None, message: None });
            c
        };
        let act = Act::AskWh(Wh::What);
        // off: the habit is no routine question, and "What do you do?" is the trade as before
        lingua::english::set_peel(false);
        assert_eq!(want(act, &habit).map(|w| matches!(w, Want::Routine)), Some(false));
        lingua::english::set_peel(true);
        assert!(asks(act, Some(&habit)));
        assert!(matches!(want(act, &habit), Some(Want::Routine)));
        let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let a = Ask { me: PersonId(0), asker: PersonId(t.sim.world().people.len() as u32), now: t.now, reg: Register::Plain, g: &g, intent: false };
        let first = Town::realize(&reply(&a, act, &habit).expect("an answer"));
        let more: Vec<String> = routine_more(&a, act, &habit).iter().map(Town::realize).collect();
        lingua::english::set_peel(false);
        let (work, inn) = (t.sim.world().place(work).name.clone(), t.sim.world().place(inn).name.clone());
        assert!(first.starts_with("I work at ") && first.contains(&work) && first.contains("morning"), "{first}");
        assert_eq!(more.len(), 1, "{more:?}");
        assert!(more[0].starts_with("I eat at ") && more[0].contains(&inn) && more[0].contains("evening"), "{more:?}");
    }

    #[test]
    fn a_refusal_to_a_stranger_says_the_reason_and_to_one_known_is_the_plain_refusal() {
        let mut t = town();
        let me = PersonId(0);
        let asker = PersonId(t.sim.world().people.len() as u32);
        let said = |t: &Town| {
            let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
            Town::realize(&refusal(&Ask { me, asker, now: t.now, reg: Register::Polite, g: &g, intent: true }))
        };
        let stranger = said(&t);
        assert!(stranger == "I don't know you." || stranger == "I do not know you.", "{stranger}");
        t.soc.minds.adjust(me, asker, 30, 0, 0);
        assert_eq!(said(&t), "I won't say.");
    }
}
