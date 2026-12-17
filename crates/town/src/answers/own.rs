//! Questions about the one asked, answered from what the world models of them (masterplan 4S4; docs/lingua.md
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
}

/// What a question wants to know of the one asked.
enum Want {
    /// "What do you do?": the trade, or the workplace when the trade has no word.
    Trade,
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
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[Concept::Baker, Concept::Smith, Concept::Farmer, Concept::Builder, Concept::Guard, Concept::Trader, Concept::Cook]) => {
            match c.thing {
                Arg::Thing { concept, .. } => Some(Want::IsTrade(concept)),
                _ => None,
            }
        }
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[Concept::Person, Concept::Man, Concept::Woman]) => Some(Want::IsPerson),
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && matches!(c.quality, Some(Quality::Old | Quality::Young)) => Some(Want::Age(c.quality)),
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee && c.quality.is_none() && thing_is(&c.thing, &[Concept::Well]) => Some(Want::Feel(Feel::Well)),
        (Act::AskIf, Concept::Be) if c.agent == Arg::Addressee => c.quality.and_then(feel_of).map(Want::Feel),
        (Act::AskWh(Wh::Why), Concept::Be) if c.agent == Arg::Addressee => c.quality.and_then(feel_of).map(Want::Why),
        (Act::AskIf, Concept::Want) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Eat]) => Some(Want::Feel(Feel::WantsFood)),
        (Act::AskIf, Concept::Need) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Food, Concept::Bread, Concept::Meal]) => Some(Want::Feel(Feel::NeedsFood)),
        (Act::AskIf, Concept::Want | Concept::Need) if c.agent == Arg::Addressee && thing_is(&c.thing, &[Concept::Rest, Concept::Sleep]) => Some(Want::Feel(Feel::Tired)),
        (Act::AskIf, Concept::Sleep) if c.agent == Arg::Addressee => Some(Want::Feel(Feel::SleptWell)),
        (Act::AskIf, Concept::WorkV) if c.agent == Arg::Addressee && c.place == Arg::None => Some(Want::WorksHere),
        (Act::AskWh(Wh::Where), Concept::Come) if c.agent == Arg::Addressee => Some(Want::Origin),
        (Act::AskWh(Wh::What), Concept::Do) if c.agent == Arg::Addressee && c.thing == Arg::Asked && c.ongoing => Some(Want::Doing),
        (Act::AskWh(Wh::What), Concept::Do) if c.agent == Arg::Addressee && c.thing == Arg::Asked => Some(Want::Trade),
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
        (Act::AskIf, Concept::Have)
            if c.agent == Arg::Addressee && matches!(c.patient, Arg::Thing { concept: Concept::Child | Concept::Family, .. }) =>
        {
            Some(Want::Family(matches!(c.patient, Arg::Thing { concept: Concept::Child, .. })))
        }
        _ => None,
    }
}

/// Whether the line is a question of this file's.
pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| want(act, c).is_some())
}

/// The concept of a person's trade, when the language has a word for it (as in `people.rs`).
fn trade_concept(trade: &str) -> Option<Concept> {
    Some(match trade {
        "baker" => Concept::Baker,
        "smith" => Concept::Smith,
        "farmer" => Concept::Farmer,
        "carpenter" => Concept::Builder,
        "warden" => Concept::Guard,
        "stallkeeper" => Concept::Trader,
        "cook" => Concept::Cook,
        _ => return None,
    })
}

/// "I live at X.", "I sleep at X.", "I work at X.": the predicate, with the place of the one asked.
fn at(a: &Ask, pred: Concept, place: Np) -> SpeechPlan {
    Say::new(Act::Assert, pred).agent(Np::Speaker).place(place).register(a.reg).said()
}

/// "I am a builder.": the trade of the one asked, or else where they work.
fn trade(a: &Ask) -> SpeechPlan {
    let world = a.g.sim.world();
    let p = &world.people[a.me.index()];
    match trade_concept(&p.trade) {
        Some(c) => Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(c)).register(a.reg).said(),
        None => at(a, Concept::WorkV, Np::Name(world.place(p.work).name.clone())),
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
            return Some(Say::new(Act::Assert, Concept::Go).agent(Np::Speaker).place(Np::Bare(Concept::Work)).ongoing().register(a.reg).said());
        }
        _ => Concept::Go,
    };
    Some(Say::new(Act::Assert, pred).agent(Np::Speaker).ongoing().place(Np::Name(place.name.clone())).register(a.reg).said())
}

/// "I won't say." (kin beyond the household, a likes and years are not in the world, so they are not told).
fn refuse_kin(_a: &Ask) -> SpeechPlan {
    Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said()
}

/// "I am a smith." or "I am not a baker.": the trade the world holds against the one asked about.
fn is_trade(a: &Ask, asked: Concept) -> SpeechPlan {
    let world = a.g.sim.world();
    let mine = trade_concept(&world.people[a.me.index()].trade);
    Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(asked)).negated(mine != Some(asked)).register(a.reg).said()
}

