//! Questions about people, answered from what the listener knows of them (masterplan 4S3;
//! docs/lingua.md 13.6): who someone is, whether they are known, what is thought of them.
//! Only the names of people the listener has met (a familiarity above zero, as in `place.rs`) are
//! read from the world; the rest is the listener's own relation to the person (liking, familiarity)
//! and the claims they hold: the trade, workplace and home, and what the person did.
//!
//! How much is told depends on the listener's trust in the asker (`Relation::trust`, -100 to
//! 100): below `GUARDED_BELOW` (0) an opinion is refused ("I won't say."); from there to
//! `OPEN_AT` (40) it is guarded and holds nothing back but the real thing ("Tom is fine.");
//! from `OPEN_AT` up it is what is held: a deed (a theft held with 50 percent confidence is
//! told with its reason), else liking (20 or more: good; -20 or less: not good), else "fine".
//! "Who is" tells the trade at any trust and, from `OPEN_AT`, where the person works.
//!
//! "What do you think of X?", "What do you think about X?", "Do you like X?" and "What is X like?" are
//! read as the request to tell the opinion of X, so they get the answer of "Tell me about X." (the
//! three ways of asking are one test). Gaps, for the language lane: the reader gives no reading for
//! "Do you trust X?" (no predicate of trust) or "Is X a good man?" (no quality of a person), so those
//! are not answered; an answer is one clause (no "; she lives by the well"); the people have no sex in
//! the world, so no "he" or "she" is chosen, and the answer says "I won't say." where the plan
//! would say "I would rather not say."
use kernel::{GameTime, PersonId};
use super::Said;
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Quality, Register, Time};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};
use lingua::mcl::{Ent, Node, Role};
use world::{Who, Stuff, Moment};

use crate::speech::Ground;

mod held;
mod likes;
mod manner;
#[cfg_attr(not(test), allow(unused_imports))]
pub(crate) use manner::keeps_verb;
pub(crate) use held::{also_held, family, held_node, home_held};
pub(crate) use likes::likes;
use likes::likes_asker;

/// Trust in the asker from which an opinion is told as it is held.
pub const OPEN_AT: i8 = 40;
/// Trust in the asker below which an opinion is refused.
pub const GUARDED_BELOW: i8 = 0;
/// Familiarity from which a person is known well.
pub const WELL_AT: u8 = 60;
/// Confidence in percent from which a held deed is told.
const HELD_AT: u32 = 50;

/// The most people of a house named in one sentence.
const MOST_NAMED: usize = 3;
/// Liking from which (or, negated, below which) a person is called good (or not good).
pub const LIKED_AT: i8 = 20;

/// How openly the resident tells of a person to one who asks: by the trust it has in the asker.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tells {
    /// What is held is told.
    Openly,
    /// Only "Fine" is told; nothing held.
    Guarded,
    /// The opinion is refused.
    Not,
}

/// Refused below `GUARDED_BELOW`, guarded below `OPEN_AT`, open otherwise.
pub fn tells(trust: i8) -> Tells {
    if trust < GUARDED_BELOW {
        Tells::Not
    } else if trust < OPEN_AT {
        Tells::Guarded
    } else {
        Tells::Openly
    }
}

/// The one asked, the asker and the moment.
pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
}

/// What a question wants.
enum Want {
    Who(String),
    Know(String),
    /// "Do you know the baker?": a kind of person, by trade.
    KnowTrade(Concept),
    Opinion(String),
    /// "Do you like Fana?"
    Likes(String),
    /// "Do you like me?"
    LikesAsker,
    /// "Who is the smith?": the one of a trade.
    WhoTrade(Concept),
    /// "Who lives here?", "Who lives at the well?": the residents of the place meant.
    LivesAt(Arg, Option<lingua::mcl::Message>),
    /// "Who lives with you?": the listener's household.
    Household,
    /// "What do people say about me?", "What have you heard about me?": what others told of the asker.
    Gossip,
    /// "Does Alta have a family?": the kin of a named person, or of their family as a whole.
    Kin(String, Concept),
}

