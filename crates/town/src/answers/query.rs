//! One query as the last resort (packet Z7, docs/lingua.md 22.14): a question about the world that no arm of
//! `respond_one` answers, asked once more of what the listener holds, before it says "I don't know."
//!
//! What is covered already, and not written again here:
//! * `hear::recall_plan`: a yes-or-no question read as a claim, answered when a belief of the listener covers it
//!   (`Minds::held`), sure from 80 percent, thought from 50, else guessed.
//! * `answers::combine::reply`: multi-hop recall over the beliefs of `know::Minds` and the dictionary
//!   (`mcl::dict` hypernyms and parts), and answers joined from several of them, with the epistemic status of each.
//!
//! What this file adds is the sources they do not read: the open requests of the board (who posted a notice, who
//! agreed to do it, what it pays). Not yet read here, for a later packet: the listener's own memory (`Memory::matching`
//! with a `Cue`) and what the player said of themself (`PlayerFacts::of`); the name, the trade and the origin of the
//! player have their own arms already, so the gap is small.
//!
//! Never a guess: a match asks for the same verb and for every role the question names, only the asked role is filled
//! in, and an empty list is today's answer. A request is told only by one who backs it or holds the wish as a belief.
use kernel::{GameTime, PersonId};
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Content, Register, SpeechPlan, Wh};
use lingua::mcl::{Modality, Tense};

use super::Said;
use crate::request::Request;
use crate::speech::Ground;

/// The one asked, the asker and the moment.
pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
}

/// Where an answer came from, in the fixed order answers of equal certainty are kept in.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Source {
    Requests,
}

/// One answer found: the plan to say, how sure it is, and where it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub plan: SpeechPlan,
    pub certainty: Certainty,
    pub source: Source,
}

/// What a question of the board asks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Q {
    /// "Who posted the notice?"
    Poster,
    /// "Who will kill the boar?"
    Taker,
    /// "How much does the notice pay?"
    Pays,
}

fn is_thing(a: &Arg, concepts: &[Concept]) -> bool {
    matches!(a, Arg::Thing { concept, .. } if concepts.contains(concept))
}

fn question(act: Act, c: &Content) -> Option<Q> {
    if c.neg || c.link.is_some() {
        return None;
    }
    let notice = |a: &Arg| is_thing(a, &[Concept::Notice, Concept::Reward, Concept::Job]);
    match act {
        Act::AskWh(Wh::Who) if c.pred == Concept::Post && c.agent == Arg::Asked && is_thing(&c.thing, &[Concept::Notice]) => Some(Q::Poster),
        Act::AskWh(Wh::Who) if c.pred == Concept::Kill && c.agent == Arg::Asked && is_thing(&c.patient, &[Concept::Boar, Concept::Animal]) => Some(Q::Taker),
        Act::AskWh(Wh::HowMuch | Wh::What) if matches!(c.pred, Concept::Pay | Concept::Cost) && (notice(&c.agent) || notice(&c.thing) || notice(&c.patient)) => Some(Q::Pays),
        _ => None,
    }
}

/// True when the listener may tell of the request: they back it, or hold its wish as a belief.
fn knows(a: &Ask, r: &Request) -> bool {
    r.open() && (r.backs(a.me) || a.g.soc.minds.held_of(a.me).iter().any(|h| h.claim == r.want))
}

fn kills_beast(r: &Request) -> bool {
    let g = r.want.gist();
    matches!(g.verb, "Kill" | "Hunt") && matches!(g.patient, world::Who::Beast(_) | world::Who::SomeBeast)
}

/// A person as said to the asker: "you" for the asker, else the name the world gives.
fn who(a: &Ask, p: PersonId) -> Option<Np> {
    if p == a.asker {
        return Some(Np::Addressee);
    }
    if p == a.me {
        return Some(Np::Speaker);
    }
    a.g.sim.world().people.get(p.index()).map(|x| Np::Name(x.name.clone()))
}

/// Every answer the open requests give to the question, by certainty, then source, then request id.
pub(crate) fn ask(a: &Ask, act: Act, c: &Content) -> Vec<Found> {
    let Some(q) = question(act, c) else { return Vec::new() };
    let mut found: Vec<(u32, Found)> = Vec::new();
    for r in a.g.requests.iter().filter(|r| knows(a, r)) {
        let plan = match q {
            Q::Poster => who(a, r.author).map(|p| Say::new(Act::Assert, Concept::Post).agent(p).thing(Np::A(Concept::Notice)).verb_group(Some(Tense::Past), None, Modality::None)),
            Q::Taker if kills_beast(r) => r.terms.iter().rev().find(|t| t.answer == crate::report::Answer::Agree).and_then(|t| who(a, t.taker))
                .map(|p| Say::new(Act::Assert, Concept::Kill).agent(p).patient(Np::The(Concept::Boar)).verb_group(Some(Tense::Future), None, Modality::None)),
            Q::Taker => None,
            Q::Pays => Some(Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward()))),
        };
        if let Some(say) = plan {
            found.push((r.id, Found { plan: say.certainty(Certainty::Sure).register(a.reg).said(), certainty: Certainty::Sure, source: Source::Requests }));
        }
    }
    let rank = |c: Certainty| match c {
        Certainty::Sure => 0,
        Certainty::Think => 1,
        Certainty::Heard => 2,
        Certainty::Guess => 3,
        Certainty::DontKnow => 4,
    };
    found.sort_by_key(|(id, f)| (rank(f.certainty), f.source, *id));
    found.into_iter().map(|(_, f)| f).collect()
}

