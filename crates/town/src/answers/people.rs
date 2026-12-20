//! Questions about people, answered from what the listener knows of them (packet 4S3;
//! docs/lingua.md#turn-path): who someone is, whether they are known, what is thought of them.
//! Nothing is read from the world but the names and trades of people the listener has met (a
//! familiarity above zero, as in `place.rs`); the rest is the listener's own relation to the
//! person (liking, familiarity) and the claims they hold of what the person did.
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
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Content, Quality, Register, SpeechPlan, Time, Wh};
use world::{Who, Stuff, Moment};

use crate::speech::Ground;

/// Trust in the asker from which an opinion is told as it is held.
pub const OPEN_AT: i8 = 40;
/// Trust in the asker below which an opinion is refused.
pub const GUARDED_BELOW: i8 = 0;
/// Familiarity from which a person is known well.
pub const WELL_AT: u8 = 60;
/// Confidence in percent from which a held deed is told.
const HELD_AT: u32 = 50;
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
    /// "Who is the smith?": the one of a trade.
    WhoTrade(Concept),
    /// "Who lives here?": the residents of the place the listener stands in.
    LivesHere,
    /// "What do people say about me?", "What have you heard about me?": what others told of the asker.
    Gossip,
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
    use lingua::mcl::{Ent, Node, Role};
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
        (Act::AskWh(Wh::Who), Concept::Live) if c.agent == Arg::Asked => Some(Want::LivesHere),
        (Act::AskIf, Concept::Meet) if c.agent == Arg::Addressee && c.time == Time::Earlier && !c.neg => match &c.patient {
            Arg::Name(name) => Some(Want::Know(name.clone())),
            _ => None,
        },
        (Act::AskIf, Concept::Know) if c.agent == Arg::Addressee => match &c.patient {
            Arg::Name(n) => Some(Want::Know(n.clone())),
            Arg::Thing { concept, .. } if trade_name(*concept).is_some() => Some(Want::KnowTrade(*concept)),
            _ => None,
        },
        // "Do you like Kan?": since the verb Like is read, a person asked about is an opinion question.
        (Act::AskIf, Concept::Like) if c.agent == Arg::Addressee => match &c.patient {
            Arg::Name(n) => Some(Want::Opinion(n.clone())),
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

fn trade_concept(trade: &str) -> Option<Concept> {
    crate::concepts::eng_of_trade(trade).filter(|c| {
        matches!(
            c,
            Concept::Baker
                | Concept::Smith
                | Concept::Farmer
                | Concept::Builder
                | Concept::Guard
                | Concept::Trader
                | Concept::Cook
        )
    })
}

fn trade_concept_wide(trade: &str) -> Option<Concept> {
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
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(name.to_string())).no().register(a.reg).said()
}

fn has_wide_claims(a: &Ask) -> bool {
    a.g.soc.minds.held_of(a.me).iter().any(|h| h.claim.is_wide())
}