/// Whether a line asks after what is said of the speaker: "What do people say about me?" (a say, with others as the agent) or
/// "What have you heard about me?" (a hear, the addressee as the agent), the speaker the topic.
fn gossip_about_speaker(c: &Content) -> bool {
    let about = [&c.thing, &c.patient, &c.owner, &c.place].iter().any(|x| **x == Arg::Speaker);
    let by_others = match c.pred {
        Concept::Say => !matches!(c.agent, Arg::Speaker | Arg::Addressee),
        Concept::Hear => c.agent == Arg::Addressee,
        _ => false,
    };
    about && by_others
}

/// The trade asked after in "Who is the smith?": the reader gives that line as a message alone (who is asked, the
/// trade as what they are), with no argument in the content.
fn trade_in_message(c: &Content) -> Option<Concept> {
    let m = c.frame.as_ref()?.message.as_deref()?;
    let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
    let node = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(id.0 as usize));
    if !matches!(node(Role::Theme), Some(Node::En(Ent::Asked))) {
        return None;
    }
    match node(Role::Quality) {
        Some(Node::En(Ent::Desc { concept, .. })) => lingua::concepts::from_mcl(*concept).filter(|c| trade_name(*c).is_some()),
        _ => None,
    }
}

fn want(act: Act, c: &Content) -> Option<Want> {
    if let (Act::AskWh(Wh::Who), Some(trade)) = (act, trade_in_message(c)) {
        return Some(Want::WhoTrade(trade));
    }
    match (act, &c.pred) {
        (Act::AskWh(Wh::What), Concept::Say | Concept::Hear) if gossip_about_speaker(c) => Some(Want::Gossip),
        // "What do you know about Fana?": who they are, to the listener.
        (Act::AskWh(Wh::What), Concept::Know) if c.agent == Arg::Addressee => [&c.patient, &c.thing, &c.owner, &c.place].into_iter().find_map(|x| match x {
            Arg::Name(n) => Some(Want::Who(n.clone())),
            _ => None,
        }),
        (Act::AskWh(Wh::Who), Concept::Be) if c.thing == Arg::Asked => match &c.agent {
            Arg::Name(n) => Some(Want::Who(n.clone())),
            Arg::Thing { concept, .. } if trade_name(*concept).is_some() => Some(Want::WhoTrade(*concept)),
            _ => None,
        },
        // "Who is a smith?" is read as a name with the trade as its owner.
        (Act::AskWh(Wh::Who), Concept::Name) if c.thing == Arg::Asked => match &c.owner {
            Arg::Thing { concept, .. } if trade_name(*concept).is_some() => Some(Want::WhoTrade(*concept)),
            _ => None,
        },
        (Act::AskWh(Wh::Who), Concept::Live) if c.agent == Arg::Asked && [&c.place, &c.patient, &c.thing].into_iter().any(|x| *x == Arg::Addressee) => Some(Want::Household),
        (Act::AskWh(Wh::Who), Concept::Live) if c.agent == Arg::Asked => Some(Want::LivesAt(c.place.clone(), c.frame.as_ref().and_then(|f| f.message.as_deref().cloned()))),
        (Act::AskIf, Concept::Meet) if c.agent == Arg::Addressee && c.time == Time::Earlier && !c.neg => match &c.patient {
            Arg::Name(name) => Some(Want::Know(name.clone())),
            _ => None,
        },
        (Act::AskIf, Concept::Have) => match (&c.agent, [&c.thing, &c.patient].into_iter().find_map(|x| match x {
            Arg::Thing { concept: k, .. } if matches!(k.kin(), Concept::Family | Concept::Spouse | Concept::Child | Concept::Parent | Concept::Sibling) => Some(k.kin()),
            _ => None,
        })) {
            (Arg::Name(n), Some(kin)) => Some(Want::Kin(n.clone(), kin)),
            _ => None,
        },
        (Act::AskIf, Concept::Know) if c.agent == Arg::Addressee => match &c.patient {
            Arg::Name(n) => Some(Want::Know(n.clone())),
            Arg::Thing { concept, .. } if trade_name(*concept).is_some() => Some(Want::KnowTrade(*concept)),
            _ => None,
        },
        // "Do you like Kan?", "Do you like me?": a liking of a person, not an opinion of them.
        (Act::AskIf, Concept::Like) if c.agent == Arg::Addressee => match (&c.patient, &c.thing) {
            (Arg::Name(n), _) => Some(Want::Likes(n.clone())),
            (Arg::Speaker, _) | (_, Arg::Speaker) => Some(Want::LikesAsker),
            _ => None,
        },
        (Act::Request, Concept::Tell) if c.agent == Arg::Addressee && c.patient == Arg::Speaker => match &c.thing {
            Arg::Name(n) => Some(Want::Opinion(n.clone())),
            _ => None,
        },
        _ => None,
    }
}