/// A kept private thing: said as "I won't say." by the reserved, who give the asker little until they know them.
fn withhold(a: &Ask, me: &Me) -> Option<SpeechPlan> {
    (me.reserved() && me.familiarity < 25).then(|| refuse_kin(a))
}

/// "I am 41 years old.", "I am 41.", "I am old.": the age the world holds (`Person::age`), in the wording
/// the resident's character and a seeded draw pick; the reserved give it only to those they know.
/// The age is said as a name because the language has no number of years (the realizer words "41 things").
fn age(a: &Ask, asked: Option<Quality>) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if let Some(p) = withhold(a, &me) {
        return Some(p);
    }
    let years = |text: String| Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::Name(text)).register(a.reg).said();
    let verdict = |q: Quality, yes: bool| Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(q).negated(!yes).register(a.reg).said();
    let n = draw(a.g, a.me, a.asker, a.now, 1, 2);
    Some(match asked {
        // "Are you old?": a plain yes or no at the same marks as the lab's residents (55 and over, 28 and under).
        Some(Quality::Old) if n == 0 => verdict(Quality::Old, me.age >= 55),
        Some(Quality::Young) if n == 0 => verdict(Quality::Young, me.age <= 28),
        _ if n == 1 && !me.talkative() => years(me.age.to_string()),
        _ => years(format!("{} years old", me.age)),
    })
}

/// Where one is from: the world holds no birthplace, only where one lives, so that is what is said (true),
/// or nothing, for the reserved. "I was born here." is never said: nothing in the world says it.
fn origin(a: &Ask) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if me.reserved() {
        return Some(refuse_kin(a));
    }
    let world = a.g.sim.world();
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

/// Kin: "I have a child." when a child shares the home, else "I have a spouse.", "I have a parent." or "I have a
/// sibling." for the first of those that does, and "I don't have a family." when none do; for "Do you have a child?" without one, "I don't have children.". A world with no
/// bios (a test town) holds only the household, told as before: "I live at X with A and B."
fn family(a: &Ask, child: bool) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if let Some(p) = withhold(a, &me) {
        return Some(p);
    }
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    if let Some(bio) = world.bio(a.me) {
        let have = || Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).register(a.reg);
        let has_child = bio.kin.iter().any(|&(_, k)| k == Kin::Child);
        return Some(if has_child {
            have().thing(Np::A(Concept::Child)).said()
        } else if child {
            have().thing(Np::Bare(Concept::Child)).no().said()
        } else if let Some(k) = [(Kin::Spouse, Concept::Spouse), (Kin::Parent, Concept::Parent), (Kin::Sibling, Concept::Sibling)]
            .into_iter()
            .find(|(k, _)| bio.kin.iter().any(|&(_, o)| o == *k))
        {
            have().thing(Np::A(k.1)).said()
        } else {
            no_family(a.reg)?
        });
    }
    let home = world.place(p.home).name.clone();
    let mates: Vec<&str> = world.people.iter().filter(|o| o.home == p.home && o.id != p.id).map(|o| o.name.as_str()).take(3).collect();
    let place = match mates.as_slice() {
        [] => format!("{home} alone"),
        [one] => format!("{home} with {one}"),
        [first @ .., last] => format!("{home} with {} and {last}", first.join(", ")),
    };
    Some(at(a, Concept::Live, Np::Name(place)))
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
        Want::Origin => origin(a)?,
        Want::Family(child) => family(a, child)?,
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
        /// What `me` says when `line` is said to them: the answer of this file, or "(not a question of this file)".
        fn ask(&self, me: PersonId, line: &str) -> String {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None };
            let analysis = Engine.analyze(line, &LanguageContext::everything());
            let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
            let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g };
            match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
                // a native says every concept of the language ("I like bread."), as `speech::start_vocab` gives them,
                // with the composer the town words its lines with (the switch is read as the town reads it)
                Some(p) => {
                    crate::answer::old_composer();
                    let mut every = Concept::every();
                    every.sort();
                    every.dedup();
                    let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
                    Engine.realize(&p, &cx).text
                }
                None => "(not a question of this file)".to_string(),
            }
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
                    "carpenter" => "builder",
                    "smith" => "smith",
                    "farmer" => "farmer",
                    "warden" => "guard",
                    "stallkeeper" => "trader",
                    "cook" => "cook",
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
    fn what_do_you_do_is_the_workplace_when_the_trade_has_no_word() {
        let t = town();
        let host = t.sim.world().people.iter().find(|p| trade_concept(&p.trade).is_none()).expect("a trade without a word");
        let work = t.sim.world().place(host.work).name.clone();
        assert_eq!(t.ask(host.id, "What do you do?"), format!("I work at {work}."), "trade {}", host.trade);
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
}