fn who_is(a: &Ask, name: &str) -> SpeechPlan {
    let Some(who) = met(a, name) else { return strange(a, name) };
    let world = a.g.sim.world();
    let p = &world.people[who.index()];
    let wide = has_wide_claims(a);
    let tc = if wide { trade_concept_wide(&p.trade) } else { trade_concept(&p.trade) };
    let mut say = Say::new(Act::Assert, Concept::Be).agent(Np::Name(p.name.clone())).register(a.reg);
    match tc {
        Some(c) => {
            let alone = if wide {
                world
                    .people
                    .iter()
                    .filter(|q| {
                        q.trade == p.trade
                            && (q.id == a.me || q.id == who || a.g.soc.minds.relation(a.me, q.id).familiarity > 0)
                    })
                    .count()
                    == 1
            } else {
                world.people.iter().filter(|q| q.trade == p.trade).count() == 1
            };
            say = say.thing(if alone { Np::The(c) } else { Np::A(c) });
            // Where they work is told to one the listener trusts.
            if a.g.soc.minds.relation(a.me, a.asker).trust >= OPEN_AT {
                say = say.place(Np::Name(world.place(p.work).name.clone()));
            }
        }
        // A trade without a word: the home, as far as it is known.
        None => {
            say = Say::new(Act::Assert, Concept::Live).agent(Np::Name(p.name.clone())).register(a.reg).place(Np::Name(world.place(p.home).name.clone()));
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
        Some(who) => do_you_know(a, &a.g.sim.world().people[who.index()].name),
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

/// "Who lives here?": the residents whose home is the place the listener stands in. The lowest id is named, the
/// listener only when no one else lives there; nobody (or no known place) is "nobody".
fn lives_here(a: &Ask) -> SpeechPlan {
    let world = a.g.sim.world();
    let place = a.g.stands.iter().find(|s| s.who == a.me).and_then(|s| s.place);
    let mut here: Vec<_> = place.map_or(Vec::new(), |pl| world.people.iter().filter(|p| p.home == pl).collect());
    here.sort_by_key(|p| p.id);
    let say = |agent: Np| {
        let s = Say::new(Act::Assert, Concept::Live).agent(agent).register(a.reg);
        match place {
            Some(pl) => s.place(Np::Name(world.place(pl).name.clone())),
            None => s,
        }
    };
    match here.iter().find(|p| p.id != a.me) {
        Some(p) => say(Np::Name(p.name.clone())).said(),
        None if here.iter().any(|p| p.id == a.me) => say(Np::Speaker).said(),
        None => say(Np::Name("nobody".to_string())).said(),
    }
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
                    d if d > 0 => Time::Day(d),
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
        return Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said();
    }
    let be = |q: Quality, neg: bool| Say::new(Act::Assert, Concept::Be).agent(Np::Name(subject.clone())).quality(q).negated(neg).register(a.reg).said();
    if open == Tells::Guarded {
        // Guarded: nothing that is held is told.
        return be(Quality::Fine, false);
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
        None if liking >= LIKED_AT => return be(Quality::Good, false),
        None if liking <= -LIKED_AT => return be(Quality::Good, true),
        None => return be(Quality::Fine, false),
    }
    k.certainty(Certainty::Sure).register(a.reg).said()
}

/// What others told the resident of the asker: a held belief in which the asker takes part, told by someone else (not the asker, not
/// the resident), the newest day first and then the most confident, with the claim itself last so that the order is total. An
/// opinion is named by the one who holds it (`via`), not by the one who passed it on.
fn gossip_held<'a>(a: &'a Ask) -> Vec<(&'a know::Held, PersonId)> {
    let mut out: Vec<(&know::Held, PersonId)> = a
        .g
        .soc
        .minds
        .held_of(a.me)
        .iter()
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
    gossip_plan(a).unwrap_or_else(|| lingua::english::lead::Response::NobodySays.plan(a.reg))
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
            Want::Who(n) | Want::Know(n) | Want::Opinion(n) => Some(n),
            Want::KnowTrade(_) | Want::WhoTrade(_) | Want::LivesHere | Want::Gossip => None,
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
        Want::WhoTrade(c) => who_has_trade(a, c),
        Want::LivesHere => lives_here(a),
        Want::Gossip => gossip(a),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use know::fx::{Belief, GistForms};
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Evidence, Gist, Params, Pos, Sheet, Skill, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
    }

    fn town() -> Town {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let sim = Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = resident_stands(&sim);
        stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
        Town { sim, soc, projects: Projects::new(), stands }
    }

    impl Town {
        /// What `me` says to `asker`'s line, on day `day`.
        fn ask(&self, me: PersonId, asker: PersonId, line: &str, day: u32) -> String {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
            let analysis = Engine.analyze(line, &LanguageContext::everything());
            let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
            let a = Ask { me, asker, now: GameTime(u64::from(day) * 86_400 + 40_000), reg: Register::Plain, g: &g };
            match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
                Some(p) => Engine.realize(&p, &LanguageContext::everything()).text,
                None => "(not a question of people)".to_string(),
            }
        }

        fn first(&self, p: PersonId) -> String {
            self.sim.world().people[p.index()].name.split_whitespace().next().unwrap_or("").to_string()
        }

        /// A resident, other than `not`, whose first name the reader takes and is the only one so called.
        fn named(&self, not: &[PersonId]) -> PersonId {
            for p in &self.sim.world().people {
                let first = self.first(p.id);
                let a = Engine.analyze(&format!("Who is {first}?"), &LanguageContext::everything());
                let clean = a.unknown.is_empty() && a.readings.first().and_then(|r| r.utt.content.as_ref()).is_some_and(|c| c.agent == Arg::Name(first.clone()));
                let unique = self.sim.world().people.iter().filter(|q| self.first(q.id) == first).count() == 1;
                if !not.contains(&p.id) && clean && unique && p.trade_known() && self.quiet(p.id) {
                    return p.id;
                }
            }
            panic!("no resident with a name the reader takes");
        }

        /// Whether none of the town holds a deed of `p`.
        fn quiet(&self, p: PersonId) -> bool {
            self.sim.world().people.iter().all(|q| self.soc.minds.all_held(q.id).iter().all(|h| h.claim.gist().agent != Who::Person(p)))
        }

        /// Sets how `from` stands toward `to` (the town starts with some relations).
        fn set(&mut self, from: PersonId, to: PersonId, familiarity: u8, liking: i8, trust: i8) {
            let r = self.soc.minds.relation(from, to);
            self.soc.minds.adjust(from, to, i16::from(familiarity) - i16::from(r.familiarity), i16::from(liking) - i16::from(r.liking), i16::from(trust) - i16::from(r.trust));
        }

        fn hold(&mut self, who: PersonId, f: Gist, confidence: u8) {
            let b = Belief { claim: f, confidence: Unit::from_percent(confidence), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: GameTime(0), worn: 0 };
            self.soc.minds.learn(who, b);
        }
    }

    trait Known {
        fn trade_known(&self) -> bool;
    }
    impl Known for world::Person {
        fn trade_known(&self) -> bool {
            trade_concept(&self.trade).is_some()
        }
    }

    /// Two residents who are not each other: the one asked, the asker (and the one asked about is a third).
    fn trio(t: &Town) -> (PersonId, PersonId, PersonId) {
        let tom = t.named(&[]);
        let ids: Vec<PersonId> = t.sim.world().people.iter().map(|p| p.id).filter(|&p| p != tom).collect();
        // One who has not met `tom` (the town starts with some acquaintance), else any.
        let me = ids.iter().copied().find(|&p| t.soc.minds.relation(p, tom).familiarity == 0).unwrap_or(ids[0]);
        let asker = ids.iter().copied().find(|&p| p != me).expect("another");
        (me, asker, tom)
    }

    #[test]
    fn who_is_names_trade_and_home() {
        let mut t = town();
        let (me, asker, tom) = trio(&t);
        t.set(me, asker, 10, 0, 0);
        let p = t.sim.world().people[tom.index()].clone();
        let work = t.sim.world().place(p.work).name.clone();
        let line = format!("Who is {}?", t.first(tom));
        t.set(me, tom, 20, 0, 0);
        let article = if t.sim.world().people.iter().filter(|q| q.trade == p.trade).count() == 1 { "the" } else { "a" };
        let said = t.ask(me, asker, &line, 1);
        assert!(said.starts_with(&format!("{} is {article} ", p.name)), "{said}");
        assert!(!said.contains(&work), "low trust tells no workplace: {said}");
        // Trusted, the place of work is told too.
        t.set(me, asker, 10, 0, OPEN_AT);
        let said = t.ask(me, asker, &line, 1);
        assert!(said.ends_with(&format!(" at {work}.")), "{said}");
        println!("{said}");
    }

    #[test]
    fn an_unknown_person_is_not_invented() {
        let mut t = town();
        let (me, asker, tom) = trio(&t);
        t.set(me, tom, 0, 0, 0);
        // Not met: the name is all there is, and the world's name for the person is not said.
        let first = t.first(tom);
        let full = t.sim.world().people[tom.index()].name.clone();
        for line in [format!("Who is {first}?"), format!("Do you know {first}?"), format!("Tell me about {first}.")] {
            let said = t.ask(me, asker, &line, 1);
            assert_eq!(said, format!("I don't know {first}."), "{line}");
            assert!(first == full || !said.contains(&full));
        }
    }

    #[test]
    fn do_you_know_follows_familiarity() {
        let mut t = town();
        let (me, asker, tom) = trio(&t);
        let full = t.sim.world().people[tom.index()].name.clone();
        let line = format!("Do you know {}?", t.first(tom));
        t.set(me, tom, 0, 0, 0);
        assert_eq!(t.ask(me, asker, &line, 1), format!("I don't know {}.", t.first(tom)));
        t.set(me, tom, 20, 0, 0);
        assert_eq!(t.ask(me, asker, &line, 1), format!("I think I know {full}."));
        t.set(me, tom, 70, 0, 0);
        assert_eq!(t.ask(me, asker, &line, 1), format!("I know {full}."));
    }

    #[test]
    fn the_same_question_at_two_levels_of_trust() {
        let mut t = town();
        let (me, asker, tom) = trio(&t);
        let full = t.sim.world().people[tom.index()].name.clone();
        let line = format!("Tell me about {}.", t.first(tom));
        t.set(me, tom, 30, -30, 0);
        t.hold(me, Gist::new("Steal").agent(Who::Person(tom)).patient(Who::Person(asker)).thing(Stuff::Item(world::items::Item::Bread as u8)).on(Moment::Day(1)), 90);
        // Distrusting the asker: refused. Trusting a little: guarded. Trusting: what is held.
        t.set(me, asker, 10, 0, -10);
        let refused = t.ask(me, asker, &line, 2);
        assert_eq!(refused, "I won't say.");
        t.set(me, asker, 10, 0, 20);
        let guarded = t.ask(me, asker, &line, 2);
        assert_eq!(guarded, format!("{full} is fine."));
        t.set(me, asker, 10, 0, 60);
        let open = t.ask(me, asker, &line, 2);
        println!("{refused} / {guarded} / {open}");
        assert!(open.starts_with(&format!("{full} isn't good because")), "{open}");
        assert!(open.contains("bread") && open.contains("your"), "{open}");
        assert!(open.len() > guarded.len());
    }

    #[test]
    fn three_ways_of_asking_what_is_thought_give_the_same_answer() {
        let mut t = town();
        let (me, asker, tom) = trio(&t);
        let f = t.first(tom);
        t.set(me, asker, 10, 0, 60);
        t.set(me, tom, 30, 40, 0);
        let told = t.ask(me, asker, &format!("Tell me about {f}."), 2);
        for line in [format!("What do you think of {f}?"), format!("Do you like {f}?"), format!("What is {f} like?")] {
            assert_eq!(t.ask(me, asker, &line, 2), told, "{line}");
        }
        t.set(me, asker, 10, 0, -10);
        assert_eq!(t.ask(me, asker, &format!("What do you think of {f}?"), 2), "I won't say.");
        // A thing liked is not a person: that is for own.rs.
        let r = Engine.analyze("Do you like bread?", &LanguageContext::everything());
        let u = &r.readings[0].utt;
        assert!(!asks(u.act, u.content.as_ref()), "a thing liked is own.rs's");
    }

    #[test]
    fn an_opinion_comes_from_what_is_held() {
        let mut t = town();
        let (me, asker, tom) = trio(&t);
        let full = t.sim.world().people[tom.index()].name.clone();
        let line = format!("Tell me about {}.", t.first(tom));
        t.set(me, asker, 10, 0, 60);
        t.set(me, tom, 30, 0, 0);
        // Nothing held, no liking: fine, and no more.
        assert_eq!(t.ask(me, asker, &line, 2), format!("{full} is fine."));
        // Liking is told as liking.
        t.set(me, tom, 30, 40, 0);
        assert_eq!(t.ask(me, asker, &line, 2), format!("{full} is good."));
        t.set(me, tom, 30, -40, 0);
        assert_eq!(t.ask(me, asker, &line, 2), format!("{full} isn't good."));
        // A deed held outweighs liking, and is told with the day; one held weakly is not told.
        t.set(me, tom, 30, 40, 0);
        t.hold(me, Gist::new("Steal").agent(Who::Person(tom)).patient(Who::Person(me)).thing(Stuff::Item(world::items::Item::Bread as u8)).on(Moment::Day(1)), 30);
        assert_eq!(t.ask(me, asker, &line, 2), format!("{full} is good."));
        t.hold(me, Gist::new("Steal").agent(Who::Person(tom)).patient(Who::Person(me)).thing(Stuff::Item(world::items::Item::Bread as u8)).on(Moment::Day(1)), 90);
        let said = t.ask(me, asker, &line, 2);
        assert!(said.contains("stole my bread yesterday"), "{said}");
        assert!(!said.contains("took"), "{said}");
        println!("{said}");
    }

    /// A resident who is a smith (by trade), other than `not`.
    fn smith_of(t: &Town, not: &[PersonId]) -> Option<PersonId> {
        t.sim.world().people.iter().find(|p| trade_concept(&p.trade) == Some(Concept::Smith) && !not.contains(&p.id)).map(|p| p.id)
    }

    // The reader gives "Who is a smith?" the trade as its owner, and "Who is the smith?" as a message alone: both are
    // the same question (see `want`).
    #[test]
    fn who_is_the_smith_names_the_one_known() {
        let mut t = town();
        let (me, asker, _) = trio(&t);
        let smith = smith_of(&t, &[me, asker]).expect("a smith in the town");
        let name = t.sim.world().people[smith.index()].name.clone();
        t.set(me, asker, 10, 0, 0);
        t.set(me, smith, 20, 0, 0);
        assert_eq!(t.ask(me, asker, "Who is a smith?", 1), format!("The smith is {name}."));
        assert_eq!(t.ask(me, asker, "Who is the smith?", 1), format!("The smith is {name}."));
    }

    #[test]
    fn the_smith_asked_who_the_smith_is_says_so() {
        let t = town();
        let (_, asker, _) = trio(&t);
        let me = smith_of(&t, &[asker]).expect("a smith in the town");
        assert_eq!(t.ask(me, asker, "Who is a smith?", 1), "I am the smith.");
    }

    #[test]
    fn who_lives_here_names_a_resident_of_the_place() {
        let mut t = town();
        let (me, asker, _) = trio(&t);
        // The listener stands at the home of some resident other than themselves.
        let home = t.sim.world().people.iter().find(|p| p.id != me && p.id != asker).map(|p| p.home).expect("a resident");
        let expected = t.sim.world().people.iter().filter(|p| p.home == home && p.id != me).min_by_key(|p| p.id).expect("a resident of the place").clone();
        let place = t.sim.world().place(home).name.clone();
        t.stands.iter_mut().find(|s| s.who == me).expect("the listener stands somewhere").place = Some(home);
        let said = t.ask(me, asker, "Who lives here?", 1);
        assert!(said.contains(&expected.name) && said.contains(&place), "{said}");
        // A listener who stands at no place is told that nobody is known there.
        t.stands.iter_mut().find(|s| s.who == me).expect("the listener stands somewhere").place = None;
        assert_eq!(t.ask(me, asker, "Who lives here?", 1), "Nobody lives.");
    }

    #[test]
    fn the_smith_and_the_place_are_questions_of_this_file() {
        let t = town();
        let (_, asker, _) = trio(&t);
        let who = format!("Who is {}?", t.sim.world().people[asker.index()].name);
        for line in ["Who is a smith?", "Who is the smith?", "Who lives here?", who.as_str()] {
            let r = Engine.analyze(line, &LanguageContext::everything());
            let u = &r.readings[0].utt;
            assert!(asks(u.act, u.content.as_ref()), "{line}: {:?}", r.readings[0]);
        }
    }

    /// A probe-like run: three residents are asked the same three questions on seed 1.
    #[test]
    fn three_villagers_are_asked() {
        let mut t = town();
        let ids: Vec<PersonId> = t.sim.world().people.iter().map(|p| p.id).collect();
        let asker = ids[0];
        let tom = t.named(&[asker]);
        let askers = [ids[1], ids[2], ids[3]];
        for (i, &me) in askers.iter().enumerate() {
            let me = if me == tom { ids[4] } else { me };
            t.set(me, tom, 20 + 30 * i as u8, 25 * i as i8 - 25, 0);
            t.set(me, asker, 10, 0, [-20, 10, 50][i]);
            let f = t.first(tom);
            let (who, know, op) = (t.ask(me, asker, &format!("Who is {f}?"), 1), t.ask(me, asker, &format!("Do you know {f}?"), 1), t.ask(me, asker, &format!("Tell me about {f}."), 1));
            println!("{}: Who is {f}? -> {who} | Do you know {f}? -> {know} | Tell me about {f}. -> {op}", t.first(me));
        }
    }
}