/// Whether the line is a question of this file's.
pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| want(act, c).is_some())
}

pub(super) fn trade_concept_wide(trade: &str) -> Option<Concept> {
    crate::concepts::eng_of_trade(trade).filter(|&c| c != Concept::Newcomer)
}

fn trade_name(c: Concept) -> Option<&'static str> {
    crate::concepts::trades_of_mcl(c.mcl()).first().copied().filter(|&t| trade_concept_wide(t) == Some(c))
}

fn item_concept(t: Stuff) -> Option<Concept> {
    match t {
        Stuff::Coins(_) => Some(Concept::Coin),
        Stuff::Item(i) => world::items::Item::ALL
            .get(usize::from(i))
            .and_then(|&it| lingua::concepts::from_mcl(crate::concepts::mcl_of_item(it))),
        _ => None,
    }
}

/// The person a name means to the listener: one they have met.
fn met(a: &Ask, name: &str) -> Option<PersonId> {
    let g = a.g;
    crate::hear::met(&g.sim.world().people, &g.soc.minds, a.me)(name).filter(|&p| p != a.me)
}

/// "I don't know X." (the name as it was asked: it is all the listener has).
fn strange(a: &Ask, name: &str) -> SpeechPlan {
    if let Some(which) = super::which::ask(a.g, a.me, name, a.reg) {
        return which;
    }
    // Asked by name of oneself: "I am Elna."
    if let Some(own) = a.g.sim.world().people.get(a.me.index()).filter(|p| p.name == name || p.name.split_whitespace().next() == Some(name)) {
        return Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::Name(own.name.clone())).register(a.reg).said();
    }
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(name.to_string())).no().register(a.reg).said()
}

/// The trade of a person: the listener's own from its life, of another what it holds.
fn trade_of(a: &Ask, who: PersonId) -> Option<Concept> {
    let c = if who == a.me {
        a.g.sim.world().people.get(who.index()).and_then(|p| trade_concept_wide(&p.trade))
    } else {
        match held_node(a.g, a.me, who, "Be", Role::Quality)?.1 {
            Node::En(Ent::Desc { concept, .. }) => lingua::concepts::from_mcl(*concept),
            _ => None,
        }
    };
    c.filter(|c| trade_name(*c).is_some())
}