/// The first answer found, or none: today's answer then stands.
pub(crate) fn reply(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    ask(a, act, c).into_iter().next().map(|f| f.plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::report::Answer;
    use crate::request::Terms;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
        requests: Vec<Request>,
    }

    /// A town with its boar, a request to kill it backed by the first two people, agreed to by the third.
    fn town() -> Town {
        let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        soc.minds.cap_held(0);
        let mut stands = resident_stands(&sim);
        stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
        let ids: Vec<PersonId> = sim.world().people.iter().map(|p| p.id).collect();
        let want = know::claim::Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)));
        let terms = vec![Terms { taker: ids[2], with: ids[0], reward: 13, day: 70, mark: 0, answer: Answer::Agree }];
        let r = Request { id: 1, want, author: ids[0], backers: vec![(ids[0], 8), (ids[1], 5)], day: 70, mark: 0, terms, done: None, by: None, lapsed: false, false_claim: false, gone: None };
        Town { sim, soc, projects: Projects::new(), stands, requests: vec![r] }
    }

    fn found(t: &Town, me: PersonId, act: Act, c: &Content) -> Vec<Found> {
        let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &t.requests };
        let asker = PersonId(t.sim.world().people.len() as u32);
        ask(&Ask { me, asker, now: t.sim.now(), reg: Register::Plain, g: &g }, act, c)
    }

    fn thing(concept: Concept) -> Arg {
        Arg::Thing { concept, det: lingua::english::Det::The, referent: None }
    }

    fn who_asked(pred: Concept) -> Content {
        let mut c = Content::new(pred);
        c.agent = Arg::Asked;
        c
    }

    fn ids(t: &Town) -> Vec<PersonId> {
        t.sim.world().people.iter().map(|p| p.id).collect()
    }

    #[test]
    fn who_posted_the_notice_is_the_author() {
        // "Who posted the notice?"
        let t = town();
        let mut c = who_asked(Concept::Post);
        c.thing = thing(Concept::Notice);
        let f = found(&t, ids(&t)[1], Act::AskWh(Wh::Who), &c);
        assert_eq!(f.len(), 1);
        let said = f[0].plan.utt.content.as_ref().expect("a clause");
        assert_eq!((said.pred, &said.agent), (Concept::Post, &Arg::Name(t.sim.world().people[0].name.clone())));
    }

    #[test]
    fn who_will_kill_the_boar_is_the_one_who_agreed() {
        // "Who will kill the boar?"
        let t = town();
        let mut c = who_asked(Concept::Kill);
        c.patient = thing(Concept::Boar);
        let f = found(&t, ids(&t)[0], Act::AskWh(Wh::Who), &c);
        let said = f.first().and_then(|f| f.plan.utt.content.as_ref()).expect("one who agreed");
        assert_eq!((said.pred, &said.agent), (Concept::Kill, &Arg::Name(t.sim.world().people[2].name.clone())));
    }

    #[test]
    fn the_notice_pays_what_it_pays_to_one_who_backs_it() {
        // "How much does the notice pay?"
        let t = town();
        let mut c = Content::new(Concept::Pay);
        c.agent = thing(Concept::Notice);
        let f = found(&t, ids(&t)[1], Act::AskWh(Wh::HowMuch), &c);
        assert_eq!(f.first().and_then(|f| f.plan.utt.content.as_ref()).map(|c| c.coins), Some(Some(13)));
    }

    #[test]
    fn one_who_knows_nothing_of_it_gives_an_empty_list() {
        // "Who posted the notice?" asked of one who backs nothing and holds no belief of it
        let t = town();
        let mut c = who_asked(Concept::Post);
        c.thing = thing(Concept::Notice);
        assert!(found(&t, ids(&t)[5], Act::AskWh(Wh::Who), &c).is_empty());
        // and a question that is none of the board's
        assert!(found(&t, ids(&t)[1], Act::AskWh(Wh::Who), &who_asked(Concept::Build)).is_empty());
    }
}