fn who_is(a: &Ask, name: &str) -> SpeechPlan {
    let Some(who) = met(a, name) else { return strange(a, name) };
    let world = a.g.sim.world();
    let p = &world.people[who.index()];
    let home = home_held(a, who).and_then(|h| match h.claim.gist().place {
        lingua::mcl::gist::Site::At(pl) => Some(pl),
        _ => None,
    });
    let mut say = Say::new(Act::Assert, Concept::Be).agent(Np::Name(p.name.clone())).register(a.reg);
    match trade_of(a, who) {
        Some(c) => {
            let alone = world
                .people
                .iter()
                .filter(|q| (q.id == a.me || q.id == who || a.g.soc.minds.relation(a.me, q.id).familiarity > 0) && trade_of(a, q.id) == Some(c))
                .count()
                == 1;
            say = say.thing(if alone { Np::The(c) } else { Np::A(c) });
            // Where they work is told to one the listener trusts.
            if a.g.soc.minds.relation(a.me, a.asker).trust >= OPEN_AT {
                let work = held_node(a.g, a.me, who, "Labour", Role::Place).and_then(|(_, n)| match n {
                    Node::En(Ent::Place(id)) => world.places.iter().find(|x| x.id.0 == *id),
                    _ => None,
                });
                if let Some(work) = work {
                    say = say.place(Np::Name(work.name.clone()));
                }
            }
        }
        // No trade held: the home, else that the listener knows them.
        None => {
            say = match home {
                Some(pl) => Say::new(Act::Assert, Concept::Live).agent(Np::Name(p.name.clone())).register(a.reg).place(Np::Name(world.place(pl).name.clone())),
                None => Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(p.name.clone())).register(a.reg),
            };
        }
    }
    say.said()
}

/// The person of a trade whom the listener has met (not the listener), the best known first (the most familiar; of
/// equal familiarity, the lower id).
fn best_known_of(a: &Ask, c: Concept) -> Option<PersonId> {
    let world = a.g.sim.world();
    let trade = trade_name(c).unwrap_or("");
    world
        .people
        .iter()
        .filter(|p| p.trade == trade && p.id != a.me)
        .map(|p| (a.g.soc.minds.relation(a.me, p.id).familiarity, std::cmp::Reverse(p.id)))
        .filter(|(f, _)| *f > 0)
        .max_by_key(|(f, r)| (*f, *r))
        .map(|(_, std::cmp::Reverse(id))| id)
}

/// "Do you know the baker?": a person of the trade whom the listener has met, the best known first.
fn do_you_know_trade(a: &Ask, c: Concept) -> SpeechPlan {
    match best_known_of(a, c) {
        // who the smith is is plain to one who knows any: the name is said without doubt
        Some(who) => {
            let name = a.g.sim.world().people[who.index()].name.clone();
            Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(name)).certainty(Certainty::Sure).register(a.reg).said()
        }
        None => {
            Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::The(c)).no().register(a.reg).said()
        }
    }
}

/// "Who is the smith?": the listener, when they have the trade, is the one ("I am the smith."); else the best known
/// person of it ("The smith is Alta Garr."); none known, what `do_you_know_trade` says.
fn who_has_trade(a: &Ask, c: Concept) -> SpeechPlan {
    let trade = trade_name(c).unwrap_or("");
    if a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.trade == trade) {
        return Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::The(c)).register(a.reg).said();
    }
    match best_known_of(a, c) {
        Some(who) => {
            let name = a.g.sim.world().people[who.index()].name.clone();
            Say::new(Act::Assert, Concept::Be).agent(Np::The(c)).thing(Np::Name(name)).register(a.reg).said()
        }
        None => do_you_know_trade(a, c),
    }
}

/// "Who lives here?": the residents whose home, as the listener holds it, is the place meant. The lowest id is named, the
/// listener only when no one else lives there; at a house nobody held is not knowing, elsewhere "nobody".
fn lives_at(a: &Ask, asked: &Arg, line: Option<&lingua::mcl::Message>) -> SpeechPlan {
    let world = a.g.sim.world();
    let stands = a.g.stands.iter().find(|s| s.who == a.me).and_then(|s| s.place);
    let place = match asked {
        // "the Brantham house"
        _ if line.is_some_and(|m| house_named(world, m).is_some()) => line.and_then(|m| house_named(world, m)),
        // "that house" points at one the listener cannot see pointed at: it asks which.
        Arg::Thing { concept: Concept::Home, det: lingua::marks::Det::That | lingua::marks::Det::The, .. } => return lingua::say::which_of(Concept::Place, a.reg),
        // "there" with nothing bound to it names no place
        Arg::Unknown => return lingua::say::which_of(Concept::Place, a.reg),
        // with nowhere stood in there is no "here" to mean
        Arg::None if stands.is_none() => return lingua::say::which_of(Concept::Place, a.reg),
        Arg::None => stands,
        _ => {
            let at = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
            match super::place::meant(&at, asked) {
                Some(p) => Some(p),
                None => return crate::answers::nonanswer::not_known(None, a.reg),
            }
        }
    };
    let lives = |p: &world::Person, pl: kernel::PlaceId| {
        if p.id == a.me {
            p.home == pl
        } else {
            home_held(a, p.id).is_some_and(|h| h.claim.gist().place == lingua::mcl::gist::Site::At(pl))
        }
    };
    let mut here: Vec<_> = place.map_or(Vec::new(), |pl| world.people.iter().filter(|p| lives(p, pl)).collect());
    here.sort_by_key(|p| p.id);
    let say = |agent: Np| {
        let s = Say::new(Act::Assert, Concept::Live).agent(agent).register(a.reg);
        match place {
            Some(pl) => s.place(Np::Name(world.place(pl).name.clone())),
            None => s,
        }
    };
    let mut others = here.iter().filter(|p| p.id != a.me).take(MOST_NAMED).map(|p| say(Np::Name(p.name.clone())));
    match others.next() {
        // the household one belongs to is told as one's own
        Some(_) if here.iter().any(|p| p.id == a.me) => household(a),
        Some(first) => {
            let rest: Vec<Say> = others.collect();
            if rest.is_empty() { first.said() } else { first.link(lingua::mcl::Op::And, rest, None).said() }
        }
        None if here.iter().any(|p| p.id == a.me) => say(Np::Speaker).said(),
        // A house is someone's: holding nobody's home there is not knowing who, never that nobody does.
        None if place.is_some_and(|pl| world.place(pl).kind == world::PlaceKind::Home) => crate::answers::nonanswer::not_known(None, a.reg),
        None => say(Np::Name("nobody".to_string())).said(),
    }
}

/// The house a question of who lives somewhere names by its family.
fn house_named(world: &world::World, m: &lingua::mcl::Message) -> Option<kernel::PlaceId> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Place)?;
    let Node::En(Ent::Desc { concept, of: Some(of), given: true, .. }) = m.nodes.get(usize::from(id.0))? else { return None };
    crate::hear::spots::described(&world.places, m, *concept, Some(*of))
}

/// "Who lives with you?": the names of the household, or that one lives alone; kept back as other matters of kin are.
fn household(a: &Ask) -> SpeechPlan {
    let own = super::own::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    super::own::housemates(&own).map_or_else(|| crate::answers::nonanswer::not_told(a.me, a.asker, a.g), |names| lingua::response::Response::Housemates(names).plan(a.reg))
}

fn do_you_know(a: &Ask, name: &str) -> SpeechPlan {
    let Some(who) = met(a, name) else { return strange(a, name) };
    let p = &a.g.sim.world().people[who.index()];
    let r = a.g.soc.minds.relation(a.me, who);
    // Well known is said as it is; a face met is "I think I know ...".
    let certainty = if r.familiarity >= WELL_AT { Certainty::Sure } else { Certainty::Think };
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(p.name.clone())).certainty(certainty).register(a.reg).said()
}

/// A deed held of `who`: the clause that tells it, whether it speaks well of them, and the day.
fn deed_held(a: &Ask, who: PersonId) -> Option<(&'static str, Option<Say>)> {
    let g = a.g;
    let today = a.now.day() as u32;
    let world = g.sim.world();
    let name = |r: Who| -> Option<Np> {
        match r {
            Who::Person(p) if p == a.me => Some(Np::Speaker),
            Who::Person(p) if p == a.asker => Some(Np::Addressee),
            Who::Person(p) => world.people.get(p.index()).map(|q| Np::Name(q.name.clone())),
            _ => None,
        }
    };
    let mut best: Option<((bool, u32), &'static str, Option<Say>)> = None;
    for h in g.soc.minds.all_held(a.me) {
        let f = *h.claim.gist();
        if f.agent != Who::Person(who) || !f.asserts() || u32::from(h.confidence.0) * 100 / 65_535 < HELD_AT {
            continue;
        }
        let bad = matches!(f.verb, "Steal" | "Attack" | "Kill" | "Insult" | "Lie" | "BreakPromise" | "Trespass");
        let good = matches!(f.verb, "Give" | "Aid");
        if !bad && !good {
            continue;
        }
        let day = match f.time {
            Moment::Day(d) | Moment::About(d) => d,
            _ => 0,
        };
        // The deed as a clause, when the language has the words for it.
        let told = match f.verb {
            "Steal" => item_concept(f.thing).map(|c| {
                // A judgement rests on what is held, seen or not: the theft keeps its own word (`Steal`).
                let mut k = Say::new(Act::Assert, Concept::Steal).agent(Np::They).thing(Np::Bare(c));
                if let Some(o) = name(f.patient) {
                    k = k.owner(o);
                }
                k.time(match day {
                    d if d == today && d > 0 => Time::Today,
                    d if d > 0 && d + 1 == today => Time::Yesterday,
                    d if d > 0 => u8::try_from(today.saturating_sub(d)).map_or(Time::Earlier, Time::Ago),
                    _ => Time::None,
                })
            }),
            _ => None,
        };
        // A deed the language can tell outweighs one it cannot; then the latest.
        let rank = (told.is_some(), day);
        if best.as_ref().is_none_or(|(r, ..)| rank >= *r) {
            best = Some((rank, f.verb, told));
        }
    }
    best.map(|(_, v, k)| (v, k))
}

/// What the listener thinks of `who`, told to `a.asker` as far as their trust allows.
fn opinion(a: &Ask, name: &str) -> SpeechPlan {
    let Some(who) = met(a, name) else { return strange(a, name) };
    let world = a.g.sim.world();
    let subject = world.people[who.index()].name.clone();
    let open = tells(a.g.soc.minds.relation(a.me, a.asker).trust);
    if open == Tells::Not {
        let why = super::own::why_not(a.me, a.asker, a.g);
        return Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).because(why).register(Register::Polite).said();
    }
    let be = |q: Quality, neg: bool| Say::new(Act::Assert, Concept::Be).agent(Np::Name(subject.clone())).quality(q).negated(neg).register(a.reg).said();
    if open == Tells::Guarded {
        // Guarded: no deed and no reproach is told.
        return manner::manner(a, who, false).unwrap_or_else(|| who_is(a, name));
    }
    let liking = a.g.soc.minds.relation(a.me, who).liking;
    let mut k = Say::new(Act::Assert, Concept::Be).agent(Np::Name(subject.clone())).quality(Quality::Good);
    match deed_held(a, who) {
        Some(("Give" | "Aid", told)) => {
            if let Some(t) = told {
                k = k.because(t);
            }
        }
        Some((_, told)) => {
            k = k.no();
            if let Some(t) = told {
                k = k.because(t);
            }
        }
        None => {
            return manner::manner(a, who, true).unwrap_or_else(|| match liking {
                l if l >= LIKED_AT => be(Quality::Good, false),
                l if l <= -LIKED_AT => be(Quality::Good, true),
                _ => who_is(a, name),
            })
        }
    }
    k.certainty(Certainty::Sure).register(a.reg).said()
}

/// What others told the resident of the asker: a held belief in which the asker takes part, told by someone else (not the asker, not
/// the resident), the newest day first and then the most confident, with the claim itself last so that the order is total. An
/// opinion is named by the one who holds it (`via`), not by the one who passed it on.
fn gossip_held<'a>(a: &'a Ask) -> Vec<(&'a know::Held, PersonId)> {
    let mut out: Vec<(&know::Held, PersonId)> = crate::answers::hush::held_of(&a.g.soc.minds, a.me)
        .filter(|h| h.claim.involves(a.asker) && h.claim.is_fact())
        .filter_map(|h| {
            let source = if h.evidence == world::Evidence::Opinion { h.via.or(h.teller) } else { h.teller }?;
            (source != a.asker && source != a.me && h.teller != Some(a.asker)).then_some((h, source))
        })
        .collect();
    out.sort_by(|x, y| {
        (y.0.acquired, y.0.confidence).cmp(&(x.0.acquired, x.0.confidence)).then_with(|| x.0.claim.cmp(&y.0.claim))
    });
    out
}

/// Whether the line is the question of what is said of the asker and the resident holds nothing of it: the answer then rests
/// on "nothing held", not on anything told.
pub fn gossip_empty(a: &Ask, act: Act, c: &Content) -> bool {
    matches!(want(act, c), Some(Want::Gossip)) && gossip_plan(a).is_none()
}

/// The first held telling that the language can word, as a report with the source's name: "Alta said that you stole the bread."
/// (a report of an accusation keeps the theft; it is not narrated by the general view of taking).
fn gossip_plan(a: &Ask) -> Option<SpeechPlan> {
    let news = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    gossip_held(a).into_iter().find_map(|(h, source)| {
        let said = super::news::event(&news, h.claim.gist())?;
        let name = a.g.sim.world().people.get(source.index())?.name.clone();
        Some(said.said_by(Np::Name(name)).certainty(Certainty::Sure).register(a.reg).said())
    })
}

/// "What do people say about me?": what was told of the asker by another, or that nobody says much.
fn gossip(a: &Ask) -> SpeechPlan {
    gossip_plan(a).unwrap_or_else(|| lingua::response::Response::NobodySays.plan(a.reg))
}

/// The plan of the answer to a question of this file's (`asks`), or none when it is not one.
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    reply_with(a, act, c, None)
}

/// As `reply`; with `ladder` (`Some(last line said)`) a person not met is not a bare "I don't know": the ladder of
/// answers/fallback.rs goes on (where they were seen, who would know).
pub fn reply_with(a: &Ask, act: Act, c: &Content, ladder: Option<Option<&SpeechPlan>>) -> Option<SpeechPlan> {
    let w = want(act, c)?;
    if let Some(again) = ladder {
        let name = match &w {
            Want::Who(n) | Want::Know(n) | Want::Opinion(n) | Want::Likes(n) | Want::Kin(n, _) => Some(n),
            Want::KnowTrade(_) | Want::WhoTrade(_) | Want::LivesAt(..) | Want::Household | Want::Gossip | Want::LikesAsker => None,
        };
        if let Some(n) = name.filter(|n| met(a, n).is_none()) {
            let lad = super::fallback::Lad { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, again };
            let answer = super::fallback::ladder(&lad, act, Some(c));
            return Some(if answer.certainty == Certainty::DontKnow { strange(a, n) } else { answer });
        }
    }
    Some(match w {
        Want::Who(n) => who_is(a, &n),
        Want::Know(n) => do_you_know(a, &n),
        Want::KnowTrade(c) => do_you_know_trade(a, c),
        Want::Opinion(n) => opinion(a, &n),
        Want::Likes(n) => likes(a, &n),
        Want::LikesAsker => likes_asker(a),
        Want::WhoTrade(c) => who_has_trade(a, c),
        Want::LivesAt(place, line) => lives_at(a, &place, line.as_ref()),
        Want::Household => household(a),
        Want::Kin(n, kin) => held::family(a, &n, kin),
        Want::Gossip => gossip(a),
    })
}

#[cfg(test)]
mod tests;


